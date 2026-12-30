//! Projection: tile space <-> pixel space.
//!
//! The classic 2:1 diamond projection, stated once and used everywhere
//! (rendering, picking, culling all call the same two functions):
//!
//! ```text
//! screen_x = (x - y) * tile_w / 2
//! screen_y = (x + y) * tile_h / 2 - elevation * elevation_step
//! ```
//!
//! Tile `(tx, ty)` covers the CONTINUOUS square `[tx, tx+1) x [ty, ty+1)`,
//! so its diamond-face CENTER projects from `(tx + 0.5, ty + 0.5)` and
//! picking is simply `floor(unproject(pixel))`. Projection and
//! unprojection are inverses at elevation 0 to within f32 rounding —
//! BIT-EXACT when the half-extents are powers of two and the inputs
//! dyadic (the default 16x8 geometry; `*hw` then `/hw` round-trips
//! exactly only then). The round-trip test pins the bit-exact default
//! case; `tests/adv_review.rs` pins the rounding bound for awkward
//! geometry, and picking at face centers holds either way.

use crate::map::TileCoord;

/// Pixel dimensions of the projection, per tile.
///
/// `tile_w` x `tile_h` is the bounding box of one diamond FACE (the
/// classic ratio is 2:1); both are treated as at least 1.
/// `elevation_step` is how many pixels one elevation unit lifts a
/// tile — it is used as given, so 0 flattens elevation entirely.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TileGeometry {
    /// Diamond-face width in pixels (minimum 1).
    pub tile_w: u32,
    /// Diamond-face height in pixels (minimum 1).
    pub tile_h: u32,
    /// Pixels of lift per elevation unit (0 flattens elevation).
    pub elevation_step: u32,
}

impl Default for TileGeometry {
    /// 16x8 faces with 4 px per elevation unit — sized for terminal
    /// mosaic resolutions (an 80x24 cell view at Sextant density is
    /// only 160x72 px; see [`MosaicMode::cell_pixels`]).
    ///
    /// [`MosaicMode::cell_pixels`]: abstracttui::gfx::MosaicMode::cell_pixels
    fn default() -> TileGeometry {
        TileGeometry {
            tile_w: 16,
            tile_h: 8,
            elevation_step: 4,
        }
    }
}

/// Where the view looks: a focus point in tile space projected to the
/// CENTER of a `viewport` (in pixels). Plain data — scrolling is
/// "store a new focus and re-render", no hidden state.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct IsoCamera {
    /// Pixel dimensions of the projection.
    pub geometry: TileGeometry,
    /// Tile-space point shown at the viewport center (fractional:
    /// `(4.5, 4.5)` centers on the face of tile `(4, 4)`).
    pub focus: (f32, f32),
    /// Output size in pixels — normally the target bitmap's size.
    pub viewport: (u32, u32),
}

impl IsoCamera {
    /// A camera with `geometry`, looking at `focus`, rendering into
    /// a `viewport` of pixels.
    pub fn new(geometry: TileGeometry, focus: (f32, f32), viewport: (u32, u32)) -> IsoCamera {
        IsoCamera {
            geometry,
            focus,
            viewport,
        }
    }

    fn half_face(&self) -> (f32, f32) {
        (
            self.geometry.tile_w.max(1) as f32 / 2.0,
            self.geometry.tile_h.max(1) as f32 / 2.0,
        )
    }

    /// Focus in un-offset projection pixels (elevation 0).
    fn focus_px(&self) -> (f32, f32) {
        let (hw, hh) = self.half_face();
        (
            (self.focus.0 - self.focus.1) * hw,
            (self.focus.0 + self.focus.1) * hh,
        )
    }

    /// Tile space -> viewport pixels. `(x, y)` is a CONTINUOUS tile
    /// coordinate (pass `tx as f32 + 0.5` for a face center);
    /// `elevation` is in elevation units, lifting the result up-screen.
    pub fn project(&self, x: f32, y: f32, elevation: f32) -> (f32, f32) {
        let (hw, hh) = self.half_face();
        let px = (x - y) * hw;
        let py = (x + y) * hh - elevation * self.geometry.elevation_step as f32;
        let (fx, fy) = self.focus_px();
        (
            px - fx + self.viewport.0 as f32 / 2.0,
            py - fy + self.viewport.1 as f32 / 2.0,
        )
    }

    /// Viewport pixels -> tile space, assuming elevation 0. The
    /// inverse of [`project`](IsoCamera::project) at ground level
    /// (bit-exact for power-of-two half-extents and dyadic inputs —
    /// the defaults; within f32 rounding otherwise):
    ///
    /// ```text
    /// a = screen_x / (tile_w/2);  b = screen_y / (tile_h/2)
    /// x = (a + b) / 2;            y = (b - a) / 2
    /// ```
    pub fn unproject(&self, px: f32, py: f32) -> (f32, f32) {
        let (hw, hh) = self.half_face();
        let (fx, fy) = self.focus_px();
        let wx = px - self.viewport.0 as f32 / 2.0 + fx;
        let wy = py - self.viewport.1 as f32 / 2.0 + fy;
        let a = wx / hw;
        let b = wy / hh;
        ((a + b) / 2.0, (b - a) / 2.0)
    }

    /// The tile under a pixel: `floor(unproject)`. GROUND-LEVEL
    /// picking — an elevated tile's lifted face reads as the tile
    /// visually behind it (the classic isometric limit; apps that need
    /// elevation-aware picking can probe candidate tiles along the
    /// view diagonal with [`project`](IsoCamera::project)).
    pub fn pick(&self, px: f32, py: f32) -> TileCoord {
        let (x, y) = self.unproject(px, py);
        TileCoord::new(x.floor() as i32, y.floor() as i32)
    }

    /// Conservative tile-coordinate bounds of what can touch the
    /// viewport, for culling: the four viewport corners, each pushed
    /// outward by `expand` pixels (pass the largest atlas-entry size,
    /// plus the maximum elevation lift in `expand.1`), unprojected and
    /// floored/ceiled. Over-inclusive on purpose — a culled-in tile
    /// that lands off-target just clips to nothing.
    pub fn visible_tile_bounds(&self, expand: (f32, f32)) -> (TileCoord, TileCoord) {
        let (vw, vh) = (self.viewport.0 as f32, self.viewport.1 as f32);
        let corners = [
            self.unproject(-expand.0, -expand.1),
            self.unproject(vw + expand.0, -expand.1),
            self.unproject(-expand.0, vh + expand.1),
            self.unproject(vw + expand.0, vh + expand.1),
        ];
        let mut min = (f32::INFINITY, f32::INFINITY);
        let mut max = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for (x, y) in corners {
            min = (min.0.min(x), min.1.min(y));
            max = (max.0.max(x), max.1.max(y));
        }
        (
            TileCoord::new(min.0.floor() as i32, min.1.floor() as i32),
            TileCoord::new(max.0.ceil() as i32, max.1.ceil() as i32),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam() -> IsoCamera {
        IsoCamera::new(TileGeometry::default(), (4.5, 4.5), (160, 96))
    }

    #[test]
    fn round_trips_bit_exactly_on_the_default_dyadic_geometry() {
        // The bit-exact case the docs promise: power-of-two
        // half-extents, dyadic coordinates. The rounding bound for
        // awkward geometry is pinned in tests/adv_review.rs.
        let c = cam();
        for (x, y) in [(0.0, 0.0), (4.5, 4.5), (-3.25, 7.5), (100.0, 0.125)] {
            let (px, py) = c.project(x, y, 0.0);
            let (bx, by) = c.unproject(px, py);
            assert_eq!((bx, by), (x, y), "round trip of ({x}, {y})");
        }
    }

    #[test]
    fn the_focus_projects_to_the_viewport_center() {
        let c = cam();
        assert_eq!(c.project(4.5, 4.5, 0.0), (80.0, 48.0));
    }

    #[test]
    fn elevation_lifts_up_screen_only() {
        let c = cam();
        let (x0, y0) = c.project(4.5, 4.5, 0.0);
        let (x2, y2) = c.project(4.5, 4.5, 2.0);
        assert_eq!(x0, x2);
        assert_eq!(y0 - y2, 2.0 * c.geometry.elevation_step as f32);
    }

    #[test]
    fn picking_matches_the_face_center_convention() {
        let c = cam();
        // The viewport center shows focus (4.5, 4.5) = face of (4, 4).
        assert_eq!(c.pick(80.0, 48.0), TileCoord::new(4, 4));
        // One face-width to the right in screen space is tile (5, 3).
        let (px, py) = c.project(5.5, 3.5, 0.0);
        assert_eq!(c.pick(px, py), TileCoord::new(5, 3));
    }

    #[test]
    fn visible_bounds_cover_every_tile_whose_face_is_on_screen() {
        let c = cam();
        let (min, max) = c.visible_tile_bounds((0.0, 0.0));
        for ty in -20..20 {
            for tx in -20..20 {
                let (px, py) = c.project(tx as f32 + 0.5, ty as f32 + 0.5, 0.0);
                let on = (0.0..160.0).contains(&px) && (0.0..96.0).contains(&py);
                if on {
                    assert!(
                        tx >= min.x && tx <= max.x && ty >= min.y && ty <= max.y,
                        "tile ({tx}, {ty}) visible but culled"
                    );
                }
            }
        }
    }

    #[test]
    fn degenerate_geometry_never_divides_by_zero() {
        let c = IsoCamera::new(
            TileGeometry {
                tile_w: 0,
                tile_h: 0,
                elevation_step: 0,
            },
            (0.0, 0.0),
            (10, 10),
        );
        let (x, y) = c.unproject(3.0, 3.0);
        assert!(x.is_finite() && y.is_finite());
    }
}
