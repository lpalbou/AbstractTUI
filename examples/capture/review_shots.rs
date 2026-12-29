//! The design-review sweep: every runnable example (root + extension
//! crates) captured in two or three staged states — initial, then after
//! a few meaningful keys — so a human (or a docs wave) can review the
//! ACTUAL renderings without babysitting 24 interactive apps.
//!
//! Written by `cargo run --example capture -- review` into
//! `untracked/review-shots/` (gitignored): these are working artifacts
//! for pixel review, NOT published documentation stills — wall-clock
//! frame pacing and machine-dependent capability lines are acceptable
//! here and deliberately kept out of `docs/captures/`.
//!
//! Script conventions (see `Shot` in main.rs):
//! - the first step's delay covers boot + capability probes;
//! - every script ends with `\x03` (Ctrl+C, the engine's default quit)
//!   because the captured frame is the LAST one painted — a plain `q`
//!   would type into composers and a modal Esc would close the very
//!   state being staged;
//! - `splash` is the one self-exiting example: no quit byte, and it
//!   opts back into splashing with `ABSTRACTTUI_NO_SPLASH=0` (the
//!   harness disables splash for everyone else).

use crate::Shot;

/// Force-enable the splash for the one shot that IS the splash.
const SPLASH_ON: (&str, &str) = ("ABSTRACTTUI_NO_SPLASH", "0");

pub const REVIEW_SHOTS: &[Shot] = &[
    // ------------------------------------------------------ 1 · hello
    Shot {
        name: "hello--initial",
        example: "hello",
        cols: 80,
        rows: 24,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "hello--counted",
        example: "hello",
        cols: 80,
        rows: 24,
        steps: &[(1800, "   "), (600, "\x03")],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------------- 2 · widgets
    Shot {
        name: "widgets--interactive",
        example: "widgets",
        cols: 110,
        rows: 32,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "widgets--typed",
        example: "widgets",
        cols: 110,
        rows: 32,
        // Tab past the button pair into the text input, then type.
        steps: &[(1800, "\t\t\t"), (400, "Ada"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "widgets--visual",
        example: "widgets",
        cols: 110,
        rows: 32,
        // Keyboard route: Tab focuses the strip first, Right moves to
        // the "visual" tab (a blind mouse click proved too brittle for
        // a scripted capture).
        steps: &[(1800, "\t"), (300, "\x1b[C"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------- 2 · components
    Shot {
        name: "components--initial",
        example: "components",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "components--edited",
        example: "components",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\t"), (300, "Ada"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------------- 2 · gallery
    Shot {
        name: "gallery--initial",
        example: "gallery",
        cols: 112,
        rows: 38,
        steps: &[(2000, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "gallery--restyled",
        example: "gallery",
        cols: 112,
        rows: 38,
        steps: &[(2000, "t"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // ----------------------------------------------------- 2 · themes
    Shot {
        name: "themes--initial",
        example: "themes",
        cols: 110,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "themes--browsing",
        example: "themes",
        cols: 110,
        rows: 30,
        steps: &[(1800, "\x1b[C\x1b[C\x1b[B"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "themes--applied",
        example: "themes",
        cols: 110,
        rows: 30,
        steps: &[(1800, "\x1b[C\x1b[C\x1b[B"), (400, "\r"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------- 3 · grid
    Shot {
        name: "grid--fr",
        example: "grid",
        cols: 110,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "grid--fixed-fr",
        example: "grid",
        cols: 110,
        rows: 30,
        steps: &[(1800, "g"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "grid--percent",
        example: "grid",
        cols: 110,
        rows: 30,
        steps: &[(1800, "gg"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    // --------------------------------------------------- 4 · activate
    Shot {
        name: "activate--initial",
        example: "activate",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "activate--list-commit",
        example: "activate",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x1b[B\x1b[B"), (300, "\r"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "activate--table",
        example: "activate",
        cols: 100,
        rows: 30,
        steps: &[
            (1800, "\t"),
            (300, "\x1b[B\x1b[B"),
            (300, "\r"),
            (600, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ----------------------------------------------------- 4 · decide
    Shot {
        name: "decide--initial",
        example: "decide",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "decide--confirm",
        example: "decide",
        cols: 100,
        rows: 30,
        steps: &[(1800, "1"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "decide--multi",
        example: "decide",
        cols: 100,
        rows: 30,
        steps: &[
            (1800, "2"),
            (400, "\x1b[B "),
            (300, "\x1b[B "),
            (600, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------- 5 · feed
    Shot {
        name: "feed--tailing",
        example: "feed",
        cols: 100,
        rows: 30,
        steps: &[(3000, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "feed--scrolled",
        example: "feed",
        cols: 100,
        rows: 30,
        steps: &[
            (3000, " "),
            (400, "\x1b[A\x1b[A\x1b[A\x1b[A"),
            (600, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------- 5 · transcript
    Shot {
        name: "transcript--streaming",
        example: "transcript",
        cols: 100,
        rows: 30,
        steps: &[(2500, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "transcript--completion",
        example: "transcript",
        cols: 100,
        rows: 30,
        steps: &[(3500, "/th"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "transcript--table",
        example: "transcript",
        cols: 100,
        rows: 30,
        // Long settle: the fourth scripted answer streams the table.
        steps: &[(12000, "\x03")],
        args: &[],
        env: &[],
    },
    // ----------------------------------------------------- 5 · reader
    Shot {
        name: "reader--top",
        example: "reader",
        cols: 100,
        rows: 30,
        steps: &[(2000, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "reader--search",
        example: "reader",
        cols: 100,
        rows: 30,
        steps: &[(2000, "/table"), (400, "\r"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "reader--toc",
        example: "reader",
        cols: 100,
        rows: 30,
        steps: &[(2000, "t"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------- 5 · voice_mock
    Shot {
        name: "voice--idle",
        example: "voice_mock",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "voice--talking",
        example: "voice_mock",
        cols: 100,
        rows: 30,
        // Legacy pty = latch mode: space toggles talk on; capture mid-synth.
        steps: &[(1800, " "), (1200, "\x03")],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------ 6 · shell
    Shot {
        name: "shell--overview",
        example: "shell",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "shell--reader-page",
        example: "shell",
        cols: 100,
        rows: 30,
        steps: &[(1800, "2"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "shell--inspector",
        example: "shell",
        cols: 100,
        rows: 30,
        steps: &[(1800, "i"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------------- 6 · drawers
    Shot {
        name: "drawers--page",
        example: "drawers",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "drawers--inspector",
        example: "drawers",
        cols: 100,
        rows: 30,
        steps: &[(1800, "i"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "drawers--nav",
        example: "drawers",
        cols: 100,
        rows: 30,
        steps: &[(1800, "g"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // -------------------------------------------------- 6 · dashboard
    Shot {
        name: "dashboard--main",
        example: "dashboard",
        cols: 120,
        rows: 35,
        steps: &[(3500, "\x03")],
        args: crate::FIXED_CLOCK,
        env: &[],
    },
    Shot {
        name: "dashboard--help",
        example: "dashboard",
        cols: 120,
        rows: 35,
        steps: &[(3500, "?"), (700, "\x03")],
        args: crate::FIXED_CLOCK,
        env: &[],
    },
    Shot {
        name: "dashboard--sorted-toast",
        example: "dashboard",
        cols: 120,
        rows: 35,
        steps: &[(3500, "s"), (300, "n"), (700, "\x03")],
        args: crate::FIXED_CLOCK,
        env: &[],
    },
    // ----------------------------------------------------- 7 · images
    Shot {
        name: "images--mosaics",
        example: "images",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "images--dithered",
        example: "images",
        cols: 100,
        rows: 30,
        steps: &[(1800, "d"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "images--protocol",
        example: "images",
        cols: 100,
        rows: 30,
        steps: &[(1800, "p"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------------- 7 · effects
    Shot {
        name: "effects--initial",
        example: "effects",
        cols: 100,
        rows: 30,
        steps: &[(2500, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "effects--mode",
        example: "effects",
        cols: 100,
        rows: 30,
        steps: &[(2500, "m"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "effects--toast",
        example: "effects",
        cols: 100,
        rows: 30,
        steps: &[(2500, "n"), (500, "\x03")],
        args: &[],
        env: &[],
    },
    // ----------------------------------------------------- 7 · splash
    Shot {
        name: "splash--final",
        example: "splash",
        cols: 100,
        rows: 30,
        // Self-exiting (~2.5 s hard cutoff): no quit byte, just outlive it.
        steps: &[(3000, "")],
        args: &[],
        env: &[SPLASH_ON],
    },
    // --------------------------------------------------- 7 · viewer3d
    Shot {
        name: "viewer3d--initial",
        example: "viewer3d",
        cols: 100,
        rows: 30,
        steps: &[(2500, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "viewer3d--braille-lit",
        example: "viewer3d",
        cols: 100,
        rows: 30,
        steps: &[(2500, "4"), (400, "ll"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // ------------------------------------------- 8 · graph extensions
    Shot {
        name: "workflow--initial",
        example: "workflow",
        cols: 100,
        rows: 30,
        steps: &[(2000, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "workflow--walk",
        example: "workflow",
        cols: 100,
        rows: 30,
        steps: &[(2000, "\t"), (300, "\r"), (300, "\x1b[C"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "network--initial",
        example: "network",
        cols: 100,
        rows: 30,
        steps: &[(2000, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "network--selected",
        example: "network",
        cols: 100,
        rows: 30,
        steps: &[(2000, "\t\r"), (300, "\x1b[C"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------------- 8 · mermaid
    Shot {
        name: "mermaid--flow-td",
        example: "mermaid",
        cols: 100,
        rows: 30,
        steps: &[(2000, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "mermaid--sequence",
        example: "mermaid",
        cols: 100,
        rows: 30,
        steps: &[(2000, "\x1b[C\x1b[C"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "mermaid--gantt-fallback",
        example: "mermaid",
        cols: 100,
        rows: 30,
        steps: &[(2000, "\x1b[C\x1b[C\x1b[C"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    // ------------------------------------------- 9 · testing + capture
    Shot {
        name: "screenshot--initial",
        example: "screenshot",
        cols: 80,
        rows: 24,
        steps: &[(1500, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "screenshot--captured",
        example: "screenshot",
        cols: 80,
        rows: 24,
        steps: &[(1500, "s"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "caps--report",
        example: "caps",
        cols: 100,
        rows: 30,
        steps: &[(2500, "\x03")],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------- 10 · design polish
    Shot {
        name: "toasts--legend",
        example: "toasts",
        cols: 90,
        rows: 26,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "toasts--stacked",
        example: "toasts",
        cols: 90,
        rows: 26,
        // A burst of three, then the long wrapped error: four chips
        // resting in the stack at capture time.
        steps: &[(1800, "b"), (300, "l"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "panels--chrome",
        example: "panels",
        cols: 110,
        rows: 32,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "pane_focus--selected",
        example: "pane_focus",
        cols: 100,
        rows: 28,
        // One Tab: focus lands in the sessions list; its pane wears
        // the heavy ring, the other three rest rounded.
        steps: &[(1800, "\t"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "pane_focus--ring-holds",
        example: "pane_focus",
        cols: 100,
        rows: 28,
        // Three Tabs: focus is on the SECOND input inside the settings
        // pane — the ring held steady across the inner move.
        steps: &[(1800, "\t\t\t"), (400, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "pane_focus--click-selects",
        example: "pane_focus",
        cols: 100,
        rows: 28,
        // No Tab at all: one SGR mouse press (+release) on DEAD SPACE
        // inside the settings pane (row 10, col 70 — below the
        // checkbox) selects the pane via click-to-focus; the ring
        // lights and the footer names it.
        steps: &[
            (1800, "\x1b[<0;70;10M\x1b[<0;70;10m"),
            (400, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------------- 10 · splits
    Shot {
        name: "splits--workspace",
        example: "splits",
        cols: 100,
        rows: 28,
        // At rest: sessions | (notes / log), both dividers where the
        // app's two position signals put them (30 cells, half).
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "splits--dragged",
        example: "splits",
        cols: 100,
        rows: 28,
        // SGR press ON the vertical divider (col 32 — board padding 1 +
        // the 30-cell sessions pane), drag it 10 cells left through two
        // motion steps (the pointer leaves the strip; capture keeps
        // resizing), release: sessions narrows to 20 cells, the nested
        // right split absorbs the width, the footer counts along.
        steps: &[
            (1800, "\x1b[<0;32;14M"),
            (250, "\x1b[<32;27;14M"),
            (250, "\x1b[<32;22;14M"),
            (250, "\x1b[<0;22;14m"),
            (500, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------- 10 · tree
    Shot {
        name: "tree--expanded",
        example: "tree",
        cols: 100,
        rows: 30,
        // Tab focuses the tree; Right expands src; Down+Right steps to
        // widgets and expands it (the lazy loader runs here).
        steps: &[
            (1800, "\t\x1b[C"),
            (300, "\x1b[B\x1b[C"),
            (600, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    Shot {
        name: "tree--opened",
        example: "tree",
        cols: 100,
        rows: 30,
        // Expand src, browse down to lib.rs (a leaf), Enter opens it in
        // the preview pane.
        steps: &[
            (1800, "\t\x1b[C"),
            (300, "\x1b[B\x1b[B\x1b[B"),
            (300, "\r"),
            (600, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------ 9 · links
    Shot {
        name: "links--initial",
        example: "links",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "links--clicked",
        example: "links",
        cols: 100,
        rows: 30,
        // SGR left press + release on the "backlog item" link (1-based
        // cell coordinates, row 7 col 11): the click fires `on_link`,
        // whose toast stays staged for the capture.
        steps: &[(1800, "\x1b[<0;11;7M\x1b[<0;11;7m"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------- 10 · menu
    Shot {
        name: "menu--initial",
        example: "menu",
        cols: 84,
        rows: 24,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "menu--open",
        example: "menu",
        cols: 84,
        rows: 24,
        // SGR right press + release on the second file row (1-based
        // col 10, row 4): `on_context_menu` opens the owned action
        // menu at the pointer, staged for the capture.
        steps: &[(1800, "\x1b[<2;10;4M\x1b[<2;10;4m"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "menu--hovered",
        example: "menu",
        cols: 84,
        rows: 24,
        // Open the menu on row 2, then an SGR motion event (button 35)
        // over the THIRD action: the highlight bar follows the pointer.
        steps: &[
            (1800, "\x1b[<2;10;4M\x1b[<2;10;4m"),
            (500, "\x1b[<35;14;7M"),
            (500, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    Shot {
        name: "menu--acted",
        example: "menu",
        cols: 84,
        rows: 24,
        // Menu on the protected row (Delete renders faint), Escape,
        // then menu on row 2 and Enter: "Open" commits — the status
        // line and toast carry the result.
        steps: &[
            (1800, "\x1b[<2;10;5M\x1b[<2;10;5m"),
            (500, "\x1b"),
            (300, "\x1b[<2;10;4M\x1b[<2;10;4m"),
            (300, "\r"),
            (600, "\x03"),
        ],
        args: &[],
        env: &[],
    },
];
