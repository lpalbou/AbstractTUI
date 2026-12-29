//! SplitPane tests — `#[path]` sibling of split_pane.rs (file-size
//! discipline, the block_tests.rs pattern). Everything goes through the
//! REAL tree + dispatch (`itest_util`): drags ride pointer capture,
//! keyboard rides focus, and the solved-size probe needs `settle` (a
//! bare render only records the size, it never publishes it).

use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use crate::base::{Rect, Size};
use crate::reactive::{RootScope, Signal};
use crate::theme::default_theme;
use crate::ui::UiTree;
use crate::widgets::itest_util::{key, key_mod, mount_widget, mouse, settle};

/// Deepest solved rect under a point — the pane (or divider) that owns
/// that cell.
fn rect_at(tree: &mut UiTree, x: i32, y: i32) -> Rect {
    let id = tree
        .hit_test(crate::base::Point::new(x, y))
        .expect("point inside the tree");
    tree.rect_of(id)
}

/// A vertical split (left | right) filling `size`, position bound to a
/// fresh signal handed back through the stash.
fn mount_vertical(
    size: Size,
    initial: Option<i32>,
    build: impl FnOnce(SplitPane) -> SplitPane,
) -> (Signal<Option<i32>>, RootScope, UiTree) {
    let stash: Rc<RefCell<Option<Signal<Option<i32>>>>> = Rc::default();
    let s2 = stash.clone();
    let (root, mut tree) = mount_widget(size, move |cx| {
        let p = cx.signal(initial);
        *s2.borrow_mut() = Some(p);
        build(SplitPane::vertical(
            crate::ui::Element::new().build(),
            crate::ui::Element::new().build(),
        ))
        .position(p)
        .layout(LayoutStyle::fill())
        .element(cx, &default_theme().tokens)
        .build()
    });
    let _ = settle(&mut tree, size);
    let sig = stash.borrow().expect("signal stashed at mount");
    (sig, root, tree)
}

// 41 wide: 40 available cells + the divider; pos 20 puts the strip at
// x=20 with 20 cells each side.
const SIZE: Size = Size { w: 41, h: 10 };

#[test]
fn drag_moves_the_boundary_and_capture_outlives_the_strip() {
    let (pos, _root, mut tree) = mount_vertical(SIZE, Some(20), |s| s);
    assert_eq!(rect_at(&mut tree, 5, 5), Rect::new(0, 0, 20, 10));
    assert_eq!(rect_at(&mut tree, 30, 5), Rect::new(21, 0, 20, 10));

    // Press ON the strip (moves nothing)…
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 20, 5);
    assert_eq!(pos.get(), Some(20), "a press only takes hold");
    // …then drag to a cell DEEP inside the second pane: the mouse-down
    // capture keeps the gesture on the divider off-strip.
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 30, 5);
    let _ = settle(&mut tree, SIZE);
    assert_eq!(pos.get(), Some(30));
    assert_eq!(rect_at(&mut tree, 5, 5), Rect::new(0, 0, 30, 10));
    assert_eq!(rect_at(&mut tree, 35, 5), Rect::new(31, 0, 10, 10));

    // Back across the whole first pane in one event, release there.
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 10, 5);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 10, 5);
    let _ = settle(&mut tree, SIZE);
    assert_eq!(pos.get(), Some(10));
    assert_eq!(rect_at(&mut tree, 5, 5), Rect::new(0, 0, 10, 10));
    assert_eq!(rect_at(&mut tree, 30, 5), Rect::new(11, 0, 30, 10));
}

#[test]
fn a_bare_drag_with_no_press_never_teleports_the_boundary() {
    let (pos, _root, mut tree) = mount_vertical(SIZE, Some(20), |s| s);
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 20, 5);
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 35, 5);
    assert_eq!(pos.get(), Some(20), "somebody else's gesture");
}

#[test]
fn min_floors_clamp_a_drag_past_either_limit() {
    let (pos, _root, mut tree) = mount_vertical(SIZE, Some(20), |s| s.min_first(5).min_second(7));
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 20, 5);
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 0, 5);
    let _ = settle(&mut tree, SIZE);
    assert_eq!(pos.get(), Some(5), "first floor holds");
    assert_eq!(rect_at(&mut tree, 2, 5).w, 5);

    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 40, 5);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 40, 5);
    let _ = settle(&mut tree, SIZE);
    assert_eq!(pos.get(), Some(33), "second floor holds: 40 available - 7");
    assert_eq!(rect_at(&mut tree, 39, 5).w, 7);
}

#[test]
fn keyboard_arrows_resize_while_the_divider_is_focused_only() {
    let (pos, _root, mut tree) = mount_vertical(SIZE, Some(20), |s| s);
    // The divider is the only focusable here: one Tab reaches it.
    key(&mut tree, Key::Tab);
    let divider = tree.focused().expect("tab reaches the divider");
    assert_eq!(tree.rect_of(divider).w, 1, "focused the 1-cell strip");

    key(&mut tree, Key::Left);
    assert_eq!(pos.get(), Some(19), "arrow nudges by 1");
    key_mod(&mut tree, Key::Left, Mods::SHIFT);
    assert_eq!(pos.get(), Some(14), "shift+arrow nudges by 5");
    key(&mut tree, Key::Right);
    assert_eq!(pos.get(), Some(15));
    key(&mut tree, Key::Up);
    assert_eq!(pos.get(), Some(15), "cross-axis arrows are not ours");

    // Enter collapses the SECOND pane to its floor, Enter restores.
    key(&mut tree, Key::Enter);
    assert_eq!(pos.get(), Some(37), "second at its 3-cell floor");
    key(&mut tree, Key::Enter);
    assert_eq!(pos.get(), Some(15), "and back where it was");

    // Unfocused, arrows resize nothing.
    tree.set_focus(None);
    key(&mut tree, Key::Left);
    assert_eq!(pos.get(), Some(15));
}

#[test]
fn keyboard_nudges_respect_the_floors() {
    let (pos, _root, mut tree) = mount_vertical(SIZE, Some(4), |s| s);
    key(&mut tree, Key::Tab);
    key_mod(&mut tree, Key::Left, Mods::SHIFT);
    assert_eq!(pos.get(), Some(3), "clamped at the default floor, not 4-5");
}

#[test]
fn viewport_resize_reclamps_the_signal_from_the_solved_rect() {
    let (pos, _root, mut tree) = mount_vertical(SIZE, Some(30), |s| s);
    assert_eq!(pos.get(), Some(30));

    // Shrink: 21 wide = 20 available; the second pane's floor (3)
    // pushes the boundary back to 17 — in the SIGNAL, not just paint.
    let small = Size::new(21, 10);
    tree.set_viewport(small);
    let _ = settle(&mut tree, small);
    assert_eq!(pos.get(), Some(17), "resize re-clamped the app's signal");
    assert_eq!(rect_at(&mut tree, 2, 5), Rect::new(0, 0, 17, 10));
    assert_eq!(rect_at(&mut tree, 19, 5), Rect::new(18, 0, 3, 10));

    // Grow again: fixed-first — the first pane HOLDS, the second absorbs.
    tree.set_viewport(SIZE);
    let _ = settle(&mut tree, SIZE);
    assert_eq!(pos.get(), Some(17), "growth never moves the boundary");
    assert_eq!(rect_at(&mut tree, 30, 5).w, 23);
}

#[test]
fn degenerate_viewports_never_panic() {
    let (_pos, _root, mut tree) = mount_vertical(SIZE, Some(20), |s| s.min_first(5).min_second(7));
    for size in [Size::new(6, 4), Size::new(1, 4), Size::new(0, 0)] {
        tree.set_viewport(size);
        let _ = settle(&mut tree, size);
    }
    // 6 wide = 5 available, floors 5+7 cannot both fit: first wins.
    let small = Size::new(6, 4);
    tree.set_viewport(small);
    let _ = settle(&mut tree, small);
    assert_eq!(rect_at(&mut tree, 2, 2).w, 5, "fixed-first degradation");
}

#[test]
fn an_unset_position_solves_to_half_and_backfills_the_signal() {
    let (pos, _root, mut tree) = mount_vertical(SIZE, None, |s| s);
    assert_eq!(rect_at(&mut tree, 5, 5), Rect::new(0, 0, 20, 10));
    assert_eq!(pos.get(), Some(20), "the solved half landed in the signal");
}

#[test]
fn nested_splits_solve_and_children_stay_mounted_across_resizes() {
    let size = Size::new(41, 12);
    let outer: Rc<RefCell<Option<Signal<Option<i32>>>>> = Rc::default();
    let inner: Rc<RefCell<Option<Signal<Option<i32>>>>> = Rc::default();
    let (o2, i2) = (outer.clone(), inner.clone());
    let (_root, mut tree) = mount_widget(size, move |cx| {
        let t = default_theme().tokens;
        let po = cx.signal(Some(20));
        let pi = cx.signal(Some(4));
        *o2.borrow_mut() = Some(po);
        *i2.borrow_mut() = Some(pi);
        let right = SplitPane::horizontal(
            crate::ui::Element::new().build(),
            crate::ui::Element::new().build(),
        )
        .position(pi)
        .element(cx, &t)
        .build();
        SplitPane::vertical(crate::ui::Element::new().build(), right)
            .position(po)
            .layout(LayoutStyle::fill())
            .element(cx, &t)
            .build()
    });
    let _ = settle(&mut tree, size);
    let (po, pi) = (outer.borrow().unwrap(), inner.borrow().unwrap());

    // Inner split solved inside the outer second pane (x 21..41).
    assert_eq!(rect_at(&mut tree, 30, 1), Rect::new(21, 0, 20, 4));
    assert_eq!(rect_at(&mut tree, 30, 8), Rect::new(21, 5, 20, 7));

    // Drag the INNER divider down.
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 30, 4);
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 30, 7);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 30, 7);
    let _ = settle(&mut tree, size);
    assert_eq!(pi.get(), Some(7));
    assert_eq!(rect_at(&mut tree, 30, 1), Rect::new(21, 0, 20, 7));
    assert_eq!(rect_at(&mut tree, 30, 10), Rect::new(21, 8, 20, 4));

    // Focus the inner divider (Tab order: outer strip, then inner),
    // then resize the OUTER split programmatically: the inner subtree
    // must neither remount nor lose focus — state survives.
    key(&mut tree, Key::Tab);
    key(&mut tree, Key::Tab);
    let focused = tree.focused().expect("inner divider focused");
    assert_eq!(tree.rect_of(focused).h, 1, "the ─ strip");
    let count = tree.instance_count();
    po.set(Some(10));
    let _ = settle(&mut tree, size);
    assert_eq!(tree.focused(), Some(focused), "focus survived the resize");
    assert_eq!(tree.instance_count(), count, "no remount across resizes");
    assert_eq!(rect_at(&mut tree, 30, 1), Rect::new(11, 0, 30, 7));
}

#[test]
fn divider_wears_border_at_rest_accent_hovered_border_focus_focused() {
    let t = default_theme().tokens;
    let (_pos, _root, mut tree) = mount_vertical(SIZE, Some(20), |s| s);
    let ink = |tree: &mut UiTree| {
        let frame = settle(tree, SIZE);
        let (glyph, ink, _bg) = frame.cell(crate::base::Point::new(20, 5)).unwrap();
        assert_eq!(glyph, '│', "Separator's vertical vocabulary");
        ink
    };
    assert_eq!(ink(&mut tree), t.border, "rest");
    mouse(&mut tree, MouseKind::Move, 20, 5);
    assert_eq!(ink(&mut tree), t.accent, "hover affordance");
    mouse(&mut tree, MouseKind::Move, 35, 5);
    assert_eq!(ink(&mut tree), t.border, "leave restores");
    key(&mut tree, Key::Tab);
    assert_eq!(ink(&mut tree), t.border_focus, "the focus ring ink");
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 20, 5);
    assert_eq!(ink(&mut tree), t.border_focus, "a drag wears it too");
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 20, 5);
}

#[test]
fn horizontal_divider_draws_the_shelf_glyph() {
    let t = default_theme().tokens;
    let size = Size::new(20, 11);
    let (_root, mut tree) = mount_widget(size, move |cx| {
        SplitPane::horizontal(
            crate::ui::Element::new().build(),
            crate::ui::Element::new().build(),
        )
        .position(cx.signal(Some(5)))
        .layout(LayoutStyle::fill())
        .element(cx, &default_theme().tokens)
        .build()
    });
    let frame = settle(&mut tree, size);
    for x in [0, 10, 19] {
        let (glyph, ink, _bg) = frame.cell(crate::base::Point::new(x, 5)).unwrap();
        assert_eq!(glyph, '─');
        assert_eq!(ink, t.border);
    }
    assert_eq!(rect_at(&mut tree, 10, 2), Rect::new(0, 0, 20, 5));
    assert_eq!(rect_at(&mut tree, 10, 8), Rect::new(0, 6, 20, 5));
}

#[test]
fn divider_reports_an_accessible_label_and_its_cells() {
    let (_pos, _root, mut tree) = mount_vertical(SIZE, Some(20), |s| s);
    let a11y = tree.accessibility_tree_text();
    assert!(
        a11y.contains("\"split divider\" = \"20 cells\""),
        "honest a11y surface: {a11y}"
    );
}

#[test]
fn divider_hover_damages_the_strip_not_the_viewport() {
    // FINDING 4 pin: the hover affordance pays targeted rect damage
    // (the strip's own cells, like its focus edge), never a
    // full-viewport repaint — and the request actually LANDS in the
    // tree's damage store (Enter/Leave are target-only deliveries with
    // no post-dispatch command application).
    let (_pos, _root, mut tree) = mount_vertical(SIZE, Some(20), |s| s);
    let strip = Rect::new(20, 0, 1, 10);
    assert_eq!(rect_at(&mut tree, 20, 5), strip, "the 1-cell divider");
    let _ = tree.take_damage(); // drain mount/settle damage

    // Enter: exactly the strip, nothing else.
    mouse(&mut tree, MouseKind::Move, 20, 5);
    assert_eq!(
        tree.take_damage(),
        vec![strip],
        "enter recolors the strip only"
    );

    // Motion WITHIN the strip: no edge, no damage (zero idle).
    mouse(&mut tree, MouseKind::Move, 20, 6);
    assert_eq!(tree.take_damage(), Vec::<Rect>::new(), "no edge, no damage");

    // Leave: the strip again, never the viewport.
    mouse(&mut tree, MouseKind::Move, 35, 5);
    assert_eq!(
        tree.take_damage(),
        vec![strip],
        "leave recolors the strip only"
    );
}

#[test]
fn collapse_survives_viewport_growth_and_enter_restores() {
    // FINDING 8 pin: collapse is EXPLICIT state. Growing the viewport
    // while collapsed re-parks the divider at the NEW floor (it does
    // not become "almost collapsed"), and the next Enter restores the
    // stored position instead of re-collapsing over it.
    let (pos, _root, mut tree) = mount_vertical(SIZE, Some(15), |s| s);
    key(&mut tree, Key::Tab); // focus the divider
    key(&mut tree, Key::Enter); // collapse: 40 available - 3 floor
    assert_eq!(pos.get(), Some(37), "second pane at its 3-cell floor");

    let big = Size::new(61, 10); // 60 available, new floor edge at 57
    tree.set_viewport(big);
    let _ = settle(&mut tree, big);
    assert_eq!(
        pos.get(),
        Some(57),
        "growth keeps a collapsed split parked at the new floor"
    );

    key(&mut tree, Key::Enter);
    assert_eq!(pos.get(), Some(15), "restored, not re-collapsed");
}

#[test]
fn a_drag_ends_the_collapse() {
    // The explicit flag must CLEAR on a manual move, or the next
    // resize repair would snap the hand-placed boundary back to the
    // floor.
    let (pos, _root, mut tree) = mount_vertical(SIZE, Some(15), |s| s);
    key(&mut tree, Key::Tab);
    key(&mut tree, Key::Enter);
    assert_eq!(pos.get(), Some(37), "collapsed");

    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 37, 5);
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 25, 5);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 25, 5);
    let _ = settle(&mut tree, SIZE);
    assert_eq!(pos.get(), Some(25), "the drag moved the boundary");

    let big = Size::new(61, 10);
    tree.set_viewport(big);
    let _ = settle(&mut tree, big);
    assert_eq!(
        pos.get(),
        Some(25),
        "fixed-first growth holds the dragged position (collapse ended)"
    );
}
