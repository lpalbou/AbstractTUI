//! splits — a resizable workspace: nested SplitPanes, draggable dividers.
//!
//! One vertical split (sessions | work) whose RIGHT side is another
//! split (notes / log) — nesting is ordinary composition, each split is
//! just an element. The dividers are 1-cell strips: drag one with the
//! mouse (mouse-down captures, so the resize keeps following the
//! pointer after it leaves the strip), or Tab onto one and nudge with
//! the arrows (Shift+arrow jumps 5 cells, Enter collapses the second
//! pane to its floor and back). Floors keep every pane usable; a
//! terminal resize re-clamps from the solved rect.
//!
//! Both split positions are app-owned `Signal<Option<i32>>`s created
//! OUTSIDE the themed rebuild: press `t` and every pane restyles while
//! both boundaries stay exactly where you put them — the state an app
//! would save/restore is those two integers (`None` = unset, the split
//! takes half and backfills). The footer reads one of them live. Panes are engine-highlighted (`focus_within_signal` +
//! `focused_border`) and CLICK-TO-FOCUS: press anywhere in a pane to
//! select it.
//!
//! Keys: drag a divider · Tab/Shift-Tab cycle (dividers included) ·
//! ←→/↑↓ resize a focused divider · Enter collapse · t theme · q quit.
//!
//! Try: `cargo run --example splits`
//! Docs: docs/api.md § "widgets — the built-in library" (SplitPane).
//!
//! OWNER: REACT.

use abstracttui::prelude::*;

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("splits: needs an interactive terminal — skipping cleanly");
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
        // Split positions: app-owned, OUTSIDE the theme rebuild — they
        // persist across `t`, and they are what an app would persist.
        // Cells of the FIRST pane; None = unset (take half, backfill).
        let split_main = cx.signal(Some(30));
        let split_right = cx.signal(None);
        // One containment signal per pane — the ENGINE writes them.
        let sel_sessions = cx.signal(false);
        let sel_notes = cx.signal(false);
        let sel_log = cx.signal(false);
        // Pane content state lives in the mount scope too: dragging a
        // divider never remounts a pane, and theme rebuilds keep values.
        let session = cx.signal(0usize);
        let log_row = cx.signal(0usize);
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
                        "archiver".into(),
                    ])
                    .selection(session)
                    .layout(LayoutStyle::default().grow(1.0))
                    .element(scx, &t)
                    .build();
                    let editor = TextArea::new()
                        .state(&notes)
                        .placeholder("notes — type here, then drag a divider: the pane resizes, the text stays…")
                        .rows(3, 12)
                        .element(scx, &t)
                        .build();
                    let log = List::new(vec![
                        "12:01 gateway-a accepted 4 conns".into(),
                        "12:02 indexer flushed 1.2k docs".into(),
                        "12:04 worker-7 retried job 881".into(),
                        "12:05 console attached".into(),
                        "12:06 archiver sealed segment 12".into(),
                    ])
                    .selection(log_row)
                    .layout(LayoutStyle::default().grow(1.0))
                    .element(scx, &t)
                    .build();
                    // The right side is ITSELF a split — nesting is just
                    // composition (notes over the log, a `─` divider).
                    let right = SplitPane::horizontal(
                        pane(sel_notes, "notes", editor),
                        pane(sel_log, "log", log),
                    )
                    .position(split_right)
                    .min_first(5)
                    .min_second(4)
                    .element(scx, &t)
                    .build();
                    SplitPane::vertical(pane(sel_sessions, "sessions", sessions), right)
                        .position(split_main)
                        .min_first(14)
                        .min_second(24)
                        .element(scx, &t)
                        .build()
                },
            ))
            .child(dyn_view(LayoutStyle::line(1), move || {
                // 98 columns: the board's padding leaves 98 at the
                // 100-col demo size — every hint stays visible.
                text(format!(
                    "sessions {} cells · drag dividers · tab cycles · arrows resize · enter collapse · t theme · q quit",
                    split_main.get().unwrap_or(0)
                ))
            }))
            .build()
    })?;
    app.run()
}
