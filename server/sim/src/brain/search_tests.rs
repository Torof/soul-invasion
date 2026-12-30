//! The search for an absent kin (D56, amended 27 November 2026): noticed
//! at the fire, searched where it was last seen or said it went, never
//! where it is; the infant found by its dead mother brought home.

use super::search::SearchStep;
use super::{Act, Brains, Decision, Mind, News, Plan, Turn, place_centre, place_of, place_side};
use crate::content::{Content, Search, Sex};
use crate::map::{Map, Terrain};
use crate::{BodyId, Calendar, Death, Event, Intention, Pos, World};

pub(super) const CAMP: Pos = Pos::new(5, 5);

/// A field of grass 256 tiles a side, the camp at (5, 5); a husband and
/// his wife of thirty at the camp, piloted; the search in the content.
pub(super) fn couple() -> (World, Content, Brains, BodyId, BodyId) {
    let map = Map::filled(256, 256, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(
        Calendar::new(1, 7200).unwrap().with_cycle(50, 1).unwrap(),
        map,
    );
    let husband = world.spawn_body(Pos::new(5, 5));
    let wife = world.spawn_body(Pos::new(6, 5));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(husband, 30 * per_year, Sex::Male);
    world.set_birth(wife, 30 * per_year, Sex::Female);
    for (a, b) in [(husband, wife), (wife, husband)] {
        let index = world.index_of(a).unwrap();
        world.bodies[index].spouse = Some(b);
    }
    // The content's own needs: its ages make an infant.
    let mut rules = Content::sample();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules.needs.search = Some(Search {
        ..Search::placeholders()
    });
    let mut brains = Brains::new(7);
    // Each holds the other as its refuge (lot 9, step 4, 30 December
    // 2026: the tie is read in the head, no longer on the world's label).
    for (id, other) in [(husband, wife), (wife, husband)] {
        brains.adopt_at(&world, &rules, id, CAMP);
        brains
            .minds
            .get_mut(&id)
            .unwrap()
            .holds_as_refuge(&rules, other);
    }
    (world, rules, brains, husband, wife)
}

/// Lot 9, step 4 (30 December 2026): the one missed is the one the head
/// holds as its refuge, whoever the world wrote as its spouse.
#[test]
fn a_head_misses_the_one_it_holds_as_its_refuge_not_its_written_spouse() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let other = world.spawn_body(Pos::new(5, 6));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(other, 30 * per_year, Sex::Female);
    brains.adopt_at(&world, &rules, other, CAMP);
    // The world writes the husband's spouse as the wife; his head holds
    // the other as its refuge, and nothing of the wife.
    let mind = brains.minds.get_mut(&husband).unwrap();
    mind.own.clear();
    mind.pages = super::page::Pages::default();
    mind.holds_as_refuge(&rules, other);
    let all = [(CAMP, vec![husband, wife, other])];
    brains.sit_among(&all);
    brains.fire_absent(&world, &rules, &all);
    let kin = &brains.minds[&husband].kin;
    assert!(kin.contains_key(&other), "its refuge is noted");
    assert!(!kin.contains_key(&wife), "its written spouse is not");
    // Both gone the next day: it misses the one it holds.
    put(&mut world, &rules, wife, Pos::new(200, 200));
    put(&mut world, &rules, other, Pos::new(200, 100));
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    let missed: Vec<BodyId> = steps(&mut brains)
        .into_iter()
        .filter(|(p, _, step)| *p == husband && matches!(step, SearchStep::Noticed { .. }))
        .map(|(_, who, _)| who)
        .collect();
    assert_eq!(missed, [other]);
    // Its refuge become another (the wife), the record follows: the
    // other's is freed, the wife's is made.
    put(&mut world, &rules, wife, Pos::new(6, 5));
    let mind = brains.minds.get_mut(&husband).unwrap();
    mind.own.clear();
    mind.pages = super::page::Pages::default();
    mind.holds_as_refuge(&rules, wife);
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    let kin = &brains.minds[&husband].kin;
    assert!(!kin.contains_key(&other), "no longer its refuge: freed");
    assert!(kin.contains_key(&wife));
}

pub(super) fn put(world: &mut World, rules: &Content, id: BodyId, at: Pos) {
    world.teleport(id, at, rules, &mut Vec::new());
    assert_eq!(world.body(id).unwrap().pos(), at);
}

pub(super) fn next_day(world: &mut World) {
    world.tick.0 += world.calendar().ticks_per_day();
}

/// What `id` said this morning: alone, to the place of `to`.
fn says(world: &World, rules: &Content, mind: &mut Mind, to: Pos) {
    mind.plan = Some(Plan {
        day: u32::try_from(world.today()).unwrap(),
        act: Act::Alone,
        place: Some(place_of(to, place_side(rules))),
        leader: None,
        octant: 0,
        legs: 0,
        done: false,
        asked: None,
        moving: false,
    });
}

pub(super) fn steps(brains: &mut Brains) -> Vec<(BodyId, BodyId, SearchStep)> {
    brains
        .news()
        .into_iter()
        .filter_map(|n| match n {
            News::Search {
                body, who, step, ..
            } => Some((body, who, step)),
            _ => None,
        })
        .collect()
}

/// The searcher's turn by day, and what it told.
fn turn(
    world: &World,
    rules: &Content,
    brains: &mut Brains,
    id: BodyId,
) -> (Option<Decision>, Vec<SearchStep>) {
    let body = world.body(id).unwrap();
    let mind = brains.minds.get_mut(&id).unwrap();
    let mut news = Vec::new();
    let turn = super::search::turn(world, rules, (id, body, body.pos()), mind, false, &mut news);
    let told = news
        .into_iter()
        .filter_map(|n| match n {
            News::Search { step, .. } => Some(step),
            _ => None,
        })
        .collect();
    match turn {
        Turn::Decide(decision) => (decision, told),
        _ => (None, told),
    }
}

fn walks_to(decision: Option<&Decision>) -> Option<Pos> {
    match decision?.intention {
        Intention::MoveTo { target, .. } => Some(target),
        _ => None,
    }
}

/// One tick of the world with `intention` asked.
fn ask(world: &mut World, rules: &Content, intention: Intention) -> Vec<Event> {
    let mut events = Vec::new();
    world.queue(intention);
    world.step(rules, &mut events);
    events
}

#[test]
fn without_the_content_s_section_nobody_notes_nor_notices() {
    let (mut world, mut rules, mut brains, husband, wife) = couple();
    rules.needs.search = None;
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    assert!(brains.minds[&husband].kin.is_empty());
    assert!(brains.minds[&husband].search.is_none());
    assert_eq!(steps(&mut brains), []);
}

#[test]
fn it_goes_where_she_said_she_went_not_where_she_is() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let said = Pos::new(150, 5);
    says(&world, &rules, brains.minds.get_mut(&wife).unwrap(), said);
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    assert_eq!(steps(&mut brains), [], "both at the fire");
    // She is somewhere else altogether, out of anyone's sight.
    let truly = Pos::new(5, 200);
    put(&mut world, &rules, wife, truly);
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    let told = steps(&mut brains);
    assert!(matches!(
        told[0],
        (h, w, SearchStep::Noticed { nights: 1, said: true, kin: 1, stayed: None, .. }) if h == husband && w == wife
    ));
    assert!(matches!(told[1], (h, w, SearchStep::Begun { .. }) if h == husband && w == wife));
    brains.watch_searches(&world, &rules);
    let (decision, _) = turn(&world, &rules, &mut brains, husband);
    let to = place_centre(place_of(said, place_side(&rules)), place_side(&rules));
    assert_eq!(walks_to(decision.as_ref()), Some(to), "the place she said");
    assert_ne!(walks_to(decision.as_ref()), Some(truly));
    // One search an absence: the next dawn begins none.
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    assert_eq!(steps(&mut brains), []);
}

#[test]
fn with_no_place_said_it_goes_to_the_last_place_it_saw_her_not_where_she_is() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    // By day he sees her within his sight, there.
    let seen = Pos::new(50, 5);
    put(&mut world, &rules, wife, seen);
    let mind = brains.minds.get_mut(&husband).unwrap();
    super::search::see_kin(&world, &rules, CAMP, mind);
    // Then she goes on, out of his sight: he does not know where.
    let truly = Pos::new(120, 200);
    put(&mut world, &rules, wife, truly);
    super::search::see_kin(&world, &rules, CAMP, mind);
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    let (decision, _) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(walks_to(decision.as_ref()), Some(seen), "where he saw her");
    // Standing there and seeing nothing of her, the search is over.
    put(&mut world, &rules, husband, seen);
    brains.watch_searches(&world, &rules);
    let (decision, told) = turn(&world, &rules, &mut brains, husband);
    assert!(decision.is_none());
    assert_eq!(told, [SearchStep::NotFound { reached: true }]);
    assert!(brains.minds[&husband].search.is_none());
}

#[test]
fn one_last_seen_at_the_camp_with_no_place_said_is_noticed_but_not_searched() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    put(&mut world, &rules, wife, Pos::new(200, 200));
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    let told = steps(&mut brains);
    assert_eq!(
        told,
        [(
            husband,
            wife,
            SearchStep::Noticed {
                tie: super::Tie::Spouse,
                nights: 1,
                said: false,
                kin: 1,
                stayed: Some(super::Stayed::Camp),
            }
        )]
    );
    assert!(brains.minds[&husband].search.is_none(), "nowhere to go to");
}

#[test]
fn seeing_her_alive_on_its_way_ends_the_search_with_nothing_more() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    says(
        &world,
        &rules,
        brains.minds.get_mut(&wife).unwrap(),
        Pos::new(150, 5),
    );
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    put(&mut world, &rules, wife, Pos::new(100, 5));
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    brains.watch_searches(&world, &rules);
    assert!(
        brains.minds[&husband].search.is_some(),
        "out of his sight from the camp: he sets off"
    );
    put(&mut world, &rules, husband, Pos::new(60, 5));
    brains.minds.get_mut(&husband).unwrap().due = false;
    brains.watch_searches(&world, &rules);
    assert!(brains.minds[&husband].due, "seen: a thought");
    let (decision, told) = turn(&world, &rules, &mut brains, husband);
    assert!(decision.is_none());
    assert_eq!(told, [SearchStep::FoundAlive]);
    assert!(brains.minds[&husband].search.is_none());
}

#[test]
fn by_her_body_it_takes_up_her_infant_carries_it_home_and_gives_it_to_a_nursing_woman() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let aunt = world.spawn_body(Pos::new(7, 7));
    let infant = world.spawn_body(Pos::new(6, 6));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(aunt, 40 * per_year, Sex::Female);
    world.set_birth(infant, 20, Sex::Female);
    world.set_parents(infant, Some(wife), Some(husband));
    brains.kin_lived(&world);
    assert!(world.carry(wife, infant));
    brains.adopt_at(&world, &rules, aunt, CAMP);
    let said = Pos::new(150, 5);
    says(&world, &rules, brains.minds.get_mut(&wife).unwrap(), said);
    brains.sit_among(&[(CAMP, vec![husband, wife, aunt])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, aunt])]);
    // She dies short of the place she said, her infant on her: too far
    // from any woman, it is left there.
    let died = Pos::new(120, 8);
    put(&mut world, &rules, wife, died);
    world.step(&rules, &mut Vec::new());
    let mut events = Vec::new();
    world.die(wife, Death::Dehydrated, &rules, &mut events);
    brains.search_events(&events, &rules);
    assert_eq!(world.body(infant).unwrap().carried_by(), None);
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband, aunt])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, aunt])]);
    let told = steps(&mut brains);
    assert_eq!(
        told.iter()
            .filter(|t| matches!(t.2, SearchStep::Begun { .. }))
            .map(|t| t.0)
            .collect::<Vec<_>>(),
        [husband],
        "her husband goes, nobody else"
    );
    // From the camp he sees nothing of her: he walks to the place said.
    brains.watch_searches(&world, &rules);
    let (decision, told) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(told, []);
    assert!(walks_to(decision.as_ref()).is_some_and(|to| to.x > 120));
    // On his way her body comes within his sight: he goes to the infant.
    put(&mut world, &rules, husband, Pos::new(90, 5));
    brains.watch_searches(&world, &rules);
    let (decision, told) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(told, [SearchStep::FoundDead]);
    assert_eq!(walks_to(decision.as_ref()), Some(died));
    // Beside it, he takes it up.
    put(&mut world, &rules, husband, Pos::new(121, 8));
    let (decision, _) = turn(&world, &rules, &mut brains, husband);
    let take = decision.unwrap().intention;
    assert_eq!(
        take,
        Intention::Carry {
            body: husband,
            infant,
            carrier: husband
        }
    );
    ask(&mut world, &rules, take);
    assert_eq!(world.body(infant).unwrap().carried_by(), Some(husband));
    // Carrying it, his day is to go home.
    let (decision, told) = turn(&world, &rules, &mut brains, husband);
    assert!(decision.is_none());
    assert_eq!(told, [SearchStep::InfantTaken { infant }]);
    assert_eq!(
        brains.minds[&husband].out.map(|o| o.1),
        Some(super::TripChoice::Home)
    );
    // Home, a man: he gives it to the woman he sees there nursing her
    // own (O21: only a woman who nurses has milk).
    let own = world.spawn_body(Pos::new(7, 7));
    world.set_birth(own, 20, Sex::Male);
    assert!(world.carry(aunt, own));
    world.nursing(aunt);
    put(&mut world, &rules, husband, Pos::new(7, 6));
    let (decision, told) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(told, [SearchStep::InfantHome { infant }]);
    let give = decision.unwrap().intention;
    assert_eq!(
        give,
        Intention::Carry {
            body: husband,
            infant,
            carrier: aunt
        }
    );
    ask(&mut world, &rules, give);
    assert_eq!(world.body(infant).unwrap().carried_by(), Some(aunt));
    let (decision, told) = turn(&world, &rules, &mut brains, husband);
    assert!(decision.is_none());
    assert_eq!(told, [SearchStep::InfantGiven { infant, to: aunt }]);
    assert!(brains.minds[&husband].search.is_none());
    // Nursed by her from now on, by the world's own rule: no thirst.
    world.step(&rules, &mut Vec::new());
    assert!(world.body(infant).unwrap().condition().thirst.is_empty());
}

/// Her husband searches her; she died at (120, 8), her infant left
/// lying there: the world, the rules, the brains, the husband, the wife,
/// the infant.
fn she_died_out_there() -> (World, Content, Brains, BodyId, BodyId, BodyId) {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let infant = world.spawn_body(Pos::new(6, 6));
    world.set_birth(infant, 20, Sex::Female);
    world.set_parents(infant, Some(wife), Some(husband));
    brains.kin_lived(&world);
    assert!(world.carry(wife, infant));
    says(
        &world,
        &rules,
        brains.minds.get_mut(&wife).unwrap(),
        Pos::new(150, 5),
    );
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    put(&mut world, &rules, wife, Pos::new(120, 8));
    world.step(&rules, &mut Vec::new());
    let mut events = Vec::new();
    world.die(wife, Death::Dehydrated, &rules, &mut events);
    brains.search_events(&events, &rules);
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    assert!(brains.minds[&husband].search.is_some());
    steps(&mut brains);
    (world, rules, brains, husband, wife, infant)
}

#[test]
fn her_infant_seen_alone_is_taken_up_but_is_not_her_death() {
    // B19 (amended 2 December 2026): the searcher reads her death only
    // from her body; seeing her infant alone, it goes for the infant.
    let (mut world, rules, mut brains, husband, wife, infant) = she_died_out_there();
    put(&mut world, &rules, infant, Pos::new(42, 5));
    put(&mut world, &rules, husband, Pos::new(40, 5));
    brains.watch_searches(&world, &rules);
    let (_, told) = turn(&world, &rules, &mut brains, husband);
    assert!(!told.contains(&SearchStep::FoundDead), "{told:?}");
    let told = steps(&mut brains);
    assert!(
        told.iter().any(|t| matches!(
            t,
            (s, _, SearchStep::InfantSeen { infant: i, .. }) if *s == husband && *i == infant
        )),
        "{told:?}"
    );
    assert!(
        brains.minds[&husband].kin.contains_key(&wife),
        "still waited for"
    );
}

#[test]
fn who_finds_her_body_learns_her_death_itself() {
    // B20 (amended 2 December 2026): the finder learns the death it
    // found, as one told it, wherever it then stands.
    let (mut world, rules, mut brains, husband, wife, _) = she_died_out_there();
    put(&mut world, &rules, husband, Pos::new(110, 8));
    brains
        .minds
        .get_mut(&husband)
        .unwrap()
        .wake(crate::brain::Wake::Other);
    brains.think(&world, &rules, &[]);
    assert!(
        brains.told_dead.contains(&(husband, wife)),
        "{:?}",
        brains.news()
    );
}

#[test]
fn a_woman_who_finds_it_keeps_and_nurses_it() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let infant = world.spawn_body(Pos::new(6, 6));
    world.set_birth(infant, 20, Sex::Female);
    // The wife searches for her husband, who carried their infant.
    world.set_parents(infant, Some(BodyId(99)), Some(husband));
    brains.kin_lived(&world);
    assert!(world.carry(husband, infant));
    let said = Pos::new(150, 5);
    says(
        &world,
        &rules,
        brains.minds.get_mut(&husband).unwrap(),
        said,
    );
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    put(&mut world, &rules, husband, Pos::new(150, 6));
    world.step(&rules, &mut Vec::new());
    let mut events = Vec::new();
    world.die(husband, Death::Dehydrated, &rules, &mut events);
    brains.search_events(&events, &rules);
    // Out of the content's reach of adoption, the infant lies alone.
    assert_eq!(world.body(infant).unwrap().carried_by(), None);
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![wife])]);
    put(&mut world, &rules, wife, Pos::new(149, 6));
    brains.watch_searches(&world, &rules);
    let (decision, told) = turn(&world, &rules, &mut brains, wife);
    assert_eq!(told, [SearchStep::FoundDead]);
    ask(&mut world, &rules, decision.unwrap().intention);
    assert_eq!(world.body(infant).unwrap().carried_by(), Some(wife));
    turn(&world, &rules, &mut brains, wife);
    put(&mut world, &rules, wife, CAMP);
    let (decision, told) = turn(&world, &rules, &mut brains, wife);
    assert!(decision.is_none(), "she has milk: nobody to give it to");
    assert_eq!(told, [SearchStep::InfantHome { infant }]);
    assert!(brains.minds[&wife].search.is_none());
    assert_eq!(world.body(infant).unwrap().carried_by(), Some(wife));
}

#[test]
fn the_world_refuses_an_infant_out_of_reach_or_in_another_s_arms() {
    let (mut world, rules, _, husband, wife) = couple();
    let infant = world.spawn_body(Pos::new(20, 20));
    world.set_birth(infant, 20, Sex::Male);
    let take = |by| Intention::Carry {
        body: by,
        infant,
        carrier: by,
    };
    ask(&mut world, &rules, take(husband));
    assert_eq!(world.body(infant).unwrap().carried_by(), None, "too far");
    assert!(world.carry(wife, infant));
    world.step(&rules, &mut Vec::new());
    ask(&mut world, &rules, take(husband));
    assert_eq!(
        world.body(infant).unwrap().carried_by(),
        Some(wife),
        "not taken from one who carries it"
    );
    // She gives it to him, beside her.
    ask(
        &mut world,
        &rules,
        Intention::Carry {
            body: wife,
            infant,
            carrier: husband,
        },
    );
    assert_eq!(world.body(infant).unwrap().carried_by(), Some(husband));
    // A grown body is no infant to carry.
    ask(
        &mut world,
        &rules,
        Intention::Carry {
            body: husband,
            infant: wife,
            carrier: husband,
        },
    );
    assert_eq!(world.body(wife).unwrap().carried_by(), None);
}

/// A third body of `years` at the camp, piloted, the child of `mother`.
fn kin_of(
    world: &mut World,
    rules: &Content,
    brains: &mut Brains,
    (years, mother, father): (u64, BodyId, Option<BodyId>),
) -> BodyId {
    let id = world.spawn_body(Pos::new(7, 7));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(id, years * per_year, Sex::Female);
    world.set_parents(id, Some(mother), father);
    brains.adopt_at(world, rules, id, CAMP);
    brains.kin_lived(world);
    id
}

const FAR: Pos = Pos::new(200, 200);

#[test]
fn one_known_to_stay_out_long_is_missed_only_past_her_longest_absence() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    // Three nights away, then back at the fire: she stays out that long.
    put(&mut world, &rules, wife, FAR);
    for _ in 0..3 {
        next_day(&mut world);
        brains.sit_among(&[(CAMP, vec![husband])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    }
    assert_eq!(
        steps(&mut brains)
            .iter()
            .filter(|t| matches!(t.2, SearchStep::Noticed { .. }))
            .count(),
        1,
        "missed once, the first time"
    );
    put(&mut world, &rules, wife, Pos::new(6, 5));
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    put(&mut world, &rules, wife, FAR);
    for _ in 0..3 {
        next_day(&mut world);
        brains.sit_among(&[(CAMP, vec![husband])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    }
    let told = steps(&mut brains);
    assert_eq!(told.len(), 1, "said once, and no notice: {told:?}");
    assert!(matches!(
        told[0].2,
        SearchStep::Unnoticed {
            cause: super::Quiet::Usual,
            ..
        }
    ));
    // A fourth night: longer than she ever stayed out.
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    let told = steps(&mut brains);
    assert!(matches!(told[0].2, SearchStep::Noticed { nights: 4, .. }));
}

#[test]
fn one_seen_from_the_fire_is_at_the_camp_and_not_missed() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    // She lies a little way off, at no fire of his: he sees her.
    put(&mut world, &rules, wife, Pos::new(25, 5));
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    let told = steps(&mut brains);
    assert_eq!(told.len(), 1);
    assert!(matches!(
        told[0].2,
        SearchStep::Unnoticed {
            cause: super::Quiet::SeenAtCamp,
            ..
        }
    ));
    assert!(brains.minds[&husband].search.is_none());
}

#[test]
fn found_alive_at_another_hearth_she_lives_there_and_her_kin_hear_it_at_the_fire() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let daughter = kin_of(&mut world, &rules, &mut brains, (20, wife, Some(husband)));
    // She cares too little to go herself (O53): her father goes.
    brains.minds.get_mut(&daughter).unwrap().care = 0;
    let said = Pos::new(150, 5);
    says(&world, &rules, brains.minds.get_mut(&wife).unwrap(), said);
    let all = [(CAMP, vec![husband, wife, daughter])];
    brains.sit_among(&all);
    brains.fire_absent(&world, &rules, &all);
    // She takes a home out there, and tells nobody.
    put(&mut world, &rules, wife, Pos::new(150, 8));
    brains.minds.get_mut(&wife).unwrap().ways.home = Pos::new(150, 8);
    next_day(&mut world);
    let left = [(CAMP, vec![husband, daughter])];
    brains.sit_among(&left);
    brains.fire_absent(&world, &rules, &left);
    steps(&mut brains);
    put(&mut world, &rules, husband, Pos::new(120, 5));
    brains.watch_searches(&world, &rules);
    let (_, told) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(told, [SearchStep::FoundAlive]);
    // Home, he tells the fire: their daughter hears it.
    put(&mut world, &rules, husband, CAMP);
    next_day(&mut world);
    brains.sit_among(&left);
    brains.fire_absent(&world, &rules, &left);
    let told = steps(&mut brains);
    assert_eq!(
        told[0],
        (
            daughter,
            wife,
            SearchStep::Heard {
                dead: false,
                from: husband
            }
        )
    );
    // From then on her not sitting at their fire is no absence: said
    // once by each, a measure, and nobody goes.
    for _ in 0..5 {
        next_day(&mut world);
        brains.sit_among(&left);
        brains.fire_absent(&world, &rules, &left);
    }
    let quiet: Vec<_> = told[1..]
        .iter()
        .chain(&steps(&mut brains))
        .copied()
        .collect();
    assert_eq!(quiet.len(), 2, "{quiet:?}");
    assert!(
        quiet.iter().all(|t| matches!(
            t.2,
            SearchStep::Unnoticed {
                cause: super::Quiet::LivesElsewhere,
                ..
            }
        )),
        "{quiet:?}"
    );
    assert!(brains.minds.values().all(|m| m.search.is_none()));
}

/// A wife gone out, her husband and their grown daughter at the fire:
/// each with its care and its hunger.
fn missed_by(
    care: [u8; 2],
    hunger: [u8; 2],
) -> (Vec<(BodyId, BodyId, SearchStep)>, BodyId, BodyId) {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let daughter = kin_of(&mut world, &rules, &mut brains, (20, wife, Some(husband)));
    says(&world, &rules, brains.minds.get_mut(&wife).unwrap(), FAR);
    brains.sit_among(&[(CAMP, vec![husband, wife, daughter])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, daughter])]);
    put(&mut world, &rules, wife, FAR);
    next_day(&mut world);
    for (i, id) in [husband, daughter].into_iter().enumerate() {
        brains.minds.get_mut(&id).unwrap().care = care[i];
        let index = world.index_of(id).unwrap();
        world.bodies[index].condition.hunger = crate::Gauge::at(hunger[i].into());
        world.bodies[index].condition.press_at(hunger[i].into());
    }
    brains.sit_among(&[(CAMP, vec![husband, daughter])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, daughter])]);
    (steps(&mut brains), husband, daughter)
}

fn begun(told: &[(BodyId, BodyId, SearchStep)]) -> Vec<BodyId> {
    told.iter()
        .filter(|t| matches!(t.2, SearchStep::Begun { .. }))
        .map(|t| t.0)
        .collect()
}

#[test]
fn each_kin_moved_enough_goes_the_most_moved_first() {
    // Her care for her own, 100 at most, against no hunger; his 60.
    let (told, husband, daughter) = missed_by([30, 100], [0, 0]);
    assert!(matches!(
        told[0].2,
        SearchStep::Noticed { stayed: None, .. }
    ));
    assert_eq!(begun(&told), [daughter, husband]);
}

#[test]
fn one_who_saw_another_go_weighs_its_going_the_less() {
    // His 60 alone would beat a hunger of 40; shared with her who went
    // first, 30 does not.
    let (told, _, daughter) = missed_by([30, 100], [40, 0]);
    assert_eq!(begun(&told), [daughter]);
    let (told, husband, _) = missed_by([30, 0], [40, 0]);
    assert_eq!(begun(&told), [husband]);
}

#[test]
fn hungrier_than_it_cares_nobody_goes_and_it_is_said_why() {
    let (told, _, _) = missed_by([30, 40], [70, 90]);
    assert_eq!(begun(&told), []);
    assert!(matches!(
        told[0].2,
        SearchStep::Noticed {
            stayed: Some(super::search::Stayed::Unmoved),
            ..
        }
    ));
}

#[test]
fn a_death_told_at_the_fire_ends_the_waiting_of_her_kin_who_hear_it() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let daughter = kin_of(&mut world, &rules, &mut brains, (20, wife, Some(husband)));
    let said = Pos::new(150, 5);
    says(&world, &rules, brains.minds.get_mut(&wife).unwrap(), said);
    brains.sit_among(&[(CAMP, vec![husband, wife, daughter])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, daughter])]);
    put(&mut world, &rules, wife, Pos::new(150, 8));
    let mut events = Vec::new();
    world.die(wife, Death::Dehydrated, &rules, &mut events);
    brains.search_events(&events, &rules);
    next_day(&mut world);
    let left = [(CAMP, vec![husband, daughter])];
    brains.sit_among(&left);
    brains.fire_absent(&world, &rules, &left);
    steps(&mut brains);
    put(&mut world, &rules, husband, Pos::new(120, 5));
    brains.watch_searches(&world, &rules);
    let (_, told) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(told, [SearchStep::FoundDead]);
    assert!(
        brains.minds[&daughter].kin.contains_key(&wife),
        "not told yet"
    );
    put(&mut world, &rules, husband, CAMP);
    next_day(&mut world);
    brains.sit_among(&left);
    brains.fire_absent(&world, &rules, &left);
    assert_eq!(
        steps(&mut brains),
        [(
            daughter,
            wife,
            SearchStep::Heard {
                dead: true,
                from: husband
            }
        )]
    );
    assert!(!brains.minds[&daughter].kin.contains_key(&wife));
}

#[test]
fn a_child_tells_the_fire_and_a_grown_one_who_knows_nothing_of_her_goes() {
    let (mut world, rules, mut brains, stranger, mother) = couple();
    let child = kin_of(&mut world, &rules, &mut brains, (10, mother, None));
    // Its own care moves it every time (D58; amended 1 December 2026).
    brains.minds.get_mut(&stranger).unwrap().care = 100;
    let said = Pos::new(150, 5);
    says(&world, &rules, brains.minds.get_mut(&mother).unwrap(), said);
    // The grown one never sat at a fire with her: it holds nothing of her.
    brains.sit_among(&[(CAMP, vec![mother, child])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![mother, child])]);
    put(&mut world, &rules, mother, FAR);
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![stranger, child])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![stranger, child])]);
    let told = steps(&mut brains);
    assert!(
        matches!(told[0], (c, m, SearchStep::Noticed { stayed: None, .. }) if c == child && m == mother)
    );
    assert!(matches!(
        told[1],
        (s, m, SearchStep::Begun { child: Some(c), said: true, .. })
            if s == stranger && m == mother && c == child
    ));
    assert!(brains.minds[&stranger].search.is_some());
    assert!(brains.minds[&child].search.is_none());
}

#[test]
fn a_child_tells_the_fire_and_a_grown_kin_who_knows_she_stays_out_says_so() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    put(&mut world, &rules, wife, FAR);
    for _ in 0..3 {
        next_day(&mut world);
        brains.sit_among(&[(CAMP, vec![husband])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    }
    // Back: he knows she stays out three nights. Their child sits with
    // her for the first time.
    put(&mut world, &rules, wife, Pos::new(6, 5));
    let child = kin_of(&mut world, &rules, &mut brains, (10, wife, Some(husband)));
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband, wife, child])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, child])]);
    steps(&mut brains);
    put(&mut world, &rules, wife, FAR);
    next_day(&mut world);
    let left = [(CAMP, vec![husband, child])];
    brains.sit_among(&left);
    brains.fire_absent(&world, &rules, &left);
    let told = steps(&mut brains);
    assert!(
        told.iter().any(|t| matches!(
            t,
            (c, _, SearchStep::Noticed { stayed: Some(super::Stayed::AdultKnows), .. }) if *c == child
        )),
        "{told:?}"
    );
    assert!(brains.minds.values().all(|m| m.search.is_none()));
    // The child knows it now: the next absence of three nights is none.
    put(&mut world, &rules, wife, Pos::new(6, 5));
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband, wife, child])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, child])]);
    put(&mut world, &rules, wife, FAR);
    steps(&mut brains);
    next_day(&mut world);
    brains.sit_among(&left);
    brains.fire_absent(&world, &rules, &left);
    let told = steps(&mut brains);
    assert!(
        told.iter()
            .all(|t| matches!(t.2, SearchStep::Unnoticed { .. })),
        "{told:?}"
    );
}

#[test]
fn a_grown_kin_who_misses_her_too_but_holds_a_goal_stops_nobody() {
    // Knowing is not going (B15, amended 2 December 2026): her husband
    // missed her as the child did, but holds a goal and stays; before,
    // his knowing of her alone kept the whole fire seated.
    let (mut world, rules, mut brains, husband, wife) = couple();
    let child = kin_of(&mut world, &rules, &mut brains, (10, wife, Some(husband)));
    let stranger = world.spawn_body(Pos::new(4, 4));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(stranger, 30 * per_year, Sex::Male);
    brains.adopt_at(&world, &rules, stranger, CAMP);
    brains.minds.get_mut(&stranger).unwrap().care = 100;
    says(
        &world,
        &rules,
        brains.minds.get_mut(&wife).unwrap(),
        Pos::new(150, 5),
    );
    brains.sit_among(&[(CAMP, vec![husband, wife, child])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, child])]);
    put(&mut world, &rules, wife, FAR);
    next_day(&mut world);
    brains.minds.get_mut(&husband).unwrap().goal = Some(super::HeldGoal {
        to: super::GoalTo::Home(Pos::new(100, 100)),
        day: 0,
        load_kj: 0,
        tiles: 0,
        from: CAMP,
        per_day: 0,
        caller: None,
        leader: None,
    });
    brains.sit_among(&[(CAMP, vec![husband, stranger, child])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, stranger, child])]);
    let told = steps(&mut brains);
    assert!(
        told.iter().any(|t| matches!(
            t,
            (s, m, SearchStep::Begun { child: Some(c), .. })
                if *s == stranger && *m == wife && *c == child
        )),
        "{told:?}"
    );
    assert!(brains.minds[&husband].search.is_none());
}

#[test]
fn a_child_tells_the_fire_and_a_grown_one_answers_by_its_own_care() {
    // No telepathy (amended 1 December 2026): nobody is sent by the code
    // for its hidden care; a grown one with no care for the young does
    // not stand up.
    let (mut world, rules, mut brains, stranger, mother) = couple();
    let child = kin_of(&mut world, &rules, &mut brains, (10, mother, None));
    brains.minds.get_mut(&stranger).unwrap().care = 0;
    says(
        &world,
        &rules,
        brains.minds.get_mut(&mother).unwrap(),
        Pos::new(150, 5),
    );
    brains.sit_among(&[(CAMP, vec![mother, child])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![mother, child])]);
    put(&mut world, &rules, mother, FAR);
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![stranger, child])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![stranger, child])]);
    let told = steps(&mut brains);
    assert!(
        told.iter().any(|t| matches!(
            t,
            (c, _, SearchStep::Noticed { stayed: Some(super::Stayed::NoneAnswered), .. }) if *c == child
        )),
        "{told:?}"
    );
    assert!(brains.minds[&stranger].search.is_none());
}

#[test]
fn one_who_sees_an_infant_lying_alone_takes_it_up_none_unseeing() {
    // No telepathy (amended 1 December 2026): the world gives an orphan
    // to nobody; a grown one awake who sees it lying goes and takes it.
    let (mut world, rules, mut brains, husband, wife) = couple();
    let infant = kin_of(&mut world, &rules, &mut brains, (0, wife, Some(husband)));
    assert!(world.carry(wife, infant));
    let stranger = world.spawn_body(FAR);
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(stranger, 30 * per_year, Sex::Male);
    brains.adopt_at(&world, &rules, stranger, CAMP);
    let mut events = Vec::new();
    world.die(wife, Death::Dehydrated, &rules, &mut events);
    assert_eq!(world.body(infant).unwrap().carried_by(), None);
    brains.watch_lone_infants(&world, &rules);
    let seen = steps(&mut brains);
    assert!(brains.minds[&stranger].search.is_none(), "out of sight");
    assert!(
        seen.iter().any(|t| t.0 == husband
            && matches!(t.2, SearchStep::InfantSeen { infant: i, .. } if i == infant)),
        "{seen:?}"
    );
    // It walks to it and asks to take it up.
    let (decision, _) = turn(&world, &rules, &mut brains, husband);
    assert!(decision.is_some());
}

#[test]
fn an_infant_carried_keeps_the_water_its_carrier_drinks_at_by_either_way_of_thirst() {
    for new_way in [false, true] {
        let (mut world, mut rules, mut brains, husband, wife) = couple();
        if let Some(objective) = rules.needs.objective.as_mut() {
            objective.thirst = new_way;
        }
        let infant = world.spawn_body(Pos::new(6, 5));
        world.set_birth(infant, 20, Sex::Female);
        world.set_parents(infant, Some(wife), Some(husband));
        brains.kin_lived(&world);
        brains.adopt_at(&world, &rules, infant, CAMP);
        assert!(world.carry(wife, infant));
        brains.children_follow(&world, &rules, &[husband, wife, infant]);
        let water = Pos::new(40, 40);
        put(&mut world, &rules, wife, Pos::new(40, 39));
        brains.infants_drink(&world, &rules, wife, water);
        let mind = &brains.minds[&infant];
        let kept = if new_way {
            mind.slot.quenched().iter().any(|q| q.place.water == water)
        } else {
            mind.water.values().any(|p| p.water == water)
        };
        assert!(kept, "carried, it keeps the place (new way: {new_way})");
        // One not carried learns nothing from her drink.
        let husband_knew = brains.minds[&husband]
            .water
            .values()
            .any(|p| p.water == water);
        assert!(!husband_knew);
    }
}

#[test]
fn a_drink_from_a_hollow_is_no_water_place_for_the_infant_nor_its_carrier() {
    // B14 (1 December 2026): the infant carried kept the hollow's tile,
    // dry ground, as a water place. Only a drink at water is a place; a
    // drink from a hollow teaches no place, to the one carried nor to the
    // one who drinks.
    for hollow in [false, true] {
        let (mut world, mut rules, mut brains, husband, wife) = couple();
        if let Some(objective) = rules.needs.objective.as_mut() {
            objective.thirst = true;
        }
        let infant = world.spawn_body(Pos::new(6, 5));
        world.set_birth(infant, 20, Sex::Female);
        world.set_parents(infant, Some(wife), Some(husband));
        brains.kin_lived(&world);
        brains.adopt_at(&world, &rules, infant, CAMP);
        assert!(world.carry(wife, infant));
        brains.children_follow(&world, &rules, &[husband, wife, infant]);
        let at = Pos::new(40, 40);
        put(&mut world, &rules, wife, Pos::new(40, 39));
        let mut events = vec![Event::BodyDrank { body: wife, at }];
        if hollow {
            events.push(Event::DrankFrom {
                body: wife,
                hollow: crate::ItemId(9),
                at,
                ml: 500,
                carried: true,
                stale: false,
            });
        }
        brains.count_gathers(&events, &world, &rules);
        let kept = |id: BodyId| {
            brains.minds[&id]
                .slot
                .quenched()
                .iter()
                .any(|q| q.place.water == at)
        };
        assert_eq!(kept(infant), !hollow, "the infant (hollow: {hollow})");
        assert_eq!(kept(wife), !hollow, "its carrier (hollow: {hollow})");
    }
}

#[test]
fn kin_at_one_circle_live_at_one_campement_though_a_bed_moved_at_dawn() {
    // 6 December 2026, found by the C4 replay of seed 503: a home moved
    // since the last sync (a bed moved at dawn, D70) belonged to no
    // campement, so a spouse sitting at the same fire was noted living
    // elsewhere. The campement is read by the chain (D64).
    let (world, rules, mut brains, husband, wife) = couple();
    brains.sync_camps(&world, &rules);
    brains.minds.get_mut(&wife).unwrap().ways.home = Pos::new(8, 5);
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    assert_eq!(brains.minds[&husband].kin[&wife].lives(), None);
    assert_eq!(brains.minds[&wife].kin[&husband].lives(), None);
    // A home set beyond every home of the campement: it lives there.
    let far = Pos::new(100, 5);
    brains.minds.get_mut(&wife).unwrap().ways.home = far;
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    assert_eq!(
        brains.minds[&husband].kin[&wife]
            .lives()
            .map(|(home, _)| home),
        Some(far)
    );
}

#[test]
fn one_known_to_live_elsewhere_is_searched_where_it_lives_never_believed_dead_by_silence() {
    // 8 December 2026 (the project lead: « pour le délai de cru mort,
    // oui, c'est beaucoup mieux »): a close one known to live at another
    // hearth is not missed for `lives_seasons`; then missed, it is
    // searched at the hearth it lives at, not where it was last seen, and
    // its silence alone never makes it believed dead.
    let (mut world, rules, mut brains, husband, wife) = couple();
    brains.sync_camps(&world, &rules);
    let far = Pos::new(150, 8);
    brains.minds.get_mut(&wife).unwrap().ways.home = far;
    brains.minds.get_mut(&husband).unwrap().care = 100;
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    assert_eq!(
        brains.minds[&husband].kin[&wife]
            .lives()
            .map(|(home, _)| home),
        Some(far)
    );
    steps(&mut brains);
    // She goes home, out of his sight, and they never sit together again.
    put(&mut world, &rules, wife, Pos::new(250, 250));
    let season = world.calendar().days_per_cycle() / 4;
    let lives = rules.needs.search.as_ref().unwrap().lives_seasons;
    let mut told = Vec::new();
    for _ in 0..=(lives * season + 3 * season) {
        next_day(&mut world);
        brains.sit_among(&[(CAMP, vec![husband])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
        told.extend(steps(&mut brains));
        // He never leaves: what he would search is what is checked.
        brains.minds.get_mut(&husband).unwrap().search = None;
    }
    let to: Vec<Pos> = told
        .iter()
        .filter_map(|t| match t.2 {
            SearchStep::Begun { to, .. } => Some(to),
            _ => None,
        })
        .collect();
    assert_eq!(to, [far], "searched once, where she lives: {told:?}");
    assert!(
        !told
            .iter()
            .any(|t| matches!(t.2, SearchStep::AssumedDead { .. })),
        "{told:?}"
    );
}

#[test]
fn a_founder_hopes_about_eight_nights_sixteen_at_most() {
    // The founders' kit (8 December 2026; D30 placeholders): returns up
    // to eight nights for all, one return of nine to sixteen against one
    // to three deaths away: a quarter hope through sixteen, none longer.
    let (world, rules, mut brains, _, _) = couple();
    let per_year = u64::from(world.calendar().days_per_age_year());
    let mut world = world;
    let (mut eight, mut sixteen, mut longer) = (0, 0, 0);
    let ids: Vec<BodyId> = (0..200)
        .map(|_| {
            let id = world.spawn_body(Pos::new(7, 7));
            world.set_birth(id, 30 * per_year, Sex::Male);
            brains.adopt_at(&world, &rules, id, CAMP);
            id
        })
        .collect();
    for id in ids {
        brains.start_absences(&world, &rules, id);
        let a = &brains.minds[&id].absences;
        eight += u32::from(a.hopes(8));
        sixteen += u32::from(a.hopes(16));
        longer += u32::from(a.hopes(17));
    }
    assert_eq!(eight, 200);
    assert!((20..=80).contains(&sixteen), "{sixteen}");
    assert_eq!(longer, 0);
}

#[test]
fn a_parent_is_moved_for_its_own_child_by_the_attachment_curve() {
    // D69, amended 8 December 2026: a parent weighs its own child absent
    // as it weighs it in a move, the full force by the curve at its age
    // and its care, against its hunger; before, its care alone.
    let missed = |years: u64| {
        let (mut world, rules, mut brains, husband, wife) = couple();
        let child = kin_of(
            &mut world,
            &rules,
            &mut brains,
            (years, wife, Some(husband)),
        );
        says(&world, &rules, brains.minds.get_mut(&child).unwrap(), FAR);
        brains.sit_among(&[(CAMP, vec![husband, wife, child])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, child])]);
        put(&mut world, &rules, child, FAR);
        next_day(&mut world);
        for id in [husband, wife] {
            brains.minds.get_mut(&id).unwrap().care = 30;
            let index = world.index_of(id).unwrap();
            world.bodies[index].condition.hunger = crate::Gauge::at(70);
            world.bodies[index].condition.press_at(70);
        }
        brains.sit_among(&[(CAMP, vec![husband, wife])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
        begun(&steps(&mut brains)).len()
    };
    // A care of 30 (60 for its own) is less than a hunger of 70; a child
    // of three weighs 1.8 days of need, 180 hundredths: both go.
    assert_eq!(missed(3), 2);
    // A child of fifteen, at the floor of the curve, 18: neither goes.
    assert_eq!(missed(15), 0);
}

/// 9 December 2026 (the project lead: « enlever le bug »): an infant its
/// carrier cannot feed cries while it thirsts; the carrier takes it to a
/// woman it sees nursing, wherever she is; seeing none, to one it saw
/// nursing at its dawn's fire, at that fire, and waits for her there;
/// weighed by its care against the walk, never asked once only.
#[test]
fn an_infant_it_cannot_feed_is_taken_to_a_woman_it_sees_nursing_else_to_her_fire() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let aunt = world.spawn_body(CAMP);
    let own = world.spawn_body(CAMP);
    let orphan = world.spawn_body(Pos::new(6, 6));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(aunt, 40 * per_year, Sex::Female);
    world.set_birth(own, 20, Sex::Male);
    world.set_birth(orphan, 20, Sex::Female);
    world.set_parents(orphan, Some(wife), Some(husband));
    brains.kin_lived(&world);
    assert!(world.carry(aunt, own));
    world.nursing(aunt);
    brains.adopt_at(&world, &rules, aunt, CAMP);
    // At the dawn's fire he sees her nursing.
    brains.sit_among(&[(CAMP, vec![husband, aunt])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, aunt])]);
    assert_eq!(brains.minds[&husband].nurses, [(aunt, CAMP)]);
    // Far from the camp, the orphan in his arms: nothing while it wants
    // nothing.
    put(&mut world, &rules, husband, Pos::new(150, 5));
    assert!(world.carry(husband, orphan));
    let index = world.index_of(orphan).unwrap();
    world.bodies[index].condition.thirst = crate::Gauge::at(0);
    world.bodies[index].condition.hunger = crate::Gauge::at(0);
    world.bodies[index].condition.press_at(0);
    brains.watch_searches(&world, &rules);
    assert!(brains.minds[&husband].search.is_none());
    // It thirsts: one who cares nothing for the young is not moved.
    world.bodies[index].condition.thirst = crate::Gauge::at(40);
    brains.minds.get_mut(&husband).unwrap().care = 0;
    brains.watch_searches(&world, &rules);
    assert!(brains.minds[&husband].search.is_none());
    // Moved, he sees no woman nursing: he takes it to her fire.
    brains.minds.get_mut(&husband).unwrap().care = 50;
    brains.watch_searches(&world, &rules);
    let (decision, _) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(walks_to(decision.as_ref()), Some(CAMP));
    // By her fire, she away: he waits there.
    put(&mut world, &rules, aunt, Pos::new(5, 200));
    put(&mut world, &rules, husband, Pos::new(7, 5));
    let (decision, told) = turn(&world, &rules, &mut brains, husband);
    assert!(decision.is_none() && told.is_empty());
    assert!(brains.minds[&husband].search.is_some());
    // She comes within his sight: he walks to her and gives it.
    put(&mut world, &rules, aunt, Pos::new(5, 40));
    let (decision, _) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(walks_to(decision.as_ref()), Some(Pos::new(5, 40)));
    put(&mut world, &rules, husband, Pos::new(5, 39));
    let (decision, _) = turn(&world, &rules, &mut brains, husband);
    let give = decision.unwrap().intention;
    assert_eq!(
        give,
        Intention::Carry {
            body: husband,
            infant: orphan,
            carrier: aunt
        }
    );
    ask(&mut world, &rules, give);
    assert_eq!(world.body(orphan).unwrap().carried_by(), Some(aunt));
    let (_, told) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(
        told,
        [SearchStep::InfantGiven {
            infant: orphan,
            to: aunt
        }]
    );
    assert!(brains.minds[&husband].search.is_none());
}

/// 9 December 2026: a man carrying an infant is no nurse, nor a woman
/// whose milk is gone; a woman seen nursing is one, far from any camp.
#[test]
fn a_nurse_is_seen_nursing_wherever_she_is_none_who_only_carries() {
    let (mut world, rules, mut brains, husband, wife) = couple();
    let orphan = world.spawn_body(Pos::new(6, 6));
    let other = world.spawn_body(Pos::new(6, 6));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(orphan, 20, Sex::Female);
    world.set_birth(other, 20, Sex::Male);
    let man = world.spawn_body(Pos::new(100, 20));
    world.set_birth(man, 30 * per_year, Sex::Male);
    brains.adopt_at(&world, &rules, man, CAMP);
    assert!(world.carry(man, other));
    put(&mut world, &rules, husband, Pos::new(100, 5));
    assert!(world.carry(husband, orphan));
    let index = world.index_of(orphan).unwrap();
    world.bodies[index].condition.thirst = crate::Gauge::at(40);
    brains.minds.get_mut(&husband).unwrap().care = 50;
    // A man carrying an infant: none to give it to.
    brains.watch_searches(&world, &rules);
    assert!(brains.minds[&husband].search.is_none());
    // His wife, far from the camp, nursing: he walks to her.
    put(&mut world, &rules, wife, Pos::new(110, 30));
    let hers = world.spawn_body(Pos::new(110, 30));
    world.set_birth(hers, 20, Sex::Male);
    assert!(world.carry(wife, hers));
    world.nursing(wife);
    brains.watch_searches(&world, &rules);
    let (decision, _) = turn(&world, &rules, &mut brains, husband);
    assert_eq!(walks_to(decision.as_ref()), Some(Pos::new(110, 30)));
}

#[test]
fn the_evening_bell_rings_for_a_searcher_who_does_not_walk_its_search() {
    // 9 December 2026: a search open set no hour of the outing, whatever
    // the searcher did; a hungry mother gathered far from her camp seven
    // nights, never turned home, while her child was back at the hearth.
    // Walking its search, it sets none; doing anything else, its bell
    // rings and it weighs its plans as anyone.
    let (mut world, rules, mut brains, husband, wife) = couple();
    says(
        &world,
        &rules,
        brains.minds.get_mut(&wife).unwrap(),
        Pos::new(150, 5),
    );
    brains.sit_among(&[(CAMP, vec![husband, wife])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
    put(&mut world, &rules, wife, Pos::new(5, 200));
    next_day(&mut world);
    brains.sit_among(&[(CAMP, vec![husband])]);
    brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
    assert!(brains.minds[&husband].search.is_some());
    // Far from the camp, at its point of no return.
    let away = Pos::new(200, 200);
    put(&mut world, &rules, husband, away);
    let mut events = Vec::new();
    while super::past_no_return(&world, &rules, world.body(husband).unwrap(), (away, CAMP)).is_err()
    {
        world.advance(10, &rules, &mut events);
    }
    assert!(!world.is_night(&rules));
    // Its outing's books, as each thought keeps them (weighing step 3, 23
    // December 2026: before, `trip_turn` kept them and weighed four plans
    // there; where it sleeps is now its list's bed, its weighing's).
    let books = |mind: &mut Mind| {
        let body = world.body(husband).unwrap();
        super::trip_books(&world, &rules, (body, away), mind, true);
    };
    let mind = brains.minds.get_mut(&husband).unwrap();
    // Walking to the place she said: no hour.
    mind.doing = super::Doing::Search;
    books(mind);
    assert!(mind.clock.is_none());
    assert!(super::search::halts_at_night(mind));
    // Gone looking for food, hungry, the search still open: its bell is
    // set; the night lays it down no more than anyone.
    mind.doing = super::Doing::Exploring(super::Why::Hunger);
    books(mind);
    assert!(mind.clock.is_some());
    assert!(!super::search::halts_at_night(mind));
    assert!(mind.search.is_some(), "the search stays open");
}

#[test]
fn lives_elsewhere_is_the_home_said_out_of_a_voice_s_reach_never_the_campements() {
    // F5 (12 December 2026): from what the kin said of its home and the
    // distance the mind knows; no campement's chain is read.
    let mut rules = Content::sample();
    rules.needs.trials.imitate_tiles = 12;
    let mine = Pos::new(100, 100);
    assert!(!super::search::lives_apart(
        &rules,
        mine,
        Pos::new(108, 104)
    ));
    assert!(super::search::lives_apart(&rules, mine, Pos::new(125, 100)));
    let source = include_str!("search.rs");
    assert!(!source.contains(concat!("camps.fire", "_by_chain")));
}
