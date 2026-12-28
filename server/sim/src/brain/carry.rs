//! The act « carry home and lay » (the store found, 21 December 2026; the
//! project lead: « Ce qu'on veut, c'est que lui-même ait trouvé le concept
//! de réserve. C'est je peux aller dehors, trouver un fruit, le manger,
//! mais je peux aussi le ramener pour le conserver, pour le manger plus
//! tard. Et pourquoi est-ce que je ferais ça? Une fois que ça c'est fait,
//! on arrive sur un niveau d'inférence… on ne repense plus à chaque
//! fois. »).
//!
//! **Found**: an act of the body like the look (D50, amended 17 December
//! 2026), drawn in a trial of the hands beside the gestures and the look,
//! with the same chance ([`super::handwork`]'s draw). Drawn, the body
//! holds it for its trial: it gathers beyond its hunger and lays at home
//! what it carries. A trial is judged on its problem's outcome alone
//! (D57): hunger come far from every food it knows and eaten where it
//! stood, of food laid at home, is the problem not there
//! ([`super::problems`]); what the trial did that was new is kept, the
//! act among it when it laid food in its days.
//! **Held**: its count (D66, [`super::causes`], `Act::CarryHome`), born
//! when kept, or held from the start kit as its people's word tells it,
//! as the hollow is ([`super::Brains::teach_carry`]). Done when it lays
//! food at home; counted at each occasion of the problem it was kept
//! from; it falls when it does no better than without, less what laying
//! costs, and fades when neither done nor renewed.
//! **Done at its occasion without weighing again** (D57): while it holds
//! the act, its day's gathering goes on past its hunger, for what it
//! carries home ([`super::store`]'s reserve); without it, a body gathers
//! for its hunger only and wants no reserve. **How much** it carries is
//! what its moments still lack ([`super::far`]; before 28 December 2026
//! a written quantity, `Stores::wanted`).

use super::causes::{self, Act, Tally};
use super::{Brains, Mind, News, Way};
use crate::content::Content;
use crate::{BodyId, World};

/// What happened of the act « carry home and lay » ([`News::Carry`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarryStep {
    /// Drawn in a trial of the hands, beside the gestures and the look.
    Drawn,
    /// Kept: its trial from the problem `problem` judged on its outcome,
    /// food laid at home in its days.
    Kept {
        /// The problem the trial was begun from.
        problem: u8,
    },
    /// Held from the start kit, as its people's word tells it.
    Told,
    /// Its count fell: both sides counted, no better than without, less
    /// what laying costs.
    Fell {
        /// Its count.
        tally: Tally,
        /// What laying took, a done occasion's mean, in game minutes.
        cost_minutes: u32,
        /// What the bad cost the body, in game minutes, as it felt it.
        worth_minutes: u32,
    },
    /// Forgotten: neither done again nor renewed for its seasons.
    Faded {
        /// Its count.
        tally: Tally,
    },
}

/// Whether `mind` holds the act: its count, kept and not yet counted, or
/// drawn in its trial of the hands under way. Without the count of what
/// follows or the problem `hunger` in the content, nothing can find nor
/// count it: every body carries home as before (the section absent, bit
/// for bit as before).
pub(super) fn holds(rules: &Content, mind: &Mind) -> bool {
    rules.needs.causes.is_none()
        || rules.needs.problems.kind_of("hunger").is_none()
        || mind.counts.at_act(Act::CarryHome).is_some()
        || mind.handwork.carry_kept.is_some()
        || (mind.handwork.carry.is_some() && mind.trial.is_some_and(|t| t.way == Way::Hands))
}

/// Whether a trial's draw may offer the act: the count of what follows on
/// (it is what keeps it), and the act not held.
pub(super) fn drawable(rules: &Content, mind: &Mind) -> bool {
    !holds(rules, mind)
}

/// `mind` laid food at its home (D58's laying): the act done, from the
/// tick it set about laying (`since`) to now. In a trial that drew it,
/// it tried it: something new done ([`super::handwork::anything_new`]).
pub(super) fn laid(world: &World, mind: &mut Mind, since: Option<u64>) {
    let now = world.tick().0;
    let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
    let minutes = since.map_or(0, |t| now.saturating_sub(t) / per_minute);
    if mind.handwork.carry == Some(false) && mind.trial.is_some_and(|t| t.way == Way::Hands) {
        mind.handwork.carry = Some(true);
        mind.handwork.gestured = true;
    }
    causes::done_act(
        mind,
        Act::CarryHome,
        u32::try_from(minutes).unwrap_or(u32::MAX),
        (super::today_u32(world), now),
    );
}

/// The act kept by `id`'s trial is counted now (D66's birth, the occasion
/// that kept it), at its hands' next thought, as a deed kept is. The
/// news in `news`.
pub(super) fn born_kept(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &mut Mind),
    news: &mut Vec<News>,
) {
    let Some(problem) = mind.handwork.carry_kept.take() else {
        return;
    };
    let now = world.tick().0;
    let (day, season) = super::day_and_season(world);
    causes::born_act(
        world,
        rules,
        mind,
        (Act::CarryHome, Some(problem)),
        (day, season, now),
    );
    news.push(News::Carry {
        body: id,
        step: CarryStep::Kept { problem },
        at: now,
    });
}

/// `mind` holds the act as a founder does, from its people's word, a
/// whole occasion each side (for the tests of a carrier).
#[cfg(test)]
pub(super) fn hold_told(rules: &Content, mind: &mut Mind) {
    if let Some(hunger) = rules.needs.problems.kind_of("hunger") {
        causes::told_act(rules, mind, (Act::CarryHome, hunger), (1000, 0));
    }
}

impl Brains {
    /// What a founder holds of carrying food home (the store found, 21
    /// December 2026; CLAUDE.md, the start kit: « the founders already
    /// know what millennia of life would have taught them… memories,
    /// never rules »): the act « carry home and lay » with the count a way
    /// kept is born with against hunger, as its people's word tells it
    /// (the count's `told`), as the hollow is held
    /// ([`Brains::teach_container`]). The same founders as the hollow's
    /// (`hands.founders_hollow_years`, the kit's age). Nothing without
    /// the problem `hunger` or the count of what follows.
    pub fn teach_carry(&mut self, world: &World, rules: &Content, id: BodyId) {
        let Some(years) = rules.needs.hands.founders_hollow_years else {
            return;
        };
        let Some(hunger) = rules.needs.problems.kind_of("hunger") else {
            return;
        };
        let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
            return;
        };
        let age = world.age_milli(body);
        if age < u64::from(years) * 1000 || rules.needs.causes.is_none() {
            return;
        }
        let stranger = u8::try_from(rules.needs.trust.stranger_percent.min(100)).unwrap_or(100);
        let share = mind.word_share(rules, stranger, age);
        causes::told_act(
            rules,
            mind,
            (Act::CarryHome, hunger),
            (share, super::today_u32(world)),
        );
        self.news.push(News::Carry {
            body: id,
            step: CarryStep::Told,
            at: world.tick().0,
        });
    }

    /// Whether `id` holds the act « carry home and lay » (a measure).
    #[must_use]
    pub fn carries_home(&self, rules: &Content, id: BodyId) -> bool {
        self.minds.get(&id).is_some_and(|m| holds(rules, m))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Brains, Way};
    use super::*;
    use crate::Event;
    use crate::content::Sex;
    use crate::map::Pos;
    use crate::time::Calendar;

    /// The repository's content, its trials certain for the willing, a
    /// valley of minute ticks and a body with a mind.
    fn valley() -> (Content, World, Brains, BodyId) {
        let mut rules = crate::crops::tests::content();
        rules.needs.trials.try_percent_by_will = vec![(0, 0), (100, 100)];
        rules.needs.trials.try_floor_permille = 0;
        rules.needs.problems.judge_on_outcome = true;
        let mut world = World::with_valley(Calendar::new(1, 1440).unwrap(), &rules, 768);
        let side = i32::try_from(world.map().chunks_wide()).unwrap() * 32;
        let stand = (0..side)
            .flat_map(|y| (0..side).map(move |x| Pos::new(x, y)))
            .find(|&p| world.map().is_passable(p))
            .unwrap();
        let id = world.spawn_body(stand);
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, id);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.will = 100;
        mind.distress_days = 10;
        (rules, world, brains, id)
    }

    /// Hunger called it `tiles` off, and it ate where it stands.
    fn ate(world: &World, rules: &Content, brains: &mut Brains, id: BodyId, tiles: i32) {
        let at = world.body(id).unwrap().pos();
        brains.minds.get_mut(&id).unwrap().hunger_called = Some(Pos::new(at.x + tiles, at.y));
        let event = Event::BodyAte {
            made: crate::Tick(0),
            body: id,
            item: crate::ItemId(77),
            material: "berries".to_owned(),
            grams: 50,
            energy_kj: 100,
        };
        brains.live_problems(&[event], world, rules);
    }

    /// The store found, its laws together (21 December 2026): hunger that
    /// cost a walk is the problem `hunger`, thirst's law; a trial from it
    /// may draw « carry home and lay », and while drawn the body wants a
    /// reserve, which without the act it never does; food laid at home is
    /// the act done; hunger come far from all food it knows and eaten
    /// where it stood keeps the act, its count born; a founder holds it
    /// from the kit; a count that does no better than without falls.
    #[test]
    fn carrying_home_is_found_by_a_trial_held_from_the_kit_and_falls_by_its_count() {
        let (rules, mut world, mut brains, id) = valley();
        let hunger = rules.needs.problems.kind_of("hunger").unwrap();
        let line = i32::try_from(rules.needs.problems.walk_tiles).unwrap();
        // Without the act it wants no reserve.
        let mind = brains.minds.get_mut(&id).unwrap();
        let on_top = |world: &crate::World, mind: &mut super::super::Mind| {
            let body = world.body(id).unwrap();
            super::super::far::refresh(world, &rules, body, mind);
            let eat = u64::from(body.condition().hunger.points())
                * u64::from(rules.needs.kj_per_hunger_point);
            super::super::store::to_gather(&rules, body, mind) - eat
        };
        assert_eq!(on_top(&world, mind), 0);
        // Eaten a few steps from where hunger called: nothing lived.
        ate(&world, &rules, &mut brains, id, line - 1);
        assert!(!brains.minds[&id].carries(hunger));
        // Hunger pulled it off and it walked to eat: lived, and, willing
        // with a flint at its feet, a trial begun.
        let pos = world.body(id).unwrap().pos();
        world.spawn_item("flint", 300, pos);
        ate(&world, &rules, &mut brains, id, 40);
        let mind = brains.minds.get_mut(&id).unwrap();
        assert!(mind.carries(hunger));
        assert!(mind.trial.is_some_and(|t| t.way == Way::Hands));
        // The draw gave « carry home and lay »: held for the trial, it
        // wants a reserve.
        mind.handwork.carry = Some(false);
        assert!(holds(&rules, mind));
        assert!(on_top(&world, mind) > 0);
        // Hunger come far from all food it knows, eaten where it stood,
        // before it laid anything: nothing new, nothing judged.
        let _ = brains.news();
        ate(&world, &rules, &mut brains, id, 0);
        assert!(brains.minds[&id].trial.is_some());
        // It laid food at home: the act tried; the next hunger eaten
        // where it stood keeps it, its count born at its hands' thought.
        let mind = brains.minds.get_mut(&id).unwrap();
        laid(&world, mind, None);
        assert_eq!(mind.handwork.carry, Some(true));
        ate(&world, &rules, &mut brains, id, 0);
        let mind = brains.minds.get_mut(&id).unwrap();
        assert!(mind.trial.is_none());
        assert_eq!(mind.handwork.carry_kept, Some(hunger));
        assert!(holds(&rules, mind), "kept, not yet counted");
        let mut news = Vec::new();
        born_kept(&world, &rules, (id, mind), &mut news);
        assert!(matches!(
            news[..],
            [News::Carry {
                step: CarryStep::Kept { .. },
                ..
            }]
        ));
        let i = mind.counts.at_act(Act::CarryHome).unwrap();
        assert_eq!(mind.counts.held[i].problem, Some(hunger));
        // Laying is the act done.
        world.advance(30, &rules, &mut Vec::new());
        let mind = brains.minds.get_mut(&id).unwrap();
        laid(&world, mind, Some(0));
        let c = mind.counts.held[i];
        assert!(c.done_since && c.spent_since >= 29);
        // Done or not, hunger walked for as often: no better than
        // without, less what laying costs, it falls.
        for k in 0..8 {
            let mind = brains.minds.get_mut(&id).unwrap();
            let Some(i) = mind.counts.at_act(Act::CarryHome) else {
                break;
            };
            if k % 2 == 0 {
                laid(&world, mind, Some(0));
            } else {
                mind.counts.held[i].last_done = None;
            }
            ate(&world, &rules, &mut brains, id, 40);
        }
        assert!(!holds(&rules, &brains.minds[&id]), "it fell");
        assert!(brains.news().iter().any(|n| matches!(
            n,
            News::Carry {
                step: CarryStep::Fell { .. },
                ..
            }
        )));
        // A founder holds it from the kit; a child does not.
        let (rules, mut world, mut brains, _) = valley();
        let (adult, child) = (world.spawn_body(pos), world.spawn_body(pos));
        world.set_birth(adult, 30 * 8, Sex::Female);
        world.set_birth(child, 8, Sex::Male);
        world.advance(1, &rules, &mut Vec::new());
        for b in [adult, child] {
            brains.adopt(&world, &rules, b);
            brains.teach_carry(&world, &rules, b);
        }
        assert!(brains.carries_home(&rules, adult));
        assert!(!brains.carries_home(&rules, child));
    }
}
