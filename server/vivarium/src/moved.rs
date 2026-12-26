//! The moves traced (25 December 2026; the study
//! `content/ai-reserve/review/plan/cerveau/demenagement-etude-2026-12-25.md`,
//! § A5 and lot 0): each weighing of a move as the brain tells it
//! ([`sim::brain::moved::MoveRead`]: its nightfall's thought, each hand
//! at a fire), with which reading of « home » and of « there » it used
//! and its balance under each shadow reading. A measure: the brain reads
//! none of it.

use serde_json::{Value, json};
use sim::BodyId;
use sim::brain::moved::{HomeRead, MoveRead, Switch, ThereRead};

/// One weighing traced, with what the vivarium knows of who weighed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The day (from 1).
    pub day: u64,
    /// Its age, in thousandths of a year.
    pub age_milli: u64,
    /// Its spouse then.
    pub spouse: Option<BodyId>,
    /// The weighing.
    pub read: MoveRead,
}

/// Every weighing of a move traced, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MoveReads {
    /// The rows.
    pub rows: Vec<Row>,
}

fn home_read(r: HomeRead) -> &'static str {
    match r {
        HomeRead::Now => "notes_now",
        HomeRead::Heard => "heard",
        HomeRead::Other => "notes_other_season",
        HomeRead::Nothing => "nothing",
    }
}

fn there_read(r: ThereRead) -> &'static str {
    match r {
        ThereRead::OwnNow => "notes_now",
        ThereRead::Own => "notes_other_season",
        ThereRead::Tale => "tale",
        ThereRead::Mixed => "notes_and_tale",
        ThereRead::Unknown => "unknown_as_home",
    }
}

impl MoveReads {
    /// The names of the shadow balances, in their order: `a` one
    /// measure, `b1` and `b2` food worth what it feeds, `c` the belief at
    /// its mean; `main` the weighing's own.
    #[must_use]
    pub fn switches() -> Vec<String> {
        Switch::ALL
            .iter()
            .map(|s| {
                let mut name = Vec::new();
                if s.one {
                    name.push("a");
                }
                match s.feeds {
                    1 => name.push("b1"),
                    2 => name.push("b2"),
                    _ => {}
                }
                if s.mean {
                    name.push("c");
                }
                if name.is_empty() {
                    "main".to_string()
                } else {
                    name.join("+")
                }
            })
            .collect()
    }

    /// The data: each weighing, its shadow balances in the order of
    /// [`MoveReads::switches`].
    #[must_use]
    pub fn json(&self) -> Value {
        let side = |s: &sim::brain::moved::Side| {
            json!({
                "raw": s.raw,
                "heads": s.heads,
                "young": s.young,
                "missing_permille": s.missing,
                "share": s.share,
            })
        };
        let spot = |s: &sim::brain::moved::Spot| {
            json!({
                "served": s.served,
                "cost": s.cost,
                "minutes": s.minutes,
                "known": s.known,
            })
        };
        let needs = |list: &[sim::brain::moved::NeedRead]| -> Vec<Value> {
            list.iter()
                .map(|n| {
                    json!({
                        "kind": n.kind,
                        "worth": n.worth,
                        "home": spot(&n.home),
                        "to": spot(&n.to),
                        "prior_home": n.prior.0.map(|p| [p.0.cast_signed(), p.1]),
                        "prior_to": n.prior.1.map(|p| [p.0.cast_signed(), p.1]),
                        "tale": n.tale,
                        "tracts": [n.beside.0, n.beside.1],
                    })
                })
                .collect()
        };
        let ids = |list: &[BodyId]| list.iter().map(|b| b.0).collect::<Vec<_>>();
        let rows: Vec<Value> = self
            .rows
            .iter()
            .map(|row| {
                let r = &row.read;
                let place = json!({
                        "balance": r.place.balance,
                        "home": r.place.home,
                        "to": r.place.to,
                        "lived": r.place.lived,
                        "spots": [r.place.spots.0, r.place.spots.1],
                        "before": r.place.before.map(|v| i64::try_from(v).unwrap_or(-1)),
                        "r5": needs(&r.place.needs[0]),
                        "body": needs(&r.place.needs[1]),
                });
                let hearth = json!({
                    "patience": r.hearth.patience,
                    "without": r.hearth.without,
                    "balance": r.hearth.balance,
                    "told": !r.thought && !r.alone,
                    "came": ids(&r.hearth.came),
                    "stayed": ids(&r.hearth.near),
                    "unheard": ids(&r.hearth.away),
                });
                json!({
                    "day": row.day,
                    "body": r.body.0,
                    "age_milli": row.age_milli,
                    "spouse": row.spouse.map(|s| s.0),
                    "caller": r.caller.0,
                    "home": [r.home.x, r.home.y],
                    "to": [r.to.x, r.to.y],
                    "thought": r.thought,
                    "alone": r.alone,
                    "joined": r.joined,
                    "balance": r.balance,
                    "home_read": home_read(r.home_read),
                    "here": side(&r.here),
                    "there_read": there_read(r.there_read),
                    "there": side(&r.there),
                    "rest": r.rest,
                    "food": r.food,
                    "urgency": r.urgency,
                    "ties": r.ties,
                    "held": r.held,
                    "drawn": r.drawn,
                    "stay": r.stay,
                    "attach": r.attach,
                    "once": r.once,
                    "cost": r.cost,
                    "left": r.left,
                    "fat_percent": r.fat,
                    "takes_a_day": r.takes,
                    "unbound": [r.unbound.0, r.unbound.1],
                    "unknown": r.unknown,
                    "reread": [r.reread.0, r.reread.1],
                    "shadow": r.shadow,
                    "hearth": hearth,
                    "place": place,
                })
            })
            .collect();
        Value::Array(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shadow_balances_are_named_in_their_order() {
        let names = MoveReads::switches();
        assert_eq!(names.len(), 12);
        assert_eq!(names[0], "main");
        assert_eq!(names[1], "c");
        assert_eq!(names[2], "b1");
        assert_eq!(names[4], "b2");
        assert_eq!(names[6], "a");
        assert_eq!(names[11], "a+b2+c");
    }
}
