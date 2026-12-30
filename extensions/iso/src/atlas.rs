//! Tile art: an atlas bitmap sliced into entries, each with an anchor.
//!
//! THE ANCHOR CONVENTION (the one rule that makes everything line up):
//! an entry's `anchor` is the pixel that lands on the projected point —
//! for a map tile the center of its diamond face, for a sprite its
//! ground point. Art taller than the face (trees, cliffs, walls) simply
//! extends ABOVE the anchor; the painter's order in
//! [`render`](crate::render) makes nearer rows overdraw it correctly.
//!
//! ```text
//!        +--------+  <- entry rect (w x h) in the atlas image
//!        |  tree  |     overheight art rises above the face
//!        |  ....  |
//!        |o######o|  <- bottom face_h rows hold the diamond face
//!        |  o##o  |     anchor = (w / 2, h - face_h / 2)
//!        +--------+
//! ```
//!
//! Where art comes from is the app's business: decode a PNG with
//! `abstracttui::gfx` or paint a [`Bitmap`] in code (the `iso` example
//! does the latter — no asset files).

use abstracttui::gfx::Bitmap;

/// One slice of the atlas: a pixel rect plus its anchor (relative to
/// the rect's own top-left corner).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TileEntry {
    /// Left edge of the slice in the atlas image, in pixels.
    pub x: u32,
    /// Top edge of the slice in the atlas image, in pixels.
    pub y: u32,
    /// Slice width in pixels.
    pub w: u32,
    /// Slice height in pixels.
    pub h: u32,
    /// Anchor x, relative to `(x, y)`: the pixel that lands on the
    /// projected point — see the module docs for the convention.
    pub anchor_x: u32,
    /// Anchor y, relative to `(x, y)` — see `anchor_x`.
    pub anchor_y: u32,
}

/// An atlas image plus its entries. A `kind` (on [`Tile`](crate::Tile)
/// and [`Sprite`](crate::Sprite)) is an index into `entries`, in push /
/// grid order; terrain and sprite art share one set — push sprite
/// entries after the terrain grid.
#[derive(Clone, Debug)]
pub struct TileSet {
    image: Bitmap,
    entries: Vec<TileEntry>,
}

impl TileSet {
    /// An empty set over an atlas image; add slices with
    /// [`push`](TileSet::push).
    pub fn new(image: Bitmap) -> TileSet {
        TileSet {
            image,
            entries: Vec::new(),
        }
    }

    /// Slice a uniform grid of `cell_w` x `cell_h` entries, row-major
    /// (kind 0 = top-left). `face_h` is the diamond-face height in
    /// pixels — normally [`TileGeometry::tile_h`](crate::TileGeometry)
    /// — and sets every anchor to `(cell_w / 2, cell_h - face_h / 2)`:
    /// the face occupies the BOTTOM `face_h` rows, overheight art the
    /// rest. For flat tiles pass `cell_h == face_h`.
    ///
    /// Zero-sized cells yield an entry-less set (renders count the
    /// misses; nothing panics).
    pub fn from_grid(image: Bitmap, cell_w: u32, cell_h: u32, face_h: u32) -> TileSet {
        let mut set = TileSet::new(image);
        if cell_w == 0 || cell_h == 0 {
            return set;
        }
        let anchor_y = cell_h - face_h.min(cell_h).div_ceil(2);
        for y in 0..(set.image.height() / cell_h) {
            for x in 0..(set.image.width() / cell_w) {
                set.push(TileEntry {
                    x: x * cell_w,
                    y: y * cell_h,
                    w: cell_w,
                    h: cell_h,
                    anchor_x: cell_w / 2,
                    anchor_y,
                });
            }
        }
        set
    }

    /// Add an entry; returns the `kind` that now names it.
    pub fn push(&mut self, entry: TileEntry) -> u16 {
        let kind = self.entries.len() as u16;
        self.entries.push(entry);
        kind
    }

    /// The entry a `kind` names; `None` past the end (the renderer
    /// counts such draws in `RenderStats::missing`).
    pub fn get(&self, kind: u16) -> Option<&TileEntry> {
        self.entries.get(kind as usize)
    }

    /// How many entries the set holds.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the set holds no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The atlas image the entries slice.
    pub fn image(&self) -> &Bitmap {
        &self.image
    }

    /// The widest / tallest entry, in pixels — what the renderer feeds
    /// to [`visible_tile_bounds`](crate::IsoCamera::visible_tile_bounds)
    /// so overheight art never pops at the viewport edge.
    pub fn max_entry_size(&self) -> (u32, u32) {
        self.entries
            .iter()
            .fold((0, 0), |(w, h), e| (w.max(e.w), h.max(e.h)))
    }
}

/// Alpha-composite a rect of `src` over `dst` with full clipping:
/// `dst_x`/`dst_y` may be negative or off the far edge, and the source
/// rect is trimmed to `src`'s real size. Straight (non-premultiplied)
/// alpha, standard source-over — the convention of the whole
/// `abstracttui::gfx` pipeline.
#[allow(clippy::too_many_arguments)]
pub fn blit_over(
    dst: &mut Bitmap,
    src: &Bitmap,
    src_x: u32,
    src_y: u32,
    src_w: u32,
    src_h: u32,
    dst_x: i32,
    dst_y: i32,
) {
    // Trim the source rect to the source image.
    let src_w = src_w.min(src.width().saturating_sub(src_x)) as i64;
    let src_h = src_h.min(src.height().saturating_sub(src_y)) as i64;
    // Clip against the destination.
    let x0 = (dst_x as i64).max(0);
    let y0 = (dst_y as i64).max(0);
    let x1 = (dst_x as i64 + src_w).min(dst.width() as i64);
    let y1 = (dst_y as i64 + src_h).min(dst.height() as i64);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let dw = dst.width() as i64;
    let px = dst.pixels_mut();
    for dy in y0..y1 {
        let sy = (src_y as i64 + (dy - dst_y as i64)) as u32;
        let row = src.row(sy);
        for dx in x0..x1 {
            let sx = (src_x as i64 + (dx - dst_x as i64)) as usize;
            let s = row[sx];
            if s.a == 0 {
                continue;
            }
            let i = (dy * dw + dx) as usize;
            px[i] = if s.a == 255 { s } else { s.over(px[i]) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use abstracttui::base::Rgba;

    #[test]
    fn from_grid_slices_row_major_with_face_anchors() {
        let img = Bitmap::new(32, 48, Rgba::TRANSPARENT);
        // 16x24 cells with an 8 px face: 2x2 grid, anchor (8, 20).
        let set = TileSet::from_grid(img, 16, 24, 8);
        assert_eq!(set.len(), 4);
        let e = set.get(2).unwrap(); // second row, first column
        assert_eq!((e.x, e.y, e.w, e.h), (0, 24, 16, 24));
        assert_eq!((e.anchor_x, e.anchor_y), (8, 20));
        assert_eq!(set.get(4), None);
        assert_eq!(set.max_entry_size(), (16, 24));
    }

    #[test]
    fn flat_tiles_anchor_at_the_face_center() {
        let img = Bitmap::new(16, 8, Rgba::TRANSPARENT);
        let set = TileSet::from_grid(img, 16, 8, 8);
        let e = set.get(0).unwrap();
        assert_eq!((e.anchor_x, e.anchor_y), (8, 4));
    }

    #[test]
    fn zero_cells_make_an_empty_set_not_a_panic() {
        let img = Bitmap::new(16, 8, Rgba::TRANSPARENT);
        assert!(TileSet::from_grid(img, 0, 8, 8).is_empty());
    }

    #[test]
    fn blit_clips_all_four_edges_and_blends() {
        let mut dst = Bitmap::new(4, 4, Rgba::rgb(0, 0, 100));
        let src = Bitmap::from_fn(3, 3, |x, y| {
            if (x + y) % 2 == 0 {
                Rgba::new(200, 0, 0, 255)
            } else {
                Rgba::new(0, 200, 0, 128)
            }
        });
        // Hang off the top-left: only the bottom-right 2x2 of src lands.
        blit_over(&mut dst, &src, 0, 0, 3, 3, -1, -1);
        assert_eq!(dst.get(0, 0).unwrap(), Rgba::new(200, 0, 0, 255));
        // Blended pixel: src (1,2) has a=128 over opaque blue.
        let g = dst.get(0, 1).unwrap();
        assert!(g.g > 90 && g.b > 40, "half-alpha green over blue: {g:?}");
        // Hang off the bottom-right; and fully off-canvas is a no-op.
        blit_over(&mut dst, &src, 0, 0, 3, 3, 3, 3);
        blit_over(&mut dst, &src, 0, 0, 3, 3, 40, 40);
        blit_over(&mut dst, &src, 0, 0, 3, 3, -40, 0);
        assert_eq!(dst.get(3, 3).unwrap(), Rgba::new(200, 0, 0, 255));
    }

    #[test]
    fn transparent_source_pixels_leave_the_ground_alone() {
        let mut dst = Bitmap::new(2, 1, Rgba::rgb(9, 9, 9));
        let src = Bitmap::new(2, 1, Rgba::TRANSPARENT);
        blit_over(&mut dst, &src, 0, 0, 2, 1, 0, 0);
        assert_eq!(dst.get(0, 0).unwrap(), Rgba::rgb(9, 9, 9));
    }

    #[test]
    fn source_rect_is_trimmed_to_the_source_image() {
        let mut dst = Bitmap::new(8, 8, Rgba::TRANSPARENT);
        let src = Bitmap::new(2, 2, Rgba::rgb(1, 2, 3));
        // Asking for a 10x10 slice of a 2x2 image must not panic.
        blit_over(&mut dst, &src, 1, 1, 10, 10, 0, 0);
        assert_eq!(dst.get(0, 0).unwrap(), Rgba::rgb(1, 2, 3));
        assert_eq!(dst.get(1, 1).unwrap(), Rgba::TRANSPARENT);
    }
}
