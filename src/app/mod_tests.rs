//! App headless-surface tests. `#[path]` sibling of mod.rs (file-size
//! split).

use super::*;
use crate::base::Point;
use crate::layout::Style;
use crate::ui::{dyn_view, text, BufferCanvas, Element};

#[test]
fn headless_mount_pump_draw_cycle() {
    let mut app = App::new(Size::new(16, 2));
    let handle = app.wake_handle();
    app.mount(|cx| {
        let n = cx.signal(1i64);
        std::thread::spawn(move || handle.post(move || n.set(42)))
            .join()
            .expect("join");
        Element::new()
            .child(dyn_view(Style::default(), move || {
                text(format!("v={}", n.get()))
            }))
            .build()
    })
    .expect("mount");
    let report = app.pump();
    assert_eq!(report.posted_jobs, 1);
    assert!(report.frame_requested);
    let mut canvas = BufferCanvas::new(Size::new(16, 2));
    app.draw(&mut canvas);
    assert_eq!(canvas.row_text(0).trim_end(), "v=42");
    assert_eq!(canvas.cell(Point::new(0, 0)).expect("cell").0, 'v');
    // Idle: nothing pending, no frame wanted — the zero-work claim.
    let idle = app.pump();
    assert_eq!(
        idle,
        PumpReport {
            posted_jobs: 0,
            frame_requested: false
        }
    );
    app.shutdown();
    assert_eq!(
        app.tree().instance_count(),
        0,
        "shutdown unmounts everything"
    );
}

#[test]
fn quitter_sets_the_flag() {
    let app = App::new(Size::new(4, 4));
    assert!(!app.quit_requested());
    app.quitter().quit();
    assert!(app.quit_requested());
}

#[test]
fn theme_switch_invalidates_the_tree() {
    let mut app = App::new(Size::new(8, 2));
    app.mount(|_cx| Element::new().child(text("hi")).build())
        .expect("mount");
    app.pump();
    let _ = app.tree().take_damage();
    let prev = set_theme(crate::theme::get("nord").expect("nord"));
    assert!(
        !app.tree().take_damage().is_empty(),
        "theme watcher must damage the tree on switch"
    );
    set_theme(prev); // restore for sibling tests on this thread
}

/// Quitting with a popup open: its observer writes app state, so it has to
/// run before that state is freed.
#[test]
fn shutdown_ends_open_popups_while_app_state_is_alive() {
    let vp = Size::new(60, 20);
    super::viewport::publish_viewport(vp);
    let mut app = App::new(vp);
    let (actions, overlays) = (app.actions(), app.overlays());
    actions.register("Save", None, || {});
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = seen.clone();
    app.mount(move |cx| {
        let status = cx.signal(String::new());
        CommandPalette::new(&actions)
            .overlays(&overlays)
            .on_dismiss(move |why| {
                status.set(format!("{why:?}"));
                log.borrow_mut().push(status.get_untracked());
            })
            .open(cx)
            .expect("room for the palette");
        crate::ui::text("body")
    })
    .unwrap();
    app.shutdown();
    assert_eq!(*seen.borrow(), ["AnchorGone"]);
}
