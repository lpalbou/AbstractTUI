//! Pointer-motion escalation while an owned popup is open — split from
//! `driver.rs` (file budget, the `driver_suspend.rs` sibling pattern).
//!
//! A menu's highlight follows the pointer, and that needs motion reports
//! with NO button held (mode 1003). A default session runs in 1002, which
//! sends none, and arming 1003 for the whole run would wake every idle
//! app on every pointer cell. So the mode follows the popups: the turn
//! that opens the first one escalates, the turn that closes the last one
//! puts back exactly the mode that was replaced.
//!
//! The question "is a popup open" is asked of the live overlay layers
//! (`Overlays::popup_wants_motion`), never of a counter: a layer can go
//! away by several routes, and a missed decrement would leave the
//! terminal in 1003 for the rest of the run.

use crate::term::{MouseMode, Terminal};

use super::driver::Driver;
use super::App;

/// The driver's record of what it did to the session's mouse mode.
#[derive(Default)]
pub(super) struct PointerMotion {
    /// The mode an escalation replaced; `Some` = escalated right now.
    replaced: Option<MouseMode>,
    /// The app handed the pointer to the terminal (native selection,
    /// `mouse_capture`). Retargeting would re-arm reporting under the
    /// user's drag, so the sync waits for the resume.
    pub(super) suspended: bool,
    /// The session never asked for the mouse, or the terminal refused
    /// the verb (said once): nothing further to try.
    unavailable: bool,
}

impl PointerMotion {
    pub(super) fn entered(mode: MouseMode) -> PointerMotion {
        PointerMotion {
            // `Off` is the app's exact posture: a popup must not switch
            // on a mouse the app declined. In `AnyMotion` motion already
            // flows.
            unavailable: mode != MouseMode::ButtonDrag,
            ..PointerMotion::default()
        }
    }
}

impl Driver {
    /// Match the mouse mode to the popups open at the end of phase U.
    /// Costs one scan of the live layers per turn and writes only on a
    /// transition.
    pub(super) fn sync_pointer_motion(&mut self, app: &mut App, term: &mut dyn Terminal) {
        if self.motion.unavailable || self.motion.suspended {
            return;
        }
        // Two consumers of buttonless motion: popup hover highlights,
        // and pointer-shape feedback (the shape must change as the
        // pointer crosses a button — which IS a motion report with no
        // button held). On OSC 22 terminals the pointer lane keeps 1003
        // armed for the session; every report it costs has a consumer,
        // and an idle app still pays nothing while the pointer is still.
        let wanted = self.overlays.popup_wants_motion() || self.pointer.wants_motion();
        let target = match (wanted, self.motion.replaced) {
            (true, None) => MouseMode::AnyMotion,
            (false, Some(mode)) => mode,
            _ => return,
        };
        // Flushed here: the closing turn may render nothing, and an
        // unflushed disarm would leave an idle app in 1003.
        let switched = term
            .set_mouse_mode(target)
            .and_then(|prev| term.flush().map(|()| prev));
        match switched {
            Ok(prev) => self.motion.replaced = wanted.then_some(prev),
            Err(e) => {
                self.motion.unavailable = true;
                app.push_startup_notice(format!(
                    "popups: hover highlight unavailable, this terminal cannot switch mouse mode ({e})"
                ));
            }
        }
    }
}

#[cfg(test)]
#[path = "driver_motion_tests.rs"]
mod tests;
