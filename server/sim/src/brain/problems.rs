//! A refusal of the world lived and carried in mind as a problem (D50
//! and D57, amended 26 November 2026; the project lead: "not a feeling
//! added to push them, rather a limitation that leads to thought: my arms
//! are full, I can't take more…"; "one may think about a problem in front
//! of it, or later; and in front of it, it is often when one is free").
//!
//! One kind today, read from the content (`content/needs.ron`, section
//! `problems`): `full`, a gathering stopped with the arms full while the
//! plant still bears. Nothing names what would answer it (the label that
//! tied it to a property of the materials is gone, 27 November 2026).
//! A second kind since 29 November 2026 (D57 amended; the project lead:
//! "on est en train de régler la source du problème"), `thirst`: thirst
//! called and the body had to walk to drink ([`drank_thirsty`]). Lived
//! where it drinks, tried as the full arms are, judged on itself: the
//! next time thirst came, did it drink where it stood, of water its own
//! hands had put in a thing?
//!
//! **A need came and nothing at hand answered it** (the store found, 21
//! December 2026; the project lead: « je peux aller dehors, trouver un
//! fruit, le manger, mais je peux aussi le ramener pour le conserver,
//! pour le manger plus tard. Et pourquoi est-ce que je ferais ça? »):
//! thirst's problem is one case of one law ([`answered`]), hunger the
//! other (`hunger`): the need called the body somewhere, and it had to
//! walk `walk_tiles` or farther to answer it. Its occasion is the need
//! come as far from every answer the world gives that it knows (a
//! drinking place; a place bearing food at its last look), and the
//! problem is not there when it was answered where it stood: of water in
//! a hollow, of food it carried or found laid. Nothing names what
//! answers it.
//!
//! **The judge naming no gesture** (D57, amended 29 November 2026, behind
//! the content's `problems.judge_on_outcome`; the project lead: "je vois
//! un problème, je trouve une solution; et si je crois à quelque chose,
//! je continue de le faire"): a trial from a problem aims at nothing in
//! particular, and one judge serves every kind ([`came_again`]): the
//! problem's occasion came and the problem was not there, and what the
//! trial did that was new is kept, whatever it is.
//!
//! **The things to think about** (the project lead's design, for
//! lightness): each body keeps a short list of the problems it lived, at
//! most `mind_slots`, the last lived on top. A problem lived is pushed on
//! top (already there, it moves up and its count grows; the oldest drops
//! off a full list). Living it, the chance of its will may make it mean to
//! try it. At a free moment the brain already passes through (a calm
//! thought its hands reach, by day, or the nightfall's point where a calm
//! trial may be drawn), free of hunger and thirst, the body pops the top
//! problem it means to try and begins a trial of its hands if the things
//! around allow a gesture its hands do not know; with nothing new around,
//! the problem goes back below the top, for a later free moment. The list
//! is read only when a problem is lived and at those free moments, and
//! only when not empty; nothing scans it by tick. A body may also begin
//! there and then, where it lives the problem, if it is free. The gesture is drawn as in any trial of the hands, nothing
//! weighed toward an answer. The trial ends as soon as a gathering
//! stopped full finds the body carrying more than its arms alone, or
//! when `gives_up_seasons` passed, and has one verdict (amended 28
//! November 2026): kept if and only if a chain of its deeds served the
//! problem ("what served is kept"); else given up when the problem was
//! lived again and nothing moved; unjudged, as
//! [`handwork::end_untried`], when nothing new was tried, or when the
//! problem never came back. It is told at the fire
//! with its problem, and only a listener who carries the same problem has
//! a reason to try it.

use super::{Brains, Judged, Mind, News, Trial, Way, before_trial, causes, handwork, today};
use crate::content::Content;
use crate::r#gen::scatter::{self, purpose};
use crate::map::Pos;
use crate::memory::{Record, Store};
use crate::{Body, BodyId, Event, WorkEnd, World};

/// A problem a body lived and carries in mind (D50, amended 26 November
/// 2026): an entry of its things to think about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Problem {
    /// The kind: its index in the content's `problems.kinds`.
    pub kind: u8,
    /// Where it was last lived.
    pub at: Pos,
    /// The day it was last lived.
    pub day: u64,
    /// How many times it was lived since it entered the list.
    pub count: u32,
    /// Its will made it mean to try it, the moment it lived it: it waits
    /// for a free moment with something new around.
    pub minded: bool,
    /// Where and on which day it last looked around in vain at a free
    /// moment: it looks again only beyond the hands' reach or another day.
    looked: Option<(u64, Pos)>,
}

/// A trial begun from a problem (D50, amended 26 November 2026): the
/// problem judges it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProblemAim {
    /// The kind of problem.
    pub kind: u8,
    /// The times the problem came back with the limit unmoved.
    pub returns: u32,
    /// The day its time is out: `gives_up_seasons` after it began, or
    /// later when it saw something new near its end, never past `last`.
    pub until: u64,
    /// The latest day its time may be out (amended 28 November 2026):
    /// its time and the `trial_days` once, however many deeds it sees.
    pub last: u64,
}

/// What happened of a problem (D50, amended 26 November 2026), for the
/// vivarium's measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemStep {
    /// Lived once more.
    Lived,
    /// Its will made the body try, and it could not begin then (not free
    /// where it lived it, or nothing new to gesture around): it waits on
    /// its list for a later free moment.
    Waited,
    /// A trial of the hands begun from it; `heard`: aimed first at deeds
    /// told at the fire with the same problem; `later`: at a free moment
    /// after it was lived, not there and then.
    Began {
        /// Aimed at deeds told with the same problem.
        heard: bool,
        /// Begun at a later free moment.
        later: bool,
    },
    /// Its trial kept: its problem's occasion came and the problem was
    /// relieved (the written way), or not there (the judge on the
    /// outcome, D57 amended 29 November 2026).
    Kept,
    /// Its trial given up: its time out, the problem lived again unmoved.
    Abandoned,
    /// Its trial ended unjudged: nothing new was tried.
    Untried,
    /// Its trial ended unjudged: its time out, the problem never back.
    Lapsed,
}

impl Mind {
    /// Whether it carries the problem of kind `kind` among its things to
    /// think about (D50, amended 26 November 2026).
    pub(super) fn carries(&self, kind: u8) -> bool {
        self.problems.iter().any(|p| p.kind == kind)
    }
}

impl Brains {
    /// The problems the tick's events make lived, and the trials they
    /// judge or begin (D50, amended 26 November 2026).
    pub(super) fn live_problems(&mut self, events: &[Event], world: &World, rules: &Content) {
        for event in events {
            // A hand burnt by a thing it held (block 4, 15 December
            // 2026): the gesture it came of gave the pain, read as its
            // hands read any result.
            if let Event::Burnt {
                body,
                held: Some(item),
                ..
            } = event
                && let (Some(mind), Some(b)) = (self.minds.get_mut(body), world.body(*body))
                && let Some(deed) =
                    handwork::burnt_by(world, rules, (mind, b.condition().pain), *item)
            {
                // Seen by those around: the cry, the thing let go (lot
                // 3a of « apprendre »).
                self.see_hurt(world, rules, (*body, deed), b.condition().pain);
            }
        }
        let kinds = &rules.needs.problems;
        let (full, thirst) = (kinds.kind_of("full"), kinds.kind_of("thirst"));
        let hunger = kinds.kind_of("hunger");
        if full.is_none() && thirst.is_none() && hunger.is_none() {
            return;
        }
        for (index, event) in events.iter().enumerate() {
            // Hunger answered (the store found, 21 December 2026): the
            // law thirst's problem is a case of ([`answered`]).
            if let (Event::BodyAte { body, .. }, Some(kind)) = (event, hunger) {
                let (Some(mind), Some(b)) = (self.minds.get_mut(body), world.body(*body)) else {
                    continue;
                };
                let Some(from) = mind.hunger_called.take() else {
                    continue;
                };
                let within = (&self.memory, self.seed);
                let news = answered(world, rules, within, (*body, b, kind), from, mind);
                self.news.extend(news);
                continue;
            }
            let (id, kind, drank) = match (event, full, thirst) {
                (
                    Event::WorkStopped {
                        body,
                        why: WorkEnd::Full,
                        ..
                    },
                    Some(kind),
                    _,
                ) => (*body, kind, None),
                (Event::BodyDrank { body, .. }, _, Some(kind)) => {
                    // A drink from a hollow is told again by the event
                    // that follows.
                    let hollow = match events.get(index + 1) {
                        Some(Event::DrankFrom {
                            body: who, hollow, ..
                        }) if who == body => Some(*hollow),
                        _ => None,
                    };
                    (*body, kind, Some(hollow))
                }
                _ => continue,
            };
            let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
                continue;
            };
            let within = (&self.memory, self.seed);
            let news = match drank {
                None => stopped_full(world, rules, within, (id, body, kind), mind),
                Some(hollow) => drank_thirsty(world, rules, within, (id, body, kind), hollow, mind),
            };
            self.news.extend(news);
            // What the eye of those around shows of it (lot 3a of
            // « apprendre »): food carried in things beyond the arms;
            // water drunk from a hollow away from any drinking place.
            let things = match drank {
                None => handwork::food_beyond_arms_in(world, rules, id),
                Some(Some(hollow)) if super::water_by(world.map(), body.pos()).is_none() => {
                    vec![hollow]
                }
                Some(_) => Vec::new(),
            };
            self.see_eased(world, rules, (id, kind), &things);
        }
    }
}

impl Brains {
    /// At dawn, the night's cold as each body feels it (D57, amended 2
    /// December 2026, the fire lived): the cold gauge at
    /// `problems.cold_woke_points` or more is lived as the problem
    /// `cold`, pushed on its things to think about and, by the chance of
    /// its will, tried there and then if it is free and something new
    /// lies around, as the thirst it walked for is ([`lived`]). The
    /// carried infants live no day of their own. Nothing here names a
    /// fire: a night by one is only a night less cold.
    pub(super) fn wake_cold(&mut self, world: &World, rules: &Content) {
        let Some(kind) = rules.needs.problems.kind_of("cold") else {
            return;
        };
        let line = rules.needs.problems.cold_woke_points;
        let ids: Vec<BodyId> = self.minds.keys().copied().collect();
        for id in ids {
            let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
                continue;
            };
            if world.is_infant(body, rules) {
                continue;
            }
            let cold = body.condition().cold.points() >= line;
            let within = (&self.memory, self.seed);
            let woken = self.cold_woken.contains(&id);
            let news = woke(world, rules, within, (id, body, kind), (cold, woken), mind);
            self.news.extend(news);
        }
        self.cold_woken.clear();
    }
}

impl Brains {
    /// The bodies the law of sleep woke in the dark with their cold at
    /// `problems.cold_woke_points` or more (the night weighed, 12 December
    /// 2026; the study of the family fire, lot L2: nobody woke of the
    /// cold): each lives the cold there and then ([`lived`]), as at a cold
    /// dawn, and that dawn does not live it again. Its count's occasion
    /// stays the dawn's ([`woke`]): one a night.
    pub(super) fn live_cold_woken(&mut self, world: &World, rules: &Content) {
        let woken = std::mem::take(&mut self.woke_cold);
        let Some(kind) = rules.needs.problems.kind_of("cold") else {
            return;
        };
        for id in woken {
            let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
                continue;
            };
            self.news.push(News::Night {
                body: id,
                what: super::NightLived::WokeCold,
                at: world.tick().0,
            });
            if !self.cold_woken.insert(id) {
                continue;
            }
            let mut news = Vec::new();
            lived(
                world,
                rules,
                (&self.memory, self.seed),
                (id, body, kind),
                mind,
                &mut news,
            );
            self.news.extend(news);
        }
    }
}

/// `id` woke at dawn, its night `cold` or not (D57, amended 2 December
/// 2026; 4 December 2026, the list's (a)): every dawn is an occasion of
/// what it keeps from the cold, counted in its season by the count
/// itself ([`causes::occasion`], D66's circumstance); its trial from the
/// problem judged on the outcome at the next dawn ([`came_again`]), woken
/// cold a return, woken warm the problem not there; then lived when cold
/// ([`lived`]). Nothing here limits the dawns to the season the cold was
/// lived in: that took the season out as the cause in the body's place.
/// The news.
fn woke(
    world: &World,
    rules: &Content,
    within: (&Store, u64),
    (id, body, kind): (BodyId, &Body, u8),
    (cold, woken): (bool, bool),
    mind: &mut Mind,
) -> Vec<News> {
    let mut news = Vec::new();
    let day = today(world);
    // The occasion of what it keeps from the cold (D66). Gone badly, it
    // cost the time the felt cold takes to undo.
    if mind.problems.iter().any(|p| p.kind == kind) {
        let points = u64::from(body.condition().cold.points());
        let undo = u64::from(mind.soi.cold_relief(rules).max(1));
        let felt = u32::try_from(points * 1_440 / undo).unwrap_or(u32::MAX);
        news.extend(causes::occasion(
            world,
            rules,
            (id, mind),
            (kind, !cold, felt),
        ));
    }
    if rules.needs.problems.judge_on_outcome
        && mind
            .trial
            .is_some_and(|t| t.problem.is_some_and(|a| a.kind == kind))
    {
        let now = world.tick().0;
        news.extend(came_again(rules, (id, day, now), (kind, !cold), mind));
    }
    // Woken cold in the dark this night, it lived it then.
    if cold && !woken {
        lived(world, rules, within, (id, body, kind), mind, &mut news);
    }
    news
}

/// A need called `mind` where it stands (D57, amended 29 November 2026;
/// the store found, 21 December 2026: one law for thirst and hunger): it
/// remembers where the first time, until it is answered; a walk decided
/// for anything else and the need waits, the place forgotten. What tells
/// a walk the need cost from an answer where it stood ([`answered`]).
pub(super) fn need_called(mind: &mut Mind, here: Pos, decision: &super::Decision) {
    let walk = matches!(decision.intention, crate::Intention::MoveTo { .. });
    for (need, called) in [
        (super::Why::Thirst, &mut mind.drinks.called_at),
        (super::Why::Hunger, &mut mind.hunger_called),
    ] {
        if decision.why == need {
            called.get_or_insert(here);
        } else if walk {
            *called = None;
        }
    }
}

/// `id` drank, called by its thirst (D57, amended 29 November 2026; the
/// project lead: "plus près de l'eau, je peux être plus paresseux. J'ai
/// moins soif et c'est moins long"): from `hollow`, or at a bank. One
/// case of the law of a need answered ([`answered`]). Drunk where it
/// stood from a hollow its trial made or filled, the thirst eased
/// through it ([`handwork::note_quenched`]). The written judge (the
/// control run, `judge_on_outcome` off) keeps its trial then, and counts
/// a return when it walked again. Thirst itself stays the reflex it is:
/// nothing here decides a drink or a walk. The news.
fn drank_thirsty(
    world: &World,
    rules: &Content,
    within: (&Store, u64),
    (id, body, kind): (BodyId, &Body, u8),
    hollow: Option<crate::ItemId>,
    mind: &mut Mind,
) -> Vec<News> {
    let Some(from) = mind.drinks.called_at.take() else {
        return Vec::new();
    };
    let walked = walked_for(rules, from, body.pos());
    let (day, now) = (today(world), world.tick().0);
    let mut news = Vec::new();
    // Drunk where it stood from a hollow its trial made or filled: the
    // thirst eased through it, in any trial of its hands (D57, amended 1
    // December 2026, O39).
    let eased = !walked && hollow.is_some_and(|h| handwork::note_quenched(world, rules, mind, h));
    if !rules.needs.problems.judge_on_outcome
        && let Some(trial) = mind
            .trial
            .filter(|t| t.problem.is_some_and(|a| a.kind == kind))
    {
        if walked {
            if let Some(aim) = mind.trial.as_mut().and_then(|t| t.problem.as_mut()) {
                aim.returns += 1;
            }
        } else if eased {
            news.extend(judge(rules, (id, day, now), mind, &trial, Came::Absent));
        }
    }
    news.extend(answered(world, rules, within, (id, body, kind), from, mind));
    news
}

/// Whether a need called at `from` and answered at `to` was answered by
/// a walk it cost: `walk_tiles` or farther.
fn walked_for(rules: &Content, from: Pos, to: Pos) -> bool {
    let line = i64::from(rules.needs.problems.walk_tiles);
    super::far(from, to) >= line * line
}

/// `id`'s need of the problem `kind` (thirst or hunger), called at
/// `from`, answered where it stands (D57, amended 29 November 2026; the
/// store found, 21 December 2026: one law, thirst's problem a case of
/// it). The problem is lived when it was answered `walk_tiles` or
/// farther from where the need called: the need pulled it off what it
/// was doing and it had to walk ([`lived`]: pushed, and maybe tried there
/// and then). Its occasion (the judge on the outcome, D66's count): the
/// need came as far as a walk from every answer the world gives that it
/// knows ([`far_from_answer`]); answered where it stood there, the
/// problem was not there, whatever answered it. A need come near what
/// the world gives judges nothing. The news.
fn answered(
    world: &World,
    rules: &Content,
    within: (&Store, u64),
    (id, body, kind): (BodyId, &Body, u8),
    from: Pos,
    mind: &mut Mind,
) -> Vec<News> {
    let walked = walked_for(rules, from, body.pos());
    let (day, now) = (today(world), world.tick().0);
    let mut news = Vec::new();
    if rules.needs.problems.judge_on_outcome && far_from_answer(rules, mind, kind, from) {
        news.extend(occasion_walked(
            world,
            rules,
            (id, mind),
            kind,
            (walked, from, body.pos()),
        ));
        news.extend(came_again(rules, (id, day, now), (kind, !walked), mind));
    }
    if walked {
        lived(world, rules, within, (id, body, kind), mind, &mut news);
    }
    news
}

/// `id`'s gathering stopped full (D50, amended 26 November 2026): its
/// trial from that problem kept when it carries more than its arms, a
/// return counted when its arms alone are full again; the problem then
/// pushed on its things to think about, and, by the chance of its will,
/// a trial begun there and then if it is free and something new lies
/// around. Lived once an armful (amended 30 November 2026): arms filled
/// again after it only ate from them are the armful it lived full, no
/// new occasion; the next one is new once anything left its arms by
/// another way than its mouth. The news.
fn stopped_full(
    world: &World,
    rules: &Content,
    (memory, seed): (&Store, u64),
    (id, body, kind): (BodyId, &Body, u8),
    mind: &mut Mind,
) -> Vec<News> {
    let movement = &rules.movement;
    let arms = body.arms_g(movement);
    // What lies in a hollow set down within its reach is its load too
    // (D57, amended 20 December 2026: one puts and gathers into a hollow
    // on the ground).
    let set_down: u32 = world
        .food_in_hollows_at((body.pos(), body.id()), rules)
        .iter()
        .filter_map(|&(_, food)| world.item(food))
        .map(crate::Item::mass_g)
        .sum();
    let food = body.food_g().saturating_add(set_down);
    // The limit moved: it has more than its arms alone hold.
    let beyond = food > arms;
    // Lived: nothing it has lies in a hollow, and its arms are full, with
    // an armful it did not live full already.
    let lived_now = body.stowed_g() == 0
        && set_down == 0
        && body.food_g() >= arms
        && mind.full_armful.is_none();
    let (day, now) = (today(world), world.tick().0);
    let mut news = Vec::new();
    if rules.needs.problems.judge_on_outcome {
        // Its occasion: a gathering stopped full. Carrying more than its
        // arms, the problem was not there; its arms alone full, it was
        // (D57, amended 29 November 2026).
        if beyond || lived_now {
            // Full, it walks home and back for what it left (D66).
            let home = mind.ways.home;
            news.extend(occasion_walked(
                world,
                rules,
                (id, mind),
                kind,
                (!beyond, home, body.pos()),
            ));
            news.extend(came_again(rules, (id, day, now), (kind, beyond), mind));
        }
    } else if let Some(trial) = mind
        .trial
        .filter(|t| t.problem.is_some_and(|a| a.kind == kind))
    {
        if beyond {
            // It lives it now: what holds its food served it.
            handwork::note_served(world, rules, id, mind);
            news.extend(judge(rules, (id, day, now), mind, &trial, Came::Absent));
        } else if lived_now && let Some(aim) = mind.trial.as_mut().and_then(|t| t.problem.as_mut())
        {
            aim.returns += 1;
        }
    }
    if lived_now {
        mind.full_armful = Some(now);
        lived(
            world,
            rules,
            (memory, seed),
            (id, body, kind),
            mind,
            &mut news,
        );
    }
    news
}

/// An occasion of the problem `kind` to `id` (D66): gone badly (`bad`),
/// it cost the walk between `from` and `to` (and back, for the full
/// arms), at the pace its body learnt ([`Mind`]'s `tile_umin`).
fn occasion_walked(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &mut Mind),
    kind: u8,
    (bad, from, to): (bool, Pos, Pos),
) -> Vec<News> {
    if rules.needs.causes.is_none() {
        return Vec::new();
    }
    let felt = if bad {
        let tiles = super::far(from, to).unsigned_abs().isqrt();
        // The full arms walk home and back; a need walks to its answer.
        let back = if rules.needs.problems.kind_of("full") == Some(kind) {
            2
        } else {
            1
        };
        let minutes = tiles * back * mind.tile_umin / 1_000_000;
        u32::try_from(minutes).unwrap_or(u32::MAX)
    } else {
        0
    };
    causes::occasion(world, rules, (id, mind), (kind, !bad, felt))
}

/// How a trial from a problem stands when it is judged ([`judge`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Came {
    /// The problem's occasion came and the problem was not there.
    Absent,
    /// Its time out, the problem lived again in it.
    Back,
    /// Its time out, the problem never lived again.
    Never,
}

/// The occasion of the problem `kind` came to `id` again, and the
/// problem was there or, `absent`, not (D57, amended 29 November 2026:
/// the judge names no gesture; the project lead: "je vois un problème,
/// je trouve une solution; et si je crois à quelque chose, je continue
/// de le faire"). The one judge of every kind on its outcome: a kind
/// states only its lived fact and this test, no gesture. In `id`'s
/// trial from that problem: lived again, a return is counted; absent
/// after it did something new ([`handwork::anything_new`]), the trial
/// is kept with what was new ([`handwork::keep_what_was_new`]); absent
/// before, nothing is judged yet. The news.
fn came_again(
    rules: &Content,
    (id, day, now): (BodyId, u64, u64),
    (kind, absent): (u8, bool),
    mind: &mut Mind,
) -> Vec<News> {
    let Some(trial) = mind
        .trial
        .filter(|t| t.problem.is_some_and(|a| a.kind == kind))
    else {
        return Vec::new();
    };
    if !absent {
        if let Some(aim) = mind.trial.as_mut().and_then(|t| t.problem.as_mut()) {
            aim.returns += 1;
        }
        return Vec::new();
    }
    if !handwork::anything_new(mind) {
        return Vec::new();
    }
    judge(rules, (id, day, now), mind, &trial, Came::Absent)
}

/// `id` lives the problem `kind` where it stands (D50, amended 26
/// November 2026): pushed on its things to think about, and, by the
/// chance of its will, a trial begun there and then if it is free and
/// something new lies around. Its news added to `news`.
fn lived(
    world: &World,
    rules: &Content,
    (memory, seed): (&Store, u64),
    (id, body, kind): (BodyId, &Body, u8),
    mind: &mut Mind,
    news: &mut Vec<News>,
) {
    let (day, now) = (today(world), world.tick().0);
    push(world, rules, mind, kind, (body.pos(), day));
    news.push(News::Problem {
        body: id,
        kind,
        step: ProblemStep::Lived,
        at: now,
    });
    if !may_begin(rules, kind, mind) {
        return;
    }
    let minded = mind.problems.first().is_some_and(|p| p.minded);
    if !minded {
        let roll = scatter::roll(
            seed,
            purpose::PROBLEM_TRY,
            &[u64::from(id.0), now, u64::from(kind)],
        );
        if roll % 1000 >= handwork::will_chance(rules, mind) {
            return;
        }
        if let Some(p) = mind.problems.first_mut() {
            p.minded = true;
            p.looked = None;
        }
    }
    let again = handwork::Again::of(world, rules, day);
    let thirst = is_thirst(rules, kind);
    if free(world, rules, body, mind)
        && handwork::something_new(world, rules, (id, body.pos()), mind, (again, thirst))
    {
        news.extend(begin(
            world,
            rules,
            (memory, seed),
            (id, day, now),
            kind,
            mind,
            false,
        ));
    } else if !minded {
        news.push(News::Problem {
            body: id,
            kind,
            step: ProblemStep::Waited,
            at: now,
        });
    }
}

/// Whether `at` lies `problems.walk_tiles` or farther from every answer
/// to the need of the problem `kind` the world gives that `mind` knows,
/// none known being far (D57, amended 29 November 2026, the occasion of
/// thirst on the outcome; the lead's delegation; the store found, 21
/// December 2026: one law): where the need, come, would cost the walk
/// the problem is. For thirst, the drinking places it knows; for hunger,
/// the places it saw bearing food at its last look there. What hands
/// laid or carried is no answer of the world's: it is what may make the
/// problem not there. Only its own memory, read when it is answered.
fn far_from_answer(rules: &Content, mind: &Mind, kind: u8, at: Pos) -> bool {
    let line = i64::from(rules.needs.problems.walk_tiles);
    let far = |p: Pos| super::far(p, at) >= line * line;
    if is_thirst(rules, kind) {
        return mind.water.values().all(|w| far(w.stand));
    }
    let side = super::place_side(rules);
    mind.places.iter().all(|(&key, place)| {
        !place.kinds.iter().any(|k| k.holding > 0) || far(super::place_centre(key, side))
    })
}

/// Whether `kind` is the thirst a body had to walk for.
fn is_thirst(rules: &Content, kind: u8) -> bool {
    rules.needs.problems.kind_of("thirst") == Some(kind)
}

/// Free of an urgent need (D50, amended 26 November 2026): not hungry
/// ([`crate::brain::feels_hungry`]: a minute of its hunger costs less than a
/// minute of its work; lot S2, 16 December 2026: before, under the line
/// `HUNGRY`), its thirst not felt (lot S1, 15 December 2026: before, under the line
/// `THIRSTY`).
fn free(world: &World, rules: &Content, body: &Body, mind: &Mind) -> bool {
    let c = body.condition();
    !crate::brain::feels_hungry(world, rules, body, Some(mind)) && c.thirst_felt(&rules.needs) == 0
}

/// Whether a trial from the problem `kind` may begin now: a kind the
/// hands try, the hands able to try, no trial nor call under way, the
/// problem in mind. No count a season (O49, 4 December 2026: before, one
/// trial a season from a problem at most): a trial's cost is its own, the
/// time its gestures take from gathering ([`super::handwork`], O40).
fn may_begin(rules: &Content, kind: u8, mind: &Mind) -> bool {
    if !rules.needs.problems.kind(kind).is_some_and(|k| k.tried) {
        return false;
    }
    if !rules.needs.hands.on() || mind.trial.is_some() || mind.calling.is_some() {
        return false;
    }
    mind.problems.iter().any(|p| p.kind == kind)
}

/// The problem of kind `kind` lived at `at` on `day`, pushed on top of
/// `mind`'s things to think about (the project lead's design): already
/// there, it moves up and its count grows; a list over `mind_slots` lets
/// its oldest drop off. Faded entries go first ([`fade`]).
pub(super) fn push(
    world: &World,
    rules: &Content,
    mind: &mut Mind,
    kind: u8,
    (at, day): (Pos, u64),
) {
    fade(rules, world.calendar().days_per_cycle(), day, mind);
    let entry = match mind.problems.iter().position(|p| p.kind == kind) {
        Some(i) => {
            let mut p = mind.problems.remove(i);
            p.at = at;
            p.day = day;
            p.count = p.count.saturating_add(1);
            p
        }
        None => Problem {
            kind,
            at,
            day,
            count: 1,
            minded: false,
            looked: None,
        },
    };
    mind.problems.insert(0, entry);
    let slots = usize::try_from(rules.needs.problems.mind_slots).unwrap_or(usize::MAX);
    mind.problems.truncate(slots.max(1));
}

/// Whether [`free_moment`] would do anything for `id` at `here` on `day`
/// (lot E of the light brain, 6 December 2026): a problem to fade, or
/// its top problem in mind, not looked at here today, the body free and a
/// trial able to begin. A piece of its hands then gives way to a thought.
pub(super) fn moment_due(
    world: &World,
    rules: &Content,
    (id, here, day): (BodyId, Pos, u64),
    mind: &Mind,
) -> bool {
    if mind.problems.is_empty() {
        return false;
    }
    let keep = u64::from(
        rules
            .needs
            .problems
            .fade_days(world.calendar().days_per_cycle()),
    );
    if mind
        .problems
        .iter()
        .any(|p| day.saturating_sub(p.day) >= keep)
    {
        return true;
    }
    let Some(p) = mind.problems.iter().find(|p| p.minded) else {
        return false;
    };
    let near = i64::from(rules.needs.hands.near_tiles);
    !p.looked
        .is_some_and(|(d, at)| d == day && super::far(at, here) <= near)
        && world.body(id).is_some_and(|b| free(world, rules, b, mind))
        && may_begin(rules, p.kind, mind)
}

/// A free moment of `id` at `here` (D50, amended 26 November 2026; the
/// project lead's design, "when one is free", by day as by night): a
/// calm thought its hands reach (no need called it, not at night nor
/// walking home), or the nightfall's point where a calm trial may be
/// drawn. With things to think about, the faded ones go and it pops the
/// top one its will made it mean to try; free and the problem able to
/// begin, it begins a trial of its hands when the things around allow a
/// gesture its hands do not know; with nothing new, the problem goes back
/// below the top, and it looks again only beyond the hands' reach of here
/// or another day. Empty, nothing is done. The news.
pub(super) fn free_moment(
    world: &World,
    rules: &Content,
    (memory, seed): (&Store, u64),
    (id, here, day, now): (BodyId, Pos, u64, u64),
    mind: &mut Mind,
) -> Vec<News> {
    if mind.problems.is_empty() {
        return Vec::new();
    }
    fade(rules, world.calendar().days_per_cycle(), day, mind);
    let Some(top) = mind.problems.iter().position(|p| p.minded) else {
        return Vec::new();
    };
    let p = mind.problems[top];
    let near = i64::from(rules.needs.hands.near_tiles);
    if p.looked
        .is_some_and(|(d, at)| d == day && super::far(at, here) <= near)
        || !world.body(id).is_some_and(|b| free(world, rules, b, mind))
        || !may_begin(rules, p.kind, mind)
    {
        return Vec::new();
    }
    let again = handwork::Again::of(world, rules, day);
    let thirst = is_thirst(rules, p.kind);
    if handwork::something_new(world, rules, (id, here), mind, (again, thirst)) {
        return begin(
            world,
            rules,
            (memory, seed),
            (id, day, now),
            p.kind,
            mind,
            true,
        );
    }
    // Nothing new around: back below the top.
    let mut p = mind.problems.remove(top);
    p.looked = Some((day, here));
    let below = (top + 1).min(mind.problems.len());
    mind.problems.insert(below, p);
    Vec::new()
}

/// `id` begins on `day` a trial of its hands from the problem `kind`
/// (D50, amended 26 November 2026): counted against the season, aimed
/// first at the deeds told at the fire with the same problem, those
/// whose result it knows left out (D57, amended 28 November 2026: its
/// memory brings them back when a deed aimed at needs what they give),
/// else its gestures drawn as any trial of the hands; its time
/// `gives_up_seasons` from today. `later`: at a free moment after it was
/// lived. The news.
fn begin(
    world: &World,
    rules: &Content,
    (memory, _): (&Store, u64),
    (id, day, now): (BodyId, u64, u64),
    kind: u8,
    mind: &mut Mind,
    later: bool,
) -> Vec<News> {
    let trials = &rules.needs.trials;
    let span = rules
        .needs
        .problems
        .kind(kind)
        .map_or(1, |k| k.gives_up_days(world.calendar().days_per_cycle()));
    if let Some(p) = mind.problems.iter_mut().find(|p| p.kind == kind) {
        p.minded = false;
        p.looked = None;
    }
    let before = mind.ways;
    let told = told_with(memory, mind, kind);
    let sifted = handwork::sift(mind, handwork::Again::of(world, rules, day), &told);
    if sifted.new.is_empty() {
        mind.handwork.drop_aim();
    } else {
        handwork::aim_at(mind, &sifted.new, day);
    }
    handwork::note_heard(mind, &told, day);
    mind.trial = Some(Trial {
        way: Way::Hands,
        before,
        started_day: day,
        before_days: before_trial(world, trials, mind, Way::Hands, day),
        heard: super::HeardDays::default(),
        problem: Some(ProblemAim {
            kind,
            returns: 0,
            until: day + u64::from(span),
            last: day + u64::from(span) + u64::from(trials.trial_days),
        }),
    });
    mind.changed_day = Some(day);
    let heard = !sifted.new.is_empty();
    let mut news = vec![
        News::Trying {
            body: id,
            way: Way::Hands,
            before,
            after: mind.ways,
            heard,
            at: now,
        },
        News::Problem {
            body: id,
            kind,
            step: ProblemStep::Began { heard, later },
            at: now,
        },
    ];
    news.extend(handwork::again_news(id, &sifted.again, now));
    news
}

/// The deeds of the hands told at the fire with the problem `kind`, kept,
/// that `mind` does not know (D50, amended 26 November 2026: "problem X,
/// deed Y, it worked"), each with its number of tellers.
fn told_with(memory: &Store, mind: &Mind, kind: u8) -> Vec<(super::Deed, u32)> {
    let mut told: Vec<(super::Deed, Vec<BodyId>)> = Vec::new();
    for access in &mind.heard_ways {
        let Some(Record::Trial {
            way: Way::Hands,
            kept: true,
            after,
            problem: Some(k),
            ..
        }) = memory.get(access.record)
        else {
            continue;
        };
        if *k != kind {
            continue;
        }
        for deed in after.hands.iter() {
            if mind.ways.hands.contains(deed) {
                continue;
            }
            match told.iter_mut().find(|(d, _)| *d == deed) {
                Some((_, by)) if !by.contains(&access.by) => by.push(access.by),
                Some(_) => {}
                None => told.push((deed, vec![access.by])),
            }
        }
    }
    told.into_iter()
        .map(|(d, by)| (d, u32::try_from(by.len()).unwrap_or(u32::MAX)))
        .collect()
}

/// `mind`'s trial from a problem ended (D50, amended 26 and 28 November
/// 2026). Unjudged when nothing new was tried
/// ([`handwork::end_untried`]). Else by the one verdict of a trial of the
/// hands: kept if and only if a chain of its deeds served the problem it
/// lived ([`handwork::keep_what_served`]), at whichever ending: the
/// gathering stopped beyond its arms, its time out with the problem back
/// or never back. Kept, its will learns a success and the tale told is a
/// success with its problem. Not kept and `judged` (the problem came
/// back unmoved in its time), it is given up: its will learns a failure,
/// told with its problem. Not kept and never judged by its problem, it
/// lapses: nothing told, its will as it was. A trial judged on its
/// problem's outcome ([`handwork::on_outcome`]; D57, amended 29 November
/// 2026) is kept only when the problem came and was not there
/// ([`Came::Absent`]), with what it did that was new; at its time out it
/// is given up or lapses the same way. The news.
fn judge(
    rules: &Content,
    (id, day, now): (BodyId, u64, u64),
    mind: &mut Mind,
    trial: &Trial,
    came: Came,
) -> Vec<News> {
    let Some(kind) = trial.problem.map(|a| a.kind) else {
        return Vec::new();
    };
    if let Some(untried) = handwork::end_untried(mind, trial, (id, now)) {
        return vec![
            untried,
            News::Problem {
                body: id,
                kind,
                step: ProblemStep::Untried,
                at: now,
            },
        ];
    }
    let outcome = handwork::on_outcome(rules, trial);
    let kept = if outcome {
        came == Came::Absent && handwork::keep_what_was_new(rules, mind, kind)
    } else {
        handwork::keep_what_served(rules, mind, Some(kind))
    };
    // Judged by its problem: lived again in its time, or, the written
    // way, its occasion come. On the outcome, an absence that kept
    // nothing (its hands full of deeds) is no failure.
    let judged = match came {
        Came::Never => false,
        Came::Back => true,
        Came::Absent => kept || !outcome,
    };
    mind.handwork.drop_aim();
    mind.trial = None;
    if !kept && !judged {
        return vec![
            News::Untried { body: id, at: now },
            News::Problem {
                body: id,
                kind,
                step: ProblemStep::Lapsed,
                at: now,
            },
        ];
    }
    // Told with its problem: the chain that served it, not every deed
    // its hands keep (D50, amended 1 December 2026); given up, no chain.
    let tale = std::mem::take(&mut mind.handwork.tale);
    let mut after = mind.ways;
    after.hands = if kept {
        tale
    } else {
        handwork::Deeds::default()
    };
    mind.judged = Some(Judged {
        way: Way::Hands,
        after,
        up: true,
        kept,
        before: trial.before_days,
        during: mind.lately(rules.needs.trials.trial_days),
        grades: None,
        problem: Some(kind),
        lost: 0,
        turned: false,
    });
    mind.learn_will(rules, kept);
    if kept {
        mind.changed_day = Some(day);
    }
    vec![
        News::Tried {
            body: id,
            way: Way::Hands,
            kept,
            heard_days: trial.heard.days,
            heard_nights: trial.heard.nights,
            grades: None,
            lost: 0,
            turned: false,
            at: now,
        },
        News::Problem {
            body: id,
            kind,
            step: if kept {
                ProblemStep::Kept
            } else {
                ProblemStep::Abandoned
            },
            at: now,
        },
    ]
}

/// At nightfall on `day` (a cycle of `per_year` days): a trial from a
/// problem whose time is out ends ([`judge`]): kept when a chain of it
/// served, else given up when the problem came back unmoved in it, else
/// lapsed unjudged; its news in `news` and `true` then: nothing else
/// changes that night, as after any trial ended; any other trial under
/// way is due, returned, when its days are over.
pub(super) fn nightfall(
    rules: &Content,
    (id, day, now, per_year): (BodyId, u64, u64, u32),
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> (Option<Trial>, bool) {
    let Some(trial) = mind.trial else {
        return (None, false);
    };
    if let Some(aim) = trial.problem {
        let over = day >= aim.until;
        if over {
            let came = if aim.returns > 0 {
                Came::Back
            } else {
                Came::Never
            };
            news.extend(judge(rules, (id, day, now), mind, &trial, came));
        }
        return (None, over);
    }
    let days = rules.needs.trials.days_for(trial.way.key(), per_year);
    (
        (day >= trial.started_day + u64::from(days)).then_some(trial),
        false,
    )
}

/// The problems among `mind`'s things to think about not lived for the
/// content's `fades_seasons` by `day` are forgotten (D50, amended 26
/// November 2026), as the lessons fade: checked only when the list is
/// touched.
pub(super) fn fade(rules: &Content, days_per_cycle: u32, day: u64, mind: &mut Mind) {
    if mind.problems.is_empty() {
        return;
    }
    let keep = u64::from(rules.needs.problems.fade_days(days_per_cycle));
    mind.problems.retain(|p| day.saturating_sub(p.day) < keep);
}

#[cfg(test)]
mod tests {
    use super::super::{Brains, Deed, Deeds, Lately, NOTHING, Ways};
    use super::*;
    use crate::Intention;
    use crate::hands::Gesture;
    use crate::memory::Access;
    use crate::time::Calendar;

    /// The repository's content, its trials made certain for the willing
    /// in distress and never for a will of 0 (no floor), a valley of
    /// minute ticks and a body with a mind: the rules, world, brains and
    /// body.
    fn valley() -> (Content, World, Brains, BodyId) {
        let mut rules = crate::crops::tests::content();
        rules.needs.trials.try_percent_by_will = vec![(0, 0), (100, 100)];
        rules.needs.trials.try_floor_permille = 0;
        let mut world = World::with_valley(Calendar::new(1, 1440).unwrap(), &rules, 768);
        let side = i32::try_from(world.map().chunks_wide()).unwrap() * 32;
        let stand = (0..side)
            .flat_map(|y| (0..side).map(move |x| Pos::new(x, y)))
            .find(|&p| world.map().is_passable(p))
            .unwrap();
        let id = world.spawn_body(stand);
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, id);
        (rules, world, brains, id)
    }

    /// `mind`'s will and its days of distress.
    fn willing(brains: &mut Brains, id: BodyId, will: u8) {
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.will = will;
        mind.distress_days = 10;
    }

    /// Lays `grams` of `material` at the body's feet and has it picked up.
    fn take(world: &mut World, rules: &Content, id: BodyId, material: &str, grams: u32) {
        let pos = world.body(id).unwrap().pos();
        let item = world.spawn_item(material, grams, pos);
        world.queue(Intention::PickUp { body: id, item });
        world.advance(1, rules, &mut Vec::new());
    }

    /// A birch bark folded into a hollow, its own, set down at its feet
    /// (D57, amended 20 December 2026: a hollow is filled set down): the
    /// hollow.
    fn set_hollow(world: &mut World, rules: &Content, id: BodyId) -> crate::ItemId {
        let pos = world.body(id).unwrap().pos();
        let item = world.spawn_hollow("birch_bark", 200, pos, rules);
        world.items.get_mut(&item).unwrap().laid_by = Some(id);
        item
    }

    /// Puts the food of its arms in `hollow`.
    fn stow(world: &mut World, rules: &Content, id: BodyId, hollow: crate::ItemId) {
        let food: Vec<crate::ItemId> = world
            .body(id)
            .unwrap()
            .inventory()
            .filter(|i| *i != hollow && world.item(*i).unwrap().within().is_none())
            .collect();
        for item in food {
            assert!(world.put_now(id, (item, hollow), rules).is_some());
        }
    }

    fn put_berries(rules: &Content) -> Deed {
        let index = |id: &str| {
            u16::try_from(rules.materials.iter().position(|m| m.id == id).unwrap()).unwrap()
        };
        Deed {
            gesture: Gesture::PutIn,
            on: index("berries"),
            with: index("birch_bark") | handwork::HOLLOW,
        }
    }

    /// Lays a flint at its feet: something new to take.
    fn flint_here(world: &mut World, id: BodyId) {
        let pos = world.body(id).unwrap().pos();
        world.spawn_item("flint", 300, pos);
    }

    /// Its hunger at `points`.
    fn hunger(world: &mut World, rules: &Content, id: BodyId, points: u32) {
        let b = world.bodies.iter_mut().find(|b| b.id == id).unwrap();
        // Its reserve short of so many points' worth: as hungry.
        b.condition.deficit_j =
            u64::from(points) * u64::from(rules.needs.kj_per_hunger_point) * 1000;
        b.condition.hunger = crate::Gauge::at(points);
        b.condition.press_at(points);
        // At dawn the body clock holds its pressing hunger under its top
        // (felt hunger, 23 December 2026): a test's hungry body is one
        // whose fat is spent enough to weigh a minute of its work.
        if points >= crate::brain::TEST_HUNGER {
            b.condition.deficit_j = b.condition.reserve_j(&rules.needs) * 3 / 5;
        }
    }

    /// At nightfall on `day`: the trial's end, if any.
    fn night(
        world: &World,
        brains: &mut Brains,
        rules: &Content,
        id: BodyId,
        day: u64,
    ) -> Vec<News> {
        let cycle = world.calendar().days_per_cycle();
        let mind = brains.minds.get_mut(&id).unwrap();
        let mut news = Vec::new();
        let _ = nightfall(rules, (id, day, 0, cycle), mind, &mut news);
        news
    }

    /// Its arms full of berries, nothing to hold more.
    fn arms_full(world: &mut World, rules: &Content, id: BodyId) {
        let arms = world.body(id).unwrap().arms_g(&rules.movement);
        take(world, rules, id, "berries", arms);
        let body = world.body(id).unwrap();
        assert_eq!(body.food_g(), arms, "its arms full");
    }

    /// A gathering stopped full, a tick later, a new armful: it laid the
    /// last one down.
    fn stopped(world: &mut World, rules: &Content, brains: &mut Brains, id: BodyId) {
        if let Some(mind) = brains.minds.get_mut(&id) {
            mind.full_armful = None;
        }
        filled_again(world, rules, brains, id);
    }

    /// A gathering stopped full, a tick later, its armful the same: it
    /// only ate from it since it last lived it full.
    fn filled_again(world: &mut World, rules: &Content, brains: &mut Brains, id: BodyId) {
        world.advance(1, rules, &mut Vec::new());
        let event = Event::WorkStopped {
            body: id,
            gives: "berries".to_owned(),
            grams: 100,
            why: WorkEnd::Full,
        };
        brains.live_problems(&[event], world, rules);
    }

    fn fold_bark(rules: &Content) -> Deed {
        Deed {
            gesture: Gesture::Fold,
            on: u16::try_from(
                rules
                    .materials
                    .iter()
                    .position(|m| m.id == "birch_bark")
                    .unwrap(),
            )
            .unwrap(),
            with: NOTHING,
        }
    }

    fn steps(news: &[News]) -> Vec<ProblemStep> {
        news.iter()
            .filter_map(|n| match n {
                News::Problem { step, .. } => Some(*step),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn waking_cold_is_lived_as_a_problem_and_a_mild_night_is_not() {
        // The fire lived (2 December 2026): the night's cold felt at
        // dawn, at half the gauge or more, is the problem `cold`.
        let (rules, mut world, mut brains, id) = valley();
        let cold = rules.needs.problems.kind_of("cold").unwrap();
        let line = rules.needs.problems.cold_woke_points;
        assert_eq!(line, 50);
        let set = |world: &mut World, points: u32| {
            let b = world.bodies.iter_mut().find(|b| b.id == id).unwrap();
            b.condition.cold = crate::Gauge::at(points);
        };
        set(&mut world, line - 1);
        brains.wake_cold(&world, &rules);
        assert!(
            !brains.minds[&id].carries(cold),
            "a mild night is no problem"
        );
        set(&mut world, line);
        brains.wake_cold(&world, &rules);
        assert!(brains.minds[&id].carries(cold));
        assert!(brains.news.iter().any(|n| matches!(
            n,
            News::Problem { body, kind, step: ProblemStep::Lived, .. } if *body == id && *kind == cold
        )));
    }

    #[test]
    fn woken_cold_in_the_dark_it_lives_the_cold_there_and_the_dawn_not_again() {
        // The night weighed (12 December 2026; the family fire study, lot
        // L2: nobody woke of the cold): woken by the law of sleep in the
        // dark, cold, a body lives the cold there and then; the dawn after
        // does not live it a second time.
        let (rules, mut world, mut brains, id) = valley();
        let cold = rules.needs.problems.kind_of("cold").unwrap();
        let b = world.bodies.iter_mut().find(|b| b.id == id).unwrap();
        b.condition.cold = crate::Gauge::at(rules.needs.problems.cold_woke_points + 10);
        brains.woke_cold.push(id);
        brains.live_cold_woken(&world, &rules);
        assert!(brains.minds[&id].carries(cold), "lived in the night");
        assert!(brains.news.iter().any(|n| matches!(
            n,
            News::Night { body, what: super::super::NightLived::WokeCold, .. } if *body == id
        )));
        let lived = |brains: &Brains| {
            brains
                .news
                .iter()
                .filter(|n| {
                    matches!(
                        n,
                        News::Problem {
                            step: ProblemStep::Lived,
                            ..
                        }
                    )
                })
                .count()
        };
        assert_eq!(lived(&brains), 1);
        brains.wake_cold(&world, &rules);
        assert_eq!(lived(&brains), 1, "the dawn does not live it again");
        // The next night's dawn, not woken: lived at the dawn as before.
        brains.wake_cold(&world, &rules);
        assert_eq!(lived(&brains), 2);
    }

    #[test]
    fn a_trial_from_the_cold_is_kept_when_a_dawn_of_its_season_finds_it_warm() {
        // The judge on the outcome (2 December 2026, the fire lived):
        // woken under the line at a dawn of the season it lived the cold
        // in, what the trial did that was new is kept, whatever it is.
        let (rules, mut world, mut brains, id) = valley();
        let cold = rules.needs.problems.kind_of("cold").unwrap();
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        let set = |world: &mut World, points: u32| {
            let b = world.bodies.iter_mut().find(|b| b.id == id).unwrap();
            b.condition.cold = crate::Gauge::at(points);
        };
        set(&mut world, 80);
        brains.wake_cold(&world, &rules);
        assert_eq!(
            steps(&brains.news()),
            [
                ProblemStep::Lived,
                ProblemStep::Began {
                    heard: false,
                    later: false
                }
            ]
        );
        let flint = u16::try_from(
            rules
                .materials
                .iter()
                .position(|m| m.id == "flint")
                .unwrap(),
        )
        .unwrap();
        let take = Deed {
            gesture: Gesture::PickUp,
            on: flint,
            with: NOTHING,
        };
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        mind.handwork.made(take, [None, None], crate::ItemId(9));
        // Cold again: a return, nothing kept.
        brains.wake_cold(&world, &rules);
        assert_eq!(
            brains.minds[&id]
                .trial
                .and_then(|t| t.problem)
                .map(|a| a.returns),
            Some(1)
        );
        // A warm dawn: kept, the pick-up with it (a superstition, as
        // people keep; its count judges it after, D66).
        set(&mut world, 20);
        let _ = brains.news();
        brains.wake_cold(&world, &rules);
        assert!(steps(&brains.news()).contains(&ProblemStep::Kept));
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none());
        assert!(mind.ways.hands.contains(take));
        assert!(mind.carries(cold), "still on its list: lived twice");
    }

    #[test]
    fn the_first_warm_dawn_of_a_new_season_is_judged_as_any_dawn() {
        // The list's (a), 4 December 2026: the judge no longer takes the
        // season out as the cause in the body's place. The cold lived at
        // the first dawn of summer, the next dawn warm: its trial is kept,
        // a superstition its count, season by season, may let fall.
        let (rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        let summer = super::super::season_bounds(&world, 0).1 + 1;
        let per_day = world.calendar().ticks_per_day();
        let set = |world: &mut World, points: u32| {
            let b = world.bodies.iter_mut().find(|b| b.id == id).unwrap();
            b.condition.cold = crate::Gauge::at(points);
        };
        world.tick = crate::Tick(summer * per_day);
        set(&mut world, 80);
        brains.wake_cold(&world, &rules);
        assert!(brains.minds[&id].trial.is_some(), "a trial from the cold");
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        let take = Deed {
            gesture: Gesture::PickUp,
            on: 0,
            with: NOTHING,
        };
        mind.handwork.made(take, [None, None], crate::ItemId(9));
        let _ = brains.news();
        world.tick = crate::Tick((summer + 1) * per_day);
        set(&mut world, 20);
        brains.wake_cold(&world, &rules);
        assert!(steps(&brains.news()).contains(&ProblemStep::Kept));
    }

    #[test]
    fn a_gathering_stopped_with_the_arms_full_is_remembered_as_a_problem_and_fades() {
        let (rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 0);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        stopped(&mut world, &rules, &mut brains, id);
        let at = world.body(id).unwrap().pos();
        let mind = &brains.minds[&id];
        assert_eq!(mind.problems.len(), 1);
        let p = mind.problems[0];
        assert_eq!((p.kind, p.at, p.day, p.count), (0, at, 0, 2));
        assert!(mind.carries(0));
        assert_eq!(steps(&brains.news()), [ProblemStep::Lived; 2]);
        // Not lived for the content's seasons: forgotten.
        let cycle = world.calendar().days_per_cycle();
        let keep = u64::from(rules.needs.problems.fade_days(cycle));
        let mind = brains.minds.get_mut(&id).unwrap();
        fade(&rules, cycle, keep - 1, mind);
        assert!(mind.carries(0));
        fade(&rules, cycle, keep, mind);
        assert!(!mind.carries(0));
    }

    #[test]
    fn arms_filled_again_after_a_meal_from_them_are_the_armful_lived_full() {
        // 29 November 2026: "full arms" lived 67,753 times for 18 trials
        // kept, most of it a body eating from its full arms at the bush
        // and filling them again, each fill a new problem. Now one
        // armful, one problem; the next is new once something left its
        // arms by another way than its mouth.
        let (rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 0);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        // It eats from its arms and fills them again, twice.
        filled_again(&mut world, &rules, &mut brains, id);
        filled_again(&mut world, &rules, &mut brains, id);
        assert_eq!(steps(&brains.news()), [ProblemStep::Lived]);
        assert_eq!(brains.minds[&id].problems[0].count, 1);
        // Eating or gathering leaves the armful the same; laying, giving, stowing or putting in makes the next one new.
        let item = crate::ItemId(1);
        let body = id;
        assert!(!super::super::lightens_arms(&Intention::Eat { body, item }));
        assert!(super::super::lightens_arms(&Intention::Drop { body, item }));
        stopped(&mut world, &rules, &mut brains, id);
        assert_eq!(steps(&brains.news()), [ProblemStep::Lived]);
        assert_eq!(brains.minds[&id].problems[0].count, 2);
    }

    #[test]
    fn carrying_beyond_the_arms_or_without_the_section_is_no_problem() {
        let (mut rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 100);
        let hollow = set_hollow(&mut world, &rules, id);
        take(&mut world, &rules, id, "berries", 1000);
        stow(&mut world, &rules, id, hollow);
        take(&mut world, &rules, id, "berries", 1000);
        let body = world.body(id).unwrap();
        let set_down: u32 = world
            .food_in_hollows_at((body.pos(), id), &rules)
            .iter()
            .map(|&(_, food)| world.item(food).unwrap().mass_g())
            .sum();
        assert!(body.food_g() + set_down > body.arms_g(&rules.movement));
        stopped(&mut world, &rules, &mut brains, id);
        assert_eq!(brains.minds[&id].problems.len(), 0);
        // A hollow merely set down moves no limit (amended 27 November
        // 2026): its arms full beside it, empty, the problem is lived.
        let (_, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 0);
        set_hollow(&mut world, &rules, id);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        assert_eq!(brains.minds[&id].problems.len(), 1);
        let (_, mut world, mut brains, id) = valley();
        rules.needs.problems = crate::content::Problems::default();
        willing(&mut brains, id, 100);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        assert_eq!(brains.minds[&id].problems.len(), 0);
        assert!(brains.minds[&id].trial.is_none());
        assert_eq!(brains.news().len(), 0);
    }

    #[test]
    fn only_a_willing_body_begins_a_trial_of_its_hands_from_its_problem() {
        let (rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 0);
        flint_here(&mut world, id);
        arms_full(&mut world, &rules, id);
        for _ in 0..30 {
            stopped(&mut world, &rules, &mut brains, id);
        }
        assert!(brains.minds[&id].trial.is_none(), "a will of 0 never tries");
        willing(&mut brains, id, 100);
        stopped(&mut world, &rules, &mut brains, id);
        let trial = brains.minds[&id].trial.expect("the willing tries");
        assert_eq!(trial.way, Way::Hands);
        let aim = trial.problem.expect("from its problem");
        assert_eq!((aim.kind, aim.returns), (0, 0));
        assert!(brains.minds[&id].handwork.aim.is_empty(), "nothing told");
        let news = brains.news();
        assert!(
            steps(&news).contains(&ProblemStep::Began {
                heard: false,
                later: false
            }),
            "{news:?}"
        );
    }

    #[test]
    fn a_trial_from_a_problem_is_kept_when_it_carries_more_than_its_arms_next_time() {
        let (mut rules, mut world, mut brains, id) = valley();
        // The written way, kept as the control run (D57, amended 29 November 2026).
        rules.needs.problems.judge_on_outcome = false;
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        let deed = fold_bark(&rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        assert!(mind.trial.is_some());
        // In its trial it folded the bark and put its berries in it,
        // gestures new to its hands; it also took a pebble, of which
        // nothing came that served.
        let put = put_berries(&rules);
        let pebble = Deed {
            gesture: Gesture::PickUp,
            on: u16::try_from(
                rules
                    .materials
                    .iter()
                    .position(|m| m.id == "pebble")
                    .unwrap(),
            )
            .unwrap(),
            with: NOTHING,
        };
        mind.handwork.gestured = true;
        // Seen in its trial, not kept (amended 28 November 2026).
        for seen in [deed, put, pebble] {
            mind.handwork.see(seen, 32);
        }
        let _ = brains.news();
        // The hollow merely set down, its arms full again: the limit has
        // not moved (amended 27 November 2026).
        let hollow = set_hollow(&mut world, &rules, id);
        // The thread of its trial: that very bark folded, its berries
        // put in that very hollow (amended 28 November 2026: what is
        // kept is what really took part).
        let hands = &mut brains.minds.get_mut(&id).unwrap().handwork;
        hands.made(deed, [Some(hollow), None], hollow);
        hands.made(put, [None, Some(hollow)], hollow);
        stopped(&mut world, &rules, &mut brains, id);
        assert_eq!(
            brains.minds[&id]
                .trial
                .and_then(|t| t.problem)
                .map(|a| a.returns),
            Some(1)
        );
        let _ = brains.news();
        stow(&mut world, &rules, id, hollow);
        take(&mut world, &rules, id, "berries", 1000);
        stopped(&mut world, &rules, &mut brains, id);
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none());
        assert!(mind.ways.hands.contains(deed), "what served is kept");
        assert!(mind.ways.hands.contains(put));
        assert!(
            !mind.ways.hands.contains(pebble) && mind.handwork.saw(pebble),
            "a deed of which nothing came that served is not kept: seen"
        );
        assert_eq!(
            mind.handwork.kept,
            [put, deed],
            "its own, from a kept trial"
        );
        let judged = mind.judged.expect("told tonight");
        assert!(judged.kept);
        assert_eq!(judged.problem, Some(0), "told with its problem");
        let news = brains.news();
        assert_eq!(steps(&news), [ProblemStep::Kept]);
        assert!(news.iter().any(|n| matches!(
            n,
            News::Tried {
                way: Way::Hands,
                kept: true,
                ..
            }
        )));
    }

    #[test]
    fn a_trial_from_a_problem_is_given_up_when_its_season_passed_with_the_problem_unmoved() {
        let (rules, mut world, mut brains, id) = valley();
        let cycle = world.calendar().days_per_cycle();
        let span = u64::from(rules.needs.problems.kinds[0].gives_up_days(cycle));
        assert_eq!(span, u64::from(cycle) / 4, "a season");
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        let deed = fold_bark(&rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        mind.handwork.see(deed, 32);
        let _ = brains.news();
        // The problem comes back unmoved, again and again: it waits.
        for back in 1..=5 {
            stopped(&mut world, &rules, &mut brains, id);
            let aim = brains.minds[&id].trial.and_then(|t| t.problem);
            assert_eq!(aim.map(|a| a.returns), Some(back));
        }
        assert_eq!(night(&world, &mut brains, &rules, id, span - 1).len(), 0);
        assert!(brains.minds[&id].trial.is_some(), "not before its season");
        let news = night(&world, &mut brains, &rules, id, span);
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none());
        assert!(
            !mind.ways.hands.contains(deed),
            "given up, its ways as before"
        );
        assert!(mind.judged.is_some_and(|j| !j.kept && j.problem == Some(0)));
        assert_eq!(steps(&news), [ProblemStep::Abandoned]);
        // A trial in which nothing new was tried is not judged.
        let (rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        stopped(&mut world, &rules, &mut brains, id);
        let news = night(&world, &mut brains, &rules, id, span);
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none() && mind.judged.is_none());
        assert_eq!(steps(&news), [ProblemStep::Untried]);
    }

    #[test]
    fn a_problem_begins_a_new_trial_once_the_last_ended_whatever_the_season() {
        // O49, 4 December 2026: before, one trial a season at most.
        let (rules, mut world, mut brains, id) = valley();
        assert!(rules.needs.problems.kinds[0].tried);
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        assert!(brains.minds[&id].trial.is_some());
        let began = |news: &[News]| {
            steps(news)
                .iter()
                .filter(|s| matches!(s, ProblemStep::Began { .. }))
                .count()
        };
        assert_eq!(began(&brains.news()), 1);
        // Ended (here unjudged), within the problem's memory.
        let until = brains.minds[&id].trial.unwrap().problem.unwrap().until;
        let _ = night(&world, &mut brains, &rules, id, until);
        assert!(brains.minds[&id].trial.is_none());
        // The same season, the problem lived again: a new trial.
        stopped(&mut world, &rules, &mut brains, id);
        assert!(brains.minds[&id].trial.is_some());
        assert_eq!(began(&brains.news()), 1);
    }

    #[test]
    fn a_body_not_free_where_it_lives_its_problem_tries_at_a_later_free_moment() {
        let (rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 100);
        arms_full(&mut world, &rules, id);
        // Hungry where it lives it: not free, it waits on its list.
        hunger(&mut world, &rules, id, crate::brain::TEST_HUNGER + 5);
        flint_here(&mut world, id);
        stopped(&mut world, &rules, &mut brains, id);
        assert!(brains.minds[&id].trial.is_none());
        assert_eq!(brains.minds[&id].problems.len(), 1);
        assert_eq!(
            steps(&brains.news()),
            [ProblemStep::Lived, ProblemStep::Waited]
        );
        // Still hungry at nightfall: not a free moment.
        let mind = brains.minds.get_mut(&id).unwrap();
        let news = free_moment(
            &world,
            &rules,
            (&brains.memory, 0),
            (id, world.body(id).unwrap().pos(), 0, 0),
            mind,
        );
        assert_eq!(news.len(), 0);
        // Fed, at the nightfall's free moment, something new around: it
        // begins.
        hunger(&mut world, &rules, id, 0);
        let mind = brains.minds.get_mut(&id).unwrap();
        let news = free_moment(
            &world,
            &rules,
            (&brains.memory, 0),
            (id, world.body(id).unwrap().pos(), 0, 0),
            mind,
        );
        assert_eq!(
            steps(&news),
            [ProblemStep::Began {
                heard: false,
                later: true
            }]
        );
        assert!(brains.minds[&id].trial.is_some_and(|t| t.problem.is_some()));
        // An empty list costs nothing.
        let (rules, world, mut brains, id) = valley();
        willing(&mut brains, id, 100);
        let mind = brains.minds.get_mut(&id).unwrap();
        let news = free_moment(
            &world,
            &rules,
            (&brains.memory, 0),
            (id, world.body(id).unwrap().pos(), 0, 0),
            mind,
        );
        assert_eq!(news.len(), 0);
        assert!(brains.minds[&id].trial.is_none());
    }

    #[test]
    fn with_nothing_new_around_the_problem_goes_back_below_the_top() {
        let (mut rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 100);
        arms_full(&mut world, &rules, id);
        // What lies around is known to its hands: nothing new here.
        let here = world.body(id).unwrap().pos();
        let index = |id: &str| {
            u16::try_from(rules.materials.iter().position(|m| m.id == id).unwrap()).unwrap()
        };
        let near: Vec<u16> = world
            .things_near(here, 4, |_| true)
            .iter()
            .map(|t| index(t.2))
            .collect();
        assert!(!near.contains(&index("birch_bark")));
        for on in near {
            brains.minds.get_mut(&id).unwrap().ways.hands.add(Deed {
                gesture: Gesture::PickUp,
                on,
                with: NOTHING,
            });
        }
        stopped(&mut world, &rules, &mut brains, id);
        assert!(brains.minds[&id].trial.is_none(), "not spent untried");
        assert_eq!(
            steps(&brains.news()),
            [ProblemStep::Lived, ProblemStep::Waited]
        );
        // A second kind on the list, under the first: with nothing new,
        // the top goes back below it.
        let second = rules.needs.problems.kinds[0].clone();
        rules.needs.problems.kinds.push(second);
        let mind = brains.minds.get_mut(&id).unwrap();
        push(&world, &rules, mind, 1, (here, 0));
        push(&world, &rules, mind, 0, (here, 0));
        let kinds = |mind: &Mind| mind.problems.iter().map(|p| p.kind).collect::<Vec<_>>();
        assert_eq!(kinds(mind), [0, 1]);
        let news = free_moment(&world, &rules, (&brains.memory, 0), (id, here, 0, 0), mind);
        assert_eq!(news.len(), 0);
        assert_eq!(kinds(mind), [1, 0]);
        // Bark laid here: the same place the same day it does not look
        // again; another day, at a free moment, it begins.
        world.spawn_item("birch_bark", 200, here);
        let mind = brains.minds.get_mut(&id).unwrap();
        let news = free_moment(&world, &rules, (&brains.memory, 0), (id, here, 0, 0), mind);
        assert_eq!(news.len(), 0);
        let news = free_moment(&world, &rules, (&brains.memory, 0), (id, here, 1, 0), mind);
        assert!(matches!(
            steps(&news)[..],
            [ProblemStep::Began { later: true, .. }]
        ));
    }

    #[test]
    fn the_things_to_think_about_are_a_short_list_the_last_lived_on_top() {
        let (mut rules, world, mut brains, id) = valley();
        rules.needs.problems.mind_slots = 2;
        for _ in 0..2 {
            let kind = rules.needs.problems.kinds[0].clone();
            rules.needs.problems.kinds.push(kind);
        }
        let here = world.body(id).unwrap().pos();
        let mind = brains.minds.get_mut(&id).unwrap();
        let list = |mind: &Mind| {
            mind.problems
                .iter()
                .map(|p| (p.kind, p.count))
                .collect::<Vec<_>>()
        };
        push(&world, &rules, mind, 0, (here, 0));
        push(&world, &rules, mind, 1, (here, 0));
        assert_eq!(list(mind), [(1, 1), (0, 1)]);
        push(&world, &rules, mind, 0, (here, 1));
        assert_eq!(list(mind), [(0, 2), (1, 1)], "moved up, no double");
        push(&world, &rules, mind, 2, (here, 1));
        assert_eq!(list(mind), [(2, 1), (0, 2)], "the oldest dropped off");
        // Faded entries go when the list is touched.
        let cycle = world.calendar().days_per_cycle();
        let keep = u64::from(rules.needs.problems.fade_days(cycle));
        push(&world, &rules, mind, 2, (here, keep + 1));
        assert_eq!(list(mind), [(2, 1)], "its own faded entry starts anew");
    }

    #[test]
    fn a_listener_living_the_problem_tries_the_deed_told_with_it_first() {
        let (rules, mut world, mut brains, id) = valley();
        let deed = fold_bark(&rules);
        let mut theirs = Ways::at(Pos::new(5, 5));
        theirs.hands = Deeds::default();
        theirs.hands.add(deed);
        let (record, _) = brains.memory.intern(Record::Trial {
            body: BodyId(99),
            day: 0,
            way: Way::Hands,
            after: theirs,
            up: true,
            kept: true,
            will: 50,
            before: Lately::default(),
            during: Lately::default(),
            problem: Some(0),
        });
        willing(&mut brains, id, 0);
        brains.minds.get_mut(&id).unwrap().heard_ways.push(Access {
            record,
            by: BodyId(99),
            day: 0,
        });
        flint_here(&mut world, id);
        // Without the problem, no reason to try it.
        assert_eq!(
            handwork::heard_deeds(&brains.memory, &brains.minds[&id]).len(),
            0
        );
        // Living it, the deed is heard as any deed told.
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        let heard = handwork::heard_deeds(&brains.memory, &brains.minds[&id]);
        assert_eq!(heard, [(deed, 1)]);
        // Willing, it tries it first, there and then.
        willing(&mut brains, id, 100);
        stopped(&mut world, &rules, &mut brains, id);
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_some_and(|t| t.problem.is_some()));
        assert!(mind.handwork.aim.contains(deed), "the deed told, first");
        assert!(steps(&brains.news()).contains(&ProblemStep::Began {
            heard: true,
            later: false
        }));
    }

    #[test]
    fn a_laying_told_with_the_cold_is_tried_first_by_a_listener_who_wakes_cold() {
        // The tale at the fire (D50, D55) carries a kept laying as any
        // kept deed: "cold, lay a branch on embers, it worked". Only a
        // listener carrying the cold has a reason to try it.
        let (rules, mut world, mut brains, id) = valley();
        let cold = rules.needs.problems.kind_of("cold").unwrap();
        let branch = u16::try_from(
            rules
                .materials
                .iter()
                .position(|m| m.id == "branch")
                .unwrap(),
        )
        .unwrap();
        let deed = Deed {
            gesture: Gesture::LayOn,
            on: branch | handwork::EMBERS,
            with: branch,
        };
        let mut theirs = Ways::at(Pos::new(5, 5));
        theirs.hands = Deeds::default();
        theirs.hands.add(deed);
        let (record, _) = brains.memory.intern(Record::Trial {
            body: BodyId(99),
            day: 0,
            way: Way::Hands,
            after: theirs,
            up: true,
            kept: true,
            will: 50,
            before: Lately::default(),
            during: Lately::default(),
            problem: Some(cold),
        });
        willing(&mut brains, id, 100);
        brains.minds.get_mut(&id).unwrap().heard_ways.push(Access {
            record,
            by: BodyId(99),
            day: 0,
        });
        flint_here(&mut world, id);
        let b = world.bodies.iter_mut().find(|b| b.id == id).unwrap();
        b.condition.cold = crate::Gauge::at(80);
        brains.wake_cold(&world, &rules);
        let mind = &brains.minds[&id];
        assert!(
            mind.trial
                .is_some_and(|t| t.problem.is_some_and(|a| a.kind == cold))
        );
        assert!(mind.handwork.aim.contains(deed), "the deed told, first");
        assert!(steps(&brains.news()).contains(&ProblemStep::Began {
            heard: true,
            later: false
        }));
    }

    #[test]
    fn a_trial_from_a_problem_never_back_lapses_unjudged_when_its_time_is_out() {
        let (rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        let until = brains.minds[&id].trial.unwrap().problem.unwrap().until;
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        mind.handwork.see(fold_bark(&rules), 32);
        let news = night(&world, &mut brains, &rules, id, until);
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none() && mind.judged.is_none());
        assert!(mind.ways.hands.is_empty(), "its ways as before");
        assert_eq!(steps(&news), [ProblemStep::Lapsed]);
    }

    #[test]
    fn a_trial_from_a_problem_whose_chain_served_is_kept_at_whichever_ending() {
        // One verdict (28 November 2026): a trial of the hands is kept
        // if and only if a chain of it served its lived problem. Before,
        // a trial whose time ran out was given up or lapsed even when
        // its hollow had carried food beyond its arms, its will lowered,
        // the tale told a failure, and the chain kept all the same as no
        // trial of its own.
        let put = put_berries(&rules_of());
        for returns in [0, 3] {
            let (mut rules, mut world, mut brains, id) = valley();
            // The written way, kept as the control run (D57, amended 29 November 2026).
            rules.needs.problems.judge_on_outcome = false;
            willing(&mut brains, id, 100);
            flint_here(&mut world, id);
            arms_full(&mut world, &rules, id);
            stopped(&mut world, &rules, &mut brains, id);
            for _ in 0..returns {
                stopped(&mut world, &rules, &mut brains, id);
            }
            let until = brains.minds[&id].trial.unwrap().problem.unwrap().until;
            let mind = brains.minds.get_mut(&id).unwrap();
            mind.handwork.gestured = true;
            let hollow = mind.handwork.threaded([put], 900);
            mind.handwork.served.push(put.with);
            mind.handwork.eased_by(hollow, put.on, None);
            let mut taught = mind.clone();
            taught.learn_will(&rules, true);
            let _ = brains.news();
            let news = night(&world, &mut brains, &rules, id, until);
            let mind = &brains.minds[&id];
            assert!(mind.trial.is_none());
            assert!(mind.ways.hands.contains(put), "returns {returns}");
            assert_eq!(mind.handwork.kept, [put], "its own");
            assert!(mind.judged.is_some_and(|j| j.kept && j.problem == Some(0)));
            assert_eq!(
                (mind.will, mind.will_rest, mind.will_failures),
                (taught.will, taught.will_rest, taught.will_failures),
                "a success learnt"
            );
            assert_eq!(steps(&news), [ProblemStep::Kept], "returns {returns}");
            assert!(
                news.iter()
                    .any(|n| matches!(n, News::Tried { kept: true, .. }))
            );
        }
    }

    fn rules_of() -> Content {
        valley().0
    }

    fn thirst_kind(rules: &Content) -> u8 {
        rules.needs.problems.kind_of("thirst").unwrap()
    }

    fn put_water(rules: &Content) -> Deed {
        Deed {
            on: u16::try_from(
                rules
                    .materials
                    .iter()
                    .position(|m| m.id == "water")
                    .unwrap(),
            )
            .unwrap(),
            ..put_berries(rules)
        }
    }

    /// Thirst called it `tiles` from where it stands and it drank there:
    /// at a bank, or from `hollow`.
    fn drank(
        world: &World,
        rules: &Content,
        brains: &mut Brains,
        id: BodyId,
        tiles: i32,
        hollow: Option<crate::ItemId>,
    ) {
        let at = world.body(id).unwrap().pos();
        brains.minds.get_mut(&id).unwrap().drinks.called_at = Some(Pos::new(at.x + tiles, at.y));
        let mut events = vec![Event::BodyDrank { body: id, at }];
        events.extend(hollow.map(|hollow| Event::DrankFrom {
            body: id,
            hollow,
            at,
            ml: 500,
            carried: true,
            stale: false,
        }));
        brains.live_problems(&events, world, rules);
    }

    #[test]
    fn thirst_that_cost_a_walk_is_lived_as_a_problem_and_a_drink_where_it_stood_is_not() {
        let (mut rules, world, mut brains, id) = valley();
        let kind = thirst_kind(&rules);
        let line = i32::try_from(rules.needs.problems.walk_tiles).unwrap();
        willing(&mut brains, id, 0);
        // It drank where thirst called it, or a few steps from there.
        drank(&world, &rules, &mut brains, id, 0, None);
        drank(&world, &rules, &mut brains, id, line - 1, None);
        assert!(!brains.minds[&id].carries(kind));
        // A drink nothing called (no thirst remembered): nothing.
        let at = world.body(id).unwrap().pos();
        brains.live_problems(&[Event::BodyDrank { body: id, at }], &world, &rules);
        assert!(!brains.minds[&id].carries(kind));
        // Thirst pulled it off and it walked to the bank: lived there.
        drank(&world, &rules, &mut brains, id, line, None);
        let mind = &brains.minds[&id];
        assert_eq!(mind.problems.len(), 1);
        assert_eq!((mind.problems[0].kind, mind.problems[0].at), (kind, at));
        assert_eq!(mind.drinks.called_at, None, "its drink ends the call");
        assert_eq!(steps(&brains.news()), [ProblemStep::Lived]);
        // Without the kind, nothing is remembered of it.
        rules.needs.problems.kinds.retain(|k| k.refusal != "thirst");
        let (_, world, mut brains, id) = valley();
        drank(&world, &rules, &mut brains, id, line, None);
        assert_eq!(brains.minds[&id].problems, []);
    }

    #[test]
    fn where_thirst_first_called_is_remembered_until_it_drinks_or_walks_for_something_else() {
        let (_, _, mut brains, id) = valley();
        let mind = brains.minds.get_mut(&id).unwrap();
        let (a, b) = (Pos::new(3, 3), Pos::new(30, 3));
        let walk = |why| super::super::Decision {
            intention: Intention::move_to(id, b),
            why,
        };
        need_called(mind, a, &walk(super::super::Why::Thirst));
        need_called(mind, b, &walk(super::super::Why::Thirst));
        assert_eq!(mind.drinks.called_at, Some(a), "the first place");
        need_called(mind, b, &walk(super::super::Why::Hunger));
        assert_eq!(mind.drinks.called_at, None, "a walk for something else");
    }

    #[test]
    fn a_trial_from_thirst_is_kept_when_it_next_drinks_where_it_stands_of_water_it_put_in() {
        let (mut rules, mut world, mut brains, id) = valley();
        // The written way, kept as the control run (D57, amended 29 November 2026).
        rules.needs.problems.judge_on_outcome = false;
        let kind = thirst_kind(&rules);
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        drank(&world, &rules, &mut brains, id, 40, None);
        assert_eq!(
            steps(&brains.news()),
            [
                ProblemStep::Lived,
                ProblemStep::Began {
                    heard: false,
                    later: false
                }
            ]
        );
        let (fold, fill) = (fold_bark(&rules), put_water(&rules));
        let other = set_hollow(&mut world, &rules, id);
        let hollow = set_hollow(&mut world, &rules, id);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        for seen in [fold, fill] {
            mind.handwork.see(seen, 32);
        }
        mind.handwork.made(fold, [Some(hollow), None], hollow);
        mind.handwork.made(fill, [None, Some(hollow)], hollow);
        // Thirst again, and a walk again: the limit has not moved.
        drank(&world, &rules, &mut brains, id, 40, None);
        let returns = |brains: &Brains| {
            brains.minds[&id]
                .trial
                .and_then(|t| t.problem)
                .map(|a| a.returns)
        };
        assert_eq!(returns(&brains), Some(1));
        // Water another put in a hollow, drunk where it stands: its
        // trial judges nothing of it.
        drank(&world, &rules, &mut brains, id, 0, Some(other));
        assert_eq!(returns(&brains), Some(1));
        let _ = brains.news();
        // The water its own hands put in, drunk where it stands: kept,
        // with the fold that gave the hollow.
        drank(&world, &rules, &mut brains, id, 0, Some(hollow));
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none());
        assert!(mind.ways.hands.contains(fill) && mind.ways.hands.contains(fold));
        assert_eq!(mind.handwork.kept, [fill, fold]);
        assert!(
            mind.judged
                .is_some_and(|j| j.kept && j.problem == Some(kind))
        );
        assert_eq!(steps(&brains.news()), [ProblemStep::Kept]);
    }

    #[test]
    fn a_trial_from_thirst_is_given_up_when_it_walked_again_and_nothing_served() {
        let (rules, mut world, mut brains, id) = valley();
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        drank(&world, &rules, &mut brains, id, 40, None);
        let fill = put_water(&rules);
        let hollow = set_hollow(&mut world, &rules, id);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        mind.handwork.see(fill, 32);
        mind.handwork.made(fill, [None, Some(hollow)], hollow);
        // The hollow held its food beyond its arms (the full arms eased
        // through it, food lying in it): that is not what this trial is
        // judged on.
        mind.handwork.eased_by(hollow, fill.with, None);
        drank(&world, &rules, &mut brains, id, 40, None);
        let until = brains.minds[&id].trial.unwrap().problem.unwrap().until;
        let _ = brains.news();
        let news = night(&world, &mut brains, &rules, id, until);
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none());
        assert!(!mind.ways.hands.contains(fill) && mind.handwork.saw(fill));
        assert_eq!(steps(&news), [ProblemStep::Abandoned]);
    }

    /// The deed "pick up a pebble".
    fn pebble(rules: &Content) -> Deed {
        Deed {
            gesture: Gesture::PickUp,
            on: u16::try_from(
                rules
                    .materials
                    .iter()
                    .position(|m| m.id == "pebble")
                    .unwrap(),
            )
            .unwrap(),
            with: NOTHING,
        }
    }

    /// What its hands just kept: each deed, and whether it is counted a
    /// superstition.
    fn kept_now(brains: &Brains, id: BodyId) -> Vec<(Deed, bool)> {
        brains.minds[&id]
            .handwork
            .kept_news
            .iter()
            .map(|k| (k.deed, k.superstition))
            .collect()
    }

    /// The one drinking place `id` knows: where it stands, shifted by
    /// `tiles` to the south.
    fn knows_water(world: &World, brains: &mut Brains, id: BodyId, tiles: i32) {
        let at = world.body(id).unwrap().pos();
        let stand = Pos::new(at.x, at.y + tiles);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.water.clear();
        mind.water.insert(
            stand.chunk(),
            super::super::DrinkingPlace {
                stand,
                water: stand,
            },
        );
    }

    #[test]
    fn on_the_outcome_thirst_come_far_from_water_and_drunk_where_it_stood_keeps_what_was_new() {
        // The judge names no gesture (D57, amended 29 November 2026): the
        // occasion of thirst is thirst come as far from every drinking
        // place it knows as a walk. Come at the bank, it judges nothing;
        // come far and drunk where it stood (from a hollow), what it did
        // that was new is kept, a pebble taken up included, though no
        // water was ever put in anything.
        let (mut rules, mut world, mut brains, id) = valley();
        rules.needs.problems.judge_on_outcome = true;
        let kind = thirst_kind(&rules);
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        let hollow = set_hollow(&mut world, &rules, id);
        // It knows the bank where it stands: thirst called it 40 tiles
        // off, and it walked here.
        knows_water(&world, &mut brains, id, 0);
        drank(&world, &rules, &mut brains, id, 40, None);
        assert!(brains.minds[&id].trial.is_some());
        let stone = pebble(&rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        mind.handwork.made(stone, [None, None], crate::ItemId(900));
        let _ = brains.news();
        // Thirst come at the bank, drunk there: no occasion, nothing
        // judged, the trial goes on.
        drank(&world, &rules, &mut brains, id, 0, None);
        drank(&world, &rules, &mut brains, id, 0, Some(hollow));
        let aim = brains.minds[&id].trial.and_then(|t| t.problem).unwrap();
        assert_eq!(aim.returns, 0);
        assert_eq!(steps(&brains.news()), []);
        // Thirst come far, and a walk again: a return.
        drank(&world, &rules, &mut brains, id, 40, None);
        let aim = brains.minds[&id].trial.and_then(|t| t.problem).unwrap();
        assert_eq!(aim.returns, 1);
        let _ = brains.news();
        // Thirst come far from the water it knows, drunk where it stood
        // from its hollow: the problem was not there.
        knows_water(&world, &mut brains, id, 40);
        drank(&world, &rules, &mut brains, id, 0, Some(hollow));
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none());
        assert!(mind.ways.hands.contains(stone), "kept, whatever it is");
        assert_eq!(kept_now(&brains, id), [(stone, true)], "a superstition");
        assert!(
            mind.judged
                .is_some_and(|j| j.kept && j.problem == Some(kind))
        );
        assert_eq!(steps(&brains.news()), [ProblemStep::Kept]);
    }

    #[test]
    fn on_the_outcome_an_absence_before_anything_new_judges_nothing() {
        let (mut rules, mut world, mut brains, id) = valley();
        rules.needs.problems.judge_on_outcome = true;
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        let hollow = set_hollow(&mut world, &rules, id);
        drank(&world, &rules, &mut brains, id, 40, None);
        let _ = brains.news();
        // Far from any water it knows (none), drunk where it stood: the
        // trial did nothing new yet, so nothing is judged.
        drank(&world, &rules, &mut brains, id, 0, Some(hollow));
        assert!(brains.minds[&id].trial.is_some());
        assert_eq!(steps(&brains.news()), []);
    }

    #[test]
    fn on_the_outcome_the_full_arms_keep_the_chain_and_the_rest_carried_beyond_the_arms() {
        let (mut rules, mut world, mut brains, id) = valley();
        rules.needs.problems.judge_on_outcome = true;
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        arms_full(&mut world, &rules, id);
        stopped(&mut world, &rules, &mut brains, id);
        assert!(brains.minds[&id].trial.is_some());
        let (fold, put, stone) = (fold_bark(&rules), put_berries(&rules), pebble(&rules));
        let hollow = set_hollow(&mut world, &rules, id);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        mind.handwork.made(stone, [None, None], crate::ItemId(900));
        mind.handwork.made(fold, [Some(hollow), None], hollow);
        mind.handwork.made(put, [None, Some(hollow)], hollow);
        let _ = brains.news();
        // Its arms alone full again: a return.
        stopped(&mut world, &rules, &mut brains, id);
        let aim = brains.minds[&id].trial.and_then(|t| t.problem).unwrap();
        assert_eq!(aim.returns, 1);
        // Carrying more than its arms: kept, the three.
        stow(&mut world, &rules, id, hollow);
        take(&mut world, &rules, id, "berries", 1000);
        stopped(&mut world, &rules, &mut brains, id);
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none());
        for deed in [stone, fold, put] {
            assert!(mind.ways.hands.contains(deed), "{deed:?}");
        }
        let mut kept = kept_now(&brains, id);
        kept.sort_unstable();
        let mut want = vec![(stone, true), (fold, false), (put, false)];
        want.sort_unstable();
        assert_eq!(kept, want, "the written way's answer and its chain");
    }

    #[test]
    fn on_the_outcome_a_problem_back_and_never_absent_is_given_up() {
        let (mut rules, mut world, mut brains, id) = valley();
        rules.needs.problems.judge_on_outcome = true;
        willing(&mut brains, id, 100);
        flint_here(&mut world, id);
        drank(&world, &rules, &mut brains, id, 40, None);
        let fill = put_water(&rules);
        let hollow = set_hollow(&mut world, &rules, id);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.handwork.gestured = true;
        mind.handwork.made(fill, [None, Some(hollow)], hollow);
        // Even its own water drunk does not judge it: only thirst come
        // again does. Walked again, then its time out: given up.
        drank(&world, &rules, &mut brains, id, 40, None);
        let until = brains.minds[&id].trial.unwrap().problem.unwrap().until;
        let _ = brains.news();
        let news = night(&world, &mut brains, &rules, id, until);
        let mind = &brains.minds[&id];
        assert!(mind.trial.is_none() && !mind.ways.hands.contains(fill));
        assert_eq!(steps(&news), [ProblemStep::Abandoned]);
    }
}
