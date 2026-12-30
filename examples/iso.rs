//! iso — a Populous-style island sandbox on `abstracttui-iso`.
//!
//! Demonstrates the whole extension: a procedurally generated island
//! (`IsoMap` with per-tile elevation), tile art painted in code (no
//! asset files — `TileSet` entries over one `Bitmap`), wandering
//! walker sprites advanced by a fixed-timestep `Ticker`, hover
//! highlighting as a plain sprite, terrain sculpting from `on_tile`
//! gestures, and the honesty line (`RenderStats`) in the status bar.
//!
//! Usage: `cargo run --example iso`
//!   `--software-pointer` draws the cell cursor + enables hover
//!   highlights in terminals without any-motion reporting.
//!   `--caps` prints the capability report and exits.
//!
//! Keys: LMB raise · RMB lower (drag sculpts) · wheel/arrows scroll ·
//! 1/2/3/4 mosaic density · r new island · q quit.

mod common;

use std::cell::{Cell as StdCell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use abstracttui::gfx::{Bitmap, MosaicMode};
use abstracttui::prelude::*;
use abstracttui::reactive::after;
use abstracttui_iso::{
    IsoMap, IsoView, RenderStats, Sprite, Ticker, Tile, TileCoord, TileEntry, TileEventKind,
    TileGeometry, TileSet,
};

const MAP_W: i32 = 28;
const MAP_H: i32 = 28;
const MAX_ELEV: u8 = 4;
const WALKERS: usize = 4;

const WATER: u16 = 0;
const SAND: u16 = 1;
const GRASS: u16 = 2;
const ROCK: u16 = 3;
const HILITE: u16 = 4;
const TREE: u16 = 5;
const WALKER: u16 = 6;

const MODES: [(MosaicMode, &str); 4] = [
    (MosaicMode::HalfBlock, "halfblock"),
    (MosaicMode::Quadrant, "quadrant"),
    (MosaicMode::Sextant, "sextant"),
    (MosaicMode::Braille, "braille"),
];

const TICK: Duration = Duration::from_millis(120);

/// Tiny deterministic PRNG (an LCG): island shapes and walker whims
/// without a dependency.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }
}

fn kind_for(elevation: u8) -> u16 {
    match elevation {
        0 => WATER,
        1 => SAND,
        2 | 3 => GRASS,
        _ => ROCK,
    }
}

/// Supersampling factor: the scene is rendered at SCALE x the cell
/// grid and box-averaged down by `IsoView::supersample`, so diamond
/// edges and cliffs come out antialiased in ANY terminal — geometry
/// and all painted art below are in rendered (SCALE x) pixels.
const SCALE: u32 = 3;

/// The projection, in rendered pixels (16x8 faces on screen).
fn geometry() -> TileGeometry {
    TileGeometry {
        tile_w: 16 * SCALE,
        tile_h: 8 * SCALE,
        elevation_step: 4 * SCALE,
    }
}

/// How far one terrain entry's cliff skirt reaches below its face:
/// deep enough to cover the biggest elevation drop, so steps read as
/// solid ground, never as holes.
const SKIRT: u32 = MAX_ELEV as u32 * 4 * SCALE;

/// Half-width of the diamond face at rendered row `r`.
fn face_half(r: u32) -> f32 {
    let h = (8 * SCALE) as f32;
    (1.0 - ((r as f32 + 0.5) / h - 0.5).abs() * 2.0) * (8 * SCALE) as f32
}

/// Paint one diamond face at `(ox, oy)`: top half `hi`, bottom half
/// `lo` (a cheap sun-from-the-north shading).
fn paint_face(img: &mut Bitmap, ox: u32, oy: u32, hi: Rgba, lo: Rgba) {
    for r in 0..8 * SCALE {
        for x in 0..16 * SCALE {
            if (x as f32 + 0.5 - (8 * SCALE) as f32).abs() < face_half(r) {
                img.set(ox + x, oy + r, if r < 4 * SCALE { hi } else { lo });
            }
        }
    }
}

/// A terrain entry: the face plus a cliff skirt — the diamond's lower
/// silhouette extended `SKIRT` rows down in two side shades. On flat
/// ground the next rows' faces overdraw the skirt entirely; where a
/// neighbor sits lower, exactly the elevation difference stays
/// visible as a wall.
fn paint_terrain(img: &mut Bitmap, ox: u32, hi: Rgba, lo: Rgba, side: Rgba) {
    paint_face(img, ox, 0, hi, lo);
    let dark = Rgba::rgb(
        (side.r as u32 * 7 / 10) as u8,
        (side.g as u32 * 7 / 10) as u8,
        (side.b as u32 * 7 / 10) as u8,
    );
    for x in 0..16 * SCALE {
        // The last face row this column covers; the skirt starts
        // right below it.
        let bottom = (4 * SCALE..8 * SCALE)
            .rev()
            .find(|r| (x as f32 + 0.5 - (8 * SCALE) as f32).abs() < face_half(*r))
            .unwrap_or(4 * SCALE - 1);
        for r in (bottom + 1)..(8 * SCALE + SKIRT) {
            img.set(ox + x, r, if x < 8 * SCALE { dark } else { side });
        }
    }
}

/// All the art, painted in code at SCALE x resolution: four terrain
/// entries (face + cliff skirt), a translucent highlight face, an
/// overheight tree, a walker. One atlas bitmap, entries pushed in
/// kind order.
fn build_tiles() -> TileSet {
    let s = SCALE;
    let mut img = Bitmap::new(64 * s, 40 * s, Rgba::TRANSPARENT);
    let terrain = [
        // (top, bottom, cliff side)
        (
            Rgba::rgb(38, 92, 160),
            Rgba::rgb(30, 74, 132),
            Rgba::rgb(24, 56, 100),
        ), // water
        (
            Rgba::rgb(214, 190, 132),
            Rgba::rgb(188, 162, 104),
            Rgba::rgb(150, 126, 82),
        ), // sand
        (
            Rgba::rgb(74, 138, 58),
            Rgba::rgb(56, 108, 44),
            Rgba::rgb(110, 86, 56),
        ), // grass over earth
        (
            Rgba::rgb(128, 124, 120),
            Rgba::rgb(96, 92, 90),
            Rgba::rgb(74, 70, 68),
        ), // rock
    ];
    for (i, (hi, lo, side)) in terrain.iter().enumerate() {
        paint_terrain(&mut img, i as u32 * 16 * s, *hi, *lo, *side);
    }
    // Second band (y = 24 * SCALE): the non-terrain art.
    // Highlight: a translucent white face, composited by blit_over.
    paint_face(
        &mut img,
        0,
        24 * s,
        Rgba::new(255, 255, 255, 110),
        Rgba::new(255, 255, 255, 110),
    );
    // Tree: canopy over trunk, feet at bottom center.
    for y in 9 * s..14 * s {
        for x in 3 * s..5 * s {
            img.set(16 * s + x, 24 * s + y, Rgba::rgb(96, 64, 32));
        }
    }
    for y in 0..9 * s {
        for x in 0..8 * s {
            let (dx, dy) = (
                (x as f32 + 0.5) / s as f32 - 3.5,
                (y as f32 + 0.5) / s as f32 - 4.0,
            );
            if dx * dx / 16.0 + dy * dy / 20.0 <= 1.0 {
                img.set(16 * s + x, 24 * s + y, Rgba::rgb(34, 120, 50));
            }
        }
    }
    // Walker: a little standing figure.
    for y in 3 * s..8 * s {
        for x in s..3 * s {
            img.set(32 * s + x, 24 * s + y, Rgba::rgb(200, 70, 40));
        }
    }
    for y in 0..3 * s {
        for x in s..3 * s {
            img.set(32 * s + x, 24 * s + y, Rgba::rgb(240, 200, 160));
        }
    }

    let mut set = TileSet::new(img);
    for i in 0..4 {
        set.push(TileEntry {
            x: i * 16 * s,
            y: 0,
            w: 16 * s,
            h: 8 * s + SKIRT,
            anchor_x: 8 * s,
            anchor_y: 4 * s,
        });
    }
    set.push(TileEntry {
        x: 0,
        y: 24 * s,
        w: 16 * s,
        h: 8 * s,
        anchor_x: 8 * s,
        anchor_y: 4 * s,
    });
    set.push(TileEntry {
        x: 16 * s,
        y: 24 * s,
        w: 8 * s,
        h: 14 * s,
        anchor_x: 4 * s,
        anchor_y: 13 * s,
    });
    set.push(TileEntry {
        x: 32 * s,
        y: 24 * s,
        w: 4 * s,
        h: 8 * s,
        anchor_x: 2 * s,
        anchor_y: 7 * s,
    });
    set
}

/// A radial-falloff island: noisy height field, one smoothing pass
/// (coherent plateaus instead of per-tile bumps), elevation 0..=4,
/// kinds from height, trees scattered on grass.
fn generate(seed: u64) -> (IsoMap, Vec<TileCoord>) {
    let mut rng = Lcg(seed);
    let (cx, cy) = (MAP_W as f32 / 2.0, MAP_H as f32 / 2.0);
    let idx = |x: i32, y: i32| (y * MAP_W + x) as usize;
    let mut field = vec![0f32; (MAP_W * MAP_H) as usize];
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            let dx = (x as f32 + 0.5 - cx) / cx;
            let dy = (y as f32 + 0.5 - cy) / cy;
            let dist = (dx * dx + dy * dy).sqrt();
            field[idx(x, y)] = (1.15 - dist * 1.45) * 4.0 + (rng.unit() - 0.5) * 3.2;
        }
    }
    let mut smooth = field.clone();
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            let (mut sum, mut n) = (0.0, 0);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < MAP_W && ny < MAP_H {
                        sum += field[idx(nx, ny)];
                        n += 1;
                    }
                }
            }
            smooth[idx(x, y)] = sum / n as f32;
        }
    }

    let mut map = IsoMap::new(MAP_W, MAP_H, Tile::new(WATER, 0));
    let mut trees = Vec::new();
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            let elevation = (smooth[idx(x, y)].round().max(0.0) as u8).min(MAX_ELEV);
            let at = TileCoord::new(x, y);
            map.set(at, Tile::new(kind_for(elevation), elevation));
            if kind_for(elevation) == GRASS && rng.next() % 9 == 0 {
                trees.push(at);
            }
        }
    }
    (map, trees)
}

struct Walker {
    x: f32,
    y: f32,
    tx: f32,
    ty: f32,
}

fn spawn_walkers(map: &IsoMap, rng: &mut Lcg) -> Vec<Walker> {
    let mut out = Vec::new();
    let mut tries = 0;
    while out.len() < WALKERS && tries < 500 {
        tries += 1;
        let x = rng.next() as i32 % MAP_W;
        let y = rng.next() as i32 % MAP_H;
        let at = TileCoord::new(x, y);
        if map.get(at).is_some_and(|t| t.kind == GRASS) {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            out.push(Walker {
                x: fx,
                y: fy,
                tx: fx,
                ty: fy,
            });
        }
    }
    out
}

/// One simulation step: stroll toward the target, pick a new dry
/// target on arrival.
fn step_walkers(walkers: &mut [Walker], map: &IsoMap, rng: &mut Lcg) {
    for w in walkers {
        let (dx, dy) = (w.tx - w.x, w.ty - w.y);
        let d = (dx * dx + dy * dy).sqrt();
        if d < 0.1 {
            for _ in 0..8 {
                let nx = (w.x + (rng.unit() - 0.5) * 8.0).clamp(0.5, MAP_W as f32 - 0.5);
                let ny = (w.y + (rng.unit() - 0.5) * 8.0).clamp(0.5, MAP_H as f32 - 0.5);
                let at = TileCoord::new(nx.floor() as i32, ny.floor() as i32);
                if map.get(at).is_some_and(|t| t.kind != WATER) {
                    w.tx = nx;
                    w.ty = ny;
                    break;
                }
            }
        } else {
            let step = 0.18_f32.min(d);
            w.x += dx / d * step;
            w.y += dy / d * step;
        }
    }
}

fn elevation_at(map: &IsoMap, x: f32, y: f32) -> f32 {
    map.get(TileCoord::new(x.floor() as i32, y.floor() as i32))
        .map_or(0.0, |t| t.elevation as f32)
}

fn main() -> abstracttui::base::Result<()> {
    if std::env::args().any(|a| a == "--caps") {
        println!(
            "{}",
            abstracttui::term::Capabilities::detect_env().summary()
        );
        return Ok(());
    }
    if !abstracttui::term::have_tty() {
        println!("iso: needs an interactive terminal — skipping cleanly");
        return Ok(());
    }
    if std::env::args().any(|a| a == "--software-pointer") {
        abstracttui::app::set_software_pointer(true);
    }

    let mut app = App::new(Size::new(100, 30));
    let caps = abstracttui::term::Capabilities::detect_env();
    if !caps.truecolor {
        app.push_startup_notice("render: 256-color quantization (no truecolor)");
    }
    let auto_mode = MosaicMode::auto(&caps).0;
    let quitter = app.quitter();

    app.mount(move |cx| {
        let theme = use_theme(cx);

        // The world: shared handles the IsoView draws from, plus one
        // bump signal that tells the view "the world changed".
        let seed0 = 0xA17A_u64;
        let (map0, trees0) = generate(seed0);
        let rng = Rc::new(RefCell::new(Lcg(seed0 ^ 0x5EED)));
        let walkers = Rc::new(RefCell::new(spawn_walkers(&map0, &mut rng.borrow_mut())));
        let map = Rc::new(RefCell::new(map0));
        let trees = Rc::new(RefCell::new(trees0));
        let tiles = Rc::new(build_tiles());
        let sprites = Rc::new(RefCell::new(Vec::<Sprite>::new()));
        let stats = Rc::new(StdCell::new(RenderStats::default()));

        let world = cx.signal(0u64);
        let focus = cx.signal((MAP_W as f32 / 2.0, MAP_H as f32 / 2.0));
        let hover = cx.signal(None::<TileCoord>);
        let mode_ix = cx.signal(MODES.iter().position(|(m, _)| *m == auto_mode).unwrap_or(0));

        // Fixed-timestep simulation on a render-rate timer: the Ticker
        // decides how many 120 ms steps are due; the signal bumps only
        // when something moved (zero idle cost stays zero-ish).
        {
            let (map, walkers, rng) = (map.clone(), walkers.clone(), rng.clone());
            fn sim_loop(
                ticker: Rc<RefCell<Ticker>>,
                map: Rc<RefCell<IsoMap>>,
                walkers: Rc<RefCell<Vec<Walker>>>,
                rng: Rc<RefCell<Lcg>>,
                world: Signal<u64>,
            ) {
                after(Duration::from_millis(33), move || {
                    let due = ticker.borrow_mut().advance(Instant::now());
                    if due > 0 {
                        let m = map.borrow();
                        for _ in 0..due {
                            step_walkers(&mut walkers.borrow_mut(), &m, &mut rng.borrow_mut());
                        }
                        drop(m);
                        world.update(|w| *w += 1);
                    }
                    sim_loop(ticker, map, walkers, rng, world);
                });
            }
            sim_loop(
                Rc::new(RefCell::new(Ticker::new(TICK))),
                map,
                walkers,
                rng,
                world,
            );
        }

        // Terrain sculpting: Down applies, Drag applies on tile CHANGE
        // (state hoisted here so mid-gesture rebuilds keep it).
        let last_sculpt: Rc<RefCell<Option<TileCoord>>> = Rc::new(RefCell::new(None));

        let scroll = move |dx: f32, dy: f32| {
            focus.update(|f| {
                f.0 = (f.0 + dx).clamp(0.0, MAP_W as f32);
                f.1 = (f.1 + dy).clamp(0.0, MAP_H as f32);
            })
        };

        let regen = {
            let (map, trees, walkers, rng) = (
                map.clone(),
                trees.clone(),
                walkers.clone(),
                rng.clone(),
            );
            move || {
                let seed = rng.borrow_mut().next() as u64 | 1;
                let (m, t) = generate(seed);
                *walkers.borrow_mut() = spawn_walkers(&m, &mut rng.borrow_mut());
                *map.borrow_mut() = m;
                *trees.borrow_mut() = t;
                world.update(|w| *w += 1);
            }
        };

        let scene = {
            let (map, trees, walkers, sprites, tiles, stats, last_sculpt) = (
                map.clone(),
                trees.clone(),
                walkers.clone(),
                sprites.clone(),
                tiles.clone(),
                stats.clone(),
                last_sculpt.clone(),
            );
            dyn_view(LayoutStyle::default().grow(1.0), move || {
                let _ = world.get();
                let f = focus.get();
                let (mode, _) = MODES[mode_ix.get()];

                // Compose this frame's sprites: trees and walkers at
                // their tiles' current elevation, then the hover face.
                {
                    let m = map.borrow();
                    let mut v: Vec<Sprite> = trees
                        .borrow()
                        .iter()
                        .map(|c| {
                            Sprite::new(c.x as f32 + 0.5, c.y as f32 + 0.5, TREE)
                                .at_elevation(m.get(*c).map_or(0, |t| t.elevation) as f32)
                        })
                        .collect();
                    v.extend(walkers.borrow().iter().map(|w| {
                        Sprite::new(w.x, w.y, WALKER)
                            .at_elevation(elevation_at(&m, w.x, w.y))
                    }));
                    if let Some(h) = hover.get() {
                        if let Some(t) = m.get(h) {
                            v.push(
                                Sprite::new(h.x as f32 + 0.5, h.y as f32 + 0.5, HILITE)
                                    .at_elevation(t.elevation as f32),
                            );
                        }
                    }
                    *sprites.borrow_mut() = v;
                }

                let sculpt = {
                    let (map, last) = (map.clone(), last_sculpt.clone());
                    move |e: abstracttui_iso::TileEvent| {
                        let apply = |at: TileCoord| {
                            let mut m = map.borrow_mut();
                            if let Some(t) = m.get_mut(at) {
                                t.elevation = match e.button {
                                    abstracttui::ui::MouseButton::Right => t.elevation.saturating_sub(1),
                                    _ => (t.elevation + 1).min(MAX_ELEV),
                                };
                                t.kind = kind_for(t.elevation);
                                true
                            } else {
                                false
                            }
                        };
                        match e.kind {
                            TileEventKind::Down => {
                                if apply(e.coord) {
                                    *last.borrow_mut() = Some(e.coord);
                                    world.update(|w| *w += 1);
                                }
                            }
                            TileEventKind::Drag => {
                                if *last.borrow() != Some(e.coord) && apply(e.coord) {
                                    *last.borrow_mut() = Some(e.coord);
                                    world.update(|w| *w += 1);
                                }
                            }
                            TileEventKind::Up => *last.borrow_mut() = None,
                        }
                    }
                };

                let t = theme.get().tokens;
                IsoView::new(map.clone(), tiles.clone(), sprites.clone())
                    .geometry(geometry())
                    .supersample(SCALE)
                    .focus(f.0, f.1)
                    .mode(mode)
                    .background(t.surface)
                    .stats_into(stats.clone())
                    .on_tile(sculpt)
                    .on_hover(move |h| hover.set(h))
                    .on_wheel(move |d| scroll(-d * 0.75, -d * 0.75))
                    .element(&t)
                    .build()
            })
        };

        let status = {
            let (map, stats) = (map.clone(), stats.clone());
            dyn_view(LayoutStyle::default().h(1), move || {
                let _ = world.get();
                let _ = theme.get();
                let st = stats.get();
                let here = hover.get().map_or("—".to_string(), |h| {
                    let e = map.borrow().get(h).map_or(0, |t| t.elevation);
                    format!("({}, {}) elev {e}", h.x, h.y)
                });
                text(format!(
                    " tile {here}  ·  tiles {} sprites {} missing {}  ·  {}",
                    st.tiles,
                    st.sprites,
                    st.missing,
                    MODES[mode_ix.get()].1
                ))
            })
        };

        let mut root = Element::new()
            .style(LayoutStyle::column())
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .shortcut(KeyChord::plain(Key::Char('r')), move |_| regen())
            .shortcut(KeyChord::plain(Key::Left), move |_| scroll(-1.0, 1.0))
            .shortcut(KeyChord::plain(Key::Right), move |_| scroll(1.0, -1.0))
            .shortcut(KeyChord::plain(Key::Up), move |_| scroll(-1.0, -1.0))
            .shortcut(KeyChord::plain(Key::Down), move |_| scroll(1.0, 1.0));
        for (i, key) in ['1', '2', '3', '4'].into_iter().enumerate() {
            root = root.shortcut(KeyChord::plain(Key::Char(key)), move |_| mode_ix.set(i));
        }
        root.child(scene)
            .child(status)
            .child(dyn_view(LayoutStyle::default().h(1), move || {
                let _ = theme.get();
                text(" LMB raise · RMB lower · drag sculpts · wheel/arrows scroll · 1-4 density · r new island · q quit")
            }))
            .build()
    })?;
    app.run()
}
