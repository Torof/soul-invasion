//! The objective slot under glass (D60, 28 November 2026): what the
//! minds were after, because of what, and where their means came from.
//! Section `objectives` of the JSON (`docs/10`), new keys only. The
//! journal (`--journal`) holds the same news one by one: who, when, in
//! what order (`tools/lab/journal.py FILE objectives`).

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::brain::{Brains, Means, News, ObjectiveStep};
use sim::content::Content;
use sim::{BodyId, World};

mod thought;

/// A felt thing left unanswered, by person: the last day it was, the
/// days in a row it has been, and the longest row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Row {
    last: u32,
    run: u32,
}

/// One felt thing's count over the run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Borne {
    /// The person-days it was left unanswered.
    person_days: u64,
    /// Of them, those that followed a day of the same, for the same
    /// person.
    again: u64,
    /// The longest row of days, for one person.
    longest: u32,
    rows: BTreeMap<BodyId, Row>,
}

impl Borne {
    fn note(&mut self, body: BodyId, day: u32) {
        self.person_days += 1;
        let row = self.rows.entry(body).or_default();
        if row.run > 0 && day == row.last + 1 {
            row.run += 1;
            self.again += 1;
        } else {
            row.run = 1;
        }
        row.last = day;
        self.longest = self.longest.max(row.run);
    }

    fn json(&self) -> Value {
        json!({
            "person_days": self.person_days,
            "again_the_day_after": self.again,
            "longest_days_in_a_row": self.longest,
            "people": self.rows.len(),
        })
    }
}

/// The probe.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObjectivesProbe {
    /// Whether the content holds the slot.
    pub on: bool,
    /// The living counted each day: the person-days.
    pub person_days: u64,
    last_day: u64,
    /// Objectives born.
    pub born: u64,
    /// Means taken (the first of each objective, and each change), by
    /// where they come from.
    pub by_source: BTreeMap<String, u64>,
    /// The same, by means.
    pub by_means: BTreeMap<String, u64>,
    /// Objectives born, by root.
    pub by_root: BTreeMap<String, u64>,
    /// Objectives born, by what they want.
    pub by_want: BTreeMap<String, u64>,
    /// Objectives ended, by how.
    pub ends: BTreeMap<String, u64>,
    /// The game minutes the ended ones cost, by how.
    pub cost_minutes: BTreeMap<String, u64>,
    /// Times one was set to wait; times one was resumed.
    pub interrupted: u64,
    /// Times one was resumed.
    pub resumed: u64,
    /// Objectives born, by level (1: serving no other).
    pub levels: BTreeMap<u32, u64>,
    /// Each person's deepest level.
    deepest: BTreeMap<BodyId, u32>,
    /// The open ones' levels, by person and number.
    open: BTreeMap<(BodyId, u32), u32>,
    /// Decisions no branch of the cascade named.
    pub unlabelled: u64,
    thirst: Borne,
    hunger: Borne,
    cold: Borne,
    /// The water memory at the run's end, with the new way of thirst.
    water: Option<WaterMemory>,
    /// The counters of the thought's moments (lot P0 of the thought).
    thought: thought::Thoughts,
}

/// Who holds a place where its thirst ceased, at the run's end (D60,
/// second step).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct WaterMemory {
    /// The living, infants aside.
    living: u32,
    /// Of them, holding at least one place.
    holding: u32,
    /// The places they hold, summed.
    places: u32,
    /// Of those places, lived (drunk at) by their holder.
    lived: u32,
    /// The living under sixteen, infants aside.
    children: u32,
    /// Of them, holding at least one place: learnt by drinking there.
    children_holding: u32,
}

/// A name as the JSON spells it: `KeptDeed` gives `kept_deed`, and what
/// follows a name (its fields) is left out.
fn snake(debug: &impl std::fmt::Debug) -> String {
    let text = format!("{debug:?}");
    let mut out = String::new();
    for (i, c) in text.chars().enumerate() {
        if !c.is_ascii_alphanumeric() {
            if c == '(' {
                out.push('_');
                continue;
            }
            if c == ')' {
                continue;
            }
            break;
        }
        if c.is_ascii_uppercase() && i > 0 && !out.ends_with('_') {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

impl ObjectivesProbe {
    /// A probe for a run on `content`.
    #[must_use]
    pub fn new(content: &Content) -> Self {
        Self {
            on: content.needs.objective.is_some(),
            ..Self::default()
        }
    }

    /// A tick: the living counted once a day.
    pub fn tick(&mut self, world: &World) {
        let day = world.time().day;
        if !self.on || day == self.last_day {
            return;
        }
        self.last_day = day;
        self.thought.day_ticks(world.calendar().ticks_per_day());
        let living = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0)
            .count();
        self.person_days += u64::try_from(living).unwrap_or(u64::MAX);
    }

    fn means(&mut self, means: Means, source: impl std::fmt::Debug) {
        *self.by_source.entry(snake(&source)).or_default() += 1;
        *self.by_means.entry(snake(&means)).or_default() += 1;
        self.unlabelled += u64::from(means == Means::Unlabelled);
    }

    /// The brain's news of a turn.
    pub fn news(&mut self, batch: &[News]) {
        for news in batch {
            self.thought.news(news);
            match news {
                News::Objective { body, id, step, .. } => match step {
                    ObjectiveStep::Born {
                        want,
                        root,
                        parent,
                        means,
                        source,
                        ..
                    } => {
                        self.born += 1;
                        *self.by_root.entry(snake(root)).or_default() += 1;
                        *self.by_want.entry(snake(want)).or_default() += 1;
                        self.means(*means, source);
                        let level = parent
                            .and_then(|p| self.open.get(&(*body, p)))
                            .map_or(1, |l| l + 1);
                        self.open.insert((*body, *id), level);
                        *self.levels.entry(level).or_default() += 1;
                        let deepest = self.deepest.entry(*body).or_default();
                        *deepest = (*deepest).max(level);
                    }
                    ObjectiveStep::Means { means, source } => self.means(*means, source),
                    ObjectiveStep::Interrupted { .. } => self.interrupted += 1,
                    ObjectiveStep::Resumed => self.resumed += 1,
                    ObjectiveStep::Ended { how, cost_minutes } => {
                        self.open.remove(&(*body, *id));
                        *self.ends.entry(snake(how)).or_default() += 1;
                        *self.cost_minutes.entry(snake(how)).or_default() += cost_minutes;
                    }
                },
                News::Unanswered {
                    body,
                    day,
                    thirst,
                    hunger,
                    cold,
                    ..
                } => {
                    for (felt, borne) in [
                        (thirst, &mut self.thirst),
                        (hunger, &mut self.hunger),
                        (cold, &mut self.cold),
                    ] {
                        if *felt {
                            borne.note(*body, *day);
                        }
                    }
                }
                _ => {}
            }
        }
        self.thought.end_of_batch();
    }

    /// The run's last tick: who holds a place where its thirst ceased.
    pub fn end(&mut self, (world, content): (&World, &Content), brains: &Brains) {
        if !content.needs.objective.as_ref().is_some_and(|o| o.thirst) {
            return;
        }
        let mut memory = WaterMemory::default();
        for body in world.bodies() {
            if world.is_infant(body, content) || body.condition().vitality.points() == 0 {
                continue;
            }
            let places = brains.mind(body.id()).map_or(&[][..], |m| m.water_memory());
            let child = world.age_milli(body) < 16_000;
            memory.living += 1;
            memory.children += u32::from(child);
            memory.holding += u32::from(!places.is_empty());
            memory.children_holding += u32::from(child && !places.is_empty());
            memory.places += u32::try_from(places.len()).unwrap_or(u32::MAX);
            memory.lived +=
                u32::try_from(places.iter().filter(|q| !q.given).count()).unwrap_or(u32::MAX);
        }
        self.water = Some(memory);
    }

    /// The section as JSON.
    #[must_use]
    pub fn json(&self) -> Value {
        if !self.on {
            return json!({ "on": false });
        }
        let water = self.water.unwrap_or_default();
        let taken: u64 = self.by_source.values().sum();
        let ours = ["reflex", "written"]
            .iter()
            .filter_map(|k| self.by_source.get(*k))
            .sum::<u64>();
        let mut by_person: BTreeMap<u32, u64> = BTreeMap::new();
        for level in self.deepest.values() {
            *by_person.entry(*level).or_default() += 1;
        }
        let ended: u64 = self.ends.values().sum();
        json!({
            "on": true,
            "person_days": self.person_days,
            "born": self.born,
            "means_taken": taken,
            "by_source": self.by_source,
            "reflex_or_written_permille": ours.saturating_mul(1000) / taken.max(1),
            "by_means": self.by_means,
            "by_root": self.by_root,
            "by_want": self.by_want,
            "ends": self.ends,
            "open_at_the_end": self.born.saturating_sub(ended),
            "cost_minutes_by_end": self.cost_minutes,
            "interrupted": self.interrupted,
            "resumed": self.resumed,
            "levels": self.levels.iter().map(|(l, n)| json!({"level": l, "objectives": n})).collect::<Vec<_>>(),
            "deepest_level_by_person": by_person.iter().map(|(l, n)| json!({"level": l, "people": n})).collect::<Vec<_>>(),
            "unlabelled": self.unlabelled,
            "water_memory": {
                "on": self.water.is_some(),
                "living": water.living,
                "holding": water.holding,
                "places": water.places,
                "places_lived": water.lived,
                "children": water.children,
                "children_holding": water.children_holding,
            },
            "thought": self.thought.json((self.interrupted, self.resumed), &self.ends),
            "unanswered": {
                "thirst": self.thirst.json(),
                "hunger": self.hunger.json(),
                "cold": self.cold.json(),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::brain::{ObjectiveEnd, Origin, Root, Spot, Thing, Want};

    #[test]
    fn names_are_spelt_for_the_json() {
        assert_eq!(snake(&Origin::KeptDeed), "kept_deed");
        assert_eq!(snake(&Want::Have(Thing::Food)), "have_food");
        assert_eq!(snake(&Want::BeAt(Spot::NewHome)), "be_at_new_home");
        assert_eq!(snake(&ObjectiveEnd::Ceased), "ceased");
    }

    #[test]
    fn the_news_are_counted_by_source_root_and_end_and_the_days_in_a_row() {
        let mut probe = ObjectivesProbe {
            on: true,
            ..ObjectivesProbe::default()
        };
        let body = BodyId(3);
        let step = |id, step| News::Objective {
            body,
            id,
            step,
            at: 0,
        };
        let borne = |day| News::Unanswered {
            body,
            day,
            thirst: false,
            hunger: true,
            cold: false,
            at: 0,
        };
        probe.news(&[
            step(
                0,
                ObjectiveStep::Born {
                    want: Want::Cease,
                    whom: body,
                    root: Root::Thirst,
                    parent: None,
                    means: Means::ToKnownWater,
                    source: Origin::Written,
                },
            ),
            step(
                0,
                ObjectiveStep::Means {
                    means: Means::DrinkHere,
                    source: Origin::Reflex,
                },
            ),
            step(
                0,
                ObjectiveStep::Ended {
                    how: ObjectiveEnd::Ceased,
                    cost_minutes: 40,
                },
            ),
            borne(3),
            borne(4),
            borne(6),
        ]);
        let json = probe.json();
        assert_eq!(json["born"], 1);
        assert_eq!(json["means_taken"], 2);
        assert_eq!(json["by_source"]["written"], 1);
        assert_eq!(json["by_source"]["reflex"], 1);
        assert_eq!(json["reflex_or_written_permille"], 1000);
        assert_eq!(json["by_root"]["thirst"], 1);
        assert_eq!(json["ends"]["ceased"], 1);
        assert_eq!(json["cost_minutes_by_end"]["ceased"], 40);
        assert_eq!(json["open_at_the_end"], 0);
        assert_eq!(json["levels"][0]["objectives"], 1);
        assert_eq!(json["unanswered"]["hunger"]["person_days"], 3);
        assert_eq!(json["unanswered"]["hunger"]["again_the_day_after"], 1);
        assert_eq!(json["unanswered"]["hunger"]["longest_days_in_a_row"], 2);
        assert_eq!(json["unanswered"]["thirst"]["person_days"], 0);
    }
}
