//! What can grow, counted (the vivarium's inventory, 7 December 2026: the
//! project lead, « qu'il n'y ait pas des listes qui augmentent de façon
//! infinie »): every list the world and the minds hold that is not bounded
//! by construction, by name, with its size now. A measure: read by no rule,
//! changing nothing; the vivarium takes one at each cycle's end and at the
//! end of a run (`docs/10-vivarium-data.md`, `inventory`).
//!
//! A list is bounded by construction when a cap holds it (a constant or a
//! content value), when it has one entry a kind of the content (a material,
//! a crop, an activity, a problem), or when it is emptied at every turn:
//! those are not counted, and the data's documentation says which and why.
//! The others are, whatever their size today: a list emptied at each fire
//! or each journée still grows when the fire or the journée never comes.

use std::collections::BTreeMap;

use crate::brain::HOME_NIGHT_TILES;
use crate::{Place, Pos, World};

/// The sizes of the lists that can grow, by name: `world/…` the world's,
/// `brains/…` the minds' shared ones, `well/…` the one memory, `mind/…`
/// summed over every mind, `events/…` what waits for a reader.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inventory {
    lists: BTreeMap<String, u64>,
}

impl Inventory {
    /// Adds `n` to the list `name`, which is counted from now on even at 0.
    pub fn add(&mut self, name: &str, n: usize) {
        let n = u64::try_from(n).unwrap_or(u64::MAX);
        match self.lists.get_mut(name) {
            Some(total) => *total += n,
            None => {
                self.lists.insert(name.to_owned(), n);
            }
        }
    }

    /// Every list counted, by name.
    #[must_use]
    pub fn lists(&self) -> &BTreeMap<String, u64> {
        &self.lists
    }
}

/// A food lying's age class by the journées since it was made: within its
/// first journée, its first season, its first cycle, or older.
fn age_class(days: u64, days_per_cycle: u64) -> &'static str {
    if days < 1 {
        "journee"
    } else if days < (days_per_cycle / 4).max(1) {
        "season"
    } else if days < days_per_cycle.max(1) {
        "cycle"
    } else {
        "older"
    }
}

impl World {
    /// The world's lists that can grow, added to `inv` (a measure).
    ///
    /// The items stored are told by where they are: carried, lying within
    /// [`HOME_NIGHT_TILES`] of a home a mind holds (laid in a camp) or
    /// elsewhere on the ground; those lying by material, and those laid in
    /// a camp by material too; the food lying by material and age class
    /// (its first journée, season, cycle, or older).
    pub fn inventory(&self, inv: &mut Inventory) {
        inv.add("world/bodies", self.bodies.len());
        inv.add(
            "world/body/route",
            self.bodies.iter().map(|b| b.route.len()).sum(),
        );
        inv.add(
            "world/body/carried",
            self.bodies.iter().map(|b| b.carried.len()).sum(),
        );
        let mut homes: Vec<Pos> = self.homes.values().copied().collect();
        homes.extend(self.camps.values().map(|(_, fire)| *fire));
        homes.sort_unstable_by_key(|p| (p.y, p.x));
        homes.dedup();
        let at_camp = |at: Pos| {
            homes.iter().any(|h| {
                (h.x - at.x).abs() <= HOME_NIGHT_TILES && (h.y - at.y).abs() <= HOME_NIGHT_TILES
            })
        };
        let (per_day, per_cycle) = (
            self.calendar.ticks_per_day().max(1),
            u64::from(self.calendar.days_per_cycle()),
        );
        inv.add("world/items", self.items.len());
        inv.add("world/items/carried", 0);
        inv.add("world/items/lying_camp", 0);
        inv.add("world/items/lying_away", 0);
        for item in self.items.values() {
            let Place::Ground { pos } = item.place else {
                inv.add("world/items/carried", 1);
                continue;
            };
            let at = if at_camp(pos) { "camp" } else { "away" };
            inv.add(&format!("world/items/lying_{at}"), 1);
            inv.add(&format!("world/lying/{}", item.material), 1);
            if at == "camp" {
                inv.add(&format!("world/lying_camp/{}", item.material), 1);
            }
            if self
                .food_materials
                .as_ref()
                .is_some_and(|food| food.contains(&item.material))
            {
                let days = self.tick.0.saturating_sub(item.made.0) / per_day;
                let age = age_class(days, per_cycle);
                inv.add(&format!("world/food_lying/{}/{age}", item.material), 1);
            }
        }
        inv.add("world/corpses", self.corpses.len());
        inv.add("world/remains", self.remains.len());
        inv.add("world/kept", self.kept.len());
        inv.add(
            "world/kept_in",
            self.kept_in
                .values()
                .map(std::collections::BTreeSet::len)
                .sum(),
        );
        inv.add("world/kept_stamps", self.kept_stamps.len());
        inv.add("world/kept_chunks", self.kept_chunks.len());
        inv.add("world/kept_parts", self.kept_parts.len());
        inv.add("world/ground/chunks", self.ground.len());
        inv.add("world/food_ground/chunks", self.food_ground.len());
        inv.add(
            "world/food_ground/items",
            self.food_ground
                .values_unordered()
                .map(std::collections::BTreeSet::len)
                .sum(),
        );
        inv.add("world/by_chunk", self.by_chunk.len());
        inv.add("world/changes/chunks", self.changes.len());
        for what in ["taken", "felled", "scars", "planted", "built", "picked"] {
            inv.add(&format!("world/changes/{what}"), 0);
        }
        for c in self.changes.values_unordered() {
            inv.add("world/changes/taken", c.taken.len());
            inv.add("world/changes/felled", c.felled.len());
            inv.add("world/changes/scars", c.scars.len());
            inv.add("world/changes/planted", c.planted.len());
            inv.add("world/changes/built", c.built.len());
            inv.add("world/changes/picked", c.picked.len());
        }
        inv.add("world/effort", self.effort.0.len());
        inv.add("world/homes", self.homes.len());
        inv.add("world/camps", self.camps.len());
        inv.add("world/fouling", self.fouling.len());
        inv.add("world/hearths", self.hearths.len());
        inv.add("world/breath", self.breath.len());
        inv.add("world/drank_stale", self.drank_stale.len());
        self.ground_cache.inventory(inv);
        self.fires.inventory(inv);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_counted_from_its_first_add_even_empty_and_summed() {
        let mut inv = Inventory::default();
        inv.add("mind/food", 0);
        inv.add("mind/food", 3);
        inv.add("mind/food", 2);
        assert_eq!(inv.lists().get("mind/food"), Some(&5));
        inv.add("world/remains", 0);
        assert_eq!(inv.lists().get("world/remains"), Some(&0));
    }

    #[test]
    fn food_lying_is_aged_by_journee_season_cycle_and_older() {
        assert_eq!(age_class(0, 64), "journee");
        assert_eq!(age_class(15, 64), "season");
        assert_eq!(age_class(16, 64), "cycle");
        assert_eq!(age_class(64, 64), "older");
    }
}
