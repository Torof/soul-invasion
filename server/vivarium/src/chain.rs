//! La chaîne du manque (24 November 2026, the project lead: "c'est les
//! bonnes métriques… Déménager, l'épuisement, aller loin très important,
//! la vie, les couples, explorer très important"): the few measures the
//! data did not hold yet, kept as cheap counters beside the run.
//!
//! What the lab works out from the rest of the data (what is eaten, the
//! distances at noon, the moves, the births and deaths, the couples) is
//! not here. Here: what the people need and walk and how long they work at
//! a plant, by tribe and year; why the grown bodies away from home at dawn
//! lie there; how far each looking day went from home; and (25 November
//! 2026) each outing from home, its nights out and how far it went, and
//! what the bodies chose at their point of no return. A measure only:
//! it reads the world and the minds, and changes nothing.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use sim::brain::{Act, Brains, News, TripChoice, TripWhen};
use sim::content::Content;
use sim::map::{FinePos, Pos};
use sim::{Blockage, BodyId, Event, World};

use crate::{Person, home_of, tiles_apart, tribe_name};

/// A tribe's year (`(tribe, year)`, the season's year from 1): what the
/// living needed, walked and worked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChainYear {
    /// The living, counted once a game hour: person-hours.
    pub lived_hours: u64,
    /// Of them, those past infancy: the walkers.
    pub walker_hours: u64,
    /// What the living burn, a twenty-fourth of their day's need each
    /// hour, in joules (an infant burns nothing, a nursing woman more).
    pub need_j: u64,
    /// What their walking cost on top, as the world charges it, in joules.
    pub walk_j: u64,
    /// The walkers' walking, in millimetres.
    pub walked_mm: u64,
    /// Ticks a walker spent at a work (gathering at a plant, D45).
    pub gathering_ticks: u64,
}

/// Why a grown body away from home at dawn lies there (the dawns of
/// `nights_out`, by age-year from the first, in the same order), by how it
/// lay down last.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AwayWhy {
    /// Overcome on its feet (amended 3 December 2026): asleep without
    /// lying down, standing or walking, its pressure at the collapse; or,
    /// without the law of sleep, its fatigue full.
    pub exhausted: u32,
    /// Of them, overcome while it walked.
    pub exhausted_walking: u32,
    /// Lay down by its mind lost in the dark (since dawn it got lost).
    pub lost: u32,
    /// Lay down by its mind, its walk home stopped with no way left it
    /// knows since dawn.
    pub no_way: u32,
    /// Of them, by what barred that walk home: water, rock, no way seen,
    /// or nothing told.
    pub no_way_by: [u32; 4],
    /// Lay down by its mind where it stood, having chosen, in the dark or
    /// drowsy, to lie there rather than walk home.
    pub chose_here: u32,
    /// Lay down by its mind away for none of the reasons above.
    pub lay_other: u32,
    /// Lay down where it stood, its way being to sleep out (D50).
    pub sleep_out: u32,
    /// Lay down where it stood, holding a goal beyond a day (D56).
    pub goal: u32,
    /// Lay down where it stood out on a trip it chose (25 November 2026).
    pub trip: u32,
    /// Lay down within the fire's reach of its home: the home moved since.
    pub lay_at_home: u32,
    /// Awake at dawn and never lay down since the dawn before: it walked
    /// or stood the night through.
    pub awake: u32,
    /// Awake at dawn, having lain down since the dawn before and risen in
    /// the night (to drink, called away): on its feet away from home.
    pub woke: u32,
    /// Asleep, its lying down not seen (since the run's first tick).
    pub unseen: u32,
    /// The fatigue at lying down of those who lay down, summed, and how
    /// many.
    pub fatigue: (u64, u32),
}

impl AwayWhy {
    /// Adds `w`'s dawns to these.
    fn add(&mut self, w: &Self) {
        self.exhausted += w.exhausted;
        self.exhausted_walking += w.exhausted_walking;
        self.lost += w.lost;
        self.no_way += w.no_way;
        self.chose_here += w.chose_here;
        self.lay_other += w.lay_other;
        for (sum, add) in self.no_way_by.iter_mut().zip(w.no_way_by) {
            *sum += add;
        }
        self.sleep_out += w.sleep_out;
        self.goal += w.goal;
        self.trip += w.trip;
        self.lay_at_home += w.lay_at_home;
        self.awake += w.awake;
        self.woke += w.woke;
        self.unseen += w.unseen;
        self.fatigue.0 += w.fatigue.0;
        self.fatigue.1 += w.fatigue.1;
    }
}

/// How a body lay down last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lay {
    Exhausted { walking: bool },
    Lost,
    NoWay(usize),
    ChoseHere,
    Other,
    SleepOut,
    Goal,
    Trip,
    AtHome,
}

/// What the probe keeps of a living body between ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Track {
    tribe: u8,
    at: FinePos,
    asleep: bool,
    /// The tick it last rose.
    rose: u64,
    /// Its last lying down, with its fatigue, the tick then and where it
    /// lay.
    lay: Option<(Lay, u32, u64, Pos)>,
    /// What its mind told of its way home since dawn (amended 3 December
    /// 2026): lost, stopped with no way (by what), chose to lie out.
    told: Told,
    /// The farthest it stood from home since its last day closed, on the
    /// longer axis, looked at once a game minute.
    far: u32,
    /// The dawns it woke away from home since it last woke at home.
    out_nights: u32,
    /// The farthest it stood from home since it last woke at home.
    out_far: u32,
    /// Who it was when its outing began (25 November 2026).
    out_who: Option<Who>,
}

/// Who a body was when an outing began (25 November 2026): its will, a
/// parent of a living child under 8, under 16, its sex, its age.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Who {
    /// Its will, 0 to 100.
    pub will: u8,
    /// A parent of a living child under 8 age-years.
    pub parent_under_8: bool,
    /// A parent of a living child under 16 age-years.
    pub parent_under_16: bool,
    /// A woman.
    pub female: bool,
    /// Its age, in whole age-years.
    pub age_years: u32,
}

impl Who {
    pub(crate) fn of(world: &World, brains: &Brains, body: &sim::Body) -> Self {
        let id = body.id();
        let youngest = world
            .bodies()
            .iter()
            .filter(|c| {
                c.condition().vitality.points() > 0
                    && (c.mother() == Some(id) || c.father() == Some(id))
            })
            .map(|c| world.age_milli(c))
            .min();
        Self {
            will: brains.mind(id).map_or(0, sim::brain::Mind::will),
            parent_under_8: youngest.is_some_and(|a| a < 8_000),
            parent_under_16: youngest.is_some_and(|a| a < 16_000),
            female: body.sex() == sim::content::Sex::Female,
            age_years: u32::try_from(world.age_milli(body) / 1000).unwrap_or(u32::MAX),
        }
    }
}

/// An outing from home (25 November 2026): the dawn it woke home again,
/// the tribe, the nights it slept away (0: back by the next dawn), the
/// farthest from home, in tiles on the longer axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outing {
    /// The day it woke home again.
    pub day: u64,
    /// The tribe, 0 or 1.
    pub tribe: u8,
    /// The nights away.
    pub nights: u32,
    /// The farthest from home, in tiles on the longer axis.
    pub tiles: u32,
    /// Who it was when the outing began.
    pub who: Who,
}

/// A looking day (`Act::Looked`): the day it closed, the tribe, the
/// farthest point from home, in tiles on the longer axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    /// The day it closed.
    pub day: u64,
    /// The tribe, 0 or 1.
    pub tribe: u8,
    /// The farthest from home, in tiles on the longer axis.
    pub tiles: u32,
}

/// The probe of the scarcity chain.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chain {
    /// By tribe and season's year.
    pub years: BTreeMap<(u8, u64), ChainYear>,
    /// By age-year from the first, as `nights_out`.
    pub away: Vec<AwayWhy>,
    /// Every looking day, in order.
    pub looks: Vec<Look>,
    /// Every outing of a grown body beyond the fire's reach of its home,
    /// as it ended (25 November 2026).
    pub outings: Vec<Outing>,
    /// What the bodies chose away from home (25 November 2026): at the
    /// point of no return, then on a morning away; each home, stay, on.
    pub turns: [[u32; 3]; 2],
    tracks: sim::table::ById<BodyId, Track>,
    /// The tick of the last dawn.
    last_dawn: u64,
    ticks_per_hour: u64,
    ticks_per_minute: u64,
}

/// What a mind told since dawn of its way home (amended 3 December 2026);
/// a walk home stopped counts only if the body has not moved since.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Told {
    lost: bool,
    /// Its walk home stopped with no way left, by what barred it
    /// ([`blockage_index`]).
    no_way: Option<usize>,
    chose_here: bool,
}

fn blockage_index(b: Option<Blockage>) -> usize {
    match b {
        Some(Blockage::Water) => 0,
        Some(Blockage::Rock) => 1,
        Some(Blockage::NoWay) => 2,
        None => 3,
    }
}

/// How `body` falls asleep now: overcome on its feet (not lying down,
/// amended 3 December 2026), else by its mind's way, goal, or home within
/// `reach`, else by what its mind told of its way home since dawn.
fn lay_of(
    body: &sim::Body,
    mind: Option<&sim::brain::Mind>,
    (told, walking, day): (Told, bool, u64),
    reach: u32,
) -> Lay {
    if !body.is_lying() || body.condition().fatigue.is_full() {
        return Lay::Exhausted { walking };
    }
    let Some(m) = mind else {
        return Lay::AtHome;
    };
    let away = tiles_apart(body.pos(), m.home()) > reach;
    if away && m.on_trip(day) {
        Lay::Trip
    } else if m.ways().sleep_out {
        Lay::SleepOut
    } else if m.holds_goal() {
        Lay::Goal
    } else if tiles_apart(body.pos(), m.home()) <= reach {
        Lay::AtHome
    } else if told.lost {
        Lay::Lost
    } else if let Some(by) = told.no_way {
        Lay::NoWay(by)
    } else if told.chose_here {
        Lay::ChoseHere
    } else {
        Lay::Other
    }
}

impl Chain {
    /// A probe for a day of `ticks_per_day` ticks.
    #[must_use]
    pub fn new(ticks_per_day: u64) -> Self {
        Self {
            ticks_per_hour: (ticks_per_day / 24).max(1),
            ticks_per_minute: (ticks_per_day / 1440).max(1),
            ..Self::default()
        }
    }

    /// After a tick and its events were read: the walk, the work, the
    /// need, how each body lay down, the dawn's bodies away. `year` is the
    /// season's year whose ticks elapse.
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
        people: &BTreeMap<BodyId, Person>,
        (tick, year): (u64, u64),
        nights: &crate::nights::NightsProbe,
    ) {
        let dawn = events.iter().any(|e| matches!(e, Event::DayStarted { .. }));
        let hourly = tick.is_multiple_of(self.ticks_per_hour);
        let minute = tick.is_multiple_of(self.ticks_per_minute);
        let needs = &content.needs;
        let reach = needs.trials.imitate_tiles;
        let mut acc = [ChainYear::default(); 2];
        for b in world.bodies() {
            let id = b.id();
            let c = b.condition();
            if c.vitality.points() == 0 {
                continue;
            }
            let t = self.tracks.get_or_insert_with(id, || Track {
                tribe: people.get(&id).map_or(0, |p| p.tribe),
                at: b.at(),
                asleep: c.asleep,
                lay: None,
                told: Told::default(),
                far: 0,
                out_nights: 0,
                out_far: 0,
                out_who: None,
                rose: 0,
            });
            let y = &mut acc[usize::from(t.tribe.min(1))];
            let walker = !world.is_infant(b, content);
            if walker {
                let (dx, dy) = (i64::from(b.at().x - t.at.x), i64::from(b.at().y - t.at.y));
                let mm = u64::try_from(dx * dx + dy * dy).unwrap_or(0).isqrt();
                if mm > 0 {
                    y.walked_mm += mm;
                    y.walk_j +=
                        u64::from(needs.walk_j_per_m) * mm * u64::from(c.size_permille.min(1000))
                            / 1_000_000;
                }
                y.gathering_ticks += u64::from(b.work().is_some());
            }
            let moved = t.at != b.at();
            t.at = b.at();
            if moved {
                // A walk stopped earlier and taken up again is no reason
                // to lie down tonight: only the last stop before lying is.
                t.told.no_way = None;
            }
            if hourly {
                y.lived_hours += 1;
                y.walker_hours += u64::from(walker);
                y.need_j += c.need_j_per_day(needs) / 24;
            }
            // Its mind looked up only when read: a body lies down or
            // is measured from home a few ticks a day.
            let mind = || brains.mind(id);
            if c.asleep && !t.asleep {
                let day = tick / world.calendar().ticks_per_day().max(1);
                let lay = lay_of(b, mind(), (t.told, moved, day), reach);
                t.lay = Some((lay, c.fatigue.points(), tick, b.pos()));
            }
            if t.asleep && !c.asleep {
                t.rose = tick;
            }
            t.asleep = c.asleep;
            if minute
                && walker
                && let Some(m) = mind()
            {
                let from_home = tiles_apart(b.pos(), m.home());
                t.far = t.far.max(from_home);
                t.out_far = t.out_far.max(from_home);
                if from_home > reach && t.out_who.is_none() && world.age_milli(b) >= 16_000 {
                    t.out_who = Some(Who::of(world, brains, b));
                }
            }
        }
        for (tribe, add) in acc.iter().enumerate() {
            if *add == ChainYear::default() {
                continue;
            }
            let y = self
                .years
                .entry((u8::try_from(tribe).expect("two"), year))
                .or_default();
            y.lived_hours += add.lived_hours;
            y.walker_hours += add.walker_hours;
            y.need_j += add.need_j;
            y.walk_j += add.walk_j;
            y.walked_mm += add.walked_mm;
            y.gathering_ticks += add.gathering_ticks;
        }
        if dawn {
            self.dawn((world, brains, content), tick, nights);
            self.last_dawn = tick;
        }
    }

    /// Where `b` is counted for the night that ends at this dawn
    /// (corrected 4 December 2026): where it lay down to sleep since the
    /// dawn before, or asleep still; never lain down since, where it
    /// stands. Before, where it stood at the dawn's tick: a body that slept
    /// at its hearth and rose minutes before the dawn, hungry or thirsty,
    /// was counted a night away (53 of the 79 "woke" of seed 503). Read
    /// the same at the dawn's tick before or after its tracks are taken
    /// (`nights_out` and [`Chain::away`] agree).
    pub(crate) fn night_place(&self, b: &sim::Body) -> Pos {
        let asleep = b.condition().asleep;
        let Some(t) = self.tracks.get(&b.id()) else {
            return b.pos();
        };
        if asleep && !t.asleep {
            // It lies down at this very tick.
            return b.pos();
        }
        match t.lay {
            Some((_, _, at, lay)) if asleep || at > self.last_dawn => lay,
            _ => b.pos(),
        }
    }

    /// A dawn: each grown body away from home, as `nights_out` counts it,
    /// by how it lay down last, asleep still or since the dawn before (the
    /// rested wake with the day, at the dawn's own tick); then the day's
    /// barring forgotten.
    fn dawn(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        now: u64,
        nights: &crate::nights::NightsProbe,
    ) {
        let reach = content.needs.trials.imitate_tiles;
        let days_a_year = u64::from(world.calendar().days_per_age_year().max(1));
        let year = usize::try_from(u64::try_from(world.today()).unwrap_or(0) / days_a_year)
            .unwrap_or(usize::MAX);
        let mut why = AwayWhy::default();
        // The outings: a night more away, or one ended at home.
        let day = u64::try_from(world.today()).unwrap_or(0);
        for b in world.bodies() {
            if b.condition().vitality.points() == 0 || world.age_milli(b) < 16_000 {
                continue;
            }
            let Some(home) = home_of(world, brains, b.id()) else {
                continue;
            };
            let Some(t) = self.tracks.get_mut(&b.id()) else {
                continue;
            };
            if tiles_apart(b.pos(), home) > reach {
                t.out_nights += 1;
                continue;
            }
            if t.out_nights > 0 || t.out_far > reach {
                let who = t.out_who.unwrap_or_else(|| Who::of(world, brains, b));
                self.outings.push(Outing {
                    day,
                    tribe: t.tribe,
                    nights: t.out_nights,
                    tiles: t.out_far,
                    who,
                });
            }
            (t.out_nights, t.out_far, t.out_who) = (0, 0, None);
        }
        for b in world.bodies() {
            if b.condition().vitality.points() == 0 || world.age_milli(b) < 16_000 {
                continue;
            }
            // Away as `nights_out` counts it: the night slept out of its
            // campement ([`crate::nights::NightsProbe::out`]).
            if home_of(world, brains, b.id()).is_none() || nights.out(b.id()) != Some(true) {
                continue;
            }
            let Some(track) = self.tracks.get(&b.id()) else {
                continue;
            };
            let asleep = b.condition().asleep;
            // Slept till dawn: asleep still, or risen with the day (the
            // rested rise at the dawn's own tick).
            let till_dawn = asleep || track.rose + self.ticks_per_minute >= now;
            let Some((lay, fatigue, at, _)) = track.lay else {
                if asleep {
                    why.unseen += 1;
                } else {
                    why.awake += 1;
                }
                continue;
            };
            if !till_dawn {
                if at > self.last_dawn {
                    why.woke += 1;
                } else {
                    why.awake += 1;
                }
                continue;
            }
            why.fatigue.0 += u64::from(fatigue);
            why.fatigue.1 += 1;
            match lay {
                Lay::Exhausted { walking } => {
                    why.exhausted += 1;
                    why.exhausted_walking += u32::from(walking);
                }
                Lay::Lost => why.lost += 1,
                Lay::NoWay(by) => {
                    why.no_way += 1;
                    why.no_way_by[by] += 1;
                }
                Lay::ChoseHere => why.chose_here += 1,
                Lay::Other => why.lay_other += 1,
                Lay::SleepOut => why.sleep_out += 1,
                Lay::Goal => why.goal += 1,
                Lay::Trip => why.trip += 1,
                Lay::AtHome => why.lay_at_home += 1,
            }
        }
        if self.away.len() <= year {
            self.away.resize(year + 1, AwayWhy::default());
        }
        self.away[year].add(&why);
        let living: BTreeSet<BodyId> = world.bodies().iter().map(sim::Body::id).collect();
        self.tracks.retain(|id, _| living.contains(id));
        for t in self.tracks.values_mut_unordered() {
            t.told = Told::default();
        }
    }

    /// A brain's news: a day closed (`News::Habit`) ends its farthest
    /// point; a looking day's is kept.
    pub fn news(&mut self, news: &News, day: u64) {
        // What a mind tells of its way home (amended 3 December 2026).
        match news {
            News::LostInTheDark { body, .. } => {
                if let Some(t) = self.tracks.get_mut(body) {
                    t.told.lost = true;
                }
            }
            News::HomeWalkStopped { body, cause, .. } => {
                if let Some(t) = self.tracks.get_mut(body) {
                    t.told.no_way = Some(blockage_index(*cause));
                }
            }
            News::Turned {
                body,
                choice: TripChoice::Stay,
                when: TripWhen::Dark,
                ..
            } => {
                if let Some(t) = self.tracks.get_mut(body) {
                    t.told.chose_here = true;
                }
            }
            _ => {}
        }
        if let News::Turned { choice, when, .. } = news {
            let w = usize::from(*when == TripWhen::Morning);
            let c = match choice {
                TripChoice::Home => 0,
                TripChoice::Stay => 1,
                TripChoice::On => 2,
            };
            self.turns[w][c] += 1;
        }
        if let News::Habit { body, act, .. } = news
            && let Some(t) = self.tracks.get_mut(body)
        {
            if *act == Act::Looked {
                self.looks.push(Look {
                    day,
                    tribe: t.tribe,
                    tiles: t.far,
                });
            }
            t.far = 0;
        }
    }

    /// The data's `chain` (`docs/10-vivarium-data.md`).
    #[must_use]
    pub fn json(&self, ticks_per_day: u64) -> Value {
        let years: Vec<Value> = self
            .years
            .iter()
            .map(|(&(tribe, year), y)| {
                json!({
                    "tribe": tribe_name(tribe),
                    "year": year,
                    "lived_hours": y.lived_hours,
                    "walker_hours": y.walker_hours,
                    "need_kj": y.need_j / 1000,
                    "walk_kj": y.walk_j / 1000,
                    "walked_m": y.walked_mm / 1000,
                    "gathering_ticks": y.gathering_ticks,
                })
            })
            .collect();
        let away: Vec<Value> = self
            .away
            .iter()
            .map(|a| {
                json!({
                    "exhausted": a.exhausted,
                    "exhausted_walking": a.exhausted_walking,
                    "lost": a.lost,
                    "no_way": a.no_way,
                    "chose_here": a.chose_here,
                    "lay_other": a.lay_other,
                    "no_way_by": {
                        "water": a.no_way_by[0],
                        "rock": a.no_way_by[1],
                        "no_way": a.no_way_by[2],
                        "none": a.no_way_by[3],
                    },
                    "sleep_out": a.sleep_out,
                    "goal": a.goal,
                    "trip": a.trip,
                    "lay_at_home": a.lay_at_home,
                    "awake": a.awake,
                    "woke": a.woke,
                    "unseen": a.unseen,
                    "fatigue_mean": (a.fatigue.1 > 0).then(|| a.fatigue.0 / u64::from(a.fatigue.1)),
                })
            })
            .collect();
        let looks: Vec<Value> = self
            .looks
            .iter()
            .map(|l| json!([l.day, l.tribe, l.tiles]))
            .collect();
        let outings: Vec<Value> = self
            .outings
            .iter()
            .map(|o| {
                json!([
                    o.day,
                    o.tribe,
                    o.nights,
                    o.tiles,
                    o.who.will,
                    o.who.parent_under_8,
                    o.who.parent_under_16,
                    if o.who.female { "female" } else { "male" },
                    o.who.age_years,
                ])
            })
            .collect();
        let turns = |t: [u32; 3]| json!({"home": t[0], "stay": t[1], "on": t[2]});
        json!({
            "ticks_per_hour": (ticks_per_day / 24).max(1),
            "years": years,
            "away": away,
            "looks": looks,
            "outings": outings,
            "turns": {
                "no_return": turns(self.turns[0]),
                "morning": turns(self.turns[1]),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::OnceLock;

    use sim::time::Calendar;

    use super::*;
    use crate::{Report, Settings, WorldKind, load_content, run_with};

    fn content() -> &'static Content {
        static CONTENT: OnceLock<Content> = OnceLock::new();
        CONTENT.get_or_init(|| {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
            load_content(&dir).expect("the repository's content reads and validates")
        })
    }

    fn settings(days: u32) -> Settings {
        Settings {
            world: WorldKind::Patch { side: 60 },
            people: 6,
            start: crate::Start::Founders,
            days,
            ticks_per_second: 1,
            seconds_per_day: Calendar::DEFAULT_SECONDS_PER_DAY,
            days_per_cycle: Calendar::DEFAULT_DAYS_PER_CYCLE,
            age_years_per_cycle: Calendar::DEFAULT_AGE_YEARS_PER_CYCLE,
            seed: 3,
            content: None,
            lands: None,
            brain: true,
            tribes: 2,
            children: 2,
            infants: 1,
            adult_years: (18, 40),
            fed: false,
            trials: true,
            hands_known: 0,
            strikes: Vec::new(),
            fire: true,
            decisions: true,
            moves: true,
            pooling: true,
            care: true,
            trips: true,
            problems: true,
            wake_all: false,
            old_wakes: false,
            old_illness: false,
            learning: true,
            learning_act: true,
            search: true,
            objective_thirst: false,
            water_held: true,
            thirst_problem: true,
            water_trips: true,
            written_judge: false,
            continents: None,
            helpers: 0,
            journal: None,
            count_well: false,
            count_trust: false,
            shadow: false,
            pesee: false,
            scene: None,
        }
    }

    fn run(days: u32, content: &Content) -> Report {
        run_with(&settings(days), content).expect("the run runs")
    }

    #[test]
    fn the_living_are_counted_each_hour_and_their_need_with_them() {
        let report = run(4, content());
        let per_day = report.calendar().ticks_per_day();
        let hours: u64 = report.chain.years.values().map(|y| y.lived_hours).sum();
        // Every living body once a game hour: the curves' samples count the
        // same living (one sample a game hour, the first at tick 0 aside).
        let sampled: u64 = report
            .samples
            .iter()
            .skip(1)
            .map(|s| u64::from(s.alive))
            .sum();
        assert_eq!(hours, sampled, "{per_day} ticks a day");
        for y in report.chain.years.values() {
            assert!(y.walker_hours < y.lived_hours, "the infant is no walker");
            // A grown body burns a day's need; nobody burns more than a
            // nursing woman's share of it.
            let day = content().needs.need_j_per_day();
            assert!(y.need_j > 0 && y.need_j <= y.lived_hours * day / 24 * 2);
            assert!(y.walked_mm > 0 && y.walk_j > 0, "they walk");
            assert!(y.gathering_ticks > 0, "they gather");
        }
    }

    #[test]
    fn a_night_is_counted_where_the_body_lay_down_not_where_it_stands_at_dawn() {
        // Corrected 4 December 2026: a body that slept at its hearth and
        // rose minutes before the dawn, hungry, was counted a night away.
        let map = sim::map::Map::filled(64, 64, sim::map::Terrain::Grass);
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let (home, away) = (Pos::new(5, 5), Pos::new(50, 50));
        let id = world.spawn_body(away);
        let mut chain = Chain::new(7200);
        chain.last_dawn = 100;
        let track = |lay: Option<(u64, Pos)>, asleep: bool| Track {
            tribe: 0,
            at: away.centre(),
            asleep,
            rose: 150,
            lay: lay.map(|(tick, at)| (Lay::AtHome, 0, tick, at)),
            told: Told::default(),
            far: 0,
            out_nights: 0,
            out_far: 0,
            out_who: None,
        };
        let body = |w: &World| w.body(id).unwrap().clone();
        // Lay at home after the dawn before, rose before this dawn, away
        // now: the night was at home.
        chain.tracks.insert(id, track(Some((120, home)), false));
        assert_eq!(chain.night_place(&body(&world)), home);
        // Its last lying down before the dawn before, awake since: where
        // it stands.
        chain.tracks.insert(id, track(Some((50, home)), false));
        assert_eq!(chain.night_place(&body(&world)), away);
        // Never seen lying: where it stands.
        chain.tracks.insert(id, track(None, false));
        assert_eq!(chain.night_place(&body(&world)), away);
        // Lain down away after the dawn before, risen and home by the
        // dawn: the night was away.
        chain.tracks.insert(id, track(Some((120, away)), false));
        let mut home_world = World::empty(
            Calendar::new(1, 7200).unwrap(),
            sim::map::Map::filled(64, 64, sim::map::Terrain::Grass),
        );
        let at_home = home_world.spawn_body(home);
        assert_eq!(at_home, id);
        assert_eq!(chain.night_place(&body(&home_world)), away);
    }

    #[test]
    fn every_dawn_away_has_one_why_and_every_looking_day_its_distance() {
        let report = run(6, content());
        assert_ne!(report.chain.away, Vec::new());
        for (why, out) in report.chain.away.iter().zip(&report.nights_out) {
            let lay = why.exhausted
                + why.lost
                + why.no_way
                + why.chose_here
                + why.lay_other
                + why.sleep_out
                + why.goal
                + why.trip
                + why.lay_at_home;
            assert_eq!(
                lay + why.awake + why.woke + why.unseen,
                out.away,
                "{why:?} against {out:?}"
            );
            // The rested wake at the dawn's tick: those still asleep are
            // among those who lay down.
            assert!(lay + why.unseen >= out.asleep, "{why:?} against {out:?}");
            assert_eq!(why.no_way_by.iter().sum::<u32>(), why.no_way);
            assert!(why.exhausted_walking <= why.exhausted);
            assert_eq!(why.fatigue.1, lay);
        }
        let looked: u32 = report
            .decisions
            .values()
            .map(|d| d.days[crate::act_index(Act::Looked)])
            .sum();
        assert_eq!(
            u32::try_from(report.chain.looks.len()).unwrap(),
            looked,
            "a look a looking day"
        );
        // Every outing ended went beyond the fire's reach or slept away.
        let reach = content().needs.trials.imitate_tiles;
        assert_ne!(report.chain.outings, Vec::new());
        for o in &report.chain.outings {
            assert!(o.nights > 0 || o.tiles > reach, "{o:?}");
            // Who went: grown, its will a will, a parent of one under 8 a
            // parent of one under 16.
            assert!(o.who.age_years >= 16 && o.who.will <= 100, "{o:?}");
            assert!(!o.who.parent_under_8 || o.who.parent_under_16, "{o:?}");
        }
    }

    #[test]
    fn a_body_that_collapses_of_fatigue_is_exhausted() {
        // Fatigue rising forty times faster and resting twenty times
        // slower: everyone collapses where it stands and sleeps long, home
        // or away; away is beyond two tiles (16 December 2026: out of its
        // campement, its homes chained within two tiles).
        // Under the old law of sleep (a day's rates, down at a full
        // gauge): the law of the body has no collapse at full.
        let mut tired = content().clone();
        tired.needs.sleep = None;
        tired.needs.fatigue_per_day_awake *= 40;
        tired.needs.rest_per_day_asleep = (tired.needs.rest_per_day_asleep / 20).max(1);
        tired.needs.trials.imitate_tiles = 2;
        tired.needs.camps.chain_tiles = 2;
        let report = run(3, &tired);
        let exhausted: u32 = report.chain.away.iter().map(|a| a.exhausted).sum();
        let away: u32 = report.nights_out.iter().map(|n| n.asleep).sum();
        assert!(
            away > 0,
            "some lie away at dawn: {:?} {:?}",
            report.nights_out,
            report.chain.away
        );
        assert!(exhausted > 0, "{:?}", report.chain.away);
        for a in &report.chain.away {
            if a.fatigue.1 > 0 {
                assert!(a.fatigue.0 / u64::from(a.fatigue.1) >= 50, "{a:?}");
            }
        }
    }
}
