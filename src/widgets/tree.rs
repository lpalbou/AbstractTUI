//! Tree: virtualized hierarchy with keyed nodes + lazy children
//! (app-kits 0570).
//!
//! FLATTEN-TO-LIST (the 0570 design ruling): a tree IS the flat list of
//! its visible (expanded) nodes — expand/collapse edits the flattened
//! window, virtualization stays one-dimensional, and the Tree draws its
//! own rows (the Table precedent) instead of forking `List`. Rows are
//! uniform one-cell-high, so the window is a plain slice at the scroll
//! offset; only one screenful ever paints.
//!
//! GESTURE (the 0250 ruling, §2/§4): on a BRANCH, Enter/Space/click
//! TOGGLE the fold (`▸` collapsed / `▾` expanded — the Disclosure
//! glyphs); on a LEAF, Enter (and Space — a leaf has no toggle meaning,
//! the F5 alias rule) ACTIVATES via [`Tree::on_activate`]. Selection
//! movement is BROWSE ([`Tree::on_select`] is the notification) and
//! never activates. Keyboard: Up/Down (and Page/Home/End) move through
//! visible nodes; Right expands a collapsed branch or steps to the
//! first child of an expanded one; Left collapses an expanded branch or
//! jumps to the parent — the universal file-explorer vocabulary. Mouse:
//! click selects, and on a branch row also toggles (per the ruling);
//! a DOUBLE-click on the already-selected leaf activates
//! (`EventCtx::click_count() >= 2`, the Table convention — a tree is a
//! browsing surface, so a slow re-click only re-selects).
//!
//! STATE: the fold set and the selection are KEYED by stable node key
//! and live in [`TreeState`] (`TreeState::new(cx)`, the TextAreaState
//! pattern) — a rebuild with new data, or a theme rebuild, keeps fold +
//! selection for surviving keys; a vanished selection key falls to the
//! same slot, clamped (the List rule). Lazy children are produced by a
//! closure ON FIRST EXPAND (the Tabs lazy-panel pattern), cached by key
//! in the state, so collapse/re-expand and rebuilds never re-run the
//! loader and an already-expanded lazy subtree keeps its fold state.
//!
//! Disposal-safety law (0250 clause 4): ALL widget bookkeeping — fold
//! write, selection write, ensure-visible — lands BEFORE any user
//! callback, so a callback may dispose the Tree's scope synchronously.
//!
//! OWNER: REACT.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::base::Point;
use crate::layout::{Dimension, Style as LayoutStyle};
use crate::reactive::{Scope, Signal};
use crate::theme::TokenSet;
use crate::ui::{dyn_view, Element, EventCtx, Key, Mods, MouseButton, MouseKind, Phase, UiEvent};
use crate::widgets::row_select;
use crate::widgets::scrollbar;

#[path = "tree_model.rs"]
mod model;

pub use model::{TreeNode, TreeState};
use model::FlatRow;

/// A browsable hierarchy: keyed nodes, lazy children, flatten-to-list
/// virtualization.
///
/// Bind [`state`](Tree::state) to a [`TreeState`] created on a stable
/// scope so fold + selection survive rebuilds; wire
/// [`on_select`](Tree::on_select) (browse notification) and
/// [`on_activate`](Tree::on_activate) (a LEAF was committed — Enter, or
/// double-click). The canonical build is `.view(cx)`; see the
/// [module docs](crate::widgets::tree) for the full gesture contract.
pub struct Tree {
    nodes: Vec<TreeNode>,
    state: Option<TreeState>,
    focused: Option<Signal<bool>>,
    layout: Option<LayoutStyle>,
    on_select: Option<Box<dyn FnMut(String)>>,
    on_activate: Option<Box<dyn FnMut(String)>>,
}

impl Tree {
    pub fn new(nodes: Vec<TreeNode>) -> Tree {
        Tree {
            nodes,
            state: None,
            focused: None,
            layout: None,
            on_select: None,
            on_activate: None,
        }
    }

    /// Bind durable state (fold set, selection, lazy cache). Without it
    /// the Tree creates its own on `cx` — fine until the caller's `Dyn`
    /// rebuilds the widget and the fold state is expected to survive.
    pub fn state(mut self, state: &TreeState) -> Tree {
        self.state = Some(state.clone());
        self
    }

    /// Bind an external focus signal: true while the tree holds
    /// keyboard focus — pane strokes wire to it (§3.2).
    pub fn focus_signal(mut self, focused: Signal<bool>) -> Tree {
        self.focused = Some(focused);
        self
    }

    pub fn layout(mut self, layout: LayoutStyle) -> Tree {
        self.layout = Some(layout);
        self
    }

    /// Selection-changed NOTIFICATION (browse): fires with the node KEY
    /// whenever the highlight moves. Never wire commitment to it — that
    /// is [`Tree::on_activate`] (the 0250 ruling).
    pub fn on_select(mut self, f: impl FnMut(String) + 'static) -> Tree {
        self.on_select = Some(Box::new(f));
        self
    }

    /// ACTIVATION: the user committed a LEAF — Enter/Space on it, or a
    /// double-click on the already-selected leaf row. Branch rows never
    /// fire this; their Enter/Space/click TOGGLE the fold instead (the
    /// 0250 ruling §2/§4). When unbound, a leaf's Enter/Space pass
    /// through to app shortcuts (the 0980 rule). All Tree bookkeeping
    /// completes first, so the callback may dispose the Tree's scope.
    pub fn on_activate(mut self, f: impl FnMut(String) + 'static) -> Tree {
        self.on_activate = Some(Box::new(f));
        self
    }

    /// Canonical one-call build (cycle 8): tokens resolve from the
    /// app's THEME CONTEXT (a tracked read — building inside a
    /// `dyn_view` re-renders on theme switch) and the finished `View`
    /// comes back ready for `.child(..)`. Use `element(cx, &tokens)`
    /// when you need explicit theming or extra Element customization.
    pub fn view(self, cx: Scope) -> crate::ui::View {
        let t = crate::widgets::theme_tokens(cx);
        self.element(cx, &t).build()
    }

    pub fn element(self, cx: Scope, t: &TokenSet) -> Element {
        let ground = t.surface;
        let track = t.border;
        let thumb = t.text_muted;
        let accent = t.accent;
        let inks = model::RowInks {
            text: t.text,
            ground,
            sel_fg: t.selection_fg,
            sel_bg: t.selection_bg,
            accent,
        };

        let state = self.state.unwrap_or_else(|| TreeState::new(cx));
        let expanded = state.inner.expanded;
        let selection = state.inner.selection;
        let last_idx = state.inner.last_idx;
        let offset = state.inner.offset;
        // The node data for THIS build (a data refresh rebuilds through
        // the caller's Dyn with fresh nodes; keyed state carries over).
        let nodes = Rc::new(RefCell::new(self.nodes));
        // The CURRENT flatten: written by the build pass below, read by
        // the event handler, `drag_zone` and `access_value`. Plain data
        // behind an Rc — the handler never re-walks the node graph.
        let rows: Rc<RefCell<Rc<Vec<FlatRow>>>> = Rc::new(RefCell::new(Rc::new(Vec::new())));
        let hover_row = cx.signal(None::<usize>);
        let bar_hot = cx.signal(false);
        // Scrollbar grab (rows below the thumb's top edge): a plain
        // cell — a pointer gesture is not app state (the List pattern).
        let bar_grab: Rc<Cell<Option<i32>>> = Rc::new(Cell::new(None));
        let on_select: crate::widgets::SharedCallback<String> =
            Rc::new(RefCell::new(self.on_select));
        let on_activate: crate::widgets::SharedCallback<String> =
            Rc::new(RefCell::new(self.on_activate));

        // Move the selection to flat row `target` and scroll it into
        // view. ALL bookkeeping lands before the user callback (0250
        // clause 4): an `on_select` that disposes this Tree's scope
        // must find no widget code left to run on dead signals.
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
        // selection inside the folding subtree moves to the branch row
        // first — the fold must never leave the selection naming an
        // invisible node. Writes land before the one callback this can
        // fire (`on_select`, when the selection was swallowed).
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
                    let sel = selection.with_untracked(|k| flat.iter().position(|r| &r.key == k));
                    if sel.is_some_and(|s| s > idx && s < end) {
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

        let rows_handler = rows.clone();
        let activate = on_activate;
        let select_cb = on_select;
        let grab = bar_grab.clone();
        let handler = move |ctx: &mut EventCtx, ev: &UiEvent| {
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
                    let flat = rows_handler.borrow().clone();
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
                            } else if let Some(f) = activate.borrow_mut().as_mut() {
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
                            let Some(target) =
                                row_select::nav_target(k.key, cur, len, h as usize)
                            else {
                                return;
                            };
                            select(target, h);
                            ctx.stop_propagation();
                        }
                    }
                }
                UiEvent::Mouse(m) => {
                    let flat = rows_handler.borrow().clone();
                    let total = flat.len() as i32;
                    let bar = (total > h)
                        .then(|| scrollbar::metrics(rect, 1, offset.get_untracked(), total));
                    let body_w = rect.w - i32::from(bar.is_some());
                    let row_at = |pos: Point| -> Option<usize> {
                        if pos.x < rect.x || pos.x >= rect.x + body_w {
                            return None;
                        }
                        let r = pos.y - rect.y + offset.get_untracked();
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
                            let to =
                                (offset.get_untracked() + delta).clamp(0, (total - h).max(0));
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
                            let b = scrollbar::metrics(rect, 1, offset.get_untracked(), total);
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
                                let was_selected =
                                    selection.with_untracked(|k| k == &row.key);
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
                                    if let Some(f) = select_cb.borrow_mut().as_mut() {
                                        f(flat[idx].key.clone());
                                    }
                                } else if !row.is_branch && ctx.click_count() >= 2 {
                                    // Double-click on the selected LEAF
                                    // activates (the Table convention; a
                                    // slow re-click only re-selects).
                                    if let Some(f) = activate.borrow_mut().as_mut() {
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
        };

        let layout = self
            .layout
            .unwrap_or_else(|| LayoutStyle::default().grow(1.0));
        let access_rows = rows.clone();
        let zone_rows = rows.clone();
        let mut el = Element::new()
            .style(layout)
            // Role vocabulary: `Role` is public and EXHAUSTIVE in the
            // published 0.2 (the SEMVER note in access.rs) — Tree/
            // TreeItem variants ride the batched 0.3 window, NOT this
            // item (0570 "0170 coordination"). Until then the tree
            // reports the closest existing role and carries the
            // hierarchy in `access_value` (label, depth, fold, X of Y).
            .role(crate::ui::Role::List)
            .access_value(move || {
                let flat = access_rows.borrow();
                let n = flat.len();
                let slot = last_idx.get_untracked();
                let Some(i) = selection.with_untracked(|k| settle_index(&flat, k, slot)) else {
                    return "0 nodes".into();
                };
                let r = &flat[i];
                let fold = if !r.is_branch {
                    "leaf"
                } else if r.expanded {
                    "expanded"
                } else {
                    "collapsed"
                };
                format!("{}, depth {}, {}, {} of {}", r.label, r.depth, fold, i + 1, n)
            })
            // The strip owns left drags (the List/Table rule): screen
            // select mode stands down over the STRIP only, and a strip
            // with zero travel claims nothing.
            .drag_zone(move |rect| {
                let total = zone_rows.borrow().len() as i32;
                if total <= rect.h {
                    return None;
                }
                let b = scrollbar::metrics(rect, 1, 0, total);
                b.overflows().then_some(b.track)
            })
            .focusable();
        if let Some(focused) = self.focused {
            el = el.focus_signal(focused);
        }

        let rows_build = rows;
        el.on(Phase::Bubble, handler).child(dyn_view(
            LayoutStyle::default()
                .width(Dimension::Percent(1.0))
                .height(Dimension::Percent(1.0)),
            move || {
                // FLATTEN (tracked read of the fold set): the moment a
                // tree becomes the flat list of its visible nodes. Lazy
                // children load in here — build time, never draw time.
                let flat: Rc<Vec<FlatRow>> = {
                    let mut loaded = state.inner.loaded.borrow_mut();
                    let mut nodes = nodes.borrow_mut();
                    Rc::new(expanded.with(|set| model::flatten(&mut nodes, set, &mut loaded)))
                };
                *rows_build.borrow_mut() = flat.clone();
                let total = flat.len() as i32;
                // SETTLE the selection against THIS flatten (the List
                // rule: never highlight an invisible node). Resolution
                // is PURE — a build must not write the signal it tracks
                // (the reactive cycle law), so the key re-finds its
                // index and a vanished key falls to the remembered
                // slot, clamped; the signal itself is only ever written
                // by gestures.
                let slot = last_idx.get_untracked();
                let sel = selection.with(|k| settle_index(&flat, k, slot));
                // A fold can shrink the flatten under the offset; clamp
                // locally for the draw (gestures re-clamp the signal).
                let first = offset.get().clamp(0, (total - 1).max(0));
                let hover = hover_row.get();
                let hot = bar_hot.get();
                Element::new()
                    .style(
                        LayoutStyle::default()
                            .width(Dimension::Percent(1.0))
                            .height(Dimension::Percent(1.0)),
                    )
                    .draw(move |canvas, rect| {
                        if rect.is_empty() {
                            return;
                        }
                        let show_bar = total > rect.h;
                        let body_w = rect.w - i32::from(show_bar);
                        model::draw_rows(canvas, rect, &flat, first, sel, hover, body_w, inks);
                        if show_bar {
                            let b = scrollbar::metrics(rect, 1, first, total);
                            scrollbar::draw(canvas, &b, hot, track, thumb, accent, ground);
                        }
                    })
                    .build()
            },
        ))
    }
}

/// The flat index the selection RESOLVES to: the key's current row, or
/// — for a key that vanished (data refresh) or folded out of sight (an
/// external fold write) — the remembered slot, clamped (the List rule).
/// Draw, keyboard, mouse and the access value all resolve through here,
/// so no path ever names an invisible node. PURE on purpose: a build
/// must not write a signal it tracks (the reactive cycle law), so the
/// KEY signal keeps its value until the next gesture writes a visible
/// key — the silent keyed drop of 0570 §5.
fn settle_index(flat: &[FlatRow], key: &str, slot: usize) -> Option<usize> {
    if flat.is_empty() {
        return None;
    }
    Some(
        flat.iter()
            .position(|r| r.key == key)
            .unwrap_or_else(|| slot.min(flat.len() - 1)),
    )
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

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
