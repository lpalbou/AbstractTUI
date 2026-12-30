//! SplitPane: two panes docked on one axis with a 1-cell DRAGGABLE
//! divider — the docked half of workspace chrome (backlog 0580; the
//! overlay half is `app::Drawer`, which covers instead of consuming).
//!
//! ```ignore
//! use abstracttui::prelude::*;
//! // App-owned position: CELLS of the FIRST pane; None = unset (the
//! // split takes half and writes the real count back). Restore-or-
//! // default is one line: `cx.signal(saved)` where saved: Option<i32>.
//! let sidebar = cx.signal(Some(30));
//! let split = SplitPane::vertical(nav_view, body_view)
//!     .position(sidebar)
//!     .min_first(10)
//!     .min_second(20)
//!     .view(cx);
//! ```
//!
//! ## Orientation vocabulary
//!
//! Constructors are named for the DIVIDER's orientation — `Separator`'s
//! vocabulary, and what the eye sees: [`SplitPane::vertical`] draws a
//! `│` wall between a LEFT and a RIGHT pane; [`SplitPane::horizontal`]
//! draws a `─` shelf between a TOP and a BOTTOM pane.
//!
//! ## The position is ONE app-owned `Signal<Option<i32>>`: first-pane cells
//!
//! Cells of the first pane, not a ratio — chosen deliberately:
//! - integer cells are what the solver and the terminal speak; a ratio
//!   would re-round on every resize and drift;
//! - fixed-first is the sidebar semantic (the 0580 default): on a
//!   viewport resize the first pane HOLDS its size and the second
//!   absorbs the change, re-clamped to the floors from the solved rect;
//! - one `Option<i32>` registers as a persistence key in one line (the
//!   control-plane 0340 recipe), and signal-owned state survives theme
//!   rebuilds by construction — build the SplitPane inside your themed
//!   `dyn_view`, keep the signal OUTSIDE it.
//!
//! `None` means "unset" (the `rect_signal` shape — no sentinel in the
//! app's saved state): the split solves to half, then backfills the
//! real cell count as `Some(half)`, so restore-or-default is one signal
//! initialization — `cx.signal(saved)` where `saved: Option<i32>`.
//!
//! ## Gestures
//!
//! The divider is a captured-drag strip: mouse-down auto-captures, so
//! the resize keeps following the pointer after it leaves the 1-cell
//! strip (the `Scroll` thumb pattern), and a bare `Drag` with no live
//! press is somebody else's gesture and moves nothing. The strip
//! declares a `drag_zone`, so screen-text selection stands down over
//! it. Keyboard parity (nothing is drag-only): the divider is
//! focusable; arrows along the axis nudge by 1 cell, Shift+arrow by 5,
//! Enter toggles collapsing the SECOND pane to its floor and back.
//! Collapse is EXPLICIT state (not "the divider sits at the floor"):
//! a viewport growing under a collapsed split keeps it parked at the
//! new floor, the next Enter restores the remembered position, and a
//! drag or nudge ends the collapse.
//!
//! Floors (`min_first`/`min_second`, default 3 cells) clamp every drag,
//! every nudge, and every viewport resize — the solved size feeds back
//! through a probe and an effect re-clamps the signal, so a shrink
//! never leaves a pane below its floor. When the viewport cannot honor
//! both floors the FIRST pane wins (fixed-first).
//!
//! Both panes stay MOUNTED across resizes: the boundary is a signal
//! write feeding `Element::style_signal` (fixed first pane + growing
//! second pane — the flex solver already speaks this; no new layout
//! capability), so widget state inside the panes survives, and a
//! SplitPane nests inside a SplitPane as an ordinary element.
//!
//! Divider inks: `border` at rest, `accent` under the pointer,
//! `border_focus` while focused (a press focuses it, so a live drag
//! wears the focus ink). The strip carries `shrink(0.0)` — a declared
//! fixed size is a promise (0240). Idle cost: zero — no timers, no
//! polling; the one deferred publish rides the solved-size probe and
//! only when the size actually changed.
//!
//! OWNER: REACT.

use std::cell::Cell;
use std::rc::Rc;

use crate::base::{Point, Rgba};
use crate::layout::{Dimension, Direction, Style as LayoutStyle};
use crate::reactive::{Scope, Signal};
use crate::theme::TokenSet;
use crate::ui::{Element, EventCtx, Key, Mods, MouseButton, MouseKind, Phase, Role, UiEvent, View};

use super::scroll::size_probe;

/// Default per-side floor, in cells.
const MIN_DEFAULT: i32 = 3;
/// Arrow nudge, in cells (Shift multiplies to 5).
const NUDGE: i32 = 1;
const NUDGE_SHIFT: i32 = 5;

/// Divider orientation (the constructor vocabulary — see module docs).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Axis {
    /// `│` between left | right.
    Vertical,
    /// `─` between top / bottom.
    Horizontal,
}

/// Clamp a wanted first-pane size to the floors inside `total` cells
/// (the divider's own cell comes off the top). When the box cannot
/// honor both floors, the FIRST pane wins (fixed-first), degrading to
/// whatever fits — never a panic, never a negative size.
fn clamp_pos(want: i32, total: i32, min_first: i32, min_second: i32) -> i32 {
    let available = (total - 1).max(0);
    let lo = min_first.min(available);
    let hi = (available - min_second).max(lo);
    want.clamp(lo, hi)
}

/// Two children split on one axis with a draggable 1-cell divider —
/// resizable by mouse (captured drag), keyboard (arrows while the
/// divider is focused) and programmatic signal writes. Position is an
/// app-owned `Signal<Option<i32>>` (first-pane cells; `None` = unset →
/// half, backfilled). See the
/// [module docs](crate::widgets::split_pane) for the shape rationale,
/// clamping rules and gesture contract.
pub struct SplitPane {
    axis: Axis,
    first: View,
    second: View,
    position: Option<Signal<Option<i32>>>,
    min_first: i32,
    min_second: i32,
    layout: Option<LayoutStyle>,
}

impl SplitPane {
    /// A `│` divider between a LEFT and a RIGHT pane (named for the
    /// divider's orientation — `Separator`'s vocabulary).
    pub fn vertical(first: impl Into<View>, second: impl Into<View>) -> SplitPane {
        SplitPane::new(Axis::Vertical, first.into(), second.into())
    }

    /// A `─` divider between a TOP and a BOTTOM pane.
    pub fn horizontal(first: impl Into<View>, second: impl Into<View>) -> SplitPane {
        SplitPane::new(Axis::Horizontal, first.into(), second.into())
    }

    fn new(axis: Axis, first: View, second: View) -> SplitPane {
        SplitPane {
            axis,
            first,
            second,
            position: None,
            min_first: MIN_DEFAULT,
            min_second: MIN_DEFAULT,
            layout: None,
        }
    }

    /// Bind the split position: CELLS of the first pane, app-owned (the
    /// widget clamps it to the floors on drags, nudges and resizes, and
    /// backfills a `None` "unset" value with the solved half, so
    /// restore-or-default is `cx.signal(saved)` with `saved:
    /// Option<i32>`). Omit it and the split keeps an internal signal —
    /// which dies with the element, so bind one to persist across theme
    /// rebuilds.
    pub fn position(mut self, sig: Signal<Option<i32>>) -> SplitPane {
        self.position = Some(sig);
        self
    }

    /// Floor of the FIRST pane, in cells (default 3). Clamped on every
    /// drag, nudge and viewport resize; when both floors cannot fit,
    /// the first pane's wins.
    pub fn min_first(mut self, cells: i32) -> SplitPane {
        self.min_first = cells.max(0);
        self
    }

    /// Floor of the SECOND pane, in cells (default 3).
    pub fn min_second(mut self, cells: i32) -> SplitPane {
        self.min_second = cells.max(0);
        self
    }

    /// Layout style for the split's own box (size, grow, margin…).
    /// Default: `grow(1.0)` from a zero basis, so the split takes the
    /// leftover space in a flex parent. The DIRECTION is owned by the
    /// split (its axis) and is overridden.
    pub fn layout(mut self, style: LayoutStyle) -> SplitPane {
        self.layout = Some(style);
        self
    }

    /// Canonical one-call build: tokens resolve from the app's theme
    /// context. `element(cx, &tokens)` remains the explicit-theming door.
    pub fn view(self, cx: Scope) -> View {
        let t = crate::widgets::theme_tokens(cx);
        self.element(cx, &t).build()
    }

    pub fn element(self, cx: Scope, t: &TokenSet) -> Element {
        // Inks resolve NOW (damage contract §5): the draw closure picks
        // between captured values, it never computes color.
        let ink_rest = t.border;
        let ink_hover = t.accent;
        let ink_focus = t.border_focus;
        let axis = self.axis;
        let min_first = self.min_first;
        let min_second = self.min_second;
        let pos = self.position.unwrap_or_else(|| cx.signal(None));
        // The split box's solved size (w, h), published by the root's
        // size probe one turn after each solve; (0, 0) = unsolved yet.
        let total: Signal<(i32, i32)> = cx.signal((0, 0));
        let layout = self.layout.unwrap_or_else(|| {
            // basis 0 beside grow: in a flex parent the split takes the
            // LEFTOVER space instead of a content-derived basis (the
            // Scroll default; the 0240 modal-overflow class).
            LayoutStyle::default().grow(1.0).basis(Dimension::Cells(0))
        });
        // The probe records the root RECT; panes solve inside its
        // content box, so the user's padding comes off before clamping.
        let pad = match axis {
            Axis::Vertical => layout.padding.horizontal(),
            Axis::Horizontal => layout.padding.vertical(),
        };
        let along = move |(w, h): (i32, i32)| match axis {
            Axis::Vertical => w - pad,
            Axis::Horizontal => h - pad,
        };

        // The first pane's size as DRAWN right now: `(total_along,
        // clamped)`, `None` until the first solve lands. Untracked —
        // gestures and snapshots are not computations.
        let solved = move || -> Option<(i32, i32)> {
            let t_axis = along(total.get_untracked());
            if t_axis <= 0 {
                return None;
            }
            let want = pos.try_get_untracked()?;
            let want = want.unwrap_or((t_axis - 1) / 2);
            Some((t_axis, clamp_pos(want, t_axis, min_first, min_second)))
        };

        // RENDER-side clamp: the drawn boundary is honest the same
        // frame the probe lands, even before the repair effect below
        // writes the signal (the Scroll offset two-level pattern).
        let first_style = move || {
            let t_axis = along(total.get());
            let want = pos.get();
            let main = if t_axis <= 0 {
                // Unsolved (first frame): an unset position takes half
                // through the solver's own percent math; a bound value
                // shows verbatim and clamps one turn later.
                match want {
                    None => Dimension::Percent(0.5),
                    Some(w) => Dimension::Cells(w.max(0)),
                }
            } else {
                let want = want.unwrap_or((t_axis - 1) / 2);
                Dimension::Cells(clamp_pos(want, t_axis, min_first, min_second))
            };
            let mut s = LayoutStyle::default().clip();
            match axis {
                Axis::Vertical => s.width = main,
                Axis::Horizontal => s.height = main,
            }
            s
        };
        // Panes are MOUNTED ONCE: only their wrapper styles move, so
        // widget state inside survives every resize.
        let first = Element::new().style_signal(first_style).child(self.first);
        let second = Element::new()
            .style(
                LayoutStyle::default()
                    .grow(1.0)
                    .basis(Dimension::Cells(0))
                    .clip(),
            )
            .child(self.second);

        // Enter-collapse state, EXPLICIT (not derived from `cur == hi`,
        // which growth falsifies): `Some(restore)` = collapsed, parked
        // at the second pane's floor with the position to come back to;
        // `None` = expanded. Shared by the Enter toggle (flip), the
        // drag/nudge arms (a manual move ends the collapse) and the
        // resize repair below (growth keeps a collapsed split parked
        // at the NEW floor instead of leaving a half-open pane the
        // next Enter would mistake for expanded and re-collapse,
        // clobbering the restore position).
        let collapsed: Rc<Cell<Option<i32>>> = Rc::default();

        // SIGNAL repair on resize: when the solved box changes, clamp
        // the app's signal down to the floors (and backfill the unset
        // `None` with the solved half); a collapsed split re-parks at
        // the floor instead. Position reads are untracked, so in-range
        // writes — drags included — never re-run this.
        cx.effect({
            let collapsed = collapsed.clone();
            move || {
                let t_axis = along(total.get());
                if t_axis <= 0 {
                    return;
                }
                let Some(cur) = pos.try_get_untracked() else {
                    return;
                };
                let want = if collapsed.get().is_some() {
                    clamp_pos(i32::MAX, t_axis, min_first, min_second)
                } else {
                    cur.unwrap_or((t_axis - 1) / 2)
                };
                let clamped = clamp_pos(want, t_axis, min_first, min_second);
                if Some(clamped) != cur {
                    pos.set(Some(clamped));
                }
            }
        });

        // ---- the divider strip -------------------------------------
        let hovered: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let focus_sig = cx.signal(false);

        let mut divider_style = LayoutStyle::default().shrink(0.0);
        match axis {
            Axis::Vertical => divider_style.width = Dimension::Cells(1),
            Axis::Horizontal => divider_style.height = Dimension::Cells(1),
        }

        let handler = {
            let hovered = hovered.clone();
            let collapsed = collapsed.clone();
            // Pointer grip (first-pane cells minus pointer coordinate at
            // the press): plain state, no re-render on grab.
            let mut grab: Option<i32> = None;
            move |ctx: &mut EventCtx, ev: &UiEvent| match ev {
                // Hover affordance: edge-triggered repaints of the
                // 1-cell strip ONLY (`target_rect` — Enter/Leave are
                // target-only deliveries, so the target is this strip),
                // the same targeted damage the strip's focus edge pays.
                // Zero idle cost (Enter/Leave fire where the app opted
                // into hover motion; a live drag reports regardless).
                UiEvent::MouseEnter => {
                    if !hovered.replace(true) {
                        ctx.request_repaint_rect(ctx.target_rect());
                    }
                }
                UiEvent::MouseLeave => {
                    if grab.is_none() && hovered.replace(false) {
                        ctx.request_repaint_rect(ctx.target_rect());
                    }
                }
                UiEvent::Mouse(m) => {
                    let coord = match axis {
                        Axis::Vertical => m.pos.x,
                        Axis::Horizontal => m.pos.y,
                    };
                    match m.kind {
                        MouseKind::Down(MouseButton::Left) => {
                            // The press takes hold and moves nothing;
                            // pointer capture (automatic on Down) keeps
                            // the drags coming after the pointer leaves
                            // this 1-cell strip.
                            if let Some((_, cur)) = solved() {
                                grab = Some(cur - coord);
                                ctx.stop_propagation();
                            }
                        }
                        MouseKind::Drag(MouseButton::Left) => {
                            // Only OUR gesture resizes: a bare Drag with
                            // no live grab (a lost Up, a foreign capture)
                            // must never teleport the boundary — the
                            // Scroll thumb rule.
                            let Some(off) = grab else { return };
                            if let Some((t_axis, _)) = solved() {
                                // A manual move ends a collapse: the
                                // boundary is wherever the hand put it,
                                // and the resize repair must not park
                                // it back at the floor.
                                collapsed.set(None);
                                pos.set_if_changed(Some(clamp_pos(
                                    coord + off,
                                    t_axis,
                                    min_first,
                                    min_second,
                                )));
                            }
                            ctx.stop_propagation();
                        }
                        MouseKind::Up(MouseButton::Left) => {
                            grab = None;
                            if !ctx.current_rect().contains(m.pos) && hovered.replace(false) {
                                // Released off-strip: recolor the strip.
                                ctx.request_repaint_rect(ctx.current_rect());
                            }
                        }
                        _ => {}
                    }
                }
                UiEvent::Key(k) => {
                    let step = if k.mods.contains(Mods::SHIFT) {
                        NUDGE_SHIFT
                    } else {
                        NUDGE
                    };
                    let delta = match (axis, k.key) {
                        (Axis::Vertical, Key::Left) | (Axis::Horizontal, Key::Up) => -step,
                        (Axis::Vertical, Key::Right) | (Axis::Horizontal, Key::Down) => step,
                        _ if k.key == Key::Enter => 0,
                        _ => return, // not ours: cross-axis arrows bubble
                    };
                    if let Some((t_axis, cur)) = solved() {
                        let next = if k.key == Key::Enter {
                            // Toggle, keyed off the EXPLICIT collapse
                            // flag (never off `cur == hi` — growth moves
                            // `hi` and would re-collapse over the stored
                            // restore): collapsed -> restore; expanded
                            // -> park the SECOND pane at its floor and
                            // remember where we were. The one no-memory
                            // case (rebuilt handler finding the divider
                            // already parked) restores to half.
                            let hi = clamp_pos(i32::MAX, t_axis, min_first, min_second);
                            if let Some(back) = collapsed.take() {
                                back
                            } else if cur >= hi {
                                (t_axis - 1) / 2
                            } else {
                                collapsed.set(Some(cur));
                                hi
                            }
                        } else {
                            // A nudge is a manual move: it ends a
                            // collapse exactly like a drag does.
                            collapsed.set(None);
                            cur + delta
                        };
                        pos.set_if_changed(Some(clamp_pos(next, t_axis, min_first, min_second)));
                    }
                    ctx.stop_propagation();
                }
                _ => {}
            }
        };

        let glyph = match axis {
            Axis::Vertical => '│',
            Axis::Horizontal => '─',
        };
        let hover_ink = hovered.clone();
        let divider = Element::new()
            .style(divider_style)
            // The strip resizes the panes it separates: the resize
            // arrow across its axis.
            .pointer(match axis {
                Axis::Vertical => crate::ui::PointerShape::EwResize,
                Axis::Horizontal => crate::ui::PointerShape::NsResize,
            })
            .focusable()
            // The engine keeps this truthful AND damages the strip on
            // focus edges — the draw below may peek it untracked.
            .focus_within_signal(focus_sig)
            .role(Role::Generic)
            .access_label("split divider")
            .access_value(move || match solved() {
                Some((_, cur)) => format!("{cur} cells"),
                None => String::from("unsolved"),
            })
            // The strip owns left drags: screen-text selection stands
            // down here (the Scroll strip precedent, first-app/1335).
            .drag_zone(|rect| if rect.is_empty() { None } else { Some(rect) })
            .on(Phase::Bubble, handler)
            .draw(move |canvas, rect| {
                if rect.w <= 0 || rect.h <= 0 {
                    return;
                }
                // Plain captured data + untracked peeks only (§5): focus
                // edges damage through the focus-within binding, hover
                // edges requested their repaint in the handler.
                let ink = if focus_sig.is_alive() && focus_sig.get_untracked() {
                    ink_focus
                } else if hover_ink.get() {
                    ink_hover
                } else {
                    ink_rest
                };
                let keep = Rgba::TRANSPARENT;
                match axis {
                    Axis::Vertical => {
                        for y in rect.y..rect.bottom() {
                            canvas.put(Point::new(rect.x, y), glyph, ink, keep);
                        }
                    }
                    Axis::Horizontal => {
                        for x in rect.x..rect.right() {
                            canvas.put(Point::new(x, rect.y), glyph, ink, keep);
                        }
                    }
                }
            });

        let mut root_style = layout;
        root_style.direction = match axis {
            Axis::Vertical => Direction::Row,
            Axis::Horizontal => Direction::Column,
        };
        Element::new()
            .style(root_style)
            .draw(size_probe(cx, total))
            .child(first.build())
            .child(divider.build())
            .child(second.build())
    }
}

#[cfg(test)]
#[path = "split_pane_tests.rs"]
mod tests;
