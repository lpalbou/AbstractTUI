//! tree — a file explorer on the `Tree` widget (app-kits 0570).
//!
//! A tree IS the flat list of its visible nodes (the 0570 flatten
//! ruling), so folding edits the window and 10k rows still draw one
//! screenful. Directories here are LAZY branches: the first expand runs
//! the loader (watch `target/` fill in), and the loaded subtree — plus
//! every fold and the selection — is KEYED state in a [`TreeState`], so
//! theme switches and rebuilds change nothing you did.
//!
//! The 0250 gesture split, tree edition: Enter/Space/click on a FOLDER
//! toggle its fold; Enter (or a double-click) on a FILE opens it in the
//! preview pane. Arrows only browse — movement never opens anything.
//!
//! Structure note (worth copying): the preview pane keeps a STABLE
//! focusable wrapper and rebuilds only the text inside it, and the
//! footer is the only region that tracks the focus signals — a `Dyn`
//! that rebuilt the tree on focus change would unmount the very node
//! that just took focus (focus does not survive its subtree).
//!
//! Try:
//!   cargo run --example tree
//!   cargo run --example tree -- --theme rose-pine
//!
//! Keys: ↑/↓ browse · → expand (then: first child) · ← collapse (then:
//! parent) · Enter/Space fold a folder, Enter opens a file · Tab switch
//! pane · t theme · q quit.
//!
//! Docs: src/widgets/tree.rs module docs (the 0570 + 0250 rulings).
//!
//! OWNER: REACT.

use abstracttui::prelude::*;

/// A plausible project: directories as lazy branches (the loader runs
/// on first expand, once per key), files as leaves. Keys are the paths,
/// which is exactly what `on_activate` hands the preview pane.
fn project_nodes() -> Vec<TreeNode> {
    let dir = |path: &'static str, files: &'static [&'static str]| {
        TreeNode::lazy(path, path.rsplit('/').next().unwrap_or(path), move || {
            files
                .iter()
                .map(|f| TreeNode::leaf(format!("{path}/{f}"), *f))
                .collect()
        })
    };
    vec![
        TreeNode::branch(
            "src",
            "src",
            vec![
                dir(
                    "src/widgets",
                    &[
                        "block.rs",
                        "list.rs",
                        "scroll.rs",
                        "table.rs",
                        "tabs.rs",
                        "tree.rs",
                    ],
                ),
                dir("src/ui", &["access.rs", "event.rs", "focus.rs", "view.rs"]),
                TreeNode::leaf("src/lib.rs", "lib.rs"),
                TreeNode::leaf("src/prelude.rs", "prelude.rs"),
            ],
        ),
        dir("docs", &["api.md", "architecture.md", "getting-started.md"]),
        // The big one: expand it and scroll — only a screenful draws.
        TreeNode::lazy("target", "target", || {
            vec![TreeNode::branch(
                "target/debug",
                "debug",
                (0..200)
                    .map(|i| {
                        TreeNode::leaf(
                            format!("target/debug/artifact-{i:03}.o"),
                            format!("artifact-{i:03}.o"),
                        )
                    })
                    .collect(),
            )]
        }),
        TreeNode::leaf("Cargo.toml", "Cargo.toml"),
        TreeNode::leaf("README.md", "README.md"),
    ]
}

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("tree: needs an interactive terminal — skipping cleanly");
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

    let mut app = App::new(Size::new(100, 30));
    let quitter = app.quitter();
    app.mount(move |cx| {
        let theme = use_theme(cx);
        // Durable tree state OUTSIDE the rebuilding board: folds,
        // selection and lazily loaded subtrees survive theme switches.
        let state = TreeState::new(cx);
        let browsing = cx.signal(String::from("src"));
        let opened = cx.signal(String::new());
        let tree_focus = cx.signal(false);
        let preview_focus = cx.signal(false);

        let next_theme = move |_: &mut abstracttui::ui::EventCtx| {
            let all = abstracttui::theme::themes();
            let now = theme.get_untracked().id;
            let i = all
                .iter()
                .position(|t| t.id == now)
                .map_or(0, |i| (i + 1) % all.len());
            set_theme_by_id(all[i].id);
        };

        let pane_style = || LayoutStyle::column().grow(1.0).basis(Dimension::Cells(0));

        Element::new()
            .style(LayoutStyle::column().gap(1).padding(Edges::all(1)))
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .shortcut(KeyChord::plain(Key::Char('t')), next_theme)
            .child(text(
                "tree — browse the hierarchy; folding never opens, opening never folds",
            ))
            // The board rebuilds on THEME only (never on focus or on an
            // open — see the module note), so the focused tree stays
            // mounted while you use it.
            .child(dyn_view_scoped(
                LayoutStyle::row()
                    .gap(1)
                    .grow(1.0)
                    .basis(Dimension::Cells(0)),
                move |scx| {
                    let t = theme.get().tokens;
                    let explorer = Block::new()
                        .title("project")
                        .layout(pane_style())
                        .child(
                            Tree::new(project_nodes())
                                .state(&state)
                                .focus_signal(tree_focus)
                                .on_select(move |k| browsing.set(k))
                                .on_activate(move |k| opened.set(k))
                                .element(scx, &t)
                                .build(),
                        )
                        .element(&t)
                        .build();
                    // STABLE focusable wrapper (Tab reaches it, a click
                    // focuses it); only the text inside rebuilds when a
                    // file opens.
                    let preview_body = Element::new()
                        .style(LayoutStyle::column().grow(1.0))
                        .focusable()
                        .focus_signal(preview_focus)
                        .child(dyn_view(
                            LayoutStyle::column().gap(1).padding(Edges::all(1)),
                            move || {
                                let path = opened.get();
                                let mut col = Element::new()
                                    .style(LayoutStyle::column().gap(1));
                                if path.is_empty() {
                                    col = col
                                        .child(text("nothing open yet"))
                                        .child(text("Enter (or double-click) a file opens it"));
                                } else {
                                    col = col
                                        .child(text(format!("path: {path}")))
                                        .child(text(format!(
                                            "name: {}",
                                            path.rsplit('/').next().unwrap_or(&path)
                                        )))
                                        .child(text("(a real app would read the file here)"));
                                }
                                col.build()
                            },
                        ));
                    let preview = Block::new()
                        .title("preview")
                        .layout(pane_style())
                        .child(preview_body.build())
                        .element(&t)
                        .build();
                    Element::new()
                        .style(
                            LayoutStyle::row()
                                .gap(1)
                                .grow(1.0)
                                .basis(Dimension::Cells(0)),
                        )
                        .child(explorer)
                        .child(preview)
                        .build()
                },
            ))
            // The footer is the ONE region that tracks the focus
            // signals: it holds no focusables, so its rebuild never
            // disturbs the focus it reports.
            .child(dyn_view(LayoutStyle::line(1).shrink(0.0), move || {
                let pane = if preview_focus.get() {
                    "preview"
                } else if tree_focus.get() {
                    "project"
                } else {
                    "none (Tab)"
                };
                text(format!(
                    "» {} · ↑↓ browse · →← fold · Enter open · Tab pane · t theme · q quit · focus: {}",
                    browsing.get(),
                    pane
                ))
            }))
            .build()
    })?;
    app.run()
}
