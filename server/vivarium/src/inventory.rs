//! What grows, counted (7 December 2026, the project lead: « qu'il n'y ait
//! pas des listes qui augmentent de façon infinie »): the world's and the
//! minds' lists that can grow ([`sim::inventory`]), taken at the run's
//! start, at each cycle's end and at the run's end, each as a total and a
//! size per person alive. A list whose size per person grew by more than
//! a quarter over the last two cycles is flagged, in the data and in a
//! line on stderr. The vivarium's one measure of what grows, kept as code
//! (`docs/10-vivarium-data.md`, `inventory`). It changes nothing in the
//! run: the lists are only counted.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::World;
use sim::brain::Brains;
use sim::inventory::Inventory;

/// A list is flagged when its size per person grew by more than this, in
/// per cent, over the last two cycles.
pub const GROWING_PERCENT: u64 = 25;

/// The lists named by material (all lying, laid in a camp), and by
/// material and age: written apart.
const LYING: &str = "world/lying/";
const LYING_CAMP: &str = "world/lying_camp/";
const FOOD_LYING: &str = "world/food_lying/";

/// One inventory taken.
#[derive(Debug, Clone, PartialEq)]
pub struct Taken {
    /// `"start"`, `"cycle"` or `"end"`.
    pub at: &'static str,
    /// The cycles ended by then.
    pub cycle: u64,
    /// The journées elapsed by then.
    pub day: u64,
    /// The bodies alive.
    pub alive: u64,
    /// Each list's total.
    pub lists: BTreeMap<String, u64>,
    /// The lists flagged: each one's size per person then and now.
    pub growing: BTreeMap<String, (f64, f64)>,
}

impl Taken {
    /// A list's size per person alive.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        clippy::float_arithmetic,
        reason = "a measure for the reader, never the simulation"
    )]
    pub fn per_person(&self, total: u64) -> f64 {
        total as f64 / self.alive.max(1) as f64
    }
}

/// The inventories of a run, in order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InventoryProbe {
    /// Each inventory taken, the start first.
    pub taken: Vec<Taken>,
}

impl InventoryProbe {
    /// Takes an inventory now: `at` the start, a cycle's end or the
    /// run's end, after `cycle` cycles and `day` journées. Each list's
    /// size per person is set against the last cycle's end two cycles
    /// before at least (`days_per_cycle` journées a cycle); one grown by
    /// more than [`GROWING_PERCENT`] from more than nothing is flagged and
    /// told on stderr. The start is no base: the founders' minds start
    /// empty, so every list of theirs grows from it.
    pub fn take(
        &mut self,
        (world, brains): (&World, &Brains),
        at: &'static str,
        (cycle, day, days_per_cycle): (u64, u64, u64),
    ) {
        let mut inv = Inventory::default();
        world.inventory(&mut inv);
        brains.inventory(&mut inv);
        let mut taken = Taken {
            at,
            cycle,
            day,
            alive: u64::try_from(world.bodies().len()).unwrap_or(u64::MAX),
            lists: inv.lists().clone(),
            growing: BTreeMap::new(),
        };
        let base = self
            .taken
            .iter()
            .rev()
            .find(|t| t.at == "cycle" && t.day + 2 * days_per_cycle <= day);
        if base.is_none() && at != "start" {
            eprintln!(
                "inventory at journée {day} ({at}): {} lists, no cycle's end two cycles before to set them against yet",
                taken.lists.len()
            );
        }
        if let Some(base) = base {
            taken.growing = growing(base, &taken);
            let told: Vec<String> = taken
                .growing
                .iter()
                .map(|(name, (before, now))| format!("{name} {before:.2} → {now:.2}"))
                .collect();
            eprintln!(
                "inventory at journée {day} ({at}, against journée {}): {}",
                base.day,
                if told.is_empty() {
                    format!("nothing grew by more than {GROWING_PERCENT} % a person")
                } else {
                    format!(
                        "grew by more than {GROWING_PERCENT} % a person: {}",
                        told.join(", ")
                    )
                }
            );
        }
        self.taken.push(taken);
    }

    /// The report's `inventory`.
    #[must_use]
    pub fn json(&self) -> Value {
        let taken: Vec<Value> = self
            .taken
            .iter()
            .map(|t| {
                let pair = |total: u64| json!([total, round3(t.per_person(total))]);
                let mut lists = serde_json::Map::new();
                let mut lying = serde_json::Map::new();
                let mut lying_camp = serde_json::Map::new();
                let mut food_lying: BTreeMap<String, serde_json::Map<String, Value>> =
                    BTreeMap::new();
                for (name, &total) in &t.lists {
                    if let Some(material) = name.strip_prefix(LYING) {
                        lying.insert(material.to_owned(), pair(total));
                    } else if let Some(material) = name.strip_prefix(LYING_CAMP) {
                        lying_camp.insert(material.to_owned(), pair(total));
                    } else if let Some(rest) = name.strip_prefix(FOOD_LYING) {
                        let (material, age) = rest.split_once('/').unwrap_or((rest, ""));
                        food_lying
                            .entry(material.to_owned())
                            .or_default()
                            .insert(age.to_owned(), pair(total));
                    } else {
                        lists.insert(name.clone(), pair(total));
                    }
                }
                let growing: serde_json::Map<String, Value> = t
                    .growing
                    .iter()
                    .map(|(name, (before, now))| {
                        (name.clone(), json!([round3(*before), round3(*now)]))
                    })
                    .collect();
                json!({
                    "at": t.at,
                    "cycle": t.cycle,
                    "day": t.day,
                    "alive": t.alive,
                    "lists": lists,
                    "lying": lying,
                    "lying_camp": lying_camp,
                    "food_lying": food_lying,
                    "growing": growing,
                })
            })
            .collect();
        json!({ "growing_percent": GROWING_PERCENT, "taken": taken })
    }
}

/// The lists of `now` whose size per person grew by more than
/// [`GROWING_PERCENT`] from `base`'s, from more than nothing: each with
/// both sizes.
#[allow(
    clippy::float_arithmetic,
    clippy::cast_precision_loss,
    reason = "a measure for the reader, never the simulation"
)]
fn growing(base: &Taken, now: &Taken) -> BTreeMap<String, (f64, f64)> {
    let mut grown = BTreeMap::new();
    for (name, &total) in &now.lists {
        let before = base.per_person(base.lists.get(name).copied().unwrap_or(0));
        let after = now.per_person(total);
        if before > 0.0 && after > before * (100 + GROWING_PERCENT) as f64 / 100.0 {
            grown.insert(name.clone(), (before, after));
        }
    }
    grown
}

/// A measure to the thousandth, for the reader.
#[allow(
    clippy::float_arithmetic,
    reason = "a measure for the reader, never the simulation"
)]
fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken(day: u64, alive: u64, food: u64) -> Taken {
        Taken {
            at: "cycle",
            cycle: day / 64,
            day,
            alive,
            lists: BTreeMap::from([("mind/food".to_owned(), food)]),
            growing: BTreeMap::new(),
        }
    }

    #[test]
    fn a_list_grown_by_more_than_a_quarter_a_person_is_flagged_and_not_one_from_nothing() {
        let base = taken(0, 10, 100);
        // 10 a person, then 13: grown by 30 %.
        let grown = growing(&base, &taken(128, 20, 260));
        assert_eq!(grown.get("mind/food"), Some(&(10.0, 13.0)));
        // 12: by 20 %, not flagged.
        assert!(growing(&base, &taken(128, 20, 240)).is_empty());
        // From nothing: not a growth by a share.
        assert!(growing(&taken(0, 10, 0), &taken(128, 20, 260)).is_empty());
        let probe = InventoryProbe {
            taken: vec![base, taken(64, 10, 110)],
        };
        assert_eq!(
            probe.json()["taken"][1]["lists"]["mind/food"],
            json!([110, 11.0])
        );
    }
}
