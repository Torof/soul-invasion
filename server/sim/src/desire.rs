//! The body's desire and the act for two (the appreciation's lot 4a, 24
//! December 2026; the card
//! `content/ai-reserve/review/plan/cerveau/appreciation-etude-globale-2026-12-24.md`,
//! « Lot 4 : point d'arrêt »; the project lead: « ça peut être comme une
//! loi en dessous, c'est l'attirance sexuelle et l'envie de sexe avec une
//! personne. Donc ça sera toujours implicite, on ne veut pas de visuel, on
//! ne veut pas que ça soit dit à haute voix »).
//!
//! **The body's signal.** Not a hunger: abstinence creates no need of the
//! tissues (Beach 1956). A body holds a **readiness** by its physiology
//! ([`World::readiness_permille`]: its innate strength, its age, the
//! energy it has to spare, no illness showing, nursing) and the **calm**
//! of its last act, which fades ([`World::calm_permille`]); a person
//! perceived or remembered wakes what is left (the incentive model, Singer
//! and Toates 1987; Toates 2009): that is the brain's
//! ([`crate::brain`]), nothing here names anyone.
//!
//! **Its traits** ([`Traits`]), drawn at birth from the life's dice and
//! its id, never stored: its strength, and which sexes wake it
//! ([`Toward`]). In this lot every body is woken by the other sex: the
//! shares are drawn at lot 7, when the world stops marrying (a written
//! couple left without the act by a draw would be an artefact of our own
//! written marriage); only [`World::desire_traits`]'s draw changes then.
//!
//! **The act for two** ([`crate::Intention::Embrace`]), in the world's own
//! terms: two grown bodies, awake, within reach, each turned to the
//! other. **The world checks neither sex, nor desire, nor marriage** (the
//! project lead, 24 December 2026: the wish for a child must be able to
//! pass the body's attraction): anyone may weigh it with anyone who
//! agrees. The direction is read at one place only: whether the act calms
//! that body (`World::embraces_end`). **The line of the grown
//! (`desire.from_years`) is a line of ours**, named: the act does not
//! exist under it. Turning to another is perceived by that one alone
//! ([`Event::EmbraceAsked`]); not answering is the refusal, and the world
//! says nothing of it. Any other order withdraws it, or cuts the act
//! under way, which then gives nothing.
//!
//! **Nothing shown, nothing said**: no client asks the act nor is told of
//! it (two bodies stand side by side); the vivarium's report counts.
//!
//! **What the act leaves**: the moment of a body's last act that calmed
//! it, and in a woman's body what a man's act left
//! ([`crate::life::Seed`]), both stored (29 December 2026, D73 amended).
//!
//! **The child comes from the act** (lot 3, 29 December 2026, D49
//! amended): a woman conceives at a dawn of her body's window after an
//! act with a man made to its end, by her own body's draw
//! ([`crate::life`]); he is the father. Before, the world's written
//! spouse within reach.

use crate::content::{Content, Sex};
use crate::r#gen::scatter::{self, purpose};
use crate::{Body, BodyId, Event, Intention, Pos, World};

/// Which sexes wake a body's desire: a trait of its body, for life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toward {
    /// The other sex.
    Other,
    /// Both.
    Both,
    /// Its own.
    Same,
}

impl Toward {
    /// Whether a body of sex `other` wakes one of sex `own`.
    #[must_use]
    pub fn wakes(self, own: Sex, other: Sex) -> bool {
        match self {
            Toward::Other => own != other,
            Toward::Both => true,
            Toward::Same => own == other,
        }
    }
}

/// A body's traits of desire, drawn at its birth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Traits {
    /// Its innate strength, per mille of the mean.
    pub strength_permille: u32,
    /// Which sexes wake it.
    pub toward: Toward,
}

/// An act for two under way: the two bodies, and the tick it ends at.
pub(crate) type Embracing = (BodyId, BodyId, u64);

impl World {
    /// The traits of desire of `body`, from the life's dice and its id.
    /// Its strength is drawn even within the content's span, the men's
    /// mean above the women's by the content's share of the draw's
    /// standard deviation. Everyone is woken by the other sex until lot 7
    /// draws the shares.
    #[must_use]
    pub fn desire_traits(&self, rules: &Content, body: &Body) -> Option<Traits> {
        let desire = rules.needs.desire.as_ref()?;
        let (low, high) = desire.strength_permille;
        let span = u64::from(high.saturating_sub(low));
        let roll = scatter::roll(
            self.life_dice(),
            purpose::DESIRE_STRENGTH,
            &[u64::from(body.id.0)],
        );
        let drawn = u64::from(low) + roll % (span + 1);
        // An even draw's standard deviation is its span over √12; each
        // sex's mean stands half the gap from the middle.
        let half_gap = span * 1000 / 3464 * u64::from(desire.sexes_apart_permille) / 1000 / 2;
        let strength = match body.sex {
            Sex::Male => drawn + half_gap,
            Sex::Female => drawn.saturating_sub(half_gap),
        };
        Some(Traits {
            strength_permille: u32::try_from(strength).unwrap_or(u32::MAX),
            toward: Toward::Other,
        })
    }

    /// Whether `body` is grown: the line of the act, a line of ours.
    #[must_use]
    pub fn is_grown(&self, rules: &Content, body: &Body) -> bool {
        rules
            .needs
            .desire
            .as_ref()
            .is_some_and(|d| d.grown(self.age_milli(body)))
    }

    /// What `body` is ready to desire, per mille of the mean's whole: its
    /// innate strength, by its age (none before it is grown), by the
    /// energy it has to spare as its fertility reads it (none when weak),
    /// none while an illness shows, lowered while it nurses an infant.
    #[must_use]
    pub fn readiness_permille(&self, rules: &Content, body: &Body) -> u32 {
        let (Some(desire), Some(traits)) =
            (rules.needs.desire.as_ref(), self.desire_traits(rules, body))
        else {
            return 0;
        };
        let needs = &rules.needs;
        let c = &body.condition;
        if c.vitality.points() == 0 || c.is_weak(needs) || c.showing().is_some() {
            return 0;
        }
        let age = desire.by_age(self.age_milli(body));
        if age == 0 {
            return 0;
        }
        let top = needs.life.conceive_chance(i64::MAX).max(1);
        let energy = needs.life.conceive_chance(body.reserve_gain_percent(needs)) * 1000 / top;
        let energy = if needs.life.conceive_chance(i64::MAX) == 0 {
            1000
        } else {
            energy
        };
        let nursing =
            body.sex == Sex::Female && self.bodies.iter().any(|b| b.carried_by == Some(body.id));
        let nursing = if nursing {
            u64::from(desire.nursing_permille)
        } else {
            1000
        };
        let ready =
            u64::from(traits.strength_permille) * age / 1000 * energy / 1000 * nursing / 1000;
        u32::try_from(ready).unwrap_or(u32::MAX)
    }

    /// The calm its last act left `body`, per mille: whole for its body's
    /// time at nil (a man's by his age; none established for a woman),
    /// then gone in a straight line over the content's minutes of return
    /// (the shape: a simplification, named).
    #[must_use]
    pub fn calm_permille(&self, rules: &Content, body: &Body) -> u32 {
        let (Some(desire), Some(at)) = (rules.needs.desire.as_ref(), body.embraced_tick) else {
            return 0;
        };
        // The body's minutes in ticks, a minute at least a tick.
        let per_day = self.calendar.ticks_per_day();
        let ticks = |minutes: u64| (minutes * per_day / 1_440).max(1);
        let nil = desire.nil_minutes(body.sex, self.age_milli(body));
        let nil = if nil == 0 { 0 } else { ticks(nil) };
        let fade = ticks(u64::from(desire.return_minutes));
        let since = self.tick.0.saturating_sub(at).saturating_sub(nil);
        u32::try_from(1000 - since.min(fade) * 1000 / fade).unwrap_or(0)
    }

    /// The desire a person may wake in `body` now, per mille: what it is
    /// ready for, less the calm of its last act.
    #[must_use]
    pub fn desire_permille(&self, rules: &Content, body: &Body) -> u32 {
        let ready = u64::from(self.readiness_permille(rules, body));
        let calm = u64::from(self.calm_permille(rules, body));
        u32::try_from(ready * (1000 - calm) / 1000).unwrap_or(u32::MAX)
    }

    /// Whether `a` and `b` are direct kin by the world's own lineage, both
    /// ways: parent and child, grandparent and grandchild, brothers and
    /// sisters (one shared parent is enough).
    ///
    /// PROVISIONAL, named (D73), the project lead, 24 December 2026: a
    /// WRITTEN rule, said as such, to be replaced by what a brain makes
    /// of those it grew up with. His words: « pour l'instant, on va la
    /// laisser en règle écrite, ça sera très bien. C'est pas de lien
    /// sexuel entre parents directs. Frères et sœurs, parents, enfants,
    /// grands-parents, petits-enfants, c'est non. Le reste, bien sûr que
    /// ça peut être envisageable, sans problème. Cousin, et autres, c'est
    /// ok. »
    ///
    /// Simplified, said: a grandparent is found through the parent's own
    /// record, kept while that parent lives and among the last fallen
    /// ([`World::fallen`]); the founders' kin are what the departure gave
    /// them ([`World::set_parents`]).
    #[must_use]
    pub fn direct_kin(&self, a: BodyId, b: BodyId) -> bool {
        let parents = |id: BodyId| {
            let body = self.body(id).or_else(|| self.fallen(id));
            [body.and_then(Body::mother), body.and_then(Body::father)]
        };
        let (of_a, of_b) = (parents(a), parents(b));
        let has = |set: [Option<BodyId>; 2], who: BodyId| set.contains(&Some(who));
        let shared = of_a.iter().flatten().any(|&p| has(of_b, p));
        let grand = |set: [Option<BodyId>; 2], who: BodyId| {
            set.iter().flatten().any(|&p| has(parents(p), who))
        };
        a != b && (has(of_a, b) || has(of_b, a) || shared || grand(of_a, b) || grand(of_b, a))
    }

    /// [`crate::Intention::Embrace`]: `id` turns to `other` for the act
    /// for two. Two grown bodies, awake, neither carried, within reach:
    /// nothing else is asked (neither sex, nor desire, nor marriage),
    /// but that they are not direct kin (PROVISIONAL, a written rule,
    /// [`World::direct_kin`]).
    /// It stands where it is, a walk under way ended (24 December 2026:
    /// before, one who turned to a person as it walked walked on).
    /// The other turned to it already, the act begins; else the other
    /// perceives it. Refused without a word otherwise.
    pub(crate) fn embrace(
        &mut self,
        id: BodyId,
        other: BodyId,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        let Some(desire) = rules.needs.desire.as_ref() else {
            return;
        };
        let (Some(a), Some(b)) = (self.index_of(id), self.index_of(other)) else {
            return;
        };
        let fit = |w: &World, i: usize| {
            let body = &w.bodies[i];
            w.is_grown(rules, body) && !body.condition.asleep && body.carried_by.is_none()
        };
        let (pa, pb) = (self.bodies[a].pos(), self.bodies[b].pos());
        if a == b
            || self.direct_kin(id, other)
            || !fit(self, a)
            || !fit(self, b)
            || (pa.x - pb.x).abs() > 1
            || (pa.y - pb.y).abs() > 1
        {
            return;
        }
        if self.embracing.iter().any(|&(x, y, _)| x == id || y == id) {
            return;
        }
        // Turned to a person, a body stands: its walk under way ends
        // where it is, as when it lies down.
        let body = &mut self.bodies[a];
        if !body.route.is_empty() {
            body.forget_way();
            body.route.clear();
            events.push(Event::BodyStopped {
                body: id,
                at: body.at,
            });
        }
        self.bodies[a].asks = Some(other);
        if self.bodies[b].asks == Some(id) {
            // The act is held lying (30 December 2026): no tile for
            // each, it does not begin, and `id` stays turned.
            if !self.lie_for_the_act(b, a, rules, events) {
                return;
            }
            let ticks =
                u64::from(desire.act_minutes) * (self.calendar.ticks_per_day() / 1_440).max(1);
            self.embracing.push((id, other, self.tick.0 + ticks));
            self.bodies[a].acting = true;
            self.bodies[b].acting = true;
        } else {
            events.push(Event::EmbraceAsked {
                body: id,
                of: other,
            });
        }
    }

    /// The act for two is held lying, each on its own tile, on the spot
    /// where they are (a law of the world, 30 December 2026, D73; it
    /// awaits the project lead's yes): where the act begins the two at
    /// `first` and `second` lie down, as any lying down under the waking
    /// law ([`World::stir`], D70), without the founders' kit fire of an
    /// order to sleep. One already lying stays as it lies.
    ///
    /// One lying body a tile (D70) holds here too: a body whose tile is
    /// taken by another who lies (a third, or the other of the two when
    /// both stand on one tile) lies on the free tile nearest its own
    /// among those within reach of the other (one tile, the reach the
    /// act asks), a step of a metre the world makes for it (a
    /// simplification, said). `first`, turned before, is laid first.
    /// `false`, and nothing done, when one of the two has no such tile:
    /// the act does not begin.
    fn lie_for_the_act(
        &mut self,
        first: usize,
        second: usize,
        rules: &Content,
        events: &mut Vec<Event>,
    ) -> bool {
        let one_a_tile = rules.needs.place.is_some();
        let trunks = self.trunks();
        let open = |w: &World, p: Pos| {
            w.map
                .get(p)
                .is_some_and(|t| rules.movement.cost(t).is_some())
                && !trunks.blocks(p)
        };
        // The tile `index` lies on, the other lying (or to lie) on `by`.
        let tile = |w: &World, index: usize, by: Pos, held: Option<Pos>| {
            let (body, at) = (&w.bodies[index], w.bodies[index].pos());
            let free = |p: Pos| held != Some(p) && w.lying_on(p, body.id).is_none();
            if body.lying || !one_a_tile || free(at) {
                return Some(at);
            }
            (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| Pos::new(by.x + dx, by.y + dy)))
                .filter(|&p| p != by && open(w, p) && free(p))
                .min_by_key(|p| (p.x.abs_diff(at.x).max(p.y.abs_diff(at.y)), p.y, p.x))
        };
        let other_at = self.bodies[second].pos();
        let Some(one) = tile(self, first, other_at, None) else {
            return false;
        };
        let Some(two) = tile(self, second, one, Some(one)) else {
            return false;
        };
        for (index, to) in [(first, one), (second, two)] {
            if self.bodies[index].lying {
                continue;
            }
            let body = &mut self.bodies[index];
            let (id, from) = (body.id, body.pos());
            body.forget_way();
            body.route.clear();
            if to != from {
                body.at = to.centre();
                if to.chunk() != from.chunk() {
                    self.leave_chunk(id, from.chunk());
                    self.enter_chunk(id, to.chunk());
                }
                events.push(Event::BodyStopped {
                    body: id,
                    at: self.bodies[index].at,
                });
            }
            // Lying down stirs those asleep near it (D70).
            self.stir(index, from, rules, events);
            self.bodies[index].lying = true;
        }
        true
    }

    /// Sleep cuts the act (30 December 2026): a body lying may fall
    /// asleep during it ([`World::fare`]), and the world holds no act
    /// with a sleeper. It ends there for both as an act cut by another
    /// order ([`World::embrace_cut`]): neither turned any more, nothing
    /// calmed, no seed, no [`Event::Embraced`]; told as
    /// [`Event::EmbraceCut`], which the vivarium counts.
    pub(crate) fn embraces_cut_by_sleep(&mut self, events: &mut Vec<Event>) {
        let asleep = |w: &World, id: BodyId| w.body(id).is_none_or(|b| b.condition.asleep);
        let cut: Vec<Embracing> = self
            .embracing
            .iter()
            .copied()
            .filter(|&(a, b, _)| asleep(self, a) || asleep(self, b))
            .collect();
        // A sleeper is turned to nobody: lying, it may now fall asleep
        // turned to one who had not answered.
        for body in &mut self.bodies {
            if body.condition.asleep && body.asks.is_some() && !body.acting {
                body.asks = None;
            }
        }
        if cut.is_empty() {
            return;
        }
        self.embracing.retain(|e| !cut.contains(e));
        for (first, second, _) in cut {
            for id in [first, second] {
                if let Some(i) = self.index_of(id) {
                    self.bodies[i].asks = None;
                    self.bodies[i].acting = false;
                }
            }
            events.push(Event::EmbraceCut {
                body: first,
                with: second,
            });
        }
    }

    /// Any other order of a body withdraws its turning to another, and
    /// cuts its act under way, which gives nothing.
    pub(crate) fn embrace_cut(&mut self, intention: &Intention) {
        if matches!(intention, Intention::Embrace { .. }) {
            return;
        }
        let id = intention.body();
        if let Some(index) = self.index_of(id)
            && self.bodies[index].asks.take().is_some()
        {
            let cut: Vec<BodyId> = self
                .embracing
                .iter()
                .filter(|&&(a, b, _)| a == id || b == id)
                .flat_map(|&(a, b, _)| [a, b])
                .collect();
            self.embracing.retain(|&(a, b, _)| a != id && b != id);
            for body in cut {
                if let Some(i) = self.index_of(body) {
                    self.bodies[i].acting = false;
                }
            }
        }
    }

    /// The acts for two whose time is over: both still turned to each
    /// other, within reach, each body the other's sex wakes is calmed
    /// (the one place the direction is read), and both feel it
    /// ([`Event::Embraced`]).
    pub(crate) fn embraces_end(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let now = self.tick.0;
        let due: Vec<Embracing> = self
            .embracing
            .iter()
            .copied()
            .filter(|&(_, _, end)| end <= now)
            .collect();
        if due.is_empty() {
            return;
        }
        self.embracing.retain(|&(_, _, end)| end > now);
        for (first, second, _) in due {
            let (Some(a), Some(b)) = (self.index_of(first), self.index_of(second)) else {
                continue;
            };
            let (pa, pb) = (self.bodies[a].pos(), self.bodies[b].pos());
            let held = self.bodies[a].asks == Some(second)
                && self.bodies[b].asks == Some(first)
                && (pa.x - pb.x).abs() <= 1
                && (pa.y - pb.y).abs() <= 1;
            self.bodies[a].asks = None;
            self.bodies[b].asks = None;
            self.bodies[a].acting = false;
            self.bodies[b].acting = false;
            if !held {
                continue;
            }
            let calmed = |w: &World, i: usize, j: usize| {
                let (body, with) = (&w.bodies[i], &w.bodies[j]);
                w.desire_traits(rules, body)
                    .filter(|t| t.toward.wakes(body.sex, with.sex))
                    .map_or(0, |_| w.desire_permille(rules, body))
            };
            let felt = (calmed(self, a, b), calmed(self, b, a));
            if felt.0 > 0 {
                self.bodies[a].embraced_tick = Some(now);
            }
            if felt.1 > 0 {
                self.bodies[b].embraced_tick = Some(now);
            }
            // What the act of a man and a woman leaves in her body: the
            // one thing of it the direction of desire has no part in.
            for (she, he) in [(a, b), (b, a)] {
                if self.bodies[she].sex == Sex::Female && self.bodies[he].sex == Sex::Male {
                    self.bodies[she].seed = Some(crate::life::Seed {
                        man: self.bodies[he].id,
                        tick: now,
                        names: self.bodies[he].names,
                    });
                }
            }
            events.push(Event::Embraced {
                body: first,
                with: second,
                calmed: felt,
                at: pa,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Calendar, Intention, Map, Pos, Terrain};

    /// The content's needs, nothing burnt: fed bodies whose weight holds.
    fn rules() -> Content {
        let mut rules = Content::sample();
        rules.needs = ron::from_str(include_str!("../../../content/needs.ron")).unwrap();
        rules.needs.thirst_per_day = 0;
        rules.needs.cold_per_day_at_night = 0;
        rules.needs.hunger_per_day = 0;
        rules.needs.illness = None;
        rules
    }

    /// 1,440 ticks a journée (a tick a minute), eight journées an age year.
    fn world() -> World {
        let calendar = Calendar::new(1, 1_440).unwrap().with_cycle(8, 1).unwrap();
        World::empty(calendar, Map::filled(64, 16, Terrain::Grass))
    }

    fn person(w: &mut World, x: i32, years: u64, sex: Sex) -> BodyId {
        let id = w.spawn_body(Pos::new(x, 4));
        let year = u64::from(w.calendar().days_per_age_year());
        w.set_birth(id, years * year, sex);
        id
    }

    /// Both turn to the other, then the world runs `ticks`.
    fn both_ask(
        w: &mut World,
        rules: &Content,
        (a, b): (BodyId, BodyId),
        ticks: u64,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        w.queue(Intention::Embrace { body: a, other: b });
        w.queue(Intention::Embrace { body: b, other: a });
        for _ in 0..ticks {
            w.step(rules, &mut events);
        }
        events
    }

    fn acts(events: &[Event]) -> Vec<(BodyId, BodyId, (u32, u32))> {
        events
            .iter()
            .filter_map(|e| match *e {
                Event::Embraced {
                    body, with, calmed, ..
                } => Some((body, with, calmed)),
                _ => None,
            })
            .collect()
    }

    /// The world marries nobody (D49, amended 30 December 2026: a couple
    /// is what is observed), in a small world: two founder pairs and
    /// their grown children, all of one hearth and sleeping side by side
    /// (what wed them at the first dawn before), live a pregnancy; a body
    /// has no field for a spouse nor a courting (30 December 2026), and
    /// the grown children's act still gives its child.
    #[test]
    fn the_world_marries_nobody_and_acts_and_births_still_happen() {
        let mut rules = rules();
        rules.needs.life.conceive_percent_by_gain = vec![(0, 100)];
        rules.needs.life.death_by_age = vec![(0, 0)];
        rules.needs.life.childbirth_death_percent = 0;
        let mut w = world();
        w.set_life(true);
        let (mother, father) = (
            person(&mut w, 4, 40, Sex::Female),
            person(&mut w, 5, 42, Sex::Male),
        );
        let (her_mother, her_father) = (
            person(&mut w, 8, 41, Sex::Female),
            person(&mut w, 9, 43, Sex::Male),
        );
        let son = person(&mut w, 6, 20, Sex::Male);
        let daughter = person(&mut w, 7, 19, Sex::Female);
        w.set_parents(son, Some(mother), Some(father));
        w.set_parents(daughter, Some(her_mother), Some(her_father));
        let all = [mother, father, her_mother, her_father, son, daughter];
        w.set_homes(all.map(|id| (id, Pos::new(6, 4))));
        let minutes = u64::from(rules.needs.desire.as_ref().unwrap().act_minutes) + 2;
        let mut events = both_ask(&mut w, &rules, (daughter, son), minutes);
        assert_eq!(acts(&events).len(), 1, "{events:?}");
        let days = u64::from(rules.needs.life.pregnancy_quarters) * 2 + 2;
        for _ in 0..days {
            for _ in 0..1_440 {
                w.step(&rules, &mut events);
            }
        }
        let born: Vec<(BodyId, BodyId)> = events
            .iter()
            .filter_map(|e| match *e {
                Event::BodyBorn { mother, father, .. } => Some((mother, father)),
                _ => None,
            })
            .collect();
        assert_eq!(born, vec![(daughter, son)], "one child, the act's");
        assert_eq!(w.bodies().len(), 7);
    }

    /// The act for two is held lying (30 December 2026, D73), the law in
    /// a small world: two who hold the act at dusk both lie during it,
    /// each on its own tile, and read turned to someone; at its end both
    /// lie on; ordered to sleep they stay side by side where they lay;
    /// and of two others, one falling asleep ends the act for both,
    /// which gives nothing.
    #[test]
    fn the_act_is_held_lying_and_sleep_cuts_it() {
        use crate::brain::Shown;
        let rules = rules();
        let mut w = world();
        let (woman, man) = (
            person(&mut w, 5, 25, Sex::Female),
            person(&mut w, 4, 30, Sex::Male),
        );
        let (she, he) = (
            person(&mut w, 40, 25, Sex::Female),
            person(&mut w, 41, 27, Sex::Male),
        );
        let mut events = Vec::new();
        while !w.is_night(&rules) {
            w.step(&rules, &mut events);
        }
        // Rested, so that the body's law of sleep leaves the first two
        // awake through their act.
        for body in &mut w.bodies {
            body.condition.fatigue = crate::Gauge::at(0);
        }
        let minutes = u64::from(rules.needs.desire.as_ref().unwrap().act_minutes);
        let lying = |w: &World, id: BodyId| w.body(id).unwrap().is_lying();
        let at = |w: &World, id: BodyId| w.body(id).unwrap().pos();
        assert!(!lying(&w, woman) && !lying(&w, man));
        let began = both_ask(&mut w, &rules, (woman, man), 3);
        assert!(acts(&began).is_empty(), "the act is under way");
        for id in [woman, man] {
            assert!(lying(&w, id), "{id:?} lies during the act");
            assert_eq!(Shown::of(w.body(id).unwrap()), Shown::Turned);
        }
        assert_eq!(
            (at(&w, woman), at(&w, man)),
            (Pos::new(5, 4), Pos::new(4, 4))
        );
        // Turning to the other again, lying, gets neither up.
        let more = both_ask(&mut w, &rules, (woman, man), minutes);
        assert_eq!(acts(&more).len(), 1, "{more:?}");
        for id in [woman, man] {
            assert!(lying(&w, id), "{id:?} lies on at the act's end");
            assert_eq!(w.body(id).unwrap().turned_to(), None);
            assert!(!w.body(id).unwrap().condition().asleep);
            assert_eq!(Shown::of(w.body(id).unwrap()), Shown::Lying);
        }
        // Ordered to sleep, each stays where it lies, side by side.
        let mut events = Vec::new();
        w.queue(Intention::Sleep { body: woman });
        w.queue(Intention::Sleep { body: man });
        w.step(&rules, &mut events);
        assert!(lying(&w, woman) && lying(&w, man));
        assert_eq!(
            (at(&w, woman), at(&w, man)),
            (Pos::new(5, 4), Pos::new(4, 4))
        );
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::PlaceTaken { .. } | Event::BodyStopped { .. })),
            "{events:?}"
        );
        // Two others: he falls asleep during the act, which ends there
        // (exhausted, and the effort's part in the threshold of sleep
        // taken off so that sleep surely comes within the act's minutes).
        let mut rules = rules;
        rules.needs.sleep.as_mut().unwrap().toil_points = 0;
        let began = both_ask(&mut w, &rules, (she, he), 3);
        assert!(lying(&w, she) && lying(&w, he));
        assert!(acts(&began).is_empty(), "the act is under way");
        let his = w.index_of(he).unwrap();
        w.bodies[his].condition.fatigue = crate::Gauge::at(100);
        let mut events = Vec::new();
        for _ in 0..minutes + 2 {
            w.step(&rules, &mut events);
        }
        assert!(w.body(he).unwrap().condition().asleep);
        assert!(
            events.iter().any(
                |e| matches!(*e, Event::EmbraceCut { body, with } if (body, with) == (he, she))
            ),
            "the act is cut"
        );
        assert!(acts(&events).is_empty(), "a cut act is not an act held");
        assert_eq!(w.body(she).unwrap().seed(), None);
        assert_eq!(w.body(she).unwrap().turned_to(), None);
        assert_eq!(w.body(he).unwrap().turned_to(), None);
        assert!(lying(&w, she) && !w.body(she).unwrap().condition().asleep);
    }

    /// One lying body a tile holds for the act held lying (D70, 30
    /// December 2026): one of the two standing on the tile of a third who
    /// lies lies on the free tile nearest its own within reach of the
    /// other; with no such tile the act does not begin.
    #[test]
    fn a_tile_taken_by_a_third_who_lies_moves_the_act_or_refuses_it() {
        let rules = rules();
        assert!(rules.needs.place.is_some());
        let mut w = world();
        let third = person(&mut w, 4, 40, Sex::Male);
        let (woman, man) = (
            person(&mut w, 4, 25, Sex::Female),
            person(&mut w, 5, 30, Sex::Male),
        );
        let mut events = Vec::new();
        w.queue(Intention::Sleep { body: third });
        w.step(&rules, &mut events);
        assert!(w.body(third).unwrap().is_lying());
        both_ask(&mut w, &rules, (woman, man), 3);
        let at = |w: &World, id: BodyId| w.body(id).unwrap().pos();
        assert!(w.body(woman).unwrap().is_lying() && w.body(man).unwrap().is_lying());
        assert_eq!(at(&w, man), Pos::new(5, 4), "he lies where he stood");
        assert_eq!(at(&w, woman), Pos::new(4, 3), "a tile from hers, by him");
        assert_eq!(at(&w, third), Pos::new(4, 4));

        // Two tiles of ground, the third lying on one: no tile for her.
        let calendar = Calendar::new(1, 1_440).unwrap().with_cycle(8, 1).unwrap();
        let mut w = World::empty(calendar, Map::filled(2, 1, Terrain::Grass));
        let year = u64::from(w.calendar().days_per_age_year());
        let [third, woman, man] =
            [(0, Sex::Male), (0, Sex::Female), (1, Sex::Male)].map(|(x, sex)| {
                let id = w.spawn_body(Pos::new(x, 0));
                w.set_birth(id, 30 * year, sex);
                id
            });
        w.queue(Intention::Sleep { body: third });
        w.step(&rules, &mut events);
        let minutes = u64::from(rules.needs.desire.as_ref().unwrap().act_minutes) + 2;
        let events = both_ask(&mut w, &rules, (woman, man), minutes);
        assert!(acts(&events).is_empty(), "the act does not begin");
        assert!(!w.body(woman).unwrap().is_lying() && !w.body(man).unwrap().is_lying());
        assert_eq!(at(&w, woman), Pos::new(0, 0));
    }

    /// The child comes from the act (the appreciation's lot 3, 29
    /// December 2026), the law in a small world: a woman who made the act
    /// with a man conceives at a dawn of her body's window and bears his
    /// child, whoever else stands by her; one beside whom a man stands
    /// with no act bears none; an act of two women leaves nothing.
    #[test]
    fn the_child_comes_from_the_act_and_its_father_is_the_man_of_the_act() {
        let mut rules = rules();
        rules.needs.life.conceive_percent_by_gain = vec![(0, 100)];
        rules.needs.life.death_by_age = vec![(0, 0)];
        rules.needs.life.childbirth_death_percent = 0;
        let mut w = world();
        w.set_life(true);
        let (woman, man) = (
            person(&mut w, 5, 25, Sex::Female),
            person(&mut w, 4, 30, Sex::Male),
        );
        person(&mut w, 7, 27, Sex::Male);
        let wife = person(&mut w, 30, 25, Sex::Female);
        person(&mut w, 31, 27, Sex::Male);
        let (first, second) = (
            person(&mut w, 40, 25, Sex::Female),
            person(&mut w, 41, 25, Sex::Female),
        );
        let mut events = Vec::new();
        let minutes = u64::from(rules.needs.desire.as_ref().unwrap().act_minutes) + 2;
        events.extend(both_ask(&mut w, &rules, (woman, man), minutes));
        events.extend(both_ask(&mut w, &rules, (first, second), minutes));
        assert_eq!(acts(&events).len(), 2, "{events:?}");
        assert_eq!(w.body(woman).unwrap().seed().map(|s| s.man), Some(man));
        for id in [man, wife, first, second] {
            assert_eq!(w.body(id).unwrap().seed(), None, "{id:?}");
        }
        // Her own body's draw falls at the next dawn; the child is born
        // the content's quarters later, the man of the act its father.
        let days = u64::from(rules.needs.life.pregnancy_quarters) * 2 + 2;
        for _ in 0..days * 1_440 {
            w.step(&rules, &mut events);
        }
        let born: Vec<(BodyId, BodyId)> = events
            .iter()
            .filter_map(|e| match *e {
                Event::BodyBorn { mother, father, .. } => Some((mother, father)),
                _ => None,
            })
            .collect();
        assert_eq!(born, vec![(woman, man)], "one child, the act's");
        let child = w.bodies().iter().find(|b| b.mother() == Some(woman));
        assert_eq!(child.and_then(Body::father), Some(man));
        assert!(
            w.body(wife).unwrap().pregnant().is_none(),
            "no act, no child"
        );
    }

    /// The lot's laws together, on the world's side (the appreciation's
    /// lot 4a): a grown body's desire is its readiness, calmed by the act
    /// and coming back; the act is made by two who both turn to the other
    /// and stay so for its minutes; one who does not answer makes none.
    #[test]
    fn two_who_turn_to_each_other_make_the_act_and_their_desire_is_calmed_for_a_time() {
        let rules = rules();
        let desire = rules.needs.desire.clone().expect("the content's");
        let mut w = world();
        let (man, woman) = (
            person(&mut w, 4, 25, Sex::Male),
            person(&mut w, 5, 25, Sex::Female),
        );
        let felt = |w: &World, id| w.desire_permille(&rules, w.body(id).unwrap());
        let (his, hers) = (felt(&w, man), felt(&w, woman));
        assert!(his > 0 && hers > 0, "grown, fed: each body is ready");
        // He alone turns to her: she is told, nothing is made.
        let mut events = Vec::new();
        w.queue(Intention::Embrace {
            body: man,
            other: woman,
        });
        for _ in 0..u64::from(desire.act_minutes) * 3 {
            w.step(&rules, &mut events);
        }
        assert!(events.contains(&Event::EmbraceAsked {
            body: man,
            of: woman
        }));
        assert!(
            acts(&events).is_empty(),
            "one who does not answer makes none"
        );
        assert_eq!(felt(&w, man), his, "nothing calmed");
        // She answers: the act, its minutes later, calms what each felt.
        let events = both_ask(
            &mut w,
            &rules,
            (man, woman),
            u64::from(desire.act_minutes) + 2,
        );
        let made = acts(&events);
        assert_eq!(made.len(), 1, "{events:?}");
        let (_, _, calmed) = made[0];
        assert!(calmed == (his, hers) || calmed == (hers, his), "{calmed:?}");
        assert_eq!(felt(&w, man), 0, "calmed");
        assert_eq!(felt(&w, woman), 0, "calmed");
        // A man's body has a time at nil after the act; none is
        // established for a woman: hers comes back from the first minute.
        let mut events = Vec::new();
        let nil = desire.nil_minutes(Sex::Male, 25_000);
        assert!(nil >= 10 && desire.nil_minutes(Sex::Female, 25_000) == 0);
        for _ in 0..nil - 1 {
            w.step(&rules, &mut events);
        }
        assert_eq!(felt(&w, man), 0, "at nil");
        assert!(felt(&w, woman) > 0, "hers is coming back");
        // It comes back with time, whole after the content's minutes.
        for _ in 0..1_440 {
            w.step(&rules, &mut events);
        }
        let half = felt(&w, man);
        assert!(half > 0 && half < his, "{half} of {his}");
        for _ in 0..u64::from(desire.return_minutes) {
            w.step(&rules, &mut events);
        }
        // (Three journées older: its readiness by age has moved a hair.)
        assert!(felt(&w, man).abs_diff(his) < 10, "whole again");
    }

    /// The world's act checks neither sex nor desire nor marriage (the
    /// project lead's constraint, 24 December 2026): two men not wed, one
    /// just calmed, make it as any two; only the one whose body the other
    /// wakes is calmed by it.
    #[test]
    fn the_worlds_act_checks_neither_sex_nor_desire_nor_marriage() {
        let rules = rules();
        let desire = rules.needs.desire.clone().expect("the content's");
        let ticks = u64::from(desire.act_minutes) + 2;
        let mut w = world();
        let (first, second) = (
            person(&mut w, 4, 30, Sex::Male),
            person(&mut w, 5, 30, Sex::Male),
        );
        let made = acts(&both_ask(&mut w, &rules, (first, second), ticks));
        assert_eq!(made.len(), 1, "two men, not wed");
        assert_eq!(made[0].2, (0, 0), "woken by the other sex: nothing calmed");
        assert!(w.body(first).unwrap().embraced_tick.is_none());
        // With no desire left at all: made again.
        let (man, woman) = (
            person(&mut w, 10, 30, Sex::Male),
            person(&mut w, 11, 30, Sex::Female),
        );
        assert_eq!(
            acts(&both_ask(&mut w, &rules, (man, woman), ticks)).len(),
            1
        );
        assert_eq!(w.desire_permille(&rules, w.body(man).unwrap()), 0);
        assert_eq!(
            acts(&both_ask(&mut w, &rules, (man, woman), ticks)).len(),
            1
        );
    }

    /// PROVISIONAL, a written rule (D73; the project lead, 24 December
    /// 2026: « pas de lien sexuel entre parents directs »): the world
    /// makes no act between parent and child, grandparent and
    /// grandchild, brothers and sisters, a shared parent being enough,
    /// both ways; cousins make it.
    #[test]
    fn no_act_between_direct_kin_and_one_between_cousins() {
        let rules = rules();
        let ticks = u64::from(rules.needs.desire.as_ref().unwrap().act_minutes) + 2;
        let mut w = world();
        // Each pair stands side by side; those between them, further off.
        let mut x = 0;
        let mut next = |w: &mut World, sex: Sex| {
            x += 1;
            person(w, x, 30, sex)
        };
        let mut pair = |w: &mut World| (next(w, Sex::Female), next(w, Sex::Male));
        let mut tried = Vec::new();
        // Parent and child.
        let (a, b) = pair(&mut w);
        w.set_parents(a, None, Some(b));
        tried.push((a, b, true, "a parent and its child"));
        // Grandparent and grandchild.
        let (a, b) = pair(&mut w);
        let between = person(&mut w, 40, 50, Sex::Female);
        w.set_parents(between, None, Some(b));
        w.set_parents(a, Some(between), None);
        tried.push((a, b, true, "a grandparent and its grandchild"));
        // Brother and sister, and by one parent only.
        let (a, b) = pair(&mut w);
        let (mother, father) = (
            person(&mut w, 42, 50, Sex::Female),
            person(&mut w, 43, 50, Sex::Male),
        );
        w.set_parents(a, Some(mother), Some(father));
        w.set_parents(b, Some(mother), Some(father));
        tried.push((a, b, true, "brother and sister"));
        let (a, b) = pair(&mut w);
        let other = person(&mut w, 45, 50, Sex::Female);
        w.set_parents(a, Some(mother), Some(father));
        w.set_parents(b, Some(other), Some(father));
        tried.push((a, b, true, "brother and sister by one parent"));
        // Cousins, uncle and niece: the rest is untouched.
        let (a, b) = pair(&mut w);
        let (aunt, uncle) = (
            person(&mut w, 47, 50, Sex::Female),
            person(&mut w, 48, 50, Sex::Male),
        );
        w.set_parents(aunt, Some(mother), Some(father));
        w.set_parents(uncle, Some(mother), Some(father));
        w.set_parents(a, Some(aunt), None);
        w.set_parents(b, None, Some(uncle));
        tried.push((a, b, false, "cousins"));
        let (a, b) = pair(&mut w);
        w.set_parents(b, Some(mother), Some(father));
        w.set_parents(a, Some(aunt), None);
        tried.push((a, b, false, "uncle and niece"));
        for (a, b, kin, tie) in tried {
            assert_eq!(w.direct_kin(a, b), kin, "{tie}");
            assert_eq!(w.direct_kin(b, a), kin, "{tie}, the other way");
            let made = acts(&both_ask(&mut w, &rules, (a, b), ticks)).len();
            assert_eq!(made, usize::from(!kin), "{tie}");
        }
    }

    /// The act is an effort in the body (the project lead, 24 December
    /// 2026: « l'acte sexuel prend du sommeil, mais également de la
    /// fatigue… baisser l'énergie à chaque acte sexuel »): by the body's
    /// own law for an effort, it burns and tires as its minutes of
    /// gathering would, and the two are awake all along.
    #[test]
    fn the_act_burns_and_tires_the_body_as_an_effort_of_its_minutes() {
        let rules = rules();
        let desire = rules.needs.desire.clone().expect("the content's");
        let minutes = u64::from(desire.act_minutes);
        let mut w = world();
        let (man, woman) = (
            person(&mut w, 4, 25, Sex::Male),
            person(&mut w, 5, 25, Sex::Female),
        );
        let still = person(&mut w, 20, 25, Sex::Male);
        let made = acts(&both_ask(&mut w, &rules, (man, woman), minutes + 2));
        assert_eq!(made.len(), 1);
        let of = |id| w.body(id).unwrap().condition();
        // These rules burn nothing at rest: what he owes is the act's.
        let spent_kj = (of(man).deficit_j - of(still).deficit_j) / 1000;
        let size = u64::from(w.body(man).unwrap().condition().size_permille.min(1000));
        let law = u64::from(rules.needs.gather_kj_per_hour) * minutes * size / 60 / 1000;
        assert!(
            spent_kj.abs_diff(law) <= law / 10 + 1,
            "{spent_kj} kJ, {law} by the law"
        );
        assert!(law > 100, "some 155 kJ an act for a grown body");
        assert!(of(man).tiredness.0 > of(still).tiredness.0, "it tires");
        assert!(!of(man).asleep && !of(woman).asleep, "awake");
    }

    /// The line of ours (`from_years`): under it a body neither desires
    /// nor is taken into the act, whoever asks.
    #[test]
    fn under_the_line_of_ours_a_body_neither_desires_nor_makes_the_act() {
        let rules = rules();
        let desire = rules.needs.desire.clone().expect("the content's");
        let ticks = u64::from(desire.act_minutes) + 2;
        let mut w = world();
        let under = u64::from(desire.from_years) - 1;
        let (young, grown) = (
            person(&mut w, 4, under, Sex::Female),
            person(&mut w, 5, 25, Sex::Male),
        );
        assert_eq!(w.desire_permille(&rules, w.body(young).unwrap()), 0);
        let events = both_ask(&mut w, &rules, (young, grown), ticks);
        assert_eq!(acts(&events), []);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::EmbraceAsked { .. })),
            "not even asked"
        );
    }

    /// An act cut gives nothing: one of the two turns to something else
    /// before its minutes end.
    #[test]
    fn an_act_cut_before_its_minutes_gives_nothing() {
        let rules = rules();
        let desire = rules.needs.desire.clone().expect("the content's");
        let mut w = world();
        let (man, woman) = (
            person(&mut w, 4, 25, Sex::Male),
            person(&mut w, 5, 25, Sex::Female),
        );
        let before = w.desire_permille(&rules, w.body(man).unwrap());
        let mut events = both_ask(&mut w, &rules, (man, woman), 3);
        w.queue(Intention::MoveTo {
            body: woman,
            target: Pos::new(20, 4),
            heed: 0,
        });
        for _ in 0..u64::from(desire.act_minutes) * 2 {
            w.step(&rules, &mut events);
        }
        assert_eq!(acts(&events), [], "{events:?}");
        assert_eq!(w.desire_permille(&rules, w.body(man).unwrap()), before);
    }
}
