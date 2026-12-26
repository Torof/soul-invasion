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
//!   good at M journées: believing less, or nothing, it believes M (26
//!   December 2026: before, only one who believed something already, and
//!   only from a bite that left a rest, the thing eaten whole being gone
//!   when its age was read; the world now tells its age with the meal).
//!   Its usual day's eating: the mean of its last journées' spending, what
//!   it ate and what its body lost besides (felt as thinner).
//! - **Learnt by seeing** (26 December 2026, the model
//!   `content/ai-reserve/review/plan/cerveau/modele-prevoir-et-garder-2026-12-25.md`,
//!   step 2: a fact seen is a fact learnt): a food its look meets rotten
//!   where it lies, whoever laid it, at the age it shows (an evident
//!   state, D50), teaches the same as one rotted in its arms
//!   ([`How::Seen`]). Only by its eyes: who does not look there learns
//!   nothing.
//! - **Told** (amended 26 December 2026): at a fire each says the keeps
//!   it holds, whatever their origin (before: only a keep lived and
//!   changed since its last fire, once; a founder's, or one told, was
//!   never said again). A listener takes one by the law of testimony
//!   ([`takes_tale`]): what one lived or saw oneself is never replaced by
//!   what one is told; between two told things, the one whose teller
//!   witnessed it replaces the one that is hearsay; a head holding
//!   nothing takes what it is told. Held as told, with whether its teller
//!   witnessed it. A founder's keep is its own memory: said as witnessed,
//!   never replaced by a tale.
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
//!   its usual day's eating times the journées of the lean season it
//!   knows (one, knowing none), at most the journées the food it carries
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
    /// Seen: a thing its eyes met rotten where it lay.
    Seen,
}

impl How {
    /// Whether a thing held this way is its own: lived, seen, or
    /// remembered from before the world began, never a tale.
    fn witnessed(self) -> bool {
        self != How::Told
    }
}

/// The law of testimony, for anything held as one figure: whether a head
/// holding a thing `own` way (told: whether its teller lived or saw it;
/// none: holding nothing) takes a tale of it, whose teller lived or saw
/// it or not (`witnessed`). What one lived or saw oneself is never
/// replaced by what one is told; between two told things, the one whose
/// teller witnessed it replaces the one that is hearsay; a head holding
/// nothing takes what it is told.
fn takes_tale(own: Option<(How, bool)>, witnessed: bool) -> bool {
    match own {
        None => true,
        Some((How::Told, by_witness)) => witnessed && !by_witness,
        Some(_) => false,
    }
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
    /// Told: whether its teller lived or saw it (hearsay otherwise). Its
    /// own, always.
    pub witnessed: bool,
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
    /// What it ate today, kJ.
    eaten: u64,
    /// What it ate the last journées, the latest last.
    days: Vec<u64>,
    /// What tonight asks, kJ ([`refresh_store`]; weighing step 6).
    wanted: u64,
    /// The food it last ate: what it reckons by carrying nothing.
    last_eaten: Option<u16>,
    /// The keeps a food seen rotten taught it since the last journée's
    /// close: counted there ([`StoresLearnt::seen_rotten`]).
    seen_rotten: u64,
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

    /// What tonight asks, kJ.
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

    /// The grams it believes an hour gathering the food `material` gives,
    /// by its own living alone: of the crops of that food it gathered
    /// itself, the one it gathered longest. None when it never did.
    pub(super) fn lived_grams_per_hour(&self, material: u16) -> Option<u32> {
        self.yields
            .iter()
            .filter(|y| y.material == material && y.lived.1 > 0 && y.grams > 0)
            .max_by_key(|y| y.lived.1)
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

    fn set(&mut self, material: u16, days: u32, (how, witnessed): (How, bool)) {
        let keep = Keep {
            material,
            days,
            how,
            witnessed,
        };
        match self.keeps.iter_mut().find(|k| k.material == material) {
            Some(k) => *k = keep,
            None => self.keeps.push(keep),
        }
    }

    /// A food was rotten at `days` journées old (K5), in its arms
    /// ([`How::Lived`]) or where its eyes met it ([`How::Seen`]; a food's
    /// age is an evident state, D50): believing more, or none, it believes
    /// a journée less. A fact seen is a fact learnt.
    pub(super) fn rotted(&mut self, material: u16, days: u32, how: How) -> bool {
        let believed = self.keep(material).map(|k| k.days);
        let now = days.saturating_sub(1).max(1);
        let learnt = believed.is_none_or(|b| b > now);
        if learnt {
            self.set(material, now, (how, true));
        }
        learnt
    }

    /// Its eyes met a food rotten where it lay, `days` journées old
    /// ([`Stores::rotted`], seen), counted when it taught it.
    pub(super) fn saw_rotten(&mut self, material: u16, days: u32) {
        if self.rotted(material, days, How::Seen) {
            self.seen_rotten += 1;
        }
    }

    /// A food it ate was still good at `days` journées old: believing
    /// less, or none, it believes that.
    pub(super) fn ate_good(&mut self, material: u16, days: u32, kj: u64) -> bool {
        self.eaten += kj;
        self.last_eaten = Some(material);
        let believed = self.keep(material).map(|k| k.days);
        let learnt = days > 0 && believed.is_none_or(|b| b < days);
        if learnt {
            self.set(material, days, (How::Lived, true));
        }
        learnt
    }

    /// A journée closed: what it spent goes to its usual day's eating
    /// (K14), lived from its first whole journée: what it ate, and what
    /// its body lost besides, felt as thinner than the journée before
    /// (`thin`, kJ of fat lacking now), or less what it put on.
    /// What it ate since the last dawn, kJ.
    pub(super) fn eaten_today(&self) -> u64 {
        self.eaten
    }

    pub(super) fn day_closed(&mut self, thin: Option<u64>) -> Option<bool> {
        let eaten = std::mem::take(&mut self.eaten);
        let was = self.hungry > 0;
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
        // Its hungry journées beginning (`true`) or ending, if either.
        (was != (self.hungry > 0)).then_some(self.hungry > 0)
    }

    /// A body believing `material` keeps `days` journées, lived (tests).
    #[cfg(test)]
    pub(super) fn believing(&mut self, material: u16, days: u32) {
        self.set(material, days, (How::Lived, true));
    }

    /// A store wanting `kj` (tests): a day's eating of `kj`, no keep
    /// known, so one journée's.
    #[cfg(test)]
    pub(super) fn wanting(kj: u64) -> Self {
        Stores {
            need: Some((kj, How::Kit)),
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
    fn heard_lean(&mut self, days: u32) -> bool {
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

    /// What it heard told at a fire of a food's keep, by one who lived or
    /// saw it or not (`witnessed`): taken by the law of testimony
    /// ([`takes_tale`]), held as told.
    fn heard(&mut self, material: u16, days: u32, witnessed: bool) -> bool {
        let own = self.keep(material).map(|k| (k.how, k.witnessed));
        let takes = takes_tale(own, witnessed);
        if takes {
            self.set(material, days, (How::Told, witnessed));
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
                witnessed: true,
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
            stores.need = Some((
                truth * starting_permille(rules, seed, id, KIT_NEED) / 1000,
                How::Kit,
            ));
        }
        stores
    }
}

/// The draws of the start kit apart from those of the lengths
/// ([`starting_permille`]: `what` 0 and 1 the light and the night, 2 and
/// up the kinds' seasons).
const KIT_NEED: u64 = 1 << 20;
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
                    if mind.stores.rotted(m, food.days_kept(per_cycle), How::Lived) {
                        self.stores_learnt.rotted += 1;
                    }
                }
                Event::BodyAte {
                    body,
                    made,
                    material,
                    energy_kj,
                    grams,
                    ..
                } => {
                    let (Some(m), Some(mind)) = (index(material), self.minds.get_mut(body)) else {
                        continue;
                    };
                    // What a kilogram of it feeds, felt (K3).
                    if mind.stores.ate(m, u64::from(*grams), u64::from(*energy_kj)) {
                        self.stores_learnt.energies_lived += 1;
                    }
                    // Its age as it ate it, told by the world with the
                    // meal: eaten whole, the thing is gone when this reads.
                    let days = now.saturating_sub(made.0) / per_day;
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
                Event::DayStarted { .. } => {
                    let per_day = world.calendar().ticks_per_day();
                    // What each truly ate, for the measure of what those
                    // who feed it believed ([`super::eaten`]).
                    let eaten: std::collections::BTreeMap<BodyId, u64> = self
                        .minds
                        .iter()
                        .map(|(id, m)| (*id, m.stores.eaten_today()))
                        .collect();
                    for (id, mind) in &mut self.minds {
                        self.stores_learnt.seen_rotten +=
                            std::mem::take(&mut mind.stores.seen_rotten);
                        let body = world.body(*id);
                        super::eaten::day_closed(
                            (world, rules),
                            body,
                            mind,
                            &eaten,
                            &mut self.stores_learnt,
                        );
                        let thin = body.map(|b| b.condition().deficit_j / 1000);
                        // What its effort cost, felt by the hunger that
                        // follows (K13), before its eating is closed.
                        if let Some(b) = body {
                            let e = &mut mind.effort;
                            let laws = super::effort::laws_kj(
                                world,
                                rules,
                                b,
                                e.tiles,
                                (e.gather_ticks, per_day),
                            );
                            if e.day_closed(mind.stores.eaten_today(), thin, laws) {
                                self.effort_learnt += 1;
                            }
                        }
                        // Its hungry journées beginning or ending are
                        // noted (D76).
                        if let Some(begins) = mind.stores.day_closed(thin) {
                            mind.sequels.pending.push(super::noted::Noted::of(
                                super::noted::Source::Lean,
                                0,
                                begins,
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The keeps held, told at this fire whatever their origin (O11,
    /// amended 26 December 2026: what one knows is said): each present
    /// who hears takes one by the law of testimony ([`takes_tale`]); a
    /// tale that changes nothing writes nothing.
    pub(super) fn stores_told(&mut self, present: &[BodyId]) {
        let mut told: Vec<(BodyId, Keep)> = Vec::new();
        let mut leans: Vec<(BodyId, u32)> = Vec::new();
        self.numbers_told(present);
        for id in present {
            if let Some(mind) = self.minds.get_mut(id) {
                told.extend(mind.stores.keeps.iter().map(|k| (*id, *k)));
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
                    && mind
                        .stores
                        .heard(keep.material, keep.days, keep.how.witnessed())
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
    /// A keep believed shorter: a food its eyes met rotten where it lay.
    pub seen_rotten: u64,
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
    /// Journées of one its hand feeds a mind closed with that one seen
    /// (weighing step 6, the `eaten` module): the pages pooled.
    pub named_days: u64,
    /// What those minds believed those ones eat in a journée, kJ, summed.
    pub named_believed_kj: u64,
    /// What they saw them eat those journées, kJ, summed.
    pub named_seen_kj: u64,
    /// The share of those journées they had them in sight, thousandths
    /// of a journée, summed: what they saw eaten over it is the journée's
    /// eating as seen.
    pub named_sight_milli: u64,
    /// What those ones truly ate those journées, kJ, summed (the truth,
    /// for the measure only).
    pub named_eaten_kj: u64,
    /// Journées one was seen far worse than usual: fed what was believed
    /// of it and hungry still.
    pub named_rang: u64,
    /// Of those, the ones that left a least expected (a gap lived before).
    pub named_floors: u64,
}

/// The beliefs of the living of food's keep and of a journée's eating at
/// a moment (O11): the vivarium's measure.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoresMeasure {
    /// Living minds read.
    pub minds: u32,
    /// The keeps they believe, by how: the start kit, told, lived, seen.
    pub keeps: [u32; 4],
    /// Each keep believed against the truth, per mille of it, by how
    /// (the same order), sorted.
    pub keep_permille: [Vec<u32>; 4],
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
                    m.keep_permille[k.how as usize]
                        .push(u32::try_from(u64::from(k.days) * 1000 / truth).unwrap_or(u32::MAX));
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
        for held in &mut m.keep_permille {
            held.sort_unstable();
        }
        m
    }
}

/// What tonight asks of `mind` now, kept in its [`Stores`] for the rules
/// that read it (weighing step 6, 24 December 2026; the project lead:
/// « ce qu'ils mangent d'ici demain, d'après ce que je les ai vus
/// manger »): what will still be eaten before tomorrow's dawn by itself
/// and by those its hand feeds. For itself, its usual day's eating less
/// what it ate since dawn; for each one its hand gave to lately, what it
/// believes that one eats in a journée less what it saw it eat since
/// dawn ([`super::eaten::asked`]). Two subtractions over what it already
/// remembers: no hunger imagined, nobody passed in review. None while it
/// does not hold the act « carry home and lay » (the store found, 21
/// December 2026; [`super::carry`]).
///
/// A need, no longer a ceiling (the far moment's lot, 25 December 2026,
/// D76 amended): it is the nearest moment a gathering for later serves,
/// worth its whole share of a day of need; past it a gathering is worth
/// what its far moments give it ([`super::far`]), and ends where one
/// kilojoule more would relieve nothing (`shadow::want_kj`). Before, the
/// weighing counted nothing past it and a gathering ended on it (the
/// « tonight » cap).
///
/// Before (O11, D58): its usual day's eating times the journées of the
/// lean season it knew, at most what the food it carried most of keeps,
/// a multiplication of ours. Its beliefs of what keeps and of the lean
/// season stay, memories no rule reads for how much it gathers; nothing
/// here makes a winter's store (named: a way of doing kept by those who
/// lived a lean season, step 15 of the weighing's plan).
pub(super) fn refresh_store(world: &World, rules: &Content, id: BodyId, mind: &mut Mind) {
    if !super::carry::holds(rules, mind) {
        mind.stores.wanted = 0;
        return;
    }
    let Some(body) = world.body(id) else {
        return;
    };
    // What it carries as its mind holds it, read again only when its arms
    // changed (gathering by patch, lot 1, 7 December 2026); the rules
    // that follow read it.
    super::read_arms(world, rules, body, mind);
    let own = mind.stores.need_kj().saturating_sub(mind.stores.eaten);
    mind.stores.wanted = own + super::eaten::asked(world, rules, body, mind);
}

/// What `mind` wants to carry for tonight, as its gathering reads it
/// ([`refresh_store`] first): nothing without the act « carry home and
/// lay » (the store found, 21 December 2026); knowing nothing yet of what
/// it eats in a journée (no start kit, no journée lived), what its arms
/// hold; else what tonight asks.
pub(super) fn wanted_now(rules: &Content, mind: &Mind) -> u64 {
    if !super::carry::holds(rules, mind) {
        0
    } else if mind.stores.need_how().is_none() {
        u64::MAX
    } else {
        mind.stores.wanted()
    }
}

/// What `mind` wants in hand from its gathering now ([`refresh_store`]
/// first): what it will eat, its hunger felt in kilojoules, and its
/// reserve wanted on top ([`wanted_now`]). Its hunger sends it to gather
/// whether it wants a reserve or not (hunger without a reserve, 21
/// December 2026: before, going out to gather passed through the
/// reserve's want alone, and one without the act « carry home and lay »
/// had nothing that sent it out to eat).
pub(super) fn to_gather(rules: &Content, body: &crate::Body, mind: &Mind) -> u64 {
    let eat =
        u64::from(body.condition().hunger.points()) * u64::from(rules.needs.kj_per_hunger_point);
    eat.saturating_add(wanted_now(rules, mind))
}

#[cfg(test)]
mod tests {
    use super::{How, Keep, Stores};
    use crate::brain::Brains;
    use crate::content::Learning;
    use crate::content::{Content, Sex};
    use crate::map::{Map, Terrain};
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
            .set(material, truth * 3, (How::Kit, true));
        // The listener holds a hearsay of it (rewritten to the law of
        // testimony, 26 December 2026: before, one holding its kit took
        // any tale, and only a keep lived and changed was told, once).
        brains.minds.get_mut(&listener).unwrap().stores.set(
            material,
            truth * 3,
            (How::Told, false),
        );
        brains
            .minds
            .get_mut(&liver)
            .unwrap()
            .stores
            .set(material, truth * 2, (How::Lived, true));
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
                b.condition.press_at(0);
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
        // Told at the fire: who held a hearsay takes what the teller lived
        // (the first witness it hears; between two witnesses it keeps the
        // one it holds), who lived its own does not; heard again, the
        // same tale writes nothing.
        let order = [carrier, listener, liver];
        brains.sit_among_ids(&order);
        brains.stores_told(&order);
        let heard = *brains
            .mind(listener)
            .unwrap()
            .stores()
            .keep(material)
            .unwrap();
        assert_eq!(
            (heard.days, heard.how, heard.witnessed),
            (k.days, How::Told, true)
        );
        let own = *brains.mind(liver).unwrap().stores().keep(material).unwrap();
        assert_eq!((own.days, own.how), (truth * 2, How::Lived));
        brains.sit_among_ids(&order);
        brains.stores_told(&order);
        assert_eq!(brains.stores_learnt().told, 1);
    }

    #[test]
    fn the_law_of_testimony() {
        use super::takes_tale;
        // Holding nothing, it takes what it is told, witnessed or not.
        assert!(takes_tale(None, true) && takes_tale(None, false));
        // What it lived, saw or remembers is never replaced by a tale.
        for own in [How::Lived, How::Seen, How::Kit] {
            assert!(!takes_tale(Some((own, true)), true));
        }
        // Between two told: the witnessed replaces the hearsay, never
        // the other way, and two of the same standing change nothing.
        assert!(takes_tale(Some((How::Told, false)), true));
        assert!(!takes_tale(Some((How::Told, true)), false));
        assert!(!takes_tale(Some((How::Told, true)), true));
        assert!(!takes_tale(Some((How::Told, false)), false));
    }

    /// The lot's small world (26 December 2026, the keep duration lives):
    /// one who believes nothing of berries sees a heap rot where it lies
    /// and learns their keep; one who believes nothing eats a heap whole,
    /// a journée old, and learns they keep at least that; at the fire
    /// what each holds is said, whatever its origin, and a tale passes on
    /// as hearsay.
    #[test]
    fn a_keep_is_learnt_by_seeing_rot_and_by_eating_and_said_whatever_its_origin() {
        let (mut world, rules, mut brains, ids) = camp(4);
        let (material, truth) = berries(&rules);
        let (watcher, eater, child, far) = (ids[0], ids[1], ids[2], ids[3]);
        for id in [watcher, eater, child, far] {
            brains.minds.get_mut(&id).unwrap().stores = Stores::default();
        }
        let per_day = world.calendar().ticks_per_day();
        let fed = |world: &mut World| {
            for b in &mut world.bodies {
                b.condition.thirst = crate::Gauge::at(0);
                b.condition.hunger = crate::Gauge::at(0);
                b.condition.press_at(0);
            }
        };
        let mut events = Vec::new();
        // Mid-journée, a heap is laid by the camp; it lies there until
        // the world holds it rotten, not yet taken away.
        world.advance(per_day / 2, &rules, &mut events);
        let heap = world.spawn_item("berries", 300, Pos::new(7, 5));
        let mut meal = None;
        for day in 0..truth {
            if day + 1 == truth {
                // A journée before, a small heap is laid too.
                meal = Some(world.spawn_item("berries", 20, CAMP));
            }
            fed(&mut world);
            world.advance(per_day, &rules, &mut events);
        }
        let meal = meal.expect("berries keep a journée at least");
        assert!(world.is_spoiled(heap, &rules) && world.item(heap).is_some());
        // The watcher looks; the far one does not.
        brains.looks(&world, &rules, watcher);
        let seen = *brains
            .mind(watcher)
            .unwrap()
            .stores()
            .keep(material)
            .unwrap();
        assert_eq!(
            (seen.days, seen.how),
            ((truth - 1).max(1), How::Seen),
            "rotten at its age: it keeps a journée less"
        );
        assert!(brains.mind(far).unwrap().stores().keep(material).is_none());
        // The eater eats the heap a journée old, whole: gone from the
        // world, and still it learns they keep at least that.
        let b = world.bodies.iter_mut().find(|b| b.id() == eater).unwrap();
        b.condition.deficit_j = 60 * u64::from(rules.needs.kj_per_hunger_point) * 1000;
        b.condition.hunger = crate::Gauge::at(60);
        b.condition.press_at(60);
        world.queue(Intention::Eat {
            body: eater,
            item: meal,
        });
        events.clear();
        world.step(&rules, &mut events);
        assert!(world.item(meal).is_none(), "eaten whole: {events:?}");
        brains.stores_events(&events, &world, &rules);
        let ate = *brains.mind(eater).unwrap().stores().keep(material).unwrap();
        assert_eq!((ate.days, ate.how), (1, How::Lived));
        // At the fire each says what it holds: the child, holding
        // nothing, takes the first it hears, as told by a witness; who
        // saw or lived keeps its own.
        let fire = [watcher, eater, child];
        brains.sit_among_ids(&fire);
        brains.stores_told(&fire);
        let told = *brains.mind(child).unwrap().stores().keep(material).unwrap();
        assert_eq!(
            (told.days, told.how, told.witnessed),
            (seen.days, How::Told, true)
        );
        let kept = *brains.mind(eater).unwrap().stores().keep(material).unwrap();
        assert_eq!((kept.days, kept.how), (1, How::Lived));
        // At another fire the child says it again, itself told: the far
        // one holds it as hearsay.
        let other = [child, far];
        brains.sit_among_ids(&other);
        brains.stores_told(&other);
        let hearsay = *brains.mind(far).unwrap().stores().keep(material).unwrap();
        assert_eq!(
            (hearsay.days, hearsay.how, hearsay.witnessed),
            (seen.days, How::Told, false)
        );
    }

    #[test]
    fn a_food_eaten_still_good_teaches_a_longer_keep_and_meals_its_journees_eating() {
        let mut s = Stores {
            need: Some((8000, How::Kit)),
            ..Stores::default()
        };
        s.set(3, 2, (How::Kit, true));
        assert!(!s.ate_good(3, 1, 500), "younger than believed: nothing");
        assert!(
            !s.ate_good(5, 0, 0),
            "eaten the journée it was made: nothing"
        );
        assert!(s.ate_good(5, 2, 0), "believing nothing, it believes that");
        assert!(s.ate_good(3, 4, 500), "older and still good");
        assert_eq!(
            s.keep(3).copied(),
            Some(Keep {
                material: 3,
                days: 4,
                how: How::Lived,
                witnessed: true,
            })
        );
        // A founder keeps its kit's eating until it lived four journées.
        for _ in 0..3 {
            let _ = s.day_closed(None);
            s.eaten = 6000;
        }
        assert_eq!((s.need_kj(), s.need_how()), (8000, Some(How::Kit)));
        let _ = s.day_closed(None);
        assert_eq!(s.need_how(), Some(How::Lived));
        assert_eq!(s.need_kj(), (1000 + 3 * 6000) / 4);
        // Eating 2,000 and growing 6,000 thinner, it spent 8,000.
        let mut s = Stores::default();
        let _ = s.day_closed(Some(10_000));
        s.eaten = 2000;
        let _ = s.day_closed(Some(16_000));
        assert_eq!(s.days, vec![0, 8000]);
    }

    #[test]
    fn hungry_journees_lived_teach_a_lean_season_told_at_the_fire() {
        let (_, _, mut brains, ids) = camp(2);
        let (liver, listener) = (ids[0], ids[1]);
        let s = &mut brains.minds.get_mut(&liver).unwrap().stores;
        s.need = Some((8000, How::Lived));
        for eaten in [1000, 3000, 2000, 9000, 500] {
            s.eaten = eaten;
            let _ = s.day_closed(None);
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
