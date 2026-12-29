//! Block: the bordered panel primitive — a box with optional title,
//! optional surface fill, a focus ring, and an opt-in close affordance.
//!
//! ```ignore
//! use abstracttui::widgets::{Block, BorderKind, TitleAlign};
//! let t = theme.tokens;
//! let panel = Block::new()
//!     .border(BorderKind::Rounded)
//!     .title("Sessions")
//!     .title_align(TitleAlign::Left)
//!     .footer("enter open · d delete") // key hints on the bottom stroke
//!     .fill(t.surface)
//!     .focused(is_focused)
//!     .on_close(move || open.set(false)) // ✕ on the title row (opt-in)
//!     .child(body_view)
//!     .element(&t)
//!     .build();
//! ```
//!
//! Tokens: border strokes use `border` (or `border_focus` when
//! `.focused(true)` — the focus ring rule), the title and footer use
//! `text_muted` (focused: `text`), fill is caller-chosen (pass `t.surface`
//! for a panel, omit to keep the underlying ground). Colors resolve at
//! view build — the draw closure captures plain `Rgba` (damage contract
//! §5).
//!
//! ## The close affordance (`on_close`)
//!
//! Opt-in per panel — whether a panel can be closed is the APP's
//! decision. A muted `✕` rides the title row's right end (inside the
//! border corner); hover tints it `error` (a consequence-bearing
//! action, the diff-vocabulary precedent), press adds BOLD. Activation
//! is MOUSE-ONLY and follows the Button convention: press + release
//! with the release still inside the run — never fire-on-down. The
//! affordance is deliberately NOT focusable (a focusable ✕ steals a
//! panel's first-focus from its content — the drawer 0.2.12 lesson);
//! keyboard close stays app-side, wired to whatever key the app means.
//!
//! Truncation order is pinned: the TITLE yields before the ✕ (a close
//! affordance you can't see can't free the space you want back), and
//! at 1–2 total columns the ✕ yields too — nothing paints on or
//! outside the frame. Borderless closable blocks float the ✕ over the
//! top-right content cells (they reserved no chrome row; the app
//! chose both).
//!
//! `on_close` may synchronously remove the panel (dispose the block's
//! scope): all widget bookkeeping lands before the callback runs (the
//! 0297 disposal law).
//!
//! ## Stroke actions (`title_action` / `footer_action`)
//!
//! Interactive ` label ` runs riding the strokes — panel-level
//! controls (`.footer_action("⚙ settings", "settings")`) that click
//! and, with [`Block::focusable`], key exactly like StatusBar items;
//! the block's [`Block::on_action`] receives the ids. Narrow strokes
//! drop whole runs (later-declared first) and the title/footer text
//! yields to the runs that stay.
//!
//! OWNER: DESIGN.

use std::cell::Cell;
use std::rc::Rc;

use crate::base::{Point, Rect, Rgba};
use crate::layout::{Edges, Style as LayoutStyle};
use crate::theme::TokenSet;
use crate::ui::{Canvas, Element, View};

// Stroke actions — builders, layout planner, and span painter for the
// interactive runs riding the strokes (shipped sibling; see its module
// docs for the full contract).
#[path = "block_actions.rs"]
mod actions;
// The close affordance's geometry + interactive overlay — private
// shipped sibling (file-size discipline, the feed_typeset.rs pattern).
#[path = "block_close.rs"]
mod close;
#[cfg(test)]
use close::CLOSE_GLYPH;
use close::{close_child, close_run, close_text, panel_rect};

/// Border glyph families. `None` keeps layout parity (no padding) with
/// zero strokes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BorderKind {
    Plain,
    Rounded,
    Double,
    Heavy,
    /// Light triple-dash strokes with plain corners — a quieter frame
    /// for secondary panels (drafts, previews, drop zones).
    Dashed,
    None,
}

impl BorderKind {
    /// `[top-left, top, top-right, left, right, bottom-left, bottom,
    /// bottom-right]`
    fn glyphs(self) -> Option<[char; 8]> {
        match self {
            BorderKind::Plain => Some(['┌', '─', '┐', '│', '│', '└', '─', '┘']),
            BorderKind::Rounded => Some(['╭', '─', '╮', '│', '│', '╰', '─', '╯']),
            BorderKind::Double => Some(['╔', '═', '╗', '║', '║', '╚', '═', '╝']),
            BorderKind::Heavy => Some(['┏', '━', '┓', '┃', '┃', '┗', '━', '┛']),
            BorderKind::Dashed => Some(['┌', '┄', '┐', '┆', '┆', '└', '┄', '┘']),
            BorderKind::None => None,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TitleAlign {
    Left,
    Center,
    Right,
}

/// The panel container: an optional border (plain/rounded/double/heavy/
/// dashed) with an optional title and bottom-stroke
/// [`footer`](Block::footer), a ground fill, a cell-space drop shadow,
/// the focus ring (`border_focus` ink when [`focused`](Block::focused)),
/// and an opt-in close affordance ([`on_close`](Block::on_close)).
///
/// Blocks are how an app builds its chrome — cards, panes, sidebars:
/// children lay out inside the border box. Stateless: build with
/// `.element(&tokens)` (or `.view(cx)` for theme-from-context). See the
/// [module docs](crate::widgets::block).
pub struct Block {
    border: BorderKind,
    focused_border: Option<BorderKind>,
    title: Option<String>,
    title_align: TitleAlign,
    footer: Option<String>,
    footer_align: TitleAlign,
    focused: bool,
    focus_within: Option<crate::reactive::Signal<bool>>,
    click_to_focus: bool,
    fill: Option<Rgba>,
    shadow: Option<Rgba>,
    layout: LayoutStyle,
    children: Vec<View>,
    on_close: Option<Box<dyn FnMut()>>,
    title_actions: Vec<actions::StrokeAction>,
    footer_actions: Vec<actions::StrokeAction>,
    on_action: Option<actions::ActionHandler>,
    focusable: bool,
}

impl Block {
    pub fn new() -> Block {
        Block {
            border: BorderKind::Plain,
            focused_border: None,
            title: None,
            title_align: TitleAlign::Left,
            footer: None,
            footer_align: TitleAlign::Right,
            focused: false,
            focus_within: None,
            click_to_focus: false,
            fill: None,
            shadow: None,
            layout: LayoutStyle::default(),
            children: Vec::new(),
            on_close: None,
            title_actions: Vec::new(),
            footer_actions: Vec::new(),
            on_action: None,
            focusable: false,
        }
    }

    pub fn border(mut self, kind: BorderKind) -> Block {
        self.border = kind;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Block {
        self.title = Some(title.into());
        self
    }

    pub fn title_align(mut self, align: TitleAlign) -> Block {
        self.title_align = align;
        self
    }

    /// Footer text riding the BOTTOM stroke — the conventional home for
    /// key hints (`"j/k move · enter open"`) and state lines. Same ink
    /// rules as the title (`text_muted`, `text` when focused), padded
    /// one cell each side, truncated to the stroke. Needs a border and
    /// at least two rows; a borderless or one-row block shows no footer.
    pub fn footer(mut self, footer: impl Into<String>) -> Block {
        self.footer = Some(footer.into());
        self
    }

    /// Footer placement on the bottom stroke (default: `Right`, the
    /// conventional corner for key hints; titles default `Left`).
    pub fn footer_align(mut self, align: TitleAlign) -> Block {
        self.footer_align = align;
        self
    }

    /// Focused blocks draw their border in `border_focus` — the engine's
    /// focus ring convention.
    pub fn focused(mut self, focused: bool) -> Block {
        self.focused = focused;
        self
    }

    /// Border family to wear while focused — pair the ring's COLOR
    /// change with a WEIGHT change (`Plain` at rest, `Heavy` focused
    /// reads from across the room). Applies under `.focused(true)` and
    /// under a live [`focus_within_signal`](Block::focus_within_signal).
    /// Pick two framed kinds: the content inset is reserved once for
    /// whichever family draws strokes, so children never shift when
    /// focus arrives.
    pub fn focused_border(mut self, kind: BorderKind) -> Block {
        self.focused_border = Some(kind);
        self
    }

    /// LIVE focus ring: the engine keeps `sig` true while focus is
    /// anywhere inside this block (the tree's focus-within binding,
    /// attached to the block's root element), and the chrome repaints
    /// through damage — no `dyn_view`, no remount, the focused widget
    /// is never disturbed. The whole selected-pane idiom is:
    ///
    /// ```ignore
    /// let sel = cx.signal(false); // read it elsewhere if you like
    /// Block::new()
    ///     .title("nav")
    ///     .focus_within_signal(sel)
    ///     .focused_border(BorderKind::Heavy) // optional weight change
    ///     .child(list)
    ///     .view(cx)
    /// ```
    ///
    /// Tab/clicks/spatial `focus_next_in` all keep it truthful, and a
    /// `Dyn` rebuild that drops focus clears it. `.focused(true)` still
    /// forces the ring on regardless of the signal.
    pub fn focus_within_signal(mut self, sig: crate::reactive::Signal<bool>) -> Block {
        self.focus_within = Some(sig);
        self
    }

    /// Window-manager CLICK-TO-FOCUS for the pane
    /// ([`Element::click_to_focus`]): a press anywhere in the block —
    /// padding, gaps, the border, the title — moves focus into it (its
    /// last-focused widget under `Element::focus_memory`, else its
    /// first focusable), so selecting a pane never requires aiming at
    /// a control. A press directly on a focusable widget still focuses
    /// that widget. Pairs naturally with
    /// [`focus_within_signal`](Block::focus_within_signal): click a
    /// pane, its ring lights.
    pub fn click_to_focus(mut self) -> Block {
        self.click_to_focus = true;
        self
    }

    /// Paint the interior with this ground (pass a surface token). Omit to
    /// keep whatever is beneath.
    pub fn fill(mut self, ground: Rgba) -> Block {
        self.fill = Some(ground);
        self
    }

    /// Elevation: a half-cell drop shadow hugging the right + bottom edges
    /// (`▌`/`▀`/`▛` ink over a transparent background, so the panel visually
    /// lifts without erasing what sits beneath the other half of each cell).
    /// Pass the theme's `shadow_ground` token — pre-composited at theme
    /// build, so the widget never does color math (RT1-9b). The panel's
    /// chrome shrinks by one cell each way to make room; cost is a one-time
    /// paint, not a per-frame effect.
    pub fn shadow(mut self, ground: Rgba) -> Block {
        self.shadow = Some(ground);
        self
    }

    /// Layout style for the element (size, grow, margin…). Padding is
    /// overridden to 1 when a border is drawn so children never overlap
    /// the strokes.
    pub fn layout(mut self, style: LayoutStyle) -> Block {
        self.layout = style;
        self
    }

    pub fn child(mut self, view: impl Into<View>) -> Block {
        self.children.push(view.into());
        self
    }

    /// Opt into the close affordance: a `✕` at the title row's right
    /// end, MOUSE-ONLY (press + release inside — the Button convention),
    /// never focusable. `f` runs when the user clicks it — removing the
    /// panel from the app's layout inside `f` is the normal body (the
    /// widget's own bookkeeping lands first, so disposing the block's
    /// scope synchronously is safe — the 0297 disposal law). Keyboard
    /// close stays app-side. See the [module docs](crate::widgets::block)
    /// for the truncation order and visuals.
    pub fn on_close(mut self, f: impl FnMut() + 'static) -> Block {
        self.on_close = Some(Box::new(f));
        self
    }

    /// Resolve tokens and build the element. Returned as [`Element`] so
    /// callers can still attach handlers/shortcuts before `.build()`.
    /// Canonical one-call build (RT8-3 uniformity): same shape as the
    /// interactive widgets — tokens resolve from the app's theme
    /// context, the finished `View` comes back. `element(&tokens)`
    /// remains the explicit-theming door.
    pub fn view(self, cx: crate::reactive::Scope) -> crate::ui::View {
        let t = crate::widgets::theme_tokens(cx);
        self.element(&t).build()
    }

    pub fn element(self, t: &TokenSet) -> Element {
        // BOTH ring states resolve NOW like every Block color (§5); the
        // draw closure picks between captured values, it never computes
        // color. `focused` forces hot; a `focus_within` binding is
        // peeked untracked at paint (the focus transition damages this
        // rect, which is what triggers the repaint).
        let stroke_rest = t.border;
        let stroke_hot = t.border_focus;
        let title_rest = t.text_muted;
        let title_hot = t.text;
        // Close inks: muted at rest, `error` hot — a consequence-bearing
        // action, not a neutral accent one (the diff-vocabulary
        // precedent).
        let close_muted = t.text_muted;
        let close_hot = t.error;
        let border_rest = self.border;
        let border_hot = self.focused_border.unwrap_or(self.border);
        let focused_static = self.focused;
        let fw = self.focus_within;
        let title = self.title;
        // The close child's a11y label wants the title too; clone before
        // the draw closure takes ownership below.
        let access_title = if self.on_close.is_some() {
            title.clone()
        } else {
            None
        };
        let align = self.title_align;
        let footer = self.footer;
        let footer_align = self.footer_align;
        let fill = self.fill;
        let shadow = self.shadow;
        // Chrome reserves the inset once for whichever ring state draws
        // strokes — children never shift when focus arrives.
        let bordered = border_rest.glyphs().is_some() || border_hot.glyphs().is_some();
        let closable = self.on_close.is_some();
        // Geometry probe (closable blocks only): the root draw publishes
        // the PANEL rect every paint, and the close child does ALL its
        // hit/paint math against it — one geometry owner, so the ✕ the
        // frame shows and the ✕ the mouse hits can never disagree. Zero
        // until the first paint: clicks before anything is visible are
        // honestly inert.
        let geom: Option<Rc<Cell<Rect>>> = closable.then(|| Rc::new(Cell::new(Rect::ZERO)));

        // Chrome insets ride a PROTECTED padding floor, not the plain
        // style: a caller's later `.style(grow)` on the returned Element
        // then sizes the panel WITHOUT dropping content onto the border
        // (RT8-7 — the worst first-use trap of the cycle-8 review).
        let mut chrome = Edges::ZERO;
        if bordered {
            chrome = Edges::all(1);
        }
        if shadow.is_some() {
            // The strip takes the last column/row; children stay inside
            // the lifted panel.
            chrome.right += 1;
            chrome.bottom += 1;
        }
        let layout = self.layout;
        let tacts = self.title_actions;
        let facts = self.footer_actions;

        let geom_probe = geom.clone();
        let mut el =
            Element::new()
                .style(layout)
                .padding_floor(chrome)
                .draw(move |canvas, rect| {
                    let panel = panel_rect(rect, shadow.is_some());
                    if let Some(g) = &geom_probe {
                        // Published BEFORE the degenerate-rect guard (and on
                        // culled paints — `probe_when_culled` below), so a
                        // crushed block retracts its ✕ the same frame it
                        // collapses.
                        g.set(panel);
                    }
                    if rect.w <= 0 || rect.h <= 0 {
                        return;
                    }
                    if let Some(ground) = shadow {
                        // Half-block ink over a transparent bg: the shadow is
                        // half a cell thick and hugs the panel edge, while the
                        // uncovered half of each cell keeps what's beneath. A
                        // full-cell strip reads as a second border, not depth.
                        let right = rect.right() - 1;
                        let bottom = rect.bottom() - 1;
                        for y in (rect.y + 1)..bottom {
                            canvas.put(Point::new(right, y), '▌', ground, Rgba::TRANSPARENT);
                        }
                        for x in (rect.x + 1)..right {
                            canvas.put(Point::new(x, bottom), '▀', ground, Rgba::TRANSPARENT);
                        }
                        // Top-left quadrant squares the corner: both runs
                        // terminate flush at the same half-cell edge.
                        canvas.put(Point::new(right, bottom), '▘', ground, Rgba::TRANSPARENT);
                    }
                    // Ring state at THIS paint: the static flag, or a
                    // live focus-within binding peeked untracked (draw
                    // purity allows peeks; the transition already
                    // damaged this rect).
                    let hot =
                        focused_static || fw.is_some_and(|s| s.is_alive() && s.get_untracked());
                    let border = if hot { border_hot } else { border_rest };
                    let stroke = if hot { stroke_hot } else { stroke_rest };
                    let title_fg = if hot { title_hot } else { title_rest };
                    let close = if closable {
                        close_run(panel, bordered).map(|run| (run, close_muted))
                    } else {
                        None
                    };
                    // Stroke actions plan BEFORE the frame paints: the
                    // title/footer text truncates to the leftmost kept
                    // run (text yields first — the pinned order).
                    let (x1, y1) = (panel.right() - 1, panel.bottom() - 1);
                    let framed = border.glyphs().is_some();
                    let title_anchor = close.map(|(run, _)| run.x).unwrap_or(x1);
                    let (tkeep, tstart) = if framed && !tacts.is_empty() {
                        actions::plan(&tacts, panel, title_anchor)
                    } else {
                        (0, title_anchor)
                    };
                    let (fkeep, fstart) = if framed && panel.h > 1 && !facts.is_empty() {
                        actions::plan(&facts, panel, x1)
                    } else {
                        (0, x1)
                    };
                    draw_block(
                        canvas,
                        panel,
                        border,
                        stroke,
                        fill,
                        title.as_deref(),
                        title_fg,
                        align,
                        tstart,
                        footer.as_deref().map(|f| (f, footer_align)),
                        fstart,
                        close,
                    );
                    // The runs record + paint over the strokes last.
                    let bg = fill.unwrap_or(Rgba::TRANSPARENT);
                    if tkeep > 0 {
                        actions::paint(canvas, &tacts, tkeep, tstart, panel.y, title_fg, bg);
                    }
                    if fkeep > 0 {
                        actions::paint(canvas, &facts, fkeep, fstart, y1, title_fg, bg);
                    }
                });
        if let Some(sig) = fw {
            // The engine keeps the binding truthful (set_focus path
            // diff + the unmount sweep); the block only wears it.
            el = el.focus_within_signal(sig);
        }
        if self.click_to_focus {
            el = el.click_to_focus();
        }
        if let Some(f) = self.on_action {
            el = el.on_action(f);
        }
        if self.focusable {
            el = el.focusable();
        }
        if closable {
            // Zero-area paints are normally skipped (the fusion rule);
            // the geometry probe must keep publishing through them.
            el = el.probe_when_culled();
        }
        for child in self.children {
            el = el.child(child);
        }
        if let (Some(geom), Some(on_close)) = (geom, self.on_close) {
            el = el.child(close_child(
                geom,
                bordered,
                access_title,
                close_hot,
                on_close,
            ));
        }
        el
    }
}

impl Default for Block {
    fn default() -> Self {
        Block::new()
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_block(
    canvas: &mut dyn Canvas,
    rect: Rect,
    border: BorderKind,
    stroke: Rgba,
    fill: Option<Rgba>,
    title: Option<&str>,
    title_fg: Rgba,
    align: TitleAlign,
    title_end: i32,
    footer: Option<(&str, TitleAlign)>,
    footer_end: i32,
    close: Option<(Rect, Rgba)>,
) {
    if rect.w <= 0 || rect.h <= 0 {
        return;
    }
    if let Some(ground) = fill {
        canvas.fill(rect, ' ', ground, ground);
    }
    let keep = Rgba::TRANSPARENT; // alpha-0 bg: keep what's beneath
    let bg = fill.unwrap_or(keep);
    let Some([tl, top, tr, left, right, bl, bottom, br]) = border.glyphs() else {
        // Borderless: no strokes, no title — but the close affordance
        // still paints (floating over the top-right content cells; the
        // app opted into both).
        if let Some((run, ink)) = close {
            canvas.print(Point::new(run.x, run.y), close_text(run.w), ink, bg);
        }
        return;
    };
    let (x0, y0) = (rect.x, rect.y);
    let (x1, y1) = (rect.right() - 1, rect.bottom() - 1);

    for x in (x0 + 1)..x1 {
        canvas.put(Point::new(x, y0), top, stroke, bg);
        canvas.put(Point::new(x, y1), bottom, stroke, bg);
    }
    for y in (y0 + 1)..y1 {
        canvas.put(Point::new(x0, y), left, stroke, bg);
        canvas.put(Point::new(x1, y), right, stroke, bg);
    }
    canvas.put(Point::new(x0, y0), tl, stroke, bg);
    canvas.put(Point::new(x1, y0), tr, stroke, bg);
    if rect.h > 1 {
        canvas.put(Point::new(x0, y1), bl, stroke, bg);
        canvas.put(Point::new(x1, y1), br, stroke, bg);
    }

    // The close run paints over the top stroke, at rest in its muted ink
    // (the hot restyle is the close child's — same geometry, one owner).
    if let Some((run, ink)) = close {
        canvas.print(Point::new(run.x, run.y), close_text(run.w), ink, bg);
    }

    // Title rides the top stroke, padded, truncated to `title_end`
    // (exclusive) — the leftmost stroke-action run, else the close run,
    // else the corner. The TEXT yields first (pinned order).
    if let Some(title) = title {
        actions::stroke_text(canvas, rect, y0, title_end, title, title_fg, align, bg);
    }
    // Footer rides the bottom stroke by the same rules (footer actions
    // stand in for the close run there); a one-row frame has no bottom
    // stroke to ride.
    if rect.h > 1 {
        if let Some((footer, falign)) = footer {
            actions::stroke_text(canvas, rect, y1, footer_end, footer, title_fg, falign, bg);
        }
    }
}

#[cfg(test)]
#[path = "block_tests.rs"]
mod tests;
