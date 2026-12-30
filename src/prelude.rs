//! Convenience re-exports: `use abstracttui::prelude::*;` is all an
//! application needs for the common path (REACT's cycle-8 proposal,
//! approved + executed cycle 9 for RT8-1).
//!
//! Curation rules: app-code surface only — engine/test types
//! (`UiTree`, `Driver`, `create_root`, canvases) stay behind explicit
//! imports; `render::Style` is deliberately ABSENT (two `Style` types
//! one glob apart was the top newcomer trap — layout's is here as
//! [`LayoutStyle`], paint styles use the full `render::Style` path
//! inside draw closures).

pub use crate::base::{Point, Rect, Rgba, Size};

pub use crate::reactive::{
    batch, bounded_source, channel_source, interval, latest_source, untrack, IngestStats,
    IntervalHandle, Memo, OverflowPolicy, Scope, Signal, SourceSender, WakeHandle,
};

pub use crate::layout::{
    Align, Dimension, Direction, Display, Edges, Inset, Justify, LayoutStyle, Overflow, Track,
};

pub use crate::ui::{
    dyn_view, dyn_view_scoped, text, Callback, Element, Key, KeyChord, Mods, PointerShape, Role,
    View,
};

pub use crate::render::Surface;

pub use crate::theme::{Theme, TokenId, TokenSet};

// Interactive widgets (RT8-1: every real app's first import line) +
// the display set DESIGN ships.
pub use crate::widgets::{
    Badge, Bitmap, Block, BorderKind, Button, Checkbox, Grid, Image, List, ListContext, Logo,
    Progress, RadioGroup, Scroll, Separator, SessionCard, Spinner, Table, Tabs, TextInput,
    Viewport3D,
};

pub use crate::app::{
    current_theme, set_theme, set_theme_by_id, use_startup_notices, use_theme, use_viewport, App,
    CommandPalette, ContextMenu, ContextMenuItem, KeymapHelp, Modal, Quitter, RunConfig, Toast,
};

pub use crate::anim::{Easing, Timeline, Transition, Tween};

pub use crate::app::anchored::{DismissReason, Popup, TipContent, Tooltip};
pub use crate::app::select::{Combobox, MultiSelect, Select, SelectOption};
pub use crate::app::selection::{copy_to_clipboard, mouse_capture, selection};
pub use crate::{
    app::anchored::{AnchoredPanel, Completion, CompletionCandidate},
    widgets::{TextArea, TextAreaState},
};

// Live-capability view (0295/0685) + the select programmatic-open
// handle (0296) — appended with their wave.
pub use crate::app::select::SelectHandle;
pub use crate::app::{current_caps, use_caps};

// Key state + push-to-talk + level meters (wave 3: games/0700,
// media-av/0610 + 0620) — appended with their wave.
pub use crate::app::{
    hold_gesture_label, use_key_state, CaptureState, KeyFidelity, KeyState, PttMode, PushToTalk,
    StopReason,
};
pub use crate::widgets::{AudioScope, Meter};

// Markdown reader surface (wave 3: app-widgets 0142/0144/0146/0148) —
// appended with its wave: the document view + its outline/search
// currencies (`md::outline`/`parse_doc` stay behind `render::md`).
pub use crate::widgets::{MarkdownView, MdSearchMatch, OutlineEntry};

// Connection lifecycle + jittered reconnect (live-data 0040) —
// appended with its wave.
pub use crate::reactive::{connection, Backoff, ConnState, Connection, ConnectionEvents};

// Full-redraw verb + focus-regain repaint opt-in (first-app/0299) —
// appended with its wave.
pub use crate::app::{request_full_redraw, set_redraw_on_focus_gained};

// File-attachment surfaces (first-app/0273) — appended with their
// wave: the paste intercept's action + the filesystem picker family
// (the classifier stays behind `input::paste::classify` — input is an
// explicit-import module by curation).
pub use crate::widgets::{FileEntry, FilePicker, FileSource, PasteAction, StdFileSource};

// Completion trigger-position policy + anchored-panel placement bias
// (first-app/0292 + 0294) — appended with their wave.
pub use crate::app::anchored::{PanelPlacement, TriggerPosition};

// The modal decision gate (wave 5: app-kits/0515) — appended with its
// wave.
pub use crate::app::{
    ChoiceAnswer, ChoiceOption, ChoiceOutcome, ChoicePrompt, ChoicePromptHandle, ChoiceQuestion,
    ChoiceSequence, ChoiceSequenceOutcome,
};

// The fold/unfold card (wave 7: first-app/0260 + field-agora/0850) —
// appended with its wave.
pub use crate::widgets::Disclosure;

// The global drawer system (wave 8: app-kits/0585) — appended with its
// wave. `DRAWER_Z` stays behind `app::` like the other z-band
// constants.
pub use crate::app::{
    Drawer, DrawerCloseReason, DrawerEdge, DrawerFocus, DrawerHandle, DrawerSize,
};

// The page-level tab host (wave 8: app-kits/0545) — appended with its
// wave.
pub use crate::widgets::PageHost;

// The sub-cell vector canvas (extensions wave: 0420) — appended with
// its wave. Fill helpers + glyph tables stay behind `canvas::` (the
// grid type is the app-code surface; vocabularies are explicit
// imports, like the render paint types).
pub use crate::canvas::{DotCanvas, DotMode};

// Screenshots (control-plane/0370) — appended with its wave: the
// component-reachable capture verb + the capture value its callback
// receives (`ShotCell` and the exporters stay behind `render::`).
pub use crate::app::request_screenshot;
pub use crate::render::Screenshot;

// Theme modes + the theme switcher (app-kits/0595) — appended with
// their wave: the closed polarity vocabulary, the mode-grouped
// listing, the one-click mode flip, and the drop-in chrome control.
pub use crate::app::{toggle_mode, ThemeSwitcher};
pub use crate::theme::{themes_by_mode, ThemeMode};

// Reasoning controls (app-kits/1250) — appended with their wave: the
// three-state effort picker + the shared footer label grammar, and the
// streaming thinking-text fold.
pub use crate::app::{
    reasoning_label, reasoning_label_glyph, LockState, ReasoningFacts, ReasoningSelect,
    REASONING_AUTO, REASONING_LADDER,
};
pub use crate::widgets::{ThinkingFold, ThinkingFoldState};

// App chrome (app-kits 1260 + app-widgets 0187) — appended with their
// wave: the named-slot status/header bar and the semantic hit-target
// id its items (and any draw closure) tag spans with.
pub use crate::ui::ActionId;
pub use crate::widgets::{BarFit, BarItem, Slot, StatusBar};

// The virtualized hierarchy (app-kits 0570) — appended with its wave:
// keyed nodes, lazy children, flatten-to-list rendering.
pub use crate::widgets::{Tree, TreeNode, TreeState};

pub use crate::widgets::{ChatMessage, ChatPanel, ChatRole, ChatTranscript};

// Typed toasts + panel chrome (design-polish wave: `Toast::info/ok/
// warn/error` speak `Tone`, `Block::footer` takes a `TitleAlign`) —
// appended with its wave.
pub use crate::widgets::{TitleAlign, Tone};

// Docked resizable splits (app-kits 0580, the SplitPane half) —
// appended with its wave.
pub use crate::widgets::SplitPane;

pub use crate::widgets::FramePlayer;
#[cfg(feature = "avatar")]
pub use crate::widgets::{
    avatar_ready_styles, Avatar, AvatarGaze, AvatarPointer, AvatarPose, AvatarStyle,
    AVATAR_DEFAULT_STYLE, AVATAR_TINT_BELOW,
};
