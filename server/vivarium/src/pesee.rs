//! The one weighing in shadow (lot 3.0, 22 December 2026, `--pesee`):
//! at each awake thought, what the rank did first and what the open
//! weighing would choose ([`sim::brain::News::Pesee`]), counted by
//! situation and by the rank's step that answered. A measure written in a
//! file of its own (`*.pesee.json`): the run and its report are as they
//! were.

//!
//! Weighing step 5 (23 December 2026): what the shadow's projection
//! foresees for tonight, for the list the rank follows, set against what
//! happens when the person falls asleep in the night (fed, watered, where
//! it lies), by how long before its sleep the forecast was made; and each
//! of the others it holds, as it imagines it (its bed, its hunger at the
//! fall of the night), against where that one fell asleep and the
//! appetite it had then. The probe reads the world for the truth; the
//! brain never does.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::brain::{Imagined, News, OpenAct, Tonight};
use sim::{BodyId, Content, Pos, World};

/// The forecasts by how long before the sleep they were made: under an
/// hour, one to three, three to six, six and more.
const AHEAD: [&str; 4] = ["under_1h", "1_to_3h", "3_to_6h", "6h_and_more"];

fn ahead(minutes: u64) -> usize {
    match minutes {
        0..60 => 0,
        60..180 => 1,
        180..360 => 2,
        _ => 3,
    }
}

/// A forecast of tonight against the sleep, counted.
#[derive(Debug, Clone, Copy, Default)]
struct Evening {
    forecasts: u64,
    /// Foreseen hungry / truly hungry: both, foreseen only, true only.
    hungry: [u64; 3],
    thirsty: [u64; 3],
    bed_right: u64,
    /// The minutes its bed came later than foreseen, and sooner, summed.
    later_min: u64,
    sooner_min: u64,
    /// Tonight covered as foreseen (carried and seen against the hunger
    /// asked), and of those and of the others, truly hungry at its sleep.
    covered: u64,
    covered_hungry: u64,
    short_hungry: u64,
    /// Summed kilojoules: asked (its own, the small, the grown), carried,
    /// seen, and what the written reserve still wanted.
    asked: [u64; 3],
    carried: u64,
    seen: u64,
    wanted: u64,
}

impl Evening {
    fn json(self) -> Value {
        let both = |c: [u64; 3]| {
            json!({
                "foreseen_and_true": c[0],
                "foreseen_only": c[1],
                "true_only": c[2],
                "neither": self.forecasts - c[0] - c[1] - c[2],
            })
        };
        json!({
            "forecasts": self.forecasts,
            "hungry_at_bed": both(self.hungry),
            "thirsty_at_bed": both(self.thirsty),
            "bed_right": self.bed_right,
            "bed_later_minutes": self.later_min,
            "bed_sooner_minutes": self.sooner_min,
            "tonight_covered": self.covered,
            "covered_and_fell_asleep_hungry": self.covered_hungry,
            "short_and_fell_asleep_hungry": self.short_hungry,
            "asked_kj": {"own": self.asked[0], "small": self.asked[1], "grown": self.asked[2]},
            "carried_kj": self.carried,
            "seen_kj": self.seen,
            "written_reserve_wanted_kj": self.wanted,
        })
    }
}

/// The others imagined against the truth, counted.
#[derive(Debug, Clone, Copy, Default)]
struct OthersTally {
    imagined: u64,
    bed_believed: u64,
    bed_right: u64,
    /// Its hunger imagined less its appetite at its sleep, thousandths of
    /// a point: summed, and summed without sign.
    error: i64,
    error_abs: u64,
}

impl OthersTally {
    fn json(self) -> Value {
        json!({
            "imagined": self.imagined,
            "bed_believed": self.bed_believed,
            "bed_right": self.bed_right,
            "hunger_error_points_mean_milli": self.error.checked_div(i64::try_from(self.imagined).unwrap_or(0)).unwrap_or(0),
            "hunger_error_abs_points_mean_milli": self.error_abs.checked_div(self.imagined).unwrap_or(0),
        })
    }
}

/// A body as the probe last saw it awake.
#[derive(Debug, Clone, Copy)]
struct Awake {
    hungry: bool,
    thirsty: bool,
    appetite: i64,
    asleep: bool,
}

/// The counts of one key: thoughts, judged (the rank's act is one the
/// open weighing proposes), and agreed.
#[derive(Debug, Clone, Copy, Default)]
struct Tally {
    thoughts: u64,
    judged: u64,
    agree: u64,
}

impl Tally {
    fn add(&mut self, judged: bool, agree: bool) {
        self.thoughts += 1;
        self.judged += u64::from(judged);
        self.agree += u64::from(agree);
    }

    fn json(self) -> Value {
        json!({
            "thoughts": self.thoughts,
            "judged": self.judged,
            "agree": self.agree,
            "disagree": self.judged - self.agree,
        })
    }
}

/// The probe of the one weighing in shadow.
#[derive(Debug, Default)]
pub struct PeseeProbe {
    all: Tally,
    by_situation: BTreeMap<String, Tally>,
    by_step: BTreeMap<&'static str, Tally>,
    pairs: BTreeMap<String, u64>,
    courses: u64,
    courses_max: u8,
    stretches: u64,
    others_held: u64,
    /// The forecasts waiting for their sleep: the first of each game hour
    /// for each person; the others imagined, by who is imagined.
    waiting: BTreeMap<BodyId, Vec<(u64, Tonight)>>,
    imagined: BTreeMap<BodyId, Vec<(BodyId, u64, Imagined)>>,
    awake: BTreeMap<BodyId, Awake>,
    evening: [Evening; 4],
    others: [OthersTally; 4],
    others_small: OthersTally,
    others_grown: OthersTally,
    stale: u64,
    per_hour: u64,
    /// A few evenings whole, for the tale of one person: the first
    /// nights with five forecasts or more that asked for a small one.
    tales: Vec<Value>,
}

impl PeseeProbe {
    /// A turn's news.
    pub fn news(&mut self, batch: &[News]) {
        for news in batch {
            let News::Pesee {
                body,
                step,
                rank,
                open,
                away,
                light,
                hungry,
                at,
            } = news
            else {
                continue;
            };
            let judged = *rank != OpenAct::Other;
            let agree = judged && *rank == open.chose;
            let situation = format!(
                "{} {} {}",
                if *away { "away" } else { "camp" },
                ["day", "evening", "dark"][usize::from((*light).min(2))],
                if *hungry { "hungry" } else { "fed" },
            );
            self.all.add(judged, agree);
            self.by_situation
                .entry(situation)
                .or_default()
                .add(judged, agree);
            self.by_step.entry(step).or_default().add(judged, agree);
            *self
                .pairs
                .entry(format!("{} > {}", rank.name(), open.chose.name()))
                .or_default() += 1;
            self.courses += u64::from(open.courses);
            self.courses_max = self.courses_max.max(open.courses);
            self.stretches += u64::from(open.stretches);
            self.others_held += u64::from(open.others_held);
            // The forecast of the list the rank follows, the first of each
            // game hour.
            let hour = at / self.per_hour.max(1);
            let k = OpenAct::ALL.iter().position(|a| a == rank).unwrap_or(6);
            if let Some(tonight) = open.tonight[k].filter(|_| judged) {
                let list = self.waiting.entry(*body).or_default();
                if list
                    .last()
                    .is_none_or(|l| l.0 / self.per_hour.max(1) != hour)
                {
                    list.push((*at, tonight));
                }
            }
            for o in open.others.iter().flatten() {
                let list = self.imagined.entry(o.who).or_default();
                if !list
                    .iter()
                    .any(|l| l.0 == *body && l.1 / self.per_hour.max(1) == hour)
                {
                    list.push((*body, *at, *o));
                }
            }
        }
    }

    /// A tick: who falls asleep in the night closes the forecasts made
    /// of its evening, its own and those others imagined of it.
    #[allow(
        clippy::too_many_lines,
        reason = "each sleeper's forecasts closed and counted, top to bottom"
    )]
    pub fn tick(&mut self, world: &World, content: &Content) {
        let per_day = world.calendar().ticks_per_day().max(1);
        self.per_hour = (per_day / 24).max(1);
        let now = world.tick().0;
        let night = world.is_night(content);
        let reach = i32::try_from(content.needs.camps.chain_tiles).unwrap_or(i32::MAX);
        let near = |a: Pos, b: Pos| (a.x - b.x).abs() <= reach && (a.y - b.y).abs() <= reach;
        let minutes = |from: u64| now.saturating_sub(from) * 1_440 / per_day;
        for b in world.bodies() {
            let c = b.condition();
            let id = b.id();
            if !c.asleep {
                self.awake.insert(
                    id,
                    Awake {
                        hungry: c.hungry(&content.needs),
                        thirsty: c.thirst_felt(&content.needs) > 0,
                        appetite: i64::from(c.hunger.points()) * 1000,
                        asleep: false,
                    },
                );
                continue;
            }
            let Some(was) = self.awake.get_mut(&id).filter(|a| !a.asleep) else {
                continue;
            };
            was.asleep = true;
            if !night {
                continue;
            }
            let was = *was;
            let waiting = self.waiting.remove(&id).unwrap_or_default();
            if self.tales.len() < 40
                && waiting.len() >= 5
                && waiting.iter().any(|(_, f)| f.asked_kj[1] > 0)
            {
                self.tales.push(json!({
                    "body": id.0,
                    "day": now / per_day,
                    "fell_asleep_minute_of_day": now % per_day * 1_440 / per_day,
                    "at": [b.pos().x, b.pos().y],
                    "hungry": was.hungry,
                    "thirsty": was.thirsty,
                    "forecasts": waiting.iter().map(|(at, f)| json!({
                        "minutes_before_sleep": minutes(*at),
                        "to_bed": f.to_bed,
                        "hungry": f.hungry,
                        "thirsty": f.thirsty,
                        "bed": [f.bed.x, f.bed.y],
                        "asked_kj": f.asked_kj,
                        "carried_kj": f.carried_kj,
                        "seen_kj": f.seen_kj,
                        "written_reserve_wanted_kj": f.wanted_kj,
                    })).collect::<Vec<_>>(),
                }));
            }
            for (at, f) in waiting {
                let m = minutes(at);
                if m > 1_440 {
                    self.stale += 1;
                    continue;
                }
                let e = &mut self.evening[ahead(m)];
                e.forecasts += 1;
                let both = |foreseen: bool, truly: bool, c: &mut [u64; 3]| match (foreseen, truly) {
                    (true, true) => c[0] += 1,
                    (true, false) => c[1] += 1,
                    (false, true) => c[2] += 1,
                    (false, false) => {}
                };
                both(f.hungry, was.hungry, &mut e.hungry);
                both(f.thirsty, was.thirsty, &mut e.thirsty);
                e.bed_right += u64::from(near(f.bed, b.pos()));
                e.later_min += m.saturating_sub(u64::from(f.to_bed));
                e.sooner_min += u64::from(f.to_bed).saturating_sub(m);
                let asked: u64 = f.asked_kj.iter().map(|k| u64::from(*k)).sum();
                let covered = u64::from(f.carried_kj) + u64::from(f.seen_kj) >= asked;
                e.covered += u64::from(covered);
                e.covered_hungry += u64::from(covered && was.hungry);
                e.short_hungry += u64::from(!covered && was.hungry);
                for (sum, k) in e.asked.iter_mut().zip(f.asked_kj) {
                    *sum += u64::from(k);
                }
                e.carried += u64::from(f.carried_kj);
                e.seen += u64::from(f.seen_kj);
                e.wanted += u64::from(f.wanted_kj);
            }
            for (_, at, o) in self.imagined.remove(&id).unwrap_or_default() {
                let m = minutes(at);
                if m > 1_440 {
                    self.stale += 1;
                    continue;
                }
                let error = o.hunger - was.appetite;
                let size = if o.small {
                    &mut self.others_small
                } else {
                    &mut self.others_grown
                };
                for t in [&mut self.others[ahead(m)], size] {
                    t.imagined += 1;
                    t.bed_believed += u64::from(o.bed.is_some());
                    t.bed_right += u64::from(o.bed.is_some_and(|bed| near(bed, b.pos())));
                    t.error += error;
                    t.error_abs += error.unsigned_abs();
                }
            }
        }
    }

    /// The report.
    #[must_use]
    pub fn json(&self) -> Value {
        json!({
            "all": self.all.json(),
            "by_situation": self.by_situation.iter().map(|(k, t)| (k.clone(), t.json())).collect::<serde_json::Map<_, _>>(),
            "by_step": self.by_step.iter().map(|(k, t)| ((*k).to_string(), t.json())).collect::<serde_json::Map<_, _>>(),
            "rank_then_open": self.pairs,
            "courses_per_thought_permille": (self.courses * 1000).checked_div(self.all.thoughts).unwrap_or(0),
            "courses_max": self.courses_max,
            "stretches_per_thought_permille": (self.stretches * 1000).checked_div(self.all.thoughts).unwrap_or(0),
            "others_held_per_thought_permille": (self.others_held * 1000).checked_div(self.all.thoughts).unwrap_or(0),
            "tonight_by_time_before_sleep": AHEAD.iter().zip(self.evening).map(|(k, e)| ((*k).to_string(), e.json())).collect::<serde_json::Map<_, _>>(),
            "others_by_time_before_their_sleep": AHEAD.iter().zip(self.others).map(|(k, t)| ((*k).to_string(), t.json())).collect::<serde_json::Map<_, _>>(),
            "others_small": self.others_small.json(),
            "others_grown": self.others_grown.json(),
            "forecasts_older_than_a_journee": self.stale,
            "tales": self.tales,
        })
    }
}
