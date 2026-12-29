//! The box shared by the raised keyboard surfaces (`ContextMenu`,
//! `CommandPalette`): `surface_raised` fill inside a rounded hairline.
//!
//! The stroke is the `border_raised` token, not `border`: the latter is
//! derived against `bg` and can measure ~1:1 on a raised ground. Both
//! are resolved at build time, so nothing here computes a color.

use crate::base::{Point, Rect, Rgba};
use crate::render::Style;
use crate::theme::TokenSet;
use crate::ui::StyledCanvas;

/// The box's resolved inks, captured by draw closures.
#[derive(Copy, Clone)]
pub(crate) struct MenuChrome {
    ink: Rgba,
    ground: Rgba,
    stroke: Rgba,
}

impl MenuChrome {
    pub(crate) fn new(t: &TokenSet) -> MenuChrome {
        MenuChrome {
            ink: t.text,
            ground: t.surface_raised,
            stroke: t.border_raised,
        }
    }

    pub(crate) fn stroke_style(&self) -> Style {
        Style::new().fg(self.stroke).bg(self.ground)
    }

    /// Fill `rect` and draw the rounded box on its edge cells. Too small
    /// for a box (under 2x2) keeps just the fill.
    pub(crate) fn draw(&self, canvas: &mut dyn StyledCanvas, rect: Rect) {
        canvas.fill_styled(rect, ' ', &Style::new().fg(self.ink).bg(self.ground));
        if rect.w < 2 || rect.h < 2 {
            return;
        }
        let b = self.stroke_style();
        let (top, bottom) = (rect.y, rect.bottom() - 1);
        let (left, right) = (rect.x, rect.right() - 1);
        for x in (left + 1)..right {
            canvas.print_styled(Point::new(x, top), "─", &b);
            canvas.print_styled(Point::new(x, bottom), "─", &b);
        }
        for y in (top + 1)..bottom {
            canvas.print_styled(Point::new(left, y), "│", &b);
            canvas.print_styled(Point::new(right, y), "│", &b);
        }
        canvas.print_styled(Point::new(left, top), "╭", &b);
        canvas.print_styled(Point::new(right, top), "╮", &b);
        canvas.print_styled(Point::new(left, bottom), "╰", &b);
        canvas.print_styled(Point::new(right, bottom), "╯", &b);
    }
}
