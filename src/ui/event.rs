//! UI event model: routing phases, key/mouse events, keymaps.
//!
//! CONTRACT(KERNEL): `input::Event` (the parser's output) should either
//! reuse these types or provide a lossless conversion; the routing
//! contract below is what the app loop feeds. Filed in
//! reviews/cycle1/react-requests.md. Kept minimal on purpose: kitty
//! keyboard richness (repeat/release, text-with-modifiers) extends
//! `KeyEvent` without changing routing.

use crate::base::Point;

/// Modifier set. Hand-rolled bitflags (dependency policy).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mods(pub u8);

impl Mods {
    pub const NONE: Mods = Mods(0);
    pub const SHIFT: Mods = Mods(1);
    pub const CTRL: Mods = Mods(2);
    pub const ALT: Mods = Mods(4);
    pub const SUPER: Mods = Mods(8);

    pub const fn union(self, other: Mods) -> Mods {
        Mods(self.0 | other.0)
    }

    pub const fn contains(self, other: Mods) -> bool {
        self.0 & other.0 == other.0
    }
}

impl std::ops::BitOr for Mods {
    type Output = Mods;
    fn bitor(self, rhs: Mods) -> Mods {
        self.union(rhs)
    }
}

/// Key identity. `Char` carries the *unmodified* character where the
/// terminal reports one.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Char(char),
    Enter,
    Escape,
    Tab,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Up,
    Down,
    Left,
    Right,
    F(u8),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub mods: Mods,
}

/// The shifted-letter wire fold (first-app 0286/0288). A shifted
/// letter has TWO wire spellings: the legacy wire bakes the shift into
/// the character (Shift+A → `Char('A')`, no modifier reported) while
/// the kitty keyboard protocol reports the BASE key identity plus the
/// modifier (Shift+A → `Char('a')` + SHIFT — deliberately, see
/// `input/kitty.rs`). A matcher comparing exactly one spelling ships a
/// key that is silently dead on the other wire, so every MATCH site
/// folds both to one canonical form: the uppercase character with the
/// SHIFT bit dropped.
///
/// Only CASED letters fold — a char with a real case distinction and a
/// single-char uppercase mapping. Shift on `Char('?')`, a digit, or a
/// caseless script conveys no case and stays untouched; multi-char
/// uppercases ('ß' → "SS") cannot be a key identity and stay
/// untouched. Shifted non-letter SYMBOLS keep their pre-existing split
/// (kitty reports base + SHIFT there too, but the shifted symbol is
/// layout-dependent — folding would guess; the honest partial cover
/// recorded in 0286).
fn fold_shifted_letter(key: Key, mods: Mods) -> (Key, Mods) {
    if mods.contains(Mods::SHIFT) {
        if let Key::Char(c) = key {
            if c.is_lowercase() || c.is_uppercase() {
                let mut up = c.to_uppercase();
                if let (Some(u), None) = (up.next(), up.next()) {
                    return (Key::Char(u), Mods(mods.0 & !Mods::SHIFT.0));
                }
            }
        }
    }
    (key, mods)
}

impl KeyEvent {
    pub const fn new(key: Key, mods: Mods) -> Self {
        KeyEvent { key, mods }
    }

    pub const fn plain(key: Key) -> Self {
        KeyEvent {
            key,
            mods: Mods::NONE,
        }
    }

    pub fn chord(self) -> KeyChord {
        KeyChord {
            key: self.key,
            mods: self.mods,
        }
    }

    /// Canonical spelling for MATCHING (never for text input): the two
    /// wire spellings of a shifted letter — legacy `Char('A')` and
    /// kitty `Char('a')` + SHIFT — fold to one (`Char('A')`, SHIFT
    /// dropped; other modifiers kept). Everything else is returned
    /// unchanged. See [`KeyChord::normalized`] for the registration
    /// side of the same fold.
    pub fn normalized(self) -> KeyEvent {
        let (key, mods) = fold_shifted_letter(self.key, self.mods);
        KeyEvent { key, mods }
    }

    /// Does this event mean the declared character `c` as a plain key?
    /// The letter-matching predicate (ChoicePrompt option keys, app
    /// key vocabularies): an uppercase-declared `'A'` matches BOTH
    /// wire spellings of Shift+A (`Char('A')` and `Char('a')`+SHIFT);
    /// a lowercase-declared `'a'` matches only the unshifted
    /// `Char('a')` — Shift+A means 'A', never 'a'. Case-sensitivity is
    /// preserved; only the spelling is folded.
    pub fn means_char(self, c: char) -> bool {
        self.normalized() == KeyEvent::plain(Key::Char(c))
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MouseKind {
    Down(MouseButton),
    Up(MouseButton),
    Move,
    Drag(MouseButton),
    ScrollUp,
    ScrollDown,
    /// Horizontal wheel (macOS trackpads are real; KERNEL trap 3).
    ScrollLeft,
    ScrollRight,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MouseEvent {
    pub pos: Point,
    pub kind: MouseKind,
    pub mods: Mods,
}

/// Everything the ui tree routes.
///
/// Synthesized-by-the-tree events (never fed from outside):
/// - `FocusIn`/`FocusOut`: widget focus transitions, delivered to the
///   two affected nodes only.
/// - `MouseEnter`/`MouseLeave`: PER-NODE hover transitions (DOM
///   `mouseenter` semantics): when the hovered path changes, every node
///   leaving the path gets `MouseLeave` (deepest first) and every node
///   entering gets `MouseEnter` (outermost first). An ancestor counts as
///   hovered while the pointer is anywhere in its subtree — no bubbling
///   needed, which is exactly what a `hover_signal` wants.
///
/// `Paste` arrives whole and is routed to the FOCUSED widget — never
/// synthesized into per-char key events (that would reintroduce the
/// paste-injection attack bracketed paste exists to prevent).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiEvent {
    Key(KeyEvent),
    Mouse(MouseEvent),
    FocusIn,
    FocusOut,
    MouseEnter,
    MouseLeave,
    Paste(String),
}

/// Routing phases, W3C order: root walks DOWN to the target (capture),
/// hits the target, then bubbles UP. Capture lets containers intercept
/// (e.g. a modal swallowing clicks); bubble is the default listening
/// phase.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    Capture,
    Target,
    Bubble,
}

/// A shortcut chord: modifiers + key, e.g. Ctrl+S.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyChord {
    pub key: Key,
    pub mods: Mods,
}

impl KeyChord {
    pub const fn new(mods: Mods, key: Key) -> Self {
        KeyChord { key, mods }
    }

    /// Human-readable chord ("Ctrl+Shift+S", "F5", "Space") for keymap
    /// help and palettes.
    pub fn display(&self) -> String {
        let mut out = String::new();
        if self.mods.contains(Mods::CTRL) {
            out.push_str("Ctrl+");
        }
        if self.mods.contains(Mods::ALT) {
            out.push_str("Alt+");
        }
        if self.mods.contains(Mods::SHIFT) {
            out.push_str("Shift+");
        }
        match self.key {
            Key::Char(' ') => out.push_str("Space"),
            Key::Char(c) => out.extend(c.to_uppercase()),
            Key::F(n) => out.push_str(&format!("F{n}")),
            k => out.push_str(&format!("{k:?}")),
        }
        out
    }

    pub const fn plain(key: Key) -> Self {
        KeyChord {
            key,
            mods: Mods::NONE,
        }
    }

    pub const fn ctrl(key: Key) -> Self {
        KeyChord {
            key,
            mods: Mods::CTRL,
        }
    }

    /// Canonical chord spelling: `Char(cased letter)` + SHIFT folds to
    /// the uppercase char with SHIFT dropped, so `plain(Char('A'))`
    /// and `new(Mods::SHIFT, Char('a'))` are ONE chord. A shifted
    /// letter has two wire spellings (legacy bakes the shift into the
    /// char; kitty reports the base key + SHIFT) and neither the
    /// registration nor the match may care which wire the user is on —
    /// every chord-match site (tree shortcuts, `Actions`,
    /// `KeyState::pressed_chord`) compares normalized forms.
    /// Registrations keep their authored spelling for display.
    pub fn normalized(self) -> KeyChord {
        let (key, mods) = fold_shifted_letter(self.key, self.mods);
        KeyChord { key, mods }
    }
}

/// Handler control surface. Handlers receive `&mut EventCtx` and the
/// event; mutations are COMMANDS applied by the tree after dispatch —
/// handlers never hold a mutable borrow of the tree itself (they are
/// invoked while the tree is traversed).
#[derive(Default)]
pub struct EventCtx {
    /// Weak handle used only to hand out [`PointerRelease`] tokens. The
    /// wrapper keeps `EventCtx` `UnwindSafe`/`RefUnwindSafe` as in 0.7.0:
    /// a token only clears a capture its own owner still holds, so an
    /// unwind cannot expose a half-updated tree through it.
    pub(super) tree:
        std::panic::AssertUnwindSafe<std::rc::Weak<std::cell::RefCell<super::tree::TreeCore>>>,
    pub(crate) stopped: bool,
    pub(crate) focus_request: Option<super::tree::ViewId>,
    pub(crate) damage_all: bool,
    /// Some(Some(id)) = capture to id; Some(None) = release.
    pub(crate) capture_request: Option<Option<super::tree::ViewId>>,
    /// The event target's solved rect, set by the tree before routing —
    /// handlers convert positions to local coordinates with it (a list
    /// mapping a click to a row index, a scrollbar mapping drag to
    /// offset) without holding any tree borrow.
    pub(crate) target_rect: crate::base::Rect,
    /// The target instance itself (capture requests, identity checks).
    pub(crate) target: Option<super::tree::ViewId>,
    /// The node whose handler is CURRENTLY running (updated per routing
    /// step) and its rect — an ancestor handling a bubbled event gets
    /// its OWN geometry here (RT3-4: a scroll container clamping against
    /// the deep hit target's rect scrolled by zero).
    pub(crate) current: Option<super::tree::ViewId>,
    pub(crate) current_rect: crate::base::Rect,
    /// Chain position of a mouse-Down event (tree-synthesized — see
    /// `ui::click`): 0 for every non-press event.
    pub(crate) click_count: u8,
    /// SCREEN origin of the layer whose tree is dispatching this event
    /// (`Point::ZERO` on the root layer) — set by the tree at every
    /// EventCtx construction. Rects and positions in this context are
    /// LAYER-LOCAL; anchors handed to viewport-space APIs translate by
    /// this (see [`EventCtx::current_rect_screen`]).
    pub(crate) layer_origin: crate::base::Point,
    /// Action-host routing (0187), filled by the tree only while an
    /// `Element::on_action` host's handlers run: the drawn span under a
    /// mouse event's pointer, and the host's spans in reading order.
    pub(crate) action: Option<super::action::ActionId>,
    pub(crate) host_actions: Vec<super::action::ActionId>,
    /// Link hit (0165), resolved by the tree ONCE per mouse dispatch
    /// before routing: the URI of the hyperlink span under the
    /// pointer (deepest drawer on the hit path wins). `None` for
    /// non-mouse events and plain cells.
    pub(crate) link: Option<std::rc::Rc<str>>,
}

/// Internal ownership-checked release token for a retained gesture. It carries
/// no terminal or input authority and never cancels another widget's capture.
#[derive(Clone)]
pub(crate) struct PointerRelease {
    tree: std::rc::Weak<std::cell::RefCell<super::tree::TreeCore>>,
    owner: super::tree::ViewId,
}
impl PointerRelease {
    pub(crate) fn release(&self) {
        if let Some(tree) = self.tree.upgrade() {
            let mut tree = tree.borrow_mut();
            if tree.capture == Some(self.owner) {
                tree.capture = None;
                tree.capture_pos = None;
            }
        }
    }
}

impl EventCtx {
    pub(crate) fn pointer_release_handle(&self, owner: super::tree::ViewId) -> PointerRelease {
        PointerRelease {
            tree: (*self.tree).clone(),
            owner,
        }
    }
    /// Stop routing after the current phase step (like stopPropagation).
    pub fn stop_propagation(&mut self) {
        self.stopped = true;
    }

    /// Ask the tree to move focus to a specific view after dispatch.
    pub fn request_focus(&mut self, view: super::tree::ViewId) {
        self.focus_request = Some(view);
    }

    /// Route every subsequent mouse event to `view` until release —
    /// sliders/scrollbars keep receiving drags outside their rect.
    /// (Mouse DOWN captures its target automatically; this is the
    /// explicit form for custom gestures.)
    pub fn capture_pointer(&mut self, view: super::tree::ViewId) {
        self.capture_request = Some(Some(view));
    }

    pub fn release_pointer(&mut self) {
        self.capture_request = Some(None);
    }

    /// The event target's solved rect, in the dispatching tree's own
    /// (layer-local) coordinates — the same space event positions
    /// arrive in, so position-to-content math needs no translation.
    /// Identical to screen cells on the root layer; on a positioned
    /// overlay (Modal, Drawer) use [`EventCtx::target_rect_screen`]
    /// for anything handed to a viewport-space API.
    pub fn target_rect(&self) -> crate::base::Rect {
        self.target_rect
    }

    /// The event's target instance.
    pub fn target(&self) -> Option<super::tree::ViewId> {
        self.target
    }

    /// The solved rect of the node whose handler is running right now.
    /// THE rect for a widget's own geometry math (row under the pointer,
    /// scrollbar proportions, page size): under bubbling or capture the
    /// TARGET can be a deep descendant — or, mid-drag, the captured node
    /// — while this is always yours. Layer-local, like every position
    /// in this context; capture popup anchors from
    /// [`EventCtx::current_rect_screen`] instead.
    pub fn current_rect(&self) -> crate::base::Rect {
        self.current_rect
    }

    /// The SCREEN origin of the layer whose tree is dispatching this
    /// event — `Point::ZERO` on the root layer. Every rect and mouse
    /// position in this context is LAYER-LOCAL (the compositor applies
    /// the origin at paint); anything handed to a viewport-space API
    /// (anchored popups, `place_panel`) must translate by this.
    pub fn layer_origin(&self) -> crate::base::Point {
        self.layer_origin
    }

    /// [`EventCtx::current_rect`] translated to SCREEN cells: the
    /// anchor to capture when opening anchored popups/panels — correct
    /// on any layer (on the root it equals `current_rect`). The select
    /// family and `Tooltip` capture through this, so a trigger inside
    /// a Modal or Drawer opens its popup adjacent to itself instead of
    /// displaced by the layer's origin.
    pub fn current_rect_screen(&self) -> crate::base::Rect {
        self.current_rect
            .translate(self.layer_origin.x, self.layer_origin.y)
    }

    /// [`EventCtx::target_rect`] translated to SCREEN cells.
    pub fn target_rect_screen(&self) -> crate::base::Rect {
        self.target_rect
            .translate(self.layer_origin.x, self.layer_origin.y)
    }

    /// The node whose handler is running right now.
    pub fn current(&self) -> Option<super::tree::ViewId> {
        self.current
    }

    /// Blunt damage hint (fine-grained damage comes from `Dyn`
    /// re-renders; handlers that mutate visual state directly can use
    /// this until widget-level damage lands).
    pub fn request_repaint(&mut self) {
        self.damage_all = true;
    }

    /// Targeted [`EventCtx::request_repaint`]: damage only `rect`
    /// (layer-local, like every rect in this context) instead of the
    /// whole viewport. The rect goes into the same damage store the
    /// focus-within flips use (`TreeCore::damage_rect`), so a handler
    /// recoloring its own strip pays for that strip and nothing else —
    /// pair it with [`EventCtx::current_rect`] /
    /// [`EventCtx::target_rect`]. Applied immediately through the
    /// tree handle (target-only deliveries — MouseEnter/MouseLeave,
    /// FocusIn/FocusOut — have no post-dispatch command application),
    /// which also schedules a frame.
    pub fn request_repaint_rect(&mut self, rect: crate::base::Rect) {
        if let Some(tree) = self.tree.upgrade() {
            tree.borrow_mut().damage_rect(rect);
            crate::reactive::request_frame();
        }
    }

    /// The hyperlink URI under this mouse event's pointer, if any —
    /// the engine-resolved link hit (backlog 0165; the same geometry
    /// the span walk records when it mints OSC-8 ids, so it works on
    /// terminals with zero OSC 8 support). Deepest drawer on the hit
    /// path wins; across overlay layers the top layer's tree
    /// dispatches first, so the top layer wins under overlap.
    /// [`Element::on_link`](super::Element::on_link) /
    /// [`Element::on_link_hover`](super::Element::on_link_hover) are
    /// the listening sugar over this.
    pub fn link(&self) -> Option<&str> {
        self.link.as_deref()
    }

    /// This mouse-Down's position in its click chain: 1 = an isolated
    /// press, 2 = the second press of a double-click, 3 = a triple's
    /// third (saturating at 255); 0 for every event that is not a
    /// mouse press. Both presses of a double-click are delivered
    /// normally — the second one ADDITIONALLY reads ≥ 2 here, so
    /// "single-click selects, double-click activates" is one `if` in a
    /// press handler (that is exactly how `Table::on_activate` works).
    /// Synthesis needs a published event time (the driver provides it
    /// every turn; harnesses call [`set_event_time`](super::set_event_time)) —
    /// without one, every press reads 1. See `ui::click` for the chain
    /// rules (window, tolerance, resets).
    pub fn click_count(&self) -> u8 {
        self.click_count
    }
}

// EventCtx is public: it keeps the auto traits it had in 0.7.0
// (the semver gate checks the same thing against the registry baseline).
#[cfg(test)]
const _: () = {
    const fn unwind_safe<T: std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
    unwind_safe::<EventCtx>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifted_letter_spellings_normalize_to_one_chord() {
        // The three spellings of the uppercase key: legacy, kitty, and
        // the shift-reported-with-uppercase middle ground.
        let canon = KeyChord::plain(Key::Char('A')).normalized();
        assert_eq!(
            KeyChord::new(Mods::SHIFT, Key::Char('a')).normalized(),
            canon
        );
        assert_eq!(
            KeyChord::new(Mods::SHIFT, Key::Char('A')).normalized(),
            canon
        );
        // The lowercase key stays its own chord.
        assert_ne!(KeyChord::plain(Key::Char('a')).normalized(), canon);
        // Other modifiers survive the fold: Ctrl+Shift+p = Ctrl+P.
        assert_eq!(
            KeyChord::new(Mods::CTRL | Mods::SHIFT, Key::Char('p')).normalized(),
            KeyChord::new(Mods::CTRL, Key::Char('P'))
        );
        // Non-ASCII cased letters fold too (kitty base-layout identity).
        assert_eq!(
            KeyChord::new(Mods::SHIFT, Key::Char('с')).normalized(),
            KeyChord::plain(Key::Char('С'))
        );
    }

    #[test]
    fn only_cased_single_uppercase_letters_fold() {
        // Shifted symbols/digits carry no case: untouched (the honest
        // partial cover — kitty's layout-dependent symbol split).
        for k in [Key::Char('?'), Key::Char('1'), Key::Char(' ')] {
            let c = KeyChord::new(Mods::SHIFT, k);
            assert_eq!(c.normalized(), c);
        }
        // Multi-char uppercase ('ß' → "SS") cannot be a key identity.
        let eszett = KeyChord::new(Mods::SHIFT, Key::Char('ß'));
        assert_eq!(eszett.normalized(), eszett);
        // Non-Char keys never fold.
        let f5 = KeyChord::new(Mods::SHIFT, Key::F(5));
        assert_eq!(f5.normalized(), f5);
        // Caseless letters (CJK is alphabetic but uncased): untouched.
        let cjk = KeyChord::new(Mods::SHIFT, Key::Char('中'));
        assert_eq!(cjk.normalized(), cjk);
    }

    #[test]
    fn means_char_is_the_letter_matching_predicate() {
        // Uppercase-declared: both wire spellings match.
        assert!(KeyEvent::plain(Key::Char('A')).means_char('A'));
        assert!(KeyEvent::new(Key::Char('a'), Mods::SHIFT).means_char('A'));
        assert!(KeyEvent::new(Key::Char('A'), Mods::SHIFT).means_char('A'));
        assert!(!KeyEvent::plain(Key::Char('a')).means_char('A'));
        // Lowercase-declared: Shift+letter must NOT fire.
        assert!(KeyEvent::plain(Key::Char('a')).means_char('a'));
        assert!(!KeyEvent::new(Key::Char('a'), Mods::SHIFT).means_char('a'));
        assert!(!KeyEvent::plain(Key::Char('A')).means_char('a'));
        // Non-shift modifiers never mean a plain char.
        assert!(!KeyEvent::new(Key::Char('a'), Mods::CTRL).means_char('a'));
    }
}
