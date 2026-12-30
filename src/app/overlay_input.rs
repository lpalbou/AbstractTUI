//! Overlay input routing: topmost-z-first event dispatch, the
//! outside-press contract, and pointer-press cancellation across
//! layer trees. `#[path]` sibling of overlays.rs (file-size split) —
//! same `impl Overlays`, different file.
//!
//! OWNER: OVERLAY.

use crate::base::{Point, Rect};
use crate::ui::UiTree;

use super::{OverlayContent, Overlays};

impl Overlays {
    /// Would the Drag/Up capture walk claim this gesture? True when a
    /// visible modal (owns everything) or a captured overlay tree sits
    /// in the stack. The driver asks before routing a ROOT-tree-held
    /// gesture: the root layer is not an overlay tree, so without this
    /// a page drag (scrollbar thumb, split divider) crossing a window
    /// would die on the opaque-panel rule.
    pub(crate) fn claims_capture(&self) -> bool {
        let store = self.store.borrow();
        let mut stack: Vec<(bool, Option<UiTree>, i32)> = store
            .meta
            .iter()
            .zip(&store.layers)
            .filter(|(_, l)| l.visible())
            .filter_map(|(m, l)| match &m.content {
                OverlayContent::Tree { tree, modal, .. } => {
                    Some((*modal, Some(tree.handle()), l.z()))
                }
                _ => None,
            })
            .collect();
        stack.sort_by_key(|(_, _, z)| *z);
        for (modal, tree, _) in stack.into_iter().rev() {
            if modal {
                return true;
            }
            if let Some(t) = tree {
                if t.handle().pointer_capture().is_some() {
                    return true;
                }
            }
        }
        false
    }

    /// The pointer shape at screen cell `p`, resolved the way `dispatch`
    /// routes a Move: overlay trees topmost-z first. `Some` = an overlay
    /// owns the cell (a MODAL owns every cell while visible — outside
    /// its bounds is the dismiss zone, which reads as the platform
    /// arrow; a non-modal panel is OPAQUE, so a miss inside its bounds
    /// is the arrow too, never a read-through to covered content).
    /// `None` = the root tree's to answer.
    pub(crate) fn pointer_shape_at(&self, p: Point) -> Option<crate::ui::PointerShape> {
        let mut targets: Vec<(UiTree, bool, Rect, i32)> = {
            let store = self.store.borrow();
            store
                .meta
                .iter()
                .zip(&store.layers)
                .filter(|(_, l)| l.visible())
                .filter_map(|(m, l)| match &m.content {
                    OverlayContent::Tree { tree, modal, .. } => {
                        Some((tree.handle(), *modal, l.bounds(), l.z()))
                    }
                    _ => None,
                })
                .collect()
        };
        targets.sort_by_key(|(_, _, _, z)| *z);
        targets.reverse();
        for (tree, modal, bounds, _) in targets {
            if modal || bounds.contains(p) {
                if !bounds.contains(p) {
                    return Some(crate::ui::PointerShape::Default);
                }
                let local = Point::new(p.x - bounds.x, p.y - bounds.y);
                return Some(
                    tree.pointer_shape_at(local)
                        .unwrap_or(crate::ui::PointerShape::Default),
                );
            }
        }
        None
    }

    /// Route an input event through overlay trees, topmost-z first.
    /// Returns Some(consumed) when an overlay owned the event (a MODAL
    /// overlay owns EVERYTHING while visible); None = fall through to
    /// the root tree.
    pub(crate) fn dispatch(&self, event: &crate::ui::UiEvent) -> Option<bool> {
        use crate::ui::UiEvent;
        // Snapshot (tree handle, modal, bounds, z) without holding the
        // borrow while user handlers run.
        let mut targets: Vec<(UiTree, bool, Rect, i32, u64)> = {
            let store = self.store.borrow();
            store
                .meta
                .iter()
                .zip(&store.layers)
                .filter(|(_, l)| l.visible())
                .filter_map(|(m, l)| match &m.content {
                    OverlayContent::Tree { tree, modal, .. } => {
                        Some((tree.handle(), *modal, l.bounds(), l.z(), m.id))
                    }
                    _ => None,
                })
                .collect()
        };
        // Topmost first. Equal z (two `Modal`s both at MODAL_Z) resolves
        // like the compositor paints: the later layer is on top, so it
        // comes first here (stable ascending sort, then reversed).
        targets.sort_by_key(|(_, _, _, z, _)| *z);
        targets.reverse();
        // CAPTURE ROUTING: a tree that captured a press owns the WHOLE
        // gesture — Drag and Up route to it even outside its bounds
        // (bounds-gated routing dropped a window-header drag the moment
        // the pointer outran the layer; the Up-time stale drop in the
        // driver existed because of this gap). The scope is deliberately
        // narrow: Down always hit-routes by bounds, Move and wheel always
        // route by position, and a MODAL above the captured tree still
        // owns everything — the drag dies there and the stale capture is
        // cleaned at the next Up. Two live captures resolve topmost-first
        // (the loop order); the loser is cleaned at the same Up.
        if let UiEvent::Mouse(m) = event {
            if matches!(
                m.kind,
                crate::ui::MouseKind::Drag(_) | crate::ui::MouseKind::Up(_)
            ) {
                for (tree, modal, bounds, _, _) in targets.iter() {
                    if *modal {
                        break;
                    }
                    let mut tree = tree.handle();
                    if tree.pointer_capture().is_some() {
                        let mut local = *m;
                        local.pos = Point::new(m.pos.x - bounds.x, m.pos.y - bounds.y);
                        tree.dispatch(&UiEvent::Mouse(local));
                        return Some(true);
                    }
                }
            }
        }
        let mut fell_through_press = false;
        for (tree, modal, bounds, _, id) in targets.iter() {
            let mut tree = tree.handle();
            let modal = *modal;
            let bounds = *bounds;
            match event {
                UiEvent::Mouse(m) => {
                    if modal || bounds.contains(m.pos) {
                        // A press OUTSIDE a modal's bounds is swallowed
                        // AND reported to its dismiss hook (menus close;
                        // the press never acts below — deliberate).
                        if modal
                            && !bounds.contains(m.pos)
                            && matches!(m.kind, crate::ui::MouseKind::Down(_))
                        {
                            self.fire_outside_press(*id);
                            return Some(true);
                        }
                        // Overlay trees live in layer-local coordinates.
                        let mut local = *m;
                        local.pos = Point::new(m.pos.x - bounds.x, m.pos.y - bounds.y);
                        let consumed = tree.dispatch(&UiEvent::Mouse(local));
                        if modal {
                            // The modal wheel rule: a wheel nothing under
                            // the pointer took (title, padding, outside
                            // the panel) scrolls the modal's main scroll
                            // region — never the page below.
                            if !consumed {
                                tree.dispatch_wheel_fallback(&UiEvent::Mouse(local));
                            }
                            return Some(true); // modals swallow even misses
                        }
                        // The panel is OPAQUE: pointer events over it are
                        // its own even when no handler consumed them —
                        // click-through to covered content would act on
                        // things the user cannot see.
                        return Some(consumed);
                    }
                    if matches!(m.kind, crate::ui::MouseKind::Down(_)) {
                        fell_through_press = true;
                    }
                }
                UiEvent::Key(_) | UiEvent::Paste(_) => {
                    if modal {
                        return Some(tree.dispatch(event));
                    }
                    // NON-MODAL KEY RULE (cycle 5): the topmost overlay
                    // tree HOLDING FOCUS owns keys — same opacity logic
                    // as the pointer rule (a focused popup's Escape must
                    // not also scroll the app). No focused overlay =
                    // keys fall to the root.
                    if tree.focused().is_some() {
                        return Some(tree.dispatch(event));
                    }
                }
                _ => {}
            }
        }
        // A press that landed on the ROOT (outside every overlay) steals
        // key focus back from non-modal overlays: one focus story across
        // trees — click where you want your keys to go.
        if fell_through_press {
            for (tree, modal, _, _, _) in targets.iter() {
                if !modal {
                    tree.handle().set_focus(None);
                }
            }
        }
        None
    }

    /// Take-out/run/put-back a modal's outside-press callback — user
    /// code never runs under the store borrow, and the callback may
    /// remove the layer it belongs to (a menu closing itself).
    fn fire_outside_press(&self, id: u64) {
        let taken = {
            let mut store = self.store.borrow_mut();
            store
                .index_of(id)
                .and_then(|i| match &mut store.meta[i].content {
                    OverlayContent::Tree { on_outside, .. } => on_outside.take(),
                    _ => None,
                })
        };
        let Some(mut f) = taken else { return };
        f();
        let mut store = self.store.borrow_mut();
        if let Some(i) = store.index_of(id) {
            if let OverlayContent::Tree { on_outside, .. } = &mut store.meta[i].content {
                *on_outside = Some(f);
            }
        }
    }

    /// Cancel in-progress pointer presses in every overlay tree (0285:
    /// the selection layer claimed a passed-through gesture — see
    /// `UiTree::cancel_pointer_press`). Snapshot handles first — widget
    /// un-press handlers must never run under the store borrow. Covers
    /// hidden layers too: a stale capture is worth dropping wherever it
    /// lives.
    pub(crate) fn cancel_pointer_press(&self) {
        let trees: Vec<UiTree> = {
            let store = self.store.borrow();
            store
                .meta
                .iter()
                .filter_map(|m| match &m.content {
                    OverlayContent::Tree { tree, .. } => Some(tree.handle()),
                    _ => None,
                })
                .collect()
        };
        for mut tree in trees {
            tree.cancel_pointer_press();
        }
    }

    /// Drop a press capture left in an overlay tree that did NOT receive
    /// the release (it was routed to another layer). A tree that received
    /// the release has already cleared its own capture, so only stale
    /// ones are cancelled — cancelling also resets a tree's double-click
    /// chain, which a tree that saw the whole click must keep. See the
    /// driver's mouse-up rule. Covers hidden layers, like
    /// `cancel_pointer_press`.
    pub(crate) fn drop_stale_captures(&self) {
        let trees: Vec<UiTree> = {
            let store = self.store.borrow();
            store
                .meta
                .iter()
                .filter_map(|m| match &m.content {
                    OverlayContent::Tree { tree, .. } => Some(tree.handle()),
                    _ => None,
                })
                .collect()
        };
        for mut tree in trees {
            if tree.pointer_capture().is_some() {
                tree.cancel_pointer_press();
            }
        }
    }
}
