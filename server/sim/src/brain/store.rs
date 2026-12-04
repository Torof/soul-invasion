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
//!   never saw done). Named simplification: the grams lived are turned
//!   into kJ by the food's energy, the law's (K3, its next step).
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

/// What a body believes an hour of gathering one crop gives (N3, K1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Yield {
    /// The crop, its index in the content.
    pub crop: u16,
    /// The kilojoules it believes an hour gives.
    pub kj: u64,
    /// How it came by it.
    pub how: How,
    /// Changed by its living since its last fire: told there.
    fresh: bool,
    /// What it gathered of the crop and the ticks it took, summed.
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
    /// The crop it gathers now, by its index, and the tick it began.
    working: Option<(u16, u64)>,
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

    /// The reserve it wants now, kJ.
    #[must_use]
    pub fn wanted(&self) -> u64 {
        self.wanted
    }

    /// What it believes an hour of the crop `crop` gives, kJ (N3).
    #[must_use]
    pub fn yield_kj(&self, crop: usize) -> Option<u64> {
        self.yields
            .iter()
            .find(|y| usize::from(y.crop) == crop)
            .map(|y| y.kj)
    }

    /// Its beliefs of what an hour of each crop gives.
    #[must_use]
    pub fn yields(&self) -> &[Yield] {
        &self.yields
    }

    /// What `bears` gives an hour as it believes it: nothing for a crop
    /// it knows nothing of (N3, K2).
    pub(super) fn believed(&self, bears: super::Bears) -> super::Bears {
        super::Bears {
            kj: self.yield_kj(bears.crop).unwrap_or(0),
            ..bears
        }
    }

    fn set_yield(&mut self, crop: u16, kj: u64, how: How) -> bool {
        if let Some(y) = self.yields.iter_mut().find(|y| y.crop == crop) {
            let changed = y.kj != kj || y.how != how;
            if changed {
                y.fresh = how == How::Lived;
            }
            (y.kj, y.how) = (kj, how);
            return changed;
        }
        self.yields.push(Yield {
            crop,
            kj,
            how,
            fresh: how == How::Lived,
            lived: (0, 0),
        });
        true
    }

    /// It began to gather `crop` at `tick`.
    pub(super) fn began_work(&mut self, crop: u16, tick: u64) {
        self.working = Some((crop, tick));
    }

    /// It stopped gathering at `tick` with `grams`: the crop's hour, all
    /// its work on it summed, at `kj_per_kg` and `per_hour` ticks an
    /// hour. Whether its belief changed.
    pub(super) fn stopped_work(
        &mut self,
        grams: u64,
        tick: u64,
        (kj_per_kg, per_hour): (u64, u64),
    ) -> bool {
        let Some((crop, since)) = self.working.take() else {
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
        let kj = g.saturating_mul(kj_per_kg).saturating_mul(per_hour) / 1000 / t.max(1);
        let changed = self.set_yield(crop, kj, How::Lived);
        if let Some(y) = self.yields.iter_mut().find(|y| y.crop == crop) {
            y.lived = (g, t);
        }
        changed
    }

    /// What it heard told at a fire of a crop's hour: one it has not
    /// lived it takes.
    fn heard_yield(&mut self, crop: u16, kj: u64) -> bool {
        let takes = self
            .yields
            .iter()
            .find(|y| y.crop == crop)
            .is_none_or(|y| y.how != How::Lived && y.kj != kj);
        if takes {
            self.set_yield(crop, kj, How::Told);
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

    /// A journée closed: what it spent goes to its usual day's eating
    /// (K14), lived from its first whole journée: what it ate, and what
    /// its body lost besides, felt as thinner than the journée before
    /// (`thin`, kJ of fat lacking now), or less what it put on.
    /// What it ate since the last dawn, kJ.
    pub(super) fn eaten_today(&self) -> u64 {
        self.eaten
    }

    pub(super) fn day_closed(&mut self, thin: Option<u64>) {
        let eaten = std::mem::take(&mut self.eaten);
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
            wanted: kj,
            ..Stores::default()
        }
    }

    /// The same store knowing every food crop's hour as the law gives it
    /// (tests, N3).
    #[cfg(test)]
    pub(super) fn knowing(mut self, rules: &Content) -> Self {
        for (i, crop) in rules.crops.iter().enumerate() {
            if super::is_food(rules, &crop.gives) {
                let kj = super::kj_per_hour(rules, &crop.on, Some(&crop.gives));
                self.set_yield(u16::try_from(i).unwrap(), kj, How::Kit);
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
        }
        // What an hour of each crop gives (N3): its food crops only.
        for (i, crop) in rules.crops.iter().enumerate() {
            let Ok(c) = u16::try_from(i) else {
                continue;
            };
            if !super::is_food(rules, &crop.gives) {
                continue;
            }
            let truth = super::kj_per_hour(rules, &crop.on, Some(&crop.gives));
            let kj = truth * starting_permille(rules, seed, id, KIT_YIELDS + u64::from(c)) / 1000;
            stores.set_yield(c, kj, How::Kit);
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

impl Brains {
    /// What the events of the tick teach of food's keep and of a day's
    /// eating (O11): a food rotted in its arms, a meal still good, a
    /// journée closed.
    /// A gathering begun or stopped: the crop's hour learnt from its own
    /// grams over its own time (N3, K1). A crop not food teaches nothing.
    fn stores_work(&mut self, event: &Event, world: &World, rules: &Content) {
        let now = world.tick().0;
        match event {
            Event::WorkStarted { body, .. } => {
                let crop = world
                    .body(*body)
                    .and_then(|b| b.work())
                    .and_then(|w| w.crop)
                    .and_then(|c| u16::try_from(c).ok());
                if let (Some(mind), Some(crop)) = (self.minds.get_mut(body), crop) {
                    mind.stores.began_work(crop, now);
                }
            }
            Event::WorkStopped {
                body, gives, grams, ..
            } => {
                let Some(mind) = self.minds.get_mut(body) else {
                    return;
                };
                let kj_per_kg = rules
                    .material(gives)
                    .and_then(|m| m.food)
                    .map_or(0, |f| u64::from(f.energy_kj_per_kg));
                if kj_per_kg == 0 {
                    mind.stores.working = None;
                    return;
                }
                let per_hour = (world.calendar().ticks_per_day() / 24).max(1);
                if mind
                    .stores
                    .stopped_work(u64::from(*grams), now, (kj_per_kg, per_hour))
                {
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
                    ..
                } => {
                    let Some(m) = index(material) else {
                        continue;
                    };
                    let days = world
                        .item(*item)
                        .map_or(0, |i| now.saturating_sub(i.made().0) / per_day);
                    if let Some(mind) = self.minds.get_mut(body)
                        && mind.stores.ate_good(
                            m,
                            u32::try_from(days).unwrap_or(u32::MAX),
                            u64::from(*energy_kj),
                        )
                    {
                        self.stores_learnt.ate_good += 1;
                    }
                }
                Event::WorkStarted { .. } | Event::WorkStopped { .. } => {
                    self.stores_work(event, world, rules);
                }
                Event::DayStarted { .. } => {
                    let per_day = world.calendar().ticks_per_day();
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
                        mind.stores.day_closed(thin);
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
        let mut hours: Vec<(BodyId, u16, u64)> = Vec::new();
        for id in present {
            if let Some(mind) = self.minds.get_mut(id) {
                // The hours it lived and changed since its last fire (N3).
                for y in &mut mind.stores.yields {
                    if y.fresh {
                        y.fresh = false;
                        hours.push((*id, y.crop, y.kj));
                    }
                }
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
            for id in present.iter().filter(|&&p| p != teller) {
                if let Some(mind) = self.minds.get_mut(id)
                    && mind.stores.heard_lean(days)
                {
                    self.stores_learnt.lean_told += 1;
                }
            }
        }
        for (teller, crop, kj) in hours {
            for id in present.iter().filter(|&&p| p != teller) {
                if let Some(mind) = self.minds.get_mut(id)
                    && mind.stores.heard_yield(crop, kj)
                {
                    self.stores_learnt.yields_told += 1;
                }
            }
        }
        for (teller, keep) in told {
            for id in present.iter().filter(|&&p| p != teller) {
                if let Some(mind) = self.minds.get_mut(id)
                    && mind.stores.heard(keep)
                {
                    self.stores_learnt.told += 1;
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
                let truth = super::kj_per_hour(rules, &crop.on, Some(&crop.gives)).max(1);
                yield_err += y.kj.abs_diff(truth) * 1000 / truth;
                yields += 1;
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
        m.need_error_permille = need_err / needs.max(1);
        m.lean_days_mean = lean_days / u64::from((m.lean[0] + m.lean[1]).max(1));
        m.wanted.sort_unstable();
        m
    }
}

/// The reserve `mind` wants now (O11): its usual day's eating times the
/// journées of the lean season it knows (one, knowing none), at most the
/// journées it believes the food it carries most of keeps; carrying
/// nothing, the food it last ate (what it lives on); none known, a
/// journée's eating. Kept in its [`Stores`] for the rules that read it.
pub(super) fn refresh_store(world: &World, rules: &Content, id: BodyId, mind: &mut Mind) {
    let need = mind.stores.need_kj();
    let most = world.body(id).and_then(|b| {
        b.inventory()
            .filter_map(|item| world.item(item))
            .filter_map(|item| {
                let i = rules
                    .materials
                    .iter()
                    .position(|m| m.id == item.material())?;
                let food = rules.materials[i].food?;
                Some((food.energy_kj(item.mass_g()), u16::try_from(i).ok()?))
            })
            .max()
    });
    let keeps = most
        .map(|(_, m)| m)
        .or(mind.stores.last_eaten)
        .and_then(|m| mind.stores.keep(m))
        .map_or(1, |k| k.days.max(1));
    // Hold through the lean season it knows, never more than it keeps
    // (amended 3 December 2026).
    let lean = mind.stores.lean_days().unwrap_or(1).max(1);
    mind.stores.wanted = need * u64::from(lean.min(keeps));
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
    fn a_founder_believes_each_crops_hour_off_the_truth_its_own_way_a_newborn_knows_none() {
        // N3, K1 and K2 (4 December 2026): a content bearing crops.
        let (mut world, rules, mut brains, ids) = camp_in(8, crate::crops::tests::content());
        let (c, crop) = rules
            .crops
            .iter()
            .enumerate()
            .find(|(_, crop)| crate::brain::is_food(&rules, &crop.gives))
            .unwrap();
        let truth = crate::brain::kj_per_hour(&rules, &crop.on, Some(&crop.gives));
        let believed: Vec<u64> = ids
            .iter()
            .map(|id| brains.mind(*id).unwrap().stores().yield_kj(c).unwrap())
            .collect();
        assert!(
            believed.iter().any(|&kj| kj != believed[0]),
            "each its own: {believed:?} (truth {truth})"
        );
        for &kj in &believed {
            assert!(
                kj * 10 >= truth * 7 - 10 && kj * 10 <= truth * 13,
                "{kj} for {truth}"
            );
        }
        let born = world.spawn_body(CAMP);
        brains.adopt_born(&world, &rules, born, ids[0]);
        let stores = brains.mind(born).unwrap().stores();
        assert!(stores.yields().is_empty() && stores.yield_kj(c).is_none());
        // A crop it knows nothing of is worth nothing to it.
        let bears = crate::brain::Bears {
            crop: c,
            year: 0,
            kj: truth,
            per_hour_g: 0,
        };
        assert_eq!(stores.believed(bears).kj, 0);
    }

    #[test]
    fn its_own_gathering_teaches_a_crops_hour_summed_and_it_is_told_at_the_fire() {
        let (_world, _rules, mut brains, ids) = camp(3);
        let (gatherer, listener, liver) = (ids[0], ids[1], ids[2]);
        let crop = 0;
        for (id, kj, how) in [
            (gatherer, 5000, How::Kit),
            (listener, 5000, How::Kit),
            (liver, 2000, How::Lived),
        ] {
            brains
                .minds
                .get_mut(&id)
                .unwrap()
                .stores
                .set_yield(crop, kj, how);
        }
        brains.stores_told(&[liver]);
        // 500 g in an hour of 300 ticks, at 2,000 kJ a kilogram: 1,000 kJ.
        let stores = &mut brains.minds.get_mut(&gatherer).unwrap().stores;
        stores.began_work(crop, 0);
        assert!(stores.stopped_work(500, 300, (2000, 300)));
        assert_eq!(stores.yield_kj(0), Some(1000));
        // A poorer hour after: both summed, 600 g in two hours.
        stores.began_work(crop, 1000);
        assert!(stores.stopped_work(100, 1300, (2000, 300)));
        assert_eq!(stores.yield_kj(0), Some(600));
        // Stopped with nothing begun: nothing learnt.
        assert!(!stores.stopped_work(100, 1400, (2000, 300)));
        brains.stores_told(&ids);
        let heard = brains.mind(listener).unwrap().stores().yields()[0];
        assert_eq!((heard.kj, heard.how), (600, How::Told));
        let own = brains.mind(liver).unwrap().stores().yields()[0];
        assert_eq!((own.kj, own.how), (2000, How::Lived));
        assert_eq!(brains.stores_learnt().yields_told, 1);
        brains.stores_told(&ids);
        assert_eq!(brains.stores_learnt().yields_told, 1, "told once");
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
            s.day_closed(None);
            s.eaten = 6000;
        }
        assert_eq!((s.need_kj(), s.need_how()), (8000, Some(How::Kit)));
        s.day_closed(None);
        assert_eq!(s.need_how(), Some(How::Lived));
        assert_eq!(s.need_kj(), (1000 + 3 * 6000) / 4);
        // Eating 2,000 and growing 6,000 thinner, it spent 8,000.
        let mut s = Stores::default();
        s.day_closed(Some(10_000));
        s.eaten = 2000;
        s.day_closed(Some(16_000));
        assert_eq!(s.days, vec![0, 8000]);
    }

    #[test]
    fn the_reserve_wanted_holds_through_the_lean_season_known_never_past_the_keep() {
        let (mut world, rules, mut brains, ids) = camp(1);
        let id = ids[0];
        let (material, _) = berries(&rules);
        let need = brains.mind(id).unwrap().stores().need_kj();
        let mind = brains.minds.get_mut(&id).unwrap();
        super::refresh_store(&world, &rules, id, mind);
        assert_eq!(mind.stores.wanted(), need, "carrying nothing: a journée");
        mind.stores.set(material, 5, How::Lived);
        let item = world.spawn_item("berries", 300, CAMP);
        world.queue(Intention::PickUp { body: id, item });
        world.step(&rules, &mut Vec::new());
        let mind = brains.minds.get_mut(&id).unwrap();
        super::refresh_store(&world, &rules, id, mind);
        assert_eq!(
            mind.stores.wanted(),
            need,
            "no lean season known: a journée"
        );
        mind.stores.heard_lean(3);
        super::refresh_store(&world, &rules, id, mind);
        assert_eq!(mind.stores.wanted(), need * 3, "the lean season known");
        mind.stores.heard_lean(9);
        super::refresh_store(&world, &rules, id, mind);
        assert_eq!(mind.stores.wanted(), need * 5, "never past the keep");
    }

    #[test]
    fn hungry_journees_lived_teach_a_lean_season_told_at_the_fire() {
        let (_, _, mut brains, ids) = camp(2);
        let (liver, listener) = (ids[0], ids[1]);
        let s = &mut brains.minds.get_mut(&liver).unwrap().stores;
        s.need = Some((8000, How::Lived));
        for eaten in [1000, 3000, 2000, 9000, 500] {
            s.eaten = eaten;
            s.day_closed(None);
        }
        // Three hungry journées running, then a meal: three known.
        assert_eq!(s.lean_days(), Some(3));
        assert_eq!(brains.mind(listener).unwrap().stores().lean_days(), None);
        brains.stores_told(&[liver, listener]);
        assert_eq!(brains.mind(listener).unwrap().stores().lean_days(), Some(3));
        assert_eq!(brains.stores_learnt().lean_told, 1);
        // Told once: nothing new at the next fire.
        brains.stores_told(&[liver, listener]);
        assert_eq!(brains.stores_learnt().lean_told, 1);
    }
}
