//! The tile grid: a rectangular map of (kind, elevation) cells.
//!
//! Deliberately semantic-free: a `kind` is an index into the app's
//! [`TileSet`](crate::TileSet), an `elevation` is a unit count the
//! camera turns into pixels. Water, grass, walkability, ownership —
//! all app vocabulary, kept out of the engine's way.

/// A tile address. Signed so arithmetic near the origin (picking,
/// camera math) never underflows; [`IsoMap::get`] answers `None`
/// outside the map.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileCoord {
    /// Column (grows toward the screen's lower-right diamond edge).
    pub x: i32,
    /// Row (grows toward the screen's lower-left diamond edge).
    pub y: i32,
}

impl TileCoord {
    /// A tile address.
    pub const fn new(x: i32, y: i32) -> TileCoord {
        TileCoord { x, y }
    }
}

/// One cell of the map: which atlas tile stands here, and how high.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Tile {
    /// Index into the app's [`TileSet`](crate::TileSet). A kind the
    /// atlas does not define draws nothing and is COUNTED in
    /// [`RenderStats::missing`](crate::RenderStats::missing).
    pub kind: u16,
    /// Height in elevation units; the camera's
    /// [`elevation_step`](crate::TileGeometry::elevation_step) turns
    /// one unit into pixels of lift.
    pub elevation: u8,
}

impl Tile {
    /// A tile of `kind` at `elevation`.
    pub const fn new(kind: u16, elevation: u8) -> Tile {
        Tile { kind, elevation }
    }
}

/// A rectangular grid of [`Tile`]s, row-major, origin `(0, 0)`.
///
/// Plain storage with plain accessors: mutation is `set`/`get_mut`,
/// and reactivity stays app-side (bump a signal after editing, exactly
/// as [`IsoView`](crate::IsoView) documents).
#[derive(Clone, Debug)]
pub struct IsoMap {
    w: i32,
    h: i32,
    tiles: Vec<Tile>,
}

impl IsoMap {
    /// A `w` x `h` map filled with `fill`. Zero-area maps are valid
    /// (they render nothing); negative dimensions clamp to zero.
    pub fn new(w: i32, h: i32, fill: Tile) -> IsoMap {
        let w = w.max(0);
        let h = h.max(0);
        IsoMap {
            w,
            h,
            tiles: vec![fill; (w as usize) * (h as usize)],
        }
    }

    /// Columns.
    pub fn width(&self) -> i32 {
        self.w
    }

    /// Rows.
    pub fn height(&self) -> i32 {
        self.h
    }

    /// Whether `at` addresses a cell of this map.
    pub fn in_bounds(&self, at: TileCoord) -> bool {
        at.x >= 0 && at.y >= 0 && at.x < self.w && at.y < self.h
    }

    /// The tile at `at`; `None` outside the map.
    pub fn get(&self, at: TileCoord) -> Option<Tile> {
        self.in_bounds(at)
            .then(|| self.tiles[(at.y * self.w + at.x) as usize])
    }

    /// Mutable access to the tile at `at`; `None` outside the map.
    pub fn get_mut(&mut self, at: TileCoord) -> Option<&mut Tile> {
        self.in_bounds(at)
            .then(|| &mut self.tiles[(at.y * self.w + at.x) as usize])
    }

    /// Overwrite one cell; out-of-bounds writes are refused (returns
    /// `false`) rather than panicking — map edits follow mouse input,
    /// and the mouse goes everywhere.
    pub fn set(&mut self, at: TileCoord, tile: Tile) -> bool {
        match self.get_mut(at) {
            Some(slot) => {
                *slot = tile;
                true
            }
            None => false,
        }
    }

    /// All tiles, row-major with their coordinates (tests, save/load,
    /// whole-map passes).
    pub fn iter(&self) -> impl Iterator<Item = (TileCoord, Tile)> + '_ {
        let w = self.w;
        self.tiles
            .iter()
            .enumerate()
            .map(move |(i, t)| (TileCoord::new(i as i32 % w, i as i32 / w), *t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_are_refusals_not_panics() {
        let mut m = IsoMap::new(4, 3, Tile::new(1, 0));
        assert_eq!(m.get(TileCoord::new(3, 2)), Some(Tile::new(1, 0)));
        assert_eq!(m.get(TileCoord::new(4, 0)), None);
        assert_eq!(m.get(TileCoord::new(0, -1)), None);
        assert!(m.set(TileCoord::new(0, 0), Tile::new(7, 2)));
        assert!(!m.set(TileCoord::new(-1, 0), Tile::new(7, 2)));
        assert_eq!(m.get(TileCoord::new(0, 0)), Some(Tile::new(7, 2)));
    }

    #[test]
    fn degenerate_maps_are_valid_and_empty() {
        let m = IsoMap::new(0, 5, Tile::default());
        assert_eq!(m.iter().count(), 0);
        let m = IsoMap::new(-3, 5, Tile::default());
        assert_eq!((m.width(), m.height()), (0, 5));
    }

    #[test]
    fn iter_is_row_major_with_true_coords() {
        let mut m = IsoMap::new(2, 2, Tile::default());
        m.set(TileCoord::new(1, 1), Tile::new(9, 0));
        let v: Vec<_> = m.iter().collect();
        assert_eq!(v[0].0, TileCoord::new(0, 0));
        assert_eq!(v[3], (TileCoord::new(1, 1), Tile::new(9, 0)));
    }
}
