//! Gradient text ink: a [`GradientSpec`] ramped through the FOREGROUND of
//! a run, block or rect. `#[path]` sibling of paint.rs (file-size split).
//!
//! Backgrounds and glyphs are never touched, so ink composes with a
//! [`fill_gradient`](super::fill_gradient) ground in either order. Like
//! every paint here it is static: colors are computed once, at paint.
//!
//! Colors come from the caller's stops. In a widget those are theme
//! tokens (`accent` to `accent_alt`, or the chart slots), never literals.

use crate::base::{Point, Rect, Rgba};

use super::super::cell::Glyph;
use super::super::surface::Surface;
use super::{Extent, GradientSpec, Sampler};

/// A gradient bound to the cells it spans, answering "what ink does this
/// cell get?".
///
/// Unlike a background fill, the ramp is END-INCLUSIVE: the first cell
/// wears the first stop exactly and the last cell the last one, so a
/// five-letter word still shows both of its colors.
///
/// Build it from the text's FULL rect, not the visible part, and a
/// scrolled or partially repainted headline keeps its colors in place.
/// Hand it to
/// [`StyledCanvas::print_ink`](crate::ui::StyledCanvas::print_ink) in a
/// draw closure:
///
/// ```
/// use abstracttui::base::{Point, Rect, Rgba, Size};
/// use abstracttui::render::paint::{GradientSpec, InkRamp};
/// use abstracttui::render::Style;
/// use abstracttui::ui::{BufferCanvas, StyledCanvas};
///
/// let (from, to) = (Rgba::rgb(233, 69, 96), Rgba::rgb(96, 165, 250));
/// let spec = GradientSpec::linear(0.0, vec![(0.0, from), (1.0, to)]);
/// let ramp = InkRamp::new(Rect::new(2, 0, 8, 1), &spec);
///
/// let mut canvas = BufferCanvas::new(Size::new(12, 1));
/// canvas.print_ink(Point::new(2, 0), "headline", &Style::new(), &ramp);
/// assert_eq!(canvas.cell(Point::new(2, 0)).unwrap().1, from);
/// assert_eq!(canvas.cell(Point::new(9, 0)).unwrap().1, to);
/// ```
#[derive(Clone, Debug)]
pub struct InkRamp {
    /// `None` = the spec carried no stops: leave the ink alone.
    sampler: Option<Sampler>,
}

impl InkRamp {
    /// `spec` across `rect`.
    pub fn new(rect: Rect, spec: &GradientSpec) -> InkRamp {
        let usable = !rect.is_empty() && !spec.stops.is_empty();
        InkRamp {
            sampler: usable.then(|| Sampler::new(rect, spec, Extent::CellCenters)),
        }
    }

    /// The ink for the cell at `p`; positions outside the rect hold the
    /// nearest end of a linear ramp. `None` when the spec has no stops or
    /// the rect is empty.
    pub fn ink(&self, p: Point) -> Option<Rgba> {
        self.sampler.as_ref().map(|s| s.color(p.x, p.y))
    }
}

/// Ramp `spec` through the ink of the text already painted in `rect`
/// (clipped). Backgrounds, glyphs, attributes and links stay as they
/// are, and cells without a glyph are skipped. A wide glyph takes one
/// ink, its leading cell's.
pub fn ink_gradient(s: &mut Surface, rect: Rect, spec: &GradientSpec) {
    let ramp = InkRamp::new(rect, spec);
    let r = rect.intersect(s.bounds());
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            let cell = *s.get(x, y).expect("clipped");
            if cell.is_continuation() || cell.glyph == Glyph::EMPTY {
                continue;
            }
            if let Some(ink) = ramp.ink(Point::new(x, y)) {
                s.set(x, y, cell.with_fg(ink));
            }
        }
    }
}

#[cfg(test)]
#[path = "paint_ink_tests.rs"]
mod tests;
