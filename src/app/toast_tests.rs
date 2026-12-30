//! Toast tests — `#[path]` sibling of toast.rs. The toned faces and
//! the stack ride the REAL pipeline (App + Driver + CaptureTerm, the
//! acceptance pattern) on an injected clock: no sleeps, no wall time.

use std::cell::{Cell as StdCell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::base::Size;
use crate::layout::Style;
use crate::term::{Capabilities, EnterOptions, MouseMode};
use crate::testing::CaptureTerm;
use crate::ui::{text, Element};
use crate::widgets::Tone;

use super::super::super::driver::{Driver, RunConfig};
use super::super::super::App;
use super::Toast;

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
            mouse: MouseMode::Off,
            bracketed_paste: false,
            focus_events: false,
            kitty_keyboard: crate::term::KittyFlags(0),
        }),
        probe: false,
        ..RunConfig::default()
    }
}

/// App + driver + injected clock, mounted with a plain content row.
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
            .child(text("content"))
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
}

#[test]
fn toned_chip_wears_bar_glyph_and_wraps() {
    let size = Size::new(30, 8);
    let mut r = rig(size);
    r.turns(1, 0);
    let overlays = r.app.overlays();
    Toast::show_tone_with_motion(
        &overlays,
        r.cx,
        size,
        Tone::Error,
        "something went badly wrong with the connection",
        Duration::from_secs(10),
        Duration::from_millis(6),
    );
    r.turns(6, 2);
    let lines = r.lines();
    let screen = lines.join("\n");
    assert!(screen.contains('✕'), "tone glyph on screen:\n{screen}");
    assert!(
        screen.contains("something went badly"),
        "first wrapped row:\n{screen}"
    );
    assert!(screen.contains("connection"), "tail row:\n{screen}");
    let first = lines
        .iter()
        .position(|l| l.contains("something"))
        .expect("first row");
    let tail = lines
        .iter()
        .position(|l| l.contains("connection"))
        .expect("tail row");
    assert!(tail > first, "message wraps onto continuation rows");
    // The tone bar spans every chip row at one x column.
    let bars = lines.iter().filter(|l| l.contains('▌')).count();
    assert!(
        bars > tail - first,
        "bar spans the chip ({bars} rows):\n{screen}"
    );
}

#[test]
fn toasts_stack_and_close_rank_on_departure() {
    let size = Size::new(40, 10);
    let mut r = rig(size);
    r.turns(1, 0);
    let overlays = r.app.overlays();
    // A leaves first (30ms), B stays (10s).
    Toast::show_tone_with_motion(
        &overlays,
        r.cx,
        size,
        Tone::Ok,
        "saved",
        Duration::from_millis(30),
        Duration::from_millis(6),
    );
    Toast::show_tone_with_motion(
        &overlays,
        r.cx,
        size,
        Tone::Info,
        "later",
        Duration::from_secs(10),
        Duration::from_millis(6),
    );
    r.turns(6, 2);
    let lines = r.lines();
    let a = lines.iter().position(|l| l.contains("saved")).expect("A");
    let b = lines.iter().position(|l| l.contains("later")).expect("B");
    assert_eq!(a, 1, "first chip rests one row down:\n{}", lines.join("\n"));
    assert_eq!(b, 3, "second chip rests below with a gap");

    // Past A's dismissal: A slides out, B closes rank to the top slot.
    r.advance(400);
    r.turns(8, 2);
    let lines = r.lines();
    assert!(
        !lines.iter().any(|l| l.contains("saved")),
        "A removed:\n{}",
        lines.join("\n")
    );
    let b = lines.iter().position(|l| l.contains("later")).expect("B");
    assert_eq!(
        b,
        1,
        "B reflowed into the vacated slot:\n{}",
        lines.join("\n")
    );
}

/// A toast whose owning scope dies before its clock runs out: the
/// expiry timer must land on the dead handles as a no-op, never a
/// panic. Field-found (the 0.13 adoption probe's chrome torture run):
/// `run_due_timers` fired `show_impl`'s duration closure after the
/// scope was disposed and `closing.set(true)` hit a dead node. A
/// one-shot `after` is not scope-bound, so the dead case belongs to
/// the closure (the anchored_completion precedent).
#[test]
fn an_expiry_timer_outliving_the_toasts_scope_is_inert() {
    let size = Size::new(30, 8);
    let mut r = rig(size);
    r.turns(1, 0);
    let overlays = r.app.overlays();
    let child = r.cx.child();
    Toast::show_tone_with_motion(
        &overlays,
        child,
        size,
        Tone::Info,
        "outlived",
        Duration::from_millis(50),
        Duration::from_millis(6),
    );
    r.turns(2, 2);
    // The owner leaves before the clock runs out; then the turns cross
    // the expiry on the injected clock. Surviving them IS the
    // assertion: the timer fired into dead handles and did nothing.
    child.dispose();
    r.turns(10, 20);
}
