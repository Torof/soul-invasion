//! The couples as they live (24 December 2026, the appreciation's lot 1:
//! the measuring tool, before any law changes). The JSON's
//! `couples_lived` block: each night, where each grown body lay last
//! ([`crate::nights::NightsProbe`]'s lays, sixteen and more), and for
//! each pair of them how near they lay, whether one is the other's
//! partner that night ([`crate::observed::Observed::partner`]: the other
//! of its latest observed pair; lot 9, step 2) or not; and at
//! each season's end, each mind's figure and its own in the order of
//! their ties ([`sim::brain::Brains::standings_held`]), to read beside
//! `circles` where each stands on the other's page.
//!
//! How near, by the scales the code already has, the nearest that holds:
//! side by side (`place.bond_felt_tiles`, the other's presence felt),
//! near (`moving.circle_near_tiles`, the night that counts on a page),
//! within voice (`trials.imitate_tiles`), at one hearth (their lays in
//! one campement by the chain, `camps.chain_tiles`, D64), else apart. A
//! measure: no rule reads it.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::BodyId;
use sim::brain::{PagesHeld, PagesTally, StandingsHeld};
use sim::map::Pos;

/// The scales of a night's nearness, in tiles.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Scales {
    /// `place.bond_felt_tiles`.
    pub side: u32,
    /// `moving.circle_near_tiles`.
    pub near: u32,
    /// `trials.imitate_tiles`.
    pub voice: u32,
}

/// Where a grown body lay last in a night.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lain {
    /// Who.
    pub id: BodyId,
    /// Its last lay; `None`: it never lay down.
    pub at: Option<Pos>,
    /// The campement's fire of that lay by the chain; `None`: beyond all.
    pub fire: Option<Pos>,
    /// That campement is its own.
    pub own: bool,
    /// Whom the world wrote its spouse: read by
    /// [`crate::observed::Observed`]'s comparison only (to delete at lot
    /// 9's step 6).
    pub spouse: Option<BodyId>,
}

/// The couples as they live ([`crate::Report::night_classes`] holds it).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lived {
    scales: Scales,
    /// The journées elapsed at each night's dawn, in order.
    days: Vec<u64>,
    /// Each grown body's nights, one letter a night of `days`.
    bodies: BTreeMap<BodyId, Vec<u8>>,
    /// Each pair's nights, the lower id first, one letter a night.
    pairs: BTreeMap<(BodyId, BodyId), Vec<u8>>,
    /// The standings at each season's end, with its journée.
    standings: Vec<(u64, StandingsHeld)>,
    /// The good and the harm each mind saw of each person at each
    /// season's end, in shadow (the appreciation's lot 2).
    pages: Vec<(u64, PagesHeld)>,
    /// The counter of the pages' door, since the start.
    tally: PagesTally,
    /// Each turning to another for the act for two (the appreciation's
    /// lot 4a, `sim::desire`): the tick, who, to whom, whether the world
    /// wrote them spouses then, and the desire of who turned, per mille.
    asks: Vec<[u64; 5]>,
    /// Each act for two ended: the tick, who turned first, who answered,
    /// whether the world wrote them spouses then, what it calmed of each
    /// (per mille), and whether it was night.
    acts: Vec<[u64; 7]>,
}

/// A body's night: at its own campement, at another's, out, never lain.
fn body_letter(l: &Lain) -> u8 {
    match (l.at, l.fire) {
        (None, _) => b'-',
        (Some(_), Some(_)) if l.own => b'c',
        (Some(_), Some(_)) => b'o',
        (Some(_), None) => b'x',
    }
}

/// A pair's night, the nearest scale that holds, `a` apart, `z` when one
/// never lay down; upper case when `partners`: one is the other's partner
/// ([`crate::observed::Observed::partner`]).
fn pair_letter(one: &Lain, other: &Lain, scales: Scales, partners: bool) -> u8 {
    let letter = match (one.at, other.at) {
        (Some(here), Some(there)) => {
            let (dx, dy) = (i64::from(here.x - there.x), i64::from(here.y - there.y));
            let within = |tiles: u32| dx * dx + dy * dy <= i64::from(tiles) * i64::from(tiles);
            if within(scales.side) {
                b's'
            } else if within(scales.near) {
                b'n'
            } else if within(scales.voice) {
                b'v'
            } else if one.fire.is_some() && one.fire == other.fire {
                b'h'
            } else {
                b'a'
            }
        }
        _ => b'z',
    };
    if partners {
        letter.to_ascii_uppercase()
    } else {
        letter
    }
}

impl Lived {
    /// A dawn, `day` journées elapsed: the night counted, from where each
    /// grown body lay last (`lain`, by id), `partner` naming each body's
    /// partner after this dawn ([`crate::observed::Observed::partner`]).
    pub fn dawn(
        &mut self,
        day: u64,
        scales: Scales,
        lain: &[Lain],
        partner: impl Fn(BodyId) -> Option<BodyId>,
    ) {
        self.scales = scales;
        let night = self.days.len();
        self.days.push(day);
        for (i, a) in lain.iter().enumerate() {
            let mine = self.bodies.entry(a.id).or_default();
            mine.resize(night, b'_');
            mine.push(body_letter(a));
            for b in &lain[i + 1..] {
                let ours = self.pairs.entry((a.id, b.id)).or_default();
                ours.resize(night, b'_');
                let partners = partner(a.id) == Some(b.id) || partner(b.id) == Some(a.id);
                ours.push(pair_letter(a, b, scales, partners));
            }
        }
    }

    /// A season's end: each mind's figure and its own by their ties.
    pub fn season_ended(&mut self, day: u64, standings: StandingsHeld) {
        self.standings.push((day, standings));
    }

    /// A season's end: the good and the harm each mind saw of each person
    /// (the pages of `sim::brain`, in shadow), and the door's counter so far.
    pub fn pages(&mut self, day: u64, pages: PagesHeld, tally: PagesTally) {
        self.pages.push((day, pages));
        self.tally = tally;
    }

    /// One turned to another for the act for two (`sim::desire`).
    pub fn asked(&mut self, row: [u64; 5]) {
        self.asks.push(row);
    }

    /// An act for two ended (`sim::desire`).
    pub fn embraced(&mut self, row: [u64; 7]) {
        self.acts.push(row);
    }

    /// The JSON block: the pairs ever partners or ever lain within
    /// voice, the others left out.
    #[must_use]
    pub fn json(&self) -> Value {
        let text = |v: &Vec<u8>| {
            let mut v = v.clone();
            v.resize(self.days.len(), b'_');
            String::from_utf8(v).unwrap_or_default()
        };
        let bodies: Vec<Value> = self
            .bodies
            .iter()
            .map(|(id, n)| json!([id.0, text(n)]))
            .collect();
        let pairs: Vec<Value> = self
            .pairs
            .iter()
            .filter(|(_, n)| {
                n.iter()
                    .any(|c| c.is_ascii_uppercase() || matches!(c, b's' | b'n' | b'v'))
            })
            .map(|((a, b), n)| json!([a.0, b.0, text(n)]))
            .collect();
        let standings: Vec<Value> = self
            .standings
            .iter()
            .map(|(day, minds)| {
                let minds: Vec<Value> = minds
                    .iter()
                    .map(|(body, figure, own)| {
                        let own: Vec<u32> = own.iter().map(|o| o.0).collect();
                        json!([body.0, figure.map(|f| f.0), own])
                    })
                    .collect();
                json!({"day": day, "minds": minds})
            })
            .collect();
        let pages: Vec<Value> = self
            .pages
            .iter()
            .map(|(day, minds)| {
                let minds: Vec<Value> = minds
                    .iter()
                    .filter(|(_, _, of)| !of.is_empty())
                    .map(|(body, loss, of)| {
                        let of: Vec<Value> = of
                            .iter()
                            .map(|(who, page)| json!([who.0, page.good, page.harm]))
                            .collect();
                        json!([body.0, loss, of])
                    })
                    .collect();
                json!({"day": day, "minds": minds})
            })
            .collect();
        let t = &self.tally;
        json!({
            "pages": pages,
            "page_needs": sim::brain::PAGE_NEEDS,
            "page_moves": {
                "seen": t.seen,
                "several": t.several,
                "own": t.own,
                "unseen": t.unseen,
                "unpriced": t.unpriced,
                "given": t.given,
                "taken": t.taken,
                "spared": t.spared,
                "downs": t.downs,
                "let_down": t.let_down,
                "care_other": t.care_other,
                "care_other_given": t.care_other_given,
            },
            "tiles": {
                "side": self.scales.side,
                "near": self.scales.near,
                "voice": self.scales.voice,
            },
            "days": self.days,
            "bodies": bodies,
            "pairs": pairs,
            "standings": standings,
            "asks": self.asks,
            "acts": self.acts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lain(id: u32, x: Option<i32>, fire: Option<i32>, spouse: Option<u32>) -> Lain {
        Lain {
            id: BodyId(id),
            at: x.map(|x| Pos::new(x, 0)),
            fire: fire.map(|f| Pos::new(f, 0)),
            own: fire == Some(0),
            spouse: spouse.map(BodyId),
        }
    }

    #[test]
    fn a_pair_s_night_is_the_nearest_scale_and_partners_in_upper_case() {
        let s = Scales {
            side: 1,
            near: 4,
            voice: 12,
        };
        let a = lain(1, Some(0), Some(0), None);
        let cases = [
            (Some(1), Some(0), b'S'),
            (Some(4), Some(0), b'N'),
            (Some(12), Some(0), b'V'),
            (Some(25), Some(0), b'H'),
            (Some(25), Some(90), b'A'),
            (Some(25), None, b'A'),
            (None, None, b'Z'),
        ];
        for (x, fire, letter) in cases {
            let b = lain(2, x, fire, None);
            assert_eq!(pair_letter(&a, &b, s, true), letter, "{x:?} {fire:?}");
            assert_eq!(pair_letter(&a, &b, s, false), letter.to_ascii_lowercase());
        }
    }

    #[test]
    fn a_body_grown_later_has_its_first_nights_blank_and_far_pairs_are_left_out() {
        let s = Scales {
            side: 1,
            near: 4,
            voice: 12,
        };
        let mut lived = Lived::default();
        let (a, b) = (
            lain(1, Some(0), Some(0), None),
            lain(2, Some(3), Some(0), None),
        );
        lived.dawn(1, s, &[a, b], |_| None);
        lived.dawn(2, s, &[a, b, lain(3, Some(500), None, None)], |_| None);
        let v = lived.json();
        assert_eq!(v["days"], json!([1, 2]));
        assert_eq!(v["bodies"], json!([[1, "cc"], [2, "cc"], [3, "_x"]]));
        assert_eq!(v["pairs"], json!([[1, 2, "nn"]]));
    }
}
