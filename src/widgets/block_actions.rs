//! Stroke actions — interactive ` label ` runs riding a Block's border
//! strokes, the chrome counterpart of StatusBar items. `#[path]`
//! sibling of block.rs (file-size discipline, the block_close.rs
//! pattern): the builders, the layout planner, and the span painter
//! live here; block.rs wires them into the frame paint.
//!
//! Each run records an action span
//! ([`StyledCanvas::print_action`](crate::ui::StyledCanvas::print_action)),
//! so the ENGINE owns hit geometry and keyboard traversal — the block's
//! [`on_action`](super::Block::on_action) host receives activations by
//! id, exactly as a StatusBar's does. Title actions sit at the top
//! stroke's right end, LEFT of the ✕ close run when one is present
//! (the close keeps the corner); footer actions take the bottom
//! stroke's right end. A narrow stroke drops WHOLE runs,
//! later-declared first — half a control is a lie — and the
//! title/footer TEXT yields to the runs that stay (the pinned order:
//! text first, then actions, the ✕ last). Ink follows the title
//! (`text_muted`, `text` when the ring is hot); the keyboard cursor
//! draws reversed, the engine's convention.

use crate::base::{Point, Rect, Rgba};
use crate::render::Style;
use crate::ui::{ActionId, EventCtx, StyledCanvas};

use super::Block;

pub(super) struct StrokeAction {
    pub label: String,
    pub id: ActionId,
}

/// The boxed host callback the Block struct stores until build.
pub(super) type ActionHandler = Box<dyn FnMut(&mut EventCtx, &ActionId)>;

impl Block {
    /// An interactive ` label ` run riding the TOP stroke at the title
    /// row's right end (left of the ✕ when the block is closable —
    /// the close keeps the corner). Clickable through the engine's
    /// action routing; keyboard-reachable once the block is
    /// [`focusable`](Block::focusable). Declare several and they sit
    /// left-to-right in declaration order; a narrow stroke drops whole
    /// runs, later-declared first, and the title text yields to the
    /// runs that stay. Activations arrive at
    /// [`on_action`](Block::on_action) by `id`.
    pub fn title_action(mut self, label: impl Into<String>, id: impl Into<ActionId>) -> Block {
        self.title_actions.push(StrokeAction {
            label: label.into(),
            id: id.into(),
        });
        self
    }

    /// An interactive run riding the BOTTOM stroke's right end — the
    /// conventional corner for panel-level controls (`"⚙ settings"`,
    /// `"? help"`). Same rules as [`title_action`](Block::title_action);
    /// needs a border and at least two rows, like
    /// [`footer`](Block::footer) text (which yields to the runs).
    pub fn footer_action(mut self, label: impl Into<String>, id: impl Into<ActionId>) -> Block {
        self.footer_actions.push(StrokeAction {
            label: label.into(),
            id: id.into(),
        });
        self
    }

    /// Receive the stroke actions' activations — the block becomes the
    /// action HOST ([`Element::on_action`](crate::ui::Element::on_action)),
    /// so `print_action` spans its children record route here too
    /// unless a closer host claims them first. Mouse: press + release
    /// on the run (the Button convention). Keyboard: pair with
    /// [`focusable`](Block::focusable) — ←/→ walk the runs, Enter or
    /// Space activates.
    pub fn on_action(mut self, f: impl FnMut(&mut EventCtx, &ActionId) + 'static) -> Block {
        self.on_action = Some(Box::new(f));
        self
    }

    /// Join Tab traversal so the stroke actions are keyboard-reachable:
    /// while the block holds focus, ←/→ move the action cursor (drawn
    /// reversed) and Enter/Space activate. Off by default — a block
    /// with no actions has nothing for focus to do.
    pub fn focusable(mut self) -> Block {
        self.focusable = true;
        self
    }
}

/// Which prefix of `actions` fits on the stroke ending at `end_x`
/// (exclusive), one stroke cell between runs, never touching the left
/// corner: returns `(kept, start_x)`; `start_x == end_x` when nothing
/// fits. Dropping is whole-run, later-declared first.
pub(super) fn plan(actions: &[StrokeAction], rect: Rect, end_x: i32) -> (usize, i32) {
    let min_x = rect.x + 1;
    let widths: Vec<i32> = actions
        .iter()
        .map(|a| crate::text::width(&a.label) + 2) // " label "
        .collect();
    let mut kept = actions.len();
    while kept > 0 {
        let total: i32 = widths[..kept].iter().sum::<i32>() + (kept as i32 - 1);
        if end_x - total >= min_x {
            return (kept, end_x - total);
        }
        kept -= 1;
    }
    (0, end_x)
}

/// A padded `" text "` run on a horizontal stroke row, truncated to
/// `[x0+1, end_x)` and placed by `align` — shared by title (top) and
/// footer (bottom), which both yield to the action runs via `end_x`.
#[allow(clippy::too_many_arguments)]
pub(super) fn stroke_text(
    canvas: &mut dyn crate::ui::Canvas,
    rect: Rect,
    y: i32,
    end_x: i32,
    text: &str,
    ink: Rgba,
    align: super::TitleAlign,
    bg: Rgba,
) {
    let x0 = rect.x;
    let avail = (end_x - (x0 + 1) - 2).max(0) as usize;
    if avail == 0 || text.is_empty() {
        return;
    }
    let shown: String = text.chars().take(avail).collect();
    let w = shown.chars().count() as i32 + 2; // " text "
    let tx = match align {
        super::TitleAlign::Left => x0 + 1,
        super::TitleAlign::Center => x0 + (rect.w - w).max(0) / 2,
        super::TitleAlign::Right => end_x - w,
    }
    .clamp(x0 + 1, (end_x - w).max(x0 + 1));
    canvas.print(Point::new(tx, y), &format!(" {shown} "), ink, bg);
}

/// Record + paint the kept runs left-to-right from `start_x` on stroke
/// row `y`. `bg` is the block's fill (or alpha-0 to keep what's
/// beneath) — the run sits ON the stroke, exactly like the title.
pub(super) fn paint(
    canvas: &mut dyn StyledCanvas,
    actions: &[StrokeAction],
    kept: usize,
    start_x: i32,
    y: i32,
    ink: Rgba,
    bg: Rgba,
) {
    let style = Style::new().fg(ink).bg(bg);
    let mut x = start_x;
    for a in &actions[..kept] {
        x += canvas.print_action(Point::new(x, y), &format!(" {} ", a.label), &style, &a.id);
        x += 1; // one stroke cell between runs
    }
}
