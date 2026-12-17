//! The hill (lot 2 of « apprendre », 17 December 2026): a mound, a lake
//! hidden behind it, a body looking for water. The look's laws together:
//! the far sight by the eye's height (M1), what a look learnt worth the
//! walk it spares (L4), its count (`causes::Counted`, the container's
//! unit) and the weighing's offer of a look where the count reads best.

use super::causes::{self, Act, Cause, Circumstance};
use super::look::{self, How, LookStep};
use super::{Brains, DrinkingPlace, News};
use crate::content::Content;
use crate::map::{Map, Terrain};
use crate::{BodyId, Calendar, Pos, World};

/// The side of the land.
const SIDE: u32 = 448;

/// A mound of `top_dm` at `(x, y)`, its ground falling to the plain at
/// `spread` tiles: its height at `(px, py)`.
fn mound(px: i32, py: i32, (x, y): (i32, i32), top_dm: i32, spread: i32) -> i32 {
    let d = ((px - x).pow(2) + (py - y).pow(2)).isqrt();
    (top_dm * (spread - d.min(spread)) / spread).max(0)
}

/// The plain at 0, two mounds (one of 15 m between the camp and the
/// lake, one of 30 m north), a lake behind the first, a brook far west the body
/// knows; the body at its camp at noon, its days lived (two trips to
/// water a journée).
fn the_hill() -> (Content, World, Brains, BodyId) {
    let mut rules = Content::sample();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules.needs.carte = crate::content::Carte::placeholders();
    assert!(rules.needs.causes.is_some());
    let side = i32::try_from(SIDE).unwrap();
    let mut map = Map::filled(SIDE, SIDE, Terrain::Grass).with_camp(150, 224);
    let mut heights = Vec::with_capacity((SIDE * SIDE) as usize);
    for y in 0..side {
        for x in 0..side {
            let h = mound(x, y, (195, 224), 150, 45).max(mound(x, y, (180, 90), 300, 90));
            heights.push(i16::try_from(h).unwrap());
        }
    }
    // The lake, behind the first mound.
    for y in 200..250 {
        for x in 250..290 {
            map.set(Pos::new(x, y), Terrain::Water);
        }
    }
    // The brook the body knows, far west.
    for y in 0..side {
        map.set(Pos::new(8, y), Terrain::Water);
    }
    let map = map.with_heights(heights);
    let mut world = World::empty(Calendar::new(1, 1440).unwrap(), map);
    let camp = Pos::new(150, 224);
    let id = world.spawn_body(camp);
    world.tick.0 = world.calendar().ticks_per_day() / 2;
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, camp);
    let mind = brains.minds.get_mut(&id).unwrap();
    mind.water.clear();
    mind.water.insert(
        Pos::new(9, 224).chunk(),
        DrinkingPlace {
            stand: Pos::new(9, 224),
            water: Pos::new(8, 224),
        },
    );
    // Its days lived: two trips to water a journée, a day's light walks
    // 6,000 tiles and gathers a day of need, a thousand tiles cost it 13
    // per mille.
    mind.drinks.at_banks = (2_000, 1_000);
    (mind.walk_kilotile, mind.day_tiles) = (13, 6_000);
    mind.gathered = (1_000_000, 1_000);
    (rules, world, brains, id)
}

fn walk_to(world: &mut World, rules: &Content, id: BodyId, to: Pos) {
    world.queue(crate::Intention::Teleport {
        body: id,
        target: to,
    });
    world.advance(1, rules, &mut Vec::new());
    assert_eq!(world.body(id).unwrap().pos(), to);
}

fn looked(news: &[News]) -> Option<(How, u8, u16, i64)> {
    news.iter().find_map(|n| match n {
        News::Look {
            step:
                LookStep::Looked {
                    how,
                    height,
                    waters,
                    gain,
                    ..
                },
            ..
        } => Some((*how, *height, *waters, *gain)),
        _ => None,
    })
}

#[test]
fn from_the_mound_the_lake_hidden_behind_it_is_seen_its_walk_spared_counted_and_the_weighing_offers_the_height()
 {
    let (rules, mut world, mut brains, id) = the_hill();
    let camp = Pos::new(150, 224);
    let lake = |c: &crate::map::ChunkPos| {
        (Pos::new(250, 200).chunk().x..=Pos::new(289, 249).chunk().x).contains(&c.x)
            && (Pos::new(250, 200).chunk().y..=Pos::new(289, 249).chunk().y).contains(&c.y)
    };
    // From the camp, the mound hides the lake: nothing learnt, 0.
    let news = {
        let mind = brains.minds.get_mut(&id).unwrap();
        look::look(&world, &rules, (id, camp), mind, How::Leg)
    };
    let (_, height, waters, gain) = looked(&news).expect("it looked");
    assert_eq!((height, waters, gain), (1, 0, 0), "{news:?}");
    let mind = brains.minds.get(&id).unwrap();
    assert!(!mind.water.keys().any(lake));
    // Its count of looks is the ways' unit, born at its first look.
    let c = mind
        .counts
        .held
        .iter()
        .find(|c| c.cause == Cause::Act(Act::Look))
        .copied()
        .expect("a count of looks");
    assert_eq!(c.tally.lived, [0, 1, 0, 0]);
    // From the top, the land falls all around and the lake shows: it
    // enters its memory, known from afar, worth the walk it spares.
    let top = Pos::new(195, 224);
    walk_to(&mut world, &rules, id, top);
    let news = {
        let mind = brains.minds.get_mut(&id).unwrap();
        look::look(&world, &rules, (id, top), mind, How::Leg)
    };
    let (_, height, waters, gain) = looked(&news).expect("it looked");
    assert_eq!((height, waters), (2, 1), "{news:?}");
    let mind = brains.minds.get(&id).unwrap();
    assert!(mind.water.keys().any(lake), "{:?}", mind.water.keys());
    assert!(mind.far_looks.far_water.iter().any(lake));
    // The lake's shore some 40 tiles nearer its camp than the brook,
    // there and back twice a journée, over its stay: priced by the
    // weighing's own walk, more than a journée's.
    let spared = mind.walk(&rules).round_trip(40) * 2;
    assert!(
        gain > i64::try_from(spared).unwrap(),
        "{gain} against {spared} a journée"
    );
    let c = mind
        .counts
        .held
        .iter()
        .find(|c| c.cause == Cause::Act(Act::Look))
        .copied()
        .unwrap();
    assert_eq!(c.tally.lived, [1, 1, 0, 0]);
    // Its count reads « from up there »: the looks where the land falls
    // all around brought more than those where it did not.
    let mut up = causes::perceived_at(&world, &rules, id, (top, Some(0)));
    let mut flat = up;
    up.around[2] = Circumstance::Height(2);
    flat.around[2] = Circumstance::Height(1);
    (up.around[1], flat.around[1]) = (Circumstance::None, Circumstance::None);
    assert!(c.tally.mean_done_in(&up) > c.tally.mean_done_in(&flat));
    // Away from both its looks, by the north mound: its weighing is
    // offered a look at the point in view where the land falls all
    // around, the walk there its own to weigh.
    let foot = Pos::new(130, 90);
    walk_to(&mut world, &rules, id, foot);
    let mind = brains.minds.get(&id).unwrap();
    let offers = look::offers(&world, &rules, (id, foot), mind);
    let (best, worth) = offers
        .iter()
        .copied()
        .max_by_key(|(_, w)| *w)
        .expect("a look offered");
    assert!(worth > 0);
    assert_ne!(best, foot);
    let there = causes::perceived_at(&world, &rules, id, (best, Some(0)));
    assert_eq!(there.around[2], Circumstance::Height(2), "{best:?}");
}

#[test]
fn a_look_that_learns_nothing_brings_nothing_and_the_looks_fall_by_their_count() {
    let (rules, world, mut brains, id) = the_hill();
    let mind = brains.minds.get_mut(&id).unwrap();
    // It knows the lake already: what a look may show is no nearer.
    for y in [200, 249] {
        for x in [250, 270, 289] {
            let water = Pos::new(x, y);
            mind.water.insert(
                water.chunk(),
                DrinkingPlace {
                    stand: Pos::new(249, 224),
                    water,
                },
            );
        }
    }
    let each = rules.needs.causes.as_ref().unwrap().each_side;
    let mut fell = false;
    // Looks over the plain to the south, each from new ground: none
    // learns a water nearer.
    for i in 0..each {
        let at = Pos::new(60 + 70 * i32::try_from(i).unwrap(), 400);
        let news = look::look(&world, &rules, (id, at), mind, How::Drawn);
        assert_eq!(looked(&news).map(|l| l.3), Some(0), "{news:?}");
        fell |= news.iter().any(|n| {
            matches!(
                n,
                News::Look {
                    step: LookStep::Fell { .. },
                    ..
                }
            )
        });
    }
    assert!(fell, "worth less than its minutes, the count of looks fell");
    assert!(
        !mind
            .counts
            .held
            .iter()
            .any(|c| c.cause == Cause::Act(Act::Look))
    );
}
