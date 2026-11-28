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
//! Steps 1, 3, 4 and 5 are drawn by rule (plausible, guided by the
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
        };
        detail.land = detail.sharpened(&land_raw, &all, false);
        detail.high = detail.sharpened(&high_raw, &detail.dry.clone(), true);
        detail.deep = detail.sharpened(&deep_raw, &wet, true);
        detail.raise_shields();
        detail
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
        // How steep the ground is beside the shore, per mille: 400 m of
        // relief between cells is half way to the steepest coast.
        let steep = b.relief * 1000 / (b.relief + 400);
        let rough = (b.sharp * steep / 1000 * 2 + steep).min(1000);
        // The shore wanders; far from it nothing does.
        let shore = (1000 - b.land * b.land / 1000).max(0);
        let shore = shore * shore / 1000;
        // (`firm`: where the cells' values were sharpened, the share of
        // land crosses the shore faster; the wander keeps its reach.)
        let t = b.land + self.wander(q, rough) * shore / 1000 * b.firm / 1000;
        let size = b.relief * SUBCELL / 1000 + cone * SHIELD_CUT / 1000;
        Self::ground(&b, c, t, (self.fine(q, b.sharp), size), cone)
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
            let best = (0..256_usize)
                .max_by_key(|&k| (votes[k], Reverse(k)))
                .expect("a plate");
            assert_eq!(best, g.plate as usize);
        }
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
