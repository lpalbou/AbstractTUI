//! Window OPERATIONS: raise/minimize/maximize/restore/close, resize
//! and drag geometry, and the viewport reclamp — the verbs behind
//! [`WindowHandle`](super::WindowHandle) and the chrome's buttons.
//! `#[path]` sibling of window.rs (file-size split) — same module
//! family, different file. OWNER: WINDOW.
//!
//! Borrow discipline as in window.rs: every `Reg` borrow is SHORT and
//! nothing user-visible (layer ops that repaint, signal writes,
//! `on_close`) runs under it unless noted.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use crate::base::{Point, Rect, Size};

use super::{clamp_to_viewport, next_band_z, Reg, WindowMode, WindowState, WINDOW_Z};
use crate::app::overlays::LayerHandle;

pub(crate) fn raise_impl(inner: &Rc<RefCell<Reg>>, id: u64) {
    let (others, active) = {
        let mut reg = inner.borrow_mut();
        let z = next_band_z(&mut reg);
        let Some(e) = reg.entries.iter().find(|e| e.id == id) else {
            return;
        };
        e.layer.set_z(z);
        let others: Vec<LayerHandle> = reg
            .entries
            .iter()
            .filter(|o| o.id != id)
            .map(|o| o.layer.clone())
            .collect();
        (others, reg.active)
    };
    // Keys follow the raise: blur every other window's tree. The click
    // that raised this one focuses whatever it hit inside it.
    for other in others {
        if let Some(tree) = other.tree() {
            tree.handle().set_focus(None);
        }
    }
    if active.is_alive() {
        active.set_if_changed(id);
    }
}

pub(crate) fn minimize_impl(inner: &Rc<RefCell<Reg>>, id: u64) {
    let Some((layer, state)) = entry_parts(inner, id) else {
        return;
    };
    let mode = state.borrow().mode.get_untracked();
    if mode == WindowMode::Minimized {
        let back = state.borrow().min_from;
        restore_impl(inner, id, Some(back));
        return;
    }
    {
        let mut st = state.borrow_mut();
        st.min_from = mode;
        st.mode.set(WindowMode::Minimized);
    }
    if let Some(b) = layer.bounds() {
        layer.set_bounds(Rect::new(b.x, b.y, b.w, 1));
    }
    // A hidden input must not keep eating keys (the tree stays mounted
    // — focus is the one leak path).
    if let Some(tree) = layer.tree() {
        tree.handle().set_focus(None);
    }
}

pub(crate) fn maximize_impl(inner: &Rc<RefCell<Reg>>, id: u64) {
    let Some((layer, state)) = entry_parts(inner, id) else {
        return;
    };
    let mode = state.borrow().mode.get_untracked();
    if mode == WindowMode::Maximized {
        restore_impl(inner, id, None);
        return;
    }
    state.borrow_mut().mode.set(WindowMode::Maximized);
    let vp = crate::app::viewport::current_viewport();
    layer.set_bounds(Rect::from_size(vp));
    raise_impl(inner, id);
}

/// `to`: `Some(mode)` restores into that mode (minimize round-trips to
/// where it came from); `None` restores to Normal.
pub(crate) fn restore_impl(inner: &Rc<RefCell<Reg>>, id: u64, to: Option<WindowMode>) {
    let Some((layer, state)) = entry_parts(inner, id) else {
        return;
    };
    let target = to.unwrap_or(WindowMode::Normal);
    if target == WindowMode::Maximized {
        state.borrow_mut().mode.set(WindowMode::Normal);
        maximize_impl(inner, id);
        return;
    }
    let normal = state.borrow().normal;
    state.borrow_mut().mode.set(WindowMode::Normal);
    let vp = crate::app::viewport::current_viewport();
    layer.set_bounds(clamp_to_viewport(normal, vp));
}

pub(crate) fn close_impl(inner: &Rc<RefCell<Reg>>, id: u64) {
    close_inner(inner, id, true);
}

/// `dispose_scope` is false exactly on the owner-cleanup path, where the
/// scope is already mid-disposal and a second dispose would re-enter.
pub(super) fn close_inner(inner: &Rc<RefCell<Reg>>, id: u64, dispose_scope: bool) {
    // Take everything out under one short borrow; user code (on_close,
    // scope cleanup) runs with the registry free.
    let taken = {
        let mut reg = inner.borrow_mut();
        let Some(i) = reg.entries.iter().position(|e| e.id == id) else {
            return;
        };
        let e = reg.entries.remove(i);
        let next_active = reg
            .entries
            .iter()
            .max_by_key(|e| e.layer.z().unwrap_or(WINDOW_Z))
            .map(|e| e.id)
            .unwrap_or(0);
        // App teardown closes windows AFTER the registry's own scope
        // died; a dead active signal has no readers left to tell.
        if reg.active.is_alive() {
            reg.active.set_if_changed(next_active);
        }
        e
    };
    let on_close = {
        let mut st = taken.state.borrow_mut();
        if st.closed {
            None
        } else {
            st.closed = true;
            st.on_close.take()
        }
    };
    taken.layer.remove();
    if dispose_scope {
        taken.scope.dispose();
    }
    if let Some(f) = on_close {
        f();
    }
}

/// Resize support: apply `want` (already edge-resolved by the chrome)
/// in Normal mode; any other mode just records the restore target.
pub(crate) fn resize_to(inner: &Rc<RefCell<Reg>>, id: u64, want: Rect) {
    let Some((layer, state)) = entry_parts(inner, id) else {
        return;
    };
    let vp = crate::app::viewport::current_viewport();
    let next = clamp_to_viewport(want, vp);
    if state.borrow().mode.get_untracked() == WindowMode::Normal {
        layer.set_bounds(next);
    }
    state.borrow_mut().normal = next;
}

/// Drag support for the chrome: move the window so its header follows
/// the pointer; a drag on a MAXIMIZED window restores it first, anchored
/// under the cursor (the desktop convention).
pub(crate) fn drag_to(inner: &Rc<RefCell<Reg>>, id: u64, origin: Point) {
    let Some((layer, state)) = entry_parts(inner, id) else {
        return;
    };
    let Some(b) = layer.bounds() else { return };
    let vp = crate::app::viewport::current_viewport();
    let next = clamp_to_viewport(Rect::new(origin.x, origin.y, b.w, b.h), vp);
    layer.set_offset(Point::new(next.x, next.y));
    let mut st = state.borrow_mut();
    // A moved window restores HERE: the normal rect follows the drag
    // (minimized bars keep their normal SIZE, only the origin moves).
    st.normal.x = next.x;
    st.normal.y = next.y;
}

/// A window's layer handle, for the chrome's geometry reads.
pub(crate) fn entry_layer(inner: &Rc<RefCell<Reg>>, id: u64) -> Option<LayerHandle> {
    let reg = inner.borrow();
    reg.entries
        .iter()
        .find(|e| e.id == id)
        .map(|e| e.layer.clone())
}

fn entry_parts(
    inner: &Rc<RefCell<Reg>>,
    id: u64,
) -> Option<(LayerHandle, Rc<RefCell<WindowState>>)> {
    let reg = inner.borrow();
    let e = reg.entries.iter().find(|e| e.id == id)?;
    Some((e.layer.clone(), e.state.clone()))
}

pub(super) fn reclamp_all(inner: &Rc<RefCell<Reg>>, vp: Size) {
    if vp.w <= 0 || vp.h <= 0 {
        return;
    }
    let parts: Vec<(u64, LayerHandle, Rc<RefCell<WindowState>>)> = {
        let reg = inner.borrow();
        reg.entries
            .iter()
            .map(|e| (e.id, e.layer.clone(), e.state.clone()))
            .collect()
    };
    for (_, layer, state) in parts {
        let mode = state.borrow().mode.get_untracked();
        match mode {
            WindowMode::Maximized => layer.set_bounds(Rect::from_size(vp)),
            _ => {
                if let Some(b) = layer.bounds() {
                    let next = clamp_to_viewport(b, vp);
                    if next != b {
                        layer.set_bounds(next);
                    }
                }
                let mut st = state.borrow_mut();
                st.normal = clamp_to_viewport(st.normal, vp);
            }
        }
    }
}

pub(in crate::app) type RegRef = Weak<RefCell<Reg>>;
