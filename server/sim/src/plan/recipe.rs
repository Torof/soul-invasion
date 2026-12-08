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
//!   line or a pays' limit is never the recipe's line;
//! - **the ground**: a level falling to the south, a noise and bumps;
//!   **plateaus** at their own level behind their edge, a scarp rising
//!   from the edge and the ground at their foot rising toward it (no cliff
//!   of rock yet); **hills** and **hollows**, bells raised or pressed in, a
//!   hollow a lake's basin or a mere flat; **valleys**, a bed falling along
//!   a line with its flank (a gorge where the flank is steep in a plateau);
//! - **inflows**, water coming onto the map at its edge, and **springs**,
//!   water coming out of the ground, each a discharge;
//! - **pays** (an area and its exact share of forest), **rocks** (the
//!   bedrock by area: the region's, not yet the map's geology, which still
//!   draws its own regions, D42), **starts** (a disc per tribe), **fords**
//!   (a point: the river's nearest point is its bar; a ford with no
//!   river within 400 m refuses the map).
//!
//! **The laws of the waters**, the generator's (checked at the end,
//! [`Recipe::hydrology`]; a map breaking one is refused, with where):
//!
//! 1. Water flows downhill: a priority flood from the map's edges (the
//!    region's own) drains every cell to the edge; a hollow fills to its
//!    spill; a lake is a sheet of water filling a basin 1.5 m deep or 8 m
//!    deep anywhere (shallower, reeds grow through it).
//! 2. A lake has one outlet: where its full basin overflows. The outlet
//!    has cut its bed down through the sill, falling from the shore on, so
//!    the lake narrows to it and the river leaves from its tip, heading
//!    away, down the flood's way to the edge.
//! 3. An inflow's water runs down the same way: a river (a continent
//!    river's course, `course::laid`), ending at the shore of the lake
//!    it reaches, its water touching the lake's at the metre (the
//!    window's, [`Recipe::window`]); the lake's outlet carries what the
//!    lake receives.
//! 4. A spring's water runs down as a brook; a brook of the rain alone
//!    runs where 2 km² of tight ground drain. Permeable ground (the karst
//!    plateau, chalk) drinks a brook and the rain: under it the water runs
//!    on and comes out as a spring where it leaves the permeable ground,
//!    lower down. A river fed from far keeps flowing across.
//! 5. A lake's marsh lies where water comes in: a course coming into
//!    still water slows and drops its silt, a delta, the larger the more
//!    water it brings, reeds on it and on the wet flats by it (the map has
//!    no reed water yet: a reed bed is drawn as flats, waterlogged
//!    ground); elsewhere a fringe where the lake is shallow; none by the
//!    outlet, which stays open. A river keeps a lane through its delta to
//!    the open water; a brook reaching a marsh ends in it; a marsh is never
//!    on a channel's bed and drains to its water. Where a spring rises on
//!    flat, tight ground it soaks a small fen, as far as the ground stays
//!    flat; its brook leaves the fen.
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

/// The alluvium along a lake: this many metres of its shore.
const SHORE_ALLUVIUM_M: i64 = 130;

/// The water a cell of the map gathers from the rain, in mL/s: some
/// 1,000 mm of rain a year, two fifths of it running off, over 64 × 64 m
/// (a placeholder, D30). Beside an inflow of several m³/s it is little.
const RUNOFF_ML_S: u64 = 52;

/// A delta reaches this many metres into the lake a sixth root of the
/// litres a second its course brings: some 470 m for the gorge's 6 m³/s,
/// some 200 m for a spring's brook (the sketch's 0.45 and 0.2 km).
const DELTA_M: i64 = 110;

/// Flat ground barely over a lake by a mouth is wet flats, reeds on it:
/// at most this much over the water (cm).
const WET_FLAT_CM: i32 = 150;

/// Reeds fringe a lake where its water is shallower than this (cm).
const SHALLOW_REED_CM: i32 = 60;

/// A river's lane through its delta lies this much over the lake's water
/// (cm), under the flats beside it: its way to the open water.
const LANE_CM: i32 = 2;

/// A lake's outlet cuts its bed this much under the lake's water at its
/// shore (cm)…
const OUTLET_DROP_CM: i64 = 10;

/// …and falls this much a km walked from there (cm), along its first way.
const OUTLET_FALL_PER_KM: i64 = 600;

/// A lake's outlet stays open this far around (m): no reeds by it.
const OPEN_M: i64 = 150;

/// Reeds grow in still water shallower than this (cm): a sheet of water
/// no deeper is a marsh, not a lake.
const REED_CM: i32 = 150;

/// A brook of the rain alone runs where this many cells of tight ground
/// drain (2 km², some 25 L/s, a spring's brook): smaller, the rain's
/// rills run dry between showers and are no brook on the map.
const RAIN_BROOK_CELLS: u32 = 488;

/// How far a ford of the recipe may lie from a river to be its bar (m).
const FORD_REACH_M: i64 = 400;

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
    /// Its level at the map's north edge (m).
    pub level_m: i64,
    /// How fast it falls to the south (m a km).
    #[serde(default)]
    pub tilt_m_per_km: i64,
    /// How far its noise swings either way (m).
    pub noise_m: i64,
    /// The noise's lattice (m): the size of its swells.
    pub lattice_m: i64,
    /// Its small bumps' swing either way (m).
    #[serde(default)]
    pub bumps_m: i64,
    /// The bumps' lattice (m).
    #[serde(default = "Ground::default_bumps_lattice")]
    pub bumps_lattice_m: i64,
    /// How far the areas' borders wander either way (m).
    pub border_m: i64,
}

impl Ground {
    fn default_bumps_lattice() -> i64 {
        4 * CELL
    }
}

/// A plateau: an area standing at its own level behind its edge.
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
    /// Its scarp's width (m): the ground rises from its foot on the area's
    /// edge to the top this far behind it (a polygon's sides on the map;
    /// an ellipse stands sheer, the ground's ceiling its scarp).
    #[serde(default)]
    pub scarp_m: i64,
    /// The ground at its foot rises this much toward it (m)…
    #[serde(default)]
    pub foot_rise_m: i64,
    /// …over this far from its edge (m).
    #[serde(default)]
    pub foot_m: i64,
}

/// A hill: a smooth bump, a bell (Gauss).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Hill {
    /// Its top, east.
    pub x: i64,
    /// Its top, south.
    pub y: i64,
    /// Its spread (m): at this distance it stands at three fifths.
    pub spread_m: i64,
    /// Its height over the ground (m).
    pub height_m: i64,
}

/// A hollow of the ground, a bell (Gauss) pressed in: the flood fills it
/// to its spill, a lake where it is a lake's basin.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Hollow {
    /// Its middle, east.
    pub x: i64,
    /// Its middle, south.
    pub y: i64,
    /// Its spread east (m).
    pub rx: i64,
    /// Its spread south (m).
    pub ry: i64,
    /// How deep it is pressed at its middle (m).
    pub depth_m: i64,
    /// A lake's basin: the water it holds over 1.5 m is a lake, and the
    /// map is refused if it holds none. Its basin reaches two spreads.
    #[serde(default)]
    pub lake: bool,
}

/// A valley: a bed falling along a line, its flank beyond.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Valley {
    /// Its line, upstream first (m); the ends may lie off the map, in the
    /// region's margin.
    pub points: Vec<(i64, i64)>,
    /// Its bed's level at both ends (m).
    pub floor_levels_m: (i64, i64),
    /// Its bed's half-width beyond its line (m).
    pub floor_m: i64,
    /// Its flank beyond the bed, per mille (750 the steepest ground).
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

/// A spring: water come out of the ground (a karst's resurgence, a
/// cliff's foot), a brook down from it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Spring {
    /// Where, east (m).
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
    /// The hollows.
    #[serde(default)]
    pub hollows: Vec<Hollow>,
    /// The valleys.
    #[serde(default)]
    pub valleys: Vec<Valley>,
    /// The inflows.
    #[serde(default)]
    pub inflows: Vec<Inflow>,
    /// The springs.
    #[serde(default)]
    pub springs: Vec<Spring>,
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
    permeable: Vec<bool>,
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
        for h in &self.hollows {
            if h.rx <= 0 || h.ry <= 0 {
                return Err("a hollow: its spreads".to_owned());
            }
        }
        for h in &self.hills {
            if h.spread_m <= 0 {
                return Err("a hill: its spread".to_owned());
            }
        }
        for p in &self.plateaus {
            if p.scarp_m < 0 || p.foot_m < 0 {
                return Err(format!("plateau {}: a scarp and a foot", p.area));
            }
        }
        for s in &self.springs {
            if !(0..side).contains(&s.x) || !(0..side).contains(&s.y) || s.discharge_l_s == 0 {
                return Err(format!(
                    "a spring at ({}, {}): on the map, with water",
                    s.x, s.y
                ));
            }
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

    /// The distance (m) from point `p` to the edge of plateau `k`'s area
    /// (a polygon's sides with a corner near the map: its sides out of it
    /// are no edge); none for an ellipse or everywhere.
    fn edge_distance(&self, k: usize, p: (i64, i64)) -> Option<i64> {
        let Shape::Polygon(corners) = &self.areas[&self.plateaus[k].area] else {
            return None;
        };
        let side = i64::from(self.side_m);
        let near = |q: (i64, i64)| {
            (-2 * CELL..=side + 2 * CELL).contains(&q.0)
                && (-2 * CELL..=side + 2 * CELL).contains(&q.1)
        };
        let n = corners.len();
        (0..n)
            .map(|i| (corners[i], corners[(i + 1) % n]))
            .filter(|&(a, b)| near(a) || near(b))
            .map(|(a, b)| to_segment(p, a, b))
            .min()
    }

    /// The ground the recipe shapes: the lowland (its level falling to the
    /// south, its noise and bumps, the hollows pressed in, rising at a
    /// plateau's foot), the plateaus behind their scarps, the hills, then
    /// the valleys cut and the ground's ceiling.
    fn lay(&self, seed: u64) -> Laid {
        let side = self.cells();
        let grid = Grid { side };
        let n = grid.len();
        let wandered: Vec<(i64, i64)> = (0..n)
            .map(|i| self.wandered(seed, Self::centre(grid, i)))
            .collect();
        let plateau: Vec<Option<usize>> = wandered
            .iter()
            .map(|&p| self.last_holding(&self.plateaus, |p| &p.area, p))
            .collect();
        let g = &self.ground;
        // The bell of a hollow or a hill, per mille, at `(dx, dy)` from its
        // middle with spreads `(rx, ry)`.
        let bell = |(dx, dy): (i64, i64), (rx, ry): (i64, i64)| {
            let q = dx * dx * 1000 / (rx * rx) + dy * dy * 1000 / (ry * ry);
            exp_neg_per_mille(q / 2)
        };
        let mut height = vec![0_i32; n];
        let mut basin = vec![None; n];
        for (i, h) in height.iter_mut().enumerate() {
            let at = Self::centre(grid, i);
            let w = wandered[i];
            let mut cm = g.level_m * 100 - g.tilt_m_per_km * at.1 / 10
                + Self::swell(seed, 14, g.lattice_m, at, g.noise_m * 100)
                + Self::swell(seed, 16, g.bumps_lattice_m, at, g.bumps_m * 100);
            for (k, hollow) in self.hollows.iter().enumerate() {
                let d = (at.0 - hollow.x, at.1 - hollow.y);
                cm -= hollow.depth_m * 100 * bell(d, (hollow.rx, hollow.ry)) / 1000;
                let q = d.0 * d.0 * 1000 / (hollow.rx * hollow.rx)
                    + d.1 * d.1 * 1000 / (hollow.ry * hollow.ry);
                if hollow.lake && q <= 4000 && basin[i].is_none() {
                    basin[i] = Some(k);
                }
            }
            for (k, p) in self.plateaus.iter().enumerate() {
                let edge = self.edge_distance(k, w);
                if let Some(d) = edge.filter(|_| p.foot_m > 0) {
                    cm += p.foot_rise_m * 100 * (1000 - d * 1000 / p.foot_m).max(0) / 1000;
                }
            }
            for (k, p) in self.plateaus.iter().enumerate() {
                let top = p.level_m * 100 + Self::swell(seed, 14, g.lattice_m, at, p.noise_m * 100);
                let inside = plateau[i] == Some(k);
                let rise = match self.edge_distance(k, w).filter(|_| p.scarp_m > 0) {
                    Some(d) if inside => smooth(d * 1000 / p.scarp_m),
                    _ => i64::from(inside) * 1000,
                };
                cm += (top - cm) * rise / 1000;
            }
            for hill in &self.hills {
                let d = (at.0 - hill.x, at.1 - hill.y);
                cm += hill.height_m * 100 * bell(d, (hill.spread_m, hill.spread_m)) / 1000;
            }
            *h = i32::try_from(cm.max(0)).expect("small");
        }
        self.carve_valleys(seed, grid, &mut height);
        region::limit_rise(grid, &mut height);
        let rock: Vec<Rock> = wandered
            .iter()
            .map(|&p| {
                self.last_holding(&self.rocks, |r| &r.area, p)
                    .map_or(self.rock, |k| self.rocks[k].rock)
            })
            .collect();
        let permeable = (0..n)
            .map(|i| plateau[i].is_some_and(|p| self.plateaus[p].karst) || rock[i] == Rock::Chalk)
            .collect();
        Laid {
            grid,
            basin,
            permeable,
            height,
            rock,
            wandered,
        }
    }

    /// The valleys cut in the ground: along each line (meandered by the
    /// region's line, keyed by the seed), its bed falling evenly, the
    /// ground no higher than the bed, then the flank up from it.
    fn carve_valleys(&self, seed: u64, grid: Grid, height: &mut [i32]) {
        let n = grid.len();
        let s = i64::try_from(grid.side).expect("small");
        let top = i64::from(height.iter().copied().max().unwrap_or(0));
        let mut cap = vec![i64::MAX; n];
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
            for (&(px, py), &a) in path.iter().zip(&along) {
                let level = high - (high - low) * a / length;
                let reach = floor_cells + (top - level).max(0) / flank + 1;
                for dy in -reach..=reach {
                    for dx in -reach..=reach {
                        let (lx, ly) = (px + dx, py + dy);
                        if lx < 0 || ly < 0 || lx >= s || ly >= s {
                            continue;
                        }
                        let j = usize::try_from(ly * s + lx).expect("inside");
                        let d = distance((0, 0), (dx, dy));
                        let c = level + flank * (d - floor_cells).max(0);
                        cap[j] = cap[j].min(c);
                    }
                }
            }
        }
        for (i, h) in height.iter_mut().enumerate() {
            if cap[i] < i64::from(*h) {
                *h = i32::try_from(cap[i]).expect("small");
            }
        }
    }

    /// The flood over `height` from the region's edges (an inflow's cell
    /// excepted: water comes in there): its routing, its lakes (a sheet of
    /// water filling a basin 1.5 m deep or 8 m deep somewhere), the tight
    /// cells draining through each (permeable ground sends its rain under,
    /// to the springs).
    fn flood(
        grid: Grid,
        height: &[i32],
        inlet: &[bool],
        basin: &[Option<usize>],
        permeable: &[bool],
    ) -> Flood {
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
        let mut area: Vec<u32> = permeable.iter().map(|&p| u32::from(!p)).collect();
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

    /// The way down of each inflow and spring (its cell, its water in
    /// mL/s) over a flood: each cell's water carried, which cells an
    /// inflow's water runs through, which a spring's.
    fn carried(
        flood: &Flood,
        inflows: &[(usize, u64)],
        springs: &[(usize, u64)],
    ) -> (Vec<u64>, Vec<bool>, Vec<bool>) {
        let n = flood.lake.len();
        let receiver = |i: usize| flood.routing.receiver[i] as usize;
        let mut carried: Vec<u64> = flood
            .area
            .iter()
            .map(|&a| u64::from(a) * RUNOFF_ML_S)
            .collect();
        let mut fed = vec![false; n];
        let mut sprung = vec![false; n];
        for (k, &(start, water)) in inflows.iter().chain(springs).enumerate() {
            let mut at = start;
            for _ in 0..n {
                carried[at] += water;
                if k < inflows.len() {
                    fed[at] = true;
                } else {
                    sprung[at] = true;
                }
                if receiver(at) == at {
                    break;
                }
                at = receiver(at);
            }
        }
        (carried, fed, sprung)
    }

    /// The reeds on `height`, raised there to flats a little over the
    /// water (the map has no reed water: a reed bed is drawn as wet
    /// ground); which cells they cover.
    ///
    /// A flood of the ground finds where each course comes into still
    /// water: an inflow's or a spring's water down its way, a brook where
    /// enough tight ground drains. At its mouth its silt makes a delta,
    /// reeds over [`DELTA_M`] metres a sixth root of its litres a second
    /// around it, and on the flat ground by the shore barely over the
    /// water; a river keeps a lane through its delta to the open water.
    /// Elsewhere reeds fringe the lake where it is shallow. None within
    /// [`OPEN_M`] of a lake's way out, none on permeable ground.
    #[allow(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "the region's own pieces, handed down once; one rule read top to bottom"
    )]
    fn reeds(
        seed: u64,
        grid: Grid,
        height: &mut [i32],
        inlet: &[bool],
        inflows: &[(usize, u64)],
        springs: &[(usize, u64)],
        basin: &[Option<usize>],
        permeable: &[bool],
    ) -> Vec<bool> {
        let n = grid.len();
        let flood = Self::flood(grid, height, inlet, basin, permeable);
        let receiver = |i: usize| flood.routing.receiver[i] as usize;
        let (carried, fed, sprung) = Self::carried(&flood, inflows, springs);
        // The ways out of the lakes, from their spills down to the edge.
        let mut way_out = vec![false; n];
        for i in 0..n {
            if flood.lake[i] && !flood.lake[receiver(i)] {
                let mut at = receiver(i);
                for _ in 0..n {
                    if way_out[at] || flood.lake[at] {
                        break;
                    }
                    way_out[at] = true;
                    if receiver(at) == at {
                        break;
                    }
                    at = receiver(at);
                }
            }
        }
        let open = nearest(grid, |i| way_out[i]).0;
        let level_of = |i: usize| flood.routing.filled[i];
        let mut reed = vec![false; n];
        let mut lanes: Vec<(usize, i32)> = Vec::new();
        let flats = |k: usize, level: i32| {
            let at = Self::centre(grid, k);
            let swell = Self::swell(seed, 12, CELL * 4, at, MARSH_SWELL_CM / 2);
            i32::try_from(i64::from(level) + MARSH_LEAST_CM + MARSH_SWELL_CM / 2 + swell)
                .expect("small")
        };
        let mut raise = vec![None; n];
        for j in 0..n {
            let mouth = receiver(j);
            if flood.lake[j] || mouth == j || !flood.lake[mouth] {
                continue;
            }
            let course =
                fed[j] || sprung[j] || (flood.area[j] >= RAIN_BROOK_CELLS && !permeable[j]);
            if !course {
                continue;
            }
            let reach = DELTA_M * sixth_root_per_mille(carried[j] / 1000) / 1000;
            let level = level_of(mouth);
            let (from, to) = (Self::centre(grid, j), Self::centre(grid, mouth));
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let along = distance((0, 0), (dx, dy)).max(1);
            let tip = (to.0 + dx * reach / along, to.1 + dy * reach / along);
            let r = i32::try_from(reach / CELL + 2).expect("small");
            let (cx, cy) = grid.xy(mouth);
            for oy in -r..=r {
                for ox in -r..=r {
                    let (x, y) = (cx + ox, cy + oy);
                    if !grid.inside(x, y) {
                        continue;
                    }
                    let k = grid.index(x, y);
                    let at = Self::centre(grid, k);
                    let d = distance(at, to);
                    if open[k] <= OPEN_M || permeable[k] || d > reach + 100 {
                        continue;
                    }
                    if flood.lake[k] && d <= reach {
                        raise[k] = Some(flats(k, level));
                        reed[k] = true;
                        if fed[j] && to_segment(at, to, tip) <= CELL / 2 {
                            lanes.push((k, level + LANE_CM));
                        }
                    } else if !flood.lake[k]
                        && height[k] <= level + WET_FLAT_CM
                        && around(grid, k).into_iter().any(|i| flood.lake[i])
                    {
                        reed[k] = true;
                    }
                }
            }
        }
        // The fringe: reeds where the lake is shallow.
        for k in 0..n {
            if flood.lake[k]
                && level_of(k) - height[k] < SHALLOW_REED_CM
                && open[k] > OPEN_M
                && !permeable[k]
            {
                raise[k] = Some(flats(k, level_of(k)));
                reed[k] = true;
            }
        }
        for (k, to) in raise.into_iter().enumerate() {
            if let Some(to) = to {
                height[k] = height[k].max(to);
            }
        }
        for (k, lane) in lanes {
            height[k] = lane;
            reed[k] = false;
        }
        reed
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
            permeable,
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

        let springs: Vec<(usize, u64)> = self
            .springs
            .iter()
            .map(|sp| {
                (
                    index(Self::cell_at(grid, (sp.x, sp.y))),
                    sp.discharge_l_s * 1000,
                )
            })
            .collect();

        // The reeds, read from a flood of the ground as laid: where a
        // course comes into still water it slows and drops its silt, a
        // delta, the wider the more water it brings; a thin fringe where
        // the lake is shallow; the lake's way out stays open.
        let inflows: Vec<(usize, u64)> = inlets
            .iter()
            .zip(&self.inflows)
            .map(|(&i, f)| (i, f.discharge_l_s * 1000))
            .collect();
        let reeds = Self::reeds(
            seed,
            grid,
            &mut height,
            &inlet,
            &inflows,
            &springs,
            &basin,
            &permeable,
        );

        // The first flood: the lakes and the ways down.
        let first = Self::flood(grid, &height, &inlet, &basin, &permeable);

        // A lake's outlet has cut its bed down through its sill: from the
        // lake's last cell on its first way down, the bed falls 10 cm, then
        // 6 m a km walked, so the water falls from the shore on and never
        // lingers on a flat by the lake; read again, the lake narrows to
        // its outlet and the river leaves from its tip.
        let receiver0 = |i: usize| first.routing.receiver[i] as usize;
        let mut cut = false;
        for i in 0..n {
            if !first.lake[i] || first.lake[receiver0(i)] {
                continue;
            }
            let level = i64::from(first.routing.filled[i]);
            let (mut at, mut walked) = (receiver0(i), 0);
            let mut was = i;
            for _ in 0..n {
                if first.lake[at] {
                    break;
                }
                walked += distance(Self::centre(grid, was), Self::centre(grid, at));
                let bed =
                    i32::try_from(level - OUTLET_DROP_CM - OUTLET_FALL_PER_KM * walked / 1000)
                        .expect("small");
                if bed < height[at] {
                    height[at] = bed;
                    cut = true;
                }
                if receiver0(at) == at {
                    break;
                }
                was = at;
                at = receiver0(at);
            }
        }
        let first = if cut {
            Self::flood(grid, &height, &inlet, &basin, &permeable)
        } else {
            first
        };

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
        // A ford finds its river, or the map is refused: dropped without a
        // word, the outlet's two fords left the south-east reached by the
        // gorge's alone (8 December 2026).
        if let Some(&(x, y)) = self.fords.iter().find(|&&p| {
            !reaches.iter().any(|(cells, _)| {
                cells
                    .iter()
                    .any(|&i| distance(Self::centre(grid, i), p) <= FORD_REACH_M)
            })
        }) {
            return Err(format!(
                "the ford at ({x}, {y}) m finds no river within {FORD_REACH_M} m"
            ));
        }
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
                at_shore(&mut stem, |p| first.lake[index(p)]);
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

        // A lake's rim stands over its water but at its one spill, read
        // on the ground as cut: its outlet's channel's first cell out of
        // it, where a river leaves it, else the flood's. Where the rim lies
        // flat at the water's level, its other cells are raised a
        // centimetre, so the water has one way out (the flood's ties are
        // no second outlet).
        for _ in 0..8 {
            let mid = Self::flood(grid, &height, &inlet, &basin, &permeable);
            let (lake_id, lakes) = joined(grid, |i| mid.lake[i]);
            let mut spill = vec![usize::MAX; lakes.len()];
            for stem in &stems {
                let cells: Vec<usize> = stem
                    .nodes
                    .iter()
                    .map(|node| index((node.p.0.div_euclid(cell_mm), node.p.1.div_euclid(cell_mm))))
                    .collect();
                if !mid.lake[cells[0]] {
                    continue;
                }
                if let Some(&c) = cells.iter().find(|&&c| !mid.lake[c] && river[c]) {
                    let id = lake_id[cells[0]];
                    if spill[id] == usize::MAX {
                        spill[id] = c;
                    }
                }
            }
            let mut changed = false;
            for (id, cells) in lakes.iter().enumerate() {
                let level = mid.routing.filled[cells[0]];
                if spill[id] == usize::MAX {
                    spill[id] = cells
                        .iter()
                        .map(|&i| mid.routing.receiver[i] as usize)
                        .filter(|&r| !mid.lake[r])
                        .min()
                        .unwrap_or(usize::MAX);
                } else if height[spill[id]] > level {
                    // The outlet has cut its sill down to the water.
                    height[spill[id]] = level;
                    changed = true;
                }
            }
            for i in 0..n {
                if mid.lake[i] {
                    continue;
                }
                for j in around(grid, i) {
                    let over = mid.routing.filled[j] + 1;
                    if mid.lake[j] && spill[lake_id[j]] != i && height[i] < over {
                        height[i] = over;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        // The marshes: the reeds, never on a channel's bed nor by a lake's
        // way out, which stays open.
        let mut way_out = outlet_bed.clone();
        for stem in stems.iter().filter(|stem| lake_at(stem.nodes[0].p)) {
            for node in &stem.nodes {
                way_out[index((node.p.0.div_euclid(cell_mm), node.p.1.div_euclid(cell_mm)))] = true;
            }
        }
        let way_out: Vec<usize> = (0..n).filter(|&i| way_out[i]).collect();
        let mut marsh: Vec<bool> = (0..n)
            .map(|i| {
                reeds[i]
                    && !first.lake[i]
                    && !river[i]
                    && way_out
                        .iter()
                        .all(|&o| distance(Self::centre(grid, o), Self::centre(grid, i)) > OPEN_M)
            })
            .collect();

        // The second flood, on the ground with its channels: the waters as
        // they lie.
        let last_flood = Self::flood(grid, &height, &inlet, &basin, &permeable);
        let routing = &last_flood.routing;
        let receiver = |i: usize| routing.receiver[i] as usize;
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
        // The springs' ways: each spring's brook down the flood's way,
        // under permeable ground and out again where it leaves it (a
        // resurgence), until a lake, a river, a marsh not its own or the
        // edge. Where it rises (at its spring, at a resurgence) on flat,
        // tight ground it soaks a fen, as far as the ground stays flat; its
        // brook leaves the fen.
        let mut way = vec![false; n];
        let mut fen_of = vec![usize::MAX; n];
        for (k, &(start, _)) in springs.iter().enumerate() {
            let mut at = start;
            let mut under = true;
            for _ in 0..n {
                if last_flood.lake[at] || river[at] || (marsh[at] && fen_of[at] != k) {
                    break;
                }
                if permeable[at] {
                    under = true;
                } else {
                    if under && flat(at) {
                        let centre = Self::centre(grid, at);
                        let mut stack = vec![at];
                        fen_of[at] = k;
                        while let Some(i) = stack.pop() {
                            marsh[i] = true;
                            for j in around(grid, i) {
                                if fen_of[j] == usize::MAX
                                    && !marsh[j]
                                    && !last_flood.lake[j]
                                    && !river[j]
                                    && !permeable[j]
                                    && !channel_by[j]
                                    && distance(Self::centre(grid, j), centre) <= FEN_REACH_M
                                    && flat(j)
                                {
                                    fen_of[j] = k;
                                    stack.push(j);
                                }
                            }
                        }
                    }
                    under = false;
                    way[at] = true;
                }
                if receiver(at) == at {
                    break;
                }
                at = receiver(at);
            }
        }
        // A brook runs where enough tight ground drains, or down a spring's
        // way, on tight ground and out of the marsh; on permeable ground
        // its water runs underground. A brook reaching a marsh ends in its
        // first cell.
        let classify = |marsh: &[bool]| -> Vec<Water> {
            let mut water: Vec<Water> = (0..n)
                .map(|i| {
                    if last_flood.lake[i] {
                        Water::Lake
                    } else if river[i] {
                        Water::River
                    } else if (last_flood.area[i] >= RAIN_BROOK_CELLS || way[i])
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
        // The courses at the shore of the lakes as they lie at last.
        let mut stems = stems;
        for stem in &mut stems {
            at_shore(stem, |p| last_flood.lake[index(p)]);
        }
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
        for (b, hollow) in self.hollows.iter().enumerate() {
            if hollow.lake && !(0..n).any(|i| basin[i] == Some(b) && region.water[i] == Water::Lake)
            {
                return Err(format!(
                    "the basin at ({}, {}) m holds no lake: its rim lets the water out",
                    hollow.x, hollow.y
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
    /// metre, its rivers run on to their lakes' water as the metre draws
    /// it, its camp at the first start's.
    ///
    /// # Errors
    ///
    /// As [`Recipe::region`]; and a river coming into a lake or leaving
    /// one that does not touch its water at the metre.
    pub fn window(&self, seed: u64) -> Result<Window, String> {
        let region = self.region(seed)?;
        let camp = self.camps_on(&region)[0];
        let window = Window::cut_by(seed, &region, (MARGIN_CELLS, MARGIN_CELLS), self.side_m)
            .with_rivers_at_their_lakes()
            .with_camp(camp);
        window.rivers_touch_their_lakes()?;
        Ok(window)
    }
}

/// A river at the shore, neither short of it nor on inside: an outlet
/// from its last node in the lake (`lake`, of a region cell `(x, y)`), a
/// river coming in to its first.
fn at_shore(stem: &mut Stem, lake: impl Fn((i64, i64)) -> bool) {
    let cell_mm = CELL * 1000;
    let wet =
        |node: &course::Node| lake((node.p.0.div_euclid(cell_mm), node.p.1.div_euclid(cell_mm)));
    if wet(&stem.nodes[0]) {
        let out = stem.nodes.iter().position(|node| !wet(node)).unwrap_or(1);
        stem.nodes.drain(..out - 1);
    }
    if let Some(into) = stem.nodes.iter().skip(1).position(wet) {
        stem.nodes.truncate(into + 2);
    }
}

/// `e` to the power of minus `t` per mille, per mille (integers: a
/// series for the fraction, a fixed factor a whole).
fn exp_neg_per_mille(t: i64) -> i64 {
    if t >= 20_000 {
        return 0;
    }
    let (whole, part) = (t / 1000, i128::from(t % 1000));
    let mut term: i128 = 1_000_000_000;
    let mut sum = term;
    for k in 1..=14 {
        term = -term * part / (1000 * k);
        sum += term;
    }
    for _ in 0..whole {
        sum = sum * 367_879_441 / 1_000_000_000;
    }
    i64::try_from(sum / 1_000_000).expect("small")
}

/// The sixth root of `v`, per mille, rounded down.
fn sixth_root_per_mille(v: u64) -> i64 {
    let target = u128::from(v) * 1_000_000_000_000_000_000;
    let (mut lo, mut hi): (u128, u128) = (0, 1_000_000);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if mid.checked_pow(6).is_some_and(|p| p <= target) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    i64::try_from(lo).expect("small")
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
        recipe.plateaus[0].area = "nowhere".to_owned();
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
            let permeable = laid.permeable[i];
            assert!(
                !permeable || region.water[i] != Water::Brook,
                "a brook on permeable ground at {:?}",
                region.grid.xy(i)
            );
        }
        let causse: Vec<i32> = (0..region.grid.len())
            .filter(|&i| {
                laid.permeable[i] && laid.rock[i] != Rock::Chalk && region.water[i] == Water::Land
            })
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
        // C′'s fords lie on its map's outlet (seed 1); its sisters'
        // outlets run elsewhere, up to 2 km away, and their fords would
        // find no river (8 December 2026).
        let mut sisters = c_prime();
        sisters.fords.clear();
        for seed in 1..=8 {
            let recipe = if seed == 1 {
                c_prime()
            } else {
                sisters.clone()
            };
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
            assert_eq!(
                region.stems.len(),
                2,
                "the gorge's river and the outlet, seed {seed}"
            );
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
        // Not pressed in, and away from the rivers: no lake.
        open.hollows[0].depth_m = 0;
        open.hollows[0].x = 600;
        open.hollows[0].y = 5600;
        // No lake, no outlet: its fords would find no river.
        open.fords.truncate(2);
        let why = open.region(1).expect_err("a basin without a lake");
        assert!(why.contains("holds no lake"), "{why}");
    }
}

/// The audit of map C′ against the lead's sketch (D71): the measures the
/// coordinator's audit takes of the sketch, taken of the generated map.
/// Run by hand: `cargo test --release -p sim --lib plan::recipe::audit --
/// --ignored --nocapture`.
#[cfg(test)]
mod audit {
    use super::*;

    #[test]
    #[ignore = "a measure for the lead's report, printed"]
    #[allow(
        clippy::too_many_lines,
        clippy::cast_precision_loss,
        reason = "one table, read top to bottom; metres shown in tenths"
    )]
    fn c_prime_against_the_sketch() {
        let recipe =
            Recipe::parse(include_str!("../../../../content/maps/c-prime.ron")).expect("a recipe");
        let km2 = |cells: usize| cells as f64 * (CELL * CELL) as f64 / 1e6;
        let km = |m: i64| m as f64 / 1000.0;
        let seeds: Vec<u64> = std::env::var("SEEDS").map_or(vec![1, 2, 3], |s| {
            s.split(',').map(|v| v.parse().unwrap()).collect()
        });
        for seed in seeds {
            let laid = recipe.lay(seed);
            let region = recipe.region(seed).expect("the waters hold");
            let grid = region.grid;
            let n = grid.len();
            let at = |i: usize| Recipe::centre(grid, i);
            let h = |i: usize| f64::from(region.height[i]) / 100.0;
            let recv = |i: usize| region.receiver[i] as usize;
            let lake: Vec<bool> = region.water.iter().map(|&w| w == Water::Lake).collect();
            let marsh: Vec<bool> = region.biome.iter().map(|&b| b == Biome::Marsh).collect();
            let level = (0..n)
                .find(|&i| lake[i])
                .map(|i| region.surface[i])
                .unwrap();
            println!("== seed {seed}");
            println!(
                "1. lake level {:.1} m; lake {:.2} km²; marsh {:.2} km²",
                f64::from(level) / 100.0,
                km2(lake.iter().filter(|&&l| l).count()),
                km2(marsh.iter().filter(|&&m| m).count())
            );
            // 2. Where the lake's water leaves the map.
            let edge_of = |mut i: usize| {
                for _ in 0..n {
                    if recv(i) == i {
                        break;
                    }
                    i = recv(i);
                }
                i
            };
            let mut exits: Vec<usize> = (0..n).filter(|&i| lake[i]).map(edge_of).collect();
            exits.sort_unstable();
            exits.dedup();
            for stem in &region.stems {
                let (a, b) = (stem.nodes[0].p, stem.nodes[stem.nodes.len() - 1].p);
                println!(
                    "river from ({:.2}, {:.2}) to ({:.2}, {:.2}) km",
                    km(a.0 / 1000 - 128),
                    km(a.1 / 1000 - 128),
                    km(b.0 / 1000 - 128),
                    km(b.1 / 1000 - 128)
                );
            }
            let outlet = &region.stems[region.stems.len() - 1];
            let cell_mm = CELL * 1000;
            let cell = |p: (i64, i64)| {
                grid.index(
                    i32::try_from(p.0.div_euclid(cell_mm)).unwrap(),
                    i32::try_from(p.1.div_euclid(cell_mm)).unwrap(),
                )
            };
            let in_marsh = outlet.nodes.iter().filter(|nd| marsh[cell(nd.p)]).count();
            let exit = at(exits[0]);
            println!(
                "2. exits of the lake {}: at ({:.2}, {:.2}) km; outlet nodes in marsh {in_marsh}",
                exits.len(),
                km(exit.0),
                km(exit.1)
            );
            // The outlet's first 300 m: ever farther from the shore.
            let shore = nearest(grid, |i| lake[i]).0;
            let mut path: Vec<usize> = outlet.nodes.iter().map(|nd| cell(nd.p)).collect();
            path.dedup();
            let start = path.iter().position(|&c| !lake[c]).unwrap_or(0);
            let mut walked = 0;
            let mut away = Vec::new();
            for pair in path[start..].windows(2) {
                if walked > 300 {
                    break;
                }
                away.push(shore[pair[0]]);
                walked += distance(at(pair[0]), at(pair[1]));
            }
            let farther = away.windows(2).all(|w| w[1] > w[0]);
            println!("2b. outlet's first 300 m from the shore: {away:?} m, ever farther {farther}");
            // 3. Worst climb on the ground along every course.
            let climb = |cells: &[usize]| {
                let mut low = f64::MAX;
                let mut worst = 0.0_f64;
                for &c in cells {
                    low = low.min(h(c));
                    worst = worst.max(h(c) - low);
                }
                worst
            };
            for (k, stem) in region.stems.iter().enumerate() {
                let mut cells: Vec<usize> = stem.nodes.iter().map(|nd| cell(nd.p)).collect();
                cells.dedup();
                let cells: Vec<usize> = cells.into_iter().filter(|&c| !lake[c]).collect();
                println!(
                    "3. river {k}: worst climb {:.1} m; ends in {:?}",
                    climb(&cells),
                    region.water[cell(stem.nodes[stem.nodes.len() - 1].p)]
                );
            }
            for sp in &recipe.springs {
                let start =
                    recipe.cell_of(u32::try_from(sp.x).unwrap(), u32::try_from(sp.y).unwrap());
                let mut way = vec![start];
                let mut i = start;
                while recv(i) != i && !lake[i] && region.water[i] != Water::River {
                    i = recv(i);
                    way.push(i);
                }
                let end = way[way.len() - 1];
                let ends = if lake[end] {
                    "lake".to_owned()
                } else if region.water[end] == Water::River {
                    "river".to_owned()
                } else {
                    format!("edge ({:.2}, {:.2}) km", km(at(end).0), km(at(end).1))
                };
                let first_marsh = way.iter().position(|&c| marsh[c]);
                let sink = way.iter().position(|&c| laid.permeable[c]);
                let rise = sink.and_then(|s| way[s..].iter().position(|&c| !laid.permeable[c]));
                let edge = recipe.edge_distance(0, at(start)).unwrap_or(-1);
                print!(
                    "4/6. spring ({:.2}, {:.2}): {} at {:.2} km from the edge line, h {:.0}; worst climb {:.1} m; ends in {ends}",
                    km(sp.x),
                    km(sp.y),
                    if laid.permeable[start] {
                        "causse"
                    } else {
                        "lowland"
                    },
                    km(edge),
                    h(start),
                    climb(&way)
                );
                if let Some(m) = first_marsh {
                    print!("; first marsh after {m} cells");
                }
                if let Some(s) = sink {
                    let c = way[s];
                    print!(
                        "; 5. sinks at ({:.2}, {:.2}) h {:.0}",
                        km(at(c).0),
                        km(at(c).1),
                        h(c)
                    );
                    if let Some(r) = rise {
                        let c = way[s + r];
                        // What rises: the spring's water and the rain of
                        // every cell draining to it, the chalk's included.
                        let reaches = |mut i: usize| {
                            for _ in 0..n {
                                if i == c {
                                    return true;
                                }
                                if recv(i) == i {
                                    return false;
                                }
                                i = recv(i);
                            }
                            false
                        };
                        let drained = (0..n).filter(|&i| reaches(i)).count();
                        print!(
                            ", rises at ({:.2}, {:.2}) h {:.0} with some {:.0} L/s",
                            km(at(c).0),
                            km(at(c).1),
                            h(c),
                            sp.discharge_l_s as f64 + drained as f64 * RUNOFF_ML_S as f64 / 1000.0
                        );
                    }
                }
                println!();
            }
            // 7. Marsh by the outlet; fens away from the lake.
            let outlet_cells: Vec<usize> = outlet.nodes.iter().map(|nd| cell(nd.p)).collect();
            let by_outlet = (0..n)
                .filter(|&i| {
                    marsh[i] && outlet_cells.iter().any(|&c| distance(at(c), at(i)) <= 150)
                })
                .count();
            let from_lake = nearest(grid, |i| lake[i]).0;
            let fens = (0..n).filter(|&i| marsh[i] && from_lake[i] > 300).count();
            println!(
                "7. marsh cells within 150 m of the outlet {by_outlet}; fens away from the lake {:.3} km²",
                km2(fens)
            );
            // Flows.
            let reaches_lake = |mut i: usize| {
                for _ in 0..n {
                    if lake[i] {
                        return true;
                    }
                    if recv(i) == i {
                        return false;
                    }
                    i = recv(i);
                }
                false
            };
            let catchment = (0..n).filter(|&i| reaches_lake(i)).count();
            let (mut volume, mut deepest, mut cells) = (0_i64, 0_i32, 0_i64);
            for i in (0..n).filter(|&i| lake[i]) {
                let d = region.surface[i] - region.height[i];
                volume += i64::from(d) * CELL * CELL / 100;
                deepest = deepest.max(d);
                cells += 1;
            }
            let outflow = outlet.nodes[0].width;
            let _ = outflow;
            let tight_catchment = (0..n)
                .filter(|&i| reaches_lake(i) && !laid.permeable[i])
                .count();
            let q = 6000.0
                + recipe
                    .springs
                    .iter()
                    .map(|s| s.discharge_l_s as f64)
                    .sum::<f64>()
                + tight_catchment as f64 * RUNOFF_ML_S as f64 / 1000.0;
            println!(
                "flows: lake catchment {:.1} km²; outflow {:.2} m³/s; lake {:.1} Mm³, deepest {:.1} m, mean {:.1} m; renewed in {:.0} jours réels",
                km2(catchment),
                q / 1000.0,
                volume as f64 / 1e6,
                f64::from(deepest) / 100.0,
                volume as f64 / (cells * CELL * CELL) as f64,
                volume as f64 / (q / 1000.0) / 86_400.0
            );
        }
    }
}
