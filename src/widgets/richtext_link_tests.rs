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
    // Zero idle (the 1210 validation bullet): registration is
    // paint-time state, not animation — after the first frame a parked
    // link-bearing view produces no damage, no runs, no bytes.
    let t = default_theme().tokens;
    let mut next = Surface::new(Size::new(40, 2), Cell::EMPTY);
    let el = MarkdownView::new("See [docs](https://example.org/docs).").element(&t);
    draw_into_surface(el, &mut next);
    let mut drained = Vec::new();
    next.take_damage(&mut drained); // frame 1 presented; damage consumed
    assert!(!drained.is_empty(), "the first frame did paint");

    // Frame 2: nothing changed, nothing redrawn. The pipeline is
    // damage-driven — a parked view contributes no damage, so the diff
    // has no scope and the presenter has nothing to say.
    assert!(!next.has_damage(), "a parked view accumulates no damage");
    let prev = Surface::new(Size::new(40, 2), Cell::EMPTY);
    let mut diff = FrameDiff::new();
    let runs: Vec<_> = diff.compute(&prev, &next, &[]).to_vec();
    assert!(runs.is_empty());
    let mut out = Vec::new();
    Presenter::new().emit(&runs, &next, &PresentCaps::FULL, &mut out);
    assert!(out.is_empty(), "zero runs emit zero bytes: {out:?}");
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
