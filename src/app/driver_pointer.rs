//! Pointer-shape feedback — split from `driver.rs` (file budget, the
//! `driver_motion.rs` sibling pattern).
//!
//! The mouse pointer adapts to what is under it: the hand over
//! anything clickable, the I-beam over editable text, the open hand
//! over a window header, resize arrows over frame grips. The
//! resolution is semantic-first ([`UiTree::pointer_shape_at`]): roles,
//! action spans and link cells the tree already records answer for
//! almost everything, so apps get truthful feedback without annotating
//! anything.
//!
//! TWO LANES deliver the feedback, chosen by terminal evidence:
//!
//! - OSC 22 (`Capabilities::pointer_shapes`): the terminal's real
//!   pointer image changes (kitty, WezTerm, Ghostty, foot). Emitted on
//!   change only; suspend and teardown put the platform arrow back.
//! - SOFTWARE (OPT-IN, default off — [`set_software_pointer`]): on
//!   terminals without OSC 22 the pointer image cannot be changed by
//!   any escape, so an app may opt into the engine rendering the
//!   feedback itself — the cell under the pointer is patched
//!   post-flatten (the selection-layer pattern): resize grips show the
//!   matching arrow glyph, drag surfaces a move cross,
//!   clickable/editable spots reverse-video the cell (SGR 7, so default
//!   colors invert correctly). NOTHING is drawn where nothing is
//!   actionable — and nothing at all without the opt-in: a cell-drawn
//!   cursor is a choice, not something the engine imposes.
//!
//! Shared rules:
//!
//! - RESOLVED AT END OF TURN, never per event: the shape is a function
//!   of what is ON SCREEN. A stationary pointer over content that
//!   changes beneath it — a panel folding, a window dragged away —
//!   updates with the frame that changes it.
//! - STICKY WHILE PRESSED: the shape resolved when the press landed is
//!   locked (its [`held_form`](PointerShape::held_form): `Grab` turns
//!   into `Grabbing`) until the release, so a resize arrow outruns the
//!   frame edge mid-drag instead of flickering through whatever the
//!   pointer crosses.
//!
//! OWNER: KERNEL (driver lane) / REACT owns the resolution.

use crate::base::{Point, Rect};
use crate::render::{Attrs, Cell, Glyph, GlyphPool};
use crate::term::{MouseMode, Terminal};
use crate::ui::{MouseEvent, MouseKind, PointerShape};

use super::driver::Driver;
use super::App;

thread_local! {
    /// App policy for the SOFTWARE lane: default OFF — a cell-drawn
    /// cursor is an opt-in, not something the engine imposes (operator
    /// ruling, 2026-12-30). The ambient-switch shape of
    /// `set_redraw_on_focus_gained`; expose it to users as a `--flag`
    /// or a settings entry, never an environment variable.
    static SOFTWARE_ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Opt into the software pointer: on terminals without OSC 22 the
/// engine draws the feedback into the cells (resize arrows on grips, a
/// move cross on drag surfaces, reverse video on clickables). Default
/// OFF — without it those terminals simply keep their platform
/// pointer. The OSC 22 lane (the REAL pointer adapting, on terminals
/// that speak it) is not affected by this switch: it draws nothing and
/// costs nothing where unsupported. Takes effect at the driver's next
/// turn.
pub fn set_software_pointer(on: bool) {
    SOFTWARE_ON.with(|f| f.set(on));
    crate::reactive::request_frame();
}

/// The current software-lane policy (drained by the driver each turn).
pub(super) fn software_pointer_on() -> bool {
    SOFTWARE_ON.with(|f| f.get())
}

/// The driver's record of the pointer feedback state.
pub(super) struct PointerFeedback {
    /// Terminal speaks OSC 22 (`Capabilities::pointer_shapes`);
    /// refreshed on capability upgrade.
    pub(super) enabled: bool,
    /// The software lane: no OSC 22, but the session has a mouse — the
    /// engine draws the feedback into the cells.
    soft: bool,
    /// Arrow/cross glyph substitutions allowed (UTF-8 session); an
    /// ASCII session degrades to `- | \ / +`.
    unicode: bool,
    /// The wire name last emitted (OSC lane). A fresh session shows
    /// the platform arrow, which is exactly what "default" names.
    current: &'static str,
    /// The shape a held press locked, until its release.
    held: Option<PointerShape>,
    /// Where the pointer last was (screen cells) — the cell the
    /// end-of-turn resolution reads.
    last_pos: Option<Point>,
    /// Software lane: the cell+shape the patch should show this frame
    /// (computed in phase U, painted post-flatten).
    wanted: Option<(Point, PointerShape)>,
    /// Software lane: what the patch painted on the LAST rendered
    /// frame — the cell to damage when the pointer moves on.
    painted: Option<(Point, PointerShape)>,
}

impl PointerFeedback {
    pub(super) fn entered(osc: bool, mouse: MouseMode, unicode: bool) -> PointerFeedback {
        PointerFeedback {
            enabled: osc,
            soft: !osc && mouse != MouseMode::Off,
            unicode,
            current: PointerShape::Default.wire_name(),
            held: None,
            last_pos: None,
            wanted: None,
            painted: None,
        }
    }

    /// Hover feedback needs motion reports with no button held —
    /// consulted by `sync_pointer_motion` alongside the popups. Only
    /// an ACTIVE lane holds the mode: OSC 22 where spoken, the
    /// software lane where opted in; everyone else keeps the
    /// popups-only escalation.
    pub(super) fn wants_motion(&self) -> bool {
        self.enabled || (self.soft && software_pointer_on())
    }

    /// The OSC lane proved itself mid-session (capability upgrade):
    /// the real pointer takes over, the cell patch stands down.
    pub(super) fn set_osc(&mut self, osc: bool) {
        self.enabled = osc;
        if osc {
            self.soft = false;
        }
    }
}

/// The glyph a shape paints in the software lane; `None` = reverse the
/// cell without replacing its glyph (clickable/editable spots keep
/// their content readable). Arrows for grips, a cross for drag
/// surfaces — ASCII twins for non-UTF-8 sessions.
fn soft_glyph(shape: PointerShape, unicode: bool) -> Option<&'static str> {
    match shape {
        PointerShape::EwResize => Some(if unicode { "↔" } else { "-" }),
        PointerShape::NsResize => Some(if unicode { "↕" } else { "|" }),
        PointerShape::NwseResize => Some(if unicode { "↘" } else { "\\" }),
        PointerShape::NeswResize => Some(if unicode { "↙" } else { "/" }),
        PointerShape::Grab | PointerShape::Grabbing | PointerShape::Move => Some("+"),
        _ => None,
    }
}

impl Driver {
    /// Observe a mouse event BEFORE it dispatches: record the position,
    /// and on a press lock the shape the user is looking at right now
    /// (pre-dispatch geometry IS the rendered frame). Cheap: the one
    /// resolution happens only on Down.
    pub(super) fn pointer_on_mouse(&mut self, app: &mut App, m: &MouseEvent) {
        if !self.pointer.enabled && !(self.pointer.soft && software_pointer_on()) {
            return;
        }
        self.pointer.last_pos = Some(m.pos);
        match m.kind {
            MouseKind::Down(_) => {
                let shape = self.resolve_pointer_shape(app, m.pos);
                self.pointer.held = Some(shape.held_form());
            }
            MouseKind::Up(_) => self.pointer.held = None,
            _ => {}
        }
    }

    /// Software lane, resolution half: decide what the cell patch
    /// should show, and damage the cells it enters/leaves so the
    /// compositor rebuilds them from truth. Called at the end of phase
    /// U (a motion with no other consequence still gets its frame) and
    /// again after a render (content may have changed under a
    /// stationary pointer — the next frame corrects). Writes only on
    /// transitions; a still pointer over unchanged content costs one
    /// resolution and nothing else.
    pub(super) fn sync_soft_pointer(&mut self, app: &mut App) {
        let active = self.pointer.soft && software_pointer_on() && !self.motion.suspended;
        let want = if active {
            self.pointer.last_pos.and_then(|pos| {
                let shape = match self.pointer.held {
                    Some(locked) => locked,
                    None => self.resolve_pointer_shape(app, pos),
                };
                // Nothing actionable = nothing drawn: the patch marks
                // affordances, it is not a cursor that chases the mouse.
                (shape != PointerShape::Default).then_some((pos, shape))
            })
        } else {
            None
        };
        if want != self.pointer.painted {
            for p in [want.map(|(p, _)| p), self.pointer.painted.map(|(p, _)| p)]
                .into_iter()
                .flatten()
            {
                // ±1 wide: patching a wide glyph's cell blanks its pair
                // via repair_wide_pairs, so the neighbor recomposes too.
                self.overlays
                    .damage_root_under_rect(Rect::new(p.x - 1, p.y, 3, 1));
            }
            crate::reactive::request_frame();
        }
        self.pointer.wanted = want;
    }

    /// Software lane, paint half (post-flatten, the selection-layer
    /// pattern): patch the composed frame at the pointer cell. Runs
    /// every rendered frame while a patch is wanted; cells the
    /// compositor left alone get byte-identical rewrites, which the
    /// diff never emits.
    pub(super) fn paint_soft_pointer(&mut self) {
        let Some((p, shape)) = self.pointer.wanted else {
            self.pointer.painted = None;
            return;
        };
        let Some(&cell) = self.frame.get(p.x, p.y) else {
            self.pointer.painted = None;
            return;
        };
        // Reverse via SGR 7 (toggle: a cell that was already reversed
        // un-reverses, staying visible), glyph swapped where the shape
        // has one. A continuation cell patches as itself; the pair
        // repair blanks the orphaned leader.
        let attrs = Attrs::from_bits_truncate(cell.attrs.bits() ^ Attrs::REVERSE.bits());
        let glyph = soft_glyph(shape, self.pointer.unicode)
            .and_then(|s| {
                let mut pool = GlyphPool::default();
                Glyph::new(s, &mut pool)
            })
            .filter(|g| g.width() == 1)
            .unwrap_or(if cell.glyph.is_continuation() {
                Glyph::SPACE
            } else {
                cell.glyph
            });
        self.frame.put_composed(
            p.x,
            p.y,
            Cell {
                glyph,
                attrs,
                ..cell
            },
        );
        self.frame.repair_wide_pairs(p.y, p.x, p.x + 1);
        self.pointer.painted = self.pointer.wanted;
    }

    /// Match the terminal's pointer shape to what is under the pointer
    /// at the end of a turn. Costs one tree descent per turn with a
    /// known pointer position; writes only on a transition.
    pub(super) fn sync_pointer_shape(&mut self, app: &mut App, term: &mut dyn Terminal) {
        if !self.pointer.enabled {
            return;
        }
        // Mouse reporting handed back to the terminal (native
        // selection): the terminal owns the pointer again — put the
        // platform arrow back and stand down until resume.
        if self.motion.suspended {
            self.emit_pointer_shape(term, PointerShape::Default);
            return;
        }
        let Some(pos) = self.pointer.last_pos else {
            return;
        };
        let shape = match self.pointer.held {
            Some(locked) => locked,
            None => self.resolve_pointer_shape(app, pos),
        };
        self.emit_pointer_shape(term, shape);
    }

    /// What the pointer should look like at screen cell `pos`: overlay
    /// layers first (topmost wins; a modal owns everything), the root
    /// tree when no overlay claims the cell, the platform arrow when
    /// nothing actionable is there.
    fn resolve_pointer_shape(&self, app: &mut App, pos: Point) -> PointerShape {
        match self.overlays.pointer_shape_at(pos) {
            Some(shape) => shape,
            None => app
                .tree()
                .pointer_shape_at(pos)
                .unwrap_or(PointerShape::Default),
        }
    }

    /// Emit `shape` if it differs from what the terminal shows. Its own
    /// flush: a shape-only turn renders nothing, and an unflushed OSC
    /// would lag the hover it answers.
    fn emit_pointer_shape(&mut self, term: &mut dyn Terminal, shape: PointerShape) {
        let name = shape.wire_name();
        if name == self.pointer.current {
            return;
        }
        let mut osc = Vec::with_capacity(8 + name.len());
        osc.extend_from_slice(b"\x1b]22;");
        osc.extend_from_slice(name.as_bytes());
        osc.extend_from_slice(b"\x1b\\");
        if term.write(&osc).and_then(|()| term.flush()).is_err() {
            // A terminal that cannot take the bytes gets no further
            // ones; the platform arrow it keeps IS the degradation,
            // already visible and harmless.
            self.pointer.enabled = false;
            return;
        }
        self.pointer.current = name;
    }

    /// Put the platform arrow back (teardown / suspend-to-shell): the
    /// shell must never inherit a grabbing hand. The software patch
    /// just forgets itself — teardown leaves the screen, and a resume
    /// resyncs every cell anyway.
    pub(super) fn reset_pointer_shape(&mut self, term: &mut dyn Terminal) {
        self.pointer.held = None;
        self.pointer.wanted = None;
        self.pointer.painted = None;
        self.emit_pointer_shape(term, PointerShape::Default);
    }

    /// The terminal window lost focus: the pointer is elsewhere now
    /// (terminals report no motion once it leaves), so a software
    /// patch must not linger at its last position.
    pub(super) fn pointer_focus_lost(&mut self) {
        self.pointer.last_pos = None;
        self.pointer.held = None;
    }
}

#[cfg(test)]
#[path = "driver_pointer_tests.rs"]
mod tests;
