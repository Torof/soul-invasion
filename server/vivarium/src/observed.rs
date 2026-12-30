//! The couples as we observe them (30 December 2026, the decision of 29
//! December: no « married » box in any head; a couple is what we see).
//! The JSON's `couples_observed` block, counted at each dawn beside
//! [`crate::couples::Lived`] and without the world's register: an
//! observed couple at a dawn is two grown bodies (sixteen and more,
//! [`crate::nights::NightsProbe`]'s nights), each the one the other
//! turns to ([`sim::brain::Brains::standings_held`]'s figure, the
//! greatest refuge of `Mind::attachment`), whose last lays of the night
//! were in one campement by the chain
//! ([`sim::campement::Campements::fire_by_chain`], `camps.chain_tiles`,
//! D64: [`crate::couples::Lain::fire`]). No register is read: the world
//! marries nobody (D49, amended 30 December 2026). A body's partner ([`Observed::partner`]) is the other of its
//! latest observed pair: what every measure of « the two of a couple »
//! stands on (lot 9, step 2). A measure: no rule reads it.
//!
//! **Two readings, told apart** (30 December 2026, a measuring tool).
//! The reading above is the « mutual refuge » pairs: it keeps its keys.
//! Each such pair has a kind ([`Kind`]): direct kin by the world's
//! register (the vivarium is the observer and may read it), else two
//! who held one act together at least in the run, else neither. A second
//! reading stands beside it, the « mutual first act partner » pairs
//! ([`WINDOW_DAWNS`], [`LEAST_ACTS`]): at a dawn, two living grown bodies
//! neither of whom held more acts with anyone else than with the other
//! over the window, with [`LEAST_ACTS`] acts together in it at least.
//! Both readings write each pair on its own line (`pairs[]`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::BodyId;

use crate::couples::Lain;

/// The second reading's window: the dawns whose acts are counted, the
/// one being read and the fifteen before it (sixteen journées, one
/// season). A measure's window, not a law of the world.
pub const WINDOW_DAWNS: u64 = 16;

/// The second reading's floor: the acts two must have held together in
/// the window. A measure's floor, not a law of the world.
pub const LEAST_ACTS: u64 = 2;

/// The nearness of « lain within 2 tiles » in the pairs' lines: a
/// measure's reach, not a law of the world.
pub const NEAR_TILES: i64 = 2;

/// A pair, the lower id first.
type Pair = (BodyId, BodyId);

/// What a « mutual refuge » pair is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Direct kin by the register (`World::direct_kin`: parent, child,
    /// sibling, grandparent, grandchild).
    Kin,
    /// Not kin, and the two held one act together at least in the run.
    Acts,
    /// Neither.
    Neither,
}

impl Kind {
    /// Its name in the JSON.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Kin => "kin",
            Kind::Acts => "acts",
            Kind::Neither => "neither",
        }
    }
}

/// The dawns one pair was seen at by one reading.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Span {
    /// The day (from 1) of the first dawn and of the last.
    first: u64,
    last: u64,
    /// The dawns counted, in a row or not.
    dawns: u64,
}

/// One reading's pairs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Reading {
    /// The pairs at the last dawn.
    last: BTreeSet<Pair>,
    /// Each pair ever seen.
    seen: BTreeMap<Pair, Span>,
    /// The births whose mother and register's father were a pair at the
    /// last dawn before.
    births_of_pairs: u64,
}

impl Reading {
    /// A pair seen at the dawn opening `day`.
    fn see(&mut self, day: u64, p: Pair) {
        self.last.insert(p);
        let span = self.seen.entry(p).or_default();
        if span.dawns == 0 {
            span.first = day;
        }
        span.last = day;
        span.dawns += 1;
    }

    /// The totals: pairs at the last dawn, pair-dawns, pairs ever, the
    /// median dawns (the lower of the two middle ones with an even
    /// count).
    fn totals(&self) -> (usize, u64, usize, u64) {
        let mut lengths: Vec<u64> = self.seen.values().map(|s| s.dawns).collect();
        lengths.sort_unstable();
        let median = lengths
            .get(lengths.len().saturating_sub(1) / 2)
            .copied()
            .unwrap_or(0);
        (self.last.len(), lengths.iter().sum(), lengths.len(), median)
    }
}

/// The observed couples ([`crate::nights::NightsProbe::observed`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Observed {
    /// The dawns counted.
    dawns: u64,
    /// The « mutual refuge » pairs: the first reading.
    refuge: Reading,
    /// The « mutual first act partner » pairs: the second reading.
    first_act: Reading,
    /// The births.
    births: u64,
    /// Each body's partner: the other of its latest « mutual refuge »
    /// pair.
    partners: BTreeMap<BodyId, BodyId>,
    /// Each change of a body's partner: the day (from 1) of the dawn,
    /// the body, its new partner.
    changes: Vec<(u64, BodyId, BodyId)>,
    /// Each body's first act partners at the latest dawn it had one.
    act_partners: BTreeMap<BodyId, BTreeSet<BodyId>>,
    /// Each pair's acts: the dawns counted when each ended.
    acts: BTreeMap<Pair, Vec<u64>>,
    /// The pairs of either reading that are direct kin by the register.
    kin: BTreeSet<Pair>,
    /// Each pair's children by the register, and the children counted.
    children: BTreeMap<Pair, u64>,
    counted: BTreeSet<BodyId>,
    /// Each pair's nights with both last lays in one campement by the
    /// chain, and those with the lays within [`NEAR_TILES`].
    camp_nights: BTreeMap<Pair, u64>,
    near_nights: BTreeMap<Pair, u64>,
}

/// A pair, the lower id first.
fn pair(a: BodyId, b: BodyId) -> Pair {
    if a < b { (a, b) } else { (b, a) }
}

/// Whether two last lays are within [`NEAR_TILES`].
fn near(a: &Lain, b: &Lain) -> bool {
    let (Some(p), Some(q)) = (a.at, b.at) else {
        return false;
    };
    let (dx, dy) = (i64::from(p.x - q.x), i64::from(p.y - q.y));
    dx * dx + dy * dy <= NEAR_TILES * NEAR_TILES
}

impl Observed {
    /// `id`'s partner, for every measure that means « the two of a
    /// couple » (lot 9, step 2, 30 December 2026): the other of its
    /// latest observed pair (the « mutual refuge » reading), alive or
    /// not; `None` when it was never observed in a pair.
    #[must_use]
    pub fn partner(&self, id: BodyId) -> Option<BodyId> {
        self.partners.get(&id).copied()
    }

    /// `id`'s first act partners: the others of its « mutual first act
    /// partner » pairs at the latest dawn it was in one (several on a
    /// tie), alive or not; empty when it never was.
    #[must_use]
    pub fn act_partners(&self, id: BodyId) -> Vec<BodyId> {
        self.act_partners
            .get(&id)
            .map(|set| set.iter().copied().collect())
            .unwrap_or_default()
    }

    /// The couples of the measures: each body with its partner, once, the
    /// lower id first.
    #[must_use]
    pub fn couples(&self) -> BTreeSet<(BodyId, BodyId)> {
        self.partners.iter().map(|(&a, &b)| pair(a, b)).collect()
    }

    /// Each change of a body's partner, in order: the day (from 1) of
    /// the dawn, the body, its new partner.
    #[must_use]
    pub fn changes(&self) -> &[(u64, BodyId, BodyId)] {
        &self.changes
    }

    /// An act for two ended between `a` and `b`.
    pub fn embraced(&mut self, a: BodyId, b: BodyId) {
        self.acts.entry(pair(a, b)).or_default().push(self.dawns);
    }

    /// A child seen in the register, of `mother` and `father`: counted
    /// once.
    pub fn child(&mut self, child: BodyId, mother: BodyId, father: BodyId) {
        if self.counted.insert(child) {
            *self.children.entry(pair(mother, father)).or_default() += 1;
        }
    }

    /// The acts of the window ending at the dawn being read, by pair.
    fn window(&self) -> BTreeMap<Pair, u64> {
        let from = (self.dawns + 1).saturating_sub(WINDOW_DAWNS);
        self.acts
            .iter()
            .filter_map(|(&p, stamps)| {
                let n = stamps.iter().filter(|&&s| s >= from).count() as u64;
                (n > 0).then_some((p, n))
            })
            .collect()
    }

    /// A dawn opening `day` (from 1): the pairs of both readings among
    /// `lain` (each living grown body's last lay, by id), `figures`
    /// naming whom each mind turns to, `kin` the register's direct kin.
    pub fn dawn(
        &mut self,
        day: u64,
        lain: &[Lain],
        figures: &BTreeMap<BodyId, BodyId>,
        kin: impl Fn(BodyId, BodyId) -> bool,
    ) {
        // The second reading's acts: each body's most with one other.
        let window = self.window();
        let mut most: BTreeMap<BodyId, u64> = BTreeMap::new();
        for (&(a, b), &n) in &window {
            for id in [a, b] {
                let m = most.entry(id).or_default();
                *m = (*m).max(n);
            }
        }
        self.dawns += 1;
        self.refuge.last.clear();
        self.first_act.last.clear();
        let mut renewed: BTreeSet<BodyId> = BTreeSet::new();
        for (i, a) in lain.iter().enumerate() {
            for b in &lain[i + 1..] {
                let p = pair(a.id, b.id);
                if a.fire.is_some() && a.fire == b.fire {
                    *self.camp_nights.entry(p).or_default() += 1;
                }
                if near(a, b) {
                    *self.near_nights.entry(p).or_default() += 1;
                }
                let observed = figures.get(&a.id) == Some(&b.id)
                    && figures.get(&b.id) == Some(&a.id)
                    && a.fire.is_some()
                    && a.fire == b.fire;
                if observed {
                    self.refuge.see(day, p);
                    for (one, other) in [(a.id, b.id), (b.id, a.id)] {
                        if self.partners.insert(one, other) != Some(other) {
                            self.changes.push((day, one, other));
                        }
                    }
                }
                let together = window.get(&p).copied().unwrap_or(0);
                let first = together >= LEAST_ACTS
                    && most.get(&a.id) == Some(&together)
                    && most.get(&b.id) == Some(&together);
                if first {
                    self.first_act.see(day, p);
                    for (one, other) in [(a.id, b.id), (b.id, a.id)] {
                        if renewed.insert(one) {
                            self.act_partners.remove(&one);
                        }
                        self.act_partners.entry(one).or_default().insert(other);
                    }
                }
                if (observed || first) && kin(a.id, b.id) {
                    self.kin.insert(p);
                }
            }
        }
    }

    /// A birth: `child`, of `mother` and the register's `father`.
    pub fn born(&mut self, child: BodyId, mother: BodyId, father: BodyId) {
        self.births += 1;
        let p = pair(mother, father);
        self.refuge.births_of_pairs += u64::from(self.refuge.last.contains(&p));
        self.first_act.births_of_pairs += u64::from(self.first_act.last.contains(&p));
        self.child(child, mother, father);
    }

    /// A « mutual refuge » pair's kind.
    fn kind(&self, p: Pair) -> Kind {
        if self.kin.contains(&p) {
            Kind::Kin
        } else if self.acts.contains_key(&p) {
            Kind::Acts
        } else {
            Kind::Neither
        }
    }

    /// One reading's pairs, a line each.
    fn lines(&self, reading: &Reading, kinds: bool) -> Vec<Value> {
        let count = |map: &BTreeMap<Pair, u64>, p: &Pair| map.get(p).copied().unwrap_or(0);
        reading
            .seen
            .iter()
            .map(|(p, span)| {
                let mut line = json!({
                    "a": p.0.0,
                    "b": p.1.0,
                    "first_dawn": span.first,
                    "last_dawn": span.last,
                    "dawns": span.dawns,
                    "acts": self.acts.get(p).map_or(0, Vec::len),
                    "children": count(&self.children, p),
                    "nights_one_campement": count(&self.camp_nights, p),
                    "nights_within_2": count(&self.near_nights, p),
                });
                if kinds {
                    line["kind"] = json!(self.kind(*p).name());
                }
                line
            })
            .collect()
    }

    /// The JSON block.
    #[must_use]
    pub fn json(&self) -> Value {
        let (last, pair_dawns, ever, median) = self.refuge.totals();
        let kinds = |pairs: &mut dyn Iterator<Item = &Pair>| {
            let mut n = [0_u64; 3];
            for p in pairs {
                n[self.kind(*p) as usize] += 1;
            }
            json!({ "kin": n[0], "acts": n[1], "neither": n[2] })
        };
        let (act_last, act_pair_dawns, act_ever, act_median) = self.first_act.totals();
        json!({
            "dawns": self.dawns,
            "pairs_last_dawn": last,
            "pair_dawns": pair_dawns,
            "pairs_ever": ever,
            "median_dawns": median,
            "births": self.births,
            "births_of_observed": self.refuge.births_of_pairs,
            "kinds_last_dawn": kinds(&mut self.refuge.last.iter()),
            "kinds_ever": kinds(&mut self.refuge.seen.keys()),
            "pairs": self.lines(&self.refuge, true),
            "first_act": {
                "window_dawns": WINDOW_DAWNS,
                "least_acts": LEAST_ACTS,
                "pairs_last_dawn": act_last,
                "pair_dawns": act_pair_dawns,
                "pairs_ever": act_ever,
                "median_dawns": act_median,
                "births_of_observed": self.first_act.births_of_pairs,
                "pairs": self.lines(&self.first_act, false),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::map::Pos;

    fn lain(id: u32, fire: Option<i32>) -> Lain {
        Lain {
            id: BodyId(id),
            at: Some(Pos::new(0, 0)),
            fire: fire.map(|f| Pos::new(f, 0)),
            own: true,
        }
    }

    #[test]
    fn a_pair_is_observed_when_each_turns_to_the_other_and_they_lay_at_one_fire() {
        let figures: BTreeMap<BodyId, BodyId> = [(1, 2), (2, 1), (3, 4), (4, 3), (5, 1)]
            .into_iter()
            .map(|(a, b)| (BodyId(a), BodyId(b)))
            .collect();
        let mut o = Observed::default();
        // 3 and 4 are kin by the register. 1 and 2 held two acts, each
        // the other's most; 5 held one with 1, who held more with 2.
        let kin = |a: BodyId, b: BodyId| pair(a, b) == (BodyId(3), BodyId(4));
        o.embraced(BodyId(1), BodyId(2));
        o.embraced(BodyId(2), BodyId(1));
        o.embraced(BodyId(5), BodyId(1));
        // 1 and 2: each other's figure at one fire. 3 and 4: each
        // other's figure, at two fires. 5 turns to 1, who does not turn
        // to it; 6 and 7 lie out.
        let night = [
            lain(1, Some(0)),
            lain(2, Some(0)),
            lain(3, Some(0)),
            lain(4, Some(90)),
            lain(5, Some(0)),
            lain(6, None),
            lain(7, None),
        ];
        o.dawn(2, &night, &figures, kin);
        o.born(BodyId(8), BodyId(2), BodyId(1));
        o.born(BodyId(9), BodyId(4), BodyId(3));
        let mut next = night;
        next[3] = lain(4, Some(0));
        o.dawn(3, &next, &figures, kin);
        assert_eq!(
            o.json(),
            json!({
                "dawns": 2,
                "pairs_last_dawn": 2,
                "pair_dawns": 3,
                "pairs_ever": 2,
                "median_dawns": 1,
                "births": 2,
                "births_of_observed": 1,
                "kinds_last_dawn": { "kin": 1, "acts": 1, "neither": 0 },
                "kinds_ever": { "kin": 1, "acts": 1, "neither": 0 },
                "pairs": [
                    {
                        "a": 1, "b": 2, "kind": "acts",
                        "first_dawn": 2, "last_dawn": 3, "dawns": 2,
                        "acts": 2, "children": 1,
                        "nights_one_campement": 2, "nights_within_2": 2,
                    },
                    {
                        "a": 3, "b": 4, "kind": "kin",
                        "first_dawn": 3, "last_dawn": 3, "dawns": 1,
                        "acts": 0, "children": 1,
                        "nights_one_campement": 1, "nights_within_2": 2,
                    },
                ],
                "first_act": {
                    "window_dawns": 16,
                    "least_acts": 2,
                    "pairs_last_dawn": 1,
                    "pair_dawns": 2,
                    "pairs_ever": 1,
                    "median_dawns": 2,
                    "births_of_observed": 1,
                    "pairs": [{
                        "a": 1, "b": 2,
                        "first_dawn": 2, "last_dawn": 3, "dawns": 2,
                        "acts": 2, "children": 1,
                        "nights_one_campement": 2, "nights_within_2": 2,
                    }],
                },
            })
        );
        assert_eq!(o.act_partners(BodyId(2)), [BodyId(1)]);
        assert_eq!(o.act_partners(BodyId(5)), Vec::<BodyId>::new());
        // A partner is the other of the latest observed pair; 3 and 4
        // were one from the second dawn only.
        assert_eq!(o.partner(BodyId(1)), Some(BodyId(2)));
        assert_eq!(o.partner(BodyId(4)), Some(BodyId(3)));
        assert_eq!(o.partner(BodyId(5)), None);
        assert_eq!(o.partner(BodyId(6)), None);
        assert_eq!(
            o.changes(),
            [
                (2, BodyId(1), BodyId(2)),
                (2, BodyId(2), BodyId(1)),
                (3, BodyId(3), BodyId(4)),
                (3, BodyId(4), BodyId(3)),
            ]
        );
    }
}
