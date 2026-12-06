//! The map drawn whole (`--map-png`, D71): what the lab shows of a new
//! land before anybody lives on it. Only reads the map.
//!
//! - **Left, the land**: the terrain under each point's middle (grass,
//!   forest, river, ford, rock; a brook wherever one runs in the point), the marsh's waterlogged grass in
//!   grey green, paler the higher, shaded by the relief (light from the
//!   north-west), a contour every 10 m, the camps in red.
//! - **Right, on a recipe's map, the ground under it**: the region's
//!   bedrock by 64 m cell (limestone pale grey, chalk white, sandstone
//!   red brown, granite dark grey), its alluvium hatched ochre, the same
//!   waters, contours and camps.
//!
//! A map of 512 m or less is drawn a tile a pixel and enlarged, with the
//! card's square of 50 m outlined at its middle.

use sim::geology::Rock;
use sim::map::{Map, Pos, Terrain};
use sim::plan::{Recipe, Region};

use crate::png;

/// The longest side of a panel, in pixels.
const PANEL: u32 = 1024;

/// Metres between two contours.
const CONTOUR_M: i32 = 10;

/// The gap between the two panels, in pixels.
const GAP: u32 = 8;

/// The map's drawing (see the module): a PNG.
#[must_use]
#[allow(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "one picture read top to bottom: points x, y of a w × h grid"
)]
pub fn sheet(map: &Map, camps: &[Pos], ground: Option<(&Recipe, &Region)>) -> Vec<u8> {
    let side = map.width().max(map.height());
    let (scale, zoom) = if side <= PANEL / 2 {
        (1, PANEL / side)
    } else {
        (side.div_ceil(PANEL), 1)
    };
    let (w, h) = (map.width().div_ceil(scale), map.height().div_ceil(scale));
    let tile = |px: u32, py: u32| {
        Pos::new(
            i32::try_from((px * scale + scale / 2).min(map.width() - 1)).expect("fits"),
            i32::try_from((py * scale + scale / 2).min(map.height() - 1)).expect("fits"),
        )
    };
    let n = usize::try_from(w * h).expect("a small picture");
    let mut terrain = Vec::with_capacity(n);
    let mut marsh = Vec::with_capacity(n);
    let mut dm = Vec::with_capacity(n);
    // A brook is a metre or two wide: any of it in a pixel's tiles shows.
    let brook_in = |px: u32, py: u32| {
        (0..scale).any(|dy| {
            (0..scale).any(|dx| {
                let (x, y) = (px * scale + dx, py * scale + dy);
                x < map.width()
                    && y < map.height()
                    && map.get(Pos::new(
                        i32::try_from(x).expect("fits"),
                        i32::try_from(y).expect("fits"),
                    )) == Some(Terrain::Brook)
            })
        })
    };
    for py in 0..h {
        for px in 0..w {
            let at = tile(px, py);
            let here = map.get(at);
            terrain.push(
                if scale > 1 && here != Some(Terrain::Water) && brook_in(px, py) {
                    Some(Terrain::Brook)
                } else {
                    here
                },
            );
            marsh.push(map.waterlogged(at));
            dm.push(i32::from(map.elevation(at).unwrap_or(0)));
        }
    }
    let index = |x: u32, y: u32| usize::try_from(y * w + x).expect("in the picture");
    // The height's tint: the land paler the higher, from the lowest
    // ground to the highest.
    let (low, high) = dm
        .iter()
        .zip(&terrain)
        .filter(|(_, t)| matches!(t, Some(Terrain::Grass | Terrain::Forest)))
        .fold((i32::MAX, i32::MIN), |(lo, hi), (&v, _)| {
            (lo.min(v), hi.max(v))
        });
    let tint = |c: [u8; 3], v: i32| -> [u8; 3] {
        let t = if high > low {
            ((v - low) * 450 / (high - low)).clamp(0, 450)
        } else {
            0
        };
        let pale = [226, 216, 176];
        let mut out = c;
        for k in 0..3 {
            out[k] =
                u8::try_from((i32::from(c[k]) * (1000 - t) + pale[k] * t) / 1000).expect("a byte");
        }
        out
    };
    // The shade: the fall from the north-west neighbour to the south-east
    // one, over the metres between them.
    let shade = |x: u32, y: u32| -> i32 {
        let (x0, y0) = (x.saturating_sub(1), y.saturating_sub(1));
        let (x1, y1) = ((x + 1).min(w - 1), (y + 1).min(h - 1));
        let fall = dm[index(x0, y0)] - dm[index(x1, y1)];
        let run = i32::try_from(scale * 2).expect("small") * 10;
        (fall * 600 / run.max(1)).clamp(-450, 450)
    };
    let contour = |x: u32, y: u32| -> bool {
        let band = |v: i32| v.div_euclid(CONTOUR_M * 10);
        let b = band(dm[index(x, y)]);
        (x + 1 < w && band(dm[index(x + 1, y)]) != b)
            || (y + 1 < h && band(dm[index(x, y + 1)]) != b)
    };
    let wet =
        |t: Option<Terrain>| matches!(t, Some(Terrain::Water | Terrain::Ford | Terrain::Brook));
    let lit = |c: [u8; 3], s: i32| -> [u8; 3] {
        c.map(|v| u8::try_from((i32::from(v) * (1000 + s) / 1000).clamp(0, 255)).expect("a byte"))
    };
    let land_colour = |x: u32, y: u32| -> [u8; 3] {
        let i = index(x, y);
        let base = match terrain[i] {
            Some(Terrain::Grass) if marsh[i] => {
                if (x + y).is_multiple_of(3) {
                    [70, 110, 105]
                } else {
                    [140, 178, 150]
                }
            }
            Some(Terrain::Grass) => [176, 200, 120],
            Some(Terrain::Forest) => [62, 112, 54],
            Some(Terrain::Water) => [60, 110, 180],
            Some(Terrain::Ford) => [210, 200, 150],
            Some(Terrain::Brook) => [80, 140, 210],
            Some(Terrain::Rock) => [120, 112, 104],
            None => [40, 40, 40],
        };
        if wet(terrain[i]) {
            return base;
        }
        let c = lit(tint(base, dm[i]), shade(x, y));
        if contour(x, y) { lit(c, -250) } else { c }
    };
    let ground_colour = |x: u32, y: u32, recipe: &Recipe, region: &Region| -> [u8; 3] {
        let i = index(x, y);
        if wet(terrain[i]) {
            return [60, 110, 180];
        }
        let at = tile(x, y);
        let cell = recipe.cell_of(
            u32::try_from(at.x).expect("on the map"),
            u32::try_from(at.y).expect("on the map"),
        );
        let mut c = match region.rock[cell] {
            Rock::Limestone => [214, 210, 196],
            Rock::Chalk => [248, 246, 236],
            Rock::Sandstone => [196, 128, 92],
            Rock::Granite => [130, 130, 136],
        };
        if region.alluvium[cell] && (x + 2 * y) % 5 < 2 {
            c = [200, 160, 70];
        }
        let c = lit(c, shade(x, y) / 2);
        if contour(x, y) { lit(c, -300) } else { c }
    };
    let panels = if ground.is_some() { 2 } else { 1 };
    let (pw, ph) = (w * zoom, h * zoom);
    let width = pw * panels + GAP * (panels - 1);
    let mut rgb = vec![255_u8; usize::try_from(width * ph * 3).expect("a small picture")];
    let mut put = |x: u32, y: u32, c: [u8; 3]| {
        let k = usize::try_from((y * width + x) * 3).expect("in the picture");
        rgb[k..k + 3].copy_from_slice(&c);
    };
    for y in 0..h {
        for x in 0..w {
            let left = land_colour(x, y);
            let right = ground.map(|(recipe, region)| ground_colour(x, y, recipe, region));
            for dy in 0..zoom {
                for dx in 0..zoom {
                    put(x * zoom + dx, y * zoom + dy, left);
                    if let Some(c) = right {
                        put(pw + GAP + x * zoom + dx, y * zoom + dy, c);
                    }
                }
            }
        }
    }
    // The camps, and on a small map the square of 50 m at its middle.
    let dot = |pos: Pos| {
        (
            u32::try_from(pos.x).unwrap_or(0) / scale * zoom,
            u32::try_from(pos.y).unwrap_or(0) / scale * zoom,
        )
    };
    for &camp in camps {
        let (cx, cy) = dot(camp);
        for dy in 0..9 {
            for dx in 0..9 {
                let (x, y) = ((cx + dx).saturating_sub(4), (cy + dy).saturating_sub(4));
                let ring = dx == 0 || dy == 0 || dx == 8 || dy == 8;
                let c = if ring { [255, 255, 255] } else { [220, 30, 40] };
                for panel in 0..panels {
                    let x = x + panel * (pw + GAP);
                    if x < width && y < ph {
                        put(x, y, c);
                    }
                }
            }
        }
    }
    if side <= PANEL / 2 {
        let (lo, hi) = ((side / 2 - 25) * zoom, (side / 2 + 25) * zoom);
        for panel in 0..panels {
            let off = panel * (pw + GAP);
            for t in lo..=hi {
                for (x, y) in [(t, lo), (t, hi), (lo, t), (hi, t)] {
                    put(off + x, y, [20, 20, 20]);
                }
            }
        }
    }
    png::encode(width, ph, &rgb)
}
