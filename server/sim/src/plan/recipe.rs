//! A map made from a recipe (D71, the project lead's map C′ of 6
//! December 2026, "le causse et le lac"): a content file
//! (`content/maps/<name>.ron`, read by the vivarium only, D27) lays the
//! great features of a map, and the seed fills in the details, so one
//! recipe and one seed give one map and another seed a sister of the same
//! family.
//!
//! The recipe makes a [`Region`] (64 m a cell) instead of cutting one from
//! a continent; the window cuts and refines it at the metre as it does a
//! continent's region ([`Window::cut_by`]: of the continent the cut reads
//! the seed alone). What the recipe says, in metres from the map's
//! north-west corner (y to the south):
//!
//! - **areas**, named: an ellipse, a polygon, or everywhere. Their borders
//!   wander by [`Ground::border_m`] either way with the seed, so a cliff's
//!   line, a lake's shore or a pays' limit is never the recipe's line;
//! - **the ground**: a level, a noise, and a rise away from the lakes, so
//!   the low country drains to them; **plateaus** at their own level (a
//!   step the ground's ceiling, [`region::MAX_RISE_PER_MILLE`], turns into
//!   a scarp: no cliff of rock yet); **hills**, smooth bumps;
//! - **lakes**: an area, a level and a depth; their basins are held by the
//!   ground around them, and the region's flood fills them;
//! - **rivers**: points, a discharge, the levels at both ends, a valley
//!   floor and flank, fords; laid as a continent's river is drawn
//!   ([`course::laid`]: meandered, rounded, settled, banks walking) and
//!   their valleys carved, a gorge where the flank is steep in a plateau;
//! - **marshes**: an area whose ground lies flat a little over the
//!   water, of biome [`Biome::Marsh`]: grass on the map, waterlogged
//!   ([`crate::map::Map::waterlogged`]); no terrain of their own;
//! - **pays**: an area and its share of forest (the cells of the pays
//!   wooded where a noise of the seed is lowest, so the share is exact);
//! - **rocks**: the bedrock by area (the region's, not yet the map's
//!   geology, which still draws its own regions: D42);
//! - **starts**: a disc per tribe; its camp is the dry cell of the disc
//!   nearest a water, not in a marsh, with dry land all around.
//!
//! A karst plateau sends no water over its ground (it sinks: the brooks
//! count none of its cells); its springs come later, with the marks.
//! Lakes lie where the recipe puts them and nowhere else: a hollow of the
//! noise the flood fills is filled flat, a bog.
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

/// How much a marsh's ground swells either way around its level (cm).
const MARSH_SWELL_CM: i64 = 20;

/// A valley floor rises this much a cell away from its river (cm): flat
/// to the eye, enough to drain to the river.
const FLOOR_RISE_CM: i64 = 30;

/// The alluvium along a lake: this many metres of its shore.
const SHORE_ALLUVIUM_M: i64 = 130;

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
    /// Its level by the lakes (m).
    pub level_m: i64,
    /// How far its noise swings either way (m).
    pub noise_m: i64,
    /// The noise's lattice (m): the size of its swells.
    pub lattice_m: i64,
    /// How fast it rises away from the nearest lake (m a km).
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
    /// Karst: the rain sinks, no brook runs on it.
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

/// A lake.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Lake {
    /// Its area's name.
    pub area: String,
    /// Its water's level (m).
    pub level_m: i64,
    /// Its depth under that level (m): at least the region's least lake.
    pub depth_m: i64,
}

/// A river.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct River {
    /// Its course, upstream first (m); the ends may lie a little off the
    /// map, in the region's margin.
    pub points: Vec<(i64, i64)>,
    /// Its discharge (L/s).
    pub discharge_l_s: u64,
    /// Its water's level upstream and downstream (m).
    pub levels_m: (i64, i64),
    /// Its valley's floor beyond its banks, each side (m).
    pub floor_m: i64,
    /// Its valley's flank beyond the floor, per mille (750 a gorge).
    pub flank_per_mille: i64,
    /// Where its fords lie (m): the nearest point of its course.
    #[serde(default)]
    pub fords: Vec<(i64, i64)>,
}

/// A marsh.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Marsh {
    /// Its area's name.
    pub area: String,
    /// Its ground's level (cm).
    pub level_cm: i64,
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
    /// The lakes.
    #[serde(default)]
    pub lakes: Vec<Lake>,
    /// The rivers.
    #[serde(default)]
    pub rivers: Vec<River>,
    /// The marshes.
    #[serde(default)]
    pub marshes: Vec<Marsh>,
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

/// What the recipe lays on each region cell before the waters.
struct Laid {
    grid: Grid,
    lake: Vec<Option<usize>>,
    plateau: Vec<Option<usize>>,
    marsh: Vec<bool>,
    height: Vec<i32>,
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

    /// Checks the recipe holds together: whole cells, areas named, lakes
    /// deep enough, rivers of two points, shares within a whole, a start.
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
        for l in &self.lakes {
            named(&l.area)?;
            if l.depth_m * 100 < i64::from(region::LAKE_MIN_CM) {
                return Err(format!(
                    "a lake of {} m: {} m deep at least",
                    l.depth_m,
                    region::LAKE_MIN_CM / 100
                ));
            }
        }
        for m in &self.marshes {
            named(&m.area)?;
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
        for r in &self.rivers {
            if r.points.len() < 2 || r.discharge_l_s == 0 || r.floor_m < 0 || r.flank_per_mille <= 0
            {
                return Err("a river: two points, some water, a floor and a flank".to_owned());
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

    /// A noise of the seed in -500..=500, of lattice `lattice` metres,
    /// read at metre `(x, y)`.
    fn wave(seed: u64, k: u64, lattice: i64, (x, y): (i64, i64)) -> i64 {
        let s = roll(seed, purpose::PLAN_RECIPE, &[k]);
        let cell = u32::try_from(lattice.max(2)).expect("small");
        let at = |v: i64| i32::try_from(v).expect("small");
        i64::from(noise(s, cell, at(x), at(y))) - 500
    }

    /// The point `(x, y)` moved by the wandering of the borders.
    fn wandered(&self, seed: u64, p: (i64, i64)) -> (i64, i64) {
        let b = self.ground.border_m;
        let lattice = (b * 6).max(CELL * 2);
        let shift = |k: u64| {
            (Self::wave(seed, k, lattice, p) * 2 + Self::wave(seed, k + 2, lattice / 3, p)) * b
                / 1500
        };
        (p.0 + shift(1), p.1 + shift(2))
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

    /// The ground the recipe lays, before its rivers.
    fn lay(&self, seed: u64) -> Laid {
        let side = self.cells();
        let grid = Grid { side };
        let n = grid.len();
        let wandered: Vec<(i64, i64)> = (0..n)
            .map(|i| self.wandered(seed, Self::centre(grid, i)))
            .collect();
        let lake: Vec<Option<usize>> = wandered
            .iter()
            .map(|&p| self.last_holding(&self.lakes, |l| &l.area, p))
            .collect();
        let plateau: Vec<Option<usize>> = (0..n)
            .map(|i| {
                lake[i]
                    .is_none()
                    .then(|| self.last_holding(&self.plateaus, |p| &p.area, wandered[i]))
                    .flatten()
            })
            .collect();
        let marsh: Vec<bool> = (0..n)
            .map(|i| {
                lake[i].is_none()
                    && plateau[i].is_none()
                    && self
                        .last_holding(&self.marshes, |m| &m.area, wandered[i])
                        .is_some()
            })
            .collect();
        let from_lake = chamfer(grid, |i| lake[i].is_some());
        let g = &self.ground;
        let mut height = vec![0_i32; n];
        for (i, h) in height.iter_mut().enumerate() {
            let at = Self::centre(grid, i);
            let swell = |k: u64, swing: i64| {
                (Self::wave(seed, k, g.lattice_m, at) * 2
                    + Self::wave(seed, k + 1, g.lattice_m / 3, at))
                    * swing
                    / 1500
            };
            let mut cm = if let Some(l) = lake[i] {
                (self.lakes[l].level_m - self.lakes[l].depth_m) * 100
            } else if let Some(p) = plateau[i] {
                let p = &self.plateaus[p];
                p.level_m * 100 + swell(10, p.noise_m * 100)
            } else if marsh[i] {
                let m = &self.marshes[self
                    .last_holding(&self.marshes, |m| &m.area, wandered[i])
                    .expect("a marsh")];
                m.level_cm + swell(12, MARSH_SWELL_CM)
            } else {
                g.level_m * 100
                    + swell(14, g.noise_m * 100)
                    + if self.lakes.is_empty() {
                        0
                    } else {
                        g.rise_m_per_km * from_lake[i] / 10
                    }
            };
            if lake[i].is_none() && !marsh[i] {
                for hill in &self.hills {
                    let d = distance((hill.x, hill.y), at);
                    if d < hill.radius_m {
                        cm += hill.height_m * 100 * smooth(1000 - d * 1000 / hill.radius_m) / 1000;
                    }
                }
            }
            *h = i32::try_from(cm.max(0)).expect("small");
        }
        Laid {
            grid,
            lake,
            plateau,
            marsh,
            height,
        }
    }

    /// The recipe's region for `seed` (see the module).
    #[must_use]
    #[allow(
        clippy::too_many_lines,
        reason = "one straight reading, top to bottom; splitting it would scatter the rule"
    )]
    pub fn region(&self, seed: u64) -> Region {
        let Laid {
            grid,
            lake,
            plateau,
            marsh,
            mut height,
        } = self.lay(seed);
        let side = grid.side;
        let n = grid.len();
        let s = i64::try_from(side).expect("small");
        let lake_level = |i: usize| lake[i].map(|l| self.lakes[l].level_m * 100);
        let cell_mm = CELL * 1000;
        let margin_m = i64::try_from(MARGIN_CELLS).expect("small") * CELL;
        let cell_of_m = |(x, y): (i64, i64)| {
            (
                (x + margin_m).div_euclid(CELL),
                (y + margin_m).div_euclid(CELL),
            )
        };

        // The rivers, settled on the ground as laid (a lake's water, not
        // its bed, where they cross one).
        let ground_around = |p: (i64, i64)| -> Option<i64> {
            let (px, py) = (p.0.div_euclid(cell_mm), p.1.div_euclid(cell_mm));
            if px < 1 || py < 1 || px >= s - 1 || py >= s - 1 {
                return None;
            }
            let mut low = i64::MAX;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let j = usize::try_from((py + dy) * s + px + dx).expect("inside");
                    low = low.min(lake_level(j).unwrap_or(i64::from(height[j])));
                }
            }
            Some(low)
        };
        let stems: Vec<Stem> = self
            .rivers
            .iter()
            .enumerate()
            .map(|(k, r)| {
                let points: Vec<(i64, i64)> = r.points.iter().map(|&p| cell_of_m(p)).collect();
                let fords: Vec<(i64, i64)> = r
                    .fords
                    .iter()
                    .map(|&(x, y)| ((x + margin_m) * 1000, (y + margin_m) * 1000))
                    .collect();
                course::laid(
                    seed,
                    k,
                    &points,
                    (r.levels_m.0 * 100, r.levels_m.1 * 100),
                    r.discharge_l_s * 1000,
                    &fords,
                    &ground_around,
                )
            })
            .collect();

        // Their valleys: the channel, the floor, the flank, the nearest
        // point of any course ruling a cell (as the region's do); a lake
        // holds its water, no course carves in it.
        let top = i64::from(height.iter().copied().max().unwrap_or(0));
        let mut river = vec![false; n];
        let mut plain = vec![false; n];
        let mut nearest = vec![i64::MAX; n];
        let mut cap = vec![i32::MAX; n];
        let mut floor = vec![i32::MIN; n];
        for (stem, r) in stems.iter().zip(&self.rivers) {
            let floor_cells = r.floor_m / CELL;
            let flank = r.flank_per_mille * CELL / 10;
            let mut last: Option<(i64, i64)> = None;
            for (k, node) in stem.nodes.iter().enumerate() {
                if last.is_some_and(|l| {
                    (node.p.0 - l.0).abs().max((node.p.1 - l.1).abs()) < cell_mm / 2
                }) && k + 1 < stem.nodes.len()
                {
                    continue;
                }
                last = Some(node.p);
                let (px, py) = (node.p.0.div_euclid(cell_mm), node.p.1.div_euclid(cell_mm));
                let half_width = node.width / 2 / cell_mm;
                let on_floor = FLOOR_RISE_CM * floor_cells;
                let climb = (top - node.level - on_floor).max(0);
                let reach = half_width + floor_cells + (climb + flank - 1) / flank + 1;
                for dy in -reach..=reach {
                    for dx in -reach..=reach {
                        let (lx, ly) = (px + dx, py + dy);
                        if lx < 0 || ly < 0 || lx >= s || ly >= s {
                            continue;
                        }
                        let j = usize::try_from(ly * s + lx).expect("inside");
                        if lake[j].is_some() {
                            continue;
                        }
                        let d2 = dx * dx + dy * dy;
                        let d = i64::try_from(isqrt(u64::try_from(d2).expect("a square")))
                            .expect("small");
                        if d > reach {
                            continue;
                        }
                        if d <= half_width + floor_cells {
                            plain[j] = true;
                        }
                        if d2 >= nearest[j] {
                            continue;
                        }
                        nearest[j] = d2;
                        river[j] = d <= half_width;
                        let out = d - half_width;
                        let (c, f) = if out <= 0 {
                            let bed = node.level - node.depth;
                            (bed, bed)
                        } else if out <= floor_cells {
                            (node.level + FLOOR_RISE_CM * out, node.level)
                        } else {
                            (
                                node.level + on_floor + flank * (out - floor_cells),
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
        // A river's channel meeting a lake stands at the lake's level: the
        // lake's sill, so the lake keeps the level the recipe gives it
        // instead of draining down to the channel's bed.
        for i in 0..n {
            if !river[i] {
                continue;
            }
            let (x, y) = grid.xy(i);
            let mut sill = None;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if grid.inside(x + dx, y + dy)
                        && let Some(level) = lake_level(grid.index(x + dx, y + dy))
                    {
                        sill = Some(sill.map_or(level, |s: i64| s.max(level)));
                    }
                }
            }
            if let Some(level) = sill {
                height[i] = height[i].max(i32::try_from(level).expect("small"));
            }
        }
        // The ground's ceiling (no cliff of rock yet).
        region::limit_rise(grid, &mut height);

        // The water: a flood from the edges.
        let outlet: Vec<bool> = (0..n)
            .map(|i| {
                let (x, y) = grid.xy(i);
                let last = i32::try_from(side).expect("small") - 1;
                x == 0 || y == 0 || x == last || y == last
            })
            .collect();
        let mut routing = Routing::new(n);
        routing.route_from(grid, &height, &outlet, &vec![false; n]);
        let karst = |i: usize| plateau[i].is_some_and(|p| self.plateaus[p].karst);
        let mut area: Vec<u32> = (0..n).map(|i| u32::from(!karst(i))).collect();
        for &k in routing.order.iter().rev() {
            let k = k as usize;
            let r = routing.receiver[k] as usize;
            if r != k {
                area[r] += area[k];
            }
        }
        let water: Vec<Water> = (0..n)
            .map(|i| {
                if lake[i].is_some() && routing.filled[i] > height[i] {
                    Water::Lake
                } else if river[i] {
                    Water::River
                } else if area[i] >= region::BROOK_CELLS {
                    Water::Brook
                } else {
                    Water::Land
                }
            })
            .collect();
        // Off the recipe's lakes, a hollow the flood fills is filled flat.
        for i in 0..n {
            if water[i] != Water::Lake {
                height[i] = height[i].max(routing.filled[i]);
            }
        }

        // The pays' woods: in each pays, its share of its cells, where a
        // noise of the seed is lowest.
        let wandered: Vec<(i64, i64)> = (0..n)
            .map(|i| self.wandered(seed, Self::centre(grid, i)))
            .collect();
        let pays: Vec<usize> = wandered
            .iter()
            .map(|&p| self.last_holding(&self.pays, |p| &p.area, p).unwrap_or(0))
            .collect();
        let woods_noise: Vec<i64> = (0..n)
            .map(|i| {
                let lattice = self.pays[pays[i]].woods_lattice_m;
                let at = Self::centre(grid, i);
                Self::wave(seed, 20, lattice, at) * 2 + Self::wave(seed, 21, lattice / 3, at)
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
        let shore = chamfer(grid, |i| water[i] == Water::Lake);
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
        let rock: Vec<Rock> = wandered
            .iter()
            .map(|&p| {
                self.last_holding(&self.rocks, |r| &r.area, p)
                    .map_or(self.rock, |k| self.rocks[k].rock)
            })
            .collect();
        let alluvium: Vec<bool> = (0..n)
            .map(|i| {
                water[i] != Water::Lake && (plain[i] || marsh[i] || shore[i] <= SHORE_ALLUVIUM_M)
            })
            .collect();
        Region {
            grid,
            origin: (0, 0),
            height,
            water,
            surface: routing.filled,
            receiver: routing.receiver,
            biome,
            rock,
            alluvium,
            stems,
        }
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
        let to_water = chamfer(grid, |i| region.water[i] != Water::Land);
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
    #[must_use]
    pub fn camps(&self, seed: u64) -> Vec<(u32, u32)> {
        self.camps_on(&self.region(seed))
    }

    /// The recipe's window for `seed`: its region cut and refined at the
    /// metre, its camp at the first start's.
    #[must_use]
    pub fn window(&self, seed: u64) -> Window {
        let region = self.region(seed);
        let camp = self.camps_on(&region)[0];
        Window::cut_by(seed, &region, (MARGIN_CELLS, MARGIN_CELLS), self.side_m).with_camp(camp)
    }
}

/// The distance between two points (m).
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

/// The metres from each cell to the nearest cell where `from` holds
/// (chamfer, 64 m straight and 90 m across); far for every cell when
/// none does.
fn chamfer(grid: Grid, from: impl Fn(usize) -> bool) -> Vec<i64> {
    const FAR: i64 = i64::MAX / 4;
    let n = grid.len();
    let mut d: Vec<i64> = (0..n).map(|i| if from(i) { 0 } else { FAR }).collect();
    let side = i32::try_from(grid.side).expect("small");
    let step = |d: &mut Vec<i64>, x: i32, y: i32, around: &[(i32, i32, i64)]| {
        let i = grid.index(x, y);
        for &(dx, dy, w) in around {
            if grid.inside(x + dx, y + dy) {
                let j = grid.index(x + dx, y + dy);
                d[i] = d[i].min(d[j].saturating_add(w));
            }
        }
    };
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
    for y in 0..side {
        for x in 0..side {
            step(&mut d, x, y, &before);
        }
    }
    for y in (0..side).rev() {
        for x in (0..side).rev() {
            step(&mut d, x, y, &after);
        }
    }
    d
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
        recipe.lakes[0].area = "nowhere".to_owned();
        assert!(recipe.check().is_err());
        let mut recipe = c_prime();
        recipe.lakes[0].depth_m = 3;
        assert!(
            recipe.check().is_err(),
            "a lake shallower than the region's least"
        );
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
    /// causse; no brook on the karst; the camps on dry land; the same
    /// region for the same seed, another for another.
    #[test]
    fn the_region_of_c_prime_holds_its_features() {
        let recipe = c_prime();
        let region = recipe.region(1);
        let count = |w: Water| region.water.iter().filter(|&&x| x == w).count();
        assert!(count(Water::Lake) > 100, "a lake of some 1.5 km²");
        assert!(count(Water::River) > 50, "the gorge's river and the outlet");
        assert!(region.biome.contains(&Biome::Marsh));
        assert!(region.biome.contains(&Biome::Broadleaf));
        let laid = recipe.lay(1);
        for i in 0..region.grid.len() {
            assert!(
                laid.plateau[i].is_none() || region.water[i] != Water::Brook,
                "a brook on the karst at {:?}",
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
        assert_eq!(recipe.region(1).height, region.height);
        assert_ne!(recipe.region(2).height, region.height);
    }
}
