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
//! **Food it saw another lay is weighed** (lot 4b, 22 December 2026; the
//! study `content/ai-reserve/review/plan/cerveau/etude-autres-2026-12-22.md`):
//! taking it is an act of the one weighing, worth its relief less what it
//! believes the layer loses, felt through the tie, and how it believes
//! the layer answers ([`super::shadow`]'s `Kind::Take`); the layer, seeing
//! it taken, lets it go as a gift or refuses ([`Brains::answer_takes`]).
//! Before, the interim rule (b) (18 December 2026): a body neither took
//! nor ate a thing it saw another lay.
//!
//! **Provisional, named (what is left of the interim rule (b), lot 4b):** a
//! body does not take up a thing other than food it saw another lay,
//! until taking a thing is weighed as taking food is. Its own laid things
//! it remembers in its hands' memory ([`super::handwork::Laid`]).

use std::collections::BTreeMap;

use super::{Brains, Mind};
use crate::{BodyId, Content, Event, ItemId, Place, Pos, World};

/// What a mind believes of whose the things lying around it are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Whose {
    /// The things it saw another lay, each with who laid it and the tick
    /// it saw it laid: kept while the thing lies there, and at most the
    /// content's `hands.laid_days` journées.
    seen: BTreeMap<ItemId, (BodyId, u64)>,
    /// The food whose layer refused it, with the layer (lot 4b): its
    /// answer heard, held till dawn, when what it saw laid is weighed
    /// again (a simplification, said: the answer is not asked again).
    refused: BTreeMap<ItemId, BodyId>,
}

impl Whose {
    /// Who it saw lay `item`, if it saw another lay it (N1).
    pub(super) fn laid_by(&self, item: ItemId) -> Option<BodyId> {
        self.seen.get(&item).map(|&(by, _)| by)
    }

    /// Whether `item` is a thing other than food it saw another lay: it
    /// does not take it up (what is left of the interim rule (b),
    /// provisional, named above).
    pub(super) fn barred_thing(&self, world: &World, item: ItemId) -> bool {
        self.seen.contains_key(&item)
            && world
                .item(item)
                .is_none_or(|i| !world.is_food(i.material()))
    }

    /// Whether `layer` refused it `item` (lot 4b): its answer heard.
    pub(super) fn refused(&self, item: ItemId, layer: BodyId) -> bool {
        self.refused.get(&item) == Some(&layer)
    }

    /// The food it saw others lay, with who laid it (lot 4b).
    pub(super) fn seen_laid(&self) -> impl Iterator<Item = (ItemId, BodyId)> + '_ {
        self.seen.iter().map(|(&item, &(by, _))| (item, by))
    }

    /// How many things it remembers another laid (a measure).
    pub(super) fn len(&self) -> usize {
        self.seen.len()
    }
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

/// What `kj` more of the food it holds are worth to `body`'s `mind` (lot
/// 4b), its heaps holding `held` kJ: what they fill of the pot of the
/// hungers it feels at dawn (its own, risen through the night as its body
/// rises; those it weighs who lie at its bed, through the tie), each
/// kilojoule where it fills the most, in thousandths of a per mille of a
/// day of need: the pot of [`super::shadow`]'s carried worth, without the
/// journées after (a simplification, said).
fn pot_loss(
    world: &World,
    rules: &Content,
    (body, mind): (&crate::Body, &Mind),
    (held, kj): (u64, u64),
) -> i64 {
    let law = super::shadow::FoodLaw::of(world, rules, (body, &mind.soi), mind.loss_percent(rules));
    let point = u64::from(rules.needs.kj_per_hunger_point.max(1));
    let need = super::need_kj_per_day(rules, body).max(1);
    let per_day = world.calendar().ticks_per_day().max(1);
    let to_dawn = (per_day - world.tick().0 % per_day) * 1_440 / per_day;
    let rise = i64::from(rules.needs.hunger_per_day) * 1000 / 1_440;
    let dawn = |h: i64| (h + rise * i64::try_from(to_dawn).unwrap_or(0)).clamp(0, 100_000);
    let own = u64::try_from(dawn(i64::from(body.condition().hunger.points()) * 1000)).unwrap_or(0);
    let mut eaters: Vec<(u64, i64, u64)> = vec![(point, 1000, own * point / 1000)];
    let others = super::others::Others::of(world, rules, (body, mind));
    for o in others.lying_at(mind.ways.home) {
        let their = (point * u64::from(o.size) / 1000).max(1);
        let level = u64::try_from(o.hunger_after(rules, to_dawn)).unwrap_or(0);
        eaters.push((their, o.tie, level * their / 1000));
    }
    eaters.sort_by(|a, b| {
        (i128::from(b.1) * i128::from(a.0)).cmp(&(i128::from(a.1) * i128::from(b.0)))
    });
    let pot = |mut left: u64| {
        let mut worth = 0;
        for &(p, tie, owed) in &eaters {
            let fed = left.min(owed);
            if fed == 0 {
                continue;
            }
            // The one value (law 4, [`super::shadow::FoodLaw::kj_worth`]),
            // eaten at dawn, its fat unseen.
            worth += law.kj_worth(fed, (p, need * p / point), (0, 0), (0, 0)) * tie / 1000;
            left -= fed;
        }
        worth
    };
    pot(held) - pot(held.saturating_sub(kj))
}

/// What refusing `taker` costs `mind` afterwards (the other half of lot
/// 4b, 22 December 2026, the project lead: « si je le perdais, je serais
/// pas content. Et… si lui, il le perdait, il serait pas content »): the
/// chance it believes `taker` lets it take one day, by what it lived with
/// it ([`super::circle::Answers::yes_permille`], the take side's own law
/// and counts), rises with a let, as what it gives comes back at the
/// contingency of reciprocity (Gurven 2004); refusing, that rise is not
/// had. Priced on one occasion, the mirror of this one: the same food,
/// worth `own` to its own pot, a gain not had, not a loss (Gintis 2007)
/// (a simplification, said: one future occasion, of the same food).
fn refusal_price(rules: &Content, mind: &Mind, taker: BodyId, own: i64) -> i64 {
    let held = mind.close(taker).map(|c| c.answers).unwrap_or_default();
    let mut let_go = held;
    let_go.to = let_go.to.saturating_add(1000);
    (let_go.yes_permille(rules) - held.yes_permille(rules)) * own / 1000
}

/// What refusing `taker` food worth `own` to its pot is worth to `mind`:
/// the owner's loss it keeps off ([`owner_loss`]), less what it believes
/// it loses with the taker afterwards ([`refusal_price`]).
fn refusal_worth(rules: &Content, mind: &Mind, taker: BodyId, own: i64) -> i64 {
    owner_loss(rules, mind, own, true) - refusal_price(rules, mind, taker, own)
}

impl Brains {
    /// **How the layer answers a take** (lot 4b): one awake who sees
    /// another eat or take up food it remembers laying weighs letting it
    /// go as a gift: what it fills of its felt lack of the taker's hunger
    /// (seen, the gauge: an evident cue) through its tie, against what the
    /// food is worth to its own pot, felt as the owner's loss
    /// ([`owner_loss`]: its fear of losing what is its own), and less what
    /// it believes it loses with the taker refusing ([`refusal_price`]).
    /// It lets, or
    /// it refuses and the take does not happen (a simplification, said: no
    /// fight, nothing taken back). Both count what was lived
    /// ([`super::circle::Answers`]). Unseen, nobody answers: no discovery
    /// after the fact (a heap found gone, counted against whoever is
    /// believed to have taken it) is built. The food another laid that a
    /// body sets out to eat is noted for the measure, the world's record of
    /// the layer read for it only.
    pub(super) fn answer_takes(
        &mut self,
        world: &World,
        rules: &Content,
        decisions: &mut Vec<(BodyId, super::Decision)>,
    ) {
        let mut refused: Vec<usize> = Vec::new();
        for (i, (taker, d)) in decisions.iter().enumerate() {
            let item = match d.intention {
                crate::Intention::Eat { item, .. } | crate::Intention::PickUp { item, .. } => item,
                crate::Intention::Carry { body, carrier, .. } if carrier != body => {
                    self.ties.sharing.infants_given += 1;
                    continue;
                }
                _ => continue,
            };
            let Some(thing) = world.item(item) else {
                continue;
            };
            if !matches!(thing.place(), Place::Ground { .. })
                || !world.is_food(thing.material())
                || self.ties.feeding.contains_key(&item)
            {
                continue;
            }
            if let Some(by) = thing.laid_by().filter(|by| by != taker) {
                self.ties.taking.insert(item, (*taker, by));
            }
            let Some(t) = world.body(*taker) else {
                continue;
            };
            // The layer, as its own hands remember it.
            let Some((&layer, lmind)) = self.minds.iter().find(|(id, m)| {
                *id != taker
                    && m.handwork
                        .laid
                        .iter()
                        .any(|l| l.item == item && l.food.is_some())
            }) else {
                continue;
            };
            let Some(l) = world.body(layer).filter(|l| {
                l.condition().vitality.points() > 0
                    && !l.condition().asleep
                    && super::within(t.pos(), l.pos(), super::sight_at(world, rules, l.pos()))
            }) else {
                continue;
            };
            let food = rules
                .material(thing.material())
                .and_then(|m| m.food.as_ref())
                .map_or(0, |f| u64::from(f.energy_kj_per_kg));
            let kj = u64::from(thing.mass_g()) * food / 1000;
            let point = u64::from(rules.needs.kj_per_hunger_point.max(1));
            let their = (point * u64::from(t.condition().size_permille) / 1000).max(1);
            let wants = u64::from(t.condition().hunger.points()) * their;
            let taken = kj.min(wants);
            let law = super::shadow::FoodLaw::of(
                world,
                rules,
                (l, &lmind.soi),
                lmind.loss_percent(rules),
            );
            let tie = super::others::tie_to(world, rules, (l, lmind), *taker);
            // The one value (law 4), eaten at dawn, its fat unseen.
            let their_need = super::need_kj_per_day(rules, l).max(1) * their / point;
            let gift = law.kj_worth(taken, (their, their_need), (0, 0), (0, 0)) * tie / 1000;
            let held = super::pooling::laid_kj(world, rules, l.pos(), lmind).max(kj);
            let own = pot_loss(world, rules, (l, lmind), (held, taken));
            let lets = gift >= refusal_worth(rules, lmind, *taker, own);
            let class = super::pooling::tie_class(self.minds.get(taker), layer);
            let (born_t, born_l) = (t.born_day(), l.born_day());
            if let Some(m) = self.minds.get_mut(taker) {
                let held = m.answers_with(layer, born_l);
                if lets {
                    held.from += 1000;
                } else {
                    held.refused += 1000;
                    // Its answer tells whose it is: food another laid
                    // from now on, no food lying about.
                    m.whose.refused.insert(item, layer);
                    m.whose.seen.insert(item, (layer, world.tick().0));
                    m.food.remove(&item);
                }
            }
            if lets {
                self.ties.sharing.let_take[class] += 1;
                if let Some(m) = self.minds.get_mut(&layer) {
                    m.answers_with(*taker, born_t).to += 1000;
                }
            } else {
                self.ties.sharing.refused[class] += 1;
                refused.push(i);
            }
            self.news.push(super::News::Answered {
                taker: *taker,
                layer,
                item,
                lets,
                at: world.tick().0,
            });
        }
        for &i in refused.iter().rev() {
            let (taker, _) = decisions.remove(i);
            if let Some(m) = self.minds.get_mut(&taker) {
                m.doing = super::Doing::Nothing;
                m.going = None;
                m.wake(super::Wake::Again);
            }
        }
    }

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
        if dawn {
            let span = u64::from(rules.needs.hands.laid_days)
                .saturating_mul(world.calendar().ticks_per_day());
            for (&id, mind) in &mut self.minds {
                mind.handwork.forget_laid((id, now, span), &mut self.news);
                mind.whose.refused.clear();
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
    use crate::{BodyId, Intention, ItemId, Pos, Sex, World};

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
        assert!(brains.minds[&ids[1]].whose.barred_thing(&world, flint));
        assert_eq!(brains.minds[&ids[2]].whose.laid_by(flint), None);
        assert_eq!(brains.minds[&ids[0]].whose.laid_by(flint), None);
        // The world knows: the truth, not a whisper.
        assert_eq!(world.item(flint).unwrap().laid_by(), Some(ids[0]));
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
}
