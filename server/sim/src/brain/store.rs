//! The reserve learnt (O11 with K5 and K14, 3 December 2026; the study
//! `content/ai-reserve/review/vivarium/lot-5/etude-savoir-appris-2026-12-02.md`,
//! its PR 2, approved by the project lead; tonight: « transformer en
//! mémoire et en apprentissage, et plus en souffler »).
//!
//! - **The estimate** (P1 of the list of what is still whispered): a
//!   number learnt, never read in the law. A body believes how many
//!   journées each food keeps ([`Keep`]) and how much it eats in a usual
//!   journée ([`Stores::need_kj`]). The world keeps the true values.
//! - **Learnt by living**: a food it carried that rotted in its arms at N
//!   journées: believing more, it believes N less one; a food it ate still
//!   good at M journées: believing less, it believes M. Who eats all before
//!   it turns learns nothing (as the Hadza: Woodburn 1982). Its usual day's
//!   eating: the mean of its last journées' spending, what it ate and what
//!   its body lost besides (felt as thinner).
//! - **Told**: a keep it lived and changed since its last fire is told
//!   there; a listener who has not lived that food's keep takes it.
//! - **The start kit**: a founder remembers each food's keep and its day's
//!   eating, each off the truth by a factor drawn for it
//!   (`learning.starting_spread_permille`, as the lengths of #419).
//! - **The lean season known** (amended 3 December 2026): the longest
//!   stretch of hungry journées it lived (a journée it ate less than half
//!   its usual eating), or heard told at a fire longer than its own. A
//!   body that never went hungry knows none: the first lean season
//!   surprises it (a risk learnt, not known).
//! - **The reserve wanted**: what it will eat to hold through the lean
//!   season it knows, never more than the food keeps, by its own beliefs:
//!   for each journée of the lean season it knows (one, knowing none),
//!   what it eats at its camp in that journée's season (amended 21
//!   December 2026: before, its whole usual day's eating, most of it eaten
//!   in the trees; [`Stores::camp_kj`], learnt from its meals at camp,
//!   kept by season, the kit's share from the field), at most the journées the food it carries
//!   most of keeps (carrying nothing, the food it last ate). It replaces
//!   the written 30,000 kJ and the way `stock_kj` (D50) that trials
//!   doubled or halved, and (3 December 2026) the keep alone as the
//!   horizon, which piled up a cycle of nuts.
//!
//! - **What an hour gives** (N3, K1 and K2, 4 December 2026; the same
//!   study, its § 4.3): a body believes what an hour of gathering each
//!   crop gives, in kJ ([`Yield`]); every choice of gathering reads that
//!   belief, never the law (`per_hour_g`, the food's energy). Learnt by
//!   living: the grams it gathered of a crop over the time it gathered it,
//!   all its work on that crop summed, at its own pace (a child's slower
//!   hands, a tired body's). Told: an hour it lived and changed since its
//!   last fire is told there; a listener who has not lived that crop takes
//!   it. The start kit: a founder remembers each crop's hour off the
//!   truth by a factor drawn for it. A crop never gathered, heard of or
//!   remembered is worth nothing to it (K2: one does not know what one
//!   never saw done). Since lot 14 (K3 and K11) the hour is two beliefs:
//!   the grams an hour of the crop ([`Yield`]) and what a kilogram of its
//!   food feeds ([`Energy`]), learnt from its meals (what they gave it
//!   over their grams, the fullness felt), told and in the kit the same
//!   way. A food it never ate nor heard of feeds nothing in its
//!   reckoning.
//!
//! Lightness: a few bytes a food a body (a score of foods), four days of
//! meals; read at its thought, learnt at the events that tell it.

use super::{Brains, Mind, starting_permille};
use crate::content::Content;
use crate::time::{Calendar, Season};
use crate::{BodyId, Event, World};

/// How an estimate was come by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum How {
    /// The start kit: remembered from before the world began.
    Kit,
    /// Told at a fire.
    Told,
    /// Lived: rotted in its arms, or eaten still good.
    Lived,
}

/// What a body believes one food keeps (K5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keep {
    /// The food's material, its index in the content.
    pub material: u16,
    /// The journées it believes it keeps.
    pub days: u32,
    /// How it came by it.
    pub how: How,
    /// Changed by its living since its last fire: told there.
    fresh: bool,
}

/// What a body believes an hour of gathering one crop gives (N3, K1
/// and K11): grams, worth what it believes a kilogram of their food
/// feeds ([`Energy`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Yield {
    /// The crop, its index in the content.
    pub crop: u16,
    /// The crop's food, its material's index.
    pub material: u16,
    /// The grams it believes an hour gives.
    pub grams: u32,
    /// How it came by it.
    pub how: How,
    /// Changed by its living since its last fire: told there.
    fresh: bool,
    /// What it gathered of the crop and the ticks it took, summed.
    lived: (u64, u64),
}

/// What a body believes a kilogram of one food feeds (N3, K3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Energy {
    /// The food, its material's index.
    pub material: u16,
    /// The kilojoules it believes a kilogram gives.
    pub kj_per_kg: u32,
    /// How it came by it.
    pub how: How,
    /// Changed by its living since its last fire: told there.
    fresh: bool,
    /// What its meals of the food gave it, kJ, and their grams, summed.
    lived: (u64, u64),
}

/// The meals of the last journées kept for its usual day's eating.
const DAYS_EATEN: usize = 4;

/// A body's beliefs of what food keeps and what it eats (O11).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stores {
    keeps: Vec<Keep>,
    /// Its usual day's eating, kJ, and how it came by it.
    need: Option<(u64, How)>,
    /// What it eats at its camp in a usual journée of each season, kJ,
    /// and how it came by it (21 December 2026); a season it never lived
    /// nor remembers, none.
    camp: [Option<(u64, How)>; 4],
    /// What it ate today, kJ.
    eaten: u64,
    /// What it ate at its camp today, kJ.
    camp_eaten: u64,
    /// What it spent the last journées, the latest last.
    days: Vec<u64>,
    /// What it ate at its camp the last journées of each season, the
    /// latest last.
    camp_days: [Vec<u64>; 4],
    /// The reserve it wants now, kJ ([`refresh_store`]).
    wanted: u64,
    /// The food it last ate: what it reckons by carrying nothing.
    last_eaten: Option<u16>,
    /// How thin it felt at the last journée's close, kJ of fat lacking.
    thin: Option<u64>,
    /// The lean season it knows: the longest stretch of hungry journées
    /// lived or told, how, and whether lived since its last fire.
    lean: Option<Lean>,
    /// The hungry journées running now.
    hungry: u32,
    /// What it believes an hour of each crop gives (N3).
    yields: Vec<Yield>,
    /// What it believes a kilogram of each food feeds (N3, K3).
    energies: Vec<Energy>,
    /// The crop it gathers now and its food, by their indices, and the
    /// tick it began.
    working: Option<(u16, u16, u64)>,
}

/// The longest stretch of hungry journées a body knows (O11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Lean {
    days: u32,
    how: How,
    /// Lived longer since its last fire: told there.
    fresh: bool,
}

impl Stores {
    /// Its lists that can grow, summed into `inv` (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add("mind/stores/keeps", self.keeps.len());
    }

    /// Its belief of `material`'s keep.
    #[must_use]
    pub fn keep(&self, material: u16) -> Option<&Keep> {
        self.keeps.iter().find(|k| k.material == material)
    }

    /// Its beliefs of what each food keeps.
    #[must_use]
    pub fn keeps(&self) -> &[Keep] {
        &self.keeps
    }

    /// Its usual day's eating, kJ, as it believes it; none known, none.
    #[must_use]
    pub fn need_kj(&self) -> u64 {
        self.need.map_or(0, |n| n.0)
    }

    /// How it came by its usual day's eating.
    #[must_use]
    pub fn need_how(&self) -> Option<How> {
        self.need.map(|n| n.1)
    }

    /// What it eats at its camp in a usual journée of `season`, kJ, as it
    /// believes it (21 December 2026); a season it knows nothing of, none.
    #[must_use]
    pub fn camp_kj(&self, season: Season) -> u64 {
        self.camp[season as usize].map_or(0, |c| c.0)
    }

    /// The reserve it wants now, kJ.
    #[must_use]
    pub fn wanted(&self) -> u64 {
        self.wanted
    }

    /// What it believes an hour of the crop `crop` gives, kJ (N3): the
    /// grams it believes, worth what it believes their food feeds.
    #[must_use]
    pub fn yield_kj(&self, crop: usize) -> Option<u64> {
        self.yields
            .iter()
            .find(|y| usize::from(y.crop) == crop)
            .map(|y| self.kj_of(y.material, u64::from(y.grams)))
    }

    /// The grams it believes an hour of the crop `crop` gives (K11).
    #[must_use]
    pub fn grams_per_hour(&self, crop: usize) -> Option<u32> {
        self.yields
            .iter()
            .find(|y| usize::from(y.crop) == crop)
            .map(|y| y.grams)
    }

    /// What it believes a kilogram of `material` feeds, kJ (K3).
    #[must_use]
    pub fn kj_per_kg(&self, material: u16) -> Option<u64> {
        self.energies
            .iter()
            .find(|e| e.material == material)
            .map(|e| u64::from(e.kj_per_kg))
    }

    /// What it believes `grams` of `material` feed, kJ: nothing for a
    /// food it knows nothing of (K3).
    #[must_use]
    pub fn kj_of(&self, material: u16, grams: u64) -> u64 {
        self.kj_per_kg(material).unwrap_or(0) * grams / 1000
    }

    /// Its beliefs of what an hour of each crop gives.
    #[must_use]
    pub fn yields(&self) -> &[Yield] {
        &self.yields
    }

    /// Its beliefs of what a kilogram of each food feeds.
    #[must_use]
    pub fn energies(&self) -> &[Energy] {
        &self.energies
    }

    /// What `bears` gives an hour as it believes it, in kJ and grams:
    /// nothing for a crop it knows nothing of (N3, K2).
    pub(super) fn believed(&self, bears: super::Bears) -> super::Bears {
        super::Bears {
            kj: self.yield_kj(bears.crop).unwrap_or(0),
            per_hour_g: self.grams_per_hour(bears.crop).unwrap_or(0),
            ..bears
        }
    }

    fn set_yield(&mut self, (crop, material): (u16, u16), grams: u32, how: How) -> bool {
        if let Some(y) = self.yields.iter_mut().find(|y| y.crop == crop) {
            let changed = y.grams != grams || y.how != how;
            if changed {
                y.fresh = how == How::Lived;
            }
            (y.grams, y.how) = (grams, how);
            return changed;
        }
        self.yields.push(Yield {
            crop,
            material,
            grams,
            how,
            fresh: how == How::Lived,
            lived: (0, 0),
        });
        true
    }

    fn set_energy(&mut self, material: u16, kj_per_kg: u32, how: How) -> bool {
        if let Some(e) = self.energies.iter_mut().find(|e| e.material == material) {
            let changed = e.kj_per_kg != kj_per_kg || e.how != how;
            if changed {
                e.fresh = how == How::Lived;
            }
            (e.kj_per_kg, e.how) = (kj_per_kg, how);
            return changed;
        }
        self.energies.push(Energy {
            material,
            kj_per_kg,
            how,
            fresh: how == How::Lived,
            lived: (0, 0),
        });
        true
    }

    /// It began to gather `crop`, whose food is `material`, at `tick`.
    pub(super) fn began_work(&mut self, (crop, material): (u16, u16), tick: u64) {
        self.working = Some((crop, material, tick));
    }

    /// It stopped gathering at `tick` with `grams`: the crop's grams an
    /// hour, all its work on it summed, at `per_hour` ticks an hour.
    /// Whether its belief changed.
    pub(super) fn stopped_work(&mut self, grams: u64, tick: u64, per_hour: u64) -> bool {
        let Some((crop, material, since)) = self.working.take() else {
            return false;
        };
        let ticks = tick.saturating_sub(since);
        if ticks == 0 {
            return false;
        }
        let lived = self
            .yields
            .iter()
            .find(|y| y.crop == crop)
            .map_or((0, 0), |y| y.lived);
        let (g, t) = (lived.0 + grams, lived.1 + ticks);
        let per = g.saturating_mul(per_hour) / t.max(1);
        let changed = self.set_yield(
            (crop, material),
            u32::try_from(per).unwrap_or(u32::MAX),
            How::Lived,
        );
        if let Some(y) = self.yields.iter_mut().find(|y| y.crop == crop) {
            y.lived = (g, t);
        }
        changed
    }

    /// It ate `grams` of `material` and felt them give `kj` (the meal's
    /// fullness, the satiety lived: K3). Whether its belief changed.
    pub(super) fn ate(&mut self, material: u16, grams: u64, kj: u64) -> bool {
        if grams == 0 {
            return false;
        }
        let lived = self
            .energies
            .iter()
            .find(|e| e.material == material)
            .map_or((0, 0), |e| e.lived);
        let (k, g) = (lived.0 + kj, lived.1 + grams);
        let per = k.saturating_mul(1000) / g.max(1);
        let changed = self.set_energy(material, u32::try_from(per).unwrap_or(u32::MAX), How::Lived);
        if let Some(e) = self.energies.iter_mut().find(|e| e.material == material) {
            e.lived = (k, g);
        }
        changed
    }

    /// What it heard told at a fire of a crop's grams an hour: one it has
    /// not lived it takes.
    fn heard_yield(&mut self, (crop, material): (u16, u16), grams: u32) -> bool {
        let takes = self
            .yields
            .iter()
            .find(|y| y.crop == crop)
            .is_none_or(|y| y.how != How::Lived && y.grams != grams);
        if takes {
            self.set_yield((crop, material), grams, How::Told);
        }
        takes
    }

    /// What it heard told at a fire of a food's kilogram: one it has not
    /// lived it takes.
    fn heard_energy(&mut self, material: u16, kj_per_kg: u32) -> bool {
        let takes = self
            .energies
            .iter()
            .find(|e| e.material == material)
            .is_none_or(|e| e.how != How::Lived && e.kj_per_kg != kj_per_kg);
        if takes {
            self.set_energy(material, kj_per_kg, How::Told);
        }
        takes
    }

    fn set(&mut self, material: u16, days: u32, how: How) {
        match self.keeps.iter_mut().find(|k| k.material == material) {
            Some(k) => {
                if k.days != days || k.how != how {
                    k.fresh = how == How::Lived;
                }
                (k.days, k.how) = (days, how);
            }
            None => self.keeps.push(Keep {
                material,
                days,
                how,
                fresh: how == How::Lived,
            }),
        }
    }

    /// A food it carried rotted at `days` journées old (K5): believing
    /// more, or none, it believes a journée less.
    pub(super) fn rotted(&mut self, material: u16, days: u32) -> bool {
        let believed = self.keep(material).map(|k| k.days);
        let now = days.saturating_sub(1).max(1);
        let learnt = believed.is_none_or(|b| b > now);
        if learnt {
            self.set(material, now, How::Lived);
        }
        learnt
    }

    /// A food it ate was still good at `days` journées old: believing
    /// less, it believes that.
    pub(super) fn ate_good(&mut self, material: u16, days: u32, kj: u64) -> bool {
        self.eaten += kj;
        self.last_eaten = Some(material);
        let believed = self.keep(material).map(|k| k.days);
        let learnt = days > 0 && believed.is_some_and(|b| b < days);
        if learnt {
            self.set(material, days, How::Lived);
        }
        learnt
    }

    /// What it ate since the last dawn, kJ.
    pub(super) fn eaten_today(&self) -> u64 {
        self.eaten
    }

    /// A meal of `kj` eaten at its camp (21 December 2026): what it eats
    /// at camp, learnt as its usual day's eating is.
    pub(super) fn ate_at_camp(&mut self, kj: u64) {
        self.camp_eaten += kj;
    }

    /// A journée of `season` closed: what it spent goes to its usual
    /// day's eating (K14), lived from its first whole journée: what it
    /// ate, and what its body lost besides, felt as thinner than the
    /// journée before (`thin`, kJ of fat lacking now), or less what it put
    /// on; what it ate at its camp to its eating at camp in that season
    /// (21 December 2026), the same way.
    pub(super) fn day_closed(&mut self, thin: Option<u64>, season: Season) {
        let eaten = std::mem::take(&mut self.eaten);
        let at_camp = std::mem::take(&mut self.camp_eaten);
        // A hungry journée: it ate less than half its usual eating. The
        // longest stretch of them lived is the lean season it knows.
        if let Some((need, _)) = self.need {
            if eaten.saturating_mul(2) < need {
                self.hungry += 1;
                if self.lean.is_none_or(|l| self.hungry > l.days) {
                    self.lean = Some(Lean {
                        days: self.hungry,
                        how: How::Lived,
                        fresh: true,
                    });
                }
            } else {
                self.hungry = 0;
            }
        }
        let spent = match (thin, self.thin) {
            (Some(now), Some(before)) => eaten.saturating_add(now).saturating_sub(before),
            _ => eaten,
        };
        self.thin = thin;
        self.days.push(spent);
        if self.days.len() > DAYS_EATEN {
            self.days.remove(0);
        }
        // A founder keeps its start kit's until it has lived as many
        // journées as it counts.
        if self.need.is_none() || self.days.len() >= DAYS_EATEN {
            let n = u64::try_from(self.days.len()).unwrap_or(1).max(1);
            self.need = Some((self.days.iter().sum::<u64>() / n, How::Lived));
        }
        // Its eating at camp in that season, the same way, kept with the
        // season it was lived in.
        let s = season as usize;
        let days = &mut self.camp_days[s];
        days.push(at_camp);
        if days.len() > DAYS_EATEN {
            days.remove(0);
        }
        if self.camp[s].is_none() || days.len() >= DAYS_EATEN {
            let n = u64::try_from(days.len()).unwrap_or(1).max(1);
            self.camp[s] = Some((days.iter().sum::<u64>() / n, How::Lived));
        }
    }

    /// What it believes it will eat at its camp each of the `horizon`
    /// journées from `today` (counted from the world's first) its store is
    /// for, in a cycle of `per_cycle` (21 December 2026, D58): each
    /// journée what it eats at its camp in the season that journée falls
    /// in, as it believes it. Indexed from `today`.
    pub(super) fn eating_ahead(&self, cal: &Calendar, today: u64, horizon: u32) -> Vec<u64> {
        let per_cycle = u64::from(cal.days_per_cycle().max(1));
        (0..u64::from(horizon))
            .map(|d| self.camp_kj(cal.season_of((today + d) % per_cycle)))
            .collect()
    }

    /// A body believing `material` keeps `days` journées, lived (tests).
    #[cfg(test)]
    pub(super) fn believing(&mut self, material: u16, days: u32) {
        self.set(material, days, How::Lived);
    }

    /// A store wanting `kj` (tests): a day's eating of `kj`, no keep
    /// known, so one journée's.
    #[cfg(test)]
    pub(super) fn wanting(kj: u64) -> Self {
        Stores {
            need: Some((kj, How::Kit)),
            camp: [Some((kj, How::Kit)); 4],
            wanted: kj,
            ..Stores::default()
        }
    }

    /// The same store knowing every food crop's hour as the law gives it
    /// (tests, N3).
    #[cfg(test)]
    pub(super) fn knowing(mut self, rules: &Content) -> Self {
        for (i, crop) in rules.crops.iter().enumerate() {
            if let Some(material) = crop_food(rules, i) {
                self.set_yield(
                    (u16::try_from(i).unwrap(), material),
                    crop.per_hour_g,
                    How::Kit,
                );
            }
        }
        for (i, m) in rules.materials.iter().enumerate() {
            if let Some(food) = m.food {
                self.set_energy(u16::try_from(i).unwrap(), food.energy_kj_per_kg, How::Kit);
            }
        }
        self
    }

    /// The journées of the lean season it knows, lived or told (O11).
    #[must_use]
    pub fn lean_days(&self) -> Option<u32> {
        self.lean.map(|l| l.days)
    }

    /// A lean season of `days` told at a fire: longer than the one it
    /// knows, it takes it.
    pub(super) fn heard_lean(&mut self, days: u32) -> bool {
        let takes = self.lean.is_none_or(|l| days > l.days);
        if takes {
            self.lean = Some(Lean {
                days,
                how: How::Told,
                fresh: false,
            });
        }
        takes
    }

    /// What it heard told at a fire: a keep it has not lived it takes.
    fn heard(&mut self, keep: Keep) -> bool {
        let takes = self
            .keep(keep.material)
            .is_none_or(|k| k.how != How::Lived && k.days != keep.days);
        if takes {
            self.set(keep.material, keep.days, How::Told);
        }
        takes
    }

    /// The start kit of a founder (O11): each food's keep and its day's
    /// eating, off the truth by a factor drawn for it.
    pub(super) fn kit(world: &World, rules: &Content, seed: u64, id: BodyId) -> Self {
        let per_cycle = world.calendar().days_per_cycle();
        let mut stores = Stores::default();
        for (i, m) in rules.materials.iter().enumerate() {
            let (Some(food), Ok(material)) = (m.food, u16::try_from(i)) else {
                continue;
            };
            let truth = u64::from(food.days_kept(per_cycle));
            let what = KIT_KEEPS + u64::from(material);
            let days = truth * starting_permille(rules, seed, id, what) / 1000;
            stores.keeps.push(Keep {
                material,
                days: u32::try_from(days.max(1)).unwrap_or(u32::MAX),
                how: How::Kit,
                fresh: false,
            });
            // What a kilogram of it feeds (N3, K3).
            let truth = u64::from(food.energy_kj_per_kg);
            let kj =
                truth * starting_permille(rules, seed, id, KIT_ENERGY + u64::from(material)) / 1000;
            stores.set_energy(material, u32::try_from(kj).unwrap_or(u32::MAX), How::Kit);
        }
        // The grams an hour of each crop gives (N3, K11): its food crops
        // only.
        for (i, crop) in rules.crops.iter().enumerate() {
            let (Ok(c), Some(material)) = (u16::try_from(i), crop_food(rules, i)) else {
                continue;
            };
            let truth = u64::from(crop.per_hour_g);
            let grams =
                truth * starting_permille(rules, seed, id, KIT_YIELDS + u64::from(c)) / 1000;
            stores.set_yield(
                (c, material),
                u32::try_from(grams).unwrap_or(u32::MAX),
                How::Kit,
            );
        }
        if let Some(body) = world.body(id) {
            let truth = super::need_kj_per_day(rules, body);
            let need = truth * starting_permille(rules, seed, id, KIT_NEED) / 1000;
            stores.need = Some((need, How::Kit));
            // What it eats at its camp in each season (21 December 2026):
            // the share of a journée's eating eaten in camp, from the
            // field, the same in every season (réglé: no seasonal figure
            // found), with the counts of its usual eating.
            stores.camp = [Some((need * KIT_CAMP_PERMILLE / 1000, How::Kit)); 4];
        }
        stores
    }
}

/// The draws of the start kit apart from those of the lengths
/// ([`starting_permille`]: `what` 0 and 1 the light and the night, 2 and
/// up the kinds' seasons).
const KIT_NEED: u64 = 1 << 20;
/// The share of a journée's eating a founder remembers eating at its
/// camp, per mille (21 December 2026): among the Hadza about a third of
/// what is eaten is eaten while foraging, the rest in camp (Marlowe 2010,
/// « The Hadza: Hunter-Gatherers of Tanzania », University of California
/// Press; Marlowe 2009, Evolutionary Psychology 7 (4), about 30 %). In the
/// berry season much less is eaten in camp (the same book), with no
/// figure: the kit holds the same share in every season (réglé).
const KIT_CAMP_PERMILLE: u64 = 667;
/// See [`KIT_NEED`]: a food's keep, by its material.
const KIT_KEEPS: u64 = (1 << 20) + 1;
/// See [`KIT_NEED`]: a crop's hour, by its index (N3).
const KIT_YIELDS: u64 = 1 << 21;
/// See [`KIT_NEED`]: a food's kilogram, by its index (N3, K3).
const KIT_ENERGY: u64 = (1 << 21) + (1 << 20);

/// What a kilogram of `material` feeds by the law, kJ (a measure).
fn law_kj_per_kg(rules: &Content, material: u16) -> u64 {
    rules
        .materials
        .get(usize::from(material))
        .and_then(|m| m.food)
        .map_or(0, |f| u64::from(f.energy_kj_per_kg))
}

/// The food the crop `crop` gives, its material's index; `None` for a
/// crop not food.
pub(super) fn crop_food(rules: &Content, crop: usize) -> Option<u16> {
    let gives = &rules.crops.get(crop)?.gives;
    let i = rules.materials.iter().position(|m| &m.id == gives)?;
    rules.materials[i].food?;
    u16::try_from(i).ok()
}

impl Brains {
    /// What the events of the tick teach of food's keep and of a day's
    /// eating (O11): a food rotted in its arms, a meal still good, a
    /// journée closed.
    /// A gathering begun or stopped: the crop's grams an hour learnt from
    /// its own grams over its own time (N3, K1 and K11). A crop not food
    /// teaches nothing.
    fn stores_work(&mut self, event: &Event, world: &World, rules: &Content) {
        let now = world.tick().0;
        match event {
            Event::WorkStarted { body, .. } => {
                let crop = world
                    .body(*body)
                    .and_then(|b| b.work())
                    .and_then(|w| w.crop);
                let food = crop.and_then(|c| Some((u16::try_from(c).ok()?, crop_food(rules, c)?)));
                if let (Some(mind), Some(food)) = (self.minds.get_mut(body), food) {
                    mind.stores.began_work(food, now);
                }
            }
            Event::WorkStopped { body, grams, .. } => {
                let Some(mind) = self.minds.get_mut(body) else {
                    return;
                };
                let per_hour = (world.calendar().ticks_per_day() / 24).max(1);
                if mind.stores.stopped_work(u64::from(*grams), now, per_hour) {
                    self.stores_learnt.yields_lived += 1;
                }
            }
            _ => {}
        }
    }

    pub(super) fn stores_events(&mut self, events: &[Event], world: &World, rules: &Content) {
        let per_day = world.calendar().ticks_per_day().max(1);
        let per_cycle = world.calendar().days_per_cycle();
        let now = world.tick().0;
        let index = |name: &str| {
            rules
                .materials
                .iter()
                .position(|m| m.id == name)
                .and_then(|i| u16::try_from(i).ok())
        };
        for event in events {
            match event {
                Event::Spoiled {
                    holder: Some(body),
                    material,
                    ..
                } => {
                    // It gathered or took what it carries and saw it rot:
                    // at the food's keep (it remembers when it got it; a
                    // heap taken from the reserve read the same way, a
                    // simplification).
                    let (Some(mind), Some(m)) = (self.minds.get_mut(body), index(material)) else {
                        continue;
                    };
                    let Some(food) = rules.material(material).and_then(|m| m.food) else {
                        continue;
                    };
                    if mind.stores.rotted(m, food.days_kept(per_cycle)) {
                        self.stores_learnt.rotted += 1;
                    }
                }
                Event::BodyAte {
                    body,
                    item,
                    material,
                    energy_kj,
                    grams,
                } => {
                    let (Some(m), Some(mind)) = (index(material), self.minds.get_mut(body)) else {
                        continue;
                    };
                    // A meal at its camp (21 December 2026).
                    if world
                        .body(*body)
                        .is_some_and(|b| super::pooling::in_camp(rules, &self.ties, mind, b.pos()))
                    {
                        mind.stores.ate_at_camp(u64::from(*energy_kj));
                    }
                    // What a kilogram of it feeds, felt (K3).
                    if mind.stores.ate(m, u64::from(*grams), u64::from(*energy_kj)) {
                        self.stores_learnt.energies_lived += 1;
                    }
                    let days = world
                        .item(*item)
                        .map_or(0, |i| now.saturating_sub(i.made().0) / per_day);
                    if mind.stores.ate_good(
                        m,
                        u32::try_from(days).unwrap_or(u32::MAX),
                        u64::from(*energy_kj),
                    ) {
                        self.stores_learnt.ate_good += 1;
                    }
                }
                Event::WorkStarted { .. } | Event::WorkStopped { .. } => {
                    self.stores_work(event, world, rules);
                }
                Event::DayStarted { day } => {
                    let per_day = world.calendar().ticks_per_day();
                    // The season of the journée closed (days count from 1).
                    let closed = world
                        .calendar()
                        .season_of(day.saturating_sub(2) % u64::from(per_cycle.max(1)));
                    for (id, mind) in &mut self.minds {
                        let body = world.body(*id);
                        let thin = body.map(|b| b.condition().deficit_j / 1000);
                        // What its effort cost, felt by the hunger that
                        // follows (K13), before its eating is closed.
                        if let Some(b) = body {
                            let e = &mut mind.effort;
                            let laws = super::effort::laws_kj(
                                rules,
                                b,
                                e.tiles,
                                (e.gather_ticks, per_day),
                            );
                            if e.day_closed(mind.stores.eaten_today(), thin, laws) {
                                self.effort_learnt += 1;
                            }
                        }
                        mind.stores.day_closed(thin, closed);
                    }
                }
                _ => {}
            }
        }
    }

    /// The keeps lived and changed since their last fire, told at this
    /// one (O11): each present who has not lived that food's keep takes
    /// it.
    pub(super) fn stores_told(&mut self, present: &[BodyId]) {
        let mut told: Vec<(BodyId, Keep)> = Vec::new();
        let mut leans: Vec<(BodyId, u32)> = Vec::new();
        self.numbers_told(present);
        for id in present {
            if let Some(mind) = self.minds.get_mut(id) {
                for k in &mut mind.stores.keeps {
                    if k.fresh {
                        k.fresh = false;
                        told.push((*id, *k));
                    }
                }
                // The lean season it lived longer since its last fire,
                // told there (amended 3 December 2026).
                if let Some(l) = &mut mind.stores.lean
                    && l.fresh
                {
                    l.fresh = false;
                    leans.push((*id, l.days));
                }
            }
        }
        for (teller, days) in leans {
            for id in present.iter().filter(|&&p| self.ears.hears(p, teller)) {
                if let Some(mind) = self.minds.get_mut(id)
                    && mind.stores.heard_lean(days)
                {
                    self.stores_learnt.lean_told += 1;
                }
            }
        }
        for (teller, keep) in told {
            for id in present.iter().filter(|&&p| self.ears.hears(p, teller)) {
                if let Some(mind) = self.minds.get_mut(id)
                    && mind.stores.heard(keep)
                {
                    self.stores_learnt.told += 1;
                }
            }
        }
    }
}

impl Brains {
    /// The crops' hours and the foods' kilograms lived and changed since
    /// their last fire, told at this one (N3): each present who has not
    /// lived it takes it.
    fn numbers_told(&mut self, present: &[BodyId]) {
        let mut hours: Vec<(BodyId, (u16, u16), u32)> = Vec::new();
        let mut kilos: Vec<(BodyId, u16, u32)> = Vec::new();
        for id in present {
            if let Some(mind) = self.minds.get_mut(id) {
                for y in mind.stores.yields.iter_mut().filter(|y| y.fresh) {
                    y.fresh = false;
                    hours.push((*id, (y.crop, y.material), y.grams));
                }
                for e in mind.stores.energies.iter_mut().filter(|e| e.fresh) {
                    e.fresh = false;
                    kilos.push((*id, e.material, e.kj_per_kg));
                }
            }
        }
        for (teller, crop, grams) in hours {
            for id in present.iter().filter(|&&p| self.ears.hears(p, teller)) {
                if let Some(mind) = self.minds.get_mut(id)
                    && mind.stores.heard_yield(crop, grams)
                {
                    self.stores_learnt.yields_told += 1;
                }
            }
        }
        for (teller, material, kj) in kilos {
            for id in present.iter().filter(|&&p| self.ears.hears(p, teller)) {
                if let Some(mind) = self.minds.get_mut(id)
                    && mind.stores.heard_energy(material, kj)
                {
                    self.stores_learnt.energies_told += 1;
                }
            }
        }
    }
}

/// What the bodies learnt of food's keep in a run, counted (O11).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StoresLearnt {
    /// A keep believed shorter: the food rotted in its arms sooner.
    pub rotted: u64,
    /// A keep believed longer: a food eaten still good later.
    pub ate_good: u64,
    /// A keep taken from a tale at a fire.
    pub told: u64,
    /// A lean season taken from a tale at a fire, longer than the one it
    /// knew (amended 3 December 2026).
    pub lean_told: u64,
    /// A crop's hour changed by its own gathering (N3).
    pub yields_lived: u64,
    /// A crop's hour taken from a tale at a fire (N3).
    pub yields_told: u64,
    /// A food's kilogram changed by its own meal (N3, K3).
    pub energies_lived: u64,
    /// A food's kilogram taken from a tale at a fire (N3, K3).
    pub energies_told: u64,
}

/// The beliefs of the living of food's keep and of a journée's eating at
/// a moment (O11): the vivarium's measure.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoresMeasure {
    /// Living minds read.
    pub minds: u32,
    /// The keeps they believe, by how: the start kit, told, lived.
    pub keeps: [u32; 3],
    /// How far a keep believed is from the truth, per mille, the mean.
    pub keep_error_permille: u64,
    /// Their journée's eating, by how: the start kit, lived.
    pub need: [u32; 2],
    /// How far their journée's eating believed is from their need, per
    /// mille, the mean.
    pub need_error_permille: u64,
    /// The reserve each wants, kJ, sorted.
    pub wanted: Vec<u64>,
    /// The lean seasons they know, by how: lived, told; and none known.
    pub lean: [u32; 3],
    /// The journées of the lean season known, the mean of who knows one.
    pub lean_days_mean: u64,
    /// The crops' hours they believe, by how: the start kit, told, lived
    /// (N3).
    pub yields: [u32; 3],
    /// How far a crop's hour believed is from the law's, per mille, the
    /// mean (a lived one at the body's own pace).
    pub yield_error_permille: u64,
    /// The foods' kilograms they believe, by how: the start kit, told,
    /// lived (N3, K3).
    pub energies: [u32; 3],
    /// How far a food's kilogram believed is from the law's, per mille,
    /// the mean.
    pub energy_error_permille: u64,
    /// What was learnt in the run.
    pub learnt: StoresLearnt,
}

impl Brains {
    /// What the bodies learnt of food's keep in the run (O11).
    #[must_use]
    pub fn stores_learnt(&self) -> StoresLearnt {
        self.stores_learnt
    }

    /// The beliefs of the living of food's keep and of a journée's
    /// eating now, against the truth (O11).
    #[must_use]
    pub fn stores_measure(&self, world: &World, rules: &Content) -> StoresMeasure {
        let per_cycle = world.calendar().days_per_cycle();
        let mut m = StoresMeasure {
            learnt: self.stores_learnt,
            ..StoresMeasure::default()
        };
        let (mut keep_err, mut keeps) = (0u64, 0u64);
        let (mut yield_err, mut yields) = (0u64, 0u64);
        let (mut energy_err, mut energies) = (0u64, 0u64);
        let (mut need_err, mut needs) = (0u64, 0u64);
        let mut lean_days = 0u64;
        for body in world.bodies() {
            if body.condition().vitality.points() == 0 {
                continue;
            }
            let Some(mind) = self.minds.get(&body.id()) else {
                continue;
            };
            m.minds += 1;
            m.wanted.push(mind.stores.wanted);
            match mind.stores.lean {
                Some(l) => {
                    m.lean[usize::from(l.how != How::Lived)] += 1;
                    lean_days += u64::from(l.days);
                }
                None => m.lean[2] += 1,
            }
            for k in &mind.stores.keeps {
                m.keeps[k.how as usize] += 1;
                if let Some(food) = rules
                    .materials
                    .get(usize::from(k.material))
                    .and_then(|x| x.food)
                {
                    let truth = u64::from(food.days_kept(per_cycle)).max(1);
                    keep_err += u64::from(k.days).abs_diff(truth) * 1000 / truth;
                    keeps += 1;
                }
            }
            for y in &mind.stores.yields {
                m.yields[y.how as usize] += 1;
                let crop = &rules.crops[usize::from(y.crop)];
                let truth =
                    (u64::from(crop.per_hour_g) * law_kj_per_kg(rules, y.material) / 1000).max(1);
                let kj = mind.stores.kj_of(y.material, u64::from(y.grams));
                yield_err += kj.abs_diff(truth) * 1000 / truth;
                yields += 1;
            }
            for e in &mind.stores.energies {
                m.energies[e.how as usize] += 1;
                let truth = law_kj_per_kg(rules, e.material).max(1);
                energy_err += u64::from(e.kj_per_kg).abs_diff(truth) * 1000 / truth;
                energies += 1;
            }
            if let Some((kj, how)) = mind.stores.need {
                m.need[usize::from(how == How::Lived)] += 1;
                let truth = super::need_kj_per_day(rules, body).max(1);
                need_err += kj.abs_diff(truth) * 1000 / truth;
                needs += 1;
            }
        }
        m.keep_error_permille = keep_err / keeps.max(1);
        m.yield_error_permille = yield_err / yields.max(1);
        m.energy_error_permille = energy_err / energies.max(1);
        m.need_error_permille = need_err / needs.max(1);
        m.lean_days_mean = lean_days / u64::from((m.lean[0] + m.lean[1]).max(1));
        m.wanted.sort_unstable();
        m
    }
}

/// The reserve `mind` wants now (O11): for each journée of the lean
/// season it knows (one, knowing none), what it eats at its camp in that
/// journée's season ([`Stores::eating_ahead`], 21 December 2026), at most the
/// journées it believes the food it carries most of keeps; carrying
/// nothing, the food it last ate (what it lives on); none known, a
/// journée's eating. Kept in its [`Stores`] for the rules that read it.
pub(super) fn refresh_store(world: &World, rules: &Content, id: BodyId, mind: &mut Mind) {
    let (_, _, horizon) = store_horizon(world, rules, id, mind);
    mind.stores.wanted = mind
        .stores
        .eating_ahead(world.calendar(), today_of(world), horizon)
        .iter()
        .sum();
}

/// The journée now, counted from the world's first: what
/// [`Stores::eating_ahead`] reads.
pub(super) fn today_of(world: &World) -> u64 {
    world.tick().0 / world.calendar().ticks_per_day().max(1)
}

/// The journées its store is for, by its own beliefs (O11): the lean
/// season it knows (one, knowing none), never more than the journées it
/// believes the food it carries most of keeps (carrying nothing, the food
/// it last ate; none known, one); with that food and its keep.
pub(super) fn store_horizon(
    world: &World,
    rules: &Content,
    id: BodyId,
    mind: &mut Mind,
) -> (Option<u16>, u32, u32) {
    // What it carries as its mind holds it, read again only when its arms
    // changed (gathering by patch, lot 1, 7 December 2026: before, each
    // item was found again and its material looked for by name, at each
    // plant of a corner).
    let most = world.body(id).and_then(|b| {
        super::read_arms(world, rules, b, mind);
        mind.arms
            .items
            .iter()
            .filter_map(|c| {
                let m = c.food?;
                // By what it believes it feeds (K3).
                Some((mind.stores.kj_of(m, u64::from(c.grams)), m))
            })
            .max()
    });
    let food = most.map(|(_, m)| m).or(mind.stores.last_eaten);
    let keeps = food
        .and_then(|m| mind.stores.keep(m))
        .map_or(1, |k| k.days.max(1));
    // Hold through the lean season it knows, never more than it keeps
    // (amended 3 December 2026).
    let lean = mind.stores.lean_days().unwrap_or(1).max(1);
    (food, keeps, lean.min(keeps))
}

#[cfg(test)]
mod tests {
    use super::{How, Keep, Stores};
    use crate::brain::Brains;
    use crate::content::Learning;
    use crate::content::{Content, Sex};
    use crate::map::{Map, Terrain};
    use crate::time::Season;
    use crate::{Calendar, Event, Intention, Pos, World};

    const CAMP: Pos = Pos::new(5, 5);

    /// A field, `n` founders of thirty at the camp, a calendar of a
    /// journée of 7,200 ticks.
    fn camp(n: usize) -> (World, Content, Brains, Vec<crate::BodyId>) {
        camp_in(n, Content::sample())
    }

    /// The same with `rules`.
    fn camp_in(n: usize, mut rules: Content) -> (World, Content, Brains, Vec<crate::BodyId>) {
        let map = Map::filled(64, 64, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let per_year = u64::from(world.calendar().days_per_age_year());
        rules.needs.learning = Some(Learning::placeholders());
        let ids: Vec<_> = (0..n)
            .map(|_| {
                let id = world.spawn_body(CAMP);
                world.set_birth(id, 30 * per_year, Sex::Female);
                id
            })
            .collect();
        let mut brains = Brains::new(7);
        for &id in &ids {
            brains.adopt_at(&world, &rules, id, CAMP);
        }
        (world, rules, brains, ids)
    }

    fn berries(rules: &Content) -> (u16, u32) {
        let i = rules
            .materials
            .iter()
            .position(|m| m.id == "berries")
            .unwrap();
        let keep = rules.materials[i]
            .food
            .unwrap()
            .days_kept(Calendar::new(1, 7200).unwrap().days_per_cycle());
        (u16::try_from(i).unwrap(), keep)
    }

    #[test]
    fn a_founder_remembers_each_foods_keep_off_the_truth_its_own_way_a_newborn_nothing() {
        let (mut world, rules, mut brains, ids) = camp(8);
        let (material, truth) = berries(&rules);
        let believed: Vec<u32> = ids
            .iter()
            .map(|id| {
                let k = *brains.mind(*id).unwrap().stores().keep(material).unwrap();
                assert_eq!(k.how, How::Kit);
                k.days
            })
            .collect();
        assert!(
            believed.iter().any(|&d| d != believed[0]),
            "each its own: {believed:?} (truth {truth})"
        );
        // Within the spread of the start (0.7 to 1.3 of the truth).
        for &d in &believed {
            assert!(
                d * 10 >= truth * 7 - 10 && d * 10 <= truth * 13,
                "{d} for {truth}"
            );
        }
        assert!(brains.mind(ids[0]).unwrap().stores().need_kj() > 0);
        let born = world.spawn_body(CAMP);
        brains.adopt_born(&world, &rules, born, ids[0]);
        let stores = brains.mind(born).unwrap().stores();
        assert!(stores.keeps().is_empty() && stores.need_how().is_none());
    }

    #[test]
    fn a_founder_believes_each_crops_grams_and_each_foods_kilogram_its_own_way_a_newborn_none() {
        // N3 (4 December 2026): a content bearing crops.
        let (mut world, rules, mut brains, ids) = camp_in(8, crate::crops::tests::content());
        let (c, material) = (0..rules.crops.len())
            .find_map(|c| Some((c, super::crop_food(&rules, c)?)))
            .unwrap();
        let grams = u64::from(rules.crops[c].per_hour_g);
        let kilo = super::law_kj_per_kg(&rules, material);
        let near = |got: u64, truth: u64| got * 10 >= truth * 7 - 10 && got * 10 <= truth * 13;
        let believed: Vec<(u64, u64)> = ids
            .iter()
            .map(|id| {
                let stores = brains.mind(*id).unwrap().stores();
                (
                    u64::from(stores.grams_per_hour(c).unwrap()),
                    stores.kj_per_kg(material).unwrap(),
                )
            })
            .collect();
        assert!(
            believed.iter().any(|b| b.0 != believed[0].0)
                && believed.iter().any(|b| b.1 != believed[0].1),
            "each its own: {believed:?} (truth {grams} g, {kilo} kJ)"
        );
        for &(g, k) in &believed {
            assert!(
                near(g, grams) && near(k, kilo),
                "{g} {k} for {grams} {kilo}"
            );
        }
        let born = world.spawn_body(CAMP);
        brains.adopt_born(&world, &rules, born, ids[0]);
        let stores = brains.mind(born).unwrap().stores();
        assert!(stores.yields().is_empty() && stores.energies().is_empty());
        // A crop it knows nothing of is worth nothing to it (K2), a food
        // it never ate feeds nothing in its reckoning (K3).
        let bears = crate::brain::Bears {
            crop: c,
            year: 0,
            kj: 2000,
            per_hour_g: 1000,
        };
        let seen = stores.believed(bears);
        assert_eq!((seen.kj, seen.per_hour_g), (0, 0));
        assert_eq!(stores.kj_of(material, 500), 0);
    }

    #[test]
    fn its_own_gathering_teaches_a_crops_grams_an_hour_summed_and_it_is_told_at_the_fire() {
        let (_world, _rules, mut brains, ids) = camp(3);
        let (gatherer, listener, liver) = (ids[0], ids[1], ids[2]);
        let food = (0, 1);
        for (id, grams, how) in [
            (gatherer, 2500, How::Kit),
            (listener, 2500, How::Kit),
            (liver, 400, How::Lived),
        ] {
            let stores = &mut brains.minds.get_mut(&id).unwrap().stores;
            stores.set_yield(food, grams, how);
            stores.set_energy(food.1, 2000, How::Kit);
        }
        brains.sit_among_ids(&[liver]);
        brains.stores_told(&[liver]);
        // 500 g in an hour of 300 ticks: 500 g, worth 1,000 kJ at the
        // 2,000 kJ a kilogram it believes.
        let stores = &mut brains.minds.get_mut(&gatherer).unwrap().stores;
        stores.began_work(food, 0);
        assert!(stores.stopped_work(500, 300, 300));
        assert_eq!(
            (stores.grams_per_hour(0), stores.yield_kj(0)),
            (Some(500), Some(1000))
        );
        // A poorer hour after: both summed, 600 g in two hours.
        stores.began_work(food, 1000);
        assert!(stores.stopped_work(100, 1300, 300));
        assert_eq!(
            (stores.grams_per_hour(0), stores.yield_kj(0)),
            (Some(300), Some(600))
        );
        // Stopped with nothing begun: nothing learnt.
        assert!(!stores.stopped_work(100, 1400, 300));
        brains.sit_among_ids(&ids);
        brains.stores_told(&ids);
        let heard = brains.mind(listener).unwrap().stores().yields()[0];
        assert_eq!((heard.grams, heard.how), (300, How::Told));
        let own = brains.mind(liver).unwrap().stores().yields()[0];
        assert_eq!((own.grams, own.how), (400, How::Lived));
        assert_eq!(brains.stores_learnt().yields_told, 1);
        brains.sit_among_ids(&ids);
        brains.stores_told(&ids);
        assert_eq!(brains.stores_learnt().yields_told, 1, "told once");
    }

    #[test]
    fn its_meals_teach_what_a_kilogram_of_a_food_feeds_and_it_is_told_at_the_fire() {
        // K3: the fullness of its meals, felt.
        let (_world, _rules, mut brains, ids) = camp(2);
        let (eater, listener) = (ids[0], ids[1]);
        let material = 1;
        brains
            .minds
            .get_mut(&listener)
            .unwrap()
            .stores
            .set_energy(material, 9000, How::Kit);
        let stores = &mut brains.minds.get_mut(&eater).unwrap().stores;
        assert!(stores.ate(material, 200, 300));
        assert_eq!(stores.kj_per_kg(material), Some(1500));
        // Its meals summed: 800 kJ in 400 g.
        assert!(stores.ate(material, 200, 500));
        assert_eq!(stores.kj_per_kg(material), Some(2000));
        assert_eq!(stores.kj_of(material, 250), 500);
        // Nothing eaten, nothing learnt.
        assert!(!stores.ate(material, 0, 100));
        brains.sit_among_ids(&ids);
        brains.stores_told(&ids);
        let heard = *brains
            .mind(listener)
            .unwrap()
            .stores()
            .energies()
            .iter()
            .find(|e| e.material == material)
            .unwrap();
        assert_eq!((heard.kj_per_kg, heard.how), (2000, How::Told));
        assert_eq!(brains.stores_learnt().energies_told, 1);
    }

    #[test]
    fn a_food_rotted_in_its_arms_teaches_a_shorter_keep_and_it_is_told_at_the_fire() {
        let (mut world, rules, mut brains, ids) = camp(3);
        let (material, truth) = berries(&rules);
        let (carrier, listener, liver) = (ids[0], ids[1], ids[2]);
        // The carrier believes berries keep far longer than they do; the
        // third lived its own keep of them.
        brains
            .minds
            .get_mut(&carrier)
            .unwrap()
            .stores
            .set(material, truth * 3, How::Kit);
        brains
            .minds
            .get_mut(&listener)
            .unwrap()
            .stores
            .set(material, truth * 3, How::Kit);
        brains
            .minds
            .get_mut(&liver)
            .unwrap()
            .stores
            .set(material, truth * 2, How::Lived);
        // Lived and told before: nothing new to tell tonight.
        brains.sit_among_ids(&[liver]);
        brains.stores_told(&[liver]);
        let item = world.spawn_item("berries", 300, CAMP);
        world.queue(Intention::PickUp {
            body: carrier,
            item,
        });
        let mut events = Vec::new();
        world.step(&rules, &mut events);
        assert!(world.body(carrier).unwrap().has(item), "{events:?}");
        // It carries them until they rot in its arms.
        let mut rotted = false;
        for _ in 0..(truth + 2) {
            // Fed and watered by the test: it only carries.
            for b in &mut world.bodies {
                b.condition.thirst = crate::Gauge::at(0);
                b.condition.hunger = crate::Gauge::at(0);
            }
            let mut events = Vec::new();
            world.advance(world.calendar().ticks_per_day(), &rules, &mut events);
            rotted |= events
                .iter()
                .any(|e| matches!(e, Event::Spoiled { holder: Some(h), .. } if *h == carrier));
            brains.stores_events(&events, &world, &rules);
        }
        assert!(
            rotted,
            "the berries rotted in its arms: carried {:?}, alive {}",
            world.body(carrier).map(|b| b.inventory().count()),
            world.body(carrier).is_some()
        );
        let k = *brains
            .mind(carrier)
            .unwrap()
            .stores()
            .keep(material)
            .unwrap();
        assert_eq!((k.days, k.how), ((truth - 1).max(1), How::Lived));
        assert_eq!(brains.stores_learnt().rotted, 1);
        // Told at the fire: the listener takes it, who lived its own does
        // not; told once.
        brains.sit_among_ids(&ids);
        brains.stores_told(&ids);
        let heard = *brains
            .mind(listener)
            .unwrap()
            .stores()
            .keep(material)
            .unwrap();
        assert_eq!((heard.days, heard.how), (k.days, How::Told));
        let own = *brains.mind(liver).unwrap().stores().keep(material).unwrap();
        assert_eq!((own.days, own.how), (truth * 2, How::Lived));
        brains.sit_among_ids(&ids);
        brains.stores_told(&ids);
        assert_eq!(brains.stores_learnt().told, 1);
    }

    #[test]
    fn a_food_eaten_still_good_teaches_a_longer_keep_and_meals_its_journees_eating() {
        let mut s = Stores {
            need: Some((8000, How::Kit)),
            ..Stores::default()
        };
        s.set(3, 2, How::Kit);
        assert!(!s.ate_good(3, 1, 500), "younger than believed: nothing");
        assert!(s.ate_good(3, 4, 500), "older and still good");
        assert_eq!(
            s.keep(3).copied(),
            Some(Keep {
                material: 3,
                days: 4,
                how: How::Lived,
                fresh: true
            })
        );
        // A founder keeps its kit's eating until it lived four journées.
        for _ in 0..3 {
            s.day_closed(None, Season::Spring);
            s.eaten = 6000;
        }
        assert_eq!((s.need_kj(), s.need_how()), (8000, Some(How::Kit)));
        s.day_closed(None, Season::Spring);
        assert_eq!(s.need_how(), Some(How::Lived));
        assert_eq!(s.need_kj(), (1000 + 3 * 6000) / 4);
        // Eating 2,000 and growing 6,000 thinner, it spent 8,000.
        let mut s = Stores::default();
        s.day_closed(Some(10_000), Season::Spring);
        s.eaten = 2000;
        s.day_closed(Some(16_000), Season::Spring);
        assert_eq!(s.days, vec![0, 8000]);
    }

    #[test]
    fn the_reserve_wanted_holds_through_the_lean_season_known_never_past_the_keep() {
        let (mut world, rules, mut brains, ids) = camp(1);
        let id = ids[0];
        let (material, _) = berries(&rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        let camp = mind.stores.camp_kj(Season::Spring);
        super::refresh_store(&world, &rules, id, mind);
        assert_eq!(mind.stores.wanted(), camp, "carrying nothing: a journée");
        mind.stores.set(material, 5, How::Lived);
        let item = world.spawn_item("berries", 300, CAMP);
        world.queue(Intention::PickUp { body: id, item });
        world.step(&rules, &mut Vec::new());
        let mind = brains.minds.get_mut(&id).unwrap();
        super::refresh_store(&world, &rules, id, mind);
        assert_eq!(
            mind.stores.wanted(),
            camp,
            "no lean season known: a journée"
        );
        mind.stores.heard_lean(3);
        super::refresh_store(&world, &rules, id, mind);
        assert_eq!(mind.stores.wanted(), camp * 3, "the lean season known");
        mind.stores.heard_lean(9);
        super::refresh_store(&world, &rules, id, mind);
        assert_eq!(mind.stores.wanted(), camp * 5, "never past the keep");
    }

    #[test]
    fn hungry_journees_lived_teach_a_lean_season_told_at_the_fire() {
        let (_, _, mut brains, ids) = camp(2);
        let (liver, listener) = (ids[0], ids[1]);
        let s = &mut brains.minds.get_mut(&liver).unwrap().stores;
        s.need = Some((8000, How::Lived));
        for eaten in [1000, 3000, 2000, 9000, 500] {
            s.eaten = eaten;
            s.day_closed(None, Season::Spring);
        }
        // Three hungry journées running, then a meal: three known.
        assert_eq!(s.lean_days(), Some(3));
        assert_eq!(brains.mind(listener).unwrap().stores().lean_days(), None);
        brains.sit_among_ids(&[liver, listener]);
        brains.stores_told(&[liver, listener]);
        assert_eq!(brains.mind(listener).unwrap().stores().lean_days(), Some(3));
        assert_eq!(brains.stores_learnt().lean_told, 1);
        // Told once: nothing new at the next fire.
        brains.sit_among_ids(&[liver, listener]);
        brains.stores_told(&[liver, listener]);
        assert_eq!(brains.stores_learnt().lean_told, 1);
    }
}
