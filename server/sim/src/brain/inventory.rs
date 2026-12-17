//! The minds' lists that can grow, counted (the vivarium's inventory,
//! [`crate::inventory`], 7 December 2026). A measure: read by no rule.
//!
//! Not counted, bounded by construction (`docs/10-vivarium-data.md`,
//! `inventory`, says why for each): a mind's confidence, reputed and
//! problems (one an activity or a kind), its day's places, lived places,
//! days, heard ways, habit, overruns, given-up goals, companions' facts,
//! told deeds, laid things, filled hollows and days eaten (each capped),
//! its stores' yields and energies and its seasons' kinds and spans (one a
//! kind of food), its learner's queues (one a problem; their episodes are
//! counted, as asked); the shared lists emptied at every turn (who fell
//! asleep, the goers, what was told tonight, the deaths learnt and the
//! widowed of the turn), the caches held least recently used out (the
//! shores) and the content's food table.

use super::{Brains, Mind};
use crate::inventory::Inventory;

impl Brains {
    /// The minds' lists that can grow, added to `inv`: the shared ones,
    /// the well's, and each mind's summed (a measure).
    pub fn inventory(&self, inv: &mut Inventory) {
        inv.add("brains/minds", self.minds.len());
        inv.add("brains/camp_waters", self.camp_waters.len());
        inv.add(
            "brains/camp_waters/places",
            self.camp_waters.values().map(|(_, w)| w.len()).sum(),
        );
        inv.add("brains/laid_food", self.laid_food.len());
        inv.add(
            "brains/laid_food/food",
            self.laid_food
                .values_unordered()
                .map(|l| l.food.len())
                .sum(),
        );
        inv.add("brains/bearers", self.bearers.chunks.len());
        inv.add(
            "brains/bearers/yearly",
            self.bearers
                .chunks
                .iter()
                .map(|(_, h)| h.yearly.len())
                .sum(),
        );
        inv.add(
            "brains/bearers/yearly/bytes",
            self.bearers
                .chunks
                .iter()
                // With each chunk's places of its plants among their kind,
                // which they are kept by (8 December 2026).
                .map(|(_, h)| {
                    h.of_kind.bytes()
                        + h.yearly.capacity() * size_of::<super::Yearly>()
                        + h.yearly
                            .iter()
                            .map(|y| size_of_val(&*y.grams) + size_of_val(&*y.taken))
                            .sum::<usize>()
                })
                .sum(),
        );
        inv.add("brains/pending", self.pending.len());
        inv.add("events/brains/news", self.news.len());
        inv.add("events/brains/nights", self.nights.len());
        inv.add(
            "brains/at_fire",
            self.at_fire
                .values()
                .map(std::collections::BTreeSet::len)
                .sum(),
        );
        inv.add("brains/groups", self.groups.len());
        inv.add("brains/accounts", self.accounts.len());
        inv.add("brains/carried", self.carried.values().map(Vec::len).sum());
        inv.add("brains/corpses", self.corpses.len());
        inv.add("brains/unmourned", self.unmourned.len());
        inv.add("brains/copied", self.copied.len());
        inv.add("brains/unwidowed", self.unwidowed.len());
        inv.add("brains/left_lying", self.left_lying.len());
        inv.add("brains/searching", self.searching.len());
        self.deaths.inventory(inv);
        self.reserves.inventory(inv);
        self.memory.inventory(inv);
        for mind in self.minds.values() {
            mind.inventory(inv);
        }
    }
}

impl Mind {
    /// Its lists that can grow, summed into `inv` (a measure).
    fn inventory(&self, inv: &mut Inventory) {
        inv.add("mind/water", self.water.len());
        inv.add("mind/water_found", self.water_found.len());
        inv.add("mind/food", self.food.len());
        inv.add("mind/whose/seen", self.whose.len());
        inv.add("mind/places", self.places.len());
        inv.add("mind/denials", self.denials.len());
        inv.add("mind/looks", self.looks.len());
        inv.add("mind/left_alone", self.left_alone.len());
        inv.add("mind/unseen", self.unseen.len());
        inv.add("mind/vouched", self.vouched.len());
        inv.add("mind/corner_plants", self.corner_plants.len());
        inv.add("mind/joined_left", self.joined_left.len());
        inv.add("mind/tried", self.tried.len());
        inv.add("mind/kin", self.kin.len());
        inv.add("mind/nurses", self.nurses.len());
        inv.add("mind/findings", self.findings.len());
        inv.add("mind/ranks/worth", self.ranks.worth.len());
        inv.add(
            "mind/dark_fear/suspects",
            self.dark_fear
                .as_ref()
                .map_or(0, |d| d.fears.iter().map(|f| f.suspects.len()).sum()),
        );
        inv.add("mind/arms/items", self.arms.items.len());
        inv.add("events/mind/detour_news", self.detour_news.len());
        inv.add("events/mind/seasons/noted", self.seasons.noted.len());
        inv.add("mind/counts/held", self.counts.held.len());
        inv.add("mind/counts/fallen", self.counts.fallen.len());
        inv.add("mind/counts/felt", self.counts.felt.len());
        inv.add("mind/dependence/by", self.dependence.by.len());
        inv.add("mind/dependence/gave", self.dependence.gave.len());
        let hands = &self.handwork;
        inv.add("mind/handwork/barred", hands.barred.len());
        inv.add("mind/handwork/laid", hands.laid.len());
        inv.add("mind/handwork/holding", hands.holding.len());
        inv.add("mind/handwork/practised", hands.practised.len());
        inv.add(
            "mind/handwork/practised/bytes",
            heap_bytes(&hands.practised),
        );
        inv.add("mind/handwork/served", hands.served.len());
        inv.add("mind/handwork/made_kinds", hands.made_kinds.len());
        inv.add("mind/handwork/novel", hands.novel.len());
        inv.add("mind/handwork/tried_heard", hands.tried_heard.len());
        inv.add(
            "mind/handwork/tried_heard/bytes",
            heap_bytes(&hands.tried_heard),
        );
        inv.add("mind/handwork/failed", hands.failed.len());
        inv.add("mind/handwork/results", hands.results.len());
        inv.add("mind/handwork/kept", hands.kept.len());
        inv.add("mind/handwork/seen", hands.seen.len());
        inv.add("mind/handwork/seen/bytes", heap_bytes(&hands.seen));
        inv.add("mind/handwork/trial_seen", hands.trial_seen.len());
        inv.add("mind/handwork/thread", hands.thread.len());
        inv.add("mind/handwork/eased", hands.eased.len());
        inv.add("mind/handwork/amiss", hands.amiss.len());
        inv.add("mind/handwork/heavy", hands.heavy.len());
        inv.add("mind/handwork/taking", hands.taking.len());
        inv.add("mind/handwork/along", hands.along.len());
        inv.add("mind/handwork/watched", hands.watched.len());
        inv.add("mind/handwork/watched/bytes", heap_bytes(&hands.watched));
        inv.add("events/mind/handwork/shown", hands.shown.len());
        inv.add("events/mind/handwork/kept_news", hands.kept_news.len());
        self.carte.inventory(inv);
        self.stores.inventory(inv);
        self.learner.inventory(inv);
        self.slot.inventory(inv);
        self.bed.inventory(inv);
    }
}

/// The bytes a list holds on the heap: its room, used or not.
fn heap_bytes<T>(list: &Vec<T>) -> usize {
    list.capacity() * size_of::<T>()
}
