//! Recall by association (the lot « association », 22 December 2026; the
//! card `review/conception-du-jeu/association/reflexion-association-2026-12-22.md`;
//! the project lead: « un cerveau qui sait effectivement faire par
//! association… qui appelle celui qui est nécessaire. Plutôt que de faire
//! une révision de tous les souvenirs… d'aller chercher uniquement celui
//! qui est utile »).
//!
//! Three laws, for every memory and every case:
//! - **Filed under what was there at its birth** (Tulving and Thomson
//!   1973; Li and Laird 2015): a memory is filed where it is written, under
//!   its cues (the need it served, the square of its place, the kind of
//!   thing, the person), each list in the order of a key that bounds what
//!   the recall's law will read of it (its strength then: a memory's
//!   strength only wears, [`super::carte::hold`]).
//! - **Only what changes calls** (Zacks et al. 2007; Sokolov 1963): a list
//!   opens on a cue that changed since the last thought — a need felt
//!   anew, a place come into sight, a thing seen anew, a person seen anew,
//!   a disappointment (a judgement fallen: « une déception fait baisser
//!   l'espoir », the project lead, 22 December 2026; it calls the other
//!   answers to the same question, Roese 1997).
//! - **One call, read in order, stopped at the first that cannot pay**
//!   (ACT-R, Anderson 2007; lot 5's law, [`super::willpower::recalls`]):
//!   each memory read is weighed whole; the call stops when the key of the
//!   next, which bounds it, cannot pay the price over the best already in
//!   mind. A key read and found too high is corrected then (no sweep).
//!
//! Simplified, said: the brain does this in parallel by content; an
//! index does it here; the same memory comes back at the same moment.

use std::collections::BTreeMap;

use super::PlaceKey;
use super::shadow::{First, Goal, Kind};
use crate::BodyId;

/// What a memory is filed under: what was there when it was born.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Cue {
    /// The need it served (0 thirst, 1 hunger).
    Need(u8),
    /// The square of its place (`place_of`).
    Area(PlaceKey),
    /// The kind of thing it does.
    Kind(Kind),
    /// The person it is for.
    Person(BodyId),
}

/// A goal kept as a memory: the journée it was last used (lot T3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Memo {
    pub(super) goal: Goal,
    pub(super) last: u32,
}

/// One list of the index: its memories by key, the strongest first; the
/// most any of its goals brings beside a need's relief (a gain, a
/// project's journée), an upper bound kept as they are filed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Bucket {
    entries: Vec<(u64, u32)>,
    gain: i64,
    per_day: i64,
}

impl Bucket {
    fn file(&mut self, key: u64, id: u32) {
        let at = self
            .entries
            .partition_point(|&(k, i)| (k, std::cmp::Reverse(i)) > (key, std::cmp::Reverse(id)));
        self.entries.insert(at, (key, id));
    }

    fn unfile(&mut self, id: u32) {
        self.entries.retain(|&(_, i)| i != id);
    }
}

/// The goals a mind did not do, kept as memories (lot T3), filed by their
/// cues (this lot).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Remembered {
    store: BTreeMap<u32, Memo>,
    next: u32,
    buckets: BTreeMap<Cue, Bucket>,
    /// Filed since the last thought that weighed, never weighed yet: read
    /// at the next, whatever its cues (a choice just made).
    fresh: Vec<u32>,
    /// The side of the squares its areas are filed by (`place_side`), set
    /// at its first filing.
    side: i32,
}

/// The key a goal is filed at: its strength on the journée it is filed,
/// its uses, as [`super::carte::hold`] reads them (`√hold`), never
/// more after.
fn key_of(goal: &Goal) -> u64 {
    u64::from(goal.uses.max(1)) * 1000
}

impl Remembered {
    /// Whether it holds no memory.
    pub(super) fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    /// How many memories it holds.
    pub(super) fn len(&self) -> usize {
        self.store.len()
    }

    /// Its memories, in no order (a test reads them as a whole).
    #[cfg(test)]
    pub(super) fn iter(&self) -> impl Iterator<Item = (&Goal, u32)> + '_ {
        self.store.values().map(|m| (&m.goal, m.last))
    }

    /// The memories filed under `cue`, by key.
    pub(super) fn under(&self, cue: Cue) -> impl Iterator<Item = (u64, u32, &Memo)> + '_ {
        self.buckets
            .get(&cue)
            .into_iter()
            .flat_map(|b| b.entries.iter())
            .filter_map(|&(k, id)| self.store.get(&id).map(|m| (k, id, m)))
    }

    /// The memory `id`.
    pub(super) fn get(&self, id: u32) -> Option<&Memo> {
        self.store.get(&id)
    }

    /// The most a goal of `cue`'s list brings beside a need's relief: a
    /// gain, and a project's journée.
    pub(super) fn caps(&self, cue: Cue) -> (i64, i64) {
        self.buckets
            .get(&cue)
            .map_or((0, 0), |b| (b.gain, b.per_day))
    }

    /// The area lists whose squares lie in `xs` by `ys` (inclusive).
    pub(super) fn areas(
        &self,
        xs: (i32, i32),
        ys: (i32, i32),
    ) -> impl Iterator<Item = PlaceKey> + '_ {
        self.buckets
            .range(Cue::Area((xs.0, i32::MIN))..=Cue::Area((xs.1, i32::MAX)))
            .filter_map(move |(c, b)| match c {
                Cue::Area(k) if k.1 >= ys.0 && k.1 <= ys.1 && !b.entries.is_empty() => Some(*k),
                _ => None,
            })
    }

    /// The cues `goal` is filed under, its place's square on `side`.
    fn cues_of(goal: &Goal, side: i32) -> Vec<Cue> {
        let mut out = Vec::with_capacity(4);
        if let Some(n) = goal.need() {
            out.push(Cue::Need(u8::try_from(n).unwrap_or(u8::MAX)));
        }
        out.push(Cue::Area(super::place_of(goal.piece.key.at, side)));
        out.push(Cue::Kind(goal.piece.key.kind));
        if let First::Join(who) | First::Give(who, _) = goal.first {
            out.push(Cue::Person(who));
        }
        out
    }

    /// The memory of the same goal ([`Goal::same`]): looked up under its
    /// kind.
    pub(super) fn find(&self, goal: &Goal) -> Option<u32> {
        self.under(Cue::Kind(goal.piece.key.kind))
            .find(|(_, _, m)| m.goal.same(goal))
            .map(|(_, id, _)| id)
    }

    /// Files `id` under its cues at `key`.
    fn file(&mut self, id: u32, key: u64) {
        let side = self.side.max(1);
        let Some(m) = self.store.get(&id) else {
            return;
        };
        let goal = m.goal;
        for cue in Self::cues_of(&goal, side) {
            let b = self.buckets.entry(cue).or_default();
            b.file(key, id);
            match goal.project {
                Some(p) => b.per_day = b.per_day.max(p.per_day),
                None => b.gain = b.gain.max(goal.piece.gain()),
            }
        }
    }

    /// Takes `id` out of its lists.
    fn unfile(&mut self, id: u32) {
        let side = self.side.max(1);
        let Some(m) = self.store.get(&id) else {
            return;
        };
        for cue in Self::cues_of(&m.goal, side) {
            if let Some(b) = self.buckets.get_mut(&cue) {
                b.unfile(id);
                if b.entries.is_empty() {
                    self.buckets.remove(&cue);
                }
            }
        }
    }

    /// Keeps `goal` used last on `last`: the same goal's memory takes its
    /// uses and its journée, filed again; else a new memory. `fresh`: read
    /// at the next thought that weighs, whatever its cues.
    pub(super) fn keep(&mut self, goal: Goal, last: u32, side: i32, fresh: bool) {
        if self.side == 0 {
            self.side = side;
        }
        let id = if let Some(id) = self.find(&goal) {
            self.unfile(id);
            if let Some(m) = self.store.get_mut(&id) {
                m.goal.uses = m.goal.uses.max(goal.uses);
                m.last = m.last.max(last);
            }
            id
        } else {
            let id = self.next;
            self.next = self.next.wrapping_add(1);
            self.store.insert(id, Memo { goal, last });
            id
        };
        let key = self.store.get(&id).map_or(0, |m| key_of(&m.goal));
        self.file(id, key);
        if fresh && !self.fresh.contains(&id) {
            self.fresh.push(id);
        }
    }

    /// Forgets `id`.
    pub(super) fn forget(&mut self, id: u32) -> Option<Memo> {
        self.unfile(id);
        self.fresh.retain(|&f| f != id);
        self.store.remove(&id)
    }

    /// Forgets the memory of the same goal as `goal`, if it holds one.
    pub(super) fn forget_same(&mut self, goal: &Goal) -> bool {
        self.find(goal).and_then(|id| self.forget(id)).is_some()
    }

    /// The key of `id` corrected to `key`, what its read found it worth
    /// (a key read and found too high, set right in the call that read it).
    pub(super) fn correct(&mut self, id: u32, key: u64) {
        self.unfile(id);
        self.file(id, key);
    }

    /// The memories never weighed yet, taken.
    pub(super) fn take_fresh(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.fresh)
    }

    /// The memories of `kind`.
    pub(super) fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &Goal> + '_ {
        self.under(Cue::Kind(kind)).map(|(_, _, m)| &m.goal)
    }

    /// Forgets those of `kind` that `drop` says.
    pub(super) fn forget_kind(&mut self, kind: Kind, drop: impl Fn(&Goal) -> bool) {
        let ids: Vec<u32> = self
            .under(Cue::Kind(kind))
            .filter(|(_, _, m)| drop(&m.goal))
            .map(|(_, id, _)| id)
            .collect();
        for id in ids {
            self.forget(id);
        }
    }

    /// Changes those of `kind` by `change`, each filed again (its place
    /// may move).
    pub(super) fn change_kind(&mut self, kind: Kind, mut change: impl FnMut(&mut Goal)) {
        let ids: Vec<(u64, u32)> = self
            .under(Cue::Kind(kind))
            .map(|(k, id, _)| (k, id))
            .collect();
        for (key, id) in ids {
            self.unfile(id);
            if let Some(m) = self.store.get_mut(&id) {
                change(&mut m.goal);
            }
            self.file(id, key);
        }
    }
}

/// What a mind's cues were at its last thought that weighed (only what
/// changes calls): its needs felt, where it stood and how far it saw, the
/// persons it saw; and the disappointments lived since, by need.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CuesThen {
    pub(super) felt: [bool; 2],
    pub(super) seen_from: Option<(crate::map::Pos, i32)>,
    pub(super) disappointed: [bool; 2],
}

/// The answers a mind holds to « where to live » (this lot, the places):
/// each place or grove it lived in, filed at the key that bounds what the
/// recall's law reads of it — its days lived there, faded, times the most
/// it graded there — the strongest first; filed when it is lived or told
/// of, set right when read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Homes {
    /// (key, days lived, place, grove), by key.
    pub(super) list: Vec<(u128, u64, PlaceKey, bool)>,
    /// Written since the last nightfall: filed then, and each a cue.
    pub(super) written: Vec<(PlaceKey, bool)>,
    /// Its home's grade in its season when it last judged it.
    pub(super) judged: Option<(PlaceKey, u8, i64)>,
}

impl Homes {
    /// Files `(place, grove)` at `key`, lived `lived`.
    pub(super) fn file(&mut self, (place, grove): (PlaceKey, bool), key: u128, lived: u64) {
        self.unfile((place, grove));
        let at = self.list.partition_point(|&(k, _, p, g)| {
            (k, std::cmp::Reverse((p, g))) > (key, std::cmp::Reverse((place, grove)))
        });
        self.list.insert(at, (key, lived, place, grove));
    }

    /// Takes `(place, grove)` out of the list.
    pub(super) fn unfile(&mut self, at: (PlaceKey, bool)) {
        self.list.retain(|&(_, _, p, g)| (p, g) != at);
    }

    /// `(place, grove)` written now: filed at the next nightfall.
    pub(super) fn wrote(&mut self, at: (PlaceKey, bool)) {
        if !self.written.contains(&at) {
            self.written.push(at);
        }
    }
}
