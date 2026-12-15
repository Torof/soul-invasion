//! The counters of the thought's moments (lot P0 of the thought, 14
//! December 2026; the study `pensee-faisable`, § 4): an idea come, for
//! now or for later; replace; finish first; set aside; let go, by cause;
//! take up again; the good errors (the stale idea, stubbornness); the bugs
//! (the loop, the back-and-forth with nothing new between, a cut with
//! nothing in its place, the frozen); the gestures cut; the shadow's cost.
//!
//! Two columns. **The rank**: what happened, read from the objective slot's
//! news and each thought's ([`News::Thought`]): the « before » on main. A
//! moment the rank does not have is 0 by construction. **The shadow**: what
//! the weighing by sequences would have chosen at the same thoughts
//! (`--shadow`), deciding nothing. Section `objectives.thought` of the
//! JSON (`docs/10`).

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::BodyId;
use sim::brain::{
    Idea, Moment, News, ObjectiveEnd, ObjectiveStep, Root, Shade, ShadowKey, Shadowed, Wake,
};

/// The causes of a thought that bring nothing new: no thing seen, heard,
/// arrived at, refused, no light changed, no need past a line.
fn nothing_new(cause: Wake) -> bool {
    matches!(cause, Wake::Again | Wake::Timer | Wake::Other)
}

/// An objective that left the slot at a tick, waiting for what takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Left {
    id: u32,
    root: Option<Root>,
    /// `None`: set to wait.
    how: Option<ObjectiveEnd>,
    at: u64,
}

/// One person's thread through its thoughts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Thread {
    /// The objective in the slot, and the tick it took it.
    active: Option<(u32, u64)>,
    /// The one that left it at the last tick it changed.
    left: Option<Left>,
    /// The last that left, how, and its journée; the one before it.
    last_left: Option<(u32, Option<ObjectiveEnd>, u64)>,
    before_left: Option<(u32, u64)>,
    /// One cut within a tick of being taken, and when.
    cut: Option<(u32, u64)>,
    /// The cause of its last thought, and its tick.
    cause: Option<(Wake, u64)>,
    /// The shadow's last firsts: the last and the one before, with their
    /// ticks; one cut within a tick of being chosen.
    shade: Option<(ShadowKey, u64)>,
    shade_before: Option<(ShadowKey, u64)>,
    shade_cut: Option<(ShadowKey, u64)>,
}

/// The counters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Thoughts {
    per_day: u64,
    threads: BTreeMap<BodyId, Thread>,
    /// Those whose objective left the slot at the batch's tick: read at
    /// its end, only them (a tick's batch, a million and a half a run).
    pending: Vec<BodyId>,
    roots: BTreeMap<(BodyId, u32), Root>,
    // The rank.
    idea_now: u64,
    replace: u64,
    loop_cut: u64,
    loop_taken_again: u64,
    /// Of `loop_cut`, those ended by their need gone or their want come:
    /// an act done at once (a drink, a mouthful), not a loop (lot P1).
    loop_cut_done: u64,
    back_and_forth: u64,
    cut_nothing: u64,
    gestures_cut: u64,
    gesture_minutes: u64,
    // The shadow.
    shadow_on: bool,
    weighed: u64,
    outside: u64,
    by_moment: BTreeMap<&'static str, u64>,
    differs: u64,
    differs_by: BTreeMap<String, u64>,
    differs_by_hour: [u64; 24],
    ideas: [u64; 3],
    finish_minutes: u64,
    above_margin: i64,
    replaced_by_shadow: u64,
    stubborn: u64,
    frozen: u64,
    shadow_cut_nothing: u64,
    resumes_planned: u64,
    resume_minutes: u64,
    shadow_loop_cut: u64,
    shadow_loop_again: u64,
    shadow_back_and_forth: u64,
    sequences: u64,
    sequences_max: u8,
    paths: u64,
}

impl Thoughts {
    /// The ticks of a game day, for the hours.
    pub fn day_ticks(&mut self, per_day: u64) {
        self.per_day = per_day.max(1);
    }

    fn day(&self, at: u64) -> u64 {
        at / self.per_day.max(1)
    }

    /// One news, in the order the brain told it.
    pub fn news(&mut self, news: &News) {
        match news {
            News::Thought {
                body,
                cause,
                gesture_cut,
                shadow,
                at,
            } => {
                self.flush(*body, *at);
                self.threads.entry(*body).or_default().cause = Some((*cause, *at));
                if let Some(minutes) = gesture_cut {
                    self.gestures_cut += 1;
                    self.gesture_minutes += minutes;
                }
                match shadow {
                    Shadowed::Off => {}
                    Shadowed::Outside => {
                        self.shadow_on = true;
                        self.outside += 1;
                    }
                    Shadowed::Weighed(shade) => {
                        self.shadow_on = true;
                        self.shade(*body, *cause, shade, *at);
                    }
                }
            }
            News::Objective { body, id, step, at } => {
                let (body, id, at) = (*body, *id, *at);
                match step {
                    ObjectiveStep::Born { root, means, .. } => {
                        self.roots.insert((body, id), *root);
                        let unlabelled = matches!(means, sim::brain::Means::Unlabelled);
                        self.take(body, (id, Some(*root)), unlabelled, at);
                    }
                    ObjectiveStep::Resumed => {
                        let root = self.roots.get(&(body, id)).copied();
                        self.take(body, (id, root), false, at);
                    }
                    ObjectiveStep::Interrupted { .. } => self.leave(body, id, None, at),
                    ObjectiveStep::Ended { how, .. } => {
                        self.leave(body, id, Some(*how), at);
                        self.roots.remove(&(body, id));
                    }
                    ObjectiveStep::Means { .. } => {}
                }
            }
            _ => {}
        }
    }

    /// A batch's end: what left the slot with nothing taking it.
    pub fn end_of_batch(&mut self) {
        let mut pending = std::mem::take(&mut self.pending);
        for body in pending.drain(..) {
            self.flush(body, u64::MAX);
        }
        self.pending = pending;
    }

    /// What left at an earlier tick than `at`, with nothing taking the
    /// slot: a cut with nothing in its place.
    fn flush(&mut self, body: BodyId, at: u64) {
        let Some(thread) = self.threads.get_mut(&body) else {
            return;
        };
        if let Some(left) = thread.left
            && left.at != at
        {
            thread.left = None;
            if matches!(left.how, None | Some(ObjectiveEnd::Dropped)) {
                self.cut_nothing += 1;
            }
        }
    }

    fn leave(&mut self, body: BodyId, id: u32, how: Option<ObjectiveEnd>, at: u64) {
        self.flush(body, at);
        let root = self.roots.get(&(body, id)).copied();
        let day = self.day(at);
        let thread = self.threads.entry(body).or_default();
        let Some((active, since)) = thread.active.filter(|(a, _)| *a == id) else {
            return;
        };
        let _ = active;
        thread.active = None;
        if at <= since + 1 {
            self.loop_cut += 1;
            if matches!(how, Some(ObjectiveEnd::Ceased | ObjectiveEnd::Reached)) {
                self.loop_cut_done += 1;
            }
            thread.cut = Some((id, at));
        }
        thread.left = Some(Left { id, root, how, at });
        thread.last_left = Some((id, how, day));
        self.pending.push(body);
    }

    fn take(&mut self, body: BodyId, (id, root): (u32, Option<Root>), unlabelled: bool, at: u64) {
        self.flush(body, at);
        let day = self.day(at);
        let thread = self.threads.entry(body).or_default();
        if let Some(left) = thread.left.take()
            && left.id != id
        {
            if unlabelled {
                self.cut_nothing += 1;
            } else if left.root != root {
                self.idea_now += 1;
                if left.how == Some(ObjectiveEnd::Dropped) {
                    self.replace += 1;
                }
            }
        }
        match thread.cut {
            Some((cut, _)) if cut == id => {
                self.loop_taken_again += 1;
                thread.cut = None;
            }
            Some((_, when)) if when != at => thread.cut = None,
            _ => {}
        }
        // A, then B, then A in the same journée, B neither ceased, reached
        // nor refused, and nothing new woke the thought back to A.
        if let (Some((a, a_day)), Some((_, how_b, b_day))) = (thread.before_left, thread.last_left)
            && a == id
            && a_day == day
            && b_day == day
            && matches!(
                how_b,
                None | Some(ObjectiveEnd::Dropped | ObjectiveEnd::Replaced)
            )
            && thread
                .cause
                .is_some_and(|(cause, when)| when == at && nothing_new(cause))
        {
            self.back_and_forth += 1;
        }
        thread.before_left = thread.last_left.map(|(b, _, d)| (b, d));
        thread.active = Some((id, at));
    }

    fn shade(&mut self, body: BodyId, cause: Wake, shade: &Shade, at: u64) {
        self.weighed += 1;
        *self.by_moment.entry(shade.moment.name()).or_default() += 1;
        if shade.first != shade.rank {
            self.differs += 1;
            *self
                .differs_by
                .entry(format!("{}>{}", shade.step, shade.moment.name()))
                .or_default() += 1;
            let hour = (at % self.per_day.max(1)) * 24 / self.per_day.max(1);
            self.differs_by_hour[usize::try_from(hour).unwrap_or(0).min(23)] += 1;
        }
        if let Some(idea) = shade.idea {
            self.ideas[match idea {
                Idea::Now => 0,
                Idea::Later => 1,
                Idea::Left => 2,
            }] += 1;
        }
        self.finish_minutes += shade.finish_minutes;
        if shade.moment == Moment::Replace {
            self.replaced_by_shadow += 1;
            self.above_margin += shade.above_margin;
        }
        self.stubborn += u64::from(shade.stubborn);
        self.frozen += u64::from(shade.frozen);
        self.shadow_cut_nothing += u64::from(shade.cut_nothing);
        if let Some(minutes) = shade.resume_after {
            self.resumes_planned += 1;
            self.resume_minutes += minutes;
        }
        self.sequences += u64::from(shade.sequences);
        self.sequences_max = self.sequences_max.max(shade.sequences);
        self.paths += shade.paths;
        let day = self.day(at);
        let per_day = self.per_day.max(1);
        let thread = self.threads.entry(body).or_default();
        if let Some((last, when)) = thread.shade
            && last != shade.first
        {
            if at <= when + 1 {
                self.shadow_loop_cut += 1;
                thread.shade_cut = Some((last, at));
            }
            if let Some((before, before_at)) = thread.shade_before
                && before == shade.first
                && before_at / per_day == day
                && nothing_new(cause)
            {
                self.shadow_back_and_forth += 1;
            }
        }
        match thread.shade_cut {
            Some((cut, _)) if cut == shade.first => {
                self.shadow_loop_again += 1;
                thread.shade_cut = None;
            }
            Some((_, when)) if when != at => thread.shade_cut = None,
            _ => {}
        }
        if thread.shade.is_none_or(|(last, _)| last != shade.first) {
            thread.shade_before = thread.shade;
        }
        thread.shade = Some((shade.first, at));
    }

    /// The section, with the slot's own counts it reads beside.
    #[must_use]
    pub fn json(&self, (interrupted, resumed): (u64, u64), ends: &BTreeMap<String, u64>) -> Value {
        let end = |k: &str| ends.get(k).copied().unwrap_or(0);
        let weighed = self.weighed.max(1);
        json!({
            "rank": {
                "idea_now": self.idea_now,
                "idea_later": 0,
                "replace": self.replace,
                "finish_first": 0,
                "set_aside_label": interrupted,
                "let_go": {
                    "need_gone": end("ceased"),
                    "impossible": end("refused"),
                    "pushed_out_of_the_basket": end("replaced"),
                    "without_root": end("dropped"),
                    "worth_less_than_enduring": 0,
                },
                "taken_up_again": { "from_plan": 0, "by_chance": resumed },
                "stale_idea": end("refused"),
                "stubborn": 0,
                "loop_cut": self.loop_cut,
                "loop_taken_again": self.loop_taken_again,
                "loop_cut_done_at_once": self.loop_cut_done,
                "back_and_forth": self.back_and_forth,
                "cut_with_nothing": self.cut_nothing,
                "frozen": 0,
                "gestures_cut": self.gestures_cut,
                "gesture_minutes_lost": self.gesture_minutes,
            },
            "shadow": {
                "on": self.shadow_on,
                "weighed": self.weighed,
                "outside_the_group": self.outside,
                "by_moment": Moment::ALL.iter().map(|m| (m.name(), self.by_moment.get(m.name()).copied().unwrap_or(0))).collect::<BTreeMap<_, _>>(),
                "otherwise": self.differs,
                "otherwise_permille": self.differs * 1000 / weighed,
                "otherwise_by_step_and_moment": self.differs_by,
                "otherwise_by_hour": self.differs_by_hour,
                "idea": { "now": self.ideas[0], "later": self.ideas[1], "left": self.ideas[2] },
                "finish_first_minutes": self.finish_minutes,
                "replace_above_margin_permille": self.above_margin / 1000 / i64::try_from(self.replaced_by_shadow.max(1)).unwrap_or(1),
                "stubborn": self.stubborn,
                "frozen": self.frozen,
                "cut_with_nothing": self.shadow_cut_nothing,
                "taken_up_again_planned": self.resumes_planned,
                "taken_up_again_after_minutes": self.resume_minutes / self.resumes_planned.max(1),
                "loop_cut": self.shadow_loop_cut,
                "loop_taken_again": self.shadow_loop_again,
                "back_and_forth": self.shadow_back_and_forth,
                "sequences_per_thought_milli": self.sequences * 1000 / weighed,
                "sequences_max": self.sequences_max,
                "paths_searched": self.paths,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::Pos;
    use sim::brain::{Means, Origin, ShadowKind, Want};

    const BODY: BodyId = BodyId(3);

    fn born(id: u32, root: Root, means: Means, at: u64) -> News {
        News::Objective {
            body: BODY,
            id,
            step: ObjectiveStep::Born {
                want: Want::Cease,
                whom: BODY,
                root,
                parent: None,
                means,
                source: Origin::Written,
            },
            at,
        }
    }

    fn step(id: u32, step: ObjectiveStep, at: u64) -> News {
        News::Objective {
            body: BODY,
            id,
            step,
            at,
        }
    }

    fn interrupted(id: u32, at: u64) -> News {
        step(id, ObjectiveStep::Interrupted { cost_minutes: 0 }, at)
    }

    fn thought(cause: Wake, at: u64) -> News {
        News::Thought {
            body: BODY,
            cause,
            gesture_cut: None,
            shadow: Shadowed::Off,
            at,
        }
    }

    fn counted(batches: &[&[News]]) -> Value {
        let mut t = Thoughts::default();
        t.day_ticks(1000);
        for batch in batches {
            for news in *batch {
                t.news(news);
            }
            t.end_of_batch();
        }
        t.json((0, 0), &BTreeMap::new())
    }

    #[test]
    fn an_idea_taking_the_slot_from_another_root_is_now_and_a_replace_when_the_other_is_let_go() {
        let json = counted(&[
            &[born(0, Root::NoneFound, Means::GatherStore, 1)],
            &[
                step(
                    0,
                    ObjectiveStep::Ended {
                        how: ObjectiveEnd::Dropped,
                        cost_minutes: 4,
                    },
                    5,
                ),
                born(1, Root::Thirst, Means::ToKnownWater, 5),
            ],
        ]);
        assert_eq!(json["rank"]["idea_now"], 1);
        assert_eq!(json["rank"]["replace"], 1);
        assert_eq!(json["rank"]["cut_with_nothing"], 0);
    }

    #[test]
    fn a_choice_cut_within_a_tick_is_a_loop_and_taken_again_at_the_next_thought() {
        let json = counted(&[
            &[born(0, Root::Hunger, Means::GatherHungry, 10)],
            &[
                interrupted(0, 11),
                born(1, Root::Thirst, Means::ToKnownWater, 11),
            ],
            &[step(0, ObjectiveStep::Resumed, 40)],
        ]);
        assert_eq!(json["rank"]["loop_cut"], 1);
        assert_eq!(json["rank"]["loop_taken_again"], 1);
    }

    #[test]
    fn back_and_forth_needs_nothing_new_between() {
        let go = |cause: Wake| {
            counted(&[
                &[born(0, Root::Hunger, Means::GatherHungry, 10)],
                &[
                    interrupted(0, 100),
                    born(1, Root::Thirst, Means::ToKnownWater, 100),
                ],
                &[
                    thought(cause, 200),
                    interrupted(1, 200),
                    step(0, ObjectiveStep::Resumed, 200),
                ],
            ])
        };
        assert_eq!(go(Wake::Again)["rank"]["back_and_forth"], 1);
        // Woken by an arrival: something new between.
        assert_eq!(go(Wake::Arrived)["rank"]["back_and_forth"], 0);
    }

    #[test]
    fn an_objective_leaving_the_slot_to_nothing_is_a_cut_with_nothing() {
        let json = counted(&[
            &[born(0, Root::Hunger, Means::GatherHungry, 1)],
            &[interrupted(0, 7)],
            &[born(1, Root::Thirst, Means::ToKnownWater, 9)],
            &[
                interrupted(1, 30),
                born(2, Root::NoneFound, Means::Unlabelled, 30),
            ],
        ]);
        assert_eq!(json["rank"]["cut_with_nothing"], 2);
        assert_eq!(json["rank"]["idea_now"], 0);
    }

    #[test]
    fn a_gesture_cut_counts_its_minutes() {
        let mut t = Thoughts::default();
        t.news(&News::Thought {
            body: BODY,
            cause: Wake::Need,
            gesture_cut: Some(4),
            shadow: Shadowed::Off,
            at: 3,
        });
        let json = t.json((0, 0), &BTreeMap::new());
        assert_eq!(json["rank"]["gestures_cut"], 1);
        assert_eq!(json["rank"]["gesture_minutes_lost"], 4);
        assert_eq!(json["shadow"]["on"], false);
    }

    fn shade(first: ShadowKind, rank: ShadowKind, moment: Moment) -> Shade {
        let key = |kind| ShadowKey {
            kind,
            at: Pos::new(1, 1),
        };
        Shade {
            step: "thirst",
            rank: key(rank),
            first: key(first),
            moment,
            idea: Some(Idea::Later),
            finish_minutes: 0,
            above_margin: 0,
            stubborn: false,
            frozen: false,
            cut_nothing: false,
            resume_after: None,
            sequences: 5,
            paths: 0,
        }
    }

    fn shaded(cause: Wake, shade: Shade, at: u64) -> News {
        News::Thought {
            body: BODY,
            cause,
            gesture_cut: None,
            shadow: Shadowed::Weighed(shade),
            at,
        }
    }

    #[test]
    fn the_shadow_counts_where_it_would_have_chosen_otherwise_and_its_own_loops() {
        let store = shade(ShadowKind::Store, ShadowKind::Drink, Moment::Continue);
        let drink = shade(ShadowKind::Drink, ShadowKind::Drink, Moment::SetAside);
        let json = counted(&[
            &[shaded(Wake::Need, store, 1500)],
            &[shaded(Wake::Again, drink, 1501)],
            &[shaded(Wake::Again, store, 1600)],
        ]);
        let s = &json["shadow"];
        assert_eq!(s["on"], true);
        assert_eq!(s["weighed"], 3);
        assert_eq!(s["otherwise"], 2);
        assert_eq!(s["otherwise_by_step_and_moment"]["thirst>continue"], 2);
        assert_eq!(s["otherwise_by_hour"][12], 1, "tick 500 of 1000: noon");
        assert_eq!(s["otherwise_by_hour"][14], 1);
        assert_eq!(s["by_moment"]["set_aside"], 1);
        assert_eq!(s["idea"]["later"], 3);
        assert_eq!(s["loop_cut"], 1);
        assert_eq!(s["loop_taken_again"], 1);
        assert_eq!(s["back_and_forth"], 1);
        assert_eq!(s["sequences_per_thought_milli"], 5000);
    }
}
