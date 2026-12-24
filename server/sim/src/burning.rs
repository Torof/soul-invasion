//! Fire in the world (D62; the study `etude-feu-monde-2026-12-02.md`,
//! after `etude-feu-2026-12-01.md`): what burning really does, and
//! nothing a mind knows of it. The project lead's rule, 1 December 2026:
//! « On ne souffle pas le feu, on ne le suggère pas, on veut qu'ils le
//! découvrent. »
//!
//! Six laws, each a real physics simplified and said so:
//!
//! - **Lightning** strikes a few times a cycle, mostly in summer, in the
//!   afternoon, at a random point of the world that goes to the tallest
//!   tree near it; the tree flames an hour, drops burning branches, then
//!   smoulders for days (a "holdover" fire) and dies or flares again.
//! - **A thing burns**: a flammable item (a branch, a log, bark) flames,
//!   losing its mass, then glows as embers, then is ash and gone. Its
//!   times follow the square root of its mass (its thickness, for a
//!   stick). Carried, it burns on in the hand (a brand) and is gone when
//!   spent.
//! - **A thing catches** when it lies on a tile where something burns,
//!   flames or embers: wood laid on embers flames again.
//! - **The ground burns** where its litter or grass is dry, by season
//!   (there is no weather yet): a tile flames a minute or two, then its
//!   fire may pass to each of its four neighbours, half as often by
//!   night; water, rock and the ground burnt this cycle stop it. A burnt
//!   tile loses its plants' crop of the cycle. A fire burns 1 ha at most:
//!   the one bound without physics, standing for the rain the world lacks.
//! - **Light**: each thing that burns is a source of candelas, read by
//!   [`World::lux_at`], by the square of the distance.
//! - **Warmth**: what a body receives from what burns near it lowers how
//!   much the night's cold rises (the cold gauge of D34, nothing more).
//!
//! Nothing here is persisted: a world read back has no fire, as it has no
//! cold nights counted (no storage change). The game's server does not
//! read `content/burning.ron` yet: no client shows a flame.
//!
//! Light and warmth are not generation (D24): they are worked out with
//! floats, as [`crate::sky`] is, with no function but the square root
//! (exact on every platform); the warmth is rounded to whole thousandths
//! before the cold gauge reads it. Every draw is an integer's.
#![allow(
    clippy::float_arithmetic,
    clippy::disallowed_methods,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "light and warmth are not generation (D24): float maths, rounded to whole \
              thousandths before the simulation reads them"
)]

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::content::{BySeason, Content};
use crate::r#gen::scatter;
use crate::map::{ChunkPos, Pos, Terrain};
use crate::plan::Biome;
use crate::time::Season;
use crate::{BodyId, Event, ItemId, Place, World, crops};

/// The eight tiles around one, in a fixed order.
pub(crate) const AROUND_EIGHT: [(i32, i32); 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (1, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
];

/// The minutes of a journée's clock (1,440): a minute here is one of
/// them, whatever the ticks of the day.
const MINUTES_A_DAY: u64 = 1440;

/// How far, in tiles, the warmth of what burns is counted: at 10 m a
/// campfire gives a hundredth of what it gives at 1 m.
const WARMTH_TILES: i32 = 10;

/// The share of the warmth it needs a body must receive for its night to
/// count as warmed by a fire, a measure only (block 2, lot L3): a
/// quarter, a fire's embers at a metre or its flames at two.
const WARMED_PERMILLE: u32 = 250;

/// The light a body counts as "in a fire's light", in lux: the full
/// moon's on open ground (0.1 to 0.3 lux).
pub const IN_LIGHT_LUX: f64 = 0.1;

/// The laws of fire in the world (`content/burning.ron`, D27, D62): real
/// values, cited there, and one named compression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Burning {
    /// Lightning fires per 1,000 km² and per year in the real world, in
    /// thousandths, by biome (`snake_case`, as `open_ground.ron` names
    /// them); `valley` for a world with no biome. A biome not listed has
    /// none.
    pub lightning_milli: BTreeMap<String, u32>,
    /// How many times the real rate the world sees: what a band sees in a
    /// life, on a world far smaller than a real band's range and in a life
    /// of six cycles (the study, question 1).
    pub compression: u32,
    /// The share of a year's lightning fires in each season, in percent.
    pub lightning_season_percent: BySeason<u32>,
    /// How far a tall tree draws the strike of a point near it, in metres.
    pub attract_m: u32,
    /// How dry the ground's litter and grass are, by season, in
    /// thousandths: what a ground fire's passing is multiplied by, and the
    /// chance a smouldering tree flares again when its smouldering ends.
    pub dry_permille: BySeason<u32>,
    /// The share of its chance a ground fire keeps by night, in percent
    /// (the night's damp: fires "lie down").
    pub night_spread_percent: u32,
    /// The forest floor's litter.
    pub forest: Litter,
    /// Open grass.
    pub grass: Litter,
    /// The most tiles one fire burns: 1 ha, a large lightning fire of the
    /// Alps; stands for the rain the world does not have.
    pub most_tiles: u32,
    /// How a piece of wood burns.
    pub wood: Wood,
    /// A tree struck by lightning.
    pub tree: StruckTree,
    /// What a fire gives off.
    pub heat: Heat,
    /// Its light.
    pub light: FireLight,
    /// What touching what burns does to a body (the burn, F5 of the
    /// study of 1 December; approved 2 December 2026). Absent: nothing
    /// burns a body, as before.
    #[serde(default)]
    pub hurt: Option<Hurt>,
    /// What a burn leaves to eat (piece 3 of fire, 2 December 2026):
    /// absent, the crop burnt is gone and nothing is killed, as before.
    #[serde(default)]
    pub feeds: Option<Feeds>,
}

/// What a burn leaves to eat on the ground (piece 3 of fire, approved by
/// the project lead on 2 December 2026: "the burn feeds, as in the real
/// world"): the ripe seeds and nuts of the plants it burns, fallen and
/// roasted, and the small animals it kills (the litter's
/// [`Litter::killed_per_ha_milli`]). Soft fruits, leaves and mushrooms
/// burn whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Feeds {
    /// The share of a ripe crop that keeps for seasons (seeds and nuts)
    /// left on the ground roasted, in percent; the rest burns.
    pub roasted_percent: u32,
    /// What a small animal killed leaves: a material of
    /// `materials.ron`, food.
    pub animal_material: String,
    /// Its grams.
    pub animal_g: u32,
}

/// The burn (F5; the project lead, 2 December 2026: "a body in or
/// touching flames is hurt"): what a body loses of its vitality each
/// minute of the clock it stands on a tile where something burns, or
/// holds a thing burnt down to its hand. Simple and said: no limb, no
/// scar; vitality comes back as after any harm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hurt {
    /// Points of vitality (of 100) a minute standing in flames.
    pub flames_points: u32,
    /// Points a minute standing on embers, or holding a thing in embers
    /// (the fire has reached the hand: a brand burnt down to it).
    pub embers_points: u32,
    /// The share of a carried thing's mass, in percent, the hand holds at
    /// its cold end (block 2, lot L4, 13 December 2026, « réglé »: no
    /// field figure; a hand's grip of a branch some metre long): the fire
    /// reaches the hand when what is left of the thing falls to it, flames
    /// or embers. A brand is carried glowing, as a real firebrand.
    /// Absent: the hand burns as soon as the thing's flames end (before).
    #[serde(default)]
    pub held_end_percent: Option<u32>,
}

/// How a ground's fuel burns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Litter {
    /// Dry fuel on a square metre, in grams.
    pub fuel_g_m2: u32,
    /// How long a tile flames, in minutes of the clock.
    pub flame_minutes: u32,
    /// How long it glows after, in minutes.
    pub ember_minutes: u32,
    /// The chance its fire passes to each of its four neighbours when its
    /// flames end, at full dryness, in thousandths.
    pub spread_permille: u32,
    /// The small animals a fire kills on a hectare of it, in thousandths
    /// (piece 3 of fire, 2 December 2026): their density times the share
    /// a fire kills; read only with [`Burning::feeds`].
    #[serde(default)]
    pub killed_per_ha_milli: u32,
}

/// How a piece of wood (any flammable thing) burns, by the square root of
/// its mass in kilograms (its thickness, for a stick of a length).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wood {
    /// Minutes of flames for a kilogram.
    pub flame_minutes_per_sqrt_kg: u32,
    /// Minutes of embers after them, for a kilogram it began with.
    pub ember_minutes_per_sqrt_kg: u32,
    /// Minutes, on average, a kilogram lying where something burns takes
    /// to catch.
    pub catch_minutes_per_sqrt_kg: u32,
    /// The share of its mass the flames burn, in percent; the embers burn
    /// the rest.
    pub flame_mass_percent: u32,
    /// The hearth's bed (block 2, lot L3, 13 December 2026): hours the
    /// embers on a tile where two pieces or more burn together glow
    /// under their ash after the last flames there. Absent or 0: each
    /// piece's embers die by its own mass, as before.
    #[serde(default)]
    pub bed_hours: u32,
}

/// A tree struck by lightning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StruckTree {
    /// How long it flames, in minutes.
    pub flame_minutes: u32,
    /// Its fire's power while it flames, in kilowatts.
    pub flame_kw: u32,
    /// The median of how long it then smoulders, in hours of the clock
    /// (the "holdover" of lightning fires).
    pub smoulder_hours_median: u32,
    /// The longest it smoulders, in journées.
    pub smoulder_days_most: u32,
    /// Its power while it smoulders, in kilowatts.
    pub smoulder_kw: u32,
    /// How many burning branches it drops when it flames.
    pub drops: u32,
    /// What it drops: a material of `materials.ron`, flammable.
    pub drop_material: String,
    /// How heavy each, in grams.
    pub drop_g: u32,
    /// How far from its trunk they fall, in metres at most.
    pub drop_m: u32,
    /// How many charred branches bare hands can break off it while it
    /// flames or smoulders (piece 3 of fire, 2 December 2026): a crown
    /// has dozens of branches, the fire took most (supposed). Each is
    /// one of `drop_material` of `drop_g`, burning. Absent: none.
    #[serde(default)]
    pub breaks: u32,
}

/// What a fire gives off as heat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heat {
    /// The heat of a gram of dry wood burnt, in kilojoules.
    pub wood_kj_per_g: u32,
    /// The share of a fire's power it radiates, in percent.
    pub radiant_percent: u32,
    /// The face a body turns to a fire, in square decimetres.
    pub body_face_dm2: u32,
    /// What a body must receive, in watts, for the night's cold to rise
    /// no more.
    pub warm_w: u32,
}

/// A fire's light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FireLight {
    /// Lumens a kilowatt of flames gives.
    pub lumen_per_kw: u32,
    /// The share of the light of flames embers give, in percent.
    pub ember_percent: u32,
    /// The least light counted, in millionths of a lux: farther, a fire's
    /// light is left out of what lights the ground.
    pub least_micro_lux: u32,
    /// How far embers are seen, in tiles.
    pub ember_seen_tiles: u32,
}

impl Burning {
    /// What is senseless in these laws, if anything: a share over a
    /// whole, a time of zero, a dropped material that is none or does not
    /// burn.
    ///
    /// # Errors
    /// The first senseless value, named.
    pub fn check(&self, content: &Content) -> Result<(), &'static str> {
        let seasons = |s: BySeason<u32>| [s.spring, s.summer, s.autumn, s.winter];
        if seasons(self.lightning_season_percent).iter().sum::<u32>() > 100 {
            return Err("lightning_season_percent: the seasons share at most 100 percent");
        }
        if seasons(self.dry_permille).iter().any(|d| *d > 1000) {
            return Err("dry_permille: at most 1000");
        }
        if self.night_spread_percent > 100 || self.wood.flame_mass_percent > 100 {
            return Err("night_spread_percent, flame_mass_percent: at most 100");
        }
        if self.heat.radiant_percent > 100 || self.light.ember_percent > 100 {
            return Err("radiant_percent, ember_percent: at most 100");
        }
        for litter in [self.forest, self.grass] {
            if litter.spread_permille > 1000 || litter.flame_minutes == 0 {
                return Err("a litter: spread_permille at most 1000, flame_minutes above 0");
            }
        }
        if self.wood.flame_minutes_per_sqrt_kg == 0
            || self.wood.catch_minutes_per_sqrt_kg == 0
            || self.tree.flame_minutes == 0
            || self.heat.warm_w == 0
        {
            return Err("wood and tree minutes, warm_w: above 0");
        }
        if self.compression > 1_000_000 || self.lightning_milli.values().any(|r| *r > 1_000_000) {
            return Err("compression, lightning_milli: at most a million");
        }
        if !content
            .material(&self.tree.drop_material)
            .is_some_and(|m| m.flammable)
        {
            return Err("tree.drop_material: a flammable material of materials.ron");
        }
        if let Some(feeds) = &self.feeds
            && (feeds.roasted_percent > 100
                || feeds.animal_g == 0
                || content
                    .material(&feeds.animal_material)
                    .is_none_or(|m| m.food.is_none()))
        {
            return Err(
                "feeds: roasted_percent at most 100, animal_material a food, animal_g above 0",
            );
        }
        Ok(())
    }

    /// The litter of `terrain`, if it burns.
    fn litter(&self, terrain: Option<Terrain>) -> Option<Litter> {
        match terrain {
            Some(Terrain::Forest) => Some(self.forest),
            Some(Terrain::Grass) => Some(self.grass),
            _ => None,
        }
    }
}

/// What started a fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// A lightning strike.
    Lightning,
    /// A thing set burning by hand (the tests; later, men).
    Set,
    /// A family's fire of the start kit (block 2, lot L3, 13 December
    /// 2026): lit once per wed couple of the founders, the first evening,
    /// where the first of the two lies down ([`World::give_kit_fire`]).
    /// The mark is the measures' only: no mind reads it.
    Kit,
}

/// One fire, from its start to its last ember: what the vivarium counts
/// (`docs/10`, `burning`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FireRecord {
    /// Its number, from 1.
    pub id: u32,
    /// What started it.
    pub cause: Cause,
    /// The tick it started.
    pub lit_tick: u64,
    /// Where.
    pub at: Pos,
    /// The biome there (`snake_case`), `valley` on a world with none.
    pub biome: String,
    /// Whether it began in a tree.
    pub tree: bool,
    /// The season it started in.
    pub season: Season,
    /// The cycle (from 1).
    pub cycle: u64,
    /// The last tick anything of it flamed.
    pub last_flame_tick: u64,
    /// The tick its last ember died, if it did.
    pub out_tick: Option<u64>,
    /// The tiles of ground it burnt.
    pub tiles: u32,
    /// Whether it reached the bound of tiles.
    pub bounded: bool,
    /// The things it set burning (branches, logs).
    pub things: u32,
    /// The grams of crops it burnt on the plants.
    pub food_g: u64,
    /// The grams of seeds and nuts it left roasted on the ground (piece 3
    /// of fire), of them.
    pub roasted_g: u64,
    /// The small animals it killed, left on the ground.
    pub animals: u32,
    /// Whether its smouldering tree flared again.
    pub flared: bool,
    /// The bodies that saw it.
    pub seen_by: BTreeSet<BodyId>,
    /// The things hands made catch for it: laid on it and caught, or
    /// caught in turn from only such things (2 December 2026).
    pub fed: u32,
    /// The bodies whose laying made something of it catch.
    pub fed_by: BTreeSet<BodyId>,
    /// The tick nothing of it burnt any more but what hands made catch:
    /// its natural death, when hands kept it beyond.
    pub wild_out_tick: Option<u64>,
}

/// What fire did, for the measures (`docs/10`, `burning`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FireLog {
    /// Every fire, in order.
    pub fires: Vec<FireRecord>,
    /// Strikes that fell where nothing burns (water, rock, wet ground).
    pub struck_nothing: u32,
    /// Strikes by biome, whether they lit anything or not.
    pub strikes: BTreeMap<String, u32>,
    /// The bodies that saw a fire, by journée.
    pub seen: BTreeSet<(BodyId, u64)>,
    /// The bodies that stood in a fire's light at night
    /// ([`IN_LIGHT_LUX`] at least), by journée of the night.
    pub lit_nights: BTreeSet<(BodyId, u64)>,
    /// The bodies a fire warmed at night, by journée of the night.
    pub warm_nights: BTreeSet<(BodyId, u64)>,
    /// The bodies a fire warmed at night to a quarter of the warmth they
    /// need or more (block 2, lot L3: a night lived warm, not a glow seen
    /// from afar), by the journée of the night's dawn.
    pub warmed_nights: BTreeSet<(BodyId, u64)>,
    /// The bodies within the hands' sight (`near_tiles`) of a burning
    /// thing lying on the ground, by journée (2 December 2026): where a
    /// trial of the hands could see it.
    pub at_hand: BTreeSet<(BodyId, u64)>,
    /// The minutes bodies spent so, summed over the bodies.
    pub at_hand_minutes: u64,
    /// The thousandths of the night's cold that fires kept off, summed
    /// over the bodies and the minutes warmed.
    pub warmth_minutes_permille: u64,
    /// The burning things a body carried, and the first who did.
    pub brands: BTreeMap<ItemId, BodyId>,
    /// Each burn (the law of [`Hurt`]): who, the journée, in flames
    /// (else embers), by what it held (else by what burnt under it),
    /// asleep when it was burnt.
    pub burns: Vec<BurnRecord>,
    /// The bodies a burn killed.
    pub burnt_dead: BTreeSet<BodyId>,
    /// Each laying of a thing on another (the gesture `lay on`): who, the
    /// journée, whether the thing laid on burnt, and the fire that caught
    /// from it, if any.
    pub lays: Vec<LayRecord>,
    /// Each pull of bare hands at a standing tree (the gesture `break
    /// off`, piece 3 of fire).
    pub breaks: Vec<BreakRecord>,
    /// The food a burn left on the ground, each thing and its fire (piece
    /// 3 of fire): what the vivarium follows to who eats it.
    pub left_food: BTreeMap<ItemId, u32>,
}

/// A thing laid on another, for the measures (`docs/10`, `burning`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LayRecord {
    /// Who laid it.
    pub body: BodyId,
    /// The journée.
    pub day: u64,
    /// Whether one of the two burnt.
    pub on_fire: bool,
    /// The fire the thing caught for, if it caught.
    pub caught: Option<u32>,
    /// Laid against a standing tree, not on a thing (piece 3 of fire,
    /// 2 December 2026).
    pub tree: bool,
}

/// A part of a standing tree broken off by bare hands (piece 3 of fire,
/// 2 December 2026), for the measures (`docs/10`, `burning`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BreakRecord {
    /// Who.
    pub body: BodyId,
    /// The journée.
    pub day: u64,
    /// Whether the tree burnt (flames or smouldering).
    pub on_fire: bool,
    /// Whether a burning branch came away.
    pub gave: bool,
}

/// A burn, for the measures (`docs/10`, `burning`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BurnRecord {
    /// Who.
    pub body: BodyId,
    /// The journée.
    pub day: u64,
    /// The tick and the tile (lot D2's measure: where burns come back).
    pub at: (u64, Pos),
    /// In flames, else embers.
    pub flames: bool,
    /// By a thing it held, let go.
    pub held: bool,
    /// It was asleep.
    pub asleep: bool,
    /// The depth of its deepest wound this minute (lot D1): 1 the
    /// shallowest of the content's `pain.burns`; 0 none.
    pub depth: u8,
    /// That wound's pain at the peak.
    pub peak: u8,
    /// Its gauge of pain right after.
    pub pain: u8,
}

/// A thing that burns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Burn {
    fire: u32,
    /// Caught by hands: laid on the fire, or caught from only such things.
    fed: bool,
    /// Caught along its whole length (block 2, lot L4, after trial 4):
    /// lying where something burns, a hearth or the ground; no end of it
    /// is cold. Caught at a point (a thing laid on or held against it, a
    /// fire set by hands), its fire spreads from there, and the other end
    /// stays cold till the fire reaches the hand ([`hand_end`]).
    whole: bool,
    lit: u64,
    start_g: u32,
    flames_end: u64,
    embers_end: u64,
    /// Since when its embers glow in a hearth's bed, and the grams left
    /// then ([`World::bank_beds`]): the rest burns evenly to the bed's
    /// end.
    bed_from: Option<(u64, u32)>,
}

/// A tile of ground that burns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GroundBurn {
    fire: u32,
    lit: u64,
    fuel_g: u32,
    flames_end: u64,
    embers_end: u64,
    /// Which of its four neighbours its fire passes to when its flames
    /// end, a bit each (north, east, south, west); cleared once passed.
    next: u8,
}

/// A tree struck, flaming or smouldering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TreeBurn {
    fire: u32,
    at: Pos,
    flames_end: u64,
    smoulder_end: u64,
    flared: bool,
    /// The charred branches hands broke off it.
    broken: u32,
}

/// A source of light and warmth, as the step last found it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Source {
    /// Where, in metres.
    x: f64,
    y: f64,
    /// Candelas.
    cd: f64,
    /// Radiated watts.
    radiant_w: f64,
    /// Whether it flames (else it glows).
    flames: bool,
    /// Whether it stands under trees.
    forest: bool,
    /// Whose fire.
    fire: u32,
}

/// The light of what burns, as the step last found it: its sources, and
/// what every reading of them would work out again for each source, once
/// a minute rather than for each reading (the fire's laws, read the same
/// for fewer instructions, 19 December 2026).
#[derive(Debug, Clone, Default)]
struct Light {
    /// Light sources, one a chunk for the ground's fire and one a thing
    /// or tree.
    sources: Vec<Source>,
    /// How far each source gives the least light counted, in metres
    /// ([`World::fire_lux`]), by `least_micro_lux`.
    reach: Vec<f64>,
    /// The least light counted `reach` was worked out by, in millionths
    /// of a lux.
    least_micro_lux: u32,
    /// Each spot of light once: the sources on one point, flaming or not,
    /// under trees or not, are seen alike from anywhere; in the order of
    /// the first source of each.
    spots: Vec<Spot>,
    /// The spot of each source, by its place in `spots`.
    spot_of: Vec<usize>,
    /// The farthest reach of each block of [`LIGHT_BLOCK`] sources: a
    /// block whose farthest reach falls short of a place gives it
    /// nothing.
    blocks: Vec<f64>,
    /// The shortest reach of all.
    least_reach: f64,
    /// The candelas of all the sources, added in their order: the light
    /// a metre or less from a lone spot that every source reaches.
    cd_sum: f64,
}

/// How many sources of light a block of [`Light::blocks`] holds.
const LIGHT_BLOCK: usize = 16;

impl Light {
    /// The light of `sources`, with the least light counted
    /// `least_micro_lux`.
    fn of(sources: Vec<Source>, least_micro_lux: u32) -> Self {
        let least = f64::from(least_micro_lux.max(1)) / 1_000_000.0;
        let reach: Vec<f64> = sources.iter().map(|s| (s.cd / least).sqrt()).collect();
        let mut keys = BTreeMap::new();
        let mut spots = Vec::new();
        let mut spot_of = Vec::with_capacity(sources.len());
        // The last source's spot, the next one's most often (the pieces
        // of one hearth).
        let mut previous = None;
        for s in &sources {
            let key = (s.x.to_bits(), s.y.to_bits(), s.flames, s.forest);
            let k = match previous {
                Some((at, k)) if at == key => k,
                _ => *keys.entry(key).or_insert_with(|| {
                    spots.push(Spot {
                        x: s.x,
                        y: s.y,
                        at: Pos::new(s.x.floor() as i32, s.y.floor() as i32),
                        flames: s.flames,
                        forest: s.forest,
                        fire: s.fire,
                    });
                    spots.len() - 1
                }),
            };
            previous = Some((key, k));
            spot_of.push(k);
        }
        let blocks = reach
            .chunks(LIGHT_BLOCK)
            .map(|b| b.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            .collect();
        let least_reach = reach.iter().copied().fold(f64::INFINITY, f64::min);
        let cd_sum = sources.iter().map(|s| s.cd).sum();
        Self {
            sources,
            reach,
            least_micro_lux,
            spots,
            spot_of,
            blocks,
            least_reach,
            cd_sum,
        }
    }

    fn is_empty(&self) -> bool {
        self.sources.is_empty()
    }

    fn clear(&mut self) {
        *self = Self::default();
    }
}

/// A spot of light ([`Light::spots`]): where, the tile, flames or embers,
/// under trees or not, and the fire of its first source.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spot {
    x: f64,
    y: f64,
    at: Pos,
    flames: bool,
    forest: bool,
    fire: u32,
}

/// A fire a body sees ([`World::burning_seen_from`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glow {
    /// The tile it burns on (the middle of a ground fire's chunk).
    pub at: Pos,
    /// Flames (else embers).
    pub flames: bool,
}

/// A flammable thing lying on the ground: its id, its tile, its grams.
type Lying = (ItemId, Pos, u32);

/// The fire burning on a tile, and whether all of it there was caught
/// by hands.
type FireHere = (u32, bool);

/// Everything that burns in the world now; never persisted.
#[derive(Debug, Clone, Default)]
pub struct Fires {
    things: BTreeMap<ItemId, Burn>,
    ground: BTreeMap<Pos, GroundBurn>,
    trees: Vec<TreeBurn>,
    /// The tiles burnt, by chunk: the cycle and a bit a tile.
    burnt: BTreeMap<ChunkPos, (u64, [u64; 16])>,
    /// The strikes still to fall today: the tick and the point.
    strikes: Vec<(u64, Pos)>,
    /// The light of what burns, as the last step found it.
    light: Light,
    /// Every source exactly, for the warmth.
    heat: Vec<Source>,
    /// The tiles burning, the ground or a thing lying there, and whether
    /// in flames, as the last step found them, west to east
    /// ([`World::burning_lately`]).
    on_ground: Vec<(Pos, bool)>,
    /// The thousandths of the night's cold each body is spared now.
    warmth: BTreeMap<BodyId, u32>,
    /// The flammable natural items of the chunks where something burns,
    /// as drawn for the chunk's natural items taken
    /// ([`crate::changes::ChunkChanges::taken_key`]): drawn again only
    /// when one more was taken or one came back (lesson 5; block 2, lot
    /// B1). They hang on nothing else that moves (the map, the seed and
    /// the spawn rules are fixed while it burns), where the chunk's
    /// version moved at every pick and drop of a camp.
    natural: BTreeMap<ChunkPos, (u64, Vec<Lying>)>,
    /// What fire did.
    log: FireLog,
    /// The wed founders whose couple's kit fire is not lit yet (block 2,
    /// lot L3): both spouses, until the first of them lies down at night.
    kit: BTreeSet<BodyId>,
    /// The tiles a kit fire was laid on, cleared of their grass and litter
    /// to bare earth first (block 2, lot L3): a hearth's ground carries no
    /// fire.
    hearths: BTreeSet<Pos>,
}

impl Fires {
    /// The fires' lists that can grow, and the log's (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    pub(crate) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add("world/fires/things", self.things.len());
        inv.add("world/fires/ground", self.ground.len());
        inv.add("world/fires/trees", self.trees.len());
        inv.add("world/fires/burnt", self.burnt.len());
        inv.add("world/fires/warmth", self.warmth.len());
        inv.add("world/fires/natural", self.natural.len());
        inv.add("world/fires/hearths", self.hearths.len());
        let log = &self.log;
        inv.add("events/fire_log/fires", log.fires.len());
        inv.add("events/fire_log/seen", log.seen.len());
        inv.add("events/fire_log/lit_nights", log.lit_nights.len());
        inv.add("events/fire_log/warm_nights", log.warm_nights.len());
        inv.add("events/fire_log/warmed_nights", log.warmed_nights.len());
        inv.add("world/fires/kit", self.kit.len());
        inv.add("events/fire_log/at_hand", log.at_hand.len());
        inv.add("events/fire_log/brands", log.brands.len());
        inv.add("events/fire_log/burns", log.burns.len());
        inv.add("events/fire_log/burnt_dead", log.burnt_dead.len());
        inv.add("events/fire_log/lays", log.lays.len());
        inv.add("events/fire_log/breaks", log.breaks.len());
        inv.add("events/fire_log/left_food", log.left_food.len());
    }

    /// Forgets the natural items drawn where something burns: the spawn
    /// rules they were drawn under changed ([`World::take_content`]).
    pub(crate) fn forget_natural(&mut self) {
        self.natural.clear();
    }

    /// Whether nothing burns and no strike waits.
    fn quiet(&self) -> bool {
        self.things.is_empty()
            && self.ground.is_empty()
            && self.trees.is_empty()
            && self.strikes.is_empty()
    }

    /// The thousandths of the night's cold `body` is spared by the fires
    /// near it now.
    pub(crate) fn warmth_of(&self, body: BodyId) -> u32 {
        self.warmth.get(&body).copied().unwrap_or(0)
    }
}

/// The ticks of `minutes` minutes of the clock in a day of `per_day`.
fn ticks_of(minutes: u64, per_day: u64) -> u64 {
    (minutes * per_day / MINUTES_A_DAY).max(1)
}

/// `per_sqrt_kg` minutes times the square root of `grams` in kilograms:
/// a piece's flames or embers by the law (D62), for what a body knows of
/// them (block 2, lot L3).
pub(crate) fn minutes_for(per_sqrt_kg: u32, grams: u32) -> u64 {
    minutes_by_mass(per_sqrt_kg, grams)
}

/// `per_sqrt_kg` minutes times the square root of `grams` in kilograms.
fn minutes_by_mass(per_sqrt_kg: u32, grams: u32) -> u64 {
    // √(g / 1000) = √(g × 1000) / 1000.
    (u64::from(per_sqrt_kg) * (u64::from(grams) * 1000).isqrt() / 1000).max(1)
}

/// The purpose of the fire's dice (the day's lightning, a smouldering
/// tree's holdover, a fire passing from tile to tile, a thing that
/// catches; told apart by their first key). Kept here, not among
/// `scatter`'s purposes, so that the land's code and its kept files do
/// not change (`vivarium/src/lands.rs`); a test checks it is none of
/// theirs.
const BURNING: u64 = 0x0d62_f12e;

/// A throw of the fire's dice: the run's, a kind and keys.
fn throw(dice: u64, keys: &[u64]) -> u64 {
    scatter::roll(dice, BURNING, keys)
}

/// A biome's name in `snake_case`, as `open_ground.ron` and
/// `burning.ron` write it.
fn biome_key(biome: Biome) -> &'static str {
    match biome {
        Biome::Sea => "sea",
        Biome::Lake => "lake",
        Biome::Desert => "desert",
        Biome::Steppe => "steppe",
        Biome::WoodedSteppe => "wooded_steppe",
        Biome::Grassland => "grassland",
        Biome::Broadleaf => "broadleaf",
        Biome::Jungle => "jungle",
        Biome::MixedForest => "mixed_forest",
        Biome::Conifer => "conifer",
        Biome::Marsh => "marsh",
        Biome::Tundra => "tundra",
        Biome::Alpine => "alpine",
    }
}

/// A tile's bit in its chunk's 1,024.
fn bit_of(pos: Pos) -> (usize, u64) {
    let side = i32::try_from(crate::map::CHUNK_SIZE).expect("small");
    let (x, y) = (pos.x.rem_euclid(side), pos.y.rem_euclid(side));
    let n = usize::try_from(y * side + x).expect("inside the chunk");
    (n / 64, 1 << (n % 64))
}

/// A position as a key of the dice.
fn key(pos: Pos) -> u64 {
    (u64::from(pos.x.cast_unsigned()) << 32) | u64::from(pos.y.cast_unsigned())
}

/// The four neighbours, north, east, south, west.
fn four(pos: Pos) -> [Pos; 4] {
    [
        Pos::new(pos.x, pos.y - 1),
        Pos::new(pos.x + 1, pos.y),
        Pos::new(pos.x, pos.y + 1),
        Pos::new(pos.x - 1, pos.y),
    ]
}

impl World {
    /// What fire did so far ([`FireLog`]).
    #[must_use]
    pub fn fire_log(&self) -> &FireLog {
        &self.fires.log
    }

    /// Whether `item` burns now, and in flames (`Some(true)`) or embers.
    #[must_use]
    pub fn burning(&self, item: ItemId) -> Option<bool> {
        self.fires
            .things
            .get(&item)
            .map(|b| self.tick.0 < b.flames_end)
    }

    /// The things burning lying on `tile` now, in the order of
    /// [`World::items_near`], and whether each flames: read by the tile
    /// each was laid on first, the item only on `tile` (lesson 3), where
    /// every item near was copied to be asked whether it burns. The
    /// ground's own things never burn unless taken into the world.
    pub(crate) fn burning_lying_on(&self, tile: Pos) -> Vec<(ItemId, bool)> {
        self.laid_tiles_in(tile.chunk())
            .filter(|&(_, laid)| laid.is_none_or(|p| p == tile))
            .filter_map(|(id, _)| self.items.get(&id))
            .filter(|i| i.pos() == Some(tile))
            .filter_map(|i| self.burning(i.id).map(|f| (i.id, f)))
            .collect()
    }

    /// The things burning now and where each is (the pages' reading of a
    /// fire's warmth, `brain::page`).
    pub(crate) fn burning_things(&self) -> impl Iterator<Item = (ItemId, Pos)> + '_ {
        self.fires
            .things
            .keys()
            .filter_map(|&id| Some((id, self.items.get(&id)?.pos()?)))
    }

    /// Whether something flames within `tiles` of `pos` on each axis: a
    /// thing lying or carried, the ground, a tree (the evident sight of a
    /// flame near, 2 December 2026).
    #[must_use]
    pub fn flames_near(&self, pos: Pos, tiles: i32) -> bool {
        if self.fires.quiet() {
            return false;
        }
        let now = self.tick.0;
        let near = |p: Pos| (p.x - pos.x).abs() <= tiles && (p.y - pos.y).abs() <= tiles;
        self.fires.things.iter().any(|(id, b)| {
            now < b.flames_end
                && self.items.get(id).is_some_and(|i| match i.place {
                    Place::Ground { pos } => near(pos),
                    Place::Carried { body } => self.body(body).is_some_and(|c| near(c.pos())),
                })
        }) || self
            .fires
            .ground
            .iter()
            .any(|(p, g)| now < g.flames_end && near(*p))
            || self
                .fires
                .trees
                .iter()
                .any(|t| now < t.flames_end && near(t.at))
    }

    /// The tiles a body standing on `here` sees burning now, the ground
    /// or a thing lying there: an evident perception (2 December 2026),
    /// flames within its sight, embers within their glow
    /// ([`FireLight::ember_seen_tiles`]). What its walk weighs a step onto
    /// (block 4, 16 December 2026).
    #[must_use]
    pub fn burning_tiles_seen(&self, here: Pos, rules: &Content) -> BTreeSet<Pos> {
        let mut seen = BTreeSet::new();
        let Some(law) = rules.burning.as_ref() else {
            return seen;
        };
        if self.fires.quiet() {
            return seen;
        }
        let now = self.tick.0;
        let sight = i32::try_from(self.sight_tiles_at(here, rules)).unwrap_or(i32::MAX);
        let glow = i32::try_from(law.light.ember_seen_tiles).unwrap_or(i32::MAX);
        let mut look = |pos: Pos, flames: bool| {
            let reach = if flames { sight } else { glow };
            if (pos.x - here.x).abs() <= reach && (pos.y - here.y).abs() <= reach {
                seen.insert(pos);
            }
        };
        for (pos, g) in &self.fires.ground {
            look(*pos, now < g.flames_end);
        }
        for (id, b) in &self.fires.things {
            if let Some(Place::Ground { pos }) = self.items.get(id).map(|i| i.place) {
                look(pos, now < b.flames_end);
            }
        }
        seen
    }

    /// The tiles burning, the ground or a thing lying there, and whether
    /// in flames, as the fires' last step found them, once a minute of the
    /// clock as their light; west to east. What a walk reads first of
    /// what it might see burning (the brain's eye on its walk), before
    /// it looks ([`World::burning_tiles_seen`]).
    pub(crate) fn burning_lately(&self) -> &[(Pos, bool)] {
        &self.fires.on_ground
    }

    /// Whether the ground of `pos` burns now, and in flames or embers.
    #[must_use]
    pub fn ground_burning(&self, pos: Pos) -> Option<bool> {
        self.fires
            .ground
            .get(&pos)
            .map(|g| self.tick.0 < g.flames_end)
    }

    /// Whether the ground of `pos` burnt this cycle.
    #[must_use]
    pub fn burnt(&self, pos: Pos) -> bool {
        let (word, bit) = bit_of(pos);
        self.fires
            .burnt
            .get(&pos.chunk())
            .is_some_and(|(cycle, bits)| *cycle == self.time().cycle && bits[word] & bit != 0)
    }

    /// The fires a body standing on `pos` sees now: an evident
    /// perception, the light of a flame or a glow (the study, 2.4). By
    /// day, flames within its sight; by night, flames anywhere under an
    /// open sky (a point of light is seen for kilometres) and within the
    /// forest's sight under trees; embers within
    /// [`FireLight::ember_seen_tiles`]. A ground fire is seen as one
    /// glow a chunk.
    #[must_use]
    pub fn burning_seen_from(&self, pos: Pos, rules: &Content) -> Vec<Glow> {
        let Some(law) = rules.burning.as_ref() else {
            return Vec::new();
        };
        if self.fires.light.is_empty() {
            return Vec::new();
        }
        let night = self.is_night(rules);
        let here_forest = self.map.get(pos) == Some(Terrain::Forest);
        // The day's sight, worked out only where a flame by day asks it.
        let mut day_sight = None;
        let forest_sight = f64::from(rules.movement.sight_tiles(Terrain::Forest));
        let (bx, by) = (f64::from(pos.x) + 0.5, f64::from(pos.y) + 0.5);
        let mut seen = Vec::new();
        // Each spot read once: its sources would all be read alike.
        for s in &self.fires.light.spots {
            let d = dist(s.x - bx, s.y - by);
            let reach = if !s.flames {
                f64::from(law.light.ember_seen_tiles)
            } else if !night {
                *day_sight.get_or_insert_with(|| f64::from(self.sight_tiles_at(pos, rules)))
            } else if here_forest || s.forest {
                forest_sight
            } else {
                f64::INFINITY
            };
            if d <= reach {
                let at = s.at;
                if !seen
                    .iter()
                    .any(|g: &Glow| g.at == at && g.flames == s.flames)
                {
                    seen.push(Glow {
                        at,
                        flames: s.flames,
                    });
                }
            }
        }
        seen
    }

    /// Whether a body standing on `pos` sees something burn on the tile
    /// `at` now, by the perception of [`World::burning_seen_from`] (the
    /// same reaches), read for that one tile: the glow of its own fire
    /// seen from afar (block 2, lot L4), a test of one tile rather than a
    /// list of every fire.
    #[must_use]
    pub fn glow_seen(&self, pos: Pos, at: Pos, rules: &Content) -> bool {
        let Some(law) = rules.burning.as_ref() else {
            return false;
        };
        if self.fires.light.is_empty() {
            return false;
        }
        let night = self.is_night(rules);
        let here_forest = self.map.get(pos) == Some(Terrain::Forest);
        let (bx, by) = (f64::from(pos.x) + 0.5, f64::from(pos.y) + 0.5);
        self.fires.light.spots.iter().any(|s| {
            if s.at != at {
                return false;
            }
            let reach = if !s.flames {
                f64::from(law.light.ember_seen_tiles)
            } else if !night {
                f64::from(self.sight_tiles_at(pos, rules))
            } else if here_forest || s.forest {
                f64::from(rules.movement.sight_tiles(Terrain::Forest))
            } else {
                f64::INFINITY
            };
            dist(s.x - bx, s.y - by) <= reach
        })
    }

    /// The tick the fire of `item`, carried, reaches the hand that holds
    /// it ([`Hurt::held_end_percent`]), while it burns: how much of it is
    /// left is evident, as the length of wood still unburnt (block 2, lot
    /// L4: a brand seen to burn down towards the hand).
    #[must_use]
    pub fn hand_end(&self, item: ItemId, rules: &Content) -> Option<u64> {
        let law = rules.burning.as_ref()?;
        let hurt = law.hurt?;
        self.fires
            .things
            .get(&item)
            .map(|b| hand_end(b, law, hurt))
            .filter(|&end| self.tick.0 < end)
    }

    /// How many tiles a thing lying burns on now (block 2, lot L4): the
    /// fires alive, a measure only.
    #[must_use]
    pub fn fires_lying(&self) -> usize {
        let mut tiles: Vec<Pos> = self
            .fires
            .things
            .keys()
            .filter_map(|id| self.items.get(id))
            .filter_map(|i| match i.place {
                Place::Ground { pos } => Some(pos),
                Place::Carried { .. } => None,
            })
            .collect();
        tiles.sort_unstable_by_key(|p| (p.y, p.x));
        tiles.dedup();
        tiles.len()
    }

    /// Whether anything burning lights the ground now: else
    /// [`World::lit`] adds nothing anywhere.
    pub(crate) fn lights_burn(&self) -> bool {
        !self.fires.light.is_empty()
    }

    /// The light on `pos` now, in lux, of the sky (`sky`, as it falls
    /// there) and of what burns near ([`World::fire_lux`]).
    pub(crate) fn lit(&self, pos: Pos, rules: &Content, sky: f64) -> f64 {
        // By day a fire adds nothing that counts: not worked out.
        if sky >= 100.0 {
            return sky;
        }
        sky + self.fire_lux(pos, rules)
    }

    /// The light of what burns falling on `pos` now, in lux: each source
    /// by the square of its distance (at least a metre), as far as it
    /// gives the least light counted, and under trees no farther than
    /// the forest's sight (trunks hide it).
    pub(crate) fn fire_lux(&self, pos: Pos, rules: &Content) -> f64 {
        let Some(law) = rules.burning.as_ref() else {
            return 0.0;
        };
        if self.fires.light.is_empty() {
            return 0.0;
        }
        let light = &self.fires.light;
        let forest_sight = f64::from(rules.movement.sight_tiles(Terrain::Forest));
        let here_forest = self.map.get(pos) == Some(Terrain::Forest);
        let (bx, by) = (f64::from(pos.x) + 0.5, f64::from(pos.y) + 0.5);
        // Each spot's distance, whether trunks hide it, and the square,
        // the same for each of its sources: read once.
        let near: Vec<(f64, bool, f64)> = light
            .spots
            .iter()
            .map(|p| {
                let d = dist(p.x - bx, p.y - by);
                let hidden = (here_forest || p.forest) && d > forest_sight;
                (d, hidden, d.max(1.0) * d.max(1.0))
            })
            .collect();
        let term = |i: usize, reach: f64| {
            let (d, hidden, square) = near[light.spot_of[i]];
            (d <= reach && !hidden).then(|| light.sources[i].cd / square)
        };
        if law.light.least_micro_lux != light.least_micro_lux {
            let least = f64::from(law.light.least_micro_lux.max(1)) / 1_000_000.0;
            return (0..light.sources.len())
                .filter_map(|i| term(i, (light.sources[i].cd / least).sqrt()))
                .sum();
        }
        // A metre or less from a lone spot every source reaches: each
        // gives its candelas whole, added in the same order.
        if let [(d, false, _)] = near[..]
            && d <= 1.0
            && d <= light.least_reach
        {
            return light.cd_sum;
        }
        // The nearest spot not hidden: a block reaching short of it gives
        // nothing.
        let nearest = near
            .iter()
            .filter(|n| !n.1)
            .map(|n| n.0)
            .fold(f64::INFINITY, f64::min);
        let n = light.sources.len();
        light
            .blocks
            .iter()
            .enumerate()
            .filter(|&(_, &top)| nearest <= top)
            .flat_map(|(b, _)| b * LIGHT_BLOCK..((b + 1) * LIGHT_BLOCK).min(n))
            .filter_map(|i| term(i, light.reach[i]))
            .sum()
    }

    /// Sets the tree standing on `at` flaming, struck (the tests): it
    /// smoulders after its flames. Its fire's number.
    #[cfg(test)]
    pub(crate) fn strike_tree(&mut self, at: Pos, rules: &Content) -> u32 {
        let law = rules.burning.clone().expect("fire's laws");
        let fire = self.new_fire(Cause::Lightning, at, true);
        self.flame_tree(fire, at, false, &law, rules);
        fire
    }

    /// Sets `item` burning as a fire of its own (the tests; later, what
    /// men do): nothing when it does not burn or burns already.
    pub fn set_burning(&mut self, item: ItemId, rules: &Content) -> bool {
        let Some(law) = rules.burning.as_ref() else {
            return false;
        };
        let at = match self.items.get(&item).map(|i| i.place) {
            Some(Place::Ground { pos }) => pos,
            Some(Place::Carried { body }) => match self.body(body) {
                Some(b) => b.pos(),
                None => return false,
            },
            None => return false,
        };
        let fire = self.new_fire(Cause::Set, at, false);
        self.ignite_thing(item, (fire, false), law, rules)
    }

    /// Two things against each other `minutes` minutes of the clock (a
    /// thing laid on another, 2 December 2026): when one burns (flames or
    /// embers) and the other is flammable and does not, the other may
    /// catch, each minute with the chance of one over its minutes to
    /// catch, as a thing lying where something burns does ([`Wood`]); it
    /// then burns for the same fire. What caught, if anything.
    pub(crate) fn caught_by_contact(
        &mut self,
        body: BodyId,
        (a, b): (ItemId, ItemId),
        minutes: u64,
        rules: &Content,
    ) -> Option<ItemId> {
        let law = rules.burning.as_ref()?;
        let day = self.time().day;
        let (fire, other) = match (self.fires.things.get(&a), self.fires.things.get(&b)) {
            (Some(burn), None) => (burn.fire, b),
            (None, Some(burn)) => (burn.fire, a),
            (on_a, _) => {
                self.fires.log.lays.push(LayRecord {
                    body,
                    day,
                    on_fire: on_a.is_some(),
                    caught: None,
                    tree: false,
                });
                return None;
            }
        };
        let caught = self.contact_catches(other, fire, minutes, rules, law);
        self.fires.log.lays.push(LayRecord {
            body,
            day,
            on_fire: true,
            caught: caught.then_some(fire),
            tree: false,
        });
        if !caught {
            return None;
        }
        Some(self.fed_by_hands(body, other, fire))
    }

    /// `other` caught for fire `fire` by the hands of `body`: counted as
    /// fed. `other`.
    fn fed_by_hands(&mut self, body: BodyId, other: ItemId, fire: u32) -> ItemId {
        if let Some(burn) = self.fires.things.get_mut(&other) {
            burn.fed = true;
        }
        let record = self.record(fire);
        record.fed += 1;
        record.fed_by.insert(body);
        other
    }

    /// Whether the tree standing on `at` burns: `Some(true)` in flames,
    /// `Some(false)` smouldering, `None` when it does not (piece 3 of
    /// fire, 2 December 2026: what the eye sees of a struck tree).
    #[must_use]
    pub fn tree_burning(&self, at: Pos) -> Option<bool> {
        let now = self.tick.0;
        self.fires
            .trees
            .iter()
            .find(|t| t.at == at)
            .map(|t| now < t.flames_end)
    }

    /// `item`, carried by `body`, laid against the standing tree on `at`
    /// `minutes` minutes of the clock (piece 3 of fire, 2 December 2026):
    /// when the tree flames or smoulders and `item` is flammable, it may
    /// catch by the law of catching ([`World::caught_by_contact`]), for
    /// the tree's fire. What caught, if anything.
    pub(crate) fn caught_against_tree(
        &mut self,
        body: BodyId,
        (item, at): (ItemId, Pos),
        minutes: u64,
        rules: &Content,
    ) -> Option<ItemId> {
        let law = rules.burning.as_ref()?;
        let day = self.time().day;
        let tree = self.fires.trees.iter().find(|t| t.at == at).map(|t| t.fire);
        let already = self.fires.things.contains_key(&item);
        let caught = match tree {
            Some(fire) if !already => self.contact_catches(item, fire, minutes, rules, law),
            _ => false,
        };
        self.fires.log.lays.push(LayRecord {
            body,
            day,
            on_fire: tree.is_some(),
            caught: tree.filter(|_| caught),
            tree: true,
        });
        let fire = tree.filter(|_| caught)?;
        Some(self.fed_by_hands(body, item, fire))
    }

    /// A pull of the bare hands of `body` at a branch of the tree
    /// standing on `at` (piece 3 of fire, 2 December 2026): while the tree
    /// flames or smoulders and has some left ([`StruckTree::breaks`]), a
    /// charred branch comes away: its material, its grams and the fire it
    /// burns for; else nothing (a living branch bends: the trees bear no
    /// dead wood here, said). Counted either way.
    pub(crate) fn break_off_tree(
        &mut self,
        body: BodyId,
        at: Pos,
        rules: &Content,
    ) -> Option<(String, u32, u32)> {
        let law = rules.burning.as_ref()?;
        let day = self.time().day;
        let index = self.fires.trees.iter().position(|t| t.at == at);
        let gave = match index {
            Some(i) if self.fires.trees[i].broken < law.tree.breaks => {
                self.fires.trees[i].broken += 1;
                Some((
                    law.tree.drop_material.clone(),
                    law.tree.drop_g,
                    self.fires.trees[i].fire,
                ))
            }
            _ => None,
        };
        self.fires.log.breaks.push(BreakRecord {
            body,
            day,
            on_fire: index.is_some(),
            gave: gave.is_some(),
        });
        gave
    }

    /// Sets `item` burning for fire `fire`, in flames from now (a branch
    /// broken off a burning tree: out in the air, a smouldering branch
    /// flares, as a holdover's embers do in the wind; simplified, said).
    /// Whether it caught.
    pub(crate) fn burn_for(&mut self, item: ItemId, fire: u32, rules: &Content) -> bool {
        let Some(law) = rules.burning.as_ref() else {
            return false;
        };
        self.ignite_thing(item, (fire, false), law, rules)
    }

    /// Whether `other`, flammable, catches from fire `fire` against it
    /// `minutes` minutes; it then burns.
    fn contact_catches(
        &mut self,
        other: ItemId,
        fire: u32,
        minutes: u64,
        rules: &Content,
        law: &Burning,
    ) -> bool {
        let Some(item) = self.item(other) else {
            return false;
        };
        let grams = item.mass_g;
        if !rules.material(&item.material).is_some_and(|m| m.flammable) {
            return false;
        }
        let per = minutes_by_mass(law.wood.catch_minutes_per_sqrt_kg, grams);
        let now = self.tick.0;
        let dice = self.life_dice();
        let caught =
            (0..minutes.max(1)).any(|m| throw(dice, &[11, other.0, now, m]).is_multiple_of(per));
        caught && self.ignite_thing(other, (fire, false), law, rules)
    }

    /// Opens the record of a new fire at `at`; its number.
    fn new_fire(&mut self, cause: Cause, at: Pos, tree: bool) -> u32 {
        let now = self.time();
        let id = u32::try_from(self.fires.log.fires.len() + 1).unwrap_or(u32::MAX);
        self.fires.log.fires.push(FireRecord {
            id,
            cause,
            lit_tick: self.tick.0,
            at,
            biome: self.biome_name(at),
            tree,
            season: now.season,
            cycle: now.cycle,
            last_flame_tick: self.tick.0,
            out_tick: None,
            tiles: 0,
            bounded: false,
            things: 0,
            food_g: 0,
            roasted_g: 0,
            animals: 0,
            flared: false,
            seen_by: BTreeSet::new(),
            fed: 0,
            fed_by: BTreeSet::new(),
            wild_out_tick: None,
        });
        id
    }

    /// The record of fire `fire`.
    fn record(&mut self, fire: u32) -> &mut FireRecord {
        let index = usize::try_from(fire).expect("small") - 1;
        &mut self.fires.log.fires[index]
    }

    /// The biome of `pos` as the content names it, `valley` with none.
    fn biome_name(&self, pos: Pos) -> String {
        self.map
            .biome(pos)
            .map_or_else(|| "valley".to_owned(), |b| biome_key(b).to_owned())
    }

    /// Gives the wed couple of `body` its kit fire, to be lit the first
    /// time one of the two lies down at night (block 2, lot L3, 13
    /// December 2026; the project lead, 12 December: each family starts
    /// with its fire lit, as a kit object). A family is the wed couple of
    /// D49, read from the spouse link the body holds: no list of
    /// families. Nothing without the content's fire, or without a spouse.
    pub fn give_kit_fire(&mut self, body: BodyId, rules: &Content) {
        if rules.burning.is_none() {
            return;
        }
        let Some(spouse) = self.body(body).and_then(crate::Body::spouse) else {
            return;
        };
        self.fires.kit.insert(body);
        self.fires.kit.insert(spouse);
    }

    /// Whether `body`'s couple holds a kit fire not lit yet (block 2, lot
    /// L3).
    #[must_use]
    pub fn holds_kit_fire(&self, body: BodyId) -> bool {
        self.fires.kit.contains(&body)
    }

    /// The body at `index` lay down: at night, the first of a wed couple
    /// holding its kit fire lights it on the tile beside it nearest its
    /// spouse (block 2, lot L3). Nobody chooses the place: beside the bed
    /// (never on it, nor where another lies: one lying on what burns is
    /// burnt, D62), a metre from the sleeper, as the Hadza sleeping fire
    /// at a hut's door (Mallol et al. 2007). It burns as one branch of
    /// the tree's drop, the least fire there is.
    pub(crate) fn light_kit(&mut self, index: usize, rules: &Content) {
        let Some(law) = rules.burning.as_ref() else {
            return;
        };
        let body = &self.bodies[index];
        let id = body.id;
        if !self.fires.kit.contains(&id) || !self.is_night(rules) {
            return;
        }
        let at = body.pos();
        let spouse = body.spouse();
        let toward = spouse
            .and_then(|s| self.body(s))
            .filter(|s| s.carried_by().is_none())
            .map_or(at, crate::Body::pos);
        let tile = AROUND_EIGHT
            .iter()
            .map(|&(dx, dy)| Pos::new(at.x + dx, at.y + dy))
            .filter(|&p| {
                self.map.get(p).is_some_and(|t| {
                    rules.movement.cost(t).is_some()
                        && !matches!(t, Terrain::Water | Terrain::Ford | Terrain::Brook)
                }) && self.lying_on(p, id).is_none()
            })
            .min_by_key(|&p| {
                let (dx, dy) = (i64::from(p.x - toward.x), i64::from(p.y - toward.y));
                (dx * dx + dy * dy, p.y, p.x)
            });
        let Some(tile) = tile else {
            return;
        };
        // Laid on earth cleared of its grass: a hearth does not light the
        // ground it stands on.
        self.fires.hearths.insert(tile);
        self.fires.kit.remove(&id);
        if let Some(s) = spouse {
            self.fires.kit.remove(&s);
        }
        let item = self.spawn_item(&law.tree.drop_material, law.tree.drop_g, tile);
        // The world knows who laid it, as of every thing laid (N1): the
        // one who lit it (decision lot 2: its own fire, the link of the
        // possession card's step 2).
        if let Some(laid) = self.items.get_mut(&item) {
            laid.laid_by = Some(id);
        }
        let fire = self.new_fire(Cause::Kit, tile, false);
        self.ignite_thing(item, (fire, false), law, rules);
    }

    /// Sets the item `id` burning, for fire `fire`: a flammable thing not
    /// burning yet, lying or carried. A natural item becomes a stored one
    /// first. Whether it caught.
    fn ignite_thing(
        &mut self,
        id: ItemId,
        (fire, whole): (u32, bool),
        law: &Burning,
        rules: &Content,
    ) -> bool {
        if self.fires.things.contains_key(&id) {
            return false;
        }
        self.materialise(id);
        let Some(item) = self.items.get(&id) else {
            return false;
        };
        if !rules.material(&item.material).is_some_and(|m| m.flammable) {
            return false;
        }
        let per_day = self.calendar.ticks_per_day();
        let grams = item.mass_g;
        let flames = ticks_of(
            minutes_by_mass(law.wood.flame_minutes_per_sqrt_kg, grams),
            per_day,
        );
        let embers = ticks_of(
            minutes_by_mass(law.wood.ember_minutes_per_sqrt_kg, grams),
            per_day,
        );
        let now = self.tick.0;
        self.fires.things.insert(
            id,
            Burn {
                fire,
                fed: false,
                whole,
                lit: now,
                start_g: grams,
                flames_end: now + flames,
                embers_end: now + flames + embers,
                bed_from: None,
            },
        );
        self.record(fire).things += 1;
        true
    }

    /// The fire's step, each tick: lightning drawn at dawn; then, once a
    /// minute of the clock and only while something burns or a strike
    /// waits, the strikes, the trees, the ground, the things, what
    /// catches, the light and the warmth.
    pub(crate) fn burn(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let Some(law) = rules.burning.as_ref() else {
            return;
        };
        if self.time().is_day_start() {
            self.draw_lightning(law, rules);
        }
        if self.fires.quiet() {
            if !self.fires.light.is_empty()
                || !self.fires.warmth.is_empty()
                || !self.fires.on_ground.is_empty()
            {
                self.fires.light.clear();
                self.fires.heat.clear();
                self.fires.on_ground.clear();
                self.fires.warmth.clear();
            }
            return;
        }
        let per_day = self.calendar.ticks_per_day();
        if !self.tick.0.is_multiple_of(ticks_of(1, per_day)) {
            return;
        }
        self.strike_due(law, rules);
        self.burn_trees(law, rules);
        self.burn_ground(law, rules);
        self.burn_things(law, rules, events);
        self.burn_bodies(law, rules, events);
        self.catch(law, rules);
        self.gather_sources(law);
        self.warm_and_watch(law, rules);
        self.watch_at_hand(rules);
        self.close_fires();
    }

    /// The day's strikes, drawn at dawn: how many by the world's area,
    /// the highest rate of its biomes, the compression and the season's
    /// share over its journées; each kept by its own biome's rate, at a
    /// tick between noon and dusk.
    fn draw_lightning(&mut self, law: &Burning, rules: &Content) {
        let now = self.time();
        let share = u128::from(law.lightning_season_percent.get(now.season));
        let most = u128::from(law.lightning_milli.values().copied().max().unwrap_or(0));
        if share == 0 || most == 0 {
            return;
        }
        let (w, h) = (self.map.width(), self.map.height());
        let days_a_season = u128::from(self.calendar.days_per_cycle().max(4) / 4);
        // Fires a journée, in millionths: rate (thousandths per 1,000 km²
        // = 10⁹ m², a year) × area (m², a tile a metre) × compression ×
        // share (percent) ÷ the season's journées.
        let micro = most * u128::from(w) * u128::from(h) * u128::from(law.compression) * share
            / (1000 * 1_000_000_000 * 100 * days_a_season / 1_000_000);
        let dice = self.life_dice();
        let day = now.day;
        let whole = micro / 1_000_000;
        let part = u128::from(throw(dice, &[1, day]) % 1_000_000);
        let count = u64::try_from(whole + u128::from(part < micro % 1_000_000)).unwrap_or(0);
        let per_day = self.calendar.ticks_per_day();
        let dusk = per_day * u64::from(rules.needs.night_from_percent.get(now.season)) / 100;
        let start = self.tick.0;
        for k in 0..count.min(64) {
            let r = throw(dice, &[2, day, k]);
            let pos = Pos::new(
                i32::try_from(r % u64::from(w.max(1))).expect("map fits"),
                i32::try_from((r >> 32) % u64::from(h.max(1))).expect("map fits"),
            );
            let rate = law
                .lightning_milli
                .get(&self.biome_name(pos))
                .copied()
                .unwrap_or(0);
            if throw(dice, &[3, day, k]) % u64::try_from(most).unwrap_or(1) >= u64::from(rate) {
                continue;
            }
            let tick = start + dusk / 2 + throw(dice, &[4, day, k]) % (dusk / 2).max(1);
            self.fires.strikes.push((tick, pos));
        }
    }

    /// Lets fall the strikes whose tick has come.
    fn strike_due(&mut self, law: &Burning, rules: &Content) {
        let now = self.tick.0;
        let due: Vec<Pos> = self
            .fires
            .strikes
            .iter()
            .filter(|(t, _)| *t <= now)
            .map(|(_, p)| *p)
            .collect();
        self.fires.strikes.retain(|(t, _)| *t > now);
        for pos in due {
            self.lightning_strike(pos, law, rules);
        }
    }

    /// A strike near `pos`: it goes to the tallest tree within
    /// [`Burning::attract_m`], which flames; with none, it lights the
    /// ground if the ground there burns; else nothing.
    pub fn lightning_strike(&mut self, pos: Pos, law: &Burning, rules: &Content) {
        let biome = self.biome_name(pos);
        *self.fires.log.strikes.entry(biome).or_default() += 1;
        if let Some(at) = self.tallest_near(pos, law.attract_m) {
            let fire = self.new_fire(Cause::Lightning, at, true);
            self.flame_tree(fire, at, false, law, rules);
            return;
        }
        let dry = law.dry_permille.get(self.time().season);
        if dry > 0 && law.litter(self.map.get(pos)).is_some() && !self.burnt(pos) {
            let fire = self.new_fire(Cause::Lightning, pos, false);
            self.ignite_ground(pos, fire, law, rules);
        } else {
            self.fires.log.struck_nothing += 1;
        }
    }

    /// The trunk tile of the tallest tree within `metres` of `pos`, the
    /// nearest of the tallest.
    fn tallest_near(&self, pos: Pos, metres: u32) -> Option<Pos> {
        let r = i32::try_from(metres).unwrap_or(i32::MAX);
        let side = i32::try_from(crate::map::CHUNK_SIZE).expect("small");
        let reach = r.div_euclid(side) + 1;
        let home = pos.chunk();
        let mut best: Option<(u32, i64, Pos)> = None;
        for cy in home.y - reach..=home.y + reach {
            for cx in home.x - reach..=home.x + reach {
                let chunk = ChunkPos::new(cx, cy);
                let changes = self.changes_in(chunk);
                for tree in self.trees_in(chunk).iter() {
                    if changes.is_some_and(|c| c.felled.contains(&tree.key)) {
                        continue;
                    }
                    let at = tree.at.tile();
                    let (dx, dy) = (i64::from(at.x - pos.x), i64::from(at.y - pos.y));
                    let d2 = dx * dx + dy * dy;
                    if d2 > i64::from(r) * i64::from(r) {
                        continue;
                    }
                    let height = self
                        .species
                        .get(tree.species)
                        .map_or(0, |s| (s.height_m * 10.0) as u32);
                    let better = best.is_none_or(|(h, d, p)| {
                        (height, -d2, std::cmp::Reverse(key(at)))
                            > (h, -d, std::cmp::Reverse(key(p)))
                    });
                    if better {
                        best = Some((height, d2, at));
                    }
                }
            }
        }
        best.map(|(_, _, at)| at)
    }

    /// Sets the tree on `at` flaming for fire `fire`: its crop of the
    /// cycle burns, it drops burning branches around it, then it will
    /// smoulder (or, flared again, go out after its flames).
    fn flame_tree(&mut self, fire: u32, at: Pos, flared: bool, law: &Burning, rules: &Content) {
        let per_day = self.calendar.ticks_per_day();
        let now = self.tick.0;
        let flames_end = now + ticks_of(u64::from(law.tree.flame_minutes), per_day);
        let smoulder_end = if flared {
            flames_end
        } else {
            // The holdover: each hour it goes on smouldering with the
            // chance that gives its median (½ = (1 − p)^median), at most
            // the content's journées.
            let median = u64::from(law.tree.smoulder_hours_median.max(1));
            let most_h = u64::from(law.tree.smoulder_days_most) * 24;
            // 693 thousandths: ln 2.
            let dies = (693_000 / median).clamp(1, 1_000_000);
            let dice = self.life_dice();
            let hours = (0..most_h)
                .find(|h| throw(dice, &[5, u64::from(fire), *h]) % 1_000_000 < dies)
                .unwrap_or(most_h);
            flames_end + hours * per_day / 24
        };
        if let Some(tree) = self.fires.trees.iter_mut().find(|t| t.at == at) {
            tree.flames_end = flames_end;
            tree.smoulder_end = smoulder_end;
            tree.flared = flared;
        } else {
            self.fires.trees.push(TreeBurn {
                fire,
                at,
                flames_end,
                smoulder_end,
                flared,
                broken: 0,
            });
        }
        self.burn_crops_at(at, true, fire, rules);
        let r = i32::try_from(law.tree.drop_m.min(1000)).expect("small");
        let span = u64::from(law.tree.drop_m.min(1000)) * 2 + 1;
        for k in 0..law.tree.drops {
            let roll = throw(self.life_dice(), &[6, u64::from(fire), u64::from(k), now]);
            let dx = i32::try_from(roll % span).expect("small") - r;
            let dy = i32::try_from((roll >> 32) % span).expect("small") - r;
            let p = Pos::new(at.x + dx, at.y + dy);
            if self.map.get(p).is_none() {
                continue;
            }
            let id = self.spawn_item(&law.tree.drop_material, law.tree.drop_g, p);
            self.ignite_thing(id, (fire, false), law, rules);
        }
    }

    /// The struck trees: flames end in smouldering; smouldering ends in
    /// flames again when the ground is dry that day (a holdover fire
    /// coming out), else the tree goes out.
    fn burn_trees(&mut self, law: &Burning, rules: &Content) {
        let now = self.tick.0;
        let dry = law.dry_permille.get(self.time().season);
        let ended: Vec<TreeBurn> = self
            .fires
            .trees
            .iter()
            .filter(|t| t.smoulder_end <= now)
            .copied()
            .collect();
        self.fires.trees.retain(|t| t.smoulder_end > now);
        for tree in ended {
            if tree.flared {
                continue;
            }
            let roll = throw(self.life_dice(), &[7, u64::from(tree.fire)]) % 1000;
            if roll < u64::from(dry) {
                self.record(tree.fire).flared = true;
                self.flame_tree(tree.fire, tree.at, true, law, rules);
                if law.litter(self.map.get(tree.at)).is_some() {
                    self.ignite_ground(tree.at, tree.fire, law, rules);
                }
            }
        }
    }

    /// Sets the ground of `pos` burning for fire `fire`, if it burns: a
    /// litter, dry, not burnt this cycle, the fire under its bound. Its
    /// plants' crops burn, and its passing to each neighbour is thrown
    /// now (by night at its share).
    fn ignite_ground(&mut self, pos: Pos, fire: u32, law: &Burning, rules: &Content) {
        let Some(litter) = law.litter(self.map.get(pos)) else {
            return;
        };
        let dry = law.dry_permille.get(self.time().season);
        if dry == 0
            || self.burnt(pos)
            || self.fires.ground.contains_key(&pos)
            || self.fires.hearths.contains(&pos)
        {
            return;
        }
        if self.record(fire).tiles >= law.most_tiles {
            self.record(fire).bounded = true;
            return;
        }
        let cycle = self.time().cycle;
        let (word, bit) = bit_of(pos);
        let entry = self
            .fires
            .burnt
            .entry(pos.chunk())
            .or_insert((cycle, [0; 16]));
        if entry.0 != cycle {
            *entry = (cycle, [0; 16]);
        }
        entry.1[word] |= bit;
        self.record(fire).tiles += 1;
        let night = if self.is_night(rules) {
            u64::from(law.night_spread_percent)
        } else {
            100
        };
        let chance = u64::from(litter.spread_permille) * u64::from(dry) * night / 100_000;
        let now = self.tick.0;
        let dice = self.life_dice();
        let mut next = 0_u8;
        for (k, _) in four(pos).iter().enumerate() {
            if throw(dice, &[8, key(pos), now, k as u64]) % 1000 < chance {
                next |= 1 << k;
            }
        }
        let per_day = self.calendar.ticks_per_day();
        let flames_end = now + ticks_of(u64::from(litter.flame_minutes), per_day);
        self.fires.ground.insert(
            pos,
            GroundBurn {
                fire,
                lit: now,
                fuel_g: litter.fuel_g_m2,
                flames_end,
                embers_end: flames_end + ticks_of(u64::from(litter.ember_minutes), per_day),
                next,
            },
        );
        self.burn_crops_at(pos, false, fire, rules);
        // The small animals it kills (piece 3 of fire): by the litter's
        // count a hectare, a tile a ten-thousandth of it.
        if let Some(feeds) = law.feeds.as_ref()
            && throw(dice, &[12, key(pos), now]) % 10_000_000
                < u64::from(litter.killed_per_ha_milli)
        {
            let id = self.spawn_item(&feeds.animal_material, feeds.animal_g, pos);
            self.fires.log.left_food.insert(id, fire);
            self.record(fire).animals += 1;
        }
    }

    /// The ground: tiles whose flames ended pass their fire on; tiles
    /// whose embers died are out.
    fn burn_ground(&mut self, law: &Burning, rules: &Content) {
        let now = self.tick.0;
        let passing: Vec<(Pos, u32, u8)> = self
            .fires
            .ground
            .iter_mut()
            .filter(|(_, g)| g.flames_end <= now && g.next != 0)
            .map(|(p, g)| {
                let next = std::mem::take(&mut g.next);
                (*p, g.fire, next)
            })
            .collect();
        for (pos, fire, next) in passing {
            for (k, to) in four(pos).into_iter().enumerate() {
                if next & (1 << k) != 0 {
                    self.ignite_ground(to, fire, law, rules);
                }
            }
        }
        self.fires.ground.retain(|_, g| g.embers_end > now);
    }

    /// The things that burn: their mass burns down; spent, they are ash
    /// and gone; lying in water, they go out; flaming on dry ground, they
    /// may light it, as a burning tile lights its neighbour over its
    /// flames.
    fn burn_things(&mut self, law: &Burning, rules: &Content, events: &mut Vec<Event>) {
        let now = self.tick.0;
        self.bank_beds(law);
        let dry = law.dry_permille.get(self.time().season);
        let ids: Vec<(ItemId, Burn)> = self.fires.things.iter().map(|(i, b)| (*i, *b)).collect();
        let mut carriers = BTreeSet::new();
        for (id, burn) in ids {
            let Some(place) = self.items.get(&id).map(|i| i.place) else {
                self.fires.things.remove(&id);
                continue;
            };
            if burn.embers_end <= now {
                self.fires.things.remove(&id);
                self.burn_away(id, rules, events);
                continue;
            }
            let left = left_g(&burn, law, now);
            if let Some(item) = self.items.get_mut(&id) {
                item.mass_g = left.max(1);
            }
            match place {
                Place::Carried { body } => {
                    carriers.insert(body);
                    self.fires.log.brands.entry(id).or_insert(body);
                }
                Place::Ground { pos } => {
                    let terrain = self.map.get(pos);
                    if matches!(
                        terrain,
                        Some(Terrain::Water | Terrain::Ford | Terrain::Brook)
                    ) {
                        self.fires.things.remove(&id);
                        continue;
                    }
                    if now < burn.flames_end
                        && let Some(litter) = law.litter(terrain)
                    {
                        let chance = u64::from(litter.spread_permille) * u64::from(dry)
                            / 1000
                            / u64::from(litter.flame_minutes.max(1));
                        if throw(self.life_dice(), &[9, id.0, now]) % 1000 < chance {
                            self.ignite_ground(pos, burn.fire, law, rules);
                        }
                    }
                }
            }
        }
        for body in carriers {
            if let Some(index) = self.index_of(body) {
                self.refresh_load(index, rules);
            }
        }
    }

    /// The hearth's bed (block 2, lot L3, 13 December 2026; the project
    /// lead's yes on (A), 13 December): where two pieces or more burn
    /// together on one tile, their embers are one bed under its ash and
    /// glow [`Wood::bed_hours`] after the last flames there, whatever
    /// each piece's mass; a lone stick's embers die by its own (D62). The
    /// embers' heat is their mass over their glow: a bed kept long gives
    /// little warmth, as banked coals do. Ash insulates and starves the
    /// coals of air; the hearths of most foraging peoples keep embers
    /// through the night (`McCauley` et al. 2020: in 10 groups of 35 the
    /// fire burns all night and dies in the morning; 8 of 28 revive their
    /// own ashes). How long: « réglé », no field figure found.
    fn bank_beds(&mut self, law: &Burning) {
        if law.wood.bed_hours == 0 {
            return;
        }
        let bed = ticks_of(
            u64::from(law.wood.bed_hours) * 60,
            self.calendar.ticks_per_day(),
        );
        let mut tiles: BTreeMap<Pos, (u32, u64)> = BTreeMap::new();
        // Each piece's tile read once, for both passes.
        let mut lying = Vec::with_capacity(self.fires.things.len());
        for (id, b) in &self.fires.things {
            let at = match self.items.get(id).map(|i| i.place) {
                Some(Place::Ground { pos }) => Some(pos),
                _ => None,
            };
            if let Some(pos) = at {
                let t = tiles.entry(pos).or_default();
                t.0 += 1;
                t.1 = t.1.max(b.flames_end);
            }
            lying.push(at);
        }
        tiles.retain(|_, (n, _)| *n >= 2);
        if tiles.is_empty() {
            return;
        }
        let now = self.tick.0;
        for (b, at) in self.fires.things.values_mut().zip(lying) {
            if let Some(pos) = at
                && let Some(&(_, last_flames)) = tiles.get(&pos)
                && last_flames + bed > b.embers_end
            {
                // What is left when the bed takes it: the embers it has now,
                // or, still in flames, all its embers' share when they end.
                b.bed_from = Some(if now < b.flames_end {
                    let rest =
                        u64::from(b.start_g) * u64::from(100 - law.wood.flame_mass_percent) / 100;
                    (b.flames_end, u32::try_from(rest).unwrap_or(u32::MAX))
                } else {
                    (now, left_g(b, law, now))
                });
                b.embers_end = last_flames + bed;
            }
        }
    }

    /// Takes a thing burnt to ash out of the world, as a thing spoilt is
    /// ([`World::spoil`]): what lay in it spills.
    fn burn_away(&mut self, id: ItemId, rules: &Content, events: &mut Vec<Event>) {
        let Some(item) = self.remove_item(id) else {
            return;
        };
        match item.place {
            Place::Ground { pos } => {
                for thing in self.inside_on_ground(id, pos) {
                    if let Some(thing) = self.items.get_mut(&thing) {
                        thing.within = None;
                    }
                }
                events.push(Event::ItemRemoved {
                    item: id,
                    at: pos,
                    version: self.chunk_version(pos.chunk()),
                    by: None,
                });
            }
            Place::Carried { body } => {
                if let Some(index) = self.index_of(body) {
                    self.spill(index, id, rules, events);
                    let was_held = self.bodies[index].held == Some(id);
                    self.bodies[index].let_go(id);
                    self.inventory_changed(index, rules, events);
                    if was_held {
                        events.push(Event::BodyHolds { body, item: None });
                    }
                }
            }
        }
    }

    /// The burn (F5; approved 2 December 2026), each minute something
    /// burns: a body standing on a tile where something burns (the
    /// ground, a thing lying in flames or embers) loses the vitality of
    /// [`Hurt`] for flames or embers; a body carrying a thing burnt down
    /// to the hand ([`Hurt::held_end_percent`]) loses the embers' for each
    /// and lets them all go at its feet. Held by its cold end, a thing
    /// burning does not burn the hand before. The body's reflexes, not ideas: the pain wakes
    /// it, and it steps off a burning tile to the nearest open tile
    /// around where nothing burns. A burn told by [`Event::Burnt`]; one
    /// that empties its vitality kills ([`crate::Death::Burnt`]).
    fn burn_bodies(&mut self, law: &Burning, rules: &Content, events: &mut Vec<Event>) {
        let Some(hurt) = law.hurt else {
            return;
        };
        let now = self.tick.0;
        // The tiles where something burns: in flames, or embers only.
        let mut tiles: BTreeMap<Pos, bool> = BTreeMap::new();
        for (pos, g) in &self.fires.ground {
            *tiles.entry(*pos).or_default() |= now < g.flames_end;
        }
        let mut held: Vec<(BodyId, ItemId)> = Vec::new();
        for (id, b) in &self.fires.things {
            match self.items.get(id).map(|i| i.place) {
                Some(Place::Ground { pos }) => {
                    *tiles.entry(pos).or_default() |= now < b.flames_end;
                }
                Some(Place::Carried { body }) if now >= hand_end(b, law, hurt) => {
                    held.push((body, *id));
                }
                _ => {}
            }
        }
        if tiles.is_empty() && held.is_empty() {
            return;
        }
        let day = self.time().day;
        let mut burnt: BTreeMap<BodyId, (u32, bool, Vec<ItemId>, u32)> = BTreeMap::new();
        for body in &self.bodies {
            if let Some(&flames) = tiles.get(&body.pos()) {
                let points = if flames {
                    hurt.flames_points
                } else {
                    hurt.embers_points
                };
                burnt.insert(body.id, (points, flames, Vec::new(), 0));
            }
        }
        for (body, item) in held {
            let e = burnt.entry(body).or_insert((0, false, Vec::new(), 0));
            e.3 += hurt.embers_points;
            e.2.push(item);
        }
        let mut dead = Vec::new();
        for (id, (tile_points, flames, items, hand_points)) in burnt {
            let item = items.first().copied();
            let points = tile_points + hand_points;
            let Some(index) = self.index_of(id) else {
                continue;
            };
            let asleep = self.bodies[index].condition.asleep;
            let deepest = self.burn_wounds(index, (tile_points, hand_points), rules);
            // The hand lets go what burns it, every thing that burns it at
            // once (the withdrawal reflex; block 2, lot L4: before, one a
            // minute): each falls at its feet, as a thing laid down.
            for item in items {
                if self
                    .items
                    .get(&item)
                    .is_some_and(|i| i.place == Place::Carried { body: id })
                {
                    self.drop(id, item, rules, events);
                }
            }
            let at = self.bodies[index].pos();
            let c = &mut self.bodies[index].condition;
            c.vitality
                .lower(u64::from(points.min(crate::GAUGE_MAX)) * crate::GAUGE_SCALE);
            self.wake(index, events);
            if tiles.contains_key(&at) {
                self.step_off(index, &tiles, rules, events);
            }
            let pain = self.bodies[index].condition.pain;
            self.fires.log.burns.push(BurnRecord {
                body: id,
                day,
                at: (now, at),
                flames,
                held: item.is_some(),
                asleep,
                depth: deepest.map_or(0, |(_, d)| d),
                peak: deepest.map_or(0, |(p, _)| p),
                pain,
            });
            events.push(Event::Burnt {
                body: id,
                at,
                flames,
                held: item,
                under: tiles.contains_key(&at),
                asleep,
            });
            if self.bodies[index].condition.vitality.is_empty() {
                dead.push(id);
            } else {
                let c = &self.bodies[index].condition;
                events.push(Event::ConditionChanged {
                    body: id,
                    summary: c.summary(),
                });
            }
        }
        for id in dead {
            self.fires.log.burnt_dead.insert(id);
            self.die(id, crate::Death::Burnt, rules, events);
        }
    }

    /// The wounds of a burn (lot D1, 13 December 2026): the tile burns the
    /// body lying on it asleep, else a foot (the one that stepped: either),
    /// by `tile` points; the thing held, the hand, by `hand` points. The
    /// deepest wound's pain and depth; nothing without the content's
    /// `pain`.
    fn burn_wounds(
        &mut self,
        index: usize,
        (tile, hand): (u32, u32),
        rules: &Content,
    ) -> Option<(u8, u8)> {
        let law = rules.needs.pain.as_ref()?;
        let (id, asleep) = (self.bodies[index].id, self.bodies[index].condition.asleep);
        let (now, minute) = (self.tick.0, ticks_of(1, self.calendar.ticks_per_day()));
        // The journée as the world dates its days from 0 ([`World::today`]).
        let today = u32::try_from(self.today()).unwrap_or(u32::MAX);
        let feet = if (u64::from(id.0) + u64::from(today)).is_multiple_of(2) {
            [crate::Limb::LeftLeg, crate::Limb::RightLeg]
        } else {
            [crate::Limb::RightLeg, crate::Limb::LeftLeg]
        };
        let lying = [crate::Limb::Torso];
        let c = &mut self.bodies[index].condition;
        let mut deepest: Option<(u8, u8)> = None;
        for (points, limbs) in [
            (tile, if asleep { &lying[..] } else { &feet[..] }),
            (hand, &[crate::Limb::RightArm][..]),
        ] {
            if points > 0 {
                let w = c.burn(law, limbs, points, (now, minute, today));
                if w.map(|(_, d)| d) > deepest.map(|(_, d)| d) {
                    deepest = w;
                }
            }
        }
        deepest
    }

    /// The body at `index` steps off its burning tile (a reflex, the
    /// burn's): to the nearest open tile of the eight around where
    /// nothing of `tiles` burns, its walk dropped; it stays when there is
    /// none.
    fn step_off(
        &mut self,
        index: usize,
        tiles: &BTreeMap<Pos, bool>,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        let here = self.bodies[index].pos();
        let open = {
            let trunks = self.trunks();
            [
                (0, -1),
                (1, 0),
                (0, 1),
                (-1, 0),
                (1, -1),
                (1, 1),
                (-1, 1),
                (-1, -1),
            ]
            .into_iter()
            .map(|(dx, dy)| Pos::new(here.x + dx, here.y + dy))
            .find(|p| {
                !tiles.contains_key(p)
                    && self
                        .map
                        .get(*p)
                        .is_some_and(|t| rules.movement.cost(t).is_some())
                    && !trunks.blocks(*p)
            })
        };
        let Some(tile) = open else {
            return;
        };
        let id = self.bodies[index].id;
        let body = &mut self.bodies[index];
        let had_route = !body.route.is_empty();
        body.route.clear();
        body.forget_way();
        body.at = tile.centre();
        if tile.chunk() != here.chunk() {
            self.leave_chunk(id, here.chunk());
            self.enter_chunk(id, tile.chunk());
        }
        let at = self.bodies[index].at;
        events.push(Event::BodyMoved {
            body: id,
            to: tile,
            at,
            remaining: 0,
        });
        if had_route {
            events.push(Event::BodyStopped { body: id, at });
        }
    }

    /// What catches: a flammable thing lying on a tile where something
    /// burns, each minute with the chance of one over its minutes to
    /// catch.
    fn catch(&mut self, law: &Burning, rules: &Content) {
        // Each tile where something burns: the fire, and whether all that
        // burns there was caught by hands (what catches from it then is
        // too).
        let mut tiles: BTreeMap<Pos, FireHere> = BTreeMap::new();
        for (pos, g) in &self.fires.ground {
            tiles.insert(*pos, (g.fire, false));
        }
        for t in &self.fires.trees {
            tiles.insert(t.at, (t.fire, false));
        }
        for (id, burn) in &self.fires.things {
            if let Some(Place::Ground { pos }) = self.items.get(id).map(|i| i.place) {
                let tile = tiles.entry(pos).or_insert((burn.fire, burn.fed));
                tile.1 &= burn.fed;
            }
        }
        let mut by_chunk: BTreeMap<ChunkPos, Vec<(Pos, FireHere)>> = BTreeMap::new();
        for (pos, fire) in tiles {
            by_chunk.entry(pos.chunk()).or_default().push((pos, fire));
        }
        let now = self.tick.0;
        let dice = self.life_dice();
        let mut caught = Vec::new();
        for (chunk, here) in &by_chunk {
            // The flammable things lying there: the stored ones by the
            // chunk's index, the ground's own as last drawn for the
            // count taken there (drawing them is the costly part).
            // By the tile each was laid on first, the item read only on
            // a tile that burns and not burning already (what is skipped
            // below anyway, lesson 3).
            let mut lying: Vec<Lying> = self
                .laid_tiles_in(*chunk)
                .filter(|&(id, laid)| {
                    laid.is_none_or(|p| here.iter().any(|(q, _)| *q == p))
                        && !self.fires.things.contains_key(&id)
                })
                .filter_map(|(id, _)| self.items.get(&id))
                .filter(|i| rules.material(&i.material).is_some_and(|m| m.flammable))
                .filter_map(|i| Some((i.id, i.pos()?, i.mass_g)))
                .collect();
            let taken = self.changes.get(chunk).map_or(0, |c| c.taken_key());
            if self
                .fires
                .natural
                .get(chunk)
                .is_none_or(|(t, _)| *t != taken)
            {
                let natural = self
                    .natural_in(*chunk)
                    .into_iter()
                    .filter(|i| rules.material(&i.material).is_some_and(|m| m.flammable))
                    .filter_map(|i| Some((i.id, i.pos()?, i.mass_g)))
                    .collect();
                self.fires.natural.insert(*chunk, (taken, natural));
            }
            lying.extend(self.fires.natural[chunk].1.iter().copied());
            for (id, pos, grams) in lying {
                let Some((_, fire)) = here.iter().find(|(p, _)| *p == pos) else {
                    continue;
                };
                if self.fires.things.contains_key(&id) {
                    continue;
                }
                let minutes = minutes_by_mass(law.wood.catch_minutes_per_sqrt_kg, grams);
                if throw(dice, &[10, id.0, now]).is_multiple_of(minutes) {
                    caught.push((id, *fire));
                }
            }
        }
        self.fires
            .natural
            .retain(|chunk, _| by_chunk.contains_key(chunk));
        for (id, (fire, fed)) in caught {
            if self.ignite_thing(id, (fire, true), law, rules) && fed {
                if let Some(burn) = self.fires.things.get_mut(&id) {
                    burn.fed = true;
                }
                self.record(fire).fed += 1;
            }
        }
    }

    /// The sources of light and warmth now: each thing and tree, each
    /// tile of ground for the warmth, and the ground's tiles gathered a
    /// chunk for the light.
    fn gather_sources(&mut self, law: &Burning) {
        let now = self.tick.0;
        let per_day = self.calendar.ticks_per_day() as f64;
        let kj = f64::from(law.heat.wood_kj_per_g);
        let radiant = f64::from(law.heat.radiant_percent) / 100.0;
        let lumen = f64::from(law.light.lumen_per_kw);
        let ember_light = f64::from(law.light.ember_percent) / 100.0;
        let flame_share = f64::from(law.wood.flame_mass_percent) / 100.0;
        // Watts of burning `grams` over `ticks`.
        let watts = |grams: f64, ticks: u64| {
            grams * kj * 1000.0 / (ticks.max(1) as f64 * 86_400.0 / per_day)
        };
        let source = |at: (f64, f64), w: f64, flames: bool, forest: bool, fire: u32| {
            let cd = w / 1000.0 * lumen / (4.0 * std::f64::consts::PI)
                * if flames { 1.0 } else { ember_light };
            Source {
                x: at.0,
                y: at.1,
                cd,
                radiant_w: w * radiant,
                flames,
                forest,
                fire,
            }
        };
        let mut heat = Vec::new();
        let mut on_ground = Vec::new();
        for (id, b) in &self.fires.things {
            let Some(item) = self.items.get(id) else {
                continue;
            };
            let flames = now < b.flames_end;
            let pos = match item.place {
                Place::Ground { pos } => {
                    on_ground.push((pos, flames));
                    pos
                }
                Place::Carried { body } => match self.body(body) {
                    Some(c) => c.pos(),
                    None => continue,
                },
            };
            let start = f64::from(b.start_g);
            let w = if flames {
                watts(start * flame_share, b.flames_end - b.lit)
            } else if let Some((from, grams)) = b.bed_from.filter(|(from, _)| now >= *from) {
                // Banked: what was left when the bed took it, over the
                // bed's glow.
                watts(f64::from(grams), b.embers_end - from)
            } else {
                watts(start * (1.0 - flame_share), b.embers_end - b.flames_end)
            };
            let forest = self.map.get(pos) == Some(Terrain::Forest);
            heat.push(source(centre(pos), w, flames, forest, b.fire));
        }
        for t in &self.fires.trees {
            let flames = now < t.flames_end;
            let kw = if flames {
                law.tree.flame_kw
            } else {
                law.tree.smoulder_kw
            };
            let forest = self.map.get(t.at) == Some(Terrain::Forest);
            heat.push(source(
                centre(t.at),
                f64::from(kw) * 1000.0,
                flames,
                forest,
                t.fire,
            ));
        }
        let mut light = heat.clone();
        let mut chunks: BTreeMap<(ChunkPos, bool), Source> = BTreeMap::new();
        for (pos, g) in &self.fires.ground {
            let flames = now < g.flames_end;
            on_ground.push((*pos, flames));
            let fuel = f64::from(g.fuel_g);
            let w = if flames {
                watts(fuel * flame_share, g.flames_end - g.lit)
            } else {
                watts(fuel * (1.0 - flame_share), g.embers_end - g.flames_end)
            };
            let forest = self.map.get(*pos) == Some(Terrain::Forest);
            let s = source(centre(*pos), w, flames, forest, g.fire);
            heat.push(s);
            chunks
                .entry((pos.chunk(), flames))
                .and_modify(|c| {
                    let all = c.cd + s.cd;
                    if all > 0.0 {
                        c.x = (c.x * c.cd + s.x * s.cd) / all;
                        c.y = (c.y * c.cd + s.y * s.cd) / all;
                    }
                    c.cd = all;
                    c.radiant_w += s.radiant_w;
                    c.forest |= s.forest;
                })
                .or_insert(s);
        }
        light.extend(chunks.into_values());
        self.fires.heat = heat;
        self.fires.light = Light::of(light, law.light.least_micro_lux);
        on_ground.sort_unstable_by_key(|&(p, _)| (p.x, p.y));
        self.fires.on_ground = on_ground;
    }

    /// The warmth each body receives at night, and what the measures
    /// count: who sees a fire, who stands in its light at night, whom it
    /// warms; when a fire last flamed.
    fn warm_and_watch(&mut self, law: &Burning, rules: &Content) {
        let night = self.is_night(rules);
        let day = self.time().day;
        // The night a warmth belongs to, by the journée of its dawn.
        let dawn_day =
            day + u64::from(self.time().tick_of_day >= self.calendar.ticks_per_day() / 2);
        let face = f64::from(law.heat.body_face_dm2) / 100.0;
        let warm_w = f64::from(law.heat.warm_w);
        let now = self.tick.0;
        let mut warmth = BTreeMap::new();
        let mut seen = Vec::new();
        let mut lit = Vec::new();
        let near: BTreeSet<ChunkPos> = self
            .fires
            .heat
            .iter()
            .map(|s| Pos::new(s.x.floor() as i32, s.y.floor() as i32).chunk())
            .collect();
        for body in &self.bodies {
            let pos = body.pos();
            let glows = self.burning_seen_from(pos, rules);
            if !glows.is_empty() {
                seen.push((body.id, glows));
            }
            if !night {
                continue;
            }
            let (bx, by) = (
                f64::from(body.at().x) / 1000.0,
                f64::from(body.at().y) / 1000.0,
            );
            let c = pos.chunk();
            let close = (-1..=1)
                .any(|dy| (-1..=1).any(|dx| near.contains(&ChunkPos::new(c.x + dx, c.y + dy))));
            if close {
                let w: f64 = self
                    .fires
                    .heat
                    .iter()
                    .filter(|s| {
                        (s.x - bx).abs() <= f64::from(WARMTH_TILES)
                            && (s.y - by).abs() <= f64::from(WARMTH_TILES)
                    })
                    .map(|s| {
                        let d = dist(s.x - bx, s.y - by).max(1.0);
                        s.radiant_w * face / (4.0 * std::f64::consts::PI * d * d)
                    })
                    .sum();
                let share = ((w / warm_w).min(1.0) * 1000.0).round() as u32;
                if share > 0 {
                    warmth.insert(body.id, share);
                }
            }
            if self.fire_lux(pos, rules) >= IN_LIGHT_LUX {
                lit.push(body.id);
            }
        }
        for (body, glows) in seen {
            self.fires.log.seen.insert((body, day));
            for glow in glows {
                // The first source on the tile is the first of the
                // first spot there.
                let fire = self
                    .fires
                    .light
                    .spots
                    .iter()
                    .find(|s| s.at == glow.at)
                    .map(|s| s.fire);
                if let Some(fire) = fire {
                    self.record(fire).seen_by.insert(body);
                }
            }
        }
        for body in lit {
            self.fires.log.lit_nights.insert((body, day));
        }
        for (body, share) in &warmth {
            self.fires.log.warm_nights.insert((*body, day));
            if *share >= WARMED_PERMILLE {
                self.fires.log.warmed_nights.insert((*body, dawn_day));
            }
            self.fires.log.warmth_minutes_permille += u64::from(*share);
        }
        self.fires.warmth = warmth;
        let flaming: BTreeSet<u32> = self
            .fires
            .heat
            .iter()
            .filter(|s| s.flames)
            .map(|s| s.fire)
            .collect();
        for fire in flaming {
            self.record(fire).last_flame_tick = now;
        }
    }

    /// Counts the bodies within the hands' sight (`near_tiles`) of a
    /// burning thing lying on the ground, a measure only.
    fn watch_at_hand(&mut self, rules: &Content) {
        let mut lying: Vec<Pos> = self
            .fires
            .things
            .keys()
            .filter_map(|id| match self.items.get(id).map(|i| i.place) {
                Some(Place::Ground { pos }) => Some(pos),
                _ => None,
            })
            .collect();
        if lying.is_empty() {
            return;
        }
        // Each tile once: the pieces of a hearth lie on one.
        lying.sort_unstable_by_key(|p| (p.x, p.y));
        lying.dedup();
        let sight = i32::try_from(rules.needs.hands.near_tiles).unwrap_or(4);
        let day = self.time().day;
        let at_hand: Vec<BodyId> = self
            .bodies
            .iter()
            .filter(|b| {
                let pos = b.pos();
                lying
                    .iter()
                    .any(|p| (p.x - pos.x).abs() <= sight && (p.y - pos.y).abs() <= sight)
            })
            .map(|b| b.id)
            .collect();
        self.fires.log.at_hand_minutes += at_hand.len() as u64;
        for body in at_hand {
            self.fires.log.at_hand.insert((body, day));
        }
    }

    /// Closes the record of every fire with nothing left burning.
    fn close_fires(&mut self) {
        let alive: BTreeSet<u32> = self
            .fires
            .things
            .values()
            .map(|b| b.fire)
            .chain(self.fires.ground.values().map(|g| g.fire))
            .chain(self.fires.trees.iter().map(|t| t.fire))
            .collect();
        let wild: BTreeSet<u32> = self
            .fires
            .things
            .values()
            .filter(|b| !b.fed)
            .map(|b| b.fire)
            .chain(self.fires.ground.values().map(|g| g.fire))
            .chain(self.fires.trees.iter().map(|t| t.fire))
            .collect();
        let now = self.tick.0;
        for record in &mut self.fires.log.fires {
            if record.out_tick.is_none() && !alive.contains(&record.id) {
                record.out_tick = Some(now);
            }
            if record.wild_out_tick.is_none() && !wild.contains(&record.id) {
                record.wild_out_tick = Some(now);
            }
        }
        if self.fires.quiet() {
            self.fires.warmth.clear();
            self.fires.light.clear();
            self.fires.heat.clear();
        }
    }

    /// Burns the crops of the cycle on the plants standing on `pos` (and
    /// the tree's own, when `tree`): counted as taken, as a pick is, so
    /// that they come back with the next cycle's crop. With
    /// [`Burning::feeds`] (piece 3 of fire), the ripe seeds and nuts (a
    /// food that keeps seasons) fall roasted, their share of them lying on
    /// the tile (beside a tree's trunk, for a tree); the rest burns.
    fn burn_crops_at(&mut self, pos: Pos, tree: bool, fire: u32, rules: &Content) {
        let roast = rules
            .burning
            .as_ref()
            .and_then(|l| l.feeds.as_ref())
            .map_or(0, |f| f.roasted_percent.min(100));
        let chunk = pos.chunk();
        let cycle = self.time().cycle;
        let here = self.bearers_in(chunk);
        let bearers: Vec<crops::Bearer> = (0..here.len())
            .filter(|&i| here.at(i).tile() == pos)
            .filter(|&i| matches!(here.source(i), crops::Source::Plant(_)) || tree)
            .filter_map(|i| here.get(i))
            .collect();
        let mut burnt = 0_u64;
        for bearer in bearers {
            for crop in 0..self.crops.len() {
                if *self.crops[crop].on != *bearer.kind {
                    continue;
                }
                let gives = self.crops[crop].gives.clone();
                let ripe_now = self.ripe_of_crop(chunk, bearer.source, bearer.at, crop);
                let was_ripe = ripe_now.is_some();
                let (year, grams) = match ripe_now {
                    Some((year, left)) => (year, left),
                    None => (cycle, self.bears_of_crop(&bearer, crop, cycle).unwrap_or(0)),
                };
                if grams > 0 {
                    burnt += u64::from(grams);
                    self.record_pick(chunk, bearer.source, crop, year, grams);
                }
                let ripe = was_ripe && grams > 0;
                let hard = rules
                    .material(&gives)
                    .and_then(|m| m.food)
                    .is_some_and(|f| f.keeps_seasons > 0);
                let left = u32::try_from(u64::from(grams) * u64::from(roast) / 100).unwrap_or(0);
                if ripe && hard && left > 0 {
                    let at = if tree {
                        self.beside_trunk(pos, rules)
                    } else {
                        pos
                    };
                    let id = self.spawn_item(&gives, left, at);
                    self.fires.log.left_food.insert(id, fire);
                    self.record(fire).roasted_g += u64::from(left);
                }
            }
        }
        self.record(fire).food_g += burnt;
    }

    /// The open tile beside the trunk on `pos` where what falls from its
    /// crown lies: the first of the eight around one can stand on, else
    /// `pos`.
    fn beside_trunk(&self, pos: Pos, rules: &Content) -> Pos {
        let trunks = self.trunks();
        [
            (0, 1),
            (1, 0),
            (0, -1),
            (-1, 0),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ]
        .into_iter()
        .map(|(dx, dy)| Pos::new(pos.x + dx, pos.y + dy))
        .find(|p| {
            self.map
                .get(*p)
                .is_some_and(|t| rules.movement.cost(t).is_some())
                && !trunks.blocks(*p)
        })
        .unwrap_or(pos)
    }
}

/// The length of `(dx, dy)`, by the square root alone.
fn dist(dx: f64, dy: f64) -> f64 {
    (dx * dx + dy * dy).sqrt()
}

/// The middle of a tile, in metres.
fn centre(pos: Pos) -> (f64, f64) {
    (f64::from(pos.x) + 0.5, f64::from(pos.y) + 0.5)
}

/// What is left of a thing burning by `burn` at `now`, in grams: the
/// flames burn their share of it evenly, then the embers the rest.
/// The tick the fire of a carried thing reaches the hand: what is left of
/// it falls to the share the hand holds ([`Hurt::held_end_percent`]), its
/// mass falling as it burns ([`left_g`]); without that share, the end of
/// its flames (before block 2, lot L4). A thing caught along its whole
/// length ([`Burn::whole`]) has no cold end: the hand is reached as soon
/// as it holds it.
fn hand_end(burn: &Burn, law: &Burning, hurt: Hurt) -> u64 {
    if burn.whole {
        return burn.lit;
    }
    let Some(percent) = hurt.held_end_percent else {
        return burn.flames_end;
    };
    let at = u32::try_from(u64::from(burn.start_g) * u64::from(percent) / 100).unwrap_or(u32::MAX);
    // `left_g` falls with time: the first tick it is at or under `at`.
    let (mut lo, mut hi) = (burn.lit, burn.embers_end.max(burn.lit));
    if left_g(burn, law, hi) > at {
        return hi;
    }
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if left_g(burn, law, mid) <= at {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

fn left_g(burn: &Burn, law: &Burning, now: u64) -> u32 {
    let start = u64::from(burn.start_g);
    let flamed = start * u64::from(law.wood.flame_mass_percent) / 100;
    let rest = start - flamed;
    let g = if now < burn.flames_end {
        let span = (burn.flames_end - burn.lit).max(1);
        start - flamed * (now - burn.lit) / span
    } else if let Some((from, grams)) = burn.bed_from.filter(|(from, _)| now >= *from) {
        let span = (burn.embers_end - from).max(1);
        u64::from(grams) * burn.embers_end.saturating_sub(now) / span
    } else {
        let span = (burn.embers_end - burn.flames_end).max(1);
        rest * burn.embers_end.saturating_sub(now) / span
    };
    u32::try_from(g).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
