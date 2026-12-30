//! Disclosure fold MOTION tests: the animated body region under a
//! deterministic clock (`run_frame_tasks(now)` with explicit
//! instants). The instant path has its own suite; here we prove the
//! flight — monotone growth, the fold that stays mounted until it
//! lands, mid-flight retargeting, `motion(ZERO)` falling back to the
//! instant path verbatim, and zero idle cost once settled.

use std::time::{Duration, Instant};

use super::*;
use crate::base::Size;
use crate::reactive::{flush_effects, frame_tasks_pending, run_due_timers, run_frame_tasks};
use crate::theme::default_theme;
use crate::ui::{BufferCanvas, UiTree};
use crate::widgets::itest_util::{click, mount_widget, render};

const FLIGHT: Duration = Duration::from_millis(160);

/// One settle pass at an EXPLICIT instant: timers (the scroll extent
/// probe), frame tasks (the animate follower), effects, layout, draw —
/// repeated until that instant has nothing left to say.
fn settle_at(tree: &mut UiTree, size: Size, now: Instant) -> BufferCanvas {
    flush_effects();
    tree.layout();
    let mut canvas = render(tree, size);
    for _ in 0..6 {
        let fired = run_due_timers(now) + run_frame_tasks(now);
        flush_effects();
        tree.layout();
        canvas = render(tree, size);
        if fired == 0 && !tree.has_pending_work() {
            break;
        }
    }
    canvas
}

fn body_rows(canvas: &BufferCanvas, h: i32) -> usize {
    (0..h)
        .filter(|&y| canvas.row_text(y).contains("line "))
        .count()
}

fn eight_lines() -> String {
    (0..8)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn mount_motion(size: Size, motion: Duration) -> (crate::reactive::RootScope, UiTree) {
    let t = default_theme().tokens;
    mount_widget(size, move |cx| {
        Element::new()
            .style(LayoutStyle::column())
            .child(
                Disclosure::text("log", eight_lines())
                    .motion(motion)
                    .element(cx, &t)
                    .build(),
            )
            .build()
    })
}

#[test]
fn an_animated_unfold_grows_monotonically_and_lands_at_the_settled_height() {
    let size = Size::new(30, 14);
    let (_root, mut tree) = mount_motion(size, FLIGHT);
    let t0 = Instant::now();
    settle_at(&mut tree, size, t0);

    click(&mut tree, 3, 0);
    // Intent is instant: the glyph flips before any flight lands.
    let canvas = settle_at(&mut tree, size, t0);
    assert!(canvas.row_text(0).contains('▾'), "glyph flips at the click");

    let mut last = body_rows(&canvas, size.h);
    let mut grew = false;
    for ms in [20_u64, 50, 80, 110, 140, 170, 240] {
        let canvas = settle_at(&mut tree, size, t0 + Duration::from_millis(ms));
        let rows = body_rows(&canvas, size.h);
        assert!(
            rows >= last,
            "flight never shrinks on an unfold: {rows} after {last} at {ms}ms"
        );
        if rows > last {
            grew = true;
        }
        last = rows;
    }
    assert!(grew, "the body actually grew across the flight");
    assert_eq!(last, 8, "landed at the full body height");
    assert_eq!(
        frame_tasks_pending(),
        0,
        "settled flight leaves no idle frame task"
    );
}

#[test]
fn a_folded_mount_arms_no_phantom_flight() {
    let size = Size::new(30, 14);
    let (_root, mut tree) = mount_motion(size, FLIGHT);
    settle_at(&mut tree, size, Instant::now());
    assert_eq!(
        frame_tasks_pending(),
        0,
        "a card mounted folded animates nothing"
    );
}

#[test]
fn motion_zero_renders_byte_identically_to_the_instant_path() {
    let size = Size::new(30, 14);
    let t0 = Instant::now();
    let (_root_a, mut with_zero) = mount_motion(size, Duration::ZERO);
    let t = default_theme().tokens;
    let (_root_b, mut instant) = mount_widget(size, move |cx| {
        Element::new()
            .style(LayoutStyle::column())
            .child(
                Disclosure::text("log", eight_lines())
                    .element(cx, &t)
                    .build(),
            )
            .build()
    });
    for tree in [&mut with_zero, &mut instant] {
        settle_at(tree, size, t0);
        click(tree, 3, 0);
    }
    let a = settle_at(&mut with_zero, size, t0);
    let b = settle_at(&mut instant, size, t0);
    for y in 0..size.h {
        assert_eq!(
            a.row_text(y),
            b.row_text(y),
            "motion(ZERO) must be the instant path, row {y}"
        );
    }
    assert_eq!(frame_tasks_pending(), 0, "no flight was ever armed");
}

#[test]
fn an_animated_fold_keeps_the_body_mounted_until_the_flight_lands() {
    let size = Size::new(30, 14);
    let (_root, mut tree) = mount_motion(size, FLIGHT);
    let t0 = Instant::now();
    settle_at(&mut tree, size, t0);
    click(&mut tree, 3, 0);
    // Stepped instants, like a real frame loop (a flight stamps its
    // start at the first frame task after arming, so one big jump
    // would stall it at t=0): opener, measure, retargeted flight, land.
    let mut open = 0;
    for ms in [0_u64, 100, 200, 400, 800] {
        let c = settle_at(&mut tree, size, t0 + Duration::from_millis(ms));
        open = body_rows(&c, size.h);
    }
    assert_eq!(open, 8, "fully open before the fold");
    let landed = t0 + Duration::from_millis(800);

    click(&mut tree, 3, 0); // fold
    let canvas = settle_at(&mut tree, size, landed);
    assert!(canvas.row_text(0).contains('▸'), "intent is instant");
    let mid = settle_at(&mut tree, size, landed + Duration::from_millis(60));
    let mid_rows = body_rows(&mid, size.h);
    assert!(
        mid_rows > 0 && mid_rows < 8,
        "mid-flight the body is still mounted, part-way down: {mid_rows}"
    );
    let end = settle_at(&mut tree, size, landed + Duration::from_millis(400));
    assert_eq!(body_rows(&end, size.h), 0, "landed fold unmounts the body");
    assert_eq!(frame_tasks_pending(), 0, "landed fold leaves no idle task");
}

#[test]
fn a_mid_flight_fold_retargets_from_the_current_height_without_a_jump() {
    let size = Size::new(30, 14);
    let (_root, mut tree) = mount_motion(size, FLIGHT);
    let t0 = Instant::now();
    settle_at(&mut tree, size, t0);
    click(&mut tree, 3, 0); // unfold
    settle_at(&mut tree, size, t0); // stamp the opener flight
    settle_at(&mut tree, size, t0 + Duration::from_millis(30));
    let mid_t = t0 + Duration::from_millis(60);
    let before = body_rows(&settle_at(&mut tree, size, mid_t), size.h);
    assert!(before > 0, "flight under way");

    click(&mut tree, 3, 0); // fold, mid-flight
    let after = body_rows(
        &settle_at(&mut tree, size, mid_t + Duration::from_millis(10)),
        size.h,
    );
    assert!(
        after <= before + 1,
        "retarget flies from the current height, no flash to full: {after} vs {before}"
    );
    let end = settle_at(&mut tree, size, mid_t + Duration::from_millis(500));
    assert_eq!(
        body_rows(&end, size.h),
        0,
        "retargeted fold still lands shut"
    );
}

#[test]
fn the_body_cap_still_rules_an_animated_unfold() {
    let size = Size::new(30, 14);
    let t = default_theme().tokens;
    let (_root, mut tree) = mount_widget(size, move |cx| {
        Element::new()
            .style(LayoutStyle::column())
            .child(
                Disclosure::text("log", eight_lines())
                    .motion(FLIGHT)
                    .max_body_rows(3)
                    .element(cx, &t)
                    .build(),
            )
            .build()
    });
    let t0 = Instant::now();
    settle_at(&mut tree, size, t0);
    click(&mut tree, 3, 0);
    // The cap rules every instant of the flight, and the retargeted
    // flight (1-row opener, then the measured goal) lands AT the cap.
    let mut last = 0;
    for ms in [50_u64, 150, 400, 800] {
        let canvas = settle_at(&mut tree, size, t0 + Duration::from_millis(ms));
        last = body_rows(&canvas, size.h);
        assert!(last <= 3, "the cap rules mid-flight: {last} rows at {ms}ms");
    }
    assert_eq!(last, 3, "flight lands at the cap");
}

#[test]
fn disposing_the_tree_mid_flight_is_inert() {
    let size = Size::new(30, 14);
    let (_root, mut tree) = mount_motion(size, FLIGHT);
    let t0 = Instant::now();
    settle_at(&mut tree, size, t0);
    click(&mut tree, 3, 0);
    settle_at(&mut tree, size, t0 + Duration::from_millis(40));
    drop(tree);
    // The follower's output signal is dead; the task must retire on
    // its own instead of panicking on a disposed write.
    for ms in [60_u64, 200, 500] {
        run_frame_tasks(t0 + Duration::from_millis(ms));
        flush_effects();
    }
    assert_eq!(
        frame_tasks_pending(),
        0,
        "a dead flight drains out of the frame-task list"
    );
}
