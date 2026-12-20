//! Knowing oneself (lot 2 of the brain's rebuild, 22 December 2026; the
//! plan `synthese-meilleur-systeme.md` § 2, piece 3; the project lead: « je
//! suis d'accord avec tout. Donc on peut y aller »).
//!
//! **The law.** The head knows its body only by counted beliefs it
//! corrects from what it lives; it never reads the body's laws. Every
//! forecast its weighing makes of its body is read here, in one place: how
//! fast its thirst and hunger rise (the hunger's sick half is its fever),
//! what its fat holds, how long the starved live, what its stomach holds
//! and how fast it empties, how cold a night out is and how fast warmth
//! relieves it, how much the dark frightens it (in the open, under trees,
//! by a fire), how fast its sleep need rises awake and falls asleep, how
//! fast effort tires it and rest restores it.
//!
//! - **One belief, one law** ([`Known`]): a value and the occasions it
//!   rests on. What it lives corrects it by the gap between what it
//!   expected and what it felt, each occasion weighing its share of all
//!   (the delta rule, Rescorla and Wagner 1972; an innate form corrected
//!   by living, Sterling 2012). The occasions age as every memory of the
//!   brain does ([`super::belief::aged`]: half at a season old), so the
//!   belief follows a body that changes (Wixted and Ebbesen 1991).
//! - **Its state** ([`Known`] in two halves): a belief learnt sick is held
//!   apart from one learnt well; the sick half is read while its illness
//!   shows, the well one until a sickness has been lived.
//! - **Innate**: the species' form, the same for all (the content's laws
//!   for a grown body), at a weak count, [`INNATE_COUNT`] (réglé). A
//!   newborn has only that.
//! - **The start kit**: a founder remembers its own body as it lived it
//!   (its own laws), each off the truth by its own draw
//!   (`learning.starting_spread_permille`, as the kit's other lengths),
//!   counted as the journées it lived, aged by the same law.
//! - **Lived**: its body is felt each game minute (its thirst, hunger,
//!   fat, fullness, sleep need, cold, fear, fatigue felt, what it does),
//!   and what a journée taught is closed at the dawn after; what fills its
//!   stomach is learnt at the meal.
//! - **Told** ([`super::Brains::soi_told`]): one law for every counted
//!   belief: one lived and changed since its last fire is told there; each
//!   listener takes it as a weighted mean of its own and the teller's,
//!   the teller's occasions at the share it gives the voice
//!   ([`super::Mind::word_share`]).
//!
//! Simplified, said: what a journée did to its fat is felt as thinner
//! (its deficit, as the reserve learnt of O11 reads it); the fear of the
//! dark is one mean a minute of night by where it lies, no moon nor
//! twilight in it; the starved's journées cannot be lived and are never
//! corrected (innate, kit, told); its fullness is felt as a share of its
//! stomach, and a meal ahead weighed at what its last meal gave a
//! kilogram.

use super::{Brains, Mind, belief, starting_permille, today_u32};
use crate::content::{Content, Exertion, Spent};
use crate::time::Season;
use crate::{Body, BodyId, Event, Pos, World};

/// An occasion, in thousandths: a journée felt, a stomach filled, a point
/// of fat felt.
const ONE: u64 = 1000;

/// The weak count of the species' innate form, in thousandths of an
/// occasion: one journée lived (réglé, lot 2, 22 December 2026).
pub(super) const INNATE_COUNT: u64 = ONE;

/// The start kit's draws of the self-model, off the other kits' keys.
const KIT_SOI: u64 = 1 << 22;

/// The beliefs, by index.
const THIRST: usize = 0; // four, by season: thousandths of a point a journée
const HUNGER: usize = 4; // well, sick: thousandths of a point a journée
const RESERVE: usize = 6; // its fat whole, per mille of journées of its need
const STARVE: usize = 7; // fat spent to death, thousandths of a per mille of a journée
const STOMACH: usize = 8; // well, sick: grams whole
const PASSES: usize = 10; // well, sick: joules an hour its stomach passes
const COLD: usize = 12; // four, by season: thousandths of a point a day of night
const RELIEF: usize = 16; // thousandths of a point a day of warmth
const DARK: usize = 17; // open, woods, by a fire: per mille felt a minute of dark
const SLEEP_UP: usize = 20; // thousandths of a point a day awake
const SLEEP_DOWN: usize = 21; // thousandths of a point a day asleep
const TIRES: usize = 22; // per mille of the species' form
const RESTORES: usize = 23; // per mille of the species' form
/// How many beliefs.
pub const BELIEFS: usize = 24;
/// Their names, for the measure.
pub const NAMES: [&str; BELIEFS] = [
    "thirst_spring",
    "thirst_summer",
    "thirst_autumn",
    "thirst_winter",
    "hunger",
    "hunger_sick",
    "reserve",
    "starve",
    "stomach",
    "stomach_sick",
    "passes",
    "passes_sick",
    "cold_spring",
    "cold_summer",
    "cold_autumn",
    "cold_winter",
    "relief",
    "dark_open",
    "dark_woods",
    "dark_fire",
    "sleep_up",
    "sleep_down",
    "tires",
    "restores",
];

/// One counted belief of its body.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Known {
    /// What it believes, in the belief's unit.
    pub value: i64,
    /// The occasions it rests on, in thousandths, as they were at `last`.
    pub count: u64,
    /// The journée it last moved.
    pub last: u32,
    /// The occasions it lived since its last fire, in thousandths: what
    /// it tells there.
    pub lived: u64,
}

impl Known {
    /// Its occasions now, aged since it last moved.
    fn aged(&self, (today, season): (u32, u32)) -> u64 {
        belief::aged(self.count, today.saturating_sub(self.last), season)
    }

    /// `seen` over `weight` thousandths of an occasion: each occasion its
    /// share of all.
    fn pool(&mut self, seen: i64, weight: u64, day: (u32, u32)) -> bool {
        if weight == 0 {
            return false;
        }
        let count = self.aged(day);
        let total = count.saturating_add(weight);
        let moved = i128::from(seen - self.value) * i128::from(weight) / i128::from(total.max(1));
        self.value += i64::try_from(moved).unwrap_or(0);
        self.count = total;
        self.last = day.0;
        true
    }
}

/// Its body felt at a game minute.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Look {
    thirst: u64,
    hunger: u64,
    sleep: u64,
    cold: u64,
    deficit: u64,
    fat: u64,
    gut_g: u64,
    stomach_g: u64,
    spent: Spent,
    asleep: bool,
    sick: bool,
    /// Its walking, gathering and handwork ticks of the day.
    toil: (u32, u32, u32),
}

/// What a journée taught, open until the dawn after: by belief, what was
/// felt summed and over how many ticks (or, for the reserve, its deficit
/// and its fat felt; for its pace, the felt and the form's).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Tally {
    sum: [i128; BELIEFS],
    of: [i128; BELIEFS],
    ticks: [i128; BELIEFS],
}

/// What a body believes of its own body (lot 2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Soi {
    /// Its beliefs; none set (a mind never adopted), the species' form.
    known: Option<Box<[Known; BELIEFS]>>,
    look: Option<Look>,
    tally: Box<Tally>,
    /// What its meals eaten since its last look gave: grams, kilojoules.
    ate: (u64, u64),
    /// What a kilogram of its last meal gave it, kJ (0: none yet).
    meal_kj_per_kg: u64,
}

/// The species' form: the content's laws for a grown body, its fat on the
/// clock of `calendar`'s world (lot 1d; whole without one).
fn species(rules: &Content, calendar: Option<&crate::time::Calendar>) -> [i64; BELIEFS] {
    let n = &rules.needs;
    let mut v = [0i64; BELIEFS];
    for (i, s) in Season::ALL.iter().enumerate() {
        v[THIRST + i] = i64::from(n.thirst_per_day) * i64::from(n.thirst_heat_percent.get(*s)) * 10;
        v[COLD + i] = i64::from(crate::night_cold(n, *s)) * 1000;
    }
    v[HUNGER] = i64::from(n.hunger_per_day) * 1000;
    v[HUNGER + 1] = v[HUNGER];
    let scale = calendar.map_or(1_000_000, |c| n.reserve_scale_ppm(c));
    v[RESERVE] =
        i64::try_from(n.reserve_j() * scale / 1_000_000 / (n.need_j_per_day() / 1000).max(1))
            .unwrap_or(0);
    v[STARVE] = 100 * 1_000_000 / i64::from(n.starving_per_day.max(1));
    v[STOMACH] = i64::from(n.stomach_g);
    v[STOMACH + 1] = v[STOMACH];
    v[PASSES] = i64::try_from(n.gut_j_per_hour()).unwrap_or(0);
    v[PASSES + 1] = v[PASSES];
    v[RELIEF] = i64::from(n.cold_relief_per_day) * 1000;
    // The dark is feared whole until lived otherwise (the scale's top).
    v[DARK..DARK + 3].fill(1000);
    v[SLEEP_UP] = i64::from(n.fatigue_per_day_awake) * 1000;
    v[SLEEP_DOWN] = i64::from(n.rest_per_day_asleep) * 1000;
    v[TIRES] = 1000;
    v[RESTORES] = 1000;
    v
}

/// Whether belief `i` is the sick half of a pair.
fn sick_half(i: usize) -> bool {
    i == HUNGER + 1 || i == STOMACH + 1 || i == PASSES + 1
}

/// Thousandths of an occasion for `lived` journées lived, each counted as
/// it ages to now (a season `season` journées).
fn lived_count(lived: u64, season: u32) -> u64 {
    (0..lived.min(4_000))
        .map(|age| belief::aged(ONE, u32::try_from(age).unwrap_or(u32::MAX), season))
        .sum()
}

/// The journées of a season (D67's measure of a memory's age).
fn season_days(world: &World) -> u32 {
    (world.calendar().days_per_cycle() / 4).max(1)
}

/// Its own body's laws, as it lived them: what a founder remembers before
/// its draw, and the truth a belief is measured against.
fn own(world: &World, rules: &Content, body: &Body) -> [i64; BELIEFS] {
    let n = &rules.needs;
    let mut v = species(rules, Some(world.calendar()));
    // Its size, burn and fat by its age and sex, as the world derives them
    // (a founder is read before the world's first tick sets them).
    let age = world.age_milli(body);
    let size = u64::from(n.ages.size_permille(age, body.sex).min(1000));
    let burn_j = n.need_j_per_day() * size / 1000;
    let day_kj = (burn_j / 1000).max(1);
    let reserve_j = n.reserve_j()
        * u64::from(crate::reserve_ppm(n, world.calendar(), age, body.sex))
        / 1_000_000;
    v[HUNGER] = i64::try_from(burn_j / u64::from(n.kj_per_hunger_point.max(1))).unwrap_or(0);
    let fever = n.illness.as_ref().map_or(0, |i| i64::from(i.fever_percent));
    v[HUNGER + 1] = v[HUNGER] * (100 + fever) / 100;
    v[RESERVE] = i64::try_from(reserve_j / day_kj).unwrap_or(0);
    v[STOMACH] = i64::try_from(u64::from(n.stomach_g) * size / 1000).unwrap_or(0);
    let sick = n
        .illness
        .as_ref()
        .map_or(100, |i| i64::from(i.sick_appetite_percent));
    v[STOMACH + 1] = v[STOMACH] * sick / 100;
    v[PASSES] = i64::try_from(n.gut_j_per_hour() * size / 1000).unwrap_or(0);
    v[PASSES + 1] = v[PASSES];
    // The dark as it lived it at its camp, in the open and by a fire.
    let per_day = world.calendar().ticks_per_day();
    let dark_min =
        i64::from(1_440 * (100 - n.night_from_percent.get(world.time().season).min(100)) / 100)
            .max(1);
    let lived = |fire: bool| {
        i64::try_from(world.dark_fear_ahead(body.pos(), rules, (0, per_day), fire)).unwrap_or(0)
            / dark_min
    };
    if rules.movement.light.is_some() {
        v[DARK] = lived(false);
        v[DARK + 1] = v[DARK];
        v[DARK + 2] = lived(true);
    }
    v
}

impl Soi {
    /// The species' innate form, at its weak count (a newborn).
    pub(super) fn innate(world: &World, rules: &Content) -> Self {
        let today = today_u32(world);
        let v = species(rules, Some(world.calendar()));
        let known = std::array::from_fn(|i| Known {
            value: v[i],
            count: if sick_half(i) { 0 } else { INNATE_COUNT },
            last: today,
            lived: 0,
        });
        Soi {
            known: Some(Box::new(known)),
            ..Soi::default()
        }
    }

    /// A founder's start kit: its own body as it lived it, each belief off
    /// the truth by its own draw, counted as the journées it lived.
    pub(super) fn kit(world: &World, rules: &Content, seed: u64, body: &Body) -> Self {
        let v = own(world, rules, body);
        let season = season_days(world);
        let per_year = u64::from(world.calendar().days_per_age_year());
        let count = lived_count(world.age_milli(body) * per_year / 1000, season);
        let id = body.id();
        let known = std::array::from_fn(|i| {
            let drawn = i128::from(v[i])
                * i128::from(starting_permille(rules, seed, id, KIT_SOI + i as u64))
                / 1000;
            Known {
                value: i64::try_from(drawn).unwrap_or(v[i]),
                count: if sick_half(i) { INNATE_COUNT } else { count },
                last: 0,
                lived: 0,
            }
        });
        Soi {
            known: Some(Box::new(known)),
            ..Soi::default()
        }
    }

    /// Belief `i`: its own, or the species' form when it has none.
    fn v(&self, rules: &Content, i: usize) -> i64 {
        self.known
            .as_ref()
            .map_or_else(|| species(rules, None)[i], |k| k[i].value)
    }

    /// Of a pair, the half for the state it feels: sick while its illness
    /// shows and a sickness has been lived, else well.
    fn half(&self, rules: &Content, i: usize, body: &Body) -> i64 {
        let sick = body.condition().showing().is_some();
        match &self.known {
            Some(k) if sick && k[i + 1].count > 0 => k[i + 1].value,
            _ => self.v(rules, i),
        }
    }

    /// Its thirst's rise a journée now, in thousandths of a point.
    pub(super) fn thirst_day(&self, world: &World, rules: &Content) -> i64 {
        self.v(rules, THIRST + world.time().season as usize)
    }

    /// Its hunger gauge's rise a journée, in thousandths of a point.
    pub(super) fn hunger_day(&self, rules: &Content, body: &Body) -> i64 {
        self.half(rules, HUNGER, body)
    }

    /// What its fever burns more a journée while it shows, in per mille of
    /// a day of its need: its hunger's rise as it lived it sick, over its
    /// rise as it lived it well.
    pub(super) fn fever(&self, rules: &Content, body: &Body) -> i64 {
        let well = self.v(rules, HUNGER).max(1);
        ((self.half(rules, HUNGER, body) - well) * 1000 / well).max(0)
    }

    /// Its whole fat reserve, in per mille of journées of its need.
    pub(super) fn reserve(&self, rules: &Content, _body: &Body) -> i64 {
        self.v(rules, RESERVE).max(1)
    }

    /// The journées from its fat spent to its death, in thousandths of a
    /// per mille of a journée of need.
    pub(super) fn starve(&self, rules: &Content) -> i64 {
        self.v(rules, STARVE).max(1)
    }

    /// The fat its body lacks, in per mille of journées of its need: its
    /// thinness felt ([`Condition::exhaustion_felt`]) of the reserve it
    /// believes.
    pub(super) fn lean(&self, rules: &Content, body: &Body) -> i64 {
        let felt = i64::try_from(body.condition().exhaustion_felt(&rules.needs)).unwrap_or(0);
        felt * self.reserve(rules, body) / 100_000
    }

    /// The share of its fat it has left, in per cent, as it feels it.
    #[allow(
        clippy::unused_self,
        reason = "its fat left is felt, not believed: read with the rest of its self-model"
    )]
    pub(super) fn fat_left_percent(&self, rules: &Content, body: &Body) -> u64 {
        100 - body.condition().exhaustion_felt(&rules.needs).min(100_000) / 1000
    }

    /// What its stomach will take of a meal `minutes` ahead, having eaten
    /// `eaten_kj` before it, in kilojoules: the room it feels now, and what
    /// it believes its stomach passes meanwhile, both of the stomach it
    /// believes, at what its last meal gave a kilogram. Without a meal
    /// lived, or no stomach kept, nothing bounds it (its hunger does).
    pub(super) fn stomach_room_kj(
        &self,
        rules: &Content,
        body: &Body,
        minutes: u64,
        eaten_kj: u64,
    ) -> u64 {
        let c = body.condition();
        let whole_true = c.stomach_g(&rules.needs);
        if whole_true == 0 || self.meal_kj_per_kg == 0 {
            return u64::MAX;
        }
        let whole = u64::try_from(self.half(rules, STOMACH, body)).unwrap_or(0);
        // Its fullness felt, a share of its stomach.
        let room_share = 1_000_000 - (c.gut_g.min(whole_true) * 1_000_000 / whole_true);
        let room_kj = u128::from(whole) * u128::from(room_share) * u128::from(self.meal_kj_per_kg)
            / 1_000_000_000;
        let passed_kj = u128::try_from(self.half(rules, PASSES, body).max(0)).unwrap_or(0)
            * u128::from(minutes)
            / 60_000;
        let whole_kj = u128::from(whole) * u128::from(self.meal_kj_per_kg) / 1000;
        let room = (room_kj + passed_kj).min(whole_kj);
        u64::try_from(room)
            .unwrap_or(u64::MAX)
            .saturating_sub(eaten_kj)
    }

    /// The cold a night out of every warmth raises in `season`, points a
    /// day of night.
    pub(super) fn night_cold(&self, rules: &Content, season: Season) -> u32 {
        u32::try_from(self.v(rules, COLD + season as usize).max(0) / 1000).unwrap_or(u32::MAX)
    }

    /// The cold a journée's warmth relieves, points a day.
    pub(super) fn cold_relief(&self, rules: &Content) -> u32 {
        u32::try_from(self.v(rules, RELIEF).max(0) / 1000).unwrap_or(u32::MAX)
    }

    /// The fear of the dark it expects standing at `pos` over the ticks
    /// `from..to` from now, by a fire or not, in per mille minutes: its
    /// minutes there within the dark it believes ahead (`dark`, ticks from
    /// now: [`dark_span`]), at the fear it believes of such a place.
    pub(super) fn dark_ahead(
        &self,
        world: &World,
        rules: &Content,
        (pos, fire): (Pos, bool),
        (from, to): (u64, u64),
        dark: (u64, u64),
    ) -> u64 {
        if rules.movement.light.is_none() {
            return 0;
        }
        let ticks = to.min(dark.1).saturating_sub(from.max(dark.0));
        let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
        let kind = if fire {
            2
        } else {
            usize::from(world.map().get(pos) == Some(crate::map::Terrain::Forest))
        };
        ticks / per_minute * u64::try_from(self.v(rules, DARK + kind).max(0)).unwrap_or(0)
    }

    /// Its sleep need's rise awake and fall asleep, points a day.
    pub(super) fn sleep_rates(&self, rules: &Content) -> (u64, u64) {
        let point = |i: usize| u64::try_from(self.v(rules, i).max(0) / 1000).unwrap_or(0);
        (point(SLEEP_UP), point(SLEEP_DOWN))
    }

    /// How fast effort tires it and rest restores it, per mille of the
    /// species' form.
    pub(super) fn tires_restores(&self, rules: &Content) -> (u64, u64) {
        let f = |i: usize| u64::try_from(self.v(rules, i).max(0)).unwrap_or(0);
        (f(TIRES), f(RESTORES))
    }

    /// It ate `grams` giving `kj` (an event of the tick).
    fn ate(&mut self, grams: u64, kj: u64) {
        self.ate.0 += grams;
        self.ate.1 += kj;
    }

    /// Its body felt at this game minute, against the minute before: what
    /// each belief's journée is taught.
    #[allow(
        clippy::too_many_lines,
        reason = "each feeling of the minute, top to bottom, one law"
    )]
    fn felt(&mut self, world: &World, rules: &Content, body: &Body, day: (u32, u32)) -> u32 {
        let n = &rules.needs;
        let c = body.condition();
        let effort = world.effort_today(body.id());
        let now = Look {
            thirst: c.thirst.0,
            hunger: c.hunger.0,
            sleep: c.fatigue.0,
            cold: c.cold.0,
            deficit: c.deficit_j,
            fat: c.exhaustion_felt(n),
            gut_g: c.gut_g,
            stomach_g: c.stomach_g(n),
            spent: c.felt_spent(n),
            asleep: c.asleep,
            sick: c.showing().is_some(),
            toil: (effort.walking, effort.gathering, effort.hands),
        };
        let Some(was) = self.look.replace(now) else {
            self.ate = (0, 0);
            return 0;
        };
        let mut moved = 0;
        let top = u64::from(crate::GAUGE_MAX) * 1_000_000;
        let season = world.time().season as usize;
        let t = &mut self.tally;
        let per_minute = i128::from((world.calendar().ticks_per_day() / 1_440).max(1));
        let mut add = |i: usize, sum: i128, of: i128| {
            t.sum[i] += sum;
            t.of[i] += of;
            t.ticks[i] += per_minute;
        };
        let ate = std::mem::take(&mut self.ate);
        // Thirst and hunger rise, a drink or a meal set aside.
        if now.thirst >= was.thirst && was.thirst < top {
            add(
                THIRST + season,
                i128::from(now.thirst - was.thirst),
                per_minute,
            );
        }
        if now.hunger >= was.hunger && was.hunger < top && ate.0 == 0 {
            let i = HUNGER + usize::from(now.sick);
            add(i, i128::from(now.hunger - was.hunger), per_minute);
        }
        // Thinner: its deficit grown, its fat felt.
        if now.deficit > was.deficit && now.fat > was.fat {
            add(
                RESERVE,
                i128::from(now.deficit - was.deficit),
                i128::from(now.fat - was.fat),
            );
        }
        // Its stomach: a meal fills its share; between meals, it empties.
        let whole_belief = |soi: &[Known; BELIEFS], sick: bool| {
            let i = STOMACH + usize::from(sick && soi[STOMACH + 1].count > 0);
            u64::try_from(soi[i].value.max(1)).unwrap_or(1)
        };
        if now.stomach_g > 0 {
            let share =
                |g: u64| i128::from(g.min(now.stomach_g)) * 1_000_000 / i128::from(now.stomach_g);
            let gained = share(now.gut_g) - share(was.gut_g);
            if ate.0 > 0 && gained > 0 {
                self.meal_kj_per_kg = ate.1 * 1000 / ate.0.max(1);
                if let Some(k) = self.known.as_mut() {
                    let i = STOMACH + usize::from(now.sick);
                    let seen = i128::from(ate.0) * 1_000_000 / gained;
                    let weight = u64::try_from(gained / 1000).unwrap_or(0);
                    let seen = i64::try_from(seen).unwrap_or(i64::MAX);
                    if k[i].pool(seen, weight, day) {
                        k[i].lived += weight;
                        moved += 1;
                    }
                }
            } else if ate.0 == 0 && was.gut_g > 0 && gained <= 0 && self.meal_kj_per_kg > 0 {
                let whole = self
                    .known
                    .as_ref()
                    .map_or(u64::from(n.stomach_g), |k| whole_belief(k, now.sick));
                let joules =
                    -gained * i128::from(whole) * i128::from(self.meal_kj_per_kg) / 1_000_000;
                add(PASSES + usize::from(now.sick), joules, per_minute);
            }
        }
        // Its sleep need, awake and asleep.
        if !was.asleep && !now.asleep && now.sleep >= was.sleep && was.sleep < top {
            add(SLEEP_UP, i128::from(now.sleep - was.sleep), per_minute);
        }
        if was.asleep && now.asleep && now.sleep <= was.sleep && was.sleep > 0 {
            add(SLEEP_DOWN, i128::from(was.sleep - now.sleep), per_minute);
        }
        // The cold: a night out, by the warmth it feels; warmth by day.
        let night = world.is_night(rules);
        let warmth = world.warmth_permille(body.id());
        if night && now.cold >= was.cold && was.cold < top && warmth < 1000 {
            let out = i128::from(1000 - warmth);
            add(
                COLD + season,
                i128::from(now.cold - was.cold) * 1000 / out,
                per_minute,
            );
        }
        if !night && now.cold < was.cold {
            add(RELIEF, i128::from(was.cold - now.cold), per_minute);
        }
        // The dark's fear, awake in the night, where it stands.
        if night && !now.asleep && rules.movement.light.is_some() {
            let fear = world.dark_fear_permille(body.pos(), rules);
            let kind = if warmth > 0 {
                2
            } else {
                usize::from(world.map().get(body.pos()) == Some(crate::map::Terrain::Forest))
            };
            add(DARK + kind, i128::from(fear), 1);
        }
        // Its fatigue felt against the form's, by what it did.
        if let Some(law) = &n.tiredness {
            let per_day = world.calendar().ticks_per_day();
            let walk = u64::from(now.toil.0.saturating_sub(was.toil.0));
            let gather = u64::from(now.toil.1.saturating_sub(was.toil.1));
            let hands = u64::from(now.toil.2.saturating_sub(was.toil.2));
            let toil = walk + gather + hands;
            // The quick fatigue, the one effort and rest alone move (the
            // deep one holds the liver's lack too, the hunger's).
            let total = |s: Spent| i128::from(s.short);
            let felt = total(now.spent) - total(was.spent);
            let mut form = was.spent;
            let i = if toil > 0 {
                let pace = super::worth::m_per_hour(world, rules);
                for (ticks, exertion) in [
                    (
                        walk,
                        Exertion::Walk {
                            load_permille: 0,
                            m_per_hour: pace,
                        },
                    ),
                    (gather, Exertion::Gather),
                    (hands, Exertion::Hands),
                ] {
                    if ticks > 0 {
                        law.spend(n, &mut form, exertion, ticks, per_day);
                    }
                }
                TIRES
            } else {
                let rest = Exertion::Rest {
                    asleep: now.asleep,
                    fed: n.fed(c.gut_j),
                };
                let ticks = u64::try_from(per_minute).unwrap_or(1);
                law.spend(n, &mut form, rest, ticks, per_day);
                RESTORES
            };
            let expected = total(form) - total(was.spent);
            if expected != 0 && (expected > 0) == (i == TIRES) {
                add(i, felt, expected);
            }
        }
        moved
    }

    /// The dawn: what the journée taught, each belief by the gap between
    /// what it expected and what it felt, weighing the share of the
    /// journée it was felt.
    fn dawn(&mut self, world: &World, rules: &Content, body: &Body, day: (u32, u32)) -> u32 {
        let need_kj = i128::from(super::need_kj_per_day(rules, body));
        let per_day = i128::from(world.calendar().ticks_per_day().max(1));
        let tally = std::mem::take(&mut *self.tally);
        let Some(k) = self.known.as_mut() else {
            return 0;
        };
        let mut moved = 0;
        for i in 0..BELIEFS {
            let (sum, of) = (tally.sum[i], tally.of[i]);
            if of <= 0 {
                continue;
            }
            let share = tally.ticks[i] * 1000 / per_day;
            let (seen, weight) = match i {
                // Its deficit grown over its fat felt: its whole reserve,
                // in joules, as journées of its need (the currency's unit);
                // a point of fat felt, an occasion.
                RESERVE => {
                    let reserve_j = sum * 100_000 / of;
                    (reserve_j / need_kj.max(1), of.min(1000))
                }
                // The fear felt, a mean a minute of dark.
                i if (DARK..DARK + 3).contains(&i) => (sum / of, share),
                // Its fatigue felt over the form's.
                TIRES | RESTORES => ((sum * 1000 / of).max(0), share),
                // Joules passed over its ticks, an hour.
                i if i == PASSES || i == PASSES + 1 => (sum * per_day / 24 / of, share),
                // A rise or fall a day: millionths of a point summed over
                // its ticks, as thousandths a journée.
                _ => (sum * per_day / of / 1000, share),
            };
            let weight = u64::try_from(weight.clamp(0, 1000)).unwrap_or(0);
            if k[i].pool(i64::try_from(seen).unwrap_or(i64::MAX), weight, day) {
                k[i].lived += weight;
                moved += 1;
            }
        }
        moved
    }
}

/// The dark a body believes ahead, in ticks from now: from the light it
/// believes left, the night it last lived; in the night, what is left of
/// it.
pub(super) fn dark_span(world: &World, mind: &Mind) -> (u64, u64) {
    let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
    let (left, whole) = super::weigh::night_ahead(world, mind);
    let light = (mind.light_umin / 1_000_000).saturating_mul(per_minute);
    if light > 0 {
        (light, light.saturating_add(whole))
    } else {
        (0, left)
    }
}

/// What the living believe of their bodies, at a moment (lot 2): a
/// measure, read by no rule.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SoiMeasure {
    /// The living with a mind.
    pub minds: u32,
    /// Beliefs moved by what was lived, over the run.
    pub lived: u64,
    /// Beliefs taken in part from a tale at a fire, over the run.
    pub told: u64,
    /// By belief: how many living have lived it at least once since
    /// their birth or the world's start (its last move after journée 0),
    /// and how far it is from its own body's law (its size, age and sex), mean, per
    /// mille, signed (over: it believes more).
    pub moved: [u32; BELIEFS],
    /// See [`SoiMeasure::moved`].
    pub error_permille: [i64; BELIEFS],
}

impl Brains {
    /// What the tick's events and the minute's feelings teach the minds of
    /// their bodies (lot 2).
    pub(super) fn soi_events(&mut self, events: &[Event], world: &World, rules: &Content) {
        for event in events {
            if let Event::BodyAte {
                body,
                grams,
                energy_kj,
                ..
            } = event
                && let Some(mind) = self.minds.get_mut(body)
            {
                mind.soi.ate(u64::from(*grams), u64::from(*energy_kj));
            }
        }
        let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
        let dawn = events.iter().any(|e| matches!(e, Event::DayStarted { .. }));
        if !world.tick().0.is_multiple_of(per_minute) && !dawn {
            return;
        }
        let day = (today_u32(world), season_days(world));
        let mut moved = 0u64;
        for (id, mind) in &mut self.minds {
            let Some(body) = world.body(*id) else {
                continue;
            };
            if mind.soi.known.is_none() {
                continue;
            }
            if world.tick().0.is_multiple_of(per_minute) {
                moved += u64::from(mind.soi.felt(world, rules, body, day));
            }
            if dawn {
                moved += u64::from(mind.soi.dawn(world, rules, body, day));
            }
        }
        self.soi_lived += moved;
    }

    /// Every belief of its body lived and changed since its last fire is
    /// told at this one (lot 2, the one law of telling): each present who
    /// hears the teller takes it as a weighted mean of its own and the
    /// teller's, the occasions the teller lived since its last fire at the
    /// share it gives the voice.
    pub(super) fn soi_told(&mut self, world: &World, rules: &Content, present: &[BodyId]) {
        let day = (today_u32(world), season_days(world));
        let mut told: Vec<(BodyId, usize, i64, u64)> = Vec::new();
        for id in present {
            if let Some(k) = self.minds.get_mut(id).and_then(|m| m.soi.known.as_mut()) {
                for (i, b) in k.iter_mut().enumerate() {
                    if b.lived > 0 {
                        told.push((*id, i, b.value, std::mem::take(&mut b.lived)));
                    }
                }
            }
        }
        for (teller, i, value, count) in told {
            for &id in present
                .iter()
                .filter(|&&p| p != teller && self.ears.hears(p, teller))
            {
                let Some(mind) = self.minds.get_mut(&id) else {
                    continue;
                };
                let age = world.body(id).map_or(0, |b| world.age_milli(b));
                let credit = mind.credit(rules, (id, teller), day.0);
                let share = u64::from(mind.word_share(rules, credit, age));
                if let Some(k) = mind.soi.known.as_mut()
                    && k[i].pool(value, count * share / 1000, day)
                {
                    self.soi_told += 1;
                }
            }
        }
    }

    /// What the living believe of their bodies now (lot 2).
    #[must_use]
    pub fn soi_measure(&self, world: &World, rules: &Content) -> SoiMeasure {
        let mut m = SoiMeasure {
            lived: self.soi_lived,
            told: self.soi_told,
            ..SoiMeasure::default()
        };
        let mut sum = [0i64; BELIEFS];
        let mut of = [0u32; BELIEFS];
        for body in world.bodies() {
            if body.condition().vitality.points() == 0 {
                continue;
            }
            let Some(k) = self
                .minds
                .get(&body.id())
                .and_then(|m| m.soi.known.as_ref())
            else {
                continue;
            };
            m.minds += 1;
            let law = own(world, rules, body);
            for i in 0..BELIEFS {
                if k[i].last > 0 {
                    m.moved[i] += 1;
                }
                if k[i].count > 0 && law[i] != 0 {
                    sum[i] += (k[i].value - law[i]) * 1000 / law[i].abs();
                    of[i] += 1;
                }
            }
        }
        for i in 0..BELIEFS {
            m.error_permille[i] = sum[i] / i64::from(of[i].max(1));
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::super::learning::tests::{on_day, valley};
    use super::*;

    /// The law, in a small world: a belief off the truth is corrected by
    /// what a journée lets it feel, each occasion its share; what it lived
    /// is told at the fire and the listener takes it at the word's share;
    /// a newborn holds the species' form, a founder its own.
    #[test]
    fn a_body_corrects_what_it_believes_of_itself_by_living_and_tells_it() {
        let (rules, mut world, mut brains, ids) = valley(2);
        let (a, b) = (ids[0], ids[1]);
        on_day(&mut world, 1);
        let season = world.time().season as usize;
        let truth = species(&rules, Some(world.calendar()))[THIRST + season];
        // Its thirst believed to rise twice as fast as it does.
        let day = (today_u32(&world), season_days(&world));
        let off = {
            let k = brains
                .minds
                .get_mut(&a)
                .unwrap()
                .soi
                .known
                .as_mut()
                .unwrap();
            k[THIRST + season] = Known {
                value: truth * 2,
                count: INNATE_COUNT,
                last: day.0,
                lived: 0,
            };
            k[THIRST + season].value
        };
        // A journée lived, to the dawn after.
        let mut events = Vec::new();
        let per_day = world.calendar().ticks_per_day();
        for _ in 0..per_day {
            events.clear();
            world.step(&rules, &mut events);
            brains.soi_events(&events, &world, &rules);
        }
        let lived = brains.minds[&a].soi.known.as_ref().unwrap()[THIRST + season];
        assert!(lived.lived > 0, "a journée felt");
        // One journée felt against one innate: half the way to what it
        // felt (an idle body thirsts less than the law's day, which counts
        // a day's burn).
        assert!(
            lived.value < off * 3 / 4 && (lived.value - truth).abs() < (off - truth).abs(),
            "corrected toward what it felt: {off} -> {} (law {truth})",
            lived.value
        );
        // Told at the fire: the listener moves toward the teller's, at the
        // word's share, never past it.
        let here = world.body(a).unwrap().pos();
        brains.ears = super::super::ears::Ears::new([(a, here), (b, here)].into(), 4);
        let heard_before = brains.minds[&b].soi.known.as_ref().unwrap()[THIRST + season].value;
        brains.soi_told(&world, &rules, &[a, b]);
        let heard = brains.minds[&b].soi.known.as_ref().unwrap()[THIRST + season].value;
        assert!(brains.soi_told > 0);
        assert!(
            (heard - lived.value).abs() <= (heard_before - lived.value).abs(),
            "{heard_before} -> {heard} toward {}",
            lived.value
        );
        // A newborn holds the species' form at a weak count; a founder its
        // own, counted as the journées it lived.
        let born = Soi::innate(&world, &rules);
        let k = born.known.as_ref().unwrap();
        assert_eq!(k[THIRST + season].value, truth);
        assert_eq!(k[RESERVE].count, INNATE_COUNT);
        let founder = brains.minds[&b].soi.known.as_ref().unwrap();
        assert!(founder[RESERVE].count > 10 * INNATE_COUNT);
    }

    #[test]
    fn a_belief_moves_by_its_share_of_its_occasions_and_they_age() {
        let mut k = Known {
            value: 1000,
            count: 3 * ONE,
            last: 0,
            lived: 0,
        };
        assert!(k.pool(2000, ONE, (0, 16)));
        assert_eq!((k.value, k.count), (1250, 4 * ONE));
        // A season on, its occasions count half: a new one moves it more.
        assert!(k.pool(2250, ONE, (16, 16)));
        assert_eq!((k.value, k.count), (1583, 3 * ONE));
        assert!(!k.pool(0, 0, (16, 16)));
    }
}
