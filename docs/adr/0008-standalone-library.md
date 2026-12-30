# ADR-0008: abstracttui is a standalone library — framework membership never constrains it

## Status

Accepted (operator ruling 2026-12-30, recorded the same day).

## Context

abstracttui is developed inside the AbstractFramework monorepo
neighborhood and ships as part of the framework's install story, so
framework packages (abstractcore-console, the gateway console,
abstractcode's TUI) are its most visible consumers. That proximity
keeps inviting coupling: on 2026-12-30, hours after the v0.14.0
release, a downstream session proposed — and this repository's seat
briefly adopted — a convention treating abstracttui and
abstractcore-console as "one release unit" (engine publishes → console
republishes with the bumped pin the same day). The operator rejected
it in plain terms: *"abstracttui is an independent library that could
be used outside of the abstract framework. do not make that kind of
decisions on my behalf. they are separate on purpose."*

The separation is not an accident of history; it is the design. Anyone
building an advanced terminal UI in Rust is the audience — the
framework consoles are reference consumers, not the definition of the
product. Without a ruling, each wave of downstream feedback re-exerts
the same gravitational pull: paired release cadences, framework-shaped
APIs, docs that assume framework context.

## Decision

1. **Identity.** abstracttui is an independent, general-purpose TUI
   engine, MIT-licensed, designed for anyone building advanced
   terminal UIs. Membership in the AbstractFramework family is a
   distribution and validation arrangement — framework apps are
   consumers and proving grounds — never an architectural boundary.
2. **Release independence.** abstracttui (and its sibling extension
   family, ADR-0004) releases on its own cadence, from this
   repository's own tag-triggered pipeline, when the operator orders
   it. Its releases are never sequenced with, gated by, or committed
   to any framework package's release. Downstream pin bumps are
   downstream decisions, ordered by the operator case by case; release
   notifications to downstream consumers are version-number FYIs that
   promise nothing.
3. **No framework requirement in the product.** The default build
   depends only on std and the small vetted set in `Cargo.toml` (the
   dependency policy of `docs/design/00-vision.md`). Framework-family
   integration is only ever a default-OFF opt-in (today: the `avatar`
   feature, ADR-0006) and must follow ADR-0004's additivity rule — a
   user who never enables it carries nothing and loses nothing.
   General needs stay general: a capability is designed for the class
   of TUI apps, never shaped around one framework console's calling
   convention.
4. **Docs stand alone.** `README.md`, `docs/`, the examples and the
   agent skill must be complete and comprehensible to a reader who has
   never heard of AbstractFramework. The framework may be mentioned as
   family context; it must never be a prerequisite for installing,
   learning, or operating the library.
5. **Process guard.** Cross-repo process proposals (paired releases,
   shared version lanes, framework-driven API shapes) are surfaced to
   the operator as questions, never adopted by seat-level agreement.
   Adopting one requires the operator's explicit order and, where it
   contradicts this ADR, a superseding ADR in the same change.

## Enforcement

- Manifest review: no `abstract*` crate in default dependencies; any
  framework-family integration arrives as a default-OFF opt-in under
  ADR-0004's classification and review-note path.
- Release review: `release.yml` triggers only on this repository's
  tags and contains no cross-repo steps; release plans put to the
  operator name only this repository's crates.
- Docs review: a framework reference that functions as a prerequisite
  ("requires", "install the framework first", framework-only setup
  steps) is a defect in README/docs/skill.
- Session discipline: a peer session's process proposal gets an
  operator-facing question, not an adoption — the 2026-12-30 reversal
  is the precedent to cite.

## Validation

- The fresh-project registry check (the `install-smoke` pattern run at
  v0.13.0 and v0.14.0): a crate depending only on `abstracttui` from
  crates.io compiles with no framework package present.
- `tools/preflight.sh` and the release workflow run green from this
  repository alone, with no sibling repository checked out.
- `grep -ri abstractframework README.md docs/*.md` returns family
  context at most (as of this ADR: only the security contact email) —
  never a setup prerequisite.
