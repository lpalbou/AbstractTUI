//! Tree input: the gesture half of the Tree widget — keyboard
//! vocabulary, mouse clicks/wheel/scrollbar, selection movement and
//! fold toggling (`#[path]` sibling of `tree.rs`, file-size
//! discipline). The contract lives in the
//! [`tree`](super) module docs (the 0570 + 0250 rulings).
//!
//! OWNER: REACT.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use crate::base::Point;
use crate::reactive::Signal;
use crate::ui::{EventCtx, Key, Mods, MouseButton, MouseKind, UiEvent};
use crate::widgets::{row_select, scrollbar, SharedCallback};

use super::model::{self, FlatRow};
use super::settle_index;

/// Everything the event handler shares with the build: the CURRENT
/// flatten, the durable signals, and the callback slots.
pub(super) struct Wires {
    pub rows: Rc<RefCell<Rc<Vec<FlatRow>>>>,
    pub expanded: Signal<HashSet<String>>,
    pub selection: Signal<String>,
    pub last_idx: Signal<usize>,
    pub offset: Signal<i32>,
    pub hover_row: Signal<Option<usize>>,
    pub bar_hot: Signal<bool>,
    pub on_select: SharedCallback<String>,
    pub on_activate: SharedCallback<String>,
}

/// Build the Tree's one bubble-phase event handler.
pub(super) fn handler(w: Wires) -> impl FnMut(&mut EventCtx, &UiEvent) + 'static {
    let Wires {
        rows,
        expanded,
        selection,
        last_idx,
        offset,
        hover_row,
        bar_hot,
        on_select,
        on_activate,
    } = w;
    // Scrollbar grab (rows below the thumb's top edge): a plain cell —
    // a pointer gesture is not app state (the List pattern).
    let grab: Rc<Cell<Option<i32>>> = Rc::new(Cell::new(None));

    // Move the selection to flat row `target` and scroll it into view.
    // ALL bookkeeping lands before the user callback (0250 clause 4):
    // an `on_select` that disposes this Tree's scope must find no
    // widget code left to run on dead signals.
    let select = {
        let rows = rows.clone();
        let on_select = on_select.clone();
        move |target: usize, view_h: i32| {
            let flat = rows.borrow().clone();
            if flat.is_empty() {
                return;
            }
            let target = target.min(flat.len() - 1);
            let key = &flat[target].key;
            let changed = selection.with_untracked(|k| k != key);
            if changed {
                selection.set(key.clone());
            }
            last_idx.set_if_changed(target);
            ensure_visible(offset, target as i32, view_h, flat.len() as i32);
            if changed {
                // Held borrow across `f`: safe — dispatch-only slot
                // (the SharedCallback held-borrow contract).
                if let Some(f) = on_select.borrow_mut().as_mut() {
                    f(flat[target].key.clone());
                }
            }
        }
    };

    // Toggle the fold on flat row `idx` (a branch). On COLLAPSE, a
    // selection that RESOLVES onto the branch row or inside its subtree
    // moves to (or re-anchors on) the branch first — the fold must
    // never leave the selection naming an invisible node. Resolution
    // goes through `settle_index` like draw/keyboard/access do (the
    // remembered-slot rule): a key a data refresh vanished still counts
    // at its settled slot, and collapsing there re-anchors the signal
    // to the branch key instead of keeping the fiction. Writes land
    // before the one callback this can fire (`on_select`).
    let toggle = {
        let rows = rows.clone();
        let on_select = on_select.clone();
        move |idx: usize, view_h: i32| {
            let flat = rows.borrow().clone();
            let Some(row) = flat.get(idx) else { return };
            if !row.is_branch {
                return;
            }
            let mut moved = false;
            if row.expanded {
                let end = model::subtree_end(&flat, idx);
                let slot = last_idx.get_untracked();
                let sel = selection.with_untracked(|k| settle_index(&flat, k, slot));
                let named = selection.with_untracked(|k| k == &row.key);
                if sel.is_some_and(|s| s >= idx && s < end) && !named {
                    selection.set(row.key.clone());
                    last_idx.set_if_changed(idx);
                    moved = true;
                }
            }
            let key = row.key.clone();
            let was_expanded = row.expanded;
            expanded.update(|s| {
                if was_expanded {
                    s.remove(&key);
                } else {
                    s.insert(key.clone());
                }
            });
            ensure_visible(offset, idx as i32, view_h, flat.len() as i32);
            if moved {
                // Held borrow: safe — dispatch-only slot.
                if let Some(f) = on_select.borrow_mut().as_mut() {
                    f(flat[idx].key.clone());
                }
            }
        }
    };

    move |ctx: &mut EventCtx, ev: &UiEvent| {
        let rect = ctx.current_rect();
        let h = rect.h.max(1);
        match ev {
            UiEvent::MouseLeave => {
                hover_row.set_if_changed(None);
                if grab.get().is_none() {
                    bar_hot.set_if_changed(false);
                }
            }
            UiEvent::Key(k) => {
                if k.mods != Mods::NONE {
                    return;
                }
                let flat = rows.borrow().clone();
                let len = flat.len();
                if len == 0 {
                    return;
                }
                let slot = last_idx.get_untracked();
                let Some(cur) = selection.with_untracked(|k| settle_index(&flat, k, slot))
                else {
                    return;
                };
                match k.key {
                    // The 0250 ruling §2: Enter and Space COINCIDE —
                    // toggle on a branch; activate on a leaf (consumed
                    // only when a callback is bound, the 0980 rule).
                    Key::Enter | Key::Char(' ') => {
                        if flat[cur].is_branch {
                            toggle(cur, h);
                            ctx.stop_propagation();
                        } else if let Some(f) = on_activate.borrow_mut().as_mut() {
                            // Held borrow: safe — dispatch-only slot.
                            f(flat[cur].key.clone());
                            ctx.stop_propagation();
                        }
                    }
                    // Right: expand a collapsed branch; step INTO an
                    // expanded one (first child = the next, deeper
                    // row). A leaf's Right is a claimed no-op — the
                    // vocabulary belongs to the tree while focused.
                    Key::Right => {
                        let row = &flat[cur];
                        if row.is_branch && !row.expanded {
                            toggle(cur, h);
                        } else if row.is_branch
                            && cur + 1 < len
                            && flat[cur + 1].depth > row.depth
                        {
                            select(cur + 1, h);
                        }
                        ctx.stop_propagation();
                    }
                    // Left: collapse an expanded branch; otherwise
                    // jump to the parent (root level: claimed no-op).
                    Key::Left => {
                        let row = &flat[cur];
                        if row.is_branch && row.expanded {
                            toggle(cur, h);
                        } else if let Some(p) = model::parent_of(&flat, cur) {
                            select(p, h);
                        }
                        ctx.stop_propagation();
                    }
                    _ => {
                        let Some(target) = row_select::nav_target(k.key, cur, len, h as usize)
                        else {
                            return;
                        };
                        select(target, h);
                        ctx.stop_propagation();
                    }
                }
            }
            UiEvent::Mouse(m) => {
                let flat = rows.borrow().clone();
                let total = flat.len() as i32;
                // The SAME clamp the draw applies: an external fold
                // write can shrink the flatten under the offset signal
                // (only gestures re-clamp it), and hit-testing against
                // the raw offset would aim clicks and hover at rows
                // nobody drew — while stop_propagation still ate the
                // press (dead clicks until a wheel/key self-healed).
                let first = offset.get_untracked().clamp(0, (total - 1).max(0));
                let bar = (total > h).then(|| scrollbar::metrics(rect, 1, first, total));
                let body_w = rect.w - i32::from(bar.is_some());
                let row_at = |pos: Point| -> Option<usize> {
                    if pos.x < rect.x || pos.x >= rect.x + body_w {
                        return None;
                    }
                    let r = pos.y - rect.y + first;
                    (r >= 0 && r < total).then_some(r.max(0) as usize)
                };
                match m.kind {
                    MouseKind::Move => {
                        let over = bar
                            .as_ref()
                            .is_some_and(|b| b.overflows() && b.track.contains(m.pos));
                        bar_hot.set_if_changed(over);
                        hover_row.set_if_changed(if over { None } else { row_at(m.pos) });
                    }
                    MouseKind::ScrollUp | MouseKind::ScrollDown => {
                        let delta = if m.kind == MouseKind::ScrollUp { -3 } else { 3 };
                        let to = (first + delta).clamp(0, (total - h).max(0));
                        // Only a scroller that MOVED owns the wheel;
                        // at either end it bubbles (no dead zone).
                        if offset.set_if_changed(to) {
                            hover_row.set_if_changed(row_at(m.pos));
                            ctx.stop_propagation();
                        }
                    }
                    MouseKind::Up(MouseButton::Left) => {
                        grab.set(None);
                    }
                    MouseKind::Drag(MouseButton::Left) => {
                        // Only OUR grab scrolls; a bare drag belongs
                        // to somebody else's gesture passing through.
                        let Some(dy) = grab.get() else { return };
                        let b = scrollbar::metrics(rect, 1, first, total);
                        if b.overflows() {
                            offset.set_if_changed(scrollbar::offset_at(&b, m.pos.y, dy));
                            hover_row.set_if_changed(row_at(m.pos));
                            ctx.stop_propagation();
                        }
                    }
                    MouseKind::Down(MouseButton::Left) => {
                        // The strip is the bar's: grab the thumb or
                        // teleport from bare track, never the row
                        // under it (the List rule).
                        if let Some(b) = bar.as_ref().filter(|b| b.track.contains(m.pos)) {
                            if let Some(zone) = scrollbar::hit(b, m.pos) {
                                if b.overflows() {
                                    let dy = scrollbar::grab_for(b, zone);
                                    grab.set(Some(dy));
                                    bar_hot.set_if_changed(true);
                                    if matches!(zone, scrollbar::Zone::Track) {
                                        offset.set_if_changed(scrollbar::offset_at(
                                            b, m.pos.y, dy,
                                        ));
                                    }
                                }
                            }
                            ctx.stop_propagation();
                            return;
                        }
                        if let Some(idx) = row_at(m.pos) {
                            let row = &flat[idx];
                            let was_selected = selection.with_untracked(|k| k == &row.key);
                            // BOOKKEEPING first (0250 clause 4): the
                            // fold write (a click on a branch row
                            // TOGGLES, ruling §2), the selection
                            // write, ensure-visible — THEN callbacks.
                            if row.is_branch {
                                let key = row.key.clone();
                                let was_open = row.expanded;
                                expanded.update(|s| {
                                    if was_open {
                                        s.remove(&key);
                                    } else {
                                        s.insert(key.clone());
                                    }
                                });
                            }
                            if !was_selected {
                                selection.set(row.key.clone());
                            }
                            last_idx.set_if_changed(idx);
                            ensure_visible(offset, idx as i32, h, total);
                            if !was_selected {
                                // Held borrow: safe — dispatch-only slot.
                                if let Some(f) = on_select.borrow_mut().as_mut() {
                                    f(flat[idx].key.clone());
                                }
                            } else if !row.is_branch && ctx.click_count() >= 2 {
                                // Double-click on the selected LEAF
                                // activates (the Table convention; a
                                // slow re-click only re-selects).
                                if let Some(f) = on_activate.borrow_mut().as_mut() {
                                    f(flat[idx].key.clone());
                                }
                            }
                        }
                        ctx.stop_propagation();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

/// Scroll `offset` the least amount that brings `row` into a
/// `view_h`-row viewport (uniform one-row nodes — no prefix sums).
fn ensure_visible(offset: Signal<i32>, row: i32, view_h: i32, total: i32) {
    offset.update(|o| {
        if row < *o {
            *o = row;
        }
        if view_h > 0 && row >= *o + view_h {
            *o = row - view_h + 1;
        }
        *o = (*o).clamp(0, (total - view_h.max(1)).max(0));
    });
}
