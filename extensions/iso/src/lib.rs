//! # abstracttui-iso
//!
//! Isometric tile scenes for [AbstractTUI](https://docs.rs/abstracttui):
//! the 2D game lane, an ADR-0004 sibling crate built on core's public
//! API only. Diamond-grid maps with per-tile elevation, a sprite atlas
//! with alpha-over blitting, painter's-order depth, exact
//! screen-to-tile picking, a fixed-timestep ticker, and a widget that
//! presents the scene in any terminal through core's Unicode mosaic.
//!
//! ## Two layers, cleanly split
//!
//! - **Scene model → pixels** ([`IsoMap`], [`TileSet`], [`Sprite`],
//!   [`IsoCamera`], [`render`]): pure data and pure functions. `render`
//!   paints a camera's view of a map into any
//!   [`Bitmap`](abstracttui::gfx::Bitmap) — no terminal, no widget, no
//!   reactive state. Apps that want a different presentation (a
//!   [`FramePlayer`](abstracttui::widgets::FramePlayer) feed, a PNG
//!   export, a test) use this layer directly.
//! - **Pixels → terminal** ([`IsoView`]): a widget in the
//!   `Viewport3D` mold — PURE over its props (camera focus arrives as
//!   plain floats each build; signals live app-side), rendering
//!   map + sprites into mosaic cells each draw — optionally
//!   supersampled ([`IsoView::supersample`]): rendered at n x the
//!   cell grid and box-averaged down, which antialiases edges in ANY
//!   terminal — and REPORTING input (tile press / drag / hover,
//!   wheel steps) through callbacks. The app owns all state and all
//!   policy.
//!
//! ## The projection contract
//!
//! World space is tile coordinates: `x` grows toward the lower-right
//! edge of the screen diamond, `y` toward the lower-left. With tile
//! geometry `(tile_w, tile_h, elevation_step)` in pixels:
//!
//! ```text
//! screen_x = (x - y) * tile_w / 2
//! screen_y = (x + y) * tile_h / 2 - elevation * elevation_step
//! ```
//!
//! [`IsoCamera::project`] and [`IsoCamera::unproject`] are inverses
//! at elevation 0 to within f32 rounding — bit-exact for power-of-two
//! tile extents and dyadic coordinates, which the defaults are (both
//! cases pinned by tests); picking at elevation is a documented
//! approximation (see [`IsoCamera::pick`]).
//!
//! ## Depth: painter's order, honestly stated
//!
//! Tiles draw back-to-front by `x + y` (then `x` within a row);
//! sprites interleave after the tile row their anchor stands on.
//! This is the classic isometric painter's algorithm and shares its
//! limit: an image much taller than its footprint, or an extreme
//! elevation cliff, can overlap a later row. Keep overheight and
//! neighboring elevation deltas modest (Populous-class terrain) and
//! the order is correct; the limit is a property of 2D painters, not
//! a bug this crate can remove.
//!
//! ## Honesty markers
//!
//! [`render`] returns [`RenderStats`]: tiles and sprites drawn, and
//! how many referenced a tile kind the atlas does not define.
//! `missing == 0` means the frame is complete; a non-zero count is the
//! app's bug surfaced, never silently dropped.
//!
//! ## Determinism
//!
//! Same map + sprites + camera = identical pixels. Iteration order is
//! the painter's order, tiebreaks are input order, and the math sticks
//! to IEEE-exact operations (`+ - * /`, `floor`), so golden tests hold
//! across platforms.
//!
//! ## What this crate is NOT
//!
//! No game loop ownership (the [`Ticker`] is an accumulator you call),
//! no pathfinding, no collision, no audio, no asset files — those are
//! the game's. This crate draws a correct isometric frame and tells
//! you which tile the mouse is on.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod atlas;
pub mod camera;
pub mod map;
pub mod scene;
pub mod sprite;
pub mod tick;
pub mod view;

pub use atlas::{blit_over, TileEntry, TileSet};
pub use camera::{IsoCamera, TileGeometry};
pub use map::{IsoMap, Tile, TileCoord};
pub use scene::{render, RenderStats};
pub use sprite::Sprite;
pub use tick::Ticker;
pub use view::{IsoView, TileEvent, TileEventKind};
