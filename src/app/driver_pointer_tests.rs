//! Pointer-shape lane tests — the real pipeline (App + Driver +
//! CaptureTerm), with mouse reports fed as SGR bytes through the
//! reader, so resolution, press stickiness, emission dedupe and
//! teardown are all exercised on the exact route a terminal uses.

use std::cell::{Cell as StdCell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::base::{Rect, Size};
use crate::layout::{Dimension, Style};
use crate::term::{Capabilities, EnterOptions, MouseMode};
use crate::testing::CaptureTerm;
use crate::ui::{text, Element, Role};

use super::super::driver::{Driver, RunConfig};
use super::super::window::{Window, Windows};
use super::super::App;

fn test_config(pointer_shapes: bool) -> RunConfig {
    RunConfig {
        caps: Some(Capabilities {
            truecolor: true,
            colors_256: true,
            unicode_ok: true,
            sgr_mouse: true,
            pointer_shapes,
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

/// Root page: a Button-role strip on row 0, an Input-role strip on
/// row 1, empty space below — fixed rects, no widget plumbing, so the
/// tests pin the SEMANTIC lane (roles), not a widget's internals.
fn rig(size: Size, pointer_shapes: bool) -> Rig {
    let mut app = App::new(size);
    let holder: Rc<RefCell<Option<crate::reactive::Scope>>> = Rc::new(RefCell::new(None));
    let h = holder.clone();
    app.mount(move |cx| {
        *h.borrow_mut() = Some(cx);
        Element::new()
            .style(Style::column())
            .child(
                Element::new()
                    .style(
                        Style::default()
                            .width(Dimension::Cells(10))
                            .height(Dimension::Cells(1)),
                    )
                    .role(Role::Button)
                    .child(text("[ go ]"))
                    .build(),
            )
            .child(
                Element::new()
                    .style(
                        Style::default()
                            .width(Dimension::Cells(10))
                            .height(Dimension::Cells(1)),
                    )
                    .role(Role::Input)
                    .child(text("type here"))
                    .build(),
            )
            .build()
    })
    .expect("mount");
    let mut term = CaptureTerm::new(size);
    let clock = Rc::new(StdCell::new(Instant::now()));
    let mut driver = Driver::new(&mut app, &mut term, test_config(pointer_shapes)).expect("driver");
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
    fn turns(&mut self, n: usize, step_ms: u64) {
        for _ in 0..n {
            self.driver
                .turn(&mut self.app, &mut self.term)
                .expect("turn");
            self.clock
                .set(self.clock.get() + Duration::from_millis(step_ms));
        }
    }
    /// Feed one SGR mouse report (0-based cell coords) and run turns.
    fn report(&mut self, code: u16, x: i32, y: i32, release: bool) {
        let fin = if release { 'm' } else { 'M' };
        let bytes = format!("\x1b[<{};{};{}{}", code, x + 1, y + 1, fin);
        self.term.push_input(bytes.as_bytes());
        self.turns(2, 2);
    }
    fn motion(&mut self, x: i32, y: i32) {
        self.report(35, x, y, false); // 32 + 3 = motion, no button
    }
    fn press(&mut self, x: i32, y: i32) {
        self.report(0, x, y, false);
    }
    fn drag(&mut self, x: i32, y: i32) {
        self.report(32, x, y, false);
    }
    fn release(&mut self, x: i32, y: i32) {
        self.report(0, x, y, true);
    }
    /// Every OSC 22 shape name emitted since the last call, in order.
    fn shapes(&mut self) -> Vec<String> {
        let bytes = self.term.take_bytes();
        let s = String::from_utf8_lossy(&bytes).into_owned();
        let mut out = Vec::new();
        let mut rest = s.as_str();
        while let Some(i) = rest.find("\x1b]22;") {
            rest = &rest[i + 5..];
            let end = rest.find('\x1b').expect("OSC terminator");
            out.push(rest[..end].to_string());
            rest = &rest[end..];
        }
        out
    }
}

#[test]
fn roles_resolve_hand_ibeam_and_arrow_with_emission_on_change_only() {
    let mut r = rig(Size::new(60, 20), true);
    r.turns(3, 2);
    r.shapes(); // drain setup bytes
    r.motion(2, 0); // the Button-role strip
    assert_eq!(r.shapes(), ["pointer"], "clickable role reads as the hand");
    r.motion(5, 0); // still on it: same shape, NO re-emission
    assert_eq!(r.shapes(), Vec::<String>::new(), "dedupe on no change");
    r.motion(2, 1); // the Input-role strip
    assert_eq!(r.shapes(), ["text"], "editable role reads as the I-beam");
    r.motion(30, 10); // empty page
    assert_eq!(r.shapes(), ["default"], "nothing actionable = the arrow");
}

#[test]
fn window_chrome_resolves_grab_hand_and_resize_arrows() {
    let mut r = rig(Size::new(60, 20), true);
    r.turns(2, 2);
    let overlays = r.app.overlays();
    let windows = Windows::new(r.cx, &overlays);
    Window::new("inspector")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("hello world"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    r.shapes();
    // Header drag surface vs. its button slots (close spans the two
    // cells at x = 10 + 30 - 3).
    r.motion(15, 3);
    assert_eq!(r.shapes(), ["grab"], "header = the open hand");
    r.motion(37, 3);
    assert_eq!(r.shapes(), ["pointer"], "close slot = the hand");
    // Frame grips, matching grip_at: west/east strokes, south row,
    // south corners.
    r.motion(10, 8);
    assert_eq!(r.shapes(), ["ew-resize"], "west stroke");
    r.motion(39, 12);
    assert_eq!(r.shapes(), ["nwse-resize"], "south-east corner");
    r.motion(10, 12);
    assert_eq!(r.shapes(), ["nesw-resize"], "south-west corner");
    r.motion(20, 12);
    assert_eq!(r.shapes(), ["ns-resize"], "south row");
    // Interior content is plain text: the arrow.
    r.motion(20, 8);
    assert_eq!(r.shapes(), ["default"], "window interior over plain text");
}

#[test]
fn a_press_locks_the_shape_until_release() {
    let mut r = rig(Size::new(60, 20), true);
    r.turns(2, 2);
    let overlays = r.app.overlays();
    let windows = Windows::new(r.cx, &overlays);
    Window::new("notes")
        .at(Rect::new(10, 3, 30, 10))
        .content(|_| text("body"))
        .open(&windows, r.cx);
    r.turns(3, 2);
    r.shapes();
    r.motion(15, 3);
    assert_eq!(r.shapes(), ["grab"], "hover the header first");
    r.press(15, 3);
    assert_eq!(r.shapes(), ["grabbing"], "a held header closes the hand");
    // The window follows the drag, so by emission time the header sits
    // under the pointer again — whose STATIC shape is `grab`. Only the
    // held lock keeps the closed hand; without it this drag would emit.
    r.drag(25, 8);
    assert_eq!(r.shapes(), Vec::<String>::new(), "locked while held");
    r.release(25, 8);
    // Release unlocks: re-resolve over the dragged header.
    assert_eq!(r.shapes(), ["grab"], "release re-resolves");
}

#[test]
fn terminals_without_the_protocol_get_no_bytes() {
    let mut r = rig(Size::new(60, 20), false);
    r.turns(3, 2);
    r.shapes();
    r.motion(2, 0);
    r.motion(2, 1);
    r.motion(30, 10);
    assert_eq!(
        r.shapes(),
        Vec::<String>::new(),
        "no OSC 22 claim, no OSC 22 bytes"
    );
}

#[test]
fn teardown_puts_the_platform_arrow_back() {
    let mut r = rig(Size::new(60, 20), true);
    r.turns(3, 2);
    r.motion(2, 0);
    assert_eq!(r.shapes().last().map(String::as_str), Some("pointer"));
    r.driver.finish(&mut r.term).expect("finish");
    assert_eq!(
        r.shapes(),
        ["default"],
        "the shell must not inherit the hand"
    );
}
