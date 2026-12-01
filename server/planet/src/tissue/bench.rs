//! The bench (step 0 of the hybrid planet's plan, 2 December 2026): the
//! `EARTH` line of the rigid model's probe (`history::rigid::probe`),
//! taught to read the tissue's cells and links instead of lines. Same
//! column names, so a tissue run lines up with the rigid model's runs;
//! the columns the tissue adds come after them. The rigid model's own
//! line goes with its lines at the plan's step 10, leaving this one.
//!
//! What a boundary is, read from the links (nothing is written): a link
//! that opens is ridge, one that slides is fault (the rigid model's
//! "front"), one that closes with a slab is trench, one that closes
//! without a slab is collision. A boundary's length is counted once per
//! crossing, however many side-by-side links it yields over: a run of
//! parallel yielding links across a row (or down a column) is one cell's
//! side of boundary, shared between its links' natures. On the square,
//! the slab hangs at the west edge, beyond the last link: the trench is
//! that edge, a cell's side per slab cell, and the links of the slab's
//! own cells are the trench's (counted apart, in no other nature).
//!
//! And the Earth it is set against ([`EARTH`]): each value with its
//! source, and whether it was read in the source on 2 December 2026 or
//! is given from memory.
//!
//! It reads and counts; it changes nothing.

use std::collections::HashSet;
use std::fmt::Write as _;

use super::{CELL_KM, DEFORMING_UM, Mode, Tissue, VS, isqrt2};

/// A link: east (true) or south of a cell, its cell.
pub type LinkId = (bool, usize);

/// A yielding link's nature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nature {
    /// It opens: a ridge (a rift, on a continent).
    Ridge,
    /// It slides: a transform fault.
    Fault,
    /// It closes with a slab, or it is a link of the slab's own cells.
    Trench,
    /// It closes without a slab.
    Collision,
}

/// A plate on the map: the cells joined by links that hold and are not
/// weak ([`Tissue::plates`]), of at least [`PLATE_CELLS`] cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plate {
    /// Its lowest cell (its name on the map).
    pub root: usize,
    /// Its cells.
    pub cells: usize,
    /// Its cells' mean velocity, µm a year.
    pub vx: i64,
    /// See [`Plate::vx`].
    pub vy: i64,
}

/// A cluster counts as a plate from this many cells (the tissue's
/// [`super::Log::plates`]).
pub const PLATE_CELLS: usize = 25;

/// What the bench reads at a time: the state at the end of a step (after
/// the flux and the healing; the tissue's [`super::Log`] counts its plates
/// before them).
#[derive(Debug, Clone, Default)]
pub struct Reading {
    /// The time, thousands of years.
    pub t_kyr: i64,
    /// Boundaries by nature, km: ridge, fault (`front`), trench,
    /// collision.
    pub ridge_km: i64,
    /// See [`Reading::ridge_km`].
    pub front_km: i64,
    /// See [`Reading::ridge_km`].
    pub trench_km: i64,
    /// See [`Reading::ridge_km`].
    pub collision_km: i64,
    /// Each yielding link and its nature, in the cells' order.
    pub links: Vec<(LinkId, Nature)>,
    /// Crossings of a boundary (runs of side-by-side yielding links), and
    /// their mean width ×100 and widest, links (the slab's own left out).
    pub crossings: usize,
    /// See [`Reading::crossings`].
    pub band_x100: i64,
    /// See [`Reading::crossings`].
    pub widest: usize,
    /// The plates, largest first; and all clusters, however small.
    pub plates: Vec<Plate>,
    /// See [`Reading::plates`].
    pub clusters: usize,
    /// The ground's speed in the mantle's frame, weighed by area: mean
    /// and root mean square; and the fastest cell; µm a year.
    pub speed: i64,
    /// See [`Reading::speed`].
    pub rms: i64,
    /// See [`Reading::speed`].
    pub top: i64,
    /// The boundaries' relative velocity, the velocity jump across their
    /// links weighed by length (Bird 2003's "mean velocity" of the
    /// boundaries), µm a year.
    pub slip: i64,
    /// Cells touching a yielding link, and cells whose velocity jumps
    /// past [`DEFORMING_UM`] across a link, ten-thousandths of the area.
    pub deform: i64,
    /// See [`Reading::deform`].
    pub fast: i64,
    /// Yielding links kept from the reading before (Jaccard), ‰; none at
    /// the first reading.
    pub flicker: Option<i64>,
    /// The ocean floor's mean age, My, and its share older than 180 My, ‰.
    pub floor_age: i64,
    /// See [`Reading::floor_age`].
    pub old180: i64,
    /// Continental and ocean crust, km³.
    pub land_km3: i64,
    /// See [`Reading::land_km3`].
    pub ocean_km3: i64,
    /// The continental cells' mean crust, tenths of a km.
    pub col_x10: i64,
    /// The ledgers, which must be zero: area (m²), ocean and continental
    /// crust (m³).
    pub area_err: i128,
    /// See [`Reading::area_err`].
    pub ocean_err: i128,
    /// See [`Reading::area_err`].
    pub cont_err: i128,
    /// Where a slab hangs and its hinge moves (the coupled slab, step 1):
    /// the hinges' mean velocity across the trench, µm a year (positive:
    /// the trench rolls back into the plate), its mean size, and the
    /// share of the subduction the sinking plate makes, ‰ (Schellart et
    /// al. 2008's Vsp / (Vsp + Vt)); none without hinges.
    pub hinge: Option<(i64, i64, i64)>,
}

/// The cells a slab hangs from on the square: the west column, while the
/// slab pulls.
pub fn slab_cells(t: &Tissue, pull: bool) -> Vec<bool> {
    let cols = t.setup.cols;
    (0..t.area.len()).map(|i| pull && i % cols == 0).collect()
}

/// Reads the tissue: its boundaries, plates, speeds, floor, crust and
/// ledgers. `slab` marks the cells a slab hangs from ([`slab_cells`]);
/// `before` is the reading before, for the flicker.
#[allow(
    clippy::too_many_lines,
    reason = "one pass per column of the line, read in order"
)]
pub fn read(t: &Tissue, slab: &[bool], before: Option<&Reading>) -> Reading {
    let (cols, rows) = (t.setup.cols, t.setup.rows);
    let n = cols * rows;
    let mut r = Reading {
        t_kyr: t.t_kyr,
        ..Reading::default()
    };
    let link = |east: bool, i: usize| -> (Mode, usize) {
        if east {
            (t.mode_x[i], i + 1)
        } else {
            (t.mode_y[i], t.south(i))
        }
    };
    let jump = |i: usize, j: usize| isqrt2(t.vx[j] - t.vx[i], t.vy[j] - t.vy[i]) / VS;
    // Each yielding link's nature; the cells they touch; the fast cells.
    let mut touched = vec![false; n];
    let mut fast = vec![false; n];
    for i in 0..n {
        for east in [true, false] {
            if east && i % cols + 1 == cols {
                continue;
            }
            let (mode, j) = link(east, i);
            if jump(i, j) > DEFORMING_UM {
                fast[i] = true;
                fast[j] = true;
            }
            if mode == Mode::Holds {
                continue;
            }
            touched[i] = true;
            touched[j] = true;
            let nature = if slab[i] || slab[j] {
                Nature::Trench
            } else {
                match mode {
                    Mode::Opens => Nature::Ridge,
                    Mode::Slides => Nature::Fault,
                    _ => Nature::Collision,
                }
            };
            r.links.push(((east, i), nature));
        }
    }
    let share = |k: usize| (k as i64) * 10_000 / (n.max(1) as i64);
    r.deform = share(touched.iter().filter(|&&b| b).count());
    r.fast = share(fast.iter().filter(|&&b| b).count());
    // The boundaries' length: each run of side-by-side yielding links
    // (east links along a row, south links down a column, wrapping) is
    // one cell's side of boundary, shared between its links' natures;
    // the slab's own links are the trench's, counted at the edge.
    let nature_of: std::collections::HashMap<LinkId, Nature> = r.links.iter().copied().collect();
    let counts = |l: &LinkId| nature_of.get(l).is_some_and(|&k| k != Nature::Trench);
    let mut km_m = [0_i64; 4];
    let (mut slip_m, mut len_m) = (0_i128, 0_i128);
    let mut runs: Vec<Vec<LinkId>> = Vec::new();
    for row in 0..rows {
        let mut run = Vec::new();
        for c in 0..cols {
            let l = (true, row * cols + c);
            if c + 1 < cols && counts(&l) {
                run.push(l);
            } else if !run.is_empty() {
                runs.push(std::mem::take(&mut run));
            }
        }
    }
    for c in 0..cols {
        let at = |row: usize| (false, row * cols + c);
        if (0..rows).all(|row| counts(&at(row))) {
            runs.push((0..rows).map(at).collect());
            continue;
        }
        let start = (0..rows).find(|&row| !counts(&at(row))).unwrap_or(0);
        let mut run = Vec::new();
        for k in 1..=rows {
            let l = at((start + k) % rows);
            if counts(&l) {
                run.push(l);
            } else if !run.is_empty() {
                runs.push(std::mem::take(&mut run));
            }
        }
    }
    let side_m = CELL_KM * 1000;
    for run in &runs {
        let each = side_m / run.len() as i64;
        let rest = side_m - each * run.len() as i64;
        for (m, &(east, i)) in run.iter().enumerate() {
            let each = if m == 0 { each + rest } else { each };
            let k = nature_of[&(east, i)] as usize;
            km_m[k] += each;
            let (_, j) = link(east, i);
            slip_m += i128::from(each) * i128::from(jump(i, j));
            len_m += i128::from(each);
        }
    }
    r.ridge_km = km_m[Nature::Ridge as usize] / 1000;
    r.front_km = km_m[Nature::Fault as usize] / 1000;
    r.collision_km = km_m[Nature::Collision as usize] / 1000;
    r.trench_km = slab.iter().filter(|&&s| s).count() as i64 * CELL_KM;
    r.slip = i64::try_from(slip_m / len_m.max(1)).unwrap_or(i64::MAX);
    r.crossings = runs.len();
    let in_runs: usize = runs.iter().map(Vec::len).sum();
    r.band_x100 = (in_runs * 100 / runs.len().max(1)) as i64;
    r.widest = runs.iter().map(Vec::len).max().unwrap_or(0);
    // Flicker: the yielding links kept from the reading before.
    r.flicker = before.map(|b| {
        let now: HashSet<LinkId> = r.links.iter().map(|l| l.0).collect();
        let was: HashSet<LinkId> = b.links.iter().map(|l| l.0).collect();
        let union = now.union(&was).count();
        (now.intersection(&was).count() * 1000)
            .checked_div(union)
            .map_or(1000, |k| k as i64)
    });
    // The plates and their velocities.
    let id = t.plates();
    let mut size = vec![0_usize; n];
    let mut sum = vec![(0_i64, 0_i64); n];
    for i in 0..n {
        size[id[i]] += 1;
        let (x, y) = t.velocity(i);
        sum[id[i]].0 += x;
        sum[id[i]].1 += y;
    }
    r.clusters = size.iter().filter(|&&s| s > 0).count();
    r.plates = (0..n)
        .filter(|&p| size[p] >= PLATE_CELLS)
        .map(|p| Plate {
            root: p,
            cells: size[p],
            vx: sum[p].0 / size[p] as i64,
            vy: sum[p].1 / size[p] as i64,
        })
        .collect();
    r.plates
        .sort_by_key(|p| (std::cmp::Reverse(p.cells), p.root));
    // The ground's speed, weighed by area.
    let (mut by_area, mut sq, mut area) = (0_i128, 0_i128, 0_i128);
    for i in 0..n {
        let (x, y) = t.velocity(i);
        let v = isqrt2(x, y);
        let a = i128::from(t.area[i]);
        by_area += i128::from(v) * a;
        sq += i128::from(v) * i128::from(v) * a;
        area += a;
        r.top = r.top.max(v);
    }
    let area = area.max(1);
    r.speed = i64::try_from(by_area / area).unwrap_or(i64::MAX);
    r.rms = i64::try_from((sq / area).cast_unsigned().isqrt()).unwrap_or(i64::MAX);
    // The ocean floor: its mean age and the share older than 180 My.
    let (mut age, mut ocean, mut old) = (0_i128, 0_i128, 0_i128);
    for i in (0..n).filter(|&i| !t.continental(i)) {
        let a = i128::from(t.area[i]);
        age += i128::from(t.age_my(i)) * a;
        ocean += a;
        if t.age_my(i) > 180 {
            old += a;
        }
    }
    r.floor_age = i64::try_from(age / ocean.max(1)).unwrap_or(0);
    r.old180 = i64::try_from(old * 1000 / ocean.max(1)).unwrap_or(0);
    // The crust, km³, and the ledgers.
    let total = |v: &[i64]| -> i128 { v.iter().map(|&a| i128::from(a)).sum() };
    r.land_km3 = i64::try_from(total(&t.cont) / 1_000_000_000).unwrap_or(i64::MAX);
    r.ocean_km3 = i64::try_from(total(&t.ocean) / 1_000_000_000).unwrap_or(i64::MAX);
    let (mut crust, mut land) = (0_i128, 0_i128);
    for i in (0..n).filter(|&i| t.continental(i)) {
        crust += i128::from(t.cont[i]);
        land += i128::from(t.area[i]);
    }
    r.col_x10 = i64::try_from(crust / 100 / land.max(1)).unwrap_or(0);
    let l = &t.ledger;
    r.area_err = total(&t.area) + l.area_out + l.area_short - l.area_new - l.area0;
    r.ocean_err = total(&t.ocean) + l.ocean_out - l.ocean_new - l.ocean0;
    r.cont_err = total(&t.cont) + l.cont_out - l.cont0;
    // The hinges: each slab row's, against its trench cell's plate.
    if t.setup.coupled && t.hinge.len() == rows {
        let (mut vt, mut abs, mut vsp, mut k) = (0_i64, 0_i64, 0_i64, 0_i64);
        for row in 0..rows {
            let i = row * cols;
            if slab[i] {
                let h = t.hinge[row][0];
                vt += h;
                abs += h.abs();
                vsp -= t.velocity(i).0;
                k += 1;
            }
        }
        if k > 0 {
            let share = (i128::from(vsp) * 1000 / i128::from(vsp + vt).max(1)) as i64;
            r.hinge = Some((vt / k, abs / k, share));
        }
    }
    r
}

/// µm a year as mm a year, one decimal.
fn mm(um: i64) -> String {
    let sign = if um < 0 { "-" } else { "" };
    let a = um.unsigned_abs();
    format!("{sign}{}.{}", a / 1000, a % 1000 / 100)
}

impl Reading {
    /// The plate a cell is on, if it is on one.
    pub fn plate_of(&self, root: usize) -> Option<&Plate> {
        self.plates.iter().find(|p| p.root == root)
    }

    /// The `EARTH` line: the rigid model's columns first, by the same
    /// names (speeds in mm a year, one decimal), then the tissue's.
    pub fn line(&self) -> String {
        let sizes = self
            .plates
            .iter()
            .map(|p| p.cells.to_string())
            .collect::<Vec<_>>()
            .join("/");
        let flicker = self
            .flicker
            .map_or_else(|| "-".to_string(), |f| f.to_string());
        format!(
            "EARTH my {} ridge-km {} trench-km {} front-km {} collision-km {} plates {} speed {} top {} floor-age {} old180 {} land-km3 {} col-km {}.{} empty 0 | rms {} slip {} deform {} fast {} crossings {} band {} widest {} flicker {} clusters {} sizes {} ocean-km3 {} area-err {} ocean-err {} cont-err {} vt {} vt-abs {} share {}",
            self.t_kyr / 1000,
            self.ridge_km,
            self.trench_km,
            self.front_km,
            self.collision_km,
            self.plates.len(),
            mm(self.speed),
            mm(self.top),
            self.floor_age,
            self.old180,
            self.land_km3,
            self.col_x10 / 10,
            self.col_x10 % 10,
            mm(self.rms),
            mm(self.slip),
            self.deform,
            self.fast,
            self.crossings,
            self.band_x100,
            self.widest,
            flicker,
            self.clusters,
            if sizes.is_empty() { "-" } else { &sizes },
            self.ocean_km3,
            self.area_err,
            self.ocean_err,
            self.cont_err,
            self.hinge.map_or_else(|| "-".to_string(), |h| mm(h.0)),
            self.hinge.map_or_else(|| "-".to_string(), |h| mm(h.1)),
            self.hinge
                .map_or_else(|| "-".to_string(), |h| h.2.to_string()),
        )
    }

    /// The table "Earth against the model": each reference beside what
    /// the reading gives for it ("-" where the model has no such thing
    /// yet).
    pub fn against_earth(&self) -> String {
        let all = self.ridge_km + self.front_km + self.trench_km + self.collision_km;
        let part = |km: i64| format!("{}‰", (km * 1000).checked_div(all).unwrap_or(0));
        let mut out = String::new();
        for e in &EARTH {
            let model = match e.column {
                "plates" => self.plates.len().to_string(),
                "boundary-km" => all.to_string(),
                "ridge-km" => self.ridge_km.to_string(),
                "trench-km" => self.trench_km.to_string(),
                "front-share" => part(self.front_km),
                "collision-share" => part(self.collision_km),
                "slip" => mm(self.slip),
                "rms" => mm(self.rms),
                "deform" => format!("{}‰", self.deform / 10),
                "floor-age" => self.floor_age.to_string(),
                "old180" => format!("{}‰", self.old180),
                "col-km" => format!("{}.{}", self.col_x10 / 10, self.col_x10 % 10),
                "trench-vt" => self.hinge.map_or_else(
                    || "-".to_string(),
                    |h| format!("{} (|Vt| {})", mm(h.0), mm(h.1)),
                ),
                "share" => self
                    .hinge
                    .map_or_else(|| "-".to_string(), |h| format!("{}‰", h.2)),
                _ => "-".to_string(),
            };
            let _ = writeln!(
                out,
                "{:<16} model {:>10}  Earth {}  ({}; {})",
                e.column,
                model,
                e.earth,
                e.source,
                if e.checked { "checked" } else { "from memory" }
            );
        }
        out
    }
}

/// A value of the Earth, its source, and whether it was read in the
/// source (2 December 2026) or is given from memory.
#[derive(Debug, Clone, Copy)]
pub struct Reference {
    /// The bench's column it is set against.
    pub column: &'static str,
    /// The value, as the source gives it.
    pub earth: &'static str,
    /// The source.
    pub source: &'static str,
    /// Read in the source (true), or from memory or from a work that
    /// cites it (false).
    pub checked: bool,
}

/// The Earth the model is set against, at every step of the plan.
pub const EARTH: [Reference; 16] = [
    Reference {
        column: "plates",
        earth: "52, of which 14 large",
        source: "Bird 2003, PB2002",
        checked: true,
    },
    Reference {
        column: "boundary-km",
        earth: "260,487 km",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "ridge-km",
        earth: "67,338 km of oceanic spreading ridge (25.8 %), and 27,472 km of continental rift",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "trench-km",
        earth: "51,310 km (Bird); 53,300 km, the sum of the widths of table 1 (Schellart)",
        source: "Bird 2003, table 3; Schellart et al. 2008, table 1",
        checked: true,
    },
    Reference {
        column: "front-share",
        earth: "28.4 % transform (oceanic 47,783 + continental 26,132 km)",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "collision-share",
        earth: "15.5 % convergent without subduction (continental 23,003 + oceanic 17,449 km)",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "slip",
        earth: "39.6 mm a year, the boundaries' mean relative velocity (not the plates' speed)",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "rms",
        earth: "43.9 mm a year, root mean square of the whole lithosphere, no-net-rotation frame",
        source: "Argus, Gordon and DeMets 2011, NNR-MORVEL56, table 1",
        checked: true,
    },
    Reference {
        column: "trench-vt",
        earth: "mean |Vt| 21 to 30 mm a year by frame (21 in the Indo-Atlantic hotspots); signed mean 13 to 15, retreating; fast retreat only under 1,500 km from a slab edge, always slow past 2,000 km",
        source: "Schellart et al. 2008, abstract and table 4",
        checked: true,
    },
    Reference {
        column: "share",
        earth: "75 to 100 % of the subduction made by the sinking plate in the centre of wide zones; ~0.8 overall",
        source: "Schellart et al. 2008, section 4.1.1; the overall 0.8 from the study of 1 December",
        checked: false,
    },
    Reference {
        column: "backarc-ext",
        earth: "extension 41 %, neutral 27 %, shortening 32 % (64, 43 and 51 of 158 transects)",
        source: "Heuret and Lallemand 2005, table 1, counted",
        checked: true,
    },
    Reference {
        column: "ba-ridge-km",
        earth: "~11,000 km of back-arc spreading centres",
        source: "Beaulieu et al. 2015, as cited by Baker et al. 2017",
        checked: false,
    },
    Reference {
        column: "floor-age",
        earth: "64.2 My",
        source: "Seton et al. 2020 (Müller et al. 2008 slightly younger)",
        checked: true,
    },
    Reference {
        column: "old180",
        earth: "almost none in place (the oldest Pacific floor, ~180 My; older only in the Mediterranean)",
        source: "textbook",
        checked: false,
    },
    Reference {
        column: "deform",
        earth: "~15 % of the surface in diffuse boundaries",
        source: "Gordon 1998, abstract",
        checked: true,
    },
    Reference {
        column: "col-km",
        earth: "41.1 km, the continental crust's mean thickness weighed by area (39 unweighted); additions 1.65 km³ a year (arcs and hot spots; 20 to 40 km³ a km of arc a My)",
        source: "Christensen and Mooney 1995, abstract; Reymer and Schubert 1984, abstract",
        checked: true,
    },
];

#[cfg(test)]
mod tests {
    use super::super::hybrid::Hybrid;
    use super::super::{Drive, Setup};
    use super::*;
    use crate::Settings;

    fn sheet(cols: usize, rows: usize) -> Setup {
        Setup {
            cols,
            rows,
            continent: [cols * 2 / 3, cols, 0, rows / 2],
            mu_intact: 268,
            ..Setup::first_test()
        }
    }

    /// The bench gives back the tissue's own counts, step by step, on
    /// the whole tissue and on the hybrid: deforming and fast cells,
    /// plates and clusters, the widest band, the ledgers.
    #[test]
    fn the_bench_reads_what_the_tissue_counts() {
        let s = Settings::default();
        let mut t = Tissue::new(sheet(14, 10), &s);
        let mut h = Hybrid::new(Tissue::new(sheet(14, 10), &s), 3_000);
        let mut before: Option<Reading> = None;
        for k in 0..8 {
            let drive = Drive {
                pull: k < 6,
                angle_deg: if k < 3 { 0 } else { 45 },
            };
            let logs = [t.step(&s, drive, 1000), h.step(&s, drive, 1000).log];
            for (tissue, log) in [&t, &h.tissue].into_iter().zip(logs) {
                let n = (log.deforming * 10_000 / 140) as i64;
                let r = read(tissue, &slab_cells(tissue, drive.pull), before.as_ref());
                assert_eq!(r.deform, n, "deforming at step {k}");
                assert_eq!(r.fast, (log.fast * 10_000 / 140) as i64);
                // The map's plates at the end of the step (the log's are
                // counted before the flux and the healing).
                let mut size = vec![0; 140];
                for p in tissue.plates() {
                    size[p] += 1;
                }
                assert_eq!(r.clusters, size.iter().filter(|&&c| c > 0).count());
                assert_eq!(
                    r.plates.iter().map(|p| p.cells).sum::<usize>(),
                    size.iter().filter(|&&c| c >= PLATE_CELLS).sum::<usize>()
                );
                assert_eq!(
                    r.links.len(),
                    t_yielding(tissue),
                    "every yielding link has a nature"
                );
                assert_eq!(r.area_err, log.area_err);
                assert_eq!(r.ocean_err, log.ocean_err);
                assert_eq!(r.cont_err, log.cont_err);
                assert_eq!(r.area_err, 0);
                before = Some(r);
            }
        }
    }

    fn t_yielding(t: &Tissue) -> usize {
        let cols = t.setup.cols;
        (0..t.area.len())
            .map(|i| {
                usize::from(i % cols + 1 < cols && t.mode_x[i] != Mode::Holds)
                    + usize::from(t.mode_y[i] != Mode::Holds)
            })
            .sum()
    }

    /// A boundary is counted once per crossing, however wide its band:
    /// a straight band of opening links one, two or three links wide
    /// across every row is always a column's length of ridge.
    #[test]
    fn a_wide_band_is_counted_once() {
        let s = Settings::default();
        for width in 1..=3 {
            let mut t = Tissue::new(sheet(12, 10), &s);
            for row in 0..10 {
                for c in 4..4 + width {
                    t.mode_x[row * 12 + c] = Mode::Opens;
                }
            }
            let r = read(&t, &slab_cells(&t, false), None);
            assert_eq!(r.ridge_km, 10 * CELL_KM, "width {width}");
            assert_eq!(r.crossings, 10);
            assert_eq!(r.band_x100, width as i64 * 100);
            assert_eq!(r.front_km + r.collision_km + r.trench_km, 0);
            // The continent's crust (rows 0 to 4, columns 8 to 11).
            assert_eq!(r.col_x10, i64::from(crate::history::CONTINENT_THICK));
        }
    }

    /// The natures: opening, sliding and closing links, and the slab's
    /// own links counted at the trench; a run mixing natures shares its
    /// crossing between them.
    #[test]
    fn natures_and_the_trench() {
        let s = Settings::default();
        let mut t = Tissue::new(sheet(12, 10), &s);
        t.mode_x[0] = Mode::Opens; // the slab's own link, row 0
        t.mode_x[5] = Mode::Slides;
        t.mode_x[12 + 5] = Mode::Closes;
        t.mode_x[24 + 5] = Mode::Opens;
        t.mode_x[24 + 6] = Mode::Closes;
        let r = read(&t, &slab_cells(&t, true), None);
        assert_eq!(r.trench_km, 10 * CELL_KM);
        assert!(r.links.contains(&((true, 0), Nature::Trench)));
        assert_eq!(r.front_km, CELL_KM);
        assert_eq!(r.ridge_km, CELL_KM / 2);
        assert_eq!(r.collision_km, CELL_KM + CELL_KM / 2);
        assert_eq!(r.crossings, 3);
        // Without the slab, the same link is a ridge.
        let r = read(&t, &slab_cells(&t, false), None);
        assert_eq!(r.trench_km, 0);
        assert!(r.links.contains(&((true, 0), Nature::Ridge)));
    }

    /// Every reference names its source.
    #[test]
    fn every_earth_value_has_a_source() {
        for e in &EARTH {
            assert!(!e.source.is_empty() && !e.earth.is_empty(), "{}", e.column);
        }
        let r = Reading::default();
        assert_eq!(r.against_earth().lines().count(), EARTH.len());
        assert!(r.line().starts_with("EARTH my 0 ridge-km 0 trench-km 0"));
    }
}
