//! Gradient-ink tests: ramp math, stop order, and what must not change.

use super::super::{fill_gradient, GradientKind};
use super::*;
use crate::base::Size;
use crate::render::{Attrs, Cell, Style};
use crate::ui::{BufferCanvas, ClippedCanvas, StyledCanvas};

const RED: Rgba = Rgba::rgb(255, 0, 0);
const GREEN: Rgba = Rgba::rgb(0, 255, 0);
const BLUE: Rgba = Rgba::rgb(0, 0, 255);
const GROUND: Rgba = Rgba::rgb(10, 10, 20);

fn painted(text: &str) -> Surface {
    let mut s = Surface::new(Size::new(12, 2), Cell::EMPTY);
    s.draw_text(1, 0, text, Style::new().fg(Rgba::WHITE).bg(GROUND));
    s
}

fn fg(s: &Surface, x: i32) -> Rgba {
    s.get(x, 0).unwrap().fg
}

#[test]
fn ends_wear_the_end_stops_and_the_middle_wears_the_middle_one() {
    // Listed out of order on purpose: position decides, not listing.
    let stops = vec![(1.0, BLUE), (0.0, RED), (0.5, GREEN)];
    for dither in [false, true] {
        let mut s = painted("gradient!");
        let spec = GradientSpec {
            stops: stops.clone(),
            kind: GradientKind::Linear { angle_deg: 0.0 },
            dither,
        };
        ink_gradient(&mut s, Rect::new(1, 0, 9, 1), &spec);
        assert_eq!(fg(&s, 1), RED, "first cell, dither={dither}");
        assert_eq!(fg(&s, 9), BLUE, "last cell, dither={dither}");
    }

    let mut s = painted("gradient!");
    let spec = GradientSpec::linear(0.0, stops).without_dither();
    ink_gradient(&mut s, Rect::new(1, 0, 9, 1), &spec);
    assert_eq!(fg(&s, 5), GREEN, "nine cells: the fifth is t=0.5");
    // Each leg mixes only its own two stops, a quarter of the way in.
    assert_eq!(fg(&s, 3), RED.lerp(GREEN, 0.5));
    assert_eq!(fg(&s, 7), GREEN.lerp(BLUE, 0.5));
}

#[test]
fn only_the_ink_of_painted_glyphs_changes() {
    let paint = || {
        let mut s = Surface::new(Size::new(12, 2), Cell::EMPTY);
        let style = Style::new().fg(Rgba::WHITE).bg(GROUND).attrs(Attrs::BOLD);
        s.draw_text(1, 0, "ab界c", style);
        s
    };
    let (before, mut s) = (paint(), paint());
    let spec = GradientSpec::linear(0.0, vec![(0.0, RED), (1.0, BLUE)]);
    let all = s.bounds();
    ink_gradient(&mut s, all, &spec);
    for y in 0..2 {
        for x in 0..12 {
            let (a, b) = (before.get(x, y).unwrap(), s.get(x, y).unwrap());
            assert_eq!(a.with_fg(b.fg), *b, "({x},{y}) changed beyond its ink");
        }
    }
    assert_ne!(fg(&s, 1), Rgba::WHITE);
    assert_eq!(fg(&s, 3), fg(&s, 4), "a wide glyph is one ink");
    assert_eq!(s.get(0, 0), before.get(0, 0), "an empty cell is not inked");

    // No stops, no change; an empty rect is not a panic.
    let mut same = paint();
    ink_gradient(&mut same, all, &GradientSpec::linear(0.0, Vec::new()));
    ink_gradient(&mut same, Rect::ZERO, &spec);
    assert_eq!(same.get(1, 0), before.get(1, 0));
}

/// The ramp belongs to the text, not to the visible part of it.
#[test]
fn a_clipped_run_keeps_the_colors_it_had_in_full() {
    let spec = GradientSpec::linear(0.0, vec![(0.0, RED), (1.0, BLUE)]).without_dither();
    let mut s = Surface::new(Size::new(4, 1), Cell::EMPTY);
    s.draw_text(0, 0, "tail", Style::new());
    // Seven cells of the run sit left of the surface.
    ink_gradient(&mut s, Rect::new(-7, 0, 11, 1), &spec);
    assert_eq!(fg(&s, 3), BLUE);
    assert_eq!(fg(&s, 0), RED.lerp(BLUE, 0.7));
}

#[test]
fn one_ramp_spans_lines_and_a_single_cell_takes_the_first_stop() {
    let spec = GradientSpec::linear(90.0, vec![(0.0, RED), (1.0, BLUE)]).without_dither();
    let ramp = InkRamp::new(Rect::new(0, 0, 4, 3), &spec);
    let mut canvas = BufferCanvas::new(Size::new(6, 3));
    let style = Style::new().bg(GROUND);
    for y in 0..3 {
        assert_eq!(canvas.print_ink(Point::new(0, y), "ab界", &style, &ramp), 4);
    }
    let ink = |x, y| canvas.cell(Point::new(x, y)).unwrap().1;
    assert_eq!((ink(0, 0), ink(2, 2)), (RED, BLUE));
    // Halfway down, within one step of rounding.
    let mid = ink(1, 1);
    assert!(
        mid.r.abs_diff(128) <= 1 && mid.b.abs_diff(128) <= 1,
        "{mid:?}"
    );
    assert_eq!(canvas.cell(Point::new(0, 0)).unwrap().2, GROUND);

    let dot = InkRamp::new(Rect::new(5, 5, 1, 1), &spec);
    assert_eq!(dot.ink(Point::new(5, 5)), Some(RED));
}

/// A damage clip that cuts the run must not shift the glyphs after the cut.
#[test]
fn printing_through_a_clip_keeps_position_and_color() {
    let spec = GradientSpec::linear(0.0, vec![(0.0, RED), (1.0, BLUE)]).without_dither();
    let ramp = InkRamp::new(Rect::new(0, 0, 5, 1), &spec);
    let mut canvas = BufferCanvas::new(Size::new(6, 1));
    let mut clip = ClippedCanvas::new(&mut canvas, Rect::new(2, 0, 3, 1));
    let advanced = clip.print_ink(Point::new(0, 0), "abcde", &Style::new(), &ramp);
    assert_eq!(advanced, 5);
    let cell = |x| canvas.cell(Point::new(x, 0)).unwrap();
    assert_eq!((cell(4).0, cell(4).1), ('e', BLUE));
    assert_eq!((cell(2).0, cell(2).1), ('c', RED.lerp(BLUE, 0.5)));
    assert_ne!(cell(1).0, 'b');
}

/// Refactor guard: ink and fill share a sampler but not its extent. A
/// background fill still samples cell centers strictly inside the ends.
#[test]
fn background_fills_keep_their_edge_extent() {
    let spec = GradientSpec::linear(0.0, vec![(0.0, RED), (1.0, BLUE)]).without_dither();
    let mut s = Surface::new(Size::new(10, 1), Cell::EMPTY);
    let all = s.bounds();
    fill_gradient(&mut s, all, &spec);
    assert_eq!(s.get(0, 0).unwrap().bg, RED.lerp(BLUE, 0.05));
    assert_eq!(s.get(9, 0).unwrap().bg, RED.lerp(BLUE, 0.95));
}
