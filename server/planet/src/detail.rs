//! The detail stage (first trial, 28 November 2026): the height and the
//! land or sea of any point of the finished planet, a few km fine, from
//! what the plate model knows of the cells around it.
//!
//! A pure function of the seed and the point ([`Detail::at`]): any window
//! of the planet is computed alone, at any time, and gives the same
//! heights. What is prepared once ([`Detail::new`]) is per cell of the
//! planet's fixed grid, never per point of a map.
//!
//! In order, each step reading only the ones before:
//!
//! 1. **The point is pushed a little** by smooth noise (a few tens of
//!    km), so nothing that follows lines up with the grid.
//! 2. **The cells around are blended** with a smooth weight that falls to
//!    nothing two cells away: how much land they are (the coast is where
//!    this crosses the half), the land's height read from the dry cells
//!    only, the sea's depth from the wet cells only, and the character of
//!    the ground (how much relief the cells show between them, how young
//!    their mountains are, how much sediment lies on them).
//! 3. **The coast is cut** by noise added to the share of land: at every
//!    scale on young steep ground, only in broad curves on old low
//!    ground. Zero in the mean: the land's share stays.
//! 4. **Relief finer than a cell** is added, its size a share of the
//!    relief the cells themselves show, less what the sediment buries:
//!    sharp crests and cut valleys where the range is young, round swells
//!    where it is old. No valley is cut below the sea on land. Under the
//!    sea the same relief makes islands where the ground is shallow and
//!    rough (an arc's crust, a drowned piece of continent, a steep coast)
//!    and none in the deep.
//! 5. **Hotspot volcanoes** stand along each chain the history left, one
//!    drawn at each of its marks, lower the older (they sink as the model
//!    sinks its chains), on the ocean's floor only.
//!
//! 6. **The plates' line** (version 21). A trench's axis is drawn off
//!    its coast, seaward of the grid's line, with its two walls; a
//!    ridge is drawn in steps, spreading segments across the motion
//!    joined by transforms along it.
//!
//! Steps 1, 3, 4, 5 and 6 are drawn by rule (plausible, guided by the
//! model), not simulated: no river cut these valleys. Rivers, lakes and
//! climate are not here.

use crate::*;

/// Draw purpose of the detail stage.
const P_DETAIL: u64 = 0x0c50_0060;

/// The reach of a cell's weight, km: two cells. Shorter, the blend shows
/// each cell as a bump; longer, a range one cell wide melts.
const REACH_KM: i64 = 184;
/// A point is at most this far from the centre of its cell, km (the half
/// diagonal of the most skewed cells, at the cube's corners).
const CELL_SLACK_KM: i64 = 95;
/// Passes that sharpen the cells' values so the blend passes close to
/// each cell's own value at its centre (a lone island cell stays an
/// island, a range one cell wide keeps its crest's height).
const SHARPEN: usize = 3;

/// The push of step 1, `(wavelength km, push km)`: enough to hide the
/// grid's rows, too little to move a coast by a cell.
const PUSH: [(i64, i64); 3] = [(420, 34), (150, 13), (55, 5)];

/// The coast's wander, per mille of the way from a wet cell to a dry one
/// (about 46 km), at its broadest scale: the model does not say where in
/// between two cells the shore runs.
const COAST_WANDER: i64 = 800;
/// The broadest scale of the coast's wander, km (two cells: below it the
/// model's own outline rules).
const COAST_KM: i64 = 190;
/// Scales of the coast's wander, each half the one before (down to 6 km).
const COAST_OCTAVES: usize = 6;
/// How much of a scale's wander the next keeps, per mille: on old low
/// ground (a smooth shore) and on young steep ground (fjords, capes).
const COAST_KEEPS: (i64, i64) = (420, 700);

/// The relief finer than a cell, as a share (per mille) of the mean
/// height difference between a cell and its neighbours: real relief
/// halves about this much from one scale to the half of it.
const SUBCELL: i64 = 650;
/// What the rivers of a young range cut, per mille of the ground's height
/// above the sea: the valleys of the Alps or the Andes lie about half
/// way down from the crests. Worn ground has none of it left.
const INCISION: i64 = 240;
/// The broadest scale of that relief, km (one cell), then each half the
/// one before.
const RELIEF_KM: i64 = 96;
/// Scales of the relief (96 km down to 3 km).
const RELIEF_OCTAVES: usize = 6;
/// How much of a scale's relief the next keeps, per mille: worn old
/// ground is smooth (0.53), a young range is rough at every scale (0.64).
const RELIEF_KEEPS: (i64, i64) = (530, 640);
/// How much of a young range's relief is crests and valleys, per mille;
/// the rest is plain swells and hollows (massifs, basins between the
/// ranges).
const CRESTS: i64 = 700;
/// A mountain building older than this, millions of years, is worn round
/// (the Appalachians' age); younger, the sharper the more recent.
const OROGEN_FADES_MY: i64 = 300;
/// How sharp the ocean floor's relief is, per mille: never worn by
/// rain, but draped in sediment.
const FLOOR_SHARP: i64 = 300;
/// The plain ocean floor's finer relief, per mille of what land shows
/// for the same difference between cells: abyssal hills stand a hundred
/// metres or two, the rest of what the cells show is the floor's broad
/// swell.
const FLOOR_SHARE: i64 = 300;
/// How sharp an arc's crust is, per mille: a pile of volcanoes.
const ARC_SHARP: i64 = 850;
/// The ocean crust's thickness in the model, tenths of a km
/// (`history::crust::OCEAN_THICK`): thicker floor is an arc's crust.
const FLOOR_THICK: u16 = 70;
/// A valley's floor under the sea reaches its depth this far from the
/// shore, per mille of the way to the wet cell (a few km).
const SHORE_RAMP: i64 = 120;

/// A hotspot's volcano at its birth, m above the swell the model draws
/// under its chain (a Hawaiian shield stands 4 to 5 km above its ridge).
const SHIELD_M: i64 = 4_600;
/// A volcano's foot, km: from the smallest to the largest (the island of
/// Hawaii is 130 km across).
const SHIELD_KM: (i64, i64) = (22, 65);
/// How far off its chain's line a volcano may stand, km.
const SHIELD_OFF_KM: i64 = 28;
/// A volcano's flanks are cut by valleys: this share (per mille) of its
/// height is added to the relief around it.
const SHIELD_CUT: i64 = 160;

/// A trench's axis lies this far seaward of the plates' line on the
/// grid, km, with no sediment: half a cell. The model's deep is its
/// sinking cell's (`Planet::build`), whose middle is half a cell off the
/// line between the two plates' cells; the riding plate's toe reaches
/// over that half.
const TRENCH_AXIS_KM: i64 = 46;
/// The slope of the wedge of sediment scraped off the sinking floor,
/// per mille (the tangent of 8°: the surface slope and the dip of the
/// base of the Earth's accretionary wedges add to 5 to 12°). The wedge
/// a step's convergence builds from the sediment lying on the trench's
/// floor is as wide as its section at that taper allows, and pushes the
/// axis that much farther seaward.
const WEDGE_TAPER: i64 = 140;
/// The riding plate's toe climbs from the axis at this slope, m a km
/// (6°: the inner walls of the Earth's trenches slope 5 to 10°).
const INNER_WALL: i64 = 100;
/// The sinking plate bends down into its trench over this, km (the
/// bulge of a bent plate stands 100 to 150 km before the axis).
const OUTER_WALL_KM: i64 = 120;
/// How far from a trench its axis is still shifted, km: wholly, then
/// fading to nothing (the blend reaches two cells: the shift has to
/// hold that far for the line to move whole).
const MARGIN_REACH_KM: (u32, u32) = (200, 400);

/// A spreading segment's mean length along a ridge, km: some 50 km on
/// a slow ridge, up to a few hundred between the great transforms of a
/// fast one. Drawn from a fifth to nearly twice this.
const RIDGE_SEGMENT_KM: i64 = 70;
/// How far from a ridge its steps offset the plates' line, km: wholly,
/// then fading (a fracture zone dies out away from its ridge).
const RIDGE_REACH_KM: (u32, u32) = (200, 500);
/// No plate across, no pole.
const NO_PLATE: u8 = u8::MAX;
const NO_POLE: u16 = u16::MAX;

/// Kilometres in the sphere's units.
const fn units(km: i64) -> i64 {
    km * ONE / RADIUS_KM
}

/// What the detail stage tells of a point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ground {
    /// Its height above the sea, m (negative: the water's depth).
    pub height: i32,
    /// Whether it is land.
    pub land: bool,
    /// How continental the crust under it is, per mille (a shelf is
    /// drowned continent).
    pub continental: i32,
    /// Its plate (the cells around vote, with the same weights as the
    /// heights: a smooth border).
    pub plate: u8,
    /// The cell of the planet's grid it belongs to.
    pub cell: u32,
}

/// A hotspot's volcano.
#[derive(Debug, Clone, Copy)]
struct Shield {
    at: V3,
    /// Its summit above the swell, m.
    top: i64,
    /// Its foot's radius, sphere units.
    foot: i64,
}

/// What a blend of the cells around a point gives.
#[derive(Debug, Clone, Copy, Default)]
struct Blend {
    /// The share of land, −1000 (sea) to 1000 (land) and a little beyond.
    land: i64,
    /// The dry cells' height, m.
    high: i64,
    /// The wet cells' depth, m (negative).
    deep: i64,
    /// The relief between cells, m.
    relief: i64,
    /// How sharp the relief is, per mille.
    sharp: i64,
    /// How oceanic the crust is, per mille.
    oceanic: i64,
    /// The share of wet cells around, per mille.
    wet: i64,
    /// How large the sharpened shares of land around are, per mille of
    /// a plain cell's.
    firm: i64,
    plate: u8,
}

/// The detail stage of a planet.
pub struct Detail<'a> {
    planet: &'a Planet,
    seed: u64,
    /// For each cell, the cells whose weight may reach a point of it.
    around: Vec<Vec<u32>>,
    /// Each cell: land (1000) or sea (−1000), sharpened.
    land: Vec<i32>,
    dry: Vec<bool>,
    /// Each dry cell's height, m, sharpened among the dry cells.
    high: Vec<i32>,
    /// Each wet cell's depth, m, sharpened among the wet cells.
    deep: Vec<i32>,
    /// Each cell's relief with its neighbours, m, less what its sediment
    /// buries.
    relief: Vec<i32>,
    /// Each cell's sharpness, per mille.
    sharp: Vec<i32>,
    shields: Vec<Shield>,
    /// For each cell, the volcanoes that may reach a point of it.
    shields_near: Vec<Vec<u32>>,
    /// Near a trench: the plate that sinks and the one that rides.
    margin: Vec<(u8, u8)>,
    /// Near a trench: the shift of the plates' line, a vector toward
    /// the riding plate as long as the axis lies seaward (sphere units).
    pull: Vec<V3>,
    /// Near a trench: from its axis to where the riding plate's toe
    /// reaches the sea's level, km.
    forearc: Vec<i32>,
    /// Near a ridge: how much of its steps the line takes, per mille,
    /// and the pole its two plates part about (an index in `poles`).
    stepped: Vec<i32>,
    pole: Vec<u16>,
    poles: Vec<V3>,
    /// Whether any cell that weighs on a point of the cell moves the
    /// plates' line.
    moved: Vec<bool>,
    /// The share of two plates' votes at a distance from their line,
    /// per mille of their difference, by km.
    lead: Vec<i64>,
}

/// One mix of splitmix64 over a lattice point: the detail's own draw,
/// lighter than the chained [`hash`] (it is called a hundred times a
/// point).
fn lattice(seed: u64, i: i64, j: i64, k: i64) -> u64 {
    let mut z = seed
        .wrapping_add((i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .wrapping_add((j as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f))
        .wrapping_add((k as u64).wrapping_mul(0x1656_67b1_9e37_79f9));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Smooth gradient noise over space (Perlin's, in integers), about −1000
/// to 1000, on a lattice of `cell` sphere units: no seam on the sphere,
/// and no value pinned at the lattice's points as value noise has.
fn gradient(seed: u64, p: V3, cell: i64) -> i64 {
    const Q: i64 = 4096;
    let mut base = [0_i64; 3];
    let mut f = [0_i64; 3];
    let mut fade = [0_i64; 3];
    for a in 0..3 {
        base[a] = p[a].div_euclid(cell);
        let t = p[a].rem_euclid(cell) * Q / cell;
        f[a] = t;
        // 6t⁵ − 15t⁴ + 10t³: flat at both ends, twice over.
        let cube = t * t * t / (Q * Q);
        fade[a] = cube * (6 * t * t / Q - 15 * t + 10 * Q) / Q;
    }
    let corner = |dx: i64, dy: i64, dz: i64| -> i64 {
        let h = lattice(seed, base[0] + dx, base[1] + dy, base[2] + dz) & 15;
        let (x, y, z) = (f[0] - dx * Q, f[1] - dy * Q, f[2] - dz * Q);
        let u = if h < 8 { x } else { y };
        let v = if h < 4 {
            y
        } else if h == 12 || h == 14 {
            x
        } else {
            z
        };
        (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
    };
    let lerp = |a: i64, b: i64, t: i64| a + (b - a) * t / Q;
    let x00 = lerp(corner(0, 0, 0), corner(1, 0, 0), fade[0]);
    let x10 = lerp(corner(0, 1, 0), corner(1, 1, 0), fade[0]);
    let x01 = lerp(corner(0, 0, 1), corner(1, 0, 1), fade[0]);
    let x11 = lerp(corner(0, 1, 1), corner(1, 1, 1), fade[0]);
    let y0 = lerp(x00, x10, fade[1]);
    let y1 = lerp(x01, x11, fade[1]);
    // The lattice's values reach about ±Q; a slice of them rarely more
    // than ±0.7 Q.
    lerp(y0, y1, fade[2]) * 1000 / (Q * 7 / 10)
}

/// A cell's weight at a squared distance (sphere units): one at the
/// cell's centre, nothing at [`REACH_KM`], smooth in between and at the
/// end (so no line shows where a cell stops counting). 0..=65536.
fn weight(d2: i64) -> i64 {
    let r2 = units(REACH_KM) * units(REACH_KM);
    if d2 >= r2 {
        return 0;
    }
    let u = (r2 - d2) * 65_536 / r2;
    (((u * u) >> 16) * u) >> 16
}

fn dist2(a: V3, b: V3) -> i64 {
    let d = sub(a, b);
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

impl<'a> Detail<'a> {
    /// The detail stage of a planet: what it reads of each cell, prepared
    /// once.
    #[must_use]
    pub fn new(planet: &'a Planet) -> Self {
        let sphere = &planet.sphere;
        let h = &*planet.history;
        let t = planet.step;
        let seed = hash(&[planet.seed, P_DETAIL]);
        let gather = units(REACH_KM + CELL_SLACK_KM);
        let around: Vec<Vec<u32>> = (0..CELLS)
            .map(|c| within(sphere, c, sphere.centre[c], gather))
            .collect();
        let dry: Vec<bool> = (0..CELLS).map(|c| planet.dry(c)).collect();
        let wet: Vec<bool> = dry.iter().map(|&d| !d).collect();
        let all = vec![true; CELLS];
        let land_raw: Vec<i32> = dry.iter().map(|&d| if d { 1000 } else { -1000 }).collect();
        // A hollow (land below the sea's level) is drawn as low land.
        let high_raw: Vec<i32> = planet.elevation.iter().map(|&e| e.max(1)).collect();
        let deep_raw: Vec<i32> = planet.elevation.iter().map(|&e| e.min(0)).collect();
        let relief: Vec<i32> = (0..CELLS)
            .map(|c| {
                // The relief between a cell and its neighbours of the
                // same crust (a shelf's edge is a slope of sediment, not
                // a relief).
                let (mut sum, mut n) = (0_i64, 0_i64);
                for &(m, _) in &sphere.links[c] {
                    let m = m as usize;
                    if planet.continental[m] == planet.continental[c] {
                        sum += i64::from((planet.elevation[c] - planet.elevation[m]).abs());
                        n += 1;
                    }
                }
                let mut rel = sum / n.max(1);
                if !planet.continental[c] && h.thick_at[t][c] <= FLOOR_THICK {
                    rel = rel * FLOOR_SHARE / 1000;
                }
                // Sediment fills the low ground first: it buries the
                // relief up to its own thickness.
                let silt = i64::from(h.silt_at[t][c]);
                (rel * rel / (rel + silt).max(1)) as i32
            })
            .collect();
        let sharp: Vec<i32> = (0..CELLS)
            .map(|c| {
                if !planet.continental[c] {
                    return if h.thick_at[t][c] > FLOOR_THICK {
                        ARC_SHARP
                    } else {
                        FLOOR_SHARP
                    } as i32;
                }
                let ago = h.orogeny_at[t][c];
                if ago == history::NEVER {
                    0
                } else {
                    (1000 - i64::from(ago) * 1000 / OROGEN_FADES_MY).max(0) as i32
                }
            })
            .collect();
        let mut detail = Self {
            planet,
            seed,
            around,
            land: land_raw.clone(),
            dry,
            high: high_raw.clone(),
            deep: deep_raw.clone(),
            relief,
            sharp,
            shields: Vec::new(),
            shields_near: vec![Vec::new(); CELLS],
            margin: vec![(NO_PLATE, NO_PLATE); CELLS],
            pull: vec![[0; 3]; CELLS],
            forearc: vec![0; CELLS],
            stepped: vec![0; CELLS],
            pole: vec![NO_POLE; CELLS],
            poles: Vec::new(),
            moved: vec![false; CELLS],
            lead: Vec::new(),
        };
        detail.land = detail.sharpened(&land_raw, &all, false);
        detail.high = detail.sharpened(&high_raw, &detail.dry.clone(), true);
        detail.deep = detail.sharpened(&deep_raw, &wet, true);
        detail.raise_shields();
        detail.trenches();
        detail.ridges();
        detail.moved = (0..CELLS)
            .map(|c| {
                detail.around[c]
                    .iter()
                    .any(|&n| detail.pull[n as usize] != [0; 3] || detail.stepped[n as usize] > 0)
            })
            .collect();
        // Two plates' votes across a straight line: the weights beyond a
        // distance `x` of the point, of all the weights around it.
        let r = REACH_KM;
        let slice = |u: i64| {
            let a = (r * r - u * u) * 1_000_000 / (r * r);
            a * a / 1_000_000 * a / 1_000_000 * (a * 1_000_000).isqrt() / 1_000_000
        };
        let whole: i64 = (-r..=r).map(slice).sum();
        detail.lead = (0..=r)
            .map(|x| 1000 - 2000 * (x + 1..=r).map(slice).sum::<i64>() / whole.max(1))
            .collect();
        detail
    }

    /// Step 6's trenches (version 21). The model's plates meet on a
    /// line between two cells, and a continent's edge cell above a
    /// trench is dry up to that line: drawn as it is, the coast and the
    /// trench were one line, the coast wandering over it. A trench lies
    /// off its coast: its axis is drawn seaward of the grid's line, in
    /// the sinking cell where the model already has its deep
    /// ([`TRENCH_AXIS_KM`]), farther where sediment makes a wedge
    /// ([`WEDGE_TAPER`]).
    fn trenches(&mut self) {
        let planet = self.planet;
        let sphere = &planet.sphere;
        let h = &*planet.history;
        let t = planet.step;
        let step_my = planet.settings.step_my;
        let mut width = vec![0_i64; CELLS];
        for c in 0..CELLS {
            if let Some(e) = planet.edge[c].filter(|e| e.kind == Kind::Trench) {
                // The wedge's section, km²: the sediment on the floor
                // times what a step brings in; its width at the taper.
                let silt = i64::from(h.silt_at[t][c]);
                let wedge = (2 * silt * i64::from(e.rate) * step_my / WEDGE_TAPER).isqrt();
                // (No farther than the blend can move a line: a cell
                // and a half.)
                width[c] = (TRENCH_AXIS_KM + wedge).min(REACH_KM - TRENCH_AXIS_KM);
            }
        }
        let mut sources: Vec<(usize, u32)> = Vec::new();
        let mut own = vec![[0_i64; 3]; CELLS];
        for c in 0..CELLS {
            let Some(e) = planet.edge[c] else { continue };
            let mine = planet.plate[c];
            match e.kind {
                Kind::Trench => {
                    self.margin[c] = (mine, e.other);
                    own[c] = scale(e.normal, units(width[c]));
                }
                Kind::Arc => {
                    // As wide as the trench cells it rides over.
                    let (mut sum, mut n) = (0_i64, 0_i64);
                    for &(m, _) in &sphere.links[c] {
                        if planet.plate[m as usize] == e.other && width[m as usize] > 0 {
                            sum += width[m as usize];
                            n += 1;
                        }
                    }
                    width[c] = if n > 0 { sum / n } else { TRENCH_AXIS_KM };
                    self.margin[c] = (e.other, mine);
                    own[c] = scale(e.normal, -units(width[c]));
                }
                _ => continue,
            }
            sources.push((c, c as u32));
        }
        let (far, from) = sphere.spread(
            &sources,
            |a, b| planet.plate[a] == planet.plate[b],
            MARGIN_REACH_KM.1,
        );
        for c in 0..CELLS {
            if far[c] >= MARGIN_REACH_KM.1 {
                continue;
            }
            let src = from[c] as usize;
            let fade = i64::from(MARGIN_REACH_KM.1 - far[c].max(MARGIN_REACH_KM.0)) * ONE
                / i64::from(MARGIN_REACH_KM.1 - MARGIN_REACH_KM.0);
            self.margin[c] = self.margin[src];
            self.pull[c] = scale(own[src], fade);
            self.forearc[c] = width[src] as i32;
        }
    }

    /// Step 6's ridges (version 21). Two plates part along small
    /// circles about the pole of their relative turn: a ridge is a
    /// staircase of spreading segments across the motion (on great
    /// circles through that pole) joined by transform faults along it.
    /// The model's cells cannot hold steps of tens of km: near a ridge
    /// the plates' line is drawn in bands of distance from the pole
    /// ([`RIDGE_SEGMENT_KM`]), in each band where the line stands at the
    /// band's middle. A ridge square to the motion stays as it is; the
    /// more askew, the longer its transforms.
    fn ridges(&mut self) {
        let planet = self.planet;
        let sphere = &planet.sphere;
        let sources: Vec<(usize, u32)> = (0..CELLS)
            .filter(|&c| planet.edge[c].is_some_and(|e| e.kind == Kind::Ridge))
            .map(|c| (c, c as u32))
            .collect();
        let (far, from) = sphere.spread(
            &sources,
            |a, b| planet.plate[a] == planet.plate[b],
            RIDGE_REACH_KM.1,
        );
        let turn = |k: u8| {
            let p = &planet.plates.plates[k as usize];
            scale(p.pole, p.speed * ONE)
        };
        let mut pairs: Vec<(u8, u8)> = Vec::new();
        let mut steps = vec![0_i32; CELLS];
        for c in 0..CELLS {
            if far[c] >= RIDGE_REACH_KM.1 || planet.continental[c] {
                continue;
            }
            let other = planet.edge[from[c] as usize].expect("a source").other;
            let mine = planet.plate[c];
            let pair = (mine.min(other), mine.max(other));
            let relative = sub(turn(pair.0), turn(pair.1));
            if norm(relative) == 0 {
                continue;
            }
            let id = pairs.iter().position(|&p| p == pair).unwrap_or_else(|| {
                pairs.push(pair);
                self.poles.push(normalize(relative));
                pairs.len() - 1
            });
            self.pole[c] = id as u16;
            steps[c] = (i64::from(RIDGE_REACH_KM.1 - far[c].max(RIDGE_REACH_KM.0)) * 1000
                / i64::from(RIDGE_REACH_KM.1 - RIDGE_REACH_KM.0)) as i32;
        }
        // Where two ridges meet, each has its own pole: neither's steps
        // hold there.
        for c in 0..CELLS {
            let alone = self.around[c].iter().all(|&n| {
                let p = self.pole[n as usize];
                p == NO_POLE || p == self.pole[c]
            });
            self.stepped[c] = if alone { steps[c] } else { 0 };
        }
    }

    /// A point near a ridge among the bands of distance from the pole
    /// `id`: its distance from the pole and its band's two ends, m along
    /// the sphere, and the same point at another distance.
    fn band(&self, q: V3, id: u16) -> Option<(i64, i64, i64, impl Fn(i64) -> V3)> {
        let pole = self.poles[id as usize];
        let z = dot(q, pole);
        let flat = sub(q, scale(pole, z));
        if norm(flat) < ONE / 1000 {
            return None;
        }
        // The angle from the pole, millionths of a radian: a coarse
        // value, then Newton's steps on its cosine.
        let mut psi = tenths(angle_of(z, norm(flat)));
        for _ in 0..3 {
            psi += (cos(psi) - z) * ONE / sin(psi).max(ONE / 1000);
        }
        let s = psi * RADIUS_KM / 1000;
        let seg = RIDGE_SEGMENT_KM * 1000;
        let seed = self.seed ^ 0x71;
        let node = |k: i64| {
            let jitter = lattice(seed, i64::from(id), k, 0) % (seg as u64 * 8 / 10);
            k * seg + jitter as i64 - seg * 4 / 10
        };
        let k = s.div_euclid(seg);
        let (lo, hi) = if s < node(k) {
            (node(k - 1), node(k))
        } else if s >= node(k + 1) {
            (node(k + 1), node(k + 2))
        } else {
            (node(k), node(k + 1))
        };
        let out = normalize(flat);
        let at = move |m: i64| {
            let psi = m * 1000 / RADIUS_KM;
            normalize(add(scale(pole, cos(psi)), scale(out, sin(psi))))
        };
        Some((s, lo, hi, at))
    }

    /// A point near a ridge moved to the middle of its band, `share`
    /// per mille of the way.
    fn step_of(&self, q: V3, id: u16, share: i64) -> V3 {
        match self.band(q, id) {
            Some((s, lo, hi, at)) => at(s + (i64::midpoint(lo, hi) - s) * share / 1000),
            None => q,
        }
    }

    /// Step 6: the plate of a pushed point `q` of cell `c`, and near a
    /// trench its distance from the axis, km (positive on the riding
    /// plate), with the width of the forearc there, km.
    fn line(&self, q: V3, c: usize) -> (u8, Option<(i64, i64)>) {
        let sphere = &self.planet.sphere;
        let mut at = q;
        let mut pair = (NO_PLATE, NO_PLATE);
        let mut forearc = 0;
        if self.moved[c] {
            let (mut ws, mut wm) = (0_i64, 0_i64);
            let (mut pull, mut steps, mut wide) = ([0_i64; 3], 0_i64, 0_i64);
            for &n in &self.around[c] {
                let n = n as usize;
                let w = weight(dist2(q, sphere.centre[n]));
                if w == 0 {
                    continue;
                }
                ws += w;
                steps += w * i64::from(self.stepped[n]);
                if self.margin[n].0 != NO_PLATE {
                    wm += w;
                    wide += w * i64::from(self.forearc[n]);
                    pull = add(pull, self.pull[n].map(|v| v * w / 65_536));
                }
            }
            let ws = ws.max(1);
            if self.pole[c] != NO_POLE && steps > 0 {
                at = self.step_of(at, self.pole[c], steps / ws);
            }
            if wm > 0 {
                at = normalize(add(at, pull.map(|v| v * 65_536 / ws)));
                pair = self.margin[c];
                forearc = wide / wm;
            }
        }
        let cell = if at == q { c } else { sphere.cell_of(at) };
        let mut votes = [(NO_PLATE, 0_i64); 12];
        for &n in &self.around[cell] {
            let n = n as usize;
            let w = weight(dist2(at, sphere.centre[n]));
            if w == 0 {
                continue;
            }
            let plate = self.planet.plate[n];
            if let Some(v) = votes.iter_mut().find(|v| v.0 == plate || v.0 == NO_PLATE) {
                v.0 = plate;
                v.1 += w;
            }
        }
        let plate = votes
            .iter()
            .filter(|v| v.0 != NO_PLATE)
            .max_by_key(|v| (v.1, Reverse(v.0)))
            .map_or(self.planet.plate[cell], |v| v.0);
        let of = |p: u8| votes.iter().find(|v| v.0 == p).map_or(0, |v| v.1);
        let (sink, ride) = (of(pair.0), of(pair.1));
        if pair.0 == NO_PLATE || sink + ride == 0 {
            return (plate, None);
        }
        let lead = (ride - sink) * 1000 / (sink + ride);
        let km = self.lead.partition_point(|&l| l < lead.abs()) as i64;
        (plate, Some((km * lead.signum(), forearc.max(1))))
    }

    /// The plate of a point: the cells around vote, the line between
    /// two plates drawn as step 6 draws it (a trench's axis seaward, a
    /// ridge in steps).
    #[must_use]
    pub fn plate_at(&self, p: V3) -> u8 {
        let q = self.pushed(p);
        self.line(q, self.planet.sphere.cell_of(q)).0
    }

    /// Whether the plates' line beside `p` is a ridge's transform fault:
    /// `p` lies within `reach` km of the end of its band, the plate
    /// just across that end is another (the line runs along the band's
    /// end, which is along the motion) and the line does not cross the
    /// motion within `reach` of `p`.
    #[must_use]
    pub fn on_transform(&self, p: V3, reach: i64) -> bool {
        let q = self.pushed(p);
        let sphere = &self.planet.sphere;
        let c = sphere.cell_of(q);
        if self.pole[c] == NO_POLE || !self.around[c].iter().any(|&n| self.stepped[n as usize] > 0)
        {
            return false;
        }
        let Some((s, lo, hi, at)) = self.band(q, self.pole[c]) else {
            return false;
        };
        let end = if s - lo < hi - s { lo } else { hi };
        if (s - end).abs() > reach * 1000 {
            return false;
        }
        // The same point a km beyond the band's end.
        let beyond = at(end + (end - s).signum() * 1000 + (end - s));
        if self.line(q, c).0 == self.line(beyond, sphere.cell_of(beyond)).0 {
            return false;
        }
        // And the line does not cross the motion here (a spreading
        // segment's end, beside the corner of a step): the same plate on
        // both sides of the point along the motion.
        let way = normalize(cross(self.poles[self.pole[c] as usize], q));
        let side = |k: i64| {
            let x = normalize(add(q, scale(way, k * units(reach))));
            self.line(x, sphere.cell_of(x)).0
        };
        side(1) == side(-1)
    }

    /// `target` sharpened among the cells of `mask`: values whose blend,
    /// at each cell's centre, comes close to the cell's own; `bounded`,
    /// none beyond what the cells around show (a height, a depth).
    fn sharpened(&self, target: &[i32], mask: &[bool], bounded: bool) -> Vec<i32> {
        let sphere = &self.planet.sphere;
        let mut v: Vec<i32> = target.to_vec();
        for _ in 0..SHARPEN {
            let next: Vec<i32> = (0..CELLS)
                .map(|c| {
                    if !mask[c] {
                        return v[c];
                    }
                    let (mut sum, mut ws) = (0_i64, 0_i64);
                    for &n in &self.around[c] {
                        let n = n as usize;
                        if mask[n] {
                            let w = weight(dist2(sphere.centre[c], sphere.centre[n]));
                            sum += w * i64::from(v[n]);
                            ws += w;
                        }
                    }
                    let sharp = v[c] + target[c] - (sum / ws.max(1)) as i32;
                    if !bounded {
                        return sharp;
                    }
                    // No higher and no lower than the cells around are.
                    let near = || {
                        self.around[c]
                            .iter()
                            .filter(|&&n| mask[n as usize])
                            .map(|&n| target[n as usize])
                    };
                    sharp.clamp(near().min().unwrap_or(sharp), near().max().unwrap_or(sharp))
                })
                .collect();
            v = next;
        }
        v
    }

    /// Step 5's volcanoes: one at each mark of each hotspot's chain.
    fn raise_shields(&mut self) {
        let sphere = &self.planet.sphere;
        for (k, spot) in self.planet.hotspots.iter().enumerate() {
            for (i, &(at, age)) in spot.track.iter().enumerate() {
                if age >= TRACK_MYR {
                    continue;
                }
                let draw =
                    |what: u64| (hash(&[self.seed, 0x51, k as u64, i as u64, what]) % 1001) as i64;
                // Most are small, a few large.
                let size = draw(0) * draw(1) / 1000;
                let top = SHIELD_M * size / 1000 * (TRACK_MYR - age) / TRACK_MYR;
                let foot = units(SHIELD_KM.0 + (SHIELD_KM.1 - SHIELD_KM.0) * size / 1000);
                let east = east_at(at);
                let north = north_at(at, east);
                let off =
                    |d: V3, what: u64| scale(d, units(SHIELD_OFF_KM) * (draw(what) - 500) / 500);
                let at = normalize(add(add(at, off(east, 2)), off(north, 3)));
                let id = self.shields.len() as u32;
                self.shields.push(Shield { at, top, foot });
                let c = sphere.cell_of(at);
                for n in within(sphere, c, at, foot + units(CELL_SLACK_KM)) {
                    self.shields_near[n as usize].push(id);
                }
            }
        }
    }

    /// The cells around a pushed point, blended.
    fn blend(&self, q: V3, c: usize) -> Blend {
        let planet = self.planet;
        let (mut ws, mut wl, mut wo) = (0_i64, 0_i64, 0_i64);
        let (mut land, mut high, mut deep, mut relief, mut sharp) = (0_i64, 0, 0, 0, 0);
        let mut firm = 0_i64;
        let mut votes = [(u8::MAX, 0_i64); 12];
        for &n in &self.around[c] {
            let n = n as usize;
            let w = weight(dist2(q, planet.sphere.centre[n]));
            if w == 0 {
                continue;
            }
            ws += w;
            land += w * i64::from(self.land[n]);
            firm += w * i64::from(self.land[n].abs());
            if self.dry[n] {
                wl += w;
                high += w * i64::from(self.high[n]);
            } else {
                deep += w * i64::from(self.deep[n]);
            }
            relief += w * i64::from(self.relief[n]);
            sharp += w * i64::from(self.sharp[n]);
            if !planet.continental[n] {
                wo += w;
            }
            let plate = planet.plate[n];
            if let Some(v) = votes.iter_mut().find(|v| v.0 == plate || v.0 == u8::MAX) {
                v.0 = plate;
                v.1 += w;
            }
        }
        let ws = ws.max(1);
        let plate = votes
            .iter()
            .filter(|v| v.0 != u8::MAX)
            .max_by_key(|v| (v.1, Reverse(v.0)))
            .map_or(planet.plate[c], |v| v.0);
        Blend {
            land: land / ws,
            high: if wl > 0 { (high / wl).max(1) } else { 1 },
            deep: if ws > wl {
                (deep / (ws - wl)).min(0)
            } else {
                0
            },
            relief: relief / ws,
            sharp: sharp / ws,
            oceanic: wo * 1000 / ws,
            wet: (ws - wl) * 1000 / ws,
            firm: (firm / ws).clamp(1000, 2000),
            plate,
        }
    }

    /// Step 1: the point pushed.
    fn pushed(&self, p: V3) -> V3 {
        let mut q = p;
        for (o, &(wave, push)) in PUSH.iter().enumerate() {
            for a in 0..3 {
                let n = gradient(self.seed ^ (0x10 + (o * 3 + a) as u64), p, units(wave));
                q[a] += n * units(push) / 1000;
            }
        }
        normalize(q)
    }

    /// Step 3: the coast's wander at a point, per mille of the way
    /// between a wet and a dry cell; `rough` (per mille) says how much
    /// of it is fine.
    fn wander(&self, q: V3, rough: i64) -> i64 {
        let keeps = COAST_KEEPS.0 + (COAST_KEEPS.1 - COAST_KEEPS.0) * rough / 1000;
        let (mut sum, mut gain) = (0_i64, COAST_WANDER);
        for o in 0..COAST_OCTAVES {
            let n = gradient(self.seed ^ (0x30 + o as u64), q, units(COAST_KM) >> o);
            // On a rough coast the sea enters by narrow inlets between
            // broad headlands (drowned valleys); a smooth one swings.
            let inlet = 2 * n.abs() - 1000 + 450;
            sum += (inlet * rough + n * (1000 - rough)) / 1000 * gain / 1000;
            gain = gain * keeps / 1000;
        }
        sum
    }

    /// Step 4: the relief finer than a cell at a point, per mille of its
    /// size at the broadest scale; `sharp` (per mille) turns round swells
    /// into crests and valleys.
    fn fine(&self, q: V3, sharp: i64) -> i64 {
        let keeps = RELIEF_KEEPS.0 + (RELIEF_KEEPS.1 - RELIEF_KEEPS.0) * sharp / 1000;
        // The crests' lines are bent by a slow noise, so they branch.
        let mut b = q;
        for a in 0..3 {
            let n = gradient(self.seed ^ (0x50 + a as u64), q, units(RELIEF_KM * 2));
            b[a] += n * units(RELIEF_KM / 6) * sharp / 1_000_000;
        }
        let (mut sum, mut gain, mut local) = (0_i64, 1000_i64, 1000_i64);
        for o in 0..RELIEF_OCTAVES {
            let n = gradient(self.seed ^ (0x60 + o as u64), b, units(RELIEF_KM) >> o);
            // A crest where the noise crosses zero, a valley on each
            // side: zero in the mean (a ridge's mean is about 450).
            let ridge = (1000 - 2 * n.abs()).max(-1000) - 450;
            let crest = sharp * CRESTS / 1000;
            let v = (ridge * crest + n * (1000 - crest)) / 1000;
            sum += v * gain / 1000 * local / 1000;
            // On young ground the heights are rough and the valleys'
            // floors smooth.
            let want = (750 + v * 3 / 4).clamp(250, 1500);
            local = (local * (1000 + (want - 1000) * sharp / 1000) / 1000).clamp(150, 1600);
            gain = gain * keeps / 1000;
        }
        sum
    }

    /// Step 5: the highest volcano standing over a point, m.
    fn shield(&self, q: V3, c: usize) -> i64 {
        let mut best = 0;
        for &id in &self.shields_near[c] {
            let s = self.shields[id as usize];
            let d = dist2(q, s.at).isqrt();
            if d < s.foot {
                // A shield's profile: gentle at the foot, steeper up.
                let u = (s.foot - d) * 1000 / s.foot;
                best = best.max(s.top * u / 1000 * (400 + 600 * u / 1000) / 1000);
            }
        }
        best
    }

    /// The first stage alone: the cells' heights blended smoothly, with
    /// no push, no cut coast and no finer relief.
    #[must_use]
    pub fn smooth(&self, p: V3) -> Ground {
        let c = self.planet.sphere.cell_of(p);
        let b = self.blend(p, c);
        Self::ground(&b, c, b.land, (0, 0), 0)
    }

    /// The cells that weigh on a point and their weights, as the
    /// heights' blend reads them (after the same push): for a map's own
    /// per-cell values, blended or voted as the plate is. Returns the
    /// cell the pushed point lies in.
    pub fn weigh(&self, p: V3, mut each: impl FnMut(usize, i64)) -> usize {
        let q = self.pushed(p);
        let c = self.planet.sphere.cell_of(q);
        for &n in &self.around[c] {
            let w = weight(dist2(q, self.planet.sphere.centre[n as usize]));
            if w > 0 {
                each(n as usize, w);
            }
        }
        c
    }

    /// The ground at a point: its height, land or sea.
    #[must_use]
    pub fn at(&self, p: V3) -> Ground {
        let q = self.pushed(p);
        let c = self.planet.sphere.cell_of(q);
        let b = self.blend(q, c);
        let cone = self.shield(q, c) * b.oceanic / 1000;
        let (plate, trench) = self.line(q, c);
        // How steep the ground is beside the shore, per mille: 400 m of
        // relief between cells is half way to the steepest coast.
        let steep = b.relief * 1000 / (b.relief + 400);
        let rough = (b.sharp * steep / 1000 * 2 + steep).min(1000);
        // The shore wanders; far from it nothing does.
        let shore = (1000 - b.land * b.land / 1000).max(0);
        let shore = shore * shore / 1000;
        // (`firm`: where the cells' values were sharpened, the share of
        // land crosses the shore faster; the wander keeps its reach.)
        let mut t = b.land + self.wander(q, rough) * shore / 1000 * b.firm / 1000;
        if let Some((x, forearc)) = trench {
            // The riding plate's toe is under the sea: the shore stands
            // back from the axis by the forearc's width and more, and
            // wanders there as any shore does. (The share of land falls
            // by a whole step, a wet cell to a dry one, over the
            // forearc's width; nothing is left of it half a width
            // behind.)
            t -= ((3 * forearc / 2 - x) * 1000 / forearc).clamp(0, 2000) * b.wet.min(500) / 500;
        }
        let size = b.relief * SUBCELL / 1000 + cone * SHIELD_CUT / 1000;
        let mut g = Self::ground(&b, c, t, (self.fine(q, b.sharp), size), cone);
        g.plate = plate;
        if let Some((x, forearc)) = trench {
            // The trench's two walls: the riding plate's toe climbs
            // from the axis to the sea's level over the forearc's
            // width, the sinking plate bends down to the axis. Nothing
            // stands above them: no land on the axis, none seaward of
            // it within the bend.
            // (As deep as the sea the model has there: where its
            // trench cells are dry, the last of an ocean closing
            // between two lands, no sea is cut.)
            let floor = b.deep * b.wet / 1000;
            let wall = if x >= 0 {
                (-floor / INNER_WALL).min(forearc)
            } else {
                OUTER_WALL_KM
            };
            if x.abs() < wall && floor < 0 {
                let top = floor * (wall - x.abs()) / wall;
                if i64::from(g.height) > top {
                    g.height = top as i32;
                    g.land = false;
                }
            }
        }
        g
    }

    /// The height from a blend, the share of land `t` once the coast is
    /// cut, the finer relief (per mille of its size, and its size in m)
    /// and a volcano `cone`, m.
    fn ground(b: &Blend, c: usize, t: i64, (fine, size): (i64, i64), cone: i64) -> Ground {
        let t = t.clamp(-1000, 1000);
        let d = fine * size / 1000;
        let height = if t > 0 {
            // The land climbs from its shore and levels to the cells'
            // height.
            let base = b.high * t / 1000 * (1400 - 400 * t / 1000) / 1000;
            let d = d + fine * (base * b.sharp / 1000 * INCISION / 1000) / 1000;
            // No valley is cut below the sea.
            let cut = if d >= 0 {
                base + d
            } else {
                base * base / (base - d).max(1)
            };
            cut.max(1) + cone
        } else {
            // The sea deepens slowly from the shore, then falls to the
            // cells' depth.
            let s = -t;
            let base = b.deep * s / 1000 * s / 1000;
            let d = if d >= 0 {
                d
            } else {
                d * (s * 1000 / SHORE_RAMP).min(1000) / 1000
            };
            base + d + cone
        };
        Ground {
            height: height.clamp(-11_000, 9_000) as i32,
            land: t > 0 || height > 0,
            continental: (1000 - b.oceanic) as i32,
            plate: b.plate,
            cell: c as u32,
        }
    }
}

/// The cells whose centre lies within `reach` (sphere units) of `at`,
/// walking the grid from `from` (a cell near `at`), in a fixed order.
fn within(sphere: &Sphere, from: usize, at: V3, reach: i64) -> Vec<u32> {
    let mut found = vec![from as u32];
    let mut k = 0;
    // The walk goes one ring past the reach, so a skewed cell cannot
    // hide one behind it.
    let walk = reach + units(100);
    while k < found.len() {
        let c = found[k] as usize;
        k += 1;
        for &(n, _) in &sphere.links[c] {
            if !found.contains(&n) && dist2(at, sphere.centre[n as usize]) <= walk * walk {
                found.push(n);
            }
        }
    }
    found.retain(|&n| dist2(at, sphere.centre[n as usize]) <= reach * reach);
    found.sort_unstable();
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::made;

    /// Points all over the sphere, the same at every run.
    fn points(n: u64) -> Vec<V3> {
        (0..n).map(|k| random_unit(77, P_DETAIL, k)).collect()
    }

    #[test]
    fn a_point_has_one_ground_whatever_the_order_of_the_calls() {
        let planet = made(14);
        let (a, b) = (Detail::new(planet), Detail::new(planet));
        let ps = points(400);
        let forward: Vec<Ground> = ps.iter().map(|&p| a.at(p)).collect();
        // The same points asked backwards of another preparation, each
        // after a point far from it.
        for (k, &p) in ps.iter().enumerate().rev() {
            let _ = b.at(ps[(k * 7 + 3) % ps.len()]);
            assert_eq!(b.at(p), forward[k], "point {k}");
        }
        // A window's point is the same point: a neighbour a kilometre
        // away, asked first, changes nothing.
        for (k, &p) in ps.iter().enumerate().take(50) {
            let _ = a.at(step(p, east_at(p), 1));
            assert_eq!(a.at(p), forward[k]);
        }
    }

    #[test]
    fn the_ground_is_continuous_across_the_cells_edges() {
        let planet = made(14);
        let detail = Detail::new(planet);
        let sphere = &planet.sphere;
        let (mut smooth, mut full) = (0_i32, 0_i32);
        for c in (0..CELLS).step_by(7) {
            for &(n, _) in &sphere.links[c] {
                // The middle of the edge between two cells, and a point
                // ten metres on each side of it.
                let mid = normalize(add(sphere.centre[c], sphere.centre[n as usize]));
                let across = normalize(sub(sphere.centre[n as usize], sphere.centre[c]));
                let side = |k: i64| normalize(add(mid, scale(across, k * units(1) / 100)));
                let (p, q) = (side(-1), side(1));
                smooth = smooth.max((detail.smooth(p).height - detail.smooth(q).height).abs());
                full = full.max((detail.at(p).height - detail.at(q).height).abs());
            }
        }
        // Twenty metres apart: a jump at a cell's edge would show (a
        // trench's wall falls 4 m there, a young range's crest 16 m).
        assert!(smooth <= SMOOTH_STEP_M, "smooth {smooth}");
        assert!(full <= FULL_STEP_M, "full {full}");
    }

    /// The largest steps allowed across the cells' edges, 20 m apart, m:
    /// measured 1 and 16 (seed 14, 28 November 2026; 42 and 299 at 200 m,
    /// ten times the distance: slopes, not jumps).
    const SMOOTH_STEP_M: i32 = 12;
    const FULL_STEP_M: i32 = 60;

    #[test]
    fn the_lands_share_is_kept() {
        let planet = made(14);
        let detail = Detail::new(planet);
        let ps = points(60_000);
        let model = ps
            .iter()
            .filter(|&&p| planet.dry(planet.sphere.cell_of(p)))
            .count() as i64;
        let fine = ps.iter().filter(|&&p| detail.at(p).land).count() as i64;
        let smooth = ps.iter().filter(|&&p| detail.smooth(p).land).count() as i64;
        let n = ps.len() as i64;
        // Measured on seed 14 (28 November 2026): 12,631 points of
        // 60,000 on land in the model, 12,614 once blended, 12,750 with
        // the detail (its islands): 2 per mille of the sphere more.
        assert!(
            (fine - model).abs() * 1000 <= SHARE_DRIFT * n,
            "{model} {fine}"
        );
        assert!(
            (smooth - model).abs() * 1000 <= SHARE_DRIFT * n,
            "{model} {smooth}"
        );
    }

    #[test]
    fn the_cells_that_weigh_on_a_point_vote_its_plate() {
        let planet = made(14);
        let detail = Detail::new(planet);
        for p in points(2_000) {
            let mut votes = [0_i64; 256];
            let c = detail.weigh(p, |n, w| votes[planet.plate[n] as usize] += w);
            let g = detail.at(p);
            assert_eq!(g.cell as usize, c);
            assert_eq!(g.plate, detail.plate_at(p));
            // Away from the trenches and the ridges, whose lines step 6
            // draws.
            if detail.moved[c] {
                continue;
            }
            let best = (0..256_usize)
                .max_by_key(|&k| (votes[k], Reverse(k)))
                .expect("a plate");
            assert_eq!(best, g.plate as usize);
        }
    }

    #[test]
    fn no_land_stands_on_a_trenchs_axis_and_the_shore_stands_back() {
        let planet = made(14);
        let detail = Detail::new(planet);
        let sphere = &planet.sphere;
        let (mut tried, mut back, mut on_axis) = (0, 0, 0);
        for c in 0..CELLS {
            let Some(e) = planet.edge[c] else { continue };
            // A trench with a deep sea in its cell.
            if e.kind != Kind::Trench || planet.elevation[c] > -3_000 {
                continue;
            }
            // Across the line, every 5 km, from the sinking side.
            let from = step(sphere.centre[c], e.normal.map(|v| -v), 150);
            let ground: Vec<Ground> = (0..=80)
                .map(|k| detail.at(step(from, e.normal, k * 5)))
                .collect();
            let Some(line) = (1..=80)
                .find(|&k| ground[k - 1].plate == planet.plate[c] && ground[k].plate == e.other)
            else {
                continue;
            };
            tried += 1;
            on_axis += usize::from(ground[line - 1].land || ground[line].land);
            // The first land of the riding side, if the transect has
            // any.
            if let Some(shore) = (line..=80).find(|&k| ground[k].land) {
                back += usize::from((shore - line) * 5 >= SHORE_BACK_KM);
            } else {
                back += 1;
            }
        }
        assert!(tried > 200, "{tried}");
        // (Version 23's planet of seed 14 has one transect in some 300
        // with land on the axis: a lone cell of a continent's tip
        // touches a trench's cell by its corner, at 51°N 154°W. The
        // detail stage's own defect, counted here and not hidden: one
        // in a hundred at most.)
        assert!(on_axis * 100 <= tried, "{on_axis} of {tried}");
        assert!(back * 100 >= tried * SHORE_BACK, "{back} of {tried}");
    }

    /// A shore this far from its trench's axis, km, stands back; so many
    /// of a hundred do.
    const SHORE_BACK_KM: usize = 30;
    const SHORE_BACK: usize = 90;

    #[test]
    fn a_ridge_is_drawn_in_steps_about_its_plates_pole() {
        let planet = made(14);
        let detail = Detail::new(planet);
        let sphere = &planet.sphere;
        assert!(detail.poles.len() > 2, "{}", detail.poles.len());
        let (mut flat, mut faults, mut spreads) = (0, 0, 0);
        for c in 0..CELLS {
            if detail.pole[c] == NO_POLE || detail.stepped[c] < 1000 {
                continue;
            }
            let q = sphere.centre[c];
            let Some((s, lo, hi, at)) = detail.band(q, detail.pole[c]) else {
                continue;
            };
            assert!(lo <= s && s < hi, "{lo} {s} {hi}");
            assert!(hi - lo >= RIDGE_SEGMENT_KM * 200 && hi - lo <= RIDGE_SEGMENT_KM * 1800);
            // Every point of a band is read at the band's middle: the
            // line is one great circle through the pole there.
            let other = at(lo + (hi - lo) / 4);
            let (a, b) = (
                detail.step_of(q, detail.pole[c], 1000),
                detail.step_of(other, detail.pole[c], 1000),
            );
            assert!(km_between(a, b) <= 1, "{a:?} {b:?}");
            flat += 1;
            // Along the ridge's own cells, both kinds of piece show.
            if planet.edge[c].is_some_and(|e| e.kind == Kind::Ridge) {
                for k in -9..=9 {
                    let p = step(q, planet.edge[c].expect("an edge").normal, k * 10);
                    if detail.on_transform(p, 4) {
                        faults += 1;
                    } else {
                        spreads += 1;
                    }
                }
            }
        }
        assert!(flat > 500, "{flat}");
        assert!(faults > 20 && spreads > 10 * faults, "{faults} {spreads}");
    }

    /// How far the land's share may move, per mille of the sphere.
    const SHARE_DRIFT: i64 = 4;

    #[test]
    fn no_island_stands_in_the_deep_ocean_far_from_any_cause() {
        let planet = made(14);
        let detail = Detail::new(planet);
        let h = &*planet.history;
        let sphere = &planet.sphere;
        let mut tried = 0;
        let mut shallowest = i32::MIN;
        for p in points(60_000) {
            let c = sphere.cell_of(p);
            // Plain ocean floor deeper than 2,500 m for 400 km around,
            // and no hotspot's volcano within 400 km.
            let plain = within(sphere, c, sphere.centre[c], units(400))
                .iter()
                .all(|&n| {
                    let n = n as usize;
                    !planet.continental[n]
                        && planet.elevation[n] < -2_500
                        && h.thick_at[planet.step][n] <= FLOOR_THICK
                });
            if !plain || detail.shields.iter().any(|s| km_between(s.at, p) < 400) {
                continue;
            }
            let g = detail.at(p);
            tried += 1;
            shallowest = shallowest.max(g.height);
            assert!(!g.land, "an island at {p:?}");
        }
        assert!(tried > 2_000, "{tried}");
        assert!(shallowest < -1_500, "{shallowest}");
    }
}
