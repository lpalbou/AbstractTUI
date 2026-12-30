//! Things standing on the map: position + art, nothing else.

/// One drawable object at a continuous tile-space position.
///
/// `x`/`y` live in the same continuous space as picking: tile
/// `(tx, ty)` covers `[tx, tx+1) x [ty, ty+1)`, so a sprite standing
/// on the center of tile `(3, 4)` sits at `(3.5, 4.5)`. The atlas
/// entry's anchor lands on the sprite's projected ground point.
///
/// Animation is the app's business, by design: a "frame" is just which
/// `kind` you store before the next render — the same purity contract
/// as [`Viewport3D`](abstracttui::widgets::Viewport3D)'s clock-driven
/// `animate`. Facing, health, AI — app vocabulary; keep it in app
/// structs that OWN a `Sprite` (or produce one per frame).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Sprite {
    /// Continuous tile-space x (see the type docs).
    pub x: f32,
    /// Continuous tile-space y.
    pub y: f32,
    /// In elevation units (the camera's `elevation_step` scales it) —
    /// match the tile stood on to stand on top of it.
    pub elevation: f32,
    /// Index into the scene's [`TileSet`](crate::TileSet).
    pub kind: u16,
}

impl Sprite {
    /// A sprite of atlas `kind` standing at `(x, y)`, elevation 0.
    pub fn new(x: f32, y: f32, kind: u16) -> Sprite {
        Sprite {
            x,
            y,
            elevation: 0.0,
            kind,
        }
    }

    /// The same sprite lifted to `elevation` (in elevation units).
    pub fn at_elevation(mut self, elevation: f32) -> Sprite {
        self.elevation = elevation;
        self
    }
}
