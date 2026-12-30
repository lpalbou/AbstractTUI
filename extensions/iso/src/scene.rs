//! The renderer: map + sprites + camera -> pixels, in painter's order.
//!
//! One pass, back to front: tile rows by ascending corner sum
//! `tx + ty` (west to east within a row), and after each row the
//! sprites standing on it — a sprite on tile `(tx, ty)` belongs to
//! bucket `floor(x) + floor(y)`, so nearer terrain correctly overdraws
//! its feet and it overdraws its own tile. Within a bucket sprites
//! sort by depth `x + y` (ties by `x`, then input order), which keeps
//! the order total and the output deterministic: same inputs, same
//! pixels, byte for byte.
//!
//! KNOWN LIMIT (classic isometric): overheight art near a tile's south
//! corner can be clipped by the next row's tall art; per-pixel depth is
//! out of scope for v1 — art drawn within its tile's footprint
//! composes correctly.

use crate::atlas::{blit_over, TileSet};
use crate::camera::IsoCamera;
use crate::map::IsoMap;
use crate::sprite::Sprite;
use abstracttui::gfx::Bitmap;

/// What a render actually drew — the honesty markers. `missing` counts
/// in-view draw attempts whose `kind` has no atlas entry: a non-zero
/// value is a bug in the app's atlas wiring, surfaced as a number
/// instead of silently absent pixels.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    /// Tiles blitted (after culling).
    pub tiles: u32,
    /// Sprites blitted (after culling).
    pub sprites: u32,
    /// In-view tiles and sprites skipped for lack of an atlas entry.
    pub missing: u32,
}

/// Draw the scene over `target` (the caller fills the background —
/// pass the bitmap pre-filled with sky/void color). Pure: no state
/// survives the call, and equal inputs produce equal pixels.
///
/// Culling is by [`IsoCamera::visible_tile_bounds`], expanded by the
/// atlas's largest entry and the map's highest elevation, so tall or
/// lifted art never pops at the viewport edge. Sprites with
/// non-finite coordinates are skipped (counted in nothing).
pub fn render(
    target: &mut Bitmap,
    map: &IsoMap,
    tiles: &TileSet,
    sprites: &[Sprite],
    cam: &IsoCamera,
) -> RenderStats {
    let mut stats = RenderStats::default();
    let (max_w, max_h) = tiles.max_entry_size();
    let max_lift = map.iter().map(|(_, t)| t.elevation).max().unwrap_or(0) as f32
        * cam.geometry.elevation_step as f32;
    let expand = (max_w as f32, max_h as f32 + max_lift);
    let (bmin, bmax) = cam.visible_tile_bounds(expand);

    // Clamp the culled range to the map.
    let min_x = bmin.x.max(0);
    let min_y = bmin.y.max(0);
    let max_x = bmax.x.min(map.width() - 1);
    let max_y = bmax.y.min(map.height() - 1);
    let have_tiles = min_x <= max_x && min_y <= max_y;

    // Sprites: cull by projected anchor against the expanded viewport,
    // then bucket by the tile row they stand on.
    let (vw, vh) = (cam.viewport.0 as f32, cam.viewport.1 as f32);
    let mut queue: Vec<(i32, &Sprite, (f32, f32))> = Vec::new();
    for s in sprites {
        if !(s.x.is_finite() && s.y.is_finite() && s.elevation.is_finite()) {
            continue;
        }
        let p = cam.project(s.x, s.y, s.elevation);
        if p.0 < -expand.0 || p.0 > vw + expand.0 || p.1 < -expand.1 || p.1 > vh + expand.1 {
            continue;
        }
        let bucket = (s.x.floor() as i32) + (s.y.floor() as i32);
        queue.push((bucket, s, p));
    }
    queue.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then((a.1.x + a.1.y).total_cmp(&(b.1.x + b.1.y)))
            .then(a.1.x.total_cmp(&b.1.x))
    });

    // One back-to-front sweep over tile rows and sprite buckets.
    let tile_sums = have_tiles.then(|| (min_x + min_y, max_x + max_y));
    let sprite_sums = (!queue.is_empty()).then(|| (queue[0].0, queue[queue.len() - 1].0));
    let Some((lo, hi)) = [tile_sums, sprite_sums]
        .into_iter()
        .flatten()
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
    else {
        return stats;
    };

    let mut next_sprite = 0usize;
    for s in lo..=hi {
        if let Some((_, tmax)) = tile_sums {
            if s <= tmax {
                for tx in min_x.max(s - max_y)..=max_x.min(s - min_y) {
                    let ty = s - tx;
                    let Some(tile) = map.get(crate::map::TileCoord::new(tx, ty)) else {
                        continue;
                    };
                    let Some(e) = tiles.get(tile.kind) else {
                        stats.missing += 1;
                        continue;
                    };
                    let (px, py) =
                        cam.project(tx as f32 + 0.5, ty as f32 + 0.5, tile.elevation as f32);
                    blit_over(
                        target,
                        tiles.image(),
                        e.x,
                        e.y,
                        e.w,
                        e.h,
                        px.round() as i32 - e.anchor_x as i32,
                        py.round() as i32 - e.anchor_y as i32,
                    );
                    stats.tiles += 1;
                }
            }
        }
        while next_sprite < queue.len() && queue[next_sprite].0 == s {
            let (_, sp, (px, py)) = queue[next_sprite];
            next_sprite += 1;
            let Some(e) = tiles.get(sp.kind) else {
                stats.missing += 1;
                continue;
            };
            blit_over(
                target,
                tiles.image(),
                e.x,
                e.y,
                e.w,
                e.h,
                px.round() as i32 - e.anchor_x as i32,
                py.round() as i32 - e.anchor_y as i32,
            );
            stats.sprites += 1;
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::TileEntry;
    use crate::camera::TileGeometry;
    use crate::map::{Tile, TileCoord};
    use abstracttui::base::Rgba;

    const RED: Rgba = Rgba::rgb(200, 0, 0);
    const GREEN: Rgba = Rgba::rgb(0, 200, 0);
    const BLUE: Rgba = Rgba::rgb(0, 0, 200);

    /// Atlas: kind 0 = red 4x2 face, kind 1 = green 4x2 face,
    /// kind 2 = blue 2x4 overheight sprite.
    fn test_tiles() -> TileSet {
        let img = Bitmap::from_fn(12, 4, |x, y| match (x, y) {
            (0..=3, 0..=1) => RED,
            (4..=7, 0..=1) => GREEN,
            (8..=9, _) => BLUE,
            _ => Rgba::TRANSPARENT,
        });
        let mut set = TileSet::new(img);
        set.push(TileEntry {
            x: 0,
            y: 0,
            w: 4,
            h: 2,
            anchor_x: 2,
            anchor_y: 1,
        });
        set.push(TileEntry {
            x: 4,
            y: 0,
            w: 4,
            h: 2,
            anchor_x: 2,
            anchor_y: 1,
        });
        set.push(TileEntry {
            x: 8,
            y: 0,
            w: 2,
            h: 4,
            anchor_x: 1,
            anchor_y: 3,
        });
        set
    }

    fn cam() -> IsoCamera {
        IsoCamera::new(
            TileGeometry {
                tile_w: 4,
                tile_h: 2,
                elevation_step: 2,
            },
            (1.5, 1.5),
            (24, 16),
        )
    }

    #[test]
    fn nearer_rows_overdraw_and_sprites_sit_between() {
        let mut map = IsoMap::new(3, 3, Tile::new(0, 0));
        map.set(TileCoord::new(1, 0), Tile::new(1, 0));
        let sprite = Sprite::new(0.5, 0.5, 2);
        let cam = cam();
        let mut target = Bitmap::new(24, 16, Rgba::TRANSPARENT);
        let stats = render(&mut target, &map, &test_tiles(), &[sprite], &cam);
        assert_eq!((stats.sprites, stats.missing), (1, 0));

        // Face center of tile (0, 0) — shared with tile (1, 0)'s rect
        // AND under the sprite: row 1 drew last there.
        let (cx, cy) = cam.project(0.5, 0.5, 0.0);
        let (cx, cy) = (cx.round() as u32, cy.round() as u32);
        assert_eq!(target.get(cx, cy).unwrap(), GREEN, "row 1 overdraws");
        // One pixel up: inside the overheight sprite, above every
        // row-1 rect — the sprite overdrew its own tile and survived.
        assert_eq!(target.get(cx, cy - 1).unwrap(), BLUE, "sprite stands");
    }

    #[test]
    fn same_inputs_same_pixels() {
        let mut map = IsoMap::new(4, 4, Tile::new(0, 0));
        map.set(TileCoord::new(2, 1), Tile::new(1, 3));
        let sprites = [Sprite::new(1.25, 2.75, 2), Sprite::new(1.25, 2.75, 2)];
        let paint = || {
            let mut t = Bitmap::new(24, 16, Rgba::TRANSPARENT);
            let st = render(&mut t, &map, &test_tiles(), &sprites, &cam());
            (st, t)
        };
        assert_eq!(paint(), paint());
    }

    #[test]
    fn elevation_lifts_the_face_in_the_output() {
        let mut map = IsoMap::new(3, 3, Tile::new(0, 0));
        map.get_mut(TileCoord::new(2, 2)).unwrap().elevation = 2;
        let cam = cam();
        let mut target = Bitmap::new(24, 16, Rgba::TRANSPARENT);
        render(&mut target, &map, &test_tiles(), &[], &cam);
        // The lifted face sits at its projected (elevated) center...
        let (px, py) = cam.project(2.5, 2.5, 2.0);
        let c = target.get(px.round() as u32, py.round() as u32).unwrap();
        assert_eq!(c, RED);
        // ...and tile (2,2) is drawn LAST, so nothing overdraws it:
        // the ground-level center keeps showing lower-row art or void.
        let (gx, gy) = cam.project(2.5, 2.5, 0.0);
        let g = target.get(gx.round() as u32, gy.round() as u32).unwrap();
        assert_ne!(g, RED, "ground slot vacated by the lift");
    }

    #[test]
    fn missing_kinds_are_counted_not_invented() {
        let map = IsoMap::new(1, 1, Tile::new(7, 0));
        let mut target = Bitmap::new(24, 16, Rgba::TRANSPARENT);
        let stats = render(
            &mut target,
            &map,
            &test_tiles(),
            &[Sprite::new(0.5, 0.5, 9)],
            &cam(),
        );
        assert_eq!(
            stats,
            RenderStats {
                tiles: 0,
                sprites: 0,
                missing: 2
            }
        );
        assert!(target.pixels().iter().all(|p| p.a == 0), "nothing drawn");
    }

    #[test]
    fn culling_bounds_work_without_losing_sprites_on_bare_ground() {
        // A big map, a small window: the sweep touches a sliver.
        let map = IsoMap::new(200, 200, Tile::new(0, 0));
        let mut target = Bitmap::new(24, 16, Rgba::TRANSPARENT);
        let cam = IsoCamera::new(cam().geometry, (100.0, 100.0), (24, 16));
        let stats = render(&mut target, &map, &test_tiles(), &[], &cam);
        assert!(stats.tiles > 0);
        assert!(
            stats.tiles < 2000,
            "culling must not sweep the whole map: {}",
            stats.tiles
        );
        // Sprites exist without terrain (empty map still draws them),
        // and far-off-screen sprites are culled.
        let empty = IsoMap::new(0, 0, Tile::default());
        let near = Sprite::new(100.0, 100.0, 2);
        let far = Sprite::new(0.0, 0.0, 2);
        let st = render(&mut target, &empty, &test_tiles(), &[near, far], &cam);
        assert_eq!((st.tiles, st.sprites), (0, 1));
        // Non-finite sprite coordinates are skipped, never panic.
        let nan = Sprite::new(f32::NAN, 1.0, 2);
        let st = render(&mut target, &empty, &test_tiles(), &[nan], &cam);
        assert_eq!(st, RenderStats::default());
    }
}
