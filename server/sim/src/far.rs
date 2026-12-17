//! The far sight (M1 of « apprendre », lot 2, 17 December 2026; D53 and
//! D62 amended): from where a body stands, at its eye's height, what
//! relief and woods do not hide, of the large only (open water, woods),
//! read by chunk and never tile by tile. Nothing here names a height as
//! wanted: from up there one sees farther because the ground in between
//! no longer hides, and because a flat thing seen from above shows more
//! of itself.
//!
//! - **The land, by chunk** ([`Summary`]): a chunk is read on a grid of
//!   [`GRID`] × [`GRID`] points (a simplification, named, for cost: the
//!   large only): its cover, the mean of its ground (a chunk read as one
//!   ground at its middle) and the canopy where half its points are
//!   forest; its open water (the highest water point, as near its surface
//!   as the map says).
//! - **What hides**: a ray from the eye to each chunk on the edge of the
//!   square in reach, stepped chunk by chunk; a chunk is seen when the
//!   line to it rises above every chunk's cover before it on the ray
//!   (the horizon of each ray, the angle kept as a slope).
//! - **How far**: a flat thing (water) of depth `L` at distance `d`,
//!   seen from `H` above it, shows `H·L/d²` of the eye's angle; it is
//!   seen while that is at least the eye's acuity, one minute of arc
//!   (Snellen; the geometry of a plane seen at a grazing angle). From the
//!   eye's 1.6 m over a plain a chunk of water (32 m) is seen some 420 m
//!   off, from 30 m up some 1.8 km. The square read reaches as far as the
//!   flat ground around it at that law; a standing wood beyond it is not
//!   read (a simplification, named, for cost: a standing thing shows
//!   farther than a flat one).

use crate::map::{CHUNK_SIZE, Map, Terrain};
use crate::{ChunkPos, Pos};

/// The eye's height above the ground, in decimetres: a standing adult's,
/// 1.6 m (anthropometry: stature about 1.70 m, the eye some 10 cm under
/// the top of the head; sourced).
pub const EYE_DM: i32 = 16;

/// The eye's acuity, in micro-radians: one minute of arc (Snellen's
/// 20/20; sourced).
pub const ACUITY_URAD: u64 = 291;

/// The points a chunk is read on, a side: a point every 8 tiles (a
/// simplification, named, « réglé »: the large only).
pub const GRID: i32 = 4;

/// A chunk as the far sight reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// Its cover, in decimetres: the mean of its ground, with the canopy
    /// over a wooded chunk.
    pub top_dm: i32,
    /// Its open water's height, in decimetres, if a point of it is water.
    pub water_dm: Option<i32>,
    /// Half its points or more are forest.
    pub wooded: bool,
}

/// `chunk` of `map` as the far sight reads it, the canopy `canopy_dm`
/// high over a wooded chunk; `None` off the map or on a map with no
/// heights.
#[must_use]
pub fn summary(map: &Map, chunk: ChunkPos, canopy_dm: i32) -> Option<Summary> {
    let side = i32::try_from(CHUNK_SIZE).unwrap_or(32);
    let step = side / GRID;
    let origin = chunk.origin();
    let (mut ground, mut water, mut forest, mut read) = (0i32, None::<i32>, 0, 0);
    for j in 0..GRID {
        for i in 0..GRID {
            let p = Pos::new(
                origin.x + i * step + step / 2,
                origin.y + j * step + step / 2,
            );
            let (Some(t), Some(e)) = (map.get(p), map.elevation(p)) else {
                continue;
            };
            let e = i32::from(e);
            read += 1;
            ground += e;
            if t == Terrain::Forest {
                forest += 1;
            }
            if t.is_drinkable() {
                water = Some(water.map_or(e, |w| w.max(e)));
            }
        }
    }
    if read == 0 {
        return None;
    }
    let wooded = forest * 2 >= read;
    Some(Summary {
        top_dm: ground / read + if wooded { canopy_dm } else { 0 },
        water_dm: water,
        wooded,
    })
}

/// How far a flat thing a chunk deep is seen from `above_dm` over it, in
/// tiles (a tile is a metre): `sqrt(H·L/θ)`; 0 from level or below.
#[must_use]
pub fn flat_reach_tiles(above_dm: i32) -> i64 {
    let Ok(h) = u64::try_from(above_dm) else {
        return 0;
    };
    if h == 0 {
        return 0;
    }
    // H in metres is h/10; θ in radians is ACUITY_URAD/1e6.
    let l = u64::from(CHUNK_SIZE);
    i64::try_from((h * l * 1_000_000 / (10 * ACUITY_URAD)).isqrt()).unwrap_or(i64::MAX)
}

/// A chunk the far sight saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    /// The chunk.
    pub chunk: ChunkPos,
    /// Its open water is seen.
    pub water: bool,
    /// Its wood is seen.
    pub wood: bool,
}

/// What a body standing at `here`, its eye at `eye_dm`, sees far within
/// `reach` tiles: each chunk beyond its own whose water or wood is seen,
/// in reading order. `land` reads a chunk ([`summary`]).
#[must_use]
pub fn view(
    here: Pos,
    eye_dm: i32,
    reach: i64,
    mut land: impl FnMut(ChunkPos) -> Option<Summary>,
) -> Vec<Seen> {
    let side = i64::from(CHUNK_SIZE);
    let rings = i32::try_from((reach + side - 1) / side).unwrap_or(0);
    if rings <= 0 {
        return Vec::new();
    }
    let centre = here.chunk();
    let mut seen: std::collections::BTreeMap<(i32, i32), (bool, bool)> =
        std::collections::BTreeMap::new();
    let edge: Vec<(i32, i32)> = (-rings..=rings)
        .flat_map(|dy| (-rings..=rings).map(move |dx| (dx, dy)))
        .filter(|(dx, dy)| dx.abs().max(dy.abs()) == rings)
        .collect();
    for (ex, ey) in edge {
        // The steepest slope met on the ray, as (rise in dm, run in tiles).
        let mut horizon: Option<(i64, i64)> = None;
        let mut last = (0, 0);
        for t in 1..=rings {
            let dx = (ex * t * 2 + rings * ex.signum()) / (rings * 2);
            let dy = (ey * t * 2 + rings * ey.signum()) / (rings * 2);
            if (dx, dy) == last {
                continue;
            }
            last = (dx, dy);
            let chunk = ChunkPos::new(centre.x + dx, centre.y + dy);
            let Some(s) = land(chunk) else {
                break;
            };
            let mid = chunk.origin();
            let half = i32::try_from(side / 2).unwrap_or(16);
            let (mx, my) = (
                i64::from(mid.x + half - here.x),
                i64::from(mid.y + half - here.y),
            );
            let run = (mx * mx + my * my).isqrt().max(1);
            if run > reach {
                break;
            }
            let above = |h: i32| (i64::from(h) - i64::from(eye_dm), run);
            // Seen when its line rises above the horizon: rise/run ≥
            // the horizon's rise/run.
            let clear = |(rise, run): (i64, i64)| {
                horizon.is_none_or(|(hr, hn)| rise.saturating_mul(hn) >= hr.saturating_mul(run))
            };
            let water = s
                .water_dm
                .is_some_and(|w| run <= flat_reach_tiles(eye_dm - w) && clear(above(w)));
            let wood = s.wooded && clear(above(s.top_dm));
            if water || wood {
                let e = seen.entry((chunk.y, chunk.x)).or_insert((false, false));
                e.0 |= water;
                e.1 |= wood;
            }
            let top = above(s.top_dm);
            if !clear(top) {
                continue;
            }
            horizon = Some(top);
        }
    }
    seen.into_iter()
        .map(|((y, x), (water, wood))| Seen {
            chunk: ChunkPos::new(x, y),
            water,
            wood,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_chunk_of_water_shows_farther_from_higher() {
        // The eye's 1.6 m: some 420 m; 30 m up: some 1.8 km.
        let low = flat_reach_tiles(EYE_DM);
        let high = flat_reach_tiles(300 + EYE_DM);
        assert!((400..450).contains(&low), "{low}");
        assert!((1800..1900).contains(&high), "{high}");
        assert_eq!(flat_reach_tiles(0), 0);
        assert_eq!(flat_reach_tiles(-5), 0);
    }

    #[test]
    fn a_ridge_hides_what_lies_lower_behind_it_and_not_from_above() {
        // A line of chunks to the east: flat ground at 0, a ridge of 10 m
        // at the third chunk, water at the sixth.
        let land = |c: ChunkPos| {
            Some(Summary {
                top_dm: if c.x == 3 { 100 } else { 0 },
                water_dm: (c.x == 6 && c.y == 0).then_some(0),
                wooded: false,
            })
        };
        let here = Pos::new(16, 16);
        let low = view(here, EYE_DM, 400, land);
        assert!(!low.iter().any(|s| s.water), "{low:?}");
        let high = view(here, 400 + EYE_DM, 1500, land);
        assert!(
            high.iter()
                .any(|s| s.water && s.chunk == ChunkPos::new(6, 0)),
            "{high:?}"
        );
    }
}
