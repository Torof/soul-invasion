//! Hearing, a law of sound (the « nothing read from a register » lot, 12
//! December 2026; the whisper audit's F1, the project lead: « le feu
//! actuel est juste un faux feu »).
//!
//! A mind hears whoever speaks within earshot of it, at any hour and
//! anywhere: `trials.imitate_tiles` (the reach a voice carries at a fire,
//! already the fire's reach; no new number), a straight square around
//! where each lies. Nothing else: no register, no fire, no group. The
//! evening talk (D55, D56) reaches those within earshot of the one
//! speaking, wherever they lie; two who lie out of each other's earshot
//! never hear each other, even with a third between them. Earshot is the
//! same both ways, so whom a mind hears is who hears it.
//!
//! The talk's **gatherings** ([`Ears::gatherings`]) are only the pieces
//! of the evening that cannot touch each other (no voice crosses from one
//! to another); each is run as before, and every word inside one still
//! reaches only those within earshot of its speaker ([`Ears::hears`]).

use std::collections::BTreeMap;

use crate::{BodyId, Pos};

/// Who lay where to talk tonight, and the reach of a voice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Ears {
    /// Where each awake one lay down tonight (living, past infancy).
    at: BTreeMap<BodyId, Pos>,
    /// How far a voice carries, in tiles (`trials.imitate_tiles`).
    reach: i32,
}

impl Ears {
    /// The evening's ears: who lay where, the voice's reach.
    pub(super) fn new(at: BTreeMap<BodyId, Pos>, reach: u32) -> Self {
        Self {
            at,
            reach: i32::try_from(reach).unwrap_or(i32::MAX),
        }
    }

    /// Whether `listener` heard `speaker` tonight: both lay down awake,
    /// within earshot of each other. Nobody hears itself.
    pub(super) fn hears(&self, listener: BodyId, speaker: BodyId) -> bool {
        if listener == speaker {
            return false;
        }
        let (Some(a), Some(b)) = (self.at.get(&listener), self.at.get(&speaker)) else {
            return false;
        };
        (a.x - b.x).abs() <= self.reach && (a.y - b.y).abs() <= self.reach
    }

    /// Whom `id` heard tonight, by id.
    pub(super) fn of(&self, id: BodyId) -> Vec<BodyId> {
        self.at
            .keys()
            .copied()
            .filter(|&o| self.hears(id, o))
            .collect()
    }

    /// `id` and whom it heard, by id: the audience of what it says.
    pub(super) fn audience(&self, id: BodyId) -> Vec<BodyId> {
        let mut all = self.of(id);
        all.push(id);
        all.sort_unstable();
        all
    }

    /// Where `id` lay to talk, if it did.
    pub(super) fn at(&self, id: BodyId) -> Option<Pos> {
        self.at.get(&id).copied()
    }

    /// The pieces of the evening no voice crosses between, each with
    /// where its first one lay (a key for the measures) and its people by
    /// id; one alone is a piece of its own. A bookkeeping of the talk, not
    /// a circle: inside one, each hears only those within its earshot.
    pub(super) fn gatherings(&self) -> Vec<(Pos, Vec<BodyId>)> {
        let ids: Vec<BodyId> = self.at.keys().copied().collect();
        let mut piece: BTreeMap<BodyId, usize> = BTreeMap::new();
        let mut out: Vec<(Pos, Vec<BodyId>)> = Vec::new();
        for &start in &ids {
            if piece.contains_key(&start) {
                continue;
            }
            let n = out.len();
            let mut members = vec![start];
            piece.insert(start, n);
            let mut next = 0;
            while next < members.len() {
                let a = members[next];
                next += 1;
                for &b in &ids {
                    if !piece.contains_key(&b) && self.hears(a, b) {
                        piece.insert(b, n);
                        members.push(b);
                    }
                }
            }
            members.sort_unstable();
            out.push((self.at[&members[0]], members));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ears(at: &[(u32, i32, i32)]) -> Ears {
        Ears::new(
            at.iter()
                .map(|&(id, x, y)| (BodyId(id), Pos { x, y }))
                .collect(),
            12,
        )
    }

    #[test]
    fn a_voice_reaches_only_those_within_earshot_wherever_they_lie() {
        // Three in a row, 10 m apart: the middle one hears both, the ends
        // never hear each other, though one piece of talk holds them.
        let e = ears(&[
            (1, 0, 0),
            (2, 10, 0),
            (3, 20, 0),
            (4, 500, 500),
            (5, 505, 498),
        ]);
        assert!(e.hears(BodyId(1), BodyId(2)) && e.hears(BodyId(2), BodyId(1)));
        assert!(e.hears(BodyId(2), BodyId(3)));
        assert!(!e.hears(BodyId(1), BodyId(3)));
        assert!(!e.hears(BodyId(1), BodyId(1)));
        assert_eq!(e.of(BodyId(2)), vec![BodyId(1), BodyId(3)]);
        assert_eq!(e.audience(BodyId(1)), vec![BodyId(1), BodyId(2)]);
        // Two lying out, far from any camp, talk together: no fire needed.
        assert!(e.hears(BodyId(4), BodyId(5)));
        let pieces = e.gatherings();
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[0].1, vec![BodyId(1), BodyId(2), BodyId(3)]);
        assert_eq!(pieces[1].1, vec![BodyId(4), BodyId(5)]);
        // One who never lay down to talk hears nobody.
        assert!(!e.hears(BodyId(9), BodyId(1)));
    }
}
