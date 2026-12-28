//! Whose a thing is by the effort seen put into it, and what a mind
//! expects of what each one brings, in shadow (D80, 26 December 2026; the
//! model `content/ai-reserve/review/plan/cerveau/modele-l-appartenance-2026-12-26.md`,
//! its lot 1; the project lead: « j'utilise quelque chose, c'est à moi,
//! ça ne marche pas comme ça. L'appartenance, en général, vient aussi de
//! l'effort. Il l'a accueilli, il l'a construit, il l'a porté, il l'a
//! amené. Donc, il faut faire attention à la loi d'appartenance… pour
//! s'assurer nos personnages ne vont pas donner une appartenance à tout
//! va »).
//!
//! **Law 1, effort makes the tie.** In a mind, a thing is of those it
//! saw put effort into it, itself among them, each for the share of
//! effort it saw. The effort is what the act cost the body, in the unit
//! the body and the weighing already count (a day of its need; kept here
//! in millionths of it, a branch brought five steps costing a tenth of a
//! thousandth). Using a thing gives no share of it.
//!
//! - **Its own effort is its body's own count** ([`World::effort_today`],
//!   the ledger the body keeps of its journée): what it spent above its
//!   rest, and the fatigue it felt, from the moment it set to gather or
//!   its arms took something up, held as the effort in what its arms
//!   carry; a thing laid takes its share of it by its grams.
//! - **Another's effort is judged from the thing**: a mind cannot read
//!   what an act cost another body. It sees who lays, what and how much
//!   (`whose`), and judges what that much would have cost
//!   itself: the grams at the yield it lived gathering that food
//!   (`store::Stores::lived_grams_per_hour`), an hour at what it
//!   believes an hour gathered costs it (`effort`). **Where it
//!   never gathered such a thing itself, it knows whose and no size**:
//!   the name is kept, the share unknown, and no yield is invented.
//! - A thing laid where a thing burns is effort put into that fire: the
//!   thing is then the fire, by its tile.
//!
//! The count is the counted belief every expectation has
//! (`Awaited::poured`): amounts summed, worn by half at a season. No
//! number is new.
//!
//! **Law 2, what I lived of what one brought is what I expect of the
//! next thing they bring.** Each thing a mind saw another bring is an
//! occasion (`Awaited::occasion`, by the person): it came when the
//! thing served it (it ate of it, it was warmed by it: the readings of
//! `page`), it did not when the thing was gone or forgotten
//! unserved. Food given by a hand is an occasion come at each mouthful.
//!
//! « Us » is never kept: it is read, those with whom a mind put effort
//! into the same things, and those of whom it expects.
//!
//! **Known limits, named.** The way another carried a thing is not
//! counted (only the thing is judged). A thing made with empty arms
//! brings no effort of its making (the hands' ticks are counted only
//! while the arms hold something or a gathering goes on). The body's
//! ledger restarts at dawn: what was spent before it by arms still
//! loaded is lost. A fire gone out is forgotten at the next dawn, as a
//! thing gone from the ground. The founders' kit gives nothing here
//! (the project lead's to decide).
//!
//! **In shadow**: no weighing and no choice reads any of it.

use std::collections::{BTreeMap, BTreeSet};

use super::Brains;
use super::lack::Awaited;
use super::soi::At;
use crate::{Body, BodyId, Content, Event, ItemId, Place, Pos, World};

/// A thing effort is put into: a thing lying, or a fire by its tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Thing {
    /// A thing lying, a heap by the item that holds it.
    Item(ItemId),
    /// What burns on a tile.
    Fire(Pos),
}

/// What a mind holds of whose the things are and of what it expects of
/// each one's things.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Held {
    /// The effort it saw each put into each thing, millionths of a day
    /// of need (law 1).
    efforts: Awaited<(Thing, BodyId)>,
    /// Those it saw put effort into a thing, of a size it cannot judge.
    unknown: BTreeSet<(Thing, BodyId)>,
    /// What it expects of what each brings (law 2).
    expects: Awaited<BodyId>,
    /// The things it saw another bring, by whom, and whether each served
    /// it yet: the occasions under way, one a thing and a hand (a heap
    /// takes what any hand lays on it, D80 amended 27 December 2026:
    /// what two brought into one heap is two occasions).
    brought: BTreeMap<(ItemId, BodyId), bool>,
    /// The effort in what its arms carry, millionths of a day of need.
    arms: u64,
    /// Its body's ledger when it last read it, and the journée, while a
    /// gathering goes on or its arms hold something.
    mark: Option<(u32, crate::Effort)>,
    /// Its load when it last changed, grams.
    load: u32,
}

/// The layings counted (a measure).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Its own layings.
    pub own: u64,
    /// Layings seen of another, judged by the seer's own yield.
    pub sized: u64,
    /// Layings seen of another, of a thing the seer never gathered.
    pub unknown: u64,
    /// Things brought that served the one who saw them brought, and
    /// those gone unserved.
    pub served: u64,
    /// See [`Tally::served`].
    pub unserved: u64,
}

/// One thing as a mind holds it (a measure).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThingHeld {
    /// The thing.
    pub thing: Thing,
    /// Its own effort in it, millionths of a day of need.
    pub mine: u64,
    /// Each other it saw put effort into it: the effort judged, none
    /// when it cannot judge it.
    pub others: Vec<(BodyId, Option<u64>)>,
}

/// What a mind holds (a measure): the things, and what it expects of
/// what each one brings, per mille.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Belonging {
    /// The things it holds effort in or saw effort put into.
    pub things: Vec<ThingHeld>,
    /// Each one of whose things it lived something, and the chance it
    /// expects the next to serve it.
    pub expects: Vec<(BodyId, i64)>,
}

/// What `body` spent between two readings of its ledger, in millionths
/// of a day of its need: the energy above its rest (its walk, its hours
/// gathering and at work with its hands, as the body burns them) and the
/// fatigue it felt, as the weighing prices a day's toil
/// ([`super::worth::toil_of`]).
fn spent(
    world: &World,
    rules: &Content,
    body: &Body,
    from: &crate::Effort,
    to: &crate::Effort,
) -> u64 {
    let needs = &rules.needs;
    let per_day = u128::from(world.calendar().ticks_per_day().max(1));
    let size = u128::from(body.condition().size_permille.min(1000));
    let ticks = |a: u32, b: u32| u128::from(b.saturating_sub(a));
    let work_kj = ticks(from.gathering, to.gathering) * u128::from(needs.gather_kj_per_hour)
        + ticks(from.hands, to.hands) * u128::from(needs.hands_kj_per_hour);
    let joules = u128::from(to.walked_j.saturating_sub(from.walked_j))
        + work_kj * 24_000 * size / 1000 / per_day;
    let need = u128::from(body.condition().need_j_per_day(needs).max(1));
    let worth = &needs.worth;
    let hours_x100 = u128::from(worth.walk_permille_per_hour) * 100 * ticks(from.ticks, to.ticks)
        + u128::from(worth.tired_permille_per_hour) * u128::from(to.felt.saturating_sub(from.felt));
    let micro = joules * 1_000_000 / need + hours_x100 * 240 / per_day;
    u64::try_from(micro).unwrap_or(u64::MAX)
}

impl Held {
    /// Its body's ledger read: what it spent since the last reading
    /// joins the effort in its arms. The ledger restarts at dawn.
    fn fold(&mut self, world: &World, rules: &Content, body: &Body, today: u32) {
        let Some((day, from)) = self.mark else {
            return;
        };
        let now = world.effort_today(body.id());
        let from = if day == today {
            from
        } else {
            crate::Effort::default()
        };
        self.arms = self
            .arms
            .saturating_add(spent(world, rules, body, &from, &now));
        self.mark = Some((today, now));
    }

    /// Its effort begins to be counted, if it is not.
    fn open(&mut self, world: &World, id: BodyId, today: u32) {
        if self.mark.is_none() {
            self.mark = Some((today, world.effort_today(id)));
        }
    }

    /// The part of the thing `item` it holds each of `hands` to, in
    /// millionths, summing to the whole (law 3's reader, D82): each by
    /// the effort it saw that hand put into it. A hand whose effort it
    /// could not size (a thing it never gathered itself) holds an equal
    /// share, a simplification, named; the hands it could size share
    /// the rest by their efforts.
    pub(super) fn parts(&self, item: ItemId, hands: &[BodyId], at: At) -> Vec<u64> {
        let efforts: Vec<u64> = hands
            .iter()
            .map(|&who| self.efforts.poured_of((Thing::Item(item), who), at))
            .collect();
        let all = u64::try_from(hands.len().max(1)).unwrap_or(u64::MAX);
        let sized = u64::try_from(efforts.iter().filter(|e| **e > 0).count()).unwrap_or(0);
        let sum = efforts
            .iter()
            .fold(0u64, |a, e| a.saturating_add(*e))
            .max(1);
        efforts
            .iter()
            .map(|&e| {
                if e == 0 {
                    1_000_000 / all
                } else {
                    let whole = u128::from(1_000_000 * sized / all);
                    u64::try_from(whole * u128::from(e) / u128::from(sum)).unwrap_or(0)
                }
            })
            .collect()
    }

    /// The thing `thing` that `by` brought served it (law 2): the
    /// occasion of that thing has come, once; a thing it did not see
    /// brought (given by a hand) is an occasion come each time.
    pub(super) fn served(&mut self, by: BodyId, thing: ItemId, at: At) {
        match self.brought.get_mut(&(thing, by)) {
            Some(served) => {
                if !*served {
                    *served = true;
                    self.expects.occasion(by, true, at);
                }
            }
            None => self.expects.occasion(by, true, at),
        }
    }
}

/// What `grams` of the food `material` would have cost the seer `body`
/// to gather, millionths of a day of its need: by the yield it lived
/// and what it believes an hour gathered costs it. None when it never
/// gathered that food itself.
fn judged(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &super::Mind),
    (material, grams): (&str, u32),
) -> Option<u64> {
    let index = u16::try_from(rules.material_index(material)?).ok()?;
    let per_hour = u128::from(mind.stores.lived_grams_per_hour(index)?);
    let (_, hour_j) = super::effort_j(world, rules, body, &mind.effort);
    let need = u128::from(body.condition().need_j_per_day(&rules.needs).max(1));
    let micro = u128::from(grams) * u128::from(hour_j) * 1_000_000 / per_hour.max(1) / need;
    Some(u64::try_from(micro).unwrap_or(u64::MAX))
}

/// Whether `thing` is still there: lying on the ground, or burning.
fn there(world: &World, thing: Thing) -> bool {
    match thing {
        Thing::Item(item) => world
            .item(item)
            .is_some_and(|i| matches!(i.place(), Place::Ground { .. })),
        Thing::Fire(tile) => !world.burning_lying_on(tile).is_empty(),
    }
}

impl Brains {
    /// What the tick's events put into the two counts: a gathering set
    /// to, a load changed, a thing laid by itself or seen laid; at dawn,
    /// what is gone is forgotten and the things brought that never
    /// served are occasions not come.
    pub(super) fn belong_events(&mut self, events: &[Event], world: &World, rules: &Content) {
        let at = At::of(world, rules);
        let today = at.day.0;
        let mut dawn = false;
        // The layings first: a load laid down whole is read before its
        // arms are known empty.
        for event in events {
            match event {
                Event::DayStarted { .. } => dawn = true,
                Event::WorkStarted { body, .. } => {
                    if let Some(mind) = self.minds.get_mut(body) {
                        mind.belong.open(world, *body, today);
                    }
                }
                Event::ItemAdded {
                    item,
                    material,
                    mass_g,
                    at: tile,
                    by: Some(by),
                    ..
                } => self.belong_laid(world, rules, (*item, material, *mass_g), (*tile, *by)),
                Event::Joined {
                    into,
                    material,
                    laid_g,
                    at: tile,
                    by,
                    ..
                } => self.belong_laid(world, rules, (*into, material, *laid_g), (*tile, *by)),
                _ => {}
            }
        }
        for event in events {
            let Event::InventoryChanged { body, load_g, .. } = event else {
                continue;
            };
            let Some(mind) = self.minds.get_mut(body) else {
                continue;
            };
            let held = &mut mind.belong;
            if *load_g == 0 {
                held.arms = 0;
                held.mark = None;
            } else if *load_g > held.load {
                held.open(world, *body, today);
            }
            held.load = *load_g;
        }
        if dawn {
            let tally = &mut self.belong_tally;
            for mind in self.minds.values_mut() {
                let whose = &mind.whose;
                let held = &mut mind.belong;
                let expects = &mut held.expects;
                held.brought.retain(|&(item, by), &mut served| {
                    if whose.saw_lay(item, by) {
                        return true;
                    }
                    if served {
                        tally.served += 1;
                    } else {
                        tally.unserved += 1;
                        expects.occasion(by, false, at);
                    }
                    false
                });
                held.efforts.retain(&|(thing, _)| there(world, thing));
                held.unknown.retain(|&(thing, _)| there(world, thing));
            }
        }
    }

    /// `by` laid `grams` of `material` as or into the thing `item` on
    /// `tile`: its own effort goes into it, and each mind awake in sight
    /// judges it by what it would have cost itself.
    fn belong_laid(
        &mut self,
        world: &World,
        rules: &Content,
        (item, material, grams): (ItemId, &str, u32),
        (tile, by): (Pos, BodyId),
    ) {
        // The dead lay nothing: their things lie where they fell.
        let Some(layer) = world.body(by) else {
            return;
        };
        let at = At::of(world, rules);
        let thing = if world.burning_lying_on(tile).is_empty() {
            Thing::Item(item)
        } else {
            Thing::Fire(tile)
        };
        if let Some(mind) = self.minds.get_mut(&by) {
            let held = &mut mind.belong;
            held.fold(world, rules, layer, at.day.0);
            let before = u64::from(layer.load_g()) + u64::from(grams);
            let give = held
                .arms
                .saturating_mul(u64::from(grams))
                .checked_div(before)
                .unwrap_or(held.arms);
            held.arms -= give.min(held.arms);
            held.efforts.poured((thing, by), give, at);
            self.belong_tally.own += 1;
        }
        let sight = super::sight_at(world, rules, tile);
        for (&seer, mind) in &mut self.minds {
            if seer == by {
                continue;
            }
            let Some(body) = world
                .body(seer)
                .filter(|s| !s.condition().asleep && super::within(s.pos(), tile, sight))
            else {
                continue;
            };
            if let Some(micro) = judged(world, rules, (body, mind), (material, grams)) {
                mind.belong.efforts.poured((thing, by), micro, at);
                self.belong_tally.sized += 1;
            } else {
                mind.belong.unknown.insert((thing, by));
                self.belong_tally.unknown += 1;
            }
            // One more thing it saw that one bring: an occasion under way.
            mind.belong.brought.insert((item, by), false);
        }
    }

    /// The layings counted for the belonging (a measure).
    #[must_use]
    pub fn belong_tally(&self) -> Tally {
        self.belong_tally
    }

    /// What `id` holds of whose the things are and of what it expects
    /// (a measure for the vivarium: never the source of a decision).
    #[must_use]
    pub fn belonging(&self, world: &World, rules: &Content, id: BodyId) -> Option<Belonging> {
        let mind = self.minds.get(&id)?;
        let at = At::of(world, rules);
        let held = &mind.belong;
        let mut things: BTreeMap<Thing, ThingHeld> = BTreeMap::new();
        for ((thing, who), micro, _) in held.efforts.held(at) {
            let entry = things.entry(thing).or_insert(ThingHeld {
                thing,
                mine: 0,
                others: Vec::new(),
            });
            if who == id {
                entry.mine = micro;
            } else if micro > 0 {
                entry.others.push((who, Some(micro)));
            }
        }
        for &(thing, who) in &held.unknown {
            let entry = things.entry(thing).or_insert(ThingHeld {
                thing,
                mine: 0,
                others: Vec::new(),
            });
            if entry.others.iter().all(|&(o, _)| o != who) {
                entry.others.push((who, None));
            }
        }
        Some(Belonging {
            things: things.into_values().collect(),
            expects: held
                .expects
                .held(at)
                .into_iter()
                .map(|(who, _, chance)| (who, chance))
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::Brains;
    use super::{Thing, there};
    use crate::content::Content;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;
    use crate::{BodyId, Event, Intention, ItemId, Pos, Sex, World};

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

    /// One order done, the brains seeing it; the events of the step.
    fn does(
        (world, brains): (&mut World, &mut Brains),
        rules: &Content,
        intention: Intention,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        world.queue(intention);
        world.step(rules, &mut events);
        brains.see_laid(&events, world, rules);
        brains.belong_events(&events, world, rules);
        events
    }

    /// `id` takes `item` up, walks to `to` and lays it there.
    fn carries(
        (world, brains): (&mut World, &mut Brains),
        rules: &Content,
        id: BodyId,
        (item, to): (ItemId, Pos),
    ) {
        does((world, brains), rules, Intention::PickUp { body: id, item });
        world.queue(Intention::move_to(id, to));
        for _ in 0..4000 {
            let mut events = Vec::new();
            world.step(rules, &mut events);
            brains.belong_events(&events, world, rules);
            if world.body(id).unwrap().pos() == to {
                break;
            }
        }
        assert_eq!(world.body(id).unwrap().pos(), to);
        does((world, brains), rules, Intention::Drop { body: id, item });
    }

    /// The small world of « two hands into one heap » (D80 amended 27
    /// December 2026). Two carry berries of the same journée and lay
    /// them on one tile, each under the other's eyes and a third's: the
    /// world holds one heap of both. Each holds it by its own effort and
    /// knows the other's hand in it: « ours », by law 1 alone. Each
    /// keeps it among the heaps it laid, and remembers seeing the other
    /// lay onto it. The third knows two hands; one far away knows none.
    #[test]
    fn a_heap_two_hands_fed_is_ours_in_both_heads() {
        let mut rules = Content::sample();
        rules.needs.walk_j_per_m = 130;
        rules.needs.hunger_per_day = 100;
        rules.needs.kj_per_hunger_point = 100;
        let (hearth, far) = (Pos::new(60, 20), Pos::new(120, 120));
        let (from_a, from_b) = (Pos::new(40, 20), Pos::new(61, 40));
        let (mut world, mut brains, ids) =
            field(&rules, &[from_a, Pos::new(61, 21), Pos::new(62, 20), far]);
        let (a, b, third, away) = (ids[0], ids[1], ids[2], ids[3]);
        let kind = u16::try_from(rules.material_index("berries").unwrap()).unwrap();
        let remembers = |brains: &mut Brains, id, item, grams| {
            brains
                .minds
                .get_mut(&id)
                .unwrap()
                .handwork
                .lay_heap(item, hearth, (kind, grams), 0);
        };
        // The first lays hers, the second watching from a tile away.
        let heap = world.spawn_item("berries", 400, from_a);
        remembers(&mut brains, a, heap, 400);
        carries((&mut world, &mut brains), &rules, a, (heap, hearth));
        // The second fetches his and lays them on the same tile.
        world.queue(Intention::move_to(b, from_b));
        for _ in 0..4000 {
            world.step(&rules, &mut Vec::new());
            if world.body(b).unwrap().pos() == from_b {
                break;
            }
        }
        let more = world.spawn_item("berries", 300, from_b);
        remembers(&mut brains, b, more, 300);
        carries((&mut world, &mut brains), &rules, b, (more, hearth));
        // The world: one heap of both, the second's item no more.
        assert!(world.item(more).is_none());
        assert_eq!(world.item(heap).map(crate::Item::mass_g), Some(700));
        // Law 1, as D80 counts it: each its own effort, and the other's
        // hand (of a size it cannot judge: neither ever gathered berries).
        for (me, other) in [(a, b), (b, a)] {
            let held = brains.belonging(&world, &rules, me).unwrap();
            let ours: Vec<_> = held
                .things
                .iter()
                .filter(|t| t.thing == Thing::Item(heap))
                .collect();
            assert_eq!(ours.len(), 1);
            assert!(ours[0].mine > 0, "its own effort is in the heap");
            assert_eq!(ours[0].others, vec![(other, None)]);
            // Its hands remember the heap as one it laid, and its eyes
            // the other laying onto it.
            let mind = &brains.minds[&me];
            assert!(brains.laid_heap(me, heap));
            assert_eq!(mind.whose.hands(heap), [other]);
        }
        // The third saw two hands lay, and knows two hands; far away, none.
        assert_eq!(brains.minds[&third].whose.hands(heap), [a, b]);
        assert_eq!(
            brains.belonging(&world, &rules, third).unwrap().things[0].others,
            vec![(a, None), (b, None)]
        );
        assert_eq!(brains.minds[&away].whose.hands(heap), []);
    }

    /// The lot's small world. One carries berries forty tiles and lays
    /// them by another, who is awake and in sight and never gathered
    /// berries: the carrier holds the heap its own by what the way cost
    /// its body; the seer knows whose and no size; one far away knows
    /// nothing. The seer eating of it gives it no share, and makes it
    /// expect of what the carrier brings. A heap seen brought and gone
    /// unserved lowers that expectation.
    #[test]
    fn effort_makes_the_tie_and_use_only_feeds_what_is_expected() {
        let mut rules = Content::sample();
        rules.needs.walk_j_per_m = 130;
        rules.needs.hunger_per_day = 100;
        rules.needs.kj_per_hunger_point = 100;
        let (from, by, far) = (Pos::new(20, 20), Pos::new(60, 20), Pos::new(120, 120));
        let (mut world, mut brains, ids) = field(&rules, &[from, Pos::new(61, 20), far]);
        let (carrier, seer, away) = (ids[0], ids[1], ids[2]);
        let berries = world.spawn_item("berries", 600, from);
        carries((&mut world, &mut brains), &rules, carrier, (berries, by));
        let held =
            |brains: &Brains, world: &World, id| brains.belonging(world, &rules, id).unwrap();
        let own = held(&brains, &world, carrier);
        assert_eq!(own.things.len(), 1);
        assert_eq!(own.things[0].thing, Thing::Item(berries));
        // Forty tiles loaded: 130 J a metre and a little more for the
        // load, of a day's need: some hundreds of millionths.
        let law = u64::from(rules.needs.walk_j_per_m) * 40 * 1_000_000
            / world
                .body(carrier)
                .unwrap()
                .condition()
                .need_j_per_day(&rules.needs);
        let mine = own.things[0].mine;
        assert!(
            mine * 10 >= law * 9 && mine < law * 3,
            "{mine} against {law}"
        );
        assert_eq!(own.things[0].others, Vec::new());
        // The seer: the carrier's, of a size it cannot judge.
        let view = held(&brains, &world, seer);
        assert_eq!(view.things.len(), 1);
        assert_eq!(
            (view.things[0].mine, &view.things[0].others[..]),
            (0, &[(carrier, None)][..])
        );
        assert_eq!(view.expects, Vec::new());
        assert_eq!(held(&brains, &world, away).things, Vec::new());
        let tally = brains.belong_tally();
        assert_eq!((tally.own, tally.sized, tally.unknown), (1, 0, 1));
        // The thing serves the seer: no share of it, and an expectation.
        let at = super::At::of(&world, &rules);
        brains
            .minds
            .get_mut(&seer)
            .unwrap()
            .belong
            .served(carrier, berries, at);
        brains
            .minds
            .get_mut(&seer)
            .unwrap()
            .belong
            .served(carrier, berries, at);
        let view = held(&brains, &world, seer);
        assert_eq!(view.things[0].mine, 0, "use gives no share");
        assert_eq!(view.expects, vec![(carrier, 1000)]);
        // More brought onto it, a new occasion, gone before it served:
        // an occasion not come, at the next dawn.
        let more = world.spawn_item("berries", 300, by);
        for intention in [
            Intention::PickUp {
                body: carrier,
                item: more,
            },
            Intention::Drop {
                body: carrier,
                item: more,
            },
            // The heap it joined, taken away whole.
            Intention::PickUp {
                body: carrier,
                item: berries,
            },
        ] {
            does((&mut world, &mut brains), &rules, intention);
        }
        assert!(!there(&world, Thing::Item(berries)));
        brains.see_laid(&[Event::DayStarted { day: 1 }], &world, &rules);
        brains.belong_events(&[Event::DayStarted { day: 1 }], &world, &rules);
        let view = held(&brains, &world, seer);
        let chance = view.expects[0].1;
        assert!(chance > 0 && chance < 1000, "{chance}");
    }

    /// In shadow: outside this module, the brain names it only where
    /// the mind holds it, where the events feed it, where what served is
    /// told to it, and the one reading of a thing's parts by the meal's
    /// weighing (law 3, D82, `heap::against`); nothing else reads it.
    /// The parts of a thing (D82), an edge the runs cannot show apart:
    /// hands it could size share by their efforts; one it could not
    /// holds an equal share, the sized ones the rest.
    #[test]
    fn a_thing_s_parts_follow_the_efforts_seen_and_an_unsized_hand_holds_an_equal_share() {
        use super::super::soi::At;
        let at = At::on((0, 16), 300);
        let (item, a, b, c) = (ItemId(7), BodyId(1), BodyId(2), BodyId(3));
        let mut held = super::Held::default();
        held.efforts.poured((Thing::Item(item), a), 300, at);
        held.efforts.poured((Thing::Item(item), b), 100, at);
        assert_eq!(held.parts(item, &[a, b], at), [750_000, 250_000]);
        assert_eq!(held.parts(item, &[c], at), [1_000_000]);
        assert_eq!(
            held.parts(item, &[a, b, c], at),
            [499_999, 166_666, 333_333]
        );
    }

    #[test]
    fn only_the_meal_s_weighing_reads_the_belonging() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![src.join("brain.rs")];
        for entry in std::fs::read_dir(src.join("brain")).unwrap() {
            files.push(entry.unwrap().path());
        }
        let allowed = [
            "pub mod belong;",
            "belong: belong::Held,",
            "belong: belong::Held::default(),",
            "belong_tally: belong::Tally,",
            "belong_tally: belong::Tally::default(),",
            "self.belong_events(events, world, rules);",
            "mind.belong.served(*by, *item, At::of(world, rules));",
            "mind.belong.served(by, thing, At::of(world, rules));",
            "let parts = mind.belong.parts(item, hands, At::of(world, rules));",
            "if [\"lack.rs\", \"presence.rs\", \"belong.rs\", \"company_day.rs\"].contains(&name.as_str()) {",
        ];
        let mut seen = 0;
        for file in files {
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            if name == "belong.rs" {
                continue;
            }
            let text = std::fs::read_to_string(&file).unwrap();
            for line in text.lines().map(str::trim) {
                if line.starts_with("//") {
                    continue;
                }
                if line.contains("belong") || line.contains("lived_grams_per_hour") {
                    let own = name == "store.rs" && line.contains("fn lived_grams_per_hour");
                    assert!(own || allowed.contains(&line), "{name}: {line}");
                    seen += 1;
                }
            }
        }
        assert_eq!(seen, allowed.len() + 1);
    }
}
