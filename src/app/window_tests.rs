//! Window tests — `#[path]` sibling of window.rs. Real pipeline
//! (App + Driver + CaptureTerm, the toast-test pattern) on an injected
//! clock; mouse gestures go through `Overlays::dispatch`, the exact
//! route the driver uses.

use std::cell::{Cell as StdCell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::base::{Point, Rect, Size};
use crate::layout::Style;
use crate::term::{Capabilities, EnterOptions, MouseMode};
use crate::testing::CaptureTerm;
use crate::ui::{dyn_view, text, Element, MouseButton, MouseEvent, MouseKind, UiEvent};

use super::super::driver::{Driver, RunConfig};
use super::super::{App, Overlays};
use super::{Window, WindowMode, Windows};

fn test_config() -> RunConfig {
    RunConfig {
        caps: Some(Capabilities {
            truecolor: true,
            colors_256: true,
            unicode_ok: true,
            ..Capabilities::default()
        }),
        enter: Some(EnterOptions {
            alternate_screen: true,
            hide_cursor: true,
            mouse: MouseMode::ButtonDrag,
            bracketed_paste: false,
            focus_events: false,
            kitty_keyboard: crate::term::KittyFlags(0),
        }),
        probe: false,
        ..RunConfig::default()
    }
}

struct Rig {
    app: App,
    term: CaptureTerm,
    driver: Driver,
    clock: Rc<StdCell<Instant>>,
    cx: crate::reactive::Scope,
}

fn rig(size: Size) -> Rig {
    let mut app = App::new(size);
    let holder: Rc<RefCell<Option<crate::reactive::Scope>>> = Rc::new(RefCell::new(None));
    let h = holder.clone();
    app.mount(move |cx| {
        *h.borrow_mut() = Some(cx);
        Element::new()
            .style(Style::column())
            .child(text("page under the windows"))
            .build()
    })
    .expect("mount");
    let mut term = CaptureTerm::new(size);
    let clock = Rc::new(StdCell::new(Instant::now()));
    let mut driver = Driver::new(&mut app, &mut term, test_config()).expect("driver");
    driver.set_clock({
        let clock = clock.clone();
        move || clock.get()
    });
    let cx = holder.borrow().expect("scope");
    Rig {
        app,
        term,
        driver,
        clock,
        cx,
    }
}

impl Rig {
    fn advance(&self, ms: u64) {
        self.clock.set(self.clock.get() + Duration::from_millis(ms));
    }
    fn turns(&mut self, n: usize, step_ms: u64) {
        for _ in 0..n {
            self.driver
                .turn(&mut self.app, &mut self.term)
                .expect("turn");
            self.advance(step_ms);
        }
    }
    fn lines(&self) -> Vec<String> {
        self.term
            .screen()
            .to_text()
            .lines()
            .map(|l| l.to_string())
            .collect()
    }
    fn overlays(&self) -> Overlays {
        self.app.overlays()
    }
    fn mouse(&mut self, kind: MouseKind, x: i32, y: i32) {
        let ev = UiEvent::Mouse(MouseEvent {
            pos: Point::new(x, y),
            kind,
            mods: Default::default(),
        });
        if self.overlays().dispatch(&ev).is_none() {
            self.app.tree().dispatch(&ev);
        }
        self.turns(2, 2);
    }
    fn click(&mut self, x: i32, y: i32) {
        self.mouse(MouseKind::Down(MouseButton::Left), x, y);
        self.mouse(MouseKind::Up(MouseButton::Left), x, y);
    }
}

fn row_slice(lines: &[String], y: i32, x0: i32, x1: i32) -> String {
    lines
        .get(y as usize)
        .map(|l| {
            l.chars()
                .skip(x0 as usize)
                .take((x1 - x0) as usize)
                .collect()
        })
        .unwrap_or_default()
}

fn cell(lines: &[String], x: i32, y: i32) -> char {
    lines
        .get(y as usize)
        .and_then(|l| l.chars().nth(x as usize))
        .unwrap_or(' ')
}

#[test]
fn a_window_paints_header_frame_and_content_at_its_bounds() {
    let size = Size::new(60, 20);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    Window::new("inspector")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("hello world"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    let lines = r.lines();
    let screen = lines.join("\n");
    // Header: title at x+2, the three buttons right-aligned.
    assert_eq!(
        row_slice(&lines, 3, 12, 21),
        "inspector",
        "title on the header row:\n{screen}"
    );
    assert_eq!(cell(&lines, 10 + 30 - 3, 3), '✕', "close:\n{screen}");
    assert_eq!(cell(&lines, 10 + 30 - 5, 3), '□', "maximize:\n{screen}");
    assert_eq!(cell(&lines, 10 + 30 - 7, 3), '─', "minimize:\n{screen}");
    // Frame: side strokes on every body row, the bottom corners.
    for y in 4..12 {
        assert_eq!(cell(&lines, 10, y), '│', "left stroke row {y}:\n{screen}");
        assert_eq!(cell(&lines, 39, y), '│', "right stroke row {y}:\n{screen}");
    }
    assert_eq!(cell(&lines, 10, 12), '╰', "bottom-left:\n{screen}");
    assert_eq!(cell(&lines, 39, 12), '╯', "bottom-right:\n{screen}");
    // Content inside the frame.
    assert!(screen.contains("hello world"), "content:\n{screen}");
    // The page is intact outside the window.
    assert!(lines[0].contains("page under"), "page row:\n{screen}");
    // The window is OPAQUE: no page text bleeds through its rows.
    for y in 3..13 {
        assert!(
            !row_slice(&lines, y, 10, 40).contains("page"),
            "row {y} bleeds the page:\n{screen}"
        );
    }
}

#[test]
fn a_raised_windows_sibling_repaints_its_full_header() {
    // The capture-shot regression: when window A loses the active mark
    // (a dyn rebuild), its header must repaint FULL width — a partial
    // repaint leaves stale button cells from the previous frame.
    let size = Size::new(80, 24);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let a = Window::new("alpha")
        .at(Rect::new(4, 2, 40, 10))
        .content(|_| text("alpha body"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    let b = Window::new("beta")
        .at(Rect::new(30, 8, 40, 10))
        .content(|_| text("beta body"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    let _ = (&a, &b);
    let lines = r.lines();
    let screen = lines.join("\n");
    // A is now inactive (B opened later and is active) — A's header
    // must still carry its buttons at full-width positions.
    assert_eq!(
        row_slice(&lines, 2, 6, 11),
        "alpha",
        "alpha title:\n{screen}"
    );
    assert_eq!(cell(&lines, 4 + 40 - 3, 2), '✕', "alpha close:\n{screen}");
    assert_eq!(
        cell(&lines, 4 + 40 - 7, 2),
        '─',
        "alpha minimize:\n{screen}"
    );
    // And B covers A where they overlap (B is above).
    assert_eq!(
        row_slice(&lines, 8, 32, 36),
        "beta",
        "beta title above:\n{screen}"
    );
}

#[test]
fn minimize_collapses_to_the_header_and_restore_brings_the_body_back() {
    let size = Size::new(60, 20);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let w = Window::new("log")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("the log body"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    w.minimize();
    r.turns(3, 2);
    let lines = r.lines();
    let screen = lines.join("\n");
    assert_eq!(w.mode(), Some(WindowMode::Minimized));
    assert!(lines[3].contains("log"), "header remains:\n{screen}");
    // Exactly the header row paints: the body row below shows nothing
    // of the window (no strokes, no fill, no content).
    assert!(
        !screen.contains("the log body"),
        "body hidden while minimized:\n{screen}"
    );
    assert_ne!(cell(&lines, 10, 4), '│', "no frame below:\n{screen}");
    w.minimize(); // toggle = restore
    r.turns(3, 2);
    let lines = r.lines();
    let screen = lines.join("\n");
    assert_eq!(w.mode(), Some(WindowMode::Normal));
    assert!(screen.contains("the log body"), "body back:\n{screen}");
    assert_eq!(cell(&lines, 10, 12), '╰', "frame back:\n{screen}");
}

#[test]
fn maximize_fills_the_viewport_and_restores_to_normal_bounds() {
    let size = Size::new(60, 20);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let w = Window::new("wide")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("wide body"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    w.maximize();
    r.turns(3, 2);
    assert_eq!(w.mode(), Some(WindowMode::Maximized));
    assert_eq!(w.bounds(), Some(Rect::new(0, 0, 60, 20)));
    let lines = r.lines();
    let screen = lines.join("\n");
    assert_eq!(
        row_slice(&lines, 0, 2, 6),
        "wide",
        "title at the top:\n{screen}"
    );
    w.maximize(); // toggle = restore
    r.turns(3, 2);
    assert_eq!(w.mode(), Some(WindowMode::Normal));
    assert_eq!(w.bounds(), Some(Rect::new(10, 3, 30, 10)));
}

#[test]
fn a_header_drag_moves_the_window_even_past_its_own_bounds() {
    let size = Size::new(80, 24);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let w = Window::new("mover")
        .at(Rect::new(5, 2, 30, 8))
        .content(|_| text("body"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    // Grab the header at (12,2) — 7 cells in — and drag far outside the
    // window's own bounds in ONE step (the capture-routing proof).
    r.mouse(MouseKind::Down(MouseButton::Left), 12, 2);
    r.mouse(MouseKind::Drag(MouseButton::Left), 60, 15);
    assert_eq!(
        w.bounds(),
        Some(Rect::new(53, 15, 30, 8)),
        "window follows the pointer (60-7, 15)"
    );
    r.mouse(MouseKind::Up(MouseButton::Left), 60, 15);
    let lines = r.lines();
    let screen = lines.join("\n");
    assert_eq!(
        row_slice(&lines, 15, 55, 60),
        "mover",
        "title at new spot:\n{screen}"
    );
    // The old region repainted from below (no ghost header).
    assert!(!lines[2].contains("mover"), "no ghost at origin:\n{screen}");
}

#[test]
fn close_fires_on_close_exactly_once_across_button_handle_and_scope() {
    let size = Size::new(60, 20);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let fired = Rc::new(StdCell::new(0u32));
    let f = fired.clone();
    let w = Window::new("once")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("body"))
        .on_close(move || f.set(f.get() + 1))
        .open(&windows, r.cx);
    r.turns(3, 2);
    // Path 1: the ✕ button.
    r.click(10 + 30 - 3, 3);
    assert_eq!(fired.get(), 1, "button close fired");
    assert!(!w.is_open());
    // Path 2 + 3: handle close and scope disposal on a CLOSED window
    // are no-ops.
    w.close();
    assert_eq!(fired.get(), 1, "idempotent");
    let lines = r.lines();
    let screen = lines.join("\n");
    assert!(!screen.contains("once"), "window gone:\n{screen}");
}

#[test]
fn keys_follow_the_raise_and_a_minimized_window_holds_no_focus() {
    let size = Size::new(80, 24);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let a = Window::new("alpha")
        .at(Rect::new(4, 2, 30, 8))
        .content(|wcx| {
            crate::widgets::TextInput::new()
                .placeholder("type here")
                .view(wcx)
        })
        .open(&windows, r.cx);
    r.turns(3, 2);
    let b = Window::new("beta")
        .at(Rect::new(40, 10, 30, 8))
        .content(|_| text("beta body"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    // Click into A's input: A's tree takes focus.
    r.click(8, 5);
    let a_tree = a.tree().map(|t| t.focused().is_some());
    assert_eq!(a_tree, Some(true), "A focused after click");
    // Raise B by clicking its header: A must blur (keys follow raise).
    r.click(45, 10);
    let a_tree = a.tree().map(|t| t.focused().is_some());
    assert_eq!(a_tree, Some(false), "A blurred after B raised");
    // Re-focus A, then minimize it: focus must not survive the collapse.
    r.click(8, 5);
    a.minimize();
    r.turns(2, 2);
    let a_tree = a.tree().map(|t| t.focused().is_some());
    assert_eq!(a_tree, Some(false), "minimized window holds no focus");
    let _ = b;
}

#[test]
fn windows_opened_inside_mount_paint_correctly_on_the_first_frames() {
    // The demo shape: windows opened IN the mount closure (viewport
    // signal still unpublished), dyn contents reading the theme,
    // titles and bounds as in examples/windows.rs.
    use crate::layout::{Dimension, Edges};
    use crate::ui::dyn_view;
    let size = Size::new(120, 36);
    let mut app = App::new(size);
    let overlays = app.overlays();
    app.mount(move |cx| {
        let theme = super::super::theme::use_theme(cx);
        let windows = Windows::new(cx, &overlays);
        Window::new("event feed")
            .at(Rect::new(4, 2, 46, 14))
            .content(move |_| {
                dyn_view(Style::column().grow(1.0), move || {
                    let _t = theme.get().tokens;
                    Element::new()
                        .style(Style::column().grow(1.0))
                        .child(text("1  engine event"))
                        .build()
                })
            })
            .open(&windows, cx);
        Window::new("notes")
            .at(Rect::new(30, 9, 44, 12))
            .content(move |wcx| {
                let name = wcx.signal(String::new());
                dyn_view(Style::column().grow(1.0), move || {
                    let t = theme.get().tokens;
                    Element::new()
                        .style(Style::column().gap(1).padding(Edges::all(1)))
                        .child(text("reviewer"))
                        .child(
                            crate::widgets::TextInput::new()
                                .value(name)
                                .placeholder("your name…")
                                .layout(
                                    Style::default()
                                        .width(Dimension::Cells(32))
                                        .height(Dimension::Cells(1)),
                                )
                                .element(wcx, &t)
                                .build(),
                        )
                        .child(text("verdict line"))
                        .build()
                })
            })
            .open(&windows, cx);
        Window::new("health")
            .at(Rect::new(76, 4, 42, 16))
            .content(move |wcx| {
                dyn_view(Style::column().grow(1.0), move || {
                    let t = theme.get().tokens;
                    Element::new()
                        .style(Style::column().gap(1).padding(Edges::all(1)))
                        .child(text("compositor: 60fps"))
                        .child(
                            crate::widgets::Disclosure::text("details", "quantizer: idle")
                                .motion(Duration::from_millis(160))
                                .element(wcx, &t)
                                .build(),
                        )
                        .build()
                })
            })
            .open(&windows, cx);
        Element::new()
            .style(Style::column())
            .child(text("the page below the windows"))
            .build()
    })
    .expect("mount");
    let mut term = CaptureTerm::new(size);
    let clock = Rc::new(StdCell::new(Instant::now()));
    let mut driver = Driver::new(&mut app, &mut term, test_config()).expect("driver");
    driver.set_clock({
        let clock = clock.clone();
        move || clock.get()
    });
    for _ in 0..6 {
        driver.turn(&mut app, &mut term).expect("turn");
        clock.set(clock.get() + Duration::from_millis(16));
    }
    let lines: Vec<String> = term
        .screen()
        .to_text()
        .lines()
        .map(|l| l.to_string())
        .collect();
    let screen = lines.join("\n");
    // The notes window: title at x+2, buttons right-aligned, full
    // frame, content from the first child on.
    assert_eq!(row_slice(&lines, 9, 32, 37), "notes", "title:\n{screen}");
    assert_eq!(cell(&lines, 30 + 44 - 3, 9), '✕', "close:\n{screen}");
    assert_eq!(cell(&lines, 30 + 44 - 7, 9), '─', "minimize:\n{screen}");
    assert!(screen.contains("reviewer"), "first field:\n{screen}");
    for y in 10..20 {
        assert_eq!(cell(&lines, 30, y), '│', "left stroke {y}:\n{screen}");
    }
    // The feed window header too (inactive by then).
    assert_eq!(row_slice(&lines, 2, 6, 16), "event feed", "feed:\n{screen}");
    assert_eq!(cell(&lines, 4 + 46 - 3, 2), '✕', "feed close:\n{screen}");
}

#[test]
fn frame_grips_resize_one_axis_on_edges_and_both_on_corners() {
    let size = Size::new(80, 24);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let w = Window::new("sizer")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("resizable body"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    // EAST stroke (screen x = 10+29, any body row): width only.
    r.mouse(MouseKind::Down(MouseButton::Left), 39, 8);
    r.mouse(MouseKind::Drag(MouseButton::Left), 55, 8);
    r.mouse(MouseKind::Up(MouseButton::Left), 55, 8);
    assert_eq!(w.bounds(), Some(Rect::new(10, 3, 46, 10)), "east widens");
    // SOUTH-EAST corner: both axes in one gesture.
    r.mouse(MouseKind::Down(MouseButton::Left), 55, 12);
    r.mouse(MouseKind::Drag(MouseButton::Left), 60, 15);
    r.mouse(MouseKind::Up(MouseButton::Left), 60, 15);
    assert_eq!(
        w.bounds(),
        Some(Rect::new(10, 3, 51, 13)),
        "corner widens and deepens"
    );
    // WEST stroke: x moves with the edge; squeezing past the minimum
    // pins the moving edge (the right edge never budges).
    r.mouse(MouseKind::Down(MouseButton::Left), 10, 8);
    r.mouse(MouseKind::Drag(MouseButton::Left), 55, 8);
    r.mouse(MouseKind::Up(MouseButton::Left), 55, 8);
    assert_eq!(
        w.bounds(),
        Some(Rect::new(49, 3, 12, 13)),
        "west squeeze pins at MIN_W with the right edge fixed"
    );
    // The frame repainted at the new geometry, no ghosts at the old.
    let lines = r.lines();
    let screen = lines.join("\n");
    assert_eq!(cell(&lines, 49, 15), '╰', "corner at new bounds:\n{screen}");
    assert_ne!(cell(&lines, 10, 12), '╰', "old corner repainted:\n{screen}");
}

#[test]
fn content_taller_than_the_window_clips_at_the_frame_instead_of_crushing() {
    let size = Size::new(120, 36);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    use crate::prelude::{Edges, LayoutStyle};
    let _w = Window::new("notes")
        .at(Rect::new(30, 9, 44, 12))
        .content(|wcx| {
            let wcx2 = wcx;
            dyn_view(crate::prelude::LayoutStyle::column().grow(1.0), move || {
                let wcx = wcx2;
                let t = crate::app::theme::current_theme().tokens;
                Element::new()
                    .style(LayoutStyle::column().gap(1).padding(Edges::all(1)))
                    .child(text("reviewer"))
                    .child(
                        crate::widgets::TextInput::new()
                            .placeholder("your name…")
                            .layout(LayoutStyle::default().w(32).h(1))
                            .element(wcx, &t)
                            .build(),
                    )
                    .child(text("verdict"))
                    .child(
                        crate::widgets::TextInput::new()
                            .placeholder("ship / hold…")
                            .layout(LayoutStyle::default().w(32).h(1))
                            .element(wcx, &t)
                            .build(),
                    )
                    .child(
                        crate::widgets::Checkbox::new("notify the channel")
                            .element(wcx, &t)
                            .build(),
                    )
                    .build()
            })
        })
        .open(&windows, r.cx);
    r.turns(4, 2);
    let lines = r.lines();
    let screen = lines.join("\n");
    // The form wants 11 rows in a 9-row body: every child keeps its
    // natural height from the top; the surplus (the checkbox) is
    // clipped at the frame — nothing is shaved to zero rows.
    assert_eq!(
        row_slice(&lines, 12, 32, 40),
        "reviewer",
        "first label painted:\n{screen}"
    );
    assert_eq!(
        row_slice(&lines, 16, 32, 39),
        "verdict",
        "second label painted:\n{screen}"
    );
    assert!(
        lines[14]
            .chars()
            .skip(33)
            .take(12)
            .collect::<String>()
            .contains("your name"),
        "first input painted:\n{screen}"
    );
    assert!(
        !screen.contains("notify the channel"),
        "overflowing child clipped at the frame:\n{screen}"
    );
    assert_eq!(cell(&lines, 30, 20), '╰', "bottom frame intact:\n{screen}");
}

#[test]
fn clipped_away_content_is_not_clickable_and_the_south_grip_still_resizes() {
    let size = Size::new(120, 36);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let notify = r.cx.signal(false);
    use crate::prelude::{Edges, LayoutStyle};
    let w = Window::new("notes")
        .at(Rect::new(30, 9, 44, 12))
        .content(move |wcx| {
            let t = crate::app::theme::current_theme().tokens;
            Element::new()
                .style(LayoutStyle::column().gap(1).padding(Edges::all(1)))
                .child(text("reviewer"))
                .child(text("verdict"))
                .child(text("third"))
                .child(text("fourth"))
                .child(
                    // Solved onto the bottom frame row by overflow: the
                    // clip must make it untouchable, not just invisible.
                    crate::widgets::Checkbox::new("notify the channel")
                        .checked(notify)
                        .element(wcx, &t)
                        .build(),
                )
                .build()
        })
        .open(&windows, r.cx);
    r.turns(3, 2);
    // Press the bottom frame row where the clipped checkbox landed:
    // the press must act as the SOUTH GRIP, never the checkbox.
    r.mouse(MouseKind::Down(MouseButton::Left), 35, 20);
    r.mouse(MouseKind::Drag(MouseButton::Left), 35, 26);
    r.mouse(MouseKind::Up(MouseButton::Left), 35, 26);
    assert!(
        !notify.get_untracked(),
        "a clipped checkbox cannot be clicked"
    );
    assert_eq!(
        w.bounds(),
        Some(Rect::new(30, 9, 44, 18)),
        "the frame row press resized instead"
    );
}

#[test]
fn content_may_read_the_registry_while_its_window_opens() {
    let size = Size::new(80, 24);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let first = Window::new("first")
        .at(Rect::new(2, 2, 24, 6))
        .content(|_| text("one"))
        .open(&windows, r.cx);
    // The content builder and its dyn_view run user code DURING open:
    // reading the registry there (len, another handle, the active id)
    // must not collide with the registry borrow that opens the window.
    // The opening window itself is not yet registered while its content
    // builds — the first render sees the world WITHOUT itself.
    let w2 = {
        let windows2 = windows.clone();
        Window::new("second")
            .at(Rect::new(30, 4, 30, 8))
            .content(move |_| {
                crate::ui::dyn_view(crate::prelude::LayoutStyle::column().grow(1.0), move || {
                    let n = windows2.len();
                    let alive = first.is_open();
                    Element::new()
                        .child(text(format!("peers: {n} · first alive: {alive}")))
                        .build()
                })
            })
            .open(&windows, r.cx)
    };
    r.turns(3, 2);
    assert!(w2.is_open());
    let lines = r.lines();
    let screen = lines.join("\n");
    assert!(
        screen.contains("peers: 1 · first alive: true"),
        "registry reads from content render:\n{screen}"
    );
}

#[test]
fn eight_hundred_raises_compact_the_band_and_keep_stacking_truthful() {
    let size = Size::new(80, 24);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let a = Window::new("alpha")
        .at(Rect::new(4, 2, 30, 8))
        .content(|_| text("AAA"))
        .open(&windows, r.cx);
    let b = Window::new("beta")
        .at(Rect::new(10, 5, 30, 8))
        .content(|_| text("BBB"))
        .open(&windows, r.cx);
    r.turns(2, 2);
    // Spend the whole 100..899 band several times over: the allocator
    // must renumber inside the band (never climb into MODAL_Z) and the
    // relative order must survive every compaction.
    for _ in 0..400 {
        a.raise();
        b.raise();
    }
    a.raise();
    r.turns(2, 2);
    let lines = r.lines();
    let screen = lines.join("\n");
    // alpha was raised LAST: where the two overlap, alpha paints.
    assert_eq!(
        row_slice(&lines, 5, 4, 6),
        "│ ",
        "alpha's frame owns the overlap row:\n{screen}"
    );
    assert!(screen.contains("AAA"), "alpha visible:\n{screen}");
    assert!(windows.active().get_untracked() == a.id(), "alpha active");
}

#[test]
fn dragging_a_minimized_bar_moves_it_and_restore_keeps_the_normal_size() {
    let size = Size::new(80, 24);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let w = Window::new("mini")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("body"))
        .open(&windows, r.cx);
    r.turns(2, 2);
    w.minimize();
    r.turns(2, 2);
    // Drag the minimized bar by its header.
    r.mouse(MouseKind::Down(MouseButton::Left), 15, 3);
    r.mouse(MouseKind::Drag(MouseButton::Left), 35, 12);
    r.mouse(MouseKind::Up(MouseButton::Left), 35, 12);
    assert_eq!(
        w.bounds().map(|b| b.h),
        Some(1),
        "still a bar after the drag"
    );
    w.restore();
    r.turns(2, 2);
    let b = w.bounds().expect("open");
    assert_eq!((b.w, b.h), (30, 10), "normal SIZE survives the bar drag");
    assert_eq!(
        b.origin(),
        Point::new(30, 12),
        "restored where the bar went"
    );
}

#[test]
fn a_header_double_click_toggles_maximize_and_springs_a_minimized_bar_back() {
    let size = Size::new(80, 24);
    let mut r = rig(size);
    r.turns(2, 2);
    let overlays = r.overlays();
    let windows = Windows::new(r.cx, &overlays);
    let w = Window::new("dc")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("body"))
        .open(&windows, r.cx);
    r.turns(2, 2);

    let dc = |r: &mut Rig, x: i32, y: i32, base: Instant| {
        crate::ui::set_event_time(Some(base));
        r.click(x, y);
        crate::ui::set_event_time(Some(base + Duration::from_millis(120)));
        r.click(x, y);
        crate::ui::set_event_time(None);
    };
    let t0 = Instant::now();

    // Double-click the title: maximize.
    dc(&mut r, 20, 3, t0);
    r.turns(2, 2);
    assert_eq!(w.mode(), Some(WindowMode::Maximized), "title 2x maximizes");
    assert_eq!(w.bounds(), Some(Rect::new(0, 0, 80, 24)));

    // Double-click again (header now at the top edge): restore.
    dc(&mut r, 20, 0, t0 + Duration::from_secs(5));
    r.turns(2, 2);
    assert_eq!(w.mode(), Some(WindowMode::Normal), "title 2x restores");
    assert_eq!(w.bounds(), Some(Rect::new(10, 3, 30, 10)));

    // A minimized bar springs back to where it came from.
    w.minimize();
    r.turns(2, 2);
    assert_eq!(w.bounds().map(|b| b.h), Some(1));
    dc(&mut r, 20, 3, t0 + Duration::from_secs(10));
    r.turns(2, 2);
    assert_eq!(w.mode(), Some(WindowMode::Normal), "bar 2x restores");
    assert_eq!(w.bounds(), Some(Rect::new(10, 3, 30, 10)));

    // On a BUTTON slot the button wins both presses — the minimize
    // round trip, never a maximize. (Minimize slot: local w-7 = 23.)
    crate::ui::set_event_time(Some(t0 + Duration::from_secs(15)));
    r.click(33, 3);
    assert_eq!(w.mode(), Some(WindowMode::Minimized), "first press: button");
    crate::ui::set_event_time(Some(
        t0 + Duration::from_secs(15) + Duration::from_millis(120),
    ));
    r.click(33, 3);
    crate::ui::set_event_time(None);
    assert_eq!(
        w.mode(),
        Some(WindowMode::Normal),
        "second press: button again, never the maximize toggle"
    );
}
