# 1230 — Examples take `--theme` as a flag, not an env var

## Metadata
- Created: 2026-12-29 (0.12.0 workspace-chrome wave, adversarial
  review follow-up)
- Status: Proposed
- Track: app-widgets (examples hygiene; the capture pipeline is the
  one consumer to migrate with it)
- Completed: N/A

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
