//! Declarative view descriptions. A `View` is a lightweight blueprint —
//! building one performs no reactive work; `UiTree::mount` turns it into
//! live instances. Components are plain functions:
//! `fn(Scope, Props) -> View`. There is no diffing: dynamic regions are
//! explicit `Dyn` nodes whose closure re-runs (and remounts ONLY its own
//! subtree) when the signals it reads change — that is the fine-grained
//! re-render unit this engine bets on.

use std::rc::Rc;

use crate::base::{Point, Rect};
use crate::layout::Style;
use crate::reactive::Signal;

use crate::widgets::PasteAction;

use super::canvas::StyledCanvas;
use super::event::{EventCtx, KeyChord, Phase, UiEvent};

/// Draw callback for an element: paints INSIDE `rect` (absolute coords,
/// already solved by layout). Runs on every frame the region is damaged.
/// Receives the styled canvas so widgets can emphasize (bold, reverse,
/// links); plain `Canvas` methods remain available through the supertrait.
pub type DrawFn = Box<dyn FnMut(&mut dyn StyledCanvas, Rect)>;

/// Drag-zone callback: given the element's solved rect, the sub-rect
/// that owns pointer drags (see [`Element::drag_zone`]). `Rc` + `Fn`
/// rather than the boxed `FnMut` the draw path uses: the hit test clones
/// the handle OUT of the tree borrow before calling it, so user code
/// never runs while the core is borrowed.
pub type DragZoneFn = Rc<dyn Fn(Rect) -> Option<Rect>>;

#[derive(Clone)]
pub(crate) enum DragOwner {
    Zone(DragZoneFn),
    Hit(Rc<dyn Fn(Rect, Point) -> bool>),
}
impl DragOwner {
    pub(crate) fn contains(&self, rect: Rect, point: Point) -> bool {
        match self {
            Self::Zone(zone) => zone(rect).is_some_and(|zone| zone.contains(point)),
            Self::Hit(hit) => hit(rect, point),
        }
    }
}

/// Event handler attached to an element for a given phase.
pub type HandlerFn = Box<dyn FnMut(&mut EventCtx, &UiEvent)>;

/// Shortcut action. Boxed FnMut: fires on chord resolution, outside the
/// normal phase routing.
pub type ShortcutFn = Box<dyn FnMut(&mut EventCtx)>;

pub(crate) struct Handler {
    pub phase: Phase,
    pub run: HandlerFn,
    /// Set on the handler `Element::on_action` installs (0187): the
    /// host state rides the handler list (heap) rather than a new
    /// `Element` field — `ViewNode`'s variant-size budget is spent.
    pub host: Option<Rc<super::action::ActionHost>>,
}

pub(crate) struct Shortcut {
    pub chord: KeyChord,
    /// Human description for keymap-help surfaces; unlabeled shortcuts
    /// stay functional but render as bare chords.
    pub label: Option<String>,
    pub run: ShortcutFn,
}

/// The view blueprint tree.
pub enum ViewNode {
    Element(Element),
    /// Text leaf. Static content; reactive text = `Dyn` around a text
    /// node (keeps ONE re-render mechanism instead of two).
    Text(TextView),
    /// Reactive region: `build` re-runs when its tracked signals change;
    /// the previous subtree is disposed (scopes, instances, layout) and
    /// the new one mounted in place, its region marked damaged.
    Dyn(DynView),
}

pub struct View(pub(crate) ViewNode);

impl View {
    /// Visit every layout style in this blueprint tree, mutably —
    /// element, text-leaf and dyn-region styles alike (the dyn's OWN
    /// style; styles produced by its build closure at runtime are out of
    /// reach by construction, as are `style_signal` closures). In-crate
    /// policy hook: `app::popups::Modal` floors declared fixed sizes
    /// with it (backlog 0240). Blueprint-time only — mounted instances
    /// are not affected.
    pub(crate) fn for_each_style_mut(&mut self, f: &mut impl FnMut(&mut Style)) {
        match &mut self.0 {
            ViewNode::Element(el) => {
                f(&mut el.style);
                for child in &mut el.children {
                    child.for_each_style_mut(f);
                }
            }
            ViewNode::Text(t) => f(&mut t.style),
            ViewNode::Dyn(d) => f(&mut d.style),
        }
    }

    /// Push a handler onto this blueprint's ROOT element, reporting
    /// whether there was one to push onto: a text leaf and a `Dyn`
    /// region are not elements and cannot carry handlers.
    ///
    /// The one thing this exists for, and the reason it is not a public
    /// decorator: focus transitions are delivered TARGET-ONLY
    /// (`ui::focus`), while hover is delivered per-node along the
    /// hovered PATH. So a wrapper that puts a caller's view inside an
    /// outer element hears `MouseEnter` for that subtree and can NEVER
    /// hear `FocusIn` for it. A wrapper that wants both has to install
    /// the focus half on the node that actually takes focus, which is
    /// the caller's own root — see `app::anchored::Tooltip`.
    ///
    /// The limit this carries, which callers must document rather than
    /// hedge: the handler lands on the root and NOWHERE ELSE. A
    /// focusable DESCENDANT of that root is a different node, so it
    /// takes focus without this listener hearing it. An anchor whose
    /// root is a text leaf or a `Dyn` gets no listener at all.
    pub(crate) fn on_root(
        &mut self,
        phase: Phase,
        f: impl FnMut(&mut EventCtx, &UiEvent) + 'static,
    ) {
        if let ViewNode::Element(el) = &mut self.0 {
            el.handlers.push(Handler {
                phase,
                run: Box::new(f),
                host: None,
            });
        }
    }
}

pub struct TextView {
    pub(crate) content: String,
    pub(crate) style: Style,
}

pub struct DynView {
    pub(crate) style: Style,
    /// Receives the GENERATION scope: everything created on it (signals,
    /// effects, nested state) is disposed before the next rebuild.
    pub(crate) build: Box<dyn FnMut(crate::reactive::Scope) -> View>,
}

/// A styled box: layout style, optional draw closure, handlers,
/// shortcuts, focusability, children.
pub struct Element {
    pub(crate) style: Style,
    /// Reactive layout style: re-evaluated (tracked) when its signals
    /// change, applied to the live layout node WITHOUT remounting — the
    /// primitive scroll offsets and animated panes ride on.
    pub(crate) style_fn: Option<Box<dyn FnMut() -> Style>>,
    /// Intrinsic-size callback (the RT8-6 collapse-class fix for draw
    /// widgets): consulted when an `Auto` axis needs a content size,
    /// exactly like a text leaf's measurement. See [`Element::measure`].
    pub(crate) measure: Option<crate::layout::MeasureFn>,
    /// Sub-rect that owns pointer drags — see [`Element::drag_zone`].
    pub(crate) drag_zone: Option<Box<DragOwner>>,
    /// Mouse-pointer shape over this element — see [`Element::pointer`]
    /// and [`Element::pointer_region`]. BOXED for the same variant-size
    /// reason as `rect_sig`: only chrome elements carry one.
    pub(crate) pointer: Option<Box<super::pointer::PointerHint>>,
    pub(crate) draw: Option<DrawFn>,
    pub(crate) handlers: Vec<Handler>,
    pub(crate) shortcuts: Vec<Shortcut>,
    pub(crate) focusable: bool,
    /// Tab/Shift-Tab cycle stays inside this subtree while focus is in it
    /// (modal dialogs). Nested traps: the deepest one wins.
    pub(crate) focus_trap: bool,
    /// Tab-entering this subtree restores its last-focused descendant.
    pub(crate) focus_memory: bool,
    /// Focus this node when it mounts (initial-focus policy: autofocus
    /// wins; apps without one call `UiTree::focus_first`).
    pub(crate) autofocus: bool,
    /// Containment signal — true while focus is anywhere in this
    /// subtree (self included). See [`Element::focus_within_signal`].
    /// Boxed for the same variant-size reason as `rect_sig`.
    pub(crate) focus_within: Option<Box<Signal<bool>>>,
    /// A press on non-focusable space inside this subtree moves focus
    /// INTO it — see [`Element::click_to_focus`].
    pub(crate) click_to_focus: bool,
    /// Draw even when culled (measurement probes) — see
    /// [`Element::probe_when_culled`].
    pub(crate) probe_when_culled: bool,
    /// Publish this element's SOLVED rect into a caller-owned signal —
    /// see [`Element::rect_signal`]. BOXED although the handle is 12
    /// bytes and `Copy`: `Element` is the big arm of `ViewNode`, which
    /// every blueprint node pays for by value, and it sat one field
    /// short of clippy's variant-size gap. One allocation, only for the
    /// handful of elements that bind a rect (one per pane), keeps the
    /// node the whole tree is built out of the size it already was.
    pub(crate) rect_sig: Option<Box<Signal<Option<Rect>>>>,
    /// PROTECTED minimum padding (per-side max), applied at mount and
    /// on every style_signal update — chrome insets (a Block's border
    /// room) that a later user `.style(..)` must NOT clobber (RT8-7).
    pub(crate) padding_floor: Option<crate::layout::Edges>,
    /// Semantic annotation (role/label/value) — the accessibility model.
    /// `pub(crate)` field of a `pub(super)` type: fine for the crate,
    /// but keep the FIELD crate-private too. BOXED for the variant-size
    /// reason `rect_sig` documents: three inline `Option`s (~48 bytes)
    /// that only annotated nodes carry, on the enum arm every blueprint
    /// node pays for by value.
    pub(super) access: Option<Box<super::access::AccessProps>>,
    pub(crate) children: Vec<View>,
}

impl Element {
    pub fn new() -> Element {
        Element {
            style: Style::default(),
            style_fn: None,
            measure: None,
            drag_zone: None,
            pointer: None,
            draw: None,
            handlers: Vec::new(),
            shortcuts: Vec::new(),
            focusable: false,
            focus_trap: false,
            focus_memory: false,
            autofocus: false,
            focus_within: None,
            click_to_focus: false,
            probe_when_culled: false,
            rect_sig: None,
            padding_floor: None,
            access: None,
            children: Vec::new(),
        }
    }

    pub fn style(mut self, style: Style) -> Element {
        self.style = style;
        self
    }

    /// Reactive layout style: `f` runs tracked; when its signals change
    /// the style is re-applied to the mounted layout node and the tree
    /// re-solves — content is NOT remounted, so descendant widget state
    /// (focus, cursors, signals) survives. This is how scroll containers
    /// move their content.
    pub fn style_signal(mut self, f: impl FnMut() -> Style + 'static) -> Element {
        self.style_fn = Some(Box::new(f));
        self
    }

    /// Paint callback over the element's solved rect.
    pub fn draw(mut self, f: impl FnMut(&mut dyn StyledCanvas, Rect) + 'static) -> Element {
        self.draw = Some(Box::new(f));
        self
    }

    /// Run this node's OWN draw closure even when its rect lies fully
    /// outside the paint clip (crate-internal, first-app/0281).
    /// Culling is a paint optimization; a measurement-readback probe
    /// riding a draw closure (Scroll's content-extent probe) is not
    /// paint — starving it freezes the measurement exactly when the
    /// content scrolls fully out (the shrunken-feed void state).
    /// Children still cull individually, so the subtree stays cheap;
    /// the canvas remains damage-clipped, so a rogue paint could not
    /// escape anyway.
    pub(crate) fn probe_when_culled(mut self) -> Element {
        self.probe_when_culled = true;
        self
    }

    /// Publish this element's SOLVED rect into `sig` — the read seam a
    /// caller needs to scroll one of its own children into view without
    /// re-deriving layout arithmetic (field-agora 0910).
    ///
    /// The rect is the one the solver produced, in the same space as
    /// [`UiTree::rect_of`](super::UiTree::rect_of) (layer-local, already
    /// displaced by any scroll offset in force). It is written from the
    /// LAYOUT phase, not from paint, and that is the whole point: the
    /// child an ensure-visible clamp must locate is BY DEFINITION the
    /// one outside the viewport, and `draw.rs` culls exactly those — a
    /// paint-time probe on it never fires. Culling is a paint
    /// optimization; the rect exists and is truthful either way.
    ///
    /// `None` means the element solved to ZERO AREA. That is not a
    /// position, and it is a state a rect binding must not launder into
    /// one: a collapsed child publishing `0x0` as a `Rect` would clamp a
    /// consumer's viewport to the origin, which reads as "the list
    /// jumped to the top" rather than as "that child collapsed". A
    /// zero-area node also falls THROUGH the paint cull (an empty rect
    /// intersects nothing) and is painted as clean absence, so it is
    /// genuinely invisible while still being laid out.
    ///
    /// **An unmounting element never publishes.** The signal belongs to
    /// the caller and outlives every element it is re-bound to — a pane
    /// binding one signal to whichever card is selected is the
    /// motivating case — so signal liveness cannot answer the question;
    /// the ELEMENT's scope does. Rebinding across a rebuild therefore
    /// cannot deliver the disposed element's rect after the new one's
    /// (`size_probe` carries the same guarantee, and it did not always:
    /// see `tests/scroll_remount_offset.rs`).
    ///
    /// One publish per changed value, deferred one tick past the solve
    /// that produced it (the layout pass holds the tree borrow), and
    /// coalesced: an unchanged rect schedules nothing.
    pub fn rect_signal(mut self, sig: Signal<Option<Rect>>) -> Element {
        self.rect_sig = Some(Box::new(sig));
        self
    }

    /// Intrinsic content size for `Auto`-sized axes: given the available
    /// box, report the desired size — the same contract text leaves
    /// fulfil through `text::measure`. Must be pure (called repeatedly
    /// during solving).
    ///
    /// This is how a DRAW widget (an image, a chart canvas) declares a
    /// real content size instead of the default zero: a draw-only
    /// element with no measure contributes NOTHING to an `Auto` parent,
    /// so an unsized flex row of such widgets collapses (the RT8-6
    /// multi-pane trap — see `LayoutStyle::grow`). When present, the
    /// measure wins over children aggregation (solver contract).
    pub fn measure(
        mut self,
        f: impl Fn(crate::base::Size) -> crate::base::Size + 'static,
    ) -> Element {
        self.measure = Some(Box::new(f));
        self
    }

    /// The sub-rect of this element's solved rect that OWNS pointer
    /// drags — a scrollbar strip, a splitter, a 3D orbit surface.
    ///
    /// The screen-text selection layer (`app::selection`) stands down
    /// over it: a press that lands inside the zone arms no selection
    /// anchor, so the whole gesture stays with the widget instead of
    /// becoming a highlight. Without this the layer claims every drag
    /// it sees, and claiming cancels the pressed widget's pointer
    /// capture — which is exactly how a thumb drag turned into a text
    /// selection with select mode on.
    ///
    /// A SUB-rect, not the whole element, because widgets that draw
    /// their own scrollbar (`List`, `Table`, `FilePicker`) handle it on
    /// the same element as their rows: only the strip may stand down,
    /// or the rows would stop being selectable.
    ///
    /// Return `None` when nothing is grabbable at this moment — a bar
    /// with no overflow, an auto-hidden strip. An invisible target must
    /// not steer the offset (widgets already refuse), and it must not
    /// swallow a selection either.
    ///
    /// `f` is called with the element's solved rect, at most once per
    /// press, and must be pure over that geometry (the same contract
    /// [`Element::measure`] carries). Reads of reactive state inside it
    /// should be untracked: this is a hit test, not a render.
    pub fn drag_zone(mut self, f: impl Fn(Rect) -> Option<Rect> + 'static) -> Element {
        self.drag_zone = Some(Box::new(DragOwner::Zone(Rc::new(f))));
        self
    }

    /// Point-sensitive drag ownership for sparse logical content. The callback
    /// has the same pure/untracked contract as `drag_zone`; it runs outside the
    /// tree borrow. Return false for links, chrome or unmapped content so the
    /// engine's normal screen-selection fallback can own that gesture.
    pub fn drag_hit_test(mut self, f: impl Fn(Rect, Point) -> bool + 'static) -> Element {
        self.drag_zone = Some(Box::new(DragOwner::Hit(Rc::new(f))));
        self
    }

    /// The mouse-pointer shape over this element (OSC 22, on terminals
    /// that speak it — see [`PointerShape`](super::PointerShape)).
    ///
    /// Most elements never need this: the engine already derives the
    /// hand from clickable semantics (roles, action spans, links) and
    /// the I-beam from editable roles. Declare a shape only where there
    /// is no semantic to read — a drag handle, custom chrome. The
    /// DEEPEST declaration on the hit path wins; descendants' semantics
    /// still win over an ancestor's declaration.
    pub fn pointer(mut self, shape: super::PointerShape) -> Element {
        self.pointer = Some(Box::new(super::pointer::PointerHint::Fixed(shape)));
        self
    }

    /// Position-dependent pointer shape: `f(point, rect)` is called
    /// with the layer-local pointer position and this element's solved
    /// rect; return `None` where nothing special is under the pointer
    /// (resolution falls through to semantics). Same purity contract as
    /// [`Element::drag_zone`]: pure over geometry, reads untracked.
    /// This is the window-frame hook — the arrow depends on WHICH edge
    /// of the rect the pointer is on.
    pub fn pointer_region(
        mut self,
        f: impl Fn(Point, Rect) -> Option<super::PointerShape> + 'static,
    ) -> Element {
        self.pointer = Some(Box::new(super::pointer::PointerHint::Region(Rc::new(f))));
        self
    }

    /// Attach a handler for `phase`. Most listeners want `Phase::Bubble`
    /// (fires for self and descendants); `Capture` intercepts on the way
    /// down (modals, drag overlays).
    pub fn on(mut self, phase: Phase, f: impl FnMut(&mut EventCtx, &UiEvent) + 'static) -> Element {
        self.handlers.push(Handler {
            phase,
            run: Box::new(f),
            host: None,
        });
        self
    }

    /// Bubble-phase sugar.
    pub fn on_event(self, f: impl FnMut(&mut EventCtx, &UiEvent) + 'static) -> Element {
        self.on(Phase::Bubble, f)
    }

    /// Capture-phase paste intercept on this subtree: runs on the path
    /// from root toward the focused widget BEFORE the focus target's
    /// handlers. Return [`PasteAction::Consume`] to stop routing (the
    /// focused editor inserts nothing); [`PasteAction::Insert`] lets the
    /// event continue to the focus target. Use on the app root for idle-
    /// surface file-path paste while a composer elsewhere holds focus.
    pub fn on_paste(self, mut f: impl FnMut(&str) -> PasteAction + 'static) -> Element {
        self.on(Phase::Capture, move |ctx, ev| {
            if let UiEvent::Paste(text) = ev {
                match f(text) {
                    PasteAction::Consume => ctx.stop_propagation(),
                    PasteAction::Insert => {}
                }
            }
        })
    }

    /// Register a shortcut on this subtree. Resolution walks root -> focus
    /// path; the DEEPEST matching binding wins (local overrides global).
    pub fn shortcut(mut self, chord: KeyChord, f: impl FnMut(&mut EventCtx) + 'static) -> Element {
        self.shortcuts.push(Shortcut {
            chord,
            label: None,
            run: Box::new(f),
        });
        self
    }

    /// [`Element::shortcut`] with a human description — keymap-help
    /// overlays render it next to the chord.
    pub fn shortcut_labeled(
        mut self,
        chord: KeyChord,
        label: impl Into<String>,
        f: impl FnMut(&mut EventCtx) + 'static,
    ) -> Element {
        self.shortcuts.push(Shortcut {
            chord,
            label: Some(label.into()),
            run: Box::new(f),
        });
        self
    }

    /// Make this element an ACTION HOST (backlog 0187): it receives the
    /// activations of every action span drawn by its own draw closure
    /// or by a DESCENDANT's (spans tagged with
    /// [`StyledCanvas::print_action`](super::StyledCanvas::print_action)
    /// / [`StyledCanvas::mark_action`](super::StyledCanvas::mark_action)).
    ///
    /// - Mouse: Left press + Left release on the same span = one call
    ///   of `f` with that span's id. The press stops propagation.
    /// - Keyboard: only while THIS element holds focus — `on_action`
    ///   does not make it focusable; add [`Element::focusable`] for
    ///   keyboard reach. Left/Right move a cursor across the host's
    ///   spans in reading order (wrapping), Enter/Space activate it.
    ///   The cursor span draws REVERSED while the host is focused.
    ///
    /// The engine owns the geometry: the app never computes or stores
    /// where a span landed. See `ui::action` for the record rules.
    ///
    /// ```
    /// use std::cell::RefCell;
    /// use std::rc::Rc;
    /// use abstracttui::base::{Point, Size};
    /// use abstracttui::layout::LayoutStyle;
    /// use abstracttui::reactive::create_root;
    /// use abstracttui::render::Style;
    /// use abstracttui::ui::{ActionId, BufferCanvas, Element, MouseButton, MouseEvent, MouseKind, Mods, StyledCanvas, UiEvent, UiTree};
    ///
    /// let fired: Rc<RefCell<Vec<String>>> = Rc::default();
    /// let log = fired.clone();
    /// let mut tree = UiTree::new(Size::new(20, 1));
    /// let (root, ()) = create_root(|cx| {
    ///     let bar = Element::new()
    ///         .style(LayoutStyle::line(1))
    ///         .on_action(move |_, id| log.borrow_mut().push(id.to_string()))
    ///         .draw(|canvas, rect| {
    ///             let x = canvas.print_action(Point::new(rect.x, rect.y), "model", &Style::new(), &ActionId::from("pick-model"));
    ///             canvas.print_action(Point::new(rect.x + x + 1, rect.y), "session", &Style::new(), &ActionId::from("sessions"));
    ///         });
    ///     tree.mount(cx, bar.build());
    /// });
    /// tree.draw(&mut BufferCanvas::new(Size::new(20, 1)));
    /// let at = tree.action_rect("sessions").unwrap();
    /// for kind in [MouseKind::Down(MouseButton::Left), MouseKind::Up(MouseButton::Left)] {
    ///     tree.dispatch(&UiEvent::Mouse(MouseEvent { pos: Point::new(at.x, at.y), kind, mods: Mods::NONE }));
    /// }
    /// assert_eq!(*fired.borrow(), ["sessions"]);
    /// root.dispose();
    /// ```
    pub fn on_action(
        mut self,
        f: impl FnMut(&mut EventCtx, &super::action::ActionId) + 'static,
    ) -> Element {
        let host = self
            .handlers
            .iter()
            .find_map(|h| h.host.clone())
            .unwrap_or_default();
        self.handlers.push(Handler {
            phase: Phase::Bubble,
            run: Box::new(super::action::host_handler(host.clone(), f)),
            host: Some(host),
        });
        self
    }

    /// Participate in Tab traversal; receives FocusIn/FocusOut and key
    /// events while focused.
    pub fn focusable(mut self) -> Element {
        self.focusable = true;
        self
    }

    /// Trap Tab/Shift-Tab cycling inside this subtree while focus is in
    /// it (modal dialogs). Programmatic `set_focus` can still move focus
    /// out — the trap constrains TRAVERSAL, not authority.
    pub fn focus_trap(mut self) -> Element {
        self.focus_trap = true;
        self
    }

    /// Remember the last focused descendant: Tab re-entering this
    /// subtree from outside restores it instead of the first focusable.
    pub fn focus_memory(mut self) -> Element {
        self.focus_memory = true;
        self
    }

    /// Focus this node when it mounts (dialog default fields, the
    /// palette input). The LAST autofocus mounted wins.
    pub fn autofocus(mut self) -> Element {
        self.autofocus = true;
        self.focusable = true;
        self
    }

    /// Protected MINIMUM padding: applied per-side (`max`) over whatever
    /// layout style is in effect — at mount AND after every
    /// `style_signal` update. Chrome widgets (a `Block`'s border inset)
    /// use it so a caller's later `.style(grow)` sizes the panel WITHOUT
    /// dropping content onto the frame (RT8-7). User padding beyond the
    /// floor wins; below it, the floor holds.
    pub fn padding_floor(mut self, floor: crate::layout::Edges) -> Element {
        self.padding_floor = Some(floor);
        self
    }

    /// Semantic role (accessibility model). Annotated nodes appear in
    /// `UiTree::accessibility_tree()`.
    pub fn role(mut self, role: super::access::Role) -> Element {
        self.access.get_or_insert_with(Default::default).role = Some(role);
        self
    }

    /// Accessible label ("what is this control"): a button's text, an
    /// input's field name. Also admits the node into the snapshot.
    pub fn access_label(mut self, label: impl Into<String>) -> Element {
        self.access.get_or_insert_with(Default::default).label = Some(label.into());
        self
    }

    /// Accessible VALUE ("what does it currently hold/state"): sampled
    /// untracked at snapshot time — read your signals with
    /// `get_untracked` inside.
    pub fn access_value(mut self, value: impl Fn() -> String + 'static) -> Element {
        self.access.get_or_insert_with(Default::default).value = Some(std::rc::Rc::new(value));
        self
    }

    /// Bind a signal to this element's hover state.
    /// MouseEnter/MouseLeave are delivered per-node (an ancestor is
    /// hovered whenever the pointer is anywhere in its subtree), so a
    /// button wrapping a text child still reads hovered over the text.
    /// Read the signal in a `Dyn` for hover-reactive visuals.
    pub fn hover_signal(self, hovered: Signal<bool>) -> Element {
        self.on(Phase::Bubble, move |_ctx, ev| match ev {
            UiEvent::MouseEnter => hovered.set(true),
            UiEvent::MouseLeave => hovered.set(false),
            _ => {}
        })
    }

    /// Same recipe for focus: FocusIn/FocusOut keep the signal truthful.
    pub fn focus_signal(self, focused: Signal<bool>) -> Element {
        self.on(Phase::Bubble, move |_ctx, ev| match ev {
            UiEvent::FocusIn => focused.set(true),
            UiEvent::FocusOut => focused.set(false),
            _ => {}
        })
    }

    /// Bind a signal to this element's focus-WITHIN state: true while
    /// focus is anywhere in this subtree (self included) — the CSS
    /// `:focus-within` of the tree, and the seam a pane uses to
    /// highlight itself when any widget inside it owns the keyboard.
    ///
    /// Focus events stay target-only
    /// ([`focus_signal`](Element::focus_signal) on a wrapper never
    /// hears a descendant's FocusIn); this binding is maintained by the focus TRANSITION
    /// itself, which diffs the old and new focus paths exactly like
    /// hover does — so it is truthful across Tab, clicks, spatial
    /// navigation and programmatic `set_focus`. When the focused
    /// subtree is UNMOUNTED (a `Dyn` rebuild dropping focus), every
    /// containing signal falls back to false. The transition also
    /// damages this element's rect, so a draw closure may peek the
    /// signal with `get_untracked` and repaint chrome without any
    /// remount — `Block::focus_within_signal` rides exactly that.
    pub fn focus_within_signal(mut self, within: Signal<bool>) -> Element {
        self.focus_within = Some(Box::new(within));
        self
    }

    /// Window-manager CLICK-TO-FOCUS for a pane: a press anywhere in
    /// this subtree that lands on NON-FOCUSABLE space moves focus into
    /// the pane instead of changing nothing — to the pane's
    /// last-focused widget when this element also carries
    /// [`focus_memory`](Element::focus_memory), otherwise to its first
    /// focusable descendant (document order). A press that hits a
    /// focusable widget directly still focuses that widget — this only
    /// reclaims the dead space (padding, gaps, borders, titles), so
    /// "click a pane to select it" works without aiming at a control.
    /// When focus is already inside, the press changes nothing. The
    /// NEAREST deciding ancestor wins: a click-to-focus pane nested in
    /// a focusable container claims its own interior.
    pub fn click_to_focus(mut self) -> Element {
        self.click_to_focus = true;
        self
    }

    pub fn child(mut self, view: View) -> Element {
        self.children.push(view);
        self
    }

    pub fn children(mut self, views: impl IntoIterator<Item = View>) -> Element {
        self.children.extend(views);
        self
    }

    pub fn build(self) -> View {
        View(ViewNode::Element(self))
    }
}

impl Default for Element {
    fn default() -> Self {
        Element::new()
    }
}

impl From<Element> for View {
    fn from(e: Element) -> View {
        e.build()
    }
}

/// Static text leaf.
pub fn text(content: impl Into<String>) -> View {
    View(ViewNode::Text(TextView {
        content: content.into(),
        style: Style::default(),
    }))
}

pub fn styled_text(content: impl Into<String>, style: Style) -> View {
    View(ViewNode::Text(TextView {
        content: content.into(),
        style,
    }))
}

/// Reactive region. The closure is TRACKED: signals read inside subscribe
/// the region; a change re-runs it, replacing only this subtree.
///
/// ```
/// use abstracttui::base::Size;
/// use abstracttui::layout::LayoutStyle;
/// use abstracttui::reactive::{create_root, flush_effects};
/// use abstracttui::ui::{dyn_view, text, BufferCanvas, Element, UiTree};
///
/// let mut tree = UiTree::new(Size::new(12, 1));
/// let mut probe = None;
/// let (root, ()) = create_root(|cx| {
///     let count = cx.signal(0);
///     probe = Some(count);
///     let view = Element::new()
///         .child(dyn_view(LayoutStyle::line(1), move || {
///             text(format!("n = {}", count.get()))
///         }))
///         .build();
///     tree.mount(cx, view);
/// });
/// let mut canvas = BufferCanvas::new(Size::new(12, 1));
/// tree.draw(&mut canvas);
/// assert_eq!(canvas.row_text(0).trim_end(), "n = 0");
/// probe.unwrap().set(5); // ONLY the Dyn region re-renders
/// flush_effects();
/// tree.draw(&mut canvas);
/// assert_eq!(canvas.row_text(0).trim_end(), "n = 5");
/// root.dispose();
/// ```
///
/// State discipline: signals CREATED inside this closure land on the
/// MOUNTING scope and accumulate one per rebuild (they die only when the
/// whole Dyn unmounts). Durable state belongs OUTSIDE the closure;
/// per-generation state belongs in [`dyn_view_scoped`].
pub fn dyn_view(style: Style, mut build: impl FnMut() -> View + 'static) -> View {
    View(ViewNode::Dyn(DynView {
        style,
        build: Box::new(move |_| build()),
    }))
}

/// [`dyn_view`] with a per-GENERATION scope: the closure receives a
/// child scope that is disposed right before the next rebuild, so
/// signals/effects created inside (widget internals: hover, pressed,
/// caret) die with their generation instead of accumulating. This is
/// the theme-rebuild recipe's missing half — durable state (selection,
/// value) stays OUTSIDE on the mount scope, throwaway internals ride
/// the generation scope (DESIGN cycle-3 request 1b).
pub fn dyn_view_scoped(
    style: Style,
    build: impl FnMut(crate::reactive::Scope) -> View + 'static,
) -> View {
    View(ViewNode::Dyn(DynView {
        style,
        build: Box::new(build),
    }))
}
