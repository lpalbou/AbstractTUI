//! Window chrome: the header bar (drag surface, title, buttons) and the
//! bordered body. `#[path]` sibling of window.rs (file-size split) —
//! same feature, different file.
//!
//! The header replaces the top border (the tmux/zellij title-bar look):
//! row 0 is a raised strip with the title on the left and the
//! `─`/`□`/`✕` buttons on the right; the body below carries the side and
//! bottom strokes. Minimize clips the layer to exactly row 0, so the
//! header IS the minimized window.
//!
//! Draw purity: every draw closure here paints from values captured at
//! element-build time (the dyn_view rebuilds on signal change); no
//! signal writes, no layer ops from draws.
//!
//! OWNER: WINDOW (wave 0.14).

use std::cell::RefCell;
use std::rc::Rc;

use crate::base::Point;
use crate::layout::{Dimension, Edges, Style as LayoutStyle};
use crate::reactive::{Scope, Signal};
use crate::render::Style;
use crate::ui::{dyn_view, Element, EventCtx, MouseButton, MouseKind, Phase, UiEvent, View};

use super::theme::use_theme;
use super::window::{self, RegRef, WindowMode, WindowState};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Btn {
    Minimize,
    Maximize,
    Close,
}

/// Right-aligned 2-cell button slots for a header `w` cells wide. The
/// drop ladder under width pressure: minimize goes first, then
/// maximize; close NEVER drops (a window you cannot close is a trap).
fn slots(w: i32) -> Vec<(i32, Btn)> {
    let mut out = Vec::new();
    if w >= 3 {
        out.push((w - 3, Btn::Close));
    }
    if w >= 9 {
        out.push((w - 5, Btn::Maximize));
    }
    if w >= 12 {
        out.push((w - 7, Btn::Minimize));
    }
    out
}

fn slot_at(w: i32, x: i32) -> Option<Btn> {
    slots(w)
        .into_iter()
        .find(|(sx, _)| x >= *sx && x < *sx + 2)
        .map(|(_, b)| b)
}

/// The whole window view: header + bordered body hosting `content`.
pub(super) fn chrome(
    cx: Scope,
    reg: RegRef,
    id: u64,
    state: &Rc<RefCell<WindowState>>,
    active: Signal<u64>,
    content: Option<Box<dyn FnOnce(Scope) -> View>>,
) -> View {
    let theme = use_theme(cx);
    let mode = state.borrow().mode;
    let title = state.borrow().title.clone();
    let hover: Signal<Option<Btn>> = cx.signal(None);
    let pressed: Signal<Option<Btn>> = cx.signal(None);
    // The live grab: Some(tree-local press point) while a header drag is
    // in flight. Plain shared state, not a signal — nothing draws it.
    let grab: Rc<RefCell<Option<Point>>> = Rc::new(RefCell::new(None));

    // --- header ------------------------------------------------------------
    let header = {
        let reg = reg.clone();
        let grab = grab.clone();
        let state = state.clone();
        let handler = move |ctx: &mut EventCtx, ev: &UiEvent| {
            // The pointer sliding off the header (into the body, onto
            // another slot's row) must unlight the buttons — the same
            // Enter/Leave contract `hover_signal` rides.
            if matches!(ev, UiEvent::MouseLeave) {
                hover.set_if_changed(None);
                return;
            }
            let UiEvent::Mouse(m) = ev else { return };
            let rect = ctx.current_rect();
            let w = rect.w;
            let local_x = m.pos.x - rect.x;
            match m.kind {
                MouseKind::Down(MouseButton::Left) => {
                    if let Some(b) = slot_at(w, local_x) {
                        pressed.set(Some(b));
                    } else if ctx.click_count() >= 2 {
                        // Double-click on the title: the desktop
                        // toggle. A minimized bar springs back to
                        // where it came from; otherwise maximize and
                        // restore trade places. The second press never
                        // becomes a drag.
                        *grab.borrow_mut() = None;
                        if let Some(inner) = reg.upgrade() {
                            if mode.get_untracked() == WindowMode::Minimized {
                                window::minimize_impl(&inner, id);
                            } else {
                                window::maximize_impl(&inner, id);
                            }
                        }
                    } else {
                        // The grab is window-relative, so it holds for
                        // the whole flight (capture is automatic on
                        // Down; overlay routing follows the gesture
                        // outside the layer).
                        *grab.borrow_mut() = Some(m.pos);
                    }
                    ctx.stop_propagation();
                }
                MouseKind::Drag(MouseButton::Left) => {
                    if pressed.get_untracked().is_some() {
                        // A press that wanders off its button cancels —
                        // it never becomes a drag (desktop rule).
                        if slot_at(w, local_x) != pressed.get_untracked() {
                            pressed.set(None);
                        }
                        ctx.stop_propagation();
                        return;
                    }
                    let Some(g) = *grab.borrow() else { return };
                    let Some(inner) = reg.upgrade() else { return };
                    let origin = ctx.layer_origin();
                    let screen = Point::new(m.pos.x + origin.x, m.pos.y + origin.y);
                    if mode.get_untracked() == WindowMode::Maximized {
                        // Dragging a maximized window restores it under
                        // the cursor (the desktop convention): the grab
                        // re-anchors proportionally into the normal
                        // width, then the drag continues as normal.
                        let nw = state.borrow().normal.w.max(1);
                        let gx = if w > 0 { (g.x * nw) / w } else { 0 };
                        let g2 = Point::new(gx.clamp(0, nw - 1), 0);
                        *grab.borrow_mut() = Some(g2);
                        window::restore_impl(&inner, id, None);
                        window::drag_to(&inner, id, Point::new(screen.x - g2.x, screen.y));
                    } else {
                        window::drag_to(&inner, id, Point::new(screen.x - g.x, screen.y - g.y));
                    }
                    ctx.stop_propagation();
                }
                MouseKind::Up(MouseButton::Left) => {
                    *grab.borrow_mut() = None;
                    let armed = pressed.get_untracked();
                    pressed.set(None);
                    if let Some(b) = armed {
                        if slot_at(w, local_x) == Some(b) {
                            if let Some(inner) = reg.upgrade() {
                                match b {
                                    Btn::Minimize => window::minimize_impl(&inner, id),
                                    Btn::Maximize => window::maximize_impl(&inner, id),
                                    Btn::Close => window::close_impl(&inner, id),
                                }
                            }
                        }
                    }
                    ctx.stop_propagation();
                }
                MouseKind::Move => {
                    hover.set_if_changed(slot_at(w, local_x));
                }
                _ => {}
            }
        };
        let title = title.clone();
        Element::new()
            .style(
                LayoutStyle::default()
                    .width(Dimension::Percent(1.0))
                    .height(Dimension::Cells(1))
                    .shrink(0.0),
            )
            // The header is a drag surface (the open hand), except over
            // its button slots (the hand that clicks). Every mode: a
            // minimized bar drags too.
            .pointer_region(|p, rect| {
                Some(match slot_at(rect.w, p.x - rect.x) {
                    Some(_) => crate::ui::PointerShape::Pointer,
                    None => crate::ui::PointerShape::Grab,
                })
            })
            .on(Phase::Bubble, handler)
            .child(dyn_view(
                LayoutStyle::default()
                    .width(Dimension::Percent(1.0))
                    .height(Dimension::Cells(1)),
                move || {
                    let t = theme.get().tokens;
                    let is_active = active.get() == id;
                    let hover_btn = hover.get();
                    let pressed_btn = pressed.get();
                    let m = mode.get();
                    let title = title.clone();
                    Element::new()
                        .style(
                            LayoutStyle::default()
                                .width(Dimension::Percent(1.0))
                                .height(Dimension::Cells(1)),
                        )
                        .draw(move |canvas, rect| {
                            if rect.is_empty() {
                                return;
                            }
                            draw_header(
                                canvas,
                                rect,
                                &title,
                                m,
                                is_active,
                                hover_btn,
                                pressed_btn,
                                &t,
                            );
                        })
                        .build()
                },
            ))
    };

    // --- body ----------------------------------------------------------
    // Always mounted (minimize hides it by clipping the layer surface,
    // never by unmounting — an input's text survives the round trip).
    // The element DRAWS the fill + frame itself (under its children);
    // the draw peeks the live theme — a read, so draw purity holds, and
    // a theme switch repaints through its global damage.
    //
    // The frame is also the RESIZE surface (the usual window strategy):
    // a side stroke drags one axis, the bottom edge the other, a bottom
    // corner both. The header's top edge stays a move surface.
    let resize = {
        let reg = reg.clone();
        // (grip, window bounds at press): Some while a resize is live.
        let live: Rc<RefCell<Option<(Grip, crate::base::Rect)>>> = Rc::new(RefCell::new(None));
        move |ctx: &mut EventCtx, ev: &UiEvent| {
            let UiEvent::Mouse(m) = ev else { return };
            let rect = ctx.current_rect();
            match m.kind {
                MouseKind::Down(MouseButton::Left) => {
                    if mode.get_untracked() != WindowMode::Normal {
                        return;
                    }
                    let Some(grip) = grip_at(rect, m.pos) else {
                        return;
                    };
                    let Some(inner) = reg.upgrade() else { return };
                    let Some(b) = entry_bounds(&inner, id) else {
                        return;
                    };
                    *live.borrow_mut() = Some((grip, b));
                    ctx.stop_propagation();
                }
                MouseKind::Drag(MouseButton::Left) => {
                    let Some((grip, start)) = *live.borrow() else {
                        return;
                    };
                    let Some(inner) = reg.upgrade() else { return };
                    let origin = ctx.layer_origin();
                    let screen = Point::new(m.pos.x + origin.x, m.pos.y + origin.y);
                    window::resize_to(&inner, id, grip.solve(start, screen));
                    ctx.stop_propagation();
                }
                MouseKind::Up(MouseButton::Left) if live.borrow_mut().take().is_some() => {
                    ctx.stop_propagation();
                }
                _ => {}
            }
        }
    };
    let mut body = Element::new()
        .style(
            LayoutStyle::column()
                .width(Dimension::Percent(1.0))
                .grow(1.0)
                .shrink(1.0)
                .padding(Edges::all(1))
                .clip(),
        )
        // Resize arrows over the frame's grips, matching `grip_at`
        // exactly: a cell that shows an arrow resizes, a cell that
        // resizes shows an arrow. Interior cells answer `None` so the
        // content's own semantics resolve.
        .pointer_region(move |p, rect| {
            use crate::ui::PointerShape;
            if mode.get_untracked() != WindowMode::Normal {
                return None;
            }
            let grip = grip_at(rect, p)?;
            Some(match (grip.west, grip.east, grip.south) {
                (_, true, true) => PointerShape::NwseResize,
                (true, _, true) => PointerShape::NeswResize,
                (_, _, true) => PointerShape::NsResize,
                _ => PointerShape::EwResize,
            })
        })
        .on(Phase::Bubble, resize)
        .draw(move |canvas, rect| {
            if rect.is_empty() {
                return;
            }
            let t = super::theme::current_theme().tokens;
            draw_body_frame(canvas, rect, &t);
        });
    if let Some(f) = content {
        // Content keeps its NATURAL height and the frame clips the
        // surplus (a window is a viewport, not a press): without the
        // shrink(0.0) wrapper, flex would shave rows off the first
        // shrinkable children when the window is smaller than the
        // content wants, crushing labels to nothing.
        body = body.child(
            Element::new()
                .style(
                    LayoutStyle::column()
                        .width(Dimension::Percent(1.0))
                        .grow(1.0)
                        .shrink(0.0),
                )
                .child(f(cx))
                .build(),
        );
    }

    // --- the window ----------------------------------------------------
    let raise_on_press = move |_ctx: &mut EventCtx, ev: &UiEvent| {
        if let UiEvent::Mouse(m) = ev {
            if matches!(m.kind, MouseKind::Down(_)) {
                if let Some(inner) = reg.upgrade() {
                    window::raise_impl(&inner, id);
                }
            }
        }
    };
    Element::new()
        .style(
            LayoutStyle::column()
                .width(Dimension::Percent(1.0))
                .height(Dimension::Percent(1.0)),
        )
        .on(Phase::Capture, raise_on_press)
        .child(header.build())
        .child(body.build())
        .build()
}

#[allow(clippy::too_many_arguments)]
fn draw_header(
    canvas: &mut dyn crate::ui::StyledCanvas,
    rect: crate::base::Rect,
    title: &str,
    mode: WindowMode,
    active: bool,
    hover: Option<Btn>,
    pressed: Option<Btn>,
    t: &crate::theme::TokenSet,
) {
    let bg = t.surface_raised;
    let base = Style::new()
        .fg(if active { t.text } else { t.text_muted })
        .bg(bg);
    canvas.fill_styled(rect, ' ', &base);
    // The active mark: a one-cell accent bar on the left edge.
    if active && rect.w >= 1 {
        canvas.print_styled(
            Point::new(rect.x, rect.y),
            "▎",
            &Style::new().fg(t.accent).bg(bg),
        );
    }
    // Title, truncated to what the buttons leave over.
    let btns = slots(rect.w);
    let btn_left = btns.iter().map(|(x, _)| *x).min().unwrap_or(rect.w);
    let title_x = rect.x + 2;
    let title_max = (rect.x + btn_left - 1 - title_x).max(0);
    let shown = crate::text::truncate_ellipsis(title, title_max);
    canvas.print_styled(Point::new(title_x, rect.y), &shown, &base);
    for (x, b) in btns {
        let glyph = match (b, mode) {
            (Btn::Minimize, _) => "─",
            (Btn::Maximize, WindowMode::Maximized) => "❐",
            (Btn::Maximize, _) => "□",
            (Btn::Close, _) => "✕",
        };
        let ink = if pressed == Some(b) {
            t.accent
        } else if hover == Some(b) {
            match b {
                Btn::Close => t.error,
                _ => t.accent,
            }
        } else if active {
            t.text
        } else {
            t.text_muted
        };
        canvas.print_styled(
            Point::new(rect.x + x, rect.y),
            glyph,
            &Style::new().fg(ink).bg(bg),
        );
    }
}

/// Side + bottom strokes and the surface fill — the header is the top
/// edge, so the frame is `│ … │` down the sides and `╰─…─╯` across the
/// bottom. Activity lives in the header; the frame ink is constant, so
/// the only repaint trigger is the theme switch's global damage.
fn draw_body_frame(
    canvas: &mut dyn crate::ui::StyledCanvas,
    rect: crate::base::Rect,
    t: &crate::theme::TokenSet,
) {
    let fill = Style::new().fg(t.text).bg(t.surface);
    canvas.fill_styled(rect, ' ', &fill);
    let ink = Style::new().fg(t.border).bg(t.surface);
    let bottom = rect.y + rect.h - 1;
    for y in rect.y..bottom {
        canvas.print_styled(Point::new(rect.x, y), "│", &ink);
        if rect.w >= 2 {
            canvas.print_styled(Point::new(rect.x + rect.w - 1, y), "│", &ink);
        }
    }
    if rect.h >= 1 {
        let mut line = String::with_capacity(rect.w.max(0) as usize * 3);
        line.push('╰');
        for _ in 0..(rect.w - 2).max(0) {
            line.push('─');
        }
        if rect.w >= 2 {
            line.push('╯');
        }
        canvas.print_styled(Point::new(rect.x, bottom), &line, &ink);
    }
}

/// Which edges a resize gesture moves. Horizontal: the side strokes;
/// vertical: the bottom row; both: a bottom corner cell.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
struct Grip {
    west: bool,
    east: bool,
    south: bool,
}

impl Grip {
    /// New bounds from the press-time rect and the pointer, with the
    /// MOVING edge pinned so a too-small drag stops at the minimum
    /// instead of pushing the opposite edge.
    fn solve(self, start: crate::base::Rect, screen: Point) -> crate::base::Rect {
        const MIN_W: i32 = 12;
        const MIN_H: i32 = 2;
        let mut r = start;
        if self.east {
            r.w = (screen.x - start.x + 1).max(MIN_W);
        }
        if self.west {
            let right = start.x + start.w;
            r.x = screen.x.min(right - MIN_W);
            r.w = right - r.x;
        }
        if self.south {
            r.h = (screen.y - start.y + 1).max(MIN_H);
        }
        r
    }
}

/// The grip under a body-local press, if any: side strokes resize one
/// axis, the bottom row the other, the bottom corners both.
fn grip_at(rect: crate::base::Rect, pos: Point) -> Option<Grip> {
    if rect.w < 2 || rect.h < 1 {
        return None;
    }
    let west = pos.x == rect.x;
    let east = pos.x == rect.x + rect.w - 1;
    let south = pos.y == rect.y + rect.h - 1;
    (west || east || south).then_some(Grip { west, east, south })
}

/// The window's current screen bounds, read through the registry.
fn entry_bounds(inner: &std::rc::Rc<RefCell<window::Reg>>, id: u64) -> Option<crate::base::Rect> {
    window::entry_layer(inner, id).and_then(|l| l.bounds())
}
