//! The command palette: a modal, keyboard-first list of every registered
//! [`Actions`] entry, filtered as you type.
//!
//! It rides the owned [`Popup`] substrate (modal routing, Escape,
//! outside-press and resize dismissal, topmost z) and the shared option
//! rows (selection bar, hover-follow, windowing), so it behaves like the
//! context menu with a search field on top.
//!
//! Key ownership: the palette takes movement (Up/Down/Home/End/Page) and
//! Enter at capture phase, before the editor sees them; every other key
//! edits the query. While it is open the app's own shortcuts are held
//! back, so a chord shown beside a command cannot fire it behind the
//! palette. Ctrl+C still quits.

use std::cell::RefCell;
use std::rc::Rc;

use crate::base::{Point, Rect, Size};
use crate::layout::{Dimension, Edges, Style as LayoutStyle};
use crate::reactive::{batch, Scope, Signal};
use crate::render::{Attrs, Style};
use crate::theme::TokenSet;
use crate::ui::{
    dyn_view, Element, EventCtx, Key, Mods, MouseKind, Phase, Role, StyledCanvas, UiEvent, View,
};

use super::actions::Actions;
use super::anchored::{DismissReason, PanelAnchor, PanelWidth, Popup};
use super::fuzzy::{fuzzy_match, fuzzy_rank};
use super::menu_chrome::MenuChrome;
use super::overlays::Overlays;
use super::select::core::{
    first_enabled, last_enabled, option_rows_matched, page_highlight, resolve_overlays,
    step_highlight, OptionRows,
};
use super::select::SelectOption;
use super::{current_theme, current_viewport};

const DEFAULT_MAX_VISIBLE: usize = 10;
const DEFAULT_MIN_WIDTH: i32 = 52;
/// Rows that are not commands: two border rows, the query, its rule.
const CHROME_ROWS: i32 = 4;
const KEY_LEGEND: &str = "↑↓ move · Enter run · Esc close";

type DismissBox = Box<dyn FnMut(DismissReason)>;

/// A modal palette over an [`Actions`] registry.
///
/// Rows show the action name with its chord right-aligned. Typing
/// filters by fuzzy subsequence (matched letters are inked, best match
/// first); Up/Down/Home/End/Page keys and the pointer move the bar;
/// Enter or a left click closes the palette and runs the action; Escape
/// or an outside press closes it without running anything.
///
/// Bind it to a chord like any other action:
///
/// ```no_run
/// use abstracttui::prelude::*;
/// # fn wire(app: &App, cx: Scope) {
/// let actions = app.actions();
/// let overlays = app.overlays();
/// let registry = actions.clone();
/// actions.register("Command palette", Some(KeyChord::ctrl(Key::Char('p'))), move || {
///     CommandPalette::new(&registry)
///         .overlays(&overlays)
///         .hide("Command palette")
///         .open(cx);
/// });
/// # }
/// ```
pub struct CommandPalette {
    actions: Actions,
    title: String,
    placeholder: String,
    hidden: Vec<String>,
    max_visible: usize,
    min_width: i32,
    overlays: Option<Overlays>,
    on_dismiss: Option<DismissBox>,
}

impl CommandPalette {
    pub fn new(actions: &Actions) -> CommandPalette {
        CommandPalette {
            actions: actions.clone(),
            title: "Commands".into(),
            placeholder: "Type a command…".into(),
            hidden: Vec::new(),
            max_visible: DEFAULT_MAX_VISIBLE,
            min_width: DEFAULT_MIN_WIDTH,
            overlays: None,
            on_dismiss: None,
        }
    }

    /// Text in the top border; also the menu's accessible name.
    pub fn title(mut self, title: impl Into<String>) -> CommandPalette {
        self.title = title.into();
        self
    }

    /// Hint shown while the query is empty.
    pub fn placeholder(mut self, text: impl Into<String>) -> CommandPalette {
        self.placeholder = text.into();
        self
    }

    /// Leave an action out of the list, by name. The usual one is the
    /// action that opens the palette. Call it once per action.
    pub fn hide(mut self, name: impl Into<String>) -> CommandPalette {
        self.hidden.push(name.into());
        self
    }

    /// Command rows shown before the list windows around the highlight
    /// (default 10, minimum 1). The viewport still clamps it.
    pub fn max_visible(mut self, rows: usize) -> CommandPalette {
        self.max_visible = rows.max(1);
        self
    }

    /// Minimum palette width in cells, border included (default 52). The
    /// viewport still clamps the result.
    pub fn min_width(mut self, cells: i32) -> CommandPalette {
        self.min_width = cells.max(12);
        self
    }

    /// Explicit overlay store. Inside `App::mount` the ambient store is
    /// used automatically.
    pub fn overlays(mut self, overlays: &Overlays) -> CommandPalette {
        self.overlays = Some(overlays.clone());
        self
    }

    /// Observe the palette closing. `Commit` is delivered before the
    /// chosen action runs.
    pub fn on_dismiss(mut self, f: impl FnMut(DismissReason) + 'static) -> CommandPalette {
        self.on_dismiss = Some(Box::new(f));
        self
    }

    /// Open centered in the upper part of the viewport. The list is a
    /// snapshot: actions registered while it is open appear next time.
    ///
    /// `None` when nothing is registered (or all of it is hidden), no
    /// overlay store is reachable, or the viewport has no room for the
    /// query and one command.
    pub fn open(self, cx: Scope) -> Option<Popup> {
        let overlays = resolve_overlays(cx, self.overlays)?;
        let options: Rc<Vec<SelectOption>> = Rc::new(
            self.actions
                .list()
                .into_iter()
                .filter(|a| !self.hidden.contains(&a.name))
                .map(|a| SelectOption {
                    key: a.name.clone(),
                    label: a.name,
                    hint: a.chord.map(|c| c.display()),
                    disabled: false,
                })
                .collect(),
        );
        let viewport = current_viewport();
        if options.is_empty() || viewport.h <= CHROME_ROWS || viewport.w < 12 {
            return None;
        }

        // Geometry is fixed at open: filtering narrows the content, never
        // the box, so nothing jumps under the reader while typing.
        let visible = self
            .max_visible
            .min(options.len())
            .min((viewport.h - CHROME_ROWS) as usize);
        let natural = options
            .iter()
            .map(|o| {
                let hint = o.hint.as_ref().map_or(0, |h| 2 + crate::text::width(h));
                crate::text::width(&o.label) + hint + 4
            })
            .max()
            .unwrap_or(0);
        let width = natural.max(self.min_width).min(viewport.w);
        let height = visible as i32 + CHROME_ROWS;
        // An empty anchor row at the wanted top-left: `place_panel` puts
        // the box directly below it.
        let anchor = PanelAnchor {
            rect: Rect::new(
                (viewport.w - width) / 2,
                (viewport.h - height) / 4,
                width,
                0,
            ),
        };

        let session: Rc<RefCell<Option<Popup>>> = Rc::new(RefCell::new(None));
        // Teardown precedes the action: it may open a modal, or dispose
        // the scope that opened the palette.
        let run: Rc<dyn Fn(usize)> = Rc::new({
            let session = session.clone();
            let options = options.clone();
            let actions = self.actions;
            move |ix: usize| {
                let popup = session.borrow().clone();
                if let Some(popup) = popup {
                    popup.dismiss(DismissReason::Commit);
                }
                actions.run(&options[ix].key);
            }
        });
        let body = PaletteBody {
            tokens: current_theme().tokens,
            title: self.title,
            placeholder: self.placeholder,
            options,
            visible,
            run,
        };
        let popup = Popup::open(
            &overlays,
            cx,
            viewport,
            anchor,
            PanelWidth::MatchAnchor,
            Size::new(width, height),
            move |pcx, _flipped| body.view(pcx),
        )?;
        let mut on_dismiss = self.on_dismiss;
        popup.on_dismiss({
            let session = session.clone();
            move |reason| {
                session.borrow_mut().take();
                if let Some(f) = on_dismiss.as_mut() {
                    f(reason);
                }
            }
        });
        *session.borrow_mut() = Some(popup.clone());
        Some(popup)
    }
}

/// Everything the popup's content closure needs, resolved at open.
struct PaletteBody {
    tokens: TokenSet,
    title: String,
    placeholder: String,
    options: Rc<Vec<SelectOption>>,
    visible: usize,
    run: Rc<dyn Fn(usize)>,
}

impl PaletteBody {
    fn view(self, cx: Scope) -> View {
        let t = self.tokens;
        let options = self.options;
        let total = options.len();
        let visible = self.visible;
        let query = cx.signal(String::new());
        let display: Signal<Vec<usize>> = cx.signal((0..total).collect());
        let highlight = cx.signal(0usize);
        {
            let options = options.clone();
            cx.effect_labeled("command-palette-filter", move || {
                let ranked =
                    query.with(|q| fuzzy_rank(q, options.iter().map(|o| o.label.as_str())));
                // One batch: the rows must never see the new list with
                // the old highlight.
                batch(|| {
                    highlight.set(0);
                    display.set(ranked);
                });
            });
        }
        let activate: Rc<dyn Fn(usize)> = Rc::new({
            let run = self.run;
            move |pos: usize| {
                let ix = display.with_untracked(|d| d.get(pos).copied());
                if let Some(ix) = ix {
                    run(ix);
                }
            }
        });

        let navigate = {
            let options = options.clone();
            let activate = activate.clone();
            move |ctx: &mut EventCtx, ev: &UiEvent| {
                let shown = display.get_untracked();
                let h = highlight.get_untracked().min(shown.len().saturating_sub(1));
                let target = match ev {
                    UiEvent::Key(k) if k.mods == Mods::NONE => match k.key {
                        Key::Down => step_highlight(&options, &shown, h, 1),
                        Key::Up => step_highlight(&options, &shown, h, -1),
                        Key::Home => first_enabled(&options, &shown).unwrap_or(h),
                        Key::End => last_enabled(&options, &shown).unwrap_or(h),
                        Key::PageDown => page_highlight(&options, &shown, h, 1, visible),
                        Key::PageUp => page_highlight(&options, &shown, h, -1, visible),
                        Key::Enter => {
                            ctx.stop_propagation();
                            // No match, nothing to run: the palette stays
                            // so the query can be corrected.
                            activate(h);
                            return;
                        }
                        _ => return,
                    },
                    UiEvent::Mouse(m) => match m.kind {
                        MouseKind::ScrollDown => step_highlight(&options, &shown, h, 1),
                        MouseKind::ScrollUp => step_highlight(&options, &shown, h, -1),
                        _ => return,
                    },
                    _ => return,
                };
                highlight.set_if_changed(target);
                ctx.stop_propagation();
            }
        };
        // Last stop inside the modal: a key nothing here used must not
        // reach the app's action chords. Escape is the popup's, and
        // Ctrl+C stays the way out of the app.
        let hold_shortcuts = |ctx: &mut EventCtx, ev: &UiEvent| {
            let UiEvent::Key(k) = ev else { return };
            let escape = k.key == Key::Escape && k.mods == Mods::NONE;
            let quit = k.key == Key::Char('c') && k.mods == Mods::CTRL;
            if !escape && !quit {
                ctx.stop_propagation();
            }
        };

        // The query is the only field here and always has the keyboard, so
        // focus rails would say nothing and crowd the caret: they wear
        // the field's own ground.
        let mut field = t;
        field.border_focus = t.surface;
        let editor = crate::widgets::TextInput::new()
            .value(query)
            .placeholder(self.placeholder)
            .placeholder_while_focused(true)
            .layout(LayoutStyle::line(1).shrink(0.0))
            .element(cx, &field)
            .autofocus()
            .build();
        let rows = option_rows_matched(
            &t,
            OptionRows {
                options: options.clone(),
                display,
                highlight,
                checks: None,
                max_visible: visible,
                on_activate: activate,
            },
            Rc::new(move |ix| {
                query
                    .with_untracked(|q| fuzzy_match(q, &options[ix].label))
                    .map_or_else(Vec::new, |m| m.at)
            }),
        );

        let chrome = MenuChrome::new(&t);
        let title = self.title.clone();
        Element::new()
            .style(
                LayoutStyle::column()
                    .width(Dimension::Percent(1.0))
                    .height(Dimension::Percent(1.0))
                    .padding(Edges::all(1)),
            )
            .role(Role::Menu)
            .access_label(self.title)
            .on(Phase::Capture, navigate)
            .on(Phase::Bubble, hold_shortcuts)
            .draw(move |canvas, rect| {
                chrome.draw(canvas, rect);
                let stroke = chrome.stroke_style();
                // The rule under the query joins the box on both sides.
                canvas.print_styled(Point::new(rect.x, rect.y + 2), "├", &stroke);
                canvas.print_styled(Point::new(rect.right() - 1, rect.y + 2), "┤", &stroke);
                let strong = Style::new().fg(t.text).bg(t.surface_raised);
                let quiet = Style::new().fg(t.text_muted).bg(t.surface_raised);
                border_label(canvas, rect, rect.y, &title, &strong.attrs(Attrs::BOLD));
                border_label(canvas, rect, rect.bottom() - 1, KEY_LEGEND, &quiet);
            })
            .child(editor)
            .child(count_rule(&t, chrome, display, total))
            .child(no_match_line(&t, query, display))
            .child(rows)
            .build()
    }
}

/// A label set into a horizontal border row, one stroke cell in from the
/// corner; dropped (not clipped) when the box is too narrow to hold it.
fn border_label(canvas: &mut dyn StyledCanvas, rect: Rect, y: i32, text: &str, style: &Style) {
    if crate::text::width(text) + 6 <= rect.w {
        canvas.print_styled(Point::new(rect.x + 2, y), &format!(" {text} "), style);
    }
}

/// The rule between query and list, carrying the match count.
fn count_rule(t: &TokenSet, chrome: MenuChrome, display: Signal<Vec<usize>>, total: usize) -> View {
    let quiet = Style::new().fg(t.text_muted).bg(t.surface_raised);
    dyn_view(LayoutStyle::line(1).shrink(0.0), move || {
        let count = format!(" {} of {total} ", display.with(Vec::len));
        Element::new()
            .style(LayoutStyle::line(1))
            .draw(move |canvas, rect| {
                canvas.print_styled(
                    rect.origin(),
                    &"─".repeat(rect.w.max(0) as usize),
                    &chrome.stroke_style(),
                );
                let x = rect.right() - 1 - crate::text::width(&count);
                canvas.print_styled(Point::new(x.max(rect.x), rect.y), &count, &quiet);
            })
            .build()
    })
}

/// Says why the list is empty; takes no room while something matches.
fn no_match_line(t: &TokenSet, query: Signal<String>, display: Signal<Vec<usize>>) -> View {
    let quiet = Style::new().fg(t.text_muted).bg(t.surface_raised);
    dyn_view(LayoutStyle::column().shrink(0.0), move || {
        if !display.with(Vec::is_empty) {
            return Element::new().style(LayoutStyle::default().h(0)).build();
        }
        let text = format!("No command matches “{}”", query.get().trim());
        Element::new()
            .style(LayoutStyle::line(1))
            .draw(move |canvas, rect| {
                let shown = crate::text::truncate_ellipsis(&text, (rect.w - 2).max(0));
                canvas.print_styled(Point::new(rect.x + 1, rect.y), &shown, &quiet);
            })
            .build()
    })
}

#[cfg(test)]
#[path = "command_palette_tests.rs"]
mod tests;
