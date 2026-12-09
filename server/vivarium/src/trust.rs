//! Trust, lot 0 (9 December 2026; the study `lot-5/confiance`, the
//! project lead: « c'est un oui pour tout »): what each mind holds of the
//! others, read at each season's end with `--count-trust`
//! ([`sim::brain::trusted`]), and the run's calls and verifications by
//! outcome. It changes nothing in the run: without the flag nothing is
//! read and the report has no `trust`.

use serde_json::{Value, json};
use sim::BodyId;
use sim::World;
use sim::brain::trusted::Trusted;
use sim::brain::{Brains, Doubted};
use sim::content::{ACTIVITIES, Content};

use crate::{MoveCall, Verification};

/// One reading taken at a season's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    /// The journées elapsed by then.
    pub day: u64,
    /// Each mind, with whom it holds something of.
    pub minds: Vec<(BodyId, Vec<Trusted>)>,
}

/// The readings of a run, in order; none when trust is not counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrustProbe {
    /// Whether the run counts trust.
    pub on: bool,
    /// Each reading, the first season's end first.
    pub taken: Vec<Taken>,
}

impl TrustProbe {
    /// A probe reading trust if `on`.
    #[must_use]
    pub fn new(on: bool) -> Self {
        Self {
            on,
            taken: Vec::new(),
        }
    }

    /// A season ended at journée `day`: each mind's trusts read.
    pub fn season_ended(&mut self, (world, brains, rules): (&World, &Brains, &Content), day: u64) {
        if self.on {
            self.taken.push(Taken {
                day,
                minds: brains.trust_held(world, rules),
            });
        }
    }

    /// The `trust` block: each season's readings, and the run's calls and
    /// verifications by outcome.
    #[must_use]
    pub fn json(&self, calls: &[MoveCall], verified: &[Verification]) -> Value {
        let seasons: Vec<Value> = self
            .taken
            .iter()
            .map(|t| {
                let minds: Vec<Value> = t.minds.iter().map(|(id, held)| mind(*id, held)).collect();
                json!({"day": t.day, "minds": minds})
            })
            .collect();
        json!({
            "seasons": seasons,
            "calls": calls_json(calls),
            "verified": verified_json(verified),
        })
    }
}

/// An activity's name.
fn activity(a: u8) -> &'static str {
    ACTIVITIES.get(usize::from(a)).copied().unwrap_or("?")
}

/// One mind's reading: each person held, how many read below a
/// stranger, and the spread of the credits.
fn mind(id: BodyId, held: &[Trusted]) -> Value {
    let held_json: Vec<Value> = held
        .iter()
        .map(|t| {
            let reputed: serde_json::Map<String, Value> = t
                .reputed
                .iter()
                .map(|&(a, c)| (activity(a).to_owned(), json!(c)))
                .collect();
            let vouched: serde_json::Map<String, Value> = t
                .vouched
                .iter()
                .map(|&(a, p)| (activity(a).to_owned(), json!(p)))
                .collect();
            json!({
                "who": t.who.0,
                "trust": t.trust,
                "credit": t.credit,
                "stranger": t.stranger,
                "reputed": reputed,
                "vouched": vouched,
            })
        })
        .collect();
    let below = held.iter().filter(|t| t.credit < t.stranger).count();
    json!({
        "body": id.0,
        "held": held_json,
        "below_stranger": below,
        "spread": spread(held.iter().map(|t| i64::from(t.credit))),
    })
}

/// The credits' mean, standard deviation, least and most, rounded;
/// `null` with none.
fn spread(values: impl Iterator<Item = i64>) -> Value {
    let v: Vec<i64> = values.collect();
    let (Some(&least), Some(&most)) = (v.iter().min(), v.iter().max()) else {
        return Value::Null;
    };
    let n = i64::try_from(v.len()).unwrap_or(i64::MAX);
    let sum: i64 = v.iter().sum();
    let squares: i64 = v.iter().map(|x| (x * n - sum).pow(2)).sum();
    // sd = sqrt(Σ (x n − Σ)² / n³), in whole points (integer square root).
    let variance = squares / n.pow(3);
    let mut sd = 0i64;
    while (sd + 1) * (sd + 1) <= variance {
        sd += 1;
    }
    json!({
        "mean": (2 * sum + n) / (2 * n),
        "sd": sd,
        "min": least,
        "max": most,
    })
}

/// The listeners of the run's calls to move, by how they took the tale.
fn calls_json(calls: &[MoveCall]) -> Value {
    let mut by = [0u64; 6];
    for (w, _) in calls.iter().flat_map(|c| &c.weighed) {
        by[match w.doubted {
            Doubted::Off => 0,
            Doubted::Own => 1,
            Doubted::Moot => 2,
            Doubted::Accepted => 3,
            Doubted::Verify => 4,
            Doubted::Refused => 5,
        }] += 1;
    }
    json!({
        "off": by[0],
        "own": by[1],
        "moot": by[2],
        "accepted": by[3],
        "verify": by[4],
        "refused": by[5],
    })
}

/// The run's verifications by what was looked at: confirmed and refuted.
fn verified_json(verified: &[Verification]) -> Value {
    let mut out = serde_json::Map::new();
    for kind in ["passing", "call", "own", "trial"] {
        let of = verified
            .iter()
            .filter(|v| crate::json::checked_name(v.kind) == kind);
        let (yes, no) = of.fold((0u64, 0u64), |(y, n), v| {
            if v.confirmed { (y + 1, n) } else { (y, n + 1) }
        });
        out.insert(kind.to_owned(), json!({"confirmed": yes, "refuted": no}));
    }
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spread_is_rounded_whole_points() {
        assert_eq!(spread(std::iter::empty()), Value::Null);
        assert_eq!(
            spread([50, 60, 70].into_iter()),
            json!({"mean": 60, "sd": 8, "min": 50, "max": 70})
        );
    }
}
