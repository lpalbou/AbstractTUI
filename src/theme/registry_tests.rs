//! Registry tests: the built-in family's audit, hygiene and lookup
//! contracts. `#[path]` sibling of registry.rs (file-size split).

use super::*;
use crate::theme::contrast::{audit, contrast_ratio, decisiveness, DECISIVENESS_MARGIN};

#[test]
fn every_theme_passes_the_contrast_audit() {
    use crate::theme::contrast::AUDIT_EXCEPTIONS;
    let mut unexpected: Vec<String> = Vec::new();
    let mut fired: Vec<(&str, &str)> = Vec::new();
    for theme in themes() {
        for v in audit(theme.id, &theme.tokens) {
            if AUDIT_EXCEPTIONS
                .iter()
                .any(|(t, r)| v.theme == *t && v.rule == *r)
            {
                fired.push((theme.id, v.rule));
            } else {
                unexpected.push(v.to_string());
            }
        }
    }
    assert!(
        unexpected.is_empty(),
        "contrast violations:\n{}",
        unexpected.join("\n")
    );
    // Staleness guard: an exception that no longer fires must be
    // deleted, not grandfathered.
    for e in AUDIT_EXCEPTIONS {
        assert!(fired.contains(e), "stale audit exception {e:?} — remove it");
    }
}

#[test]
fn every_theme_passes_role_hygiene() {
    let mut all: Vec<String> = Vec::new();
    for theme in themes() {
        all.extend(hygiene_violations(theme));
    }
    assert!(all.is_empty(), "hygiene violations:\n{}", all.join("\n"));
}

#[test]
fn ids_unique_and_polarity_decisive() {
    let mut ids: Vec<&str> = themes().iter().map(|t| t.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), themes().len());

    for t in themes() {
        let l = t.tokens.bg.luminance();
        let margin = decisiveness(t.tokens.bg);
        assert!(
            margin >= DECISIVENESS_MARGIN,
            "[{}] indecisive ground: L={l:.3}",
            t.id
        );
        // The declared flag must agree with the measured polarity.
        assert_eq!(
            t.dark,
            l < 0.5,
            "[{}] dark flag disagrees with L={l:.3}",
            t.id
        );
    }
}

#[test]
fn family_coverage_is_complete() {
    for id in [
        "abstract-dark",
        "abstract-light",
        "observer-night",
        "catppuccin-mocha",
        "catppuccin-macchiato",
        "catppuccin-frappe",
        "catppuccin-latte",
        "rose-pine",
        "rose-pine-moon",
        "rose-pine-dawn",
        "tokyo-night",
        "nord",
        "one-dark",
        "one-light",
        "dracula",
        "monokai",
        "gruvbox",
        "solarized-dark",
        "solarized-light",
        "everforest-dark",
        "everforest-light",
        // Original AbstractTUI themes (cycle 5).
        "abstract-aurora",
        "abstract-paper",
        "abstract-ember",
        // Cycle 7 originals.
        "abstract-midnight",
        "abstract-dawn",
        // The 0.13 professional set.
        "abstract-graphite",
        "abstract-oxford",
        "abstract-pine",
        "abstract-porcelain",
        "abstract-sage",
    ] {
        assert!(get(id).is_some(), "missing family theme {id}");
    }
    assert_eq!(themes().len(), 31);
}

#[test]
fn faithful_port_spot_checks_against_theme_css() {
    // Byte-level pins on values copied from theme.css — if these move,
    // the port drifted from the source of truth.
    let px = |s: &str| Rgba::from_hex(s).unwrap();
    let mocha = get("catppuccin-mocha").unwrap().tokens;
    assert_eq!(mocha.bg, px("#1e1e2e"));
    assert_eq!(mocha.surface, px("#181825")); // mantle is darker than base: faithful
    assert_eq!(mocha.accent, px("#cba6f7"));
    let gruv = get("gruvbox").unwrap().tokens;
    assert_eq!(gruv.accent, px("#fe8019"));
    assert_eq!(gruv.text, px("#ebdbb2"));
    let sol = get("solarized-light").unwrap().tokens;
    assert_eq!(sol.surface, px("#eee8d5"));
    assert_eq!(sol.warn, px("#916e00"));
    let obs = get("observer-night").unwrap().tokens;
    assert_eq!(obs.accent, px("#e8a54a"));
    assert_eq!(obs.text_faint, px("#748096"));
}

#[test]
fn alpha_discipline_only_overlay_and_shadow_blend() {
    for t in themes() {
        for (id, c) in t.tokens.iter() {
            let expect_alpha = matches!(
                id,
                crate::theme::tokens::TokenId::Overlay | crate::theme::tokens::TokenId::Shadow
            );
            assert_eq!(
                !c.is_opaque(),
                expect_alpha,
                "[{}] token {:?} has unexpected alpha {}",
                t.id,
                id,
                c.a
            );
        }
    }
}

#[test]
fn chart_slots_are_pairwise_separated() {
    for t in themes() {
        let c = t.tokens.chart;
        for i in 0..c.len() {
            for j in (i + 1)..c.len() {
                assert!(
                    !too_close(c[i], c[j]),
                    "[{}] chart{} and chart{} are near-clones ({} vs {})",
                    t.id,
                    i,
                    j,
                    c[i].to_hex(),
                    c[j].to_hex()
                );
            }
        }
    }
}

#[test]
fn selection_stays_visible_and_readable() {
    for t in themes() {
        let tk = &t.tokens;
        assert!(
            contrast_ratio(tk.selection_fg, tk.selection_bg) >= floors::SELECTION_TEXT,
            "[{}] selected text unreadable",
            t.id
        );
        // The tint must actually tint: some channel moves visibly.
        assert!(
            tk.selection_bg != tk.bg,
            "[{}] selection tint vanished into the ground",
            t.id
        );
    }
}

#[test]
fn lookup_alias_and_fallback_contract() {
    assert_eq!(get("dark").unwrap().id, "abstract-dark");
    assert_eq!(get("light").unwrap().id, "abstract-light");
    assert_eq!(get(" nord ").unwrap().id, "nord");
    assert!(get("no-such-theme").is_none());

    let (t, warn) = resolve("no-such-theme");
    assert_eq!(t.id, DEFAULT_THEME_ID);
    let warn = warn.expect("fallback must carry a warning");
    assert!(
        warn.starts_with("#FALLBACK"),
        "warning must be labeled: {warn}"
    );
    assert!(warn.contains("no-such-theme"));

    let (t, warn) = resolve("gruvbox");
    assert_eq!(t.id, "gruvbox");
    assert!(warn.is_none());
}

#[test]
fn borders_stay_subtle_not_shouting() {
    // The walk must satisfy the floor with the *smallest* passing mix:
    // borders are hairlines, not content. 3:1 is where a border starts
    // competing with text_muted.
    for t in themes() {
        let r = contrast_ratio(t.tokens.border, t.tokens.bg);
        assert!(r >= floors::BORDER, "[{}] border under floor: {r:.2}", t.id);
        assert!(r < 3.2, "[{}] border shouting at {r:.2}:1", t.id);
    }
}

/// A menu's box is drawn in `border_raised` over `surface_raised`, and a
/// user must be able to SEE it in every theme. The second half is why the
/// token exists: `border` measured on the same ground falls under the
/// floor in several themes, so a menu that reached for it had no outline.
#[test]
fn raised_border_is_visible_on_raised_chrome_in_every_theme() {
    assert_eq!(themes().len(), SEEDS.len());
    let mut plain_border_fails = Vec::new();
    for seed in SEEDS {
        let t = get(seed.id).expect("seeded").tokens;
        let r = contrast_ratio(t.border_raised, t.surface_raised);
        assert!(
            r >= floors::BORDER_RAISED,
            "[{}] menu stroke {} on {} measures {r:.2}:1",
            seed.id,
            t.border_raised.to_hex(),
            t.surface_raised.to_hex()
        );
        // Visible, not shouting: it stays a hairline below body text.
        assert!(
            r < contrast_ratio(t.text, t.surface_raised),
            "[{}] stroke as loud as text ({r:.2}:1)",
            seed.id
        );
        if contrast_ratio(t.border, t.surface_raised) < floors::BORDER {
            plain_border_fails.push(seed.id);
        }
    }
    assert!(
        plain_border_fails.contains(&"abstract-dark"),
        "the motivating case moved: {plain_border_fails:?}"
    );
}
