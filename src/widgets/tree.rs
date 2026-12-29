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
//! A loader may write its own `TreeState` — the write defers one frame
//! past the running flatten (see [`TreeNode::lazy`]). The flatten
//! itself is MEMOIZED on the fold set, so a hover crossing or wheel
//! tick re-renders the window without re-cloning every key and label.
//!
//! Disposal-safety law (0250 clause 4): ALL widget bookkeeping — fold
//! write, selection write, ensure-visible — lands BEFORE any user
//! callback, so a callback may dispose the Tree's scope synchronously.
//!
//! OWNER: REACT.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use crate::layout::{Dimension, Style as LayoutStyle};
use crate::reactive::{Scope, Signal};
use crate::theme::TokenSet;
use crate::ui::{dyn_view, Element, Phase};
use crate::widgets::scrollbar;

#[path = "tree_input.rs"]
mod input;
#[path = "tree_model.rs"]
mod model;

use model::FlatRow;
pub use model::{TreeNode, TreeState};

/// The flatten memo: fold-set snapshot -> the rows it produced.
type FlatMemo = Rc<RefCell<Option<(HashSet<String>, Rc<Vec<FlatRow>>)>>>;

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
        let expanded = state.expanded();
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
        let on_select: crate::widgets::SharedCallback<String> =
            Rc::new(RefCell::new(self.on_select));
        let on_activate: crate::widgets::SharedCallback<String> =
            Rc::new(RefCell::new(self.on_activate));

        let handler = input::handler(input::Wires {
            rows: rows.clone(),
            expanded,
            selection,
            last_idx,
            offset,
            hover_row,
            bar_hot,
            on_select,
            on_activate,
        });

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
                format!(
                    "{}, depth {}, {}, {} of {}",
                    r.label,
                    r.depth,
                    fold,
                    i + 1,
                    n
                )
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
        // The flatten MEMO, owned by this element build: fold set ->
        // rows. The build below re-runs on every tracked read (hover
        // crossing, wheel tick, selection move) — without the memo each
        // one re-cloned every key and label in the tree. Same fold set
        // = same rows Rc (set equality is cheap next to the
        // clone-everything flatten, and the lazy-loader cache makes
        // same-set flattens pure); a data refresh builds a fresh
        // element, so a fresh (empty) memo.
        let flat_memo: FlatMemo = Rc::new(RefCell::new(None));
        el.on(Phase::Bubble, handler).child(dyn_view(
            LayoutStyle::default()
                .width(Dimension::Percent(1.0))
                .height(Dimension::Percent(1.0)),
            move || {
                // FLATTEN (tracked read of the fold set): the moment a
                // tree becomes the flat list of its visible nodes. Lazy
                // children load in here — build time, never draw time —
                // through `run_flatten`, which snapshots the fold set
                // (no signal borrow held while loaders run) and defers
                // any loader write out of this computation.
                let cached = flat_memo
                    .borrow()
                    .as_ref()
                    .filter(|(set, _)| expanded.with(|s| s == set))
                    .map(|(_, rows)| rows.clone());
                let flat: Rc<Vec<FlatRow>> = match cached {
                    Some(rows) => rows,
                    None => {
                        let (set, out) = state.run_flatten(&mut nodes.borrow_mut());
                        let rows = Rc::new(out);
                        *flat_memo.borrow_mut() = Some((set, rows.clone()));
                        rows
                    }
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
                // The event handler applies the SAME clamp to its
                // hit-testing (tree_input.rs), so clicks and hover land
                // on the rows where they actually drew.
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

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
