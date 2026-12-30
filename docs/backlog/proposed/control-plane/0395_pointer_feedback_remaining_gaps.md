# 0395 — Pointer feedback: the remaining terminal gaps

## Metadata
- Created: 2026-12-30
- Status: Proposed
- Track: control-plane
- Completed: N/A

## ADR status
- Governing ADRs: 0008 (standalone library — any solution stays
  dependency-free and degrades honestly per the engine charter).

## Context

The pointer-feedback lane (shipped unreleased after 0.14.0,
`src/app/driver_pointer.rs`) adapts the pointer to what is under it in
two lanes: OSC 22 changes the REAL pointer image on kitty / WezTerm /
Ghostty / foot (`Capabilities::pointer_shapes`, on by default), and
terminals without the protocol can OPT IN to the SOFTWARE lane
(`app::set_software_pointer(true)`, default off — operator ruling
2026-12-30: a cell-drawn cursor is a choice, not imposed) — the cell
under the pointer is patched post-flatten (resize arrows on grips, a
move cross on drag surfaces, reverse video on clickables, nothing
over plain content). Resolution is semantic-first (`UiTree::pointer_shape_at`:
explicit hint → action span → link → role) and the shape locks to its
held form during a press.

Two genuine gaps remain, both bounded by what terminals offer:

1. **xterm's OSC 22 dialect.** Stock xterm implemented OSC 22 long
   before kitty, but with X11 cursor-font NAMES (`hand2`, `xterm`,
   `sb_h_double_arrow`, …), not CSS names. An xterm-targeted emitter
   (same lane, a name-mapping table, evidence = `XTERM_VERSION`) would
   give real-pointer feedback on stock xterm instead of the software
   lane.
2. **Terminals that never report buttonless motion.** The hover half
   of both lanes rides mouse mode 1003. A terminal that silently stays
   in 1002 (classic Apple Terminal behavior is unverified) shows
   feedback only during presses and drags; there is no reply protocol
   for "did 1003 arm", so the degradation is currently unlabeled.
   Worth a probe-side look (DECRQM 1003 query is the candidate) so the
   degradation can at least be labeled per the charter.

## Proposal

- Add the xterm name table behind the existing
  `Capabilities::pointer_shapes` evidence model (a second wire
  vocabulary, not a second lane); map Default/Pointer/Text/Grab/
  Grabbing/Move/Ew/Ns/Nwse/Nesw to the X11 cursor-font names and emit
  on `XTERM_VERSION` evidence.
- DECRQM-probe mode 1003 during the existing active probe; when the
  terminal answers "not supported", surface the one-time labeled
  notice the mouse-mode refusal path already uses.

## Validation

- caps matrix tests for the xterm evidence; a CaptureTerm scripted
  DECRQM reply for the probe fold; the existing
  `driver_pointer_tests.rs` rig covers both lanes end-to-end.
