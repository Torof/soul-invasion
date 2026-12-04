//! The well (D55): one memory for everybody, records written once.
//!
//! Every thing known is a **record** written once in the world's store,
//! numbered, dated, signed by the first who saw it, never changed. A body
//! carries **accesses**, numbers with who told it and when, never copies:
//! "person 14 says: I know memory 227", and whoever heard it holds 227
//! too. A record is freed when its last access is dropped; forgetting is
//! dropping an access. The store is indexed by what a record says, so
//! that two looks at the same thing the same day find the same number,
//! and a body only ever reads its own accesses: nothing scans the store.
//!
//! The listener's **credit** in what it heard is a perception, judged
//! once the night it heard it: a function of the seed, the listener, the
//! teller and the days, never a datum (only an exception, a liar or a
//! misreading, would be stored; lot 4 has none).

use std::collections::BTreeMap;

use crate::BodyId;
use crate::brain::{Deed, Lately, Way, Ways};
use crate::r#gen::scatter::{self, purpose};
use crate::map::{ChunkPos, Pos};

/// A record's number in the store.
pub type RecordId = u32;

/// Where a place is: its square's coordinates (`brain::PlaceKey`).
pub type PlaceKey = (i32, i32);

/// A kind's state at a place, as told: 0 bare, 1 some, 2 full
/// (`content/needs.ron`, `fire.place_buckets`).
pub type Bucket = u8;

/// How a present body fared on the day the fire closes, as it tells it:
/// what the relative judge (D50, amended) listens to.
#[allow(
    clippy::struct_excessive_bools,
    reason = "four marks of one day told, each read by its name"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Fared {
    /// Gathered over the day, in per cent of its own need (a child
    /// gathers less, D47).
    pub kj_percent: u32,
    /// Thin at nightfall.
    pub thin: bool,
    /// Thirsty at nightfall.
    pub thirsty: bool,
    /// Cold the night before.
    pub cold: bool,
    /// Hungry at nightfall (O36, 4 December 2026: what it felt is told).
    pub hungry: bool,
    /// It changed its ways these days: a trial under way, a way copied or
    /// kept within `trial_days`. The judge leaves those out.
    pub changed: bool,
}

/// A circumstance a body perceived when an ailment marked it (D59): a
/// thing of its own senses and memory, never a hidden number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Clue {
    /// The place of its camp.
    Camp(PlaceKey),
    /// Its nights slept at its camp in a row: 0 new, 1 settled, 2 old.
    CampAge(u8),
    /// The season, 0 (spring) to 3 (winter).
    Season(u8),
    /// How many lay at its fire last night: 0 a few, 1 some, 2 many.
    Crowd(u8),
    /// The night before froze it.
    ColdNight,
    /// Someone sick lay at its fire lately.
    SickAtFire,
    /// What it ate most the day before: a material's index.
    Ate(u16),
    /// The place where it last drank.
    Drank(PlaceKey),
    /// The light it set off home in, as it saw the sky (lost in the
    /// dark, 1 December 2026): 0 the sun high, 1 the sun low, 2 the
    /// twilight, 3 the dark.
    SetOffLight(u8),
    /// Its walk home when it set off, in walking time: 0 near, 1 far.
    Walk(u8),
    /// Its way home ran mostly under trees.
    Woods,
    /// The moon lit the sky.
    Moon,
    /// It saw nobody else around it.
    Alone,
    /// It carried a load: half what its arms and containers hold, or more.
    Loaded,
    /// What it held when it was burnt (2 December 2026, the fire lived):
    /// the kind of thing, as the hands name it, a form of fire included.
    Held(u16),
    /// Something burnt under its feet when it was burnt.
    Underfoot,
    /// It was asleep when it was burnt.
    Asleep,
    /// It lay near someone who coughed in the night (D68, amended 3
    /// December 2026): heard, not known as an illness.
    NearCough,
    /// It drank water kept in a hollow (D68, amended 3 December 2026), by
    /// what it knew of it from its own gestures: 0 a hollow it had not
    /// filled itself (its water's age unknown), 1 one it filled the same
    /// journée or the one before, 2 one it filled before that.
    DrankKept(u8),
}

impl Clue {
    /// Its name in the content's `learning.clues` (`content::CLUES`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Clue::Camp(_) => "camp",
            Clue::CampAge(_) => "camp_age",
            Clue::Season(_) => "season",
            Clue::Crowd(_) => "crowd",
            Clue::ColdNight => "cold_night",
            Clue::SickAtFire => "sick_at_fire",
            Clue::Ate(_) => "ate",
            Clue::Drank(_) => "drank",
            Clue::SetOffLight(_) => "set_off_light",
            Clue::Walk(_) => "walk",
            Clue::Woods => "woods",
            Clue::Moon => "moon",
            Clue::Alone => "alone",
            Clue::Loaded => "loaded",
            Clue::Held(_) => "held",
            Clue::Underfoot => "underfoot",
            Clue::Asleep => "asleep",
            Clue::NearCough => "near_cough",
            Clue::DrankKept(_) => "drank_kept",
        }
    }

    /// The circumstance named `name` (`content::CLUES`) with `value`, as a
    /// starting memory writes it in the content: only the circumstances
    /// that name no place nor material of a world (the light, the walk,
    /// the season, a flag given as "yes"). `None` otherwise.
    #[must_use]
    pub fn parse(name: &str, value: &str) -> Option<Clue> {
        let class = |names: &[&str]| {
            names
                .iter()
                .position(|n| *n == value)
                .and_then(|i| u8::try_from(i).ok())
        };
        let flag = |clue: Clue| (value == "yes").then_some(clue);
        match name {
            "set_off_light" => class(&LIGHTS).map(Clue::SetOffLight),
            "walk" => class(&["near", "far"]).map(Clue::Walk),
            "season" => class(&["spring", "summer", "autumn", "winter"]).map(Clue::Season),
            "camp_age" => class(&["new", "settled", "old"]).map(Clue::CampAge),
            "crowd" => class(&["few", "some", "many"]).map(Clue::Crowd),
            "cold_night" => flag(Clue::ColdNight),
            "sick_at_fire" => flag(Clue::SickAtFire),
            "woods" => flag(Clue::Woods),
            "moon" => flag(Clue::Moon),
            "alone" => flag(Clue::Alone),
            "loaded" => flag(Clue::Loaded),
            "underfoot" => flag(Clue::Underfoot),
            "asleep" => flag(Clue::Asleep),
            "near_cough" => flag(Clue::NearCough),
            "drank_kept" => class(&KEPT).map(Clue::DrankKept),
            _ => None,
        }
    }
}

/// The kept water a body drank, by [`Clue::DrankKept`]'s number.
pub const KEPT: [&str; 3] = ["unknown", "fresh", "old"];

/// The lights a body sets off in, by [`Clue::SetOffLight`]'s number.
pub const LIGHTS: [&str; 4] = ["high_sun", "low_sun", "twilight", "dark"];

/// The sign a belief is held by (D59, amended 27 November 2026; the
/// project lead: a belief is held through fear or reward).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sign {
    /// Something bad happens here or then: it pushes away.
    Fear,
    /// Something good happens here or then: it pulls toward (no source
    /// yet).
    Reward,
}

/// A suspect of a belief (D59): a circumstance, and the kind of cause the
/// content gives it (an index of `content::CLUE_KINDS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Suspect {
    /// The circumstance.
    pub clue: Clue,
    /// Its kind.
    pub kind: u8,
}

/// A record of the well: written once, dated, signed by its first witness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    /// A place looked at: what kinds stood there and in what state.
    Place {
        /// The place.
        place: PlaceKey,
        /// The day of the look.
        day: u32,
        /// Who first saw it so.
        witness: BodyId,
        /// Each kind seen there and its state, the kinds rising.
        states: Vec<(u16, Bucket)>,
    },
    /// A place seen, not reached (D53, amended 24 November 2026): its
    /// witness's walk there was barred on that day.
    Barred {
        /// The place.
        place: PlaceKey,
        /// The day the walk was barred.
        day: u32,
        /// Whose walk.
        witness: BodyId,
    },
    /// A passage (D53, amended 26 November 2026): the point or two of its
    /// witness's way through which it reached a place that a straight walk
    /// from its camp could not, water or rock in the way: a ford, the end
    /// of a lake. Told with the place it opens.
    Passage {
        /// The place it opens.
        place: PlaceKey,
        /// The day it was found.
        day: u32,
        /// Who walked it.
        witness: BodyId,
        /// The elbows, the nearest its camp first: one, or two at most.
        via: Vec<Pos>,
    },
    /// A place to drink found.
    Water {
        /// Its chunk.
        chunk: ChunkPos,
        /// The day it was found.
        day: u32,
        /// Who found it.
        witness: BodyId,
        /// Where to stand.
        stand: Pos,
        /// The water.
        water: Pos,
    },
    /// A way judged: kept or given up, and how its body lived before and
    /// during.
    Trial {
        /// Whose way.
        body: BodyId,
        /// The day it was judged.
        day: u32,
        /// The way moved.
        way: Way,
        /// Its ways as tried.
        after: Ways,
        /// The direction of the step: wider or narrower, more store or
        /// less, out or home; a home moved is always up.
        up: bool,
        /// Kept.
        kept: bool,
        /// Its will when judged (D50): the prestige a listener weighs.
        will: u8,
        /// How it lived the days before.
        before: Lately,
        /// How it lived during the trial.
        during: Lately,
        /// The problem the trial was begun from (D50, amended 26 November
        /// 2026): "problem X, deed Y, it worked"; `None` for every other.
        problem: Option<u8>,
    },
    /// A deed of the hands that made a new kind of thing for its doer,
    /// told the evening it was done, before any judgment (D57, the project
    /// lead, 25 November 2026: a novelty is told): made `made` from
    /// `deed.on` with `deed.with`.
    Deed {
        /// Who did it.
        body: BodyId,
        /// The day it was told.
        day: u32,
        /// The deed.
        deed: Deed,
        /// The kind of thing it made: a material's index (for a take, the
        /// thing taken).
        made: u16,
        /// Its will when told: the prestige a listener weighs.
        will: u8,
    },
    /// A night at a camp's fire: who was there, what was told by whom,
    /// how each fared that day.
    Night {
        /// The camp.
        camp: Pos,
        /// The day that closed.
        day: u32,
        /// What was told, with its teller, in the order told.
        told: Vec<(RecordId, BodyId)>,
        /// Who was there, rising.
        present: Vec<BodyId>,
        /// How each present fared that day.
        fared: Vec<(BodyId, Fared)>,
    },
    /// An episode (D59): an ailment that marked its witness, lived or
    /// seen in a kin, and what it perceived then.
    Episode {
        /// Who lived it: the sick, or a kin who saw it sick at its fire
        /// (D59, amended 1 December 2026: each its own).
        body: BodyId,
        /// The day it fell ill, or saw the sick.
        day: u32,
        /// The problem it is lived as: its index in `problems.kinds`.
        kind: u8,
        /// What its body perceived, at most one of each clue.
        clues: Vec<Clue>,
    },
    /// A belief (D59): what was there each time its witness laid its
    /// episodes side by side, true or false.
    Belief {
        /// Who came to it.
        body: BodyId,
        /// The day.
        day: u32,
        /// The problem: its index in `problems.kinds`.
        kind: u8,
        /// Held through fear or reward.
        sign: Sign,
        /// What it accuses, one or a few.
        suspects: Vec<Suspect>,
    },
    /// Who is believed to know (D56, PR 1 ter): "32 knows where berries
    /// are", dated by the day the belief was last renewed. Each body
    /// holding it has its own credit in it; nobody holds it as a title.
    Reputed {
        /// The one believed to know.
        who: BodyId,
        /// The activity, an index in `content::ACTIVITIES`.
        activity: u8,
        /// The day it was last renewed.
        day: u32,
    },
}

impl Record {
    /// The day it is dated.
    #[must_use]
    pub fn day(&self) -> u32 {
        match self {
            Record::Place { day, .. }
            | Record::Barred { day, .. }
            | Record::Passage { day, .. }
            | Record::Water { day, .. }
            | Record::Trial { day, .. }
            | Record::Deed { day, .. }
            | Record::Night { day, .. }
            | Record::Episode { day, .. }
            | Record::Belief { day, .. }
            | Record::Reputed { day, .. } => *day,
        }
    }

    /// Who first wrote it.
    #[must_use]
    pub fn witness(&self) -> Option<BodyId> {
        match self {
            Record::Place { witness, .. }
            | Record::Barred { witness, .. }
            | Record::Passage { witness, .. }
            | Record::Water { witness, .. } => Some(*witness),
            Record::Trial { body, .. }
            | Record::Deed { body, .. }
            | Record::Episode { body, .. }
            | Record::Belief { body, .. } => Some(*body),
            Record::Night { .. } | Record::Reputed { .. } => None,
        }
    }

    /// What makes it the same record as another: a place, a day and its
    /// states, whoever looked; a water, a day and where; a body's way on a
    /// day; a camp's night; who is reputed at what, renewed on a day.
    fn key(&self) -> Key {
        match self {
            Record::Place {
                place, day, states, ..
            } => Key::Place(*place, *day, states.clone()),
            Record::Barred {
                place,
                day,
                witness,
            } => Key::Barred(*place, *day, *witness),
            Record::Passage {
                place,
                day,
                witness,
                ..
            } => Key::Passage(*place, *day, *witness),
            Record::Water {
                chunk, day, stand, ..
            } => Key::Water(*chunk, *day, *stand),
            Record::Trial { body, day, way, .. } => Key::Trial(*body, *day, *way),
            Record::Deed {
                body, day, deed, ..
            } => Key::Deed(*body, *day, *deed),
            Record::Night { camp, day, .. } => Key::Night(*camp, *day),
            Record::Episode {
                body, day, kind, ..
            } => Key::Episode(*body, *day, *kind),
            Record::Belief {
                body,
                day,
                kind,
                sign,
                suspects,
            } => Key::Belief(*body, *day, *kind, *sign, suspects.clone()),
            Record::Reputed { who, activity, day } => Key::Reputed(*who, *activity, *day),
        }
    }
}

/// The index's key: what a record says ([`Record::key`]).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Place(PlaceKey, u32, Vec<(u16, Bucket)>),
    Barred(PlaceKey, u32, BodyId),
    Passage(PlaceKey, u32, BodyId),
    Water(ChunkPos, u32, Pos),
    Trial(BodyId, u32, Way),
    Deed(BodyId, u32, Deed),
    Night(Pos, u32),
    Reputed(BodyId, u8, u32),
    Episode(BodyId, u32, u8),
    Belief(BodyId, u32, u8, Sign, Vec<Suspect>),
}

/// An access a body holds to a record: the number, who it has it from
/// (itself when it saw, the teller when it heard) and the day it got it.
/// Twelve bytes; its credit is a function ([`credit`]), not a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Access {
    /// The record.
    pub record: RecordId,
    /// Who it has it from.
    pub by: BodyId,
    /// The day it got it.
    pub day: u32,
}

impl Access {
    /// Seen by the body itself, not heard.
    #[must_use]
    pub fn is_own(self, body: BodyId) -> bool {
        self.by == body
    }
}

/// A record held, with how many accesses name it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Slot {
    record: Record,
    refs: u32,
}

/// The world's store of records: one memory for all.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Store {
    /// Each record by its number; `None` where one was freed.
    slots: Vec<Option<Slot>>,
    /// The numbers freed, taken again first.
    free: Vec<RecordId>,
    /// Each live record by what it says: a look finds the record a
    /// same look made.
    index: BTreeMap<Key, RecordId>,
    /// Records ever written.
    written: u64,
    /// Records freed at their last access.
    freed: u64,
}

impl Store {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Finds the record saying the same, or writes `record` once: its
    /// number, and whether it was found. The caller holds one access to
    /// it from here on ([`Store::release`] to drop it).
    pub fn intern(&mut self, record: Record) -> (RecordId, bool) {
        let key = record.key();
        if let Some(&id) = self.index.get(&key) {
            self.hold(id);
            return (id, true);
        }
        let slot = Some(Slot { record, refs: 1 });
        let id = if let Some(id) = self.free.pop() {
            self.slots[id as usize] = slot;
            id
        } else {
            let id = RecordId::try_from(self.slots.len()).expect("fewer than four billion records");
            self.slots.push(slot);
            id
        };
        self.index.insert(key, id);
        self.written += 1;
        (id, false)
    }

    /// One more access to `id`.
    pub fn hold(&mut self, id: RecordId) {
        if let Some(slot) = self.slots.get_mut(id as usize).and_then(Option::as_mut) {
            slot.refs += 1;
        }
    }

    /// One access to `id` fewer; at none the record is freed, and a night
    /// freed releases what was told at it.
    pub fn release(&mut self, id: RecordId) {
        let Some(slot) = self.slots.get_mut(id as usize) else {
            return;
        };
        let Some(held) = slot.as_mut() else {
            return;
        };
        held.refs = held.refs.saturating_sub(1);
        if held.refs > 0 {
            return;
        }
        let Slot { record, .. } = slot.take().expect("held");
        self.index.remove(&record.key());
        self.free.push(id);
        self.freed += 1;
        if let Record::Night { told, .. } = record {
            for (told, _) in told {
                self.release(told);
            }
        }
    }

    /// The record `id`, if live.
    #[must_use]
    pub fn get(&self, id: RecordId) -> Option<&Record> {
        self.slots
            .get(id as usize)
            .and_then(Option::as_ref)
            .map(|slot| &slot.record)
    }

    /// How many accesses name `id`; 0 when freed or never written.
    #[must_use]
    pub fn refs(&self, id: RecordId) -> u32 {
        self.slots
            .get(id as usize)
            .and_then(Option::as_ref)
            .map_or(0, |slot| slot.refs)
    }

    /// Every live record, by number, with its accesses.
    pub fn records(&self) -> impl Iterator<Item = (RecordId, &Record, u32)> {
        self.slots.iter().enumerate().filter_map(|(i, slot)| {
            let slot = slot.as_ref()?;
            Some((
                RecordId::try_from(i).expect("indexed by RecordId"),
                &slot.record,
                slot.refs,
            ))
        })
    }

    /// Live records.
    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    /// No live record.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Records ever written, and freed.
    #[must_use]
    pub fn counts(&self) -> (u64, u64) {
        (self.written, self.freed)
    }
}

/// A listener's credit in what a teller told it, 1 to 100, judged once
/// the night it heard it and never again: a perception, a function of
/// the seed, the listener (its will: a strong will believes others
/// less), the teller's standing with the listener (what the listener has
/// seen of the teller's worth, its reputation 0 to 100; amended 29
/// November 2026: before, the teller's hidden will; amended 3 December
/// 2026, D67: its trust, -100 to 100, the reputation and what its own
/// verifications found of the teller, a teller found false believed less
/// than a stranger), the record's age
/// that night and the night itself (a jitter of twenty). Never stored:
/// an access gives the same credit each time it is asked.
#[must_use]
pub fn credit(
    seed: u64,
    listener: (BodyId, u8),
    teller: (BodyId, i16),
    record_day: u32,
    heard_day: u32,
) -> u8 {
    credit_lasting(
        seed,
        listener,
        teller,
        (record_day, heard_day, heard_day),
        TRUST_DAYS,
    )
}

/// How many days of its age a record told takes to lose the 50 points of
/// age in a listener's credit, by default: a way judged, a water found
/// (five points a day, lot 4's pace).
pub const TRUST_DAYS: u32 = 10;

/// The credit ([`credit`]) on `today` in a record heard on `heard_day`
/// whose news lasts `lasting_days` (D55, amended by lot 5a): the jitter is
/// the night's it was heard, the record's age is counted to `today` and
/// takes its 50 points over `lasting_days` instead of [`TRUST_DAYS`]. A
/// place heard is believed less as it ages, as long as the listener
/// remembers its kind bore (K12, 2 December 2026; `content/needs.ron`,
/// `fire.told_days_max`). Still a
/// function, never stored: asked again the same day, the same.
#[must_use]
pub fn credit_lasting(
    seed: u64,
    (listener, listener_will): (BodyId, u8),
    (teller, trust): (BodyId, i16),
    (record_day, heard_day, today): (u32, u32, u32),
    lasting_days: u32,
) -> u8 {
    if listener == teller {
        return 100;
    }
    let age = u64::from(today.saturating_sub(record_day));
    let jitter = scatter::roll(
        seed,
        purpose::FIRE_CREDIT,
        &[
            u64::from(listener.0),
            u64::from(teller.0),
            u64::from(heard_day),
        ],
    ) % 21;
    let base = 50 + i64::from(trust) / 2 + i64::try_from(jitter).unwrap_or(0);
    let lasting = u64::from(lasting_days.max(1));
    let less = u64::from(listener_will) / 4 + age.min(lasting) * 50 / lasting;
    let less = i64::try_from(less).unwrap_or(i64::MAX);
    u8::try_from(base.saturating_sub(less).clamp(1, 100)).expect("under 101")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(day: u32, witness: u32, states: &[(u16, Bucket)]) -> Record {
        Record::Place {
            place: (3, 4),
            day,
            witness: BodyId(witness),
            states: states.to_vec(),
        }
    }

    #[test]
    fn a_record_is_written_once_and_a_same_look_finds_it() {
        let mut store = Store::new();
        let (a, found_a) = store.intern(place(12, 14, &[(1, 2)]));
        let (b, found_b) = store.intern(place(12, 9, &[(1, 2)]));
        assert_eq!((a, found_a, found_b), (b, false, true));
        assert_eq!(store.refs(a), 2);
        assert_eq!(store.get(a).and_then(Record::witness), Some(BodyId(14)));
        assert_eq!(store.len(), 1);
        // Another state, or another day: another record.
        let (c, _) = store.intern(place(12, 7, &[(1, 0)]));
        let (d, _) = store.intern(place(13, 7, &[(1, 2)]));
        assert!(c != a && d != a && c != d);
        assert_eq!(store.len(), 3);
    }

    #[test]
    fn the_last_access_dropped_frees_the_record_and_its_number_serves_again() {
        let mut store = Store::new();
        let (a, _) = store.intern(place(12, 14, &[(1, 2)]));
        store.hold(a);
        store.release(a);
        assert_eq!(store.get(a).map(Record::day), Some(12));
        store.release(a);
        assert_eq!(store.get(a), None);
        assert!(store.is_empty());
        assert_eq!(store.counts(), (1, 1));
        let (b, found) = store.intern(place(12, 14, &[(1, 2)]));
        assert_eq!(
            (b, found),
            (a, false),
            "the number serves again, as a new record"
        );
    }

    #[test]
    fn a_night_freed_releases_what_was_told_at_it() {
        let mut store = Store::new();
        let (a, _) = store.intern(place(12, 14, &[(1, 2)]));
        let (night, _) = store.intern(Record::Night {
            camp: Pos::new(5, 5),
            day: 12,
            told: vec![(a, BodyId(14))],
            present: vec![BodyId(7), BodyId(14)],
            fared: Vec::new(),
        });
        assert_eq!(store.refs(a), 1);
        store.release(night);
        assert_eq!(store.get(night), None);
        assert_eq!(store.get(a), None, "the night held the only access");
    }

    #[test]
    fn a_record_lasting_ten_days_ages_as_before_and_a_short_lived_one_is_old_news_in_a_day() {
        let me = (BodyId(7), 50);
        let teller = (BodyId(14), 60);
        for (rec, heard) in [(12, 12), (10, 12), (0, 40)] {
            assert_eq!(
                credit_lasting(1, me, teller, (rec, heard, heard), TRUST_DAYS),
                credit(1, me, teller, rec, heard),
                "ten days: lot 4's five points a day"
            );
        }
        let fresh = credit_lasting(1, me, teller, (12, 12, 12), 1);
        let day_old = credit_lasting(1, me, teller, (12, 12, 13), 1);
        assert_eq!(
            fresh - day_old,
            50,
            "a day-long news loses its age in a day"
        );
        assert_eq!(
            day_old,
            credit_lasting(1, me, teller, (12, 12, 40), 1),
            "and no more after"
        );
        assert_eq!(
            credit_lasting(1, me, teller, (12, 12, 13), 20),
            fresh - 2,
            "a twenty-day news loses two and a half points a day"
        );
        assert_eq!(
            credit_lasting(1, me, teller, (12, 12, 14), 20),
            fresh - 5,
            "the jitter is the night's it was heard: another day, only the age moves"
        );
    }

    #[test]
    fn the_credit_is_a_function_rising_with_the_tellers_will_and_falling_with_age() {
        let me = (BodyId(7), 50);
        let strong = (BodyId(14), 100);
        let weak = (BodyId(9), 0);
        let once = credit(1, me, strong, 12, 12);
        assert_eq!(
            once,
            credit(1, me, strong, 12, 12),
            "judged once, the same each time"
        );
        assert!(credit(1, me, strong, 12, 12) > credit(1, me, weak, 12, 12));
        assert!(credit(1, me, strong, 12, 12) > credit(1, me, strong, 2, 12));
        assert!(
            credit(1, (BodyId(7), 100), strong, 12, 12) < credit(1, (BodyId(7), 0), strong, 12, 12),
            "a strong will believes others less"
        );
        assert_eq!(credit(1, me, (me.0, 50), 12, 12), 100, "one's own look");
        for will in [0_u8, 50, 100] {
            let c = credit(1, (BodyId(7), will), (BodyId(14), i16::from(will)), 0, 40);
            assert!((1..=100).contains(&c));
        }
        // A teller found false (D67): believed less than a stranger.
        assert!(credit(1, me, (BodyId(14), -100), 12, 12) < credit(1, me, (BodyId(14), 0), 12, 12));
    }
}
