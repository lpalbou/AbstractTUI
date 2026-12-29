//! menu — right-click context menus on list rows.
//!
//! Demonstrates [`List::on_context_menu`] + [`ContextMenu`]: a
//! secondary-button press (or Shift+F10 on the selected row) reports
//! screen-space geometry, and the app opens an owned, keyboard-accessible
//! action menu anchored at the pointer. Actions carry stable keys; the
//! menu clamps/flips at viewport edges, Escape or an outside press
//! dismisses without acting below, and disabled items (Delete on a
//! protected file) render faint and are skipped.
//!
//! Gestures:
//!   right-click a row — open its menu at the pointer
//!   Shift+F10         — open the menu for the selected row
//!   ↑↓ Enter          — move the highlight, commit an action
//!   Escape / outside  — dismiss without acting
//!   q                 — quit
//!
//! Try: `cargo run --example menu` (add `-- --theme rose-pine` to restyle)
//! Docs: docs/api.md § "List — selection vs activation" (the context-menu
//! gesture and `ContextMenu` pairing live there).
//!
//! OWNER: DESIGN.

use abstracttui::prelude::*;

#[derive(Clone)]
struct FileRow {
    name: String,
    size: &'static str,
    protected: bool,
}

fn row(name: &str, size: &'static str, protected: bool) -> FileRow {
    FileRow {
        name: name.to_string(),
        size,
        protected,
    }
}

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("menu: needs an interactive terminal — skipping cleanly");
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

    let mut app = App::new(Size::new(84, 24));
    let quitter = app.quitter();
    let overlays = app.overlays();
    app.mount(move |cx| {
        let theme = use_theme(cx);
        let viewport = use_viewport(cx);
        let files = cx.signal(vec![
            row("notes.md", "4.2 KB", false),
            row("render.rs", "18 KB", false),
            row("system.lock", "0.1 KB", true),
            row("capture.png", "212 KB", false),
            row("backlog.toml", "2.9 KB", false),
        ]);
        let status = cx.signal(String::from(
            "right-click a row (or Shift+F10) to open its menu",
        ));

        Element::new()
            .style(LayoutStyle::column().padding(Edges::all(1)).gap(1))
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .child(dyn_view(
                LayoutStyle::default().grow(1.0).min_h(8),
                move || {
                    let t = theme.get().tokens;
                    let list = files.get();
                    let labels: Vec<String> = list
                        .iter()
                        .map(|f| {
                            let lock = if f.protected { "  · locked" } else { "" };
                            format!("{:<28}{:>8}{lock}", f.name, f.size)
                        })
                        .collect();
                    let ov = overlays.clone();
                    Block::new()
                        .border(BorderKind::Rounded)
                        .title("project files")
                        .footer("right-click · Shift+F10 · q quit")
                        .fill(t.surface)
                        .layout(LayoutStyle::column().grow(1.0))
                        .child(
                            List::new(labels)
                                .on_context_menu(move |req: ListContext| {
                                    let Some(file) = files.get().get(req.index).cloned() else {
                                        return;
                                    };
                                    let ov = ov.clone();
                                    let name = file.name.clone();
                                    let dismissed = name.clone();
                                    let _ = ContextMenu::new([
                                        ContextMenuItem::new("open", "Open").hint("Enter"),
                                        ContextMenuItem::new("rename", "Rename…").hint("F2"),
                                        ContextMenuItem::new("duplicate", "Duplicate"),
                                        ContextMenuItem::new("delete", "Delete")
                                            .hint("Del")
                                            .disabled(file.protected),
                                    ])
                                    .access_label(format!("actions for {name}"))
                                    .overlays(&ov)
                                    .on_action(move |key| match key {
                                        "open" => {
                                            status.set(format!("opened {name}"));
                                            Toast::info(
                                                &ov,
                                                cx,
                                                viewport.get(),
                                                format!("{name} opened"),
                                            );
                                        }
                                        "rename" => {
                                            files.update(|l| {
                                                if let Some(f) = l.get_mut(req.index) {
                                                    f.name = format!("{} (renamed)", f.name);
                                                }
                                            });
                                            status.set(format!("renamed {name}"));
                                        }
                                        "duplicate" => {
                                            files.update(|l| {
                                                if let Some(f) = l.get(req.index).cloned() {
                                                    let copy = FileRow {
                                                        name: format!("copy of {}", f.name),
                                                        ..f
                                                    };
                                                    l.insert(req.index + 1, copy);
                                                }
                                            });
                                            status.set(format!("duplicated {name}"));
                                            Toast::ok(
                                                &ov,
                                                cx,
                                                viewport.get(),
                                                format!("{name} duplicated"),
                                            );
                                        }
                                        "delete" => {
                                            files.update(|l| {
                                                if req.index < l.len() {
                                                    l.remove(req.index);
                                                }
                                            });
                                            status.set(format!("deleted {name}"));
                                            Toast::warn(
                                                &ov,
                                                cx,
                                                viewport.get(),
                                                format!("{name} deleted"),
                                            );
                                        }
                                        other => status.set(format!("unknown action {other}")),
                                    })
                                    .on_dismiss(move |reason| {
                                        if !matches!(reason, DismissReason::Commit) {
                                            status.set(format!(
                                                "menu for {dismissed} dismissed ({reason:?})"
                                            ));
                                        }
                                    })
                                    .open(cx, req.screen_position);
                                })
                                .layout(LayoutStyle::default().grow(1.0))
                                .element(cx, &t)
                                .build(),
                        )
                        .element(&t)
                        .build()
                },
            ))
            .child(dyn_view(LayoutStyle::line(1).shrink(0.0), move || {
                text(format!("status: {}", status.get()))
            }))
            .build()
    })?;
    app.run()
}
