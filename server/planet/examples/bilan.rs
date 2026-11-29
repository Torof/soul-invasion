//! The planet's balance sheet: one command, one stable table, written as
//! a JSON file per version of the model. Every later round of work on the
//! plates adds a row here, never a new program.
//!
//! ```text
//! cargo run --release -p planet --example bilan -- \
//!     --settings monde-defaut.ron --seeds 1-30 --version v10 --out bilan-v10.json
//! ```
//!
//! `--per-seed file.json` also writes each planet's own figures (land,
//! heights, plates, continents, pieces of land, land by latitude), to
//! choose seeds by; the table itself does not change.
//!
//! The rows: the land/sea flips per step (all, far from the plates'
//! edges) and their share by cause; whether the rigid pieces of
//! continent stay unchanged; the plates by size class and the
//! short-lived ones; the continental crust kept (area, volume); the
//! ground below sea level inside the continents (linked to the ocean or
//! not) and what makes it change; whether a continent moves with its
//! plate; the rifts (how sinuous the cuts, how far the first cut strays
//! from a straight line, the share of its path in the belts of the
//! mosaic); the collisions of continents; the engine (when the plates
//! start to move, the trenches and ridges through time, the ocean
//! floor's age); the relief and the sea (high ground, the crust under
//! water); the plates' names; the seconds a planet takes; the census of
//! the plates' lives (born and dead by cause, size and place, followed
//! by their crust and not by their names), of their edges' jumps and of
//! the trenches' hinges (`common/census.rs`, version 23: the history is
//! what is judged, not only today's map).
//!
//! The planets are made on every core (`PLANET_THREADS` to change it),
//! each counted alone, and their counts added in the order of the seeds:
//! the table does not depend on the threads. Only its last row does, the
//! seconds a planet takes while the other cores work too; for a planet's
//! time alone, `PLANET_THREADS=1`.

#![recursion_limit = "256"]
#![allow(
    clippy::print_stdout,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::needless_range_loop,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::cast_possible_wrap,
    clippy::naive_bytecount,
    reason = "a measuring tool: one long count, written as rounded shares"
)]

use planet::history::{self, MAXP, OCEAN, Piece, What};
use planet::{CELLS, Planet, Settings, V3, dot, km_between, normalize};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

#[path = "common/census.rs"]
mod census;
#[path = "common/dynamics.rs"]
mod dynamics;
#[path = "common/edge_shapes.rs"]
mod edge_shapes;
#[path = "common/par.rs"]
mod par;

const CAUSES: [&str; 16] = [
    "the sea level alone",
    "a rift stretched it",
    "a stretched margin cooled",
    "an arc built",
    "a terrane docked",
    "a plume lifted it",
    "it wore down",
    "it levelled with its neighbours",
    "sediment filled it",
    "a collision's pile rose",
    "a pile spread or wore down",
    "flood basalt",
    "height changed with no event",
    "it came out from under another piece",
    "new crust (silt, an arc's island)",
    "a hollow's link to the ocean changed",
];
const SWITCHES: [&str; 9] = [
    "unnamed",
    "weld after a collision",
    "block escaping a collision (no such thing since v15)",
    "terrane or arc docking",
    "lone cell on the grid's view",
    "large part cut off: its own plate, same motion",
    "small part cut off, taken by the plate beside",
    "crumb or enclosed small plate taken whole",
    "rift",
];
/// Patches of water, km²: small, medium, large, huge.
const SIZES: [(&str, i64); 4] = [
    ("under 50 k km2", 50_000),
    ("50-200 k km2", 200_000),
    ("200 k-1 M km2", 1_000_000),
    ("over 1 M km2", i64::MAX),
];
/// Plates, km²: micro, small, medium, large (the Earth: about 7 large,
/// 8 medium).
const PLATE_KM2: [i64; 3] = [500_000, 2_000_000, 20_000_000];
const PLATE_NAMES: [&str; 4] = [
    "micro under 0.5 M km2",
    "small 0.5-2 M",
    "medium 2-20 M",
    "large over 20 M",
];
/// Water is inland when no nearer than this to the ocean's floor, km.
const INLAND_KM: u32 = 300;
/// Far from the plates' edges, km.
const FAR_KM: u32 = 1000;
/// A cell of crust slides on its plate when it ends a step farther than
/// this from where its plate's turn carries it, km.
const SLIDE_KM: i64 = 2;
/// The plates move once their mean speed, weighted by their areas,
/// reaches this, mm a year.
const MOVING_MM: i64 = 10;
/// A late start: this step or later.
const LATE_STEP: i64 = 16;
/// Ocean floor older than this, My, is old (the Earth has almost none).
const OLD_FLOOR_MY: i64 = 200;
/// The boundary kinds of `History::kind` counted for the engine: a
/// ridge, and the side of a trench that sinks.
const KIND_RIDGE: u8 = 1;
const KIND_TRENCH: u8 = 4;

/// A cell of crust at a step.
#[derive(Clone, Copy)]
struct Seen {
    /// Dry as the model paints it; below the sea's level.
    dry: bool,
    low: bool,
    far: bool,
    under: bool,
    high: i64,
    pile: i64,
    lip: i64,
    pos: V3,
    own: u8,
    /// 0 dry, 1 hollow with no path to the ocean, 2 inland water linked
    /// to the ocean, 3 water near the ocean.
    water: u8,
    /// Its hollow's size class (when `water` is 1).
    size: u8,
}

fn back(p: &Piece, x: V3) -> V3 {
    let m = p.turn;
    normalize([0, 1, 2].map(|j| dot([m[0][j], m[1][j], m[2][j]], x)))
}

#[derive(Default)]
struct Count {
    steps: u64,
    planets: u64,
    followed: u64,
    far_followed: u64,
    flips: [u64; 16],
    far_flips: [u64; 16],
    // Rigid pieces of 30 cells or more: followed and untouched over 1, 5
    // and 20 steps; kept cells moved in their lattice, worst offset km.
    rigid: [[u64; 2]; 3],
    rigid_moved: u64,
    rigid_off: u64,
    plates_today: [u64; 4],
    plates_through: [u64; 4],
    lives: [u64; 4],
    plates_start: u64,
    // Hollows (no path to the ocean) and inland water linked to it.
    hollows: [u64; 4],
    hollow_km2: u64,
    hollow_painted_sea_km2: u64,
    linked_km2: u64,
    // Ground gone below the sea's level, and back above it, km², by
    // where (hollow under 200 k km², larger hollow, linked inland water)
    // and by cause.
    sunk: [[u64; 16]; 3],
    risen: [[u64; 16]; 3],
    // A hollow reached by the sea, and inland water cut from it, km².
    reached: u64,
    cut: u64,
    // Cells of crust followed for their motion, those that slid, those
    // that changed plate by cause, of them those then moving otherwise.
    moved: u64,
    slid: u64,
    slid_worst_km: i64,
    switched: [u64; 9],
    rifts: [u64; 5],
    rift_my: Vec<i64>,
    failed_my: Vec<i64>,
    rift_cells: Vec<i64>,
    unzip_my: Vec<i64>,
    sinuous: Vec<i64>,
    sinuous_first: Vec<i64>,
    collisions: [u64; 2],
    bow_first: Vec<i64>,
    in_belts: Vec<i64>,
    in_belts_first: Vec<i64>,
    belt_land: Vec<i64>,
    belt_wide: Vec<i64>,
    // The engine: each planet's first step with a mean speed of
    // `MOVING_MM`; at each quarter of the history, the mean speed and
    // the cells of trench and of ridge, added over the planets.
    moving: Vec<i64>,
    speed_at: [u64; 5],
    trench_at: [u64; 5],
    ridge_at: [u64; 5],
    trench_cells: u64,
    // Today's ocean floor: the share older than `OLD_FLOOR_MY`, ‰, and
    // the oldest, My, of each planet.
    old_floor: Vec<i64>,
    oldest_floor: Vec<i64>,
    // Collisions that lasted one step, and welds.
    brief: u64,
    welds: u64,
    // Today's land above 2,000 and 4,000 m, ‰ of the land, and the
    // highest point, m, of each planet.
    high: [Vec<i64>; 2],
    highest: Vec<i64>,
    // Cells of continental crust and those under water: at the start,
    // through the history, today.
    crust: [u64; 3],
    wet: [u64; 3],
    // Plates that could not be born for lack of a name.
    unnamed: u64,
    // Trenches born at a passive margin: how many, the step of each,
    // the floor that began to sink, km².
    born: u64,
    born_step: Vec<i64>,
    born_km2: u64,
    // Version 15. Counts added over the planets ([`STOPPED`]...), and
    // lists of a value a planet or an event ([`LASTED`]...).
    tally: [u64; 31],
    // Shelves built out, km2.
    built: u64,
    // What moves the sea, at the five quarters of the history, a value
    // a planet: how far the ocean floor has sunk below a ridge's crest
    // on average, m (0 to 4), and the ocean floor's share of the
    // sphere, per mille (5 to 9).
    causes: [Vec<i64>; 10],
    lists: [Vec<i64>; 28],
    // Section 13, compared with the real: each planet's rows ([`real`]).
    real: Vec<Vec<(&'static str, Vec<i64>)>>,
    // Section 14: the plates' lives and their edges' jumps.
    census: census::Census,
}

/// [`Count::tally`]: collisions their pile stopped, collisions still
/// going on today, troughs begun on a plate with little continent.
const STOPPED: usize = 0;
const GOING: usize = 1;
const ON_CRUMBS: usize = 2;
/// Collisions between two plates with a continent each (over
/// [`CRUMB_KM2`]): begun, of one step only, stopped by their pile.
const BIG: usize = 3;
const BIG_BRIEF: usize = 4;
const BIG_STOPPED: usize = 5;
/// Version 19. Collisions whose suture held their two plates together
/// against a pull (they are one plate); of those between two continents:
/// the same, those going on today, those ended otherwise (three: the
/// plates parted, their continents touch no more, a plate was taken or
/// cut), and of these the ones of one step only (the same three).
const HELD: usize = 22;
const BIG_HELD: usize = 23;
const BIG_GOING: usize = 24;
const BIG_OTHER: usize = 25;
const BIG_BRIEF_OTHER: usize = 28;
/// [`Count::lists`]: how long each collision lasted, My; the same for
/// those of more than a step; each planet's thickest pile, tenths of a
/// km; its continents today and the largest, k km2; the most continent
/// one of its stopped collisions made one plate of, k km2; how long ago
/// its oldest standing range was last squeezed, My; the pull at each
/// trough's start, per mille of what the crust there holds; today's
/// thickest crust, tenths of a km.
const LASTED: usize = 0;
const LASTED_LONG: usize = 1;
const PILE: usize = 2;
const CONTINENTS: usize = 3;
const LARGEST: usize = 4;
const WELDED: usize = 5;
const OLD_RANGE: usize = 6;
const PULL: usize = 7;
const THICKEST: usize = 8;
/// How long each collision between two continents lasted, My.
const LASTED_BIG: usize = 9;
/// Version 16, [`Count::lists`], a value a planet. The land, per mille
/// of the sphere: at the start, the mean of the steps, today, the least
/// and the most of its history. The sea's level, m above the datum: at
/// the five quarters of the history ([`SEA_Q`] and the four after), its
/// lowest and highest. Today's sediment on the continents' crust: the
/// median and the most of the cells that carry any, m, and their share,
/// per mille; the most on the ocean floor, m. The shelf's width today,
/// km. The water the map holds today, m over the whole sphere.
const LAND_START: usize = 10;
const LAND_MEAN: usize = 11;
const LAND_TODAY: usize = 12;
const LAND_LEAST: usize = 13;
const LAND_MOST: usize = 14;
const SEA_Q: usize = 15;
const SEA_LOW: usize = 20;
const SEA_HIGH: usize = 21;
const SILT_MEDIAN: usize = 22;
const SILT_MOST: usize = 23;
const SILT_SHARE: usize = 24;
const SILT_FLOOR: usize = 25;
const SHELF_KM: usize = 26;
const MAP_WATER: usize = 27;
/// [`Count::tally`], version 16. The sediment, km3: worn, laid on dry
/// land, on crust under the sea, on the ocean floor, waiting at the
/// end, floor become shelf; standing today on the floor and on the
/// continents. Cells of crust below the sea's level: reached by the sea
/// (at the start, through the history, today) and in closed basins (the
/// same three).
const WORN: usize = 6;
const ON_LAND: usize = 7;
const ON_SHELF: usize = 8;
const ON_FLOOR: usize = 9;
const WAITING: usize = 10;
const TO_SHELF: usize = 11;
const FLOOR_NOW: usize = 12;
const CRUST_NOW: usize = 13;
const REACHED: usize = 14;
const CLOSED: usize = 17;
/// Inland water linked to the ocean and closed basins today, km2.
const LINKED_NOW: usize = 20;
const HOLLOW_NOW: usize = 21;
/// A plate with less continent than this, km2, carries a crumb.
const CRUMB_KM2: i64 = 1_000_000;
/// A range still stands where the crust is thicker than this, tenths of
/// a km (10 km of root left: 1,500 m of height from it).
const RANGE_THICK: u16 = 450;

impl Count {
    /// Another planet's count added to this one.
    fn add(&mut self, o: Self) {
        fn sum<const N: usize>(a: &mut [u64; N], b: [u64; N]) {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
        }
        let Self {
            steps,
            planets,
            followed,
            far_followed,
            flips,
            far_flips,
            rigid,
            rigid_moved,
            rigid_off,
            plates_today,
            plates_through,
            lives,
            plates_start,
            hollows,
            hollow_km2,
            hollow_painted_sea_km2,
            linked_km2,
            sunk,
            risen,
            reached,
            cut,
            moved,
            slid,
            slid_worst_km,
            switched,
            rifts,
            rift_my,
            failed_my,
            rift_cells,
            unzip_my,
            sinuous,
            sinuous_first,
            collisions,
            bow_first,
            in_belts,
            in_belts_first,
            belt_land,
            belt_wide,
            moving,
            speed_at,
            trench_at,
            ridge_at,
            trench_cells,
            old_floor,
            oldest_floor,
            brief,
            welds,
            high: [high2, high4],
            highest,
            crust,
            wet,
            unnamed,
            born,
            tally,
            lists,
            real,
            born_step,
            born_km2,
            built,
            causes,
            census,
        } = o;
        self.census.add(&census);
        self.built += built;
        for (mine, theirs) in self.causes.iter_mut().zip(causes) {
            mine.extend(theirs);
        }
        self.steps += steps;
        self.planets += planets;
        self.followed += followed;
        self.far_followed += far_followed;
        sum(&mut self.flips, flips);
        sum(&mut self.far_flips, far_flips);
        for k in 0..3 {
            sum(&mut self.rigid[k], rigid[k]);
            sum(&mut self.sunk[k], sunk[k]);
            sum(&mut self.risen[k], risen[k]);
        }
        self.rigid_moved += rigid_moved;
        self.rigid_off = self.rigid_off.max(rigid_off);
        sum(&mut self.plates_today, plates_today);
        sum(&mut self.plates_through, plates_through);
        sum(&mut self.lives, lives);
        self.plates_start += plates_start;
        sum(&mut self.hollows, hollows);
        self.hollow_km2 += hollow_km2;
        self.hollow_painted_sea_km2 += hollow_painted_sea_km2;
        self.linked_km2 += linked_km2;
        self.reached += reached;
        self.cut += cut;
        self.moved += moved;
        self.slid += slid;
        self.slid_worst_km = self.slid_worst_km.max(slid_worst_km);
        sum(&mut self.switched, switched);
        sum(&mut self.rifts, rifts);
        self.rift_my.extend(rift_my);
        self.failed_my.extend(failed_my);
        self.rift_cells.extend(rift_cells);
        self.unzip_my.extend(unzip_my);
        self.sinuous.extend(sinuous);
        self.sinuous_first.extend(sinuous_first);
        sum(&mut self.collisions, collisions);
        self.bow_first.extend(bow_first);
        self.in_belts.extend(in_belts);
        self.in_belts_first.extend(in_belts_first);
        self.belt_land.extend(belt_land);
        self.belt_wide.extend(belt_wide);
        self.moving.extend(moving);
        sum(&mut self.speed_at, speed_at);
        sum(&mut self.trench_at, trench_at);
        sum(&mut self.ridge_at, ridge_at);
        self.trench_cells += trench_cells;
        self.old_floor.extend(old_floor);
        self.oldest_floor.extend(oldest_floor);
        self.brief += brief;
        self.welds += welds;
        self.high[0].extend(high2);
        self.high[1].extend(high4);
        self.highest.extend(highest);
        sum(&mut self.crust, crust);
        sum(&mut self.wet, wet);
        self.unnamed += unnamed;
        sum(&mut self.tally, tally);
        for (mine, theirs) in self.lists.iter_mut().zip(lists) {
            mine.extend(theirs);
        }
        self.real.extend(real);
        self.born += born;
        self.born_step.extend(born_step);
        self.born_km2 += born_km2;
    }
}

/// One planet, counted alone: the planets are made on several threads and
/// their counts added in the order of the seeds.
fn planet(seed: u64, settings: &Settings) -> (Count, [(i64, i64); 2], f64, Value) {
    let mut n = Count::default();
    let mut volume = (1000_i64, 1000_i64);
    let mut area = (1000_i64, 1000_i64);
    let clock = std::time::Instant::now();
    let world = Planet::with(seed, settings);
    let seconds = clock.elapsed().as_secs_f64();
    let h = &world.history;
    let sphere = &world.sphere;
    let links = &sphere.links;
    let last = h.last();
    n.planets += 1;
    n.plates_start += h.plates_at_start.1 as u64;
    let mut prev: Option<HashMap<u32, Seen>> = None;
    let mut volume0 = 0_i64;
    let mut volume_now = 0_i64;
    let mut sea_before = world.at_step(0).sea_rise_m;
    let mut moving: Option<i64> = None;
    let mut lands: Vec<i64> = Vec::new();
    let mut first_t = [usize::MAX; MAXP];
    let mut last_t = [0_usize; MAXP];
    for t in 0..=last {
        let now = world.at_step(t);
        let pieces = now.pieces();
        // The crust kept.
        let vol: i64 = pieces
            .iter()
            .flat_map(|p| &p.tiles)
            .map(|x| (i64::from(x.thick) * 100 + i64::from(x.silt)) * i64::from(x.area_km2))
            .sum();
        if t == 0 {
            volume0 = vol;
        }
        volume_now = vol;
        let share = vol * 1000 / volume0;
        volume = (volume.0.min(share), volume.1.max(share));
        let share = h.continental_km2[t] * 1000 / h.continental_km2[0];
        area = (area.0.min(share), area.1.max(share));
        // The plates.
        let mut km2 = [0_i64; MAXP];
        for c in 0..CELLS {
            km2[h.plate[t][c] as usize] += i64::from(sphere.area_km2[c]);
        }
        for p in 0..MAXP {
            if km2[p] == 0 {
                continue;
            }
            first_t[p] = first_t[p].min(t);
            last_t[p] = t;
            let class = PLATE_KM2.iter().filter(|&&k| km2[p] >= k).count();
            n.plates_through[class] += 1;
            if t == last {
                n.plates_today[class] += 1;
            }
        }
        // The engine: how fast the plates go, their trenches and ridges.
        let speed = (0..MAXP)
            .map(|p| km2[p] / 1000 * h.motion[t][p].speed_mm)
            .sum::<i64>()
            / (km2.iter().sum::<i64>() / 1000);
        if speed >= MOVING_MM && moving.is_none() {
            moving = Some(t as i64);
        }
        let trench = h.kind[t].iter().filter(|&&k| k == KIND_TRENCH).count() as u64;
        let ridge = h.kind[t].iter().filter(|&&k| k == KIND_RIDGE).count() as u64;
        n.trench_cells += trench;
        for k in 0..5 {
            if t == last * k / 4 {
                n.speed_at[k] += speed as u64;
                n.trench_at[k] += trench;
                n.ridge_at[k] += ridge;
            }
        }
        // The crust under water.
        let crust = (0..CELLS).filter(|&c| h.class[t][c] != OCEAN).count() as u64;
        let wet = (0..CELLS)
            .filter(|&c| h.class[t][c] != OCEAN && !now.dry(c))
            .count() as u64;
        let below = |basin: bool| {
            (0..CELLS)
                .filter(|&c| {
                    h.class[t][c] != OCEAN && now.elevation[c] <= 0 && now.basin[c] == basin
                })
                .count() as u64
        };
        for (k, counted) in [t == 0, true, t == last].into_iter().enumerate() {
            if counted {
                n.crust[k] += crust;
                n.wet[k] += wet;
                n.tally[REACHED + k] += below(false);
                n.tally[CLOSED + k] += below(true);
            }
        }
        // The land and the sea (version 16): the share of land is a
        // result, the sea's level follows the basins.
        let whole: i64 = sphere.area_km2.iter().map(|&a| i64::from(a)).sum();
        let land = now.lands.iter().map(|l| l.area_km2).sum::<i64>() * 1000 / whole;
        lands.push(land);
        let b = h.budget[t];
        for (k, v) in [b.worn, b.on_land, b.on_shelf, b.on_floor, 0, b.to_shelf]
            .into_iter()
            .enumerate()
        {
            n.tally[WORN + k] += (v / 1000) as u64;
        }
        for k in 0..5 {
            if t == last * k / 4 {
                n.lists[SEA_Q + k].push(now.sea);
                let (mut sunk, mut km2) = (0_i64, 0_i64);
                for c in (0..CELLS).filter(|&c| h.class[t][c] == OCEAN) {
                    let a = i64::from(sphere.area_km2[c]);
                    sunk += history::sinking(i64::from(h.age[t][c])) * a;
                    km2 += a;
                }
                n.causes[k].push(sunk / km2.max(1));
                n.causes[5 + k].push(km2 * 1000 / whole);
            }
        }
        if t == last {
            n.tally[WAITING] += (b.waiting / 1000) as u64;
            let mut silt: Vec<i64> = (0..CELLS)
                .filter(|&c| h.class[t][c] != OCEAN && h.silt_at[t][c] > 0)
                .map(|c| i64::from(h.silt_at[t][c]))
                .collect();
            silt.sort_unstable();
            n.lists[SILT_MEDIAN].push(silt.get(silt.len() / 2).copied().unwrap_or(0));
            n.lists[SILT_MOST].push(silt.last().copied().unwrap_or(0));
            n.lists[SILT_SHARE].push((silt.len() as u64 * 1000 / crust.max(1)) as i64);
            let mut on_floor = 0_i64;
            let mut most = 0_i64;
            for c in (0..CELLS).filter(|&c| h.class[t][c] == OCEAN) {
                let m = i64::from(h.silt_at[t][c]);
                on_floor += m * i64::from(sphere.area_km2[c]);
                most = most.max(m);
            }
            n.lists[SILT_FLOOR].push(most);
            n.tally[FLOOR_NOW] += (on_floor / 1000) as u64;
            n.tally[CRUST_NOW] += pieces
                .iter()
                .flat_map(|p| &p.tiles)
                .map(|x| u64::from(x.silt) * u64::from(x.area_km2) / 1000)
                .sum::<u64>();
            let held: i64 = (0..CELLS)
                .filter(|&c| now.elevation[c] < 0 && !now.basin[c])
                .map(|c| -i64::from(now.elevation[c]) * i64::from(sphere.area_km2[c]))
                .sum();
            n.lists[MAP_WATER].push(held / whole);
        }
        if t == last {
            // Today's ocean floor and today's relief.
            let floor: Vec<i64> = (0..CELLS)
                .filter(|&c| h.class[t][c] == OCEAN)
                .map(|c| i64::from(h.age[t][c]))
                .collect();
            let old = floor.iter().filter(|&&a| a > OLD_FLOOR_MY).count();
            n.old_floor.push((old * 1000 / floor.len().max(1)) as i64);
            n.oldest_floor
                .push(floor.iter().copied().max().unwrap_or(0));
            let land = now.elevation.iter().filter(|&&e| e > 0).count().max(1);
            for (k, m) in [2_000, 4_000].into_iter().enumerate() {
                let above = now.elevation.iter().filter(|&&e| e > m).count();
                n.high[k].push((above * 1000 / land) as i64);
            }
            n.highest
                .push(i64::from(now.elevation.iter().copied().max().unwrap_or(0)));
        }
        // The water on the continents: ground below the sea's level,
        // linked to the ocean (a path of such ground to the ocean's
        // floor) or not (a hollow).
        let low_cell: Vec<bool> = now.elevation.iter().map(|&e| e <= 0).collect();
        let floor: Vec<(usize, u32)> = (0..CELLS)
            .filter(|&c| h.class[t][c] == OCEAN)
            .map(|c| (c, 0))
            .collect();
        let (from_ocean, _) = sphere.spread(&floor, |_, _| true, 2_000);
        let mut water = vec![0_u8; CELLS];
        for c in 0..CELLS {
            if h.class[t][c] != OCEAN && low_cell[c] {
                water[c] = if now.basin[c] {
                    1
                } else if from_ocean[c] >= INLAND_KM {
                    2
                } else {
                    3
                };
            }
        }
        let mut size = vec![0_u8; CELLS];
        let mut done = vec![false; CELLS];
        for c0 in 0..CELLS {
            if water[c0] != 1 || done[c0] {
                continue;
            }
            let (mut stack, mut cells) = (vec![c0], Vec::new());
            done[c0] = true;
            while let Some(c) = stack.pop() {
                cells.push(c);
                for &(m, _) in &links[c] {
                    let m = m as usize;
                    if water[m] == 1 && !done[m] {
                        done[m] = true;
                        stack.push(m);
                    }
                }
            }
            let km2: i64 = cells.iter().map(|&c| i64::from(sphere.area_km2[c])).sum();
            let class = SIZES.iter().position(|s| km2 < s.1).expect("a size");
            n.hollows[class] += 1;
            n.hollow_km2 += km2 as u64;
            for c in cells {
                size[c] = class as u8;
            }
        }
        for c in 0..CELLS {
            if water[c] == 2 {
                n.linked_km2 += u64::from(sphere.area_km2[c]);
            }
            if t == last && (water[c] == 1 || water[c] == 2) {
                n.tally[if water[c] == 2 {
                    LINKED_NOW
                } else {
                    HOLLOW_NOW
                }] += u64::from(sphere.area_km2[c]);
            }
        }
        if t == last {
            // The shelf's width: from each dry cell of crust on the
            // sea's shore to the ocean's floor.
            let mut wide: Vec<i64> = (0..CELLS)
                .filter(|&c| {
                    h.class[t][c] != OCEAN
                        && now.dry(c)
                        && links[c].iter().any(|&(m, _)| !now.dry(m as usize))
                })
                .map(|c| i64::from(from_ocean[c].min(2_000)))
                .collect();
            wide.sort_unstable();
            n.lists[SHELF_KM].push(wide.get(wide.len() / 2).copied().unwrap_or(0));
        }
        // Every cell of crust, followed by its name in its piece.
        let d_sea = now.sea_rise_m - sea_before;
        sea_before = now.sea_rise_m;
        let mut drawn: HashMap<u32, usize> = HashMap::new();
        for c in 0..CELLS {
            if h.class[t][c] != OCEAN {
                drawn.insert(h.id_at[t][c], c);
            }
        }
        let mut seen: HashMap<u32, Seen> = HashMap::new();
        if prev.is_some() {
            n.steps += 1;
        }
        for (k, piece) in pieces.iter().enumerate() {
            for (i, x) in piece.tiles.iter().enumerate() {
                let pos = piece.place(sphere, i);
                let cell = sphere.cell_of(pos);
                let shown = drawn.get(&x.id).copied();
                let me = Seen {
                    dry: now.tile_dry(k, i),
                    low: !x.under && now.tile_height(x) <= 0,
                    far: now.near[cell].0 > FAR_KM,
                    under: x.under,
                    high: i64::from(x.high),
                    pile: (i64::from(x.thick) - 350).max(0) * history::ISOSTASY_M / 10,
                    lip: i64::from(x.margins & history::LIP != 0) * 350,
                    pos,
                    own: x.own,
                    water: shown.map_or(0, |c| water[c]),
                    size: shown.map_or(0, |c| size[c]),
                };
                seen.insert(x.id, me);
                let Some(was) = &prev else {
                    continue;
                };
                // Does it move with its plate?
                if let Some(b) = was.get(&x.id) {
                    n.moved += 1;
                    let with = |p: u8| {
                        let w = h.turned_at[t][p as usize];
                        km_between(history::carried(w, settings.step_my, b.pos), pos)
                    };
                    let off = with(b.own);
                    if x.switch != 0 || x.own != b.own {
                        n.switched[x.switch as usize] += 1;
                    } else if off > SLIDE_KM {
                        n.slid += 1;
                        n.slid_worst_km = n.slid_worst_km.max(off);
                    }
                }
                if x.under {
                    continue;
                }
                let (cause, b) = match was.get(&x.id) {
                    None => (14, None),
                    Some(b) if b.under => (13, None),
                    Some(b) => {
                        let known: i64 = x.why.iter().map(|&w| i64::from(w)).sum();
                        let dp = me.pile - b.pile;
                        let mut parts = vec![
                            (-d_sea, 0),
                            (dp, if dp > 0 { 9 } else { 10 }),
                            (me.lip - b.lip, 11),
                            (me.high - b.high - known, 12),
                        ];
                        parts.extend((0..8).map(|k| (i64::from(x.why[k]), k + 1)));
                        let sign = if me.low { -1 } else { 1 };
                        let &(_, cause) = parts
                            .iter()
                            .max_by_key(|p| (p.0 * sign, std::cmp::Reverse(p.1)))
                            .expect("parts");
                        (cause, Some(*b))
                    }
                };
                let (was_dry, was_low, far) =
                    b.map_or((false, true, me.far), |b| (b.dry, b.low, me.far && b.far));
                n.followed += 1;
                n.far_followed += u64::from(far);
                if me.dry != was_dry {
                    // Painted otherwise with no change of level: the
                    // hollow's link to the ocean.
                    let cause = if me.low == was_low && b.is_some() {
                        15
                    } else {
                        cause
                    };
                    n.flips[cause] += 1;
                    n.far_flips[cause] += u64::from(far);
                }
                let Some(b) = b else {
                    continue;
                };
                let km2 = u64::from(x.area_km2);
                let place = |w: u8, s: u8| match w {
                    1 => Some(usize::from(s >= 2)),
                    2 => Some(2),
                    _ => None,
                };
                if me.low && !b.low {
                    if let Some(k) = place(me.water, me.size) {
                        n.sunk[k][cause] += km2;
                    }
                } else if !me.low && b.low {
                    if let Some(k) = place(b.water, b.size) {
                        n.risen[k][cause] += km2;
                    }
                } else if me.low {
                    n.reached += km2 * u64::from(b.water == 1 && me.water >= 2);
                    n.cut += km2 * u64::from(b.water >= 2 && me.water == 1);
                }
            }
        }
        for c in 0..CELLS {
            if water[c] == 1 && seen.get(&h.id_at[t][c]).is_some_and(|x| !x.dry) {
                n.hollow_painted_sea_km2 += u64::from(sphere.area_km2[c]);
            }
        }
        prev = Some(seen);
    }
    for p in 0..MAXP {
        if first_t[p] != usize::MAX && last_t[p] < last {
            let life = last_t[p] - first_t[p] + 1;
            n.lives[[1, 3, 9].iter().filter(|&&k| life > k).count()] += 1;
        }
    }
    n.built += h.built_km2.iter().sum::<i64>() as u64;
    n.lists[LAND_START].push(lands[0]);
    n.lists[LAND_MEAN].push(lands.iter().sum::<i64>() / lands.len() as i64);
    n.lists[LAND_TODAY].push(lands[last]);
    n.lists[LAND_LEAST].push(lands.iter().copied().min().unwrap_or(0));
    n.lists[LAND_MOST].push(lands.iter().copied().max().unwrap_or(0));
    n.lists[SEA_LOW].push(h.sea_at.iter().map(|&v| i64::from(v)).min().unwrap_or(0));
    n.lists[SEA_HIGH].push(h.sea_at.iter().map(|&v| i64::from(v)).max().unwrap_or(0));
    // The rigid pieces.
    for (k, span) in [1_usize, 5, 20].into_iter().enumerate() {
        for t in 0..=last.saturating_sub(span) {
            for a in h.pieces_at[t].iter().filter(|a| a.tiles.len() >= 30) {
                let Some(b) = h.pieces_at[t + span].iter().find(|b| b.frame == a.frame) else {
                    continue;
                };
                n.rigid[k][0] += 1;
                let then: HashMap<u32, usize> =
                    a.tiles.iter().enumerate().map(|(i, x)| (x.id, i)).collect();
                let mut kept = 0;
                for (j, x) in b.tiles.iter().enumerate() {
                    let Some(&i) = then.get(&x.id) else {
                        continue;
                    };
                    kept += 1;
                    n.rigid_moved += u64::from(a.tiles[i].at != x.at);
                    let off = km_between(back(a, a.place(sphere, i)), back(b, b.place(sphere, j)));
                    n.rigid_off = n.rigid_off.max(off.unsigned_abs());
                }
                n.rigid[k][1] += u64::from(kept == a.tiles.len() && b.tiles.len() == kept);
            }
        }
    }
    // A planet that never moves counts as starting after its last step.
    n.moving.push(moving.unwrap_or(last as i64 + 1));
    n.unnamed += u64::from(h.unnamed);
    for (t, events) in h.journal.iter().enumerate() {
        for e in events.iter().filter(|e| e.what == What::BornOfTrench) {
            n.born += 1;
            n.born_step.push(t as i64);
            n.born_km2 += e.km2 as u64;
        }
    }
    rifts(&world, &mut n);
    let mut rows = real(&world, settings);
    rows.push((
        "each planet: seed; land today, per mille of the sphere; sea today, m; thickest crust, km; highest point, m; continental area and volume today, per mille of the start",
        vec![
            seed as i64,
            lands[last],
            i64::from(h.sea_at[last]),
            i64::from(h.thick_at[last].iter().copied().max().unwrap_or(0)) / 10,
            i64::from(world.elevation.iter().copied().max().unwrap_or(0)),
            h.continental_km2[last] * 1000 / h.continental_km2[0],
            volume_now * 1000 / volume0,
        ],
    ));
    n.real.push(rows);
    let mut card = card(&world);
    let (lives, events) = census::census(&world, settings.step_my);
    n.census = lives;
    card["the plates' births and deaths"] = Value::Array(events);
    (n, [volume, area], seconds, card)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let settings: Settings = arg("--settings").map_or_else(Settings::default, |path| {
        let text = std::fs::read_to_string(&path).expect("a settings file");
        ron::from_str(&text).expect("settings")
    });
    let seeds_arg = arg("--seeds").unwrap_or_else(|| "1-30".to_owned());
    let seeds: Vec<u64> = seeds_arg
        .split(',')
        .flat_map(|part| {
            let ends: Vec<u64> = part
                .split('-')
                .map(|s| s.parse().expect("a seed"))
                .collect();
            ends[0]..=ends[ends.len() - 1]
        })
        .collect();
    let version = arg("--version").unwrap_or_else(|| "work".to_owned());
    // `--shapes file.json`: only the shape of the plates' edges (the
    // study of 29 November), one planet at a time (each uses every core).
    if let Some(path) = arg("--shapes") {
        let width: usize = arg("--shape-width").map_or(8192, |w| w.parse().expect("a width"));
        let place = arg("--place").map(|p| {
            let v: Vec<f64> = p.split(':').map(|x| x.parse().expect("a number")).collect();
            (v[0] as u64, (v[1], v[2], v[3]))
        });
        let mut all = Map::new();
        if let Some(file) = arg("--earth") {
            all.insert("Terre".to_owned(), edge_shapes::earth(&file));
        }
        for &seed in &seeds {
            let here = place.filter(|p| p.0 == seed).map(|p| p.1);
            let (shapes, at) = edge_shapes::planet_shapes(seed, &settings, width, here);
            all.insert(format!("graine {seed}"), shapes);
            if let (Some(at), Some(out)) = (at, arg("--place-out")) {
                std::fs::write(out, serde_json::to_string(&at).expect("json")).expect("the place");
            }
            eprintln!("graine {seed} mesuree");
        }
        std::fs::write(
            path,
            serde_json::to_string_pretty(&Value::Object(all)).expect("json"),
        )
        .expect("the shapes");
        return;
    }
    // `--dynamics file.json`: the plates' dynamics (the audit of 29
    // November): the surface's budget, each plate's sides and forces
    // through its life. `--frames DIR`: the first seed's steps as flat
    // layers for `tools/dynamique.py`.
    if let Some(path) = arg("--dynamics") {
        let frames = arg("--frames");
        let all: Map<String, Value> = par::par_map(&seeds, par::threads(), |&seed| {
            let world = Planet::with(seed, &settings);
            let dir = frames.as_deref().filter(|_| seed == seeds[0]);
            (seed, dynamics::dynamics(&world, &settings, dir))
        })
        .into_iter()
        .map(|(seed, v)| (format!("graine {seed}"), v))
        .collect();
        std::fs::write(
            path,
            serde_json::to_string(&Value::Object(all)).expect("json"),
        )
        .expect("the dynamics");
        return;
    }
    let mut n = Count::default();
    let mut volume = (1000_i64, 1000_i64);
    let mut area = (1000_i64, 1000_i64);
    let mut seconds = Vec::new();
    let mut cards = Vec::new();
    for (one, [v, a], s, card) in
        par::par_map(&seeds, par::threads(), |&seed| planet(seed, &settings))
    {
        cards.push(card);
        n.add(one);
        volume = (volume.0.min(v.0), volume.1.max(v.1));
        area = (area.0.min(a.0), area.1.max(a.1));
        seconds.push(s);
    }
    let round = |x: f64| (x * 1000.0).round() / 1000.0;
    let pc = |a: u64, b: u64| round(100.0 * a as f64 / b.max(1) as f64);
    let per = |a: u64, b: u64| round(a as f64 / b.max(1) as f64);
    let named = |names: &[&str], values: Vec<Value>| -> Value {
        Value::Object(
            names
                .iter()
                .zip(values)
                .map(|(k, v)| ((*k).to_owned(), v))
                .collect::<Map<String, Value>>(),
        )
    };
    let all: u64 = n.flips.iter().sum();
    let far: u64 = n.far_flips.iter().sum();
    let by_cause = |v: &[u64; 16]| {
        let total: u64 = v.iter().sum();
        let mut out = Map::new();
        out.insert(
            "k km2 per step and planet".to_owned(),
            json!(per(total / 1000, n.steps)),
        );
        for k in 0..16 {
            if v[k] > 0 {
                out.insert(format!("% {}", CAUSES[k]), json!(pc(v[k], total)));
            }
        }
        Value::Object(out)
    };
    seconds.sort_by(f64::total_cmp);
    let spread = |v: &mut Vec<i64>| {
        v.sort_unstable();
        [
            v.first().copied().unwrap_or(0),
            v.get(v.len() / 2).copied().unwrap_or(0),
            v.last().copied().unwrap_or(0),
        ]
    };
    let switched: u64 = n.switched.iter().sum();
    let late = n.moving.iter().filter(|&&t| t >= LATE_STEP).count();
    let quarters = |v: &[u64; 5]| v.map(|x| per(x, n.planets));
    let table = json!({
        "version": version,
        "seeds": seeds_arg,
        "planets": n.planets,
        "steps per planet": settings.steps,
        "1 land/sea flips, % of crust cells per step": {
            "all": pc(all, n.followed),
            "far from the plates' edges (over 1000 km)": pc(far, n.far_followed),
            "share by cause, % of flips": named(&CAUSES, n.flips.iter().map(|&v| json!(pc(v, all))).collect()),
            "share by cause far from edges, % of flips there": named(&CAUSES, n.far_flips.iter().map(|&v| json!(pc(v, far))).collect()),
        },
        "2 rigid pieces (30 cells or more)": {
            "followed, and with no cell gained or lost, over 1 step": n.rigid[0],
            "over 5 steps": n.rigid[1],
            "over 20 steps": n.rigid[2],
            "kept cells that changed place in their piece (must be 0)": n.rigid_moved,
            "worst offset of a kept cell, km (must be 0)": n.rigid_off,
        },
        "3 plates": {
            "at the start, per planet": per(n.plates_start, n.planets),
            "today, per planet": named(&PLATE_NAMES, n.plates_today.iter().map(|&v| json!(per(v, n.planets))).collect()),
            "through the history, per step": named(&PLATE_NAMES, n.plates_through.iter().map(|&v| json!(per(v, n.steps + n.planets))).collect()),
            "ended, per planet, by life": named(
                &["1 step", "2-3 steps", "4-9 steps", "10 steps or more"],
                n.lives.iter().map(|&v| json!(per(v, n.planets))).collect(),
            ),
        },
        "4 continental crust kept, per mille of the start": {
            "area not under another piece, lowest and highest": [area.0, area.1],
            "volume, lowest and highest": [volume.0, volume.1],
        },
        "5 ground below the sea's level inside the continents": {
            "hollows with no path to the ocean, per step and planet": named(
                &SIZES.map(|s| s.0),
                n.hollows.iter().map(|&v| json!(per(v, n.steps + n.planets))).collect(),
            ),
            "hollows, k km2 per step": per(n.hollow_km2 / 1000, n.steps + n.planets),
            "of which the model paints as sea, %": pc(n.hollow_painted_sea_km2, n.hollow_km2),
            "inland water linked to the ocean (over 300 km from its floor), k km2 per step": per(n.linked_km2 / 1000, n.steps + n.planets),
            "ground gone below the sea's level, in a hollow under 200 k km2": by_cause(&n.sunk[0]),
            "ground gone below the sea's level, in a larger hollow": by_cause(&n.sunk[1]),
            "ground gone below the sea's level, in linked inland water": by_cause(&n.sunk[2]),
            "ground back above the sea's level, in a hollow under 200 k km2": by_cause(&n.risen[0]),
            "ground back above the sea's level, in a larger hollow": by_cause(&n.risen[1]),
            "ground back above the sea's level, in linked inland water": by_cause(&n.risen[2]),
            "hollow reached by the sea, k km2 per step and planet": per(n.reached / 1000, n.steps),
            "inland water cut from the sea, k km2 per step and planet": per(n.cut / 1000, n.steps),
        },
        "6 does a continent move with its plate": {
            "cells of crust that slid on their plate (over 2 km off its turn), % per step": pc(n.slid, n.moved),
            "worst slide, km": n.slid_worst_km,
            "cells of crust that changed plate, % per step": pc(switched, n.moved),
            "share by cause, % of changes": named(&SWITCHES, n.switched.iter().map(|&v| json!(pc(v, switched))).collect()),
        },
        "9 collisions of continents, per planet": {
            "begun": per(n.collisions[0], n.planets),
            "of which a front of 40 cells or more (about 3,700 km)": per(n.collisions[1], n.planets),
            "of which lasted one step only": per(n.brief, n.planets),
            "that welded their two plates": per(n.welds, n.planets),
            "ended because their pile stopped them (the two plates are one)": per(n.tally[STOPPED], n.planets),
            "still going on today": per(n.tally[GOING], n.planets),
            "between two plates with over 1 M km2 of continent each: begun, one step only, stopped by their pile": [
                per(n.tally[BIG], n.planets),
                per(n.tally[BIG_BRIEF], n.planets),
                per(n.tally[BIG_STOPPED], n.planets),
            ],
            "ended because their suture held against a pull (the two plates are one)": per(n.tally[HELD], n.planets),
            "between two plates with over 1 M km2 of continent each: made one plate by their suture, going on today": [
                per(n.tally[BIG_HELD], n.planets),
                per(n.tally[BIG_GOING], n.planets),
            ],
            "the same, ended otherwise: the plates parted along their front, their continents touch no more (one run under whole, or slid past), a plate taken by another or cut by a rift": [
                per(n.tally[BIG_OTHER], n.planets),
                per(n.tally[BIG_OTHER + 1], n.planets),
                per(n.tally[BIG_OTHER + 2], n.planets),
            ],
            "the same three, of those of one step only": [
                per(n.tally[BIG_BRIEF_OTHER], n.planets),
                per(n.tally[BIG_BRIEF_OTHER + 1], n.planets),
                per(n.tally[BIG_BRIEF_OTHER + 2], n.planets),
            ],
            "how long those last, My: least, median, most": spread(&mut n.lists[LASTED_BIG]),
            "how long a collision lasts, My: least, median, most": spread(&mut n.lists[LASTED]),
            "the same, of those of more than a step": spread(&mut n.lists[LASTED_LONG]),
            "the thickest crust a pile reached, km, each planet's: least, median, most": spread(&mut n.lists[PILE]).map(|v| v / 10),
            "the most continent a stopped collision made one plate of, M km2, each planet's: least, median, most": spread(&mut n.lists[WELDED]).map(|v| v / 1000),
            "continents today (bodies of continental crust over 1 M km2): least, median, most": spread(&mut n.lists[CONTINENTS]),
            "the largest continent today, M km2: least, median, most": spread(&mut n.lists[LARGEST]).map(|v| v / 1000),
        },
        "10 the engine": {
            "step at which the plates' mean speed (weighted by area) first reaches 10 mm a year: least, median, most": spread(&mut n.moving),
            "planets where that is step 16 or later": late,
            "mean speed, mm a year, at steps 0, 1/4, 1/2, 3/4 of the history and today: mean of the planets": quarters(&n.speed_at),
            "cells of trench (the side that sinks) at the same steps, per planet": quarters(&n.trench_at),
            "cells of ridge at the same steps, per planet": quarters(&n.ridge_at),
            "cells of trench per step, through the history": per(n.trench_cells, n.steps + n.planets),
            "today's ocean floor older than 200 My, per mille of the floor: least, median, most": spread(&mut n.old_floor),
            "today's oldest ocean floor, My: least, median, most": spread(&mut n.oldest_floor),
            "trenches born at a passive margin (its old floor gave way), per planet": per(n.born, n.planets),
            "the step a trench is born at: least, median, most": spread(&mut n.born_step),
            "floor that began to sink at those births, M km2 per planet": per(n.born_km2 / 1_000_000, n.planets),
            "plates not born for lack of a name (must be 0)": n.unnamed,
        },
        "11 relief and sea": {
            "today's land above 2,000 m, per mille of the land: least, median, most": spread(&mut n.high[0]),
            "today's land above 4,000 m, per mille of the land: least, median, most": spread(&mut n.high[1]),
            "today's highest point, m: least, median, most": spread(&mut n.highest),
            "today's thickest crust, km: least, median, most": spread(&mut n.lists[THICKEST]).map(|v| v / 10),
            "the oldest range still standing (crust thicker than 45 km today): My since it was last squeezed, 0 none: least, median, most": spread(&mut n.lists[OLD_RANGE]),
            "continental crust under water, % of its cells: at the start, through the history, today": [
                pc(n.wet[0], n.crust[0]),
                pc(n.wet[1], n.crust[1]),
                pc(n.wet[2], n.crust[2]),
            ],
        },
        "12 the sea and the sediment": {
            "the planet's water, m over the whole sphere (a setting)": settings.water_m,
            "the water the map holds today, m over the whole sphere (the trenches' deeps and the hotspots' chains are drawn, not counted): least, median, most": spread(&mut n.lists[MAP_WATER]),
            "land, per mille of the sphere, at the start: least, median, most": spread(&mut n.lists[LAND_START]),
            "land, the mean of a planet's steps: least, median, most": spread(&mut n.lists[LAND_MEAN]),
            "land today: least, median, most": spread(&mut n.lists[LAND_TODAY]),
            "the least land a planet had in its history: least, median, most": spread(&mut n.lists[LAND_LEAST]),
            "the most land a planet had in its history: least, median, most": spread(&mut n.lists[LAND_MOST]),
            "the sea's level, m above the datum, at steps 0, 1/4, 1/2, 3/4 of the history and today: each least, median, most": [
                spread(&mut n.lists[SEA_Q]),
                spread(&mut n.lists[SEA_Q + 1]),
                spread(&mut n.lists[SEA_Q + 2]),
                spread(&mut n.lists[SEA_Q + 3]),
                spread(&mut n.lists[SEA_Q + 4]),
            ],
            "what moves it. How far the ocean floor has sunk below a ridge's crest on average, m, at the same steps: each least, median, most": [
                spread(&mut n.causes[0]),
                spread(&mut n.causes[1]),
                spread(&mut n.causes[2]),
                spread(&mut n.causes[3]),
                spread(&mut n.causes[4]),
            ],
            "the ocean floor's share of the sphere, per mille, at the same steps: each least, median, most": [
                spread(&mut n.causes[5]),
                spread(&mut n.causes[6]),
                spread(&mut n.causes[7]),
                spread(&mut n.causes[8]),
                spread(&mut n.causes[9]),
            ],
            "a planet's lowest sea: least, median, most": spread(&mut n.lists[SEA_LOW]),
            "a planet's highest sea: least, median, most": spread(&mut n.lists[SEA_HIGH]),
            "crust below the sea's level and reached by the sea, % of the crust's cells: at the start, through the history, today": [
                pc(n.tally[REACHED], n.crust[0]),
                pc(n.tally[REACHED + 1], n.crust[1]),
                pc(n.tally[REACHED + 2], n.crust[2]),
            ],
            "crust below the sea's level in a closed basin (not sea), % of the crust's cells: the same three": [
                pc(n.tally[CLOSED], n.crust[0]),
                pc(n.tally[CLOSED + 1], n.crust[1]),
                pc(n.tally[CLOSED + 2], n.crust[2]),
            ],
            "today: inland water the sea reaches (over 300 km from the ocean's floor), k km2 per planet": per(n.tally[LINKED_NOW] / 1000, n.planets),
            "today: closed basins, k km2 per planet": per(n.tally[HOLLOW_NOW] / 1000, n.planets),
            "the shelf's width today, km (from a dry shore to the ocean's floor, each planet's median): least, median, most": spread(&mut n.lists[SHELF_KM]),
            "worn off the continents, k km3 per step and planet": per(n.tally[WORN] / 1000, n.steps),
            "laid on dry land (hollows, plains), % of the worn": pc(n.tally[ON_LAND], n.tally[WORN]),
            "laid on crust under the sea (shelves, inland seas), % of the worn": pc(n.tally[ON_SHELF], n.tally[WORN]),
            "laid on the ocean floor, % of the worn": pc(n.tally[ON_FLOOR], n.tally[WORN]),
            "laid or waiting to be laid, per mille of the worn (must be 1000)": per(
                1000 * (n.tally[ON_LAND] + n.tally[ON_SHELF] + n.tally[ON_FLOOR] + n.tally[WAITING]),
                n.tally[WORN],
            ),
            "of the sediment laid on the ocean floor: % still on it today, % become shelf (floor buried to the sea's level), the rest gone with the floor (sunk at a trench, or covered)": [
                pc(n.tally[FLOOR_NOW], n.tally[ON_FLOOR]),
                pc(n.tally[TO_SHELF], n.tally[ON_FLOOR]),
            ],
            "sediment on the continents today, k km3 per planet": per(n.tally[CRUST_NOW] / 1000, n.planets),
            "cells of crust that carry sediment today, per mille: least, median, most": spread(&mut n.lists[SILT_SHARE]),
            "its thickness there, m, each planet's median: least, median, most": spread(&mut n.lists[SILT_MEDIAN]),
            "the thickest sediment on a continent today, m: least, median, most": spread(&mut n.lists[SILT_MOST]),
            "the thickest sediment on the ocean floor today, m: least, median, most": spread(&mut n.lists[SILT_FLOOR]),
            "shelves built out, k km2 per planet": per(n.built / 1000, n.planets),
        },
        "7 rifts, per planet": {
            "started (a trough)": per(n.rifts[0], n.planets),
            "cut through (the crust gave way, the plate is two)": per(n.rifts[1], n.planets),
            "begun on a plate with under 1 M km2 of continent, % of the troughs": pc(n.tally[ON_CRUMBS], n.rifts[0]),
            "the pull at a trough's start, per mille of what its crust holds: least, median, most": spread(&mut n.lists[PULL]),
            "of which an open ocean (shores touch nowhere)": per(n.rifts[2], n.planets),
            "failed (abandoned trough)": per(n.rifts[3], n.planets),
            "still a trough at the end": per(n.rifts[4], n.planets),
            "from first trough to the cut, My: least, median, most": spread(&mut n.rift_my),
            "from first trough to abandon, My: least, median, most": spread(&mut n.failed_my),
            "trough's greatest length, cells of about 92 km: least, median, most": spread(&mut n.rift_cells),
            "from the cut to shores that touch nowhere, My: least, median, most": spread(&mut n.unzip_my),
            "sinuosity of the cut, per mille (length along the trough over the straight distance between its ends; troughs over 1000 km): least, median, most": spread(&mut n.sinuous),
            "sinuosity of the planet's first cut (the supercontinent's), per mille: least, median, most": spread(&mut n.sinuous_first),
            "how far the first cut strays from the straight line through its ends, at most, per mille of that line's length: least, median, most": spread(&mut n.bow_first),
            "share of the first cut's path that lies in a belt of the mosaic, per mille: least, median, most": spread(&mut n.in_belts_first),
            "share of every cut's path that lies in a belt, per mille: least, median, most": spread(&mut n.in_belts),
            "share of the supercontinent's crust that lies in a belt at the start, per mille (what a path blind to the crust would cross): least, median, most": spread(&mut n.belt_land),
            "belts' width at the start, km (each planet's median along the axes): least, median, most": spread(&mut n.belt_wide),
        },
        "13 compared with the real": real_table(&n.real),
        "14 the plates' lives and their edges' jumps, per planet": n.census.table(n.planets, CELL_KM),
        "8 seconds per planet": {
            "median": round(seconds[seconds.len() / 2]),
            "most": round(seconds[seconds.len() - 1]),
        },
    });
    let text = serde_json::to_string_pretty(&table).expect("a table");
    println!("{text}");
    if let Some(path) = arg("--out") {
        std::fs::write(&path, text + "\n").expect("the table written");
    }
    // `--per-seed file.json`: each planet's own figures, to choose seeds by.
    if let Some(path) = arg("--per-seed") {
        let text = serde_json::to_string_pretty(&cards).expect("the cards");
        std::fs::write(&path, text + "\n").expect("the cards written");
    }
}

/// One planet's own figures today (`--per-seed`): what a seed is chosen
/// by. Nothing of the table reads it.
fn card(world: &Planet) -> Value {
    let h = &world.history;
    let sphere = &world.sphere;
    let last = h.last();
    let whole: i64 = sphere.area_km2.iter().map(|&a| i64::from(a)).sum();
    let km2 = |c: usize| i64::from(sphere.area_km2[c]);
    let dry = |c: usize| world.elevation[c] > 0;
    let land: i64 = (0..CELLS).filter(|&c| dry(c)).map(km2).sum();
    let above = |m: i32| -> i64 {
        (0..CELLS)
            .filter(|&c| world.elevation[c] > m)
            .map(km2)
            .sum::<i64>()
            * 1000
            / land.max(1)
    };
    // The plates of today.
    let mut plates = [0_i64; MAXP];
    for c in 0..CELLS {
        plates[h.plate[last][c] as usize] += km2(c);
    }
    let mut plates: Vec<i64> = plates
        .iter()
        .filter(|&&a| a > 0)
        .map(|a| a / 1000)
        .collect();
    plates.sort_unstable_by(|a, b| b.cmp(a));
    // The bodies of continental crust, as the table counts them.
    let mut seen = vec![false; CELLS];
    let mut bodies: Vec<i64> = Vec::new();
    for c in 0..CELLS {
        if seen[c] || h.class[last][c] == OCEAN {
            continue;
        }
        let (mut area, mut todo) = (0_i64, vec![c]);
        seen[c] = true;
        while let Some(q) = todo.pop() {
            area += km2(q);
            for &(m, _) in &sphere.links[q] {
                let m = m as usize;
                if !seen[m] && h.class[last][m] != OCEAN {
                    seen[m] = true;
                    todo.push(m);
                }
            }
        }
        bodies.push(area / 1000);
    }
    bodies.sort_unstable_by(|a, b| b.cmp(a));
    // The land by latitude, six bands of 30 degrees from the north pole,
    // and each band's own share of land.
    let mut bands = [[0_i64; 2]; 6];
    for c in 0..CELLS {
        let band = ((900 - planet::latitude(sphere.centre[c])) / 300).clamp(0, 5) as usize;
        bands[band][0] += km2(c);
        bands[band][1] += if dry(c) { km2(c) } else { 0 };
    }
    // High ground near a boundary that closes today (a trench's two
    // sides, a collision), within 800 km.
    let closing: Vec<(usize, u32)> = (0..CELLS)
        .filter(|&c| {
            world.edge[c].is_some_and(|e| {
                matches!(
                    e.kind,
                    planet::Kind::Trench | planet::Kind::Arc | planet::Kind::Collision
                )
            })
        })
        .map(|c| (c, 0))
        .collect();
    let (far, _) = sphere.spread(&closing, |_, _| true, 800);
    let high: i64 = (0..CELLS)
        .filter(|&c| world.elevation[c] > 2_000)
        .map(km2)
        .sum();
    let high_near: i64 = (0..CELLS)
        .filter(|&c| world.elevation[c] > 2_000 && far[c] <= 800)
        .map(km2)
        .sum();
    let lands: Vec<Value> = world
        .lands
        .iter()
        .take(12)
        .map(|l| {
            json!([
                l.area_km2 / 1000,
                planet::latitude(l.centre) / 10,
                planet::longitude(l.centre) / 10,
                l.span_km
            ])
        })
        .collect();
    let count = |from: i64, to: i64| {
        world
            .lands
            .iter()
            .filter(|l| l.area_km2 >= from && l.area_km2 < to)
            .count()
    };
    json!({
        "seed": world.seed,
        "land, per mille of the sphere": land * 1000 / whole,
        "sea, m": world.sea,
        "highest point, m": world.elevation.iter().copied().max().unwrap_or(0),
        "land above 1,000 m, 2,000 m, 4,000 m, per mille of the land's area": [above(1_000), above(2_000), above(4_000)],
        "land above 2,000 m within 800 km of a trench or a collision of today, per mille of it": high_near * 1000 / high.max(1),
        "thickest crust, km": h.thick_at[last].iter().copied().max().unwrap_or(0) / 10,
        "plates, k km2, the largest first": plates,
        "bodies of continental crust over 1 M km2 (the table's continents)": bodies.iter().filter(|&&b| b >= CRUMB_KM2 / 1000).count(),
        "bodies of continental crust, k km2, the eight largest": bodies.iter().take(8).collect::<Vec<_>>(),
        "pieces of dry land: over 1 M km2; 100 k to 1 M km2; 10 k to 100 k km2": [count(1_000_000, i64::MAX), count(100_000, 1_000_000), count(10_000, 100_000)],
        "pieces of dry land, the twelve largest: k km2, latitude, longitude (degrees), span km": lands,
        "land by latitude, six bands of 30 degrees from the north pole: per mille of the land": bands.iter().map(|b| b[1] * 1000 / land.max(1)).collect::<Vec<_>>(),
        "the same bands: land, per mille of the band": bands.iter().map(|b| b[1] * 1000 / b[0].max(1)).collect::<Vec<_>>(),
        "closed basins (land below the sea's level), k km2": (0..CELLS).filter(|&c| world.basin[c]).map(km2).sum::<i64>() / 1000,
    })
}

/// Section 13: what a geologist would measure on the planet, to set
/// beside the Earth's figures. Each row is a name and a list of numbers;
/// the table gives, for each number, the mean of the planets, the least
/// and the most (a row named "each planet" is written planet by planet).
fn real(world: &Planet, settings: &Settings) -> Vec<(&'static str, Vec<i64>)> {
    let h = &world.history;
    let sphere = &world.sphere;
    let last = h.last();
    let km2 = |c: usize| i64::from(sphere.area_km2[c]);
    let whole: i64 = (0..CELLS).map(km2).sum();
    let mut rows: Vec<(&'static str, Vec<i64>)> = Vec::new();
    // The hypsometric curve: the share of the sphere at each height.
    let edges = [
        -6_000, -5_000, -4_000, -3_000, -2_000, -1_000, -200, 0, 500, 1_000, 2_000, 3_000, 4_000,
        5_000,
    ];
    let mut bins = vec![0_i64; edges.len() + 1];
    let (mut land_m, mut land_km2, mut deep_m, mut wet_km2) = (0_i64, 0_i64, 0_i64, 0_i64);
    let (mut floor_m, mut floor_km2) = (0_i64, 0_i64);
    let mut heights: Vec<i64> = Vec::new();
    for c in 0..CELLS {
        let e = i64::from(world.elevation[c]);
        // A hollow the sea does not reach is dry ground below the sea.
        bins[edges.iter().filter(|&&m| e > m).count()] += km2(c);
        if world.dry(c) {
            land_m += e * km2(c);
            land_km2 += km2(c);
            heights.push(e);
        } else {
            deep_m -= e * km2(c);
            wet_km2 += km2(c);
            if h.class[last][c] == OCEAN {
                floor_m -= e * km2(c);
                floor_km2 += km2(c);
            }
        }
    }
    heights.sort_unstable();
    rows.push((
        "hypsometry today, per mille of the sphere, by height m: under -6000, to -5000, -4000, -3000, -2000, -1000, -200, 0, 500, 1000, 2000, 3000, 4000, 5000, over 5000",
        bins.iter().map(|&b| b * 1000 / whole).collect(),
    ));
    rows.push((
        "land today: mean height, median height, m; the sea: mean depth of all of it, of the ocean floor only, m",
        vec![
            land_m / land_km2.max(1),
            heights.get(heights.len() / 2).copied().unwrap_or(0),
            deep_m / wet_km2.max(1),
            floor_m / floor_km2.max(1),
        ],
    ));
    // The ocean floor's age.
    let mut ages = [0_i64; 11];
    for c in (0..CELLS).filter(|&c| h.class[last][c] == OCEAN) {
        ages[(usize::from(h.age[last][c]) / 20).min(10)] += km2(c);
    }
    let floor: i64 = ages.iter().sum();
    rows.push((
        "ocean floor's age today, per mille of the floor, by 20 My: 0-20, ..., 180-200, over 200",
        ages.iter().map(|&a| a * 1000 / floor.max(1)).collect(),
    ));
    let mut mean_age = Vec::new();
    let mut made = Vec::new();
    let mut gone = Vec::new();
    for k in 0..5 {
        let t = last * k / 4;
        let (mut sum, mut all, mut new) = (0_i64, 0_i64, 0_i64);
        for c in (0..CELLS).filter(|&c| h.class[t][c] == OCEAN) {
            sum += i64::from(h.age[t][c]) * km2(c);
            all += km2(c);
            if i64::from(h.age[t][c]) < settings.step_my {
                new += km2(c);
            }
        }
        mean_age.push(sum / all.max(1));
        if t > 0 {
            let before: i64 = (0..CELLS)
                .filter(|&c| h.class[t - 1][c] == OCEAN)
                .map(km2)
                .sum();
            let years = settings.step_my * 1_000_000;
            made.push(new * 1000 / years);
            gone.push((new - (all - before)) * 1000 / years);
        }
    }
    rows.push((
        "ocean floor's mean age, My, at steps 0, 1/4, 1/2, 3/4 and today",
        mean_age,
    ));
    rows.push((
        "new ocean floor, thousandths of a km2 a year, in the step ending at 1/4, 1/2, 3/4 and today",
        made,
    ));
    rows.push((
        "ocean floor gone (sunk or covered), thousandths of a km2 a year, in the same steps",
        gone,
    ));
    // The boundaries, in cells of the grid (a cell is about 92 km wide;
    // a kind seen from both sides counts on both).
    for (name, t) in [
        (
            "boundary cells at the start: ridge, rift, transform, trench (the sinking side), continental arc, island arc, collision",
            0,
        ),
        ("boundary cells today: the same seven", last),
    ] {
        rows.push((
            name,
            (1..=7_u8)
                .map(|k| h.kind[t].iter().filter(|&&x| x == k).count() as i64)
                .collect(),
        ));
    }
    // The plates today: their sizes and their speeds.
    let mut area = [0_i64; MAXP];
    let mut cont = [0_i64; MAXP];
    let mut speed = [0_i64; MAXP];
    let mut trench = [0_i64; MAXP];
    for c in 0..CELLS {
        let p = h.plate[last][c] as usize;
        let (at, turn) = (sphere.centre[c], h.motion[last][p].omega);
        let moves = [
            turn[1] * at[2] - turn[2] * at[1],
            turn[2] * at[0] - turn[0] * at[2],
            turn[0] * at[1] - turn[1] * at[0],
        ]
        .map(|part| part / 1_000_000);
        area[p] += km2(c);
        cont[p] += if h.class[last][c] == OCEAN { 0 } else { km2(c) };
        speed[p] += dot(moves, moves).isqrt() * km2(c) / 1000;
        trench[p] += i64::from(h.kind[last][c] == KIND_TRENCH);
    }
    let mut plates: Vec<usize> = (0..MAXP).filter(|&p| area[p] > 0).collect();
    plates.sort_by_key(|&p| std::cmp::Reverse(area[p]));
    rows.push((
        "plates today, per mille of the sphere, the largest first (twelve of them)",
        (0..12)
            .map(|k| plates.get(k).map_or(0, |&p| area[p] * 1000 / whole))
            .collect(),
    ));
    let mean = |keep: &dyn Fn(usize) -> bool| -> i64 {
        let (mut v, mut a) = (0_i64, 0_i64);
        for &p in plates.iter().filter(|&&p| keep(p)) {
            v += speed[p];
            a += area[p];
        }
        if a > 0 { v * 1000 / a } else { -1 }
    };
    let each: Vec<i64> = plates
        .iter()
        .filter(|&&p| area[p] >= 2_000_000)
        .map(|&p| speed[p] / (area[p] / 1000).max(1))
        .collect();
    rows.push((
        "plates' speed today, mm a year (mean over a plate's area; -1 none): all; plates over half continent; under a tenth continent; plates with a trench of 20 cells or more; with none; the fastest and the slowest plate over 2 M km2",
        vec![
            mean(&|_| true),
            mean(&|p| 2 * cont[p] > area[p]),
            mean(&|p| 10 * cont[p] < area[p]),
            mean(&|p| trench[p] >= 20),
            mean(&|p| trench[p] == 0),
            each.iter().copied().max().unwrap_or(-1),
            each.iter().copied().min().unwrap_or(-1),
        ],
    ));
    // The ranges by age: crust with a root (5 km or more above a
    // continent's thickness), by how long ago it was last worked (a
    // collision's front or an active margin). Sums, so that the table's
    // means divide one by the other.
    let spans = [25_u16, 50, 100, 200];
    let mut ranges = vec![(0_i64, 0_i64, 0_i64, 0_i64); spans.len() + 1];
    for c in 0..CELLS {
        if h.class[last][c] == OCEAN || h.thick_at[last][c] < 400 {
            continue;
        }
        let k = spans
            .iter()
            .filter(|&&m| h.orogeny_at[last][c] >= m)
            .count();
        let e = i64::from(world.elevation[c]);
        let r = &mut ranges[k];
        r.0 += 1;
        r.1 += e;
        r.2 = r.2.max(e);
        r.3 += i64::from(h.thick_at[last][c]) / 10;
    }
    rows.push((
        "crust with a root (40 km or thicker) today, by My since it was last worked (under 25, 25-50, 50-100, 100-200, older or never): cells",
        ranges.iter().map(|r| r.0).collect(),
    ));
    rows.push((
        "the same: sum of the cells' heights above the sea, m (over the cells: the mean)",
        ranges.iter().map(|r| r.1).collect(),
    ));
    rows.push(("the same: highest, m", ranges.iter().map(|r| r.2).collect()));
    rows.push((
        "the same: sum of the cells' thickness, km",
        ranges.iter().map(|r| r.3).collect(),
    ));
    // The crust's thickness today.
    let cuts = [200_u16, 300, 340, 361, 450, 600];
    let mut thick = vec![0_i64; cuts.len() + 1];
    let mut crust = 0_i64;
    for x in world
        .pieces()
        .iter()
        .flat_map(|p| &p.tiles)
        .filter(|x| !x.under)
    {
        thick[cuts.iter().filter(|&&m| x.thick >= m).count()] += i64::from(x.area_km2);
        crust += i64::from(x.area_km2);
    }
    rows.push((
        "continental crust today by thickness, per mille of its area: under 20 km, 20-30, 30-34, 34-36, 36-45, 45-60, over 60",
        thick.iter().map(|&a| a * 1000 / crust.max(1)).collect(),
    ));
    // Island arcs: the crust born in each quarter of the history, and
    // the trench cells of ocean under ocean it was born along.
    let mut arcs = vec![0_i64; 4];
    let mut along = vec![0_i64; 4];
    for t in 1..=last {
        let q = ((t - 1) * 4 / last).min(3);
        arcs[q] += h.journal[t]
            .iter()
            .filter(|e| e.what == What::IslandsRisen)
            .map(|e| e.km2)
            .sum::<i64>()
            / 1000;
        along[q] += h.kind[t].iter().filter(|&&k| k == 6).count() as i64;
    }
    rows.push((
        "island arcs born, k km2, in each quarter of the history",
        arcs,
    ));
    rows.push((
        "cells riding over a sinking ocean floor (an island arc's edge), summed over the steps of each quarter",
        along,
    ));
    // Trenches born at a passive margin, and plates welded, by quarter.
    let by_quarter = |whats: &[What]| -> Vec<i64> {
        let mut n = vec![0_i64; 4];
        for t in 1..=last {
            n[((t - 1) * 4 / last).min(3)] += h.journal[t]
                .iter()
                .filter(|e| whats.contains(&e.what))
                .count() as i64;
        }
        n
    };
    rows.push((
        "trenches born at a passive margin, in each quarter of the history",
        by_quarter(&[What::BornOfTrench]),
    ));
    rows.push((
        "plates made one by a stopped collision, in each quarter of the history",
        by_quarter(&[What::EndedWelded]),
    ));
    rows.push((
        "plates born of a rift, in each quarter of the history",
        by_quarter(&[What::BornOfRift]),
    ));
    rows.push((
        "plates born cut off from their plate, in each quarter of the history",
        by_quarter(&[What::BornCutOff]),
    ));
    rows.push((
        "plates ended otherwise (a crumb, enclosed, no cell left), in each quarter of the history",
        by_quarter(&[What::EndedCrumb, What::EndedEnclosed, What::EndedNoCell]),
    ));
    rows.push((
        "plates at steps 0, 1/4, 1/2, 3/4 and today",
        (0..5)
            .map(|k| {
                let mut seen = [false; MAXP];
                for &p in &h.plate[last * k / 4] {
                    seen[p as usize] = true;
                }
                seen.iter().filter(|&&x| x).count() as i64
            })
            .collect(),
    ));
    // Today's land that stands on a terrane's or an arc's crust.
    let dry = |keep: &dyn Fn(usize) -> bool| -> i64 {
        (0..CELLS)
            .filter(|&c| world.dry(c) && keep(c))
            .map(km2)
            .sum()
    };
    rows.push((
        "today's land on the crust of a terrane or an island arc, per mille of the land; today's arc and terrane crust that is dry, per mille of it",
        vec![
            dry(&|c| h.class[last][c] == history::TERRANE) * 1000 / dry(&|_| true).max(1),
            dry(&|c| h.class[last][c] == history::TERRANE) * 1000
                / (0..CELLS)
                    .filter(|&c| h.class[last][c] == history::TERRANE)
                    .map(km2)
                    .sum::<i64>()
                    .max(1),
        ],
    ));
    // What the wear takes: crust off the top (version 18: one ledger),
    // or sediment that lay there; what is neither would be height taken
    // with no crust (21.7 M km3 a planet in version 17).
    let worn: i64 = h.budget.iter().map(|b| b.worn).sum();
    let crust: i64 = h.budget.iter().map(|b| b.crust).sum();
    let again: i64 = worn - crust;
    let start: i64 = h.pieces_at[0]
        .iter()
        .flat_map(|p| &p.tiles)
        .map(|x| i64::from(x.thick) * 100 * i64::from(x.area_km2))
        .sum();
    rows.push((
        "sediment made in the history, k km3: in all; of which crust taken off the continents; of which sediment taken up again; the continents' crust at the start, k km3",
        vec![worn / 1_000_000, crust / 1_000_000, again / 1_000_000, start / 1_000_000],
    ));
    let years = (h.class.len() as i64 - 1).max(1) * world.settings.step_my;
    rows.push((
        "sediment made, thousandths of a km3 a year (the Earth: some 2,000 over 540 My, 5,000 to 7,000 today)",
        vec![worn / (years * 1_000_000)],
    ));
    // Version 20: where the wear takes, by the ground's height above
    // its base level.
    let bands = history::WEAR_BANDS.len() + 1;
    let steps = (h.budget.len() as i64 - 1).max(1);
    let band = |k: usize| -> (i64, i64) {
        h.budget.iter().fold((0, 0), |sum, b| {
            (sum.0 + b.bands[k].0, sum.1 + b.bands[k].1)
        })
    };
    rows.push((
        "dry crust by its height above its base level (under 500 m, 500-1,000, 1,000-2,000, 2,000-4,000, higher), k km2, mean of the steps",
        (0..bands).map(|k| band(k).0 / steps / 1000).collect(),
    ));
    rows.push((
        "rock the wear takes there, m a My (the Earth, whole catchments: shields 1 to 10, old ranges 5 to 30, the Alps 400, the Bolivian Andes 400 to 500, the whole Himalaya 1,000 to 1,300, Tibet's top 10 to 20)",
        (0..bands)
            .map(|k| band(k).1 / (band(k).0.max(1) * world.settings.step_my))
            .collect(),
    ));
    rows.push((
        "share of the sediment made there, per mille",
        (0..bands).map(|k| band(k).1 * 1000 / worn.max(1)).collect(),
    ));
    // Version 20: do continents that "touch no more" meet again?
    let big = |c: &history::Collision| c.km2.0.min(c.km2.1) >= CRUMB_KM2;
    let mut again = [0_i64; 3];
    let mut meetings: Vec<(u8, u8)> = Vec::new();
    for (k, c) in h.collisions.iter().enumerate() {
        if big(c) {
            meetings.push((c.a.min(c.b), c.a.max(c.b)));
        }
        if !big(c) || c.end != history::ENDED_APART {
            continue;
        }
        let next = h.collisions[k + 1..]
            .iter()
            .filter(|n| (n.a.min(n.b), n.a.max(n.b)) == (c.a.min(c.b), c.a.max(c.b)))
            .map(|n| i64::from(c.ended_my) - i64::from(n.from_my))
            .min();
        again[match next {
            Some(my) if my <= 10 => 0,
            Some(_) => 1,
            None => 2,
        }] += 1;
    }
    meetings.sort_unstable();
    meetings.dedup();
    rows.push((
        "collisions of two continents that ended because they touch no more, hundredths: the same two plates collide again within 10 My; later; never. Pairs of plates with over 1 M km2 of continent each that collided at all, hundredths",
        vec![again[0] * 100, again[1] * 100, again[2] * 100, meetings.len() as i64 * 100],
    ));
    // Version 20: the sutures under a pull, step by step.
    let pulled = |what: u8| h.sutures_pulled.iter().filter(move |p| p.what == what);
    rows.push((
        "sutures the forces pulled on, summed over the steps: held and made their two plates one; held where pulled while the front closed elsewhere; tore",
        [history::SUTURE_ONE, history::SUTURE_HINGE, history::SUTURE_TORN]
            .map(|what| pulled(what).count() as i64)
            .to_vec(),
    ));
    let middle = |of: &dyn Fn(&history::Pull) -> i64| {
        let mut all: Vec<i64> = pulled(history::SUTURE_TORN).map(of).collect();
        all.sort_unstable();
        all.get(all.len() / 2).copied().unwrap_or(0)
    };
    rows.push((
        "of those that tore, each planet's median: the tension to hold it, per mille of what it holds; its cells; what a cell of it holds, per mille of the strongest crust; the smaller plate's drag, cells of floor; how fast its fastest cell would open, mm a year",
        vec![
            middle(&|p| p.needs),
            middle(&|p| i64::from(p.cells)),
            middle(&|p| p.holds),
            middle(&|p| p.shared),
            middle(&|p| p.opens / 1000),
        ],
    ));
    rows.push((
        "of those that tore: with a smaller plate's drag under 500 cells of floor, 500 to 2,000, more; that would have held with crust ten times as strong",
        vec![
            pulled(history::SUTURE_TORN).filter(|p| p.shared < 500).count() as i64,
            pulled(history::SUTURE_TORN).filter(|p| (500..2_000).contains(&p.shared)).count() as i64,
            pulled(history::SUTURE_TORN).filter(|p| p.shared >= 2_000).count() as i64,
            pulled(history::SUTURE_TORN).filter(|p| p.needs < 10_000).count() as i64,
        ],
    ));
    // Version 19: the two ways a continent shortens.
    rows.push((
        "continental crust shortened in the history, k km2: run under at a collision or a docking; folded at a continent's edge above a trench",
        vec![
            h.shortened_km2.iter().sum::<i64>() / 1000,
            h.folded_km2.iter().sum::<i64>() / 1000,
        ],
    ));
    rows.extend(plate_edges(world));
    rows
}

/// A boundary cell's class for the rows of the plates' edges: 1 a
/// subduction (either side), 2 a collision, 3 a spreading (ridge or
/// rift), 4 a transform; 0 no boundary.
fn edge_class(kind: planet::Kind) -> u8 {
    use planet::Kind;
    match kind {
        Kind::Trench | Kind::Arc => 1,
        Kind::Collision => 2,
        Kind::Ridge | Kind::Rift => 3,
        Kind::Transform => 4,
    }
}

/// A cell's side, km (the grid's mean).
const CELL_KM: i64 = 92;
/// A transect across a trench, for the detail stage's rows: its step and
/// how far it looks on each side of the plates' line, km.
const TRANSECT_STEP_KM: i64 = 5;
const TRANSECT_KM: i64 = 300;
/// Land this near the drawn line, km, on both of its sides at once, is
/// land astride the trench.
const ASTRIDE_KM: i64 = 40;

/// How a kind changes along the plates' edges, for one reading of the
/// kinds (`class`, with each boundary cell's plate across in `other`):
/// the edges' length, the changes per 1,000 km (all, then by pair of
/// kinds), and the runs of one kind.
fn edge_runs(world: &Planet, class: &[u8], other: &[u8]) -> (Vec<i64>, Vec<i64>) {
    let sphere = &world.sphere;
    let plate = &world.plate;
    let same_side = |a: usize, b: usize| plate[a] == plate[b] && other[a] == other[b];
    // The runs of one kind and the chains (one plate against one other).
    let components = |by_class: bool| -> Vec<(u8, i64)> {
        let mut seen = vec![false; CELLS];
        let mut out = Vec::new();
        for c0 in 0..CELLS {
            if class[c0] == 0 || seen[c0] {
                continue;
            }
            seen[c0] = true;
            let (mut n, mut todo) = (0_i64, vec![c0]);
            while let Some(c) = todo.pop() {
                n += 1;
                for &(m, _) in &sphere.links[c] {
                    let m = m as usize;
                    if !seen[m]
                        && class[m] != 0
                        && same_side(c, m)
                        && (!by_class || class[m] == class[c])
                    {
                        seen[m] = true;
                        todo.push(m);
                    }
                }
            }
            out.push((class[c0], n * CELL_KM));
        }
        out
    };
    let runs = components(true);
    let chains = components(false);
    let cells = class.iter().filter(|&&k| k != 0).count() as i64;
    let length = cells * CELL_KM;
    let changes = (runs.len() - chains.len()) as i64;
    // The changes by pair of kinds, from the neighbours that differ.
    let mut pairs = [[0_i64; 5]; 5];
    let mut differ = 0_i64;
    for c in 0..CELLS {
        for &(m, _) in &sphere.links[c] {
            let m = m as usize;
            if m > c && class[c] != 0 && class[m] != 0 && same_side(c, m) && class[c] != class[m] {
                let (a, b) = (class[c].min(class[m]), class[c].max(class[m]));
                pairs[a as usize][b as usize] += 1;
                differ += 1;
            }
        }
    }
    let per = |n: i64| n * 1_000_000 / length.max(1);
    let of = |a: usize, b: usize| per(changes * pairs[a][b] / differ.max(1));
    let rate = vec![
        length / 1000,
        per(changes),
        of(1, 3),
        of(1, 4),
        of(3, 4),
        of(1, 2) + of(2, 3) + of(2, 4),
    ];
    let mut lengths = Vec::new();
    for k in [1_u8, 3, 4] {
        let mut v: Vec<i64> = runs.iter().filter(|r| r.0 == k).map(|r| r.1).collect();
        v.sort_unstable();
        // By length, not by count: the run a km of edge taken at random
        // lies in.
        let total: i64 = v.iter().sum();
        let at = |share: i64| {
            let mut acc = 0;
            v.iter()
                .find(|&&l| {
                    acc += l;
                    acc * 10 >= total * share
                })
                .copied()
                .unwrap_or(0)
        };
        lengths.extend([
            v.get(v.len() / 2).copied().unwrap_or(0),
            v.get(v.len() / 10).copied().unwrap_or(0),
            at(5),
        ]);
    }
    (rate, lengths)
}

/// Version 21's rows: how the kind of a boundary changes along a
/// plate's edge, and where the land stands beside a trench.
fn plate_edges(world: &Planet) -> Vec<(&'static str, Vec<i64>)> {
    let h = &world.history;
    let sphere = &world.sphere;
    let last = h.last();
    let plate = &world.plate;
    let mut rows: Vec<(&'static str, Vec<i64>)> = Vec::new();
    // The page's kinds: today's boundaries.
    let class: Vec<u8> = world
        .edge
        .iter()
        .map(|e| e.map_or(0, |e| edge_class(e.kind)))
        .collect();
    let other: Vec<u8> = world
        .edge
        .iter()
        .map(|e| e.map_or(0, |e| e.other))
        .collect();
    let (rate, lengths) = edge_runs(world, &class, &other);
    rows.push((
        "plate edges of today (the page's kinds), both sides counted: length, k km; changes of kind per 1,000 km, thousandths: all; subduction-spreading; subduction-transform; spreading-transform; collision-other",
        rate,
    ));
    rows.push((
        "runs of one kind along today's edges, km: subduction (median run, shortest tenth, the run of a km taken at random); the same for spreading; for transform",
        lengths,
    ));
    // The model's own kinds at its last step, the plate across read as
    // the model reads it (most of the foreign neighbours).
    let mut m_class = vec![0_u8; CELLS];
    let mut m_other = vec![0_u8; CELLS];
    for c in 0..CELLS {
        let k = h.kind[last][c];
        if k == 0 {
            continue;
        }
        let mut counts = [0_u8; MAXP];
        for &(n, _) in &sphere.links[c] {
            if plate[n as usize] != plate[c] {
                counts[plate[n as usize] as usize] += 1;
            }
        }
        let Some(best) = (0..MAXP)
            .filter(|&p| counts[p] > 0)
            .max_by_key(|&p| (counts[p], std::cmp::Reverse(p)))
        else {
            continue;
        };
        m_other[c] = best as u8;
        m_class[c] = match k - 1 {
            3..=5 => 1,
            6 => 2,
            0 | 1 => 3,
            _ => 4,
        };
    }
    let (rate, lengths) = edge_runs(world, &m_class, &m_other);
    rows.push((
        "plate edges in the model's own last step, the same counts: length, k km; changes of kind per 1,000 km, thousandths: all; subduction-spreading; subduction-transform; spreading-transform; collision-other",
        rate,
    ));
    rows.push((
        "runs of one kind along the model's edges, km: subduction (median run, shortest tenth, the run of a km taken at random); the same for spreading; for transform",
        lengths,
    ));
    // The land beside the trenches: in the cells, then in the detail
    // stage along a transect across the plates' line as it is drawn.
    let detail = planet::Detail::new(world);
    let (mut trench, mut wet_side, mut both_cells) = (0_i64, 0_i64, 0_i64);
    let (mut crossed, mut astride, mut sink_land, mut no_coast) = (0_i64, 0_i64, 0_i64, 0_i64);
    let mut coast: Vec<i64> = Vec::new();
    for c in 0..CELLS {
        let Some(e) = world.edge[c] else { continue };
        if e.kind != planet::Kind::Trench {
            continue;
        }
        trench += 1;
        let mine_dry = world.dry(c)
            || sphere.links[c]
                .iter()
                .any(|&(n, _)| plate[n as usize] == plate[c] && world.dry(n as usize));
        let theirs_dry = sphere.links[c]
            .iter()
            .any(|&(n, _)| plate[n as usize] == e.other && world.dry(n as usize));
        wet_side += i64::from(mine_dry);
        both_cells += i64::from(mine_dry && theirs_dry);
        // The transect: from the sinking side to the riding one.
        let steps = 2 * TRANSECT_KM / TRANSECT_STEP_KM;
        let from = planet::step(
            sphere.centre[c],
            e.normal.map(|v| -v),
            TRANSECT_KM - CELL_KM / 2,
        );
        let ground: Vec<planet::Ground> = (0..=steps)
            .map(|k| detail.at(planet::step(from, e.normal, k * TRANSECT_STEP_KM)))
            .collect();
        // The line: the last change from the sinking plate to the other
        // nearest the cell's own edge.
        let middle = steps / 2;
        let Some(line) = (1..=steps)
            .filter(|&k| {
                ground[k as usize - 1].plate == plate[c] && ground[k as usize].plate == e.other
            })
            .min_by_key(|&k| (k - middle).abs())
        else {
            continue;
        };
        crossed += 1;
        let near = ASTRIDE_KM / TRANSECT_STEP_KM;
        let land = |k: i64| (0..=steps).contains(&k) && ground[k as usize].land;
        let sink_near = (1..=near).any(|d| land(line - d));
        let ride_near = (0..near).any(|d| land(line + d));
        astride += i64::from(sink_near && ride_near);
        sink_land += i64::from((1..=line).any(|d| land(line - d)));
        match (0..=steps - line).find(|&d| land(line + d)) {
            Some(d) => coast.push(d * TRANSECT_STEP_KM),
            None => no_coast += 1,
        }
    }
    // The small plates, and the places where many plates meet.
    let mut area = [0_i64; MAXP];
    for c in 0..CELLS {
        area[plate[c] as usize] += i64::from(sphere.area_km2[c]);
    }
    let sized = |from: i64, to: i64| {
        area.iter()
            .filter(|&&a| a > 0 && a >= from && a < to)
            .count() as i64
    };
    rows.push((
        "plates of today: all; under 100 k km2; 100 to 300 k km2; 300 k to 1 M km2; the smallest, k km2",
        vec![
            sized(0, i64::MAX),
            sized(0, 100_000),
            sized(100_000, 300_000),
            sized(300_000, 1_000_000),
            area.iter().filter(|&&a| a > 0).min().copied().unwrap_or(0) / 1000,
        ],
    ));
    // A junction: the cells with so many plates within 150 km of them
    // (a circle of 300 km), counted as places (cells that touch are one).
    let reach = planet::cos(150 * planet::ONE / planet::RADIUS_KM);
    let mut plates_near = vec![0_u8; CELLS];
    for c in 0..CELLS {
        if world.edge[c].is_none() {
            continue;
        }
        let mut found: Vec<u8> = vec![plate[c]];
        for &(n, _) in &sphere.links[c] {
            for &(m, _) in sphere.links[n as usize]
                .iter()
                .chain(std::iter::once(&(n, 0)))
            {
                let m = m as usize;
                if dot(sphere.centre[c], sphere.centre[m]) >= reach && !found.contains(&plate[m]) {
                    found.push(plate[m]);
                }
            }
        }
        plates_near[c] = found.len() as u8;
    }
    let places = |of: &dyn Fn(u8) -> bool| -> i64 {
        let mut seen = vec![false; CELLS];
        let mut count = 0;
        for c0 in 0..CELLS {
            if seen[c0] || !of(plates_near[c0]) {
                continue;
            }
            count += 1;
            seen[c0] = true;
            let mut todo = vec![c0];
            while let Some(c) = todo.pop() {
                for &(m, _) in &sphere.links[c] {
                    let m = m as usize;
                    if !seen[m] && of(plates_near[m]) {
                        seen[m] = true;
                        todo.push(m);
                    }
                }
            }
        }
        count
    };
    rows.push((
        "junctions of today: places where three plates or more meet within a circle of 300 km; where four or more do",
        vec![places(&|n| n >= 3), places(&|n| n >= 4)],
    ));
    // A rift or a ridge on dry land: is its ground lower than its
    // sides, 200 km back on its own plate?
    let (mut parting, mut not_lower) = (0_i64, 0_i64);
    for c in 0..CELLS {
        let Some(e) = world.edge[c] else { continue };
        if !matches!(e.kind, planet::Kind::Rift | planet::Kind::Ridge) || !world.dry(c) {
            continue;
        }
        let side = sphere.cell_of(planet::step(sphere.centre[c], e.normal.map(|v| -v), 200));
        parting += 1;
        not_lower += i64::from(world.elevation[c] >= world.elevation[side]);
    }
    let per = |n: i64, of: i64| n * 1000 / of.max(1);
    rows.push((
        "rift and ridge cells of today on dry land: count; per mille whose ground is not lower than the ground 200 km back on their own plate",
        vec![parting, per(not_lower, parting)],
    ));
    rows.push((
        "trench cells of today: count; per mille with dry land in the cell or beside it on the sinking plate; with dry land on both plates within a cell",
        vec![trench, per(wet_side, trench), per(both_cells, trench)],
    ));
    coast.sort_unstable();
    let q = |share: usize| coast.get(coast.len() * share / 10).copied().unwrap_or(0);
    rows.push((
        "the detail stage across each trench cell (a transect of 300 km each side of the drawn line): per mille with land within 40 km on both sides of the line; with land anywhere on the sinking side; with no land on the riding side; from the line to the first land of the riding side, km: the nearest tenth, the median, the farthest tenth",
        vec![
            per(astride, crossed),
            per(sink_land, crossed),
            per(no_coast, crossed),
            q(1),
            q(5),
            q(9),
        ],
    ));
    rows
}

/// Section 13's table: each row's numbers as the mean of the planets,
/// the least and the most; a row named "each planet" planet by planet.
fn real_table(real: &[Vec<(&'static str, Vec<i64>)>]) -> Value {
    let mut out = Map::new();
    let Some(first) = real.first() else {
        return Value::Object(out);
    };
    for (k, (name, _)) in first.iter().enumerate() {
        let lists: Vec<&Vec<i64>> = real.iter().map(|rows| &rows[k].1).collect();
        if name.starts_with("each planet") {
            out.insert((*name).to_owned(), json!(lists));
            continue;
        }
        let at = |i: usize| lists.iter().map(move |l| l[i]);
        let n = lists.len() as i64;
        let width = lists[0].len();
        out.insert(
            (*name).to_owned(),
            json!({
                "mean": (0..width).map(|i| at(i).sum::<i64>() / n).collect::<Vec<_>>(),
                "least": (0..width).map(|i| at(i).min().unwrap_or(0)).collect::<Vec<_>>(),
                "most": (0..width).map(|i| at(i).max().unwrap_or(0)).collect::<Vec<_>>(),
            }),
        );
    }
    Value::Object(out)
}

/// The rifts of a planet: started, cut through (the crust gave way and
/// the plate was cut in two), open (an ocean: the two shores touch
/// nowhere), failed (abandoned troughs), still troughs at the end; and
/// how long from the first trough to the cut.
fn rifts(world: &Planet, n: &mut Count) {
    let never = history::NEVER;
    for c in &world.history.collisions {
        n.collisions[0] += 1;
        n.collisions[1] += u64::from(c.front_cells >= 40);
        n.brief += u64::from(c.steps <= 1);
        n.tally[STOPPED] += u64::from(c.stopped && !c.held);
        n.tally[HELD] += u64::from(c.held);
        n.tally[GOING] += u64::from(c.ended_my == never);
        let ended = if c.ended_my == never { 0 } else { c.ended_my };
        let lasted = i64::from(c.from_my) - i64::from(ended);
        n.lists[LASTED].push(lasted);
        if c.steps > 1 {
            n.lists[LASTED_LONG].push(lasted);
        }
        if c.km2.0.min(c.km2.1) >= CRUMB_KM2 {
            n.tally[BIG] += 1;
            n.tally[BIG_BRIEF] += u64::from(c.steps <= 1);
            n.tally[BIG_STOPPED] += u64::from(c.stopped && !c.held);
            n.tally[BIG_HELD] += u64::from(c.held);
            n.tally[BIG_GOING] += u64::from(c.ended_my == never);
            n.tally[BIG_OTHER] += u64::from(c.end == history::ENDED_PARTED);
            n.tally[BIG_OTHER + 1] += u64::from(c.end == history::ENDED_APART);
            n.tally[BIG_OTHER + 2] += u64::from(c.end == history::ENDED_TAKEN);
            if c.steps <= 1 {
                n.tally[BIG_BRIEF_OTHER] += u64::from(c.end == history::ENDED_PARTED);
                n.tally[BIG_BRIEF_OTHER + 1] += u64::from(c.end == history::ENDED_APART);
                n.tally[BIG_BRIEF_OTHER + 2] += u64::from(c.end == history::ENDED_TAKEN);
            }
            n.lists[LASTED_BIG].push(lasted);
        }
    }
    let h = &world.history;
    n.lists[PILE].push(
        h.collisions
            .iter()
            .map(|c| i64::from(c.thick))
            .max()
            .unwrap_or(0),
    );
    n.lists[WELDED].push(
        h.welds
            .iter()
            .map(|w| (w.kept_km2 + w.absorbed_km2) / 1000)
            .max()
            .unwrap_or(0),
    );
    n.welds += h.welds.len() as u64;
    // Today's continents: the bodies of continental crust, whatever
    // plates carry them; today's thickest crust and oldest range.
    let last = h.last();
    let sphere = &world.sphere;
    let mut seen = vec![false; CELLS];
    let mut bodies: Vec<i64> = Vec::new();
    for c in 0..CELLS {
        if seen[c] || h.class[last][c] == history::OCEAN {
            continue;
        }
        let (mut km2, mut todo) = (0_i64, vec![c]);
        seen[c] = true;
        while let Some(q) = todo.pop() {
            km2 += i64::from(sphere.area_km2[q]);
            for &(m, _) in &sphere.links[q] {
                let m = m as usize;
                if !seen[m] && h.class[last][m] != history::OCEAN {
                    seen[m] = true;
                    todo.push(m);
                }
            }
        }
        bodies.push(km2 / 1000);
    }
    n.lists[CONTINENTS].push(bodies.iter().filter(|&&b| b >= CRUMB_KM2 / 1000).count() as i64);
    n.lists[LARGEST].push(bodies.iter().copied().max().unwrap_or(0));
    let crust = || (0..CELLS).filter(|&c| h.class[last][c] != history::OCEAN);
    n.lists[THICKEST].push(
        crust()
            .map(|c| i64::from(h.thick_at[last][c]))
            .max()
            .unwrap_or(0),
    );
    n.lists[OLD_RANGE].push(
        crust()
            .filter(|&c| {
                h.thick_at[last][c] > RANGE_THICK
                    && usize::from(h.orogeny_my[c]) <= last * world.settings.step_my as usize
            })
            .map(|c| i64::from(h.orogeny_my[c]))
            .max()
            .unwrap_or(0),
    );
    for r in &world.history.rifts {
        n.rifts[0] += 1;
        n.tally[ON_CRUMBS] += u64::from(r.area_km2 < CRUMB_KM2);
        n.lists[PULL].push(i64::from(r.pull));
        n.rifts[1] += u64::from(r.cut_my != never);
        n.rifts[2] += u64::from(r.parted_my != never);
        n.rifts[3] += u64::from(r.aborted);
        n.rifts[4] += u64::from(!r.aborted && r.cut_my == never);
        if r.cut_my != never {
            n.rift_my.push(i64::from(r.my) - i64::from(r.cut_my));
        }
        if r.aborted {
            n.failed_my.push(i64::from(r.my) - i64::from(r.failed_my));
        }
        n.rift_cells.push(i64::from(r.cells));
        if r.parted_my != never {
            n.unzip_my
                .push(i64::from(r.cut_my) - i64::from(r.parted_my));
        }
        if r.straight_km >= 1000 {
            n.sinuous
                .push(i64::from(r.along_km) * 1000 / i64::from(r.straight_km));
            n.in_belts
                .push(i64::from(r.belt_cells) * 1000 / i64::from(r.cut_cells.max(1)));
        }
    }
    // The first cut of the planet (the supercontinent's): the earliest
    // trough over 1000 km that cut its plate.
    let first = world
        .history
        .rifts
        .iter()
        .filter(|r| r.cut_my != never && r.straight_km >= 1000)
        .max_by_key(|r| (r.cut_my, r.my));
    if let Some(r) = first {
        n.sinuous_first
            .push(i64::from(r.along_km) * 1000 / i64::from(r.straight_km));
        n.bow_first
            .push(i64::from(r.bow_km) * 1000 / i64::from(r.straight_km));
        n.in_belts_first
            .push(i64::from(r.belt_cells) * 1000 / i64::from(r.cut_cells.max(1)));
    }
    // The mosaic under the supercontinent at the start: the share of its
    // crust that lies in a belt, and the belts' widths.
    let m = &world.mosaic;
    let crust: Vec<usize> = (0..CELLS)
        .filter(|&c| world.history.class[0][c] == history::CONTINENT)
        .collect();
    let mut wide: Vec<i64> = crust
        .iter()
        .filter(|&&c| m.edge[c].is_some())
        .map(|&c| 2 * i64::from(m.half_km[c]))
        .collect();
    wide.sort_unstable();
    n.belt_land.push(
        i64::try_from(crust.iter().filter(|&&c| m.belt[c] > 0).count() * 1000 / crust.len().max(1))
            .unwrap_or(0),
    );
    if !wide.is_empty() {
        n.belt_wide.push(wide[wide.len() / 2]);
    }
}
