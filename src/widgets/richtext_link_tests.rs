//! Widget-path hyperlink tests (backlog 1210): spans drawn through
//! `StyledCanvas` register their URIs in the target's link table and
//! stamp cell link ids, so the presenter emits OSC-8 for widget-drawn
//! links exactly as for surface-level `RichText::draw` — with the
//! `Surface::register_link` contracts (dedup, zero-idle) holding
//! through the widget walk. `#[path]` sibling of richtext.rs (file
//! budget).

use crate::base::{Point, Rect, Size};
use crate::render::rich::{RichLine, RichText, Span};
use crate::render::{Cell, FrameDiff, PresentCaps, Presenter, Style, Surface};
use crate::theme::default_theme;
use crate::ui::{BufferCanvas, Element, SurfaceCanvas};
use crate::widgets::{MarkdownView, RichTextView};

/// Run a widget element's draw closure against a real `Surface` through
/// the compositor-backed canvas — the path a live frame takes.
fn draw_into_surface(mut el: Element, surface: &mut Surface) {
    let rect = Rect::from_size(surface.size());
    let mut draw = el.draw.take().expect("widget must have a draw closure");
    let mut canvas = SurfaceCanvas::new(surface);
    draw(&mut canvas, rect);
}

/// First nonzero link id in `row` of the surface, with its column.
fn linked_cell(surface: &Surface, row: i32) -> Option<(i32, u16)> {
    (0..surface.width()).find_map(|x| {
        let id = surface.get(x, row)?.link;
        (id != 0).then_some((x, id))
    })
}

#[test]
fn markdown_link_reaches_the_surface_table_through_widget_draw() {
    let t = default_theme().tokens;
    let mut surface = Surface::new(Size::new(48, 4), Cell::EMPTY);
    let el = MarkdownView::new("Read [the guide](https://example.org/guide) now.").element(&t);
    draw_into_surface(el, &mut surface);

    let (x, id) = linked_cell(&surface, 0).expect("the link span stamps cell ids");
    assert_eq!(surface.link_uri(id), Some("https://example.org/guide"));
    // The words around the link stay plain (column 0 is "R" of "Read").
    assert_eq!(surface.get(0, 0).unwrap().link, 0);
    // Every cell of the link text carries the SAME id ("the guide").
    for dx in 0..9 {
        assert_eq!(surface.get(x + dx, 0).unwrap().link, id, "col {}", x + dx);
    }
}

#[test]
fn widget_link_dedup_many_spans_one_table_entry() {
    let t = default_theme().tokens;
    let doc = RichText::from_lines(vec![
        RichLine::from_spans(vec![
            Span::plain("a ").with_link("https://a.example"),
            Span::plain("b").with_link("https://b.example"),
        ]),
        RichLine::from_spans(vec![Span::plain("a again").with_link("https://a.example")]),
    ]);
    let c = crate::widgets::test_util::draw_into(
        RichTextView::new(doc).wrap(false).element(&t),
        Size::new(16, 2),
    );
    assert_eq!(c.link_count(), 2, "two URIs, two entries — dedup holds");
    let id_a = c.link_at(Point::new(0, 0));
    assert_ne!(id_a, 0);
    assert_eq!(c.link_uri(id_a), Some("https://a.example"));
    assert_eq!(
        c.link_at(Point::new(0, 1)),
        id_a,
        "the same URI on another row resolves to the same id"
    );
    let id_b = c.link_at(Point::new(2, 0));
    assert_eq!(c.link_uri(id_b), Some("https://b.example"));
}

#[test]
fn widget_links_emit_osc8_under_caps_and_nothing_without() {
    let t = default_theme().tokens;
    let paint = |surface: &mut Surface| {
        let el = MarkdownView::new("See [docs](https://example.org/docs).").element(&t);
        draw_into_surface(el, surface);
    };

    // Caps on: the widget-drawn link reaches the wire as OSC 8.
    let prev = Surface::new(Size::new(40, 2), Cell::EMPTY);
    let mut next = Surface::new(Size::new(40, 2), Cell::EMPTY);
    paint(&mut next);
    let mut diff = FrameDiff::new();
    let mut out = Vec::new();
    let runs: Vec<_> = diff.compute_full(&prev, &next).to_vec();
    Presenter::new().emit(&runs, &next, &PresentCaps::FULL, &mut out);
    let bytes = String::from_utf8_lossy(&out);
    assert!(
        bytes.contains("\u{1b}]8;") && bytes.contains(";https://example.org/docs\u{1b}\\"),
        "OSC 8 opens with the URI (id param allowed): {bytes:?}"
    );

    // Caps off: the same frame emits NO hyperlink bytes.
    let mut out = Vec::new();
    Presenter::new().emit(&runs, &next, &PresentCaps::BASELINE, &mut out);
    assert!(
        !String::from_utf8_lossy(&out).contains("]8;"),
        "no OSC 8 without the capability"
    );
}

#[test]
fn parked_link_views_emit_no_bytes() {
    // Zero idle (the 1210 validation bullet), driven through the REAL
    // frame loop: frame 2's scope is the TREE's own damage list fed to
    // `UiTree::draw_damaged` — never a hand-built empty list (a diff
    // over empty damage yields empty runs for ANY surface and can't
    // fail). The pin that bites: a parked link view accumulates NO
    // damage, so if link registration ever starts damaging per frame,
    // the `damage2` assertion goes red (the delete-the-feature check);
    // and the idle frame must not re-mint link ids.
    let t = default_theme().tokens;
    let size = Size::new(40, 2);
    let (root, mut tree) = itest_util::mount_widget(size, move |_cx| {
        MarkdownView::new("See [docs](https://example.org/docs).")
            .element(&t)
            .build()
    });
    let mut surface = Surface::new(size, Cell::EMPTY);

    // Frame 1 (plus any deferred probe turns, the settle loop):
    // damage-scoped draws — exactly what `Driver::turn` consumes.
    let first = tree.take_damage();
    assert!(!first.is_empty(), "mount damaged the viewport");
    {
        let mut canvas = SurfaceCanvas::new(&mut surface);
        tree.draw_damaged(&mut canvas, &first);
    }
    for _ in 0..4 {
        crate::reactive::run_due_timers(std::time::Instant::now());
        crate::reactive::flush_effects();
        tree.layout();
        let d = tree.take_damage();
        if d.is_empty() {
            break;
        }
        let mut canvas = SurfaceCanvas::new(&mut surface);
        tree.draw_damaged(&mut canvas, &d);
    }
    let (x, id) = linked_cell(&surface, 0).expect("frame 1 minted the link id");
    assert_eq!(surface.link_uri(id), Some("https://example.org/docs"));
    // Ids are minted sequentially from 1: the table length is the
    // first unassigned id (Surface exposes lookups, not the table).
    let table_len = |s: &Surface| {
        (1..=u16::MAX)
            .take_while(|i| s.link_uri(*i).is_some())
            .count()
    };
    let minted = table_len(&surface);

    // Frame 2: a REAL idle frame — no state changed, so the tree owes
    // the compositor nothing at all.
    crate::reactive::flush_effects();
    tree.layout();
    let damage2 = tree.take_damage();
    assert!(
        damage2.is_empty(),
        "a parked link view contributes no damage: {damage2:?}"
    );
    {
        let mut canvas = SurfaceCanvas::new(&mut surface);
        tree.draw_damaged(&mut canvas, &damage2);
    }
    assert_eq!(table_len(&surface), minted, "idle re-minted a link id");
    assert_eq!(
        surface.get(x, 0).unwrap().link,
        id,
        "the linked cell keeps its frame-1 id"
    );

    // Downstream of that (empty, tree-derived) damage the pipeline
    // says nothing: no runs, zero bytes.
    let mut diff = FrameDiff::new();
    let runs: Vec<_> = diff.compute(&surface, &surface, &damage2).to_vec();
    assert!(runs.is_empty());
    let mut out = Vec::new();
    Presenter::new().emit(&runs, &surface, &PresentCaps::FULL, &mut out);
    assert!(out.is_empty(), "zero runs emit zero bytes: {out:?}");
    root.dispose();
}

// ---------------------------------------------------------------------------
// 0165: link hit-testing through the event path — a click on a linked
// cell delivers the URI to the app; plain text delivers nothing.
// ---------------------------------------------------------------------------

use std::cell::RefCell as StdRefCell;
use std::rc::Rc as StdRc;

use crate::ui::{MouseButton, MouseKind};
use crate::widgets::itest_util;
use crate::widgets::{Feed, FeedItem, FeedState};

#[test]
fn mouse_down_on_link_fires_on_link_with_the_uri() {
    let fired: StdRc<StdRefCell<Vec<String>>> = StdRc::default();
    let log = fired.clone();
    let t = default_theme().tokens;
    let (root, mut tree) = itest_util::mount_widget(Size::new(40, 3), |_cx| {
        RichTextView::new(RichText::from_lines(vec![RichLine::from_spans(vec![
            Span::plain("plain "),
            Span::plain("docs").with_link("https://example.org/docs"),
        ])]))
        .wrap(false)
        .on_link(move |uri| log.borrow_mut().push(uri.to_string()))
        .element(&t)
        .build()
    });
    let canvas = itest_util::render(&mut tree, Size::new(40, 3));
    assert!(canvas.row_text(0).starts_with("plain docs"));
    let at = tree
        .link_rect("https://example.org/docs")
        .expect("the span walk recorded the link's drawn extent");
    assert_eq!(at, Rect::new(6, 0, 4, 1), "exactly the 'docs' cells");

    itest_util::mouse(
        &mut tree,
        MouseKind::Down(MouseButton::Left),
        at.x + 1,
        at.y,
    );
    assert_eq!(*fired.borrow(), ["https://example.org/docs"]);

    // A Down on plain text (and one past the link's end) fires nothing.
    itest_util::mouse(&mut tree, MouseKind::Down(MouseButton::Left), 0, 0);
    itest_util::mouse(
        &mut tree,
        MouseKind::Down(MouseButton::Left),
        at.right(),
        at.y,
    );
    assert_eq!(fired.borrow().len(), 1, "plain cells deliver no link");
    root.dispose();
}

#[test]
fn wide_glyph_continuation_cells_resolve_to_their_span_link() {
    let fired: StdRc<StdRefCell<Vec<String>>> = StdRc::default();
    let log = fired.clone();
    let t = default_theme().tokens;
    let (root, mut tree) = itest_util::mount_widget(Size::new(20, 1), |_cx| {
        RichTextView::new(RichText::from_lines(vec![RichLine::from_spans(vec![
            Span::plain("世界").with_link("https://example.org/wide"),
        ])]))
        .wrap(false)
        .on_link(move |uri| log.borrow_mut().push(uri.to_string()))
        .element(&t)
        .build()
    });
    // Draw through a REAL surface: wide glyphs advance two cells there,
    // so the recorded extent covers leader + continuation columns.
    let mut surface = Surface::new(Size::new(20, 1), Cell::EMPTY);
    {
        let mut canvas = SurfaceCanvas::new(&mut surface);
        tree.draw(&mut canvas);
    }
    let at = tree.link_rect("https://example.org/wide").unwrap();
    assert_eq!(at.w, 4, "two wide glyphs, four columns");
    // Click the CONTINUATION cell of the second glyph.
    itest_util::mouse(
        &mut tree,
        MouseKind::Down(MouseButton::Left),
        at.x + 3,
        at.y,
    );
    assert_eq!(*fired.borrow(), ["https://example.org/wide"]);
    root.dispose();
}

#[test]
fn hover_surfaces_the_link_uri_and_clears_off_it() {
    let hovers: StdRc<StdRefCell<Vec<Option<String>>>> = StdRc::default();
    let log = hovers.clone();
    let t = default_theme().tokens;
    let (root, mut tree) = itest_util::mount_widget(Size::new(40, 1), |_cx| {
        RichTextView::new(RichText::from_lines(vec![RichLine::from_spans(vec![
            Span::plain("plain "),
            Span::plain("docs").with_link("https://example.org/docs"),
        ])]))
        .wrap(false)
        .element(&t)
        .on_link_hover(move |_ctx, uri| log.borrow_mut().push(uri.map(str::to_string)))
        .build()
    });
    itest_util::render(&mut tree, Size::new(40, 1));
    let at = tree.link_rect("https://example.org/docs").unwrap();

    itest_util::mouse(&mut tree, MouseKind::Move, at.x, at.y);
    assert_eq!(
        *hovers.borrow(),
        [Some("https://example.org/docs".to_string())],
        "hover-enter surfaces the URI"
    );
    // Still on the link: no new event (the idle/change-only pin).
    itest_util::mouse(&mut tree, MouseKind::Move, at.x + 1, at.y);
    assert_eq!(hovers.borrow().len(), 1);
    // Off the link: clears.
    itest_util::mouse(&mut tree, MouseKind::Move, 0, 0);
    assert_eq!(hovers.borrow().last().unwrap(), &None);
    root.dispose();
}

#[test]
fn wheel_scroll_under_a_stationary_pointer_clears_link_hover() {
    // Wheels are `UiEvent::Mouse` too and dispatch resolves `ctx.link`
    // for them: content sliding UNDER a stationary pointer must update
    // `on_link_hover` exactly like pointer motion over still content,
    // or the status line keeps advertising a link that is no longer
    // under the cursor.
    let hovers: StdRc<StdRefCell<Vec<Option<String>>>> = StdRc::default();
    let log = hovers.clone();
    let t = default_theme().tokens;
    let size = Size::new(40, 4);
    let mut lines = vec![RichLine::from_spans(vec![
        Span::plain("docs").with_link("https://example.org/docs")
    ])];
    for i in 1..20 {
        lines.push(RichLine::from_spans(vec![Span::plain(format!(
            "plain {i}"
        ))]));
    }
    let (root, mut tree) = itest_util::mount_widget(size, move |cx| {
        crate::widgets::Scroll::new(
            RichTextView::new(RichText::from_lines(lines))
                .wrap(false)
                .element(&t)
                .on_link_hover(move |_ctx, uri| log.borrow_mut().push(uri.map(str::to_string)))
                .build(),
        )
        .content_size(38, 20)
        .element(cx, &t)
        .build()
    });
    let _ = itest_util::settle(&mut tree, size);
    let at = tree
        .link_rect("https://example.org/docs")
        .expect("the link's drawn extent recorded");

    // Pointer onto the link: Some(uri).
    itest_util::mouse(&mut tree, MouseKind::Move, at.x, at.y);
    assert_eq!(
        *hovers.borrow(),
        [Some("https://example.org/docs".to_string())],
        "hover-enter surfaces the URI"
    );

    // Wheel with the pointer STATIONARY: the first wheel still resolves
    // the pre-scroll geometry (the link hit is published before the
    // scroll handler moves the offset); the next one resolves over the
    // plain text that slid under the pointer and must clear the hover.
    itest_util::mouse(&mut tree, MouseKind::ScrollDown, at.x, at.y);
    itest_util::mouse(&mut tree, MouseKind::ScrollDown, at.x, at.y);
    assert_eq!(
        hovers.borrow().last().expect("the wheel updated the hover"),
        &None,
        "stationary pointer, scrolled content: the stale URI cleared"
    );
    root.dispose();
}

#[test]
fn feed_markdown_link_fires_on_link_and_wins_over_item_press() {
    let links: StdRc<StdRefCell<Vec<String>>> = StdRc::default();
    let presses: StdRc<StdRefCell<Vec<String>>> = StdRc::default();
    let link_log = links.clone();
    let press_log = presses.clone();
    let (root, mut tree) = itest_util::mount_widget(Size::new(40, 6), |cx| {
        let state = FeedState::new(cx);
        state.push(
            "m1",
            FeedItem::markdown("see [the docs](https://example.org/feed) here"),
        );
        Feed::new(&state)
            .on_link(move |uri| link_log.borrow_mut().push(uri.to_string()))
            .on_item_press(move |key, _row| press_log.borrow_mut().push(key.to_string()))
            .view(cx)
    });
    itest_util::settle(&mut tree, Size::new(40, 6));
    let at = tree
        .link_rect("https://example.org/feed")
        .expect("the feed's row walk recorded the link");

    // A press ON the link: on_link fires, the item press does not.
    itest_util::mouse(&mut tree, MouseKind::Down(MouseButton::Left), at.x, at.y);
    assert_eq!(*links.borrow(), ["https://example.org/feed"]);
    assert!(presses.borrow().is_empty(), "the link consumed the press");

    // A press on the item's plain text still reaches on_item_press.
    itest_util::mouse(&mut tree, MouseKind::Down(MouseButton::Left), 0, at.y);
    assert_eq!(*presses.borrow(), ["m1"]);
    assert_eq!(links.borrow().len(), 1);
    root.dispose();
}

#[test]
fn unmounting_the_drawer_drops_its_link_targets() {
    let t = default_theme().tokens;
    let (root, mut tree) = itest_util::mount_widget(Size::new(40, 1), |_cx| {
        RichTextView::new(RichText::from_lines(vec![RichLine::from_spans(vec![
            Span::plain("docs").with_link("https://example.org/gone"),
        ])]))
        .wrap(false)
        .element(&t)
        .build()
    });
    itest_util::render(&mut tree, Size::new(40, 1));
    assert!(tree.link_rect("https://example.org/gone").is_some());
    root.dispose();
    assert!(
        tree.link_rect("https://example.org/gone").is_none(),
        "unmount drops the record"
    );
}

#[test]
fn span_with_explicit_style_link_still_prints_unlinked_text_plain() {
    // A `None` link never clears an id a caller stamped on the style
    // itself (print_span_clipped passes the patch through untouched).
    let t = default_theme().tokens;
    let mut canvas = BufferCanvas::new(Size::new(8, 1));
    let id = {
        use crate::ui::StyledCanvas;
        canvas.register_link("https://pre.example")
    };
    super::print_span_clipped(
        &mut canvas,
        0,
        0,
        8,
        "pre",
        &Style::new().fg(t.text).link(id),
        None,
    );
    assert_eq!(canvas.link_at(Point::new(0, 0)), id);
}
