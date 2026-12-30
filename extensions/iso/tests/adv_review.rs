//! Adversarial review probes (release-audit wave, 2026-12-30).
//!
//! Each test pins a claim the crate's docs make, exercised with the
//! inputs the happy-path tests avoid: non-power-of-two geometry,
//! fractional focus, mid-gesture rebuilds (the widget's OWN documented
//! usage pattern: mutate shared state in `on_tile`, bump a signal),
//! extreme blit coordinates, ticker cap boundaries.

use std::cell::RefCell;
use std::rc::Rc;

use abstracttui::base::{Point, Rgba, Size};
use abstracttui::gfx::{Bitmap, MosaicMode};
use abstracttui::layout::Style as LayoutStyle;
use abstracttui::reactive::create_root;
use abstracttui::theme::default_theme;
use abstracttui::ui::{
    dyn_view, BufferCanvas, Mods, MouseButton, MouseEvent, MouseKind, UiEvent, UiTree,
};
use abstracttui_iso::{
    blit_over, IsoCamera, IsoMap, IsoView, Sprite, Ticker, Tile, TileCoord, TileEvent,
    TileEventKind, TileGeometry, TileSet,
};

const SIZE: Size = Size::new(32, 16);

fn checker_tiles() -> TileSet {
    let img = Bitmap::from_fn(32, 8, |x, _| {
        if x < 16 {
            Rgba::rgb(30, 120, 40)
        } else {
            Rgba::rgb(210, 190, 130)
        }
    });
    TileSet::from_grid(img, 16, 8, 8)
}

fn mouse(tree: &mut UiTree, kind: MouseKind, x: i32, y: i32) {
    tree.dispatch(&UiEvent::Mouse(MouseEvent {
        pos: Point::new(x, y),
        kind,
        mods: Mods::NONE,
    }));
}

fn draw(tree: &mut UiTree) {
    let mut canvas = BufferCanvas::new(SIZE);
    tree.draw(&mut canvas);
}

/// FINDING (doc honesty): lib.rs claims "IsoCamera::project and
/// IsoCamera::unproject are exact inverses at elevation 0
/// (golden-tested)". That is only true when the half-extents are powers
/// of two AND focus/coordinates are dyadic (the in-crate golden's
/// inputs). On awkward-but-legal inputs the round trip is merely
/// approximate — e.g. tile_w 14, focus (10.3, 7.7): (0.1, 0.2) comes
/// back as (0.10000034, 0.20000018). This test pins the TRUE property
/// (tight tolerance, far below the 0.5 that would flip a pick); the
/// doc claim should be qualified, not the math changed.
#[test]
fn unproject_inverts_project_within_float_dust_on_awkward_inputs() {
    let c = IsoCamera::new(
        TileGeometry {
            tile_w: 14,
            tile_h: 6,
            elevation_step: 4,
        },
        (10.3, 7.7),
        (161, 97),
    );
    for (x, y) in [
        (0.1_f32, 0.2_f32),
        (3.3, 1.7),
        (12.34, 56.78),
        (-7.77, 3.33),
        (100.1, 0.3),
    ] {
        let (px, py) = c.project(x, y, 0.0);
        let (bx, by) = c.unproject(px, py);
        assert!(
            (bx - x).abs() < 1e-3 && (by - y).abs() < 1e-3,
            "round trip of ({x}, {y}) came back as ({bx}, {by})"
        );
    }
}

/// The consumer-visible projection property that must hold regardless
/// of float dust: picking the projected FACE CENTER of a tile answers
/// that tile, for non-power-of-two geometry and fractional focus.
#[test]
fn pick_of_a_projected_face_center_answers_that_tile() {
    let c = IsoCamera::new(
        TileGeometry {
            tile_w: 14,
            tile_h: 6,
            elevation_step: 4,
        },
        (10.3, 7.7),
        (161, 97),
    );
    for ty in -8..24 {
        for tx in -8..24 {
            let (px, py) = c.project(tx as f32 + 0.5, ty as f32 + 0.5, 0.0);
            assert_eq!(
                c.pick(px, py),
                TileCoord::new(tx, ty),
                "face center of ({tx}, {ty})"
            );
        }
    }
}

/// view.rs: "One `Down` is always balanced by one `Up`" — probed under
/// the widget's OWN documented usage: the `on_tile` handler mutates the
/// shared map and bumps a signal the surrounding `dyn_view` reads, so
/// the widget is REBUILT between the Down and the rest of the gesture
/// (exactly what the `iso` example's sculpt handler does). The tree
/// heals the pointer capture onto the rebuilt instance; the widget must
/// keep reporting the gesture.
#[test]
fn a_rebuild_mid_gesture_keeps_drag_and_up_arriving() {
    let events: Rc<RefCell<Vec<TileEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let t = default_theme().tokens;
    let mut tree = UiTree::new(SIZE);
    let ev = events.clone();
    let (_root, ()) = create_root(|cx| {
        let world = cx.signal(0u64);
        let map = Rc::new(RefCell::new(IsoMap::new(6, 6, Tile::new(0, 0))));
        let tiles = Rc::new(checker_tiles());
        let sprites = Rc::new(RefCell::new(Vec::<Sprite>::new()));
        let view = dyn_view(LayoutStyle::default().grow(1.0), move || {
            let _ = world.get(); // the world signal: any sculpt rebuilds us
            let ev = ev.clone();
            IsoView::new(map.clone(), tiles.clone(), sprites.clone())
                .focus(2.5, 2.5)
                .mode(MosaicMode::HalfBlock)
                .on_tile(move |e| {
                    ev.borrow_mut().push(e);
                    if e.kind == TileEventKind::Down {
                        // The documented app pattern: mutate + bump.
                        world.update(|w| *w += 1);
                    }
                })
                .element(&t)
                .build()
        });
        tree.mount(cx, view);
    });

    draw(&mut tree); // solve layout
    mouse(&mut tree, MouseKind::Down(MouseButton::Left), 16, 8);
    draw(&mut tree); // a frame passes, as it would in the app
    mouse(&mut tree, MouseKind::Drag(MouseButton::Left), 18, 9);
    draw(&mut tree);
    mouse(&mut tree, MouseKind::Up(MouseButton::Left), 18, 9);

    let kinds: Vec<TileEventKind> = events.borrow().iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        vec![TileEventKind::Down, TileEventKind::Drag, TileEventKind::Up],
        "gesture must survive its own signal-driven rebuild"
    );
}

/// blit_over at the integer extremes: huge source rects, dst offsets at
/// i32 bounds — must clip, never panic, never wrap.
#[test]
fn blit_over_survives_integer_extremes() {
    let mut dst = Bitmap::new(8, 8, Rgba::rgb(1, 1, 1));
    let src = Bitmap::new(4, 4, Rgba::rgb(9, 9, 9));
    blit_over(&mut dst, &src, 0, 0, u32::MAX, u32::MAX, i32::MIN, i32::MIN);
    blit_over(&mut dst, &src, 0, 0, u32::MAX, u32::MAX, i32::MAX, i32::MAX);
    blit_over(&mut dst, &src, u32::MAX, u32::MAX, 4, 4, 0, 0);
    assert_eq!(
        dst.get(0, 0).unwrap(),
        Rgba::rgb(1, 1, 1),
        "all clipped out"
    );
    blit_over(&mut dst, &src, 2, 2, u32::MAX, u32::MAX, -1, -1);
    assert_eq!(dst.get(0, 0).unwrap(), Rgba::rgb(9, 9, 9));
    assert_eq!(dst.get(1, 1).unwrap(), Rgba::rgb(1, 1, 1));
}

/// from_grid anchors for ODD face heights: the anchor row must be the
/// true center row of the bottom `face_h` rows.
#[test]
fn from_grid_anchors_odd_faces_on_their_center_row() {
    let img = Bitmap::new(15, 21, Rgba::TRANSPARENT);
    // 15x21 cell, 7 px face: face rows 14..21, center row index 17.
    let set = TileSet::from_grid(img, 15, 21, 7);
    let e = set.get(0).unwrap();
    assert_eq!(e.anchor_y, 21 - 4, "center row of a 7-row face");
    // face_h taller than the cell clamps to the cell.
    let img = Bitmap::new(8, 4, Rgba::TRANSPARENT);
    let set = TileSet::from_grid(img, 8, 4, 100);
    assert_eq!(set.get(0).unwrap().anchor_y, 4 - 2);
}

/// Ticker at the cap boundary: exactly `cap` due steps must pass
/// through UNCAPPED (remainder preserved), one past the cap drops the
/// backlog.
#[test]
fn ticker_cap_boundary_is_exact() {
    use std::time::{Duration, Instant};
    let mut t = Ticker::new(Duration::from_millis(10)).catch_up_cap(3);
    let t0 = Instant::now();
    t.advance(t0);
    // 35 ms = 3 due + 5 ms remainder: at the cap, NOT over it.
    assert_eq!(t.advance(t0 + Duration::from_millis(35)), 3);
    assert_eq!(
        t.advance(t0 + Duration::from_millis(40)),
        1,
        "remainder kept at the cap boundary"
    );
    // One step past the cap: capped and the remainder dropped.
    let mut t = Ticker::new(Duration::from_millis(10)).catch_up_cap(3);
    t.advance(t0);
    assert_eq!(t.advance(t0 + Duration::from_millis(45)), 3);
    assert_eq!(
        t.advance(t0 + Duration::from_millis(55)),
        1,
        "clean restart"
    );
}
