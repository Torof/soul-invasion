//! Pure world simulation for Soul Invasion.
//!
//! This crate has no I/O, no clock and no network (architecture decision D24).
//! The server feeds it intentions and asks it to advance a number of fixed
//! ticks; it returns the events that happened. Same inputs, same outputs.

// World generation is integer-only, so that a seed gives the same world on
// every machine and every build (D24): float arithmetic is linted in the
// whole crate (an error under `-D warnings`), and `clippy.toml` forbids the
// float maths functions. New code is covered by default. Code that is not
// generation (moving bodies, the time of day, content units) and the known
// exceptions of today's generator allow floats where they stand.
#![warn(clippy::float_arithmetic)]

pub mod ahead;
pub mod beasts;
pub mod brain;
pub mod burning;
pub mod campement;
pub mod changes;
pub mod content;
pub mod crops;
pub mod desire;
pub mod far;
pub mod flora;
pub mod geology;
pub mod hands;
pub mod illness;
// `gen` is a reserved keyword in the 2024 edition: the module is `r#gen`,
// its file `gen.rs`.
pub(crate) mod r#gen;
pub mod ground;
pub mod invariants;
pub mod inventory;
pub mod items;
pub mod land;
pub mod life;
pub mod lru;
pub mod map;
pub mod marsh;
pub mod memory;
pub mod names;
pub mod open_ground;
pub mod plan;
pub mod relief;
pub mod sectors;
pub mod sky;
pub mod table;
pub mod time;
pub mod trees;
pub mod water;
pub mod woods;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use map::Footing as _;

pub use content::{
    Ages, BySeason, Content, ContentError, Food, Life, Look, Material, MaterialKind, Movement,
    Needs, Sex, Spawn,
};
pub use geology::{Geology, Rock};
pub use illness::{Ailment, HearthCount, Immunity, Route, Sickness, Source, Symptom};
pub use life::Pregnancy;
pub use map::{
    CHUNK_SIZE, ChunkPos, FinePos, MM_PER_TILE, Map, MapSpec, Pos, Side, Terrain, line_clear,
};
pub use names::{Name, NameSide, Names, Sounds};
pub use open_ground::OpenGround;
pub use time::{Calendar, CalendarError, GameTime, Season, Tick};

/// Identifies a body (an inhabitant). Players and NPCs are the same kind
/// of body; only the pilot differs (D13).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct BodyId(pub u32);

/// Bodies are numbered in order of birth: a table by number finds one
/// directly (the tables by number, 8 December 2026).
impl table::Numbered for BodyId {
    fn number(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}

/// Scale of a gauge: points are kept in millionths so that a rate per
/// day divides into whole steps per tick, deterministically.
const GAUGE_SCALE: u64 = 1_000_000;

/// The top of every gauge, in points.
pub const GAUGE_MAX: u32 = 100;

/// A 0–100 gauge, kept finely (D34).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Gauge(u64);

impl Gauge {
    /// A gauge at `points` (0–100).
    pub fn at(points: u32) -> Self {
        Self(u64::from(points.min(GAUGE_MAX)) * GAUGE_SCALE)
    }

    /// Whole points, 0–100.
    pub fn points(self) -> u32 {
        u32::try_from(self.0 / GAUGE_SCALE).expect("at most 100")
    }

    /// Is it at the top?
    pub fn is_full(self) -> bool {
        self.0 >= u64::from(GAUGE_MAX) * GAUGE_SCALE
    }

    /// Is it at the bottom?
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn raise(&mut self, by: u64) {
        self.0 = (self.0 + by).min(u64::from(GAUGE_MAX) * GAUGE_SCALE);
    }

    fn lower(&mut self, by: u64) {
        self.0 = self.0.saturating_sub(by);
    }

    /// Sets it finely, in millionths of a point, at most full.
    fn set_fine(&mut self, fine: u64) {
        self.0 = fine.min(u64::from(GAUGE_MAX) * GAUGE_SCALE);
    }
}

/// A part of a body that can be wounded (D33, D34).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Limb {
    /// The head.
    Head,
    /// The torso.
    Torso,
    /// The left arm.
    LeftArm,
    /// The right arm.
    RightArm,
    /// The left leg.
    LeftLeg,
    /// The right leg.
    RightLeg,
}

/// How bad a wound is.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Hampers a little, heals in days.
    Light,
    /// Hampers a lot, heals in weeks, may bleed.
    Grave,
    /// Kills.
    Mortal,
}

/// A wound on a limb (D33, D34): dealt by a burn (lot D1, 13 December
/// 2026); by combat later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Wound {
    /// Where.
    pub limb: Limb,
    /// How bad.
    pub severity: Severity,
    /// Still bleeding?
    pub bleeding: bool,
    /// Its pain at the peak, 0 to 100 (lot D1).
    #[serde(default)]
    pub peak: u8,
    /// Its pain now, 0 to 100: the peak, halving as it heals.
    #[serde(default)]
    pub pain: u8,
    /// The journée it came.
    #[serde(default)]
    pub day: u32,
    /// The journées it takes to heal.
    #[serde(default)]
    pub heal_days: u16,
    /// The vitality points its burn took, its contact's minutes summed:
    /// its depth (the heat × the time).
    #[serde(default)]
    pub burnt: u16,
    /// The tick of its burn's last minute of contact.
    #[serde(default)]
    pub touched: u64,
}

impl Wound {
    /// Its pain `days` journées after it came, by `pain`'s law: the peak
    /// halving `halvings` times over its healing, straight between two
    /// halvings; `None` once healed.
    #[must_use]
    pub fn pain_after(&self, pain: &content::Pain, days: u32) -> Option<u8> {
        let heal = u32::from(self.heal_days).max(1);
        if days >= heal {
            return None;
        }
        let quarters = u64::from(days) * u64::from(pain.halvings);
        let (k, rest) = (quarters / u64::from(heal), quarters % u64::from(heal));
        let halved = (u64::from(self.peak) * 1000) >> k.min(63);
        // Straight from one halving to the next: half of it gone by the
        // next.
        let now = halved - halved * rest / (2 * u64::from(heal));
        Some(u8::try_from(now.div_ceil(1000)).unwrap_or(u8::MAX))
    }
}

/// What killed a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Death {
    /// Vitality drained by hunger.
    Starved,
    /// Vitality drained by cold.
    Froze,
    /// Vitality drained by thirst.
    Dehydrated,
    /// A mother, giving birth (lot 3 C, D49).
    Childbirth,
    /// The background death of a body under the content's old age (D49).
    Illness,
    /// The background death of an old body (D49).
    OldAge,
    /// Vitality burnt away: a body that stood in a fire or held what
    /// burnt (the burn, D62 amended 2 December 2026).
    Burnt,
    /// Killed by a beast, asleep out of its camp at night (5 December
    /// 2026, [`beasts`]): the placeholder of the real animals.
    Beast,
}

/// The one hunger a body feels (lot 1a, 21 December 2026; D61): what
/// its head knows of its food, and all it knows of it. The body makes it
/// of its own signals, as a real body mixes an empty gut, its blood sugar
/// and the fat signal (leptin; Ahima et al. 1996): two strengths of one
/// feeling, both in thousandths of a point (0 to 100,000), both still
/// once it has eaten all it can hold today (it feels full: satiety
/// stills hunger whatever its fat, Gibbs et al. 1973, Cummings et al.
/// 2001). Two parts, not one level: one level priced as one pain (the
/// shape of thirst) waits for the self-model and the weighing (lots 2
/// and 3), as it would change the price of every food.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FeltHunger {
    /// Its appetite, the room it has to eat (its hunger gauge,
    /// [`Condition::room_j`]): what bounds a meal and what eating what is
    /// at hand reads (felt hunger, 23 December 2026).
    pub appetite: u64,
    /// The pressing hunger, the need to seek food
    /// ([`Condition::hunger_felt`]); none asleep.
    pub day: u64,
    /// Its fat spent as felt ([`Condition::exhaustion_felt`]).
    pub fat: u64,
}

impl FeltHunger {
    /// Whether it feels any hunger at all.
    #[must_use]
    pub fn felt(self) -> bool {
        self.appetite > 0 || self.day > 0 || self.fat > 0
    }
}

/// The state of a body: what hurts and what kills (D34).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Condition {
    /// Life left; zero is death.
    pub vitality: Gauge,
    /// Need for food: the appetite, what is missing from the fat reserve
    /// as its stomach's room lets it feel (lot 3; lot 1b), a point for
    /// [`content::Needs::kj_per_hunger_point`].
    pub hunger: Gauge,
    /// Need for water (D34, amended 13 November 2026).
    pub thirst: Gauge,
    /// Lack of warmth.
    pub cold: Gauge,
    /// Need for sleep; full, the body collapses asleep.
    pub fatigue: Gauge,
    /// Short fatigue from effort (D61, amended 1 December 2026): the
    /// breath and the muscles of the moment, quick to rise with effort and
    /// quick to fall at rest ([`content::Tiredness`]). Absent from a
    /// snapshot when rested.
    #[serde(default = "rested", skip_serializing_if = "is_rested")]
    pub tiredness: Gauge,
    /// Deep fatigue from effort (D61, amended 1 December 2026): the day's
    /// wear, slow to rise and slow to fall, mostly asleep. Absent from a
    /// snapshot when rested.
    #[serde(default = "rested", skip_serializing_if = "is_rested")]
    pub weariness: Gauge,
    /// What it ate and its gut has not yet passed on, in joules (D61,
    /// amended 1 December 2026: its last meal kept; the gut empties by
    /// what it holds, [`Condition::gut_passes_j`]). Food in it makes its
    /// store of sugar again fast; its energy reaches the body only as the
    /// gut passes it on (lot 1d). Absent from a snapshot when empty.
    #[serde(default, skip_serializing_if = "is_zero_ticks")]
    pub gut_j: u64,
    /// The same meal's weight, in grams (lot 1b, 22 December 2026): what
    /// fills its stomach, which holds [`Condition::stomach_g`] and passes
    /// its grams on with its joules. Absent from a snapshot when empty.
    #[serde(default, skip_serializing_if = "is_zero_ticks")]
    pub gut_g: u64,
    /// What its small intestine holds of the meals its stomach passed on
    /// and it has not yet absorbed, in joules (lot 1d, last round, 22
    /// December 2026): the gut's signal of satiety (CCK, GLP-1, PYY; the
    /// energy-flow model, Toates and Booth 1974), filled as the stomach
    /// passes, absorbed with the time [`INTESTINE_TAU_MINUTES`]. A signal
    /// only: the energy enters the body as the stomach passes it, as
    /// before (a simplification, named). Absent from a snapshot when
    /// empty.
    #[serde(default, skip_serializing_if = "is_zero_ticks")]
    pub intestine_j: u64,
    /// What its walk burnt this tick, in joules, for its thirst (D61,
    /// amended 1 December 2026). Never stored.
    #[serde(skip)]
    pub walked_j: u64,
    /// Asleep right now?
    pub asleep: bool,
    /// Wounds by limb.
    pub wounds: Vec<Wound>,
    /// Pain, 0 to 100 (lot D1, 13 December 2026): the strongest of its
    /// wounds now. Absent from a snapshot when none.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub pain: u8,
    /// What is missing from the fat reserve, in joules: 0 full, the
    /// content's whole reserve spent (lot 3).
    #[serde(default)]
    pub deficit_j: u64,
    /// What its last reserve has lost, in joules (model B, 23 December
    /// 2026): its muscle and its fat under the healthy floor, spent once
    /// `deficit_j` is whole; whole itself
    /// ([`Condition::last_reserve_j`]), it dies. Absent from a snapshot
    /// when none.
    #[serde(default, skip_serializing_if = "is_zero_ticks")]
    pub wasted_j: u64,
    /// What its liver's store of sugar lacks, in joules: 0 full, the
    /// content's `liver_kj` to its size empty (lot S2, 16 December 2026).
    /// Absent from a snapshot when full: an older snapshot loads fed.
    #[serde(default, skip_serializing_if = "is_zero_ticks")]
    pub sugar_lack_j: u64,
    /// Its ketosis, in millionths (lot S2): it rises with what it burns
    /// while its liver is empty and stills the day's hunger. Absent from a
    /// snapshot when none.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub ketosis: u32,
    /// Its size against a grown man, in thousandths, from its age and sex
    /// (lot 3 B): its need and what it carries; its reserve is
    /// `reserve_ppm`. Derived each tick,
    /// never stored.
    #[serde(skip, default = "permille_1000")]
    pub size_permille: u32,
    /// Its fat reserve against the real grown man's (`reserve_kj`), in
    /// millionths: its age and sex, a woman holding more than her size
    /// (D47, amended 25 November 2026), on the clock of the fat's own time
    /// (lot 1d, [`content::Needs::reserve_scale_ppm`]). Derived each tick,
    /// never stored.
    #[serde(skip, default = "ppm_1000000")]
    pub reserve_ppm: u32,
    /// What it burns against a grown man, in thousandths: its size, more
    /// for a nursing woman. Derived, never stored.
    #[serde(skip, default = "permille_1000")]
    pub burn_permille: u32,
    /// What the body clock's hour makes of its hunger felt, in thousandths
    /// ([`content::HungerClock::permille`]). Derived each tick, never
    /// stored.
    #[serde(skip, default = "permille_1000")]
    pub clock_permille: u32,
    /// Its pace from its age, and from the infant it carries (D56), in
    /// percent. Derived, never stored.
    #[serde(skip, default = "percent_100")]
    pub age_pace_percent: u32,
    /// The episode of illness it is in, if any (D49, amended 26 November
    /// 2026): slower while it lasts. Absent from a snapshot when healthy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sick: Option<Sickness>,
    /// Until when, healed, it cannot fall ill of each ailment again.
    /// Absent from a snapshot when never healed.
    #[serde(default, skip_serializing_if = "Immunity::is_none")]
    pub immune: Immunity,
}

fn ppm_1000000() -> u32 {
    1_000_000
}

/// The fat reserve of a body `age_milli` thousandths of a year old, of
/// `sex`, in millionths of the real grown man's: its age and sex
/// ([`content::Ages::reserve_permille`]) on the clock of the fat's own
/// time on a world of `calendar` ([`content::Needs::reserve_scale_ppm`],
/// lot 1d).
fn reserve_ppm(needs: &content::Needs, calendar: &Calendar, age_milli: u64, sex: Sex) -> u32 {
    let size = u64::from(needs.ages.reserve_permille(age_milli, sex));
    u32::try_from(size * needs.reserve_scale_ppm(calendar) / 1000).unwrap_or(u32::MAX)
}

fn permille_1000() -> u32 {
    1000
}

/// What a body does this tick, for its tiredness (D61): whether it
/// toils (walks, gathers or works with its hands), whether it walks, and
/// what it does, as the tiredness's law reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Toil {
    toiling: bool,
    walking: bool,
    gathering: bool,
    exertion: content::Exertion,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_zero_ticks(value: &u64) -> bool {
    *value == 0
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_zero_u32(value: &u32) -> bool {
    *value == 0
}

/// A body's effort since the day began (D61; [`World::effort_today`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Effort {
    /// Its ticks of toil awake.
    pub ticks: u32,
    /// The fatigue it felt over them, summed, in points.
    pub felt: u64,
    /// Of them, the ticks it walked.
    pub walking: u32,
    /// Of those, the ticks it walked slowed by its tiredness.
    pub slowed: u32,
    /// Its pace over the ticks it walked, in per cent, summed.
    pub walk_pace: u64,
    /// The ticks it gathered.
    pub gathering: u32,
    /// Its rate over the ticks it gathered, in per cent, summed.
    pub gather_pace: u64,
    /// The grams it gathered.
    pub gathered_g: u64,
    /// What it burnt, in joules, every tick of the day.
    pub burnt_j: u64,
    /// Of it, what its walk burnt.
    pub walked_j: u64,
    /// The ticks it worked with its hands.
    pub hands: u32,
    /// The ticks it was awake and did not toil.
    pub idle: u32,
    /// Its thirst's rise over the ticks it toiled, and over those it was
    /// awake and idle, in millionths of a point.
    pub thirst: (u64, u64),
}

/// Each body's effort since the day began, by body in id order (lesson
/// 5): read in the bodies' own order each tick, where a tree was searched
/// twice for every body.
#[derive(Debug, Clone, Default)]
struct Efforts(Vec<(BodyId, Effort)>);

impl Efforts {
    fn clear(&mut self) {
        self.0.clear();
    }

    fn get(&self, id: BodyId) -> Option<&Effort> {
        let at = self.0.binary_search_by_key(&id, |(b, _)| *b).ok()?;
        Some(&self.0[at].1)
    }

    /// The effort of `id`, a new one if it has none yet.
    fn entry(&mut self, id: BodyId) -> &mut Effort {
        let mut cursor = 0;
        self.at(&mut cursor, id)
    }

    /// [`Efforts::entry`] searched from `cursor` on, for bodies read in
    /// id order: the cursor is left on the body's place.
    fn at(&mut self, cursor: &mut usize, id: BodyId) -> &mut Effort {
        let from = (*cursor).min(self.0.len());
        // The next body's place is most often where the cursor stands
        // or the one after it.
        let at = if self.0.get(from).is_some_and(|(b, _)| *b == id) {
            from
        } else if self.0.get(from + 1).is_some_and(|(b, _)| *b == id) {
            from + 1
        } else {
            from + match self.0[from..].binary_search_by_key(&id, |(b, _)| *b) {
                Ok(i) => i,
                Err(i) => {
                    self.0.insert(from + i, (id, Effort::default()));
                    i
                }
            }
        };
        *cursor = at;
        &mut self.0[at].1
    }
}

fn rested() -> Gauge {
    Gauge::at(0)
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_rested(gauge: &Gauge) -> bool {
    gauge.is_empty()
}

fn percent_100() -> u32 {
    100
}

/// The leptin's half-saturation on its way to the brain, in millionths of
/// a full reserve's fat (lot 1d, last round, 22 December 2026): 0.435. The
/// brain receives the leptin through a carrier that saturates: in the obese,
/// the blood's leptin is 318 % higher than in the lean and the brain's fluid
/// only 30 % higher (Caro et al. 1996, Lancet). A gain f × (1 + K) / (f + K)
/// that is 1 at the lean's fat and 1.30 at 4.18 times it gives K = 0.435.
/// Réglé: the lean group stands for a full reserve.
pub const LEPTIN_HALF_PPM: u64 = 435_000;

/// The time the small intestine takes to absorb what the stomach passed
/// on, in minutes (lot 1d, last round, 22 December 2026): its content
/// falls by e each 90 minutes. Réglé, within the tail of the gut's
/// hormones: PYY rises in 30 to 90 minutes and stays high up to 6 hours
/// after a meal (Adrian et al. 1985); the hunger curve barely moves for a
/// time of 1 to 3 hours.
pub const INTESTINE_TAU_MINUTES: u64 = 90;

/// The stomach's share of a meal's satiety, in thousandths; the small
/// intestine's is the rest (lot 1d, last round): 0.8 and 0.2. Réglé, read
/// off the measured curve: 0.2 is the hunger left at the end of a meal
/// that filled the stomach, before the intestine answers (Flint et al.
/// 2000's protocol; the meal asked again 4 to 7 hours after a large one,
/// Callahan et al. 2004, Cummings et al. 2004). The stomach's satiety holds
/// by its volume, the intestine's by its nutrients (Powley and Phillips
/// 2004).
pub const STOMACH_SATIETY_PERMILLE: u64 = 800;

/// The gain a full stomach's satiety has at `fat_ppm`, the share of its
/// reserve's fat left in millionths, in millionths (lot 1d, last round):
/// the leptin as the brain sees it, f × (1 + K) / (f + K)
/// ([`LEPTIN_HALF_PPM`]). Whole at a full reserve; 0.77 at half, 0.55 at
/// 27 %, 0.27 at a tenth. Simplifications, named: the gut's hormones'
/// delay (15 to 60 minutes) is not kept, nor the fall of the leptin in a
/// fast beyond the fat lost (Boden et al. 1996).
#[must_use]
pub fn satiety_gain_ppm(fat_ppm: u64) -> u64 {
    let f = fat_ppm.min(1_000_000);
    (f * (1_000_000 + LEPTIN_HALF_PPM) / (f + LEPTIN_HALF_PPM)).min(1_000_000)
}

impl Condition {
    /// A tick of effort or rest (D61): `toil` is what it does
    /// ([`Body::toil`]), its tiredness spent by the content's law
    /// ([`content::Tiredness::spend`]). A tick of toil awake gives the
    /// fatigue it felt, to be counted in its day. `per_day`: the ticks of
    /// a day.
    fn tire(&mut self, needs: &content::Needs, toil: Toil, per_day: u64) -> Option<u32> {
        if let Some(tiredness) = &needs.tiredness {
            let exertion = if self.asleep {
                content::Exertion::Rest {
                    asleep: true,
                    fed: needs.fed(self.gut_j),
                }
            } else {
                toil.exertion
            };
            // The walk tires by the metre it walks (`walked`), not here.
            if !matches!(exertion, content::Exertion::Walk { .. }) {
                let before = self.spent();
                let mut spent = before;
                tiredness.spend(needs, &mut spent, exertion, 1, per_day);
                self.set_spent(needs, before, spent);
            }
        }
        (toil.toiling && !self.asleep).then(|| {
            needs
                .worth
                .felt(self.fatigue.points(), self.deep_points(needs))
        })
    }

    /// Its two fatigues set from `before` to `after`: a rise faster by the
    /// content's `sick_tire_percent` while sick (D68, amended 3 December
    /// 2026: a sick body has little strength), a fall as it comes.
    fn set_spent(&mut self, needs: &content::Needs, before: content::Spent, after: content::Spent) {
        let percent = match (self.showing(), &needs.illness) {
            (Some(_), Some(illness)) => u64::from(illness.sick_tire_percent),
            _ => 100,
        };
        let max = 100 * content::SPENT_POINT;
        let faster = |from: u64, to: u64| {
            if to > from {
                (from + (to - from) * percent / 100).min(max)
            } else {
                to
            }
        };
        self.tiredness = Gauge(faster(before.short, after.short));
        self.weariness = Gauge(faster(before.deep, after.deep));
    }

    /// The ailment whose signs it shows, if any (D68).
    #[must_use]
    pub fn showing(&self) -> Option<Ailment> {
        self.sick.filter(|s| s.showing).map(|s| s.ailment)
    }

    /// Its two fatigues from effort, as the tiredness's law reads them
    /// (D61).
    #[must_use]
    pub fn spent(&self) -> content::Spent {
        content::Spent {
            short: self.tiredness.0,
            deep: self.weariness.0,
        }
    }

    /// Its two fatigues from effort as its body feels them and works by
    /// them (D61; lot 1d, last round, 22 December 2026): the deep fatigue
    /// is one store of sugar, the muscles' and the liver's (the content's
    /// `store_kj` holds both, Bergström and Hultman 1967), so what its
    /// liver lacks ([`Condition::sugar_lack_j`], its share of the store,
    /// `liver_kj` of `store_kj`) is deep fatigue too: the brain empties it
    /// fasting and the gut refills it. A body fasted a day is some 1.6 %
    /// slower and a little weary; a meal gives it back as the gut passes
    /// it. The muscles' part ([`Condition::spent`]) is spent by effort and
    /// refilled at rest, as before.
    #[must_use]
    pub fn felt_spent(&self, needs: &content::Needs) -> content::Spent {
        let mut spent = self.spent();
        let liver = self.liver_j(needs);
        if let Some(t) = &needs.tiredness
            && liver > 0
            && t.store_kj > 0
        {
            let lack = u128::from(self.sugar_lack_j.min(liver))
                * u128::from(needs.liver_kj)
                * u128::from(100 * content::SPENT_POINT)
                / (u128::from(liver) * u128::from(t.store_kj));
            spent.deep = (spent.deep + u64::try_from(lack).unwrap_or(u64::MAX))
                .min(100 * content::SPENT_POINT);
        }
        spent
    }

    /// Its deep fatigue felt, in whole points ([`Condition::felt_spent`]).
    #[must_use]
    pub fn deep_points(&self, needs: &content::Needs) -> u32 {
        u32::try_from(self.felt_spent(needs).deep / content::SPENT_POINT).unwrap_or(100)
    }

    /// A healthy, fed, warm, rested body.
    pub fn healthy() -> Self {
        Self {
            vitality: Gauge::at(GAUGE_MAX),
            hunger: Gauge::at(0),
            thirst: Gauge::at(0),
            cold: Gauge::at(0),
            fatigue: Gauge::at(0),
            tiredness: Gauge::at(0),
            weariness: Gauge::at(0),
            gut_j: 0,
            gut_g: 0,
            intestine_j: 0,
            walked_j: 0,
            asleep: false,
            wounds: Vec::new(),
            pain: 0,
            deficit_j: 0,
            wasted_j: 0,
            sugar_lack_j: 0,
            ketosis: 0,
            size_permille: 1000,
            reserve_ppm: 1_000_000,
            burn_permille: 1000,
            clock_permille: 1000,
            age_pace_percent: 100,
            sick: None,
            immune: Immunity::default(),
        }
    }

    /// What is left of the fat reserve, in joules.
    #[must_use]
    pub fn reserve_left_j(&self, needs: &content::Needs) -> u64 {
        self.reserve_j(needs).saturating_sub(self.deficit_j)
    }

    /// Its whole reserve, in joules: the content's for a grown man, to its
    /// age and sex, on the clock of the fat's own time (lot 1d).
    #[must_use]
    pub fn reserve_j(&self, needs: &content::Needs) -> u64 {
        needs.reserve_j() * u64::from(self.reserve_ppm) / 1_000_000
    }

    /// Its last reserve, whole, in joules (model B, 23 December 2026):
    /// the content's for a grown man, its muscle to its size and its last
    /// fat to its own ([`content::Needs::last_reserve_j`]).
    #[must_use]
    pub fn last_reserve_j(&self, needs: &content::Needs) -> u64 {
        needs.last_reserve_j(self.size_permille, self.reserve_ppm)
    }

    /// All its body lacks, in joules: of its fat and of its last reserve.
    #[must_use]
    pub fn lack_j(&self) -> u64 {
        self.deficit_j + self.wasted_j
    }

    /// Whether nothing is left of it to burn: its fat and its last reserve
    /// spent (model B). It dies of hunger.
    #[must_use]
    pub fn is_spent(&self, needs: &content::Needs) -> bool {
        self.deficit_j >= self.reserve_j(needs) && self.wasted_j >= self.last_reserve_j(needs)
    }

    /// It burnt `j` joules: out of its fat, then out of its last reserve.
    fn spend(&mut self, needs: &content::Needs, j: u64) {
        let fat = self.reserve_j(needs);
        let lack = self.deficit_j + j;
        self.deficit_j = lack.min(fat);
        self.wasted_j = (self.wasted_j + lack.saturating_sub(fat)).min(self.last_reserve_j(needs));
    }

    /// `j` joules enter its body: its last reserve is rebuilt first, then
    /// its fat (a simplification, named: in life the fat returns before
    /// the muscle, Keys et al. 1950; here its stages stay one road).
    fn refill(&mut self, j: u64) {
        let last = j.min(self.wasted_j);
        self.wasted_j -= last;
        self.deficit_j = self.deficit_j.saturating_sub(j - last);
    }

    /// What it burns a day, in joules.
    #[must_use]
    pub fn need_j_per_day(&self, needs: &content::Needs) -> u64 {
        needs.need_j_per_day() * u64::from(self.burn_permille) / 1000
    }

    /// It walked a stretch whose length squared is `mm_squared`
    /// (millimetres), carrying `load_permille` of its capacity: the walk's
    /// cost, `walk_j_per_m` for a grown body, less for a smaller one, more
    /// loaded (`walk_load_percent`), adds to what it lacks, on top of what
    /// it burns at rest (D50, amended 24 November 2026; D61, amended 1
    /// December 2026).
    pub fn walked(&mut self, mm_squared: u64, load_permille: u32, needs: &content::Needs) {
        self.walked_on(mm_squared, load_permille, 1000, needs);
    }

    /// [`Condition::walked`] on a slope whose walk costs `effort_permille`
    /// of the flat's a metre (M2 of « apprendre », lot 2: Minetti et al.
    /// 2002, [`slope_effort_permille`]): its energy and its tiredness.
    pub fn walked_on(
        &mut self,
        mm_squared: u64,
        load_permille: u32,
        effort_permille: u32,
        needs: &content::Needs,
    ) {
        let mm = mm_squared.isqrt() * u64::from(effort_permille) / 1000;
        let size = u64::from(self.size_permille.min(1000));
        let load =
            100_000 + u64::from(needs.walk_load_percent) * u64::from(load_permille.min(1000));
        let j = u64::from(needs.walk_j_per_m) * mm * size / 1_000_000 * load / 100_000;
        self.walked_j += j;
        // Its tiredness by the kilometre (D61, amended 1 December 2026).
        if let Some(tiredness) = &needs.tiredness {
            let before = self.spent();
            let mut spent = before;
            tiredness.walk(needs, &mut spent, mm, load_permille);
            self.set_spent(needs, before, spent);
        }
        self.spend(needs, j);
    }

    /// What it burns a day at `exertion`, the walk aside (it burns by the
    /// metre, [`Condition::walked`]), in joules: its resting share of its
    /// need, and gathering or work with the hands by the hour, by its size
    /// (D61, amended 1 December 2026). A thinning body rests cheaper
    /// (model B, 23 December 2026): its resting share falls with the fat
    /// it spent ([`content::Needs::thrift_ppm`]; Keys et al. 1950).
    #[must_use]
    pub fn burn_j_per_day(&self, needs: &content::Needs, exertion: content::Exertion) -> u64 {
        let need = self.need_j_per_day(needs);
        // The fever (D68, amended 3 December 2026): a share of its day's
        // need more, whatever it does.
        let fever = match (self.showing(), &needs.illness) {
            (Some(_), Some(illness)) => need * u64::from(illness.fever_percent) / 100,
            _ => 0,
        };
        let reserve = self.reserve_j(needs).max(1);
        let spent = u128::from(self.deficit_j.min(reserve)) * 1_000_000 / u128::from(reserve);
        let thrift = needs.thrift_ppm(u64::try_from(spent).unwrap_or(1_000_000));
        let rest = need * u64::from(needs.rest_burn_percent) / 100;
        let rest = rest - rest * thrift / 1_000_000 + fever;
        let kj_per_hour = match exertion {
            content::Exertion::Gather => needs.gather_kj_per_hour,
            content::Exertion::Hands => needs.hands_kj_per_hour,
            content::Exertion::Walk { .. } | content::Exertion::Rest { .. } => 0,
        };
        rest + u64::from(kj_per_hour) * 24_000 * u64::from(self.size_permille.min(1000)) / 1000
    }

    /// The gap between its weight and the weight it should have, in
    /// millionths of the latter (a law of the body, 23 December 2026):
    /// what it spent of its fat and of its last reserve, in kilos, over
    /// the full weight of a body of `age_milli` and `sex`
    /// ([`content::Needs::weight_lost_ppm`]). Derived, never stored.
    #[must_use]
    pub fn weight_lost_ppm(&self, needs: &content::Needs, age_milli: u64, sex: Sex) -> u64 {
        let share = |spent: u64, whole: u64| {
            u64::try_from(u128::from(spent.min(whole)) * 1_000_000 / u128::from(whole.max(1)))
                .unwrap_or(1_000_000)
        };
        let spent = (
            share(self.deficit_j, self.reserve_j(needs)),
            share(self.wasted_j, self.last_reserve_j(needs)),
        );
        needs.weight_lost_ppm(spent, age_milli, sex)
    }

    /// Thin: under the content's share of its reserve.
    #[must_use]
    pub fn is_thin(&self, needs: &content::Needs) -> bool {
        self.reserve_left_j(needs) * 100 < self.reserve_j(needs) * u64::from(needs.thin_percent)
    }

    /// Weak: under a smaller share; it walks and works slower.
    #[must_use]
    pub fn is_weak(&self, needs: &content::Needs) -> bool {
        self.reserve_left_j(needs) * 100 < self.reserve_j(needs) * u64::from(needs.weak_percent)
    }

    /// Its pace, walking and working, in percent of a grown body's: slower
    /// weak or tired (the slower of the two), slower young or old. A sick
    /// body is slower by its fatigue and weakness alone (D68, amended 3
    /// December 2026).
    #[must_use]
    pub fn pace_percent(&self, needs: &content::Needs) -> u32 {
        self.pace_at(needs, self.felt_spent(needs))
    }

    /// A burn of `points` of vitality on one of `limbs` (lot D1, 13
    /// December 2026), at tick `now`, a minute being `minute` ticks: a
    /// contact going on (a wound of those limbs burnt the minute before)
    /// deepens that wound, else a new one on the first limb, in place of
    /// the one that hurts least when it keeps `pain.wounds_max`. Its depth
    /// is what its contact took (the heat × the time): its pain at the
    /// peak and its healing. The gauge is then the strongest wound. The
    /// wound's pain and its depth (1 the shallowest), or `None` under the
    /// shallowest.
    pub(crate) fn burn(
        &mut self,
        law: &content::Pain,
        limbs: &[Limb],
        points: u32,
        (now, minute, today): (u64, u64, u32),
    ) -> Option<(u8, u8)> {
        let first = *limbs.first()?;
        let going = self
            .wounds
            .iter()
            .position(|w| w.burnt > 0 && limbs.contains(&w.limb) && w.touched + minute >= now);
        let at = going.unwrap_or_else(|| {
            let fresh = Wound {
                limb: first,
                severity: Severity::Light,
                bleeding: false,
                peak: 0,
                pain: 0,
                day: today,
                heal_days: 0,
                burnt: 0,
                touched: now,
            };
            let most = usize::try_from(law.wounds_max).unwrap_or(usize::MAX).max(1);
            if self.wounds.len() < most {
                self.wounds.push(fresh);
                self.wounds.len() - 1
            } else {
                let least = (0..self.wounds.len())
                    .min_by_key(|&i| (self.wounds[i].pain, i))
                    .unwrap_or(0);
                self.wounds[least] = fresh;
                least
            }
        });
        let w = &mut self.wounds[at];
        w.burnt = w
            .burnt
            .saturating_add(u16::try_from(points).unwrap_or(u16::MAX));
        w.touched = now;
        let found = law.burn_depth(u32::from(w.burnt));
        let out = found.map(|(index, depth)| {
            w.peak = u8::try_from(depth.peak.min(100)).unwrap_or(100);
            w.pain = w.peak;
            w.heal_days = u16::try_from(depth.heal_days).unwrap_or(u16::MAX);
            w.severity = if index + 1 == law.burns.len() {
                Severity::Grave
            } else {
                Severity::Light
            };
            (w.peak, u8::try_from(index + 1).unwrap_or(u8::MAX))
        });
        if found.is_none() && going.is_none() {
            self.wounds.remove(at);
        }
        self.pain = self.wounds.iter().map(|w| w.pain).max().unwrap_or(0);
        out
    }

    /// Its walk's pace, in percent of a grown body's: its pace
    /// ([`Condition::pace_percent`]) slowed by the pain of its legs
    /// ([`Condition::limp_percent`]).
    #[must_use]
    pub fn walk_pace_percent(&self, needs: &content::Needs) -> u32 {
        self.pace_percent(needs) * self.limp_percent(needs) / 100
    }

    /// What the pain of its legs leaves of its walk, in percent (lot D1,
    /// 13 December 2026): a leg in full pain walks at the content's
    /// `pain.limp_pace_percent`, less pain less slowly; 100 without pain
    /// or without the content's `pain`.
    #[must_use]
    pub fn limp_percent(&self, needs: &content::Needs) -> u32 {
        let Some(law) = &needs.pain else {
            return 100;
        };
        let leg = self
            .wounds
            .iter()
            .filter(|w| matches!(w.limb, Limb::LeftLeg | Limb::RightLeg))
            .map(|w| u32::from(w.pain).min(100))
            .max()
            .unwrap_or(0);
        100 - (100 - law.limp_pace_percent.min(100)) * leg / 100
    }

    /// Its pace as [`Condition::pace_percent`], were its fatigues from
    /// effort `spent` (D61): rested at `Spent::default()`; the slowest of
    /// weak, tired and dried ([`Condition::dry_pace_percent`]).
    #[must_use]
    pub fn pace_at(&self, needs: &content::Needs, spent: content::Spent) -> u32 {
        let weak = self.fat_pace_percent(needs);
        let tired = needs.tiredness.as_ref().map_or(100, |t| t.percent(spent));
        weak.min(tired).min(self.dry_pace_percent(needs)) * self.age_pace_percent / 100
    }

    /// What the fat it spent leaves of its pace, in percent (lot S2, 16
    /// December 2026): whole at a full reserve, then a straight line
    /// through the content's point of weakness (`weak_pace_percent` with
    /// `weak_percent` of its reserve left: 70 % at a fifth) down to its
    /// reserve spent (62.5 % with those). The straight line is réglé
    /// (Keys et al. 1950: strength falls as the body wastes). Before, a
    /// step: whole, then 70 % at once under a fifth.
    #[must_use]
    pub fn fat_pace_percent(&self, needs: &content::Needs) -> u32 {
        let reserve = self.reserve_j(needs).max(1);
        // Its reserve left, in thousandths; whole above thin.
        let left = self.reserve_left_j(needs) * 1000 / reserve;
        let thin = u64::from(needs.thin_percent.min(100)) * 10;
        if left >= thin {
            return 100;
        }
        let span = thin
            .saturating_sub(u64::from(needs.weak_percent) * 10)
            .max(1);
        let fall = u64::from(100 - needs.weak_pace_percent.min(100));
        let lost = fall * (thin - left) / span;
        100 - u32::try_from(lost.min(100)).unwrap_or(100)
    }

    /// Its liver's store of sugar, full, in joules: the content's
    /// `liver_kj` to its size (lot S2).
    #[must_use]
    pub fn liver_j(&self, needs: &content::Needs) -> u64 {
        u64::from(needs.liver_kj) * u64::from(self.size_permille.min(1000))
    }

    /// The pressing hunger as its body signals it, in thousandths of a
    /// point (0 to 100,000; felt hunger, 23 December 2026): the need to
    /// seek food, apart from its appetite (its hunger gauge,
    /// [`Condition::room_j`], which bounds a meal). It follows what its
    /// liver's store of sugar lacks beyond what the food in its gut will
    /// give back (food eaten stills it at once, Cummings et al. 2001), so
    /// nothing presses while a meal passes; then the liver empties on its
    /// measured curve ([`content::Needs::liver_empties`], Rothman et al.
    /// 1991): about a third after a night, two thirds on the first evening
    /// without food, whole on the second day. The body clock moves it
    /// ([`content::Needs::hunger_clock`], Scheer et al. 2013); its ketosis
    /// dulls it (Cahill 2006; hunger is still high at 48 hours and falls
    /// from the second to the fifth day, Solianik et al. 2016, Johnstone
    /// 2007) toward its ordinary level before a meal, never to nothing
    /// ([`content::Needs::hunger_dulled_floor_percent`]), and its thirst
    /// felt cuts it (Adolph 1947), each in proportion.
    ///
    /// **A stand-in, named (réglé):** that the feeling follows the liver's
    /// sugar is not measured (one measure against, Stubbs et al. 1993; one
    /// weak for, Pannacciulli et al. 2007). What is measured is the
    /// result, a hunger that hardens over one to two days; the liver is
    /// the one slow store the body already keeps, and its times fall
    /// close. Before, the gauge itself (an appetite: at its top an hour
    /// after the stomach empties, every night and every morning). Without
    /// a liver in the content, the gauge as before.
    #[must_use]
    pub fn hunger_felt(&self, needs: &content::Needs) -> u64 {
        let whole = self.liver_j(needs);
        let level = if whole == 0 {
            self.hunger.0 / (GAUGE_SCALE / 1000)
        } else {
            let lack = self.sugar_lack_j.saturating_sub(self.gut_j).min(whole);
            100_000 * lack / whole * u64::from(self.clock_permille) / 1000
        };
        let ketosis = 1_000_000 - needs.dulled_ppm(self.ketosis);
        let thirst = 100_000 - self.thirst_felt(needs).min(100_000);
        level.min(100_000) * ketosis / 1_000_000 * thirst / 100_000
    }

    /// A test's hungry body: its liver lacking `points` hundredths of a
    /// grown body's store to its size, so that its pressing hunger stands
    /// where the test sets its appetite (felt hunger, 23 December 2026:
    /// before, the gauge was both).
    #[cfg(test)]
    pub(crate) fn press_at(&mut self, points: u32) {
        self.sugar_lack_j = 16 * u64::from(self.size_permille.min(1000)) * u64::from(points);
    }

    /// Its liver's signal, in millionths: the share of its store that
    /// neither its liver nor the food in its gut fills, before the body
    /// clock, its ketosis and its thirst ([`Condition::hunger_felt`]):
    /// what its head learns the course of.
    #[must_use]
    pub fn liver_signal_ppm(&self, needs: &content::Needs) -> u64 {
        let whole = self.liver_j(needs).max(1);
        self.sugar_lack_j.saturating_sub(self.gut_j).min(whole) * 1_000_000 / whole
    }

    /// Its pressing hunger in whole points ([`Condition::hunger_felt`]):
    /// what the sleep law and the head's glance read; none once it is
    /// [`sated`](Self::sated), as [`Condition::felt_hunger`].
    #[must_use]
    pub fn pressing_points(&self, needs: &content::Needs) -> u32 {
        if self.sated() {
            return 0;
        }
        u32::try_from(self.hunger_felt(needs) / 1000).unwrap_or(100)
    }

    /// A tick passes for its liver (lot S2, 16 December 2026; felt hunger,
    /// 23 December 2026): it gives its sugar on its measured curve
    /// ([`content::Needs::liver_draw_ppm_per_day`], to what the body
    /// burns), the remainders carried over the day as its burn's; with its
    /// liver empty, what it `burnt` this tick raises its ketosis, whole
    /// once it has burnt `ketosis_days` of its need so (Cahill 2006); its
    /// ketosis is never more than the share of its liver that neither its
    /// liver nor the food in its gut fills: food eaten, the insulin stills
    /// it within hours.
    fn feed_brain(&mut self, needs: &content::Needs, burnt: u64, (tick, per_day): (u64, u64)) {
        let whole = self.liver_j(needs);
        if whole == 0 {
            return;
        }
        let lack_ppm = self.sugar_lack_j.min(whole) * 1_000_000 / whole;
        let rate = u64::from(needs.liver_kj) * needs.liver_draw_ppm_per_day(lack_ppm) / 1_000_000
            * u64::from(self.burn_permille);
        let draw = rate * tick / per_day - rate * tick.saturating_sub(1) / per_day;
        let empty = self.sugar_lack_j >= whole;
        self.sugar_lack_j = (self.sugar_lack_j + draw).min(whole);
        if empty && needs.ketosis_days > 0 {
            let need = self.need_j_per_day(needs).max(1) * u64::from(needs.ketosis_days);
            let rise = u32::try_from(burnt * 1_000_000 / need).unwrap_or(u32::MAX);
            self.ketosis = self.ketosis.saturating_add(rise);
        }
        let lack = self.sugar_lack_j.saturating_sub(self.gut_j);
        let most = u32::try_from(1_000_000 * lack / whole).unwrap_or(1_000_000);
        self.ketosis = self.ketosis.min(most);
    }

    /// Its exhaustion as it feels it, in thousandths of a point (0 to
    /// 100,000; lot S2): the share of its own fat reserve spent, in a
    /// straight line (a woman, her reserve larger, feels it later:
    /// Zarulli et al. 2018).
    #[must_use]
    pub fn exhaustion_felt(&self, needs: &content::Needs) -> u64 {
        let reserve = self.reserve_j(needs).max(1);
        100_000 * self.deficit_j.min(reserve) / reserve
    }

    /// Whether it wants no food (lot 1a): its hunger
    /// ([`Condition::room_j`]) under one point of its gauge, the gauge's
    /// own step: its fat full, or met by what its gut still holds.
    #[must_use]
    pub fn sated(&self) -> bool {
        self.hunger.points() == 0
    }

    /// Whether its stomach is full, the distension it feels (lot 1d
    /// follow-up, 22 December 2026): it ends a meal, and the world
    /// refuses it more food (`Refusal::Sated`); it stills no hunger (Keys
    /// et al. 1950: the starved, refed, stuffed and still hungry). With no
    /// stomach kept, [`sated`](Self::sated). Full within the gauge's own
    /// step: its room under a hundredth of its stomach, as a gauge's point
    /// is a hundredth of it (lot 1b's full, before).
    #[must_use]
    pub fn full(&self, needs: &content::Needs) -> bool {
        self.stomach_room_g(needs).map_or_else(
            || self.sated(),
            |room| room * u64::from(GAUGE_MAX) < self.stomach_g(needs),
        )
    }

    /// Whether it can eat now: some hunger, and room in its stomach.
    #[must_use]
    pub fn can_eat(&self, needs: &content::Needs) -> bool {
        !self.sated() && !self.full(needs)
    }

    /// The hunger it feels ([`FeltHunger`], lot 1a; felt hunger, 23
    /// December 2026): its appetite, its pressing hunger and its fat spent
    /// as felt, all still once it is [`sated`](Self::sated). A full
    /// stomach stills none (lot 1d follow-up). Asleep, the lack grows but
    /// its pressing hunger is not felt.
    #[must_use]
    pub fn felt_hunger(&self, needs: &content::Needs) -> FeltHunger {
        if self.sated() {
            return FeltHunger::default();
        }
        FeltHunger {
            appetite: self.hunger.0 / (GAUGE_SCALE / 1000),
            day: if self.asleep {
                0
            } else {
                self.hunger_felt(needs)
            },
            fat: self.exhaustion_felt(needs),
        }
    }

    /// What the water it lost leaves of its pace, in percent (lot S1, 15
    /// December 2026): whole to the content's `thirst_weak_from` (2 % of
    /// its weight, Cheuvront and Kenefick 2014), then a straight line to
    /// nothing at the gauge's top, the loss that kills (Adolph 1947: from
    /// 6 to 10 % one can hardly walk).
    #[must_use]
    pub fn dry_pace_percent(&self, needs: &content::Needs) -> u32 {
        let from = u64::from(needs.thirst_weak_from.min(GAUGE_MAX)) * GAUGE_SCALE;
        let top = u64::from(GAUGE_MAX) * GAUGE_SCALE;
        if self.thirst.0 <= from || from >= top {
            return 100;
        }
        u32::try_from(100 * (top - self.thirst.0.min(top)) / (top - from)).unwrap_or(100)
    }

    /// Its thirst as it feels it, in thousandths of a point (0 to 100,000,
    /// [`content::Worth::thirst_felt`]).
    #[must_use]
    pub fn thirst_felt(&self, needs: &content::Needs) -> u64 {
        let felt = needs
            .worth
            .thirst_felt(i64::try_from(self.thirst.0 / (GAUGE_SCALE / 1000)).unwrap_or(i64::MAX));
        u64::try_from(felt).unwrap_or(0)
    }

    /// What its stomach holds full, in grams (lot 1b, 22 December 2026):
    /// the content's `stomach_g` to its size, less when it is sick (the
    /// illness's `sick_appetite_percent`: infection shrinks the meals,
    /// Langhans 2000). 0 when no stomach is kept.
    #[must_use]
    pub fn stomach_g(&self, needs: &content::Needs) -> u64 {
        let appetite = match (self.showing(), &needs.illness) {
            (Some(_), Some(illness)) => u64::from(illness.sick_appetite_percent),
            _ => 100,
        };
        u64::from(needs.stomach_g) * u64::from(self.size_permille.min(1000)) / 1000 * appetite / 100
    }

    /// What its stomach can still take, in grams: `None` when no stomach
    /// is kept.
    #[must_use]
    pub fn stomach_room_g(&self, needs: &content::Needs) -> Option<u64> {
        (needs.stomach_g > 0).then(|| self.stomach_g(needs).saturating_sub(self.gut_g))
    }

    /// Its day's hunger, in joules (lot 1b; lot 1d follow-up, 22
    /// December 2026): one hunger made of its gut and its fat. The
    /// meal stills it, in its stomach and in its small intestine (lot 1d,
    /// last round, 22 December 2026): the satiety S = 0.8 × the stomach's
    /// fill + 0.2 × Î, the intestine's content over what the gut's steady
    /// rate keeps there ([`Condition::intestine_j`],
    /// [`STOMACH_SATIETY_PERMILLE`]), with the leptin as the brain sees it
    /// as its gain: the leptin, near proportional to the fat (Considine et
    /// al. 1996), sets how strongly a meal sates (Schwartz et al. 2000;
    /// Morton et al. 2005, 2006), so a thin body is hungrier at the same
    /// meal (Keys et al. 1950; Sumithran et al. 2011). The brain receives
    /// it through a carrier that saturates ([`satiety_gain_ppm`], Caro et
    /// al. 1996). A day's need × (1 − gain × S), an empty gut a day's
    /// hunger (the gauge's unit, réglé), never more than its reserve misses
    /// beyond what its gut still holds. A meal filling a fed body's
    /// stomach leaves 20 % of its hunger, 34 % at 2 hours, 59 % at 4 and
    /// 86 % at 6.
    #[must_use]
    pub fn room_j(&self, needs: &content::Needs) -> u64 {
        let wanted = self.lack_j().saturating_sub(self.gut_j);
        if needs.stomach_g == 0 {
            return wanted;
        }
        // 1 − gain × S, in millionths.
        let share = 1_000_000 - self.satiety_ppm(needs);
        wanted.min(self.need_j_per_day(needs) * share / 1_000_000)
    }

    /// Its satiety, in millionths of a day's need stilled (gain × S of
    /// [`Condition::room_j`]): its stomach's fill and its intestine's
    /// content against its steady one, by the leptin's gain; none with no
    /// stomach kept.
    #[must_use]
    pub fn satiety_ppm(&self, needs: &content::Needs) -> u64 {
        if needs.stomach_g == 0 {
            return 0;
        }
        let whole = self.stomach_g(needs).max(1);
        let fill = self.gut_g.min(whole);
        let reserve = self.reserve_j(needs).max(1);
        let left = self.reserve_left_j(needs).min(reserve);
        let gain = satiety_gain_ppm(left * 1_000_000 / reserve);
        let stomach = fill * 1_000_000 / whole;
        let intestine = self.intestine_signal_ppm(needs);
        let satiety = (stomach * STOMACH_SATIETY_PERMILLE
            + intestine * (1000 - STOMACH_SATIETY_PERMILLE))
            / 1000;
        let sated = u128::from(satiety) * u128::from(gain) / 1_000_000;
        u64::try_from(sated.min(1_000_000)).unwrap_or(1_000_000)
    }

    /// Whether it is hungry (weighing step 4, 23 December 2026): hunger
    /// opens a meal and satiety closes it, two signals of the body. Awake
    /// and with some appetite, its appetite outweighs its satiety (both
    /// shares of a day's need), or its pressing hunger is felt, a whole
    /// point of its gauge as a thirst is. A body short of fat is less
    /// sated by the same meal (the leptin's gain, [`satiety_gain_ppm`]),
    /// so it is hungry sooner. Réglé: the two signals at equal weight; no
    /// source gives the crossing.
    #[must_use]
    pub fn hungry(&self, needs: &content::Needs) -> bool {
        if self.asleep || self.sated() {
            return false;
        }
        let appetite = self.room_j(needs) * 1_000_000 / self.need_j_per_day(needs).max(1);
        self.hunger_felt(needs) >= 1000 || appetite > self.satiety_ppm(needs)
    }

    /// Its small intestine's signal of satiety, in millionths: what it
    /// holds against what the gut's steady rate keeps there
    /// ([`Condition::intestine_j`]: the CCK, GLP-1, PYY it feels).
    #[must_use]
    pub fn intestine_signal_ppm(&self, needs: &content::Needs) -> u64 {
        let steady = (needs.gut_j_per_hour() * u64::from(self.size_permille.min(1000)) / 1000
            * INTESTINE_TAU_MINUTES
            / 60)
            .max(1);
        self.intestine_j.min(steady) * 1_000_000 / steady
    }

    /// The hunger it shows to one who would feed it: its
    /// [`felt_hunger`](Self::felt_hunger), none while its stomach is full
    /// (lot 1d follow-up): a stuffed young turns the mouthful away.
    #[must_use]
    pub fn hunger_shown(&self, needs: &content::Needs) -> FeltHunger {
        if self.full(needs) {
            FeltHunger::default()
        } else {
            self.felt_hunger(needs)
        }
    }

    /// What its gut passes on in `hours_j` (a grown body's rate over the
    /// time, in joules), to its size: the duodenum meters the meal's
    /// energy at a steady rate till the stomach is empty, the content's
    /// `gut_kj_per_hour` (Hunt and Stubbs 1975: 2 to 3 kcal a minute;
    /// Brener et al. 1983; a solid meal leaves the stomach in a straight
    /// line, Siegel et al. 1988). So 1.5 kg of berries leaves in some 5.5
    /// hours, a real large meal's 5 to 7 (lot 1d, last round, 22 December
    /// 2026). Before, the rate fell as the square root of the stomach's
    /// fill (Hopkins 1966), and the same meal took 11 hours to leave.
    /// Simplification, named: the solid meal's first lag (20 to 60
    /// minutes) is not kept.
    #[must_use]
    pub fn gut_passes_j(&self, hours_j: u64) -> u64 {
        let sized = hours_j * u64::from(self.size_permille.min(1000)) / 1000;
        self.gut_j.min(sized.max(1))
    }

    /// Sets hunger from the room it has to eat, in points of its own
    /// need: a child is as hungry as a man when it misses as much of its
    /// day as he does of his (lot 3 B).
    fn set_appetite(&mut self, needs: &content::Needs) {
        let per_point_j = u64::from(needs.kj_per_hunger_point) * u64::from(self.burn_permille);
        self.hunger
            .set_fine(self.room_j(needs) * GAUGE_SCALE / per_point_j.max(1));
    }

    /// The whole points of every gauge and the sleep flag: what a client
    /// is told, and what counts as a change.
    pub fn summary(&self) -> (u32, u32, u32, u32, u32, bool) {
        (
            self.vitality.points(),
            self.hunger.points(),
            self.thirst.points(),
            self.cold.points(),
            self.fatigue.points(),
            self.asleep,
        )
    }
}

/// Where a body that walked straight for want of a way in sight is still
/// going, and how near it stood to it when it last looked (D32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Goal {
    /// The tile it was sent to.
    target: Pos,
    /// The square of its distance to the target's centre, in square
    /// millimetres, where it last looked for a way: it looks again only
    /// from nearer.
    looked_from: u64,
}

/// The ground as a walk heeding what burns reads it (block 4, 16
/// December 2026): the ground's own, and `heed` more on each tile of
/// `burning`, as a dearer ground ([`World::plan_heeded`]); or, with no
/// `heed` (`None`), each tile of `burning` but the one it stands on
/// (`own`) as ground it does not step onto, an obstacle as a trunk is
/// (the walk that found no weighed way, [`World::plan_kept_how`]).
struct Heeding<'a, 'g> {
    ground: &'a ground::FootLookup<'g>,
    burning: &'a BTreeSet<Pos>,
    heed: Option<u32>,
    own: Pos,
}

impl map::Footing for Heeding<'_, '_> {
    fn cost_at(&self, pos: Pos) -> Option<u32> {
        let cost = self.ground.cost_at(pos)?;
        if !self.burning.contains(&pos) {
            return Some(cost);
        }
        match self.heed {
            Some(heed) => Some(cost.saturating_add(heed)),
            None => (pos == self.own).then_some(cost),
        }
    }

    fn barred(&self, pos: Pos) -> bool {
        self.ground.barred(pos)
    }

    fn stands(&self, pos: Pos) -> bool {
        self.ground.stands(pos)
    }

    fn cheapest(&self) -> u32 {
        self.ground.cheapest()
    }
}

/// The grade a body last read under its feet ([`Body`]'s `grade`): a memo
/// of what the map gives, never a state of the body, so two bodies differ
/// never by it.
#[derive(Debug, Clone, Copy, Default)]
struct GradeMemo(Option<(Pos, Pos, Option<i32>)>);

impl PartialEq for GradeMemo {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for GradeMemo {}

/// An inhabitant's body: where it is, where it is going, how it fares.
///
/// It stands at a fine position (millimetres, D32) and walks along a
/// route of straight segments at the speed the content gives its terrain.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Body {
    id: BodyId,
    at: FinePos,
    /// Remaining waypoints of the current walk, nearest first.
    route: VecDeque<FinePos>,
    /// The target of a walk that found no way within sight and went
    /// straight toward it: the body looks again when it stops (D32).
    /// Absent from a snapshot when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    goal: Option<Goal>,
    /// Where the body is in skirting an obstacle for its current order
    /// (D32): once only, then it looks once more and goes on by a way it
    /// sees or stops. Cleared with the goal and on a new order; never
    /// stored, a restart forgets it.
    #[serde(skip)]
    skirted: Skirted,
    /// Where its skirts for its current order began and ended (D54): it
    /// never ends one on a tile of these, and the content caps their
    /// number. Cleared with `skirted`; never stored, a restart forgets it.
    #[serde(skip)]
    went: Vec<Pos>,
    /// The grade it last read under its feet (M2 of « apprendre », lot
    /// 2): the tile it stood on, the tile it headed for, and the grade,
    /// read again only when either changes. Never stored.
    #[serde(skip)]
    grade: GradeMemo,
    /// What a step onto a tile it sees burning costs its walk, as its
    /// last order said ([`Intention::MoveTo`]'s `heed`): kept for the
    /// looks again of the same walk. Never stored, a restart forgets it.
    #[serde(skip)]
    heed: u32,
    /// The tiles it saw burning when its walk was last weighed against
    /// what burns: what its walk priced. Its mind's eye reads it on the
    /// way: a tile it sees burning there that its walk did not weigh is
    /// new to it (the attention lot, 17 December 2026, the brain's `eye`).
    /// Never stored, a restart forgets it.
    #[serde(skip)]
    burning_seen: BTreeSet<Pos>,
    condition: Condition,
    /// The item in hand, if any: visible to all, the tool or weapon (D35).
    held: Option<ItemId>,
    /// Everything else carried, in the order it was taken.
    carried: Vec<ItemId>,
    /// Grams carried in all, under the content's masses: kept as the
    /// inventory changes and set again by [`World::take_content`], so a
    /// walking body is not weighed every tick. Derived, never stored.
    #[serde(skip)]
    load_g: u32,
    /// Grams of loose food among what it carries (D35, amended by D57):
    /// what the arms and its containers hold. Derived with `load_g`, never
    /// stored.
    #[serde(skip)]
    food_g: u32,
    /// Grams of the loose food it carries that lie in a hollow it carries
    /// (D57, amended 27 November 2026: put there by a gesture, never by
    /// the hollow's mere presence): off its arms. Derived with `load_g`,
    /// never stored.
    #[serde(skip)]
    stowed_g: u32,
    /// Whether it holds a hollow (D57, amended 20 December 2026): a
    /// hollow with no strap is held in the arms, and takes them. Derived
    /// with `load_g`, never stored.
    #[serde(skip)]
    hollow_held: bool,
    /// How many times what it carries changed (an item taken or let go, a
    /// carried item lighter or heavier), counted since the world was made
    /// or read back: a mind counts what it carries once a change (lesson
    /// 3, 7 December 2026). Derived, never stored.
    #[serde(skip)]
    arms: u64,
    /// The work it is busy at, if any (D45): gathering, a pinch at a time.
    #[serde(default)]
    work: Option<Work>,
    /// The gesture it is busy at, if any (D57): a cut or a fold, until its
    /// time is up. Absent from a snapshot when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    making: Option<hands::Making>,
    /// Lying down, by its pilot's order to sleep (amended 3 December
    /// 2026): only a body lying down falls asleep at the law's threshold;
    /// one standing or walking is overcome only exhausted. It rises at
    /// any other order. Absent from an older snapshot: standing.
    #[serde(default)]
    lying: bool,
    /// The day it was born, counted from the world's first (before it:
    /// negative). Lot 3 B.
    #[serde(default = "born_grown")]
    born_day: i64,
    /// Woman or man (lot 3 B).
    #[serde(default = "male")]
    sex: Sex,
    /// The body carrying it, an infant not yet weaned (lot 3 B).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    carried_by: Option<BodyId>,
    /// The last journée she nursed (O21, 4 December 2026): the day she
    /// gave birth, then each journée an infant suckled at her breast. Her
    /// milk dries `life.milk_dries_age_days` of her life after it; before,
    /// every grown woman had milk. Absent from an older snapshot: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    milk_day: Option<i64>,
    /// Grams of the infants it carries, on top of its load. Derived each
    /// tick, never stored.
    #[serde(skip)]
    carrying_g: u32,
    /// Its mother, when born in the world (lot 3 C, D49); kept after her
    /// death, ids never being reused. Absent from a snapshot when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mother: Option<BodyId>,
    /// Its father, as its mother.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    father: Option<BodyId>,
    /// Its spouse, alive: cleared when the spouse dies (D49).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    spouse: Option<BodyId>,
    /// The unmarried body it courts and the dawns in a row it slept near
    /// it (D49, amended 24 November 2026): at `together_nights` they wed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    courting: Option<(BodyId, u32)>,
    /// The child a woman carries, not yet born (D49).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pregnant: Option<Pregnancy>,
    /// A woman's reserve left at each of her last dawns, in joules, the
    /// oldest first, at most the content's `conceive_gain_days` (D49,
    /// amended 23 December 2026: fertility follows the balance). Kept only
    /// while life is on (the vivarium's); never stored: a world read back
    /// reads her gain flat until dawns pass again.
    #[serde(skip)]
    reserve_dawns: Vec<u64>,
    /// Whom it is turned to for the act for two ([`desire`]), until any
    /// other order of its own. Never stored.
    #[serde(skip)]
    asks: Option<BodyId>,
    /// The tick of its last act that calmed it ([`desire`]). Stored
    /// since 29 December 2026 (D73 amended; before, a world read back
    /// found every body with no calm left). Absent from a snapshot when
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    embraced_tick: Option<u64>,
    /// What a man's last act left in a woman's body ([`life::Seed`]; D49,
    /// amended 29 December 2026: the child comes from the act). Absent
    /// from a snapshot when none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seed: Option<life::Seed>,
    /// In an act for two under way ([`desire`]): awake and at its effort.
    /// Never stored, as the acts under way are not.
    #[serde(skip)]
    acting: bool,
    /// Its name and its parents' (D72): given at birth by its parents, or
    /// by the world to a founder. Read by no rule. Absent from a snapshot
    /// when none (a world saved before names: named when read back).
    #[serde(default, skip_serializing_if = "Names::is_empty")]
    names: Names,
    /// Which grandparent its people name a newborn after first (D72): its
    /// tribe's habit, from its mother. Absent from a snapshot when the
    /// father's.
    #[serde(default, skip_serializing_if = "NameSide::is_father")]
    name_side: NameSide,
}

/// A body of before ages, read from a world saved before them: twenty-five
/// age-years old at the world's first day, in the legacy calendar's
/// age-years (one a cycle of fifty days), pinned whatever the default
/// calendar becomes.
fn born_grown() -> i64 {
    -25 * i64::from(Calendar::LEGACY_DAYS_PER_CYCLE / Calendar::LEGACY_AGE_YEARS_PER_CYCLE)
}

fn male() -> Sex {
    Sex::Male
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if
fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Work that lasts (D45): a body gathering from a tree or a plant, by
/// hand, at its kind's rate, until the plant is bare, its hands and back
/// are full, or it is told to do something else.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Work {
    /// The chunk of what it gathers from.
    pub chunk: ChunkPos,
    /// What it gathers from.
    pub bearer: crops::Bearer,
    /// The material it gathers. Shared, not copied, by what reads it a
    /// tick; written and read as the text itself (a snapshot's JSON is as
    /// before, D28).
    #[serde(with = "crops::shared_text")]
    pub gives: Arc<str>,
    /// When it began.
    pub since: Tick,
    /// The grams gathered so far.
    pub done_g: u32,
    /// What it has earned so far, in grams times the ticks of an hour:
    /// its rate an hour at each tick, at the pace of that tick (D61,
    /// amended 1 December 2026: the rate falls and rises with its
    /// tiredness, and what it gathered stays gathered). Absent from a
    /// snapshot at 0; a work stored before it began counting earns from
    /// its loading on.
    #[serde(default, skip_serializing_if = "is_zero_ticks")]
    pub earned: u64,
    /// The carried item they go into, once the first pinch is taken.
    pub into: Option<ItemId>,
    /// The crop it gathers, in the content's order: found by name when
    /// the work begins and kept, so its rate and what is left of it are
    /// asked by number at every tick ([`World::ripe_of_crop`]). Never
    /// stored: found again by name at the first tick after a load, or
    /// after the content changed.
    #[serde(skip)]
    pub crop: Option<usize>,
}

/// Why a body stopped working.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkEnd {
    /// Nothing is left of the crop on the plant (or its season is over).
    Bare,
    /// It carries all it can.
    Full,
    /// It was told to do something else, or fell asleep.
    Interrupted,
}

/// What thirst rises by in one tick (in the gauge's fine units), for a
/// day of `per_day` ticks: faster in the season's heat, and walking or
/// working (`effort`).
pub(crate) fn thirst_raise(
    needs: &content::Needs,
    season: Season,
    effort: bool,
    per_day: u64,
) -> u64 {
    let heat = u64::from(needs.thirst_heat_percent.get(season));
    let effort = if effort {
        u64::from(needs.thirst_effort_percent)
    } else {
        100
    };
    u64::from(needs.thirst_per_day) * GAUGE_SCALE * heat * effort / (per_day * 10_000)
}

/// What the cold rises by a day of night in `season`, without warmth: the
/// night's cold follows the season (24 November 2026).
pub(crate) fn night_cold(needs: &content::Needs, season: Season) -> u32 {
    needs.cold_per_day_at_night * needs.cold_season_percent.get(season) / 100
}

/// `n / d` in 128 bits, the same quotient, worked in 64 bits when both
/// fit: a 128-bit division is a long call, a 64-bit one an instruction,
/// and the hot ones (tiredness, sleep, a trip's worth) almost always fit.
pub(crate) fn div_u128(n: u128, d: u128) -> u128 {
    match (u64::try_from(n), u64::try_from(d)) {
        (Ok(n), Ok(d)) => u128::from(n / d),
        _ => n / d,
    }
}

/// [`div_u128`] signed: `n / d` rounded toward zero, the same quotient.
pub(crate) fn div_i128(n: i128, d: i128) -> i128 {
    match (i64::try_from(n), i64::try_from(d)) {
        (Ok(a), Ok(b)) => a.checked_div(b).map_or_else(|| n / d, i128::from),
        _ => n / d,
    }
}

/// The least a body gathers at a time, in grams: a pinch.
const PINCH_G: u32 = 10;

/// How near a tree or plant a body gathers from it, in millimetres: an
/// arm's reach and a step.
pub const GATHER_REACH_MM: i64 = 2500;

impl Body {
    /// Whether it toils now (walks, gathers or works with its hands, D61)
    /// and what its toil raises its tiredness by a day, a load walked
    /// tiring more; `None` at rest or with no tiredness in the content.
    fn toil(&self, rules: &Content) -> Toil {
        let (walking, gathering, hands) = (
            !self.route.is_empty(),
            self.work.is_some(),
            self.making.is_some(),
        );
        let capacity = u64::from(rules.movement.carry_capacity_g.max(1));
        let exertion = if walking {
            content::Exertion::Walk {
                load_permille: u32::try_from((u64::from(self.load_g) * 1000 / capacity).min(1000))
                    .unwrap_or(1000),
                m_per_hour: 0,
            }
        } else if gathering || self.acting {
            // The act for two is an effort of gathering's order (D73: a
            // simplification, named).
            content::Exertion::Gather
        } else if hands {
            content::Exertion::Hands
        } else {
            content::Exertion::Rest {
                asleep: false,
                fed: rules.needs.fed(self.condition.gut_j),
            }
        };
        Toil {
            toiling: walking || gathering || hands || self.acting,
            walking,
            gathering,
            exertion,
        }
    }

    /// Where it is walking to, if it walks (D61): the end of its route,
    /// else the target it walks straight to.
    #[must_use]
    pub fn walk_end(&self) -> Option<Pos> {
        self.route
            .back()
            .map(|p| p.tile())
            .or_else(|| self.goal.map(|g| g.target))
    }

    /// Forgets the order it was walking on: its goal, what it skirted and
    /// where it went to look again. The route is its caller's to clear.
    fn forget_way(&mut self) {
        self.goal = None;
        self.skirted = Skirted::Not;
        self.went.clear();
    }

    /// The body's id.
    pub fn id(&self) -> BodyId {
        self.id
    }

    /// How the body fares.
    pub fn condition(&self) -> &Condition {
        &self.condition
    }

    /// The work the body is busy at, if any (D45).
    pub fn work(&self) -> Option<&Work> {
        self.work.as_ref()
    }

    /// The item in hand, if any.
    pub fn held(&self) -> Option<ItemId> {
        self.held
    }

    /// The items carried but not in hand, in the order they were taken.
    pub fn carried(&self) -> &[ItemId] {
        &self.carried
    }

    /// Does the body have this item, in hand or carried?
    pub fn has(&self, item: ItemId) -> bool {
        self.held == Some(item) || self.carried.contains(&item)
    }

    /// Everything the body has, the item in hand first.
    pub fn inventory(&self) -> impl Iterator<Item = ItemId> + '_ {
        self.held.into_iter().chain(self.carried.iter().copied())
    }

    fn let_go(&mut self, item: ItemId) {
        self.arms = self.arms.wrapping_add(1);
        if self.held == Some(item) {
            self.held = None;
        }
        self.carried.retain(|i| *i != item);
    }

    /// The tile the body stands on.
    pub fn pos(&self) -> Pos {
        self.at.tile()
    }

    /// Where the body stands, in millimetres.
    pub fn at(&self) -> FinePos {
        self.at
    }

    /// The waypoints still ahead, nearest first.
    pub fn route(&self) -> impl Iterator<Item = FinePos> + '_ {
        self.route.iter().copied()
    }

    /// Is the body lying down, by its pilot's order to sleep (amended 3
    /// December 2026)?
    #[must_use]
    pub fn is_lying(&self) -> bool {
        self.lying
    }

    /// What a step onto a tile it sees burning costs its walk, as its
    /// last order said ([`Intention::MoveTo`]'s `heed`): 0, its walk
    /// prices nothing burning.
    pub(crate) fn heed(&self) -> u32 {
        self.heed
    }

    /// The tiles it saw burning when its walk was last weighed: what its
    /// walk priced (the attention lot, 17 December 2026).
    pub(crate) fn burning_weighed(&self) -> &BTreeSet<Pos> {
        &self.burning_seen
    }

    /// Is the body walking somewhere?
    pub fn is_walking(&self) -> bool {
        !self.route.is_empty()
    }

    /// Is the body pausing on its way: stopped where its straight walk
    /// ended, short of a goal it keeps, to look again for a way from
    /// there at the next tick (D32)? Its stop is told as any other
    /// ([`Event::BodyStopped`], so that whoever saw it set off stops it
    /// too), but its walk is not over: a pilot that reads a stop as the
    /// end of the walk reads this one wrong.
    pub fn is_pausing(&self) -> bool {
        self.route.is_empty()
            && self
                .goal
                .is_some_and(|goal| self.at != goal.target.centre())
    }

    /// Grams the body carries in all, as last weighed.
    pub fn load_g(&self) -> u32 {
        self.load_g
    }

    /// How many times what it carries changed since the world was made or
    /// read back ([`Body::arms`]'s count): the same number, the same items
    /// of the same weights.
    pub fn arms(&self) -> u64 {
        self.arms
    }

    /// The day it was born, counted from the world's first.
    pub fn born_day(&self) -> i64 {
        self.born_day
    }

    /// Woman or man.
    pub fn sex(&self) -> Sex {
        self.sex
    }

    /// Whether she has milk on `today` (O21): she nursed within the days
    /// her milk keeps without a suckling, `dries` journées.
    #[must_use]
    pub fn has_milk(&self, today: i64, dries: i64) -> bool {
        self.sex == Sex::Female && self.milk_day.is_some_and(|d| today - d <= dries)
    }

    /// The body carrying it, if it is an infant carried.
    pub fn carried_by(&self) -> Option<BodyId> {
        self.carried_by
    }

    /// Its mother, when it was born in the world (D49).
    pub fn mother(&self) -> Option<BodyId> {
        self.mother
    }

    /// Its father, when it was born in the world (D49).
    pub fn father(&self) -> Option<BodyId> {
        self.father
    }

    /// Its name and its parents' (D72): none in a world without sounds.
    pub fn names(&self) -> Names {
        self.names
    }

    /// Its people's habit of which grandparent a newborn is named after
    /// first (D72).
    pub fn name_side(&self) -> NameSide {
        self.name_side
    }

    /// Its living spouse, if any (D49).
    pub fn spouse(&self) -> Option<BodyId> {
        self.spouse
    }

    /// Whom it is turned to for the act for two ([`desire`]): seen by
    /// one within its reach.
    #[must_use]
    pub fn turned_to(&self) -> Option<BodyId> {
        self.asks
    }

    /// What a man's last act left in her body, if any ([`life::Seed`]).
    #[must_use]
    pub fn seed(&self) -> Option<life::Seed> {
        self.seed
    }

    /// The child it carries unborn, if any (D49).
    pub fn pregnant(&self) -> Option<Pregnancy> {
        self.pregnant
    }

    /// Her energy balance: her reserve's mean gain a day over the dawns
    /// kept (D49, amended 23 December 2026: fertility follows it), in per
    /// cent of her day's need: her reserve left now against her oldest
    /// dawn kept,
    /// spread over the dawns since. Negative when it falls; 0 with no dawn
    /// kept (life off, or a world just read back).
    #[must_use]
    pub fn reserve_gain_percent(&self, needs: &content::Needs) -> i64 {
        let Some(&oldest) = self.reserve_dawns.first() else {
            return 0;
        };
        let now = i128::from(self.condition.reserve_left_j(needs));
        let days = i128::try_from(self.reserve_dawns.len()).unwrap_or(i128::MAX);
        let need = i128::from(self.condition.need_j_per_day(needs).max(1));
        let gain = (now - i128::from(oldest)) * 100 / (days * need);
        i64::try_from(gain).unwrap_or(if gain < 0 { i64::MIN } else { i64::MAX })
    }

    /// What it can carry in all, in grams: the content's load for a grown
    /// body, to its size, less the infants it carries (D35). Whole objects
    /// (a branch, a log, a flint) count against this alone; loose food
    /// also against what its arms and containers hold
    /// ([`Self::food_room_g`]).
    pub fn capacity_g(&self, movement: &Movement) -> u32 {
        let size = u64::from(self.condition.size_permille.min(1000));
        let own = u64::from(movement.carry_capacity_g) * size / 1000;
        u32::try_from(own)
            .unwrap_or(u32::MAX)
            .saturating_sub(self.carrying_g)
    }

    /// The grams of loose food its arms can still take (D57): what its
    /// arms hold less the food in them, and no more than its load leaves;
    /// nothing while it holds a hollow (amended 20 December 2026, the
    /// project lead: « c'est juste de l'écorce pliée, il faut la mettre au
    /// sol »): the hollow takes its arms, and what the hollow holds
    /// replaces the arms' room, it does not add to it.
    pub fn food_room_g(&self, movement: &Movement) -> u32 {
        if self.hollow_held {
            return 0;
        }
        self.arms_room_g(movement)
    }

    /// The grams of loose food its arms would still take were they free
    /// of any hollow ([`Self::food_room_g`] but for the hollow held): the
    /// room a mind counts on for a trip, its arms alone (D57, amended 20
    /// December 2026; a hollow counted in the trip is a later step).
    pub fn arms_room_g(&self, movement: &Movement) -> u32 {
        self.arms_g(movement)
            .saturating_sub(self.arms_food_g())
            .min(self.capacity_g(movement).saturating_sub(self.load_g))
    }

    /// Whether it holds a hollow, its arms taken by it (D57, amended 20
    /// December 2026).
    pub fn holds_hollow(&self) -> bool {
        self.hollow_held
    }

    /// Grams of loose food it carries, as last weighed (D57): in its
    /// arms and in the hollows it carries.
    pub fn food_g(&self) -> u32 {
        self.food_g
    }

    /// Grams of its loose food that lie in a hollow it carries (D57,
    /// amended 27 November 2026).
    pub fn stowed_g(&self) -> u32 {
        self.stowed_g
    }

    /// Grams of loose food in its arms: what it carries less what lies
    /// in a hollow.
    pub fn arms_food_g(&self) -> u32 {
        self.food_g.saturating_sub(self.stowed_g)
    }

    /// Grams of loose food its arms hold (D35, amended 24 November 2026;
    /// D57): the content's `hands_g` to its size, an infant riding on the
    /// back and taking nothing from it.
    pub fn arms_g(&self, movement: &Movement) -> u32 {
        let size = u64::from(self.condition.size_permille.min(1000));
        u32::try_from(u64::from(movement.hands_g) * size / 1000).unwrap_or(u32::MAX)
    }

    /// The gesture it is busy at, if any (D57).
    pub fn making(&self) -> Option<&hands::Making> {
        self.making.as_ref()
    }

    /// What weighs on its walk, in grams: its load (the water in the
    /// hollows it carries with the rest, a gram a millilitre) and the
    /// infants it carries. Today it slows the pace only; an effort that
    /// tires by the weight carried (the next round, not built: the
    /// project lead, 29 November 2026) reads the mass here.
    #[must_use]
    pub fn burden_g(&self) -> u32 {
        self.load_g.saturating_add(self.carrying_g)
    }
}

/// Identifies a piece of material lying in the world.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ItemId(pub u64);

/// A stored item is found by its number (the tables by number, 8 December
/// 2026); a natural item taken, named by its place ([`items::NATURAL`]
/// and above), is kept beside.
impl table::Numbered for ItemId {
    fn number(self) -> Option<usize> {
        (self.0 < items::NATURAL).then(|| usize::try_from(self.0).expect("a 64-bit machine"))
    }
}

/// Where an item is: in exactly one place at a time (D35).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Place {
    /// Lying on a tile.
    Ground {
        /// The tile.
        pos: Pos,
    },
    /// Carried by a body, in hand or on it.
    Carried {
        /// The body.
        body: BodyId,
    },
}

/// A bulk mass of one material (D35): a pebble, a log, a heap of berries.
/// It weighs its own whole grams, which split and merge, and keeps the
/// tick it was made (its date, from which spoilage will be computed, D16).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Item {
    id: ItemId,
    /// Content id of its material.
    material: String,
    /// Its mass, in whole grams; never 0.
    mass_g: u32,
    /// When it was made: picked, dropped by the ground (tick 0, as old as
    /// the world) or left by a death.
    made: Tick,
    place: Place,
    /// The hollow it was folded into, in millilitres (D57, amended 27
    /// November 2026: a form of the thing, no material of its own); 0:
    /// as it came.
    #[serde(default, skip_serializing_if = "is_zero")]
    hollow_ml: u32,
    /// The hollow thing it was put in (D57, amended 27 November 2026),
    /// while both are carried by the same body; `None`: in the arms, on
    /// the ground, in a store.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    within: Option<ItemId>,
    /// The body that last laid it on the ground (N1, 10 December 2026: who
    /// holds it): a drop, a death (the dead's own things), a hollow torn
    /// or a thing burnt let fall, a gesture's product fallen at the feet.
    /// A fact of the world, like where it lies, kept while it is carried
    /// again (its holder is then its place). `None`: the ground's own, or
    /// a fire's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    laid_by: Option<BodyId>,
}

impl Item {
    /// The body that last laid it on the ground, if any (N1).
    pub fn laid_by(&self) -> Option<BodyId> {
        self.laid_by
    }

    /// The hollow it was folded into, in millilitres; 0: none.
    pub fn hollow_ml(&self) -> u32 {
        self.hollow_ml
    }

    /// The hollow thing it lies in, if it was put in one.
    pub fn within(&self) -> Option<ItemId> {
        self.within
    }

    /// The item's id.
    pub fn id(&self) -> ItemId {
        self.id
    }

    /// Content id of the material it is made of.
    pub fn material(&self) -> &str {
        &self.material
    }

    /// Its mass, in grams.
    pub fn mass_g(&self) -> u32 {
        self.mass_g
    }

    /// The tick it was made: its date.
    pub fn made(&self) -> Tick {
        self.made
    }

    /// Where it is.
    pub fn place(&self) -> Place {
        self.place
    }

    /// The tile it lies on, if it is on the ground.
    pub fn pos(&self) -> Option<Pos> {
        match self.place {
            Place::Ground { pos } => Some(pos),
            Place::Carried { .. } => None,
        }
    }

    /// Takes `grams` off this pile into a new item `id`, in the same place
    /// and of the same date; the pile keeps the rest. `None`, and nothing
    /// taken, unless both parts weigh something: a split of 0 grams or of
    /// the whole pile is no split.
    #[must_use]
    pub fn split(&mut self, id: ItemId, grams: u32) -> Option<Item> {
        if grams == 0 || grams >= self.mass_g {
            return None;
        }
        self.mass_g -= grams;
        Some(Item {
            id,
            material: self.material.clone(),
            mass_g: grams,
            made: self.made,
            place: self.place,
            hollow_ml: 0,
            within: self.within,
            laid_by: self.laid_by,
        })
    }

    /// Pours `other` into this pile: one item of both masses, this one's id
    /// and place, **dated as the older of the two**. A heap is as old as
    /// the oldest matter in it: fresh berries poured on old ones do not
    /// make the old ones fresh, so a store cannot be kept young by topping
    /// it up (a mass-weighted date would allow just that), and the date
    /// stays exact, never rounded. Gives `other` back, untouched, when the
    /// materials differ, one of them is folded into a hollow (a thing of
    /// its own, no pile) or the mass would overflow.
    ///
    /// # Errors
    /// `other` itself, when it cannot be merged.
    pub fn merge(&mut self, other: Item) -> Result<(), Item> {
        if other.material != self.material
            || other.hollow_ml > 0
            || self.hollow_ml > 0
            || other.within != self.within
        {
            return Err(other);
        }
        let Some(mass) = self.mass_g.checked_add(other.mass_g) else {
            return Err(other);
        };
        self.mass_g = mass;
        self.made = self.made.min(other.made);
        Ok(())
    }
}

/// What a body can do with an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemAct {
    /// Take it off the ground.
    PickUp,
    /// Lay it on the ground.
    Drop,
    /// Take it in hand.
    Hold,
    /// Put it away, out of the hand.
    Stow,
    /// Eat it.
    Eat,
}

/// Why an act on an item was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// No such body or item.
    Unknown,
    /// Not on the body's tile nor next to it.
    OutOfReach,
    /// The body does not have it.
    NotCarried,
    /// It would exceed what the body can carry.
    TooHeavy,
    /// It is not food.
    NotFood,
    /// No running water there to drink.
    NotWater,
    /// Nothing of that crop is on the plant now.
    NothingRipe,
    /// The food has spoiled.
    Spoiled,
    /// The body can eat no more: its stomach is full (lot 1b, 22 December
    /// 2026; before, its reserve full or the day's ceiling eaten).
    Sated,
    /// Its arms hold other things than those of the gesture (D57, amended
    /// 28 November 2026, the project lead: "with full arms the hands are
    /// not free; one cannot do an action").
    HandsFull,
}

/// What a body that stopped for good short of its target sees barring
/// its way (D32): only what lies right ahead of it, never what it could
/// not see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Blockage {
    /// Water too deep to walk through.
    Water,
    /// The cliff.
    Rock,
    /// Nothing it may not enter right ahead, yet no way it can see.
    NoWay,
}

/// What a pilot (player or, later, NPC brain) asks a body to do (D20).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Intention {
    /// Walk to a tile.
    MoveTo {
        /// The body that should walk.
        body: BodyId,
        /// Where to.
        target: Pos,
        /// What a step onto a tile it sees burning costs its walk, in the
        /// walk's units (10 a tile of the reference ground): its mind's
        /// price of a burn as it learnt or was told it, against its price
        /// of a tile walked (block 4, 16 December 2026). 0 for one who
        /// knows nothing of it, or a player's pilot.
        #[serde(default)]
        heed: u32,
    },
    /// Eat an item within reach on the ground, or carried.
    Eat {
        /// Who.
        body: BodyId,
        /// What.
        item: ItemId,
    },
    /// Take an item off the ground within reach: into the hand if it is
    /// empty, otherwise carried.
    PickUp {
        /// Who.
        body: BodyId,
        /// What.
        item: ItemId,
    },
    /// Lay a carried item on the body's tile.
    Drop {
        /// Who.
        body: BodyId,
        /// What.
        item: ItemId,
    },
    /// Give a young one standing within reach the food `item` to eat
    /// (D58, amended 26 November 2026: the young are seen, not their
    /// stomach): `item` carried by the body, or lying, or kept in a
    /// store, within its reach; the young eats it as by [`Intention::Eat`],
    /// as much as its own room for food allows. A gesture of the
    /// simulation's own (the brains'); no client asks it.
    Feed {
        /// Who gives.
        body: BodyId,
        /// Who eats.
        young: BodyId,
        /// What.
        item: ItemId,
    },
    /// Give the infant `infant` to `carrier` to carry and nurse (D56,
    /// amended 27 November 2026): an infant nobody carries, lying within
    /// the body's reach, or one the body carries itself; `carrier` the
    /// body itself or one standing within its reach, neither an infant
    /// nor carried. Refused without a word otherwise: who asked looks at
    /// the infant again. A gesture of the simulation's own (the brains');
    /// no client asks it.
    Carry {
        /// Who gives, or takes up.
        body: BodyId,
        /// The infant.
        infant: BodyId,
        /// Who carries it from now on.
        carrier: BodyId,
    },
    /// Turn to `other` for the act for two ([`desire`], the appreciation's
    /// lot 4a): two grown bodies, awake, within reach of each other; the
    /// world asks neither sex, nor desire, nor marriage. The other turned
    /// to the body already, the act begins and lasts the content's
    /// minutes; else the other perceives it and answers by the same
    /// order, or does not. Refused without a word otherwise. A gesture of
    /// the simulation's own (the brains'); no client asks it, and none is
    /// told of it.
    Embrace {
        /// Who turns.
        body: BodyId,
        /// To whom.
        other: BodyId,
    },
    /// Take a carried item in hand; what was in hand is carried instead.
    Hold {
        /// Who.
        body: BodyId,
        /// What.
        item: ItemId,
    },
    /// Put the item in hand away, among what is carried.
    Stow {
        /// Who.
        body: BodyId,
        /// What.
        item: ItemId,
    },
    /// Drink from running water (a river, a ford, a brook) on the
    /// body's tile or next to it: thirst is quenched at once.
    Drink {
        /// Who.
        body: BodyId,
        /// The tile of water.
        at: Pos,
    },
    /// Lie down and sleep where one stands.
    Sleep {
        /// Who.
        body: BodyId,
    },
    /// Wake up.
    Wake {
        /// Who.
        body: BodyId,
    },
    /// Development only (the server accepts it only when started with
    /// `--dev`): stand at once on the walkable tile nearest `target`,
    /// within `TELEPORT_REACH`, to explore the map quickly. Refused when
    /// there is none.
    Teleport {
        /// Who.
        body: BodyId,
        /// Where to.
        target: Pos,
    },
    /// Walk behind another body (D56): set off on the way `leader` is
    /// walking when it walks and stands within [`FOLLOW_TILES`] of the
    /// follower, its route taken whole; otherwise walk to `target` as
    /// [`Intention::MoveTo`] would. A walk of the simulation's own (the
    /// brains' groups); no client asks it.
    Follow {
        /// Who walks behind.
        body: BodyId,
        /// Whom it walks behind.
        leader: BodyId,
        /// Where to, when the leader is not walking within reach.
        target: Pos,
    },
    /// Gather by hand the crop giving `gives` from a tree or a plant
    /// within reach (D45): work that lasts, a pinch at a time, into an
    /// item carried, until the plant is bare, the body can carry no more,
    /// or another intention comes.
    Gather {
        /// Who.
        body: BodyId,
        /// The chunk of the tree or plant.
        chunk: ChunkPos,
        /// The tree or plant.
        source: crops::Source,
        /// The material gathered.
        gives: String,
        /// Where what is picked goes (D57, amended 20 December 2026): a
        /// hollow lying on the ground within its reach, or its arms
        /// (`None`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        into: Option<ItemId>,
    },
    /// Cut the tree `tree` of `chunk` within reach with the item `with`
    /// it carries, taken in hand (D57): a gesture of the content's
    /// minutes, whatever comes of it.
    Cut {
        /// Who.
        body: BodyId,
        /// The item it cuts with.
        with: ItemId,
        /// The chunk of the tree.
        chunk: ChunkPos,
        /// The tree.
        tree: trees::TreeKey,
        /// The part of the tree it cuts (amended 27 November 2026): its
        /// trunk when not said.
        #[serde(default)]
        part: hands::Part,
    },
    /// Fold the item `item` it carries (D57): a gesture of the content's
    /// minutes, whatever comes of it.
    Fold {
        /// Who.
        body: BodyId,
        /// The item folded.
        item: ItemId,
    },
    /// Put the item `item` it carries in the item `into` it carries (D57,
    /// amended 27 November 2026): a gesture of the content's minutes,
    /// whatever comes of it.
    PutIn {
        /// Who.
        body: BodyId,
        /// The item put.
        item: ItemId,
        /// The item it is put in.
        into: ItemId,
    },
    /// Take the item `item` out of the item it carries it lies in (D57,
    /// amended 27 November 2026): a gesture of the content's minutes,
    /// whatever comes of it.
    TakeOut {
        /// Who.
        body: BodyId,
        /// The item taken out.
        item: ItemId,
    },
    /// Strike the item `item` it carries with the item `with` it carries
    /// (D57, amended 27 November 2026): a gesture of the content's
    /// minutes, whatever comes of it.
    Strike {
        /// Who.
        body: BodyId,
        /// The item struck.
        item: ItemId,
        /// The item it is struck with.
        with: ItemId,
    },
    /// Lay the item `item` it carries on the item `on` lying within its
    /// reach (2 December 2026, the fire lived): a gesture of the
    /// content's minutes, whatever comes of it.
    LayOn {
        /// Who.
        body: BodyId,
        /// The item laid.
        item: ItemId,
        /// The item it is laid on.
        on: ItemId,
    },
    /// Lay the item `item` it carries against the standing tree `tree` of
    /// `chunk` within its reach (piece 3 of fire, 2 December 2026): the
    /// gesture "lay on", its target a trunk; a gesture of the content's
    /// minutes, whatever comes of it.
    LayAgainst {
        /// Who.
        body: BodyId,
        /// The item laid.
        item: ItemId,
        /// The chunk of the tree.
        chunk: ChunkPos,
        /// The tree.
        tree: trees::TreeKey,
    },
    /// Pull at a branch of the standing tree `tree` of `chunk` within its
    /// reach with the bare hands (piece 3 of fire, 2 December 2026): a
    /// gesture of the content's minutes, whatever comes of it.
    BreakOff {
        /// Who.
        body: BodyId,
        /// The chunk of the tree.
        chunk: ChunkPos,
        /// The tree.
        tree: trees::TreeKey,
    },
    /// Put the water of the drinking place `from`, on the body's tile
    /// or next to it, in the thing `into`, carried or lying within reach
    /// (D57, amended 29 November 2026): the gesture "put in", done with
    /// water.
    PutWater {
        /// Who.
        body: BodyId,
        /// The tile of water.
        from: Pos,
        /// The thing the water is put in.
        into: ItemId,
    },
    /// Drink from the hollow `hollow`, carried or lying within reach
    /// (amended 29 November 2026).
    DrinkFrom {
        /// Who.
        body: BodyId,
        /// The hollow drunk from.
        hollow: ItemId,
    },
}

impl Intention {
    /// A walk of `body` to `target` that heeds nothing burning
    /// ([`Intention::MoveTo`]'s `heed` 0): a player's, or one whose mind
    /// knows nothing of the burn, until the brain's weighing sets it.
    #[must_use]
    pub fn move_to(body: BodyId, target: Pos) -> Self {
        Self::MoveTo {
            body,
            target,
            heed: 0,
        }
    }
}

impl Intention {
    /// The act on an item it asks for, and the item, if it is one.
    #[must_use]
    pub fn item_act(&self) -> Option<(ItemAct, ItemId)> {
        match *self {
            Intention::Eat { item, .. } | Intention::Feed { item, .. } => {
                Some((ItemAct::Eat, item))
            }
            Intention::PickUp { item, .. } => Some((ItemAct::PickUp, item)),
            Intention::Drop { item, .. } => Some((ItemAct::Drop, item)),
            Intention::Hold { item, .. } => Some((ItemAct::Hold, item)),
            Intention::Stow { item, .. } => Some((ItemAct::Stow, item)),
            _ => None,
        }
    }

    /// The body it is for.
    pub fn body(&self) -> BodyId {
        match *self {
            Intention::MoveTo { body, .. }
            | Intention::Eat { body, .. }
            | Intention::Feed { body, .. }
            | Intention::Carry { body, .. }
            | Intention::Embrace { body, .. }
            | Intention::PickUp { body, .. }
            | Intention::Drop { body, .. }
            | Intention::Hold { body, .. }
            | Intention::Stow { body, .. }
            | Intention::Drink { body, .. }
            | Intention::Sleep { body }
            | Intention::Wake { body }
            | Intention::Teleport { body, .. }
            | Intention::Follow { body, .. }
            | Intention::Gather { body, .. }
            | Intention::Cut { body, .. }
            | Intention::Fold { body, .. }
            | Intention::PutIn { body, .. }
            | Intention::TakeOut { body, .. }
            | Intention::Strike { body, .. }
            | Intention::LayOn { body, .. }
            | Intention::LayAgainst { body, .. }
            | Intention::BreakOff { body, .. }
            | Intention::PutWater { body, .. }
            | Intention::DrinkFrom { body, .. } => body,
        }
    }
}

/// How far ahead of a body that stopped for good it looks for what bars
/// its way, in millimetres ([`Event::BodyBlocked`]): it stops 30 cm short
/// of the first tile it may not enter, or a quarter of a tile when it could
/// not set off at all.
const BLOCKAGE_REACH_MM: i64 = 1500;

/// How many of the last bodies dead the world keeps as they were
/// ([`World::fallen`]): more than ever die in one tick.
pub const FALLEN_KEPT: usize = 64;

/// How far from the asked tile a teleport looks for walkable ground.
pub const TELEPORT_REACH: i32 = 64;

/// Something that happened in the world during a tick.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A new day began.
    DayStarted {
        /// The day that just started (days count from 1).
        day: u64,
    },
    /// A new season began, at the dawn of its first day (D09).
    SeasonStarted {
        /// The year it belongs to (years count from 1).
        year: u64,
        /// Which.
        season: Season,
    },
    /// A body set off along a route of straight segments.
    BodyWalks {
        /// Who.
        body: BodyId,
        /// Where it starts from.
        from: FinePos,
        /// The waypoints, nearest first, the last being the destination.
        route: Vec<FinePos>,
        /// Its nominal speed, on the reference terrain.
        speed_cm_per_s: u32,
    },
    /// A body stepped onto another tile.
    BodyMoved {
        /// Who.
        body: BodyId,
        /// The tile it now stands on.
        to: Pos,
        /// Exactly where.
        at: FinePos,
        /// Waypoints still ahead of it.
        remaining: usize,
    },
    /// A body stopped walking: arrived, or nothing left to walk.
    BodyStopped {
        /// Who.
        body: BodyId,
        /// Where.
        at: FinePos,
    },
    /// A walk could not start (unknown body, impassable or unreachable target).
    MoveRefused {
        /// Who.
        body: BodyId,
        /// Where it wanted to go.
        target: Pos,
        /// What it sees barring its way, as for [`Event::BodyBlocked`]: a
        /// new order that cannot even set off says why (D32); no way seen
        /// for an unknown body or a teleport with nowhere to land.
        reason: Blockage,
    },
    /// A body that walked straight for want of a way stopped for good
    /// short of its target: it looked again and found no way, and could
    /// get no nearer (D32). Told to its pilot alone.
    BodyBlocked {
        /// Who.
        body: BodyId,
        /// Where it stands.
        at: FinePos,
        /// Where it was going.
        target: Pos,
        /// What it sees barring its way.
        reason: Blockage,
    },
    /// A body ordered to lie down did not: another lies on its tile
    /// (D70, the place a body takes; a carried infant lies with its
    /// carrier). It stands where it is.
    PlaceTaken {
        /// Who.
        body: BodyId,
        /// The tile taken.
        at: Pos,
    },
    /// A sleeper woke when a body near it lay down, got up or took a step
    /// (D70).
    WokenBy {
        /// Who woke.
        body: BodyId,
        /// Who moved.
        by: BodyId,
        /// How far, in tiles (the greater distance on either axis; for a
        /// step, from the nearer of the tile left and the tile stepped
        /// onto).
        tiles: u32,
    },
    /// Night fell: cold rises until dawn.
    NightFell {
        /// The day it ends.
        day: u64,
    },
    /// The whole points of a body's gauges changed, or it fell asleep or
    /// woke. Once per body per tick as it fares, and at once when it
    /// drinks.
    ConditionChanged {
        /// Who.
        body: BodyId,
        /// (vitality, hunger, thirst, cold, fatigue, asleep).
        summary: (u32, u32, u32, u32, u32, bool),
    },
    /// A body ate a meal off an item: all of it, which is gone, or what
    /// it had room for ([`Condition::room_j`]), the rest staying.
    BodyAte {
        /// Who.
        body: BodyId,
        /// What.
        item: ItemId,
        /// When the thing eaten was made: its age as eaten, told here
        /// since a thing eaten whole is gone.
        made: Tick,
        /// Content id of its material.
        material: String,
        /// Grams eaten.
        grams: u32,
        /// Kilojoules they gave.
        energy_kj: u32,
    },
    /// A body drank: its fill at running water, its thirst gone; or
    /// from a hollow, as far as the hollow held (amended 29 November
    /// 2026; [`Event::DrankFrom`] follows and says how much).
    BodyDrank {
        /// Who.
        body: BodyId,
        /// The tile of water, or the tile of the hollow.
        at: Pos,
    },
    /// A body drank from a hollow (amended 29 November 2026), after the
    /// [`Event::BodyDrank`] of the same drink.
    DrankFrom {
        /// Who.
        body: BodyId,
        /// The hollow.
        hollow: ItemId,
        /// Where the hollow was.
        at: Pos,
        /// The millilitres drunk.
        ml: u32,
        /// The body carried the hollow; else it lay within its reach.
        carried: bool,
        /// The water was stale: nothing showed it to the body.
        stale: bool,
    },
    /// A put-in of water filled a hollow (amended 29 November 2026),
    /// before the [`Event::Gestured`] of the same gesture.
    WaterFilled {
        /// Who.
        body: BodyId,
        /// The hollow.
        hollow: ItemId,
        /// The millilitres that went in.
        ml: u32,
        /// The body carried the hollow; else it lay within its reach.
        carried: bool,
    },
    /// Water held in a hollow was lost (amended 29 November 2026).
    WaterLost {
        /// The millilitres gone.
        ml: u32,
        /// How.
        why: water::Lost,
    },
    /// Water kept in a hollow went stale this journée (amended 29
    /// November 2026): told to no body, for the vivarium's count.
    WaterStale {
        /// The hollow.
        hollow: ItemId,
        /// The millilitres it holds.
        ml: u32,
    },
    /// A drink was refused: the tile is out of reach, or no running water.
    DrinkRefused {
        /// Who.
        body: BodyId,
        /// The tile asked.
        at: Pos,
        /// Why.
        reason: Refusal,
    },
    /// An act on an item was refused.
    ActRefused {
        /// Who.
        body: BodyId,
        /// What it tried.
        act: ItemAct,
        /// On what.
        item: ItemId,
        /// Why.
        reason: Refusal,
    },
    /// What a body carries changed: in hand, carried, the load and the
    /// capacity in grams. Told to the pilot.
    InventoryChanged {
        /// Who.
        body: BodyId,
        /// In hand.
        held: Option<ItemId>,
        /// Carried, in order.
        carried: Vec<ItemId>,
        /// Grams carried in all.
        load_g: u32,
        /// Grams the body can carry.
        capacity_g: u32,
    },
    /// A body began to gather (D45). Seen by all.
    WorkStarted {
        /// Who.
        body: BodyId,
        /// What it gathers.
        gives: String,
    },
    /// A crop of `chunk` was picked (D45), and the chunk's version right
    /// after it: the fruit its tree shows may have changed (D48).
    CropPicked {
        /// Which chunk.
        chunk: ChunkPos,
        /// Its version now ([`World::chunk_version`]).
        version: ground::Version,
    },
    /// A body finished a gesture (D57): a cut, a fold or a put-in, on
    /// `item` (the tool it cut with, what it folded, what it put), and
    /// what came of it: a new item cut, the item folded into a hollow,
    /// the item (or the part of it that went) now in the hollow, nothing,
    /// or the item broken and lost (amended 27 November 2026). Seen by
    /// all.
    Gestured {
        /// Who.
        body: BodyId,
        /// The gesture.
        gesture: hands::Gesture,
        /// The tool it cut with, what it folded, or what it put.
        item: ItemId,
        /// What it was done on: the material folded or put, or the
        /// species of the tree cut (content ids).
        on: String,
        /// The thing it was put in, for a put-in.
        into: Option<ItemId>,
        /// The part of the tree cut, for a cut (amended 27 November
        /// 2026).
        part: Option<hands::Part>,
        /// What came of it, if anything.
        gave: Option<ItemId>,
        /// The thing folded broke: it is gone.
        broke: bool,
    },
    /// A piece of bark was lifted off a trunk (D57, amended 28 November
    /// 2026): the trunk wears one less where the hands reach, its wood
    /// untouched. Seen by all.
    BarkLifted {
        /// Who.
        body: BodyId,
        /// The chunk of the tree.
        chunk: ChunkPos,
        /// The tree.
        tree: trees::TreeKey,
        /// The pieces of bark its trunk still wears where the hands reach.
        left: u32,
        /// Its chunk's version right after it.
        version: ground::Version,
    },
    /// An edge bit the living wood of a trunk (D57, amended 27 November
    /// 2026): chips fell and the tree's notch deepened. Seen by all.
    TreeBitten {
        /// Who.
        body: BodyId,
        /// The chunk of the tree.
        chunk: ChunkPos,
        /// The tree.
        tree: trees::TreeKey,
        /// The chips that fell, in grams.
        chips_g: u32,
        /// The section of its trunk cut through now, in square
        /// millimetres, by whoever cut.
        notch_mm2: u32,
        /// The whole section of its trunk.
        section_mm2: u32,
        /// Its chunk's version right after it.
        version: ground::Version,
    },
    /// A tree fell, its trunk cut through (D57, amended 27 November
    /// 2026): it stands no more, for good. Seen by all.
    TreeFell {
        /// Who gave the last cut.
        body: BodyId,
        /// The chunk of the tree.
        chunk: ChunkPos,
        /// The tree.
        tree: trees::TreeKey,
        /// Where it stood.
        at: FinePos,
        /// Its species (a content id).
        species: String,
        /// How thick its trunk was, in millimetres.
        trunk_mm: u32,
        /// The log it left, in grams.
        log_g: u32,
        /// Its chunk's version right after it.
        version: ground::Version,
    },
    /// A body could not begin a gesture (D57). Told to the pilot.
    GestureRefused {
        /// Who.
        body: BodyId,
        /// The gesture.
        gesture: hands::Gesture,
        /// Why.
        reason: Refusal,
    },
    /// A body stopped gathering, and what it gathered. Seen by all.
    WorkStopped {
        /// Who.
        body: BodyId,
        /// What it gathered.
        gives: String,
        /// How much, in grams.
        grams: u32,
        /// Why it stopped.
        why: WorkEnd,
    },
    /// A body could not begin to gather. Told to the pilot.
    GatherRefused {
        /// Who.
        body: BodyId,
        /// What it would have gathered.
        gives: String,
        /// Why not.
        reason: Refusal,
    },
    /// Food spoiled and is gone (D16, D45), wherever it was: on the
    /// ground, carried. Told when the day starts.
    Spoiled {
        /// The item.
        item: ItemId,
        /// Its material.
        material: String,
        /// Its grams.
        grams: u32,
        /// Who carried it, if anyone.
        holder: Option<BodyId>,
    },
    /// What a body holds in hand changed. Seen by all.
    BodyHolds {
        /// Who.
        body: BodyId,
        /// The item in hand now, if any.
        item: Option<ItemId>,
    },
    /// An item appeared on the ground: laid, left by a death, spilt from
    /// a torn hollow, the rest of a heap a handful was taken from.
    ItemAdded {
        /// Which.
        item: ItemId,
        /// Content id of its material.
        material: String,
        /// Its mass, in grams.
        mass_g: u32,
        /// Where.
        at: Pos,
        /// Its chunk's version right after it ([`World::chunk_version`]).
        version: ground::Version,
        /// The body it left or that moved it (N1, 10 December 2026: every
        /// move names the person); `None`: the world's own.
        by: Option<BodyId>,
    },
    /// Food laid on a tile joined the heap lying there of the same food
    /// going spoiled the same journée, whoever laid that heap (N1, 10
    /// December 2026: one way of setting a thing down; D58's heaps, at the
    /// hearth as anywhere; D80 amended 27 December 2026: a heap takes what
    /// any hand lays on it): the item laid is no more.
    Joined {
        /// The item laid.
        item: ItemId,
        /// The heap that took it in.
        into: ItemId,
        /// Content id of its material.
        material: String,
        /// The grams laid.
        laid_g: u32,
        /// The heap's grams now.
        mass_g: u32,
        /// The tile.
        at: Pos,
        /// Its chunk's version right after it ([`World::chunk_version`]).
        version: ground::Version,
        /// Who laid it.
        by: BodyId,
    },
    /// A thing lying is lighter where it lies (N1, 10 December 2026): a
    /// bite eaten from it, a handful taken from a heap.
    ItemChanged {
        /// Which.
        item: ItemId,
        /// Content id of its material.
        material: String,
        /// Its grams now.
        mass_g: u32,
        /// The grams it lost.
        lost_g: u32,
        /// Where it lies.
        at: Pos,
        /// Its chunk's version right after it ([`World::chunk_version`]).
        version: ground::Version,
        /// Who ate or took.
        by: Option<BodyId>,
    },
    /// A body was burnt this minute (the burn, D62 amended 2 December
    /// 2026): standing where something burns, or holding a thing burnt
    /// down to its hand, which it let go.
    Burnt {
        /// Who.
        body: BodyId,
        /// The tile it was burnt on.
        at: Pos,
        /// In flames, else embers.
        flames: bool,
        /// The thing burnt down to its hand, let go at its feet.
        held: Option<ItemId>,
        /// Something burnt under its feet.
        under: bool,
        /// It was asleep: the pain woke it.
        asleep: bool,
    },
    /// An item is gone from the ground: picked up, eaten whole, spoiled,
    /// burnt.
    ItemRemoved {
        /// Which.
        item: ItemId,
        /// Where it was.
        at: Pos,
        /// Its chunk's version right after it ([`World::chunk_version`]).
        version: ground::Version,
        /// Who took or ate it (N1); `None`: the world's own.
        by: Option<BodyId>,
    },
    /// A natural item taken comes back to its place by its rule's law
    /// (the dead wood, block 2, lot B1): the ground's own again, lying
    /// there as before it was taken.
    CameBack {
        /// Which: the natural item's id, as before it was taken.
        item: ItemId,
        /// Content id of its material.
        material: String,
        /// Its mass, in grams.
        mass_g: u32,
        /// Where.
        at: Pos,
        /// Its chunk's version right after it ([`World::chunk_version`]).
        version: ground::Version,
    },
    /// A child was born where its mother stood, carried by her (D49).
    BodyBorn {
        /// The newborn.
        body: BodyId,
        /// Its mother.
        mother: BodyId,
        /// Its father: the man of the act (D49, amended 29 December 2026).
        father: BodyId,
        /// Where.
        at: Pos,
    },
    /// A body turned to another within its reach for the act for two
    /// ([`desire`]): perceived by that one alone. Never sent to a client.
    EmbraceAsked {
        /// Who turned.
        body: BodyId,
        /// To whom.
        of: BodyId,
    },
    /// The act for two ended ([`desire`]): felt by the two. Never sent to
    /// a client; the vivarium counts it.
    Embraced {
        /// Who turned first.
        body: BodyId,
        /// Who answered.
        with: BodyId,
        /// What it calmed of each body's desire, per mille: `body`'s,
        /// then `with`'s; none for a body the other's sex does not wake.
        calmed: (u32, u32),
        /// Where.
        at: Pos,
    },
    /// A pregnant woman grew weak and lost the child (D49).
    PregnancyLost {
        /// Who.
        mother: BodyId,
        /// Where she stood.
        at: Pos,
    },
    /// Two bodies became spouses (D49).
    Coupled {
        /// The one whose daily hour it was.
        a: BodyId,
        /// The nearest it could take.
        b: BodyId,
    },
    /// A spouse believes the other dead, or, back, finds the other holds
    /// it no more (D49, amended 7 December 2026; before, two spouses apart
    /// too long parted): its link undone ([`World::unlink`]). Sent by the
    /// driver that undoes it, never by the world's tick.
    Parted {
        /// Whose link was undone.
        a: BodyId,
        /// The spouse it held.
        b: BodyId,
    },
    /// A body fell ill (D49, amended 26 November 2026).
    FellIll {
        /// Who.
        body: BodyId,
        /// Of what.
        ailment: Ailment,
        /// Where it stood.
        at: Pos,
    },
    /// A body caught an ailment, silent until its signs show
    /// (`FellIll`, D68): for the measures, never for a brain.
    Infected {
        /// Who.
        body: BodyId,
        /// Of what.
        ailment: Ailment,
        /// By what road.
        route: Route,
        /// From whom, by the breath.
        source: Option<Source>,
        /// The day its signs show.
        onset_day: i64,
    },
    /// An episode of illness ended, healed or dead (D49, amended 26
    /// November 2026); a death comes after, as `BodyDied`.
    IllnessEnded {
        /// Who.
        body: BodyId,
        /// Of what.
        ailment: Ailment,
        /// Whether it killed.
        died: bool,
        /// Its reserve left, in percent of its whole.
        reserve_percent: u32,
        /// Its age, in thousandths of an age-year.
        age_milli: u64,
        /// Whether it dried while its signs showed (D68, amended 3
        /// December 2026).
        dry: bool,
    },
    /// A body died; it is now a corpse item.
    BodyDied {
        /// Who.
        body: BodyId,
        /// Of what.
        cause: Death,
        /// Where.
        at: Pos,
        /// The corpse.
        corpse: ItemId,
    },
    /// What a body thinks as it decides how to go on toward where it was
    /// sent (D32), about the place `at`: where it goes, or where it
    /// stands. Told to its pilot alone.
    BodyThinks {
        /// Who.
        body: BodyId,
        /// What.
        thought: Thought,
        /// About where.
        at: FinePos,
    },
}

/// A body's thought as it decides how to go on (D32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Thought {
    /// No way here: it walks along the obstacle, to that side.
    Skirting {
        /// Which way, as it faces its target.
        side: Side,
    },
    /// It sees a way on and takes it.
    WaySeen,
    /// It sees no way and stops: it does not know where to go.
    NoWay,
}

/// One walk planned, as the vivarium's measure reads it (lesson 6 of
/// the paths, 8 December 2026; [`World::note_plans`]). Read by no rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanNote {
    /// Who set off.
    pub body: BodyId,
    /// On a new order; else looking again from where it stopped.
    pub ordered: bool,
    /// How the plan was had: `step` (the straight step, no search),
    /// `kept` (read back: the same plan made lately) or `searched`.
    pub how: &'static str,
    /// What it set off on: `path`, `past`, `skirt`, `straight` or
    /// `give_up`.
    pub plan: &'static str,
    /// The tiles its searches expanded, as counted against the cap.
    pub work: u32,
    /// Tiles to the target on the longer axis.
    pub tiles: u32,
    /// The target was in its sight.
    pub in_sight: bool,
}

/// The walks planned lately ([`World::plan_walk`]): a plan is a pure
/// answer of where the body stands (to the millimetre), where it is in
/// skirting, the legs it went, its target and its sight, over a ground
/// that changes only when a tree falls (the terrain is the map's, the
/// trunks the seed's less those felled). A plan asked again from the same
/// place toward the same target is read back, the same route and the
/// same work counted, rather than searched again; all are forgotten when
/// a tree falls or the content changes. Held in [`PLAN_SLOTS`] slots, a
/// plan in the slot of its key, the last asked kept.
#[derive(Debug, Clone, Default)]
struct Plans {
    /// The fellings counted when these were planned.
    fellings: u64,
    slots: Vec<Option<(PlanKey, Plan, u32)>>,
}

/// What a plan is the answer of ([`Plans`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PlanKey {
    from: FinePos,
    skirted: Skirted,
    went: Vec<Pos>,
    target: Pos,
    sight: i32,
}

/// The slots of [`Plans`].
const PLAN_SLOTS: usize = 16_384;

/// Who asks a search ([`World::way_searched`], the measure of
/// [`ground::Ground::ways_asked`]): a walk set off, a brain's look at a
/// way in its sight, a carer's leash ([`World::way_planned`]).
const WAY_WALK: usize = 0;
const WAY_LOOK: usize = 1;
const WAY_LEASH: usize = 2;

impl Plans {
    /// The slot of `key`.
    fn slot(key: &PlanKey) -> usize {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        usize::try_from(hasher.finish() % PLAN_SLOTS as u64).unwrap_or(0)
    }

    /// Forgets the plans kept unless planned over the ground of
    /// `fellings`.
    fn settle(&mut self, fellings: u64) {
        if fellings != self.fellings {
            self.slots.clear();
            self.fellings = fellings;
        }
    }

    /// The plan kept for `key`, over the ground [`Plans::settle`]d on.
    fn get(&self, key: &PlanKey) -> Option<(Plan, u32)> {
        match self.slots.get(Self::slot(key)) {
            Some(Some((k, plan, work))) if k == key => Some((plan.clone(), *work)),
            _ => None,
        }
    }

    /// Keeps `plan`, the answer of `key`.
    fn keep(&mut self, key: PlanKey, plan: &Plan, work: u32) {
        if self.slots.is_empty() {
            self.slots.resize_with(PLAN_SLOTS, || None);
        }
        let slot = Self::slot(&key);
        self.slots[slot] = Some((key, plan.clone(), work));
    }
}

/// Where a body is in skirting an obstacle for its current order (D32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
enum Skirted {
    /// It has not skirted.
    #[default]
    Not,
    /// It walked along the obstacle and looks once more on arriving.
    Along,
    /// It saw a way on from there and took it: it skirts no more.
    Beyond,
}

/// How a body sets off ([`World::plan_walk`]).
#[derive(Debug, Clone)]
enum Plan {
    /// Along a way found to the target.
    Path(Vec<FinePos>),
    /// Along a way found past the obstacle on its line, the target kept.
    Past(Vec<FinePos>),
    /// Along the obstacle, to look once more from there.
    Skirt(Vec<FinePos>, Side),
    /// Straight toward the target; `true` when that is a way seen on
    /// looking once more after skirting.
    Straight(Vec<FinePos>, bool),
    /// Nowhere: it skirted once and sees no way.
    GiveUp,
}

/// The lane of a path search: the players' (bodies with a pilot) or the
/// others' (NPCs, animals), each with its share of the work (D32).
const PLAYERS: usize = 0;
const OTHERS: usize = 1;

/// The path searches waiting for their turn (D32): two lanes, players'
/// and others', each served in the order its searches came; a body has
/// one search waiting at most. The cap counts the tiles searches expand,
/// not the searches: one refused at once costs next to nothing.
#[derive(Debug, Clone, Default)]
struct Searches {
    /// Per lane, by arrival: the body and its order's target, or `None`
    /// for a body looking again.
    lanes: [BTreeMap<u64, (BodyId, Option<Pos>)>; 2],
    /// The lane and place of each body's waiting search.
    waiting: BTreeMap<BodyId, (usize, u64)>,
    /// The next place in a lane: arrivals only ever grow.
    next: u64,
    /// Work spent past the last tick's allowance, repaid by the next.
    owed: u64,
}

impl Searches {
    /// Puts a body's search in its lane. A new order takes the place of
    /// the body's waiting search, if any, keeping its turn; a look again
    /// never displaces what waits.
    fn ask(&mut self, body: BodyId, order: Option<Pos>, lane: usize) {
        if let Some(&(lane, at)) = self.waiting.get(&body) {
            if order.is_some() {
                self.lanes[lane].insert(at, (body, order));
            }
            return;
        }
        let at = self.next;
        self.next += 1;
        self.lanes[lane].insert(at, (body, order));
        self.waiting.insert(body, (lane, at));
    }

    /// The search at the head of a lane, taken out of it.
    fn pop(&mut self, lane: usize) -> Option<(BodyId, Option<Pos>)> {
        let (_, (body, order)) = self.lanes[lane].pop_first()?;
        self.waiting.remove(&body);
        Some((body, order))
    }
}

/// The world state: time, ground, bodies, things on the ground.
///
/// Read back from a snapshot through `Stored`, which rebuilds what is
/// derived from the rest (the bodies by chunk) and is never written.
#[derive(Debug, Clone, serde::Serialize)]
pub struct World {
    calendar: Calendar,
    tick: Tick,
    /// The game time at a tick, kept as the tick moves: read thousands of
    /// times a tick ([`World::time`]). Derived, never written.
    #[serde(skip)]
    now: (Tick, GameTime),
    /// Whether bodies are born, couple and die of illness and old age
    /// (lot 3 C, D49): off in the game, on in the vivarium alone. A world
    /// saved before it has it off.
    #[serde(default)]
    life: bool,
    /// What the life rule's dice are thrown with besides the map's seed
    /// ([`World::set_life_seed`]): the vivarium's run seed, so two runs
    /// on the same land fall ill, conceive and die apart. Never saved:
    /// the game's worlds do not live (D49), and 0 throws the map's dice
    /// alone, as before.
    #[serde(skip)]
    life_seed: u64,
    /// Shared, never changed once made: copying the world (to save it on
    /// another thread) and the network's view of the ground take a handle,
    /// not the tiles.
    #[serde(serialize_with = "write_map")]
    map: Arc<Map>,
    /// Every body, in id order: ids only ever grow. A body is found by its
    /// number ([`World::body`], `body_at`), never by a scan.
    bodies: Vec<Body>,
    /// Where each body is in `bodies`, by its number (lot 2 of the
    /// tables, 8 December 2026: the halving cost a run 0.4 % of its
    /// instructions). Derived: rebuilt on load.
    #[serde(skip)]
    body_at: table::ById<BodyId, u32>,
    next_body: u32,
    /// The items a body has touched, made or let fall: stored, by id. The
    /// ground's own (dead wood, pebbles) are made per chunk and never
    /// stored ([`items`]). Written as the list it always was, in id order.
    #[serde(serialize_with = "write_items")]
    items: table::ById<ItemId, Item>,
    next_item: u64,
    /// Whether the ground drops natural items ([`items`]); false for worlds
    /// made before them, whose scattered items are all in `items`.
    natural: bool,
    /// What men changed, chunk by chunk (D28, lightness plan D2): the
    /// natural items taken off the ground (they do not come back), and,
    /// when felling, planting and building come, the trees felled and
    /// planted and what was built. Absent for a chunk as the seed made it.
    /// Stored per chunk beside the snapshot, never in it: a checkpoint
    /// writes only the chunks whose version moved. Shared with the copy
    /// handed to the storage thread, copied only when changed.
    #[serde(skip)]
    changes: table::ByChunk<Arc<changes::ChunkChanges>>,
    /// The bodies standing in each chunk, ids in order: kept as bodies
    /// walk, teleport, appear and die, so the bodies of a place are a
    /// lookup, never a scan of them all (D39). Derived: rebuilt on load.
    #[serde(skip)]
    by_chunk: BTreeMap<ChunkPos, Vec<BodyId>>,
    /// The stored items lying in each chunk, each with its tile: kept as
    /// items are laid, taken, dropped and eaten, so the items of a place
    /// are a lookup (D39), and the things near a body's hands are read by
    /// their tile before the item (lesson 3, 7 December 2026: every item
    /// of the chunk was found again to learn where it lies). Derived:
    /// rebuilt on load.
    #[serde(skip)]
    ground: table::ByChunk<BTreeMap<ItemId, Option<Pos>>>,
    /// Of `ground`, the items that are food, by chunk (lesson 2 bis, 7
    /// December 2026): a look for food reads these, never the flakes, cut
    /// pieces and hollows piling up at a camp. Kept with `ground`, by
    /// [`World::food_materials`]. Derived: rebuilt with the content.
    #[serde(skip)]
    food_ground: table::ByChunk<BTreeSet<ItemId>>,
    /// The content's materials that are food: what `food_ground` keeps.
    /// Set with the content ([`World::take_content`]), never persisted;
    /// `None` before (a world made without content, for the tests): then
    /// every item laid is told as food lying, for the caller to sort.
    #[serde(skip)]
    food_materials: Option<BTreeSet<String>>,
    /// Of `ground`, the items whose material is gone after some journées
    /// lying (`gone_days`, the corpse today), by
    /// [`World::gone_materials`] (keep what is read, 7 December 2026):
    /// what the dawn's rot reads, where it read every item of the world
    /// (18,850 by journée 192, seed 611) to find a corpse or two.
    /// Derived: rebuilt with the content.
    #[serde(skip)]
    perishing: BTreeSet<ItemId>,
    /// The content's materials gone after some journées lying: what
    /// `perishing` keeps. Set with the content, never persisted; `None`
    /// before, when the rot reads every item.
    #[serde(skip)]
    gone_materials: Option<BTreeSet<String>>,
    /// Each body's ticks of toil since the day began and the fatigue it
    /// felt over them, summed, in points (D61): what the day's effort
    /// cost, read by its mind at nightfall ([`World::effort_today`]).
    /// Never stored: a world loaded mid-day counts from then.
    #[serde(skip)]
    effort: Efforts,
    /// The content's spawn rules the natural items follow, set with the
    /// kinds of tree ([`World::take_content`]). Never persisted.
    #[serde(skip)]
    spawns: Vec<content::Spawn>,
    /// Intentions received since the last tick, applied in order at the
    /// start of the next one. Never persisted: a restart drops them.
    #[serde(skip)]
    pending: Vec<Intention>,
    /// The acts for two under way ([`desire`]). Never persisted: a
    /// restart drops them.
    #[serde(skip)]
    embracing: Vec<desire::Embracing>,
    /// Whether the bodies' size, burn and pace must be set again before
    /// the day's first tick ([`World::grow`]): raised whenever what they
    /// follow may have changed between two days (a body added, carried,
    /// set down, orphaned or dead; a pregnancy; the life rule; the
    /// content; a load). Never persisted: a loaded world grows at once.
    #[serde(skip)]
    grow_due: bool,
    /// Each body's own hour of the day's draws, by its place among the
    /// bodies, with the body, dice and ticks a day it was drawn for
    /// ([`World::own_hour_at`], lesson 5). Never persisted: drawn again.
    #[serde(skip)]
    hours: Vec<Option<(BodyId, u64, u64, u64)>>,
    /// The path searches waiting for their turn, orders and looks again,
    /// in two lanes ([`Searches`], D32). Never persisted, as `pending`.
    #[serde(skip)]
    searches: Searches,
    /// The walks planned and their searches' outcomes
    /// ([`World::path_searches`]): a count for the vivarium's measure,
    /// read by no rule. Never persisted.
    #[serde(skip)]
    path_searches: [u64; 4],
    /// The walks planned this tick, one note each, when the vivarium
    /// asked for them ([`World::note_plans`]): a measure, read by no rule.
    /// Never persisted.
    #[serde(skip)]
    plan_notes: Option<Vec<PlanNote>>,
    /// The walks planned lately, kept while no tree falls ([`Plans`]).
    /// Never persisted: planned again, the same.
    #[serde(skip)]
    plans: Plans,
    /// The wall time the walks' searches took ([`World::path_nanos`]),
    /// in nanoseconds: a measure, never kept.
    #[serde(skip)]
    path_nanos: u64,
    /// The bodies a player pilots, as the server last told
    /// ([`World::set_piloted`]): their searches go in the players' lane.
    /// Never persisted.
    #[serde(skip)]
    piloted: BTreeSet<BodyId>,
    /// Where each mind holds its home, as the brains last told
    /// ([`World::set_homes`]): the soil an illness fouls (D49, amended 26
    /// November 2026). Never persisted.
    #[serde(skip)]
    homes: BTreeMap<BodyId, Pos>,
    /// The campement of each mind's home and its fire, as the brains last
    /// told ([`World::set_camps`], D64): the hearth's key for the
    /// weddings and the contagion. Never persisted.
    #[serde(skip)]
    camps: BTreeMap<BodyId, (u32, Pos)>,
    /// The things some mind remembers, as the brains last told
    /// ([`World::set_remembered`], block 2, lot B1): a piece of dead wood
    /// laid goes back into the ground once none does, out of every camp.
    /// `None`: never told (no brains run this world): nothing goes back.
    /// Never persisted.
    #[serde(skip)]
    remembered: Option<BTreeSet<ItemId>>,
    /// The last bodies dead, as they were when they died, the latest last,
    /// [`FALLEN_KEPT`] at most: who they were kin of is read after they
    /// left the world ([`World::fallen`], amended 30 November 2026). Never
    /// persisted.
    #[serde(skip)]
    fallen: VecDeque<Body>,
    /// The corpses lying, by item: whose body each is (7 December 2026).
    /// One rotted leaves its bones in [`World::remains`].
    #[serde(default)]
    corpses: BTreeMap<ItemId, BodyId>,
    /// Where the bones of each body whose corpse rotted lie (7 December
    /// 2026), and the tick they weather away: one cycle after the death
    /// (the corpse's `bones_seasons`; bones in the open are gone in years,
    /// Behrensmeyer 1978). One small entry a death, until then. Written as
    /// it always was, the place alone ([`write_remains`]).
    #[serde(default, serialize_with = "write_remains")]
    remains: BTreeMap<BodyId, (Pos, Tick)>,
    /// The body-nights slept at each place, in thousandths, fading day by
    /// day (D49, amended 26 November 2026: a camp long slept at fouls).
    /// Only places worth a body-night are kept: never the whole map.
    /// Absent from a snapshot when none.
    #[serde(
        serialize_with = "write_fouling",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    fouling: BTreeMap<(i32, i32), u64>,
    /// The hearths as counted at dawn, for the day's draws of illness.
    /// Never persisted: counted again.
    #[serde(skip)]
    hearths: illness::Hearths,
    /// What each body breathed of the sick near since its last draw (D68).
    /// Never persisted, as the hearths.
    #[serde(skip)]
    breath: illness::Breath,
    /// Who drank stale water, and the journée (D49, amended 29 November
    /// 2026). Never persisted, as the cold nights.
    #[serde(skip)]
    drank_stale: water::DrankStale,
    /// The content's kinds of tree, the trees of a chunk are placed with
    /// ([`World::trees_in`]); set by [`World::take_content`]. Never
    /// persisted: the trees are placed again, the same, from the map.
    #[serde(skip)]
    species: Vec<content::Species>,
    /// The content's rock regions, the rock under a chunk is drawn with
    /// ([`World::rocks_in`]); set by [`World::take_content`]. Never
    /// persisted: the rocks are drawn again, the same, from the map.
    #[serde(skip)]
    geology: geology::Geology,
    /// The content's open biomes' trees, the trees of a chunk are placed
    /// with on a world cut from the atlas ([`World::trees_in`]); set by
    /// [`World::take_content`]. Never persisted either.
    #[serde(skip)]
    open_ground: open_ground::OpenGround,
    /// The content's flora, the plants bearing crops are placed with
    /// ([`World::bearers_in`]); set by [`World::take_content`]. Never
    /// persisted: the plants are placed again, the same, from the map.
    #[serde(skip)]
    flora: Vec<flora::Kind>,
    /// What the trees and plants bear, when, and how much (D45); set by
    /// [`World::take_content`]. Never persisted: a crop is worked out
    /// from the date, and only what men picked is kept.
    #[serde(skip)]
    crops: Vec<crops::Crop>,
    /// Each crop's kind's key ([`crops::key_of`]), worked out once with
    /// the content: the brains ask what is ripe for every plant they
    /// know at every choice. Not stored; made again with the content.
    #[serde(skip)]
    crop_keys: Vec<u64>,
    /// Each crop's pick number ([`crops::pick_number`]), worked out once
    /// with the content, as `crop_keys`: what men picked is kept by it.
    #[serde(skip)]
    pick_numbers: Vec<u32>,
    /// The trees of the chunks asked for lately, placed once and shared
    /// ([`ground::Ground`]) with the server's threads, which take a handle
    /// as they take the map ([`World::shared_ground`]). Derived from the
    /// map, the seed and the content: never persisted, empty on load.
    #[serde(skip)]
    ground_cache: Arc<ground::Ground>,
    /// The grid of sectors: what the map holds, by kind, in sectors of
    /// three nested sizes (D75, [`sectors`]). Counted as it is read from
    /// the map, the seed, the content and what men changed: never
    /// persisted, empty on load.
    #[serde(skip)]
    sectors: sectors::Grid,
    /// What burns now, the strikes still to fall today and what fire did
    /// (D62, [`burning`]). Never persisted: a world read back has no fire,
    /// as it has no cold night counted.
    #[serde(skip)]
    fires: burning::Fires,
}

fn write_map<S: serde::Serializer>(map: &Arc<Map>, serializer: S) -> Result<S::Ok, S::Error> {
    serde::Serialize::serialize(map.as_ref(), serializer)
}

/// The map from its stored spec, checked first (`MapSpec::check`): a
/// crafted size or generator is refused, never made.
fn read_map<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Arc<Map>, D::Error> {
    let spec = <map::MapSpec as serde::Deserialize>::deserialize(deserializer)?;
    spec.check().map_err(serde::de::Error::custom)?;
    Ok(Arc::new(Map::from(spec)))
}

fn write_fouling<S: serde::Serializer>(
    fouling: &BTreeMap<(i32, i32), u64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(fouling.iter().map(|(&(x, y), &f)| (x, y, f)))
}

fn write_remains<S: serde::Serializer>(
    remains: &BTreeMap<BodyId, (Pos, Tick)>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_map(remains.iter().map(|(body, (at, _))| (body, at)))
}

fn write_items<S: serde::Serializer>(
    items: &table::ById<ItemId, Item>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(items.values())
}

/// A world as a snapshot holds it: exactly what [`World`] writes, and
/// nothing that is derived from it.
#[derive(serde::Deserialize)]
struct Stored {
    calendar: Calendar,
    tick: Tick,
    #[serde(deserialize_with = "read_map")]
    map: Arc<Map>,
    bodies: Vec<Body>,
    next_body: u32,
    items: Vec<Item>,
    next_item: u64,
    #[serde(default)]
    natural: bool,
    /// Whether the life rule plays (D49); a world saved before it has it
    /// off (format 16).
    #[serde(default)]
    life: bool,
    /// The places fouled (format 19); none in a world saved before.
    #[serde(default)]
    fouling: Vec<(i32, i32, u64)>,
    /// The natural items taken, as snapshots held them up to format 8:
    /// since, each chunk's changes hold its own, stored beside.
    #[serde(default)]
    taken: BTreeSet<ItemId>,
}

impl<'de> serde::Deserialize<'de> for World {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let stored = Stored::deserialize(deserializer)?;
        let mut world = Self {
            calendar: stored.calendar,
            tick: stored.tick,
            now: (stored.tick, stored.calendar.time_at(stored.tick)),
            life: stored.life,
            life_seed: 0,
            map: stored.map,
            bodies: stored.bodies,
            body_at: table::ById::new(),
            next_body: stored.next_body,
            items: stored.items.into_iter().map(|i| (i.id, i)).collect(),
            next_item: stored.next_item,
            natural: stored.natural,
            changes: table::ByChunk::new(),
            by_chunk: BTreeMap::new(),
            ground: table::ByChunk::new(),
            food_ground: table::ByChunk::new(),
            food_materials: None,
            perishing: BTreeSet::new(),
            gone_materials: None,
            effort: Efforts::default(),
            spawns: Vec::new(),
            pending: Vec::new(),
            embracing: Vec::new(),
            grow_due: true,
            hours: Vec::new(),
            searches: Searches::default(),
            path_searches: [0; 4],
            plan_notes: None,
            plans: Plans::default(),
            path_nanos: 0,
            piloted: BTreeSet::new(),
            homes: BTreeMap::new(),
            camps: BTreeMap::new(),
            remembered: None,
            fallen: VecDeque::new(),
            corpses: BTreeMap::new(),
            remains: BTreeMap::new(),
            fouling: stored
                .fouling
                .into_iter()
                .map(|(x, y, f)| ((x, y), f))
                .collect(),
            hearths: illness::Hearths::default(),
            breath: illness::Breath::new(),
            drank_stale: water::DrankStale::new(),
            species: Vec::new(),
            geology: geology::Geology::default(),
            open_ground: open_ground::OpenGround::default(),
            flora: Vec::new(),
            crops: Vec::new(),
            crop_keys: Vec::new(),
            pick_numbers: Vec::new(),
            ground_cache: Arc::new(ground::Ground::default()),
            sectors: sectors::Grid::default(),
            fires: burning::Fires::default(),
        };
        world.place_bodies(0);
        let standing: Vec<_> = world
            .bodies
            .iter()
            .map(|b| (b.id, b.pos().chunk()))
            .collect();
        for (id, chunk) in standing {
            world.enter_chunk(id, chunk);
        }
        let lying: Vec<_> = world
            .items
            .values()
            .filter_map(|i| Some((i.id, i.pos()?.chunk())))
            .collect();
        for (id, chunk) in lying {
            world.lay(id, chunk);
        }
        // An old snapshot's taken items become their chunks' changes, a
        // version for each item taken.
        for id in stored.taken {
            if items::is_natural(id) {
                world.change(items::chunk_of(id), |c| {
                    c.taken.insert(items::slot_of(id), 0);
                });
            }
        }
        Ok(world)
    }
}

/// Side of the first version's valley, in tiles: about 3 km, thirty-six
/// minutes of walking (D31).
pub const VALLEY_SIZE: u32 = 3072;

/// Seed of the first version's valley: the public development seed, the
/// one every test world and every `--dev` server is cut from. A real
/// world is cut from a seed drawn at its birth and never told (the
/// security audit of 20 November 2026, F1; the project lead's call Q3).
pub const VALLEY_SEED: u64 = 1;

/// How far a body's eyes carry, in metres (a tile is a metre, D31): the
/// project lead's call of 11 November 2026 for how far other bodies are
/// told (the server's creature range takes it from here), and how far an
/// act on an item is answered truly (`World::sight`).
pub const EYES_RANGE_M: i32 = 150;

/// How near its leader, in tiles on each axis, a body must stand to take
/// the leader's way whole ([`Intention::Follow`], D56): within its camp
/// (two of its homes' reach, as the fire's circle) it sees where the
/// leader goes and walks behind it.
pub const FOLLOW_TILES: i32 = 12;

/// Whether `b` lies within the eyes' range of `a` ([`EYES_RANGE_M`]).
#[must_use]
pub fn within_eyes(a: Pos, b: Pos) -> bool {
    let (dx, dy) = (
        i64::from(a.x) - i64::from(b.x),
        i64::from(a.y) - i64::from(b.y),
    );
    dx * dx + dy * dy <= i64::from(EYES_RANGE_M).pow(2)
}

impl World {
    /// Creates the first version's valley at tick zero, with nobody in
    /// it yet (a player's body is born at the camp:
    /// [`World::spawn_at_camp`]) and the content's materials scattered
    /// over the ground by its spawn rules.
    pub fn new(calendar: Calendar, content: &Content) -> Self {
        Self::with_valley(calendar, content, VALLEY_SIZE)
    }

    /// The same, on a valley `size` tiles on a side: a smaller one starts
    /// far faster, for the tests and development (`--valley-size`).
    pub fn with_valley(calendar: Calendar, content: &Content, size: u32) -> Self {
        Self::on_valley(calendar, content, Map::valley(size, size, VALLEY_SEED))
    }

    /// The same, on a given valley: one made by an older generator (D24),
    /// or of another seed.
    pub fn on_valley(calendar: Calendar, content: &Content, map: Map) -> Self {
        let mut world = Self::empty(calendar, map);
        world.natural = true;
        world.take_content(content);
        world
    }

    /// Creates a world on a given map with no bodies.
    pub fn empty(calendar: Calendar, map: Map) -> Self {
        Self {
            now: (Tick(0), calendar.time_at(Tick(0))),
            calendar,
            tick: Tick(0),
            life: false,
            life_seed: 0,
            map: Arc::new(map),
            bodies: Vec::new(),
            body_at: table::ById::new(),
            next_body: 1,
            items: table::ById::new(),
            next_item: 1,
            natural: false,
            changes: table::ByChunk::new(),
            by_chunk: BTreeMap::new(),
            ground: table::ByChunk::new(),
            food_ground: table::ByChunk::new(),
            food_materials: None,
            perishing: BTreeSet::new(),
            gone_materials: None,
            effort: Efforts::default(),
            spawns: Vec::new(),
            pending: Vec::new(),
            embracing: Vec::new(),
            grow_due: true,
            hours: Vec::new(),
            searches: Searches::default(),
            path_searches: [0; 4],
            plan_notes: None,
            plans: Plans::default(),
            path_nanos: 0,
            piloted: BTreeSet::new(),
            homes: BTreeMap::new(),
            camps: BTreeMap::new(),
            remembered: None,
            fallen: VecDeque::new(),
            corpses: BTreeMap::new(),
            remains: BTreeMap::new(),
            fouling: BTreeMap::new(),
            hearths: illness::Hearths::default(),
            breath: illness::Breath::new(),
            drank_stale: water::DrankStale::new(),
            species: Vec::new(),
            geology: geology::Geology::default(),
            open_ground: open_ground::OpenGround::default(),
            flora: Vec::new(),
            crops: Vec::new(),
            crop_keys: Vec::new(),
            pick_numbers: Vec::new(),
            ground_cache: Arc::new(ground::Ground::default()),
            sectors: sectors::Grid::default(),
            fires: burning::Fires::default(),
        }
    }

    /// Gives the world the content it places the ground's things with:
    /// the kinds of tree (D37) and the natural items' spawn rules. Called
    /// when the world is created and when it is loaded; nothing is placed
    /// here, only chunk by chunk when asked for. Every body is weighed
    /// again under the content's masses ([`Body::load_g`]), and one
    /// standing in a trunk's tile is let out of it.
    pub fn take_content(&mut self, content: &Content) {
        self.grow_due = true;
        for work in self.bodies.iter_mut().filter_map(|b| b.work.as_mut()) {
            work.crop = None;
        }
        self.species.clone_from(&content.species);
        self.spawns.clone_from(&content.spawns);
        // What the ground drops, drawn again under these rules.
        self.ground_cache.forget_naturals();
        self.fires.forget_natural();
        self.geology.clone_from(&content.geology);
        self.open_ground.clone_from(&content.open_ground);
        // The trunks may stand elsewhere: the plans made are forgotten,
        // and the searches' answers.
        self.plans = Plans::default();
        self.ground_cache.forget_ways();
        self.flora.clone_from(&content.flora);
        self.crops.clone_from(&content.crops);
        // What grows is registered again, and counted again as it is read.
        self.sectors = sectors::Grid::of_content(&self.species, &self.flora);
        // The food lying, sorted out again under the content's materials.
        self.food_materials = Some(
            content
                .materials
                .iter()
                .filter(|m| m.food.is_some())
                .map(|m| m.id.clone())
                .collect(),
        );
        self.gone_materials = Some(
            content
                .materials
                .iter()
                .filter(|m| m.gone_days > 0)
                .map(|m| m.id.clone())
                .collect(),
        );
        self.food_ground.clear();
        self.perishing.clear();
        let lying: Vec<(ItemId, ChunkPos)> = self
            .ground
            .iter()
            .flat_map(|(&chunk, ids)| ids.keys().map(move |&id| (id, chunk)))
            .collect();
        for (id, chunk) in lying {
            self.note_food(id, chunk);
            self.note_perishing(id);
        }
        self.crop_keys = self.crops.iter().map(crops::key_of).collect();
        self.pick_numbers = (0..self.crops.len())
            .map(|i| crops::pick_number(&self.crops, i))
            .collect();
        for index in 0..self.bodies.len() {
            self.refresh_load(index, content);
        }
        self.let_out_of_trunks(content);
    }

    /// The canopy over a wood, in decimetres, as the far sight reads it
    /// ([`far`], lot 2 of « apprendre »): the mean grown height of the
    /// world's kinds of tree (a simplification, named: a wood read as
    /// one cover).
    #[must_use]
    pub fn canopy_dm(&self) -> i32 {
        let n = self.species.len().max(1);
        let sum: f64 = self.species.iter().map(|s| f64::from(s.height_m)).sum();
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_precision_loss,
            clippy::float_arithmetic,
            reason = "a content figure, rounded to whole decimetres"
        )]
        let dm = (sum * 10.0 / n as f64).round() as i32;
        dm
    }

    /// The ground's height at `pos`, in decimetres above the sea
    /// ([`Map::elevation`]), held a while.
    #[must_use]
    pub fn height_dm(&self, pos: Pos) -> Option<i16> {
        self.ground_cache.height_dm(&self.map, pos)
    }

    /// The id of the kind of tree numbered `species` (its place in the
    /// world's kinds of tree, as [`trees::Tree::species`]).
    #[must_use]
    pub fn tree_kind_name(&self, species: usize) -> Option<&str> {
        self.species.get(species).map(|s| s.id.as_str())
    }

    /// `chunk` as the far sight reads it ([`far::summary`], lot 2 of
    /// « apprendre »), made once and held.
    #[must_use]
    pub fn far_summary(&self, chunk: ChunkPos) -> Option<far::Summary> {
        self.ground_cache
            .far_summary(&self.map, chunk, self.canopy_dm())
    }

    /// The trees standing in `chunk`, placed from the map and the seed
    /// ([`trees::trees_in`]) the first time they are asked for and held a
    /// while ([`ground::Ground`]), less those men felled (D57, amended 27
    /// November 2026): the same every time, nothing stored but the
    /// felled trees' keys.
    pub fn trees_in(&self, chunk: ChunkPos) -> Arc<[trees::Tree]> {
        self.ground_cache.trees_in(
            &self.map,
            &self.species,
            &self.open_ground,
            self.seed(),
            chunk,
        )
    }

    /// The trees and plants of `chunk` that bear a crop in some season
    /// (D45): its trees, then its plants, in the order they are placed,
    /// the same every time. The plants are placed from the map, the seed
    /// and the trees around (a few milliseconds a chunk), and only when a
    /// kind of the flora bears something. Held narrow
    /// ([`crops::Bearers`]): a bearer is made again when read.
    pub fn bearers_in(&self, chunk: ChunkPos) -> Arc<crops::Bearers> {
        self.ground_cache
            .bearers_in(chunk, || self.placing().place(chunk))
    }

    /// What placing a chunk's bearers reads, borrowed from this world
    /// ([`ahead::Parts`]): the helpers placing ahead hold their own copy
    /// ([`ahead::Placing`]) and place the same.
    fn placing(&self) -> ahead::Parts<'_> {
        ahead::Parts {
            map: &self.map,
            species: &self.species,
            open: &self.open_ground,
            flora: &self.flora,
            crops: &self.crops,
            seed: self.seed(),
            ground: &self.ground_cache,
        }
    }

    /// The crops on `bearer`, of `chunk`, now (D45): those in season,
    /// each with what is on the plant now as it ripens and falls (D48,
    /// [`crops::Ripen`]) less what men picked this year; none empty.
    pub fn ripe_on(&self, chunk: ChunkPos, bearer: &crops::Bearer) -> Vec<crops::Ripe> {
        self.crops
            .iter()
            .enumerate()
            .filter(|(_, crop)| *crop.on == *bearer.kind)
            .filter_map(|(i, crop)| {
                let (year, grams) =
                    self.left_of(self.changes_in(chunk), bearer.source, bearer.at, i)?;
                Some(crops::Ripe {
                    gives: crop.gives.clone(),
                    year,
                    grams,
                })
            })
            .collect()
    }

    /// [`World::ripe_on`] for one crop, the one giving `gives` on the
    /// tree or plant `source` of `chunk`, of `kind`, standing at `at`:
    /// its year and the grams on it now, if any. Nothing is allocated:
    /// the brains and the gatherers ask it often.
    pub fn ripe_of(
        &self,
        chunk: ChunkPos,
        source: crops::Source,
        at: FinePos,
        kind: &str,
        gives: &str,
    ) -> Option<(u64, u32)> {
        self.crops
            .iter()
            .enumerate()
            .filter(|(_, crop)| crop.on == kind && crop.gives == gives)
            .find_map(|(i, _)| self.left_of(self.changes_in(chunk), source, at, i))
    }

    /// [`World::ripe_of`] for the crop at `crop` in the content's order
    /// (the brains hold that number, numbering what each kind bears): its
    /// year and the grams on it now, if any. Asked by number, nothing is
    /// compared: the brains ask it for every plant they know at every
    /// choice. The crop's own, not a twin's of the same kind and material:
    /// the content gives each kind one crop a material.
    pub fn ripe_of_crop(
        &self,
        chunk: ChunkPos,
        source: crops::Source,
        at: FinePos,
        crop: usize,
    ) -> Option<(u64, u32)> {
        (crop < self.crops.len()).then(|| self.left_of(self.changes_in(chunk), source, at, crop))?
    }

    /// [`World::ripe_of_crop`] with the chunk's changes already in hand
    /// ([`World::changes_in`]): a mind looking over a chunk's plants finds
    /// them once, not once a plant.
    pub fn ripe_of_crop_in(
        &self,
        changes: Option<&changes::ChunkChanges>,
        source: crops::Source,
        at: FinePos,
        crop: usize,
    ) -> Option<(u64, u32)> {
        (crop < self.crops.len()).then(|| self.left_of(changes, source, at, crop))?
    }

    /// The crop giving `gives` on the kind `kind`, in the content's order
    /// ([`World::ripe_of_crop`]'s number): the first such, and the only
    /// one, the content giving each kind one crop a material.
    fn crop_of(&self, kind: &str, gives: &str) -> Option<usize> {
        self.crops
            .iter()
            .position(|crop| crop.on == kind && crop.gives == gives)
    }

    /// What is left now of the crop at `crop` on the tree or plant
    /// `source` of `chunk`, standing at `at`: its year and grams, `None`
    /// when nothing.
    fn left_of(
        &self,
        changes: Option<&changes::ChunkChanges>,
        source: crops::Source,
        at: FinePos,
        crop: usize,
    ) -> Option<(u64, u32)> {
        let (year, share) = self.crop_on_plants(crop)?;
        let grams = crops::ripe_grams(self.bears_in_year(crop, at, year), share);
        let left = grams.saturating_sub(self.taken_of_crop(changes, source, crop, year));
        (left > 0).then_some((year, left))
    }

    /// What was picked of the crop at `crop` (the content's order) in its
    /// year `year` off the tree or plant `source` of the chunk whose
    /// changes are `changes`, in grams, taken off what it bears
    /// ([`World::ripe_of_crop_in`]); all of it (`u32::MAX`) off a felled
    /// tree. The same while the chunk's version holds: a mind keeps it
    /// (lesson 2, 7 December 2026).
    #[must_use]
    pub fn taken_of_crop(
        &self,
        changes: Option<&changes::ChunkChanges>,
        source: crops::Source,
        crop: usize,
        year: u64,
    ) -> u32 {
        let Some(changes) = changes else {
            return 0;
        };
        // A felled tree bears nothing (D57, amended 27 November 2026):
        // it stays among the seed's bearers, so that nothing else moves.
        if let crops::Source::Tree(tree) = source
            && changes.felled.contains(&tree)
        {
            return u32::MAX;
        }
        if crop >= self.crops.len() {
            return 0;
        }
        changes.picked.taken(source, self.pick_number(crop), year)
    }

    /// What the trees and plants bear (D45), in the content's order: a
    /// crop's place there names it, as its pick number does what men
    /// picked of it ([`crops::pick_number`]).
    #[must_use]
    pub fn crops(&self) -> &[crops::Crop] {
        &self.crops
    }

    /// The pick number of the crop at `crop` (the content's order,
    /// [`crops::pick_number`]): what men picked of it is kept by it.
    fn pick_number(&self, crop: usize) -> u32 {
        self.pick_numbers
            .get(crop)
            .copied()
            .unwrap_or_else(|| crops::pick_number(&self.crops, crop))
    }

    /// The year whose crop `crop` (the content's order) is on its plants
    /// now and the share of what they bear that year on them, in
    /// [`crops::WHOLE`]ths; `None` out of its season or for no such crop.
    /// The same for every plant of the crop: a mind looking over many asks
    /// it once (lesson 2, 7 December 2026).
    #[must_use]
    pub fn crop_on_plants(&self, crop: usize) -> Option<(u64, u64)> {
        crops::on_plant(self.crops.get(crop)?, &self.calendar, self.tick)
    }

    /// What the tree or plant standing at `at` bears of the crop at `crop`
    /// (the content's order) in the crop's year `year`, in grams, before
    /// anything is picked: fixed for the year, so a mind keeps it and
    /// multiplies it by the share on the plants now ([`crops::ripe_grams`],
    /// lesson 2, 7 December 2026). The caller asks it of a plant of the
    /// crop's kind.
    ///
    /// # Panics
    ///
    /// If there is no crop at `crop`.
    #[must_use]
    pub fn bears_in_year(&self, crop: usize, at: FinePos, year: u64) -> u32 {
        let frame = r#gen::scatter::Frame::at(self.map.origin());
        let key = self.crop_keys.get(crop).copied();
        let crop = &self.crops[crop];
        let key = key.unwrap_or_else(|| crops::key_of(crop));
        crops::bears_keyed(crop, key, &self.calendar, self.seed(), frame, at, year)
    }

    /// What the tree or plant `bearer` bears of the crop at `crop` (the
    /// content's order, as [`World::ripe_of_crop`]) in the crop's year
    /// `year`, in grams, before anything is picked (D45): its kind's lean,
    /// usual or rich year around it times its own share. `None` when the
    /// crop is not of its kind. Nothing in the world asks it: a measure's
    /// question (the vivarium's land food, 25 November 2026).
    #[must_use]
    pub fn bears_of_crop(&self, bearer: &crops::Bearer, crop: usize, year: u64) -> Option<u32> {
        let of = self.crops.get(crop).filter(|c| *c.on == *bearer.kind)?;
        let frame = r#gen::scatter::Frame::at(self.map.origin());
        let key = self
            .crop_keys
            .get(crop)
            .copied()
            .unwrap_or_else(|| crops::key_of(of));
        Some(crops::bears_keyed(
            of,
            key,
            &self.calendar,
            self.seed(),
            frame,
            bearer.at,
            year,
        ))
    }

    /// The fruit `tree`, of `chunk`, shows now (D48, [`crops::fruit_on`]).
    pub fn fruit_on(&self, chunk: ChunkPos, tree: &trees::Tree) -> u8 {
        crops::fruit_on(
            &self.species[tree.species],
            &self.crops,
            &self.calendar,
            self.tick,
            self.seed(),
            self.map.origin(),
            tree,
            self.changes_in(chunk).map(|c| &c.picked),
        )
    }

    /// The fruit `plant`, of `chunk`, shows now (D48,
    /// [`crops::plant_fruit_on`]): a berry shrub's, as a tree's.
    pub fn plant_fruit_on(&self, chunk: ChunkPos, plant: &flora::Plant) -> u8 {
        crops::plant_fruit_on(
            &self.flora[usize::from(plant.kind)],
            &self.crops,
            &self.calendar,
            self.tick,
            self.seed(),
            self.map.origin(),
            chunk,
            plant.at,
            self.changes_in(chunk).map(|c| &c.picked),
        )
    }

    /// Picks up to `grams` of the crop giving `gives` on `source`, of
    /// `chunk` (D45): the grams taken, at most what is left on it now, 0
    /// if none is there. Counted in the chunk's changes, whose version
    /// grows; the chunk's trees stay held, as picking changes no tree.
    pub fn pick(&mut self, chunk: ChunkPos, source: crops::Source, gives: &str, grams: u32) -> u32 {
        let Some(bearer) = self.bearers_in(chunk).find(source) else {
            return 0;
        };
        // [`World::ripe_of`], with the crop's place kept.
        let changes = self.changes_in(chunk);
        let Some((crop, year, left)) = self
            .crops
            .iter()
            .enumerate()
            .filter(|(_, crop)| *crop.on == *bearer.kind && crop.gives == gives)
            .find_map(|(i, _)| {
                let (year, left) = self.left_of(changes, source, bearer.at, i)?;
                Some((i, year, left))
            })
        else {
            return 0;
        };
        let taken = grams.min(left);
        self.record_pick(chunk, source, crop, year, taken);
        taken
    }

    /// Counts `grams` picked of the crop at `crop` (the content's order),
    /// of `year`, on `source` of `chunk` ([`World::pick`]); nothing when 0.
    fn record_pick(
        &mut self,
        chunk: ChunkPos,
        source: crops::Source,
        crop: usize,
        year: u64,
        grams: u32,
    ) {
        if grams == 0 {
            return;
        }
        let number = self.pick_number(crop);
        let changes = Arc::make_mut(self.changes.get_or_insert_with(chunk, Arc::default));
        changes.picked.add(source, number, year, grams);
        changes.version += 1;
        self.sectors.moved(chunk);
    }

    /// [`World::record_pick`] of the crop giving `gives` on `source`'s
    /// kind, for the tests that name it.
    #[cfg(test)]
    pub(crate) fn record_pick_named(
        &mut self,
        chunk: ChunkPos,
        source: crops::Source,
        gives: &str,
        year: u64,
        grams: u32,
    ) {
        let crop = crops::pick_number_of(&self.crops, gives).expect("a crop gives it");
        let crop = usize::try_from(crop).expect("a crop's place");
        self.record_pick(chunk, source, crop, year, grams);
    }

    /// Lets go, in every chunk, the picks of a crop's years gone (the
    /// world by level of detail, lot 2, 9 December 2026), at each
    /// journée's start: a crop's picks are read only in the year whose crop
    /// is on the plants ([`World::left_of`], [`crops::on_plant`]), and a
    /// crop's years only move on, so the picks of a year before the one
    /// on the plants now or, out of its season, the next to come
    /// ([`crops::year_from`]) are read no more: a crop off its plants is
    /// let go, and a crop burnt before its season is kept for it. Before,
    /// they were kept until the next cycle's start but one. No read
    /// changes: the chunk's version stays, as men changed nothing.
    fn forget_gone_picks(&mut self) {
        // Each pick number's earliest year still to be read: crops of
        // other kinds may give its material.
        let mut from: Vec<(u32, u64)> = Vec::with_capacity(self.crops.len());
        for (i, crop) in self.crops.iter().enumerate() {
            let (number, year) = (
                self.pick_number(i),
                crops::year_from(crop, &self.calendar, self.tick),
            );
            match from.iter_mut().find(|(n, _)| *n == number) {
                Some((_, earliest)) => *earliest = (*earliest).min(year),
                None => from.push((number, year)),
            }
        }
        let keep = |crop: u32, year: u64| {
            from.iter()
                .find(|(n, _)| *n == crop)
                .is_none_or(|&(_, earliest)| year >= earliest)
        };
        for changes in self.changes.values_mut_unordered() {
            if changes.picked.any_gone(keep) {
                Arc::make_mut(changes).picked.retain(keep);
            }
        }
    }

    /// The rock under each tile of `chunk`, row by row (D42), drawn from
    /// the seed the first time it is asked for and held a while
    /// ([`ground::Ground`]); `None` on a map made by the first generator
    /// (D24), which has none, and off the map.
    pub fn rocks_in(&self, chunk: ChunkPos) -> Option<Arc<[Rock]>> {
        self.ground_cache
            .rocks_in(&self.map, &self.geology, self.seed(), chunk)
    }

    /// Does an adult tree's trunk block `pos` (D32)? A body never walks
    /// into such a tile.
    pub fn is_trunk(&self, pos: Pos) -> bool {
        self.map.has_chunk(pos.chunk())
            && self
                .ground_cache
                .trunks_in(
                    &self.map,
                    &self.species,
                    &self.open_ground,
                    self.seed(),
                    pos.chunk(),
                )
                .blocks(pos)
    }

    /// A lookup of the trunks tile by tile, for one walk's plan.
    fn trunks(&self) -> ground::TrunkLookup<'_> {
        self.ground_cache
            .trunks_at(&self.map, &self.species, &self.open_ground, self.seed())
    }

    /// The open tile nearest `target`, searching in growing squares out
    /// to [`TELEPORT_REACH`]: ground a body may walk on, with no trunk.
    fn open_near(&self, target: Pos, rules: &Content) -> Option<Pos> {
        let trunks = self.trunks();
        let open = |p: Pos| {
            self.map
                .get(p)
                .is_some_and(|t| rules.movement.cost(t).is_some())
                && !trunks.blocks(p)
        };
        (0..=TELEPORT_REACH).find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .filter(|(dx, dy)| dx.abs() == r || dy.abs() == r)
                .map(|(dx, dy)| Pos::new(target.x.saturating_add(dx), target.y.saturating_add(dy)))
                .find(|p| open(*p))
        })
    }

    /// Lets out every body standing in a trunk's tile, as a snapshot made
    /// before trunks blocked the way may hold them (D32): each is stood on
    /// the nearest open tile, its walk dropped. Never stuck.
    fn let_out_of_trunks(&mut self, rules: &Content) {
        let caught: Vec<(usize, Pos)> = (0..self.bodies.len())
            .filter(|&i| self.is_trunk(self.bodies[i].pos()))
            .filter_map(|i| Some((i, self.open_near(self.bodies[i].pos(), rules)?)))
            .collect();
        for (index, tile) in caught {
            let body = &mut self.bodies[index];
            let (id, before) = (body.id, body.pos().chunk());
            body.at = tile.centre();
            body.route.clear();
            body.forget_way();
            if tile.chunk() != before {
                self.leave_chunk(id, before);
                self.enter_chunk(id, tile.chunk());
            }
        }
    }

    /// The ground's placed trees, shared: the server's threads read the
    /// same cache as the simulation, so a chunk's trees are placed once
    /// for every reader, and a change made here (a tree felled, later)
    /// shows to them at once.
    pub fn shared_ground(&self) -> Arc<ground::Ground> {
        Arc::clone(&self.ground_cache)
    }

    /// The world's calendar.
    pub fn calendar(&self) -> &Calendar {
        &self.calendar
    }

    /// The current tick.
    pub fn tick(&self) -> Tick {
        self.tick
    }

    /// The thousandths of the night's cold `body` is spared by the fires
    /// near it now (D62): the warmth it feels where it stands (public for
    /// the vivarium's measure of the nights).
    #[must_use]
    pub fn warmth_permille(&self, body: BodyId) -> u32 {
        self.fires.warmth_of(body).min(1000)
    }

    /// The current game time.
    pub fn time(&self) -> GameTime {
        let (at, now) = self.now;
        if at == self.tick {
            now
        } else {
            self.calendar.time_at(self.tick)
        }
    }

    /// The ground.
    pub fn map(&self) -> &Map {
        &self.map
    }

    /// The map, shared: a handle, not a copy of its tiles.
    pub fn shared_map(&self) -> Arc<Map> {
        Arc::clone(&self.map)
    }

    /// Every body, in id order.
    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }

    /// The walks planned since the world was made or loaded (D32: each
    /// order to walk and each look again), as `[planned, no way, target
    /// in sight, target in sight and no way]`: a walk with no way found
    /// to its target within sight and budget went straight, past or
    /// along an obstacle, or nowhere; a target beyond sight is never
    /// searched for, so its walk has no way by the rule. A measure for
    /// the vivarium (4 December 2026); no rule reads it.
    #[must_use]
    pub fn path_searches(&self) -> [u64; 4] {
        self.path_searches
    }

    /// Notes from now on each walk planned, for the vivarium's measure
    /// (lesson 6 of the paths, 8 December 2026): read with
    /// [`World::plan_notes`], those of a tick forgotten as the next
    /// begins. A measure: no rule reads it.
    pub fn note_plans(&mut self) {
        self.plan_notes.get_or_insert_with(Vec::new);
    }

    /// The walks planned in the last tick, when noted
    /// ([`World::note_plans`]).
    #[must_use]
    pub fn plan_notes(&self) -> &[PlanNote] {
        self.plan_notes.as_deref().unwrap_or(&[])
    }

    /// The searches asked of the answers kept lately and those answered
    /// from them ([`ground::Ground::way_kept`]), by who asked: a walk set
    /// off, a brain's look at a way in its sight, a carer's leash. A
    /// measure for the vivarium.
    #[must_use]
    pub fn ways_asked(&self) -> [[u64; 2]; 3] {
        self.ground_cache.ways_asked()
    }

    /// The wall time the walks' searches took since the world was made
    /// or loaded, in nanoseconds (the light brain's step 0, 5 December
    /// 2026): a measure for the vivarium; no rule reads it.
    #[must_use]
    pub fn path_nanos(&self) -> u64 {
        self.path_nanos
    }

    /// A body by id.
    pub fn body(&self, id: BodyId) -> Option<&Body> {
        self.index_of(id).map(|index| &self.bodies[index])
    }

    /// A body lately dead, as it was when it died: its parents, its
    /// spouse, its birth ([`FALLEN_KEPT`] of the latest, never persisted).
    /// Its kin know who it was to them after it left the world (D59,
    /// amended 30 November 2026).
    pub fn fallen(&self, id: BodyId) -> Option<&Body> {
        self.fallen.iter().rev().find(|b| b.id == id)
    }

    /// The rest of a body's walk, as it will go if nothing changes: the
    /// points where it turns or its pace changes, each with the tick it
    /// stands there ([`timeline`]). Empty for a body standing still or
    /// unknown.
    pub fn walk_timeline(&self, id: BodyId, rules: &Content) -> Vec<(FinePos, u64)> {
        let Some(body) = self.body(id) else {
            return Vec::new();
        };
        timeline(
            body.at,
            body.route.iter().copied(),
            &self.map,
            &rules.movement,
            loaded_speed(&rules.movement, body.burden_g())
                * body.condition.walk_pace_percent(&rules.needs)
                / 100
                * self.dark_pace_permille(body.pos(), rules)
                / 1000,
            f64::from(self.calendar.ticks_per_second()),
            self.tick.0,
        )
    }

    /// Where a body is in `bodies`, found by halving (they are in id order).
    fn index_of(&self, id: BodyId) -> Option<usize> {
        let at = self.body_at.get(&id).map(|&at| at as usize);
        if at.is_some_and(|at| self.bodies.get(at).is_some_and(|b| b.id == id)) {
            return at;
        }
        // A list changed behind the table's back (a test's): found by
        // halving, as before.
        self.bodies.binary_search_by_key(&id, |b| b.id).ok()
    }

    /// Notes where each body from `from` on is in `bodies` ([`World::index_of`]).
    fn place_bodies(&mut self, from: usize) {
        for (at, body) in self.bodies.iter().enumerate().skip(from) {
            let at = u32::try_from(at).expect("fewer than 2^32 bodies");
            self.body_at.insert(body.id, at);
        }
    }

    /// The bodies standing in a chunk, in id order.
    pub fn bodies_in(&self, chunk: ChunkPos) -> Vec<&Body> {
        self.by_chunk.get(&chunk).map_or_else(Vec::new, |ids| {
            ids.iter().filter_map(|id| self.body(*id)).collect()
        })
    }

    /// The bodies standing within `tiles` of `at` on each axis, in id
    /// order: found by the chunks they stand in (D39), not by a look at
    /// every body of the world (gathering by patch, lot 1, 7 December
    /// 2026: a scale defect at tens of thousands of bodies).
    pub fn bodies_within(&self, at: Pos, tiles: i32) -> Vec<&Body> {
        let tiles = tiles.max(0);
        let (low, high) = (
            Pos::new(at.x.saturating_sub(tiles), at.y.saturating_sub(tiles)).chunk(),
            Pos::new(at.x.saturating_add(tiles), at.y.saturating_add(tiles)).chunk(),
        );
        let mut found: Vec<&Body> = self
            .by_chunk
            .range(ChunkPos::new(low.x, i32::MIN)..=ChunkPos::new(high.x, i32::MAX))
            .filter(|(chunk, _)| (low.y..=high.y).contains(&chunk.y))
            .flat_map(|(_, ids)| ids.iter().filter_map(|id| self.body(*id)))
            .filter(|b| {
                let p = b.pos();
                p.x.abs_diff(at.x) <= tiles.unsigned_abs()
                    && p.y.abs_diff(at.y) <= tiles.unsigned_abs()
            })
            .collect();
        found.sort_unstable_by_key(|b| b.id);
        found
    }

    /// Notes a body standing in a chunk.
    fn enter_chunk(&mut self, id: BodyId, chunk: ChunkPos) {
        let ids = self.by_chunk.entry(chunk).or_default();
        if let Err(at) = ids.binary_search(&id) {
            ids.insert(at, id);
        }
    }

    /// Notes a body no longer standing in a chunk.
    fn leave_chunk(&mut self, id: BodyId, chunk: ChunkPos) {
        if let Some(ids) = self.by_chunk.get_mut(&chunk) {
            if let Ok(at) = ids.binary_search(&id) {
                ids.remove(at);
            }
            if ids.is_empty() {
                self.by_chunk.remove(&chunk);
            }
        }
    }

    /// The stored items: those a body touched, made or let fall, carried or
    /// on the ground, in id order. The ground's natural items are not
    /// among them until taken ([`World::items_in`]).
    pub fn items(&self) -> impl Iterator<Item = &Item> + '_ {
        self.items.values()
    }

    /// Whether the ground drops natural items (worlds made since 10
    /// November 2026).
    pub fn has_natural_items(&self) -> bool {
        self.natural
    }

    /// The natural items taken off the ground, chunk by chunk.
    pub fn taken(&self) -> impl Iterator<Item = ItemId> + '_ {
        self.changes.iter().flat_map(|(&chunk, changes)| {
            changes
                .taken
                .keys()
                .filter_map(move |&slot| items::natural_in_slot(chunk, slot))
        })
    }

    /// Whether the natural item `id` was taken off the ground.
    pub fn is_taken(&self, id: ItemId) -> bool {
        items::is_natural(id)
            && self
                .changes
                .get(&items::chunk_of(id))
                .is_some_and(|c| c.taken.contains_key(&items::slot_of(id)))
    }

    /// What men changed in each chunk they changed, in chunk order.
    pub fn chunk_changes(&self) -> impl Iterator<Item = (ChunkPos, &changes::ChunkChanges)> + '_ {
        self.changes.iter().map(|(&chunk, c)| (chunk, c.as_ref()))
    }

    /// The picks the world holds (D45), summed over the chunks, and the
    /// bytes they take ([`changes::Picks::heap_bytes`]): a
    /// measure's question (`--count-well`, the world by level of detail,
    /// lot 2, 9 December 2026).
    #[must_use]
    pub fn picks_held(&self) -> (u64, u64) {
        self.changes
            .values_unordered()
            .fold((0, 0), |(n, bytes), c| {
                (
                    n + u64::try_from(c.picked.len()).unwrap_or(u64::MAX),
                    bytes + c.picked.heap_bytes(),
                )
            })
    }

    /// What men changed in `chunk`, if anything.
    pub fn changes_in(&self, chunk: ChunkPos) -> Option<&changes::ChunkChanges> {
        self.changes.get(&chunk).map(AsRef::as_ref)
    }

    /// `chunk`'s version: how many times men changed it, 0 while it is as
    /// the seed made it.
    pub fn chunk_version(&self, chunk: ChunkPos) -> ground::Version {
        self.changes.get(&chunk).map_or(0, |c| c.version)
    }

    /// Puts back a chunk's changes as the storage kept them, version
    /// included: how a world is loaded.
    pub fn restore_changes(&mut self, chunk: ChunkPos, mut changes: changes::ChunkChanges) {
        // The trees healed since are forgotten (D57, amended 28 November
        // 2026); the version stays the stored one.
        changes.forget_healed(self.day_now());
        self.ground_cache.set_version(chunk, changes.version);
        self.ground_cache.set_felled(chunk, &changes.felled);
        self.changes.insert(chunk, Arc::new(changes));
        self.sectors.moved(chunk);
    }

    /// Changes `chunk` as `change` does, and counts it: the chunk's
    /// version grows by one.
    fn change(&mut self, chunk: ChunkPos, change: impl FnOnce(&mut changes::ChunkChanges)) {
        let today = self.day_now();
        let changes = Arc::make_mut(self.changes.get_or_insert_with(chunk, Arc::default));
        // A chunk men change forgets its trees healed since (D57, amended
        // 28 November 2026): its own marks alone are looked at.
        changes.forget_healed(today);
        change(changes);
        changes.version += 1;
        self.ground_cache.set_version(chunk, changes.version);
        self.sectors.moved(chunk);
    }

    /// The seed the ground's natural items are made with: the map's.
    pub fn seed(&self) -> u64 {
        match self.map.spec() {
            MapSpec::Valley { seed, .. } => seed,
            MapSpec::Filled { .. } => 0,
        }
    }

    /// The ground's natural items of `chunk` still there, if this world
    /// has them.
    fn natural_in(&self, chunk: ChunkPos) -> Vec<Item> {
        if !self.natural {
            return Vec::new();
        }
        let taken = self.changes.get(&chunk).map(|c| &c.taken);
        self.naturals_of(chunk)
            .iter()
            .filter(|&&(id, _, _)| !taken.is_some_and(|t| t.contains_key(&items::slot_of(id))))
            .map(|&spot| items::item_of(&self.spawns, spot))
            .collect()
    }

    /// The natural item `id` names, if the ground drops it, taken or not:
    /// found among its chunk's spots drawn once and kept
    /// ([`World::naturals_of`]), in id order.
    fn natural_item(&self, id: ItemId) -> Option<Item> {
        if !items::is_natural(id) {
            return None;
        }
        let spots = self.naturals_of(items::chunk_of(id));
        let at = spots.binary_search_by_key(&id, |&(i, _, _)| i).ok()?;
        Some(items::item_of(&self.spawns, spots[at]))
    }

    /// The tiles of `chunk` under a meadow tree's crown, where the dead
    /// wood lies as under a lone tree ([`items::Crowns`]): from the seed's
    /// trees of the chunk and the eight around, none read when no rule
    /// drops anything there.
    pub(crate) fn crowns(&self, chunk: ChunkPos) -> items::Crowns {
        let reach = items::Crowns::reach(&self.spawns);
        if reach == 0 || !self.natural {
            return items::Crowns::none();
        }
        let trees: Vec<trees::Tree> = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| ChunkPos::new(chunk.x + dx, chunk.y + dy)))
            .flat_map(|around| {
                self.ground_cache
                    .seed_trees_in(
                        &self.map,
                        &self.species,
                        &self.open_ground,
                        self.seed(),
                        around,
                    )
                    .to_vec()
            })
            .collect();
        items::Crowns::of(chunk, &trees, reach)
    }

    /// The things the ground drops in `chunk`, taken or not
    /// ([`items::natural_spots`]), drawn once and kept
    /// ([`ground::Ground::naturals_in`], lesson 3, 7 December 2026).
    pub(crate) fn naturals_of(&self, chunk: ChunkPos) -> Arc<[items::Spot]> {
        self.ground_cache.naturals_in(chunk, || {
            let crowns = self.crowns(chunk);
            items::natural_spots(&self.map, &self.spawns, (self.seed(), &crowns), chunk)
        })
    }

    /// Tells the world the things the minds remember (block 2, lot B1):
    /// the brains' input, as the homes are, never persisted. A piece of a
    /// rule that comes back ([`content::Spawn::back_permille_per_cycle`])
    /// lying where none remembers it and out of every camp goes back into
    /// the ground at the next dawn.
    pub fn set_remembered(&mut self, things: BTreeSet<ItemId>) {
        self.remembered = Some(things);
    }

    /// The items lying on the ground in a chunk, stored and natural, in id
    /// order.
    pub fn items_in(&self, chunk: ChunkPos) -> Vec<Item> {
        let mut here: Vec<Item> = self.ground.get(&chunk).map_or_else(Vec::new, |ids| {
            ids.keys()
                .filter_map(|id| self.items.get(id).cloned())
                .collect()
        });
        here.extend(self.natural_in(chunk));
        here.sort_by_key(|i| i.id);
        here
    }

    /// The grams of `material` lying on the ground within `radius` tiles
    /// of `center` (a disc), the ground's own and what bodies laid: a
    /// measure (the dead wood around a camp, block 2's `feu.py`), never
    /// read by the simulation.
    #[must_use]
    pub fn lying_g_within(&self, center: Pos, radius: i32, material: &str) -> u64 {
        let r2 = i64::from(radius).pow(2);
        let inside = |p: Pos| {
            let (dx, dy) = (i64::from(p.x - center.x), i64::from(p.y - center.y));
            dx * dx + dy * dy <= r2
        };
        let low = Pos::new(center.x - radius, center.y - radius).chunk();
        let high = Pos::new(center.x + radius, center.y + radius).chunk();
        let mut grams = 0;
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                for item in self.items_in(ChunkPos::new(x, y)) {
                    if item.material == material && item.pos().is_some_and(inside) {
                        grams += u64::from(item.mass_g);
                    }
                }
            }
        }
        grams
    }

    /// The natural items taken off the ground and not come back, counted
    /// over the world (a measure).
    #[must_use]
    pub fn taken_count(&self) -> usize {
        self.changes.iter().map(|(_, c)| c.taken.len()).sum()
    }

    /// The stored items lying in `chunk`, in no order: what bodies laid
    /// there, not the ground's own natural items ([`Self::items_in`] gives
    /// both). A brain looking for food reads these, chunk by chunk, rather
    /// than every item of the world.
    pub fn laid_in(&self, chunk: ChunkPos) -> impl Iterator<Item = &Item> + '_ {
        self.ground
            .get(&chunk)
            .into_iter()
            .flat_map(BTreeMap::keys)
            .filter_map(|id| self.items.get(id))
    }

    /// The stored items lying in `chunk`, in id order, each with the tile
    /// it lies on as it was laid ([`Self::laid_in`] without reading the
    /// items): the things near a body's hands sorted out by their tile
    /// first (lesson 3, 7 December 2026).
    pub(crate) fn laid_tiles_in(
        &self,
        chunk: ChunkPos,
    ) -> impl Iterator<Item = (ItemId, Option<Pos>)> + '_ {
        self.ground
            .get(&chunk)
            .into_iter()
            .flat_map(|ids| ids.iter().map(|(&id, &pos)| (id, pos)))
    }

    /// Whether `material` is food, as the content this world was given
    /// says ([`World::take_content`]); a world not given it knows no food.
    #[must_use]
    pub fn is_food(&self, material: &str) -> bool {
        self.food_materials
            .as_ref()
            .is_some_and(|food| food.contains(material))
    }

    /// The stored items lying in `chunk` that are food, in id order
    /// (lesson 2 bis, 7 December 2026): of [`Self::laid_in`], what a look
    /// for food wants, sorted out once as each is laid, so that a look
    /// never reads the stones and pieces lying about a camp. A world not
    /// given its content yet ([`World::take_content`]) knows no food: it
    /// tells all it holds there.
    pub fn food_laid_in(&self, chunk: ChunkPos) -> impl Iterator<Item = &Item> + '_ {
        let sorted = self.food_materials.is_some();
        let food = self.food_ground.get(&chunk).filter(|_| sorted);
        let all = self.ground.get(&chunk).filter(|_| !sorted);
        food.into_iter()
            .flatten()
            .chain(all.into_iter().flat_map(BTreeMap::keys))
            .filter_map(|id| self.items.get(id))
    }

    /// A stored item by id (natural items are stored once taken).
    pub fn item(&self, id: ItemId) -> Option<&Item> {
        self.items.get(&id)
    }

    /// Notes a stored item lying in a chunk: a change to what the chunk
    /// holds, which bumps its version as an item taken does (D4).
    fn lay(&mut self, id: ItemId, chunk: ChunkPos) {
        let pos = self.items.get(&id).and_then(Item::pos);
        self.ground
            .get_or_insert_with(chunk, BTreeMap::new)
            .insert(id, pos);
        self.note_food(id, chunk);
        self.note_perishing(id);
        self.change(chunk, |_| {});
    }

    /// Notes the stored item `id` lying in `chunk` among its food, if it
    /// is food ([`World::food_laid_in`]).
    fn note_food(&mut self, id: ItemId, chunk: ChunkPos) {
        if let Some(food) = &self.food_materials
            && self
                .items
                .get(&id)
                .is_some_and(|item| food.contains(&item.material))
        {
            self.food_ground
                .get_or_insert_with(chunk, BTreeSet::new)
                .insert(id);
        }
    }

    /// Notes the stored item `id`, lying, among those the dawn's rot
    /// reads, if its material is gone after some journées
    /// ([`World::perishing`]).
    fn note_perishing(&mut self, id: ItemId) {
        if let Some(gone) = &self.gone_materials
            && self
                .items
                .get(&id)
                .is_some_and(|item| gone.contains(&item.material))
        {
            self.perishing.insert(id);
        }
    }

    /// Notes a stored item no longer lying in a chunk; its version bumps.
    fn lift(&mut self, id: ItemId, chunk: ChunkPos) {
        self.perishing.remove(&id);
        if let Some(ids) = self.ground.get_mut(&chunk) {
            ids.remove(&id);
            if ids.is_empty() {
                self.ground.remove(&chunk);
            }
        }
        if let Some(ids) = self.food_ground.get_mut(&chunk) {
            ids.remove(&id);
            if ids.is_empty() {
                self.food_ground.remove(&chunk);
            }
        }
        self.change(chunk, |_| {});
    }

    /// Makes the natural item `id` a stored one, lying where it was, and
    /// remembers it was taken: what a body does with it is then done to a
    /// stored item. Nothing when it is not a natural item still there.
    fn materialise(&mut self, id: ItemId) {
        if !self.natural || !items::is_natural(id) || self.is_taken(id) {
            return;
        }
        let chunk = items::chunk_of(id);
        if let Some(item) = self.natural_item(id) {
            let pos = item.pos();
            let today = self.day_now();
            self.items.insert(id, item);
            // Laid as a stored item where it lay: one change, counted once.
            self.ground
                .get_or_insert_with(chunk, BTreeMap::new)
                .insert(id, pos);
            self.note_food(id, chunk);
            self.note_perishing(id);
            self.change(chunk, |c| {
                c.taken.insert(items::slot_of(id), today);
            });
        }
    }

    /// Weighs a body's load again ([`Body::load_g`]), its loose food and
    /// what of it lies in a hollow it carries (D57): a thing put in a
    /// hollow that the body no longer carries is in its arms again.
    fn refresh_load(&mut self, index: usize, rules: &Content) {
        let body = &self.bodies[index];
        let (mut load, mut food, mut stowed) = (0_u32, 0_u32, 0_u32);
        let mut hollow = false;
        for item in body.inventory().filter_map(|id| self.item(id)) {
            load = load.saturating_add(item.mass_g);
            // A hollow it carries takes its arms, unless it lies in
            // another (amended 20 December 2026).
            hollow |= item.hollow_ml > 0
                && !item
                    .within
                    .is_some_and(|h| body.has(h) && self.item(h).is_some_and(|h| h.hollow_ml > 0));
            if rules
                .material(&item.material)
                .is_some_and(|m| m.food.is_some())
            {
                food = food.saturating_add(item.mass_g);
                if item.within.is_some_and(|hollow| {
                    body.has(hollow) && self.item(hollow).is_some_and(|h| h.hollow_ml > 0)
                }) {
                    stowed = stowed.saturating_add(item.mass_g);
                }
            }
        }
        let body = &mut self.bodies[index];
        (body.load_g, body.food_g, body.stowed_g) = (load, food, stowed);
        body.hollow_held = hollow;
        body.arms = body.arms.wrapping_add(1);
    }

    /// Grams a body carries in all, its items' own (the body keeps the
    /// result: [`Body::load_g`]).
    pub fn load_g(&self, body: &Body) -> u32 {
        body.inventory()
            .filter_map(|id| self.item(id))
            .map(Item::mass_g)
            .sum()
    }

    /// Lays `mass_g` grams of `material` on the ground at `pos`, made now.
    /// The material is the caller's responsibility: content is validated
    /// before the world is built.
    pub fn spawn_item(&mut self, material: &str, mass_g: u32, pos: Pos) -> ItemId {
        let id = ItemId(self.next_item);
        self.next_item += 1;
        self.items.insert(
            id,
            Item {
                id,
                material: material.to_owned(),
                mass_g: mass_g.max(1),
                made: self.tick,
                place: Place::Ground { pos },
                hollow_ml: 0,
                within: None,
                laid_by: None,
            },
        );
        self.lay(id, pos.chunk());
        id
    }

    /// Sets `id` standing at `at` within its tile, for the tests: where a
    /// body stands in a tile is what a walk leaves it at.
    #[cfg(test)]
    pub(crate) fn stand_at(&mut self, id: BodyId, at: FinePos) {
        if let Some(b) = self.bodies.iter_mut().find(|b| b.id == id) {
            assert_eq!(b.at.tile(), at.tile(), "within its own tile");
            b.at = at;
        }
    }

    /// Adds a body standing at `pos`. The tile must be passable.
    ///
    /// # Panics
    /// If `pos` is not a passable tile of the map.
    pub fn spawn_body(&mut self, pos: Pos) -> BodyId {
        assert!(self.map.is_passable(pos), "spawn on a passable tile");
        self.add_body(pos)
    }

    /// Adds a body standing at `pos`, grown, a man, with no kin: the
    /// callers set what differs.
    fn add_body(&mut self, pos: Pos) -> BodyId {
        let id = BodyId(self.next_body);
        self.next_body += 1;
        self.bodies.push(Body {
            heed: 0,
            burning_seen: BTreeSet::new(),
            id,
            at: pos.centre(),
            route: VecDeque::new(),
            goal: None,
            skirted: Skirted::Not,
            went: Vec::new(),
            grade: GradeMemo::default(),
            condition: Condition::healthy(),
            held: None,
            carried: Vec::new(),
            load_g: 0,
            food_g: 0,
            stowed_g: 0,
            hollow_held: false,
            arms: 0,
            work: None,
            making: None,
            lying: false,
            born_day: -25 * i64::from(self.calendar.days_per_age_year()),
            sex: Sex::Male,
            carried_by: None,
            milk_day: None,
            carrying_g: 0,
            mother: None,
            father: None,
            spouse: None,
            courting: None,
            pregnant: None,
            reserve_dawns: Vec::new(),
            asks: None,
            embraced_tick: None,
            seed: None,
            acting: false,
            names: Names::default(),
            name_side: NameSide::Father,
        });
        self.place_bodies(self.bodies.len() - 1);
        self.enter_chunk(id, pos.chunk());
        self.grow_due = true;
        id
    }

    /// The world's day now, counted from its first.
    pub fn today(&self) -> i64 {
        i64::try_from(self.tick.0 / self.calendar.ticks_per_day().max(1)).unwrap_or(i64::MAX)
    }

    /// [`World::today`], never negative: the journée the changes of the
    /// chunks are dated with.
    fn day_now(&self) -> u64 {
        u64::try_from(self.today()).unwrap_or(0)
    }

    /// How old a body is, in thousandths of an age-year (lot 3 B; D09,
    /// amended 24 November 2026: ages follow the age-year, not the cycle).
    pub fn age_milli(&self, body: &Body) -> u64 {
        let days = u64::try_from(self.today() - body.born_day).unwrap_or(0);
        days * 1000 / u64::from(self.calendar.days_per_age_year().max(1))
    }

    /// Sets a body's birth and sex (lot 3 B): `age_days` old today.
    pub fn set_birth(&mut self, id: BodyId, age_days: u64, sex: Sex) {
        let today = self.today();
        if let Some(index) = self.index_of(id) {
            let body = &mut self.bodies[index];
            body.born_day = today - i64::try_from(age_days).unwrap_or(i64::MAX);
            body.sex = sex;
            self.grow_due = true;
        }
    }

    /// Sets a body's parents (D49) when it was not born in the world: the
    /// vivarium's departure gives its children and infants a mother and a
    /// father among the camp's couples (lot 3 C). Nothing for an unknown
    /// body; a body is never its own parent. The child holds its parents'
    /// own names (D72), when they have one.
    pub fn set_parents(&mut self, id: BodyId, mother: Option<BodyId>, father: Option<BodyId>) {
        let mother = mother.filter(|&m| m != id);
        let father = father.filter(|&f| f != id);
        let name_of = |parent: Option<BodyId>| {
            parent
                .and_then(|p| self.body(p))
                .map(|p| p.names.own)
                .filter(|n| !n.is_none())
        };
        let (her_name, his_name) = (name_of(mother), name_of(father));
        if let Some(index) = self.index_of(id) {
            let body = &mut self.bodies[index];
            body.mother = mother;
            body.father = father;
            if let Some(name) = her_name {
                body.names.mother = name;
            }
            if let Some(name) = his_name {
                body.names.father = name;
            }
        }
    }

    /// Sets a body's fat reserve to `percent` of its whole (the life lot,
    /// 25 November 2026): the vivarium's start with an age pyramid gives
    /// its people unequal reserves rather than all full. Its whole is the
    /// content's for its age and sex (D47), as the next tick sizes it.
    /// Nothing for an unknown body; over 100, full.
    pub fn set_reserve_percent(&mut self, id: BodyId, percent: u32, rules: &Content) {
        let Some(index) = self.index_of(id) else {
            return;
        };
        let age = self.age_milli(&self.bodies[index]);
        let body = &mut self.bodies[index];
        let size = reserve_ppm(&rules.needs, &self.calendar, age, body.sex);
        let whole = rules.needs.reserve_j() * u64::from(size) / 1_000_000;
        body.condition.reserve_ppm = size;
        body.condition.deficit_j = whole * u64::from(100 - percent.min(100)) / 100;
        body.condition.wasted_j = 0;
        // Full, it is fed: its liver full, no ketosis (lot S2).
        if percent >= 100 {
            body.condition.sugar_lack_j = 0;
            body.condition.ketosis = 0;
        }
        self.grow_due = true;
    }

    /// Whether `body` has milk now (O21): she gave birth or nursed within
    /// the days her milk keeps; what she feels of her own breast.
    #[must_use]
    pub fn has_milk(&self, body: &Body, rules: &Content) -> bool {
        body.has_milk(self.today(), self.milk_dries_days(&rules.needs))
    }

    /// `woman` nurses from today (O21): her milk as on the day she gave
    /// birth. For a world's founders, born before it with an infant at
    /// the breast; a birth in the world sets it by itself.
    pub fn nursing(&mut self, woman: BodyId) {
        let today = self.today();
        if let Some(i) = self.index_of(woman) {
            self.bodies[i].milk_day = Some(today);
        }
    }

    /// Gives the infant `infant` to `carrier` to carry and nurse (lot 3 B):
    /// it stands where its carrier stands from now on. False when either
    /// is unknown or they are the same.
    pub fn carry(&mut self, carrier: BodyId, infant: BodyId) -> bool {
        if carrier == infant || self.index_of(carrier).is_none() {
            return false;
        }
        let Some(index) = self.index_of(infant) else {
            return false;
        };
        let body = &mut self.bodies[index];
        body.carried_by = Some(carrier);
        body.route.clear();
        body.goal = None;
        body.work = None;
        self.grow_due = true;
        true
    }

    /// Adds a body on the grass nearest the camp where no body stands and
    /// no trunk grows, searching in growing squares: a player's body,
    /// born there (provisional, until souls choose their bodies, D34).
    /// `None` when the map has no such tile.
    pub fn spawn_at_camp(&mut self) -> Option<BodyId> {
        self.spawn_near(self.map.camp())
    }

    /// A body is born on the free grass nearest `camp`, as at the map's
    /// camp ([`World::spawn_at_camp`]): a tribe's own camp (D41, the
    /// vivarium's two tribes). None when no free grass is left.
    pub fn spawn_near(&mut self, camp: Pos) -> Option<BodyId> {
        let taken: BTreeSet<Pos> = self.bodies.iter().map(Body::pos).collect();
        let reach =
            i32::try_from(self.map.width().max(self.map.height())).expect("map fits in i32");
        let trunks = self.trunks();
        let free = |p: Pos| {
            self.map.get(p) == Some(Terrain::Grass) && !taken.contains(&p) && !trunks.blocks(p)
        };
        let pos = (0..=reach).find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .filter(|(dx, dy)| dx.abs() == r || dy.abs() == r)
                .map(|(dx, dy)| Pos::new(camp.x + dx, camp.y + dy))
                .find(|p| free(*p))
        })?;
        Some(self.spawn_body(pos))
    }

    /// The ticks `id` toiled since the day began and the fatigue it felt
    /// over them, summed, in points (D61).
    #[must_use]
    pub fn effort_today(&self, id: BodyId) -> Effort {
        self.effort.get(id).copied().unwrap_or_default()
    }

    /// Is it night? The day starts at dawn; night covers its last part,
    /// shorter in summer than in winter (D09).
    pub fn is_night(&self, rules: &Content) -> bool {
        let now = self.time();
        now.tick_of_day * 100
            >= u64::from(rules.needs.night_from_percent.get(now.season))
                * self.calendar.ticks_per_day()
    }

    /// How many of the ticks `from..to` from now are night ([`World::is_night`]):
    /// the ticks the night's cold raises a body out of every warmth by the
    /// law of the body (the falling light, 17 December 2026: the cold a
    /// body will feel, read on the world's own law).
    #[must_use]
    pub fn night_ticks_ahead(&self, rules: &Content, (from, to): (u64, u64)) -> u64 {
        let per_day = self.calendar.ticks_per_day().max(1);
        let now = self.tick.0;
        let (mut t, end) = (now.saturating_add(from), now.saturating_add(to));
        let mut night = 0;
        while t < end {
            let time = self.calendar.time_at(Tick(t));
            let start = t - time.tick_of_day;
            let dusk = start
                + (u64::from(rules.needs.night_from_percent.get(time.season)) * per_day)
                    .div_ceil(100);
            let stop = end.min(start + per_day);
            night += stop.saturating_sub(dusk.max(t));
            t = stop;
        }
        night
    }

    /// Items lying on `pos` or on one of its eight neighbours, stored and
    /// natural, in id order.
    pub fn items_within_reach(&self, pos: Pos) -> Vec<Item> {
        let near = |p: Pos| (p.x - pos.x).abs() <= 1 && (p.y - pos.y).abs() <= 1;
        let mut chunks: Vec<ChunkPos> = [(-1, -1), (1, 1), (-1, 1), (1, -1)]
            .iter()
            .map(|(dx, dy)| Pos::new(pos.x + dx, pos.y + dy).chunk())
            .collect();
        chunks.sort_unstable_by_key(|c| (c.x, c.y));
        chunks.dedup();
        let mut here: Vec<Item> = chunks
            .into_iter()
            .flat_map(|c| self.items_in(c))
            .filter(|i| i.pos().is_some_and(near))
            .collect();
        here.sort_by_key(|i| i.id);
        here
    }

    /// Takes a stored item out of the world, wherever it is.
    fn remove_item(&mut self, id: ItemId) -> Option<Item> {
        let item = self.items.remove(&id)?;
        if let Some(pos) = item.pos() {
            self.lift(id, pos.chunk());
        }
        Some(item)
    }

    /// A walk ordered to `body` toward `target`: its search asked in its
    /// lane, with what a step into flames costs it (`heed`, block 4, 16
    /// December 2026), kept for its searches and looks again.
    fn order_walk(&mut self, body: BodyId, target: Pos, heed: u32) {
        if let Some(index) = self.index_of(body) {
            self.bodies[index].heed = heed;
            // An order that heeds what burns is weighed against what the
            // body sees burning now (`plan_kept_how`): until it is, the
            // body does not walk on along a way that did not weigh it (the
            // attention lot, 17 December 2026: a walk never steps onto a
            // tile it sees burning that its way did not price).
            if heed > 0 {
                self.bodies[index].route.clear();
            }
        }
        let lane = self.lane(body);
        self.searches.ask(body, Some(target), lane);
    }

    /// Queues an intention for the next tick.
    pub fn queue(&mut self, intention: Intention) {
        // A walk's target is brought near the map here, before any lane
        // or search holds it: a client's coordinate at the ends of `i32`
        // (D03) overflowed the walk's arithmetic (the second audit of 20
        // November 2026). A target off the map stays off the map: the
        // walk toward it stops at the map's edge, as before.
        let intention = match intention {
            Intention::MoveTo { body, target, heed } => Intention::MoveTo {
                body,
                target: self.map.clamp(target),
                heed,
            },
            Intention::Follow {
                body,
                leader,
                target,
            } => Intention::Follow {
                body,
                leader,
                target: self.map.clamp(target),
            },
            other => other,
        };
        self.pending.push(intention);
    }

    /// Every body on a route walks its tick, and pays the walk (D50,
    /// amended 24 November 2026).
    fn walk_all(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let per_second = f64::from(self.calendar.ticks_per_second());
        // The sky's light, the same for every body this tick.
        let mut sight = self.sky_sight(rules);
        for index in 0..self.bodies.len() {
            if self.bodies[index].route.is_empty() {
                continue;
            }
            let body = &self.bodies[index];
            let speed = loaded_speed(&rules.movement, body.burden_g())
                * body.condition.walk_pace_percent(&rules.needs)
                / 100
                * self.dark_pace_in(body.pos(), rules, &mut sight)
                / 1000;
            let before = self.bodies[index].pos().chunk();
            let from = self.bodies[index].at;
            // The slope it walks on (M2 of « apprendre », lot 2), read
            // again when it steps onto a new tile or heads elsewhere.
            let toward = self.bodies[index].route.front().copied();
            let key = (from.tile(), toward.map_or(from.tile(), FinePos::tile));
            let grade = match self.bodies[index].grade.0 {
                Some((tile, to, grade)) if (tile, to) == key => grade,
                _ => {
                    let grade = grade_permille(|p| self.height_dm(p), from, toward);
                    self.bodies[index].grade.0 = Some((key.0, key.1, grade));
                    grade
                }
            };
            walk(
                &mut self.bodies[index],
                &self.map,
                &rules.movement,
                (speed, grade.map_or(1000, slope_pace_permille)),
                per_second,
                events,
            );
            let body = &mut self.bodies[index];
            let (dx, dy) = (
                i64::from(body.at.x) - i64::from(from.x),
                i64::from(body.at.y) - i64::from(from.y),
            );
            let capacity = u64::from(rules.movement.carry_capacity_g.max(1));
            let load_permille =
                u32::try_from((u64::from(body.load_g) * 1000 / capacity).min(1000)).unwrap_or(1000);
            // A metre walked stands for the real metres of the body's hour
            // (lot 1c): it tires and spends as a real hour's walk does.
            let scale = rules
                .movement
                .walk_scale_permille(self.calendar.seconds_per_day());
            let effort = u64::from(grade.map_or(1000, slope_effort_permille)) * scale / 1000;
            body.condition.walked_on(
                dx.unsigned_abs().pow(2) + dy.unsigned_abs().pow(2),
                load_permille,
                u32::try_from(effort).unwrap_or(u32::MAX),
                &rules.needs,
            );
            let after = self.bodies[index].pos().chunk();
            if after != before {
                let id = self.bodies[index].id;
                self.leave_chunk(id, before);
                self.enter_chunk(id, after);
            }
            // A step onto another tile stirs those asleep near it, as
            // getting up or lying down there does (D70, amended 30
            // December 2026).
            if self.bodies[index].pos() != from.tile() {
                self.stir(index, from.tile(), rules, events);
            }
        }
    }

    /// Advances the world by exactly one fixed tick under the content's
    /// rules, appending the events of that tick to `events`.
    pub fn step(&mut self, rules: &Content, events: &mut Vec<Event>) {
        if let Some(notes) = &mut self.plan_notes {
            notes.clear();
        }
        let was_night = self.is_night(rules);
        self.tick.0 += 1;
        self.now = (self.tick, self.calendar.time_at(self.tick));
        let now = self.time();
        if now.is_day_start() {
            events.push(Event::DayStarted { day: now.day });
            self.spoil(rules, events);
            self.rot_away(rules, events);
            self.wood_back(events);
            self.wood_to_ground(rules, events);
            self.water_day(rules, events);
        }
        if now.is_day_start() {
            self.forget_gone_picks();
        }
        if now.is_season_start() {
            events.push(Event::SeasonStarted {
                year: now.cycle,
                season: now.season,
            });
        }
        if now.is_day_start() {
            let nights = self.calendar().age_quarter_days(now.age_quarter);
            self.conceive(rules, now.day, nights);
        }
        if now.is_day_start() {
            self.mark_reserves(rules);
        }
        let night = self.is_night(rules);
        if night && !was_night {
            events.push(Event::NightFell { day: now.day });
        }

        // Orders to walk join their body's lane of searches; any other
        // intention is applied at once. A body that walked straight for
        // want of a way and stopped joins it too, to look again from
        // where it stands. The searches then run in turn under the cap
        // of work (D32).
        self.embraces_end(rules, events);
        let pending = std::mem::take(&mut self.pending);
        for intention in pending {
            self.embrace_cut(&intention);
            // An infant does nothing of itself: carried, or left where its
            // carrier died, it cannot walk (lot 3 B).
            let infant = self
                .body(intention.body())
                .is_some_and(|b| self.is_infant(b, rules));
            // Any order but to sleep or to be woken gets a body lying down
            // on its feet (amended 3 December 2026).
            if !matches!(intention, Intention::Sleep { .. } | Intention::Wake { .. })
                && let Some(index) = self.index_of(intention.body())
                && self.bodies[index].lying
            {
                self.bodies[index].lying = false;
                // Getting up stirs those asleep near it (D70).
                self.stir(index, self.bodies[index].pos(), rules, events);
            }
            if infant {
                if let Intention::MoveTo { body, target, .. }
                | Intention::Follow { body, target, .. } = intention
                {
                    events.push(Event::MoveRefused {
                        body,
                        target,
                        reason: Blockage::NoWay,
                    });
                }
                continue;
            }
            if let Intention::Follow {
                body,
                leader,
                target,
            } = intention
            {
                if self.follow(body, leader, rules, events) {
                    continue;
                }
                let lane = self.lane(body);
                self.searches.ask(body, Some(target), lane);
            } else if let Intention::MoveTo { body, target, heed } = intention {
                self.order_walk(body, target, heed);
            } else {
                self.apply(&intention, rules, events);
            }
        }
        for index in 0..self.bodies.len() {
            let body = &self.bodies[index];
            if body.goal.is_some()
                && body.route.is_empty()
                && !body.condition.asleep
                && !self.searches.waiting.contains_key(&body.id)
            {
                let (id, lane) = (body.id, self.lane(body.id));
                self.searches.ask(id, None, lane);
            }
        }
        let searched = std::time::Instant::now();
        self.search(rules, events);
        self.path_nanos += u64::try_from(searched.elapsed().as_nanos()).unwrap_or(u64::MAX);

        self.walk_all(rules, events);

        self.follow_carriers();
        self.labour(rules, events);
        self.make(rules, events);
        self.burn(rules, events);
        self.fare(rules, night, now.is_day_start(), events);
        self.live(rules, now.tick_of_day, events);
    }

    /// Tells the world which bodies a player pilots, all of them: their
    /// path searches go in the players' lane, with its share of the work
    /// (D32). The server's input, as intentions are; never persisted.
    pub fn set_piloted(&mut self, bodies: impl IntoIterator<Item = BodyId>) {
        self.piloted = bodies.into_iter().collect();
    }

    /// Tells the world where each mind holds its home (D49, amended 24
    /// November 2026): the brains' input, as intentions are; never
    /// persisted.
    pub fn set_homes(&mut self, homes: impl IntoIterator<Item = (BodyId, Pos)>) {
        self.homes = homes.into_iter().collect();
    }

    /// The home a body's mind holds, as the brains told
    /// ([`World::set_homes`]).
    #[must_use]
    pub fn home_of(&self, body: BodyId) -> Option<Pos> {
        self.homes.get(&body).copied()
    }

    /// Tells the world the campement of each mind's home and its fire
    /// (D64): the brains' input, never persisted. A body of no campement
    /// has the hearth of its home's place, as before.
    pub fn set_camps(&mut self, camps: impl IntoIterator<Item = (BodyId, u32, Pos)>) {
        self.camps = camps.into_iter().map(|(b, c, f)| (b, (c, f))).collect();
    }

    /// The lane of a body's searches.
    fn lane(&self, body: BodyId) -> usize {
        if self.piloted.contains(&body) {
            PLAYERS
        } else {
            OTHERS
        }
    }

    /// Runs the waiting searches under the tick's cap of work (D32): the
    /// players' lane up to its share, the others' up to theirs and what
    /// the players left, the players' again with what the others left.
    /// In each lane, in the order they came; the search at the head runs
    /// as long as any of its share is left, even past it, and the next
    /// tick repays the excess: none waits for ever. Every search counts
    /// one tile at least.
    fn search(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let movement = &rules.movement;
        let cap = u64::from(movement.search_work_per_tick);
        let allowance = cap.saturating_sub(self.searches.owed);
        self.searches.owed = self.searches.owed.saturating_sub(cap);
        let players = allowance * u64::from(movement.player_share_percent.min(100)) / 100;
        let mut used = [0u64; 2];
        let mut run = |world: &mut Self, lane: usize, limit: u64, used: &mut [u64; 2]| {
            while used[lane] < limit {
                let Some((body, order)) = world.searches.pop(lane) else {
                    break;
                };
                used[lane] += u64::from(world.run_search(body, order, rules, events).max(1));
            }
        };
        run(self, PLAYERS, players, &mut used);
        let spare = if self.searches.lanes[PLAYERS].is_empty() {
            players.saturating_sub(used[PLAYERS])
        } else {
            0
        };
        let others = allowance - players + spare;
        run(self, OTHERS, others, &mut used);
        if self.searches.lanes[OTHERS].is_empty() {
            let spare = others.saturating_sub(used[OTHERS]);
            run(self, PLAYERS, players + spare, &mut used);
        }
        self.searches.owed += (used[PLAYERS] + used[OTHERS]).saturating_sub(allowance);
    }

    /// One waiting search: a body's order to walk, or a look again. The
    /// tiles it expanded.
    fn run_search(
        &mut self,
        id: BodyId,
        order: Option<Pos>,
        rules: &Content,
        events: &mut Vec<Event>,
    ) -> u32 {
        let Some(index) = self.index_of(id) else {
            if let Some(target) = order {
                events.push(Event::MoveRefused {
                    body: id,
                    target,
                    reason: Blockage::NoWay,
                });
            }
            return 0;
        };
        if let Some(target) = order {
            self.wake(index, events);
            return self.set_off(index, target, true, rules, events);
        }
        let body = &self.bodies[index];
        match body.goal {
            Some(goal) if body.route.is_empty() && !body.condition.asleep => {
                self.look_again(index, goal, rules, events)
            }
            _ => 0,
        }
    }

    /// Lets every body hunger, freeze, tire, rest, heal — and die.
    /// Whether a body is still an infant, carried and nursed (lot 3 B).
    pub fn is_infant(&self, body: &Body, rules: &Content) -> bool {
        rules.needs.ages.is_infant(self.age_milli(body))
    }

    /// Sets each body's size, burn and pace from its age and sex, and
    /// what its carrier bears of it; weans the infants grown old enough:
    /// set down where their carrier stands, they walk from now on.
    fn grow(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let ages = &rules.needs.ages;
        let life = self.life;
        let mut carrying: BTreeMap<BodyId, u32> = BTreeMap::new();
        for index in 0..self.bodies.len() {
            let age = self.age_milli(&self.bodies[index]);
            let body = &mut self.bodies[index];
            let Some(carrier) = body.carried_by else {
                continue;
            };
            if ages.is_infant(age) {
                *carrying.entry(carrier).or_default() += ages.infant_mass_g(age);
            } else {
                body.carried_by = None;
                events.push(Event::BodyStopped {
                    body: body.id,
                    at: body.at,
                });
            }
        }
        for index in 0..self.bodies.len() {
            let age = self.age_milli(&self.bodies[index]);
            let body = &mut self.bodies[index];
            let size = ages.size_permille(age, body.sex);
            body.carrying_g = carrying.get(&body.id).copied().unwrap_or(0);
            let nursing = body.sex == Sex::Female && body.carrying_g > 0;
            let c = &mut body.condition;
            c.size_permille = size;
            c.reserve_ppm = reserve_ppm(&rules.needs, &self.calendar, age, body.sex);
            // A nursing woman needs more; a pregnant one too (D49, when
            // the life rule plays), the nursing taking over once the child
            // is born. One adopting an infant while she carries another
            // unborn needs the nursing's.
            c.burn_permille = if nursing {
                size * ages.nursing_percent / 100
            } else if life && body.pregnant.is_some() {
                size * rules.needs.life.pregnant_percent / 100
            } else {
                size
            };
            // One carrying an infant goes slower (D56).
            let carrying = if body.carrying_g > 0 {
                ages.carrying_pace_percent
            } else {
                100
            };
            c.age_pace_percent = ages.age_pace_percent(age) * carrying / 100;
        }
    }

    /// The infants stand where their carriers stand.
    /// Carriers are never carried themselves: each is looked up where
    /// it stands, no map of every body made a tick.
    fn follow_carriers(&mut self) {
        for index in 0..self.bodies.len() {
            let Some(carrier) = self.bodies[index].carried_by else {
                continue;
            };
            let Some(there) = self.index_of(carrier).map(|i| self.bodies[i].at) else {
                continue;
            };
            let before = self.bodies[index].pos().chunk();
            self.bodies[index].at = there;
            let after = there.tile().chunk();
            if after != before {
                let id = self.bodies[index].id;
                self.leave_chunk(id, before);
                self.enter_chunk(id, after);
            }
        }
    }

    /// The infants a dead carrier bore are left lying where it died (D47,
    /// D49, amended 1 December 2026: no telepathy; before, the world gave
    /// them at once to the nearest woman, who saw nothing and did
    /// nothing). One who sees an infant lying alone takes it up
    /// ([`Intention::Carry`]), as the brain decides.
    fn orphan(&mut self, carrier: BodyId) {
        for body in &mut self.bodies {
            if body.carried_by == Some(carrier) {
                body.carried_by = None;
            }
        }
        self.grow_due = true;
    }

    /// The journées a woman's milk keeps without a suckling (O21): the
    /// content's `life.milk_dries_age_days`, days of a life, at this
    /// world's pace of ages, a whole journée at least.
    fn milk_dries_days(&self, needs: &content::Needs) -> i64 {
        let per_age_year = u64::from(self.calendar.days_per_age_year());
        let days = u64::from(needs.life.milk_dries_age_days) * per_age_year;
        i64::try_from(days.div_ceil(365).max(1)).unwrap_or(i64::MAX)
    }

    /// Every body's state as a carrier, for the infants it nurses: whether
    /// it has milk (a woman who nursed lately, O21, whose reserve is not
    /// spent), its cold, fatigue and sleep.
    /// Only the bodies carrying one: a handful, read by id, where every
    /// body's state was gathered each tick for them.
    /// In id order, each carrier once.
    fn carriers(&self, needs: &content::Needs) -> Vec<(BodyId, (bool, Gauge, Gauge, bool))> {
        let mut by: Vec<BodyId> = self.bodies.iter().filter_map(|b| b.carried_by).collect();
        by.sort_unstable();
        by.dedup();
        let (today, dries) = (self.today(), self.milk_dries_days(needs));
        by.into_iter()
            .filter_map(|id| self.body(id))
            .map(|b| {
                let c = &b.condition;
                let milk = b.has_milk(today, dries) && c.deficit_j < c.reserve_j(needs);
                (b.id, (milk, c.cold, c.fatigue, c.asleep))
            })
            .collect()
    }

    /// At dawn, each wound hurts as its law says by its age, the healed
    /// gone, and the gauge of pain is the strongest left (lot D1, 13
    /// December 2026). Nothing without the content's `pain`.
    fn heal_wounds(&mut self, rules: &Content) {
        let Some(law) = &rules.needs.pain else {
            return;
        };
        let today = u32::try_from(self.today()).unwrap_or(u32::MAX);
        for body in &mut self.bodies {
            let c = &mut body.condition;
            if c.wounds.is_empty() {
                continue;
            }
            c.wounds
                .retain_mut(|w| match w.pain_after(law, today.saturating_sub(w.day)) {
                    Some(pain) => {
                        w.pain = pain;
                        true
                    }
                    None => false,
                });
            c.pain = c.wounds.iter().map(|w| w.pain).max().unwrap_or(0);
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "each body's gauges for the tick, read in order"
    )]
    fn fare(&mut self, rules: &Content, night: bool, day_start: bool, events: &mut Vec<Event>) {
        let per_day = self.calendar.ticks_per_day();
        let step = |rate_per_day: u32| u64::from(rate_per_day) * GAUGE_SCALE / per_day;
        let needs = &rules.needs;
        let tick = self.tick.0;
        let season = self.time().season;
        let dusk_tick = per_day * u64::from(needs.night_from_percent.get(season)) / 100;
        let hour = needs.sleep.as_ref().map_or(0, |sleep| {
            sleep.hour_milli(self.time().tick_of_day, per_day, dusk_tick)
        });
        let mut at_hour = needs.sleep.as_ref().map(|sleep| sleep.at_hour(hour));
        // The body clock's part of the hunger felt (felt hunger, 23
        // December 2026); none without the clock.
        let clock = needs
            .sleep
            .as_ref()
            .map_or(1000, |_| needs.hunger_clock.permille(hour));
        // Size, burn and pace follow the age, which moves once a day,
        // and what changed among the bodies since (`grow_due`).
        if day_start {
            self.effort.clear();
        }
        if day_start {
            self.heal_wounds(rules);
        }
        if day_start || self.grow_due {
            self.grow(rules, events);
            self.grow_due = false;
        }
        // The carriers' state is read for the nursed infants alone.
        let carriers = if self.bodies.iter().any(|b| b.carried_by.is_some()) {
            self.carriers(needs)
        } else {
            Vec::new()
        };
        // An infant at her breast keeps her milk (O21).
        let today = self.today();
        for (id, _) in carriers.iter().filter(|(_, c)| c.0) {
            if let Some(index) = self.index_of(*id) {
                self.bodies[index].milk_day = Some(today);
            }
        }
        let mut died = Vec::new();
        // An infant is one younger than the journées of its weaning age,
        // counted once for the tick ([`content::Ages::infant_days`]).
        let infant_days = needs
            .ages
            .infant_days(u64::from(self.calendar.days_per_age_year().max(1)));
        // The gut's rate for a grown body this tick (each body's by its
        // size below).
        let passed = (needs.gut_j_per_hour() * 24 * tick / per_day
            - needs.gut_j_per_hour() * 24 * tick.saturating_sub(1) / per_day)
            .max(1);
        let mut cursor = 0;
        for body in &mut self.bodies {
            // An infant sleeps where it is carried or laid (amended 3
            // December 2026: it lies as one lying down).
            let infant = u64::try_from(today - body.born_day).unwrap_or(0) < infant_days;
            let lying = body.lying || infant;
            let before = body.condition.summary();
            let effort = !body.route.is_empty() || body.work.is_some();
            let toil = body.toil(rules);
            let nursed = body.carried_by.and_then(|by| {
                let at = carriers.binary_search_by_key(&by, |(b, _)| *b).ok()?;
                Some(carriers[at].1)
            });
            let c = &mut body.condition;
            c.clock_permille = clock;
            // What it burns this tick, in joules: whole, the remainders
            // carried over the day, so a day burns its need exactly. An
            // infant nursed burns nothing of its own: its carrier does.
            let need = c.need_j_per_day(needs);
            let exertion = if c.asleep {
                content::Exertion::Rest {
                    asleep: true,
                    fed: false,
                }
            } else {
                toil.exertion
            };
            let rate = c.burn_j_per_day(needs, exertion);
            // The gut passes on what was eaten at its steady rate (lot 1d,
            // [`Condition::gut_passes_j`]): into the body, its
            // fat (the energy enters as it passes, not at swallowing) and
            // its liver's store of sugar, till it is full (lot S2); the
            // meal's grams leave with its joules, the duodenum metering
            // energy (Hunt and Stubbs 1975): the grams a day at what its gut
            // holds a joule, the remainders carried over the day as the
            // burn's (a gram a tick is more than it passes).
            let moved = c.gut_passes_j(passed);
            if c.gut_j > 0 {
                let day_j =
                    needs.gut_j_per_hour() * 24 * u64::from(c.size_permille.min(1000)) / 1000;
                let day_g =
                    u64::try_from(u128::from(c.gut_g) * u128::from(day_j) / u128::from(c.gut_j))
                        .unwrap_or(u64::MAX);
                let gone_g = day_g * tick / per_day - day_g * tick.saturating_sub(1) / per_day;
                c.gut_g = c.gut_g.saturating_sub(gone_g);
                c.gut_j -= moved;
                if c.gut_j == 0 {
                    c.gut_g = 0;
                }
                c.refill(moved);
                c.sugar_lack_j = c.sugar_lack_j.saturating_sub(moved);
                c.intestine_j += moved;
            }
            // The small intestine absorbs what it holds, falling by e each
            // [`INTESTINE_TAU_MINUTES`] (lot 1d, last round); under a
            // kilojoule with nothing flowing in from the stomach, all of it.
            let absorbed = (c.intestine_j * 1_440).div_ceil(INTESTINE_TAU_MINUTES * per_day);
            c.intestine_j = c.intestine_j.saturating_sub(absorbed);
            if c.intestine_j < 1_000 && c.gut_j == 0 {
                c.intestine_j = 0;
            }
            let burn = rate * tick / per_day - rate * tick.saturating_sub(1) / per_day;
            let walked_j = std::mem::take(&mut c.walked_j);
            if let Some((true, cold, fatigue, asleep)) = nursed {
                // On its carrier's breast and back: fed, watered, as warm
                // and as rested as she is.
                c.refill(burn);
                c.sugar_lack_j = 0;
                c.ketosis = 0;
                c.set_appetite(needs);
                c.vitality.raise(step(needs.vitality_regain_per_day));
                c.thirst = Gauge::at(0);
                c.cold = cold;
                c.fatigue = fatigue;
                c.asleep = asleep;
                if c.summary() != before {
                    events.push(Event::ConditionChanged {
                        body: body.id,
                        summary: c.summary(),
                    });
                }
                continue;
            }
            c.spend(needs, burn);
            c.feed_brain(needs, burn + walked_j, (tick, per_day));
            // Its day's effort, found once for the tick.
            let day = self.effort.at(&mut cursor, body.id);
            if let Some(felt) = c.tire(needs, toil, per_day) {
                // Its pace counts only walking or gathering.
                let pace = if toil.walking || toil.gathering {
                    c.pace_percent(needs)
                } else {
                    0
                };
                let slowed = toil.walking && pace < c.pace_at(needs, content::Spent::default());
                day.ticks = day.ticks.saturating_add(1);
                day.felt += u64::from(felt);
                day.walking += u32::from(toil.walking);
                day.slowed += u32::from(slowed);
                if toil.walking {
                    day.walk_pace += u64::from(pace);
                } else if toil.gathering {
                    day.gathering += 1;
                    day.gather_pace += u64::from(pace);
                } else {
                    day.hands += 1;
                }
            }
            c.set_appetite(needs);
            let thirst_before = c.thirst.0;
            // The gut loses water (D68, amended 3 December 2026).
            let losing = match (c.showing(), &needs.illness) {
                (Some(Ailment::Gut), Some(illness)) => 100 + u64::from(illness.gut_thirst_percent),
                _ => 100,
            };
            if needs.thirst_by_burn && need > 0 {
                // Its thirst at the rate of what it burns (D61, amended 1
                // December 2026): its whole day's need, the thirst of a day.
                // A body that needs nothing (hunger off) thirsts as before.
                let heat = u64::from(needs.thirst_heat_percent.get(season));
                c.thirst.raise(
                    u64::from(needs.thirst_per_day) * GAUGE_SCALE * heat * (burn + walked_j)
                        / (need.max(1) * 100)
                        * losing
                        / 100,
                );
            } else {
                c.thirst
                    .raise(thirst_raise(needs, season, effort, per_day) * losing / 100);
            }
            day.burnt_j += burn + walked_j;
            day.walked_j += walked_j;
            let rise = c.thirst.0.saturating_sub(thirst_before);
            if toil.toiling && !c.asleep {
                day.thirst.0 += rise;
            } else if !c.asleep {
                day.idle += 1;
                day.thirst.1 += rise;
            }
            if night {
                // What burns near it keeps part of the night's cold off
                // (D62): the share of the warmth it needs that it receives.
                let spared = u64::from(self.fires.warmth_of(body.id).min(1000));
                c.cold
                    .raise(step(night_cold(needs, season)) * (1000 - spared) / 1000);
            } else {
                c.cold.lower(step(needs.cold_relief_per_day));
            }
            if let (Some(sleep), Some(at_hour)) = (&needs.sleep, at_hour.as_mut()) {
                // One law, the same by day and by night (D34, amended 1
                // December 2026): the pressure against the body clock's
                // thresholds, raised by what keeps the body awake.
                let need = sleep.need_of(
                    c.pressing_points(needs),
                    c.thirst_felt(needs),
                    c.cold.points(),
                );
                c.fatigue = Gauge(sleep.pressure(
                    c.fatigue.0,
                    u64::from(GAUGE_MAX) * GAUGE_SCALE,
                    c.asleep,
                    1,
                    per_day,
                ));
                let tenths = c.fatigue.0 / (GAUGE_SCALE / 10);
                if c.asleep {
                    if tenths <= at_hour.wake_tenths(need) {
                        c.asleep = false;
                    }
                } else if tenths >= at_hour.onset_tenths(toil.toiling, need)
                    && (lying || tenths >= u64::from(sleep.upright_collapse_points) * 10)
                {
                    // Only lying down does a body fall asleep at its
                    // threshold; standing or walking, only exhausted
                    // (amended 3 December 2026): one falls asleep at rest,
                    // lying, never on its feet but overcome.
                    c.asleep = true;
                    // Overcome on its way, it stops there: told as any
                    // stop, or those who saw it set off would walk it on.
                    if !body.route.is_empty() {
                        events.push(Event::BodyStopped {
                            body: body.id,
                            at: body.at,
                        });
                    }
                    body.route.clear();
                    body.forget_way();
                }
            } else if c.asleep {
                c.fatigue.lower(step(needs.rest_per_day_asleep));
                // Rested, one sleeps on through the night and wakes with the day.
                if c.fatigue.is_empty() && !night {
                    c.asleep = false;
                }
            } else {
                c.fatigue.raise(step(needs.fatigue_per_day_awake));
                if c.fatigue.is_full() {
                    c.asleep = true;
                    // Collapsing on its way, it stops there: told as any
                    // stop, or those who saw it set off would walk it on.
                    if !body.route.is_empty() {
                        events.push(Event::BodyStopped {
                            body: body.id,
                            at: body.at,
                        });
                    }
                    body.route.clear();
                    body.forget_way();
                }
            }
            let c = &mut body.condition;
            let mut cause = None;
            // Hunger itself does no harm: the fat is burnt first, then
            // the last reserve, and only a body with nothing left to burn
            // dies of it (lot 3; model B, 23 December 2026).
            if c.is_spent(needs) {
                c.vitality = Gauge::at(0);
                cause = Some(Death::Starved);
            }
            if c.cold.is_full() {
                c.vitality.lower(step(needs.freezing_per_day));
                cause = cause.or(Some(Death::Froze));
            }
            // The gauge's top is the water loss that kills (lot S1, 15
            // December 2026): its vitality is no longer thirst's buffer.
            if c.thirst.is_full() {
                c.vitality = Gauge::at(0);
                cause = Some(Death::Dehydrated);
            }
            if cause.is_none() {
                c.vitality.raise(step(needs.vitality_regain_per_day));
            }
            if c.vitality.is_empty() {
                died.push((body.id, cause.expect("only a full need drains vitality")));
            } else if c.summary() != before {
                events.push(Event::ConditionChanged {
                    body: body.id,
                    summary: c.summary(),
                });
            }
        }
        for (id, cause) in died {
            self.die(id, cause, rules, events);
        }
    }

    /// Turns a body into a corpse on the ground.
    fn die(&mut self, id: BodyId, cause: Death, rules: &Content, events: &mut Vec<Event>) {
        let Some(index) = self.index_of(id) else {
            return;
        };
        let body = self.bodies.remove(index);
        self.body_at.remove(&id);
        self.place_bodies(index);
        if self.fallen.len() >= FALLEN_KEPT {
            self.fallen.pop_front();
        }
        self.fallen.push_back(body.clone());
        self.grow_due = true;
        let at = body.pos();
        self.leave_chunk(id, at.chunk());
        self.orphan(id);
        // The dead leaves the world and keeps nothing of it; its children
        // keep its id as their parent. The register keeps it as its
        // spouse's spouse (D49, amended 29 December 2026: the written
        // widowhood left); one who believes it dead after a long absence
        // has its link undone ([`World::unlink`]).
        for item in body.inventory().collect::<Vec<_>>() {
            // The water it carried runs out (amended 29 November 2026).
            if self.is_liquid(item, rules) {
                if let Some(gone) = self.items.remove(&item) {
                    events.push(Event::WaterLost {
                        ml: gone.mass_g,
                        why: water::Lost::Spilt,
                    });
                }
                continue;
            }
            let Some(dropped) = self.items.get_mut(&item) else {
                continue;
            };
            dropped.place = Place::Ground { pos: at };
            dropped.within = None;
            // Its things lie as its own (N1): laid by the dead.
            dropped.laid_by = Some(id);
            let material = dropped.material.clone();
            let mass_g = dropped.mass_g;
            self.lay(item, at.chunk());
            let version = self.chunk_version(at.chunk());
            events.push(Event::ItemAdded {
                item,
                material,
                mass_g,
                at,
                version,
                by: Some(id),
            });
        }
        let corpse_g = rules.material("corpse").map_or(1, Material::mass_g);
        let corpse = self.spawn_item("corpse", corpse_g, at);
        self.corpses.insert(corpse, id);
        events.push(Event::ItemAdded {
            item: corpse,
            material: "corpse".to_owned(),
            mass_g: corpse_g,
            at,
            version: self.chunk_version(at.chunk()),
            by: None,
        });
        events.push(Event::BodyDied {
            body: id,
            cause,
            at,
            corpse,
        });
    }

    /// Advances the world by `n` fixed ticks, appending events to `events`.
    pub fn advance(&mut self, n: u64, rules: &Content, events: &mut Vec<Event>) {
        for _ in 0..n {
            self.step(rules, events);
        }
    }

    #[allow(clippy::too_many_lines, reason = "one arm an intention")]
    fn apply(&mut self, intention: &Intention, rules: &Content, events: &mut Vec<Event>) {
        // An act on an item is judged by the body's reach and eyes before
        // anything is done or told of the item (the security audit of 20
        // November 2026, F2 and M1); one on a natural item then makes it
        // a stored one, and goes as for any other.
        if let Some((act, item)) = intention.item_act() {
            let body = intention.body();
            if let Some(index) = self.index_of(body) {
                if let Err(reason) = self.sight(index, item) {
                    return Self::refuse(events, body, act, item, reason);
                }
                self.materialise(item);
            }
        }
        // Any other intention stops the work its body is busy at, and the
        // gesture (D57). The mouth does not stop the hands (the outing as
        // lived, 26 December 2026; the project lead: « on mange en
        // cueillant et on ramène les surplus »): a body eats and drinks
        // while its hands go on. Before, a mouthful ended the gathering.
        // A simplification, named: a meal takes no time, and no hand.
        if !matches!(
            intention,
            Intention::Gather { .. } | Intention::Eat { .. } | Intention::Drink { .. }
        ) && let Some(index) = self.index_of(intention.body())
        {
            self.stop_work(index, WorkEnd::Interrupted, events);
            self.bodies[index].making = None;
        }
        match *intention {
            Intention::Gather {
                body: id,
                chunk,
                source,
                ref gives,
                into,
            } => self.gather(id, (chunk, source, into), gives, rules, events),
            Intention::MoveTo {
                body: id,
                target,
                heed,
            } => {
                let Some(index) = self.index_of(id) else {
                    events.push(Event::MoveRefused {
                        body: id,
                        target,
                        reason: Blockage::NoWay,
                    });
                    return;
                };
                self.wake(index, events);
                self.bodies[index].heed = heed;
                self.set_off(index, target, true, rules, events);
            }
            Intention::Teleport { body: id, target } => self.teleport(id, target, rules, events),
            Intention::Follow {
                body: id, target, ..
            } => {
                if let Some(index) = self.index_of(id) {
                    self.wake(index, events);
                    self.set_off(index, target, true, rules, events);
                }
            }
            Intention::Eat { body: id, item } => self.eat(id, item, rules, events),
            Intention::Feed {
                body: id,
                young,
                item,
            } => self.feed(id, young, item, rules, events),
            Intention::Carry {
                body: id,
                infant,
                carrier,
            } => self.hand_infant(id, infant, carrier, rules),
            Intention::Embrace { body: id, other } => self.embrace(id, other, rules, events),
            Intention::PickUp { body: id, item } => self.pick_up(id, item, rules, events),
            Intention::Drop { body: id, item } => self.drop(id, item, rules, events),
            Intention::Hold { body: id, item } => self.hold(id, item, rules, events),
            Intention::Stow { body: id, item } => self.stow(id, item, rules, events),
            Intention::Drink { body: id, at } => self.drink(id, at, events),
            Intention::Cut {
                body: id,
                with,
                chunk,
                tree,
                part,
            } => self.cut(id, with, (chunk, tree, part), rules, events),
            Intention::Fold { body: id, item } => self.fold(id, item, rules, events),
            Intention::LayAgainst {
                body: id,
                item,
                chunk,
                tree,
            } => self.lay_against(id, item, (chunk, tree), rules, events),
            Intention::BreakOff {
                body: id,
                chunk,
                tree,
            } => self.break_off(id, (chunk, tree), rules, events),
            Intention::PutIn { .. }
            | Intention::TakeOut { .. }
            | Intention::Strike { .. }
            | Intention::LayOn { .. } => {
                self.on_carried(intention, rules, events);
            }
            Intention::PutWater { .. } | Intention::DrinkFrom { .. } => {
                self.on_water(intention, rules, events);
            }
            Intention::Sleep { body: id } => self.lie_down(id, rules, events),
            Intention::Wake { body: id } => {
                if let Some(index) = self.index_of(id) {
                    self.wake(index, events);
                }
            }
        }
    }

    /// The mind's order to sleep: the body stops where it stands and lies
    /// down. Under the law of sleep (D34, amended 1 December 2026) it falls
    /// asleep when the law says (`fare`); before it, at once.
    fn lie_down(&mut self, id: BodyId, rules: &Content, events: &mut Vec<Event>) {
        let Some(index) = self.index_of(id) else {
            return;
        };
        let at_once = rules.needs.sleep.is_none();
        if at_once && self.bodies[index].condition.asleep {
            return;
        }
        // The place a body takes (D70): it does not lie where another
        // lies; it stands where it is, stopped.
        let at = self.bodies[index].pos();
        let rising = !self.bodies[index].lying;
        if rising && rules.needs.place.is_some() && self.lying_on(at, id).is_some() {
            let body = &mut self.bodies[index];
            body.forget_way();
            body.route.clear();
            events.push(Event::PlaceTaken { body: id, at });
            return;
        }
        if rising {
            // Lying down stirs those asleep near it (D70).
            self.stir(index, at, rules, events);
        }
        if rising {
            // The first of a wed couple of the founders to lie down at
            // night lights its kit fire beside it (block 2, lot L3).
            self.light_kit(index, rules);
        }
        let body = &mut self.bodies[index];
        body.forget_way();
        body.lying = true;
        if !body.route.is_empty() {
            body.route.clear();
            events.push(Event::BodyStopped {
                body: id,
                at: body.at,
            });
        }
        if at_once {
            body.condition.asleep = true;
            events.push(Event::ConditionChanged {
                body: id,
                summary: body.condition.summary(),
            });
        }
    }

    /// Judges an act on `item` by the body's reach and eyes, before
    /// anything is done or told of the item. `Ok` when the body carries
    /// it, or it lies on the body's tile or next to it (a natural item
    /// not yet made counts where its id says it would lie). Otherwise the
    /// true reason within the eyes' range ([`EYES_RANGE_M`]): `OutOfReach`
    /// for a piece on the ground, or a natural slot whatever it holds,
    /// `NotCarried` for one another body has; past the eyes, one and the
    /// same `Unknown` whether the item exists or not, as for an id that
    /// names nothing: a refusal tells nothing of what lies beyond the
    /// eyes, and a far natural item is never made for a probe (the
    /// security audit of 20 November 2026, F2 and M1).
    fn sight(&self, index: usize, item: ItemId) -> Result<(), Refusal> {
        let body = &self.bodies[index];
        let (at, reason) = match self.item(item).map(|found| found.place) {
            Some(Place::Carried { body: carrier }) if carrier == body.id => return Ok(()),
            Some(Place::Carried { body: carrier }) => {
                let Some(carrier) = self.index_of(carrier) else {
                    return Err(Refusal::Unknown);
                };
                (self.bodies[carrier].pos(), Refusal::NotCarried)
            }
            Some(Place::Ground { pos }) => (pos, Refusal::OutOfReach),
            None => match items::tile_of(item) {
                Some(tile) => (tile, Refusal::OutOfReach),
                None => return Err(Refusal::Unknown),
            },
        };
        let here = body.pos();
        if (at.x - here.x).abs() <= 1 && (at.y - here.y).abs() <= 1 {
            match reason {
                Refusal::NotCarried => Err(reason),
                _ => Ok(()),
            }
        } else if within_eyes(here, at) {
            Err(reason)
        } else {
            Err(Refusal::Unknown)
        }
    }

    /// Where an item is relative to a body: within reach on the ground,
    /// carried by it, or neither ([`World::sight`] says why not).
    fn reach(&self, index: usize, item: ItemId) -> Result<Place, Refusal> {
        self.sight(index, item)?;
        self.item(item)
            .map(|found| found.place)
            .ok_or(Refusal::Unknown)
    }

    fn refuse(events: &mut Vec<Event>, body: BodyId, act: ItemAct, item: ItemId, reason: Refusal) {
        events.push(Event::ActRefused {
            body,
            act,
            item,
            reason,
        });
    }

    /// Why a body cannot let go of an item it does not have.
    fn not_had(&self, item: ItemId) -> Refusal {
        if self.item(item).is_some() {
            Refusal::NotCarried
        } else {
            Refusal::Unknown
        }
    }

    /// Weighs a body's load again and tells what it carries now.
    fn inventory_changed(&mut self, index: usize, rules: &Content, events: &mut Vec<Event>) {
        self.refresh_load(index, rules);
        self.inventory_told(index, rules, events);
    }

    /// Tells that a body's inventory changed, its load kept already, and
    /// counts the change ([`Body::arms`]).
    fn inventory_told(&mut self, index: usize, rules: &Content, events: &mut Vec<Event>) {
        self.bodies[index].arms = self.bodies[index].arms.wrapping_add(1);
        let body = &self.bodies[index];
        events.push(Event::InventoryChanged {
            body: body.id,
            held: body.held,
            carried: body.carried.clone(),
            load_g: body.load_g,
            capacity_g: body.capacity_g(&rules.movement),
        });
    }

    /// A development teleport (`Intention::Teleport`): the body stands at
    /// once on the walkable tile nearest `target`, ring by ring, awake and
    /// with no route; it is seen to move there and stop.
    fn teleport(&mut self, id: BodyId, target: Pos, rules: &Content, events: &mut Vec<Event>) {
        let refused = Event::MoveRefused {
            body: id,
            target,
            reason: Blockage::NoWay,
        };
        let Some(index) = self.index_of(id) else {
            events.push(refused);
            return;
        };
        let Some(tile) = self.open_near(target, rules) else {
            events.push(refused);
            return;
        };
        self.wake(index, events);
        let body = &mut self.bodies[index];
        body.route.clear();
        body.forget_way();
        let before = body.pos().chunk();
        body.at = tile.centre();
        if tile.chunk() != before {
            self.leave_chunk(id, before);
            self.enter_chunk(id, tile.chunk());
        }
        let body = &mut self.bodies[index];
        events.push(Event::BodyMoved {
            body: id,
            to: tile,
            at: body.at,
            remaining: 0,
        });
        events.push(Event::BodyStopped {
            body: id,
            at: body.at,
        });
    }

    /// Drinks from the running water at `at`, on the body's tile or next
    /// to it: thirst is quenched at once. A drink takes no time, as a meal
    /// takes none, until acts that last are built; and a body at the water
    /// drinks its fill. Refused, with the reason, out of reach or away
    /// from running water.
    fn drink(&mut self, id: BodyId, at: Pos, events: &mut Vec<Event>) {
        let refuse = |events: &mut Vec<Event>, reason| {
            events.push(Event::DrinkRefused {
                body: id,
                at,
                reason,
            });
        };
        let Some(index) = self.index_of(id) else {
            return refuse(events, Refusal::Unknown);
        };
        let here = self.bodies[index].pos();
        // Unsigned distances: a tile at the ends of i32 (a client's
        // coordinates, D03) is out of reach, not an overflow.
        if at.x.abs_diff(here.x) > 1 || at.y.abs_diff(here.y) > 1 {
            return refuse(events, Refusal::OutOfReach);
        }
        if !self.map.get(at).is_some_and(Terrain::is_drinkable) {
            return refuse(events, Refusal::NotWater);
        }
        self.wake(index, events);
        let body = &mut self.bodies[index];
        let before = body.condition.summary();
        body.condition.thirst = Gauge::at(0);
        events.push(Event::BodyDrank { body: id, at });
        if body.condition.summary() != before {
            events.push(Event::ConditionChanged {
                body: id,
                summary: body.condition.summary(),
            });
        }
    }

    /// Eats a meal off `item`, in one act until its body has no room left
    /// ([`Condition::room_j`]): all of it, which is then gone, or what it
    /// had room for, the rest staying where it is (lot P2 of the thought:
    /// before, an act ate at most `meal_g`, 300 g « réglé », and a thought
    /// came after each).
    /// Begins to gather ([`Intention::Gather`]): refused unless the tree
    /// or plant is there, within reach ([`GATHER_REACH_MM`]), bears that
    /// crop now, the body's hands are free for it and where it gathers
    /// into has room. The hands are free when nothing it carries is in
    /// their way but the loose food in its arms (D57, amended 20 December
    /// 2026, the project lead: « la boîte elle doit être au sol, on met
    /// des choses dedans, ensuite on récupère la boîte, et on part »): a
    /// hollow held, as any thing held, is in the way, as for every other
    /// gesture ([`World::in_the_way`]). What is picked goes into its arms,
    /// or into the hollow `into` lying on the ground within its reach.
    /// The body stops where it stands, awake.
    fn gather(
        &mut self,
        id: BodyId,
        (chunk, source, into): (ChunkPos, crops::Source, Option<ItemId>),
        gives: &str,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        let refuse = |events: &mut Vec<Event>, reason| {
            events.push(Event::GatherRefused {
                body: id,
                gives: gives.to_owned(),
                reason,
            });
        };
        let Some(index) = self.index_of(id) else {
            return refuse(events, Refusal::Unknown);
        };
        let Some(bearer) = self.bearers_in(chunk).find(source) else {
            return refuse(events, Refusal::Unknown);
        };
        let at = self.bodies[index].at;
        let (dx, dy) = (i64::from(at.x - bearer.at.x), i64::from(at.y - bearer.at.y));
        if dx * dx + dy * dy > GATHER_REACH_MM * GATHER_REACH_MM {
            return refuse(events, Refusal::OutOfReach);
        }
        let crop = self.crop_of(&bearer.kind, gives);
        if crop.is_none_or(|c| self.ripe_of_crop(chunk, source, bearer.at, c).is_none()) {
            return refuse(events, Refusal::NothingRipe);
        }
        if self.in_the_way_of_gathering(id, rules).is_some() {
            return refuse(events, Refusal::HandsFull);
        }
        if into.is_some_and(|h| {
            self.item(h).is_none_or(|h| h.hollow_ml == 0) || !self.lies_in_reach(index, h)
        }) {
            return refuse(events, Refusal::OutOfReach);
        }
        if self.gather_room_g(index, into, rules) == 0 {
            return refuse(events, Refusal::TooHeavy);
        }
        self.stop_work(index, WorkEnd::Interrupted, events);
        self.wake(index, events);
        let since = self.tick;
        let body = &mut self.bodies[index];
        body.forget_way();
        if !body.route.is_empty() {
            body.route.clear();
            events.push(Event::BodyStopped {
                body: id,
                at: body.at,
            });
        }
        body.work = Some(Work {
            chunk,
            bearer,
            gives: Arc::from(gives),
            since,
            done_g: 0,
            earned: 0,
            into,
            crop,
        });
        events.push(Event::WorkStarted {
            body: id,
            gives: gives.to_owned(),
        });
    }

    /// Moves every working body's work on (D45): what its kind's rate has
    /// earned since it began, a pinch at least at a time ([`PINCH_G`]),
    /// taken off the plant into the item it carries, until the plant is
    /// bare or its load full. A body that walks or sleeps has stopped.
    fn labour(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let per_hour = (self.calendar.ticks_per_day() / 24).max(1);
        // The sky's light, the same for every body this tick.
        let mut sight = self.sky_sight(rules);
        for index in 0..self.bodies.len() {
            let body = &self.bodies[index];
            let Some(work) = &body.work else {
                continue;
            };
            if !body.route.is_empty() || body.condition.asleep {
                self.stop_work(index, WorkEnd::Interrupted, events);
                continue;
            }
            // The crop by number: kept with the work, or found again by
            // name after a load.
            let kept = work.crop;
            let crop = kept.or_else(|| self.crop_of(&work.bearer.kind, &work.gives));
            // In the dark, fruit is groped for (1 December 2026).
            let seen = self.picking_in(body.pos(), rules, &mut sight);
            let body = &self.bodies[index];
            // What is dug goes at the body's strength by age too (the
            // children's lot, 3 December 2026).
            let strength = match crop {
                Some(c) if self.crops[c].dug => u64::from(
                    rules
                        .needs
                        .ages
                        .strength_permille(self.age_milli(body))
                        .min(1000),
                ),
                _ => 1000,
            };
            let rate = u32::try_from(
                u64::from(
                    crop.map_or(0, |c| self.crops[c].per_hour_g)
                        * body.condition.pace_percent(&rules.needs)
                        / 100,
                ) * seen
                    / 1000
                    * strength
                    / 1000,
            )
            .unwrap_or(u32::MAX);
            // Earned from the tick after it began, at each tick's pace.
            let rate = if self.tick > work.since {
                u64::from(rate)
            } else {
                0
            };
            let earned = (work.earned + rate) / per_hour;
            let due =
                u32::try_from(earned.saturating_sub(u64::from(work.done_g))).unwrap_or(u32::MAX);
            let (chunk, source, at) = (work.chunk, work.bearer.source, work.bearer.at);
            let gives = Arc::clone(&work.gives);
            if let Some(work) = self.bodies[index].work.as_mut() {
                work.earned += rate;
            }
            if rate > 0 && due < PINCH_G {
                continue;
            }
            if kept.is_none()
                && let Some(work) = self.bodies[index].work.as_mut()
            {
                work.crop = crop;
            }
            let Some((crop, (year, left))) =
                crop.and_then(|c| Some((c, self.ripe_of_crop(chunk, source, at, c)?)))
            else {
                self.stop_work(index, WorkEnd::Bare, events);
                continue;
            };
            let into = self.bodies[index].work.as_ref().and_then(|w| w.into);
            let room = self.gather_room_g(index, into, rules);
            let grams = due.min(left).min(room);
            if grams > 0 {
                self.record_pick(chunk, source, crop, year, grams);
                events.push(Event::CropPicked {
                    chunk,
                    version: self.chunk_version(chunk),
                });
                self.add_gathered(index, &gives, grams, rules, events);
                let id = self.bodies[index].id;
                self.effort.entry(id).gathered_g += u64::from(grams);
            }
            if grams == left {
                self.stop_work(index, WorkEnd::Bare, events);
            } else if grams == room {
                self.stop_work(index, WorkEnd::Full, events);
            }
        }
    }

    /// The first thing `id` carries that is in the way of its gathering
    /// (D57, amended 20 December 2026): anything but the loose food in
    /// its arms, a hollow held first of all ([`World::in_the_way`]).
    /// `None` when its hands are free to gather.
    #[must_use]
    pub fn in_the_way_of_gathering(&self, id: BodyId, rules: &Content) -> Option<ItemId> {
        let body = self.body(id)?;
        let own: Vec<ItemId> = body
            .inventory()
            .filter(|&i| {
                self.item(i).is_some_and(|i| {
                    i.within.is_none()
                        && i.hollow_ml == 0
                        && rules
                            .material(&i.material)
                            .is_some_and(|m| m.food.is_some())
                })
            })
            .collect();
        self.in_the_way(id, &own)
    }

    /// The grams the body at `index` can still gather into `into`: the
    /// room of a hollow lying within its reach ([`World::room_left_g`]),
    /// as far as it could still take the hollow up with the rest of its
    /// load (amended 21 December 2026: a hollow as large as its bark may
    /// hold more than a body carries), or its arms' ([`Body::food_room_g`]);
    /// 0 when the hollow no longer lies within its reach.
    fn gather_room_g(&self, index: usize, into: Option<ItemId>, rules: &Content) -> u32 {
        match into.filter(|&h| self.item(h).is_some_and(|h| h.hollow_ml > 0)) {
            Some(hollow) if self.lies_in_reach(index, hollow) => {
                let body = &self.bodies[index];
                let lift = self.item(hollow).map_or(0, |h| {
                    let inside = match h.place {
                        Place::Ground { pos } => self
                            .inside_on_ground(hollow, pos)
                            .into_iter()
                            .filter_map(|i| self.item(i))
                            .fold(0_u32, |sum, i| sum.saturating_add(i.mass_g)),
                        Place::Carried { .. } => 0,
                    };
                    h.mass_g.saturating_add(inside)
                });
                let can = body
                    .capacity_g(&rules.movement)
                    .saturating_sub(body.load_g)
                    .saturating_sub(lift);
                self.room_left_g(hollow, rules).min(can)
            }
            Some(_) => 0,
            None => self.bodies[index].food_room_g(&rules.movement),
        }
    }

    /// Puts `grams` just gathered into the hollow lying the work gathers
    /// into (D57, amended 20 December 2026): with the pile of the same
    /// food lying in it, or a pile of its own, laid by the gatherer.
    fn add_gathered_lying(
        &mut self,
        index: usize,
        (hollow, gives): (ItemId, &str),
        grams: u32,
        events: &mut Vec<Event>,
    ) {
        let Some(pos) = self.item(hollow).and_then(Item::pos) else {
            return;
        };
        let id = self.bodies[index].id;
        let pile = self
            .inside_on_ground(hollow, pos)
            .into_iter()
            .find(|i| self.item(*i).is_some_and(|i| i.material == gives));
        if let Some(pile) = pile {
            let Some(heap) = self.items.get_mut(&pile) else {
                return;
            };
            heap.mass_g += grams;
            let (material, mass_g) = (heap.material.clone(), heap.mass_g);
            self.change(pos.chunk(), |_| {});
            events.push(Event::ItemChanged {
                item: pile,
                material,
                mass_g,
                lost_g: 0,
                at: pos,
                version: self.chunk_version(pos.chunk()),
                by: Some(id),
            });
            return;
        }
        let item = ItemId(self.next_item);
        self.next_item += 1;
        self.items.insert(
            item,
            Item {
                id: item,
                material: gives.to_owned(),
                mass_g: grams,
                made: self.tick,
                place: Place::Ground { pos },
                hollow_ml: 0,
                within: Some(hollow),
                laid_by: Some(id),
            },
        );
        self.lay(item, pos.chunk());
        events.push(Event::ItemAdded {
            item,
            material: gives.to_owned(),
            mass_g: grams,
            at: pos,
            version: self.chunk_version(pos.chunk()),
            by: Some(id),
        });
    }

    /// Puts `grams` just gathered in the item the work carries them in,
    /// or in a new one, made now, in hand if the hand is free; into the
    /// hollow lying it gathers into, if it does.
    fn add_gathered(
        &mut self,
        index: usize,
        gives: &str,
        grams: u32,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        if let Some(hollow) = self.bodies[index]
            .work
            .as_ref()
            .and_then(|w| w.into)
            .filter(|&h| self.item(h).is_some_and(|h| h.hollow_ml > 0))
        {
            self.add_gathered_lying(index, (hollow, gives), grams, events);
            if let Some(work) = self.bodies[index].work.as_mut() {
                work.done_g += grams;
            }
            return;
        }
        let id = self.bodies[index].id;
        let into = self.bodies[index]
            .work
            .as_ref()
            .and_then(|w| w.into)
            .filter(|item| {
                // A pile in its arms: what lies in a hollow was put
                // there by a gesture (D57, amended 27 November 2026).
                self.items.get(item).is_some_and(|i| {
                    i.material == gives
                        && i.within.is_none()
                        && matches!(i.place, Place::Carried { body } if body == id)
                })
            });
        let item = if let Some(item) = into {
            if let Some(heap) = self.items.get_mut(&item) {
                heap.mass_g += grams;
            }
            item
        } else {
            let item = ItemId(self.next_item);
            self.next_item += 1;
            self.items.insert(
                item,
                Item {
                    id: item,
                    material: gives.to_owned(),
                    mass_g: grams,
                    made: self.tick,
                    place: Place::Carried { body: id },
                    hollow_ml: 0,
                    within: None,
                    laid_by: None,
                },
            );
            let body = &mut self.bodies[index];
            if body.held.is_none() {
                body.held = Some(item);
                events.push(Event::BodyHolds {
                    body: id,
                    item: Some(item),
                });
            } else {
                body.carried.push(item);
            }
            item
        };
        if let Some(work) = self.bodies[index].work.as_mut() {
            work.done_g += grams;
            work.into = Some(item);
        }
        // The grams added, the load not re-weighed: every change of an
        // inventory keeps `load_g` the items' sum, `food_g` its food's.
        self.bodies[index].load_g += grams;
        self.bodies[index].food_g += grams;
        self.inventory_told(index, rules, events);
    }

    /// Ends the work of the body at `index`, if it is busy, telling what
    /// it gathered.
    fn stop_work(&mut self, index: usize, why: WorkEnd, events: &mut Vec<Event>) {
        if let Some(work) = self.bodies[index].work.take() {
            events.push(Event::WorkStopped {
                body: self.bodies[index].id,
                gives: work.gives.to_string(),
                grams: work.done_g,
                why,
            });
        }
    }

    /// Has the item `id` spoiled (D16, D45)? False when there is no such
    /// item.
    pub fn is_spoiled(&self, id: ItemId, rules: &Content) -> bool {
        self.item(id).is_some_and(|item| self.spoiled(item, rules))
    }

    /// Has `item` spoiled (D16, D45)? Food does, its content's keeping
    /// after it was made; a thing folded of a material that wears tears
    /// its wear after the fold (D57); anything else never. Keeping and wear written in seasons
    /// follow this world's cycle (D09).
    fn spoiled(&self, item: &Item, rules: &Content) -> bool {
        self.spoils_at(item, rules)
            .is_some_and(|at| self.tick.0 >= at)
    }

    /// The tick from which `item` is spoiled (D16, D45), `None` for what
    /// never spoils nor wears: its keeping (or wear) after it was made,
    /// wherever it lies or is carried, a heap as old as its oldest part
    /// (N1, 10 December 2026: one law; the ledger's "by the journée" is
    /// gone with the ledger).
    #[must_use]
    pub fn spoils_at(&self, item: &Item, rules: &Content) -> Option<u64> {
        let material = rules.material(&item.material)?;
        let per_cycle = self.calendar.days_per_cycle();
        let days = match material.food {
            Some(food) => food.days_kept(per_cycle),
            // Only a thing folded wears: at its folds, from the fold.
            None if item.hollow_ml == 0 => return None,
            None => match material.days_worn(per_cycle) {
                0 => return None,
                worn => worn,
            },
        };
        Some(item.made.0 + u64::from(days) * self.calendar.ticks_per_day())
    }

    /// Takes away the food that has spoiled, wherever it is (D45): on the
    /// ground, carried. Done as each day starts; till then, spoiled food
    /// is refused to who would eat it.
    fn spoil(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let gone: Vec<ItemId> = self
            .items
            .values()
            .filter(|item| self.spoiled(item, rules))
            .map(|item| item.id)
            .collect();
        for id in gone {
            let Some(item) = self.remove_item(id) else {
                continue;
            };
            match item.place {
                Place::Ground { pos } => {
                    // What lay in it lies on the ground, in nothing.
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
                        // A hollow torn lets fall what it held (D57,
                        // amended 27 November 2026).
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
            let holder = match item.place {
                Place::Carried { body } => Some(body),
                Place::Ground { .. } => None,
            };
            events.push(Event::Spoiled {
                item: id,
                material: item.material,
                grams: item.mass_g,
                holder,
            });
        }
    }

    /// Takes away what lies on the ground past the journées its material
    /// lasts there (its `gone_days`, 7 December 2026): a corpse, its flesh
    /// eaten by scavengers and rotted in days (Reeves 2009); its bones stay
    /// where it lay ([`World::remains`], Behrensmeyer 1978) until they
    /// weather away, its material's `bones_seasons` after the death. Done
    /// as each day starts.
    fn rot_away(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let (now, per_day) = (self.tick.0, self.calendar.ticks_per_day());
        self.remains.retain(|_, (_, gone)| gone.0 > now);
        // The items whose material goes are those kept apart, when the
        // content they were sorted by is these rules'; else every item.
        let goes: BTreeSet<&str> = rules
            .materials
            .iter()
            .filter(|m| m.gone_days > 0)
            .map(|m| m.id.as_str())
            .collect();
        let sorted = self.gone_materials.as_ref().is_some_and(|kept| {
            kept.len() == goes.len() && kept.iter().all(|m| goes.contains(m.as_str()))
        });
        let items = &self.items;
        let lying: Box<dyn Iterator<Item = &Item>> = if sorted {
            Box::new(self.perishing.iter().filter_map(|id| items.get(id)))
        } else {
            Box::new(items.values())
        };
        let gone: Vec<ItemId> = lying
            .filter(|item| {
                matches!(item.place, Place::Ground { .. })
                    && rules.material(&item.material).is_some_and(|m| {
                        m.gone_days > 0 && now >= item.made.0 + u64::from(m.gone_days) * per_day
                    })
            })
            .map(|item| item.id)
            .collect();
        let per_cycle = self.calendar.days_per_cycle();
        for id in gone {
            let Some(Item {
                place: Place::Ground { pos },
                material,
                made,
                ..
            }) = self.remove_item(id)
            else {
                continue;
            };
            if let Some(body) = self.corpses.remove(&id) {
                // Bones that never go when the material says none.
                let days = rules
                    .material(&material)
                    .map_or(0, |m| u64::from(m.bones_days(per_cycle)));
                let gone = if days == 0 {
                    u64::MAX
                } else {
                    made.0.saturating_add(days * per_day)
                };
                self.remains.insert(body, (pos, Tick(gone)));
            }
            events.push(Event::ItemRemoved {
                item: id,
                at: pos,
                version: self.chunk_version(pos.chunk()),
                by: None,
            });
        }
    }

    /// The natural items taken whose rule brings them back and whose
    /// piece taken is gone from the world (burnt, rotted, gone back into
    /// the ground), drawn back today by [`items::comes_back`] (the dead
    /// wood, block 2, lot B1): their marks are forgotten, their chunk
    /// changes once, and each lies there again, told.
    fn wood_back(&mut self, events: &mut Vec<Event>) {
        if !self.natural || self.spawns.iter().all(|s| s.back_permille_per_cycle == 0) {
            return;
        }
        let (seed, today) = (self.seed(), self.day_now());
        let per_cycle = self.calendar.days_per_cycle();
        let mut back: Vec<(ChunkPos, Vec<u16>)> = Vec::new();
        for (&chunk, changes) in self.changes.iter() {
            let slots: Vec<u16> = changes
                .taken
                .iter()
                .filter(|&(&slot, &day)| {
                    let rule = usize::from(slot) & (items::MOST_RULES - 1);
                    let permille = self
                        .spawns
                        .get(rule)
                        .map_or(0, |s| s.back_permille_per_cycle);
                    permille > 0
                        && items::natural_in_slot(chunk, slot)
                            .is_some_and(|id| !self.items.contains_key(&id))
                        && items::comes_back(
                            seed,
                            (chunk, slot),
                            (day, today),
                            (permille, per_cycle),
                        )
                })
                .map(|(&slot, _)| slot)
                .collect();
            if !slots.is_empty() {
                back.push((chunk, slots));
            }
        }
        for (chunk, slots) in back {
            self.change(chunk, |c| {
                for slot in &slots {
                    c.taken.remove(slot);
                }
            });
            let version = self.chunk_version(chunk);
            for slot in slots {
                let Some(item) =
                    items::natural_in_slot(chunk, slot).and_then(|id| self.natural_item(id))
                else {
                    continue;
                };
                let Some(at) = item.pos() else {
                    continue;
                };
                events.push(Event::CameBack {
                    item: item.id,
                    material: item.material,
                    mass_g: item.mass_g,
                    at,
                    version,
                });
            }
        }
    }

    /// The pieces of a rule that comes back lying on the ground where no
    /// mind remembers them ([`World::set_remembered`]) and out of every
    /// camp (within the beasts' `camp_tiles` of a campement's fire, D64)
    /// go back into the ground (the dead wood, block 2, lot B1): the
    /// stored item is let go, told; the ground's stock, drawn from the
    /// seed, holds the wood again. One of the ground's own, whole, still
    /// on its own tile (touched where it lay) is the ground's own again
    /// at once: its mark is forgotten. A world no brain told keeps them
    /// all.
    fn wood_to_ground(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let Some(remembered) = &self.remembered else {
            return;
        };
        let goes: BTreeSet<&str> = self
            .spawns
            .iter()
            .filter(|s| s.back_permille_per_cycle > 0)
            .map(|s| s.material.as_str())
            .collect();
        if goes.is_empty() {
            return;
        }
        let reach = rules
            .needs
            .beasts
            .as_ref()
            .map_or(0, |b| i64::from(b.camp_tiles));
        let mut fires: Vec<Pos> = self
            .camps
            .iter()
            .filter(|(b, _)| self.body(**b).is_some())
            .map(|(_, &(_, fire))| fire)
            .collect();
        fires.sort_unstable_by_key(|p| (p.y, p.x));
        fires.dedup();
        let at_camp = |p: Pos| {
            fires.iter().any(|f| {
                let (dx, dy) = (i64::from(f.x - p.x), i64::from(f.y - p.y));
                dx * dx + dy * dy <= reach * reach
            })
        };
        let gone: Vec<(ItemId, Pos, u32)> = self
            .items
            .values()
            .filter(|i| goes.contains(i.material.as_str()) && !remembered.contains(&i.id))
            // A piece burning is a fire, not wood forgotten.
            .filter(|i| self.burning(i.id).is_none())
            .filter_map(|i| match i.place {
                Place::Ground { pos } if !at_camp(pos) => Some((i.id, pos, i.mass_g)),
                _ => None,
            })
            .collect();
        for (id, at, mass_g) in gone {
            let Some(item) = self.remove_item(id) else {
                continue;
            };
            events.push(Event::ItemRemoved {
                item: id,
                at,
                version: self.chunk_version(at.chunk()),
                by: None,
            });
            // A piece of the ground's own, whole, lying on its own tile
            // (touched where it lay, never moved): the ground's own again,
            // its mark forgotten, where it lay.
            let slot = items::slot_of(id);
            let rule = usize::from(slot) & (items::MOST_RULES - 1);
            if items::tile_of(id) == Some(at)
                && self.spawns.get(rule).is_some_and(|s| s.piece_g == mass_g)
                && self.is_taken(id)
            {
                self.change(at.chunk(), |c| {
                    c.taken.remove(&slot);
                });
                events.push(Event::CameBack {
                    item: id,
                    material: item.material,
                    mass_g,
                    at,
                    version: self.chunk_version(at.chunk()),
                });
            }
        }
    }

    /// Where the dead `body` lies, its `corpse` on the ground or, rotted,
    /// its bones (7 December 2026): what one who passes may see of it.
    /// None when its corpse is carried.
    #[must_use]
    pub fn lying_dead(&self, body: BodyId, corpse: ItemId) -> Option<Pos> {
        match self.items.get(&corpse).map(|item| item.place) {
            Some(Place::Ground { pos }) => Some(pos),
            Some(Place::Carried { .. }) => None,
            None => self.remains.get(&body).map(|(at, _)| *at),
        }
    }

    fn eat(&mut self, id: BodyId, item: ItemId, rules: &Content, events: &mut Vec<Event>) {
        let Some(index) = self.index_of(id) else {
            return Self::refuse(events, id, ItemAct::Eat, item, Refusal::Unknown);
        };
        let place = match self.reach(index, item) {
            Ok(place) => place,
            Err(reason) => return Self::refuse(events, id, ItemAct::Eat, item, reason),
        };
        self.eat_from((index, index), item, place, rules, events);
    }

    /// [`Intention::Carry`]: `id` gives `infant` to `carrier`. Nothing
    /// happens unless the infant is one, lies uncarried within reach of
    /// `id` or is carried by it, and `carrier` is `id` or stands within
    /// its reach, neither an infant nor carried itself.
    fn hand_infant(&mut self, id: BodyId, infant: BodyId, carrier: BodyId, rules: &Content) {
        let (Some(giver), Some(young), Some(taker)) =
            (self.body(id), self.body(infant), self.body(carrier))
        else {
            return;
        };
        let near = |a: Pos, b: Pos| (a.x - b.x).abs() <= 1 && (a.y - b.y).abs() <= 1;
        let free = match young.carried_by {
            None => near(giver.pos(), young.pos()),
            Some(by) => by == id,
        };
        if !free
            || !self.is_infant(young, rules)
            || self.is_infant(taker, rules)
            || taker.carried_by.is_some()
            || !near(giver.pos(), taker.pos())
        {
            return;
        }
        self.carry(carrier, infant);
    }

    /// [`Intention::Feed`]: `id` gives `young`, standing on its tile or
    /// next to it, the food `item` within its own reach; refused as an
    /// eating is, told to the giver.
    fn feed(
        &mut self,
        id: BodyId,
        young: BodyId,
        item: ItemId,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        let (Some(index), Some(eater)) = (self.index_of(id), self.index_of(young)) else {
            return Self::refuse(events, id, ItemAct::Eat, item, Refusal::Unknown);
        };
        let (a, b) = (self.bodies[index].pos(), self.bodies[eater].pos());
        if eater == index || (a.x - b.x).abs() > 1 || (a.y - b.y).abs() > 1 {
            return Self::refuse(events, id, ItemAct::Eat, item, Refusal::OutOfReach);
        }
        let place = match self.reach(index, item) {
            Ok(place) => place,
            Err(reason) => return Self::refuse(events, id, ItemAct::Eat, item, reason),
        };
        self.eat_from((eater, index), item, place, rules, events);
    }

    /// The body `eater` eats `item`, which lies at `place` within the
    /// reach of `holder` (itself, or one who feeds it): refusals are told
    /// to the holder, the meal to the eater.
    fn eat_from(
        &mut self,
        (eater, index): (usize, usize),
        item: ItemId,
        place: Place,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        let id = self.bodies[index].id;
        let Some((material, mass_g, made)) = self
            .items
            .get(&item)
            .map(|i| (i.material.clone(), i.mass_g, i.made))
        else {
            return Self::refuse(events, id, ItemAct::Eat, item, Refusal::Unknown);
        };
        let Some(food) = rules.material(&material).and_then(|m| m.food) else {
            return Self::refuse(events, id, ItemAct::Eat, item, Refusal::NotFood);
        };
        if self
            .items
            .get(&item)
            .is_some_and(|i| self.spoiled(i, rules))
        {
            return Self::refuse(events, id, ItemAct::Eat, item, Refusal::Spoiled);
        }
        // A kilojoule a kilogram is a joule a gram. It eats till it feels
        // full (lot 1b, 22 December 2026): its stomach full, or what its
        // reserve misses met, in grams of this food. The world refuses
        // it only a stomach full.
        let needs = &rules.needs;
        let c = &self.bodies[eater].condition;
        let room_g = c.stomach_room_g(needs);
        if room_g == Some(0) {
            return Self::refuse(events, id, ItemAct::Eat, item, Refusal::Sated);
        }
        // Its fat's lack beyond what its gut still holds (lot 1d
        // follow-up: the energy enters as the gut passes it).
        let wanted_g = c
            .lack_j()
            .saturating_sub(if needs.gut_kj_per_hour > 0 {
                c.gut_j
            } else {
                0
            })
            .div_ceil(u64::from(food.energy_kj_per_kg).max(1));
        let grams =
            mass_g.min(u32::try_from(room_g.unwrap_or(u64::MAX).min(wanted_g)).unwrap_or(u32::MAX));
        if grams == 0 {
            return;
        }
        self.wake(eater, events);
        let whole = grams == mass_g;
        let eaten_j = u64::from(grams) * u64::from(food.energy_kj_per_kg);
        let c = &mut self.bodies[eater].condition;
        if needs.gut_kj_per_hour > 0 {
            c.gut_j += eaten_j;
            c.gut_g += u64::from(grams);
        } else {
            c.refill(eaten_j);
            c.sugar_lack_j = c.sugar_lack_j.saturating_sub(eaten_j);
            c.ketosis = c.ketosis.min(
                u32::try_from(1_000_000 * c.sugar_lack_j / c.liver_j(needs).max(1))
                    .unwrap_or(1_000_000),
            );
        }
        c.set_appetite(needs);
        let by = Some(self.bodies[eater].id);
        match place {
            Place::Ground { pos } if whole => {
                self.remove_item(item);
                events.push(Event::ItemRemoved {
                    item,
                    at: pos,
                    version: self.chunk_version(pos.chunk()),
                    by,
                });
            }
            Place::Ground { pos } => {
                // Lighter where it lies (N1: one event, the eater named).
                self.lighter(item, pos, grams, by, events);
            }
            Place::Carried { .. } if whole => {
                self.remove_item(item);
                let was_held = self.bodies[index].held == Some(item);
                self.bodies[index].let_go(item);
                self.inventory_changed(index, rules, events);
                if was_held {
                    events.push(Event::BodyHolds {
                        body: id,
                        item: None,
                    });
                }
            }
            Place::Carried { .. } => {
                if let Some(left) = self.items.get_mut(&item) {
                    left.mass_g -= grams;
                }
                self.inventory_changed(index, rules, events);
            }
        }
        events.push(Event::BodyAte {
            body: self.bodies[eater].id,
            item,
            made,
            material,
            grams,
            energy_kj: food.energy_kj(grams),
        });
    }

    fn pick_up(&mut self, id: BodyId, item: ItemId, rules: &Content, events: &mut Vec<Event>) {
        let Some(index) = self.index_of(id) else {
            return Self::refuse(events, id, ItemAct::PickUp, item, Refusal::Unknown);
        };
        let pos = match self.reach(index, item) {
            Ok(Place::Ground { pos }) => pos,
            Ok(Place::Carried { .. }) => {
                return Self::refuse(events, id, ItemAct::PickUp, item, Refusal::NotCarried);
            }
            Err(reason) => return Self::refuse(events, id, ItemAct::PickUp, item, reason),
        };
        // The hands hold no water (amended 29 November 2026): it is taken
        // with its hollow, or not at all.
        if self.is_liquid(item, rules) {
            return Self::refuse(events, id, ItemAct::PickUp, item, Refusal::Unknown);
        }
        // A hollow takes the arms (D57, amended 20 December 2026): it is
        // not taken up while they hold loose food, as the food is not
        // taken up while they hold a hollow ([`Body::food_room_g`]).
        if self.items.get(&item).is_some_and(|i| i.hollow_ml > 0)
            && self.bodies[index].arms_food_g() > 0
        {
            return Self::refuse(events, id, ItemAct::PickUp, item, Refusal::HandsFull);
        }
        // A hollow lying with things in it is taken up with them (D57,
        // amended 28 November 2026): one thing to take, as heavy as all
        // of it.
        let inside = self.inside_on_ground(item, pos);
        let within_g = inside
            .iter()
            .filter_map(|i| self.item(*i))
            .fold(0_u32, |sum, i| sum.saturating_add(i.mass_g));
        let own_g = self.items.get(&item).map_or(0, Item::mass_g);
        let mass = own_g.saturating_add(within_g);
        let food = self
            .items
            .get(&item)
            .and_then(|i| rules.material(&i.material))
            .is_some_and(|m| m.food.is_some());
        let body = &self.bodies[index];
        let room = if food {
            body.food_room_g(&rules.movement)
        } else {
            body.capacity_g(&rules.movement).saturating_sub(body.load_g)
        };
        // A heap of food is taken by the handful (D58, amended 26 November
        // 2026; N1, 10 December 2026: anywhere, one law): what the arms
        // and the load allow, the rest left lying.
        let take = if food && inside.is_empty() {
            mass.min(room)
        } else {
            mass
        };
        if take > room || (take == 0 && mass > 0) {
            return Self::refuse(events, id, ItemAct::PickUp, item, Refusal::TooHeavy);
        }
        self.wake(index, events);
        // Taken in part (N1, 10 December 2026): the heap stays where it
        // lies, lighter, laid by whom it was; the handful is a thing of its
        // own, carried.
        let taken = if take < own_g {
            let part = ItemId(self.next_item);
            let Some(handful) = self.items.get_mut(&item).and_then(|h| h.split(part, take)) else {
                return Self::refuse(events, id, ItemAct::PickUp, item, Refusal::TooHeavy);
            };
            self.next_item += 1;
            self.items.insert(part, handful);
            if let Some(taken) = self.items.get_mut(&part) {
                taken.place = Place::Carried { body: id };
                taken.within = None;
            }
            let (material, mass_g) = self
                .items
                .get(&item)
                .map_or((String::new(), 0), |h| (h.material.clone(), h.mass_g));
            self.change(pos.chunk(), |_| {});
            events.push(Event::ItemChanged {
                item,
                material,
                mass_g,
                lost_g: take,
                at: pos,
                version: self.chunk_version(pos.chunk()),
                by: Some(id),
            });
            part
        } else {
            if let Some(taken) = self.items.get_mut(&item) {
                taken.place = Place::Carried { body: id };
                // Taken out of the hollow it lay in, if any.
                taken.within = None;
            }
            self.lift(item, pos.chunk());
            self.take_inside(index, (&inside, pos), events);
            events.push(Event::ItemRemoved {
                item,
                at: pos,
                version: self.chunk_version(pos.chunk()),
                by: Some(id),
            });
            item
        };
        let body = &mut self.bodies[index];
        let in_hand = body.held.is_none();
        if in_hand {
            body.held = Some(taken);
        } else {
            body.carried.push(taken);
        }
        self.inventory_changed(index, rules, events);
        if in_hand {
            events.push(Event::BodyHolds {
                body: id,
                item: Some(taken),
            });
        }
    }

    fn drop(&mut self, id: BodyId, item: ItemId, rules: &Content, events: &mut Vec<Event>) {
        let Some(index) = self.index_of(id) else {
            return Self::refuse(events, id, ItemAct::Drop, item, Refusal::Unknown);
        };
        if !self.bodies[index].has(item) {
            let reason = self.not_had(item);
            return Self::refuse(events, id, ItemAct::Drop, item, reason);
        }
        self.wake(index, events);
        // Water let go is poured out: it is gone (amended 29 November
        // 2026).
        if self.is_liquid(item, rules) {
            self.run_out(item, water::Lost::Spilt, events);
            self.inventory_changed(index, rules, events);
            return;
        }
        // What a hollow holds is laid down with it, still in it (D57,
        // amended 28 November 2026: a thing laid at one's feet is set
        // down, not thrown; before, what it held fell out of it).
        self.set_down_inside(index, item, events);
        let at = self.bodies[index].pos();
        let was_held = self.bodies[index].held == Some(item);
        self.bodies[index].let_go(item);
        let Some(dropped) = self.items.get_mut(&item) else {
            return;
        };
        dropped.place = Place::Ground { pos: at };
        dropped.within = None;
        dropped.laid_by = Some(id);
        let material = dropped.material.clone();
        let mass_g = dropped.mass_g;
        // One way of setting a thing down (N1, 10 December 2026): food
        // laid where a heap of it lies, going spoiled the same journée,
        // joins it, whoever laid the heap (D80 amended 27 December 2026:
        // a pile is a pile), at a hearth as anywhere
        // (D58's heaps, the project lead, 26 November 2026: « 125
        // noisettes, ce n'est pas 125 fois une noisette mais une fois 125
        // noisettes »).
        let joined = self.heap_for(item, at, rules).and_then(|heap| {
            let laid = self.items.remove(&item)?;
            let Some(into) = self.items.get_mut(&heap) else {
                self.items.insert(item, laid);
                return None;
            };
            match into.merge(laid) {
                Ok(()) => {
                    // A heap no hand had laid is now one a hand laid on.
                    into.laid_by.get_or_insert(id);
                    Some(heap)
                }
                Err(laid) => {
                    self.items.insert(item, laid);
                    None
                }
            }
        });
        if let Some(into) = joined {
            self.change(at.chunk(), |_| {});
            events.push(Event::Joined {
                item,
                into,
                material,
                laid_g: mass_g,
                mass_g: self.items.get(&into).map_or(mass_g, Item::mass_g),
                at,
                version: self.chunk_version(at.chunk()),
                by: id,
            });
        } else {
            self.lay(item, at.chunk());
            events.push(Event::ItemAdded {
                item,
                material,
                mass_g,
                at,
                version: self.chunk_version(at.chunk()),
                by: Some(id),
            });
        }
        self.inventory_changed(index, rules, events);
        if was_held {
            events.push(Event::BodyHolds {
                body: id,
                item: None,
            });
        }
    }

    /// The thing lying `item` at `pos` is `grams` lighter where it lies
    /// (N1, 10 December 2026): a bite eaten from it, told once, `by` who
    /// ate.
    fn lighter(
        &mut self,
        item: ItemId,
        pos: Pos,
        grams: u32,
        by: Option<BodyId>,
        events: &mut Vec<Event>,
    ) {
        let Some(left) = self.items.get_mut(&item) else {
            return;
        };
        left.mass_g -= grams;
        let (material, mass_g) = (left.material.clone(), left.mass_g);
        self.change(pos.chunk(), |_| {});
        events.push(Event::ItemChanged {
            item,
            material,
            mass_g,
            lost_g: grams,
            at: pos,
            version: self.chunk_version(pos.chunk()),
            by,
        });
    }

    /// The journée at whose start a heap holding `item` goes spoiled, by
    /// its number (D58, amended 26 November 2026): the journée whose start
    /// takes `item` away (D45: spoiled food goes as each journée starts),
    /// brought down to the first of its band of the content's `heap_days`
    /// journées (1: that very journée). `None` for what never spoils nor
    /// wears.
    fn heap_goes_on(&self, item: &Item, rules: &Content) -> Option<u64> {
        let per_day = self.calendar.ticks_per_day().max(1);
        let day = self.spoils_at(item, rules)?.div_ceil(per_day);
        let band = u64::from(rules.needs.pooling.heap_days.max(1));
        Some(day / band * band)
    }

    /// The heap lying at `at` that the food `item`, laid there, joins (N1,
    /// 10 December 2026; D58, amended 26 November 2026): of the same food,
    /// loose, its heap going spoiled at the start of the same journée,
    /// the first there by id. **Whoever laid it, or nobody** (D80 amended 27
    /// December 2026; before, « laid by the same body »: two bodies laid
    /// two heaps of one food side by side on one tile, and no heap ever
    /// held two hands' effort). The world's record of who laid the heap
    /// ([`Item::laid_by`]) stays its first hand's: the one who first laid
    /// it, or who first laid onto a heap no hand had laid.
    fn heap_for(&self, item: ItemId, at: Pos, rules: &Content) -> Option<ItemId> {
        let laid = self.items.get(&item)?;
        if laid.hollow_ml > 0 || rules.material(&laid.material)?.food.is_none() {
            return None;
        }
        let day = self.heap_goes_on(laid, rules)?;
        self.food_laid_in(at.chunk())
            .filter(|heap| {
                heap.id != item
                    && heap.pos() == Some(at)
                    && heap.within.is_none()
                    && heap.hollow_ml == 0
                    && heap.material == laid.material
            })
            .find(|heap| self.heap_goes_on(heap, rules) == Some(day))
            .map(Item::id)
    }

    fn hold(&mut self, id: BodyId, item: ItemId, rules: &Content, events: &mut Vec<Event>) {
        let Some(index) = self.index_of(id) else {
            return Self::refuse(events, id, ItemAct::Hold, item, Refusal::Unknown);
        };
        if self.bodies[index].held == Some(item) {
            return;
        }
        if !self.bodies[index].carried.contains(&item) {
            let reason = self.not_had(item);
            return Self::refuse(events, id, ItemAct::Hold, item, reason);
        }
        // The hands hold no water (amended 29 November 2026).
        if self.is_liquid(item, rules) {
            return Self::refuse(events, id, ItemAct::Hold, item, Refusal::Unknown);
        }
        // Taken in hand, it is out of the hollow it lay in (D57).
        if let Some(taken) = self.items.get_mut(&item) {
            taken.within = None;
        }
        let body = &mut self.bodies[index];
        body.carried.retain(|i| *i != item);
        if let Some(previous) = body.held.replace(item) {
            body.carried.push(previous);
        }
        self.inventory_changed(index, rules, events);
        events.push(Event::BodyHolds {
            body: id,
            item: Some(item),
        });
    }

    fn stow(&mut self, id: BodyId, item: ItemId, rules: &Content, events: &mut Vec<Event>) {
        let Some(index) = self.index_of(id) else {
            return Self::refuse(events, id, ItemAct::Stow, item, Refusal::Unknown);
        };
        if self.bodies[index].held != Some(item) {
            let reason = self.not_had(item);
            return Self::refuse(events, id, ItemAct::Stow, item, reason);
        }
        let body = &mut self.bodies[index];
        body.held = None;
        body.carried.push(item);
        self.inventory_changed(index, rules, events);
        events.push(Event::BodyHolds {
            body: id,
            item: None,
        });
    }

    /// `id` sets off behind `leader` (D56): when the leader walks and
    /// stands within [`FOLLOW_TILES`] of it on each axis, it takes the
    /// leader's way whole, from where the leader stands, and its goal if
    /// it walks past its sight; no search of its own. False when the
    /// leader is not walking within reach: the caller walks to its target
    /// as a [`Intention::MoveTo`].
    fn follow(
        &mut self,
        id: BodyId,
        leader: BodyId,
        rules: &Content,
        events: &mut Vec<Event>,
    ) -> bool {
        let (Some(index), Some(lead)) = (self.index_of(id), self.index_of(leader)) else {
            return false;
        };
        if index == lead {
            return false;
        }
        let (from, there) = (self.bodies[index].pos(), self.bodies[lead].pos());
        let near =
            (from.x - there.x).abs() <= FOLLOW_TILES && (from.y - there.y).abs() <= FOLLOW_TILES;
        if !near || self.bodies[lead].route.is_empty() || self.bodies[lead].condition.asleep {
            return false;
        }
        let mut route: Vec<FinePos> = Vec::with_capacity(self.bodies[lead].route.len() + 1);
        route.push(self.bodies[lead].at);
        route.extend(self.bodies[lead].route.iter().copied());
        let goal = self.bodies[lead].goal;
        self.wake(index, events);
        let body = &mut self.bodies[index];
        let at = body.at;
        body.skirted = Skirted::Not;
        body.went.clear();
        // The leader's way weighed what the leader saw burning, not what
        // it sees: it looks at its next step.
        body.burning_seen.clear();
        body.goal = goal;
        body.route = route.iter().copied().collect();
        events.push(Event::BodyWalks {
            body: id,
            from: at,
            route,
            speed_cm_per_s: rules.movement.walk_speed_cm_per_s,
        });
        true
    }

    /// Sends a body toward `target` (`ordered`: a new order, rather than a
    /// body looking again), saying how many tiles its searches expanded.
    /// A way is looked for within what the body sees from where it stands
    /// ([`World::sight_tiles_at`]) and within the content's budget of
    /// effort (D32), round the trunks of trees. With none, it walks
    /// straight toward the target, stepping round a trunk or a bush in its
    /// way and stopping before the first bigger obstacle
    /// ([`Map::walk_straight`], D31), and keeps the target to look again
    /// from there. Before an obstacle it sees no way past, it walks along
    /// it once ([`Map::skirt`]) and looks once more from there: a way seen
    /// is taken, otherwise it stops for good. It thinks aloud at each
    /// decision ([`Event::BodyThinks`]). A new order that cannot even set
    /// off is refused, saying what the body sees barring its way, a body
    /// looking again that cannot stops for good.
    // One arm for each way of setting off, each telling what it does.
    #[allow(
        clippy::too_many_lines,
        reason = "one straight reading, top to bottom; splitting it would scatter the rule"
    )]
    fn set_off(
        &mut self,
        index: usize,
        target: Pos,
        ordered: bool,
        rules: &Content,
        events: &mut Vec<Event>,
    ) -> u32 {
        let id = self.bodies[index].id;
        let from = self.bodies[index].at;
        self.bodies[index].goal = None;
        if ordered {
            self.bodies[index].skirted = Skirted::Not;
            self.bodies[index].went.clear();
        }
        // What it sees from where it stands (D32): its way is looked for
        // within it.
        let tile = from.tile();
        let sight = i32::try_from(self.sight_tiles_at(tile, rules)).unwrap_or(i32::MAX);
        let (plan, work, how) = self.plan_kept_how(index, target, sight, rules);
        let in_sight = target.x.abs_diff(tile.x) <= sight.unsigned_abs()
            && target.y.abs_diff(tile.y) <= sight.unsigned_abs();
        let no_way = !matches!(plan, Plan::Path(_));
        let counts = &mut self.path_searches;
        counts[0] += 1;
        counts[1] += u64::from(no_way);
        counts[2] += u64::from(in_sight);
        counts[3] += u64::from(in_sight && no_way);
        if let Some(notes) = &mut self.plan_notes {
            notes.push(PlanNote {
                body: id,
                ordered,
                how,
                plan: match plan {
                    Plan::Path(_) => "path",
                    Plan::Past(_) => "past",
                    Plan::Skirt(..) => "skirt",
                    Plan::Straight(..) => "straight",
                    Plan::GiveUp => "give_up",
                },
                work,
                tiles: target.x.abs_diff(tile.x).max(target.y.abs_diff(tile.y)),
                in_sight,
            });
        }
        let walk_speed = rules.movement.walk_speed_cm_per_s;
        let walks = |route: Vec<FinePos>| Event::BodyWalks {
            body: id,
            from,
            route,
            speed_cm_per_s: walk_speed,
        };
        let thinks = |thought: Thought, at: FinePos| Event::BodyThinks {
            body: id,
            thought,
            at,
        };
        match plan {
            Plan::Path(route) => {
                let body = &mut self.bodies[index];
                let after_skirting = body.skirted == Skirted::Along;
                body.skirted = Skirted::Not;
                body.went.clear();
                body.route = route.iter().copied().collect();
                if let Some(&end) = route.last() {
                    events.push(walks(route));
                    if after_skirting {
                        events.push(thinks(Thought::WaySeen, end));
                    }
                } else {
                    events.push(Event::BodyStopped { body: id, at: from });
                }
            }
            Plan::Past(route) => {
                let end = *route.last().expect("a way past is a walk");
                let body = &mut self.bodies[index];
                let after_skirting = body.skirted == Skirted::Along;
                if after_skirting {
                    body.skirted = Skirted::Beyond;
                }
                body.route = route.iter().copied().collect();
                body.goal = Some(Goal {
                    target,
                    looked_from: squared_mm(from, target.centre()),
                });
                events.push(walks(route));
                if after_skirting {
                    events.push(thinks(Thought::WaySeen, end));
                }
            }
            Plan::Skirt(route, side) => {
                let end = *route.last().expect("a skirt is a walk");
                let body = &mut self.bodies[index];
                body.skirted = Skirted::Along;
                // Where this leg began, for the first, and where it ends.
                if body.went.is_empty() {
                    body.went.push(from.tile());
                }
                body.went.push(end.tile());
                body.route = route.iter().copied().collect();
                // It looks again on arriving, wherever that is.
                body.goal = Some(Goal {
                    target,
                    looked_from: u64::MAX,
                });
                events.push(walks(route));
                events.push(thinks(Thought::Skirting { side }, end));
            }
            Plan::GiveUp => {
                self.bodies[index].skirted = Skirted::Not;
                self.bodies[index].went.clear();
                self.blocked(index, target, rules, events);
            }
            Plan::Straight(route, seen) => {
                let quarter = u64::from(MM_PER_TILE.unsigned_abs() / 4);
                if route
                    .iter()
                    .all(|p| squared_mm(*p, from) < quarter * quarter)
                {
                    self.cannot_set_off(index, target, ordered, rules, events);
                    return work;
                }
                let end = *route.last().expect("a walk");
                let body = &mut self.bodies[index];
                if seen {
                    body.skirted = Skirted::Beyond;
                }
                body.route = route.iter().copied().collect();
                body.goal = Some(Goal {
                    target,
                    looked_from: squared_mm(from, target.centre()),
                });
                events.push(walks(route));
                if seen {
                    events.push(thinks(Thought::WaySeen, end));
                }
            }
        }
        work
    }

    /// The body at `index` cannot set off toward `target`: a new order is
    /// refused, saying what it sees barring its way; a body looking again
    /// stops for good ([`World::blocked`]).
    fn cannot_set_off(
        &mut self,
        index: usize,
        target: Pos,
        ordered: bool,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        let body = &mut self.bodies[index];
        body.skirted = Skirted::Not;
        body.went.clear();
        let (id, from) = (body.id, body.at);
        if ordered {
            events.push(Event::MoveRefused {
                body: id,
                target,
                reason: self.blockage(from, target.centre(), rules),
            });
        } else {
            self.blocked(index, target, rules, events);
        }
    }

    /// How a body standing where it is sets off toward `target`
    /// ([`World::set_off`]), and the tiles its searches expanded: a way
    /// in sight to the target; else straight on while nothing in sight
    /// stops it; else a way in sight past the obstacle that stops the
    /// straight walk, back to its line beyond it; else, having skirted
    /// once, nowhere; else straight to the obstacle when it stands short
    /// of it, and along it when it stands before it ([`Map::skirt`]).
    #[cfg(test)]
    fn plan_walk(&self, index: usize, target: Pos, sight: i32, rules: &Content) -> (Plan, u32) {
        let body = &self.bodies[index];
        self.plan_from((body.at, body.skirted, &body.went), target, sight, rules)
    }

    /// [`World::plan_walk`], read back when the same plan was made lately
    /// over the same ground ([`Plans`]).
    #[cfg(test)]
    fn plan_kept(&mut self, index: usize, target: Pos, sight: i32, rules: &Content) -> (Plan, u32) {
        let (plan, work, _) = self.plan_kept_how(index, target, sight, rules);
        (plan, work)
    }

    /// [`World::plan_kept`], with how the plan was had: by the straight
    /// step, read back, or searched (the vivarium's measure, [`PlanNote`]).
    fn plan_kept_how(
        &mut self,
        index: usize,
        target: Pos,
        sight: i32,
        rules: &Content,
    ) -> (Plan, u32, &'static str) {
        self.plans.settle(self.ground_cache.fellings());
        // What it sees burning from where it stands, kept with the walk:
        // what this plan weighed ([`Body::burning_weighed`]).
        let tile = self.bodies[index].at.tile();
        let burning = if self.bodies[index].heed > 0 {
            self.burning_tiles_seen(tile, rules)
        } else {
            BTreeSet::new()
        };
        self.bodies[index].burning_seen = burning;
        let body = &self.bodies[index];
        let ground = self.foot(rules);
        // A walk that heeds what burns, something seen burning: its own
        // search, the burning tiles priced as dearer ground (block 4, 16
        // December 2026), never read back nor kept (the fires change by
        // the minute). No way found, a target beyond its sight among them
        // (23 December 2026): the walk as ever, over the ground where a
        // tile it sees burning is an obstacle as any in its sight, gone
        // round, never crossed nor ended on.
        if body.heed > 0 && !body.burning_seen.is_empty() {
            if let Some((plan, work)) = Self::plan_heeded(
                &ground,
                body.at,
                (target, sight),
                (&body.burning_seen, body.heed),
                rules,
            ) {
                return (plan, work, "heeded");
            }
            let round = Heeding {
                ground: &ground,
                burning: &body.burning_seen,
                heed: None,
                own: tile,
            };
            let budget = rules.movement.path_budget_tiles;
            let mask = ground::walkable_mask(|t| rules.movement.cost(t));
            let (plan, work) = self.plan_searched_on(
                &round,
                (body.at, body.skirted, &body.went),
                (target, sight),
                (
                    |to| {
                        Map::search_by(&round, (tile, to), (sight, budget), || {
                            ground.may_join(tile, to, sight, mask)
                        })
                    },
                    rules.movement.skirts_per_order,
                ),
            );
            return (plan, work, "round");
        }
        if let Some((plan, work)) = Self::straight_step_on(&ground, body.at, (target, sight), rules)
        {
            return (plan, work, "step");
        }
        let key = PlanKey {
            from: body.at,
            skirted: body.skirted,
            went: body.went.clone(),
            target,
            sight,
        };
        if let Some((plan, work)) = self.plans.get(&key) {
            return (plan, work, "kept");
        }
        let (plan, work) = self.plan_searched_on(
            &ground,
            (body.at, body.skirted, &body.went),
            (target, sight),
            (
                |to| self.way_searched(&ground, (tile, to), sight, (rules, WAY_WALK)),
                rules.movement.skirts_per_order,
            ),
        );
        drop(ground);
        self.plans.keep(key, &plan, work);
        (plan, work, "searched")
    }

    /// The way a walk heeding what burns takes from `from` toward
    /// `target` within `sight` (block 4, 16 December 2026; the project
    /// lead: a fire on the way is met as an obstacle, gone round by
    /// choice): the search of [`World::plan_searched_on`] over the ground
    /// where each tile of `burning` costs `heed` more ([`Heeding`]), pulled
    /// taut over the same ground. The way round costs less than the step
    /// into the flames, it goes round; else it crosses. `None` when no way
    /// is found, a target beyond its sight among them: the walk as ever
    /// over the ground where a tile seen burning is an obstacle
    /// ([`World::plan_kept_how`]).
    fn plan_heeded(
        ground: &ground::FootLookup<'_>,
        from: FinePos,
        (target, sight): (Pos, i32),
        (burning, heed): (&BTreeSet<Pos>, u32),
        rules: &Content,
    ) -> Option<(Plan, u32)> {
        let tile = from.tile();
        let budget = rules.movement.path_budget_tiles;
        // No way the search may find costs more than its budget of tiles
        // each at the dearest ground, diagonally: a dearer step weighs as
        // that (a bound of the search, not of the burn), and the sums stay
        // within their integers.
        let dearest = ground.rule().iter().filter_map(|c| *c).max().unwrap_or(0);
        let bound = budget.saturating_mul(dearest).saturating_mul(2);
        let heeding = Heeding {
            ground,
            burning,
            heed: Some(heed.min(bound)),
            own: tile,
        };
        let mask = ground::walkable_mask(|t| rules.movement.cost(t));
        let (path, work) = Map::search_by(&heeding, (tile, target), (sight, budget), || {
            ground.may_join(tile, target, sight, mask)
        });
        path.map(|p| (Plan::Path(Map::pull_by(&heeding, from, &p)), work))
    }

    /// The way `body`, set off now on a new order toward `target`, would
    /// walk, as a walk it sets off on is planned (D32): its route's tiles,
    /// none when it would see no way (lot 3d of the mental map, 4
    /// December 2026). A perception of the ground in its view, not a walk:
    /// what its legs would take, the way it sees round what it sees, the
    /// trees' trunks too. A young child weighs by it whether a walk of its
    /// own keeps its carer in its sight (`brain::carer::leashed`).
    #[must_use]
    pub fn way_planned(&self, body: BodyId, target: Pos, rules: &Content) -> Vec<Pos> {
        let Some(index) = self.index_of(body) else {
            return Vec::new();
        };
        let from = self.bodies[index].at;
        let sight = i32::try_from(self.sight_tiles_at(from.tile(), rules)).unwrap_or(i32::MAX);
        let ground = self.foot(rules);
        let plan = Self::straight_step_on(&ground, from, (target, sight), rules)
            .unwrap_or_else(|| {
                self.plan_searched_on(
                    &ground,
                    (from, Skirted::Not, &[]),
                    (target, sight),
                    (
                        |to| {
                            self.way_searched(&ground, (from.tile(), to), sight, (rules, WAY_LEASH))
                        },
                        rules.movement.skirts_per_order,
                    ),
                )
            })
            .0;
        match plan {
            Plan::Path(route)
            | Plan::Past(route)
            | Plan::Skirt(route, _)
            | Plan::Straight(route, _) => route.iter().map(|p| p.tile()).collect(),
            Plan::GiveUp => Vec::new(),
        }
    }

    /// [`World::plan_walk`] for a body at `from`, where it is in skirting
    /// and the legs it `went` for its order: the straight step when it
    /// holds ([`World::straight_step`]), else as searched.
    #[cfg(test)]
    fn plan_from(
        &self,
        (from, skirted, went): (FinePos, Skirted, &[Pos]),
        target: Pos,
        sight: i32,
        rules: &Content,
    ) -> (Plan, u32) {
        self.straight_step(from, target, sight, rules)
            .unwrap_or_else(|| self.plan_searched((from, skirted, went), target, sight, rules))
    }

    /// The ground read tile by tile for one walk's plan under `rules`
    /// ([`ground::FootLookup`]).
    fn foot(&self, rules: &Content) -> ground::FootLookup<'_> {
        let movement = &rules.movement;
        self.ground_cache.foot_at(
            &self.map,
            (&self.species, &self.open_ground, self.seed()),
            |t| movement.cost(t),
        )
    }

    /// The search of a way from `from` to `to` within `sight` tiles and
    /// the content's budget ([`Map::search_gated`]), its answer read back
    /// when the same search was made lately over the same ground
    /// ([`ground::Ground::way_kept`], lesson 6 of the paths: the brain's
    /// look and the walk it orders made the same search); `asker` counts
    /// who asked.
    fn way_searched(
        &self,
        ground: &ground::FootLookup<'_>,
        (from, to): (Pos, Pos),
        sight: i32,
        (rules, asker): (&Content, usize),
    ) -> ground::WayAnswer {
        let budget = rules.movement.path_budget_tiles;
        let key = ground::WayKey {
            from,
            to,
            reach: sight,
            budget,
        };
        if let Some(kept) = self.ground_cache.way_kept(key, ground.rule(), asker) {
            return kept;
        }
        let fellings = self.ground_cache.fellings();
        let mask = ground::walkable_mask(|t| rules.movement.cost(t));
        let answer = Map::search_by(ground, (from, to), (sight, budget), || {
            ground.may_join(from, to, sight, mask)
        });
        self.ground_cache
            .keep_way(key, ground.rule(), fellings, answer.clone());
        answer
    }

    /// [`World::plan_from`] by the search, the straight step not tried.
    #[cfg(test)]
    fn plan_searched(
        &self,
        (from, skirted, went): (FinePos, Skirted, &[Pos]),
        target: Pos,
        sight: i32,
        rules: &Content,
    ) -> (Plan, u32) {
        let ground = self.foot(rules);
        self.plan_searched_on(
            &ground,
            (from, skirted, went),
            (target, sight),
            (
                |to| self.way_searched(&ground, (from.tile(), to), sight, (rules, WAY_WALK)),
                rules.movement.skirts_per_order,
            ),
        )
    }

    /// [`World::plan_searched`] over `ground`, read for this plan; `way`
    /// searches a way over that ground from where it stands to a tile
    /// ([`World::way_searched`], or a search of its own for a ground no
    /// kept answer holds for).
    fn plan_searched_on(
        &self,
        ground: &impl map::Footing,
        (from, skirted, went): (FinePos, Skirted, &[Pos]),
        (target, sight): (Pos, i32),
        (way, skirts): (impl Fn(Pos) -> ground::WayAnswer, u32),
    ) -> (Plan, u32) {
        let tile = from.tile();
        // Before an A*'s first tiles are past, the pre-test by the chunks'
        // pieces (D32): a target no walkable ground joins within the
        // square is refused, the whole budget counted.
        let (path, mut work) = way(target);
        if let Some(path) = path {
            return (Plan::Path(Map::pull_by(ground, from, &path)), work);
        }
        let straight = Map::walk_straight_by(ground, from, target.centre(), sight);
        let seen = |p: Pos| {
            p.x.abs_diff(tile.x) <= sight.unsigned_abs()
                && p.y.abs_diff(tile.y) <= sight.unsigned_abs()
        };
        let end = straight.last().copied().unwrap_or(from);
        // Straight on while nothing in sight stops it; and a target seen on
        // ground it may not enter is only walked toward.
        if end == target.centre() || !seen(end.tile()) {
            let seen_way = skirted == Skirted::Along;
            return (Plan::Straight(straight, seen_way), work);
        }
        if seen(target) && !ground.stands(target) {
            return (Plan::Straight(straight, false), work);
        }
        let open = |p: Pos| ground.open(p);
        if !seen(target)
            && let Some(past) = self.map.past_obstacle(end, target.centre(), sight, open)
        {
            let (path, spent) = way(past);
            work += spent;
            if let Some(path) = path.filter(|p| !p.is_empty()) {
                return (Plan::Past(Map::pull_by(ground, from, &path)), work);
            }
        }
        // Along the obstacle: as many legs for one order as the content
        // allows, after each a look from where it stands, none ending on
        // a tile a leg of this order began or ended on (it never circles);
        // the legs spent, it stops and says so (D54).
        let legs = went.len().saturating_sub(1);
        if legs >= usize::try_from(skirts).unwrap_or(usize::MAX) {
            return (Plan::GiveUp, work);
        }
        let near = u64::from(MM_PER_TILE.unsigned_abs()) * 3 / 2;
        if squared_mm(end, from) > near * near {
            return (Plan::Straight(straight, false), work);
        }
        let plan = match Map::skirt_by(ground, from, target, sight) {
            Some((_, path)) if path.last().is_some_and(|end| went.contains(end)) => Plan::GiveUp,
            Some((side, path)) => Plan::Skirt(Map::pull_by(ground, from, &path), side),
            None => Plan::Straight(straight, false),
        };
        (plan, work)
    }

    /// The straight step (gathering by patch, lot 1, 7 December 2026): a
    /// short walk to a target in sight whose straight line from where the
    /// body stands to the target's centre crosses only open ground no
    /// dearer than the target's tile, with no trunk, is the one segment to
    /// the target's centre, and no search is made: that is the way the
    /// search and its pull ([`World::plan_searched`]) find, to the
    /// millimetre.
    ///
    /// Why it is the same way. The line's tiles join the two ends by
    /// straight steps, one a tile of the axes' distances `dx + dy` (where
    /// the line crosses a corner, one of the two tiles beside it is open,
    /// or the line is barred), each no dearer than the target's tile
    /// (`c`): the search's best way costs at most `(dx + dy) c`. Its
    /// heuristic never overestimates and, the cheapest terrain a whole
    /// number of straight steps, never decreases along a step: it expands
    /// each tile once at most, and only tiles whose distances (on the
    /// longer axis, at the cheapest terrain) from both ends sum to no
    /// more, which lie within `(dx + dy) c / cheapest` tiles on each axis.
    /// When that square holds no more tiles than the search's budget, the
    /// search finds a way (the pre-test by the chunks' pieces says
    /// « maybe » where a way exists). The way it finds ends on the
    /// target's tile, so the pull may cross any tile no dearer than it:
    /// from where the body stands, the farthest point it reaches in a
    /// straight line is the target, and the way pulled is the one segment.
    /// Its work counted is the tiles of the line, not the search's.
    /// Outside these bounds, the search as ever.
    #[cfg(test)]
    fn straight_step(
        &self,
        from: FinePos,
        target: Pos,
        sight: i32,
        rules: &Content,
    ) -> Option<(Plan, u32)> {
        Self::straight_step_on(&self.foot(rules), from, (target, sight), rules)
    }

    /// [`World::straight_step`] over `ground`, read for this plan.
    fn straight_step_on(
        ground: &ground::FootLookup<'_>,
        from: FinePos,
        (target, sight): (Pos, i32),
        rules: &Content,
    ) -> Option<(Plan, u32)> {
        let tile = from.tile();
        if tile == target {
            return None;
        }
        let (dx, dy) = (target.x.abs_diff(tile.x), target.y.abs_diff(tile.y));
        if dx > sight.unsigned_abs() || dy > sight.unsigned_abs() {
            return None;
        }
        let cheapest = ground.rule().iter().filter_map(|c| *c).min()?;
        if cheapest == 0 || cheapest % map::STRAIGHT_COST != 0 {
            return None;
        }
        let dearest = ground.terrain_cost(target)?;
        let side = u64::from(dx + dy) * u64::from(dearest) / u64::from(cheapest) + 1;
        if side * side > u64::from(rules.movement.path_budget_tiles) {
            return None;
        }
        // Not from a trunk's tile nor from ground it may not walk.
        ground.cost_at(tile)?;
        let open = |p: Pos| p == tile || ground.cost_at(p).is_some_and(|c| c <= dearest);
        line_clear(from, target.centre(), open)
            .then(|| (Plan::Path(vec![target.centre()]), dx + dy + 1))
    }

    /// A body that walked straight for want of a way and stopped looks
    /// again from where it stands, toward the same target, but only from
    /// nearer to it than where it last looked, or after skirting an
    /// obstacle: it never circles before a wall. Otherwise it stops for
    /// good and says it is blocked; on its target, it simply stays. The
    /// tiles its search expanded.
    fn look_again(
        &mut self,
        index: usize,
        goal: Goal,
        rules: &Content,
        events: &mut Vec<Event>,
    ) -> u32 {
        // Arrived: its stop was told on arrival, once, and nothing bars it.
        if self.bodies[index].at == goal.target.centre() {
            self.bodies[index].forget_way();
            return 0;
        }
        if squared_mm(self.bodies[index].at, goal.target.centre()) >= goal.looked_from {
            self.bodies[index].forget_way();
            self.blocked(index, goal.target, rules, events);
            return 0;
        }
        self.set_off(index, goal.target, false, rules, events)
    }

    /// Tells that a body stopped for good short of `target`, and what it
    /// sees barring its way.
    fn blocked(&self, index: usize, target: Pos, rules: &Content, events: &mut Vec<Event>) {
        let body = &self.bodies[index];
        events.push(Event::BodyBlocked {
            body: body.id,
            at: body.at,
            target,
            reason: self.blockage(body.at, target.centre(), rules),
        });
        events.push(Event::BodyThinks {
            body: body.id,
            thought: Thought::NoWay,
            at: body.at,
        });
    }

    /// What bars the way from `at` toward `toward`, looked for along the
    /// line between them up to [`BLOCKAGE_REACH_MM`] ahead (a body stops
    /// short of the first tile it may not enter, [`map::line_reach`]): the
    /// first tile it may not enter, a little to each side too so a line
    /// slipping between two at a corner sees them. Water or the cliff by
    /// name; anything else, nothing ahead or the map's edge: no way seen.
    fn blockage(&self, at: FinePos, toward: FinePos, rules: &Content) -> Blockage {
        /// Millimetres between two points looked at along the line.
        const STEP: i64 = 25;
        /// How far to each side of the line a point is looked at too.
        const SIDE: i32 = 30;
        let (dx, dy) = (i64::from(toward.x - at.x), i64::from(toward.y - at.y));
        let length = (dx * dx + dy * dy).unsigned_abs().isqrt();
        let length = i64::try_from(length).unwrap_or(i64::MAX);
        if length == 0 {
            return Blockage::NoWay;
        }
        let own = at.tile();
        let reach = length.min(BLOCKAGE_REACH_MM);
        for along in (0..=reach / STEP).map(|i| i * STEP) {
            let point = |ox: i32, oy: i32| {
                let x = i64::from(at.x) + dx * along / length;
                let y = i64::from(at.y) + dy * along / length;
                FinePos::new(
                    i32::try_from(x).unwrap_or(at.x) + ox,
                    i32::try_from(y).unwrap_or(at.y) + oy,
                )
                .tile()
            };
            for p in [
                point(0, 0),
                point(SIDE, 0),
                point(-SIDE, 0),
                point(0, SIDE),
                point(0, -SIDE),
            ] {
                if p == own {
                    continue;
                }
                match self.map.get(p) {
                    None => return Blockage::NoWay,
                    Some(t) if rules.movement.cost(t).is_none() => {
                        return match t {
                            Terrain::Water => Blockage::Water,
                            Terrain::Rock => Blockage::Rock,
                            _ => Blockage::NoWay,
                        };
                    }
                    Some(_) => {}
                }
            }
        }
        Blockage::NoWay
    }

    /// Whether a body standing at `from` sees a way on foot to `to`
    /// within `sight` tiles (lot 3 of the mental map, 4 December 2026):
    /// the search its walk would make first (`World::set_off`, D32),
    /// round what it sees, the trees' trunks too. A perception of the
    /// ground in its view, not a walk.
    #[must_use]
    pub fn way_in_sight(&self, from: Pos, to: Pos, sight: i32, rules: &Content) -> bool {
        self.way_searched(&self.foot(rules), (from, to), sight, (rules, WAY_LOOK))
            .0
            .is_some()
    }

    /// How far a body standing on `pos` sees, in tiles on each axis
    /// (D32): the content's sight from the most open walkable ground it
    /// stands on or touches. In the heart of a wood, the forest's; at its
    /// edge, it sees out, as from the open ground beside it; in the dark,
    /// no farther than the light shows, and never under the next tile.
    /// Public for the vivarium's measure of the meetings between tribes.
    #[must_use]
    pub fn sight_tiles_at(&self, pos: Pos, rules: &Content) -> u32 {
        let movement = &rules.movement;
        let own = movement.sight_tiles(self.map.get(pos).unwrap_or(Terrain::Rock));
        let day = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| Pos::new(pos.x + dx, pos.y + dy)))
            .filter_map(|p| self.map.get(p))
            .filter(|t| movement.cost(*t).is_some())
            .map(|t| movement.sight_tiles(t))
            .fold(own, u32::max);
        // Never under the next tile: in the dark, felt if not seen, as
        // the brain's own sight (`brain::sight_at`).
        day.min(self.seen_tiles(pos, rules)).max(1)
    }

    /// The light on the ground at `pos` now, in lux: the sky's, through
    /// a forest's canopy where one stands ([`sky`]). `None` in a world
    /// whose content has no light: there, the night's sight is the day's.
    #[must_use]
    pub fn lux_at(&self, pos: Pos, rules: &Content) -> Option<f64> {
        let sky = self.sky_now(rules)?;
        Some(self.lux_under(pos, rules, sky))
    }

    /// The sky's light now, in lux, before any canopy or fire: the same
    /// for every body of a tick. `None` in a world whose content has no
    /// light.
    fn sky_now(&self, rules: &Content) -> Option<f64> {
        let light = rules.movement.light.as_ref()?;
        let now = self.time();
        let per_day = self.calendar.ticks_per_day();
        let dusk = per_day * u64::from(rules.needs.night_from_percent.get(now.season)) / 100;
        Some(sky::sky_lux(light, now.day, now.tick_of_day, per_day, dusk))
    }

    /// [`World::lux_at`] under the sky's light `sky` ([`World::sky_now`]),
    /// the content having a light.
    fn lux_under(&self, pos: Pos, rules: &Content, sky: f64) -> f64 {
        let Some(light) = rules.movement.light.as_ref() else {
            return sky;
        };
        // The light of what burns near, under the canopy with it (D62).
        self.lit(
            pos,
            rules,
            sky::through_canopy(light, sky, self.map.get(pos) == Some(Terrain::Forest)),
        )
    }

    /// The fear of the falling light a body standing on `pos` feels now,
    /// in per mille (the falling light, 17 December 2026): read from the
    /// light on the ground there ([`World::lux_at`]: the sky's, through a
    /// canopy, and of what burns near), whole where fruit at hand is no
    /// longer seen ([`sky::fear_permille`]): whole in the dark, nothing out
    /// of it, without the fear in the content (`light.fear_from_lux` 0); in
    /// a world whose content has no light, whole by night.
    #[must_use]
    pub fn dark_fear_permille(&self, pos: Pos, rules: &Content) -> u32 {
        let (Some(light), Some(sky)) = (rules.movement.light.as_ref(), self.sky_now(rules)) else {
            return if self.is_night(rules) { 1000 } else { 0 };
        };
        let lux = self.lux_under(pos, rules, sky);
        let mm = sky::seen_mm(light, &light.fruit, sky::ground_luminance(light, lux));
        if mm < light.reach_mm {
            return 1000;
        }
        sky::fear_permille(light, lux)
    }

    /// The fear of the falling light a body standing on `pos` would feel
    /// over the ticks `from..to` from now, summed, in per mille minutes
    /// (the falling light, 17 December 2026): as the sky's course gives
    /// the light there (the sun's, the moon's, the stars'), through a
    /// canopy where one stands, and by the light of what burns near it now
    /// when `fire` (what burns is seen; its burning on is taken as it is).
    /// 0 in a world whose content has no light.
    #[must_use]
    pub fn dark_fear_ahead(
        &self,
        pos: Pos,
        rules: &Content,
        (from, to): (u64, u64),
        fire: bool,
    ) -> u64 {
        let Some(light) = rules.movement.light.as_ref() else {
            return 0;
        };
        if light.fear_from_lux == 0 || to <= from {
            return 0;
        }
        let forest = self.map.get(pos) == Some(Terrain::Forest);
        // What burns near is read once, and only when the sky leaves a
        // fear for it to lower.
        let mut burning: Option<f64> = (!fire || !self.lights_burn()).then_some(0.0);
        let per_day = self.calendar.ticks_per_day().max(1);
        let now = self.tick.0;
        let (mut t, end) = (now.saturating_add(from), now.saturating_add(to));
        let mut sum = 0_u64;
        while t < end {
            let time = self.calendar.time_at(Tick(t));
            let dusk = per_day * u64::from(rules.needs.night_from_percent.get(time.season)) / 100;
            let day_end = t - time.tick_of_day + per_day;
            let stop = end.min(day_end);
            let a = usize::try_from(time.tick_of_day * 1440 / per_day).unwrap_or(1440);
            let b = usize::try_from((stop - (t - time.tick_of_day)) * 1440 / per_day)
                .unwrap_or(1440)
                .min(1440);
            // A whole day is read by its total alone, its table made only
            // when what burns near is read minute by minute (the lightening
            // pass, 22 December 2026).
            let whole = a == 0 && b == 1440;
            let mut table = (!whole).then(|| sky::fear_day(light, time.day, per_day, dusk, forest));
            let plain = match &table {
                None => sky::fear_day_total(light, time.day, per_day, dusk, forest),
                Some(table) if b > a => table.sum[b] - table.sum[a],
                Some(_) => 0,
            };
            let near = if plain == 0 {
                0.0
            } else {
                *burning.get_or_insert_with(|| self.fire_lux(pos, rules))
            };
            if near > 0.0 {
                let table = table
                    .get_or_insert_with(|| sky::fear_day(light, time.day, per_day, dusk, forest));
                for &lux in table.sky.get(a..b).unwrap_or(&[]) {
                    sum += u64::from(sky::fear_lit(light, lux, forest, near));
                }
            } else {
                sum += plain;
            }
            t = stop;
        }
        sum
    }

    /// The sun's height above (or under) the horizon now, in whole
    /// degrees (1 December 2026): what a body reads of the sky. `None` in
    /// a world whose content has no light.
    #[must_use]
    pub fn sun_degrees(&self, rules: &Content) -> Option<i32> {
        let light = rules.movement.light.as_ref()?;
        let now = self.time();
        let per_day = self.calendar.ticks_per_day();
        let dusk = per_day * u64::from(rules.needs.night_from_percent.get(now.season)) / 100;
        Some(sky::sun_degrees(light, now.tick_of_day, per_day, dusk))
    }

    /// The ticks left before the sun leaves too little light on open
    /// ground to see fruit at hand ([`sky::open_dark_tick`]), read on its
    /// height now: 0 past it, the night's light left aside. `None` in a
    /// world whose content has no light (1 December 2026).
    #[must_use]
    pub fn open_light_left_ticks(&self, rules: &Content) -> Option<u64> {
        let light = rules.movement.light.as_ref()?;
        let now = self.time();
        let per_day = self.calendar.ticks_per_day();
        let dusk = per_day * u64::from(rules.needs.night_from_percent.get(now.season)) / 100;
        Some(sky::open_dark_tick(light, per_day, dusk).saturating_sub(now.tick_of_day))
    }

    /// [`World::open_light_left_ticks`] where `pos` stands: under the
    /// canopy of a wood the dark comes sooner (7 December 2026).
    #[must_use]
    pub fn light_left_ticks_at(&self, pos: Pos, rules: &Content) -> Option<u64> {
        let light = rules.movement.light.as_ref()?;
        let now = self.time();
        let per_day = self.calendar.ticks_per_day();
        let dusk = per_day * u64::from(rules.needs.night_from_percent.get(now.season)) / 100;
        let forest = self.map.get(pos) == Some(Terrain::Forest);
        Some(sky::dark_tick(light, per_day, dusk, forest).saturating_sub(now.tick_of_day))
    }

    /// Whether the moon lights the sky now, above the stars' own glow (1
    /// December 2026). False in a world whose content has no light.
    #[must_use]
    pub fn moon_lights(&self, rules: &Content) -> bool {
        let Some(light) = rules.movement.light.as_ref() else {
            return false;
        };
        let now = self.time();
        let per_day = self.calendar.ticks_per_day();
        let dusk = per_day * u64::from(rules.needs.night_from_percent.get(now.season)) / 100;
        sky::moon_lights(light, now.day, now.tick_of_day, per_day, dusk)
    }

    /// Whether `body`, woken and standing still now, would fall asleep
    /// again at once by the law of sleep (D34, amended 2 December 2026):
    /// its pressure at or over the upper threshold of a body at rest, at
    /// this hour of its clock and with its hunger or thirst. `None`
    /// without the law in the content.
    #[must_use]
    pub fn sleep_holds(&self, body: &Body, rules: &Content) -> Option<bool> {
        let mut hour = self.sleep_hour(rules)?;
        Some(Self::sleep_holds_at(body, &mut hour, &rules.needs))
    }

    /// The law of sleep at this tick's hour of the body clock, for
    /// [`World::sleep_holds_at`] over many bodies: `None` without the law
    /// in the content.
    #[must_use]
    pub fn sleep_hour<'a>(&self, rules: &'a Content) -> Option<content::SleepHour<'a>> {
        let sleep = rules.needs.sleep.as_ref()?;
        let per_day = self.calendar.ticks_per_day();
        let now = self.time();
        let dusk = per_day * u64::from(rules.needs.night_from_percent.get(now.season)) / 100;
        Some(sleep.at_hour(sleep.hour_milli(now.tick_of_day, per_day, dusk)))
    }

    /// [`World::sleep_holds`] by the law at this tick's hour
    /// ([`World::sleep_hour`]).
    pub fn sleep_holds_at(
        body: &Body,
        hour: &mut content::SleepHour<'_>,
        needs: &content::Needs,
    ) -> bool {
        let c = &body.condition;
        let need = hour.need_of(
            c.pressing_points(needs),
            c.thirst_felt(needs),
            c.cold.points(),
        );
        c.fatigue.0 / (GAUGE_SCALE / 10) >= hour.onset_tenths(false, need)
    }

    /// How far a body standing on `pos` sees a body, a camp or a landmark
    /// by the light there now, in tiles; [`u32::MAX`] without a light in
    /// the content. A body sees no farther than its sight by day
    /// ([`World::sight_tiles_at`]); by night, the dark shortens it.
    #[must_use]
    pub fn seen_tiles(&self, pos: Pos, rules: &Content) -> u32 {
        self.seen_mm(pos, rules, false)
            .map_or(u32::MAX, |mm| mm / 1000)
    }

    /// How far a body on `pos` sees a body (`fruit` false) or fruit among
    /// leaves (`fruit` true), in millimetres, by the light there now.
    /// `None` without a light in the content.
    #[must_use]
    pub fn seen_mm(&self, pos: Pos, rules: &Content, fruit: bool) -> Option<u32> {
        self.seen_mm_under(pos, rules, fruit, self.sky_now(rules))
    }

    /// [`World::seen_mm`] under the sky's light `sky` ([`World::sky_now`]).
    fn seen_mm_under(
        &self,
        pos: Pos,
        rules: &Content,
        fruit: bool,
        sky: Option<f64>,
    ) -> Option<u32> {
        let light = rules.movement.light.as_ref()?;
        let lux = self.lux_under(pos, rules, sky?);
        let target = if fruit { &light.fruit } else { &light.body };
        Some(sky::seen_mm(
            light,
            target,
            sky::ground_luminance(light, lux),
        ))
    }

    /// The share of its picking rate a body on `pos` keeps by the light
    /// there, in thousandths: fruit seen within a hand's reach is groped
    /// for, picked the slower by that share (1 December 2026). 1000
    /// without a light in the content.
    #[must_use]
    pub fn picking_permille(&self, pos: Pos, rules: &Content) -> u64 {
        self.picking_permille_under(pos, rules, self.sky_now(rules))
    }

    /// [`World::picking_permille`] under the sky's light `sky`
    /// ([`World::sky_now`]).
    fn picking_permille_under(&self, pos: Pos, rules: &Content, sky: Option<f64>) -> u64 {
        match (
            rules.movement.light.as_ref(),
            self.seen_mm_under(pos, rules, true, sky),
        ) {
            (Some(light), Some(mm)) => picking_by_seen(light, mm),
            _ => 1000,
        }
    }

    /// The share of its pace a body walking on `pos` keeps by the light
    /// there, in thousandths (3 December 2026, P3 of the paths study): its
    /// whole pace seeing a body `pace_sight_mm` away or farther, slower
    /// in proportion below, down to `pace_slowest_permille` seeing
    /// nothing. 1000 without a light in the content.
    #[must_use]
    pub fn dark_pace_permille(&self, pos: Pos, rules: &Content) -> u32 {
        self.dark_pace_permille_under(pos, rules, self.sky_now(rules))
    }

    /// [`World::dark_pace_permille`] under the sky's light `sky`
    /// ([`World::sky_now`]).
    fn dark_pace_permille_under(&self, pos: Pos, rules: &Content, sky: Option<f64>) -> u32 {
        match (
            rules.movement.light.as_ref(),
            self.seen_mm_under(pos, rules, false, sky),
        ) {
            (Some(light), Some(mm)) => pace_by_seen(light, mm),
            _ => 1000,
        }
    }

    /// The sky's light this tick as the walkers and pickers see it
    /// (lesson 5): the light without fire for the open ground and under
    /// the canopy, and the shares it gives, each worked out once for the
    /// tick when first needed, where they were worked out again for every
    /// body. `None` without a light in the content.
    fn sky_sight(&self, rules: &Content) -> Option<SkySight> {
        let light = rules.movement.light.as_ref()?;
        let sky = self.sky_now(rules)?;
        let fires = self.lights_burn();
        let lux = [false, true].map(|forest| sky::through_canopy(light, sky, forest));
        Some(SkySight {
            lux,
            // What burns lights a tile only under 100 lux ([`World::lit`]).
            fire: lux.map(|l| fires && l < 100.0),
            pace: [None; 2],
            picking: [None; 2],
        })
    }

    /// [`World::dark_pace_permille`] under the tick's [`SkySight`]: the
    /// same. The tile's canopy is read only when it changes the answer,
    /// the light worked out again only where a fire adds to it.
    fn dark_pace_in(&self, pos: Pos, rules: &Content, sight: &mut Option<SkySight>) -> u32 {
        let (Some(s), Some(light)) = (sight.as_mut(), rules.movement.light.as_ref()) else {
            return 1000;
        };
        if let [Some(open), Some(under)] = s.pace
            && open == under
            && s.fire == [false, false]
        {
            return open;
        }
        let forest = usize::from(self.map.get(pos) == Some(Terrain::Forest));
        let lux = s.lit(self, pos, rules, forest);
        let pace = |lux: f64| {
            pace_by_seen(
                light,
                sky::seen_mm(light, &light.body, sky::ground_luminance(light, lux)),
            )
        };
        match lux {
            Some(lux) => pace(lux),
            None => *s.pace[forest].get_or_insert_with(|| pace(s.lux[forest])),
        }
    }

    /// [`World::picking_permille`] under the tick's [`SkySight`], as
    /// [`World::dark_pace_in`].
    fn picking_in(&self, pos: Pos, rules: &Content, sight: &mut Option<SkySight>) -> u64 {
        let (Some(s), Some(light)) = (sight.as_mut(), rules.movement.light.as_ref()) else {
            return 1000;
        };
        if let [Some(open), Some(under)] = s.picking
            && open == under
            && s.fire == [false, false]
        {
            return open;
        }
        let forest = usize::from(self.map.get(pos) == Some(Terrain::Forest));
        let lux = s.lit(self, pos, rules, forest);
        let picking = |lux: f64| {
            picking_by_seen(
                light,
                sky::seen_mm(light, &light.fruit, sky::ground_luminance(light, lux)),
            )
        };
        match lux {
            Some(lux) => picking(lux),
            None => *s.picking[forest].get_or_insert_with(|| picking(s.lux[forest])),
        }
    }

    /// Who lies on `at` but `except` (D70): a living body lying, not
    /// carried (a carried infant lies with its carrier).
    #[must_use]
    pub fn lying_on(&self, at: Pos, except: BodyId) -> Option<BodyId> {
        self.bodies
            .iter()
            .find(|b| {
                b.lying
                    && b.id != except
                    && b.carried_by.is_none()
                    && b.condition.vitality.points() > 0
                    && b.pos() == at
            })
            .map(|b| b.id)
    }

    /// The body at `index` moved (D70): it lay down, got up, or stepped
    /// from the tile `from` onto the one it stands on (`from` is its own
    /// tile when it moved without leaving it). Each asleep within the
    /// content's reach of the movement may wake, by the chance of its
    /// distance to the nearer of the movement's two ends: one chance a
    /// movement, one table for all of them (amended 30 December 2026;
    /// before, only lying down and getting up stirred, and a body walking
    /// past a sleeper gave it no chance to wake).
    /// A carried infant does not stir anyone (it moves with its carrier)
    /// nor is woken apart from it.
    fn stir(&mut self, index: usize, from: Pos, rules: &Content, events: &mut Vec<Event>) {
        let Some(place) = &rules.needs.place else {
            return;
        };
        let (by, at) = (self.bodies[index].id, self.bodies[index].pos());
        if self.bodies[index].carried_by.is_some() {
            return;
        }
        let reach = place.reach_tiles();
        let dice = self.life_dice();
        let tick = self.tick().0;
        for b in &mut self.bodies {
            if b.id == by
                || !b.condition.asleep
                || b.carried_by.is_some()
                || b.condition.vitality.points() == 0
            {
                continue;
            }
            let p = b.pos();
            let away = |q: Pos| p.x.abs_diff(q.x).max(p.y.abs_diff(q.y));
            let tiles = away(at).min(away(from));
            if tiles > reach {
                continue;
            }
            let roll = r#gen::scatter::roll(
                dice,
                r#gen::scatter::purpose::WOKEN_BY_NEIGHBOUR,
                &[tick, u64::from(b.id.0), u64::from(by.0)],
            ) % 1000;
            if roll >= u64::from(place.wake_permille(tiles)) {
                continue;
            }
            b.condition.asleep = false;
            events.push(Event::ConditionChanged {
                body: b.id,
                summary: b.condition.summary(),
            });
            events.push(Event::WokenBy {
                body: b.id,
                by,
                tiles,
            });
        }
    }

    /// Wakes a body up, if asleep; any deliberate act does.
    fn wake(&mut self, index: usize, events: &mut Vec<Event>) {
        let body = &mut self.bodies[index];
        if body.condition.asleep {
            body.condition.asleep = false;
            events.push(Event::ConditionChanged {
                body: body.id,
                summary: body.condition.summary(),
            });
        }
    }
}

/// The square of the distance between two fine points, in square
/// millimetres.
fn squared_mm(a: FinePos, b: FinePos) -> u64 {
    // Unsigned and saturating: a target at the ends of the fine grid (a
    // client's coordinates, D03) is far, not an overflow.
    let (dx, dy) = (u64::from(a.x.abs_diff(b.x)), u64::from(a.y.abs_diff(b.y)));
    (dx * dx).saturating_add(dy * dy)
}

/// Walking speed under a load, in percent of the unloaded speed: linear
/// from 100 % empty to the content's percent at full capacity.
fn loaded_speed(movement: &Movement, load_g: u32) -> u32 {
    let full = u64::from(movement.carry_capacity_g);
    let load = u64::from(load_g).min(full);
    let slowest = u64::from(movement.speed_percent_at_full_load);
    u32::try_from(100 - (100 - slowest) * load / full).expect("percent")
}

// Not generation: a body's walk is worked out in floats.
#[allow(
    clippy::cast_possible_truncation,
    clippy::float_arithmetic,
    reason = "values bounded by the world size and the content ranges; float maths of the simulation, the same result on every run"
)]
/// Moves a walking body for one tick ([`stride`]), telling the tile it
/// steps onto and its stop.
/// The tick's sky as the walkers and pickers see it ([`World::sky_sight`]),
/// for the open ground (0) and under the canopy (1): the light without
/// fire, whether a fire may add to it, and the pace and picking shares
/// it gives, once worked out.
struct SkySight {
    lux: [f64; 2],
    fire: [bool; 2],
    pace: [Option<u32>; 2],
    picking: [Option<u64>; 2],
}

impl SkySight {
    /// The light on `pos` (canopy `forest`) when a fire adds to it, as
    /// [`World::lux_under`] gives it; `None` when it is the light kept.
    fn lit(&self, world: &World, pos: Pos, rules: &Content, forest: usize) -> Option<f64> {
        if !self.fire[forest] {
            return None;
        }
        let lux = world.lit(pos, rules, self.lux[forest]);
        (lux.to_bits() != self.lux[forest].to_bits()).then_some(lux)
    }
}

/// The share of its pace a body keeps seeing a body `mm` away
/// ([`World::dark_pace_permille`]).
fn pace_by_seen(light: &content::Light, mm: u32) -> u32 {
    let sight = u64::from(light.pace_sight_mm.max(1));
    let slowest = u64::from(light.pace_slowest_permille.min(1000));
    let seen = u64::from(mm).min(sight);
    u32::try_from(slowest + (1000 - slowest) * seen / sight).unwrap_or(1000)
}

/// The share of its picking rate a body keeps seeing fruit `mm` away
/// ([`World::picking_permille`]).
fn picking_by_seen(light: &content::Light, mm: u32) -> u64 {
    (u64::from(mm) * 1000 / u64::from(light.reach_mm.max(1))).min(1000)
}

fn walk(
    body: &mut Body,
    map: &Map,
    movement: &Movement,
    (speed_percent, slope): (u32, u32),
    ticks_per_second: f64,
    events: &mut Vec<Event>,
) {
    let tile_before = body.at.tile();
    stride(
        &mut body.at,
        &mut body.route,
        map,
        movement,
        (speed_percent, slope),
        ticks_per_second,
        |_| {},
    );
    let tile = body.at.tile();
    if tile != tile_before {
        events.push(Event::BodyMoved {
            body: body.id,
            to: tile,
            at: body.at,
            remaining: body.route.len(),
        });
    }
    if body.route.is_empty() {
        events.push(Event::BodyStopped {
            body: body.id,
            at: body.at,
        });
    }
}

/// The speed a body standing at `at` walks at this tick, in millimetres a
/// tick: the terrain's, under `speed_percent` (its load).
#[allow(
    clippy::float_arithmetic,
    reason = "float maths of the simulation, the same result on every run"
)]
fn pace(
    at: FinePos,
    map: &Map,
    movement: &Movement,
    (speed_percent, slope): (u32, u32),
    ticks_per_second: f64,
) -> f64 {
    let terrain = map.get(at.tile()).unwrap_or(Terrain::Rock);
    // A straight segment may graze the corner of a tile it may not enter
    // (`line_clear`), and a body placed to the millimetre can stand a few
    // millimetres into it: it goes on at the slowest pace, never stuck.
    let speed = match movement.speed_cm_per_s(terrain) {
        0 => movement.slowest_speed_cm_per_s(),
        speed => speed,
    };
    // On a slope (`slope`, per mille of the flat's pace), slower up and
    // steep down, a little faster gently down (M2 of « apprendre », lot
    // 2: Tobler 1993, [`slope_pace_permille`]).
    // Millimetres this tick: 143 cm/s at 10 ticks/s is exactly 143 mm.
    f64::from(speed * 10 * speed_percent) / 100.0 / ticks_per_second * f64::from(slope) / 1000.0
}

/// The run a slope is read over ahead of a walker, in millimetres
/// (« réglé »: the map's heights are whole decimetres; over 8 m a grade
/// is read to about one per cent).
const SLOPE_RUN_MM: f64 = 8000.0;

/// The grade a walker at `at` heading to `toward` walks on, in per mille
/// (rise over run): the ground's height under it and [`SLOPE_RUN_MM`]
/// ahead along its heading, whatever the distance to `toward`, rounded to
/// ten per mille; `None` on a map with no heights, or standing. No
/// height that far ahead (the map's edge): the farthest whole metre
/// along its heading that has one, over that run.
///
/// Before (23 December 2026), the run was the distance to `toward` when
/// that was shorter: a body whose route's next point lay three
/// centimetres ahead, past a tile's edge a decimetre higher, read a
/// grade of some 3,300 per mille and walked at the slowest pace there
/// is, six millimetres in two journées; told to walk at each thought,
/// it died of thirst 77 tiles from the water it walked to (seed 611,
/// person 23, journée 28).
#[allow(
    clippy::cast_possible_truncation,
    clippy::float_arithmetic,
    reason = "a grade bounded by the map's heights, rounded to whole per mille"
)]
fn grade_permille(
    height: impl Fn(Pos) -> Option<i16>,
    at: FinePos,
    toward: Option<FinePos>,
) -> Option<i32> {
    /// A metre, in millimetres: the step the run is shortened by where
    /// the ground ahead has no height.
    const METRE_MM: f64 = 1000.0;
    let next = toward?;
    let d = at.distance_to(next);
    if d < 1.0 {
        return None;
    }
    let e0 = height(at.tile())?;
    let mut run = SLOPE_RUN_MM;
    while run >= METRE_MM {
        let ratio = run / d;
        let ahead = FinePos::new(
            at.x + (f64::from(next.x - at.x) * ratio).round() as i32,
            at.y + (f64::from(next.y - at.y) * ratio).round() as i32,
        );
        if let Some(e1) = height(ahead.tile()) {
            // Decimetres to millimetres: a hundred.
            let grade = f64::from(i32::from(e1) - i32::from(e0)) * 100.0 / run * 1000.0;
            return Some(((grade / 10.0).round() as i32) * 10);
        }
        run -= METRE_MM;
    }
    None
}

/// A walker's pace on a grade of `grade` per mille, in per mille of its
/// pace on the flat: Tobler's hiking function (Tobler 1993,
/// `6·e^(−3.5·|s + 0.05|)` km/h) over its value at `s = 0`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::float_arithmetic,
    reason = "a bounded factor rounded to whole per mille"
)]
#[must_use]
pub fn slope_pace_permille(grade: i32) -> u32 {
    // On grades of whole hundredths `n`, the exponent is `−0.035·m` with
    // `m = |n + 5| − 5`: `e^(−0.035)` raised to `m` by multiplications
    // alone (D24: no transcendental function), the same per mille.
    const STEP: f64 = 0.965_605_416_257_566_5;
    let m = (grade.div_euclid(10) + 5).abs() - 5;
    let v = if m >= 0 {
        power(STEP, m.unsigned_abs())
    } else {
        power(1.0 / STEP, m.unsigned_abs())
    };
    (v * 1000.0).round().max(1.0) as u32
}

/// `base` to the power `n`, by squaring: multiplications alone.
#[allow(
    clippy::float_arithmetic,
    reason = "basic arithmetic, the same on every machine"
)]
fn power(mut base: f64, mut n: u32) -> f64 {
    let mut out = 1.0;
    while n > 0 {
        if n & 1 == 1 {
            out *= base;
        }
        base *= base;
        n >>= 1;
    }
    out
}

/// What a metre walked on a grade of `grade` per mille costs, in per mille
/// of a metre on the flat: Minetti et al. 2002's cost of walking,
/// `C(i) = 280.5 i⁵ − 58.7 i⁴ − 76.8 i³ + 51.9 i² + 19.6 i + 2.5` J/(kg·m),
/// over `C(0)`, `i` within the grades measured (±0.45).
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::float_arithmetic,
    reason = "a bounded factor rounded to whole per mille"
)]
#[must_use]
pub fn slope_effort_permille(grade: i32) -> u32 {
    let i = (f64::from(grade) / 1000.0).clamp(-0.45, 0.45);
    let c = |i: f64| {
        // Horner's form: multiplications alone (D24).
        ((((280.5 * i - 58.7) * i - 76.8) * i + 51.9) * i + 19.6) * i + 2.5
    };
    (c(i) / c(0.0) * 1000.0).round().max(1.0) as u32
}

/// One tick of a walk: as far along the route as the speed of the
/// terrain the body stands on allows, waypoint after waypoint, each one
/// reached handed to `reached`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::float_arithmetic,
    reason = "values bounded by the world size and the content ranges; float maths of the simulation, the same result on every run"
)]
fn stride(
    at: &mut FinePos,
    route: &mut VecDeque<FinePos>,
    map: &Map,
    movement: &Movement,
    (speed_percent, slope): (u32, u32),
    ticks_per_second: f64,
    mut reached: impl FnMut(FinePos),
) {
    let mut budget = pace(*at, map, movement, (speed_percent, slope), ticks_per_second);
    while budget > 0.0 {
        let Some(&next) = route.front() else {
            break;
        };
        let distance = at.distance_to(next);
        if distance <= budget {
            *at = next;
            route.pop_front();
            reached(next);
            budget -= distance;
        } else {
            let ratio = budget / distance;
            *at = FinePos::new(
                at.x + (f64::from(next.x - at.x) * ratio).round() as i32,
                at.y + (f64::from(next.y - at.y) * ratio).round() as i32,
            );
            budget = 0.0;
        }
    }
}

/// The rest of a body's walk as it will go if nothing changes, worked out
/// with the very steps of the simulation (`stride`): the points where
/// it turns or its pace changes (the terrain under it, D32), each with the
/// tick it stands there, `now` being the tick it stands at `at`. Between
/// two of them it walks straight at one pace, so a client that moves it
/// by time between them shows it where the world has it (A6). The last
/// point is the end of the route.
#[allow(
    clippy::float_arithmetic,
    reason = "float maths of the simulation, the same result on every run"
)]
pub fn timeline(
    at: FinePos,
    route: impl IntoIterator<Item = FinePos>,
    map: &Map,
    movement: &Movement,
    speed_percent: u32,
    ticks_per_second: f64,
    now: u64,
) -> Vec<(FinePos, u64)> {
    let mut route: VecDeque<FinePos> = route.into_iter().collect();
    let (mut at, mut tick) = (at, now);
    let mut points = Vec::new();
    let slope = |at: FinePos, route: &VecDeque<FinePos>| {
        grade_permille(|p| map.elevation(p), at, route.front().copied())
            .map_or(1000, slope_pace_permille)
    };
    let mut last_pace = pace(
        at,
        map,
        movement,
        (speed_percent, slope(at, &route)),
        ticks_per_second,
    );
    while !route.is_empty() {
        let this_slope = slope(at, &route);
        let this_pace = pace(
            at,
            map,
            movement,
            (speed_percent, this_slope),
            ticks_per_second,
        );
        if (this_pace - last_pace).abs() > f64::EPSILON
            && points.last().is_none_or(|&(p, _)| p != at)
        {
            points.push((at, tick));
        }
        last_pace = this_pace;
        // A waypoint reached during the tick is told at the tick's end,
        // within a tick's walk (a few centimetres) of the truth.
        let mut turns = Vec::new();
        stride(
            &mut at,
            &mut route,
            map,
            movement,
            (speed_percent, this_slope),
            ticks_per_second,
            |p| turns.push(p),
        );
        tick += 1;
        points.extend(turns.into_iter().map(|p| (p, tick)));
    }
    points
}

impl Default for World {
    /// The standard valley with the sample content.
    fn default() -> Self {
        Self::new(Calendar::default(), &Content::sample())
    }
}

#[cfg(test)]
mod tests {
    /// A decimetre step between two tiles is the same slope whether the
    /// route's next point lies three centimetres or eight metres ahead.
    #[test]
    fn a_grade_is_read_over_its_run_whatever_the_distance_to_the_next_point() {
        // The ground rises a decimetre north of the tile's edge.
        let height = |p: Pos| Some(i16::from(p.y < 10));
        let at = FinePos::new(5_500, 10_020);
        let near = grade_permille(height, at, Some(FinePos::new(5_500, 9_990)));
        let far = grade_permille(height, at, Some(FinePos::new(5_500, 2_020)));
        assert_eq!(near, far);
        // A decimetre over eight metres: ten per mille, to the ten.
        assert_eq!(far, Some(10));
        // No height eight metres ahead: the farthest metre that has one.
        let edge = |p: Pos| (p.y >= 6).then_some(i16::from(p.y < 10));
        assert_eq!(
            grade_permille(edge, at, Some(FinePos::new(5_500, 9_990))),
            Some(30)
        );
        assert_eq!(
            grade_permille(|_| None, at, Some(FinePos::new(5_500, 9_990))),
            None
        );
    }

    use super::*;

    fn rules() -> Content {
        Content::sample()
    }

    #[test]
    fn a_division_in_64_bits_gives_the_128_bits_quotient() {
        let big = u128::from(u64::MAX);
        for (n, d) in [
            (0, 1),
            (7, 2),
            (big, 3),
            (big + 1, 3),
            (big * 5, big),
            (3, big + 9),
        ] {
            assert_eq!(div_u128(n, d), n / d, "{n} / {d}");
        }
        let (top, low) = (i128::from(i64::MAX), i128::from(i64::MIN));
        for (n, d) in [
            (-7, 2),
            (7, -2),
            (low, -1),
            (low, 1),
            (top + 1, 2),
            (-5, top + 2),
            (low - 3, 7),
        ] {
            assert_eq!(div_i128(n, d), n / d, "{n} / {d}");
        }
    }

    /// The sample rules as before D54: one skirt for an order, then the body
    /// stops.
    fn rules_before_d54() -> Content {
        let mut rules = Content::sample();
        rules.movement.skirts_per_order = 1;
        rules
    }

    fn small_world() -> World {
        // 4 ticks per day: easy to reason about. A valley of 768: the same
        // rules as the game's, made in a fraction of the time. Body 1
        // born at the camp, as for a player.
        let mut world = World::with_valley(Calendar::new(2, 2).unwrap(), &rules(), 768);
        world.spawn_at_camp().expect("grass by the camp");
        world
    }

    /// The pre-test by the chunks' pieces (D32) against the plain A*, over
    /// random pairs within a sight: the same path or none in every case,
    /// the same work on a path found, and a refusal by the pre-test only
    /// where the A* found nothing either. The pairs found, the pairs the
    /// pre-test refused.
    fn pieces_against_the_search(
        world: &World,
        seed: u64,
        count: usize,
        reach: i32,
        budget: u32,
    ) -> (usize, usize) {
        let rules = rules();
        let movement = &rules.movement;
        let cost = |t: Terrain| movement.cost(t);
        let trunks = world.trunks();
        let blocked = |p: Pos| trunks.blocks(p);
        let mask = ground::walkable_mask(cost);
        let map = world.map();
        let mut rng = crate::r#gen::Lcg::new(seed);
        let (mut found, mut refused, mut done) = (0, 0, 0);
        let side = |n: u32| i32::try_from(n).expect("small map");
        let span = u32::try_from(2 * reach + 1).expect("small reach");
        while done < count {
            let a = Pos::new(
                side(rng.next_below(map.width())),
                side(rng.next_below(map.height())),
            );
            let b = Pos::new(
                a.x + side(rng.next_below(span)) - reach,
                a.y + side(rng.next_below(span)) - reach,
            );
            if map.get(b).is_none() {
                continue;
            }
            done += 1;
            let plain = map.search(a, b, reach, budget, cost, blocked);
            let mut gate_said = None;
            let gated = map.search_gated(a, b, reach, budget, cost, blocked, || {
                let may = trunks.may_join(a, b, reach, mask);
                gate_said = Some(may);
                may
            });
            assert_eq!(gated.0, plain.0, "{a:?} -> {b:?}: the same path or none");
            match gate_said {
                Some(false) => {
                    assert_eq!(plain.0, None, "{a:?} -> {b:?}: refused, yet a way");
                    assert_eq!(gated.1, budget.saturating_add(1));
                    refused += 1;
                }
                _ => assert_eq!(gated.1, plain.1, "{a:?} -> {b:?}: the same work"),
            }
            found += usize::from(plain.0.is_some());
        }
        (found, refused)
    }

    #[test]
    fn the_pieces_pre_test_refuses_only_what_no_path_joins_on_the_valley() {
        // The game's valley, trunks and all, with no budget: a refusal by
        // the pieces is a pair truly apart within the square.
        let world = World::with_valley(Calendar::new(2, 2).unwrap(), &rules(), 768);
        let (found, refused) = pieces_against_the_search(&world, 11, 600, 60, u32::MAX);
        assert!(
            found > 200 && refused > 10,
            "both cases seen: {found}, {refused}"
        );
        // And under the game's budget: the refusals the search pays for.
        let (found, refused) = pieces_against_the_search(&world, 12, 600, 60, 1_500);
        assert!(
            found > 200 && refused > 10,
            "both cases seen: {found}, {refused}"
        );
    }

    #[test]
    fn the_pieces_pre_test_refuses_only_what_no_path_joins_on_the_vivarium() {
        let map = Map::on_window_by(
            crate::plan::zone_window().clone(),
            crate::plan::VIVARIUM_SEED,
            map::VIVARIUM_GENERATOR,
        );
        let world = World::on_valley(Calendar::new(2, 2).unwrap(), &rules(), map);
        // The zone is one land for the most part: few pairs are apart.
        let (found, refused) = pieces_against_the_search(&world, 13, 600, 60, 1_500);
        assert!(
            found > 200 && refused > 0,
            "both cases seen: {found}, {refused}"
        );
        let (found, _) = pieces_against_the_search(&world, 14, 300, 25, u32::MAX);
        assert!(found > 50, "ways found in the forest: {found}");
    }

    fn open_field() -> World {
        let mut world = World::empty(
            Calendar::new(10, 100).unwrap(),
            Map::filled(8, 8, Terrain::Grass),
        );
        world.spawn_body(Pos::new(0, 0));
        world
    }

    fn go(world: &mut World, target: Pos) {
        world.queue(Intention::move_to(BodyId(1), target));
    }

    /// Runs until body 1 stops, returning the ticks it took.
    fn until_stopped(world: &mut World, events: &mut Vec<Event>) -> u64 {
        let rules = rules();
        for n in 1..10_000 {
            world.step(&rules, events);
            if events.iter().any(|e| {
                matches!(
                    e,
                    Event::BodyStopped {
                        body: BodyId(1),
                        ..
                    }
                )
            }) {
                return n;
            }
        }
        panic!("body 1 never stopped");
    }

    #[test]
    fn new_world_starts_at_tick_zero_on_day_one_with_nobody() {
        let w = World::default();
        assert_eq!(w.tick(), Tick(0));
        assert_eq!(w.time().day, 1);
        assert!(w.bodies().is_empty(), "no idle body: a player's is born");
        assert_eq!(
            (w.map().width(), w.map().height()),
            (VALLEY_SIZE, VALLEY_SIZE)
        );
        let text = serde_json::to_string(&w).unwrap();
        assert!(
            !text.contains("\"tiles\""),
            "terrain is not in the snapshot"
        );
        assert!(text.contains("\"items\""), "items are");
    }

    #[test]
    fn a_body_is_born_on_free_grass_nearest_the_camp() {
        let mut w = World::with_valley(Calendar::new(2, 2).unwrap(), &rules(), 768);
        let camp = w.map().camp();
        let first = w.spawn_at_camp().expect("grass by the camp");
        let second = w.spawn_at_camp().expect("grass by the camp");
        assert_eq!((first, second), (BodyId(1), BodyId(2)));
        let (a, b) = (w.body(first).unwrap(), w.body(second).unwrap());
        assert_ne!(a.pos(), b.pos(), "never on a tile a body stands on");
        for body in [a, b] {
            assert_eq!(w.map().get(body.pos()), Some(Terrain::Grass));
            assert!(!w.is_trunk(body.pos()));
            assert_eq!(body.at(), body.pos().centre());
        }
        let (dx, dy) = (a.pos().x - camp.x, a.pos().y - camp.y);
        assert!(dx.abs().max(dy.abs()) <= 3, "by the camp: {dx}, {dy}");
        let near = |p: Pos| (p.x - camp.x).abs().max((p.y - camp.y).abs());
        assert!(near(a.pos()) <= near(b.pos()), "the nearest first");
    }

    #[test]
    fn a_day_started_event_fires_on_each_day_boundary() {
        let mut w = small_world();
        let mut events = Vec::new();
        w.advance(12, &rules(), &mut events); // three full days
        events.retain(|e| matches!(e, Event::DayStarted { .. }));
        assert_eq!(
            events,
            vec![
                Event::DayStarted { day: 2 },
                Event::DayStarted { day: 3 },
                Event::DayStarted { day: 4 },
            ]
        );
        assert_eq!(w.time().day, 4);
        assert!(w.time().is_day_start());
    }

    #[test]
    fn no_event_before_the_first_boundary() {
        let mut w = small_world();
        let mut events = Vec::new();
        w.advance(3, &rules(), &mut events);
        assert!(!events.iter().any(|e| matches!(e, Event::DayStarted { .. })));
        assert_eq!(w.time().day, 1);
    }

    /// The second audit of 20 November 2026 (report 6): on a real valley,
    /// whose waters and woods make the walk skirt obstacles, a `move_to`
    /// at the ends of `i32` went through `FinePos::distance_to` and
    /// overflowed, killing the lead's debug server with one message. The
    /// open field above never skirts anything, so it never saw it.
    #[test]
    fn a_walk_toward_the_ends_of_i32_on_a_valley_never_overflows() {
        let rules = rules();
        let mut w = World::with_valley(Calendar::new(10, 100).unwrap(), &rules, 256);
        let start = (0..256 * 256)
            .map(|i| Pos::new(i % 256, i / 256))
            .find(|&p| {
                w.map()
                    .get(p)
                    .is_some_and(|t| rules.movement.cost(t).is_some())
            })
            .expect("a walkable tile");
        let body = w.spawn_body(start);
        for target in [
            Pos::new(i32::MIN, 0),
            Pos::new(i32::MIN, i32::MIN),
            Pos::new(i32::MAX, i32::MAX),
            Pos::new(0, i32::MAX),
            Pos::new(-2_145_000, 7),
        ] {
            let mut events = Vec::new();
            w.queue(Intention::move_to(body, target));
            // Sixty ticks: the overflow came on the first one; the body
            // must stay alive on this cold valley long enough.
            w.advance(60, &rules, &mut events);
            let at = w.body(body).expect("the body").pos();
            assert!(w.map().get(at).is_some(), "move_to {target:?}: at {at:?}");
        }
    }

    /// A client's coordinates reach the simulation unchecked (D03): a
    /// target at the ends of `i32` or just past the map's edge never
    /// overflows (the debug build keeps overflow checks on). A walk toward
    /// it stops at the map's edge, as toward any target off the map; a
    /// teleport stands the body on the map or is refused; a drink is
    /// refused.
    #[test]
    fn targets_off_the_map_are_refused_or_stopped_not_overflowed() {
        let rules = rules();
        let edge = [
            Pos::new(i32::MIN, i32::MIN),
            Pos::new(i32::MAX, i32::MAX),
            Pos::new(i32::MIN, 0),
            Pos::new(0, i32::MAX),
            Pos::new(3_000_000, 0),
            Pos::new(8, 0),
            Pos::new(0, 8),
            Pos::new(-1, 0),
            Pos::new(0, -1),
        ];
        for target in edge {
            let mut w = open_field();
            let mut events = Vec::new();
            go(&mut w, target);
            w.advance(300, &rules, &mut events);
            let at = w.body(BodyId(1)).expect("body 1").pos();
            assert!(w.map().get(at).is_some(), "move_to {target:?}: at {at:?}");
            assert!(
                events.iter().any(|e| matches!(
                    e,
                    Event::BodyStopped {
                        body: BodyId(1),
                        ..
                    } | Event::MoveRefused {
                        body: BodyId(1),
                        ..
                    }
                )),
                "move_to {target:?}: {events:?}"
            );

            events.clear();
            w.queue(Intention::Teleport {
                body: BodyId(1),
                target,
            });
            w.advance(1, &rules, &mut events);
            let at = w.body(BodyId(1)).expect("body 1").pos();
            assert!(w.map().get(at).is_some(), "teleport {target:?}: at {at:?}");
            assert!(
                events.iter().any(|e| matches!(
                    e,
                    Event::MoveRefused { body: BodyId(1), target: t, reason: Blockage::NoWay } if *t == target
                ) || matches!(e, Event::BodyMoved { body: BodyId(1), .. })),
                "teleport {target:?}: {events:?}"
            );

            events.clear();
            w.queue(Intention::Drink {
                body: BodyId(1),
                at: target,
            });
            w.advance(1, &rules, &mut events);
            assert!(
                events.iter().any(|e| matches!(
                    e,
                    Event::DrinkRefused { body: BodyId(1), at, reason: Refusal::OutOfReach | Refusal::NotWater } if *at == target
                )),
                "drink {target:?}: {events:?}"
            );
        }
    }

    #[test]
    fn a_teleport_stands_the_body_on_walkable_ground_nearby() {
        let mut w = small_world();
        let rules = rules();
        let mut events = Vec::new();
        // Into the cliff (rock), 20 rows above its foot: the nearest
        // walkable tile below it.
        let foot = i32::try_from(w.map().height() / 8).expect("small");
        let target = Pos::new(100, foot - 20);
        w.queue(Intention::Teleport {
            body: BodyId(1),
            target,
        });
        w.advance(1, &rules, &mut events);
        let at = w.body(BodyId(1)).expect("body 1").pos();
        assert!(
            rules
                .movement
                .cost(w.map().get(at).expect("on the map"))
                .is_some(),
            "{at:?}"
        );
        assert!(
            (at.x - target.x).abs() <= TELEPORT_REACH && (at.y - target.y).abs() <= TELEPORT_REACH
        );
        assert!(events.iter().any(
            |e| matches!(e, Event::BodyMoved { body: BodyId(1), to, remaining: 0, .. } if *to == at)
        ));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::BodyStopped {
                body: BodyId(1),
                ..
            }
        )));
        // Far past the map: nothing walkable within reach, refused.
        let far = Pos::new(-1000, -1000);
        events.clear();
        w.queue(Intention::Teleport {
            body: BodyId(1),
            target: far,
        });
        w.advance(1, &rules, &mut events);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::MoveRefused { target, .. } if *target == far))
        );
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), at);
    }

    #[test]
    fn advancing_is_deterministic() {
        let mut a = small_world();
        let mut b = small_world();
        let (mut ea, mut eb) = (Vec::new(), Vec::new());
        // Some grass near body 1, whatever the valley's size.
        let start = a.body(BodyId(1)).expect("body 1").pos();
        let target = a
            .map()
            .nearest(Pos::new(start.x + 20, start.y), Terrain::Grass)
            .expect("grass near the camp");
        go(&mut a, target);
        go(&mut b, target);
        a.advance(1_000, &rules(), &mut ea);
        b.advance(1_000, &rules(), &mut eb);
        assert_eq!(a.tick(), b.tick());
        assert_eq!(ea, eb);
        assert_eq!(a.bodies(), b.bodies());
        assert!(ea.iter().any(|e| matches!(e, Event::BodyMoved { .. })));
    }

    #[test]
    fn a_body_walks_at_the_content_speed_and_arrives() {
        // 143 cm/s at 10 ticks/s: 143 mm per tick; two tiles east is
        // 2 000 mm from centre to centre, so 14 ticks.
        let mut w = open_field();
        let mut events = Vec::new();
        go(&mut w, Pos::new(2, 0));
        w.step(&rules(), &mut events); // tick 1: the walk starts and the body moves at once
        assert_eq!(
            events[0],
            Event::BodyWalks {
                body: BodyId(1),
                from: Pos::new(0, 0).centre(),
                route: vec![Pos::new(2, 0).centre()],
                speed_cm_per_s: 143,
            },
            "one straight segment, no step through tile (1, 0)"
        );
        assert_eq!(w.body(BodyId(1)).unwrap().at(), FinePos::new(643, 500));
        events.clear();
        let took = 1 + until_stopped(&mut w, &mut events);
        assert_eq!(took, 14);
        let body = w.body(BodyId(1)).unwrap();
        assert_eq!(body.at(), Pos::new(2, 0).centre());
        assert!(!body.is_walking());
        let moved: Vec<Pos> = events
            .iter()
            .filter_map(|e| match e {
                Event::BodyMoved { to, .. } => Some(*to),
                _ => None,
            })
            .collect();
        assert_eq!(
            moved,
            vec![Pos::new(1, 0), Pos::new(2, 0)],
            "one event per tile crossed"
        );
        assert_eq!(
            events.last(),
            Some(&Event::BodyStopped {
                body: BodyId(1),
                at: Pos::new(2, 0).centre()
            })
        );
    }

    #[test]
    fn a_diagonal_walk_is_one_straight_segment() {
        let mut w = open_field();
        let mut events = Vec::new();
        go(&mut w, Pos::new(3, 3));
        // 3 000√2 = 4 243 mm at 143 mm per tick: 30 ticks.
        let took = until_stopped(&mut w, &mut events);
        assert_eq!(took, 30);
        assert!(matches!(&events[0], Event::BodyWalks { route, .. } if route.len() == 1));
        assert_eq!(w.body(BodyId(1)).unwrap().at(), Pos::new(3, 3).centre());
    }

    #[test]
    fn forest_slows_the_walk_down() {
        let mut w = World::empty(
            Calendar::new(10, 100).unwrap(),
            Map::filled(8, 1, Terrain::Forest),
        );
        w.spawn_body(Pos::new(0, 0));
        let mut events = Vec::new();
        go(&mut w, Pos::new(2, 0));
        // 95 cm/s in the forest: 95 mm per tick, 2 000 mm: 22 ticks.
        assert_eq!(until_stopped(&mut w, &mut events), 22);
    }

    #[test]
    fn a_new_intention_replaces_the_current_walk() {
        let mut w = open_field();
        let mut events = Vec::new();
        go(&mut w, Pos::new(5, 0));
        w.step(&rules(), &mut events);
        go(&mut w, Pos::new(1, 3));
        w.advance(60, &rules(), &mut events);
        assert_eq!(w.body(BodyId(1)).unwrap().pos(), Pos::new(1, 3));
        assert_eq!(w.body(BodyId(1)).unwrap().at(), Pos::new(1, 3).centre());
    }

    #[test]
    fn a_follower_within_reach_takes_its_leaders_way_and_one_too_far_walks_its_own() {
        let mut w = World::empty(
            Calendar::new(10, 100).unwrap(),
            Map::filled(48, 48, Terrain::Grass),
        );
        w.spawn_body(Pos::new(2, 2));
        let rules = rules();
        let leader = w.body(BodyId(1)).unwrap().pos();
        let near = w.spawn_body(Pos::new(leader.x + 2, leader.y));
        let far = w.spawn_body(Pos::new(leader.x + FOLLOW_TILES + 3, leader.y));
        let mut events = Vec::new();
        let target = Pos::new(leader.x + 20, leader.y + 12);
        w.queue(Intention::move_to(BodyId(1), target));
        w.step(&rules, &mut events);
        let way: Vec<FinePos> = w.body(BodyId(1)).unwrap().route().collect();
        assert_ne!(way, Vec::<FinePos>::new());
        events.clear();
        for body in [near, far] {
            w.queue(Intention::Follow {
                body,
                leader: BodyId(1),
                target,
            });
        }
        w.step(&rules, &mut events);
        // Within reach: the leader's way whole, from where it stood.
        let followed: Vec<FinePos> = w.body(near).unwrap().route().collect();
        assert_eq!(followed.last(), way.last());
        assert!(followed.len() >= way.len());
        // Too far: a way of its own to the same target.
        assert!(w.body(far).unwrap().is_walking());
        assert_eq!(
            w.body(far).unwrap().route().last().map(FinePos::tile),
            Some(target)
        );
    }

    #[test]
    fn walking_to_where_one_stands_stops_at_once() {
        let mut w = open_field();
        let mut events = Vec::new();
        go(&mut w, Pos::new(0, 0));
        w.step(&rules(), &mut events);
        assert_eq!(
            events,
            vec![Event::BodyStopped {
                body: BodyId(1),
                at: Pos::new(0, 0).centre()
            }]
        );
    }

    #[test]
    fn walks_without_a_body_are_refused_and_off_the_map_stop_at_its_edge() {
        let mut w = open_field();
        let mut events = Vec::new();
        go(&mut w, Pos::new(50, 50));
        w.queue(Intention::move_to(BodyId(9), Pos::new(1, 1)));
        w.step(&rules(), &mut events);
        assert_eq!(
            events,
            vec![
                // No path off the map: straight to its edge, 30 cm short.
                Event::BodyWalks {
                    body: BodyId(1),
                    from: Pos::new(0, 0).centre(),
                    route: vec![FinePos::new(7788, 7788)],
                    speed_cm_per_s: rules().movement.walk_speed_cm_per_s,
                },
                Event::MoveRefused {
                    body: BodyId(9),
                    target: Pos::new(1, 1),
                    reason: Blockage::NoWay,
                },
            ]
        );
    }

    /// Runs `world` until body 1 stops, at most `ticks` ticks.
    fn walk_until_stopped(world: &mut World, ticks: u32) -> Vec<Event> {
        let rules = rules();
        let mut events = Vec::new();
        for _ in 0..ticks {
            world.step(&rules, &mut events);
            if events.iter().any(|e| {
                matches!(
                    e,
                    Event::BodyStopped {
                        body: BodyId(1),
                        ..
                    } | Event::MoveRefused { .. }
                )
            }) {
                return events;
            }
        }
        panic!("body 1 never stopped");
    }

    #[test]
    fn with_no_path_within_reach_the_body_walks_straight_to_the_obstacle() {
        // A target farther than a path may go, walled in by rock: the
        // body walks straight toward it and stops before the rock. One
        // tick a second, days long enough not to tire.
        let mut map = Map::filled(1500, 1500, Terrain::Grass);
        for (x, y) in [(0, 1), (1, 0), (1, 1)] {
            map.set(Pos::new(x, y), Terrain::Rock);
        }
        const { assert!(1499 > map::PATH_REACH) };
        let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(1499, 1499));
        go(&mut w, Pos::new(0, 0));
        let events = walk_until_stopped(&mut w, 5000);
        assert!(matches!(events[0], Event::BodyWalks { ref route, .. } if route.len() == 1));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::MoveRefused { .. }))
        );
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), Pos::new(2, 2));
    }

    #[test]
    fn a_new_order_while_walking_sets_off_straight_from_where_the_body_is() {
        // Found in play (12 November 2026): a new destination clicked
        // while walking could send the body toward the centre of a tile
        // next to it first. Walking east through one tile of trees in a
        // field, past its middle, it is sent elsewhere three times over:
        // each walk sets off from where it is, to the millimetre, in one
        // straight segment, the way being clear (leaving the tile it
        // stands on costs what it costs, dearer or not).
        let rules = rules();
        let mut map = Map::filled(40, 40, Terrain::Grass);
        map.set(Pos::new(10, 10), Terrain::Forest);
        let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(5, 10));
        go(&mut w, Pos::new(30, 10));
        let mut events = Vec::new();
        while w.body(BodyId(1)).expect("body 1").at().x < 10_700 {
            w.step(&rules, &mut events);
        }
        for target in [Pos::new(4, 20), Pos::new(25, 14), Pos::new(10, 0)] {
            let at = w.body(BodyId(1)).expect("body 1").at();
            assert_eq!(at.tile(), Pos::new(10, 10), "still under the trees");
            go(&mut w, target);
            events.clear();
            w.step(&rules, &mut events);
            let walks = events.iter().find_map(|e| match e {
                Event::BodyWalks { from, route, .. } => Some((*from, route.clone())),
                _ => None,
            });
            assert_eq!(
                walks,
                Some((at, vec![target.centre()])),
                "toward {target:?}: from where it is, straight"
            );
        }
    }

    #[test]
    fn a_short_way_round_in_sight_is_always_found() {
        // Seen in play (12 November 2026): a wall two tiles ahead, its
        // end two tiles aside, the target eight to twenty tiles away.
        // Within the sight and the budget the way round is taken at once,
        // on either side, in the open and from the edge of a wood, which
        // sees out (D32).
        let rules = rules();
        for (under, distances) in [
            (Terrain::Grass, &[8, 12, 16, 20][..]),
            (Terrain::Forest, &[8, 10, 12][..]),
        ] {
            for &distance in distances {
                for side in [-1, 1] {
                    let mut map = Map::filled(60, 60, Terrain::Grass);
                    // The body at (20, 30) facing east, the wood (or the
                    // field) behind it; the wall at x 22, from one tile
                    // on one side to three on the other: its end, two
                    // tiles aside, is the way round.
                    for x in 10..=20 {
                        for y in 20..=40 {
                            map.set(Pos::new(x, y), under);
                        }
                    }
                    for dy in -3..=1 {
                        map.set(Pos::new(22, 30 - side * dy), Terrain::Water);
                    }
                    let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
                    w.spawn_body(Pos::new(20, 30));
                    let target = Pos::new(20 + distance, 30);
                    assert_eq!(
                        walk_with(&mut w, &rules, target),
                        target,
                        "from {under:?}, {distance} tiles, side {side}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_body_grazing_a_water_corner_walks_on() {
        // Found on the 768 valley: a straight walk passing 3 cm from the
        // corner of a water tile left the body a few millimetres into it,
        // its speed zero, stuck for good. It must walk on.
        let mut map = Map::filled(20, 20, Terrain::Grass);
        map.set(Pos::new(5, 5), Terrain::Water);
        let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(2, 2));
        let body = &mut w.bodies[0];
        body.at = FinePos::new(5020, 5030);
        body.route = VecDeque::from([Pos::new(9, 9).centre()]);
        walk_until_stopped(&mut w, 100);
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), Pos::new(9, 9));
    }

    #[test]
    fn across_a_river_with_its_ford_out_of_reach_the_body_walks_to_the_bank() {
        // A river with one ford upstream (10 November 2026: the sight is
        // the content's 60 tiles in the open, under a budget of 1,500
        // tiles, where it was the view's 288 with no budget). A ford
        // fifteen tiles aside is seen and taken; one fifty tiles aside is
        // in sight but the way round it costs more than the budget; one
        // seventy tiles aside is out of sight. Since 12 November 2026 a
        // body stopped at the bank skirts it once, about fifty tiles to the
        // side where the river ends sooner in sight, and looks once more:
        // the ford fifty tiles aside is then found; the one seventy tiles
        // aside is not, the two sides alike in sight, and the body stops
        // after one skirt (D32).
        let river = |ford: i32| {
            let mut map = Map::filled(900, 200, Terrain::Grass);
            for x in 0..900 {
                map.set(Pos::new(x, 100), Terrain::Water);
            }
            map.set(Pos::new(ford, 100), Terrain::Ford);
            map
        };
        for (ford, reaches, why) in [
            (
                815,
                true,
                "a ford in sight, the way round within the budget",
            ),
            (850, true, "a ford in sight, the way round over the budget"),
            (870, false, "a ford out of sight"),
        ] {
            let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), river(ford));
            w.spawn_body(Pos::new(800, 90));
            let events = walk_until_done(&mut w, &rules(), Pos::new(800, 110), 20_000);
            let at = w.body(BodyId(1)).expect("body 1").pos();
            if reaches {
                assert_eq!(at, Pos::new(800, 110), "{why}");
            } else {
                assert_eq!(blocks(&events).len(), 1, "{why}");
                assert!(at.y == 99 && (at.x - 800).abs() <= 50, "{why}: {at:?}");
            }
        }
    }

    #[test]
    fn an_order_across_the_water_from_the_bank_is_refused_saying_why() {
        // Found in play (12 November 2026): the body already at the bank,
        // a click across the river refused at once said nothing. It says
        // what it sees barring its way, as a blocked body does (D32).
        // The body stands on a rock in the river, a single tile: no bank
        // to skirt along either (D32).
        let mut map = Map::filled(100, 100, Terrain::Grass);
        for y in 45..=55 {
            for x in 0..100 {
                map.set(Pos::new(x, y), Terrain::Water);
            }
        }
        map.set(Pos::new(50, 49), Terrain::Grass);
        let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(50, 49));
        go(&mut w, Pos::new(50, 60));
        let mut events = Vec::new();
        w.step(&rules(), &mut events);
        assert!(
            events.contains(&Event::MoveRefused {
                body: BodyId(1),
                target: Pos::new(50, 60),
                reason: Blockage::Water,
            }),
            "{events:?}"
        );
    }

    /// A field with a wall of water across the middle, and a body `from`
    /// its west side with its target east of it, forty tiles away: the
    /// way round exists, thirty tiles aside. The body stands in a patch
    /// of `terrain_under_the_body` five tiles across.
    fn walled_field(terrain_under_the_body: Terrain) -> (World, Pos) {
        let mut map = Map::filled(80, 80, Terrain::Grass);
        for y in 25..=55 {
            map.set(Pos::new(40, y), Terrain::Water);
        }
        for y in 38..=42 {
            for x in 18..=22 {
                map.set(Pos::new(x, y), terrain_under_the_body);
            }
        }
        let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(20, 40));
        (w, Pos::new(60, 40))
    }

    fn walk_with(w: &mut World, rules: &Content, target: Pos) -> Pos {
        go(w, target);
        let mut events = Vec::new();
        for _ in 0..5000 {
            w.step(rules, &mut events);
            if events.iter().any(|e| {
                matches!(
                    e,
                    Event::BodyStopped {
                        body: BodyId(1),
                        ..
                    } | Event::MoveRefused { .. }
                )
            }) {
                return w.body(BodyId(1)).expect("body 1").pos();
            }
        }
        panic!("body 1 never stopped");
    }

    /// The route body 1 sets off along toward `target`.
    fn first_route(w: &mut World, rules: &Content, target: Pos) -> Vec<FinePos> {
        go(w, target);
        let mut events = Vec::new();
        w.step(rules, &mut events);
        events
            .into_iter()
            .find_map(|e| match e {
                Event::BodyWalks { route, .. } => Some(route),
                _ => None,
            })
            .expect("body 1 sets off")
    }

    #[test]
    fn sight_follows_the_ground_around_the_body() {
        // The same ground: from the grass (sight 60) the way round the
        // water is seen and taken at once; from the heart of a wood (sight
        // 25) the target is out of sight, but the water's end is not: the
        // body goes round it back to its line beyond the water, then on
        // (12 November 2026).
        let mut rules = rules();
        rules.movement.path_budget_tiles = u32::MAX;
        let (mut w, target) = walled_field(Terrain::Grass);
        assert!(first_route(&mut w, &rules, target).len() > 1, "a way round");
        assert_eq!(walk_with(&mut w, &rules, target), target, "round the water");
        let (mut w, target) = walled_field(Terrain::Forest);
        let route = first_route(&mut w, &rules, target);
        assert!(route.len() > 1, "round the water's end");
        assert_eq!(
            route.last(),
            Some(&FinePos::new(41_500, 40_500)),
            "back on its line"
        );
        let mut events = Vec::new();
        for _ in 0..500 {
            w.step(&rules, &mut events);
        }
        assert_eq!(
            w.body(BodyId(1)).expect("body 1").pos(),
            target,
            "then round it"
        );
        // In the heart of a wood a near way round is seen: a pond two
        // tiles ahead, the target ten tiles away.
        let mut map = Map::filled(80, 80, Terrain::Forest);
        for y in 38..=42 {
            map.set(Pos::new(23, y), Terrain::Water);
        }
        let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(20, 40));
        assert!(first_route(&mut w, &rules, Pos::new(30, 40)).len() > 1);
        assert_eq!(
            walk_with(&mut w, &rules, Pos::new(30, 40)),
            Pos::new(30, 40),
            "round the pond"
        );
    }

    #[test]
    fn at_a_woods_edge_the_body_sees_out() {
        // Sight from the most open walkable ground the body stands on or
        // touches: the open's 60 at a wood's edge, even across a corner;
        // the forest's 25 in its heart; water beside it is no opening.
        let rules = rules();
        let mut map = Map::filled(20, 20, Terrain::Forest);
        map.set(Pos::new(15, 15), Terrain::Grass);
        map.set(Pos::new(5, 6), Terrain::Water);
        let w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        assert_eq!(
            w.sight_tiles_at(Pos::new(15, 15), &rules),
            60,
            "in the open"
        );
        assert_eq!(
            w.sight_tiles_at(Pos::new(14, 14), &rules),
            60,
            "at the edge"
        );
        assert_eq!(
            w.sight_tiles_at(Pos::new(15, 13), &rules),
            25,
            "two tiles in"
        );
        assert_eq!(w.sight_tiles_at(Pos::new(5, 5), &rules), 25, "beside water");
        assert_eq!(
            w.sight_tiles_at(Pos::new(0, 0), &rules),
            25,
            "at the map's corner"
        );
    }

    #[test]
    fn stopped_by_a_wall_the_body_looks_again_and_goes_round() {
        // A wall of water seventy tiles long, from the map's edge, its end
        // eight tiles aside of the way; the target eighty tiles off, out of
        // sight. The wall's end in sight, the body goes round it back to
        // its line beyond the wall (12 November 2026), looks again from
        // there, sees the target and goes on.
        let rules = rules();
        let mut map = Map::filled(140, 140, Terrain::Grass);
        for y in 0..=70 {
            map.set(Pos::new(70, y), Terrain::Water);
        }
        let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(20, 62));
        let target = Pos::new(100, 62);
        let route = first_route(&mut w, &rules, target);
        assert_eq!(
            route.last(),
            Some(&FinePos::new(71_500, 62_500)),
            "past the wall"
        );
        assert!(route.len() > 1, "round its end");
        let mut events = Vec::new();
        for _ in 0..2000 {
            w.step(&rules, &mut events);
        }
        let walks = events
            .iter()
            .filter(|e| matches!(e, Event::BodyWalks { .. }))
            .count();
        assert_eq!(walks, 1, "one look again, past the wall");
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), target);
    }

    #[test]
    fn a_body_looks_again_only_from_nearer() {
        // A target walled in: the body walks straight to the wall, looks
        // again, finds no way, skirts the wall once, looks once more from
        // there and stops for good: no second skirt.
        let rules = rules_before_d54();
        let mut map = Map::filled(60, 60, Terrain::Grass);
        for i in 35..=45 {
            for p in [(i, 35), (i, 45), (35, i), (45, i)] {
                map.set(Pos::new(p.0, p.1), Terrain::Water);
            }
        }
        let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(10, 40));
        let route = first_route(&mut w, &rules, Pos::new(40, 40));
        assert_eq!(route, vec![FinePos::new(34_700, 40_500)]);
        let mut events = Vec::new();
        for _ in 0..1000 {
            w.step(&rules, &mut events);
        }
        let walks = events
            .iter()
            .filter(|e| matches!(e, Event::BodyWalks { .. }))
            .count();
        assert_eq!(walks, 1, "one skirt along the wall");
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::MoveRefused { .. }))
        );
        let body = w.body(BodyId(1)).expect("body 1");
        assert_eq!((body.goal, body.skirted), (None, Skirted::Not));
        // Stopped no nearer than where it last looked (pushed back, say):
        // it does not look again. From nearer, it does.
        for (looked_from, looks) in [(0, false), (u64::MAX, true)] {
            w.bodies[0].at = Pos::new(30, 40).centre();
            w.bodies[0].goal = Some(Goal {
                target: Pos::new(40, 40),
                looked_from,
            });
            events.clear();
            w.step(&rules, &mut events);
            let walked = events.iter().any(|e| matches!(e, Event::BodyWalks { .. }));
            assert_eq!(walked, looks, "looked from {looked_from}");
        }
    }

    /// The blocked signals among `events`: (where, target, reason).
    fn blocks(events: &[Event]) -> Vec<(FinePos, Pos, Blockage)> {
        events
            .iter()
            .filter_map(|e| match *e {
                Event::BodyBlocked {
                    body: BodyId(1),
                    at,
                    target,
                    reason,
                } => Some((at, target, reason)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_body_stopped_for_good_says_once_what_bars_its_way() {
        // A target walled in by water, then by the cliff: the body walks
        // straight to the wall, stops, looks again, finds nothing and
        // stops for good: told once, after its stop, with what it sees.
        for (wall, reason) in [
            (Terrain::Water, Blockage::Water),
            (Terrain::Rock, Blockage::Rock),
        ] {
            let rules = rules_before_d54();
            let mut map = Map::filled(60, 60, Terrain::Grass);
            for i in 35..=45 {
                for p in [(i, 35), (i, 45), (35, i), (45, i)] {
                    map.set(Pos::new(p.0, p.1), wall);
                }
            }
            let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
            w.spawn_body(Pos::new(10, 40));
            let target = Pos::new(40, 40);
            go(&mut w, target);
            let mut events = Vec::new();
            for _ in 0..1000 {
                w.step(&rules, &mut events);
            }
            // At the end of its one skirt along the wall.
            let stop = w.body(BodyId(1)).expect("body 1").at;
            assert_eq!(blocks(&events), vec![(stop, target, reason)], "{wall:?}");
            let stopped = events
                .iter()
                .rposition(|e| matches!(e, Event::BodyStopped { .. }))
                .expect("it stops");
            let blocked = events
                .iter()
                .position(|e| matches!(e, Event::BodyBlocked { .. }))
                .expect("it is blocked");
            assert!(stopped < blocked, "told once it stands, not before");
        }
    }

    #[test]
    fn a_body_with_nothing_ahead_and_no_way_says_it_sees_none() {
        // Stopped no nearer than where it last looked, open grass ahead:
        // it stops for good and sees no way, nothing barring it by name.
        let rules = rules();
        let mut w = open_field();
        let target = Pos::new(7, 0);
        w.bodies[0].goal = Some(Goal {
            target,
            looked_from: 0,
        });
        let mut events = Vec::new();
        w.step(&rules, &mut events);
        assert_eq!(
            blocks(&events),
            vec![(Pos::new(0, 0).centre(), target, Blockage::NoWay)]
        );
        assert_eq!(w.bodies[0].goal, None);
    }

    #[test]
    fn no_blocked_signal_on_arrival_nor_at_a_stop_the_body_goes_on_from() {
        // Arriving on open ground: never blocked.
        let rules = rules();
        let mut w = open_field();
        go(&mut w, Pos::new(7, 7));
        let mut events = Vec::new();
        for _ in 0..500 {
            w.step(&rules, &mut events);
        }
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), Pos::new(7, 7));
        assert_eq!(blocks(&events), vec![]);
        // Stopped by a wall with a way round in sight from there: it
        // stops, looks again, goes round and arrives, never blocked.
        let mut map = Map::filled(140, 140, Terrain::Grass);
        for y in 0..=70 {
            map.set(Pos::new(70, y), Terrain::Water);
        }
        let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(20, 62));
        let target = Pos::new(100, 62);
        go(&mut w, target);
        let mut events = Vec::new();
        for _ in 0..2000 {
            w.step(&rules, &mut events);
        }
        let stops = events
            .iter()
            .filter(|e| matches!(e, Event::BodyStopped { .. }))
            .count();
        assert_eq!(stops, 2, "at the wall, then at the target");
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), target);
        assert_eq!(blocks(&events), vec![]);
    }

    #[test]
    fn a_search_over_its_budget_walks_straight() {
        // The same way round, in sight: found under a generous budget,
        // given up under a tight one, the body walking straight instead.
        let mut rules = rules();
        rules.movement.path_budget_tiles = u32::MAX;
        let (mut w, target) = walled_field(Terrain::Grass);
        assert_eq!(walk_with(&mut w, &rules, target), target);
        rules.movement.path_budget_tiles = 100;
        let (mut w, target) = walled_field(Terrain::Grass);
        assert_eq!(walk_with(&mut w, &rules, target), Pos::new(39, 40));
    }

    /// The bodies setting off among `events`, in the order they did.
    fn walkers(events: &[Event]) -> Vec<BodyId> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::BodyWalks { body, .. } => Some(*body),
                _ => None,
            })
            .collect()
    }

    /// An open field of `side` tiles with `count` bodies on a grid two
    /// tiles apart from (10, 10), a hundred to a row.
    fn crowd(side: u32, count: i32) -> World {
        let mut w = World::empty(
            Calendar::new(10, 1_000_000).unwrap(),
            Map::filled(side, side, Terrain::Grass),
        );
        for i in 0..count {
            w.spawn_body(Pos::new(10 + (i % 100) * 2, 10 + (i / 100) * 2));
        }
        w
    }

    #[test]
    fn a_wave_of_five_thousand_orders_clears_in_a_few_ticks() {
        // 5,000 bodies ordered in one tick, half to a target in sight
        // thirty tiles off, half to one out of sight: under the cap of
        // work, a search refused at once costing next to nothing, every
        // one sets off within two ticks (forty searches a tick took 125).
        // The same twice over, to the event.
        let rules = rules();
        let run = || {
            let mut w = crowd(400, 5000);
            for id in 1..=5000u32 {
                let at = w.body(BodyId(id)).expect("body").pos();
                let target = if id % 2 == 0 {
                    Pos::new(at.x + 30, at.y)
                } else {
                    Pos::new(at.x, at.y + 150)
                };
                w.queue(Intention::move_to(BodyId(id), target));
            }
            let mut ticks = Vec::new();
            for _ in 0..3 {
                let mut events = Vec::new();
                w.step(&rules, &mut events);
                ticks.push(events);
            }
            ticks
        };
        let ticks = run();
        let set_off: Vec<usize> = ticks.iter().map(|t| walkers(t).len()).collect();
        assert_eq!(set_off.iter().sum::<usize>(), 5000, "{set_off:?}");
        assert_eq!(set_off[2], 0, "all set off within two ticks: {set_off:?}");
        assert!(set_off[0] >= 2500, "most in the first: {set_off:?}");
        assert_eq!(run(), ticks);
    }

    #[test]
    fn players_are_served_before_npcs_under_saturation() {
        // A cap of 400 tiles a tick, half for players; each walk here
        // costs some thirty tiles. Forty NPC orders at once: the NPCs
        // take the whole cap while no player asks. Five players order
        // in the second tick, behind the NPCs' backlog: they all set off
        // at once, first, and the NPCs keep their own half.
        let mut rules = rules();
        rules.movement.search_work_per_tick = 400;
        rules.movement.player_share_percent = 50;
        let mut w = crowd(200, 45);
        w.set_piloted((41..=45).map(BodyId));
        let order = |w: &mut World, id: u32| {
            let at = w.body(BodyId(id)).expect("body").pos();
            w.queue(Intention::move_to(BodyId(id), Pos::new(at.x + 30, at.y)));
        };
        for id in 1..=40 {
            order(&mut w, id);
        }
        let mut first = Vec::new();
        w.step(&rules, &mut first);
        let npcs_first = walkers(&first).len();
        assert!(npcs_first > 6, "the players' spare share went to the NPCs");
        for id in 41..=45 {
            order(&mut w, id);
        }
        let mut second = Vec::new();
        w.step(&rules, &mut second);
        let walked = walkers(&second);
        assert_eq!(walked[..5], (41..=45).map(BodyId).collect::<Vec<_>>()[..]);
        let npcs = walked.len() - 5;
        assert!(npcs > 0, "the NPCs keep their share: {walked:?}");
        assert!(
            npcs_first + npcs < 40,
            "a backlog of NPCs still waits: {walked:?}"
        );
    }

    #[test]
    fn a_look_again_waits_its_turn_and_never_starves() {
        // A cap of 100 tiles a tick and a flood of five new orders every
        // tick, each some thirty tiles: the orders alone always fill it.
        // The last body stopped with a goal: its look again joins the
        // lane after the orders of its tick and runs before any order
        // that came later; it never waits behind the bodies listed first.
        let mut rules = rules();
        rules.movement.search_work_per_tick = 100;
        let mut w = crowd(200, 61);
        let looker = BodyId(61);
        let at = w.body(looker).expect("looker").pos();
        let index = w.index_of(looker).expect("looker");
        w.bodies[index].goal = Some(Goal {
            target: Pos::new(at.x + 30, at.y + 30),
            looked_from: u64::MAX,
        });
        let mut served = Vec::new();
        for tick in 0..12u32 {
            for id in tick * 5 + 1..=tick * 5 + 5 {
                let at = w.body(BodyId(id)).expect("body").pos();
                w.queue(Intention::move_to(BodyId(id), Pos::new(at.x + 30, at.y)));
            }
            let mut events = Vec::new();
            w.step(&rules, &mut events);
            served.extend(walkers(&events));
        }
        let turn = served
            .iter()
            .position(|b| *b == looker)
            .expect("the look again ran");
        assert_eq!(
            served[..turn],
            (1..=5).map(BodyId).collect::<Vec<_>>()[..],
            "after the orders of its own tick, before any later one"
        );
    }

    /// Runs body 1 toward `target` until it arrives or says it is blocked,
    /// at most `ticks` ticks; all the events.
    fn walk_until_done(w: &mut World, rules: &Content, target: Pos, ticks: u32) -> Vec<Event> {
        go(w, target);
        let mut events = Vec::new();
        for _ in 0..ticks {
            w.step(rules, &mut events);
            let body = w.body(BodyId(1)).expect("body 1");
            if body.pos() == target && body.route.is_empty() || !blocks(&events).is_empty() {
                break;
            }
        }
        events
    }

    /// Body 1's thoughts among `events`, in order.
    fn thoughts(events: &[Event]) -> Vec<Thought> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::BodyThinks {
                    body: BodyId(1),
                    thought,
                    ..
                } => Some(*thought),
                _ => None,
            })
            .collect()
    }

    /// A lake from the map's west edge to x = 180, from y = 100 to 250,
    /// and a body at (150, 80) sent to (150, 280), behind it, out of
    /// sight; its east end within sight of the bank, its far shore not.
    fn lake_with_one_end_in_sight() -> (World, Pos) {
        let mut map = Map::filled(300, 300, Terrain::Grass);
        for y in 100..=250 {
            for x in 0..=180 {
                map.set(Pos::new(x, y), Terrain::Water);
            }
        }
        let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(150, 80));
        (w, Pos::new(150, 280))
    }

    #[test]
    fn at_an_obstacle_with_no_way_in_sight_the_body_skirts_toward_its_end() {
        // The body walks straight to the shore, sees no way past the lake
        // and walks along it toward the end it sees (to its left, facing
        // the target), some fifty tiles, staying by the water.
        let rules = rules();
        let (mut w, target) = lake_with_one_end_in_sight();
        go(&mut w, target);
        let mut events = Vec::new();
        let mut skirt = None;
        for _ in 0..2000 {
            w.step(&rules, &mut events);
            skirt = events.iter().find_map(|e| match e {
                Event::BodyWalks { from, route, .. } if from.tile().y == 99 => {
                    Some((*from, route.clone()))
                }
                _ => None,
            });
            if skirt.is_some() {
                break;
            }
        }
        let (from, route) = skirt.expect("it skirts from the shore");
        assert_eq!(
            thoughts(&events),
            vec![Thought::Skirting { side: Side::Left }]
        );
        let end = route.last().expect("a walk").tile();
        assert!(end.x > from.tile().x, "toward the lake's east end: {end:?}");
        let along = (end.x - from.tile().x)
            .abs()
            .max((end.y - from.tile().y).abs());
        assert!(
            (30..=50).contains(&along),
            "about fifty tiles along: {end:?}"
        );
        for p in &route {
            let t = p.tile();
            let by_water = (-3..=3).any(|dy| {
                (-3..=3).any(|dx| w.map().get(Pos::new(t.x + dx, t.y + dy)) == Some(Terrain::Water))
            });
            assert!(by_water, "{t:?} stays by the water");
        }
    }

    #[test]
    fn with_one_skirt_for_an_order_the_body_stops_after_it_and_says_it() {
        // The same lake, under the rule before D54: from the end of its
        // skirt the far shore is still out of sight. It looks once more,
        // sees no way, stops for good and says so: no second skirt, no
        // wandering.
        let rules = rules_before_d54();
        let (mut w, target) = lake_with_one_end_in_sight();
        go(&mut w, target);
        let mut events = Vec::new();
        for _ in 0..5000 {
            w.step(&rules, &mut events);
        }
        assert_eq!(blocks(&events).len(), 1, "stops once, for good");
        assert_eq!(
            thoughts(&events),
            vec![Thought::Skirting { side: Side::Left }, Thought::NoWay]
        );
        let walks = events
            .iter()
            .filter(|e| matches!(e, Event::BodyWalks { .. }))
            .count();
        assert_eq!(walks, 2, "to the shore, then along it once");
        let body = w.body(BodyId(1)).expect("body 1");
        assert_eq!((body.goal, body.skirted), (None, Skirted::Not));
        let blocked = events
            .iter()
            .position(|e| matches!(e, Event::BodyBlocked { .. }))
            .expect("blocked");
        assert!(
            matches!(
                events[blocked + 1],
                Event::BodyThinks {
                    thought: Thought::NoWay,
                    ..
                }
            ),
            "it thinks it right after"
        );
    }

    #[test]
    fn after_its_skirt_the_body_goes_on_and_skirts_again_until_it_sees_a_way() {
        // The same lake, under D54: from the end of its skirt the far
        // shore is out of sight, so instead of stopping it goes straight
        // on down the lake's east shore, skirts the shore again where it
        // turns, and so on till it sees a way and arrives: never blocked,
        // within the legs the content allows.
        let rules = rules();
        let (mut w, target) = lake_with_one_end_in_sight();
        go(&mut w, target);
        let mut events = Vec::new();
        for _ in 0..30_000 {
            w.step(&rules, &mut events);
            if w.body(BodyId(1)).expect("body 1").pos() == target {
                break;
            }
        }
        assert_eq!(blocks(&events), vec![], "never blocked");
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), target);
        let thoughts = thoughts(&events);
        assert_eq!(thoughts[0], Thought::Skirting { side: Side::Left });
        assert_eq!(thoughts.last(), Some(&Thought::WaySeen), "{thoughts:?}");
        assert!(!thoughts.contains(&Thought::NoWay), "{thoughts:?}");
        let legs = thoughts
            .iter()
            .filter(|t| matches!(t, Thought::Skirting { .. }))
            .count();
        let cap = usize::try_from(rules.movement.skirts_per_order).expect("small");
        assert!((2..=cap).contains(&legs), "{legs} legs along the shore");
        let body = w.body(BodyId(1)).expect("body 1");
        assert!(body.went.is_empty() && body.skirted == Skirted::Not);
    }

    #[test]
    fn with_its_target_shut_in_the_body_stops_after_the_legs_the_content_allows() {
        // A ring of water round the target: no leg finds a way, and after
        // the legs the content allows (or sooner, were a leg to end where
        // one began or ended) the body stops once and says it sees no
        // way; under the rule before D54 it stopped after the first.
        for (rules, most) in [(rules(), 6), (rules_before_d54(), 1)] {
            let mut map = Map::filled(120, 120, Terrain::Grass);
            for i in 55..=65 {
                for p in [(i, 55), (i, 65), (55, i), (65, i)] {
                    map.set(Pos::new(p.0, p.1), Terrain::Water);
                }
            }
            let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
            w.spawn_body(Pos::new(20, 60));
            let target = Pos::new(60, 60);
            go(&mut w, target);
            let mut events = Vec::new();
            for _ in 0..20_000 {
                w.step(&rules, &mut events);
            }
            assert_eq!(blocks(&events).len(), 1, "stops once, for good");
            let thoughts = thoughts(&events);
            assert_eq!(thoughts.last(), Some(&Thought::NoWay), "{thoughts:?}");
            let legs = thoughts
                .iter()
                .filter(|t| matches!(t, Thought::Skirting { .. }))
                .count();
            assert!((1..=most).contains(&legs), "{legs} legs, at most {most}");
            assert_eq!(usize::try_from(rules.movement.skirts_per_order), Ok(most));
            let body = w.body(BodyId(1)).expect("body 1");
            assert!(body.went.is_empty() && body.skirted == Skirted::Not);
        }
    }

    #[test]
    fn from_the_end_of_its_skirt_the_body_takes_a_ford_it_sees() {
        // A river across the whole map, its ford 70 tiles east of where
        // the body meets it: out of sight from there. The target lies a
        // little east, across, out of sight. The body skirts east (the
        // bank toward the target), sees the ford from the end of its skirt,
        // crosses and arrives; it thinks "skirting", then "a way seen",
        // and nothing more.
        let rules = rules();
        let mut map = Map::filled(400, 300, Terrain::Grass);
        for y in 100..=104 {
            for x in 0..400 {
                map.set(Pos::new(x, y), Terrain::Water);
            }
            for x in 268..=272 {
                map.set(Pos::new(x, y), Terrain::Ford);
            }
        }
        let mut w = World::empty(Calendar::new(10, 1_000_000).unwrap(), map);
        w.spawn_body(Pos::new(200, 90));
        let target = Pos::new(230, 200);
        go(&mut w, target);
        let mut events = Vec::new();
        for _ in 0..10_000 {
            w.step(&rules, &mut events);
            if w.body(BodyId(1)).expect("body 1").pos() == target && blocks(&events).is_empty() {
                break;
            }
        }
        assert_eq!(blocks(&events), vec![], "never blocked");
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), target);
        assert_eq!(
            thoughts(&events),
            vec![Thought::Skirting { side: Side::Left }, Thought::WaySeen]
        );
    }

    #[test]
    fn thoughts_come_in_the_order_of_the_decisions() {
        // Each thought follows the walk it decides, at the place it is
        // about: skirting at the end of the skirt, the stop where it
        // stands (under the rule before D54, which stops after one skirt).
        let rules = rules_before_d54();
        let (mut w, target) = lake_with_one_end_in_sight();
        go(&mut w, target);
        let mut events = Vec::new();
        for _ in 0..5000 {
            w.step(&rules, &mut events);
        }
        let mut last_walk_end = None;
        let mut seen = Vec::new();
        for e in &events {
            match e {
                Event::BodyWalks { route, .. } => last_walk_end = route.last().copied(),
                Event::BodyThinks { thought, at, .. } => {
                    match thought {
                        Thought::Skirting { .. } => assert_eq!(Some(*at), last_walk_end),
                        _ => assert_eq!(*at, w.body(BodyId(1)).expect("body 1").at),
                    }
                    seen.push(*thought);
                }
                _ => {}
            }
        }
        assert_eq!(seen.len(), 2);
    }

    #[test]
    fn a_new_world_has_rock_under_its_ground_and_an_old_one_none() {
        let content = Content::sample();
        let new = World::with_valley(Calendar::default(), &content, 256);
        assert_eq!(new.map().generator(), map::GENERATOR);
        let chunk = ChunkPos::new(3, 4);
        let rocks = new.rocks_in(chunk).expect("version 2 has rocks");
        assert_eq!(rocks.len(), 32 * 32);
        assert_eq!(
            *rocks,
            *content.geology.rocks_in(VALLEY_SEED, chunk, (0, 0))
        );
        assert!(new.rocks_in(ChunkPos::new(8, 0)).is_none(), "off the map");
        let old = World::on_valley(
            Calendar::default(),
            &content,
            Map::valley_by(map::FIRST_GENERATOR, 256, 256, VALLEY_SEED),
        );
        assert!(old.rocks_in(chunk).is_none(), "version 1 has none");
        // The rest of the ground is the same in both.
        for c in [chunk, ChunkPos::new(0, 0), ChunkPos::new(7, 7)] {
            assert_eq!(old.map().chunk(c), new.map().chunk(c));
            assert_eq!(*old.trees_in(c), *new.trees_in(c));
            assert_eq!(old.items_in(c), new.items_in(c));
        }
    }

    #[test]
    fn the_ground_drops_natural_items_by_the_spawn_rules() {
        let content = Content::sample();
        let a = World::with_valley(Calendar::default(), &content, 768);
        // None stored: the ground makes them per chunk.
        assert_eq!(a.items().count(), 0);
        assert!(a.has_natural_items());
        let chunks = || (0..24).flat_map(|y| (0..24).map(move |x| ChunkPos::new(x, y)));
        let all: Vec<Item> = chunks().flat_map(|c| a.items_in(c)).collect();
        let b = World::with_valley(Calendar::default(), &content, 768);
        assert_eq!(
            all,
            chunks().flat_map(|c| b.items_in(c)).collect::<Vec<_>>()
        );
        // Every item obeys a rule: on its terrain, near what it must be.
        for item in &all {
            let pos = item.pos().unwrap();
            let rule = content
                .spawns
                .iter()
                .find(|s| s.material == item.material())
                .expect("a rule for each material laid down");
            assert_eq!(a.map().get(pos), Some(rule.terrain), "{item:?}");
            if let Some(near) = rule.near {
                let r = i32::try_from(near.within).unwrap();
                assert!(
                    (-r..=r).any(|dy| (-r..=r)
                        .any(|dx| a.map().get(Pos::new(pos.x + dx, pos.y + dy))
                            == Some(near.terrain))),
                    "{item:?} is far from its {:?}",
                    near.terrain
                );
            }
        }
        // Densities land near their rule, over tens of thousands of tiles.
        let forest = a
            .map()
            .tiles()
            .iter()
            .filter(|t| **t == Terrain::Forest)
            .count();
        let branches = all.iter().filter(|i| i.material() == "branch").count();
        let per_thousand = branches * 1000 / forest;
        assert!(
            (45..=75).contains(&per_thousand),
            "{per_thousand}‰ branches"
        );
        assert_eq!(a.items_in(ChunkPos::new(-1, -1)), [] as [Item; 0]);
    }

    /// The repository's content, its dead wood by habitat (block 2, lot
    /// B1, a quarter of it since lot L3: 1 t/ha in a wood's heart, 0.75
    /// at its edge, 0.5 under a meadow tree's crown), a piece taken back after `back` thousandths of a
    /// cycle.
    fn wood_content(back: u32) -> Content {
        let mut content = crate::crops::tests::content();
        let wood = content
            .spawns
            .iter_mut()
            .find(|s| s.material == "branch")
            .expect("the dead wood");
        assert!(wood.by_habitat.is_some(), "by habitat");
        wood.back_permille_per_cycle = back;
        content
    }

    #[test]
    fn the_dead_wood_lies_by_habitat_and_none_in_the_open_meadow() {
        // Block 2, lot B1, a quarter of it since lot L3: 1 t/ha in the
        // heart of a wood, 0.75 at its edge, 0.5 under a meadow tree's
        // crown, none in the open meadow; pieces of 1.5 kg, so 67, 50 and
        // 33 a thousand tiles.
        let content = wood_content(200);
        let w = World::with_valley(Calendar::default(), &content, 768);
        let mut tiles: BTreeMap<(woods::Habitat, bool), (u64, u64)> = BTreeMap::new();
        for cy in 0..24 {
            for cx in 0..24 {
                let chunk = ChunkPos::new(cx, cy);
                let crowns = w.crowns(chunk);
                let wood: BTreeSet<Pos> = w
                    .items_in(chunk)
                    .iter()
                    .filter(|i| i.material() == "branch")
                    .filter_map(Item::pos)
                    .collect();
                let o = chunk.origin();
                for dy in 0..32 {
                    for dx in 0..32 {
                        let p = Pos::new(o.x + dx, o.y + dy);
                        if !matches!(w.map().get(p), Some(Terrain::Grass | Terrain::Forest)) {
                            continue;
                        }
                        let at = tiles
                            .entry((w.map().habitat(p), crowns.holds(p)))
                            .or_default();
                        at.0 += 1;
                        at.1 += u64::from(wood.contains(&p));
                    }
                }
            }
        }
        let rate = |h, under| {
            let (n, wood) = tiles.get(&(h, under)).copied().unwrap_or_default();
            assert!(n > 2000, "{h:?} {under}: {n} tiles");
            wood * 1000 / n
        };
        let heart = rate(woods::Habitat::Heart, false);
        assert!((55..=80).contains(&heart), "heart {heart}‰");
        let edge = rate(woods::Habitat::Edge, false);
        assert!((40..=60).contains(&edge), "edge {edge}‰");
        assert_eq!(rate(woods::Habitat::Meadow, false), 0, "the open meadow");
        let lone = rate(woods::Habitat::Meadow, true);
        assert!((25..=42).contains(&lone), "under a meadow tree {lone}‰");
    }

    #[test]
    fn a_piece_taken_comes_back_by_its_draw_once_it_is_gone() {
        // Block 2, lot B1: the mark keeps the journée it was taken; while
        // the piece taken is in the world it never comes back; once gone,
        // it comes back by the draw (here a cycle on average), told, and
        // the mark is forgotten.
        let content = wood_content(1000);
        let calendar = Calendar::new(1, 24).unwrap();
        let mut w = World::with_valley(calendar, &content, 768);
        let id = (0..24)
            .flat_map(|y| (0..24).map(move |x| ChunkPos::new(x, y)))
            .flat_map(|c| w.items_in(c))
            .find(|i| i.material() == "branch")
            .expect("dead wood")
            .id;
        let chunk = items::chunk_of(id);
        w.advance(24 * 3, &content, &mut Vec::new());
        w.materialise(id);
        assert!(w.is_taken(id) && w.item(id).is_some());
        let taken_on = w.day_now();
        assert_eq!(
            w.changes_in(chunk).unwrap().taken.get(&items::slot_of(id)),
            Some(&taken_on),
            "the mark keeps its journée"
        );
        // Kept as long as the piece is in the world: four cycles.
        w.advance(24 * 64 * 4, &content, &mut Vec::new());
        assert!(w.is_taken(id), "never back while the piece is about");
        // Gone (burnt, say): back within a few cycles, told.
        w.remove_item(id);
        let version = w.chunk_version(chunk);
        let mut days = 0;
        let back = loop {
            let mut events = Vec::new();
            w.advance(24, &content, &mut events);
            days += 1;
            if let Some(e) = events
                .iter()
                .find(|e| matches!(e, Event::CameBack { item, .. } if *item == id))
            {
                break e.clone();
            }
            assert!(days < 64 * 8, "back within eight cycles");
        };
        assert!(!w.is_taken(id), "the mark is forgotten");
        assert!(w.chunk_version(chunk) > version, "its chunk changed");
        assert!(
            w.items_in(chunk).iter().any(|i| i.id == id),
            "it lies there again"
        );
        assert!(
            matches!(back, Event::CameBack { material, mass_g: 1500, .. } if material == "branch")
        );
    }

    #[test]
    fn a_forgotten_branch_goes_back_into_the_ground_one_at_a_camp_or_remembered_stays() {
        // Block 2, lot B1: a branch laid that no mind remembers, out of
        // every camp, goes back into the ground at dawn; one within the
        // camp's reach of a living campement's fire, or one remembered,
        // stays. A world no brain told keeps them all.
        let content = wood_content(200);
        let calendar = Calendar::new(1, 24).unwrap();
        let mut w = World::with_valley(calendar, &content, 768);
        let open = |w: &World, from: Pos| {
            (0..400)
                .map(|d| Pos::new(from.x + d, from.y))
                .find(|&p| w.map().is_passable(p))
                .unwrap()
        };
        let fire = open(&w, Pos::new(300, 300));
        let body = w.spawn_body(fire);
        w.set_camps([(body, 0, fire)]);
        let at_camp = w.spawn_item("branch", 1500, Pos::new(fire.x + 3, fire.y));
        let away = w.spawn_item("branch", 1500, open(&w, Pos::new(300, 500)));
        let kept = w.spawn_item("branch", 750, open(&w, Pos::new(300, 520)));
        let flint = w.spawn_item("flint", 400, open(&w, Pos::new(300, 540)));
        // Untold: nothing goes.
        w.advance(24, &content, &mut Vec::new());
        assert!(
            [at_camp, away, kept, flint]
                .iter()
                .all(|&i| w.item(i).is_some())
        );
        w.set_remembered([kept].into());
        let mut events = Vec::new();
        w.advance(24, &content, &mut events);
        assert!(w.item(away).is_none(), "forgotten, out of every camp");
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::ItemRemoved { item, by: None, .. } if *item == away))
        );
        assert!(w.item(at_camp).is_some(), "at the camp");
        assert!(w.item(kept).is_some(), "remembered");
        assert!(
            w.item(flint).is_some(),
            "a flint never comes back, nor goes"
        );
        // Forgotten in its turn, it goes too.
        w.set_remembered(BTreeSet::new());
        w.advance(24, &content, &mut Vec::new());
        assert!(w.item(kept).is_none() && w.item(at_camp).is_some());
        // One of the ground's own touched where it lay: the ground's own
        // again, its mark forgotten, lying there still.
        let natural = (0..24)
            .flat_map(|y| (0..24).map(move |x| ChunkPos::new(x, y)))
            .flat_map(|c| w.items_in(c))
            .find(|i| i.material() == "branch" && items::is_natural(i.id))
            .unwrap();
        w.materialise(natural.id);
        assert!(w.is_taken(natural.id) && w.item(natural.id).is_some());
        let mut events = Vec::new();
        w.advance(24, &content, &mut events);
        assert!(!w.is_taken(natural.id) && w.item(natural.id).is_none());
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::CameBack { item, .. } if *item == natural.id))
        );
        let chunk = items::chunk_of(natural.id);
        assert!(
            w.items_in(chunk).contains(&natural),
            "where it lay, as it lay"
        );
    }

    /// What a body is told when it tries an act on `item`.
    fn probe(w: &mut World, content: &Content, body: BodyId, intention: Intention) -> Refusal {
        let mut events = Vec::new();
        w.queue(intention);
        w.step(content, &mut events);
        events
            .iter()
            .find_map(|e| match e {
                Event::ActRefused {
                    body: b, reason, ..
                } if *b == body => Some(*reason),
                _ => None,
            })
            .unwrap_or_else(|| panic!("not refused: {events:?}"))
    }

    /// A natural item lying between `min` and `max` tiles of `from`.
    fn natural_item_from(w: &World, from: Pos, min: i64, max: i64) -> Item {
        (0..24)
            .flat_map(|y| (0..24).map(move |x| ChunkPos::new(x, y)))
            .flat_map(|c| w.items_in(c))
            .find(|i| {
                let p = i.pos().unwrap();
                let (dx, dy) = (i64::from(p.x - from.x), i64::from(p.y - from.y));
                let d2 = dx * dx + dy * dy;
                d2 >= min * min && d2 <= max * max && w.map().is_passable(p)
            })
            .expect("a natural item at that distance")
    }

    #[test]
    fn an_act_on_an_item_past_the_eyes_is_refused_unknown_and_makes_nothing() {
        // The security audit of 20 November 2026, F2 and M1: past the
        // eyes, a refusal is the same whether the item lies there, is
        // carried by someone, or does not exist, and a probe writes
        // nothing into the world.
        let content = Content::sample();
        let mut w = World::with_valley(Calendar::new(10, 100_000).unwrap(), &content, 768);
        let body = w.spawn_at_camp().expect("grass by the camp");
        let here = w.body(body).unwrap().pos();
        let far = natural_item_from(&w, here, i64::from(EYES_RANGE_M) + 40, 600);
        let there = far.pos().unwrap();
        assert!(!within_eyes(here, there));
        // A slot of the same chunk that holds nothing: a rule no content has.
        let empty = items::natural_in_slot(there.chunk(), items::slot_of(far.id()) | 63).unwrap();
        assert!(
            items::natural_item(
                w.map(),
                &content.spawns,
                (w.seed(), &items::Crowns::none()),
                empty
            )
            .is_none()
        );

        for item in [far.id(), empty] {
            for intention in [
                Intention::PickUp { body, item },
                Intention::Eat { body, item },
                Intention::Hold { body, item },
                Intention::Stow { body, item },
                Intention::Drop { body, item },
            ] {
                assert_eq!(probe(&mut w, &content, body, intention), Refusal::Unknown);
            }
        }
        // Nothing made, nothing marked, no chunk changed.
        assert!(w.item(far.id()).is_none());
        assert!(!w.is_taken(far.id()));
        assert_eq!(w.chunk_version(there.chunk()), 0);
        assert_eq!(w.chunk_changes().count(), 0);
        assert_eq!(w.items().count(), 0);

        // A stored item lying there, and one a body there carries: the same.
        let dropped = w.spawn_item("flint", 100, there);
        let other = w.spawn_body(there);
        let mut events = Vec::new();
        w.queue(Intention::PickUp {
            body: other,
            item: far.id(),
        });
        w.step(&content, &mut events);
        assert!(w.body(other).unwrap().has(far.id()));
        for item in [dropped, far.id()] {
            for intention in [
                Intention::PickUp { body, item },
                Intention::Hold { body, item },
                Intention::Drop { body, item },
            ] {
                assert_eq!(probe(&mut w, &content, body, intention), Refusal::Unknown);
            }
        }
    }

    #[test]
    fn within_the_eyes_an_act_is_refused_for_its_true_reason() {
        let content = Content::sample();
        let mut w = World::with_valley(Calendar::new(10, 100_000).unwrap(), &content, 768);
        let body = w.spawn_at_camp().expect("grass by the camp");
        let here = w.body(body).unwrap().pos();
        let near = natural_item_from(&w, here, 4, i64::from(EYES_RANGE_M) - 20);
        let there = near.pos().unwrap();
        assert!(within_eyes(here, there));
        // Lying within the eyes but not within reach: out of reach, and
        // still not made.
        assert_eq!(
            probe(
                &mut w,
                &content,
                body,
                Intention::PickUp {
                    body,
                    item: near.id()
                }
            ),
            Refusal::OutOfReach
        );
        assert!(w.item(near.id()).is_none(), "judged from its id alone");
        // A slot there that holds nothing: the same as one that does.
        let empty = items::natural_in_slot(there.chunk(), items::slot_of(near.id()) | 63).unwrap();
        assert_eq!(
            probe(
                &mut w,
                &content,
                body,
                Intention::PickUp { body, item: empty }
            ),
            Refusal::OutOfReach
        );
        // Carried by a body within the eyes: not carried.
        let other = w.spawn_body(there);
        let mut events = Vec::new();
        w.queue(Intention::PickUp {
            body: other,
            item: near.id(),
        });
        w.step(&content, &mut events);
        assert!(w.body(other).unwrap().has(near.id()));
        assert_eq!(
            probe(
                &mut w,
                &content,
                body,
                Intention::Hold {
                    body,
                    item: near.id()
                }
            ),
            Refusal::NotCarried
        );
        // An id that names nothing at all: unknown, wherever one stands.
        assert_eq!(
            probe(
                &mut w,
                &content,
                body,
                Intention::PickUp {
                    body,
                    item: ItemId(999)
                }
            ),
            Refusal::Unknown
        );
    }

    #[test]
    fn a_natural_item_taken_is_stored_and_never_comes_back() {
        let content = Content::sample();
        let mut w = World::with_valley(Calendar::new(10, 100_000).unwrap(), &content, 768);
        // A natural item, and a body set beside it.
        let item = (0..24)
            .flat_map(|y| (0..24).map(move |x| ChunkPos::new(x, y)))
            .flat_map(|c| w.items_in(c))
            .find(|i| {
                let p = i.pos().unwrap();
                w.map().is_passable(p)
            })
            .expect("a natural item on walkable ground");
        let at = item.pos().unwrap();
        assert!(items::is_natural(item.id()));
        let body = w.spawn_body(at);
        w.queue(Intention::PickUp {
            body,
            item: item.id(),
        });
        let mut events = Vec::new();
        w.step(&content, &mut events);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::ItemRemoved { item: i, .. } if *i == item.id())),
            "{events:?}"
        );
        // Carried now, stored, and gone from its chunk for good.
        assert!(w.body(body).unwrap().has(item.id()));
        assert!(w.item(item.id()).is_some());
        assert!(w.is_taken(item.id()));
        assert_eq!(w.taken().collect::<Vec<_>>(), [item.id()]);
        assert_eq!(w.chunk_version(at.chunk()), 2, "taken, then lifted");
        assert!(w.items_in(at.chunk()).iter().all(|i| i.id() != item.id()));
        // Through a save and a load: the same.
        // (The snapshot holds no changes: the storage keeps them beside.)
        let mut back: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        assert_eq!(back.chunk_changes().count(), 0);
        for (chunk, changes) in w.chunk_changes() {
            back.restore_changes(chunk, changes.clone());
        }
        back.take_content(&content);
        assert_eq!(back.chunk_version(at.chunk()), 2);
        assert!(
            back.items_in(at.chunk())
                .iter()
                .all(|i| i.id() != item.id())
        );
        assert!(back.item(item.id()).is_some());
    }

    fn fed_world() -> World {
        let mut w = World::empty(
            Calendar::new(10, 100).unwrap(), // 1000 ticks per day
            Map::filled(4, 4, Terrain::Grass),
        );
        w.spawn_body(Pos::new(1, 1));
        w
    }

    fn condition(w: &World) -> &Condition {
        w.body(BodyId(1)).unwrap().condition()
    }

    #[test]
    fn needs_rise_with_time_at_the_content_rates() {
        let mut w = fed_world();
        let mut events = Vec::new();
        // Half a day awake: hunger 16, thirst 50, fatigue 60; by day cold
        // stays 0.
        w.advance(500, &rules(), &mut events);
        assert_eq!(condition(&w).summary(), (100, 16, 50, 0, 60, false));
        assert!(
            events.iter().any(|e| matches!(
                e,
                Event::ConditionChanged {
                    body: BodyId(1),
                    ..
                }
            )),
            "clients are told"
        );
    }

    #[test]
    fn night_brings_cold_and_dawn_relieves_it() {
        let mut w = fed_world();
        let mut events = Vec::new();
        w.advance(580, &without_thirst(), &mut events); // dusk at 58 %
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::NightFell { day: 1 }))
        );
        assert!(w.is_night(&without_thirst()));
        w.advance(419, &without_thirst(), &mut events); // the rest of the night: 42 % of a day
        assert_eq!(condition(&w).cold.points(), 100, "{:?}", condition(&w));
        w.step(&without_thirst(), &mut events);
        assert!(!w.is_night(&without_thirst()), "dawn");
        w.advance(200, &without_thirst(), &mut events);
        assert_eq!(condition(&w).cold.points(), 0, "daylight undoes it");
    }

    /// The sample rules under the law of sleep, hunger and thirst still,
    /// and a world of a body at rest on grass, a day of 2,400 ticks (100
    /// an hour of the body's clock), at dawn.
    fn under_the_law_of_sleep() -> (World, Content) {
        let mut rules = rules();
        rules.needs.sleep = Some(content::Sleep::placeholders());
        rules.needs.hunger_per_day = 0;
        rules.needs.thirst_per_day = 0;
        // Warm nights: the cold's part in the law is tested on its own.
        rules.needs.cold_per_day_at_night = 0;
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(4, 4, Terrain::Grass),
        );
        w.spawn_body(Pos::new(1, 1));
        (w, rules)
    }

    /// The body clock's hours (from dawn at 6) at which body 1 fell asleep
    /// and woke over `hours` of its clock.
    fn sleeps_over(w: &mut World, rules: &Content, hours: u64) -> Vec<(bool, u64)> {
        let mut events = Vec::new();
        let mut was = condition(w).asleep;
        let mut turns = Vec::new();
        for _ in 0..hours * 100 {
            w.step(rules, &mut events);
            events.clear();
            if condition(w).asleep != was {
                was = !was;
                let law = rules.needs.sleep.as_ref().expect("the law of sleep");
                let dusk = 24 * u64::from(rules.needs.night_from_percent.get(w.time().season));
                turns.push((was, law.hour_milli(w.time().tick_of_day, 2400, dusk) / 100));
            }
        }
        turns
    }

    #[test]
    fn the_dark_shortens_sight_and_slows_the_picking() {
        // 1 December 2026: by day a body sees as far as its terrain lets
        // it; on a moonless night some twenty metres in the open, a tile
        // under the trees; fruit is groped for.
        let mut rules = rules();
        rules.movement.light = Some(content::Light::placeholders());
        let mut map = Map::filled(8, 8, Terrain::Grass);
        map.set(Pos::new(6, 6), Terrain::Forest);
        let mut w = World::empty(Calendar::new(1, 2400).unwrap(), map);
        let mut events = Vec::new();
        w.advance(800, &rules, &mut events);
        let (open, wood) = (Pos::new(1, 1), Pos::new(6, 6));
        assert_eq!(w.sight_tiles_at(open, &rules), 60);
        assert_eq!(w.picking_permille(open, &rules), 1000);
        let dusk = 24 * u64::from(rules.needs.night_from_percent.get(w.time().season));
        w.advance(dusk + (2400 - dusk) / 2 - 800, &rules, &mut events);
        assert!(w.is_night(&rules));
        let night = w.sight_tiles_at(open, &rules);
        assert!((10..=30).contains(&night), "{night}");
        assert_eq!(w.seen_tiles(wood, &rules), 0);
        // Seen nothing under the trees, the next tile is still felt (B3).
        assert_eq!(w.sight_tiles_at(wood, &rules), 1);
        assert!(w.picking_permille(open, &rules) < 1000);
        assert_eq!(w.picking_permille(wood, &rules), 0);
    }

    #[test]
    fn in_the_dark_a_body_walks_slower_by_what_it_sees() {
        // 3 December 2026 (P3 of the paths study): seeing the ground ahead
        // 10 m or more, a body walks at its whole pace; seeing nothing,
        // under the trees on a moonless night, at half of it, and the walk
        // takes that much longer.
        let mut rules = rules();
        rules.movement.light = Some(content::Light::placeholders());
        let land = || {
            let mut map = Map::filled(40, 8, Terrain::Forest);
            map.set(Pos::new(0, 1), Terrain::Grass);
            map
        };
        let mut w = World::empty(Calendar::new(1, 2400).unwrap(), land());
        let mut events = Vec::new();
        w.advance(800, &rules, &mut events);
        let (open, wood) = (Pos::new(0, 1), Pos::new(10, 1));
        assert_eq!(w.dark_pace_permille(open, &rules), 1000);
        assert_eq!(w.dark_pace_permille(wood, &rules), 1000);
        let dusk = 24 * u64::from(rules.needs.night_from_percent.get(w.time().season));
        w.advance(dusk + (2400 - dusk) / 2 - 800, &rules, &mut events);
        assert!(w.is_night(&rules));
        assert_eq!(w.dark_pace_permille(open, &rules), 1000, "the open sky");
        assert_eq!(w.dark_pace_permille(wood, &rules), 500, "under the trees");
        // The same walk under the trees, by night, takes twice the ticks.
        let id = w.spawn_body(Pos::new(2, 1));
        w.queue(Intention::move_to(id, Pos::new(30, 1)));
        w.step(&rules, &mut events);
        let from = w.body(id).unwrap().at;
        w.step(&rules, &mut events);
        let night_step = w.body(id).unwrap().at.distance_to(from);
        let mut day = World::empty(Calendar::new(1, 2400).unwrap(), land());
        day.advance(800, &rules, &mut events);
        let id = day.spawn_body(Pos::new(2, 1));
        day.queue(Intention::move_to(id, Pos::new(30, 1)));
        day.step(&rules, &mut events);
        let from = day.body(id).unwrap().at;
        day.step(&rules, &mut events);
        let day_step = day.body(id).unwrap().at.distance_to(from);
        assert!(
            (night_step * 2.0 - day_step).abs() < day_step * 0.05,
            "{night_step} {day_step}"
        );
    }

    #[test]
    fn the_body_clock_is_set_at_dawn_and_at_dusk() {
        // Amended 1 December 2026: the evening's light sets the clock as
        // the morning's does; its day spans the light, its night the dark.
        let law = content::Sleep::placeholders();
        let at = |tick| law.hour_milli(tick, 2400, 1680);
        assert_eq!(at(0), 6_000);
        assert_eq!(at(840), 12_000);
        assert_eq!(at(1680), 18_000);
        assert_eq!(at(2040), 0);
        assert_eq!(at(2399), 5_983);
        // A longer night, a longer body's night: midnight comes as late
        // after dusk as the dark is long.
        let winter = |tick| law.hour_milli(tick, 2400, 1488);
        assert_eq!(winter(1488), 18_000);
        assert_eq!(winter(1944), 0);
    }

    #[test]
    fn one_law_of_sleep_lays_a_body_down_at_night_and_wakes_it_at_dawn() {
        // D34, amended 1 December 2026: the pressure, rising awake from
        // dawn, meets the body clock's threshold late in the evening; it
        // falls asleep with no order and no hour written, and wakes when
        // the pressure has fallen to the lower threshold, near dawn. No
        // sleep by day after a night's sleep.
        let (mut w, rules) = under_the_law_of_sleep();
        // Lying down (amended 3 December 2026): standing, it is not
        // overcome at its threshold.
        w.bodies[0].lying = true;
        let turns = sleeps_over(&mut w, &rules, 50);
        assert_eq!(turns.len(), 4, "{turns:?}");
        for (i, &(asleep, tenth)) in turns.iter().enumerate() {
            assert_eq!(asleep, i % 2 == 0, "{turns:?}");
            if asleep {
                assert!(
                    (220..=232).contains(&tenth),
                    "asleep at {tenth} tenths: {turns:?}"
                );
            } else {
                assert!(
                    (58..=66).contains(&tenth),
                    "awake at {tenth} tenths: {turns:?}"
                );
            }
        }
    }

    #[test]
    fn the_same_law_lays_down_by_day_a_body_that_did_not_sleep() {
        // A body awake all night at rest at 2 p.m. of its clock: the same
        // law lays it down, by day, and wakes it when its pressure has
        // fallen; a body that slept stays awake at the same hour. No nap is
        // written: it comes, or not, of the pressure.
        let (mut w, rules) = under_the_law_of_sleep();
        let mut events = Vec::new();
        w.advance(800 - 1, &rules, &mut events); // 14 h of its clock
        assert!(!condition(&w).asleep);
        w.bodies[0].condition.fatigue = Gauge::at(80);
        w.bodies[0].lying = true;
        let turns = sleeps_over(&mut w, &rules, 8);
        assert_eq!(turns.first().map(|t| t.0), Some(true), "{turns:?}");
        let woke = turns.get(1).map_or(0, |t| t.1);
        assert!(
            (170..=200).contains(&woke),
            "a long sleep by day: {turns:?}"
        );
        // Rested, at the same hour: awake.
        let (mut w, rules) = under_the_law_of_sleep();
        w.bodies[0].lying = true;
        w.advance(800, &rules, &mut events);
        assert_eq!(sleeps_over(&mut w, &rules, 4), Vec::new());
    }

    #[test]
    fn a_body_does_not_lie_where_another_lies_and_lying_down_by_a_sleeper_may_wake_it() {
        // D70: the place a body takes, a law of the world; a sleeper by
        // one who lies down may wake (here, surely, at one tile).
        let (mut w, mut rules) = under_the_law_of_sleep();
        rules.needs.place = Some(content::Place {
            wake_permille_by_tiles: vec![(1, 1000)],
            sick_window_nights: 4,
            ..content::Place::placeholders()
        });
        let a = w.bodies[0].id;
        let b = w.spawn_body(Pos::new(1, 1));
        let c = w.spawn_body(Pos::new(2, 1));
        let far = w.spawn_body(Pos::new(3, 3));
        let mut events = Vec::new();
        w.queue(Intention::Sleep { body: a });
        w.step(&rules, &mut events);
        assert!(w.body(a).unwrap().is_lying());
        w.bodies[0].condition.fatigue = Gauge::at(90);
        w.bodies[0].condition.asleep = true;
        events.clear();
        w.queue(Intention::Sleep { body: b });
        w.step(&rules, &mut events);
        assert!(!w.body(b).unwrap().is_lying(), "its tile is taken");
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::PlaceTaken { body, .. } if *body == b))
        );
        assert!(condition(&w).asleep, "a refused body stirs nobody");
        events.clear();
        w.queue(Intention::Sleep { body: c });
        w.queue(Intention::Sleep { body: far });
        w.step(&rules, &mut events);
        assert!(w.body(c).unwrap().is_lying());
        let woken: Vec<(BodyId, BodyId, u32)> = events
            .iter()
            .filter_map(|e| match e {
                Event::WokenBy { body, by, tiles } => Some((*body, *by, *tiles)),
                _ => None,
            })
            .collect();
        assert_eq!(woken, vec![(a, c, 1)], "two tiles away, none");
        // Its pressure high, it fell asleep again in the same tick: a
        // waking costs what the law of sleep says (D34, D61).
    }

    #[test]
    fn a_body_stepping_within_reach_of_a_sleeper_may_wake_it_as_one_lying_down_there() {
        // D70, amended 30 December 2026: a step is a movement as lying
        // down and getting up are. A sleeper within the table's reach of
        // either end of a step may wake, by the same table (here, surely);
        // a step wholly out of reach wakes nobody.
        let mut rules = rules();
        rules.needs.sleep = Some(content::Sleep::placeholders());
        rules.needs.hunger_per_day = 0;
        rules.needs.thirst_per_day = 0;
        rules.needs.cold_per_day_at_night = 0;
        rules.needs.place = Some(content::Place {
            wake_permille_by_tiles: vec![(1, 1000), (2, 1000)],
            sick_window_nights: 4,
            ..content::Place::placeholders()
        });
        let mut w = World::empty(
            Calendar::new(10, 2400).unwrap(),
            Map::filled(12, 4, Terrain::Grass),
        );
        let sleeper = w.spawn_body(Pos::new(1, 1));
        let walker = w.spawn_body(Pos::new(8, 1));
        let mut events = Vec::new();
        w.queue(Intention::Sleep { body: sleeper });
        w.step(&rules, &mut events);
        w.bodies[0].condition.fatigue = Gauge::at(90);
        w.bodies[0].condition.asleep = true;
        // The steps the walker took to `target`, each with the sleepers it
        // woke and from how far: (the tile stepped onto, the distances).
        let mut walk_to = |w: &mut World, target: Pos| -> Vec<(Pos, Vec<u32>)> {
            let mut steps = Vec::new();
            w.queue(Intention::move_to(walker, target));
            for _ in 0..200 {
                // Its pressure high, a woken sleeper is asleep again for
                // the next step (D34, D61).
                w.bodies[0].condition.asleep = true;
                events.clear();
                w.step(&rules, &mut events);
                let onto = events.iter().find_map(|e| match e {
                    Event::BodyMoved { body, to, .. } if *body == walker => Some(*to),
                    _ => None,
                });
                let woken: Vec<u32> = events
                    .iter()
                    .filter_map(|e| match e {
                        Event::WokenBy { body, by, tiles } => {
                            assert_eq!((*body, *by), (sleeper, walker));
                            Some(*tiles)
                        }
                        _ => None,
                    })
                    .collect();
                match onto {
                    Some(to) => steps.push((to, woken)),
                    None => assert!(woken.is_empty(), "no step, nobody stirred"),
                }
                if w.body(walker).unwrap().pos() == target && !w.body(walker).unwrap().is_walking()
                {
                    break;
                }
            }
            steps
        };
        let at = |x: i32| Pos::new(x, 1);
        // Out of reach from end to end: four steps, nobody woken.
        assert_eq!(
            walk_to(&mut w, at(4)),
            vec![
                (at(7), vec![]),
                (at(6), vec![]),
                (at(5), vec![]),
                (at(4), vec![])
            ]
        );
        // Stepping in: by the distance of the tile it steps onto.
        assert_eq!(
            walk_to(&mut w, at(2)),
            vec![(at(3), vec![2]), (at(2), vec![1])]
        );
        // Stepping away: by the distance of the tile it leaves, until the
        // step that starts beyond the reach.
        assert_eq!(
            walk_to(&mut w, at(5)),
            vec![(at(3), vec![1]), (at(4), vec![2]), (at(5), vec![])]
        );
    }

    #[test]
    fn standing_a_body_falls_asleep_only_exhausted_and_lying_down_at_its_threshold() {
        // Amended 3 December 2026: one falls asleep lying down, never on
        // one's feet but overcome. Awake all night and standing at 2 p.m.
        // of its clock, at 80 points: lying down it would sleep; standing
        // it does not, until its pressure reaches the collapse.
        let (mut w, rules) = under_the_law_of_sleep();
        let mut events = Vec::new();
        w.advance(800 - 1, &rules, &mut events);
        w.bodies[0].condition.fatigue = Gauge::at(80);
        assert_eq!(w.sleep_holds(&w.bodies[0], &rules), Some(true), "drowsy");
        w.advance(200, &rules, &mut events);
        assert!(!condition(&w).asleep, "standing, awake");
        assert!(!w.bodies[0].is_lying());
        // Its order to sleep lies it down: it falls asleep.
        let id = w.bodies[0].id;
        w.queue(Intention::Sleep { body: id });
        w.advance(2, &rules, &mut events);
        assert!(w.bodies[0].is_lying());
        assert!(condition(&w).asleep, "lying, asleep");
        // Rested and woken, any other order gets it on its feet.
        w.bodies[0].condition.fatigue = Gauge::at(10);
        w.queue(Intention::Wake { body: id });
        w.advance(1, &rules, &mut events);
        w.queue(Intention::move_to(id, w.bodies[0].pos()));
        w.advance(1, &rules, &mut events);
        assert!(!w.bodies[0].is_lying());
        // Standing at the collapse, it is overcome where it stands.
        let collapse = rules.needs.sleep.as_ref().unwrap().upright_collapse_points;
        w.bodies[0].condition.fatigue = Gauge::at(collapse);
        w.advance(2, &rules, &mut events);
        assert!(condition(&w).asleep, "exhausted, overcome standing");
    }

    #[test]
    fn the_cold_keeps_a_sleeper_awake_as_hunger_does_a_cold_night_is_a_shorter_one() {
        // The night weighed (12 December 2026): the cold is a need of the
        // law of sleep, read by the same curve as hunger and thirst. A
        // cold night wakes the body sooner, before the dawn (Yetish et al.
        // 2015: foragers wake near the coldest of the night).
        let law = content::Sleep::placeholders();
        assert!(law.cold_keeps_awake);
        // Hunger 10 and cold 80 through the curve, a fifth of the thirst
        // felt a fifth of its top (lot S1: thirst as felt, no elbow).
        assert_eq!(law.need_of(10, 20_000, 80), 120);
        let mut warm_law = content::Sleep::placeholders();
        warm_law.cold_keeps_awake = false;
        assert_eq!(warm_law.need_of(10, 20_000, 80), 40);
        let woke = |cold_keeps_awake: bool| {
            let (mut w, mut rules) = under_the_law_of_sleep();
            rules
                .needs
                .sleep
                .as_mut()
                .expect("the law")
                .cold_keeps_awake = cold_keeps_awake;
            // A cold night (the placeholders' rate): the gauge past half
            // before the dawn, never full.
            rules.needs.cold_per_day_at_night = 300;
            w.bodies[0].lying = true;
            let turns = sleeps_over(&mut w, &rules, 30);
            turns.iter().find(|t| !t.0).map(|t| t.1).expect("woke")
        };
        let (warm, cold) = (woke(false), woke(true));
        assert!(
            cold + 3 <= warm,
            "woken at {cold} tenths of its clock, cold, against {warm} warm"
        );
    }

    #[test]
    fn toil_and_need_keep_a_body_awake_and_the_mind_only_lies_down() {
        let law = content::Sleep::placeholders();
        let two_pm = 14_000;
        let rest = law.onset_tenths(two_pm, false, 0);
        assert_eq!(rest, 690);
        assert_eq!(law.onset_tenths(two_pm, true, 0), rest + 300);
        // Hunger past half raises both thresholds: asleep later, awake
        // sooner.
        let (full, half) = (law.need_of(100, 0, 0), law.need_of(50, 0, 0));
        assert_eq!(law.onset_tenths(two_pm, false, full), rest + 200);
        assert_eq!(
            law.wake_tenths(two_pm, full),
            law.wake_tenths(two_pm, 0) + 200
        );
        assert_eq!(law.onset_tenths(two_pm, false, half), rest);
        // At night, the lower threshold is at 0: a body sleeps on.
        assert_eq!(law.wake_tenths(3_000, 0), 0);
        // Under the law, the mind's order to sleep lies the body down;
        // rested, it stays awake.
        let (mut w, rules) = under_the_law_of_sleep();
        let mut events = Vec::new();
        go(&mut w, Pos::new(3, 3));
        w.step(&rules, &mut events);
        assert!(w.body(BodyId(1)).unwrap().is_walking());
        w.queue(Intention::Sleep { body: BodyId(1) });
        w.step(&rules, &mut events);
        assert!(!w.body(BodyId(1)).unwrap().is_walking());
        assert!(!condition(&w).asleep);
        // The repository's law is the placeholders.
        let repo = crate::crops::tests::content();
        assert_eq!(repo.needs.sleep, Some(content::Sleep::placeholders()));
        let mut bad = content::Sleep::placeholders();
        bad.onset_by_hour = vec![(5, 40), (3, 50)];
        assert!(bad.validate().is_err());
    }

    #[test]
    fn full_fatigue_forces_sleep_and_sleep_rests() {
        let mut w = fed_world();
        let mut events = Vec::new();
        go(&mut w, Pos::new(3, 3));
        // 120 per day awake: full after 5/6 of a day.
        w.advance(840, &without_thirst(), &mut events);
        assert!(condition(&w).asleep, "{:?}", condition(&w));
        assert!(!w.body(BodyId(1)).unwrap().is_walking(), "collapsed");
        // 300 per day asleep: empty after a third of a day, then awake
        // (it is day), tiring again a little.
        w.advance(340, &without_thirst(), &mut events);
        assert!(!condition(&w).asleep);
        assert!(condition(&w).fatigue.points() <= 1);
    }

    #[test]
    fn a_body_collapsing_on_its_way_is_told_to_stop_there() {
        let mut w = World::empty(
            Calendar::new(10, 100).unwrap(), // 1000 ticks per day
            Map::filled(40, 4, Terrain::Grass),
        );
        w.spawn_body(Pos::new(1, 1));
        let mut events = Vec::new();
        // Nearly worn out (full after 5/6 of a day), then sent far.
        w.advance(825, &rules(), &mut events);
        events.clear();
        go(&mut w, Pos::new(38, 1));
        w.advance(20, &rules(), &mut events);
        assert!(condition(&w).asleep, "{:?}", condition(&w));
        let body = w.body(BodyId(1)).unwrap();
        assert!(!body.is_walking(), "collapsed");
        assert!(body.pos().x < 38, "short of the target");
        let stop = events.iter().position(
            |e| matches!(e, Event::BodyStopped { body: BodyId(1), at } if *at == body.at()),
        );
        let walk = events.iter().position(|e| {
            matches!(
                e,
                Event::BodyWalks {
                    body: BodyId(1),
                    ..
                }
            )
        });
        assert!(walk < stop && walk.is_some(), "{events:?}");
    }

    #[test]
    fn the_food_laid_in_a_chunk_is_kept_apart_from_the_stones() {
        // Lesson 2 bis (7 December 2026): a look for food reads the food
        // laid, never the flint lying beside it.
        let mut w = fed_world();
        let berries = w.spawn_item("berries", 100, Pos::new(2, 2));
        let stone = w.spawn_item("flint", 400, Pos::new(1, 1));
        let chunk = Pos::new(2, 2).chunk();
        // Without its content, the world tells all it holds.
        assert_eq!(w.food_laid_in(chunk).count(), 2);
        w.take_content(&rules());
        let food = |w: &World| w.food_laid_in(chunk).map(|i| i.id).collect::<Vec<_>>();
        let laid = |w: &World| {
            let mut ids: Vec<ItemId> = w.laid_in(chunk).map(|i| i.id).collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(laid(&w), vec![berries, stone]);
        assert_eq!(food(&w), vec![berries]);
        // Taken off the ground, it is no food lying; the content given
        // again sorts the ground out as before.
        w.remove_item(berries);
        assert_eq!(food(&w), vec![]);
        let more = w.spawn_item("berries", 50, Pos::new(3, 3));
        w.take_content(&rules());
        assert_eq!(food(&w), vec![more]);
        assert_eq!(laid(&w), vec![stone, more]);
    }

    #[test]
    fn eating_within_reach_relieves_hunger_and_removes_the_item() {
        let mut w = fed_world();
        let mut events = Vec::new();
        w.advance(500, &rules(), &mut events); // hunger 16
        let berries = w.spawn_item("berries", 100, Pos::new(2, 2)); // diagonal neighbour
        let far = w.spawn_item("berries", 100, Pos::new(3, 3));
        let stone = w.spawn_item("flint", 400, Pos::new(1, 1));
        events.clear();
        w.queue(Intention::Eat {
            body: BodyId(1),
            item: far,
        });
        w.queue(Intention::Eat {
            body: BodyId(1),
            item: stone,
        });
        let made = w.item(berries).unwrap().made();
        w.queue(Intention::Eat {
            body: BodyId(1),
            item: berries,
        });
        w.step(&rules(), &mut events);
        assert!(events.contains(&Event::ActRefused {
            body: BodyId(1),
            act: ItemAct::Eat,
            item: far,
            reason: Refusal::OutOfReach,
        }));
        assert!(events.contains(&Event::ActRefused {
            body: BodyId(1),
            act: ItemAct::Eat,
            item: stone,
            reason: Refusal::NotFood,
        }));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ItemRemoved { item, at, .. } if *item == berries && *at == Pos::new(2, 2)
        )));
        assert!(events.contains(&Event::BodyAte {
            made,
            body: BodyId(1),
            item: berries,
            material: "berries".to_owned(),
            grams: 100,
            energy_kj: 250,
        }));
        // 250 kJ at 25 kJ per point: 10 points off 16.
        assert_eq!(condition(&w).hunger.points(), 6);
        assert!(w.items().all(|i| i.id() != berries));
        assert_eq!(w.items().count(), 2);
    }

    /// A fed world whose body carries `grams` of berries and lays them at
    /// its tile (N1: one way of laying a thing down), and the events of
    /// the laying.
    fn laid_berries(grams: u32) -> (World, ItemId, Vec<Event>) {
        let mut w = fed_world();
        let mut events = Vec::new();
        w.advance(500, &rules(), &mut events); // hunger 16
        let (berries, events) = lay(&mut w, "berries", grams, None);
        (w, berries, events)
    }

    /// Carried by the body of [`fed_world`] and laid at its tile: `grams`
    /// of `material`, made at `made` (now when `None`).
    fn lay(w: &mut World, material: &str, grams: u32, made: Option<Tick>) -> (ItemId, Vec<Event>) {
        let item = w.spawn_item(material, grams, Pos::new(1, 1));
        if let Some(made) = made {
            w.items.get_mut(&item).unwrap().made = made;
        }
        let mut events = Vec::new();
        w.queue(Intention::PickUp {
            body: BodyId(1),
            item,
        });
        w.step(&rules(), &mut events);
        events.clear();
        w.queue(Intention::Drop {
            body: BodyId(1),
            item,
        });
        w.step(&rules(), &mut events);
        (item, events)
    }

    #[test]
    fn food_laid_lies_seen_named_after_its_layer_and_is_eaten_where_it_lies() {
        let (mut w, berries, events) = laid_berries(100);
        // Told with the one who laid it, and lying: every look sees it.
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ItemAdded { item, mass_g: 100, at, by: Some(BodyId(1)), .. }
                if *item == berries && *at == Pos::new(1, 1)
        )));
        let item = w.item(berries).unwrap();
        assert_eq!(
            item.place(),
            Place::Ground {
                pos: Pos::new(1, 1)
            }
        );
        assert_eq!(item.laid_by(), Some(BodyId(1)));
        assert!(
            w.items_near(Pos::new(1, 1), 2)
                .iter()
                .any(|i| i.id() == berries)
        );
        assert_eq!(w.food_laid_in(ChunkPos::new(0, 0)).count(), 1);
        // Eaten whole where it lies: gone, told with the eater.
        let mut events = Vec::new();
        let made = w.item(berries).unwrap().made();
        w.queue(Intention::Eat {
            body: BodyId(1),
            item: berries,
        });
        w.step(&rules(), &mut events);
        assert!(events.contains(&Event::BodyAte {
            made,
            body: BodyId(1),
            item: berries,
            material: "berries".to_owned(),
            grams: 100,
            energy_kj: 250,
        }));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ItemRemoved { item, by: Some(BodyId(1)), .. } if *item == berries
        )));
        assert!(w.item(berries).is_none());
    }

    #[test]
    fn a_bite_from_a_heap_leaves_it_lighter_told_with_the_eater() {
        // N1: a bite is a meal everywhere, no part of a heap's own.
        let (mut w, berries, _) = laid_berries(400);
        let mut events = Vec::new();
        w.queue(Intention::Eat {
            body: BodyId(1),
            item: berries,
        });
        w.step(&rules(), &mut events);
        let eaten = events
            .iter()
            .find_map(|e| match e {
                Event::BodyAte { grams, .. } => Some(*grams),
                _ => None,
            })
            .unwrap();
        assert!(eaten > 0 && eaten < 400);
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ItemChanged { item, mass_g, lost_g, by: Some(BodyId(1)), .. }
                if *item == berries && *mass_g == 400 - eaten && *lost_g == eaten
        )));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::ItemAdded { .. } | Event::ItemRemoved { .. })),
            "the same heap, lighter: nothing removed and added again"
        );
        assert_eq!(w.item(berries).map(Item::mass_g), Some(400 - eaten));
    }

    #[test]
    fn food_laid_joins_the_heap_of_the_same_food_spoiling_the_same_journee_whoever_laid_it() {
        let (mut w, berries, _) = laid_berries(100);
        let made = w.item(berries).unwrap().made();
        // More of the same journée, by the same hands: one heap of both,
        // dated as the older, told with its layer.
        let (more, events) = lay(&mut w, "berries", 50, None);
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Joined { item, into, laid_g: 50, mass_g: 150, by: BodyId(1), .. }
                if *item == more && *into == berries
        )));
        assert!(w.item(more).is_none());
        assert_eq!(
            w.item(berries).map(|h| (h.mass_g(), h.made())),
            Some((150, made))
        );
        // Made at the start of journée 0: a heap of its own.
        let (older, events) = lay(&mut w, "berries", 20, Some(Tick(0)));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ItemAdded { item, .. } if *item == older
        )));
        // That heap were another's: what this body lays on it joins it
        // all the same, told with the hand that laid (D80 amended 27
        // December 2026: a heap takes what any hand lays on it; before,
        // « never joined », heaps joined per layer). The world's record
        // of who laid the heap stays its first hand's.
        w.items.get_mut(&older).unwrap().laid_by = Some(BodyId(2));
        let (mine, events) = lay(&mut w, "berries", 10, Some(Tick(0)));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Joined { item, into, laid_g: 10, mass_g: 30, by: BodyId(1), .. }
                if *item == mine && *into == older
        )));
        assert!(w.item(mine).is_none());
        assert_eq!(
            w.item(older).map(|h| (h.mass_g(), h.laid_by())),
            Some((30, Some(BodyId(2))))
        );
        // A stone never spoils: never joined either.
        let (stone, _) = lay(&mut w, "flint", 400, None);
        let (stone2, _) = lay(&mut w, "flint", 400, None);
        assert!(w.item(stone).is_some() && w.item(stone2).is_some());
        // One law of spoiling, lying anywhere: told with nobody, gone.
        let mut events = Vec::new();
        w.advance(5000, &rules(), &mut events);
        assert!(events.contains(&Event::Spoiled {
            item: berries,
            material: "berries".to_owned(),
            grams: 150,
            holder: None,
        }));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ItemRemoved { item, by: None, .. } if *item == berries
        )));
        assert!(w.item(berries).is_none());
    }

    #[test]
    fn a_heap_too_heavy_for_the_arms_is_taken_by_the_handful_and_keeps_its_name() {
        let mut w = fed_world();
        let heap = w.spawn_item("berries", 50_000, Pos::new(1, 1));
        let room = w.body(BodyId(1)).unwrap().food_room_g(&rules().movement);
        assert!(room > 0 && room < 50_000);
        let mut events = Vec::new();
        w.queue(Intention::PickUp {
            body: BodyId(1),
            item: heap,
        });
        w.step(&rules(), &mut events);
        // The heap lies on, lighter, told with the taker; the handful is
        // a new thing, carried.
        assert_eq!(w.item(heap).map(Item::mass_g), Some(50_000 - room));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ItemChanged { item, lost_g, by: Some(BodyId(1)), .. }
                if *item == heap && *lost_g == room
        )));
        let body = w.body(BodyId(1)).unwrap();
        let handful = body.inventory().find(|&i| i != heap).unwrap();
        assert_eq!(w.item(handful).map(Item::mass_g), Some(room));
        assert!(!body.has(heap));
        // Its arms full, nothing more: refused.
        events.clear();
        w.queue(Intention::PickUp {
            body: BodyId(1),
            item: heap,
        });
        w.step(&rules(), &mut events);
        assert!(events.contains(&Event::ActRefused {
            body: BodyId(1),
            act: ItemAct::PickUp,
            item: heap,
            reason: Refusal::TooHeavy,
        }));
    }

    #[test]
    fn laying_and_eating_where_it_lies_is_deterministic() {
        let run = || {
            let (mut w, berries, mut events) = laid_berries(400);
            for _ in 0..3 {
                w.queue(Intention::Eat {
                    body: BodyId(1),
                    item: berries,
                });
                w.step(&rules(), &mut events);
            }
            (events, w.item(berries).cloned())
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn splitting_and_merging_keep_the_mass_and_the_older_date_wins() {
        let mut w = fed_world();
        let old = w.spawn_item("berries", 700, Pos::new(2, 2));
        w.advance(50, &rules(), &mut Vec::new());
        let young = w.spawn_item("berries", 250, Pos::new(2, 2));
        let mut heap = w.item(old).unwrap().clone();
        let fresh = w.item(young).unwrap().clone();
        assert_eq!(heap.made(), Tick(0));
        assert_eq!(fresh.made(), Tick(50));
        // A split: two parts of the same date, the mass kept.
        let part = heap.split(ItemId(99), 300).expect("a part");
        assert_eq!((heap.mass_g(), part.mass_g()), (400, 300));
        assert_eq!(part.made(), heap.made());
        assert_eq!(
            (part.material(), part.place()),
            (heap.material(), heap.place())
        );
        // No split of nothing, nor of the whole pile.
        assert!(heap.split(ItemId(100), 0).is_none());
        assert!(heap.split(ItemId(100), 400).is_none());
        assert_eq!(heap.mass_g(), 400);
        // Merged, young into old or old into young: the mass of both, and
        // the older date.
        let mut young_first = fresh.clone();
        young_first.merge(part.clone()).expect("same material");
        assert_eq!((young_first.mass_g(), young_first.made()), (550, Tick(0)));
        heap.merge(part).expect("same material");
        heap.merge(fresh).expect("same material");
        assert_eq!((heap.mass_g(), heap.made()), (950, Tick(0)));
        assert_eq!(heap.id(), old, "it keeps its id");
        // Another material is given back untouched.
        let stone = w.spawn_item("flint", 400, Pos::new(1, 1));
        let flint = w.item(stone).unwrap().clone();
        assert_eq!(heap.merge(flint.clone()), Err(flint));
        assert_eq!(heap.mass_g(), 950);
    }

    #[test]
    fn the_nights_cold_follows_the_season() {
        let mut rules = without_thirst();
        rules.needs.cold_per_day_at_night = 300;
        rules.needs.cold_season_percent = BySeason {
            spring: 74,
            summer: 32,
            autumn: 63,
            winter: 100,
        };
        let cold = |s| night_cold(&rules.needs, s);
        assert_eq!(
            [
                Season::Spring,
                Season::Summer,
                Season::Autumn,
                Season::Winter
            ]
            .map(cold),
            [222, 96, 189, 300]
        );
        // A night in spring at a quarter of the rate: a quarter of the cold.
        let night = |percent: u32| {
            let mut rules = rules.clone();
            rules.needs.cold_per_day_at_night = 100;
            rules.needs.cold_season_percent.spring = percent;
            let mut w = fed_world();
            let mut events = Vec::new();
            let mut most = 0;
            for _ in 0..1000 {
                w.step(&rules, &mut events);
                most = most.max(condition(&w).cold.points());
            }
            most
        };
        let (full, quarter) = (night(100), night(25));
        assert!(full > 20, "{full}");
        assert!(
            quarter * 4 <= full + 4 && quarter * 4 + 4 >= full,
            "{quarter} {full}"
        );
    }

    #[test]
    fn walking_costs_energy_by_the_metre_on_top_of_the_days_need() {
        let mut rules = rules();
        rules.needs.walk_j_per_m = 130;
        let (mut walker, mut stander) = (open_field(), open_field());
        go(&mut walker, Pos::new(7, 0));
        let mut events = Vec::new();
        for _ in 0..200 {
            walker.step(&rules, &mut events);
            stander.step(&rules, &mut events);
            if walker.bodies[0].route.is_empty() {
                break;
            }
        }
        assert_eq!(walker.body(BodyId(1)).unwrap().pos(), Pos::new(7, 0));
        let lack = |w: &World| w.body(BodyId(1)).unwrap().condition().deficit_j;
        // Seven metres at 130 J a metre: 910 J more than the one standing,
        // short of a joule a tick for the rounding.
        let extra = lack(&walker) - lack(&stander);
        assert!((880..=910).contains(&extra), "{extra}");
        // A child of half the size pays half; nothing when absent.
        let mut c = Condition::healthy();
        c.size_permille = 500;
        c.walked(1000 * 1000, 0, &rules.needs);
        assert_eq!(c.deficit_j, 65);
        rules.needs.walk_j_per_m = 0;
        c.walked(1000 * 1000, 0, &rules.needs);
        assert_eq!(c.deficit_j, 65);
    }

    #[test]
    fn an_hour_walked_spends_what_a_real_hour_s_walk_does() {
        // The repository's scale: a body covers 1,451 m in one of its hours
        // (215 cm/s, 675 s), a real body 5 km: each metre stands for 3.45,
        // and an hour walked spends some 650 kJ as a real hour does (lot 1c).
        let movement: content::Movement =
            ron::from_str(include_str!("../../../content/movement.ron")).unwrap();
        let scale = movement.walk_scale_permille(Calendar::DEFAULT_SECONDS_PER_DAY);
        assert_eq!(scale, 3445);
        let needs: content::Needs =
            ron::from_str(include_str!("../../../content/needs.ron")).unwrap();
        let hour_m = u64::from(movement.walk_speed_cm_per_s) * 675 / 100;
        let hour_kj = hour_m * u64::from(needs.walk_j_per_m) * scale / 1000 / 1000;
        assert!((640..=660).contains(&hour_kj), "{hour_kj}");
        // In the world: the walker pays its metres at the scale of its
        // world's hours (here 5 m a game hour against 15 real: three times),
        // the one standing nothing; without a real pace, a metre is a metre.
        let mut rules = rules();
        rules.needs.walk_j_per_m = 130;
        rules.movement.real_walk_m_per_hour = 15;
        let (mut walker, mut stander) = (open_field(), open_field());
        assert_eq!(
            rules
                .movement
                .walk_scale_permille(walker.calendar().seconds_per_day()),
            3000
        );
        go(&mut walker, Pos::new(7, 0));
        let mut events = Vec::new();
        for _ in 0..200 {
            walker.step(&rules, &mut events);
            stander.step(&rules, &mut events);
            if walker.bodies[0].route.is_empty() {
                break;
            }
        }
        assert_eq!(walker.body(BodyId(1)).unwrap().pos(), Pos::new(7, 0));
        let lack = |w: &World| w.body(BodyId(1)).unwrap().condition().deficit_j;
        let extra = lack(&walker) - lack(&stander);
        assert!((2_640..=2_730).contains(&extra), "{extra}");
        rules.movement.real_walk_m_per_hour = 0;
        assert_eq!(rules.movement.walk_scale_permille(100), 1000);
    }

    /// The repository's needs (`content/needs.ron`) on the sample's
    /// other rules, thirst and cold off: a body's food alone, the whole
    /// need burnt whatever it does (the effort's share is tested with the
    /// tiredness, D61) and at any fat (a thinning body's thrift is tested
    /// with its fast).
    fn reserve_rules() -> Content {
        let mut rules = rules();
        rules.needs = ron::from_str(include_str!("../../../content/needs.ron")).unwrap();
        rules.needs.thirst_per_day = 0;
        rules.needs.cold_per_day_at_night = 0;
        rules.needs.rest_burn_percent = 100;
        rules.needs.gather_kj_per_hour = 0;
        rules.needs.hands_kj_per_hour = 0;
        rules.needs.thrift_percent = 0;
        rules
    }

    #[test]
    fn without_food_a_body_grows_thin_then_weak_and_dies_when_its_reserve_is_spent() {
        // Model B (23 December 2026), rewritten from lot 1d's test (the
        // fat on the season's clock, 52.6 MJ, dead in the seventh journée):
        // a lean forager's fat on the body's clock, 172 MJ; a thinning
        // body rests cheaper, 40 % less at two thirds spent; after the fat
        // its last reserve, 60 MJ of muscle and 59 MJ of last fat, whose
        // end is its death. Lying still (its whole need, 10 MJ, its
        // resting burn here): thin in the 11th journée, weak in the 19th,
        // its fat spent in the 25th, dead in the 45th.
        let mut rules = reserve_rules();
        rules.needs.thrift_percent = 40;
        let n = &rules.needs;
        assert_eq!((n.thrift_at_spent_permille, n.reserve_kj), (667, 172_000));
        assert_eq!((n.muscle_kj, n.last_fat_kj), (60_000, 59_000));
        let mut w = World::empty(
            Calendar::new(1, 7200).unwrap(),
            Map::filled(4, 4, Terrain::Grass),
        );
        w.spawn_body(Pos::new(1, 1));
        let day = w.calendar().ticks_per_day();
        let mut events = Vec::new();
        let at = |w: &World| w.body(BodyId(1)).map(|b| b.condition().clone());
        w.step(&rules, &mut events);
        let c = at(&w).unwrap();
        assert_eq!(c.reserve_j(n), 172_000_000);
        assert_eq!(c.last_reserve_j(n), 119_000_000);
        // Its resting burn by the fat it spent: whole, a fifth less at a
        // third, two fifths less at two thirds and beyond.
        let burn = |spent_percent: u64| {
            let mut c = c.clone();
            c.deficit_j = 172_000_000 * spent_percent / 100;
            let rest = content::Exertion::Rest {
                asleep: false,
                fed: false,
            };
            c.burn_j_per_day(n, rest)
        };
        assert_eq!(burn(0), 10_000_000);
        assert!(burn(33).abs_diff(8_020_000) < 10_000, "{}", burn(33));
        assert!(burn(67).abs_diff(6_000_000) < 10_000, "{}", burn(67));
        assert_eq!(burn(100), burn(67));
        // A day without food: hungry, far from thin.
        w.advance(day - 1, &rules, &mut events);
        let c = at(&w).unwrap();
        assert!(c.hunger.points() >= 97, "its thrift spares a little");
        assert!(!c.is_thin(n));
        // Thin in the 11th journée.
        w.advance(9 * day, &rules, &mut events);
        assert!(!at(&w).unwrap().is_thin(n), "ten journées");
        w.advance(day, &rules, &mut events);
        assert!(at(&w).unwrap().is_thin(n));
        // Weak in the 19th.
        w.advance(7 * day, &rules, &mut events);
        assert!(!at(&w).unwrap().is_weak(n), "eighteen journées");
        w.advance(day, &rules, &mut events);
        let c = at(&w).unwrap();
        assert!(c.is_weak(n));
        assert!(c.pace_percent(n) < 70);
        // Its fat spent in the 25th: it lives on its last reserve, its
        // vitality whole.
        w.advance(6 * day, &rules, &mut events);
        let c = at(&w).unwrap();
        assert_eq!(c.reserve_left_j(n), 0);
        assert!(c.wasted_j > 0 && !c.is_spent(n));
        assert_eq!(c.vitality.points(), 100, "nothing harms it yet");
        // Dead in the 45th.
        w.advance(18 * day, &rules, &mut events);
        assert!(at(&w).is_some(), "43 journées");
        w.advance(2 * day, &rules, &mut events);
        assert!(at(&w).is_none(), "dead");
        assert!(events.iter().any(|e| matches!(
            e,
            Event::BodyDied {
                cause: Death::Starved,
                ..
            }
        )));
        // Food rebuilds its last reserve, then its fat.
        let mut c = c;
        let wasted = c.wasted_j;
        c.refill(wasted + 1_000_000);
        assert_eq!((c.wasted_j, c.reserve_left_j(n)), (0, 1_000_000));
        // The season's clock (lot 1d, 22 December 2026) is still the
        // content's to choose: the fat times a game season over a real
        // one, by the calendar.
        let mut season = rules.clone();
        season.needs.reserve_clock = content::Clock::Season;
        let mut w = World::empty(
            Calendar::new(1, 7200)
                .unwrap()
                .with_days_per_cycle(128)
                .unwrap(),
            Map::filled(4, 4, Terrain::Grass),
        );
        w.spawn_body(Pos::new(1, 1));
        w.step(&season, &mut events);
        assert_eq!(at(&w).unwrap().reserve_j(&season.needs), 60_317_648);
    }

    #[test]
    fn after_a_meal_hunger_stays_low_then_rises_as_the_gut_empties() {
        // Lot 1d (last round, 22 December 2026): the meal sates from the
        // stomach and the small intestine, S = 0.8 × fill + 0.2 × Î. A fed
        // body that fills its stomach (1.5 kg of berries) feels 20 % of its
        // hunger at the meal's end, 25 at 1 hour, 34 at 2, 46 at 3, 59 at
        // 4 and 86 at 6 (the review card): the meal asked again 4 to 7
        // hours after a large one (Callahan et al. 2004; Cummings et al.
        // 2004). A thousand ticks a journée, some 41.7 an hour.
        let rules = reserve_rules();
        let mut w = fed_world();
        // Its fat lacks more than a day, so its whole hunger shows.
        w.bodies[0].condition.deficit_j = 20_000_000;
        let food = w.spawn_item("berries", 40_000, Pos::new(1, 1));
        let mut events = Vec::new();
        w.queue(Intention::Eat {
            body: BodyId(1),
            item: food,
        });
        w.step(&rules, &mut events);
        // Its hunger, and what a full reserve's would be: 1 − S, its
        // satiety over the leptin's gain at its fat.
        let fed = |c: &Condition| {
            let n = &rules.needs;
            let gain = satiety_gain_ppm(c.reserve_left_j(n) * 1_000_000 / c.reserve_j(n));
            let felt = u64::from(c.hunger.points());
            100 - (100 - felt) * 1_000_000 / gain
        };
        let mut seen = vec![fed(condition(&w))];
        let mut at = 1;
        for hours in [1_u64, 2, 3, 4, 6] {
            let to = hours * 1000 / 24;
            w.advance(to - at, &rules, &mut events);
            at = to;
            seen.push(fed(condition(&w)));
        }
        let wanted = [20, 25, 34, 46, 59, 86];
        assert!(
            seen.iter().zip(wanted).all(|(&s, w)| s.abs_diff(w) <= 2),
            "{seen:?}"
        );
    }

    #[test]
    fn a_fasted_body_is_a_little_weary_and_a_meal_gives_it_back() {
        // Lot 1d (last round, 22 December 2026): the deep fatigue is one
        // store of sugar, the muscles' and the liver's. Its liver empty
        // (a day fasted), a rested body feels 20 points of it, 1,600 of
        // the store's 8,000 kJ: 1.6 % slower. Its muscles' part is spent
        // by effort alone.
        let rules = reserve_rules();
        let n = &rules.needs;
        let mut c = Condition::healthy();
        assert_eq!((c.deep_points(n), c.pace_percent(n)), (0, 100));
        c.sugar_lack_j = c.liver_j(n);
        assert_eq!(c.weariness.points(), 0);
        assert_eq!((c.deep_points(n), c.pace_percent(n)), (20, 98));
        // A meal: the gut passes 680 kJ an hour into it, full again in
        // some 2 h 30 (felt hunger, 23 December 2026: the liver gives
        // less as it empties, so a little sooner than before).
        let mut w = fed_world();
        w.bodies[0].condition.sugar_lack_j = w.bodies[0].condition.liver_j(n);
        w.bodies[0].condition.gut_j = 3_750_000;
        w.bodies[0].condition.gut_g = 1_500;
        let mut events = Vec::new();
        w.advance(90, &rules, &mut events);
        assert!(condition(&w).deep_points(n) > 0, "not yet at 2 h 10");
        w.advance(20, &rules, &mut events);
        assert_eq!(condition(&w).deep_points(n), 0, "full again at 2 h 38");
    }

    #[test]
    fn hunger_opens_where_the_appetite_outweighs_the_satiety_and_a_body_short_of_fat_sooner() {
        // Weighing step 4 (23 December 2026): the edge the runs cannot
        // show, the crossing itself. A grown stomach holds 1,500 g; the
        // intestine not yet answering, a fill of f stills 0.8 × f × the
        // leptin's gain of a day's hunger.
        let rules = reserve_rules();
        let n = &rules.needs;
        let w = fed_world();
        let at = |deficit_j: u64, gut_g: u64, asleep: bool| {
            let mut c = condition(&w).clone();
            c.deficit_j = deficit_j;
            c.gut_g = gut_g;
            c.gut_j = gut_g * 2_500;
            c.intestine_j = 0;
            c.sugar_lack_j = 0;
            c.asleep = asleep;
            c.set_appetite(n);
            c.hungry(n)
        };
        // 20 MJ short of 172, 88 % left (gain 0.96). Its stomach full: its
        // appetite 23 %, its satiety 77 %; a third full: 74 % against 26 %.
        assert!(!at(20_000_000, 1_500, false), "sated on a full stomach");
        assert!(at(20_000_000, 500, false), "hungry at a third");
        assert!(at(20_000_000, 0, false), "hungry on an empty stomach");
        assert!(!at(20_000_000, 0, true), "asleep, it feels none");
        // At 1,000 g its satiety (51 %) still outweighs its appetite; a
        // body with 43 % of its fat left (gain 0.71) is hungry there, 62 %
        // against 38 %: sooner.
        assert!(!at(20_000_000, 1_000, false));
        assert!(at(98_000_000, 1_000, false), "short of fat, sooner");
        // With 15 % left (gain 0.37) it is hungry on a full stomach, were
        // there room (Keys et al. 1950, from memory, to verify).
        assert!(at(146_000_000, 1_480, false));
        // Its fat full, it has no appetite: no hunger.
        assert!(!at(0, 0, false));
    }

    #[test]
    fn the_stomach_bounds_the_meal_passes_steadily_and_a_thin_body_stays_hungry() {
        // Lot 1b (22 December 2026): a grown stomach holds 1,500 g. Lot 1d
        // (last round): it passes 680 kJ a game hour, steady till it is
        // empty; the energy enters the body as it passes; its fill stills
        // the hunger with the leptin as the brain sees it as its
        // gain. A thousand ticks a journée: 16.32 kJ a tick at full.
        let rules = reserve_rules();
        let n = &rules.needs;
        let mut w = fed_world();
        let body = BodyId(1);
        // Thin: 98 MJ short of a man's 172 MJ, 43 % left.
        w.bodies[0].condition.deficit_j = 98_000_000;
        // 40 kg of berries, 2,500 kJ a kilogram.
        let food = w.spawn_item("berries", 40_000, Pos::new(1, 1));
        let mut events = Vec::new();
        let ate = |events: &[Event]| -> u32 {
            events
                .iter()
                .filter_map(|e| match e {
                    Event::BodyAte { energy_kj, .. } => Some(*energy_kj),
                    _ => None,
                })
                .sum()
        };
        let sated = Event::ActRefused {
            body,
            act: ItemAct::Eat,
            item: food,
            reason: Refusal::Sated,
        };
        // One meal: its stomach full, 1,500 g, 3,750 kJ; a second bite at
        // once is refused, its stomach full.
        w.queue(Intention::Eat { body, item: food });
        w.queue(Intention::Eat { body, item: food });
        w.step(&rules, &mut events);
        assert_eq!(ate(&events), 3_750);
        assert!(events.contains(&sated));
        let c = condition(&w);
        assert!(c.full(n), "its stomach full");
        // The meal not yet in its body: its fat still lacks the 98 MJ, but
        // the tick's passing.
        assert!(
            (97_990_000..98_000_000).contains(&c.deficit_j),
            "{}",
            c.deficit_j
        );
        // Full but thin, it is hungry still: 1 − the leptin's gain at 43 %
        // (0.71, Caro et al. 1996) × its satiety, its stomach full and its
        // intestine not yet answering (0.8).
        assert!(
            (42..=44).contains(&c.hunger.points()),
            "{}",
            c.hunger.points()
        );
        assert!(c.felt_hunger(n).felt());
        // The same fill sates a fat body more.
        let mut fat = c.clone();
        fat.deficit_j = 16_000_000;
        assert!(fat.room_j(n) * 3 < c.room_j(n) * 2);
        // Left alone, the meal passes at the gut's steady rate, in some 5.5
        // game hours (3,750 kJ at 680 an hour: a real large meal's 5 to 7,
        // Hunt and Stubbs 1975), its grams with its joules, and it is as
        // hungry as an empty gut is once its intestine has absorbed it.
        events.clear();
        w.advance(225, &rules, &mut events);
        assert!(condition(&w).gut_j > 0, "still passing at 5.4 hours");
        w.advance(10, &rules, &mut events);
        let c = condition(&w);
        assert_eq!((c.gut_j, c.gut_g), (0, 0));
        assert!(
            c.intestine_j > 0 && c.hunger.points() < 100,
            "its intestine still sates it"
        );
        w.advance(600, &rules, &mut events);
        let c = condition(&w);
        assert_eq!(c.intestine_j, 0);
        assert_eq!(c.hunger.points(), 100, "an empty gut, a day's hunger");
        // Eating as its stomach empties, a journée after another: kept
        // full, it passes 16.3 MJ a journée, 2.5 times a basal rate, no
        // budget reset at dawn.
        let mut days = Vec::new();
        for _ in 0..2 {
            let mut eaten = 0;
            for _ in 0..1000 {
                events.clear();
                w.queue(Intention::Eat { body, item: food });
                w.step(&rules, &mut events);
                eaten += ate(&events);
            }
            days.push(eaten);
        }
        // The first, its empty stomach filled on top.
        assert!((19_400..=19_800).contains(&days[0]), "{days:?}");
        assert!((16_000..=16_400).contains(&days[1]), "{days:?}");
        // Its fat met by what its gut holds, its stomach with room: it
        // eats nothing, and the world does not refuse it.
        w.advance(400, &rules, &mut events);
        w.bodies[0].condition.deficit_j = 0;
        events.clear();
        w.queue(Intention::Eat { body, item: food });
        w.step(&rules, &mut events);
        assert_eq!(ate(&events), 0);
        assert!(!events.contains(&sated));
        assert!(condition(&w).sated());
        // Sick, its stomach holds less: the illness shrinks the meal.
        if let Some(illness) = &n.illness {
            let mut c = condition(&w).clone();
            c.sick = Some(crate::illness::Sickness::showing(
                crate::illness::Ailment::Chest,
                10,
            ));
            assert_eq!(
                c.stomach_g(n),
                1_500 * u64::from(illness.sick_appetite_percent) / 100
            );
        }
    }

    #[test]
    fn a_weak_body_walks_slower() {
        let rules = reserve_rules();
        let mut w = World::empty(
            Calendar::new(10, 7200).unwrap(),
            Map::filled(64, 4, Terrain::Grass),
        );
        let fit = w.spawn_body(Pos::new(1, 1));
        let weak = w.spawn_body(Pos::new(1, 2));
        w.set_reserve_percent(weak, 10, &rules);
        for (body, y) in [(fit, 1), (weak, 2)] {
            w.queue(Intention::move_to(body, Pos::new(60, y)));
        }
        let mut events = Vec::new();
        w.advance(100, &rules, &mut events);
        let x = |id| w.body(id).unwrap().at().x;
        let (fit_mm, weak_mm) = (x(fit) - 1500, x(weak) - 1500);
        assert!(fit_mm > 0);
        let percent = weak_mm * 100 / fit_mm;
        // A tenth of its reserve left: from thin (a half) the straight
        // line through 70 % at a fifth gives 60 % (lot S2).
        assert!((58..=62).contains(&percent), "{percent} %");
    }

    /// A grass strip with a woman of 25 and an infant of half a year she
    /// carries, under the repository's needs (lot 3 B).
    fn mother_and_infant() -> (World, Content, BodyId, BodyId) {
        let rules = reserve_rules();
        // Age-years of 50 days: an infant of half a year grows by a
        // hundredth of a year a day.
        let mut w = World::empty(
            Calendar::new(1, 7200).unwrap().with_cycle(50, 1).unwrap(),
            Map::filled(64, 8, Terrain::Grass),
        );
        let year = u64::from(w.calendar().days_per_age_year());
        let mother = w.spawn_body(Pos::new(1, 1));
        let infant = w.spawn_body(Pos::new(2, 1));
        w.set_birth(mother, 25 * year, Sex::Female);
        w.set_birth(infant, year / 2, Sex::Male);
        assert!(w.carry(mother, infant));
        w.nursing(mother);
        (w, rules, mother, infant)
    }

    #[test]
    fn needs_go_with_age_and_sex() {
        let ages = reserve_rules().needs.ages;
        let size = |years: u64, sex| ages.size_permille(years * 1000, sex);
        assert_eq!(size(0, Sex::Male), 300, "an infant");
        assert_eq!(size(2, Sex::Male), 400, "a child of two");
        assert_eq!(size(8, Sex::Male), 650, "halfway to fourteen");
        assert_eq!(size(14, Sex::Male), 900);
        assert_eq!(size(30, Sex::Male), 1000, "a man");
        assert_eq!(size(30, Sex::Female), 850, "a woman");
        assert_eq!(size(60, Sex::Male), 850, "the old");
        assert_eq!(size(8, Sex::Female), 650, "a girl as a boy");
        // A child's pace in a curve (the children's lot, 3 December 2026).
        assert_eq!(ages.age_pace_percent(1_000), 65, "the first held before");
        assert_eq!(ages.age_pace_percent(2_000), 65);
        assert_eq!(ages.age_pace_percent(3_000), 70, "straight between");
        assert_eq!(ages.age_pace_percent(8_000), 87);
        assert_eq!(ages.age_pace_percent(15_000), 100);
        assert_eq!(ages.age_pace_percent(30_000), 100);
        // Strength by age, alike for both sexes: what is dug goes at it.
        assert_eq!(ages.strength_permille(8_000), 650);
        assert_eq!(ages.strength_permille(30_000), 1000);
        assert_eq!(ages.age_pace_percent(60_000), 70);
        assert_eq!(ages.infant_mass_g(0), 3500);
        assert_eq!(ages.infant_mass_g(2000), 12000);
    }

    #[test]
    fn a_woman_holds_more_fat_than_a_man_though_she_burns_less() {
        let ages = reserve_rules().needs.ages;
        let reserve = |years: u64, sex| ages.reserve_permille(years * 1000, sex);
        assert_eq!(reserve(30, Sex::Male), 1000, "a man");
        assert_eq!(reserve(30, Sex::Female), 1400, "a woman");
        assert_eq!(reserve(8, Sex::Female), 650, "a girl as a boy");
        assert_eq!(ages.size_permille(30_000, Sex::Female), 850, "her need");
        let (mut w, rules, mother, _) = mother_and_infant();
        w.advance(1, &rules, &mut Vec::new());
        let mum = w.body(mother).unwrap().condition();
        // 140 % of a man's 172 MJ, on the body's clock (model B, 23
        // December 2026); her last reserve, her muscle to her size and
        // her last fat to her own fat.
        assert_eq!(mum.reserve_j(&rules.needs), 240_800_000);
        assert_eq!(mum.last_reserve_j(&rules.needs), 51_000_000 + 82_600_000);
        assert_eq!(mum.size_permille, 850);
    }

    #[test]
    fn a_nursing_woman_burns_for_two_and_her_infant_burns_nothing() {
        let (mut w, rules, mother, infant) = mother_and_infant();
        let day = w.calendar().ticks_per_day();
        let mut events = Vec::new();
        w.advance(day, &rules, &mut events);
        let need = rules.needs.need_j_per_day();
        let mum = w.body(mother).unwrap().condition();
        // 85 % of a man's need, and a quarter more for the milk.
        let expected = need * (850 * 125 / 100) / 1000;
        assert!(
            mum.deficit_j.abs_diff(expected) <= 2,
            "{} against {expected}",
            mum.deficit_j
        );
        let baby = w.body(infant).unwrap().condition();
        assert_eq!(baby.deficit_j, 0, "fed");
        assert!(baby.thirst.is_empty(), "and watered");
        assert_eq!(
            baby.size_permille, 326,
            "half a year and a day: 30 to 40 %, a quarter of the way and more"
        );
    }

    #[test]
    fn only_a_woman_who_nurses_has_milk_and_it_dries_without_a_suckling() {
        // O21, 4 December 2026: before, every grown woman had milk.
        let (mut w, rules, mother, infant) = mother_and_infant();
        let dries = w.milk_dries_days(&rules.needs);
        assert!(dries >= 1, "two weeks of a life, a journée at least");
        let today = w.today();
        let mut her = w.body(mother).unwrap().clone();
        assert!(her.has_milk(today, dries));
        her.milk_day = Some(today - dries - 1);
        assert!(!her.has_milk(today, dries), "dried");
        // A woman who never nursed carries it: it is not fed.
        let i = w.index_of(mother).unwrap();
        w.bodies[i].milk_day = None;
        let day = w.calendar().ticks_per_day();
        w.advance(day, &rules, &mut Vec::new());
        assert!(w.body(infant).unwrap().condition().deficit_j > 0, "hungry");
        assert_eq!(w.body(mother).unwrap().milk_day, None, "no milk comes");
    }

    #[test]
    fn carrying_an_infant_slows_its_carrier() {
        let (mut w, rules, mother, infant) = mother_and_infant();
        let mut events = Vec::new();
        w.advance(1, &rules, &mut events);
        let pace = |w: &World| {
            w.body(mother)
                .unwrap()
                .condition()
                .pace_percent(&rules.needs)
        };
        assert_eq!(rules.needs.ages.carrying_pace_percent, 75);
        assert_eq!(pace(&w), 75, "a woman of 25 carrying");
        // She walks a third slower than alone over the same ground.
        let walked = |w: &mut World| {
            let from = w.body(mother).unwrap().at();
            w.queue(Intention::move_to(mother, Pos::new(60, 1)));
            let mut events = Vec::new();
            w.advance(20, &rules, &mut events);
            w.body(mother).unwrap().at().x - from.x
        };
        let carrying = walked(&mut w);
        let (mut alone, _, lone, _) = mother_and_infant();
        alone.bodies.retain(|b| b.id() != infant);
        alone.advance(1, &rules, &mut events);
        assert_eq!(
            alone
                .body(lone)
                .unwrap()
                .condition()
                .pace_percent(&rules.needs),
            100
        );
        let free = {
            let from = alone.body(lone).unwrap().at();
            alone.queue(Intention::move_to(lone, Pos::new(60, 1)));
            alone.advance(20, &rules, &mut events);
            alone.body(lone).unwrap().at().x - from.x
        };
        // 75 % of the pace, and the infant's weight on top (D45's load).
        assert!(
            carrying * 100 <= free * 75 && carrying * 100 >= free * 60,
            "{carrying} of {free}"
        );
    }

    #[test]
    fn an_infant_goes_where_its_carrier_goes_and_weighs_on_her() {
        let (mut w, rules, mother, infant) = mother_and_infant();
        let mut events = Vec::new();
        w.advance(1, &rules, &mut events);
        let capacity = w.body(mother).unwrap().capacity_g(&rules.movement);
        let alone = rules.movement.carry_capacity_g * 850 / 1000;
        assert!(capacity < alone - 5000, "{capacity} g left of {alone}");
        w.queue(Intention::move_to(mother, Pos::new(40, 1)));
        w.queue(Intention::move_to(infant, Pos::new(1, 6)));
        events.clear();
        w.advance(200, &rules, &mut events);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::MoveRefused { body, .. } if *body == infant)),
            "an infant does not walk"
        );
        let (m, i) = (w.body(mother).unwrap().at(), w.body(infant).unwrap().at());
        assert!(m.x > 10_000, "she walked");
        assert_eq!(i, m, "carried along");
    }

    #[test]
    fn an_orphan_lies_where_its_carrier_died_until_one_takes_it_up() {
        // No telepathy (amended 1 December 2026): the world gives it to
        // nobody; one who sees it takes it up (the brain's choice).
        let (mut w, rules, mother, infant) = mother_and_infant();
        let year = u64::from(w.calendar().days_per_age_year());
        let aunt = w.spawn_body(Pos::new(3, 1));
        w.set_birth(aunt, 30 * year, Sex::Female);
        let mut events = Vec::new();
        w.advance(1, &rules, &mut events);
        let at = w.body(mother).unwrap().pos();
        w.die(mother, Death::Starved, &rules, &mut events);
        let lying = w.body(infant).unwrap();
        assert_eq!(lying.carried_by(), None, "given to nobody");
        assert_eq!(lying.pos(), at, "where its carrier died");
        w.advance(w.calendar().ticks_per_day(), &rules, &mut events);
        assert!(w.body(infant).unwrap().condition().deficit_j > 0, "no milk");
    }

    #[test]
    fn a_child_is_as_hungry_as_a_man_missing_as_much_of_his_day() {
        let rules = reserve_rules();
        let mut w = World::empty(
            Calendar::new(1, 7200).unwrap(),
            Map::filled(16, 4, Terrain::Grass),
        );
        let year = u64::from(w.calendar().days_per_age_year());
        let man = w.spawn_body(Pos::new(1, 1));
        let boy = w.spawn_body(Pos::new(2, 1));
        w.set_birth(boy, 2 * year + 1, Sex::Male);
        let mut events = Vec::new();
        w.advance(w.calendar().ticks_per_day() / 2, &rules, &mut events);
        let hunger = |id| w.body(id).unwrap().condition().hunger.points();
        assert_eq!(hunger(man), 50, "half a day missed");
        assert_eq!(hunger(boy), hunger(man), "the same share of his own");
    }

    #[test]
    fn an_infant_is_weaned_at_two_and_walks() {
        let (mut w, rules, mother, infant) = mother_and_infant();
        let year = u64::from(w.calendar().days_per_age_year());
        w.set_birth(infant, 2 * year - 1, Sex::Male);
        let mut events = Vec::new();
        w.advance(w.calendar().ticks_per_day() + 1, &rules, &mut events);
        let child = w.body(infant).unwrap();
        assert_eq!(child.carried_by(), None);
        assert!(!w.is_infant(child, &rules));
        assert_eq!(
            child.condition().age_pace_percent,
            65,
            "a child goes slower"
        );
        let mum = w.body(mother).unwrap();
        assert_eq!(mum.condition().burn_permille, 850, "no more milk to make");
        w.queue(Intention::move_to(infant, Pos::new(1, 6)));
        w.advance(200, &rules, &mut events);
        assert_ne!(w.body(infant).unwrap().at(), w.body(mother).unwrap().at());
    }

    /// The sample rules with a body that never thirsts: for the tests of
    /// another need, which a thirst death would cut short.
    fn without_thirst() -> Content {
        let mut rules = rules();
        rules.needs.thirst_per_day = 0;
        rules
    }

    #[test]
    fn thirst_runs_from_nothing_to_death_and_weakens_the_body_on_the_way() {
        // Lot S1 (15 December 2026): the gauge's top is the water loss
        // that kills, vitality no buffer; past `thirst_weak_from` the body
        // slows with the water lost, to a standstill at the top.
        let mut w = fed_world();
        let mut rules = rules();
        // Thirst alone: no hunger, no cold at night.
        rules.needs.hunger_per_day = 0;
        rules.needs.cold_per_day_at_night = 0;
        rules.needs.thirst_weak_from = 20;
        let mut events = Vec::new();
        w.advance(200, &rules, &mut events);
        assert_eq!(condition(&w).thirst.points(), 20);
        assert_eq!(condition(&w).dry_pace_percent(&rules.needs), 100);
        w.advance(400, &rules, &mut events);
        assert_eq!(condition(&w).thirst.points(), 60);
        assert_eq!(
            condition(&w).dry_pace_percent(&rules.needs),
            50,
            "half way to death"
        );
        assert!(condition(&w).pace_percent(&rules.needs) <= 50);
        assert_eq!(
            condition(&w).vitality.points(),
            100,
            "its vitality untouched"
        );
        w.advance(399, &rules, &mut events);
        assert!(
            w.body(BodyId(1)).is_some(),
            "alive a point short of the top"
        );
        events.clear();
        w.advance(2, &rules, &mut events);
        assert!(w.body(BodyId(1)).is_none(), "dead at the top");
        assert!(events.iter().any(|e| matches!(
            e,
            Event::BodyDied {
                body: BodyId(1),
                cause: Death::Dehydrated,
                ..
            }
        )));
    }

    #[test]
    fn drinking_at_running_water_quenches_thirst_and_elsewhere_is_refused() {
        // A river east of body 1, a ford south, a brook beyond its reach,
        // and body 2 standing in that brook.
        let mut map = Map::filled(8, 8, Terrain::Grass);
        map.set(Pos::new(2, 1), Terrain::Water);
        map.set(Pos::new(1, 2), Terrain::Ford);
        map.set(Pos::new(4, 4), Terrain::Brook);
        let mut w = World::empty(Calendar::new(10, 100).unwrap(), map); // 1000 ticks per day
        w.spawn_body(Pos::new(1, 1));
        w.spawn_body(Pos::new(4, 4));
        let mut events = Vec::new();
        w.advance(600, &rules(), &mut events); // thirst 60
        assert_eq!(condition(&w).thirst.points(), 60);
        let drink = |w: &mut World, at: Pos, events: &mut Vec<Event>| {
            events.clear();
            w.queue(Intention::Drink {
                body: BodyId(1),
                at,
            });
            w.step(&rules(), events);
        };
        // At the river beside it: thirst gone, told to the pilot at once.
        drink(&mut w, Pos::new(2, 1), &mut events);
        assert_eq!(condition(&w).thirst.points(), 0);
        assert!(events.contains(&Event::BodyDrank {
            body: BodyId(1),
            at: Pos::new(2, 1),
        }));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ConditionChanged { body: BodyId(1), summary } if summary.2 == 0
        )));
        // Standing in a brook, one drinks where one stands.
        events.clear();
        w.queue(Intention::Drink {
            body: BodyId(2),
            at: Pos::new(4, 4),
        });
        w.step(&rules(), &mut events);
        let second = w.body(BodyId(2)).unwrap().condition();
        assert_eq!(second.thirst.points(), 0);
        // At a ford, and asleep: it wakes to drink.
        w.advance(300, &rules(), &mut events);
        w.queue(Intention::Sleep { body: BodyId(1) });
        w.step(&rules(), &mut events);
        drink(&mut w, Pos::new(1, 2), &mut events);
        assert_eq!(condition(&w).thirst.points(), 0);
        assert!(!condition(&w).asleep);
        // A brook is running water too, but this one is out of reach; the
        // grass is no water; another body is unknown.
        w.advance(300, &rules(), &mut events);
        for (body, at, reason) in [
            (BodyId(1), Pos::new(4, 4), Refusal::OutOfReach),
            (BodyId(1), Pos::new(0, 0), Refusal::NotWater),
            (BodyId(1), Pos::new(1, 1), Refusal::NotWater),
            (BodyId(9), Pos::new(2, 1), Refusal::Unknown),
        ] {
            events.clear();
            w.queue(Intention::Drink { body, at });
            w.step(&rules(), &mut events);
            assert!(
                events.contains(&Event::DrinkRefused { body, at, reason }),
                "{at:?}: {reason:?}"
            );
            assert_eq!(condition(&w).thirst.points(), 30, "still thirsty");
        }
    }

    #[test]
    fn summer_days_are_longer_than_winter_days() {
        // 1000 ticks a day, 8 days a year: two days a season.
        let calendar = Calendar::new(10, 100).unwrap().with_cycle(8, 1).unwrap();
        let mut w = World::empty(calendar, Map::filled(4, 4, Terrain::Grass));
        let mut events = Vec::new();
        let mut nightfall = BTreeMap::new();
        let mut seasons = Vec::new();
        for _ in 0..8 * 1000 {
            events.clear();
            w.step(&rules(), &mut events);
            for e in &events {
                match e {
                    Event::NightFell { .. } => {
                        nightfall.insert(w.time().season, w.time().tick_of_day);
                    }
                    Event::SeasonStarted { year, season } => seasons.push((*year, *season)),
                    _ => {}
                }
            }
        }
        let needs = &rules().needs.night_from_percent;
        for season in Season::ALL {
            assert_eq!(
                nightfall[&season],
                u64::from(needs.get(season)) * 10,
                "{season:?}"
            );
        }
        assert!(nightfall[&Season::Summer] > nightfall[&Season::Spring]);
        assert!(nightfall[&Season::Winter] < nightfall[&Season::Autumn]);
        // Each season told as it starts at dawn, and the next year's
        // spring; the world's first spring began with it, untold.
        assert_eq!(
            seasons,
            [
                (1, Season::Summer),
                (1, Season::Autumn),
                (1, Season::Winter),
                (2, Season::Spring)
            ]
        );
    }

    #[test]
    fn a_thing_lying_is_gone_after_the_journees_its_material_lasts() {
        // 7 December 2026: scavengers and rot take a corpse in the
        // journées of its material's `gone_days` (three in the content);
        // a branch made so here, a flint that lasts beside it.
        let mut w = fed_world();
        let mut rules = without_thirst();
        let branch = rules.material_index("branch").unwrap();
        rules.materials[branch].gone_days = 3;
        let per_day = w.calendar().ticks_per_day();
        let rotting = w.spawn_item("branch", 1_500, Pos::new(2, 2));
        let flint = w.spawn_item("flint", 400, Pos::new(2, 3));
        w.advance(3 * per_day - 1, &rules, &mut Vec::new());
        assert!(w.item(rotting).is_some(), "still lying");
        let mut events = Vec::new();
        w.advance(per_day, &rules, &mut events);
        assert!(w.item(rotting).is_none(), "gone");
        assert!(events.iter().any(|e| matches!(e,
            Event::ItemRemoved { item, at, .. } if *item == rotting && *at == Pos::new(2, 2))));
        assert!(w.item(flint).is_some(), "a stone lasts");
    }

    #[test]
    fn a_world_given_its_content_reads_only_what_may_rot_and_rots_it_the_same() {
        // Keep what is read (7 December 2026): the dawn's rot reads the
        // items kept apart as their material goes, not every item.
        let mut rules = without_thirst();
        rules.materials = Content::from_ron(
            include_str!("../../../content/materials.ron"),
            crate::content::SAMPLE_SPAWNS,
            crate::content::SAMPLE_MOVEMENT,
            crate::content::SAMPLE_NEEDS,
        )
        .unwrap()
        .materials;
        let mut w = fed_world();
        w.take_content(&rules);
        let flint = w.spawn_item("flint", 400, Pos::new(2, 3));
        let mut events = Vec::new();
        w.die(BodyId(1), Death::Starved, &rules, &mut events);
        let corpse = events
            .iter()
            .find_map(|e| match e {
                Event::BodyDied { corpse, .. } => Some(*corpse),
                _ => None,
            })
            .unwrap();
        assert_eq!(w.perishing.iter().copied().collect::<Vec<_>>(), [corpse]);
        let per_day = w.calendar().ticks_per_day();
        w.advance(3 * per_day + 1, &rules, &mut Vec::new());
        assert!(w.item(corpse).is_none(), "the flesh gone");
        assert!(w.perishing.is_empty());
        assert!(w.item(flint).is_some(), "a stone lasts");
    }

    #[test]
    fn a_corpse_rots_in_three_journees_and_its_bones_weather_away_a_cycle_after_the_death() {
        // 7 December 2026: the content's corpse lasts three journées
        // (Reeves 2009); the dead is still seen lying there, as bones
        // (Behrensmeyer 1978), until a cycle after the death.
        let mut w = fed_world();
        let mut rules = without_thirst();
        rules.materials = Content::from_ron(
            include_str!("../../../content/materials.ron"),
            crate::content::SAMPLE_SPAWNS,
            crate::content::SAMPLE_MOVEMENT,
            crate::content::SAMPLE_NEEDS,
        )
        .unwrap()
        .materials;
        assert_eq!(rules.material("corpse").unwrap().gone_days, 3);
        let per_day = w.calendar().ticks_per_day();
        let mut events = Vec::new();
        w.die(BodyId(1), Death::Starved, &rules, &mut events);
        let corpse = events
            .iter()
            .find_map(|e| match e {
                Event::BodyDied { corpse, .. } => Some(*corpse),
                _ => None,
            })
            .unwrap();
        assert_eq!(w.lying_dead(BodyId(1), corpse), Some(Pos::new(1, 1)));
        w.advance(3 * per_day + 1, &rules, &mut Vec::new());
        assert!(w.item(corpse).is_none(), "the flesh gone");
        assert_eq!(
            w.lying_dead(BodyId(1), corpse),
            Some(Pos::new(1, 1)),
            "its bones"
        );
        assert_eq!(w.lying_dead(BodyId(2), ItemId(999)), None);
        let cycle = u64::from(w.calendar().days_per_cycle());
        assert_eq!(
            u64::from(rules.material("corpse").unwrap().bones_days(64)),
            64,
            "a cycle of the content's calendar"
        );
        w.advance((cycle - 4) * per_day, &rules, &mut Vec::new());
        assert_eq!(
            w.lying_dead(BodyId(1), corpse),
            Some(Pos::new(1, 1)),
            "still"
        );
        w.advance(per_day + 1, &rules, &mut Vec::new());
        assert_eq!(w.lying_dead(BodyId(1), corpse), None, "weathered away");
        assert!(w.remains.is_empty(), "and no entry left");
    }

    #[test]
    fn hunger_has_two_signals_the_days_fading_in_a_fast_exhaustion_rising_and_strength_from_thin() {
        // Lot S2 (16 December 2026): the liver feeds the brain and empties
        // without food; with it empty, what the body burns raises its
        // ketosis, which stills the pressing hunger; exhaustion is the
        // share of the fat spent; the pace is whole above thin, then falls
        // in a straight line through the point of weakness. Felt hunger
        // (23 December 2026): the pressing hunger follows what the liver
        // lacks, apart from the appetite (before, the test asserted the
        // gauge felt whole). The sample: 825 kJ a day, a reserve of 3,300
        // (four days); a liver of 400 kJ that empties in a day, a straight
        // line; ketosis whole after one day of need burnt with the liver
        // empty.
        let mut w = fed_world();
        let mut rules = without_thirst();
        rules.needs.cold_per_day_at_night = 0;
        rules.needs.liver_kj = 400;
        rules.needs.liver_empties = vec![(24, 1000)];
        rules.needs.ketosis_days = 1;
        let n = rules.needs.clone();
        let mut events = Vec::new();
        w.advance(500, &rules, &mut events);
        let c = condition(&w);
        assert_eq!(c.sugar_lack_j, c.liver_j(&n) / 2, "half its liver drawn");
        assert_eq!(c.ketosis, 0);
        assert!(
            (45_000..=55_000).contains(&c.hunger_felt(&n)),
            "half its liver lacking presses half, the body clock's part aside: {}",
            c.hunger_felt(&n)
        );
        assert!(c.hunger.points() > 0, "its appetite apart");
        w.advance(500, &rules, &mut events);
        assert_eq!(
            condition(&w).sugar_lack_j,
            condition(&w).liver_j(&n),
            "empty"
        );
        w.advance(500, &rules, &mut events);
        let c = condition(&w);
        assert!((400_000..=600_000).contains(&c.ketosis), "{}", c.ketosis);
        assert!(
            (60_000..=80_000).contains(&c.hunger_felt(&n)),
            "fading: {}",
            c.hunger_felt(&n)
        );
        assert_eq!(c.fat_pace_percent(&n), 100, "not yet thin");
        w.advance(500, &rules, &mut events);
        let c = condition(&w);
        assert_eq!(c.ketosis, 1_000_000, "whole");
        assert!(
            (45_000..=56_000).contains(&c.hunger_felt(&n)),
            "the pressing hunger dulled to its floor, never gone: {}",
            c.hunger_felt(&n)
        );
        assert!(c.hunger.points() > 0, "though it could eat");
        assert_eq!(c.exhaustion_felt(&n), 50_000, "half its fat spent");
        assert_eq!(c.fat_pace_percent(&n), 100, "at thin, whole");
        w.advance(1_200, &rules, &mut events);
        let c = condition(&w);
        assert_eq!(c.exhaustion_felt(&n), 80_000);
        assert_eq!(c.fat_pace_percent(&n), n.weak_pace_percent, "at a fifth");
        // Food in its gut fills its liver; the sugar back stills its
        // ketosis.
        rules.needs.gut_kj_per_hour = 400;
        w.bodies[0].condition.gut_j = 100_000;
        w.advance(20, &rules, &mut events);
        let c = condition(&w);
        assert_eq!(c.gut_j, 0);
        assert!(c.sugar_lack_j < c.liver_j(&n));
        assert!(
            u64::from(c.ketosis) <= 1_000_000 * c.sugar_lack_j / c.liver_j(&n),
            "never more than its liver's empty share"
        );
        assert!(c.hunger_felt(&n) > 0, "hungry again");
    }

    #[test]
    fn starving_drains_vitality_and_kills_leaving_a_corpse() {
        let mut w = fed_world();
        let mut events = Vec::new();
        let rules = without_thirst;
        // Four days to spend the reserve (3,300 kJ at 825 a day), then a
        // day on nothing to die.
        w.advance(4_100, &rules(), &mut events);
        assert_eq!(condition(&w).deficit_j, rules().needs.reserve_j(), "spent");
        assert_eq!(condition(&w).hunger.points(), 100);
        // Four nights outside have cost vitality, but not life.
        assert!(condition(&w).vitality.points() > 0);
        events.clear();
        w.advance(1_000, &rules(), &mut events);
        assert!(w.body(BodyId(1)).is_none(), "dead and gone");
        let died = events.iter().find_map(|e| match e {
            Event::BodyDied {
                body,
                cause,
                at,
                corpse,
            } => Some((*body, *cause, *at, *corpse)),
            _ => None,
        });
        let (body, cause, at, corpse) = died.expect("a death event");
        assert_eq!(
            (body, cause, at),
            (BodyId(1), Death::Starved, Pos::new(1, 1))
        );
        assert!(
            w.items()
                .any(|i| i.id() == corpse && i.material() == "corpse")
        );
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::ItemAdded { item, .. } if *item == corpse))
        );
        // Nothing more happens to a dead body.
        events.clear();
        w.advance(10, &rules(), &mut events);
        assert_eq!(events, Vec::new());
    }

    #[test]
    fn sleeping_stops_a_walk_and_any_act_wakes() {
        let mut w = fed_world();
        let mut events = Vec::new();
        w.advance(100, &rules(), &mut events); // a little tired: sleep holds
        go(&mut w, Pos::new(3, 3));
        w.step(&rules(), &mut events);
        w.queue(Intention::Sleep { body: BodyId(1) });
        w.step(&rules(), &mut events);
        assert!(condition(&w).asleep);
        assert!(!w.body(BodyId(1)).unwrap().is_walking());
        assert!(events.iter().any(|e| matches!(
            e,
            Event::BodyStopped {
                body: BodyId(1),
                ..
            }
        )));
        go(&mut w, Pos::new(0, 0));
        w.step(&rules(), &mut events);
        assert!(!condition(&w).asleep, "walking wakes");
        assert!(w.body(BodyId(1)).unwrap().is_walking());
    }

    fn pick(w: &mut World, item: ItemId, events: &mut Vec<Event>) {
        w.queue(Intention::PickUp {
            body: BodyId(1),
            item,
        });
        w.step(&rules(), events);
    }

    #[test]
    fn the_chunk_version_bumps_on_drop_as_on_take() {
        // D4: the one version a chunk frame carries moves with anything
        // the frame shows, an item dropped as an item taken, and each
        // event tells the version right after it.
        let mut w = fed_world();
        let mut events = Vec::new();
        let flint = w.spawn_item("flint", 400, Pos::new(2, 2));
        let chunk = Pos::new(2, 2).chunk();
        let laid = w.chunk_version(chunk);
        assert!(laid > 0, "an item laid is a change");
        pick(&mut w, flint, &mut events);
        let taken = w.chunk_version(chunk);
        assert!(taken > laid, "taking bumps the version");
        assert!(events.contains(&Event::ItemRemoved {
            item: flint,
            at: Pos::new(2, 2),
            version: taken,
            by: Some(BodyId(1)),
        }));
        events.clear();
        w.queue(Intention::Drop {
            body: BodyId(1),
            item: flint,
        });
        w.step(&rules(), &mut events);
        let at = w.item(flint).unwrap().pos().unwrap();
        let dropped = w.chunk_version(at.chunk());
        assert!(
            events.contains(&Event::ItemAdded {
                item: flint,
                material: "flint".to_owned(),
                mass_g: 400,
                at,
                version: dropped,
                by: Some(BodyId(1)),
            }),
            "{events:?}"
        );
        assert_eq!(at.chunk(), chunk, "a map of one chunk");
        assert!(dropped > taken, "dropping bumps the version");
    }

    #[test]
    fn picking_up_carries_an_item_and_puts_the_first_in_hand() {
        let mut w = fed_world();
        let mut events = Vec::new();
        let flint = w.spawn_item("flint", 400, Pos::new(2, 2)); // within reach
        let branch = w.spawn_item("branch", 1500, Pos::new(1, 2));
        let far = w.spawn_item("branch", 1500, Pos::new(3, 3));
        pick(&mut w, flint, &mut events);
        let body = w.body(BodyId(1)).unwrap();
        assert_eq!(body.held(), Some(flint), "the first item goes in hand");
        assert_eq!(
            w.item(flint).unwrap().place(),
            Place::Carried { body: BodyId(1) }
        );
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ItemRemoved { item, at, .. } if *item == flint && *at == Pos::new(2, 2)
        )));
        assert!(events.contains(&Event::BodyHolds {
            body: BodyId(1),
            item: Some(flint)
        }));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::InventoryChanged { body: BodyId(1), held: Some(f), load_g: 400, capacity_g: 20000, .. } if *f == flint
        )));
        assert_eq!(
            w.items_within_reach(Pos::new(1, 1)).len(),
            1,
            "only the branch is left on the ground nearby"
        );

        events.clear();
        pick(&mut w, branch, &mut events);
        pick(&mut w, far, &mut events);
        let body = w.body(BodyId(1)).unwrap();
        assert_eq!(body.carried(), &[branch], "the second item is carried");
        assert!(events.contains(&Event::ActRefused {
            body: BodyId(1),
            act: ItemAct::PickUp,
            item: far,
            reason: Refusal::OutOfReach,
        }));
        assert_eq!(w.load_g(body), 1900);
    }

    #[test]
    fn the_timeline_of_a_walk_is_where_the_world_has_the_body_tick_by_tick() {
        // Grass, then forest (slower), then grass, on a walk with a turn.
        let mut map = Map::filled(16, 8, Terrain::Grass);
        for x in 5..9 {
            for y in 0..8 {
                map.set(Pos::new(x, y), Terrain::Forest);
            }
        }
        let mut w = World::empty(Calendar::new(10, 100).unwrap(), map);
        w.spawn_body(Pos::new(0, 0));
        let rules = rules();
        let mut events = Vec::new();
        go(&mut w, Pos::new(12, 4));
        w.step(&rules, &mut events);
        let timeline = w.walk_timeline(BodyId(1), &rules);
        let (start, now) = (w.body(BodyId(1)).unwrap().at(), w.tick().0);
        assert!(timeline.len() >= 3, "the pace changes twice: {timeline:?}");
        assert!(
            timeline.windows(2).all(|p| p[0].1 < p[1].1),
            "in time order"
        );
        assert_eq!(timeline.last().unwrap().0, Pos::new(12, 4).centre());
        // Moved by time between the points, the body is where the world
        // has it at every tick, within a tick's walk.
        let shown = |tick: u64| {
            let (mut from, mut from_tick) = (start, now);
            for &(to, at) in &timeline {
                if tick < at {
                    #[allow(
                        clippy::cast_precision_loss,
                        reason = "small counts and coordinates, far below the float precision limit"
                    )]
                    let f = (tick - from_tick) as f64 / (at - from_tick) as f64;
                    return (
                        f64::from(from.x) + f64::from(to.x - from.x) * f,
                        f64::from(from.y) + f64::from(to.y - from.y) * f,
                    );
                }
                (from, from_tick) = (to, at);
            }
            (f64::from(from.x), f64::from(from.y))
        };
        loop {
            let tick = w.tick().0;
            let at = w.body(BodyId(1)).unwrap().at();
            let (x, y) = shown(tick);
            let (dx, dy) = (x - f64::from(at.x), y - f64::from(at.y));
            assert!(
                dx * dx + dy * dy <= 150.0 * 150.0,
                "({dx}, {dy}) mm off at tick {tick}"
            );
            if !w.body(BodyId(1)).unwrap().is_walking() {
                assert_eq!(tick, timeline.last().unwrap().1, "it stops on time");
                break;
            }
            w.step(&rules, &mut events);
        }
    }

    #[test]
    fn too_heavy_a_load_is_refused_and_a_load_slows_the_walk() {
        let mut w = fed_world();
        let mut events = Vec::new();
        // Thirteen branches of 1.5 kg fit in 20 kg; the fourteenth does not.
        let branches: Vec<ItemId> = (0..15)
            .map(|_| w.spawn_item("branch", 1500, Pos::new(1, 1)))
            .collect();
        for item in &branches {
            pick(&mut w, *item, &mut events);
        }
        let body = w.body(BodyId(1)).unwrap();
        assert_eq!(
            body.inventory().count(),
            13,
            "19.5 kg: one more would make 21"
        );
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ActRefused {
                act: ItemAct::PickUp,
                reason: Refusal::TooHeavy,
                ..
            }
        )));
        // At 19.5 of 20 kg the walk is nearly at 60 %: two tiles take 23 ticks, not 14.
        go(&mut w, Pos::new(3, 1));
        events.clear();
        let took = until_stopped(&mut w, &mut events);
        assert!((22..=24).contains(&took), "{took} ticks");
    }

    #[test]
    fn holding_stowing_dropping_and_eating_what_is_carried() {
        let mut w = fed_world();
        let mut events = Vec::new();
        w.advance(500, &rules(), &mut events); // hungry enough to notice eating
        let flint = w.spawn_item("flint", 400, Pos::new(1, 1));
        let berries = w.spawn_item("berries", 100, Pos::new(1, 1));
        pick(&mut w, flint, &mut events);
        pick(&mut w, berries, &mut events);
        let body = w.body(BodyId(1)).unwrap();
        assert_eq!((body.held(), body.carried()), (Some(flint), &[berries][..]));

        // Hold the berries: the flint goes among the carried.
        events.clear();
        w.queue(Intention::Hold {
            body: BodyId(1),
            item: berries,
        });
        w.step(&rules(), &mut events);
        let body = w.body(BodyId(1)).unwrap();
        assert_eq!((body.held(), body.carried()), (Some(berries), &[flint][..]));
        assert!(events.contains(&Event::BodyHolds {
            body: BodyId(1),
            item: Some(berries)
        }));

        // Stow them: nothing in hand.
        w.queue(Intention::Stow {
            body: BodyId(1),
            item: berries,
        });
        w.step(&rules(), &mut events);
        let body = w.body(BodyId(1)).unwrap();
        assert_eq!((body.held(), body.carried()), (None, &[flint, berries][..]));

        // Eat the carried berries: gone, hunger relieved, nothing on the ground.
        let hunger_before = condition(&w).hunger.points();
        events.clear();
        let made = w.item(berries).unwrap().made();
        w.queue(Intention::Eat {
            body: BodyId(1),
            item: berries,
        });
        w.step(&rules(), &mut events);
        assert!(w.item(berries).is_none());
        assert_eq!(condition(&w).hunger.points(), hunger_before - 10);
        assert!(events.contains(&Event::BodyAte {
            made,
            body: BodyId(1),
            item: berries,
            material: "berries".to_owned(),
            grams: 100,
            energy_kj: 250,
        }));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::ItemRemoved { .. })),
            "it was not on the ground"
        );

        // Drop the flint: on the body's tile, out of the inventory.
        events.clear();
        w.queue(Intention::Drop {
            body: BodyId(1),
            item: flint,
        });
        w.step(&rules(), &mut events);
        assert_eq!(
            w.item(flint).unwrap().place(),
            Place::Ground {
                pos: Pos::new(1, 1)
            }
        );
        assert_eq!(w.body(BodyId(1)).unwrap().inventory().count(), 0);
        assert!(events.iter().any(
            |e| matches!(e, Event::ItemAdded { item, at, .. } if *item == flint && *at == Pos::new(1, 1))
        ));
        // Dropping it again, or stowing what is not in hand, is refused.
        events.clear();
        w.queue(Intention::Drop {
            body: BodyId(1),
            item: flint,
        });
        w.queue(Intention::Stow {
            body: BodyId(1),
            item: flint,
        });
        w.queue(Intention::Hold {
            body: BodyId(1),
            item: ItemId(999),
        });
        w.step(&rules(), &mut events);
        for (act, item, reason) in [
            (ItemAct::Drop, flint, Refusal::NotCarried),
            (ItemAct::Stow, flint, Refusal::NotCarried),
            (ItemAct::Hold, ItemId(999), Refusal::Unknown),
        ] {
            assert!(events.contains(&Event::ActRefused {
                body: BodyId(1),
                act,
                item,
                reason
            }));
        }
    }

    #[test]
    fn a_dead_body_drops_what_it_carried() {
        let mut w = fed_world();
        let mut events = Vec::new();
        let flint = w.spawn_item("flint", 400, Pos::new(1, 1));
        pick(&mut w, flint, &mut events);
        w.advance(4_200, &rules(), &mut events); // starves
        assert!(w.body(BodyId(1)).is_none());
        assert_eq!(
            w.item(flint).unwrap().place(),
            Place::Ground {
                pos: Pos::new(1, 1)
            }
        );
    }

    #[test]
    fn the_bodies_within_a_square_are_those_a_look_at_every_body_finds() {
        let map = Map::filled(160, 160, Terrain::Grass);
        let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        let mut roll: u64 = 3;
        let mut next = |n: u64| {
            roll = roll
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            i32::try_from((roll >> 33) % n).expect("small")
        };
        for _ in 0..120 {
            let at = Pos::new(next(160), next(160));
            w.spawn_body(at);
        }
        for _ in 0..400 {
            let (at, tiles) = (Pos::new(next(200) - 20, next(200) - 20), next(70));
            let every: Vec<BodyId> = w
                .bodies()
                .iter()
                .filter(|b| (b.pos().x - at.x).abs() <= tiles && (b.pos().y - at.y).abs() <= tiles)
                .map(Body::id)
                .collect();
            let found: Vec<BodyId> = w.bodies_within(at, tiles).iter().map(|b| b.id).collect();
            assert_eq!(found, every, "{at:?} within {tiles}");
        }
    }

    #[test]
    fn bodies_are_found_by_id_and_by_chunk() {
        // Bodies across chunks, found by id and by the chunk they stand
        // in; a walk over a chunk's edge, a teleport and a death move
        // them; a world read back knows the same.
        let map = Map::filled(96, 96, Terrain::Grass);
        let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        let a = w.spawn_body(Pos::new(5, 5));
        let b = w.spawn_body(Pos::new(40, 5));
        let c = w.spawn_body(Pos::new(41, 6));
        assert_eq!(w.body(b).map(Body::id), Some(b));
        assert_eq!(w.body(BodyId(9)), None);
        let ids = |w: &World, x, y| -> Vec<BodyId> {
            w.bodies_in(ChunkPos::new(x, y))
                .iter()
                .map(|b| b.id)
                .collect()
        };
        assert_eq!(ids(&w, 0, 0), vec![a]);
        assert_eq!(ids(&w, 1, 0), vec![b, c]);
        assert_eq!(ids(&w, 2, 0), vec![]);
        let mut events = Vec::new();
        w.queue(Intention::move_to(a, Pos::new(34, 5)));
        for _ in 0..200 {
            w.step(&rules(), &mut events);
            if !w.body(a).unwrap().is_walking() {
                break;
            }
        }
        assert_eq!(w.body(a).unwrap().pos(), Pos::new(34, 5));
        assert_eq!(ids(&w, 0, 0), vec![]);
        assert_eq!(ids(&w, 1, 0), vec![a, b, c]);
        w.queue(Intention::Teleport {
            body: c,
            target: Pos::new(70, 70),
        });
        w.step(&rules(), &mut events);
        assert_eq!(ids(&w, 2, 2), vec![c]);
        assert_eq!(ids(&w, 1, 0), vec![a, b]);
        w.die(b, Death::Starved, &rules(), &mut events);
        assert_eq!(w.body(b), None);
        assert_eq!(ids(&w, 1, 0), vec![a]);
        assert_eq!(w.body(c).map(Body::id), Some(c));
        let back: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        assert_eq!(ids(&back, 1, 0), vec![a]);
        assert_eq!(ids(&back, 2, 2), vec![c]);
        assert_eq!(back.body(c), w.body(c));
        assert_eq!(back.bodies(), w.bodies());
    }

    #[test]
    fn pending_intentions_are_not_serialized_but_routes_are() {
        let mut w = open_field();
        go(&mut w, Pos::new(3, 3));
        w.step(&rules(), &mut Vec::new());
        w.queue(Intention::move_to(BodyId(1), Pos::new(5, 5)));
        let text = serde_json::to_string(&w).unwrap();
        let back: World = serde_json::from_str(&text).unwrap();
        assert_eq!(back.pending, Vec::new());
        assert_eq!(back.bodies(), w.bodies());
        assert!(back.body(BodyId(1)).unwrap().is_walking());
        assert_eq!(back.map(), w.map());
        assert_eq!(
            back.items().collect::<Vec<_>>(),
            w.items().collect::<Vec<_>>()
        );
    }

    #[test]
    fn items_are_found_by_id_and_by_chunk_and_the_load_is_kept() {
        // Stored items found by id and by the chunk they lie in; taking,
        // stowing, holding, dropping and eating keep the chunks and the
        // body's weighed load right; a world read back knows the chunks,
        // and the content gives it the loads again.
        let rules = rules();
        let map = Map::filled(96, 96, Terrain::Grass);
        let mut w = World::empty(Calendar::new(1, 1_000_000).unwrap(), map);
        let body = w.spawn_body(Pos::new(5, 5));
        let flint = w.spawn_item("flint", 400, Pos::new(5, 6));
        let branch = w.spawn_item("branch", 1500, Pos::new(6, 5));
        let far = w.spawn_item("flint", 400, Pos::new(40, 40));
        let ids = |w: &World, x, y| -> Vec<ItemId> {
            w.items_in(ChunkPos::new(x, y))
                .iter()
                .map(Item::id)
                .collect()
        };
        let load = |w: &World| w.body(body).expect("body").load_g();
        let branch_g = rules.material("branch").expect("branch").mass_g();
        assert_eq!(w.item(far).map(Item::id), Some(far));
        assert_eq!(w.item(ItemId(99)), None);
        assert_eq!(ids(&w, 0, 0), vec![flint, branch]);
        assert_eq!(ids(&w, 1, 1), vec![far]);
        assert_eq!(ids(&w, 2, 2), vec![]);
        assert_eq!(load(&w), 0);
        let mut events = Vec::new();
        let mut act = |w: &mut World, intention: Intention| {
            w.queue(intention);
            w.step(&rules, &mut events);
        };
        act(&mut w, Intention::PickUp { body, item: flint });
        assert_eq!(ids(&w, 0, 0), vec![branch]);
        assert_eq!(load(&w), 400);
        act(&mut w, Intention::PickUp { body, item: branch });
        assert_eq!(ids(&w, 0, 0), vec![]);
        assert_eq!(load(&w), 400 + branch_g);
        act(&mut w, Intention::Stow { body, item: flint });
        assert_eq!(load(&w), 400 + branch_g);
        act(&mut w, Intention::Hold { body, item: branch });
        assert_eq!(load(&w), 400 + branch_g);
        act(&mut w, Intention::Drop { body, item: flint });
        assert_eq!(ids(&w, 0, 0), vec![flint]);
        assert_eq!(load(&w), branch_g);
        let berries = w.spawn_item("berries", 100, Pos::new(5, 5));
        act(
            &mut w,
            Intention::PickUp {
                body,
                item: berries,
            },
        );
        assert_eq!(load(&w), branch_g + 100);
        // Hungry enough to eat them.
        let index = w.index_of(body).unwrap();
        w.bodies[index].condition.deficit_j = 1_000_000;
        act(
            &mut w,
            Intention::Eat {
                body,
                item: berries,
            },
        );
        assert_eq!(load(&w), branch_g);
        assert_eq!(w.item(berries), None);
        assert_eq!(ids(&w, 0, 0), vec![flint]);
        let mut back: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        assert_eq!(ids(&back, 0, 0), vec![flint]);
        assert_eq!(ids(&back, 1, 1), vec![far]);
        assert_eq!(load(&back), 0, "derived, not stored");
        back.take_content(&rules);
        assert_eq!(load(&back), branch_g);
        assert_eq!(back.item(branch), w.item(branch));
        w.die(body, Death::Starved, &rules, &mut events);
        assert_eq!(ids(&w, 0, 0).len(), 3, "the flint, the branch, the corpse");
        assert!(
            w.items_in(ChunkPos::new(0, 0))
                .iter()
                .all(|i| i.pos().is_some())
        );
    }
    /// The sample rules with the repository's kinds of tree, and its
    /// materials, which hold the birch's bark (D57).
    fn wooded_rules() -> Content {
        Content::from_ron(
            include_str!("../../../content/materials.ron"),
            content::SAMPLE_SPAWNS,
            content::SAMPLE_MOVEMENT,
            content::SAMPLE_NEEDS,
        )
        .expect("repository materials parse")
        .with_species(include_str!("../../../content/species.ron"))
        .expect("species.ron parses")
    }

    /// The small valley with its trees, body 1 born at the camp.
    fn wooded_world() -> World {
        let mut world =
            World::with_valley(Calendar::new(10, 1_000_000).unwrap(), &wooded_rules(), 768);
        world.spawn_at_camp().expect("grass by the camp");
        world
    }

    /// Does any segment of `route`, from `from`, enter one of `tiles`?
    fn route_enters(from: FinePos, route: &[FinePos], tiles: &[Pos]) -> bool {
        let mut at = from;
        route.iter().any(|&next| {
            let hit = tiles.iter().any(|&t| map::enters(at, next, t));
            at = next;
            hit
        })
    }

    /// How deep `at` stands inside `tile`, in millimetres from its
    /// nearest edge; 0 outside it.
    fn depth_in(at: FinePos, tile: Pos) -> i32 {
        if at.tile() != tile {
            return 0;
        }
        let (x0, y0) = (tile.x * MM_PER_TILE, tile.y * MM_PER_TILE);
        (at.x - x0)
            .min(x0 + MM_PER_TILE - at.x)
            .min(at.y - y0)
            .min(y0 + MM_PER_TILE - at.y)
    }

    /// The chunks of a world's map, row by row.
    fn every_chunk(w: &World) -> Vec<ChunkPos> {
        let wide = i32::try_from(w.map().chunks_wide()).expect("small");
        let high = i32::try_from(w.map().chunks_high()).expect("small");
        (0..high)
            .flat_map(|y| (0..wide).map(move |x| ChunkPos::new(x, y)))
            .collect()
    }

    /// The tiles of `chunk` and of the chunks around it.
    fn tiles_around(chunk: ChunkPos) -> Vec<Pos> {
        let origin = chunk.origin();
        let side = i32::try_from(CHUNK_SIZE).expect("small");
        (origin.y - side..origin.y + 2 * side)
            .flat_map(|y| (origin.x - side..origin.x + 2 * side).map(move |x| Pos::new(x, y)))
            .collect()
    }

    /// The chunk of `w` with the most trunks.
    fn densest_woods(w: &World) -> ChunkPos {
        every_chunk(w)
            .into_iter()
            .max_by_key(|&c| w.trees_in(c).len())
            .expect("chunks")
    }

    /// The straight step (gathering by patch, lot 1, 7 December 2026) is
    /// the way the search and its pull find, to the millimetre, wherever
    /// it is taken: bodies standing anywhere in their tile, in the valley's
    /// meadows, along its woods, lone trees and waters, skirting or not.
    #[test]
    fn the_straight_step_is_the_searched_way_to_the_millimetre() {
        let w = wooded_world();
        let rules = wooded_rules();
        let cost = |t: Terrain| rules.movement.cost(t);
        let cheapest = Terrain::ALL.iter().filter_map(|t| cost(*t)).min();
        let (wide, high) = (
            i32::try_from(w.map().width()).expect("small"),
            i32::try_from(w.map().height()).expect("small"),
        );
        let mut roll: u64 = 11;
        let mut next = |n: i32| {
            roll = roll
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            i32::try_from((roll >> 33) % u64::try_from(n).expect("positive")).expect("small")
        };
        let lookup = w.trunks();
        let plain = |p: Pos| w.map().get(p).and_then(cost) == cheapest && !lookup.blocks(p);
        // The trunks standing on the cheapest ground: lone trees, the woods'
        // edges. Half the walks set off beside one of them.
        let lone: Vec<Pos> = every_chunk(&w)
            .into_iter()
            .flat_map(|c| {
                w.trees_in(c)
                    .iter()
                    .map(|t| t.at.tile())
                    .collect::<Vec<_>>()
            })
            .filter(|&p| w.map().get(p).and_then(cost) == cheapest)
            .collect();
        assert!(lone.len() > 50, "{} lone trunks", lone.len());
        let (mut taken, mut beside, mut dearer) = (0, 0, 0);
        for i in 0..100_000 {
            let tile = if i % 2 == 0 {
                let trunk = lone[usize::try_from(next(i32::try_from(lone.len()).expect("small")))
                    .expect("small")];
                Pos::new(trunk.x + next(13) - 6, trunk.y + next(13) - 6)
            } else {
                Pos::new(next(wide), next(high))
            };
            let from = FinePos::new(
                tile.x * MM_PER_TILE + next(MM_PER_TILE),
                tile.y * MM_PER_TILE + next(MM_PER_TILE),
            );
            let target = Pos::new(tile.x + next(37) - 18, tile.y + next(37) - 18);
            let sight = i32::try_from(w.sight_tiles_at(tile, &rules)).expect("small");
            let Some((step, _)) = w.straight_step(from, target, sight, &rules) else {
                continue;
            };
            taken += 1;
            let went = [tile];
            let (skirted, went): (Skirted, &[Pos]) = match i % 3 {
                0 => (Skirted::Not, &[]),
                1 => (Skirted::Along, &went),
                _ => (Skirted::Beyond, &went),
            };
            let searched = w
                .plan_searched((from, skirted, went), target, sight, &rules)
                .0;
            assert_eq!(
                format!("{step:?}"),
                format!("{searched:?}"),
                "{from:?} to {target:?}"
            );
            // On dearer ground than the cheapest, or something else than
            // plain ground beside the line's box: a search could have gone
            // another way.
            let (x0, x1) = (tile.x.min(target.x) - 1, tile.x.max(target.x) + 1);
            let (y0, y1) = (tile.y.min(target.y) - 1, tile.y.max(target.y) + 1);
            if (y0..=y1).any(|y| (x0..=x1).any(|x| !plain(Pos::new(x, y)))) {
                beside += 1;
            }
            dearer += usize::from(!plain(target));
        }
        assert!(
            taken > 20_000 && beside > 5_000 && dearer > 2_000,
            "{taken} taken, {beside} beside, {dearer} on dearer ground"
        );
    }

    #[test]
    fn pulled_routes_never_cross_a_trunk_in_the_densest_woods() {
        let w = wooded_world();
        let rules = wooded_rules();
        let cost = |t: Terrain| rules.movement.cost(t);
        let chunk = densest_woods(&w);
        let trunks: Vec<Pos> = tiles_around(chunk)
            .into_iter()
            .filter(|&p| w.is_trunk(p))
            .collect();
        let open: Vec<Pos> = tiles_around(chunk)
            .into_iter()
            .filter(|&p| p.chunk() == chunk)
            .filter(|&p| w.map().get(p).and_then(cost).is_some() && !w.is_trunk(p))
            .collect();
        assert!(trunks.len() > 100, "dense woods: {} trunks", trunks.len());
        let lookup = w.trunks();
        let blocked = |p: Pos| lookup.blocks(p);
        let (mut found, mut blind_crossings) = (0, 0);
        let mut roll: u64 = 7;
        let mut next = |n: usize| {
            roll = roll
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(roll >> 33).expect("small") % n
        };
        for _ in 0..300 {
            let (a, b) = (open[next(open.len())], open[next(open.len())]);
            let Some(path) = w.map().path_around(a, b, (60, u32::MAX), cost, blocked) else {
                continue;
            };
            found += 1;
            assert!(path.iter().all(|&p| !blocked(p)), "{a:?} to {b:?}");
            let route = w.map().pull_around(a.centre(), &path, cost, blocked);
            assert!(
                !route_enters(a.centre(), &route, &trunks),
                "{a:?} to {b:?}: {route:?}"
            );
            let blind = w.map().pull(a.centre(), &path, cost);
            if route_enters(a.centre(), &blind, &trunks) {
                blind_crossings += 1;
            }
        }
        assert!(found > 250, "most pairs joined: {found}");
        assert!(
            blind_crossings > 0,
            "pulled blind, some would cross a trunk"
        );
    }

    #[test]
    fn a_body_walking_straight_at_a_lone_trunk_steps_round_it_and_arrives() {
        let mut w = wooded_world();
        let mut rules = wooded_rules();
        let open = |w: &World, p: Pos| {
            w.map()
                .get(p)
                .and_then(|t| rules.movement.cost(t))
                .is_some()
                && !w.is_trunk(p)
        };
        let lone = every_chunk(&w)
            .into_iter()
            .flat_map(|c| {
                w.trees_in(c)
                    .iter()
                    .map(|t| t.at.tile())
                    .collect::<Vec<_>>()
            })
            .find(|&t| {
                (-3..=3).all(|dy| {
                    (-8..=8).all(|dx| (dx, dy) == (0, 0) || open(&w, Pos::new(t.x + dx, t.y + dy)))
                })
            })
            .expect("a lone tree in the meadow");
        let (start, target) = (Pos::new(lone.x - 8, lone.y), Pos::new(lone.x + 8, lone.y));
        let mut events = Vec::new();
        w.queue(Intention::Teleport {
            body: BodyId(1),
            target: start,
        });
        w.advance(1, &rules, &mut events);
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), start);
        // No search: the body walks straight, as with none in sight.
        rules.movement.path_budget_tiles = 1;
        let route = first_route(&mut w, &rules, target);
        assert!(route.len() > 2, "a step aside and back: {route:?}");
        assert!(
            route
                .windows(2)
                .all(|p| p[1].x > p[0].x || (p[1].x == p[0].x && p[1].y != p[0].y)),
            "never a step back: {route:?}"
        );
        assert_eq!(route.last(), Some(&target.centre()));
        let mut events = Vec::new();
        for _ in 0..2000 {
            w.step(&rules, &mut events);
            let at = w.body(BodyId(1)).expect("body 1").at();
            assert!(depth_in(at, lone) <= 2, "into the trunk at {at:?}");
            if events.iter().any(|e| {
                matches!(
                    e,
                    Event::BodyStopped {
                        body: BodyId(1),
                        ..
                    }
                )
            }) {
                break;
            }
        }
        assert_eq!(w.body(BodyId(1)).expect("body 1").at(), target.centre());
    }

    #[test]
    fn a_walk_planned_again_is_read_back_until_a_tree_falls() {
        let mut w = wooded_world();
        let mut rules = wooded_rules();
        let open = |w: &World, p: Pos| {
            w.map()
                .get(p)
                .and_then(|t| rules.movement.cost(t))
                .is_some()
                && !w.is_trunk(p)
        };
        let (chunk, lone) = every_chunk(&w)
            .into_iter()
            .flat_map(|c| w.trees_in(c).iter().map(|t| (c, *t)).collect::<Vec<_>>())
            .find(|(_, t)| {
                let t = t.at.tile();
                (-3..=3).all(|dy| {
                    (-8..=8).all(|dx| (dx, dy) == (0, 0) || open(&w, Pos::new(t.x + dx, t.y + dy)))
                })
            })
            .expect("a lone tree in the meadow");
        let tile = lone.at.tile();
        let (start, target) = (Pos::new(tile.x - 8, tile.y), Pos::new(tile.x + 8, tile.y));
        let mut events = Vec::new();
        w.queue(Intention::Teleport {
            body: BodyId(1),
            target: start,
        });
        w.advance(1, &rules, &mut events);
        // No search: the body walks straight, stepping round the trunk.
        rules.movement.path_budget_tiles = 1;
        let index = w.index_of(BodyId(1)).expect("body 1");
        let sight = 20;
        let fresh = |w: &World| format!("{:?}", w.plan_walk(index, target, sight, &rules));
        let round = fresh(&w);
        assert_eq!(
            format!("{:?}", w.plan_kept(index, target, sight, &rules)),
            round
        );
        // Read back, the same plan and the same work.
        assert_eq!(
            format!("{:?}", w.plan_kept(index, target, sight, &rules)),
            round
        );
        // The tree felled, the way is planned again: straight on now.
        let mut changes = crate::changes::ChunkChanges {
            version: 3,
            ..Default::default()
        };
        changes.felled.insert(lone.key);
        w.restore_changes(chunk, changes);
        let straight = fresh(&w);
        assert_ne!(straight, round, "the trunk no longer stands in the way");
        assert_eq!(
            format!("{:?}", w.plan_kept(index, target, sight, &rules)),
            straight
        );
    }

    /// The ground read through the chunks' grids (lesson 6 of the paths,
    /// 8 December 2026) is the map's terrain under the rule and the
    /// trunks, tile by tile, beyond the map's edge too.
    #[test]
    fn the_ground_read_by_the_grids_is_the_terrain_and_the_trunks() {
        let w = wooded_world();
        let rules = wooded_rules();
        let cost = |t: Terrain| rules.movement.cost(t);
        let trunks = w.trunks();
        let one_by_one = map::ByTerrain {
            map: w.map(),
            cost,
            blocked: |p: Pos| trunks.blocks(p),
        };
        let grid = w.foot(&rules);
        let (wide, high) = (
            i32::try_from(w.map().width()).expect("small"),
            i32::try_from(w.map().height()).expect("small"),
        );
        let mut trunk_tiles = 0;
        for y in -3..high + 3 {
            for x in -3..wide + 3 {
                let p = Pos::new(x, y);
                assert_eq!(grid.cost_at(p), one_by_one.cost_at(p), "{p:?}");
                assert_eq!(grid.barred(p), one_by_one.barred(p), "{p:?}");
                assert_eq!(grid.stands(p), one_by_one.stands(p), "{p:?}");
                assert_eq!(grid.terrain_cost(p), w.map().get(p).and_then(cost));
                assert_eq!(grid.blocks(p), trunks.blocks(p), "{p:?}");
                trunk_tiles += usize::from(trunks.blocks(p));
            }
        }
        assert_eq!(grid.cheapest(), one_by_one.cheapest());
        assert!(trunk_tiles > 1_000, "{trunk_tiles} trunks");
    }

    /// Random walks of the valley within a sight of 30 tiles: its way
    /// found, the start somewhere in its tile.
    fn random_walks(w: &World, n: usize) -> Vec<(FinePos, Pos)> {
        let (wide, high) = (
            i32::try_from(w.map().width()).expect("small"),
            i32::try_from(w.map().height()).expect("small"),
        );
        let mut roll: u64 = 7;
        let mut next = |n: i32| {
            roll = roll
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            i32::try_from((roll >> 33) % u64::try_from(n).expect("positive")).expect("small")
        };
        (0..n)
            .map(|_| {
                let tile = Pos::new(next(wide), next(high));
                let from = FinePos::new(
                    tile.x * MM_PER_TILE + next(MM_PER_TILE),
                    tile.y * MM_PER_TILE + next(MM_PER_TILE),
                );
                (
                    from,
                    Pos::new(tile.x + next(61) - 30, tile.y + next(61) - 30),
                )
            })
            .collect()
    }

    /// A tile path pulled taut from its end back (lesson 6 of the paths)
    /// is the one pulled from its start forward, as the pull was: each
    /// waypoint the farthest tile a clear line reaches over ground no
    /// dearer than the tiles it replaces.
    #[test]
    fn the_pull_from_the_end_is_the_pull_from_the_start() {
        let w = wooded_world();
        let rules = wooded_rules();
        let grid = w.foot(&rules);
        let forward = |from: FinePos, path: &[Pos]| {
            let mut route = Vec::new();
            let (mut current, mut first) = (from, 0);
            while first < path.len() {
                let mut dearest = grid.cost_at(path[first]).unwrap_or(u32::MAX);
                let mut chosen = first;
                let start = current.tile();
                for (j, tile) in path.iter().enumerate().skip(first) {
                    dearest = dearest.max(grid.cost_at(*tile).unwrap_or(u32::MAX));
                    let allowed =
                        |p: Pos| p == start || grid.cost_at(p).is_some_and(|c| c <= dearest);
                    if line_clear(current, tile.centre(), allowed) {
                        chosen = j;
                    }
                }
                current = path[chosen].centre();
                route.push(current);
                first = chosen + 1;
            }
            route
        };
        let mut bent = 0;
        for (from, target) in random_walks(&w, 20_000) {
            let Some(path) = Map::search_by(&grid, (from.tile(), target), (30, 1_500), || true).0
            else {
                continue;
            };
            let pulled = Map::pull_by(&grid, from, &path);
            assert_eq!(pulled, forward(from, &path), "{from:?} to {target:?}");
            bent += usize::from(pulled.len() > 1);
        }
        assert!(bent > 1_000, "{bent} ways with a turn");
    }

    /// A search asks the chunks' pieces whether its ends may join only
    /// once its first tiles are past with no way found (lesson 6 of the
    /// paths): it answers as when it asked them first, the way and the
    /// tiles counted, and a short way never asks.
    #[test]
    fn a_search_gated_after_its_first_tiles_answers_as_gated_first() {
        let w = wooded_world();
        let rules = wooded_rules();
        let grid = w.foot(&rules);
        let mask = ground::walkable_mask(|t| rules.movement.cost(t));
        let budget = rules.movement.path_budget_tiles;
        let asked = std::cell::Cell::new(0);
        let (mut found, mut refused) = (0, 0);
        for (from, target) in random_walks(&w, 20_000) {
            let (from, reach) = (from.tile(), 30);
            let gate = || {
                asked.set(asked.get() + 1);
                grid.may_join(from, target, reach, mask)
            };
            // As it was: its cheap refusals, then the gate, then the A*.
            let first = match Map::search_by(&grid, (from, target), (reach, budget), || true) {
                (None, 0) => (None, 0),
                _ if !gate() => (None, budget + 1),
                searched => searched,
            };
            let before = asked.get();
            let after = Map::search_by(&grid, (from, target), (reach, budget), gate);
            assert_eq!(after, first, "{from:?} to {target:?}");
            if let Some(path) = &after.0 {
                found += 1;
                if after.1 <= map::GATE_AFTER {
                    assert_eq!(asked.get(), before, "a short way asks nothing");
                }
                assert!(!path.is_empty() || from == target);
            } else if after.1 == budget + 1 {
                refused += 1;
            }
        }
        assert!(
            found > 5_000 && refused > 200,
            "{found} found, {refused} refused"
        );
    }

    /// A search made again is read back, the same way and the same tiles
    /// counted, until a tree falls in a chunk its square touches (lesson
    /// 6 of the paths): one falling elsewhere changes nothing.
    #[test]
    fn a_way_searched_again_is_read_back_until_a_tree_falls_in_its_square() {
        let mut w = wooded_world();
        let rules = wooded_rules();
        let open = |w: &World, p: Pos| w.map().get(p) == Some(Terrain::Grass) && !w.is_trunk(p);
        let trees: Vec<(ChunkPos, crate::trees::Tree)> = every_chunk(&w)
            .into_iter()
            .flat_map(|c| w.trees_in(c).iter().map(|t| (c, *t)).collect::<Vec<_>>())
            .collect();
        let &(chunk, lone) = trees
            .iter()
            .find(|(_, t)| {
                let t = t.at.tile();
                (-3..=3).all(|dy| {
                    (-8..=8).all(|dx| (dx, dy) == (0, 0) || open(&w, Pos::new(t.x + dx, t.y + dy)))
                })
            })
            .expect("a lone tree in the meadow");
        let tile = lone.at.tile();
        let (start, target, sight) = (
            Pos::new(tile.x - 8, tile.y),
            Pos::new(tile.x + 8, tile.y),
            20,
        );
        let ask =
            |w: &World| w.way_searched(&w.foot(&rules), (start, target), sight, (&rules, WAY_WALK));
        let fresh = |w: &World| {
            Map::search_by(
                &w.foot(&rules),
                (start, target),
                (sight, rules.movement.path_budget_tiles),
                || true,
            )
        };
        let round = ask(&w);
        assert_eq!(round, fresh(&w));
        assert_eq!(ask(&w), round);
        assert_eq!(w.ways_asked()[WAY_WALK], [2, 1]);
        // A tree felled far from the square: still read back.
        let fell = |w: &mut World, (chunk, tree): (ChunkPos, crate::trees::Tree)| {
            let mut changes = crate::changes::ChunkChanges {
                version: 3,
                ..Default::default()
            };
            changes.felled.insert(tree.key);
            w.restore_changes(chunk, changes);
        };
        let far = *trees
            .iter()
            .find(|(c, _)| (c.x - chunk.x).abs() > 3)
            .expect("a tree far away");
        fell(&mut w, far);
        assert_eq!(ask(&w), round);
        assert_eq!(w.ways_asked()[WAY_WALK], [3, 2]);
        // The lone tree felled: searched again, straight on now.
        fell(&mut w, (chunk, lone));
        let straight = ask(&w);
        assert_ne!(straight, round, "the trunk no longer stands in the way");
        assert_eq!(straight, fresh(&w));
        assert_eq!(w.ways_asked()[WAY_WALK], [4, 2]);
    }

    #[test]
    fn a_long_straight_walk_through_the_woods_never_goes_through_a_trunk() {
        let mut w = wooded_world();
        let mut rules = wooded_rules();
        rules.movement.path_budget_tiles = 1;
        let chunk = densest_woods(&w);
        let origin = chunk.origin();
        let mut events = Vec::new();
        w.queue(Intention::Teleport {
            body: BodyId(1),
            target: Pos::new(origin.x - 20, origin.y + 16),
        });
        w.advance(1, &rules, &mut events);
        let start = w.body(BodyId(1)).expect("body 1").at();
        let target = Pos::new(origin.x + 52, start.tile().y);
        go(&mut w, target);
        let trunks: Vec<Pos> = tiles_around(chunk)
            .into_iter()
            .filter(|&p| w.is_trunk(p))
            .collect();
        let mut sidestepped = false;
        for _ in 0..5000 {
            let mut events = Vec::new();
            w.step(&rules, &mut events);
            let body = w.body(BodyId(1)).expect("body 1");
            let at = body.at();
            let tile = at.tile();
            assert!(
                !w.is_trunk(tile) || depth_in(at, tile) <= 2,
                "into a trunk at {at:?}"
            );
            sidestepped |= events
                .iter()
                .any(|e| matches!(e, Event::BodyWalks { route, .. } if route.len() > 1));
            if !body.is_walking() && body.goal.is_none() {
                break;
            }
        }
        let end = w.body(BodyId(1)).expect("body 1").at();
        assert!(sidestepped, "trunks stepped round on the way");
        assert!(
            squared_mm(end, target.centre()) * 4 < squared_mm(start, target.centre()),
            "most of the way through the woods: {start:?} to {end:?}, {} trunks",
            trunks.len()
        );
    }

    #[test]
    fn a_body_saved_in_a_trunk_tile_is_let_out_and_walks_on() {
        let mut w = wooded_world();
        let rules = wooded_rules();
        let trunk = w
            .trees_in(densest_woods(&w))
            .first()
            .expect("a tree")
            .at
            .tile();
        assert!(w.is_trunk(trunk));
        // As a snapshot made before trunks blocked the way may hold it.
        let caught = w.spawn_body(trunk);
        let text = serde_json::to_string(&w).unwrap();
        let mut back: World = serde_json::from_str(&text).unwrap();
        back.take_content(&rules);
        let body = back.body(caught).expect("the body");
        let out = body.pos();
        assert!(!back.is_trunk(out), "let out of the trunk");
        assert!(
            (out.x - trunk.x).abs() <= 1 && (out.y - trunk.y).abs() <= 1,
            "beside it: {out:?}"
        );
        assert_eq!(
            back.bodies_in(out.chunk())
                .iter()
                .filter(|b| b.id() == caught)
                .count(),
            1
        );
        // It walks.
        let target = Pos::new(out.x + 3, out.y);
        back.queue(Intention::move_to(caught, target));
        let mut events = Vec::new();
        back.step(&rules, &mut events);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::BodyWalks { body, .. } if *body == caught)),
            "{events:?}"
        );
        // Sent onto a trunk, a body stands beside it.
        back.queue(Intention::Teleport {
            body: caught,
            target: trunk,
        });
        back.advance(1, &rules, &mut events);
        assert!(!back.is_trunk(back.body(caught).expect("the body").pos()));
    }
    #[test]
    fn a_straight_walk_to_its_target_tells_one_stop() {
        let mut w = World::empty(
            Calendar::new(10, 1_000_000).unwrap(),
            Map::filled(40, 40, Terrain::Grass),
        );
        w.spawn_body(Pos::new(2, 2));
        let mut rules = rules();
        rules.movement.path_budget_tiles = 1;
        go(&mut w, Pos::new(30, 20));
        let mut events = Vec::new();
        for _ in 0..1000 {
            w.step(&rules, &mut events);
        }
        let stops = events
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::BodyStopped {
                        body: BodyId(1),
                        ..
                    }
                )
            })
            .count();
        assert!(
            events.iter().any(|e| matches!(
                e,
                Event::BodyWalks {
                    body: BodyId(1),
                    ..
                }
            )),
            "it walked"
        );
        assert_eq!(w.body(BodyId(1)).expect("body 1").pos(), Pos::new(30, 20));
        assert_eq!(stops, 1, "{events:?}");
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::BodyBlocked { .. })),
            "arrived, not blocked"
        );
        assert!(w.body(BodyId(1)).expect("body 1").goal.is_none(), "done");
    }
}
