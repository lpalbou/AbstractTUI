//! IsoView: the scene as an AbstractTUI widget, in the `Viewport3D`
//! mold — pure over its props, mosaic-rendered, delta-reporting.
//!
//! The widget OWNS no game state: map, tile set and sprites arrive as
//! shared handles (`Rc<RefCell<..>>` — they are the props, mutated
//! app-side), camera focus and presentation arrive as plain values per
//! build, and interaction only REPORTS (which tile was pressed, what
//! the wheel did); the app decides what a click means. Redraws follow
//! the app's signals exactly as everywhere else in AbstractTUI: mutate
//! the shared state, bump a signal your view reads, and the rebuilt
//! element paints the new frame.
//!
//! Each draw renders map + sprites into a persistent [`Bitmap`] sized
//! `rect x` the mosaic mode's subpixel density, then mosaics it into
//! cells — a steady-state repaint reallocates nothing.
//!
//! Picking is a pure function of (props, rect, position): the event
//! handler rebuilds the same [`IsoCamera`] the draw
//! used and unprojects the cell's center pixel. Ground-plane picking —
//! see [`IsoCamera::pick`](crate::IsoCamera::pick) for the elevation
//! caveat.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use abstracttui::base::{Point, Rect, Rgba};
use abstracttui::gfx::{Bitmap, MosaicMode, MosaicRenderer};
use abstracttui::layout::Style as LayoutStyle;
use abstracttui::theme::TokenSet;
use abstracttui::ui::{Element, MouseButton, MouseKind, PointerShape, UiEvent};

use crate::atlas::TileSet;
use crate::camera::{IsoCamera, TileGeometry};
use crate::map::{IsoMap, TileCoord};
use crate::scene::{render, RenderStats};
use crate::sprite::Sprite;

/// What happened to a tile under the pointer. `coord` is the
/// GROUND-PLANE tile and is NOT bounds-checked — a drag may wander off
/// the map and an `Up` must still arrive so the app can end its
/// gesture; check `map.in_bounds(event.coord)` where it matters.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TileEvent {
    /// The ground-plane tile under the pointer (unchecked — see above).
    pub coord: TileCoord,
    /// The button that owns the gesture.
    pub button: MouseButton,
    /// Press, held motion, or release.
    pub kind: TileEventKind,
}

/// The phase of a [`TileEvent`] gesture: press, motion while held,
/// release. One `Down` is always balanced by one `Up` (the widget
/// captures the pointer for the drag).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TileEventKind {
    /// The button went down over the scene.
    Down,
    /// The pointer moved while the button was held.
    Drag,
    /// The button was released (the gesture's end).
    Up,
}

/// An isometric scene as a widget. Build with
/// [`element`](IsoView::element); see the [module docs](self) for the
/// ownership contract and the `iso` example for a full app.
pub struct IsoView {
    map: Rc<RefCell<IsoMap>>,
    tiles: Rc<TileSet>,
    sprites: Rc<RefCell<Vec<Sprite>>>,
    geometry: TileGeometry,
    focus: (f32, f32),
    mode: MosaicMode,
    background: Rgba,
    stats_into: Option<Rc<Cell<RenderStats>>>,
    on_tile: Option<Box<dyn FnMut(TileEvent)>>,
    on_hover: Option<Box<dyn FnMut(Option<TileCoord>)>>,
    on_wheel: Option<Box<dyn FnMut(f32)>>,
    layout: LayoutStyle,
}

impl IsoView {
    /// A view over shared scene handles. The handles ARE the props:
    /// mutate them app-side (gestures, a [`Ticker`](crate::Ticker)
    /// loop), bump a signal your view reads, and the rebuilt element
    /// paints the new frame.
    pub fn new(
        map: Rc<RefCell<IsoMap>>,
        tiles: Rc<TileSet>,
        sprites: Rc<RefCell<Vec<Sprite>>>,
    ) -> IsoView {
        IsoView {
            map,
            tiles,
            sprites,
            geometry: TileGeometry::default(),
            focus: (0.5, 0.5),
            mode: MosaicMode::HalfBlock,
            background: Rgba::TRANSPARENT,
            stats_into: None,
            on_tile: None,
            on_hover: None,
            on_wheel: None,
            // Grow into the given region — a scene has no intrinsic
            // cell size (the Viewport3D/Meter family default).
            layout: LayoutStyle::default().grow(1.0),
        }
    }

    /// Projection dimensions (defaults suit mosaic densities; see
    /// [`TileGeometry`]).
    pub fn geometry(mut self, geometry: TileGeometry) -> IsoView {
        self.geometry = geometry;
        self
    }

    /// The tile-space point at the viewport center (fractional;
    /// `(x + 0.5, y + 0.5)` centers tile `(x, y)`). Scrolling is a
    /// focus signal written app-side.
    pub fn focus(mut self, x: f32, y: f32) -> IsoView {
        self.focus = (x, y);
        self
    }

    /// Mosaic density (default half-block; pass
    /// `MosaicMode::auto(&caps).0` to match the terminal).
    pub fn mode(mut self, mode: MosaicMode) -> IsoView {
        self.mode = mode;
        self
    }

    /// The void behind the map (default: transparent — whatever is
    /// beneath the widget shows through).
    pub fn background(mut self, color: Rgba) -> IsoView {
        self.background = color;
        self
    }

    /// Publish each draw's [`RenderStats`] into a shared cell the app
    /// reads AFTER the frame (status bars, the honesty check in tests).
    /// A `Cell`, not a signal, by design: draw closures must not write
    /// reactive state (AbstractTUI's draw-purity rule), and a plain
    /// cell makes that impossible to get wrong.
    pub fn stats_into(mut self, out: Rc<Cell<RenderStats>>) -> IsoView {
        self.stats_into = Some(out);
        self
    }

    /// Tile gestures: press / held-motion / release, with the pressed
    /// button. The pointer is captured for the drag, so one `Down` is
    /// always balanced by one `Up` even off-rect. Wiring this claims
    /// left drags (screen select mode stands down over the scene) and
    /// marks the scene clickable for the pointer-feedback lanes.
    pub fn on_tile(mut self, f: impl FnMut(TileEvent) + 'static) -> IsoView {
        self.on_tile = Some(Box::new(f));
        self
    }

    /// The tile under the idle pointer changed: `Some(coord)` while
    /// over the map, `None` off it (fires once per change, not per
    /// motion event). Needs any-motion mouse reporting, which
    /// conventional terminals only send while a button is held —
    /// treat hover highlights as a progressive enhancement (they light
    /// up under `abstracttui::app::set_software_pointer(true)` or any
    /// open popup, which escalate the reporting).
    pub fn on_hover(mut self, f: impl FnMut(Option<TileCoord>) + 'static) -> IsoView {
        self.on_hover = Some(Box::new(f));
        self
    }

    /// Wheel over the scene: +1.0 per notch up, -1.0 per notch down —
    /// the app decides (zoom is not in v1's renderer; apps usually
    /// scroll the focus or switch mosaic density).
    pub fn on_wheel(mut self, f: impl FnMut(f32) + 'static) -> IsoView {
        self.on_wheel = Some(Box::new(f));
        self
    }

    /// Layout override (default: grow into the region).
    pub fn layout(mut self, style: LayoutStyle) -> IsoView {
        self.layout = style;
        self
    }

    /// Build the element (tokens accepted for RT8-3 uniformity with
    /// the widget family; the scene paints from its own atlas colors).
    pub fn element(self, _t: &TokenSet) -> Element {
        let (geometry, focus, mode, background) =
            (self.geometry, self.focus, self.mode, self.background);

        // Draw state persists inside the FnMut closure (RT8-3 mold).
        let mut target = Bitmap::default();
        let mut mosaic = MosaicRenderer::new();
        let (map, tiles, sprites) = (self.map.clone(), self.tiles.clone(), self.sprites.clone());
        let stats_into = self.stats_into.clone();

        let mut el = Element::new().style(self.layout).draw(move |canvas, rect| {
            if rect.w <= 0 || rect.h <= 0 {
                return;
            }
            let (subw, subh) = mode.cell_pixels();
            let (pw, ph) = (rect.w as u32 * subw, rect.h as u32 * subh);
            if target.width() != pw || target.height() != ph {
                target = Bitmap::new(pw, ph, background);
            } else {
                target.fill(background);
            }
            let cam = IsoCamera::new(geometry, focus, (pw, ph));
            let stats = render(&mut target, &map.borrow(), &tiles, &sprites.borrow(), &cam);
            if let Some(out) = &stats_into {
                out.set(stats);
            }
            let grid = mosaic.render(&target, rect.w as u32, rect.h as u32, mode);
            for (pos, ch, fg, bg) in grid.cell_patches(rect.origin()) {
                canvas.put(pos, ch, fg, bg);
            }
        });

        if self.on_tile.is_some() || self.on_hover.is_some() || self.on_wheel.is_some() {
            if self.on_tile.is_some() {
                // The scene owns left drags (the Viewport3D precedent:
                // a paint-terrain drag must not fight select mode) and
                // reads as clickable to the pointer-feedback lanes.
                el = el
                    .drag_zone(|rect| (!rect.is_empty()).then_some(rect))
                    .pointer(PointerShape::Pointer);
            }
            let mut on_tile = self.on_tile;
            let mut on_hover = self.on_hover;
            let mut on_wheel = self.on_wheel;
            let map = self.map.clone();
            // Gesture state: the button that went down, and the last
            // hover for dedupe. PER BUILD — and the widget's own
            // contract invites a rebuild mid-gesture (mutate shared
            // state in `on_tile`, bump a signal), after which the
            // tree heals the capture onto the fresh instance but this
            // cell starts over at `None`. Drag and Up therefore treat
            // an unknown gesture as a CONTINUATION (re-arm from the
            // event's own button) instead of swallowing it — the
            // adversarial-review P1: without this, every sculpt press
            // in the `iso` example ended its own drag.
            let pressed: Rc<RefCell<Option<MouseButton>>> = Rc::new(RefCell::new(None));
            let last_hover: Rc<RefCell<Option<Option<TileCoord>>>> = Rc::new(RefCell::new(None));

            // Cell -> tile: the center pixel of the cell, unprojected
            // through the same camera the draw used. Pure in (props,
            // rect, pos).
            let pick = move |pos: Point, rect: Rect| -> TileCoord {
                let (subw, subh) = mode.cell_pixels();
                let cam = IsoCamera::new(
                    geometry,
                    focus,
                    (rect.w.max(0) as u32 * subw, rect.h.max(0) as u32 * subh),
                );
                let px = (pos.x - rect.x) as f32 * subw as f32 + subw as f32 / 2.0;
                let py = (pos.y - rect.y) as f32 * subh as f32 + subh as f32 / 2.0;
                cam.pick(px, py)
            };

            el = el.on_event(move |ctx, event| {
                let UiEvent::Mouse(m) = event else { return };
                let rect = ctx.current_rect();
                match m.kind {
                    MouseKind::Down(b) => {
                        // A second button pressed mid-gesture is
                        // suppressed (no chord vocabulary): one Down,
                        // one Up, always in the first button's voice.
                        if on_tile.is_some() && pressed.borrow().is_none() {
                            *pressed.borrow_mut() = Some(b);
                            if let Some(id) = ctx.target() {
                                ctx.capture_pointer(id);
                            }
                            if let Some(cb) = on_tile.as_mut() {
                                cb(TileEvent {
                                    coord: pick(m.pos, rect),
                                    button: b,
                                    kind: TileEventKind::Down,
                                });
                            }
                        }
                    }
                    MouseKind::Drag(b) => {
                        // Known gesture: only the pressed button's
                        // drags report. Unknown (post-rebuild):
                        // continuation — re-arm and report.
                        let known = *pressed.borrow();
                        if on_tile.is_some() && (known == Some(b) || known.is_none()) {
                            *pressed.borrow_mut() = Some(b);
                            if let Some(cb) = on_tile.as_mut() {
                                cb(TileEvent {
                                    coord: pick(m.pos, rect),
                                    button: b,
                                    kind: TileEventKind::Drag,
                                });
                            }
                        }
                    }
                    MouseKind::Up(b) => {
                        // The pressed button's Up ends the gesture; a
                        // suppressed chord button's Up is ignored. An
                        // Up with NO known gesture is the post-rebuild
                        // continuation and must still balance the Down
                        // the previous instance delivered.
                        let known = *pressed.borrow();
                        if on_tile.is_some() && (known == Some(b) || known.is_none()) {
                            pressed.borrow_mut().take();
                            ctx.release_pointer();
                            if let Some(cb) = on_tile.as_mut() {
                                cb(TileEvent {
                                    coord: pick(m.pos, rect),
                                    button: b,
                                    kind: TileEventKind::Up,
                                });
                            }
                        }
                    }
                    MouseKind::Move => {
                        if let Some(cb) = on_hover.as_mut() {
                            let coord = pick(m.pos, rect);
                            let hit = map.borrow().in_bounds(coord).then_some(coord);
                            if *last_hover.borrow() != Some(hit) {
                                *last_hover.borrow_mut() = Some(hit);
                                cb(hit);
                            }
                        }
                    }
                    MouseKind::ScrollUp => {
                        if let Some(cb) = on_wheel.as_mut() {
                            cb(1.0);
                            ctx.stop_propagation();
                        }
                    }
                    MouseKind::ScrollDown => {
                        if let Some(cb) = on_wheel.as_mut() {
                            cb(-1.0);
                            ctx.stop_propagation();
                        }
                    }
                    _ => {}
                }
            });
        }
        el
    }
}
