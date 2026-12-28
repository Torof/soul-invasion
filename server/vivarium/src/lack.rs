//! The lack of what is expected, in shadow (D79, step 1, 26 December
//! 2026): the JSON's `lack` block. At each dawn the brain tells each
//! head's reading of its night ([`News::Lack`]): what it expected of
//! those of its notebook, what it received, its level in each need
//! after, and who fed it. Read by no choice; nothing here is recomputed.
//!
//! Its `by_day` part: company as a signal of the body that runs all day
//! (D85, 28 December 2026, in shadow): each head's reading at each hour
//! of the clock ([`News::CompanyDay`]) and at each set-off home by the
//! rank's rule ([`News::CompanyHome`]); and, D85 amended, each weighing by
//! day away from home priced by the company ([`News::CompanyWeighed`]) and
//! each head after each evening's talk ([`News::CompanyFire`]).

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
    hours: BTreeMap<BodyId, Vec<[i64; 9]>>,
    /// Each set-off home (D85): the body, the tick, the night come, its
    /// level, what its home would answer, what the walk costs, its
    /// minutes.
    set_offs: Vec<[i64; 7]>,
    /// Each weighing by day away from home, priced by the company (D85
    /// amended), by `weighings_columns`.
    weighings: Vec<[i64; 22]>,
    /// Each head after each evening's talk (D85 amended), by
    /// `fires_columns`.
    fires: Vec<[i64; 13]>,
    /// Each head's words after each evening's talk: the body, the journée
    /// they are for, and each of its own it heard with the place said.
    words: Vec<(u32, u32, Vec<[i64; 3]>)>,
}

/// A weighing priced by the company as a row of `weighings_columns`.
fn weighing_row(body: BodyId, p: &sim::brain::CompanyWeighed) -> [i64; 22] {
    let int = |x: u64| i64::try_from(x).unwrap_or(i64::MAX);
    let at = |pos: sim::Pos| (i64::from(pos.x), i64::from(pos.y));
    let kind = |k: sim::brain::ShadowKind| i64::try_from(k.index()).unwrap_or(-1);
    let (rx, ry) = at(p.real.1);
    let (px, py) = at(p.pick_first.1);
    let (home_value, home_price) = p.home.unwrap_or((0, 0));
    let (own_by, own_value, own_price) = p.own.unwrap_or((0, 0, 0));
    [
        i64::from(body.0),
        int(p.at),
        kind(p.real.0),
        rx,
        ry,
        i64::from(p.held),
        p.real_value,
        p.real_price,
        i64::from(p.pick),
        kind(p.pick_first.0),
        px,
        py,
        p.pick_value,
        p.pick_price,
        i64::from(p.home.is_some()),
        home_value,
        home_price,
        i64::from(own_by),
        own_value,
        own_price,
        p.level,
        int(p.home_minutes),
    ]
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
                        i64::from(hour.home),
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
                News::CompanyWeighed { body, priced } => {
                    self.weighings.push(weighing_row(*body, priced));
                }
                News::CompanyFire {
                    body,
                    day,
                    own,
                    words,
                    outing,
                } => {
                    self.words.push((
                        body.0,
                        *day,
                        words
                            .iter()
                            .map(|(who, to)| [i64::from(who.0), i64::from(to.0), i64::from(to.1)])
                            .collect(),
                    ));
                    let o = outing.as_ref();
                    let flag =
                        |f: fn(&sim::brain::CompanyOuting) -> bool| i64::from(o.is_some_and(f));
                    self.fires.push([
                        i64::from(body.0),
                        i64::from(*day),
                        i64::from(*own),
                        i64::try_from(words.len()).unwrap_or(i64::MAX),
                        o.map_or(-1, |o| i64::from(o.places)),
                        flag(|o| o.chose.is_some()),
                        flag(|o| o.chose == Some(true)),
                        flag(|o| o.could_with),
                        flag(|o| o.priced.0),
                        flag(|o| o.priced.1),
                        o.map_or(0, |o| o.chose_price),
                        o.map_or(0, |o| int(o.chose_minutes)),
                        o.map_or(0, |o| o.level),
                    ]);
                }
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
                    "at_home",
                ],
                "hours": self.hours.iter().map(|(b, h)| json!([b.0, h])).collect::<Vec<_>>(),
                "set_offs_columns": [
                    "body", "tick", "night", "level_ppm", "home_would_answer_ppm",
                    "walk_permille", "walk_minutes",
                ],
                "set_offs": self.set_offs,
                "kinds": sim::brain::ShadowKind::ALL.map(sim::brain::ShadowKind::name),
                "weighings_columns": [
                    "body", "tick", "real_kind", "real_x", "real_y", "real_held",
                    "real_value_ppm", "real_price_ppm", "pick", "pick_kind", "pick_x", "pick_y",
                    "pick_value_ppm", "pick_price_ppm", "home_known", "home_value_ppm",
                    "home_price_ppm", "own_by", "own_value_ppm", "own_price_ppm", "level_ppm",
                    "home_minutes",
                ],
                "weighings": self.weighings,
                "fires_columns": [
                    "body", "day", "own", "words", "places", "chose", "chose_with", "could_with",
                    "differs", "priced_with", "chose_price_ppm", "chose_minutes", "level_ppm",
                ],
                "fires": self.fires,
                "fire_words": self.words.iter().map(|(b, d, w)| json!([b, d, w])).collect::<Vec<_>>(),
            },
        })
    }
}
