//! Gathering by patch, step 0 (7 December 2026; the plan
//! `content/ai-reserve/review/vivarium/lot-5/cueillette/synthese-cueillette-2026-12-07.md`,
//! § 7): the measure kept for the lots of gathering by patch. The JSON's
//! `gathering_measure` block:
//!
//! - **rates**: by season from the first, each body's food gathered (its
//!   energy by the content, in kilojoules), the game minutes its hands
//!   picked, and of its outings (from the tick it walks out of reach of
//!   its home, [`sim::brain::HOME_TILES`], to the tick it is back) the
//!   food gathered and the minutes out; with the quartiles over the bodies
//!   of the rate an hour in the hand and an hour out;
//! - **looks**: what the looks did of the trees and plants in view
//!   ([`sim::brain::LOOKS`]), and those read again but not kept;
//! - **corners**: the runs of a corner's plants done with no thought, by
//!   how many plants they gathered and by why they ended
//!   ([`sim::brain::CORNER_ENDS`]);
//! - **`arrived_by_doing`**: the thoughts woken by an arrival, by what the
//!   mind was about ([`sim::brain::ARRIVED_DOING`]).
//!
//! A measure: no rule reads it.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::brain::{ARRIVED_DOING, Brains, CORNER_ENDS, CORNER_PLANTS_MAX, Cost, HOME_TILES, LOOKS};
use sim::content::Content;
use sim::map::Pos;
use sim::{BodyId, Event, World};

/// What one body did in one season: food gathered (joules), ticks its
/// hands picked, food gathered on its outings (joules), ticks out, the
/// outings closed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Tally {
    joules: u64,
    hand_ticks: u64,
    out_joules: u64,
    out_ticks: u64,
    outings: u64,
}

/// A body as the probe follows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Follow {
    /// The tick its hands began picking food, while they pick.
    hand_since: Option<u64>,
    /// The tick it walked out, and the food gathered since, while out.
    out: Option<(u64, u64)>,
    /// By season from the first.
    seasons: BTreeMap<u64, Tally>,
}

/// The measure of gathering by patch, step 0.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GatheringProbe {
    ticks_per_day: u64,
    days_per_season: u64,
    bodies: BTreeMap<BodyId, Follow>,
}

impl GatheringProbe {
    /// A probe for `world`.
    #[must_use]
    pub fn new(world: &World) -> Self {
        let calendar = world.calendar();
        Self {
            ticks_per_day: calendar.ticks_per_day().max(1),
            days_per_season: (u64::from(calendar.days_per_cycle()) / 4).max(1),
            bodies: BTreeMap::new(),
        }
    }

    fn season(&self, tick: u64) -> u64 {
        tick / self.ticks_per_day / self.days_per_season
    }

    /// The tick's events: picking begun and ended, walks out and back.
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
    ) {
        let probe = self;
        let now = world.tick().0;
        let season = probe.season(now);
        for event in events {
            match event {
                Event::WorkStarted { body, gives } => {
                    if content.material(gives).is_some_and(|m| m.food.is_some()) {
                        probe.bodies.entry(*body).or_default().hand_since = Some(now);
                    }
                }
                Event::WorkStopped {
                    body, gives, grams, ..
                } => {
                    let joules = content
                        .material(gives)
                        .and_then(|m| m.food)
                        .map_or(0, |f| u64::from(*grams) * u64::from(f.energy_kj_per_kg));
                    let follow = probe.bodies.entry(*body).or_default();
                    let tally = follow.seasons.entry(season).or_default();
                    tally.joules += joules;
                    if let Some(since) = follow.hand_since.take() {
                        tally.hand_ticks += now.saturating_sub(since);
                    }
                    if let Some((_, out)) = follow.out.as_mut() {
                        *out += joules;
                    }
                }
                Event::BodyMoved { body, to, .. } => {
                    let Some(home) = brains.mind(*body).map(sim::brain::Mind::home) else {
                        continue;
                    };
                    let out = !within(*to, home);
                    let days_per_season = probe.days_per_season;
                    let per_day = probe.ticks_per_day;
                    let follow = probe.bodies.entry(*body).or_default();
                    match (out, follow.out) {
                        (true, None) => follow.out = Some((now, 0)),
                        (false, Some((since, joules))) => {
                            follow.out = None;
                            let tally = follow
                                .seasons
                                .entry(since / per_day / days_per_season)
                                .or_default();
                            tally.out_joules += joules;
                            tally.out_ticks += now.saturating_sub(since);
                            tally.outings += 1;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    /// The JSON's `gathering_measure` block, with the brain's counts.
    #[must_use]
    pub fn json(&self, cost: &Cost) -> Value {
        json!({
            "rates": self.rates(),
            "looks": looks(cost),
            "corners": corners(cost),
            "arrived_by_doing": ARRIVED_DOING
                .iter()
                .zip(cost.arrived_by)
                .map(|(name, n)| ((*name).to_owned(), json!(n)))
                .collect::<serde_json::Map<String, Value>>(),
        })
    }

    /// By season from the first: each body's row and the quartiles of its
    /// rates, in kilojoules an hour (a 24th of a journée).
    fn rates(&self) -> Value {
        let per_hour = (self.ticks_per_day / 24).max(1);
        let minutes = |ticks: u64| ticks * 60 / per_hour;
        let mut seasons: BTreeMap<u64, Vec<(BodyId, Tally)>> = BTreeMap::new();
        for (id, follow) in &self.bodies {
            for (season, tally) in &follow.seasons {
                seasons.entry(*season).or_default().push((*id, *tally));
            }
        }
        let by_season: Vec<Value> = seasons
            .into_iter()
            .map(|(season, rows)| {
                let hand: Vec<u64> = rows
                    .iter()
                    .filter(|(_, t)| t.hand_ticks > 0)
                    .map(|(_, t)| t.joules * per_hour / t.hand_ticks / 1000)
                    .collect();
                let out: Vec<u64> = rows
                    .iter()
                    .filter(|(_, t)| t.out_ticks > 0)
                    .map(|(_, t)| t.out_joules * per_hour / t.out_ticks / 1000)
                    .collect();
                let bodies: Vec<Value> = rows
                    .iter()
                    .map(|(id, t)| {
                        json!([
                            id.0,
                            t.joules / 1000,
                            minutes(t.hand_ticks),
                            t.out_joules / 1000,
                            minutes(t.out_ticks),
                            t.outings,
                        ])
                    })
                    .collect();
                json!({
                    "season": season,
                    "hand_kj_per_hour": quartiles(hand),
                    "out_kj_per_hour": quartiles(out),
                    "bodies": bodies,
                })
            })
            .collect();
        json!({
            "columns": ["body", "kj", "hand_min", "out_kj", "out_min", "outings"],
            "by_season": by_season,
        })
    }
}

/// Whether `a` stands within reach of its home `home`.
fn within(a: Pos, home: Pos) -> bool {
    (a.x - home.x).abs() <= HOME_TILES && (a.y - home.y).abs() <= HOME_TILES
}

/// The bodies counted, and the lower quartile, median and upper quartile
/// of `values`.
fn quartiles(mut values: Vec<u64>) -> Value {
    values.sort_unstable();
    let at = |q: usize| values.get((values.len() * q / 4).min(values.len().saturating_sub(1)));
    json!({
        "bodies": values.len(),
        "p25": at(1),
        "median": at(2),
        "p75": at(3),
    })
}

fn looks(cost: &Cost) -> Value {
    let mut out: serde_json::Map<String, Value> = LOOKS
        .iter()
        .zip(cost.looks)
        .map(|(name, n)| ((*name).to_owned(), json!(n)))
        .collect();
    out.insert("unplaced".to_owned(), json!(cost.looks_unplaced));
    Value::Object(out)
}

fn corners(cost: &Cost) -> Value {
    let runs: u64 = cost.corner_ends.iter().sum();
    let plants: u64 = cost.corner_ends_plants.iter().sum();
    let ends: serde_json::Map<String, Value> = CORNER_ENDS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            (
                (*name).to_owned(),
                json!({"runs": cost.corner_ends[i], "plants": cost.corner_ends_plants[i]}),
            )
        })
        .collect();
    json!({
        "runs": runs,
        "plants": plants,
        "plants_per_run_x10": (plants * 10).checked_div(runs),
        "by_plants_last_and_more": CORNER_PLANTS_MAX,
        "by_plants": cost.corner_plants.to_vec(),
        "ends": ends,
    })
}
