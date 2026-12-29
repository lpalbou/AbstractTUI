//! The gradient-ink pass over a rendered big-text grid. `#[path]` sibling
//! of bigtext.rs (file-size split).

use crate::base::{Point, Rect, Rgba};
use crate::gfx::mosaic::MosaicGrid;
use crate::render::paint::{GradientSpec, InkRamp};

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
            let style = flat_style.ink_gradient(spec.clone());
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
}
