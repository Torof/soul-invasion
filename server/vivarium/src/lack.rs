//! The lack of what is expected, in shadow (D79, step 1, 26 December
//! 2026): the JSON's `lack` block. At each dawn the brain tells each
//! head's reading of its night ([`News::Lack`]): what it expected of
//! those of its notebook, what it received, its level in each need
//! after, and who fed it. Read by no choice; nothing here is recomputed.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::BodyId;
use sim::brain::{LACK_NEEDS, LackNight, News};

/// The lack probe ([`crate::Report::lack`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LackProbe {
    /// Each head's nights, in order.
    heads: BTreeMap<BodyId, Vec<(u32, LackNight)>>,
}

impl LackProbe {
    /// The brain's news: each head's night at dawn.
    pub fn news(&mut self, news: &[News]) {
        for n in news {
            if let News::Lack { body, day, night } = n {
                self.heads
                    .entry(*body)
                    .or_default()
                    .push((*day, night.clone()));
            }
        }
    }

    /// The JSON's `lack` block.
    pub fn json(&self) -> Value {
        let total = |n: &LackNight| n.level.iter().sum::<i64>();
        let above = self
            .heads
            .values()
            .filter(|nights| nights.last().is_some_and(|(_, n)| total(n) > 0))
            .count();
        let peak = self
            .heads
            .iter()
            .flat_map(|(b, nights)| nights.iter().map(move |(d, n)| (total(n), *b, *d)))
            .max_by_key(|&(level, b, d)| (level, std::cmp::Reverse((d, b))));
        let heads: Vec<Value> = self
            .heads
            .iter()
            .map(|(b, nights)| {
                json!({
                    "body": b.0,
                    "nights": nights.iter().map(|(d, n)| json!({
                        "day": d,
                        "level_permille": n.level,
                        "expected_permille": n.expected,
                        "received_permille": n.received,
                        "fed": n.fed.iter().map(|f| json!({
                            "who": f.who.0,
                            "chance_permille": f.chance,
                            "came": f.came,
                            "counted": f.counted,
                            "gone": f.gone,
                            "share_permille": f.share,
                        })).collect::<Vec<_>>(),
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        json!({
            "needs": LACK_NEEDS,
            "heads_read": self.heads.len(),
            "above_zero_at_end": above,
            "highest": peak.map(|(level, b, d)| json!({
                "body": b.0, "day": d, "level_permille": level,
            })),
            "heads": heads,
        })
    }
}
