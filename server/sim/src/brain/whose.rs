//! Whose a thing lying is, as a belief (N1, 10 December 2026, the project
//! lead: « le nom de la personne ajoutée dans les événements … l'appartenance,
//! la possession va commencer à être important »).
//!
//! The world records who laid a thing ([`crate::Item::laid_by`]), as it
//! records where it lies; a mind learns it only by seeing: it **saw**
//! another lay it, or it sees it **lie at a hearth's fire** (D64: the
//! campement's fire, until families' fires). Nothing is hidden by a written
//! rule: other camps' food is seen where it lies. What a body does with a
//! thing it believes another's is the interim piece of N1 (D58, amended 10
//! December 2026): it neither takes it nor eats it, as the hands never took
//! from a hearth's store; N2 replaces it by the holder's weighing (asking,
//! taking under hunger). Its own laid things it remembers in its hands'
//! memory ([`super::handwork::Laid`]).

use std::collections::BTreeMap;

use super::Brains;
use crate::{BodyId, Content, Event, ItemId, Place, Pos, World};

/// What a mind believes of whose the things lying around it are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Whose {
    /// The things it saw another lay, each with who laid it and the tick
    /// it saw it laid: kept while the thing lies there, and at most the
    /// content's `hands.laid_days` journées.
    seen: BTreeMap<ItemId, (BodyId, u64)>,
    /// The fires where a hearth's food lies, as it knows them (A6, 12
    /// December 2026): each one it saw, awake within its sight; food within
    /// a tile of one being that hearth's.
    hearths: Vec<Pos>,
}

impl Whose {
    /// Whether it believes `item`, lying at `at`, another's or a hearth's
    /// (N1): it saw another lay it; or it is food lying at a fire. Such a
    /// thing it neither takes nor eats as food lying about (the interim
    /// piece of N1, until N2's weighing); its own hearth's food it eats
    /// through its reserve (D58).
    pub(super) fn another_s(&self, item: ItemId, at: Pos, food: bool) -> bool {
        self.seen.contains_key(&item) || (food && self.at_hearth(at))
    }

    /// Whether `at` lies within a tile of a hearth's fire it knows.
    pub(super) fn at_hearth(&self, at: Pos) -> bool {
        self.hearths
            .iter()
            .any(|f| (f.x - at.x).abs() <= 1 && (f.y - at.y).abs() <= 1)
    }

    /// Who it saw lay `item`, if it saw another lay it.
    #[cfg(test)]
    pub(super) fn laid_by(&self, item: ItemId) -> Option<BodyId> {
        self.seen.get(&item).map(|&(by, _)| by)
    }

    /// How many things it remembers another laid (a measure).
    pub(super) fn len(&self) -> usize {
        self.seen.len()
    }
}

impl Brains {
    /// The things some mind remembers (block 2, lot B1): those it laid
    /// itself, till it forgets them `hands.laid_days` journées out of its
    /// sight, those it saw another lay, at most as long, and every other
    /// its hands' memory holds by name ([`super::handwork::Handwork::things_in_mind`]).
    /// What the world is told before each dawn ([`World::set_remembered`]):
    /// a piece of dead wood none remembers goes back into the ground.
    #[must_use]
    pub fn remembered_things(&self) -> std::collections::BTreeSet<ItemId> {
        let mut things = std::collections::BTreeSet::new();
        for mind in self.minds.values() {
            mind.handwork.things_in_mind(&mut things);
            things.extend(mind.whose.seen.keys().copied());
        }
        things
    }

    /// What the minds saw laid this tick (N1): a body awake within sight
    /// of a thing laid by another, alive, believes it that one's. The one
    /// who laid it follows it in its own memory when it joined a heap. At
    /// dawn, what it no longer sees there or saw too long ago is forgotten.
    pub(super) fn see_laid(&mut self, events: &[Event], world: &World, rules: &Content) {
        let now = world.tick().0;
        let mut dawn = false;
        for event in events {
            let (item, gone, at, by) = match event {
                Event::ItemAdded {
                    item,
                    at,
                    by: Some(by),
                    ..
                } => (*item, None, *at, *by),
                Event::Joined {
                    item, into, at, by, ..
                } => (*into, Some(*item), *at, *by),
                Event::DayStarted { .. } => {
                    dawn = true;
                    continue;
                }
                _ => continue,
            };
            if let (Some(gone), Some(mind)) = (gone, self.minds.get_mut(&by)) {
                mind.handwork.joined(gone, item);
            }
            // The dead lay nothing: their things lie where they fell.
            if world.body(by).is_none() {
                continue;
            }
            let sight = super::sight_at(world, rules, at);
            for (&seer, mind) in &mut self.minds {
                if let Some(gone) = gone {
                    mind.whose.seen.remove(&gone);
                }
                if seer == by {
                    continue;
                }
                if world
                    .body(seer)
                    .is_some_and(|s| !s.condition().asleep && super::within(s.pos(), at, sight))
                {
                    mind.whose.seen.insert(item, (by, now));
                }
            }
        }
        self.know_hearths(world, rules);
        if dawn {
            let span = u64::from(rules.needs.hands.laid_days)
                .saturating_mul(world.calendar().ticks_per_day());
            for (&id, mind) in &mut self.minds {
                mind.handwork.forget_laid((id, now, span), &mut self.news);
                mind.whose.seen.retain(|&item, &mut (_, seen)| {
                    now.saturating_sub(seen) < span
                        && world
                            .item(item)
                            .is_some_and(|i| matches!(i.place(), Place::Ground { .. }))
                });
            }
        }
    }

    /// The fires where a hearth's food lies, as each mind saw them (A6,
    /// 12 December 2026: a hearth enters its list when it sees it, awake
    /// within its sight; before, every hearth of the world for everyone).
    /// A fire gone (the fake fire moved or its food eaten) leaves every
    /// list: what is there no more is no hearth to respect.
    pub(super) fn know_hearths(&mut self, world: &World, rules: &Content) {
        let fires = self.reserves.fires();
        let most = rules
            .movement
            .sight_tiles
            .values()
            .copied()
            .max()
            .map_or(0, |t| i32::try_from(t).unwrap_or(i32::MAX));
        // `fires` is sorted (`Reserves::fires`): a halving search, not a
        // scan, at every tick for every mind (the night weighed's cost
        // study, 13 December 2026: these two scans were 8 G cycles of a
        // run, growing with the hearths' tiles).
        for (&id, mind) in &mut self.minds {
            mind.whose
                .hearths
                .retain(|f| fires.binary_search(f).is_ok());
            let Some(body) = world.body(id).filter(|b| !b.condition().asleep) else {
                continue;
            };
            let here = body.pos();
            let mut sight = None;
            for &f in &fires {
                if !super::within(f, here, most) || mind.whose.hearths.contains(&f) {
                    continue;
                }
                let s = *sight.get_or_insert_with(|| super::sight_at(world, rules, here));
                if super::within(f, here, s) {
                    mind.whose.hearths.push(f);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Brains, News};
    use crate::content::Content;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;
    use crate::{BodyId, Event, Gauge, Intention, ItemId, Pos, Sex, World};

    /// A field of grass, a grown body at each of `at`, piloted.
    fn field(rules: &Content, at: &[Pos]) -> (World, Brains, Vec<BodyId>) {
        let map = Map::filled(128, 128, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let year = u64::from(world.calendar().days_per_age_year());
        let ids: Vec<BodyId> = at
            .iter()
            .map(|&p| {
                let id = world.spawn_body(p);
                world.set_birth(id, 30 * year, Sex::Female);
                id
            })
            .collect();
        world.step(rules, &mut Vec::new());
        let mut brains = Brains::new(7);
        for &id in &ids {
            brains.adopt(&world, rules, id);
        }
        (world, brains, ids)
    }

    /// `id` takes up `grams` of `material` at its feet and lays it there,
    /// the brains seeing each step.
    fn lays(
        (world, brains): (&mut World, &mut Brains),
        rules: &Content,
        id: BodyId,
        (material, grams): (&str, u32),
    ) -> ItemId {
        let at = world.body(id).unwrap().pos();
        let item = world.spawn_item(material, grams, at);
        for intention in [
            Intention::PickUp { body: id, item },
            Intention::Drop { body: id, item },
        ] {
            let mut events = Vec::new();
            world.queue(intention);
            world.step(rules, &mut events);
            brains.see_laid(&events, world, rules);
        }
        assert_eq!(world.item(item).unwrap().laid_by(), Some(id));
        item
    }

    #[test]
    fn who_sees_another_lay_a_thing_believes_it_theirs_and_who_does_not_see_learns_nothing() {
        let rules = Content::sample();
        let (layer, near, far) = (Pos::new(20, 20), Pos::new(22, 20), Pos::new(120, 120));
        let (mut world, mut brains, ids) = field(&rules, &[layer, near, far]);
        let flint = lays((&mut world, &mut brains), &rules, ids[0], ("flint", 400));
        // One who stood in sight believes it the layer's; the far one,
        // and the layer itself, believe nothing of it.
        assert_eq!(brains.minds[&ids[1]].whose.laid_by(flint), Some(ids[0]));
        assert!(brains.minds[&ids[1]].whose.another_s(flint, layer, false));
        assert_eq!(brains.minds[&ids[2]].whose.laid_by(flint), None);
        assert_eq!(brains.minds[&ids[0]].whose.laid_by(flint), None);
        // The world knows: the truth, not a whisper.
        assert_eq!(world.item(flint).unwrap().laid_by(), Some(ids[0]));
    }

    #[test]
    fn food_it_saw_another_lay_it_neither_takes_nor_eats_food_nobody_laid_it_eats() {
        // The interim piece of N1 (D58, amended 10 December 2026): until
        // N2's weighing, a body does not take or eat what it believes
        // another's.
        let rules = Content::sample();
        let eat = |laid: bool| {
            let (mut world, mut brains, ids) = field(&rules, &[Pos::new(20, 20), Pos::new(20, 21)]);
            let (layer, hungry) = (ids[0], ids[1]);
            let berries = if laid {
                lays((&mut world, &mut brains), &rules, layer, ("berries", 300))
            } else {
                world.spawn_item("berries", 300, Pos::new(20, 20))
            };
            // The layer walks away; the other grows hungry beside it.
            world.queue(Intention::MoveTo {
                body: layer,
                target: Pos::new(60, 20),
            });
            let body = world.bodies.iter_mut().find(|b| b.id() == hungry).unwrap();
            body.condition.deficit_j = 60 * u64::from(rules.needs.kj_per_hunger_point) * 1000;
            body.condition.hunger = Gauge::at(60);
            let mut events = Vec::new();
            for _ in 0..400 {
                events.clear();
                world.step(&rules, &mut events);
                if events.iter().any(|e| {
                    matches!(e, Event::BodyAte { item, body, .. } | Event::ItemRemoved { item, by: Some(body), .. }
                        if *item == berries && *body == hungry)
                }) {
                    return true;
                }
                for (body, decision) in brains.think(&world, &rules, &events) {
                    if body != layer {
                        world.queue(decision.intention);
                    }
                }
            }
            false
        };
        assert!(eat(false), "food nobody laid is eaten");
        assert!(!eat(true), "food it saw another lay is not");
    }

    #[test]
    fn what_it_laid_is_forgotten_with_a_word_never_silently() {
        let rules = Content::sample();
        let (mut world, mut brains, ids) = field(&rules, &[Pos::new(20, 20)]);
        let id = ids[0];
        let flint = world.spawn_item("flint", 400, Pos::new(20, 20));
        let now = world.tick().0;
        brains
            .minds
            .get_mut(&id)
            .unwrap()
            .handwork
            .lay(flint, Pos::new(20, 20), (false, now));
        let span = u64::from(rules.needs.hands.laid_days) * world.calendar().ticks_per_day();
        let mut news = Vec::new();
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork
            .forget_laid((id, now + span - 1, span), &mut news);
        assert_eq!((news.len(), mind.handwork.laid.len()), (0, 1));
        mind.handwork.forget_laid((id, now + span, span), &mut news);
        assert_eq!(mind.handwork.laid, []);
        assert!(matches!(
            news.as_slice(),
            [News::LaidForgotten { item, stays: false, .. }] if *item == flint
        ));
    }
}
