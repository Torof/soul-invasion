//! What one it feeds eats in a journée, as the mind saw it eat (weighing
//! step 6, 24 December 2026; the card
//! `content/ai-reserve/review/plan/cerveau/pesee-etape6-2026-12-23.md`,
//! « Étape 6 refaite »; the project lead's yes to « ce qu'ils mangent
//! d'ici demain, d'après ce que je les ai vus manger »).
//!
//! **Who.** Those its hand gave food to lately, by name: the memory it
//! already holds ([`super::dependence::Count`]'s `gave`, a few names,
//! faded over some journées). No walk over its notebook: a page here is
//! opened by one of those names, and goes when the name fades.
//!
//! **What a page holds**, in the form of the mind's counted beliefs
//! ([`Known`]): what this one eats in a journée, kilojoules. It begins
//! from what its own body eats in a journée ([`super::store::Stores`]),
//! to the other's size as it sees it, at the innate count (one imagines
//! the other from oneself). Each meal of that one it witnesses, awake and
//! that one in its sight, is kept for the journée ([`Brains::see_eaten`]);
//! so is the time it had it in sight, from one look to the next
//! ([`look`]). At dawn what it saw eaten **against the time it had it in
//! sight** is one journée's eating, weighing the share of the journée it
//! was in sight for ([`day_closed`]): a meal it did not witness is no
//! meal not eaten. One seen half the journée and eating half its day's
//! food in that half is believed to eat a whole day's; one not seen
//! teaches nothing.
//!
//! **What it is for**: what tonight still asks for that one, the belief
//! less what it saw it eat since dawn ([`asked`]); nothing else reads it.
//!
//! **Not circular.** It reads what went into the mouth, never the state
//! its own feeding left: feeding more shows more eaten.
//!
//! **Far worse than usual** (the law of every expectation,
//! [`super::expect`], in kilojoules where that one counts minutes; the
//! page is the holder): one that ate what it believed of it and shows a
//! hunger still, past the worst of the gaps it lived with that one, is
//! news: what it ate and the hunger it shows are the least it expects
//! that one to eat again ([`look`]), worn as a memory is. A page with no
//! gap lived has no usual to be far worse than: its first surprise
//! corrects nothing. A journée lived without such news keeps its gap and
//! what was a floor is a fact no more.

use std::collections::BTreeMap;

use super::circle::Close;
use super::soi::{INNATE_COUNT, Known};
use super::store::StoresLearnt;
use super::{Brains, Mind, carte, clock, season_days, sight_at, today_u32, within};
use crate::content::Content;
use crate::{Body, BodyId, Event, Pos, World};

/// One its hand feeds, as the mind saw it eat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Eater {
    who: BodyId,
    /// What it eats in a journée, kJ; none pooled yet, none.
    eats: Option<Known>,
    /// What the mind saw it eat since dawn, kJ.
    ate: u64,
    /// The ticks the mind had it in sight since dawn.
    sight: u64,
    /// The tick of the mind's last look, when that look saw it.
    seen_at: Option<u64>,
    /// Its last lived gaps: what a journée's eating seen passed what it
    /// believed, a share of it, in thousandths.
    gaps: Vec<u64>,
    /// The least it expects it to eat in a journée, kJ, and the journée
    /// it learnt it.
    least: Option<(u64, u32)>,
    /// Far worse than usual seen today: told once a journée.
    rang: bool,
}

impl Eater {
    fn new(who: BodyId) -> Self {
        Self {
            who,
            eats: None,
            ate: 0,
            sight: 0,
            seen_at: None,
            gaps: Vec::new(),
            least: None,
            rang: false,
        }
    }

    /// What the mind believes it eats in a journée, kJ: its counted
    /// belief, else `begin`; never under the least it expects, worn as a
    /// memory is ([`carte::hold`], as [`super::expect`] wears its own).
    fn believed(&self, begin: u64, (today, season): (u32, u32)) -> u64 {
        let value = self.eats.map_or(begin, |k| {
            u64::try_from(k.read(u64::from(today) * 1000, season)).unwrap_or(0)
        });
        let least = self.least.map_or(0, |(kj, day)| {
            kj * carte::hold(1, day, today).isqrt() / 1000
        });
        value.max(least)
    }
}

/// Where the page of `who` lies in `eaters`, opened if it has none.
fn page_of(eaters: &mut Vec<Eater>, who: BodyId) -> usize {
    eaters.iter().position(|e| e.who == who).unwrap_or_else(|| {
        eaters.push(Eater::new(who));
        eaters.len() - 1
    })
}

/// What `mind` begins from for one of size `size` per mille: what its own
/// body eats in a journée, to that size against its own.
fn begin(body: &Body, mind: &Mind, size: u32) -> u64 {
    let own = u64::from(body.condition().size_permille.max(1));
    mind.stores.need_kj() * u64::from(size) / own
}

/// The page of the notebook of `who`, held alive and seen once, with its
/// size as last seen: none, the mind has nothing to imagine it by.
fn page(mind: &Mind, who: BodyId) -> Option<(&Close, u32)> {
    if mind.absences.assumes(who) {
        return None;
    }
    let c = mind.own.iter().find(|c| c.who == who)?;
    Some((c, c.seen?.size))
}

/// Whether `who` is an infant by the age `mind` saw of it.
fn infant(world: &World, rules: &Content, mind: &Mind, who: BodyId) -> bool {
    let per_year = u64::from(world.calendar().days_per_age_year().max(1));
    mind.own.iter().find(|c| c.who == who).is_some_and(|c| {
        let age = u64::try_from(world.today() - c.born).unwrap_or(0) * 1000 / per_year;
        rules.needs.ages.is_infant(age)
    })
}

/// The look of `mind` at those it feeds, standing at `here` (at each
/// thought awake, after [`super::others::see_own`]): one in its sight now
/// and at its last look was in its sight between the two; and one that
/// ate what it believed of it and shows a hunger still, past the worst of
/// its lived gaps, is far worse than usual (the module's text).
pub(super) fn look(world: &World, rules: &Content, (body, here): (&Body, Pos), mind: &mut Mind) {
    let now = world.tick().0;
    let last = std::mem::replace(&mut mind.looked, now);
    if mind.dependence.gave.is_empty() && mind.eaters.is_empty() {
        return;
    }
    let sight = sight_at(world, rules, here);
    let today = today_u32(world);
    let kj_point = u64::from(rules.needs.kj_per_hunger_point);
    for i in 0..mind.dependence.gave.len() {
        let who = mind.dependence.gave[i].0;
        let at = page_of(&mut mind.eaters, who);
        let seen = world
            .body(who)
            .is_some_and(|b| b.condition().vitality.points() > 0 && within(b.pos(), here, sight));
        if !seen {
            mind.eaters[at].seen_at = None;
            continue;
        }
        let shown = page(mind, who).map(|(c, size)| {
            let hunger = c.seen.map_or(0, |s| u64::try_from(s.hunger).unwrap_or(0));
            (
                hunger * kj_point / 1000 * u64::from(size) / 1000,
                begin(body, mind, size),
            )
        });
        let e = &mut mind.eaters[at];
        if e.seen_at == Some(last) {
            e.sight += now.saturating_sub(last);
        }
        e.seen_at = Some(now);
        let Some((hunger, begin)) = shown else {
            continue;
        };
        let believed = e.believed(begin, (today, super::season_days(world)));
        let spent = e.ate + hunger;
        let worst = e.gaps.iter().copied().max().unwrap_or(0);
        if !e.rang && hunger > 0 && believed > 0 && spent * 1000 > believed * (1000 + worst) {
            e.rang = true;
            if !e.gaps.is_empty() {
                e.least = Some((spent, today));
            }
        }
    }
}

/// What those `mind` feeds ask, kJ: a journée's whole, and what tonight
/// still asks of it. For each, what it believes it eats in a journée,
/// and that less what it saw it eat since dawn, by its tie (as the
/// weighing's pot weighs each of its own). An infant takes the breast;
/// one it believes dead, or never saw, asks nothing. One reading for
/// tonight's ask ([`asked`]) and for a far moment's ([`super::far`]).
pub(super) fn asks(world: &World, rules: &Content, body: &Body, mind: &Mind) -> (u64, u64) {
    let today = today_u32(world);
    let (mut whole, mut sum) = (0, 0);
    for e in &mind.eaters {
        if mind.dependence.given_to(e.who) == 0 {
            continue;
        }
        let Some((c, size)) = page(mind, e.who) else {
            continue;
        };
        if infant(world, rules, mind, e.who) {
            continue;
        }
        let day = e.believed(begin(body, mind, size), (today, super::season_days(world)));
        let left = day.saturating_sub(e.ate);
        let tie = u64::try_from(super::others::tie(world, rules, (body, mind), c)).unwrap_or(0);
        whole += day * tie / 1000;
        sum += left * tie / 1000;
    }
    (whole, sum)
}

/// What tonight still asks for those `mind` feeds, kJ ([`asks`]).
pub(super) fn asked(world: &World, rules: &Content, body: &Body, mind: &Mind) -> u64 {
    asks(world, rules, body, mind).1
}

/// A journée closed for `mind`: for each it feeds, what it saw it eat
/// against the time it had it in sight is one journée's eating, weighing
/// the share of the journée it was in sight (the module's text); its gap
/// kept, unless it was far worse than usual. One its hand gave to no
/// more is forgotten. `eaten`: what each truly ate, for the measure only.
pub(super) fn day_closed(
    (world, rules): (&World, &Content),
    body: Option<&Body>,
    mind: &mut Mind,
    eaten: &BTreeMap<BodyId, u64>,
    learnt: &mut StoresLearnt,
) {
    if mind.eaters.is_empty() {
        return;
    }
    let per_day = world.calendar().ticks_per_day().max(1);
    let day = (today_u32(world), season_days(world));
    let mut eaters = std::mem::take(&mut mind.eaters);
    eaters.retain(|e| mind.dependence.given_to(e.who) > 0);
    for e in &mut eaters {
        let weight = (e.sight.saturating_mul(1000) / per_day).min(1000);
        let begin = body
            .zip(page(mind, e.who))
            .map(|(b, (_, size))| begin(b, mind, size));
        if let (Some(begin), true) = (begin, weight > 0 && mind.stores.need_how().is_some()) {
            let found = e.ate.saturating_mul(per_day) / e.sight.max(1);
            let mut eats = e.eats.unwrap_or(Known {
                value: i64::try_from(begin).unwrap_or(i64::MAX),
                count: INNATE_COUNT,
                last: day.0,
                lived: 0,
                ..Known::default()
            });
            let expected = u64::try_from(eats.read(u64::from(day.0) * 1000, day.1)).unwrap_or(0);
            // The measure, of those tonight asks for (an infant takes the
            // breast).
            if !infant(world, rules, mind, e.who) {
                learnt.named_days += 1;
                learnt.named_believed_kj += e.believed(begin, day);
                learnt.named_seen_kj += e.ate;
                learnt.named_sight_milli += weight;
                learnt.named_eaten_kj += eaten.get(&e.who).copied().unwrap_or(0);
                learnt.named_rang += u64::from(e.rang);
                learnt.named_floors +=
                    u64::from(e.rang && e.least.is_some_and(|l| l.1 + 1 >= day.0));
            }
            if !e.rang {
                clock::overran(&mut e.gaps, found.saturating_sub(expected), expected);
                e.least = None;
            }
            eats.pool(
                i64::try_from(found).unwrap_or(i64::MAX),
                weight,
                super::soi::At::of(world, rules),
            );
            e.eats = Some(eats);
        }
        e.ate = 0;
        e.sight = 0;
        e.rang = false;
    }
    mind.eaters = eaters;
}

impl Brains {
    /// The meals the minds witnessed this tick: one awake, with the eater
    /// in its sight, whose hand gave to that one lately, keeps what it
    /// saw it eat (the form of [`Brains::see_laid`]).
    pub(super) fn see_eaten(&mut self, events: &[Event], world: &World, rules: &Content) {
        for event in events {
            let Event::BodyAte {
                body, energy_kj, ..
            } = event
            else {
                continue;
            };
            let Some(at) = world.body(*body).map(Body::pos) else {
                continue;
            };
            for (&seer, mind) in &mut self.minds {
                if seer == *body || mind.dependence.given_to(*body) == 0 {
                    continue;
                }
                let sees = world.body(seer).is_some_and(|s| {
                    !s.condition().asleep && within(s.pos(), at, sight_at(world, rules, s.pos()))
                });
                if !sees {
                    continue;
                }
                let at = page_of(&mut mind.eaters, *body);
                mind.eaters[at].ate += u64::from(*energy_kj);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Sex;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;

    const CAMP: Pos = Pos::new(5, 5);

    /// A mother and her child of five beside her, the child in her
    /// notebook and fed by her hand lately.
    fn mother_and_child() -> (World, Content, Brains, BodyId, BodyId) {
        let mut rules = Content::sample();
        rules.needs.dependence.people = 4;
        let map = Map::filled(64, 64, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let years = u64::from(world.calendar().days_per_age_year());
        let mother = world.spawn_body(CAMP);
        world.set_birth(mother, 30 * years, Sex::Female);
        let child = world.spawn_near(CAMP).expect("room by the camp");
        world.set_birth(child, 5 * years, Sex::Female);
        world.bodies[1].condition.size_permille = 500;
        let born = world.bodies[1].born_day();
        let mut brains = Brains::new(7);
        brains.adopt_at(&world, &rules, mother, CAMP);
        brains.adopt_at(&world, &rules, child, CAMP);
        let mind = brains.minds.get_mut(&mother).expect("her mind");
        mind.own.push(Close {
            who: child,
            weight: 200_000,
            peak: 200_000,
            help: 0,
            help_peak: 0,
            kin: true,
            child: true,
            born,
            at: Some(CAMP),
            seen: None,
            gone_from: None,
            seen_gone: false,
        });
        mind.dependence.gave_to(&rules.needs.dependence, child, 500);
        (world, rules, brains, mother, child)
    }

    /// Her look at her own and at those she feeds, as a thought gives it.
    fn looks(world: &World, rules: &Content, brains: &mut Brains, id: BodyId) {
        let body = world.body(id).expect("her body");
        let mind = brains.minds.get_mut(&id).expect("her mind");
        super::super::others::see_own(world, rules, body.pos(), mind);
        look(world, rules, (body, body.pos()), mind);
    }

    fn meal(who: BodyId, kj: u32) -> Event {
        Event::BodyAte {
            made: crate::Tick(0),
            body: who,
            item: crate::ItemId(77),
            material: "berries".to_owned(),
            grams: 50,
            energy_kj: kj,
        }
    }

    #[test]
    fn tonight_asks_what_those_it_feeds_will_still_eat_by_what_it_saw_them_eat() {
        // Weighing step 6 redone (24 December 2026), the laws together.
        // What tonight asks is what will still be eaten before tomorrow by
        // itself and by those its hand feeds: for each, what it eats in a
        // journée less what was seen eaten since dawn. The belief of
        // another begins from its own day's eating at the other's size; a
        // meal witnessed lowers what is still asked by as much; a meal
        // out of its sight is not known; one fed what was believed of it
        // and hungry still, past its lived gaps, leaves a least expected.
        let (mut world, rules, mut brains, mother, child) = mother_and_child();
        let own = brains.minds[&mother].stores.need_kj();
        assert!(own > 0, "the kit's day's eating");
        let ask = |world: &World, brains: &Brains| {
            asked(
                world,
                &rules,
                world.body(mother).expect("her body"),
                &brains.minds[&mother],
            )
        };
        // Never seen, nothing to imagine her by.
        assert_eq!(ask(&world, &brains), 0, "never seen");
        looks(&world, &rules, &mut brains, mother);
        let tie = u64::try_from(super::super::others::tie(
            &world,
            &rules,
            (world.body(mother).unwrap(), &brains.minds[&mother]),
            &brains.minds[&mother].own[0],
        ))
        .unwrap();
        assert!(tie > 0, "her child");
        // Half her size: half her own day's eating, by her tie.
        let whole = own / 2 * tie / 1000;
        assert_eq!(ask(&world, &brains), whole, "from her own, to its size");
        // And her own: her day's eating less what she ate.
        let mind = brains.minds.get_mut(&mother).unwrap();
        super::super::store::refresh_store(&world, &rules, mother, mind);
        assert_eq!(mind.stores.wanted(), own + whole);
        // A meal of the child she witnesses: as much less asked.
        let bite = own / 10;
        let bit = u32::try_from(bite).unwrap();
        brains.see_eaten(&[meal(child, bit)], &world, &rules);
        assert_eq!(ask(&world, &brains), (own / 2 - bite) * tie / 1000);
        // A meal she does not witness (asleep): she knows nothing of it.
        world.bodies[0].condition.asleep = true;
        brains.see_eaten(&[meal(child, bit)], &world, &rules);
        assert_eq!(ask(&world, &brains), (own / 2 - bite) * tie / 1000);
        world.bodies[0].condition.asleep = false;
        // An adult her hand never gave to: never counted.
        assert_eq!(brains.minds[&mother].eaters.len(), 1);
        // Fed all she believed of her and hungry still: with no gap lived
        // it is a surprise that corrects nothing; with a gap lived, the
        // least she expects of her from then on.
        world.bodies[1].condition.hunger = crate::Gauge::at(60);
        world.bodies[1].condition.deficit_j =
            60 * u64::from(rules.needs.kj_per_hunger_point) * 1000;
        brains.see_eaten(
            &[meal(child, u32::try_from(own / 2).unwrap())],
            &world,
            &rules,
        );
        looks(&world, &rules, &mut brains, mother);
        let e = &brains.minds[&mother].eaters[0];
        assert!(e.rang && e.least.is_none(), "a first surprise: {e:?}");
        let mind = brains.minds.get_mut(&mother).unwrap();
        mind.eaters[0].rang = false;
        mind.eaters[0].gaps.push(50);
        looks(&world, &rules, &mut brains, mother);
        let e = &brains.minds[&mother].eaters[0];
        let least = e.least.expect("the least she expects").0;
        assert!(least > own / 2 + bite, "what she ate and her hunger shown");
        assert_eq!(
            e.believed(
                own / 2,
                (today_u32(&world), super::super::season_days(&world))
            ),
            least
        );
    }

    #[test]
    fn a_meal_not_witnessed_is_no_meal_not_eaten() {
        // The edge the runs cannot show (24 December 2026): one seen
        // eating half the journée and out of sight the other half does
        // not lower the belief; one not seen teaches nothing; one seen
        // the whole journée eating less does lower it.
        let (world, rules, mut brains, mother, child) = mother_and_child();
        looks(&world, &rules, &mut brains, mother);
        let per_day = world.calendar().ticks_per_day();
        let own = brains.minds[&mother].stores.need_kj();
        let close = |brains: &mut Brains, sight: u64, ate: u64| {
            let mind = brains.minds.get_mut(&mother).unwrap();
            mind.eaters[0].sight = sight;
            mind.eaters[0].ate = ate;
            let mut learnt = StoresLearnt::default();
            day_closed(
                (&world, &rules),
                world.body(mother),
                mind,
                &BTreeMap::new(),
                &mut learnt,
            );
            mind.eaters[0].believed(0, (today_u32(&world), super::super::season_days(&world)))
        };
        let begin = own / 2;
        assert_eq!(brains.minds[&mother].eaters[0].who, child);
        // Not seen: nothing pooled.
        assert_eq!(close(&mut brains, 0, 0), 0, "not seen, nothing learnt");
        // Half the journée in sight, half its day's food eaten in it.
        let half = close(&mut brains, per_day / 2, begin / 2);
        assert!(
            half.abs_diff(begin) <= 1,
            "seen half the journée: {half} for {begin}"
        );
        // The whole journée in sight, half its day's food eaten.
        let less = close(&mut brains, per_day, begin / 2);
        assert!(less < half, "seen the whole journée eating less: {less}");
    }
}
