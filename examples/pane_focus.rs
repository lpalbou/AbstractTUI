//! pane_focus — the selected panel, highlighted by the engine.
//!
//! Four panes, one rule: the pane that CONTAINS the keyboard focus
//! wears the ring — `border_focus` ink AND a weight change
//! (`Block::focused_border`: rounded at rest, heavy when selected) —
//! through `Block::focus_within_signal`: the engine keeps one signal
//! true while focus is anywhere inside the pane, and the chrome
//! repaints through damage. No per-pane `dyn_view`, no remount, no
//! focus bookkeeping in app code.
//!
//! The settings pane proves the "anywhere inside" part: it holds THREE
//! focusables (two inputs and a checkbox), and its ring holds steady
//! while Tab moves between them — the one case the older
//! inner-widget `focus_signal` recipe could not express.
//!
//! Navigation is the engine's: Tab/Shift-Tab cycle every focusable;
//! Alt+arrows jump PANES by geometry (`UiTree::focus_next_in`, wired
//! in a few lines at the bottom); and every pane is CLICK-TO-FOCUS
//! (`Block::click_to_focus`) — a press anywhere in a pane, dead space
//! included, selects it, landing on the widget you last used there
//! (`focus_memory`). The footer names the selected pane reactively
//! from the same signals the rings use.
//!
//! Keys: click a pane · Tab/Shift-Tab cycle · Alt+←→↑↓ jump panes ·
//! t theme · q quit.
//!
//! Try: `cargo run --example pane_focus`
//! Docs: docs/api.md § "widgets — the built-in library" (Block) and
//! "ui — elements, views, composition" (focus_within_signal).
//!
//! OWNER: DESIGN.

use abstracttui::prelude::*;

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("pane_focus: needs an interactive terminal — skipping cleanly");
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

    let mut app = App::new(Size::new(100, 28));
    let quitter = app.quitter();
    app.mount(move |cx| {
        let theme = use_theme(cx);
        // One containment signal per pane — the ENGINE writes them.
        let sel_sessions = cx.signal(false);
        let sel_settings = cx.signal(false);
        let sel_notes = cx.signal(false);
        let sel_log = cx.signal(false);
        // Pane content state lives in the mount scope: theme rebuilds
        // keep every value.
        let session = cx.signal(0usize);
        let log_row = cx.signal(0usize);
        let name = cx.signal(String::from("gateway-a"));
        let host = cx.signal(String::from("127.0.0.1:8443"));
        let paged = cx.signal(true);
        let notes = TextAreaState::new(cx);

        Element::new()
            .style(LayoutStyle::column().padding(Edges::all(1)).gap(1))
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .shortcut(KeyChord::plain(Key::Char('t')), move |_| {
                toggle_mode();
            })
            .child(dyn_view_scoped(
                // grow from a zero basis: the board takes the leftover
                // rows and can never crush the status line below it
                // with an inflated intrinsic measure (the ADR-0005
                // pattern; backlog 0185 is the engine-side fix).
                LayoutStyle::default().grow(1.0).basis(Dimension::Cells(0)),
                move |scx| {
                    let t = theme.get().tokens;
                    let pane = |sig: Signal<bool>, title: &str, body: View| {
                        Block::new()
                            .border(BorderKind::Rounded)
                            .focused_border(BorderKind::Heavy)
                            .focus_within_signal(sig)
                            .click_to_focus()
                            .title(title)
                            .fill(t.surface)
                            .layout(LayoutStyle::column().gap(1).grow(1.0))
                            .child(body)
                            .element(&t)
                            // click-to-focus consults the pane's memory:
                            // clicking back in lands where you left off.
                            .focus_memory()
                            .build()
                    };
                    let sessions = List::new(vec![
                        "gateway-a".into(),
                        "indexer".into(),
                        "console".into(),
                        "worker-7".into(),
                    ])
                    .selection(session)
                    .layout(LayoutStyle::default().grow(1.0))
                    .element(scx, &t)
                    .build();
                    let settings = Element::new()
                        .style(LayoutStyle::column().gap(1))
                        .child(
                            TextInput::new()
                                .value(name)
                                .placeholder("service name…")
                                .layout(LayoutStyle::default().h(1))
                                .element(scx, &t)
                                .build(),
                        )
                        .child(
                            TextInput::new()
                                .value(host)
                                .placeholder("host:port…")
                                .layout(LayoutStyle::default().h(1))
                                .element(scx, &t)
                                .build(),
                        )
                        .child(
                            Checkbox::new("page the on-call")
                                .checked(paged)
                                .element(scx, &t)
                                .build(),
                        )
                        .build();
                    let note_pad = TextArea::new()
                        .state(&notes)
                        .placeholder("type anywhere in this pane…")
                        .rows(3, 6)
                        .element(scx, &t)
                        .build();
                    let log = List::new(vec![
                        "12:01 gateway-a accepted 4 conns".into(),
                        "12:02 indexer flushed 1.2k docs".into(),
                        "12:04 worker-7 retried job 881".into(),
                        "12:05 console attached".into(),
                    ])
                    .selection(log_row)
                    .layout(LayoutStyle::default().grow(1.0))
                    .element(scx, &t)
                    .build();
                    Element::new()
                        .style(LayoutStyle::column().gap(1).grow(1.0))
                        .child(
                            Element::new()
                                .style(LayoutStyle::row().gap(2).grow(1.0))
                                .child(pane(sel_sessions, "sessions", sessions))
                                .child(pane(
                                    sel_settings,
                                    "settings — three focusables, one ring",
                                    settings,
                                ))
                                .build(),
                        )
                        .child(
                            Element::new()
                                .style(LayoutStyle::row().gap(2).grow(1.0))
                                .child(pane(sel_notes, "notes", note_pad))
                                .child(pane(sel_log, "log", log))
                                .build(),
                        )
                        .build()
                },
            ))
            .child(dyn_view(LayoutStyle::line(1), move || {
                let selected = if sel_sessions.get() {
                    "sessions"
                } else if sel_settings.get() {
                    "settings"
                } else if sel_notes.get() {
                    "notes"
                } else if sel_log.get() {
                    "log"
                } else {
                    "none"
                };
                text(format!(
                    "selected pane: {selected} · click a pane · tab cycles · alt+arrows jump · t theme · q quit"
                ))
            }))
            .build()
    })?;

    // Spatial pane navigation: Alt + arrows hop focus by GEOMETRY
    // between the focusable widgets (the dashboard wiring). Plain
    // arrows stay with the focused widget — list rows, the caret.
    for (chord_key, dir, name) in [
        (Key::Left, Key::Left, "focus.pane.left"),
        (Key::Right, Key::Right, "focus.pane.right"),
        (Key::Up, Key::Up, "focus.pane.up"),
        (Key::Down, Key::Down, "focus.pane.down"),
    ] {
        let mut tree = app.tree().handle();
        let registered =
            app.actions()
                .register(name, Some(KeyChord::new(Mods::ALT, chord_key)), move || {
                    tree.focus_next_in(dir);
                });
        if !registered {
            eprintln!("pane_focus: action {name} collided — pane nav key missing");
        }
    }
    app.run()
}
