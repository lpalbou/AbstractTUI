//! IsoView acceptance: the widget a fresh app author would mount from
//! the README alone, rendered through the engine's REAL headless tree
//! (public API only, ADR-0004) and poked with real dispatched mouse
//! events — coverage, determinism, stats publication, tile gestures
//! (down / drag / up with capture balance), hover dedupe, and wheel.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use abstracttui::base::{Point, Size};
use abstracttui::gfx::{Bitmap, MosaicMode};
use abstracttui::reactive::create_root;
use abstracttui::theme::default_theme;
use abstracttui::ui::{BufferCanvas, Mods, MouseButton, MouseEvent, MouseKind, UiEvent, UiTree};
use abstracttui_iso::{
    IsoMap, IsoView, RenderStats, Sprite, Tile, TileCoord, TileEvent, TileEventKind, TileGeometry,
    TileSet,
};

const SIZE: Size = Size::new(32, 16);

fn checker_tiles() -> TileSet {
    // Two 16x8 solid diamondless faces (full rects keep coverage
    // deterministic): kind 0 dark green, kind 1 light sand.
    let img = Bitmap::from_fn(32, 8, |x, _| {
        if x < 16 {
            abstracttui::base::Rgba::rgb(30, 120, 40)
        } else {
            abstracttui::base::Rgba::rgb(210, 190, 130)
        }
    });
    TileSet::from_grid(img, 16, 8, 8)
}

struct Rig {
    _root: abstracttui::reactive::RootScope,
    tree: UiTree,
    events: Rc<RefCell<Vec<TileEvent>>>,
    hovers: Rc<RefCell<Vec<Option<TileCoord>>>>,
    wheel: Rc<RefCell<Vec<f32>>>,
    stats: Rc<Cell<RenderStats>>,
}

fn rig() -> Rig {
    rig_at(1)
}

/// `ss > 1`: the same scene with `ss`x-scaled geometry under
/// `supersample(ss)` — identical on-screen tile extent, antialiased.
fn rig_at(ss: u32) -> Rig {
    let map = Rc::new(RefCell::new(IsoMap::new(6, 6, Tile::new(0, 0))));
    map.borrow_mut().set(TileCoord::new(2, 2), Tile::new(1, 0));
    let tiles = Rc::new(checker_tiles());
    let sprites = Rc::new(RefCell::new(vec![Sprite::new(2.5, 2.5, 1)]));

    let events: Rc<RefCell<Vec<TileEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let hovers: Rc<RefCell<Vec<Option<TileCoord>>>> = Rc::new(RefCell::new(Vec::new()));
    let wheel: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    let stats: Rc<Cell<RenderStats>> = Rc::new(Cell::new(RenderStats::default()));

    let (ev, hv, wh, st) = (events.clone(), hovers.clone(), wheel.clone(), stats.clone());
    let t = default_theme().tokens;
    let mut tree = UiTree::new(SIZE);
    let (_root, ()) = create_root(|cx| {
        let base = TileGeometry::default();
        let view = IsoView::new(map, tiles, sprites)
            .geometry(TileGeometry {
                tile_w: base.tile_w * ss,
                tile_h: base.tile_h * ss,
                elevation_step: base.elevation_step * ss,
            })
            .supersample(ss)
            .focus(2.5, 2.5)
            .mode(MosaicMode::HalfBlock)
            .background(abstracttui::base::Rgba::rgb(10, 10, 20))
            .stats_into(st)
            .on_tile(move |e| ev.borrow_mut().push(e))
            .on_hover(move |h| hv.borrow_mut().push(h))
            .on_wheel(move |d| wh.borrow_mut().push(d))
            .element(&t)
            .build();
        tree.mount(cx, view);
    });
    Rig {
        _root,
        tree,
        events,
        hovers,
        wheel,
        stats,
    }
}

fn draw(tree: &mut UiTree) -> Vec<String> {
    let mut canvas = BufferCanvas::new(SIZE);
    tree.draw(&mut canvas);
    (0..SIZE.h)
        .map(|y| {
            (0..SIZE.w)
                .map(|x| {
                    let (ch, fg, bg) = canvas.cell(Point::new(x, y)).unwrap();
                    format!("{ch}:{fg:?}:{bg:?}")
                })
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect()
}

fn mouse(tree: &mut UiTree, kind: MouseKind, x: i32, y: i32) {
    tree.dispatch(&UiEvent::Mouse(MouseEvent {
        pos: Point::new(x, y),
        kind,
        mods: Mods::NONE,
    }));
}

#[test]
fn the_scene_paints_deterministically_and_publishes_honest_stats() {
    let mut r = rig();
    let a = draw(&mut r.tree);
    // Real coverage: a painted cell carries a glyph or an opaque
    // background (the scene's background is opaque). Delete the draw
    // and this goes RED — the adversarial review caught the first
    // version of this filter passing on an all-blank canvas.
    let mut canvas = BufferCanvas::new(SIZE);
    r.tree.draw(&mut canvas);
    let painted = (0..SIZE.h)
        .flat_map(|y| (0..SIZE.w).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let (ch, _fg, bg) = canvas.cell(Point::new(x, y)).unwrap();
            ch != ' ' || bg.a != 0
        })
        .count();
    assert!(
        painted > (SIZE.w as usize * SIZE.h as usize) / 2,
        "the map must reach the cells: {painted}"
    );

    let st = r.stats.get();
    assert!(st.tiles > 0, "stats published after draw: {st:?}");
    assert_eq!(st.sprites, 1, "{st:?}");
    assert_eq!(st.missing, 0, "complete frame: {st:?}");

    let b = draw(&mut r.tree);
    assert_eq!(a, b, "same props, same cells");
}

#[test]
fn tile_gestures_balance_and_land_on_the_focused_tile() {
    let mut r = rig();
    draw(&mut r.tree); // solve layout so hit testing has rects

    // HalfBlock = 1x2 px per cell; viewport (32, 32) px centered on
    // focus (2.5, 2.5). Cell (16, 8) probes pixel (16.5, 17) which
    // unprojects inside tile (2, 2) — the widget's cell->tile math.
    mouse(&mut r.tree, MouseKind::Down(MouseButton::Left), 16, 8);
    mouse(&mut r.tree, MouseKind::Drag(MouseButton::Left), 17, 8);
    // Release far off the map: the Up must STILL arrive (gesture
    // balance), with the raw ground-plane coordinate.
    mouse(&mut r.tree, MouseKind::Up(MouseButton::Left), 31, 15);

    let ev = r.events.borrow();
    assert_eq!(ev.len(), 3, "{ev:?}");
    assert_eq!(
        (ev[0].kind, ev[0].button, ev[0].coord),
        (TileEventKind::Down, MouseButton::Left, TileCoord::new(2, 2))
    );
    assert_eq!(ev[1].kind, TileEventKind::Drag);
    assert_eq!(ev[2].kind, TileEventKind::Up);
    assert_ne!(ev[2].coord, TileCoord::new(2, 2), "raw coord, unclamped");
}

#[test]
fn right_button_reports_itself() {
    let mut r = rig();
    draw(&mut r.tree);
    mouse(&mut r.tree, MouseKind::Down(MouseButton::Right), 16, 8);
    mouse(&mut r.tree, MouseKind::Up(MouseButton::Right), 16, 8);
    let ev = r.events.borrow();
    assert_eq!(ev[0].button, MouseButton::Right);
    assert_eq!(ev.len(), 2);
}

#[test]
fn a_chorded_second_button_is_suppressed_and_balance_holds() {
    // Adversarial-review finding: Down(L), Down(R) used to fire two
    // Downs and swallow one Up. The second button is now mute: one
    // Down, one Up, both in the first button's voice.
    let mut r = rig();
    draw(&mut r.tree);
    mouse(&mut r.tree, MouseKind::Down(MouseButton::Left), 16, 8);
    mouse(&mut r.tree, MouseKind::Down(MouseButton::Right), 16, 8);
    mouse(&mut r.tree, MouseKind::Up(MouseButton::Right), 16, 8);
    mouse(&mut r.tree, MouseKind::Up(MouseButton::Left), 16, 8);
    let ev = r.events.borrow();
    let kinds: Vec<_> = ev.iter().map(|e| (e.kind, e.button)).collect();
    assert_eq!(
        kinds,
        vec![
            (TileEventKind::Down, MouseButton::Left),
            (TileEventKind::Up, MouseButton::Left),
        ],
        "{ev:?}"
    );
}

#[test]
fn hover_dedupes_and_reports_off_map_as_none() {
    let mut r = rig();
    draw(&mut r.tree);
    mouse(&mut r.tree, MouseKind::Move, 16, 8);
    mouse(&mut r.tree, MouseKind::Move, 16, 8); // same tile: no refire
    mouse(&mut r.tree, MouseKind::Move, 0, 0); // tile (-1, 1): off-map
    let hv = r.hovers.borrow();
    assert_eq!(*hv, vec![Some(TileCoord::new(2, 2)), None], "{hv:?}");
}

#[test]
fn the_wheel_reports_signed_notches() {
    let mut r = rig();
    draw(&mut r.tree);
    mouse(&mut r.tree, MouseKind::ScrollUp, 10, 8);
    mouse(&mut r.tree, MouseKind::ScrollDown, 10, 8);
    assert_eq!(*r.wheel.borrow(), vec![1.0, -1.0]);
}

#[test]
fn an_interactive_scene_owns_left_drags() {
    // The Viewport3D precedent: a paint-terrain drag must not fight
    // screen select mode. Wiring on_tile claims the drag zone.
    let mut r = rig();
    draw(&mut r.tree);
    assert!(r.tree.press_probe_at(Point::new(16, 8)).drag_owner);
}

#[test]
fn supersampling_blends_edges_without_moving_picks_or_honesty() {
    // Same scene, same extent: 2x geometry under supersample(2). The
    // box filter must change edge cells, and NOTHING else may move —
    // determinism holds, the honesty counters match, and the center
    // cell still picks tile (2, 2).
    let mut plain = rig();
    let mut smooth = rig_at(2);
    let fa = draw(&mut plain.tree);
    let fb = draw(&mut smooth.tree);
    assert_ne!(fa, fb, "antialiasing must reach the cells");
    assert_eq!(fb, draw(&mut smooth.tree), "same props, same cells");

    let st = smooth.stats.get();
    assert_eq!(st.missing, 0, "{st:?}");
    assert_eq!(st.sprites, 1, "{st:?}");
    assert_eq!(st.tiles, plain.stats.get().tiles, "same culled extent");

    mouse(&mut smooth.tree, MouseKind::Down(MouseButton::Left), 16, 8);
    mouse(&mut smooth.tree, MouseKind::Up(MouseButton::Left), 16, 8);
    let ev = smooth.events.borrow();
    assert_eq!(ev[0].coord, TileCoord::new(2, 2), "{ev:?}");
}
