# 0189 — `Popup::on_dismiss` panics when `AnchorGone` fires after the opener's view regenerated and the callback writes the opener's own signals

## Metadata
- Created: 2026-12-29
- Status: Proposed (0.13.0 contest wave — found by the winning worker,
  disclosed in its report; the adversarial judge ranked it "fix or
  file" before merge)
- Track: app-widgets (owned popup substrate)
- Class: footgun (documented-but-easy-to-hit lifetime contract)
- Severity: P2 — the natural way to write the callback (`status.set(...)`)
  is exactly the way that panics on one dismissal route out of six
- Engine: present on 0.13.0

## The evidence

`Popup::on_dismiss` (src/app/anchored_owned.rs, "Register the dismiss
observer") fires with `DismissReason::AnchorGone` when the opener's view
regenerates (dyn_view churn, unmount) while the popup lives. At that
point the opener scope's signals are already freed; a callback that
writes one panics. The 0.13.0 wave fixed the SHUTDOWN route (popups now
end before the app's signals are freed, with a pinned test) but the
regeneration route still relies on a doc sentence: "write to state that
outlives it."

## Why this is a trap

Five of the six dismissal routes (Commit, Escape, OutsidePress, Resize,
shutdown) deliver with the opener alive, so `status.set(...)` works in
every test an app author will think to write. `AnchorGone` from
regeneration is the one route where the same line panics, and dyn_view
regeneration is routine (any reactive dependency of the enclosing view).

## Candidate shapes (decide at implementation)

- Deliver `AnchorGone` BEFORE the opener scope is disposed (reorder in
  the anchor-death cleanup), so the callback sees live signals — if the
  disposal ordering allows it without resurrecting the 0.13.0 shutdown
  bug class.
- Or: swallow writes to dead signals (a freed signal's `set` becomes a
  loud-in-debug no-op) — wider blast radius, needs its own ruling.
- Either way: a pinned test that regenerates the opener's dyn_view with
  the popup open and an `on_dismiss` that writes an opener signal.

## Related

- The 0.13.0 shutdown fix and its test (same contract, other route).
- 0185 (dyn_view regeneration family).
