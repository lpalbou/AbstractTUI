//! Motion escalation on the wire: what the driver writes to the terminal
//! when a popup opens and closes, and what the pointer then does.

use crate::app::{App, ContextMenu, ContextMenuItem, Driver, Overlays, RunConfig};
use crate::base::{Point, Size};
use crate::reactive::Scope;
use crate::term::{Capabilities, EnterOptions, MouseMode};
use crate::testing::CaptureTerm;
use crate::ui::{Element, MouseButton, MouseKind, Phase, UiEvent};

const VP: Size = Size::new(40, 14);
const ARM: &str = "\x1b[?1006l\x1b[?1002l\x1b[?1003h\x1b[?1006h";
const RESTORE: &str = "\x1b[?1006l\x1b[?1003l\x1b[?1002h\x1b[?1006h";

struct Rig {
    app: App,
    term: CaptureTerm,
    driver: Driver,
    seen: usize,
}

fn open_menu(ov: &Overlays, cx: Scope, at: Point) {
    ContextMenu::new([
        ContextMenuItem::new("one", "First"),
        ContextMenuItem::new("two", "Second"),
        ContextMenuItem::new("three", "Third"),
    ])
    .overlays(ov)
    .open(cx, at)
    .expect("menu");
}

/// An app whose right press opens a menu at the pointer.
fn rig(cfg: RunConfig) -> Rig {
    // These tests pin the POPUP escalation in isolation. Pointer
    // feedback is its own 1003 consumer (driver_pointer.rs) and would
    // hold the mode for the whole session; its policy switch exists for
    // exactly this kind of app choice. Thread-local: each test thread
    // starts back at the default (on).
    crate::app::set_pointer_feedback(false);
    let mut app = App::new(VP);
    let ov = app.overlays();
    app.mount(move |cx| {
        Element::new()
            .style(crate::layout::Style::default().grow(1.0))
            .on(Phase::Bubble, move |_, ev| {
                if let UiEvent::Mouse(m) = ev {
                    if m.kind == MouseKind::Down(MouseButton::Right) {
                        open_menu(&ov, cx, m.pos);
                    }
                }
            })
            .build()
    })
    .expect("mount");
    let mut term = CaptureTerm::new(VP);
    let driver = Driver::new(
        &mut app,
        &mut term,
        RunConfig {
            probe: false,
            caps: Some(Capabilities::headless()),
            ..cfg
        },
    )
    .expect("driver");
    let mut rig = Rig {
        app,
        term,
        driver,
        seen: 0,
    };
    rig.turns();
    rig
}

impl Rig {
    fn turns(&mut self) {
        for _ in 0..4 {
            self.driver
                .turn(&mut self.app, &mut self.term)
                .expect("turn");
        }
    }

    /// Feed input, settle, and return only the bytes written since.
    fn input(&mut self, bytes: &str) -> String {
        self.seen = self.term.bytes().len();
        self.term.push_input(bytes.as_bytes());
        self.turns();
        String::from_utf8_lossy(&self.term.bytes()[self.seen..]).into_owned()
    }

    fn mode(&self) -> MouseMode {
        self.term.enter_options().expect("entered").mouse
    }

    fn row_is_selected(&self, label: &str) -> bool {
        let shot = self.driver.screenshot();
        let bar = crate::app::current_theme().tokens.selection_bg;
        (0..VP.h).any(|y| {
            let row: String = (0..VP.w)
                .map(|x| shot.cell(x, y).expect("cell").text().to_string())
                .collect();
            // The menu box is ASCII-only inside, one char per cell.
            row.find(label).is_some_and(|byte| {
                let x = row[..byte].chars().count() as i32;
                shot.cell(x, y).expect("cell").bg() == Some(bar)
            })
        })
    }
}

const RIGHT_PRESS: &str = "\x1b[<2;5;3M\x1b[<2;5;3m";
/// Buttonless motion (button code 35) over the menu's second row: the
/// menu opens below the pressed cell (4, 2), so its box starts at row 3
/// and its rows at row 4; SGR coordinates are 1-based.
const HOVER_SECOND: &str = "\x1b[<35;8;6M";

#[test]
fn an_open_menu_escalates_to_1003_and_the_close_restores_1002() {
    let mut r = rig(RunConfig::default());
    assert_eq!(r.mode(), MouseMode::ButtonDrag);
    let enter = String::from_utf8_lossy(r.term.bytes()).into_owned();
    assert!(!enter.contains("?1003h"), "a default app pays nothing");

    let wrote = r.input(RIGHT_PRESS);
    assert_eq!(wrote.matches(ARM).count(), 1, "armed once: {wrote:?}");
    assert_eq!(r.mode(), MouseMode::AnyMotion);
    assert!(r.row_is_selected("First"));

    // The reports that mode exists for now drive the bar.
    let wrote = r.input(HOVER_SECOND);
    assert!(!wrote.contains("?100"), "no mode churn while open");
    assert!(r.row_is_selected("Second") && !r.row_is_selected("First"));

    let wrote = r.input("\x1b[<0;40;14M\x1b[<0;40;14m");
    assert_eq!(wrote.matches(RESTORE).count(), 1, "restored: {wrote:?}");
    assert_eq!(r.mode(), MouseMode::ButtonDrag);

    // Nothing open: idle turns write nothing at all.
    let before = r.term.bytes().len();
    r.turns();
    assert_eq!(r.term.bytes().len(), before);
}

#[test]
fn only_the_last_popup_to_close_restores_the_mode() {
    let mut r = rig(RunConfig::default());
    let ov = r.app.overlays();
    let (root, scopes) = crate::reactive::create_root(|cx| {
        let scopes = [cx.child(), cx.child()];
        open_menu(&ov, scopes[0], Point::new(1, 1));
        open_menu(&ov, scopes[1], Point::new(9, 1));
        scopes
    });
    r.turns();
    assert_eq!(r.mode(), MouseMode::AnyMotion);
    scopes[1].dispose();
    r.turns();
    assert_eq!(r.mode(), MouseMode::AnyMotion, "one is still open");
    // The opener dying is a close like any other.
    scopes[0].dispose();
    r.turns();
    assert_eq!(r.mode(), MouseMode::ButtonDrag);
    root.dispose();
}

#[test]
fn a_session_that_chose_its_mouse_mode_keeps_it() {
    // Hover ink: already in 1003, and closing a menu must not drop it.
    let mut r = rig(RunConfig {
        hover_ink: true,
        ..RunConfig::default()
    });
    let wrote = r.input(RIGHT_PRESS);
    assert!(!wrote.contains("?100"), "{wrote:?}");
    r.input("\x1b[<0;40;14M");
    assert_eq!(r.mode(), MouseMode::AnyMotion);

    // Mouse off: a popup must not switch on what the app declined.
    let mut r = rig(RunConfig {
        enter: Some(EnterOptions {
            mouse: MouseMode::Off,
            ..EnterOptions::default()
        }),
        ..RunConfig::default()
    });
    let wrote = r.input(RIGHT_PRESS);
    assert!(!wrote.contains("?100"), "{wrote:?}");
    assert_eq!(r.mode(), MouseMode::Off);
}

/// While the terminal owns the pointer (native selection), opening a
/// popup must not re-arm reporting under the user's drag; the resume
/// catches up.
#[test]
fn a_suspended_mouse_stays_suspended_until_the_app_resumes_it() {
    let mut r = rig(RunConfig::default());
    r.driver
        .set_mouse_reporting(&mut r.term, false)
        .expect("suspend");
    let ov = r.app.overlays();
    let (root, ()) = crate::reactive::create_root(|cx| open_menu(&ov, cx, Point::new(1, 1)));
    let before = r.term.bytes().len();
    r.turns();
    let wrote = String::from_utf8_lossy(&r.term.bytes()[before..]).into_owned();
    assert!(!wrote.contains("?1003h"), "{wrote:?}");

    r.driver
        .set_mouse_reporting(&mut r.term, true)
        .expect("resume");
    r.turns();
    assert_eq!(r.mode(), MouseMode::AnyMotion);
    root.dispose();
    r.turns();
    assert_eq!(r.mode(), MouseMode::ButtonDrag);
}

/// A job-control suspend hands the terminal back re-entered with its
/// original options; the resume must also clear a POINTER suspension,
/// so a menu still open gets its motion back. Drop the
/// `motion.suspended = false` line in `Driver::suspend` and this goes
/// red.
#[test]
fn job_control_resume_rearms_a_suspended_pointer() {
    let mut r = rig(RunConfig::default());
    r.driver
        .set_mouse_reporting(&mut r.term, false)
        .expect("suspend the pointer");
    let ov = r.app.overlays();
    let (root, ()) = crate::reactive::create_root(|cx| open_menu(&ov, cx, Point::new(1, 1)));
    r.turns();
    assert_ne!(r.mode(), MouseMode::AnyMotion, "suspended: no escalation");

    r.driver
        .suspend(&mut r.app, &mut r.term)
        .expect("ctrl+z round trip");
    r.turns();
    assert_eq!(
        r.mode(),
        MouseMode::AnyMotion,
        "resume re-armed the open menu's motion"
    );
    root.dispose();
    r.turns();
    assert_eq!(r.mode(), MouseMode::ButtonDrag);
}
