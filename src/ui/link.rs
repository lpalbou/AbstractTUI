//! Link hit-testing through the event path (backlog app-widgets 0165).
//!
//! The span walk that registers hyperlink ids (backlog 1210,
//! `widgets::richtext::print_span_clipped`) also RECORDS each drawn
//! link extent here — one seam, two consumers: the id feeds the
//! presenter's OSC-8 emission, the rect feeds pointer resolution. The
//! engine owns the geometry; apps never re-derive which span sits
//! under a click.
//!
//! ## The record
//!
//! Same rules as action spans (`ui::action`, the 0187 sibling):
//! - recorded by the element whose draw closure painted them; each
//!   draw REPLACES that element's previous record;
//! - stored relative to the drawer's solved rect (a layout move that
//!   does not repaint still hit-tests at the new place);
//! - clipped to the drawer's VISIBLE rect at record time (a link
//!   scrolled or clipped away stops being a target);
//! - they die with the drawer (unmount drops them).
//!
//! Only spans whose registration MINTED an id record (`id != 0`):
//! hit-testing shares the link-table cap's labeled degradation — text
//! rendered plain past the cap delivers no phantom hits.
//!
//! ## Resolution
//!
//! `UiTree::dispatch` resolves the cell under every mouse event's
//! pointer once per dispatch — deepest drawer on the hit path first,
//! within one drawer the span painted last wins — and publishes the
//! URI on [`EventCtx::link`]. Across overlay layers the TOP layer's
//! tree dispatches first (`Overlays`), so the top layer wins under
//! overlap by construction. [`Element::on_link`] and
//! [`Element::on_link_hover`] are the listening sugar. Keyboard link
//! traversal is explicitly OUT of 0165's scope (a later accessibility
//! item); `Element::on_action` covers keyboard-reachable spans today.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::base::{Point, Rect};

use super::event::{EventCtx, MouseButton, MouseKind, Phase, UiEvent};
use super::tree::{TreeCore, UiTree, ViewId};
use super::view::Element;

/// One drawer's record: its rect at draw time and the link extents it
/// painted (absolute, in that draw's coordinates).
pub(super) struct DrawnLinks {
    pub(super) origin: Point,
    pub(super) spans: Vec<(Rect, Rc<str>)>,
}

impl DrawnLinks {
    /// The spans translated to where the drawer sits NOW.
    pub(super) fn at(&self, now: Rect) -> impl Iterator<Item = (Rect, &Rc<str>)> + '_ {
        let (dx, dy) = (now.x - self.origin.x, now.y - self.origin.y);
        self.spans
            .iter()
            .map(move |(r, uri)| (r.translate(dx, dy), uri))
    }
}

/// The recording frame for ONE drawer's draw closure.
struct Frame {
    clip: Rect,
    spans: Vec<(Rect, Rc<str>)>,
}

thread_local! {
    static FRAMES: RefCell<Vec<Frame>> = const { RefCell::new(Vec::new()) };
}

/// Open the frame a drawer's closure records into (paint walk only).
pub(super) fn begin_record(drawer_rect: Rect) {
    FRAMES.with(|f| {
        f.borrow_mut().push(Frame {
            clip: drawer_rect,
            spans: Vec::new(),
        })
    });
}

/// Close the innermost frame, returning what it recorded.
pub(super) fn end_record() -> Vec<(Rect, Rc<str>)> {
    FRAMES.with(|f| f.borrow_mut().pop().map(|fr| fr.spans).unwrap_or_default())
}

/// Record `rect` as carrying `uri` in the active frame — called by the
/// span-printing walk at paint time, beside the id registration.
/// Outside a tree's paint walk (a bare canvas) this records nothing.
pub(crate) fn record_link(rect: Rect, uri: &str) {
    FRAMES.with(|f| {
        let mut frames = f.borrow_mut();
        let Some(frame) = frames.last_mut() else {
            return;
        };
        let clipped = rect.intersect(frame.clip);
        if clipped.is_empty() {
            return;
        }
        // Adjacent pieces of one span (and re-prints like the search
        // highlight) share the URI allocation.
        let uri: Rc<str> = match frame.spans.iter().rev().find(|(_, u)| &**u == uri) {
            Some((_, shared)) => shared.clone(),
            None => Rc::from(uri),
        };
        frame.spans.push((clipped, uri));
    });
}

/// The per-tree record store.
pub(super) type LinkSpans = HashMap<ViewId, DrawnLinks>;

impl TreeCore {
    /// Store a drawer's freshly recorded link spans (empty clears).
    pub(super) fn store_links(&mut self, drawer: ViewId, rect: Rect, spans: Vec<(Rect, Rc<str>)>) {
        if spans.is_empty() {
            self.link_spans.remove(&drawer);
        } else {
            self.link_spans.insert(
                drawer,
                DrawnLinks {
                    origin: Point::new(rect.x, rect.y),
                    spans,
                },
            );
        }
    }

    /// The URI under `pos` on `path` (root-first): deepest drawer
    /// first; within one drawer the span painted last (on top) wins.
    pub(super) fn link_at(&self, path: &[ViewId], pos: Point) -> Option<Rc<str>> {
        for id in path.iter().rev() {
            let (Some(rec), Some(inst)) = (self.link_spans.get(id), self.insts.get(id.0)) else {
                continue;
            };
            let now = self.layout.rect(inst.layout);
            let hit = rec
                .at(now)
                .filter(|(r, _)| r.contains(pos))
                .last()
                .map(|(_, uri)| uri.clone());
            if hit.is_some() {
                return hit;
            }
        }
        None
    }
}

impl UiTree {
    /// The current (layer-local) rect of the first live drawn span
    /// linking `uri`, in reading order — where a click on that link
    /// lands. `None` when no live element drew it. For tests and
    /// automation (backlog 0165); apps receive activations through
    /// [`Element::on_link`].
    pub fn link_rect(&self, uri: &str) -> Option<Rect> {
        self.link_targets()
            .into_iter()
            .find(|(u, _)| u == uri)
            .map(|(_, r)| r)
    }

    /// Every live drawn link span, reading order (first occurrence of
    /// each URI).
    pub fn link_targets(&self) -> Vec<(String, Rect)> {
        let core = self.core.borrow();
        let Some(root) = core.root else {
            return Vec::new();
        };
        let mut out: Vec<(String, Rect)> = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            let Some(inst) = core.insts.get(id.0) else {
                continue;
            };
            if let Some(rec) = core.link_spans.get(&id) {
                let now = core.layout.rect(inst.layout);
                out.extend(rec.at(now).map(|(r, u)| (u.to_string(), r)));
            }
            stack.extend(inst.children.iter().rev().copied());
        }
        out.sort_by_key(|(_, r)| (r.y, r.x));
        let mut seen = std::collections::HashSet::new();
        out.retain(|(u, _)| seen.insert(u.clone()));
        out
    }
}

impl Element {
    /// React to a pointer press on a HYPERLINK drawn by this element's
    /// draw closure or a descendant's (spans carrying a URI through
    /// [`Span::with_link`](crate::render::Span::with_link) — markdown
    /// links, rich-text links, feed items alike). A left mouse Down on
    /// a linked cell fires `f` with the URI and stops propagation; a
    /// press on plain text fires nothing and routes normally.
    ///
    /// The engine owns the geometry (the same span walk that mints
    /// OSC-8 ids records where each link landed — backlog 0165), so
    /// this works on EVERY terminal, including ones without OSC 8
    /// support: activation is app-side. URIs are opaque strings — apps
    /// mint their own schemes (`file:src/lib.rs:42`, `app://msg/7`)
    /// for app-internal references.
    ///
    /// Degradation honesty: past the surface link-table cap, text
    /// renders plain AND delivers no hits (hit-testing shares the
    /// counted-drop behavior of `Surface::register_link`). Keyboard
    /// activation is out of scope here (0165 defers it); use
    /// [`Element::on_action`] for keyboard-reachable spans.
    pub fn on_link(self, mut f: impl FnMut(&mut EventCtx, &str) + 'static) -> Element {
        self.on(Phase::Bubble, move |ctx, ev| {
            if let UiEvent::Mouse(m) = ev {
                if matches!(m.kind, MouseKind::Down(MouseButton::Left)) {
                    if let Some(uri) = ctx.link.clone() {
                        ctx.stop_propagation();
                        f(ctx, &uri);
                    }
                }
            }
        })
    }

    /// Hover parity for [`Element::on_link`] (0165): `f` fires with
    /// `Some(uri)` when the pointer moves onto a link, with the new URI
    /// when it moves between links, and with `None` when it moves off
    /// (or leaves this element) — the honest affordance a status-line
    /// preview wants ("open https://… / open src/foo.rs:42") before the
    /// user commits a click. Wheel events count as motion: content
    /// scrolling UNDER a stationary pointer changes what is hovered
    /// exactly like the pointer moving over still content (dispatch
    /// resolves `ctx.link` for wheels too). Fires only on CHANGE: a
    /// stationary pointer over still content costs nothing (the idle
    /// pin).
    pub fn on_link_hover(
        self,
        mut f: impl FnMut(&mut EventCtx, Option<&str>) + 'static,
    ) -> Element {
        let mut last: Option<Rc<str>> = None;
        self.on(Phase::Bubble, move |ctx, ev| match ev {
            UiEvent::Mouse(m)
                if matches!(
                    m.kind,
                    MouseKind::Move
                        | MouseKind::ScrollUp
                        | MouseKind::ScrollDown
                        | MouseKind::ScrollLeft
                        | MouseKind::ScrollRight
                ) =>
            {
                if last.as_deref() != ctx.link.as_deref() {
                    last = ctx.link.clone();
                    f(ctx, last.as_deref());
                }
            }
            UiEvent::MouseLeave if last.is_some() => {
                last = None;
                f(ctx, None);
            }
            _ => {}
        })
    }
}
