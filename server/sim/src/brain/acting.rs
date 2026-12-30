//! Learning causes, its second step: act (D59, amended 27 November 2026;
//! the project lead's answers of that day).
//!
//! **A sign and a strength.** Every belief carries a sign: a fear pushes
//! away from what it accuses, a reward pulls toward it. Illness gives
//! fears; nothing gives a reward yet, its sign is ready. Its **strength**
//! comes from what was lived, its gravest episode: a kin's death of it
//! (`strength_kin_death`) above one's own illness (`strength_own`) above a
//! sick body seen at the fire (`strength_seen`). A belief heard carries
//! the word's share of its teller's (its credit in the teller weighed by
//! its reserve, lot 3b). It stays whole for the belief's whole
//! seasons from its last renewal, then counts half.
//!
//! **The lever** is given by the kind of its suspects (`levers`): a place
//! means leaving. Only leaving is built; the others (prepare, keep apart,
//! avoid, drink elsewhere, do otherwise) are recorded where they would
//! apply ([`super::LearnStep::Would`]).
//!
//! **Leaving** (amended by lot D1 of the moves, 11 December 2026). Every
//! holder of a belief of a place, its own, heard or of the tradition,
//! weighs strength × `fear_tenths` / 10 per mille of a day of need, once,
//! on any move it weighs ([`super::place`]): for leaving a place it fears
//! as it is now, against going to a place it fears (a reward the other
//! way, `reward_tenths`), around the place accused as well, less and less
//! with the distance at its own reach. When that fear weighs the most in
//! the hand it raises, its move is the belief's trial ([`moves_by_belief`]).
//! Before, a mark that agreed with a belief made its holder mean to leave
//! by its will, and it called a move of its own at its next free
//! nightfall, to the best place not feared, up to `worse_permille` worse
//! for food. A place feared and told down the generations keeps its
//! weight on who never lived it: nothing blocks a taboo.
//!
//! **The judge** is the problem as the body perceives it: its own ills,
//! its kin's, the sick seen at its fire, each episode once, never the
//! sim's count. A move away begins a trial of a season, from its belief's
//! fear or by chance (a move for another reason while carrying the
//! problem). Judged at its end: with `judge_nights` nights away at least
//! and ills before, kept when those perceived are at most `keep_percent`
//! of those of the season before (its belief renewed and told as a
//! lesson; by chance, a belief of the place left), else abandoned (its
//! belief countered).
//!
//! Played only when the content's `learning` section holds `acting`;
//! absent, nothing here weighs or moves anything.

use std::collections::BTreeMap;

use super::learning::{
    Ctx, GRAVE_DEATH, GRAVE_OWN, GRAVE_SEEN, Held, carries_fresh, hold_own, perceive,
    suspects_before,
};
use super::place::{Fears, falls};
use super::{Brains, LearnStep, Mind, News, TrialEnd, place_centre, place_of, place_side, today};
use crate::content::{Acting, Content, LEVERS, Learning};
use crate::memory::{Clue, PlaceKey, Record, RecordId, Sign, Store, Suspect};
use crate::{BodyId, Pos, World};

/// What a body's acting keeps (D59, amended 27 November 2026).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Doing {
    /// Its move from a belief (lot D1 of the moves: the fear of the belief
    /// weighed the most in the hand it raised): the belief, its problem,
    /// the place left and the new home.
    call: Option<(RecordId, u8, PlaceKey, Pos)>,
    /// The place of its home at the last dawn, and its camp then (the
    /// place and its nights in a row).
    home: Option<(PlaceKey, Option<(PlaceKey, u32)>)>,
    /// Its trial against a problem under way.
    trial: Option<Trying>,
    /// The ill episodes it perceived (its own, its kin's, the sick at its
    /// fire): the problem, the day, the episode; each once.
    perceived: Vec<(u8, u32, RecordId)>,
}

/// A trial against a problem (D59, amended 27 November 2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Trying {
    /// The problem.
    kind: u8,
    /// Its first day, and the day it is judged.
    began: u32,
    until: u32,
    /// The place left.
    from: PlaceKey,
    /// The ills perceived the season before.
    before: u32,
    /// The belief it tries; `None` by chance.
    record: Option<RecordId>,
    /// The dawns it woke away from the place left.
    away: u32,
}

/// The section, when acting is played.
fn acting(rules: &Content) -> Option<(&Learning, &Acting)> {
    let learning = rules.needs.learning.as_ref()?;
    Some((learning, learning.acting.as_ref()?))
}

/// A belief's strength from an episode of `grave` gravity, in points; 0
/// without acting.
pub(super) fn strength_of(learning: &Learning, grave: u8) -> u8 {
    let Some(a) = &learning.acting else {
        return 0;
    };
    let points = match grave {
        GRAVE_DEATH => a.strength_kin_death,
        GRAVE_OWN => a.strength_own,
        GRAVE_SEEN => a.strength_seen,
        _ => 0,
    };
    u8::try_from(points.min(100)).unwrap_or(100)
}

/// The strength a belief told with `strength` carries to its listener
/// at the word's `share`, per mille of its own (the word's law, lot 3b,
/// [`crate::memory::word_share`]; before, half for all, whoever told it).
pub(super) fn heard_strength(strength: u8, share: u32) -> u8 {
    u8::try_from(u32::from(strength) * share.min(1000) / 1000).unwrap_or(100)
}

/// `mind` perceived the ill episode `record` of `kind` on `day`: kept
/// once, for its judge (the last two seasons).
pub(super) fn perceived(
    learning: &Learning,
    mind: &mut Mind,
    (kind, day, record): (u8, u64, RecordId),
) {
    if learning.acting.is_none() {
        return;
    }
    let log = &mut mind.learner.act.perceived;
    if log.iter().any(|&(_, _, r)| r == record) {
        return;
    }
    log.push((kind, u32::try_from(day).unwrap_or(u32::MAX), record));
}

/// The ills of `kind` `doing` perceived in `[from, to)`.
fn ills(doing: &Doing, kind: u8, (from, to): (u32, u32)) -> u32 {
    let n = doing
        .perceived
        .iter()
        .filter(|&&(k, d, _)| k == kind && d >= from && d < to)
        .count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The levers of a belief's suspects, each once, by index in [`LEVERS`].
fn levers_of(acting: &Acting, suspects: &[Suspect]) -> Vec<u8> {
    let mut levers: Vec<u8> = suspects
        .iter()
        .filter_map(|s| acting.lever_of(s.kind))
        .collect();
    levers.sort_unstable();
    levers.dedup();
    levers
}

/// The index of the lever "leave".
fn leave() -> u8 {
    LEVERS
        .iter()
        .position(|&l| l == "leave")
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(u8::MAX)
}

/// The index of the lever "set off early" (1 December 2026).
pub(super) fn set_off_early() -> u8 {
    LEVERS
        .iter()
        .position(|&l| l == "set_off_early")
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(u8::MAX)
}

/// Whether a belief accusing `suspects` is one of a place.
fn of_place(acting: &Acting, suspects: &[Suspect]) -> bool {
    levers_of(acting, suspects).contains(&leave())
}

/// `id` lived a mark of `kind` whose episode perceived `clues` (D59,
/// amended 27 November 2026): when the belief it holds of the problem
/// accuses only what was there, its lever. Of a place, it weighs in every
/// move weighed (lot D1 of the moves); the others are recorded where they
/// would apply.
pub(super) fn after_mark(
    ctx: &Ctx,
    (id, mind): (BodyId, &mut Mind),
    (kind, clues): (u8, &[Clue]),
    memory: &Store,
    news: &mut Vec<News>,
) {
    let Some(acting) = &ctx.learning.acting else {
        return;
    };
    let Some(held) = mind.learner.beliefs.iter().find(|h| h.kind == kind) else {
        return;
    };
    let Some(Record::Belief { suspects, .. }) = memory.get(held.access.record) else {
        return;
    };
    if !suspects.iter().all(|s| clues.contains(&s.clue)) {
        return;
    }
    let will = mind.will;
    let step = |step: LearnStep| News::Learning {
        body: id,
        will,
        step,
        at: ctx.now,
    };
    for lever in levers_of(acting, suspects) {
        // Setting off early acts at the walk home, not at a mark (1
        // December 2026).
        if lever == set_off_early() {
            continue;
        }
        // Leaving weighs in every move its holder weighs (lot D1 of the
        // moves, 11 December 2026: before, its will drew a call of its own
        // here, to the best place not feared, up to `worse_permille`
        // worse for food).
        if lever != leave() {
            news.push(step(LearnStep::Would { lever }));
        }
    }
}

/// The clues of `mind`'s own latest episode at the camp `there`: what it
/// remembers of the place (amended 30 November 2026). Empty with none.
fn remembered_at(memory: &Store, mind: &Mind, there: PlaceKey) -> Vec<Clue> {
    mind.learner
        .queues
        .iter()
        .flat_map(|q| q.episodes.iter())
        .filter(|(_, grave)| *grave == GRAVE_OWN)
        .filter_map(|(access, _)| match memory.get(access.record) {
            Some(record @ Record::Episode { day, clues, .. })
                if clues.contains(&Clue::Camp(there)) =>
            {
                Some((*day, record.key(), clues))
            }
            _ => None,
        })
        // The latest, at a tie by what it says, not by its number (7
        // December 2026).
        .max_by_key(|(day, key, _)| (*day, key.clone()))
        .map(|(.., clues)| clues.clone())
        .unwrap_or_default()
}

/// What `mind`'s beliefs of a place weigh here and at `to` (D59, amended
/// by lot D1 of the moves, 11 December 2026), in per mille of a day of
/// need, a fear positive and a reward negative: each belief its strength
/// times its sign's factor, here as it perceives now, at `to` as it
/// remembers it; with the belief that weighs the most for going. The camp
/// a belief accuses is feared around it too, less and less with the
/// distance at its own reach (Shepard 1987: before, the square of 16 m
/// alone, and 23 people fled an illness 19 m, seed 733); its other
/// circumstances of a place (the camp's age, the crowd at its fire) are
/// those of its own latest episode at `to`, lived there, never told (no
/// telepathy: "j'y ai dormi, le camp y était vieux"), and with none there,
/// those of the camp the belief accuses, generalised around it (a belief
/// naming no camp, nothing remembered there: nothing feared). Its circumstances
/// not of a place (the season, what it ate) go with it: as it perceives
/// them now. Nothing without acting.
pub(super) fn fears(world: &World, rules: &Content, memory: &Store, mind: &Mind, to: Pos) -> Fears {
    let mut fears = Fears::default();
    let Some((learning, acting)) = acting(rules) else {
        return fears;
    };
    if mind.learner.beliefs.is_empty() {
        return fears;
    }
    let day = today(world);
    let day32 = u32::try_from(day).unwrap_or(u32::MAX);
    let cycle = world.calendar().days_per_cycle();
    let side = place_side(rules);
    let reach = mind.reach_tiles(rules);
    // A camp is a place: its fear is whole anywhere in it, and falls with
    // the distance between places, centre to centre.
    let falls_from = |p: Pos, key: PlaceKey| {
        let centre = place_centre(place_of(p, side), side);
        let d =
            u64::try_from(super::far(centre, place_centre(key, side)).isqrt()).unwrap_or(u64::MAX);
        i64::try_from(falls(d, reach)).unwrap_or(0)
    };
    let mut now: Option<Vec<Clue>> = None;
    let mut remembered: Option<Vec<Clue>> = None;
    let mut most = 0_i64;
    for held in &mind.learner.beliefs {
        let Some(Record::Belief { sign, suspects, .. }) = memory.get(held.access.record) else {
            continue;
        };
        if !of_place(acting, suspects) {
            continue;
        }
        let tenths = match sign {
            Sign::Fear => acting.fear_tenths,
            Sign::Reward => acting.reward_tenths,
        };
        let w = i64::from(held.strength_on(learning, day32, cycle)) * i64::from(tenths) / 10;
        let w = match sign {
            Sign::Fear => w,
            Sign::Reward => -w,
        };
        let clues = now.get_or_insert_with(|| perceive(world, rules, learning, mind, day));
        let at = remembered.get_or_insert_with(|| remembered_at(memory, mind, place_of(to, side)));
        // Each suspect's share, per mille: a camp by the distance, any
        // other circumstance held or not.
        let named = suspects.iter().any(|s| matches!(s.clue, Clue::Camp(_)));
        let (mut here, mut there) = (1000_i64, 1000_i64);
        for s in suspects {
            let (h, t) = match s.clue {
                Clue::Camp(key) => (falls_from(mind.home_at_dusk, key), falls_from(to, key)),
                clue if acting.lever_of(s.kind) == Some(leave()) => (
                    if clues.contains(&clue) { 1000 } else { 0 },
                    if (at.is_empty() && named) || at.contains(&clue) {
                        1000
                    } else {
                        0
                    },
                ),
                clue => {
                    let held = if clues.contains(&clue) { 1000 } else { 0 };
                    (held, held)
                }
            };
            here = here * h / 1000;
            there = there * t / 1000;
        }
        let (here, there) = (w * here / 1000, w * there / 1000);
        fears.here += here;
        fears.there += there;
        if here - there > most {
            most = here - there;
            fears.top = Some((held.access.record, held.kind));
        }
    }
    fears
}

/// `mind` goes from `from` to `to` with a belief's fear weighing the most
/// in its hand (lot D1 of the moves; audit B: before, a call of its own
/// drawn by its will): its move is the belief's trial, begun at the next
/// dawn ([`Brains::act_at_dawn`]). The step.
pub(super) fn moves_by_belief(
    mind: &mut Mind,
    (record, kind): (RecordId, u8),
    (from, to): (PlaceKey, Pos),
) -> LearnStep {
    mind.learner.act.call = Some((record, kind, from, to));
    LearnStep::Called { record }
}

impl Brains {
    /// A kin of `dead` died of `kind` (D59, amended 27 November 2026):
    /// who holds its episode holds it at its gravest, its belief of the
    /// problem strengthened when the episode agrees with it. No telepathy
    /// (amended 29 November 2026): a kin grieves when it learns the death,
    /// by seeing the body lying, by finding it, or by being told it at
    /// the fire ([`Brains::mourn_known`]); until then it is only noted.
    pub(super) fn mourn(
        &mut self,
        world: &World,
        (rules, learning): (&Content, &Learning),
        dead: BodyId,
        kind: u8,
    ) {
        if learning.acting.is_none() {
            return;
        }
        // Its kin read on the body as it was when it died (amended 30
        // November 2026): the world has already taken it when its death
        // is learnt, and its parents and its spouse went unmourned. The
        // body gone, by what the head holds alone: its refuge (lot 9,
        // step 4, 30 December 2026: before, the world's spouse) or its
        // parent.
        let dead_body = world.body(dead).or_else(|| world.fallen(dead));
        for (&id, mind) in &self.minds {
            if id == dead {
                continue;
            }
            let kin = match dead_body {
                Some(b) => {
                    super::learning::kin_times(world, (rules, learning), b, (id, mind, None)) > 0
                }
                None => {
                    world
                        .body(id)
                        .is_some_and(|me| mind.refuge_is(world, rules, me, dead))
                        || mind.knows_kin(dead, super::circle::Kinship::Parent)
                }
            };
            if kin && holds_episode_of(mind, dead, kind) {
                self.unmourned.push((id, dead, kind));
            }
        }
    }

    /// Each kin who has not learnt a death yet (D59, amended 29 November
    /// 2026: no telepathy) learns it now if it sees the body lying within
    /// its sight, awake, or if it found it or was told it at the fire
    /// ([`Brains::told_dead`]); then it grieves. One who no longer holds an
    /// episode of the dead has nothing left to grieve.
    pub(super) fn mourn_known(&mut self, world: &World, rules: &Content) {
        let told_dead = std::mem::take(&mut self.told_dead);
        if self.unmourned.is_empty() {
            return;
        }
        let Some(learning) = rules.needs.learning.as_ref() else {
            self.unmourned.clear();
            return;
        };
        let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
        let cycle = world.calendar().days_per_cycle();
        let now = world.tick().0;
        let lived = strength_of(learning, GRAVE_DEATH);
        let pending = std::mem::take(&mut self.unmourned);
        for (id, dead, kind) in pending {
            let (Some(mind), Some(me)) = (self.minds.get_mut(&id), world.body(id)) else {
                continue;
            };
            if !holds_episode_of(mind, dead, kind) {
                continue;
            }
            let told = told_dead.contains(&(id, dead));
            let seen = !me.condition().asleep
                && self
                    .corpses
                    .get(&dead)
                    .and_then(|c| world.lying_dead(dead, *c))
                    .is_some_and(|pos| {
                        super::within(pos, me.pos(), super::sight_at(world, rules, me.pos()))
                    });
            if !(told || seen) {
                self.unmourned.push((id, dead, kind));
                continue;
            }
            super::absences::close_one_dead(mind, dead, day);
            grieve(
                (&self.memory, &mut self.news),
                learning,
                (id, mind),
                (dead, kind),
                (day, cycle, now, lived),
            );
        }
    }

    /// The dawn's acting (D59, amended 27 November 2026), after the
    /// fires' learning: who moved home since the last dawn, from its
    /// belief's call, following it, or for another reason; a trial begun
    /// on a move away; the nights away counted; a trial judged at its
    /// end; a call dropped; the oldest ills let go.
    pub(super) fn act_at_dawn(
        &mut self,
        world: &World,
        rules: &Content,
        learning: &Learning,
        circles: &[(Pos, Vec<BodyId>)],
    ) {
        // Without acting, the moves alone are told (a measure).
        let acting = learning.acting.as_ref();
        let dawn = today(world);
        let dawn32 = u32::try_from(dawn).unwrap_or(u32::MAX);
        let cycle = world.calendar().days_per_cycle();
        let season = Acting::trial_days(cycle);
        let side = place_side(rules);
        let now = world.tick().0;
        // Where each present slept: the place of its own home at dusk, its
        // camp as it knows it (D64: the circle's key is now its
        // campement's fire, at another's home).
        let minds = &self.minds;
        let woke: BTreeMap<BodyId, PlaceKey> = circles
            .iter()
            .flat_map(|(_, present)| present.iter())
            .filter_map(|id| Some((*id, place_of(minds.get(id)?.home_at_dusk, side))))
            .collect();
        // The callers from a belief whose home moved to the place called.
        let callers: Vec<BodyId> = self
            .minds
            .iter()
            .filter(|(_, m)| {
                m.learner
                    .act
                    .call
                    .is_some_and(|(.., to)| place_of(m.ways.home, side) == place_of(to, side))
            })
            .map(|(&id, _)| id)
            .collect();
        for (&id, mind) in &mut self.minds {
            let Some(body) = world.body(id) else {
                continue;
            };
            // Grown: one that lives by its own voice (D69, step 3).
            let grown = !super::voiced_by_other(world, rules, (body, mind), 0, 16_000);
            let home = place_of(mind.ways.home, side);
            let will = mind.will;
            let mut said = Vec::new();
            let act = &mut mind.learner.act;
            let keep = 2 * season;
            act.perceived
                .retain(|&(_, d, _)| dawn32.saturating_sub(d) < keep);
            if let Some(t) = &mut act.trial
                && woke.get(&id).is_some_and(|&k| k != t.from)
            {
                t.away += 1;
            }
            let before = act.home.replace((home, mind.learner.camp));
            let call = act.call;
            match before {
                Some((was, camp)) if grown && was != home => {
                    let nights = camp.filter(|&(k, _)| k == was).map_or(0, |(_, n)| n);
                    let own = call.is_some_and(|(.., to)| place_of(to, side) == home);
                    let followed = mind
                        .goal
                        .is_some_and(|g| g.caller.is_some_and(|c| callers.contains(&c)));
                    said.push(LearnStep::Moved {
                        belief: own || followed,
                        nights,
                    });
                    if own {
                        mind.learner.act.call = None;
                    }
                    if acting.is_some() {
                        said.extend(begin(
                            rules,
                            (dawn, dawn32, season, cycle),
                            mind,
                            (was, call.filter(|_| own)),
                        ));
                    }
                }
                _ => {
                    let dropped =
                        call.is_some_and(|(.., to)| mind.calling.is_none_or(|c| c.to != to));
                    if let Some((record, ..)) = call.filter(|_| dropped) {
                        mind.learner.act.call = None;
                        said.push(LearnStep::Stayed { record });
                    }
                }
            }
            if let Some(acting) = acting
                && mind.learner.act.trial.is_some_and(|t| dawn32 >= t.until)
            {
                said.extend(judge(
                    learning,
                    acting,
                    (id, dawn32, cycle, self.seed),
                    mind,
                    &mut self.memory,
                ));
            }
            self.news
                .extend(said.into_iter().map(|step| News::Learning {
                    body: id,
                    will,
                    step,
                    at: now,
                }));
        }
    }
}

/// Whether `mind` holds an episode of `dead`'s problem `kind`: what it
/// saw of it ill, the only thing a death can make graver.
fn holds_episode_of(mind: &Mind, dead: BodyId, kind: u8) -> bool {
    mind.learner
        .queues
        .iter()
        .find(|q| q.kind == kind)
        .is_some_and(|q| q.episodes.iter().any(|(a, _)| a.by == dead))
}

/// `id` learnt the death of `dead` of `kind` (D59): the episode it holds
/// of it at its gravest, its belief of the problem strengthened when the
/// episode agrees with it.
fn grieve(
    (memory, news): (&Store, &mut Vec<News>),
    learning: &Learning,
    (id, mind): (BodyId, &mut Mind),
    (dead, kind): (BodyId, u8),
    (day, cycle, now, lived): (u32, u32, u64, u8),
) {
    let Some(queue) = mind.learner.queues.iter_mut().find(|q| q.kind == kind) else {
        return;
    };
    let Some(episode) = queue.episodes.iter_mut().rev().find(|(a, _)| a.by == dead) else {
        return;
    };
    episode.1 = GRAVE_DEATH;
    let record = episode.0.record;
    mind.learner.mourned = Some((day, kind));
    let clues: &[Clue] = match memory.get(record) {
        Some(Record::Episode { clues, .. }) => clues,
        _ => &[],
    };
    if let Some(held) = mind.learner.beliefs.iter_mut().find(|h| h.kind == kind)
        && matches!(memory.get(held.access.record),
            Some(Record::Belief { suspects, .. })
                if suspects.iter().all(|s| clues.contains(&s.clue)))
    {
        held.strength = held.strength_on(learning, day, cycle).max(lived);
    }
    news.push(News::Learning {
        body: id,
        will: mind.will,
        step: LearnStep::Mourned { kind },
        at: now,
    });
}

/// `mind` moved home away from `was` (D59, amended 27 November 2026): a
/// trial of a season begins, of its belief's problem when its call made
/// it, else by chance of the first problem it carries; the one under way
/// ends unjudged. Its steps.
fn begin(
    rules: &Content,
    (dawn, dawn32, season, cycle): (u64, u32, u32, u32),
    mind: &mut Mind,
    (was, call): (PlaceKey, Option<(RecordId, u8, PlaceKey, Pos)>),
) -> Vec<LearnStep> {
    let mut steps = Vec::new();
    let chance_kind = || {
        mind.learner
            .queues
            .iter()
            .map(|q| q.kind)
            .find(|&k| carries_fresh(rules, cycle, mind, k, dawn))
    };
    let (kind, record, from) = match call {
        Some((record, kind, from, _)) => (kind, Some(record), from),
        None => match chance_kind() {
            Some(kind) => (kind, None, was),
            None => return steps,
        },
    };
    if let Some(old) = mind.learner.act.trial.take() {
        steps.push(LearnStep::TrialEnded {
            kind: old.kind,
            chance: old.record.is_none(),
            end: TrialEnd::Unjudged,
        });
    }
    let act = &mut mind.learner.act;
    act.trial = Some(Trying {
        kind,
        began: dawn32,
        until: dawn32.saturating_add(season),
        from,
        before: ills(act, kind, (dawn32.saturating_sub(season), dawn32)),
        record,
        away: 0,
    });
    steps.push(LearnStep::TrialBegan {
        kind,
        chance: record.is_none(),
    });
    steps
}

/// `id`'s trial ends on `dawn32` (D59, amended 27 November 2026), judged
/// by the ills it perceived. Its steps.
fn judge(
    learning: &Learning,
    acting: &Acting,
    (id, dawn32, cycle, seed): (BodyId, u32, u32, u64),
    mind: &mut Mind,
    memory: &mut Store,
) -> Vec<LearnStep> {
    let Some(t) = mind.learner.act.trial.take() else {
        return Vec::new();
    };
    let chance = t.record.is_none();
    let during = ills(&mind.learner.act, t.kind, (t.began, t.until));
    let end = if t.away < acting.judge_nights || t.before == 0 {
        TrialEnd::Unjudged
    } else if u64::from(during) * 100 <= u64::from(t.before) * u64::from(acting.keep_percent) {
        TrialEnd::Kept
    } else {
        TrialEnd::Abandoned
    };
    let mut steps = vec![LearnStep::TrialEnded {
        kind: t.kind,
        chance,
        end,
    }];
    let at = mind.learner.beliefs.iter().position(|h| h.kind == t.kind);
    match (end, at) {
        (TrialEnd::Kept, Some(at)) => {
            let place = matches!(memory.get(mind.learner.beliefs[at].access.record),
                Some(Record::Belief { suspects, .. }) if of_place(acting, suspects));
            if t.record.is_some() || place {
                renew_as_lesson(learning, &mut mind.learner.beliefs[at], dawn32, cycle);
            }
        }
        (TrialEnd::Kept, None) => {
            // By chance, a belief of what it noticed each time it fell ill
            // before it left (amended 29 November 2026: nothing
            // whispered): its own episodes, true or false, never the camp
            // and its age named by the code. Nothing noticed, no belief.
            let suspects = suspects_before(
                (learning, seed, u64::from(dawn32)),
                (id, mind),
                (t.kind, t.began),
                memory,
            );
            if suspects.is_empty() {
                return steps;
            }
            let gravest = mind
                .learner
                .queue(t.kind)
                .and_then(|q| q.episodes.iter().map(|&(_, g)| g).max())
                .unwrap_or(GRAVE_SEEN);
            let strength = strength_of(learning, gravest);
            let record = hold_own(mind, (id, dawn32, t.kind), (suspects, strength), memory);
            mind.learner.beliefs.last_mut().expect("just held").lesson = true;
            steps.push(LearnStep::Believed { record });
        }
        (TrialEnd::Abandoned, Some(at)) if t.record.is_some() => {
            let held = mind.learner.beliefs[at];
            if held.against + 1 >= learning.counter_examples {
                mind.learner.beliefs.remove(at);
                memory.release(held.access.record);
                steps.push(LearnStep::Forgotten {
                    record: held.access.record,
                    why: super::Forgot::Countered,
                });
            } else {
                mind.learner.beliefs[at].against += 1;
                steps.push(LearnStep::Countered {
                    record: held.access.record,
                });
            }
        }
        _ => {}
    }
    steps
}

/// `held` renewed on `day` by a trial kept: whole again, told as a lesson
/// at the next fire.
fn renew_as_lesson(learning: &Learning, held: &mut Held, day: u32, cycle: u32) {
    held.strength = held.strength_on(learning, day, cycle);
    (held.renewed, held.against, held.fresh, held.lesson) = (day, 0, true, true);
}

#[cfg(test)]
mod tests {
    use super::super::learning::tests::{gut, ill, learning_mut, on_day, steps, valley};
    use super::super::learning::{GRAVE_SEEN, Held};
    use super::super::{Lived, place_centre};
    use super::*;
    use crate::content::Sex;
    use crate::memory::Access;

    /// `id` holds its own belief of `kind`, of `sign`, accusing `clues`,
    /// of `strength`, renewed on day 0.
    fn believe(
        brains: &mut Brains,
        id: BodyId,
        (kind, sign): (u8, Sign),
        clues: &[Clue],
        strength: u8,
    ) -> RecordId {
        let suspects = clues
            .iter()
            .map(|&clue| Suspect {
                clue,
                kind: u8::from(!matches!(clue, Clue::Camp(_) | Clue::CampAge(_))),
            })
            .collect();
        let (record, _) = brains.memory.intern(Record::Belief {
            body: id,
            day: 0,
            kind,
            sign,
            suspects,
        });
        brains
            .minds
            .get_mut(&id)
            .unwrap()
            .learner
            .beliefs
            .push(Held {
                kind,
                access: Access {
                    record,
                    by: id,
                    day: 0,
                },
                renewed: 0,
                against: 0,
                credit: 100,
                fresh: false,
                tradition: false,
                strength,
                lesson: false,
                count: super::super::causes::Tally::default(),
            });
        record
    }

    fn here(rules: &Content, brains: &Brains, id: BodyId) -> PlaceKey {
        place_of(brains.minds[&id].home_at_dusk, place_side(rules))
    }

    fn weight(world: &World, rules: &Content, brains: &Brains, id: BodyId, to: PlaceKey) -> i64 {
        let to = place_centre(to, place_side(rules));
        let f = fears(world, rules, &brains.memory, &brains.minds[&id], to);
        f.here - f.there
    }

    #[test]
    fn strength_comes_from_what_was_lived_and_a_belief_heard_carries_the_words_share() {
        let (mut rules, mut world, mut brains, ids) = valley(2);
        let (teller, carrier) = (ids[0], ids[1]);
        let l = learning_mut(&mut rules);
        l.notice_percent_by_will = vec![(0, 100)];
        l.episodes_kept = 3;
        l.copy_credit = 1;
        for day in 0..3 {
            ill(&mut world, &mut brains, &rules, teller, day);
        }
        ill(&mut world, &mut brains, &rules, carrier, 2);
        let own = brains.minds[&teller].learner.beliefs[0];
        assert_eq!(own.strength, 60, "its own illness");
        on_day(&mut world, 3);
        let learning = rules.needs.learning.clone().unwrap();
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        let heard = brains.minds[&carrier]
            .learner
            .beliefs
            .iter()
            .find(|h| h.access.record == own.access.record)
            .copied()
            .unwrap();
        // The word's law (lot 3b): its credit in the teller weighed by its
        // reserve.
        let body = world.body(carrier).unwrap();
        let share = brains.minds[&carrier].word_share(&rules, heard.credit, world.age_milli(body));
        assert!(share > 0 && share < 1000);
        assert_eq!(
            u32::from(heard.strength),
            60 * share / 1000,
            "the word's share of the teller's"
        );
        // Whole for its whole seasons, half after.
        let (whole, _) = learning.belief_days(world.calendar().days_per_cycle());
        assert_eq!(own.strength_on(&learning, own.renewed + whole, 1), 30);
        // Without acting, no strength.
        let (mut rules, mut world, mut brains, ids) = valley(1);
        let l = learning_mut(&mut rules);
        l.notice_percent_by_will = vec![(0, 100)];
        l.episodes_kept = 3;
        l.acting = None;
        for day in 0..3 {
            ill(&mut world, &mut brains, &rules, ids[0], day);
        }
        assert_eq!(brains.minds[&ids[0]].learner.beliefs[0].strength, 0);
    }

    #[test]
    fn a_fear_of_here_pushes_to_leave_and_a_fear_of_there_holds_back() {
        let (mut rules, world, mut brains, ids) = valley(1);
        let id = ids[0];
        let kind = gut(&rules);
        let home = here(&rules, &brains, id);
        // Far enough apart that nothing of a fear reaches from one to the
        // other (lot D1: a fear falls with the distance at its reach).
        let (other, third) = ((home.0 + 40, home.1), (home.0, home.1 + 40));
        believe(&mut brains, id, (kind, Sign::Fear), &[Clue::Camp(home)], 60);
        assert_eq!(weight(&world, &rules, &brains, id, other), 300, "60 × 5");
        assert_eq!(weight(&world, &rules, &brains, id, home), 0, "here to here");
        // Next door, most of the fear goes along (Shepard 1987): a move of
        // a square leaves little of it behind (before, all of it: 23
        // people fled an illness 19 m, seed 733).
        let next = weight(&world, &rules, &brains, id, (home.0 + 1, home.1));
        assert!(next > 0 && next < 100, "{next}");
        brains.minds.get_mut(&id).unwrap().learner.beliefs.clear();
        believe(
            &mut brains,
            id,
            (kind, Sign::Fear),
            &[Clue::Camp(other)],
            60,
        );
        assert_eq!(weight(&world, &rules, &brains, id, other), -300);
        assert_eq!(weight(&world, &rules, &brains, id, third), 0);
        brains.minds.get_mut(&id).unwrap().learner.beliefs.clear();
        believe(
            &mut brains,
            id,
            (kind, Sign::Reward),
            &[Clue::Camp(other)],
            60,
        );
        assert_eq!(
            weight(&world, &rules, &brains, id, other),
            150,
            "half a fear"
        );
        // A belief of the season only is no belief of a place.
        brains.minds.get_mut(&id).unwrap().learner.beliefs.clear();
        let season = super::super::season_of_day(&world, today(&world));
        believe(
            &mut brains,
            id,
            (kind, Sign::Fear),
            &[Clue::Season(season)],
            60,
        );
        assert_eq!(weight(&world, &rules, &brains, id, other), 0);
        // Believe only: nothing weighs.
        brains.minds.get_mut(&id).unwrap().learner.beliefs.clear();
        believe(&mut brains, id, (kind, Sign::Fear), &[Clue::Camp(home)], 60);
        learning_mut(&mut rules).acting = None;
        assert_eq!(weight(&world, &rules, &brains, id, other), 0);
    }

    /// `id` keeps an episode of `kind` that perceived `clues`, of
    /// `grave`, on `day`.
    fn episode(brains: &mut Brains, id: BodyId, (kind, grave, day): (u8, u8, u32), clues: &[Clue]) {
        let (record, _) = brains.memory.intern(Record::Episode {
            body: id,
            day,
            kind,
            clues: clues.to_vec(),
        });
        let access = Access {
            record,
            by: id,
            day,
        };
        let learner = &mut brains.minds.get_mut(&id).unwrap().learner;
        if let Some(q) = learner.queues.iter_mut().find(|q| q.kind == kind) {
            q.episodes.push((access, grave));
        } else {
            learner.queues.push(super::super::learning::Queue {
                kind,
                episodes: vec![(access, grave)],
            });
        }
    }

    #[test]
    fn a_camp_remembered_as_its_belief_accuses_is_feared_and_never_one_unknown() {
        let (rules, world, mut brains, ids) = valley(1);
        let id = ids[0];
        let kind = gut(&rules);
        let home = here(&rules, &brains, id);
        let (old, clean) = ((home.0 + 1, home.1), (home.0, home.1 + 1));
        // "The gut is caught at an old camp", no camp named (before 30
        // November 2026 it weighed on no destination at all).
        believe(&mut brains, id, (kind, Sign::Fear), &[Clue::CampAge(2)], 60);
        assert_eq!(weight(&world, &rules, &brains, id, old), 0);
        // It fell ill itself at `old` when the camp there was old: it
        // remembers it so, and going there is held back by the belief.
        episode(
            &mut brains,
            id,
            (kind, GRAVE_OWN, 0),
            &[Clue::Camp(old), Clue::CampAge(2)],
        );
        assert_eq!(weight(&world, &rules, &brains, id, old), -300, "60 × 5");
        let at = |to: PlaceKey| place_centre(to, place_side(&rules));
        let mind = &brains.minds[&id];
        assert_eq!(
            fears(&world, &rules, &brains.memory, mind, at(old)).there,
            300
        );
        // A place it remembers nothing of: nothing to fear there.
        assert_eq!(weight(&world, &rules, &brains, id, clean), 0);
        // Its latest episode there found the camp new: the old one no
        // longer weighs.
        episode(
            &mut brains,
            id,
            (kind, GRAVE_OWN, 1),
            &[Clue::Camp(old), Clue::CampAge(0)],
        );
        assert_eq!(weight(&world, &rules, &brains, id, old), 0);
        // A sick kin seen there is not its own memory of the place.
        let (rules, world, mut brains, ids) = valley(1);
        let id = ids[0];
        believe(&mut brains, id, (kind, Sign::Fear), &[Clue::CampAge(2)], 60);
        episode(
            &mut brains,
            id,
            (kind, GRAVE_SEEN, 0),
            &[Clue::Camp(old), Clue::CampAge(2)],
        );
        assert_eq!(weight(&world, &rules, &brains, id, old), 0);
    }

    #[test]
    fn a_fouled_camp_remembered_is_graded_down_when_choosing_a_home() {
        let (mut rules, world, mut brains, ids) = valley(1);
        // Its notes held sure: the draw in a belief is lot 3c's own test.
        rules.needs.moving.known_days = 0;
        let id = ids[0];
        let kind = gut(&rules);
        let home = here(&rules, &brains, id);
        let (old, clean) = ((home.0 + 1, home.1), (home.0, home.1 + 1));
        // Two places lived thirty days each, walking dear enough that each
        // counts only its own food, both under a day's need: the old camp
        // gives more, and either is worth its walk (lot D1: well known).
        let lived = |place: PlaceKey, food: u64| Lived {
            place,
            days: 30_000,
            gains: [food * 30_000, 0, 0, 0],
            ..Lived::default()
        };
        {
            let mind = brains.minds.get_mut(&id).unwrap();
            mind.will = 90;
            mind.walk_kilotile = 100_000;
            // Its home slept at, nothing gathered near it.
            let slept = Lived {
                place: home,
                nights: 30_000,
                ..Lived::default()
            };
            mind.lived = vec![slept, lived(old, 820), lived(clean, 800)];
        }
        let side = place_side(&rules);
        let best = |brains: &Brains| {
            super::super::lived_best(
                &world,
                &rules,
                (&brains.memory, 7),
                (id, &brains.minds[&id]),
                None,
            )
            .map(|c| place_of(c.at, side))
        };
        assert_eq!(best(&brains), Some(old));
        // It believes the gut is caught at an old camp, and fell ill
        // itself at `old` when it was old: the clean place wins.
        believe(
            &mut brains,
            id,
            (kind, Sign::Fear),
            &[Clue::CampAge(2)],
            100,
        );
        episode(
            &mut brains,
            id,
            (kind, GRAVE_OWN, 0),
            &[Clue::Camp(old), Clue::CampAge(2)],
        );
        assert_eq!(best(&brains), Some(clean));
    }

    #[test]
    fn an_agreeing_mark_records_the_other_levers_and_draws_no_call_of_its_own() {
        // Lot D1 of the moves (11 December 2026): leaving weighs in every
        // move weighed; a mark no longer draws a call by the will.
        let (mut rules, mut world, mut brains, ids) = valley(2);
        let kind = gut(&rules);
        learning_mut(&mut rules).notice_percent_by_will = vec![(0, 0)];
        rules.needs.trials.try_percent_by_will = vec![(0, 100)];
        let home = here(&rules, &brains, ids[0]);
        believe(
            &mut brains,
            ids[0],
            (kind, Sign::Fear),
            &[Clue::Camp(home)],
            60,
        );
        on_day(&mut world, 1);
        let season = super::super::season_of_day(&world, 1);
        believe(
            &mut brains,
            ids[1],
            (kind, Sign::Fear),
            &[Clue::Season(season)],
            60,
        );
        ill(&mut world, &mut brains, &rules, ids[0], 1);
        ill(&mut world, &mut brains, &rules, ids[1], 1);
        let news = steps(&mut brains);
        let prepare = u8::try_from(LEVERS.iter().position(|&l| l == "prepare").unwrap()).unwrap();
        assert!(news.contains(&LearnStep::Would { lever: prepare }));
        assert!(!news.iter().any(|s| matches!(s, LearnStep::Called { .. })));
        assert!(brains.minds[&ids[0]].calling.is_none());
        assert!(brains.minds[&ids[0]].learner.act.call.is_none());
    }

    #[test]
    fn a_fear_that_weighs_the_most_in_a_hand_makes_its_move_the_beliefs_trial() {
        // Audit B of the moves' design (D59 amended by lot D1): the trial
        // of a belief by the act is born of the weighing, never drawn.
        let (rules, world, mut brains, ids) = valley(1);
        let id = ids[0];
        let kind = gut(&rules);
        let home = here(&rules, &brains, id);
        let far = place_centre((home.0 + 40, home.1), place_side(&rules));
        let record = believe(&mut brains, id, (kind, Sign::Fear), &[Clue::Camp(home)], 60);
        let mind = &brains.minds[&id];
        let frame =
            super::super::place::frame(&world, &rules, (&brains.memory, 7), (id, mind), far);
        assert_eq!(frame.fear, 300, "all the fear left behind, 60 × 5");
        // Nothing better there: the fear is its reason to go.
        assert_eq!(frame.feared_most(0, 0), Some((record, kind)));
        // A place much better: the food is.
        assert_eq!(frame.feared_most(100, 0), None);
        // Its going makes the move the belief's trial, from its home.
        let mind = brains.minds.get_mut(&id).unwrap();
        let step = moves_by_belief(mind, (record, kind), (home, far));
        assert_eq!(step, LearnStep::Called { record });
        assert_eq!(mind.learner.act.call, Some((record, kind, home, far)));
    }

    /// `id`'s home moved from `from` to `to` after twenty nights at
    /// `from`, its call from `call` if given; then `dawns` dawns woken at
    /// `to`, with `ills` ill episodes perceived on the trial's first day.
    /// The steps.
    fn move_and_wait(
        (rules, world, brains): (&Content, &mut World, &mut Brains),
        id: BodyId,
        (from, to, call): (PlaceKey, PlaceKey, Option<(RecordId, u8)>),
        (dawns, ills): (u32, u32),
    ) -> Vec<LearnStep> {
        let side = place_side(rules);
        let learning = rules.needs.learning.clone().unwrap();
        let season = Acting::trial_days(world.calendar().days_per_cycle());
        let to_pos = place_centre(to, side);
        let start = u64::from(season) + 1;
        on_day(world, start);
        {
            let mind = brains.minds.get_mut(&id).unwrap();
            mind.ways.home = to_pos;
            // It slept there: its home at dusk is the circle's (D64: the
            // circle no longer says its place, the home does).
            mind.home_at_dusk = to_pos;
            mind.learner.act.home = Some((from, Some((from, 20))));
            mind.learner.act.call = call.map(|(r, k)| (r, k, from, to_pos));
        }
        let circles = vec![(to_pos, vec![id])];
        brains.act_at_dawn(world, rules, &learning, &circles);
        let kind = gut(rules);
        let start32 = u32::try_from(start).unwrap();
        for n in 0..ills {
            let mind = brains.minds.get_mut(&id).unwrap();
            mind.learner.act.perceived.push((kind, start32, 10_000 + n));
        }
        for day in 1..=season {
            on_day(world, start + u64::from(day));
            let woke = if day <= dawns {
                circles.clone()
            } else {
                Vec::new()
            };
            brains.act_at_dawn(world, rules, &learning, &woke);
        }
        steps(brains)
    }

    #[test]
    fn a_trial_from_a_belief_is_kept_with_fewer_ills_and_abandoned_without() {
        for (ills, end) in [(0, TrialEnd::Kept), (2, TrialEnd::Abandoned)] {
            let (rules, mut world, mut brains, ids) = valley(1);
            let id = ids[0];
            let kind = gut(&rules);
            let home = here(&rules, &brains, id);
            let to = (home.0 + 1, home.1);
            let record = believe(&mut brains, id, (kind, Sign::Fear), &[Clue::Camp(home)], 60);
            // Two ills the season before.
            for (n, day) in [(0, 1), (1, 2)] {
                let mind = brains.minds.get_mut(&id).unwrap();
                mind.learner.act.perceived.push((kind, day, 20_000 + n));
            }
            let news = move_and_wait(
                (&rules, &mut world, &mut brains),
                id,
                (home, to, Some((record, kind))),
                (20, ills),
            );
            assert!(news.contains(&LearnStep::Moved {
                belief: true,
                nights: 20
            }));
            assert!(news.contains(&LearnStep::TrialBegan {
                kind,
                chance: false
            }));
            assert!(
                news.contains(&LearnStep::TrialEnded {
                    kind,
                    chance: false,
                    end
                }),
                "{news:?}"
            );
            let held = brains.minds[&id].learner.beliefs[0];
            match end {
                TrialEnd::Kept => assert!(held.lesson && held.fresh, "told as a lesson"),
                _ => assert_eq!(held.against, 1, "countered"),
            }
        }
    }

    #[test]
    fn a_trial_with_too_few_nights_away_is_not_judged() {
        let (rules, mut world, mut brains, ids) = valley(1);
        let id = ids[0];
        let kind = gut(&rules);
        let home = here(&rules, &brains, id);
        let record = believe(&mut brains, id, (kind, Sign::Fear), &[Clue::Camp(home)], 60);
        brains
            .minds
            .get_mut(&id)
            .unwrap()
            .learner
            .act
            .perceived
            .push((kind, 1, 20_000));
        let news = move_and_wait(
            (&rules, &mut world, &mut brains),
            id,
            (home, (home.0 + 1, home.1), Some((record, kind))),
            (2, 0),
        );
        assert!(news.contains(&LearnStep::TrialEnded {
            kind,
            chance: false,
            end: TrialEnd::Unjudged
        }));
    }

    #[test]
    fn a_move_for_another_reason_while_ill_is_a_trial_by_chance_that_may_teach() {
        let (mut rules, mut world, mut brains, ids) = valley(1);
        let id = ids[0];
        let kind = gut(&rules);
        learning_mut(&mut rules).notice_percent_by_will = vec![(0, 0)];
        let season = u64::from(Acting::trial_days(world.calendar().days_per_cycle()));
        ill(&mut world, &mut brains, &rules, id, season);
        let _ = brains.news();
        let home = here(&rules, &brains, id);
        let news = move_and_wait(
            (&rules, &mut world, &mut brains),
            id,
            (home, (home.0 + 1, home.1), None),
            (20, 0),
        );
        assert!(news.contains(&LearnStep::Moved {
            belief: false,
            nights: 20
        }));
        assert!(news.contains(&LearnStep::TrialBegan { kind, chance: true }));
        assert!(news.contains(&LearnStep::TrialEnded {
            kind,
            chance: true,
            end: TrialEnd::Kept
        }));
        let held = brains.minds[&id].learner.beliefs[0];
        let Some(Record::Belief { suspects, .. }) = brains.memory.get(held.access.record) else {
            panic!("a belief");
        };
        assert_ne!(suspects.len(), 0);
        // Nothing whispered (29 November 2026): each suspect is a clue of
        // its own episode before it left.
        let episode = brains.minds[&id].learner.queue(kind).unwrap().episodes[0].0;
        let Some(Record::Episode { clues, .. }) = brains.memory.get(episode.record) else {
            panic!("its episode");
        };
        assert!(suspects.iter().all(|s| clues.contains(&s.clue)));
        assert!(held.lesson && held.strength == 60, "its own illness");
    }

    #[test]
    fn a_chance_trial_kept_accuses_nothing_it_did_not_notice_before() {
        let (mut rules, mut world, mut brains, ids) = valley(1);
        let id = ids[0];
        let kind = gut(&rules);
        learning_mut(&mut rules).notice_percent_by_will = vec![(0, 0)];
        let season = u64::from(Acting::trial_days(world.calendar().days_per_cycle()));
        ill(&mut world, &mut brains, &rules, id, season);
        let _ = brains.news();
        // Its episodes forgotten: it noticed nothing it could accuse.
        let mind = brains.minds.get_mut(&id).unwrap();
        let queue = mind
            .learner
            .queues
            .iter_mut()
            .find(|q| q.kind == kind)
            .unwrap();
        let gone = std::mem::take(&mut queue.episodes);
        for (access, _) in gone {
            brains.memory.release(access.record);
        }
        let home = here(&rules, &brains, id);
        let news = move_and_wait(
            (&rules, &mut world, &mut brains),
            id,
            (home, (home.0 + 1, home.1), None),
            (20, 0),
        );
        assert!(news.contains(&LearnStep::TrialEnded {
            kind,
            chance: true,
            end: TrialEnd::Kept
        }));
        assert!(
            brains.minds[&id].learner.beliefs.is_empty(),
            "no camp, no camp age named by the code"
        );
    }

    #[test]
    fn a_kins_death_holds_its_episode_at_its_gravest() {
        let (rules, mut world, mut brains, ids) = valley(3);
        let (child, mother, stranger) = (ids[0], ids[1], ids[2]);
        let kind = gut(&rules);
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 8 * years, Sex::Male);
        world.set_parents(child, Some(mother), None);
        brains.kin_lived(&world);
        ill(&mut world, &mut brains, &rules, child, 1);
        let episode = brains.minds[&child].learner.queue(kind).unwrap().episodes[0].0;
        for seer in [mother, stranger] {
            brains.memory.hold(episode.record);
            let mind = brains.minds.get_mut(&seer).unwrap();
            mind.learner.queues.push(super::super::learning::Queue {
                kind,
                episodes: vec![(episode, GRAVE_SEEN)],
            });
        }
        let home = here(&rules, &brains, mother);
        believe(
            &mut brains,
            mother,
            (kind, Sign::Fear),
            &[Clue::Camp(home)],
            30,
        );
        let _ = brains.news();
        let learning = rules.needs.learning.clone().unwrap();
        brains.mourn(&world, (&rules, &learning), child, kind);
        // No telepathy (29 November 2026): nobody knows it yet.
        brains.mourn_known(&world, &rules);
        assert_eq!(steps(&mut brains), [], "not known yet");
        // Told it at the fire, the mother grieves; the stranger, no kin,
        // never.
        brains.told_dead.push((mother, child));
        brains.told_dead.push((stranger, child));
        brains.mourn_known(&world, &rules);
        let news = steps(&mut brains);
        assert_eq!(news, [LearnStep::Mourned { kind }], "the mother alone");
        let mind = &brains.minds[&mother];
        assert_eq!(mind.learner.queue(kind).unwrap().episodes[0].1, GRAVE_DEATH);
        assert_eq!(mind.learner.beliefs[0].strength, 100);
        assert_eq!(brains.unmourned, Vec::new());
    }

    #[test]
    fn a_kin_learns_a_death_by_seeing_the_body_lying_not_before() {
        let (rules, mut world, mut brains, ids) = valley(2);
        let (child, mother) = (ids[0], ids[1]);
        let kind = gut(&rules);
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 8 * years, Sex::Male);
        world.set_parents(child, Some(mother), None);
        brains.kin_lived(&world);
        ill(&mut world, &mut brains, &rules, child, 1);
        let episode = brains.minds[&child].learner.queue(kind).unwrap().episodes[0].0;
        brains.memory.hold(episode.record);
        brains
            .minds
            .get_mut(&mother)
            .unwrap()
            .learner
            .queues
            .push(super::super::learning::Queue {
                kind,
                episodes: vec![(episode, GRAVE_SEEN)],
            });
        let _ = brains.news();
        let learning = rules.needs.learning.clone().unwrap();
        brains.mourn(&world, (&rules, &learning), child, kind);
        // The mother away, out of sight; the child dies where it stands.
        let at = world.body(child).unwrap().pos();
        let sight = super::super::sight_at(&world, &rules, at);
        let away = (1..300)
            .flat_map(|k| {
                [
                    Pos::new(at.x + sight + k, at.y),
                    Pos::new(at.x, at.y + sight + k),
                ]
            })
            .find(|&q| world.map().is_passable(q))
            .unwrap();
        world.teleport(mother, away, &rules, &mut Vec::new());
        let mut events = Vec::new();
        world.die(child, crate::Death::Dehydrated, &rules, &mut events);
        brains.search_events(&events, &rules);
        brains.mourn_known(&world, &rules);
        assert_eq!(steps(&mut brains), [], "away, she does not know");
        // Back by the body lying there: she sees it.
        world.teleport(mother, at, &rules, &mut Vec::new());
        brains.mourn_known(&world, &rules);
        assert_eq!(steps(&mut brains), [LearnStep::Mourned { kind }]);
    }

    #[test]
    fn a_parent_mourns_a_child_the_world_took_before_its_death_was_learnt() {
        // 30 November 2026: the death is learnt after the world took the
        // body; its parents were not found kin and never mourned it.
        let (rules, mut world, mut brains, ids) = valley(3);
        let (child, mother, stranger) = (ids[0], ids[1], ids[2]);
        let kind = gut(&rules);
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 8 * years, Sex::Male);
        world.set_parents(child, Some(mother), None);
        brains.kin_lived(&world);
        ill(&mut world, &mut brains, &rules, child, 1);
        let episode = brains.minds[&child].learner.queue(kind).unwrap().episodes[0].0;
        for seer in [mother, stranger] {
            brains.memory.hold(episode.record);
            brains.minds.get_mut(&seer).unwrap().learner.queues.push(
                super::super::learning::Queue {
                    kind,
                    episodes: vec![(episode, GRAVE_SEEN)],
                },
            );
        }
        let _ = brains.news();
        let mut events = Vec::new();
        world.die(child, crate::Death::Dehydrated, &rules, &mut events);
        assert!(world.body(child).is_none(), "the world took it");
        assert_eq!(
            world.fallen(child).and_then(crate::Body::mother),
            Some(mother)
        );
        let learning = rules.needs.learning.clone().unwrap();
        brains.search_events(&events, &rules);
        brains.mourn(&world, (&rules, &learning), child, kind);
        brains.told_dead.push((mother, child));
        brains.told_dead.push((stranger, child));
        brains.mourn_known(&world, &rules);
        assert_eq!(
            steps(&mut brains),
            [LearnStep::Mourned { kind }],
            "the mother, never the stranger"
        );
    }
}
