//! A map made from a recipe (D71, the project lead's map C′ of 6
//! December 2026, "le causse et le lac"): a content file
//! (`content/maps/<name>.ron`, read by the vivarium only, D27) shapes the
//! great features of a map, and the seed fills in the details, so one
//! recipe and one seed give one map and another seed a sister of the same
//! family.
//!
//! The recipe makes a [`Region`] (64 m a cell) instead of cutting one from
//! a continent; the window cuts and refines it at the metre as it does a
//! continent's region ([`Window::cut_by`]: of the continent the cut reads
//! the seed alone).
//!
//! **The relief is the recipe's choice; the water is read from it, never
//! drawn** (the project lead, 6 December 2026). The recipe says, in metres
//! from the map's north-west corner (y to the south):
//!
//! - **areas**, named: an ellipse, a polygon, or everywhere. Their borders
//!   wander by [`Ground::border_m`] either way with the seed, so a scarp's
//!   line, a basin's rim or a pays' limit is never the recipe's line;
//! - **the ground**: a level, a noise, and a rise away from the basins;
//!   **plateaus** at their own level (a step the ground's ceiling,
//!   [`region::MAX_RISE_PER_MILLE`], turns into a scarp: no cliff of rock
//!   yet); **hills**, smooth bumps; **basins**, hollows down to a floor;
//!   **valleys**, a floor falling along a line with its flank (a gorge
//!   where the flank is steep in a plateau);
//! - **inflows**: water coming onto the map at its edge, a discharge;
//! - **pays** (an area and its exact share of forest), **rocks** (the
//!   bedrock by area: the region's, not yet the map's geology, which still
//!   draws its own regions, D42), **starts** (a disc per tribe), **fords**
//!   (a point: the river's nearest point is its bar).
//!
//! **The laws of the waters**, the generator's (checked at the end,
//! [`Recipe::hydrology`]; a map breaking one is refused, with where):
//!
//! 1. Water flows downhill: a priority flood from the map's edges (the
//!    region's own) drains every cell to the edge; a basin fills to its
//!    spill and is a lake.
//! 2. A lake has one outlet: where its full basin overflows, then down
//!    the flood's way to the edge.
//! 3. An inflow's water runs down the same way: a river (a continent
//!    river's course, [`course::laid`]), ending at the shore of the lake
//!    it reaches, the lake's outlet leaving its shore, each carrying the
//!    water it gathers.
//! 4. Permeable ground (the karst plateau, chalk) drinks a brook: a
//!    brook's way down sinks there and runs on underground, and comes out
//!    as a spring where it leaves the permeable ground. A river fed from
//!    far keeps flowing across.
//! 5. A lake's marsh lies where water comes in: a course coming into
//!    still water slows and drops its silt, a delta of flats at the
//!    water's level, the larger the more water it brings, reeds on it
//!    (the map has no reed water yet: the shallows are drawn as the
//!    flats, waterlogged ground). Elsewhere a thin fringe, ground barely
//!    over the water; none at the lake's spill, which stays open. A river
//!    keeps its channel through its delta; a brook reaching a marsh ends
//!    in it; a marsh is never on a channel's bed and drains to its water.
//!    A spring on flat, tight ground soaks its surroundings into a small
//!    fen, as far as the ground stays flat.
//! 6. Every course ends in a lake, a marsh, another water, permeable
//!    ground, or off the map's edge, never in nothing.
//!
//! Everything is integer and keyed by the seed: the same recipe and seed
//! give the same region on every machine (D24).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::course::{self, Stem};
use super::region::{self, REGION_CELL_M, Water};
use super::relief::Routing;
use super::{Biome, Grid, Region, Window, isqrt};
use crate::r#gen::noise;
use crate::r#gen::scatter::{purpose, roll};
use crate::geology::Rock;

/// Region cells around the map on each side: the window's margin.
pub const MARGIN_CELLS: usize = 2;

/// A region cell, in metres.
const CELL: i64 = REGION_CELL_M;

/// How much a delta's flats swell over their least (cm).
const MARSH_SWELL_CM: i64 = 20;

/// A delta's flats lie at least this much over the lake's water (cm).
const MARSH_LEAST_CM: i64 = 10;

/// A valley floor rises this much a cell away from its line (cm): flat
/// to the eye, enough to drain to the line.
const FLOOR_RISE_CM: i64 = 30;

/// The alluvium along a lake: this many metres of its shore.
const SHORE_ALLUVIUM_M: i64 = 130;

/// The water a cell of the map gathers from the rain, in mL/s: some
/// 1,000 mm of rain a year, two fifths of it running off, over 64 × 64 m
/// (a placeholder, D30). Beside an inflow of several m³/s it is little.
const RUNOFF_ML_S: u64 = 52;

/// A delta reaches this many metres into the lake a root of the litres a
/// second its course brings: some 460 m for the gorge's 6 m³/s, a cell
/// for a brook.
const DELTA_M_PER_ROOT: i64 = 6;

/// A river's lane through its delta lies this much over the lake's water
/// (cm), under the flats beside it: its way to the open water.
const LANE_CM: i32 = 2;

/// A lake's spill stays open this far around (m): no delta, no reeds.
const SILL_OPEN_M: i64 = 130;

/// Reeds grow in still water shallower than this (cm): a sheet of water
/// no deeper is a marsh, not a lake.
const REED_CM: i32 = 150;

/// The marsh's fringe along a lake: ground at most this much over its
/// water (cm).
const FRINGE_CM: i32 = 30;

/// How far a ford of the recipe may lie from a river to be its bar (m).
const FORD_REACH_M: i64 = 200;

/// A spring's fen reaches this far at most (m), as far as the ground
/// stays flat.
const FEN_REACH_M: i64 = 180;

/// Flat ground, for a fen: no neighbour more than this many per mille
/// higher or lower (12 m a km).
const FEN_FLAT_PER_MILLE: i64 = 12;

/// A shape of the recipe, in metres from the map's north-west corner.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Shape {
    /// The whole map.
    Everywhere,
    /// An ellipse: its centre, its half-axes, and the turn of its first
    /// axis from the east, clockwise on the map (y to the south), degrees.
    Ellipse {
        /// Centre, east.
        x: i64,
        /// Centre, south.
        y: i64,
        /// Half-axis along the turned east.
        rx: i64,
        /// Half-axis across it.
        ry: i64,
        /// Degrees, clockwise.
        #[serde(default)]
        turn_deg: i64,
    },
    /// A polygon, its corners in order (closed by the last to the first).
    Polygon(Vec<(i64, i64)>),
}

/// The ground between the features.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Ground {
    /// Its level by the basins (m).
    pub level_m: i64,
    /// How far its noise swings either way (m).
    pub noise_m: i64,
    /// The noise's lattice (m): the size of its swells.
    pub lattice_m: i64,
    /// How fast it rises away from the nearest basin (m a km).
    #[serde(default)]
    pub rise_m_per_km: i64,
    /// How far the areas' borders wander either way (m).
    pub border_m: i64,
}

/// A plateau: an area standing at its own level.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Plateau {
    /// Its area's name.
    pub area: String,
    /// Its level (m).
    pub level_m: i64,
    /// Its noise's swing either way (m).
    pub noise_m: i64,
    /// Karst: permeable, the rain sinks, a brook's way down runs on
    /// underground.
    #[serde(default)]
    pub karst: bool,
}

/// A hill: a smooth bump.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Hill {
    /// Its top, east.
    pub x: i64,
    /// Its top, south.
    pub y: i64,
    /// Its foot's radius (m).
    pub radius_m: i64,
    /// Its height over the ground (m).
    pub height_m: i64,
}

/// A basin: a hollow of the ground down to a floor. The flood fills it
/// to its spill: a lake, if its rim holds 8 m of water over its floor.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Basin {
    /// Its area's name.
    pub area: String,
    /// Its floor (m).
    pub floor_m: i64,
}

/// A valley: a floor falling along a line, its flank beyond.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Valley {
    /// Its line, upstream first (m); the ends may lie off the map, in the
    /// region's margin.
    pub points: Vec<(i64, i64)>,
    /// Its floor's level at both ends (m).
    pub floor_levels_m: (i64, i64),
    /// Its floor's half-width beyond its line (m).
    pub floor_m: i64,
    /// Its flank beyond the floor, per mille (750 the steepest ground).
    pub flank_per_mille: i64,
}

/// Water coming onto the map at its edge.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Inflow {
    /// Where, east (m): on the map's edge, or within a cell of it.
    pub x: i64,
    /// Where, south (m).
    pub y: i64,
    /// How much (L/s).
    pub discharge_l_s: u64,
}

/// A pays: an area and how much of it is forest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Pays {
    /// Its name.
    pub name: String,
    /// Its area's name.
    pub area: String,
    /// Its share of forest, per mille.
    pub forest_per_mille: u32,
    /// The size of its woods' patches (m).
    pub woods_lattice_m: i64,
}

/// The bedrock of an area.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RockArea {
    /// The rock.
    pub rock: Rock,
    /// Its area's name.
    pub area: String,
}

/// Where a tribe starts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Start {
    /// Its name.
    pub name: String,
    /// Its centre, east.
    pub x: i64,
    /// Its centre, south.
    pub y: i64,
    /// Its radius (m).
    pub radius_m: i64,
}

/// A map's recipe (see the module).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Recipe {
    /// Its name.
    pub name: String,
    /// The map's side (m): whole region cells.
    pub side_m: u32,
    /// The named areas.
    pub areas: BTreeMap<String, Shape>,
    /// The ground.
    pub ground: Ground,
    /// The plateaus.
    #[serde(default)]
    pub plateaus: Vec<Plateau>,
    /// The hills.
    #[serde(default)]
    pub hills: Vec<Hill>,
    /// The basins.
    #[serde(default)]
    pub basins: Vec<Basin>,
    /// The valleys.
    #[serde(default)]
    pub valleys: Vec<Valley>,
    /// The inflows.
    #[serde(default)]
    pub inflows: Vec<Inflow>,
    /// The fords (m).
    #[serde(default)]
    pub fords: Vec<(i64, i64)>,
    /// The pays, the later over the earlier where they overlap.
    pub pays: Vec<Pays>,
    /// The bedrock where no area of `rocks` says.
    pub rock: Rock,
    /// The bedrock by area, the later over the earlier.
    #[serde(default)]
    pub rocks: Vec<RockArea>,
    /// The tribes' starts, the first the map's camp.
    pub starts: Vec<Start>,
    /// The file's fingerprint (FNV-1a of its text): what the land kept
    /// for a recipe's map is named by.
    #[serde(skip)]
    print: u64,
}

/// The ground the recipe shapes, before the waters.
struct Laid {
    grid: Grid,
    basin: Vec<Option<usize>>,
    plateau: Vec<Option<usize>>,
    height: Vec<i32>,
    rock: Vec<Rock>,
    wandered: Vec<(i64, i64)>,
}

/// The flood over a ground: its routing, its lakes, how many cells drain
/// through each.
struct Flood {
    routing: Routing,
    lake: Vec<bool>,
    area: Vec<u32>,
}

impl Recipe {
    /// The recipe of `text` (RON), checked.
    ///
    /// # Errors
    ///
    /// The text is not a recipe, or the recipe does not hold together
    /// ([`Recipe::check`]).
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut recipe: Recipe = ron::from_str(text).map_err(|e| e.to_string())?;
        recipe.check()?;
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in text.as_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        recipe.print = h;
        Ok(recipe)
    }

    /// Checks the recipe holds together: whole cells, areas named,
    /// valleys of two points, inflows at the edge, shares within a whole,
    /// a start.
    ///
    /// # Errors
    ///
    /// What is wrong, in words.
    pub fn check(&self) -> Result<(), String> {
        let side = i64::from(self.side_m);
        if side % CELL != 0 || side % i64::from(crate::map::CHUNK_SIZE) != 0 || side < 2 * CELL {
            return Err(format!(
                "side_m {side}: whole cells of {CELL} m, two at least"
            ));
        }
        if self.side_m > crate::map::MAX_SIDE {
            return Err(format!("side_m {side}: at most {}", crate::map::MAX_SIDE));
        }
        let named = |area: &str| {
            if self.areas.contains_key(area) {
                Ok(())
            } else {
                Err(format!("no area named {area}"))
            }
        };
        for p in &self.plateaus {
            named(&p.area)?;
        }
        for b in &self.basins {
            named(&b.area)?;
        }
        for p in &self.pays {
            named(&p.area)?;
            if p.forest_per_mille > 1000 || p.woods_lattice_m < CELL {
                return Err(format!(
                    "pays {}: forest within 1000, woods of a cell",
                    p.name
                ));
            }
        }
        for r in &self.rocks {
            named(&r.area)?;
        }
        for v in &self.valleys {
            if v.points.len() < 2 || v.floor_m < 0 || v.flank_per_mille <= 0 {
                return Err("a valley: two points, a floor and a flank".to_owned());
            }
        }
        for f in &self.inflows {
            let off = f.x.min(f.y).min(side - 1 - f.x).min(side - 1 - f.y);
            if off > CELL || f.discharge_l_s == 0 {
                return Err(format!(
                    "an inflow at ({}, {}): on the map's edge, with water",
                    f.x, f.y
                ));
            }
        }
        if self.ground.lattice_m < CELL || self.ground.border_m < 0 {
            return Err("the ground: a lattice of a cell at least, a border".to_owned());
        }
        if self.starts.is_empty() || self.pays.is_empty() {
            return Err("a start and a pays at least".to_owned());
        }
        Ok(())
    }

    /// The fingerprint of the recipe's text.
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        self.print
    }

    /// The map's side (m).
    #[must_use]
    pub fn side(&self) -> u32 {
        self.side_m
    }

    /// The region's cells a side: the map's and the margin.
    fn cells(&self) -> usize {
        usize::try_from(i64::from(self.side_m) / CELL).expect("small") + 2 * MARGIN_CELLS
    }

    /// The region cell under the map's tile `(x, y)`.
    #[must_use]
    pub fn cell_of(&self, x: u32, y: u32) -> usize {
        let at = |t: u32| usize::try_from(i64::from(t) / CELL).expect("small") + MARGIN_CELLS;
        at(y) * self.cells() + at(x)
    }

    /// The metres from the map's corner of region cell `i`'s centre.
    fn centre(grid: Grid, i: usize) -> (i64, i64) {
        let (x, y) = grid.xy(i);
        let m = i64::try_from(MARGIN_CELLS).expect("small");
        (
            (i64::from(x) - m) * CELL + CELL / 2,
            (i64::from(y) - m) * CELL + CELL / 2,
        )
    }

    /// The region cell `(x, y)` under the map's metre `p`, held inside
    /// the region.
    fn cell_at(grid: Grid, p: (i64, i64)) -> (i64, i64) {
        let margin = i64::try_from(MARGIN_CELLS).expect("small") * CELL;
        let last = i64::try_from(grid.side).expect("small") - 1;
        (
            (p.0 + margin).div_euclid(CELL).clamp(0, last),
            (p.1 + margin).div_euclid(CELL).clamp(0, last),
        )
    }

    /// A noise of the seed in -500..=500, of lattice `lattice` metres,
    /// read at metre `(x, y)`.
    fn wave(seed: u64, k: u64, lattice: i64, (x, y): (i64, i64)) -> i64 {
        let s = roll(seed, purpose::PLAN_RECIPE, &[k]);
        let cell = u32::try_from(lattice.max(2)).expect("small");
        let at = |v: i64| i32::try_from(v).expect("small");
        i64::from(noise(s, cell, at(x), at(y))) - 500
    }

    /// Two octaves of [`Recipe::wave`] swinging `swing` either way.
    fn swell(seed: u64, k: u64, lattice: i64, at: (i64, i64), swing: i64) -> i64 {
        (Self::wave(seed, k, lattice, at) * 2 + Self::wave(seed, k + 1, lattice / 3, at)) * swing
            / 1500
    }

    /// The point `(x, y)` moved by the wandering of the borders.
    fn wandered(&self, seed: u64, p: (i64, i64)) -> (i64, i64) {
        let b = self.ground.border_m;
        let lattice = (b * 6).max(CELL * 2);
        (
            p.0 + Self::swell(seed, 1, lattice, p, b),
            p.1 + Self::swell(seed, 3, lattice, p, b),
        )
    }

    /// Whether area `name` holds point `p`.
    fn holds(&self, name: &str, p: (i64, i64)) -> bool {
        match &self.areas[name] {
            Shape::Everywhere => true,
            Shape::Ellipse {
                x,
                y,
                rx,
                ry,
                turn_deg,
            } => {
                let (s, c) = sin_cos_per_mille(*turn_deg);
                let (dx, dy) = (p.0 - x, p.1 - y);
                // Into the ellipse's own frame: turned back.
                let u = i128::from(dx * c + dy * s);
                let v = i128::from(-dx * s + dy * c);
                let (rx, ry) = (i128::from(*rx) * 1000, i128::from(*ry) * 1000);
                u * u * ry * ry + v * v * rx * rx <= rx * rx * ry * ry
            }
            Shape::Polygon(corners) => {
                let mut inside = false;
                let n = corners.len();
                for k in 0..n {
                    let (a, b) = (corners[k], corners[(k + n - 1) % n]);
                    if (a.1 > p.1) != (b.1 > p.1) {
                        // The edge's x at the point's y, against the
                        // point's, without dividing.
                        let lhs = i128::from(p.0 - a.0) * i128::from(b.1 - a.1);
                        let rhs = i128::from(b.0 - a.0) * i128::from(p.1 - a.1);
                        if (b.1 - a.1 > 0) == (lhs < rhs) {
                            inside = !inside;
                        }
                    }
                }
                inside
            }
        }
    }

    /// The last of `items` whose area holds `p`.
    fn last_holding<T>(
        &self,
        items: &[T],
        area: impl Fn(&T) -> &str,
        p: (i64, i64),
    ) -> Option<usize> {
        items.iter().rposition(|t| self.holds(area(t), p))
    }

    /// The ground the recipe shapes: plateaus, basins, the ground, hills,
    /// then the valleys carved, then the ground's ceiling.
    fn lay(&self, seed: u64) -> Laid {
        let side = self.cells();
        let grid = Grid { side };
        let n = grid.len();
        let wandered: Vec<(i64, i64)> = (0..n)
            .map(|i| self.wandered(seed, Self::centre(grid, i)))
            .collect();
        let basin: Vec<Option<usize>> = wandered
            .iter()
            .map(|&p| self.last_holding(&self.basins, |b| &b.area, p))
            .collect();
        let plateau: Vec<Option<usize>> = (0..n)
            .map(|i| {
                basin[i]
                    .is_none()
                    .then(|| self.last_holding(&self.plateaus, |p| &p.area, wandered[i]))
                    .flatten()
            })
            .collect();
        let from_basin = nearest(grid, |i| basin[i].is_some()).0;
        let g = &self.ground;
        let mut height = vec![0_i32; n];
        for (i, h) in height.iter_mut().enumerate() {
            let at = Self::centre(grid, i);
            let mut cm = if let Some(b) = basin[i] {
                self.basins[b].floor_m * 100
            } else if let Some(p) = plateau[i] {
                let p = &self.plateaus[p];
                p.level_m * 100 + Self::swell(seed, 10, g.lattice_m, at, p.noise_m * 100)
            } else {
                g.level_m * 100
                    + Self::swell(seed, 14, g.lattice_m, at, g.noise_m * 100)
                    + if self.basins.is_empty() {
                        0
                    } else {
                        g.rise_m_per_km * from_basin[i] / 10
                    }
            };
            if basin[i].is_none() {
                for hill in &self.hills {
                    let d = distance((hill.x, hill.y), at);
                    if d < hill.radius_m {
                        cm += hill.height_m * 100 * smooth(1000 - d * 1000 / hill.radius_m) / 1000;
                    }
                }
            }
            *h = i32::try_from(cm.max(0)).expect("small");
        }
        self.carve_valleys(seed, grid, &basin, &mut height);
        region::limit_rise(grid, &mut height);
        let rock: Vec<Rock> = wandered
            .iter()
            .map(|&p| {
                self.last_holding(&self.rocks, |r| &r.area, p)
                    .map_or(self.rock, |k| self.rocks[k].rock)
            })
            .collect();
        Laid {
            grid,
            basin,
            plateau,
            height,
            rock,
            wandered,
        }
    }

    /// The valleys carved in the ground: along each line (meandered by the
    /// region's line, keyed by the seed), its floor falling evenly, the
    /// nearest point of any valley ruling a cell: the floor (its dips
    /// filled), then the flank up to the ground. A basin is left as it is.
    fn carve_valleys(&self, seed: u64, grid: Grid, basin: &[Option<usize>], height: &mut [i32]) {
        let n = grid.len();
        let s = i64::try_from(grid.side).expect("small");
        let top = i64::from(height.iter().copied().max().unwrap_or(0));
        let mut nearest_d2 = vec![i64::MAX; n];
        let mut cap = vec![i32::MAX; n];
        let mut floor = vec![i32::MIN; n];
        for v in &self.valleys {
            let points: Vec<(i64, i64)> =
                v.points.iter().map(|&p| Self::cell_at(grid, p)).collect();
            let mut path = vec![points[0]];
            for pair in points.windows(2) {
                path.extend(region::course(seed, pair[0], pair[1]).into_iter().skip(1));
            }
            let mut along = vec![0_i64];
            for pair in path.windows(2) {
                let last = along[along.len() - 1];
                along.push(last + distance(pair[0], pair[1]));
            }
            let length = along[along.len() - 1].max(1);
            let (high, low) = (v.floor_levels_m.0 * 100, v.floor_levels_m.1 * 100);
            let floor_cells = v.floor_m / CELL;
            let flank = v.flank_per_mille * CELL / 10;
            let on_floor = FLOOR_RISE_CM * floor_cells;
            for (&(px, py), &a) in path.iter().zip(&along) {
                let level = high - (high - low) * a / length;
                let climb = (top - level - on_floor).max(0);
                let reach = floor_cells + (climb + flank - 1) / flank + 1;
                for dy in -reach..=reach {
                    for dx in -reach..=reach {
                        let (lx, ly) = (px + dx, py + dy);
                        if lx < 0 || ly < 0 || lx >= s || ly >= s {
                            continue;
                        }
                        let j = usize::try_from(ly * s + lx).expect("inside");
                        let d2 = dx * dx + dy * dy;
                        if basin[j].is_some() || d2 >= nearest_d2[j] {
                            continue;
                        }
                        let d = i64::try_from(isqrt(u64::try_from(d2).expect("a square")))
                            .expect("small");
                        if d > reach {
                            continue;
                        }
                        nearest_d2[j] = d2;
                        let (c, f) = if d <= floor_cells {
                            (level + FLOOR_RISE_CM * d, level)
                        } else {
                            (
                                level + on_floor + flank * (d - floor_cells),
                                i64::from(i32::MIN),
                            )
                        };
                        cap[j] = i32::try_from(c).expect("small");
                        floor[j] = i32::try_from(f).expect("small");
                    }
                }
            }
        }
        for (i, h) in height.iter_mut().enumerate() {
            *h = (*h).clamp(floor[i], cap[i]);
        }
    }

    /// The flood over `height` from the region's edges (an inflow's cell
    /// excepted: water comes in there): its routing, its lakes (a sheet of
    /// water filling a basin 1.5 m deep or 8 m deep somewhere), the cells
    /// draining
    /// through each.
    fn flood(grid: Grid, height: &[i32], inlet: &[bool], basin: &[Option<usize>]) -> Flood {
        let n = grid.len();
        let last = i32::try_from(grid.side).expect("small") - 1;
        let outlet: Vec<bool> = (0..n)
            .map(|i| {
                let (x, y) = grid.xy(i);
                !inlet[i] && (x == 0 || y == 0 || x == last || y == last)
            })
            .collect();
        let mut routing = Routing::new(n);
        routing.route_from(grid, height, &outlet, &vec![false; n]);
        let mut area = vec![1_u32; n];
        for &k in routing.order.iter().rev() {
            let k = k as usize;
            let r = routing.receiver[k] as usize;
            if r != k {
                area[r] += area[k];
            }
        }
        // The water lying on the ground, each sheet joined side by side: a
        // lake where it fills a basin over the reeds' depth or lies 8 m
        // deep somewhere; shallower, reeds grow through it.
        let (_, sheets) = joined(grid, |i| routing.filled[i] > height[i]);
        let mut lake = vec![false; n];
        for sheet in sheets {
            if sheet.iter().any(|&j| {
                let deep = routing.filled[j] - height[j];
                (basin[j].is_some() && deep >= REED_CM) || deep >= region::LAKE_MIN_CM
            }) {
                for j in sheet {
                    lake[j] = true;
                }
            }
        }
        Flood {
            routing,
            lake,
            area,
        }
    }

    /// The deltas on `height`, raised there; which cells they cover.
    ///
    /// A flood of the ground finds where each course comes into still
    /// water (a lake): the inflows' water down its way, a brook where
    /// enough tight ground drains. At its mouth a fan of flats at the
    /// water's level (10 to 30 cm over it: reeds, the shallows and the
    /// silt) reaches out into the lake, [`DELTA_M_PER_ROOT`] metres a root
    /// of its litres a second, two thirds of it ahead of the mouth. None
    /// within [`SILL_OPEN_M`] of a lake's spill: the water runs out there.
    #[allow(
        clippy::too_many_arguments,
        reason = "the region's own pieces, handed down once"
    )]
    fn deltas(
        seed: u64,
        grid: Grid,
        height: &mut [i32],
        inlet: &[bool],
        inflows: &[(usize, u64)],
        basin: &[Option<usize>],
        permeable: &[bool],
    ) -> Vec<bool> {
        let n = grid.len();
        let flood = Self::flood(grid, height, inlet, basin);
        let receiver = |i: usize| flood.routing.receiver[i] as usize;
        // The water each cell carries (mL/s): its rain, and an inflow's
        // down its way.
        let mut carried: Vec<u64> = flood
            .area
            .iter()
            .map(|&a| u64::from(a) * RUNOFF_ML_S)
            .collect();
        let mut fed = vec![false; n];
        for &(start, water) in inflows {
            let mut at = start;
            for _ in 0..n {
                fed[at] = true;
                carried[at] += water;
                if receiver(at) == at {
                    break;
                }
                at = receiver(at);
            }
        }
        let spills: Vec<usize> = (0..n)
            .filter(|&i| flood.lake[i] && !flood.lake[receiver(i)])
            .map(receiver)
            .collect();
        let mut delta = vec![false; n];
        let mut lanes: Vec<(usize, i32)> = Vec::new();
        for j in 0..n {
            let mouth = receiver(j);
            if flood.lake[j] || mouth == j || !flood.lake[mouth] {
                continue;
            }
            let course = fed[j] || (flood.area[j] >= region::BROOK_CELLS && !permeable[j]);
            if !course {
                continue;
            }
            let litres = carried[j] / 1000;
            let reach = DELTA_M_PER_ROOT * i64::try_from(isqrt(litres)).expect("small");
            let level = flood.routing.filled[mouth];
            let (from, to) = (Self::centre(grid, j), Self::centre(grid, mouth));
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let along = distance((0, 0), (dx, dy)).max(1);
            let centre = (to.0 + dx * reach / 3 / along, to.1 + dy * reach / 3 / along);
            let radius = reach * 2 / 3;
            let r = i32::try_from(radius / CELL + 2).expect("small");
            let (cx, cy) = grid.xy(mouth);
            for oy in -r..=r {
                for ox in -r..=r {
                    let (x, y) = (cx + ox, cy + oy);
                    if !grid.inside(x, y) {
                        continue;
                    }
                    let k = grid.index(x, y);
                    let at = Self::centre(grid, k);
                    if !flood.lake[k]
                        || (k != mouth && distance(at, centre) > radius)
                        || spills
                            .iter()
                            .any(|&s| distance(Self::centre(grid, s), at) <= SILL_OPEN_M)
                    {
                        continue;
                    }
                    let swell = Self::swell(seed, 12, CELL * 4, at, MARSH_SWELL_CM / 2);
                    let flat = i64::from(level) + MARSH_LEAST_CM + MARSH_SWELL_CM / 2 + swell;
                    height[k] = height[k].max(i32::try_from(flat).expect("small"));
                    delta[k] = true;
                    // A river keeps its channel through its delta: a lane
                    // from its mouth to the open water, under the flats.
                    let tip = (to.0 + dx * reach / along, to.1 + dy * reach / along);
                    if fed[j] && to_segment(at, to, tip) <= CELL / 2 {
                        lanes.push((k, level + LANE_CM));
                    }
                }
            }
        }
        for (k, lane) in lanes {
            height[k] = lane;
            delta[k] = false;
        }
        delta
    }

    /// The recipe's region for `seed` (see the module), its waters
    /// checked ([`Recipe::hydrology`]).
    ///
    /// # Errors
    ///
    /// A law of the waters broken, in words, with where.
    #[allow(
        clippy::too_many_lines,
        reason = "one straight reading, top to bottom; splitting it would scatter the rule"
    )]
    pub fn region(&self, seed: u64) -> Result<Region, String> {
        let Laid {
            grid,
            basin,
            plateau,
            mut height,
            rock,
            wandered,
        } = self.lay(seed);
        let n = grid.len();
        let s = i64::try_from(grid.side).expect("small");
        let cell_mm = CELL * 1000;
        let index = |(x, y): (i64, i64)| usize::try_from(y * s + x).expect("inside");

        // The inflows' cells: at the region's edge, beside the map's.
        let last = s - 1;
        let inlets: Vec<usize> = self
            .inflows
            .iter()
            .map(|f| {
                let (mut x, mut y) = Self::cell_at(grid, (f.x, f.y));
                let side = i64::from(self.side_m);
                let off = [f.x, f.y, side - 1 - f.x, side - 1 - f.y];
                let edge = (0..4).min_by_key(|&k| off[k]).expect("four edges");
                match edge {
                    0 => x = 0,
                    1 => y = 0,
                    2 => x = last,
                    _ => y = last,
                }
                index((x, y))
            })
            .collect();
        let mut inlet = vec![false; n];
        for &i in &inlets {
            inlet[i] = true;
        }

        let karst = |i: usize| plateau[i].is_some_and(|p| self.plateaus[p].karst);
        let permeable: Vec<bool> = (0..n).map(|i| karst(i) || rock[i] == Rock::Chalk).collect();

        // The deltas, read from a flood of the ground as laid: where a
        // course comes into still water it slows and drops its silt, a fan
        // of flats at the water's level out into the lake from its mouth,
        // the wider the more water it brings. A lake's spill stays open.
        let inflows: Vec<(usize, u64)> = inlets
            .iter()
            .zip(&self.inflows)
            .map(|(&i, f)| (i, f.discharge_l_s * 1000))
            .collect();
        let delta = Self::deltas(
            seed,
            grid,
            &mut height,
            &inlet,
            &inflows,
            &basin,
            &permeable,
        );

        // The first flood: the lakes and the ways down.
        let first = Self::flood(grid, &height, &inlet, &basin);

        // The rivers: each inflow's water down the flood's way, a river
        // from the edge to the shore of the lake it reaches, then from the
        // lake's spill (its outlet) on, a reach ending where it meets a
        // river already laid.
        let mut on_river = vec![false; n];
        let mut reaches: Vec<(Vec<usize>, u64)> = Vec::new();
        for (f, &start) in self.inflows.iter().zip(&inlets) {
            let water = f.discharge_l_s * 1000;
            let mut reach: Vec<usize> = Vec::new();
            let mut at = start;
            let mut was_lake = false;
            loop {
                let lake = first.lake[at];
                if lake && !was_lake && !reach.is_empty() {
                    // Into a lake: the reach ends at its shore.
                    reach.push(at);
                    let end = at;
                    reaches.push((std::mem::take(&mut reach), water));
                    let _ = end;
                } else if !lake && was_lake {
                    // Out of it, by its spill: the outlet leaves its shore.
                    let shore = reach.pop().unwrap_or(at);
                    reach = vec![shore, at];
                } else if lake {
                    reach = vec![at];
                } else {
                    reach.push(at);
                }
                if on_river[at] && reach.len() > 1 {
                    break;
                }
                on_river[at] = !lake;
                let r = first.routing.receiver[at] as usize;
                if r == at {
                    break;
                }
                was_lake = lake;
                at = r;
            }
            if reach.len() >= 2 && !first.lake[reach[reach.len() - 1]] {
                let end = reach[reach.len() - 1];
                let gathered = water + u64::from(first.area[end]) * RUNOFF_ML_S;
                reaches.push((reach, gathered));
            }
        }
        let filled = &first.routing.filled;
        let ground_around = |p: (i64, i64)| -> Option<i64> {
            let (px, py) = (p.0.div_euclid(cell_mm), p.1.div_euclid(cell_mm));
            if px < 1 || py < 1 || px >= s - 1 || py >= s - 1 {
                return None;
            }
            let mut low = i64::MAX;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    low = low.min(i64::from(filled[index((px + dx, py + dy))]));
                }
            }
            Some(low)
        };
        let margin_mm = i64::try_from(MARGIN_CELLS).expect("small") * cell_mm;
        let stems: Vec<Stem> = reaches
            .iter()
            .enumerate()
            .map(|(k, (cells, water))| {
                let points: Vec<(i64, i64)> = cells
                    .iter()
                    .map(|&i| {
                        let (x, y) = grid.xy(i);
                        (i64::from(x), i64::from(y))
                    })
                    .collect();
                let fords: Vec<(i64, i64)> = self
                    .fords
                    .iter()
                    .filter(|&&p| {
                        cells
                            .iter()
                            .any(|&i| distance(Self::centre(grid, i), p) <= FORD_REACH_M)
                    })
                    .map(|&(x, y)| (x * 1000 + margin_mm, y * 1000 + margin_mm))
                    .collect();
                let levels = (
                    i64::from(filled[cells[0]]),
                    i64::from(filled[cells[cells.len() - 1]]),
                );
                let mut stem =
                    course::laid(seed, k, &points, levels, *water, &fords, &ground_around);
                // At the shore, neither short of it nor on inside: an outlet
                // from its last node in the lake, an inflow to its first.
                let wet = |node: &course::Node| {
                    first.lake[index((node.p.0.div_euclid(cell_mm), node.p.1.div_euclid(cell_mm)))]
                };
                if wet(&stem.nodes[0]) {
                    let out = stem.nodes.iter().position(|node| !wet(node)).unwrap_or(1);
                    stem.nodes.drain(..out - 1);
                }
                if let Some(into) = stem.nodes.iter().skip(1).position(wet) {
                    stem.nodes.truncate(into + 2);
                }
                stem
            })
            .collect();

        // Their channels cut in the ground (never in a lake), and where a
        // channel meets a lake, its sill at the lake's water, so the lake
        // keeps the level its rim gives it.
        let mut river = vec![false; n];
        let mut channel_by = vec![false; n];
        let mut bed = vec![i32::MAX; n];
        // Whose channel: an outlet's (from a lake), or a river's coming in.
        let mut outlet_bed = vec![false; n];
        let mut inflow_bed = vec![false; n];
        let lake_at =
            |p: (i64, i64)| first.lake[index((p.0.div_euclid(cell_mm), p.1.div_euclid(cell_mm)))];
        for stem in &stems {
            let from_lake = lake_at(stem.nodes[0].p);
            let into_lake = lake_at(stem.nodes[stem.nodes.len() - 1].p);
            let mut last_cell: Option<(i64, i64, i64)> = None;
            for node in &stem.nodes {
                let (px, py) = (node.p.0.div_euclid(cell_mm), node.p.1.div_euclid(cell_mm));
                // A cell once, at its lowest bed and widest channel.
                let key = (px, py, node.width);
                if last_cell.is_some_and(|l| (l.0, l.1) == (px, py) && l.2 >= node.width)
                    && bed[index((px, py))]
                        <= i32::try_from(node.level - node.depth).expect("small")
                {
                    continue;
                }
                last_cell = Some(key);
                let half_width = node.width / 2 / cell_mm;
                let r = half_width + 1;
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (lx, ly) = (px + dx, py + dy);
                        if lx < 0 || ly < 0 || lx >= s || ly >= s {
                            continue;
                        }
                        let j = index((lx, ly));
                        if first.lake[j] {
                            continue;
                        }
                        let d = i64::try_from(isqrt(
                            u64::try_from(dx * dx + dy * dy).expect("a square"),
                        ))
                        .expect("small");
                        channel_by[j] |= d <= r;
                        if d <= half_width {
                            river[j] = true;
                            outlet_bed[j] |= from_lake;
                            inflow_bed[j] |= into_lake;
                            bed[j] =
                                bed[j].min(i32::try_from(node.level - node.depth).expect("small"));
                        }
                    }
                }
            }
        }
        for i in 0..n {
            if !river[i] {
                continue;
            }
            height[i] = height[i].min(bed[i]);
            let (x, y) = grid.xy(i);
            let mut sill: Option<i32> = None;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if grid.inside(x + dx, y + dy) {
                        let j = grid.index(x + dx, y + dy);
                        if first.lake[j] {
                            sill = Some(sill.map_or(filled[j], |v| v.max(filled[j])));
                        }
                    }
                }
            }
            // A river coming into the lake meets it a centimetre over its
            // water, so the lake's one spill stays its outlet's sill.
            let into = usize::from(inflow_bed[i] && !outlet_bed[i]);
            if let Some(level) = sill {
                height[i] = height[i].max(level + i32::try_from(into).expect("0 or 1"));
            }
        }

        region::limit_rise(grid, &mut height);

        // A lake's rim stands over its water but at its one spill: the
        // first flood's, its outlet's sill where a river leaves it. Where
        // the rim lies flat at the water's level, its other cells are
        // raised a centimetre, so the water has one way out (the flood's
        // ties are no second outlet).
        let (lake_id, lakes) = joined(grid, |i| first.lake[i]);
        let mut spill = vec![usize::MAX; lakes.len()];
        for (id, cells) in lakes.iter().enumerate() {
            let level = filled[cells[0]];
            let outlet_sill = cells
                .iter()
                .flat_map(|&c| around(grid, c))
                .filter(|&k| !first.lake[k] && river[k] && height[k] <= level)
                .min();
            spill[id] = outlet_sill
                .or_else(|| {
                    cells
                        .iter()
                        .map(|&i| first.routing.receiver[i] as usize)
                        .filter(|&r| !first.lake[r])
                        .min()
                })
                .unwrap_or(usize::MAX);
        }
        for i in 0..n {
            if first.lake[i] {
                continue;
            }
            let (x, y) = grid.xy(i);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if !grid.inside(x + dx, y + dy) {
                        continue;
                    }
                    let j = grid.index(x + dx, y + dy);
                    if first.lake[j] && spill[lake_id[j]] != i {
                        height[i] = height[i].max(filled[j] + 1);
                    }
                }
            }
        }

        // The marshes: reeds on the deltas' flats, never on a channel's
        // bed; and a thin fringe, the ground by a lake barely over its
        // water, but at its spill, which stays open, and on permeable
        // ground, which drinks it.
        let mut marsh: Vec<bool> = (0..n)
            .map(|i| delta[i] && !first.lake[i] && !river[i])
            .collect();
        for i in 0..n {
            if first.lake[i] || river[i] || permeable[i] {
                continue;
            }
            let shore = around(grid, i).into_iter().find(|&j| first.lake[j]);
            if let Some(j) = shore {
                let open = spill[lake_id[j]];
                let by_spill = open != usize::MAX
                    && distance(Self::centre(grid, open), Self::centre(grid, i)) <= SILL_OPEN_M;
                marsh[i] |= !by_spill && height[i] <= filled[j] + FRINGE_CM;
            }
        }

        // The second flood, on the ground with its channels: the waters as
        // they lie.
        let last_flood = Self::flood(grid, &height, &inlet, &basin);
        let routing = &last_flood.routing;
        // A brook runs where enough ground drains, on tight ground and out
        // of the marsh; on permeable ground its water runs underground and
        // comes out where it leaves it. A brook reaching a marsh ends in
        // its first cell.
        let classify = |marsh: &[bool]| -> Vec<Water> {
            let mut water: Vec<Water> = (0..n)
                .map(|i| {
                    if last_flood.lake[i] {
                        Water::Lake
                    } else if river[i] {
                        Water::River
                    } else if last_flood.area[i] >= region::BROOK_CELLS
                        && !marsh[i]
                        && !permeable[i]
                    {
                        Water::Brook
                    } else {
                        Water::Land
                    }
                })
                .collect();
            let ends: Vec<usize> = (0..n)
                .filter(|&j| water[j] == Water::Brook)
                .map(|j| routing.receiver[j] as usize)
                .filter(|&r| marsh[r] && water[r] == Water::Land)
                .collect();
            for r in ends {
                water[r] = Water::Brook;
            }
            water
        };
        let mut water = classify(&marsh);
        // A spring on flat, tight ground soaks its fen: a brook's head on
        // tight ground fed by water come from permeable ground, the flat
        // ground around it as far as it stays flat.
        let flat = |i: usize| {
            let (x, y) = grid.xy(i);
            (-1..=1).all(|dy| {
                (-1..=1).all(|dx| {
                    !grid.inside(x + dx, y + dy) || {
                        let j = grid.index(x + dx, y + dy);
                        let run = if dx != 0 && dy != 0 {
                            CELL * 1414 / 10
                        } else {
                            CELL * 100
                        };
                        (i64::from(height[j]) - i64::from(height[i])).abs() * 1000
                            <= FEN_FLAT_PER_MILLE * run
                    }
                })
            })
        };
        let mut fed_from_permeable = vec![false; n];
        let mut fed_by_brook = vec![false; n];
        for j in 0..n {
            let r = routing.receiver[j] as usize;
            if r != j {
                fed_from_permeable[r] |= permeable[j];
                fed_by_brook[r] |= water[j] == Water::Brook;
            }
        }
        let springs: Vec<usize> = (0..n)
            .filter(|&i| {
                water[i] == Water::Brook
                    && !marsh[i]
                    && !fed_by_brook[i]
                    && fed_from_permeable[i]
                    && flat(i)
            })
            .collect();
        for &spring in &springs {
            let centre = Self::centre(grid, spring);
            let mut stack = vec![spring];
            let mut soaked = vec![spring];
            while let Some(i) = stack.pop() {
                marsh[i] = true;
                let (x, y) = grid.xy(i);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if !grid.inside(x + dx, y + dy) {
                        continue;
                    }
                    let j = grid.index(x + dx, y + dy);
                    if soaked.contains(&j)
                        || distance(Self::centre(grid, j), centre) > FEN_REACH_M
                        || water[j] != Water::Land && water[j] != Water::Brook
                        || permeable[j]
                        || channel_by[j]
                        || !flat(j)
                    {
                        continue;
                    }
                    soaked.push(j);
                    stack.push(j);
                }
            }
        }
        if !springs.is_empty() {
            water = classify(&marsh);
        }
        // A marsh drains to its water: a cell whose water, run down
        // through the marsh, comes out on dry land is no marsh.
        let drains = |i: usize, marsh: &[bool], water: &[Water]| {
            let mut at = i;
            for _ in 0..n {
                let r = routing.receiver[at] as usize;
                if r == at {
                    return false;
                }
                if !marsh[r] || water[r] != Water::Land {
                    return water[r] != Water::Land;
                }
                at = r;
            }
            false
        };
        let dry: Vec<usize> = (0..n)
            .filter(|&i| marsh[i] && !drains(i, &marsh, &water))
            .collect();
        if !dry.is_empty() {
            for i in dry {
                marsh[i] = false;
            }
            water = classify(&marsh);
        }
        // A hollow the flood fills short of a lake is filled flat.
        for i in 0..n {
            if water[i] != Water::Lake {
                height[i] = height[i].max(routing.filled[i]);
            }
        }

        // The pays' woods: in each pays, its share of its cells, where a
        // noise of the seed is lowest.
        let pays: Vec<usize> = wandered
            .iter()
            .map(|&p| self.last_holding(&self.pays, |p| &p.area, p).unwrap_or(0))
            .collect();
        let woods_noise: Vec<i64> = (0..n)
            .map(|i| {
                let lattice = self.pays[pays[i]].woods_lattice_m;
                Self::swell(seed, 20, lattice, Self::centre(grid, i), 1000)
            })
            .collect();
        let mut wooded = vec![false; n];
        for (k, p) in self.pays.iter().enumerate() {
            let mut cells: Vec<usize> = (0..n)
                .filter(|&i| pays[i] == k && water[i] == Water::Land && !marsh[i])
                .collect();
            cells.sort_by_key(|&i| (woods_noise[i], i));
            let take = cells.len() * usize::try_from(p.forest_per_mille).expect("small") / 1000;
            for &i in &cells[..take] {
                wooded[i] = true;
            }
        }
        let shore = nearest(grid, |i| water[i] == Water::Lake).0;
        let biome: Vec<Biome> = (0..n)
            .map(|i| {
                if water[i] == Water::Lake {
                    Biome::Lake
                } else if marsh[i] {
                    Biome::Marsh
                } else if wooded[i] {
                    Biome::Broadleaf
                } else {
                    Biome::Grassland
                }
            })
            .collect();
        let alluvium: Vec<bool> = (0..n)
            .map(|i| {
                water[i] != Water::Lake
                    && (channel_by[i] || marsh[i] || shore[i] <= SHORE_ALLUVIUM_M)
            })
            .collect();
        let region = Region {
            grid,
            origin: (0, 0),
            height,
            water,
            surface: last_flood.routing.filled,
            receiver: last_flood.routing.receiver,
            biome,
            rock,
            alluvium,
            stems,
        };
        self.hydrology(&region, &basin, &permeable)?;
        Ok(region)
    }

    /// The laws of the waters, checked on a region of this recipe
    /// (`basin`, the recipe's basin of each cell; `permeable`, the ground
    /// that drinks a brook):
    ///
    /// - water flows downhill: a river's level never rises downstream, a
    ///   brook's water never goes up to its receiver;
    /// - every course ends in a lake, a marsh, another water, permeable
    ///   ground, or off the map's edge, never in nothing;
    /// - each lake spills at one place only, and where a river leaves it,
    ///   that place is the river's channel; each basin holds a lake;
    /// - a marsh drains to its water.
    ///
    /// # Errors
    ///
    /// The first law broken, in words, with where.
    #[allow(
        clippy::too_many_lines,
        reason = "one law after another, read top to bottom"
    )]
    pub fn hydrology(
        &self,
        region: &Region,
        basin: &[Option<usize>],
        permeable: &[bool],
    ) -> Result<(), String> {
        let grid = region.grid;
        let n = grid.len();
        let last = i32::try_from(grid.side).expect("small") - 1;
        let edge = |i: usize| {
            let (x, y) = grid.xy(i);
            x <= 1 || y <= 1 || x >= last - 1 || y >= last - 1
        };
        let marsh = |i: usize| region.biome[i] == Biome::Marsh;
        let wet = |i: usize| region.water[i] != Water::Land || marsh(i);
        let at_m = |i: usize| Self::centre(grid, i);
        let cell_mm = CELL * 1000;
        let cell_of = |p: (i64, i64)| {
            grid.index(
                i32::try_from(p.0.div_euclid(cell_mm)).expect("small"),
                i32::try_from(p.1.div_euclid(cell_mm)).expect("small"),
            )
        };
        for (k, stem) in region.stems.iter().enumerate() {
            if let Some(w) = stem.nodes.windows(2).find(|w| w[1].level > w[0].level) {
                return Err(format!(
                    "river {k} rises downstream at {:?} m",
                    (w[1].p.0 / 1000, w[1].p.1 / 1000)
                ));
            }
            let end = cell_of(stem.nodes[stem.nodes.len() - 1].p);
            let in_other =
                region.stems.iter().enumerate().any(|(o, other)| {
                    o != k && other.nodes.iter().any(|node| cell_of(node.p) == end)
                });
            if region.water[end] != Water::Lake && !edge(end) && !marsh(end) && !in_other {
                return Err(format!("river {k} ends in nothing at {:?} m", at_m(end)));
            }
        }
        for i in 0..n {
            if region.water[i] != Water::Brook {
                continue;
            }
            let r = region.receiver[i] as usize;
            if r == i {
                if !edge(i) {
                    return Err(format!("a brook ends in nothing at {:?} m", at_m(i)));
                }
                continue;
            }
            if !wet(r) && !marsh(i) && !permeable[r] {
                return Err(format!("a brook ends in nothing at {:?} m", at_m(i)));
            }
            if region.surface[r] > region.surface[i] {
                return Err(format!("a brook flows uphill at {:?} m", at_m(i)));
            }
        }
        for (b, basin_of) in self.basins.iter().enumerate() {
            if !(0..n).any(|i| basin[i] == Some(b) && region.water[i] == Water::Lake) {
                return Err(format!(
                    "the basin {} holds no lake: its rim lets the water out",
                    basin_of.area
                ));
            }
        }
        // Each lake, by its cells joined side by side.
        let (lake_of, lakes) = joined(grid, |i| region.water[i] == Water::Lake);
        for (id, cells) in lakes.iter().enumerate() {
            let mut spills: Vec<usize> = cells
                .iter()
                .map(|&i| region.receiver[i] as usize)
                .filter(|&r| lake_of[r] != id)
                .collect();
            spills.sort_unstable();
            spills.dedup();
            if spills.len() != 1 {
                let places: Vec<String> = spills
                    .iter()
                    .map(|&r| {
                        let (x, y) = at_m(r);
                        format!(
                            "({x}, {y}) m, {:?}, {} cm",
                            region.water[r], region.surface[r]
                        )
                    })
                    .collect();
                return Err(format!(
                    "the lake at {:?} m, {} cm, spills at {} places, not one: {}",
                    at_m(cells[0]),
                    region.surface[cells[0]],
                    spills.len(),
                    places.join("; ")
                ));
            }
            let outlet = region
                .stems
                .iter()
                .any(|stem| lake_of[cell_of(stem.nodes[0].p)] == id);
            if outlet && region.water[spills[0]] != Water::River {
                return Err(format!(
                    "the lake at {:?} m spills at {:?} m, not by its outlet",
                    at_m(cells[0]),
                    at_m(spills[0])
                ));
            }
        }
        for i in (0..n).filter(|&i| marsh(i)) {
            let mut at = i;
            let mut steps = 0;
            while marsh(at) && region.water[at] == Water::Land {
                let r = region.receiver[at] as usize;
                steps += 1;
                if r == at || steps > n {
                    return Err(format!("a marsh does not drain at {:?} m", at_m(i)));
                }
                at = r;
            }
            if !wet(at) {
                return Err(format!("a marsh drains to dry land at {:?} m", at_m(i)));
            }
        }
        Ok(())
    }

    /// The camps of the starts on `region` (this recipe's), in the map's
    /// tiles: in each start's disc, the cell with dry land all around,
    /// out of the marsh, nearest a water (a lake, a river, a brook), the
    /// nearer the disc's centre on a tie; the disc's centre if none is.
    #[must_use]
    pub fn camps_on(&self, region: &Region) -> Vec<(u32, u32)> {
        let grid = region.grid;
        let n = grid.len();
        let dry = |i: usize| region.water[i] == Water::Land && region.biome[i] != Biome::Marsh;
        let to_water = nearest(grid, |i| region.water[i] != Water::Land).0;
        let side = i64::from(self.side_m);
        let tile = |m: i64| u32::try_from(m.clamp(0, side - 1)).expect("on the map");
        self.starts
            .iter()
            .map(|start| {
                let centre = (start.x, start.y);
                let best = (0..n)
                    .filter(|&i| {
                        let at = Self::centre(grid, i);
                        let (x, y) = grid.xy(i);
                        distance(at, centre) <= start.radius_m
                            && (0..side).contains(&at.0)
                            && (0..side).contains(&at.1)
                            && (-1..=1).all(|dy| {
                                (-1..=1).all(|dx| {
                                    grid.inside(x + dx, y + dy) && dry(grid.index(x + dx, y + dy))
                                })
                            })
                    })
                    .min_by_key(|&i| (to_water[i], distance(Self::centre(grid, i), centre), i));
                let at = best.map_or(centre, |i| Self::centre(grid, i));
                (tile(at.0), tile(at.1))
            })
            .collect()
    }

    /// The camps of the starts for `seed` ([`Recipe::camps_on`]).
    ///
    /// # Errors
    ///
    /// As [`Recipe::region`].
    pub fn camps(&self, seed: u64) -> Result<Vec<(u32, u32)>, String> {
        Ok(self.camps_on(&self.region(seed)?))
    }

    /// The recipe's window for `seed`: its region cut and refined at the
    /// metre, its camp at the first start's.
    ///
    /// # Errors
    ///
    /// As [`Recipe::region`].
    pub fn window(&self, seed: u64) -> Result<Window, String> {
        let region = self.region(seed)?;
        let camp = self.camps_on(&region)[0];
        Ok(
            Window::cut_by(seed, &region, (MARGIN_CELLS, MARGIN_CELLS), self.side_m)
                .with_camp(camp),
        )
    }
}

/// The distance from point `p` to the segment from `a` to `b`.
fn to_segment(p: (i64, i64), a: (i64, i64), b: (i64, i64)) -> i64 {
    let (vx, vy) = (i128::from(b.0 - a.0), i128::from(b.1 - a.1));
    let (wx, wy) = (i128::from(p.0 - a.0), i128::from(p.1 - a.1));
    let length2 = vx * vx + vy * vy;
    if length2 == 0 {
        return distance(p, a);
    }
    let along = (wx * vx + wy * vy).clamp(0, length2);
    let at = |o: i64, v: i128| o + i64::try_from(v * along / length2).expect("on the segment");
    distance(p, (at(a.0, vx), at(a.1, vy)))
}

/// The eight cells around cell `i`, those inside the grid.
fn around(grid: Grid, i: usize) -> Vec<usize> {
    let (x, y) = grid.xy(i);
    let mut cells = Vec::with_capacity(8);
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) && grid.inside(x + dx, y + dy) {
                cells.push(grid.index(x + dx, y + dy));
            }
        }
    }
    cells
}

/// The cells where `inside` holds, joined side by side: each one's
/// group (`usize::MAX` where it does not hold), and each group's cells.
fn joined(grid: Grid, inside: impl Fn(usize) -> bool) -> (Vec<usize>, Vec<Vec<usize>>) {
    let n = grid.len();
    let mut group = vec![usize::MAX; n];
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        if !inside(i) || group[i] != usize::MAX {
            continue;
        }
        let id = groups.len();
        group[i] = id;
        let mut cells = vec![i];
        let mut k = 0;
        while k < cells.len() {
            let (x, y) = grid.xy(cells[k]);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if grid.inside(x + dx, y + dy) {
                    let j = grid.index(x + dx, y + dy);
                    if inside(j) && group[j] == usize::MAX {
                        group[j] = id;
                        cells.push(j);
                    }
                }
            }
            k += 1;
        }
        groups.push(cells);
    }
    (group, groups)
}

/// The distance between two points (any unit).
fn distance(a: (i64, i64), b: (i64, i64)) -> i64 {
    let d2 = (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
    i64::try_from(isqrt(u64::try_from(d2).expect("a square"))).expect("small")
}

/// A smoothstep over 0..1000, per mille.
fn smooth(t: i64) -> i64 {
    let t = t.clamp(0, 1000);
    t * t * (3000 - 2 * t) / 1_000_000
}

/// The sine and cosine of `deg` degrees, per mille (Bhaskara's
/// approximation, within 2 per mille: integers, the same everywhere).
fn sin_cos_per_mille(deg: i64) -> (i64, i64) {
    let sin = |d: i64| {
        let d = d.rem_euclid(360);
        let (d, sign) = if d > 180 { (d - 180, -1) } else { (d, 1) };
        let p = d * (180 - d);
        sign * 4000 * p / (40_500 - p)
    };
    (sin(deg), sin(deg + 90))
}

/// The metres from each cell to the nearest cell where `from` holds, and
/// that cell (chamfer, 64 m straight and 90 m across); far, and none,
/// for every cell when none does.
fn nearest(grid: Grid, from: impl Fn(usize) -> bool) -> (Vec<i64>, Vec<Option<usize>>) {
    const FAR: i64 = i64::MAX / 4;
    let n = grid.len();
    let mut d: Vec<i64> = (0..n).map(|i| if from(i) { 0 } else { FAR }).collect();
    let mut src: Vec<Option<usize>> = (0..n).map(|i| (d[i] == 0).then_some(i)).collect();
    let side = i32::try_from(grid.side).expect("small");
    let diagonal = CELL * 1414 / 1000;
    let before = [
        (-1, -1, diagonal),
        (0, -1, CELL),
        (1, -1, diagonal),
        (-1, 0, CELL),
    ];
    let after = [
        (1, 1, diagonal),
        (0, 1, CELL),
        (-1, 1, diagonal),
        (1, 0, CELL),
    ];
    let mut step = |x: i32, y: i32, around: &[(i32, i32, i64)]| {
        let i = grid.index(x, y);
        for &(dx, dy, w) in around {
            if grid.inside(x + dx, y + dy) {
                let j = grid.index(x + dx, y + dy);
                if d[j].saturating_add(w) < d[i] {
                    d[i] = d[j] + w;
                    src[i] = src[j];
                }
            }
        }
    };
    for y in 0..side {
        for x in 0..side {
            step(x, y, &before);
        }
    }
    for y in (0..side).rev() {
        for x in (0..side).rev() {
            step(x, y, &after);
        }
    }
    (d, src)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The map C′'s recipe, as the content holds it.
    fn c_prime() -> Recipe {
        Recipe::parse(include_str!("../../../../content/maps/c-prime.ron")).expect("a recipe")
    }

    #[test]
    fn the_content_recipes_parse_and_hold_together() {
        let recipe = c_prime();
        assert_eq!(recipe.side(), 6144);
        assert_ne!(recipe.fingerprint(), 0);
        let patch = Recipe::parse(include_str!("../../../../content/maps/carre-essai.ron"))
            .expect("a recipe");
        assert_eq!(patch.side(), 256);
    }

    #[test]
    fn a_recipe_that_names_no_such_area_is_refused() {
        let mut recipe = c_prime();
        recipe.basins[0].area = "nowhere".to_owned();
        assert!(recipe.check().is_err());
        let mut recipe = c_prime();
        recipe.inflows[0].x = 3000;
        recipe.inflows[0].y = 3000;
        assert!(recipe.check().is_err(), "an inflow off the edge");
    }

    #[test]
    fn the_shapes_hold_what_they_should() {
        let mut recipe = c_prime();
        recipe.areas.insert(
            "e".to_owned(),
            Shape::Ellipse {
                x: 1000,
                y: 1000,
                rx: 400,
                ry: 100,
                turn_deg: 90,
            },
        );
        recipe.areas.insert(
            "p".to_owned(),
            Shape::Polygon(vec![(0, 0), (100, 0), (100, 100), (0, 100)]),
        );
        // Turned a quarter: long north to south.
        assert!(recipe.holds("e", (1000, 1350)));
        assert!(!recipe.holds("e", (1350, 1000)));
        assert!(recipe.holds("p", (50, 50)));
        assert!(!recipe.holds("p", (150, 50)));
        assert_eq!(sin_cos_per_mille(0), (0, 1000));
        assert_eq!(sin_cos_per_mille(90), (1000, 0));
        assert!((sin_cos_per_mille(30).0 - 500).abs() <= 2);
    }

    /// The region of C′ holds its lake, its river, its marsh and its
    /// causse; no brook on permeable ground; the camps on dry land; the
    /// same region for the same seed, another for another.
    #[test]
    fn the_region_of_c_prime_holds_its_features() {
        let recipe = c_prime();
        let region = recipe.region(1).expect("the waters hold");
        let count = |w: Water| region.water.iter().filter(|&&x| x == w).count();
        assert!(count(Water::Lake) > 100, "a lake of some 1.5 km²");
        assert!(count(Water::River) > 50, "the gorge's river and the outlet");
        assert!(region.biome.contains(&Biome::Marsh));
        assert!(region.biome.contains(&Biome::Broadleaf));
        let laid = recipe.lay(1);
        for i in 0..region.grid.len() {
            let permeable = laid.plateau[i].is_some() || laid.rock[i] == Rock::Chalk;
            assert!(
                !permeable || region.water[i] != Water::Brook,
                "a brook on permeable ground at {:?}",
                region.grid.xy(i)
            );
        }
        let causse: Vec<i32> = (0..region.grid.len())
            .filter(|&i| laid.plateau[i].is_some() && region.water[i] == Water::Land)
            .map(|i| region.height[i])
            .collect();
        let lake = (0..region.grid.len())
            .find(|&i| region.water[i] == Water::Lake)
            .map(|i| region.surface[i])
            .expect("a lake");
        assert!(
            causse.iter().filter(|&&h| h > lake + 10_000).count() * 2 > causse.len(),
            "the causse stands high over the lake"
        );
        for (x, y) in recipe.camps_on(&region) {
            let i = recipe.cell_of(x, y);
            assert_eq!(region.water[i], Water::Land);
            assert_ne!(region.biome[i], Biome::Marsh);
        }
        assert_eq!(recipe.region(1).unwrap().height, region.height);
        assert_ne!(recipe.region(2).unwrap().height, region.height);
    }

    /// The laws of the waters hold on C′ for several seeds and on the
    /// test square: the inflow's river ends at the lake's shore, the
    /// lake's one outlet leaves its shore and is where it spills, no
    /// channel crosses a marsh, no brook runs on in one.
    #[test]
    fn the_waters_keep_their_laws() {
        let recipe = c_prime();
        for seed in 1..=5 {
            let region = recipe
                .region(seed)
                .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
            let cell_mm = CELL * 1000;
            let cell = |p: (i64, i64)| {
                region.grid.index(
                    i32::try_from(p.0 / cell_mm).unwrap(),
                    i32::try_from(p.1 / cell_mm).unwrap(),
                )
            };
            let water = |p: (i64, i64)| region.water[cell(p)];
            assert_eq!(region.stems.len(), 2, "the gorge's river and the outlet");
            let gorge = &region.stems[0].nodes;
            assert_eq!(water(gorge[gorge.len() - 1].p), Water::Lake, "seed {seed}");
            let outlet = &region.stems[1].nodes;
            assert_eq!(water(outlet[0].p), Water::Lake, "seed {seed}");
            // At the shore, neither short of it nor running on inside:
            // each river's nodes in the lake are in its shore cell only.
            for stem in [gorge, outlet] {
                let mut in_lake: Vec<usize> = stem
                    .iter()
                    .map(|node| cell(node.p))
                    .filter(|&i| region.water[i] == Water::Lake)
                    .collect();
                in_lake.dedup();
                assert_eq!(in_lake.len(), 1, "seed {seed}: in the lake at {in_lake:?}");
            }
            for stem in &region.stems {
                for node in &stem.nodes {
                    assert_ne!(
                        region.biome[cell(node.p)],
                        Biome::Marsh,
                        "a channel in the marsh, seed {seed}"
                    );
                }
            }
            for i in 0..region.grid.len() {
                if region.water[i] == Water::Brook && region.biome[i] == Biome::Marsh {
                    let r = region.receiver[i] as usize;
                    assert_ne!(
                        region.water[r],
                        Water::Brook,
                        "a brook runs on in the marsh"
                    );
                }
            }
        }
        let square =
            Recipe::parse(include_str!("../../../../content/maps/carre-essai.ron")).unwrap();
        square.region(1).expect("the test square's waters hold");
    }

    #[test]
    fn a_basin_that_cannot_hold_its_water_is_refused() {
        let mut open = c_prime();
        // Its floor over the ground around: no lake.
        open.basins[0].floor_m = 200;
        let why = open.region(1).expect_err("a basin without a lake");
        assert!(why.contains("holds no lake"), "{why}");
    }
}
