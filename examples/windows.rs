//! windows — desktop-style windows inside the TUI.
//!
//! Three windows over a live status page: drag any window by its header
//! bar, click `─` to minimize (the window collapses to its header),
//! `□` to maximize (drag a maximized window to restore it under the
//! cursor), `✕` to close. Clicking anywhere in a window raises it and
//! keys follow: type in the notes window, raise the feed, click back
//! and type again — input lands where you last clicked. The notes
//! window's text survives minimize → restore (the tree stays mounted).
//!
//! Keys: q quit · t theme · n reopen the notes window.
//!
//! Try: `cargo run --example windows`
//! Docs: docs/api.md § "Windows — movable panels".
//!
//! OWNER: WINDOW (wave 0.14).

use std::time::Duration;

use abstracttui::app::{Window, Windows};
use abstracttui::prelude::*;
use abstracttui::widgets::{Checkbox, Disclosure, Feed, FeedItem, FeedState, TextInput};

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("windows: needs an interactive terminal — skipping cleanly");
        return Ok(());
    }
    // --theme <id> picks the starting theme (docs/theming.md lists them).
    // --software-pointer opts into cell-drawn pointer feedback on
    // terminals without OSC 22 (default off).
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--theme" {
            if let Some(id) = args.next() {
                set_theme_by_id(&id);
            }
        } else if arg == "--software-pointer" {
            abstracttui::app::set_software_pointer(true);
        }
    }

    let mut app = App::new(Size::new(120, 36));
    let overlays = app.overlays();
    let quitter = app.quitter();
    app.mount(move |cx| {
        let theme = use_theme(cx);
        let windows = Windows::new(cx, &overlays);

        // Window 1: a scrolling feed (wheel inside scrolls the window's
        // own world, never the page below).
        let feed = FeedState::new(cx);
        for i in 1..=24 {
            feed.push(
                format!("ln{i}"),
                FeedItem::text(format!("{i:>3}  engine event: frame {} composited", i * 7)),
            );
        }
        Window::new("event feed")
            .at(Rect::new(4, 2, 46, 14))
            .content({
                let feed = feed.clone();
                move |wcx| {
                    dyn_view(LayoutStyle::column().grow(1.0), move || {
                        let t = theme.get().tokens;
                        Element::new()
                            .style(LayoutStyle::column().grow(1.0))
                            .child(
                                Scroll::new(Feed::new(&feed).gap(0).view(wcx))
                                    .scrollbar_auto_hide(true)
                                    .element(wcx, &t)
                                    .build(),
                            )
                            .build()
                    })
                }
            })
            .open(&windows, cx);

        // Window 2: a form — its state survives minimize → restore.
        let open_notes = {
            let windows = windows.clone();
            move |cx: Scope| {
                Window::new("notes")
                    .at(Rect::new(30, 9, 44, 14))
                    .content(move |wcx| {
                        let name = wcx.signal(String::new());
                        let verdict = wcx.signal(String::new());
                        let notify = wcx.signal(false);
                        dyn_view(LayoutStyle::column().grow(1.0), move || {
                            let t = theme.get().tokens;
                            Element::new()
                                .style(LayoutStyle::column().gap(1).padding(Edges::all(1)))
                                .child(text("reviewer"))
                                .child(
                                    TextInput::new()
                                        .value(name)
                                        .placeholder("your name…")
                                        .layout(LayoutStyle::default().w(32).h(1))
                                        .element(wcx, &t)
                                        .build(),
                                )
                                .child(text("verdict"))
                                .child(
                                    TextInput::new()
                                        .value(verdict)
                                        .placeholder("ship / hold…")
                                        .layout(LayoutStyle::default().w(32).h(1))
                                        .element(wcx, &t)
                                        .build(),
                                )
                                .child(
                                    Checkbox::new("notify the channel")
                                        .checked(notify)
                                        .element(wcx, &t)
                                        .build(),
                                )
                                .build()
                        })
                    })
                    .open(&windows, cx)
            }
        };
        let notes = cx.signal(open_notes(cx));

        // Window 3: an animated fold (the 0.14 Disclosure motion
        // parameter) living inside a window.
        Window::new("health")
            .at(Rect::new(76, 4, 42, 16))
            .content(move |wcx| {
                dyn_view(LayoutStyle::column().grow(1.0), move || {
                    let t = theme.get().tokens;
                    Element::new()
                        .style(LayoutStyle::column().gap(1).padding(Edges::all(1)))
                        .child(text("compositor: 60fps · presenter: ansi"))
                        .child(text("damage: 3 rects · timers: 0 armed"))
                        .child(
                            Disclosure::text(
                                "details (animated fold)",
                                "quantizer: idle\ncompositor: steady\n\
                                 presenter: truecolor\ndamage: coalesced\n\
                                 timers: none armed\nworkers: 2 idle",
                            )
                            .motion(Duration::from_millis(160))
                            .initially_folded(true)
                            .element(wcx, &t)
                            .build(),
                        )
                        .build()
                })
            })
            .open(&windows, cx);

        let status = {
            let windows = windows.clone();
            dyn_view(
                LayoutStyle::default()
                    .width(Dimension::Percent(1.0))
                    .height(Dimension::Cells(1)),
                move || {
                    let n = windows.len();
                    let active = windows.active().get();
                    Element::new()
                        .style(LayoutStyle::default().width(Dimension::Percent(1.0)))
                        .child(text(format!(
                            "windows: {n} open · active #{active} · drag headers · 2×click = max · ─ □ ✕ · q quit · t theme · n notes"
                        )))
                        .build()
                },
            )
        };

        Element::new()
            .style(LayoutStyle::column().padding(Edges::all(1)).gap(1))
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .shortcut(KeyChord::plain(Key::Char('t')), move |_| {
                toggle_mode();
            })
            .shortcut(KeyChord::plain(Key::Char('n')), {
                let open_notes = open_notes.clone();
                move |_| {
                    if !notes.get_untracked().is_open() {
                        notes.set(open_notes(cx));
                    }
                }
            })
            .child(text("the page below the windows — click a header and drag"))
            .child(status)
            .build()
    })?;

    app.run()
}
