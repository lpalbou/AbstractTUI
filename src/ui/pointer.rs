//! Pointer shapes: the terminal's mouse cursor adapts to what is under
//! it — a hand over anything clickable, an I-beam over editable text,
//! a grab hand over a window header, resize arrows over frame grips.
//!
//! The wire is OSC 22 (the pointer-shape protocol kitty defined and
//! xterm, WezTerm, Ghostty and foot speak), whose vocabulary is CSS
//! cursor names. The engine resolves a shape from what the UI already
//! KNOWS — access roles, action spans, link cells, pointer captures —
//! so applications get correct feedback without annotating anything;
//! [`Element::pointer`](super::Element::pointer) and
//! [`Element::pointer_region`](super::Element::pointer_region) exist
//! for the places with no semantic to read (a window's resize frame).
//!
//! OWNER: REACT (vocabulary) / the driver emits.

use crate::base::{Point, Rect};

/// What the mouse pointer should look like over a region — the CSS
/// cursor vocabulary, which is also OSC 22's wire vocabulary.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PointerShape {
    /// The platform arrow.
    Default,
    /// The hand: this spot is clickable (buttons, links, action spans,
    /// list rows, menu items, tabs, fold headers).
    Pointer,
    /// The I-beam: editable text under the pointer.
    Text,
    /// An open hand: this area can be dragged (a window header).
    Grab,
    /// The closed hand: a drag is in flight. The driver substitutes it
    /// for [`PointerShape::Grab`] while a press is held — declare
    /// `Grab`, never this, on elements.
    Grabbing,
    /// Four-way move.
    Move,
    /// Horizontal resize (west/east edges).
    EwResize,
    /// Vertical resize (north/south edges).
    NsResize,
    /// Diagonal resize, ↖↘ (north-west / south-east corners).
    NwseResize,
    /// Diagonal resize, ↗↙ (north-east / south-west corners).
    NeswResize,
}

impl PointerShape {
    /// The OSC 22 wire name (CSS cursor keyword).
    pub fn wire_name(self) -> &'static str {
        match self {
            PointerShape::Default => "default",
            PointerShape::Pointer => "pointer",
            PointerShape::Text => "text",
            PointerShape::Grab => "grab",
            PointerShape::Grabbing => "grabbing",
            PointerShape::Move => "move",
            PointerShape::EwResize => "ew-resize",
            PointerShape::NsResize => "ns-resize",
            PointerShape::NwseResize => "nwse-resize",
            PointerShape::NeswResize => "nesw-resize",
        }
    }

    /// The shape a held press turns this into: `Grab` becomes
    /// `Grabbing`; everything else already reads correctly mid-gesture
    /// (a resize arrow stays the same arrow while dragging).
    pub(crate) fn held_form(self) -> PointerShape {
        match self {
            PointerShape::Grab => PointerShape::Grabbing,
            other => other,
        }
    }

    /// The shape an access role implies — the FREE lane: widgets that
    /// already tell the accessibility model what they are get pointer
    /// feedback without any annotation. Clickable roles read as the
    /// hand (list/tab CONTAINERS included: their surface is their
    /// rows), editable roles as the I-beam; static/structural roles
    /// say nothing.
    pub(crate) fn for_role(role: super::Role) -> Option<PointerShape> {
        use super::Role;
        match role {
            Role::Button
            | Role::Checkbox
            | Role::RadioGroup
            | Role::Tabs
            | Role::Tab
            | Role::List
            | Role::ListItem
            | Role::Menu
            | Role::MenuItem => Some(PointerShape::Pointer),
            Role::Input | Role::TextArea => Some(PointerShape::Text),
            _ => None,
        }
    }
}

/// Position-dependent shape callback: layer-local point + the
/// element's current rect → a shape, or `None` to fall through to the
/// semantic resolution. See
/// [`Element::pointer_region`](super::Element::pointer_region).
pub type PointerRegionFn = dyn Fn(Point, Rect) -> Option<PointerShape>;

/// An element's declared pointer shape: a fixed shape for the whole
/// rect, or a position-dependent callback (a window frame whose arrow
/// depends on WHICH edge is under the pointer).
pub(crate) enum PointerHint {
    Fixed(PointerShape),
    Region(std::rc::Rc<PointerRegionFn>),
}

impl PointerHint {
    /// `None` from a `Region` means "nothing here, keep looking".
    pub(crate) fn resolve(&self, p: Point, rect: Rect) -> Option<PointerShape> {
        match self {
            PointerHint::Fixed(s) => Some(*s),
            PointerHint::Region(f) => f(p, rect),
        }
    }
}
