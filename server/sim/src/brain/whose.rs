//! Whose a thing lying is, as a belief (N1, 10 December 2026, the project
//! lead: « le nom de la personne ajoutée dans les événements … l'appartenance,
//! la possession va commencer à être important »).
//!
//! The world records who laid a thing ([`crate::Item::laid_by`]), as it
//! records where it lies; a mind learns it only by seeing: it **saw**
//! another lay it. Nothing is hidden by a written rule: others' food is
//! seen where it lies. (Before 18 December 2026, food lying within a tile
//! of a hearth's fire was believed the hearth's too, wherever one saw it:
//! gone with the pile per campement, D58.)
//!
//! **Food it saw another lay is weighed, not forbidden** (D82, 27
//! December 2026; the project lead: « Il faut comprendre, si ce n'est
//! pas moi qui ai posé, ce n'est pas [à moi]. À qui est-il ? Je pense
//! que c'est une règle plus intéressante. »). The provisional rule « a
//! body neither takes nor eats food it saw another lay » is gone for
//! food: such food is food lying as any, and eating it is weighed with
//! what it does to those the head believes it of (law 3 of the
//! belonging, [`super::heap::against`]).
//!
//! **Provisional, named, for every other thing (the interim rule (b),
//! the project lead on 18 December 2026: « Ok, on avance. Oui,
//! effectivement. »):** its hands do not take up a thing it saw another
//! lay, until a thing has a worth to weigh. Its own laid things it
//! remembers in its hands' memory ([`super::handwork::Laid`]).

use std::collections::BTreeMap;

use super::{Brains, Mind};
use crate::{BodyId, Content, Event, ItemId, Place, Pos, World};

/// What a mind believes of whose the things lying around it are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Whose {
    /// The things it saw another lay, each with the hands it saw lay it
    /// or lay onto it, in the order seen, and the tick it last saw one:
    /// kept while the thing lies there, and at most the content's
    /// `hands.laid_days` journées. A heap takes what any hand lays on it
    /// (D80 amended 27 December 2026): a head that saw two hands lay on
    /// it knows two hands.
    seen: BTreeMap<ItemId, (Vec<BodyId>, u64)>,
}

impl Whose {
    /// Whether it believes `item` another's (N1): it saw another lay it.
    /// Such a thing its hands do not take up (the interim rule (b),
    /// provisional, named above); food is weighed (D82).
    pub(super) fn another_s(&self, item: ItemId) -> bool {
        self.seen.contains_key(&item)
    }

    /// Who it last saw lay `item` or lay onto it, if it saw another.
    pub(super) fn laid_by(&self, item: ItemId) -> Option<BodyId> {
        self.hands(item).last().copied()
    }

    /// Every other hand it saw lay `item` or lay onto it, in the order
    /// seen.
    pub(super) fn hands(&self, item: ItemId) -> &[BodyId] {
        self.seen.get(&item).map_or(&[], |(hands, _)| hands)
    }

    /// The things it remembers seeing `by` lay or lay onto (a measure).
    pub(super) fn seen_laid_by(&self, by: BodyId) -> Vec<ItemId> {
        self.seen
            .iter()
            .filter(|(_, (hands, _))| hands.contains(&by))
            .map(|(&item, _)| item)
            .collect()
    }

    /// Whether it saw `by` lay `item` or lay onto it.
    pub(super) fn saw_lay(&self, item: ItemId, by: BodyId) -> bool {
        self.hands(item).contains(&by)
    }

    /// It saw `by` lay the thing `item` at `now`: onto what lay there
    /// (`onto`), one more hand of it; else the thing was set down anew,
    /// and is that hand's alone.
    fn sees(&mut self, item: ItemId, by: BodyId, (onto, now): (bool, u64)) {
        let (hands, seen) = self.seen.entry(item).or_default();
        if !onto {
            hands.clear();
        }
        if !hands.contains(&by) {
            hands.push(by);
        }
        *seen = now;
    }

    /// How many things it remembers another laid (a measure).
    pub(super) fn len(&self) -> usize {
        self.seen.len()
    }
}

/// Whose a thing lying is, as a mind believes it (the model « whose a
/// thing is », its lot 1, 25 December 2026, D78 amended; the project
/// lead's choice 1: « posé se voit »). **In shadow: read by the measure
/// alone ([`super::heap`]), by no choice.**
///
/// The belief is never kept: it is read, when asked, of what the mind
/// itself perceived. The world shows that a thing was laid by a hand,
/// never by whom; a mind lays what is its own where it sleeps, and
/// believes a thing laid of whoever it has itself seen sleep there
/// ([`Mind::bed_of`]: the nights it lay near it, counted). The law names
/// no sort of thing and no use of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Believed {
    /// Nobody's: the ground's own, laid by no hand.
    Nobody,
    /// Its own: its hands remember laying it.
    Own,
    /// Of those it saw lay it or lay onto it, and remembers.
    SeenLaid(Vec<BodyId>),
    /// Of those it believes sleep there, all together; and whether it
    /// sleeps there itself.
    Sleepers(Vec<BodyId>, bool),
    /// Someone's it does not know: laid by a hand where it knows no
    /// sleeper.
    Someone,
}

/// Whose `mind` believes the thing `item` lying at `at`, `laid` by a
/// hand or not as it shows ([`Believed`]). There: within the tiles of a
/// night lying near (`moving.circle_near_tiles`), the grain its counted
/// nights have. One it believes dead sleeps nowhere.
pub(super) fn believed(
    rules: &Content,
    mind: &Mind,
    (today, season): (u32, u32),
    (item, at, laid): (ItemId, Pos, bool),
) -> Believed {
    if mind.handwork.laid.iter().any(|l| l.item == item) {
        return Believed::Own;
    }
    let hands = mind.whose.hands(item);
    if !hands.is_empty() {
        return Believed::SeenLaid(hands.to_vec());
    }
    if !laid {
        return Believed::Nobody;
    }
    let near = i32::try_from(rules.needs.moving.circle_near_tiles).unwrap_or(i32::MAX);
    let mut sleepers: Vec<BodyId> = mind
        .beds
        .iter()
        .map(|b| b.who)
        .filter(|&who| !mind.absences.assumes(who))
        .filter(|&who| {
            mind.bed_of(who, today, season)
                .is_some_and(|bed| super::within(bed, at, near))
        })
        .collect();
    sleepers.sort_unstable();
    sleepers.dedup();
    let among = super::within(mind.ways.home, at, near);
    if sleepers.is_empty() && !among {
        return Believed::Someone;
    }
    Believed::Sleepers(sleepers, among)
}

/// The owner's loss (the possession card's step 2, decision lot 2, 19
/// December 2026): losing `worth` (per mille of a day of need) of what is
/// its own and tied to it weighs its fear of losing times the worth
/// ([`Mind::loss_percent`]); of what is not its own, the worth alone: not
/// having another's is a gain not had (Gintis 2007). Its own are what it
/// holds by its own deed or tie: the food it laid (its hands' memory,
/// [`super::handwork::Laid`]), its fire ([`fire_owned`]), its ties, its own
/// life; never an idea it holds (a bed chosen, a gesture under way), nor
/// the place it lived (the place's own law, the attachment).
pub(super) fn owner_loss(rules: &Content, mind: &Mind, worth: i64, own: bool) -> i64 {
    if own {
        worth.saturating_mul(mind.loss_percent(rules)) / 100
    } else {
        worth
    }
}

/// Whether the fire on `tile` is `id`'s own (the link, the possession
/// card's step 2, decision lot 2): a piece burning there it laid itself,
/// lighting it or feeding it. Its own deed, as its hands know what they
/// laid: the world's record of who laid a thing ([`crate::Item::laid_by`])
/// is read only for itself, never another's.
pub(super) fn fire_owned(world: &World, id: BodyId, tile: Pos) -> bool {
    world
        .burning_lying_on(tile)
        .iter()
        .any(|&(item, _)| world.item(item).and_then(crate::Item::laid_by) == Some(id))
}

impl Brains {
    /// The things some mind remembers (block 2, lot B1): those it laid
    /// itself, till it forgets them `hands.laid_days` journées out of its
    /// sight, those it saw another lay, at most as long, and every other
    /// its hands' memory holds by name (`Handwork::things_in_mind`).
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
    /// who laid it follows it in its own memory when it joined a heap. A
    /// hand seen laying onto what lies there (a heap joined, a pile told
    /// gone and there again as it grew) is one more hand of it; a thing
    /// set down anew is its layer's alone. At dawn, what it no longer
    /// sees there or saw too long ago is forgotten.
    pub(super) fn see_laid(&mut self, events: &[Event], world: &World, rules: &Content) {
        let now = world.tick().0;
        let mut dawn = false;
        // The piles told gone by a hand this tick: one told there again
        // by the same hand never left the ground, it grew.
        let mut grew: Vec<(ItemId, BodyId)> = Vec::new();
        for event in events {
            let (item, gone, at, by, onto) = match event {
                Event::ItemRemoved {
                    item, by: Some(by), ..
                } => {
                    grew.push((*item, *by));
                    continue;
                }
                Event::ItemAdded {
                    item,
                    at,
                    by: Some(by),
                    ..
                } => (*item, None, *at, *by, grew.contains(&(*item, *by))),
                Event::Joined {
                    item, into, at, by, ..
                } => (*into, Some(*item), *at, *by, true),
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
                    mind.whose.sees(item, by, (onto, now));
                }
            }
        }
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
        assert!(brains.minds[&ids[1]].whose.another_s(flint));
        assert_eq!(brains.minds[&ids[2]].whose.laid_by(flint), None);
        assert_eq!(brains.minds[&ids[0]].whose.laid_by(flint), None);
        // The world knows: the truth, not a whisper.
        assert_eq!(world.item(flint).unwrap().laid_by(), Some(ids[0]));
    }

    /// Rewritten to the law (D82, 27 December 2026; before, it asserted
    /// the provisional rule: food seen laid by another was not eaten):
    /// food it saw another lay is food lying, weighed; one it holds no
    /// tie to weighs nothing against, and a hungry body eats it as it
    /// eats food nobody laid.
    #[test]
    fn food_it_saw_another_lay_a_hungry_body_with_no_tie_to_the_layer_eats() {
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
            world.queue(Intention::move_to(layer, Pos::new(60, 20)));
            let body = world.bodies.iter_mut().find(|b| b.id() == hungry).unwrap();
            body.condition.deficit_j = 60 * u64::from(rules.needs.kj_per_hunger_point) * 1000;
            body.condition.hunger = Gauge::at(60);
            body.condition.press_at(60);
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
        assert!(eat(true), "food it saw a stranger lay too");
    }

    /// Law 3 of the belonging in one small world (D82, 27 December
    /// 2026): three by a heap one of them laid, a far moment held. What
    /// weighs against eating it is what the eater believes the layer
    /// loses, a loss of one's own, at its tie with the layer: nothing
    /// for a stranger's, nothing for what its own hand laid, nothing for
    /// a thing it saw nobody lay; a second hand seen laying onto it, of
    /// an effort it cannot size, holds an equal share.
    #[test]
    fn eating_a_thing_weighs_what_those_it_believes_it_of_lose_at_its_tie_with_each() {
        use super::super::circle::Close;
        use super::super::far::Fars;
        use super::super::heap::against;
        use super::super::others;
        let mut rules = Content::sample();
        rules.needs.moving.circle_size = 12;
        let at = [Pos::new(20, 20), Pos::new(21, 20), Pos::new(22, 20)];
        let (mut world, mut brains, ids) = field(&rules, &at);
        let (me, layer, third) = (ids[1], ids[0], ids[2]);
        let heap = lays((&mut world, &mut brains), &rules, layer, ("berries", 2000));
        let weighs = |brains: &Brains, world: &World| {
            against(
                world,
                &rules,
                (world.body(me).unwrap(), &brains.minds[&me]),
                heap,
                1000,
            )
        };
        {
            let mind = brains.minds.get_mut(&me).unwrap();
            assert_eq!(mind.whose.hands(heap), [layer]);
            mind.food.insert(heap, (at[0], 5000));
            mind.stores = super::super::Stores::kit(&world, &rules, 7, me);
            mind.far = Fars::one(1, (30_000, 0), 1000, 16);
        }
        let berries = rules
            .materials
            .iter()
            .position(|m| m.id == "berries")
            .and_then(|i| u16::try_from(i).ok())
            .unwrap();
        let keeps = brains.minds[&me].stores.keep(berries).unwrap().days;
        assert_eq!(weighs(&brains, &world), 0, "a stranger's weighs nothing");
        let born = world.body(layer).unwrap().born_day();
        brains.minds.get_mut(&me).unwrap().own.push(Close {
            who: layer,
            weight: 50_000,
            peak: 50_000,
            help: 0,
            help_peak: 0,
            kin: false,
            child: false,
            born,
            at: None,
            seen: None,
            gone_from: None,
            seen_gone: false,
        });
        let whole = weighs(&brains, &world);
        let (body, mind) = (world.body(me).unwrap(), &brains.minds[&me]);
        let need = super::super::need_kj_per_day(&rules, body);
        let left = |kj: u64| mind.far.worth(need, (0, 0), (kj, keeps));
        let loss = left(5000) - left(4000);
        let tie = others::tie(&world, &rules, (body, mind), &mind.own[0]);
        assert!(loss > 0 && tie > 0, "{loss} {tie}");
        assert_eq!(
            whole,
            super::owner_loss(&rules, mind, loss, true) * tie / 1000
        );
        // A second hand seen laying onto it, a stranger's: half is the
        // layer's, half weighs nothing.
        let mind = brains.minds.get_mut(&me).unwrap();
        mind.whose.seen.get_mut(&heap).unwrap().0.push(third);
        let half = weighs(&brains, &world);
        assert!((half - whole / 2).abs() <= 1, "{half} {whole}");
        // Its own hand laid on it too: eaten as its own heap, nothing
        // weighs yet (the others' part of what is « ours »: not built).
        let mind = brains.minds.get_mut(&me).unwrap();
        mind.handwork.lay_heap(heap, at[0], (0, 2000), 0);
        assert_eq!(weighs(&brains, &world), 0);
        // A thing it saw nobody lay: it knows no one to weigh.
        let mind = brains.minds.get_mut(&me).unwrap();
        mind.handwork.laid.clear();
        mind.whose.seen.clear();
        assert_eq!(weighs(&brains, &world), 0);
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

    #[test]
    fn each_fears_losing_its_own_and_what_it_would_leave_weighs_that_fear() {
        // Decision lot 2 (19 December 2026): each its own patience and fear
        // of losing, drawn around the content's medians; the fear reads
        // only what is its own; going to live far, the food it laid at
        // home is left, and weighs it; next door, nothing is left.
        let mut rules = Content::sample();
        rules.needs.temperament = crate::content::Temperament::placeholders();
        rules.needs.pooling = crate::content::Pooling::placeholders();
        rules.needs.fire = crate::content::Fire::placeholders();
        let at: Vec<Pos> = (0..40).map(|k| Pos::new(10 + k, 20)).collect();
        let (mut world, mut brains, ids) = field(&rules, &at);
        let mut loss: Vec<i64> = ids
            .iter()
            .map(|id| brains.minds[id].loss_percent(&rules))
            .collect();
        loss.sort_unstable();
        assert!(loss[0] < 120 && loss[39] > 300, "{loss:?}");
        assert!((130..=230).contains(&loss[20]), "{loss:?}");
        let patience: std::collections::BTreeSet<u64> = ids
            .iter()
            .map(|id| brains.minds[id].half_days(&rules, 160))
            .collect();
        assert!(patience.len() > 20, "{patience:?}");
        // The owner's loss: its own weighs its fear; another's, as it is.
        let me = ids[0];
        let fear = brains.minds[&me].loss_percent(&rules);
        assert_eq!(
            super::owner_loss(&rules, &brains.minds[&me], 1000, true),
            10 * fear
        );
        assert_eq!(
            super::owner_loss(&rules, &brains.minds[&me], 1000, false),
            1000
        );
        // Two kilograms of berries it laid where it sleeps.
        let home = brains.minds[&me].ways.home;
        let berries = world.spawn_item("berries", 2000, home);
        let material = rules
            .materials
            .iter()
            .position(|m| m.id == "berries")
            .unwrap();
        {
            let mind = brains.minds.get_mut(&me).unwrap();
            mind.stores = super::super::Stores::wanting(50_000).knowing(&rules);
            let now = world.tick().0;
            mind.handwork
                .lay_heap(berries, home, (u16::try_from(material).unwrap(), 2000), now);
        }
        let frame = |to: Pos| {
            super::super::place::frame(
                &world,
                &rules,
                (&brains.memory, 7),
                (me, &brains.minds[&me]),
                to,
            )
        };
        let going = frame(Pos::new(home.x + 100, home.y));
        assert!(going.left > 0, "{going:?}");
        assert_eq!(frame(home).left, 0, "staying, nothing is left");
    }

    /// The edges of the belief the runs cannot show apart (the model
    /// « whose a thing is », lot 1, 25 December 2026): a thing no hand
    /// laid is nobody's; laid where the mind saw one sleep, that one's;
    /// where it sleeps itself, its own too; where it knows no sleeper,
    /// someone's; seen laid, of the one seen, wherever it lies.
    #[test]
    fn a_thing_laid_is_believed_of_whoever_the_mind_saw_sleep_there() {
        use super::{Believed, believed};
        let mut rules = Content::sample();
        rules.needs.moving.circle_near_tiles = 4;
        let (bed, far) = (Pos::new(40, 20), Pos::new(80, 80));
        let (_, mut brains, ids) = field(&rules, &[Pos::new(20, 20), bed]);
        let (me, other) = (ids[0], ids[1]);
        let mind = brains.minds.get_mut(&me).unwrap();
        mind.beds.push(super::super::circle::Bed {
            who: other,
            at: bed,
            nights: 3,
            last: 0,
        });
        let thing = ItemId(900);
        let of = |mind: &super::Mind, at: Pos, laid: bool| {
            believed(&rules, mind, (0, 16), (thing, at, laid))
        };
        let by = Pos::new(bed.x + 2, bed.y);
        assert_eq!(of(mind, by, false), Believed::Nobody);
        assert_eq!(of(mind, by, true), Believed::Sleepers(vec![other], false));
        assert_eq!(of(mind, far, true), Believed::Someone);
        let home = mind.ways.home;
        assert_eq!(of(mind, home, true), Believed::Sleepers(Vec::new(), true));
        mind.whose.seen.insert(thing, (vec![other], 0));
        assert_eq!(of(mind, far, true), Believed::SeenLaid(vec![other]));
    }

    /// The guard of the shadow (lot 1, 25 December 2026): no weighing,
    /// rank or proposer reads whose a thing is believed, nor what « take »
    /// would have weighed: the belief is named by this module and by the
    /// heap's measure alone. And the belief names no sort of thing and no
    /// need: its text holds none of their words.
    #[test]
    fn no_choice_reads_whose_a_thing_is_believed_and_it_names_no_kind_nor_need() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![dir.join("brain.rs")];
        files.extend(
            std::fs::read_dir(dir.join("brain"))
                .expect("the brain's sources")
                .map(|e| e.expect("a file").path()),
        );
        assert!(files.len() > 60, "{}", files.len());
        let words = [
            ["whose", "believed"].join("::"),
            ["whose", "Believed"].join("::"),
            ["Believed", "Sleepers"].join("::"),
            ["Believed", "Someone"].join("::"),
            ["would", "take"].join("_"),
            ["WouldTake", ""].join(""),
            ["far", "count()"].join("."),
        ];
        for path in files {
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            let text = std::fs::read_to_string(&path).expect("a source");
            if !matches!(name.as_str(), "whose.rs" | "heap.rs") {
                for word in &words {
                    assert!(!text.contains(word.as_str()), "{name} reads {word}");
                }
            }
            if name != "whose.rs" {
                continue;
            }
            let from = text.find("pub(super) enum Believed").expect("the belief");
            let to = text.find("/// The owner's loss").expect("its end");
            let belief = &text[from..to];
            assert!(belief.contains("fn believed("));
            for word in [
                "food", "Food", "hunger", "thirst", "kj", "material", "Need", "need_", "eat",
                "Gauge", "worth", "fire", "wood",
            ] {
                assert!(!belief.contains(word), "the belief names {word}");
            }
        }
    }
}
