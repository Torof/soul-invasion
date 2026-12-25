//! World content: what things are made of, and where they lie (D15, D27).
//!
//! Content is data, never code: materials with properties, and spawn
//! rules that scatter them over the ground. Qualities of objects will be
//! computed from these properties, never from hard-coded recipes. The
//! server reads the RON files and hands their text to [`Content::from_ron`];
//! this crate never touches a file.
//!
//! Values in the public repository are placeholders, tuned by play; hidden
//! rules live in a private repository (D30).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::hands::Part;
use crate::map::{CHUNK_SIZE, Terrain};
use crate::time::{Calendar, REAL_DAYS_PER_YEAR, Season};
use crate::woods::Habitat;

/// What family a material belongs to. Guides what can be done with it;
/// the properties decide how well.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialKind {
    /// Stone: knapped, hammered, ground.
    Stone,
    /// Wood: cut, split, burnt.
    Wood,
    /// Plant matter: fibres, leaves, berries.
    Plant,
    /// From an animal: hide, bone, meat.
    Animal,
    /// A liquid: water (D57, amended 29 November 2026).
    Liquid,
}

/// What eating a material gives, when it is food.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Food {
    /// Energy of a kilogram, in kilojoules: the one scale all content
    /// shares (D15), so an item gives what its grams are worth.
    pub energy_kj_per_kg: u32,
    /// Days before it spoils, untreated (D16: computed on demand): a
    /// short keeping, written in days (D09: what rots follows the day).
    /// 0 when it keeps seasons.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub keeps_days: u32,
    /// Seasons before it spoils, untreated: a long keeping (nuts, grain,
    /// seeds), written in seasons so it follows the world's cycle when
    /// the calendar is tuned (D09, D15). 0 when it keeps days; never both.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub keeps_seasons: u32,
}

impl Food {
    /// The days it keeps in a cycle of `days_per_cycle` days: its
    /// seasons in whole days when it keeps seasons, else its days.
    #[must_use]
    pub fn days_kept(&self, days_per_cycle: u32) -> u32 {
        if self.keeps_seasons > 0 {
            season_days(self.keeps_seasons, days_per_cycle)
        } else {
            self.keeps_days
        }
    }

    /// The ticks it keeps under `calendar` ([`Food::days_kept`]).
    #[must_use]
    pub fn ticks_kept(&self, calendar: &Calendar) -> u64 {
        u64::from(self.days_kept(calendar.days_per_cycle())) * calendar.ticks_per_day()
    }

    /// Kilojoules in `grams` of it, rounded down.
    #[must_use]
    pub fn energy_kj(&self, grams: u32) -> u32 {
        let kj = u64::from(grams) * u64::from(self.energy_kj_per_kg) / 1000;
        u32::try_from(kj).unwrap_or(u32::MAX)
    }
}

/// How a material looks, for the client. Placeholder graphics: a colour.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    /// `#rrggbb`.
    pub colour: String,
}

impl Material {
    /// What comes of folding a piece of it of its own face (D57, amended
    /// 27 November 2026), a square ([`Material::folded_sides`]).
    #[must_use]
    pub fn folded(&self, fold_suppleness: u8) -> Folded {
        let side = u32::try_from(u64::from(self.area_dm2) * 10_000)
            .unwrap_or(u32::MAX)
            .isqrt();
        self.folded_sides(fold_suppleness, (side, side))
    }

    /// What comes of folding a piece of it `sides` millimetres (D57,
    /// amended 27 November 2026, and 21 December 2026: a piece has its
    /// own size), by what it is: nothing when it is no sheet; a sheet at
    /// least `fold_suppleness` supple takes a hollow, the open box of
    /// the most volume the sheet folds into, its corners turned up by
    /// the height that makes the box largest (geometry: for a square,
    /// 2/27 of its side cubed); a stiffer sheet breaks.
    #[must_use]
    pub fn folded_sides(&self, fold_suppleness: u8, (a, b): (u32, u32)) -> Folded {
        if self.form != Form::Sheet || self.area_dm2 == 0 {
            return Folded::Nothing;
        }
        if self.suppleness < fold_suppleness {
            return Folded::Breaks;
        }
        // In micrometres: the height h of the largest open box of a
        // sheet a × b is ((a + b) − √(a² − ab + b²)) / 6; its volume
        // h (a − 2h)(b − 2h), µm³ to ml.
        let (a, b) = (u128::from(a) * 1000, u128::from(b) * 1000);
        let h = (a + b - (a * a + b * b - a * b).isqrt()) / 6;
        let ml = h * a.saturating_sub(2 * h) * b.saturating_sub(2 * h) / 1_000_000_000_000;
        Folded::Hollow(u32::try_from(ml).unwrap_or(u32::MAX).max(1))
    }

    /// The grams of a sheet of it `mm2` square millimetres: its mass for
    /// its face, in proportion; one at least.
    #[must_use]
    pub fn sheet_g(&self, mm2: u64) -> u32 {
        let face = u64::from(self.area_dm2.max(1)) * 10_000;
        u32::try_from(u64::from(self.mass_g()) * mm2 / face)
            .unwrap_or(u32::MAX)
            .max(1)
    }

    /// Whether a piece of `self` in hand works a piece of `other` loose
    /// (D57, amended 27 November 2026): it has an edge, at least as keen
    /// as `other` is tough, and is the harder of the two.
    #[must_use]
    pub fn works(&self, other: &Material) -> bool {
        self.edge > 0 && self.edge >= other.toughness && self.hardness > other.hardness
    }

    /// Which of two things struck one against the other breaks (D57,
    /// amended 27 November 2026), by what they are: the less tough of
    /// the two, `Some(true)` when it is `self`; neither when they are as
    /// tough, when one has no toughness to speak of (flesh, fruit), or
    /// when the one that would break is supple enough to fold: it gives
    /// under the blow.
    #[must_use]
    pub fn struck_with(&self, other: &Material, fold_suppleness: u8) -> Option<bool> {
        if self.toughness == 0 || other.toughness == 0 || self.toughness == other.toughness {
            return None;
        }
        let mine = self.toughness < other.toughness;
        let broken = if mine { self } else { other };
        (broken.suppleness < fold_suppleness).then_some(mine)
    }

    /// Mass of one piece, in grams.
    // Not generation: content gives masses in kilograms, read once.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::float_arithmetic,
        reason = "values bounded by the world size and the content ranges; values checked non-negative by the surrounding rule; float maths of the simulation, the same result on every run"
    )]
    pub fn mass_g(&self) -> u32 {
        (self.mass_kg * 1000.0).round().clamp(0.0, 1e9) as u32
    }

    /// Whether a pile of it is loose (D57, amended 27 November 2026):
    /// many small things, of which a part may go where the whole would
    /// not. Food, as the arms hold it (D35), and whatever comes in bits.
    #[must_use]
    pub fn loose(&self) -> bool {
        self.food.is_some() || self.form == Form::Bits
    }

    /// Whether it is a liquid (D57, amended 29 November 2026): a thing
    /// only in a hollow, that the hands do not hold.
    #[must_use]
    pub fn liquid(&self) -> bool {
        self.form == Form::Liquid
    }

    /// The journées after the death that its bones lie, in a cycle of
    /// `days_per_cycle` journées: its `bones_seasons` in whole journées; 0
    /// when they never go.
    #[must_use]
    pub fn bones_days(&self, days_per_cycle: u32) -> u32 {
        season_days(self.bones_seasons, days_per_cycle)
    }

    /// The days after it was made that it tears, in a cycle of
    /// `days_per_cycle` days: its `wears_seasons` in whole days when set,
    /// else its `wears_days`; 0 when it never wears.
    #[must_use]
    pub fn days_worn(&self, days_per_cycle: u32) -> u32 {
        if self.wears_seasons > 0 {
            season_days(self.wears_seasons, days_per_cycle)
        } else {
            self.wears_days
        }
    }
}

/// A material: the stuff pieces are made of.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Material {
    /// Content id, `snake_case`, unique.
    pub id: String,
    /// Name shown to players.
    pub name: String,
    /// One sentence shown to players, what it is and what it is for.
    pub description: String,
    /// Family.
    pub kind: MaterialKind,
    /// Mass of one piece as the ground drops it or a body dies into it,
    /// in kilograms; an item then keeps its own grams (D35).
    pub mass_kg: f32,
    /// Hardness, 0 (soft) to 10 (hardest).
    pub hardness: u8,
    /// Does it burn?
    pub flammable: bool,
    /// Can it be eaten?
    pub food: Option<Food>,
    /// How keen its edge is, 0 (none) to 10 (D57): a thing worked with
    /// it comes away when the edge is at least as keen as that thing is
    /// tough, and the stuff harder.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub edge: u8,
    /// How far it bends before it breaks, 0 (not at all) to 10 (D57).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub suppleness: u8,
    /// How it holds together against an edge, a tear, a crumbling, 0
    /// (falls apart) to 10 (D57).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub toughness: u8,
    /// How well the stuff itself keeps water in, 0 (not at all) to 10
    /// (D57, amended 29 November 2026).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub tightness: u8,
    /// The shape of a piece (D57).
    #[serde(default, skip_serializing_if = "Form::is_block")]
    pub form: Form,
    /// The face of a piece that is a sheet, in square decimetres: what a
    /// fold has to make a hollow of. 0 otherwise.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub area_dm2: u32,
    /// The days after it was folded that it tears at its folds and is
    /// gone (D57): a short wear, written in days. 0: not in days (food
    /// spoils by its own keeping).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub wears_days: u32,
    /// The seasons after it was folded that it tears and is gone: a long
    /// wear, written in seasons so it follows the world's cycle (D09).
    /// 0: not in seasons; never both; neither, it never wears.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub wears_seasons: u32,
    /// The journées a piece of it lying on the ground lasts before it is
    /// gone of itself (7 December 2026): a corpse, eaten by scavengers and
    /// rotted. 0: it lasts.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub gone_days: u32,
    /// The seasons after the death that the bones a piece of it leaves
    /// when it is gone lie before they weather away (7 December 2026, D49
    /// amended): a corpse's, one cycle. Written in seasons, so it follows
    /// the world's cycle (D09). 0: it leaves no bones that go.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub bones_seasons: u32,
    /// What a piece broken off it by a blow is made of (D57, amended 27
    /// November 2026), when the break changes what the eye and the hand
    /// find: a nodule of flint breaks into keen flint. None: its pieces
    /// are of itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breaks_into: Option<String>,
    /// How it looks.
    pub look: Look,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if
fn is_zero_u8(n: &u8) -> bool {
    *n == 0
}

/// The shape of a piece of a material (D57): what a body sees of it, and
/// what a fold can make of it. It says what the piece is, never what it
/// is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// A lump: a stone, a bone, a piece of meat.
    #[default]
    Block,
    /// Flat and wide: a bark, a hide, a big leaf.
    Sheet,
    /// Long and stiff: a branch, a log.
    Stick,
    /// Long and limp: fibres.
    Strand,
    /// Many small things together: berries, nuts, small leaves.
    Bits,
    /// No shape of its own (D57, amended 29 November 2026): water. It
    /// exists as a thing only in a hollow; out of one, it is gone.
    Liquid,
}

impl Form {
    #[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if
    fn is_block(&self) -> bool {
        *self == Form::Block
    }
}

/// What comes of folding a piece (D57), computed from what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folded {
    /// Nothing: it is no sheet, or too small a one.
    Nothing,
    /// It breaks: a sheet too stiff to bend. The piece is lost.
    Breaks,
    /// It takes a hollow of so many millilitres, by its face.
    Hollow(u32),
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if
fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

/// A closeness condition: within so many tiles of some terrain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Near {
    /// The terrain to be close to.
    pub terrain: Terrain,
    /// How many tiles away at most (eight-way steps).
    pub within: u32,
}

/// Where a material lies on the ground when the world is created: on a
/// terrain, at a density, and perhaps only near another terrain — flint
/// at the foot of the cliff, berries at the forest's edge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spawn {
    /// The material.
    pub material: String,
    /// On which terrain.
    pub terrain: Terrain,
    /// Pieces per thousand tiles of that terrain (that satisfy `near`);
    /// not read by a rule [`Spawn::by_habitat`].
    #[serde(default)]
    pub per_thousand: u32,
    /// Only near this terrain, if given.
    #[serde(default)]
    pub near: Option<Near>,
    /// The ground's stock of it by the woods' habitat, instead of
    /// `per_thousand` on `terrain` (the dead wood, block 2, lot B1, 13
    /// December 2026): on the grass and the forest's ground alike (the
    /// edge, the copses and the riverside trees stand on grass).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_habitat: Option<ByHabitat>,
    /// The chance, in thousandths a cycle (a cycle counts as a forest
    /// year, as for the crops), that a piece taken comes back to its
    /// place, drawn each journée from the seed once the piece taken is
    /// gone from the world; 0: never (block 2, lot B1). A rule that comes
    /// back also takes its pieces laid back into the ground once no mind
    /// remembers them, out of every camp ([`crate::World::set_remembered`]).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub back_permille_per_cycle: u32,
    /// Grams of the piece it drops: its material's mass, filled when the
    /// content is read ([`Content::from_ron`]), never written in the file.
    #[serde(skip)]
    pub piece_g: u32,
}

/// A spawn rule's stock by habitat ([`Spawn::by_habitat`]): what lies
/// under the trees, at its weight on the ground.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByHabitat {
    /// Kilograms a hectare on the tiles of each habitat; a habitat not
    /// named holds none (the open meadow, a clearing, the camp's opening).
    pub kg_per_ha: BTreeMap<Habitat, u32>,
    /// Kilograms a hectare under the crown of a tree standing in the
    /// meadow (a lone tree, a group by the water), on a tile whose
    /// habitat holds less.
    #[serde(default)]
    pub lone_kg_per_ha: u32,
    /// How far a meadow tree's crown reaches from its trunk, in tiles
    /// (a disc); 16 at most.
    #[serde(default)]
    pub crown_tiles: u32,
}

impl ByHabitat {
    /// The pieces of `piece_g` a thousand tiles that `kg_per_ha` makes
    /// (a hectare is ten thousand tiles), rounded.
    #[must_use]
    pub fn per_thousand(kg_per_ha: u32, piece_g: u32) -> u32 {
        let piece = u64::from(piece_g.max(1));
        u32::try_from((u64::from(kg_per_ha) * 100 + piece / 2) / piece).unwrap_or(u32::MAX)
    }
}

/// How bodies move over the ground (D32).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Movement {
    /// Walking speed on the reference terrain (cost 10), in centimetres
    /// per game second.
    pub walk_speed_cm_per_s: u32,
    /// Cost of crossing one tile of each terrain, 10 being the reference;
    /// `None` cannot be walked. Paths weigh tiles by it and bodies slow
    /// down by it.
    pub terrain_costs: BTreeMap<Terrain, Option<u32>>,
    /// The heaviest load a body walks under, in grams (D35): the load at
    /// which it walks at `speed_percent_at_full_load`.
    pub carry_capacity_g: u32,
    /// What a body holds in its arms with no bag, in grams (D35, amended
    /// 24 November 2026): all it can carry while it has nothing to carry
    /// in. An infant rides on the back and takes nothing from it.
    pub hands_g: u32,
    /// Walking speed at full load, in percent of the unloaded speed.
    pub speed_percent_at_full_load: u32,
    /// How far a body sees, by the terrain it stands on, in tiles on each
    /// axis: a path is searched within that square and no farther (D32).
    pub sight_tiles: BTreeMap<Terrain, u32>,
    /// Tiles a path search may expand at most; past it, the body walks
    /// straight (D32).
    pub path_budget_tiles: u32,
    /// Tiles the path searches of one tick may expand in all; the rest
    /// wait for the next tick, in their lane, in the order they came. The
    /// search at the head of a lane runs even past it, the next tick
    /// repaying the excess (D32).
    pub search_work_per_tick: u32,
    /// The share of that work kept for bodies with a pilot (players), in
    /// percent; the rest goes to the others (NPCs, animals). A lane's
    /// unused share goes to the other (D32).
    pub player_share_percent: u32,
    /// How many legs along obstacles a body walks for one order before it
    /// stops and says it sees no way (D54): after each, it looks again
    /// from where it stands. 1 is the rule before D54: one skirt, then it
    /// stops.
    #[serde(default = "one")]
    pub skirts_per_order: u32,
    /// The metres a real body walks in one hour at its own pace (lot 1c,
    /// 21 December 2026): the world's scale between metres and hours. A
    /// body covers `walk_speed_cm_per_s` over the game seconds of one of
    /// its hours; each metre it walks stands for as many real metres as
    /// make its hour a real hour's walk, so that an hour walked tires and
    /// spends it as a real hour does ([`Movement::walk_scale_permille`]).
    /// Zero: the old world, where a metre walked is a real metre.
    #[serde(default)]
    pub real_walk_m_per_hour: u32,
    /// The sky's light and the sight it gives (1 December 2026). Absent:
    /// the old world, where the night's sight is the day's.
    #[serde(default, deserialize_with = "present")]
    pub light: Option<Light>,
}

/// A thing a body may see, for the law of visibility: its size and its
/// contrast with the ground or the leaves around it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    /// Its size across, in millimetres.
    pub size_mm: u32,
    /// Its difference of luminance with what lies around it, in
    /// thousandths of that luminance.
    pub contrast_permille: u32,
}

/// The sky's light and what a body sees by it ([`crate::sky`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Light {
    /// The light on open ground by the sun's height, in degrees above
    /// (or under) the horizon, rising: thousandths of the decimal
    /// logarithm of lux.
    pub sun_log_lux_by_altitude: Vec<(i32, i32)>,
    /// The sun's and the full moon's highest, in degrees.
    pub noon_altitude_deg: u32,
    /// How fast the sun sinks under the horizon after dusk, in degrees an
    /// hour.
    pub sun_sink_deg_per_hour: u32,
    /// The moon's month from new moon to new moon, in hundredths of a
    /// journée.
    pub moon_month_hundredths: u32,
    /// The full moon's light at the zenith, in thousandths of a lux.
    pub full_moon_milli_lux: u32,
    /// The stars' and the night sky's own glow, in millionths of a lux.
    pub starlight_micro_lux: u32,
    /// The share of the sky's light a forest's canopy lets through to the
    /// ground, in thousandths.
    pub canopy_permille: u32,
    /// The ground's reflectance, in thousandths.
    pub ground_reflectance_permille: u32,
    /// Adrian's constant k, in tenths.
    pub adrian_k_tenths: u32,
    /// A body, a camp, a landmark: what sight by day is measured on.
    pub body: Target,
    /// Fruit among leaves: what the sight of plants and the picking need.
    pub fruit: Target,
    /// How far a hand reaches to pick, in millimetres: fruit seen nearer
    /// than this is picked more slowly, groped for.
    pub reach_mm: u32,
    /// How far a body walking in the dark out of sight of its goal misses
    /// it, in thousandths of the walk, under an open sky (the stars and the
    /// moon keep its heading; Loomis et al. 1993, walking by the body's
    /// sense of its own motion).
    pub astray_open_permille: u32,
    /// The same under the trees, where no sky is seen and the heading is
    /// lost (Souman et al. 2009, walkers in a forest under clouds walked
    /// in circles).
    pub astray_canopy_permille: u32,
    /// How far, in metres, a body lost in the dark near its camp hears its
    /// camp answer its call (1 December 2026): half the effective sweep
    /// width of searchers hearing a shout at night in a beech forest, 306
    /// m (Koester, Gordon, Wells & Tucker, Journal of Search & Rescue 1(1),
    /// the night experiment of 18–19 July 2009); 0: nothing is heard.
    #[serde(default)]
    pub voice_heard_m: u32,
    /// How near its camp, in metres, a body knows where its camp lies even
    /// in the dark (6 December 2026; the project lead: « à tel périmètre
    /// d'un camp, on le voit et on sait où il est… même la nuit »): a
    /// simplification, named, of the home ground one knows by heart (the
    /// lie of the land, the smell of smoke, the sounds of the camp). Within
    /// it, a body in the dark is never lost: it walks to its camp. 0: none.
    #[serde(default)]
    pub camp_known_m: u32,
    /// How far, in millimetres, a walker must see a body (the ground
    /// ahead, as far) to walk at its whole pace (3 December 2026, P3 of
    /// the paths study); seeing less, it walks slower, in proportion, down
    /// to [`Light::pace_slowest_permille`]. Absent: 10 m.
    #[serde(default = "pace_sight_mm")]
    pub pace_sight_mm: u32,
    /// The share of its pace, in thousandths, a walker keeps seeing
    /// nothing at all. Absent: 500.
    #[serde(default = "pace_slowest_permille")]
    pub pace_slowest_permille: u32,
    /// The light under which the dark is feared, in lux (the falling
    /// light, 17 December 2026): walkers rated their safety by day and by
    /// night on the same paths, and above some 50 lux the night was rated
    /// as the day (Boyce, Eklund, Hamilton & Bruno 2000, *Lighting
    /// Research and Technology* 32: 79–91). Under it the fear grows to
    /// whole at the dark, where fruit at hand is no longer seen
    /// ([`crate::sky::fear_permille`]). 0: no fear of the dark.
    #[serde(default)]
    pub fear_from_lux: u32,
}

/// [`Light::pace_sight_mm`] when the content does not say it.
fn pace_sight_mm() -> u32 {
    10_000
}

/// [`Light::pace_slowest_permille`] when the content does not say it.
fn pace_slowest_permille() -> u32 {
    500
}

impl Light {
    /// The placeholders of `content/movement.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            sun_log_lux_by_altitude: vec![
                (-18, -4000),
                (-12, -2100),
                (-6, 500),
                (0, 2850),
                (10, 4000),
                (30, 4700),
                (60, 5000),
            ],
            noon_altitude_deg: 50,
            sun_sink_deg_per_hour: 11,
            moon_month_hundredths: 2953,
            full_moon_milli_lux: 300,
            starlight_micro_lux: 2000,
            canopy_permille: 20,
            ground_reflectance_permille: 200,
            adrian_k_tenths: 26,
            body: Target {
                size_mm: 500,
                contrast_permille: 500,
            },
            fruit: Target {
                size_mm: 20,
                contrast_permille: 300,
            },
            reach_mm: 700,
            astray_open_permille: 100,
            astray_canopy_permille: 1000,
            voice_heard_m: 150,
            camp_known_m: 200,
            pace_sight_mm: pace_sight_mm(),
            pace_slowest_permille: pace_slowest_permille(),
            fear_from_lux: 50,
        }
    }

    /// Whether the law is sound (D30's checks).
    fn validate(&self) -> Result<(), ContentError> {
        let rising = self
            .sun_log_lux_by_altitude
            .windows(2)
            .all(|w| w[0].0 < w[1].0);
        if self.sun_log_lux_by_altitude.is_empty()
            || !rising
            || self.moon_month_hundredths == 0
            || self.noon_altitude_deg == 0
            || self.noon_altitude_deg > 90
            || self.canopy_permille > 1000
            || self.ground_reflectance_permille == 0
            || self.ground_reflectance_permille > 1000
            || self.adrian_k_tenths == 0
            || self.body.size_mm == 0
            || self.fruit.size_mm == 0
            || self.reach_mm == 0
        {
            return Err(ContentError::Movement(
                "light: the sun's curve by rising degrees; a month, a noon height up to 90, \
                 a canopy and a reflectance up to 1000, k, sizes and the reach above 0",
            ));
        }
        Ok(())
    }
}

impl Movement {
    /// Cost of a tile of this terrain, `None` when it cannot be walked.
    pub fn cost(&self, terrain: Terrain) -> Option<u32> {
        self.terrain_costs.get(&terrain).copied().flatten()
    }

    /// The real metres a game metre walked stands for, in per mille (lot
    /// 1c): the real body's hour of walk (`real_walk_m_per_hour`) over the
    /// metres a body walks on the reference ground in one of its hours, a
    /// journée being `seconds_per_day` game seconds for 24 of its hours.
    /// 1000 when the content gives no real pace.
    #[must_use]
    pub fn walk_scale_permille(&self, seconds_per_day: u32) -> u64 {
        let game_m_per_hour =
            u64::from(self.walk_speed_cm_per_s) * u64::from(seconds_per_day) / 2_400;
        if self.real_walk_m_per_hour == 0 || game_m_per_hour == 0 {
            return 1000;
        }
        u64::from(self.real_walk_m_per_hour) * 1000 / game_m_per_hour
    }

    /// Walking speed on this terrain, in centimetres per game second;
    /// zero when it cannot be walked.
    pub fn speed_cm_per_s(&self, terrain: Terrain) -> u32 {
        self.cost(terrain)
            .map_or(0, |cost| self.walk_speed_cm_per_s * 10 / cost)
    }

    /// How far a body standing on this terrain sees, in tiles on each
    /// axis; the shortest sight there is for a terrain the content does
    /// not name.
    pub fn sight_tiles(&self, terrain: Terrain) -> u32 {
        self.sight_tiles
            .get(&terrain)
            .copied()
            .unwrap_or_else(|| self.sight_tiles.values().copied().min().unwrap_or(1))
    }

    /// The slowest walking speed on any terrain that can be walked, in
    /// centimetres per game second.
    pub fn slowest_speed_cm_per_s(&self) -> u32 {
        Terrain::ALL
            .iter()
            .map(|&t| self.speed_cm_per_s(t))
            .filter(|&speed| speed > 0)
            .min()
            .unwrap_or(self.walk_speed_cm_per_s)
    }
}

/// 100 in every season: a rate as it is.
fn every_season_100() -> BySeason<u32> {
    BySeason {
        spring: 100,
        summer: 100,
        autumn: 100,
        winter: 100,
    }
}

fn nobody_calm() -> Vec<(u32, u32)> {
    vec![(0, 0)]
}

fn grove_64() -> u32 {
    64
}

fn permille_1000() -> u32 {
    1000
}

fn percent_100() -> u32 {
    100
}

fn reserve_kj_60000() -> u32 {
    60_000
}

fn percent_50() -> u32 {
    50
}

/// « The young first » before the life lot (D58): sixteen.
fn sixteen() -> u32 {
    16
}

/// The skirts for one order before D54 (D54).
fn one() -> u32 {
    1
}

fn percent_20() -> u32 {
    20
}

/// The body's daily rhythm on its hunger felt ([`Needs::hunger_clock`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HungerClock {
    /// The body clock's hour of the least hunger.
    pub low_hour: u32,
    /// The body clock's hour of the most.
    pub high_hour: u32,
    /// From the least to the most, in percent of the mean.
    pub swing_percent: u32,
}

impl Default for HungerClock {
    fn default() -> Self {
        Self {
            low_hour: 8,
            high_hour: 20,
            swing_percent: 17,
        }
    }
}

impl HungerClock {
    /// What the hour makes of a hunger felt, in thousandths, at the body
    /// clock's `hour_milli` (0 to 24,000): the mean less half the swing at
    /// the low hour, more at the high one, a straight line between.
    #[must_use]
    pub fn permille(&self, hour_milli: u64) -> u32 {
        let low = u64::from(self.low_hour % 24) * 1000;
        let high = u64::from(self.high_hour % 24) * 1000;
        let half = u64::from(self.swing_percent.min(200)) * 5;
        let up = (high + 24_000 - low) % 24_000;
        let since = (hour_milli % 24_000 + 24_000 - low) % 24_000;
        if up == 0 {
            return 1000;
        }
        let risen = if since <= up {
            2 * half * since / up
        } else {
            2 * half * (24_000 - since) / (24_000 - up)
        };
        u32::try_from(1000 - half + risen).unwrap_or(1000)
    }
}

fn liver_kj_1600() -> u32 {
    1600
}

fn liver_empties_rothman() -> Vec<(u32, u32)> {
    vec![(22, 667), (46, 1000)]
}

fn days_2() -> u32 {
    2
}

fn percent_56() -> u32 {
    56
}

fn percent_70() -> u32 {
    70
}

/// A value for each season (D09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BySeason<T> {
    /// In spring.
    pub spring: T,
    /// In summer.
    pub summer: T,
    /// In autumn.
    pub autumn: T,
    /// In winter.
    pub winter: T,
}

impl<T: Copy> BySeason<T> {
    /// The value for `season`.
    pub fn get(&self, season: Season) -> T {
        match season {
            Season::Spring => self.spring,
            Season::Summer => self.summer,
            Season::Autumn => self.autumn,
            Season::Winter => self.winter,
        }
    }
}

/// The clock a store of the body is measured on (lot 1d, 22 December 2026):
/// the clock of its own real time constant. What empties in hours or a day
/// lives on the body's (a journée is a day); what empties in weeks or
/// months, on the season's (a game season is a real one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Clock {
    /// The body's: a journée of the game is a real day.
    #[default]
    Body,
    /// The season's: a season of the game is a real season.
    Season,
}

/// How a body's needs and vitality evolve (D34). Every rate is in points
/// of a 0–100 gauge per game day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Needs {
    /// Where night begins, in percent of the day, by season: the day
    /// starts at dawn, and summer's light lasts longer (D09).
    pub night_from_percent: BySeason<u32>,
    /// Hunger rises this much per day; with `kj_per_hunger_point`, what
    /// a body burns a day, in kilojoules: its need.
    pub hunger_per_day: u32,
    /// Thirst rises this much per day (D34, amended 13 November 2026); the
    /// gauge runs from no water lost (0) to the water loss that kills
    /// (100: lot S1, 15 December 2026).
    pub thirst_per_day: u32,
    /// The thirst, in points, from which its body weakens (lot S1, 15
    /// December 2026): whole below, then its pace falls in a straight line
    /// to nothing at the gauge's top. 100 when absent: never weaker.
    #[serde(default = "hundred")]
    pub thirst_weak_from: u32,
    /// Thirst's rate by season, in percent of `thirst_per_day`: faster in
    /// the heat (D45). All 100 when absent.
    #[serde(default = "every_season_100")]
    pub thirst_heat_percent: BySeason<u32>,
    /// Thirst's rate while walking or working, in percent of the rest's.
    /// 100 when absent.
    #[serde(default = "percent_100")]
    pub thirst_effort_percent: u32,
    /// What a grown body burns walking, on top of the day's need, in
    /// joules a metre walked (D50, amended 24 November 2026: walking costs
    /// energy); a smaller body by its size. 0 when absent: walking is
    /// free.
    #[serde(default)]
    pub walk_j_per_m: u32,
    /// What a full load (the carry capacity) adds to the walk's cost, in
    /// per cent of it; in proportion below (D61, amended 1 December 2026:
    /// one effort drives the energy, the thirst and the tiredness). 0 when
    /// absent.
    #[serde(default)]
    pub walk_load_percent: u32,
    /// What a body burns at rest, awake or asleep, in per cent of its day's
    /// need: its resting metabolism; each effort adds to it by its
    /// intensity, the walk by `walk_j_per_m`, gathering and work with the
    /// hands by the hour (D61, amended 1 December 2026). 100 when absent:
    /// the day's need is burnt whatever the body does, as before.
    #[serde(default = "percent_100")]
    pub rest_burn_percent: u32,
    /// What an hour of gathering adds for a grown body, in kilojoules; a
    /// smaller body by its size. 0 when absent.
    #[serde(default)]
    pub gather_kj_per_hour: u32,
    /// What an hour of work with the hands adds, as `gather_kj_per_hour`.
    #[serde(default)]
    pub hands_kj_per_hour: u32,
    /// Thirst follows what the body burns (D61, amended 1 December 2026):
    /// `thirst_per_day` at the rate of its whole day's need, less at rest,
    /// more at effort, the same effort as the energy's, and
    /// `thirst_effort_percent` unread. False when absent: thirst rises by
    /// `thirst_effort_percent` while walking or working, as before.
    #[serde(default)]
    pub thirst_by_burn: bool,
    /// What the gut passes on of what was eaten, in kilojoules a game hour
    /// (D61, amended 1 December 2026), a steady rate till the stomach is
    /// empty (lot 1d, last round, 22 December 2026,
    /// [`crate::Condition::gut_passes_j`]; the energy enters the body as
    /// it passes), so a body holds food in its
    /// gut for a time after a meal,
    /// and its store of sugar is made again fast only then
    /// ([`Tiredness::refill_fed_kj_per_hour`]). 0 when absent: no gut kept,
    /// and the body counts as fed always, as before the gut was kept.
    #[serde(default)]
    pub gut_kj_per_hour: u32,
    /// What a grown body's stomach holds full, in grams, to its size (lot
    /// 1b, 22 December 2026): a meal ends when it is full, and it empties
    /// at the gut's steady rate (lot 1d). 0 when absent: no stomach kept, a meal bounded by
    /// what the reserve misses alone.
    #[serde(default)]
    pub stomach_g: u32,
    /// The liver's store of sugar, full, in kilojoules for a grown body,
    /// to its size (lot S2, 16 December 2026): what feeds the brain
    /// between meals, refilled by what the gut passes on, spent in about
    /// two days without food ([`Needs::liver_empties`]). Apart from the
    /// muscles' store, which only effort spends ([`Tiredness::store_kj`]).
    /// The pressing hunger reads it with the gut
    /// ([`crate::Condition::hunger_felt`]). 1,600 when absent.
    #[serde(default = "liver_kj_1600")]
    pub liver_kj: u32,
    /// How the liver's store of sugar empties without food (felt hunger,
    /// 23 December 2026): the hours fasted and the thousandths of the
    /// store gone by then, the measured points (Rothman et al. 1991: two
    /// thirds gone at 22 hours, empty near 46; a third overnight follows).
    /// The body reads it from its liver's state, never from a clock: the
    /// rate is the slope of the stretch its store stands in, to what it
    /// burns. The straight lines between the points are réglé. Before, the
    /// brain drew it in a straight line in 20 hours (`brain_kj_per_day`).
    /// Rothman's points when absent.
    #[serde(default = "liver_empties_rothman")]
    pub liver_empties: Vec<(u32, u32)>,
    /// The body's daily rhythm on the hunger it feels (felt hunger, 23
    /// December 2026; Scheer, Morris and Shea 2013: lowest near 8, highest
    /// near 20, whatever the last meal, 17 % apart). On the body clock of
    /// the sleep law ([`Sleep::hour_milli`]); the straight lines between
    /// the two hours are réglé. Scheer's when absent.
    #[serde(default)]
    pub hunger_clock: HungerClock,
    /// The days of its own need a body burns with its liver empty for its
    /// ketosis to be whole (lot S2; Cahill 2006: ketosis sets in over two
    /// to three days of fasting, the liver empty after the first). 2 when
    /// absent; 0: no ketosis.
    #[serde(default = "days_2")]
    pub ketosis_days: u32,
    /// What is left of the pressing hunger felt when its ketosis is whole,
    /// in percent: the dulling lowers it from its peak toward the ordinary
    /// level before a meal, never to nothing (Solianik et al. 2016: 43 of
    /// 100 before the fast against 77 at 48 hours, 43/77; Bollinger and
    /// Lappalainen et al. 1990 in Johnstone 2007: hunger in a fast is back
    /// at its level of before on the fourth to fifth day). The measured
    /// spread is 56 to 100 (no fall at all in Silverstone's and
    /// Johnstone's obese fasters). 56 when absent.
    #[serde(default = "percent_56")]
    pub hunger_dulled_floor_percent: u32,
    /// Cold rises this much per day of night, without warmth.
    pub cold_per_day_at_night: u32,
    /// The night's cold by season, in percent of `cold_per_day_at_night`:
    /// mild summer nights, cold winter ones (24 November 2026). All 100
    /// when absent.
    #[serde(default = "every_season_100")]
    pub cold_season_percent: BySeason<u32>,
    /// Cold falls this much per day of daylight.
    pub cold_relief_per_day: u32,
    /// Fatigue rises this much per day awake.
    pub fatigue_per_day_awake: u32,
    /// Fatigue falls this much per day asleep.
    pub rest_per_day_asleep: u32,
    /// Vitality lost per day while cold is at its maximum.
    pub freezing_per_day: u32,
    /// Vitality regained per day when fed, warm enough and rested.
    pub vitality_regain_per_day: u32,
    /// Kilojoules of food that relieve one point of hunger.
    pub kj_per_hunger_point: u32,
    /// The fat reserve of a body, full, in kilojoules (lot 3): what it
    /// burns comes out of it, what it eats goes back in. 60,000 when
    /// absent.
    #[serde(default = "reserve_kj_60000")]
    pub reserve_kj: u32,
    /// The clock the fat reserve's own time lives on (lot 1d, 22 December
    /// 2026): each store of the body is measured on the clock of its real
    /// time constant. The fat empties in weeks and refills over months, so
    /// on the season's clock its size in the game is `reserve_kj`, the real
    /// body's, times the season's scale ([`Needs::reserve_scale_ppm`]).
    /// The body's clock when absent: `reserve_kj` as it is, as before.
    #[serde(default)]
    pub reserve_clock: Clock,
    /// A thinning body burns less (model B, 23 December 2026): what its
    /// resting burn has lost, in percent, once it has spent
    /// `thrift_at_spent_permille` of its fat (Keys et al. 1950; Dulloo and
    /// Jacquet 1998: the economy follows the fat lost); a straight line
    /// from a full reserve to there (réglé), and no further beyond. 0 when
    /// absent: a body burns the same at any fat.
    #[serde(default)]
    pub thrift_percent: u32,
    /// The share of its fat spent, in thousandths, at which a body's
    /// thrift is whole. 1000 when absent.
    #[serde(default = "permille_1000")]
    pub thrift_at_spent_permille: u32,
    /// The muscle a grown man can still burn, in kilojoules (model B): a
    /// third of his lean mass (Dulloo and Jacquet 1999), to a body's size.
    /// With `last_fat_kj` its last reserve, spent once the fat above the
    /// healthy floor (`reserve_kj`) is, and whose end is its death. 0 when
    /// absent.
    #[serde(default)]
    pub muscle_kj: u32,
    /// The fat a grown man keeps under the healthy floor, in kilojoules
    /// (model B; Friedl et al. 1994, Dulloo and Jacquet 1999): burnt at
    /// the end with the muscle, to a body's own fat (its age and sex, as
    /// `reserve_kj`). 0 when absent.
    #[serde(default)]
    pub last_fat_kj: u32,
    /// What a kilo of body fat holds, in kilojoules, and a kilo of the
    /// lean mass burnt with the last reserve (the figures `reserve_kj`,
    /// `muscle_kj` and `last_fat_kj` were counted with): they turn what a
    /// body lacks into the weight it lost ([`Needs::weight_lost_ppm`]).
    /// 0 when absent: no weight read, a body never under its own.
    #[serde(default)]
    pub fat_kj_per_kg: u32,
    /// See `fat_kj_per_kg`.
    #[serde(default)]
    pub lean_kj_per_kg: u32,
    /// Under this share of its reserve, in percent, a body is thin. 50
    /// when absent.
    #[serde(default = "percent_50")]
    pub thin_percent: u32,
    /// Under this share, it is weak: it walks and works slower. 20 when
    /// absent.
    #[serde(default = "percent_20")]
    pub weak_percent: u32,
    /// A weak body's pace, walking and working, in percent of its own.
    /// 70 when absent.
    #[serde(default = "percent_70")]
    pub weak_pace_percent: u32,
    /// How needs, pace and strength go with age and sex, and the carried
    /// infant (lot 3 B). Absent: every body as a grown man.
    #[serde(default)]
    pub ages: Ages,
    /// Births, background deaths and kinship (lot 3 C, D49). Absent: a
    /// world where nobody is born, couples or dies of anything but want;
    /// and even present, it plays only in a world whose `life` is on.
    #[serde(default)]
    pub life: Life,
    /// The trials, selection and imitation of the brains (D50). Absent:
    /// nobody tries anything nor copies anybody.
    #[serde(default)]
    pub trials: Trials,
    /// The rules of thought that keep a mind light (D53). Absent: the
    /// placeholders of `content/needs.ron`.
    #[serde(default)]
    pub thought: Thought,
    /// The evening fire and the common memory (D55): who tells how much,
    /// who keeps how much, the three states of a place, the hearth's
    /// nights. Absent: no fire, nobody tells nor hears anything.
    #[serde(default)]
    pub fire: Fire,
    /// The evening's third part (D56): at the fire, each present says
    /// what it will do tomorrow, groups form for the places told, a few
    /// go looking. Absent: nobody decides anything, each day is its own.
    #[serde(default)]
    pub decisions: Decisions,
    /// The will tempered and the confidence by activity (D50 amended,
    /// D56): failures borne, a late success weighing more, the temperament
    /// coming back, being listened to. Absent: the will moves by the
    /// trials' fixed steps, and no activity has a confidence.
    #[serde(default)]
    pub temperance: Temperance,
    /// The temperament's dials (decision v3 § 7, lot 2, 19 December
    /// 2026): each body's own patience and fear of losing. Absent: no
    /// discount of what lasts, and a loss weighs as a gain, for all.
    #[serde(default)]
    pub temperament: Temperament,
    /// The trust book (decision v3 piece 9, lot 3a): one trust per person
    /// known, learnt from what one lived with them, and the two uses of it
    /// at the fire (joins weighed by it, questions asked). Absent: every
    /// person read as a stranger, nobody asks.
    #[serde(default)]
    pub trust: Trust,
    /// Company, a need of the body felt at night at the fire (D53, D55,
    /// amended 24 November 2026): how much a night with too few at one's
    /// fire weighs in the notebook. Absent: nobody feels it.
    #[serde(default)]
    pub company: Company,
    /// The dependence count (the children's lot, 3 December 2026): who
    /// fed, carried and lay near each body these last journées, and whom
    /// each fed. Absent: nobody counts.
    #[serde(default)]
    pub dependence: Dependence,
    /// Moving home as a consequence (D50, D53, D56, amended 24 November
    /// 2026): the push felt here, the surprise lived there, the tale that
    /// makes others go and see. Absent: nobody ever moves home.
    #[serde(default)]
    pub moving: Moving,
    /// Food pooled at the hearth (D58, validated by the project lead on 25
    /// November 2026): one reserve a camp, the young fed from it, the
    /// young first, and an innate care for their coming days. Absent:
    /// each eats what it gathers, and a weaned child gathers for itself.
    #[serde(default)]
    pub pooling: Pooling,
    /// The campements (D64): the homes chained within a reach of each
    /// other, and how far from the nearest home one who joins them sets
    /// its hut. Absent: the placeholders of `content/needs.ron`.
    #[serde(default)]
    pub camps: Camps,
    /// The gestures of the hands (D57): how long a cut or a fold takes,
    /// how far around itself a body sees what it may try one on, how many
    /// it tries a day in a trial of its hands. Absent: nobody tries a
    /// gesture.
    #[serde(default)]
    pub hands: Hands,
    /// The refusals of the world remembered as problems (D50 and D57,
    /// amended 26 November 2026). Absent: nothing is remembered as a
    /// problem.
    #[serde(default)]
    pub problems: Problems,
    /// The point of no return and the trips (D53, D56, amended 25
    /// November 2026): away from its camp when the walk home would take
    /// the rest of the light, and each morning away, a body chooses to go
    /// home, to stay out or to go on. Absent: nobody chooses; a body
    /// gathers until night and walks home in the dark, as before.
    #[serde(default)]
    pub trips: Option<Trips>,
    /// The body's tiredness from effort (D61): walking, carrying,
    /// gathering and working with the hands tire the body, short and deep,
    /// rest lowers both, and a tired body walks, gathers and works slower.
    /// Beside the need for sleep (`fatigue_per_day_awake`), which time
    /// awake raises whatever the effort. Absent: no tiredness, as before.
    #[serde(default, deserialize_with = "present")]
    pub tiredness: Option<Tiredness>,
    /// The need for sleep as one law of the body, the same by day and by
    /// night (D34, amended 1 December 2026): the sleep pressure against
    /// the body clock's thresholds. Absent: the old law (a day's rates,
    /// asleep at night by the mind's choice, down at a full gauge).
    #[serde(default, deserialize_with = "present")]
    pub sleep: Option<Sleep>,
    /// What a choice is worth (D61): the gain hoped, less the cost, less
    /// the risk, in per mille of a day of need, weighed at the trip's
    /// choice and by the judge of a trial with the same weights. Absent,
    /// or every weight at zero: the choices are as before.
    #[serde(default)]
    pub worth: Worth,
    /// The mental map (D53, amended 4 December 2026, lot 1: the routes):
    /// its innate capacity. Absent: a map holds its home and nothing more.
    #[serde(default)]
    pub carte: Carte,
    /// Illness as episodes (D49, amended 26 November 2026): a body falls
    /// ill of the gut or of the chest by its age, the season, its camp's
    /// fouling, its hearth's crowd and sick, goes slower a few days, then
    /// heals or dies by its age and its thinness. Absent: the old rule,
    /// a background death drawn by age alone (`life.death_by_age`).
    #[serde(default, deserialize_with = "present")]
    pub illness: Option<Illness>,
    /// Learning causes, its first step: believe without acting (D59): an
    /// ailment lived, or seen in a kin at the fire, leaves an episode of
    /// what the body perceived; one who notices that it comes back cross-
    /// checks its episodes, and what was always there becomes a belief,
    /// told at the fire and copied. Nothing is done from a belief yet.
    /// Absent: nothing is learnt, bit for bit as before.
    #[serde(default, deserialize_with = "present")]
    pub learning: Option<Learning>,
    /// The body's desire and the act for two (the appreciation's lot 4a,
    /// 24 December 2026): a readiness of the body a person wakes, calmed
    /// by the act for a time. Absent: no body desires, bit for bit as
    /// before.
    #[serde(default, deserialize_with = "present")]
    pub desire: Option<Desire>,
    /// The share of a surprise a counted belief takes at once, per mille
    /// (`brain::soi::Known`: the last result weighs more than the old
    /// ones, and fades as every memory does). 0 or absent: none, each
    /// occasion its share of all, bit for bit as before.
    #[serde(default)]
    pub surprise_share_permille: u32,
    /// The search for an absent kin (D56, amended 27 November 2026): a
    /// close one out longer than it is known to stay out is noticed, and
    /// those of its kin moved enough go to the last place they knew it
    /// to be. Absent: nobody notices, bit for bit as before.
    #[serde(default, deserialize_with = "present")]
    pub search: Option<Search>,
    /// What follows what (D76): each mind counts, of what it notes, what
    /// came after what and at which delay, and is recalled it by the
    /// sign; the far moments held are read by the weighing
    /// (`brain::far`). Absent: nothing is counted, nothing is held.
    #[serde(default, deserialize_with = "present")]
    pub sequel: Option<Sequels>,
    /// The objective slot (D60): each mind holds what it is after, for
    /// whom and because of what, one objective active and a few waiting,
    /// and tells when one is born, interrupted, resumed or ended. Absent:
    /// no slot, nothing told, bit for bit as before.
    #[serde(default, deserialize_with = "present")]
    pub objective: Option<ObjectiveSlot>,
    /// The count of what follows (D66): each deed a body's hands keep
    /// from a problem carries a count of the occasions of that problem,
    /// done or not done, followed by the good or the bad; a deed that
    /// does no better than without it, less what it costs, falls; the
    /// count is told at the fire and heard at a weight. Absent: nothing
    /// is counted, bit for bit as before.
    #[serde(default, deserialize_with = "present")]
    pub causes: Option<Causes>,
    /// Doubt and verification (D67): a tale weighed at a decision is
    /// accepted, gone to see, or refused by its doubt, a hundred less its
    /// credit (what one's verifications find of a teller goes into the
    /// trust book, [`Trust`]). Absent: no doubt, nobody goes to see.
    #[serde(default, deserialize_with = "present")]
    pub doubt: Option<Doubt>,
    /// Where one lies (D70, step b of the campement): a body does not lie
    /// on a tile where another lies; a sleeper near one who lies down or
    /// gets up may wake; each mind keeps the spot that serves it by its
    /// count (D66). Absent: none of it, bit for bit as before.
    #[serde(default, deserialize_with = "present")]
    pub place: Option<Place>,
    /// Deaths by beasts (5 December 2026, a law of the world, the
    /// placeholder of the real animals): a body asleep out of its camp at
    /// night may be killed, more alone and far from its camp, much less
    /// in company. Absent: no beast kills, bit for bit as before.
    #[serde(default, deserialize_with = "present")]
    pub beasts: Option<Beasts>,
    /// Pain, a gauge of the body (lot D1, 13 December 2026; the project
    /// lead: « une nouvelle barre, c'est la douleur… une barre
    /// d'intensité »): a wound's pain at its peak and how long it takes
    /// to heal, the gauge the strongest of its wounds, a leg in pain
    /// walking slower, and what a pain costs as it is felt. Absent: no
    /// wound hurts, bit for bit as before.
    #[serde(default, deserialize_with = "present")]
    pub pain: Option<Pain>,
}

/// A burn's depth (lot D1): from what vitality its contact took, its pain
/// at the peak and its healing ([`Pain::burns`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BurnDepth {
    /// From this many vitality points taken by one contact (the heat ×
    /// the time, Moritz and Henriques 1947).
    pub from_points: u32,
    /// Its pain at the peak, 0 to 100 (ten times the physicians' scale).
    pub peak: u32,
    /// The journées it takes to heal.
    pub heal_days: u32,
}

/// Pain (lot D1 and D2, 13 December 2026; the study
/// `content/ai-reserve/review/plan/douleur/douleur-2026-12-13.md`). Every
/// value is a D30 placeholder, named and explained, with its sources, in
/// `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pain {
    /// A burn's depths, the shallowest first, each from more points.
    pub burns: Vec<BurnDepth>,
    /// A wound's pain halves this many times over its healing time.
    pub halvings: u32,
    /// A leg in full pain walks at this share of its pace, in percent;
    /// less pain, less slow.
    pub limp_pace_percent: u32,
    /// The wounds a body keeps at most: a new one takes the place of the
    /// one that hurts least.
    pub wounds_max: u32,
    /// What a pain costs grows as its intensity to this power, in
    /// hundredths, up to its own death at the top of the gauge.
    pub price_exponent_hundredths: u32,
}

impl Pain {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        let depth = |from_points, peak, heal_days| BurnDepth {
            from_points,
            peak,
            heal_days,
        };
        Self {
            burns: vec![depth(1, 30, 5), depth(4, 70, 15), depth(20, 50, 38)],
            halvings: 4,
            limp_pace_percent: 70,
            wounds_max: 3,
            price_exponent_hundredths: 181,
        }
    }

    /// The depth of a burn whose contact took `points`: the deepest it
    /// reaches; `None` under the shallowest.
    #[must_use]
    pub fn burn_depth(&self, points: u32) -> Option<(usize, BurnDepth)> {
        self.burns
            .iter()
            .copied()
            .enumerate()
            .rev()
            .find(|(_, d)| points >= d.from_points)
    }

    fn validate(&self) -> Result<(), ContentError> {
        let ordered = self
            .burns
            .windows(2)
            .all(|w| w[0].from_points < w[1].from_points);
        if self.burns.is_empty()
            || !ordered
            || self
                .burns
                .iter()
                .any(|d| d.from_points == 0 || d.peak == 0 || d.peak > 100 || d.heal_days == 0)
            || self.halvings == 0
            || !(1..=100).contains(&self.limp_pace_percent)
            || self.wounds_max == 0
            || self.wounds_max > 255
            || !(1..=1000).contains(&self.price_exponent_hundredths)
        {
            return Err(ContentError::Needs(
                "pain: burns ordered by points from 1, peaks 1 to 100, heal_days and halvings \
                 above 0, limp_pace_percent 1 to 100, wounds_max 1 to 255, \
                 price_exponent_hundredths 1 to 1000",
            ));
        }
        Ok(())
    }
}

/// Deaths by beasts (5 December 2026; the project lead: « les animaux
/// peuvent tuer : dehors la nuit, seul, loin du camp, c'est dangereux »),
/// the placeholder of the real animals: when they come, they replace this
/// law. Every value is a D30 placeholder, named and explained, with its
/// sources, in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Beasts {
    /// The chance, in millionths, that a body asleep at night, alone and
    /// far from its camp, is killed in an hour.
    pub ppm_per_hour: u32,
    /// What company leaves of it, in thousandths: another body not an
    /// infant within `company_tiles`.
    pub company_permille: u32,
    /// What lying near its camp leaves of it, in thousandths: out of its
    /// camp, but within `far_minutes` of it.
    pub near_permille: u32,
    /// Within this many tiles of its home, a body lies in its camp: no
    /// beast comes.
    pub camp_tiles: u32,
    /// From this many game minutes of walking, straight at the reference
    /// pace, its camp is far.
    pub far_minutes: u32,
    /// Another body within this many tiles is company.
    pub company_tiles: u32,
}

impl Beasts {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            ppm_per_hour: 480,
            company_permille: 100,
            near_permille: 300,
            camp_tiles: 20,
            far_minutes: 30,
            company_tiles: 12,
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.ppm_per_hour > 1_000_000
            || self.company_permille > 1000
            || self.near_permille > 1000
            || self.far_minutes == 0
        {
            return Err(ContentError::Needs(
                "beasts: ppm at most a million, per mille at most 1000, far_minutes above 0",
            ));
        }
        Ok(())
    }
}

/// Doubt and verification (D67; the study
/// `content/ai-reserve/review/vivarium/lot-5/etude-causes-2026-12-02.md`,
/// its §6 and its second step, approved by the project lead on 2 December
/// 2026). Every value is a D30 placeholder, named and explained in
/// `content/needs.ron`.
///
/// Its presence is the switch of the three outcomes and of going to see;
/// what one's verifications find of a teller is the trust book's
/// ([`Trust`], lot 3a, 20 December 2026: before, four numbers here kept
/// a record by teller and activity apart from the reputation).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doubt {}

impl Doubt {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {}
    }
}

/// How long before an occasion a body looks at what it did (D66): the
/// window of a kind of outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Window {
    /// So many game days (journées).
    Journees(u32),
    /// So many seasons of the world's cycle (D09).
    Seasons(u32),
}

/// The count of what follows (D66; the study
/// `content/ai-reserve/review/vivarium/lot-5/etude-causes-2026-12-02.md`,
/// its first step, approved by the project lead on 2 December 2026).
/// Every value is a D30 placeholder, named and explained in
/// `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Causes {
    /// The occasions each side of a count (done, not done) needs before
    /// the count may make its thing fall (the study's *m*).
    pub each_side: u32,
    /// The counts a body tells at a fire, at most.
    pub told_per_night: u32,
    /// The window of each problem's occasion, by its refusal: a deed done
    /// that long before the occasion or less was done for it. A problem
    /// without a window counts nothing.
    pub windows: Vec<(String, Window)>,
    /// A deed neither done again nor heard of counts whole this many
    /// seasons from its last renewal, then at half for `half_seasons`
    /// more, then is forgotten (D59's law for a belief).
    pub whole_seasons: u32,
    /// See `whole_seasons`.
    pub half_seasons: u32,
}

impl Causes {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            each_side: 3,
            told_per_night: 2,
            windows: vec![
                ("full".to_owned(), Window::Seasons(1)),
                ("thirst".to_owned(), Window::Seasons(1)),
                ("cold".to_owned(), Window::Journees(1)),
                ("hunger".to_owned(), Window::Seasons(1)),
            ],
            whole_seasons: 4,
            half_seasons: 4,
        }
    }

    /// The window of the refusal `refusal`, in game days, in a cycle of
    /// `days_per_cycle` days; `None` when it has none.
    #[must_use]
    pub fn window_days(&self, refusal: &str, days_per_cycle: u32) -> Option<u32> {
        self.windows
            .iter()
            .find(|(r, _)| r == refusal)
            .map(|(_, w)| match *w {
                Window::Journees(d) => d,
                Window::Seasons(s) => season_days(s, days_per_cycle),
            })
    }

    /// The days a count counts whole, and in all, without renewal, in a
    /// cycle of `days_per_cycle` days.
    #[must_use]
    pub fn whole_days(&self, days_per_cycle: u32) -> (u32, u32) {
        let whole = season_days(self.whole_seasons, days_per_cycle).max(1);
        (
            whole,
            whole + season_days(self.half_seasons, days_per_cycle),
        )
    }

    fn validate(&self) -> Result<(), ContentError> {
        let windows = self.windows.iter().all(|(_, w)| match *w {
            Window::Journees(d) => (1..=400).contains(&d),
            Window::Seasons(s) => (1..=8).contains(&s),
        });
        if !(1..=20).contains(&self.each_side)
            || self.told_per_night > 8
            || !windows
            || self.whole_seasons == 0
        {
            return Err(ContentError::Needs(
                "causes: each_side 1 to 20, told_per_night at most 8, \
                 windows of 1 to 400 journées or 1 to 8 seasons, whole_seasons at least 1",
            ));
        }
        Ok(())
    }
}

/// The objective slot (D60; the project lead, 28 November 2026: "le
/// principe d'objectif dans une case du cerveau, la case objectif, et
/// tout le reste rentre dedans"). Its first step sets the slot around the
/// brain as it is: every decision enters it with its root and where its
/// means comes from, and nothing is decided by it yet. Every value is a
/// D30 placeholder, named and explained in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectiveSlot {
    /// Thirst goes through the slot the new way (D60, second step):
    /// water seen, or in a hollow, is drunk by reflex; else the body
    /// walks to a place where it lived its thirst ceasing; else to a
    /// water it noted, seen or heard of; else it walks on and looks.
    /// Nobody is born knowing its camp's water, and nobody walks back to
    /// its camp to find the way to water. False: the written way.
    #[serde(default)]
    pub thirst: bool,
    /// The places where its thirst ceased a mind remembers, at most; the
    /// least lately lived is forgotten first.
    #[serde(default)]
    pub water_places: u32,
}

impl ObjectiveSlot {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            thirst: true,
            water_places: 6,
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.thirst && self.water_places == 0 {
            return Err(ContentError::Needs(
                "objective: thirst needs water_places at least 1",
            ));
        }
        if self.water_places > 64 {
            return Err(ContentError::Needs("objective: water_places at most 64"));
        }
        Ok(())
    }
}

/// What follows what (D76; `brain::sequel`): the two bounds of a memory
/// that otherwise has no number of ours. Both réglé, named and explained
/// in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sequels {
    /// The things with a size a mind keeps sequels of, and the signs it
    /// keeps of one thing; as many of things with none.
    pub kept: u32,
    /// The far moments a mind holds at once of things with a size, and as
    /// many of things with none.
    pub held: u32,
}

/// The search for an absent kin (D56, amended 27 November 2026; the
/// project lead: "people notice that someone is absent from the fire,
/// and go and search the last place they knew her to be"). At the dawn's
/// fire a spouse, a parent or a child out longer than it is known to stay
/// out is noticed; each kin, grown, moved enough, goes to the place the
/// absent said it was going to, or the last place it saw it (O53, 4
/// December 2026: `after_nights` is gone; one kin went, in an order). Every value is a D30
/// placeholder, named and explained in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Search {
    /// The age from which one goes searching, in years.
    pub from_years: u32,
    /// The longest absence a mind keeps of a close one come back, in
    /// nights: out no longer than that, it is not missed.
    pub usual_max_nights: u32,
    /// The seasons after which that longest absence is forgotten.
    pub usual_seasons: u32,
    /// The seasons a mind knows where a close one lives, at another
    /// hearth, without hearing of it again.
    pub lives_seasons: u32,
    /// What a searcher tells of its findings at a fire, at most.
    pub told_per_fire: u32,
    /// The findings a searcher keeps to tell, the last ones.
    pub findings_kept: u32,
    /// The absences a founder has lived before the world began (7
    /// December 2026): absent, a founder hopes for ever until it lives or
    /// hears of a close one dying while away.
    #[serde(default)]
    pub starting: Option<StartingAbsences>,
}

/// The absences a founder remembers having lived (7 December 2026; the
/// project lead: « perdu pendant longtemps et assumé mort », the learnt
/// version): close ones come back after so many nights, by the doubling
/// lengths of a mind's table (1, 2, 3 to 4, 5 to 8, 9 to 16, 17 to 32, 33
/// to 64, 65 and more), and close ones who died while away. Each count is
/// drawn for each founder between `spread_permille`'s two thousandths of
/// it. D30 placeholders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartingAbsences {
    /// A founder holds them from this age, in years.
    pub from_years: u32,
    /// The returns, one count by length, eight.
    pub returns: Vec<u32>,
    /// The deaths while away.
    pub dead: u32,
    /// Each count times a factor drawn between the two, in thousandths.
    pub spread_permille: (u32, u32),
}

impl Search {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            from_years: 16,
            usual_max_nights: 16,
            usual_seasons: 4,
            lives_seasons: 4,
            told_per_fire: 2,
            findings_kept: 4,
            starting: Some(StartingAbsences {
                from_years: 16,
                returns: vec![24, 12, 8, 6, 1, 0, 0, 0],
                dead: 2,
                spread_permille: (500, 1500),
            }),
        }
    }
}

impl StartingAbsences {
    fn validate(&self) -> Result<(), ContentError> {
        if self.returns.len() != 8 {
            return Err(ContentError::Needs(
                "search.starting: returns holds eight counts, one by length",
            ));
        }
        let (low, high) = self.spread_permille;
        if low > high || high > 10_000 || self.dead > 1000 || self.returns.iter().any(|&n| n > 1000)
        {
            return Err(ContentError::Needs(
                "search.starting: counts at most 1,000; spread_permille low to high, at most 10,000",
            ));
        }
        Ok(())
    }
}

/// The body's desire (the appreciation's lot 4a, 24 December 2026; the
/// card `appreciation-etude-globale-2026-12-24.md`, « Lot 4 : point
/// d'arrêt »). A readiness of the body, not a hunger: abstinence creates
/// no need of the tissues (Beach 1956); a body ready and a person
/// perceived or remembered make the desire (the incentive model, Singer
/// and Toates 1987; Toates 2009), and the act calms it for a time. The
/// figures are in `needs.ron`, each with its source or marked réglé.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Desire {
    /// The age a body is grown at, in years: no readiness before, and the
    /// world's act exists only between two bodies that old. A line of
    /// ours, named.
    pub from_years: u32,
    /// The readiness by age: (years, per mille), read between the points,
    /// the first held before and the last after.
    pub by_age_permille: Vec<(u32, u32)>,
    /// The innate strength, drawn even from the seed and the body's id
    /// between these two, per mille of the mean (the spread: réglé).
    pub strength_permille: (u32, u32),
    /// How far the men's mean stands above the women's, per mille of the
    /// draw's standard deviation (Frankenbach et al. 2022).
    pub sexes_apart_permille: u32,
    /// What is left of it while nursing an infant, per mille (réglé).
    pub nursing_permille: u32,
    /// The body's minutes with no desire at all after an act, a man's by
    /// his age: (years, minutes), read between the points, the first
    /// held before and the last after. Empty: none.
    pub nil_minutes_men: Vec<(u32, u32)>,
    /// A woman's, the same form. Empty: none (no time at nil is
    /// established for women).
    pub nil_minutes_women: Vec<(u32, u32)>,
    /// The body's minutes the desire then takes to come back whole.
    pub return_minutes: u32,
    /// The game minutes of the act (réglé).
    pub act_minutes: u32,
    /// What a desire wholly awake is worth calmed, in per mille of a day
    /// of need (réglé, never tuned on births).
    pub worth_permille: u32,
}

impl Desire {
    /// The readiness of a body `age_milli` thousandths of a year old, per
    /// mille: none before it is grown.
    #[must_use]
    pub fn by_age(&self, age_milli: u64) -> u64 {
        if age_milli < u64::from(self.from_years) * 1000 {
            return 0;
        }
        along(&self.by_age_permille, age_milli, 1)
    }

    /// The body's minutes at nil after an act, for a body of `sex` that
    /// old.
    #[must_use]
    pub fn nil_minutes(&self, sex: Sex, age_milli: u64) -> u64 {
        let points = match sex {
            Sex::Male => &self.nil_minutes_men,
            Sex::Female => &self.nil_minutes_women,
        };
        if points.is_empty() {
            return 0;
        }
        along(points, age_milli, 1)
    }

    /// Whether a body that old is grown: the line of the act.
    #[must_use]
    pub fn grown(&self, age_milli: u64) -> bool {
        age_milli >= u64::from(self.from_years) * 1000
    }
}

/// A section read as present when written, without RON's `Some(…)`.
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// Food pooled at the hearth (D58; the project lead, 25 November 2026:
/// « le foyer », everyone who lies down at the camp's evening gathering).
/// One reserve a hearth, at the camp: who comes home puts there what it
/// carries beyond its own store, who is hungry at the camp eats there
/// before it eats its own, the young first. A child is fed by the hearth
/// until `fed_until_years` and does not gather alone. Every value is a
/// D30 placeholder, named and explained in `content/needs.ron`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each a switch of its own step, read from the content"
)]
pub struct Pooling {
    /// Who the hearth feeds is who depends on others by the dependence
    /// count (D69, step 3: no age written; the content's `dependence`
    /// must decide). Absent: false, by `fed_until_years`.
    #[serde(default)]
    pub by_count: bool,
    /// Until this age a child is fed by the hearth and does not gather
    /// alone, without `by_count`. 0 and no `by_count`: nothing is pooled.
    #[serde(default)]
    pub fed_until_years: u32,
    /// « The young first » (the project lead, 25 November 2026, then the
    /// life lot the same day: "les jeunes d'abord" at twelve, no longer at
    /// sixteen): who is younger than this, in years, eats from the
    /// hearth's reserve before the grown, and its coming days are the
    /// young's the grown care for. Absent: sixteen, as before the field.
    #[serde(default = "sixteen")]
    pub young_first_until_years: u32,
    /// The innate care for the young's coming days (the project lead, 25
    /// November 2026, « les jeunes d'abord »): drawn evenly between these
    /// per cent from the run's seed and the body's id, the share of the
    /// young of its hearth's uncovered need a grown body counts in its
    /// own. Absent: (0, 0), nobody cares beyond what it sees hungry.
    #[serde(default)]
    pub care_percent: (u32, u32),
    /// For its own children, its care times this per cent, at most 100.
    #[serde(default)]
    pub own_care_percent: u32,
    /// How many coming days of the young's need the reserve is weighed
    /// against. 0: no care.
    #[serde(default)]
    pub care_days: u32,
    /// The hunger bar (the project lead, 25 November 2026: "avoir très
    /// faim et porter de la nourriture pour les enfants, la garder, ça va
    /// être plus rare, et ça peut être en fonction de la volonté"): under
    /// this per cent of its fat reserve left, a hungry body is very
    /// hungry, and eats the food it carries for its hearth, or from the
    /// reserve despite the young, unless its will keeps it
    /// (`keep_percent_by_will`). 0: nobody is very hungry.
    #[serde(default)]
    pub very_hungry_fat_percent: u32,
    /// Under this per cent of its fat reserve left, a hungry body is
    /// starving and always eats it ("mourir de faim et avoir de la
    /// nourriture, ça personne ne le fera jamais"). 0: nobody starves so.
    #[serde(default)]
    pub starving_fat_percent: u32,
    /// The chance, in per cent by will, that a very hungry body keeps the
    /// hearth's food: (will, per cent), the wills rising.
    #[serde(default)]
    pub keep_percent_by_will: Vec<(u32, u32)>,
    /// The width of a heap of the hearth's reserve, in journées (amended
    /// 26 November 2026, the reserve as heaps): food laid there joins the
    /// heap of the same food whose band of `heap_days` journées it goes
    /// spoiled in, and the whole heap goes at the start of the band's
    /// first journée. 1 (the default, 0 read as 1): each part goes at the
    /// very journée's start it would have gone at alone; more, fewer
    /// heaps, food spoiling up to `heap_days - 1` journées early.
    #[serde(default = "one_day")]
    pub heap_days: u32,
    /// Whether a body knows its hearth's reserve by what it saw of it
    /// (the project lead, 26 November 2026: "no telepathy: a person
    /// knows what is at the camp when she sees it"; the audit of wakes,
    /// step 4): what the reserve held and how many lay in its circle the
    /// last time it saw it, awake at its camp, at the dawn circle, or
    /// laying a heap there itself. False, or absent: its share read from
    /// anywhere, as it is now, the rule before.
    #[serde(default)]
    pub hearth_look: bool,
    /// Whether the young are seen, not their stomach (the project lead,
    /// 26 November 2026; the audit of wakes, step 5): an awake grown body,
    /// or a child past `fed_until_years`, who sees a young one of its
    /// hearth hungry near it feeds it, from what it carries or from the
    /// reserve, and what the reserve keeps for the young counts the
    /// stomach of those it sees at the camp only, a day of need, less
    /// what was seen eaten at the camp, for the others. False, or absent:
    /// nobody feeds another, and the young's stomach is read from
    /// anywhere, the rule before.
    #[serde(default)]
    pub young_seen: bool,
    /// Whether a short giver gives only as its care says (the project
    /// lead, 26 November 2026: "an old man who goes without for his
    /// grandchildren is a story; an old man who ruins himself for any
    /// child of the camp is a defect"): a body hungry, or under
    /// `giver_short_fat_percent` of its fat reserve, feeds a young one
    /// of its hearth on the journées its care draws it to, its care for
    /// a child or grandchild of its own (`own_care_percent`), its care
    /// for any other; under `giver_kin_only_fat_percent`, its own only.
    /// False, or absent: the hunger bar decides for the giver as for its
    /// own meal, the rule before.
    #[serde(default)]
    pub giver_care: bool,
    /// Under this per cent of its fat reserve left, a giver is short
    /// (`giver_care`), as it is when hungry.
    #[serde(default)]
    pub giver_short_fat_percent: u32,
    /// Under this per cent of its fat reserve left, a short giver feeds
    /// its own young only (`giver_care`).
    #[serde(default)]
    pub giver_kin_only_fat_percent: u32,
    /// Under this per cent of its fat reserve left, a starving giver eats
    /// first and feeds no young one, even its own (`giver_care`; the
    /// project lead's hunger bar, 26 November 2026). Absent: no floor.
    #[serde(default)]
    pub giver_starving_fat_percent: u32,
}

/// The default width of a heap of the hearth's reserve: one journée.
fn one_day() -> u32 {
    1
}

/// How hungry a body is by its fat reserve left (D58, amended 25 November
/// 2026, the hunger bar).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HungerTier {
    /// It carries home and leaves the young first, as before.
    Hungry,
    /// It eats the hearth's food or keeps it, by its will.
    VeryHungry,
    /// It eats it, always.
    Starving,
}

impl Pooling {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            by_count: false,
            fed_until_years: 8,
            young_first_until_years: 12,
            care_percent: (0, 100),
            own_care_percent: 200,
            care_days: 2,
            very_hungry_fat_percent: 50,
            starving_fat_percent: 25,
            keep_percent_by_will: vec![(0, 10), (100, 90)],
            heap_days: 1,
            // The switches of the audit of wakes at the rule before.
            hearth_look: false,
            young_seen: false,
            giver_care: false,
            giver_short_fat_percent: 50,
            giver_kin_only_fat_percent: 25,
            giver_starving_fat_percent: 15,
        }
    }

    /// How hungry a body is with `left_percent` of its fat reserve left.
    #[must_use]
    pub fn tier(&self, left_percent: u64) -> HungerTier {
        if left_percent < u64::from(self.starving_fat_percent) {
            HungerTier::Starving
        } else if left_percent < u64::from(self.very_hungry_fat_percent) {
            HungerTier::VeryHungry
        } else {
            HungerTier::Hungry
        }
    }

    /// The chance, in per cent, that a very hungry body of `will` keeps
    /// the hearth's food.
    #[must_use]
    pub fn keep_percent(&self, will: u8) -> u64 {
        if self.keep_percent_by_will.is_empty() {
            return 100;
        }
        along(&self.keep_percent_by_will, u64::from(will) * 1000, 1)
    }

    /// Whether anything is pooled.
    #[must_use]
    pub fn on(&self) -> bool {
        self.by_count || self.fed_until_years > 0
    }

    /// Whether a child that old is fed by the hearth.
    #[must_use]
    pub fn fed(&self, age_milli: u64) -> bool {
        age_milli < u64::from(self.fed_until_years) * 1000
    }

    /// Whether a body that old is among the young the hearth feeds first
    /// (« the young first »): younger than `young_first_until_years`.
    #[must_use]
    pub fn young_first(&self, age_milli: u64) -> bool {
        age_milli < u64::from(self.young_first_until_years) * 1000
    }

    /// Whether anybody cares for the young's coming days.
    #[must_use]
    pub fn cares(&self) -> bool {
        self.on() && self.care_days > 0 && self.care_percent.1 > 0
    }

    /// The care of a body whose draw is `draw` (0 to 1000), in per cent.
    #[must_use]
    pub fn care_at(&self, draw: u64) -> u8 {
        let (lo, hi) = (
            u64::from(self.care_percent.0),
            u64::from(self.care_percent.1),
        );
        let span = hi.saturating_sub(lo);
        u8::try_from(lo + span * draw.min(1000) / 1000).unwrap_or(100)
    }

    fn validate(&self) -> Result<(), ContentError> {
        let (lo, hi) = self.care_percent;
        if lo > hi || hi > 100 {
            return Err(ContentError::Needs(
                "pooling: care_percent (low, high), low at most high, high at most 100",
            ));
        }
        if self.own_care_percent > 1000 || self.fed_until_years > 100 || self.care_days > 100 {
            return Err(ContentError::Needs(
                "pooling: own_care_percent 1000, fed_until_years and care_days 100 at most",
            ));
        }
        if self.giver_short_fat_percent > 100
            || self.giver_kin_only_fat_percent > self.giver_short_fat_percent
            || self.giver_starving_fat_percent > self.giver_kin_only_fat_percent
        {
            return Err(ContentError::Needs(
                "pooling: giver_starving_fat_percent at most giver_kin_only_fat_percent, at most giver_short_fat_percent, at most 100",
            ));
        }
        if self.on()
            && (self.young_first_until_years < self.fed_until_years
                || self.young_first_until_years > 100)
        {
            return Err(ContentError::Needs(
                "pooling: young_first_until_years at least fed_until_years, at most 100",
            ));
        }
        let bar = &self.keep_percent_by_will;
        if self.starving_fat_percent > self.very_hungry_fat_percent
            || self.very_hungry_fat_percent > 100
            || !bar.windows(2).all(|p| p[0].0 < p[1].0)
            || !bar.iter().all(|p| p.0 <= 100 && p.1 <= 100)
            || (self.very_hungry_fat_percent > self.starving_fat_percent && bar.is_empty())
        {
            return Err(ContentError::Needs(
                "pooling: starving_fat_percent at most very_hungry_fat_percent, at most 100; \
                 keep_percent_by_will given when there is a very hungry tier, its wills \
                 rising, every value at most 100",
            ));
        }
        Ok(())
    }
}

/// The point of no return and the trips (D53, D56, amended 25 November
/// 2026; the project lead: "il faut effectivement qu'ils puissent
/// réfléchir à faire demi-tour, quand c'est nécessaire, mais aussi prendre
/// la décision de dormir sur place et de continuer le voyage"). A body
/// away from its camp chooses, when the walk home would take the rest of
/// the day's light and each morning it wakes away, by its one weighing (5
/// December 2026).
/// The value is a D30 placeholder, named and explained in
/// `content/needs.ron` (6 December 2026: the chances by will of 25
/// November, read no more since the weighing chooses, are gone).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trips {
    /// The start kit's lived returns (step 3 of the core refound, 7
    /// December 2026; a share of the walk since 16 December 2026, the
    /// scalar property of timing): by how much a founder's last walks
    /// home overran what it expected, in thousandths of the walk it
    /// expected, the oldest first; its margin is read from them until its
    /// own returns replace them. Empty: none.
    #[serde(default)]
    pub lived_overruns_permille: Vec<u32>,
    /// The start kit's time for a tile of straight line on ground never
    /// walked (the way home is the way lived, 17 December 2026): what a
    /// founder's walks home took against the straight line, in
    /// thousandths of the time a rested body walks a tile of the
    /// reference ground; a founder holds their mean until its own routes
    /// replace it. Empty: none.
    #[serde(default)]
    pub lived_straight_permille: Vec<u32>,
}

/// The body's tiredness from effort (D61; the project lead, 30 November
/// 2026: "la fatigue monte avec l'effort et redescend avec le repos"; 1
/// December 2026: "plus il se repose et plus ils sont reposés et plus
/// leur productivité augmente"; amended 1 December 2026, evening: every
/// piece from a real cause). Beside the need for sleep, raised by the
/// time awake whatever the effort (`Needs::fatigue_per_day_awake`), effort
/// tires in two ways, each a gauge of its own (0 to 100):
///
/// - **short** fatigue, the breath and the muscles of the moment: it
///   rises with effort and falls fast at rest, fast at first then slower
///   (it loses the same share of itself each minute, `short_rest_minutes`
///   the time it takes to fall to about a third). The walk tires it by
///   the kilometre, as it costs energy (a slow walk unloaded barely tires
///   the breath; a load does);
/// - **deep** fatigue, the store of the day spent: the sugar stored in the
///   muscles and the liver (glycogen). An effort draws `store_effort_percent`
///   of its energy above rest from it (the rest from fat), so it rises as
///   the effort's energy does, the walk by the kilometre. 100 points are
///   the whole store, `store_kj`. It refills at rest, awake or asleep, as
///   it is made again: fast while the body has food in its gut
///   (`refill_fed_kj_per_hour`), slowly fasting
///   (`refill_fasted_kj_per_hour`).
///
/// The body's productivity, its pace walking and its rate gathering and
/// working with its hands, falls smoothly with both, the product of
/// `short_percent` and `deep_percent` (straight lines between their
/// points): no step anywhere. D30 placeholders, named and explained in
/// `content/needs.ron` with their sources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tiredness {
    /// Short fatigue a kilometre walked, unloaded.
    pub short_walk_per_km: u32,
    /// Short fatigue a kilometre walked under a full load (the carry
    /// capacity), on top; in proportion below.
    pub short_load_per_km: u32,
    /// Short fatigue an hour of gathering.
    pub short_gather_per_hour: u32,
    /// Short fatigue an hour of work with the hands (a gesture, D57).
    pub short_hands_per_hour: u32,
    /// At rest, awake or asleep, the minutes short fatigue takes to fall
    /// to about a third (e^-1) of itself.
    pub short_rest_minutes: u32,
    /// The store deep fatigue spends, in kJ: 100 points of it.
    pub store_kj: u32,
    /// The share of an effort's energy above rest drawn from the store,
    /// in per cent.
    pub store_effort_percent: u32,
    /// At rest with food in its gut, the store made again, kJ an hour.
    pub refill_fed_kj_per_hour: u32,
    /// At rest fasting, the store made again, kJ an hour.
    pub refill_fasted_kj_per_hour: u32,
    /// Productivity in per cent by short fatigue: (fatigue, per cent),
    /// in a straight line between.
    pub short_percent: Vec<(u32, u32)>,
    /// Productivity in per cent by deep fatigue, as `short_percent`.
    pub deep_percent: Vec<(u32, u32)>,
    /// The productivity its two curves leave at every thousandth of a
    /// point ([`ReadOnce`]): never in the content's files.
    #[serde(skip)]
    parts: ReadOnce<u16>,
}

/// A curve read once at each of its slots, the first time it is asked:
/// the same integers the curve gives, a lookup where the curve was a walk
/// along its points. The world reads its curves at every tick of every
/// body. A copy starts unread (its curves may be changed); two tables
/// are always equal, being of their curves.
#[derive(Default)]
struct ReadOnce<T>(std::sync::OnceLock<Box<[T]>>);

impl<T> ReadOnce<T> {
    /// The table, read from `slot` at each of its `slots` the first time.
    fn get(&self, slots: usize, slot: impl FnMut(usize) -> T) -> &[T] {
        self.0.get_or_init(|| (0..slots).map(slot).collect())
    }
}

impl<T> Clone for ReadOnce<T> {
    fn clone(&self) -> Self {
        Self(std::sync::OnceLock::new())
    }
}

impl<T> PartialEq for ReadOnce<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> Eq for ReadOnce<T> {}

impl<T> std::fmt::Debug for ReadOnce<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ReadOnce")
    }
}

/// A curve's slots in a [`Tiredness`]'s table, from 0 to
/// [`PART_MILLI_MAX`]: the short one's first, then the deep one's.
const PART_SLOTS: usize = 100_001;

/// What a body does, for its tiredness (D61).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exertion {
    /// Walking, carrying `load_permille` of its capacity (at most 1000),
    /// at `m_per_hour` metres a game hour (0 in the world, where the walk
    /// is counted by the metres it walked: [`Tiredness::walk`]).
    Walk {
        /// Its load, in per mille of its capacity.
        load_permille: u32,
        /// Its speed, metres a game hour, for a body weighing its walk.
        m_per_hour: u32,
    },
    /// Gathering.
    Gather,
    /// Working with its hands.
    Hands,
    /// Resting, awake or `asleep`, with food in its gut or not (`fed`).
    Rest {
        /// Asleep?
        asleep: bool,
        /// Food in its gut?
        fed: bool,
    },
}

/// A body's two fatigues from effort, in millionths of a point (D61).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Spent {
    /// Short fatigue, 0 to 100,000,000.
    pub short: u64,
    /// Deep fatigue, 0 to 100,000,000.
    pub deep: u64,
}

/// A point of fatigue in [`Spent`]'s units.
pub const SPENT_POINT: u64 = 1_000_000;

/// The highest [`Tiredness::part_milli`]: a full fatigue.
pub const PART_MILLI_MAX: u64 = 100 * SPENT_POINT / 1000;

impl Tiredness {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            short_walk_per_km: 0,
            short_load_per_km: 18,
            short_gather_per_hour: 20,
            short_hands_per_hour: 15,
            short_rest_minutes: 10,
            store_kj: 8_000,
            store_effort_percent: 15,
            refill_fed_kj_per_hour: 570,
            refill_fasted_kj_per_hour: 115,
            short_percent: vec![(0, 100), (25, 98), (50, 93), (75, 83), (100, 60)],
            deep_percent: vec![(0, 100), (25, 98), (50, 93), (75, 85), (100, 70)],
            parts: ReadOnce::default(),
        }
    }

    /// Its productivity in per mille at `spent`: walking pace, gathering
    /// and working alike, before age, weakness and illness.
    #[must_use]
    pub fn permille(&self, spent: Spent) -> u64 {
        let parts = self.parts.get(PART_SLOTS * 2, |slot| {
            let milli = u64::try_from(slot % PART_SLOTS).expect("small");
            let part = self.part_permille(slot >= PART_SLOTS, milli);
            u16::try_from(part).expect("at most 1000")
        });
        let part = |deep: bool, raw: u64| {
            let milli = Self::part_milli(raw);
            let slot = usize::try_from(milli).expect("small") + usize::from(deep) * PART_SLOTS;
            let read = u64::from(parts[slot]);
            debug_assert_eq!(
                read,
                self.part_permille(deep, milli),
                "a curve changed after its table was read"
            );
            read
        };
        part(false, spent.short) * part(true, spent.deep) / 1000
    }

    /// Where a fatigue `raw` reads its curve ([`Tiredness::part_permille`]),
    /// in thousandths of a point: from 0 to [`PART_MILLI_MAX`].
    #[must_use]
    pub fn part_milli(raw: u64) -> u64 {
        raw.min(100 * SPENT_POINT) / 1000
    }

    /// The productivity in per mille the short fatigue (`deep` false) or
    /// the deep one leaves at `milli` thousandths of a point
    /// ([`Tiredness::part_milli`]): [`Tiredness::permille`] is the product
    /// of the two, over a thousand.
    #[must_use]
    pub fn part_permille(&self, deep: bool, milli: u64) -> u64 {
        let curve = if deep {
            &self.deep_percent
        } else {
            &self.short_percent
        };
        if curve.is_empty() {
            1000
        } else {
            curve_at(curve, milli).min(1000)
        }
    }

    /// Its productivity in per cent at `spent`, as [`Tiredness::permille`].
    #[must_use]
    pub fn percent(&self, spent: Spent) -> u32 {
        u32::try_from(self.permille(spent) / 10).unwrap_or(100)
    }

    /// Deep fatigue from `kj` of effort above rest, in [`Spent`]'s units.
    fn deep_of_kj(&self, kj: u64) -> u64 {
        kj * u64::from(self.store_effort_percent) * SPENT_POINT / u64::from(self.store_kj.max(1))
    }

    /// The two rates of `exertion` an hour, in [`Spent`]'s units (a
    /// millionth of a point): `None` at rest. The walk at its `m_per_hour`,
    /// by the kilometre; the deep one from the effort's energy above rest
    /// (`needs`' `walk_j_per_m`, `gather_kj_per_hour`, `hands_kj_per_hour`).
    #[must_use]
    pub fn per_hour(&self, needs: &Needs, exertion: Exertion) -> Option<(u64, u64)> {
        match exertion {
            Exertion::Walk {
                load_permille,
                m_per_hour,
            } => Some(self.walked(needs, u64::from(m_per_hour) * 1000, load_permille)),
            Exertion::Gather => Some((
                u64::from(self.short_gather_per_hour) * SPENT_POINT,
                self.deep_of_kj(u64::from(needs.gather_kj_per_hour)),
            )),
            Exertion::Hands => Some((
                u64::from(self.short_hands_per_hour) * SPENT_POINT,
                self.deep_of_kj(u64::from(needs.hands_kj_per_hour)),
            )),
            Exertion::Rest { .. } => None,
        }
    }

    /// The two fatigues of `mm` millimetres walked carrying `load_permille`
    /// of its capacity, in [`Spent`]'s units: by the kilometre, the short
    /// one more under a load, the deep one by the walk's energy (more under
    /// a load, `walk_load_percent`).
    #[must_use]
    pub fn walked(&self, needs: &Needs, mm: u64, load_permille: u32) -> (u64, u64) {
        let load = u64::from(load_permille.min(1000));
        let short_per_km =
            u64::from(self.short_walk_per_km) * 1000 + u64::from(self.short_load_per_km) * load;
        let short = short_per_km * SPENT_POINT / 1000 * mm / 1_000_000;
        let j_per_m = u64::from(needs.walk_j_per_m)
            * (100_000 + u64::from(needs.walk_load_percent) * load)
            / 100_000;
        let deep = self.deep_of_kj(j_per_m * mm / 1000) / 1000;
        (short, deep)
    }

    /// `mm` millimetres walked under `load_permille` on `spent` (D61,
    /// amended 1 December 2026): the walk tires by the kilometre.
    pub fn walk(&self, needs: &Needs, spent: &mut Spent, mm: u64, load_permille: u32) {
        let (short, deep) = self.walked(needs, mm, load_permille);
        let max = 100 * SPENT_POINT;
        spent.short = (spent.short + short).min(max);
        spent.deep = (spent.deep + deep).min(max);
    }

    /// What `ticks` of `exertion` add to the two fatigues, a day being
    /// `per_day` ticks, before the ceiling ([`Tiredness::spend`]): `None`
    /// at rest.
    #[must_use]
    pub fn rise(
        &self,
        needs: &Needs,
        exertion: Exertion,
        ticks: u64,
        per_day: u64,
    ) -> Option<(u64, u64)> {
        let per_day = per_day.max(1);
        let (short, deep) = self.per_hour(needs, exertion)?;
        let up = |rate: u64| {
            u64::try_from(crate::div_u128(
                u128::from(rate) * u128::from(ticks) * 24,
                u128::from(per_day),
            ))
            .unwrap_or(u64::MAX)
        };
        Some((up(short), up(deep)))
    }

    /// `ticks` of `exertion` on `spent`, a day being `per_day` ticks: the
    /// effort raises both by their rates; rest lowers the short one by its
    /// share a minute and refills the store, fast fed, slowly fasting.
    /// The same law ticks the world and lets a body weigh a rest (it knows
    /// what rest does to it).
    pub fn spend(
        &self,
        needs: &Needs,
        spent: &mut Spent,
        exertion: Exertion,
        ticks: u64,
        per_day: u64,
    ) {
        let per_day = per_day.max(1);
        let max = 100 * SPENT_POINT;
        if let Some((short, deep)) = self.rise(needs, exertion, ticks, per_day) {
            spent.short = (spent.short + short).min(max);
            spent.deep = (spent.deep + deep).min(max);
            return;
        }
        let fed = matches!(exertion, Exertion::Rest { fed: true, .. });
        // The share lost: `ticks` of `minutes`, a minute a 1,440th of a day.
        let lost = crate::div_u128(
            u128::from(spent.short) * u128::from(ticks) * 1_440,
            u128::from(self.short_rest_minutes.max(1)) * u128::from(per_day),
        );
        spent.short = spent
            .short
            .saturating_sub(u64::try_from(lost).unwrap_or(u64::MAX));
        // The store made again, at its rate an hour.
        let refill = if fed {
            self.refill_fed_kj_per_hour
        } else {
            self.refill_fasted_kj_per_hour
        };
        let made = crate::div_u128(
            u128::from(u64::from(refill)) * 100 * u128::from(SPENT_POINT) * u128::from(ticks) * 24,
            u128::from(self.store_kj.max(1)) * u128::from(per_day),
        );
        spent.deep = spent
            .deep
            .saturating_sub(u64::try_from(made).unwrap_or(u64::MAX));
    }

    fn validate(&self) -> Result<(), ContentError> {
        let good = |curve: &[(u32, u32)]| {
            curve
                .windows(2)
                .all(|p| p[0].0 < p[1].0 && p[0].1 >= p[1].1)
                && curve.iter().all(|p| p.0 <= 100 && p.1 > 0 && p.1 <= 100)
        };
        if !good(&self.short_percent)
            || !good(&self.deep_percent)
            || self.short_rest_minutes == 0
            || self.store_kj == 0
            || self.store_effort_percent > 100
        {
            return Err(ContentError::Needs(
                "tiredness: short_percent and deep_percent by fatigue rising, at most 100, \
                 their per cent 1 to 100 and never rising; short_rest_minutes and store_kj \
                 above 0; store_effort_percent at most 100",
            ));
        }
        Ok(())
    }
}

/// The need for sleep as one law of the body, the same by day and by night
/// (D34, amended 1 December 2026; the project lead: "on ne veut pas dire
/// 'Tiens, là tu fais une sieste'. Jamais."). The two-process model of
/// sleep (Borbély 1982; Daan, Beersma & Borbély 1984): the sleep pressure
/// (the `fatigue` gauge) rises awake towards full and falls asleep towards
/// empty, each by its own time constant; a body falls asleep when the
/// pressure reaches an upper threshold, and wakes when it falls to a lower
/// one, both set by the body clock (circadian), which the light of the day
/// sets. What keeps a body awake raises the threshold: its toil (walking,
/// gathering, working) and its need (hunger, thirst). No hour, no nap, no
/// night is written: a sleep by day comes, or not, of the same law.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sleep {
    /// The body clock's hour at dawn: the clock is set by the light.
    pub dawn_hour: u32,
    /// The body clock's hour at dusk (amended 1 December 2026): the clock
    /// is set by the evening's light as by the morning's, so the body's
    /// night spans the dark, as long as it lasts (Pittendrigh & Daan 1976,
    /// the evening and morning oscillators; Wehr 1991, the body's night
    /// longer in long nights).
    pub dusk_hour: u32,
    /// The pressure's time constant awake, in tenths of the body's hours:
    /// it closes this share (63 %) of its way to full in that time.
    pub rise_tenth_hours: u32,
    /// Its time constant asleep, falling towards empty.
    pub fall_tenth_hours: u32,
    /// The upper threshold by the body clock's hour (0 to 24, rising
    /// hours), in points of the pressure: a body at rest falls asleep at
    /// it.
    pub onset_by_hour: Vec<(u32, u32)>,
    /// The lower threshold lies this many points under the upper one: a
    /// body asleep wakes at it.
    pub wake_gap: u32,
    /// What toil adds to the upper threshold: a body walking, gathering
    /// or working is harder to overcome than one at rest.
    pub toil_points: u32,
    /// What the need (hunger or thirst, the higher, in points) adds to
    /// both thresholds: a hungry or thirsty body falls asleep later and
    /// wakes sooner.
    pub need_points: Vec<(u32, u32)>,
    /// The pressure, in points, at which a body that stands or walks is
    /// overcome where it is (amended 3 December 2026): under it, only a
    /// body lying down falls asleep, at the upper threshold. Exhaustion.
    #[serde(default = "upright_collapse_points")]
    pub upright_collapse_points: u32,
    /// The cold keeps a body awake as hunger and thirst do (the night
    /// weighed, 12 December 2026): the need of [`Sleep::need_points`] is
    /// the highest of hunger, thirst and cold. A cold body falls asleep
    /// later and wakes sooner, near the coldest of the night (Yetish et
    /// al. 2015; Haskell et al. 1981). Absent: false, the cold not read.
    #[serde(default)]
    pub cold_keeps_awake: bool,
    /// The need's part at each of its points, 0 to [`NEED_SLOTS`] − 1
    /// ([`ReadOnce`]): never in the content's files.
    #[serde(skip)]
    needs: ReadOnce<u64>,
}

/// The needs' points read once in [`Sleep`]'s table: a need is 0 to 100
/// points (a gauge); one higher reads its curve.
const NEED_SLOTS: usize = 101;

/// [`Sleep::upright_collapse_points`] when the content does not say it.
fn upright_collapse_points() -> u32 {
    95
}

/// The law of sleep at one hour ([`Sleep::at_hour`]): the same thresholds
/// as [`Sleep::onset_tenths`] and [`Sleep::wake_tenths`] at that hour.
#[derive(Debug, Clone)]
pub struct SleepHour<'a> {
    sleep: &'a Sleep,
    /// The hour's part, in tenths of a point.
    hour: u64,
}

impl SleepHour<'_> {
    /// [`Sleep::need_of`].
    #[must_use]
    pub fn need_of(&self, hunger: u32, thirst_felt: u64, cold: u32) -> u64 {
        self.sleep.need_of(hunger, thirst_felt, cold)
    }

    /// [`Sleep::onset_tenths`] at this hour.
    #[must_use]
    pub fn onset_tenths(&self, toiling: bool, need: u64) -> u64 {
        let toil = if toiling {
            u64::from(self.sleep.toil_points) * 10
        } else {
            0
        };
        self.hour + toil + need
    }

    /// [`Sleep::wake_tenths`] at this hour.
    #[must_use]
    pub fn wake_tenths(&self, need: u64) -> u64 {
        (self.hour + need).saturating_sub(u64::from(self.sleep.wake_gap) * 10)
    }
}

impl Sleep {
    /// The need that keeps a body awake, in tenths of a point: the highest
    /// of its hunger's and its cold's (when the law reads it,
    /// [`Sleep::cold_keeps_awake`]) through [`Sleep::need_points`], and its
    /// thirst as felt, `thirst_felt` thousandths of a point (0 to 100,000,
    /// [`Worth::thirst_felt`]), its share of the curve's top with no elbow
    /// (lot S1, 15 December 2026: before, its gauge through the curve).
    #[must_use]
    pub fn need_of(&self, hunger: u32, thirst_felt: u64, cold: u32) -> u64 {
        let top = curve_at(&self.need_points, 100_000);
        let thirst = top * thirst_felt.min(100_000) / 100_000;
        let need = self.need_tenths(hunger).max(thirst);
        if self.cold_keeps_awake {
            need.max(self.need_tenths(cold))
        } else {
            need
        }
    }

    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            dawn_hour: 6,
            dusk_hour: 18,
            rise_tenth_hours: 182,
            fall_tenth_hours: 42,
            onset_by_hour: vec![
                (0, 44),
                (2, 31),
                (4, 30),
                (5, 46),
                (6, 60),
                (7, 64),
                (9, 71),
                (12, 74),
                (14, 69),
                (15, 69),
                (17, 75),
                (19, 79),
                (21, 77),
                (22, 69),
                (23, 57),
                (24, 44),
            ],
            wake_gap: 50,
            toil_points: 30,
            need_points: vec![(0, 0), (50, 0), (100, 20)],
            upright_collapse_points: upright_collapse_points(),
            cold_keeps_awake: true,
            needs: ReadOnce::default(),
        }
    }

    /// The body clock's hour, in thousandths of an hour (0 to 24,000), at
    /// `tick_of_day` ticks after dawn in a day of `per_day` ticks whose
    /// dark begins at `dusk_tick`: the light sets the clock twice a day,
    /// at dawn to `dawn_hour` and at dusk to `dusk_hour`, and it runs
    /// evenly between, so the body's day spans the light and its night the
    /// dark, however long each is.
    #[must_use]
    pub fn hour_milli(&self, tick_of_day: u64, per_day: u64, dusk_tick: u64) -> u64 {
        let per_day = per_day.max(2);
        let dusk_tick = dusk_tick.clamp(1, per_day - 1);
        let dawn = u64::from(self.dawn_hour) * 1000;
        let dusk = u64::from(self.dusk_hour) * 1000;
        let day_span = (dusk + 24_000 - dawn) % 24_000;
        let night_span = 24_000 - day_span;
        let tick = tick_of_day.min(per_day - 1);
        let hour = if tick < dusk_tick {
            dawn + tick * day_span / dusk_tick
        } else {
            dusk + (tick - dusk_tick) * night_span / (per_day - dusk_tick)
        };
        hour % 24_000
    }

    /// The upper threshold at `hour` (thousandths), in tenths of a point,
    /// for a body that toils or not, with a need of `need` tenths
    /// ([`Sleep::need_of`]).
    #[must_use]
    pub fn onset_tenths(&self, hour: u64, toiling: bool, need: u64) -> u64 {
        let toil = if toiling {
            u64::from(self.toil_points) * 10
        } else {
            0
        };
        curve_at(&self.onset_by_hour, hour) + toil + need
    }

    /// The lower threshold at `hour`, in tenths of a point (none under 0).
    #[must_use]
    pub fn wake_tenths(&self, hour: u64, need: u64) -> u64 {
        (curve_at(&self.onset_by_hour, hour) + need).saturating_sub(u64::from(self.wake_gap) * 10)
    }

    fn need_tenths(&self, need: u32) -> u64 {
        let curve = |need: u32| curve_at(&self.need_points, u64::from(need) * 1000);
        let Some(slot) = usize::try_from(need).ok().filter(|&n| n < NEED_SLOTS) else {
            return curve(need);
        };
        let table = self
            .needs
            .get(NEED_SLOTS, |n| curve(u32::try_from(n).expect("small")));
        debug_assert_eq!(
            table[slot],
            curve(need),
            "the need's curve changed after its table was read"
        );
        table[slot]
    }

    /// The thresholds at `hour` for all the bodies of a tick
    /// ([`Sleep::onset_tenths`], [`Sleep::wake_tenths`]): the hour's part
    /// read once, each need's part once.
    #[must_use]
    pub fn at_hour(&self, hour: u64) -> SleepHour<'_> {
        SleepHour {
            sleep: self,
            hour: curve_at(&self.onset_by_hour, hour),
        }
    }

    /// The pressure `raw` (of `full` at most) after `ticks` awake or
    /// asleep, in a day of `per_day` ticks (24 body hours): a step of the
    /// exponential law, at least a unit while it moves.
    #[must_use]
    pub fn pressure(&self, raw: u64, full: u64, asleep: bool, ticks: u64, per_day: u64) -> u64 {
        let step = |of: u64, tenths: u32| {
            let span = u128::from(per_day.max(1)) * u128::from(tenths.max(1));
            let moved = crate::div_u128(u128::from(of) * u128::from(ticks) * 240, span);
            u64::try_from(moved)
                .unwrap_or(u64::MAX)
                .max(u64::from(of > 0))
        };
        if asleep {
            raw.saturating_sub(step(raw, self.fall_tenth_hours))
        } else {
            let room = full.saturating_sub(raw);
            raw.saturating_add(step(room, self.rise_tenth_hours))
                .min(full)
        }
    }

    /// Whether the law is sound (D30's checks).
    ///
    /// # Errors
    /// A curve out of order or of range, a time constant at 0.
    pub fn validate(&self) -> Result<(), ContentError> {
        let rising = |curve: &[(u32, u32)], last: u32| {
            !curve.is_empty()
                && curve.windows(2).all(|p| p[0].0 < p[1].0)
                && curve.iter().all(|p| p.0 <= last && p.1 <= 100)
        };
        if self.dawn_hour >= 24
            || self.dusk_hour >= 24
            || self.dusk_hour == self.dawn_hour
            || self.rise_tenth_hours == 0
            || self.fall_tenth_hours == 0
            || !rising(&self.onset_by_hour, 24)
            || !rising(&self.need_points, 100)
            || self.wake_gap > 100
        {
            return Err(ContentError::Needs(
                "sleep: dawn_hour and dusk_hour under 24 and apart; time constants above 0; onset_by_hour by rising \
                 hours 0 to 24 and need_points by rising need 0 to 100, points at most 100; \
                 wake_gap at most 100",
            ));
        }
        Ok(())
    }
}

/// What a choice is worth (D61; the project lead, 30 November 2026: before
/// acting, each one weighs what it hopes to gain, what it will cost and
/// what it risks, by what it wants now and in the state it is in, tired or
/// afraid; afterwards it judges with the same weights). In per mille of a
/// day of need, the unit of the family and company weights. Each weight at
/// zero leaves its part out; every weight at zero leaves every choice as
/// before (the will's chance alone). The risk has no weight yet: it comes
/// with fear (the next piece). D30 placeholders, named and explained in
/// `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worth {
    /// How a choice's balance (its worth less going home's, per mille of a
    /// day of need) moves the will's chance, in per cent points:
    /// (balance, points), in a straight line between, rising balance,
    /// through (0, 0). Empty: the frame is off.
    #[serde(default)]
    pub shift_percent_by_permille: Vec<(i32, i32)>,
    /// What an hour of walking costs a rested body, per mille of a day of
    /// need.
    #[serde(default)]
    pub walk_permille_per_hour: u32,
    /// What an hour of walking costs more at full fatigue felt, per mille
    /// of a day of need; in proportion below.
    #[serde(default)]
    pub tired_permille_per_hour: u32,
    /// The need for sleep is felt from this many points (to 100 at
    /// collapse, where it is felt whole): below, the time awake weighs
    /// nothing on a walk. Absent: 100, never felt.
    #[serde(default = "hundred")]
    pub drowsy_from: u32,
    /// The food seen around it weighs this per cent of an hour of the best
    /// plant it sees (the objective's piece, later).
    #[serde(default)]
    pub food_percent: u32,
    /// The family weights (`family`) weigh this per cent in a choice and
    /// in the judge.
    #[serde(default)]
    pub family_percent: u32,
    /// The company weights (`company`, by the body's sociability) weigh
    /// this per cent in a choice and in the judge.
    #[serde(default)]
    pub company_percent: u32,
    /// A minute sat to rest, its thirst felt (0 to 100 points), weighs
    /// this per cent of a minute more at 100 points, in proportion below,
    /// its hunger's urgency added (D61, amended 1 December 2026, then 14
    /// December 2026: summed, no longer the greater). 0: a minute sat is a
    /// minute.
    #[serde(default)]
    pub need_percent: u32,
    /// The thirst, in points, from which a body feels it (15 December
    /// 2026, the osmotic threshold): below, nothing; above, felt in a
    /// straight line to [`Worth::thirst_intolerable`]. 0: felt from the
    /// first point.
    #[serde(default)]
    pub thirst_felt_from: u32,
    /// The thirst, in points, at which it is felt whole, the intolerable
    /// (lot S1, 15 December 2026), and on to the gauge's top. 100 when
    /// absent: felt whole at the top.
    #[serde(default = "hundred")]
    pub thirst_intolerable: u32,
    /// The weight of a risk in the one weighing by the body's will, in
    /// per cent: (will, per cent), in a straight line between, the will
    /// rising (D61, amended 5 December 2026; the project lead: the
    /// cautious count the risk heavier). Empty: 100 for every will.
    #[serde(default)]
    pub risk_percent_by_will: Vec<(u8, u32)>,
}

fn hundred() -> u32 {
    100
}

impl Default for Worth {
    /// Every field as when absent from the content.
    fn default() -> Self {
        Self {
            shift_percent_by_permille: Vec::new(),
            walk_permille_per_hour: 0,
            tired_permille_per_hour: 0,
            drowsy_from: 0,
            food_percent: 0,
            family_percent: 0,
            company_percent: 0,
            need_percent: 0,
            thirst_felt_from: 0,
            thirst_intolerable: hundred(),
            risk_percent_by_will: Vec::new(),
        }
    }
}

impl Worth {
    /// Thirst as felt, in thousandths of a point (0 to 100,000), at
    /// `thirst` thousandths of a point of its gauge (lot S1, 15 December
    /// 2026): nothing below the osmotic threshold
    /// ([`Worth::thirst_felt_from`]: Robertson 1984, Thompson et al.
    /// 1986), then a straight line with the blood's concentration to the
    /// intolerable ([`Worth::thirst_intolerable`], Adolph 1947), felt whole
    /// from there to the gauge's top (`McGee` 1906).
    #[must_use]
    pub fn thirst_felt(&self, thirst: i64) -> i64 {
        let from = i64::from(self.thirst_felt_from) * 1000;
        let whole = i64::from(self.thirst_intolerable.max(self.thirst_felt_from + 1)) * 1000;
        if thirst <= from {
            return 0;
        }
        ((thirst - from) * 100_000 / (whole - from)).min(100_000)
    }

    /// The placeholders of `content/needs.ron` (D30): the frame on, with
    /// the fatigue's weight, the family and the company.
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            shift_percent_by_permille: vec![(-1000, -60), (0, 0), (1000, 60)],
            walk_permille_per_hour: 0,
            tired_permille_per_hour: 60,
            drowsy_from: 80,
            food_percent: 0,
            family_percent: 100,
            company_percent: 100,
            need_percent: 100,
            thirst_felt_from: 10,
            thirst_intolerable: 48,
            risk_percent_by_will: vec![(0, 150), (100, 50)],
        }
    }

    /// Whether the frame weighs the trip's choice.
    #[must_use]
    pub fn on(&self) -> bool {
        !self.shift_percent_by_permille.is_empty()
    }

    /// Whether the judge weighs anything beside the belly.
    #[must_use]
    pub fn judges(&self) -> bool {
        self.on()
            && (self.walk_permille_per_hour > 0
                || self.tired_permille_per_hour > 0
                || self.family_percent > 0
                || self.company_percent > 0)
    }

    /// The fatigue a body feels, 0 to 100: its tiredness, or its need for
    /// sleep past `drowsy_from`, stretched to 100, the greater.
    #[must_use]
    pub fn felt(&self, sleep_points: u32, tired_points: u32) -> u32 {
        let from = self.drowsy_from.min(100);
        let drowsy = if from >= 100 || sleep_points <= from {
            0
        } else {
            (sleep_points.min(100) - from) * 100 / (100 - from)
        };
        drowsy.max(tired_points.min(100))
    }

    /// The per cent points a balance of `permille` moves the chance by.
    #[must_use]
    pub fn shift_percent(&self, permille: i64) -> i64 {
        let curve = &self.shift_percent_by_permille;
        let (Some(first), Some(last)) = (curve.first(), curve.last()) else {
            return 0;
        };
        if permille <= i64::from(first.0) {
            return i64::from(first.1);
        }
        for pair in curve.windows(2) {
            let ((a, va), (b, vb)) = (pair[0], pair[1]);
            let (a, va, b, vb) = (i64::from(a), i64::from(va), i64::from(b), i64::from(vb));
            if (a..b).contains(&permille) {
                return va + (vb - va) * (permille - a) / (b - a);
            }
        }
        i64::from(last.1)
    }

    fn validate(&self) -> Result<(), ContentError> {
        let curve = &self.shift_percent_by_permille;
        if !curve.windows(2).all(|p| p[0].0 < p[1].0)
            || curve.iter().any(|p| p.1.abs() > 100)
            || (!curve.is_empty() && self.shift_percent(0) != 0)
            || self.drowsy_from > 100
            || self.thirst_felt_from >= self.thirst_intolerable
            || self.thirst_intolerable > 100
            || self.walk_permille_per_hour > 1000
            || self.tired_permille_per_hour > 1000
            || self.food_percent > 1000
            || self.family_percent > 1000
            || self.company_percent > 1000
            || self.need_percent > 1000
            || !self
                .risk_percent_by_will
                .windows(2)
                .all(|p| p[0].0 < p[1].0)
            || self
                .risk_percent_by_will
                .iter()
                .any(|p| p.0 > 100 || p.1 > 1000)
        {
            return Err(ContentError::Needs(
                "worth: shift_percent_by_permille's balance rising, its points within 100 \
                 either way, through (0, 0); drowsy_from at most 100; thirst_felt_from under \
                 thirst_intolerable, at most 100; every weight at most 1000",
            ));
        }
        Ok(())
    }
}

impl Trips {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            lived_overruns_permille: vec![0, 0, 0, 0, 20, 64, 115, 199],
            lived_straight_permille: vec![1380, 1500],
        }
    }

    #[allow(
        clippy::unnecessary_wraps,
        clippy::unused_self,
        reason = "every section validates alike; any share is a share"
    )]
    fn validate(&self) -> Result<(), ContentError> {
        Ok(())
    }
}

/// The mental map (D53, amended 4 December 2026; the study
/// `content/ai-reserve/review/vivarium/lot-5/fiche-carte-mentale-2026-12-04.md`,
/// lot 1): the landmarks a body lived (its homes, the waters it drank at,
/// the places it gathered at, the fords it crossed) and the routes it
/// walked between them. Its capacity is an innate limit of the memory, a
/// D30 placeholder named and explained in `content/needs.ron` (no study
/// gives a number of routes: Maguire et al. 2000 show a cost that grows,
/// not a ceiling); past it the landmark or route lived longest ago goes
/// first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carte {
    /// The landmarks a map holds at most, its homes included.
    pub landmarks: u32,
    /// The routes a map holds at most.
    pub routes: u32,
}

impl Carte {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            landmarks: 128,
            routes: 128,
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.landmarks > 4096 || self.routes > 4096 {
            return Err(ContentError::Needs(
                "carte: landmarks and routes at most 4096",
            ));
        }
        Ok(())
    }
}

/// The circumstances a body may note in an episode (D59), each a thing it
/// perceives itself: the code knows how to perceive each, the content
/// says which are noted and of what kind each is.
pub const CLUES: [&str; 19] = [
    "camp",
    "camp_age",
    "season",
    "crowd",
    "cold_night",
    "sick_at_fire",
    "ate",
    "drank",
    "set_off_light",
    "walk",
    "woods",
    "moon",
    "alone",
    "loaded",
    "held",
    "underfoot",
    "asleep",
    "near_cough",
    "drank_kept",
];

/// The kinds of cause a circumstance may be of (D59): recorded with a
/// belief, read by nothing yet (its lever comes in the second step).
pub const CLUE_KINDS: [&str; 10] = [
    "place", "season", "weather", "company", "food", "water", "gesture", "light", "way", "touch",
];

/// Learning causes, its first step: believe without acting (D59; the
/// study `content/ai-reserve/review/vivarium/lot-5/etude-apprentissage-
/// 2026-11-27.md`, approved by the project lead on 27 November 2026).
/// Every value is a D30 placeholder, named and explained in
/// `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Learning {
    /// Each ailment that marks a body, and the problem (a refusal of
    /// `problems.kinds`) it is lived as.
    pub ailments: Vec<(crate::Ailment, String)>,
    /// The circumstances noted in an episode, each a name of [`CLUES`]
    /// and its kind, a name of [`CLUE_KINDS`].
    pub clues: Vec<(String, String)>,
    /// The episodes a problem keeps, at most: the oldest drops off.
    pub episodes_kept: u32,
    /// A camp slept at fewer nights in a row than this is new.
    pub new_camp_nights: u32,
    /// A camp slept at more than this many seasons in a row is old;
    /// between, settled.
    pub old_camp_seasons: u32,
    /// A fire of fewer than this is a few; of `crowd_many` or more, many;
    /// between, some.
    pub crowd_some: u32,
    /// See `crowd_some`.
    pub crowd_many: u32,
    /// A sick body seen at one's fire within this many nights is noted.
    pub sick_seen_nights: u32,
    /// A cough is heard at night by a body lying within this many tiles
    /// of who coughs (D68, amended 3 December 2026). 0: never heard.
    #[serde(default)]
    pub cough_heard_tiles: u32,
    /// A cough heard within this many nights is noted as `near_cough`.
    #[serde(default)]
    pub cough_heard_nights: u32,
    /// The journées over which the kept water drunk is noted as
    /// `drank_kept` (D68, amended 3 December 2026): its window covers the
    /// gut's incubation, or the water would never be suspected.
    #[serde(default)]
    pub kept_water_days: u32,
    /// Noticing is drawn only at a mark whose problem keeps this many
    /// episodes or more.
    pub notice_from: u32,
    /// The chance to notice at a mark with a full list of episodes, by
    /// will (0 to 100, percent): smaller lists in proportion.
    pub notice_percent_by_will: Vec<(u32, u32)>,
    /// A child of its own seen sick weighs the draw this many times.
    pub child_times: u32,
    /// The episodes cross-checked, the latest first, by will: the depth
    /// of the search.
    pub depth_by_will: Vec<(u32, u32)>,
    /// With this many episodes or more side by side, a circumstance
    /// missing from one is still a suspect.
    pub all_but_one_from: u32,
    /// The suspects a belief names, at most: the draw picks among more.
    pub suspects_max: u32,
    /// The episodes without its suspects that make a belief fall.
    pub counter_examples: u32,
    /// A belief counts whole this many seasons from its last renewal…
    pub whole_seasons: u32,
    /// …and at half this many more, then it is forgotten.
    pub half_seasons: u32,
    /// The beliefs a body tells at a fire at most.
    pub told_per_night: u32,
    /// The oral tradition (5 December 2026; the project lead, 1 December:
    /// the start kit's beliefs pass « by tradition, following elders, or
    /// living it »): a belief held at this strength or more, as it holds it
    /// now, is told at the fire in the slots left, whatever its source
    /// (lived, heard, or held from the start kit), once a night a fire for
    /// each belief. It fades in each mind as any belief unless renewed.
    /// Absent: a belief is told only when it comes or is renewed, or
    /// recalled by a cue, as before.
    #[serde(default)]
    pub retold_from_strength: Option<u32>,
    /// The least credit a listener must have in a teller to take its
    /// belief (1 to 100).
    pub copy_credit: u32,
    /// Under this age (years), a listener takes a belief without having
    /// lived its problem: the tradition. Read only without the dependence
    /// count deciding (D69, step 3: then one that depends on others).
    #[serde(default)]
    pub child_years: u32,
    /// Its second step, acting (D59, amended 27 November 2026): a belief
    /// weighs on moves, its lever tried and judged. Absent: believe only.
    #[serde(default, deserialize_with = "present")]
    pub acting: Option<Acting>,
    /// Lost in the dark lived as a problem (1 December 2026): the walk
    /// home that ended lost marks the body, its episode holds what it
    /// perceived of that walk. Absent: getting lost marks nobody.
    #[serde(default, deserialize_with = "present")]
    pub lost: Option<Lost>,
    /// A burn lived as a problem (2 December 2026, the fire lived): the
    /// burn marks the body, its episode holds what it perceived then.
    /// Absent: a burn marks nobody.
    #[serde(default, deserialize_with = "present")]
    pub burn: Option<BurnMark>,
    /// A body killed by a beast, seen, lived as a problem (5 December
    /// 2026): whoever sees the body lying lives the episode of what it
    /// sees of that death. Absent: such a death marks nobody.
    #[serde(default, deserialize_with = "present")]
    pub beast: Option<BeastMark>,
    /// The beliefs the founding people hold at the world's birth (the
    /// project lead, 1 December 2026: "on veut qu'il l'ait appris"):
    /// content, never a rule, each the same record a belief come to by
    /// learning leaves. Empty: nobody holds anything at birth.
    #[serde(default)]
    pub starting: Vec<StartingBelief>,
    /// How far off the truth a founder remembers the lengths it lived
    /// before the world began (2 December 2026; the project lead: roughly
    /// right, varied by person): the light and the night of the day
    /// before, how long each kind bore and kept ripening, each by a factor
    /// drawn for it between the two, in thousandths. Absent: exactly.
    #[serde(default)]
    pub starting_spread_permille: Option<(u32, u32)>,
    /// The fears of the night learnt by their count (P, the night weighed,
    /// 12 December 2026; the project lead's yes of 8 December): the
    /// beliefs of the dark (`lost`) and of the beasts (`beast`) weigh the
    /// share of their occasions that went badly, lived and heard (D66's
    /// count), times what the bad costs, instead of a strength ×
    /// `acting.fear_tenths`. Absent: as before.
    #[serde(default, deserialize_with = "present")]
    pub fears: Option<Fears>,
}

/// The fears of the night learnt by their count ([`Learning::fears`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fears {
    /// What its own death weighs to a body, in cycles of days of need
    /// (a cycle of the calendar's journées × 1,000 per mille). RÉGLÉ
    /// (12 December 2026, the coordinator: a game rule for the project
    /// lead): no field figure prices a life.
    pub death_cycles: u32,
}

impl Fears {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self { death_cycles: 1 }
    }
}

/// Lost in the dark lived as a problem (1 December 2026; the study
/// `content/ai-reserve/review/vivarium/lot-5/etude-risque-noir-2026-12-01.md`).
/// Every value is a D30 placeholder, named and explained in
/// `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lost {
    /// The problem (a refusal of `problems.kinds`) it is lived as.
    pub problem: String,
    /// The circumstances noted in its episode, each a name of [`CLUES`]
    /// and its kind, a name of [`CLUE_KINDS`].
    pub clues: Vec<(String, String)>,
    /// Under this height, in degrees, the sun is low.
    pub low_sun_degrees: i32,
    /// A walk home of this many game minutes or more is far.
    pub far_minutes: u32,
    /// A way home this share under trees or more, in thousandths, runs
    /// under the trees.
    pub woods_permille: u32,
    /// A body carrying this share of what it can carry or more, in
    /// percent, is loaded.
    pub loaded_percent: u32,
    /// The least credit a grown listener who never got lost must have in
    /// a teller to take its belief (1 to 100; the project lead, 1
    /// December 2026: "on l'a dit oralement"); one who lived it needs the
    /// learning's `copy_credit`.
    pub unlived_copy_credit: u32,
}

impl Lost {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            problem: "lost_dark".to_owned(),
            clues: [
                ("set_off_light", "light"),
                ("walk", "way"),
                ("woods", "way"),
                ("moon", "weather"),
                ("alone", "company"),
                ("loaded", "gesture"),
                ("season", "season"),
            ]
            .iter()
            .map(|&(a, b)| (a.to_owned(), b.to_owned()))
            .collect(),
            low_sun_degrees: 10,
            far_minutes: 30,
            woods_permille: 500,
            loaded_percent: 50,
            unlived_copy_credit: 70,
        }
    }
}

/// A burn lived as a problem (2 December 2026, the fire lived; the study
/// `content/ai-reserve/review/vivarium/lot-5/etude-feu-vecu-2026-12-02.md`),
/// on the model of [`Lost`]. Every value is a D30 placeholder, named and
/// explained in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BurnMark {
    /// The problem (a refusal of `problems.kinds`) it is lived as.
    pub problem: String,
    /// The circumstances noted in its episode, each a name of [`CLUES`]
    /// and its kind, a name of [`CLUE_KINDS`].
    pub clues: Vec<(String, String)>,
}

impl BurnMark {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            problem: "burnt".to_owned(),
            clues: [
                ("held", "touch"),
                ("underfoot", "touch"),
                ("asleep", "gesture"),
                ("season", "season"),
            ]
            .iter()
            .map(|&(a, b)| (a.to_owned(), b.to_owned()))
            .collect(),
        }
    }
}

/// A body killed by a beast, seen, lived as a problem (5 December 2026;
/// the project lead: « les animaux peuvent tuer : dehors la nuit, seul,
/// loin du camp, c'est dangereux »), on the model of [`BurnMark`]. Every
/// value is a D30 placeholder, named and explained in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeastMark {
    /// The problem (a refusal of `problems.kinds`) it is lived as.
    pub problem: String,
    /// The circumstances of the death noted in its episode, as the one who
    /// sees the body reads them, each a name of [`CLUES`] and its kind, a
    /// name of [`CLUE_KINDS`].
    pub clues: Vec<(String, String)>,
    /// The least credit a grown listener who never saw such a death must
    /// have in a teller to take its belief (1 to 100), as for getting lost
    /// in the dark: it is said aloud.
    pub unlived_copy_credit: u32,
}

impl BeastMark {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            problem: "beast".to_owned(),
            clues: [
                ("alone", "company"),
                ("walk", "way"),
                ("woods", "way"),
                ("moon", "weather"),
                ("season", "season"),
            ]
            .iter()
            .map(|&(a, b)| (a.to_owned(), b.to_owned()))
            .collect(),
            unlived_copy_credit: 70,
        }
    }
}

/// A belief held at the world's birth (1 December 2026): its problem, its
/// suspects, its strength.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartingBelief {
    /// The problem (a refusal of `problems.kinds`).
    pub problem: String,
    /// What it accuses: each a name of [`CLUES`] and its value
    /// ([`crate::memory::Clue::parse`]).
    pub suspects: Vec<(String, String)>,
    /// Its strength, in points, drawn for each holder between these two.
    pub strength: (u32, u32),
    /// The count the tradition tells of it, for a fear learnt by its count
    /// ([`Learning::fears`]): occasions in its circumstances gone badly,
    /// and gone well, held as heard (the word's law, `memory::word_share`). Absent: none.
    #[serde(default)]
    pub count: Option<(u32, u32)>,
    /// The founders of this age or older hold it, in years.
    pub from_years: u32,
}

/// The levers a kind of cause may give (D59, amended 27 November 2026):
/// only `leave` is built; the others are recorded where they would apply.
pub const LEVERS: [&str; 7] = [
    "leave",
    "prepare",
    "keep_apart",
    "avoid",
    "drink_elsewhere",
    "otherwise",
    "set_off_early",
];

/// Learning causes, its second step: acting (D59, amended 27 November
/// 2026; the project lead: a belief is held through fear or reward, its
/// strength from what was lived). Every value is a D30 placeholder,
/// named and explained in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acting {
    /// A belief's strength (points) when its gravest episode is a kin's
    /// death of it…
    pub strength_kin_death: u32,
    /// …one's own illness…
    pub strength_own: u32,
    /// …a sick body seen (a kin, a mate at the fire).
    pub strength_seen: u32,
    /// What a point of strength weighs on a move for a fear, in tenths of
    /// a per mille of a day of need…
    pub fear_tenths: u32,
    /// …and for a reward.
    pub reward_tenths: u32,
    /// A trial is kept when the ills perceived in its season are at most
    /// this share of those of the season before, in percent.
    pub keep_percent: u32,
    /// Fewer nights than this away from the camp left in the trial's
    /// season: unjudged.
    pub judge_nights: u32,
    /// Each kind of cause (a name of [`CLUE_KINDS`]) and its lever (a
    /// name of [`LEVERS`]).
    pub levers: Vec<(String, String)>,
}

impl Acting {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            strength_kin_death: 100,
            strength_own: 60,
            strength_seen: 30,
            fear_tenths: 50,
            reward_tenths: 25,
            keep_percent: 50,
            judge_nights: 8,
            levers: [
                ("place", "leave"),
                ("season", "prepare"),
                ("weather", "prepare"),
                ("company", "keep_apart"),
                ("food", "avoid"),
                ("water", "drink_elsewhere"),
                ("gesture", "otherwise"),
                ("light", "set_off_early"),
                ("way", "otherwise"),
                ("touch", "avoid"),
            ]
            .iter()
            .map(|&(k, l)| (k.to_owned(), l.to_owned()))
            .collect(),
        }
    }

    /// The lever of the kind of cause numbered `kind` ([`CLUE_KINDS`]),
    /// its index in [`LEVERS`].
    #[must_use]
    pub fn lever_of(&self, kind: u8) -> Option<u8> {
        let name = CLUE_KINDS.get(usize::from(kind))?;
        let (_, lever) = self.levers.iter().find(|(k, _)| k == name)?;
        LEVERS
            .iter()
            .position(|l| l == lever)
            .and_then(|i| u8::try_from(i).ok())
    }

    /// A trial's length: a season, in game days.
    #[must_use]
    pub fn trial_days(days_per_cycle: u32) -> u32 {
        season_days(1, days_per_cycle).max(1)
    }

    fn validate(&self) -> Result<(), ContentError> {
        let levers = self.levers.iter().enumerate().all(|(i, (k, l))| {
            CLUE_KINDS.contains(&k.as_str())
                && LEVERS.contains(&l.as_str())
                && self.levers[..i].iter().all(|(o, _)| o != k)
        });
        if !levers
            || [
                self.strength_kin_death,
                self.strength_own,
                self.strength_seen,
            ]
            .iter()
            .any(|&s| s > 100)
            || self.keep_percent > 100
            || self.fear_tenths > 1000
            || self.reward_tenths > 1000
        {
            return Err(ContentError::Needs(
                "learning.acting: strengths and keep_percent at most 100, \
                 fear_tenths and reward_tenths at most 1000, levers each a kind of CLUE_KINDS once \
                 with a lever of LEVERS",
            ));
        }
        Ok(())
    }
}

impl Learning {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        let pairs = |list: &[(&str, &str)]| {
            list.iter()
                .map(|&(a, b)| (a.to_owned(), b.to_owned()))
                .collect()
        };
        Self {
            ailments: vec![
                (crate::Ailment::Gut, "ill_gut".to_owned()),
                (crate::Ailment::Chest, "ill_chest".to_owned()),
            ],
            clues: pairs(&[
                ("camp", "place"),
                ("camp_age", "place"),
                ("season", "season"),
                ("crowd", "place"),
                ("cold_night", "weather"),
                ("sick_at_fire", "company"),
                ("ate", "food"),
                ("drank", "water"),
            ]),
            episodes_kept: 8,
            new_camp_nights: 4,
            old_camp_seasons: 1,
            crowd_some: 6,
            crowd_many: 16,
            sick_seen_nights: 2,
            cough_heard_tiles: 0,
            cough_heard_nights: 0,
            kept_water_days: 0,
            notice_from: 3,
            notice_percent_by_will: vec![(0, 1), (20, 3), (50, 8), (100, 20)],
            child_times: 2,
            depth_by_will: vec![(0, 3), (20, 3), (50, 8)],
            all_but_one_from: 6,
            suspects_max: 2,
            counter_examples: 3,
            whole_seasons: 4,
            half_seasons: 4,
            told_per_night: 2,
            retold_from_strength: Some(30),
            copy_credit: 50,
            child_years: 16,
            acting: Some(Acting::placeholders()),
            lost: Some(Lost::placeholders()),
            burn: Some(BurnMark::placeholders()),
            beast: Some(BeastMark::placeholders()),
            starting: vec![
                StartingBelief {
                    problem: "lost_dark".to_owned(),
                    suspects: vec![("set_off_light".to_owned(), "dark".to_owned())],
                    strength: (30, 60),
                    count: None,
                    from_years: 16,
                },
                StartingBelief {
                    problem: "beast".to_owned(),
                    suspects: vec![
                        ("alone".to_owned(), "yes".to_owned()),
                        ("walk".to_owned(), "far".to_owned()),
                    ],
                    strength: (30, 60),
                    count: None,
                    from_years: 16,
                },
            ],
            starting_spread_permille: Some((700, 1300)),
            fears: None,
        }
    }

    /// The problem refusal `ailment` is lived as, if it marks.
    #[must_use]
    pub fn problem_of(&self, ailment: crate::Ailment) -> Option<&str> {
        self.ailments
            .iter()
            .find(|(a, _)| *a == ailment)
            .map(|(_, p)| p.as_str())
    }

    /// Whether `refusal` names a problem an ailment is lived as.
    #[must_use]
    pub fn marks(&self, refusal: &str) -> bool {
        self.ailments.iter().any(|(_, p)| p == refusal)
            || self.lost.as_ref().is_some_and(|l| l.problem == refusal)
            || self.burn.as_ref().is_some_and(|b| b.problem == refusal)
            || self.beast.as_ref().is_some_and(|b| b.problem == refusal)
    }

    /// The kind of the clue named `clue` (its index in [`CLUE_KINDS`]),
    /// if noted.
    #[must_use]
    pub fn kind_of(&self, clue: &str) -> Option<u8> {
        let lost = self.lost.iter().flat_map(|l| l.clues.iter());
        let burn = self.burn.iter().flat_map(|b| b.clues.iter());
        let beast = self.beast.iter().flat_map(|b| b.clues.iter());
        let (_, kind) = self
            .clues
            .iter()
            .chain(lost)
            .chain(burn)
            .chain(beast)
            .find(|(c, _)| c == clue)?;
        CLUE_KINDS
            .iter()
            .position(|k| k == kind)
            .and_then(|i| u8::try_from(i).ok())
    }

    /// The chance to notice, in millionths, for `will` with `episodes`
    /// kept, weighed `times`.
    #[must_use]
    pub fn notice_ppm(&self, will: u8, episodes: u32, times: u32) -> u64 {
        let percent = along(&self.notice_percent_by_will, u64::from(will) * 1000, 1);
        let kept = u64::from(self.episodes_kept.max(1));
        let fill = u64::from(episodes).min(kept);
        (percent * 10_000 * fill / kept * u64::from(times.max(1))).min(1_000_000)
    }

    /// The episodes `will` cross-checks.
    #[must_use]
    pub fn depth(&self, will: u8) -> u32 {
        u32::try_from(along(&self.depth_by_will, u64::from(will) * 1000, 1))
            .unwrap_or(u32::MAX)
            .max(1)
    }

    /// The nights after which a camp is old, in a cycle of
    /// `days_per_cycle` days.
    #[must_use]
    pub fn old_camp_nights(&self, days_per_cycle: u32) -> u32 {
        season_days(self.old_camp_seasons, days_per_cycle)
    }

    /// The days a belief counts whole, and in all, in a cycle of
    /// `days_per_cycle` days.
    #[must_use]
    pub fn belief_days(&self, days_per_cycle: u32) -> (u32, u32) {
        let whole = season_days(self.whole_seasons, days_per_cycle).max(1);
        (
            whole,
            whole + season_days(self.half_seasons, days_per_cycle),
        )
    }

    fn validate(&self) -> Result<(), ContentError> {
        if let Some(acting) = &self.acting {
            acting.validate()?;
        }
        let clues_known = self.clues.iter().enumerate().all(|(i, (c, k))| {
            CLUES.contains(&c.as_str())
                && CLUE_KINDS.contains(&k.as_str())
                && self.clues[..i].iter().all(|(o, _)| o != c)
        });
        let curve = |points: &[(u32, u32)], top: u32| {
            !points.is_empty()
                && points.windows(2).all(|w| w[0].0 < w[1].0)
                && points.iter().all(|&(x, y)| x <= 100 && y <= top)
        };
        // The lost's circumstances, each once, of the same kind as the
        // illness's when both note it.
        let lost_known = self.lost.as_ref().is_none_or(|l| {
            l.clues.iter().enumerate().all(|(i, (c, k))| {
                CLUES.contains(&c.as_str())
                    && CLUE_KINDS.contains(&k.as_str())
                    && l.clues[..i].iter().all(|(o, _)| o != c)
                    && self.clues.iter().all(|(o, ok)| o != c || ok == k)
            }) && (1..=100).contains(&l.unlived_copy_credit)
                && l.loaded_percent <= 100
                && l.woods_permille <= 1000
        });
        // The burn's the same way.
        let burn_known = self.burn.as_ref().is_none_or(|b| {
            b.clues.iter().enumerate().all(|(i, (c, k))| {
                CLUES.contains(&c.as_str())
                    && CLUE_KINDS.contains(&k.as_str())
                    && b.clues[..i].iter().all(|(o, _)| o != c)
                    && self.clues.iter().all(|(o, ok)| o != c || ok == k)
                    && self
                        .lost
                        .iter()
                        .flat_map(|l| l.clues.iter())
                        .all(|(o, ok)| o != c || ok == k)
            })
        });
        // The beast's the same way, its kinds those of the lost's and the
        // burn's when they note the same circumstance.
        let beast_known = self.beast.as_ref().is_none_or(|b| {
            b.clues.iter().enumerate().all(|(i, (c, k))| {
                CLUES.contains(&c.as_str())
                    && CLUE_KINDS.contains(&k.as_str())
                    && b.clues[..i].iter().all(|(o, _)| o != c)
                    && self
                        .clues
                        .iter()
                        .chain(self.lost.iter().flat_map(|l| l.clues.iter()))
                        .chain(self.burn.iter().flat_map(|l| l.clues.iter()))
                        .all(|(o, ok)| o != c || ok == k)
            }) && (1..=100).contains(&b.unlived_copy_credit)
        });
        let starting_known = self.starting.iter().all(|b| {
            !b.suspects.is_empty()
                && b.strength.0 <= b.strength.1
                && b.strength.1 <= 100
                && b.suspects
                    .iter()
                    .all(|(c, v)| crate::memory::Clue::parse(c, v).is_some())
        });
        if !clues_known
            || !lost_known
            || !burn_known
            || !beast_known
            || !starting_known
            || self.retold_from_strength.is_some_and(|s| s > 100)
            || self.episodes_kept == 0
            || self.episodes_kept > 64
            || self.crowd_some > self.crowd_many
            || !curve(&self.notice_percent_by_will, 100)
            || !curve(&self.depth_by_will, 64)
            || self.suspects_max == 0
            || self.counter_examples == 0
            || !(1..=100).contains(&self.copy_credit)
            || self.told_per_night > 64
            || self
                .starting_spread_permille
                .is_some_and(|(low, high)| low == 0 || low > high || high > 10_000)
        {
            return Err(ContentError::Needs(
                "learning: clues of CLUES once each with a kind of CLUE_KINDS; episodes_kept 1 to 64; \
                 crowd_some at most crowd_many; notice_percent_by_will (to 100) and depth_by_will \
                 (to 64) curves over wills 0 to 100 rising; suspects_max and counter_examples at \
                 least 1; copy_credit 1 to 100; told_per_night at most 64; lost: clues of CLUES once \
                 each with a kind of CLUE_KINDS (the illness's kind where both note one), \
                 unlived_copy_credit 1 to 100, loaded_percent to 100, woods_permille to 1000; \
                 starting: suspects each a CLUES name and a value it takes, strength low to high \
                 to 100; starting_spread_permille low 1 to high, high at most 10,000",
            ));
        }
        Ok(())
    }
}

/// The gestures of the hands (D57; the project lead, 24 November 2026:
/// "C'est parfait"): picking up, cutting with what is in hand, folding,
/// putting a thing in another. No recipe: what comes of a gesture is computed from what the
/// materials are on the scales they all share (hardness, edge,
/// suppleness, toughness, form), never from what they are for (amended
/// 27 November 2026). D30 placeholders, named and explained in
/// `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hands {
    /// The game minutes a cut or a fold takes.
    pub gesture_minutes: u32,
    /// Whether the founders know a branch laid on embers gives flames
    /// again (block 2, lot L3; the project lead, 12 December 2026), its
    /// worth learnt by its count. Absent: false.
    #[serde(default)]
    pub founders_feed_fire: bool,
    /// The age, in years, from which a founder holds what its people
    /// taught it of the hollow (the start kit, 20 December 2026): how to
    /// make one and that food holds in it, as memories with their counts
    /// (`Brains::teach_container`). Absent: no founder does.
    #[serde(default)]
    pub founders_hollow_years: Option<u32>,
    /// How far around itself a body sees what it may try a gesture on, in
    /// tiles on each axis.
    pub near_tiles: u32,
    /// Whether a body in a trial of its hands tries gestures; false: nobody
    /// tries one, and the hands are never a trial. How many a journée is
    /// no longer written (O40, 4 December 2026): a gesture's time is
    /// gathering not done, so it draws one only while its store is met.
    pub tries: bool,
    /// The suppleness from which a sheet folded takes a hollow; a
    /// stiffer one breaks.
    #[serde(default = "Hands::default_fold_suppleness")]
    pub fold_suppleness: u8,
    /// The grams of loose things a litre of hollow keeps together.
    #[serde(default = "Hands::default_loose_g_per_litre")]
    pub loose_g_per_litre: u32,
    /// The gestures that gave nothing, or broke the thing, a body
    /// remembers, at most (D57, amended 27 November 2026). Since 28
    /// November 2026 (third round) this memory lasts and the value is a
    /// guard no life reaches: beyond it the oldest goes. 0: none
    /// remembered.
    #[serde(default = "Hands::default_failures_kept")]
    pub failures_kept: u32,
    /// The seasons after which a gesture that gave nothing, not lived
    /// again, is forgotten (7 December 2026: real memory forgets). 0:
    /// never. Written in seasons, it follows the calendar (D09).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub failures_fade_seasons: u32,
    /// The deeds a body remembers having seen give a thing in its own
    /// hands, without keeping them, at most (D57, amended 28 November
    /// 2026: seen is not kept). Since the third round of that day this
    /// memory lasts and the value is a guard no life reaches: beyond it
    /// the oldest goes.
    #[serde(default = "Hands::default_seen_kept")]
    pub seen_kept: u32,
    /// The things on which a deed done for what it gives did not give it
    /// into its hands that a body remembers, at most (D57, amended 28
    /// November 2026: "told bark, here it gave no bark"): the oldest goes
    /// when one more comes. 0: none remembered.
    #[serde(default = "Hands::default_amiss_kept")]
    pub amiss_kept: u32,
    /// The journées a body remembers a thing it laid, or saw another lay,
    /// once out of its sight (N1, 10 December 2026: nothing forgotten
    /// silently; before, the 32 things laid last, the oldest going
    /// without a word). A D30 placeholder.
    #[serde(default = "Hands::default_laid_days")]
    pub laid_days: u32,
    /// What a body sees (the project lead, 25 November 2026: "on ne coupe
    /// pas avec une baie"): the edge from which a thing looks like it
    /// could cut.
    #[serde(default = "Hands::default_edge_seen")]
    pub edge_seen: u8,
    /// The suppleness from which a thing that is no sheet feels in hand
    /// like it could bend.
    #[serde(default = "Hands::default_supple_seen")]
    pub supple_seen: u8,
    /// What a standing tree is made of and how it answers a cut (D57,
    /// amended 27 November 2026, trees in parts). Absent: a tree gives
    /// its bark only, has no branch to take and never falls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trees: Option<TreeParts>,
    /// Water held in a hollow (amended 29 November 2026); absent, water
    /// is no thing: nothing is filled, carried nor drunk from a hollow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<Water>,
}

/// Water as a thing in a hollow (D57, amended 29 November 2026): what
/// fills, how full, how fast it is lost, what a drink is, when it goes
/// stale. D30 placeholders, named and explained in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Water {
    /// The material drinking places give: a liquid of the content.
    pub material: String,
    /// The points of tightness a fold costs a sheet: its pleats seep.
    pub fold_seam: u8,
    /// The thousandths of its water a hollow loses a journée for each
    /// point its tightness lacks of 10.
    pub leak_permille_per_day: u32,
    /// How full an open hollow is filled and carried, in hundredths of
    /// its volume.
    pub fill_percent: u32,
    /// The millilitres a grown body drinks for a point of thirst.
    pub ml_per_thirst_point: u32,
    /// The journées after which water kept is stale.
    pub stale_days: u32,
    /// A body's chance to fall ill of the gut on the journée after it
    /// drank stale water, in hundredths of what it would be.
    pub stale_gut_percent: u32,
    /// How far a body sees that a hollow lying about holds water, in
    /// tiles on each axis.
    pub seen_tiles: u32,
}

impl Water {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            material: "water".to_owned(),
            fold_seam: 1,
            leak_permille_per_day: 40,
            fill_percent: 75,
            ml_per_thirst_point: 25,
            stale_days: 2,
            stale_gut_percent: 300,
            seen_tiles: 6,
        }
    }

    /// The millilitres of water a hollow of `hollow_ml` takes: its
    /// volume to the content's fill.
    #[must_use]
    pub fn fills_ml(&self, hollow_ml: u32) -> u32 {
        u32::try_from(u64::from(hollow_ml) * u64::from(self.fill_percent) / 100).unwrap_or(u32::MAX)
    }

    /// How tight a hollow folded of a stuff of `tightness` is: the
    /// stuff's own, less the fold's seam.
    #[must_use]
    pub fn folded_tightness(&self, tightness: u8) -> u8 {
        tightness.saturating_sub(self.fold_seam)
    }

    /// The thousandths of its water a hollow of `tightness` loses a
    /// journée; all of it when it is not tight at all.
    #[must_use]
    pub fn leak_permille(&self, tightness: u8) -> u32 {
        if tightness == 0 {
            return 1000;
        }
        (u32::from(10_u8.saturating_sub(tightness)) * self.leak_permille_per_day).min(1000)
    }

    /// The millilitres a body of `size_permille` drinks to quench
    /// `points` of thirst.
    #[must_use]
    pub fn drink_ml(&self, points: u32, size_permille: u32) -> u32 {
        let ml = u64::from(points) * u64::from(self.ml_per_thirst_point) * u64::from(size_permille)
            / 1000;
        u32::try_from(ml).unwrap_or(u32::MAX)
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.fold_seam > 10
            || self.leak_permille_per_day > 1000
            || !(1..=100).contains(&self.fill_percent)
            || !(1..=1000).contains(&self.ml_per_thirst_point)
            || !(1..=1000).contains(&self.stale_days)
            || !(100..=10_000).contains(&self.stale_gut_percent)
            || !(1..=16).contains(&self.seen_tiles)
        {
            return Err(ContentError::Needs(
                "hands.water: fold_seam 0 to 10, leak_permille_per_day at most 1000, fill_percent 1 to 100, ml_per_thirst_point and stale_days 1 to 1000, stale_gut_percent 100 to 10000, seen_tiles 1 to 16",
            ));
        }
        Ok(())
    }
}

/// A standing tree in parts (D57, amended 27 November 2026): a trunk of a
/// thickness, living branches, green wood under the bark. What the world
/// answers to a cut on a part is computed from these and from the scales
/// of the materials named; nothing here says what a tree is for.
/// Explained, with their sources, in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeParts {
    /// The living wood: the material of a branch cut off a standing tree,
    /// and the stuff of the trunk under the bark that an edge must work.
    pub wood: String,
    /// What falls from a trunk an edge bites.
    pub chips: String,
    /// What a trunk is once it lies.
    pub log: String,
    /// A grown tree's height over its trunk's thickness, for a kind that
    /// is not `big`.
    pub slender: u32,
    /// The same for a `big` kind, stouter for its height.
    pub slender_big: u32,
    /// How far a tree's thickness lies from its kind's, either way, in
    /// hundredths: fixed for each tree by the seed and where it stands.
    pub girth_spread_percent: u32,
    /// The square millimetres of a trunk's section one gesture cuts
    /// through, for each point of the tool's edge over the living wood's
    /// toughness, plus one.
    pub bite_mm2: u32,
    /// The grams of chips that fall for each square centimetre cut.
    pub chips_g_per_cm2: u32,
    /// A trunk's volume as hundredths of the cylinder of its thickness
    /// and its tree's height.
    pub stem_form_percent: u32,
    /// The mass of a cubic metre of living wood, in kilograms.
    pub wood_kg_per_m3: u32,
    /// The crown's branches as hundredths of the trunk's mass.
    pub crown_percent: u32,
    /// The branches of a fallen crown big enough to be things, at most.
    pub branches_most: u32,
    /// The height of trunk whose bark a standing body's hands lift, in
    /// millimetres (amended 28 November 2026): with the trunk's girth,
    /// how many pieces of its bark a tree gives before its wood is bare.
    pub bark_reach_mm: u32,
    /// The height of the strip of bark one cut lifts, in millimetres
    /// (amended 21 December 2026): a piece of bark is as long as its
    /// trunk's girth and as high as this, within the reach.
    pub bark_strip_mm: u32,
    /// The seasons a notch as wide as the trunk's whole section would
    /// take to close, nobody deepening it (amended 28 November 2026): a
    /// lesser notch closes in proportion.
    pub notch_closes_seasons: u32,
    /// The seasons a trunk stripped at hand height takes to wear all its
    /// bark again (amended 28 November 2026).
    pub bark_grows_seasons: u32,
}

impl TreeParts {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            wood: "green_branch".to_owned(),
            chips: "wood_chips".to_owned(),
            log: "log".to_owned(),
            slender: 80,
            slender_big: 40,
            girth_spread_percent: 25,
            bite_mm2: 330,
            chips_g_per_cm2: 5,
            stem_form_percent: 45,
            wood_kg_per_m3: 900,
            crown_percent: 20,
            branches_most: 8,
            bark_reach_mm: 1000,
            bark_strip_mm: 400,
            notch_closes_seasons: 8,
            bark_grows_seasons: 8,
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        if !(10..=200).contains(&self.slender)
            || !(10..=200).contains(&self.slender_big)
            || self.girth_spread_percent > 90
            || !(1..=1_000_000).contains(&self.bite_mm2)
            || self.chips_g_per_cm2 > 1000
            || !(1..=100).contains(&self.stem_form_percent)
            || !(100..=2000).contains(&self.wood_kg_per_m3)
            || self.crown_percent > 100
            || self.branches_most > 64
            || !(1..=10_000).contains(&self.bark_reach_mm)
            || !(1..=self.bark_reach_mm).contains(&self.bark_strip_mm)
            || !(1..=4000).contains(&self.notch_closes_seasons)
            || !(1..=4000).contains(&self.bark_grows_seasons)
        {
            return Err(ContentError::Needs(
                "hands.trees: slender and slender_big 10 to 200, girth_spread_percent at most 90, bite_mm2 1 to a million, chips_g_per_cm2 at most 1000, stem_form_percent 1 to 100, wood_kg_per_m3 100 to 2000, crown_percent at most 100, branches_most at most 64, bark_reach_mm 1 to 10000, bark_strip_mm 1 to bark_reach_mm, notch_closes_seasons and bark_grows_seasons 1 to 4000",
            ));
        }
        Ok(())
    }

    /// The thickness of the trunk of a tree of `species`, in millimetres,
    /// `roll` being the tree's own number: its kind's height over its
    /// slenderness, the tree's share of the spread either way.
    #[must_use]
    // Not generation: the content gives heights in metres, read once.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::float_arithmetic,
        reason = "a height checked positive and under 100 m; float maths of the simulation, the same result on every run"
    )]
    pub fn trunk_mm(&self, species: &Species, roll: u64) -> u32 {
        let height_mm = (species.height_m * 1000.0).round().clamp(0.0, 100_000.0) as u64;
        let slender = u64::from(if species.big {
            self.slender_big
        } else {
            self.slender
        });
        let spread = u64::from(self.girth_spread_percent);
        let share = 100 - spread + roll % (2 * spread + 1);
        u32::try_from(height_mm * share / (slender.max(1) * 100))
            .unwrap_or(u32::MAX)
            .max(1)
    }

    /// The section of a trunk `trunk_mm` thick, in square millimetres:
    /// what a notch has to cut through for the tree to fall.
    #[must_use]
    pub fn section_mm2(trunk_mm: u32) -> u32 {
        // π / 4 as 355 / 452.
        let d = u64::from(trunk_mm);
        u32::try_from(d * d * 355 / 452).unwrap_or(u32::MAX).max(1)
    }

    /// The mass of the trunk of a tree of `species` `trunk_mm` thick, in
    /// grams: its section, its kind's height, the stem's form, the living
    /// wood's density.
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::float_arithmetic,
        reason = "a height checked positive and under 100 m; float maths of the simulation, the same result on every run"
    )]
    pub fn trunk_g(&self, species: &Species, trunk_mm: u32) -> u32 {
        let height_mm = (species.height_m * 1000.0).round().clamp(0.0, 100_000.0) as u64;
        // mm³, then the form; a cubic metre is 10⁹ mm³, a kilogram 10³ g.
        let mm3 =
            u64::from(Self::section_mm2(trunk_mm)) * height_mm * u64::from(self.stem_form_percent)
                / 100;
        u32::try_from(mm3 * u64::from(self.wood_kg_per_m3) / 1_000_000)
            .unwrap_or(u32::MAX)
            .max(1)
    }

    /// The grams of chips a cut through `mm2` of a trunk lets fall.
    #[must_use]
    pub fn chips_g(&self, mm2: u32) -> u32 {
        u32::try_from(u64::from(mm2) * u64::from(self.chips_g_per_cm2) / 100).unwrap_or(u32::MAX)
    }

    /// How many pieces of bark a trunk wears where the hands reach
    /// (amended 28 November 2026; 21 December 2026: a piece is a strip
    /// round the whole girth, [`TreeParts::bark_piece`]): the strips the
    /// height reached holds; one at least.
    #[must_use]
    pub fn bark_plates(&self) -> u32 {
        (self.bark_reach_mm / self.bark_strip_mm.max(1)).max(1)
    }

    /// The piece of `bark` one cut lifts from a trunk `trunk_mm` thick
    /// (amended 21 December 2026; before, a piece of the material's own
    /// face, 16 dm² for birch, whatever the trunk): a strip as long as
    /// the trunk's girth and `bark_strip_mm` high, weighing as the
    /// material weighs for its face. Its sides in millimetres, the long
    /// first, and its grams, one at least.
    #[must_use]
    pub fn bark_piece(&self, trunk_mm: u32, bark: &Material) -> ((u32, u32), u32) {
        // π as 355 / 113.
        let girth = u32::try_from(u64::from(trunk_mm) * 355 / 113)
            .unwrap_or(u32::MAX)
            .max(1);
        let strip = self.bark_strip_mm.max(1);
        let grams = bark.sheet_g(u64::from(girth) * u64::from(strip));
        ((girth.max(strip), girth.min(strip)), grams)
    }

    /// The journées a notch as wide as the whole section takes to close,
    /// and a stripped trunk to wear its bark again, under a calendar of
    /// `days_per_cycle` journées a cycle: a journée each at least.
    #[must_use]
    pub fn heal_days(&self, days_per_cycle: u32) -> (u64, u64) {
        let days = |seasons| u64::from(season_days(seasons, days_per_cycle).max(1));
        (
            days(self.notch_closes_seasons),
            days(self.bark_grows_seasons),
        )
    }
}

impl Default for Hands {
    /// Off: nobody tries a gesture.
    fn default() -> Self {
        Self {
            gesture_minutes: 10,
            near_tiles: 4,
            tries: false,
            ..Self::placeholders()
        }
    }
}

impl Hands {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            gesture_minutes: 10,
            founders_feed_fire: true,
            founders_hollow_years: None,
            near_tiles: 4,
            tries: true,
            fold_suppleness: Self::default_fold_suppleness(),
            loose_g_per_litre: Self::default_loose_g_per_litre(),
            failures_kept: Self::default_failures_kept(),
            failures_fade_seasons: 0,
            seen_kept: Self::default_seen_kept(),
            amiss_kept: Self::default_amiss_kept(),
            laid_days: Self::default_laid_days(),
            edge_seen: Self::default_edge_seen(),
            supple_seen: Self::default_supple_seen(),
            trees: None,
            water: None,
        }
    }

    fn default_fold_suppleness() -> u8 {
        5
    }

    fn default_loose_g_per_litre() -> u32 {
        500
    }

    fn default_failures_kept() -> u32 {
        1024
    }

    /// The journées after which a gesture that gave nothing, not lived
    /// again, is forgotten in a cycle of `days_per_cycle` days: its
    /// `failures_fade_seasons`; 0, never.
    #[must_use]
    pub fn failures_fade_days(&self, days_per_cycle: u32) -> u32 {
        season_days(self.failures_fade_seasons, days_per_cycle)
    }

    fn default_seen_kept() -> u32 {
        1024
    }

    fn default_amiss_kept() -> u32 {
        32
    }

    fn default_laid_days() -> u32 {
        4
    }

    fn default_edge_seen() -> u8 {
        3
    }

    fn default_supple_seen() -> u8 {
        5
    }

    /// The grams of loose things a hollow of `hollow_ml` keeps together.
    #[must_use]
    pub fn holds_g(&self, hollow_ml: u32) -> u32 {
        u32::try_from(u64::from(hollow_ml) * u64::from(self.loose_g_per_litre) / 1000)
            .unwrap_or(u32::MAX)
    }

    /// Whether anybody tries a gesture.
    #[must_use]
    pub fn on(&self) -> bool {
        self.tries
    }

    fn validate(&self) -> Result<(), ContentError> {
        if !(1..=24 * 60).contains(&self.gesture_minutes) || !(1..=16).contains(&self.near_tiles) {
            return Err(ContentError::Needs(
                "hands: gesture_minutes 1 to a day, near_tiles 1 to 16",
            ));
        }
        if self.fold_suppleness > 10
            || self.edge_seen > 10
            || self.supple_seen > 10
            || !(1..=2000).contains(&self.loose_g_per_litre)
            || self.failures_kept > 4096
            || self.failures_fade_seasons > 400
            || self.seen_kept > 4096
            || self.amiss_kept > 64
            || !(1..=64).contains(&self.laid_days)
        {
            return Err(ContentError::Needs(
                "hands: fold_suppleness, edge_seen and supple_seen 0 to 10, loose_g_per_litre 1 to 2000, failures_kept and seen_kept at most 4096, failures_fade_seasons at most 400, amiss_kept at most 64, laid_days 1 to 64",
            ));
        }
        if let Some(trees) = &self.trees {
            trees.validate()?;
        }
        if let Some(water) = &self.water {
            water.validate()?;
        }
        Ok(())
    }
}

/// The refusals of the world a body remembers as a problem (D50 and D57,
/// amended 26 November 2026; the project lead: "not a feeling added to
/// push them, rather a limitation that leads to thought: my arms are full,
/// I can't take more"). Each kind names a refusal of the world: `full` (a
/// gathering stopped with its arms full, the plant still bearing), and
/// the ailments felt (D59). Nothing names what would answer it: the label
/// that tied `full` to a property of the materials, read by no decision,
/// is gone (amended 27 November 2026). A lived
/// problem lets a willing body try its hands there and then, and that
/// trial is judged by the problem. No word for what would answer it. D30
/// placeholders, named and explained in `content/needs.ron`. Absent (no
/// kinds): nothing is remembered as a problem.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problems {
    /// The kinds remembered, each a refusal.
    pub kinds: Vec<ProblemKind>,
    /// A problem not lived again for this many seasons is forgotten.
    pub fades_seasons: u32,
    /// The things to think about a body keeps, at most (the project
    /// lead's design): a full list lets its oldest drop off.
    pub mind_slots: u32,
    /// The refusals `thirst` and `hunger`, one law (D57, amended 29
    /// November 2026; the store found, 21 December 2026): a need is
    /// answered by a walk it cost when its answer was taken at least this
    /// many tiles from where the need called the body; nearer, it was
    /// answered where it stood. Read only with a kind `thirst` or
    /// `hunger` (named `thirst_walk_tiles` before the store found).
    #[serde(default, alias = "thirst_walk_tiles")]
    pub walk_tiles: u32,
    /// The judge names no gesture (D57, amended 29 November 2026; the
    /// project lead: "qu'ils trouvent le geste en réponse à un
    /// problème"): a trial begun from a lived problem aims at nothing in
    /// particular, and is judged on the problem's lived fact alone, its
    /// absence the next time its occasion comes; then whatever it did
    /// that was new is kept. False, the default: the written way, where
    /// the code names the deed that answers each problem.
    #[serde(default)]
    pub judge_on_outcome: bool,
    /// The refusal `cold` (D57, amended 2 December 2026, the fire
    /// lived): a dawn with the cold gauge at these points or more is
    /// lived as cold at waking. Read only with a kind `cold`.
    #[serde(default)]
    pub cold_woke_points: u32,
}

/// One kind of problem (D50, amended 26 November 2026).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProblemKind {
    /// The refusal of the world, in the simulation's own word: `full`
    /// (a gathering stopped with all it could carry, [`crate::WorkEnd::Full`]),
    /// `thirst` (thirst called and the body had to walk to drink; D57,
    /// amended 29 November 2026), `ill_gut` and `ill_chest` (D59).
    pub refusal: String,
    /// Whether a body tries its hands on this problem (a trial begins
    /// from it); how many a season is no longer written (O49, 4 December
    /// 2026).
    pub tried: bool,
    /// A trial from this problem is given up when this many seasons
    /// passed since it began with the problem lived again and the limit
    /// unmoved (D09: written in seasons).
    pub gives_up_seasons: u32,
}

impl ProblemKind {
    /// An ailment felt (D59): lived by the body, and no trial begun from
    /// it in this first step.
    #[must_use]
    pub fn felt(refusal: &str) -> Self {
        Self {
            refusal: refusal.to_owned(),
            tried: false,
            gives_up_seasons: 1,
        }
    }

    /// The days a trial from this problem has before it is given up, in
    /// days of a cycle of `days_per_cycle`, at least one.
    #[must_use]
    pub fn gives_up_days(&self, days_per_cycle: u32) -> u32 {
        season_days(self.gives_up_seasons, days_per_cycle).max(1)
    }
}

/// The refusals a problem may name (D50, amended 26 November 2026).
const PROBLEM_REFUSALS: [&str; 9] = [
    "full",
    "ill_gut",
    "ill_chest",
    "thirst",
    "lost_dark",
    "cold",
    "burnt",
    "beast",
    "hunger",
];

impl Problems {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            kinds: vec![
                ProblemKind {
                    refusal: "full".to_owned(),
                    tried: true,
                    gives_up_seasons: 1,
                },
                ProblemKind::felt("ill_gut"),
                ProblemKind::felt("ill_chest"),
                // The last: the kinds before it keep their index with
                // or without it (the control run `--no-thirst-problem`).
                ProblemKind {
                    refusal: "thirst".to_owned(),
                    tried: true,
                    gives_up_seasons: 1,
                },
                // Lost in the dark (1 December 2026): believed, no trial of
                // the hands.
                ProblemKind::felt("lost_dark"),
                // Cold at waking and burnt (2 December 2026, the fire
                // lived).
                ProblemKind {
                    refusal: "cold".to_owned(),
                    tried: true,
                    gives_up_seasons: 1,
                },
                ProblemKind::felt("burnt"),
                // Killed by a beast, seen (5 December 2026): believed, no
                // trial of the hands.
                ProblemKind::felt("beast"),
                // Hunger came and nothing at hand answered it (the store
                // found, 21 December 2026): thirst's law, tried as it is.
                // The last: the others keep their index.
                ProblemKind {
                    refusal: "hunger".to_owned(),
                    tried: true,
                    gives_up_seasons: 1,
                },
            ],
            fades_seasons: 2,
            mind_slots: 3,
            walk_tiles: 16,
            judge_on_outcome: true,
            cold_woke_points: 50,
        }
    }

    /// Whether any problem is remembered.
    #[must_use]
    pub fn on(&self) -> bool {
        !self.kinds.is_empty()
    }

    /// The index of the kind named by `refusal`, if remembered.
    #[must_use]
    pub fn kind_of(&self, refusal: &str) -> Option<u8> {
        self.kinds
            .iter()
            .position(|k| k.refusal == refusal)
            .and_then(|i| u8::try_from(i).ok())
    }

    /// The kind at `index`.
    #[must_use]
    pub fn kind(&self, index: u8) -> Option<&ProblemKind> {
        self.kinds.get(usize::from(index))
    }

    /// The days a problem not lived again is kept, in days of a cycle of
    /// `days_per_cycle`.
    #[must_use]
    pub fn fade_days(&self, days_per_cycle: u32) -> u32 {
        season_days(self.fades_seasons, days_per_cycle).max(1)
    }

    fn validate(&self) -> Result<(), ContentError> {
        if !self.on() {
            return Ok(());
        }
        let linked = |k: &ProblemKind| PROBLEM_REFUSALS.contains(&k.refusal.as_str());
        let unique = self
            .kinds
            .iter()
            .enumerate()
            .all(|(i, k)| self.kinds[..i].iter().all(|o| o.refusal != k.refusal));
        if self.kinds.len() > usize::from(u8::MAX)
            || !unique
            || self.fades_seasons == 0
            || !(1..=255).contains(&self.mind_slots)
            || ((self.kind_of("thirst").is_some() || self.kind_of("hunger").is_some())
                && self.walk_tiles == 0)
            || (self.kind_of("cold").is_some() && !(1..=100).contains(&self.cold_woke_points))
            || !self
                .kinds
                .iter()
                .all(|k| linked(k) && k.gives_up_seasons > 0)
        {
            return Err(ContentError::Needs(
                "problems: each refusal once, one the simulation knows \
                 (full, ill_gut, ill_chest, thirst, lost_dark, cold, burnt, beast, hunger), \
                 gives_up_seasons and fades_seasons at least 1, mind_slots 1 to 255, \
                 walk_tiles at least 1 with a kind thirst or hunger",
            ));
        }
        Ok(())
    }
}

/// Moving home as a consequence, never a goal (D50, D53, D56, amended 24
/// November 2026; the project lead: "le déménagement est une conséquence,
/// pas une cause"). A move is called only by a body that feels it is not
/// going well here (the push: its recent days against its usual days of
/// the season) and that lived, itself or through its spouse, days clearly
/// better at a place than its camp-mates who stayed near home that same
/// day (the surprise); a huge surprise alone is enough. The tale of a
/// surprise at the fire makes some go and see, never move. Every value is
/// a D30 placeholder, named and explained in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moving {
    /// How much more a day at a place must have given than the same day
    /// gave the camp-mates who stayed near home, in per mille of a day of
    /// need, to be a surprise. 0: nobody is ever surprised, nobody moves.
    pub surprise_permille: u32,
    /// How much worse its recent days must be than its usual days of the
    /// season, in per mille of a day of need, for the vivarium to count a
    /// body pushed: a measure only since lot D1 of the moves (11 December
    /// 2026), never a gate; since food per mouth (12 December 2026) no
    /// frame either: what pushed is the world « I stay ».
    pub push_permille: u32,
    /// What its recent days keep from one day to the next, per mille: a
    /// short memory.
    pub recent_keep_permille: u32,
    /// What its usual days of a season keep from one day of that season
    /// to the next, per mille: a long memory.
    pub usual_keep_permille: u32,
    /// A place is judged on the water trips really made (D53, amended
    /// 29 November 2026): in a place's grade the walk to water counts
    /// as many times a day as the body really drinks at a bank. `false`
    /// or absent: one round trip a day. (Until 30 November 2026 it also
    /// opened a bank drunk at as a home; any place lived now may be.)
    #[serde(default)]
    pub water_trips: bool,
    /// A loss weighs this share of a gain of the same size, in percent
    /// (Kahneman and Tversky: about twice), the same for all: read only by
    /// the day's weighing of what it holds (`shadow`), until decision lot 4
    /// rewrites it (decision lot 2, 19 December 2026: everywhere else each
    /// body's own fear of losing, on what it holds, [`Temperament`]). 100:
    /// losses and gains alike.
    #[serde(default = "Moving::default_loss_percent")]
    pub loss_percent: u32,
    /// What a place one slept at holds one to a journée, at most, in per
    /// mille of a day of need, times one's innate attachment (D69): full
    /// once its nights reach what its notes keep at most (the place
    /// lived, Lewicka 2011). 0: no attachment to a place.
    #[serde(default = "Moving::default_place_attach_permille")]
    pub place_attach_permille: u32,
    /// The weight, in journées, of « no better than home » before anything
    /// is known of a place (decision lot 3c): one's notes of `n` journées
    /// there, aged, hold at `n / (n + known_days)`, the chance of the
    /// belief one draws in (a note of two journées says less than one of
    /// twenty). 0: every note sure.
    #[serde(default = "Moving::default_known_days")]
    pub known_days: u32,
    /// The price of recalling one more place (decision lot 5, the price of
    /// a thought, [`crate::brain`]'s willpower): a place comes to mind
    /// whole when what it could add to the best already in mind, in per
    /// mille of a day of need over the stay, times the will reaches it.
    /// RÉGLÉ, controlled by the 2 to 4 options people recall (Morris et
    /// al. 2021). 0: every place lived comes to mind.
    #[serde(default = "Moving::default_recall_price")]
    pub recall_price: u32,
    /// What one's usual stay at a campement keeps of the stays before at
    /// each change of campement, per mille: a faded mean.
    #[serde(default = "Moving::default_stay_keep_permille")]
    pub stay_keep_permille: u32,
    /// The circle of one's own (lot D2, law 4): how many of the people
    /// one lived with the most lately count in a move's weighing, kin
    /// beside them (a limit of memory: the « sympathy group », Buys and
    /// Larson 1979, Dunbar and Spoors 1995). 0: no circle.
    #[serde(default = "Moving::default_circle_size")]
    pub circle_size: u32,
    /// What a circle's counts (its recent hours and the help seen, food
    /// per mouth and belonging, 12 December 2026) keep of themselves each
    /// dawn apart, per mille (a dawn it lived something with the other,
    /// nothing fades; Roberts and Dunbar 2011); kin never fall below the
    /// most they held.
    #[serde(default = "Moving::default_circle_keep_permille")]
    pub circle_keep_permille: u32,
    /// The hours of a night lying within `circle_near_tiles` of another:
    /// its waking hour (food per mouth and belonging, 12 December 2026;
    /// before, ten).
    #[serde(default = "Moving::default_circle_near_points")]
    pub circle_near_points: u32,
    /// The tiles within which two lying are near.
    #[serde(default = "Moving::default_circle_near_tiles")]
    pub circle_near_tiles: u32,
    /// The hours of a day walked in one group (D56).
    #[serde(default = "Moving::default_circle_walk_points")]
    pub circle_walk_points: u32,
    /// The hours of an evening's talk heard at the fire.
    #[serde(default = "Moving::default_circle_fire_points")]
    pub circle_fire_points: u32,
    /// The hours shared at which a tie is half its strength: the
    /// strength of a tie is `h / (h + friend_points)` over the hours `h`
    /// held in memory (Hall 2019: about 50 hours make a casual friend;
    /// food per mouth and belonging, 12 December 2026), each count a
    /// thousandth of an hour.
    #[serde(default = "Moving::default_friend_points")]
    pub friend_points: u32,
    /// How many talk together in one conversation: an hour heard at the
    /// fire, walked or lying awake among more is shared, each other
    /// getting `(talk_size - 1) / others` of it (Dunbar, Duncan and
    /// Nettle 1995: a conversation holds about four). 0: never shared.
    #[serde(default = "Moving::default_talk_size")]
    pub talk_size: u32,
    /// The tiles within which a night lying is « against » another: an
    /// act of help seen, slept against (B's refuge, under a metre).
    #[serde(default = "Moving::default_help_near_tiles")]
    pub help_near_tiles: u32,
    /// The acts of help seen that make half a refuge: the refuge of a
    /// person is `a / (a + help_half)` over the acts `a` held (a season
    /// of nights against makes half of one, Hazan and Zeifman 1994).
    #[serde(default = "Moving::default_help_half")]
    pub help_half: u32,
    /// What the intimate need weighs a journée at its emptiest, in per
    /// mille of a day of need, times the sociability: a refuge near.
    /// RÉGLÉ (B's share of a day, 500 / 330 / 170).
    #[serde(default = "Moving::default_intimate_permille")]
    pub intimate_permille: u32,
    /// What the relational need weighs a journée at its emptiest, in per
    /// mille, times the sociability: one's own near. RÉGLÉ (B).
    #[serde(default = "Moving::default_relational_permille")]
    pub relational_permille: u32,
    /// What the night's safety weighs a journée at its emptiest, in per
    /// mille, times the sociability: those held as « us » sleeping near.
    /// RÉGLÉ (B's « nous », D's collective as the safety).
    #[serde(default = "Moving::default_collective_permille")]
    pub collective_permille: u32,
    /// The ties that fill the relational need whole (the union law's
    /// scale: Dunbar and Spoors 1995, the sympathy group of about 15).
    #[serde(default = "Moving::default_relational_scale")]
    pub relational_scale: u32,
    /// How fast what one weighs for another falls with its rank among
    /// one's ties (E1 of the cell, 16 December 2026: a choice weighs those
    /// it touches), `k` in `1 / (1 + k·N)`, in thousandths (Jones and
    /// Rachlin 2006: k ≈ 0.05, American students, money not paid; a human
    /// measure for want of a better one). Absent: one weighs nobody's lot
    /// but its children's (D69).
    #[serde(default)]
    pub others_k_permille: Option<u32>,
}

impl Default for Moving {
    /// Off: nobody is surprised, nobody moves home.
    fn default() -> Self {
        Self {
            surprise_permille: 0,
            push_permille: 100,
            recent_keep_permille: 700,
            usual_keep_permille: 950,
            water_trips: false,
            loss_percent: 100,
            place_attach_permille: 0,
            known_days: 0,
            recall_price: 0,
            stay_keep_permille: 0,
            circle_size: 0,
            circle_keep_permille: 0,
            circle_near_points: 0,
            circle_near_tiles: 0,
            circle_walk_points: 0,
            circle_fire_points: 0,
            friend_points: Self::default_friend_points(),
            talk_size: 0,
            help_near_tiles: 0,
            help_half: Self::default_help_half(),
            intimate_permille: 0,
            relational_permille: 0,
            collective_permille: 0,
            relational_scale: Self::default_relational_scale(),
            others_k_permille: None,
        }
    }
}

impl Moving {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            surprise_permille: 250,
            push_permille: 100,
            recent_keep_permille: 700,
            usual_keep_permille: 950,
            water_trips: true,
            loss_percent: Self::default_loss_percent(),
            place_attach_permille: Self::default_place_attach_permille(),
            known_days: Self::default_known_days(),
            recall_price: Self::default_recall_price(),
            stay_keep_permille: Self::default_stay_keep_permille(),
            circle_size: Self::default_circle_size(),
            circle_keep_permille: Self::default_circle_keep_permille(),
            circle_near_points: Self::default_circle_near_points(),
            circle_near_tiles: Self::default_circle_near_tiles(),
            circle_walk_points: Self::default_circle_walk_points(),
            circle_fire_points: Self::default_circle_fire_points(),
            friend_points: Self::default_friend_points(),
            talk_size: Self::default_talk_size(),
            help_near_tiles: Self::default_help_near_tiles(),
            help_half: Self::default_help_half(),
            intimate_permille: Self::default_intimate_permille(),
            relational_permille: Self::default_relational_permille(),
            collective_permille: Self::default_collective_permille(),
            relational_scale: Self::default_relational_scale(),
            others_k_permille: Some(50),
        }
    }

    fn default_loss_percent() -> u32 {
        200
    }

    fn default_place_attach_permille() -> u32 {
        50
    }

    fn default_known_days() -> u32 {
        4
    }

    fn default_recall_price() -> u32 {
        20_000
    }

    fn default_stay_keep_permille() -> u32 {
        667
    }

    fn default_circle_size() -> u32 {
        40
    }

    fn default_circle_keep_permille() -> u32 {
        958
    }

    fn default_circle_near_points() -> u32 {
        1
    }

    fn default_circle_near_tiles() -> u32 {
        4
    }

    fn default_circle_walk_points() -> u32 {
        5
    }

    fn default_circle_fire_points() -> u32 {
        1
    }

    fn default_talk_size() -> u32 {
        4
    }

    fn default_help_near_tiles() -> u32 {
        1
    }

    fn default_help_half() -> u32 {
        16
    }

    fn default_intimate_permille() -> u32 {
        500
    }

    fn default_relational_permille() -> u32 {
        330
    }

    fn default_collective_permille() -> u32 {
        170
    }

    fn default_relational_scale() -> u32 {
        15
    }

    fn default_friend_points() -> u32 {
        50
    }

    /// Whether anybody can be surprised, and so move home.
    #[must_use]
    pub fn on(&self) -> bool {
        self.surprise_permille > 0
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.recent_keep_permille > 1000 || self.usual_keep_permille > 1000 {
            return Err(ContentError::Needs(
                "moving: recent_keep_permille and usual_keep_permille at most 1000",
            ));
        }
        if self.stay_keep_permille > 1000 || self.loss_percent < 100 || self.loss_percent > 1000 {
            return Err(ContentError::Needs(
                "moving: stay_keep_permille at most 1000, loss_percent 100 to 1000",
            ));
        }
        if self.circle_keep_permille > 1000
            || self.circle_size > 1000
            || self.intimate_permille + self.relational_permille + self.collective_permille > 3000
        {
            return Err(ContentError::Needs(
                "moving: circle_keep_permille and circle_size at most 1000, the three needs 3000",
            ));
        }
        Ok(())
    }
}

/// Company, a sense of the notebook (D53 amended 24 November 2026; the
/// project lead's rules of that day): a need of the body felt only at
/// night at the fire, where anyone present counts and family weighs no
/// more. It saturates fast, and a night fully alone weighs at most a day
/// of need, for the most sociable. It grades places only and never gives
/// an order. Every value is a D30 placeholder, named and explained in
/// `content/needs.ron`; nothing is tuned to a result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Company {
    /// What a night fully alone costs the most sociable body (sociability
    /// 100), in per mille of a day of need; a body of sociability `s`
    /// feels `s` per cent of it. 0: nobody feels company. At most 1000.
    pub alone_permille: u32,
    /// How many others at its fire are enough for the least sociable
    /// (sociability 0): more add nothing.
    pub enough_loner: u32,
    /// How many others are enough for the most sociable (100); between
    /// the two, in a straight line.
    pub enough_sociable: u32,
}

/// The dependence count (the children's lot, decided by the project lead
/// on 3 December 2026, the study `etude-enfants-2026-12-03.md` § 4): for
/// each body, with no age, the kilojoules each other gave it (at the
/// breast while it was carried, or eaten from a reserve where the other
/// laid food), the journées it was carried by each and the nights it lay
/// nearest each; and for each body, what it gave each other. Each count
/// fades by a `days`-th each nightfall: a mean over some `days`
/// journées. Every value is a D30 placeholder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Dependence {
    /// The journées the count looks back on: each fades by this part each
    /// nightfall. 0: nobody counts.
    pub days: u32,
    /// How near another must lie, in tiles on either axis, for a night
    /// near it: the nearest within this reach is counted.
    pub near_tiles: u32,
    /// How many others a body counts at most, each way: the least weighed
    /// goes when another comes.
    pub people: u32,
    /// Its innate attachment (D69, step 2): the per cent of what those
    /// who fed it give it a day that their going or staying weighs in its
    /// own weighing of a move, drawn even in this range for each body
    /// (Bowlby 1969; Ainsworth 1978: the system is innate, its strength
    /// varies between children). (0, 0): attachment weighs nothing.
    #[serde(default)]
    pub attachment_percent: (u32, u32),
    /// The alarm its body feels (hunger, thirst, cold, fatigue, sickness,
    /// the dark; Bowlby's natural clues to danger) raises its attachment
    /// by up to this per cent, at a full gauge.
    #[serde(default)]
    pub alarm_percent: u32,
    /// The share of what it ate that others gave it, in thousandths, its
    /// alarm counted, from which a body keeps to its person: it walks
    /// with it, stays within its sight, lies down by it, and lives at its
    /// home. 0: nobody keeps to anyone by the count.
    #[serde(default)]
    pub keeps_to_permille: u32,
    /// What attachment weighs at full force in a move's weighing, in per
    /// mille of a day of need (D69, amended 8 December 2026; the project
    /// lead: « c'est la loi de l'attachement… une loi du cerveau »), both
    /// ways: a body's figure going pulls it there, staying holds it here,
    /// by this times the attachment curve at its age
    /// (`ages.attachment_by_age`), its innate attachment and its alarm; a
    /// parent leaving a child of its own behind, by this times the curve
    /// at the child's age and its own care for its children. 0:
    /// attachment weighs nothing.
    #[serde(default)]
    pub attachment_permille: u32,
}

impl Dependence {
    /// Whether anybody counts.
    #[must_use]
    pub fn on(&self) -> bool {
        self.days > 0 && self.people > 0
    }

    /// Whether the count decides (D69, step 2): who keeps to whom, and
    /// attachment in a move's weighing.
    #[must_use]
    pub fn decides(&self) -> bool {
        self.on() && self.keeps_to_permille > 0
    }

    /// The innate attachment at a draw of 0 to 1000, in per cent.
    #[must_use]
    pub fn attachment_at(&self, draw: u64) -> u8 {
        let (lo, hi) = (
            u64::from(self.attachment_percent.0),
            u64::from(self.attachment_percent.1),
        );
        u8::try_from(lo + hi.saturating_sub(lo) * draw.min(1000) / 1000).unwrap_or(u8::MAX)
    }
}

impl Default for Company {
    /// Off: nobody feels company.
    fn default() -> Self {
        Self {
            alone_permille: 0,
            enough_loner: 2,
            enough_sociable: 6,
        }
    }
}

impl Company {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            alone_permille: 1000,
            enough_loner: 2,
            enough_sociable: 6,
        }
    }

    /// Whether anybody feels company.
    #[must_use]
    pub fn on(&self) -> bool {
        self.alone_permille > 0
    }

    /// What a night with `others` at its fire costs a body of sociability
    /// `sociable` (0 to 100), in per mille of a day of need: its whole
    /// need alone, nothing once enough are there, in proportion between.
    #[must_use]
    pub fn lacking_permille(&self, sociable: u8, others: u32) -> u64 {
        self.lacking_hundredths(sociable, u64::from(others) * 100)
    }

    /// [`Company::lacking_permille`] with the others counted in
    /// hundredths of a body.
    #[must_use]
    pub fn lacking_hundredths(&self, sociable: u8, others: u64) -> u64 {
        let s = u64::from(sociable.min(100));
        let need = u64::from(self.alone_permille) * s / 100;
        let enough = self.enough_hundredths(sociable);
        if enough == 0 {
            return 0;
        }
        let short = enough.saturating_sub(others);
        need * short / enough
    }

    /// How many others are enough at night for a body of `sociable`, in
    /// hundredths of a body: `enough_loner` for the least sociable to
    /// `enough_sociable` for the most, in a straight line between (D53;
    /// food per mouth and belonging: the scale of the night's safety).
    #[must_use]
    pub fn enough_hundredths(&self, sociable: u8) -> u64 {
        let s = u64::from(sociable.min(100));
        let (lo, hi) = (
            u64::from(self.enough_loner) * 100,
            u64::from(self.enough_sociable) * 100,
        );
        if hi >= lo {
            lo + (hi - lo) * s / 100
        } else {
            lo - (lo - hi) * s / 100
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.alone_permille > 1000 || (self.on() && self.enough_loner == 0) {
            return Err(ContentError::Needs(
                "company: alone_permille 1000 at most (a day of need); enough_loner at least 1",
            ));
        }
        if self.enough_loner > 1000 || self.enough_sociable > 1000 {
            return Err(ContentError::Needs("company: enough 1000 at most"));
        }
        Ok(())
    }
}

/// The evening's decisions (D56, decided by the project lead on 23
/// November 2026): after the accounts and the lessons, each present says
/// what it will do tomorrow, in the order of its will, and the others
/// join or not by their own perception. Every value is a D30
/// placeholder, named and explained in `content/needs.ron`; nothing is
/// tuned to a result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decisions {
    /// How many of its best places from the camp a present weighs when
    /// it speaks. 0: no decisions.
    pub choices: u32,
    /// A child younger than this, in years, keeps to its carer it sees
    /// (amended 1 December 2026, O16: before, it took its mother's
    /// decision at the fire). Read only without the dependence count
    /// deciding (D69, step 3: then its person by the count).
    #[serde(default)]
    pub follows_mother_years: u32,
    /// How many seasons of what it did a mind keeps (its habit), one
    /// byte a day: a long duration, written in seasons (D09); see
    /// [`Decisions::habit_days`].
    pub habit_seasons: u32,
    /// What each of those days weighs on going looking: a day it looked
    /// and found adds this many per cent of the chance, a day it looked
    /// for nothing takes it away.
    pub habit_weight: u32,
    /// The chance never falls under this per cent of itself.
    pub habit_floor: u32,
    /// On its way the caller stops and waits while a member not yet there
    /// stands farther from it than this, in tiles on each axis ("look
    /// behind"). 0: it never looks behind.
    pub behind_tiles: u32,
    /// The most it waits so in a day, in game minutes (a 1,440th of the
    /// game day).
    pub behind_wait_minutes: u32,
    /// How many dated facts on its companions a caller keeps (D56, PR 1
    /// ter: the evening's review), the oldest forgotten first. 0: no
    /// review, anybody joins anybody.
    #[serde(default)]
    pub facts_kept: u32,
    /// The review judges a companion on its last outings with the caller
    /// since the caller last told it "not with us tomorrow": this many.
    #[serde(default)]
    pub review_outings: u32,
    /// Of them, this many bad ones (waited for on the way, or back with
    /// less than a day of its need) and it is told "not with us
    /// tomorrow"; this many good ones in a row (neither) and it is called
    /// first, by name.
    #[serde(default)]
    pub review_bad: u32,
    /// One told "not with us tomorrow" weighs first the places it knows
    /// within this many game minutes of walk from the camp (a game minute
    /// a 1,440th of the game day; 40 tiles on each axis until 26 November
    /// 2026, the brain in walking time): those set aside may make their
    /// own group near the camp.
    #[serde(default)]
    pub near_camp_minutes: u32,
    /// The parts of the review in force (lot 5b, a measure of its causes):
    /// `set_aside` (the bad told "not with us tomorrow"), `aside_costs`
    /// (that costs them a failure of their confidence in gathering),
    /// `names` (the good called first, by name, their room kept). The
    /// facts are noted whenever `facts_kept` is above 0. All three when
    /// absent: the review as decided.
    #[serde(default = "review_parts_all")]
    pub review_parts: Vec<String>,
    /// Whether the caller of a group glances behind without a thought
    /// (the audit of wakes, 26 November 2026, step 3): walking to the
    /// group's place it looks behind every few seconds and thinks only
    /// when it sees a member to wait for; waiting at dawn for its members,
    /// it thinks when the last it waits for wakes and comes within reach
    /// (or its hour of waiting is up), and a member waiting by its caller
    /// when the caller sets off. False, or absent: a thought every few
    /// seconds, the rule before.
    #[serde(default)]
    pub behind_glance: bool,
    /// How lately a young child must have seen its carer, in game
    /// minutes, by day and by night, to walk to where it last saw her
    /// when it no longer sees her (O16, amended 1 December 2026).
    /// Absent: (0, 0), it never looks for her.
    #[serde(default)]
    pub carer_look_minutes: (u32, u32),
}

/// The parts of the review a caller may hold to ([`Decisions::review_parts`]).
pub const REVIEW_PARTS: [&str; 3] = ["set_aside", "aside_costs", "names"];

fn review_parts_all() -> Vec<String> {
    REVIEW_PARTS.iter().map(|&p| p.to_owned()).collect()
}

impl Default for Decisions {
    /// No decisions: each day is its own.
    fn default() -> Self {
        Self {
            choices: 0,
            follows_mother_years: 12,
            habit_seasons: 4,
            habit_weight: 50,
            habit_floor: 10,
            behind_tiles: 0,
            behind_wait_minutes: 0,
            facts_kept: 0,
            review_outings: 0,
            review_bad: 0,
            near_camp_minutes: 0,
            review_parts: review_parts_all(),
            behind_glance: false,
            carer_look_minutes: (0, 0),
        }
    }
}

impl Decisions {
    /// The days of what it did a mind keeps in a cycle of
    /// `days_per_cycle` days: its `habit_seasons` in whole days.
    #[must_use]
    pub fn habit_days(&self, days_per_cycle: u32) -> u32 {
        season_days(self.habit_seasons, days_per_cycle)
    }

    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            choices: 3,
            behind_tiles: 24,
            behind_wait_minutes: 30,
            facts_kept: 32,
            review_outings: 3,
            review_bad: 2,
            near_camp_minutes: 3,
            ..Self::default()
        }
    }

    /// Whether anybody decides anything at the fire.
    #[must_use]
    pub fn on(&self) -> bool {
        self.choices > 0
    }

    /// Whether a caller reviews its companions at the fire (D56, PR 1 ter).
    #[must_use]
    pub fn reviews(&self) -> bool {
        self.on() && self.facts_kept > 0
    }

    /// Whether the review holds to its part `part` ([`REVIEW_PARTS`]).
    #[must_use]
    pub fn review_holds(&self, part: &str) -> bool {
        self.review_parts.iter().any(|p| p == part)
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.habit_floor > 100 {
            return Err(ContentError::Needs("decisions: habit_floor is a per cent"));
        }
        if self.reviews() && (self.review_bad == 0 || self.review_bad > self.review_outings) {
            return Err(ContentError::Needs(
                "decisions: with facts_kept, review_bad 1 to review_outings",
            ));
        }
        if self
            .review_parts
            .iter()
            .any(|p| !REVIEW_PARTS.contains(&p.as_str()))
        {
            return Err(ContentError::Needs(
                "decisions: review_parts among set_aside, aside_costs, names",
            ));
        }
        Ok(())
    }
}

/// The will tempered, and a confidence by activity (D50 amended, D56;
/// decided by the project lead on 23 November 2026): four rules, each a
/// perception of oneself, the same for the will (its trials) and for each
/// activity (its days). Every value is a D30 placeholder, named and
/// explained in `content/needs.ron`; nothing is tuned to a result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Temperance {
    /// How many failures in a row cost nothing, by innate will: (will,
    /// failures), the wills rising, straight lines between.
    pub bears_by_innate: Vec<(u32, u32)>,
    /// What each failure past those costs, in thousandths of a point of
    /// will, times its rank past them: the first one this, the next twice
    /// this, and so on.
    pub failure_milli: u32,
    /// How often, in per cent, a trial is kept: the rarity a success is
    /// weighed by, so that average luck keeps the will where it is.
    pub kept_percent: u32,
    /// What one gains, in thousandths of a point, when another joins its
    /// call at the fire or copies a way it told.
    pub listened_milli: u32,
    /// The activities a confidence is held for, each with how often, in
    /// per cent, a day of it succeeds. Known: `explore` (a day looking:
    /// a place found and told new), `gather` (a day going to a place: a
    /// day of its need gathered), `stay` (a day it said nothing at the
    /// fire: none of its children under `follows_mother_years` hungry at
    /// night). Empty: no confidence by activity.
    pub activities: Vec<(String, u32)>,
    /// A will this high or higher is counted bold in the vivarium's page.
    pub bold_will: u32,
    /// A day of an activity that succeeds after successes in a row weighs
    /// more (D56, PR 1 ter: "reproducibility"): (successes in a row
    /// before it, per cent of its gain), rising, straight lines between,
    /// the last held beyond. Empty: every success weighs the same.
    #[serde(default)]
    pub streak_percent: Vec<(u32, u32)>,
    /// Whether a parent judges its day at the camp (`stay`) only by the
    /// children it sees (the audit of wakes, 26 November 2026, step 6):
    /// those at its camp at nightfall, with it; a child away is not
    /// judged. False, or absent: the hunger of all its children, wherever
    /// they are, the rule before.
    #[serde(default)]
    pub kin_seen: bool,
}

impl Default for Temperance {
    /// Off: the will moves by the trials' fixed steps.
    fn default() -> Self {
        Self {
            bears_by_innate: Vec::new(),
            failure_milli: 0,
            kept_percent: 25,
            listened_milli: 0,
            activities: Vec::new(),
            bold_will: 40,
            streak_percent: Vec::new(),
            kin_seen: false,
        }
    }
}

/// The temperament's dials (decision v3 § 7, lot 2, 19 December 2026):
/// each body's own patience and fear of losing. A dial has a birth point,
/// drawn from the run's seed and the body's id, and a learnt part that
/// life moves and that comes back toward the birth point (Roberts and Del
/// Vecchio 2000: traits hold, and hold more with age). Nothing moves a
/// learnt part yet: the hardships of a childhood (patience) and what the
/// kit and the tales teach of owning (the fear of losing) come later. The
/// spreads are of modern adults, students and rich countries, none
/// measured among foragers: a simplification, said as such. Every value
/// is a D30 placeholder, named and explained in `content/needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Temperament {
    /// The share of its learnt part a dial closes each season, in
    /// thousandths.
    pub return_permille: u32,
    /// The median patience: a better journée this many thousandths of a
    /// season ahead is worth half of one now (the hyperbola of Ainslie and
    /// Mazur). 0: nothing is discounted.
    pub patience_season_permille: u32,
    /// The spread of the patience at birth: the standard deviation of its
    /// logarithm, in thousandths.
    pub patience_spread_milli: u32,
    /// How much the patience at birth goes with the Willpower at birth: a
    /// correlation, in thousandths (Shamosh and Gray 2008).
    pub patience_will_milli: u32,
    /// The median fear of losing: a loss of what one holds weighs this
    /// share of a gain of the same size, in percent.
    pub loss_median_percent: u32,
    /// The spread of the fear of losing at birth: the standard deviation of
    /// its logarithm, in thousandths.
    pub loss_spread_milli: u32,
    /// The reserve toward the word (decision lot 3b): the median weight a
    /// stranger's word takes against an equally sure opinion of one's own,
    /// in percent (Bailey et al. 2023). The share of one's own opinion
    /// kept is the rest.
    #[serde(default = "word_median")]
    pub word_median_percent: u32,
    /// The spread of that weight at birth: the standard deviation of its
    /// logit, in thousandths.
    #[serde(default)]
    pub word_spread_milli: u32,
    /// How far toward the word a newborn leans, in thousandths of a
    /// deviation, the lean fading to nothing at `word_child_years`
    /// (Harris et al. 2018).
    #[serde(default)]
    pub word_child_milli: u32,
    /// See `word_child_milli`.
    #[serde(default)]
    pub word_child_years: u32,
    /// What a unit of a word lived as told lowers the reserve, and a unit
    /// found false raises it, in thousandths of a deviation of its
    /// learnt part (Fetchenhauer and Dunning 2010).
    #[serde(default)]
    pub word_step_milli: u32,
    /// The tolerance of the unknown (decision lot 3c): how far a deviation
    /// of the dial moves the rank one draws in a wide belief, in
    /// thousandths of the belief's deviation (Hauser et al. 2017).
    #[serde(default)]
    pub unknown_spread_milli: u32,
    /// How far up a newborn's tolerance of the unknown stands, in
    /// thousandths of a belief's deviation, sliding to nothing at
    /// `unknown_years` (Tymula et al. 2012).
    #[serde(default)]
    pub unknown_young_milli: u32,
    /// See `unknown_young_milli`.
    #[serde(default)]
    pub unknown_years: u32,
}

/// The weight of a stranger's word, absent from the content: Bailey et
/// al. 2023's mean.
fn word_median() -> u32 {
    39
}

impl Default for Temperament {
    /// Off: no discount, a loss as a gain, the same for all.
    fn default() -> Self {
        Self {
            return_permille: 0,
            patience_season_permille: 0,
            patience_spread_milli: 0,
            patience_will_milli: 0,
            loss_median_percent: 100,
            loss_spread_milli: 0,
            word_median_percent: word_median(),
            word_spread_milli: 0,
            word_child_milli: 0,
            word_child_years: 0,
            word_step_milli: 0,
            unknown_spread_milli: 0,
            unknown_young_milli: 0,
            unknown_years: 0,
        }
    }
}

impl Temperament {
    /// The same `patience` (thousandths of a season) and fear of losing
    /// (`loss`, percent) for all, no spread, no return: a test's.
    #[cfg(test)]
    #[must_use]
    pub fn even(patience: u32, loss: u32) -> Self {
        Self {
            patience_season_permille: patience,
            loss_median_percent: loss,
            ..Self::default()
        }
    }

    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            return_permille: 500,
            patience_season_permille: 1000,
            patience_spread_milli: 700,
            patience_will_milli: 250,
            loss_median_percent: 169,
            loss_spread_milli: 604,
            word_median_percent: 39,
            word_spread_milli: 800,
            word_child_milli: 1000,
            word_child_years: 16,
            word_step_milli: 20,
            unknown_spread_milli: 500,
            unknown_young_milli: 500,
            unknown_years: 30,
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.return_permille > 1000
            || self.patience_will_milli > 1000
            || self.loss_median_percent == 0
            || self.patience_spread_milli > 2000
            || self.loss_spread_milli > 2000
            || !(1..=99).contains(&self.word_median_percent)
            || self.word_spread_milli > 2000
            || self.word_child_milli > 3000
            || self.word_child_years > 100
            || self.word_step_milli > 1000
            || self.unknown_spread_milli > 3000
            || self.unknown_young_milli > 3000
            || self.unknown_years > 100
        {
            return Err(ContentError::Needs(
                "temperament: return_permille and patience_will_milli at most 1000, \
                 loss_median_percent above 0, word_median_percent 1 to 99, spreads at most 2000, \
                 word_child_milli at most 3000, word_child_years at most 100, word_step_milli at most 1000, \
                 unknown_spread_milli and unknown_young_milli at most 3000, unknown_years at most 100",
            ));
        }
        Ok(())
    }
}

/// The activities a confidence may be held for (D56), as the content
/// names them.
pub const ACTIVITIES: [&str; 4] = ["explore", "gather", "stay", "live"];

impl Temperance {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            bears_by_innate: vec![(0, 2), (100, 6)],
            failure_milli: 1000,
            kept_percent: 25,
            listened_milli: 500,
            activities: vec![
                ("explore".to_owned(), 75),
                ("gather".to_owned(), 50),
                ("stay".to_owned(), 90),
            ],
            bold_will: 40,
            streak_percent: vec![(0, 100), (4, 200)],
            // The switch of the audit of wakes at the rule before.
            kin_seen: false,
        }
    }

    /// Whether the will is tempered.
    #[must_use]
    pub fn on(&self) -> bool {
        !self.bears_by_innate.is_empty()
    }

    /// How many failures in a row cost nothing to one of `innate` will.
    #[must_use]
    pub fn bears(&self, innate: u8) -> u32 {
        u32::try_from(along(&self.bears_by_innate, u64::from(innate) * 1000, 1)).unwrap_or(u32::MAX)
    }

    /// The index in [`Temperance::activities`] of the activity `name`.
    #[must_use]
    pub fn activity(&self, name: &str) -> Option<usize> {
        self.activities.iter().position(|(n, _)| n == name)
    }

    /// What a day of an activity that succeeds `percent` times in a
    /// hundred gains when it succeeds, in thousandths of a point (D56,
    /// amended): one failure's cost times the odds against the success,
    /// (100 − `percent`) / `percent`, so that a success is worth what it
    /// was against. The failures borne free cost nothing, so average luck
    /// gains a little (since decision lot 2, 19 December 2026, nothing
    /// brings it back toward the innate will: the will and the confidences
    /// are bars moved by what one lives alone).
    #[must_use]
    pub fn day_success_milli(&self, percent: u32) -> u64 {
        let percent = u64::from(percent.clamp(1, 100));
        u64::from(self.failure_milli) * (100 - percent) / percent
    }

    /// What a day's success gains after `streak` successes in a row of
    /// the same activity (D56, PR 1 ter): [`Temperance::day_success_milli`]
    /// times the content's `streak_percent` at that streak.
    #[must_use]
    pub fn streak_success_milli(&self, percent: u32, streak: u32) -> u64 {
        let base = self.day_success_milli(percent);
        if self.streak_percent.is_empty() {
            return base;
        }
        base * along(&self.streak_percent, u64::from(streak) * 1000, 1) / 100
    }

    /// What a success ending `failures` failures in a row gains, in
    /// thousandths of a point, to one who bears `bears` of them free, when
    /// a success comes `percent` times in a hundred: the gain grows with
    /// the streak it ends, and is such that average luck (a success that
    /// often) gains on average what its failures cost. Integer sums, the
    /// same everywhere (D24).
    #[must_use]
    pub fn success_milli(&self, bears: u32, failures: u32, percent: u32) -> u64 {
        const SCALE: u128 = 1_000_000_000;
        let success = u128::from(percent.clamp(1, 100)) * SCALE / 100;
        let failure = SCALE - success;
        let (free, cost) = (u128::from(bears), u128::from(self.failure_milli));
        // The cost a streak of failures runs to, weighed by its chance.
        let (mut chance, mut loss) = (SCALE, 0_u128);
        for streak in 0..2_000_u128 {
            if streak > free {
                let past = streak - free;
                loss += chance * success / SCALE * cost * past * (past + 1) / 2;
            }
            chance = chance * failure / SCALE;
            if chance == 0 {
                break;
            }
        }
        // A success ends a streak of n one time in 1/success: (n + 1)
        // units.
        let unit = loss / SCALE * success / SCALE;
        u64::try_from(unit * (u128::from(failures) + 1)).unwrap_or(u64::MAX)
    }

    fn validate(&self) -> Result<(), ContentError> {
        let rising = self.bears_by_innate.windows(2).all(|p| p[0].0 < p[1].0);
        if !rising || self.kept_percent == 0 || self.kept_percent > 100 {
            return Err(ContentError::Needs(
                "temperance: bears_by_innate's wills rising, kept_percent 1 to 100",
            ));
        }
        if self
            .activities
            .iter()
            .any(|(n, p)| !ACTIVITIES.contains(&n.as_str()) || *p == 0 || *p > 100)
        {
            return Err(ContentError::Needs(
                "temperance: activities among explore, gather, stay, each succeeding 1 to 100 per cent",
            ));
        }
        if !self.streak_percent.windows(2).all(|p| p[0].0 < p[1].0) {
            return Err(ContentError::Needs(
                "temperance: streak_percent's streaks rising",
            ));
        }
        Ok(())
    }
}

/// The trust book (decision v3 piece 9, lot 3a, 20 December 2026; the
/// trust study `lot-5/confiance`, its § 3 as corrected by its audits, the
/// project lead on 9 December 2026: « c'est un oui pour tout… un seul
/// cœur »): one trust per person known, learnt from what one lived with
/// them, read by every credit ([`crate::memory::credit`]). It replaces
/// the reputation by activity (D56, PR 1 ter) and the records by activity
/// of one's verifications (D67). Every value is a D30 placeholder, named
/// and explained in `content/needs.ron`; nothing is tuned to a result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trust {
    /// The people a book keeps, at most (the lead's yes of 9 December
    /// 2026: 48, the same capacity for all). 0: no book, every person
    /// read as a stranger, nobody asks.
    pub known: u32,
    /// The weight of a stranger's « not sure », in units of evidence (a
    /// beta count started at one and one, Jøsang and Ismail 2002).
    pub prior_units: u32,
    /// What a place heard of, glanced at in passing, weighs against a
    /// day lived on someone's word, in per cent of a unit.
    pub glance_percent: u32,
    /// What a word found false weighs against one found as told, fresh,
    /// in per cent (Slovic 1993); an old one by what was left of its news.
    pub wrong_percent: u32,
    /// The units of evidence a person's word is judged on at most: past
    /// them, both counts shrink together.
    pub window_units: u32,
    /// The journées apart in which what was lived with someone loses half
    /// of its weight (a power-like fade, Wixted and Ebbesen 1991); its
    /// wrongs in twice as many (Buchner et al. 2009). Seen at one's fire,
    /// one is not apart.
    pub apart_days: u32,
    /// The units of « right » a child's trust in its attachment figure
    /// starts with (Corriveau and Harris 2009; D69's figure).
    pub figure_units: u32,
    /// Whether a call weighs by the trust in its caller (O26, 4 December
    /// 2026): above 0, a place called is worth what its caller said,
    /// believed at the credit in it at gathering, when more than one's own
    /// notes say.
    pub join_percent: u32,
    /// How many questions ("where is food?") are answered at one fire,
    /// apart from the accounts' slots. 0: nobody asks.
    pub questions_per_night: u32,
    /// The chance a stranger's word holds, as the kit teaches the people,
    /// in percent (decision lot 3b): what a book reads of someone it
    /// holds nothing of, and what one who does not check reads of anyone.
    #[serde(default = "stranger_credit")]
    pub stranger_percent: u32,
    /// The price of checking a teller (decision lot 3b), read with the
    /// Willpower (`brain::willpower`): one checks a teller when the share
    /// of its book's reading its evidence makes, in percent, times its
    /// will, reaches this. 0: everyone checks.
    #[serde(default)]
    pub check_price: u32,
}

/// The chance a stranger's word holds, absent from the content: the mean
/// credit a stranger had before lot 3b.
fn stranger_credit() -> u32 {
    56
}

impl Default for Trust {
    /// Off.
    fn default() -> Self {
        Self {
            known: 0,
            prior_units: 2,
            glance_percent: 0,
            wrong_percent: 0,
            window_units: 1,
            apart_days: 1,
            figure_units: 0,
            join_percent: 0,
            questions_per_night: 0,
            stranger_percent: stranger_credit(),
            check_price: 0,
        }
    }
}

impl Trust {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            known: 48,
            prior_units: 2,
            glance_percent: 25,
            wrong_percent: 200,
            window_units: 16,
            apart_days: 64,
            figure_units: 2,
            join_percent: 100,
            questions_per_night: 4,
            stranger_percent: 56,
            check_price: 400,
        }
    }

    /// Whether a book is kept.
    #[must_use]
    pub fn on(&self) -> bool {
        self.known > 0
    }

    /// What one lived event adds to a book, in hundredths of a unit
    /// (right, wrong): a word found as told (`right`) or false, weighing
    /// `percent` of a unit.
    #[must_use]
    pub fn event(&self, right: bool, percent: u64) -> (u64, u64) {
        if right {
            (percent, 0)
        } else {
            (0, percent * u64::from(self.wrong_percent) / 100)
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        if self.known > 256
            || !(1..=64).contains(&self.prior_units)
            || self.glance_percent > 100
            || self.wrong_percent > 400
            || !(1..=64).contains(&self.window_units)
            || self.apart_days == 0
            || self.figure_units > 64
            || !(1..=99).contains(&self.stranger_percent)
            || self.check_price > 10_000
        {
            return Err(ContentError::Needs(
                "trust: known 256 at most, prior and window 1 to 64 units, glance 100 %, wrong 400 %, apart 1 journée or more, figure 64 units, stranger 1 to 99 %, check price 10000 at most",
            ));
        }
        Ok(())
    }
}

/// The rules of thought that make a mind light (D53, decided by the
/// project lead on 22 November 2026): perceptions and gestures, never an
/// outcome. Placeholders (D30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thought {
    /// How far, in tiles on each axis, a body sees the trees and plants
    /// bearing food (its sight for water and for others is the terrain's,
    /// `movement.ron`): a bush is told from the grass closer than a lake
    /// or a walker.
    pub plant_sight_tiles: u32,
    /// The side, in tiles, of a place a body remembers trees and plants
    /// bearing food by (a corner, not a bush): divides a chunk's side
    /// ([`crate::map::CHUNK_SIZE`]), so a place lies in one chunk.
    pub place_tiles: u32,
    /// How many such places a body remembers: those worth most from
    /// where it last looked.
    pub places_remembered: u32,
    /// How far, in tiles on each axis, a body gathers a **patch** (D53,
    /// amended 25 November 2026): the plants of the same crop around the
    /// one it chose, picked one after the other without walking away. A
    /// small plant is worth the walk when its patch holds ten minutes of
    /// work, not itself alone. 0, or absent: each plant weighed alone.
    #[serde(default)]
    pub patch_tiles: u32,
    /// Whether food laid at or taken from a hearth's reserve (D58) makes
    /// the bodies of that hearth at the camp think again, awake or asleep.
    /// False, or absent: nobody (D58, amended 26 November 2026 by the
    /// project lead: one goes and looks at the hearth when hungry; the
    /// food laid there wakes no one). True: everyone at the camp, as
    /// before (the vivarium's `--wake-all`).
    #[serde(default)]
    pub hearth_wakes: bool,
    /// Whether a gather the body's own new intention stopped, or its
    /// falling asleep (`WorkEnd::Interrupted`), makes it think again
    /// (the audit of wakes, 26 November 2026, step 1: the echo of an
    /// order). True, or absent: it does, the rule before. False: it does
    /// not; it has just decided, and falling asleep has its own threshold.
    #[serde(default = "yes")]
    pub wake_on_interrupt: bool,
    /// Whether a sleeper thinks when it falls asleep, at dawn and dusk,
    /// and at a gauge past a threshold or an event while it sleeps on
    /// (the audit of wakes, step 2). True, or absent: it does, the rule
    /// before. False: it does not; it thinks when it wakes, or when it is
    /// parched and not collapsed (it gets up to drink, D45).
    #[serde(default = "yes")]
    pub wake_asleep: bool,
}

/// True: a switch whose absence keeps the rule before.
fn yes() -> bool {
    true
}

/// The campements (D64, the study `etude-campement-2026-12-02`, validated
/// by the project lead on 2 December 2026): the homes chained within
/// `chain_tiles` of each other are one campement. Where a home stands is
/// where one lies (D70): nothing places it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Camps {
    /// The chain's reach, in tiles: two homes nearer are of one campement.
    pub chain_tiles: u32,
}

impl Default for Camps {
    /// The placeholders of `content/needs.ron`.
    fn default() -> Self {
        Self { chain_tiles: 30 }
    }
}

impl Camps {
    fn validate(&self) -> Result<(), ContentError> {
        if self.chain_tiles == 0 || self.chain_tiles > 1024 {
            return Err(ContentError::Needs("camps: chain_tiles is 1 to 1024 tiles"));
        }
        Ok(())
    }
}

/// Where one lies (D70, step b of the campement, the study
/// `etude-campement-2026-12-02` § b): two laws of the world and of the
/// body, and the window of the count of the spot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The chance, in thousandths, that a sleeper wakes when a body lies
    /// down or gets up this many tiles from it at most (the greater
    /// distance on either axis), nearest first: `(tiles, permille)`.
    /// Beyond the last, none.
    pub wake_permille_by_tiles: Vec<(u32, u32)>,
    /// The journées after a night lain near one seen sick in which
    /// falling ill counts against that night (the count of the spot,
    /// D66's window).
    pub sick_window_nights: u32,
    /// The innate pair bond (D70, amended 4 December 2026), drawn skewed
    /// for each body: by percentile of the bodies (0 to 100), the per
    /// cent of its nights apart from its spouse that it feels as missing
    /// the partner's presence (Hazan and Shaver 1987: the mate as an
    /// attachment figure, its styles unevenly shared; Diamond, Hicks and
    /// Otter-Henderson 2008: partners sleep worse apart, the anxiously
    /// attached most). Empty: no bond felt, bit for bit as before.
    #[serde(default)]
    pub bond_innate: Vec<(u32, u32)>,
    /// How near a spouse lies, in tiles on either axis, for its presence
    /// to be felt in the night (touch, warmth, breath: side by side).
    #[serde(default = "Place::default_felt_tiles")]
    pub bond_felt_tiles: u32,
}

impl Place {
    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            wake_permille_by_tiles: vec![(1, 150), (2, 50)],
            sick_window_nights: 4,
            bond_innate: vec![(0, 5), (25, 20), (81, 60), (100, 100)],
            bond_felt_tiles: 1,
        }
    }

    fn default_felt_tiles() -> u32 {
        1
    }

    /// The innate pair bond at a draw of 0 to 1000, in per cent; 0
    /// without a table.
    #[must_use]
    pub fn bond_at(&self, permille: u64) -> u8 {
        if self.bond_innate.is_empty() {
            return 0;
        }
        u8::try_from(along(&self.bond_innate, permille.min(1000) * 100, 1).min(100))
            .expect("under 101")
    }

    /// The chance a sleeper `tiles` away wakes, in thousandths.
    #[must_use]
    pub fn wake_permille(&self, tiles: u32) -> u32 {
        self.wake_permille_by_tiles
            .iter()
            .find(|&&(t, _)| tiles <= t)
            .map_or(0, |&(_, p)| p)
    }

    /// The farthest a sleeper may be woken from, in tiles.
    #[must_use]
    pub fn reach_tiles(&self) -> u32 {
        self.wake_permille_by_tiles.last().map_or(0, |&(t, _)| t)
    }

    fn validate(&self) -> Result<(), ContentError> {
        let w = &self.wake_permille_by_tiles;
        if w.is_empty()
            || w.len() > 8
            || w.iter().any(|&(t, p)| t == 0 || t > 8 || p > 1000)
            || w.windows(2).any(|p| p[0].0 >= p[1].0)
        {
            return Err(ContentError::Needs(
                "place: wake_permille_by_tiles is 1 to 8 rising (tiles 1..=8, permille <= 1000)",
            ));
        }
        if self.sick_window_nights == 0 || self.sick_window_nights > 16 {
            return Err(ContentError::Needs("place: sick_window_nights is 1 to 16"));
        }
        if self.bond_innate.windows(2).any(|p| p[0].0 >= p[1].0)
            || self.bond_innate.iter().any(|p| p.0 > 100 || p.1 > 100)
            || self.bond_felt_tiles == 0
            || self.bond_felt_tiles > 8
        {
            return Err(ContentError::Needs(
                "place: bond_innate rising, every value at most 100; bond_felt_tiles 1 to 8",
            ));
        }
        Ok(())
    }
}

impl Default for Thought {
    /// The placeholders of `content/needs.ron`, but the switches of the
    /// audit of wakes (26 November 2026) at the rule before.
    fn default() -> Self {
        Self {
            plant_sight_tiles: 30,
            place_tiles: 16,
            places_remembered: 48,
            patch_tiles: 4,
            hearth_wakes: false,
            wake_on_interrupt: true,
            wake_asleep: true,
        }
    }
}

impl Thought {
    fn validate(&self) -> Result<(), ContentError> {
        if self.plant_sight_tiles == 0 {
            return Err(ContentError::Needs(
                "thought: plant_sight_tiles is 1 tile or more",
            ));
        }
        if self.place_tiles == 0 || !CHUNK_SIZE.is_multiple_of(self.place_tiles) {
            return Err(ContentError::Needs(
                "thought: place_tiles is 1 tile or more and divides a chunk's side",
            ));
        }
        if self.places_remembered == 0 {
            return Err(ContentError::Needs(
                "thought: places_remembered is 1 or more",
            ));
        }
        if self.patch_tiles > self.place_tiles {
            return Err(ContentError::Needs(
                "thought: patch_tiles is place_tiles at most",
            ));
        }
        Ok(())
    }
}

/// The evening fire and the common memory (D55, lot 4 of the simulation,
/// 22 November 2026): at the camp, those who came home tell what changed
/// for them in the day (a place seen, a water found, a way judged, how
/// they fared), and each listener gains an access to the records told,
/// never the world. Every value is a D30 placeholder, named and
/// explained in `content/needs.ron`; nothing is tuned to a result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fire {
    /// How many things a present body tells a night at most: its judged
    /// way, the water it found, then the places that changed for it, by
    /// their value from the camp. 0: no fire.
    pub told_per_night: u32,
    /// How many told things a grown listener keeps a night at most, and
    /// how many heard kept ways a mind holds.
    pub heard_max: u32,
    /// How many told things a listener keeps a night by its age: (years,
    /// count), the ages rising, straight lines between the points, the
    /// first held before and the last after; capped by `heard_max`. A
    /// child keeps fewer than a grown one.
    pub heard_by_age: Vec<(u32, u32)>,
    /// The three states of a kind at a place, by how many of its plants
    /// held food worth a step when looked at: bare under the first, some
    /// from the first to under the second, full from the second.
    pub place_buckets: (u32, u32),
    /// How many seasons of nights of a camp's hearth the vivarium's report
    /// shows (the well keeps no night, 7 December 2026). A long duration,
    /// written in seasons (D09); see [`Fire::hearth_nights`].
    pub hearth_seasons: u32,
    /// The most journées a told state is worth believing, whatever the
    /// listener remembers its kind bore (K12, 2 December 2026: before, a
    /// number of days for each hour of work a plant holds,
    /// `told_days_per_hour`, read in the content).
    pub told_days_max: u32,
    /// How many denials a present body tells a night at most, besides its
    /// `told_per_night`: places it found bare where the record it held
    /// said food. A denial takes no slot and reaches only those who hold
    /// a record of the place (lot 5a, D55 amended).
    pub denied_per_night: u32,
}

impl Default for Fire {
    /// No fire: nobody tells nor hears anything.
    fn default() -> Self {
        Self {
            told_per_night: 0,
            heard_max: 0,
            heard_by_age: vec![(0, 0)],
            place_buckets: (1, 4),
            hearth_seasons: 0,
            told_days_max: 20,
            denied_per_night: 0,
        }
    }
}

impl Fire {
    /// The nights of a camp's hearth the report shows in a cycle of
    /// `days_per_cycle` days: its `hearth_seasons` in whole days, a night
    /// each.
    #[must_use]
    pub fn hearth_nights(&self, days_per_cycle: u32) -> u32 {
        season_days(self.hearth_seasons, days_per_cycle)
    }

    /// The placeholders of `content/needs.ron` (D30).
    #[must_use]
    pub fn placeholders() -> Self {
        Self {
            told_per_night: 6,
            heard_max: 24,
            heard_by_age: vec![(2, 6), (8, 12), (14, 20), (16, 24)],
            place_buckets: (1, 4),
            hearth_seasons: 4,
            told_days_max: 20,
            denied_per_night: 6,
        }
    }

    /// Whether anybody ever tells or hears anything.
    #[must_use]
    pub fn on(&self) -> bool {
        self.told_per_night > 0 && self.heard_max > 0
    }

    /// How many told things a listener `age_milli` thousandths of a year
    /// old keeps a night.
    #[must_use]
    pub fn heard_at(&self, age_milli: u64) -> u32 {
        let by_age = along(&self.heard_by_age, age_milli, 1);
        u32::try_from(by_age)
            .unwrap_or(u32::MAX)
            .min(self.heard_max)
    }

    /// The state of a kind at a place from how many of its plants `held`
    /// food: 0 bare, 1 some, 2 full.
    #[must_use]
    pub fn bucket(&self, held: u32) -> u8 {
        if held >= self.place_buckets.1 {
            2
        } else {
            u8::from(held >= self.place_buckets.0)
        }
    }

    /// How many plants holding food a state stands for, at the least:
    /// what a listener takes a told state to mean.
    #[must_use]
    pub fn held_of(&self, bucket: u8) -> u32 {
        match bucket {
            0 => 0,
            1 => self.place_buckets.0,
            _ => self.place_buckets.1,
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        let rising = self.heard_by_age.windows(2).all(|p| p[0].0 < p[1].0);
        if self.heard_by_age.is_empty() || !rising {
            return Err(ContentError::Needs(
                "fire: heard_by_age not empty, its ages rising",
            ));
        }
        if self.place_buckets.0 == 0 || self.place_buckets.0 >= self.place_buckets.1 {
            return Err(ContentError::Needs(
                "fire: place_buckets is (some from, full from), 1 or more and rising",
            ));
        }
        if self.on() && self.hearth_seasons == 0 {
            return Err(ContentError::Needs(
                "fire: hearth_seasons is a season or more when the fire is on",
            ));
        }
        if self.on() && self.told_days_max == 0 {
            return Err(ContentError::Needs(
                "fire: told_days_max is a day or more when the fire is on",
            ));
        }
        Ok(())
    }
}

/// How the brains try, judge and copy their ways (D50, decided 22 November
/// 2026). Every value is a D30 placeholder, tuned by reading the
/// vivarium's page, never to remove the difficulty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trials {
    /// Days of distress in a row (hungry or thirsty at the day's end, or
    /// a day with no gather at all) before a body may start a trial.
    pub trial_after_days: u32,
    /// How many days a trial lasts, and how many days before it the
    /// judgement compares them with; also the days imitation looks back on.
    pub trial_days: u32,
    /// The daily chance to start a trial, in percent, by will: (will,
    /// percent), the wills rising, straight lines between the points, the
    /// first held before and the last after.
    pub try_percent_by_will: Vec<(u32, u32)>,
    /// The daily chance, in per mille, that a body of `will` with nothing
    /// wrong starts a trial all the same, a search for better (D50,
    /// amended 24 November 2026: the bold try when all is well): (will,
    /// per mille), as `try_percent_by_will`. None when absent.
    #[serde(default = "nobody_calm")]
    pub calm_try_permille_by_will: Vec<(u32, u32)>,
    /// What its notes of a place keep from one day to the next, in per
    /// mille (D53, amended 23 November 2026): the old nights fade, so a
    /// place that stops doing it good loses its grade.
    #[serde(default = "permille_1000")]
    pub lived_keep_permille: u32,
    /// The side of a grove, in tiles (D53, amended 24 November 2026):
    /// gathering is noted over a grove, drinking and sleeping over a
    /// place of `thought.place_tiles`. 64 when absent.
    #[serde(default = "grove_64")]
    pub grove_tiles: u32,
    /// What a day of light is worth to a body that gathered nothing
    /// lately, in per mille of a day of its need (D53, amended 24 November
    /// 2026): the time it walks is valued at what it gathers in a day, and
    /// this when it has nothing of its own to go by. A day when absent.
    #[serde(default = "permille_1000")]
    pub idle_day_permille: u32,
    /// At night at the camp, a body copies only from a camp-mate within
    /// this many tiles.
    pub imitate_tiles: u32,
    /// Its chance to copy one way a night, in percent, scaled by the
    /// mate's will (will 100: the whole percent; will 50: half).
    pub imitate_percent: u32,
    /// The innate will, drawn skewed (D50, amended 23 November 2026):
    /// (percentile, will), the percentiles rising from 0 to 100, straight
    /// lines between: most bodies timid, one or two adventurers in
    /// twenty-five. Empty: flat from 0 to 100, as before.
    #[serde(default)]
    pub will_innate: Vec<(u32, u32)>,
    /// What a kept trial adds to its body's will (acquired will), 0 to 100.
    #[serde(default)]
    pub will_step_kept: u32,
    /// What an abandoned trial takes from it.
    #[serde(default)]
    pub will_step_lost: u32,
    /// The lessons heard at the fire (D55): what a heard trial of the same
    /// change adds to that candidate's weight if kept, takes from it if
    /// abandoned, in per cent of the base weight of 100.
    #[serde(default)]
    pub lesson_weight: u32,
    /// A lesson older than this many seasons weighs half, older than
    /// twice it nothing: a long duration, written in seasons (D09); see
    /// [`Trials::lesson_days`].
    #[serde(default)]
    pub lesson_seasons: u32,
    /// The least weight a candidate keeps, in per cent of the base: a
    /// weight, never a ban.
    #[serde(default = "percent_100")]
    pub lesson_floor: u32,
    /// How much of the lessons a body heeds by its will, in per cent:
    /// (will, percent), the wills rising; the timid follow them whole, the
    /// adventurer in part.
    #[serde(default)]
    pub lesson_heed_by_will: Vec<(u32, u32)>,
    /// The ways judged on their own horizon rather than on `trial_days`
    /// (D50, amended on 23 November 2026, then counted in seasons the
    /// same day): (way, seasons). A way whose worth shows only over a
    /// season (a stock kept for the lean days, a night out or at the
    /// camp) is tried and judged on that many seasons, converted to days
    /// by the calendar ([`Trials::days_for`]), its own days and those
    /// heard, so that more trials no longer mean more blind draws and a
    /// longer year lengthens them with it. Ways: those of [`TRIAL_WAYS`];
    /// one not named is judged on `trial_days`, and never on fewer. A
    /// home is judged by its grade over its horizon (D50, amended 24
    /// November 2026).
    #[serde(default)]
    pub horizon_seasons: Vec<(String, u32)>,
    /// A deed heard is tried more readily than an invention (D57, the
    /// project lead, 25 November 2026: hearing makes one think of it more
    /// often): a body holding a heard deed of the hands it does not know
    /// gets an extra daily chance to try it, its usual chance by its will
    /// times this factor, by the number of different tellers it heard the
    /// deed from: (tellers, factor), the factor of the greatest count not
    /// above. Empty: no extra chance.
    #[serde(default)]
    pub heard_factor_by_tellers: Vec<(u32, u32)>,
    /// The least daily chance, in per mille, that any body starts a trial
    /// of any way, calm or in distress, whatever its will (D50, amended 25
    /// November 2026, the project lead: "au lieu d'avoir 5 fois 0, on a 5
    /// fois 0,1. Donc je pense qu'il faut le garder en permanence pour
    /// tout"): a will of 0 tries too, rarely; the extra chance of a heard
    /// deed multiplies from it when the will gives less. 0 when absent.
    #[serde(default)]
    pub try_floor_permille: u32,
}

/// The ways a trial may move, as the content names them (D50).
pub const TRIAL_WAYS: [&str; 2] = ["sleep_out", "hands"];

impl Default for Trials {
    /// Nobody tries anything nor copies anybody.
    fn default() -> Self {
        Self {
            trial_after_days: 0,
            trial_days: 1,
            try_percent_by_will: vec![(0, 0)],
            calm_try_permille_by_will: nobody_calm(),
            lived_keep_permille: 1000,
            grove_tiles: 64,
            idle_day_permille: 1000,
            imitate_tiles: 0,
            imitate_percent: 0,
            will_innate: Vec::new(),
            will_step_kept: 0,
            will_step_lost: 0,
            lesson_weight: 0,
            lesson_seasons: 0,
            lesson_floor: 100,
            lesson_heed_by_will: Vec::new(),
            horizon_seasons: Vec::new(),
            heard_factor_by_tellers: Vec::new(),
            try_floor_permille: 0,
        }
    }
}

impl Trials {
    /// The extra chance's factor for a deed heard from `tellers`
    /// different tellers (D57): 0 when none applies.
    #[must_use]
    pub fn heard_factor(&self, tellers: u32) -> u64 {
        self.heard_factor_by_tellers
            .iter()
            .filter(|(n, _)| *n <= tellers)
            .max_by_key(|(n, _)| *n)
            .map_or(0, |(_, f)| u64::from(*f))
    }

    /// The innate will of a body from a draw `permille` (0 to 1,000): read
    /// on the `will_innate` table at that percentile; flat without one.
    #[must_use]
    pub fn will_at(&self, permille: u64) -> u8 {
        let permille = permille.min(1000);
        let will = if self.will_innate.is_empty() {
            permille * 100 / 1000
        } else {
            // The table's percentiles are years to `along`: a tenth of a
            // per mille is a thousandth of a percentile.
            along(&self.will_innate, permille * 100, 1)
        };
        u8::try_from(will.min(100)).expect("under 101")
    }

    /// How much of the lessons a body of `will` heeds, in per cent; the
    /// whole without a table.
    #[must_use]
    pub fn heed_percent(&self, will: u8) -> u64 {
        if self.lesson_heed_by_will.is_empty() {
            return 100;
        }
        along(&self.lesson_heed_by_will, u64::from(will) * 1000, 1)
    }

    /// The daily chance, in percent, that a body of `will` starts a trial
    /// once in distress long enough.
    #[must_use]
    pub fn try_percent(&self, will: u8) -> u64 {
        along(&self.try_percent_by_will, u64::from(will) * 1000, 1)
    }

    /// The daily chance, in per mille, that a body of `will` with nothing
    /// wrong starts a trial all the same.
    #[must_use]
    pub fn calm_try_permille(&self, will: u8) -> u64 {
        along(&self.calm_try_permille_by_will, u64::from(will) * 1000, 1)
    }

    /// Whether anybody ever tries or copies anything.
    #[must_use]
    pub fn on(&self) -> bool {
        self.try_percent_by_will.iter().any(|p| p.1 > 0)
            || self.calm_try_permille_by_will.iter().any(|p| p.1 > 0)
            || self.try_floor_permille > 0
            || self.imitate_percent > 0
    }

    fn validate(&self) -> Result<(), ContentError> {
        let rising = self.try_percent_by_will.windows(2).all(|p| p[0].0 < p[1].0);
        let percent = |v: u32| v <= 100;
        if self.try_percent_by_will.is_empty()
            || !rising
            || self.try_percent_by_will.iter().any(|p| !percent(p.1))
            || self.calm_try_permille_by_will.is_empty()
            || !self
                .calm_try_permille_by_will
                .windows(2)
                .all(|p| p[0].0 < p[1].0)
            || self.calm_try_permille_by_will.iter().any(|p| p.1 > 1000)
            || self.lived_keep_permille > 1000
            || !(1..=1024).contains(&self.grove_tiles)
            || !percent(self.imitate_percent)
            || self.trial_days == 0
        {
            return Err(ContentError::Needs(
                "trials: try_percent_by_will not empty, its wills rising and its percents at \
                 most 100; calm_try_permille_by_will likewise, at most 1000; \
                 lived_keep_permille at most 1000; grove_tiles 1 to 1024; imitate_percent at \
                 most 100; trial_days positive",
            ));
        }
        let rising = |t: &[(u32, u32)]| t.windows(2).all(|p| p[0].0 < p[1].0);
        if !rising(&self.will_innate)
            || self
                .will_innate
                .iter()
                .any(|p| !percent(p.0) || !percent(p.1))
            || !percent(self.will_step_kept)
            || !percent(self.will_step_lost)
            || !percent(self.lesson_floor)
            || !rising(&self.lesson_heed_by_will)
            || self
                .lesson_heed_by_will
                .iter()
                .any(|p| !percent(p.0) || !percent(p.1))
        {
            return Err(ContentError::Needs(
                "trials: will_innate and lesson_heed_by_will rising, every value at most 100; \
                 will_step_kept, will_step_lost and lesson_floor at most 100",
            ));
        }
        if self
            .horizon_seasons
            .iter()
            .any(|(way, seasons)| !TRIAL_WAYS.contains(&way.as_str()) || *seasons == 0)
        {
            return Err(ContentError::Needs(
                "trials: horizon_seasons names known ways, each with seasons",
            ));
        }
        Ok(())
    }

    /// How many days a trial of the way `key` lasts and is judged on: its
    /// horizon in seasons, a season being a quarter of `days_per_year`
    /// in whole days (`seasons × days_per_year / 4`: 12 days a season in
    /// a fifty-day year), never under `trial_days`.
    #[must_use]
    pub fn days_for(&self, key: &str, days_per_year: u32) -> u32 {
        self.horizon_seasons
            .iter()
            .find(|(way, _)| way == key)
            .map_or(self.trial_days, |&(_, seasons)| {
                season_days(seasons, days_per_year).max(self.trial_days)
            })
    }

    /// Whether a trial of the way `key` is short: judged on `trial_days`,
    /// not on a horizon in seasons. A short trial is judged within one
    /// season (D50, amended 25 November 2026).
    #[must_use]
    pub fn short(&self, key: &str) -> bool {
        !self.horizon_seasons.iter().any(|(way, _)| way == key)
    }

    /// The days a lesson weighs whole in a cycle of `days_per_cycle`
    /// days: its `lesson_seasons` in whole days.
    #[must_use]
    pub fn lesson_days(&self, days_per_cycle: u32) -> u32 {
        season_days(self.lesson_seasons, days_per_cycle)
    }

    /// The longest of the trials' days: what a mind keeps of its days.
    #[must_use]
    pub fn longest_days(&self, days_per_year: u32) -> u32 {
        self.horizon_seasons
            .iter()
            .map(|&(_, seasons)| season_days(seasons, days_per_year))
            .fold(self.trial_days, u32::max)
    }
}

/// `seasons` seasons of a cycle of `days_per_year` days, in whole days
/// (rounded down): how every long duration written in seasons becomes
/// days under the world's calendar (D09).
fn season_days(seasons: u32, days_per_year: u32) -> u32 {
    let days = u64::from(seasons) * u64::from(days_per_year) / 4;
    u32::try_from(days).unwrap_or(u32::MAX)
}

/// Ages and sexes (lot 3 B, decided 17 November 2026): what a body needs
/// against a grown man, how fast it goes and what it carries, and the
/// infant carried and nursed until it is weaned. Ages in age-years
/// ([`crate::time::Calendar::days_per_age_year`]), never in cycles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ages {
    /// A body's need, its reserve and its strength by age, in percent of
    /// a grown man's: (years, percent), the ages rising, straight lines
    /// between them, the last held after.
    pub need_by_age: Vec<(u32, u32)>,
    /// A woman's, in percent of a man's of her age, from `woman_from_years`.
    pub woman_percent: u32,
    /// The age from which a woman needs `woman_percent`, and holds
    /// `woman_reserve_percent`.
    pub woman_from_years: u32,
    /// A woman's fat reserve, in percent of a man's of her age, from
    /// `woman_from_years` (D47, amended 25 November 2026: a woman carries
    /// more fat than a man, though she burns less).
    pub woman_reserve_percent: u32,
    /// A woman nursing an infant needs this much of her own need, in
    /// percent; the infant then burns nothing of its own.
    pub nursing_percent: u32,
    /// The age an infant is weaned at: until then it is carried, does not
    /// walk, and lives on its carrier's milk.
    pub weaned_years: u32,
    /// A child's pace by its age, in percent of a grown body's: (years,
    /// percent), the ages rising, straight lines between them, the first
    /// held before and the last after (the children's lot, 3 December
    /// 2026: a law of the body in a curve, no step at an age). Its walk
    /// and its gathering go at it. Empty: every age at 100.
    #[serde(default)]
    pub young_pace_by_age: Vec<(u32, u32)>,
    /// The force of attachment by the child's age, in percent of its full
    /// force (D69, amended 8 December 2026; the project lead: « c'est la
    /// loi de l'attachement, c'est pas quelque chose d'écrit précisément,
    /// c'est une loi du cerveau »; Bowlby 1969): (years, percent), the
    /// ages rising, straight lines between them, the first held before and
    /// the last after. Both ways: the child's pull towards its figure, and
    /// its parent's towards it. Empty: every age at 100.
    #[serde(default)]
    pub attachment_by_age: Vec<(u32, u32)>,
    /// The old from this age walk and gather at `slow_pace_percent` of a
    /// grown body's pace.
    pub slow_over_years: u32,
    /// See `slow_over_years`.
    pub slow_pace_percent: u32,
    /// One carrying an infant walks and gathers at this per cent of its
    /// pace (D56, decided by the project lead on 23 November 2026): a
    /// gesture of the body, never a rule of where to go. Absent: 100.
    #[serde(default = "percent_100")]
    pub carrying_pace_percent: u32,
    /// An infant's mass on its carrier, in grams: (at birth, weaned),
    /// straight between.
    pub infant_mass_g: (u32, u32),
    /// The weight a man should have by his age, full, in grams: (years,
    /// grams), the ages rising, straight lines between them, the last held
    /// after; a woman's `woman_percent` of it from `woman_from_years`.
    /// Read by the gap between a body's weight and this one
    /// ([`Needs::weight_lost_ppm`]). Empty: no weight read.
    #[serde(default)]
    pub weight_g_by_age: Vec<(u32, u32)>,
}

impl Default for Ages {
    fn default() -> Self {
        Self {
            need_by_age: vec![(0, 100)],
            woman_percent: 100,
            woman_from_years: 0,
            woman_reserve_percent: 100,
            nursing_percent: 100,
            weaned_years: 0,
            young_pace_by_age: Vec::new(),
            attachment_by_age: Vec::new(),
            slow_over_years: u32::MAX,
            slow_pace_percent: 100,
            carrying_pace_percent: 100,
            infant_mass_g: (0, 0),
            weight_g_by_age: Vec::new(),
        }
    }
}

/// A body's sex (lot 3 B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Sex {
    /// A woman or a girl.
    Female,
    /// A man or a boy.
    Male,
}

/// Births, background deaths and kinship (lot 3 C, decided 21 November
/// 2026; D49). Every value is a D30 placeholder. Ages in age-years; what
/// is counted in years follows the age-year (D09, amended 24 November
/// 2026), never the cycle of seasons; what is counted in days follows
/// the day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Life {
    /// A woman conceives from the first age to the last, both included.
    pub fertile_years: (u32, u32),
    /// Her spouse must be alive within this many tiles; a body takes a
    /// spouse within as many.
    pub mate_within_tiles: u32,
    /// The dawns over which her energy balance is read (D49, amended 23
    /// December 2026, fertility follows the balance): her reserve left now
    /// against its value this many dawns ago, or her oldest dawn kept when
    /// fewer have passed (none: flat).
    #[serde(default = "one")]
    pub conceive_gain_days: u32,
    /// Her chance to conceive in a quarter of an age-year, in percent, by
    /// her energy balance (D49, amended 23 December 2026): points (balance,
    /// chance per cent), the balance her reserve's mean gain a day over
    /// the last `conceive_gain_days` dawns in per cent of her day's need,
    /// negative for a deficit; rising, read between them, the first held
    /// below and the last above. Her fat level counts only at its end: a
    /// weak woman (`weak_percent`) never conceives. Empty: nobody
    /// conceives.
    #[serde(default)]
    pub conceive_percent_by_gain: Vec<(i32, u32)>,
    /// Two unmarried become spouses once one has slept within
    /// `mate_within_tiles` of the other this many dawns in a row (D49,
    /// amended 24 November 2026): couples form over time, among those who
    /// live together. 0: at once, the nearest at the body's hour. No
    /// courtship, no wedding: nights lived side by side (the project lead,
    /// 24 November 2026; named `court_days` before).
    #[serde(default, alias = "court_days")]
    pub together_nights: u32,
    /// Two unmarried of one hearth wed at dawn, at once (D49, amended 25
    /// November 2026; the project lead, choice A): both homes in one
    /// camp's place (`thought.place_tiles`, the hearth's key, D55, D58),
    /// the seeker taking the one nearest in age, the lower id between
    /// equals; the bodies of no hearth, or none to wed at theirs, court as
    /// `together_nights` says. False: courting alone.
    #[serde(default)]
    pub wed_at_hearth: bool,
    /// A woman of a hearth left unwed at dawn, once its unmarried have
    /// wed (`wed_at_hearth`), becomes the second wife of a married man of
    /// that hearth, the nearest in age, one with a single wife, not her
    /// kin (D49, amended 25 November 2026; the project lead: "je valide la
    /// deuxième femme"). Her spouse is he; his stays his first wife. False:
    /// one wife each.
    #[serde(default)]
    pub second_wife: bool,
    /// A pregnancy lasts this many quarters of an age-year, in whole days
    /// (`quarters × days_per_age_year / 4`; D09, amended 24 November 2026:
    /// seasons while the age-year was the cycle).
    pub pregnancy_quarters: u32,
    /// A pregnant woman needs this much of her own need, in percent.
    pub pregnant_percent: u32,
    /// A weak woman (under `Needs::weak_percent`) loses the child.
    pub lose_when_weak: bool,
    /// The share of boys among the newborn, in percent.
    pub boys_percent: u32,
    /// The mother's chance to die giving birth, in percent.
    pub childbirth_death_percent: u32,
    /// The days of her life a woman's milk keeps once no infant suckles
    /// (O21, 4 December 2026): it comes with a birth and is kept by
    /// nursing. Absent: 14.
    #[serde(default = "Life::default_milk_dries_age_days")]
    pub milk_dries_age_days: u32,
    /// The chance to die in an age-year by age, in thousandths: (age-years,
    /// per mille), the ages rising, straight lines between them, the last
    /// held after. Drawn every day with the age-year's chance divided by
    /// its days.
    pub death_by_age: Vec<(u32, u32)>,
    /// From this age a background death is of old age; before, of illness.
    pub old_age_from_years: u32,
    /// A body takes a spouse from the first age to the last, both
    /// included, and is taken as one between them.
    pub mate_years: (u32, u32),
}

impl Default for Life {
    /// Nobody conceives, couples or dies of age or illness.
    fn default() -> Self {
        Self {
            fertile_years: (0, 0),
            mate_within_tiles: 0,
            conceive_gain_days: 1,
            conceive_percent_by_gain: Vec::new(),
            together_nights: 0,
            wed_at_hearth: false,
            second_wife: false,
            pregnancy_quarters: 1,
            pregnant_percent: 100,
            lose_when_weak: false,
            boys_percent: 50,
            childbirth_death_percent: 0,
            milk_dries_age_days: Self::default_milk_dries_age_days(),
            death_by_age: vec![(0, 0)],
            old_age_from_years: 0,
            mate_years: (0, 0),
        }
    }
}

impl Life {
    fn default_milk_dries_age_days() -> u32 {
        14
    }

    /// The chance to die within an age-year at `age_milli` thousandths of
    /// an age-year, in thousandths.
    #[must_use]
    pub fn death_permille_per_year(&self, age_milli: u64) -> u64 {
        along(&self.death_by_age, age_milli, 1)
    }

    /// The chance to die today, in millionths: the age-year's, shared out
    /// over its `days_per_age_year` days, so a longer age-year does not
    /// kill more an age-year.
    #[must_use]
    pub fn death_ppm_per_day(&self, age_milli: u64, days_per_age_year: u32) -> u64 {
        self.death_permille_per_year(age_milli) * 1000 / u64::from(days_per_age_year.max(1))
    }

    /// Whether a woman that old conceives.
    #[must_use]
    pub fn is_fertile(&self, age_milli: u64) -> bool {
        let years = age_milli / 1000;
        (u64::from(self.fertile_years.0)..=u64::from(self.fertile_years.1)).contains(&years)
    }

    /// Whether a body that old takes, and is taken as, a spouse.
    #[must_use]
    pub fn mates(&self, age_milli: u64) -> bool {
        let years = age_milli / 1000;
        (u64::from(self.mate_years.0)..=u64::from(self.mate_years.1)).contains(&years)
    }

    fn validate(&self) -> Result<(), ContentError> {
        let rising = self.death_by_age.windows(2).all(|p| p[0].0 < p[1].0);
        let percent = |v: u32| v <= 100;
        if self.death_by_age.is_empty()
            || !rising
            || self.death_by_age.iter().any(|p| p.1 > 1000)
            || self.fertile_years.0 > self.fertile_years.1
            || self.mate_years.0 > self.mate_years.1
            || !self
                .conceive_percent_by_gain
                .windows(2)
                .all(|p| p[0].0 < p[1].0)
            || self.conceive_percent_by_gain.iter().any(|p| p.1 > 100)
            || self.conceive_gain_days == 0
            || !percent(self.boys_percent)
            || !percent(self.childbirth_death_percent)
            || self.pregnancy_quarters == 0
            || self.pregnant_percent < 100
        {
            return Err(ContentError::Needs(
                "life: death_by_age not empty, its ages rising and its per mille at most 1000; \
                 fertile_years and mate_years rising; the percents at most 100; \
                 conceive_percent_by_gain's gains rising; \
                 pregnancy_quarters and conceive_gain_days positive, \
                 pregnant_percent at least 100",
            ));
        }
        Ok(())
    }
}

/// Illness as episodes (D49, amended 26 November 2026; the study
/// `etude-maladie-2026-11-26.md`, validated by the project lead): two
/// ailments, each a chance a day to fall ill, a few days ill, then an end
/// drawn by the body. Every value a D30 placeholder in `needs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Illness {
    /// Serious episodes of the gut an age-year, by age (years, per mille),
    /// before the season and the exposure: straight lines between the
    /// points, as `death_by_age`.
    pub gut_by_age: Vec<(u32, u32)>,
    /// The same for the chest.
    pub chest_by_age: Vec<(u32, u32)>,
    /// The real chance an episode kills a body at the weight it should
    /// have, by age (years, in millionths), under
    /// the life rule's `old_age_from_years`; from it, the old age curve
    /// kills alone. Played times `death_compression`.
    pub death_real_ppm_by_age: Vec<(u32, u32)>,
    /// The clock's compression of illness (named 3 December 2026, the study
    /// `etude-maladie-2026-12-03.md` § 2.4): an age-year lasts eight
    /// journées, so episodes are shorter and fewer a life than the real
    /// ones, and each is this many times as deadly, for the deaths an
    /// age-year to stay a real people's.
    pub death_compression: u32,
    /// That chance by the gap between a body's weight and the weight it
    /// should have (a law of the body, 23 December 2026), under
    /// `young_to_years`: (thousandths of its weight lost, percent of the
    /// above), the losses rising, straight lines between them, the last
    /// held beyond (no source beyond). Olofin et al. 2013, the bands of
    /// weight-for-height at their middles.
    pub young_death_by_loss: Vec<(u32, u32)>,
    /// The age the curve above holds to, in years.
    pub young_to_years: u32,
    /// The same for a grown body, from `grown_from_years` (Global BMI
    /// Mortality Collaboration 2016, Zheng et al. 2011, Bhaskaran et al.
    /// 2018). The side of the too heavy waits for a body that can exceed
    /// its full weight.
    pub grown_death_by_loss: Vec<(u32, u32)>,
    /// The age the grown curve holds from, in years. Between the two ages
    /// the two curves are mixed along the age, a straight line: réglé, no
    /// source found for those ages.
    pub grown_from_years: u32,
    /// Days an episode of the gut lasts.
    pub gut_days: u32,
    /// Days an episode of the chest lasts.
    pub chest_days: u32,
    /// The gut's chance by season, in percent.
    pub gut_season_percent: BySeason<u32>,
    /// The chest's chance by season, in percent.
    pub chest_season_percent: BySeason<u32>,
    /// The fouling that doubles the gut's chance, in body-nights slept at
    /// a hearth's place.
    pub fouling_reference: u32,
    /// What a place keeps of its fouling from one dawn to the next, in
    /// thousandths.
    pub fouling_keep_permille: u32,
    /// The gut's chance of an infant nursed by a carrier not weak, in
    /// percent.
    pub nursed_gut_percent: u32,
    /// The chest's chance after a night whose cold reached
    /// `cold_points`, in percent.
    pub cold_chest_percent: u32,
    /// The cold at dawn, in points, that makes a cold night.
    pub cold_points: u32,
    /// The tiles within which a breath passes (D68): a body whose square of
    /// this half-side holds one sick of the chest breathes it.
    pub near_tiles: u32,
    /// The chance a night lying within `near_tiles` of one sick of the
    /// chest passes it, in per mille.
    pub night_near_permille: u32,
    /// The chance an hour awake within `near_tiles` of one sick of the
    /// chest, awake, passes it, in per mille.
    pub day_near_permille: u32,
    /// The journées from catching the gut to its signs, the least and the
    /// most (drawn between, both included).
    pub gut_incubation_days: (u32, u32),
    /// The same for the chest.
    pub chest_incubation_days: (u32, u32),
    /// The body-nights a night slept by one sick of the gut fouls its
    /// place with (a healthy sleeper fouls it with one).
    pub gut_sick_fouling_nights: u32,
    /// Days a body healed of an ailment cannot fall ill of it again.
    pub immune_days: u32,
    /// What a sick body burns more a day while its signs show, the fever,
    /// in percent of its day's need (D68, amended 3 December 2026).
    pub fever_percent: u32,
    /// How fast its two fatigues rise then, in percent of a healthy body's.
    pub sick_tire_percent: u32,
    /// What it can eat in a day then, in percent of a healthy body's.
    pub sick_appetite_percent: u32,
    /// The water a sick body of the gut loses more, in percent of its
    /// thirst's rise.
    pub gut_thirst_percent: u32,
    /// The thirst, in points, that dries a sick body when it reaches it at
    /// a dawn of its episode.
    pub dry_thirst_points: u32,
    /// The chance an episode kills a body dried, in percent of its own.
    pub dry_death_percent: u32,
}

impl Illness {
    /// The serious episodes of `ailment` an age-year at `age_milli`
    /// thousandths of an age-year, in thousandths, before the season and
    /// the exposure.
    #[must_use]
    pub fn episodes_permille(&self, ailment: crate::Ailment, age_milli: u64) -> u64 {
        match ailment {
            crate::Ailment::Gut => along(&self.gut_by_age, age_milli, 1),
            crate::Ailment::Chest => along(&self.chest_by_age, age_milli, 1),
        }
    }

    /// The chance an episode kills a body at the weight it should have,
    /// at `age_milli`, as played, in millionths: the real one times the
    /// clock's compression.
    #[must_use]
    pub fn death_ppm(&self, age_milli: u64) -> u64 {
        along(&self.death_real_ppm_by_age, age_milli, 1) * u64::from(self.death_compression)
    }

    /// What that chance is multiplied by for a body `age_milli` old that
    /// lost `lost_ppm` millionths of the weight it should have, in
    /// millionths: the young's curve to `young_to_years`, the grown's
    /// from `grown_from_years`, the two mixed along the age between
    /// (réglé).
    #[must_use]
    pub fn underweight_death_ppm(&self, age_milli: u64, lost_ppm: u64) -> u64 {
        let young = along(&self.young_death_by_loss, lost_ppm, 10_000);
        let grown = along(&self.grown_death_by_loss, lost_ppm, 10_000);
        let from = u64::from(self.young_to_years) * 1000;
        let to = u64::from(self.grown_from_years) * 1000;
        if age_milli <= from {
            young
        } else if age_milli >= to {
            grown
        } else {
            let (at, span) = (age_milli - from, to - from);
            (young * (span - at) + grown * at) / span
        }
    }

    /// The journées from catching `ailment` to its signs, the least and the
    /// most.
    #[must_use]
    pub fn incubation(&self, ailment: crate::Ailment) -> (u32, u32) {
        match ailment {
            crate::Ailment::Gut => self.gut_incubation_days,
            crate::Ailment::Chest => self.chest_incubation_days,
        }
    }

    /// Days an episode of `ailment` lasts, one at least.
    #[must_use]
    pub fn days(&self, ailment: crate::Ailment) -> u32 {
        match ailment {
            crate::Ailment::Gut => self.gut_days,
            crate::Ailment::Chest => self.chest_days,
        }
        .max(1)
    }

    /// The chance of `ailment` by season, in percent.
    #[must_use]
    pub fn season_percent(&self, ailment: crate::Ailment, season: Season) -> u32 {
        match ailment {
            crate::Ailment::Gut => self.gut_season_percent.get(season),
            crate::Ailment::Chest => self.chest_season_percent.get(season),
        }
    }

    fn validate(&self) -> Result<(), ContentError> {
        let table = |points: &[(u32, u32)]| {
            !points.is_empty()
                && points.windows(2).all(|p| p[0].0 < p[1].0)
                && points.iter().all(|p| p.1 <= 1000)
        };
        let deaths = !self.death_real_ppm_by_age.is_empty()
            && self
                .death_real_ppm_by_age
                .windows(2)
                .all(|p| p[0].0 < p[1].0)
            && self
                .death_real_ppm_by_age
                .iter()
                .all(|p| u64::from(p.1) * u64::from(self.death_compression) <= 1_000_000);
        let incubation = |(least, most): (u32, u32)| least >= 1 && least <= most;
        let curve = |points: &[(u32, u32)]| {
            !points.is_empty()
                && points.windows(2).all(|p| p[0].0 < p[1].0)
                && points.iter().all(|p| p.0 <= 1000 && p.1 <= 100_000)
        };
        if !table(&self.gut_by_age)
            || !table(&self.chest_by_age)
            || !deaths
            || self.death_compression == 0
            || self.fouling_reference == 0
            || self.fouling_keep_permille >= 1000
            || self.night_near_permille > 1000
            || self.day_near_permille > 1000
            || !incubation(self.gut_incubation_days)
            || !incubation(self.chest_incubation_days)
            || !(1..=100).contains(&self.sick_appetite_percent)
            || self.sick_tire_percent < 100
            || self.gut_days == 0
            || self.chest_days == 0
            || !curve(&self.young_death_by_loss)
            || !curve(&self.grown_death_by_loss)
            || self.young_to_years > self.grown_from_years
        {
            return Err(ContentError::Needs(
                "illness: the episodes' tables not empty, their ages rising and their per mille at \
                 most 1000; death_real_ppm_by_age not empty, its ages rising, each times death_compression \
                 at most a million; death_compression positive; fouling_reference positive; \
                 fouling_keep_permille under 1000; night_near_permille and day_near_permille at \
                 most 1000; each incubation one journée at least, its least not over its most; \
                 sick_appetite_percent from 1 to 100; sick_tire_percent at least 100; gut_days \
                 and chest_days positive; young_death_by_loss and grown_death_by_loss not empty, \
                 their losses rising to 1000 at most, their percents 100,000 at most; \
                 young_to_years not over grown_from_years",
            ));
        }
        Ok(())
    }
}

/// The value at `age_milli` thousandths of a year along `points`: (years,
/// value), the ages rising, each value scaled by `scale`, straight lines
/// between the points, the first held before and the last after.
impl Life {
    /// Her chance to conceive this quarter, in percent (D49, amended 23
    /// December 2026: fertility follows the energy balance): read on
    /// `conceive_percent_by_gain` at `gain`, her reserve's mean gain a day
    /// in per cent of her day's need, negative for a deficit; 0 when no
    /// table is given. The weak are barred by the caller.
    #[must_use]
    pub fn conceive_chance(&self, gain: i64) -> u64 {
        let points = &self.conceive_percent_by_gain;
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return 0;
        };
        if gain >= i64::from(last.0) {
            return u64::from(last.1);
        }
        if gain <= i64::from(first.0) {
            return u64::from(first.1);
        }
        for pair in points.windows(2) {
            let ((a, va), (b, vb)) = (
                (i64::from(pair[0].0), i64::from(pair[0].1)),
                (i64::from(pair[1].0), i64::from(pair[1].1)),
            );
            if (a..b).contains(&gain) {
                let at = va + (vb - va) * (gain - a) / (b - a);
                return u64::try_from(at).unwrap_or(0);
            }
        }
        u64::from(last.1)
    }
}

/// [`along`] at a scale of 10, without building the points again: the
/// tiredness reads its curves thousands of times a weighing (D61).
fn curve_at(points: &[(u32, u32)], milli: u64) -> u64 {
    let p = |i: usize| {
        let (x, v): (u32, u32) = points[i];
        (u64::from(x) * 1000, u64::from(v) * 10)
    };
    let n = points.len();
    if n == 0 {
        return 0;
    }
    if milli <= p(0).0 {
        return p(0).1;
    }
    for i in 1..n {
        let ((a, va), (b, vb)) = (p(i - 1), p(i));
        if (a..b).contains(&milli) {
            return if vb >= va {
                va + (vb - va) * (milli - a) / (b - a)
            } else {
                va - (va - vb) * (milli - a) / (b - a)
            };
        }
    }
    p(n - 1).1
}

fn along(points: &[(u32, u32)], age_milli: u64, scale: u64) -> u64 {
    let milli = |(years, value): (u32, u32)| (u64::from(years) * 1000, u64::from(value) * scale);
    let points: Vec<(u64, u64)> = points.iter().copied().map(milli).collect();
    let mut at = points.last().map_or(0, |p| p.1);
    if let Some(first) = points.first()
        && age_milli <= first.0
    {
        at = first.1;
    }
    for pair in points.windows(2) {
        let ((a, va), (b, vb)) = (pair[0], pair[1]);
        if (a..b).contains(&age_milli) {
            at = if vb >= va {
                va + (vb - va) * (age_milli - a) / (b - a)
            } else {
                va - (va - vb) * (age_milli - a) / (b - a)
            };
            break;
        }
    }
    at
}

impl Ages {
    /// The need, reserve and strength of a body `age_milli` thousandths of
    /// a year old, of `sex`, in thousandths of a grown man's.
    #[must_use]
    pub fn size_permille(&self, age_milli: u64, sex: Sex) -> u32 {
        self.scaled_permille(age_milli, sex, self.woman_percent)
    }

    /// The fat reserve of a body `age_milli` thousandths of a year old, of
    /// `sex`, in thousandths of a grown man's: its size by age, and a
    /// woman's own share (D47, amended 25 November 2026). A child's fat
    /// goes with its need, a simplification, named, to revisit (model B,
    /// 23 December 2026: a real child of five to ten holds half as many
    /// days of its need as a grown body).
    #[must_use]
    pub fn reserve_permille(&self, age_milli: u64, sex: Sex) -> u32 {
        self.scaled_permille(age_milli, sex, self.woman_reserve_percent)
    }

    /// The weight a body `age_milli` thousandths of a year old, of `sex`,
    /// should have, full, in grams (`weight_g_by_age`). 0 with no table.
    #[must_use]
    pub fn weight_g(&self, age_milli: u64, sex: Sex) -> u64 {
        if self.weight_g_by_age.is_empty() {
            return 0;
        }
        let grams = along(&self.weight_g_by_age, age_milli, 1);
        if sex == Sex::Female && age_milli >= u64::from(self.woman_from_years) * 1000 {
            grams * u64::from(self.woman_percent) / 100
        } else {
            grams
        }
    }

    fn scaled_permille(&self, age_milli: u64, sex: Sex, woman_percent: u32) -> u32 {
        let mut size = if self.need_by_age.is_empty() {
            1000
        } else {
            along(&self.need_by_age, age_milli, 10)
        };
        if sex == Sex::Female && age_milli >= u64::from(self.woman_from_years) * 1000 {
            size = size * u64::from(woman_percent) / 100;
        }
        u32::try_from(size).unwrap_or(u32::MAX)
    }

    /// Whether a body that old is still an infant, carried.
    #[must_use]
    pub fn is_infant(&self, age_milli: u64) -> bool {
        age_milli < u64::from(self.weaned_years) * 1000
    }

    /// The journées of life a body is an infant for, in a world of
    /// `days_per_age_year` journées a year of age: one is an infant while
    /// its age in journées is below it, as [`Ages::is_infant`] tells of its
    /// age in thousandths of years counted from journées
    /// (`days * 1000 / days_per_age_year`).
    #[must_use]
    pub fn infant_days(&self, days_per_age_year: u64) -> u64 {
        u64::from(self.weaned_years) * days_per_age_year
    }

    /// Its pace from its age, in percent: the old's, else the young's
    /// curve.
    #[must_use]
    pub fn age_pace_percent(&self, age_milli: u64) -> u32 {
        if age_milli / 1000 >= u64::from(self.slow_over_years) {
            self.slow_pace_percent
        } else if self.young_pace_by_age.is_empty() {
            100
        } else {
            u32::try_from(along(&self.young_pace_by_age, age_milli, 1)).unwrap_or(100)
        }
    }

    /// The force of attachment at `age_milli`, in percent of its full
    /// force ([`Ages::attachment_by_age`]).
    #[must_use]
    pub fn attachment_percent(&self, age_milli: u64) -> u32 {
        if self.attachment_by_age.is_empty() {
            100
        } else {
            u32::try_from(along(&self.attachment_by_age, age_milli, 1)).unwrap_or(100)
        }
    }

    /// Its strength from its age, in thousandths of a grown body's: its
    /// size by age, the same for both sexes (a simplification, named: a
    /// woman digs as well as a man of her age here).
    #[must_use]
    pub fn strength_permille(&self, age_milli: u64) -> u32 {
        self.size_permille(age_milli, Sex::Male)
    }

    /// An infant's mass at that age, in grams.
    #[must_use]
    pub fn infant_mass_g(&self, age_milli: u64) -> u32 {
        let (birth, weaned) = (
            u64::from(self.infant_mass_g.0),
            u64::from(self.infant_mass_g.1),
        );
        let span = u64::from(self.weaned_years) * 1000;
        if span == 0 {
            return self.infant_mass_g.1;
        }
        let at = age_milli.min(span);
        u32::try_from(birth + weaned.saturating_sub(birth) * at / span).unwrap_or(u32::MAX)
    }

    fn validate(&self) -> Result<(), ContentError> {
        let rising = self.need_by_age.windows(2).all(|p| p[0].0 < p[1].0);
        if self.need_by_age.is_empty()
            || !rising
            || self.need_by_age.iter().any(|p| p.1 == 0)
            || self.woman_percent == 0
            || self.woman_reserve_percent == 0
            || self.nursing_percent < 100
            || !(1..=100).contains(&self.slow_pace_percent)
            || !(1..=100).contains(&self.carrying_pace_percent)
            || self.infant_mass_g.0 > self.infant_mass_g.1
            || !self.weight_g_by_age.windows(2).all(|p| p[0].0 < p[1].0)
            || self
                .weight_g_by_age
                .iter()
                .any(|p| p.1 == 0 || p.1 > 1_000_000_000)
        {
            return Err(ContentError::Needs(
                "ages: need_by_age not empty, its ages rising and its percents positive; \
                 woman_percent and woman_reserve_percent positive, nursing_percent at least 100, slow_pace_percent and carrying_pace_percent 1 to 100, \
                 infant_mass_g rising; weight_g_by_age's ages rising and its grams from 1 to a thousand million",
            ));
        }
        Ok(())
    }
}

impl Needs {
    /// Whether a body with `gut_j` joules still passing is fed, its store
    /// of sugar refilling fast (D61): always, when no gut is kept.
    #[must_use]
    pub fn fed(&self, gut_j: u64) -> bool {
        self.gut_kj_per_hour == 0 || gut_j > 0
    }

    /// What the gut passes on of a grown body's stomach, in joules a game
    /// hour: its real rate (`gut_kj_per_hour`; lot 1d, 22 December 2026:
    /// the stomach at its real speed, the fat on the season's clock),
    /// steady till it is empty ([`crate::Condition::gut_passes_j`]).
    #[must_use]
    pub fn gut_j_per_hour(&self) -> u64 {
        u64::from(self.gut_kj_per_hour) * 1000
    }

    /// What the liver gives a day, in millionths of its whole store, with
    /// `lack_ppm` of it gone, and the share gone where that stretch ends
    /// ([`Needs::liver_empties`]): the slope of the stretch its store
    /// stands in; past the last point, the last stretch's.
    #[must_use]
    pub fn liver_stretch(&self, lack_ppm: u64) -> (u64, u64) {
        let (mut hour, mut gone) = (0u64, 0u64);
        let mut slope = 0;
        for &(h, g) in &self.liver_empties {
            let (h, g) = (u64::from(h), u64::from(g) * 1000);
            if h > hour && g > gone {
                slope = (g - gone) * 24 / (h - hour);
                if lack_ppm < g {
                    return (slope, g);
                }
                (hour, gone) = (h, g);
            }
        }
        (slope, 1_000_000)
    }

    /// The share of its pressing hunger a body's `ketosis` (millionths)
    /// stills, in millionths: none without it, all but
    /// [`Needs::hunger_dulled_floor_percent`] once it is whole.
    #[must_use]
    pub fn dulled_ppm(&self, ketosis: u32) -> u64 {
        let most = u64::from(100 - self.hunger_dulled_floor_percent.min(100));
        u64::from(ketosis.min(1_000_000)) * most / 100
    }

    /// [`Needs::liver_stretch`]'s slope.
    #[must_use]
    pub fn liver_draw_ppm_per_day(&self, lack_ppm: u64) -> u64 {
        self.liver_stretch(lack_ppm).0
    }

    /// Checks the fat reserve's values (lot 3).
    /// The sections of the needs, each by its own rules.
    fn validate_sections(&self) -> Result<(), ContentError> {
        self.ages.validate()?;
        self.life.validate()?;
        self.trials.validate()?;
        self.thought.validate()?;
        self.fire.validate()?;
        self.decisions.validate()?;
        self.temperance.validate()?;
        self.temperament.validate()?;
        self.trust.validate()?;
        self.company.validate()?;
        self.moving.validate()?;
        self.pooling.validate()?;
        if self.pooling.by_count && !self.dependence.decides() {
            return Err(ContentError::Needs(
                "pooling: by_count needs the dependence count deciding (dependence.keeps_to_permille)",
            ));
        }
        self.camps.validate()?;
        if let Some(trips) = &self.trips {
            trips.validate()?;
        }
        if let Some(tiredness) = &self.tiredness {
            tiredness.validate()?;
        }
        if let Some(sleep) = &self.sleep {
            sleep.validate()?;
        }
        self.worth.validate()?;
        self.problems.validate()?;
        self.carte.validate()?;
        if let Some(illness) = &self.illness {
            illness.validate()?;
        }
        if let Some(learning) = &self.learning {
            learning.validate()?;
        }
        if let Some(objective) = &self.objective {
            objective.validate()?;
        }
        if let Some(beasts) = &self.beasts {
            beasts.validate()?;
        }
        if let Some(pain) = &self.pain {
            pain.validate()?;
        }
        if let Some(place) = &self.place {
            place.validate()?;
        }
        if let Some(causes) = &self.causes {
            causes.validate()?;
        }
        if let Some(starting) = self.search.as_ref().and_then(|s| s.starting.as_ref()) {
            starting.validate()?;
        }
        self.hands.validate()
    }

    fn validate_reserve(&self) -> Result<(), ContentError> {
        if self.reserve_kj == 0
            || (self.stomach_g > 0 && self.gut_kj_per_hour == 0)
            || self.weak_percent > self.thin_percent
            || self.thin_percent > 100
            || !(1..=100).contains(&self.weak_pace_percent)
            || self.thrift_percent >= 100
            || !(1..=1000).contains(&self.thrift_at_spent_permille)
        {
            return Err(ContentError::Needs(
                "reserve_kj is positive, a stomach kept with a gut, \
                 weak_percent at most thin_percent at most 100, weak_pace_percent 1 to 100, \
                 thrift_percent under 100, thrift_at_spent_permille 1 to 1000",
            ));
        }
        Ok(())
    }

    /// What a body burns a day, in joules.
    #[must_use]
    pub fn need_j_per_day(&self) -> u64 {
        u64::from(self.hunger_per_day) * u64::from(self.kj_per_hunger_point) * 1000
    }

    /// The full reserve of the real body (`reserve_kj`), in joules.
    #[must_use]
    pub fn reserve_j(&self) -> u64 {
        u64::from(self.reserve_kj) * 1000
    }

    /// The last reserve of a body of `size_permille` (thousandths of a
    /// grown man) whose fat is `reserve_ppm` millionths of his, in joules
    /// (model B, 23 December 2026): its muscle to its size, and its fat
    /// under the healthy floor to its own fat. In life the two are burnt
    /// along with the fat from the first days and end together (Dulloo and
    /// Jacquet 1999); here they follow it, a simplification, named.
    #[must_use]
    pub fn last_reserve_j(&self, size_permille: u32, reserve_ppm: u32) -> u64 {
        u64::from(self.muscle_kj) * u64::from(size_permille.min(1000))
            + u64::from(self.last_fat_kj) * u64::from(reserve_ppm) / 1000
    }

    /// The weight a body lost, in millionths of the weight it should have
    /// (a law of the body, 23 December 2026): the kilos of its fat spent
    /// (`fat_spent_ppm` millionths of its reserve) and of its last reserve
    /// spent (`last_spent_ppm`: its muscle to its size, its last fat to
    /// its own fat), over its full weight at `age_milli` and `sex`
    /// ([`Ages::weight_g`]). 0 with no weight or no kilo's energy told.
    #[must_use]
    pub fn weight_lost_ppm(
        &self,
        (fat_spent_ppm, last_spent_ppm): (u64, u64),
        age_milli: u64,
        sex: Sex,
    ) -> u64 {
        let weight = self.ages.weight_g(age_milli, sex);
        let (fat_kj, lean_kj) = (
            u64::from(self.fat_kj_per_kg),
            u64::from(self.lean_kj_per_kg),
        );
        if weight == 0 || fat_kj == 0 || lean_kj == 0 {
            return 0;
        }
        let size = u64::from(self.ages.size_permille(age_milli, sex).min(1000));
        let fat = u64::from(self.ages.reserve_permille(age_milli, sex));
        // Grams: kilojoules times a body's thousandths, over a kilo's.
        let reserve_g = u64::from(self.reserve_kj) * fat / fat_kj;
        let last_g =
            u64::from(self.muscle_kj) * size / lean_kj + u64::from(self.last_fat_kj) * fat / fat_kj;
        let gone_g = (reserve_g * fat_spent_ppm.min(1_000_000)
            + last_g * last_spent_ppm.min(1_000_000))
            / 1_000_000;
        (gone_g * 1_000_000 / weight).min(1_000_000)
    }

    /// What the resting burn of a body that spent `spent_ppm` millionths
    /// of its fat has lost, in millionths (model B): a straight line
    /// (réglé) from nothing at a full reserve to `thrift_percent` at
    /// `thrift_at_spent_permille` spent, and no further.
    #[must_use]
    pub fn thrift_ppm(&self, spent_ppm: u64) -> u64 {
        let whole = u64::from(self.thrift_at_spent_permille.max(1)) * 1000;
        u64::from(self.thrift_percent) * 10_000 * spent_ppm.min(whole) / whole
    }

    /// The fat reserve's scale on a world of `calendar`, in millionths of
    /// the real body's (lot 1d, 22 December 2026): on the season's clock,
    /// a season of the game (a quarter of its cycle) over a real one (a
    /// quarter of [`REAL_DAYS_PER_YEAR`]), as a harvest is a real year's
    /// times the cycle's days over 365; whole on the body's clock. The one
    /// place the fat's size meets the calendar.
    #[must_use]
    pub fn reserve_scale_ppm(&self, calendar: &Calendar) -> u64 {
        match self.reserve_clock {
            Clock::Body => 1_000_000,
            Clock::Season => {
                u64::from(calendar.days_per_cycle()) * 1_000_000 / u64::from(REAL_DAYS_PER_YEAR)
            }
        }
    }
}

thread_local! {
    /// The place last found of each id ([`Content::material_index`]): a
    /// guess by the id's hash, checked before use.
    static FOUND: std::cell::RefCell<[(u64, usize); 256]> =
        const { std::cell::RefCell::new([(0, 0); 256]) };
}

/// Everything loaded from the content files, validated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Content {
    /// Materials, in file order.
    pub materials: Vec<Material>,
    /// Spawn rules, in file order.
    pub spawns: Vec<Spawn>,
    /// How bodies move.
    pub movement: Movement,
    /// How bodies hunger, freeze, tire and die.
    pub needs: Needs,
    /// The kinds of tree and where each grows (D37), in file order.
    pub species: Vec<Species>,
    /// The shrubs, plants and mushrooms, and the trees still to come
    /// (`flora.ron`), in file order by section.
    #[serde(default)]
    pub flora: Vec<crate::flora::Kind>,
    /// The rock regions under the ground (`geology.ron`, D42): drawn on
    /// worlds of the generator's version 2 on.
    #[serde(default)]
    pub geology: crate::geology::Geology,
    /// The trees of the open biomes' ground (`open_ground.ron`, D37):
    /// alone and in groves on the atlas's grassland, steppe and marsh.
    #[serde(default)]
    pub open_ground: crate::open_ground::OpenGround,
    /// What the trees and plants bear, when, and how much (`crops.ron`,
    /// D45), in file order.
    #[serde(default)]
    pub crops: Vec<crate::crops::Crop>,
    /// Fire in the world (`burning.ron`, D62): absent, nothing ever burns.
    /// The vivarium reads it; the game's server not yet (no client shows a
    /// flame).
    #[serde(default)]
    pub burning: Option<crate::burning::Burning>,
    /// The sounds of the peoples (`names.ron`, D72): the syllables their
    /// names are made of. Absent, nobody is named.
    #[serde(default)]
    pub names: crate::names::Sounds,
}

/// A kind of tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Species {
    /// Content id, `snake_case`, unique.
    pub id: String,
    /// Name shown to players.
    pub name: String,
    /// Height of a grown tree, in metres.
    pub height_m: f32,
    /// How much this species grows in each habitat, against the others
    /// there; habitats not listed have none of it.
    pub habitats: BTreeMap<Habitat, u32>,
    /// A big tree, standing on the woods' wide grid (8 m) with nothing
    /// small right under its crown; the others stand on the narrow one
    /// (4 m), between the big ones (D40).
    #[serde(default)]
    pub big: bool,
    /// How far its seeds fall from the tree that bears them, in metres
    /// (4 to [`MOST_SPREAD_M`]): heavy seeds (acorns, hazelnuts) close by,
    /// in tight groups; light ones on the wind (birch, pine) farther, in
    /// loose ones (D37).
    #[serde(default = "Species::default_spread")]
    pub spread_m: u32,
    /// A pioneer: the first to grow back in the openings of the woods.
    #[serde(default)]
    pub pioneer: bool,
    /// When its fruit shows on the tree (D48), if it shows any: acorns,
    /// nuts, cones. Out of it, or without it, the tree is drawn bare.
    #[serde(default)]
    pub fruit: Option<crate::crops::FruitWindow>,
    /// The material a body cuts from its trunk with an edge in hand
    /// (D57); `None`: cutting it gives nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bark: Option<String>,
}

/// Farthest a species' seeds may fall ([`Species::spread_m`]): the trees
/// look for the trees that seeded them this far around, no farther.
pub const MOST_SPREAD_M: u32 = 36;

impl Species {
    fn default_spread() -> u32 {
        20
    }
}

/// Gauge points a day, percents past the ones already bounded, grams of
/// a meal, kilojoules of a point: a thousand times today's values.
const MILLION: u64 = 1_000_000;
/// Weights and small percents, where only the ratio counts.
const WEIGHT: u64 = 10_000;
/// Tiles of sight, within, reach, spread; years of an age; metres.
const THOUSAND: u64 = 1000;

/// [`Content::validate_bounds`]: `value` at most `max`, else the refusal
/// naming the file and the field.
fn at_most(
    file: &'static str,
    field: impl Into<String>,
    value: impl Into<u64>,
    max: u64,
) -> Result<(), ContentError> {
    if value.into() > max {
        return Err(ContentError::TooLarge {
            file,
            field: field.into(),
            max,
        });
    }
    Ok(())
}

/// [`at_most`] for a length in metres: finite, a kilometre at most.
fn metres(file: &'static str, field: impl Into<String>, value: f32) -> Result<(), ContentError> {
    if !(value.is_finite() && value <= 1000.0) {
        return Err(ContentError::TooLarge {
            file,
            field: field.into(),
            max: THOUSAND,
        });
    }
    Ok(())
}

/// Why content was refused.
#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    /// A file does not parse.
    #[error("{file}: {source}")]
    Parse {
        /// Which file.
        file: &'static str,
        /// The parser's error, with its position.
        #[source]
        source: ron::error::SpannedError,
    },
    /// Two materials share an id.
    #[error("material `{0}` is defined twice")]
    DuplicateMaterial(String),
    /// A rule names a material that does not exist.
    #[error("spawn rule {index} names unknown material `{material}`")]
    UnknownMaterial {
        /// Position of the rule in the file, from 0.
        index: usize,
        /// The id it used.
        material: String,
    },
    /// A value is outside what makes sense.
    #[error("material `{id}`: {what}")]
    InvalidValue {
        /// Which material.
        id: String,
        /// What is wrong.
        what: &'static str,
    },
    /// A spawn density above one piece per tile.
    #[error("spawn rule {index}: per_thousand {per_thousand} is above 1000")]
    TooDense {
        /// Position of the rule in the file, from 0.
        index: usize,
        /// The value.
        per_thousand: u32,
    },
    /// The rock regions make no sense.
    #[error("geology: {0}")]
    Geology(&'static str),
    /// The open ground's trees make no sense.
    #[error("open ground: {0}")]
    OpenGround(&'static str),
    /// A crop names a kind or a material that does not exist, or makes
    /// no sense.
    #[error("crop `{gives}` on `{on}`: {what}")]
    Crop {
        /// The kind bearing it.
        on: String,
        /// The material it gives.
        gives: String,
        /// What is wrong.
        what: &'static str,
    },
    /// A kind of tree is defined twice or makes no sense.
    #[error("species `{id}`: {what}")]
    Species {
        /// Which species.
        id: String,
        /// What is wrong.
        what: &'static str,
    },
    /// A value is past what the simulation can carry in its arithmetic
    /// (a rate, a mass, a budget): the file and the field are named.
    #[error("{file}: {field} is at most {max}")]
    TooLarge {
        /// The file.
        file: &'static str,
        /// The field, with the entry's id where there are several.
        field: String,
        /// The ceiling.
        max: u64,
    },
    /// The movement rules are incomplete or senseless.
    #[error("movement: {0}")]
    Movement(&'static str),
    /// The needs rules are senseless.
    #[error("needs: {0}")]
    Needs(&'static str),
    /// The laws of fire are senseless (`burning.ron`).
    #[error("burning: {0}")]
    Burning(&'static str),
    /// The sounds of the peoples are senseless (`names.ron`).
    #[error("names: {0}")]
    Names(&'static str),
    /// A spawn rule is senseless.
    #[error("spawn rule {index}: {what}")]
    Spawn {
        /// Position of the rule in the file, from 0.
        index: usize,
        /// What is wrong.
        what: &'static str,
    },
}

impl Content {
    /// Parses the content files and validates them together.
    pub fn from_ron(
        materials: &str,
        spawns: &str,
        movement: &str,
        needs: &str,
    ) -> Result<Self, ContentError> {
        let materials = ron::from_str(materials).map_err(|source| ContentError::Parse {
            file: "materials.ron",
            source,
        })?;
        let spawns = ron::from_str(spawns).map_err(|source| ContentError::Parse {
            file: "spawns.ron",
            source,
        })?;
        let movement = ron::from_str(movement).map_err(|source| ContentError::Parse {
            file: "movement.ron",
            source,
        })?;
        let needs = ron::from_str(needs).map_err(|source| ContentError::Parse {
            file: "needs.ron",
            source,
        })?;
        let mut content = Self {
            materials,
            spawns,
            movement,
            needs,
            species: Vec::new(),
            flora: Vec::new(),
            geology: crate::geology::Geology::default(),
            open_ground: crate::open_ground::OpenGround::default(),
            crops: Vec::new(),
            burning: None,
            names: crate::names::Sounds::default(),
        };
        content.validate()?;
        content.validate_bounds()?;
        for index in 0..content.spawns.len() {
            content.spawns[index].piece_g = content
                .material(&content.spawns[index].material)
                .map_or(0, Material::mass_g);
        }
        Ok(content)
    }

    /// The same content with the kinds of tree of `species` (the text of
    /// `species.ron`).
    pub fn with_species(mut self, species: &str) -> Result<Self, ContentError> {
        self.species = ron::from_str(species).map_err(|source| ContentError::Parse {
            file: "species.ron",
            source,
        })?;
        self.validate()?;
        Ok(self)
    }

    /// The same content with the flora of `flora` (the text of
    /// `flora.ron`).
    pub fn with_flora(mut self, flora: &str) -> Result<Self, ContentError> {
        self.flora = crate::flora::parse(flora).map_err(|source| ContentError::Parse {
            file: "flora.ron",
            source,
        })?;
        self.validate()?;
        Ok(self)
    }

    /// The same content with the rock regions of `geology` (the text of
    /// `geology.ron`).
    pub fn with_geology(mut self, geology: &str) -> Result<Self, ContentError> {
        self.geology = ron::from_str(geology).map_err(|source| ContentError::Parse {
            file: "geology.ron",
            source,
        })?;
        self.geology.check().map_err(ContentError::Geology)?;
        self.validate_bounds()?;
        Ok(self)
    }

    /// The same content with the open biomes' trees of `open_ground`
    /// (the text of `open_ground.ron`).
    pub fn with_open_ground(mut self, open_ground: &str) -> Result<Self, ContentError> {
        self.open_ground = ron::from_str(open_ground).map_err(|source| ContentError::Parse {
            file: "open_ground.ron",
            source,
        })?;
        self.open_ground.check().map_err(ContentError::OpenGround)?;
        Ok(self)
    }

    /// The same content with the laws of fire of `burning` (the text of
    /// `burning.ron`, D62), after the materials it burns.
    pub fn with_burning(mut self, burning: &str) -> Result<Self, ContentError> {
        let law: crate::burning::Burning =
            ron::from_str(burning).map_err(|source| ContentError::Parse {
                file: "burning.ron",
                source,
            })?;
        law.check(&self).map_err(ContentError::Burning)?;
        self.burning = Some(law);
        Ok(self)
    }

    /// The same content with the sounds of the peoples of `names` (the
    /// text of `names.ron`, D72).
    pub fn with_names(mut self, names: &str) -> Result<Self, ContentError> {
        let sounds: crate::names::Sounds =
            ron::from_str(names).map_err(|source| ContentError::Parse {
                file: "names.ron",
                source,
            })?;
        sounds.check().map_err(ContentError::Names)?;
        self.names = sounds;
        Ok(self)
    }

    /// The same content with the crops of `crops` (the text of
    /// `crops.ron`): after the trees and the flora, whose kinds bear them.
    pub fn with_crops(mut self, crops: &str) -> Result<Self, ContentError> {
        self.crops = crate::crops::parse(crops).map_err(|source| ContentError::Parse {
            file: "crops.ron",
            source,
        })?;
        self.validate_crops()?;
        self.validate_bounds()?;
        Ok(self)
    }

    /// Checks the crops: each borne by a tree or a plant of the content,
    /// giving one of its materials, sensible (`crops::check`), and no
    /// kind giving the same material twice.
    fn validate_crops(&self) -> Result<(), ContentError> {
        let mut seen = BTreeSet::new();
        for crop in &self.crops {
            let invalid = |what| ContentError::Crop {
                on: crop.on.clone(),
                gives: crop.gives.clone(),
                what,
            };
            let borne = self.species.iter().any(|s| s.id == crop.on)
                || self.flora.iter().any(|k| k.id == crop.on);
            if !borne {
                return Err(invalid("no tree or plant of that id"));
            }
            if self.material(&crop.gives).is_none() {
                return Err(invalid("no material of that id"));
            }
            if !seen.insert((crop.on.as_str(), crop.gives.as_str())) {
                return Err(invalid("defined twice"));
            }
            if let Some(what) = crate::crops::check(crop) {
                return Err(invalid(what));
            }
        }
        Ok(())
    }

    /// Checks the flora: unique ids (among the trees too), and each kind
    /// sensible (`flora::check`).
    fn validate_flora(&self) -> Result<(), ContentError> {
        // A host may be a tree of the game or one still to come.
        let trees: Vec<&str> = self
            .species
            .iter()
            .map(|s| s.id.as_str())
            .chain(
                self.flora
                    .iter()
                    .filter(|k| k.family == crate::flora::Family::Tree)
                    .map(|k| k.id.as_str()),
            )
            .collect();
        let mut ids: BTreeSet<&str> = self.species.iter().map(|s| s.id.as_str()).collect();
        for kind in &self.flora {
            let invalid = |what| ContentError::Species {
                id: kind.id.clone(),
                what,
            };
            if !ids.insert(kind.id.as_str()) {
                return Err(invalid("defined twice (in flora.ron or species.ron)"));
            }
            if let Some(what) = crate::flora::check(kind, &trees) {
                return Err(invalid(what));
            }
        }
        Ok(())
    }

    /// Checks the kinds of tree: unique ids, a name, a sensible height,
    /// and somewhere to grow.
    fn validate_species(&self) -> Result<(), ContentError> {
        let mut species_ids = BTreeSet::new();
        for species in &self.species {
            let invalid = |what| ContentError::Species {
                id: species.id.clone(),
                what,
            };
            if !species_ids.insert(species.id.as_str()) {
                return Err(invalid("defined twice"));
            }
            if species.id.is_empty()
                || !species
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            {
                return Err(invalid("id must be snake_case ASCII"));
            }
            if species.name.trim().is_empty() {
                return Err(invalid("name is empty"));
            }
            if !(species.height_m.is_finite() && (0.5..=40.0).contains(&species.height_m)) {
                return Err(invalid("height_m is 0.5 to 40"));
            }
            if species.habitats.values().all(|w| *w == 0) {
                return Err(invalid("grows nowhere"));
            }
            if !(4..=MOST_SPREAD_M).contains(&species.spread_m) {
                return Err(invalid("spread_m is 4 to 36"));
            }
            if let Some(what) = species.fruit.as_ref().and_then(crate::crops::check_window) {
                return Err(invalid(what));
            }
        }
        Ok(())
    }

    /// Checks a material's keeping and wear are written in days or in
    /// seasons, never both (D09).
    fn validate_keeping(&self) -> Result<(), ContentError> {
        for material in &self.materials {
            let invalid = |what| ContentError::InvalidValue {
                id: material.id.clone(),
                what,
            };
            if material.wears_days > 0 && material.wears_seasons > 0 {
                return Err(invalid("wears in days or in seasons, not both"));
            }
            if material
                .food
                .is_some_and(|food| food.keeps_days > 0 && food.keeps_seasons > 0)
            {
                return Err(invalid("food keeps days or seasons, not both"));
            }
        }
        Ok(())
    }

    /// Checks what the gestures of the hands read (D57): the scales of
    /// a material, and that a tree's bark is a material.
    fn validate_gestures(&self, ids: &BTreeSet<&str>) -> Result<(), ContentError> {
        if self.materials.len() >= usize::from(crate::brain::EMBERS) {
            return Err(ContentError::Needs("too many materials"));
        }
        if self.species.len() >= usize::from(crate::brain::BRANCH) {
            return Err(ContentError::Needs("too many species"));
        }
        if let Some(trees) = &self.needs.hands.trees
            && [&trees.wood, &trees.chips, &trees.log]
                .iter()
                .any(|id| !ids.contains(id.as_str()))
        {
            return Err(ContentError::Needs(
                "hands.trees: wood, chips and log name materials",
            ));
        }
        if let Some(water) = &self.needs.hands.water
            && !self
                .materials
                .iter()
                .any(|m| m.id == water.material && m.liquid())
        {
            return Err(ContentError::Needs(
                "hands.water: material names a liquid material",
            ));
        }
        for material in &self.materials {
            let invalid = |what| ContentError::InvalidValue {
                id: material.id.clone(),
                what,
            };
            if material.edge > 10
                || material.suppleness > 10
                || material.toughness > 10
                || material.tightness > 10
            {
                return Err(invalid(
                    "edge, suppleness, toughness and tightness are 0 to 10",
                ));
            }
            if material.liquid() && material.food.is_some() {
                return Err(invalid("a liquid is no food"));
            }
            if (material.form == Form::Sheet) != (material.area_dm2 > 0) || material.area_dm2 > 400
            {
                return Err(invalid(
                    "a sheet has an area_dm2 of 1 to 400, nothing else has one",
                ));
            }
            if material.days_worn(4) > 0 && material.food.is_some() {
                return Err(invalid("food spoils by its keeping, it does not wear"));
            }
        }
        for species in &self.species {
            if species
                .bark
                .as_ref()
                .is_some_and(|bark| !ids.contains(bark.as_str()))
            {
                return Err(ContentError::Species {
                    id: species.id.clone(),
                    what: "bark names no material",
                });
            }
        }
        Ok(())
    }

    /// Checks ids are unique, references resolve and values make sense.
    pub fn validate(&self) -> Result<(), ContentError> {
        let mut ids = BTreeSet::new();
        for material in &self.materials {
            if !ids.insert(material.id.as_str()) {
                return Err(ContentError::DuplicateMaterial(material.id.clone()));
            }
            let invalid = |what| ContentError::InvalidValue {
                id: material.id.clone(),
                what,
            };
            if material.id.is_empty()
                || !material
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            {
                return Err(invalid("id must be snake_case ASCII"));
            }
            if material.name.trim().is_empty() {
                return Err(invalid("name is empty"));
            }
            if material.description.trim().is_empty() {
                return Err(invalid("description is empty"));
            }
            if !(material.mass_kg.is_finite() && material.mass_kg > 0.0) {
                return Err(invalid("mass_kg must be positive"));
            }
            if material.hardness > 10 {
                return Err(invalid("hardness is 0 to 10"));
            }
            if !is_hex_colour(&material.look.colour) {
                return Err(invalid("look.colour must be #rrggbb"));
            }
        }
        self.validate_gestures(&ids)?;
        self.validate_keeping()?;
        self.validate_species()?;
        self.validate_flora()?;
        self.validate_spawns(&ids)?;
        self.validate_movement()?;
        if Season::ALL
            .iter()
            .any(|s| !(1..100).contains(&self.needs.night_from_percent.get(*s)))
        {
            return Err(ContentError::Needs("night_from_percent is 1 to 99"));
        }
        if Season::ALL.iter().any(|s| {
            !(1..=1000).contains(&self.needs.thirst_heat_percent.get(*s))
                || self.needs.cold_season_percent.get(*s) > 1000
        }) || !(1..=1000).contains(&self.needs.thirst_effort_percent)
            || self.needs.walk_j_per_m > 10_000
            || self.needs.walk_load_percent > 1000
            || !(1..=100).contains(&self.needs.rest_burn_percent)
            || self.needs.gather_kj_per_hour > 100_000
            || self.needs.hands_kj_per_hour > 100_000
        {
            return Err(ContentError::Needs(
                "thirst_heat_percent and thirst_effort_percent are 1 to 1000, cold_season_percent \
                 at most 1000, walk_j_per_m at most 10,000, walk_load_percent at most 1000, \
                 rest_burn_percent 1 to 100, gather_ and hands_kj_per_hour at most 100,000",
            ));
        }
        if self.needs.kj_per_hunger_point == 0 {
            return Err(ContentError::Needs("kj_per_hunger_point must be positive"));
        }
        // A body burns (C, 15 December 2026): the day of need is the
        // yardstick every price of the weighing is read in.
        if self.needs.hunger_per_day == 0 {
            return Err(ContentError::Needs(
                "hunger_per_day is a body's burn: at least 1",
            ));
        }
        self.needs.validate_reserve()?;
        self.needs.validate_sections()
    }

    /// Refuses the values the simulation cannot carry (audit of 20
    /// November 2026, S4): a rate, a mass or a budget at `u32::MAX`
    /// overflowed the gauges' arithmetic or let one search run a whole
    /// tick. Each ceiling is far above today's values (ten times at the
    /// least, mostly a thousand) and far below what overflows.
    pub fn validate_bounds(&self) -> Result<(), ContentError> {
        self.validate_bounds_of_bodies()?;
        self.validate_bounds_of_land()
    }

    /// [`Content::validate_bounds`]: the needs and the movement.
    fn validate_bounds_of_bodies(&self) -> Result<(), ContentError> {
        let movement = &self.movement;
        at_most(
            "movement.ron",
            "walk_speed_cm_per_s",
            movement.walk_speed_cm_per_s,
            100 * THOUSAND,
        )?;
        for (terrain, cost) in &movement.terrain_costs {
            if let Some(cost) = cost {
                at_most(
                    "movement.ron",
                    format!("terrain_costs.{terrain:?}"),
                    *cost,
                    WEIGHT,
                )?;
            }
        }
        at_most(
            "movement.ron",
            "carry_capacity_g",
            movement.carry_capacity_g,
            100 * MILLION,
        )?;
        for (terrain, sight) in &movement.sight_tiles {
            at_most(
                "movement.ron",
                format!("sight_tiles.{terrain:?}"),
                *sight,
                WEIGHT,
            )?;
        }
        at_most(
            "movement.ron",
            "path_budget_tiles",
            movement.path_budget_tiles,
            MILLION,
        )?;
        at_most(
            "movement.ron",
            "search_work_per_tick",
            movement.search_work_per_tick,
            10 * MILLION,
        )?;

        let needs = &self.needs;
        for (field, value) in [
            ("hunger_per_day", needs.hunger_per_day),
            ("thirst_per_day", needs.thirst_per_day),
            ("cold_per_day_at_night", needs.cold_per_day_at_night),
            ("cold_relief_per_day", needs.cold_relief_per_day),
            ("fatigue_per_day_awake", needs.fatigue_per_day_awake),
            ("rest_per_day_asleep", needs.rest_per_day_asleep),
            ("freezing_per_day", needs.freezing_per_day),
            ("vitality_regain_per_day", needs.vitality_regain_per_day),
            ("kj_per_hunger_point", needs.kj_per_hunger_point),
            ("fat_kj_per_kg", needs.fat_kj_per_kg),
            ("lean_kj_per_kg", needs.lean_kj_per_kg),
        ] {
            at_most("needs.ron", field, value, MILLION)?;
        }
        at_most("needs.ron", "reserve_kj", needs.reserve_kj, 1000 * MILLION)?;
        at_most("needs.ron", "muscle_kj", needs.muscle_kj, 1000 * MILLION)?;
        at_most(
            "needs.ron",
            "last_fat_kj",
            needs.last_fat_kj,
            1000 * MILLION,
        )?;
        at_most("needs.ron", "stomach_g", needs.stomach_g, MILLION)?;
        let ages = &needs.ages;
        // The young's pace in percent as the need (the children's lot).
        for &(years, percent) in ages
            .need_by_age
            .iter()
            .chain(&ages.young_pace_by_age)
            .chain(&ages.attachment_by_age)
        {
            at_most("needs.ron", "ages.need_by_age (years)", years, THOUSAND)?;
            at_most("needs.ron", "ages.need_by_age (percent)", percent, WEIGHT)?;
        }
        for (field, value) in [
            ("ages.woman_percent", ages.woman_percent),
            ("ages.woman_reserve_percent", ages.woman_reserve_percent),
            ("ages.nursing_percent", ages.nursing_percent),
        ] {
            at_most("needs.ron", field, value, WEIGHT)?;
        }
        // Not `slow_over_years`: only compared with an age, and `u32::MAX`
        // is its "never" when the ages are absent.
        for (field, value) in [
            ("ages.woman_from_years", ages.woman_from_years),
            ("ages.weaned_years", ages.weaned_years),
        ] {
            at_most("needs.ron", field, value, THOUSAND)?;
        }
        at_most(
            "needs.ron",
            "ages.infant_mass_g",
            ages.infant_mass_g.1,
            MILLION,
        )?;
        self.validate_bounds_of_life()
    }

    /// [`Content::validate_bounds`]: the life rule (D49), whose ages and
    /// shares are small numbers.
    fn validate_bounds_of_life(&self) -> Result<(), ContentError> {
        let life = &self.needs.life;
        for &(years, permille) in &life.death_by_age {
            at_most("needs.ron", "life.death_by_age (years)", years, THOUSAND)?;
            at_most(
                "needs.ron",
                "life.death_by_age (per mille)",
                permille,
                THOUSAND,
            )?;
        }
        for (field, value) in [
            ("life.fertile_years", life.fertile_years.1),
            ("life.mate_years", life.mate_years.1),
            ("life.old_age_from_years", life.old_age_from_years),
            ("life.pregnancy_quarters", life.pregnancy_quarters),
            ("life.together_nights", life.together_nights),
        ] {
            at_most("needs.ron", field, value, THOUSAND)?;
        }
        for (field, value) in [
            ("life.mate_within_tiles", life.mate_within_tiles),
            ("life.pregnant_percent", life.pregnant_percent),
        ] {
            at_most("needs.ron", field, value, WEIGHT)?;
        }
        let trials = &self.needs.trials;
        for (field, value) in [
            ("trials.trial_after_days", trials.trial_after_days),
            ("trials.trial_days", trials.trial_days),
            ("trials.imitate_tiles", trials.imitate_tiles),
        ] {
            at_most("needs.ron", field, value, THOUSAND)?;
        }
        for (field, value) in [
            (
                "thought.plant_sight_tiles",
                self.needs.thought.plant_sight_tiles,
            ),
            (
                "thought.places_remembered",
                self.needs.thought.places_remembered,
            ),
        ] {
            at_most("needs.ron", field, value, THOUSAND)?;
        }
        Ok(())
    }

    /// [`Content::validate_bounds`]: the materials, what lies on the
    /// ground, the trees, the plants, the rock and the crops.
    fn validate_bounds_of_land(&self) -> Result<(), ContentError> {
        for material in &self.materials {
            let field = |name: &str| format!("material `{}`: {name}", material.id);
            metres("materials.ron", field("mass_kg"), material.mass_kg)?;
            if let Some(food) = &material.food {
                at_most(
                    "materials.ron",
                    field("food.energy_kj_per_kg"),
                    food.energy_kj_per_kg,
                    MILLION,
                )?;
                at_most(
                    "materials.ron",
                    field("food.keeps_days"),
                    food.keeps_days,
                    MILLION,
                )?;
                at_most(
                    "materials.ron",
                    field("food.keeps_seasons"),
                    food.keeps_seasons,
                    THOUSAND,
                )?;
            }
        }
        for (index, spawn) in self.spawns.iter().enumerate() {
            if let Some(near) = spawn.near {
                at_most(
                    "spawns.ron",
                    format!("rule {index}: near.within"),
                    near.within,
                    THOUSAND,
                )?;
            }
        }

        for species in &self.species {
            let field = |name: &str| format!("species `{}`: {name}", species.id);
            metres("species.ron", field("height_m"), species.height_m)?;
            at_most("species.ron", field("spread_m"), species.spread_m, THOUSAND)?;
            for (habitat, weight) in &species.habitats {
                at_most(
                    "species.ron",
                    field(&format!("habitats.{habitat:?}")),
                    *weight,
                    WEIGHT,
                )?;
            }
        }
        for kind in &self.flora {
            let field = |name: &str| format!("plant `{}`: {name}", kind.id);
            metres("flora.ron", field("height_m"), kind.height_m)?;
            at_most(
                "flora.ron",
                field("per_thousand"),
                kind.per_thousand,
                THOUSAND,
            )?;
            for (habitat, weight) in &kind.habitats {
                at_most(
                    "flora.ron",
                    field(&format!("habitats.{habitat}")),
                    *weight,
                    WEIGHT,
                )?;
            }
            if let Some(host) = &kind.host {
                metres("flora.ron", field("host.within_m"), host.within_m)?;
            }
        }
        let geology = &self.geology;
        for (field, value) in [
            ("region_m", geology.region_m),
            ("border_cell_m", geology.border_cell_m),
            ("border_shift_m", geology.border_shift_m),
        ] {
            at_most("geology.ron", field, value, MILLION)?;
        }
        for (rock, weight) in &geology.weights {
            at_most("geology.ron", format!("weights.{rock:?}"), *weight, WEIGHT)?;
        }
        for crop in &self.crops {
            let field = |name: &str| format!("crop `{}` on `{}`: {name}", crop.gives, crop.on);
            if let Some(richness) = crop.richness_permille {
                at_most("crops.ron", "richness_permille", richness, MILLION)?;
            }
            for (name, grams) in [
                ("grams (lean)", crop.grams.0),
                ("grams (usual)", crop.grams.1),
                ("grams (rich)", crop.grams.2),
                ("per_hour_g", crop.per_hour_g),
            ] {
                at_most("crops.ron", field(name), grams, MILLION)?;
            }
        }
        Ok(())
    }

    /// Checks the movement rules (D32).
    /// The spawn rules: each of a known material, of a density the tiles
    /// hold, its `near` and its stock by habitat sensible.
    fn validate_spawns(&self, ids: &BTreeSet<&str>) -> Result<(), ContentError> {
        for (index, spawn) in self.spawns.iter().enumerate() {
            if !ids.contains(spawn.material.as_str()) {
                return Err(ContentError::UnknownMaterial {
                    index,
                    material: spawn.material.clone(),
                });
            }
            if spawn.per_thousand > 1000 {
                return Err(ContentError::TooDense {
                    index,
                    per_thousand: spawn.per_thousand,
                });
            }
            if let Some(by) = &spawn.by_habitat {
                let piece_g = self.material(&spawn.material).map_or(1, Material::mass_g);
                let densest = by
                    .kg_per_ha
                    .values()
                    .chain([&by.lone_kg_per_ha])
                    .map(|&kg| ByHabitat::per_thousand(kg, piece_g))
                    .max()
                    .unwrap_or(0);
                if densest > 1000 {
                    return Err(ContentError::TooDense {
                        index,
                        per_thousand: densest,
                    });
                }
                if by.crown_tiles > 16 {
                    return Err(ContentError::Spawn {
                        index,
                        what: "by_habitat.crown_tiles is 16 at most (a chunk's trees are read one chunk round)",
                    });
                }
            }
            if spawn.back_permille_per_cycle > 1000 {
                return Err(ContentError::Spawn {
                    index,
                    what: "back_permille_per_cycle is 1000 at most",
                });
            }
            if spawn.near.is_some_and(|near| near.within == 0) {
                return Err(ContentError::Spawn {
                    index,
                    what: "near.within is 1 or more",
                });
            }
            // A natural item's id holds its rule's index (crate::items).
            if index >= crate::items::MOST_RULES {
                return Err(ContentError::Spawn {
                    index,
                    what: "at most 64 spawn rules",
                });
            }
            if spawn.near.is_some_and(|near| near.within > 16) {
                return Err(ContentError::Spawn {
                    index,
                    what: "near.within is 16 at most (a chunk looks that far round)",
                });
            }
        }
        Ok(())
    }

    fn validate_movement(&self) -> Result<(), ContentError> {
        if self.movement.walk_speed_cm_per_s == 0 {
            return Err(ContentError::Movement(
                "walk_speed_cm_per_s must be positive",
            ));
        }
        for terrain in Terrain::ALL {
            match self.movement.terrain_costs.get(&terrain) {
                None => return Err(ContentError::Movement("every terrain needs a cost")),
                Some(Some(0)) => return Err(ContentError::Movement("a cost is 1 or more")),
                Some(_) => {}
            }
        }
        if self.movement.carry_capacity_g == 0 {
            return Err(ContentError::Movement("carry_capacity_g must be positive"));
        }
        if !(1..=self.movement.carry_capacity_g).contains(&self.movement.hands_g) {
            return Err(ContentError::Movement("hands_g is 1 to carry_capacity_g"));
        }
        if !(1..=100).contains(&self.movement.speed_percent_at_full_load) {
            return Err(ContentError::Movement(
                "speed_percent_at_full_load is 1 to 100",
            ));
        }
        if self.movement.real_walk_m_per_hour > 100_000 {
            return Err(ContentError::Movement(
                "real_walk_m_per_hour is at most 100,000",
            ));
        }
        for terrain in Terrain::ALL {
            match self.movement.sight_tiles.get(&terrain) {
                None => return Err(ContentError::Movement("every terrain needs a sight")),
                Some(0) => return Err(ContentError::Movement("a sight is 1 tile or more")),
                Some(_) => {}
            }
        }
        if self.movement.path_budget_tiles == 0 {
            return Err(ContentError::Movement("path_budget_tiles must be positive"));
        }
        if self.movement.search_work_per_tick == 0 {
            return Err(ContentError::Movement(
                "search_work_per_tick must be positive",
            ));
        }
        if self.movement.player_share_percent > 100 {
            return Err(ContentError::Movement("player_share_percent is 0 to 100"));
        }
        if let Some(light) = &self.movement.light {
            light.validate()?;
        }
        Ok(())
    }

    /// The sides of a sheet of `material` weighing `mass_g`, in
    /// millimetres, the long first (amended 21 December 2026): its face
    /// by its mass ([`Material::sheet_g`]); a tree's bark where trees
    /// have parts is a strip `bark_strip_mm` high ([`TreeParts::bark_piece`]),
    /// any other sheet a square.
    #[must_use]
    pub fn sheet_sides(&self, material: &Material, mass_g: u32) -> (u32, u32) {
        let face = u64::from(material.area_dm2) * 10_000;
        let mm2 = u64::from(mass_g) * face / u64::from(material.mass_g().max(1));
        let strip = self
            .needs
            .hands
            .trees
            .as_ref()
            .map(|t| t.bark_strip_mm)
            .filter(|_| {
                self.species
                    .iter()
                    .any(|s| s.bark.as_deref() == Some(material.id.as_str()))
            });
        let side = |v: u64| u32::try_from(v).unwrap_or(u32::MAX).max(1);
        match strip {
            Some(strip) if strip > 0 => {
                let girth = side(mm2 / u64::from(strip));
                (girth.max(strip), girth.min(strip))
            }
            _ => {
                let square = side(mm2.isqrt());
                (square, square)
            }
        }
    }

    /// A material by id.
    pub fn material(&self, id: &str) -> Option<&Material> {
        self.material_index(id).map(|i| &self.materials[i])
    }

    /// The place of the material `id` among [`Content::materials`]. The
    /// brains ask it for every thing they look at (the waste hunt of lot
    /// 3b of the mental map, 4 December 2026: the scan of every id, a
    /// string compared with each, was some 6 % of a run), so the place
    /// last found for an id is remembered,
    /// a guess checked against the materials as they are now: a wrong
    /// guess (materials changed since) falls back to the scan.
    #[must_use]
    pub fn material_index(&self, id: &str) -> Option<usize> {
        // FNV-1a of the id: cheap for a short id, and only a guess.
        let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        let slot = usize::try_from(hash % 256).unwrap_or(0);
        let guess = FOUND.with_borrow(|found| {
            let (h, i) = found[slot];
            (h == hash).then_some(i)
        });
        if let Some(i) = guess
            && self.materials.get(i).is_some_and(|m| m.id == id)
        {
            return Some(i);
        }
        let i = self.materials.iter().position(|m| m.id == id)?;
        FOUND.with_borrow_mut(|found| found[slot] = (hash, i));
        Some(i)
    }

    /// The rules of water held in a hollow (D57, amended 29 November
    /// 2026), when the content has them.
    #[must_use]
    pub fn water(&self) -> Option<&Water> {
        self.needs.hands.water.as_ref()
    }

    /// Whether `material` is a liquid: a thing only in a hollow.
    #[must_use]
    pub fn is_liquid(&self, material: &str) -> bool {
        self.material(material).is_some_and(Material::liquid)
    }

    /// What a cut of a part of a tree of `species` gives with a piece of
    /// `tool` in hand (D57, amended 27 November 2026), the tree being as
    /// the seed made it. On the trunk: the tree's bark, when it has one
    /// that comes away and the tool works it loose ([`Material::works`]);
    /// on a tree with no such bark, the chips of the living wood, when
    /// the tool bites it ([`Content::bite_mm2`]). The wood under a bark
    /// is cut only where the bark is gone (amended 28 November 2026):
    /// that is the tree's state, the world's to know
    /// ([`crate::World::bark_left`]). On a branch: the branch, of living
    /// wood, when the tool works that. Nothing otherwise.
    #[must_use]
    pub fn cut_gives(&self, tool: &Material, species: &Species, part: Part) -> Option<&Material> {
        let trees = self.needs.hands.trees.as_ref();
        match part {
            Part::Trunk => {
                if let Some(bark) = species.bark.as_deref().and_then(|b| self.material(b)) {
                    return tool.works(bark).then_some(bark);
                }
                self.bite_mm2(tool)?;
                self.material(&trees?.chips)
            }
            Part::Branch => self.material(&trees?.wood).filter(|wood| tool.works(wood)),
        }
    }

    /// The square millimetres of a living trunk's section one gesture
    /// with a piece of `tool` in hand cuts through (D57, amended 27
    /// November 2026): nothing when the tool does not work the living
    /// wood; else the content's bite for each point of its edge over the
    /// wood's toughness, plus one.
    #[must_use]
    pub fn bite_mm2(&self, tool: &Material) -> Option<u32> {
        let trees = self.needs.hands.trees.as_ref()?;
        let wood = self.material(&trees.wood)?;
        tool.works(wood).then(|| {
            trees
                .bite_mm2
                .saturating_mul(u32::from(tool.edge - wood.toughness) + 1)
        })
    }

    /// The material of the piece a blow of `with` on `on` breaks off
    /// ([`Material::struck_with`]), whichever of the two breaks.
    #[must_use]
    pub fn strike_gives(&self, on: &Material, with: &Material) -> Option<&Material> {
        let broken = if on.struck_with(with, self.needs.hands.fold_suppleness)? {
            on
        } else {
            with
        };
        self.material(broken.breaks_into.as_deref().unwrap_or(&broken.id))
    }

    /// A small, valid content for tests: a stone, a branch and a berry.
    /// The real valley's content lives in the `content/` directory.
    pub fn sample() -> Self {
        Self::from_ron(
            SAMPLE_MATERIALS,
            SAMPLE_SPAWNS,
            SAMPLE_MOVEMENT,
            SAMPLE_NEEDS,
        )
        .expect("sample content is valid")
    }
}

fn is_hex_colour(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Materials of [`Content::sample`].
pub const SAMPLE_MATERIALS: &str = r##"[
    (id: "flint", name: "Flint", description: "A hard stone that flakes to a sharp edge.", kind: stone, mass_kg: 0.4, hardness: 7, flammable: false, food: None, look: (colour: "#6e6a62")),
    (id: "branch", name: "Branch", description: "Dead wood, dry enough to burn.", kind: wood, mass_kg: 1.5, hardness: 3, flammable: true, food: None, look: (colour: "#7a5a3a")),
    (id: "berries", name: "Berries", description: "A handful of ripe berries.", kind: plant, mass_kg: 0.1, hardness: 0, flammable: false, food: Some((energy_kj_per_kg: 2500, keeps_days: 3)), look: (colour: "#8a2a5a")),
]"##;

/// Movement rules of [`Content::sample`]: the valley's own.
pub const SAMPLE_MOVEMENT: &str = r"(
    walk_speed_cm_per_s: 143,
    terrain_costs: { grass: Some(10), forest: Some(15), ford: Some(20), brook: Some(15), water: None, rock: None },
    carry_capacity_g: 20000,
    hands_g: 3000,
    speed_percent_at_full_load: 60,
    sight_tiles: { grass: 60, forest: 25, ford: 60, brook: 60, water: 60, rock: 60 },
    path_budget_tiles: 1500,
    search_work_per_tick: 60000,
    player_share_percent: 50,
    skirts_per_order: 6,
)";

/// Needs rules of [`Content::sample`]: the valley's own.
pub const SAMPLE_NEEDS: &str = r"(
    night_from_percent: (spring: 58, summer: 64, autumn: 58, winter: 56),
    // A need felt (E, 15 December 2026): since the weighing prices a meal
    // and a thirst by the minutes of discomfort they spare, a body with
    // `worth.need_percent` 0 feels no need and answers none; the real
    // need of `content/needs.ron` (100), the frame itself left off.
    worth: (shift_percent_by_permille: [], drowsy_from: 0, need_percent: 100),
    hunger_per_day: 33,
    thirst_per_day: 100,
    cold_per_day_at_night: 300,
    cold_relief_per_day: 600,
    fatigue_per_day_awake: 120,
    rest_per_day_asleep: 300,
    freezing_per_day: 400,
    vitality_regain_per_day: 50,
    kj_per_hunger_point: 25,
    reserve_kj: 3300,
    // A day of its need between its fat spent and its death.
    muscle_kj: 825,
    carte: (landmarks: 128, routes: 128),
)";

/// Spawn rules of [`Content::sample`].
pub const SAMPLE_SPAWNS: &str = r#"[
    (material: "branch", terrain: forest, per_thousand: 60),
    (material: "berries", terrain: grass, per_thousand: 40, near: Some((terrain: forest, within: 2))),
]"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_infant_by_its_days_is_an_infant_by_its_age() {
        let ages = Ages {
            weaned_years: 3,
            ..Ages::default()
        };
        for per_year in [1u64, 7, 64, 365] {
            let days = ages.infant_days(per_year);
            for x in 0..per_year * 5 {
                assert_eq!(
                    x < days,
                    ages.is_infant(x * 1000 / per_year),
                    "{x} of {per_year}"
                );
            }
        }
    }

    /// Company (D53, amended 24 November 2026): a night fully alone costs
    /// at most a day of need, for the most sociable, less as sociability
    /// falls; it saturates at about two others for a loner and six for a
    /// sociable, and more add nothing; off, nothing.
    #[test]
    fn her_chance_follows_her_energy_balance_whatever_her_fat() {
        let life = Life {
            conceive_percent_by_gain: vec![(-42, 20), (-22, 24), (-8, 40)],
            ..Life::default()
        };
        assert_eq!(life.conceive_chance(-90), 20, "the first held below");
        assert_eq!(life.conceive_chance(-42), 20, "a deficit of 42 %: half");
        assert_eq!(life.conceive_chance(-32), 22, "read between the points");
        assert_eq!(life.conceive_chance(-22), 24, "a deficit of 22 %: 0.6");
        assert_eq!(life.conceive_chance(-15), 32, "read between the points");
        assert_eq!(life.conceive_chance(-8), 40, "a deficit of 8 %: nothing");
        assert_eq!(life.conceive_chance(0), 40, "flat: the full chance");
        assert_eq!(life.conceive_chance(45), 40, "gaining gives no more");
        assert_eq!(Life::default().conceive_chance(30), 0, "no table");
        let mut good = Life {
            death_by_age: vec![(0, 10)],
            ..life
        };
        assert!(good.validate().is_ok());
        good.conceive_percent_by_gain = vec![(0, 3), (0, 15)];
        assert!(good.validate().is_err(), "gains rising");
        good.conceive_percent_by_gain = vec![(0, 101)];
        assert!(good.validate().is_err(), "a chance at most 100");
        good.conceive_percent_by_gain = vec![(0, 3)];
        good.conceive_gain_days = 0;
        assert!(good.validate().is_err(), "a window of a dawn at least");
    }

    #[test]
    fn company_saturates_and_a_night_alone_weighs_a_day_at_most() {
        let c = Company::placeholders();
        assert_eq!(c.lacking_permille(100, 0), 1000, "alone: a day of need");
        assert_eq!(c.lacking_permille(50, 0), 500);
        assert_eq!(c.lacking_permille(0, 0), 0, "a loner never lacks");
        // The most sociable: six are enough, more add nothing.
        assert_eq!(c.lacking_permille(100, 3), 500);
        assert_eq!(c.lacking_permille(100, 6), 0);
        assert_eq!(c.lacking_permille(100, 40), 0);
        // Half: four are enough.
        assert_eq!(c.lacking_permille(50, 2), 250);
        assert_eq!(c.lacking_permille(50, 4), 0);
        // A loner of 10: a little over two are enough.
        assert!(c.lacking_permille(10, 2) > 0);
        assert_eq!(c.lacking_permille(10, 3), 0);
        for others in 0..8 {
            for s in 0..100 {
                assert!(c.lacking_permille(s, others) <= c.lacking_permille(s + 1, others));
                assert!(c.lacking_permille(s, others + 1) <= c.lacking_permille(s, others));
            }
        }
        let off = Company::default();
        assert!(!off.on());
        assert_eq!(off.lacking_permille(100, 0), 0);
        // More than a day of need is refused.
        let too_much = Company {
            alone_permille: 1001,
            ..Company::placeholders()
        };
        assert!(too_much.validate().is_err());
        assert!(c.validate().is_ok());
    }

    /// Moving as a consequence (amended 24 November 2026): off by
    /// default; the placeholders on; a spouse's day never more than one's
    /// own.
    #[test]
    fn moving_is_off_without_its_section_and_its_placeholders_hold() {
        let off = Moving::default();
        assert!(!off.on());
        assert!(off.validate().is_ok());
        let m = Moving::placeholders();
        assert!(m.on() && m.validate().is_ok());
        let too_much = Moving {
            recent_keep_permille: 1001,
            ..Moving::placeholders()
        };
        assert!(too_much.validate().is_err());
    }

    #[test]
    fn a_closeness_condition_needs_a_reach() {
        let zero = SAMPLE_SPAWNS.replacen("within: 2", "within: 0", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, &zero, SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Spawn {
                index: 1,
                what: "near.within is 1 or more"
            }
        ));
        let content = Content::sample();
        assert_eq!(content.spawns[0].near, None, "near is optional");
        assert_eq!(
            content.spawns[1].near,
            Some(Near {
                terrain: Terrain::Forest,
                within: 2
            })
        );
    }

    #[test]
    fn movement_and_carrying_rules_are_checked() {
        let movement = Content::sample().movement;
        assert_eq!(movement.cost(Terrain::Grass), Some(10));
        assert_eq!(movement.cost(Terrain::Water), None);
        assert_eq!(movement.speed_cm_per_s(Terrain::Forest), 95);
        assert_eq!(movement.speed_cm_per_s(Terrain::Rock), 0);
        let no_rock = SAMPLE_MOVEMENT.replacen(", rock: None", "", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &no_rock, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("every terrain needs a cost")
        ));
        let weak = SAMPLE_MOVEMENT.replacen("carry_capacity_g: 20000", "carry_capacity_g: 0", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &weak, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("carry_capacity_g must be positive")
        ));
        let empty = SAMPLE_MOVEMENT.replacen("hands_g: 3000", "hands_g: 0", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &empty, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("hands_g is 1 to carry_capacity_g")
        ));
        let frozen = SAMPLE_MOVEMENT.replacen(
            "speed_percent_at_full_load: 60",
            "speed_percent_at_full_load: 0",
            1,
        );
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &frozen, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("speed_percent_at_full_load is 1 to 100")
        ));
        assert_eq!(Content::sample().material("flint").unwrap().mass_g(), 400);
    }

    #[test]
    fn sight_budget_and_cap_are_checked() {
        let movement = Content::sample().movement;
        assert_eq!(movement.sight_tiles(Terrain::Grass), 60);
        assert_eq!(movement.sight_tiles(Terrain::Forest), 25);
        assert_eq!(movement.path_budget_tiles, 1500);
        assert_eq!(movement.search_work_per_tick, 60_000);
        assert_eq!(movement.player_share_percent, 50);
        let blind = SAMPLE_MOVEMENT.replacen("forest: 25, ", "", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &blind, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("every terrain needs a sight")
        ));
        let dark = SAMPLE_MOVEMENT.replacen("forest: 25", "forest: 0", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &dark, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("a sight is 1 tile or more")
        ));
        let idle = SAMPLE_MOVEMENT.replacen("path_budget_tiles: 1500", "path_budget_tiles: 0", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &idle, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("path_budget_tiles must be positive")
        ));
        let stuck =
            SAMPLE_MOVEMENT.replacen("search_work_per_tick: 60000", "search_work_per_tick: 0", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &stuck, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("search_work_per_tick must be positive")
        ));
        let greedy =
            SAMPLE_MOVEMENT.replacen("player_share_percent: 50", "player_share_percent: 101", 1);
        let endless = SAMPLE_MOVEMENT.replacen(
            "search_work_per_tick: 60000",
            "search_work_per_tick: 4294967295",
            1,
        );
        let err =
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &endless, SAMPLE_NEEDS).unwrap_err();
        assert_eq!(
            err.to_string(),
            "movement.ron: search_work_per_tick is at most 10000000"
        );
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, &greedy, SAMPLE_NEEDS).unwrap_err(),
            ContentError::Movement("player_share_percent is 0 to 100")
        ));
    }

    #[test]
    fn needs_rules_are_checked() {
        let late = SAMPLE_NEEDS.replacen("winter: 56", "winter: 100", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, SAMPLE_MOVEMENT, &late).unwrap_err(),
            ContentError::Needs("night_from_percent is 1 to 99")
        ));
        let free = SAMPLE_NEEDS.replacen("kj_per_hunger_point: 25", "kj_per_hunger_point: 0", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, SAMPLE_MOVEMENT, &free).unwrap_err(),
            ContentError::Needs("kj_per_hunger_point must be positive")
        ));
        for (from, to) in [
            ("reserve_kj: 3300", "reserve_kj: 0"),
            ("reserve_kj: 3300,", "reserve_kj: 3300, stomach_g: 1500,"),
            (
                "reserve_kj: 3300,",
                "reserve_kj: 3300, thin_percent: 10, weak_percent: 20,",
            ),
            (
                "reserve_kj: 3300,",
                "reserve_kj: 3300, weak_pace_percent: 0,",
            ),
        ] {
            let bad = SAMPLE_NEEDS.replacen(from, to, 1);
            assert!(
                matches!(
                    Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, SAMPLE_MOVEMENT, &bad)
                        .unwrap_err(),
                    ContentError::Needs(what) if what.starts_with("reserve_kj")
                ),
                "{to}"
            );
        }
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, SAMPLE_MOVEMENT, "nope")
                .unwrap_err(),
            ContentError::Parse {
                file: "needs.ron",
                ..
            }
        ));
    }

    #[test]
    fn sample_content_parses_and_validates() {
        let content = Content::sample();
        assert_eq!(content.materials.len(), 3);
        assert_eq!(content.spawns.len(), 2);
        let berries = content.material("berries").unwrap();
        assert_eq!(berries.kind, MaterialKind::Plant);
        assert_eq!(berries.food.map(|f| f.keeps_days), Some(3));
        // 2,500 kJ a kilogram: a 100 g handful gives 250 kJ, as one piece
        // did before energy was by weight; 1 g gives 2 (rounded down).
        let food = berries.food.unwrap();
        assert_eq!(food.energy_kj(berries.mass_g()), 250);
        assert_eq!(food.energy_kj(1), 2);
        // A spawn rule knows the grams of the piece it drops.
        let flint = content.material("flint").unwrap().mass_g();
        assert!(content.spawns.iter().all(|s| s.piece_g > 0));
        assert!(
            content
                .spawns
                .iter()
                .filter(|s| s.material == "flint")
                .all(|s| s.piece_g == flint)
        );
        assert!(content.material("gold").is_none());
    }

    #[test]
    fn a_parse_error_names_the_file() {
        let err = Content::from_ron("[(id: oops", SAMPLE_SPAWNS, SAMPLE_MOVEMENT, SAMPLE_NEEDS)
            .unwrap_err();
        assert!(matches!(
            err,
            ContentError::Parse {
                file: "materials.ron",
                ..
            }
        ));
        let err =
            Content::from_ron(SAMPLE_MATERIALS, "nope", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err();
        assert!(matches!(
            err,
            ContentError::Parse {
                file: "spawns.ron",
                ..
            }
        ));
    }

    #[test]
    fn duplicate_and_unknown_ids_are_refused() {
        let twice = format!(
            "[{0}, {0}]",
            r##"(id: "flint", name: "Flint", description: "A stone.", kind: stone, mass_kg: 1, hardness: 7, flammable: false, food: None, look: (colour: "#000000"))"##
        );
        assert!(matches!(
            Content::from_ron(&twice, "[]", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::DuplicateMaterial(id) if id == "flint"
        ));
        let err = Content::from_ron(
            SAMPLE_MATERIALS,
            r#"[(material: "gold", terrain: grass, per_thousand: 1)]"#,
            SAMPLE_MOVEMENT,
            SAMPLE_NEEDS,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            ContentError::UnknownMaterial { index: 0, material } if material == "gold"
        ));
    }

    #[test]
    fn a_slow_way_is_tried_on_its_horizon_in_seasons_and_never_under_trial_days() {
        let mut trials = Trials {
            trial_days: 5,
            horizon_seasons: vec![("hands".to_owned(), 1), ("sleep_out".to_owned(), 2)],
            ..Trials::default()
        };
        assert_eq!(trials.days_for("hands", 50), 12, "a season of 50 days");
        assert_eq!(trials.days_for("hands", 365), 91, "the year sets it");
        assert_eq!(trials.days_for("sleep_out", 50), 25);
        assert_eq!(trials.days_for("hands", 8), 5, "never under trial_days");
        assert_eq!(trials.days_for("anything", 50), 5, "not named: trial_days");
        assert_eq!(
            trials.days_for("home", 50),
            5,
            "a home tried alone: a short stay, not a season"
        );
        assert_eq!(trials.longest_days(50), 25);
        assert_eq!(trials.longest_days(8), 5);
        assert!(trials.validate().is_ok());
        trials.horizon_seasons.push(("hunting".to_owned(), 1));
        assert!(trials.validate().is_err(), "an unknown way");
        trials.horizon_seasons = vec![("hands".to_owned(), 0)];
        assert!(trials.validate().is_err(), "no seasons");
    }

    #[test]
    fn the_young_first_age_is_at_least_the_fed_age() {
        let mut pooling = Pooling::placeholders();
        assert_eq!(pooling.young_first_until_years, 12);
        assert!(pooling.validate().is_ok());
        assert!(pooling.young_first(11_999) && !pooling.young_first(12_000));
        pooling.young_first_until_years = 6;
        assert!(pooling.validate().is_err(), "younger than the fed children");
        pooling.young_first_until_years = 101;
        assert!(pooling.validate().is_err(), "past a hundred");
        // Nothing pooled: the field is not read.
        pooling.fed_until_years = 0;
        pooling.young_first_until_years = 0;
        assert!(pooling.validate().is_ok());
    }

    /// A long duration written in seasons is its seasons in whole days of
    /// the world's cycle (D09): calendar v1's 16 days a season, and it
    /// follows a cycle tuned otherwise; one in days stays its days.
    #[test]
    fn a_duration_in_seasons_follows_the_cycle_and_one_in_days_does_not() {
        let nuts = Food {
            energy_kj_per_kg: 11_500,
            keeps_days: 0,
            keeps_seasons: 4,
        };
        let berries = Food {
            keeps_days: 3,
            keeps_seasons: 0,
            ..nuts
        };
        assert_eq!(nuts.days_kept(64), 64);
        assert_eq!(nuts.days_kept(50), 50);
        assert_eq!(
            Food {
                keeps_seasons: 6,
                ..nuts
            }
            .days_kept(64),
            96
        );
        assert_eq!(berries.days_kept(64), 3);
        assert_eq!(berries.days_kept(50), 3);
        let calendar = Calendar::new(1, 7200).unwrap();
        assert_eq!(nuts.ticks_kept(&calendar), 64 * 7200);
        let fire = Fire {
            hearth_seasons: 1,
            ..Fire::placeholders()
        };
        assert_eq!(fire.hearth_nights(64), 16);
        assert_eq!(Fire::placeholders().hearth_nights(64), 64);
        let mut trials = Trials::default();
        assert_eq!(trials.lesson_days(64), 0, "no lessons: none kept");
        trials.lesson_seasons = 4;
        assert_eq!(trials.lesson_days(64), 64);
        let decisions = Decisions::placeholders();
        assert_eq!(decisions.habit_days(64), 64);
        assert_eq!(decisions.habit_days(50), 50);
    }

    #[test]
    fn values_outside_sense_are_refused() {
        let bad = |field: &str| {
            let text = SAMPLE_MATERIALS.replacen(field, "", 1);
            Content::from_ron(&text, "[]", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err()
        };
        // Removing "flammable: false, " makes the struct incomplete: a parse error.
        assert!(matches!(
            bad("flammable: false, "),
            ContentError::Parse { .. }
        ));

        let heavy = SAMPLE_MATERIALS.replacen("mass_kg: 0.4", "mass_kg: 0", 1);
        assert!(matches!(
            Content::from_ron(&heavy, "[]", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::InvalidValue {
                what: "mass_kg must be positive",
                ..
            }
        ));
        let hard = SAMPLE_MATERIALS.replacen("hardness: 7", "hardness: 11", 1);
        assert!(matches!(
            Content::from_ron(&hard, "[]", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::InvalidValue {
                what: "hardness is 0 to 10",
                ..
            }
        ));
        let colour = SAMPLE_MATERIALS.replacen("#6e6a62", "grey", 1);
        assert!(matches!(
            Content::from_ron(&colour, "[]", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::InvalidValue {
                what: "look.colour must be #rrggbb",
                ..
            }
        ));
        let mute = SAMPLE_MATERIALS.replacen(
            "description: \"A hard stone that flakes to a sharp edge.\"",
            "description: \" \"",
            1,
        );
        assert!(matches!(
            Content::from_ron(&mute, "[]", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::InvalidValue {
                what: "description is empty",
                ..
            }
        ));
        // A keeping is written in days or in seasons, never both (D09).
        let both = SAMPLE_MATERIALS.replacen("keeps_days: 3", "keeps_days: 3, keeps_seasons: 4", 1);
        assert!(matches!(
            Content::from_ron(&both, "[]", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::InvalidValue {
                what: "food keeps days or seasons, not both",
                ..
            }
        ));
        let shouting = SAMPLE_MATERIALS.replacen("id: \"flint\"", "id: \"Flint\"", 1);
        assert!(matches!(
            Content::from_ron(&shouting, "[]", SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::InvalidValue {
                what: "id must be snake_case ASCII",
                ..
            }
        ));
        let dense = SAMPLE_SPAWNS.replacen("per_thousand: 60", "per_thousand: 1001", 1);
        assert!(matches!(
            Content::from_ron(SAMPLE_MATERIALS, &dense, SAMPLE_MOVEMENT, SAMPLE_NEEDS).unwrap_err(),
            ContentError::TooDense {
                index: 0,
                per_thousand: 1001
            }
        ));
    }

    #[test]
    fn species_are_checked() {
        let base = || Content::sample();
        let ok = r#"[(id: "oak", name: "Oak", height_m: 4.0, habitats: { heart: 50, lone: 60 })]"#;
        let content = base().with_species(ok).unwrap();
        assert_eq!(content.species[0].habitats[&Habitat::Lone], 60);
        let twice = r#"[(id: "oak", name: "Oak", height_m: 4.0, habitats: { heart: 1 }),
                        (id: "oak", name: "Oak", height_m: 4.0, habitats: { heart: 1 })]"#;
        assert!(matches!(
            base().with_species(twice).unwrap_err(),
            ContentError::Species { .. }
        ));
        let nowhere = r#"[(id: "oak", name: "Oak", height_m: 4.0, habitats: { heart: 0 })]"#;
        assert!(matches!(
            base().with_species(nowhere).unwrap_err(),
            ContentError::Species { .. }
        ));
        let far =
            r#"[(id: "oak", name: "Oak", height_m: 4.0, habitats: { heart: 1 }, spread_m: 80)]"#;
        assert!(matches!(
            base().with_species(far).unwrap_err(),
            ContentError::Species { .. }
        ));
        let fruit = r#"[(id: "oak", name: "Oak", height_m: 4.0, habitats: { heart: 1 },
                        fruit: Some((from: (autumn, 0), until: (winter, 0))))]"#;
        let content = base().with_species(fruit).unwrap();
        assert_eq!(
            content.species[0].fruit.map(|w| (w.from, w.until)),
            Some(((Season::Autumn, 0), (Season::Winter, 0)))
        );
        let no_time = r#"[(id: "oak", name: "Oak", height_m: 4.0, habitats: { heart: 1 },
                          fruit: Some((from: (autumn, 0), until: (autumn, 0))))]"#;
        assert!(matches!(
            base().with_species(no_time).unwrap_err(),
            ContentError::Species { .. }
        ));
        let giant = r#"[(id: "oak", name: "Oak", height_m: 400.0, habitats: { heart: 1 })]"#;
        assert!(matches!(
            base().with_species(giant).unwrap_err(),
            ContentError::Species { .. }
        ));
        assert!(matches!(
            base().with_species("nope").unwrap_err(),
            ContentError::Parse {
                file: "species.ron",
                ..
            }
        ));
        // A bark names a material (D57).
        let barked = r#"[(id: "oak", name: "Oak", height_m: 4.0, habitats: { heart: 1 }, bark: Some("gold"))]"#;
        assert!(matches!(
            base().with_species(barked).unwrap_err(),
            ContentError::Species {
                what: "bark names no material",
                ..
            }
        ));
        // The repository's own file is valid, with its own materials.
        Content::from_ron(
            include_str!("../../../content/materials.ron"),
            SAMPLE_SPAWNS,
            SAMPLE_MOVEMENT,
            SAMPLE_NEEDS,
        )
        .unwrap()
        .with_species(include_str!("../../../content/species.ron"))
        .unwrap();
    }
}

#[cfg(test)]
mod bounds_tests {
    use super::*;

    #[test]
    fn a_rate_the_gauges_cannot_carry_is_refused_naming_the_file_and_field() {
        let flood = SAMPLE_NEEDS.replacen("thirst_per_day: 100", "thirst_per_day: 4294967295", 1);
        assert_ne!(flood, SAMPLE_NEEDS);
        let err = Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, SAMPLE_MOVEMENT, &flood)
            .unwrap_err();
        assert!(
            matches!(
                err,
                ContentError::TooLarge {
                    file: "needs.ron",
                    ref field,
                    max: 1_000_000
                } if field == "thirst_per_day"
            ),
            "{err}"
        );
        assert_eq!(
            err.to_string(),
            "needs.ron: thirst_per_day is at most 1000000"
        );
        // The sample itself, and so the repository's placeholders, pass.
        Content::from_ron(
            SAMPLE_MATERIALS,
            SAMPLE_SPAWNS,
            SAMPLE_MOVEMENT,
            SAMPLE_NEEDS,
        )
        .unwrap()
        .validate_bounds()
        .unwrap();
    }

    #[test]
    fn a_body_that_burns_nothing_is_refused() {
        // C (15 December 2026): the day of need is the yardstick every
        // price of the weighing is read in; a body burns.
        let none = SAMPLE_NEEDS.replacen("hunger_per_day: 33", "hunger_per_day: 0", 1);
        assert_ne!(none, SAMPLE_NEEDS);
        let err = Content::from_ron(SAMPLE_MATERIALS, SAMPLE_SPAWNS, SAMPLE_MOVEMENT, &none);
        assert!(
            matches!(err, Err(ContentError::Needs(m)) if m.contains("a body's burn")),
            "{err:?}"
        );
    }

    #[test]
    fn the_count_of_what_follows_is_the_repository_s_and_checked() {
        let repo = crate::crops::tests::content();
        assert_eq!(
            repo.needs.doubt.clone().expect("the doubt is on"),
            Doubt::placeholders()
        );
        let causes = repo.needs.causes.clone().expect("the section is on");
        assert_eq!(causes, Causes::placeholders());
        // A vivarium cycle of 64 days: a season is 16, the cold a journée.
        assert_eq!(causes.window_days("cold", 64), Some(1));
        assert_eq!(causes.window_days("full", 64), Some(16));
        assert_eq!(causes.window_days("ill_gut", 64), None);
        assert_eq!(causes.whole_days(64), (64, 128));
        let mut c = Causes::placeholders();
        c.each_side = 0;
        assert!(c.validate().is_err(), "a count needs an occasion a side");
        c = Causes::placeholders();
        c.windows.push(("full".to_owned(), Window::Journees(0)));
        assert!(c.validate().is_err(), "a window lasts");
    }

    #[test]
    fn the_tiredness_reads_its_tables_as_its_curves_and_a_copy_its_own() {
        assert_eq!(u64::try_from(PART_SLOTS).unwrap(), PART_MILLI_MAX + 1);
        let t = Tiredness::placeholders();
        let curves = |t: &Tiredness, short: u64, deep: u64| {
            t.part_permille(false, Tiredness::part_milli(short))
                * t.part_permille(true, Tiredness::part_milli(deep))
                / 1000
        };
        for milli in 0..=PART_MILLI_MAX + 2 {
            for (short, deep) in [(milli * 1000 + 999, 37_500_000), (12_345_678, milli * 1000)] {
                let spent = Spent { short, deep };
                assert_eq!(t.permille(spent), curves(&t, short, deep), "{spent:?}");
            }
        }
        // A copy starts unread: its own curves, changed after the
        // original's table was read, are the ones it reads.
        let mut heavy = t.clone();
        heavy.deep_percent = vec![(0, 100), (50, 80), (100, 40)];
        let spent = Spent {
            short: 0,
            deep: 75_000_000,
        };
        assert_eq!(heavy.permille(spent), 600);
        assert_eq!(heavy.permille(spent), curves(&heavy, 0, 75_000_000));
        heavy.deep_percent.clone_from(&t.deep_percent);
        assert_eq!(heavy, t, "the tables never part two laws");
    }

    #[test]
    fn the_sleep_reads_its_need_from_a_table_as_from_its_curve() {
        let sleep = Sleep::placeholders();
        for need in 0..150 {
            let curve = curve_at(&sleep.need_points, u64::from(need) * 1000);
            assert_eq!(sleep.need_tenths(need), curve, "{need}");
        }
        let mut hungry = sleep.clone();
        hungry.need_points = vec![(0, 0), (100, 50)];
        assert_eq!(hungry.need_tenths(40), 200, "a copy reads its own curve");
    }

    #[test]
    fn the_worth_and_the_tiredness_are_the_repository_s_and_checked() {
        let repo = crate::crops::tests::content();
        assert_eq!(repo.needs.worth, Worth::placeholders());
        assert_eq!(repo.needs.tiredness, Some(Tiredness::placeholders()));
        // The gut passes a full stomach at 2.5 basal rates over the day
        // (lot 1d follow-up); kept off, a body counts as fed always.
        assert_eq!(repo.needs.gut_kj_per_hour, 680);
        assert!(repo.needs.fed(1) && !repo.needs.fed(0));
        let mut off = repo.needs.clone();
        off.gut_kj_per_hour = 0;
        assert!(off.fed(0));
        // Absent, the frame is off and there is no tiredness.
        assert!(!Worth::default().on() && Worth::default().validate().is_ok());
        let mut w = Worth::placeholders();
        assert_eq!(w.shift_percent(0), 0);
        assert_eq!(w.shift_percent(500), 30);
        assert_eq!(w.shift_percent(-5000), -60);
        assert_eq!(
            (w.felt(80, 0), w.felt(90, 20), w.felt(100, 0)),
            (0, 50, 100)
        );
        w.shift_percent_by_permille = vec![(-1000, -60), (0, 5), (1000, 60)];
        assert!(w.validate().is_err(), "the curve goes through (0, 0)");
        let mut t = Tiredness::placeholders();
        assert!(t.validate().is_ok());
        t.short_percent = vec![(0, 100), (50, 101)];
        assert!(t.validate().is_err(), "productivity never above 100");
        t = Tiredness::placeholders();
        t.deep_percent = vec![(0, 90), (50, 95)];
        assert!(
            t.validate().is_err(),
            "productivity never rises with fatigue"
        );
        t = Tiredness::placeholders();
        t.short_rest_minutes = 0;
        assert!(t.validate().is_err(), "rest takes time");
    }

    #[test]
    fn the_problems_name_refusals_the_simulation_knows_and_no_property() {
        let repo = crate::crops::tests::content();
        assert_eq!(repo.needs.problems, Problems::placeholders());
        assert_eq!(repo.needs.problems.kind_of("full"), Some(0));
        assert!(!Problems::default().on() && Problems::default().validate().is_ok());
        let mut p = Problems::placeholders();
        assert!(p.validate().is_ok());
        p.kinds[0].refusal = "water".to_owned();
        assert!(p.validate().is_err(), "no such refusal");
        // The label that named what answers `full` is gone (D57, amended
        // 27 November 2026): nothing in the content says it.
        let needs = include_str!("../../../content/needs.ron");
        assert!(!needs.contains("property:") && !needs.contains("holds_g"));
        let mut p = Problems::placeholders();
        p.kinds.push(p.kinds[0].clone());
        assert!(p.validate().is_err(), "each refusal once");
        let mut p = Problems::placeholders();
        p.kinds[0].gives_up_seasons = 0;
        assert!(p.validate().is_err());
        let mut p = Problems::placeholders();
        p.fades_seasons = 0;
        assert!(p.validate().is_err());
        let mut p = Problems::placeholders();
        p.mind_slots = 0;
        assert!(p.validate().is_err());
    }
}
