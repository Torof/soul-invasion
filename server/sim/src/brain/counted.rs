//! The well, lot 1: what was not counted, counted (9 December 2026; audit
//! B of the well's refound, row 1). A measure, read by no rule, off unless
//! the vivarium turns it on ([`count`]): the brains' layer by chunk part by
//! part in bytes, the bearers' lists counted as the brains' own only where
//! they are their sole holder, the chunks the minds read each season, the
//! map's bytes, and how often a mind judges a place again on the same
//! inputs at the gathering choice (`place_to_gather`,
//! `read_place`).
//!
//! What the minds read and judged is noted on the thread that thinks
//! (the vivarium thinks on one): a note changes no mind, no memo and no
//! order. Each note's work runs in its own function, never inlined, so a profile
//! tells the measure's cost apart from the judgement's.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use super::{Brains, PlaceKey, Trip};
use crate::map::ChunkPos;
use crate::table::ByChunk;

thread_local! {
    /// Whether the minds' reads and judgements are noted.
    static ON: Cell<bool> = const { Cell::new(false) };
    /// What was noted.
    static TALLY: RefCell<Tally> = RefCell::new(Tally::default());
}

/// What was noted on this thread.
#[derive(Default)]
struct Tally {
    /// The season being counted, from 1.
    season: u32,
    /// The last season each chunk's trees and plants were read in.
    bearers: ByChunk<u32>,
    /// The last season each chunk's places to drink were read in.
    shores: ByChunk<u32>,
    /// By kind of judgement ([`Judgement`]).
    judged: [Same; JUDGEMENTS],
}

/// Judgements of one kind: how many, how many of a place the mind had
/// judged before, and of those how many on the same inputs as its last.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Same {
    judged: u64,
    again: u64,
    unchanged: u64,
}

/// What a mind judges of a place, each with the inputs it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Judgement {
    /// Ranked at the gathering choice ([`super::place_to_gather`]), by
    /// what the place is worth to it wherever it stands: what it saw
    /// bearing there, what it believes the kind bears now, the room in
    /// its arms.
    Gather,
    /// The same, with where it stands and how it weighs a trip now (its
    /// pace, its home, the light left, its belief of the dark).
    GatherHere,
    /// Weighed whole after its rank: with its walks there and home by its
    /// map, its way barred or not, and its worth then.
    Whole,
    /// Read standing at it ([`super::read_place`]): each plant's hour as
    /// believed, spent or not, left alone, a mate at it, the grams left on
    /// it, and what bars it from where it stands.
    Read,
    /// The same, what bars it from where it stands aside.
    ReadPlace,
}

/// The kinds of [`Judgement`].
const JUDGEMENTS: usize = 5;

/// The names of the kinds of [`Judgement`], in order.
const NAMES: [&str; JUDGEMENTS] = ["gather", "gather_here", "whole", "read", "read_place"];

/// A mind's last inputs to each judgement of each place it judged
/// ([`Judgement`]), as prints: a measure, equal whatever it holds, cloned
/// with the mind.
#[derive(Debug, Clone, Default)]
pub(super) struct Prints(RefCell<BTreeMap<PlaceKey, [u64; JUDGEMENTS]>>);

impl PartialEq for Prints {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Prints {}

/// Notes the minds' reads and judgements on this thread from now on
/// (`on`), all noted before forgotten; or no more.
pub fn count(on: bool) {
    ON.set(on);
    TALLY.with_borrow_mut(|t| {
        *t = Tally {
            season: 1,
            ..Tally::default()
        };
    });
}

/// Whether the minds' reads and judgements are noted.
#[inline]
pub(super) fn on() -> bool {
    ON.get()
}

/// The season counted from now on, from 1.
pub fn season(season: u32) {
    TALLY.with_borrow_mut(|t| t.season = season);
}

/// What the minds read of a chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Layer {
    /// Its trees and plants bearing food ([`super::Placed`]).
    Bearers,
    /// Its places to drink at ([`super::Shore`]).
    Shores,
}

/// A mind read `chunk`'s `layer` now.
#[inline]
pub(super) fn read(layer: Layer, chunk: ChunkPos) {
    if on() {
        note_read(layer, chunk);
    }
}

/// [`read`], noted.
#[inline(never)]
fn note_read(layer: Layer, chunk: ChunkPos) {
    TALLY.with_borrow_mut(|t| {
        let season = t.season;
        match layer {
            Layer::Bearers => t.bearers.insert(chunk, season),
            Layer::Shores => t.shores.insert(chunk, season),
        };
    });
}

/// A print of inputs: equal inputs, an equal print.
pub(super) struct Print(DefaultHasher);

impl Print {
    pub(super) fn new() -> Self {
        Self(DefaultHasher::new())
    }

    /// `input` read.
    #[inline(never)]
    pub(super) fn add(&mut self, input: impl Hash) {
        input.hash(&mut self.0);
    }

    /// The print; never 0, the mark of no judgement before.
    fn done(&self) -> u64 {
        self.0.finish() | 1
    }
}

/// How a mind weighs a trip, as a print's input.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "a measure, read field by field"
)]
fn trip_input(t: &Trip) -> impl Hash {
    (
        (t.tile_umin, t.home, t.walk_j_per_tile, t.gather_j_per_hour),
        (t.light_umin, t.dark_kj, t.return_permille),
        (t.night_pace_permille, t.out_kj),
    )
}

/// A mind judged `key` at the gathering choice: by `own`, what it is
/// worth to it wherever it stands, then by `here` and `trip`, where it
/// stands and how it weighs a trip now ([`Judgement::Gather`],
/// [`Judgement::GatherHere`]).
#[inline(never)]
pub(super) fn gather(
    prints: &Prints,
    key: PlaceKey,
    own: impl Hash,
    (here, trip): (impl Hash, &Trip),
) {
    let mut print = Print::new();
    print.add(own);
    let own = print.done();
    print.add(here);
    print.add(trip_input(trip));
    judged(prints, key, Judgement::Gather, own);
    judged(prints, key, Judgement::GatherHere, print.done());
}

/// A mind weighed `key` whole after its rank, by `whole`: its walks, its
/// way barred or not, its worth ([`Judgement::Whole`]), with what it was
/// ranked by just before ([`gather`]).
#[inline(never)]
pub(super) fn whole(prints: &Prints, key: PlaceKey, whole: impl Hash) {
    let ranked = prints
        .0
        .borrow()
        .get(&key)
        .map_or(0, |p| p[Judgement::GatherHere as usize]);
    let mut print = Print::new();
    print.add(ranked);
    print.add(whole);
    judged(prints, key, Judgement::Whole, print.done());
}

/// A mind read `key` standing at it: `all` its inputs, `place` those
/// but what bars it from where it stands ([`Judgement::Read`],
/// [`Judgement::ReadPlace`]).
#[inline(never)]
pub(super) fn read_place(prints: &Prints, key: PlaceKey, (all, place): (&Print, &Print)) {
    judged(prints, key, Judgement::Read, all.done());
    judged(prints, key, Judgement::ReadPlace, place.done());
}

/// A mind judged `key` (`what`) on inputs printed `print`: counted, set
/// against its last judgement of it.
fn judged(prints: &Prints, key: PlaceKey, what: Judgement, print: u64) {
    let mut last = prints.0.borrow_mut();
    let slot = &mut last.entry(key).or_insert([0; JUDGEMENTS])[what as usize];
    let before = std::mem::replace(slot, print);
    TALLY.with_borrow_mut(|t| {
        let same = &mut t.judged[what as usize];
        same.judged += 1;
        if before != 0 {
            same.again += 1;
            same.unchanged += u64::from(before == print);
        }
    });
}

/// A plant [`super::read_place`] read, its inputs noted as they are read
/// and put into the place's prints when it is left, whatever way.
pub(super) struct PlantRead<'a> {
    prints: Option<&'a mut (Print, Print)>,
    /// The plant's place among its chunk's.
    pub i: usize,
    /// Its hour as believed: the crop, its year, its energy.
    pub bears: Option<(usize, u64, u64)>,
    /// Spent there for the crop's year.
    pub spent: bool,
    /// Left alone, and a mate of its group at it.
    pub alone_taken: (bool, bool),
    /// The grams left on it: whether read, and then what.
    pub ripe: (bool, Option<u32>),
    /// What bars it from where it stands, once asked.
    pub barred: Option<bool>,
}

impl<'a> PlantRead<'a> {
    /// The plant `i`, its inputs to be noted in `prints` (`None`: not
    /// counted).
    pub(super) fn new(prints: Option<&'a mut (Print, Print)>, i: usize) -> Self {
        Self {
            prints,
            i,
            bears: None,
            spent: false,
            alone_taken: (false, false),
            ripe: (false, None),
            barred: None,
        }
    }
}

impl PlantRead<'_> {
    /// Whether its inputs are noted.
    pub(super) fn counting(&self) -> bool {
        self.prints.is_some()
    }
}

impl Drop for PlantRead<'_> {
    fn drop(&mut self) {
        if let Some((all, place)) = self.prints.as_deref_mut() {
            let read = (self.i, self.bears, self.spent, self.alone_taken, self.ripe);
            place.add(read);
            all.add((read, self.barred));
        }
    }
}

/// A count of bytes as a `u64`.
fn n(bytes: usize) -> u64 {
    u64::try_from(bytes).unwrap_or(u64::MAX)
}

impl Brains {
    /// What the well's lot 1 counts now, by name (a measure): the layer
    /// by chunk in bytes part by part, the chunks the minds read in the
    /// season counted, the maps' bytes summed over the minds, and the
    /// judgements of places since counting began ([`count`]).
    #[must_use]
    pub fn well_count(&self) -> BTreeMap<String, u64> {
        let mut out = BTreeMap::new();
        let mut add = |name: &str, v: u64| {
            *out.entry(name.to_owned()).or_insert(0) += v;
        };
        let (season, judged) = TALLY.with_borrow(|t| (t.season, t.judged));
        self.count_held(season, &mut add);
        self.count_other_layers(&mut add);
        // The chunks read this season.
        let read_in = |layer: Layer| -> Vec<ChunkPos> {
            TALLY.with_borrow(|t| {
                let by = match layer {
                    Layer::Bearers => &t.bearers,
                    Layer::Shores => &t.shores,
                };
                by.iter()
                    .filter(|(_, s)| **s == season)
                    .map(|(c, _)| *c)
                    .collect()
            })
        };
        let (read_bearers, read_shores) = (read_in(Layer::Bearers), read_in(Layer::Shores));
        add("season", u64::from(season));
        add("reads/season/bearers", n(read_bearers.len()));
        add("reads/season/shores", n(read_shores.len()));
        let mut both: Vec<ChunkPos> = read_bearers.into_iter().chain(read_shores).collect();
        both.sort_unstable();
        both.dedup();
        add("reads/season/either", n(both.len()));
        // The maps, summed over the minds.
        add("minds", n(self.minds.len()));
        for mind in self.minds.values() {
            let b = mind.carte.bytes();
            add("bytes/map/landmarks", b.landmarks);
            add("bytes/map/landmarks/bank_eyes", b.bank);
            add("map/obstacles", b.obstacles);
            add("bytes/map/routes", b.routes);
            add("bytes/map/thread", b.thread);
            add("bytes/map/memos", b.memos);
        }
        // The judgements of places.
        for (name, same) in NAMES.iter().zip(judged) {
            add(&format!("judged/{name}"), same.judged);
            add(&format!("judged/{name}/again"), same.again);
            add(&format!("judged/{name}/same"), same.unchanged);
        }
        out
    }

    /// The trees and plants of each chunk held, part by part, into `add`:
    /// the bearers' lists apart where the brains hold them alone, and
    /// when each chunk was last read against `season`.
    fn count_held(&self, season: u32, add: &mut impl FnMut(&str, u64)) {
        let chunks = &self.bearers.chunks;
        add("chunks/held", n(chunks.len()));
        for (chunk, h) in chunks.iter() {
            // Held narrow (the plants kept narrow, 9 December 2026): the
            // list, its trees, its plants' keys and kinds, its kinds' names.
            let arc_bytes =
                2 * size_of::<usize>() + size_of_val(&*h.bearers) + h.bearers.heap_bytes();
            if Arc::strong_count(&h.bearers) == 1 {
                add("chunks/held/bearers_sole", 1);
                add("bytes/held/bearers_sole", n(arc_bytes));
            } else {
                add("bytes/held/bearers_shared", n(arc_bytes));
            }
            add("bytes/held/kinds", n(h.kinds.bytes()));
            add("bytes/held/of_kind", n(h.of_kind.bytes()));
            add("held/bearers", n(h.bearers.len()));
            // The year's crops: their entries, and a plant's grams and
            // what was picked off it in each (the tallies kept narrow, 9
            // December 2026: part by part).
            let entries = h.yearly.capacity() * size_of::<super::Yearly>();
            let grams: usize = h.yearly.iter().map(|y| size_of_val(&*y.grams)).sum();
            let taken: usize = h.yearly.iter().map(|y| size_of_val(&*y.taken)).sum();
            add("bytes/held/yearly", n(entries + grams + taken));
            add("bytes/held/yearly/entries", n(entries));
            add("bytes/held/yearly/grams", n(grams));
            add("bytes/held/yearly/taken", n(taken));
            add("held/yearly", n(h.yearly.len()));
            add(
                "held/yearly/plants",
                n(h.yearly.iter().map(|y| y.grams.len()).sum()),
            );
            let t = &h.tallies;
            let parts = [
                ("states", size_of_val(&*t.states), t.states.len()),
                ("groups", size_of_val(&*t.groups), t.groups.len()),
                ("plants", t.plants.bytes(), t.plants.len()),
                ("left", size_of_val(&*t.left), t.left.len()),
            ];
            add(
                "bytes/held/tallies",
                n(parts.iter().map(|(_, bytes, _)| bytes).sum()),
            );
            for (part, bytes, len) in parts {
                add(&format!("bytes/held/tallies/{part}"), n(bytes));
                add(&format!("held/tallies/{part}"), n(len));
            }
            let read = TALLY.with_borrow(|t| t.bearers.get(chunk).copied().unwrap_or(0));
            if read == season {
                add("chunks/held/read_this_season", 1);
            } else if read + 1 == season {
                add("chunks/held/read_last_season", 1);
            } else {
                add("chunks/held/unread_two_seasons", 1);
            }
        }
        // The most bearers a chunk holds: its indices take a byte each up to 256, two up to 65,536,
        // four beyond ([`super::Narrow`]).
        add(
            "held/bearers/most",
            n(chunks
                .iter()
                .map(|(_, h)| h.bearers.len())
                .max()
                .unwrap_or(0)),
        );
        add("bytes/held/lru", n(chunks.heap_bytes()));
        // The bound (the well's lot 2, 9 December 2026): the chunks ever
        // placed, a bit each, and those let go and placed again.
        add("bytes/held/placed_set", n(self.bearers.ever.bytes()));
        add("chunks/let_go", self.bearers.let_go);
        add("chunks/placed_again", self.bearers.again);
        add(
            "bytes/held/lru/held_inline",
            n(chunks.len() * size_of::<super::Held>()),
        );
        // The places summarised for the eyes (the world by level of detail,
        // lot 4, 9 December 2026): the cache's room, its summaries inline,
        // and their kinds and groups.
        let summaries = &self.bearers.summaries;
        add("chunks/summaries", n(summaries.len()));
        add("chunks/summaries_made", self.bearers.made);
        add("bytes/summaries/lru", n(summaries.heap_bytes()));
        add(
            "bytes/summaries/parts",
            n(summaries
                .iter()
                .map(|(_, s)| {
                    size_of_val(&*s.kinds) + size_of_val(&*s.groups) + size_of_val(&*s.best)
                })
                .sum()),
        );
    }

    /// The places to drink at and the food lying, into `add`.
    fn count_other_layers(&self, add: &mut impl FnMut(&str, u64)) {
        add("chunks/shores", n(self.shores.len()));
        add(
            "bytes/shores/lists",
            n(self
                .shores
                .iter()
                .map(|(_, s)| s.shores.capacity() * size_of::<super::Shore>())
                .sum()),
        );
        add("bytes/shores/lru", n(self.shores.heap_bytes()));
        add("chunks/laid_food", n(self.laid_food.len()));
        add("bytes/laid_food/table", n(self.laid_food.table_bytes()));
        add(
            "bytes/laid_food/food",
            n(self
                .laid_food
                .values_unordered()
                .map(|l| l.food.capacity() * size_of::<super::Lying>())
                .sum()),
        );
    }
}
