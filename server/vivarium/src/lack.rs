//! The lack of what is expected, in shadow (D79, step 1, 26 December
//! 2026): the JSON's `lack` block. At each dawn the brain tells each
//! head's reading of its night ([`News::Lack`]): what it expected of
//! those of its notebook, what it received, its level in each need
//! after, and who fed it. Read by no choice; nothing here is recomputed.
//!
//! Its `by_day` part: company as a signal of the body that runs all day
//! (D85, 28 December 2026, in shadow): each head's reading at each hour
//! of the clock ([`News::CompanyDay`]) and at each set-off home by the
//! rank's rule ([`News::CompanyHome`]).

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::BodyId;
use sim::brain::{LACK_NEEDS, LackNight, News};

/// The lack probe ([`crate::Report::lack`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LackProbe {
    /// Each head's nights, in order.
    heads: BTreeMap<BodyId, Vec<(u32, LackNight)>>,
    /// Each head's hours by day (D85): the tick, its level in each need,
    /// what its own would fill and what those near fill (the needs
    /// together), its pressing hunger.
    hours: BTreeMap<BodyId, Vec<[i64; 8]>>,
    /// Each set-off home (D85): the body, the tick, the night come, its
    /// level, what its home would answer, what the walk costs, its
    /// minutes.
    set_offs: Vec<[i64; 7]>,
}

impl LackProbe {
    /// The brain's news: each head's night at dawn.
    pub fn news(&mut self, news: &[News]) {
        for n in news {
            let int = |x: u64| i64::try_from(x).unwrap_or(i64::MAX);
            match n {
                News::Lack { body, day, night } => {
                    self.heads
                        .entry(*body)
                        .or_default()
                        .push((*day, night.clone()));
                }
                News::CompanyDay {
                    body,
                    at,
                    hour,
                    hunger,
                } => {
                    let [a, b, c, d] = hour.level;
                    self.hours.entry(*body).or_default().push([
                        int(*at),
                        a,
                        b,
                        c,
                        d,
                        hour.whole.iter().sum(),
                        hour.filled.iter().sum(),
                        int(*hunger),
                    ]);
                }
                News::CompanyHome {
                    body,
                    at,
                    night,
                    level,
                    answered,
                    walk,
                    minutes,
                } => self.set_offs.push([
                    i64::from(body.0),
                    int(*at),
                    i64::from(*night),
                    *level,
                    *answered,
                    *walk,
                    int(*minutes),
                ]),
                _ => {}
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
            "by_day": {
                "hours_columns": [
                    "tick", "intimate_ppm", "relational_ppm", "collective_ppm", "care_ppm",
                    "own_would_fill_permille", "near_fill_permille", "hunger_felt_milli_points",
                ],
                "hours": self.hours.iter().map(|(b, h)| json!([b.0, h])).collect::<Vec<_>>(),
                "set_offs_columns": [
                    "body", "tick", "night", "level_ppm", "home_would_answer_ppm",
                    "walk_permille", "walk_minutes",
                ],
                "set_offs": self.set_offs,
            },
        })
    }
}
