//! The return measured (26 December 2026; the card
//! `content/ai-reserve/review/plan/cerveau/retour-au-lieu-de-la-veille-2026-12-26.md`):
//! one row for each gathering at a place as it ends, the JSON's
//! `gather_ends`, read by `tools/retour/retour.py`. The project lead:
//! « je suis allé dans cet endroit où il y a des baies, demain, plutôt que
//! de repartir chercher, je reviens au même endroit vu qu'il en reste ».
//!
//! A gathering at a place runs from a body's first pick of food there to
//! its last before it steps out of the place (the square of the content's
//! `thought.place_tiles` its first plant stands in, and half a side
//! around: where the brain holds a body to stand at a place), lies down
//! to sleep, or dies. The row says who, when, where, what and how much it
//! gathered, what its own mind holds as it quits of the squares it picked
//! in (the brain keeps plants holding food and the fullest's hour, no sum
//! in kilojoules), the world's fact of what is left on the plants of
//! those squares (said as the world's), and why it quit as far as the code
//! knows: the end of its last corner's run, how its last pick ended, the
//! order that took it away.
//!
//! A measure: no rule reads it, and a run gives the same world with it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::brain::{Brains, CORNER_ENDS, Decision, PlaceHeld};
use sim::content::Content;
use sim::map::Pos;
use sim::{BodyId, Event, Intention, WorkEnd, World};

/// The names of a row's values, in order (the JSON's
/// `gather_end_columns`).
pub const COLUMNS: [&str; 19] = [
    "body",
    "day",
    "tick",
    "ticks",
    "x",
    "y",
    "kind",
    "kj",
    "hand_min",
    "picks",
    "held_plants",
    "held_holding",
    "held_best_kj",
    "held_closed",
    "world_kj",
    "world_holding",
    "corner_end",
    "work_end",
    "next",
];

/// A gathering at a place, while it lasts.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Visit {
    /// The place's square, its first plant's, and every square it picked
    /// a plant of.
    key: (i32, i32),
    keys: BTreeSet<(i32, i32)>,
    /// Where the plant its hands are at stands.
    plant: Pos,
    /// The tick of its first pick's start, and of its last pick's end.
    since: u64,
    last: u64,
    /// The journée of its last pick's end, from 1.
    day: u64,
    /// Joules gathered, by material.
    joules: BTreeMap<String, u64>,
    /// The tick its hands began the pick they are at.
    hand_since: Option<u64>,
    hand_ticks: u64,
    /// The picks that gave something.
    picks: u32,
    /// Where the plants it picked stand, weighted by their joules, and
    /// the last.
    sum: (i128, i128),
    at: Pos,
    /// How its last pick ended.
    work_end: Option<WorkEnd>,
    /// Why its last corner's run ended ([`CORNER_ENDS`]'s index).
    corner_end: Option<usize>,
    /// The order to walk given since its last pick.
    order: Option<String>,
}

/// The gatherings at a place, each as it ended.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GatherEnds {
    ticks_per_day: u64,
    side: i32,
    open: BTreeMap<BodyId, Visit>,
    rows: Vec<Value>,
}

/// A fieldless enum's name in snake case (`GoHome` → `go_home`).
fn snake(debug: &impl std::fmt::Debug) -> String {
    let name = format!("{debug:?}");
    let mut out = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            break;
        }
    }
    out
}

impl GatherEnds {
    /// A probe for `world`.
    #[must_use]
    pub fn new(world: &World, content: &Content) -> Self {
        Self {
            ticks_per_day: world.calendar().ticks_per_day().max(1),
            side: i32::try_from(content.needs.thought.place_tiles)
                .unwrap_or(1)
                .max(1),
            open: BTreeMap::new(),
            rows: Vec::new(),
        }
    }

    fn key_of(&self, tile: Pos) -> (i32, i32) {
        (tile.x.div_euclid(self.side), tile.y.div_euclid(self.side))
    }

    /// Whether a body on `tile` stands at the place `key`: in its square
    /// or within half a side of it, as the brain holds it.
    fn at_place(&self, tile: Pos, key: (i32, i32)) -> bool {
        let (x0, y0) = (key.0 * self.side, key.1 * self.side);
        let margin = self.side / 2;
        (x0 - margin..x0 + self.side + margin).contains(&tile.x)
            && (y0 - margin..y0 + self.side + margin).contains(&tile.y)
    }

    /// The tick's events, before the brains think of them: picks begun
    /// and ended, a step out of the place, a death.
    pub fn events(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
    ) {
        let now = world.tick().0;
        for event in events {
            match event {
                Event::WorkStarted { body, gives } => {
                    if content.material(gives).is_none_or(|m| m.food.is_none()) {
                        continue;
                    }
                    let Some(here) = world.body(*body).map(sim::Body::pos) else {
                        continue;
                    };
                    if self
                        .open
                        .get(body)
                        .is_some_and(|v| !self.at_place(here, v.key))
                    {
                        self.close((world, brains, content), *body, None);
                    }
                    // The plant its hands are at, where the world holds it.
                    let plant = world
                        .body(*body)
                        .and_then(sim::Body::work)
                        .map_or(here, |w| w.bearer.at.tile());
                    let key = self.key_of(plant);
                    let visit = self.open.entry(*body).or_insert_with(|| Visit {
                        key,
                        keys: BTreeSet::new(),
                        plant,
                        since: now,
                        last: now,
                        day: world.time().day,
                        joules: BTreeMap::new(),
                        hand_since: None,
                        hand_ticks: 0,
                        picks: 0,
                        sum: (0, 0),
                        at: plant,
                        work_end: None,
                        corner_end: None,
                        order: None,
                    });
                    visit.keys.insert(key);
                    visit.plant = plant;
                    visit.hand_since = Some(now);
                    visit.order = None;
                }
                Event::WorkStopped {
                    body,
                    gives,
                    grams,
                    why,
                } => {
                    let Some(food) = content.material(gives).and_then(|m| m.food) else {
                        continue;
                    };
                    let day = world.time().day;
                    let Some(visit) = self.open.get_mut(body) else {
                        continue;
                    };
                    let joules = u64::from(*grams) * u64::from(food.energy_kj_per_kg);
                    *visit.joules.entry(gives.clone()).or_default() += joules;
                    if let Some(since) = visit.hand_since.take() {
                        visit.hand_ticks += now.saturating_sub(since);
                    }
                    visit.picks += u32::from(*grams > 0);
                    visit.sum.0 += i128::from(visit.plant.x) * i128::from(joules);
                    visit.sum.1 += i128::from(visit.plant.y) * i128::from(joules);
                    visit.at = visit.plant;
                    (visit.last, visit.day) = (now, day);
                    visit.work_end = Some(*why);
                    visit.order = None;
                }
                Event::BodyMoved { body, to, .. } => {
                    if self
                        .open
                        .get(body)
                        .is_some_and(|v| !self.at_place(*to, v.key))
                    {
                        self.close((world, brains, content), *body, None);
                    }
                }
                Event::BodyDied { body, .. } => {
                    self.close((world, brains, content), *body, Some("died".to_owned()));
                }
                _ => {}
            }
        }
    }

    /// The turn's thoughts: the corner's runs they ended
    /// ([`Brains::take_corner_ends`]) and their orders, an order to walk
    /// kept as what takes the body away, lying down to sleep ending its
    /// gathering there.
    pub fn decisions(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        corner_ends: &[(BodyId, usize)],
        decisions: &[(BodyId, Decision)],
    ) {
        for (body, end) in corner_ends {
            if let Some(visit) = self.open.get_mut(body) {
                visit.corner_end = Some(*end);
            }
        }
        for (body, decision) in decisions {
            if !self.open.contains_key(body) {
                continue;
            }
            let why = snake(&decision.why);
            match &decision.intention {
                Intention::Sleep { .. } => {
                    self.close(
                        (world, brains, content),
                        *body,
                        Some(format!("sleep:{why}")),
                    );
                }
                Intention::MoveTo { target, .. }
                    if world.body(*body).map(sim::Body::pos) != Some(*target) =>
                {
                    let means = brains
                        .mind(*body)
                        .and_then(|m| m.objective())
                        .map_or_else(String::new, |o| snake(&o.means));
                    if let Some(visit) = self.open.get_mut(body) {
                        visit.order = Some(format!("walk:{why}:{means}"));
                    }
                }
                _ => {}
            }
        }
    }

    /// At the run's end: the gatherings still going end there.
    pub fn finish(&mut self, parts: (&World, &Brains, &Content)) {
        let bodies: Vec<BodyId> = self.open.keys().copied().collect();
        for body in bodies {
            self.close(parts, body, Some("end".to_owned()));
        }
    }

    /// What the world holds on the plants of the place `key` now: the
    /// kilojoules of food, and the trees and plants holding some.
    fn world_left(&self, world: &World, content: &Content, key: (i32, i32)) -> (u64, u32) {
        let corner = Pos::new(key.0 * self.side, key.1 * self.side);
        let chunk = corner.chunk();
        let (mut joules, mut holding) = (0_u64, 0_u32);
        for bearer in world.bearers_in(chunk).iter() {
            if self.key_of(bearer.at.tile()) != key {
                continue;
            }
            let on: u64 = world
                .ripe_on(chunk, &bearer)
                .iter()
                .filter_map(|ripe| {
                    let food = content.material(&ripe.gives)?.food?;
                    Some(u64::from(ripe.grams) * u64::from(food.energy_kj_per_kg))
                })
                .sum();
            joules += on;
            holding += u32::from(on > 0);
        }
        (joules / 1000, holding)
    }

    /// `body`'s gathering ends: its row, with what its mind holds of the
    /// place now and the world's fact. `next`, what ended it when no order
    /// to walk did.
    fn close(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        body: BodyId,
        next: Option<String>,
    ) {
        let Some(visit) = self.open.remove(&body) else {
            return;
        };
        let total: u64 = visit.joules.values().sum();
        let at = if total > 0 {
            let mean = |sum: i128| i32::try_from(sum / i128::from(total)).unwrap_or(0);
            Pos::new(mean(visit.sum.0), mean(visit.sum.1))
        } else {
            visit.at
        };
        let kind = visit
            .joules
            .iter()
            .max_by_key(|(_, j)| **j)
            .map(|(k, _)| k.clone());
        // What its mind holds of the squares it picked in, together;
        // none of them held, nothing.
        let held = visit
            .keys
            .iter()
            .filter_map(|key| {
                let centre = Pos::new(
                    key.0 * self.side + self.side / 2,
                    key.1 * self.side + self.side / 2,
                );
                brains.mind(body)?.place_held(content, centre)
            })
            .reduce(|a, b| PlaceHeld {
                plants: a.plants + b.plants,
                holding: a.holding + b.holding,
                best_kj: a.best_kj.max(b.best_kj),
                closed: a.closed.and(b.closed),
            });
        let (world_kj, world_holding) = visit
            .keys
            .iter()
            .map(|key| self.world_left(world, content, *key))
            .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let per_hour = (self.ticks_per_day / 24).max(1);
        self.rows.push(json!([
            body.0,
            visit.day,
            visit.last % self.ticks_per_day,
            visit.last.saturating_sub(visit.since),
            at.x,
            at.y,
            kind,
            total / 1000,
            visit.hand_ticks * 60 / per_hour,
            visit.picks,
            held.map(|h| h.plants),
            held.map(|h| h.holding),
            held.map(|h| h.best_kj),
            held.and_then(|h| h.closed),
            world_kj,
            world_holding,
            visit.corner_end.map(|e| CORNER_ENDS[e]),
            visit.work_end.map(|w| snake(&w)),
            next.or(visit.order),
        ]));
    }

    /// The JSON's `gather_ends`: one row a gathering, in the order they
    /// ended ([`COLUMNS`]).
    #[must_use]
    pub fn json(&self) -> Value {
        Value::Array(self.rows.clone())
    }
}
