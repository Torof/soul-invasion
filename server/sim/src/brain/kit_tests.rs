//! What one knows without having seen it (O66, N8; 3 December 2026): the
//! founders' waters are a memory of their own, varied by person; a death
//! at a home left is learnt by seeing the body or told at a fire.

use super::{Brains, Sky, day_walk_tiles, far};
use crate::content::{Content, Sex};
use crate::map::{Map, Terrain};
use crate::{BodyId, Calendar, Death, Pos, World};

const CAMP: Pos = Pos::new(40, 40);

/// Grass 256 tiles a side, the camp at (40, 40), a river down column 60
/// and another along row 200; `n` founders of thirty at the camp.
fn camp(n: usize) -> (World, Content, Vec<BodyId>) {
    let mut map = Map::filled(256, 256, Terrain::Grass).with_camp(40, 40);
    for i in 0..256 {
        map.set(Pos::new(60, i), Terrain::Water);
        map.set(Pos::new(i, 200), Terrain::Water);
    }
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let per_year = u64::from(world.calendar().days_per_age_year());
    let ids = (0..n)
        .map(|_| {
            let id = world.spawn_body(CAMP);
            world.set_birth(id, 30 * per_year, Sex::Female);
            id
        })
        .collect();
    (world, Content::sample(), ids)
}

#[test]
fn each_founder_remembers_its_own_waters_real_ones_within_its_days_walk() {
    let (world, rules, ids) = camp(12);
    let mut brains = Brains::new(7);
    let mut sets = Vec::new();
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
        let mind = brains.mind(id).unwrap();
        let reach = day_walk_tiles(
            &world,
            &rules,
            world.body(id).unwrap(),
            Sky::recalled(&world, &rules, 7, id),
        );
        let mut held: Vec<Pos> = mind.drinking_places().map(|p| p.stand).collect();
        assert!(!held.is_empty(), "the river by the camp, remembered");
        for p in mind.drinking_places() {
            assert_eq!(
                world.map().get(p.water),
                Some(Terrain::Water),
                "a real water"
            );
            assert!(far(p.stand, CAMP) <= reach * reach, "within its day's walk");
        }
        held.sort_by_key(|p| (p.x, p.y));
        sets.push(held);
    }
    assert!(
        sets.iter().any(|s| *s != sets[0]),
        "two founders of one camp do not all hold the same waters"
    );
}

#[test]
fn a_newborn_and_a_founder_beyond_any_water_remember_none() {
    let (mut world, rules, ids) = camp(1);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, ids[0], CAMP);
    let born = world.spawn_body(CAMP);
    brains.adopt_born(&world, &rules, born, ids[0]);
    assert_eq!(brains.mind(born).unwrap().drinking_places().count(), 0);
    // A land without water: nothing to remember, it will look for it.
    let dry = Map::filled(64, 64, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), dry);
    let id = world.spawn_body(Pos::new(5, 5));
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(5, 5));
    assert_eq!(brains.mind(id).unwrap().drinking_places().count(), 0);
}

#[test]
fn a_death_at_the_home_left_is_believed_alive_until_told_at_a_fire_or_seen() {
    for told in [true, false] {
        let (mut world, rules, ids) = camp(3);
        let (joiner, friend, knower) = (ids[0], ids[1], ids[2]);
        let mut brains = Brains::new(7);
        for &id in &ids {
            brains.adopt_at(&world, &rules, id, CAMP);
        }
        brains.minds.get_mut(&joiner).unwrap().joined_left = vec![friend];
        // The friend dies far from the joiner, in the knower's sight.
        let far_off = Pos::new(200, 40);
        world.teleport(friend, far_off, &rules, &mut Vec::new());
        world.teleport(knower, Pos::new(198, 40), &rules, &mut Vec::new());
        let mut events = Vec::new();
        world.die(friend, Death::Dehydrated, &rules, &mut events);
        brains.search_events(&events, &rules);
        brains.ties_deaths(&events, &world, &rules);
        assert!(
            brains.deaths.believed_alive(&world, joiner, friend),
            "the tie still pulls the evening of the death"
        );
        assert!(!brains.deaths.believed_alive(&world, knower, friend));
        if told {
            // Told at a fire where both sit.
            brains.sit_among_ids(&[joiner, knower]);
            brains.deaths_told(&world, &rules, &[joiner, knower]);
        } else {
            // It walks by and sees the body.
            world.teleport(joiner, Pos::new(199, 41), &rules, &mut Vec::new());
            brains.ties_deaths(&[], &world, &rules);
        }
        assert!(!brains.deaths.believed_alive(&world, joiner, friend));
        let learnt = brains.deaths_learnt();
        assert_eq!(learnt.len(), 1);
        assert_eq!(
            (learnt[0].body, learnt[0].dead, learnt[0].told),
            (joiner, friend, told)
        );
    }
}

#[test]
fn a_fire_with_nobody_who_knows_tells_nothing() {
    let (mut world, rules, ids) = camp(3);
    let (joiner, friend, other) = (ids[0], ids[1], ids[2]);
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    brains.minds.get_mut(&joiner).unwrap().joined_left = vec![friend];
    world.teleport(friend, Pos::new(200, 40), &rules, &mut Vec::new());
    let mut events = Vec::new();
    world.die(friend, Death::Dehydrated, &rules, &mut events);
    brains.search_events(&events, &rules);
    brains.ties_deaths(&events, &world, &rules);
    brains.sit_among_ids(&[joiner, other]);
    brains.deaths_told(&world, &rules, &[joiner, other]);
    assert!(brains.deaths.believed_alive(&world, joiner, friend));
    assert_eq!(brains.deaths_learnt().len(), 0);
}

#[test]
fn a_sister_or_a_figure_dead_away_is_believed_alive_where_last_seen_until_seen_or_told() {
    // D5 and E4 (the whisper audit, 12 December 2026): one held in its
    // notebook, its sister here, or its figure, dies away: believed alive
    // until it sees the body or is told by one within earshot.
    let (mut world, rules, ids) = camp(4);
    let (me, sister, knower, deaf) = (ids[0], ids[1], ids[2], ids[3]);
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    let mind = brains.minds.get_mut(&me).unwrap();
    mind.learn_kin(sister, super::circle::Kinship::Sibling, 0);
    mind.figure = Some(sister);
    mind.figure_seen = Some(CAMP);
    world.teleport(sister, Pos::new(200, 40), &rules, &mut Vec::new());
    world.teleport(knower, Pos::new(198, 40), &rules, &mut Vec::new());
    let mut events = Vec::new();
    world.die(sister, Death::Dehydrated, &rules, &mut events);
    brains.search_events(&events, &rules);
    brains.ties_deaths(&events, &world, &rules);
    assert!(brains.deaths.believed_alive(&world, me, sister));
    // Its figure still, believed where it last saw her.
    let mind = brains.mind(me).unwrap();
    assert_eq!((mind.figure, mind.figure_seen), (Some(sister), Some(CAMP)));
    // One out of its earshot tells it nothing.
    world.teleport(knower, CAMP, &rules, &mut Vec::new());
    brains.sit_among(&[(CAMP, vec![me]), (Pos::new(100, 100), vec![knower, deaf])]);
    brains.deaths_told(&world, &rules, &[me, knower, deaf]);
    assert!(brains.deaths.believed_alive(&world, me, sister));
    // Told within earshot: learnt, and the figure let go.
    brains.sit_among_ids(&[me, knower]);
    brains.deaths_told(&world, &rules, &[me, knower]);
    assert!(!brains.deaths.believed_alive(&world, me, sister));
    assert_eq!(brains.mind(me).unwrap().figure, None);
}

#[test]
fn kin_are_known_by_a_birth_lived_and_by_being_told_within_earshot() {
    // D6 (12 December 2026): the mother knows her newborn borne; its
    // elder sister, told by her mother at the talk, knows it her sister;
    // nobody reads the world's parents.
    let (mut world, rules, ids) = camp(3);
    let (mother, elder, stranger) = (ids[0], ids[1], ids[2]);
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    world.set_parents(elder, Some(mother), None);
    brains
        .minds
        .get_mut(&mother)
        .unwrap()
        .learn_kin(elder, super::circle::Kinship::Child, 0);
    let born = world.spawn_body(CAMP);
    world.set_parents(born, Some(mother), None);
    brains.adopt_born(&world, &rules, born, mother);
    let m = brains.mind(mother).unwrap();
    assert!(m.knows_kin(born, super::circle::Kinship::Child));
    // The elder, not told yet, knows nothing of it, nor of her mother.
    assert_eq!(brains.mind(elder).unwrap().known_kin, vec![]);
    brains.sit_among_ids(&[mother, elder]);
    brains.kin_told(&world);
    let e = brains.mind(elder).unwrap();
    assert!(e.knows_kin(mother, super::circle::Kinship::Parent));
    assert!(e.knows_kin(born, super::circle::Kinship::Sibling));
    // Kin, but weighing only what was lived: nothing yet.
    assert_eq!(e.close(born).map(|c| (c.kin, c.weight)), Some((true, 0)));
    assert_eq!(brains.mind(stranger).unwrap().known_kin, vec![]);
}

fn mind(brains: &mut Brains, id: BodyId) -> &mut super::Mind {
    brains.minds.get_mut(&id).unwrap()
}

#[test]
fn the_father_is_a_belief_each_man_counts_back_at_the_birth_and_none_reads_the_register() {
    // 29 December 2026 (the project lead: « Je crois que c'est mon
    // enfant, jusqu'à sa naissance, parce qu'à sa naissance, je fais une
    // pesée. Est-ce que c'est à peu près la durée de quand j'ai couché
    // avec elle? Si la réponse est oui, alors c'est mon enfant. »). One
    // mother, three men: one whose act falls where the child must have
    // begun, one whose act came while she was already with child, one
    // who made none and whom the world's register writes the father.
    use super::circle::{Kinship, Shared};
    let (mut world, mut rules, ids) = camp(6);
    (
        rules.needs.life.pregnancy_quarters,
        rules.needs.life.conceive_window_days,
        rules.needs.life.shows_after_permille,
    ) = (3, 5, 400);
    let (mother, early, late, written) = (ids[0], ids[1], ids[2], ids[3]);
    // One more man whose act falls where the child began, who was never
    // told how long a child takes nor that one comes of an act; and a
    // woman whose child began this very journée.
    let (untold, just) = (ids[4], ids[5]);
    let per_year = u64::from(world.calendar().days_per_age_year());
    for &man in &[early, late, written, untold] {
        world.set_birth(man, 30 * per_year, Sex::Male);
    }
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    let life = &rules.needs.life;
    let pregnancy = i64::from(life.pregnancy_quarters) * i64::try_from(per_year).unwrap() / 4;
    let window = i64::from(life.conceive_window_days);
    let today = world.today();
    // What each lived: an act a pregnancy and a journée ago; an act
    // yesterday; none.
    mind(&mut brains, early)
        .pages
        .act(mother, today - pregnancy - 1);
    mind(&mut brains, late).pages.act(mother, today - 1);
    mind(&mut brains, untold)
        .pages
        .act(mother, today - pregnancy - 1);
    mind(&mut brains, early).pages.act(just, today - 1);
    // What their people's word left in each head (the start kit), but
    // the one never told.
    brains.founders_lore(&world, &rules);
    mind(&mut brains, untold).child = super::child::Lore::default();
    let at = super::soi::At::of(&world, &rules);
    assert_eq!(mind(&mut brains, early).child.length(at), Some(pregnancy));
    assert_eq!(mind(&mut brains, untold).child.length(at), None);
    let seen = |who: BodyId| Shared {
        who,
        points: 1000,
        at: None,
        born: 0,
        lay: None,
    };
    // She is seen with child: who holds an act made with her believes
    // the child to come his, whenever it was; the third does not, nor a
    // woman who lay with her.
    assert!(world.set_pregnant(mother, today - pregnancy, written));
    // What is evident of a body is what the body shows: a child begun
    // today shows nothing, whatever act he holds.
    assert!(world.set_pregnant(just, today, written));
    assert!(world.shows_with_child(&rules, world.body(mother).unwrap()));
    assert!(!world.shows_with_child(&rules, world.body(just).unwrap()));
    for &man in &[early, late, written, untold] {
        mind(&mut brains, man).note_kin(
            &world,
            &rules,
            (None, true),
            &[seen(mother), seen(just)],
            (window, at),
        );
    }
    let waits = |brains: &Brains, id| brains.mind(id).unwrap().expecting.len();
    assert_eq!(
        [early, late, written, untold].map(|m| waits(&brains, m)),
        [1, 1, 0, 0],
        "an act held and the belly seen; no act; one who does not hold that a child comes of an act"
    );
    // The birth seen, the newborn in her arms: each counts back.
    let born = world.spawn_body(CAMP);
    world.set_birth(born, 0, Sex::Male);
    world.set_parents(born, Some(mother), Some(written));
    brains.adopt_born(&world, &rules, born, mother);
    assert!(world.carry(mother, born));
    for &man in &[early, late, written, untold] {
        mind(&mut brains, man).note_kin(
            &world,
            &rules,
            (None, true),
            &[seen(mother), seen(born)],
            (window, at),
        );
    }
    let his = |brains: &Brains, id| brains.mind(id).unwrap().knows_kin(born, Kinship::Child);
    assert_eq!(
        [early, late, written, untold].map(|m| his(&brains, m)),
        [true, false, false, false],
        "his act falls where the child began by the length he holds; too late; the register's \
         father, no act; one who holds no length counts nothing back"
    );
    // The belief of the child to come is dropped at the birth, yes or no.
    assert_eq!([waits(&brains, early), waits(&brains, late)], [0, 0]);
    assert_eq!(brains.hold_theirs(&world, born), vec![early]);
    // Its other parent, to him: the one he saw carrying it.
    let other =
        |brains: &Brains, id| -> Vec<BodyId> { brains.mind(id).unwrap().others.of(born).collect() };
    assert_eq!(other(&brains, early), vec![mother]);
    assert_eq!(other(&brains, late), vec![]);
    // The child holds its father the man who tells it so at the talk,
    // never the register's.
    brains.sit_among_ids(&[born, early, late, written]);
    brains.kin_told(&world);
    let child = brains.mind(born).unwrap();
    assert!(child.knows_kin(early, Kinship::Parent));
    assert!(!child.knows_kin(written, Kinship::Parent) && !child.knows_kin(late, Kinship::Parent));
}

#[test]
fn the_mother_believes_the_father_the_men_of_her_acts_in_the_window_before_her_body_told_her() {
    // D49, amended 30 December 2026 (the mirror of the father's belief;
    // the project lead: « je suis d'accord pour toi pour l'étape 5 avec
    // ta suggestion que la mère est un miroir du père pour sa
    // croyance »). One mother, three men: two whose acts fall in her
    // body's window before the dawn it told her a child had begun, one
    // whose act is older, whom the world's register writes the father.
    let (mut world, mut rules, ids) = camp(4);
    rules.needs.life.conceive_window_days = 5;
    // The dawn of the notebooks is lived (`feel_own`).
    rules.needs.fire = crate::content::Fire::placeholders();
    rules.needs.moving.circle_size = 40;
    let (mother, near, edge, before) = (ids[0], ids[1], ids[2], ids[3]);
    let per_year = u64::from(world.calendar().days_per_age_year());
    for &man in &[near, edge, before] {
        world.set_birth(man, 30 * per_year, Sex::Male);
    }
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    let today = world.today();
    let m = mind(&mut brains, mother);
    m.pages.act(near, today - 1);
    m.pages.act(edge, today - 5);
    m.pages.act(before, today - 6);
    // Her body tells her at the dawn: she holds the two, not the third.
    assert!(world.set_pregnant(mother, today, before));
    brains.feel_own(&world, &rules, &[]);
    // The birth she lives: they are its father to her, none to tell of
    // which; the register's father is read by no head.
    let born = world.spawn_body(CAMP);
    world.set_birth(born, 0, Sex::Male);
    world.set_parents(born, Some(mother), Some(before));
    brains.adopt_born(&world, &rules, born, mother);
    let held: Vec<BodyId> = brains.mind(mother).unwrap().others.of(born).collect();
    assert_eq!(held, vec![near, edge]);
}

#[test]
fn how_long_a_child_takes_and_what_an_act_gives_are_lived_and_told_at_the_fire() {
    // The case no run shows (nobody born in a run is grown at its end): a
    // head that holds nothing takes both beliefs from the word of one who
    // lived them, and each occasion lived moves what an act is expected
    // to give (the project lead, 22 December 2026: « une déception fait
    // baisser l'espoir et un succès le fait monter »).
    let (world, rules, ids) = camp(2);
    let (mother, girl) = (ids[0], ids[1]);
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    let at = super::soi::At::of(&world, &rules);
    let holds = |brains: &Brains, id| brains.child_lore(&world, &rules, id);
    assert_eq!(holds(&brains, mother), (false, false));
    // She lived it: a child begun in her, an act that gave it, the birth
    // six journées later.
    let m = mind(&mut brains, mother);
    assert!(m.child.began(4) && !m.child.began(5));
    m.child.act(true, at);
    let since = m.child.ended().unwrap();
    m.child.bore(since, 10, at);
    assert_eq!(m.child.length(at), Some(6));
    assert_eq!(holds(&brains, mother), (true, true));
    assert_eq!(holds(&brains, girl), (false, false));
    // Told at the fire: the girl holds both from then.
    brains.sit_among_ids(&[mother, girl]);
    brains.child_told(&world, &rules, &[mother, girl]);
    assert_eq!(holds(&brains, girl), (true, true));
    assert_eq!(mind(&mut brains, girl).child.length(at), Some(6));
    // Told once: nothing new to tell at the next fire.
    let before = mind(&mut brains, girl).child;
    brains.child_told(&world, &rules, &[mother, girl]);
    assert_eq!(mind(&mut brains, girl).child, before);
    // Acts held no more with no child come: the hope goes down.
    let chance = |brains: &mut Brains| mind(brains, mother).child.chance(at);
    let first = chance(&mut brains);
    mind(&mut brains, mother).child.act(false, at);
    mind(&mut brains, mother).child.act(false, at);
    assert!(chance(&mut brains) < first, "{first}");
}
