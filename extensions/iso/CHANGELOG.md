# Changelog — abstracttui-iso

All notable changes to this crate are documented here (family crates
own their changelogs; core's CHANGELOG covers the engine). The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
SemVer.

## [0.2.0] - 2026-12-31

### Changed

- Requires `abstracttui` **0.16** (an engine minor: configurable tab
  styles and antialiased PNG captures). No API change in this crate.

## [0.1.0] - 2026-12-30

### Added

- First release of the isometric scene lane, on `abstracttui` 0.14's
  public API only (ADR-0004 sibling crate):
  - `IsoMap` / `Tile` / `TileCoord` — a rectangular diamond-grid map
    with per-tile kind + elevation; out-of-bounds access refuses, it
    never panics.
  - `TileSet` / `TileEntry` / `blit_over` — an atlas bitmap sliced
    into anchored entries (`from_grid` for uniform faces, `push` for
    overheight art), with clipped straight-alpha compositing.
  - `IsoCamera` / `TileGeometry` — the 2:1 diamond projection,
    `project`/`unproject` ground-level inverses (bit-exact on the
    default power-of-two geometry, within f32 rounding otherwise),
    `pick` (ground-plane), and conservative visible-bounds culling.
  - `render` / `RenderStats` — painter's-order scene rendering
    (tile rows by sum, sprites interleaved after the row they stand
    on) into any `Bitmap`, deterministic byte-for-byte, with honesty
    counters (`missing` names every in-view kind the atlas lacks).
  - `Sprite` — position + elevation + atlas kind; animation and
    semantics stay app-side by design.
  - `Ticker` — fixed-timestep accumulator with a catch-up cap (the
    spiral-of-death guard), clock owned by the app.
  - `IsoView` — the scene as a pure-over-props widget (the
    `Viewport3D` mold): mosaic presentation at any density,
    `supersample(n)` (the scene renders at n x the cell grid and is
    box-averaged down — antialiased edges in any terminal, no
    protocol needed; pair with n x geometry and art),
    `on_tile` press/drag/release gestures with pointer capture,
    `on_hover` (deduped), `on_wheel`, and `stats_into` for the
    honesty line.
- The repo's `iso` example: a Populous-style island sandbox —
  procedural terrain with cliff-skirt art painted in code, sculpting
  by mouse, wandering walkers on the `Ticker`, hover highlight as a
  plain sprite, `RenderStats` in the status bar.
