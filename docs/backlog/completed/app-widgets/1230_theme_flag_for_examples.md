# 1230 — Examples take `--theme` as a flag, not an env var

## Metadata
- Created: 2026-12-29 (0.12.0 workspace-chrome wave, adversarial
  review follow-up)
- Status: Completed
- Track: app-widgets (examples hygiene; the capture pipeline is the
  one consumer to migrate with it)
- Completed: 2026-12-29 (same wave, operator order: "this must be
  --parameter and something customizable for the component")

## Problem

Every example reads `ABSTRACTTUI_THEME` to pick its starting theme —
an environment-variable configuration knob. The owner's standing rule
is explicit: configuration goes through flags and settings surfaces;
env vars are for credentials. New examples keep copying the pattern
because the sweep sets the variable (the 0.12.0 wave's three new
examples copied it verbatim, flagged in review).

## What we want

One sweep: every runnable example accepts `--theme <id>` (std::env::args,
no new dependency), the capture pipeline passes the flag instead of
the variable, and the env-var read is deleted. One example converted
first to pin the recipe; the rest mechanically. The flag is additive
for users (`cargo run --example shell -- --theme paper`).

## Validation

- `grep -r ABSTRACTTUI_THEME examples/ src/` → only the deprecation
  note (or nothing).
- The capture review sweep renders byte-identical shots through the
  flag path.

## What landed (2026-12-29)

Every example now takes `--theme <id>` (30 files — the uniform env read
replaced by a uniform argv parse feeding `set_theme_by_id`, the
component-level API, which remains the way an app wires its own flag or
settings page). The dashboard's two knobs became flags too:
`--theme <id>` (was `ABSTRACTTUI_START_THEME`) and `--fixed-clock
<secs>` (was `ABSTRACTTUI_FIXED_CLOCK`, now a `OnceLock` set from
main). `splash` lost its `ABSTRACTTUI_SPLASH` env fallback (the
`--3d`/`--2d` flags already existed). The capture pipeline's `Shot`
grew an `args` slot and passes flags to the pty child; its `env` slot
is now documented as capability-gates-only.

RULING on the one env var kept: `ABSTRACTTUI_NO_SPLASH` is a
library-level suppression gate in the `NO_COLOR`/`TERM=dumb` family —
an external environment VETO, not a tunable — and stays (src/boot
documents it alongside those two). Everything configurable travels as
a parameter.

Validation: `grep -rn ABSTRACTTUI_THEME` over code and living docs →
zero (only archived `reviews/` history mentions the old convention);
all examples build; the capture review sweep re-run through the flag
path — dashboard shots eyeballed showing the dawn theme and the
12:34:56 pinned clock.
