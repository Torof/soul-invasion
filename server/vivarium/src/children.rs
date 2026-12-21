//! The children under glass (the children's lot, 3 December 2026; the
//! study `etude-enfants-2026-12-03.md`, § 5 step 1): each dawn, for every
//! child, near whom it lay, whether its camp is its mother's, its person
//! by the dependence count and the strength of its tie; every child's
//! death with how far it was from the nearest grown body and from its
//! mother; and each mother's change of camp, with the children who went
//! with her and those who stayed. Section `children` of the JSON
//! (`docs/10`). The ages here are the measure's bands, never a rule.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::brain::{Bond, Brains};
use sim::content::Content;
use sim::{Body, BodyId, Event, Pos, World};

/// The age bands, from their first age in years.
const BANDS: [(u64, &str); 5] = [
    (0, "0-1"),
    (2, "2-4"),
    (5, "5-7"),
    (8, "8-11"),
    (12, "12-15"),
];

/// A child is under this age, in thousandths of a year: the measure's.
const CHILD_MILLI: u64 = 16_000;

/// How near a body lies to another, in tiles on either axis, to lie
/// near it.
const NEAR_TILES: i32 = 2;

/// Whom a child's person is to it.
const RELATIONS: [&str; 7] = [
    "mother",
    "father",
    "grandparent",
    "sibling",
    "other",
    "none",
    "hearth",
];

fn band(age_milli: u64) -> usize {
    BANDS
        .iter()
        .rposition(|&(from, _)| age_milli / 1000 >= from)
        .unwrap_or(0)
}

/// What one band counts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Band {
    /// Child-dawns.
    dawns: u64,
    /// Of them, its mother alive.
    mother_alive: u64,
    /// Of those, lying within `NEAR_TILES` of her.
    near_mother: u64,
    /// Of those, its camp not its mother's.
    camp_apart: u64,
    /// Its person, by relation.
    person: [u64; 7],
    /// Its person, by relation, on the dawns its camp is not its
    /// mother's.
    apart_person: [u64; 7],
    /// The strength of its tie, summed, in thousandths.
    strength: u64,
    /// The dawns no living grown body lay within `NEAR_TILES` of it.
    alone: u64,
}

/// A child's death.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Death {
    body: BodyId,
    day: u64,
    age_milli: u64,
    cause: &'static str,
    /// Tiles to the nearest living grown body.
    nearest_grown: Option<i64>,
    /// Tiles to its mother, alive.
    mother: Option<i64>,
    /// Its person's relation and the tiles to it.
    person: &'static str,
    person_tiles: Option<i64>,
    strength: u64,
}

/// A child as it was at the last dawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Last {
    tick: u64,
    age_milli: u64,
    mother: Option<BodyId>,
    person: Option<Bond>,
    strength: u64,
}

/// The children's probe.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChildrenProbe {
    bands: [Band; 5],
    deaths: Vec<Death>,
    /// Each body's camp at the last dawn.
    camps: BTreeMap<BodyId, Pos>,
    /// Each child at the last dawn: its age, its person and the strength
    /// of its tie. A body that dies leaves the world before the probe sees
    /// its death, its mind too by the brain's turn: what it was is read here.
    last: BTreeMap<BodyId, Last>,
    /// Mothers' changes of camp with living children, and those children
    /// who went with her, or stayed, by band.
    mother_moves: u64,
    went: [u64; 5],
    stayed: [u64; 5],
    /// Each child that stayed when its mother changed camp (8 December
    /// 2026): the journée, the child, its mother, its age in thousandths
    /// of years.
    left: Vec<(i64, BodyId, BodyId, u64)>,
    /// Each game hour (lot 4a, 22 December 2026, the !Kung/Hadza check):
    /// the hours of young children (under `YOUNG_MILLI`) with a living
    /// mother, and of them within her sight; the hours of their mothers,
    /// and of them gathering out of sight of their camp.
    young_hours: u64,
    young_in_sight_hours: u64,
    mother_hours: u64,
    mother_gathering_out_hours: u64,
}

/// A young child of the hourly count: under 8 years.
const YOUNG_MILLI: u64 = 8_000;

fn tiles(a: Pos, b: Pos) -> i64 {
    i64::from((a.x - b.x).abs().max((a.y - b.y).abs()))
}

fn alive(b: &Body) -> bool {
    b.condition().vitality.points() > 0
}

/// Whom `person` is to the child `id` of `mother` (its father read from
/// the world while it lives, from its mother's spouse never).
fn relation(world: &World, (id, mother): (BodyId, Option<BodyId>), person: Option<Bond>) -> usize {
    let p = match person {
        None => return 5,
        Some(Bond::Hearth) => return 6,
        Some(Bond::Person(p)) => p,
    };
    if mother == Some(p) {
        return 0;
    }
    let father = world.body(id).and_then(Body::father);
    if father == Some(p) {
        return 1;
    }
    let grand = [mother, father].iter().flatten().any(|&k| {
        world
            .body(k)
            .is_some_and(|k| k.mother() == Some(p) || k.father() == Some(p))
    });
    if grand {
        return 2;
    }
    let sibling = world
        .body(p)
        .is_some_and(|o| mother.is_some() && o.mother() == mother);
    if sibling { 3 } else { 4 }
}

impl ChildrenProbe {
    /// One tick: a child's death; a dawn's samples just after dawn.
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
    ) {
        let per_day = world.calendar().ticks_per_day();
        let tick = world.tick().0;
        for event in events {
            if let Event::BodyDied {
                body, cause, at, ..
            } = event
                && let Some(&last) = self.last.get(body)
            {
                // Its age now: the dawn's and the whole days since.
                let since = (tick - last.tick) / per_day.max(1) * 1000
                    / u64::from(world.calendar().days_per_age_year().max(1));
                let last = Last {
                    age_milli: last.age_milli + since,
                    ..last
                };
                if last.age_milli < CHILD_MILLI {
                    self.death(
                        world,
                        (*body, last, *at),
                        crate::json::cause_key(*cause),
                        tick / per_day + 1,
                    );
                }
                self.last.remove(body);
            }
        }
        if tick % per_day == 2 {
            self.dawn(world, brains, content);
        }
        if tick % (per_day / 24).max(1) == 0 {
            self.hour(world, brains, content);
        }
    }

    /// One game hour's samples (lot 4a).
    fn hour(&mut self, world: &World, brains: &Brains, content: &Content) {
        let mut mothers: std::collections::BTreeSet<BodyId> = std::collections::BTreeSet::new();
        for b in world.bodies().iter().filter(|b| alive(b)) {
            if world.age_milli(b) >= YOUNG_MILLI {
                continue;
            }
            let Some(m) = b.mother().and_then(|m| world.body(m)).filter(|m| alive(m)) else {
                continue;
            };
            self.young_hours += 1;
            let sight = i64::from(world.sight_tiles_at(b.pos(), content));
            if tiles(m.pos(), b.pos()) <= sight {
                self.young_in_sight_hours += 1;
            }
            mothers.insert(m.id());
        }
        for &m in &mothers {
            let Some(body) = world.body(m) else { continue };
            self.mother_hours += 1;
            let Some(camp) = brains.mind(m).map(|mind| brains.hearth_camp(mind.home())) else {
                continue;
            };
            let sight = i64::from(world.sight_tiles_at(camp, content));
            if body.work().is_some() && tiles(body.pos(), camp) > sight {
                self.mother_gathering_out_hours += 1;
            }
        }
    }

    fn death(
        &mut self,
        world: &World,
        (id, last, at): (BodyId, Last, Pos),
        cause: &'static str,
        day: u64,
    ) {
        let nearest_grown = world
            .bodies()
            .iter()
            .filter(|o| o.id() != id && alive(o) && world.age_milli(o) >= CHILD_MILLI)
            .map(|o| tiles(o.pos(), at))
            .min();
        let mother = last
            .mother
            .and_then(|m| world.body(m))
            .filter(|m| alive(m))
            .map(|m| tiles(m.pos(), at));
        let person_tiles = last
            .person
            .and_then(|t| match t {
                Bond::Person(p) => world.body(p),
                Bond::Hearth => None,
            })
            .filter(|p| alive(p))
            .map(|p| tiles(p.pos(), at));
        self.deaths.push(Death {
            body: id,
            day,
            age_milli: last.age_milli,
            cause,
            nearest_grown,
            mother,
            person: RELATIONS[relation(world, (id, last.mother), last.person)],
            person_tiles,
            strength: last.strength,
        });
    }

    fn dawn(&mut self, world: &World, brains: &Brains, content: &Content) {
        let camp_of = |id: BodyId| brains.mind(id).map(|m| brains.hearth_camp(m.home()));
        let mut camps = BTreeMap::new();
        for b in world.bodies().iter().filter(|b| alive(b)) {
            if let Some(c) = camp_of(b.id()) {
                camps.insert(b.id(), c);
            }
        }
        let grown: Vec<&Body> = world
            .bodies()
            .iter()
            .filter(|o| alive(o) && world.age_milli(o) >= CHILD_MILLI)
            .collect();
        // Each child's dawn, kept for its death.
        self.last.clear();
        for b in world.bodies().iter().filter(|b| alive(b)) {
            let age = world.age_milli(b);
            if age >= CHILD_MILLI {
                continue;
            }
            let band = &mut self.bands[band(age)];
            band.dawns += 1;
            let (person, strength) = brains.person_of(world, content, b.id());
            let rel = relation(world, (b.id(), b.mother()), person);
            self.last.insert(
                b.id(),
                Last {
                    tick: world.tick().0,
                    age_milli: age,
                    mother: b.mother(),
                    person,
                    strength,
                },
            );
            band.person[rel] += 1;
            band.strength += strength;
            if !grown
                .iter()
                .any(|g| g.id() != b.id() && tiles(g.pos(), b.pos()) <= i64::from(NEAR_TILES))
            {
                band.alone += 1;
            }
            if let Some(m) = b.mother().and_then(|m| world.body(m)).filter(|m| alive(m)) {
                band.mother_alive += 1;
                if tiles(m.pos(), b.pos()) <= i64::from(NEAR_TILES) {
                    band.near_mother += 1;
                }
                if camps.get(&b.id()) != camps.get(&m.id()) {
                    band.camp_apart += 1;
                    band.apart_person[rel] += 1;
                }
            }
        }
        // Each mother's change of camp, with her children.
        for m in world.bodies().iter().filter(|b| alive(b)) {
            let (Some(&now), Some(&was)) = (camps.get(&m.id()), self.camps.get(&m.id())) else {
                continue;
            };
            if now == was {
                continue;
            }
            let children: Vec<&Body> = world
                .bodies()
                .iter()
                .filter(|c| {
                    alive(c) && c.mother() == Some(m.id()) && world.age_milli(c) < CHILD_MILLI
                })
                .collect();
            if children.is_empty() {
                continue;
            }
            self.mother_moves += 1;
            for c in children {
                let i = band(world.age_milli(c));
                if camps.get(&c.id()) == Some(&now) {
                    self.went[i] += 1;
                } else {
                    self.stayed[i] += 1;
                    self.left
                        .push((world.today(), c.id(), m.id(), world.age_milli(c)));
                }
            }
        }
        self.camps = camps;
    }

    /// The `children` section of the JSON.
    pub fn json(&self) -> Value {
        let rel = |counts: &[u64; 7]| -> Value {
            RELATIONS
                .iter()
                .zip(counts)
                .map(|(r, n)| ((*r).to_string(), json!(n)))
                .collect::<serde_json::Map<_, _>>()
                .into()
        };
        let bands: Vec<Value> = BANDS
            .iter()
            .zip(&self.bands)
            .enumerate()
            .map(|(i, ((_, name), b))| {
                json!({
                    "band": name,
                    "dawns": b.dawns,
                    "mother_alive": b.mother_alive,
                    "near_mother": b.near_mother,
                    "camp_apart": b.camp_apart,
                    "alone": b.alone,
                    "person": rel(&b.person),
                    "apart_person": rel(&b.apart_person),
                    "strength_permille": b.strength.checked_div(b.dawns).unwrap_or(0),
                    "went_with_mother": self.went[i],
                    "stayed_behind": self.stayed[i],
                })
            })
            .collect();
        let deaths: Vec<Value> = self
            .deaths
            .iter()
            .map(|d| {
                json!({
                    "body": d.body.0,
                    "day": d.day,
                    "age_milli": d.age_milli,
                    "cause": d.cause,
                    "nearest_grown_tiles": d.nearest_grown,
                    "mother_tiles": d.mother,
                    "person": d.person,
                    "person_tiles": d.person_tiles,
                    "strength_permille": d.strength,
                })
            })
            .collect();
        json!({
            "hours": {
                "young": self.young_hours,
                "young_in_sight_of_mother": self.young_in_sight_hours,
                "mothers": self.mother_hours,
                "mothers_gathering_out_of_camp": self.mother_gathering_out_hours,
            },
            "near_tiles": NEAR_TILES,
            "bands": bands,
            "deaths": deaths,
            "mother_moves": self.mother_moves,
            "left": self.left.iter().map(|&(day, child, mother, age_milli)| json!({
                "day": day,
                "child": child.0,
                "mother": mother.0,
                "age_milli": age_milli,
            })).collect::<Vec<_>>(),
        })
    }
}
