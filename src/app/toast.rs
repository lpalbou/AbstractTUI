//! Toast: fire-and-forget notification chips — `#[path]` sibling of
//! popups.rs (file-size discipline, the block_close.rs pattern).
//!
//! Two faces, one lifecycle:
//! - [`Toast::show`] — the original neutral chip: one row, accent ink
//!   on `surface_raised`, byte-compatible with every release since the
//!   overlay acceptance pinned it.
//! - [`Toast::info`] / [`ok`](Toast::ok) / [`warn`](Toast::warn) /
//!   [`error`](Toast::error) (and the explicit [`Toast::show_tone`]) —
//!   TYPED chips: a `▌` tone bar and a tone glyph (`ℹ ✓ ▲ ✕`) in the
//!   semantic ink ([`Tone`] — the same vocabulary `Badge` speaks), the
//!   message in `text`, long messages word-wrapped onto continuation
//!   rows under the text column. Per-tone default durations: calmer
//!   news leaves sooner, failures stay readable longer.
//!
//! Every toast — both faces — joins the top-right STACK: simultaneous
//! toasts rest one under another (one blank row between chips) instead
//! of overprinting, and when one leaves, the chips below it close rank.
//! The stack is per-overlay-world and costs nothing while parked: all
//! timing rides signal transitions + one one-shot timer per toast, and
//! a reflow is a direct layer move, never a poll.
//!
//! Dismissal: toasts manage their own lifecycle; the returned
//! [`LayerHandle`] allows early removal (`remove()`). An early removal
//! leaves its gap until the stack next settles (a new toast or a
//! sibling's departure) — the honest cost of not polling.

use std::cell::{Cell as SlotCell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use crate::anim::Easing;
use crate::base::{Point, Rect, Size};
use crate::reactive::{after, animate, Scope};
use crate::render::Style;
use crate::theme::TokenId;
use crate::widgets::Tone;

use super::super::overlays::{LayerHandle, OverlayStore, Overlays};
use super::super::theme::current_theme;
use super::TOAST_Z;

/// Fire-and-forget toast. Returns the layer handle for early dismissal
/// (`remove`); otherwise it manages its own lifecycle. See the
/// module docs above for the two faces and the stack.
pub struct Toast;

/// Entry/exit flight length shared by every toast face.
const MOTION: Duration = Duration::from_millis(200);
/// First stack row (one row down from the top edge, like the original
/// single toast).
const TOP: i32 = 1;
/// Blank rows between stacked chips.
const GAP: i32 = 1;
/// Toned-chip prefix: `▌ g ` (bar, space, glyph, space).
const PREFIX: i32 = 4;
/// Toned-chip wrap cap — chips are glanceable, not documents.
const WRAP_CAP: i32 = Toast::WRAP_CAP;

impl Toast {
    /// Default duration for [`Toast::info`].
    pub const INFO_DURATION: Duration = Duration::from_secs(4);

    /// The column cap a toned chip wraps its message at (narrow
    /// viewports wrap sooner: `viewport.w - 6` rules below this).
    /// Published so callers composing messages can predict the fold
    /// instead of hard-coding the number.
    pub const WRAP_CAP: i32 = 44;
    /// Default duration for [`Toast::ok`].
    pub const OK_DURATION: Duration = Duration::from_secs(3);
    /// Default duration for [`Toast::warn`].
    pub const WARN_DURATION: Duration = Duration::from_secs(6);
    /// Default duration for [`Toast::error`] — failures stay readable.
    pub const ERROR_DURATION: Duration = Duration::from_secs(8);

    /// ~200ms slide+fade in, parked for `duration`, slide+fade out,
    /// layer removed. All timing rides signal transitions + one one-shot
    /// timer — parked toasts cost zero wakeups.
    pub fn show(
        overlays: &Overlays,
        cx: Scope,
        viewport: Size,
        message: impl Into<String>,
        duration: Duration,
    ) -> LayerHandle {
        Self::show_with_motion(overlays, cx, viewport, message, duration, MOTION)
    }

    /// `show` with an explicit slide/fade duration (tests drive frames
    /// on their own clock and want short flights).
    pub fn show_with_motion(
        overlays: &Overlays,
        cx: Scope,
        viewport: Size,
        message: impl Into<String>,
        duration: Duration,
        motion: Duration,
    ) -> LayerHandle {
        show_impl(
            overlays,
            cx,
            viewport,
            message.into(),
            duration,
            motion,
            None,
        )
    }

    /// Informational chip (`ℹ`, the `info` ink), parked
    /// [`INFO_DURATION`](Toast::INFO_DURATION).
    pub fn info(
        overlays: &Overlays,
        cx: Scope,
        viewport: Size,
        message: impl Into<String>,
    ) -> LayerHandle {
        Self::show_tone(
            overlays,
            cx,
            viewport,
            Tone::Info,
            message,
            Self::INFO_DURATION,
        )
    }

    /// Success chip (`✓`, the `ok` ink), parked
    /// [`OK_DURATION`](Toast::OK_DURATION).
    pub fn ok(
        overlays: &Overlays,
        cx: Scope,
        viewport: Size,
        message: impl Into<String>,
    ) -> LayerHandle {
        Self::show_tone(overlays, cx, viewport, Tone::Ok, message, Self::OK_DURATION)
    }

    /// Caution chip (`▲`, the `warn` ink), parked
    /// [`WARN_DURATION`](Toast::WARN_DURATION).
    pub fn warn(
        overlays: &Overlays,
        cx: Scope,
        viewport: Size,
        message: impl Into<String>,
    ) -> LayerHandle {
        Self::show_tone(
            overlays,
            cx,
            viewport,
            Tone::Warn,
            message,
            Self::WARN_DURATION,
        )
    }

    /// Failure chip (`✕`, the `error` ink), parked
    /// [`ERROR_DURATION`](Toast::ERROR_DURATION).
    pub fn error(
        overlays: &Overlays,
        cx: Scope,
        viewport: Size,
        message: impl Into<String>,
    ) -> LayerHandle {
        Self::show_tone(
            overlays,
            cx,
            viewport,
            Tone::Error,
            message,
            Self::ERROR_DURATION,
        )
    }

    /// A typed chip with an explicit tone and duration. `Tone::Accent`
    /// and `Tone::Muted` wear a neutral `•` glyph in their own ink —
    /// the door for brand-toned or deliberately quiet chips.
    pub fn show_tone(
        overlays: &Overlays,
        cx: Scope,
        viewport: Size,
        tone: Tone,
        message: impl Into<String>,
        duration: Duration,
    ) -> LayerHandle {
        Self::show_tone_with_motion(overlays, cx, viewport, tone, message, duration, MOTION)
    }

    /// `show_tone` with an explicit slide/fade duration (the test door,
    /// like [`show_with_motion`](Toast::show_with_motion)).
    pub fn show_tone_with_motion(
        overlays: &Overlays,
        cx: Scope,
        viewport: Size,
        tone: Tone,
        message: impl Into<String>,
        duration: Duration,
        motion: Duration,
    ) -> LayerHandle {
        show_impl(
            overlays,
            cx,
            viewport,
            message.into(),
            duration,
            motion,
            Some(tone),
        )
    }
}

fn tone_glyph(tone: Tone) -> char {
    match tone {
        Tone::Info => 'ℹ',
        Tone::Ok => '✓',
        Tone::Warn => '▲',
        Tone::Error => '✕',
        Tone::Accent | Tone::Muted => '•',
    }
}

fn show_impl(
    overlays: &Overlays,
    cx: Scope,
    viewport: Size,
    message: String,
    duration: Duration,
    motion: Duration,
    tone: Option<Tone>,
) -> LayerHandle {
    let tokens = &current_theme().tokens;
    let ground = tokens.get(TokenId::SurfaceRaised);

    // Geometry + draw content per face.
    let (w, lines, tone_ink, text_ink) = match tone {
        None => {
            // The original neutral chip: one row, " message ", accent ink.
            let ink = tokens.get(TokenId::Accent);
            let w = (crate::text::width(&message) + 2).min(viewport.w.max(1));
            (w, vec![message.clone()], ink, ink)
        }
        Some(tone) => {
            let tone_ink = tokens.get(match tone {
                Tone::Accent => TokenId::Accent,
                Tone::Ok => TokenId::Ok,
                Tone::Warn => TokenId::Warn,
                Tone::Error => TokenId::Error,
                Tone::Info => TokenId::Info,
                Tone::Muted => TokenId::TextMuted,
            });
            let cap = (viewport.w - PREFIX - 2).clamp(1, WRAP_CAP);
            let lines = crate::text::wrap(&message, cap);
            let content = lines
                .iter()
                .map(|l| crate::text::width(l))
                .max()
                .unwrap_or(0);
            let w = (content + PREFIX + 1).min(viewport.w.max(1));
            (w, lines, tone_ink, tokens.get(TokenId::Text))
        }
    };
    let rows = (lines.len() as i32).max(1);
    let x = (viewport.w - w - 1).max(0);
    let rest_y = stack::claim(overlays, viewport, rows);
    // Entry slides from the row above the slot while fading in.
    let bounds = Rect::new(x, (rest_y - 1).max(0), w, rows);
    let max_y = (viewport.h - rows).max(0);

    let glyph = tone.map(tone_glyph);
    let layer = overlays.layer_draw(TOAST_Z, bounds, move |canvas, rect| {
        let body = Style::new().fg(text_ink).bg(ground);
        canvas.fill_styled(rect, ' ', &body);
        match glyph {
            None => {
                // Neutral face: " message " exactly as always.
                canvas.print_styled(Point::new(rect.x + 1, rect.y), &lines[0], &body);
            }
            Some(g) => {
                let bar = Style::new().fg(tone_ink).bg(ground);
                for r in 0..rect.h {
                    canvas.print_styled(Point::new(rect.x, rect.y + r), "▌", &bar);
                }
                canvas.print_styled(Point::new(rect.x + 2, rect.y), &g.to_string(), &bar);
                for (r, line) in lines.iter().enumerate() {
                    canvas.print_styled(
                        Point::new(rect.x + PREFIX, rect.y + r as i32),
                        line,
                        &body,
                    );
                }
            }
        }
    });
    let slot = stack::register(overlays, &layer, rows, x, rest_y, max_y);

    // Progress 0 -> 1 (in), later 1 -> 0 (out); the follower drives
    // offset + opacity per animation frame. The rest row is re-read
    // from the stack slot each run, so a reflow mid-flight lands on the
    // next animation tick.
    let progress = cx.signal(0.0f32);
    let eased = animate(cx, progress, Easing::EaseOut, motion);
    let closing = cx.signal(false);
    let handle = layer.clone();
    cx.effect_labeled("toast-motion", move || {
        let t = eased.get().clamp(0.0, 1.0);
        if !handle.is_alive() {
            return; // dismissed early
        }
        let rest = slot.get();
        let y = (rest - 1) as f32 + t; // one-row slide into the slot
        handle.set_offset(Point::new(x, y.round() as i32));
        handle.set_opacity(t);
        if closing.get() && t <= f32::EPSILON {
            // Slide-out landed: the layer's job is done; the chips
            // below close rank.
            handle.remove();
            stack::reflow();
        }
    });
    progress.set(1.0);
    after(duration, move || {
        // The toast's scope can die before its clock runs out — early
        // dismissal, a closing modal that owned it, world teardown. A
        // one-shot `after` is not scope-bound, so the dead case belongs
        // to the closure (the anchored_completion precedent): a gone
        // toast has nothing to close.
        if !closing.is_alive() {
            return;
        }
        closing.set(true);
        progress.set(0.0);
    });
    layer
}

#[cfg(test)]
#[path = "toast_tests.rs"]
mod tests;

/// The top-right toast stack: a thread-local registry (the UI runtime
/// is single-threaded) of live toast layers, grouped by overlay world.
mod stack {
    use super::*;

    struct Entry {
        /// Which overlay world the toast lives in — two coexisting
        /// `Overlays` (headless rigs) never stack into each other.
        store: Weak<RefCell<OverlayStore>>,
        layer: LayerHandle,
        rows: i32,
        x: i32,
        /// Ceiling for reflow moves (from the viewport at show time).
        max_y: i32,
        /// Current rest row — shared with the toast's motion effect.
        slot: Rc<SlotCell<i32>>,
    }

    thread_local! {
        static STACK: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
    }

    fn prune(entries: &mut Vec<Entry>) {
        entries.retain(|e| e.layer.is_alive());
    }

    /// Rest row for a NEW chip of `rows` rows: below every live chip of
    /// the same overlay world, clamped to the viewport.
    pub(super) fn claim(overlays: &Overlays, viewport: Size, rows: i32) -> i32 {
        let key = Rc::downgrade(overlays.store());
        STACK.with(|s| {
            let mut entries = s.borrow_mut();
            prune(&mut entries);
            let mut y = TOP;
            for e in entries.iter().filter(|e| Weak::ptr_eq(&e.store, &key)) {
                y = y.max(e.slot.get() + e.rows + GAP);
            }
            y.min((viewport.h - rows).max(0))
        })
    }

    /// Record a live chip and hand back its shared rest-row cell (the
    /// motion effect reads it; reflow writes it).
    pub(super) fn register(
        overlays: &Overlays,
        layer: &LayerHandle,
        rows: i32,
        x: i32,
        y: i32,
        max_y: i32,
    ) -> Rc<SlotCell<i32>> {
        let slot = Rc::new(SlotCell::new(y));
        STACK.with(|s| {
            s.borrow_mut().push(Entry {
                store: Rc::downgrade(overlays.store()),
                layer: layer.clone(),
                rows,
                x,
                max_y,
                slot: slot.clone(),
            })
        });
        slot
    }

    /// Close rank after a departure: every surviving chip moves to its
    /// recomputed slot (a direct layer move — parked chips have no
    /// animation to wait for; a chip mid-flight re-reads its slot on
    /// its next animation tick).
    pub(super) fn reflow() {
        STACK.with(|s| {
            let mut entries = s.borrow_mut();
            prune(&mut entries);
            // Group by overlay world, preserving arrival order.
            let mut done: Vec<Weak<RefCell<OverlayStore>>> = Vec::new();
            for i in 0..entries.len() {
                let key = entries[i].store.clone();
                if done.iter().any(|k| Weak::ptr_eq(k, &key)) {
                    continue;
                }
                done.push(key.clone());
                let mut y = TOP;
                for e in entries.iter().filter(|e| Weak::ptr_eq(&e.store, &key)) {
                    let target = y.min(e.max_y);
                    if e.slot.get() != target {
                        e.slot.set(target);
                        e.layer.set_offset(Point::new(e.x, target));
                    }
                    y = target + e.rows + GAP;
                }
            }
        });
    }
}
