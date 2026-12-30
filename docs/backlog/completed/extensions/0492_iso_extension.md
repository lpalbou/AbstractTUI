# 0492 — `abstracttui-iso`: isometric tile scenes (the 2D game lane)

## Metadata
- Created: 2026-12-30 (authored at completion — the wave was
  operator-ordered directly: "could abstracttui build a Populous /
  old-Diablo class isometric game?" → assessment said yes minus the
  isometric middle layer → "work on it with an adversarial sub agent
  … those would be extensions … like we did for graph and mermaid")
- Status: Completed
- Track: extensions
- Completed: 2026-12-30 — workspace member `extensions/iso`
  (`abstracttui-iso` 0.1.0, unreleased; publishes with the next
  release wave, core first, family after)
- Depends on: core 0.14 public API only (ADR-0004): `gfx::Bitmap`,
  the mosaic ladder (`MosaicMode`/`MosaicRenderer`/`cell_patches`),
  `Rgba::over`, `Element` draw/on_event/drag_zone/pointer,
  `EventCtx::capture_pointer`, `reactive::after` (app-side loops).
- Cross-band relatives (all stay open; see their notes):
  games/0710 (core per-frame task surface — this crate ships a
  fixed-timestep `Ticker` IN THE EXTENSION, the core seam remains
  unshipped), games/0720 (cell-level sprite blits — different
  vocabulary from this crate's pixel-space scenes), games/0730
  (square/hex board math — the diamond projection here is isometric
  only, and its extension placement is the 0400-classification
  precedent 0730 was waiting on).

## ADR status
- Governing ADRs: ADR-0004 (sibling crate, public API only, core
  dependency posture binds — zero new dependencies), ADR-0001
  (additive; core untouched except a root dev-dependency for the
  example). ADR impact: none in core.

## What shipped
Two layers, cleanly split (the crate docs are the contract):
- Scene model → pixels, pure: `IsoMap`/`Tile`/`TileCoord` (bounds
  refuse, never panic), `TileSet`/`TileEntry`/`blit_over` (anchored
  atlas, clipped straight-alpha over), `IsoCamera`/`TileGeometry`
  (2:1 projection; `project`/`unproject` ground-level inverses —
  bit-exact on the default power-of-two geometry, within f32 rounding
  otherwise, both pinned by tests; `pick` = floor(unproject),
  ground-plane by documented approximation; conservative
  `visible_tile_bounds` culling), `render`/`RenderStats` (painter's order: tile rows by
  sum, sprites bucketed after the row they stand on, total
  deterministic ordering — same inputs, identical pixels), `Sprite`
  (position + elevation + kind; semantics stay app-side), `Ticker`
  (fixed-timestep accumulator, catch-up cap, monotonic-safe).
- Pixels → terminal: `IsoView` in the `Viewport3D` mold — pure over
  props, persistent Bitmap + MosaicRenderer in the draw closure,
  `on_tile` Down/Drag/Up with pointer capture (one Down always
  balances one Up, coords ground-plane and unclamped by contract),
  deduped `on_hover` (`Some` in-map / `None` off), `on_wheel`,
  `stats_into(Rc<Cell<RenderStats>>)` (a Cell, not a signal — draw
  purity made structurally safe), and `supersample(n)` — the scene
  renders at n x the cell grid and is box-averaged down
  (alpha-weighted, exact), antialiasing edges in ANY terminal with no
  protocol requirement (added same day on the operator's resolution
  question, constrained to widely-available terminals; the pixel-
  protocol lane remains core's open image-widget seam). Picking,
  determinism and the honesty counters are pinned unchanged under
  supersampling; the example ships SCALE = 3 with its painters
  parameterized, and the A/B zoom was eyeballed (edge blends vs
  staircase, same scene extent).

## Evidence
- Tests: 24 in-crate unit tests (projection round-trip, painter
  order incl. sprite interleave, elevation lift, missing-kind
  honesty, culling, blit clipping on all four edges, ticker cap and
  backwards-clock) + 6 acceptance tests through the real `UiTree`
  with dispatched mouse events (`extensions/iso/tests/view_accept.rs`)
  + 1 doctest. Full workspace suite green; clippy --workspace
  --all-targets 0 warnings; `RUSTDOCFLAGS="-D warnings" cargo doc`
  clean.
- Eyeballed: `examples/iso.rs` (Populous-style island sandbox —
  procedural terrain with CLIFF-SKIRT art so elevation steps read as
  walls, mouse sculpting, walkers on the `Ticker`, hover highlight
  as a plain sprite, `RenderStats` status line) captured via the
  review-shot rig (`iso`, `iso--sculpt` in
  examples/capture/review_shots_chrome.rs) and judged at full size:
  summit plateau with solid walls, beaches, trees, walkers,
  `missing 0`, hover + 3-click raise visible in the sculpt shot.
- Adversarial review: one sub-agent pass over the full crate + the
  example against the attack list; its probe suite is kept as
  `extensions/iso/tests/adv_review.rs`. Findings, all fixed before
  commit: (P1) a signal-driven rebuild mid-gesture orphaned the
  per-build gesture state, so Drag/Up were swallowed after every
  sculpting press — Drag and Up now treat an unknown gesture as a
  continuation (the tree heals pointer capture across the rebuild;
  the red repro went green); chorded second buttons are suppressed so
  Down/Up stay balanced; the "exact inverses" claim was qualified to
  its true scope (bit-exact only for power-of-two extents + dyadic
  inputs); a vacuous coverage filter in the acceptance test was
  replaced with a real cell count; `#![forbid(unsafe_code)]` +
  `#![warn(missing_docs)]` added per the sibling mold (34 items
  documented); the Ticker no longer stores an out-of-order clock
  (a backwards `now` could re-count the rewound gap).

## Boundaries (stated in crate docs, kept)
No game loop ownership, no pathfinding/collision/audio/assets, no
camera zoom in v1 (scale = tile geometry x mosaic density), per-pixel
depth out of scope (painter's-order limit documented with the
overheight/cliff caveat). Hover is progressive enhancement:
conventional terminals report motion only while a button is held
unless a lane escalates (software pointer opt-in or an open popup).
