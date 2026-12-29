//! Block tests — `#[path]` sibling of block.rs (file-size discipline,
//! the disclosure_tests.rs pattern). The draw-only surface tests ride
//! DESIGN's `test_util::draw_into` (root draw closure in isolation);
//! the close affordance is interactive and goes through the REAL tree +
//! dispatch (`itest_util`), app-kits 0605.

use super::*;
use crate::base::Size;
use crate::theme::default_theme;
use crate::widgets::itest_util::{click, key, mount_widget, mouse, render};
use crate::widgets::test_util::{draw_into, row};

const SIZE: Size = Size { w: 20, h: 5 };

#[test]
fn rounded_border_with_left_title() {
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::Rounded)
        .title("Log")
        .element(&t);
    let c = draw_into(view, SIZE);
    assert_eq!(row(&c, 0), format!("╭ Log {}╮", "─".repeat(13)));
    assert_eq!(row(&c, 4), format!("╰{}╯", "─".repeat(18)));
    assert_eq!(c.cell(crate::base::Point::new(0, 2)).unwrap().0, '│');
    // Border color is the border token; title is muted.
    assert_eq!(
        c.cell(crate::base::Point::new(5, 0)).unwrap().1,
        t.text_muted
    );
    assert_eq!(c.cell(crate::base::Point::new(0, 0)).unwrap().1, t.border);
}

#[test]
fn focus_ring_switches_to_border_focus() {
    let t = default_theme().tokens;
    let view = Block::new().focused(true).element(&t);
    let c = draw_into(view, SIZE);
    assert_eq!(
        c.cell(crate::base::Point::new(0, 0)).unwrap().1,
        t.border_focus
    );
}

#[test]
fn fill_paints_interior_and_none_border_draws_nothing() {
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::None)
        .fill(t.surface)
        .element(&t);
    let c = draw_into(view, SIZE);
    assert_eq!(row(&c, 0).trim(), "");
    assert_eq!(c.cell(crate::base::Point::new(3, 2)).unwrap().2, t.surface);
}

#[test]
fn title_truncates_and_double_heavy_render() {
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::Double)
        .title("A very long title that cannot possibly fit")
        .element(&t);
    let c = draw_into(view, Size::new(12, 3));
    let top = row(&c, 0);
    assert!(top.starts_with('╔') && top.ends_with('╗'), "{top:?}");
    assert!(top.contains(" A very l "), "truncated to the run: {top:?}");

    let view = Block::new().border(BorderKind::Heavy).element(&t);
    let c = draw_into(view, Size::new(4, 2));
    assert_eq!(row(&c, 0), "┏━━┓");
    assert_eq!(row(&c, 1), "┗━━┛");
}

#[test]
fn footer_rides_the_bottom_stroke() {
    let t = default_theme().tokens;
    let view = Block::new().title("Log").footer("q quit").element(&t);
    let c = draw_into(view, SIZE);
    let bottom = row(&c, 4);
    // Default Right: hugs the bottom-right corner, padded like a title.
    assert_eq!(
        bottom,
        format!("└{} q quit ┘", "─".repeat(10)),
        "{bottom:?}"
    );
    assert_eq!(
        c.cell(crate::base::Point::new(14, 4)).unwrap().1,
        t.text_muted,
        "footer wears the title ink"
    );
    // Center + truncation obey the title rules on the bottom stroke.
    let view = Block::new()
        .footer("center")
        .footer_align(TitleAlign::Center)
        .element(&t);
    let c = draw_into(view, Size::new(14, 3));
    assert_eq!(row(&c, 2), "└── center ──┘");
    let view = Block::new()
        .footer("a footer far too long to fit")
        .element(&t);
    let c = draw_into(view, Size::new(12, 3));
    assert!(
        row(&c, 2).contains(" a footer "),
        "truncated to the stroke: {:?}",
        row(&c, 2)
    );
    // One-row frames have no bottom stroke: nothing to ride, no panic.
    let view = Block::new().footer("x").element(&t);
    let c = draw_into(view, Size::new(8, 1));
    assert!(!row(&c, 0).contains('x'), "{:?}", row(&c, 0));
}

#[test]
fn dashed_border_renders() {
    let t = default_theme().tokens;
    let view = Block::new().border(BorderKind::Dashed).element(&t);
    let c = draw_into(view, Size::new(4, 2));
    assert_eq!(row(&c, 0), "┌┄┄┐");
    assert_eq!(row(&c, 1), "└┄┄┘");
}

#[test]
fn shadow_strip_lifts_the_panel() {
    let t = default_theme().tokens;
    let view = Block::new()
        .fill(t.surface)
        .shadow(t.shadow_ground)
        .element(&t);
    let c = draw_into(view, Size::new(10, 4));
    // Half-block ink hugging the panel: ▌ down the right edge, ▀ along
    // the bottom, ▛ joining them at the corner — fg wears the shadow
    // ground, bg is left alone (transparent put keeps what's beneath).
    let right = c.cell(crate::base::Point::new(9, 2)).unwrap();
    assert_eq!((right.0, right.1), ('▌', t.shadow_ground));
    let below = c.cell(crate::base::Point::new(5, 3)).unwrap();
    assert_eq!((below.0, below.1), ('▀', t.shadow_ground));
    let corner = c.cell(crate::base::Point::new(9, 3)).unwrap();
    assert_eq!((corner.0, corner.1), ('▘', t.shadow_ground));
    assert_ne!(right.2, t.shadow_ground, "bg stays what was beneath");
    // The offset start: (0, bottom) stays untouched…
    assert_ne!(c.cell(crate::base::Point::new(0, 3)).unwrap().0, '▀');
    // …and the panel chrome shrank to make room (border at w-2).
    assert_eq!(c.cell(crate::base::Point::new(8, 0)).unwrap().0, '┐');
    // No shadow: chrome spans the full rect.
    let view = Block::new().element(&t);
    let c = draw_into(view, Size::new(10, 4));
    assert_eq!(c.cell(crate::base::Point::new(9, 0)).unwrap().0, '┐');
}

#[test]
fn degenerate_rects_never_panic() {
    let t = default_theme().tokens;
    for size in [
        Size::new(0, 0),
        Size::new(1, 1),
        Size::new(2, 1),
        Size::new(1, 4),
    ] {
        let view = Block::new().title("x").element(&t);
        let _ = draw_into(view, size);
    }
}

#[test]
fn bordered_block_pads_children() {
    let t = default_theme().tokens;
    let el = Block::new().element(&t);
    // The stroke room rides the PROTECTED floor now (RT8-7), not
    // the plain style — mount applies it.
    assert_eq!(el.padding_floor, Some(Edges::all(1)));
    let el = Block::new().border(BorderKind::None).element(&t);
    assert_eq!(el.padding_floor, Some(Edges::ZERO));
}

#[test]
fn rt8_7_user_style_on_block_element_keeps_the_border_inset() {
    // THE cycle-8 first-use trap: `.style(grow)` on the returned
    // Element used to clobber the border padding, dropping content
    // onto the frame. The floor survives it now.
    use crate::base::Size;
    use crate::reactive::create_root;
    use crate::ui::{text, BufferCanvas, UiTree};
    let t = default_theme().tokens;
    let mut tree = UiTree::new(Size::new(12, 4));
    let (root, ()) = create_root(|cx| {
        let view = Block::new()
            .title("Panel")
            .child(text("inner"))
            .element(&t)
            // The newcomer's line, verbatim:
            .style(crate::layout::LayoutStyle::default().grow(1.0))
            .build();
        tree.mount(cx, view);
    });
    let mut canvas = BufferCanvas::new(Size::new(12, 4));
    tree.draw(&mut canvas);
    let top = canvas.row_text(0);
    assert!(
        top.contains("Panel"),
        "title intact on the frame row: {top:?}"
    );
    assert!(
        canvas.row_text(1).contains("inner"),
        "content INSIDE the border, not on it: {:?}",
        canvas.row_text(1)
    );
    assert!(!top.contains("inner"), "content never lands on the frame");
    root.dispose();
}

// --------------------------------------------------------------------
// The close affordance (app-kits 0605). Interactive: through the real
// tree + dispatch.
// --------------------------------------------------------------------

use std::cell::RefCell;
use std::rc::Rc;

use crate::base::Point;
use crate::ui::{Key, MouseButton, MouseKind};

fn fires() -> (Rc<RefCell<u32>>, impl FnMut() + 'static) {
    let n = Rc::new(RefCell::new(0u32));
    let n2 = n.clone();
    (n, move || *n2.borrow_mut() += 1)
}

/// A mounted closable block filling `size` (mounted tests need an
/// explicit layout: an auto-sized root block has no children here).
fn mount_closable(
    size: Size,
    build: impl FnOnce(Block) -> Block,
) -> (
    Rc<RefCell<u32>>,
    crate::reactive::RootScope,
    crate::ui::UiTree,
) {
    let t = default_theme().tokens;
    let (count, on) = fires();
    let (root, mut tree) = mount_widget(size, |_cx| {
        build(
            Block::new()
                .border(BorderKind::Rounded)
                .title("Log")
                .on_close(on)
                .layout(LayoutStyle::default().w(size.w).h(size.h)),
        )
        .element(&t)
        .build()
    });
    // The geometry probe publishes at DRAW time (clicks before the
    // first frame are honestly inert — pinned separately below).
    let _ = render(&mut tree, size);
    (count, root, tree)
}

/// The glyph-research pin (0595 method): `✕` U+2715 is single-width —
/// every run-geometry computation in block.rs assumes it.
#[test]
fn close_glyph_is_single_width() {
    assert_eq!(crate::text::width(CLOSE_GLYPH), 1);
    assert_eq!(crate::text::width(close_text(3)), 3);
    assert_eq!(crate::text::width(close_text(1)), 1);
}

#[test]
fn close_run_renders_padded_at_the_title_rows_right_end() {
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::Rounded)
        .title("Log")
        .on_close(|| {})
        .element(&t);
    let c = draw_into(view, SIZE);
    // w=20: interior 1..=18, run at 16..=18 → `╭ Log ────────── ✕ ╮`.
    assert_eq!(row(&c, 0), format!("╭ Log {} ✕ ╮", "─".repeat(10)));
    // Muted at rest, on the border row, inside the corner.
    let (glyph, ink, _bg) = c.cell(Point::new(17, 0)).unwrap();
    assert_eq!(glyph, '✕');
    assert_eq!(ink, t.text_muted);
    assert_eq!(c.cell(Point::new(19, 0)).unwrap().0, '╮', "corner intact");
}

#[test]
fn truncation_ladder_title_yields_first_then_the_glyph() {
    let t = default_theme().tokens;
    let top_at = |w: i32| {
        let view = Block::new()
            .border(BorderKind::Rounded)
            .title("Log")
            .on_close(|| {})
            .element(&t);
        row(&draw_into(view, Size::new(w, 3)), 0)
    };
    // Wide: full title + padded run.
    assert_eq!(top_at(20), format!("╭ Log {} ✕ ╮", "─".repeat(10)));
    // Tight: the TITLE truncates, the run stands whole.
    assert_eq!(top_at(9), "╭ Lo  ✕ ╮");
    // Tighter: the title is GONE before the run gives one cell.
    assert_eq!(top_at(7), "╭── ✕ ╮");
    assert_eq!(top_at(5), "╭ ✕ ╮");
    // The pads yield next: bare glyph at the last interior cell.
    assert_eq!(top_at(4), "╭─✕╮");
    assert_eq!(top_at(3), "╭✕╮");
    // 1–2 columns: the ✕ yields too — corners only, nothing else.
    assert_eq!(top_at(2), "╭╮");
    for w in [1, 2] {
        assert!(!top_at(w).contains('✕'), "no ✕ at w={w}: {:?}", top_at(w));
    }
}

#[test]
fn right_aligned_title_clamps_left_of_the_run() {
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::Rounded)
        .title("Log")
        .title_align(TitleAlign::Right)
        .on_close(|| {})
        .element(&t);
    let top = row(&draw_into(view, SIZE), 0);
    // The title hugs the run, never rides under it: `── Log  ✕ ╮`.
    assert_eq!(top, format!("╭{} Log  ✕ ╮", "─".repeat(10)));
}

#[test]
fn long_title_never_paints_under_the_close_run() {
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::Rounded)
        .title("A very long discussion pane title")
        .on_close(|| {})
        .element(&t);
    let c = draw_into(view, SIZE);
    let top = row(&c, 0);
    // Run cells (16..=18) carry the affordance, never title chars.
    assert!(top.ends_with(" ✕ ╮"), "{top:?}");
    // Title pads and run pads both stand: `…long d ` + ` ✕ ` + corner.
    assert_eq!(top, "╭ A very long d  ✕ ╮", "truncated to the reserved run");
}

#[test]
fn shadow_close_anchors_to_the_lifted_panel() {
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::Rounded)
        .shadow(t.shadow_ground)
        .on_close(|| {})
        .element(&t);
    let c = draw_into(view, Size::new(12, 4));
    // Panel is w-1 wide: corner at 10, run at 7..=9, strip at 11.
    assert_eq!(c.cell(Point::new(8, 0)).unwrap().0, '✕');
    assert_eq!(c.cell(Point::new(10, 0)).unwrap().0, '╮');
    assert_ne!(c.cell(Point::new(11, 0)).unwrap().0, '✕');
}

#[test]
fn borderless_close_floats_top_right() {
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::None)
        .fill(t.surface)
        .on_close(|| {})
        .element(&t);
    let c = draw_into(view, Size::new(10, 3));
    // No chrome row: the ✕ floats on row 0's right end (inside).
    assert_eq!(c.cell(Point::new(8, 0)).unwrap().0, '✕');
    assert_eq!(row(&c, 0), format!("{}✕ ", " ".repeat(8)));
}

#[test]
fn click_close_fires_once_on_release_inside_only() {
    let size = Size::new(20, 5);
    let (count, _root, mut tree) = mount_closable(size, |b| b);
    // Run = cells 16..=18 on row 0; glyph at 17; corner at 19.
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 17, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 17, 0);
    assert_eq!(*count.borrow(), 1, "down+up inside the run = one close");

    // The corner glyph cell is NOT the affordance.
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 19, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 19, 0);
    // Neither is the title area of the same row.
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 3, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 3, 0);
    // Nor the block body.
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 10, 2);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 10, 2);
    assert_eq!(*count.borrow(), 1, "only the run closes");
}

#[test]
fn press_drag_out_release_never_fires_and_unpresses() {
    let size = Size::new(20, 5);
    let (count, _root, mut tree) = mount_closable(size, |b| b);
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 17, 0);
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 5, 3);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 5, 3);
    assert_eq!(*count.borrow(), 0, "release outside cancels (0.2.20)");
    // No stuck pressed visual: the glyph is back to muted.
    let t = default_theme().tokens;
    let frame = render(&mut tree, size);
    assert_eq!(frame.cell(Point::new(17, 0)).unwrap().1, t.text_muted);
    // The mirror gesture: press OUTSIDE the run, drag IN, release on
    // the ✕ — never fires either (the gesture must START on it).
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 3, 0);
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 17, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 17, 0);
    assert_eq!(*count.borrow(), 0, "drag-in never closes");
    // And the next real click still works.
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 17, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 17, 0);
    assert_eq!(*count.borrow(), 1);
}

#[test]
fn hover_restyles_to_error_and_leave_restores() {
    let t = default_theme().tokens;
    let size = Size::new(20, 5);
    let (_count, _root, mut tree) = mount_closable(size, |b| b);
    let ink = |tree: &mut crate::ui::UiTree| render(tree, size).cell(Point::new(17, 0)).unwrap().1;
    assert_eq!(ink(&mut tree), t.text_muted, "muted at rest");
    mouse(&mut tree, MouseKind::Move, 17, 0);
    assert_eq!(ink(&mut tree), t.error, "hover wears the danger ink");
    // Within the row but off the run: back to muted.
    mouse(&mut tree, MouseKind::Move, 5, 0);
    assert_eq!(ink(&mut tree), t.text_muted, "run hover is run-precise");
    // Onto the run, then off the block entirely (MouseLeave heals).
    mouse(&mut tree, MouseKind::Move, 17, 0);
    assert_eq!(ink(&mut tree), t.error);
    mouse(&mut tree, MouseKind::Move, 30, 10);
    assert_eq!(ink(&mut tree), t.text_muted, "leave clears the hover");
}

#[test]
fn pressed_close_wears_bold_danger() {
    let t = default_theme().tokens;
    let size = Size::new(20, 5);
    let (_count, _root, mut tree) = mount_closable(size, |b| b);
    mouse(&mut tree, MouseKind::Move, 17, 0);
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 17, 0);
    let frame = render(&mut tree, size);
    assert_eq!(frame.cell(Point::new(17, 0)).unwrap().1, t.error);
    assert!(
        frame
            .attrs_at(Point::new(17, 0))
            .contains(crate::render::Attrs::BOLD),
        "press = danger ink + BOLD"
    );
}

#[test]
fn click_before_first_draw_is_inert() {
    // The geometry probe publishes at draw time; before anything is
    // visible there is nothing honest to click.
    let t = default_theme().tokens;
    let size = Size::new(20, 5);
    let (count, on) = fires();
    let (_root, mut tree) = mount_widget(size, |_cx| {
        Block::new()
            .title("Log")
            .on_close(on)
            .layout(LayoutStyle::default().w(size.w).h(size.h))
            .element(&t)
            .build()
    });
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 17, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 17, 0);
    assert_eq!(*count.borrow(), 0, "nothing visible, nothing closable");
    let _ = render(&mut tree, size);
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 17, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 17, 0);
    assert_eq!(*count.borrow(), 1, "after the first frame it works");
}

/// The fusion pin: a crushed closable block paints NOTHING outside
/// itself — no phantom ✕ row over the sibling that owns the cells now.
#[test]
fn crushed_block_paints_no_phantom_close_row() {
    let t = default_theme().tokens;
    let size = Size::new(20, 4);
    let (_root, mut tree) = mount_widget(size, |_cx| {
        crate::ui::Element::new()
            .style(LayoutStyle::column().w(size.w).h(size.h))
            .child(
                // Crushed to zero height.
                Block::new()
                    .title("dead")
                    .on_close(|| {})
                    .layout(LayoutStyle::default().w(20).h(0))
                    .element(&t)
                    .build(),
            )
            .child(crate::ui::text("below content"))
            .build()
    });
    let frame = render(&mut tree, size);
    assert!(
        frame.row_text(0).contains("below content"),
        "the sibling owns row 0: {:?}",
        frame.row_text(0)
    );
    for y in 0..size.h {
        assert!(
            !frame.row_text(y).contains('✕'),
            "no phantom ✕ anywhere: row {y} = {:?}",
            frame.row_text(y)
        );
    }
    // And the crushed block's ✕ is unhittable (the descent never
    // enters a zero-area rect).
    let hit = tree.hit_test(Point::new(17, 0));
    assert!(hit.is_some(), "the sibling text is hit instead");
}

/// The hovered-then-crushed variant (self-attack): a stale hot state
/// must not paint through a collapse — the probe publishes the empty
/// panel even though the block's own paint is skipped.
#[test]
fn hover_then_crush_paints_no_phantom_row() {
    let t = default_theme().tokens;
    let size = Size::new(20, 4);
    let h = std::rc::Rc::new(std::cell::Cell::new(3i32));
    let h2 = h.clone();
    let hsig: std::rc::Rc<std::cell::RefCell<Option<crate::reactive::Signal<i32>>>> =
        Default::default();
    let hsig2 = hsig.clone();
    let (_root, mut tree) = mount_widget(size, move |cx| {
        let hh = cx.signal(h2.get());
        *hsig2.borrow_mut() = Some(hh);
        crate::ui::Element::new()
            .style(LayoutStyle::column().w(size.w).h(size.h))
            .child(
                Block::new()
                    .title("pane")
                    .on_close(|| {})
                    .element(&t)
                    .style_signal(move || LayoutStyle::default().w(20).h(hh.get()))
                    .build(),
            )
            .child(crate::ui::text("below content"))
            .build()
    });
    let _ = render(&mut tree, size);
    // Hover the live ✕ (block h=3: run at 16..=18 row 0).
    mouse(&mut tree, MouseKind::Move, 17, 0);
    let frame = render(&mut tree, size);
    assert_eq!(frame.cell(Point::new(17, 0)).unwrap().1, t.error);
    // Crush WITHOUT any mouse motion.
    hsig.borrow().unwrap().set(0);
    crate::reactive::flush_effects();
    let frame = render(&mut tree, size);
    for y in 0..size.h {
        assert!(
            !frame.row_text(y).contains('✕'),
            "stale hot never paints a phantom row: {y} = {:?}",
            frame.row_text(y)
        );
    }
}

/// 0297 disposal law: `on_close` may synchronously dispose the block's
/// scope — the operator's exact usage (the callback removes the panel).
#[test]
fn on_close_may_dispose_the_blocks_scope() {
    let t = default_theme().tokens;
    let size = Size::new(20, 5);
    let count = Rc::new(RefCell::new(0u32));
    let mut tree = crate::ui::UiTree::new(size);
    let (root, ()) = crate::reactive::create_root(|cx| {
        let panel_cx = cx.child();
        let c = count.clone();
        let view = Block::new()
            .title("Log")
            .on_close(move || {
                *c.borrow_mut() += 1;
                panel_cx.dispose();
            })
            .layout(LayoutStyle::default().w(size.w).h(size.h))
            .element(&t)
            .build();
        tree.mount(panel_cx, view);
    });
    tree.layout();
    let mut canvas = crate::ui::BufferCanvas::new(size);
    tree.draw(&mut canvas);
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 17, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 17, 0);
    assert_eq!(*count.borrow(), 1, "the close fired");
    assert_eq!(tree.instance_count(), 0, "subtree unmounted by dispose");
    // The dead panel's callback can never re-fire (the disposal pin).
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 17, 0);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 17, 0);
    assert_eq!(*count.borrow(), 1);
    root.dispose();
}

#[test]
fn close_affordance_reports_an_access_button_never_focusable() {
    let size = Size::new(20, 5);
    let (_count, _root, mut tree) = mount_closable(size, |b| b);
    let a11y = tree.accessibility_tree_text();
    assert!(
        a11y.contains("button \"Close Log\""),
        "honest a11y surface: {a11y}"
    );
    // Never focusable: Tab finds nothing (the 0.2.12 P1).
    crate::widgets::itest_util::key(&mut tree, Key::Tab);
    assert_eq!(tree.focused(), None, "chrome never joins the tab order");
}

#[test]
fn plain_block_render_is_unchanged_by_the_feature() {
    // No `on_close` = no reservation, no run, byte-identical title
    // math (title_end == x1 keeps avail = w-4).
    let t = default_theme().tokens;
    let view = Block::new()
        .border(BorderKind::Rounded)
        .title("Log")
        .element(&t);
    let c = draw_into(view, SIZE);
    assert_eq!(row(&c, 0), format!("╭ Log {}╮", "─".repeat(13)));
    assert!(!row(&c, 0).contains('✕'));
}

#[test]
fn close_run_geometry_ladder() {
    // The shared helper is the ONE geometry owner — pin its ladder.
    let r = |w, h| Rect::new(0, 0, w, h);
    // Bordered: padded at interior ≥ 3, bare at 1–2, gone below.
    assert_eq!(close_run(r(20, 3), true), Some(Rect::new(16, 0, 3, 1)));
    assert_eq!(close_run(r(5, 3), true), Some(Rect::new(1, 0, 3, 1)));
    assert_eq!(close_run(r(4, 3), true), Some(Rect::new(2, 0, 1, 1)));
    assert_eq!(close_run(r(3, 3), true), Some(Rect::new(1, 0, 1, 1)));
    assert_eq!(close_run(r(2, 3), true), None);
    assert_eq!(close_run(r(1, 3), true), None);
    // No rows, no affordance — the h=0 fusion pin.
    assert_eq!(close_run(r(20, 0), true), None);
    // Borderless: the ladder rides the full width.
    assert_eq!(close_run(r(10, 3), false), Some(Rect::new(7, 0, 3, 1)));
    assert_eq!(close_run(r(2, 3), false), Some(Rect::new(1, 0, 1, 1)));
    assert_eq!(close_run(r(0, 3), false), None);
}

// ---------------------------------------------------------------------
// The border sits on the ground the panel fills — read off the frame
// ---------------------------------------------------------------------
//
// Everything else that guards `border` is contrast arithmetic over the
// token table: it never draws, so it cannot tell you WHICH ground the
// stroke lands on. The answer had been a doc comment (`.fill(t.surface)`
// in the module example) until this test, and the whole
// border-on-the-wrong-ground defect rests on it. A claim about what is
// on the screen has to be able to look at the screen.

/// The structural half: a filled `Block` paints its fill under the border
/// glyphs too, not only inside them. If `fill` ever becomes
/// interior-only, the stroke lands on the parent's ground instead and
/// every border/surface measurement in `adv_theme` starts describing a
/// pair that no longer occurs — silently, because those tests read
/// tokens rather than cells.
///
/// NOTE FOR ANYONE MUTATION-TESTING THIS: the property is enforced
/// TWICE, so no single-line mutant reddens it and a green one does not
/// mean this test is hollow. `paint` fills the whole rect (border cells
/// included), AND the stroke `print` carries `bg = fill.unwrap_or(keep)`
/// — either alone puts the fill under the glyph. Insetting the fill:
/// green. Dropping the stroke's `bg` to `keep`: green. Both together:
/// red, which is measured, not assumed. The unit of the defect is one
/// property with two implementations, which is larger than the unit of
/// the audit.
#[test]
fn a_filled_block_paints_its_fill_under_the_border_glyphs() {
    let t = default_theme().tokens;
    for (label, ground) in [("surface", t.surface), ("surface_raised", t.surface_raised)] {
        let view = Block::new()
            .border(BorderKind::Rounded)
            .fill(ground)
            .element(&t);
        let c = draw_into(view, SIZE);
        for (what, p) in [
            ("corner", crate::base::Point::new(0, 0)),
            ("top edge", crate::base::Point::new(3, 0)),
            ("left edge", crate::base::Point::new(0, 2)),
        ] {
            let cell = c.cell(p).unwrap();
            assert_eq!(
                cell.2, ground,
                "[{label}] {what} ground is not the fill — the stroke is on \
                 someone else's ground, and the token-table border guards \
                 are now measuring a pair that does not occur"
            );
            assert_eq!(cell.1, t.border, "[{label}] {what} ink is not `border`");
        }
    }
}

/// CHARACTERIZATION, and the painted counterpart of the `adv_theme`
/// pins. Same defect, measured on cells instead of on tokens: the
/// contrast a reader actually gets between the stroke and the ground it
/// is drawn on. Red by design once `border` earns its floor on the
/// grounds it is drawn on — invert it into a guarantee, do not delete it.
#[test]
fn painted_border_contrast_misses_the_floor_on_both_panel_grounds() {
    use crate::theme::contrast::floors;
    use crate::theme::{contrast_ratio, themes};

    let mut surface_below = 0usize;
    let mut raised_below = 0usize;
    for theme in themes() {
        let t = theme.tokens;
        for (is_raised, ground) in [(false, t.surface), (true, t.surface_raised)] {
            let view = Block::new()
                .border(BorderKind::Rounded)
                .fill(ground)
                .element(&t);
            let c = draw_into(view, SIZE);
            let cell = c.cell(crate::base::Point::new(3, 0)).unwrap();
            // Measured on the cell, not on the token pair: ink and ground
            // are whatever actually reached the buffer.
            let r = contrast_ratio(cell.1, cell.2);
            if r < floors::BORDER {
                if is_raised {
                    raised_below += 1;
                } else {
                    surface_below += 1;
                }
            }
        }
    }

    assert_eq!(
        themes().len(),
        31,
        "the pinned counts below are against a 31-theme registry"
    );
    assert_eq!(
        surface_below,
        18,
        "painted border on `surface` below {}: pinned at 18, got {surface_below}. \
         If the derivation now earns its floor, invert this into a guarantee.",
        floors::BORDER
    );
    assert_eq!(
        raised_below,
        31,
        "painted border on `surface_raised` below {}: pinned at 31, got {raised_below}. \
         If the derivation now earns its floor, invert this into a guarantee.",
        floors::BORDER
    );
}

#[test]
fn focus_within_ring_follows_the_keyboard_live() {
    // Two panes, each a Block with a live focus-within binding and a
    // weight change on focus (Plain -> Heavy). No dyn_view anywhere:
    // the ring must follow Tab through pure damage-driven repaints.
    let t = default_theme().tokens;
    let size = Size::new(22, 3);
    let pane = |cx: crate::reactive::Scope, label: &str| {
        let sig = cx.signal(false);
        Block::new()
            .title(label)
            .focus_within_signal(sig)
            .focused_border(BorderKind::Heavy)
            .layout(crate::layout::Style::default().w(10).h(3))
            .child(
                crate::ui::Element::new()
                    .style(crate::layout::Style::default().grow(1.0))
                    .focusable()
                    .build(),
            )
            .element(&t)
            .build()
    };
    let (root, mut tree) = mount_widget(size, move |cx| {
        crate::ui::Element::new()
            .style(crate::layout::Style::row())
            .child(pane(cx, "L"))
            .child(pane(cx, "R"))
            .build()
    });
    let p = crate::base::Point::new;
    let c = render(&mut tree, size);
    assert_eq!(c.cell(p(0, 0)).unwrap().0, '┌', "both at rest");
    assert_eq!(c.cell(p(10, 0)).unwrap().0, '┌');
    assert_eq!(c.cell(p(0, 0)).unwrap().1, t.border);

    key(&mut tree, crate::ui::Key::Tab);
    let c = render(&mut tree, size);
    assert_eq!(c.cell(p(0, 0)).unwrap().0, '┏', "left pane wears Heavy");
    assert_eq!(
        c.cell(p(0, 0)).unwrap().1,
        t.border_focus,
        "and the ring ink"
    );
    assert_eq!(c.cell(p(10, 0)).unwrap().0, '┌', "right pane still at rest");
    assert_eq!(c.cell(p(10, 0)).unwrap().1, t.border);

    key(&mut tree, crate::ui::Key::Tab);
    let c = render(&mut tree, size);
    assert_eq!(c.cell(p(0, 0)).unwrap().0, '┌', "left released");
    assert_eq!(c.cell(p(0, 0)).unwrap().1, t.border);
    assert_eq!(c.cell(p(10, 0)).unwrap().0, '┏', "right pane selected");
    assert_eq!(c.cell(p(10, 0)).unwrap().1, t.border_focus);
    drop(root);
}

// --------------------------------------------------------------------
// Stroke actions (block_actions.rs). Interactive: real tree + dispatch;
// the ENGINE owns span geometry (`action_rect`), the tests read it back.
// --------------------------------------------------------------------

type ActionLog = Rc<RefCell<Vec<String>>>;

fn action_log() -> (
    ActionLog,
    impl FnMut(&mut crate::ui::EventCtx, &crate::ui::ActionId) + 'static,
) {
    let log: ActionLog = Rc::default();
    let sink = log.clone();
    let f = move |_: &mut crate::ui::EventCtx, id: &crate::ui::ActionId| {
        sink.borrow_mut().push(id.to_string());
    };
    (log, f)
}

#[test]
fn footer_actions_ride_the_bottom_stroke_and_fire_on_click() {
    let t = default_theme().tokens;
    let size = Size::new(30, 6);
    let (log, on) = action_log();
    let (root, mut tree) = mount_widget(size, |_cx| {
        Block::new()
            .border(BorderKind::Rounded)
            .footer("hints that are quite long here")
            .footer_action("settings", "settings")
            .footer_action("help", "help")
            .on_action(on)
            .layout(LayoutStyle::default().w(30).h(6))
            .element(&t)
            .build()
    });
    let c = render(&mut tree, size);
    let help = tree.action_rect("help").expect("help span recorded");
    let settings = tree.action_rect("settings").expect("settings span");
    assert_eq!(help.y, 5, "footer actions ride the bottom stroke");
    assert_eq!(help.x + help.w, 29, "right-aligned against the corner");
    assert_eq!(
        settings.x + settings.w + 1,
        help.x,
        "one stroke cell between runs"
    );
    let line = row(&c, 5);
    assert!(line.contains(" settings "), "runs paint: {line}");
    assert!(line.contains(" help "), "runs paint: {line}");
    assert!(
        line.contains(" hints"),
        "footer text still shows, truncated: {line}"
    );
    assert!(
        !line.contains("long here"),
        "footer text yields to the runs: {line}"
    );
    click(&mut tree, settings.x + 1, settings.y);
    assert_eq!(*log.borrow(), ["settings"]);
    // The stroke cell between runs is not a target.
    click(&mut tree, help.x - 1, 5);
    assert_eq!(*log.borrow(), ["settings"]);
    click(&mut tree, help.x, 5);
    assert_eq!(*log.borrow(), ["settings", "help"]);
    root.dispose();
}

#[test]
fn title_actions_sit_left_of_the_close_and_the_title_yields() {
    let t = default_theme().tokens;
    let size = Size::new(26, 4);
    let (log, on) = action_log();
    let (closes, on_close) = fires();
    let (root, mut tree) = mount_widget(size, |_cx| {
        Block::new()
            .border(BorderKind::Rounded)
            .title("a very long panel title that cannot fit")
            .title_action("edit", "edit")
            .on_action(on)
            .on_close(on_close)
            .layout(LayoutStyle::default().w(26).h(4))
            .element(&t)
            .build()
    });
    let c = render(&mut tree, size);
    let edit = tree.action_rect("edit").expect("edit span recorded");
    assert_eq!(edit.y, 0, "title actions ride the top stroke");
    let line = row(&c, 0);
    let close_glyph = CLOSE_GLYPH.chars().next().unwrap();
    let close_x = line
        .chars()
        .position(|c| c == close_glyph)
        .expect("the close keeps the corner") as i32;
    assert_eq!(
        edit.x + edit.w,
        close_x - 1,
        "the run ends where the padded close run starts: {line}"
    );
    assert!(line.contains(" edit "), "{line}");
    assert!(
        !line.contains("cannot fit"),
        "the title yields to the run: {line}"
    );
    click(&mut tree, edit.x + 1, 0);
    assert_eq!(*log.borrow(), ["edit"]);
    assert_eq!(*closes.borrow(), 0, "the action is not the close");
    click(&mut tree, close_x, 0);
    assert_eq!(*closes.borrow(), 1, "the close still works beside it");
    assert_eq!(*log.borrow(), ["edit"]);
    root.dispose();
}

#[test]
fn a_narrow_stroke_drops_whole_runs_later_declared_first() {
    let t = default_theme().tokens;
    let size = Size::new(14, 4);
    let (_log, on) = action_log();
    let (root, mut tree) = mount_widget(size, |_cx| {
        Block::new()
            .border(BorderKind::Rounded)
            .title_action("first", "first")
            .title_action("second", "second")
            .on_action(on)
            .layout(LayoutStyle::default().w(14).h(4))
            .element(&t)
            .build()
    });
    let c = render(&mut tree, size);
    assert!(
        tree.action_rect("second").is_none(),
        "later-declared drops first"
    );
    let first = tree.action_rect("first").expect("the first run stays");
    assert_eq!((first.x, first.w), (6, 7), "` first ` ends at the corner");
    let line = row(&c, 0);
    assert!(line.contains(" first "), "{line}");
    assert!(!line.contains("second"), "no half-painted run: {line}");
    root.dispose();
}

#[test]
fn focusable_blocks_reach_stroke_actions_from_the_keyboard() {
    let t = default_theme().tokens;
    let size = Size::new(30, 5);
    let (log, on) = action_log();
    let (root, mut tree) = mount_widget(size, |_cx| {
        Block::new()
            .border(BorderKind::Rounded)
            .footer_action("alpha", "alpha")
            .footer_action("beta", "beta")
            .on_action(on)
            .focusable()
            .layout(LayoutStyle::default().w(30).h(5))
            .element(&t)
            .build()
    });
    let _ = render(&mut tree, size);
    tree.focus_next();
    let _ = render(&mut tree, size);
    key(&mut tree, Key::Enter);
    assert_eq!(log.borrow().last().map(String::as_str), Some("alpha"));
    key(&mut tree, Key::Right);
    key(&mut tree, Key::Enter);
    assert_eq!(log.borrow().last().map(String::as_str), Some("beta"));
    key(&mut tree, Key::Right); // wraps back to the first run
    key(&mut tree, Key::Enter);
    assert_eq!(log.borrow().last().map(String::as_str), Some("alpha"));
    root.dispose();
}

#[test]
fn borderless_blocks_record_no_stroke_actions() {
    let t = default_theme().tokens;
    let size = Size::new(20, 4);
    let (log, on) = action_log();
    let (root, mut tree) = mount_widget(size, |_cx| {
        Block::new()
            .border(BorderKind::None)
            .title_action("a", "a")
            .footer_action("b", "b")
            .on_action(on)
            .layout(LayoutStyle::default().w(20).h(4))
            .element(&t)
            .build()
    });
    let _ = render(&mut tree, size);
    assert!(tree.action_rect("a").is_none(), "no stroke to ride");
    assert!(tree.action_rect("b").is_none());
    assert!(log.borrow().is_empty());
    root.dispose();
}
