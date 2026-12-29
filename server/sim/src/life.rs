//! Births, background deaths and kinship (lot 3 C, D49): a woman
//! conceives, carries and gives birth; bodies die of illness and of old
//! age besides want; a body takes a spouse. Every number is the content's
//! (`needs.ron`, `life`; D30 placeholders), every draw is fixed by the
//! world's seed, a body's id and the date (D24: no random state beyond the
//! seed). The whole rule plays only in a world whose `life` is on: the
//! vivarium's, never the game's.
//!
//! The clocks (D09, amended 24 November 2026): what is counted in years
//! follows the age-year, never the cycle of seasons (a pregnancy lasts
//! quarters of an age-year, conception is drawn by quarter of an age-year,
//! fertility, mating and the death curve go by the age in age-years); what
//! is counted in days follows the day (the daily death draw, the day a
//! child is due).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::content::{Content, Sex};
use crate::r#gen::scatter::{self, purpose};
use crate::{Body, BodyId, Death, Event, Names, Pos, World};

/// The child a woman carries unborn (D49).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pregnancy {
    /// The day she conceived, counted from the world's first.
    pub since_day: i64,
    /// Her spouse that day: the child's father.
    pub father: BodyId,
    /// His names that day, his own and his parents' (D72): she knows them
    /// and names the child after his line even if he dies before the
    /// birth. Absent from a snapshot when none (a pregnancy saved before
    /// names: his body's at the birth, if he lives).
    #[serde(default, skip_serializing_if = "Names::is_empty")]
    pub father_names: Names,
}

/// What a man's act made to its end leaves in a woman's body (D49,
/// amended 29 December 2026: the child comes from the act): for the
/// body's window ([`crate::content::Life::conceive_window_days`]) her
/// own draw of a dawn may give a child, and he is its father.
///
/// Simplified, said: only her last act with a man is kept (one who made
/// the act with two men in the window bears the last one's child), and
/// the window is flat (an act covers each of its dawns alike, where what
/// a man leaves fades: Wilcox, Weinberg and Baird 1995).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seed {
    /// The man of the act.
    pub man: BodyId,
    /// The tick the act ended at.
    pub tick: u64,
    /// His names then, his own and his parents' (D72): the child's line
    /// even if he dies before the birth.
    #[serde(default, skip_serializing_if = "Names::is_empty")]
    pub names: Names,
}

/// Tiles between two positions, the longer way (as a square reach).
fn tiles_apart(a: Pos, b: Pos) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

impl World {
    /// Whether bodies are born, couple and die of illness and old age
    /// (D49): off in the game, on in the vivarium alone.
    #[must_use]
    pub fn life(&self) -> bool {
        self.life
    }

    /// Turns the life rule on or off (D49). Off by default and in every
    /// world saved before it; the vivarium turns it on.
    pub fn set_life(&mut self, on: bool) {
        self.life = on;
        self.grow_due = true;
    }

    /// Throws the life rule's dice (conceptions, births, illness, deaths
    /// and their hours) with `seed` besides the map's: the vivarium's run
    /// seed, so runs on the same land live apart. 0, the default, keeps
    /// the map's dice alone.
    pub fn set_life_seed(&mut self, seed: u64) {
        self.life_seed = seed;
    }

    /// The seed the life rule's dice are thrown with: the map's, mixed
    /// with the run's when one is set ([`Self::set_life_seed`]).
    pub(crate) fn life_dice(&self) -> u64 {
        if self.life_seed == 0 {
            self.seed()
        } else {
            scatter::roll(self.seed(), purpose::LIFE_SEED, &[self.life_seed])
        }
    }

    /// The tick of the day a body's daily draws fall on, its own, from
    /// its id: the deaths of a day are spread over it, not stacked at
    /// dawn.
    #[cfg(test)]
    fn own_hour(&self, id: BodyId) -> u64 {
        hour_of(self.life_dice(), id, self.calendar.ticks_per_day())
    }

    /// [`World::own_hour`] of the body at `index`, under the dice `dice`
    /// and `per_day` ticks a day: drawn once for the body and kept by its
    /// place among the bodies (lesson 5), where it was drawn again every
    /// tick for every body. Drawn again when another body holds the place
    /// (one died before it) or the dice or the day changed.
    fn own_hour_at(&mut self, index: usize, dice: u64, per_day: u64) -> u64 {
        let id = self.bodies[index].id;
        if let Some(Some((i, d, p, hour))) = self.hours.get(index)
            && (*i, *d, *p) == (id, dice, per_day)
        {
            return *hour;
        }
        let hour = hour_of(dice, id, per_day);
        if self.hours.len() <= index {
            self.hours.resize(index + 1, None);
        }
        self.hours[index] = Some((id, dice, per_day, hour));
        hour
    }

    /// Whether `a` and `b` are kin too near to couple (D49): parent and
    /// child, or siblings, half-siblings included (same mother or same
    /// father). Ids are never reused, so a dead parent still bars.
    fn are_kin(a: &Body, b: &Body) -> bool {
        let parent_of = |p: &Body, c: &Body| c.mother == Some(p.id) || c.father == Some(p.id);
        let share = |x: Option<BodyId>, y: Option<BodyId>| x.is_some() && x == y;
        parent_of(a, b) || parent_of(b, a) || share(a.mother, b.mother) || share(a.father, b.father)
    }

    /// What a man's act left in `woman`'s body, while her body's window
    /// lasts (`life.conceive_window_days` journées after the act): the one
    /// condition of a conception that is not her own body's. The world's
    /// rule and the vivarium's measures read the same.
    #[must_use]
    pub fn seed_held(&self, life: &crate::content::Life, woman: &Body) -> Option<Seed> {
        let window = u64::from(life.conceive_window_days) * self.calendar.ticks_per_day();
        woman
            .seed
            .filter(|s| self.tick.0.saturating_sub(s.tick) <= window)
    }

    /// The conceptions of a night (D49, amended; O63, 4 December 2026), at
    /// each dawn: every woman of the content's fertile years, not weak,
    /// carrying no infant and no unborn child, in whose body a man's act
    /// is still held that dawn ([`World::seed_held`]; 29 December 2026,
    /// the child comes from the act: before, her written spouse alive
    /// within `mate_within_tiles`), conceives with a chance a night drawn
    /// from the seed, her id and the day. That chance is the one her
    /// reserve's gain gives for a quarter of an age-year (amended 25
    /// November 2026, see [`conceive_chance`]) spread over the quarter's
    /// `nights` ([`nightly_ppm`]): a quarter of nights together gives it
    /// whole, at any pace of ages. Before, one draw a quarter, met only on
    /// its first `conceive_nights` dawns.
    pub(crate) fn conceive(&mut self, rules: &Content, day: u64, nights: u64) {
        if !self.life {
            return;
        }
        let life = &rules.needs.life;
        let needs = &rules.needs;
        let today = self.today();
        let dice = self.life_dice();
        let mut conceived = Vec::new();
        let mut nightly = std::collections::BTreeMap::new();
        for woman in &self.bodies {
            if woman.sex != Sex::Female
                || woman.pregnant.is_some()
                || !life.is_fertile(self.age_milli(woman))
            {
                continue;
            }
            let chance = conceive_chance(woman, needs);
            if chance == 0 {
                continue;
            }
            if self.bodies.iter().any(|b| b.carried_by == Some(woman.id)) {
                continue;
            }
            let Some(seed) = self.seed_held(life, woman) else {
                continue;
            };
            let ppm = *nightly
                .entry(chance)
                .or_insert_with(|| nightly_ppm(chance, nights));
            if scatter::roll(dice, purpose::LIFE_CONCEIVE, &[u64::from(woman.id.0), day]) % MILLION
                < ppm
            {
                conceived.push((woman.id, seed.man, seed.names));
            }
        }
        for (mother, father, father_names) in conceived {
            if let Some(index) = self.index_of(mother) {
                self.bodies[index].pregnant = Some(Pregnancy {
                    since_day: today,
                    father,
                    father_names,
                });
                self.grow_due = true;
            }
        }
    }

    /// Each woman's reserve left at this dawn, kept for the gain her
    /// fertility follows (D49, amended 25 November 2026): run at every
    /// day's start after the conceptions, so the rule reads her reserve now
    /// against her last `conceive_gain_days` dawns. Life off, nothing.
    pub(crate) fn mark_reserves(&mut self, rules: &Content) {
        if !self.life {
            return;
        }
        let needs = &rules.needs;
        let keep = usize::try_from(needs.life.conceive_gain_days).unwrap_or(usize::MAX);
        // Every body's since the desire (the appreciation's lot 4a): its
        // readiness follows the same balance. Before, the women's alone.
        let all = needs.desire.is_some();
        for woman in &mut self.bodies {
            if woman.sex != Sex::Female && !all {
                continue;
            }
            let left = woman.condition.reserve_left_j(needs);
            let dawns = &mut woman.reserve_dawns;
            dawns.push(left);
            if dawns.len() > keep {
                let extra = dawns.len() - keep;
                dawns.drain(..extra);
            }
        }
    }

    /// The day a child conceived on `since_day` is due: the content's
    /// quarters of an age-year later, in whole days (`quarters ×
    /// days_per_age_year / 4`).
    fn due_day(&self, rules: &Content, since_day: i64) -> i64 {
        let days = u64::from(rules.needs.life.pregnancy_quarters)
            * u64::from(self.calendar.days_per_age_year())
            / 4;
        since_day.saturating_add(i64::try_from(days).unwrap_or(i64::MAX))
    }

    /// The life rule's tick (D49), when `life` is on. At the start of a
    /// day: the unmarried of one hearth wed,
    /// the others court, a weak pregnant woman loses her
    /// child, a woman at her due day gives birth. At each body's own hour
    /// of the day: a body without a spouse takes one, and the body draws
    /// its death of the day.
    pub(crate) fn live(&mut self, rules: &Content, tick_of_day: u64, events: &mut Vec<Event>) {
        if !self.life {
            return;
        }
        let hour = (self.calendar.ticks_per_day() / 24).max(1);
        if tick_of_day != 0 && tick_of_day.is_multiple_of(hour) {
            self.illness_hour(rules);
            self.beasts_hour(rules, events);
        }
        if tick_of_day == 0 {
            self.illness_dawn(rules);
            self.wed_at_hearths(rules, events);
            self.court(rules, events);
            self.lose_or_bear(rules, events);
        }
        self.couple_and_die(rules, tick_of_day, events);
    }

    /// The pregnancies at a day's start: lost by a weak woman, when the
    /// content says so; brought to term at the due day.
    fn lose_or_bear(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let life = &rules.needs.life;
        let today = self.today();
        let mut lost = Vec::new();
        let mut due = Vec::new();
        for woman in &self.bodies {
            let Some(pregnancy) = woman.pregnant else {
                continue;
            };
            if life.lose_when_weak && woman.condition.is_weak(&rules.needs) {
                lost.push((woman.id, woman.pos()));
            } else if today >= self.due_day(rules, pregnancy.since_day) {
                due.push(woman.id);
            }
        }
        for (mother, at) in lost {
            if let Some(index) = self.index_of(mother) {
                self.bodies[index].pregnant = None;
                self.grow_due = true;
                events.push(Event::PregnancyLost { mother, at });
            }
        }
        for mother in due {
            self.give_birth(mother, rules, events);
        }
    }

    /// A child is born where its mother stands, carried and nursed by her
    /// (D47); a boy with the content's chance, from the seed, her id and
    /// the day. With the content's chance she dies giving birth, and the
    /// infant goes to the nearest woman as a dead carrier's does (D47).
    fn give_birth(&mut self, mother: BodyId, rules: &Content, events: &mut Vec<Event>) {
        let life = &rules.needs.life;
        let Some(index) = self.index_of(mother) else {
            return;
        };
        let Some(pregnancy) = self.bodies[index].pregnant.take() else {
            return;
        };
        self.grow_due = true;
        let at = self.bodies[index].pos();
        let today = self.today();
        let seed = self.life_dice();
        let day = u64::try_from(today).unwrap_or(0);
        let boy = scatter::chance(
            life.boys_percent * 10,
            seed,
            purpose::LIFE_SEX,
            &[u64::from(mother.0), day],
        );
        let child = self.add_body(at);
        let index = self.index_of(child).expect("just added");
        let newborn = &mut self.bodies[index];
        newborn.born_day = today;
        newborn.sex = if boy { Sex::Male } else { Sex::Female };
        newborn.mother = Some(mother);
        newborn.father = Some(pregnancy.father);
        // Her milk comes with the birth (O21).
        if let Some(m) = self.index_of(mother) {
            self.bodies[m].milk_day = Some(today);
        }
        self.carry(mother, child);
        // Its parents name it (D72): his names as she knew them, or his
        // body's for a pregnancy saved before names.
        let father_names = if pregnancy.father_names.is_empty() {
            self.body(pregnancy.father)
                .map(|f| f.names)
                .unwrap_or_default()
        } else {
            pregnancy.father_names
        };
        self.name_newborn(child, mother, pregnancy.father, father_names);
        events.push(Event::BodyBorn {
            body: child,
            mother,
            father: pregnancy.father,
            at,
        });
        if scatter::chance(
            life.childbirth_death_percent * 10,
            seed,
            purpose::LIFE_CHILDBIRTH,
            &[u64::from(mother.0), day],
        ) {
            self.die(mother, Death::Childbirth, rules, events);
        }
    }

    /// At each body's own hour: it takes a spouse if it has none, then
    /// draws its death of the day, the age-year's chance at its age shared
    /// over the age-year's days, of illness under the content's old age
    /// and of old age from it.
    fn couple_and_die(&mut self, rules: &Content, tick_of_day: u64, events: &mut Vec<Event>) {
        let life = &rules.needs.life;
        let seed = self.life_dice();
        let day = u64::try_from(self.today()).unwrap_or(0);
        let days_per_age_year = self.calendar.days_per_age_year();
        let mut died = Vec::new();
        if rules.needs.illness.is_some() {
            self.hearths_for_today(rules);
        }
        let per_day = self.calendar.ticks_per_day();
        for index in 0..self.bodies.len() {
            let id = self.bodies[index].id;
            if self.own_hour_at(index, seed, per_day) != tick_of_day {
                continue;
            }
            if life.together_nights == 0 {
                self.couple(index, rules, events);
            }
            let age = self.age_milli(&self.bodies[index]);
            let old = age / 1000 >= u64::from(life.old_age_from_years);
            let ppm = life.death_ppm_per_day(age, days_per_age_year);
            let Some(illness) = &rules.needs.illness else {
                // The old rule: a background death by age alone.
                if scatter::roll(seed, purpose::LIFE_DEATH, &[u64::from(id.0), day]) % 1_000_000
                    < ppm
                {
                    died.push((id, if old { Death::OldAge } else { Death::Illness }));
                }
                continue;
            };
            // Illness as episodes (D49, amended 26 November 2026): the old
            // die by the curve as before; every body may fall ill, and an
            // episode kills under the old age.
            if old
                && scatter::roll(seed, purpose::LIFE_DEATH, &[u64::from(id.0), day]) % 1_000_000
                    < ppm
            {
                died.push((id, Death::OldAge));
            } else if self.illness_day(index, (rules, illness), age, events) {
                died.push((id, Death::Illness));
            }
        }
        for (id, cause) in died {
            self.die(id, cause, rules, events);
        }
    }

    /// Couples now every body of the mating years without a spouse, by the
    /// daily rule (`World::couple`), the lowest id first: the vivarium's
    /// departure pairs its adults on day one rather than at their own hours
    /// (lot 3 C), so its children can be given parents among the couples.
    /// Nothing when `life` is off; `Event::Coupled` for each pair made.
    pub fn couple_all(&mut self, rules: &Content, events: &mut Vec<Event>) {
        if !self.life {
            return;
        }
        for index in 0..self.bodies.len() {
            self.couple(index, rules, events);
        }
    }

    /// Weds `a` and `b` now, whatever their ages and wherever they stand:
    /// the vivarium's start with an age pyramid (the life lot, 25 November
    /// 2026) weds the couples it planned, the old among them, rather than
    /// the nearest by the daily rule. False, nothing done, when either is
    /// unknown, they are the same, of one sex, kin, or either is wed.
    /// `Event::Coupled` for the pair.
    pub fn wed_at_start(&mut self, a: BodyId, b: BodyId, events: &mut Vec<Event>) -> bool {
        let (Some(x), Some(y)) = (self.body(a), self.body(b)) else {
            return false;
        };
        if a == b
            || x.sex == y.sex
            || x.spouse.is_some()
            || y.spouse.is_some()
            || Self::are_kin(x, y)
        {
            return false;
        }
        self.wed(a, b, events);
        true
    }

    /// `woman` is with child by `father` since `since_day` (counted from
    /// the world's first, before it for a pregnancy begun before the
    /// world): the vivarium's start with an age pyramid (the life lot)
    /// sets a few women with child, so that their births spread over the
    /// first days. False, nothing done, when she is unknown, not a woman,
    /// already with child, or the father is unknown.
    pub fn set_pregnant(&mut self, woman: BodyId, since_day: i64, father: BodyId) -> bool {
        let Some(father_names) = self.body(father).map(|f| f.names) else {
            return false;
        };
        let Some(index) = self.index_of(woman) else {
            return false;
        };
        let body = &mut self.bodies[index];
        if body.sex != Sex::Female || body.pregnant.is_some() {
            return false;
        }
        body.pregnant = Some(Pregnancy {
            since_day,
            father,
            father_names,
        });
        self.grow_due = true;
        true
    }

    /// A body of the content's mating years without a spouse takes the
    /// nearest body of the other sex within the content's reach, of those
    /// years, without a spouse, that is not its kin (`are_kin`); the
    /// nearer first, the lower id between equals.
    fn couple(&mut self, index: usize, rules: &Content, events: &mut Vec<Event>) {
        let life = &rules.needs.life;
        let seeker = &self.bodies[index];
        if seeker.spouse.is_some() || !life.mates(self.age_milli(seeker)) {
            return;
        }
        let Some(spouse) = self.nearest_mate(seeker, rules) else {
            return;
        };
        self.wed(seeker.id, spouse, events);
    }

    /// Whether `other` may become `seeker`'s spouse: of the other sex, of
    /// the mating years, without a spouse, not its kin.
    fn may_wed(&self, seeker: &Body, other: &Body, rules: &Content) -> bool {
        other.id != seeker.id
            && other.sex != seeker.sex
            && other.spouse.is_none()
            && rules.needs.life.mates(self.age_milli(other))
            && !Self::are_kin(seeker, other)
    }

    /// The nearest body `seeker` may wed within the content's reach, the
    /// lower id between equals.
    fn nearest_mate(&self, seeker: &Body, rules: &Content) -> Option<BodyId> {
        let reach = i32::try_from(rules.needs.life.mate_within_tiles).unwrap_or(i32::MAX);
        let here = seeker.pos();
        self.bodies
            .iter()
            .filter(|other| self.may_wed(seeker, other, rules))
            .map(|other| (tiles_apart(other.pos(), here), other.id))
            .filter(|&(d, _)| d <= reach)
            .min()
            .map(|(_, id)| id)
    }

    /// `a` and `b` become spouses, their courting over.
    fn wed(&mut self, a: BodyId, b: BodyId, events: &mut Vec<Event>) {
        for (me, other) in [(a, b), (b, a)] {
            if let Some(index) = self.index_of(me) {
                self.bodies[index].spouse = Some(other);
                self.bodies[index].courting = None;
            }
        }
        events.push(Event::Coupled { a, b });
    }

    /// `id` learns its spouse is dead (D49, amended 1 December 2026: no
    /// telepathy; the brain tells it when the body sees the corpse or is
    /// told the death at the fire): widowed, and a widower whose second
    /// wife lives takes her as his own. Nothing if its spouse lives or it
    /// has none.
    pub fn widow(&mut self, id: BodyId) {
        let Some(index) = self.index_of(id) else {
            return;
        };
        let Some(dead) = self.bodies[index].spouse else {
            return;
        };
        if self.body(dead).is_some() {
            return;
        }
        self.bodies[index].spouse = None;
        self.first_wife_again([id]);
    }

    /// `id` believes its spouse `spouse` dead after a long absence, or,
    /// back, finds its spouse no longer holds it (D49, amended 7 December
    /// 2026: the learnt version of « lost long and assumed dead »): its
    /// link is undone, and a widower whose second wife lives takes her as
    /// his own. The other's link is its own: it may live on, far away,
    /// holding a spouse who holds it no more. Whether `id`'s link was
    /// undone (it held `spouse`).
    pub fn unlink(&mut self, id: BodyId, spouse: BodyId) -> bool {
        let Some(index) = self.index_of(id) else {
            return false;
        };
        if self.bodies[index].spouse != Some(spouse) {
            return false;
        }
        // A man takes his second wife as his own; never the one he believes
        // dead, who may hold him still.
        let wife = (self.bodies[index].sex == Sex::Male)
            .then(|| {
                self.bodies
                    .iter()
                    .filter(|b| b.spouse == Some(id) && b.sex == Sex::Female && b.id != spouse)
                    .map(|b| b.id)
                    .min()
            })
            .flatten();
        self.bodies[index].spouse = wife;
        true
    }

    /// A man among `ids` left with no spouse while a second wife still
    /// has him (his first wife dead or parted) takes her as his own, the
    /// lower id first (D49, amended 25 November 2026). A woman never: a
    /// man who still holds her after she believed him dead is not her
    /// second wife (amended 7 December 2026).
    pub(crate) fn first_wife_again(&mut self, ids: impl IntoIterator<Item = BodyId>) {
        for id in ids {
            let Some(index) = self.index_of(id) else {
                continue;
            };
            if self.bodies[index].spouse.is_some() || self.bodies[index].sex != Sex::Male {
                continue;
            }
            let wife = self
                .bodies
                .iter()
                .filter(|b| b.spouse == Some(id) && b.sex == Sex::Female)
                .map(|b| b.id)
                .min();
            if wife.is_some() {
                self.bodies[index].spouse = wife;
            }
        }
    }

    /// The weddings of a day's start at the hearths (D49, amended 25
    /// November 2026; the project lead's choice A), when the content's
    /// `wed_at_hearth` is on: an unmarried body of the mating years whose
    /// home lies in one campement (the hearth's key, D55, D58, D64: the
    /// campements the brains told, [`World::set_camps`]; for a home of
    /// none, its place) weds at once one of
    /// that hearth it may wed (`may_wed`), the nearest in age, the lower id
    /// between equals; the seekers the lower id first, one taken no longer
    /// free. A body with no home is of no hearth: it courts as before.
    fn wed_at_hearths(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let life = &rules.needs.life;
        if !life.wed_at_hearth {
            return;
        }
        let mut hearths: BTreeMap<crate::illness::Hearth, Vec<usize>> = BTreeMap::new();
        for (index, body) in self.bodies.iter().enumerate() {
            if body.spouse.is_some() || !life.mates(self.age_milli(body)) {
                continue;
            }
            if self.homes.contains_key(&body.id) {
                hearths
                    .entry(self.hearth_of(body, rules))
                    .or_default()
                    .push(index);
            }
        }
        let mut weds = Vec::new();
        for mut free in hearths.into_values() {
            free.sort_by_key(|&i| self.bodies[i].id);
            while let Some(seeker) = free.first().copied() {
                free.remove(0);
                let me = &self.bodies[seeker];
                let pick = free
                    .iter()
                    .enumerate()
                    .filter(|&(_, &i)| self.may_wed(me, &self.bodies[i], rules))
                    .min_by_key(|&(_, &i)| {
                        let other = &self.bodies[i];
                        (other.born_day.abs_diff(me.born_day), other.id)
                    })
                    .map(|(at, _)| at);
                if let Some(at) = pick {
                    let other = free.remove(at);
                    weds.push((me.id, self.bodies[other].id));
                }
            }
        }
        for (a, b) in weds {
            self.wed(a, b, events);
        }
        if life.second_wife {
            self.second_wives(rules, events);
        }
    }

    /// A woman's second wives' pass (D49, amended 25 November 2026): each
    /// woman of the mating years still unwed whose home lies at a hearth
    /// ([`World::hearth_of`], D64), the lower id first, becomes the second
    /// wife of a married man
    /// of that hearth, of the mating years, not her kin, with no second
    /// wife yet: the nearest in age, the lower id between equals. Her
    /// spouse is he; his stays his first wife.
    fn second_wives(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let life = &rules.needs.life;
        let mut women = Vec::new();
        let mut husbands: BTreeMap<crate::illness::Hearth, Vec<usize>> = BTreeMap::new();
        for (index, body) in self.bodies.iter().enumerate() {
            if !self.homes.contains_key(&body.id) {
                continue;
            }
            let hearth = self.hearth_of(body, rules);
            if !life.mates(self.age_milli(body)) {
                continue;
            }
            match (body.sex, body.spouse) {
                (Sex::Female, None) => women.push((body.id, index, hearth)),
                (Sex::Male, Some(_)) => husbands.entry(hearth).or_default().push(index),
                _ => {}
            }
        }
        women.sort_unstable();
        let mut taken: BTreeSet<BodyId> = self
            .bodies
            .iter()
            .filter_map(|b| {
                let husband = self.body(b.spouse?)?;
                (husband.spouse != Some(b.id)).then_some(husband.id)
            })
            .collect();
        let mut weds = Vec::new();
        for (wife, index, hearth) in women {
            let me = &self.bodies[index];
            let Some(men) = husbands.get(&hearth) else {
                continue;
            };
            let pick = men
                .iter()
                .map(|&i| &self.bodies[i])
                .filter(|man| !taken.contains(&man.id) && !Self::are_kin(me, man))
                .min_by_key(|man| (man.born_day.abs_diff(me.born_day), man.id))
                .map(|man| man.id);
            if let Some(man) = pick {
                taken.insert(man);
                weds.push((wife, man));
            }
        }
        for (wife, man) in weds {
            if let Some(index) = self.index_of(wife) {
                let body = &mut self.bodies[index];
                body.spouse = Some(man);
                body.courting = None;
            }
            events.push(Event::Coupled { a: wife, b: man });
        }
    }

    /// The courting at a day's start (D49, amended 24 November 2026),
    /// when `together_nights` is not 0: an unmarried body of the mating years
    /// keeps the one it courts while that one may still wed it and slept
    /// within `mate_within_tiles`, one dawn more; else it courts the
    /// nearest it may wed there, from one dawn, or none. At `together_nights`
    /// dawns the two wed, the lower id first; one taken that dawn is no
    /// longer free for another.
    fn court(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let life = &rules.needs.life;
        if life.together_nights == 0 {
            return;
        }
        let reach = i32::try_from(life.mate_within_tiles).unwrap_or(i32::MAX);
        let mut courts = Vec::new();
        for body in &self.bodies {
            if body.spouse.is_some() || !life.mates(self.age_milli(body)) {
                courts.push((body.id, None));
                continue;
            }
            let kept = body.courting.and_then(|(id, days)| {
                let other = self.body(id)?;
                (self.may_wed(body, other, rules) && tiles_apart(other.pos(), body.pos()) <= reach)
                    .then_some((id, days + 1))
            });
            let now = kept.or_else(|| self.nearest_mate(body, rules).map(|id| (id, 1)));
            courts.push((body.id, now));
        }
        let mut weds = Vec::new();
        for (id, now) in courts {
            if let Some(index) = self.index_of(id) {
                self.bodies[index].courting = now;
            }
            if let Some((other, days)) = now
                && days >= life.together_nights
            {
                weds.push((id, other));
            }
        }
        for (a, b) in weds {
            let free = |w: &World, id| w.body(id).is_some_and(|x| x.spouse.is_none());
            if free(self, a) && free(self, b) {
                self.wed(a, b, events);
            }
        }
    }
}

const MILLION: u64 = 1_000_000;

/// The chance a night, in millionths, that a quarter's `nights` nights
/// turn into `per_cent` over the quarter (O63, 4 December 2026): the
/// least `p` with `(1 - p)^nights` no more than `1 - per_cent`, so that
/// a night together is worth the same whatever the pace of ages. Every
/// night when `per_cent` is a hundred, never at nought.
#[must_use]
pub fn nightly_ppm(per_cent: u64, nights: u64) -> u64 {
    if per_cent == 0 {
        return 0;
    }
    if per_cent >= 100 {
        return MILLION;
    }
    let target = u128::from(MILLION - per_cent * 10_000);
    let left = |p: u64| {
        (0..nights.max(1)).fold(u128::from(MILLION), |s, _| {
            s * u128::from(MILLION - p) / u128::from(MILLION)
        })
    };
    let (mut low, mut high) = (0, MILLION);
    while low < high {
        let mid = u64::midpoint(low, high);
        if left(mid) <= target {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    low
}

/// The tick of the day the body `id`'s daily draws fall on, under the
/// life's dice and `per_day` ticks a day ([`World::own_hour`]).
fn hour_of(dice: u64, id: BodyId, per_day: u64) -> u64 {
    scatter::roll(dice, purpose::LIFE_HOUR, &[u64::from(id.0)]) % per_day
}

/// A woman's chance to conceive this quarter, in percent (D49, amended
/// 23 December 2026: fertility follows the energy balance, not the fat
/// level): never when weak; else the content's chance by her balance
/// ([`Body::reserve_gain_percent`]), whatever fat she holds. The world's
/// rule and the vivarium's measures read the same.
#[must_use]
pub fn conceive_chance(woman: &Body, needs: &crate::content::Needs) -> u64 {
    if woman.condition.is_weak(needs) {
        return 0;
    }
    needs
        .life
        .conceive_chance(woman.reserve_gain_percent(needs))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::content::Life;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;

    /// The content's rules with `needs.ron`'s life, in a world where nobody
    /// thirsts, freezes or burns its reserve: the demography alone.
    fn fed_rules() -> Content {
        let mut rules = Content::sample();
        rules.needs = ron::from_str(include_str!("../../../content/needs.ron")).unwrap();
        rules.needs.thirst_per_day = 0;
        rules.needs.cold_per_day_at_night = 0;
        rules.needs.hunger_per_day = 0;
        // The old rule, a death by age alone: these tests are its; illness
        // as episodes has its own (`crate::illness`).
        rules.needs.illness = None;
        // The fat on the body's clock, the real body's (lot 1d): these
        // tests read the gain over eight dawns, a quarter of the need a
        // day, which a fat on the season's clock could not hold.
        rules.needs.reserve_clock = crate::content::Clock::Body;
        rules
    }

    /// Every wife not weak conceives, whatever her gain.
    fn certain(rules: &mut Content) {
        rules.needs.life.conceive_percent_by_gain = vec![(0, 100)];
    }

    /// The content with a year's death certain: 12.5 % a day of eight.
    fn deadly_rules() -> Content {
        let mut rules = fed_rules();
        rules.needs.life.death_by_age = vec![(0, 1000)];
        rules
    }

    /// Four ticks a day, eight days a year: a season of two days, a
    /// pregnancy of six.
    fn calendar() -> Calendar {
        Calendar::new(2, 2).unwrap().with_cycle(8, 1).unwrap()
    }

    fn world_with(life: bool) -> World {
        let mut w = World::empty(calendar(), Map::filled(128, 16, Terrain::Grass));
        w.set_life(life);
        w
    }

    fn world() -> World {
        world_with(true)
    }

    #[test]
    fn runs_on_one_land_throw_their_own_dice_for_their_lives() {
        // The brain audit of 1 December 2026 (B25): the life rule's dice
        // were the map's alone, the same deaths on the same days in every
        // run of one land.
        let mut w = world();
        let map_only = w.life_dice();
        assert_eq!(map_only, w.seed());
        w.set_life_seed(69);
        let a = w.life_dice();
        w.set_life_seed(70);
        let b = w.life_dice();
        assert_ne!(a, map_only);
        assert_ne!(a, b);
        w.set_life_seed(69);
        assert_eq!(w.life_dice(), a);
    }

    /// A body `years` old, of `sex`, standing at (x, y).
    fn person(w: &mut World, x: i32, y: i32, years: u64, sex: Sex) -> BodyId {
        let id = w.spawn_body(Pos::new(x, y));
        let year = u64::from(w.calendar().days_per_age_year());
        w.set_birth(id, years * year, sex);
        id
    }

    /// Changes a body by hand, as a rule would: the bodies grow again.
    fn set(w: &mut World, id: BodyId, change: impl FnOnce(&mut Body)) {
        let index = w.index_of(id).unwrap();
        change(&mut w.bodies[index]);
        w.grow_due = true;
    }

    fn wed(w: &mut World, a: BodyId, b: BodyId) {
        set(w, a, |body| body.spouse = Some(b));
        set(w, b, |body| body.spouse = Some(a));
    }

    /// What an act of `man` with `woman` ended now leaves in her body
    /// (the act itself is the desire's: [`crate::desire`]).
    fn acted(w: &mut World, woman: BodyId, man: BodyId) {
        let tick = w.tick.0;
        set(w, woman, |b| {
            b.seed = Some(Seed {
                man,
                tick,
                names: Names::default(),
            });
        });
    }

    /// A wife of 25 and her husband of 27, two tiles apart.
    fn couple_of(w: &mut World) -> (BodyId, BodyId) {
        let wife = person(w, 10, 5, 25, Sex::Female);
        let husband = person(w, 12, 5, 27, Sex::Male);
        wed(w, wife, husband);
        (wife, husband)
    }

    /// Steps to the first tick of the next season, its conceptions drawn.
    fn to_season_start(w: &mut World, rules: &Content, events: &mut Vec<Event>) {
        loop {
            w.step(rules, events);
            if w.time().is_season_start() {
                return;
            }
        }
    }

    fn pregnancy(w: &World, id: BodyId) -> Option<Pregnancy> {
        w.body(id).unwrap().pregnant
    }

    fn born(events: &[Event]) -> Vec<(BodyId, BodyId, BodyId, Pos)> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::BodyBorn {
                    body,
                    mother,
                    father,
                    at,
                } => Some((*body, *mother, *father, *at)),
                _ => None,
            })
            .collect()
    }

    fn deaths(events: &[Event]) -> Vec<(BodyId, Death)> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::BodyDied { body, cause, .. } => Some((*body, *cause)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_woman_conceives_at_a_dawn_after_an_act_with_a_man_who_is_the_father_and_never_without() {
        // A certain chance: the first dawn is enough (O63, 4 December
        // 2026: any night, not the season's first ones). The child comes
        // from the act (29 December 2026): her husband beside her is
        // nothing to her body; the man of the act is the father.
        let mut rules = fed_rules();
        certain(&mut rules);
        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        let other = person(&mut w, 40, 5, 30, Sex::Male);
        let lone = person(&mut w, 60, 5, 25, Sex::Female);
        let lone_husband = person(&mut w, 61, 5, 27, Sex::Male);
        wed(&mut w, lone, lone_husband);
        acted(&mut w, wife, other);
        let mut events = Vec::new();
        to_season_start(&mut w, &rules, &mut events);
        to_dawn(&mut w, &rules, &mut events);
        assert!(!w.time().is_season_start());
        let today = w.today();
        let conceived = pregnancy(&w, wife).expect("with child").since_day;
        assert!(conceived <= today);
        assert_eq!(
            pregnancy(&w, wife),
            Some(Pregnancy {
                since_day: conceived,
                father: other,
                father_names: Names::default(),
            })
        );
        assert_eq!(w.body(wife).unwrap().spouse, Some(husband));
        assert_eq!(pregnancy(&w, lone), None, "no act, no child");
        assert_eq!(pregnancy(&w, other), None, "a man does not");
        to_season_start(&mut w, &rules, &mut events);
        assert_eq!(
            pregnancy(&w, wife).map(|p| p.since_day),
            Some(conceived),
            "not twice"
        );
    }

    fn to_dawn(w: &mut World, rules: &Content, events: &mut Vec<Event>) {
        loop {
            w.step(rules, events);
            if w.time().is_day_start() {
                return;
            }
        }
    }

    #[test]
    fn an_act_is_held_for_the_bodys_window_and_no_longer() {
        // The edge the runs cannot show: an act a tick older than the
        // content's window at a dawn gives nothing; at the window, a child.
        let mut rules = fed_rules();
        certain(&mut rules);
        let mut w = world();
        let mut events = Vec::new();
        let (wife, husband) = couple_of(&mut w);
        for _ in 0..8 {
            to_dawn(&mut w, &rules, &mut events);
        }
        let per_day = w.calendar().ticks_per_day();
        let window = u64::from(rules.needs.life.conceive_window_days) * per_day;
        assert_eq!(window, 5 * per_day, "the content's five journées");
        let next_dawn = w.tick.0 + per_day;
        acted(&mut w, wife, husband);
        set(&mut w, wife, |b| {
            b.seed.as_mut().unwrap().tick = next_dawn - window - 1;
        });
        to_dawn(&mut w, &rules, &mut events);
        assert_eq!(w.tick.0, next_dawn);
        assert_eq!(pregnancy(&w, wife), None, "a tick past the window");
        set(&mut w, wife, |b| {
            b.seed.as_mut().unwrap().tick = next_dawn + per_day - window;
        });
        to_dawn(&mut w, &rules, &mut events);
        assert_eq!(
            pregnancy(&w, wife).map(|p| p.father),
            Some(husband),
            "at the window's last dawn: in time"
        );
    }

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn a_quarters_chance_is_spread_over_its_nights() {
        assert_eq!(nightly_ppm(0, 12), 0);
        assert_eq!(nightly_ppm(100, 12), MILLION);
        assert_eq!(nightly_ppm(40, 1), 400_000);
        // Two nights of 22.5 %: 40 % over the two.
        let two = nightly_ppm(40, 2);
        assert!((225_000..226_000).contains(&two), "{two}");
        // Whatever the nights, the quarter's nights together give its
        // chance, within a millionth a night.
        for nights in [1, 2, 12, 90] {
            let p = nightly_ppm(40, nights);
            let left = (0..nights).fold(1.0_f64, |s, _| s * (1.0 - p as f64 / 1e6));
            assert!(
                (left - 0.6).abs() < 0.001 * nights as f64,
                "{nights}: {left}"
            );
        }
    }

    #[test]
    fn a_woman_too_old_weak_or_nursing_does_not_conceive_and_one_whose_man_died_since_does() {
        let mut rules = fed_rules();
        certain(&mut rules);
        let mut events = Vec::new();

        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        acted(&mut w, wife, husband);
        set(&mut w, wife, |b| b.born_day -= 25 * 8);
        to_season_start(&mut w, &rules, &mut events);
        assert_eq!(pregnancy(&w, wife), None, "fifty: past the fertile years");

        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        acted(&mut w, wife, husband);
        // Her reserve as these rules size it: a woman's own share (D47).
        w.step(&rules, &mut events);
        let reserve = w.body(wife).unwrap().condition.reserve_j(&rules.needs);
        let weak = u64::from(rules.needs.weak_percent);
        set(&mut w, wife, |b| {
            b.condition.deficit_j = reserve * (100 - weak) / 100 + 1;
        });
        to_season_start(&mut w, &rules, &mut events);
        assert!(w.body(wife).unwrap().condition.is_weak(&rules.needs));
        assert_eq!(pregnancy(&w, wife), None, "weak");

        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        acted(&mut w, wife, husband);
        let infant = person(&mut w, 10, 5, 0, Sex::Female);
        assert!(w.carry(wife, infant));
        to_season_start(&mut w, &rules, &mut events);
        assert_eq!(pregnancy(&w, wife), None, "nursing an infant");

        // What the act left is in her body: the man dead since is the
        // father all the same.
        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        acted(&mut w, wife, husband);
        w.die(husband, Death::Starved, &rules, &mut events);
        to_season_start(&mut w, &rules, &mut events);
        assert_eq!(pregnancy(&w, wife).map(|p| p.father), Some(husband));
    }

    #[test]
    fn the_contents_chance_is_whole_unless_she_loses_and_halved_at_most() {
        let life = fed_rules().needs.life;
        let best = u64::from(life.conceive_percent_by_gain.last().unwrap().1);
        assert_eq!(best, 40, "the chance kept");
        let (deep, middle, slight, flat, rising) = (
            life.conceive_chance(-42),
            life.conceive_chance(-22),
            life.conceive_chance(-8),
            life.conceive_chance(0),
            life.conceive_chance(20),
        );
        assert_eq!((slight, flat, rising), (best, best, best));
        assert_eq!(deep, best / 2, "a deficit of 42 %: half");
        assert_eq!(middle, best * 6 / 10, "a deficit of 22 %: 0.6");
        assert_eq!(life.conceive_chance(-90), deep, "never under the half");
        assert_eq!(life.conceive_gain_days, 8, "an age-year, half a season");
    }

    /// 200 wives of the same reserve, 60 % of hers, their husbands beside
    /// them, drawn at one quarter with the content's table: by the gain
    /// of their last dawns.
    fn wives_conceiving(
        rules: &Content,
        gain_percent: i64,
        deficit_percent: u64,
    ) -> BTreeSet<BodyId> {
        let mut w = world();
        let mut wives = Vec::new();
        for i in 0..200 {
            let x = i % 100 + 2;
            let y = i / 100 * 6 + 2;
            let wife = person(&mut w, x, y, 25, Sex::Female);
            let husband = person(&mut w, x, y + 1, 27, Sex::Male);
            wed(&mut w, wife, husband);
            acted(&mut w, wife, husband);
            wives.push(wife);
        }
        w.step(rules, &mut Vec::new());
        let days = u64::from(rules.needs.life.conceive_gain_days);
        for wife in wives {
            set(&mut w, wife, |b| {
                let needs = &rules.needs;
                b.condition.deficit_j = b.condition.reserve_j(needs) * deficit_percent / 100;
                let left = i64::try_from(b.condition.reserve_left_j(needs)).unwrap();
                let need = i64::try_from(b.condition.need_j_per_day(needs)).unwrap();
                let span = i64::try_from(days).unwrap();
                let oldest = left - gain_percent * need * span / 100;
                b.reserve_dawns =
                    vec![u64::try_from(oldest).unwrap(); usize::try_from(days).unwrap()];
                assert_eq!(b.reserve_gain_percent(needs), gain_percent);
            });
        }
        w.conceive(rules, 3, 1);
        w.bodies
            .iter()
            .filter(|b| b.pregnant.is_some())
            .map(|b| b.id)
            .collect()
    }

    #[test]
    fn a_wife_whose_weight_holds_conceives_as_a_gaining_one_a_losing_one_half_a_weak_one_never() {
        let mut rules = fed_rules();
        // A day's need to read the balance in (nothing is stepped after
        // the dawns are set: nobody burns).
        rules.needs.hunger_per_day = 100;
        let rising = wives_conceiving(&rules, 25, 40);
        let flat = wives_conceiving(&rules, 0, 40);
        let slight = wives_conceiving(&rules, -8, 40);
        let losing = wives_conceiving(&rules, -42, 40);
        let weak = wives_conceiving(&rules, 25, 85);
        assert!(
            (60..=100).contains(&rising.len()),
            "{} of 200 rising conceived, about 40 % expected",
            rising.len()
        );
        assert_eq!(flat, rising, "her weight holds: the same chance");
        assert_eq!(slight, rising, "a deficit of 8 %: nothing changes");
        assert!(
            (25..=55).contains(&losing.len()),
            "{} of 200 losing 42 % of their need a day, about 20 % expected",
            losing.len()
        );
        assert!(losing.is_subset(&rising), "the same draws, a lower chance");
        assert!(weak.is_empty(), "a weak wife never, rising or not");
        assert_eq!(
            rising,
            wives_conceiving(&rules, 25, 40),
            "fixed by the seed"
        );
        // Her fat level does not count: a thin wife whose weight holds
        // conceives as a full one.
        let thin = wives_conceiving(&rules, 0, 70);
        let full = wives_conceiving(&rules, 0, 0);
        assert_eq!(thin, rising, "the same draw, the same chance");
        assert_eq!(full, rising, "no prize for a full reserve");
    }

    #[test]
    fn a_womans_dawns_are_kept_for_her_gain_a_mans_only_for_his_desire_none_with_life_off() {
        let mut rules = fed_rules();
        rules.needs.life.conceive_percent_by_gain.clear();
        // No body desires here: a man's dawns serve nothing and none is
        // kept. With the desire, his readiness reads them as hers.
        let desire = rules.needs.desire.take();
        assert!(desire.is_some(), "the content's");
        // Her gain read in the content's day's need (these rules burn none).
        let mut needs = rules.needs.clone();
        needs.hunger_per_day = 100;
        let mut events = Vec::new();
        let days = u64::from(rules.needs.life.conceive_gain_days);
        for life in [true, false] {
            let mut w = world_with(life);
            let (wife, husband) = couple_of(&mut w);
            w.step(&rules, &mut events);
            let reserve = w.body(wife).unwrap().condition.reserve_j(&rules.needs);
            let need = w.body(wife).unwrap().condition.need_j_per_day(&needs);
            set(&mut w, wife, |b| b.condition.deficit_j = reserve / 2);
            // She banks 30 % of her day's need each day.
            for _ in 0..days + 3 {
                to_dawn(&mut w, &rules, &mut events);
                set(&mut w, wife, |b| b.condition.deficit_j -= need * 30 / 100);
            }
            let her = w.body(wife).unwrap();
            assert!(w.body(husband).unwrap().reserve_dawns.is_empty(), "a man");
            if life {
                assert_eq!(her.reserve_dawns.len() as u64, days, "the last dawns only");
                assert_eq!(her.reserve_gain_percent(&needs), 30);
                let back: World =
                    serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
                let read = back.body(wife).unwrap();
                assert_eq!(read.reserve_gain_percent(&needs), 0, "never stored: flat");
            } else {
                assert!(her.reserve_dawns.is_empty(), "life off");
                assert_eq!(her.reserve_gain_percent(&needs), 0);
            }
        }
        rules.needs.desire = desire;
        let mut w = world_with(true);
        let (_, husband) = couple_of(&mut w);
        for _ in 0..3 {
            to_dawn(&mut w, &rules, &mut events);
        }
        assert!(
            !w.body(husband).unwrap().reserve_dawns.is_empty(),
            "his body's readiness follows his balance"
        );
    }

    #[test]
    fn the_contents_share_of_wives_conceive_each_season_the_same_ones_every_run() {
        let rules = fed_rules();
        // Fed, her weight holding: the table's best.
        assert_eq!(
            rules.needs.life.conceive_percent_by_gain.last().unwrap().1,
            40
        );
        // A season's two nights (the tests' seasons last two days).
        let run = || {
            let mut w = world();
            for i in 0..200 {
                let x = i % 100 + 2;
                let y = i / 100 * 6 + 2;
                let wife = person(&mut w, x, y, 25, Sex::Female);
                let husband = person(&mut w, x, y + 1, 27, Sex::Male);
                wed(&mut w, wife, husband);
                acted(&mut w, wife, husband);
            }
            let mut events = Vec::new();
            assert!(w.time().is_season_start());
            to_dawn(&mut w, &rules, &mut events);
            to_dawn(&mut w, &rules, &mut events);
            assert_eq!(w.time().day_of_season(), 0);
            w.bodies
                .iter()
                .filter(|b| b.pregnant.is_some())
                .map(|b| b.id)
                .collect::<BTreeSet<_>>()
        };
        let first = run();
        assert!(
            (60..=100).contains(&first.len()),
            "{} of 200 conceived, about 40 % expected",
            first.len()
        );
        assert_eq!(first, run(), "fixed by the seed, the id and the night");
    }

    #[test]
    fn a_pregnant_woman_needs_the_contents_share_more() {
        let rules = fed_rules();
        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        let mut events = Vec::new();
        w.step(&rules, &mut events);
        let size = w.body(wife).unwrap().condition.size_permille;
        assert_eq!(w.body(wife).unwrap().condition.burn_permille, size);
        set(&mut w, wife, |b| {
            b.pregnant = Some(Pregnancy {
                since_day: 0,
                father: husband,
                father_names: Names::default(),
            });
        });
        w.step(&rules, &mut events);
        assert_eq!(
            w.body(wife).unwrap().condition.burn_permille,
            size * 110 / 100,
            "110 % of her own need"
        );
    }

    #[test]
    fn a_weak_pregnant_woman_loses_the_child_when_the_content_says_so() {
        let mut rules = fed_rules();
        let day = w_day();
        for lose in [true, false] {
            rules.needs.life.lose_when_weak = lose;
            let mut w = world();
            let (wife, husband) = couple_of(&mut w);
            let mut events = Vec::new();
            w.step(&rules, &mut events);
            let reserve = w.body(wife).unwrap().condition.reserve_j(&rules.needs);
            let at = w.body(wife).unwrap().pos();
            // Weak (under a fifth left), not spent: she lives.
            set(&mut w, wife, |b| {
                b.pregnant = Some(Pregnancy {
                    since_day: 0,
                    father: husband,
                    father_names: Names::default(),
                });
                b.condition.deficit_j = reserve * 85 / 100;
            });
            assert!(w.body(wife).unwrap().condition.is_weak(&rules.needs));
            w.advance(day, &rules, &mut events);
            assert!(w.body(wife).is_some(), "alive");
            let lost = events
                .iter()
                .any(|e| matches!(e, Event::PregnancyLost { mother, at: there } if *mother == wife && *there == at));
            assert_eq!(lost, lose, "lose_when_weak {lose}");
            assert_eq!(pregnancy(&w, wife).is_none(), lose);
        }
    }

    fn w_day() -> u64 {
        calendar().ticks_per_day()
    }

    #[test]
    fn two_unwed_wed_after_sleeping_near_each_other_dawns_in_a_row() {
        let mut rules = fed_rules();
        rules.needs.life.together_nights = 3;
        rules.needs.life.death_by_age = vec![(0, 0)];
        let mut w = world();
        let her = person(&mut w, 10, 5, 25, Sex::Female);
        let passer = person(&mut w, 12, 5, 27, Sex::Male);
        let neighbour = person(&mut w, 30, 5, 27, Sex::Male);
        let stand = |w: &mut World, id: BodyId, x: i32| {
            set(w, id, |b| b.at = Pos::new(x, 5).centre());
        };
        let mut events = Vec::new();
        // A passer-by near her one dawn, then gone: no spouse of a day.
        w.advance(w_day(), &rules, &mut events);
        assert_eq!(w.body(her).unwrap().courting, Some((passer, 1)));
        stand(&mut w, passer, 110);
        w.advance(w_day(), &rules, &mut events);
        assert_eq!(
            w.body(her).unwrap().courting,
            Some((neighbour, 1)),
            "the next nearest"
        );
        // He has slept near her since the first dawn, the passer-by back
        // nearer or not: at the third they wed, by his three dawns.
        stand(&mut w, passer, 11);
        w.advance(w_day(), &rules, &mut events);
        assert_eq!(w.body(her).unwrap().spouse, Some(neighbour));
        assert_eq!(w.body(neighbour).unwrap().spouse, Some(her));
        assert_eq!(w.body(her).unwrap().courting, None);
        assert_eq!(w.body(passer).unwrap().spouse, None);
    }

    #[test]
    fn two_unwed_of_one_hearth_wed_at_the_first_dawn_the_nearest_in_age() {
        let mut rules = fed_rules();
        assert!(rules.needs.life.wed_at_hearth, "the content's rule");
        rules.needs.life.death_by_age = vec![(0, 0)];
        let mut w = world();
        let side = i32::try_from(rules.needs.thought.place_tiles).unwrap();
        let camp = Pos::new(side * 2, 5);
        let other_camp = Pos::new(side * 4, 5);
        // At one hearth: a woman of 20, men of 30, 22 and 18 (the last
        // her brother), and a man of 21 whose home is at another hearth,
        // standing beside her. A woman of 24 with no home, beside him.
        let her = person(&mut w, 10, 5, 20, Sex::Female);
        let older = person(&mut w, 110, 5, 30, Sex::Male);
        let near_in_age = person(&mut w, 120, 5, 22, Sex::Male);
        let brother = person(&mut w, 11, 5, 18, Sex::Male);
        set(&mut w, brother, |b| b.mother = Some(BodyId(900)));
        set(&mut w, her, |b| b.mother = Some(BodyId(900)));
        let beside = person(&mut w, 12, 5, 21, Sex::Male);
        let homeless = person(&mut w, 13, 5, 24, Sex::Female);
        w.set_homes([
            (her, camp),
            (older, camp),
            (near_in_age, camp),
            (brother, camp),
            (beside, other_camp),
        ]);
        let mut events = Vec::new();
        w.advance(w_day(), &rules, &mut events);
        // One dawn: she weds the man of 22, a hundred tiles off, the
        // nearest in age that is not her brother; the man beside her is of
        // another hearth.
        assert_eq!(w.body(her).unwrap().spouse, Some(near_in_age));
        assert_eq!(w.body(near_in_age).unwrap().spouse, Some(her));
        for id in [older, brother, beside, homeless] {
            assert_eq!(w.body(id).unwrap().spouse, None);
        }
        // The one of no hearth courts as before, the man beside her too.
        assert_eq!(w.body(homeless).unwrap().courting, Some((beside, 1)));
        // Off, nobody of that hearth weds at once.
        rules.needs.life.wed_at_hearth = false;
        let mut w2 = world();
        let a = person(&mut w2, 10, 5, 20, Sex::Female);
        let b = person(&mut w2, 120, 5, 22, Sex::Male);
        w2.set_homes([(a, camp), (b, camp)]);
        w2.advance(w_day(), &rules, &mut events);
        assert_eq!(w2.body(a).unwrap().spouse, None);
    }

    /// The hearth is the campement (D64): two unwed whose homes lie in
    /// two places of `place_tiles` but one campement wed at the first
    /// dawn; two of the same places in two campements do not.
    #[test]
    fn two_unwed_of_one_campement_wed_whatever_place_their_homes_lie_in() {
        let mut rules = fed_rules();
        rules.needs.life.death_by_age = vec![(0, 0)];
        let side = i32::try_from(rules.needs.thought.place_tiles).unwrap();
        // Either side of a place's edge, 12 tiles apart.
        let (west, east) = (Pos::new(side * 2 - 6, 5), Pos::new(side * 2 + 6, 5));
        for (camps, wed) in [((7, 7), true), ((7, 8), false)] {
            let mut w = world();
            let her = person(&mut w, 10, 5, 20, Sex::Female);
            let him = person(&mut w, 12, 5, 22, Sex::Male);
            w.set_homes([(her, west), (him, east)]);
            w.set_camps([(her, camps.0, west), (him, camps.1, west)]);
            w.advance(w_day(), &rules, &mut Vec::new());
            assert_eq!(w.body(her).unwrap().spouse == Some(him), wed, "{camps:?}");
        }
    }

    #[test]
    fn a_woman_left_unwed_at_a_hearth_becomes_a_second_wife_once() {
        let mut rules = fed_rules();
        assert!(rules.needs.life.second_wife, "the content's rule");
        rules.needs.life.death_by_age = vec![(0, 0)];
        let mut w = world();
        let side = i32::try_from(rules.needs.thought.place_tiles).unwrap();
        let camp = Pos::new(side * 2, 5);
        // One hearth: a couple of 30 and 28, a man of 40 and his wife of
        // 38, and three unwed women: 27, 26 and the first man's daughter
        // of 17. No free man.
        let (husband, first) = (
            person(&mut w, 10, 5, 30, Sex::Male),
            person(&mut w, 11, 5, 28, Sex::Female),
        );
        let (elder, elder_wife) = (
            person(&mut w, 12, 5, 40, Sex::Male),
            person(&mut w, 13, 5, 38, Sex::Female),
        );
        wed(&mut w, husband, first);
        wed(&mut w, elder, elder_wife);
        let of_27 = person(&mut w, 14, 5, 27, Sex::Female);
        let of_26 = person(&mut w, 15, 5, 26, Sex::Female);
        let daughter = person(&mut w, 16, 5, 17, Sex::Female);
        set(&mut w, daughter, |d| d.father = Some(husband));
        w.set_homes(
            [husband, first, elder, elder_wife, of_27, of_26, daughter].map(|id| (id, camp)),
        );
        let mut events = Vec::new();
        w.advance(w_day(), &rules, &mut events);
        // The lower id first: the woman of 27 takes the man nearest her
        // age, of 30; the woman of 26 the other, of 40; the daughter none,
        // her father kin and both men taken.
        assert_eq!(w.body(of_27).unwrap().spouse, Some(husband));
        assert_eq!(w.body(of_26).unwrap().spouse, Some(elder));
        assert_eq!(w.body(daughter).unwrap().spouse, None);
        assert_eq!(
            w.body(husband).unwrap().spouse,
            Some(first),
            "his first wife"
        );
        assert_eq!(w.body(elder).unwrap().spouse, Some(elder_wife));
        // His first wife dies: once he learns it, the second becomes his
        // own (amended 1 December 2026).
        w.die(first, Death::Illness, &rules, &mut events);
        assert_eq!(w.body(husband).unwrap().spouse, Some(first));
        w.widow(husband);
        assert_eq!(w.body(husband).unwrap().spouse, Some(of_27));
        // Off: one wife each.
        rules.needs.life.second_wife = false;
        let mut w2 = world();
        let (man, wife) = (
            person(&mut w2, 10, 5, 30, Sex::Male),
            person(&mut w2, 11, 5, 28, Sex::Female),
        );
        wed(&mut w2, man, wife);
        let lone = person(&mut w2, 12, 5, 27, Sex::Female);
        w2.set_homes([(man, camp), (wife, camp), (lone, camp)]);
        w2.advance(w_day(), &rules, &mut events);
        assert_eq!(w2.body(lone).unwrap().spouse, None);
    }

    #[test]
    fn a_second_wife_parting_leaves_the_first_wed() {
        let mut rules = fed_rules();
        rules.needs.life.death_by_age = vec![(0, 0)];
        let mut w = world();
        let side = i32::try_from(rules.needs.thought.place_tiles).unwrap();
        let (camp, far) = (Pos::new(side * 2, 5), Pos::new(side * 20, 5));
        let husband = person(&mut w, 10, 5, 30, Sex::Male);
        let first = person(&mut w, 11, 5, 28, Sex::Female);
        let second = person(&mut w, 12, 5, 27, Sex::Female);
        wed(&mut w, husband, first);
        set(&mut w, second, |b| b.spouse = Some(husband));
        // She lives far from him and believes him dead: she parts, he
        // keeps his first wife.
        w.set_homes([(husband, camp), (first, camp), (second, far)]);
        assert!(w.unlink(second, husband));
        let mut events = Vec::new();
        w.advance(w_day(), &rules, &mut events);
        assert_eq!(w.body(second).unwrap().spouse, None);
        assert_eq!(w.body(husband).unwrap().spouse, Some(first));
        assert_eq!(w.body(first).unwrap().spouse, Some(husband));
    }

    #[test]
    fn the_hearths_weddings_are_the_same_every_run() {
        let mut rules = fed_rules();
        rules.needs.life.death_by_age = vec![(0, 0)];
        let run = || {
            let mut w = world();
            let camp = Pos::new(40, 5);
            let mut homes = Vec::new();
            for (n, sex) in [Sex::Female, Sex::Male]
                .into_iter()
                .cycle()
                .take(9)
                .enumerate()
            {
                let years = 16 + u64::try_from(n * 7 % 30).unwrap();
                let id = person(&mut w, i32::try_from(n).unwrap() * 3, 5, years, sex);
                homes.push((id, camp));
            }
            w.set_homes(homes);
            let mut events = Vec::new();
            w.advance(w_day(), &rules, &mut events);
            w.bodies()
                .iter()
                .map(|b| (b.id(), b.spouse()))
                .collect::<Vec<_>>()
        };
        let first = run();
        // Four couples, and the fifth woman a second wife (D49).
        assert_eq!(first.iter().filter(|(_, s)| s.is_some()).count(), 9);
        assert_eq!(first, run());
    }

    #[test]
    fn a_spouse_who_believes_the_other_dead_is_free_and_may_take_another() {
        // Lost long and assumed dead (D49, amended 7 December 2026): her
        // link is undone, his is his own; by the next day she has taken
        // the man near her, at her hour.
        let mut rules = fed_rules();
        rules.needs.life.together_nights = 0;
        rules.needs.life.death_by_age = vec![(0, 0)];
        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        let suitor = person(&mut w, 14, 5, 30, Sex::Male);
        set(&mut w, husband, |b| b.at = Pos::new(110, 5).centre());
        assert!(!w.unlink(wife, suitor), "not her spouse");
        assert!(w.unlink(wife, husband));
        assert!(!w.unlink(wife, husband), "undone once");
        assert_eq!(w.body(wife).unwrap().spouse, None);
        assert_eq!(w.body(husband).unwrap().spouse, Some(wife), "his own");
        let mut events = Vec::new();
        w.advance(w_day(), &rules, &mut events);
        assert_eq!(w.body(wife).unwrap().spouse, Some(suitor));
    }

    #[test]
    fn a_widower_by_belief_takes_his_second_wife_as_his_own() {
        let mut rules = fed_rules();
        rules.needs.life.death_by_age = vec![(0, 0)];
        let mut w = world();
        let husband = person(&mut w, 10, 5, 30, Sex::Male);
        let first = person(&mut w, 11, 5, 28, Sex::Female);
        let second = person(&mut w, 12, 5, 27, Sex::Female);
        wed(&mut w, husband, first);
        set(&mut w, second, |b| b.spouse = Some(husband));
        assert!(w.unlink(husband, first));
        assert_eq!(w.body(husband).unwrap().spouse, Some(second));
        assert_eq!(w.body(first).unwrap().spouse, Some(husband), "hers");
    }

    #[test]
    fn a_child_is_born_at_the_due_day_where_its_mother_stands_and_carried_by_her() {
        let rules = fed_rules();
        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        let there = Pos::new(40, 7);
        set(&mut w, wife, |b| b.at = there.centre());
        let mut events = Vec::new();
        w.step(&rules, &mut events);
        let today = w.today();
        set(&mut w, wife, |b| {
            b.pregnant = Some(Pregnancy {
                since_day: today,
                father: husband,
                father_names: Names::default(),
            });
        });
        // Three seasons of two days: six days; nothing before.
        w.advance(5 * w_day(), &rules, &mut events);
        assert!(born(&events).is_empty(), "{events:?}");
        w.advance(w_day(), &rules, &mut events);
        let births = born(&events);
        assert_eq!(births.len(), 1);
        let (child, mother, father, at) = births[0];
        assert_eq!((mother, father, at), (wife, husband, there));
        let infant = w.body(child).unwrap();
        assert_eq!(infant.carried_by, Some(wife));
        assert_eq!(infant.pos(), there);
        assert_eq!((infant.mother, infant.father), (Some(wife), Some(husband)));
        assert_eq!(w.age_milli(infant), 0);
        assert!(w.is_infant(infant, &rules));
        let mum = w.body(wife).unwrap();
        assert_eq!(mum.pregnant, None);
        assert_eq!(mum.carrying_g, 3500, "born at 3.5 kg");
        assert_eq!(
            mum.condition.burn_permille,
            mum.condition.size_permille * 125 / 100,
            "nursing now"
        );
        assert_eq!(deaths(&events), Vec::new(), "she lives");
    }

    #[test]
    fn the_contents_share_of_the_newborn_are_boys_the_same_ones_every_run() {
        let mut rules = fed_rules();
        rules.needs.life.childbirth_death_percent = 0;
        rules.needs.life.death_by_age = vec![(0, 0)];
        assert_eq!(rules.needs.life.boys_percent, 51);
        let run = || {
            let mut w = world();
            let father = person(&mut w, 1, 1, 30, Sex::Male);
            for i in 0..300 {
                let mother = person(&mut w, i % 100 + 2, i / 100 * 4 + 2, 25, Sex::Female);
                set(&mut w, mother, |b| {
                    b.pregnant = Some(Pregnancy {
                        since_day: 0,
                        father,
                        father_names: Names::default(),
                    });
                });
            }
            let mut events = Vec::new();
            w.advance(6 * w_day() + 1, &rules, &mut events);
            born(&events)
                .iter()
                .map(|&(child, ..)| w.body(child).unwrap().sex)
                .collect::<Vec<_>>()
        };
        let first = run();
        assert_eq!(first.len(), 300);
        let boys = first.iter().filter(|&&s| s == Sex::Male).count();
        assert!(
            (120..=186).contains(&boys),
            "{boys} boys of 300, about 51 % expected"
        );
        assert_eq!(first, run(), "fixed by the seed, the mother and the day");
    }

    #[test]
    fn a_mother_may_die_in_childbirth_and_her_infant_lies_where_she_died() {
        let mut rules = fed_rules();
        rules.needs.life.childbirth_death_percent = 100;
        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        let aunt = person(&mut w, 15, 5, 30, Sex::Female);
        set(&mut w, wife, |b| {
            b.pregnant = Some(Pregnancy {
                since_day: 0,
                father: husband,
                father_names: Names::default(),
            });
        });
        let mut events = Vec::new();
        w.advance(6 * w_day() + 1, &rules, &mut events);
        let births = born(&events);
        assert_eq!(births.len(), 1);
        assert_eq!(deaths(&events), vec![(wife, Death::Childbirth)]);
        let birth = events
            .iter()
            .position(|e| matches!(e, Event::BodyBorn { .. }))
            .unwrap();
        let death = events
            .iter()
            .position(|e| matches!(e, Event::BodyDied { .. }))
            .unwrap();
        assert!(birth < death, "born, then she dies");
        assert!(w.body(wife).is_none());
        let infant = w.body(births[0].0).unwrap();
        assert_eq!(
            infant.carried_by, None,
            "given to nobody, not even {aunt:?}"
        );
        assert_eq!(
            infant.mother,
            Some(wife),
            "the dead mother is still its mother"
        );
        assert_eq!(
            w.body(husband).unwrap().spouse,
            Some(wife),
            "widowed only once he learns it"
        );
    }

    #[test]
    fn the_death_curve_runs_straight_between_the_contents_points() {
        let life: Life = fed_rules().needs.life;
        for (age_milli, permille) in [
            (0, 150),
            (500, 100),
            (1000, 50),
            (4000, 50),
            (4500, 30),
            (5000, 10),
            (20_000, 10),
            (39_500, 15),
            (47_000, 20),
            (62_000, 50),
            (69_500, 100),
            (70_000, 150),
            (90_000, 150),
        ] {
            assert_eq!(
                life.death_permille_per_year(age_milli),
                permille,
                "at {age_milli} thousandths of a year"
            );
        }
        assert_eq!(
            life.death_ppm_per_day(0, 50),
            3000,
            "150 ‰ a year over 50 days"
        );
        assert_eq!(
            life.death_ppm_per_day(0, 100),
            1500,
            "a longer year, the same a year"
        );
        assert!(!life.is_fertile(15_999) && life.is_fertile(16_000));
        assert!(life.is_fertile(42_999) && !life.is_fertile(43_000));
        assert!(!life.mates(15_999) && life.mates(16_000));
        assert!(life.mates(50_999) && !life.mates(51_000));
        assert_eq!(Life::default().death_permille_per_year(70_000), 0);
    }

    #[test]
    fn bodies_draw_their_death_daily_at_their_own_hour_with_the_years_chance_over_its_days() {
        let rules = deadly_rules();
        let mut w = world();
        let men: Vec<BodyId> = (0..800)
            .map(|i| person(&mut w, i % 100 + 2, i / 100 + 2, 30, Sex::Male))
            .collect();
        let mut hours = BTreeSet::new();
        let mut dead = 0;
        for _ in 0..w_day() {
            let mut events = Vec::new();
            w.step(&rules, &mut events);
            let hour = w.time().tick_of_day;
            for (body, cause) in deaths(&events) {
                assert_eq!(cause, Death::Illness);
                assert_eq!(w.own_hour(body), hour, "at its own hour");
                hours.insert(hour);
                dead += 1;
            }
        }
        assert!(hours.len() > 1, "spread over the day, not stacked at dawn");
        assert!(
            (70..=130).contains(&dead),
            "{dead} of 800 dead in a day at 1000 ‰ a year of 8 days: 12.5 % expected"
        );
        assert_eq!(w.bodies.len(), men.len() - dead);
    }

    #[test]
    fn a_body_dies_of_illness_before_the_contents_old_age_and_of_old_age_from_it() {
        let rules = deadly_rules();
        let mut w = world();
        let young = person(&mut w, 10, 5, 30, Sex::Male);
        let old = person(&mut w, 20, 5, 70, Sex::Female);
        let mut events = Vec::new();
        w.advance(100 * w_day(), &rules, &mut events);
        let died = deaths(&events);
        assert!(died.contains(&(young, Death::Illness)), "{died:?}");
        assert!(died.contains(&(old, Death::OldAge)), "{died:?}");
    }

    #[test]
    fn a_body_takes_the_nearest_unwed_body_of_the_other_sex_barring_its_kin() {
        let mut rules = fed_rules();
        // At once, at the body's hour: the courting is the next test's.
        rules.needs.life.together_nights = 0;
        let mut w = world();
        let her = person(&mut w, 10, 5, 25, Sex::Female);
        let brother = person(&mut w, 11, 5, 23, Sex::Male);
        let father = person(&mut w, 12, 5, 55, Sex::Male);
        let son = person(&mut w, 13, 5, 16, Sex::Male);
        let married = person(&mut w, 14, 5, 30, Sex::Male);
        let boy = person(&mut w, 15, 5, 15, Sex::Male);
        let half_brother = person(&mut w, 16, 5, 20, Sex::Male);
        let old = person(&mut w, 17, 5, 51, Sex::Male);
        let near = person(&mut w, 20, 5, 30, Sex::Male);
        let far = person(&mut w, 30, 5, 30, Sex::Male);
        let too_far = person(&mut w, 110, 5, 30, Sex::Male);
        let mother = BodyId(900);
        set(&mut w, her, |b| {
            (b.mother, b.father) = (Some(mother), Some(father));
        });
        set(&mut w, brother, |b| {
            (b.mother, b.father) = (Some(mother), Some(father));
        });
        set(&mut w, half_brother, |b| b.father = Some(father));
        set(&mut w, son, |b| b.mother = Some(her));
        set(&mut w, married, |b| b.spouse = Some(BodyId(901)));
        let mut events = Vec::new();
        w.advance(w_day(), &rules, &mut events);
        let coupled: Vec<(BodyId, BodyId)> = events
            .iter()
            .filter_map(|e| match e {
                Event::Coupled { a, b } => Some((*a, *b)),
                _ => None,
            })
            .collect();
        assert_eq!(coupled.len(), 1, "{coupled:?}");
        let (a, b) = coupled[0];
        assert_eq!(BTreeSet::from([a, b]), BTreeSet::from([her, near]));
        assert_eq!(w.body(her).unwrap().spouse, Some(near));
        assert_eq!(w.body(near).unwrap().spouse, Some(her));
        for single in [brother, father, son, boy, half_brother, old, far, too_far] {
            assert_eq!(w.body(single).unwrap().spouse, None, "{single:?}");
        }
        assert_eq!(w.body(married).unwrap().spouse, Some(BodyId(901)));
        // Widowed once she learns it (amended 1 December 2026), she takes
        // the next nearest; a hundred tiles is too far.
        w.die(near, Death::Starved, &rules, &mut events);
        assert_eq!(w.body(her).unwrap().spouse, Some(near), "not known yet");
        w.widow(her);
        assert_eq!(w.body(her).unwrap().spouse, None);
        w.advance(w_day(), &rules, &mut events);
        assert_eq!(w.body(her).unwrap().spouse, Some(far));
        w.die(far, Death::Starved, &rules, &mut events);
        w.widow(her);
        w.advance(w_day(), &rules, &mut events);
        assert_eq!(w.body(her).unwrap().spouse, None, "{too_far:?} is too far");
    }

    #[test]
    fn with_life_off_nobody_is_born_couples_or_dies_of_anything_but_want() {
        let mut rules = deadly_rules();
        certain(&mut rules);
        rules.needs.life.childbirth_death_percent = 100;
        let mut w = world_with(false);
        assert!(!w.life());
        let (wife, husband) = couple_of(&mut w);
        let since = Pregnancy {
            since_day: 0,
            father: husband,
            father_names: Names::default(),
        };
        set(&mut w, wife, |b| b.pregnant = Some(since));
        let bachelor = person(&mut w, 20, 5, 30, Sex::Male);
        let maid = person(&mut w, 21, 5, 25, Sex::Female);
        let old = person(&mut w, 22, 5, 80, Sex::Male);
        let mut events = Vec::new();
        // Three years: every season's draw, a dozen due days, a thousand
        // death draws at a certain year's chance.
        w.advance(24 * w_day(), &rules, &mut events);
        assert!(
            !events.iter().any(|e| matches!(
                e,
                Event::BodyBorn { .. } | Event::PregnancyLost { .. } | Event::Coupled { .. }
            )),
            "{events:?}"
        );
        assert_eq!(deaths(&events), Vec::new());
        assert_eq!(w.bodies.len(), 5);
        assert_eq!(
            pregnancy(&w, wife),
            Some(since),
            "kept, never brought to term"
        );
        assert_eq!(
            w.body(wife).unwrap().condition.burn_permille,
            w.body(wife).unwrap().condition.size_permille,
            "nor does the pregnancy weigh"
        );
        for single in [bachelor, maid, old] {
            assert_eq!(w.body(single).unwrap().spouse, None);
        }
    }

    #[test]
    fn kin_and_the_life_switch_survive_a_snapshot() {
        let mut w = world();
        let (wife, husband) = couple_of(&mut w);
        let child = person(&mut w, 10, 5, 3, Sex::Female);
        set(&mut w, child, |b| {
            (b.mother, b.father) = (Some(wife), Some(husband));
        });
        set(&mut w, wife, |b| {
            b.pregnant = Some(Pregnancy {
                since_day: 2,
                father: husband,
                father_names: Names::default(),
            });
        });
        let json = serde_json::to_string(&w).unwrap();
        let back: World = serde_json::from_str(&json).unwrap();
        assert!(back.life());
        let kin = |w: &World, id: BodyId| {
            let b = w.body(id).unwrap();
            (b.mother, b.father, b.spouse, b.pregnant)
        };
        for id in [wife, husband, child] {
            assert_eq!(kin(&back, id), kin(&w, id), "{id:?}");
        }
        assert_eq!(kin(&back, wife).3.map(|p| p.since_day), Some(2));
        // A world saved before the rule (format 15): no kin, the rule off.
        let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
        old.as_object_mut().unwrap().remove("life");
        for body in old["bodies"].as_array_mut().unwrap() {
            let body = body.as_object_mut().unwrap();
            for field in ["mother", "father", "spouse", "pregnant"] {
                body.remove(field);
            }
        }
        let before: World = serde_json::from_value(old).unwrap();
        assert!(!before.life());
        assert_eq!(kin(&before, child), (None, None, None, None));
    }

    /// The vivarium's departure (lot 3 C): `couple_all` pairs every unwed
    /// body of the mating years at once by the daily rule, kin barred, and
    /// `set_parents` gives a child its mother and father; a body is never
    /// its own parent. With life off, nobody is coupled.
    #[test]
    fn the_departure_couples_everyone_at_once_and_gives_children_parents() {
        let rules = fed_rules();
        let mut w = world();
        let wife = person(&mut w, 10, 5, 25, Sex::Female);
        let husband = person(&mut w, 12, 5, 27, Sex::Male);
        let maid = person(&mut w, 20, 5, 19, Sex::Female);
        let boy = person(&mut w, 11, 5, 7, Sex::Male);
        let mut events = Vec::new();
        w.couple_all(&rules, &mut events);
        let coupled: Vec<(BodyId, BodyId)> = events
            .iter()
            .filter_map(|e| match e {
                Event::Coupled { a, b } => Some((*a, *b)),
                _ => None,
            })
            .collect();
        assert_eq!(
            coupled,
            vec![(wife, husband)],
            "one pair, the nearest; the boy too young, the maid left alone"
        );
        assert_eq!(w.body(maid).unwrap().spouse(), None);
        w.set_parents(boy, Some(wife), Some(husband));
        let child = w.body(boy).unwrap();
        assert_eq!(
            (child.mother(), child.father()),
            (Some(wife), Some(husband))
        );
        w.set_parents(boy, Some(boy), None);
        assert_eq!(w.body(boy).unwrap().mother(), None, "never its own parent");
        let mut off = world_with(false);
        let a = person(&mut off, 10, 5, 25, Sex::Female);
        person(&mut off, 12, 5, 27, Sex::Male);
        let mut events = Vec::new();
        off.couple_all(&rules, &mut events);
        assert!(events.is_empty() && off.body(a).unwrap().spouse().is_none());
    }

    /// The start with an age pyramid (the life lot, 25 November 2026):
    /// `wed_at_start` weds a planned couple whatever their ages and
    /// distance, never two of one sex, kin or one already wed;
    /// `set_pregnant` sets a woman with child, born at her due day.
    #[test]
    fn the_pyramid_start_weds_its_couples_and_sets_women_with_child() {
        let rules = fed_rules();
        let mut w = world();
        let old_wife = person(&mut w, 10, 5, 63, Sex::Female);
        let old_man = person(&mut w, 100, 5, 67, Sex::Male);
        let daughter = person(&mut w, 11, 5, 30, Sex::Female);
        let man = person(&mut w, 12, 5, 33, Sex::Male);
        w.set_parents(daughter, Some(old_wife), Some(old_man));
        let mut events = Vec::new();
        assert!(
            w.wed_at_start(old_wife, old_man, &mut events),
            "past fifty, far apart"
        );
        assert!(
            !w.wed_at_start(daughter, old_man, &mut events),
            "kin, and he is wed"
        );
        assert!(!w.wed_at_start(daughter, daughter, &mut events));
        assert!(!w.wed_at_start(daughter, old_wife, &mut events), "one sex");
        assert!(w.wed_at_start(man, daughter, &mut events));
        assert_eq!(
            events,
            vec![
                Event::Coupled {
                    a: old_wife,
                    b: old_man
                },
                Event::Coupled {
                    a: man,
                    b: daughter
                }
            ]
        );
        // With child since two days before the world: due on day 4 of a
        // six-day pregnancy, the father her husband.
        assert!(!w.set_pregnant(man, -2, daughter), "not a woman");
        assert!(w.set_pregnant(daughter, -2, man));
        assert!(!w.set_pregnant(daughter, 0, man), "already with child");
        let mut events = Vec::new();
        let day = w.calendar().ticks_per_day();
        for _ in 0..day * 5 {
            w.step(&rules, &mut events);
        }
        let born: Vec<(BodyId, i64)> = w
            .bodies()
            .iter()
            .filter(|b| b.mother() == Some(daughter))
            .map(|b| (b.father().unwrap(), b.born_day()))
            .collect();
        assert_eq!(born, vec![(man, 4)]);
    }
}
