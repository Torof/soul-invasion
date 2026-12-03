//! Water, measured (D57, amended 29 November 2026; the project lead:
//! carry, keep, serve): what the drinking costs and what the hollows
//! change of it. The JSON's `water` block, read by `tools/lab/journal.py
//! water`. One tool for the runs with and without water held in a hollow:
//! the trips to drink, the drinks at a bank and the distance from the
//! camps to water are counted in every run.
//!
//! A **trip to drink** runs from the first walk a body decides for its
//! thirst to its drink: its game minutes and the metres its feet covered
//! (one way: the walk back is not thirst's). A drink with no walk before
//! it is a drink, not a trip.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::brain::{Brains, Decision, News, ProblemStep, Way, Why};
use sim::content::Content;
use sim::map::{FinePos, Pos};
use sim::water::Lost;
use sim::{Ailment, BodyId, Event, Intention, ItemId, World};

/// The age bands: under 4, 4 to 7, 8 to 15, grown (16 to 54), elders.
const BANDS: [&str; 5] = ["under_4", "4_to_7", "8_to_15", "adults", "elders"];

/// The band of an age in thousandths of a year.
fn band(age_milli: u64) -> usize {
    match age_milli / 1000 {
        0..=3 => 0,
        4..=7 => 1,
        8..=15 => 2,
        16..=54 => 3,
        _ => 4,
    }
}

/// The distances from a camp to water told apart, in metres.
const WITHIN_M: [u32; 3] = [100, 200, 300];

/// How far around a camp water is looked for, in tiles.
const WATER_SEARCH_TILES: i32 = 600;

/// The rows of fills kept, at most.
const ROWS: usize = 200;

/// Where a drink was taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    /// At running water.
    Bank,
    /// From a hollow in its arms.
    Held,
    /// From a hollow lying at its hearth's place.
    Hearth,
    /// From a hollow lying elsewhere.
    Lying,
}

impl Source {
    const ALL: [Source; 4] = [Source::Bank, Source::Held, Source::Hearth, Source::Lying];

    fn key(self) -> &'static str {
        match self {
            Source::Bank => "bank",
            Source::Held => "hollow_held",
            Source::Hearth => "hollow_at_hearth",
            Source::Lying => "hollow_lying_elsewhere",
        }
    }
}

/// A trip to drink under way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Trip {
    /// The tick it set out.
    from_tick: u64,
    /// Where its feet were last seen.
    last: FinePos,
    /// The millimetres walked.
    mm: u64,
}

/// A band's count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Band {
    /// Person-journées: the living of the band, counted each dawn.
    person_days: u64,
    /// Trips to drink ended by a drink.
    trips: u64,
    /// Their ticks.
    ticks: u64,
    /// Their millimetres.
    mm: u64,
    /// Trips given up: a walk decided for something else before it
    /// drank, or its death.
    gave_up: u64,
    /// Drinks, by source.
    drinks: [u64; 4],
}

/// A hollow filled.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fill {
    day: u64,
    body: BodyId,
    age: u64,
    ml: u32,
    carried: bool,
    trial: bool,
}

/// Thirst lived as a problem (D57, amended 29 November 2026), counted
/// from the brain's news of that kind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Thirst {
    /// The kind `thirst` of the content's problems: `None` without it.
    kind: Option<u8>,
    lived: u64,
    people: Vec<BodyId>,
    waited: u64,
    began: u64,
    began_later: u64,
    began_heard: u64,
    kept: u64,
    abandoned: u64,
    untried: u64,
    lapsed: u64,
    /// Those whose trial from it was kept.
    keepers: Vec<Keeper>,
}

/// One whose trial from its thirst was kept: its trips to drink and its
/// journées until then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Keeper {
    body: BodyId,
    day: u64,
    trips_before: u64,
    days_before: u64,
}

/// A home changed (D53, amended 29 November 2026): what the trips to
/// water weigh in the grade of each place, by the mover's own notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Move {
    day: u64,
    body: BodyId,
    /// The metres from each home to the nearest water.
    metres: (u32, u32),
    /// The grade of each place and the trips' cost in it, when it has
    /// notes of it.
    from: Option<(i64, u64)>,
    to: Option<(i64, u64)>,
    /// The trips to water a day asks of the mover, in thousandths.
    trips: Option<u64>,
}

/// The probe.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WaterProbe {
    /// Whether water is a thing in this run (the content's
    /// `hands.water`).
    pub on: bool,
    bands: [Band; 5],
    trips: BTreeMap<BodyId, Trip>,
    /// The fills: all counted, the first rows kept.
    fills: Vec<Fill>,
    fills_all: u64,
    fills_in_trial: u64,
    fillers: Vec<BodyId>,
    /// Who last filled each hollow.
    filled_by: BTreeMap<ItemId, BodyId>,
    /// Drinks from a hollow last filled by another body.
    from_anothers: u64,
    /// Millilitres: filled, drunk from hollows, lost by each way, told
    /// stale.
    filled_ml: u64,
    drunk_ml: u64,
    lost_ml: [u64; 3],
    stale_ml: u64,
    /// Millilitres held at the dawns and at the nightfalls: in the arms,
    /// lying; the sum over the samples, the most, the samples.
    held: [(u64, u64); 2],
    samples: u64,
    /// Drinks of stale water, the bodies that took one, and of those
    /// drinks the ones followed by the gut that journée or the next.
    stale_drinks: u64,
    stale_drinkers: Vec<BodyId>,
    stale_then_gut: u64,
    last_stale: BTreeMap<BodyId, u64>,
    /// Episodes of the gut begun, whatever was drunk.
    gut: u64,
    /// Person-journées by the camp's distance to water: within 100, 200,
    /// 300 m, beyond.
    camp_water: [u64; 4],
    /// The distance from a home to the nearest water, in metres.
    home_water: BTreeMap<Pos, u32>,
    /// The homes changed: all counted, the first rows kept.
    moves: Vec<Move>,
    moves_all: u64,
    /// The moves called, and of them those to a place with no surprise
    /// lived there: a bank the caller drank at.
    calls: u64,
    calls_no_surprise: u64,
    /// Thirst lived as a problem.
    thirst: Thirst,
    /// Each body's trips to drink and its journées (its dawns).
    trips_by: BTreeMap<BodyId, u64>,
    days_by: BTreeMap<BodyId, u64>,
    /// The founders who walk (O66): the waters each remembered at the
    /// start, its camp, and its first drink: the tick and the metres from
    /// its camp.
    founders: BTreeMap<BodyId, Founder>,
}

/// A founder's waters (O66).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Founder {
    held: u32,
    nearest_m: Option<u32>,
    home: Pos,
    first: Option<(u64, u32)>,
}

impl WaterProbe {
    /// A probe for a run on `content`.
    #[must_use]
    pub fn new(content: &Content) -> Self {
        Self {
            on: content.water().is_some(),
            thirst: Thirst {
                kind: content.needs.problems.kind_of("thirst"),
                ..Thirst::default()
            },
            ..Self::default()
        }
    }

    /// The founders the brain pilots, not carried, at the start (O66):
    /// the waters each remembers and the nearest one's metres from its
    /// camp.
    pub fn founders(&mut self, world: &World, brains: &Brains) {
        for b in world.bodies() {
            let Some(mind) = brains.mind(b.id()).filter(|_| b.carried_by().is_none()) else {
                continue;
            };
            let home = mind.home();
            let metres = |at: Pos| {
                let (dx, dy) = (i64::from(at.x - home.x), i64::from(at.y - home.y));
                u32::try_from((dx * dx + dy * dy).isqrt()).unwrap_or(u32::MAX)
            };
            let mut stands: Vec<Pos> = mind.drinking_places().map(|p| p.stand).collect();
            stands.extend(mind.water_memory().iter().map(|q| q.place.stand));
            self.founders.insert(
                b.id(),
                Founder {
                    held: u32::try_from(stands.len()).unwrap_or(u32::MAX),
                    nearest_m: stands.into_iter().map(metres).min(),
                    home,
                    first: None,
                },
            );
        }
    }

    fn band_of(world: &World, body: BodyId) -> usize {
        world.body(body).map_or(3, |b| band(world.age_milli(b)))
    }

    /// The thoughts of a tick: a walk decided for thirst opens a trip, a
    /// walk decided for anything else gives it up.
    pub fn thoughts(&mut self, world: &World, decisions: &[(BodyId, Decision)]) {
        for (body, decision) in decisions {
            if !matches!(decision.intention, Intention::MoveTo { .. }) {
                continue;
            }
            if decision.why == Why::Thirst {
                if let Some(b) = world.body(*body) {
                    self.trips.entry(*body).or_insert(Trip {
                        from_tick: world.tick().0,
                        last: b.at(),
                        mm: 0,
                    });
                }
            } else if self.trips.remove(body).is_some() {
                self.bands[Self::band_of(world, *body)].gave_up += 1;
            }
        }
    }

    /// The brain's news of a turn: thirst lived as a problem, its
    /// trials and their ends.
    pub fn news(&mut self, (world, brains, content): (&World, &Brains, &Content), batch: &[News]) {
        for news in batch {
            match news {
                News::MoveFelt { surprise, .. } => {
                    self.calls += 1;
                    self.calls_no_surprise += u64::from(*surprise == 0);
                }
                News::Trying {
                    body,
                    way: Way::Home,
                    before,
                    after,
                    ..
                } => {
                    self.moves_all += 1;
                    if let (true, Some(mind)) = (self.moves.len() < ROWS, brains.mind(*body)) {
                        let (from, to) = (before.home, after.home);
                        let mut metres = |home| {
                            *self
                                .home_water
                                .entry(home)
                                .or_insert_with(|| water_from(world, home))
                        };
                        self.moves.push(Move {
                            day: world.time().day,
                            body: *body,
                            metres: (metres(from), metres(to)),
                            from: mind.water_in_grade(content, from),
                            to: mind.water_in_grade(content, to),
                            trips: mind.water_trips_milli(content),
                        });
                    }
                }
                _ => {}
            }
            let (
                Some(thirst),
                News::Problem {
                    body, kind, step, ..
                },
            ) = (self.thirst.kind, news)
            else {
                continue;
            };
            if *kind != thirst {
                continue;
            }
            let t = &mut self.thirst;
            match step {
                ProblemStep::Lived => {
                    t.lived += 1;
                    if !t.people.contains(body) {
                        t.people.push(*body);
                    }
                }
                ProblemStep::Waited => t.waited += 1,
                ProblemStep::Began { heard, later } => {
                    t.began += 1;
                    t.began_later += u64::from(*later);
                    t.began_heard += u64::from(*heard);
                }
                ProblemStep::Kept => {
                    t.kept += 1;
                    t.keepers.push(Keeper {
                        body: *body,
                        day: world.time().day,
                        trips_before: self.trips_by.get(body).copied().unwrap_or(0),
                        days_before: self.days_by.get(body).copied().unwrap_or(0),
                    });
                }
                ProblemStep::Abandoned => t.abandoned += 1,
                ProblemStep::Untried => t.untried += 1,
                ProblemStep::Lapsed => t.lapsed += 1,
            }
        }
    }

    /// The block `moves` of the water's JSON.
    fn moves_json(&self) -> Value {
        let part = |g: Option<(i64, u64)>, i: usize| {
            g.map_or(
                Value::Null,
                |g| if i == 0 { json!(g.0) } else { json!(g.1) },
            )
        };
        let rows: Vec<Value> = self
            .moves
            .iter()
            .map(|m| {
                json!({
                    "day": m.day,
                    "body": m.body.0,
                    "from_water_m": m.metres.0,
                    "to_water_m": m.metres.1,
                    "trips_a_day_milli": m.trips,
                    "from_grade": part(m.from, 0),
                    "from_water_trips_cost": part(m.from, 1),
                    "to_grade": part(m.to, 0),
                    "to_water_trips_cost": part(m.to, 1),
                })
            })
            .collect();
        json!({
            "calls": self.calls,
            "calls_to_a_place_of_no_surprise": self.calls_no_surprise,
            "homes_changed": self.moves_all,
            "rows": rows,
        })
    }

    /// The block `thirst_problem` of the water's JSON.
    fn thirst_json(&self) -> Value {
        let t = &self.thirst;
        let per = |n: u64, d: u64| (n * 1000).checked_div(d).map_or(Value::Null, |v| json!(v));
        let (mut before, mut after) = ((0, 0), (0, 0));
        let rows: Vec<Value> = t
            .keepers
            .iter()
            .map(|k| {
                let trips = self.trips_by.get(&k.body).copied().unwrap_or(0);
                let days = self.days_by.get(&k.body).copied().unwrap_or(0);
                let (trips_after, days_after) = (
                    trips.saturating_sub(k.trips_before),
                    days.saturating_sub(k.days_before),
                );
                before = (before.0 + k.trips_before, before.1 + k.days_before);
                after = (after.0 + trips_after, after.1 + days_after);
                json!({
                    "body": k.body.0,
                    "day": k.day,
                    "trips_before": k.trips_before,
                    "days_before": k.days_before,
                    "trips_after": trips_after,
                    "days_after": days_after,
                })
            })
            .collect();
        json!({
            "on": t.kind.is_some(),
            "lived": t.lived,
            "people": t.people.len(),
            "waited": t.waited,
            "trials_begun": t.began,
            "trials_begun_later": t.began_later,
            "trials_begun_on_a_tale": t.began_heard,
            "kept": t.kept,
            "given_up_walked_again": t.abandoned,
            "unjudged_nothing_new_tried": t.untried,
            "unjudged_never_walked_again": t.lapsed,
            "keepers": {
                "people": rows.len(),
                "trips_per_person_day_milli_before": per(before.0, before.1),
                "trips_per_person_day_milli_after": per(after.0, after.1),
                "rows": rows,
            },
        })
    }

    /// A tick's events, read after the world's step.
    #[allow(clippy::too_many_lines)]
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
    ) {
        // The feet of those on a trip.
        for (body, trip) in &mut self.trips {
            if let Some(b) = world.body(*body) {
                let at = b.at();
                let (dx, dy) = (i64::from(at.x - trip.last.x), i64::from(at.y - trip.last.y));
                trip.mm += (dx * dx + dy * dy).unsigned_abs().isqrt();
                trip.last = at;
            }
        }
        let day = world.time().day;
        for (index, event) in events.iter().enumerate() {
            match *event {
                Event::BodyDrank { body, .. } => {
                    // A drink from a hollow is told again by the event
                    // that follows.
                    let from = match events.get(index + 1) {
                        Some(&Event::DrankFrom {
                            body: who,
                            hollow,
                            at,
                            carried,
                            ..
                        }) if who == body => {
                            if self.filled_by.get(&hollow).is_some_and(|by| *by != body) {
                                self.from_anothers += 1;
                            }
                            let home = brains.mind(body).map(sim::brain::Mind::home);
                            let hearth = home.is_some_and(|home| {
                                sim::illness::place_of(content, home)
                                    == sim::illness::place_of(content, at)
                            });
                            match (carried, hearth) {
                                (true, _) => Source::Held,
                                (false, true) => Source::Hearth,
                                (false, false) => Source::Lying,
                            }
                        }
                        _ => Source::Bank,
                    };
                    if let Some(f) = self.founders.get_mut(&body).filter(|f| f.first.is_none())
                        && let Some(b) = world.body(body)
                    {
                        let at = b.pos();
                        let (dx, dy) = (i64::from(at.x - f.home.x), i64::from(at.y - f.home.y));
                        let metres = u32::try_from((dx * dx + dy * dy).isqrt()).unwrap_or(u32::MAX);
                        f.first = Some((world.tick().0, metres));
                    }
                    let band = &mut self.bands[Self::band_of(world, body)];
                    band.drinks[from as usize] += 1;
                    if let Some(trip) = self.trips.remove(&body) {
                        *self.trips_by.entry(body).or_default() += 1;
                        band.trips += 1;
                        band.ticks += world.tick().0.saturating_sub(trip.from_tick);
                        band.mm += trip.mm;
                    }
                }
                Event::DrankFrom {
                    body, ml, stale, ..
                } => {
                    self.drunk_ml += u64::from(ml);
                    if stale {
                        self.stale_drinks += 1;
                        if !self.stale_drinkers.contains(&body) {
                            self.stale_drinkers.push(body);
                        }
                        self.last_stale.insert(body, day);
                    }
                }
                Event::WaterFilled {
                    body,
                    hollow,
                    ml,
                    carried,
                } => {
                    self.filled_ml += u64::from(ml);
                    self.filled_by.insert(hollow, body);
                    let trial = brains
                        .mind(body)
                        .and_then(sim::brain::Mind::trial)
                        .is_some_and(|t| t.way == Way::Hands);
                    self.fills_all += 1;
                    self.fills_in_trial += u64::from(trial);
                    if !self.fillers.contains(&body) {
                        self.fillers.push(body);
                    }
                    if self.fills.len() < ROWS {
                        self.fills.push(Fill {
                            day,
                            body,
                            age: world.body(body).map_or(0, |b| world.age_milli(b)) / 1000,
                            ml,
                            carried,
                            trial,
                        });
                    }
                }
                Event::WaterLost { ml, why } => {
                    let i = Lost::ALL.iter().position(|l| *l == why).unwrap_or(0);
                    self.lost_ml[i] += u64::from(ml);
                }
                Event::WaterStale { ml, .. } => self.stale_ml += u64::from(ml),
                // Counted at its catching (D68), when the stale water
                // drunk weighs: the signs come a journée or two later.
                Event::Infected {
                    body,
                    ailment: Ailment::Gut,
                    ..
                } => {
                    self.gut += 1;
                    if self
                        .last_stale
                        .get(&body)
                        .is_some_and(|drank| *drank + 1 >= day)
                    {
                        self.stale_then_gut += 1;
                    }
                }
                Event::BodyDied { body, .. } => {
                    if self.trips.remove(&body).is_some() {
                        // Its age is gone with it: counted with the grown.
                        self.bands[3].gave_up += 1;
                    }
                }
                Event::DayStarted { .. } => {
                    self.dawn(world, brains);
                    self.sample(world, content, 0);
                }
                Event::NightFell { .. } => self.sample(world, content, 1),
                _ => {}
            }
        }
    }

    /// The water held now, added to the samples of dawn (0) or of
    /// nightfall (1).
    fn sample(&mut self, world: &World, content: &Content, when: usize) {
        let (arms, lying) = world.water_held_ml(content);
        self.held[when].0 += arms;
        self.held[when].1 += lying;
        if when == 0 {
            self.samples += 1;
        }
    }

    /// A dawn: the living counted by band, and each by how far its camp
    /// lies from water.
    fn dawn(&mut self, world: &World, brains: &Brains) {
        for body in world.bodies() {
            // An infant carried neither walks nor drinks by itself.
            if body.carried_by().is_some() {
                continue;
            }
            self.bands[band(world.age_milli(body))].person_days += 1;
            *self.days_by.entry(body.id()).or_default() += 1;
            let Some(home) = brains.mind(body.id()).map(sim::brain::Mind::home) else {
                continue;
            };
            let metres = *self
                .home_water
                .entry(home)
                .or_insert_with(|| water_from(world, home));
            let i = WITHIN_M
                .iter()
                .position(|within| metres <= *within)
                .unwrap_or(WITHIN_M.len());
            self.camp_water[i] += 1;
        }
    }

    /// The block `water` of the JSON.
    #[must_use]
    pub fn json(&self, ticks_per_day: u64) -> Value {
        let minutes = |ticks: u64| ticks * 24 * 60 / ticks_per_day.max(1);
        // Ratios in thousandths, volumes in millilitres: whole numbers,
        // as the rest of the data.
        let per = |n: u64, d: u64| (n * 1000).checked_div(d).map_or(Value::Null, |v| json!(v));
        let bands: Vec<Value> = BANDS
            .iter()
            .zip(&self.bands)
            .map(|(name, b)| {
                let drinks: u64 = b.drinks.iter().sum();
                let mut by_source = serde_json::Map::new();
                for source in Source::ALL {
                    by_source.insert(source.key().to_owned(), json!(b.drinks[source as usize]));
                }
                json!({
                    "band": name,
                    "person_days": b.person_days,
                    "trips": b.trips,
                    "trips_per_person_day_milli": per(b.trips, b.person_days),
                    "trips_given_up": b.gave_up,
                    "minutes_per_trip_milli": per(minutes(b.ticks), b.trips),
                    "metres_per_trip_milli": per(b.mm / 1000, b.trips),
                    "minutes_per_person_day_milli": per(minutes(b.ticks), b.person_days),
                    "metres_per_person_day_milli": per(b.mm / 1000, b.person_days),
                    "drinks": drinks,
                    "drinks_per_person_day_milli": per(drinks, b.person_days),
                    "drinks_by_source": by_source,
                })
            })
            .collect();
        let mut by_source = serde_json::Map::new();
        for source in Source::ALL {
            let n: u64 = self.bands.iter().map(|b| b.drinks[source as usize]).sum();
            by_source.insert(source.key().to_owned(), json!(n));
        }
        let mut lost = serde_json::Map::new();
        for (i, way) in Lost::ALL.iter().enumerate() {
            lost.insert(way.key().to_owned(), json!(self.lost_ml[i]));
        }
        let days: u64 = self.camp_water.iter().sum();
        let mut camp = serde_json::Map::new();
        camp.insert("person_days".to_owned(), json!(days));
        let mut within = 0;
        for (i, metres) in WITHIN_M.iter().enumerate() {
            within += self.camp_water[i];
            camp.insert(format!("within_{metres}_m_milli"), per(within, days));
        }
        let mean = |sum: u64| {
            sum.checked_div(self.samples)
                .map_or(Value::Null, |v| json!(v))
        };
        json!({
            "on": self.on,
            "bands": bands,
            "drinks_by_source": by_source,
            "drinks_from_a_hollow_filled_by_another": self.from_anothers,
            "fills": {
                "all": self.fills_all,
                "in_a_trial_of_the_hands": self.fills_in_trial,
                "outside_a_trial": self.fills_all - self.fills_in_trial,
                "people": self.fillers.len(),
                "rows": self.fills.iter().map(|f| json!({
                    "day": f.day,
                    "body": f.body.0,
                    "age": f.age,
                    "ml": f.ml,
                    "hollow_carried": f.carried,
                    "in_a_trial": f.trial,
                })).collect::<Vec<_>>(),
            },
            "ml": {
                "filled": self.filled_ml,
                "drunk_from_hollows": self.drunk_ml,
                "lost": lost,
                "gone_stale": self.stale_ml,
                "carried_mean_at_dawn": mean(self.held[0].0),
                "kept_lying_mean_at_dawn": mean(self.held[0].1),
                "carried_mean_at_nightfall": mean(self.held[1].0),
                "kept_lying_mean_at_nightfall": mean(self.held[1].1),
            },
            "stale": {
                "drinks": self.stale_drinks,
                "people": self.stale_drinkers.len(),
                "followed_by_the_gut": self.stale_then_gut,
                "gut_episodes_all": self.gut,
            },
            "camp_to_water": camp,
            "founders": self.founders.iter().map(|(id, f)| json!({
                "body": id.0,
                "held": f.held,
                "nearest_m": f.nearest_m,
                "first_drink_minutes": f.first.map(|(t, _)| minutes(t)),
                "first_drink_m": f.first.map(|(_, m)| m),
            })).collect::<Vec<_>>(),
            "moves": self.moves_json(),
            "thirst_problem": self.thirst_json(),
        })
    }
}

/// The metres from `home` to the nearest drinkable tile, ring by ring;
/// `u32::MAX` when none lies within the search.
fn water_from(world: &World, home: Pos) -> u32 {
    let map = world.map();
    let drinkable = |x: i32, y: i32| {
        map.get(Pos::new(x, y))
            .is_some_and(sim::map::Terrain::is_drinkable)
    };
    let mut best: Option<i64> = None;
    for r in 0..=WATER_SEARCH_TILES {
        // Nothing on a farther ring is nearer than what is found.
        if best.is_some_and(|b| i64::from(r) * i64::from(r) > b) {
            break;
        }
        let mut see = |x: i32, y: i32| {
            if drinkable(x, y) {
                let (dx, dy) = (i64::from(x - home.x), i64::from(y - home.y));
                let d = dx * dx + dy * dy;
                if best.is_none_or(|b| d < b) {
                    best = Some(d);
                }
            }
        };
        for x in home.x - r..=home.x + r {
            see(x, home.y - r);
            see(x, home.y + r);
        }
        for y in home.y - r + 1..home.y + r {
            see(home.x - r, y);
            see(home.x + r, y);
        }
    }
    best.map_or(u32::MAX, |d| {
        u32::try_from(d.unsigned_abs().isqrt()).unwrap_or(u32::MAX)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bands_are_the_ages_the_lead_asked_for() {
        let of = |years: u64| BANDS[band(years * 1000)];
        assert_eq!(
            [
                of(2),
                of(3),
                of(4),
                of(7),
                of(8),
                of(15),
                of(16),
                of(54),
                of(55)
            ],
            [
                "under_4", "under_4", "4_to_7", "4_to_7", "8_to_15", "8_to_15", "adults", "adults",
                "elders"
            ]
        );
    }

    #[test]
    fn an_empty_probe_writes_its_block_with_nothing_divided_by_zero() {
        let probe = WaterProbe::default();
        let block = probe.json(2700);
        assert_eq!(block["on"], false);
        assert_eq!(block["bands"].as_array().unwrap().len(), 5);
        assert!(block["bands"][0]["trips_per_person_day_milli"].is_null());
        assert_eq!(block["drinks_by_source"]["bank"], 0);
        assert!(block["camp_to_water"]["within_100_m_milli"].is_null());
        assert_eq!(block["ml"]["lost"]["leaked"], 0);
    }
}
