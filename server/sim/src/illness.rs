//! Illness as episodes (D49, amended 26 November 2026; the study
//! `content/ai-reserve/review/vivarium/lot-5/etude-maladie-2026-11-26.md`,
//! validated by the project lead the same day): falling ill is set apart
//! from dying of it. What a body is exposed to (its age, the season, the
//! fouling of its camp, the crowd and the sick of its hearth) decides
//! whether it falls ill; its body (its age, its fat) decides whether it
//! dies of it. Two ailments, the gut and the chest, so that the warm and
//! the cold seasons each play their own part.
//!
//! The cost: one draw a body a day at its own hour, as the death draw it
//! replaces; a count by hearth place and one pass over the bodies at
//! dawn; a number a place slept at (the fouling), kept while it is worth
//! a body-night. Nothing a tick, nothing over the whole map.
//!
//! Each ailment passes by its real road (D68, the study
//! `etude-maladie-2026-12-03.md`, approved by the project lead on 3
//! December 2026): the gut by what is swallowed (a fouled place, more
//! fouled by one sick of the gut; stale water), the chest by the breath,
//! within `near_tiles` of one sick of it, above all lying side by side at
//! night. What is caught shows after an incubation; the chest breathes it
//! from the journée before its signs. The breath costs a pass at dawn
//! over the sick of the chest and one an hour over those awake: each reads
//! the bodies on the tiles around it, nothing over the whole map.
//!
//! No feeling is added (the project lead: no engineered perceptions):
//! nobody shuns a crowd or a dirty camp. Sickness is a state of the body,
//! slower while it lasts; the world does the rest. Played only when the
//! content holds an `illness` section and the life rule is on; without
//! the section, the old background death by age alone, bit for bit.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::content::{Content, Illness};
use crate::r#gen::scatter::{self, purpose};
use crate::{Body, BodyId, Event, Pos, World};

/// What a body falls ill of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ailment {
    /// The gut: a fouled camp and the warm season; the young weaned most.
    Gut,
    /// The chest: the cold nights, the breath of the sick near.
    Chest,
}

impl Ailment {
    /// Both, in the order a day's draw reads them.
    pub const ALL: [Self; 2] = [Self::Gut, Self::Chest];

    /// Its place in a pair of counts.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Gut => 0,
            Self::Chest => 1,
        }
    }
}

/// An episode under way, from its catching (D68): silent until its signs
/// show, then ill until its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sickness {
    /// What of.
    pub ailment: Ailment,
    /// The day it ends, at the body's own hour: it heals or dies then.
    pub until_day: i64,
    /// The day its signs show, at the body's own hour (0 in a snapshot
    /// stored before D68: showing already).
    #[serde(default)]
    pub onset_day: i64,
    /// Whether its signs show: the body feels ill, its body changes, and
    /// others may see it. False while it incubates.
    #[serde(default = "yes")]
    pub showing: bool,
    /// Whether it dried while its signs showed: a dawn at the content's
    /// `dry_thirst_points` of thirst or more (D68, amended 3 December 2026).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dry: bool,
}

/// What others see or hear of a sick body (D68, amended 3 December 2026):
/// never its ailment, only its signs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Symptom {
    /// It coughs, heard a few metres off, even at night.
    Coughs,
    /// It shivers, hot to the touch.
    Shivers,
    /// It vomits.
    Vomits,
    /// It goes off to relieve itself again and again.
    Runs,
}

impl Symptom {
    /// The signs of the gut, then of the chest.
    pub const OF_GUT: [Self; 2] = [Self::Vomits, Self::Runs];
    /// See `OF_GUT`.
    pub const OF_CHEST: [Self; 2] = [Self::Coughs, Self::Shivers];

    /// Where the body that shows it feels its own ill: a cough and a fever
    /// in the chest, a vomit and a flux in the belly. What a seer reads of
    /// it, as the body itself feels the gut from the chest (D59).
    #[must_use]
    pub fn felt_in(self) -> Ailment {
        match self {
            Self::Coughs | Self::Shivers => Ailment::Chest,
            Self::Vomits | Self::Runs => Ailment::Gut,
        }
    }
}

fn yes() -> bool {
    true
}

impl Sickness {
    /// What others see of it: nothing while it incubates.
    #[must_use]
    pub fn symptoms(&self) -> &'static [Symptom] {
        match (self.showing, self.ailment) {
            (false, _) => &[],
            (true, Ailment::Gut) => &Symptom::OF_GUT,
            (true, Ailment::Chest) => &Symptom::OF_CHEST,
        }
    }

    /// An episode whose signs show already, ending on `until_day`.
    #[must_use]
    pub fn showing(ailment: Ailment, until_day: i64) -> Self {
        Self {
            ailment,
            until_day,
            onset_day: 0,
            showing: true,
            dry: false,
        }
    }

    /// Whether it passes by the breath `today`: of the chest, from the
    /// journée before its signs to its end (D68).
    #[must_use]
    pub fn breathes(&self, today: i64) -> bool {
        self.ailment == Ailment::Chest && today + 1 >= self.onset_day
    }
}

/// How an episode was caught (D68).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    /// Of the gut: something swallowed (the background of the age, the
    /// fouled place, stale water: one draw, not told apart).
    Swallowed,
    /// Of the chest, its own: what the nose carries, by its age and season
    /// (until the body's history replaces the age's tables).
    Carried,
    /// Of the chest, from the breath of one sick near.
    Breath,
}

/// Whom a breath came from (D68): the sick the body was nearest longest
/// since its last draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// The sick.
    pub from: BodyId,
    /// Nights lain within `near_tiles` of it.
    pub nights: u32,
    /// Hours awake within `near_tiles` of it.
    pub hours: u32,
    /// The nearest it was, in tiles (the larger of the two axes).
    pub tiles: u32,
}

/// What a body breathed since its last draw (D68): the chance it escaped
/// every sick near, and whom it was near.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Breathed {
    /// The chance it caught nothing, in millionths (none breathed: a
    /// million).
    escaped: u64,
    /// Whom it was near.
    sources: Vec<Source>,
}

/// Every body's breath since its last draw, by body. Never persisted: a
/// world loaded forgets a part day's breath.
pub(crate) type Breath = BTreeMap<BodyId, Breathed>;

/// The days until which a body healed cannot fall ill of each ailment
/// again (counted from the world's first; 0 never ill).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Immunity {
    /// Of the gut.
    #[serde(default)]
    pub gut_until: i64,
    /// Of the chest.
    #[serde(default)]
    pub chest_until: i64,
}

impl Immunity {
    /// Never healed of anything: what a snapshot leaves out.
    #[must_use]
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// The day until which it is safe from `ailment`.
    #[must_use]
    pub fn until(&self, ailment: Ailment) -> i64 {
        match ailment {
            Ailment::Gut => self.gut_until,
            Ailment::Chest => self.chest_until,
        }
    }

    fn set(&mut self, ailment: Ailment, day: i64) {
        match ailment {
            Ailment::Gut => self.gut_until = day,
            Ailment::Chest => self.chest_until = day,
        }
    }
}

/// A hearth as counted at dawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HearthCount {
    /// The bodies of the hearth.
    pub members: u32,
    /// Of them, ill of each ailment ([`Ailment::index`]).
    pub sick: [u32; 2],
}

/// A hearth (D64): a campement, by its number; or, for a body of none
/// (the brains told no campement), the place of its home, as before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Hearth {
    /// A campement's number.
    Camp(u32),
    /// A place of `thought.place_tiles`.
    Place((i32, i32)),
}

/// The day's counts by hearth, made at dawn (never stored: a world
/// loaded counts again at its first draw).
#[derive(Debug, Clone, Default)]
pub(crate) struct Hearths {
    /// The day counted; `None` before the first.
    day: Option<i64>,
    /// By hearth.
    counts: BTreeMap<Hearth, HearthCount>,
    /// The bodies whose night was cold.
    cold: BTreeSet<BodyId>,
}

impl Hearths {
    /// The hearths counted and the bodies whose night was cold (a
    /// measure: the vivarium's inventory, [`crate::inventory`]).
    pub(crate) fn len(&self) -> usize {
        self.counts.len() + self.cold.len()
    }
}

/// One thousandth of a body-night: the fouling's unit.
const BODY_NIGHT: u64 = 1000;

/// Parts of a million: the draws' scale.
const MILLION: u64 = 1_000_000;

/// The place a position lies in: the squares of the content's
/// `thought.place_tiles` the hearths are keyed by (D55, D58).
#[must_use]
pub fn place_of(rules: &Content, at: Pos) -> (i32, i32) {
    let side = i32::try_from(rules.needs.thought.place_tiles)
        .unwrap_or(1)
        .max(1);
    (at.x.div_euclid(side), at.y.div_euclid(side))
}

impl World {
    /// A body's hearth (D64): its home's campement, as the brains told
    /// ([`World::set_camps`]), else the place of its home
    /// ([`World::hearth_place`]).
    #[must_use]
    pub fn hearth_of(&self, body: &Body, rules: &Content) -> Hearth {
        self.camps.get(&body.id).map_or_else(
            || Hearth::Place(self.hearth_place(body, rules)),
            |&(c, _)| Hearth::Camp(c),
        )
    }

    /// Where a body's hearth is (D64): its campement's fire, else its
    /// home, else where it stands.
    #[must_use]
    pub fn hearth_tile(&self, body: &Body) -> Pos {
        self.camps.get(&body.id).map_or_else(
            || self.homes.get(&body.id).copied().unwrap_or(body.pos()),
            |&(_, fire)| fire,
        )
    }

    /// The place of a body's home, as the brains told
    /// ([`World::set_homes`]), else where it stands: the soil its fouling
    /// is read on (a law of the ground, kept by place, D64).
    #[must_use]
    pub fn hearth_place(&self, body: &Body, rules: &Content) -> (i32, i32) {
        place_of(
            rules,
            self.homes.get(&body.id).copied().unwrap_or(body.pos()),
        )
    }

    /// The body-nights slept at `place`, in thousandths, as fouled to this
    /// dawn (D49, amended 26 November 2026): 0 for a clean place.
    #[must_use]
    pub fn fouling(&self, place: (i32, i32)) -> u64 {
        self.fouling.get(&place).copied().unwrap_or(0)
    }

    /// Every fouled place and its body-nights in thousandths, in order.
    pub fn fouled_places(&self) -> impl Iterator<Item = ((i32, i32), u64)> + '_ {
        self.fouling.iter().map(|(&p, &f)| (p, f))
    }

    /// The illness's pass at dawn: each place's fouling fades by the
    /// content's share and gains a body-night for each body standing in
    /// it (where it slept); a place worth less than a body-night is clean
    /// again and forgotten. Then the hearths are counted (members, sick)
    /// and the bodies whose night was cold noted. Nothing without the
    /// content's section.
    pub(crate) fn illness_dawn(&mut self, rules: &Content) {
        let Some(illness) = &rules.needs.illness else {
            return;
        };
        let keep = u64::from(illness.fouling_keep_permille);
        // A sick body whose thirst reached the content's mark dries.
        for body in &mut self.bodies {
            let thirst = body.condition.thirst.points();
            if let Some(s) = &mut body.condition.sick
                && s.showing
                && thirst >= illness.dry_thirst_points
            {
                s.dry = true;
            }
        }
        for fouling in self.fouling.values_mut() {
            *fouling = *fouling * keep / 1000;
        }
        for body in &self.bodies {
            // One sick of the gut fouls where it slept more (D68).
            let nights = match body.condition.sick {
                Some(s) if s.ailment == Ailment::Gut && s.showing => {
                    u64::from(illness.gut_sick_fouling_nights)
                }
                _ => 1,
            };
            *self.fouling.entry(place_of(rules, body.pos())).or_insert(0) += nights * BODY_NIGHT;
        }
        self.fouling.retain(|_, f| *f >= BODY_NIGHT);
        self.count_hearths(rules, true);
        self.breathe(illness, true);
    }

    /// An hour of the day (D68): each awake within `near_tiles` of one
    /// sick of the chest awake breathes it. Nothing without the section.
    pub(crate) fn illness_hour(&mut self, rules: &Content) {
        if let Some(illness) = &rules.needs.illness {
            self.breathe(illness, false);
        }
    }

    /// The breath passed (D68): at dawn, the night just lain, every body
    /// within `near_tiles` of one sick of the chest where they lie;
    /// an hour of the day, those awake near one awake. Each sick reads the
    /// tiles around it from a table of the bodies by tile, made only when
    /// one breathes.
    fn breathe(&mut self, illness: &Illness, night: bool) {
        let today = self.today();
        let sick: Vec<usize> = (0..self.bodies.len())
            .filter(|&i| {
                let b = &self.bodies[i];
                b.condition.sick.is_some_and(|s| s.breathes(today))
                    && (night || !b.condition.asleep)
            })
            .collect();
        if sick.is_empty() {
            return;
        }
        let mut by_tile: BTreeMap<Pos, Vec<usize>> = BTreeMap::new();
        for (i, b) in self.bodies.iter().enumerate() {
            if night || !b.condition.asleep {
                by_tile.entry(b.pos()).or_default().push(i);
            }
        }
        let near = i32::try_from(illness.near_tiles).unwrap_or(0);
        let permille = u64::from(if night {
            illness.night_near_permille
        } else {
            illness.day_near_permille
        });
        for s in sick {
            let (from, at) = (self.bodies[s].id, self.bodies[s].pos());
            for dy in -near..=near {
                for dx in -near..=near {
                    let Some(here) = by_tile.get(&Pos::new(at.x + dx, at.y + dy)) else {
                        continue;
                    };
                    let tiles = dx.unsigned_abs().max(dy.unsigned_abs());
                    for &j in here {
                        if j == s {
                            continue;
                        }
                        let id = self.bodies[j].id;
                        let b = self.breath.entry(id).or_insert_with(|| Breathed {
                            escaped: MILLION,
                            sources: Vec::new(),
                        });
                        b.escaped = b.escaped * (1000 - permille) / 1000;
                        let at = if let Some(k) = b.sources.iter().position(|x| x.from == from) {
                            k
                        } else {
                            b.sources.push(Source {
                                from,
                                nights: 0,
                                hours: 0,
                                tiles,
                            });
                            b.sources.len() - 1
                        };
                        let source = &mut b.sources[at];
                        if night {
                            source.nights += 1;
                        } else {
                            source.hours += 1;
                        }
                        source.tiles = source.tiles.min(tiles);
                    }
                }
            }
        }
    }

    /// The hearths counted for today, if they are not yet (a world loaded
    /// in the day): members and sick only, no cold night known.
    pub(crate) fn hearths_for_today(&mut self, rules: &Content) {
        if self.hearths.day != Some(self.today()) {
            self.count_hearths(rules, false);
        }
    }

    fn count_hearths(&mut self, rules: &Content, dawn: bool) {
        let cold_points = rules
            .needs
            .illness
            .as_ref()
            .map_or(u32::MAX, |i| i.cold_points);
        let mut counts: BTreeMap<Hearth, HearthCount> = BTreeMap::new();
        let mut cold = BTreeSet::new();
        for body in &self.bodies {
            let count = counts.entry(self.hearth_of(body, rules)).or_default();
            count.members += 1;
            if let Some(sick) = body.condition.sick
                && sick.showing
            {
                count.sick[sick.ailment.index()] += 1;
            }
            if dawn && body.condition.cold.points() >= cold_points {
                cold.insert(body.id);
            }
        }
        self.hearths = Hearths {
            day: Some(self.today()),
            counts,
            cold,
        };
    }

    /// A hearth's count today.
    #[must_use]
    pub fn hearth_count(&self, hearth: Hearth) -> HearthCount {
        self.hearths
            .counts
            .get(&hearth)
            .copied()
            .unwrap_or_default()
    }

    /// A body's illness at its own hour: an episode ending heals it or
    /// kills it; a healthy body draws whether it falls ill. True when it
    /// dies of it (its death is the caller's). `age` in thousandths of an
    /// age-year.
    pub(crate) fn illness_day(
        &mut self,
        index: usize,
        (rules, illness): (&Content, &Illness),
        age: u64,
        events: &mut Vec<Event>,
    ) -> bool {
        let today = self.today();
        let id = self.bodies[index].id;
        // What it breathed since its last draw is spent on this one.
        let breathed = self.breath.remove(&id);
        if let Some(sick) = self.bodies[index].condition.sick {
            if !sick.showing {
                if today >= sick.onset_day {
                    let body = &mut self.bodies[index];
                    body.condition.sick = Some(Sickness {
                        showing: true,
                        ..sick
                    });
                    events.push(Event::FellIll {
                        body: id,
                        ailment: sick.ailment,
                        at: body.pos(),
                    });
                }
                return false;
            }
            if today < sick.until_day {
                return false;
            }
            return self.episode_ends(index, (rules, illness), sick.ailment, age, events);
        }
        let chances = self.fall_chances(index, (rules, illness), age, breathed.as_ref());
        let day = u64::try_from(today).unwrap_or(0);
        let dice = self.life_dice();
        let roll = scatter::roll(dice, purpose::ILLNESS_FALL, &[u64::from(id.0), day]) % MILLION;
        let Some((ailment, caught)) = pick(chances, roll) else {
            return false;
        };
        let (least, most) = illness.incubation(ailment);
        let incubation = u64::from(least)
            + scatter::roll(dice, purpose::ILLNESS_INCUBATION, &[u64::from(id.0), day])
                % u64::from(most - least + 1);
        let onset_day = today + i64::try_from(incubation).unwrap_or(1);
        self.bodies[index].condition.sick = Some(Sickness {
            ailment,
            until_day: onset_day + i64::from(illness.days(ailment)),
            onset_day,
            showing: false,
            dry: false,
        });
        let (route, source) = match (ailment, caught) {
            (Ailment::Gut, _) => (Route::Swallowed, None),
            (Ailment::Chest, false) => (Route::Carried, None),
            (Ailment::Chest, true) => (
                Route::Breath,
                breathed.and_then(|b| {
                    b.sources
                        .into_iter()
                        .max_by_key(|s| (s.nights * 8 + s.hours, std::cmp::Reverse(s.from)))
                }),
            ),
        };
        events.push(Event::Infected {
            body: id,
            ailment,
            route,
            source,
            onset_day,
        });
        false
    }

    /// The end of an episode: death with the content's chance at its age
    /// (none from the old age, whose curve kills alone), times its
    /// thinness; else healed and safe from the ailment a while.
    fn episode_ends(
        &mut self,
        index: usize,
        (rules, illness): (&Content, &Illness),
        ailment: Ailment,
        age: u64,
        events: &mut Vec<Event>,
    ) -> bool {
        let needs = &rules.needs;
        let today = self.today();
        let id = self.bodies[index].id;
        let c = &self.bodies[index].condition;
        let reserve_percent =
            u32::try_from(c.reserve_left_j(needs) * 100 / c.reserve_j(needs).max(1)).unwrap_or(100);
        let dry = c.sick.is_some_and(|s| s.dry);
        let lost = c.weight_lost_ppm(needs, age, self.bodies[index].sex);
        let ppm = death_ppm(illness, lost, age, rules)
            * if dry {
                u64::from(illness.dry_death_percent)
            } else {
                100
            }
            / 100;
        let ppm = ppm.min(MILLION);
        let day = u64::try_from(today).unwrap_or(0);
        let died = ppm > 0
            && scatter::roll(
                self.life_dice(),
                purpose::ILLNESS_DEATH,
                &[u64::from(id.0), day],
            ) % MILLION
                < ppm;
        events.push(Event::IllnessEnded {
            body: id,
            ailment,
            died,
            reserve_percent,
            age_milli: age,
            dry,
        });
        if !died {
            let c = &mut self.bodies[index].condition;
            c.sick = None;
            c.immune
                .set(ailment, today + i64::from(illness.immune_days));
        }
        died
    }

    /// A healthy body's chances today to fall ill of each ailment, in
    /// millionths: its own (age, season, exposure) and what it caught from
    /// the breath of the sick near since its last draw (D68).
    fn fall_chances(
        &self,
        index: usize,
        (rules, illness): (&Content, &Illness),
        age: u64,
        breathed: Option<&Breathed>,
    ) -> [(u64, u64); 2] {
        let body = &self.bodies[index];
        let c = &body.condition;
        let today = self.today();
        let season = self.time().season;
        let days = u64::from(self.calendar.days_per_age_year().max(1));
        let place = self.hearth_place(body, rules);
        let mut chances = [(0, 0); 2];
        for ailment in Ailment::ALL {
            if today < c.immune.until(ailment) {
                continue;
            }
            let base = illness.episodes_permille(ailment, age) * 1000 / days
                * u64::from(illness.season_percent(ailment, season))
                / 100;
            let exposed = match ailment {
                Ailment::Gut => {
                    let fouled = 1000 + self.fouling(place) / u64::from(illness.fouling_reference);
                    let nursed = body
                        .carried_by
                        .and_then(|by| self.body(by))
                        .is_some_and(|carrier| !carrier.condition.is_weak(&rules.needs));
                    let nursed = if nursed {
                        illness.nursed_gut_percent
                    } else {
                        100
                    };
                    // Stale water drunk yesterday or today (amended 29
                    // November 2026).
                    let stale = match rules.water() {
                        Some(water) if self.drank_stale(body.id) => water.stale_gut_percent,
                        _ => 100,
                    };
                    base * fouled / 1000 * u64::from(nursed) / 100 * u64::from(stale) / 100
                }
                Ailment::Chest => {
                    let cold = if self.hearths.cold.contains(&body.id) {
                        illness.cold_chest_percent
                    } else {
                        100
                    };
                    base * u64::from(cold) / 100
                }
            };
            let caught = match ailment {
                Ailment::Gut => 0,
                Ailment::Chest => breathed.map_or(0, |b| MILLION - b.escaped),
            };
            chances[ailment.index()] = (exposed, caught);
        }
        chances
    }
}

/// The chance an episode ending kills, in millionths: the content's at
/// `age` (the real one times the clock's compression), times what the
/// gap between the body's weight and the weight it should have makes of
/// it at that age (`lost_ppm` millionths of that weight lost); none from
/// the life rule's old age.
fn death_ppm(illness: &Illness, lost_ppm: u64, age: u64, rules: &Content) -> u64 {
    if age / 1000 >= u64::from(rules.needs.life.old_age_from_years) {
        return 0;
    }
    let times = illness.underweight_death_ppm(age, lost_ppm);
    (illness.death_ppm(age) * times / MILLION).min(MILLION)
}

/// What `roll` (under a million) falls on along the day's chances laid end
/// to end, the gut's own and caught, then the chest's: the ailment, and
/// whether it was caught from the sick near. None past them all.
fn pick(chances: [(u64, u64); 2], roll: u64) -> Option<(Ailment, bool)> {
    let mut edge = 0;
    for ailment in Ailment::ALL {
        let (own, caught) = chances[ailment.index()];
        edge += own;
        if roll < edge {
            return Some((ailment, false));
        }
        edge += caught;
        if roll < edge {
            return Some((ailment, true));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Content;
    use crate::map::{Map, Terrain};
    use crate::time::{Calendar, Tick};
    use crate::{Death, Gauge, Sex};

    /// Four ticks a day, sixteen days a cycle, eight an age-year: a season
    /// of four days, as the vivarium's age-year of eight.
    fn calendar() -> Calendar {
        Calendar::new(2, 2).unwrap().with_cycle(16, 2).unwrap()
    }

    /// `needs.ron` with its illness, in a world where nobody thirsts,
    /// freezes or burns its reserve.
    fn rules() -> Content {
        let mut rules = Content::sample();
        rules.needs = ron::from_str(include_str!("../../../content/needs.ron")).unwrap();
        rules.needs.thirst_per_day = 0;
        rules.needs.cold_per_day_at_night = 0;
        rules.needs.hunger_per_day = 0;
        rules.needs.life.death_by_age = vec![(0, 0)];
        rules
    }

    fn illness(rules: &Content) -> &Illness {
        rules.needs.illness.as_ref().unwrap()
    }

    /// A world with the life rule on, at the first day of `season` (0
    /// spring … 3 winter) of its second cycle.
    fn world_in(season: u64) -> World {
        let mut w = World::empty(calendar(), Map::filled(256, 64, Terrain::Grass));
        w.set_life(true);
        w.tick = Tick((16 + season * 4) * w.calendar().ticks_per_day());
        w
    }

    fn person(w: &mut World, x: i32, years: u64) -> BodyId {
        let id = w.spawn_body(Pos::new(x, 5));
        let year = u64::from(w.calendar().days_per_age_year());
        w.set_birth(id, years * year, Sex::Female);
        id
    }

    fn index(w: &World, id: BodyId) -> usize {
        w.index_of(id).unwrap()
    }

    /// Today's chances of `id`, the hearths counted, with what it breathed.
    fn chances(w: &mut World, rules: &Content, id: BodyId) -> [(u64, u64); 2] {
        w.count_hearths(rules, true);
        let i = index(w, id);
        let age = w.age_milli(&w.bodies[i]);
        let breathed = w.breath.get(&id).cloned();
        w.fall_chances(i, (rules, illness(rules)), age, breathed.as_ref())
    }

    /// Makes `id` sick of `ailment`, its signs shown, for a few days.
    fn make_sick(w: &mut World, id: BodyId, ailment: Ailment) {
        let i = index(w, id);
        let until = w.today() + 4;
        w.bodies[i].condition.sick = Some(Sickness::showing(ailment, until));
    }

    fn person_at(w: &mut World, x: i32, y: i32) -> BodyId {
        let id = w.spawn_body(Pos::new(x, y));
        let year = u64::from(w.calendar().days_per_age_year());
        w.set_birth(id, 30 * year, Sex::Female);
        id
    }

    #[test]
    fn a_young_child_falls_ill_more_often_than_a_grown_body() {
        let rules = rules();
        let mut w = world_in(0);
        let child = person(&mut w, 10, 3);
        let grown = person(&mut w, 60, 30);
        let (c, g) = (
            chances(&mut w, &rules, child),
            chances(&mut w, &rules, grown),
        );
        // 500 against 200 ‰ an age-year of 8 days, in spring (100 %).
        assert_eq!(c[0].0, 62_500);
        assert_eq!(g[0].0, 25_000);
        assert_eq!(c[1].0, 62_500);
        assert_eq!(g[1].0, 25_000);
    }

    #[test]
    fn the_gut_rises_in_summer_and_the_chest_in_winter() {
        let rules = rules();
        let at = |season| {
            let mut w = world_in(season);
            let id = person(&mut w, 10, 30);
            chances(&mut w, &rules, id)
        };
        let (summer, winter) = (at(1), at(3));
        assert_eq!(summer[0].0, 25_000 * 150 / 100);
        assert_eq!(winter[0].0, 25_000 * 70 / 100);
        assert_eq!(summer[1].0, 25_000 * 50 / 100);
        assert_eq!(winter[1].0, 25_000 * 200 / 100);
    }

    #[test]
    fn a_fouled_camp_raises_the_gut_alone() {
        let rules = rules();
        let mut w = world_in(0);
        let id = person(&mut w, 10, 30);
        let place = w.hearth_place(&w.bodies[0], &rules);
        // 400 body-nights, the reference: twice the chance.
        w.fouling.insert(place, 400 * BODY_NIGHT);
        let c = chances(&mut w, &rules, id);
        assert_eq!(c[0].0, 50_000);
        assert_eq!(c[1].0, 25_000, "the chest is not the camp's");
    }

    #[test]
    fn the_fouling_gains_a_body_night_a_sleeper_and_fades_until_clean() {
        let rules = rules();
        let keep = u64::from(illness(&rules).fouling_keep_permille);
        let mut w = world_in(0);
        for x in 0..3 {
            person(&mut w, x, 30);
        }
        let place = place_of(&rules, Pos::new(0, 5));
        w.illness_dawn(&rules);
        assert_eq!(w.fouling(place), 3 * BODY_NIGHT);
        w.illness_dawn(&rules);
        assert_eq!(
            w.fouling(place),
            3 * BODY_NIGHT * keep / 1000 + 3 * BODY_NIGHT
        );
        // The sleepers gone, it fades, and once worth less than a
        // body-night the place is forgotten.
        w.bodies.clear();
        let mut dawns = 0;
        while w.fouling(place) > 0 {
            w.illness_dawn(&rules);
            dawns += 1;
        }
        // 5,874 thousandths fading to 958 a dawn: under one after 42.
        assert_eq!(dawns, 42);
        assert_eq!(w.fouled_places().count(), 0);
    }

    #[test]
    fn stale_water_drunk_raises_the_gut_alone_for_that_journee_and_the_next() {
        let mut rules = rules();
        rules.materials = Content::from_ron(
            include_str!("../../../content/materials.ron"),
            crate::content::SAMPLE_SPAWNS,
            crate::content::SAMPLE_MOVEMENT,
            crate::content::SAMPLE_NEEDS,
        )
        .unwrap()
        .materials;
        let water = rules
            .water()
            .expect("needs.ron has the water's rules")
            .clone();
        let mut w = world_in(0);
        let id = person(&mut w, 5, 30);
        let clean = chances(&mut w, &rules, id);
        // A hollow of water kept past its journées, drunk from.
        let bark = w.spawn_hollow("birch_bark", 200, Pos::new(5, 5), &rules);
        w.pour_now(bark, 2000, &rules);
        let day = w.calendar().ticks_per_day();
        w.tick = Tick(w.tick.0 + u64::from(water.stale_days) * day);
        assert!(w.water_is_stale(bark, &rules));
        let i = index(&w, id);
        w.bodies[i].condition.thirst = Gauge::at(40);
        let mut events = Vec::new();
        w.drink_from(id, bark, &rules, &mut events);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::DrankFrom { stale: true, .. }))
        );
        let after = chances(&mut w, &rules, id);
        let times = u64::from(water.stale_gut_percent);
        assert_eq!(after[0].0, clean[0].0 * times / 100, "the gut, three times");
        assert_eq!(after[1], clean[1], "not the chest");
        // The next journée still; the one after, no more.
        w.tick = Tick(w.tick.0 + day);
        assert_eq!(chances(&mut w, &rules, id)[0].0, clean[0].0 * times / 100);
        w.tick = Tick(w.tick.0 + day);
        assert!(!w.drank_stale(id));
        // Fresh water does nothing to it (the season has turned: the
        // gut's chance is that day's own).
        let before = chances(&mut w, &rules, id);
        let fresh = w.spawn_hollow("birch_bark", 200, Pos::new(5, 5), &rules);
        w.pour_now(fresh, 2000, &rules);
        w.bodies[i].condition.thirst = Gauge::at(40);
        w.drink_from(id, fresh, &rules, &mut Vec::new());
        assert_eq!(chances(&mut w, &rules, id), before);
    }

    #[test]
    fn a_cold_night_raises_the_chest() {
        let rules = rules();
        let mut w = world_in(0);
        let id = person(&mut w, 10, 30);
        w.bodies[0].condition.cold = Gauge::at(100);
        let c = chances(&mut w, &rules, id);
        assert_eq!(c[1].0, 25_000 * 150 / 100);
        assert_eq!(c[0].0, 25_000);
    }

    #[test]
    fn an_infant_nursed_by_a_carrier_not_weak_is_spared_the_gut() {
        let rules = rules();
        let mut w = world_in(0);
        let mother = person(&mut w, 10, 25);
        let infant = person(&mut w, 10, 0);
        assert!(w.carry(mother, infant));
        // 500 ‰ an age-year at birth, 30 % of it nursed.
        assert_eq!(chances(&mut w, &rules, infant)[0].0, 62_500 * 30 / 100);
        let i = index(&w, mother);
        let reserve = w.bodies[i].condition.reserve_j(&rules.needs);
        w.bodies[i].condition.deficit_j = reserve * 90 / 100;
        assert_eq!(
            chances(&mut w, &rules, infant)[0].0,
            62_500,
            "weak, she spares nothing"
        );
    }

    /// The breath passes within `near_tiles` alone (D68): a night lain
    /// near one sick of the chest, 5 %; beyond, nothing; never the gut.
    #[test]
    fn a_night_near_one_sick_of_the_chest_passes_it_and_farther_nothing() {
        let rules = rules();
        let mut w = world_in(0);
        let sick = person_at(&mut w, 10, 5);
        make_sick(&mut w, sick, Ailment::Chest);
        let side = person_at(&mut w, 10, 5);
        let two = person_at(&mut w, 12, 7);
        let three = person_at(&mut w, 13, 5);
        w.illness_dawn(&rules);
        assert_eq!(chances(&mut w, &rules, side)[1].1, 50_000, "one night, 5 %");
        assert_eq!(
            chances(&mut w, &rules, two)[1].1,
            50_000,
            "two tiles is near"
        );
        assert_eq!(chances(&mut w, &rules, three)[1].1, 0, "three is not");
        assert_eq!(
            chances(&mut w, &rules, side)[0].1,
            0,
            "the gut never by breath"
        );
        let source = w.breath[&two].sources[0];
        assert_eq!(
            (source.from, source.nights, source.hours, source.tiles),
            (sick, 1, 0, 2)
        );
    }

    /// Two sick near, or two nights: the chances to escape multiply.
    #[test]
    fn the_escapes_from_each_sick_multiply() {
        let rules = rules();
        let mut w = world_in(0);
        for x in [9, 11] {
            let sick = person_at(&mut w, x, 5);
            make_sick(&mut w, sick, Ailment::Chest);
        }
        let between = person_at(&mut w, 10, 5);
        w.illness_dawn(&rules);
        // 1 − 0.95 × 0.95.
        assert_eq!(chances(&mut w, &rules, between)[1].1, 97_500);
    }

    /// An hour awake near one sick awake, 1 %; asleep, the hour passes
    /// nothing (the night is counted at dawn).
    #[test]
    fn an_hour_awake_near_one_sick_awake_passes_a_hundredth() {
        let rules = rules();
        let mut w = world_in(0);
        let sick = person_at(&mut w, 10, 5);
        make_sick(&mut w, sick, Ailment::Chest);
        let awake = person_at(&mut w, 11, 5);
        let asleep = person_at(&mut w, 9, 5);
        let i = index(&w, asleep);
        w.bodies[i].condition.asleep = true;
        w.illness_hour(&rules);
        assert_eq!(chances(&mut w, &rules, awake)[1].1, 10_000);
        assert_eq!(chances(&mut w, &rules, asleep)[1].1, 0);
        let i = index(&w, sick);
        w.bodies[i].condition.asleep = true;
        w.illness_hour(&rules);
        assert_eq!(
            chances(&mut w, &rules, awake)[1].1,
            10_000,
            "the sick asleep, nothing more"
        );
    }

    /// The chest breathes from the journée before its signs to its end; the
    /// gut never.
    #[test]
    fn the_chest_breathes_from_the_journee_before_its_signs() {
        let caught = Sickness {
            ailment: Ailment::Chest,
            until_day: 14,
            onset_day: 10,
            showing: false,
            dry: false,
        };
        assert!(!caught.breathes(8));
        assert!(caught.breathes(9));
        assert!(caught.breathes(13));
        let gut = Sickness {
            ailment: Ailment::Gut,
            ..caught
        };
        assert!(!gut.breathes(11));
    }

    /// One sick of the gut, its signs shown, fouls where it sleeps as three.
    #[test]
    fn one_sick_of_the_gut_fouls_its_place_as_three() {
        let rules = rules();
        let nights = u64::from(illness(&rules).gut_sick_fouling_nights);
        let mut w = world_in(0);
        let sick = person_at(&mut w, 3, 5);
        make_sick(&mut w, sick, Ailment::Gut);
        person_at(&mut w, 4, 5);
        w.illness_dawn(&rules);
        assert_eq!(
            w.fouling(place_of(&rules, Pos::new(3, 5))),
            (nights + 1) * BODY_NIGHT
        );
    }

    /// Caught, an episode is silent for its incubation: no slower pace,
    /// nothing others see, `Infected` told; its signs show on its onset day
    /// at the body's own hour, `FellIll` told then.
    #[test]
    fn a_catch_is_silent_until_its_signs_show() {
        let mut rules = rules();
        {
            let ill = rules.needs.illness.as_mut().unwrap();
            ill.gut_by_age = vec![(0, 0)];
            ill.chest_by_age = vec![(0, 1000)];
            ill.chest_season_percent.spring = 800;
            ill.chest_incubation_days = (2, 2);
            ill.death_real_ppm_by_age = vec![(0, 0)];
        }
        let mut w = world_in(0);
        let id = person(&mut w, 0, 30);
        let mut events = Vec::new();
        let per_day = w.calendar().ticks_per_day();
        let (mut infected, mut fell) = (None, None);
        for _ in 0..per_day * 6 {
            w.step(&rules, &mut events);
            for e in events.drain(..) {
                match e {
                    Event::Infected {
                        body,
                        route,
                        source,
                        onset_day,
                        ..
                    } if body == id => {
                        assert_eq!((route, source), (Route::Carried, None));
                        infected = Some((w.today(), onset_day));
                        let c = &w.body(id).unwrap().condition;
                        assert!(!c.sick.unwrap().showing);
                        // Its pace a well body's: its fast alone slows it
                        // (its liver's sugar, lot 1d).
                        let mut well = c.clone();
                        well.sick = None;
                        assert_eq!(
                            c.pace_percent(&rules.needs),
                            well.pace_percent(&rules.needs),
                            "nothing felt yet"
                        );
                    }
                    Event::FellIll { body, .. } if body == id => {
                        fell = Some(w.today());
                        let c = &w.body(id).unwrap().condition;
                        assert_eq!(c.showing(), Some(Ailment::Chest));
                        let mut well = c.clone();
                        well.sick = None;
                        assert_eq!(
                            c.pace_percent(&rules.needs),
                            well.pace_percent(&rules.needs),
                            "no slower pace written"
                        );
                    }
                    _ => {}
                }
            }
            if fell.is_some() {
                break;
            }
        }
        let (day, onset) = infected.expect("caught");
        assert_eq!(onset, day + 2);
        assert_eq!(fell, Some(onset));
    }

    /// The study's small test (a), in the world's own law: one sick of the
    /// chest among bodies lying within two tiles and others farther; over
    /// its episode, the near catch it and the far never do.
    #[test]
    fn a_chest_case_passes_to_those_lying_near_alone() {
        let mut rules = rules();
        {
            let ill = rules.needs.illness.as_mut().unwrap();
            ill.gut_by_age = vec![(0, 0)];
            ill.chest_by_age = vec![(0, 0)];
            ill.death_real_ppm_by_age = vec![(0, 0)];
        }
        let mut w = world_in(0);
        let sick = person_at(&mut w, 20, 20);
        let i = index(&w, sick);
        let today = w.today();
        w.bodies[i].condition.sick = Some(Sickness {
            ailment: Ailment::Chest,
            until_day: today + 5,
            onset_day: today + 1,
            showing: false,
            dry: false,
        });
        let mut near = BTreeSet::new();
        let mut far = BTreeSet::new();
        for dy in -2..=2 {
            for dx in -2..=2 {
                if (dx, dy) != (0, 0) {
                    near.insert(person_at(&mut w, 20 + dx, 20 + dy));
                }
                far.insert(person_at(&mut w, 40 + dx * 3, 20 + dy * 3));
            }
        }
        let mut events = Vec::new();
        let (mut near_cases, mut far_cases) = (0, 0);
        for _ in 0..w.calendar().ticks_per_day() * 8 {
            w.step(&rules, &mut events);
            for e in events.drain(..) {
                if let Event::Infected {
                    body,
                    route,
                    source,
                    ..
                } = e
                {
                    assert_eq!(route, Route::Breath);
                    let from = source.map(|s| s.from).unwrap();
                    assert!(
                        from == sick || near.contains(&from),
                        "from the sick or a near caught"
                    );
                    if near.contains(&body) {
                        near_cases += 1;
                    } else if far.contains(&body) {
                        far_cases += 1;
                    }
                }
            }
        }
        assert_eq!(far_cases, 0, "none caught beyond two tiles");
        assert!(near_cases >= 1, "the near catch it: {near_cases}");
    }

    /// The sick body (D68, amended 3 December 2026): its fever burns 15 %
    /// of its need more, it can eat three quarters of a day, its fatigues
    /// rise half as fast again; nothing while it incubates.
    #[test]
    fn a_sick_body_burns_more_eats_less_and_tires_faster() {
        let rules = rules();
        let needs = &rules.needs;
        let ill = illness(&rules);
        let mut c = crate::Condition::healthy();
        let need = c.need_j_per_day(needs);
        let rest = crate::content::Exertion::Rest {
            asleep: false,
            fed: true,
        };
        let healthy_burn = c.burn_j_per_day(needs, rest);
        c.deficit_j = c.reserve_j(needs);
        let healthy_room = c.room_j(needs);
        c.sick = Some(Sickness {
            showing: false,
            ..Sickness::showing(Ailment::Chest, 10)
        });
        assert_eq!(c.burn_j_per_day(needs, rest), healthy_burn, "incubating");
        c.sick = Some(Sickness::showing(Ailment::Chest, 10));
        assert_eq!(
            c.burn_j_per_day(needs, rest),
            healthy_burn + need * u64::from(ill.fever_percent) / 100
        );
        assert_eq!(
            c.room_j(needs),
            healthy_room * u64::from(ill.sick_appetite_percent) / 100
        );
        let before = c.spent();
        let mut after = before;
        after.short += 1000;
        after.deep += 2000;
        c.set_spent(needs, before, after);
        assert_eq!((c.tiredness.0, c.weariness.0), (1500, 3000));
        // A fall comes as it comes.
        c.set_spent(needs, c.spent(), before);
        assert_eq!((c.tiredness.0, c.weariness.0), (0, 0));
    }

    /// The gut loses water: its thirst rises 175 % as fast as a healthy
    /// body's beside it.
    #[test]
    fn a_sick_body_of_the_gut_thirsts_faster() {
        let mut rules = rules();
        rules.needs.thirst_per_day = 100;
        let mut w = world_in(0);
        let sick = person_at(&mut w, 3, 5);
        let well = person_at(&mut w, 30, 5);
        let i = index(&w, sick);
        w.bodies[i].condition.sick = Some(Sickness::showing(Ailment::Gut, 99));
        w.fare(&rules, false, false, &mut Vec::new());
        let thirst = |w: &World, id| w.body(id).unwrap().condition.thirst.0;
        let percent = 100 + u64::from(illness(&rules).gut_thirst_percent);
        let (s, h) = (thirst(&w, sick), thirst(&w, well));
        assert!(h > 0);
        assert!(s.abs_diff(h * percent / 100) <= 1, "{s} against {h}");
    }

    /// Dried at a dawn of its episode, an episode kills three times as
    /// often; others see its signs, never while it incubates.
    #[test]
    fn a_dried_body_dies_more_and_others_see_signs_alone() {
        let mut rules = rules();
        rules.needs.illness.as_mut().unwrap().death_real_ppm_by_age = vec![(0, 2_000)];
        let mut w = world_in(0);
        let id = person(&mut w, 0, 30);
        let today = w.today();
        w.bodies[0].condition.sick = Some(Sickness::showing(Ailment::Gut, today));
        let dry_at = illness(&rules).dry_thirst_points;
        w.bodies[0].condition.thirst = Gauge::at(dry_at);
        w.illness_dawn(&rules);
        assert!(w.bodies[0].condition.sick.unwrap().dry);
        let mut events = Vec::new();
        let age = w.age_milli(&w.bodies[0]);
        let ill = rules.needs.illness.clone().unwrap();
        w.illness_day(0, (&rules, &ill), age, &mut events);
        assert!(matches!(
            events[..],
            [Event::IllnessEnded { dry: true, .. }]
        ));
        let s = Sickness::showing(Ailment::Chest, 3);
        assert_eq!(s.symptoms(), &[Symptom::Coughs, Symptom::Shivers]);
        assert!(s.symptoms().iter().all(|g| g.felt_in() == Ailment::Chest));
        let silent = Sickness {
            showing: false,
            ..s
        };
        assert_eq!(silent.symptoms(), &[] as &[Symptom]);
        let _ = id;
    }

    #[test]
    fn a_healed_body_is_safe_from_that_ailment_a_while_alone() {
        let mut rules = rules();
        rules.needs.illness.as_mut().unwrap().death_real_ppm_by_age = vec![(0, 0)];
        let mut w = world_in(0);
        let id = person(&mut w, 0, 30);
        let today = w.today();
        w.bodies[0].condition.sick = Some(Sickness::showing(Ailment::Chest, today));
        let mut events = Vec::new();
        let age = w.age_milli(&w.bodies[0]);
        let ill = rules.needs.illness.clone().unwrap();
        assert!(!w.illness_day(0, (&rules, &ill), age, &mut events));
        assert_eq!(w.bodies[0].condition.sick, None, "healed");
        let days = i64::from(ill.immune_days);
        assert_eq!(
            w.bodies[0].condition.immune.until(Ailment::Chest),
            today + days
        );
        assert!(matches!(
            events[..],
            [Event::IllnessEnded {
                ailment: Ailment::Chest,
                died: false,
                ..
            }]
        ));
        let c = chances(&mut w, &rules, id);
        assert_eq!(c[1], (0, 0), "safe from the chest");
        assert_eq!(c[0].0, 25_000, "not from the gut");
        w.tick = Tick(w.tick.0 + u64::try_from(days).unwrap() * w.calendar().ticks_per_day());
        // Four days on, summer: the chest at half.
        assert_eq!(chances(&mut w, &rules, id)[1].0, 12_500, "safe no more");
    }

    /// The gap from the weight a body should have, from what exists: a
    /// man's fat reserve is 8.6 % of his 50.9 kg, a woman's 14.1 % of her
    /// 43.3 kg, a child of two's 14.6 % of its 12 kg; and an episode's
    /// death follows that gap, on a curve steeper for the young.
    #[test]
    fn an_episode_kills_by_age_and_by_the_weight_the_body_lost() {
        let rules = rules();
        let (ill, needs) = (illness(&rules), &rules.needs);
        let empty = |age, sex| needs.weight_lost_ppm((1_000_000, 0), age, sex);
        assert_eq!(needs.weight_lost_ppm((0, 0), 30_000, Sex::Male), 0);
        assert_eq!(empty(30_000, Sex::Male), 85_756);
        assert_eq!(empty(30_000, Sex::Female), 141_245);
        assert_eq!(empty(2_000, Sex::Male), 145_500);
        assert_eq!(
            needs.weight_lost_ppm((1_000_000, 1_000_000), 30_000, Sex::Male),
            389_292,
            "all a man can lose: his fat and his last reserve"
        );
        let full = death_ppm(ill, 0, 30_000, &rules);
        // 375 millionths at thirty, the real one, times the compression.
        assert_eq!(ill.death_compression, 40);
        assert_eq!(full, 15_000, "15 ‰ an episode at thirty");
        // A grown body: 1.3 times at 8.6 % lost, twice at 20 % and beyond.
        assert_eq!(death_ppm(ill, 86_000, 30_000, &rules), full * 130 / 100);
        assert_eq!(death_ppm(ill, 43_000, 30_000, &rules), full * 115 / 100);
        assert_eq!(death_ppm(ill, 200_000, 30_000, &rules), full * 2);
        assert_eq!(death_ppm(ill, 390_000, 30_000, &rules), full * 2);
        // Under five: Olofin's bands at their middles.
        let young = death_ppm(ill, 0, 3_000, &rules);
        assert_eq!(young, 55_000);
        assert_eq!(death_ppm(ill, 123_000, 3_000, &rules), young * 160 / 100);
        assert_eq!(death_ppm(ill, 193_000, 3_000, &rules), young * 340 / 100);
        assert_eq!(death_ppm(ill, 256_000, 3_000, &rules), young * 1160 / 100);
        assert_eq!(death_ppm(ill, 500_000, 3_000, &rules), young * 1160 / 100);
        // Between five and grown, the two curves mixed along the age
        // (réglé): at 19.3 % lost, 3.4 times at five, 1.96 at eighteen.
        assert_eq!(ill.underweight_death_ppm(5_000, 193_000), 3_400_000);
        assert_eq!(ill.underweight_death_ppm(18_000, 193_000), 1_957_017);
        assert_eq!(ill.underweight_death_ppm(11_500, 193_000), 2_678_508);
        assert_eq!(death_ppm(ill, 0, 0, &rules), 200_000, "a newborn");
        assert_eq!(
            death_ppm(ill, 390_000, 70_000, &rules),
            0,
            "from the old age the curve kills alone"
        );
    }

    #[test]
    fn an_episode_lasts_its_days_then_kills_as_drawn() {
        let mut rules = rules();
        {
            let ill = rules.needs.illness.as_mut().unwrap();
            // Certain: everyone falls ill of the gut and dies of it.
            ill.gut_by_age = vec![(0, 1000)];
            ill.chest_by_age = vec![(0, 0)];
            ill.gut_season_percent.spring = 800;
            ill.death_real_ppm_by_age = vec![(0, 25_000)];
        }
        let mut w = world_in(0);
        let id = person(&mut w, 0, 30);
        let mut events = Vec::new();
        let per_day = w.calendar().ticks_per_day();
        let mut fell = None;
        let mut died = None;
        for _ in 0..per_day * 8 {
            w.step(&rules, &mut events);
            for e in events.drain(..) {
                match e {
                    Event::FellIll { body, ailment, .. } if body == id => {
                        assert_eq!(ailment, Ailment::Gut);
                        fell = Some(w.today());
                        assert!(w.body(id).unwrap().condition.sick.is_some());
                        let c = &w.body(id).unwrap().condition;
                        let mut well = c.clone();
                        well.sick = None;
                        assert_eq!(
                            c.pace_percent(&rules.needs),
                            well.pace_percent(&rules.needs),
                            "slower by its fatigue alone, rested here"
                        );
                    }
                    Event::BodyDied { body, cause, .. } if body == id => {
                        assert_eq!(cause, Death::Illness);
                        died = Some(w.today());
                    }
                    _ => {}
                }
            }
        }
        let (fell, died) = (fell.expect("fell ill"), died.expect("died"));
        assert_eq!(died - fell, 2, "the gut lasts two days");
    }

    #[test]
    fn without_the_section_nobody_falls_ill_and_no_place_fouls() {
        let mut rules = rules();
        rules.needs.illness = None;
        rules.needs.life.death_by_age = vec![(0, 0)];
        let mut w = world_in(0);
        for x in 0..20 {
            person(&mut w, x, 3);
        }
        let mut events = Vec::new();
        w.advance(20 * w.calendar().ticks_per_day(), &rules, &mut events);
        assert!(!events.iter().any(|e| matches!(e, Event::FellIll { .. })));
        assert!(w.bodies.iter().all(|b| b.condition.sick.is_none()));
        assert_eq!(w.fouled_places().count(), 0);
    }

    #[test]
    fn a_healthy_world_is_stored_as_before_and_a_sick_one_comes_back() {
        let rules = rules();
        let mut w = world_in(0);
        person(&mut w, 0, 30);
        let healthy = serde_json::to_string(&w).unwrap();
        assert!(!healthy.contains("sick") && !healthy.contains("immune"));
        assert!(!healthy.contains("fouling"));
        w.bodies[0].condition.sick = Some(Sickness::showing(Ailment::Gut, 40));
        w.bodies[0].condition.immune.set(Ailment::Chest, 33);
        w.illness_dawn(&rules);
        let back: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        assert_eq!(back.bodies[0].condition.sick, w.bodies[0].condition.sick);
        assert_eq!(
            back.bodies[0].condition.immune,
            w.bodies[0].condition.immune
        );
        assert_eq!(back.fouling, w.fouling);
    }

    #[test]
    fn the_draw_falls_on_the_own_chances_then_the_caught_ones_in_order() {
        let chances = [(100, 50), (200, 10)];
        assert_eq!(pick(chances, 0), Some((Ailment::Gut, false)));
        assert_eq!(pick(chances, 120), Some((Ailment::Gut, true)));
        assert_eq!(pick(chances, 150), Some((Ailment::Chest, false)));
        assert_eq!(pick(chances, 355), Some((Ailment::Chest, true)));
        assert_eq!(pick(chances, 360), None);
    }
}
