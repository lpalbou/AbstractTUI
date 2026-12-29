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
5. **Focus-within + the live pane ring** (same-day follow-up, operator
   ask "highlight the selected panel"): `Element::focus_within_signal`
   — the tree's `:focus-within`, maintained by `set_focus`'s old/new
   path diff (the hover-path precedent) plus a `remove_subtree` sweep
   for the silent focus drop of a `Dyn` rebuild; every flip damages
   the bound element's rect. `Block::focus_within_signal` wears the
   ring off that binding by PEEKING the signal in its draw closure
   (draw purity's untracked read + the transition's damage — zero
   remount, the focused widget undisturbed), and
   `Block::focused_border(kind)` adds a weight change on selection;
   the chrome inset is reserved for whichever ring state draws
   strokes, so children never shift. This supersedes the dashboard's
   per-pane `dyn_view` + inner-widget `focus_signal` recipe, which
   cannot express "any of several focusables inside" and remounts the
   pane on every focus change (dropping focus silently — mount.rs's
   own policy note).
6. **Click-to-focus panes** (same-day follow-up, operator report "I
   have to be very precise on selecting the pane"):
   `Element::click_to_focus` (surfaced as `Block::click_to_focus`).
   The click-targeting rule generalizes — walking up from the hit
   node, the NEAREST focusable or click-to-focus node decides: a
   focusable takes focus itself (unchanged), a click-to-focus pane
   forwards focus INTO itself (`click_focus_target` in `ui/focus.rs`)
   — to the `focus_memory` remembered descendant when recorded, else
   the first focusable with a non-empty rect; focus already inside
   stays put. Dead space in a pane (padding, gaps, border, title) now
   selects the pane instead of doing nothing.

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
- `src/ui/mod_tests.rs`:
  `focus_within_signal_tracks_containment_and_unmount_drop` (Tab in,
  Tab across, Dyn-rebuild silent drop, explicit blur — on wrappers
  that are NOT focusable, which `focus_signal` cannot serve);
  `click_to_focus_forwards_dead_space_presses_into_the_pane` (first
  focusable, memory restore, direct-focusable precedence,
  already-selected no-op, outside dead space inert).
- `src/widgets/block_tests.rs`: `focus_within_ring_follows_the_
  keyboard_live` (two Blocks, no dyn_view: Heavy + `border_focus` on
  the containing pane only, swapping on Tab through pure repaints).
- Examples: `examples/toasts.rs`, `examples/panels.rs`,
  `examples/pane_focus.rs` (+ review-shot entries `toasts--legend`,
  `toasts--stacked`, `panels--chrome`, `pane_focus--selected`,
  `pane_focus--ring-holds`); docs: CHANGELOG 0.11.0, docs/api.md
  (Toast, Block, layout, focus sections), examples/README.md.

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
