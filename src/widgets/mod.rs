//! Widget library built on `ui` + `layout` + `theme`: visual widgets are
//! DESIGN-owned (block, separator, badge, progress, spinner, logo);
//! behavior-heavy widgets (input, list, table, scroll) are REACT-owned and
//! land in later cycles. Every widget is themable via design tokens and
//! composable like any user component (widgets have no private engine
//! privileges — the proof the component model is enough).
//!
//! ## The token rule (RT1-9b, executable)
//!
//! Widgets consume [`crate::theme::TokenSet`] values resolved at view-build
//! time into plain `Rgba` captured by draw closures (damage contract §5).
//! NO hex literals, NO color arithmetic in widget code — derived shades
//! come from `theme::derive` at theme-build time or not at all. The
//! `no_color_arithmetic_in_widgets` test below enforces both rules over
//! this directory's sources.
//!
//! File ownership header convention: each widget file names its owner.

pub mod animated_image;
pub mod audio_scope;
#[cfg(feature = "avatar")]
pub mod avatar;
pub mod badge;
pub mod block;
pub mod button;
pub mod chart;
pub mod chat;
pub mod checkbox;
pub mod code;
pub mod content_selection;
pub mod disclosure;
pub mod drawer_dock;
pub(crate) mod edit_keys;
pub mod feed;
pub mod file_picker;
pub mod frame_player;
pub mod grid;
pub mod image;
pub mod input;
pub mod list;
pub mod logo;
pub mod markdown;
pub mod mention;
pub mod meter;
pub mod page_host;
pub mod progress;
pub mod radio;
pub mod richtext;
pub mod row_select;
pub mod scroll;
/// The shared scroll-strip seam (geometry, hit test, inverse,
/// paint) behind `Scroll`, `List`, `Table` and `FilePicker`.
mod scrollbar;
pub mod separator;
pub mod session_card;
pub mod spinner;
pub mod split_pane;
pub mod status_bar;
pub mod table;
pub mod tabs;
pub mod textarea;
pub mod thinking_fold;
pub mod tree;
pub mod viewport3d;

/// Re-exported beside [`Image`] (RT8-4): the pixel type
/// `Image::from_bitmap` wants (wrapped in `Arc`) without hunting
/// through `gfx`.
pub use crate::gfx::Bitmap;
pub use animated_image::AnimatedImage;
#[cfg(feature = "avatar")]
pub use avatar::{
    avatar_ready_styles, Avatar, AvatarGaze, AvatarPointer, AvatarPose, AvatarStyle,
    AVATAR_DEFAULT_STYLE, AVATAR_TINT_BELOW,
};
pub use badge::{Badge, Tone};
pub use block::{Block, BorderKind, TitleAlign};
pub use button::{Button, ButtonStyle};
pub use chart::{BarChart, LineChart, Sparkline};
pub use checkbox::Checkbox;
pub use code::{code_token_color, CodeView};
pub use content_selection::{
    ContentContext, ContentHit, ContentKind, ContentSelection, SelectedContent,
};
pub use feed::{CustomBlock, Feed, FeedBlock, FeedItem, FeedState};
pub use frame_player::FramePlayer;
pub use grid::Grid;
pub use image::{Image, ImageAlign, ImageFit};
pub use input::TextInput;
pub use list::{List, ListContext};
pub use logo::Logo;
pub use markdown::{FenceBlock, MarkdownView, MdRuleInk, MdRuleStyle, MdRuleWidth};
pub use progress::Progress;
pub use radio::RadioGroup;
pub use richtext::RichTextView;
pub use row_select::RowSelect;
pub use scroll::Scroll;
pub use separator::Separator;
pub use session_card::SessionCard;
pub use spinner::{Spinner, SpinnerKind};
pub use table::{ColWidth, Column, Table};
pub use tabs::{TabStyle, Tabs};
pub use textarea::{SubmitPolicy, TextArea, TextAreaState};
pub use viewport3d::Viewport3D;
// Appended (0140 diff slice): the diff twin of `code_token_color`.
pub use code::diff_token_color;
// Appended (wave 13 data slice): the structured-data sibling.
pub use code::data_token_color;
// Appended (0104): the Signal<Vec<T>> -> keyed-feed diffing bridge.
pub use feed::SyncSpec;
// Appended (0190): the chart history ring + its reactive handle.
pub use chart::{TimeSeries, TimeSeriesState};
// Appended (wave 3, media-av/0620): live level rendering.
pub use audio_scope::AudioScope;
pub use meter::Meter;
// Appended (wave 3, reader enablers 0146/0148): outline entries with
// typeset rows + search matches for the markdown reader surface.
pub use markdown::{MdSearchMatch, OutlineEntry};
// Appended (wave 7, first-app 0260 + field-agora 0850): the
// fold/unfold card.
pub use disclosure::Disclosure;
pub use drawer_dock::DrawerDock;
// Appended (wave 8, app-kits 0545): the page-level tab host.
pub use page_host::PageHost;
// Appended (first-app 0273, the attachments wave): the paste
// intercept's action vocabulary + the filesystem picker family.
pub use file_picker::{FileEntry, FilePicker, FileSource, StdFileSource};
pub use input::PasteAction;
// Appended (app-kits 1250, the reasoning wave): the streaming
// thinking-text fold.
pub use thinking_fold::{ThinkingFold, ThinkingFoldState};
// Appended (app-kits 1260, the chrome wave): the named-slot status bar.
pub use status_bar::{BarFit, BarItem, Slot, StatusBar};
// Appended (app-kits 0570): the virtualized hierarchy with keyed nodes
// + lazy children.
pub use tree::{Tree, TreeNode, TreeState};

/// Shared callback-slot shape for interactive widgets: the builder's
/// `Option<Box<dyn FnMut(..)>>` moved behind `Rc<RefCell<..>>` so
/// multiple handlers (key + mouse) can fire the same app callback.
/// One alias, one clippy-visible name (RT4-2 hygiene).
///
/// ## The held-borrow contract (wave-12 reentrancy audit)
///
/// Widgets invoke these slots with the `RefCell` borrow HELD across
/// the user callback (`if let Some(f) = slot.borrow_mut().as_mut()`).
/// That is safe under two engine facts, and only under them:
///
/// 1. Slots are fired from EVENT DISPATCH only — no public verb or
///    handle re-invokes a widget's slot synchronously (the two that
///    ever could, Drawer `on_close` and GraphView press, already use
///    take-call-restore at their seams).
/// 2. `UiTree::dispatch` runs inside `reactive::batch` (RT1-3), so a
///    callback's signal writes — including writes to the widget's own
///    controlled signal — flush effects (Dyn rebuild/disposal,
///    relayout) only after routing ends and every borrow is dropped.
///    In-callback `Scope::dispose` (the 0297 law) is also safe: the
///    teardown seams it can reach (`Popup::end`, drawer `finish`)
///    take their callbacks out before calling, and disposal never
///    re-enters a widget slot.
///
/// If either fact changes — a callback-firing verb, synchronous
/// effect flush in dispatch — convert the sites to take-call-restore
/// (`extensions/graph` `fire_press` is the reference idiom). Pinned by
/// `callback_reentrancy_*` tests in list/select tests.
pub(crate) type SharedCallback<Arg> = std::rc::Rc<std::cell::RefCell<Option<Box<dyn FnMut(Arg)>>>>;

/// A widget-level link-activation callback: the `on_link` builders'
/// stored shape (backlog 0165). Fired with the span's URI on a left
/// press; see [`Element::on_link`](crate::ui::Element::on_link).
pub(crate) type LinkFn = Box<dyn FnMut(&str)>;

/// Resolve the ACTIVE theme's tokens for `Widget::view(cx)` — reads the
/// theme signal the app provided as reactive CONTEXT (`App::mount`), so
/// no upward `app` import exists here (layer map holds). The read is
/// TRACKED: a widget built inside a `dyn_view` re-renders on theme
/// switch for free. Outside an app (bare `UiTree` tests), the default
/// theme applies.
pub(crate) fn theme_tokens(cx: crate::reactive::Scope) -> crate::theme::TokenSet {
    match cx.use_context::<crate::reactive::Signal<&'static crate::theme::Theme>>() {
        Some(sig) => sig.get().tokens,
        None => crate::theme::default_theme().tokens,
    }
}

/// Interactive-widget test scaffolding (REACT): real tree + real dispatch.
#[cfg(test)]
pub(crate) mod itest_util;

#[cfg(test)]
pub(crate) mod test_util {
    use crate::base::{Rect, Size};
    use crate::ui::{BufferCanvas, Element};

    /// Render a widget's own draw closure into a fresh canvas. Widgets
    /// build Elements whose paint lives in the draw closure; running it
    /// directly keeps widget tests independent of layout/reactivity.
    pub fn draw_into(mut el: Element, size: Size) -> BufferCanvas {
        let mut canvas = BufferCanvas::new(size);
        let rect = Rect::from_size(size);
        let mut draw = el.draw.take().expect("widget must have a draw closure");
        draw(&mut canvas, rect);
        canvas
    }

    /// Row text helper mirroring BufferCanvas::row_text for readability.
    pub fn row(canvas: &BufferCanvas, y: i32) -> String {
        canvas.row_text(y)
    }
}

#[cfg(test)]
mod lint_tests {
    /// RT1-9b made executable: widget sources carry no hex color literals
    /// and no raw color arithmetic. Tokens in, resolved Rgba captured,
    /// nothing invented. (`include_str!` pins the exact shipped sources —
    /// every `pub mod` file must be listed, which the membership check
    /// below enforces against the module declarations above; private
    /// SHIPPED siblings — `feed_typeset.rs`, split for file-size
    /// discipline — join the list by hand, they are widget source too.)
    const SOURCES: [(&str, &str); 63] = [
        ("session_card.rs", include_str!("session_card.rs")),
        ("mod.rs", include_str!("mod.rs")),
        ("status_bar.rs", include_str!("status_bar.rs")),
        ("animated_image.rs", include_str!("animated_image.rs")),
        ("frame_player.rs", include_str!("frame_player.rs")),
        ("avatar.rs", include_str!("avatar.rs")),
        ("audio_scope.rs", include_str!("audio_scope.rs")),
        ("meter.rs", include_str!("meter.rs")),
        ("badge.rs", include_str!("badge.rs")),
        ("block.rs", include_str!("block.rs")),
        // Block's close-affordance sibling (app-kits 0605): widget
        // source too, listed by hand like feed_typeset.rs.
        ("block_close.rs", include_str!("block_close.rs")),
        ("button.rs", include_str!("button.rs")),
        ("chart.rs", include_str!("chart.rs")),
        ("chat.rs", include_str!("chat.rs")),
        // Chat's author-heading sibling (the @entity wave): widget
        // source too, listed by hand like feed_typeset.rs.
        ("chat_author.rs", include_str!("chat_author.rs")),
        ("chart_time.rs", include_str!("chart_time.rs")),
        ("checkbox.rs", include_str!("checkbox.rs")),
        ("code.rs", include_str!("code.rs")),
        ("content_selection.rs", include_str!("content_selection.rs")),
        ("feed_content.rs", include_str!("feed_content.rs")),
        ("markdown_content.rs", include_str!("markdown_content.rs")),
        ("disclosure.rs", include_str!("disclosure.rs")),
        ("drawer_dock.rs", include_str!("drawer_dock.rs")),
        ("feed.rs", include_str!("feed.rs")),
        ("feed_draw.rs", include_str!("feed_draw.rs")),
        ("feed_item.rs", include_str!("feed_item.rs")),
        ("feed_sync.rs", include_str!("feed_sync.rs")),
        ("feed_typeset.rs", include_str!("feed_typeset.rs")),
        ("file_picker.rs", include_str!("file_picker.rs")),
        // FilePicker's private shipped siblings (first-app 0273):
        // widget source too, listed by hand like feed_typeset.rs.
        (
            "file_picker_source.rs",
            include_str!("file_picker_source.rs"),
        ),
        ("file_picker_view.rs", include_str!("file_picker_view.rs")),
        ("grid.rs", include_str!("grid.rs")),
        ("image.rs", include_str!("image.rs")),
        ("input.rs", include_str!("input.rs")),
        // TextInput/TextArea's shared paste-intercept sibling
        // (first-app 0273): widget source, listed by hand.
        ("paste_hook.rs", include_str!("paste_hook.rs")),
        ("list.rs", include_str!("list.rs")),
        ("logo.rs", include_str!("logo.rs")),
        ("markdown.rs", include_str!("markdown.rs")),
        // Markdown's private shipped siblings (reader wave 3): widget
        // source too, listed by hand like feed_typeset.rs.
        ("markdown_doc.rs", include_str!("markdown_doc.rs")),
        ("markdown_image.rs", include_str!("markdown_image.rs")),
        ("markdown_search.rs", include_str!("markdown_search.rs")),
        ("mention.rs", include_str!("mention.rs")),
        // PageHost's private shipped sibling (bar geometry) joins by
        // hand, like feed_typeset.rs.
        ("page_host.rs", include_str!("page_host.rs")),
        ("page_host_bar.rs", include_str!("page_host_bar.rs")),
        ("progress.rs", include_str!("progress.rs")),
        ("radio.rs", include_str!("radio.rs")),
        ("richtext.rs", include_str!("richtext.rs")),
        ("row_select.rs", include_str!("row_select.rs")),
        ("scroll.rs", include_str!("scroll.rs")),
        // The shared scroll-strip seam: private shipped sibling,
        // listed by hand like feed_typeset.rs.
        ("scrollbar.rs", include_str!("scrollbar.rs")),
        ("separator.rs", include_str!("separator.rs")),
        ("spinner.rs", include_str!("spinner.rs")),
        ("split_pane.rs", include_str!("split_pane.rs")),
        ("table.rs", include_str!("table.rs")),
        ("tabs.rs", include_str!("tabs.rs")),
        ("textarea.rs", include_str!("textarea.rs")),
        ("textarea_model.rs", include_str!("textarea_model.rs")),
        // TextArea's mention-chip sibling (the @entity wave), by hand.
        ("textarea_chips.rs", include_str!("textarea_chips.rs")),
        ("thinking_fold.rs", include_str!("thinking_fold.rs")),
        ("tree.rs", include_str!("tree.rs")),
        // Tree's private shipped siblings (model: app-kits 0570; input:
        // the gesture half): widget source too, listed by hand like
        // feed_typeset.rs.
        ("tree_model.rs", include_str!("tree_model.rs")),
        ("tree_input.rs", include_str!("tree_input.rs")),
        ("viewport3d.rs", include_str!("viewport3d.rs")),
    ];

    #[test]
    fn no_color_literals_or_arithmetic_in_widgets() {
        // The forbidden spellings, assembled so this file's own source
        // (included above) never matches its own patterns.
        let hex = "from_".to_string() + "hex(";
        let rgb = "Rgba::".to_string() + "rgb(";
        let new = "Rgba::".to_string() + "new(";
        let lerp = ".le".to_string() + "rp(";
        let over = ".ov".to_string() + "er(";
        let lum = ".lumin".to_string() + "ance(";
        for (name, src) in SOURCES {
            for needle in [&hex, &rgb, &new, &lerp, &over, &lum] {
                assert!(
                    !src.contains(needle.as_str()),
                    "widget source {name} contains forbidden color spelling {needle:?} \
                     — widgets consume tokens only (RT1-9b)"
                );
            }
        }
    }

    #[test]
    fn every_widget_module_is_linted() {
        // Membership, not arithmetic: every `pub mod x;` above must have
        // "x.rs" in SOURCES (a count proxy broke the moment a private
        // shipped sibling joined the list).
        let this = include_str!("mod.rs");
        for line in this.lines() {
            let Some(name) = line
                .trim()
                .strip_prefix("pub mod ")
                .and_then(|rest| rest.strip_suffix(';'))
            else {
                continue;
            };
            let file = format!("{name}.rs");
            assert!(
                SOURCES.iter().any(|(listed, _)| *listed == file),
                "widget module {file} was added without joining the lint list"
            );
        }
    }
}

pub use chat::{ChatMessage, ChatPanel, ChatRole, ChatTranscript};
// Appended (app-kits 0580, the docked-split half): resizable two-pane
// splits with a draggable divider.
pub use split_pane::SplitPane;
// Appended (the @entity wave, 2026-11-08): the turn author on chat rows
// and the structured mention picks a composer submits.
pub use chat::{AuthorAvatar, AuthorKind, ChatAuthor};
pub use mention::{history_notice, ComposerSubmission, Mention, MentionCandidate, MentionKind};
