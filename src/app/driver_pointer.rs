//! OSC 22 pointer-shape feedback — split from `driver.rs` (file
//! budget, the `driver_motion.rs` sibling pattern).
//!
//! The terminal's mouse pointer adapts to what is under it: the hand
//! over anything clickable, the I-beam over editable text, the open
//! hand over a window header, resize arrows over frame grips. The
//! resolution is semantic-first ([`UiTree::pointer_shape_at`]): roles,
//! action spans and link cells the tree already records answer for
//! almost everything, so apps get truthful feedback without annotating
//! anything.
//!
//! Three rules shape the lane:
//!
//! - RESOLVED AT END OF TURN, never per event: the shape is a function
//!   of what is ON SCREEN, so it is read after this turn's layout and
//!   render (or, on a renderless turn, over the already-solved frame).
//!   A stationary pointer over content that changes beneath it — a
//!   panel folding, a window dragged away — updates with the frame
//!   that changes it.
//! - STICKY WHILE PRESSED: the shape resolved when the press landed is
//!   locked (its [`held_form`](PointerShape::held_form): `Grab` turns
//!   into `Grabbing`) until the release, so a resize arrow outruns the
//!   frame edge mid-drag instead of flickering through whatever the
//!   pointer crosses.
//! - EMITTED ON CHANGE ONLY, and only on terminals whose capability
//!   evidence says they speak OSC 22 (`Capabilities::pointer_shapes`).
//!   Suspending mouse reporting (native selection) and session
//!   teardown both put the platform arrow back.
//!
//! OWNER: KERNEL (driver lane) / REACT owns the resolution.

use crate::base::Point;
use crate::term::Terminal;
use crate::ui::{MouseEvent, MouseKind, PointerShape};

use super::driver::Driver;
use super::App;

/// The driver's record of the terminal's pointer shape.
pub(super) struct PointerFeedback {
    /// Terminal speaks OSC 22 (`Capabilities::pointer_shapes`);
    /// refreshed on capability upgrade.
    pub(super) enabled: bool,
    /// The wire name last emitted. A fresh session shows the platform
    /// arrow, which is exactly what "default" names.
    current: &'static str,
    /// The shape a held press locked, until its release.
    held: Option<PointerShape>,
    /// Where the pointer last was (screen cells) — the cell the
    /// end-of-turn resolution reads.
    last_pos: Option<Point>,
}

impl PointerFeedback {
    pub(super) fn entered(enabled: bool) -> PointerFeedback {
        PointerFeedback {
            enabled,
            current: PointerShape::Default.wire_name(),
            held: None,
            last_pos: None,
        }
    }

    /// Hover feedback needs motion reports with no button held —
    /// consulted by `sync_pointer_motion` alongside the popups.
    pub(super) fn wants_motion(&self) -> bool {
        self.enabled
    }
}

impl Driver {
    /// Observe a mouse event BEFORE it dispatches: record the position,
    /// and on a press lock the shape the user is looking at right now
    /// (pre-dispatch geometry IS the rendered frame). Cheap: the one
    /// resolution happens only on Down.
    pub(super) fn pointer_on_mouse(&mut self, app: &mut App, m: &MouseEvent) {
        if !self.pointer.enabled {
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
    /// shell must never inherit a grabbing hand.
    pub(super) fn reset_pointer_shape(&mut self, term: &mut dyn Terminal) {
        self.pointer.held = None;
        self.emit_pointer_shape(term, PointerShape::Default);
    }
}

#[cfg(test)]
#[path = "driver_pointer_tests.rs"]
mod tests;
