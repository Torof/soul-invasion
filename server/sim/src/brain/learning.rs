//! Learning causes, its first step: believe without acting (D59; the
//! study `content/ai-reserve/review/vivarium/lot-5/etude-apprentissage-
//! 2026-11-27.md`, its five recommendations approved by the project lead
//! on 27 November 2026).
//!
//! **A mark** is an event the body lives, never a feeling added: it falls
//! ill (`Event::FellIll`), or it sees a kin sick at its fire (its spouse,
//! its child under sixteen, its parent). The mark pushes the ailment's
//! problem on its things to think about (D50, amended 26 November 2026)
//! and keeps an **episode**: a record of the well (D55) holding what its
//! body perceived then, at most one of each circumstance the content
//! names (the camp, the nights slept there in a row, the season, the
//! crowd at the fire, a cold night, someone sick at the fire, what it ate
//! most, where it drank). The sick writes its episode; a kin who sees it
//! writes its own, of what its own body perceived (someone sick at its
//! fire among it), kept as seen (amended 1 December 2026: before, it took
//! the sick's episode as lived), and a mate at the fire who carries the
//! same problem too, without a mark. A problem keeps its last
//! `episodes_kept`.
//!
//! **Noticing** is a draw made only at a mark, with `notice_from`
//! episodes or more, by the will (`notice_percent_by_will`, about five
//! times likelier for the willing, but anyone may), by how many episodes
//! it keeps and by what touched it (its own child counts `child_times`).
//! One who notices **cross-checks**: it lays its latest episodes side by
//! side, as many as its will looks at (`depth_by_will`, three for the
//! timid, eight for the willing), and what was there each time (all but
//! once with `all_but_one_from` or more) becomes a **belief**, true or
//! false, at most `suspects_max` suspects drawn among more, each with the
//! kind of cause the content gives it. Nothing reads that kind yet.
//!
//! A belief is **told** at the evening fire the night after it was come
//! to, heard or renewed by a mark, and **taken** by the listeners who
//! carry the same problem and believe the teller enough (`copy_credit`),
//! and by the children without having lived it (the **tradition**). It
//! counts whole `whole_seasons` from its last renewal (a mark that
//! agrees, or the same belief heard), at half `half_seasons` more, then
//! is forgotten. It falls when its count shows the bad as often without
//! its suspects as with them (D66's fall law, Rescorla's contrast; block
//! 4, 15 December 2026); without the count (the fears off),
//! `counter_examples` episodes without its suspects make it fall.
//!
//! **No action**: no lever, no move, no trial comes of a belief in this
//! first step. **No hidden number**: nothing here reads a place's
//! fouling, the odds of falling ill, or any state the body does not
//! perceive; the nights slept at the camp stand for its dirt (tested
//! below). Played only when the content holds a `learning` section;
//! absent, nothing here runs, bit for bit as before.

/// The evening's gatherings, each with its key and its people.
type Circles<'a> = &'a [(crate::Pos, Vec<BodyId>)];

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use super::acting::{self, Doing};
use super::{Brains, Mind, News, place_of, place_side, problems, season_of_day, today, today_u32};
use crate::content::{Content, Learning};
use crate::r#gen::scatter::{self, purpose};
use crate::memory::{self, Access, Clue, PlaceKey, Record, RecordId, Sign, Store, Suspect};
use crate::{Ailment, Body, BodyId, Event, World};

/// The hollows a body remembers filling, at most.
const KEPT_HOLLOWS: usize = 8;

/// What a body's learning keeps (D59).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Learner {
    /// The camp it last slept at by its fire, and the nights in a row.
    pub(super) camp: Option<(PlaceKey, u32)>,
    /// What it ate since the last dawn: a material's index and grams.
    ate_today: Vec<(u16, u32)>,
    /// What it ate most the day before.
    ate_yesterday: Option<u16>,
    /// The place where it last drank.
    drank: Option<PlaceKey>,
    /// The thing in its hand, as the world last told it: let go without
    /// a burn, an occasion of its burn gone well ([`hand_let_go`]).
    in_hand: Option<crate::ItemId>,
    /// The last dawn it saw someone sick at its fire.
    sick_seen: Option<u32>,
    /// The last dawn it woke near someone who coughed in the night (D68,
    /// amended 3 December 2026).
    cough_heard: Option<u32>,
    /// The hollows it filled itself, and the journée it first did, the
    /// latest few (its own gestures: water poured on older water is as
    /// old as the older).
    filled: Vec<(crate::ItemId, u32)>,
    /// The last journée it drank kept water of each kind of
    /// [`Clue::DrankKept`].
    kept_drunk: [Option<u32>; 3],
    /// How many lay at its fire last night.
    fire_size: u32,
    /// Each problem's episodes, the oldest first.
    pub(super) queues: Vec<Queue>,
    /// Its beliefs, one a problem at most.
    pub(super) beliefs: Vec<Held>,
    /// What its acting keeps (D59, amended 27 November 2026).
    pub(super) act: Doing,
    /// What it saw when it last set off home (lost in the dark, 1
    /// December 2026).
    pub(super) set_off: Option<SetOff>,
    /// The journée it was last lost in the dark (2 December 2026): back
    /// at its fire, the others see it came back from a night lost.
    pub(super) lost_day: Option<u32>,
    /// The journée it last learnt a kin's death of a problem, and the
    /// problem (2 December 2026): its grief is seen at its fire.
    pub(super) mourned: Option<(u32, u8)>,
}

/// What a body saw when it set off home (1 December 2026): the light, as
/// it read the sky ([`crate::memory::LIGHTS`]), its walk home far or not,
/// its way home mostly under trees or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SetOff {
    /// The journée it set off.
    pub(super) day: u32,
    /// The light, 0 the sun high to 3 the dark.
    pub(super) light: u8,
    /// Its walk home was far.
    pub(super) far: bool,
    /// Its way home ran mostly under trees.
    pub(super) woods: bool,
}

/// An episode's gravity for its holder (D59, amended 27 November 2026):
/// a sick body seen.
pub(super) const GRAVE_SEEN: u8 = 1;
/// Its own illness.
pub(super) const GRAVE_OWN: u8 = 2;
/// A kin's death of it.
pub(super) const GRAVE_DEATH: u8 = 3;

/// A problem's episodes (D59).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Queue {
    /// The problem.
    pub(super) kind: u8,
    /// The episodes, the oldest first, each with its gravity for its
    /// holder ([`GRAVE_SEEN`], [`GRAVE_OWN`], [`GRAVE_DEATH`]). Each is
    /// its holder's own record, of what its own body perceived; the
    /// access's `by` names whose illness it is: itself, or the kin it saw
    /// sick (amended 1 December 2026).
    pub(super) episodes: Vec<(Access, u8)>,
}

/// A belief held (D59).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Held {
    /// The problem.
    pub(super) kind: u8,
    /// The belief record, from whom, since when.
    pub(super) access: Access,
    /// The day of its last renewal (D59, amended 1 December 2026): by
    /// its own mark or cross-check, the day it lived it; heard, the day
    /// of the renewal its teller told, never the night it heard it (news
    /// is as old as what it tells: hearing back what one told is no
    /// news).
    pub(super) renewed: u32,
    /// Episodes without its suspects since.
    pub(super) against: u32,
    /// Its credit in it: 100 its own.
    pub(super) credit: u8,
    /// To tell at the next fire.
    pub(super) fresh: bool,
    /// Taken without carrying its problem: the tradition.
    pub(super) tradition: bool,
    /// Its strength when last renewed, in points (D59, amended 27
    /// November 2026): from what was lived; 0 without acting.
    pub(super) strength: u8,
    /// A trial from it was kept: told as a lesson at the next fire.
    pub(super) lesson: bool,
    /// Its count, for a fear of the night learnt by it ([`super::fears`]):
    /// its occasions in the circumstances it accuses or not, gone well or
    /// badly, lived and heard; empty for any other.
    pub(super) count: super::causes::Tally,
}

impl Held {
    /// Its strength on `day` (D59, amended 27 November 2026): whole for
    /// its whole seasons from its renewal, half after.
    pub(super) fn strength_on(&self, learning: &Learning, day: u32, days_per_cycle: u32) -> u8 {
        let (whole, _) = learning.belief_days(days_per_cycle);
        if day.saturating_sub(self.renewed) >= whole {
            self.strength / 2
        } else {
            self.strength
        }
    }
}

/// What happened in a body's learning (D59), for the vivarium's measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnStep {
    /// A mark lived: its own ailment, or a kin seen sick.
    Marked {
        /// The problem.
        kind: u8,
        /// Its own ailment.
        own: bool,
        /// It held a belief of the problem when it lived it (lot D2: a
        /// mark after a belief).
        believed: bool,
    },
    /// It noticed the problem comes back: it cross-checks.
    Noticed {
        /// The problem.
        kind: u8,
    },
    /// It noticed and saw nothing that was always there.
    SawNothing {
        /// The problem.
        kind: u8,
    },
    /// It holds a belief of the starting memory (1 December 2026): the
    /// world was born with it.
    Started {
        /// The belief.
        record: RecordId,
    },
    /// It came to a belief.
    Believed {
        /// The belief.
        record: RecordId,
    },
    /// A belief it holds renewed: by a mark that agrees, by coming to it
    /// again, or (`heard`) by hearing it told.
    Renewed {
        /// The belief.
        record: RecordId,
        /// By hearing it.
        heard: bool,
    },
    /// An episode without a belief's suspects.
    Countered {
        /// The belief.
        record: RecordId,
    },
    /// It told a belief at its fire, or to its children lying by it.
    Told {
        /// The belief.
        record: RecordId,
        /// The others at the fire, or its children lying by it.
        listeners: u32,
        /// Told as a lesson: a trial from it was kept.
        lesson: bool,
        /// Told by a parent to its children lying by it, out of a circle
        /// they share (D59, amended 2 December 2026).
        away: bool,
        /// Told again, not fresh: the evening's situation recalled it (a
        /// sick one of its problem there, one back from a night lost, a
        /// kin's death of it learnt; D59, amended 2 December 2026).
        again: bool,
    },
    /// It took a belief told at its fire, or by its parent lying by it.
    Copied {
        /// The belief.
        record: RecordId,
        /// Its teller.
        from: BodyId,
        /// Without carrying its problem: the tradition.
        tradition: bool,
        /// From its parent lying by it, out of a circle they share.
        away: bool,
        /// Told again on a cue, not fresh.
        again: bool,
    },
    /// It forgot a belief.
    Forgotten {
        /// The belief.
        record: RecordId,
        /// Why.
        why: Forgot,
    },
    /// A kin it holds the episode of died of it: the episode at its
    /// gravest (D59, amended 27 November 2026).
    Mourned {
        /// The problem.
        kind: u8,
    },
    /// Its belief agreeing with a mark gives a lever not built yet: where
    /// it would apply (D59, amended 27 November 2026).
    Would {
        /// The lever, its index in `content::LEVERS`.
        lever: u8,
    },
    /// It goes with its belief's fear weighing the most in its hand (lot
    /// D1 of the moves, 11 December 2026: before, a call drawn by its
    /// will): its move is the belief's trial.
    Called {
        /// The belief.
        record: RecordId,
    },
    /// Its call from a belief was dropped: it stayed.
    Stayed {
        /// The belief.
        record: RecordId,
    },
    /// Its home moved to another place (a grown body), from its belief or
    /// for any other reason, after `nights` in a row at its camp.
    Moved {
        /// From its belief's call.
        belief: bool,
        /// Its nights in a row at the camp it left.
        nights: u32,
    },
    /// A trial against a problem began: from a belief, or by chance (a
    /// move for another reason while carrying the problem).
    TrialBegan {
        /// The problem.
        kind: u8,
        /// By chance.
        chance: bool,
    },
    /// A trial against a problem ended, judged by the ills it perceived.
    TrialEnded {
        /// The problem.
        kind: u8,
        /// By chance.
        chance: bool,
        /// How.
        end: TrialEnd,
    },
}

/// How a trial against a problem ended (D59, amended 27 November 2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrialEnd {
    /// Fewer ills perceived: kept, told as a lesson.
    Kept,
    /// Not fewer: given up, its belief countered.
    Abandoned,
    /// Too few nights away, or no ill before to compare: unjudged.
    Unjudged,
}

/// Why a belief was forgotten (D59).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forgot {
    /// Not renewed in its seasons.
    Faded,
    /// Its count cleared its suspects: the bad came as often without
    /// them as with them (D66's fall law; block 4, 15 December 2026);
    /// without the count, too many episodes without them.
    Countered,
    /// Another, believed more, took its place.
    Replaced,
}

/// A belief a body holds, as the vivarium reads it (D59).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeliefHeld {
    /// Who.
    pub body: BodyId,
    /// The problem.
    pub kind: u8,
    /// The belief record.
    pub record: RecordId,
    /// Its own, come to by cross-checking.
    pub own: bool,
    /// Taken without carrying its problem.
    pub tradition: bool,
    /// Its strength when last renewed, in points (0 without acting).
    pub strength: u8,
    /// Held from the starting memory (1 December 2026).
    pub start: bool,
}

impl Learner {
    /// Its lists that can grow, summed into `inv` (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add("mind/learner/ate_today", self.ate_today.len());
        inv.add(
            "mind/learner/episodes",
            self.queues.iter().map(|q| q.episodes.len()).sum(),
        );
        inv.add("mind/learner/beliefs", self.beliefs.len());
    }

    /// Drops every access it holds.
    pub(super) fn forget_all(&mut self, memory: &mut Store) {
        for queue in self.queues.drain(..) {
            for (access, _) in queue.episodes {
                memory.release(access.record);
            }
        }
        for held in self.beliefs.drain(..) {
            memory.release(held.access.record);
        }
    }

    pub(super) fn queue(&self, kind: u8) -> Option<&Queue> {
        self.queues.iter().find(|q| q.kind == kind)
    }

    /// Whether it keeps an episode of `kind` of `sick`'s illness seen since
    /// `since`, the day that illness began.
    fn saw_sick(&self, kind: u8, sick: BodyId, since: u32) -> bool {
        self.queue(kind).is_some_and(|q| {
            q.episodes
                .iter()
                .any(|(a, _)| a.by == sick && a.day >= since)
        })
    }

    /// Keeps `access` among the episodes of `kind`, the oldest dropped
    /// past `kept`.
    fn keep_episode(
        &mut self,
        kind: u8,
        (access, grave): (Access, u8),
        kept: u32,
        memory: &mut Store,
    ) {
        let at = if let Some(at) = self.queues.iter().position(|q| q.kind == kind) {
            at
        } else {
            self.queues.push(Queue {
                kind,
                episodes: Vec::new(),
            });
            self.queues.len() - 1
        };
        let episodes = &mut self.queues[at].episodes;
        episodes.push((access, grave));
        let kept = usize::try_from(kept).unwrap_or(usize::MAX).max(1);
        while episodes.len() > kept {
            let (oldest, _) = episodes.remove(0);
            memory.release(oldest.record);
        }
    }

    /// The camp-age tier of `camp` as lived: 0 new, 1 settled, 2 old.
    pub(super) fn camp_age(&self, learning: &Learning, camp: PlaceKey, days_per_cycle: u32) -> u8 {
        let nights = match self.camp {
            Some((key, n)) if key == camp => n,
            _ => 0,
        };
        if nights < learning.new_camp_nights {
            0
        } else if nights <= learning.old_camp_nights(days_per_cycle) {
            1
        } else {
            2
        }
    }
}

/// Whether `mind` carries the problem `kind`, not yet faded by `day`: the
/// list itself is left as it is (it fades only where it is touched, D50).
pub(super) fn carries_fresh(
    rules: &Content,
    days_per_cycle: u32,
    mind: &Mind,
    kind: u8,
    day: u64,
) -> bool {
    let keep = u64::from(rules.needs.problems.fade_days(days_per_cycle));
    mind.problems
        .iter()
        .any(|p| p.kind == kind && day.saturating_sub(p.day) < keep)
}

/// The circumstances `mind` perceives on `day` (D59): its own memory and
/// senses only.
pub(super) fn perceive(
    world: &World,
    rules: &Content,
    learning: &Learning,
    mind: &Mind,
    day: u64,
) -> Vec<Clue> {
    let side = place_side(rules);
    let camp = place_of(mind.home_at_dusk, side);
    let l = &mind.learner;
    let today = u32::try_from(day).unwrap_or(u32::MAX);
    let mut clues = Vec::with_capacity(learning.clues.len());
    for (name, _) in &learning.clues {
        let clue = match name.as_str() {
            "camp" => Some(Clue::Camp(camp)),
            "camp_age" => Some(Clue::CampAge(l.camp_age(
                learning,
                camp,
                world.calendar().days_per_cycle(),
            ))),
            "season" => Some(Clue::Season(season_of_day(world, day))),
            "crowd" => Some(Clue::Crowd(if l.fire_size < learning.crowd_some {
                0
            } else if l.fire_size < learning.crowd_many {
                1
            } else {
                2
            })),
            "cold_night" => mind
                .days
                .last()
                .is_some_and(|d| d.cold)
                .then_some(Clue::ColdNight),
            "sick_at_fire" => l
                .sick_seen
                .is_some_and(|seen| today.saturating_sub(seen) < learning.sick_seen_nights)
                .then_some(Clue::SickAtFire),
            "ate" => l.ate_yesterday.map(Clue::Ate),
            "drank" => l.drank.map(Clue::Drank),
            "near_cough" => l
                .cough_heard
                .is_some_and(|heard| today.saturating_sub(heard) < learning.cough_heard_nights)
                .then_some(Clue::NearCough),
            "drank_kept" => {
                let within = |kind: usize| {
                    l.kept_drunk[kind]
                        .is_some_and(|d| today.saturating_sub(d) < learning.kept_water_days)
                };
                // The oldest it knew first, then the unknown, then the
                // fresh.
                [2u8, 0, 1]
                    .into_iter()
                    .find(|&k| within(usize::from(k)))
                    .map(Clue::DrankKept)
            }
            _ => None,
        };
        clues.extend(clue);
    }
    clues
}

/// The material named `id`, by its index in the content.
fn material_index(rules: &Content, id: &str) -> Option<u16> {
    rules.material_index(id).and_then(|i| u16::try_from(i).ok())
}

/// The problem `ailment` is lived as, if it marks.
fn kind_of(rules: &Content, learning: &Learning, ailment: Ailment) -> Option<u8> {
    rules.needs.problems.kind_of(learning.problem_of(ailment)?)
}

/// What a mark needs to read of the world and the rules.
pub(super) struct Ctx<'a> {
    pub(super) world: &'a World,
    pub(super) rules: &'a Content,
    pub(super) learning: &'a Learning,
    pub(super) seed: u64,
    pub(super) day: u64,
    pub(super) now: u64,
}

/// `id` lived a mark of the problem `kind` (D59): the problem pushed on
/// its things to think about, the episode `access` kept, the belief it
/// holds of the problem renewed or countered by it, then, by the draw,
/// it notices and cross-checks. `times`: what touched it weighs the draw.
/// Then, the fears counted (D66), the law of the instant (lot D2, 13
/// December 2026): the mark is an occasion gone badly of each belief of
/// it held, of the price of the pain the body feels now
/// ([`super::fears::pain_price`]); holding none, what was there at its
/// instant (`instant`: what its senses read at the mark, not its memory)
/// is held at once as its belief, its count born
/// ([`super::fears::born_at_instant`]). The same for every mark: what
/// differs is what was there and how much it hurt.
fn mark(
    ctx: &Ctx,
    (id, body, mind): (BodyId, &Body, &mut Mind),
    (kind, access, times, grave): (u8, Access, u32, u8),
    instant: &[Clue],
    memory: &mut Store,
    news: &mut Vec<News>,
) {
    let own = grave == GRAVE_OWN;
    let Ctx {
        world,
        rules,
        learning,
        seed,
        day,
        now,
    } = *ctx;
    problems::push(world, rules, mind, kind, (body.pos(), day));
    let will = mind.will;
    let step = |step: LearnStep| News::Learning {
        body: id,
        will,
        step,
        at: now,
    };
    news.push(News::Problem {
        body: id,
        kind,
        step: super::ProblemStep::Lived,
        at: now,
    });
    let believed = mind.learner.beliefs.iter().any(|h| h.kind == kind);
    news.push(step(LearnStep::Marked {
        kind,
        own,
        believed,
    }));
    mind.learner
        .keep_episode(kind, (access, grave), learning.episodes_kept, memory);
    // What was there at this mark: what its senses read at its instant
    // (a burn, a walk lost, a scene); else, a mark of nothing at its
    // instant (an illness), its episode's. The episode is one a day of a
    // kind (its record's key): read for a second mark of the day, it held
    // the first's, and a foot burnt after a hand the same day counted as
    // the hand again (block 4, 15 December 2026).
    let clues: Vec<Clue> = if instant.is_empty() {
        match memory.get(access.record) {
            Some(Record::Episode { clues, .. }) => clues.clone(),
            _ => Vec::new(),
        }
    } else {
        instant.to_vec()
    };
    let today = u32::try_from(day).unwrap_or(u32::MAX);
    // Each belief it holds of this problem, one a cause (block 4, 15
    // December 2026, D59 amended): renewed when its suspects were all
    // there. When not, the bad came without its cause: with the count
    // kept, an occasion « not done, went badly » of that belief (D66,
    // [`count_at_mark`]), no evidence against it (Rescorla 1968); without
    // it, a counter-example, as before.
    let counted = super::fears::on(rules);
    let held: Vec<Held> = mind
        .learner
        .beliefs
        .iter()
        .filter(|h| h.kind == kind)
        .copied()
        .collect();
    for held in held {
        let agrees = match memory.get(held.access.record) {
            Some(Record::Belief { suspects, .. }) => {
                suspects.iter().all(|s| clues.contains(&s.clue))
            }
            _ => false,
        };
        let Some(at) = mind
            .learner
            .beliefs
            .iter()
            .position(|h| h.access.record == held.access.record && h.kind == kind)
        else {
            continue;
        };
        if agrees {
            let lived = acting::strength_of(learning, grave);
            let cycle = world.calendar().days_per_cycle();
            let h = &mut mind.learner.beliefs[at];
            h.strength = h.strength_on(learning, today, cycle).max(lived);
            (h.renewed, h.against, h.fresh) = (today, 0, true);
            news.push(step(LearnStep::Renewed {
                record: held.access.record,
                heard: false,
            }));
        } else if !counted && held.against + 1 >= learning.counter_examples {
            mind.learner.beliefs.remove(at);
            memory.release(held.access.record);
            news.push(step(LearnStep::Forgotten {
                record: held.access.record,
                why: Forgot::Countered,
            }));
        } else if !counted {
            mind.learner.beliefs[at].against += 1;
            news.push(step(LearnStep::Countered {
                record: held.access.record,
            }));
        }
    }
    // Noticing: a draw at the mark, with enough episodes.
    let kept = mind
        .learner
        .queue(kind)
        .map_or(0, |q| u32::try_from(q.episodes.len()).unwrap_or(u32::MAX));
    if kept >= learning.notice_from.max(1) {
        let chance = learning.notice_ppm(will, kept, times);
        let roll = scatter::roll(
            seed,
            purpose::LEARN_NOTICE,
            // Its episode is the one of this body, day and kind; never the
            // record's number, which depends on what the well still holds.
            &[u64::from(id.0), day, u64::from(kind)],
        ) % 1_000_000;
        if roll < chance {
            news.push(step(LearnStep::Noticed { kind }));
            cross_check(ctx, (id, mind), kind, memory, news);
        }
    }
    count_at_mark(
        ctx,
        (id, body, mind),
        (kind, grave, &clues, instant),
        memory,
        news,
    );
    // Its lever, when the belief it holds now accuses what was there.
    acting::after_mark(ctx, (id, mind), (kind, &clues), memory, news);
}

/// The count of a mark (D66; lot D2, the law of the instant): the fears
/// counted, an occasion gone badly of each belief of `kind` held, of the
/// price of the pain the body feels now; holding none, what was there at
/// its `instant` held at once ([`super::fears::born_at_instant`]).
fn count_at_mark(
    ctx: &Ctx,
    (id, body, mind): (BodyId, &Body, &mut Mind),
    (kind, grave, clues, instant): (u8, u8, &[Clue], &[Clue]),
    memory: &mut Store,
    news: &mut Vec<News>,
) {
    let Ctx {
        world,
        rules,
        learning,
        now,
        ..
    } = *ctx;
    if !super::fears::on(rules) {
        return;
    }
    let will = mind.will;
    let price = u32::try_from(super::fears::pain_price(
        world,
        rules,
        body.condition().pain,
    ))
    .unwrap_or(u32::MAX);
    super::fears::occasion(
        world,
        rules,
        (id, mind, memory),
        (kind, true, price),
        |suspects| super::fears::among(suspects, clues),
        news,
    );
    let strength = acting::strength_of(learning, grave);
    if let Some(record) = super::fears::born_at_instant(
        world,
        rules,
        (id, mind, memory),
        (kind, instant, price, strength),
        news,
    ) {
        news.push(News::Learning {
            body: id,
            will,
            step: LearnStep::Believed { record },
            at: now,
        });
    }
}

/// `id` lays its latest episodes of `kind` side by side (D59), as many
/// as its will looks at: what was there each time (all but once with
/// `all_but_one_from` or more) is suspect; at most `suspects_max`, drawn
/// among more. Its belief of the problem renewed when the same, else a
/// new belief written and held in its place.
fn cross_check(
    ctx: &Ctx,
    (id, mind): (BodyId, &mut Mind),
    kind: u8,
    memory: &mut Store,
    news: &mut Vec<News>,
) {
    let will = mind.will;
    let step = |step: LearnStep| News::Learning {
        body: id,
        will,
        step,
        at: ctx.now,
    };
    let suspects = suspects_of(ctx, (id, mind), kind, memory);
    let strength = acting::strength_of(ctx.learning, gravest(ctx.learning, mind, kind));
    if suspects.is_empty() {
        news.push(step(LearnStep::SawNothing { kind }));
        return;
    }
    let today = u32::try_from(ctx.day).unwrap_or(u32::MAX);
    // One belief a cause (block 4, 15 December 2026, D59 amended): the
    // same suspects renew it; others are another cause, held beside.
    let same = mind.learner.beliefs.iter().position(|h| {
        h.kind == kind
            && matches!(memory.get(h.access.record),
                Some(Record::Belief { suspects: s, .. }) if *s == suspects)
    });
    if let Some(at) = same {
        let cycle = ctx.world.calendar().days_per_cycle();
        let h = &mut mind.learner.beliefs[at];
        h.strength = h.strength_on(ctx.learning, today, cycle).max(strength);
        (h.renewed, h.against, h.fresh) = (today, 0, true);
        news.push(step(LearnStep::Renewed {
            record: h.access.record,
            heard: false,
        }));
        return;
    }
    make_room(ctx.learning, mind, (id, kind, ctx.now), memory, news);
    let record = hold_own(mind, (id, today, kind), (suspects, strength), memory);
    news.push(step(LearnStep::Believed { record }));
}

/// Room for one more belief of `kind` in `mind` (block 4, 15 December
/// 2026: one belief a cause): a belief is born of an episode, so it holds
/// no more of a problem than the episodes it keeps of it
/// (`learning.episodes_kept`, a guard); beyond, the one renewed longest
/// ago is forgotten.
pub(super) fn make_room(
    learning: &Learning,
    mind: &mut Mind,
    (id, kind, now): (BodyId, u8, u64),
    memory: &mut Store,
    news: &mut Vec<News>,
) {
    let most = usize::try_from(learning.episodes_kept.max(1)).unwrap_or(usize::MAX);
    while mind
        .learner
        .beliefs
        .iter()
        .filter(|h| h.kind == kind)
        .count()
        >= most
    {
        let Some(at) = mind
            .learner
            .beliefs
            .iter()
            .enumerate()
            .filter(|(_, h)| h.kind == kind)
            .min_by_key(|(i, h)| (h.renewed, *i))
            .map(|(i, _)| i)
        else {
            return;
        };
        let gone = mind.learner.beliefs.remove(at);
        memory.release(gone.access.record);
        news.push(News::Learning {
            body: id,
            will: mind.will,
            step: LearnStep::Forgotten {
                record: gone.access.record,
                why: Forgot::Replaced,
            },
            at: now,
        });
    }
}

/// `id` holds on `today` its own new belief of `kind` accusing
/// `suspects` (a fear: illness is a bad thing), of `strength`: the
/// record written once. The record.
pub(super) fn hold_own(
    mind: &mut Mind,
    (id, today, kind): (BodyId, u32, u8),
    (suspects, strength): (Vec<Suspect>, u8),
    memory: &mut Store,
) -> RecordId {
    let (record, _) = memory.intern(Record::Belief {
        body: id,
        day: today,
        kind,
        sign: Sign::Fear,
        suspects,
    });
    mind.learner.beliefs.push(Held {
        kind,
        access: Access {
            record,
            by: id,
            day: today,
        },
        renewed: today,
        against: 0,
        credit: 100,
        fresh: true,
        tradition: false,
        strength,
        lesson: false,
        count: super::causes::Tally::default(),
    });
    record
}

/// The gravest of the episodes of `kind` `mind` would cross-check (D59,
/// amended 27 November 2026).
fn gravest(learning: &Learning, mind: &Mind, kind: u8) -> u8 {
    let Some(queue) = mind.learner.queue(kind) else {
        return 0;
    };
    let depth = usize::try_from(learning.depth(mind.will)).unwrap_or(usize::MAX);
    let from = queue.episodes.len().saturating_sub(depth);
    queue.episodes[from..]
        .iter()
        .map(|&(_, g)| g)
        .max()
        .unwrap_or(0)
}

/// What `id` finds was there each time in its latest episodes of `kind`
/// (D59): as many as its will looks at, all of them (all but one with
/// `all_but_one_from` or more), at most `suspects_max` drawn among more,
/// each with its kind; none when nothing was.
fn suspects_of(ctx: &Ctx, (id, mind): (BodyId, &Mind), kind: u8, memory: &Store) -> Vec<Suspect> {
    suspects_before(
        (ctx.learning, ctx.seed, ctx.day),
        (id, mind),
        (kind, u32::MAX),
        memory,
    )
}

/// [`suspects_of`] among its episodes kept before `before` alone (D59,
/// amended 29 November 2026: what a kept chance trial accuses is what the
/// body itself noticed each time it fell ill before it left, true or
/// false, never a suspect the code names).
pub(super) fn suspects_before(
    (learning, seed, day): (&Learning, u64, u64),
    (id, mind): (BodyId, &Mind),
    (kind, before): (u8, u32),
    memory: &Store,
) -> Vec<Suspect> {
    let Some(queue) = mind.learner.queue(kind) else {
        return Vec::new();
    };
    let depth = usize::try_from(learning.depth(mind.will)).unwrap_or(usize::MAX);
    let kept: Vec<&(Access, u8)> = queue
        .episodes
        .iter()
        .filter(|(a, _)| a.day < before)
        .collect();
    let from = kept.len().saturating_sub(depth);
    let mut counts: Vec<(Clue, u32)> = Vec::new();
    let mut looked = 0_u32;
    for (access, _) in kept[from..].iter().copied() {
        let Some(Record::Episode { clues, .. }) = memory.get(access.record) else {
            continue;
        };
        looked += 1;
        for &clue in clues {
            match counts.iter_mut().find(|(c, _)| *c == clue) {
                Some((_, n)) => *n += 1,
                None => counts.push((clue, 1)),
            }
        }
    }
    let need = if looked >= learning.all_but_one_from {
        looked - 1
    } else {
        looked
    };
    let mut candidates: Vec<Clue> = counts
        .into_iter()
        .filter(|&(_, n)| looked > 0 && n >= need)
        .map(|(c, _)| c)
        .collect();
    candidates.sort_unstable();
    let most = usize::try_from(learning.suspects_max)
        .unwrap_or(usize::MAX)
        .max(1);
    let mut chosen: Vec<Clue> = Vec::new();
    let mut draw = 0_u64;
    while chosen.len() < most && !candidates.is_empty() {
        let at = if candidates.len() + chosen.len() <= most {
            0
        } else {
            let roll = scatter::roll(
                seed,
                purpose::LEARN_SUSPECT,
                &[u64::from(id.0), day, u64::from(kind), draw],
            );
            draw += 1;
            usize::try_from(roll % candidates.len() as u64).unwrap_or(0)
        };
        chosen.push(candidates.remove(at));
    }
    let mut suspects: Vec<Suspect> = chosen
        .into_iter()
        .map(|clue| Suspect {
            clue,
            kind: learning.kind_of(clue.name()).unwrap_or(u8::MAX),
        })
        .collect();
    suspects.sort_unstable();
    suspects
}

/// What `body`, lost in the dark at `here`, perceived of its walk home
/// (1 December 2026): its own senses and its memory of the set-off only,
/// each circumstance its content names once. Then, of them, what its
/// senses read now, at the instant (lot D2): not what it remembers of its
/// setting off.
pub(super) fn perceive_lost(
    world: &World,
    rules: &Content,
    lost: &crate::content::Lost,
    (body, here): (&Body, crate::Pos),
    (set_off, day): (SetOff, u64),
) -> (Vec<Clue>, Vec<Clue>) {
    let mut clues = Vec::with_capacity(lost.clues.len());
    let mut now = Vec::new();
    for (name, _) in &lost.clues {
        let (clue, read_now) = match name.as_str() {
            "set_off_light" => (Some(Clue::SetOffLight(set_off.light)), false),
            "walk" => (Some(Clue::Walk(u8::from(set_off.far))), false),
            "woods" => (set_off.woods.then_some(Clue::Woods), false),
            "moon" => (world.moon_lights(rules).then_some(Clue::Moon), true),
            "alone" => (
                super::sees_nobody(world, rules, (body.id(), here)).then_some(Clue::Alone),
                true,
            ),
            "loaded" => {
                let can = u64::from(body.capacity_g(&rules.movement));
                let loaded = can > 0
                    && u64::from(body.load_g()) * 100 >= can * u64::from(lost.loaded_percent);
                (loaded.then_some(Clue::Loaded), true)
            }
            "season" => (Some(Clue::Season(season_of_day(world, day))), true),
            _ => (None, false),
        };
        if read_now {
            now.extend(clue);
        }
        clues.extend(clue);
    }
    (clues, now)
}

/// `id`, lost in the dark (1 December 2026), lives a mark of the problem
/// its content names: the episode of what it perceived of its walk home
/// written once, as its own (the illness's chain from there: noticing,
/// cross-checking, telling). Nothing when the content's `learning.lost`
/// is absent.
pub(super) fn lost_mark(
    world: &World,
    rules: &Content,
    seed: u64,
    (id, body, mind): (BodyId, &Body, &mut Mind),
    (set_off, memory, news): (SetOff, &mut Store, &mut Vec<News>),
) {
    let Some(learning) = &rules.needs.learning else {
        return;
    };
    let Some(lost) = &learning.lost else {
        return;
    };
    let Some(kind) = rules.needs.problems.kind_of(&lost.problem) else {
        return;
    };
    let day = today(world);
    let (clues, now) = perceive_lost(world, rules, lost, (body, body.pos()), (set_off, day));
    let today = u32::try_from(day).unwrap_or(u32::MAX);
    mind.learner.lost_day = Some(today);
    let (record, _) = memory.intern(Record::Episode {
        body: id,
        day: today,
        kind,
        clues,
    });
    let ctx = Ctx {
        world,
        rules,
        learning,
        seed,
        day,
        now: world.tick().0,
    };
    let access = Access {
        record,
        by: id,
        day: today,
    };
    // A walk ended in the dark gone badly: an occasion of the fear of the
    // dark (P), in the circumstances its belief accuses if they are among
    // what it perceived ([`mark`]).
    mark(
        &ctx,
        (id, body, mind),
        (kind, access, 1, GRAVE_OWN),
        &now,
        memory,
        news,
    );
}

/// `id` let go of `gone` without a burn (block 4, 15 December 2026, D59
/// and D66 amended): an occasion of its burn gone well, done for each
/// belief of it that accuses the thing as it is now, not done for the
/// others. A burn's count without it held only its bad occasions, and no
/// contrast could be read (Rescorla 1968): a thing held without harm is
/// what clears it. Simplified, said: the occasion is the holding, from
/// taking to letting go, whatever its length. Nothing without a belief
/// of the burn or without the count.
fn hand_let_go(
    world: &World,
    rules: &Content,
    (id, mind, gone): (BodyId, &mut Mind, crate::ItemId),
    memory: &Store,
    news: &mut Vec<News>,
) {
    let Some(kind) = rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.burn.as_ref())
        .and_then(|b| rules.needs.problems.kind_of(&b.problem))
    else {
        return;
    };
    if !mind.learner.beliefs.iter().any(|h| h.kind == kind) {
        return;
    }
    let Some(held) = world
        .item(gone)
        .and_then(|t| super::handwork::kind_of(world, rules, t))
    else {
        return;
    };
    let clues = [Clue::Held(held)];
    super::fears::occasion(
        world,
        rules,
        (id, mind, memory),
        (kind, false, 0),
        |suspects| super::fears::among(suspects, &clues),
        news,
    );
}

/// `id` was burnt (2 December 2026, the fire lived): a mark of the
/// problem its content's `learning.burn` names, as getting lost in the
/// dark is ([`lost_mark`]): the episode of what it perceived then, written
/// once as its own: the kind of thing it held when its hand was burnt (as
/// its hands name it, glowing), something burning under its feet, its
/// sleep, the season. Then the chain of every mark: noticing,
/// cross-checking, a belief told at the fire and taken. Its lever
/// (`avoid`, block 2, lot L3, round 3, 13 December 2026): each belief of
/// the burn it holds counts the burn by D66, an occasion gone badly in the
/// circumstances it accuses if they are among what it perceived, as the
/// fears of the night do ([`super::fears::occasion`]); a tile it sees
/// burning then carries that learnt cost where it chooses to stand or step
/// ([`super::fears::underfoot_cost`]). Nothing when the content's
/// `learning.burn` is absent.
pub(super) fn burn_mark(
    world: &World,
    rules: &Content,
    seed: u64,
    (id, body, mind): (BodyId, &Body, &mut Mind),
    (held, under, asleep): (Option<crate::ItemId>, bool, bool),
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    let Some(learning) = &rules.needs.learning else {
        return;
    };
    let Some(burn) = &learning.burn else {
        return;
    };
    let Some(kind) = rules.needs.problems.kind_of(&burn.problem) else {
        return;
    };
    let day = today(world);
    let mut clues = Vec::with_capacity(burn.clues.len());
    for (name, _) in &burn.clues {
        let clue = match name.as_str() {
            "held" => held
                .and_then(|h| world.item(h))
                .and_then(|t| super::handwork::kind_of(world, rules, t))
                .map(Clue::Held),
            "underfoot" => under.then_some(Clue::Underfoot),
            "asleep" => asleep.then_some(Clue::Asleep),
            "season" => Some(Clue::Season(season_of_day(world, day))),
            _ => None,
        };
        clues.extend(clue);
    }
    let today = u32::try_from(day).unwrap_or(u32::MAX);
    let (record, _) = memory.intern(Record::Episode {
        body: id,
        day: today,
        kind,
        clues: clues.clone(),
    });
    let ctx = Ctx {
        world,
        rules,
        learning,
        seed,
        day,
        now: world.tick().0,
    };
    let access = Access {
        record,
        by: id,
        day: today,
    };
    // The burn lived: an occasion gone badly of each belief of it held,
    // and what was there at its instant (all it perceived of it is read
    // at that minute) ([`mark`]).
    mark(
        &ctx,
        (id, body, mind),
        (kind, access, 1, GRAVE_OWN),
        &clues,
        memory,
        news,
    );
}

/// The scene of a body killed by a beast (5 December 2026), each
/// circumstance the content's `learning.beast` notes, read at the death
/// from the place it lies: whether it lay alone (nobody in sight of it),
/// under trees, the moon, the season. Read once: the scene is the same to
/// every seer. « Far from its camp » is not the scene's: the slot of
/// `walk` holds its place in the content's order, and each seer judges
/// it from its own camp ([`seer_reads`]).
pub(super) fn perceive_beast(
    world: &World,
    rules: &Content,
    (dead, at): (BodyId, crate::Pos),
) -> Vec<Clue> {
    let Some(learning) = &rules.needs.learning else {
        return Vec::new();
    };
    let Some(beast) = &learning.beast else {
        return Vec::new();
    };
    let day = today(world);
    let mut clues = Vec::with_capacity(beast.clues.len());
    for (name, _) in &beast.clues {
        let clue = match name.as_str() {
            "alone" => super::sees_nobody(world, rules, (dead, at)).then_some(Clue::Alone),
            // Its seer's own ([`seer_reads`]).
            "walk" => Some(Clue::Walk(0)),
            "woods" => {
                (world.map().get(at) == Some(crate::map::Terrain::Forest)).then_some(Clue::Woods)
            }
            "moon" => world.moon_lights(rules).then_some(Clue::Moon),
            "season" => Some(Clue::Season(season_of_day(world, day))),
            _ => None,
        };
        clues.extend(clue);
    }
    clues
}

/// What `body` reads of a body a beast killed, lying at `at`: the scene
/// ([`perceive_beast`]), and « far from its camp » judged by itself, from
/// its own camp, as it weighs a night out
/// ([`super::weigh::night_far`]): its walk home from the body, at its
/// pace, is `lost.far_minutes` or more (C3 of the inventory of whispers,
/// 6 December 2026: before, read once from the world's nearest
/// campement fire at the dead's pace, the same for every seer, even of a
/// camp it never saw).
pub(super) fn seer_reads(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    at: crate::Pos,
    scene: &[Clue],
) -> Vec<Clue> {
    scene
        .iter()
        .map(|&clue| match clue {
            Clue::Walk(_) => Clue::Walk(u8::from(super::weigh::night_far(
                world,
                rules,
                (body, at, mind.ways.home),
                mind,
            ))),
            clue => clue,
        })
        .collect()
}

/// `id` comes upon a body a beast killed (5 December 2026): a mark of the
/// problem its content's `learning.beast` names, the episode of what it
/// reads of that death (`clues`, [`seer_reads`]), of a death's
/// gravity. Then the chain of every mark: noticing, cross-checking, a
/// belief told at the fire and taken; its weight is the one weighing's
/// risk of a night out ([`super::weigh::night_out_risk`]). Nothing when
/// the content's `learning.beast` is absent.
pub(super) fn beast_mark(
    world: &World,
    rules: &Content,
    seed: u64,
    (id, body, mind): (BodyId, &Body, &mut Mind),
    clues: Vec<Clue>,
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    let Some(learning) = &rules.needs.learning else {
        return;
    };
    let Some(beast) = &learning.beast else {
        return;
    };
    let Some(kind) = rules.needs.problems.kind_of(&beast.problem) else {
        return;
    };
    let day = today(world);
    let today = u32::try_from(day).unwrap_or(u32::MAX);
    let (record, _) = memory.intern(Record::Episode {
        body: id,
        day: today,
        kind,
        clues,
    });
    let clues = match memory.get(record) {
        Some(Record::Episode { clues, .. }) => clues.clone(),
        _ => Vec::new(),
    };
    let ctx = Ctx {
        world,
        rules,
        learning,
        seed,
        day,
        now: world.tick().0,
    };
    let access = Access {
        record,
        by: id,
        day: today,
    };
    // A night out gone badly, seen: an occasion of the fear of the beasts
    // (P), read on the scene, all of it read at the instant it sees it
    // ([`mark`]).
    mark(
        &ctx,
        (id, body, mind),
        (kind, access, 1, GRAVE_DEATH),
        &clues,
        memory,
        news,
    );
}

/// The oral tradition (5 December 2026; the project lead, 1 December: the
/// start kit passes « by tradition, following elders, or living it »):
/// of `beliefs`, those held at the learning's `retold_from_strength` or
/// more as held now, whatever their source, the strongest first, at most
/// `slots`, none told already tonight (`recalled`) nor the same problem
/// and suspects told by another at this fire (`retold`), both noted.
/// None without the tradition.
fn retold_tonight(
    (learning, dawn32, cycle): (&Learning, u32, u32),
    (beliefs, memory): (&[Held], &Store),
    (recalled, retold): (&mut Vec<RecordId>, &mut Vec<(u8, Vec<Suspect>)>),
    slots: usize,
) -> Vec<Held> {
    let Some(from) = learning.retold_from_strength else {
        return Vec::new();
    };
    let mut strong: Vec<Held> = beliefs
        .iter()
        .filter(|h| {
            u32::from(h.strength_on(learning, dawn32, cycle)) >= from
                && !recalled.contains(&h.access.record)
        })
        .copied()
        .collect();
    strong.sort_by_key(|h| std::cmp::Reverse(h.strength_on(learning, dawn32, cycle)));
    let mut told = Vec::new();
    for held in strong {
        if told.len() >= slots {
            break;
        }
        let Some(Record::Belief { kind, suspects, .. }) = memory.get(held.access.record) else {
            continue;
        };
        let tale = (*kind, suspects.clone());
        if retold.contains(&tale) {
            continue;
        }
        retold.push(tale);
        recalled.push(held.access.record);
        told.push(held);
    }
    told
}

/// The credit a listener needs in a teller to take a belief of `kind`
/// (D59): `copy_credit` when it carries the problem or is a child (the
/// tradition); none otherwise, but for getting lost in the dark (the
/// project lead, 1 December 2026: "on l'a dit oralement") and a death by a
/// beast (5 December 2026): a grown listener who never lived it takes it
/// believing its teller more (`lost.unlived_copy_credit`,
/// `beast.unlived_copy_credit`).
fn copy_needed(
    rules: &Content,
    learning: &Learning,
    kind: u8,
    (carries, child): (bool, bool),
) -> Option<u32> {
    if carries || child {
        return Some(learning.copy_credit);
    }
    let lost = learning
        .lost
        .as_ref()
        .map(|l| (l.problem.as_str(), l.unlived_copy_credit));
    let beast = learning
        .beast
        .as_ref()
        .map(|b| (b.problem.as_str(), b.unlived_copy_credit));
    lost.into_iter()
        .chain(beast)
        .find(|&(problem, _)| rules.needs.problems.kind_of(problem) == Some(kind))
        .map(|(_, credit)| credit.max(learning.copy_credit))
}

/// Whether `body`, with `mind`, is young to its parents (D69, step 3):
/// with the dependence count deciding, an infant or one that depends on
/// others; `None` without the count (the written age then).
fn young_by_count(world: &World, rules: &Content, body: &Body, mind: &Mind) -> Option<bool> {
    rules
        .needs
        .dependence
        .decides()
        .then(|| world.is_infant(body, rules) || mind.dependence.depends(&rules.needs.dependence))
}

/// Whether `body` believes as a child, without having lived (the
/// tradition): one that lives by another's voice (D69, step 3); without
/// the dependence count, under `child_years`.
fn believes_as_child(
    world: &World,
    (rules, learning): (&Content, &Learning),
    body: &Body,
    mind: &Mind,
) -> bool {
    let child_milli = u64::from(learning.child_years) * 1000;
    super::voiced_by_other(world, rules, (body, mind), false, child_milli)
}

/// The kin relation of the sick `sick` to `seer` (D59): its weight in
/// the draw, 0 when not a kin. A young child of the seer's weighs
/// `child_times`: `young`, one that depends on others by its dependence
/// count (D69, step 3), else under sixteen; its spouse and its parent,
/// once.
pub(super) fn kin_times(
    world: &World,
    learning: &Learning,
    sick: &Body,
    (seer, young): (BodyId, Option<bool>),
) -> u32 {
    let parent_of_sick = sick.mother() == Some(seer) || sick.father() == Some(seer);
    if parent_of_sick && young.unwrap_or_else(|| world.age_milli(sick) < 16_000) {
        return learning.child_times.max(1);
    }
    if sick.spouse() == Some(seer) {
        return 1;
    }
    let seer_child_of_sick = world
        .body(seer)
        .is_some_and(|b| b.mother() == Some(sick.id()) || b.father() == Some(sick.id()));
    u32::from(seer_child_of_sick)
}

impl Brains {
    /// The tick's events, for learning (D59): what each ate and where it
    /// drank, and who fell ill: a mark.
    pub(super) fn learn_events(&mut self, events: &[Event], world: &World, rules: &Content) {
        let Some(learning) = &rules.needs.learning else {
            return;
        };
        let started = Instant::now();
        let side = place_side(rules);
        // The things that burnt a hand this tick: let go of, not well.
        let burnt: Vec<(BodyId, crate::ItemId)> = events
            .iter()
            .filter_map(|e| match e {
                Event::Burnt {
                    body,
                    held: Some(h),
                    ..
                } => Some((*body, *h)),
                _ => None,
            })
            .collect();
        for event in events {
            match event {
                Event::BodyHolds { body, item } => {
                    let Some(mind) = self.minds.get_mut(body) else {
                        continue;
                    };
                    let before = std::mem::replace(&mut mind.learner.in_hand, *item);
                    if let Some(gone) = before
                        && before != *item
                        && !burnt.contains(&(*body, gone))
                    {
                        hand_let_go(
                            world,
                            rules,
                            (*body, mind, gone),
                            &self.memory,
                            &mut self.news,
                        );
                    }
                }
                Event::BodyAte {
                    body,
                    material,
                    grams,
                    ..
                } => {
                    let (Some(mind), Some(m)) =
                        (self.minds.get_mut(body), material_index(rules, material))
                    else {
                        continue;
                    };
                    let ate = &mut mind.learner.ate_today;
                    match ate.iter_mut().find(|(k, _)| *k == m) {
                        Some((_, g)) => *g = g.saturating_add(*grams),
                        None => ate.push((m, *grams)),
                    }
                }
                Event::BodyDrank { body, at } => {
                    if let Some(mind) = self.minds.get_mut(body) {
                        mind.learner.drank = Some(place_of(*at, side));
                    }
                }
                Event::WaterFilled { body, hollow, .. } => {
                    if let Some(mind) = self.minds.get_mut(body) {
                        let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
                        let filled = &mut mind.learner.filled;
                        if !filled.iter().any(|(h, _)| h == hollow) {
                            if filled.len() >= KEPT_HOLLOWS {
                                filled.remove(0);
                            }
                            filled.push((*hollow, day));
                        }
                    }
                }
                Event::DrankFrom { body, hollow, .. } => {
                    if let Some(mind) = self.minds.get_mut(body) {
                        let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
                        let l = &mut mind.learner;
                        let kind = l
                            .filled
                            .iter()
                            .find(|(h, _)| h == hollow)
                            .map_or(0, |&(_, d)| if day.saturating_sub(d) < 2 { 1 } else { 2 });
                        l.kept_drunk[kind] = Some(day);
                    }
                }
                Event::FellIll { body, ailment, .. } => {
                    self.fell_ill(world, rules, learning, *body, *ailment);
                }
                Event::Burnt {
                    body,
                    held,
                    under,
                    asleep,
                    ..
                } => {
                    let seed = self.seed;
                    let (Some(mind), Some(b)) = (self.minds.get_mut(body), world.body(*body))
                    else {
                        continue;
                    };
                    burn_mark(
                        world,
                        rules,
                        seed,
                        (*body, b, mind),
                        (*held, *under, *asleep),
                        (&mut self.memory, &mut self.news),
                    );
                }
                Event::IllnessEnded {
                    body,
                    ailment,
                    died: true,
                    ..
                } => {
                    if let Some(kind) = kind_of(rules, learning, *ailment) {
                        self.mourn(world, learning, *body, kind);
                    }
                }
                _ => {}
            }
        }
        self.learning_nanos += elapsed_nanos(started);
    }

    /// `id` fell ill of `ailment` (D59): the episode written, a mark.
    fn fell_ill(
        &mut self,
        world: &World,
        rules: &Content,
        learning: &Learning,
        id: BodyId,
        ailment: Ailment,
    ) {
        let Some(kind) = kind_of(rules, learning, ailment) else {
            return;
        };
        let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
            return;
        };
        let day = today(world);
        let clues = perceive(world, rules, learning, mind, day);
        let today = u32::try_from(day).unwrap_or(u32::MAX);
        let (record, _) = self.memory.intern(Record::Episode {
            body: id,
            day: today,
            kind,
            clues,
        });
        let ctx = Ctx {
            world,
            rules,
            learning,
            seed: self.seed,
            day,
            now: world.tick().0,
        };
        let access = Access {
            record,
            by: id,
            day: today,
        };
        acting::perceived(learning, mind, (kind, day, record));
        // What it perceived is its memory (last night's camp and fire,
        // yesterday's meal, its last drink): nothing of the instant.
        mark(
            &ctx,
            (id, body, mind),
            (kind, access, 1, GRAVE_OWN),
            &[],
            &mut self.memory,
            &mut self.news,
        );
    }

    /// `id`, a founder, holds the starting memory's beliefs its age
    /// reaches (the content's `learning.starting`; the project lead, 1
    /// December 2026: "Tous les adultes devraient l'avoir, ce savoir…
    /// on veut qu'il l'ait appris"): each the same record a belief come to
    /// by learning leaves, held as told by the tradition of the world
    /// before, its strength drawn for it between the content's two, dated
    /// today; nothing to tell until a mark renews it. Never called for a
    /// body born in the world: it takes it at the fire, follows, or lives
    /// it. It remembers too the absences of the world before
    /// (`search.starting`, 7 December 2026).
    pub fn start_beliefs(&mut self, world: &World, rules: &Content, id: BodyId) {
        self.start_absences(world, rules, id);
        let Some(learning) = &rules.needs.learning else {
            return;
        };
        let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
            return;
        };
        let day = today_u32(world);
        for (i, start) in learning.starting.iter().enumerate() {
            let Some(kind) = rules.needs.problems.kind_of(&start.problem) else {
                continue;
            };
            if world.age_milli(body) < u64::from(start.from_years) * 1000 {
                continue;
            }
            let mut suspects: Vec<Suspect> = start
                .suspects
                .iter()
                .filter_map(|(name, value)| {
                    let clue = Clue::parse(name, value)?;
                    Some(Suspect {
                        clue,
                        kind: learning.kind_of(name).unwrap_or(u8::MAX),
                    })
                })
                .collect();
            suspects.sort_unstable();
            // One belief a cause (block 4, 15 December 2026): a belief of
            // the kit it holds already, the same cause, is not given again.
            if mind.learner.beliefs.iter().any(|h| {
                h.kind == kind
                    && matches!(self.memory.get(h.access.record),
                        Some(Record::Belief { suspects: s, .. }) if *s == suspects)
            }) {
                continue;
            }
            let (low, high) = start.strength;
            let span = u64::from(high.saturating_sub(low)) + 1;
            let drawn = u64::from(low)
                + scatter::roll(
                    self.seed,
                    purpose::LEARN_START,
                    &[u64::from(id.0), u64::try_from(i).unwrap_or(u64::MAX)],
                ) % span;
            let (record, _) = self.memory.intern(Record::Belief {
                body: id,
                day,
                kind,
                sign: Sign::Fear,
                suspects,
            });
            mind.learner.beliefs.push(Held {
                kind,
                access: Access {
                    record,
                    by: id,
                    day,
                },
                renewed: day,
                against: 0,
                credit: 100,
                fresh: false,
                tradition: true,
                strength: u8::try_from(drawn.min(100)).unwrap_or(100),
                lesson: false,
                // The tradition's count of a fear of the night (P).
                count: start
                    .count
                    .filter(|_| super::fears::night_kind(rules, kind).is_some())
                    .map(|c| super::fears::tradition(rules, c))
                    .unwrap_or_default(),
            });
            self.news.push(News::Learning {
                body: id,
                will: mind.will,
                step: LearnStep::Started { record },
                at: world.tick().0,
            });
        }
    }

    /// The dawn's learning (D59), before the fire's other parts: what
    /// each ate yesterday rolled, the beliefs and episodes of the faded
    /// let go; then at each fire, the nights slept there counted, the
    /// crowd and the sick seen, the kin seen sick marked, and the beliefs
    /// told and taken.
    pub(super) fn learn_at_dawn(
        &mut self,
        world: &World,
        rules: &Content,
        (circles, camps): (Circles<'_>, Circles<'_>),
    ) {
        let Some(learning) = &rules.needs.learning else {
            return;
        };
        let started = Instant::now();
        // Who slept at its camp tonight (the fake fire's presence, D64,
        // provisional): the nights counted at home and the trials judged.
        let at_camp: BTreeSet<BodyId> = camps.iter().flat_map(|(_, p)| p.iter().copied()).collect();
        let cycle = world.calendar().days_per_cycle();
        let dawn = today(world);
        let dawn32 = u32::try_from(dawn).unwrap_or(u32::MAX);
        let (_, total) = learning.belief_days(cycle);
        let now = world.tick().0;
        for (&id, mind) in &mut self.minds {
            let mut eaten = None::<(u16, u32)>;
            for &(m, g) in &mind.learner.ate_today {
                if eaten.is_none_or(|(_, best)| g > best) {
                    eaten = Some((m, g));
                }
            }
            mind.learner.ate_yesterday = eaten.map(|(m, _)| m);
            mind.learner.ate_today.clear();
            mind.learner.fire_size = 1;
            let will = mind.will;
            let learner = &mut mind.learner;
            let memory = &mut self.memory;
            let news = &mut self.news;
            // A belief not renewed in its seasons fades; one whose count
            // shows the bad as often without its cause as with it falls
            // (block 4, 15 December 2026, D59 and D66 amended: D66's fall
            // law, Rescorla's contrast, weighed at the night's end as D66
            // weighs a deed's count), with the count kept.
            let counted = super::fears::on(rules);
            learner.beliefs.retain(|h| {
                let why = if dawn32.saturating_sub(h.renewed) >= total {
                    Forgot::Faded
                } else if counted && super::fears::cleared(rules, &h.count) {
                    Forgot::Countered
                } else {
                    return true;
                };
                memory.release(h.access.record);
                news.push(News::Learning {
                    body: id,
                    will,
                    step: LearnStep::Forgotten {
                        record: h.access.record,
                        why,
                    },
                    at: now,
                });
                false
            });
            let kinds: Vec<u8> = mind.learner.queues.iter().map(|q| q.kind).collect();
            for kind in kinds {
                if carries_fresh(rules, cycle, mind, kind, dawn) {
                    continue;
                }
                if let Some(at) = mind.learner.queues.iter().position(|q| q.kind == kind) {
                    for (access, _) in mind.learner.queues.remove(at).episodes {
                        self.memory.release(access.record);
                    }
                }
            }
        }
        let side = place_side(rules);
        for (_, present) in circles {
            for id in present {
                // The crowd it lay among: itself and whom it heard (F1).
                let crowd = u32::try_from(self.ears.of(*id).len() + 1).unwrap_or(u32::MAX);
                let at_home = at_camp.contains(id);
                if let Some(mind) = self.minds.get_mut(id) {
                    // Its camp as it knows it: the place of its own home,
                    // when it slept at its camp.
                    let key = place_of(mind.home_at_dusk, side);
                    let l = &mut mind.learner;
                    if at_home {
                        l.camp = Some(match l.camp {
                            Some((k, n)) if k == key => (k, n.saturating_add(1)),
                            _ => (key, 1),
                        });
                    }
                    l.fire_size = crowd;
                }
            }
            self.see_sick(world, rules, learning, present);
            if present.len() >= 2 && rules.needs.fire.on() {
                self.tell_beliefs(world, rules, learning, present);
            }
        }
        if rules.needs.fire.on() {
            self.tell_children_by(world, rules, learning, circles);
        }
        self.hear_coughs(world, learning, dawn32);
        self.act_at_dawn(world, rules, learning, camps);
        self.learning_nanos += elapsed_nanos(started);
    }

    /// At dawn, the coughs of the night (D68, amended 3 December 2026):
    /// each body that lay within `cough_heard_tiles` of one who coughs
    /// heard it, wherever it slept. A cough, not an illness: what it means
    /// is the episodes' to tell.
    fn hear_coughs(&mut self, world: &World, learning: &Learning, dawn: u32) {
        let near = i32::try_from(learning.cough_heard_tiles).unwrap_or(0);
        if near == 0 {
            return;
        }
        let coughers: Vec<(BodyId, crate::Pos)> = world
            .bodies()
            .iter()
            .filter(|b| {
                b.condition()
                    .sick
                    .is_some_and(|s| s.symptoms().contains(&crate::Symptom::Coughs))
            })
            .map(|b| (b.id(), b.pos()))
            .collect();
        if coughers.is_empty() {
            return;
        }
        for (id, mind) in &mut self.minds {
            let Some(at) = world.body(*id).map(Body::pos) else {
                continue;
            };
            if coughers
                .iter()
                .any(|&(c, p)| c != *id && (p.x - at.x).abs() <= near && (p.y - at.y).abs() <= near)
            {
                mind.learner.cough_heard = Some(dawn);
            }
        }
    }

    /// At a fire at dawn (D59): who is sick there is seen by the others,
    /// the infants its present carry too (not in the fire's circle, but
    /// in their carrier's arms: the lead, 27 November 2026); a kin who
    /// sees it lives a mark and keeps an episode of its own, of what its
    /// own body perceived, as seen; a mate who carries the same problem
    /// keeps that episode alone. Once an illness: seen again at the next
    /// dawns, nothing more (amended 1 December 2026, the project lead:
    /// seeing a kin sick is not living its illness; before, the seer took
    /// the sick's own episode, its meals, waters and nights).
    fn see_sick(
        &mut self,
        world: &World,
        rules: &Content,
        learning: &Learning,
        present: &[BodyId],
    ) {
        let dawn = today(world);
        let dawn32 = u32::try_from(dawn).unwrap_or(u32::MAX);
        let cycle = world.calendar().days_per_cycle();
        let carried = present
            .iter()
            .filter_map(|id| self.carried.get(id))
            .flatten();
        let sick: Vec<(BodyId, Ailment)> = present
            .iter()
            .chain(carried)
            .filter_map(|&id| {
                // Its signs, never its ailment (D68, amended 3 December
                // 2026): a cough read as the chest, a vomit as the belly.
                let sign = world
                    .body(id)?
                    .condition()
                    .sick?
                    .symptoms()
                    .first()
                    .copied()?;
                Some((id, sign.felt_in()))
            })
            .collect();
        if sick.is_empty() {
            return;
        }
        for &id in present {
            if sick.iter().any(|&(s, _)| s != id)
                && let Some(mind) = self.minds.get_mut(&id)
            {
                mind.learner.sick_seen = Some(dawn32);
            }
        }
        let ctx = Ctx {
            world,
            rules,
            learning,
            seed: self.seed,
            day: dawn,
            now: world.tick().0,
        };
        for &(s, ailment) in &sick {
            let Some(kind) = kind_of(rules, learning, ailment) else {
                continue;
            };
            let (Some(sick_body), Some(sick_mind)) = (world.body(s), self.minds.get(&s)) else {
                continue;
            };
            // Its episode of this ailment: its last of the problem, its own.
            let Some((episode, since)) = sick_mind
                .learner
                .queue(kind)
                .and_then(|q| q.episodes.last())
                .filter(|(a, _)| a.by == s)
                .map(|(a, _)| (a.record, a.day))
            else {
                continue;
            };
            let young = young_by_count(world, rules, sick_body, sick_mind);
            for &seer in present.iter().filter(|&&b| b != s) {
                let times = kin_times(world, learning, sick_body, (seer, young));
                let (Some(mind), Some(body)) = (self.minds.get_mut(&seer), world.body(seer)) else {
                    continue;
                };
                // The sick's illness seen: one ill perceived, however many
                // dawns it is seen.
                acting::perceived(learning, mind, (kind, dawn, episode));
                if mind.learner.saw_sick(kind, s, since) {
                    continue;
                }
                if times == 0 && !carries_fresh(rules, cycle, mind, kind, dawn) {
                    continue;
                }
                // Its own episode of what its own body perceived (amended
                // 1 December 2026, the project lead: seeing is not living
                // it): its camp, its nights, the season, a kin sick at its
                // fire; never the sick's meals, waters and nights.
                let clues = perceive(world, rules, learning, mind, dawn);
                let (record, _) = self.memory.intern(Record::Episode {
                    body: seer,
                    day: dawn32,
                    kind,
                    clues,
                });
                let access = Access {
                    record,
                    by: s,
                    day: dawn32,
                };
                if times > 0 {
                    mark(
                        &ctx,
                        (seer, body, mind),
                        (kind, access, times, GRAVE_SEEN),
                        &[],
                        &mut self.memory,
                        &mut self.news,
                    );
                } else {
                    mind.learner.keep_episode(
                        kind,
                        (access, GRAVE_SEEN),
                        learning.episodes_kept,
                        &mut self.memory,
                    );
                }
            }
        }
    }

    /// At a fire at dawn (D59): each present tells its fresh beliefs, at
    /// most `told_per_night`; each other present who carries the same
    /// problem, or is a child, takes one it believes the teller enough
    /// for (`copy_credit`, half after its whole seasons), unless it holds
    /// its own of that problem or one believed more; hearing the same
    /// belief renews it when it is news ([`Brains::hear_belief`]).
    pub(super) fn tell_beliefs(
        &mut self,
        world: &World,
        rules: &Content,
        learning: &Learning,
        present: &[BodyId],
    ) {
        self.tell(world, (rules, learning), present, None);
    }

    /// A parent tells its children lying by it (D59, amended 2 December
    /// 2026), out of a circle they share: what it would tell at its fire,
    /// by the same credit. Children learn first from their parents
    /// (vertical transmission), wherever the family sleeps: a child out
    /// with its mother learnt nothing from her before. At dawn, for the
    /// night that closed: a child past infancy that depends on others by its count (D69, step 3; without the count, under `child_years`), a
    /// living parent lying within the fire's reach of it
    /// (`trials.imitate_tiles`), neither asleep when the night fell (the
    /// tales are told in the evening, D55 amended that day). Only the
    /// parent tells; only beliefs (D55's places and ways stay the
    /// circle's).
    fn tell_children_by(
        &mut self,
        world: &World,
        rules: &Content,
        learning: &Learning,
        circles: &[(crate::Pos, Vec<BodyId>)],
    ) {
        let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
        let child_milli = u64::from(learning.child_years) * 1000;
        let circle_of: BTreeMap<BodyId, usize> = circles
            .iter()
            .enumerate()
            .flat_map(|(i, (_, present))| present.iter().map(move |&id| (id, i)))
            .collect();
        let slept = |id: BodyId| self.evening.as_ref().is_some_and(|e| e.contains(&id));
        let awake = |b: &Body| {
            b.condition().vitality.points() > 0
                && !world.is_infant(b, rules)
                && self.minds.contains_key(&b.id())
                && !slept(b.id())
        };
        let mut by: BTreeMap<BodyId, Vec<BodyId>> = BTreeMap::new();
        for child in world.bodies() {
            let counted = rules.needs.dependence.decides();
            if (!counted && world.age_milli(child) >= child_milli) || !awake(child) {
                continue;
            }
            // A child: with the dependence count deciding, one that depends
            // on others (D69, step 3); else under `child_years`.
            if counted
                && self
                    .minds
                    .get(&child.id())
                    .is_none_or(|m| !m.dependence.depends(&rules.needs.dependence))
            {
                continue;
            }
            for parent in [child.mother(), child.father()].into_iter().flatten() {
                let Some(p) = world.body(parent).filter(|p| awake(p)) else {
                    continue;
                };
                let shared = circle_of
                    .get(&child.id())
                    .is_some_and(|c| circle_of.get(&parent) == Some(c));
                if !shared && super::within(p.pos(), child.pos(), reach) {
                    by.entry(parent).or_default().push(child.id());
                }
            }
        }
        for (parent, children) in by {
            let present: Vec<BodyId> = std::iter::once(parent).chain(children).collect();
            self.tell(world, (rules, learning), &present, Some(parent));
        }
    }

    /// The problems the evening's situation recalls among `present` (D59,
    /// amended 2 December 2026): what all there see, never a hidden
    /// number. A sick one there, in the circle or in its carrier's arms,
    /// recalls its ailment's problem; one back from a night lost in the
    /// dark (lost the night before last or last night) recalls the dark;
    /// one grieving a kin's death of a problem learnt since the last dawn
    /// recalls that problem.
    fn cues(
        &self,
        world: &World,
        (rules, learning): (&Content, &Learning),
        present: &[BodyId],
        dawn: u32,
    ) -> Vec<u8> {
        let mut cues = Vec::new();
        let carried = present
            .iter()
            .filter_map(|id| self.carried.get(id))
            .flatten();
        for id in present.iter().chain(carried) {
            if let Some(kind) = world
                .body(*id)
                .and_then(|b| b.condition().sick?.symptoms().first().copied())
                .and_then(|sign| kind_of(rules, learning, sign.felt_in()))
            {
                cues.push(kind);
            }
        }
        let lost = learning
            .lost
            .as_ref()
            .and_then(|l| rules.needs.problems.kind_of(&l.problem));
        for id in present {
            let Some(l) = self.minds.get(id).map(|m| &m.learner) else {
                continue;
            };
            if let Some(kind) = lost
                && l.lost_day.is_some_and(|d| d.saturating_add(2) >= dawn)
            {
                cues.push(kind);
            }
            if let Some((day, kind)) = l.mourned
                && day.saturating_add(1) >= dawn
            {
                cues.push(kind);
            }
        }
        cues
    }

    /// The tellings of [`Brains::tell_beliefs`] among `present`: each
    /// tells, or `parent` alone to its children lying by it.
    fn tell(
        &mut self,
        world: &World,
        (rules, learning): (&Content, &Learning),
        present: &[BodyId],
        parent: Option<BodyId>,
    ) {
        let away = parent.is_some();
        let dawn = today(world);
        let dawn32 = u32::try_from(dawn).unwrap_or(u32::MAX);
        let cycle = world.calendar().days_per_cycle();
        let (whole, _) = learning.belief_days(cycle);
        let now = world.tick().0;
        let most = usize::try_from(learning.told_per_night).unwrap_or(usize::MAX);
        let cues = self.cues(world, (rules, learning), present, dawn32);
        // Who tells what: the teller, its will, the belief and its age,
        // and whether it is told again; a belief told again once a night
        // there, by the first who holds it.
        let mut tellings: Vec<(BodyId, u8, Held, bool)> = Vec::new();
        let mut recalled: Vec<RecordId> = Vec::new();
        let mut retold: Vec<(u8, Vec<Suspect>)> = Vec::new();
        for &id in present {
            // At the talk, one with nobody within earshot tells nothing
            // (F1); a parent tells its children by it.
            if parent.is_some_and(|p| p != id) || parent.is_none() && self.ears.of(id).is_empty() {
                continue;
            }
            let Some(mind) = self.minds.get_mut(&id) else {
                continue;
            };
            let will = mind.will;
            let mut slots = most;
            for held in mind
                .learner
                .beliefs
                .iter_mut()
                .filter(|h| h.fresh)
                .take(most)
            {
                tellings.push((id, will, *held, false));
                recalled.push(held.access.record);
                (held.fresh, held.lesson) = (false, false);
                slots -= 1;
            }
            for held in &mind.learner.beliefs {
                if slots == 0 {
                    break;
                }
                if cues.contains(&held.kind) && !recalled.contains(&held.access.record) {
                    tellings.push((id, will, *held, true));
                    recalled.push(held.access.record);
                    slots -= 1;
                }
            }
            // The oral tradition (5 December 2026), in the slots left.
            for held in retold_tonight(
                (learning, dawn32, cycle),
                (&mind.learner.beliefs, &self.memory),
                (&mut recalled, &mut retold),
                slots,
            ) {
                tellings.push((id, will, held, true));
            }
        }
        for (teller, teller_will, told, again) in tellings {
            let hearers: Vec<BodyId> = present
                .iter()
                .copied()
                .filter(|&id| id != teller && (parent.is_some() || self.ears.hears(id, teller)))
                .collect();
            let listeners = u32::try_from(hearers.len()).unwrap_or(u32::MAX);
            let record = told.access.record;
            let Some(Record::Belief { suspects, .. }) = self.memory.get(record) else {
                continue;
            };
            let suspects = suspects.clone();
            self.news.push(News::Learning {
                body: teller,
                will: teller_will,
                step: LearnStep::Told {
                    record,
                    listeners,
                    lesson: told.lesson,
                    away,
                    again,
                },
                at: now,
            });
            let half = dawn32.saturating_sub(told.renewed) >= whole;
            for &id in &hearers {
                {
                    self.hear_belief(
                        world,
                        (rules, learning),
                        (id, teller),
                        (told, &suspects, half),
                        (away, again),
                    );
                }
            }
        }
    }

    /// `id` hears `told` from `teller` at dawn (D59): taken when it
    /// carries the problem or is a child and believes the teller enough,
    /// unless it holds its own belief of the problem or one believed
    /// more. Its credit counts the belief's age from its last renewal as
    /// the teller holds it (amended 1 December 2026: before, from the
    /// day its first holder came to it, so that no belief older than
    /// `TRUST_DAYS` was believed enough and the tradition was cut). The
    /// same belief heard renews it only when it is news: the teller's
    /// renewal later than its own, from a teller it believes enough
    /// (`copy_credit`); hearing back what it told is no news (amended 1
    /// December 2026: before, any retelling renewed it, and a belief
    /// could live on its own echo). A belief taken or renewed so is
    /// dated by the teller's renewal, not by the night heard.
    #[allow(
        clippy::too_many_lines,
        reason = "one reading of a belief heard: renewed, replaced or taken, with its count"
    )]
    fn hear_belief(
        &mut self,
        world: &World,
        (rules, learning): (&Content, &Learning),
        (id, teller): (BodyId, BodyId),
        (told, suspects, half): (Held, &[Suspect], bool),
        (away, retold): (bool, bool),
    ) {
        let dawn = today(world);
        let dawn32 = u32::try_from(dawn).unwrap_or(u32::MAX);
        let cycle = world.calendar().days_per_cycle();
        let now = world.tick().0;
        let record = told.access.record;
        let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
            return;
        };
        let carries = carries_fresh(rules, cycle, mind, told.kind, dawn);
        let child = believes_as_child(world, (rules, learning), body, mind);
        let Some(needed) = copy_needed(rules, learning, told.kind, (carries, child)) else {
            return;
        };
        // On what it has seen of the teller, never the teller's will (no
        // telepathy, amended 29 November 2026).
        let standing = mind.trust_in(&self.memory, rules, (teller, None), dawn32);
        let mut credit = memory::credit(
            self.seed,
            (id, mind.will),
            (teller, standing),
            told.renewed,
            dawn32.saturating_sub(1),
        );
        if half {
            credit /= 2;
        }
        let will = mind.will;
        let heard = acting::heard_strength(learning, told.strength_on(learning, dawn32, cycle));
        // One belief a cause (block 4, 15 December 2026, D59 amended):
        // the same belief heard renews it; another cause is held beside.
        let held = mind.learner.beliefs.iter().position(|h| {
            h.kind == told.kind
                && (h.access.record == record
                    || matches!(self.memory.get(h.access.record),
                        Some(Record::Belief { suspects: s, .. }) if s.as_slice() == suspects))
        });
        if let Some(at) = held {
            let h = mind.learner.beliefs[at];
            {
                if told.renewed <= h.renewed || u32::from(credit) < needed {
                    return;
                }
                let again = &mut mind.learner.beliefs[at];
                again.strength = again.strength_on(learning, dawn32, cycle).max(heard);
                again.renewed = told.renewed;
                // A fear of the night or the burn: the count heard replaced (one
                // source, D66), its own lived kept (P).
                if let Some(count) = super::fears::told_count(rules, told.kind, &told.count, credit)
                {
                    again.count.heard = count.heard;
                    if super::fears::night_kind(rules, told.kind).is_some() {
                        self.news
                            .push(super::fears::news(id, super::NightLived::FearHeard, now));
                    }
                }
                self.news.push(News::Learning {
                    body: id,
                    will,
                    step: LearnStep::Renewed {
                        record: h.access.record,
                        heard: true,
                    },
                    at: now,
                });
                return;
            }
        } else if u32::from(credit) < needed {
            return;
        }
        make_room(
            learning,
            mind,
            (id, told.kind, now),
            &mut self.memory,
            &mut self.news,
        );
        self.memory.hold(record);
        let count = super::fears::told_count(rules, told.kind, &told.count, credit);
        mind.learner.beliefs.push(Held {
            kind: told.kind,
            access: Access {
                record,
                by: teller,
                day: dawn32,
            },
            renewed: told.renewed,
            against: 0,
            credit,
            fresh: true,
            tradition: !carries && child,
            strength: heard,
            lesson: false,
            // A belief carries its count (P) and what it cost (lot D2).
            count: count.unwrap_or_default(),
        });
        if count.is_some() && super::fears::night_kind(rules, told.kind).is_some() {
            self.news
                .push(super::fears::news(id, super::NightLived::FearHeard, now));
        }
        self.news.push(News::Learning {
            body: id,
            will,
            step: LearnStep::Copied {
                record,
                from: teller,
                tradition: !carries && child,
                away,
                again: retold,
            },
            at: now,
        });
    }

    /// The wall time the learning took so far, in nanoseconds (D59): a
    /// measure, never read by a rule.
    #[must_use]
    pub fn learning_nanos(&self) -> u64 {
        self.learning_nanos
    }

    /// Every belief held (D59), by body.
    #[must_use]
    pub fn beliefs(&self) -> Vec<BeliefHeld> {
        self.minds
            .iter()
            .flat_map(|(&body, mind)| {
                mind.learner.beliefs.iter().map(move |h| BeliefHeld {
                    body,
                    kind: h.kind,
                    record: h.access.record,
                    own: h.access.by == body && !h.tradition,
                    tradition: h.tradition,
                    strength: h.strength,
                    start: h.access.by == body && h.tradition,
                })
            })
            .collect()
    }
}

/// Nanoseconds since `started`, saturated.
fn elapsed_nanos(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::content::Sex;
    use crate::map::Pos;
    use crate::time::{Calendar, Tick};
    use crate::{Sickness, World};

    /// The repository's content, a valley of minute ticks, and `n` bodies
    /// with minds on one tile, grown (thirty years).
    pub(in crate::brain) fn valley(n: usize) -> (Content, World, Brains, Vec<BodyId>) {
        let rules = crate::crops::tests::content();
        let mut world = World::with_valley(Calendar::new(1, 1440).unwrap(), &rules, 768);
        let side = i32::try_from(world.map().chunks_wide()).unwrap() * 32;
        let stand = (0..side)
            .flat_map(|y| (0..side).map(move |x| Pos::new(x, y)))
            .find(|&p| world.map().is_passable(p))
            .unwrap();
        let mut brains = Brains::new(7);
        let years = u64::from(world.calendar().days_per_age_year());
        let ids: Vec<BodyId> = (0..n)
            .map(|_| {
                let id = world.spawn_body(stand);
                world.set_birth(id, 30 * years, Sex::Female);
                brains.adopt(&world, &rules, id);
                id
            })
            .collect();
        (rules, world, brains, ids)
    }

    pub(in crate::brain) fn learning_mut(rules: &mut Content) -> &mut Learning {
        rules
            .needs
            .learning
            .as_mut()
            .expect("the repository learns")
    }

    /// The world on `day`, a little after its dawn.
    pub(in crate::brain) fn on_day(world: &mut World, day: u64) {
        world.tick = Tick(day * world.calendar().ticks_per_day() + 10);
    }

    /// `id` falls ill of `ailment` on `day`.
    pub(in crate::brain) fn ill(
        world: &mut World,
        brains: &mut Brains,
        rules: &Content,
        id: BodyId,
        day: u64,
    ) {
        on_day(world, day);
        let at = world.body(id).unwrap().pos();
        let event = Event::FellIll {
            body: id,
            ailment: Ailment::Gut,
            at,
        };
        brains.learn_events(&[event], world, rules);
    }

    pub(in crate::brain) fn gut(rules: &Content) -> u8 {
        rules.needs.problems.kind_of("ill_gut").unwrap()
    }

    pub(in crate::brain) fn steps(brains: &mut Brains) -> Vec<LearnStep> {
        brains
            .news()
            .into_iter()
            .filter_map(|n| match n {
                News::Learning { step, .. } => Some(step),
                _ => None,
            })
            .collect()
    }

    fn episodes(brains: &Brains, id: BodyId, kind: u8) -> Vec<Vec<Clue>> {
        brains.minds[&id]
            .learner
            .queue(kind)
            .map(|q| {
                q.episodes
                    .iter()
                    .map(|(a, _)| match brains.memory.get(a.record) {
                        Some(Record::Episode { clues, .. }) => clues.clone(),
                        other => panic!("an episode, not {other:?}"),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Each episode `id` keeps of `kind`: who wrote it, whose illness it
    /// is, its gravity.
    fn own_seen(brains: &Brains, id: BodyId, kind: u8) -> Vec<(BodyId, BodyId, u8)> {
        brains.minds[&id]
            .learner
            .queue(kind)
            .map(|q| {
                q.episodes
                    .iter()
                    .map(|&(a, grave)| match brains.memory.get(a.record) {
                        Some(Record::Episode { body, .. }) => (*body, a.by, grave),
                        other => panic!("an episode, not {other:?}"),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn suspects(brains: &Brains, record: RecordId) -> Vec<Suspect> {
        match brains.memory.get(record) {
            Some(Record::Belief { suspects, .. }) => suspects.clone(),
            other => panic!("a belief, not {other:?}"),
        }
    }

    #[test]
    fn falling_ill_pushes_its_problem_and_keeps_an_episode_of_what_the_body_perceived() {
        let (rules, mut world, mut brains, ids) = valley(1);
        let id = ids[0];
        let kind = gut(&rules);
        ill(&mut world, &mut brains, &rules, id, 1);
        let mind = &brains.minds[&id];
        assert!(mind.carries(kind), "the gut on its things to think about");
        let camp = place_of(mind.home_at_dusk, place_side(&rules));
        let eps = episodes(&brains, id, kind);
        assert_eq!(eps.len(), 1);
        assert!(eps[0].contains(&Clue::Camp(camp)));
        assert!(eps[0].contains(&Clue::CampAge(0)), "never slept there: new");
        assert!(eps[0].contains(&Clue::Season(season_of_day(&world, 1))));
        assert!(eps[0].contains(&Clue::Crowd(0)));
        assert!(!eps[0].contains(&Clue::ColdNight));
        assert_eq!(
            steps(&mut brains),
            [LearnStep::Marked {
                kind,
                own: true,
                believed: false
            }],
            "one episode: nothing to notice"
        );
    }

    #[test]
    fn a_problem_keeps_its_last_episodes_and_lets_the_oldest_go() {
        let (mut rules, mut world, mut brains, ids) = valley(1);
        learning_mut(&mut rules).notice_percent_by_will = vec![(0, 0)];
        let kept = learning_mut(&mut rules).episodes_kept;
        for day in 0..u64::from(kept) + 3 {
            ill(&mut world, &mut brains, &rules, ids[0], day);
        }
        let q = brains.minds[&ids[0]].learner.queue(gut(&rules)).unwrap();
        assert_eq!(q.episodes.len(), kept as usize);
        assert_eq!(q.episodes[0].0.day, 3, "the three oldest dropped");
        // Its own records only: those dropped are freed.
        let live = brains
            .memory
            .records()
            .filter(|(_, r, _)| matches!(r, Record::Episode { .. }))
            .count();
        assert_eq!(live, kept as usize);
    }

    #[test]
    fn noticing_a_problem_that_comes_back_makes_a_belief_of_what_was_there_each_time() {
        let (mut rules, mut world, mut brains, ids) = valley(1);
        let id = ids[0];
        let l = learning_mut(&mut rules);
        l.notice_percent_by_will = vec![(0, 100)];
        l.episodes_kept = 3;
        ill(&mut world, &mut brains, &rules, id, 0);
        ill(&mut world, &mut brains, &rules, id, 1);
        assert!(
            !steps(&mut brains)
                .iter()
                .any(|s| matches!(s, LearnStep::Noticed { .. }))
        );
        ill(&mut world, &mut brains, &rules, id, 2);
        let kind = gut(&rules);
        let news = steps(&mut brains);
        assert!(news.contains(&LearnStep::Noticed { kind }));
        let Some(&LearnStep::Believed { record }) = news
            .iter()
            .find(|s| matches!(s, LearnStep::Believed { .. }))
        else {
            panic!("a belief: {news:?}");
        };
        let accused = suspects(&brains, record);
        assert_eq!(accused.len(), 2, "two suspects drawn among more");
        for s in &accused {
            for ep in episodes(&brains, id, kind) {
                assert!(ep.contains(&s.clue), "{s:?} there each time");
            }
            let name = s.clue.name();
            assert_eq!(
                Some(s.kind),
                rules.needs.learning.as_ref().unwrap().kind_of(name)
            );
        }
        let held = brains.beliefs();
        assert_eq!(held.len(), 1);
        assert!(held[0].own && !held[0].tradition && held[0].record == record);
    }

    #[test]
    fn the_willing_lay_more_episodes_side_by_side_than_the_timid() {
        let (mut rules, mut world, mut brains, ids) = valley(1);
        let id = ids[0];
        let l = learning_mut(&mut rules);
        l.notice_percent_by_will = vec![(0, 0)];
        l.suspects_max = 16;
        let (a, b) = ((100, 100), (200, 200));
        for day in 0..8 {
            brains.minds.get_mut(&id).unwrap().learner.drank = Some(if day < 5 { a } else { b });
            ill(&mut world, &mut brains, &rules, id, day);
        }
        let (learning, now) = (rules.needs.learning.clone().unwrap(), world.tick().0);
        let c = Ctx {
            world: &world,
            rules: &rules,
            learning: &learning,
            seed: 7,
            day: 8,
            now,
        };
        let kind = gut(&rules);
        let mut mind = brains.minds[&id].clone();
        mind.will = 0;
        let timid = suspects_of(&c, (id, &mind), kind, &brains.memory);
        mind.will = 100;
        let willing = suspects_of(&c, (id, &mind), kind, &brains.memory);
        assert!(
            timid.iter().any(|s| s.clue == Clue::Drank(b)),
            "three alike"
        );
        assert!(
            !willing.iter().any(|s| s.clue == Clue::Drank(b)),
            "five of eight elsewhere"
        );
        assert!(willing.iter().any(|s| matches!(s.clue, Clue::Camp(_))));
    }

    #[test]
    fn episodes_without_its_suspects_count_as_not_done_and_one_with_them_renews_it() {
        // Block 4, 15 December 2026 (D59 amended, Rescorla 1968): the bad
        // come without its cause is no evidence against it; with the count
        // kept, it is an occasion « not done, went badly » of its count.
        let (mut rules, mut world, mut brains, ids) = valley(1);
        let id = ids[0];
        let kind = gut(&rules);
        learning_mut(&mut rules).notice_percent_by_will = vec![(0, 0)];
        let make = |brains: &mut Brains, clue: Clue| {
            let (record, _) = brains.memory.intern(Record::Belief {
                body: id,
                day: 0,
                kind,
                sign: Sign::Fear,
                suspects: vec![Suspect { clue, kind: 0 }],
            });
            brains.minds.get_mut(&id).unwrap().learner.beliefs = vec![Held {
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
                strength: 0,
                lesson: false,
                count: super::super::causes::Tally::default(),
            }];
            record
        };
        let record = make(&mut brains, Clue::ColdNight);
        for day in 1..=3 {
            ill(&mut world, &mut brains, &rules, id, day);
        }
        let news = steps(&mut brains);
        assert!(
            !news
                .iter()
                .any(|s| matches!(s, LearnStep::Countered { .. } | LearnStep::Forgotten { .. }))
        );
        let held = brains.minds[&id].learner.beliefs[0];
        assert_eq!(held.access.record, record, "still held");
        assert_eq!(held.count.lived[super::super::causes::NOT_BAD], 3);
        let record = make(&mut brains, Clue::CampAge(0));
        ill(&mut world, &mut brains, &rules, id, 4);
        assert!(steps(&mut brains).contains(&LearnStep::Renewed {
            record,
            heard: false
        }));
        let h = brains.minds[&id].learner.beliefs[0];
        assert!(h.fresh && h.renewed == 4, "renewed, to tell tonight");
    }

    #[test]
    fn a_belief_told_at_the_fire_is_taken_by_who_carries_its_problem_and_by_the_children() {
        let (mut rules, mut world, mut brains, ids) = valley(4);
        let (teller, carrier, child) = (ids[0], ids[1], ids[3]);
        let l = learning_mut(&mut rules);
        l.notice_percent_by_will = vec![(0, 100)];
        l.episodes_kept = 3;
        l.copy_credit = 1;
        // The rule of the fresh alone, without the oral tradition.
        l.retold_from_strength = None;
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 8 * years, Sex::Male);
        for day in 0..3 {
            ill(&mut world, &mut brains, &rules, teller, day);
        }
        ill(&mut world, &mut brains, &rules, carrier, 2);
        let record = brains.beliefs()[0].record;
        let _ = brains.news();
        brains.raised(&world, &rules, child, Some(teller));
        on_day(&mut world, 3);
        let learning = rules.needs.learning.clone().unwrap();
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        let news = steps(&mut brains);
        assert!(news.contains(&LearnStep::Told {
            record,
            listeners: 3,
            lesson: false,
            away: false,
            again: false,
        }));
        assert!(news.contains(&LearnStep::Copied {
            record,
            from: teller,
            tradition: false,
            away: false,
            again: false,
        }));
        assert!(news.contains(&LearnStep::Copied {
            record,
            from: teller,
            tradition: true,
            away: false,
            again: false,
        }));
        let held: Vec<BodyId> = brains.beliefs().iter().map(|b| b.body).collect();
        assert_eq!(held, [teller, carrier, child], "the stranger lives no gut");
        assert_eq!(brains.memory.refs(record), 3);
        // Told once: the teller's is no longer fresh; the copies are, and
        // hearing them back is no news to it (amended 1 December 2026).
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        let news = steps(&mut brains);
        let told = news
            .iter()
            .filter(|s| matches!(s, LearnStep::Told { .. }))
            .count();
        assert_eq!(told, 2, "the carrier and the child tell it");
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        assert_eq!(steps(&mut brains), [], "nothing fresh: silence");
    }

    /// `id` carries `kind` from `day`, without a mark.
    fn carry(
        world: &World,
        rules: &Content,
        brains: &mut Brains,
        id: BodyId,
        (kind, day): (u8, u64),
    ) {
        let pos = world.body(id).unwrap().pos();
        let mind = brains.minds.get_mut(&id).unwrap();
        problems::push(world, rules, mind, kind, (pos, day));
    }

    /// A belief of `kind` accusing a cold night, its record dated `born`.
    fn belief(brains: &mut Brains, by: BodyId, (kind, born): (u8, u32)) -> RecordId {
        brains
            .memory
            .intern(Record::Belief {
                body: by,
                day: born,
                kind,
                sign: Sign::Fear,
                suspects: vec![Suspect {
                    clue: Clue::ColdNight,
                    kind: 0,
                }],
            })
            .0
    }

    /// `id` holds `record` from `by`, renewed on `renewed`.
    fn hold(
        brains: &mut Brains,
        id: BodyId,
        (kind, record, by): (u8, RecordId, BodyId),
        (renewed, fresh): (u32, bool),
    ) {
        if by != id {
            brains.memory.hold(record);
        }
        brains.minds.get_mut(&id).unwrap().learner.beliefs = vec![Held {
            kind,
            access: Access {
                record,
                by,
                day: renewed,
            },
            renewed,
            against: 0,
            credit: if by == id { 100 } else { 60 },
            fresh,
            tradition: false,
            strength: 0,
            lesson: false,
            count: super::super::causes::Tally::default(),
        }];
    }

    #[test]
    fn a_belief_born_long_ago_and_renewed_lately_is_believed_as_fresh_news() {
        // B1 (amended 1 December 2026): its age counts from its last
        // renewal as the teller holds it, not from its first holder's day.
        let (rules, mut world, mut brains, ids) = valley(2);
        let (teller, listener) = (ids[0], ids[1]);
        let kind = gut(&rules);
        let record = belief(&mut brains, teller, (kind, 0));
        hold(&mut brains, teller, (kind, record, teller), (40, true));
        on_day(&mut world, 41);
        carry(&world, &rules, &mut brains, listener, (kind, 41));
        brains.minds.get_mut(&listener).unwrap().will = 0;
        let _ = brains.news();
        let learning = rules.needs.learning.clone().unwrap();
        assert_eq!(learning.copy_credit, 50);
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        assert!(steps(&mut brains).contains(&LearnStep::Copied {
            record,
            from: teller,
            tradition: false,
            away: false,
            again: false,
        }));
        let taken = brains.minds[&listener].learner.beliefs[0];
        assert_eq!(taken.renewed, 40, "dated by the teller's renewal");
    }

    /// A parent tells its child lying by it, away from any circle (D59,
    /// amended 2 December 2026), by the same credit; a child not its own
    /// lying there hears nothing from it; a parent asleep when the night
    /// fell tells nothing; sharing a circle, the fire tells, not this.
    #[test]
    fn a_parent_tells_its_child_lying_by_it_away_from_the_fire() {
        let (rules, mut world, mut brains, ids) = valley(3);
        let (mother, child, other) = (ids[0], ids[1], ids[2]);
        let years = u64::from(world.calendar().days_per_age_year());
        for id in [child, other] {
            world.set_birth(id, 6 * years, Sex::Female);
            brains.minds.get_mut(&id).unwrap().will = 0;
        }
        world.set_parents(child, Some(mother), None);
        let kind = gut(&rules);
        let record = belief(&mut brains, mother, (kind, 0));
        let learning = rules.needs.learning.clone().unwrap();
        let fresh = |brains: &mut Brains| hold(brains, mother, (kind, record, mother), (40, true));
        brains.raised(&world, &rules, child, Some(mother));
        on_day(&mut world, 41);
        // Asleep when the night fell: it told nothing that evening.
        fresh(&mut brains);
        brains.evening = Some([mother].into());
        brains.tell_children_by(&world, &rules, &learning, &[]);
        assert_eq!(steps(&mut brains), []);
        brains.evening = None;
        // In one circle with it: told at the fire, not here.
        let stand = world.body(mother).unwrap().pos();
        brains.tell_children_by(&world, &rules, &learning, &[(stand, vec![mother, child])]);
        assert_eq!(steps(&mut brains), []);
        // Out of any circle, lying by it: told, and taken by tradition.
        brains.tell_children_by(&world, &rules, &learning, &[]);
        let news = steps(&mut brains);
        assert!(news.contains(&LearnStep::Told {
            record,
            listeners: 1,
            lesson: false,
            away: true,
            again: false,
        }));
        assert!(news.contains(&LearnStep::Copied {
            record,
            from: mother,
            tradition: true,
            away: true,
            again: false,
        }));
        assert!(
            brains.minds[&other].learner.beliefs.is_empty(),
            "not its own child"
        );
    }

    /// A belief is told again when the evening recalls it (D59, amended
    /// 2 December 2026): not fresh, its holder is silent on a calm night;
    /// a sick one of its problem at the fire, it is told again, once a
    /// night there by the first who holds it, and a child takes it by
    /// the tradition; one back from a night lost recalls the dark.
    #[test]
    fn a_belief_is_told_again_when_the_evening_recalls_it() {
        let (rules, mut world, mut brains, ids) = valley(4);
        let (elder, other, child, sick) = (ids[0], ids[1], ids[2], ids[3]);
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 6 * years, Sex::Female);
        brains.minds.get_mut(&child).unwrap().will = 0;
        let kind = gut(&rules);
        let record = belief(&mut brains, elder, (kind, 0));
        hold(&mut brains, elder, (kind, record, elder), (40, false));
        hold(&mut brains, other, (kind, record, elder), (40, false));
        brains.raised(&world, &rules, child, Some(other));
        on_day(&mut world, 41);
        let learning = rules.needs.learning.clone().unwrap();
        // A calm night: nothing fresh, nothing told.
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        assert_eq!(steps(&mut brains), []);
        // A sick one of the gut at the fire: told again, once.
        let at = world.index_of(sick).unwrap();
        world.bodies[at].condition.sick = Some(crate::Sickness::showing(Ailment::Gut, 43));
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        let news = steps(&mut brains);
        let told: Vec<&LearnStep> = news
            .iter()
            .filter(|s| matches!(s, LearnStep::Told { .. }))
            .collect();
        assert_eq!(
            told,
            [&LearnStep::Told {
                record,
                listeners: 3,
                lesson: false,
                away: false,
                again: true,
            }],
            "the first who holds it, once"
        );
        assert!(news.contains(&LearnStep::Copied {
            record,
            from: elder,
            tradition: true,
            away: false,
            again: true,
        }));
        // One back from a night lost recalls the dark, not the gut.
        world.bodies[at].condition.sick = None;
        brains.minds.get_mut(&sick).unwrap().learner.lost_day = Some(40);
        let cues = brains.cues(&world, (&rules, &learning), &ids, 41);
        let lost = rules.needs.problems.kind_of("lost_dark").unwrap();
        assert_eq!(cues, [lost]);
        brains.minds.get_mut(&sick).unwrap().learner.lost_day = Some(38);
        assert!(
            brains
                .cues(&world, (&rules, &learning), &ids, 41)
                .is_empty(),
            "long ago"
        );
    }

    #[test]
    fn a_belief_heard_back_is_no_news_and_only_a_fresher_renewal_believed_renews_it() {
        // B22 (amended 1 December 2026): no belief lives on its own echo.
        let (mut rules, mut world, mut brains, ids) = valley(2);
        let (first, copier) = (ids[0], ids[1]);
        let kind = gut(&rules);
        let record = belief(&mut brains, first, (kind, 10));
        hold(&mut brains, first, (kind, record, first), (10, false));
        hold(&mut brains, copier, (kind, record, first), (10, true));
        for &id in &ids {
            brains.minds.get_mut(&id).unwrap().will = 0;
        }
        on_day(&mut world, 12);
        carry(&world, &rules, &mut brains, first, (kind, 12));
        let _ = brains.news();
        let learning = rules.needs.learning.clone().unwrap();
        // Its copier tells it back: nothing newer than its own.
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        let news = steps(&mut brains);
        assert!(news.iter().any(|s| matches!(s, LearnStep::Told { .. })));
        assert!(
            !news
                .iter()
                .any(|s| matches!(s, LearnStep::Renewed { heard: true, .. }))
        );
        assert_eq!(
            brains.minds[&first].learner.beliefs[0].renewed, 10,
            "no echo"
        );
        // The copier lived it again on day 20: news, believed, renewed.
        {
            let h = &mut brains.minds.get_mut(&copier).unwrap().learner.beliefs[0];
            (h.renewed, h.fresh) = (20, true);
        }
        on_day(&mut world, 21);
        carry(&world, &rules, &mut brains, first, (kind, 21));
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        assert!(steps(&mut brains).contains(&LearnStep::Renewed {
            record,
            heard: true
        }));
        assert_eq!(brains.minds[&first].learner.beliefs[0].renewed, 20);
        // From a teller not believed enough, even fresher news renews nothing.
        learning_mut(&mut rules).copy_credit = 100;
        let learning = rules.needs.learning.clone().unwrap();
        {
            let h = &mut brains.minds.get_mut(&copier).unwrap().learner.beliefs[0];
            (h.renewed, h.fresh) = (30, true);
        }
        on_day(&mut world, 31);
        carry(&world, &rules, &mut brains, first, (kind, 31));
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        assert_eq!(brains.minds[&first].learner.beliefs[0].renewed, 20);
    }

    #[test]
    fn a_belief_not_renewed_fades_after_its_seasons() {
        let (mut rules, mut world, mut brains, ids) = valley(1);
        let l = learning_mut(&mut rules);
        l.notice_percent_by_will = vec![(0, 100)];
        l.episodes_kept = 3;
        for day in 0..3 {
            ill(&mut world, &mut brains, &rules, ids[0], day);
        }
        let record = brains.beliefs()[0].record;
        let _ = brains.news();
        let (_, total) = rules
            .needs
            .learning
            .as_ref()
            .unwrap()
            .belief_days(world.calendar().days_per_cycle());
        on_day(&mut world, 2 + u64::from(total) - 1);
        brains.sit_among(&[]);
        brains.learn_at_dawn(&world, &rules, (&[], &[]));
        assert_eq!(brains.beliefs().len(), 1);
        on_day(&mut world, 2 + u64::from(total));
        brains.sit_among(&[]);
        brains.learn_at_dawn(&world, &rules, (&[], &[]));
        assert!(steps(&mut brains).contains(&LearnStep::Forgotten {
            record,
            why: Forgot::Faded
        }));
        assert_eq!(brains.beliefs(), []);
        assert_eq!(brains.memory.refs(record), 0, "freed");
    }

    #[test]
    fn a_kin_seen_sick_at_the_fire_marks_and_a_stranger_does_not() {
        let (rules, mut world, mut brains, ids) = valley(3);
        let (sick, spouse, stranger) = (ids[0], ids[1], ids[2]);
        ill(&mut world, &mut brains, &rules, sick, 1);
        let _ = brains.news();
        for b in &mut world.bodies {
            if b.id == sick {
                b.spouse = Some(spouse);
                b.condition.sick = Some(Sickness::showing(Ailment::Gut, 10));
            }
        }
        on_day(&mut world, 2);
        let learning = rules.needs.learning.clone().unwrap();
        brains.see_sick(&world, &rules, &learning, &ids);
        let kind = gut(&rules);
        assert!(steps(&mut brains).contains(&LearnStep::Marked {
            kind,
            own: false,
            believed: false
        }));
        assert!(brains.minds[&spouse].carries(kind));
        // Its own episode of what its own body perceived, the sick's
        // illness seen, never the sick's (amended 1 December 2026).
        assert_eq!(
            own_seen(&brains, spouse, kind),
            vec![(spouse, sick, GRAVE_SEEN)]
        );
        assert!(episodes(&brains, spouse, kind)[0].contains(&Clue::SickAtFire));
        assert!(!episodes(&brains, sick, kind)[0].contains(&Clue::SickAtFire));
        assert!(!brains.minds[&stranger].carries(kind));
        assert_eq!(episodes(&brains, stranger, kind), Vec::<Vec<Clue>>::new());
        assert_eq!(brains.minds[&stranger].learner.sick_seen, Some(2));
        // Seen again the next dawn: the same episode, no second mark.
        on_day(&mut world, 3);
        brains.see_sick(&world, &rules, &learning, &ids);
        assert_eq!(steps(&mut brains), []);
    }

    #[test]
    fn an_infant_sick_in_its_mothers_arms_is_seen_by_its_mother_and_its_father() {
        let (rules, mut world, mut brains, ids) = valley(4);
        let (infant, mother, father, stranger) = (ids[0], ids[1], ids[2], ids[3]);
        let days = u64::from(world.calendar().days_per_age_year());
        world.set_birth(infant, days / 2, Sex::Male);
        world.set_parents(infant, Some(mother), Some(father));
        ill(&mut world, &mut brains, &rules, infant, 1);
        let _ = brains.news();
        for b in &mut world.bodies {
            if b.id == infant {
                b.condition.sick = Some(Sickness::showing(Ailment::Gut, 10));
            }
        }
        // In its mother's arms, not in the fire's circle.
        brains.carried.insert(mother, vec![infant]);
        on_day(&mut world, 2);
        let learning = rules.needs.learning.clone().unwrap();
        let present = [mother, father, stranger];
        brains.see_sick(&world, &rules, &learning, &present);
        let kind = gut(&rules);
        let marked = steps(&mut brains)
            .iter()
            .filter(|s| {
                **s == LearnStep::Marked {
                    kind,
                    own: false,
                    believed: false,
                }
            })
            .count();
        assert_eq!(marked, 2, "its mother and its father");
        for parent in [mother, father] {
            assert_eq!(
                own_seen(&brains, parent, kind),
                vec![(parent, infant, GRAVE_SEEN)],
                "its own episode, the infant's illness seen"
            );
        }
        assert!(!brains.minds[&stranger].carries(kind));
        assert_eq!(
            brains.minds[&stranger].learner.sick_seen,
            Some(2),
            "seen all the same"
        );
        // Its own child: the draw weighs it `child_times`.
        let body = world.body(infant).unwrap();
        for parent in [mother, father] {
            assert_eq!(
                kin_times(&world, &learning, body, (parent, None)),
                learning.child_times
            );
        }
        assert_eq!(kin_times(&world, &learning, body, (stranger, None)), 0);
    }

    /// The problem of getting lost in the dark.
    fn lost_kind(rules: &Content) -> u8 {
        rules.needs.problems.kind_of("lost_dark").unwrap()
    }

    /// `id` gets lost in the dark on `day`, having set off as `set_off`.
    fn lost_on(
        world: &mut World,
        brains: &mut Brains,
        rules: &Content,
        id: BodyId,
        (day, set_off): (u64, SetOff),
    ) {
        on_day(world, day);
        let body = world.body(id).unwrap();
        let mind = brains.minds.get_mut(&id).unwrap();
        lost_mark(
            world,
            rules,
            brains.seed,
            (id, body, mind),
            (set_off, &mut brains.memory, &mut brains.news),
        );
    }

    const DARK_WOODS: SetOff = SetOff {
        day: 0,
        light: 3,
        far: false,
        woods: true,
    };

    #[test]
    fn a_burn_is_a_mark_its_episode_holds_what_the_hand_held_and_the_sleep() {
        // 2 December 2026, the fire lived: a burn leaves its mark and its
        // episode, each circumstance perceived by the body itself.
        let (rules, mut world, mut brains, ids) = valley(1);
        let rules = rules
            .with_burning(include_str!("../../../../content/burning.ron"))
            .unwrap();
        let id = ids[0];
        let kind = rules.needs.problems.kind_of("burnt").unwrap();
        let here = world.body(id).unwrap().pos();
        let item = world.spawn_item("branch", 1500, here);
        assert!(world.set_burning(item, &rules));
        world.advance(40, &rules, &mut Vec::new());
        let event = Event::Burnt {
            body: id,
            at: here,
            flames: false,
            held: Some(item),
            under: false,
            asleep: true,
        };
        brains.learn_events(std::slice::from_ref(&event), &world, &rules);
        assert!(brains.minds[&id].carries(kind));
        let episodes = episodes(&brains, id, kind);
        assert_eq!(episodes.len(), 1);
        let clues = &episodes[0];
        let glowing = u16::try_from(
            rules
                .materials
                .iter()
                .position(|m| m.id == "branch")
                .unwrap(),
        )
        .unwrap()
            | super::super::EMBERS;
        assert!(clues.contains(&Clue::Held(glowing)), "{clues:?}");
        assert!(clues.contains(&Clue::Asleep) && !clues.contains(&Clue::Underfoot));
        assert!(steps(&mut brains).contains(&LearnStep::Marked {
            kind,
            own: true,
            believed: false
        }));
        // Without the section's `burn`, nothing.
        let mut none = rules.clone();
        none.needs.learning.as_mut().unwrap().burn = None;
        let (_, world, mut brains, ids) = valley(1);
        brains.learn_events(&[event], &world, &none);
        assert!(!brains.minds[&ids[0]].carries(kind));
    }

    #[test]
    fn a_body_a_beast_killed_marks_who_comes_upon_it_with_what_its_death_shows() {
        // 5 December 2026: the body lies where the beast left it; whoever
        // sees it lives the episode « killed by a beast, here, alone, far
        // from its camp », once; who does not see it lives nothing.
        let (mut rules, mut world, mut brains, ids) = valley(3);
        let (dead, seer, other) = (ids[0], ids[1], ids[2]);
        let kind = rules.needs.problems.kind_of("beast").unwrap();
        let mut beasts = crate::content::Beasts::placeholders();
        beasts.ppm_per_hour = 1_000_000;
        rules.needs.beasts = Some(beasts);
        let here = world.body(dead).unwrap().pos();
        world.advance(1100, &rules, &mut Vec::new());
        assert!(world.is_night(&rules));
        // The two others stand far beyond sight; the dead lies asleep,
        // its campement's fire 300 tiles off.
        let away = (0..768)
            .flat_map(|y| (0..768).map(move |x| Pos::new(x, y)))
            .find(|&p| world.map().is_passable(p) && super::super::far(p, here) > 300 * 300)
            .unwrap();
        for b in &mut world.bodies {
            if b.id() == dead {
                b.condition.asleep = true;
            } else {
                b.at = away.centre();
            }
        }
        let fire = Pos::new(here.x + 300, here.y);
        world.set_camps([(dead, 0, fire), (seer, 0, fire), (other, 0, fire)]);
        // The seer's camp is that fire: far is its own walk home (C3, 6
        // December 2026).
        brains.minds.get_mut(&seer).unwrap().ways.home = fire;
        let mut events = Vec::new();
        world.beasts_hour(&rules, &mut events);
        assert!(world.body(dead).is_none(), "killed");
        brains.beasts_seen(&events, &world, &rules);
        brains.beasts_looked(&world, &rules);
        assert_eq!(
            episodes(&brains, seer, kind),
            Vec::<Vec<Clue>>::new(),
            "unseen"
        );
        // The seer comes upon it.
        for b in &mut world.bodies {
            if b.id() == seer {
                b.at = here.centre();
            }
        }
        brains.beasts_looked(&world, &rules);
        brains.beasts_looked(&world, &rules);
        let found = episodes(&brains, seer, kind);
        assert_eq!(found.len(), 1, "once");
        assert!(
            found[0].contains(&Clue::Alone) && found[0].contains(&Clue::Walk(1)),
            "{found:?}"
        );
        assert_eq!(episodes(&brains, other, kind), Vec::<Vec<Clue>>::new());
    }

    #[test]
    fn two_seers_of_a_body_a_beast_killed_judge_far_each_from_its_own_camp() {
        // C3 of the inventory of whispers (6 December 2026): « far from
        // its camp » is the seer's own walk home from the body, not the
        // world's nearest fire; the scene's other clues are the same to
        // both, in the content's order.
        let (mut rules, mut world, mut brains, ids) = valley(3);
        let (dead, near, far_one) = (ids[0], ids[1], ids[2]);
        let kind = rules.needs.problems.kind_of("beast").unwrap();
        let mut beasts = crate::content::Beasts::placeholders();
        beasts.ppm_per_hour = 1_000_000;
        rules.needs.beasts = Some(beasts);
        let here = world.body(dead).unwrap().pos();
        world.advance(1100, &rules, &mut Vec::new());
        let away = (0..768)
            .flat_map(|y| (0..768).map(move |x| Pos::new(x, y)))
            .find(|&p| world.map().is_passable(p) && super::super::far(p, here) > 300 * 300)
            .unwrap();
        for b in &mut world.bodies {
            if b.id() == dead {
                b.condition.asleep = true;
            } else {
                b.at = away.centre();
            }
        }
        // The world's only campement fire is 300 tiles off; one seer
        // lives by the body, the other at that fire.
        let fire = Pos::new(here.x + 300, here.y);
        world.set_camps([(dead, 0, fire), (near, 0, fire), (far_one, 0, fire)]);
        brains.minds.get_mut(&near).unwrap().ways.home = here;
        brains.minds.get_mut(&far_one).unwrap().ways.home = fire;
        let mut events = Vec::new();
        world.beasts_hour(&rules, &mut events);
        assert!(world.body(dead).is_none(), "killed");
        brains.beasts_seen(&events, &world, &rules);
        for b in &mut world.bodies {
            b.at = here.centre();
        }
        brains.beasts_looked(&world, &rules);
        let (seen_near, seen_far) = (
            episodes(&brains, near, kind),
            episodes(&brains, far_one, kind),
        );
        assert_eq!((seen_near.len(), seen_far.len()), (1, 1));
        assert!(seen_near[0].contains(&Clue::Walk(0)), "{seen_near:?}");
        assert!(seen_far[0].contains(&Clue::Walk(1)), "{seen_far:?}");
        let scene = |clues: &[Clue]| -> Vec<Clue> {
            clues
                .iter()
                .map(|&c| {
                    if matches!(c, Clue::Walk(_)) {
                        Clue::Walk(0)
                    } else {
                        c
                    }
                })
                .collect()
        };
        assert_eq!(scene(&seen_near[0]), scene(&seen_far[0]));
    }

    #[test]
    fn getting_lost_in_the_dark_keeps_an_episode_of_the_light_it_set_off_in() {
        // 1 December 2026: a lost night leaves its mark and its episode,
        // each circumstance perceived by the body itself.
        let (rules, mut world, mut brains, ids) = valley(2);
        let (id, kind) = (ids[0], lost_kind(&rules));
        lost_on(&mut world, &mut brains, &rules, id, (0, DARK_WOODS));
        let mind = &brains.minds[&id];
        assert!(mind.problems.iter().any(|p| p.kind == kind));
        let episodes = episodes(&brains, id, kind);
        assert_eq!(episodes.len(), 1);
        let clues = &episodes[0];
        assert!(clues.contains(&Clue::SetOffLight(3)), "{clues:?}");
        assert!(clues.contains(&Clue::Walk(0)) && clues.contains(&Clue::Woods));
        assert!(clues.iter().any(|c| matches!(c, Clue::Season(_))));
        assert!(!clues.contains(&Clue::Alone), "its mate stands by it");
        // No circumstance of the illness: its own list.
        assert!(
            !clues
                .iter()
                .any(|c| matches!(c, Clue::Camp(_) | Clue::Ate(_)))
        );
        assert!(
            steps(&mut brains).contains(&LearnStep::Marked {
                kind,
                own: true,
                believed: false
            }),
            "a mark lived"
        );
        // Without the section's `lost`, nothing.
        let (mut rules, mut world, mut brains, ids) = valley(1);
        learning_mut(&mut rules).lost = None;
        lost_on(&mut world, &mut brains, &rules, ids[0], (0, DARK_WOODS));
        assert_eq!(brains.minds[&ids[0]].problems, []);
        assert_eq!(steps(&mut brains), []);
    }

    #[test]
    fn lost_nights_noticed_make_a_belief_of_what_was_there_each_time() {
        let (mut rules, mut world, mut brains, ids) = valley(1);
        let (id, kind) = (ids[0], lost_kind(&rules));
        let l = learning_mut(&mut rules);
        l.notice_percent_by_will = vec![(0, 100)];
        l.episodes_kept = 3;
        // Set off in the dark each time; under trees twice, near once.
        let ways = [
            DARK_WOODS,
            SetOff {
                far: true,
                ..DARK_WOODS
            },
            SetOff {
                woods: false,
                ..DARK_WOODS
            },
        ];
        for (day, way) in ways.into_iter().enumerate() {
            lost_on(&mut world, &mut brains, &rules, id, (day as u64, way));
        }
        let news = steps(&mut brains);
        let Some(&LearnStep::Believed { record }) = news
            .iter()
            .find(|s| matches!(s, LearnStep::Believed { .. }))
        else {
            panic!("a belief: {news:?}");
        };
        let accused = suspects(&brains, record);
        assert_ne!(accused, []);
        for s in &accused {
            for ep in episodes(&brains, id, kind) {
                assert!(ep.contains(&s.clue), "{s:?} there each time");
            }
        }
        assert!(
            !accused.iter().any(|s| s.clue == Clue::Woods),
            "not under trees the third time"
        );
        let light = accused.iter().find(|s| s.clue == Clue::SetOffLight(3));
        if let Some(light) = light {
            assert_eq!(
                crate::content::CLUE_KINDS.get(usize::from(light.kind)),
                Some(&"light"),
                "its kind from the lost's own list"
            );
        }
    }

    #[test]
    fn a_belief_of_the_dark_is_taken_by_the_children_and_by_a_grown_who_never_lived_it_believing_more()
     {
        // The project lead, 1 December 2026 (Q3): "on l'a dit oralement".
        let (mut rules, mut world, mut brains, ids) = valley(3);
        let (teller, child) = (ids[0], ids[2]);
        let kind = lost_kind(&rules);
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 8 * years, Sex::Male);
        learning_mut(&mut rules).copy_credit = 1;
        learning_mut(&mut rules)
            .lost
            .as_mut()
            .unwrap()
            .unlived_copy_credit = 100;
        let record = brains
            .memory
            .intern(Record::Belief {
                body: teller,
                day: 2,
                kind,
                sign: Sign::Fear,
                suspects: vec![Suspect {
                    clue: Clue::SetOffLight(3),
                    kind: 7,
                }],
            })
            .0;
        hold(&mut brains, teller, (kind, record, teller), (2, true));
        brains.raised(&world, &rules, child, Some(teller));
        on_day(&mut world, 3);
        let learning = rules.needs.learning.clone().unwrap();
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        let held: Vec<BodyId> = brains.beliefs().iter().map(|b| b.body).collect();
        assert_eq!(held, [teller, child], "the grown believes it too little");
        assert!(steps(&mut brains).contains(&LearnStep::Copied {
            record,
            from: teller,
            tradition: true,
            away: false,
            again: false,
        }));
        // Believing its teller enough, the grown takes it, heard, not by
        // the tradition.
        let (mut rules, mut world, mut brains, ids) = valley(2);
        let (teller, grown) = (ids[0], ids[1]);
        learning_mut(&mut rules).copy_credit = 1;
        learning_mut(&mut rules)
            .lost
            .as_mut()
            .unwrap()
            .unlived_copy_credit = 1;
        let record = brains
            .memory
            .intern(Record::Belief {
                body: teller,
                day: 2,
                kind,
                sign: Sign::Fear,
                suspects: vec![Suspect {
                    clue: Clue::SetOffLight(3),
                    kind: 7,
                }],
            })
            .0;
        hold(&mut brains, teller, (kind, record, teller), (2, true));
        on_day(&mut world, 3);
        let learning = rules.needs.learning.clone().unwrap();
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        assert!(steps(&mut brains).contains(&LearnStep::Copied {
            record,
            from: teller,
            tradition: false,
            away: false,
            again: false,
        }));
        assert!(
            brains
                .beliefs()
                .iter()
                .any(|b| b.body == grown && !b.tradition)
        );
    }

    #[test]
    fn a_belief_held_strongly_is_told_at_the_fire_whatever_its_source_and_a_child_takes_it() {
        // 5 December 2026, the oral tradition (the project lead, 1
        // December: the start kit passes « by tradition, following elders,
        // or living it »): a founder's start-kit beliefs, long past their
        // first night, no mark renewing them, are told at the fire, the
        // strongest first, once a night for each; a child sitting there
        // takes them.
        let (mut rules, mut world, mut brains, ids) = valley(3);
        let (elder, child) = (ids[0], ids[1]);
        learning_mut(&mut rules).copy_credit = 1;
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 8 * years, Sex::Male);
        brains.raised(&world, &rules, child, Some(elder));
        brains.start_beliefs(&world, &rules, elder);
        brains.start_beliefs(&world, &rules, ids[2]);
        for id in [elder, ids[2]] {
            for h in &mut brains.minds.get_mut(&id).unwrap().learner.beliefs {
                h.fresh = false;
            }
        }
        steps(&mut brains);
        on_day(&mut world, 3);
        let learning = rules.needs.learning.clone().unwrap();
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        let told: Vec<LearnStep> = steps(&mut brains)
            .into_iter()
            .filter(|s| matches!(s, LearnStep::Told { .. }))
            .collect();
        // Two beliefs, each told once though two hold it.
        assert_eq!(told.len(), 2, "{told:?}");
        let beast = rules.needs.problems.kind_of("beast").unwrap();
        assert!(
            brains
                .beliefs()
                .iter()
                .any(|b| b.body == child && b.kind == beast),
            "the child took it"
        );
        // Without the tradition, nothing renewed is told.
        learning_mut(&mut rules).retold_from_strength = None;
        let (rules, mut world, mut brains, ids) =
            (rules.clone(), world.clone(), Brains::new(7), ids);
        for &id in &ids {
            brains.adopt(&world, &rules, id);
        }
        brains.start_beliefs(&world, &rules, ids[0]);
        for h in &mut brains.minds.get_mut(&ids[0]).unwrap().learner.beliefs {
            h.fresh = false;
        }
        on_day(&mut world, 4);
        let learning = rules.needs.learning.clone().unwrap();
        steps(&mut brains);
        brains.sit_among_ids(&ids);
        brains.tell_beliefs(&world, &rules, &learning, &ids);
        assert!(
            !steps(&mut brains)
                .iter()
                .any(|s| matches!(s, LearnStep::Told { .. }))
        );
    }

    #[test]
    fn the_founders_hold_the_starting_belief_as_the_record_a_learnt_one_leaves() {
        // The project lead, 1 December 2026: "Tous les adultes devraient
        // l'avoir, ce savoir… on veut qu'il l'ait appris". Content, never
        // a rule: a founder of sixteen or more holds it, a child does not.
        let (mut rules, mut world, mut brains, ids) = valley(3);
        let (grown, child, learner) = (ids[0], ids[1], ids[2]);
        let kind = lost_kind(&rules);
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 8 * years, Sex::Male);
        brains.start_beliefs(&world, &rules, grown);
        brains.start_beliefs(&world, &rules, child);
        let held = brains.beliefs();
        // The dark's and the beast's (5 December 2026), both the grown's.
        assert_eq!(held.len(), 2);
        assert!(held.iter().all(|h| h.body == grown));
        let beast = rules.needs.problems.kind_of("beast");
        let b = held
            .iter()
            .find(|h| Some(h.kind) == beast)
            .expect("the beast's");
        let Some(Record::Belief { suspects, .. }) = brains.memory.get(b.record) else {
            panic!("a belief");
        };
        let clues: Vec<Clue> = suspects.iter().map(|s| s.clue).collect();
        assert!(clues.contains(&Clue::Alone) && clues.contains(&Clue::Walk(1)));
        let h = *held.iter().find(|h| h.kind == kind).expect("the dark's");
        assert!(h.body == grown && h.start && h.tradition && !h.own && h.kind == kind);
        assert!((30..=60).contains(&h.strength), "{}", h.strength);
        let Some(Record::Belief {
            body,
            kind: k,
            sign,
            suspects,
            ..
        }) = brains.memory.get(h.record).cloned()
        else {
            panic!("a belief");
        };
        assert_eq!((body, k, sign), (grown, kind, Sign::Fear));
        assert_eq!(suspects.len(), 1);
        assert_eq!(suspects[0].clue, Clue::SetOffLight(3));
        assert!(steps(&mut brains).contains(&LearnStep::Started { record: h.record }));
        // A belief come to by learning in the world is the same record,
        // the same suspect of the same kind.
        learning_mut(&mut rules).notice_percent_by_will = vec![(0, 100)];
        learning_mut(&mut rules).episodes_kept = 3;
        for day in 0..3 {
            lost_on(&mut world, &mut brains, &rules, learner, (day, DARK_WOODS));
        }
        let learnt = brains
            .beliefs()
            .into_iter()
            .find(|b| b.body == learner)
            .expect("it came to a belief");
        let Some(Record::Belief {
            kind: lk,
            sign: ls,
            suspects: lsus,
            ..
        }) = brains.memory.get(learnt.record).cloned()
        else {
            panic!("the same kind of record");
        };
        assert_eq!((lk, ls), (kind, Sign::Fear));
        if let Some(dark) = lsus.iter().find(|s| s.clue == Clue::SetOffLight(3)) {
            assert_eq!(*dark, suspects[0], "the same suspect, the same kind");
        }
        // The content's entry removed: nobody holds anything.
        let (mut rules, world, mut brains, ids) = valley(1);
        learning_mut(&mut rules).starting.clear();
        brains.start_beliefs(&world, &rules, ids[0]);
        assert_eq!(brains.beliefs(), []);
    }

    #[test]
    fn without_the_section_nothing_is_learnt() {
        let (mut rules, mut world, mut brains, ids) = valley(1);
        rules.needs.learning = None;
        let before = brains.minds[&ids[0]].clone();
        ill(&mut world, &mut brains, &rules, ids[0], 1);
        brains.sit_among(&[(Pos::new(0, 0), ids.clone())]);
        brains.learn_at_dawn(
            &world,
            &rules,
            (
                &[(Pos::new(0, 0), ids.clone())],
                &[(Pos::new(0, 0), ids.clone())],
            ),
        );
        assert_eq!(brains.minds[&ids[0]], before);
        assert_eq!(brains.news(), []);
        assert_eq!(brains.learning_nanos(), 0);
    }

    /// The proof that the brain reads no hidden number (D59): two worlds
    /// alike but for their camps' fouling and their hearths' counts give
    /// the same episodes, the same beliefs, the same minds.
    #[test]
    fn the_brain_cannot_read_the_fouling_of_its_camp() {
        let run = |fouled: bool| {
            let (mut rules, mut world, mut brains, ids) = valley(2);
            let l = learning_mut(&mut rules);
            l.notice_percent_by_will = vec![(0, 100)];
            l.episodes_kept = 3;
            if fouled {
                let side = place_side(&rules);
                let home = brains.minds[&ids[0]].home_at_dusk;
                let place = crate::illness::place_of(&rules, home);
                world.fouling.insert(place, 1_000_000);
                world.fouling.insert(place_of(home, side), 1_000_000);
            }
            for day in 0..3 {
                ill(&mut world, &mut brains, &rules, ids[0], day);
            }
            on_day(&mut world, 3);
            brains.sit_among(&[(Pos::new(0, 0), ids.clone())]);
            brains.learn_at_dawn(
                &world,
                &rules,
                (
                    &[(Pos::new(0, 0), ids.clone())],
                    &[(Pos::new(0, 0), ids.clone())],
                ),
            );
            let records: Vec<Record> = brains
                .memory
                .records()
                .filter(|(_, r, _)| matches!(r, Record::Episode { .. } | Record::Belief { .. }))
                .map(|(_, r, _)| r.clone())
                .collect();
            let news = brains.news();
            (records, brains.minds.clone(), news)
        };
        let clean = run(false);
        assert_eq!(clean.0.len(), 4, "three episodes and a belief");
        assert_eq!(clean, run(true));
    }

    /// And the code itself (D59): nothing of the brain's code names a
    /// hidden number of illness; only the vivarium reads them, for its
    /// report.
    /// A cough in the night is heard by who lies within its tiles, not by
    /// who lies farther (D68, amended 3 December 2026), and noted in an
    /// episode those nights.
    #[test]
    fn a_cough_is_heard_by_who_lies_near_and_noted() {
        let (rules, mut world, mut brains, ids) = valley(3);
        let (sick, near, far) = (ids[0], ids[1], ids[2]);
        let learning = rules.needs.learning.clone().unwrap();
        let at = world.body(sick).unwrap().pos();
        let place = |world: &mut World, id, dx| {
            let i = world.index_of(id).unwrap();
            world.bodies[i].at = crate::Pos::new(at.x + dx, at.y).centre();
        };
        place(&mut world, near, 2);
        place(&mut world, far, 9);
        on_day(&mut world, 5);
        let i = world.index_of(sick).unwrap();
        world.bodies[i].condition.sick = Some(crate::Sickness::showing(Ailment::Chest, 9));
        brains.hear_coughs(&world, &learning, 5);
        let noted = |brains: &Brains, id| {
            perceive(&world, &rules, &learning, &brains.minds[&id], 6).contains(&Clue::NearCough)
        };
        assert!(noted(&brains, near), "heard at two tiles");
        assert!(!noted(&brains, far), "not at nine");
        assert!(!noted(&brains, sick), "not its own cough");
        assert!(
            !perceive(&world, &rules, &learning, &brains.minds[&near], 5 + 9)
                .contains(&Clue::NearCough),
            "forgotten after its nights"
        );
    }

    /// Kept water drunk is noted by what the drinker's own gestures tell
    /// of it: a hollow it did not fill, one it filled lately, one it
    /// filled before; the oldest known first.
    #[test]
    fn kept_water_drunk_is_noted_by_what_its_own_gestures_tell() {
        let (rules, mut world, mut brains, ids) = valley(1);
        let id = ids[0];
        let learning = rules.needs.learning.clone().unwrap();
        let at = world.body(id).unwrap().pos();
        let (mine, other) = (crate::ItemId(70), crate::ItemId(71));
        let noted = |kind: Option<u8>, brains: &Brains, world: &World, day| {
            let clues = perceive(world, &rules, &learning, &brains.minds[&id], day);
            assert_eq!(
                clues
                    .iter()
                    .find(|c| matches!(c, Clue::DrankKept(_)))
                    .copied(),
                kind.map(Clue::DrankKept)
            );
        };
        on_day(&mut world, 3);
        let fill = Event::WaterFilled {
            body: id,
            hollow: mine,
            ml: 500,
            carried: true,
        };
        let drink = |hollow| Event::DrankFrom {
            body: id,
            hollow,
            at,
            ml: 100,
            carried: true,
            stale: false,
        };
        brains.learn_events(&[fill, drink(mine)], &world, &rules);
        noted(Some(1), &brains, &world, 3);
        on_day(&mut world, 6);
        brains.learn_events(&[drink(mine)], &world, &rules);
        noted(Some(2), &brains, &world, 6);
        on_day(&mut world, 20);
        noted(None, &brains, &world, 20);
        brains.learn_events(&[drink(other)], &world, &rules);
        noted(Some(0), &brains, &world, 20);
    }

    #[test]
    fn no_line_of_the_brain_names_a_hidden_number_of_illness() {
        let sources = [
            include_str!("../brain.rs"),
            include_str!("learning.rs"),
            include_str!("acting.rs"),
            include_str!("problems.rs"),
            include_str!("handwork.rs"),
            include_str!("pooling.rs"),
        ];
        // Spelt in pieces, so that this test does not name them itself.
        let hidden = [
            concat!("foul", "ing("),
            concat!("foul", "ing."),
            concat!("fouled", "_places"),
            concat!("hearth", "_count("),
            concat!("episodes", "_permille"),
            concat!("contagion", "_permille"),
            concat!("hearths", "_for_today"),
            concat!("illness", "_day("),
            // Whether water kept is stale is the world's to know (D57,
            // amended 29 November 2026): nothing shows it to who drinks.
            concat!("water_is", "_stale"),
            concat!("drank", "_stale"),
            concat!("stale", "_days"),
            concat!("stale", "_gut"),
            // The breath and the incubation are the world's (D68).
            concat!("breathes", "("),
            concat!("onset", "_day"),
            concat!(".show", "ing"),
        ];
        for source in sources {
            // Its code, the tests apart (the proof above sets a fouling).
            let code = source.split("\n#[cfg(test)]\nmod tests").next().unwrap();
            let code = code
                .split("\n#[cfg(test)]\npub(super) mod tests")
                .next()
                .unwrap();
            for word in hidden {
                assert!(!code.contains(word), "the brain names {word}");
            }
        }
    }

    /// `id` burnt on `day` with its gauge of pain at `pain`, by something
    /// burning under its feet, awake, its hands empty.
    fn burnt_with(
        world: &mut World,
        brains: &mut Brains,
        rules: &Content,
        (id, pain, day): (BodyId, u8, u64),
    ) {
        on_day(world, day);
        let index = world.index_of(id).unwrap();
        world.bodies[index].condition.pain = pain;
        let at = world.body(id).unwrap().pos();
        let event = Event::Burnt {
            body: id,
            at,
            flames: false,
            held: None,
            under: true,
            asleep: false,
        };
        brains.learn_events(&[event], world, rules);
    }

    fn burning(rules: Content) -> Content {
        rules
            .with_burning(include_str!("../../../../content/burning.ron"))
            .unwrap()
    }

    #[test]
    fn a_burn_of_another_cause_is_believed_beside_and_the_hands_read_it() {
        // Block 4, 15 December 2026 (D59 and D66 amended: one belief a
        // cause, read by its contrast; the coordinator: « the hands read
        // the burn belief exactly as the feet already do », « A belief
        // falls by its own count when the bad comes as often without the
        // cause as with it »): a burnt hand, holding the feet's belief,
        // holds a second one beside it, born of its count alone; the
        // hand's burn is « not done, went badly » for the feet's, never
        // against it; a thing let go without a burn is a good occasion; a
        // foot burnt later the same day counts for the feet, not the hand;
        // a gesture that would have its hands hold such a thing is priced
        // by what its cause adds to the bad; and a count that shows the
        // bad as often without its cause as with it falls at dawn.
        use super::super::causes::{DONE_BAD, NOT_BAD, NOT_GOOD};
        let (rules, mut world, mut brains, ids) = valley(1);
        let rules = burning(rules);
        let id = ids[0];
        let kind = rules.needs.problems.kind_of("burnt").unwrap();
        burnt_with(&mut world, &mut brains, &rules, (id, 70, 3));
        on_day(&mut world, 4);
        let at = world.body(id).unwrap().pos();
        let brand = world.spawn_item("branch", 1500, at);
        assert!(world.set_burning(brand, &rules));
        let held =
            super::super::handwork::kind_of(&world, &rules, world.item(brand).unwrap()).unwrap();
        let index = world.index_of(id).unwrap();
        world.bodies[index].condition.pain = 70;
        let event = Event::Burnt {
            body: id,
            at,
            flames: false,
            held: Some(brand),
            under: false,
            asleep: false,
        };
        brains.learn_events(&[event], &world, &rules);
        let beliefs: Vec<(Vec<Clue>, Held)> = brains.minds[&id]
            .learner
            .beliefs
            .iter()
            .filter(|h| h.kind == kind)
            .map(|h| {
                let clues = suspects(&brains, h.access.record)
                    .iter()
                    .map(|s| s.clue)
                    .collect();
                (clues, *h)
            })
            .collect();
        assert_eq!(beliefs.len(), 2, "one belief a cause");
        let (feet, hand) = (&beliefs[0], &beliefs[1]);
        assert_eq!(feet.0, vec![Clue::Underfoot]);
        assert_eq!(hand.0, vec![Clue::Held(held)]);
        assert_eq!(feet.1.against, 0, "no evidence against the feet's");
        assert_eq!(feet.1.count.lived[super::super::causes::NOT_BAD], 1);
        assert_eq!(hand.1.count.lived[super::super::causes::DONE_BAD], 1);
        // The hands read it, and only it.
        let fears = super::super::fears::hands_fears(
            &world,
            &rules,
            (&brains.minds[&id], &brains.memory),
            at,
        );
        brains.minds.get_mut(&id).unwrap().handwork.fears = fears;
        let branch = held & !(super::super::handwork::FLAMES | super::super::handwork::EMBERS);
        let strike = |on: u16| super::super::Deed {
            gesture: crate::hands::Gesture::Strike,
            on,
            with: branch,
        };
        let mind = &brains.minds[&id];
        assert!(super::super::handwork::priced(mind, strike(held)));
        assert!(!super::super::handwork::priced(mind, strike(branch)));
        // A cold stick taken and let go, no burn: a good occasion, not
        // done, of both.
        let stick = world.spawn_item("branch", 1500, at);
        let holds = |item| Event::BodyHolds { body: id, item };
        brains.learn_events(&[holds(Some(stick)), holds(None)], &world, &rules);
        let count = |brains: &Brains, i: usize| {
            brains.minds[&id]
                .learner
                .beliefs
                .iter()
                .filter(|h| h.kind == kind)
                .nth(i)
                .unwrap()
                .count
        };
        assert_eq!(count(&brains, 0).lived[NOT_GOOD], 1);
        assert_eq!(count(&brains, 1).lived[NOT_GOOD], 1);
        // The hand's fear is what its cause adds: all its holdings burnt,
        // none of the others; in full.
        let price = super::super::fears::pain_price(&world, &rules, 70);
        let fears = super::super::fears::hands_fears(
            &world,
            &rules,
            (&brains.minds[&id], &brains.memory),
            at,
        );
        assert_eq!(fears.0, vec![(vec![Clue::Held(held)], price)]);
        // A foot burnt the same day: the feet's, though the day's episode
        // was the hand's.
        let event = Event::Burnt {
            body: id,
            at,
            flames: false,
            held: None,
            under: true,
            asleep: false,
        };
        brains.learn_events(&[event], &world, &rules);
        assert_eq!(count(&brains, 0).lived[DONE_BAD], 2);
        assert_eq!(count(&brains, 1).lived[NOT_BAD], 1);
        // The hand's count, its burns as often without it as with it
        // (four in five each side), on each side `each_side` times or
        // more: at dawn, it falls.
        let each = rules.needs.causes.as_ref().unwrap().each_side;
        let tally = &mut brains.minds.get_mut(&id).unwrap().learner.beliefs[1].count;
        let season = usize::from(season_of_day(&world, today(&world)));
        tally.live(super::super::causes::DONE_GOOD, season);
        for _ in 0..each {
            tally.live_bad(DONE_BAD, season, 0);
            tally.live_bad(NOT_BAD, season, 0);
        }
        let record = brains.minds[&id].learner.beliefs[1].access.record;
        brains.learn_at_dawn(&world, &rules, (&[], &[]));
        assert!(
            !brains.minds[&id]
                .learner
                .beliefs
                .iter()
                .any(|h| h.access.record == record),
            "cleared by its count"
        );
        assert!(
            brains.minds[&id]
                .learner
                .beliefs
                .iter()
                .any(|h| h.kind == kind),
            "the feet's stays"
        );
    }

    #[test]
    fn the_law_of_the_instant_counts_what_was_there_at_once_and_leaves_a_delayed_cause_to_noticing()
    {
        // Lot D2 (13 December 2026; the project lead: « je suis d'accord
        // avec tout »): what was there at the instant of a mark gone badly
        // is counted from the first time (Annau and Kamin 1961; Cohen
        // 1968: contiguity); what was there only before is left to D59's
        // slow noticing. The same law for every mark; nothing names a
        // cause.
        let (rules, mut world, mut brains, ids) = valley(2);
        let rules = burning(rules);
        let (id, other) = (ids[0], ids[1]);
        let kind = rules.needs.problems.kind_of("burnt").unwrap();
        burnt_with(&mut world, &mut brains, &rules, (id, 70, 3));
        let held = brains.minds[&id]
            .learner
            .beliefs
            .iter()
            .find(|h| h.kind == kind)
            .copied()
            .expect("held at the first burn");
        let clues: Vec<Clue> = suspects(&brains, held.access.record)
            .iter()
            .map(|s| s.clue)
            .collect();
        assert_eq!(
            clues,
            vec![Clue::Underfoot],
            "the season is a stratum, never a cause"
        );
        assert_eq!(held.count.lived[super::super::causes::DONE_BAD], 1);
        let price = super::super::fears::pain_price(&world, &rules, 70);
        assert_eq!(i64::from(held.count.felt), price);
        assert!(
            steps(&mut brains)
                .iter()
                .any(|s| matches!(s, LearnStep::Believed { .. }))
        );
        // A burning step it sees now costs it what it felt: one burn in
        // one, × its price.
        let mind = &brains.minds[&id];
        assert_eq!(
            super::super::fears::underfoot_cost(&world, &rules, (mind, &brains.memory), false),
            price
        );
        // Burnt again: the occasion counts on the belief, no second one.
        burnt_with(&mut world, &mut brains, &rules, (id, 70, 4));
        let mind = &brains.minds[&id];
        assert_eq!(
            mind.learner
                .beliefs
                .iter()
                .filter(|h| h.kind == kind)
                .count(),
            1
        );
        let held = mind
            .learner
            .beliefs
            .iter()
            .find(|h| h.kind == kind)
            .unwrap();
        assert_eq!(held.count.lived[super::super::causes::DONE_BAD], 2);
        assert!(steps(&mut brains).contains(&LearnStep::Marked {
            kind,
            own: true,
            believed: true
        }));
        // A delayed cause: the gut's illness, of what was eaten and drunk
        // before, perceived from memory. Its first mark makes no belief.
        ill(&mut world, &mut brains, &rules, other, 4);
        assert!(brains.minds[&other].carries(gut(&rules)));
        assert!(
            !brains.minds[&other]
                .learner
                .beliefs
                .iter()
                .any(|h| h.kind == gut(&rules))
        );
    }

    #[test]
    fn a_strong_pain_weighs_more_than_a_small_one_and_heard_less_than_lived() {
        // Lot D2: the count's price is the pain felt at the mark (Annau
        // and Kamin 1961: the size of the harm sets the ceiling), on the
        // curve to its own death; told at the fire, it is heard at the
        // count's share × the credit.
        let (rules, mut world, mut brains, ids) = valley(3);
        let rules = burning(rules);
        let kind = rules.needs.problems.kind_of("burnt").unwrap();
        for (&id, pain) in ids.iter().zip([30, 70, 100]) {
            burnt_with(&mut world, &mut brains, &rules, (id, pain, 3));
        }
        let cost = |id: BodyId| {
            let mind = &brains.minds[&id];
            super::super::fears::underfoot_cost(&world, &rules, (mind, &brains.memory), false)
        };
        let (light, blister, worst) = (cost(ids[0]), cost(ids[1]), cost(ids[2]));
        assert!(
            0 < light && light < blister && blister < worst,
            "{light} {blister} {worst}"
        );
        assert_eq!(worst, super::super::fears::death_permille(&world, &rules));
        // Heard from the one whose pain was 70, at full credit: 30 %.
        let count = brains.minds[&ids[1]]
            .learner
            .beliefs
            .iter()
            .find(|h| h.kind == kind)
            .unwrap()
            .count;
        let heard = super::super::fears::heard(&rules, &count, 100);
        assert_eq!(heard.felt, count.felt * 30 / 100);
        assert_eq!(heard.lived, [0; 4], "heard, not lived");
    }
}
