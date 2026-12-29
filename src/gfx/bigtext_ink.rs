//! The gradient-ink pass over a rendered big-text grid. `#[path]` sibling
//! of bigtext.rs (file-size split).

use crate::base::{Point, Rect, Rgba};
use crate::gfx::mosaic::MosaicGrid;
use crate::render::paint::{GradientKind, GradientSpec, InkRamp};

/// A [`GradientSpec`] held inline, so a
/// [`BigTextStyle`](super::BigTextStyle) carrying one stays `Copy` and
/// one base style can be varied freely.
///
/// Keeps up to [`MAX_STOPS`](InlineGradient::MAX_STOPS) stops; a spec
/// with more is resampled to that many evenly spaced stops — the same
/// sweep of color, with detail finer than a seventh of it smoothed out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InlineGradient {
    /// Only the first `len` entries are meaningful.
    stops: [(f32, Rgba); InlineGradient::MAX_STOPS],
    len: usize,
    kind: GradientKind,
    dither: bool,
}

impl InlineGradient {
    /// Stops kept without resampling.
    pub const MAX_STOPS: usize = 8;

    pub(super) fn spec(&self) -> GradientSpec {
        GradientSpec {
            stops: self.stops[..self.len].to_vec(),
            kind: self.kind,
            dither: self.dither,
        }
    }
}

impl From<&GradientSpec> for InlineGradient {
    fn from(spec: &GradientSpec) -> InlineGradient {
        let mut stops = [(0.0, Rgba::TRANSPARENT); InlineGradient::MAX_STOPS];
        let len = spec.stops.len().min(InlineGradient::MAX_STOPS);
        if spec.stops.len() <= InlineGradient::MAX_STOPS {
            stops[..len].copy_from_slice(&spec.stops);
        } else {
            // Resample: sorted stops, the engine's one sRGB lerp between
            // neighbours (ends clamp), at MAX_STOPS even positions.
            let mut sorted = spec.stops.clone();
            sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (i, stop) in stops.iter_mut().enumerate() {
                let t = i as f32 / (InlineGradient::MAX_STOPS - 1) as f32;
                *stop = (t, at(&sorted, t));
            }
        }
        InlineGradient {
            stops,
            len,
            kind: spec.kind,
            dither: spec.dither,
        }
    }
}

/// Color at `t` through sorted stops: clamp past the ends, lerp inside.
fn at(sorted: &[(f32, Rgba)], t: f32) -> Rgba {
    let Some(first) = sorted.first() else {
        return Rgba::TRANSPARENT;
    };
    if t <= first.0 {
        return first.1;
    }
    for pair in sorted.windows(2) {
        let (lo, hi) = (pair[0], pair[1]);
        if t <= hi.0 {
            let span = (hi.0 - lo.0).max(f32::EPSILON);
            return lo.1.lerp(hi.1, (t - lo.0) / span);
        }
    }
    sorted.last().map(|s| s.1).unwrap_or(Rgba::TRANSPARENT)
}

/// Swap the flat `ink` for the ramp's color, cell by cell.
///
/// A mosaic cell may carry the ink in EITHER channel: the two-color
/// fitters are free to draw a mostly-inked cell as ground-colored marks
/// on an ink background. So this looks for the ink's value rather than
/// assuming `fg`. The source bitmap holds two colors only, which makes
/// that comparison exact.
pub(super) fn apply(grid: &mut MosaicGrid, spec: &GradientSpec, ink: Rgba) {
    let rect = Rect::new(0, 0, grid.cols() as i32, grid.rows() as i32);
    let ramp = InkRamp::new(rect, spec);
    grid.map_cells(|col, row, mut cell| {
        if let Some(color) = ramp.ink(Point::new(col as i32, row as i32)) {
            if cell.fg == ink {
                cell.fg = color;
            }
            if cell.bg == ink {
                cell.bg = color;
            }
        }
        cell
    });
}

#[cfg(test)]
mod tests {
    use crate::base::Rgba;
    use crate::gfx::bigtext::{render_with, BigTextStyle, GlyphScale};
    use crate::gfx::mosaic::MosaicMode;
    use crate::render::paint::GradientSpec;

    const INK: Rgba = Rgba::rgb(240, 240, 240);
    const GROUND: Rgba = Rgba::rgb(20, 22, 30);
    // The dark end sits close to the ground: fitting shapes against it
    // would lose the letters.
    const DARK: Rgba = Rgba::rgb(40, 40, 60);
    const BRIGHT: Rgba = Rgba::rgb(255, 200, 80);

    /// In every mode: same glyphs as the flat render, same ground, no
    /// flat ink left behind, and the ramp's ends on the run's ends.
    #[test]
    fn a_gradient_recolors_the_ink_and_changes_no_shape() {
        let spec = GradientSpec::linear(0.0, vec![(0.0, DARK), (1.0, BRIGHT)]).without_dither();
        for mode in [
            MosaicMode::HalfBlock,
            MosaicMode::Quadrant,
            MosaicMode::Sextant,
            MosaicMode::Braille,
        ] {
            let flat_style = BigTextStyle::new(GlyphScale::FLOOR, mode);
            let flat = render_with("HOH", &flat_style, INK, GROUND).unwrap();
            let style = flat_style.ink_gradient(&spec);
            let ramped = render_with("HOH", &style, INK, GROUND).unwrap();
            let cols = flat.cols();
            let (mut first, mut last) = (None, None);
            for (i, (a, b)) in flat.cells().iter().zip(ramped.cells()).enumerate() {
                assert_eq!(a.ch, b.ch, "{mode:?} cell {i}: glyph moved");
                for (was, now) in [(a.fg, b.fg), (a.bg, b.bg)] {
                    if was != INK {
                        assert_eq!(was, now, "{mode:?} cell {i}: non-ink recolored");
                        continue;
                    }
                    assert_ne!(now, INK, "{mode:?} cell {i}: flat ink left");
                    match i as u32 % cols {
                        0 => first = Some(now),
                        c if c == cols - 1 => last = Some(now),
                        _ => {}
                    }
                }
            }
            assert_eq!(first, Some(DARK), "{mode:?}");
            assert_eq!(last, Some(BRIGHT), "{mode:?}");
        }
    }
    /// The style stays `Copy` with a gradient set (delete
    /// `InlineGradient` in favour of `GradientSpec` and this stops
    /// compiling), and a spec with more than MAX_STOPS stops keeps its
    /// exact end colors through the resample.
    #[test]
    fn style_stays_copy_and_long_specs_keep_their_ends() {
        fn consumes(_: BigTextStyle) {}
        let spec = GradientSpec::linear(0.0, vec![(0.0, DARK), (1.0, BRIGHT)]).without_dither();
        let style = BigTextStyle::new(GlyphScale::FLOOR, MosaicMode::HalfBlock).ink_gradient(&spec);
        consumes(style);
        consumes(style); // Copy: the first call did not move it.

        let many: Vec<(f32, Rgba)> = (0..12)
            .map(|i| (i as f32 / 11.0, Rgba::rgb((i * 20) as u8, 0, 0)))
            .collect();
        let long = GradientSpec::linear(0.0, many).without_dither();
        let inline = crate::gfx::bigtext::InlineGradient::from(&long);
        let resampled = inline.spec();
        assert_eq!(resampled.stops.len(), 8, "resampled to MAX_STOPS");
        assert_eq!(resampled.stops[0].1, Rgba::rgb(0, 0, 0), "first stop kept");
        assert_eq!(
            resampled.stops[7].1,
            Rgba::rgb(220, 0, 0),
            "last stop kept"
        );
    }
}
