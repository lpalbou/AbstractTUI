# 1270 — Typed toasts + panel chrome (the design-polish wave)

## Metadata
- Created: 2026-12-29 (filed directly in completed/ — the same-wave
  precedent: 0535/0595/0605/0273)
- Status: Completed (2026-12-29, design-polish wave)
- Track: app-kits (continuation band 1250–1290)
- Origin: operator request (interactive session 2026-12-29): "better
  handling of font, colors, alignments, panels, layouts, borders …
  create/improve toaster messages of different types".

## What shipped

Four additive surfaces, no breaking change:

1. **Typed toasts** (`src/app/toast.rs`, split out of popups.rs —
   file-size discipline, public path `app::popups::Toast` unchanged):
   `Toast::info`/`ok`/`warn`/`error` + `show_tone`/`show_tone_with_motion`
   — a `▌` tone bar and glyph (`ℹ ✓ ▲ ✕`) in the semantic ink (reuses
   `widgets::Tone`, no new enum), message in `text` on `surface_raised`,
   per-tone default durations (4/3/6/8 s), word-wrap (cap 44 cols) onto
   continuation rows. `Toast::show` stays the neutral one-row accent
   chip. ALL toasts now join a top-right STACK (thread-local registry
   keyed per overlay world): simultaneous chips rest one under another
   with a one-row gap and close rank on departure (direct layer move,
   zero polling; an early `remove()` leaves its gap until the stack
   next settles — documented).
2. **`Block::footer(text)` + `footer_align`** — bottom-stroke text
   (key-hint home), title ink/truncation rules, default Right;
   implementation shares one `stroke_text` helper with the title.
3. **`BorderKind::Dashed`** — `┄`/`┆` strokes, plain corners.
4. **`Justify::SpaceAround`/`SpaceEvenly`** — n+1 weighted slots
   (edges halved for SpaceAround) through the existing
   largest-remainder `distribute`; single child degenerates to Center.

Prelude additions: `Tone`, `TitleAlign`.

## Validation

- `src/app/toast_tests.rs` (real App+Driver+CaptureTerm, injected
  clock): `toned_chip_wears_bar_glyph_and_wraps`,
  `toasts_stack_and_close_rank_on_departure`. The pinned acceptance
  `toast_overlay_slides_fades_and_idle_returns_to_zero_bytes` still
  green (the neutral face is byte-compatible).
- `src/widgets/block_tests.rs`: `footer_rides_the_bottom_stroke`
  (right default, center, truncation, one-row no-stroke guard),
  `dashed_border_renders`.
- `src/layout/mod.rs`: `justify_space_around_and_evenly` (integer
  shares pinned, single-child centering pinned).
- Examples: `examples/toasts.rs`, `examples/panels.rs` (+ review-shot
  entries `toasts--legend`, `toasts--stacked`, `panels--chrome`);
  docs: CHANGELOG [Unreleased], docs/api.md (Toast, Block, layout
  sections), examples/README.md.

## Follow-ups revealed

- Toast stack reflow is a snap (direct `set_offset`), not an eased
  slide — an eased close-rank needs per-chip position signals; do it
  if a consumer finds the snap jarring.
- Stack overflow beyond the viewport clamps to the bottom edge
  (overlapping in pathological floods) — a queue ("hold until a slot
  frees") is the next shape if a real app floods.
- `Toast` glyph set uses BMP ambiguous-width symbols (`ℹ ▲`) measured
  width 1 by `text::width` — consistent with the engine's own measure;
  revisit only on a field report from a wide-ambiguous terminal.
