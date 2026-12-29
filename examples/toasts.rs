//! toasts — typed notification chips that stack and close rank.
//!
//! Demonstrates the toast family: the four TYPED faces (`Toast::info`
//! / `ok` / `warn` / `error` — a `▌` tone bar and glyph in the
//! semantic ink, per-tone default durations: calm news leaves sooner,
//! failures stay readable), the original neutral chip, word-wrap onto
//! continuation rows for long messages, and the top-right STACK —
//! fire a burst and watch simultaneous chips rest one under another,
//! then close rank as each departs.
//!
//! Keys: i info · s success · w warning · e error · n neutral ·
//! l long (wraps) · b burst of three · t theme · q quit.
//!
//! Try: `cargo run --example toasts`
//! Docs: docs/api.md § "Modal + Toast".
//!
//! OWNER: DESIGN.

use std::time::Duration;

use abstracttui::prelude::*;

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("toasts: needs an interactive terminal — skipping cleanly");
        return Ok(());
    }
    // --theme <id> picks the starting theme (docs/theming.md lists them).
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--theme" {
            if let Some(id) = args.next() {
                set_theme_by_id(&id);
            }
        }
    }

    let mut app = App::new(Size::new(90, 26));
    let quitter = app.quitter();
    let overlays = app.overlays();
    app.mount(move |cx| {
        let theme = use_theme(cx);
        let viewport = use_viewport(cx);
        let fired = cx.signal(0u32);
        let next = move || {
            fired.update(|n| *n += 1);
            fired.get()
        };

        let ov = overlays.clone();
        let el = Element::new()
            .style(LayoutStyle::column().padding(Edges::all(1)))
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .shortcut(KeyChord::plain(Key::Char('t')), move |_| {
                toggle_mode();
            })
            .shortcut(KeyChord::plain(Key::Char('i')), {
                let ov = ov.clone();
                move |_| {
                    Toast::info(&ov, cx, viewport.get(), format!("sync #{} queued", next()));
                }
            })
            .shortcut(KeyChord::plain(Key::Char('s')), {
                let ov = ov.clone();
                move |_| {
                    Toast::ok(
                        &ov,
                        cx,
                        viewport.get(),
                        format!("profile #{} saved", next()),
                    );
                }
            })
            .shortcut(KeyChord::plain(Key::Char('w')), {
                let ov = ov.clone();
                move |_| {
                    Toast::warn(
                        &ov,
                        cx,
                        viewport.get(),
                        format!("disk 9{}% full", next() % 10),
                    );
                }
            })
            .shortcut(KeyChord::plain(Key::Char('e')), {
                let ov = ov.clone();
                move |_| {
                    Toast::error(&ov, cx, viewport.get(), format!("push #{} refused", next()));
                }
            })
            .shortcut(KeyChord::plain(Key::Char('n')), {
                let ov = ov.clone();
                move |_| {
                    Toast::show(
                        &ov,
                        cx,
                        viewport.get(),
                        format!("note #{}", next()),
                        Duration::from_secs(3),
                    );
                }
            })
            .shortcut(KeyChord::plain(Key::Char('l')), {
                let ov = ov.clone();
                move |_| {
                    Toast::error(
                        &ov,
                        cx,
                        viewport.get(),
                        "connection to gateway.internal:8443 refused after three \
                         attempts — retrying with exponential backoff",
                    );
                }
            })
            .shortcut(KeyChord::plain(Key::Char('b')), {
                let ov = ov.clone();
                move |_| {
                    let vp = viewport.get();
                    Toast::ok(&ov, cx, vp, "build finished in 42s");
                    Toast::warn(&ov, cx, vp, "3 tests skipped");
                    Toast::info(&ov, cx, vp, "artifacts uploaded");
                }
            });

        el.child(dyn_view(LayoutStyle::default().grow(1.0), move || {
            let t = theme.get().tokens;
            let row = |tone: Tone, label: &str, desc: &str| {
                Element::new()
                    .style(LayoutStyle::row().gap(2))
                    .child(
                        Badge::new(label)
                            .tone(tone)
                            .layout(LayoutStyle::default().w(9))
                            .element(&t)
                            .build(),
                    )
                    .child(text(desc))
                    .build()
            };
            Block::new()
                .border(BorderKind::Rounded)
                .title("toasts — typed, stacked, wrapped")
                .footer("i/s/w/e fire · b burst · l long · n neutral · t theme · q quit")
                .fill(t.surface)
                .layout(
                    LayoutStyle::column()
                        .gap(1)
                        .padding(Edges::all(1))
                        .grow(1.0),
                )
                .child(text(
                    "Each tone wears its semantic ink, a ▌ bar and a glyph; \
                     durations match the news:",
                ))
                .child(row(Tone::Info, "ℹ info", "4 s — something happened (i)"))
                .child(row(Tone::Ok, "✓ ok", "3 s — it worked, move on (s)"))
                .child(row(Tone::Warn, "▲ warn", "6 s — look when you can (w)"))
                .child(row(
                    Tone::Error,
                    "✕ error",
                    "8 s — it failed, stays readable (e)",
                ))
                .child(text(""))
                .child(text(
                    "Simultaneous chips STACK top-right and close rank as each \
                     leaves — press b. Long messages wrap under the text column — \
                     press l.",
                ))
                .element(&t)
                .build()
        }))
        .build()
    })?;
    app.run()
}
