//! « Us » by shared use, measured (26 December 2026; the project lead:
//! « on a le concept d'appartenance… à moi, à lui, à nous, ça pourrait
//! pas régler le problème du foyer? »). The JSON's `us_by_use` block: at
//! each dawn, for each living body the world wrote a spouse to, what the
//! journée and the night just closed held in common with that spouse.
//!
//! From what the mind itself did or perceived
//! ([`sim::brain::heap::UsRead`], [`Brains::door_read`], the fires its
//! body saw burning within a voice's reach, `trials.imitate_tiles`,
//! where it ate, sat awake and lay asleep): its fire, whom it heard at
//! the evening's talk, where it believes its spouse sleeps, the hours it
//! holds of it, the things it saw it lay (what the provisional rule
//! bars it from). **The world's truth, read here only and named so**:
//! who laid into the food lying that it ate or took from (a mind that
//! saw the laying could not eat it), where each lay asleep last, who
//! carries whom.
//!
//! Sampled once a game hour; a measure: no rule reads it, and a run
//! gives the same world with it as without it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::brain::Brains;
use sim::brain::heap::Door;
use sim::content::Content;
use sim::{BodyId, Event, ItemId, Place, Pos, World};

/// One body's journée under way, with its spouse.
#[derive(Debug, Clone, Default)]
struct Day {
    /// The fires it saw burning within a voice's reach as it ate.
    ate_fires: BTreeSet<Pos>,
    /// The hours awake within a voice's reach of a fire it saw, by the
    /// nearest tile burning.
    sat: BTreeMap<Pos, u32>,
    /// The fires it saw within a voice's reach as it lay asleep.
    night_fires: BTreeSet<Pos>,
    /// Where it lay asleep last (the world's fact).
    lay: Option<Pos>,
    /// The laid food it ate from, bites.
    ate: BTreeMap<ItemId, u32>,
    /// Bites and kilojoules off food its spouse laid into (the world's
    /// fact), and by which door it believed whose it was: own, seen laid,
    /// by the sleeper, someone's, nobody's.
    ate_spouse: (u32, u64),
    doors: [u32; 5],
    /// Of those bites, believed of those who sleep there, its spouse
    /// among them and itself too: « ours ».
    ours: u32,
    /// Times it took up food its spouse laid into (the world's fact).
    took_spouse: u32,
    /// The lying food it laid into.
    laid: BTreeSet<ItemId>,
    /// Layings into food its spouse had laid into (the world's fact).
    laid_with_spouse: u32,
    /// Hours awake remembering a food lying it saw its spouse lay; of
    /// them, within a voice's reach of it; of those, feeling hunger.
    barred: [u32; 3],
}

/// The measure of a run.
#[derive(Debug, Clone, Default)]
pub struct UsProbe {
    /// The food laid by a hand: who laid into it, where it lies.
    laid: BTreeMap<ItemId, (BTreeSet<BodyId>, Option<Pos>)>,
    days: BTreeMap<BodyId, Day>,
    rows: Vec<Value>,
}

fn far(a: Pos, b: Pos) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

fn xy(p: Pos) -> Value {
    json!([p.x, p.y])
}

impl UsProbe {
    /// A tick's events, after the brains thought.
    #[allow(clippy::too_many_lines)]
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
    ) {
        let alive = |b: BodyId| {
            world
                .body(b)
                .is_some_and(|b| b.condition().vitality.points() > 0)
        };
        let married: BTreeMap<BodyId, BodyId> = world
            .bodies()
            .iter()
            .filter_map(|b| Some((b.id(), b.spouse()?)))
            .filter(|&(a, b)| alive(a) && alive(b))
            .collect();
        let reach = i32::try_from(content.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
        let fires = |here: Pos| -> Vec<Pos> {
            world
                .burning_tiles_seen(here, content)
                .into_iter()
                .filter(|&f| far(f, here) <= reach)
                .collect()
        };
        let food = |material: &str| content.material(material).is_some_and(|m| m.food.is_some());
        let ate: BTreeSet<(BodyId, ItemId)> = events
            .iter()
            .filter_map(|e| match e {
                Event::BodyAte { body, item, .. } => Some((*body, *item)),
                _ => None,
            })
            .collect();
        let mut dawn = false;
        let mut gone: Vec<ItemId> = Vec::new();
        for event in events {
            match event {
                Event::DayStarted { .. } => dawn = true,
                Event::ItemAdded {
                    item,
                    material,
                    at,
                    by: Some(by),
                    ..
                } if food(material) => {
                    let heap = self.laid.entry(*item).or_default();
                    heap.1 = Some(*at);
                    self.lay_into(&married, *by, *item);
                }
                Event::Joined {
                    item,
                    into,
                    material,
                    at,
                    by,
                    ..
                } if food(material) => {
                    let poured = self.laid.remove(item).map(|h| h.0).unwrap_or_default();
                    let heap = self.laid.entry(*into).or_default();
                    heap.0.extend(poured);
                    heap.1 = Some(*at);
                    self.lay_into(&married, *by, *into);
                }
                Event::BodyAte {
                    body,
                    item,
                    energy_kj,
                    ..
                } => {
                    let Some(&spouse) = married.get(body) else {
                        continue;
                    };
                    let day = self.days.entry(*body).or_default();
                    if let Some(b) = world.body(*body) {
                        day.ate_fires.extend(fires(b.pos()));
                    }
                    let Some((layers, lying)) = self.laid.get(item) else {
                        continue;
                    };
                    *day.ate.entry(*item).or_default() += 1;
                    if !layers.contains(&spouse) {
                        continue;
                    }
                    day.ate_spouse.0 += 1;
                    day.ate_spouse.1 += u64::from(*energy_kj);
                    let door =
                        lying.and_then(|at| brains.door_read(world, content, *body, (*item, at)));
                    if let Some((door, owners, among)) = door {
                        let i = match door {
                            Door::Own => 0,
                            Door::SeenLaid => 1,
                            Door::Sleeper => 2,
                            Door::Unknown => 3,
                            Door::Nobody => 4,
                        };
                        day.doors[i] += 1;
                        if i == 2 && among && owners.contains(&spouse) {
                            day.ours += 1;
                        }
                    }
                }
                Event::ItemChanged {
                    item, by: Some(by), ..
                } if !ate.contains(&(*by, *item)) => self.took(&married, *by, *item),
                Event::ItemRemoved { item, by, .. } => {
                    if let Some(by) = by.filter(|b| !ate.contains(&(*b, *item))) {
                        self.took(&married, by, *item);
                    }
                    // Eaten to the last of it where it lay: the world
                    // tells its last bite after this, and the door is
                    // read where it lay.
                    let eaten = by.is_some_and(|b| ate.contains(&(b, *item)));
                    if let Some(heap) = self.laid.get_mut(item).filter(|_| !eaten) {
                        heap.1 = None;
                    }
                    if world.item(*item).is_none() {
                        gone.push(*item);
                    }
                }
                _ => {}
            }
        }
        for item in gone {
            self.laid.remove(&item);
        }
        let per_hour = (world.calendar().ticks_per_day() / 24).max(1);
        if world.tick().0 % per_hour == 0 {
            for (&id, &spouse) in &married {
                let Some(body) = world.body(id) else {
                    continue;
                };
                let here = body.pos();
                let seen = fires(here);
                let day = self.days.entry(id).or_default();
                if body.condition().asleep {
                    day.lay = Some(here);
                    day.night_fires.extend(seen);
                    continue;
                }
                if let Some(&f) = seen.iter().min_by_key(|&&f| (far(f, here), f.y, f.x)) {
                    *day.sat.entry(f).or_default() += 1;
                }
                let barred: Vec<Pos> = brains
                    .us_read(world, content, id, spouse)
                    .map(|r| r.barred)
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|i| world.item(i))
                    .filter(|i| food(i.material()))
                    .filter_map(|i| match i.place() {
                        Place::Ground { pos, .. } => Some(pos),
                        Place::Carried { .. } => None,
                    })
                    .collect();
                if barred.is_empty() {
                    continue;
                }
                day.barred[0] += 1;
                if barred.iter().any(|&p| far(p, here) <= reach) {
                    day.barred[1] += 1;
                    if body.condition().hunger_shown(&content.needs).day > 0 {
                        day.barred[2] += 1;
                    }
                }
            }
        }
        if dawn {
            self.dawn((world, brains, content), &married);
        }
    }

    /// `by` laid into `item`.
    fn lay_into(&mut self, married: &BTreeMap<BodyId, BodyId>, by: BodyId, item: ItemId) {
        let heap = self.laid.entry(item).or_default();
        let with = married.get(&by).is_some_and(|s| heap.0.contains(s));
        heap.0.insert(by);
        if married.contains_key(&by) {
            let day = self.days.entry(by).or_default();
            day.laid.insert(item);
            day.laid_with_spouse += u32::from(with);
        }
    }

    /// `by` took from `item` without eating it.
    fn took(&mut self, married: &BTreeMap<BodyId, BodyId>, by: BodyId, item: ItemId) {
        let (Some(spouse), Some(heap)) = (married.get(&by), self.laid.get(&item)) else {
            return;
        };
        if heap.0.contains(spouse) && heap.1.is_some() {
            self.days.entry(by).or_default().took_spouse += 1;
        }
    }

    /// The dawn: one row a married body, the journée and the night closed.
    fn dawn(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        married: &BTreeMap<BodyId, BodyId>,
    ) {
        let today = world.time().day;
        let mut days = std::mem::take(&mut self.days);
        for (&id, &spouse) in married {
            let day = days.remove(&id).unwrap_or_default();
            let Some(read) = brains.us_read(world, content, id, spouse) else {
                continue;
            };
            // The children of the two, living: fed by this one (its own
            // memory of giving, `Brains::feeds`), carried by it now (the
            // world's fact).
            let children: Vec<&sim::Body> = world
                .bodies()
                .iter()
                .filter(|c| c.condition().vitality.points() > 0)
                .filter(|c| {
                    let of = |p: Option<BodyId>| p == Some(id) || p == Some(spouse);
                    of(c.mother()) && of(c.father())
                })
                .collect();
            let fed: Vec<u32> = children
                .iter()
                .filter(|c| brains.feeds(id, c.id()))
                .map(|c| c.id().0)
                .collect();
            let carried: Vec<u32> = children
                .iter()
                .filter(|c| c.carried_by() == Some(id))
                .map(|c| c.id().0)
                .collect();
            self.rows.push(json!({
                "day": today,
                "body": id.0,
                "spouse": spouse.0,
                "home": xy(read.home),
                "heard": read.heard,
                "fire": read.fire.map(xy),
                "bed": read.bed.map(xy),
                "nights": [read.nights.0, read.nights.1],
                "holder": read.holder,
                "hours": [read.hours.0, read.hours.1],
                "help": read.help,
                "barred_now": read.barred.len(),
                "lay": day.lay.map(xy),
                "ate_fires": day.ate_fires.iter().map(|&p| xy(p)).collect::<Vec<_>>(),
                "sat": day.sat.iter().map(|(&p, &h)| json!([p.x, p.y, h])).collect::<Vec<_>>(),
                "night_fires": day.night_fires.iter().map(|&p| xy(p)).collect::<Vec<_>>(),
                "ate": day.ate.iter().map(|(i, &n)| json!([i.0, n])).collect::<Vec<_>>(),
                "ate_spouse": [day.ate_spouse.0, day.ate_spouse.1],
                "doors": day.doors,
                "ours": day.ours,
                "took_spouse": day.took_spouse,
                "laid": day.laid.iter().map(|i| i.0).collect::<Vec<_>>(),
                "laid_with_spouse": day.laid_with_spouse,
                "barred": day.barred,
                "children": children.len(),
                "fed": fed,
                "carried": carried,
            }));
        }
    }

    /// The JSON's `us_by_use` block.
    #[must_use]
    pub fn json(&self, content: &Content) -> Value {
        json!({
            "reach_tiles": content.needs.trials.imitate_tiles,
            "near_tiles": content.needs.moving.circle_near_tiles,
            "rows": self.rows,
        })
    }
}
