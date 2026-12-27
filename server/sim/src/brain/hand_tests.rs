//! The body's hand at its mouth (D83): the small world of the law.

use super::circle::Close;
use super::far::Fars;
use super::hand::{self, From};
use super::heap::against;
use super::{Brains, Stores};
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
    world.tick.0 = world.calendar().ticks_per_day() / 2;
    world.step(rules, &mut Vec::new());
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt(&world, rules, id);
    }
    (world, brains, ids)
}

/// `id`'s body hungry of `points`, as hunger is read from it.
fn hungry(world: &mut World, rules: &Content, id: BodyId, points: u32) {
    let body = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
    body.condition.deficit_j =
        u64::from(points) * u64::from(rules.needs.kj_per_hunger_point) * 1000;
    body.condition.hunger = Gauge::at(points);
    body.condition.press_at(points);
}

/// What the hand of `id` takes now, if its body is at a mouthful.
fn takes(world: &World, rules: &Content, brains: &Brains, id: BodyId) -> Option<(ItemId, From)> {
    let (body, mind) = (world.body(id).unwrap(), &brains.minds[&id]);
    hand::open(rules, body, mind)
        .then(|| hand::takes(world, rules, (id, body), mind))
        .flatten()
}

/// The law in one small world (D83, 27 December 2026). Three in a
/// field at noon. One carries berries: not hungry, its hand leaves them;
/// hungry, it eats them with no thought of a meal, and stops when its
/// body says enough. One stands a tile from a heap it saw the third lay:
/// a stranger's, its hand takes it as food nobody laid; the layer close
/// to it and a far moment held, its hand is held back while what the
/// layer loses outweighs the hunger its body says (a small hunger: the
/// mouthful is all the layer's far moment's), and takes it once its
/// hunger outweighs it (a great hunger: more than the heap holds for
/// anyone). A heap two tiles away is under no hand.
#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one small world, the law's cases in turn"
)]
fn a_hungry_body_eats_what_is_under_its_hand_and_its_head_holds_it_back_only_for_another_s_loss() {
    let mut rules = Content::sample();
    rules.needs.moving.circle_size = 12;
    // The content's median fear of losing (Brown et al.).
    rules.needs.temperament.loss_median_percent = 169;
    let at = [Pos::new(20, 20), Pos::new(60, 60), Pos::new(61, 60)];
    let (mut world, mut brains, ids) = field(&rules, &at);
    let (carrier, me, layer) = (ids[0], ids[1], ids[2]);
    // What it carries.
    let berries = world.spawn_item("berries", 300, at[0]);
    world.queue(Intention::PickUp {
        body: carrier,
        item: berries,
    });
    world.step(&rules, &mut Vec::new());
    assert_eq!(takes(&world, &rules, &brains, carrier), None, "not hungry");
    hungry(&mut world, &rules, carrier, 60);
    assert_eq!(
        takes(&world, &rules, &brains, carrier),
        Some((berries, From::Carried))
    );
    let (mut events, mut ate) = (Vec::new(), 0);
    for _ in 0..20 {
        events.clear();
        world.step(&rules, &mut events);
        ate += events
            .iter()
            .filter(|e| matches!(e, Event::BodyAte { body, .. } if *body == carrier))
            .count();
        for (body, decision) in brains.think(&world, &rules, &events) {
            if body == carrier {
                world.queue(decision.intention);
            }
        }
    }
    assert_eq!(ate, 1, "its berries, one mouthful");
    assert_eq!(world.body(carrier).unwrap().inventory().count(), 0);
    assert_eq!(brains.minds[&carrier].going, None, "no meal was thought");
    // Another's heap at its hand.
    let heap = world.spawn_item("berries", 2000, at[2]);
    for intention in [
        Intention::PickUp {
            body: layer,
            item: heap,
        },
        Intention::Drop {
            body: layer,
            item: heap,
        },
    ] {
        events.clear();
        world.queue(intention);
        world.step(&rules, &mut events);
        brains.see_laid(&events, &world, &rules);
    }
    {
        let mind = brains.minds.get_mut(&me).unwrap();
        assert_eq!(mind.whose.hands(heap), [layer]);
        mind.food.insert(heap, (at[2], 1000));
        mind.stores = Stores::kit(&world, &rules, 7, me);
        mind.far = Fars::one(1, (30_000, 0), 1000, 16);
    }
    hungry(&mut world, &rules, me, 2);
    let lying = Some((heap, From::Lying));
    assert_eq!(takes(&world, &rules, &brains, me), lying, "a stranger's");
    let born = world.body(layer).unwrap().born_day();
    brains.minds.get_mut(&me).unwrap().own.push(Close {
        who: layer,
        weight: 500_000,
        peak: 500_000,
        help: 0,
        help_peak: 0,
        kin: false,
        child: false,
        born,
        at: None,
        seen: None,
        gone_from: None,
    });
    let weighed = |world: &World, brains: &Brains| {
        let body = world.body(me).unwrap();
        let c = body.condition();
        let room = c.room_j(&rules.needs);
        let hunger = room * 1_000_000 / c.need_j_per_day(&rules.needs);
        let loss = against(
            world,
            &rules,
            (body, &brains.minds[&me]),
            heap,
            1000.min(room / 1000),
        );
        (i64::try_from(hunger).unwrap(), loss)
    };
    let (hunger, loss) = weighed(&world, &brains);
    assert!(loss > hunger && hunger > 0, "{loss} against {hunger}");
    assert_eq!(takes(&world, &rules, &brains, me), None, "held back");
    hungry(&mut world, &rules, me, 90);
    let (hunger, loss) = weighed(&world, &brains);
    assert!(loss <= hunger, "{loss} against {hunger}");
    assert_eq!(
        takes(&world, &rules, &brains, me),
        lying,
        "its hunger outweighs"
    );
    // Two tiles away: under no hand.
    brains.minds.get_mut(&me).unwrap().own.clear();
    world.queue(Intention::Teleport {
        body: me,
        target: Pos::new(63, 60),
    });
    world.step(&rules, &mut Vec::new());
    assert_eq!(
        takes(&world, &rules, &brains, me),
        None,
        "a walk is weighed"
    );
}

/// Runs the world and its brains `ticks` turns; the mouthfuls of `id`.
fn live(world: &mut World, rules: &Content, brains: &mut Brains, id: BodyId, ticks: u32) -> usize {
    let (mut events, mut ate) = (Vec::new(), 0);
    for _ in 0..ticks {
        events.clear();
        world.step(rules, &mut events);
        ate += events
            .iter()
            .filter(|e| matches!(e, Event::BodyAte { body, .. } if *body == id))
            .count();
        for (_, decision) in brains.think(world, rules, &events) {
            world.queue(decision.intention);
        }
    }
    ate
}

/// The law in one small world (D84, 27 December 2026). One sits three
/// tiles from berries it knows, not hungry: no meal is thought. Its body
/// says « hungry », and nothing else happens in the world: its head hears
/// it, weighs, walks the three tiles, and its hand eats. Its body says
/// enough: it walks to no other food, the berries lying three tiles
/// farther stay where they are. (The night is the runs' to show: in this
/// world a body in the dark sleeps.)
#[test]
fn its_head_hears_the_hunger_its_body_says_walks_to_the_food_and_stops_when_its_body_says_enough() {
    let rules = Content::sample();
    let at = Pos::new(20, 20);
    let (near_at, far_at) = (Pos::new(23, 20), Pos::new(26, 20));
    let (mut world, mut brains, ids) = field(&rules, &[at]);
    let me = ids[0];
    let near = world.spawn_item("berries", 2000, near_at);
    let far = world.spawn_item("berries", 2000, far_at);
    assert_eq!(live(&mut world, &rules, &mut brains, me, 30), 0);
    assert_eq!(world.body(me).unwrap().pos(), at, "not hungry, it stays");
    assert!(brains.minds[&me].food.contains_key(&near), "it knows them");
    // Its appetite alone, nothing pressing yet: the hunger of a few
    // hours after a meal.
    hungry(&mut world, &rules, me, 60);
    let body = world.bodies.iter_mut().find(|b| b.id() == me).unwrap();
    body.condition.press_at(0);
    assert!(body.condition().hungry(&rules.needs), "its body says it");
    assert_eq!(body.condition().pressing_points(&rules.needs), 0);
    // The line whose crossing wakes its head is that signal; the hunger
    // that weighs a minute of work, which it read before, says nothing.
    let body = world.body(me).unwrap();
    assert!(super::pasts_of(&world, body, &rules).1, "its head hears it");
    assert!(!super::feels_hungry(&world, &rules, body, brains.mind(me)));
    let ate = live(&mut world, &rules, &mut brains, me, 60);
    assert!(ate > 0, "it walked to the berries and ate");
    let c = world.body(me).unwrap().condition();
    assert!(!c.hungry(&rules.needs), "its body says enough");
    for _ in 0..120 {
        live(&mut world, &rules, &mut brains, me, 1);
        let here = world.body(me).unwrap().pos();
        assert!(
            !super::within(here, far_at, 1),
            "sated, it walks to no other food: {here:?}"
        );
    }
    assert!(world.item(far).is_some(), "the far berries untouched");
    assert!(world.item(near).is_some(), "a meal, not the heap");
}
