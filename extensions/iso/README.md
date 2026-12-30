# abstracttui-iso

Isometric tile scenes for
[AbstractTUI](https://github.com/lpalbou/abstracttui): an
[ADR-0004](https://github.com/lpalbou/abstracttui/blob/main/docs/adr/0004-extension-packaging.md)
sibling crate (public core API only, std + `abstracttui` as the whole
dependency posture). The 2D game lane: diamond-grid maps with per-tile
elevation, a sprite atlas with alpha-over blitting, painter's-order
depth, exact screen-to-tile picking, a fixed-timestep ticker, and a
widget that presents the scene in any terminal through core's Unicode
mosaic.

```sh
cargo add abstracttui abstracttui-iso
```

API reference: [docs.rs/abstracttui-iso](https://docs.rs/abstracttui-iso).
A full sandbox (procedural island, terrain sculpting, wandering
sprites) ships as the repo's `iso` example:
`cargo run --example iso`.

## Two layers, cleanly split

- **Scene model → pixels** (`IsoMap`, `TileSet`, `Sprite`, `IsoCamera`,
  `render`): pure data and pure functions. `render` paints a camera's
  view of a map into any `Bitmap` — no terminal, no widget, no
  reactive state. Feed the result to a `FramePlayer`, a PNG encoder,
  or a golden test.
- **Pixels → terminal** (`IsoView`): a widget in the `Viewport3D`
  mold — pure over its props (camera focus arrives as plain floats
  each build; signals live app-side), rendering map + sprites into
  mosaic cells each draw, and *reporting* input (tile press / drag /
  release, hover, wheel) through callbacks. The app owns all state and
  all policy.

## The projection contract

```text
screen_x = (x - y) * tile_w / 2
screen_y = (x + y) * tile_h / 2 - elevation * elevation_step
```

Tile `(tx, ty)` covers the continuous square `[tx, tx+1) x [ty, ty+1)`,
so its face center projects from `(tx + 0.5, ty + 0.5)` and picking is
`floor(unproject(pixel))`. `project`/`unproject` are inverses at
elevation 0 to within f32 rounding — bit-exact for power-of-two tile
extents and dyadic coordinates (the defaults); both cases are pinned
by tests. Picking at elevation is a documented ground-plane
approximation.

## Example

```rust
use abstracttui::gfx::Bitmap;
use abstracttui_iso::{
    render, IsoCamera, IsoMap, Sprite, Tile, TileGeometry, TileSet,
};

// Terrain art: a 2-entry atlas (paint it in code or decode a PNG
// with abstracttui::gfx). from_grid slices 16x8 faces, anchors set.
let atlas = Bitmap::new(32, 8, abstracttui::base::Rgba::rgb(60, 120, 60));
let tiles = TileSet::from_grid(atlas, 16, 8, 8);

let map = IsoMap::new(32, 32, Tile::new(0, 0));
let sprites = [Sprite::new(4.5, 4.5, 1)];

let cam = IsoCamera::new(TileGeometry::default(), (16.0, 16.0), (160, 96));
let mut frame = Bitmap::new(160, 96, abstracttui::base::Rgba::TRANSPARENT);
let stats = render(&mut frame, &map, &tiles, &sprites, &cam);
assert_eq!(stats.missing, 0); // every referenced kind had art
```

For the widget, share the map/tileset/sprites as `Rc` handles, mutate
them from gestures (`on_tile`) or a `Ticker`-paced simulation, and
bump a signal so the view repaints — the repo's `iso` example is the
worked, eyeballed version.

## Resolution in ordinary terminals

The picture is as sharp as cells x mosaic subpixels — no terminal
protocol needed, so this all works everywhere:

- `IsoView::supersample(n)` renders the scene at `n` x the cell grid
  internally and box-averages it down: plain antialiasing through
  ordinary Unicode cells. Pair it with `n`x-scaled `TileGeometry` and
  `n`x art for the same on-screen tile size with smooth edges (the
  `iso` example ships `SCALE = 3`).
- `MosaicMode::Sextant` (2x3 subpixels) is the densest full-color
  mosaic; Braille has more dots but one color pair per cell.
- Cell count is the biggest lever of all: a smaller terminal font
  doubles the scene's pixels for free.

## Honesty markers

`render` returns `RenderStats`: tiles and sprites drawn after culling,
plus `missing` — in-view draw attempts whose `kind` has no atlas
entry. `missing == 0` means the frame is complete; non-zero is your
atlas wiring bug surfaced as a number, never silently absent pixels.

## Determinism

Same map + sprites + camera = identical pixels, byte for byte: the
painter's order is total (row sum, then x, then input order), and the
math sticks to IEEE-exact operations, so golden tests hold across
platforms.

## Limits, stated

- Painter's-order depth shares the classic isometric limit: art much
  taller than its footprint, or extreme neighboring elevation cliffs,
  can overlap a later row. Populous-class terrain composes correctly;
  per-pixel depth is out of scope.
- No camera zoom in v1 — scale is the tile geometry plus the mosaic
  density (`MosaicMode`), both cheap to switch per build.
- No game loop ownership (the `Ticker` is an accumulator you call),
  no pathfinding, no collision, no audio, no asset files. This crate
  draws a correct isometric frame and tells you which tile the mouse
  is on; the game is yours.

## License

MIT, same as AbstractTUI.
