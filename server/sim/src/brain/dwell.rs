//! A point of the land read one way: what a journée lived from it costs
//! (D56 amended, 25 December 2026; the card
//! `content/ai-reserve/review/plan/cerveau/lieu-lot1-2026-12-25.md`; the
//! project lead: « quand on fait la pesée d'un endroit… un humain… verra
//! aussi les alentours… à voir comment est-ce que nous, on peut l'amener
//! de façon naturelle dans une pesée »).
//!
//! **In shadow in this lot**: the move's trace ([`super::moved`]) computes
//! it beside each weighing, and no weighing reads it.
//!
//! **The reading.** A body asks things of its land every journée; each
//! thing asked ([`Asked`]) comes so many times a journée, and the memory
//! keeps spots that answer it ([`Answer`]). From a point, a thing asked
//! costs what its best known answer costs: the walk there and back and the
//! effort at the spot, as many times as the journée asks it. A thing whose
//! best answer costs as much as it is worth is not known from the point
//! ([`Got::known`]): what the unknown is worth is not chosen here. The
//! journée's light bounds the whole: past it, every thing asked is
//! answered in the same share.
//!
//! **No list of criteria.** This file names no kind of thing asked and no
//! point of its own: what is asked, how often and where it is answered
//! come from the daily weighing's own set of objectives
//! ([`super::asks::asked`]); the point is a parameter, and the place a
//! mind sleeps at is read as any other. Two tests hold it: the same point
//! reads the same whatever the mind's own place, and no line here names
//! one.
//!
//! Simplifications, named: the best answer alone serves a thing asked
//! whole (the head keeps no stock of a spot: it learns it bare by seeing
//! it); the walks are straight lines at the detour it learnt, never a way
//! searched; time has no price of its own (the daily weighing's law of 23
//! December 2026): it weighs by the light it takes.

use crate::Pos;

/// A spot the memory keeps that answers a thing asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Answer {
    /// Where.
    pub(super) at: Pos,
    /// What a visit gives, in thousandths of the unit asked.
    pub(super) gives: u64,
    /// The minutes a visit spends at the spot.
    pub(super) minutes: u64,
    /// What those minutes cost, in millionths of a day of need.
    pub(super) effort: i64,
}

/// A thing the body asks every journée, and the spots that answer it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Asked {
    /// How much a journée asks, in thousandths of its unit.
    pub(super) asks: u64,
    /// What it is worth answered whole, in per mille of a day of need.
    pub(super) worth: i64,
    /// The spots known.
    pub(super) answers: Vec<Answer>,
}

/// A thing asked as a point answers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Got {
    /// The share answered, per mille.
    pub(super) served: u64,
    /// What answering it costs a journée, in per mille of a day of need.
    pub(super) cost: i64,
    /// The minutes it takes a journée.
    pub(super) minutes: u64,
    /// Whether a spot known answers it for less than it is worth.
    pub(super) known: bool,
}

/// The land between two points as a body walks it: the minutes and the
/// cost of the walk one way, in per mille of a day of need; and the
/// minutes of light of a journée.
pub(super) struct Ground<'a> {
    pub(super) walk: &'a dyn Fn(Pos, Pos) -> (u64, i64),
    pub(super) light: u64,
}

/// What one visit to `spot` costs from a point whose walk there, one
/// way, costs `walk` per mille of a day of need: the walk there and back
/// and the effort at the spot, in millionths of a day of need.
pub(super) fn visit(walk: i64, spot: &Answer) -> i64 {
    walk.saturating_mul(2_000).saturating_add(spot.effort)
}

/// What each thing `asked` costs a journée lived from `point` (the
/// module's text), in their order.
pub(super) fn read(point: Pos, asked: &[Asked], ground: &Ground<'_>) -> Vec<Got> {
    let mut got: Vec<Got> = asked
        .iter()
        .map(|a| {
            a.answers
                .iter()
                .filter(|s| s.gives > 0)
                .map(|s| {
                    let visits = a.asks.saturating_mul(1000) / s.gives;
                    let (minutes, cost) = (ground.walk)(point, s.at);
                    let v = i64::try_from(visits).unwrap_or(i64::MAX);
                    (
                        visit(cost, s).saturating_mul(v) / 1_000_000,
                        (minutes.saturating_mul(2) + s.minutes).saturating_mul(visits) / 1000,
                        (s.at.y, s.at.x),
                    )
                })
                .min()
                .filter(|&(cost, ..)| cost < a.worth)
                .map_or_else(Got::default, |(cost, minutes, _)| Got {
                    served: 1000,
                    cost,
                    minutes,
                    known: true,
                })
        })
        .collect();
    let all: u64 = got.iter().map(|g| g.minutes).sum();
    if all > ground.light {
        for g in &mut got {
            g.served = g.served * ground.light / all;
            g.cost = g.cost * i64::try_from(ground.light).unwrap_or(i64::MAX)
                / i64::try_from(all).unwrap_or(i64::MAX);
            g.minutes = g.minutes * ground.light / all;
        }
    }
    got
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tile walked a minute, a per mille of a day of need.
    fn flat(a: Pos, b: Pos) -> (u64, i64) {
        let d = u64::from((a.x - b.x).unsigned_abs() + (a.y - b.y).unsigned_abs());
        (d, i64::try_from(d).unwrap_or(0))
    }

    fn spot(x: i32, gives: u64) -> Answer {
        Answer {
            at: Pos::new(x, 0),
            gives,
            minutes: 10,
            effort: 5_000,
        }
    }

    #[test]
    fn a_thing_asked_costs_its_best_answer_as_often_as_the_journee_asks_it() {
        let ground = Ground {
            walk: &flat,
            light: 600,
        };
        // Asked twice a journée, a visit answering it once: the nearer
        // spot, there and back and the effort there, twice.
        let asked = [Asked {
            asks: 2000,
            worth: 1000,
            answers: vec![spot(40, 1000), spot(10, 1000)],
        }];
        let got = read(Pos::new(0, 0), &asked, &ground);
        assert_eq!(
            got[0],
            Got {
                served: 1000,
                cost: 2 * (2 * 10 + 5),
                minutes: 2 * (2 * 10 + 10),
                known: true,
            }
        );
        // The same thing, the same spots, from the far spot's side: the
        // same law, the other spot.
        let there = read(Pos::new(40, 0), &asked, &ground);
        assert_eq!(there[0].cost, 2 * 5);
        // A spot giving half a visit's worth is walked to twice as often.
        let thin = [Asked {
            answers: vec![spot(10, 500)],
            ..asked[0].clone()
        }];
        assert_eq!(read(Pos::new(0, 0), &thin, &ground)[0].cost, 4 * 25);
    }

    #[test]
    fn what_costs_as_much_as_it_is_worth_is_not_known_and_the_light_bounds_the_journee() {
        let ground = Ground {
            walk: &flat,
            light: 600,
        };
        let far = [Asked {
            asks: 1000,
            worth: 1000,
            answers: vec![spot(500, 1000)],
        }];
        // 1,005 for a thing worth 1,000: not known from here, nothing
        // counted; no spot at all, the same.
        assert_eq!(read(Pos::new(0, 0), &far, &ground)[0], Got::default());
        let none = [Asked {
            answers: Vec::new(),
            ..far[0].clone()
        }];
        assert_eq!(read(Pos::new(0, 0), &none, &ground)[0], Got::default());
        // Two things asked whose answers take twice the light: each is
        // answered by half.
        let long = Asked {
            asks: 1000,
            worth: 10_000,
            answers: vec![Answer {
                at: Pos::new(0, 0),
                gives: 1000,
                minutes: 600,
                effort: 100_000,
            }],
        };
        let got = read(Pos::new(0, 0), &[long.clone(), long], &ground);
        assert_eq!((got[0].served, got[0].cost, got[0].minutes), (500, 50, 300));
        assert_eq!(got[0], got[1]);
    }

    #[test]
    fn no_line_of_the_reading_names_a_kind_of_thing_asked_nor_a_place_of_its_own() {
        // The lot's guard (the project lead refused a list of criteria):
        // what is asked comes from the daily weighing's set, the point is
        // a parameter. A word of this list in this file, doc or code,
        // fails here.
        let named = [
            "home", "camp", "bed", "hearth", "water", "drink", "drinks", "thirst", "food", "eat",
            "eats", "hunger", "gather", "gathers", "grove", "plant", "plants", "fruit",
        ];
        let source = include_str!("dwell.rs");
        let code = source.split("\n#[cfg(test)]\nmod tests").next().unwrap();
        for (n, line) in code.lines().enumerate() {
            for word in line
                .split(|c: char| !c.is_alphabetic())
                .map(str::to_lowercase)
            {
                assert!(
                    !named.contains(&word.as_str()),
                    "dwell.rs:{}: the reading names « {word} »",
                    n + 1
                );
            }
        }
    }
}
