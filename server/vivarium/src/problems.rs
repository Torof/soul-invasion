//! The problems under glass (D50 and D57, amended 26 November 2026): the
//! refusals of the world the bodies lived and remembered, the trials of
//! the hands begun from them and how each ended, and what the lead reads
//! beside them: the first container, the carriers and the mean will
//! cycle by cycle, the free draws of the hands. Section `problems` of the
//! JSON (`docs/10`), new keys only.
//!
//! Since 29 November 2026 (D57 amended, the judge names no gesture), its
//! object `judge`: what each kept trial kept, whether it is the deed the
//! written way names for its problem or another (a superstition), how
//! long each tribe took to keep a true answer, how often the deeds kept
//! are done again and what the superstitions cost.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::brain::{Brains, CarryStep, CountStep, Deed, LookHow, LookStep, News, ProblemStep};
use sim::content::Content;
use sim::hands::Gesture;
use sim::{BodyId, World};

use crate::Person;
use crate::hands::{HandsProbe, carries_container, deed_name};

/// One kind's counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KindCount {
    /// Times lived.
    pub lived: u64,
    /// Of them, lived feeling its day's hunger ([`hungry`](sim::brain::feels_hungry)).
    pub lived_hungry: u64,
    /// Times a body whose will made it try could not begin (not free, or
    /// nothing new around): the problem waits on its list.
    pub waited: u32,
    /// Trials of the hands begun from it.
    pub began: u32,
    /// Of them, begun there and then, where it was lived.
    pub began_on_the_spot: u32,
    /// Of them, begun at the nightfall's free moment.
    pub began_later: u32,
    /// Of them, aimed first at deeds told with the same problem.
    pub began_heard: u32,
    /// Trials kept.
    pub kept: u32,
    /// Trials given up.
    pub abandoned: u32,
    /// Trials ended unjudged, nothing new tried.
    pub untried: u32,
    /// Trials ended unjudged, their season over.
    pub lapsed: u32,
}

/// A cycle's end.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CycleRow {
    /// The living, infants aside.
    pub living: u32,
    /// Of them, carrying a container.
    pub carriers: u32,
    /// Their wills summed.
    pub will_sum: u64,
}

/// The probe.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProblemsProbe {
    /// By kind, the content's index.
    pub kinds: BTreeMap<u8, KindCount>,
    /// The living counted each day: the person-days.
    pub person_days: u64,
    /// The last day counted.
    last_day: u64,
    /// By cycle.
    pub cycles: BTreeMap<u64, CycleRow>,
    /// The content's kinds, each its refusal: none when off.
    pub names: Vec<String>,
    /// What the judge kept and what it costs (D57, amended 29 November
    /// 2026).
    pub judge: JudgeProbe,
    /// The act « carry home and lay » (the store found, 21 December 2026).
    pub carry: CarryProbe,
}

/// The act « carry home and lay » (the store found, 21 December 2026):
/// drawn in trials, kept (the day, who, the problem), held from the kit,
/// fallen (the day, who), faded, and who holds it at the last cycle's
/// end.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CarryProbe {
    drawn: u64,
    told: u64,
    kept: Vec<(u64, BodyId, u8)>,
    fell: Vec<(u64, BodyId)>,
    faded: u64,
    holders: Vec<BodyId>,
}

impl CarryProbe {
    fn step(&mut self, body: BodyId, step: &CarryStep, day: u64) {
        match *step {
            CarryStep::Drawn => self.drawn += 1,
            CarryStep::Told => self.told += 1,
            CarryStep::Kept { problem } => self.kept.push((day, body, problem)),
            CarryStep::Fell { .. } => self.fell.push((day, body)),
            CarryStep::Faded { .. } => self.faded += 1,
        }
    }

    fn json(&self, names: &[String]) -> Value {
        let name = |k: u8| names.get(usize::from(k)).cloned().unwrap_or_default();
        json!({
            "drawn": self.drawn,
            "told": self.told,
            "kept": self.kept.iter().map(|&(day, b, k)| json!({"day": day, "body": b.0, "problem": name(k)})).collect::<Vec<_>>(),
            "fell": self.fell.iter().map(|&(day, b)| json!({"day": day, "body": b.0})).collect::<Vec<_>>(),
            "faded": self.faded,
            "holders_end": self.holders.iter().map(|b| b.0).collect::<Vec<_>>(),
        })
    }
}

/// One kept trial's deeds, as its hands said them (`News::DeedKept`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptTrial {
    /// The day.
    pub day: u64,
    /// Who.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// The kind of problem its trial was begun from.
    pub kind: Option<u8>,
    /// Its trial began aimed at deeds told with the same problem.
    pub heard: bool,
    /// Each deed kept, named, and whether it is a superstition.
    pub deeds: Vec<(String, bool)>,
    /// The tick of its news: its deeds are said together.
    at: u64,
}

/// What the judge kept and what it costs (D57, amended 29 November 2026).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JudgeProbe {
    /// The run's judge: `problems.judge_on_outcome`.
    pub on_outcome: bool,
    /// The game minutes of a gesture but a taking up (`hands.gesture_minutes`).
    gesture_minutes: u64,
    /// The trials kept, in order.
    pub kept: Vec<KeptTrial>,
    /// The last trial begun by each body from each kind: on a tale or not.
    began_heard: BTreeMap<(BodyId, u8), bool>,
    /// By (tribe, kind): the first day the problem was lived, and the
    /// first day a true answer was kept.
    pub first: BTreeMap<(u8, u8), (u64, Option<u64>)>,
    /// Each deed kept by each body: a superstition or not, and the times
    /// its hands had done it when last counted.
    tracked: BTreeMap<(BodyId, Deed), (bool, u32)>,
    /// The days counted.
    last_day: u64,
    /// The living keepers counted each day.
    pub keeper_days: u64,
    /// Gestures of deeds kept done again, true answers and their chains.
    pub redone_true: u64,
    /// Of them, superstitions.
    pub redone_superstition: u64,
    /// Game minutes of the gestures of true answers done again.
    pub minutes_true: u64,
    /// Game minutes of the superstitions done again.
    pub minutes_superstition: u64,
    /// What became of each deed kept (piece 3 of fire, 2 December 2026:
    /// does experience undo a superstition?): the problem its trial began
    /// from, the day kept, the day its body no longer held it while
    /// alive, the times it was done again.
    fate: BTreeMap<(BodyId, Deed), Fate>,
    /// The count of what follows (D66): each deed kept, its count's life.
    pub counts: CountProbe,
}

/// What became of each deed kept under the count of what follows (D66):
/// fell, faded, held, its cost; the counts told and heard.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CountProbe {
    /// Each deed kept, in order.
    lives: Vec<CountLife>,
    /// The lives still open, by body and deed.
    open: BTreeMap<(BodyId, Deed), usize>,
    /// Counts told at a fire, of them told as fallen, and their listeners.
    told: u64,
    told_fell: u64,
    told_listeners: u64,
    /// Counts heard by one who keeps the same deed, of them fallen.
    heard: u64,
    heard_fell: u64,
    /// The acts of the ways of doing kept its weighing chose (lot 1 of
    /// « apprendre », 16 December 2026), by the kind of act.
    chosen: BTreeMap<String, u64>,
    /// The `each_side` of the content (0: the count is off).
    each_side: u32,
    /// The looks (lot 2 of « apprendre »).
    looks: LookProbe,
    /// Seeing is learning (lot 3a of « apprendre »): the occasions seen,
    /// gone well and badly, and the deeds kept by sight.
    seen: SeenProbe,
}

/// The deeds learnt by sight (lot 3a of « apprendre », 17 December 2026):
/// occasions seen gone well and badly, and each deed a body's hands kept
/// from what it saw: the day, who saw, who did it, the deed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct SeenProbe {
    good: u64,
    bad: u64,
    learnt: Vec<(u64, BodyId, BodyId, String)>,
}

/// The looks far (lot 2 of « apprendre », 17 December 2026): by how they
/// came (leg, chosen, drawn) and the land around (0 rising, 1 neither, 2
/// falling all around): how many, how many brought anything, and their
/// gain summed (per mille of a day of need); the waters and woods they
/// found; the looks chosen, of them elsewhere than where it stood; the
/// counts of looks fallen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct LookProbe {
    looks: [[u64; 3]; 3],
    gaining: [[u64; 3]; 3],
    gain: [[i64; 3]; 3],
    waters: u64,
    woods: u64,
    chosen: u64,
    chosen_elsewhere: u64,
    fell: u64,
}

impl LookProbe {
    fn step(&mut self, step: &LookStep) {
        match *step {
            LookStep::Looked {
                how,
                height,
                waters,
                woods,
                gain,
            } => {
                let h = match how {
                    LookHow::Leg => 0,
                    LookHow::Chosen => 1,
                    LookHow::Drawn => 2,
                };
                let up = usize::from(height.min(2));
                self.looks[h][up] += 1;
                if gain > 0 {
                    self.gaining[h][up] += 1;
                    self.gain[h][up] += gain;
                }
                self.waters += u64::from(waters);
                self.woods += u64::from(woods);
            }
            LookStep::Chosen { tiles, .. } => {
                self.chosen += 1;
                if tiles > 1 {
                    self.chosen_elsewhere += 1;
                }
            }
            LookStep::Fell { .. } => self.fell += 1,
        }
    }

    fn json(&self) -> Value {
        let by = |a: &[[u64; 3]; 3]| {
            json!({
                "leg": {"rising": a[0][0], "neither": a[0][1], "falling": a[0][2]},
                "chosen": {"rising": a[1][0], "neither": a[1][1], "falling": a[1][2]},
                "drawn": {"rising": a[2][0], "neither": a[2][1], "falling": a[2][2]},
            })
        };
        let gain = &self.gain;
        json!({
            "looks": by(&self.looks),
            "gaining": by(&self.gaining),
            "gain_permille": {
                "leg": {"rising": gain[0][0], "neither": gain[0][1], "falling": gain[0][2]},
                "chosen": {"rising": gain[1][0], "neither": gain[1][1], "falling": gain[1][2]},
                "drawn": {"rising": gain[2][0], "neither": gain[2][1], "falling": gain[2][2]},
            },
            "waters_found": self.waters,
            "woods_found": self.woods,
            "chosen": self.chosen,
            "chosen_elsewhere": self.chosen_elsewhere,
            "fell": self.fell,
        })
    }
}

/// A deed kept and its count's life ([`CountProbe`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CountLife {
    body: BodyId,
    deed: Deed,
    problem: Option<u8>,
    superstition: bool,
    kept_day: u64,
    /// The day it ended and how: fell (true, and of a count heard), or
    /// faded (false).
    end: Option<(u64, bool, bool)>,
    /// Its body died holding it.
    died: bool,
    /// Its count when last seen: game minutes a done occasion, the
    /// occasions done and not done (hundredths), its doubt.
    cost: u32,
    sides: (u64, u64),
    doubt: u8,
    /// What doing it changed, in per mille, and that against what its
    /// count can show, in percent.
    effect: i64,
    shown: u64,
    /// What its count said it is worth when last seen, per mille of a
    /// day of need, and the times its weighing chose it.
    worth: i64,
    chosen: u32,
    /// Kept from what it saw another do (lot 3a of « apprendre »).
    by_sight: bool,
}

impl SeenProbe {
    /// The object `seen` of the counts: the occasions seen, the deeds
    /// learnt by sight, held, fallen and chosen, by deed, one by one.
    fn json(&self, lives: &[CountLife]) -> Value {
        let by_sight = || lives.iter().filter(|l| l.by_sight);
        let mut by_deed: BTreeMap<&str, u64> = BTreeMap::new();
        for l in &self.learnt {
            *by_deed.entry(l.3.as_str()).or_default() += 1;
        }
        json!({
            "good": self.good,
            "bad": self.bad,
            "learnt": self.learnt.len(),
            "learnt_held": by_sight().filter(|l| l.end.is_none() && !l.died).count(),
            "learnt_fell": by_sight().filter(|l| l.end.is_some_and(|e| e.1)).count(),
            "learnt_chosen": by_sight().map(|l| u64::from(l.chosen)).sum::<u64>(),
            "by_deed": by_deed,
            "list": self.learnt.iter().map(|(day, body, from, deed)| json!({
                "day": day, "body": body.0, "from": from.0, "deed": deed,
            })).collect::<Vec<Value>>(),
        })
    }
}

impl CountProbe {
    /// `body` saw `from` do `deed` and what came of it (lot 3a of
    /// « apprendre »); `new`, its hands keep it from now.
    fn seen(
        &mut self,
        (body, from, deed): (BodyId, BodyId, Deed),
        (good, new): (bool, bool),
        (problem, name, day): (Option<u8>, String, u64),
    ) {
        if good {
            self.seen.good += 1;
        } else {
            self.seen.bad += 1;
        }
        if new {
            self.kept((body, deed), problem, false, day);
            if let Some(life) = self.lives.last_mut() {
                life.by_sight = true;
            }
            self.seen.learnt.push((day, body, from, name));
        }
    }

    fn kept(
        &mut self,
        (body, deed): (BodyId, Deed),
        problem: Option<u8>,
        superstition: bool,
        day: u64,
    ) {
        let at = self.lives.len();
        self.lives.push(CountLife {
            body,
            deed,
            problem,
            superstition,
            kept_day: day,
            end: None,
            died: false,
            cost: 0,
            sides: (0, 0),
            doubt: 100,
            effect: 0,
            shown: 0,
            worth: 0,
            chosen: 0,
            by_sight: false,
        });
        self.open.insert((body, deed), at);
    }

    fn step(&mut self, (body, deed): (BodyId, Deed), step: &CountStep, day: u64) {
        match *step {
            CountStep::Fell {
                tally,
                cost_minutes,
                heard,
                ..
            } => {
                if let Some(at) = self.open.remove(&(body, deed)) {
                    let life = &mut self.lives[at];
                    life.end = Some((day, true, heard));
                    life.cost = cost_minutes;
                    life.sides = tally.sides();
                }
            }
            CountStep::Faded {
                tally,
                cost_minutes,
            } => {
                if let Some(at) = self.open.remove(&(body, deed)) {
                    let life = &mut self.lives[at];
                    life.end = Some((day, false, false));
                    life.cost = cost_minutes;
                    life.sides = tally.sides();
                }
            }
            CountStep::Told { listeners, fell } => {
                self.told += 1;
                self.told_fell += u64::from(fell);
                self.told_listeners += u64::from(listeners);
            }
            CountStep::Heard { fell, .. } => {
                self.heard += 1;
                self.heard_fell += u64::from(fell);
            }
        }
    }

    /// Its weighing chose the act `deed` of a way of doing, worth `worth`.
    fn chosen(&mut self, (body, deed): (BodyId, Deed), name: String, worth: i64) {
        *self.chosen.entry(name).or_default() += 1;
        if let Some(&at) = self.open.get(&(body, deed)) {
            let life = &mut self.lives[at];
            life.chosen += 1;
            life.worth = worth;
        }
    }

    /// Once a day: each open count as its body holds it.
    fn tick(&mut self, world: &World, brains: &Brains) {
        let each_side = self.each_side;
        let mut closed = Vec::new();
        for (&(body, deed), &at) in &self.open {
            let life = &mut self.lives[at];
            let alive = world
                .body(body)
                .is_some_and(|b| b.condition().vitality.points() > 0);
            if !alive {
                life.died = true;
                closed.push((body, deed));
                continue;
            }
            if let Some(c) = brains.mind(body).and_then(|m| m.counts().of(deed)) {
                life.cost = c.cost_minutes();
                life.sides = c.tally.sides();
                life.doubt = c.tally.doubt(each_side, c.credit);
                life.effect = c.tally.effect_permille();
                life.shown = c.tally.shown_percent();
            }
        }
        for key in closed {
            self.open.remove(&key);
        }
    }

    /// The object `counts` of the judge's section.
    fn json(&self, refusal: &dyn Fn(Option<u8>) -> String, last_day: u64) -> Value {
        // By the cost a done occasion took: nothing (under a game
        // minute), under ten minutes, ten or more (the study's test (a)).
        let band = |cost: u32| match cost {
            0 => "free",
            1..=10 => "up_to_10_min",
            _ => "over_10_min",
        };
        // Of a problem, superstition or true; or kept from no problem
        // (no occasion: it only fades).
        let class = |l: &CountLife| match (l.problem, l.superstition) {
            (None, _) => "no_problem",
            (Some(_), true) => "superstition",
            (Some(_), false) => "true",
        };
        let mut bands: BTreeMap<(&str, &str), [u64; 6]> = BTreeMap::new();
        let need = u64::from(self.each_side) * 100;
        for l in &self.lives {
            let row = bands.entry((band(l.cost), class(l))).or_default();
            row[0] += 1;
            match l.end {
                Some((_, true, heard)) => {
                    row[1] += 1;
                    row[5] += u64::from(heard);
                }
                Some((_, false, _)) => row[2] += 1,
                None if l.died => row[3] += 1,
                None => {}
            }
            row[4] +=
                u64::from(l.sides.0 >= need && l.sides.1 >= need || l.end.is_some_and(|e| e.1));
        }
        let bands: Vec<Value> = bands
            .iter()
            .map(|(&(band, class), r)| {
                json!({
                    "band": band,
                    "class": class,
                    "kept": r[0],
                    "fell": r[1],
                    "faded": r[2],
                    "died_holding": r[3],
                    "held": r[0] - r[1] - r[2] - r[3],
                    "judged": r[4],
                    "fell_of_a_count_heard": r[5],
                })
            })
            .collect();
        let held: Vec<&CountLife> = self
            .lives
            .iter()
            .filter(|l| l.end.is_none() && !l.died)
            .collect();
        let doubt_mean =
            held.iter().map(|l| u64::from(l.doubt)).sum::<u64>() / (held.len() as u64).max(1);
        let lives: Vec<Value> = self
            .lives
            .iter()
            .map(|l| {
                json!({
                    "body": l.body.0,
                    "deed": format!("{:?}", l.deed),
                    "refusal": refusal(l.problem),
                    "superstition": l.superstition,
                    "kept_day": l.kept_day,
                    "end_day": l.end.map(|e| e.0),
                    "end": match l.end {
                        Some((_, true, _)) => "fell",
                        Some((_, false, _)) => "faded",
                        None if l.died => "died",
                        None => "held",
                    },
                    "fell_of_heard": l.end.is_some_and(|e| e.2),
                    "cost_minutes": l.cost,
                    "done_hundredths": l.sides.0,
                    "not_done_hundredths": l.sides.1,
                    "doubt": l.doubt,
                    "effect_permille": l.effect,
                    "shown_percent": l.shown,
                    "worth_permille": l.worth,
                    "chosen": l.chosen,
                    "by_sight": l.by_sight,
                    "journees_held": l.end.map_or(last_day, |e| e.0).saturating_sub(l.kept_day),
                })
            })
            .collect();
        json!({
            "on": self.each_side > 0,
            "bands": bands,
            "held_doubt_mean": doubt_mean,
            "told": self.told,
            "told_fell": self.told_fell,
            "told_listeners": self.told_listeners,
            "heard": self.heard,
            "heard_fell": self.heard_fell,
            "chosen": self.chosen,
            "looks": self.looks.json(),
            "seen": self.seen.json(&self.lives),
            "lives": lives,
        })
    }
}

/// What became of a deed kept ([`JudgeProbe::fate`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fate {
    problem: Option<u8>,
    superstition: bool,
    kept_day: u64,
    dropped_day: Option<u64>,
    redone: u64,
}

impl JudgeProbe {
    /// The brain's news of a turn: the problems lived, the trials begun,
    /// the deeds kept.
    fn news(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        people: &BTreeMap<BodyId, Person>,
        batch: &[News],
    ) {
        let day = world.time().day;
        let tribe = |id: BodyId| people.get(&id).map_or(0, |p| p.tribe);
        for news in batch {
            match news {
                News::Problem {
                    body,
                    kind,
                    step: ProblemStep::Lived,
                    ..
                } => {
                    self.first
                        .entry((tribe(*body), *kind))
                        .or_insert((day, None));
                }
                News::Problem {
                    body,
                    kind,
                    step: ProblemStep::Began { heard, .. },
                    ..
                } => {
                    self.began_heard.insert((*body, *kind), *heard);
                }
                News::SeenDone {
                    body,
                    from,
                    deed,
                    good,
                    new,
                    ..
                } => {
                    // The problem it is counted on: the seer's own count's.
                    let problem = brains
                        .mind(*body)
                        .and_then(|m| m.counts().of(*deed))
                        .and_then(|c| c.problem);
                    self.counts.seen(
                        (*body, *from, *deed),
                        (*good, *new),
                        (problem, deed_name(content, *deed), day),
                    );
                }
                News::WayChosen {
                    body, deed, worth, ..
                } => {
                    self.counts
                        .chosen((*body, *deed), deed_name(content, *deed), *worth);
                }
                News::DeedKept {
                    body,
                    deed,
                    problem,
                    superstition,
                    at,
                    ..
                } => {
                    let done = brains
                        .mind(*body)
                        .map_or(0, |m| m.handwork().practised(*deed));
                    self.tracked.insert((*body, *deed), (*superstition, done));
                    self.fate.insert(
                        (*body, *deed),
                        Fate {
                            problem: *problem,
                            superstition: *superstition,
                            kept_day: day,
                            dropped_day: None,
                            redone: 0,
                        },
                    );
                    self.counts
                        .kept((*body, *deed), *problem, *superstition, day);
                    let name = (deed_name(content, *deed), *superstition);
                    match self.kept.last_mut() {
                        Some(k) if k.body == *body && k.at == *at => k.deeds.push(name),
                        _ => self.kept.push(KeptTrial {
                            day,
                            body: *body,
                            tribe: tribe(*body),
                            kind: *problem,
                            heard: problem.is_some_and(|k| {
                                self.began_heard.get(&(*body, k)).copied().unwrap_or(false)
                            }),
                            deeds: vec![name],
                            at: *at,
                        }),
                    }
                    if let Some(k) = problem
                        && !*superstition
                        && let Some(first) = self.first.get_mut(&(tribe(*body), *k))
                    {
                        first.1.get_or_insert(day);
                    }
                }
                News::Count {
                    body, deed, step, ..
                } => self.counts.step((*body, *deed), step, day),
                News::Look { step, .. } => self.counts.looks.step(step),
                _ => {}
            }
        }
    }

    /// A tick: once a day, the gestures of the deeds kept done again since
    /// the day before, and the living keepers.
    fn tick(&mut self, world: &World, brains: &Brains) {
        let day = world.time().day;
        if day != self.last_day {
            self.counts.tick(world, brains);
        }
        if day == self.last_day || self.tracked.is_empty() {
            self.last_day = day;
            return;
        }
        self.last_day = day;
        let mut keeper = None;
        for ((body, deed), (superstition, last)) in &mut self.tracked {
            let alive = world
                .body(*body)
                .is_some_and(|b| b.condition().vitality.points() > 0);
            if !alive {
                continue;
            }
            if keeper != Some(*body) {
                keeper = Some(*body);
                self.keeper_days += 1;
            }
            let done = brains
                .mind(*body)
                .map_or(*last, |m| m.handwork().practised(*deed));
            let again = u64::from(done.saturating_sub(*last));
            *last = done;
            if let Some(fate) = self.fate.get_mut(&(*body, *deed)) {
                fate.redone += again;
                let held = brains
                    .mind(*body)
                    .is_some_and(|m| m.ways().hands.contains(*deed));
                if !held && fate.dropped_day.is_none() {
                    fate.dropped_day = Some(day);
                }
            }
            let minutes = if deed.gesture == Gesture::PickUp {
                0
            } else {
                again * self.gesture_minutes
            };
            if *superstition {
                self.redone_superstition += again;
                self.minutes_superstition += minutes;
            } else {
                self.redone_true += again;
                self.minutes_true += minutes;
            }
        }
    }

    /// The object `judge` of the section, the kinds named by `names`, the
    /// person-days of the run given.
    fn json(&self, names: &[String], person_days: u64) -> Value {
        let refusal = |kind: Option<u8>| {
            kind.and_then(|k| names.get(usize::from(k)))
                .map_or_else(|| "none".to_owned(), Clone::clone)
        };
        let mut by_kind: BTreeMap<String, [u64; 6]> = BTreeMap::new();
        for k in &self.kept {
            let row = by_kind.entry(refusal(k.kind)).or_default();
            let superstitions = k.deeds.iter().filter(|(_, s)| *s).count() as u64;
            let true_keep = k.deeds.iter().any(|(_, s)| !*s);
            row[0] += 1;
            row[1] += u64::from(true_keep);
            row[2] += u64::from(!true_keep);
            row[3] += u64::from(k.heard);
            row[4] += k.deeds.len() as u64;
            row[5] += superstitions;
        }
        let kinds: Vec<Value> = by_kind
            .iter()
            .map(|(refusal, r)| {
                json!({
                    "refusal": refusal,
                    "kept_trials": r[0],
                    "true_keeps": r[1],
                    "superstitions_only": r[2],
                    "kept_from_a_tale": r[3],
                    "deeds_kept": r[4],
                    "superstitions_kept": r[5],
                })
            })
            .collect();
        let first: Vec<Value> = self
            .first
            .iter()
            .map(|(&(tribe, kind), &(lived, kept))| {
                json!({
                    "tribe": tribe,
                    "refusal": refusal(Some(kind)),
                    "first_lived_day": lived,
                    "first_true_keep_day": kept,
                    "journees": kept.map(|k| k.saturating_sub(lived)),
                })
            })
            .collect();
        let kept: Vec<Value> = self
            .kept
            .iter()
            .map(|k| {
                json!({
                    "day": k.day,
                    "body": k.body.0,
                    "tribe": k.tribe,
                    "refusal": refusal(k.kind),
                    "from_a_tale": k.heard,
                    "deeds": k.deeds.iter().map(|(d, s)| json!({
                        "deed": d,
                        "superstition": s,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        let redone = self.redone_true + self.redone_superstition;
        let keepers = {
            let mut bodies: Vec<BodyId> = self.tracked.keys().map(|(b, _)| *b).collect();
            bodies.dedup();
            bodies.len()
        };
        let fates = self.fates(&refusal);
        json!({
            "on_outcome": self.on_outcome,
            "kinds": kinds,
            "fates": fates,
            "counts": self.counts.json(&refusal, self.last_day),
            "first_true_keep": first,
            "kept_trials": kept,
            "redone": {
                "keepers": keepers,
                "keeper_journees": self.keeper_days,
                "true": self.redone_true,
                "superstitions": self.redone_superstition,
                "per_1000_keeper_journees": redone.saturating_mul(1000) / self.keeper_days.max(1),
                "superstition_permille": self.redone_superstition.saturating_mul(1000) / redone.max(1),
                "true_minutes": self.minutes_true,
                "superstition_minutes": self.minutes_superstition,
                "superstition_minutes_per_1000_person_journees":
                    self.minutes_superstition.saturating_mul(1000) / person_days.max(1),
            },
        })
    }

    /// What became of the deeds kept, by the problem kept from: true or
    /// superstition, dropped later while their body lived, never done
    /// again (piece 3 of fire, 2 December 2026).
    fn fates(&self, refusal: &dyn Fn(Option<u8>) -> String) -> Vec<Value> {
        // By the problem kept from: the deeds kept, true or superstition,
        // dropped later while their body lived, never done again.
        let mut fates: BTreeMap<String, [u64; 6]> = BTreeMap::new();
        for f in self.fate.values() {
            let row = fates.entry(refusal(f.problem)).or_default();
            let at = if f.superstition { 0 } else { 3 };
            row[at] += 1;
            row[at + 1] += u64::from(f.dropped_day.is_some());
            row[at + 2] += u64::from(f.redone == 0);
        }
        fates
            .iter()
            .map(|(refusal, r)| {
                json!({
                    "refusal": refusal,
                    "superstitions": r[0],
                    "superstitions_dropped": r[1],
                    "superstitions_never_redone": r[2],
                    "true": r[3],
                    "true_dropped": r[4],
                    "true_never_redone": r[5],
                })
            })
            .collect()
    }
}

impl ProblemsProbe {
    /// A probe for a run on `content`.
    #[must_use]
    pub fn new(content: &Content) -> Self {
        Self {
            names: content
                .needs
                .problems
                .kinds
                .iter()
                .map(|k| k.refusal.clone())
                .collect(),
            judge: JudgeProbe {
                on_outcome: content.needs.problems.judge_on_outcome,
                gesture_minutes: u64::from(content.needs.hands.gesture_minutes),
                counts: CountProbe {
                    each_side: content.needs.causes.as_ref().map_or(0, |c| c.each_side),
                    ..CountProbe::default()
                },
                ..JudgeProbe::default()
            },
            ..Self::default()
        }
    }

    /// The judge's measures of a turn (D57, amended 29 November 2026):
    /// its news, and once a day the deeds kept done again.
    pub fn judge(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        people: &BTreeMap<BodyId, Person>,
        batch: &[News],
    ) {
        self.judge.news((world, brains, content), people, batch);
        self.judge.tick(world, brains);
    }

    /// A tick: the living counted once a day.
    pub fn tick(&mut self, world: &World) {
        let day = world.time().day;
        if day == self.last_day {
            return;
        }
        self.last_day = day;
        let living = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0)
            .count();
        self.person_days += u64::try_from(living).unwrap_or(u64::MAX);
    }

    /// The brain's news of a turn.
    pub fn news(
        &mut self,
        (world, brains, content): (&World, &Brains, &sim::content::Content),
        batch: &[News],
    ) {
        for news in batch {
            if let News::Carry { body, step, .. } = news {
                self.carry.step(*body, step, world.time().day);
                continue;
            }
            let News::Problem {
                body, kind, step, ..
            } = news
            else {
                continue;
            };
            let k = self.kinds.entry(*kind).or_default();
            match step {
                ProblemStep::Lived => {
                    k.lived += 1;
                    let hungry = world
                        .body(*body)
                        .is_some_and(|b| brains.feels_hungry(world, content, b));
                    k.lived_hungry += u64::from(hungry);
                }
                ProblemStep::Waited => k.waited += 1,
                ProblemStep::Began { heard, later } => {
                    k.began += 1;
                    k.began_heard += u32::from(*heard);
                    k.began_later += u32::from(*later);
                    k.began_on_the_spot += u32::from(!*later);
                }
                ProblemStep::Kept => k.kept += 1,
                ProblemStep::Abandoned => k.abandoned += 1,
                ProblemStep::Untried => k.untried += 1,
                ProblemStep::Lapsed => k.lapsed += 1,
            }
        }
    }

    /// A cycle's last tick, or the run's: who carries a container, and
    /// the mean will of the living, infants aside.
    pub fn cycle_end(&mut self, (world, content): (&World, &Content), brains: &Brains, cycle: u64) {
        let mut row = CycleRow::default();
        self.carry.holders = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0 && brains.carries_home(content, b.id()))
            .map(sim::Body::id)
            .collect();
        for b in world.bodies() {
            if world.is_infant(b, content) || b.condition().vitality.points() == 0 {
                continue;
            }
            row.living += 1;
            row.carriers += u32::from(carries_container(world, content, b));
            row.will_sum += brains.mind(b.id()).map_or(0, |m| u64::from(m.will()));
        }
        self.cycles.insert(cycle, row);
    }

    /// The section as JSON: on or off, by kind, the trials, the first
    /// container's day and the free draws (read from the hands' probe),
    /// the cycles.
    #[must_use]
    pub fn json(&self, hands: &HandsProbe) -> Value {
        // Per thousand person-days, rounded down: the vivarium writes no
        // float.
        let per_thousand = |n: u64| n.saturating_mul(1000) / self.person_days.max(1);
        let kinds: Vec<Value> = self
            .names
            .iter()
            .enumerate()
            .map(|(i, refusal)| {
                let k = u8::try_from(i)
                    .ok()
                    .and_then(|i| self.kinds.get(&i))
                    .copied()
                    .unwrap_or_default();
                json!({
                    "refusal": refusal,
                    "lived": k.lived,
                    "lived_per_1000_person_days": per_thousand(k.lived),
                    "lived_hungry": k.lived_hungry,
                    "trials": {
                        "waited": k.waited,
                        "began": k.began,
                        "began_on_the_spot": k.began_on_the_spot,
                        "began_later": k.began_later,
                        "began_on_a_tale": k.began_heard,
                        "kept": k.kept,
                        "abandoned": k.abandoned,
                        "untried": k.untried,
                        "lapsed": k.lapsed,
                    },
                })
            })
            .collect();
        let (free, heard) = hands
            .years
            .values()
            .fold((0, 0), |(f, h), y| (f + y.drew_free, h + y.drew_heard));
        let cycles: Vec<Value> = self
            .cycles
            .iter()
            .map(|(cycle, row)| {
                // Rounded to the nearest whole point.
                let living = u64::from(row.living);
                let mean = (row.will_sum + living / 2) / living.max(1);
                json!({
                    "cycle": cycle,
                    "living": row.living,
                    "carriers": row.carriers,
                    "mean_will": mean,
                })
            })
            .collect();
        json!({
            "on": !self.names.is_empty(),
            "person_days": self.person_days,
            "kinds": kinds,
            "first_container_day": hands.made.first().map(|m| m.day),
            "drew_free": free,
            "drew_heard": heard,
            "cycles": cycles,
            "judge": self.judge.json(&self.names, self.person_days),
            "carry": self.carry.json(&self.names),
        })
    }
}
