//! Windows: movable, minimizable, maximizable panels inside the TUI.
//!
//! A [`Window`] is a desktop-style surface over the app: a one-row
//! HEADER (the drag surface — title on the left, `─`/`□`/`✕` buttons on
//! the right) above a bordered body hosting any [`View`] with its own
//! layouts, focus and scrolling. Windows live on overlay layers in a
//! fixed z BAND below every popup and modal, raise on click, and follow
//! the terminal across resizes.
//!
//! ```ignore
//! let windows = Windows::new(cx, &app.overlays());
//! let w = Window::new("inspector")
//!     .at(Rect::new(8, 3, 42, 14))
//!     .content(|cx| inspector_view(cx))
//!     .on_close(|| {})
//!     .open(&windows, cx);
//! ```
//!
//! ## The rules a window lives by
//!
//! - **Windows are not popups.** Esc does not close them, app shutdown
//!   does not dismiss them early (their owner scope does), and opening
//!   one does not enter the popup vocabulary. They DO pay for pointer
//!   motion (hover-lit header buttons) through the layer's
//!   `wants_motion` flag — the same escalation menus pay, bought
//!   without the popup semantics.
//! - **The z band.** Windows restack inside `WINDOW_Z..=WINDOW_Z_TOP`,
//!   strictly below `MODAL_Z`. Anchored popups allocate `top_z() + 1`,
//!   so a dropdown opened over any window opens ABOVE every window; an
//!   owned popup is modal, so the click that would raise another window
//!   dismisses the popup first — a raise can never cover one.
//! - **Keys follow the raise.** Raising a window blurs every other
//!   window's tree; minimizing blurs the minimized window. The engine's
//!   non-modal key rule (the topmost FOCUSED overlay tree owns keys)
//!   then reads focus and z in agreement.
//! - **Minimize is surface clipping.** A minimized window's layer is
//!   its header row; the content tree stays MOUNTED (an input's text
//!   survives minimize → restore), it just has no cells to paint.
//!
//! OWNER: WINDOW (wave 0.14).

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use crate::base::{Rect, Size};
use crate::reactive::{Scope, Signal};
use crate::ui::View;

use super::overlays::LayerHandle;
use super::viewport::use_viewport;
use super::Overlays;

/// Bottom of the window z band.
pub const WINDOW_Z: i32 = 100;
/// Top of the window z band — strictly below [`MODAL_Z`](super::popups::MODAL_Z)
/// (`super::popups::MODAL_Z` = 1000) and below any popup opened above
/// a window (`top_z() + 1` allocation).
pub const WINDOW_Z_TOP: i32 = 899;

/// Narrower than this and the header cannot hold three buttons plus an
/// ellipsis title; `open` and every resize clamp to it.
const MIN_W: i32 = 12;
const MIN_H: i32 = 2;

/// Where a window currently is, geometrically.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum WindowMode {
    Normal,
    Minimized,
    Maximized,
}

pub(super) struct WindowState {
    pub title: String,
    /// Geometry to restore to: the window's last NORMAL bounds. Kept
    /// current by drags and opens; minimize/maximize never touch it.
    pub normal: Rect,
    /// The mode minimize was entered FROM (restore returns there).
    pub min_from: WindowMode,
    pub mode: Signal<WindowMode>,
    pub on_close: Option<Box<dyn FnOnce()>>,
    closed: bool,
}

struct Entry {
    id: u64,
    layer: LayerHandle,
    scope: Scope,
    state: Rc<RefCell<WindowState>>,
}

pub(super) struct Reg {
    overlays: Overlays,
    entries: Vec<Entry>,
    /// The ACTIVE window (header lit); 0 = none. Raise writes it.
    active: Signal<u64>,
    next_id: u64,
    /// Cascade step for `.size()` windows opened without `.at()`.
    cascade: i32,
}

/// The window registry: owns the z band, the active mark, cascade
/// placement and the resize re-clamp. One per app is the intended
/// shape; windows opened on different registries ignore each other's
/// stacking.
#[derive(Clone)]
pub struct Windows {
    inner: Rc<RefCell<Reg>>,
}

impl Windows {
    /// `cx` owns the resize re-clamp effect (and nothing else — windows
    /// are owned by the scope passed to each `open`).
    pub fn new(cx: Scope, overlays: &Overlays) -> Windows {
        let inner = Rc::new(RefCell::new(Reg {
            overlays: overlays.clone(),
            entries: Vec::new(),
            active: cx.signal(0u64),
            next_id: 0,
            cascade: 0,
        }));
        let viewport = use_viewport(cx);
        let weak = Rc::downgrade(&inner);
        cx.effect_labeled("windows-reclamp", move || {
            let vp = viewport.get(); // tracked: re-runs per resize
            let Some(inner) = weak.upgrade() else { return };
            reclamp_all(&inner, vp);
        });
        Windows { inner }
    }

    /// The id of the active (last-raised) window, `0` when none — a
    /// signal, so chrome and status bars can watch it.
    pub fn active(&self) -> Signal<u64> {
        self.inner.borrow().active
    }

    /// Live (not closed) window count.
    pub fn len(&self) -> usize {
        self.inner.borrow().entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Builder for one window. `open` consumes it and mounts the chrome.
pub struct Window {
    title: String,
    content: Option<Box<dyn FnOnce(Scope) -> View>>,
    at: Option<Rect>,
    size: Size,
    on_close: Option<Box<dyn FnOnce()>>,
}

impl Window {
    pub fn new(title: impl Into<String>) -> Window {
        Window {
            title: title.into(),
            content: None,
            at: None,
            size: Size::new(40, 12),
            on_close: None,
        }
    }

    /// The body: built ONCE at open on the window's scope (a window
    /// never remounts — minimize keeps the tree alive, so `FnOnce` is
    /// the honest signature).
    pub fn content(mut self, f: impl FnOnce(Scope) -> View + 'static) -> Window {
        self.content = Some(Box::new(f));
        self
    }

    /// Exact initial bounds (header row included). Without it the
    /// window takes [`Window::size`] at a cascade offset.
    pub fn at(mut self, bounds: Rect) -> Window {
        self.at = Some(bounds);
        self
    }

    /// Initial size for cascade placement (default 40×12).
    pub fn size(mut self, w: i32, h: i32) -> Window {
        self.size = Size::new(w, h);
        self
    }

    /// Fires exactly once, whichever path closes the window: the `✕`
    /// button, [`WindowHandle::close`], the owning scope's disposal, or
    /// app shutdown (which disposes scopes).
    pub fn on_close(mut self, f: impl FnOnce() + 'static) -> Window {
        self.on_close = Some(Box::new(f));
        self
    }

    /// Mount the window. `cx` owns it: disposing `cx` closes the window
    /// (the drawer ownership rule). Returns a handle for programmatic
    /// control; dropping the handle changes nothing.
    pub fn open(self, windows: &Windows, cx: Scope) -> WindowHandle {
        open_impl(self, windows, cx)
    }
}

/// Control handle. Every operation is a no-op after close (and says so
/// via [`WindowHandle::is_open`]).
#[derive(Clone)]
pub struct WindowHandle {
    reg: Weak<RefCell<Reg>>,
    id: u64,
}

impl WindowHandle {
    /// This window's registry id — the value [`Windows::active`]
    /// publishes, so an app can tell whether ITS window is the active
    /// one: `windows.active().get() == handle.id()`.
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn is_open(&self) -> bool {
        self.with_entry(|_, _| ()).is_some()
    }

    pub fn bounds(&self) -> Option<Rect> {
        self.with_entry(|e, _| e.layer.bounds())?
    }

    pub fn mode(&self) -> Option<WindowMode> {
        self.with_entry(|e, _| e.state.borrow().mode.get_untracked())
    }

    /// Bring the window to the top of the band and make it active.
    /// Every OTHER window's tree is blurred — keys follow the raise.
    pub fn raise(&self) {
        let Some(reg) = self.reg.upgrade() else {
            return;
        };
        raise_impl(&reg, self.id);
    }

    /// Collapse to the header row (or restore if already minimized).
    /// The content tree stays mounted; the minimized window holds no
    /// focus, so keys fall through to the next focused world.
    pub fn minimize(&self) {
        let Some(reg) = self.reg.upgrade() else {
            return;
        };
        minimize_impl(&reg, self.id);
    }

    /// Fill the viewport (or restore if already maximized).
    pub fn maximize(&self) {
        let Some(reg) = self.reg.upgrade() else {
            return;
        };
        maximize_impl(&reg, self.id);
    }

    /// Back to the last normal bounds, whatever the current mode.
    pub fn restore(&self) {
        let Some(reg) = self.reg.upgrade() else {
            return;
        };
        restore_impl(&reg, self.id, None);
    }

    /// Resize/move programmatically (a keyboard binding's door). Takes
    /// effect in Normal mode — a minimized or maximized window keeps
    /// its managed geometry and the rect becomes the restore target.
    pub fn set_bounds(&self, bounds: Rect) {
        let Some(reg) = self.reg.upgrade() else {
            return;
        };
        resize_to(&reg, self.id, bounds);
    }

    /// Close the window: layer removed, scope disposed, `on_close`
    /// fired (once). Idempotent.
    pub fn close(&self) {
        let Some(reg) = self.reg.upgrade() else {
            return;
        };
        close_impl(&reg, self.id);
    }

    /// The window's live UI tree (tests, inspection).
    #[cfg(test)]
    pub(crate) fn tree(&self) -> Option<crate::ui::UiTree> {
        self.with_entry(|e, _| e.layer.tree())?
    }

    fn with_entry<R>(&self, f: impl FnOnce(&Entry, &Reg) -> R) -> Option<R> {
        let reg = self.reg.upgrade()?;
        let reg = reg.borrow();
        let e = reg.entries.iter().find(|e| e.id == self.id)?;
        Some(f(e, &reg))
    }
}

// ---------------------------------------------------------------------------
// Registry operations — free functions over the Rc so handles, chrome
// handlers and cleanup all share one implementation.
// ---------------------------------------------------------------------------

fn clamp_to_viewport(mut r: Rect, vp: Size) -> Rect {
    r.w = r.w.max(MIN_W);
    r.h = r.h.max(MIN_H);
    // Before the driver publishes a real viewport (a window opened at
    // mount time) there is nothing to clamp AGAINST — place as asked;
    // the registry's reclamp effect re-clamps on the first publish.
    if vp.w <= 0 || vp.h <= 0 {
        return r;
    }
    // Never larger than the viewport (a resize-drag or terminal shrink
    // must not strand the east grip off-screen), except that the 12×2
    // floor wins on a viewport smaller than the floor itself.
    r.w = r.w.min(vp.w).max(MIN_W);
    r.h = r.h.min(vp.h).max(MIN_H);
    // The header row must stay reachable: x keeps at least MIN_W cells
    // of the window on screen, y keeps the header itself inside.
    r.x = r.x.clamp((MIN_W - r.w).min(0), (vp.w - MIN_W).max(0));
    r.y = r.y.clamp(0, (vp.h - 1).max(0));
    r
}

fn open_impl(win: Window, windows: &Windows, cx: Scope) -> WindowHandle {
    let Window {
        title,
        content,
        at,
        size,
        on_close,
    } = win;
    let vp = super::viewport::current_viewport();
    let bounds = match at {
        Some(r) => clamp_to_viewport(r, vp),
        None => {
            let mut reg = windows.inner.borrow_mut();
            let k = reg.cascade;
            reg.cascade += 1;
            clamp_to_viewport(
                Rect::new(2 + 3 * (k % 8), 1 + (k % 8) + (k / 8), size.w, size.h),
                vp,
            )
        }
    };
    let scope = cx.child();
    // Short borrow for the allocations only: the content builder and
    // the tree mount below run USER code (a content dyn_view may call
    // `windows.len()`, read another handle, even open a window), so
    // nothing user-visible may run while the registry is borrowed.
    let (id, z, active, overlays) = {
        let mut reg = windows.inner.borrow_mut();
        reg.next_id += 1;
        (
            reg.next_id,
            next_band_z(&mut reg),
            reg.active,
            reg.overlays.clone(),
        )
    };
    let state = Rc::new(RefCell::new(WindowState {
        title,
        normal: bounds,
        min_from: WindowMode::Normal,
        mode: scope.signal(WindowMode::Normal),
        on_close,
        closed: false,
    }));
    let weak = Rc::downgrade(&windows.inner);
    let view = super::window_view::chrome(scope, weak, id, &state, active, content);
    let layer = overlays.layer_tree(z, bounds, false, scope, view);
    overlays.set_wants_motion(&layer, true);
    let handle = WindowHandle {
        reg: Rc::downgrade(&windows.inner),
        id,
    };
    windows.inner.borrow_mut().entries.push(Entry {
        id,
        layer,
        scope,
        state,
    });
    // Owner-scope disposal closes the window (the Mount-latch shape:
    // close_impl is idempotent, so button/handle/cleanup share it).
    let weak = Rc::downgrade(&windows.inner);
    scope.on_cleanup(move || {
        if let Some(reg) = weak.upgrade() {
            // The scope is ALREADY disposing — close must not dispose it
            // again (the drawer's from-cleanup rule).
            close_inner(&reg, id, false);
        }
    });
    raise_impl(&windows.inner, id);
    handle
}

/// Allocate the next z at the top of the band; when the band is spent,
/// renumber every window from `WINDOW_Z` preserving order (stacking is
/// relative — the compaction is invisible).
fn next_band_z(reg: &mut Reg) -> i32 {
    let top = reg
        .entries
        .iter()
        .filter_map(|e| e.layer.bounds().map(|_| e.layer.z().unwrap_or(WINDOW_Z)))
        .max()
        .unwrap_or(WINDOW_Z - 1);
    if top < WINDOW_Z_TOP {
        return top + 1;
    }
    // Compaction: stable order by current z.
    let mut order: Vec<(i32, usize)> = reg
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.layer.z().unwrap_or(WINDOW_Z), i))
        .collect();
    order.sort();
    for (rank, (_, i)) in order.into_iter().enumerate() {
        reg.entries[i].layer.set_z(WINDOW_Z + rank as i32);
    }
    WINDOW_Z + reg.entries.len() as i32
}

#[path = "window_ops.rs"]
mod ops;
pub(in crate::app) use ops::RegRef;
pub(super) use ops::{
    close_impl, drag_to, entry_layer, maximize_impl, minimize_impl, raise_impl, resize_to,
    restore_impl,
};
use ops::{close_inner, reclamp_all};

#[cfg(test)]
#[path = "window_tests.rs"]
mod tests;
