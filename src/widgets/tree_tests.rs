//! Tree tests (split file for the size budget — same crate-private
//! module as `tree.rs` via `#[path]`): the flatten under fold toggles,
//! the file-explorer keyboard vocabulary, the 0250 gesture split
//! (branch toggles, leaf activates), lazy-children load-once, keyed
//! state surviving a data rebuild, and windowed drawing at 10k nodes.

use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use crate::base::{Point, Size};
use crate::layout::{Dimension, Style as LayoutStyle};
use crate::theme::default_theme;
use crate::ui::{MouseButton, MouseKind, View};
use crate::widgets::itest_util::{key, mount_widget, mouse, render, settle};

fn wrap(inner: Element) -> View {
    Element::new()
        .style(
            LayoutStyle::default()
                .width(Dimension::Percent(1.0))
                .height(Dimension::Percent(1.0)),
        )
        .child(inner.build())
        .build()
}

/// src/ (widgets/ (list.rs), main.rs), README.md — three levels, keys
/// shaped like paths so assertions read naturally.
fn sample_nodes() -> Vec<TreeNode> {
    vec![
        TreeNode::branch(
            "src",
            "src",
            vec![
                TreeNode::branch(
                    "src/widgets",
                    "widgets",
                    vec![TreeNode::leaf("src/widgets/list.rs", "list.rs")],
                ),
                TreeNode::leaf("src/main.rs", "main.rs"),
            ],
        ),
        TreeNode::leaf("README.md", "README.md"),
    ]
}

const SIZE: Size = Size { w: 24, h: 8 };

#[test]
fn flatten_respects_expansion() {
    let t = default_theme().tokens;
    let (_root, mut tree) =
        mount_widget(SIZE, |cx| wrap(Tree::new(sample_nodes()).element(cx, &t)));
    let c = render(&mut tree, SIZE);
    // Collapsed: two visible rows, the branch wears the fold glyph.
    assert!(c.row_text(0).contains("▸ src"), "{:?}", c.row_text(0));
    assert!(c.row_text(1).contains("README.md"));
    assert!(!c.row_text(1).contains("widgets"), "children hidden");

    key(&mut tree, crate::ui::Key::Tab); // focus the tree
    key(&mut tree, crate::ui::Key::Right); // expand src
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(0).contains("▾ src"), "open glyph");
    // Children indented one level (2 cells), in document order.
    assert!(c.row_text(1).contains("▸ widgets"), "{:?}", c.row_text(1));
    assert!(c.row_text(2).contains("main.rs"));
    assert!(c.row_text(3).contains("README.md"));

    key(&mut tree, crate::ui::Key::Left); // collapse src
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(0).contains("▸ src"));
    assert!(c.row_text(1).contains("README.md"), "window re-shrank");
}

#[test]
fn keyboard_vocabulary_right_expands_left_collapses_then_parents() {
    let t = default_theme().tokens;
    let picked: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let p = picked.clone();
    let (_root, mut tree) = mount_widget(SIZE, |cx| {
        wrap(
            Tree::new(sample_nodes())
                .on_select(move |k| p.borrow_mut().push(k))
                .element(cx, &t),
        )
    });
    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::Right); // expand src (selection stays)
    assert!(picked.borrow().is_empty(), "expand is not a selection move");
    key(&mut tree, crate::ui::Key::Right); // step INTO src -> widgets
    key(&mut tree, crate::ui::Key::Right); // expand widgets
    key(&mut tree, crate::ui::Key::Right); // step into -> list.rs
    key(&mut tree, crate::ui::Key::Left); // leaf: jump to parent (widgets)
    key(&mut tree, crate::ui::Key::Left); // collapse widgets (stays put)
    key(&mut tree, crate::ui::Key::Left); // collapsed branch: to parent src
    key(&mut tree, crate::ui::Key::Down); // browse down -> widgets
    assert_eq!(
        *picked.borrow(),
        vec![
            "src/widgets",
            "src/widgets/list.rs",
            "src/widgets",
            "src",
            "src/widgets",
        ]
    );
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(1).contains("▸ widgets"), "collapse landed");
}

#[test]
fn leaf_enter_activates_once_and_branch_enter_toggles_without_activating() {
    let t = default_theme().tokens;
    let activated: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let a = activated.clone();
    let (_root, mut tree) = mount_widget(SIZE, |cx| {
        wrap(
            Tree::new(sample_nodes())
                .on_activate(move |k| a.borrow_mut().push(k))
                .element(cx, &t),
        )
    });
    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::Enter); // branch: TOGGLE, never activate
    assert!(activated.borrow().is_empty(), "branch Enter toggled only");
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(1).contains("widgets"), "Enter expanded src");

    key(&mut tree, crate::ui::Key::Down); // widgets
    key(&mut tree, crate::ui::Key::Down); // main.rs (leaf)
    key(&mut tree, crate::ui::Key::Enter);
    assert_eq!(
        *activated.borrow(),
        vec!["src/main.rs"],
        "leaf Enter fires activate exactly once"
    );

    key(&mut tree, crate::ui::Key::Up);
    key(&mut tree, crate::ui::Key::Up); // back on src
    key(&mut tree, crate::ui::Key::Char(' ')); // Space coincides on branches
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(1).contains("README.md"), "Space re-collapsed");
    assert_eq!(activated.borrow().len(), 1, "no activation from the toggle");
}

#[test]
fn lazy_children_closure_runs_on_first_expand_only() {
    let t = default_theme().tokens;
    let loads = Rc::new(RefCell::new(0u32));
    let l = loads.clone();
    let (_root, mut tree) = mount_widget(SIZE, |cx| {
        let l = l.clone();
        wrap(
            Tree::new(vec![TreeNode::lazy("dir", "dir", move || {
                *l.borrow_mut() += 1;
                vec![TreeNode::leaf("dir/a.txt", "a.txt")]
            })])
            .element(cx, &t),
        )
    });
    let c = render(&mut tree, SIZE);
    assert_eq!(*loads.borrow(), 0, "nothing loads before the first expand");
    assert!(
        c.row_text(0).contains("▸ dir"),
        "lazy branch shows the fold"
    );

    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::Right); // first expand: load now
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(1).contains("a.txt"));
    assert_eq!(*loads.borrow(), 1);

    key(&mut tree, crate::ui::Key::Left); // collapse
    key(&mut tree, crate::ui::Key::Right); // re-expand: cache, not closure
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(1).contains("a.txt"), "cached subtree came back");
    assert_eq!(*loads.borrow(), 1, "the loader ran exactly once");
}

#[test]
fn keyed_state_survives_a_data_rebuild() {
    let t = default_theme().tokens;
    let mut version_probe = None;
    let mut state_probe = None;
    let (_root, mut tree) = mount_widget(SIZE, |cx| {
        let version = cx.signal(0u32);
        version_probe = Some(version);
        let state = TreeState::new(cx);
        state_probe = Some(state.clone());
        crate::ui::dyn_view(
            LayoutStyle::default()
                .width(Dimension::Percent(1.0))
                .height(Dimension::Percent(1.0)),
            move || {
                // v1 inserts a new root node at the FRONT: every index
                // shifts, only the keys stay.
                let mut nodes = sample_nodes();
                if version.get() > 0 {
                    nodes.insert(0, TreeNode::leaf("CHANGELOG.md", "CHANGELOG.md"));
                }
                wrap(Tree::new(nodes).state(&state).element(cx, &t))
            },
        )
    });
    let state = state_probe.expect("probe set");
    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::Right); // expand src
    key(&mut tree, crate::ui::Key::Down); // select widgets
    assert_eq!(state.selection_key().get_untracked(), "src/widgets");

    version_probe.expect("probe set").set(1); // the data refresh
    crate::reactive::flush_effects();
    tree.layout();
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(0).contains("CHANGELOG.md"), "new data landed");
    assert!(
        c.row_text(2).contains("widgets"),
        "fold state survived: src is still open ({:?})",
        c.row_text(2)
    );
    assert_eq!(
        state.selection_key().get_untracked(),
        "src/widgets",
        "selection key survived the rebuild"
    );
    // The SAME logical row is highlighted at its NEW index (shifted by
    // the inserted root node): the selection pair fills its body cells.
    assert_eq!(
        c.cell(Point::new(0, 2)).unwrap().2,
        t.selection_bg,
        "selected row re-found by key"
    );
    assert!(state.is_expanded("src"));
}

#[test]
fn click_toggles_a_branch_and_double_click_activates_a_leaf() {
    let t = default_theme().tokens;
    let activated: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let a = activated.clone();
    let (_root, mut tree) = mount_widget(SIZE, |cx| {
        wrap(
            Tree::new(sample_nodes())
                .on_activate(move |k| a.borrow_mut().push(k))
                .element(cx, &t),
        )
    });
    let t0 = std::time::Instant::now();
    crate::ui::set_event_time(Some(t0));
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 1, 0); // branch row
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(0).contains("▾ src"), "click toggled the fold");
    assert!(
        activated.borrow().is_empty(),
        "branch click never activates"
    );

    // A fresh chain on the leaf: click 1 selects, click 2 activates.
    crate::ui::set_event_time(Some(t0 + std::time::Duration::from_millis(600)));
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 1, 2); // main.rs
    assert!(activated.borrow().is_empty(), "click 1 selects only");
    crate::ui::set_event_time(Some(t0 + std::time::Duration::from_millis(700)));
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 1, 2);
    assert_eq!(
        *activated.borrow(),
        vec!["src/main.rs"],
        "double-click on the selected leaf activates exactly once"
    );
    crate::ui::set_event_time(None);
}

#[test]
fn ten_thousand_nodes_draw_one_screenful() {
    let t = default_theme().tokens;
    let size = Size::new(24, 6);
    let (_root, mut tree) = mount_widget(size, |cx| {
        let state = TreeState::new(cx);
        state.set_expanded("big", true);
        let kids = (0..10_000)
            .map(|i| TreeNode::leaf(format!("big/{i}"), format!("leaf {i}")))
            .collect();
        wrap(
            Tree::new(vec![TreeNode::branch("big", "big", kids)])
                .state(&state)
                .element(cx, &t),
        )
    });
    let c = render(&mut tree, size);
    assert!(c.row_text(0).contains("▾ big"));
    assert!(c.row_text(1).contains("leaf 0"));
    assert_eq!(
        c.cell(Point::new(23, 0)).unwrap().0,
        '█',
        "overflowing tree shows the scrollbar thumb at the top"
    );

    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::End); // select the last visible node
    let c = render(&mut tree, size);
    assert!(
        c.row_text(5).contains("leaf 9999"),
        "End scrolled the window to the tail: {:?}",
        c.row_text(5)
    );
    assert!(
        !c.row_text(0).contains("big"),
        "the branch row scrolled out — only the window drew"
    );
    assert_eq!(
        c.cell(Point::new(23, 5)).unwrap().0,
        '█',
        "thumb rides at the bottom"
    );
}

/// Regression (review finding 1, HIGH): a lazy loader that writes its
/// own `TreeState` — the auto-expand recipe the `lazy()` doc invites —
/// must not panic. The old build held the fold-set borrow across the
/// loader (RefCell double-borrow), and a synchronous write would
/// re-enter the running computation (the flush-re-entry "dependency
/// cycle" class). Both entry paths run here: the FIRST build (outside
/// any flush — a pre-expanded branch at mount) and a gesture expand
/// (inside a flush). The deferred write lands by the next frame.
#[test]
fn a_loader_writing_its_tree_state_defers_and_lands_next_frame() {
    let t = default_theme().tokens;
    let mut state_probe = None;
    let (_root, mut tree) = mount_widget(SIZE, |cx| {
        let state = TreeState::new(cx);
        state_probe = Some(state.clone());
        // Expanded BEFORE mount: the mount build (no flush running)
        // executes this loader — the harsher of the two entry paths.
        state.set_expanded("dir", true);
        let s1 = state.clone();
        let s2 = state.clone();
        wrap(
            Tree::new(vec![
                TreeNode::lazy("dir", "dir", move || {
                    s1.set_expanded("dir/sub", true);
                    vec![TreeNode::branch(
                        "dir/sub",
                        "sub",
                        vec![TreeNode::leaf("dir/sub/a.txt", "a.txt")],
                    )]
                }),
                TreeNode::lazy("dir2", "dir2", move || {
                    s2.set_expanded("dir2/sub2", true);
                    vec![TreeNode::branch(
                        "dir2/sub2",
                        "sub2",
                        vec![TreeNode::leaf("dir2/sub2/b.txt", "b.txt")],
                    )]
                }),
            ])
            .state(&state)
            .element(cx, &t),
        )
    });
    let state = state_probe.expect("probe set");
    // The loader ran during the mount build and nothing panicked; its
    // write is DEFERRED, not applied mid-flatten.
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(0).contains("▾ dir"), "{:?}", c.row_text(0));
    assert!(c.row_text(1).contains("▸ sub"), "{:?}", c.row_text(1));
    assert!(
        !state.is_expanded("dir/sub"),
        "the loader's write defers past the running flatten"
    );
    // By the next frame (the zero-delay drain timer) it has landed.
    let c = settle(&mut tree, SIZE);
    assert!(state.is_expanded("dir/sub"));
    assert!(c.row_text(1).contains("▾ sub"), "{:?}", c.row_text(1));
    assert!(c.row_text(2).contains("a.txt"), "{:?}", c.row_text(2));

    // Entry path 2: a GESTURE expand (flatten inside the flush).
    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::Down); // sub
    key(&mut tree, crate::ui::Key::Down); // a.txt
    key(&mut tree, crate::ui::Key::Down); // dir2
    key(&mut tree, crate::ui::Key::Right); // expand: loader runs, writes
    assert!(!state.is_expanded("dir2/sub2"), "deferred again");
    let c = settle(&mut tree, SIZE);
    assert!(state.is_expanded("dir2/sub2"));
    assert!(c.row_text(5).contains("b.txt"), "{:?}", c.row_text(5));
}

/// Regression (review finding 2, HIGH): an EXTERNAL fold write while
/// scrolled deep leaves the offset signal past the new flatten (only
/// gestures re-clamp it). The draw clamps its window locally, so
/// hit-testing must clamp the SAME way — the click below used to
/// compute row ≈ 9995 ≥ total, hit nothing, and still eat the press
/// (dead clicks and dead hover until a wheel or key self-healed).
#[test]
fn click_lands_after_external_collapse_under_deep_scroll() {
    let t = default_theme().tokens;
    let size = Size::new(24, 6);
    let mut state_probe = None;
    let (_root, mut tree) = mount_widget(size, |cx| {
        let state = TreeState::new(cx);
        state.set_expanded("big", true);
        state_probe = Some(state.clone());
        let kids = (0..10_000)
            .map(|i| TreeNode::leaf(format!("big/{i}"), format!("leaf {i}")))
            .collect();
        wrap(
            Tree::new(vec![TreeNode::branch("big", "big", kids)])
                .state(&state)
                .element(cx, &t),
        )
    });
    let state = state_probe.expect("probe set");
    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::End); // scroll deep into the tail
    assert!(state.inner.offset.get_untracked() > 9_000, "scrolled deep");
    state.collapse_all(); // external write: nothing re-clamps the offset
    crate::reactive::flush_effects();
    let c = render(&mut tree, size);
    assert!(c.row_text(0).contains("▸ big"), "{:?}", c.row_text(0));
    // The click must hit the row WHERE IT DREW (row 0), not row ~9995.
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 1, 0);
    assert!(
        state.is_expanded("big"),
        "the click toggled the drawn branch row"
    );
    assert_eq!(state.selection_key().get_untracked(), "big");
}

/// Regression (review finding 3): the flatten is MEMOIZED on the fold
/// set — a pure hover crossing or wheel tick re-renders the window
/// without re-running the clone-everything flatten; a fold write still
/// re-flattens (and is the only thing that does).
#[test]
fn hover_and_wheel_do_not_rerun_the_flatten() {
    let t = default_theme().tokens;
    let size = Size::new(24, 6);
    let mut state_probe = None;
    let (_root, mut tree) = mount_widget(size, |cx| {
        let state = TreeState::new(cx);
        state.set_expanded("big", true);
        state_probe = Some(state.clone());
        let kids = (0..20)
            .map(|i| TreeNode::leaf(format!("big/{i}"), format!("leaf {i}")))
            .collect();
        wrap(
            Tree::new(vec![TreeNode::branch("big", "big", kids)])
                .state(&state)
                .element(cx, &t),
        )
    });
    let state = state_probe.expect("probe set");
    render(&mut tree, size);
    let flattens = state.inner.flattens.get();
    // Hover crossings re-render (hover is tracked) but reuse the rows.
    mouse(&mut tree, MouseKind::Move, 1, 1);
    mouse(&mut tree, MouseKind::Move, 1, 2);
    let c = render(&mut tree, size);
    assert_eq!(
        c.cell(Point::new(4, 2)).unwrap().1,
        t.accent,
        "hover still renders (accent ink on the hovered label)"
    );
    assert_eq!(
        state.inner.flattens.get(),
        flattens,
        "a hover crossing never re-flattens"
    );
    // A wheel tick scrolls (offset is tracked) — still no re-flatten.
    mouse(&mut tree, MouseKind::ScrollDown, 1, 2);
    render(&mut tree, size);
    assert_eq!(
        state.inner.flattens.get(),
        flattens,
        "a wheel tick never re-flattens"
    );
    // A fold write is the one thing that invalidates the memo.
    state.set_expanded("big", false);
    crate::reactive::flush_effects();
    let c = render(&mut tree, size);
    assert!(c.row_text(0).contains("▸ big"), "{:?}", c.row_text(0));
    assert_eq!(
        state.inner.flattens.get(),
        flattens + 1,
        "a fold write re-flattens exactly once"
    );
}

/// Regression (review finding 5): `toggle` resolves the selection
/// through `settle_index` like draw/keyboard/access do. After a data
/// refresh vanishes the selection key, the highlight settles to its
/// remembered slot; collapsing the branch it settled on must re-anchor
/// the selection signal to that branch — never leave it naming a node
/// that no longer exists (the toggle's own contract).
#[test]
fn collapse_with_a_vanished_selection_key_reanchors_to_the_branch() {
    let t = default_theme().tokens;
    let mut version_probe = None;
    let mut state_probe = None;
    let (_root, mut tree) = mount_widget(SIZE, |cx| {
        let version = cx.signal(0u32);
        version_probe = Some(version);
        let state = TreeState::new(cx);
        state.set_expanded("a", true);
        state.set_expanded("b", true);
        state_probe = Some(state.clone());
        crate::ui::dyn_view(
            LayoutStyle::default()
                .width(Dimension::Percent(1.0))
                .height(Dimension::Percent(1.0)),
            move || {
                // v1 removes a2 — the selected key vanishes.
                let mut a_kids = vec![TreeNode::leaf("a/a1", "a1")];
                if version.get() == 0 {
                    a_kids.push(TreeNode::leaf("a/a2", "a2"));
                }
                let nodes = vec![
                    TreeNode::branch("a", "a", a_kids),
                    TreeNode::branch("b", "b", vec![TreeNode::leaf("b/b1", "b1")]),
                    TreeNode::leaf("c", "c"),
                ];
                wrap(Tree::new(nodes).state(&state).element(cx, &t))
            },
        )
    });
    let state = state_probe.expect("probe set");
    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::Down); // a1
    key(&mut tree, crate::ui::Key::Down); // a2
    assert_eq!(state.selection_key().get_untracked(), "a/a2");

    version_probe.expect("probe set").set(1); // the refresh vanishes a/a2
    crate::reactive::flush_effects();
    tree.layout();
    key(&mut tree, crate::ui::Key::Tab); // the rebuild dropped focus
                                         // flat: a, a1, b, b1, c — the vanished key settles to its slot,
                                         // row 2, which is the expanded branch "b". Collapse it.
    key(&mut tree, crate::ui::Key::Enter);
    assert_eq!(
        state.selection_key().get_untracked(),
        "b",
        "the fold re-anchored the settled selection to the branch key"
    );
    let c = render(&mut tree, SIZE);
    assert!(c.row_text(2).contains("▸ b"), "{:?}", c.row_text(2));
    assert_eq!(
        c.cell(Point::new(0, 2)).unwrap().2,
        t.selection_bg,
        "the highlight stayed on the branch instead of teleporting"
    );
}

/// The persistence read (API review): sorted, so the saved form is
/// deterministic run to run.
#[test]
fn expanded_keys_enumerates_sorted() {
    let (root, ()) = crate::reactive::create_root(|cx| {
        let state = TreeState::new(cx);
        state.set_expanded("b", true);
        state.set_expanded("a", true);
        state.set_expanded("c", true);
        state.set_expanded("b", false);
        assert_eq!(
            state.expanded_keys(),
            vec!["a".to_string(), "c".to_string()]
        );
        assert!(state.is_expanded("a"));
        assert!(!state.is_expanded("b"));
    });
    root.dispose();
}

/// Regression, the 0250 crash class: an `on_activate` that disposes the
/// surrounding scope must not panic — all Tree bookkeeping lands first.
#[test]
fn on_activate_may_dispose_the_trees_scope() {
    let t = default_theme().tokens;
    let mut tree = crate::ui::UiTree::new(SIZE);
    let (root, ()) = crate::reactive::create_root(|cx| {
        let modal_cx = cx.child();
        let view = wrap(
            Tree::new(vec![TreeNode::leaf("only", "only")])
                .on_activate(move |_| modal_cx.dispose())
                .element(modal_cx, &t),
        );
        tree.mount(modal_cx, view);
    });
    tree.layout();
    key(&mut tree, crate::ui::Key::Tab);
    key(&mut tree, crate::ui::Key::Enter); // activate -> dispose, mid-dispatch
    assert_eq!(tree.instance_count(), 0, "subtree unmounted by dispose");
    root.dispose();
}
