//! The one weighing in shadow (lot 3.0, 22 December 2026, `--pesee`):
//! at each awake thought, what the rank did first and what the open
//! weighing would choose ([`sim::brain::News::Pesee`]), counted by
//! situation and by the rank's step that answered. A measure written in a
//! file of its own (`*.pesee.json`): the run and its report are as they
//! were.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::brain::{News, OpenAct};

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
}

impl PeseeProbe {
    /// A turn's news.
    pub fn news(&mut self, batch: &[News]) {
        for news in batch {
            let News::Pesee {
                step,
                rank,
                open,
                away,
                light,
                hungry,
                ..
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
        })
    }
}
