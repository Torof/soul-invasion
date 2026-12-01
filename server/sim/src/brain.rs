//! The minimal brain of the NPCs (D41, the vivarium's lot 1): a pilot
//! like a player's (D20), that asks its body for what the world already
//! knows how to do, and nothing more.
//!
//! A body with a mind **thinks only when something changes** for it: it
//! is born, a gauge crosses one of the thresholds below, it stops (it
//! arrived, or was stopped), something it asked is refused, it drank or
//! ate, night falls or the day starts. Between two thoughts it costs
//! nothing. When it thinks it first **looks**: from where it stands, as
//! far as the ground lets it see ([`crate::content::Movement`]'s sight,
//! the first version's placeholder until perception comes), it remembers
//! the places it may drink at and the food lying there (its **memory of
//! places**, kept small: the nearest drinking place a chunk, the food it
//! saw). Then it decides, in this order:
//!
//! 1. **Thirsty** (thirst at [`THIRSTY`] or more, or [`PARCHED`] while
//!    asleep, which wakes it): to the nearest drinking place it knows,
//!    and drinks there; knowing none, it goes looking (`explore`).
//! 2. **Hungry** (hunger at [`HUNGRY`] or more, and until it falls under
//!    the content's `thought.fed_under`, D53): it eats what it carries
//!    (what spoils first, first); else, by day or while its reserve is
//!    weak, the nearest food it saw lying; else it goes to the **place**
//!    it knows bearing food now (D45, D53) worth most: what an hour of
//!    its best kind gives, less the farther; standing there, it picks
//!    the tree or plant worth most by what is left on it, none holding
//!    less than [`GATHER_MIN_MINUTES`] of work (a small plant counted
//!    with its **patch**, the plants of its kind around it, picked one
//!    after the other: one picks a patch of dandelions, not a
//!    dandelion); knowing none, it goes
//!    looking. A hungry body whose reserve is not weak sleeps at
//!    night like the others (the D47 trial of 21 November 2026: hungry
//!    all day, a body never slept and walked twenty-two hours a day).
//! 3. **Night**: home to the camp, and sleeps within [`HOME_TILES`] of it.
//! 4. **By day, a store**: while it carries less than [`STOCK_KJ`] and
//!    its load is not full, it gathers from the nearest tree or plant it
//!    knows bearing food now.
//!    It works at it until the plant is bare or its load full (or night,
//!    thirst or hunger calls it away). The plant is chosen once in the
//!    content's `thought.plant_choice_hours` (D53): on its way to one it
//!    sticks to it unless it is spent or out of reach, or a need calls.
//! 5. Otherwise, by day: home to the camp if it is away, and waits there.
//!
//! It remembers the **places** where it saw trees and plants bearing food
//! (D45, D53: squares of the content's `thought.place_tiles`, with what
//! and how many; nobody remembers every bush), as it remembers water,
//! the content's `thought.places_remembered` worth most from where it
//! last looked; a place it found bare it leaves alone until that crop's
//! next year, one it could not reach until the next day; a plant whose
//! gather the world refused (nothing ripe on it yet, its load full), for
//! [`RETRY_HOURS`]. Hungry, it gathers only while its load is not full
//! either.
//!
//! Every choice comes with its reason ([`Why`]), so the vivarium's report
//! can say why a body did what it did. Everything is deterministic: the
//! same world and the same seed give the same thoughts.
//!
//! **Trials, selection and imitation (D50).** The constants that shape a
//! day are **ways** on each mind ([`Ways`]): how far a plant is worth
//! going, whether it sleeps out, how much it stores, where home is. At
//! nightfall each mind closes its day: what it gathered, whether it is
//! thin, thirsty or hungry, whether the night before froze it, whether
//! the day was bare, and whether it is in **distress** (hungry or
//! thirsty at the day's end, or a day with no gather at all). Distressed for
//! `trial_after_days` running, it
//! may start a **trial** (a daily chance by its **will**, a placeholder
//! drawn from the world's seed and its id until the souls' Willpower
//! comes, D30): one way moved by one step, drawn from the seed, its id
//! and the day, its days held within one season (`trial_fits`). After
//! `trial_days` the world has **judged** on every
//! distress: the way is kept if nothing worsened and one thing improved
//! (gathered a day, thin days, thirsty days, cold days), else reverted. A
//! new home goes to the place or grove of its notebook where its own
//! body would fare best (what it gathered and drank there, less what its
//! nights left lacking and its walking cost, every need alike), lived
//! for the days its will asks. Lying down
//! at its camp at night, a body may **copy** one way from the camp-mate
//! who fared best lately (the fewest days of distress, gathered kJ
//! breaking ties), the more readily the greater that mate's will,
//! sometimes losing a step to the copy. Children follow their mother's
//! home every night, a carried
//! infant its carrier's. The brain tells these in its [`News`], drained
//! by the vivarium after each turn ([`Brains::news`]). The content's
//! section `trials` holds every number ([`crate::content::Trials`]);
//! absent, nobody tries anything.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::content::{Content, Decisions, Fire, Reputation, Temperance, Trials};
use crate::crops::{self, Bearer, Source};
use crate::r#gen::scatter::{self, purpose};
use crate::lru::Lru;
use crate::map::{CHUNK_SIZE, ChunkPos, FinePos, Map, Pos, Terrain};
use crate::memory::{self, Access, Fared, Record, RecordId, Store};
use crate::{Blockage, Body, BodyId, Event, GATHER_REACH_MM, Intention, ItemId, World};

mod acting;
mod handwork;
mod learning;
mod objective;
#[cfg(test)]
mod objective_tests;
mod pooling;
mod problems;
mod search;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod wake_tests;
mod worth;
#[cfg(test)]
mod worth_tests;
pub use handwork::{
    BRANCH, DEEDS, Deed, Deeds, HOLLOW, Handwork, NOTHING, container_deeds, cut_part, cut_species,
    kind_hollow, kind_material,
};
use learning::SetOff;
pub use learning::{BeliefHeld, Forgot, LearnStep, Learner, TrialEnd};
pub use objective::{
    Means, Objective, ObjectiveEnd, ObjectiveStep, Origin, Quenched, Root, Spot, Thing, Want,
};
pub use problems::{Problem, ProblemAim, ProblemStep};
pub use search::{Quiet, SearchStep, Stayed, Tie};

/// Thirst from which a body goes to drink: half a game day without
/// water (thirst rises 100 points a day), so it drinks before the night
/// and twice a day.
pub const THIRSTY: u32 = 50;
/// Thirst from which a sleeping body wakes to drink: it would not
/// otherwise last the night.
pub const PARCHED: u32 = 80;
/// Fatigue at or above which a sleeping body stays down even parched: it
/// collapsed of fatigue (the world lays a body down at 100 wherever it
/// stands) and does not rise before it has slept a tenth of its gauge off
/// (48 game minutes at the content's rest); then thirst drives it on.
/// Without it, a parched body collapsed on its way rose at each order
/// of its pilot and fell again a tick later: eight thousand decisions a
/// day and no progress (22 November 2026).
pub const COLLAPSED: u32 = 90;
/// Hunger from which a body goes to eat; it counts as fed again only
/// under the content's `thought.fed_under` (D53: a hysteresis, so that it
/// finishes its meal and does not think of hunger every quarter of an
/// hour while it hovers at the threshold).
pub const HUNGRY: u32 = 50;
/// How near the camp a body counts as home, in tiles (a little more than
/// the ring the bodies are born in).
pub const HOME_TILES: i32 = 6;
/// How many drinking places and how many foods a body remembers: the
/// water nearest its home or its notebook's places, the food nearest the
/// camp.
pub const MEMORY_PLACES: usize = 64;
/// How long a walk halves a plant's worth, in game minutes (a 1,440th of
/// the game day): a body weighs what an hour of gathering gives against
/// the walk there (to the place it remembers, D53; the places worth most
/// from where it last looked are kept, the content's
/// `thought.places_remembered` of them). Half an hour: the walk there and
/// back then takes the hour of gathering it buys (`thought.plant_choice_hours`).
/// It was 32 tiles, some 2 game minutes on the reference ground, until 26
/// November 2026 (the project lead: "Faut le passer non en mètres, mais en
/// temps de marche").
pub const WORTH_HALF_MINUTES: u64 = 30;
/// How long a walk from home a grove lies within to count as near it, in
/// game minutes: a day gathered there is no news at the fire (amended 26
/// November 2026). It was a grove's side, 64 tiles on each axis, until the
/// brain counted in walking time (the project lead: "Faut le
/// passer non en mètres, mais en temps de marche"): 4 game minutes are 64
/// tiles on the reference ground, 43 in the forest.
pub const GROVE_NEAR_MINUTES: u64 = 4;
/// How far, in tiles, a body walks before it looks again for drinking
/// places and for trees and plants bearing food: a lake shore holds
/// thousands of tiles of water, a meadow thousands of plants, and its
/// sight is far wider than that.
pub const LOOK_STEP: i32 = 8;
/// The food a body gathers by day before it rests, in kilojoules: three
/// days of a person's needs.
pub const STOCK_KJ: u64 = 30_000;
/// How long, in game hours, a body leaves alone a plant whose gather was
/// refused: asked again at once, the same refusal came back every tick
/// (a plant picked bare while it ripens, a load already full), a
/// livelock that cost 80 to 95 % of the tick (audit of 18 Nov 2026).
pub const RETRY_HOURS: u64 = 1;
/// How many refused trees and plants a body holds in mind at most.
const LEFT_ALONE: usize = 16;
/// A plant holding less than this many minutes of gathering is not
/// worth the walk: with the fruit ripening along its season (D48), a
/// meadow holds a trickle on each of thousands of plants, and a body
/// that ranked them by what an hour of a full one gives spent its days
/// walking from crumb to crumb (the D47 trial of 21 November 2026: one
/// to thirty grams a gather, 400 to 2,000 kJ an hour of gathering).
pub const GATHER_MIN_MINUTES: u32 = 10;
/// The dawn and the nightfall make every mind think, not all in one
/// tick: each within this many game seconds after, by its body's id (a
/// dawn cost up to 116 ms with every mind at once). So does a gauge
/// past a threshold: a tribe born at once grows hungry in one tick.
pub const WAKE_SPREAD_SECONDS: u64 = 60;
/// How many chunks' trees and plants the brains place a game second at
/// most, spread evenly over its ticks (one a tick at the game's ten):
/// placing one costs 15 to 30 ms on the vivarium's land, and a body
/// seeing new land sees some twenty-five at once. The rest are placed at
/// the next turns, and the body learns their plants then. A second, not
/// a tick, so that what a body knows does not hang on the cadence.
pub const COLD_CHUNKS_PER_SECOND: u64 = 10;
/// How much the brains think a game second at most, spread evenly over
/// its ticks, in work: a thought counts one, and each chunk its look
/// reads for trees and plants one more (a look over new land reads some
/// twenty-five, and costs ten times a thought that does not move). The
/// minds due past a turn's share wait for the next turn, still due, in
/// turn by their bodies' ids from the first one that waited; the work a
/// turn spent past its share (its last thought ran whole) is repaid by
/// the next. A count, not a clock (D24). Only crowds larger than today's
/// ask so much at once: 800 people of two tribes asked at most 6,377 in
/// a tick of the game's ten in their first day (some 30 ms), 7,978 in a
/// tick of a second; a work costs some 5 µs, so a full share of the
/// game's ten some 50 ms.
pub const THOUGHT_WORK_PER_SECOND: u64 = 100_000;
/// How many chunks' trees and plants bearing food the brains hold at
/// least, the least lately used forgotten first (placed again if seen
/// again): as many as the world's own trees
/// ([`crate::ground::TREE_CACHE_CHUNKS`], four views), widened to the
/// chunks of the world they think in ([`Brains::think`]): two tribes
/// wander over more than four views, and a chunk forgotten was placed
/// again at some milliseconds (the vivarium's world has 4,624 chunks; the
/// valley 9,216, a chunk's bearers some 34 bytes each, held once with the
/// world's, S4). The same for the shores to drink from.
pub const BEARER_CHUNKS: usize = crate::ground::TREE_CACHE_CHUNKS;

/// Why a body was asked to do something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// Thirsty: it walks to a drinking place it knows, or drinks there.
    Thirst,
    /// Hungry: it walks to food it knows, or eats it.
    Hunger,
    /// Thirsty or hungry and knowing no place: it goes looking.
    Explore,
    /// Night: it walks home, or sleeps there.
    Night,
    /// Day, nothing pressing: it walks home.
    Home,
    /// Day, carrying less than its store: it gathers (D45).
    Gather,
    /// Day: something its hands may do here (D57).
    Hands,
    /// It looks for a close one absent from the fire, or carries home
    /// the infant it found (D56, amended 27 November 2026).
    Search,
    /// Tired on a walk, it sits a while: it arrives sooner rested (D61).
    Rest,
}

/// A thought: what a body was asked, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// What it was asked.
    pub intention: Intention,
    /// Why.
    pub why: Why,
}

/// A place a body may drink at: the tile it stands on, walkable, and the
/// water within reach of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrinkingPlace {
    /// Where to stand.
    pub stand: Pos,
    /// The water to drink, on `stand` or next to it.
    pub water: Pos,
}

/// What a body is about, between two thoughts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Doing {
    Nothing,
    ToDrink(DrinkingPlace),
    ToEat(ItemId, Pos),
    Exploring(Why),
    Home,
    /// On its way to a place it remembers bearing food (D53).
    ToPlace(PlaceKey),
    ToGather(Aim),
    Gathering(Aim),
    /// On its way to its hearth's reserve (D58): to eat there, or to put
    /// food down.
    ToReserve(Pos),
    /// Stepping to a thing or a tree to do a deed of its hands (D57).
    ToHands,
    /// On its way to a young one seen hungry, or to its hearth's reserve
    /// for it, to feed it (D58, the audit of wakes, step 5).
    ToFeed(BodyId),
    /// Walking to where it looks for an absent kin, to an infant seen
    /// lying alone, or to the woman it gives it to (D56, amended 27
    /// November 2026).
    Search,
    /// Thirsty with no water seen and none remembered, walking behind
    /// one of its own it sees walking away (D60, amended 28 November
    /// 2026).
    Behind(BodyId),
}

/// What a mind watches without a thought (D56, the audit of wakes, step
/// 3, `decisions.behind_glance`): it thinks when what it waits for comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Glance {
    /// The caller walking to the group's place glances behind at this
    /// tick: it thinks if it sees a member to wait for.
    Behind(u64),
    /// The caller waiting at dawn: it thinks when none of its members
    /// sleeps or stands out of its reach any more.
    Members,
    /// A member waiting by its caller: it thinks when the caller sets off.
    Caller(BodyId),
    /// Thirsty, walking on and looking for water (D60, amended 28
    /// November 2026): it thinks when it sees its mother, its father or
    /// its spouse set off.
    Own,
    /// A few steps behind one of its own it walks behind (the same): it
    /// thinks when it sees it farther, stopped, or no more.
    Lead(BodyId),
}

/// A tree or plant a body is going to gather from, or gathers from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Aim {
    /// Who it is.
    key: (ChunkPos, Source),
    /// Where it stands.
    at: FinePos,
    /// Its kind, by its number among the content's kinds bearing food
    /// ([`Brains::kind_name`]).
    kind: u16,
}

/// Where a place is: its square's coordinates, a tile's divided by the
/// place's side (the content's `thought.place_tiles`).
pub type PlaceKey = memory::PlaceKey;

/// A place a body remembers (D53): a square of the content's
/// `thought.place_tiles` tiles on a side where it saw trees and plants
/// bearing food, with what and how many. Nobody remembers every bush: a
/// body remembers the corners, and looks again on arrival.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Place {
    /// What it saw there, the kinds rising.
    kinds: Vec<Seen>,
    /// The crop years it found the place bare for, by kind: left alone
    /// until the next.
    spent: Vec<(u16, u64)>,
    /// The tick before which it is left alone: nothing could be gathered
    /// there for now (its plants still ripening, a gather refused). It
    /// tries again [`RETRY_HOURS`] later, or another place meanwhile.
    not_before: Option<u64>,
    /// The record it holds of this place (D55): its own, told at the
    /// fire; or one heard, by whom and when. `None` for a draft never
    /// told: what it saw is in `kinds`.
    access: Option<Access>,
    /// The day it last looked at the place itself.
    looked_day: Option<u32>,
    /// What an hour of the rumour it dispelled there was told to give
    /// (D55): the bare place is told tonight, worth telling as much as
    /// the rumour was; 0 when none.
    rumour_kj: u64,
    /// Seen, not reached (D53, amended 24 November 2026): its own mark,
    /// a walk to it barred by water or rock, or one heard at the fire.
    /// The place is no longer chosen nor called while it holds; it clears
    /// only when the body itself stands on it, or hears the way there, a
    /// passage (amended 26 November 2026).
    barred: Option<Mark>,
    /// The last day it stood on the place.
    stood: Option<u32>,
    /// The passage it knows to the place (D53, amended 26 November 2026):
    /// its own, found standing there, or heard at the fire.
    passage: Option<Passage>,
}

/// A passage a body holds (D53, amended 26 November 2026; the project
/// lead, 24 November 2026: "Une personne qui trouve le chemin vient le
/// dire"): the elbow of a way through which a place across water or rock
/// was reached, a ford, the end of a lake; a second elbow before it when
/// the first is not on a clear line from the camp. Two legs, or three at
/// most.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Passage {
    /// The elbows, the nearest the camp first: one or two.
    via: Vec<Pos>,
    /// The day it found it, heard it or last walked through it: forgotten
    /// the content's `passages.fade_seasons` later.
    day: u32,
    /// The record it holds (D55): its own, told at the fire; or one heard,
    /// by whom and when. `None` for a draft never told.
    access: Option<Access>,
}

/// A mark of seen, not reached a body holds (D53, amended 24 November
/// 2026), as it holds a place (D55).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    /// Its own, not yet told: the day its walk was barred.
    Draft(u32),
    /// The record it holds: its own, told at the fire; or one heard, by
    /// whom and when.
    Held(Access),
}

/// The day of the world as a `u32`.
fn today_u32(world: &World) -> u32 {
    u32::try_from(today(world)).unwrap_or(u32::MAX)
}

/// A place found bare where the record it held said food (D55, amended by
/// lot 5a): "I found it bare", told at the next fire apart from the
/// `told_per_night` slots, to those present who hold a record of it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Denial {
    /// The place.
    place: PlaceKey,
    /// The day of the look that found it bare.
    day: u32,
    /// What that look saw: each kind there, bare.
    states: Vec<(u16, u8)>,
    /// What an hour of what the record said was worth: the rumours worth
    /// most are denied first.
    worth_kj: u64,
}

/// What a body saw of one kind at a place: how many trees and plants of
/// it, and how many held food worth a step when it last looked (D48: what
/// is there ripens and is picked; one sees the fruit on a bush, not a
/// bush).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Seen {
    /// Its kind's number ([`Brains::kind_name`]).
    kind: u16,
    /// How many of it stand there, at most (a place seen from its edge
    /// shows part of itself).
    plants: u16,
    /// How many held [`GATHER_MIN_MINUTES`] of food or more when it last
    /// looked, alone or with their patch (D53, amended 25 November 2026).
    holding: u16,
    /// What an hour of the fullest of them gave when it last looked, in
    /// kilojoules ([`kj_of_an_hour`]); 0 when none held food.
    best_kj: u64,
}

impl Place {
    /// It saw `plants` of `kind` there, `holding` of them with food worth
    /// a step, the fullest giving `best_kj` an hour: the most plants it
    /// ever saw, what they held at this look.
    fn saw(&mut self, kind: u16, plants: u16, holding: u16, best_kj: u64) {
        match self.kinds.binary_search_by_key(&kind, |k| k.kind) {
            Ok(i) => {
                self.kinds[i].plants = self.kinds[i].plants.max(plants);
                self.kinds[i].holding = holding;
                self.kinds[i].best_kj = best_kj;
            }
            Err(i) => self.kinds.insert(
                i,
                Seen {
                    kind,
                    plants,
                    holding,
                    best_kj,
                },
            ),
        }
    }

    /// Marked seen, not reached.
    fn is_barred(&self) -> bool {
        self.barred.is_some()
    }

    /// Found bare of `kind` for the crop's `year`.
    fn is_spent(&self, kind: u16, year: u64) -> bool {
        self.spent.contains(&(kind, year))
    }

    /// It found the place bare of `kind` for the crop's `year`.
    fn spend(&mut self, kind: u16, year: u64) {
        self.spent.retain(|s| s.0 != kind);
        self.spent.push((kind, year));
    }

    /// What it believes bears there now, seen holding food, its kind
    /// believed in season ([`Seasons`]) and not spent, by what an hour of
    /// its fullest plant gave when last seen, the more holding breaking
    /// ties; `None` if nothing.
    fn bearing(&self, known: &Seasons) -> Option<Seen> {
        self.kinds
            .iter()
            .filter(|seen| {
                seen.holding > 0
                    && known
                        .now(seen.kind)
                        .is_some_and(|bears| !self.is_spent(seen.kind, bears.year))
            })
            .max_by_key(|seen| (seen.best_kj, seen.holding, std::cmp::Reverse(seen.kind)))
            .copied()
    }

    /// Whether a place within its sight of plants bears now: seen holding
    /// food, the plants in season before its eyes (a perception, not a
    /// belief), not spent.
    fn bears_in_sight(&self, food: &Food) -> bool {
        self.kinds.iter().any(|seen| {
            seen.holding > 0
                && food
                    .now(seen.kind)
                    .is_some_and(|bears| !self.is_spent(seen.kind, bears.year))
        })
    }

    /// How many trees and plants it knows there bearing now, seen holding
    /// food, not spent.
    fn bearing_count(&self, known: &Seasons) -> u32 {
        self.kinds
            .iter()
            .filter(|seen| {
                known
                    .now(seen.kind)
                    .is_some_and(|bears| !self.is_spent(seen.kind, bears.year))
            })
            .map(|seen| u32::from(seen.holding))
            .sum()
    }

    /// For the memory's ranking ([`rank_place`]): whether anything bears
    /// there now, seen holding food, and what an hour gives there (of the
    /// fullest plant seen, else of its best kind's best crop).
    fn rank_kj(&self, food: &Food, known: &Seasons) -> (bool, u64) {
        let now = self
            .kinds
            .iter()
            .filter(|seen| seen.holding > 0 && known.now(seen.kind).is_some())
            .map(|seen| seen.best_kj)
            .max();
        match now {
            Some(kj) => (true, kj),
            None => (
                false,
                self.kinds
                    .iter()
                    .map(|seen| food.best_kj[usize::from(seen.kind)])
                    .max()
                    .unwrap_or(0),
            ),
        }
    }
}

/// The side of a place, in tiles (the content's `thought.place_tiles`).
fn place_side(rules: &Content) -> i32 {
    i32::try_from(rules.needs.thought.place_tiles)
        .unwrap_or(1)
        .max(1)
}

/// How many places a body remembers (`thought.places_remembered`).
fn places_remembered(rules: &Content) -> usize {
    usize::try_from(rules.needs.thought.places_remembered)
        .unwrap_or(1)
        .max(1)
}

/// The place `tile` lies in, for places `side` tiles wide.
fn place_of(tile: Pos, side: i32) -> PlaceKey {
    (tile.x.div_euclid(side), tile.y.div_euclid(side))
}

/// The middle tile of the place `key`.
fn place_centre(key: PlaceKey, side: i32) -> Pos {
    Pos::new(key.0 * side + side / 2, key.1 * side + side / 2)
}

/// Does a body on `tile` stand at the place `key`: in its square, or
/// within half a side of it, where it sees the whole place and picks its
/// plant.
fn at_place(tile: Pos, key: PlaceKey, side: i32) -> bool {
    let (x0, y0) = (key.0 * side, key.1 * side);
    let margin = side / 2;
    (x0 - margin..x0 + side + margin).contains(&tile.x)
        && (y0 - margin..y0 + side + margin).contains(&tile.y)
}

/// The ways of a body (D50): the brain's constants that shape its day,
/// one set a body, defaulting to the constants. A way is a value the body
/// carries in its mind, not a rule; it moves by trials and by imitation,
/// never by a rule named after its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ways {
    /// How long a walk halves a plant's worth, in game minutes
    /// ([`WORTH_HALF_MINUTES`]).
    pub worth_half_minutes: u64,
    /// Whether it sleeps where it stands at night (true), or goes home
    /// first (false, the constants' way).
    pub sleep_out: bool,
    /// The food it gathers by day before it rests, in kilojoules
    /// ([`STOCK_KJ`]).
    pub stock_kj: u64,
    /// Its home (D50, amended 24 November 2026; the lead: "maintenant
    /// c'est ma maison, ce n'est plus celle-là. C'est là où il va
    /// revenir"): **one at a time**, the place it returns to at dusk,
    /// sleeps at (unless it sleeps out), whose fire it sits at, and goes
    /// looking from. A home trial sets it at once and it is provisional
    /// until judged: kept, it is the home and the old one survives only
    /// as a memory in the notebook ([`Mind`]'s `lived`); not kept, the
    /// trial's ways before set it back and the body returns. There is no
    /// other home anywhere in a mind.
    pub home: Pos,
    /// The deeds of its hands it knows (D57): a trial of its hands adds
    /// what came of something; kept, they are its; given up, gone.
    pub hands: Deeds,
}

impl Ways {
    /// The constants' ways, the camp at `home`.
    #[must_use]
    pub fn at(home: Pos) -> Self {
        Self {
            worth_half_minutes: WORTH_HALF_MINUTES,
            sleep_out: false,
            stock_kj: STOCK_KJ,
            home,
            hands: Deeds::default(),
        }
    }
}

/// A way a trial or a copy may move (D50): one of [`Ways`]' fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Way {
    /// [`Ways::worth_half_minutes`], twice or half.
    WorthHalfMinutes,
    /// [`Ways::sleep_out`], flipped.
    SleepOut,
    /// [`Ways::stock_kj`], twice or half.
    StockKj,
    /// [`Ways::home`], moved.
    Home,
    /// [`Ways::hands`], a deed more (D57).
    Hands,
}

impl Way {
    /// Every way, in a fixed order.
    pub const ALL: [Way; 5] = [
        Way::WorthHalfMinutes,
        Way::SleepOut,
        Way::StockKj,
        Way::Home,
        Way::Hands,
    ];

    /// Its value in `ways` set to its value in `from`.
    fn copy(self, ways: &mut Ways, from: &Ways) {
        match self {
            Way::WorthHalfMinutes => ways.worth_half_minutes = from.worth_half_minutes,
            Way::SleepOut => ways.sleep_out = from.sleep_out,
            Way::StockKj => ways.stock_kj = from.stock_kj,
            Way::Home => ways.home = from.home,
            Way::Hands => ways.hands = from.hands,
        }
    }

    /// Its name in the content ([`crate::content::TRIAL_WAYS`]).
    #[must_use]
    pub fn key(self) -> &'static str {
        let [worth, sleep, stock, home, hands] = crate::content::TRIAL_WAYS;
        match self {
            Way::WorthHalfMinutes => worth,
            Way::SleepOut => sleep,
            Way::StockKj => stock,
            Way::Home => home,
            Way::Hands => hands,
        }
    }

    /// Whether it is the same in `a` and `b`.
    fn same(self, a: &Ways, b: &Ways) -> bool {
        match self {
            Way::WorthHalfMinutes => a.worth_half_minutes == b.worth_half_minutes,
            Way::SleepOut => a.sleep_out == b.sleep_out,
            Way::StockKj => a.stock_kj == b.stock_kj,
            Way::Home => a.home == b.home,
            Way::Hands => a.hands == b.hands,
        }
    }
}

/// What a present says at the fire it will do tomorrow (D56).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// To a place it knows, alone (heard, or seen and nobody joined).
    Alone,
    /// To a place it saw, calling the others: it leads a group.
    Called,
    /// With a caller, to the place it called.
    Joined,
    /// Looking for land it does not know, alone, one way.
    Looked,
    /// Nothing said: no place worth a day, or it was not at the fire.
    Nothing,
    /// "I go to live at X, who comes?" (D56, amended 24 November 2026):
    /// the home its own notebook graded best (`lived_best`), called at
    /// the fire; it leads whoever joins, and goes even alone.
    Moves,
}

impl Act {
    /// Every act, in a fixed order.
    pub const ALL: [Act; 6] = [
        Act::Alone,
        Act::Called,
        Act::Joined,
        Act::Looked,
        Act::Nothing,
        Act::Moves,
    ];

    /// Its code in a habit's byte.
    fn code(self) -> u8 {
        match self {
            Act::Alone => 0,
            Act::Called => 1,
            Act::Joined => 2,
            Act::Looked => 3,
            Act::Nothing => 4,
            Act::Moves => 5,
        }
    }
}

/// How a group of the day ended (D56).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GroupEnd {
    /// Its caller took it home, enough of it carrying what it wanted.
    Home,
    /// The place was bare and the caller knew nothing worth going on to.
    Bare,
    /// The caller could not walk to the place: seen, not reached (24
    /// November 2026; told as bare before).
    Blocked,
    /// The caller left it (thirst, hunger, its death) or the night came.
    Night,
}

/// What a body said it will do on a day, and how far it is with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Plan {
    /// The day it is for.
    day: u32,
    act: Act,
    /// The place it goes to (alone, called, joined).
    place: Option<PlaceKey>,
    /// Its caller, when it joined one; itself when it called.
    leader: Option<BodyId>,
    /// The way it looks, one of eight ([`DIRECTIONS`]), when it looks.
    octant: u8,
    /// Legs walked looking.
    legs: u32,
    /// Done with: the place found bare, the group home, the legs walked.
    done: bool,
    /// Whom it asked "where is food?" at the fire, and the activity it
    /// believed that one best at (D56, PR 1 ter): it goes where the
    /// answer said.
    asked: Option<(BodyId, u8)>,
    /// Its day is a move to its new home (D56, amended 24 November
    /// 2026): it called it, or joined the call, or is the child of one
    /// who did. No gathering is judged on it.
    moving: bool,
}

/// What each present said at the fire (D56): its act, the place, its
/// caller, the way it looks.
type Said = BTreeMap<BodyId, (Act, Option<PlaceKey>, Option<BodyId>, u8)>;

/// A goal held over several days (D56, amended 24 November 2026): at
/// most one a mind. Each morning it comes before the day's decision;
/// drinking, eating and sleeping interrupt it, then it goes on. The body
/// says stop ([`GoalEnd`]); nothing counts the days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldGoal {
    /// What it is for.
    pub to: GoalTo,
    /// The day it was set.
    pub day: u32,
    /// What it carried then, in kilojoules: half of it gone, it stops.
    pub load_kj: u64,
}

/// What a held goal is for (D56, amended 24 November 2026). Only the
/// move needs one for now; telling at a camp and testing a place come
/// with the visit and the testers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalTo {
    /// Walking to its new home, farther than a day's walk.
    Home(Pos),
}

/// How a held goal ended (D56, amended 24 November 2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GoalEnd {
    /// It got there.
    Arrived,
    /// Half the load it set off with is gone.
    Load,
    /// Hungry, with nothing to eat on it.
    Hunger,
    /// Thirsty, with no water it knows within a day's walk.
    Thirst,
    /// What it walked to is no longer its aim: its home went back (the
    /// trial judged given up), or moved again.
    Dropped,
}

/// A home trial drawn at nightfall from its own notebook (D56, amended
/// 24 November 2026), held until the dawn's fire: there it calls the
/// move, or, at no fire, it goes alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Calling {
    /// The new home.
    to: Pos,
    /// How much better it would fare there than at its home, by its own
    /// notes, in per mille of a day of need ([`fare`]).
    gain: i64,
    /// The trial, started once it goes.
    trial: Trial,
}

/// A move heard at the fire while its spouse was away (D56, amended 24
/// November 2026; the project lead: "il reporte la décision, en attendant
/// la présence de son conjoint"): kept until a fire where the spouse is
/// present, there weighed by both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KeptCall {
    /// The new home called.
    to: Pos,
    /// The gain the caller told.
    gain: i64,
    /// Who called.
    caller: BodyId,
    /// Those who said they go then, in hundredths of a body.
    there: u64,
}

/// Why a present did not weigh a move called at the fire (D56, amended
/// 24 November 2026), a measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unheard {
    /// It spoke before the caller: its day was said.
    Before,
    /// Its spouse was not at the fire: it keeps the call until it is.
    SpouseAway,
    /// Under a trial: the world is judging it.
    Trial,
    /// Under sixteen: its home is its mother's.
    Child,
}

/// One listener weighing a move called at the fire (D56, amended 24
/// November 2026), as the brain tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Weighed {
    /// Who.
    pub body: BodyId,
    /// The gain told times its trust in the caller, plus the company it
    /// would lack here less the company it would lack there, in per mille
    /// of a day of need.
    pub balance: i64,
    /// Its trust in the caller, 0 to 100.
    pub trust: u8,
    /// How it fares at its own home by its notes (`fare`), if it slept
    /// there.
    pub home_fare: Option<i64>,
    /// It joined.
    pub joined: bool,
    /// What the place itself is worth to it a day: the gain told times
    /// its trust, less what the move costs it, company and family aside
    /// (D56, amended 25 November 2026), in per mille of a day of need.
    pub worth: i64,
}

/// A group of the day (D56): a caller and those who joined it, walking to
/// one place, gathering there, going home together.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Group {
    /// The day it is for.
    day: u32,
    /// The place called for.
    called: PlaceKey,
    /// The place it goes to now: the caller moves it on when it finds the
    /// one called bare.
    place: PlaceKey,
    /// Its members, the caller first.
    members: Vec<BodyId>,
    /// The plant each member is at or going to: one does not pick the
    /// bush a mate is on.
    taken: BTreeMap<BodyId, (ChunkPos, Source)>,
    /// Who has what it wanted.
    full: BTreeSet<BodyId>,
    /// Who walked behind the caller's way at least once.
    followed: BTreeSet<BodyId>,
    /// Who left it on the way: lost sight of the caller, or the place
    /// out of reach, or went home full alone ([`Group::home_full`]).
    left: BTreeSet<BodyId>,
    /// Of `left`, who went home full alone, out of the caller's sight
    /// (amended 30 November 2026: a count of its own).
    home_full: BTreeSet<BodyId>,
    /// The members seen busy at their last thought: eating, drinking,
    /// laying down or taking up, their hands at work (amended 30 November
    /// 2026). Read by the caller only for one it sees, as `taken`.
    busy: BTreeSet<BodyId>,
    /// The caller's corpse, once it died: read by a member only when it
    /// sees it lying (amended 30 November 2026).
    corpse: Option<ItemId>,
    /// When each member first stood at the place.
    arrived: BTreeMap<BodyId, u64>,
    /// The tick of the fire that formed it: its members wait for the
    /// caller to set off an hour at most after it.
    dawn: u64,
    /// The caller called it home.
    home: bool,
    /// It ended (bare and nothing next, the caller gone).
    ended: Option<GroupEnd>,
    /// The caller stands waiting on the way for one left behind (D56,
    /// "look behind"), and how long it has waited so far, in ticks.
    held: bool,
    waited: u64,
    /// The caller has set off.
    started: bool,
    /// The members it waited for on the way (D56, PR 1 ter: a fact of
    /// its review).
    waited_for: BTreeSet<BodyId>,
    /// The new home it walks to, when it is a move (D56, amended 24
    /// November 2026): no gathering, it ends there.
    moves: Option<Pos>,
}

/// A trial under way (D50): the way moved, the ways before the step, and
/// what the days before it gave, to be judged against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trial {
    /// The way moved.
    pub way: Way,
    /// The ways before the step: the old value is read from them.
    pub before: Ways,
    /// The day it started (the day closing at that nightfall).
    pub started_day: u64,
    /// What the `trial_days` before gave: the judge compares against it
    /// when it heard nobody.
    pub before_days: Lately,
    /// The days it heard at the fire of camp-mates who changed nothing
    /// (D50, amended): the judge compares against their mean.
    pub heard: HeardDays,
    /// The caller whose move it joined (D56, amended 24 November 2026):
    /// its credit in it at living moves by the judgement.
    pub caller: Option<BodyId>,
    /// The problem it was begun from, judged by it (D50, amended 26
    /// November 2026); `None` for every other trial.
    pub problem: Option<ProblemAim>,
}

/// The days a body in trial heard at the fire from camp-mates who changed
/// nothing, summed night after night: the relative judge's other side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeardDays {
    /// Their gathered kJ, each in per cent of its own need, summed.
    pub kj_percent: u64,
    /// Their days ended thin.
    pub thin: u32,
    /// Their days ended thirsty.
    pub thirsty: u32,
    /// Their days whose night before was cold.
    pub cold: u32,
    /// Days heard.
    pub days: u32,
    /// Nights at which some were heard.
    pub nights: u32,
}

impl HeardDays {
    /// One more day heard.
    fn add(&mut self, fared: Fared) {
        self.kj_percent += u64::from(fared.kj_percent);
        self.thin += u32::from(fared.thin);
        self.thirsty += u32::from(fared.thirsty);
        self.cold += u32::from(fared.cold);
        self.days += 1;
    }

    /// Their mean, as a [`Lately`] over `days` days (integers, the
    /// division whole): what a body in trial compares its own days with.
    /// `None` when none was heard.
    fn mean(&self, days: u32) -> Option<Lately> {
        if self.days == 0 {
            return None;
        }
        let per = |n: u32| n.saturating_mul(days) / self.days;
        Some(Lately {
            kj_per_day: self.kj_percent / u64::from(self.days),
            thin_days: per(self.thin),
            thirsty_days: per(self.thirsty),
            cold_days: per(self.cold),
            distress_days: 0,
            // Their nights and their effort are not heard.
            ties_per_day: 0,
            toil_per_day: 0,
        })
    }
}

/// A way judged today (D55): told at the fire tonight, if its body is
/// there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Judged {
    way: Way,
    after: Ways,
    /// The direction of the step ([`step_up`]).
    up: bool,
    kept: bool,
    before: Lately,
    during: Lately,
    /// A home's grades, the old home's and the new one's (D50, amended 24
    /// November 2026).
    grades: Option<(i64, i64)>,
    /// The problem the trial was begun from (D50, amended 26 November
    /// 2026): told with it.
    problem: Option<u8>,
    /// What its effort and its nights lacked it a day more over the trial
    /// than before, in per mille of a day of need (D61): taken from what
    /// its days gave.
    lost: i64,
    /// That loss turned the verdict its days alone gave (D61).
    turned: bool,
}

/// The direction of a step of `way` from `before` to `after`: wider or
/// narrower, more store or less, out or home, a home moved (always up).
fn step_up(way: Way, before: &Ways, after: &Ways) -> bool {
    match way {
        Way::WorthHalfMinutes => after.worth_half_minutes > before.worth_half_minutes,
        Way::StockKj => after.stock_kj > before.stock_kj,
        Way::SleepOut => after.sleep_out,
        Way::Home | Way::Hands => true,
    }
}

/// `trial`, its days over, judged (D50): the will learns, the caller is
/// believed or worn, the way kept or put back, the judgement held for the
/// fire; the news. A home given up beyond a day's walk: the way back is
/// a journey ([`go_back`], amended 30 November 2026).
fn judge_due(
    (world, rules): (&World, &Content),
    (id, day, now, per_year): (BodyId, u64, u64, u32),
    (body, mind, memory): (&crate::Body, &mut Mind, &mut Store),
    (trial, news): (&Trial, &mut Vec<News>),
) {
    let (kept, judged) = handwork::judge_trial(rules, per_year, body, mind, trial);
    mind.learn_will(rules, kept);
    believe_caller(rules, (id, day), mind, (trial, kept), memory);
    if kept {
        mind.changed_day = Some(day);
    } else {
        handwork::leave_not_kept(mind, trial);
    }
    mind.trial = None;
    mind.judged = Some(judged);
    news.push(News::Tried {
        body: id,
        way: trial.way,
        kept,
        heard_days: trial.heard.days,
        heard_nights: trial.heard.nights,
        grades: judged.grades,
        lost: judged.lost,
        turned: judged.turned,
        at: now,
    });
    if trial.way == Way::Home && !kept {
        news.extend(go_back(world, rules, id, mind));
    }
}

/// One day as a mind closed it at nightfall (D50): what it gathered, and
/// every distress of the day.
#[allow(
    clippy::struct_excessive_bools,
    reason = "five marks of one day, each read by its name"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Day {
    /// Gathered over the day, in kilojoules.
    gathered_kj: u64,
    /// Thin at nightfall.
    thin: bool,
    /// Thirsty at nightfall ([`THIRSTY`] or more).
    thirsty: bool,
    /// Cold the night before: its cold was full, its vitality drained.
    cold: bool,
    /// Hungry at nightfall ([`HUNGRY`] or more).
    hungry: bool,
    /// Nothing gathered at all.
    bare: bool,
    /// What its company and its family lacked it the night before, in
    /// per mille of a day of need ([`worth::night_ties`], D61).
    ties: u64,
    /// What its effort cost it over the day, in per mille of a day of
    /// need ([`worth::toil_of`], D61).
    toil: u64,
}

/// The most places a body keeps in its notes of the nights (D53, amended
/// 23 November 2026): the least lived forgotten first.
const LIVED_MAX: usize = 8;

/// The way a body came (D53, amended 25 November 2026, the project lead:
/// "the way home is the way it came"): a point of its walk kept each time
/// it stands this many tiles from the last one kept.
const TRAIL_STEP_TILES: i64 = 16;

/// The most points of the way it came a body keeps, the quick memory of
/// its trip (amended 25 November 2026, the lead's "mémoire rapide du
/// voyage"): 1,024 points of eight bytes, 8 KiB a body away at most,
/// some sixteen thousand tiles of way. Past it, the points whose
/// neighbours see each other along a clear line are let go first
/// ([`thin_way`]), never one whose loss would send the way home
/// across water or rock.
const TRAIL_MAX: usize = 1024;

/// The way a body walked between its home and the home it left last (D53,
/// amended 30 November 2026; the project lead: "On se souvient du chemin
/// pour aller à tel endroit… si on se souvient du chemin plutôt qu'autre
/// chose, ça sera suffisant"). Its own walk, never told: no way it did not
/// walk. One way a body, the last home it left: at most [`TRAIL_MAX`]
/// points while it walks it, a few dozen once kept coarse.
#[derive(Debug, Clone, PartialEq, Eq)]
struct HomeWays {
    /// The way it came from the home it left last, kept as
    /// [`Mind::trail`] is, from that home, while it walks to its new one;
    /// standing there, kept coarse ([`coarse_way`]) and no longer walked.
    /// Its home going back there, it is the way it came
    /// ([`Mind::swap_trails`]).
    left: Vec<Pos>,
    /// The home that way started from.
    left_home: Pos,
    /// Whether it still walks that way: until it stands at its new home.
    open: bool,
    /// Whether [`Mind::trail`] is a way it walked between its home and the
    /// home it left, not the way of an outing: walked from its start, not
    /// after a straight walk stopped short ([`set_off`]).
    remembered: bool,
}

impl HomeWays {
    /// None walked yet, its home `home`.
    fn at(home: Pos) -> Self {
        Self {
            left: Vec::new(),
            left_home: home,
            open: false,
            remembered: false,
        }
    }
}

/// What a body believes of each kind's season (see the `impl`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Seasons {
    /// By kind, in kind order: what a plant of it bore when last seen or
    /// told (`None`: seen bearing nothing), and the day of that.
    kinds: Vec<(u16, Option<Bears>, u32)>,
    /// How many crops it saw or was told come on: a kind seen bearing
    /// after it was seen bearing nothing, or a new crop of it.
    comings: u32,
    /// The changes of belief not yet told as news (a measure): the kind,
    /// whether it now believes it bearing, whether it was told.
    noted: Vec<(u16, bool, bool)>,
}

/// What a body believes of each kind's season (no telepathy, amended 1
/// December 2026): what it last saw a plant of the kind bear, in its sight
/// (one sees fruit on a bush, or none), or what it was last told one bore
/// at the fire; never the calendar. Away, it believes what it last saw.
impl Seasons {
    /// What it believes `kind` bears now.
    fn now(&self, kind: u16) -> Option<Bears> {
        self.kinds
            .binary_search_by_key(&kind, |k| k.0)
            .ok()
            .and_then(|i| self.kinds[i].1)
    }

    /// What it learnt of `kind` after `day`, if anything: the kind, what
    /// it bears (`None`: bearing nothing), the day.
    fn since(&self, kind: u16, day: u32) -> Option<(u16, Option<Bears>, u32)> {
        self.kinds
            .binary_search_by_key(&kind, |k| k.0)
            .ok()
            .map(|i| self.kinds[i])
            .filter(|k| k.2 > day)
    }

    /// Whether it believes anything bearing, or knows no kind at all.
    fn any_or_none(&self) -> bool {
        self.kinds.is_empty() || self.kinds.iter().any(|k| k.1.is_some())
    }

    /// It saw (or, `told`, was told) on `day` a plant of `kind` bearing
    /// `bears`. A tale older than what it holds changes nothing.
    fn learn(&mut self, kind: u16, bears: Option<Bears>, day: u32, told: bool) {
        match self.kinds.binary_search_by_key(&kind, |k| k.0) {
            Ok(i) => {
                let (_, old, held_day) = self.kinds[i];
                if told && day < held_day {
                    return;
                }
                let came =
                    bears.is_some_and(|b| old.is_none_or(|o| (o.crop, o.year) != (b.crop, b.year)));
                if came {
                    self.comings = self.comings.wrapping_add(1);
                }
                if came || (old.is_some() && bears.is_none()) {
                    self.noted.push((kind, bears.is_some(), told));
                }
                self.kinds[i] = (kind, bears, day.max(held_day));
            }
            Err(i) => {
                if bears.is_some() {
                    self.comings = self.comings.wrapping_add(1);
                }
                self.kinds.insert(i, (kind, bears, day));
            }
        }
    }
}

/// The land a body found bare around its camp (D53, amended 25 November
/// 2026; the project lead: "Hier j'ai fait le tour près du camp et il n'y
/// avait rien, alors aujourd'hui je vais directement plus loin"): for
/// each of the eight directions of its look-out spiral, how far out from
/// the camp, in tiles on the longer axis, a leg looked for food and found
/// nothing worth going to. Held for this camp while no crop comes on that
/// the body saw or was told of ([`Seasons::comings`], amended 1 December
/// 2026: before, any crop of the world): what bears again may be there
/// again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bare {
    /// The camp it was found around.
    home: Pos,
    /// [`Seasons::comings`] when it was found.
    comings: u32,
    /// By direction ([`DIRECTIONS`]), the tiles out known bare.
    tiles: [u32; 8],
}

impl Bare {
    /// Nothing known bare around `home`, with `comings` crops come on.
    fn fresh(home: Pos, comings: u32) -> Self {
        Bare {
            home,
            comings,
            tiles: [0; 8],
        }
    }

    /// Forgotten when the camp is another, or a crop came on since.
    fn fade(&mut self, home: Pos, comings: u32) {
        if self.home != home || self.comings != comings {
            *self = Bare::fresh(home, comings);
        }
    }

    /// Whether `at` lies in the land known bare around the camp.
    fn holds(&self, at: Pos) -> bool {
        let (dx, dy) = (at.x - self.home.x, at.y - self.home.y);
        if (dx, dy) == (0, 0) {
            return self.tiles.iter().all(|&t| t > 0);
        }
        let out = u32::try_from(dx.abs().max(dy.abs())).unwrap_or(u32::MAX);
        out <= self.tiles[octant(dx, dy)]
    }

    /// Whether anything is known bare.
    fn any(&self) -> bool {
        self.tiles.iter().any(|&t| t > 0)
    }
}

/// A leg of the look-out spiral looking for food: its direction, how far
/// out from the camp it goes, in tiles on the longer axis, and its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Leg {
    dir: u8,
    out: u32,
    to: Pos,
}

/// What a body away from its camp chose (D53, D56, amended 25 November
/// 2026): at the point of no return, or on a morning it woke away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TripChoice {
    /// It goes home.
    Home,
    /// It stays out where it sees food: it gathers and sleeps there.
    Stay,
    /// It goes on with its trip, and sleeps out.
    On,
}

/// When a body made a [`TripChoice`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TripWhen {
    /// The walk home would take the rest of the day's light.
    NoReturn,
    /// A morning it woke away from its camp.
    Morning,
}

/// What a body perceives of how it fares, each in its own gauge's unit
/// and all counted alike, per mille of a day of that need (D50, D53,
/// amended 24 November 2026; the lead: the home must end at the optimal
/// place, for good, whatever comes to count later). **A new perception
/// plugs in here**: a variant (fear, sight, warmth kept), what a place
/// gives of it noted in [`DayAct::gains`] where it is given, what the
/// body suffered of it at night in [`Night::losses`]; [`fare`] sums every
/// sense and the home's choice reads nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sense {
    /// Food: what was gathered there, in per mille of a day's need; at
    /// night the hunger left (a hunger point is a hundredth of a day).
    Food,
    /// Water: what was drunk there, the thirst since the last drink in per
    /// mille of a day; at night the thirst left.
    Water,
    /// Warmth: nothing gives it yet; at dawn the cold the night left.
    Warmth,
    /// Company (D53, amended 24 November 2026): a need of the body felt
    /// only at night at the fire, where anyone present counts, family no
    /// more than others ([`crate::content::Company`]). Nothing gives it by
    /// day; at dawn what too few at its fire left it lacking, its whole
    /// need at no fire. It grades places, and orders nothing.
    Company,
}

/// How many [`Sense`]s.
const SENSES: usize = 4;

/// How a sense got by day reaches a place one lives at (D53, amended 24
/// November 2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// Every place that gave it adds up, a day at most: food, from the
    /// groves around.
    All,
    /// The best place that gave it: water, drunk at one place.
    Best,
}

impl Sense {
    /// Every sense, in its order.
    const ALL: [Sense; SENSES] = [Sense::Food, Sense::Water, Sense::Warmth, Sense::Company];

    /// Whether it enters a place's grade (D53, amended 24 November 2026):
    /// the cold does not, while nothing gives warmth (no fire, no shelter):
    /// it is the same everywhere and would only bring the season into the
    /// grade (the project lead: "kif-kif"). A sense given by a gesture
    /// later (fire, shelter) comes back by its line here.
    fn graded(self) -> bool {
        !matches!(self, Sense::Warmth)
    }

    /// How what it gives by day reaches a place one lives at; `None`: it is
    /// felt at night where one sleeps (the cold, the company). A new sense
    /// adds its line here.
    fn reach(self) -> Option<Reach> {
        match self {
            Sense::Food => Some(Reach::All),
            Sense::Water => Some(Reach::Best),
            Sense::Warmth | Sense::Company => None,
        }
    }
}

/// A place in a body's notebook (D50 and D53, amended 23 and 24 November
/// 2026), as its own body lived it in one season, summed and faded day by
/// day of that season, a night or a day counting a thousand: a place it
/// slept or drank at, of `place_tiles`, or a grove it gathered in, of
/// `trials.grove_tiles`. Each holds only what was done there: the night's
/// losses where it slept, what it drank where it drank, what it gathered
/// where it gathered. A place has a note for each season it was lived in
/// (amended 24 November 2026: "là-bas, les hivers étaient ainsi"): a note
/// fades only on the days of its season, so last winter's notes wait for
/// the next winter, and a home is judged against the same season
/// elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Lived {
    /// The place, on its own grid.
    place: PlaceKey,
    /// A grove (`trials.grove_tiles`) rather than a place (`place_tiles`).
    grove: bool,
    /// The season of these notes, 0 (spring) to 3 (winter).
    season: u8,
    /// The greatest surprise lived there in this season (amended 24
    /// November 2026), in per mille of a day of need: a day it gathered
    /// there clearly more than the camp-mates who stayed near home the
    /// same day. Before 30
    /// November 2026 the days of surprise were counted too, unfaded, and
    /// opened the place as a home; now its days lived do ([`lived_best`]).
    surprise_max: u64,
    /// The nights slept there, faded.
    nights: u64,
    /// The days it drank or gathered there without sleeping there, faded.
    days: u64,
    /// What the place gave, by [`Sense`].
    gains: [u64; SENSES],
    /// What its nights there left it lacking, by [`Sense`].
    losses: [u64; SENSES],
    /// What its days ending there cost in walking, in per mille of a day's
    /// food.
    walk: u64,
    /// What walking there from home and back cost, in per mille of a day's
    /// food: what living there would have saved.
    saved: u64,
}

impl Lived {
    /// The nights and days lived there, faded.
    fn lived(&self) -> u64 {
        self.nights + self.days
    }

    /// A day's share of `sum`.
    fn per_day(&self, sum: u64) -> u64 {
        sum / self.lived().max(1)
    }

    /// A night's share of `sum`.
    fn per_night(&self, sum: u64) -> u64 {
        sum / self.nights.max(1)
    }
}

/// A body's days summed and faded (amended 24 November 2026, the push):
/// its recent days, or its usual days of one season. Each value a day's,
/// summed in thousandths as the notes are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Usual {
    /// Food gathered, per mille of a day of need.
    gathered: u64,
    /// Tiles walked, less the walks to drink.
    tiles: u64,
    /// Tiles walked from home to its nearest drink of the day.
    drink: u64,
    /// Hunger and thirst left at nightfall, per mille of a day of need.
    nights: u64,
    /// The days, faded.
    weight: u64,
}

impl Usual {
    /// Every value fades by `keep` per mille.
    fn fade(&mut self, keep: u32) {
        let keep = u64::from(keep);
        for v in [
            &mut self.gathered,
            &mut self.tiles,
            &mut self.drink,
            &mut self.nights,
            &mut self.weight,
        ] {
            *v = *v * keep / 1000;
        }
    }

    /// One more day.
    fn add(&mut self, day: &Usual) {
        self.gathered += day.gathered * 1000;
        self.tiles += day.tiles * 1000;
        self.drink += day.drink * 1000;
        self.nights += day.nights * 1000;
        self.weight += 1000;
    }

    /// A day's mean of `sum`, signed for the comparison.
    fn mean(&self, sum: u64) -> i128 {
        i128::from(sum) / i128::from(self.weight.max(1))
    }
}

/// The push (amended 24 November 2026; the synthesis: "ici, ça ne va
/// plus"): how much worse its recent days are than its usual days of the
/// season, in per mille of a day of need, never under 0. Three
/// perceptions of its own body, each in a day's need: the longer walks for
/// the same harvest (the tiles it walked lately beyond what its usual
/// yield a tile would have asked for what it gathered), the longer walks
/// to drink (there and back), both at what walking costs it ([`Walk`]);
/// and the hunger and thirst left at nightfall beyond the usual. Nothing
/// said with no usual days yet.
fn push_of(recent: &Usual, usual: &Usual, walk: Walk) -> u64 {
    if recent.weight == 0 || usual.weight == 0 {
        return 0;
    }
    let cost = |tiles: i128| {
        let c = i128::from(
            walk.round_trip(u64::try_from(tiles.unsigned_abs()).unwrap_or(u64::MAX)) / 2,
        );
        if tiles < 0 { -c } else { c }
    };
    let (u_g, u_t) = (usual.mean(usual.gathered), usual.mean(usual.tiles));
    let harvest = if u_g > 0 {
        recent.mean(recent.tiles) - recent.mean(recent.gathered) * u_t / u_g
    } else {
        0
    };
    let drink = (recent.mean(recent.drink) - usual.mean(usual.drink)) * 2;
    let nights = recent.mean(recent.nights) - usual.mean(usual.nights);
    u64::try_from((cost(harvest) + cost(drink) + nights).max(0)).unwrap_or(u64::MAX)
}

/// What a mind keeps of its drinks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Drinks {
    /// The fewest tiles from home it had walked when it drank today.
    from_home: Option<u64>,
    /// The same, of its last day closed: `None` when it did not drink.
    last_from_home: Option<u64>,
    /// Where its thirst first called it since its last drink (D57,
    /// amended 29 November 2026): what tells a walk thirst cost from a
    /// drink where it stood ([`problems::thirst_called`]).
    called_at: Option<Pos>,
    /// The drinks it took at a bank its last days, and the days, both
    /// faded as its notes and in thousandths (D53, amended 29 November
    /// 2026): the trips to water a day really asks of it.
    at_banks: (u64, u64),
}

/// A body's last day as it lay down (amended 24 November 2026, the
/// surprise): what it gathered, and where it gathered most, for the fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Yesterday {
    /// The day that closed.
    day: u32,
    /// Food gathered over the day, per mille of a day of its need.
    gathered: u64,
    /// The grove where it gathered most, what it gathered there (per
    /// mille), the place of `place_tiles` where it gathered last there,
    /// and what walking there from home and back cost: `None` when it
    /// gathered nothing.
    grove: Option<(PlaceKey, u64, PlaceKey, u64)>,
    /// That grove lies near its home (within a grove's side of it), or
    /// it gathered nothing: it stayed near home.
    near: bool,
}

/// The food a place counts for at most, in per mille of a day of need
/// (D53, amended 30 November 2026; the project lead: "la nourriture
/// compte jusqu'au besoin, pas au-delà"): a day's need. A place that feeds
/// the body fully scores as a richer one on food; water, company and
/// family decide between them.
const FOOD_CAP_PERMILLE: u64 = 1000;

/// What walking costs a body, as it felt it at its last nightfall (D53,
/// amended 24 November 2026): its energy, and its time, "an hour walking
/// is an hour not gathering".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Walk {
    /// A thousand tiles' energy, in per mille of a day of need.
    kilotile: u64,
    /// The tiles it walks through a day's light; none felt yet, the time
    /// costs nothing.
    day_tiles: u64,
    /// What a day of light is worth to it: what it gathers in one, in per
    /// mille of a day of need.
    day_worth: u64,
    /// The trips to water a day asks of it, in thousandths (D53, amended
    /// 29 November 2026): the drinks it really takes at a bank a day.
    /// `None`: one round trip, as before (the content's
    /// `moving.water_trips` off, or no day lived yet).
    water_trips: Option<u64>,
    /// The most food a day of a place counts for, in per mille of a day
    /// of need (amended 30 November 2026): a day's need, nothing more
    /// ([`FOOD_CAP_PERMILLE`]). `None`: no ceiling (the tests of the
    /// grade's other parts).
    food_cap: Option<u64>,
}

impl Walk {
    /// What walking `tiles` there and back costs, in per mille of a day of
    /// need: the energy, and the share of the day's light it takes valued
    /// at what the body gathers in a day.
    fn round_trip(self, tiles: u64) -> u64 {
        let both = tiles.saturating_mul(2);
        let energy = both.saturating_mul(self.kilotile) / 1000;
        let time = both
            .saturating_mul(self.day_worth)
            .checked_div(self.day_tiles)
            .unwrap_or(0);
        energy.saturating_add(time)
    }
}

/// What a body did at a place in its day, noted at the next dawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DayAct {
    /// The place, on its own grid.
    place: PlaceKey,
    /// A grove rather than a place.
    grove: bool,
    /// The place of `place_tiles` where it last did it (in a grove, where
    /// it gathered last): what it can tell at the fire.
    spot: PlaceKey,
    /// The least that walking there from home and back cost that day, in
    /// per mille of a day's food.
    saved: u64,
    /// What it got there, by [`Sense`].
    gains: [u64; SENSES],
    /// The drinks it took there at a bank.
    banks: u64,
}

/// A night to note at the next dawn, where the body lies.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Night {
    /// What it lacked, by [`Sense`]: hunger and thirst at nightfall, the
    /// cold at dawn.
    losses: [u64; SENSES],
    /// What the day's walking cost, in per mille of a day's food.
    walk: u64,
    /// What it did that day, place by place.
    day: Vec<DayAct>,
}

impl Day {
    /// A day of distress: any of its marks.
    fn distress(self) -> bool {
        self.thin || self.thirsty || self.cold || self.hungry || self.bare
    }
}

/// What a mind's last days gave (D50): what the judge compares and what
/// the camp-mates look at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Lately {
    /// Gathered a day, in kilojoules.
    pub kj_per_day: u64,
    /// Days ended thin.
    pub thin_days: u32,
    /// Days ended thirsty.
    pub thirsty_days: u32,
    /// Days whose night before was cold.
    pub cold_days: u32,
    /// Days of distress of any kind (thin, thirsty, cold, hungry, bare).
    pub distress_days: u32,
    /// What its company and its family lacked it a night, in per mille
    /// of a day of need (D61).
    pub ties_per_day: u64,
    /// What its effort cost it a day, in per mille of a day of need (D61).
    pub toil_per_day: u64,
}

impl Lately {
    /// The judge's verdict (D50 b): nothing worsened and one thing
    /// improved, over gathered a day, thin days, thirsty days and cold
    /// days.
    #[must_use]
    pub fn better_than(&self, before: &Self) -> bool {
        let worse = self.kj_per_day < before.kj_per_day
            || self.thin_days > before.thin_days
            || self.thirsty_days > before.thirsty_days
            || self.cold_days > before.cold_days;
        let better = self.kj_per_day > before.kj_per_day
            || self.thin_days < before.thin_days
            || self.thirsty_days < before.thirsty_days
            || self.cold_days < before.cold_days;
        !worse && better
    }

    /// These counts of `from` days carried to `to` days, as the heard
    /// days are ([`HeardDays::mean`]); the gathered a day kept.
    #[must_use]
    fn scaled(self, from: u32, to: u32) -> Self {
        if from == to || from == 0 {
            return self;
        }
        let per = |n: u32| n.saturating_mul(to) / from;
        Self {
            kj_per_day: self.kj_per_day,
            thin_days: per(self.thin_days),
            thirsty_days: per(self.thirsty_days),
            cold_days: per(self.cold_days),
            distress_days: per(self.distress_days),
            ties_per_day: self.ties_per_day,
            toil_per_day: self.toil_per_day,
        }
    }

    /// How well it fared, the greater the better: the fewest days of
    /// distress, gathered a day breaking ties.
    #[must_use]
    pub fn fared(&self) -> (std::cmp::Reverse<u32>, u64) {
        (std::cmp::Reverse(self.distress_days), self.kj_per_day)
    }
}

/// One evening's review and questions at a fire (D56, PR 1 ter).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EveningReview {
    /// Companions a caller called first, by name.
    pub named: u32,
    /// Companions set aside ("not with us tomorrow").
    pub aside: u32,
    /// Calls one set aside would have joined, refused.
    pub refused: u32,
    /// Joins weighed by a reputation: the call of whom one believes best
    /// at gathering taken first.
    pub weighed: u32,
    /// Questions asked ("where is food?").
    pub asked: u32,
    /// Of them, answered with a place.
    pub answered: u32,
    /// Those who said nothing because they carry their stock and a day's
    /// need (a measure of the « nothing » days).
    pub stocked: u32,
    /// Those who said nothing knowing no place bearing now.
    pub no_place: u32,
    /// Those who said nothing, every place they weighed taken whole.
    pub all_taken: u32,
}

/// A follower joined its caller's group (D56, PR 1 ter).
pub const FOLLOW_JOINED: u8 = 0;
/// A follower went where the one it asked answered.
pub const FOLLOW_ASKED: u8 = 1;
/// A follower went to a place another found and told.
pub const FOLLOW_TOLD: u8 = 2;

/// A step of a passage (D53, amended 26 November 2026), for the measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassageStep {
    /// Its first walk of the day barred by water (told with the passages
    /// on or off).
    WaterDay,
    /// It stood, the first time that day, on a place of its notebook that
    /// a straight walk from its camp could not reach, water or rock in the
    /// way (told with the passages on or off).
    Beyond,
    /// It found a passage to the place, standing on it.
    Found,
    /// It told the passage at the fire.
    Told,
    /// It heard the passage at the fire and holds it now; `lifted`: a
    /// mark of seen, not reached it held there was lifted.
    Heard {
        /// A mark lifted.
        lifted: bool,
    },
    /// It began a walk through the passage: once a place and a day, a
    /// walk taken up again after a drink or a meal the same walk.
    Begun,
    /// It stood on the place at the end of a walk through the passage,
    /// the place lying `milliminutes` of its walk from its home in a
    /// straight line.
    Arrived {
        /// Thousandths of a game minute.
        milliminutes: u64,
    },
    /// A walk through the passage barred by water or rock: the passage
    /// dropped; `heard`: it had it from another.
    Failed {
        /// Heard, not its own.
        heard: bool,
    },
}

/// What the brain tells of its trials (D50), drained with
/// [`Brains::news`] after each turn: the vivarium's chronicle reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum News {
    /// `body` changed what it believes of `kind`'s season (no telepathy,
    /// amended 1 December 2026): now bearing (`on`) or bearing nothing,
    /// by seeing a plant of it or `told` at the fire; `after` ticks since
    /// the world's crop of it came on or ended, if the belief is now true.
    SeasonLearnt {
        /// Who.
        body: BodyId,
        /// The kind.
        kind: u16,
        /// Believed bearing now.
        on: bool,
        /// Told, else seen.
        told: bool,
        /// The ticks since the truth it learnt, if true.
        after: Option<u64>,
        /// The tick.
        at: u64,
    },
    /// `body` learnt its spouse `dead` died (D49, amended 1 December
    /// 2026: no telepathy), `after` ticks after the death: `told` at the
    /// fire by one who found the body, else by seeing the body lying.
    Widowed {
        /// Who.
        body: BodyId,
        /// Its spouse, dead.
        dead: BodyId,
        /// Told, else seen.
        told: bool,
        /// The ticks since the death.
        after: u64,
        /// The tick.
        at: u64,
    },
    /// `body` put down `kj` of food at its hearth's reserve at `camp`
    /// (D58).
    PutDown {
        /// Who.
        body: BodyId,
        /// The heap.
        item: ItemId,
        /// The hearth: its camp.
        camp: Pos,
        /// Kilojoules put down.
        kj: u64,
        /// The tick.
        at: u64,
    },
    /// `body` ate `kj` from the reserve of its hearth at `camp` (D58).
    AteAtHearth {
        /// Who.
        body: BodyId,
        /// The hearth: its camp.
        camp: Pos,
        /// Kilojoules eaten.
        kj: u64,
        /// The tick.
        at: u64,
    },
    /// The hunger bar (D58, amended 25 November 2026): `body`, hungry
    /// with little of its fat reserve left, ate its hearth's food: what
    /// it carried for its hearth, on the way (`reserve` false), or from
    /// the reserve despite the young (`reserve` true). `starving`: under
    /// `starving_fat_percent`; otherwise very hungry, its will not keeping
    /// it.
    HungerBar {
        /// Who.
        body: BodyId,
        /// Starving, or only very hungry.
        starving: bool,
        /// From the reserve despite the young, or what it carried for its
        /// hearth.
        reserve: bool,
        /// The tick.
        at: u64,
    },
    /// `kj` of the reserve of the hearth at `camp` spoiled (D58).
    SpoiledAtHearth {
        /// The hearth: its camp.
        camp: Pos,
        /// Kilojoules lost.
        kj: u64,
        /// The tick.
        at: u64,
    },
    /// At dawn `body` saw its hearth's reserve hold `reserve_kj` and will
    /// gather beyond its own store for its hearth (D58): `seen_kj` for its
    /// own it saw hungry, `cared_kj` by its care for the young's coming
    /// days; it gathers the greater.
    SawHearth {
        /// Who.
        body: BodyId,
        /// The hearth: its camp.
        camp: Pos,
        /// What the reserve held.
        reserve_kj: u64,
        /// For its own seen hungry, less the reserve.
        seen_kj: u64,
        /// By its care for the young's uncovered coming days.
        cared_kj: u64,
        /// The tick.
        at: u64,
    },
    /// `body` felt at nightfall that it should live at `to` (D56, amended
    /// 24 November 2026: a move is a consequence): a place where it lived
    /// surprises, `gain` better a day than its home season against
    /// season; pushed by `push` (per mille of a day: its recent days
    /// against its usual ones), or not pushed but `huge` (its greatest
    /// surprise there `surprise`). It calls the move at the dawn's fire.
    MoveFelt {
        /// Who.
        body: BodyId,
        /// The home it would live at.
        to: Pos,
        /// Its gain a day there, per mille of a day of need.
        gain: i64,
        /// The push it felt, per mille of a day of need.
        push: u64,
        /// Its greatest surprise there, per mille of a day of need.
        surprise: u64,
        /// Not pushed: the surprise alone was huge.
        huge: bool,
        /// The tick.
        at: u64,
    },
    /// `body` lived a surprise at the grove `place` on `day` (amended 24
    /// November 2026): it gathered there `gain` (per mille of a day of
    /// need) more than the camp-mates who stayed near home gathered that
    /// day, as heard at the fire; told there. `spouse`: its spouse at the
    /// fire, who hears it as any listener (no telepathy, amended 1 December
    /// 2026: before, its notes took the day as lived).
    Surprised {
        /// Who.
        body: BodyId,
        /// The grove.
        place: PlaceKey,
        /// How much more than the stayers, per mille of a day of need.
        gain: u64,
        /// The stayers it was compared with.
        stayers: u32,
        /// What they gathered that day, their mean, per mille of a day of
        /// need.
        stayers_gathered: u64,
        /// Its spouse at the fire, who took the day.
        spouse: Option<BodyId>,
        /// The day lived.
        day: u32,
        /// The tick.
        at: u64,
    },
    /// `body` heard `from` tell a surprise at the fire and goes to see
    /// `place` today (amended 24 November 2026): a day of gathering
    /// there, its own day to judge by.
    GoSee {
        /// Who.
        body: BodyId,
        /// The place it goes to.
        place: PlaceKey,
        /// Who told the surprise.
        from: BodyId,
        /// The tick.
        at: u64,
    },
    /// `caller` called at the fire of `camp` "I go to live at `to`, who
    /// comes?" (D56, amended 24 November 2026), telling `gain`; each who
    /// spoke after it weighed it at its own balance.
    MoveCalled {
        /// Who called.
        caller: BodyId,
        /// The fire.
        camp: Pos,
        /// The new home.
        to: Pos,
        /// How much better it fares there by its own notes, in per mille
        /// of a day of need.
        gain: i64,
        /// How it fared at its old home by its notes (`fare`).
        home_fare: Option<i64>,
        /// Each listener who weighed it, in the order they spoke.
        weighed: Vec<Weighed>,
        /// Each present grown who did not weigh it, and why.
        unheard: Vec<(BodyId, Unheard)>,
        /// Who first called it, when `caller` is a spouse telling a call
        /// it kept (D56, amended 24 November 2026).
        from: Option<BodyId>,
        /// The caller's own weighing after its spouse said no (D56,
        /// amended 24 November 2026): not joined, it stayed with its
        /// spouse and keeps the call.
        own: Option<Weighed>,
        /// When.
        at: u64,
    },
    /// `body`, tired on a walk or at its gathering, sat to rest `minutes`
    /// game minutes: rest and effort cost it less so than going on as
    /// tired as it is (D61).
    Rested {
        /// Who.
        body: BodyId,
        /// How long it means to rest, in game minutes.
        minutes: u32,
        /// Its short fatigue when it sat, 0 to 100.
        short: u32,
        /// Its deep fatigue when it sat, 0 to 100.
        deep: u32,
        /// Sat from gathering, else from a walk.
        gathering: bool,
        /// The effort it had left, in game minutes rested.
        walk_minutes: u32,
        /// How far from its home it sat, in tiles.
        home_tiles: u32,
        /// When.
        at: u64,
    },
    /// `body` set off to gather at a place chosen fresh, `tiles` away,
    /// where an hour of the best plant it saw gave `kj_per_hour` (D50):
    /// what it hoped from the trip, as it remembered.
    SetOff {
        /// Who.
        body: BodyId,
        /// How far, in tiles.
        tiles: u32,
        /// What an hour of the best plant it saw there gave, in kJ.
        kj_per_hour: u64,
        /// When.
        at: u64,
    },
    /// `body` got up from its rest after `minutes` game minutes sat
    /// (D61): its rest over, asleep, the night, or a rest no longer worth
    /// it.
    Stood {
        /// Who.
        body: BodyId,
        /// How long it sat, in game minutes.
        minutes: u32,
        /// When.
        at: u64,
    },
    /// `body`, away from its camp, chose (D53, D56, amended 25 November
    /// 2026): at its point of no return or on a morning away, `tiles`
    /// from its camp in a straight line, `nights` slept out on its trip.
    Turned {
        /// Who.
        body: BodyId,
        /// What it chose.
        choice: TripChoice,
        /// When it chose.
        when: TripWhen,
        /// Hungry, and seeing food around it.
        hungry: bool,
        /// Seeing food around it.
        sees_food: bool,
        /// How far from its camp, in tiles.
        tiles: u32,
        /// The nights its trip held already.
        nights: u32,
        /// What staying out was worth against going home, in per mille
        /// of a day of need (D61): 0 with the frame off.
        balance: i64,
        /// The fatigue it felt, 0 to 100 (D61).
        felt: u32,
        /// The chance it had of not going home, in per cent, after the
        /// frame (D61).
        chance: u32,
        /// When.
        at: u64,
    },
    /// `body` set off to live at `to`, farther than a day's walk, `tiles`
    /// away, carrying `load_kj`: it holds the goal (D56, amended 24
    /// November 2026).
    GoalSet {
        /// Who.
        body: BodyId,
        /// What for.
        to: GoalTo,
        /// How far, in tiles.
        tiles: u32,
        /// What it carried, in kilojoules.
        load_kj: u64,
        /// When.
        at: u64,
    },
    /// `body`'s goal set on `set_day` ended, and how.
    GoalEnded {
        /// Who.
        body: BodyId,
        /// What it was for.
        to: GoalTo,
        /// How it ended.
        end: GoalEnd,
        /// The day it was set.
        set_day: u32,
        /// When.
        at: u64,
    },
    /// `body`'s night (D53, amended 24 November 2026): `others` at its
    /// fire the night of `day`, 0 at no fire; its sociability.
    Company {
        /// Who.
        body: BodyId,
        /// The day the night closed.
        day: u32,
        /// Others at its fire.
        others: u32,
        /// Its sociability, 0 to 100.
        sociable: u8,
    },
    /// `body` marked `place` seen, not reached (D53, amended 24 November
    /// 2026): its own walk there was barred, or `heard` at the fire.
    Barred {
        /// Who.
        body: BodyId,
        /// The place.
        place: PlaceKey,
        /// What barred its own walk; `None` when heard at the fire.
        cause: Option<Blockage>,
        /// When.
        at: u64,
    },
    /// `body`'s mark on `place` cleared: it stood on it itself (the way
    /// is not told: a mate who stood there does not clear it).
    Reached {
        /// Who.
        body: BodyId,
        /// The place.
        place: PlaceKey,
        /// When.
        at: u64,
    },
    /// `body` set off to its home, `tiles` away, by the way it walked
    /// between that home and the home it left (D53, amended 30 November
    /// 2026): a measure.
    WayRemembered {
        /// Who.
        body: BodyId,
        /// How far, in tiles.
        tiles: u32,
        /// When.
        at: u64,
    },
    /// `body`, walking home in the dark, came to where it thought its camp
    /// was and did not see it, `tiles` from it (1 December 2026): it lies
    /// down there. A measure.
    LostInTheDark {
        /// Who.
        body: BodyId,
        /// How far from its camp, in tiles.
        tiles: u32,
        /// The light it set off home in (`memory::LIGHTS`).
        light: u8,
        /// It held a belief of getting lost in the dark (1 December 2026).
        holds: bool,
        /// When.
        at: u64,
    },
    /// `body` set off home, `tiles` from its camp, in the light it saw
    /// (`memory::LIGHTS`, 1 December 2026); `holds`, it held a belief of
    /// getting lost in the dark. Told only when getting lost is learnt. A
    /// measure.
    HomeSetOff {
        /// Who.
        body: BodyId,
        /// How far from its camp, in tiles.
        tiles: u32,
        /// The light it set off in.
        light: u8,
        /// It held a belief of getting lost in the dark.
        holds: bool,
        /// When.
        at: u64,
    },
    /// `body`'s walk to its home, `tiles` away, stopped short with no way
    /// left it knows (D53, amended 30 November 2026): what stopped it,
    /// water or rock seen ahead or none; `remembered`, it had walked by
    /// the way it walked between its homes. It tries again at the next
    /// change. A measure.
    HomeWalkStopped {
        /// Who.
        body: BodyId,
        /// How far, in tiles.
        tiles: u32,
        /// What stopped it.
        cause: Option<Blockage>,
        /// Whether it had walked by the way it remembered.
        remembered: bool,
        /// When.
        at: u64,
    },
    /// A step of a passage, or of the water's barring it answers (D53,
    /// amended 26 November 2026): a measure.
    Passage {
        /// Who.
        body: BodyId,
        /// The place concerned; for [`PassageStep::WaterDay`], the tile
        /// the body stood on.
        place: PlaceKey,
        /// What happened.
        step: PassageStep,
        /// When.
        at: u64,
    },
    /// `body` started a trial: `way` moved from `before` to `after`.
    Trying {
        /// Who.
        body: BodyId,
        /// The way moved.
        way: Way,
        /// Its ways before the step.
        before: Ways,
        /// Its ways after it.
        after: Ways,
        /// Whether the step was a kept way heard at the fire (D55), or
        /// its own draw.
        heard: bool,
        /// The tick.
        at: u64,
    },
    /// The world has judged `body`'s trial of `way`: kept, or reverted.
    Tried {
        /// Who.
        body: BodyId,
        /// The way tried.
        way: Way,
        /// Kept (it gathered more a day, thin no more often) or reverted.
        kept: bool,
        /// Judged against this many days heard at the fire of camp-mates
        /// who changed nothing (D50, amended); 0: against its own days
        /// before.
        heard_days: u32,
        /// Over this many nights.
        heard_nights: u32,
        /// A home's trial: the old home's grade and the new one's, by its
        /// notes, on which it was judged (D50, amended 24 November 2026).
        grades: Option<(i64, i64)>,
        /// What its effort and its nights lacked it a day more over the
        /// trial than before, per mille of a day of need (D61).
        lost: i64,
        /// That loss turned the verdict its days alone gave (D61).
        turned: bool,
        /// The tick.
        at: u64,
    },
    /// `body`'s trial of its hands ended unjudged (D57, amended 25
    /// November 2026: "I could not try" is not "it did not work"): in its
    /// days no gesture its hands did not know could be begun, nothing new
    /// being within its reach. No lesson, no will moved, no failure.
    Untried {
        /// Who.
        body: BodyId,
        /// The tick.
        at: u64,
    },
    /// A step of an objective of `body` (D60): born, another means
    /// taken, interrupted, resumed, ended. Told on change only.
    Objective {
        /// Who.
        body: BodyId,
        /// The objective: its number in its mind's life.
        id: u32,
        /// What happened of it.
        step: ObjectiveStep,
        /// The tick.
        at: u64,
    },
    /// The felt things `body` had on `day` at a thought that answered
    /// them by nothing (D60): borne, or with no means found. Told once a
    /// day at most, at its first thought of a later day.
    Unanswered {
        /// Who.
        body: BodyId,
        /// The day.
        day: u32,
        /// Thirsty, and not after water.
        thirst: bool,
        /// Hungry, and after neither food nor water.
        hunger: bool,
        /// Cold to the full: nothing in the world warms.
        cold: bool,
        /// The tick.
        at: u64,
    },
    /// A problem of `body` (D50, amended 26 November 2026): lived, or a
    /// trial of its hands begun from it, kept, given up or ended unjudged.
    Problem {
        /// Who.
        body: BodyId,
        /// The kind: its index in the content's `problems.kinds`.
        kind: u8,
        /// What happened of it.
        step: ProblemStep,
        /// The tick.
        at: u64,
    },
    /// `body`, in a trial of its hands, drew its first gesture at random
    /// (D57): `heard`, in a trial begun on a tale, which keeps a free hand
    /// when no gesture heard can be made there (amended 25 November 2026).
    Drew {
        /// Who.
        body: BodyId,
        /// The trial began on a tale heard.
        heard: bool,
        /// The tick.
        at: u64,
    },
    /// `body`, in a trial of its hands, saw `deed` give a thing for the
    /// first time in that trial (D57, amended 28 November 2026): a
    /// memory, not a deed its hands keep.
    DeedSeen {
        /// Who.
        body: BodyId,
        /// The deed.
        deed: Deed,
        /// The tick.
        at: u64,
    },
    /// `body`'s hands keep `deed` from now on (D57, amended 28 November
    /// 2026): it belongs to a chain that relieved a problem it lived.
    /// Said at its hands' next thought after the trial's end.
    DeedKept {
        /// Who.
        body: BodyId,
        /// The deed.
        deed: Deed,
        /// Kept as its own kept trial; else left by a trial not kept.
        own: bool,
        /// The kind of problem its trial was begun from, if any.
        problem: Option<u8>,
        /// For the measures only (D57, amended 29 November 2026): kept
        /// off the chain of the deed the written way names for that
        /// problem, by a judge that names none. Always false for a
        /// trial from no problem.
        superstition: bool,
        /// The tick.
        at: u64,
    },
    /// `body` did `deed` for what it gives on a thing that did not give
    /// it into its hands (D57, amended 28 November 2026: "told bark,
    /// here it gave no bark"): remembered of that thing.
    NotAsTold {
        /// Who.
        body: BodyId,
        /// The deed.
        deed: Deed,
        /// The tick.
        at: u64,
    },
    /// `body` laid `item` at its feet to free its hands for a gesture
    /// (D57, amended 28 November 2026).
    Laid {
        /// Who.
        body: BodyId,
        /// The thing laid.
        item: ItemId,
        /// The tick.
        at: u64,
    },
    /// `body` took up again `item` it had laid at its feet; `late`:
    /// after it had gone beyond its hands' sight of it.
    LaidBack {
        /// Who.
        body: BodyId,
        /// The thing.
        item: ItemId,
        /// It had left it behind meanwhile.
        late: bool,
        /// The tick.
        at: u64,
    },
    /// `body` went beyond its hands' sight of `item` it had laid at its
    /// feet: left behind, as any thing lying.
    LaidLeft {
        /// Who.
        body: BodyId,
        /// The thing.
        item: ItemId,
        /// The tick.
        at: u64,
    },
    /// `item` that `body` had laid at its feet lies there no more: taken
    /// by another (`by`), or eaten, spoiled or torn.
    LaidLost {
        /// Who laid it.
        body: BodyId,
        /// The thing.
        item: ItemId,
        /// Who carries it now, if anyone.
        by: Option<BodyId>,
        /// The tick.
        at: u64,
    },
    /// `body` let `item` it had laid at its feet be: it does not want it
    /// any more, or could not carry it with what it preferred.
    LaidLetBe {
        /// Who.
        body: BodyId,
        /// The thing.
        item: ItemId,
        /// The tick.
        at: u64,
    },
    /// `body` heard told `deeds` deeds of the hands and would have set
    /// out to try them, but it knows what each of them gives, and that
    /// it brought it nothing: no trial is begun (D57, amended 28
    /// November 2026: a known result is not tried again).
    TaleKnown {
        /// Who.
        body: BodyId,
        /// The deeds of the tale, all known.
        deeds: u32,
        /// The tick.
        at: u64,
    },
    /// `body` takes up again a deed whose result it knows and that
    /// brought it nothing, by the rare chance (D57, amended 28 November
    /// 2026: "one can take it up again later").
    TakenUpAgain {
        /// Who.
        body: BodyId,
        /// The deed.
        deed: Deed,
        /// As an aim, having heard it told; else drawn in a trial.
        heard: bool,
        /// The tick.
        at: u64,
    },
    /// `body`, drawing a gesture in a trial of its hands, set aside
    /// `deeds` different gestures the things at hand made plausible,
    /// because it remembers they gave nothing in its hands (D57, amended
    /// 27 November 2026), and `known` because it remembers the thing
    /// they give, which brought it nothing (amended 28 November 2026).
    Skipped {
        /// Who.
        body: BodyId,
        /// The gestures set aside at this draw as having given nothing.
        deeds: u32,
        /// Those set aside as giving a thing that brought it nothing.
        known: u32,
        /// The tick.
        at: u64,
    },
    /// `body` took up a thing of `tool` (a material's index in the
    /// content) as the tool a cut it knows or heard names (D57, amended
    /// 25 November 2026: "cut a birch with a flint" holds the flint).
    ToolTaken {
        /// Who.
        body: BodyId,
        /// The tool's material.
        tool: u16,
        /// The tick.
        at: u64,
    },
    /// At the fire of `camp`, `body` told `record` (D55).
    Told {
        /// Who.
        body: BodyId,
        /// The record.
        record: RecordId,
        /// The camp.
        camp: Pos,
        /// The day that closed.
        day: u32,
        /// The tick.
        at: u64,
    },
    /// At the fire, `body` had more to tell than its slots (D55, amended
    /// 1 December 2026): `waiting` things wait for its next evenings,
    /// `forgotten` grew stale untold and were let go.
    Untold {
        /// Who.
        body: BodyId,
        /// Things left to tell at its next fires.
        waiting: u32,
        /// Things let go untold.
        forgotten: u32,
        /// The tick.
        at: u64,
    },
    /// At the fire, `body` heard `record` from `from` and kept an access
    /// to it, with this credit (D55).
    Heard {
        /// Who.
        body: BodyId,
        /// The record.
        record: RecordId,
        /// Who told it.
        from: BodyId,
        /// Its credit in it, 1 to 100.
        credit: u8,
        /// The tick.
        at: u64,
    },
    /// `body` went to a place it had heard of from `from` and found none
    /// of the food told: the rumour is dispelled, and told tonight (D55).
    Dispelled {
        /// Who.
        body: BodyId,
        /// The place.
        place: PlaceKey,
        /// The record it believed.
        record: RecordId,
        /// Who had told it.
        from: BodyId,
        /// The tick.
        at: u64,
    },
    /// At the fire of `camp` (D56), `body` said what it will do on `day`.
    Decided {
        /// Who.
        body: BodyId,
        /// What it said.
        act: Act,
        /// The place it goes to, if any.
        place: Option<PlaceKey>,
        /// The one it goes with, its caller, if it joined one.
        leader: Option<BodyId>,
        /// The camp.
        camp: Pos,
        /// The day decided for.
        day: u32,
        /// The tick.
        at: u64,
    },
    /// The decisions of one night at `camp` (D56), counted.
    Evening {
        /// The camp.
        camp: Pos,
        /// The first who spoke: whose tribe the night is.
        by: BodyId,
        /// The day decided for.
        day: u32,
        /// Choices passed over because the place's room was taken: the
        /// rush the calls stop.
        skipped: u32,
        /// Calls whose room was filled.
        calls_full: u32,
        /// Bodies of the camp who were not at the fire (slept out, did not
        /// come home): no decision for them.
        absent: u32,
        /// Whether a full place was told tonight.
        full_told: bool,
        /// The evening's review and questions (PR 1 ter): companions
        /// called first by name, set aside ("not with us tomorrow"), calls
        /// refused to one set aside, joins weighed by a reputation,
        /// questions asked and answered with a place.
        review: EveningReview,
    },
    /// A caller told a companion "not with us tomorrow" at the fire (D56,
    /// PR 1 ter): judged over its last outings with it.
    Aside {
        /// The caller.
        leader: BodyId,
        /// The one set aside.
        body: BodyId,
        /// The day it is set aside for.
        day: u32,
        /// When.
        at: u64,
    },
    /// A caller called a good companion first, by name, at the fire
    /// (D56, PR 1 ter), and it joins: a measure of the review.
    Named {
        /// The caller.
        leader: BodyId,
        /// The one named.
        body: BodyId,
        /// When.
        at: u64,
    },
    /// Why it stopped gathering today and what it carried (lot 5b, a
    /// measure of the review): told at nightfall, before its day's habit.
    Stopped {
        /// The body.
        body: BodyId,
        /// Why it went home first today: one of the `STOP_` reasons.
        why: u8,
        /// What it carried then, in kilojoules (0 if it never went).
        stop_kj: u64,
        /// What it carries at nightfall, in kilojoules.
        evening_kj: u64,
        /// What it burns a day, in kilojoules.
        need_kj: u64,
        /// When.
        at: u64,
    },
    /// One with no place to go asked whom it believes best "where is
    /// food?" at the fire (D56, PR 1 ter).
    Asked {
        /// Who asked.
        body: BodyId,
        /// Whom.
        of: BodyId,
        /// The activity it believes that one best at, an index in
        /// `content::ACTIVITIES`.
        activity: u8,
        /// The place answered, if any.
        place: Option<PlaceKey>,
        /// When.
        at: u64,
    },
    /// At nightfall, one who followed another today (D56, PR 1 ter):
    /// joined its call, went where its answer said, or went to a place it
    /// told; how it came back.
    Followed {
        /// The follower.
        body: BodyId,
        /// The one followed.
        whom: BodyId,
        /// How: [`FOLLOW_JOINED`], [`FOLLOW_ASKED`], [`FOLLOW_TOLD`].
        how: u8,
        /// Back with a day of its need.
        fed: bool,
        /// Back with nothing.
        empty: bool,
        /// What it gathered, in per cent of a day of its need.
        kj_percent: u32,
        /// When.
        at: u64,
    },
    /// A group of the day ended (D56).
    GroupEnded {
        /// Its caller.
        leader: BodyId,
        /// The place it was called for.
        place: PlaceKey,
        /// The place it ended at, when it moved on.
        last_place: PlaceKey,
        /// How many it held, its caller with it.
        members: u32,
        /// How many walked behind the caller's way.
        followed: u32,
        /// How many had what they wanted.
        full: u32,
        /// How many left it on the way (thirst, hunger, out of sight).
        left: u32,
        /// Of `left`, how many went home full alone, out of the caller's
        /// sight (amended 30 November 2026); the rest lost sight of the
        /// caller or could not reach the place.
        left_home_full: u32,
        /// How it ended.
        end: GroupEnd,
        /// Ticks between the caller's arrival at the place and the last
        /// member's: how the group stretched (0 when one arrived alone).
        stretch_ticks: u64,
        /// Members who stood at the place within [`TOGETHER_SECONDS`] of
        /// the caller, the caller not counted: those who walked with it.
        together: u32,
        /// Ticks the caller waited on the way for one left behind.
        waited_ticks: u64,
        /// The tick.
        at: u64,
    },
    /// At the fire, `body` told `places` it saw itself the day before that
    /// a listener did not know (D56): what it found.
    Found {
        /// Who.
        body: BodyId,
        /// How many places.
        places: u32,
        /// The tick.
        at: u64,
    },
    /// `body`'s day as its habit keeps it (D56): what it said at the fire,
    /// what it gathered, the places it found bare.
    Habit {
        /// Who.
        body: BodyId,
        /// What it did: what it said, or `Act::Nothing` with no decision.
        act: Act,
        /// Whether it was at the fire that decided the day.
        decided: bool,
        /// What it gathered that day, in per cent of its own need.
        kj_percent: u32,
        /// Places it went to and found bare.
        bare: u32,
        /// The tick.
        at: u64,
    },
    /// A day of an activity judged (D56): `body`'s confidence in it
    /// after.
    Judged {
        /// Who.
        body: BodyId,
        /// The activity, its index in [`crate::content::ACTIVITIES`].
        activity: u8,
        /// Whether the day succeeded.
        success: bool,
        /// Its confidence in it after, 0 to 100.
        confidence: u8,
        /// The tick.
        at: u64,
    },
    /// A step of `body`'s learning (D59): a mark, a belief come to,
    /// told, taken, renewed or forgotten.
    Learning {
        /// Who.
        body: BodyId,
        /// Its will then.
        will: u8,
        /// What happened.
        step: LearnStep,
        /// The tick.
        at: u64,
    },
    /// A step of `body`'s search for its absent kin `who` (D56, amended
    /// 27 November 2026).
    Search {
        /// Who noticed, or searches.
        body: BodyId,
        /// The absent.
        who: BodyId,
        /// What happened.
        step: SearchStep,
        /// The tick.
        at: u64,
    },
    /// `body` copied `way` from its camp-mate `from`.
    Copied {
        /// Who.
        body: BodyId,
        /// From whom.
        from: BodyId,
        /// The way copied.
        way: Way,
        /// The copy lost a step: it landed halfway.
        lost: bool,
        /// Its ways before the copy.
        before: Ways,
        /// Its ways after it.
        after: Ways,
        /// The tick.
        at: u64,
    },
}

/// One body's mind: its ways, its memory of places and what it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mind {
    /// Its ways (D50), its home among them.
    ways: Ways,
    /// Its will, 0 to 100 (D50): how often it tries and how far a step
    /// may go. A placeholder drawn from the world's seed and its id at
    /// adoption, a newborn's the same way (nothing is inherited for now),
    /// until the souls' Willpower comes (D30).
    will: u8,
    /// Its innate will (D50, amended): what its will and its confidences
    /// come back to, season after season (D56).
    innate: u8,
    /// Its innate sociability, 0 to 100 (D53, amended 24 November 2026):
    /// drawn from the seed and its id at adoption, never inherited, fixed
    /// for life; how much company it needs at night.
    sociable: u8,
    /// What its company and its family lacked it the night it last woke
    /// from ([`worth::night_ties`], D61), felt at dawn, kept at nightfall
    /// in its day.
    ties_night: u64,
    /// Who it slept with the last night it slept at home, as it saw them
    /// at dawn (D61): what it expects of a night at home.
    home_night: Option<worth::Night>,
    /// Sat to rest from an effort (D61), until its rest is over, unless
    /// it sleeps, the night falls, or weighed again a rest no longer wins.
    resting: Option<Sat>,
    /// A trip to gather it just set off on, chosen fresh: how far in
    /// tiles, and what an hour of the best plant it saw there gave, in
    /// kilojoules; told as news once the think is over
    /// ([`News::SetOff`]).
    set_off: Option<(u32, u64)>,
    /// Thousandths of a point of will beyond `will`, and its failures in
    /// a row (D50, amended: the will tempered).
    will_rest: u16,
    will_failures: u16,
    /// Its confidence in each activity of the content's `temperance`
    /// (D56), in that order: explore, gather, stay.
    confidence: Vec<Confidence>,
    /// Gathered since the last nightfall, in kilojoules.
    gathered_today_kj: u64,
    /// Tiles stepped since the last nightfall.
    walked_today: u64,
    /// Tiles stepped since it last stood in its home's place.
    from_home: u64,
    /// The tick it last drank at.
    drank_at: u64,
    /// What it did since the last nightfall, place by place, at most
    /// [`LIVED_MAX`] places.
    day_places: Vec<DayAct>,
    /// The day closed at nightfall, noted where it lies at the next dawn.
    night: Option<Night>,
    /// Its notes of the places it slept at (D50, D53 amended), at most
    /// [`LIVED_MAX`] places, a note a season each.
    lived: Vec<Lived>,
    /// The season of its last nightfall, 0 (spring) to 3 (winter).
    season: u8,
    /// What it keeps of its drinks.
    drinks: Drinks,
    /// Its arms lived full, and what they hold is still that armful: it
    /// has only eaten from it since (D50, amended 30 November 2026). A
    /// gathering that fills them again lives no new problem; laying,
    /// keeping, stowing or giving any of it makes the next armful new.
    /// The tick it lived them full.
    full_armful: Option<u64>,
    /// Its recent days (amended 24 November 2026, the push).
    recent: Usual,
    /// Its usual days, season by season.
    usual: [Usual; 4],
    /// The push it felt at its last nightfall ([`push_of`]).
    push: u64,
    /// Its last day, for the fire's surprises.
    yesterday: Option<Yesterday>,
    /// A surprise it heard and goes to see (amended 24 November 2026):
    /// the day it goes, the place, who told it.
    to_see: Option<(u32, PlaceKey, BodyId)>,
    /// Days of distress in a row: hungry at nightfall, or no gather at all.
    distress_days: u32,
    /// Its last days, the oldest first: at most twice the longest
    /// trial's days ([`Trials::longest_days`]).
    days: Vec<Day>,
    /// Its cold was full since the last nightfall: the night froze it.
    cold_night: bool,
    /// The trial under way, if any.
    trial: Option<Trial>,
    /// Its home as it was at the last nightfall, not a second home: the
    /// fire it lies down for tonight, kept while the vigil at dawn may
    /// move the home ([`Ways::home`]). The fire's circle is the place of
    /// it (`place_tiles`, D55 amended 24 November 2026).
    home_at_dusk: Pos,
    /// The kept ways it heard at the fire (D55): accesses to trial
    /// records, the oldest first; at most the content's `fire.heard_max`.
    heard_ways: Vec<Access>,
    /// Its way judged today, to tell at the fire tonight.
    judged: Option<Judged>,
    /// The chunks whose drinking place it found, and the day, to tell at
    /// its next fire: what its slots could not hold waits (D55, amended 1
    /// December 2026).
    water_found: Vec<(ChunkPos, u32)>,
    /// The places it found bare where a record said food since its last
    /// fire, to deny there (lot 5a): kept apart from its places, which
    /// forget a bare place first.
    denials: Vec<Denial>,
    /// The day it last changed its ways (a trial started, a way copied or
    /// kept): the relative judge leaves its days out for `trial_days`.
    changed_day: Option<u64>,
    /// The day it last weighed copying a camp-mate at lay-down: the
    /// control without the fire ([`Brains::imitate_at_camp`]), once a
    /// night.
    copied_night: Option<u64>,
    /// Where it last looked for water from: it looks again only elsewhere.
    looked_from: Option<Pos>,
    /// Where it last looked for trees and plants bearing food from.
    plants_from: Option<Pos>,
    /// Where its last leg of looking around set off from.
    set_off_from: Option<Pos>,
    /// The drinking places it knows, one a chunk.
    water: BTreeMap<ChunkPos, DrinkingPlace>,
    /// The food it saw, and where.
    food: BTreeMap<ItemId, Pos>,
    /// The places where it saw trees and plants bearing food (D53).
    places: BTreeMap<PlaceKey, Place>,
    /// The trees and plants whose gather the world refused, and the tick
    /// before which each is left alone ([`RETRY_HOURS`]); a few at most.
    left_alone: BTreeMap<(ChunkPos, Source), u64>,
    doing: Doing,
    /// Which thresholds its gauges were past when it last thought:
    /// thirsty, parched, hungry, asleep, collapsed.
    past: (bool, bool, bool, bool, bool),
    /// Something changed: it thinks at the next turn.
    due: bool,
    /// Its walk ended since it last thought: it arrived, or was stopped
    /// for good (blocked, refused). A pause on a straight walk, the goal
    /// kept while the body looks again for a way, is not one
    /// ([`Body::is_pausing`]).
    stopped: bool,
    /// What barred its walk since it last thought: blocked short of its
    /// target with no way seen, or refused at the start (D32).
    blocked: Option<Blockage>,
    /// The places it marked seen, not reached, since its last fire, with
    /// the day: told at the next one like a denial.
    barred_new: Vec<(PlaceKey, u32)>,
    /// The places it found a passage to since its last fire (D53, amended
    /// 26 November 2026): told at the next one.
    passages_new: Vec<PlaceKey>,
    /// Its walk through a passage (D53, amended 26 November 2026): the
    /// place, and the next elbow it walks to ([`VIA_PLACE`]: the place
    /// itself, its last leg; [`VIA_STRAIGHT`]: straight, no passage).
    via: Option<(PlaceKey, u8)>,
    /// The place and the day of its last walk through a passage begun: a
    /// walk taken up again after a drink or a meal is the same walk (a
    /// measure).
    via_begun: Option<(PlaceKey, u32)>,
    /// The last day a walk of it was barred by water: a measure.
    water_day: u32,
    /// The places it could not walk to, and the day it tried: left alone
    /// until the next day, when it may stand elsewhere.
    out_of_reach: BTreeMap<PlaceKey, u64>,
    /// The chunks in sight from `plants_from` whose plants were not
    /// placed yet ([`COLD_CHUNKS_PER_SECOND`]): learnt at the next turns.
    unseen: Vec<ChunkPos>,
    /// The tick it thinks at for the dawn or the nightfall
    /// ([`WAKE_SPREAD_SECONDS`]), unless it thought since.
    wake_at: Option<u64>,
    /// The tick it chose the plant it is going to gather from at: kept
    /// for the content's `thought.plant_choice_hours` (D53).
    chose_at: Option<u64>,
    /// What it said at the fire it will do today (D56), and how far it is.
    plan: Option<Plan>,
    /// The goal it holds over several days, if any (D56, amended 24
    /// November 2026).
    goal: Option<HeldGoal>,
    /// The home trial drawn at nightfall, held for the dawn's fire.
    calling: Option<Calling>,
    /// A move it heard with its spouse away, kept until a fire where its
    /// spouse is present (D56, amended 24 November 2026).
    kept_call: Option<KeptCall>,
    /// What walking a thousand tiles costs its body, in per mille of a day
    /// of need, as it felt it at its last nightfall: its notebook counts
    /// the walk to what a place gives with it.
    walk_kilotile: u64,
    /// How many tiles it walks through a day's light at its pace on the
    /// ground it lay on, as it felt it at its last nightfall: the time a
    /// walk takes (D53, amended 24 November 2026).
    day_tiles: u64,
    /// What a tile of walk takes it, in millionths of a game minute (a
    /// 1,440th of the game day): at its pace on the ground it lay on as it
    /// felt it at its last nightfall, on the reference ground at its
    /// adoption ([`Mind::walk_milliminutes`]; the project lead, 24 November
    /// 2026: "Faut le passer non en mètres, mais en temps de marche").
    tile_umin: u64,
    /// The places its notebook forgot for want of room, and the tiles from
    /// home they lay at, summed: a measure.
    forgotten: (u64, u64),
    /// What it gathered its last days, in per mille of a day of need, and
    /// the days, both faded as its notes and in thousandths: what a day of
    /// light is worth to it.
    gathered: (u64, u64),
    /// What it did its last days (D56), the oldest first, one byte a day,
    /// tagged by activity: the low four bits the act's code ([`Act`]:
    /// alone, called and joined gather at a known place, looked explores,
    /// nothing stays or keeps its own day), bit 4 `HABIT_FOUND` (it found
    /// a place new), bit 5 `HABIT_BARE` (it found one bare), bit 6
    /// `HABIT_FED` (it gathered a day of its need); bit 7 free. At most the
    /// content's `decisions.habit_seasons` in days
    /// ([`Decisions::habit_days`]).
    habit: Vec<u8>,
    /// Places it went to and found bare today.
    bare_today: u32,
    /// Whom it believes best at each activity of the content's
    /// `reputation` (D56, PR 1 ter): one at most an activity.
    reputed: Vec<Belief>,
    /// Why it first went home from gathering today, and what it carried
    /// then (a measure, told at nightfall).
    stop: Option<(u8, u64)>,
    /// The way it came since it left its home (D53, amended 25 November
    /// 2026): points of its walk [`TRAIL_STEP_TILES`] apart, its loops
    /// cut, the nearest home first. Walked back when the way home stops.
    trail: Vec<Pos>,
    /// The home its way started from: another home, another way.
    trail_home: Pos,
    /// The point of its way it walks back to, stopped short of its camp.
    back_to: Option<Pos>,
    /// How far, on each axis, its sense of the way strays from the truth
    /// while it walks home in the dark out of sight of its camp and its
    /// fire (1 December 2026): its goals lie that much off. Cleared when
    /// it sees its camp or the fire, and when the dark ends.
    astray: Option<(i32, i32)>,
    /// The way it walked between its home and the home it left (D53,
    /// amended 30 November 2026).
    home_ways: HomeWays,
    /// The dated facts it keeps on its companions as a caller (D56, PR 1
    /// ter), the oldest first: at most the content's
    /// `decisions.facts_kept`.
    companions: Vec<Fact>,
    /// Its innate care for the young's coming days, 0 to 100 (D58):
    /// drawn from the seed and its id at adoption, never inherited, fixed
    /// for life.
    care: u8,
    /// What it gathers today beyond its own store for its hearth (D58),
    /// in kilojoules: set at dawn by what it saw there, lowered by what it
    /// puts down.
    hearth_extra_kj: u64,
    /// What it put down at its hearth's reserve today (D58).
    hearth_put_kj: u64,
    /// Of it, what it put down in the sight of the caller of its group of
    /// the day (D56, amended 1 December 2026): what the caller saw it
    /// bring back, besides what it still carries at nightfall.
    put_seen_kj: u64,
    /// What it carries for its hearth (D58): its own's share of what it
    /// gathered while it owed its hearth, not its own to eat; put down at
    /// the camp.
    hearth_carried_kj: u64,
    /// What it last saw of its hearth's reserve (D58, the audit of wakes,
    /// step 4): with `pooling.hearth_look`, its share is read from this.
    hearth_seen: Option<pooling::HearthSeen>,
    /// The tick it chose, hungry, to eat of what it carried while some of
    /// it was its hearth's (D58, amended 29 November 2026: it eats before
    /// it lays): eaten, its `hearth_carried_kj` is lowered to what it
    /// holds, and what it ate it owes its hearth again.
    hearth_meal: Option<u64>,
    /// The day it could not reach its hearth's reserve: not again that
    /// day (D58).
    hearth_barred: Option<u64>,
    /// How many times it went looking today: the next direction and the
    /// ring. The spiral starts again by the camp each day (fixed on 25
    /// November 2026: counted over a whole life, the rings only widened,
    /// a sight every eight legs, and hungry bodies looked ever farther,
    /// beyond any way home they could walk).
    walks: u64,
    /// The day `walks` counts.
    walks_day: u64,
    /// The land it found bare around its camp (amended 25 November 2026).
    bare: Bare,
    /// The land it found bare around the camp it left last (amended 30
    /// November 2026): what it knows of it while no crop came on, so the
    /// old home of a move is judged as it was chosen ([`Mind::known`]).
    bare_left: Option<Bare>,
    /// What it believes of each kind's season (no telepathy, amended 1
    /// December 2026).
    seasons: Seasons,
    /// What it weighed beside the place when it joined a move (amended 30
    /// November 2026): the company and the family of its balance
    /// ([`weigh_move`]), added to the new home's grade when its trial is
    /// judged.
    joined_ties: i64,
    /// Its last leg looking for food, until it looks again.
    leg: Option<Leg>,
    /// What it chose away from its camp today, and the day (amended 25
    /// November 2026): one choice a day.
    out: Option<(u64, TripChoice)>,
    /// The day its trip began, the day it first chose to stay out; `None`
    /// once home.
    trip_from: Option<u64>,
    /// The tick its point of no return may come at the earliest, walking
    /// straight away from its camp: looked at then, without a thought.
    turn_at: Option<u64>,
    /// What a group's caller, or a member waiting by its caller, watches
    /// without a thought (D56, the audit of wakes, step 3).
    glance: Option<Glance>,
    /// How many times it thought.
    thoughts: u64,
    /// Its hands (D57): what it tries, steps to and practised.
    handwork: Handwork,
    /// The problems it lived and still remembers (D50, amended 26
    /// November 2026): one record a kind, forgotten when not lived again.
    problems: Vec<Problem>,
    /// Its episodes and beliefs, and what it perceived for them (D59).
    learner: Learner,
    /// Where and when it last saw each close one it sat with at a fire
    /// (D56, amended 27 November 2026); empty without the search.
    kin: BTreeMap<BodyId, search::KinSeen>,
    /// Its search for an absent kin, if it is on one.
    search: Option<search::Search>,
    /// What its searches found, to tell at its next fire.
    findings: Vec<search::Finding>,
    /// Its objective slot (D60): the active one, those waiting.
    slot: objective::Slot,
}

/// A confidence moved by the four rules of temperance (D50 amended,
/// D56), in thousandths of a point (0 to 100,000), with its failures in a
/// row: the will is one, each activity has one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Confidence {
    /// Thousandths of a point.
    pub milli: u32,
    /// Failures in a row.
    pub failures: u16,
    /// Successes in a row (D56, PR 1 ter: a streak weighs more).
    pub successes: u16,
}

impl Confidence {
    /// In points, 0 to 100.
    #[must_use]
    pub fn points(self) -> u8 {
        u8::try_from((self.milli / 1000).min(100)).unwrap_or(100)
    }

    /// A failure: the first `bears` in a row cost nothing, each past them
    /// `cost` times its rank past them.
    pub fn fail(&mut self, bears: u32, cost: u32) {
        self.failures = self.failures.saturating_add(1);
        self.successes = 0;
        let past = u32::from(self.failures).saturating_sub(bears);
        self.milli = self.milli.saturating_sub(cost.saturating_mul(past));
    }

    /// A success: `gain` added, the failures in a row forgotten, one
    /// more success in a row.
    pub fn succeed(&mut self, gain: u64) {
        let gain = u32::try_from(gain).unwrap_or(u32::MAX);
        self.milli = self.milli.saturating_add(gain).min(100_000);
        self.failures = 0;
        self.successes = self.successes.saturating_add(1);
    }

    /// Listened to: `gain` added.
    pub fn raise(&mut self, gain: u32) {
        self.milli = self.milli.saturating_add(gain).min(100_000);
    }

    /// A season: `permille` of the gap to `innate` closed.
    pub fn relax(&mut self, innate: u8, permille: u32) {
        let target = i64::from(innate) * 1000;
        let now = i64::from(self.milli);
        let moved = now + (target - now) * i64::from(permille) / 1000;
        self.milli = u32::try_from(moved.clamp(0, 100_000)).unwrap_or(0);
    }
}

/// Whom a body believes best at an activity (D56, PR 1 ter): an access
/// to the record "who knows" in the common memory and its own credit in
/// it as of the record's day, fading a point a day by the content's
/// `reputation.fade_per_day`. Sixteen bytes: the access's twelve, the
/// activity's one, the credit's one, two of padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Belief {
    /// The activity, an index in `content::ACTIVITIES`.
    activity: u8,
    /// The record "who knows": who, at what, renewed when.
    access: Access,
    /// Its credit in it on the record's day, 1 to 100.
    credit: u8,
}

/// A fact a caller keeps on a companion (D56, PR 1 ter): an outing with
/// it on a day, and what it saw; never a level. Twelve bytes: the
/// companion's four, the day's four, the flags' one, three of padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fact {
    /// The companion.
    who: BodyId,
    /// The day of the outing, or of the evening it set it aside.
    day: u32,
    /// [`FACT_WAITED`], [`FACT_LITTLE`], [`FACT_ASIDE`].
    flags: u8,
}

/// A fact: the caller waited for it on the way (D56, PR 1 ter).
const FACT_WAITED: u8 = 0x01;
/// A fact: it came back with less than a day of its need.
const FACT_LITTLE: u8 = 0x02;
/// A fact: the caller told it "not with us tomorrow" that evening; the
/// outings before it are not judged again.
const FACT_ASIDE: u8 = 0x04;

/// It never went home from gathering today ([`News::Stopped`]).
pub const STOP_NONE: u8 = 0;
/// It went home carrying what it wanted.
pub const STOP_FULL: u8 = 1;
/// Its group went home (its caller full, or enough of the group), itself
/// not full.
pub const STOP_GROUP: u8 = 2;
/// Nothing left to gather that it knew of, not full.
pub const STOP_NOTHING: u8 = 3;
/// Night fell.
pub const STOP_NIGHT: u8 = 4;

/// What a caller's review says of a companion (D56, PR 1 ter).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Review {
    /// Called first, by name.
    Good,
    /// "Not with us tomorrow".
    Aside,
    /// Nothing said.
    Unsaid,
}

impl Mind {
    #[allow(clippy::too_many_lines, reason = "one line a field of the mind")]
    fn new(home: Pos) -> Self {
        Self {
            ways: Ways::at(home),
            will: 0,
            innate: 0,
            sociable: 0,
            ties_night: 0,
            home_night: None,
            resting: None,
            set_off: None,
            will_rest: 0,
            will_failures: 0,
            confidence: Vec::new(),
            gathered_today_kj: 0,
            distress_days: 0,
            days: Vec::new(),
            cold_night: false,
            trial: None,
            home_at_dusk: home,
            heard_ways: Vec::new(),
            judged: None,
            water_found: Vec::new(),
            denials: Vec::new(),
            changed_day: None,
            copied_night: None,
            looked_from: None,
            set_off_from: None,
            plants_from: None,
            water: BTreeMap::new(),
            food: BTreeMap::new(),
            places: BTreeMap::new(),
            left_alone: BTreeMap::new(),
            doing: Doing::Nothing,
            past: (false, false, false, false, false),
            due: true,
            stopped: false,
            blocked: None,
            barred_new: Vec::new(),
            passages_new: Vec::new(),
            via: None,
            via_begun: None,
            water_day: u32::MAX,
            out_of_reach: BTreeMap::new(),
            unseen: Vec::new(),
            wake_at: None,
            chose_at: None,
            plan: None,
            goal: None,
            calling: None,
            kept_call: None,
            walk_kilotile: 0,
            day_tiles: 0,
            tile_umin: REFERENCE_TILE_UMIN,
            forgotten: (0, 0),
            gathered: (0, 0),
            habit: Vec::new(),
            bare_today: 0,
            reputed: Vec::new(),
            companions: Vec::new(),
            stop: None,
            trail: Vec::new(),
            trail_home: home,
            back_to: None,
            astray: None,
            home_ways: HomeWays::at(home),
            drank_at: 0,
            walked_today: 0,
            from_home: 0,
            day_places: Vec::new(),
            night: None,
            lived: Vec::new(),
            season: 0,
            drinks: Drinks::default(),
            full_armful: None,
            recent: Usual::default(),
            usual: [Usual::default(); 4],
            push: 0,
            yesterday: None,
            to_see: None,
            care: 0,
            hearth_extra_kj: 0,
            hearth_put_kj: 0,
            put_seen_kj: 0,
            hearth_carried_kj: 0,
            hearth_seen: None,
            hearth_meal: None,
            hearth_barred: None,
            walks: 0,
            walks_day: 0,
            bare: Bare::fresh(home, 0),
            bare_left: None,
            seasons: Seasons::default(),
            joined_ties: 0,
            leg: None,
            out: None,
            trip_from: None,
            turn_at: None,
            glance: None,
            thoughts: 0,
            handwork: Handwork::default(),
            problems: Vec::new(),
            learner: Learner::default(),
            slot: objective::Slot::default(),
            kin: BTreeMap::new(),
            search: None,
            findings: Vec::new(),
        }
    }

    /// Something every mind hears at once (the dawn, the nightfall) or
    /// a gauge past a threshold: it thinks in its own tick, `body`'s id
    /// modulo `spread` ticks after `now` ([`WAKE_SPREAD_SECONDS`]).
    fn wake(&mut self, body: BodyId, now: u64, spread: u64) {
        let at = now + u64::from(body.0) % spread;
        if at == now {
            self.due = true;
        } else {
            self.wake_at = Some(self.wake_at.map_or(at, |w| w.min(at)));
        }
    }

    /// A gather of `key` was refused: left alone until `until`. A few are
    /// held at most ([`LEFT_ALONE`]), the soonest free forgotten first.
    fn leave_alone(&mut self, key: (ChunkPos, Source), until: u64) {
        self.left_alone.insert(key, until);
        while self.left_alone.len() > LEFT_ALONE {
            let soonest = *self
                .left_alone
                .iter()
                .min_by_key(|(key, until)| (**until, **key))
                .map(|(key, _)| key)
                .expect("not empty");
            self.left_alone.remove(&soonest);
        }
    }

    /// The places it holds marked seen, not reached (D53, amended 24
    /// November 2026).
    #[must_use]
    pub fn marks_held(&self) -> u32 {
        u32::try_from(self.places.values().filter(|p| p.is_barred()).count()).unwrap_or(u32::MAX)
    }

    /// The drinking places it knows.
    pub fn drinking_places(&self) -> impl Iterator<Item = &DrinkingPlace> {
        self.water.values()
    }

    /// How many times it thought.
    pub fn thoughts(&self) -> u64 {
        self.thoughts
    }

    /// Its camp.
    pub fn home(&self) -> Pos {
        self.ways.home
    }

    /// What walking `tiles` in a straight line takes it, in thousandths of
    /// a game minute (a 1,440th of the game day): at the pace it felt at
    /// its last nightfall on the ground it lay on, on the reference ground
    /// before. The brain's one clock of distance (the project lead, 24
    /// November 2026: "Faut le passer non en mètres, mais en temps de
    /// marche").
    #[must_use]
    pub fn walk_milliminutes(&self, tiles: u64) -> u64 {
        tiles.saturating_mul(self.tile_umin) / 1000
    }

    /// Its way of weighing a walk ([`worth`]): the game minutes that halve
    /// a plant's worth, and the millionths of a game minute a tile of its
    /// walk takes.
    fn walk_worth(&self) -> (u64, u64) {
        (self.ways.worth_half_minutes, self.tile_umin)
    }

    /// Its notebook (D53), a measure: how many places it holds, and the
    /// farthest of them from its home, in tiles.
    #[must_use]
    pub fn notebook(&self, rules: &Content) -> (usize, u64) {
        let (home, side) = (self.ways.home, place_side(rules));
        let farthest = self
            .places
            .keys()
            .map(|&key| far(place_centre(key, side), home))
            .max()
            .map_or(0, |d| u64::try_from(d).unwrap_or(0).isqrt());
        (self.places.len(), farthest)
    }

    /// The places its notebook forgot for want of room since it was
    /// adopted, and the tiles from home they lay at, summed: a measure.
    #[must_use]
    pub fn forgotten(&self) -> (u64, u64) {
        self.forgotten
    }

    /// Its ways (D50).
    pub fn ways(&self) -> &Ways {
        &self.ways
    }

    /// Its hands (D57): the deeds it tries and how often it did each.
    pub fn handwork(&self) -> &Handwork {
        &self.handwork
    }

    /// Its will, 0 to 100 (D50).
    pub fn will(&self) -> u8 {
        self.will
    }

    /// Its active objective (D60), if it has one.
    #[must_use]
    pub fn objective(&self) -> Option<&Objective> {
        self.slot.active()
    }

    /// The places where it lived its thirst ceasing (D60, second step),
    /// and a founder's starting one.
    #[must_use]
    pub fn water_memory(&self) -> &[Quenched] {
        self.slot.quenched()
    }

    /// Its objectives waiting (D60), the oldest first.
    #[must_use]
    pub fn objectives_waiting(&self) -> &[Objective] {
        self.slot.waiting()
    }

    /// The thought under way took `means` (D60), if it decided.
    fn says(&mut self, decision: Option<Decision>, means: Means) -> Option<Decision> {
        if decision.is_some() {
            self.slot.say(means);
        }
        decision
    }

    /// The problems it lived and remembers (D50, amended 26 November
    /// 2026).
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// What it carries for its hearth now, in kilojoules (D58): not its
    /// own to eat. Read by the vivarium's measures alone.
    pub fn hearth_carried_kj(&self) -> u64 {
        self.hearth_carried_kj
    }

    /// What it set out at dawn to gather for its hearth and has not yet
    /// put down there, in kilojoules (D58).
    fn hearth_owed(&self) -> u64 {
        self.hearth_extra_kj.saturating_sub(self.hearth_put_kj)
    }

    /// Its innate will, 0 to 100 (D50, amended).
    pub fn innate(&self) -> u8 {
        self.innate
    }

    /// Its innate sociability, 0 to 100 (D53, amended 24 November 2026).
    pub fn sociable(&self) -> u8 {
        self.sociable
    }

    /// Its confidence in each of the first three activities of
    /// [`crate::content::ACTIVITIES`] (explore, gather, stay; living holds
    /// none), 0 to 100 (D56); `None` for one the content does not hold.
    pub fn confidences(&self, temper: &Temperance) -> [Option<u8>; 3] {
        let names = &crate::content::ACTIVITIES;
        [names[0], names[1], names[2]].map(|name| {
            temper
                .activity(name)
                .and_then(|i| self.confidence.get(i))
                .map(|c| c.points())
        })
    }

    /// How many of the places it knows it believes bearing food now, by
    /// what it saw or heard (a measure, D56: does a tribe go looking when
    /// it knows nothing more to gather?).
    #[must_use]
    pub fn bearing_known(&self) -> u32 {
        count_u32(
            self.places
                .values()
                .filter(|p| p.bearing(&self.seasons).is_some()),
        )
    }

    /// What walking costs it (D53, amended 24 November 2026): its
    /// energy and the time, at what it gathered its last days, else at
    /// `trials.idle_day_permille`.
    /// It stands at `to` (D53, amended 25 November 2026): the way it came
    /// keeps a point each [`TRAIL_STEP_TILES`] from the last; near home
    /// it starts again. Another home, another way. The quick memory of
    /// the trip (amended again the same day, the lead's "mémoire rapide du
    /// voyage"): the way is kept whole while it is away, never halved
    /// ([`TRAIL_MAX`]), and a loop is cut back to an earlier point only
    /// when that point lies within a step along a clear line (`map`):
    /// never across water or rock, where the first way cut them and sent
    /// the bodies home over a lake.
    fn walked_to(&mut self, map: &Map, to: Pos) {
        // On its way home it walks its way back: it cuts it, never adds.
        let homeward = self.doing == Doing::Home;
        self.swap_trails();
        let step = TRAIL_STEP_TILES * TRAIL_STEP_TILES;
        // The way from the home it left goes on to its new home, whatever
        // it does on the way (amended 30 November 2026).
        if self.home_ways.open && far(to, self.ways.home) >= step {
            let left = self.home_ways.left_home;
            extend_way(map, &mut self.home_ways.left, (left, to), false);
        }
        if far(to, self.ways.home) < step {
            self.trail.clear();
            self.home_ways.remembered = false;
            return;
        }
        let home = self.ways.home;
        extend_way(map, &mut self.trail, (home, to), homeward);
    }

    /// Its home changed (D53, amended 30 November 2026): the way it came
    /// from the home it left is kept, and walked on to the new one
    /// ([`HomeWays::left`]); its home going back to the home it left
    /// last, the way it walked from there is the way it came. Another
    /// home, else, another way, as before.
    fn swap_trails(&mut self) {
        if self.trail_home == self.ways.home {
            return;
        }
        let old = std::mem::take(&mut self.trail);
        self.home_ways.remembered = false;
        if self.home_ways.left_home == self.ways.home {
            self.trail = std::mem::take(&mut self.home_ways.left);
            self.home_ways.remembered = !self.trail.is_empty();
        }
        (self.home_ways.left_home, self.home_ways.left) = (self.trail_home, old);
        self.home_ways.open = true;
        self.trail_home = self.ways.home;
    }

    /// [`Mind::swap_trails`], and standing at its new home, `here`, the
    /// way from the home it left is walked: kept coarse ([`coarse_way`]),
    /// no longer walked on.
    fn sync_trail(&mut self, map: &Map, rules: &Content, here: Pos) {
        self.swap_trails();
        let step = TRAIL_STEP_TILES * TRAIL_STEP_TILES;
        if self.home_ways.open && far(here, self.ways.home) < step {
            self.home_ways.open = false;
            coarse_way(map, rules, &mut self.home_ways.left);
        }
    }

    /// Whether it is out on a trip it chose (amended 25 November 2026):
    /// it chose to stay out today, or slept out on its trip and is not
    /// home yet. A measure, and what lays it down where it stands.
    #[must_use]
    pub fn on_trip(&self, day: u64) -> bool {
        self.trip_from.is_some()
            || self
                .out
                .is_some_and(|(d, c)| d == day && c != TripChoice::Home)
    }

    /// The trips to water a day asks of it, in thousandths ([`Walk`]).
    fn water_trips(&self, rules: &Content) -> Option<u64> {
        let (drinks, days) = self.drinks.at_banks;
        (rules.needs.moving.water_trips && days > 0).then(|| drinks * 1000 / days)
    }

    /// Its notes as it knows the land now (D53, amended 25 November 2026;
    /// one reading for choosing and judging a home, amended 30 November
    /// 2026): the food of a place or grove lying in the land it found bare
    /// around its camp, or around the camp it left last, counts nothing,
    /// what it noted there being no longer there to gather.
    fn known(&self, rules: &Content) -> Cow<'_, [Lived]> {
        let bares: Vec<&Bare> = std::iter::once(&self.bare)
            .chain(self.bare_left.as_ref())
            .filter(|b| b.any())
            .collect();
        if bares.is_empty() {
            return Cow::Borrowed(&self.lived);
        }
        let sides = (place_side(rules), grove_side(rules));
        Cow::Owned(
            self.lived
                .iter()
                .map(|l| {
                    let at = place_centre(l.place, if l.grove { sides.1 } else { sides.0 });
                    let mut l = *l;
                    if bares.iter().any(|b| b.holds(at)) {
                        l.gains[Sense::Food as usize] = 0;
                    }
                    l
                })
                .collect(),
        )
    }

    /// What it knows bare, at the camp `home` with `comings` crops come
    /// on (amended 30 November 2026): the land of the camp it leaves is
    /// kept as the camp left last, and given back if it comes home there;
    /// both forgotten once a crop came on.
    fn fade_bare(&mut self, home: Pos, comings: u32) {
        if self.bare_left.is_some_and(|b| b.comings != comings) {
            self.bare_left = None;
        }
        if self.bare.home != home && self.bare.comings == comings {
            let left = self.bare_left.take();
            if self.bare.any() {
                self.bare_left = Some(self.bare);
            }
            if let Some(back) = left.filter(|b| b.home == home) {
                self.bare = back;
                return;
            }
        }
        self.bare.fade(home, comings);
    }

    fn walk(&self, rules: &Content) -> Walk {
        let (sum, days) = self.gathered;
        Walk {
            kilotile: self.walk_kilotile,
            day_tiles: self.day_tiles,
            day_worth: if sum > 0 {
                sum / days.max(1)
            } else {
                u64::from(rules.needs.trials.idle_day_permille)
            },
            water_trips: self.water_trips(rules),
            food_cap: Some(FOOD_CAP_PERMILLE),
        }
    }

    /// The push it felt at its last nightfall (amended 24 November 2026),
    /// in per mille of a day of need: how much worse its recent days were
    /// than its usual days of the season. A measure.
    #[must_use]
    pub fn push(&self) -> u64 {
        self.push
    }

    /// How it would fare living at the place of `at` (else the grove of
    /// `at`) by its notes of this season, and in that grade what the
    /// trips to water cost (`fare_parts`; D53, amended 29 November
    /// 2026), both in per mille of a day of need: `None` with no note of
    /// it. A measure.
    #[must_use]
    pub fn water_in_grade(&self, rules: &Content, at: Pos) -> Option<(i64, u64)> {
        let sides = (place_side(rules), grove_side(rules));
        let home = (place_of(self.ways.home, sides.0), self.season);
        let walk = self.walk(rules);
        grade_parts_at(
            &self.lived,
            (place_of(at, sides.0), false),
            home,
            sides,
            walk,
        )
        .or_else(|| {
            grade_parts_at(
                &self.lived,
                (place_of(at, sides.1), true),
                home,
                sides,
                walk,
            )
        })
    }

    /// The trips to water a day asks of it, in thousandths: the drinks
    /// it really takes at a bank a day, faded; `None` when a place's
    /// grade counts one round trip. A measure.
    #[must_use]
    pub fn water_trips_milli(&self, rules: &Content) -> Option<u64> {
        self.water_trips(rules)
    }

    /// The fewest tiles from home it had walked when it drank on its last
    /// day closed (24 November 2026, the movers' water): `None` when it
    /// did not drink. A measure.
    #[must_use]
    pub fn drank_from_home(&self) -> Option<u64> {
        self.drinks.last_from_home
    }

    /// How it grades its own home by its notebook (D53, amended 24
    /// November 2026), in per mille of a day of need: `None` when it never
    /// slept there. A measure.
    #[must_use]
    pub fn home_grade(&self, rules: &Content) -> Option<i64> {
        home_fare(rules, self)
    }

    /// The trial under way, if any (D50).
    pub fn trial(&self) -> Option<&Trial> {
        self.trial.as_ref()
    }

    /// Whether it holds a goal beyond a day (D56): at night it lies down
    /// where it stands.
    #[must_use]
    pub fn holds_goal(&self) -> bool {
        self.goal.is_some()
    }

    /// Its days of distress in a row (D50).
    pub fn distress_days(&self) -> u32 {
        self.distress_days
    }

    /// What its last `days` days closed gave: gathered a day and the days
    /// of each distress, over the days it has when it has fewer; all
    /// zero with none.
    fn lately(&self, days: u32) -> Lately {
        let n = usize::try_from(days)
            .unwrap_or(usize::MAX)
            .min(self.days.len());
        if n == 0 {
            return Lately::default();
        }
        let last = &self.days[self.days.len() - n..];
        let kj: u64 = last.iter().map(|d| d.gathered_kj).sum();
        let ties: u64 = last.iter().map(|d| d.ties).sum();
        let toil: u64 = last.iter().map(|d| d.toil).sum();
        let count = |f: fn(&Day) -> bool| {
            u32::try_from(last.iter().filter(|d| f(d)).count()).unwrap_or(u32::MAX)
        };
        let n = u64::try_from(n).expect("fits");
        Lately {
            kj_per_day: kj / n,
            ties_per_day: ties / n,
            toil_per_day: toil / n,
            thin_days: count(|d| d.thin),
            thirsty_days: count(|d| d.thirsty),
            cold_days: count(|d| d.cold),
            distress_days: count(|d| d.distress()),
        }
    }
}

/// What `body` burns a day, in kilojoules: what its gathered kJ are set
/// against when the fire compares days (a child needs less, D47).
fn need_kj_per_day(rules: &Content, body: &Body) -> u64 {
    body.condition().need_j_per_day(&rules.needs) / 1000
}

/// The judge of `trial` (D50, amended by D55): against the mean of the
/// days it heard at the fire of camp-mates who changed nothing, its own
/// gathered kJ in per cent of its need as theirs; against its own days
/// before only when it heard nobody. Kept if nothing worsened and one
/// thing improved ([`Lately::better_than`]). With what it will tell.
fn judge(
    rules: &Content,
    per_year: u32,
    body: &Body,
    mind: &Mind,
    trial: &Trial,
) -> (bool, Judged) {
    let trials = &rules.needs.trials;
    let days = trials.days_for(trial.way.key(), per_year);
    let during = mind.lately(days);
    // What its effort and its nights lacked it a day more during than
    // before (D61): the same weights the choice weighed, taken from what
    // its days gave on the choice's own grade.
    let signed = |v: u64| i64::try_from(v).unwrap_or(i64::MAX);
    let lost = signed(during.ties_per_day + during.toil_per_day)
        - signed(trial.before_days.ties_per_day + trial.before_days.toil_per_day);
    let verdict = |lost: i64| {
        let grades = (trial.way == Way::Home)
            .then(|| home_grades(rules, mind, trial, lost))
            .flatten();
        let kept = if trial.way == Way::Home {
            grades.is_some_and(|(old, new)| new - old > MARGIN_PERMILLE)
        } else {
            let need = need_kj_per_day(rules, body).max(1);
            let less = |of: i64, by: i64| u64::try_from(of.saturating_sub(by)).unwrap_or(0);
            if let Some(theirs) = trial.heard.mean(days) {
                // In per cent of its need: the loss in per mille, by ten.
                let percent = signed(during.kj_per_day * 100 / need);
                let own = Lately {
                    kj_per_day: less(percent, lost / 10),
                    ..during
                };
                own.better_than(&theirs)
            } else {
                let own = Lately {
                    kj_per_day: less(signed(during.kj_per_day), lost * signed(need) / 1000),
                    ..during
                };
                own.better_than(&trial.before_days)
            }
        };
        (kept, grades)
    };
    let (kept, grades) = verdict(lost);
    let turned = lost != 0 && verdict(0).0 != kept;
    (
        kept,
        Judged {
            way: trial.way,
            after: mind.ways,
            up: step_up(trial.way, &trial.before, &mind.ways),
            kept,
            before: trial.before_days,
            during,
            grades,
            problem: None,
            lost,
            turned,
        },
    )
}

/// The judge of a home trial (D50, amended 24 November 2026, the project
/// lead: "il faut vraiment que le déménagement apporte quelque chose"):
/// after its season, the grade ([`fare`]) of the new home by the body's
/// own nights and days there, against the old home's by its notes of the
/// same seasons ([`season_grades`]: winter here against winter there), the
/// same grade that chose it, kept above the margin: the two grades
/// (amended 30 November 2026: both read as the body knows the land,
/// [`Mind::known`]; a joiner's new home with the company and family it
/// weighed when it joined, [`Mind::joined_ties`]). `None`, given up: never
/// slept at the new home, or it is the old one's place. No notes left of
/// the old one, it counts nothing.
fn home_grades(rules: &Content, mind: &Mind, trial: &Trial, lost: i64) -> Option<(i64, i64)> {
    let sides = (place_side(rules), grove_side(rules));
    let (new, old) = (
        place_of(mind.ways.home, sides.0),
        place_of(trial.before.home, sides.0),
    );
    let slept: u64 = mind
        .lived
        .iter()
        .filter(|l| !l.grove && l.place == new)
        .map(|l| l.nights)
        .sum();
    if slept < 1000 || new == old {
        return None;
    }
    // The same notes that chose the move, the land known bare counting
    // nothing (amended 30 November 2026: before, the choice read them
    // and the judge the full notes, so the gain foreseen was more than
    // the one found); a joiner's ties beside the place, as it weighed
    // them when it joined ([`Mind::joined_ties`]).
    let (old_grade, new_grade) = season_grades(
        &mind.known(rules),
        (new, false),
        old,
        sides,
        mind.walk(rules),
    )?;
    let ties = if trial.caller.is_some() {
        mind.joined_ties
    } else {
        0
    };
    // Less what its effort and its nights lacked it more (D61).
    Some((old_grade, new_grade + ties - lost))
}

/// The notes of `season`, or every season's summed place by place when
/// `season` is `None` (amended 24 November 2026: the notebook by season).
fn season_view(notes: &[Lived], season: Option<u8>) -> Vec<Lived> {
    if let Some(s) = season {
        return notes.iter().filter(|l| l.season == s).copied().collect();
    }
    let mut merged: Vec<Lived> = Vec::new();
    for l in notes {
        if let Some(m) = merged
            .iter_mut()
            .find(|m| m.place == l.place && m.grove == l.grove)
        {
            m.nights += l.nights;
            m.days += l.days;
            m.walk += l.walk;
            m.saved += l.saved;
            m.surprise_max = m.surprise_max.max(l.surprise_max);
            for (a, b) in m.gains.iter_mut().zip(l.gains) {
                *a += b;
            }
            for (a, b) in m.losses.iter_mut().zip(l.losses) {
                *a += b;
            }
        } else {
            merged.push(Lived { season: 0, ..*l });
        }
    }
    merged
}

/// How a body would [`fare`] living at `at` (a place or a grove) in
/// `season`, by its notes of that season, the home `home`'s nights
/// standing in for a place never slept at (amended 24 November 2026: one
/// season against the same season). With no note of `at` in that season,
/// by every season's notes summed; and the home's nights likewise. `None`
/// with no note of `at` at all.
fn grade_at(
    notes: &[Lived],
    at: (PlaceKey, bool),
    home: (PlaceKey, u8),
    sides: (i32, i32),
    walk: Walk,
) -> Option<i64> {
    grade_parts_at(notes, at, home, sides, walk).map(|g| g.0)
}

/// [`grade_at`], and in it what the trips to water cost
/// ([`fare_parts`]).
fn grade_parts_at(
    notes: &[Lived],
    (at, grove): (PlaceKey, bool),
    (home, season): (PlaceKey, u8),
    sides: (i32, i32),
    walk: Walk,
) -> Option<(i64, u64)> {
    let has = |view: &[Lived]| {
        view.iter()
            .any(|l| l.place == at && l.grove == grove && l.lived() > 0)
    };
    let mut view = season_view(notes, Some(season));
    if !has(&view) {
        view = season_view(notes, None);
    }
    let l = *view.iter().find(|l| l.place == at && l.grove == grove)?;
    let home_of = |v: &[Lived]| {
        v.iter()
            .find(|n| !n.grove && n.place == home && n.nights >= 1000)
            .copied()
    };
    let nights = home_of(&view).or_else(|| home_of(&season_view(notes, None)));
    Some(fare_parts(&l, &view, sides, nights.as_ref(), walk))
}

/// The grades of the old home `old` and of `new` (a place or a grove),
/// season against same season (amended 24 November 2026, the synthesis:
/// "on compare à saison égale"): for each season `new` was lived in, both
/// graded by that season's notes ([`grade_at`]), weighed by the days and
/// nights lived at `new` that season. The old home with no notes at all
/// counts nothing. `None`: `new` never lived.
fn season_grades(
    notes: &[Lived],
    new: (PlaceKey, bool),
    old: PlaceKey,
    sides: (i32, i32),
    walk: Walk,
) -> Option<(i64, i64)> {
    let (mut sum_old, mut sum_new, mut weight) = (0i128, 0i128, 0i128);
    for l in notes
        .iter()
        .filter(|l| l.place == new.0 && l.grove == new.1 && l.lived() > 0)
    {
        let w = i128::from(l.lived());
        let at_new = grade_at(notes, new, (old, l.season), sides, walk)?;
        let at_old = grade_at(notes, (old, false), (old, l.season), sides, walk).unwrap_or(0);
        sum_new += w * i128::from(at_new);
        sum_old += w * i128::from(at_old);
        weight += w;
    }
    if weight == 0 {
        return None;
    }
    let mean = |sum: i128| i64::try_from(sum / weight).unwrap_or(0);
    Some((mean(sum_old), mean(sum_new)))
}

/// What moving from `from` to `to` costs `mind` a day (D56, amended 24
/// November 2026): the walk there, its energy and its time valued as in
/// [`fare`], and a day of its own gathering lost to settling, spread over
/// `trials.move_repay_seasons`. A move is worth it only above the margin
/// plus this.
fn move_cost(world: &World, rules: &Content, mind: &Mind, (from, to): (Pos, Pos)) -> i64 {
    let walk = mind.walk(rules);
    let tiles = u64::try_from(far(from, to).isqrt()).unwrap_or(u64::MAX);
    let once = (walk.round_trip(tiles) / 2).saturating_add(walk.day_worth);
    let days = rules
        .needs
        .trials
        .move_repay_days(world.calendar().days_per_cycle());
    i64::try_from(once / u64::from(days)).unwrap_or(i64::MAX)
}

/// Sets `way` in `mind` to its value in `theirs` (D50): with
/// `imitate_loss_percent` a numeric way lands halfway. Whether it lost.
fn copy_way(
    mind: &mut Mind,
    way: Way,
    theirs: &Ways,
    seed: u64,
    keys: &[u64],
    trials: &Trials,
) -> bool {
    let lost = matches!(way, Way::WorthHalfMinutes | Way::StockKj)
        && scatter::roll(seed, purpose::TRIAL_COPY_LOSS, keys) % 100
            < u64::from(trials.imitate_loss_percent);
    match (way, lost) {
        (Way::WorthHalfMinutes, true) => {
            mind.ways.worth_half_minutes =
                halfway(mind.ways.worth_half_minutes, theirs.worth_half_minutes);
        }
        (Way::StockKj, true) => {
            mind.ways.stock_kj = halfway(mind.ways.stock_kj, theirs.stock_kj);
        }
        _ => way.copy(&mut mind.ways, theirs),
    }
    lost
}

/// How many days a told state of a kind bearing `crop` is worth believing
/// (D55, amended by lot 5a): `fire.told_days_per_hour` for each hour of
/// work one of its plants holds in a usual cycle (its crop's grams of a
/// cycle, [`crops::cycle_grams`], over `per_hour_g`), at most
/// `fire.told_days_max`, at least one. A kind the listener believes
/// bearing nothing now is old news. No telepathy (amended 30 November and
/// 1 December 2026): the season's true end is known to nobody; what the
/// listener believes of the kind is its own ([`Seasons`]).
fn told_days(world: &World, rules: &Content, crop: Option<usize>) -> u32 {
    let fire = &rules.needs.fire;
    let Some(crop) = crop else {
        return 1;
    };
    let crop = &rules.crops[crop];
    let usual = crops::cycle_grams(crop, world.calendar()).1;
    let held_milli = u64::from(usual) * 1000 / u64::from(crop.per_hour_g.max(1));
    let days = held_milli * u64::from(fire.told_days_per_hour) / 1000;
    u32::try_from(days.min(u64::from(fire.told_days_max)).max(1)).unwrap_or(1)
}

/// The days of [`told_days`] by kind and by the crop believed, asked once
/// a turn: many hear the same kinds.
type KindDays = BTreeMap<(u16, Option<usize>), u32>;

/// How many days the record `record` is worth believing to a listener who
/// believes the seasons `known`: a place, as long as the longest-lasting
/// kind it tells bearing ([`told_days`]); anything else,
/// [`memory::TRUST_DAYS`]. A kind told bearing is believed in season as
/// told (the crop the teller saw), unless the listener saw or heard it
/// since the record's day: then what it holds.
fn record_days(
    (world, rules, food): (&World, &Content, &Food),
    record: Option<&Record>,
    known: &Seasons,
    cache: &mut KindDays,
) -> u32 {
    match record {
        Some(Record::Place { states, day, .. }) => states
            .iter()
            .filter(|&&(_, bucket)| bucket > 0)
            .map(|&(kind, _)| {
                let crop = known
                    .since(kind, *day)
                    .map_or_else(|| food.last(kind), |k| k.1)
                    .map(|b| b.crop);
                *cache
                    .entry((kind, crop))
                    .or_insert_with(|| told_days(world, rules, crop))
            })
            .max()
            .unwrap_or(memory::TRUST_DAYS),
        _ => memory::TRUST_DAYS,
    }
}

/// What a listener takes a told state of a kind to be worth an hour: the
/// kind's best, less its credit in the teller.
fn heard_kj(food: &Food, kind: u16, bucket: u8, credit: u8) -> u64 {
    if bucket == 0 {
        return 0;
    }
    food.best_kj
        .get(usize::from(kind))
        .map_or(0, |kj| kj * u64::from(credit) / 100)
}

impl Place {
    /// What it holds, told in the fire's states: each kind and how many of
    /// its plants held food, bucketed.
    fn states(&self, fire: &Fire) -> Vec<(u16, u8)> {
        self.kinds
            .iter()
            .map(|seen| (seen.kind, fire.bucket(u32::from(seen.holding))))
            .collect()
    }

    /// Whether what it saw differs from what the record it holds says, or
    /// it saw food and holds no record yet: something to tell tonight.
    fn changed(&self, fire: &Fire, memory: &Store) -> bool {
        match self.access.and_then(|a| memory.get(a.record)) {
            Some(Record::Place { states, .. }) => *states != self.states(fire),
            Some(_) => false,
            None => self.rumour_kj > 0 || self.kinds.iter().any(|seen| seen.holding > 0),
        }
    }

    /// Seen bare where a rumour said food: denied, not told in a slot.
    fn is_denied(&self, fire: &Fire) -> bool {
        self.rumour_kj > 0 && self.states(fire).iter().all(|&(_, bucket)| bucket == 0)
    }

    /// Seen bare where the record it holds, its own, said food: what an
    /// hour of what the record said was worth, to deny it (lot 5a). A
    /// rumour dispelled is denied from its look ([`Mind::correct`]).
    fn denies(&self, food: &Food, memory: &Store) -> Option<u64> {
        if self.rumour_kj > 0 || self.kinds.iter().any(|seen| seen.holding > 0) {
            return None;
        }
        match self.access.and_then(|a| memory.get(a.record)) {
            Some(Record::Place { states, .. }) => states
                .iter()
                .map(|&(kind, bucket)| heard_kj(food, kind, bucket, 100))
                .max()
                .filter(|&kj| kj > 0),
            _ => None,
        }
    }

    /// What the place is believed worth from `from`: what an hour of its
    /// fullest plant gives, less the farther, of what it saw or, found
    /// bare, of what the record it held said (a rumour dispelled is worth
    /// telling as much as the rumour was).
    fn value_from(
        &self,
        key: PlaceKey,
        food: &Food,
        memory: &Store,
        from: Pos,
        walk: (u64, u64),
        side: i32,
    ) -> u64 {
        let seen = self
            .kinds
            .iter()
            .filter(|s| s.holding > 0)
            .map(|s| s.best_kj)
            .max();
        let told = match self.access.and_then(|a| memory.get(a.record)) {
            Some(Record::Place { states, .. }) => states
                .iter()
                .map(|&(kind, bucket)| heard_kj(food, kind, bucket, 100))
                .max(),
            _ => None,
        };
        worth(
            seen.unwrap_or(0).max(told.unwrap_or(0)).max(self.rumour_kj),
            far(place_centre(key, side), from),
            walk,
        )
    }
}

impl Mind {
    /// What weighs its going looking at the fire, in per cent (D56): its
    /// habit's look outs ([`Mind::look_weight`]); with the will tempered,
    /// that habit times its confidence in exploring against its
    /// confidence in gathering (a multiplier between `habit_floor` % and
    /// three times, never a ban). Never under `habit_floor`.
    fn lean_to_look(&self, rules: &Content) -> u64 {
        let (temper, dec) = (&rules.needs.temperance, &rules.needs.decisions);
        let habit = self.look_weight(dec);
        let held = |name| temper.activity(name).and_then(|i| self.confidence.get(i));
        match (temper.on(), held("explore"), held("gather")) {
            (true, Some(explore), Some(gather)) => {
                let floor = u64::from(dec.habit_floor);
                let lean = ((u64::from(explore.points()) + 5) * 100
                    / (u64::from(gather.points()) + 5))
                    .clamp(floor, 300);
                (habit * lean / 100).max(floor)
            }
            _ => habit,
        }
    }

    /// How much its habit weighs on going looking (D56), in per cent of
    /// the chance: each day it looked and found adds `habit_weight`, each
    /// day it looked for nothing takes it away, never under `habit_floor`.
    fn look_weight(&self, dec: &crate::content::Decisions) -> u64 {
        let looked = Act::Looked.code();
        let (mut found, mut empty) = (0_i64, 0_i64);
        for &day in &self.habit {
            if day & 0x0f == looked {
                if day & HABIT_FOUND == 0 {
                    empty += 1;
                } else {
                    found += 1;
                }
            }
        }
        let weight = 100 + i64::from(dec.habit_weight) * (found - empty);
        u64::try_from(weight.max(i64::from(dec.habit_floor))).unwrap_or(0)
    }

    /// It changed its ways within `trial_days` of `day`, or is under a
    /// trial: the relative judge leaves its days out.
    fn changed_lately(&self, rules: &Content, day: u64) -> bool {
        self.trial.is_some()
            || self
                .changed_day
                .is_some_and(|c| day < c + u64::from(rules.needs.trials.trial_days))
    }

    /// The will acquired (D50, amended): a kept trial raises it by
    /// `will_step_kept`, an abandoned one lowers it by `will_step_lost`,
    /// within 0 to 100. A trait moved by one's own experience.
    fn learn_will(&mut self, rules: &Content, kept: bool) {
        let (trials, temper) = (&rules.needs.trials, &rules.needs.temperance);
        if temper.on() {
            let bears = temper.bears(self.innate);
            self.temper_will(|will| {
                if kept {
                    let failures = u32::from(will.failures);
                    will.succeed(temper.success_milli(bears, failures, temper.kept_percent));
                } else {
                    will.fail(bears, temper.failure_milli);
                }
            });
            return;
        }
        let will = if kept {
            (u32::from(self.will) + trials.will_step_kept).min(100)
        } else {
            u32::from(self.will).saturating_sub(trials.will_step_lost)
        };
        self.will = u8::try_from(will).expect("at most 100");
    }

    /// A day lived kept, twice the longest trial's days (D50).
    fn keep_day(&mut self, trials: &Trials, per_year: u32, day: Day) {
        self.days.push(day);
        let keep = usize::try_from(trials.longest_days(per_year))
            .unwrap_or(usize::MAX)
            .saturating_mul(2);
        if self.days.len() > keep.max(2) {
            self.days.remove(0);
        }
    }

    /// Its innate will set (D50, amended), its will and its confidences
    /// starting from it (D56).
    fn set_innate(&mut self, innate: u8, temper: &Temperance) {
        self.innate = innate;
        self.will = innate;
        self.will_rest = 0;
        self.will_failures = 0;
        let start = Confidence {
            milli: u32::from(innate) * 1000,
            failures: 0,
            successes: 0,
        };
        self.confidence = vec![start; temper.activities.len()];
    }

    /// Its will moved as a [`Confidence`] (D50, amended).
    fn temper_will(&mut self, change: impl FnOnce(&mut Confidence)) {
        let mut will = Confidence {
            milli: u32::from(self.will) * 1000 + u32::from(self.will_rest),
            failures: self.will_failures,
            successes: 0,
        };
        change(&mut will);
        self.will = will.points();
        self.will_rest = u16::try_from(will.milli - u32::from(self.will) * 1000).unwrap_or(0);
        self.will_failures = will.failures;
    }

    /// Listened to (D56): another joined its call (`activity`: gathering)
    /// or copied a way it told (`None`).
    fn listened(&mut self, temper: &Temperance, activity: Option<usize>) {
        if !temper.on() {
            return;
        }
        self.temper_will(|will| will.raise(temper.listened_milli));
        if let Some(c) = activity.and_then(|i| self.confidence.get_mut(i)) {
            c.raise(temper.listened_milli);
        }
    }

    /// A season gone (D56): the will and each confidence close a share of
    /// their gap to the innate will.
    fn relax(&mut self, temper: &Temperance) {
        let (innate, share) = (self.innate, temper.relax_permille);
        self.temper_will(|will| will.relax(innate, share));
        for c in &mut self.confidence {
            c.relax(innate, share);
        }
    }

    /// What it has seen of `who`'s worth (amended 29 November 2026: no
    /// telepathy, a teller's credit no longer reads the teller's hidden
    /// will): its highest credit today in `who` among the activities it
    /// believes `who` best at, from what it saw `who` bring back and what
    /// it was told of it and found true; 0 for one it holds nothing of.
    fn standing_of(&self, memory: &Store, rep: &Reputation, who: BodyId, today: u32) -> u8 {
        self.reputed
            .iter()
            .filter(|b| {
                matches!(memory.get(b.access.record), Some(Record::Reputed { who: w, .. }) if *w == who)
            })
            .map(|b| Self::credit_today(b, memory, rep, today))
            .max()
            .unwrap_or(0)
    }

    /// Its credit today in `belief` (D56, PR 1 ter): its credit on the
    /// record's day, less the content's `fade_per_day` a day since.
    fn credit_today(belief: &Belief, memory: &Store, rep: &Reputation, today: u32) -> u8 {
        let day = memory.get(belief.access.record).map_or(0, Record::day);
        let faded = today.saturating_sub(day).saturating_mul(rep.fade_per_day);
        u8::try_from(u32::from(belief.credit).saturating_sub(faded)).unwrap_or(0)
    }

    /// Whom it believes best at `activity` (an index in
    /// `content::ACTIVITIES`) today, and its credit in it; a credit faded
    /// to nothing believes nobody (D56, PR 1 ter).
    fn believed(
        &self,
        memory: &Store,
        rep: &Reputation,
        activity: u8,
        today: u32,
    ) -> Option<(BodyId, u8)> {
        let belief = self.reputed.iter().find(|b| b.activity == activity)?;
        let Some(Record::Reputed { who, .. }) = memory.get(belief.access.record) else {
            return None;
        };
        let credit = Self::credit_today(belief, memory, rep, today);
        (credit > 0).then_some((*who, credit))
    }

    /// Whom it believes best at each activity today, with its credit
    /// (D56, PR 1 ter): (activity, who, credit).
    #[must_use]
    pub fn reputed(&self, memory: &Store, rep: &Reputation, today: u32) -> Vec<(u8, BodyId, u8)> {
        self.reputed
            .iter()
            .filter_map(|b| {
                self.believed(memory, rep, b.activity, today)
                    .map(|(who, credit)| (b.activity, who, credit))
            })
            .collect()
    }

    /// One it followed, or an account of one (D56, PR 1 ter): `delta`
    /// points to its credit in `who` at `activity`, got from `by` (itself
    /// when it lived it). It keeps only whom it believes best: another
    /// replaces the one it holds only when the gain alone passes its
    /// credit today, and a wear to nothing drops it. The record "who
    /// knows" is renewed today in the common memory. `true` when its
    /// belief changed.
    fn believe(
        &mut self,
        (me, by): (BodyId, BodyId),
        (activity, who): (u8, BodyId),
        delta: i32,
        (memory, rep, today): (&mut Store, &Reputation, u32),
    ) -> bool {
        if who == me || delta == 0 || !rep.holds(usize::from(activity)) {
            return false;
        }
        let at = self.reputed.iter().position(|b| b.activity == activity);
        let held = at.and_then(|i| match memory.get(self.reputed[i].access.record) {
            Some(Record::Reputed { who, .. }) => Some((
                *who,
                Self::credit_today(&self.reputed[i], memory, rep, today),
            )),
            _ => None,
        });
        let credit = match held {
            Some((held, c)) if held == who => (i32::from(c) + delta).clamp(0, 100),
            Some((_, c)) if delta > i32::from(c) => delta.min(100),
            None if delta > 0 => delta.min(100),
            _ => return false,
        };
        if let Some(i) = at {
            let old = self.reputed.remove(i);
            memory.release(old.access.record);
        }
        if credit > 0 {
            let (record, _) = memory.intern(Record::Reputed {
                who,
                activity,
                day: today,
            });
            self.reputed.push(Belief {
                activity,
                access: Access {
                    record,
                    by,
                    day: today,
                },
                credit: u8::try_from(credit).unwrap_or(100),
            });
        }
        true
    }

    /// A day closed in distress or not: hungry or thirsty at nightfall, or
    /// nothing gathered (D50, amended 23 November 2026: thirst too).
    fn distressed(&mut self, distress: bool) {
        self.distress_days = if distress {
            self.distress_days.saturating_add(1)
        } else {
            0
        };
    }

    /// It drank (`grove` false) or gathered (`grove` true) at `place`
    /// (D53, amended 24 November 2026), standing in the place `spot`: its
    /// `gains` noted there for the night, with the least that walking
    /// there and back cost today. Gains all zero: it went there and found
    /// nothing (an empty visit).
    fn acted_at(
        &mut self,
        (place, grove, spot): (PlaceKey, bool, PlaceKey),
        saved: u64,
        gains: [u64; SENSES],
    ) {
        if let Some(act) = self
            .day_places
            .iter_mut()
            .find(|a| a.place == place && a.grove == grove)
        {
            act.saved = act.saved.min(saved);
            if gains.iter().any(|&g| g > 0) {
                act.spot = spot;
            }
            for (sum, g) in act.gains.iter_mut().zip(gains) {
                *sum += g;
            }
        } else if self.day_places.len() < LIVED_MAX {
            self.day_places.push(DayAct {
                place,
                grove,
                spot,
                saved,
                gains,
                banks: 0,
            });
        }
    }

    /// How many places its notebook holds (D53, amended 23 November 2026).
    #[must_use]
    pub fn lived_places(&self) -> usize {
        let places: BTreeSet<(PlaceKey, bool)> =
            self.lived.iter().map(|l| (l.place, l.grove)).collect();
        places.len()
    }

    /// A night slept at `place` in `season` (D50, D53 amended): every
    /// note of that season fades by `keep` per mille (the other seasons'
    /// wait for theirs), then the night's losses and walk are added there,
    /// and to each place and grove of the day what it gave; a new place
    /// takes the room of the least lived when the notes are full. A visit
    /// that found nothing (all its gains zero) counts a day of nothing at
    /// a place already in the notes (amended 24 November 2026: an empty
    /// visit counts), and opens no new note.
    fn note_night(&mut self, place: PlaceKey, night: &Night, keep: u64, (season, side): (u8, i32)) {
        for l in self.lived.iter_mut().filter(|l| l.season == season) {
            let fade = |v: &mut u64| *v = *v * keep / 1000;
            fade(&mut l.nights);
            fade(&mut l.days);
            fade(&mut l.walk);
            fade(&mut l.saved);
            l.gains.iter_mut().chain(l.losses.iter_mut()).for_each(fade);
        }
        self.lived.retain(|l| l.lived() > 0);
        let l = self.lived_slot(place, false, (season, side));
        l.nights += 1000;
        l.walk += night.walk * 1000;
        for (sum, v) in l.losses.iter_mut().zip(night.losses) {
            *sum += v * 1000;
        }
        for act in &night.day {
            let empty = act.gains.iter().all(|&g| g == 0);
            if empty
                && !self
                    .lived
                    .iter()
                    .any(|l| l.place == act.place && l.grove == act.grove)
            {
                continue;
            }
            let l = self.lived_slot(act.place, act.grove, (season, side));
            if act.grove || act.place != place {
                l.days += 1000;
            }
            l.saved += act.saved * 1000;
            for (sum, g) in l.gains.iter_mut().zip(act.gains) {
                *sum += g * 1000;
            }
        }
    }

    /// The notes of `place` (a grove or not) in `season`, a new place
    /// taking the room of the least lived when the notes hold
    /// [`LIVED_MAX`] places: the least lived this season, then in all
    /// (a note out of its season does not fade, so a place of long ago
    /// would otherwise keep its room for ever); never its home's place
    /// (`side` its grid), nor the old home while a move is judged.
    fn lived_slot(
        &mut self,
        place: PlaceKey,
        grove: bool,
        (season, side): (u8, i32),
    ) -> &mut Lived {
        let i = if let Some(i) = self
            .lived
            .iter()
            .position(|l| l.place == place && l.grove == grove && l.season == season)
        {
            i
        } else {
            let mut places: BTreeMap<(PlaceKey, bool), (u64, u64)> = BTreeMap::new();
            for l in &self.lived {
                let e = places.entry((l.place, l.grove)).or_default();
                if l.season == season {
                    e.0 += l.lived();
                }
                e.1 += l.lived();
            }
            let mut kept = vec![place_of(self.ways.home, side)];
            if let Some(t) = self.trial.filter(|t| t.way == Way::Home) {
                kept.push(place_of(t.before.home, side));
            }
            if !places.contains_key(&(place, grove))
                && places.len() >= LIVED_MAX
                && let Some((&least, _)) = places
                    .iter()
                    .filter(|((p, g), _)| *g || !kept.contains(p))
                    .min_by_key(|((p, g), lived)| (**lived, *g, *p))
            {
                self.lived.retain(|l| (l.place, l.grove) != least);
            }
            self.lived.push(Lived {
                place,
                grove,
                season,
                ..Lived::default()
            });
            self.lived.len() - 1
        };
        &mut self.lived[i]
    }

    /// A fact on a companion (D56, PR 1 ter), the oldest forgotten past
    /// `kept`.
    fn note(&mut self, fact: Fact, kept: u32) {
        self.companions.push(fact);
        let kept = usize::try_from(kept).unwrap_or(usize::MAX);
        if self.companions.len() > kept {
            let extra = self.companions.len() - kept;
            self.companions.drain(..extra);
        }
    }

    /// Its review of `who` at the fire (D56, PR 1 ter): its last
    /// `review_outings` outings with it, since it last set it aside;
    /// `review_bad` bad ones among them (waited for, or back with less
    /// than a day of its need) set it aside; its last `review_bad` all
    /// good call it first. Judged over several outings, never on one.
    fn review(&self, who: BodyId, dec: &Decisions) -> Review {
        let most = usize::try_from(dec.review_outings).unwrap_or(usize::MAX);
        let bad_most = usize::try_from(dec.review_bad).unwrap_or(usize::MAX);
        let mut outings: Vec<u8> = Vec::new();
        for fact in self.companions.iter().rev().filter(|f| f.who == who) {
            if fact.flags & FACT_ASIDE != 0 || outings.len() >= most {
                break;
            }
            outings.push(fact.flags);
        }
        let bad = |flags: &u8| flags & (FACT_WAITED | FACT_LITTLE) != 0;
        if outings.iter().filter(|f| bad(f)).count() >= bad_most {
            Review::Aside
        } else if outings.len() >= bad_most && !outings[..bad_most].iter().any(bad) {
            Review::Good
        } else {
            Review::Unsaid
        }
    }

    /// Set aside at the fire (D56, PR 1 ter): a failure of its confidence
    /// in gathering, under the temperance's rules (borne free at first).
    fn set_aside(&mut self, temper: &Temperance) {
        let bears = temper.bears(self.innate);
        if let Some(c) = temper
            .activity("gather")
            .and_then(|i| self.confidence.get_mut(i))
        {
            c.fail(bears, temper.failure_milli);
        }
    }

    /// A day of `activity` judged (D56): its confidence moved by the
    /// four rules; the news of it.
    fn judge_day(
        &mut self,
        temper: &Temperance,
        activity: usize,
        success: bool,
        (body, at): (BodyId, u64),
    ) -> Option<News> {
        let bears = temper.bears(self.innate);
        let percent = temper.activities.get(activity)?.1;
        let c = self.confidence.get_mut(activity)?;
        if success {
            c.succeed(temper.streak_success_milli(percent, u32::from(c.successes)));
        } else {
            c.fail(bears, temper.failure_milli);
        }
        let name = temper.activities.get(activity)?.0.as_str();
        let known = crate::content::ACTIVITIES.iter().position(|n| *n == name)?;
        Some(News::Judged {
            body,
            activity: u8::try_from(known).unwrap_or(u8::MAX),
            success,
            confidence: c.points(),
            at,
        })
    }

    /// Drops every access it holds: the body is gone.
    fn forget_all(&mut self, memory: &mut Store) {
        for place in self.places.values_mut() {
            if let Some(access) = place.access.take() {
                memory.release(access.record);
            }
            if let Some(Mark::Held(access)) = place.barred.take() {
                memory.release(access.record);
            }
            if let Some(access) = place.passage.take().and_then(|p| p.access) {
                memory.release(access.record);
            }
        }
        for access in self.heard_ways.drain(..) {
            memory.release(access.record);
        }
        for belief in self.reputed.drain(..) {
            memory.release(belief.access.record);
        }
        self.learner.forget_all(memory);
    }

    /// Forgets the place `key`, dropping its accesses.
    fn forget_place(&mut self, key: PlaceKey, memory: &mut Store) {
        if let Some(place) = self.places.remove(&key) {
            if let Some(access) = place.access {
                memory.release(access.record);
            }
            if let Some(Mark::Held(access)) = place.barred {
                memory.release(access.record);
            }
            if let Some(access) = place.passage.and_then(|p| p.access) {
                memory.release(access.record);
            }
        }
        self.passages_new.retain(|k| *k != key);
    }

    /// Its passages at the fire (D53, amended 26 November 2026): the
    /// passages faded past `keep` days (the content's
    /// `passages.fade_seasons`) let go
    /// first; then, apart from the slots like a mark, at most
    /// `passages.told_per_night`, the ones found since its last fire
    /// first, then those of the places it `told` tonight ("it travels
    /// with the place"). A draft told becomes its own record held; one
    /// beyond the cap waits for another night.
    fn tell_passages(
        &mut self,
        passages: &crate::content::Passages,
        told: &[RecordId],
        (day, dawn, keep, me): (u32, u32, u32, BodyId),
        memory: &mut Store,
    ) -> Vec<RecordId> {
        for place in self.places.values_mut() {
            if place
                .passage
                .as_ref()
                .is_some_and(|p| !passage_fresh(p, keep, dawn))
                && let Some(access) = place.passage.take().and_then(|p| p.access)
            {
                memory.release(access.record);
            }
        }
        let fresh = |mind: &Mind, key: &PlaceKey| {
            mind.places
                .get(key)
                .is_some_and(|p| p.passage.is_some() && !p.is_barred())
        };
        let mut keys: Vec<PlaceKey> = std::mem::take(&mut self.passages_new)
            .into_iter()
            .filter(|k| fresh(self, k))
            .collect();
        for record in told {
            if let Some(Record::Place { place, .. }) = memory.get(*record)
                && !keys.contains(place)
                && fresh(self, place)
            {
                keys.push(*place);
            }
        }
        let most = usize::try_from(passages.told_per_night).unwrap_or(usize::MAX);
        if keys.len() > most {
            self.passages_new = keys
                .split_off(most)
                .into_iter()
                .filter(|k| {
                    self.places
                        .get(k)
                        .and_then(|p| p.passage.as_ref())
                        .is_some_and(|p| p.access.is_none())
                })
                .collect();
        }
        let mut records = Vec::new();
        for key in keys {
            let Some(passage) = self.places.get_mut(&key).and_then(|p| p.passage.as_mut()) else {
                continue;
            };
            let record = if let Some(access) = passage.access {
                access.record
            } else {
                let (id, _) = memory.intern(Record::Passage {
                    place: key,
                    day: passage.day,
                    witness: me,
                    via: passage.via.clone(),
                });
                memory.hold(id);
                passage.access = Some(Access {
                    record: id,
                    by: me,
                    day,
                });
                id
            };
            records.push(record);
        }
        records
    }

    /// Holds a heard trial (a kept way, a lesson): at most `heard_max`,
    /// the oldest dropped.
    fn hold_way(&mut self, access: Access, fire: &Fire, memory: &mut Store) {
        self.heard_ways.push(access);
        let keep = usize::try_from(fire.heard_max).unwrap_or(usize::MAX).max(1);
        while self.heard_ways.len() > keep {
            let dropped = self.heard_ways.remove(0);
            memory.release(dropped.record);
        }
    }

    /// Its way judged today, kept or given up, told first at a fire (D55,
    /// D57).
    fn tell_judged(&mut self, me: BodyId, day: u32, memory: &mut Store) -> Option<RecordId> {
        let judged = self.judged.take()?;
        let (id, _) = memory.intern(Record::Trial {
            body: me,
            day,
            way: judged.way,
            after: judged.after,
            up: judged.up,
            kept: judged.kept,
            will: self.will,
            before: judged.before,
            during: judged.during,
            problem: judged.problem,
        });
        Some(id)
    }

    /// Its novelty `(deed, made, made_day)` of the hands, told before any
    /// judgment (D57, the project lead, 25 November 2026), written dated
    /// by the day it was made (amended 1 December 2026) and no longer
    /// waiting.
    fn tell_novel(
        &mut self,
        me: BodyId,
        (deed, made, made_day): (Deed, u16, u32),
        day: u32,
        memory: &mut Store,
    ) -> RecordId {
        if let Some(at) = self
            .handwork
            .novel
            .iter()
            .position(|&n| n == (deed, made, made_day))
        {
            self.handwork.novel.remove(at);
        }
        memory
            .intern(Record::Deed {
                body: me,
                day: made_day.min(day),
                deed,
                made,
                will: self.will,
            })
            .0
    }

    /// The things it found to tell and has not told grown stale on `day`
    /// (D55, amended 1 December 2026): a novelty of its hands or a water
    /// found [`memory::TRUST_DAYS`] days or more ago, when a listener's
    /// credit has lost all its age, is let go untold; a water it no
    /// longer knows too. How many.
    fn forget_untold(&mut self, day: u32) -> u32 {
        let fresh = |found: u32| day.saturating_sub(found) < memory::TRUST_DAYS;
        let before = self.untold();
        self.handwork.novel.retain(|&(.., made)| fresh(made));
        let water = &self.water;
        self.water_found
            .retain(|&(chunk, found)| fresh(found) && water.contains_key(&chunk));
        before - self.untold()
    }

    /// What waits to be told at its next fires.
    fn untold(&self) -> u32 {
        u32::try_from(self.handwork.novel.len() + self.water_found.len()).unwrap_or(u32::MAX)
    }

    /// What `me` tells at the fire of `camp` tonight (D55), each a record
    /// found or written once in `memory`: its way judged today, the
    /// novelties of its hands and the drinking places it found, then the
    /// places that changed for it by their value from the camp;
    /// `told_per_night` at most. A novelty or a water found is told the
    /// freshest first: those of the day that closed before the places,
    /// older ones after them, and what the slots cannot hold waits for
    /// the next evenings (amended 1 December 2026: before, the rest was
    /// lost, the novelties' records never freed); the places are judged
    /// again each evening, as before. A place told becomes its own record
    /// held (its draft is now in the well). Apart, its denials (lot 5a):
    /// the places it found bare where the record it held said food, the
    /// rumours worth most first, `denied_per_night` at most, each a bare
    /// record; a denial takes no slot, and one beyond the cap is not told.
    #[allow(clippy::too_many_arguments, reason = "one evening's telling")]
    #[allow(clippy::too_many_lines, reason = "one evening's telling, in order")]
    fn tell(
        &mut self,
        fire: &Fire,
        food: &Food,
        (camp, side, day, now): (Pos, i32, u32, u64),
        me: BodyId,
        memory: &mut Store,
        news: &mut Vec<News>,
    ) -> (Vec<RecordId>, Vec<RecordId>) {
        /// A thing to tell in a slot.
        enum Tale {
            Novel((Deed, u16, u32)),
            Water(ChunkPos, u32),
            Place(PlaceKey),
        }
        // A tale's day (the latest first), its kind, its order.
        type Rank = (std::cmp::Reverse<u32>, u8, usize);
        let most = usize::try_from(fire.told_per_night).unwrap_or(usize::MAX);
        let forgotten = self.forget_untold(day);
        let mut told: Vec<RecordId> = self.tell_judged(me, day, memory).into_iter().collect();
        let half = self.walk_worth();
        let looked: Vec<PlaceKey> = self
            .places
            .iter()
            .filter(|(_, p)| p.looked_day.is_some() && p.access.is_some_and(|a| !a.is_own(me)))
            .filter(|(_, p)| p.access.zip(p.looked_day).is_some_and(|(a, d)| d > a.day))
            .map(|(k, _)| *k)
            .collect();
        for key in looked {
            self.correct(key, me, fire, food, memory, news, now);
        }
        // Its own record said food and it found the place bare: denied.
        let own_denials: Vec<Denial> = self
            .places
            .iter()
            .filter(|(_, place)| place.looked_day.is_some())
            .filter_map(|(&key, place)| {
                place.denies(food, memory).map(|worth_kj| Denial {
                    place: key,
                    day: place.looked_day.unwrap_or(day),
                    states: place.states(fire),
                    worth_kj,
                })
            })
            .collect();
        self.denials.extend(own_denials);
        let mut changed: Vec<(std::cmp::Reverse<u64>, PlaceKey)> = self
            .places
            .iter()
            .filter(|(_, place)| place.looked_day.is_some() && place.changed(fire, memory))
            .filter(|(_, place)| !place.is_denied(fire) && !place.is_barred())
            .filter(|(key, _)| !self.denials.iter().any(|d| d.place == **key))
            .map(|(&key, place)| {
                (
                    std::cmp::Reverse(place.value_from(key, food, memory, camp, half, side)),
                    key,
                )
            })
            .collect();
        changed.sort_unstable();
        // The slots, the freshest first; at a tie, the novelties, the
        // water, the places, each in its order. A place is of tonight.
        let mut tales: Vec<(Rank, Tale)> = Vec::new();
        for (at, &novel) in self.handwork.novel.iter().enumerate() {
            tales.push((
                (std::cmp::Reverse(novel.2.min(day)), 0, at),
                Tale::Novel(novel),
            ));
        }
        for (at, &(chunk, found)) in self.water_found.iter().enumerate() {
            tales.push((
                (std::cmp::Reverse(found.min(day)), 1, at),
                Tale::Water(chunk, found),
            ));
        }
        for (at, &(_, key)) in changed.iter().enumerate() {
            tales.push(((std::cmp::Reverse(day), 2, at), Tale::Place(key)));
        }
        tales.sort_by_key(|(rank, _)| *rank);
        tales.truncate(most.saturating_sub(told.len()));
        for (_, tale) in tales {
            let id = match tale {
                Tale::Novel(novel) => self.tell_novel(me, novel, day, memory),
                Tale::Water(chunk, found) => {
                    self.water_found.retain(|&(c, _)| c != chunk);
                    let place = self.water[&chunk];
                    memory
                        .intern(Record::Water {
                            chunk,
                            day: found.min(day),
                            witness: me,
                            stand: place.stand,
                            water: place.water,
                        })
                        .0
                }
                Tale::Place(key) => {
                    let place = self.places.get_mut(&key).expect("its place");
                    let (id, _) = memory.intern(Record::Place {
                        place: key,
                        day: place.looked_day.unwrap_or(day),
                        witness: me,
                        states: place.states(fire),
                    });
                    memory.hold(id);
                    place.rumour_kj = 0;
                    if let Some(old) = place.access.replace(Access {
                        record: id,
                        by: me,
                        day,
                    }) {
                        memory.release(old.record);
                    }
                    id
                }
            };
            told.push(id);
        }
        let waiting = self.untold();
        if waiting > 0 || forgotten > 0 {
            news.push(News::Untold {
                body: me,
                waiting,
                forgotten,
                at: now,
            });
        }
        let mut denied = self.deny(fire, (day, me), memory);
        denied.extend(self.tell_barred(fire, (day, me), memory));
        (told, denied)
    }

    /// Its marks of seen, not reached since its last fire (D53, amended
    /// 24 November 2026), each written once as a record, the latest
    /// first, `denied_per_night` at most, told apart from the slots like
    /// a denial; one beyond the cap is not told. A mark cleared since is
    /// not told. A mark told becomes its own record held.
    fn tell_barred(
        &mut self,
        fire: &Fire,
        (day, me): (u32, BodyId),
        memory: &mut Store,
    ) -> Vec<RecordId> {
        let mut marks = std::mem::take(&mut self.barred_new);
        marks.sort_by_key(|&(key, day)| (std::cmp::Reverse(day), key));
        marks.dedup_by_key(|m| m.0);
        let most = usize::try_from(fire.denied_per_night).unwrap_or(usize::MAX);
        let drafts: Vec<(PlaceKey, u32)> = marks
            .into_iter()
            .filter(|(key, _)| {
                self.places
                    .get(key)
                    .is_some_and(|p| matches!(p.barred, Some(Mark::Draft(_))))
            })
            .take(most)
            .collect();
        drafts
            .into_iter()
            .map(|(place, barred_day)| {
                let (id, _) = memory.intern(Record::Barred {
                    place,
                    day: barred_day,
                    witness: me,
                });
                memory.hold(id);
                if let Some(held) = self.places.get_mut(&place) {
                    held.barred = Some(Mark::Held(Access {
                        record: id,
                        by: me,
                        day,
                    }));
                }
                id
            })
            .collect()
    }

    /// Its denials of tonight (lot 5a), each written once as a bare
    /// record: the latest look a place, the rumours worth most first,
    /// `denied_per_night` at most; a place seen bearing again since is
    /// told among the places instead. A place it still knows holds the
    /// bare record as its own.
    fn deny(&mut self, fire: &Fire, (day, me): (u32, BodyId), memory: &mut Store) -> Vec<RecordId> {
        let mut denials = std::mem::take(&mut self.denials);
        denials.sort_by_key(|d| (d.place, std::cmp::Reverse(d.day)));
        denials.dedup_by_key(|d| d.place);
        denials.sort_by_key(|d| (std::cmp::Reverse(d.worth_kj), d.place));
        let most = usize::try_from(fire.denied_per_night).unwrap_or(usize::MAX);
        let mut denied = Vec::new();
        for denial in denials {
            let known = self.places.get_mut(&denial.place);
            if known
                .as_ref()
                .is_some_and(|place| place.kinds.iter().any(|seen| seen.holding > 0))
            {
                continue;
            }
            if denied.len() >= most {
                if let Some(place) = known {
                    place.rumour_kj = 0;
                }
                continue;
            }
            let (id, _) = memory.intern(Record::Place {
                place: denial.place,
                day: denial.day,
                witness: me,
                states: denial.states,
            });
            if let Some(place) = known {
                memory.hold(id);
                place.rumour_kj = 0;
                if let Some(old) = place.access.replace(Access {
                    record: id,
                    by: me,
                    day,
                }) {
                    memory.release(old.record);
                }
            }
            denied.push(id);
        }
        denied
    }

    /// `me` hears `record` from `teller` at the fire (D55) with
    /// `credit` in it, and gains an access if it keeps it: a place heard
    /// enters its places as what the teller said, worth less by the
    /// credit, if it holds no later record of that place (its own look
    /// included) and the place is worth remembering from its home; a
    /// water heard joins the drinking places it knows; a kept way heard
    /// joins its heard ways. Whether it kept an access.
    fn hear(
        &mut self,
        fire: &Fire,
        food: &Food,
        (_camp, day): (Pos, u32),
        (credit, record, teller): (u8, RecordId, BodyId),
        memory: &mut Store,
        rules: &Content,
    ) -> bool {
        let access = Access {
            record,
            by: teller,
            day,
        };
        match memory.get(record) {
            Some(Record::Place {
                place: key,
                day: rec_day,
                states,
                ..
            }) => {
                let (key, rec_day, states) = (*key, *rec_day, states.clone());
                if let Some(place) = self.places.get(&key) {
                    // The latest by its day, the smaller number at a tie;
                    // its own look later than the record is the latest.
                    let own_later = place.looked_day.is_some_and(|d| d > rec_day);
                    let held_later = place
                        .access
                        .and_then(|a| memory.get(a.record).map(|r| (r.day(), a.record)))
                        .is_some_and(|(d, id)| d > rec_day || (d == rec_day && id <= record));
                    if own_later || held_later {
                        return false;
                    }
                }
                // A kind told bearing there was in season on the record's
                // day: the crop the teller saw (amended 1 December 2026).
                for &(kind, bucket) in &states {
                    if bucket > 0 {
                        self.seasons.learn(kind, food.last(kind), rec_day, true);
                    }
                }
                let place = self.places.entry(key).or_default();
                place.kinds = states
                    .iter()
                    .map(|&(kind, bucket)| {
                        let held = u16::try_from(fire.held_of(bucket)).unwrap_or(u16::MAX);
                        Seen {
                            kind,
                            plants: held.max(
                                place
                                    .kinds
                                    .iter()
                                    .find(|s| s.kind == kind)
                                    .map_or(0, |s| s.plants),
                            ),
                            holding: held,
                            best_kj: heard_kj(food, kind, bucket, credit),
                        }
                    })
                    .collect();
                place.spent.clear();
                place.not_before = None;
                if let Some(old) = place.access.replace(access) {
                    memory.release(old.record);
                }
                memory.hold(record);
                // Worth remembering from the camp, or forgotten at once.
                trim_places(food, rules, self, memory);
                self.places
                    .get(&key)
                    .is_some_and(|p| p.access == Some(access))
            }
            Some(Record::Water {
                chunk,
                stand,
                water,
                ..
            }) => {
                let (chunk, place) = (
                    *chunk,
                    DrinkingPlace {
                        stand: *stand,
                        water: *water,
                    },
                );
                if self.water.contains_key(&chunk) {
                    return false;
                }
                self.water.insert(chunk, place);
                trim_water(self, rules);
                false
            }
            Some(Record::Trial { .. } | Record::Deed { .. }) => {
                // Kept or given up: a kept way to copy or try, a lesson
                // either way (D50, amended); a novelty of the hands, a
                // deed to try (D57, 25 November 2026).
                memory.hold(record);
                self.hold_way(access, fire, memory);
                true
            }
            _ => false,
        }
    }

    /// The place `key` was looked at by `me` since it heard of it (D55):
    /// corrected at this first look. What it sees as the record says: the
    /// record is its own now. Otherwise the access is dropped, and if the
    /// record told food where none is, the rumour is dispelled
    /// ([`News::Dispelled`]); the place as seen is told tonight.
    #[allow(clippy::too_many_arguments, reason = "one look at one place heard of")]
    fn correct(
        &mut self,
        key: PlaceKey,
        me: BodyId,
        fire: &Fire,
        food: &Food,
        memory: &mut Store,
        news: &mut Vec<News>,
        now: u64,
    ) {
        let Some(place) = self.places.get_mut(&key) else {
            return;
        };
        let Some(access) = place.access.filter(|a| !a.is_own(me)) else {
            return;
        };
        if place.looked_day.is_none() {
            return;
        }
        let Some(Record::Place { states, .. }) = memory.get(access.record) else {
            return;
        };
        if *states == place.states(fire) {
            place.access = Some(Access { by: me, ..access });
            return;
        }
        let told_food = states.iter().any(|&(_, bucket)| bucket > 0);
        let found_food = place.kinds.iter().any(|s| s.holding > 0);
        place.rumour_kj = states
            .iter()
            .map(|&(kind, bucket)| heard_kj(food, kind, bucket, 100))
            .max()
            .unwrap_or(0);
        place.access = None;
        memory.release(access.record);
        if told_food && !found_food {
            self.denials.push(Denial {
                place: key,
                day: place.looked_day.unwrap_or(0),
                states: place.states(fire),
                worth_kj: place.rumour_kj,
            });
            // Away from the fire for days, it keeps the worth most.
            let most = usize::try_from(fire.denied_per_night).unwrap_or(usize::MAX);
            if self.denials.len() > most.saturating_mul(4).max(1) {
                self.denials
                    .sort_by_key(|d| (std::cmp::Reverse(d.worth_kj), d.place));
                self.denials.truncate(most);
            }
            news.push(News::Dispelled {
                body: me,
                place: key,
                record: access.record,
                from: access.by,
                at: now,
            });
        }
    }

    /// The places it knows of (D53): seen for itself, drafts and records
    /// alike, or heard of (D55).
    pub fn places_known(&self) -> impl Iterator<Item = PlaceKey> + '_ {
        self.places.keys().copied()
    }

    /// The accesses it holds to places (D55), by place: its beliefs.
    pub fn believes(&self) -> impl Iterator<Item = (PlaceKey, Access)> + '_ {
        self.places
            .iter()
            .filter_map(|(key, place)| place.access.map(|a| (*key, a)))
    }

    /// The kept ways it heard (D55), the oldest first.
    pub fn heard_ways(&self) -> &[Access] {
        &self.heard_ways
    }
}

/// Past the content's `thought.places_remembered`, the places worth
/// least from its home in walking time are forgotten, their accesses
/// dropped (D53, D55). From its home, not from where it looks (24 November
/// 2026, the brain in walking time): the notebook followed the body, so a
/// far find was forgotten on the way back.
fn trim_places(food: &Food, rules: &Content, mind: &mut Mind, memory: &mut Store) {
    let keep = places_remembered(rules);
    if mind.places.len() <= keep {
        return;
    }
    let (half, side) = (mind.walk_worth(), place_side(rules));
    let mut ranked: Vec<Rank> = mind
        .places
        .iter()
        .map(|(key, place)| {
            rank_place(
                (food, &mind.seasons),
                mind.ways.home,
                half,
                side,
                *key,
                place,
            )
        })
        .collect();
    ranked.select_nth_unstable(keep);
    let gone: Vec<PlaceKey> = ranked[keep..].iter().map(|(_, key)| *key).collect();
    for key in gone {
        let tiles = far(place_centre(key, side), mind.ways.home);
        mind.forgotten.0 += 1;
        mind.forgotten.1 += u64::try_from(tiles).unwrap_or(0).isqrt();
        mind.forget_place(key, memory);
    }
}

/// Kept small ([`MEMORY_PLACES`]): the drinking places nearest in walking
/// time to its home or to a place of its notebook (24 November 2026, the
/// brain in walking time: the nearest the camp were kept, so the water by
/// a far grove was forgotten first and the grove's grade lacked it). One
/// clock for all its walks, so the nearest in tiles is the nearest in time.
fn trim_water(mind: &mut Mind, rules: &Content) {
    if mind.water.len() <= MEMORY_PLACES {
        return;
    }
    let side = place_side(rules);
    let mut known: Vec<Pos> = mind
        .places
        .keys()
        .map(|&key| place_centre(key, side))
        .collect();
    known.push(mind.ways.home);
    let mut ranked: Vec<(i64, ChunkPos)> = mind
        .water
        .iter()
        .map(|(chunk, place)| {
            let nearest = known
                .iter()
                .map(|&at| far(place.stand, at))
                .min()
                .unwrap_or(i64::MAX);
            (nearest, *chunk)
        })
        .collect();
    ranked.select_nth_unstable(MEMORY_PLACES);
    for (_, chunk) in &ranked[MEMORY_PLACES..] {
        mind.water.remove(chunk);
    }
}

/// How far from the camp the camp's water is looked for, in tiles.
pub const CAMP_WATER_TILES: i32 = 2048;

/// The minds of the bodies the brain pilots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brains {
    minds: BTreeMap<BodyId, Mind>,
    seed: u64,
    /// Each camp's water, found once: its nearest drinking place.
    camp_water: BTreeMap<Pos, Option<DrinkingPlace>>,
    /// The trees and plants bearing food of each chunk a body looked at,
    /// placed once for all the minds: they never change (no felling yet),
    /// and placing a chunk's plants costs a few milliseconds.
    bearers: Placed,
    /// The places to drink at of each chunk a body looked at, found once
    /// for all the minds: the map never changes under a world.
    shores: Lru<ChunkPos, Vec<Shore>>,
    /// The content's kinds bearing food, numbered, and what each bears now.
    food: Food,
    /// The minds whose last look left chunks `unseen`, learnt at the next
    /// turns ([`Brains::learn_unseen`]): the others are not swept.
    pending: BTreeSet<BodyId>,
    /// How much the brains think a game second at most
    /// ([`THOUGHT_WORK_PER_SECOND`]).
    work_per_second: u64,
    /// Work spent past the last turn's share, repaid by the next.
    owed: u64,
    /// The first mind left waiting by the last turn: the next turn starts
    /// with it.
    next: Option<BodyId>,
    /// How many due minds the last turn left waiting.
    waiting: usize,
    /// The work the last turn did.
    work: u64,
    /// What the trials told since the last [`Brains::news`] (D50).
    news: Vec<News>,
    /// The night fell this turn: the minds close their day after the
    /// dead are let go.
    dusk: bool,
    /// The day started this turn: the night's fires are held before the
    /// minds think ([`Brains::vigil`]).
    dawn: bool,
    /// The well (D55): every record, written once.
    memory: Store,
    /// Each camp's hearth: the nights of its last `fire.hearth_seasons`
    /// ([`Fire::hearth_nights`]), the oldest first.
    hearths: BTreeMap<Pos, Vec<RecordId>>,
    /// Who lay down at each camp tonight, by the place of their home at
    /// dusk (`place_tiles`, D55 amended 24 November 2026): the fire's
    /// circle, neighbours a few metres apart sharing one.
    at_fire: BTreeMap<PlaceKey, BTreeSet<BodyId>>,
    /// The groups of the day (D56), by their caller.
    groups: BTreeMap<BodyId, Group>,
    /// The day's groups as they came home, told at the next fire (D56,
    /// PR 1 ter): each caller, its members, how many came back fed, how
    /// many empty.
    accounts: Vec<Account>,
    /// Whether nightfall tells why each stopped gathering
    /// ([`News::Stopped`]): a measure the vivarium asks for (lot 5b).
    measure_stops: bool,
    /// Each hearth's reserve of food (D58).
    reserves: pooling::Reserves,
    /// The infants each carrier carries, with a mind, as of the last
    /// nightfall: they keep the way it walks (D53, amended 25 November
    /// 2026).
    carried: BTreeMap<BodyId, Vec<BodyId>>,
    /// The wall time the learning took (D59), in nanoseconds: a measure.
    learning_nanos: u64,
    /// The corpse of each body dead, known as its own by who sees it
    /// (D56, amended 27 November 2026); empty without the search.
    corpses: BTreeMap<BodyId, ItemId>,
    /// The kin who have not learnt a death yet (D59, amended 29 November
    /// 2026: no telepathy): (kin, dead, its problem).
    unmourned: Vec<(BodyId, BodyId, u8)>,
    /// The deaths told at the fire this turn: (listener, dead).
    told_dead: Vec<(BodyId, BodyId)>,
    /// The spouses who have not learnt their spouse's death yet (D49,
    /// amended 1 December 2026): (spouse, dead, the tick of the death).
    unwidowed: Vec<(BodyId, BodyId, u64)>,
    /// The infants lying alone, and the tick each was first seen so by
    /// the brain (a measure of how long they lay).
    left_lying: BTreeMap<BodyId, u64>,
    /// The spouses who learnt it this turn, for the world to widow
    /// ([`Brains::take_widowed`]).
    widowed: Vec<BodyId>,
    /// The minds on a search.
    searching: BTreeSet<BodyId>,
    /// The wall time the search took, in nanoseconds: a measure.
    search_nanos: u64,
}

/// A group's return, told at the next fire (D56, PR 1 ter): its caller,
/// its members, and of the members its caller saw back at nightfall
/// (amended 29 November 2026: no telepathy), how many, how many fed, how
/// many empty.
type Account = (BodyId, Vec<BodyId>, (u32, u32, u32));

/// The content's kinds of trees and plants bearing food, numbered, and
/// what each bears at one tick: a thought weighs hundreds of plants, and
/// reading the content's crops by their names for each of them cost most
/// of it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Food {
    /// The kinds, in the order of their first food crop in the content.
    kinds: Vec<String>,
    /// Each kind's number.
    numbers: BTreeMap<String, u16>,
    /// Each kind's food crops, by their place in the content, in its order.
    crops: Vec<Vec<usize>>,
    /// What an hour of each kind gives at best, in kilojoules: of its best
    /// crop ([`kj_per_hour`]).
    best_kj: Vec<u64>,
    /// What an hour gives of each crop of the content, in kilojoules: of
    /// its kind's best crop giving the same.
    crop_kj: Vec<u64>,
    /// Numbered from the content already.
    ready: bool,
    /// The tick `now` is for.
    tick: Option<u64>,
    /// What each kind bears at `tick`, if anything (the first of its food crops in season, in the content's order).
    now: Vec<Option<Bears>>,
    /// How many times a crop came on since the brains began (D53,
    /// amended 25 November 2026): a kind bearing again, or a new crop of
    /// it. A measure of the world since 1 December 2026: a body holds its
    /// own ([`Seasons::comings`]).
    comings: u32,
    /// What each kind bore last, now or before: the crop a teller saw
    /// (amended 1 December 2026).
    last: Vec<Option<Bears>>,
    /// The tick each kind's crop last came on or ended: a measure of how
    /// late a body learns it ([`News::SeasonLearnt`]).
    changed: Vec<u64>,
}

/// What a kind bears now: the crop, its year, what an hour of it gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bears {
    /// The crop, by its place in the content.
    crop: usize,
    /// The crop's year.
    year: u64,
    /// What an hour of it gives, in kilojoules.
    kj: u64,
}

impl Food {
    /// Numbers the kinds of `rules` bearing food, once.
    fn ready(&mut self, rules: &Content) {
        if self.ready {
            return;
        }
        self.ready = true;
        for (i, crop) in rules.crops.iter().enumerate() {
            if !is_food(rules, &crop.gives) {
                continue;
            }
            if !self.numbers.contains_key(&crop.on) {
                let number = u16::try_from(self.kinds.len()).expect("fewer kinds than that");
                self.numbers.insert(crop.on.clone(), number);
                self.kinds.push(crop.on.clone());
                self.crops.push(Vec::new());
                self.best_kj.push(kj_per_hour(rules, &crop.on, None));
            }
            let kind = usize::from(self.numbers[&crop.on]);
            self.crops[kind].push(i);
        }
        self.crop_kj = rules
            .crops
            .iter()
            .map(|crop| kj_per_hour(rules, &crop.on, Some(&crop.gives)))
            .collect();
    }

    /// What each kind bears at the world's tick, worked out once a tick.
    fn refresh(&mut self, world: &World, rules: &Content) {
        self.ready(rules);
        let tick = world.tick();
        if self.tick == Some(tick.0) {
            return;
        }
        self.tick = Some(tick.0);
        let now = self
            .crops
            .iter()
            .map(|crops| {
                crops.iter().find_map(|&i| {
                    let year = crops::in_season(&rules.crops[i], world.calendar(), tick)?;
                    Some(Bears {
                        crop: i,
                        year,
                        kj: self.crop_kj[i],
                    })
                })
            })
            .collect::<Vec<Option<Bears>>>();
        let came = now.iter().enumerate().any(|(i, new)| {
            new.is_some_and(|n| {
                self.now
                    .get(i)
                    .copied()
                    .flatten()
                    .is_none_or(|o| (o.crop, o.year) != (n.crop, n.year))
            })
        });
        if came && !self.now.is_empty() {
            self.comings = self.comings.wrapping_add(1);
        }
        self.last.resize(now.len(), None);
        self.changed.resize(now.len(), tick.0);
        for (i, new) in now.iter().enumerate() {
            let old = self.now.get(i).copied().flatten();
            if old.map(|o| (o.crop, o.year)) != new.map(|n| (n.crop, n.year)) {
                self.changed[i] = tick.0;
            }
            if new.is_some() {
                self.last[i] = *new;
            }
        }
        self.now = now;
    }

    /// What `kind` bore last, now or before.
    fn last(&self, kind: u16) -> Option<Bears> {
        self.last.get(usize::from(kind)).copied().flatten()
    }

    /// What `kind` bears at the tick last [refreshed](Self::refresh).
    fn now(&self, kind: u16) -> Option<Bears> {
        self.now.get(usize::from(kind)).copied().flatten()
    }

    /// `kind`'s id.
    #[cfg(test)]
    fn name(&self, kind: u16) -> &str {
        &self.kinds[usize::from(kind)]
    }
}

/// A chunk's trees and plants bearing a crop as the brains hold them:
/// the world's own, held once with it, and beside each its kind's number
/// ([`Food::numbers`]), [`NOT_FOOD`] for one bearing no food.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Held {
    bearers: Arc<[Bearer]>,
    kinds: Box<[u16]>,
}

/// The kind's number of a bearer whose crops are not food.
const NOT_FOOD: u16 = u16::MAX;

impl Held {
    /// The chunk's bearers of food, each with its kind's number.
    fn food(&self) -> impl Iterator<Item = (&Bearer, u16)> {
        self.bearers
            .iter()
            .zip(&self.kinds)
            .filter_map(|(bearer, &kind)| (kind != NOT_FOOD).then_some((bearer, kind)))
    }
}

/// A tile a body may stand on to drink from the water around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shore {
    /// Where to stand.
    stand: Pos,
    /// Which of the tiles around it, [`READING`]'s, are drinkable: a bit each.
    water: u16,
}

/// A tile and its eight neighbours in reading order: the order in which
/// a look over the tiles in sight meets the water around a tile.
const READING: [(i32, i32); 9] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (0, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// The tiles of `chunk` a body may stand on to drink, in reading order.
fn shores_in(map: &Map, rules: &Content, chunk: ChunkPos) -> Vec<Shore> {
    let side = i32::try_from(CHUNK_SIZE).expect("small chunk side");
    let origin = chunk.origin();
    // The chunk and a tile around it: drinkable or not.
    let wide = side + 2;
    let wet: Vec<bool> = (-1..=side)
        .flat_map(|y| (-1..=side).map(move |x| (x, y)))
        .map(|(x, y)| {
            map.get(Pos::new(origin.x + x, origin.y + y))
                .is_some_and(Terrain::is_drinkable)
        })
        .collect();
    let mut shores = Vec::new();
    for y in 0..side {
        for x in 0..side {
            let mut water = 0u16;
            for (bit, (dx, dy)) in READING.iter().enumerate() {
                let i = usize::try_from((y + 1 + dy) * wide + x + 1 + dx).expect("inside");
                if wet[i] {
                    water |= 1 << bit;
                }
            }
            let stand = Pos::new(origin.x + x, origin.y + y);
            if water != 0 && walkable(map, rules, stand) {
                shores.push(Shore { stand, water });
            }
        }
    }
    shores
}

/// The trees and plants bearing food of the chunks the minds looked at,
/// and how many more this turn may place.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Placed {
    /// Bounded, the least lately used going first: the land the minds
    /// saw grows with their wanderings.
    chunks: Lru<ChunkPos, Held>,
    /// Chunks this turn may still place ([`COLD_CHUNKS_PER_SECOND`]).
    left: u64,
}

/// How many chunks the turn after the tick `now` may place: the
/// second's [`COLD_CHUNKS_PER_SECOND`], spread evenly over its ticks.
fn cold_chunks_at(world: &World, now: u64) -> u64 {
    tick_share(world, now, COLD_CHUNKS_PER_SECOND)
}

/// The tick `now`'s share of `per_second`, spread evenly over the second's
/// ticks: the shares of a second's ticks add up to it.
fn tick_share(world: &World, now: u64, per_second: u64) -> u64 {
    let tps = u64::from(world.calendar().ticks_per_second()).max(1);
    now * per_second / tps - now.saturating_sub(1) * per_second / tps
}

impl Placed {
    fn new() -> Self {
        Self {
            chunks: Lru::new(BEARER_CHUNKS),
            left: u64::MAX,
        }
    }

    /// The trees and plants bearing food of `chunk`; placed now if they
    /// are not yet and the turn allows one more, else `None`.
    fn get(&mut self, world: &World, food: &Food, chunk: ChunkPos) -> Option<&Held> {
        if !self.chunks.contains(&chunk) {
            if self.left == 0 {
                return None;
            }
            self.left -= 1;
            self.chunks
                .insert(chunk, food_bearers_in(world, food, chunk));
        }
        self.chunks.get(&chunk)
    }

    /// Places `chunk`'s now, out of any turn's count.
    fn warm(&mut self, world: &World, food: &Food, chunk: ChunkPos) {
        if !self.chunks.contains(&chunk) {
            self.chunks
                .insert(chunk, food_bearers_in(world, food, chunk));
        }
    }

    /// The trees and plants bearing food of `chunk`, placed now if need be
    /// out of any turn's count: a body arrived at a place it saw, whose
    /// chunk is all but always placed.
    fn held(&mut self, world: &World, food: &Food, chunk: ChunkPos) -> &Held {
        self.warm(world, food, chunk);
        self.chunks.get(&chunk).expect("just placed")
    }
}

/// Is `material` food?
fn is_food(rules: &Content, material: &str) -> bool {
    rules.material(material).is_some_and(|m| m.food.is_some())
}

/// The trees and plants of `chunk` bearing a crop, as the world places
/// them, each with its kind's number among the kinds bearing food.
fn food_bearers_in(world: &World, food: &Food, chunk: ChunkPos) -> Held {
    let bearers = world.bearers_in(chunk);
    let kinds = bearers
        .iter()
        .map(|b: &Bearer| food.numbers.get(&*b.kind).copied().unwrap_or(NOT_FOOD))
        .collect();
    Held { bearers, kinds }
}

/// Whether it is too dark on `at` to see fruit within a hand's reach: the
/// night as a body perceives it (1 December 2026), early under the trees,
/// late, or not at all, under a full moon. Without a light in the
/// content, the night by the hour.
fn too_dark(world: &World, rules: &Content, at: Pos) -> bool {
    match (
        rules.movement.light.as_ref(),
        world.seen_mm(at, rules, true),
    ) {
        (Some(light), Some(mm)) => mm < light.reach_mm,
        _ => world.is_night(rules),
    }
}

/// How far a body standing on `at` sees by day, in tiles: its terrain's
/// sight. A way kept is thinned by it: walked, it was mostly walked by
/// day.
fn day_sight_at(map: &Map, rules: &Content, at: Pos) -> i32 {
    i32::try_from(
        map.get(at)
            .map_or(1, |terrain| rules.movement.sight_tiles(terrain)),
    )
    .unwrap_or(1)
}

/// How far a body standing on `at` sees, in tiles: its terrain's sight
/// by day, shortened by the dark ([`World::seen_tiles`], 1 December
/// 2026), never under the next tile, felt if not seen.
fn sight_at(world: &World, rules: &Content, at: Pos) -> i32 {
    let day = world
        .map()
        .get(at)
        .map_or(1, |terrain| rules.movement.sight_tiles(terrain));
    i32::try_from(day.min(world.seen_tiles(at, rules)).max(1)).unwrap_or(1)
}

/// How far a body standing on `at` sees the trees and plants bearing
/// food, in tiles: its sight, and no farther than the content's
/// `thought.plant_sight_tiles` (D53: a bush is told from the grass closer
/// than a lake or a walker; sight 60 on grass read 18 chunks a look, and
/// placing their plants was the brain's first cost). By night, no farther
/// than fruit among leaves is seen ([`World::seen_mm`], 1 December 2026):
/// the colours gone, a bearing bush is told from a bare one only near.
fn plant_sight_at(world: &World, rules: &Content, at: Pos) -> i32 {
    let fruit = world
        .seen_mm(at, rules, true)
        .map_or(i32::MAX, |mm| i32::try_from(mm / 1000).unwrap_or(i32::MAX));
    sight_at(world, rules, at)
        .min(i32::try_from(rules.needs.thought.plant_sight_tiles).unwrap_or(1))
        .min(fruit.max(1))
}

impl Brains {
    /// Asks nightfall to tell why each stopped gathering and what it
    /// carried ([`News::Stopped`]): a measure of the review (lot 5b).
    pub fn measure_stops(&mut self) {
        self.measure_stops = true;
    }

    /// No minds yet; `seed` chooses where they go looking.
    pub fn new(seed: u64) -> Self {
        Self {
            minds: BTreeMap::new(),
            seed,
            camp_water: BTreeMap::new(),
            bearers: Placed::new(),
            shores: Lru::new(BEARER_CHUNKS),
            food: Food::default(),
            pending: BTreeSet::new(),
            work_per_second: THOUGHT_WORK_PER_SECOND,
            owed: 0,
            next: None,
            waiting: 0,
            work: 0,
            news: Vec::new(),
            dusk: false,
            dawn: false,
            memory: Store::new(),
            hearths: BTreeMap::new(),
            at_fire: BTreeMap::new(),
            groups: BTreeMap::new(),
            accounts: Vec::new(),
            measure_stops: false,
            reserves: pooling::Reserves::default(),
            carried: BTreeMap::new(),
            learning_nanos: 0,
            corpses: BTreeMap::new(),
            unmourned: Vec::new(),
            told_dead: Vec::new(),
            unwidowed: Vec::new(),
            left_lying: BTreeMap::new(),
            widowed: Vec::new(),
            searching: BTreeSet::new(),
            search_nanos: 0,
        }
    }

    /// The brain pilots `body` from now on: it thinks at the next turn.
    /// Born at the camp, it knows **where the camp drinks**: the drinking
    /// place nearest the camp, within [`CAMP_WATER_TILES`] (the tribe's
    /// knowledge of its land, until knowledge is passed on by people, V3).
    pub fn adopt(&mut self, world: &World, rules: &Content, body: BodyId) {
        self.adopt_at(world, rules, body, world.map().camp());
    }

    /// The same, the body's home being the camp at `home` (a tribe's own
    /// camp, D41: the vivarium's two tribes live on two camps).
    /// The trees and plants in sight of the camp and of the body are
    /// placed now, not at the first turn (2.5 to 3.5 ms a chunk, some
    /// twenty-five chunks).
    pub fn adopt_at(&mut self, world: &World, rules: &Content, body: BodyId, home: Pos) {
        self.adopt_with(world, rules, body, home, true);
    }

    /// A newborn of `mother` (D41 and D60, amended 29 November 2026: no
    /// telepathy): its home is its mother's (the camp she lives at, not
    /// her tribe's first one), and it is given no drinking place. It
    /// knows the place it is born in by looking, and learns more by being
    /// carried and seeing, or by being told at the fire. Without a mind
    /// for its mother, its home is where it is born.
    pub fn adopt_born(&mut self, world: &World, rules: &Content, body: BodyId, mother: BodyId) {
        let home = self
            .minds
            .get(&mother)
            .map(|m| m.ways.home)
            .or_else(|| world.body(body).map(crate::Body::pos))
            .unwrap_or_else(|| world.map().camp());
        self.adopt_with(world, rules, body, home, false);
    }

    /// [`Brains::adopt_at`], with the camp's water given (`given`) or not.
    fn adopt_with(&mut self, world: &World, rules: &Content, body: BodyId, home: Pos, given: bool) {
        self.food.ready(rules);
        let stands = world.body(body).map(crate::Body::pos);
        for from in std::iter::once(home).chain(stands) {
            let reach = sight_at(world, rules, from) + HOME_TILES;
            let low = Pos::new(from.x - reach, from.y - reach).chunk();
            let high = Pos::new(from.x + reach, from.y + reach).chunk();
            for cy in low.y..=high.y {
                for cx in low.x..=high.x {
                    self.bearers.warm(world, &self.food, ChunkPos::new(cx, cy));
                }
            }
        }
        let water = if given {
            *self
                .camp_water
                .entry(home)
                .or_insert_with(|| nearest_drinking_place(world.map(), rules, home))
        } else {
            None
        };
        let now = world.tick().0;
        let first = now + u64::from(body.0) % wake_spread(world);
        let run_seed = self.seed;
        let mind = self.minds.entry(body).or_insert_with(|| {
            // Its first thought too in its own tick: a tribe born at once
            // does not think all in one.
            let mut mind = Mind::new(home);
            // Its innate will (D50, amended 24 November 2026): a skewed
            // draw from the run's seed and its id, a child's the same way
            // (no inheritance).
            let innate = rules
                .needs
                .trials
                .will_at(scatter::roll(run_seed, purpose::TRIAL_WILL, &[u64::from(body.0)]) % 1001);
            mind.set_innate(innate, &rules.needs.temperance);
            // Its walk on the reference ground, until it feels its own.
            if let Some(b) = world.body(body) {
                let reference = rules.movement.walk_speed_cm_per_s;
                mind.tile_umin = tile_umin(world, paced_cm(rules, b, reference));
            }
            // Its sociability (D53, amended 24 November 2026): even from
            // 0 to 100, from the run's seed and its id, never inherited.
            mind.sociable = u8::try_from(
                scatter::roll(run_seed, purpose::SOCIABILITY, &[u64::from(body.0)]) % 101,
            )
            .unwrap_or(100);
            // Its care for the young's coming days (D58): even in the
            // content's range, from the run's seed and its id, never
            // inherited.
            mind.care = rules.needs.pooling.care_at(
                scatter::roll(run_seed, purpose::HEARTH_CARE, &[u64::from(body.0)]) % 1001,
            );
            if first > now + 1 {
                mind.due = false;
                mind.wake_at = Some(first);
            }
            mind
        });
        // Thirst the new way (D60, second step): nothing is given at
        // birth.
        if let Some(place) = water
            && !rules.needs.objective.as_ref().is_some_and(|o| o.thirst)
        {
            mind.water.insert(place.stand.chunk(), place);
        }
    }

    /// A founding adult's starting memory (D60, second step): "here my
    /// thirst ceased", for the water its camp was born beside, the same
    /// record it would have made by drinking there before the world
    /// began. Nothing without the new way of thirst, or without water by
    /// its camp. Never called for a child or a newborn: they learn it by
    /// living it.
    pub fn start_memory(&mut self, world: &World, rules: &Content, body: BodyId) {
        if !rules.needs.objective.as_ref().is_some_and(|o| o.thirst) {
            return;
        }
        let Some(mind) = self.minds.get_mut(&body) else {
            return;
        };
        let home = mind.ways.home;
        let water = *self
            .camp_water
            .entry(home)
            .or_insert_with(|| nearest_drinking_place(world.map(), rules, home));
        if let Some(place) = water {
            mind.slot.start_with(place, today_u32(world));
        }
    }

    /// The well (D55): every record the minds hold.
    pub fn memory(&self) -> &Store {
        &self.memory
    }

    /// Each camp's hearth (D55): the records of its last nights, the
    /// oldest first.
    pub fn hearths(&self) -> &BTreeMap<Pos, Vec<RecordId>> {
        &self.hearths
    }

    /// The mind of `body`, if the brain pilots it.
    pub fn mind(&self, body: BodyId) -> Option<&Mind> {
        self.minds.get(&body)
    }

    /// `body` knows `deeds` of the hands from now on (D57): the vivarium's
    /// diagnostic founders (`--hands-known`), never the game's. False when
    /// the brain does not pilot it.
    pub fn teach_hands(&mut self, body: BodyId, deeds: Deeds) -> bool {
        let Some(mind) = self.minds.get_mut(&body) else {
            return false;
        };
        for deed in deeds.iter() {
            mind.ways.hands.add(deed);
        }
        true
    }

    /// How many due minds the last turn left waiting for the next
    /// ([`THOUGHT_WORK_PER_SECOND`]): none while the crowd fits.
    pub fn waiting(&self) -> usize {
        self.waiting
    }

    /// The work the last turn did ([`THOUGHT_WORK_PER_SECOND`]'s count).
    pub fn work(&self) -> u64 {
        self.work
    }

    /// The id of the kind numbered `kind` (the brains number them), if the
    /// brains numbered it.
    pub fn kind_name(&self, kind: u16) -> Option<&str> {
        self.food.kinds.get(usize::from(kind)).map(String::as_str)
    }

    /// What each body came to believe of a kind's season since the last
    /// turn, told as news (a measure).
    fn seasons_learnt(&mut self, world: &World) {
        let now = world.tick().0;
        for (&id, mind) in &mut self.minds {
            for (kind, on, told) in std::mem::take(&mut mind.seasons.noted) {
                let truth = self.food.now(kind).is_some() == on;
                let after = truth.then(|| {
                    now.saturating_sub(
                        self.food
                            .changed
                            .get(usize::from(kind))
                            .copied()
                            .unwrap_or(now),
                    )
                });
                self.news.push(News::SeasonLearnt {
                    body: id,
                    kind,
                    on,
                    told,
                    after,
                    at: now,
                });
            }
        }
    }

    /// The bodies that learnt their spouse's death since the last call
    /// (D49, amended 1 December 2026): the world widows them
    /// ([`World::widow`]).
    pub fn take_widowed(&mut self) -> Vec<BodyId> {
        std::mem::take(&mut self.widowed)
    }

    /// What the trials told since the last call (D50): the vivarium
    /// drains it after each turn.
    pub fn news(&mut self) -> Vec<News> {
        std::mem::take(&mut self.news)
    }

    /// Who is gone, and who is due, at the tick `now`: the gone forgotten,
    /// each living mind's gauges read, the due by id.
    fn sweep_minds(&mut self, world: &World, rules: &Content, now: u64) -> Vec<BodyId> {
        // Who is gone, and who is due: the due noted on the way, by their
        // ids, rather than swept again.
        let spread = wake_spread(world);
        let wake_asleep = rules.needs.thought.wake_asleep;
        let mut due: Vec<BodyId> = Vec::new();
        let memory = &mut self.memory;
        let groups = &self.groups;
        // Bodies and minds both by id: one walk through each.
        let (bodies, mut at) = (world.bodies(), 0);
        self.minds.retain(|&id, mind| {
            at += bodies[at..].partition_point(|b| b.id() < id);
            let body = bodies
                .get(at)
                .filter(|b| b.id() == id && b.condition().vitality.points() > 0);
            let Some(body) = body else {
                mind.forget_all(memory);
                return false;
            };
            if body.condition().cold.is_full() {
                mind.cold_night = true;
            }
            let past = pasts_of(body, rules, mind.past.2);
            if past != mind.past {
                // A gauge past a threshold: in its own tick too, as the
                // dawn (a tribe born at once grows hungry at once).
                mind.past = past;
                if wake_asleep || !(past.3 && (!past.1 || past.4)) {
                    mind.wake(id, now, spread);
                } else {
                    // Falling asleep, or a gauge moving in its sleep: no
                    // thought (the audit of wakes, step 2). It drops what
                    // it was about, as its thought asleep did.
                    mind.doing = Doing::Nothing;
                    mind.stopped = false;
                    mind.blocked = None;
                    mind.slot.asleep(now);
                }
            }
            if mind.wake_at.is_some_and(|tick| now >= tick) {
                mind.due = true;
            }
            // Its point of no return may have come (amended 25 November
            // 2026): looked at without a thought, a thought if it came.
            if let Some(at) = mind.turn_at
                && now >= at
            {
                mind.turn_at = None;
                let (here, home) = (body.pos(), mind.ways.home);
                if !too_dark(world, rules, here) && !body.condition().asleep {
                    match turn_due(world, rules, body, (here, home)) {
                        Ok(()) => mind.due = true,
                        Err(next) => mind.turn_at = Some(next),
                    }
                }
            }
            if mind.glance.is_some() {
                glance(world, rules, groups, (id, body), mind, now);
            }
            if mind.due {
                due.push(id);
            }
            true
        });
        due
    }

    /// One turn, after a tick of `world` that produced `events`: the
    /// minds something changed for think, as many as the turn's share of
    /// [`THOUGHT_WORK_PER_SECOND`] allows, and what they decide is given
    /// back by their bodies' ids, to be queued for the next tick. Minds
    /// whose body is gone (dead) are forgotten.
    #[allow(clippy::too_many_lines, reason = "one turn, read in order")]
    pub fn think(
        &mut self,
        world: &World,
        rules: &Content,
        events: &[Event],
    ) -> Vec<(BodyId, Decision)> {
        self.notice(events, world, rules);
        self.hearth_events(events, world, rules);
        self.count_gathers(events, world, rules);
        self.live_problems(events, world, rules);
        self.learn_events(events, world, rules);
        self.search_events(events, rules);
        self.widows(events, world, rules);
        self.seasons_learnt(world);
        self.mourn_known(world, rules);
        self.watch_searches(world, rules);
        let now = world.tick().0;
        self.bearers.left = cold_chunks_at(world, now);
        let chunks = world.map().chunks_wide() as usize * world.map().chunks_high() as usize;
        self.bearers.chunks.widen(chunks);
        self.shores.widen(chunks);
        self.learn_unseen(world, rules);
        let mut due = self.sweep_minds(world, rules, now);
        if std::mem::take(&mut self.dusk) {
            self.close_day(world, rules);
        }
        if std::mem::take(&mut self.dawn) {
            self.vigil(world, rules);
        }
        // The due think, by their ids from the first one the last turn
        // left waiting, while the turn's share of work lasts.
        let cap = tick_share(world, now, self.work_per_second);
        let allowance = cap.saturating_sub(self.owed);
        self.owed = self.owed.saturating_sub(cap);
        let from = self.next.take().unwrap_or(BodyId(0));
        let first = due.partition_point(|&id| id < from);
        due.rotate_left(first);
        let mut decisions = Vec::new();
        let mut land = Land {
            groups: &mut self.groups,
            bearers: &mut self.bearers,
            shores: &mut self.shores,
            food: &mut self.food,
            memory: &mut self.memory,
            news: &mut self.news,
            reserves: &mut self.reserves,
        };
        let mut used = 0;
        self.waiting = 0;
        let mut lay_down = Vec::new();
        let mut pending = Vec::new();
        for (i, &id) in due.iter().enumerate() {
            if used >= allowance {
                self.next = Some(id);
                self.waiting = due.len() - i;
                break;
            }
            let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
                continue;
            };
            mind.due = false;
            mind.wake_at = None;
            mind.glance = None;
            mind.thoughts += 1;
            land.food.refresh(world, rules);
            used += 1 + look(world, rules, id, body.pos(), mind, &mut land);
            if !mind.unseen.is_empty() {
                pending.push(id);
            }
            mind.handwork.idle = false;
            mind.slot.begin();
            let decision = decide_with_arms(world, rules, &mut land, (id, body), mind, self.seed);
            note_busy(world, land.groups, id, mind, decision.as_ref());
            settle_objective(
                world,
                rules,
                (id, body),
                mind,
                decision.is_some(),
                land.news,
            );
            if let Some(decision) = decision {
                problems::thirst_called(mind, body.pos(), &decision);
                if decision.why == Why::Night
                    && matches!(decision.intention, Intention::Sleep { .. })
                {
                    lay_down.push(id);
                }
                // Its hands idle, it leaves where it worked: what it
                // laid at its feet there is taken along first (D57,
                // amended 28 November 2026, fifth round).
                if mind.handwork.idle && handwork::leaves(&decision.intention, body.pos()) {
                    handwork::leave_with(world, rules, (id, body.pos()), mind, land.news);
                }
                decisions.extend(handwork::along(id, mind).map(|taken| (id, taken)));
                decisions.push((id, decision));
            }
            (mind.stopped, mind.blocked) = (false, None);
        }
        self.owed += used.saturating_sub(allowance);
        self.work = used;
        self.pending.extend(pending);
        for id in lay_down {
            if rules.needs.fire.on() {
                self.join_fire(world, rules, id);
            } else {
                self.imitate_at_camp(world, rules, id);
            }
        }
        decisions.sort_by_key(|(id, _)| *id);
        decisions
    }

    /// The infants `carrier` carries live its drink at `at` with it and
    /// keep the place (D47, amended 1 December 2026): a child weaned knows
    /// the waters its carrier drank at, as a child carried two years has
    /// seen them. The same record the carrier makes, by either way of
    /// thirst.
    fn infants_drink(&mut self, world: &World, rules: &Content, carrier: BodyId, at: Pos) {
        let Some(b) = world.body(carrier) else {
            return;
        };
        let place = DrinkingPlace {
            stand: b.pos(),
            water: at,
        };
        let slot = rules.needs.objective.as_ref().filter(|o| o.thirst);
        for infant in self.carried.get(&carrier).into_iter().flatten() {
            let still = world
                .body(*infant)
                .is_some_and(|i| i.carried_by() == Some(carrier));
            let Some(mind) = self.minds.get_mut(infant).filter(|_| still) else {
                continue;
            };
            if let Some(slot) = slot {
                mind.slot
                    .quenched_at(place, today_u32(world), slot.water_places as usize);
            } else {
                mind.water.entry(place.stand.chunk()).or_insert(place);
                trim_water(mind, rules);
            }
        }
    }

    /// What each body gathered this tick goes to its day's count (D50);
    /// the nightfall is noted for [`Brains::close_day`].
    fn count_gathers(&mut self, events: &[Event], world: &World, rules: &Content) {
        let side = place_side(rules);
        let grove = grove_side(rules);
        let now = world.tick().0;
        let per_day = world.calendar().ticks_per_day().max(1);
        for (index, event) in events.iter().enumerate() {
            match event {
                Event::NightFell { .. } => self.dusk = true,
                Event::DayStarted { .. } => self.dawn = true,
                Event::BodyMoved { body, to, .. } => {
                    if let Some(mind) = self.minds.get_mut(body) {
                        mind.walked_today += 1;
                        mind.walked_to(world.map(), *to);
                        mind.from_home = if place_of(*to, side) == place_of(mind.ways.home, side) {
                            0
                        } else {
                            mind.from_home + 1
                        };
                    }
                    // The infants it carries go its way, and keep it for
                    // the day they are weaned (D53, amended 25 November
                    // 2026).
                    for infant in self.carried.get(body).into_iter().flatten() {
                        let still = world
                            .body(*infant)
                            .is_some_and(|b| b.carried_by() == Some(*body));
                        if let (true, Some(mind)) = (still, self.minds.get_mut(infant)) {
                            mind.walked_to(world.map(), *to);
                        }
                    }
                }
                Event::BodyDrank { body, at } => {
                    self.infants_drink(world, rules, *body, *at);
                    if let (Some(mind), Some(b)) = (self.minds.get_mut(body), world.body(*body)) {
                        // "Here my thirst ceased" (D60, second step): the
                        // record it makes by living it.
                        if let Some(slot) = rules.needs.objective.as_ref().filter(|o| o.thirst) {
                            let place = DrinkingPlace {
                                stand: b.pos(),
                                water: *at,
                            };
                            mind.slot.quenched_at(
                                place,
                                today_u32(world),
                                slot.water_places as usize,
                            );
                        }
                        // Its thirst since its last drink, in per cent of
                        // a day's: a drink at most a day's.
                        let since = now.saturating_sub(std::mem::replace(&mut mind.drank_at, now));
                        let mut gains = [0; SENSES];
                        gains[Sense::Water as usize] = (since * 1000 / per_day).min(1000);
                        let saved = walk_permille(rules, b, mind.from_home * 2);
                        mind.drinks.from_home = Some(
                            mind.drinks
                                .from_home
                                .map_or(mind.from_home, |d| d.min(mind.from_home)),
                        );
                        let spot = place_of(b.pos(), side);
                        mind.acted_at((spot, false, spot), saved, gains);
                        // At a bank (D53, amended 29 November 2026): a
                        // drink from a hollow is told again by the event
                        // that follows.
                        let hollow = matches!(
                            events.get(index + 1),
                            Some(Event::DrankFrom { body: who, .. }) if who == body
                        );
                        if !hollow
                            && let Some(act) = mind
                                .day_places
                                .iter_mut()
                                .find(|a| a.place == spot && !a.grove)
                        {
                            act.banks += 1;
                        }
                    }
                }
                Event::WorkStopped {
                    body, gives, grams, ..
                } => {
                    if let Some(mind) = self.minds.get_mut(body)
                        && let Some(food) = rules.material(gives).and_then(|m| m.food)
                    {
                        let kj = u64::from(food.energy_kj(*grams));
                        mind.gathered_today_kj += kj;
                        if let Some(b) = world.body(*body)
                            && kj > 0
                        {
                            let mut gains = [0; SENSES];
                            gains[Sense::Food as usize] =
                                kj * 1000 / need_kj_per_day(rules, b).max(1);
                            let saved = walk_permille(rules, b, mind.from_home * 2);
                            mind.acted_at(
                                (place_of(b.pos(), grove), true, place_of(b.pos(), side)),
                                saved,
                                gains,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The day's groups end at nightfall (D56), each told.
    fn end_groups(&mut self, now: u64, ticks_per_second: u64) {
        let groups = std::mem::take(&mut self.groups);
        let together = TOGETHER_SECONDS * ticks_per_second;
        self.news.extend(
            groups
                .iter()
                .map(|(&leader, g)| g.ended_news(leader, now, together)),
        );
    }

    /// The nightfall closes every mind's day (D50): its gather and every
    /// distress of the day (thin, thirsty, hungry, cold the night before,
    /// bare) go to its days, its distress is counted, a trial under way
    /// long enough is judged on them all, else one may start; then the children
    /// take their mother's home (their father's without one), the carried
    /// infants their carrier's, and each mind notes its home for the
    /// night's camp-mates.
    #[allow(
        clippy::too_many_lines,
        reason = "each body's day closed in order: kept, told, judged or changed"
    )]
    fn close_day(&mut self, world: &World, rules: &Content) {
        let trials = &rules.needs.trials;
        let per_year = world.calendar().days_per_cycle();
        let seed = self.seed;
        let day = today(world);
        let now = world.tick().0;
        self.food.refresh(world, rules);
        let (kin, season) = temper_today(world, rules, day, &self.minds);
        let ids: Vec<BodyId> = self.minds.keys().copied().collect();
        let follows = self.follows_today(world, rules, day);
        let indirect: BTreeSet<BodyId> = follows
            .iter()
            .filter(|f| f.how != FOLLOW_TOLD && f.fed)
            .map(|f| f.whom)
            .collect();
        for &id in &ids {
            let Some(body) = world.body(id) else {
                continue;
            };
            let mind = self.minds.get_mut(&id).expect("its mind");
            let gathered_kj = std::mem::take(&mut mind.gathered_today_kj);
            if world.is_infant(body, rules) {
                // Carried and nursed: no day of its own yet.
                mind.distress_days = 0;
                mind.cold_night = false;
                continue;
            }
            let c = body.condition();
            let (hungry, thirsty) = (c.hunger.points() >= HUNGRY, c.thirst.points() >= THIRSTY);
            let cold = std::mem::take(&mut mind.cold_night);
            mind.night = Some(night_of(
                world,
                rules,
                (body, gathered_kj, season_of_day(world, day)),
                mind,
            ));
            let ties = std::mem::take(&mut mind.ties_night);
            mind.keep_day(
                trials,
                per_year,
                Day {
                    gathered_kj,
                    thin: c.is_thin(&rules.needs),
                    thirsty,
                    cold,
                    hungry,
                    bare: gathered_kj == 0,
                    ties,
                    toil: if rules.needs.worth.judges() {
                        worth::toil_of(world, rules, world.effort_today(id))
                    } else {
                        0
                    },
                },
            );
            let (day_of, kin_of) = (
                (day, gathered_kj, now),
                (kin.get(&id).copied(), season, indirect.contains(&id)),
            );
            let told = stopped(world, rules, (id, body), mind, now);
            if self.measure_stops {
                self.news.extend(told);
            }
            close_habit(
                (rules, per_year),
                body,
                id,
                mind,
                day_of,
                kin_of,
                &mut self.news,
            );
            mind.distressed(hungry || thirsty || gathered_kj == 0);
            let (due, lapsed) =
                problems::nightfall(rules, (id, day, now, per_year), mind, &mut self.news);
            if let Some(news) = due.and_then(|t| handwork::end_untried(mind, &t, (id, now))) {
                self.news.push(news);
            } else if let Some(trial) = due {
                let memory = &mut self.memory;
                judge_due(
                    (world, rules),
                    (id, day, now, per_year),
                    (body, mind, memory),
                    (&trial, &mut self.news),
                );
            } else if !lapsed && mind.trial.is_none() && mind.calling.is_none() {
                // What it knows bare holds while no crop came on.
                mind.fade_bare(mind.ways.home, mind.seasons.comings);
                let grown = world.age_milli(body) >= 16_000;
                let news = change_or_move(
                    world,
                    rules,
                    (&self.memory, seed),
                    (id, day, now),
                    grown,
                    mind,
                );
                self.news.extend(news);
            }
        }
        self.review_day(world, rules, day, &follows);
        self.end_groups(now, u64::from(world.calendar().ticks_per_second()));
        self.children_follow(world, &ids);
    }

    /// At dawn, before the night is noted, each grown body feels the
    /// company it had (D53, amended 24 November 2026): the others at its
    /// fire's circle, anyone counting alike; and wherever it lay (amended
    /// 25 November 2026, the project lead: "company felt where one actually
    /// sleeps, counting those lying near"), the others asleep within the
    /// fire's reach of it (`trials.imitate_tiles`), at a fire or not: a
    /// band lying out together is not alone. What too few left it lacking enters its
    /// night as [`Sense::Company`], by its sociability
    /// ([`crate::content::Company::lacking_permille`]). Only with the fire
    /// lit: without it there is no gathering to feel. It grades the place
    /// it lies at in its notebook, and nothing else: no order, no trigger.
    fn feel_company(&mut self, world: &World, rules: &Content, circles: &[(Pos, Vec<BodyId>)]) {
        if !rules.needs.fire.on() {
            return;
        }
        let company = &rules.needs.company;
        let day = u32::try_from(today(world).saturating_sub(1)).unwrap_or(u32::MAX);
        let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
        // Who lies where: the living past infancy, asleep.
        let lying: Vec<(BodyId, Pos)> = world
            .bodies()
            .iter()
            .filter(|b| {
                let c = b.condition();
                c.asleep && c.vitality.points() > 0 && !world.is_infant(b, rules)
            })
            .map(|b| (b.id(), b.pos()))
            .collect();
        let mut circle_of: BTreeMap<BodyId, &[BodyId]> = BTreeMap::new();
        for (_, present) in circles {
            for &id in present {
                circle_of.insert(id, present);
            }
        }
        let mut at: BTreeMap<BodyId, u32> = BTreeMap::new();
        // What its night lacked it in company and family by the frame's
        // weights (D61): with whom it sees at dawn, at its fire or within
        // the fire's reach of where it lay.
        let ties_on = worth::weighs_ties(rules);
        let mut nights: BTreeMap<BodyId, worth::Night> = BTreeMap::new();
        let mut young_of: BTreeMap<BodyId, Vec<&Body>> = BTreeMap::new();
        if ties_on {
            for child in world.bodies() {
                if child.condition().vitality.points() > 0 && world.age_milli(child) < 16_000 {
                    for parent in [child.mother(), child.father()].into_iter().flatten() {
                        young_of.entry(parent).or_default().push(child);
                    }
                }
            }
        }
        for b in world.bodies() {
            let (id, here) = (b.id(), b.pos());
            let circle = circle_of.get(&id).copied().unwrap_or(&[]);
            let near = lying
                .iter()
                .filter(|&&(o, p)| o != id && !circle.contains(&o) && within(p, here, reach))
                .count();
            let others = u32::try_from(circle.len().saturating_sub(1) + near).unwrap_or(u32::MAX);
            at.insert(id, others);
            if ties_on {
                let with = |o: &Body| circle.contains(&o.id()) || within(o.pos(), here, reach);
                let spouse = b
                    .spouse()
                    .and_then(|s| world.body(s))
                    .filter(|s| s.condition().vitality.points() > 0);
                let children = young_of.get(&id).map_or(&[][..], Vec::as_slice);
                let spouse_here = spouse.is_some_and(|s| {
                    circle.contains(&s.id())
                        || lying
                            .iter()
                            .any(|&(o, p)| o == s.id() && within(p, here, reach))
                });
                nights.insert(
                    id,
                    worth::Night {
                        others,
                        spouse_here,
                        apart: worth::Apart {
                            spouse: spouse.is_some_and(|s| !with(s)),
                            children: u32::try_from(children.iter().filter(|c| !with(c)).count())
                                .unwrap_or(u32::MAX),
                        },
                    },
                );
            }
        }
        for (&id, mind) in &mut self.minds {
            let Some(night) = mind.night.as_mut() else {
                continue;
            };
            let Some(body) = world.body(id) else {
                continue;
            };
            if body.condition().vitality.points() == 0 || world.is_infant(body, rules) {
                continue;
            }
            let others = at.get(&id).copied().unwrap_or(0);
            night.losses[Sense::Company as usize] = company.lacking_permille(mind.sociable, others);
            if let Some(&lived) = nights.get(&id) {
                mind.ties_night = worth::night_ties(rules, mind.sociable, lived);
                if within(body.pos(), mind.ways.home, reach) {
                    mind.home_night = Some(lived);
                }
            }
            self.news.push(News::Company {
                body: id,
                day,
                others,
                sociable: mind.sociable,
            });
        }
    }

    /// At dawn each notes the night it just slept where it lies (D50, D53
    /// amended 23 November 2026): its notes of every place fade first.
    fn note_nights(&mut self, world: &World, rules: &Content) {
        let side = place_side(rules);
        let grove = grove_side(rules);
        let keep = u64::from(rules.needs.trials.lived_keep_permille);
        let closed = today(world).saturating_sub(1);
        let season = season_of_day(world, closed);
        let closed = u32::try_from(closed).unwrap_or(u32::MAX);
        for (id, mind) in &mut self.minds {
            let Some(mut night) = mind.night.take() else {
                continue;
            };
            let Some(body) = world.body(*id) else {
                continue;
            };
            night.losses[Sense::Warmth as usize] = u64::from(body.condition().cold.points()) * 10;
            let near = |at: Pos| {
                let tiles = u64::try_from(far(at, mind.ways.home)).unwrap_or(0).isqrt();
                mind.walk_milliminutes(tiles) <= GROVE_NEAR_MINUTES * 1000
            };
            let yesterday = yesterday_of(&night, closed, near, grove);
            mind.yesterday = Some(yesterday);
            mind.note_night(place_of(body.pos(), side), &night, keep, (season, side));
        }
    }

    /// The children follow (D50, D47): a child takes its mother's home
    /// (its father's without one), a carried infant its carrier's; then
    /// each mind notes its home for the night's camp-mates.
    fn children_follow(&mut self, world: &World, ids: &[BodyId]) {
        self.carried.clear();
        for &id in ids {
            if let Some(carrier) = world.body(id).and_then(Body::carried_by) {
                self.carried.entry(carrier).or_default().push(id);
            }
        }
        let follow: Vec<(BodyId, Pos)> = ids
            .iter()
            .filter_map(|&id| {
                let body = world.body(id)?;
                let leader = match body.carried_by() {
                    Some(carrier) => carrier,
                    None if world.age_milli(body) < 16_000 => body
                        .mother()
                        .filter(|m| self.minds.contains_key(m))
                        .or_else(|| body.father())?,
                    None => return None,
                };
                let home = self.minds.get(&leader)?.ways.home;
                (home != self.minds.get(&id)?.ways.home).then_some((id, home))
            })
            .collect();
        for (id, home) in follow {
            if let Some(mind) = self.minds.get_mut(&id) {
                mind.ways.home = home;
            }
        }
        for mind in self.minds.values_mut() {
            mind.home_at_dusk = mind.ways.home;
        }
    }

    /// Who followed whom today (D56, PR 1 ter), read at nightfall before
    /// the day closes: each member of a group its caller (gathering), each
    /// who asked at the fire the one it asked (the activity it asked it
    /// for), each who went alone to a place another found and told that
    /// finder (exploring); and how each came back: with a day of its need,
    /// or with nothing.
    fn follows_today(&self, world: &World, rules: &Content, day: u64) -> Vec<Follow> {
        let rep = &rules.needs.reputation;
        if !rep.on() && !rules.needs.decisions.reviews() {
            return Vec::new();
        }
        let gather = activity_index("gather");
        let explore = activity_index("explore");
        let mut follows = Vec::new();
        for (&id, mind) in &self.minds {
            let Some(body) = world.body(id) else {
                continue;
            };
            let Some(plan) = mind.plan.filter(|p| u64::from(p.day) == day) else {
                continue;
            };
            let gathered = mind.gathered_today_kj;
            let need = need_kj_per_day(rules, body);
            let (fed, empty) = (gathered >= need, gathered == 0);
            let kj_percent = u32::try_from(gathered * 100 / need.max(1)).unwrap_or(u32::MAX);
            let mut push = |whom: BodyId, how: u8, activity: u8| {
                if whom != id {
                    follows.push(Follow {
                        body: id,
                        whom,
                        how,
                        activity,
                        fed,
                        empty,
                        kj_percent,
                    });
                }
            };
            if plan.act == Act::Joined
                && !plan.moving
                && let Some(leader) = plan.leader
            {
                push(leader, FOLLOW_JOINED, gather);
            }
            if let Some((asked, activity)) = plan.asked {
                push(asked, FOLLOW_ASKED, activity);
            } else if plan.act == Act::Alone
                && let Some(witness) = plan
                    .place
                    .and_then(|key| mind.places.get(&key))
                    .and_then(|place| place.access)
                    .and_then(|a| self.memory.get(a.record))
                    .and_then(Record::witness)
            {
                push(witness, FOLLOW_TOLD, explore);
            }
        }
        follows
    }

    /// The day reviewed at nightfall (D56, PR 1 ter): each follower's
    /// credit in whom it followed moves (back fed: `seen_gain`; back
    /// empty: `wear`), each caller notes a fact on each member of its
    /// group (it waited for it, it came back with less than a day of its
    /// need), and the groups' returns wait for the next fire's accounts.
    fn review_day(&mut self, world: &World, rules: &Content, day: u64, follows: &[Follow]) {
        let rep = &rules.needs.reputation;
        let dec = &rules.needs.decisions;
        let now = world.tick().0;
        let day32 = u32::try_from(day).unwrap_or(u32::MAX);
        for f in follows {
            let delta = if f.fed {
                i32::try_from(rep.seen_gain).unwrap_or(0)
            } else if f.empty {
                -i32::try_from(rep.wear).unwrap_or(0)
            } else {
                0
            };
            if let Some(mind) = self.minds.get_mut(&f.body) {
                mind.believe(
                    (f.body, f.body),
                    (f.activity, f.whom),
                    delta,
                    (&mut self.memory, rep, day32),
                );
            }
            self.news.push(News::Followed {
                body: f.body,
                whom: f.whom,
                how: f.how,
                fed: f.fed,
                empty: f.empty,
                kj_percent: f.kj_percent,
                at: now,
            });
        }
        let mut accounts = Vec::new();
        for (&leader, g) in self.groups.iter().filter(|(_, g)| g.moves.is_none()) {
            let (mut seen, mut fed, mut empty) = (0, 0, 0);
            let mut facts = Vec::new();
            // What the caller knows of each member's day is what it sees
            // of it at nightfall, back by it with what it brought (no
            // telepathy, amended 29 November 2026): a member out of its
            // sight is not judged. What it brought is what it carries now
            // and what the caller saw it lay at the hearth (amended 1
            // December 2026: never what it ate on the way, unseen).
            let Some(at) = world.body(leader).map(Body::pos) else {
                continue;
            };
            let sight = sight_at(world, rules, at);
            for &m in g.members.iter().skip(1) {
                let (Some(body), Some(mind)) = (world.body(m), self.minds.get(&m)) else {
                    continue;
                };
                if !within(body.pos(), at, sight) {
                    continue;
                }
                let gathered = carried_kj(world, rules, m) + mind.put_seen_kj;
                seen += 1;
                let little = gathered < need_kj_per_day(rules, body);
                fed += u32::from(!little);
                empty += u32::from(gathered == 0);
                let mut flags = 0;
                if g.waited_for.contains(&m) {
                    flags |= FACT_WAITED;
                }
                if little {
                    flags |= FACT_LITTLE;
                }
                facts.push(Fact {
                    who: m,
                    day: day32,
                    flags,
                });
            }
            if dec.reviews()
                && let Some(mind) = self.minds.get_mut(&leader)
            {
                for fact in facts {
                    mind.note(fact, dec.facts_kept);
                }
            }
            let members = g.members.iter().skip(1).copied().collect();
            accounts.push((leader, members, (seen, fed, empty)));
        }
        if rep.on() {
            self.accounts = accounts;
        }
    }

    /// `id` lies down at its camp for the night (D55): it joins the
    /// fire's circle of its camp if it lies within `imitate_tiles` of its
    /// home at dusk. The circle gathers by the home's place
    /// (`place_tiles`, D55 amended 24 November 2026), not by its tile:
    /// neighbours living a few metres apart share one fire. The circle is
    /// read at dawn ([`Brains::vigil`]); whoever sleeps out, collapses on
    /// the way or never reaches the camp before dawn misses the night.
    fn join_fire(&mut self, world: &World, rules: &Content, id: BodyId) {
        if !rules.needs.fire.on() {
            return;
        }
        let (Some(body), Some(mind)) = (world.body(id), self.minds.get(&id)) else {
            return;
        };
        let here = body.pos();
        let camp = mind.home_at_dusk;
        let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
        if (here.x - camp.x).abs() > reach || (here.y - camp.y).abs() > reach {
            return;
        }
        let circle = self
            .at_fire
            .entry(place_of(camp, place_side(rules)))
            .or_default();
        circle.insert(id);
        // The infants it carries lie there with it (D58, amended 1
        // December 2026): one weaned at the dawn is of that hearth.
        circle.extend(self.carried.get(&id).into_iter().flatten().copied());
    }

    /// The night's fires, at dawn (D55): at each camp where two or more
    /// lay down, each present in turn (by its id) tells what changed for
    /// it in the day that closed, at most `told_per_night` things: its
    /// way judged, the water it found, then the places whose state it
    /// found other than the record it held (or saw bearing for the first
    /// time), by their value from the camp; each thing told is a record
    /// found or written once. Each present then hears the others: it
    /// keeps the first `heard_by_age` by its credit in them, the younger
    /// record next, and gains an access to each; a place heard replaces
    /// the record it held for that place only if later dated (the smaller
    /// number at a tie); a kept way heard joins its heard ways. A body in
    /// trial adds the days told by the mates who changed nothing. The
    /// night is written as a record of the camp's hearth, which keeps
    /// `hearth_seasons` of them. Then each present may copy a way it
    /// heard ([`Brains::imitate`]). Nothing here reads the world but the
    /// calendar: last, every mind's places heard age ([`Brains::age_heard`]).
    fn vigil(&mut self, world: &World, rules: &Content) {
        let fire = &rules.needs.fire;
        let side = place_side(rules);
        let at_fire = std::mem::take(&mut self.at_fire);
        // The circles: the living grown at the place of their home at
        // dusk, the camp a place's middle.
        let circles: Vec<(Pos, Vec<BodyId>)> = at_fire
            .into_iter()
            .map(|(key, circle)| {
                let present = circle
                    .into_iter()
                    .filter(|id| {
                        world.body(*id).is_some_and(|b| {
                            b.condition().vitality.points() > 0 && !world.is_infant(b, rules)
                        }) && self
                            .minds
                            .get(id)
                            .is_some_and(|m| place_of(m.home_at_dusk, side) == key)
                    })
                    .collect();
                (place_centre(key, side), present)
            })
            .collect();
        self.feel_company(world, rules, &circles);
        self.note_nights(world, rules);
        self.see_hearths(world, rules, &circles);
        self.learn_at_dawn(world, rules, &circles);
        let accounts = std::mem::take(&mut self.accounts);
        if !fire.on() {
            return;
        }
        self.away_surprise(world, rules, &circles);
        let sat = rules.needs.search.is_some().then(|| circles.clone());
        let dawn = u32::try_from(today(world)).unwrap_or(u32::MAX);
        let day = u32::try_from(today(world).saturating_sub(1)).unwrap_or(u32::MAX);
        let now = world.tick().0;
        for (camp, present) in circles {
            if present.len() < 2 {
                // Nobody to tell: the drafts wait for another night.
                continue;
            }
            let (told, denied, fared) =
                self.fire_tell(world, rules, (camp, side, day, now), &present);
            let full_told = told.iter().any(|&(record, _)| {
                matches!(self.memory.get(record), Some(Record::Place { states, .. })
                    if states.iter().any(|&(_, bucket)| bucket >= 2))
            });
            let learnt = self.fire_hear(world, rules, (camp, day, now), &present, &told, &fared);
            self.fire_accounts(rules, dawn, &present, (&learnt, &accounts));
            self.fire_deny(world, rules, (camp, day, now), &present, &denied);
            // The night, in the hearth: the denials after the slots.
            let (night, _) = self.memory.intern(Record::Night {
                camp,
                day,
                told: told.into_iter().chain(denied).collect(),
                present: present.clone(),
                fared,
            });
            let hearth = self.hearths.entry(camp).or_default();
            hearth.push(night);
            let keep = usize::try_from(fire.hearth_nights(world.calendar().days_per_cycle()))
                .unwrap_or(usize::MAX);
            while hearth.len() > keep {
                let oldest = hearth.remove(0);
                self.memory.release(oldest);
            }
            self.fire_surprise(world, rules, (camp, day, now), &present);
            self.fire_decide(world, rules, (camp, day, now), &present, full_told);
            for &id in &present {
                self.imitate(world, rules, id);
            }
        }
        // Who drew a home of its own and was at no fire: it goes alone,
        // unless it waits for its spouse (D56, amended 24 November 2026).
        let calling: Vec<BodyId> = self
            .minds
            .iter()
            .filter(|(_, m)| m.calling.is_some())
            .map(|(&id, _)| id)
            .filter(|&id| {
                world
                    .body(id)
                    .is_some_and(|b| spouse_away(world, b, &[]).is_none())
            })
            .collect();
        for id in calling {
            self.go_alone(world, rules, (self.seed, dawn), id, (&[], &[]));
        }
        if let Some(circles) = sat {
            self.fire_absent(world, rules, &circles);
        }
        self.age_heard(world, rules);
    }

    /// The surprises of the day that closed, heard at the fire (amended 24
    /// November 2026; the project lead: "une personne qui arrive dans un
    /// endroit et se dit : ici, c'est tellement mieux"). Each present
    /// says what it gathered and where. One whose grove of most food lay
    /// away from its home, and gave there more than the present who stayed
    /// near home gathered that same day (their mean, each in its own need),
    /// by `moving.surprise_permille` or more, lived a surprise: the day is
    /// marked in its notes of that grove and season. It tells it: each other
    /// grown present who holds no notes of its own there, and believes it
    /// (the surprise × its credit in the teller above the threshold), goes
    /// to see it today by the chance of its will
    /// (`moving.see_percent_by_will`): a day gathering there, its own day
    /// to judge by. A tale never moves anyone. The same day is the
    /// yardstick; with no stayer heard (amended 25 November 2026, the
    /// project lead: "a surprise judged also against the body's own usual
    /// days"), each weighs its day against its own usual days of the
    /// season ([`Usual`], what it gathered a day), the day itself among
    /// them; with none yet, no surprise.
    fn fire_surprise(
        &mut self,
        world: &World,
        rules: &Content,
        (camp, day, now): (Pos, u32, u64),
        present: &[BodyId],
    ) {
        let moving = &rules.needs.moving;
        if !moving.on() {
            return;
        }
        let threshold = u64::from(moving.surprise_permille);
        let season = season_of_day(world, u64::from(day));
        let side = place_side(rules);
        let grown = |id: BodyId| world.body(id).is_some_and(|b| world.age_milli(b) >= 16_000);
        let lived: Vec<(BodyId, Yesterday)> = present
            .iter()
            .filter_map(|&id| {
                let y = self.minds.get(&id)?.yesterday?;
                (y.day == day).then_some((id, y))
            })
            .collect();
        // Who stayed near home and gathered there: what near home gave
        // that day. One who gathered nothing tells nothing of it.
        let stayers: Vec<u64> = lived
            .iter()
            .filter(|(_, y)| y.near && y.gathered > 0)
            .map(|(_, y)| y.gathered)
            .collect();
        let n = u64::try_from(stayers.len()).unwrap_or(u64::MAX);
        let stayed = stayers.iter().sum::<u64>().checked_div(n);
        let mut tales: Vec<(u64, BodyId, PlaceKey)> = Vec::new();
        for &(id, y) in &lived {
            let Some((grove, food, spot, _)) = y.grove.filter(|_| !y.near) else {
                continue;
            };
            // The stayers of the same day; with none, its own usual days.
            let Some(mean) = stayed.or_else(|| {
                let usual = &self.minds.get(&id)?.usual[usize::from(season.min(3))];
                (usual.weight > 0).then(|| u64::try_from(usual.mean(usual.gathered)).unwrap_or(0))
            }) else {
                continue;
            };
            let gain = food.saturating_sub(mean);
            if gain < threshold {
                continue;
            }
            if let Some(mind) = self.minds.get_mut(&id) {
                let l = mind.lived_slot(grove, true, (season, side));
                l.surprise_max = l.surprise_max.max(gain);
            }
            let spouse = world
                .body(id)
                .and_then(Body::spouse)
                .filter(|s| present.contains(s) && grown(*s));
            self.news.push(News::Surprised {
                body: id,
                place: grove,
                gain,
                stayers: u32::try_from(n).unwrap_or(u32::MAX),
                stayers_gathered: mean,
                spouse,
                day,
                at: now,
            });
            tales.push((gain, id, spot));
        }
        // The greatest surprise told first; a listener goes to see one.
        tales.sort_by_key(|&(gain, id, _)| (std::cmp::Reverse(gain), id));
        for tale in tales {
            self.tell_surprise(world, rules, (camp, day, now), present, tale);
        }
    }

    /// The surprises of a day that ended away from any fire (amended 25
    /// November 2026: the places found on a trip become candidates for a
    /// move, D56). One who lay down at no circle, whose grove of most food
    /// lay away from its home, weighs its day there against its own usual
    /// days of the season, as at a fire where no stayer was heard; by
    /// `moving.surprise_permille` or more, the day is marked in its notes
    /// of that grove and season. Nobody hears it and nothing is told: it
    /// tells it, if at all, as its own notes, never as a tale.
    fn away_surprise(&mut self, world: &World, rules: &Content, circles: &[(Pos, Vec<BodyId>)]) {
        let moving = &rules.needs.moving;
        if !moving.on() {
            return;
        }
        let threshold = u64::from(moving.surprise_permille);
        let day = u32::try_from(today(world).saturating_sub(1)).unwrap_or(u32::MAX);
        let season = season_of_day(world, u64::from(day));
        let side = place_side(rules);
        let now = world.tick().0;
        let at_fire: BTreeSet<BodyId> = circles
            .iter()
            .flat_map(|(_, present)| present.iter().copied())
            .collect();
        for (&id, mind) in &mut self.minds {
            if at_fire.contains(&id) {
                continue;
            }
            let Some(y) = mind.yesterday.filter(|y| y.day == day && !y.near) else {
                continue;
            };
            let Some((grove, food, _, _)) = y.grove else {
                continue;
            };
            let usual = &mind.usual[usize::from(season.min(3))];
            if usual.weight == 0 {
                continue;
            }
            let mean = u64::try_from(usual.mean(usual.gathered)).unwrap_or(0);
            let gain = food.saturating_sub(mean);
            if gain < threshold {
                continue;
            }
            let l = mind.lived_slot(grove, true, (season, side));
            l.surprise_max = l.surprise_max.max(gain);
            self.news.push(News::Surprised {
                body: id,
                place: grove,
                gain,
                stayers: 0,
                stayers_gathered: mean,
                spouse: None,
                day,
                at: now,
            });
        }
    }

    /// `teller` tells its surprise `gain` at the fire, where it gathered
    /// at `spot` (amended 24 November 2026): each other grown present, its
    /// spouse as any other (amended 1 December 2026: a tale heard is not a
    /// day lived)
    /// with no notes of its own of that grove and none going to see
    /// another, who believes it, goes to see it today by the chance of its
    /// will ([`Brains::fire_surprise`]).
    fn tell_surprise(
        &mut self,
        world: &World,
        rules: &Content,
        (camp, day, now): (Pos, u32, u64),
        present: &[BodyId],
        (gain, teller, spot): (u64, BodyId, PlaceKey),
    ) {
        let moving = &rules.needs.moving;
        let seed = self.seed;
        let today = day + 1;
        let threshold = u64::from(moving.surprise_permille);
        let grown = |id: BodyId| world.body(id).is_some_and(|b| world.age_milli(b) >= 16_000);
        let grove = grove_side(rules);
        let side = place_side(rules);
        if !self.minds.contains_key(&teller) {
            return;
        }
        let rep = &rules.needs.reputation;
        let told = self
            .minds
            .get(&teller)
            .and_then(|m| m.places.get(&spot))
            .and_then(|p| p.access)
            .map(|a| a.record);
        let grove_key = place_of(place_centre(spot, side), grove);
        for &id in present {
            if id == teller || !grown(id) {
                continue;
            }
            let Some(mind) = self.minds.get_mut(&id) else {
                continue;
            };
            // Its own notes there: it trusts them, not the tale.
            let own = mind
                .lived
                .iter()
                .any(|l| l.grove && l.place == grove_key && l.lived() >= 1000);
            if own || mind.to_see.is_some_and(|t| t.0 == today) {
                continue;
            }
            let standing = mind.standing_of(&self.memory, rep, teller, day);
            let credit = memory::credit(seed, (id, mind.will), (teller, standing), day, day);
            if gain * u64::from(credit) / 100 < threshold
                || scatter::roll(
                    seed,
                    purpose::FIRE_SEE,
                    &[u64::from(id.0), u64::from(today), u64::from(teller.0)],
                ) % 100
                    >= moving.see_percent(mind.will)
            {
                continue;
            }
            if !mind.places.contains_key(&spot)
                && let Some(record) = told
            {
                mind.hear(
                    &rules.needs.fire,
                    &self.food,
                    (camp, day),
                    (credit, record, teller),
                    &mut self.memory,
                    rules,
                );
            }
            if mind.places.get(&spot).is_some_and(|p| !p.is_barred()) {
                mind.to_see = Some((today, spot, teller));
                self.news.push(News::GoSee {
                    body: id,
                    place: spot,
                    from: teller,
                    at: now,
                });
            }
        }
    }

    /// Each dawn, after the fire (D55, amended by lot 5a): a place heard
    /// and not yet looked at is believed as its record's credit is today
    /// ([`memory::credit_lasting`]): what it bears goes, picked or out of
    /// season, and the news of it ages as fast. A perception of the
    /// listener's own, nothing of the world read. A way or a deed heard
    /// is forgotten past its days ([`heard_days`], amended 1 December
    /// 2026: before, it was held until 24 newer ones pushed it out, and
    /// weighed as on the night heard): memory fades unrehearsed.
    fn age_heard(&mut self, world: &World, rules: &Content) {
        if !rules.needs.fire.on() {
            return;
        }
        let (_, total) = heard_days(world, rules);
        let dawn = today(world);
        for mind in self.minds.values_mut() {
            let memory = &mut self.memory;
            mind.heard_ways.retain(|access| {
                if dawn.saturating_sub(u64::from(access.day)) < total {
                    return true;
                }
                memory.release(access.record);
                false
            });
        }
        let seed = self.seed;
        let today = u32::try_from(today(world)).unwrap_or(u32::MAX);
        self.food.refresh(world, rules);
        let (memory, food) = (&self.memory, &self.food);
        let rep = &rules.needs.reputation;
        // A kind's lasting, once a dawn: many hold the same.
        let mut lasting = KindDays::new();
        for (&id, mind) in &mut self.minds {
            let will = mind.will;
            // What it has seen of each teller, not the teller's will.
            let reputed = mind.reputed(memory, rep, today);
            for place in mind.places.values_mut() {
                let Some(access) = place.access.filter(|a| !a.is_own(id)) else {
                    continue;
                };
                let Some(record @ Record::Place { day, states, .. }) = memory.get(access.record)
                else {
                    continue;
                };
                let days = record_days(
                    (world, rules, food),
                    Some(record),
                    &mind.seasons,
                    &mut lasting,
                );
                let credit = memory::credit_lasting(
                    seed,
                    (id, will),
                    (access.by, standing_in(&reputed, access.by)),
                    (*day, access.day, today),
                    days,
                );
                for seen in &mut place.kinds {
                    if let Some(&(_, bucket)) = states.iter().find(|s| s.0 == seen.kind) {
                        seen.best_kj = heard_kj(food, seen.kind, bucket, credit);
                    }
                }
            }
        }
    }

    /// Each present tells, by its id ([`Mind::tell`]), and says how it
    /// fared on the day that closed: what was told, with its teller, the
    /// denials apart (lot 5a), and the days told.
    #[allow(clippy::type_complexity, reason = "three lists of one evening")]
    fn fire_tell(
        &mut self,
        world: &World,
        rules: &Content,
        (camp, side, day, now): (Pos, i32, u32, u64),
        present: &[BodyId],
    ) -> (
        Vec<(RecordId, BodyId)>,
        Vec<(RecordId, BodyId)>,
        Vec<(BodyId, Fared)>,
    ) {
        // What was told, with its teller; the denials; and the days told.
        let fire = &rules.needs.fire;
        let mut told: Vec<(RecordId, BodyId)> = Vec::new();
        let mut denied: Vec<(RecordId, BodyId)> = Vec::new();
        let mut fared: Vec<(BodyId, Fared)> = Vec::new();
        for &id in present {
            let Some(body) = world.body(id) else {
                continue;
            };
            let need = need_kj_per_day(rules, body);
            let mind = self.minds.get_mut(&id).expect("present");
            let (slots, mut denials) = mind.tell(
                fire,
                &self.food,
                (camp, side, day, now),
                id,
                &mut self.memory,
                &mut self.news,
            );
            if rules.needs.passages.on() {
                let passages = mind.tell_passages(
                    &rules.needs.passages,
                    &slots,
                    (
                        day,
                        today_u32(world),
                        keep_days(world, &rules.needs.passages),
                        id,
                    ),
                    &mut self.memory,
                );
                for &record in &passages {
                    let place = match self.memory.get(record) {
                        Some(Record::Passage { place, .. }) => *place,
                        _ => continue,
                    };
                    self.news.push(News::Passage {
                        body: id,
                        place,
                        step: PassageStep::Told,
                        at: now,
                    });
                }
                denials.extend(passages);
            }
            told.extend(slots.iter().map(|&record| (record, id)));
            denied.extend(denials.iter().map(|&record| (record, id)));
            for record in slots.into_iter().chain(denials) {
                self.news.push(News::Told {
                    body: id,
                    record,
                    camp,
                    day,
                    at: now,
                });
            }
            if let Some(last) = mind.days.last() {
                fared.push((
                    id,
                    Fared {
                        kj_percent: u32::try_from(last.gathered_kj * 100 / need.max(1))
                            .unwrap_or(u32::MAX),
                        thin: last.thin,
                        thirsty: last.thirsty,
                        cold: last.cold,
                        changed: mind.changed_lately(rules, u64::from(day)),
                    },
                ));
            }
        }
        (told, denied, fared)
    }

    /// The denials of the night (lot 5a), apart from what is heard: each
    /// present but its teller who holds a record of the place hears it
    /// ([`Mind::hear`]): the later record replaces the older, the 226 →
    /// 231 rule, and a place believed bare is forgotten first. A listener
    /// who holds no record of the place hears nothing: a denial adds no
    /// place, and keeps no slot of its attention (`heard_by_age`).
    fn fire_deny(
        &mut self,
        world: &World,
        rules: &Content,
        (camp, day, now): (Pos, u32, u64),
        present: &[BodyId],
        denied: &[(RecordId, BodyId)],
    ) {
        let fire = &rules.needs.fire;
        let seed = self.seed;
        let dawn = u32::try_from(today(world)).unwrap_or(u32::MAX);
        for &(record, teller) in denied {
            if matches!(self.memory.get(record), Some(Record::Barred { .. })) {
                self.hear_barred(present, (record, teller), (day, now));
                continue;
            }
            if matches!(self.memory.get(record), Some(Record::Passage { .. })) {
                self.hear_passage(present, (record, teller), (day, dawn, now));
                continue;
            }
            let Some(&Record::Place {
                place: key,
                day: rec_day,
                ..
            }) = self.memory.get(record)
            else {
                continue;
            };
            for &id in present {
                let Some(mind) = self.minds.get_mut(&id) else {
                    continue;
                };
                if id == teller || mind.places.get(&key).is_none_or(|p| p.access.is_none()) {
                    continue;
                }
                let standing =
                    mind.standing_of(&self.memory, &rules.needs.reputation, teller, dawn);
                let credit = memory::credit_lasting(
                    seed,
                    (id, mind.will),
                    (teller, standing),
                    (rec_day, day, dawn),
                    memory::TRUST_DAYS,
                );
                if mind.hear(
                    fire,
                    &self.food,
                    (camp, day),
                    (credit, record, teller),
                    &mut self.memory,
                    rules,
                ) {
                    self.news.push(News::Heard {
                        body: id,
                        record,
                        from: teller,
                        credit,
                        at: now,
                    });
                }
            }
        }
    }

    /// A mark of seen, not reached told at the fire (D53, amended 24
    /// November 2026), heard like a denial: each present but its teller
    /// who holds the place and has not stood on it since the mark's day
    /// marks it too, holding the record heard. A listener who does not
    /// know the place hears nothing: a mark adds no place.
    fn hear_barred(
        &mut self,
        present: &[BodyId],
        (record, teller): (RecordId, BodyId),
        (night, now): (u32, u64),
    ) {
        let Some(&Record::Barred {
            place: key, day, ..
        }) = self.memory.get(record)
        else {
            return;
        };
        for &id in present {
            if id == teller {
                continue;
            }
            let Some(place) = self.minds.get_mut(&id).and_then(|m| m.places.get_mut(&key)) else {
                continue;
            };
            // One who knows a way there (D53, amended 26 November 2026)
            // is not barred by another's failure.
            if place.is_barred()
                || place.stood.is_some_and(|stood| stood >= day)
                || place.passage.is_some()
            {
                continue;
            }
            self.memory.hold(record);
            place.barred = Some(Mark::Held(Access {
                record,
                by: teller,
                day: night,
            }));
            self.news.push(News::Barred {
                body: id,
                place: key,
                cause: None,
                at: now,
            });
        }
    }

    /// A passage told at the fire (D53, amended 26 November 2026; the
    /// project lead, 24 November 2026: "Une personne qui trouve le chemin
    /// vient le dire"), heard like a mark: each present but its teller who
    /// knows the place and holds no passage to it holds this one, dated
    /// by the `dawn` it heard it; a mark of seen, not reached it held on
    /// the place is lifted, the way now known. A listener who does not
    /// know the place hears nothing: a passage adds no place.
    fn hear_passage(
        &mut self,
        present: &[BodyId],
        (record, teller): (RecordId, BodyId),
        (night, dawn, now): (u32, u32, u64),
    ) {
        let Some(Record::Passage {
            place: key, via, ..
        }) = self.memory.get(record)
        else {
            return;
        };
        let (key, via) = (*key, via.clone());
        for &id in present {
            if id == teller {
                continue;
            }
            let Some(mind) = self.minds.get_mut(&id) else {
                continue;
            };
            let Some(place) = mind.places.get_mut(&key) else {
                continue;
            };
            if place.passage.is_some() {
                continue;
            }
            self.memory.hold(record);
            place.passage = Some(Passage {
                via: via.clone(),
                day: dawn,
                access: Some(Access {
                    record,
                    by: teller,
                    day: night,
                }),
            });
            let lifted = match place.barred.take() {
                Some(Mark::Held(access)) => {
                    self.memory.release(access.record);
                    true
                }
                Some(Mark::Draft(_)) => true,
                None => false,
            };
            if lifted {
                mind.barred_new.retain(|(k, _)| *k != key);
            }
            self.news.push(News::Passage {
                body: id,
                place: key,
                step: PassageStep::Heard { lifted },
                at: now,
            });
        }
    }

    /// Each present hears the others, by its id ([`Mind::hear`]): it
    /// keeps the first `heard_by_age` things told by its credit in them
    /// (judged now and never again, [`memory::credit`], on what it has
    /// seen of the teller, never its will), the younger record next; in trial,
    /// it adds the days told by the mates who changed nothing.
    #[allow(
        clippy::too_many_lines,
        reason = "one hearing of one fire, listener after listener"
    )]
    fn fire_hear(
        &mut self,
        world: &World,
        rules: &Content,
        (camp, day, now): (Pos, u32, u64),
        present: &[BodyId],
        told: &[(RecordId, BodyId)],
        fared: &[(BodyId, Fared)],
    ) -> Vec<(BodyId, BodyId)> {
        let fire = &rules.needs.fire;
        // Each listener and the finder of a place new to it.
        let mut learnt: Vec<(BodyId, BodyId)> = Vec::new();
        let seed = self.seed;
        // Its age counted to this dawn, the day the listener acts on it.
        let dawn = u32::try_from(today(world)).unwrap_or(u32::MAX);
        // How long each thing told is worth believing, in days: by what
        // it bears (lot 5a, D55), and by what the listener saw itself
        // (amended 30 November 2026).
        self.food.refresh(world, rules);
        let mut lasting = KindDays::new();
        let mut found: BTreeSet<(BodyId, RecordId)> = BTreeSet::new();
        for &id in present {
            let Some(body) = world.body(id) else {
                continue;
            };
            let keep = usize::try_from(fire.heard_at(world.age_milli(body))).unwrap_or(usize::MAX);
            let listener = self.minds.get(&id).expect("present");
            let own_will = listener.will;
            let reputed = listener.reputed(&self.memory, &rules.needs.reputation, dawn);
            let mut heard: Vec<(
                std::cmp::Reverse<u8>,
                std::cmp::Reverse<u32>,
                RecordId,
                BodyId,
            )> = told
                .iter()
                .filter(|(_, teller)| *teller != id)
                .filter_map(|&(record, teller)| {
                    let rec_day = self.memory.get(record)?.day();
                    let credit = memory::credit_lasting(
                        seed,
                        (id, own_will),
                        (teller, standing_in(&reputed, teller)),
                        (rec_day, day, dawn),
                        record_days(
                            (world, rules, &self.food),
                            self.memory.get(record),
                            &listener.seasons,
                            &mut lasting,
                        ),
                    );
                    Some((
                        std::cmp::Reverse(credit),
                        std::cmp::Reverse(rec_day),
                        record,
                        teller,
                    ))
                })
                .collect();
            heard.sort_unstable();
            heard.dedup_by_key(|h| h.2);
            let mind = self.minds.get_mut(&id).expect("present");
            for (credit, _, record, teller) in heard.into_iter().take(keep) {
                // A place new to the listener (D56): what its teller found.
                if let Some(Record::Place { place, witness, .. }) = self.memory.get(record)
                    && *witness == teller
                    && !mind.places.contains_key(place)
                {
                    found.insert((teller, record));
                    learnt.push((id, teller));
                }
                if mind.hear(
                    fire,
                    &self.food,
                    (camp, day),
                    (credit.0, record, teller),
                    &mut self.memory,
                    rules,
                ) {
                    self.news.push(News::Heard {
                        body: id,
                        record,
                        from: teller,
                        credit: credit.0,
                        at: now,
                    });
                }
            }
            if let Some(trial) = mind.trial.as_mut() {
                let mut any = false;
                for &(mate, day_told) in fared {
                    if mate != id && !day_told.changed {
                        trial.heard.add(day_told);
                        any = true;
                    }
                }
                if any {
                    trial.heard.nights += 1;
                }
            }
        }
        // What each teller found (D56): places it saw itself, told
        // tonight, that a listener did not know. Its last day is marked.
        let mut by_teller: BTreeMap<BodyId, u32> = BTreeMap::new();
        for (teller, _) in found {
            *by_teller.entry(teller).or_default() += 1;
        }
        for (teller, places) in by_teller {
            if let Some(mind) = self.minds.get_mut(&teller)
                && rules.needs.decisions.on()
                && let Some(last) = mind.habit.last_mut()
            {
                *last |= HABIT_FOUND;
            }
            self.news.push(News::Found {
                body: teller,
                places,
                at: now,
            });
        }
        learnt
    }

    /// The fire's accounts (D56, PR 1 ter): each listener's credit in the
    /// finder of a place new to it rises by `heard_gain` (exploring); each
    /// present outside a group of yesterday whose caller is here hears how
    /// it came home: half of it fed or more, its credit in the caller rises
    /// by `heard_gain` (gathering); all of it empty, it falls by half the
    /// `wear` for whoever believed that caller best.
    fn fire_accounts(
        &mut self,
        rules: &Content,
        dawn: u32,
        present: &[BodyId],
        (learnt, accounts): (&[(BodyId, BodyId)], &[Account]),
    ) {
        let rep = &rules.needs.reputation;
        if !rep.on() {
            return;
        }
        let heard = i32::try_from(rep.heard_gain).unwrap_or(0);
        let worn = -i32::try_from(rep.wear / 2).unwrap_or(0);
        let (explore, gather) = (activity_index("explore"), activity_index("gather"));
        for &(listener, finder) in learnt {
            if let Some(mind) = self.minds.get_mut(&listener) {
                mind.believe(
                    (listener, finder),
                    (explore, finder),
                    heard,
                    (&mut self.memory, rep, dawn),
                );
            }
        }
        for (leader, members, (n, fed, empty)) in accounts {
            if !present.contains(leader) || *n == 0 {
                continue;
            }
            let n = *n;
            let delta = if fed * 2 >= n {
                heard
            } else if *empty == n {
                worn
            } else {
                continue;
            };
            for &id in present {
                if id == *leader || members.contains(&id) {
                    continue;
                }
                if let Some(mind) = self.minds.get_mut(&id) {
                    mind.believe(
                        (id, *leader),
                        (gather, *leader),
                        delta,
                        (&mut self.memory, rep, dawn),
                    );
                }
            }
        }
    }

    /// The evening's third part (D56): each present says what it will do
    /// tomorrow, in the order of its will (the bold speak first, the
    /// smaller id at a tie). One who may go looking draws it by its will,
    /// twice as often when no full place was told tonight, weighed by its
    /// habit; otherwise it weighs its `choices` best places from the camp
    /// at its own pace and takes the first that is either a call with room
    /// left (it joins), or free: it calls when it saw the place itself,
    /// goes alone when it only heard of it; a place taken whole is passed
    /// over. A place's room is what holds there by its memory, divided by
    /// `plants_per_gatherer`, between 1 and `group_max`. A child under
    /// `follows_mother_years` whose mother is present takes her decision.
    /// A small child its hearth feeds (under the pooling's
    /// `fed_until_years`) says nothing and joins no group: it stays by
    /// the hearth, or goes with its mother when she moves home (amended
    /// 30 November 2026). One who called and nobody joined goes alone.
    /// Nothing here reads the world: each speaks from its memory and its
    /// body.
    #[allow(clippy::too_many_lines, reason = "one evening's speech, in order")]
    fn fire_decide(
        &mut self,
        world: &World,
        rules: &Content,
        (camp, day, now): (Pos, u32, u64),
        present: &[BodyId],
        full_told: bool,
    ) {
        let dec = &rules.needs.decisions;
        if !dec.on() {
            return;
        }
        let seed = self.seed;
        let today = day + 1;
        let today64 = u64::from(today);
        let child_years = u64::from(dec.follows_mother_years) * 1000;
        // A small child its hearth feeds: no plan of its own, no group.
        let small = |id: BodyId| {
            pooling::on(rules)
                && world
                    .body(id)
                    .is_some_and(|b| rules.needs.pooling.fed(world.age_milli(b)))
        };
        let mother_of = |id: BodyId| -> Option<BodyId> {
            let body = world.body(id)?;
            if world.age_milli(body) >= child_years {
                return None;
            }
            body.mother().filter(|m| present.contains(m))
        };
        let mut speakers: Vec<(std::cmp::Reverse<u8>, BodyId)> = present
            .iter()
            .filter(|&&id| mother_of(id).is_none() && !small(id))
            .map(|&id| {
                (
                    std::cmp::Reverse(self.minds.get(&id).map_or(0, |m| m.will)),
                    id,
                )
            })
            .collect();
        speakers.sort_unstable();
        let rep = &rules.needs.reputation;
        let side = place_side(rules);
        let near = u64::from(dec.near_camp_minutes).saturating_mul(1000);
        // The review (PR 1 ter): who is called first, who set aside.
        let (good_of, aside_by) = self.review_at_fire(world, rules, &speakers, (today, now));
        // A call to move is the evening's first word (D56, amended 24
        // November 2026): everyone present hears it, a spouse who would
        // have spoken before it too; the others keep their order. A caller
        // whose spouse is away keeps its call for a fire where it is.
        let calls = |id: BodyId| {
            self.minds.get(&id).is_some_and(|m| m.calling.is_some())
                && world
                    .body(id)
                    .is_some_and(|b| spouse_away(world, b, present).is_none())
        };
        if let Some(i) = speakers.iter().position(|&(_, id)| calls(id)) {
            speakers[..=i].rotate_right(1);
        }
        let mut review = EveningReview {
            aside: count_u32(aside_by.values().flatten()),
            ..EveningReview::default()
        };
        let set_aside = |by: BodyId, id: BodyId| aside_by.get(&by).is_some_and(|s| s.contains(&id));
        let mut questions = if rep.on() { rep.questions_per_night } else { 0 };
        // Each place chosen: its room, how many took it, its caller.
        let mut rooms: BTreeMap<PlaceKey, (u32, u32, Option<BodyId>)> = BTreeMap::new();
        let mut said: BTreeMap<BodyId, (Act, Option<PlaceKey>, Option<BodyId>, u8)> =
            BTreeMap::new();
        // Companions called by name: the call and its place, their room
        // kept for them.
        let mut reserved: BTreeMap<BodyId, (BodyId, PlaceKey)> = BTreeMap::new();
        let mut asked_of: BTreeMap<BodyId, (BodyId, u8)> = BTreeMap::new();
        let mut skipped = 0;
        // The move called tonight, at most one, the most willing first
        // (D56, amended 24 November 2026): its caller, home, gain, and
        // who weighed it.
        let mut call: Option<(BodyId, Pos, i64, Vec<Weighed>)> = None;
        // Its listeners' last round (D56, amended 25 November 2026).
        let mut rounds: BTreeMap<BodyId, Weighed> = BTreeMap::new();
        let mut caller_fare = None;
        // Who did not weigh it, and why (a measure).
        let mut unheard: Vec<(BodyId, Unheard)> = Vec::new();
        // The moves tonight: their leaders' new homes, and whose word each
        // who goes followed.
        let mut moves_to: BTreeMap<BodyId, Pos> = BTreeMap::new();
        let mut followed: BTreeMap<BodyId, BodyId> = BTreeMap::new();
        // The calls kept for a spouse's presence, told first.
        let retold = self.retell_kept(
            world,
            rules,
            (seed, today, camp, now),
            (present, &speakers),
            (&mut said, &mut moves_to, &mut followed),
        );
        // Who keeps tonight's call for its spouse, who drops an older one.
        let mut kept: Vec<(BodyId, Option<KeptCall>)> = Vec::new();
        for &(_, id) in &speakers {
            let (Some(body), Some(mind)) = (world.body(id), self.minds.get(&id)) else {
                continue;
            };
            if said.contains_key(&id) {
                // It decided with its spouse on a call it kept.
                continue;
            }
            if call.is_none()
                && let Some(c) = mind.calling
                && spouse_away(world, body, present).is_none()
            {
                // "I go to live at X, who comes?"
                unreserve(&mut reserved, &mut rooms, id);
                unheard.extend(said.keys().map(|&b| (b, Unheard::Before)));
                said.insert(id, (Act::Moves, None, Some(id), 0));
                moves_to.insert(id, c.to);
                call = Some((id, c.to, c.gain, Vec::new()));
                caller_fare = home_fare(rules, mind);
                // Everyone present hears it, then weighs it in rounds.
                let listeners: Vec<BodyId> = speakers
                    .iter()
                    .map(|s| s.1)
                    .filter(|&b| {
                        b != id
                            && !said.contains_key(&b)
                            && world
                                .body(b)
                                .is_some_and(|lb| spouse_away(world, lb, present).is_none())
                    })
                    .collect();
                rounds = weigh_in_rounds(
                    world,
                    rules,
                    (&self.memory, seed, today),
                    &self.minds,
                    (&|_| id, c.gain, c.to),
                    (present, &listeners, 0),
                    &|b| b == id,
                    &mother_of,
                )
                .into_iter()
                .map(|w| (w.body, w))
                .collect();
                continue;
            }
            if let Some((caller, to, gain, weighed)) = call.as_mut() {
                let going = |b: BodyId| {
                    let goes = |x: BodyId| x == *caller || rounds.get(&x).is_some_and(|w| w.joined);
                    goes(b) || mother_of(b).is_some_and(goes)
                };
                if spouse_away(world, body, present).is_some() {
                    // Its spouse away, it keeps the call until it is here.
                    let there = present.iter().filter(|&&b| going(b)).count();
                    kept.push((
                        id,
                        Some(KeptCall {
                            to: *to,
                            gain: *gain,
                            caller: *caller,
                            there: u64::try_from(there).unwrap_or(u64::MAX) * 100,
                        }),
                    ));
                    unheard.push((id, Unheard::SpouseAway));
                } else if let Some(&w) = rounds.get(&id) {
                    weighed.push(w);
                    // A newer call heard drops the one it kept.
                    kept.push((id, None));
                    if w.joined {
                        unreserve(&mut reserved, &mut rooms, id);
                        said.insert(id, (Act::Joined, None, Some(*caller), 0));
                        followed.insert(id, *caller);
                        continue;
                    }
                } else {
                    let why = if mind.trial.is_some() {
                        Unheard::Trial
                    } else {
                        Unheard::Child
                    };
                    unheard.push((id, why));
                }
            }
            // It goes to see a surprise told tonight (amended 24 November
            // 2026): a day gathering there, alone.
            if let Some((_, spot, _)) = mind.to_see.filter(|t| t.0 == today)
                && mind.places.get(&spot).is_some_and(|p| !p.is_barred())
            {
                unreserve(&mut reserved, &mut rooms, id);
                said.insert(id, (Act::Alone, Some(spot), None, 0));
                continue;
            }
            if carried_kj(world, rules, id)
                + pooling::known_share_kj(world, rules, &self.reserves, mind)
                >= mind.ways.stock_kj + need_kj_per_day(rules, body)
            {
                // It holds what it wants for tomorrow and tomorrow's
                // meals on top, carried or its share of its hearth's
                // reserve (D58, amended 25 November 2026): it stays.
                unreserve(&mut reserved, &mut rooms, id);
                review.stocked += 1;
                said.insert(id, (Act::Nothing, None, None, 0));
                continue;
            }
            let percent = dec.look_percent(mind.will) * if full_told { 1 } else { 2 };
            let chance = percent * mind.lean_to_look(rules) / 100;
            if chance > 0
                && scatter::roll(seed, purpose::FIRE_LOOK, &[u64::from(id.0), today64]) % 100
                    < chance
            {
                let octant = least_known(mind, rules, camp, seed, id, today64);
                unreserve(&mut reserved, &mut rooms, id);
                said.insert(id, (Act::Looked, None, None, octant));
                continue;
            }
            // Called first, by name (PR 1 ter): it joins the call.
            if let Some((lead, key)) = reserved.remove(&id) {
                said.insert(id, (Act::Joined, Some(key), Some(lead), 0));
                self.news.push(News::Named {
                    leader: lead,
                    body: id,
                    at: now,
                });
                continue;
            }
            let mut list = choices(rules, world, mind, id, camp);
            if review.aside > 0 && aside_by.values().any(|s| s.contains(&id)) && near > 0 {
                // Set aside, it weighs first the places near the camp.
                list.sort_by_key(|(key, _, _)| {
                    let tiles = far(place_centre(*key, side), camp);
                    mind.walk_milliminutes(u64::try_from(tiles).unwrap_or(0).isqrt()) > near
                });
            }
            // A reputation weighs (PR 1 ter): the call of whom it believes
            // best at gathering first, with a chance of its credit.
            if rep.join_percent > 0
                && let Some((best, credit)) =
                    mind.believed(&self.memory, rep, activity_index("gather"), today)
                && let Some(i) = list.iter().position(|(key, _, _)| {
                    rooms.get(key).is_some_and(|&(room, taken, caller)| {
                        caller == Some(best) && taken < room && !set_aside(best, id)
                    })
                })
                && i > 0
                && scatter::roll(seed, purpose::FIRE_REPUTE, &[u64::from(id.0), today64]) % 100
                    < u64::from(credit) * u64::from(rep.join_percent) / 100
            {
                let first = list.remove(i);
                list.insert(0, first);
                review.weighed += 1;
            }
            let parents = [body.mother(), body.father()];
            let weighed = !list.is_empty();
            let mut choice = (Act::Nothing, None, None, 0);
            for (key, room, own) in list {
                match rooms.get_mut(&key) {
                    Some((room, taken, caller)) if *taken < *room => {
                        // Set aside by its caller, unless its parent is
                        // with it (PR 1 ter): refused.
                        if let Some(c) = *caller
                            && set_aside(c, id)
                            && !parents.iter().flatten().any(|p| {
                                said.get(p).is_some_and(|s| {
                                    s.2 == Some(c) && matches!(s.0, Act::Called | Act::Joined)
                                })
                            })
                        {
                            review.refused += 1;
                            continue;
                        }
                        *taken += 1;
                        choice = match caller {
                            Some(c) => (Act::Joined, Some(key), Some(*c), 0),
                            None => (Act::Alone, Some(key), None, 0),
                        };
                        break;
                    }
                    Some(_) => skipped += 1,
                    None => {
                        let caller = own.then_some(id);
                        let mut taken = 1;
                        // It calls its good companions first, by name.
                        for &g in good_of.get(&id).into_iter().flatten() {
                            if !own || taken >= room {
                                break;
                            }
                            if said.contains_key(&g) || reserved.contains_key(&g) {
                                continue;
                            }
                            reserved.insert(g, (id, key));
                            taken += 1;
                            review.named += 1;
                        }
                        rooms.insert(key, (room, taken, caller));
                        choice = if own {
                            (Act::Called, Some(key), Some(id), 0)
                        } else {
                            (Act::Alone, Some(key), None, 0)
                        };
                        break;
                    }
                }
            }
            // With no place to go, it asks (PR 1 ter).
            if choice.0 == Act::Nothing
                && questions > 0
                && let Some((whom, activity, place, room)) =
                    self.ask(world, rules, (camp, day, today), (id, present), &rooms)
            {
                questions -= 1;
                review.asked += 1;
                self.news.push(News::Asked {
                    body: id,
                    of: whom,
                    activity,
                    place,
                    at: now,
                });
                if let Some(key) = place {
                    review.answered += 1;
                    choice = match rooms.get_mut(&key) {
                        Some((room, taken, caller))
                            if *taken < *room && !caller.is_some_and(|c| set_aside(c, id)) =>
                        {
                            *taken += 1;
                            match caller {
                                Some(c) => (Act::Joined, Some(key), Some(*c), 0),
                                None => (Act::Alone, Some(key), None, 0),
                            }
                        }
                        Some(_) => {
                            skipped += 1;
                            choice
                        }
                        None => {
                            rooms.insert(key, (room, 1, None));
                            (Act::Alone, Some(key), None, 0)
                        }
                    };
                    if choice.0 != Act::Nothing {
                        asked_of.insert(id, (whom, activity));
                    }
                }
            }
            if choice.0 == Act::Nothing {
                if weighed {
                    review.all_taken += 1;
                } else {
                    review.no_place += 1;
                }
            }
            said.insert(id, choice);
        }
        let own = self.weigh_own_going(
            world,
            rules,
            (seed, today),
            present,
            call.as_ref(),
            (&mut said, &mut moves_to, &mut followed),
        );
        let stays = own.filter(|w| !w.joined).map(|w| w.body);
        // Staying, it forgets (the project lead, 24 November 2026): the
        // call dropped, its trial ended unjudged; a better place told
        // later is decided afresh, as a couple.
        if let Some(mind) = stays.and_then(|id| self.minds.get_mut(&id)) {
            mind.calling = None;
        }
        // The children take their mother's decision; a small child only
        // her move home, and says nothing else (amended 30 November 2026).
        for &id in present {
            let mother = mother_of(id);
            let is_small = small(id);
            if mother.is_none() && !is_small {
                continue;
            }
            let choice = match mother.and_then(|m| said.get(&m).copied()) {
                Some((Act::Called | Act::Joined | Act::Moves, None, Some(leader), _))
                    if moves_to.contains_key(&leader) =>
                {
                    (Act::Joined, None, Some(leader), 0)
                }
                _ if is_small => (Act::Nothing, None, None, 0),
                Some((Act::Called | Act::Joined | Act::Moves, place, leader, _)) => {
                    (Act::Joined, place, leader, 0)
                }
                Some((Act::Alone, place, _, _)) => (Act::Alone, place, None, 0),
                _ => (Act::Nothing, None, None, 0),
            };
            said.insert(id, choice);
        }
        // A call nobody joined is a walk alone; the others are groups.
        let mut members: BTreeMap<BodyId, Vec<BodyId>> = BTreeMap::new();
        for (&id, &(act, _, leader, _)) in &said {
            if let (Act::Called | Act::Joined | Act::Moves, Some(leader)) = (act, leader) {
                members.entry(leader).or_default().push(id);
            }
        }
        let mut calls_full = 0;
        for &(room, taken, caller) in rooms.values() {
            if caller.is_some() && taken >= room && room > 1 {
                calls_full += 1;
            }
        }
        for (&id, choice) in &mut said {
            if choice.0 == Act::Called && members.get(&id).is_none_or(|m| m.len() < 2) {
                *choice = (Act::Alone, choice.1, None, 0);
            }
        }
        for (id, k) in kept {
            if let Some(mind) = self.minds.get_mut(&id) {
                mind.kept_call = k;
            }
        }
        for (leader, mut team) in members {
            if team.len() < 2 {
                continue;
            }
            let moves = moves_to.get(&leader).copied();
            let place = match (said.get(&leader), moves) {
                (_, Some(to)) => place_of(to, side),
                (Some(&(_, Some(place), _, _)), None) => place,
                _ => continue,
            };
            team.sort_unstable();
            team.retain(|&m| m != leader);
            team.insert(0, leader);
            // Each who chose to join it listened to the caller (D56): not
            // a child taking its mother's decision.
            let temper = &rules.needs.temperance;
            let joined = team
                .iter()
                .filter(|m| speakers.iter().any(|s| s.1 == **m))
                .count();
            let activity = if moves.is_some() {
                None
            } else {
                temper.activity("gather")
            };
            if let Some(mind) = self.minds.get_mut(&leader) {
                for _ in 1..joined {
                    mind.listened(temper, activity);
                }
            }
            self.groups.insert(
                leader,
                Group {
                    day: today,
                    called: place,
                    place,
                    members: team,
                    taken: BTreeMap::new(),
                    full: BTreeSet::new(),
                    followed: BTreeSet::new(),
                    left: BTreeSet::new(),
                    home_full: BTreeSet::new(),
                    busy: BTreeSet::new(),
                    corpse: None,
                    arrived: BTreeMap::new(),
                    dawn: now,
                    home: false,
                    ended: None,
                    held: false,
                    waited: 0,
                    started: false,
                    waited_for: BTreeSet::new(),
                    moves,
                },
            );
        }
        for (&id, &(act, place, leader, octant)) in &said {
            let moving = act == Act::Moves
                || (act == Act::Joined
                    && place.is_none()
                    && leader.is_some_and(|l| moves_to.contains_key(&l)));
            if let Some(mind) = self.minds.get_mut(&id) {
                mind.plan = Some(Plan {
                    day: today,
                    act,
                    place,
                    leader: if matches!(act, Act::Joined | Act::Called | Act::Moves) {
                        leader
                    } else {
                        None
                    },
                    octant,
                    legs: 0,
                    done: false,
                    asked: asked_of.get(&id).copied(),
                    moving,
                });
            }
            self.news.push(News::Decided {
                body: id,
                act,
                place,
                leader: if act == Act::Joined { leader } else { None },
                camp,
                day: today,
                at: now,
            });
        }
        // What each who joined weighed beside the place, its company and
        // its family: its trial is judged with them (amended 30 November
        // 2026).
        let ties: BTreeMap<BodyId, i64> = call
            .iter()
            .flat_map(|c| c.3.iter())
            .chain(retold.iter().flat_map(|n| match n {
                News::MoveCalled { weighed, .. } => weighed.as_slice(),
                _ => &[],
            }))
            .filter(|w| w.joined)
            .map(|w| (w.body, w.balance - w.worth))
            .collect();
        self.start_move(world, rules, today64, &said, (&moves_to, &followed), &ties);
        self.news.extend(retold);
        if let Some((caller, to, gain, weighed)) = call {
            self.news.push(News::MoveCalled {
                caller,
                camp,
                to,
                gain,
                home_fare: caller_fare,
                weighed,
                unheard,
                from: None,
                own,
                at: now,
            });
        }
        // Who drew a home of its own and did not call or join: it goes
        // alone, as a trial; unless its spouse is away, or it stayed for
        // its spouse, then it keeps its call for a later fire (D56, amended
        // 24 November 2026). Where those who said they move are going: the
        // company it would find there (amended 30 November 2026).
        let said_going: Vec<(BodyId, Pos)> = said
            .iter()
            .filter_map(
                |(&b, &(act, place, leader, _))| match (act, place, leader) {
                    (Act::Moves | Act::Joined, None, Some(l)) => {
                        moves_to.get(&l).map(|&to| (b, to))
                    }
                    _ => None,
                },
            )
            .collect();
        for &id in present {
            if stays != Some(id)
                && world
                    .body(id)
                    .is_some_and(|b| spouse_away(world, b, present).is_none())
            {
                self.go_alone(world, rules, (seed, today), id, (present, &said_going));
            }
        }
        let absent = u32::try_from(
            self.minds
                .iter()
                .filter(|(id, m)| {
                    place_of(m.home_at_dusk, side) == place_of(camp, side)
                        && !present.contains(id)
                        && world.body(**id).is_some_and(|b| {
                            b.condition().vitality.points() > 0 && !world.is_infant(b, rules)
                        })
                })
                .count(),
        )
        .unwrap_or(u32::MAX);
        self.news.push(News::Evening {
            camp,
            by: present[0],
            day: today,
            skipped,
            calls_full,
            absent,
            full_told,
            review,
        });
    }

    /// The moves said at the fire start (D56, amended 24 November 2026):
    /// the caller's home trial, drawn at nightfall, begins; each who went
    /// on another's word (`followed`: the caller, or the spouse who told a
    /// call it kept) opens its own home trial toward the same home, judged
    /// alone like any, so each can come back, with the company and family
    /// it weighed (`ties`, amended 30 November 2026); one under a trial
    /// (a spouse) ends it unjudged first. A child under the content's
    /// `follows_mother_years` walks with its mother and takes her home.
    /// Each farther than a day's walk holds the goal.
    fn start_move(
        &mut self,
        world: &World,
        rules: &Content,
        today: u64,
        said: &Said,
        (moves_to, followed): (&BTreeMap<BodyId, Pos>, &BTreeMap<BodyId, BodyId>),
        ties: &BTreeMap<BodyId, i64>,
    ) {
        let trials = &rules.needs.trials;
        let per_year = world.calendar().days_per_cycle();
        let now = world.tick().0;
        let ids: Vec<(BodyId, Pos)> = said
            .iter()
            .filter(|(_, s)| s.1.is_none())
            .filter_map(|(&id, s)| Some((id, *moves_to.get(&s.2?)?)))
            .collect();
        for (id, to) in ids {
            let child = world.body(id).is_some_and(|b| world.age_milli(b) < 16_000);
            let Some(mind) = self.minds.get_mut(&id) else {
                continue;
            };
            if let Some(&by) = followed.get(&id) {
                mind.calling = None;
                if let Some(t) = mind.trial.take() {
                    // Ended unjudged: no lesson, no credit moved. A
                    // trial of the hands ends by its one verdict
                    // (amended 28 November 2026): kept if a chain of it
                    // served, a success learnt and told; else unjudged,
                    // and what it was after is dropped. Before, the
                    // deeds heard stayed its aim with no trial, done
                    // again without end, and a hollow that had served
                    // was lost.
                    if let Some(news) = handwork::cut_short(rules, (id, today, now), mind, &t) {
                        self.news.push(news);
                    }
                }
                let before = mind.ways;
                mind.ways.home = to;
                mind.trial = Some(Trial {
                    way: Way::Home,
                    before,
                    started_day: today,
                    before_days: mind.lately(trials.days_for(Way::Home.key(), per_year)),
                    heard: HeardDays::default(),
                    caller: Some(by),
                    problem: None,
                });
                mind.joined_ties = ties.get(&id).copied().unwrap_or(0);
                mind.changed_day = Some(today);
                self.news.push(News::Trying {
                    body: id,
                    way: Way::Home,
                    before,
                    after: mind.ways,
                    heard: true,
                    at: now,
                });
            } else if child {
                // A child takes its mother's home, as every nightfall.
                mind.ways.home = to;
            } else if let Some((_, news)) =
                go_to_live(rules, id, mind, (today, now), &mut self.news)
            {
                self.news.push(news);
            }
            if let Some(news) = set_goal(world, rules, id, mind, to) {
                self.news.push(news);
            }
        }
    }

    /// The calls kept for a spouse's presence (D56, amended 24 November
    /// 2026; the project lead: "il reporte la décision, en attendant la
    /// présence de son conjoint"), told at the first fire where both are
    /// present, before anything else: each of the two weighs it at its own
    /// balance, the more willing first, the one who kept it trusting the
    /// caller, its spouse trusting the one who tells it. Those who said
    /// they go when it was called count there. Who joins first leads the
    /// other, if it joins too, to the home called: no group with the
    /// caller. A call kept whose spouse died is dropped. The news of each.
    #[allow(clippy::type_complexity, reason = "the evening's tables")]
    fn retell_kept(
        &mut self,
        world: &World,
        rules: &Content,
        (seed, today, camp, now): (u64, u32, Pos, u64),
        (present, speakers): (&[BodyId], &[(std::cmp::Reverse<u8>, BodyId)]),
        (said, moves_to, followed): (
            &mut Said,
            &mut BTreeMap<BodyId, Pos>,
            &mut BTreeMap<BodyId, BodyId>,
        ),
    ) -> Vec<News> {
        let mut news = Vec::new();
        let order = |id: BodyId| {
            speakers
                .iter()
                .position(|s| s.1 == id)
                .unwrap_or(usize::MAX)
        };
        for &(_, id) in speakers {
            let Some(k) = self.minds.get(&id).and_then(|m| m.kept_call) else {
                continue;
            };
            let spouse = world.body(id).and_then(Body::spouse).filter(|s| {
                world
                    .body(*s)
                    .is_some_and(|b| b.condition().vitality.points() > 0)
            });
            let Some(spouse) = spouse else {
                self.minds.get_mut(&id).expect("its mind").kept_call = None;
                continue;
            };
            if said.contains_key(&id) || !present.contains(&spouse) {
                continue;
            }
            self.minds.get_mut(&id).expect("its mind").kept_call = None;
            let mut pair = [id, spouse];
            pair.sort_by_key(|&b| order(b));
            let listeners: Vec<BodyId> =
                pair.into_iter().filter(|m| !said.contains_key(m)).collect();
            // The two weigh it together, each knowing the other's answer
            // (D56, amended 25 November 2026).
            let teller = |m: BodyId| if m == id { k.caller } else { id };
            let weighed = weigh_in_rounds(
                world,
                rules,
                (&self.memory, seed, today),
                &self.minds,
                (&teller, k.gain, k.to),
                (present, &listeners, k.there),
                &|_| false,
                &|_| None,
            );
            let mut first: Option<BodyId> = None;
            for &w in &weighed {
                let m = w.body;
                if w.joined {
                    followed.insert(m, teller(m));
                    if let Some(lead) = first {
                        said.insert(m, (Act::Joined, None, Some(lead), 0));
                    } else {
                        said.insert(m, (Act::Moves, None, Some(m), 0));
                        moves_to.insert(m, k.to);
                        first = Some(m);
                    }
                }
            }
            news.push(News::MoveCalled {
                caller: id,
                camp,
                to: k.to,
                gain: k.gain,
                home_fare: None,
                weighed,
                unheard: Vec::new(),
                from: Some(k.caller),
                own: None,
                at: now,
            });
        }
        news
    }

    /// Once the fire has weighed its call, the caller weighs its own
    /// going (D56, amended 24 November 2026, the project lead; amended 30
    /// November 2026: always, not only after its spouse said no) at the
    /// listeners' balance ([`weigh_move`]): the gain it sees there,
    /// trusting itself, the company it would lack here less there (those
    /// who said they come there, the others here, its spouse counting
    /// `company.spouse_counts`), its family ([`family_left`]) and its
    /// beliefs. Above the margin it goes, as ever; otherwise it stays and
    /// forgets: no trial opened, the call dropped, and those who said they
    /// come stay too. Its weighing, if it weighed.
    fn weigh_own_going(
        &self,
        world: &World,
        rules: &Content,
        (seed, today): (u64, u32),
        present: &[BodyId],
        call: Option<&(BodyId, Pos, i64, Vec<Weighed>)>,
        (said, moves_to, followed): (
            &mut Said,
            &mut BTreeMap<BodyId, Pos>,
            &mut BTreeMap<BodyId, BodyId>,
        ),
    ) -> Option<Weighed> {
        let &(caller, to, gain, _) = call?;
        let mind = self.minds.get(&caller)?;
        let child_years = u64::from(rules.needs.decisions.follows_mother_years) * 1000;
        let joins = |b: BodyId| matches!(said.get(&b), Some((Act::Joined, None, Some(l), _)) if *l == caller);
        let going = |b: BodyId| {
            joins(b)
                || world
                    .body(b)
                    .filter(|body| world.age_milli(body) < child_years)
                    .and_then(Body::mother)
                    .is_some_and(|m| present.contains(&m) && joins(m))
        };
        let own = weigh_move(
            world,
            rules,
            (&self.memory, seed, today),
            (caller, mind),
            (caller, gain, to),
            (present, &going, 0),
        )?;
        if !own.joined {
            moves_to.remove(&caller);
            followed.retain(|_, by| *by != caller);
            for (&id, choice) in said.iter_mut() {
                if id == caller || matches!(choice, (Act::Joined, None, Some(l), _) if *l == caller)
                {
                    *choice = (Act::Nothing, None, None, 0);
                }
            }
        }
        Some(own)
    }

    /// `id`, holding a home its own notebook gave and no move called or
    /// joined, goes there alone (D56, amended 24 November 2026): its home
    /// trial begins, a goal held if it is beyond a day. It weighs its own
    /// going first, as a listener weighs a call (amended 30 November 2026;
    /// before, it went whatever): the gain it sees there, the company it
    /// would lack here among `present` less there, among those who said
    /// at the fire they go to live at the same place (`said_going`, each
    /// with where it goes), its family and its beliefs ([`weigh_move`]).
    /// Not above the margin, it stays and forgets its call.
    fn go_alone(
        &mut self,
        world: &World,
        rules: &Content,
        (seed, day): (u64, u32),
        id: BodyId,
        (present, said_going): (&[BodyId], &[(BodyId, Pos)]),
    ) {
        let Some(c) = self.minds.get(&id).and_then(|m| m.calling) else {
            return;
        };
        let side = place_side(rules);
        let child_years = u64::from(rules.needs.decisions.follows_mother_years) * 1000;
        let with = |b: BodyId| {
            b == id
                || said_going
                    .iter()
                    .any(|&(o, to)| o == b && place_of(to, side) == place_of(c.to, side))
        };
        let going = |b: BodyId| {
            with(b)
                || world
                    .body(b)
                    .filter(|body| world.age_milli(body) < child_years)
                    .and_then(Body::mother)
                    .is_some_and(|m| present.contains(&m) && with(m))
        };
        let stays = self.minds.get(&id).and_then(|mind| {
            weigh_move(
                world,
                rules,
                (&self.memory, seed, day),
                (id, mind),
                (id, c.gain, c.to),
                (present, &going, 0),
            )
        });
        let Some(mind) = self.minds.get_mut(&id) else {
            return;
        };
        if stays.is_some_and(|w| !w.joined) {
            mind.calling = None;
            return;
        }
        let now = world.tick().0;
        if let Some((to, tried)) = go_to_live(rules, id, mind, (today(world), now), &mut self.news)
        {
            self.news.push(tried);
            if let Some(news) = set_goal(world, rules, id, mind, to) {
                self.news.push(news);
            }
        }
    }

    /// The evening's review (D56, PR 1 ter): each present who called
    /// before judges each companion present on its last outings with it
    /// ([`Mind::review`]): the good ones it calls first tomorrow, by name,
    /// in the order they speak; the others bad over several outings it
    /// tells "not with us tomorrow", a gesture that costs each a failure
    /// of its confidence in gathering, and a fact. A parent never sets
    /// aside its own child. By caller: whom it calls first, whom it set
    /// aside.
    #[allow(clippy::type_complexity, reason = "the review's two lists")]
    fn review_at_fire(
        &mut self,
        world: &World,
        rules: &Content,
        speakers: &[(std::cmp::Reverse<u8>, BodyId)],
        (today, now): (u32, u64),
    ) -> (
        BTreeMap<BodyId, Vec<BodyId>>,
        BTreeMap<BodyId, BTreeSet<BodyId>>,
    ) {
        let dec = &rules.needs.decisions;
        let mut good_of: BTreeMap<BodyId, Vec<BodyId>> = BTreeMap::new();
        let mut aside_by: BTreeMap<BodyId, BTreeSet<BodyId>> = BTreeMap::new();
        if !dec.reviews() {
            return (good_of, aside_by);
        }
        for &(_, lead) in speakers {
            let Some(mind) = self.minds.get(&lead).filter(|m| !m.companions.is_empty()) else {
                continue;
            };
            for &(_, who) in speakers {
                if who == lead {
                    continue;
                }
                match mind.review(who, dec) {
                    Review::Good if dec.review_holds("names") => {
                        good_of.entry(lead).or_default().push(who);
                    }
                    Review::Aside if dec.review_holds("set_aside") => {
                        let child = world
                            .body(who)
                            .is_some_and(|b| b.mother() == Some(lead) || b.father() == Some(lead));
                        if !child {
                            aside_by.entry(lead).or_default().insert(who);
                        }
                    }
                    Review::Good | Review::Aside | Review::Unsaid => {}
                }
            }
        }
        for (&lead, set) in &aside_by {
            for &who in set {
                if let Some(mind) = self.minds.get_mut(&lead) {
                    let fact = Fact {
                        who,
                        day: today,
                        flags: FACT_ASIDE,
                    };
                    mind.note(fact, dec.facts_kept);
                }
                if dec.review_holds("aside_costs")
                    && let Some(mind) = self.minds.get_mut(&who)
                {
                    mind.set_aside(&rules.needs.temperance);
                }
                self.news.push(News::Aside {
                    leader: lead,
                    body: who,
                    day: today,
                    at: now,
                });
            }
        }
        (good_of, aside_by)
    }

    /// One with no place to go asks whom it believes best "where is
    /// food?" (D56, PR 1 ter): the present it holds the highest credit in,
    /// at any activity of the reputation. That one answers its best place
    /// from the camp it holds a record of and that tonight's calls have
    /// not taken whole (it heard them), a telling to one apart from the
    /// accounts' slots, and the asker hears it at that credit. Whom it
    /// asked, for what, the place if it was answered one it now knows, and
    /// that place's room; `None` when it believes nobody here.
    fn ask(
        &mut self,
        world: &World,
        rules: &Content,
        (camp, day, dawn): (Pos, u32, u32),
        (id, present): (BodyId, &[BodyId]),
        rooms: &BTreeMap<PlaceKey, (u32, u32, Option<BodyId>)>,
    ) -> Option<(BodyId, u8, Option<PlaceKey>, u32)> {
        let rep = &rules.needs.reputation;
        let mind = self.minds.get(&id)?;
        let live = activity_index("live");
        let (activity, whom, credit) = mind
            .reputed
            .iter()
            // "Where is food?" is not asked of whom it believes knows
            // where to live.
            .filter(|b| b.activity != live)
            .filter_map(|b| {
                mind.believed(&self.memory, rep, b.activity, dawn)
                    .map(|(w, c)| (b.activity, w, c))
            })
            .filter(|(_, w, _)| present.contains(w))
            .max_by_key(|&(a, w, c)| (c, std::cmp::Reverse(a), std::cmp::Reverse(w)))?;
        let them = self.minds.get(&whom)?;
        world.body(whom)?;
        let answer = choices(rules, world, them, whom, camp)
            .into_iter()
            .filter(|(key, _, _)| rooms.get(key).is_none_or(|r| r.1 < r.0))
            .find_map(|(key, room, _)| {
                them.places.get(&key)?.access.map(|a| (key, room, a.record))
            });
        let Some((key, room, record)) = answer else {
            return Some((whom, activity, None, 0));
        };
        let mind = self.minds.get_mut(&id)?;
        mind.hear(
            &rules.needs.fire,
            &self.food,
            (camp, day),
            (credit, record, whom),
            &mut self.memory,
            rules,
        );
        let knows = mind.places.contains_key(&key);
        Some((whom, activity, knows.then_some(key), room))
    }

    /// At the fire, `id` may copy one way it heard (D50, amended by D55):
    /// among the kept ways it holds an access to that differ from its own,
    /// the one whose teller fared best during its trial (the fewest days
    /// of distress, gathered a day breaking ties, [`Lately::fared`]), its
    /// credit next; the chance is `imitate_percent` scaled by its credit
    /// in what it heard (amended 29 November 2026: no telepathy, before
    /// by the teller's hidden will); with `imitate_loss_percent` a numeric way lands
    /// halfway between its own and the teller's. It copies what it heard
    /// said, never what it did not hear: nobody reads another's mind. A
    /// body under a trial copies nothing: the world is judging it.
    /// Copying the home moves the body's home: that is how a camp moves.
    fn imitate(&mut self, world: &World, rules: &Content, id: BodyId) {
        let trials = &rules.needs.trials;
        let day = today(world);
        let today32 = u32::try_from(day).unwrap_or(u32::MAX);
        let rep = &rules.needs.reputation;
        let seed = self.seed;
        let Some(mind) = self.minds.get(&id) else {
            return;
        };
        if mind.trial.is_some() {
            return;
        }
        let (whole, _) = heard_days(world, rules);
        let best = mind
            .heard_ways
            .iter()
            .filter_map(|access| {
                let Record::Trial {
                    body: teller,
                    way,
                    after,
                    kept: true,
                    during,
                    day: rec_day,
                    ..
                } = self.memory.get(access.record)?
                else {
                    return None;
                };
                // A home heard is not copied by prestige (D56, amended
                // 24 November 2026): a move is called at the fire and
                // each decides at its own balance. Nor the hands (D57):
                // hearing does not make them able, they are tried.
                if way.same(&mind.ways, after) || matches!(*way, Way::Home | Way::Hands) {
                    return None;
                }
                let standing = mind.standing_of(&self.memory, rep, *teller, today32);
                let credit = aged_credit(
                    memory::credit(
                        seed,
                        (id, mind.will),
                        (*teller, standing),
                        *rec_day,
                        access.day,
                    ),
                    (access.day, day, whole),
                );
                Some((
                    (during.fared(), credit, std::cmp::Reverse(access.record)),
                    (*teller, credit),
                    *way,
                    *after,
                ))
            })
            .max_by_key(|(rank, ..)| *rank);
        let Some((_, (from, prestige), way, theirs)) = best else {
            return;
        };
        let mind = self.minds.get_mut(&id).expect("its mind");
        let before = mind.ways;
        let keys = [u64::from(id.0), day];
        if scatter::roll(seed, purpose::TRIAL_COPY, &keys) % 100
            >= u64::from(trials.imitate_percent) * u64::from(prestige) / 100
        {
            return;
        }
        let lost = copy_way(mind, way, &theirs, seed, &keys, trials);
        mind.changed_day = Some(day);
        self.news.push(News::Copied {
            body: id,
            from,
            way,
            lost,
            before,
            after: mind.ways,
            at: world.tick().0,
        });
        // Its teller was listened to (D56).
        if let Some(teller) = self.minds.get_mut(&from) {
            teller.listened(&rules.needs.temperance, None);
        }
    }

    /// The control without the fire (`--no-fire`, D55): the imitation of
    /// before the fire, kept exactly so that a pair with and without the
    /// fire measures the fire and nothing else. At night at its camp,
    /// `id` may copy one way of the mate who fared best over `trial_days`
    /// (the fewest days of distress, gathered a day breaking ties,
    /// [`Lately::fared`]), better than it did; the chance is
    /// `imitate_percent` scaled by that mate's will. The way is drawn
    /// among those that differ; with `imitate_loss_percent` a numeric way
    /// lands halfway between its own and the mate's. A body under a trial
    /// copies nothing: the world is judging it. Copying the home moves the
    /// body's home: that is how a camp moves. It reads the mate's mind,
    /// which the fire never does.
    fn imitate_at_camp(&mut self, world: &World, rules: &Content, id: BodyId) {
        let trials = &rules.needs.trials;
        let day = today(world);
        let Some(body) = world.body(id) else {
            return;
        };
        let here = body.pos();
        let Some(mind) = self.minds.get(&id) else {
            return;
        };
        if mind.copied_night == Some(day) || mind.trial.is_some() {
            return;
        }
        let camp = mind.ways.home;
        if (here.x - camp.x).abs() > HOME_TILES || (here.y - camp.y).abs() > HOME_TILES {
            return;
        }
        let own = mind.lately(trials.trial_days).fared();
        let dusk = mind.home_at_dusk;
        let reach = i32::try_from(trials.imitate_tiles).unwrap_or(i32::MAX);
        let best = self
            .minds
            .iter()
            .filter(|(mate, m)| **mate != id && m.home_at_dusk == dusk)
            .filter_map(|(&mate, m)| {
                let at = world.body(mate)?.pos();
                ((at.x - here.x).abs() <= reach && (at.y - here.y).abs() <= reach)
                    .then(|| (m.lately(trials.trial_days).fared(), mate, m.ways, m.will))
            })
            .filter(|(fared, ..)| *fared > own)
            .max_by_key(|(fared, mate, ..)| (*fared, std::cmp::Reverse(*mate)));
        let mind = self.minds.get_mut(&id).expect("its mind");
        mind.copied_night = Some(day);
        let Some((_, from, theirs, will)) = best else {
            return;
        };
        let before = mind.ways;
        let seed = self.seed;
        let keys = [u64::from(id.0), day];
        if scatter::roll(seed, purpose::TRIAL_COPY, &keys) % 100
            >= u64::from(trials.imitate_percent) * u64::from(will) / 100
        {
            return;
        }
        let differ: Vec<Way> = Way::ALL
            .into_iter()
            .filter(|way| *way != Way::Hands && !way.same(&mind.ways, &theirs))
            .collect();
        if differ.is_empty() {
            return;
        }
        let pick = usize::try_from(scatter::roll(seed, purpose::TRIAL_COPY_WAY, &keys))
            .unwrap_or(0)
            % differ.len();
        let way = differ[pick];
        let lost = copy_way(mind, way, &theirs, seed, &keys, trials);
        mind.changed_day = Some(day);
        self.news.push(News::Copied {
            body: id,
            from,
            way,
            lost,
            before,
            after: mind.ways,
            at: world.tick().0,
        });
    }

    /// The plants of the chunks the minds saw last turns and could not
    /// place then ([`COLD_CHUNKS_PER_SECOND`]), as many as this turn allows,
    /// the minds in turn: learnt without a thought.
    fn learn_unseen(&mut self, world: &World, rules: &Content) {
        if self.pending.is_empty() {
            return;
        }
        let pending: Vec<BodyId> = self.pending.iter().copied().collect();
        for id in pending {
            let Some(mind) = self
                .minds
                .get_mut(&id)
                .filter(|mind| !mind.unseen.is_empty())
            else {
                self.pending.remove(&id);
                continue;
            };
            let Some(at) = mind.plants_from.filter(|_| world.body(id).is_some()) else {
                mind.unseen.clear();
                self.pending.remove(&id);
                continue;
            };
            self.food.refresh(world, rules);
            let sight = plant_sight_at(world, rules, at);
            let before = mind.unseen.len();
            let mut seen = BTreeMap::new();
            let mut patched = Vec::new();
            mind.unseen.retain(|&chunk| {
                !count_plants(
                    world,
                    rules,
                    &mut self.bearers,
                    &self.food,
                    (&mut seen, &mut patched),
                    (chunk, at, sight),
                )
            });
            if patch_reach(rules) > 0 && mind.unseen.len() < before {
                // A patch spreads over the chunks beside its own: what was
                // placed now completes the patches of what was placed
                // before, so the land in sight is read again, as a look
                // placing it all at once reads it.
                seen.clear();
                patched.clear();
                let (low, high) = (
                    Pos::new(at.x - sight, at.y - sight).chunk(),
                    Pos::new(at.x + sight, at.y + sight).chunk(),
                );
                for chunk in (low.y..=high.y)
                    .flat_map(|cy| (low.x..=high.x).map(move |cx| ChunkPos::new(cx, cy)))
                    .filter(|chunk| !mind.unseen.contains(chunk))
                {
                    count_plants(
                        world,
                        rules,
                        &mut self.bearers,
                        &self.food,
                        (&mut seen, &mut patched),
                        (chunk, at, sight),
                    );
                }
            }
            see_patches(rules, &self.food, &patched, &mut seen);
            if mind.unseen.len() < before {
                let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
                remember_places(
                    &self.food,
                    rules,
                    (id, day, world.tick().0),
                    mind,
                    seen,
                    &mut self.memory,
                    &mut self.news,
                );
            }
            if mind.unseen.is_empty() {
                self.pending.remove(&id);
            }
        }
    }

    /// Marks the minds the tick's events concern.
    fn notice(&mut self, events: &[Event], world: &World, rules: &Content) {
        let thought = &rules.needs.thought;
        // The young fed last turn: their meal is no thought of theirs
        // (step 5 of the audit of wakes).
        let handed = self.reserves.take_handed();
        for event in events {
            let body = match event {
                Event::DayStarted { .. } | Event::NightFell { .. } => {
                    // Each in its tick, by its id: not all at once.
                    let now = world.tick().0;
                    let spread = wake_spread(world);
                    for (id, mind) in &mut self.minds {
                        // A sleeper does not hear the dawn nor the dusk
                        // (the audit of wakes, step 2): it thinks when it
                        // wakes, its sleep done.
                        if !thought.wake_asleep
                            && world
                                .body(*id)
                                .is_some_and(|b| sleeps_on(b, rules, mind.past.2))
                        {
                            continue;
                        }
                        mind.wake(*id, now, spread);
                    }
                    continue;
                }
                Event::BodyStopped { body, .. }
                | Event::BodyBlocked { body, .. }
                | Event::MoveRefused { body, .. }
                | Event::DrinkRefused { body, .. }
                | Event::ActRefused { body, .. }
                | Event::BodyDrank { body, .. }
                | Event::BodyAte { body, .. }
                | Event::WorkStopped { body, .. }
                | Event::GatherRefused { body, .. }
                | Event::Gestured { body, .. }
                | Event::GestureRefused { body, .. }
                | Event::Spoiled {
                    holder: Some(body), ..
                } => *body,
                _ => continue,
            };
            if matches!(event, Event::BodyStopped { .. })
                && world.body(body).is_some_and(Body::is_pausing)
            {
                // A pause on a straight walk, its goal kept: the body
                // looks again for a way at the next tick and goes on by
                // itself. Not a stop, and nothing to think about: read as
                // one, each trunk on a far walk sent it back to its camp
                // (22 November 2026).
                continue;
            }
            if echo(event, thought, &handed) {
                continue;
            }
            if let Some(mind) = self.minds.get_mut(&body) {
                let heard = thought.wake_asleep
                    || !world
                        .body(body)
                        .is_some_and(|b| sleeps_on(b, rules, mind.past.2));
                if heard {
                    mind.due = true;
                } else {
                    // Asleep, it hears nothing (step 2): fallen asleep
                    // on its way or at its work, it drops what it was
                    // about, as its thought asleep did.
                    mind.doing = Doing::Nothing;
                }
                if heard
                    && matches!(
                        event,
                        Event::BodyStopped { .. }
                            | Event::BodyBlocked { .. }
                            | Event::MoveRefused { .. }
                    )
                {
                    mind.stopped = true;
                }
                if let Event::BodyBlocked { reason, .. } | Event::MoveRefused { reason, .. } = event
                    && heard
                {
                    mind.blocked = Some(*reason);
                    // A measure (D53, amended 26 November 2026): the days
                    // a walk of it was barred by water.
                    let day = today_u32(world);
                    if *reason == Blockage::Water && mind.water_day != day {
                        mind.water_day = day;
                        let tile = world.body(body).map_or(mind.ways.home, Body::pos);
                        self.news.push(News::Passage {
                            body,
                            place: (tile.x, tile.y),
                            step: PassageStep::WaterDay,
                            at: world.tick().0,
                        });
                    }
                }
                if let Event::BodyAte { item, .. } | Event::ActRefused { item, .. } = event {
                    // Eaten whole, refused or gone: looked at again when seen.
                    mind.food.remove(item);
                }
                if let Event::DrinkRefused { at, .. } = event {
                    mind.water.retain(|_, place| place.water != *at);
                }
                mind.slot.hears(event);
                match event {
                    Event::Gestured { gave, .. } => mind.handwork.came(*gave),
                    Event::GestureRefused { .. }
                    | Event::ActRefused {
                        act: crate::ItemAct::PickUp,
                        ..
                    } => handwork::refused(world, rules, (body, event), mind),
                    _ => {}
                }
                if let (Event::GatherRefused { .. }, Doing::Gathering(aim)) = (event, mind.doing) {
                    // Whatever the reason, not again before a later hour.
                    mind.leave_alone(aim.key, world.tick().0 + RETRY_HOURS * hour(world));
                }
            }
        }
    }
}

/// Which thresholds the body's gauges are past: (thirsty, parched,
/// hungry, asleep, collapsed). Collapsed: asleep with its fatigue at
/// [`COLLAPSED`] or more; it thinks again when it has slept under it.
/// Hungry: at [`HUNGRY`] or more, and, `was_hungry` (hungry when it last
/// thought), until its hunger falls under the content's
/// `thought.fed_under` (D53).
fn pasts(
    world: &World,
    rules: &Content,
    id: BodyId,
    was_hungry: bool,
) -> (bool, bool, bool, bool, bool) {
    world
        .body(id)
        .map_or((false, false, false, false, false), |body| {
            pasts_of(body, rules, was_hungry)
        })
}

/// [`pasts`] of a body already found.
fn pasts_of(body: &Body, rules: &Content, was_hungry: bool) -> (bool, bool, bool, bool, bool) {
    let c = body.condition();
    let hunger = c.hunger.points();
    (
        c.thirst.points() >= THIRSTY,
        c.thirst.points() >= PARCHED,
        hunger >= HUNGRY || (was_hungry && hunger >= rules.needs.thought.fed_under),
        c.asleep,
        c.asleep && c.fatigue.points() >= COLLAPSED,
    )
}

/// Whether `event` is the echo of something already decided, which
/// wakes nobody: a gather its own new intention, or its falling asleep,
/// stopped (the audit of wakes, step 1, `thought.wake_on_interrupt`
/// false: it has just decided; sleep has its threshold); a young one's
/// meal it was handed (step 5, `handed`: no thought of its own).
fn echo(event: &Event, thought: &crate::content::Thought, handed: &BTreeSet<BodyId>) -> bool {
    match event {
        Event::BodyAte { body, .. } => handed.contains(body),
        Event::WorkStopped {
            why: crate::WorkEnd::Interrupted,
            ..
        } => !thought.wake_on_interrupt,
        _ => false,
    }
}

/// Whether a body asleep sleeps on whatever it would think (D45): asleep,
/// and not parched, or parched but collapsed of fatigue. Such a body's
/// thought only lays down what it was about.
fn sleeps_on(body: &Body, rules: &Content, was_hungry: bool) -> bool {
    let (_, parched, _, asleep, collapsed) = pasts_of(body, rules, was_hungry);
    asleep && (!parched || collapsed)
}

/// Can a body stand on `pos`?
fn walkable(map: &Map, rules: &Content, pos: Pos) -> bool {
    map.get(pos)
        .is_some_and(|t| rules.movement.cost(t).is_some())
}

/// A tile and its eight neighbours, itself first, then in a fixed order.
const AROUND: [(i32, i32); 9] = [
    (0, 0),
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (1, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
];

/// The drinkable tile `pos` can drink from (itself first, then its
/// neighbours in a fixed order), if any.
fn water_by(map: &Map, pos: Pos) -> Option<Pos> {
    AROUND
        .iter()
        .map(|(dx, dy)| Pos::new(pos.x + dx, pos.y + dy))
        .find(|p| map.get(*p).is_some_and(Terrain::is_drinkable))
}

/// What a thirsty body does about the water held in a hollow (D57,
/// amended 29 November 2026: the evident, water seen is water): it
/// drinks from a hollow it carries that holds some; else from one lying
/// within its reach; else it walks to the nearest one lying in its sight
/// (the content's `hands.water.seen_tiles`) when that is nearer than
/// `known`, the drinking place it would go to. `None` when no hollow
/// holds water there, or the drinking place is as near: it goes on as
/// before. Whether the water is good, it does not see.
fn hollow_to_drink(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    known: Option<DrinkingPlace>,
) -> Option<Intention> {
    let water = rules.water()?;
    if let Some(&hollow) = world.water_carried(id, rules).first() {
        return Some(Intention::DrinkFrom { body: id, hollow });
    }
    let sight = i32::try_from(water.seen_tiles).unwrap_or(1);
    let &(hollow, at) = world.water_lying_near(here, sight, rules).first()?;
    if (at.x - here.x).abs() <= 1 && (at.y - here.y).abs() <= 1 {
        return Some(Intention::DrinkFrom { body: id, hollow });
    }
    if known.is_some_and(|place| far(place.stand, here) <= far(at, here)) {
        return None;
    }
    Some(Intention::MoveTo {
        body: id,
        target: at,
    })
}

/// The drinking place nearest `from`: the squares around it, growing a
/// tile at a time, up to [`CAMP_WATER_TILES`]; on a square, the nearest
/// tile first, ties in reading order.
fn nearest_drinking_place(map: &Map, rules: &Content, from: Pos) -> Option<DrinkingPlace> {
    for r in 0..=CAMP_WATER_TILES {
        let mut best: Option<DrinkingPlace> = None;
        for y in from.y - r..=from.y + r {
            let edge = y == from.y - r || y == from.y + r;
            let xs: Vec<i32> = if edge {
                (from.x - r..=from.x + r).collect()
            } else {
                vec![from.x - r, from.x + r]
            };
            for x in xs {
                let stand = Pos::new(x, y);
                if !walkable(map, rules, stand) {
                    continue;
                }
                if let Some(water) = water_by(map, stand)
                    && best.is_none_or(|b| far(stand, from) < far(b.stand, from))
                {
                    best = Some(DrinkingPlace { stand, water });
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// Squared distance between two tiles.
fn far(a: Pos, b: Pos) -> i64 {
    let (dx, dy) = (i64::from(a.x - b.x), i64::from(a.y - b.y));
    dx * dx + dy * dy
}

/// The body at `at` looks around: the drinking places and the food in
/// sight go into its memory, the food it remembers in sight but no longer
/// sees is forgotten. Sight is the ground's under its feet, a square of
/// that half-side. Gives back how many chunks it read for trees and
/// plants ([`THOUGHT_WORK_PER_SECOND`]).
#[allow(
    clippy::too_many_lines,
    reason = "one straight reading, top to bottom; splitting it would scatter the rule"
)] // one reading, top to bottom, of what it sees or does
fn look(
    world: &World,
    rules: &Content,
    id: BodyId,
    at: Pos,
    mind: &mut Mind,
    land: &mut Land<'_>,
) -> u64 {
    let map = world.map();
    let camp = mind.ways.home;
    let sight = sight_at(world, rules, at);
    let in_sight = |p: Pos| (p.x - at.x).abs() <= sight && (p.y - at.y).abs() <= sight;
    let (low, high) = (
        Pos::new(at.x - sight, at.y - sight).chunk(),
        Pos::new(at.x + sight, at.y + sight).chunk(),
    );
    // Water: the nearest drinking place of each chunk in sight, looked
    // for only when the body stands some steps from where it last looked
    // ([`LOOK_STEP`]; the ground does not change under it), and from the
    // water: each drinkable tile, then the
    // walkable tiles around it. A thought cost four milliseconds when it
    // tried every tile in sight as a place to stand. The places to stand
    // of each chunk are found once for all the minds (`shores_in`): a
    // place is the nearest of its chunk, its water the first drinkable
    // tile around it in reading order, both in sight.
    let new_place = mind
        .looked_from
        .is_none_or(|from| (from.x - at.x).abs().max((from.y - at.y).abs()) >= LOOK_STEP);
    if new_place {
        mind.looked_from = Some(at);
        for cy in low.y..=high.y {
            for cx in low.x..=high.x {
                let chunk = ChunkPos::new(cx, cy);
                if !land.shores.contains(&chunk) {
                    land.shores.insert(chunk, shores_in(map, rules, chunk));
                }
                let mut best: Option<((i64, i32, i32), DrinkingPlace)> = None;
                for shore in land.shores.get(&chunk).into_iter().flatten() {
                    let stand = shore.stand;
                    if !in_sight(stand) {
                        continue;
                    }
                    let key = (far(stand, at), stand.y, stand.x);
                    if best.is_some_and(|(b, _)| b <= key) {
                        continue;
                    }
                    let water = READING
                        .iter()
                        .enumerate()
                        .filter(|(bit, _)| shore.water & (1 << bit) != 0)
                        .map(|(_, (dx, dy))| Pos::new(stand.x + dx, stand.y + dy))
                        .find(|water| in_sight(*water));
                    if let Some(water) = water {
                        best = Some((key, DrinkingPlace { stand, water }));
                    }
                }
                if let Some((key, place)) = best {
                    let mut found = false;
                    mind.water
                        .entry(chunk)
                        .and_modify(|known| {
                            if key < (far(known.stand, at), known.stand.y, known.stand.x) {
                                *known = place;
                            }
                        })
                        .or_insert_with(|| {
                            found = true;
                            place
                        });
                    if found && !mind.water_found.iter().any(|(c, _)| *c == chunk) {
                        // Told at the fire tonight (D55).
                        mind.water_found.push((chunk, today_u32(world)));
                    }
                }
            }
        }
    }
    // Food: what lies in the chunks in sight, within sight; a hearth's
    // reserve is no food lying about (D58).
    mind.food.retain(|_, pos| !in_sight(*pos));
    let is_food = |material: &str| is_food(rules, material);
    if rules.spawns.iter().any(|spawn| is_food(&spawn.material)) {
        // The ground lays food of itself: every item of the chunks in sight.
        for cy in low.y..=high.y {
            for cx in low.x..=high.x {
                for item in world.items_in(ChunkPos::new(cx, cy)) {
                    if let Some(pos) = item.pos().filter(|p| in_sight(*p))
                        && is_food(item.material())
                        && land.reserves.camp_holding(item.id()).is_none()
                    {
                        mind.food.insert(item.id(), pos);
                    }
                }
            }
        }
    } else {
        // It lays none (dead wood and pebbles, today): only the items
        // bodies laid can be food, and making the ground's own for every
        // chunk in sight would cost a thought forty milliseconds.
        for cy in low.y..=high.y {
            for cx in low.x..=high.x {
                for item in world.laid_in(ChunkPos::new(cx, cy)) {
                    if let Some(pos) = item.pos().filter(|p| in_sight(*p))
                        && is_food(item.material())
                        && land.reserves.camp_holding(item.id()).is_none()
                    {
                        mind.food.insert(item.id(), pos);
                    }
                }
            }
        }
    }
    // Trees and plants bearing food, seen again only some steps away:
    // the brains place a chunk's plants once, but a meadow holds
    // thousands to look over. Seen closer than the horizon (D53,
    // [`plant_sight_at`]): the chunks within that sight.
    let moved = mind
        .plants_from
        .is_none_or(|from| (from.x - at.x).abs().max((from.y - at.y).abs()) >= LOOK_STEP);
    let mut read = 0;
    if moved {
        mind.plants_from = Some(at);
        mind.unseen.clear();
        let sight = plant_sight_at(world, rules, at);
        let (low, high) = (
            Pos::new(at.x - sight, at.y - sight).chunk(),
            Pos::new(at.x + sight, at.y + sight).chunk(),
        );
        // The nearest chunks first: a turn may not place them all.
        let mut chunks: Vec<ChunkPos> = (low.y..=high.y)
            .flat_map(|cy| (low.x..=high.x).map(move |cx| ChunkPos::new(cx, cy)))
            .collect();
        read = u64::try_from(chunks.len()).expect("fits");
        let own = at.chunk();
        chunks.sort_by_key(|c| ((c.x - own.x).abs().max((c.y - own.y).abs()), c.y, c.x));
        let mut seen = BTreeMap::new();
        let mut patched = Vec::new();
        for chunk in chunks {
            if !count_plants(
                world,
                rules,
                land.bearers,
                land.food,
                (&mut seen, &mut patched),
                (chunk, at, sight),
            ) {
                mind.unseen.push(chunk);
            }
        }
        see_patches(rules, land.food, &patched, &mut seen);
        let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
        let now = world.tick().0;
        // Each kind it sees plants of shows whether it bears: fruit on a
        // bush, or none (no telepathy, amended 1 December 2026).
        let kinds: BTreeSet<u16> = seen
            .values()
            .flatten()
            .filter(|k| k.plants > 0 || k.holding > 0)
            .map(|k| k.kind)
            .collect();
        for kind in kinds {
            mind.seasons.learn(kind, land.food.now(kind), day, false);
        }
        remember_places(
            land.food,
            rules,
            (id, day, now),
            mind,
            seen,
            land.memory,
            land.news,
        );
    }
    // Kept small: the water nearest home or its places, the food nearest
    // the camp.
    trim_water(mind, rules);
    while mind.food.len() > MEMORY_PLACES {
        let farthest = *mind
            .food
            .iter()
            .max_by_key(|(id, pos)| (far(**pos, camp), **id))
            .map(|(id, _)| id)
            .expect("not empty");
        mind.food.remove(&farthest);
    }
    read
}

/// What a body at `at` seeing `sight` tiles sees of the trees and plants
/// bearing food of `chunk`, counted by place and by kind into `seen`
/// (D53: a body remembers the corners, not the bushes), and of those in
/// season how many hold food worth a step now ([`Seen::holding`]: one
/// sees the fruit on a bush); `false` if the chunk's could not be placed
/// this turn. With patches (`thought.patch_tiles`), each plant bearing
/// now also goes into `patched`, for [`see_patches`] to weigh the small
/// ones by their patch once every chunk in sight is read.
fn count_plants(
    world: &World,
    rules: &Content,
    bearers: &mut Placed,
    food: &Food,
    (seen, patched): (&mut BTreeMap<PlaceKey, Vec<Seen>>, &mut Vec<Patched>),
    (chunk, at, sight): (ChunkPos, Pos, i32),
) -> bool {
    let by_patch = patch_reach(rules) > 0;
    let side = place_side(rules);
    let Some(placed) = bearers.get(world, food, chunk) else {
        return false;
    };
    // The chunk's changes found once, and its few places tallied here
    // before they join `seen`: the same sums, not a search a plant.
    let changes = world.changes_in(chunk);
    let mut tally: Vec<(PlaceKey, Vec<Seen>)> = Vec::new();
    for (bearer, kind) in placed.food() {
        let tile = bearer.at.tile();
        if (tile.x - at.x).abs() > sight || (tile.y - at.y).abs() > sight {
            continue;
        }
        let left = food.now(kind).and_then(|bears| {
            let (_, left_g) =
                world.ripe_of_crop_in(changes, bearer.source, bearer.at, bears.crop)?;
            Some((bears, left_g))
        });
        let kj = left.and_then(|(bears, left_g)| {
            kj_of_an_hour(bears.kj, rules.crops[bears.crop].per_hour_g, left_g)
        });
        if by_patch && let Some((_, left_g)) = left.filter(|l| l.1 > 0) {
            patched.push(Patched {
                tile,
                kind,
                left_g,
                alone: kj.is_some(),
            });
        }
        let place = place_of(tile, side);
        let at_place = tally
            .iter()
            .position(|(p, _)| *p == place)
            .unwrap_or_else(|| {
                tally.push((place, Vec::new()));
                tally.len() - 1
            });
        add_seen(
            &mut tally[at_place].1,
            Seen {
                kind,
                plants: 1,
                holding: u16::from(kj.is_some()),
                best_kj: kj.unwrap_or(0),
            },
        );
    }
    for (place, kinds) in tally {
        let into = seen.entry(place).or_default();
        for one in kinds {
            add_seen(into, one);
        }
    }
    true
}

/// The small plants `patched` in sight not worth a step alone, weighed by
/// their patch ([`patch_grams`], D53 amended 25 November 2026): each whose
/// patch holds [`GATHER_MIN_MINUTES`] of work counts as holding food at
/// its place in `seen`, the patch's hour its worth. A patch is seen from
/// any of its plants, so it counts at each place it spreads over.
fn see_patches(
    rules: &Content,
    food: &Food,
    patched: &[Patched],
    seen: &mut BTreeMap<PlaceKey, Vec<Seen>>,
) {
    let reach = patch_reach(rules);
    if reach == 0 || patched.iter().all(|p| p.alone) {
        return;
    }
    let side = place_side(rules);
    for (plant, grams) in patched.iter().zip(patch_grams(patched, reach)) {
        if plant.alone {
            continue;
        }
        let Some(bears) = food.now(plant.kind) else {
            continue;
        };
        if let Some(kj) = kj_with_patch(rules, bears, None, grams) {
            add_seen(
                seen.entry(place_of(plant.tile, side)).or_default(),
                Seen {
                    kind: plant.kind,
                    plants: 0,
                    holding: 1,
                    best_kj: kj,
                },
            );
        }
    }
}

/// Adds `one` to the kinds seen at a place, kept in kind order: plants
/// and those holding food summed, the best kept.
fn add_seen(kinds: &mut Vec<Seen>, one: Seen) {
    match kinds.binary_search_by_key(&one.kind, |k| k.kind) {
        Ok(i) => {
            let k = &mut kinds[i];
            k.plants = k.plants.saturating_add(one.plants);
            k.holding = k.holding.saturating_add(one.holding);
            k.best_kj = k.best_kj.max(one.best_kj);
        }
        Err(i) => kinds.insert(i, one),
    }
}

/// A place's rank in a memory ([`remember_places`]): the lower, the
/// better kept; total, the key breaking ties.
type Rank = (std::cmp::Reverse<(bool, u64)>, PlaceKey);

/// The rank of the place `key`, for a body at `at` whose way halves a
/// plant's worth at a walk of `walk` ([`worth`]): what it believes bears
/// now ([`Seasons`]) comes first, by
/// what an hour of its best kind gives, less the farther the place; then
/// the rest by their best crop: a fruit corner out of season does not
/// crowd out the spring's leaves.
fn rank_place(
    (food, known): (&Food, &Seasons),
    at: Pos,
    walk: (u64, u64),
    side: i32,
    key: PlaceKey,
    place: &Place,
) -> Rank {
    let (now, kj) = place.rank_kj(food, known);
    (
        std::cmp::Reverse((now, worth(kj, far(place_centre(key, side), at), walk))),
        key,
    )
}

/// The places `seen` by `id` on `day` (what and how many of each kind)
/// join the mind's; past the content's `thought.places_remembered`, the
/// places worth least from its home in walking time are forgotten (D53). A place heard of is corrected at this first look
/// (D55): the look is now its own, and if it found none of the food the
/// record told, the rumour is dispelled ([`News::Dispelled`]) and the
/// access dropped; the bare place is told tonight.
fn remember_places(
    food: &Food,
    rules: &Content,
    (id, day, now): (BodyId, u32, u64),
    mind: &mut Mind,
    seen: BTreeMap<PlaceKey, Vec<Seen>>,
    memory: &mut Store,
    news: &mut Vec<News>,
) {
    for (key, kinds) in seen {
        let place = mind.places.entry(key).or_default();
        for seen in kinds {
            place.saw(seen.kind, seen.plants, seen.holding, seen.best_kj);
        }
        place.looked_day = Some(day);
        mind.correct(key, id, &rules.needs.fire, food, memory, news, now);
    }
    trim_places(food, rules, mind, memory);
}

/// What a thought said is set in its mind's objective slot (D60): told,
/// nothing decided. Nothing without the content's `objective` section.
fn settle_objective(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    decided: bool,
    news: &mut Vec<News>,
) {
    let Some(slot) = &rules.needs.objective else {
        return;
    };
    let c = body.condition();
    let felt = objective::Felt {
        thirsty: mind.past.0,
        hungry: mind.past.2,
        asleep: c.asleep,
        cold: c.cold.is_full(),
    };
    let at = objective::Moment {
        now: world.tick().0,
        day: today_u32(world),
        per_day: world.calendar().ticks_per_day(),
    };
    mind.slot
        .settle(id, (felt, decided), slot.waiting as usize, at, news);
}

/// The minds' shared land, borrowed for a turn: the plants placed, the
/// places to drink found, what each kind bears now.
struct Land<'a> {
    /// The groups of the day (D56).
    groups: &'a mut BTreeMap<BodyId, Group>,
    bearers: &'a mut Placed,
    shores: &'a mut Lru<ChunkPos, Vec<Shore>>,
    food: &'a mut Food,
    /// The well (D55): the accesses a look confirms or drops.
    memory: &'a mut Store,
    /// What the looks tell (a rumour dispelled).
    news: &'a mut Vec<News>,
    /// Each hearth's reserve (D58).
    reserves: &'a mut pooling::Reserves,
}

/// What the body decides, now that it looked.
#[allow(
    clippy::too_many_lines,
    reason = "one straight reading, top to bottom; splitting it would scatter the rule"
)] // one reading, top to bottom, of what it sees or does
fn decide(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    id: BodyId,
    mind: &mut Mind,
    seed: u64,
) -> Option<Decision> {
    let Land {
        bearers,
        food,
        groups,
        memory,
        news,
        reserves,
        ..
    } = land;
    let food: &Food = food;
    let body = world.body(id)?;
    // An infant thinks nothing yet: it is carried and nursed (lot 3 B).
    if world.is_infant(body, rules) {
        return None;
    }
    let c = body.condition();
    let here = body.pos();
    stand_on(world, rules, (id, here), mind, (memory, news));
    let map = world.map();
    // Its ways as its home is now (amended 30 November 2026).
    mind.sync_trail(map, rules, here);
    let decision = |intention, why| Some(Decision { intention, why });
    let (thirsty, parched, hungry, asleep, collapsed) = pasts(world, rules, id, mind.past.2);
    if !asleep {
        // Awake at its camp, it sees its hearth's reserve (step 4).
        pooling::see_reserve(world, rules, reserves, here, mind);
    }
    // The world refuses a gather to a body whose arms and containers are
    // full (D57).
    let can_carry = body.food_room_g(&rules.movement) > 0;
    // Night is the dark it perceives, not an hour (1 December 2026): too
    // dark to see fruit within a hand's reach.
    let night = too_dark(world, rules, here);
    if !night {
        // In the light it knows where it is again.
        mind.astray = None;
    }
    let now = world.tick().0;
    // The close ones it sees, and the infant it carries home (D56,
    // amended 27 November 2026).
    if !asleep {
        search::see_kin(world, rules, here, mind);
        search::homeward(world, here, mind);
    }
    // Away from its camp, once a day, it chooses: home, stay or go on
    // (amended 25 November 2026).
    if !asleep {
        trip_turn(
            world,
            rules,
            (id, body, here),
            mind,
            (food, seed, hungry),
            news,
        );
    }
    let day = today(world);
    let out_today = mind.out.filter(|&(d, _)| d == day).map(|(_, c)| c);
    let going_home = out_today == Some(TripChoice::Home);
    if let Doing::Gathering(_) = mind.doing {
        if body.work().is_some() {
            // At work: it goes on unless thirst, hunger, night or its
            // choice to go home calls.
            if !thirsty && !hungry && !night && !going_home {
                return None;
            }
        } else {
            // The work ended, or was refused: the place is read again at
            // the next choice, a plant picked bare skipped then.
            mind.doing = Doing::Nothing;
        }
    }
    // At a gesture (D57): it goes on unless thirst, hunger, night or its
    // choice to go home calls.
    if body.making().is_some() && !thirsty && !hungry && !night && !going_home {
        return None;
    }
    if let Doing::ToGather(aim) = mind.doing
        && mind.stopped
    {
        stopped_short(world, rules, id, mind, aim, (memory, news));
    }
    // Its walk through a passage (D53, amended 26 November 2026): going
    // elsewhere, it is over; stopped at an elbow, it walks the next leg.
    let at_elbow = elbow_reached(mind, here);
    if let Doing::ToPlace(place) = mind.doing
        && mind.stopped
        && !at_elbow
        && !at_place(here, place, place_side(rules))
    {
        mind.via = None;
        // Stopped short of the place: the way there is not one it knows.
        // Left for the day, or it would try every corner beyond the same
        // river one after the other. Barred by water or rock (D32), the
        // place is seen, not reached, until one stands on it; stopped by
        // anything else, only the day.
        mind.doing = Doing::Nothing;
        leave_for_today(world, mind, place);
        if let Some(cause @ (Blockage::Water | Blockage::Rock)) = mind.blocked {
            bar(world, (id, place, cause), mind, (memory, news));
        }
    }
    // What to gather, chosen once a thought: hunger and the day's
    // gathering ask the same question of the same memory. And once an
    // hour (D53, [`goal`]): what it is going to is kept while it holds,
    // with whether the choice is fresh.
    let mut chosen: Option<(Option<Goal<'_>>, bool)> = None;
    let mut to_gather =
        |mind: &mut Mind, bearers: &mut Placed, groups: &mut BTreeMap<BodyId, Group>| {
            *chosen.get_or_insert_with(|| {
                planned(world, rules, food, bearers, groups, (id, here), mind, now)
                    .unwrap_or_else(|| goal(world, rules, food, bearers, here, mind, now))
            })
        };
    // Asleep, it sleeps on unless parched (D45: a parched body does not
    // sleep), and even parched while it lies collapsed of fatigue: a walk
    // would wake it for a tick and lay it down again.
    if asleep && (!parched || collapsed) {
        mind.doing = Doing::Nothing;
        mind.slot.asleep(now);
        return None;
    }
    // A goal held (D56, amended 24 November 2026): got there, or the
    // body says stop, before it drinks or eats.
    if let Some(end) = goal_ends(world, rules, (id, body, here), mind, (thirsty, hungry)) {
        let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
        let home = mind.ways.home;
        end_goal(rules, (id, now, day), mind, end, (memory, news));
        // Its move given up beyond a day: the way back is a journey too
        // (amended 30 November 2026).
        if mind.ways.home != home
            && let Some(set) = go_back(world, rules, id, mind)
        {
            news.push(set);
        }
    }
    let camp = mind.ways.home;
    // Thirst the new way (D60, second step), behind the content's
    // `objective.thirst`: on `Turn::Go` it bears its thirst and goes on.
    let new_thirst = rules.needs.objective.as_ref().filter(|o| o.thirst);
    if thirsty && let Some(slot) = new_thirst {
        let comings = mind.seasons.comings;
        if let Turn::Decide(decision) = objective::thirst(
            world,
            rules,
            slot,
            (id, here),
            mind,
            (seed, comings),
            parched,
        ) {
            return decision;
        }
    } else if thirsty {
        // At a drinking place: drink.
        if let Some(water) = water_by(map, here) {
            mind.doing = Doing::Nothing;
            mind.slot.say(Means::DrinkHere);
            return decision(
                Intention::Drink {
                    body: id,
                    at: water,
                },
                Why::Thirst,
            );
        }
        let nearest = mind
            .water
            .values()
            .min_by_key(|place| (far(place.stand, here), place.stand.y, place.stand.x))
            .copied();
        // Water in a hollow is water (D57, amended 29 November 2026): in
        // one it carries, it drinks; in one lying in its sight, nearer
        // than the drinking place it knows, it walks to it and drinks.
        if let Some(intention) = hollow_to_drink(world, rules, (id, here), nearest) {
            mind.doing = Doing::Nothing;
            return decision(intention, Why::Thirst);
        }
        if let Some(place) = nearest {
            let at_camp =
                (here.x - camp.x).abs() <= HOME_TILES && (here.y - camp.y).abs() <= HOME_TILES;
            if mind.doing == Doing::ToDrink(place) && mind.stopped {
                if at_camp {
                    // Stopped short of it from its camp: forget it, look
                    // again.
                    mind.water.retain(|_, p| *p != place);
                    mind.due = true;
                    return None;
                }
                // Stopped short far from its camp: the way it knows to the
                // water starts at the camp. It goes back there first.
                mind.doing = Doing::Home;
                setting_off(world, rules, (id, here, camp), mind, news);
                mind.slot.say(Means::CampForWater);
                return decision(
                    Intention::MoveTo {
                        body: id,
                        target: camp,
                    },
                    Why::Thirst,
                );
            }
            if mind.doing == Doing::Home && !mind.stopped && !at_camp {
                // On its way back to the camp: it goes on.
                return None;
            }
            mind.doing = Doing::ToDrink(place);
            // In its sight, the walk is a reflex; out of it, the place is
            // one it knows (D60).
            let sight = sight_at(world, rules, here);
            mind.slot.say(
                if within(place.stand, here, sight) && within(place.water, here, sight) {
                    Means::ToSeenWater
                } else {
                    Means::ToKnownWater
                },
            );
            return decision(
                Intention::MoveTo {
                    body: id,
                    target: place.stand,
                },
                Why::Thirst,
            );
        }
        let comings = mind.seasons.comings;
        let looks = go_looking(world, rules, id, here, mind, (seed, comings), Why::Thirst);
        return mind.says(looks, Means::LookForWater);
    }
    // A young one of its hearth seen hungry near it: it feeds it (D58,
    // the audit of wakes, step 5).
    if let Some(decision) =
        pooling::feed_young(world, rules, reserves, (id, body, here), mind, seed)
    {
        match (&decision.intention, mind.doing) {
            (Intention::Feed { young, .. }, _) => {
                mind.slot.say_for(Means::FeedYoung, Some(*young));
            }
            (_, Doing::ToFeed(young)) => mind.slot.say_for(Means::ToFeedYoung, Some(young)),
            _ => mind.slot.say(Means::ToFeedYoung),
        }
        return Some(decision);
    }
    // Hungry at its camp, it eats from its hearth's reserve before its
    // own, the young first (D58).
    if hungry
        && let Some(decision) =
            pooling::eat_at_hearth(world, rules, (reserves, news), (id, body, here), mind, seed)
    {
        mind.slot.say(Means::EatAtHearth);
        return Some(decision);
    }
    // Hungry, it eats from what it carries before it lays anything down,
    // its hearth's share too, a mouthful a thought while its hunger lasts
    // (D58, amended 29 November 2026; the project lead: "en général, on
    // met dans son ventre avant de mettre dans la réserve"). The rest goes
    // to its hearth; what it ate of its hearth's it owes again.
    if hungry && let Some(item) = carried_food(world, rules, id) {
        if mind.hearth_carried_kj > 0 {
            mind.hearth_meal = Some(now);
        }
        mind.doing = Doing::Nothing;
        mind.slot.say(Means::EatCarried);
        return decision(Intention::Eat { body: id, item }, Why::Hunger);
    }
    // A child fed by its hearth does not gather alone (D58).
    let fed = pooling::fed_by_hearth(world, rules, reserves, body);
    // Back at its camp (home from the day, or at night), its hunger met
    // first, it puts down at its hearth's reserve what it carries beyond
    // what it keeps (D58).
    let at_home = (here.x - camp.x).abs() <= HOME_TILES && (here.y - camp.y).abs() <= HOME_TILES;
    if at_home
        && (night
            || mind.doing == Doing::Home
            || mind.hearth_carried_kj > 0
            || pooling::store_short(world, rules, reserves, (id, body), mind))
        && let Some(decision) =
            pooling::put_down(world, rules, reserves, (id, body, night), mind, news)
    {
        mind.slot.say(Means::PutDown);
        return Some(decision);
    }
    // Hungry by night, it sleeps on it unless its reserve is weak: the
    // night's gathering gave crumbs and cost the sleep.
    if hungry && (!night || c.is_weak(&rules.needs)) {
        let nearest = mind
            .food
            .iter()
            .min_by_key(|(item, pos)| (far(**pos, here), **item))
            .map(|(item, pos)| (*item, *pos));
        if let Some((item, pos)) = nearest {
            if (pos.x - here.x).abs() <= 1 && (pos.y - here.y).abs() <= 1 {
                mind.doing = Doing::Nothing;
                mind.slot.say(Means::EatSeen);
                return decision(Intention::Eat { body: id, item }, Why::Hunger);
            }
            if mind.doing == Doing::ToEat(item, pos) && mind.stopped {
                mind.food.remove(&item);
                mind.due = true;
                return None;
            }
            mind.doing = Doing::ToEat(item, pos);
            mind.slot.say(Means::ToFoodSeen);
            return decision(
                Intention::MoveTo {
                    body: id,
                    target: pos,
                },
                Why::Hunger,
            );
        }
        // Going home by its choice, it gathers nor looks no more.
        if can_carry
            && !fed
            && !going_home
            && let (Some(goal), fresh) = to_gather(mind, bearers, groups)
        {
            if fresh {
                mind.chose_at = Some(now);
            }
            let decision = go_for(world, rules, (id, here), mind, goal, (Why::Hunger, news));
            let decision = follow_or_wait(world, rules, groups, id, mind, decision, now);
            return mind.says(decision, Means::GatherHungry);
        }
        // It knows the seasons: it goes looking by day, and only when
        // something is ripe somewhere. Out of season it bears its hunger
        // by its camp. The seasons it knows are those of the kinds in its
        // notes (amended 29 November 2026: before, every kind of the
        // calendar, seen or not); knowing none, nothing tells it to wait.
        let ripe_somewhere = ripe_known(mind);
        if !night && !fed && !going_home && ripe_somewhere {
            let comings = mind.seasons.comings;
            let looks = go_looking(world, rules, id, here, mind, (seed, comings), Why::Hunger);
            return mind.says(looks, Means::LookForFood);
        }
    }
    // Its search for an absent kin (D56, amended 27 November 2026).
    if let Turn::Decide(decision) = search::turn(world, rules, (id, body, here), mind, night, news)
    {
        return mind.says(decision, Means::SearchKin);
    }
    // A calm thought its hands reach is a free moment for its things to
    // think about (D50, amended 26 November 2026): read only when not
    // empty.
    if !night && !going_home && !mind.problems.is_empty() {
        let now = world.tick().0;
        let day = today(world);
        news.extend(problems::free_moment(
            world,
            rules,
            (memory, seed),
            (id, here, day, now),
            mind,
        ));
    }
    // Its hands (D57): a deed it knows and lacks what it gives, or a
    // gesture of a trial of its hands, on what lies around it.
    // Where its hands' means comes from (D60): a trial, begun from a
    // problem it lived or not, or a deed it keeps.
    let hands_means = match mind.trial.filter(|t| t.way == Way::Hands) {
        Some(trial) if trial.problem.is_some() => Means::HandsProblem,
        Some(_) => Means::HandsTrial,
        None => Means::HandsKept,
    };
    if !night
        && !going_home
        && let handwork::HandsTurn::Decide(decision) =
            handwork::hands_turn(world, rules, (id, here), mind, (seed, news))
    {
        return mind.says(decision, hands_means);
    }
    // The day's plan said at the fire (D56): a group's turn, a look out.
    // Its store, and what it saw its hearth needs of it (D58).
    // Its store counts what is laid at home (D58, amended 25 November
    // 2026): what it carries and its share of its hearth's reserve.
    let store = mind.ways.stock_kj + mind.hearth_owed();
    let carried = carried_kj(world, rules, id);
    let full = !can_carry
        || carried >= store
        || carried + pooling::known_share_kj(world, rules, reserves, mind) >= store;
    let mut gathers =
        !night && !fed && !going_home && (!full || on_the_way(world, groups, id, mind));
    let mut group_home = false;
    if !night {
        if let Turn::Decide(decision) =
            move_turn(world, rules, groups, (id, here), mind, (now, news))
        {
            return mind.says(decision, Means::Move);
        }
        if !fed && !going_home {
            match group_turn(world, rules, groups, (id, here), mind, full, now) {
                Turn::Go => {}
                Turn::Home => {
                    gathers = false;
                    group_home = true;
                }
                Turn::Decide(decision) => return mind.says(decision, Means::Group),
            }
        }
        if gathers && let Turn::Decide(decision) = look_out(world, rules, id, here, mind) {
            return mind.says(decision, Means::LookOut);
        }
    }
    if gathers && let (Some(goal), fresh) = to_gather(mind, bearers, groups) {
        if fresh {
            mind.chose_at = Some(now);
        }
        let decision = go_for(world, rules, (id, here), mind, goal, (Why::Gather, news));
        let decision = follow_or_wait(world, rules, groups, id, mind, decision, now);
        return mind.says(decision, Means::GatherStore);
    }
    let home = (here.x - camp.x).abs() <= HOME_TILES && (here.y - camp.y).abs() <= HOME_TILES;
    // Out by its choice by day (amended 25 November 2026), it does not
    // walk home: going on, it looks farther; staying, or with nothing to
    // go on to, it stays where it stands until the night.
    if !night && !home && matches!(out_today, Some(TripChoice::Stay | TripChoice::On)) {
        if out_today == Some(TripChoice::On) && !full {
            if mind.doing == Doing::Exploring(Why::Explore) && !mind.stopped {
                return None;
            }
            let comings = mind.seasons.comings;
            if let Some(decision) =
                go_looking(world, rules, id, here, mind, (seed, comings), Why::Explore)
            {
                mind.slot.say(Means::TripOn);
                return Some(decision);
            }
        }
        mind.doing = Doing::Nothing;
        mind.slot.say(Means::StayOut);
        if body.is_walking() || body.is_pausing() {
            // Walking (home, or to a place gone): it stops where it is.
            return decision(
                Intention::MoveTo {
                    body: id,
                    target: here,
                },
                Why::Gather,
            );
        }
        return None;
    }
    // Its way is to sleep out (D50): at night it lies down where it
    // stands, as if the camp were under its feet.
    // Holding a goal, it lies down where it stands too (D56, amended 24
    // November 2026): the night interrupts the walk. And out on a trip
    // (amended 25 November 2026).
    // Within half an hour's walk of home, it goes home even after
    // nightfall rather than lie down out there (the project lead, 25
    // November 2026: "s'il sait être pas trop loin du camp en termes de
    // temps, il décide de rentrer même après la tombée de la nuit"),
    // unless stopped short or exhausted (below, and the world).
    let lies_out = (mind.ways.sleep_out || mind.on_trip(day))
        && (!rules.needs.trips.on() || beyond_choice(world, rules, body, (here, camp)));
    if home || (night && (lies_out || mind.goal.is_some() || search::halts_at_night(mind))) {
        mind.doing = Doing::Nothing;
        if night && !c.asleep {
            mind.slot.say(Means::Sleep);
            return decision(Intention::Sleep { body: id }, Why::Night);
        }
        // Nothing to do: by night it sleeps on, by day it stays there.
        if !c.asleep {
            mind.slot.say(Means::Idle);
        }
        return None;
    }
    let why = if night { Why::Night } else { Why::Home };
    if mind.doing == Doing::Home {
        // On its way (something else made it think): it goes on.
        if !mind.stopped {
            return None;
        }
        // Stopped short of its camp, or at the point of its way it walked
        // back to (D53, amended 25 November 2026): the way home is the
        // way it came, point by point, the latest first ([`way_back`]).
        mind.slot.say(Means::GoHome);
        // Its walk was for its camp itself (no point of its way left to
        // walk back to), it came where it went, and in the dark it does
        // not see its camp there: lost (the brain audit of 1 December
        // 2026, B2), not stopped for want of a way.
        if mind.back_to.is_none()
            && mind.blocked.is_none()
            && here != camp
            && too_dark(world, rules, here)
            && !within(camp, here, sight_at(world, rules, here))
        {
            lost_in_the_dark(world, rules, (id, here, camp, seed), mind, (memory, news));
            if !c.asleep {
                mind.slot.say(Means::Sleep);
                return decision(Intention::Sleep { body: id }, Why::Night);
            }
            return None;
        }
        if let Some(target) = way_back(mind, camp) {
            let aim = in_the_dark(world, rules, (id, here, camp, target), mind);
            if aim != here {
                return decision(
                    Intention::MoveTo {
                        body: id,
                        target: aim,
                    },
                    why,
                );
            }
            // Where it thought its camp was, it does not see it: lost, it
            // lies down there till the light.
            lost_in_the_dark(world, rules, (id, here, camp, seed), mind, (memory, news));
            if !c.asleep {
                mind.slot.say(Means::Sleep);
                return decision(Intention::Sleep { body: id }, Why::Night);
            }
            return None;
        }
        // No way left it knows: it stays there, and tries again at the
        // next change rather than asking the same walk at once; at night
        // it lies down there rather than stand awake till dawn.
        home_walk_stopped(world, (id, here, camp), mind, news);
        mind.doing = Doing::Nothing;
        if night && !c.asleep {
            mind.slot.say(Means::Sleep);
            return decision(Intention::Sleep { body: id }, Why::Night);
        }
        // Nothing to do: by night it sleeps on, by day it stays there.
        if !c.asleep {
            mind.slot.say(Means::Idle);
        }
        return None;
    }
    mind.doing = Doing::Home;
    setting_off(world, rules, (id, here, camp), mind, news);
    // By the way it walked between its homes, if it holds one (amended
    // 30 November 2026), else straight.
    let (target, by_way) = set_off(mind, camp);
    if by_way {
        way_remembered(world, (id, here, camp), news);
    }
    let target = in_the_dark(world, rules, (id, here, camp, target), mind);
    mind.slot.say(Means::GoHome);
    if mind.stop.is_none() {
        let reason = if night {
            STOP_NIGHT
        } else if full {
            STOP_FULL
        } else if group_home {
            STOP_GROUP
        } else {
            STOP_NOTHING
        };
        mind.stop = Some((reason, carried_kj(world, rules, id)));
    }
    decision(Intention::MoveTo { body: id, target }, why)
}

/// A tree or plant to gather from, and the material its crop gives.
#[derive(Debug, Clone, Copy)]
struct Target<'a> {
    aim: Aim,
    gives: &'a str,
}

/// What a body goes for when it gathers: a tree or plant within the place
/// it stands at, or a place it remembers, with the tile to stand on.
#[derive(Debug, Clone, Copy)]
enum Goal<'a> {
    Plant(Target<'a>),
    Place(PlaceKey, Pos),
}
/// The day of the world, counted from its first.
/// How long a thing heard at the fire counts (D55, amended 1 December
/// 2026): by the same law as a belief's ([`Learning::belief_days`]), whole
/// for its whole seasons from the night heard, at half for its half
/// seasons more, then forgotten; heard again, it counts again from that
/// night. The days whole and the days to its forgetting; without the
/// content's `learning`, never forgotten, as before.
fn heard_days(world: &World, rules: &Content) -> (u64, u64) {
    rules
        .needs
        .learning
        .as_ref()
        .map_or((u64::MAX, u64::MAX), |l| {
            let (whole, total) = l.belief_days(world.calendar().days_per_cycle());
            (u64::from(whole), u64::from(total))
        })
}

/// `credit` in a thing heard on `heard`, on `today` (D55, amended 1
/// December 2026): halved past its `whole` days, as a belief's.
fn aged_credit(credit: u8, (heard, today, whole): (u32, u64, u64)) -> u8 {
    if today.saturating_sub(u64::from(heard)) >= whole {
        credit / 2
    } else {
        credit
    }
}

fn today(world: &World) -> u64 {
    world.tick().0 / world.calendar().ticks_per_day().max(1)
}

/// [`WAKE_SPREAD_SECONDS`] in ticks.
fn wake_spread(world: &World) -> u64 {
    (WAKE_SPREAD_SECONDS * u64::from(world.calendar().ticks_per_second())).max(1)
}

/// How often one of a group waiting at dawn looks up again, in game
/// seconds (D56): its caller set off walks 6 tiles in that time, within
/// [`crate::FOLLOW_TILES`], so a member waiting by it sees it go and
/// walks behind it.
pub const GROUP_WAIT_SECONDS: u64 = 4;

/// Members who stand at the group's place within this many game seconds
/// of their caller walked with it (D56: the measure of "look behind").
pub const TOGETHER_SECONDS: u64 = 60;

/// [`GROUP_WAIT_SECONDS`] in ticks.
fn group_wait(world: &World) -> u64 {
    (GROUP_WAIT_SECONDS * u64::from(world.calendar().ticks_per_second())).max(1)
}

/// A game hour, in ticks: a 24th of the day.
fn hour(world: &World) -> u64 {
    (world.calendar().ticks_per_day() / 24).max(1)
}

/// What an hour of gathering a plant of `kind` gives, in kilojoules: of
/// the crop giving `gives`, or of its best crop.
fn kj_per_hour(rules: &Content, kind: &str, gives: Option<&str>) -> u64 {
    rules
        .crops
        .iter()
        .filter(|crop| crop.on == kind && gives.is_none_or(|g| g == crop.gives))
        .filter_map(|crop| {
            let food = rules.material(&crop.gives)?.food?;
            Some(u64::from(crop.per_hour_g) * u64::from(food.energy_kj_per_kg) / 1000)
        })
        .max()
        .unwrap_or(0)
}

/// What an hour of a plant giving `kj_per_hour` of a full one, gathered
/// at `per_hour_g`, gives when `left_g` is left on it: an hour of it or
/// all of it, and nothing under [`GATHER_MIN_MINUTES`] of work.
fn kj_of_an_hour(kj_per_hour: u64, per_hour_g: u32, left_g: u32) -> Option<u64> {
    if u64::from(left_g) * 60 < u64::from(per_hour_g) * u64::from(GATHER_MIN_MINUTES) {
        return None;
    }
    Some(kj_per_hour * u64::from(left_g.min(per_hour_g)) / u64::from(per_hour_g.max(1)))
}

/// How far a patch reaches, in tiles on each axis (`thought.patch_tiles`,
/// D53 amended 25 November 2026); 0: each plant weighed alone.
fn patch_reach(rules: &Content) -> i32 {
    i32::try_from(rules.needs.thought.patch_tiles).unwrap_or(0)
}

/// A plant bearing food now, as a patch is summed from it (D53, amended
/// 25 November 2026): where it stands, its kind, the grams left on it,
/// and whether it holds [`GATHER_MIN_MINUTES`] of work alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Patched {
    tile: Pos,
    kind: u16,
    left_g: u32,
    alone: bool,
}

/// For each of `plants` not worth a step alone, the grams left on its
/// **patch**: on every plant of its kind within `reach` tiles of it on
/// each axis, itself counted (a kind bears one crop at a time, so the
/// same crop); 0 for those worth a step alone, weighed alone as before.
/// A forager picks a patch of dandelions, not a dandelion. The plants are
/// sorted once into squares of `reach`, so each sum reads the nine
/// squares around it, not every plant: three rows of three squares
/// side by side, each row found once for all the plants of a square
/// (D51, amended 26 November 2026; the same plants in the same order).
fn patch_grams(plants: &[Patched], reach: i32) -> Vec<u32> {
    let reach = reach.max(1);
    let square = |p: Pos| (p.x.div_euclid(reach), p.y.div_euclid(reach));
    let mut sorted: Vec<((u16, i32, i32), usize)> = plants
        .iter()
        .enumerate()
        .filter(|(_, p)| p.left_g > 0)
        .map(|(i, p)| {
            let (sx, sy) = square(p.tile);
            ((p.kind, sy, sx), i)
        })
        .collect();
    sorted.sort_unstable();
    // Where each of the three rows of squares around the square `key`
    // starts in `sorted`: a row is the squares `sx - 1` to `sx + 1` of
    // its kind, side by side in the sort.
    let rows = |(kind, sy, sx): (u16, i32, i32)| {
        [-1, 0, 1].map(|dy| {
            let from = sorted.partition_point(|(k, _)| *k < (kind, sy + dy, sx - 1));
            (from, (kind, sy + dy, sx + 1))
        })
    };
    let sum = |plant: &Patched, rows: &[(usize, (u16, i32, i32)); 3]| {
        let mut grams = 0u32;
        for &(from, last) in rows {
            for &(_, j) in sorted[from..].iter().take_while(|(k, _)| *k <= last) {
                let other = plants[j];
                if (other.tile.x - plant.tile.x).abs() <= reach
                    && (other.tile.y - plant.tile.y).abs() <= reach
                {
                    grams = grams.saturating_add(other.left_g);
                }
            }
        }
        grams
    };
    let mut out = vec![0u32; plants.len()];
    // The plants of a square holding grams, its rows found once.
    let mut i = 0;
    while i < sorted.len() {
        let key = sorted[i].0;
        let end = i + sorted[i..].partition_point(|(k, _)| *k == key);
        let around = rows(key);
        for &(_, j) in &sorted[i..end] {
            if !plants[j].alone {
                out[j] = sum(&plants[j], &around);
            }
        }
        i = end;
    }
    // One holding none is in no square: its rows found for it alone.
    for (j, plant) in plants.iter().enumerate() {
        if !plant.alone && plant.left_g == 0 {
            let (sx, sy) = square(plant.tile);
            out[j] = sum(plant, &rows((plant.kind, sy, sx)));
        }
    }
    out
}

/// What an hour of a plant of `kind` gives, `alone` what it gives by
/// itself ([`kj_of_an_hour`]) and `patch_g` the grams left on its patch
/// ([`patch_grams`]): a plant worth a step alone is weighed alone, as
/// before; one that is not, by its patch.
fn kj_with_patch(rules: &Content, bears: Bears, alone: Option<u64>, patch_g: u32) -> Option<u64> {
    alone.or_else(|| {
        (patch_g > 0)
            .then(|| kj_of_an_hour(bears.kj, rules.crops[bears.crop].per_hour_g, patch_g))
            .flatten()
    })
}

/// What a plant giving `kj_per_hour` is worth at `far_squared` (the
/// squared distance [`far`] gives) for a body whose way is `walk`: the
/// game minutes that halve the worth ([`Ways::worth_half_minutes`]) and
/// the millionths of a game minute a tile of its walk takes
/// ([`Mind::walk_worth`]). Halved at that walk: the brain counts in
/// walking time (the project lead, 24 November 2026: "Faut le passer non
/// en mètres, mais en temps de marche"), no longer at 32 tiles. Until 22
/// November 2026 the squared distance was taken for tiles (the brain
/// audit's P7).
fn worth(kj_per_hour: u64, far_squared: i64, (half_minutes, tile_umin): (u64, u64)) -> u64 {
    let tiles = u64::try_from(far_squared).unwrap_or(0).isqrt();
    let walk = tiles.saturating_mul(tile_umin) / 1000;
    let half = half_minutes.max(1).saturating_mul(1000);
    kj_per_hour.saturating_mul(half) / half.saturating_add(walk)
}

/// Is the choice made at `Mind::chose_at` still fresh: less than the
/// content's `thought.plant_choice_hours` old (D53).
fn still_chosen(world: &World, rules: &Content, mind: &Mind, now: u64) -> bool {
    let hours = u64::from(rules.needs.thought.plant_choice_hours);
    mind.chose_at
        .is_some_and(|at| now < at.saturating_add(hours.saturating_mul(hour(world))))
}

/// Is the place `key` one to go to now: known, bearing something not
/// spent, within reach today, not left alone for now.
fn place_open(world: &World, mind: &Mind, key: PlaceKey, now: u64) -> bool {
    mind.places.get(&key).is_some_and(|place| {
        place.bearing(&mind.seasons).is_some()
            && !place.is_barred()
            && place.not_before.is_none_or(|tick| now >= tick)
            && mind.out_of_reach.get(&key) != Some(&today(world))
    })
}

/// What the body goes for to gather (D53), and whether the choice is
/// fresh. Kept while it holds and was chosen less than the content's
/// `thought.plant_choice_hours` ago: the tree or plant it is going to
/// (`Doing::ToGather`), if its kind bears, it is not left alone and its
/// place is open; else the place it is going to (`Doing::ToPlace`), if
/// open. Else chosen anew: the place worth most ([`place_to_gather`]);
/// standing at it, the plant worth most there ([`pick_in_place`]), and
/// another place when that one holds nothing worth a step; a place with
/// no tile to stand on is left for the day. One looks at the pantry once
/// in a while: a perception, nothing tuned to a result.
fn goal<'a>(
    world: &World,
    rules: &'a Content,
    food: &Food,
    bearers: &mut Placed,
    here: Pos,
    mind: &mut Mind,
    now: u64,
) -> (Option<Goal<'a>>, bool) {
    let side = place_side(rules);
    let kept = still_chosen(world, rules, mind, now);
    if let Doing::ToGather(aim) = mind.doing
        && kept
        && let Some(bears) = mind.seasons.now(aim.kind)
        && mind
            .left_alone
            .get(&aim.key)
            .is_none_or(|&tick| now >= tick)
        && place_open(world, mind, place_of(aim.at.tile(), side), now)
    {
        return (
            Some(Goal::Plant(Target {
                aim,
                gives: rules.crops[bears.crop].gives.as_str(),
            })),
            false,
        );
    }
    let mut fresh = false;
    let mut place = match mind.doing {
        Doing::ToPlace(key) if kept && place_open(world, mind, key, now) => Some(key),
        _ => {
            fresh = true;
            place_to_gather(world, here, mind, now, side, None).map(|(key, _)| key)
        }
    };
    let mut tried = 0;
    while let Some(key) = place {
        tried += 1;
        if tried > places_remembered(rules) {
            break;
        }
        if at_place(here, key, side) {
            if let Some((target, worth)) =
                pick_in_place(world, rules, food, bearers, mind, &[], key, here, now)
            {
                // The look on arrival refreshed what this place holds:
                // another remembered fuller, less the walk, is gone to
                // instead.
                if let Some((other, better)) =
                    place_to_gather(world, here, mind, now, side, Some(key))
                    && better > worth
                {
                    fresh = true;
                    place = Some(other);
                    continue;
                }
                return (Some(Goal::Plant(target)), true);
            }
        } else if let Some(stand) = place_stand(world, rules, key, side) {
            if fresh
                && !matches!(mind.doing, Doing::ToPlace(k) if k == key)
                && let Some(seen) = mind.places.get(&key).and_then(|p| p.bearing(&mind.seasons))
            {
                let tiles = u32::try_from(far(place_centre(key, side), here).isqrt()).unwrap_or(0);
                mind.set_off = Some((tiles, seen.best_kj));
            }
            return (Some(Goal::Place(key, stand)), fresh);
        } else {
            leave_for_today(world, mind, key);
        }
        fresh = true;
        place = place_to_gather(world, here, mind, now, side, None).map(|(key, _)| key);
    }
    (None, fresh)
}

/// Its plan for today, if it holds one not done with (D56).
fn plan_today(world: &World, mind: &Mind) -> Option<Plan> {
    let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
    mind.plan.filter(|p| p.day == day && !p.done)
}

/// Done with its plan for today (D56): its own day again.
fn plan_done(mind: &mut Mind) {
    if let Some(plan) = mind.plan.as_mut() {
        plan.done = true;
    }
}

/// Whether the straight line from `a` to `b` crosses only passable tiles
/// (no water, no rock): a way walked there and back.
fn clear_line(map: &Map, a: Pos, b: Pos) -> bool {
    crate::map::line_clear(a.centre(), b.centre(), |p| map.is_passable(p))
}

/// Where a body looked from, each with how far it saw from there: the
/// points of its way `trail` and where it stood, `stood` (its camp, where
/// it stands now): the land it saw ([`seen_clear`]).
fn eyes_of(world: &World, rules: &Content, trail: &[Pos], stood: [Pos; 2]) -> Vec<(Pos, i32)> {
    stood
        .iter()
        .chain(trail)
        .map(|&p| (p, sight_at(world, rules, p)))
        .collect()
}

/// Whether the straight line from `a` to `b` crosses no water nor rock
/// that a body saw (amended 30 November 2026): a tile within its sight
/// of where it looked from (`eyes`, [`eyes_of`]). A tile it never saw is
/// not known to bar the way.
fn seen_clear(map: &Map, eyes: &[(Pos, i32)], (a, b): (Pos, Pos)) -> bool {
    crate::map::line_clear(a.centre(), b.centre(), |p| {
        map.is_passable(p) || !eyes.iter().any(|&(at, sight)| within(p, at, sight))
    })
}

/// Whether `a` and `b` stand within `tiles` of each other on each axis.
fn within(a: Pos, b: Pos, tiles: i32) -> bool {
    (a.x - b.x).abs() <= tiles && (a.y - b.y).abs() <= tiles
}

/// What its plan for today says to gather (D56), if it holds one with a
/// place: the place it said it goes to, or its group's when the caller
/// moved it on and it stands in sight of the caller; standing there, the
/// plant worth most that no mate of its group is at. The place found bare:
/// the caller moves the group on to the best place it knows from there,
/// or the group ends; anyone else is done with its plan. `None`: no plan
/// for this, its own choice ([`goal`]).
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "one reading of one plan"
)]
fn planned<'a>(
    world: &World,
    rules: &'a Content,
    food: &Food,
    bearers: &mut Placed,
    groups: &mut BTreeMap<BodyId, Group>,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    now: u64,
) -> Option<(Option<Goal<'a>>, bool)> {
    let plan = plan_today(world, mind)?;
    let mut key = plan.place?;
    let side = place_side(rules);
    let day = today(world);
    let mut group = plan.leader.and_then(|leader| groups.get_mut(&leader));
    if let Some(g) = group.as_deref_mut() {
        // Its caller's call home or end is known only when it sees the
        // caller (no telepathy, amended 30 November 2026).
        let leader = g.members[0];
        let sees_caller = id == leader
            || world
                .body(leader)
                .is_some_and(|b| within(b.pos(), here, sight_at(world, rules, here)));
        if sees_caller && (g.home || g.ended.is_some()) {
            return None;
        }
        if g.place != key {
            let sight = plant_sight_at(world, rules, here);
            let leader = g.members[0];
            let sees = id == leader
                || world
                    .body(leader)
                    .is_some_and(|b| within(b.pos(), here, sight));
            if !sees {
                g.left.insert(id);
                plan_done(mind);
                return None;
            }
            key = g.place;
            if let Some(p) = mind.plan.as_mut() {
                p.place = Some(key);
            }
        }
    }
    let blocked = mind.out_of_reach.get(&key) == Some(&day)
        || mind.places.get(&key).is_some_and(Place::is_barred);
    if blocked || !mind.places.contains_key(&key) {
        if let Some(g) = group.as_deref_mut() {
            if g.members[0] == id {
                // Could not walk there: told as what it was, not as bare.
                g.ended = Some(if blocked {
                    GroupEnd::Blocked
                } else {
                    GroupEnd::Bare
                });
            } else {
                g.left.insert(id);
            }
        }
        plan_done(mind);
        return None;
    }
    if at_place(here, key, side) {
        // The plants its mates in sight are at or going to (no
        // telepathy, amended 29 November 2026): a mate out of sight is
        // not known to be on a bush.
        let sight = plant_sight_at(world, rules, here);
        let taken: Vec<(ChunkPos, Source)> = group.as_deref().map_or_else(Vec::new, |g| {
            g.taken
                .iter()
                .filter(|(m, _)| {
                    **m != id
                        && world
                            .body(**m)
                            .is_some_and(|b| within(b.pos(), here, sight))
                })
                .map(|(_, k)| *k)
                .collect()
        });
        if let Some(g) = group.as_deref_mut() {
            g.arrived.entry(id).or_insert(now);
        }
        if let Some((target, _)) =
            pick_in_place(world, rules, food, bearers, mind, &taken, key, here, now)
        {
            if let Some(g) = group.as_deref_mut() {
                g.taken.insert(id, target.aim.key);
            }
            return Some((Some(Goal::Plant(target)), true));
        }
        // Nothing to gather where it went: an empty visit, a day of
        // nothing in its notes of the grove (amended 24 November 2026).
        if let Some(b) = world.body(id) {
            let saved = walk_permille(rules, b, mind.from_home * 2);
            mind.acted_at(
                (place_of(here, grove_side(rules)), true, key),
                saved,
                [0; SENSES],
            );
        }
        if let Some(g) = group
            && g.members[0] == id
        {
            if let Some((next, _)) = place_to_gather(world, here, mind, now, side, Some(key))
                && let Some(stand) = place_stand(world, rules, next, side)
            {
                g.place = next;
                g.taken.clear();
                if let Some(p) = mind.plan.as_mut() {
                    p.place = Some(next);
                }
                return Some((Some(Goal::Place(next, stand)), true));
            }
            g.ended = Some(GroupEnd::Bare);
        }
        plan_done(mind);
        return None;
    }
    if let Some(stand) = place_stand(world, rules, key, side) {
        return Some((Some(Goal::Place(key, stand)), false));
    }
    plan_done(mind);
    None
}

/// What a member of a group does on its way to the group's place (D56):
/// it walks behind its caller ([`Intention::Follow`]) while it sees the
/// caller walking (amended 30 November 2026); it waits by the caller, an hour after the fire at
/// most, while the caller has not set off; otherwise it walks as decided.
fn follow_or_wait(
    world: &World,
    rules: &Content,
    groups: &mut BTreeMap<BodyId, Group>,
    id: BodyId,
    mind: &mut Mind,
    decision: Option<Decision>,
    now: u64,
) -> Option<Decision> {
    let d = decision?;
    let Some(plan) = plan_today(world, mind) else {
        return Some(d);
    };
    let Some(leader) = plan.leader else {
        return Some(d);
    };
    let there = match plan.place {
        Some(place) => mind.doing == Doing::ToPlace(place),
        // A move walks to the new home (D56, amended 24 November 2026).
        None => plan.moving && mind.doing == Doing::Home,
    };
    if !there {
        return Some(d);
    }
    let (Some(g), Some(lead), Some(body)) =
        (groups.get_mut(&leader), world.body(leader), world.body(id))
    else {
        return Some(d);
    };
    let early = now < g.dawn + hour(world) && !g.arrived.contains_key(&leader);
    if leader == id {
        // The caller waits, an hour after dawn at most, while a member
        // still sleeps or has not come within reach of it.
        let waits = early && !g.started && members_away(world, rules, g, body);
        if waits {
            mind.doing = Doing::Nothing;
            if rules.needs.decisions.behind_glance {
                // Woken by the members it waits for, or its hour up.
                mind.glance = Some(Glance::Members);
                mind.wake_at = Some(g.dawn + hour(world));
            } else {
                mind.wake_at = Some(now + group_wait(world));
            }
            return None;
        }
        return look_behind(world, rules, g, (id, body), mind, d, now);
    }
    let Intention::MoveTo { target, .. } = d.intention else {
        return Some(d);
    };
    if g.home {
        return Some(d);
    }
    let near = within(lead.pos(), body.pos(), crate::FOLLOW_TILES);
    // The caller is gone to stand by only when seen (no telepathy,
    // amended 29 November 2026): out of its sight, it walks as decided.
    let seen = within(lead.pos(), body.pos(), sight_at(world, rules, body.pos()));
    // It follows its caller as long as it sees it walking (amended 30
    // November 2026: before, only within FOLLOW_TILES at its own thought,
    // some eight seconds of the caller's walk): near, it takes its way
    // whole; farther, it walks to where it sees it, and the caller, seeing
    // it walk behind, waits for it ([`behind_of`]).
    if seen && lead.is_walking() && !lead.condition().asleep {
        if near {
            g.followed.insert(id);
        }
        return Some(Decision {
            intention: Intention::Follow {
                body: id,
                leader,
                target: if near { target } else { lead.pos() },
            },
            why: d.why,
        });
    }
    if early && !lead.is_walking() && seen {
        if near {
            // The caller has not set off (or still sleeps): it waits by it.
            mind.doing = Doing::Nothing;
            if rules.needs.decisions.behind_glance {
                // Woken when its caller sets off, or the hour is up.
                mind.glance = Some(Glance::Caller(leader));
                mind.wake_at = Some(g.dawn + hour(world));
            } else {
                mind.wake_at = Some(now + group_wait(world));
            }
            return None;
        }
        // It goes to stand by its caller first.
        return Some(Decision {
            intention: Intention::MoveTo {
                body: id,
                target: lead.pos(),
            },
            why: d.why,
        });
    }
    Some(d)
}

/// Whether `id`, under no trial, starts one today (D50): in distress long
/// enough, by the daily chance of its will; with nothing wrong, by the
/// far smaller chance of a bold will to search for better (amended 24
/// November 2026), judged the same.
fn wants_to_try(trials: &Trials, seed: u64, (id, day): (BodyId, u64), mind: &Mind) -> bool {
    // Never under the floor of every trial (D50, amended 25 November
    // 2026), whatever the will, calm or in distress.
    let floor = u64::from(trials.try_floor_permille);
    if mind.distress_days >= trials.trial_after_days {
        let roll = scatter::roll(seed, purpose::TRIAL_TRY, &[u64::from(id.0), day]);
        let percent = trials.try_percent(mind.will);
        if percent * 10 >= floor {
            roll % 100 < percent
        } else {
            roll % 1000 < floor
        }
    } else {
        scatter::roll(seed, purpose::TRIAL_CALM, &[u64::from(id.0), day]) % 1000
            < trials.calm_try_permille(mind.will).max(floor)
    }
}

/// What walking `tiles` costs `body`, in per mille of a day's food (D50,
/// amended 24 November 2026: walking costs energy).
fn walk_permille(rules: &Content, body: &Body, tiles: u64) -> u64 {
    let c = body.condition();
    let j =
        tiles * u64::from(rules.needs.walk_j_per_m) * u64::from(c.size_permille.min(1000)) / 1000;
    j * 1000 / c.need_j_per_day(&rules.needs).max(1)
}

/// The day closed at nightfall in `season`, to be noted where it lies at
/// the next dawn (D50, D53 amended): the hunger and thirst left, in per
/// mille of a day (a gauge point is a hundredth), the day's walk, and what
/// it did place by place. The cold is read at dawn. The push is felt
/// ([`push_of`], amended 24 November 2026): the day joins its recent days,
/// which are weighed against its usual days of the season before the day
/// joins those too.
fn night_of(
    world: &World,
    rules: &Content,
    (body, gathered_kj, season): (&Body, u64, u8),
    mind: &mut Mind,
) -> Night {
    let c = body.condition();
    let mut losses = [0; SENSES];
    losses[Sense::Food as usize] = u64::from(c.hunger.points()) * 10;
    losses[Sense::Water as usize] = u64::from(c.thirst.points()) * 10;
    mind.walk_kilotile = walk_permille(rules, body, 1000);
    let ground = world
        .map()
        .get(body.pos())
        .map_or(0, |t| rules.movement.speed_cm_per_s(t));
    mind.day_tiles = light_walk(world, rules, body, ground);
    let felt = if ground > 0 {
        ground
    } else {
        rules.movement.walk_speed_cm_per_s
    };
    mind.tile_umin = tile_umin(world, paced_cm(rules, body, felt));
    let keep = u64::from(rules.needs.trials.lived_keep_permille);
    let got = gathered_kj * 1000 / need_kj_per_day(rules, body).max(1);
    let (sum, days) = mind.gathered;
    mind.gathered = (sum * keep / 1000 + got * 1000, days * keep / 1000 + 1000);
    let tiles = std::mem::take(&mut mind.walked_today);
    let banks: u64 = mind.day_places.iter().map(|a| a.banks).sum();
    let (drinks, days) = mind.drinks.at_banks;
    mind.drinks.at_banks = (
        drinks * keep / 1000 + banks * 1000,
        days * keep / 1000 + 1000,
    );
    mind.drinks.last_from_home = mind.drinks.from_home.take();
    let drink = mind.drinks.last_from_home.unwrap_or(0);
    mind.season = season;
    let moving = &rules.needs.moving;
    if moving.on() {
        let today = Usual {
            gathered: got,
            tiles: tiles.saturating_sub(drink * 2),
            drink,
            nights: losses[Sense::Food as usize] + losses[Sense::Water as usize],
            weight: 0,
        };
        mind.recent.fade(moving.recent_keep_permille);
        mind.recent.add(&today);
        let s = usize::from(season.min(3));
        mind.push = push_of(&mind.recent, &mind.usual[s], mind.walk(rules));
        mind.usual[s].fade(moving.usual_keep_permille);
        mind.usual[s].add(&today);
    }
    Night {
        losses,
        walk: walk_permille(rules, body, tiles),
        day: std::mem::take(&mut mind.day_places),
    }
}

/// What a body's day `day` was, as it lies down to note it (amended 24
/// November 2026): the food gathered, where most, and whether that was
/// near its home (the middle of its grove, of `grove` tiles, `near` it:
/// within [`GROVE_NEAR_MINUTES`] of walk).
fn yesterday_of(night: &Night, day: u32, near: impl Fn(Pos) -> bool, grove: i32) -> Yesterday {
    let food = |a: &DayAct| a.gains[Sense::Food as usize];
    let gathered = night.day.iter().filter(|a| a.grove).map(food).sum();
    let most = night
        .day
        .iter()
        .filter(|a| a.grove && food(a) > 0)
        .max_by_key(|a| (food(a), std::cmp::Reverse(a.place)));
    Yesterday {
        day,
        gathered,
        grove: most.map(|a| (a.place, food(a), a.spot, a.saved)),
        near: most.is_none_or(|a| near(place_centre(a.place, grove))),
    }
}

/// The season of `day` (days from the world's birth), 0 (spring) to 3
/// (winter).
fn season_of_day(world: &World, day: u64) -> u8 {
    let c = world.calendar();
    c.season_of(day % u64::from(c.days_per_cycle().max(1))) as u8
}

/// The first and last days of the season holding `day`, never reaching
/// before the world's first day.
fn season_bounds(world: &World, day: u64) -> (u64, u64) {
    let cycle = u64::from(world.calendar().days_per_cycle().max(1));
    let season = season_of_day(world, day);
    let (mut first, mut last) = (day, day);
    while first > 0 && day - first < cycle && season_of_day(world, first - 1) == season {
        first -= 1;
    }
    while last - day < cycle && season_of_day(world, last + 1) == season {
        last += 1;
    }
    (first, last)
}

/// The season a short trial of `way` begun on `day` is held within (D50,
/// amended 25 November 2026: a trial is judged over a span where its
/// effect can show, without the change of season deciding it): its
/// first and last days. `None` for a way judged on its horizon in
/// seasons, or when the season is too short to hold a trial (the rule
/// cannot hold, the trial is judged as before).
fn trial_season(world: &World, trials: &Trials, way: Way, day: u64) -> Option<(u64, u64)> {
    if !trials.short(way.key()) {
        return None;
    }
    let (first, last) = season_bounds(world, day);
    (last - first >= u64::from(trials.trial_days)).then_some((first, last))
}

/// Whether a trial of `way` may begin on `day` (D50, amended 25 November
/// 2026): a short one only when its days end within the day's season,
/// so the change of season never judges it; it waits for the next.
fn trial_fits(world: &World, trials: &Trials, way: Way, day: u64) -> bool {
    trial_season(world, trials, way, day)
        .is_none_or(|(_, last)| day + u64::from(trials.trial_days) <= last)
}

/// What the days before a trial of `way` begun on `day` gave, the judge's
/// other side when it hears nobody (D50): its days of the trial's
/// length; for a short trial only those of its own season (amended 25
/// November 2026), scaled to the trial's days as the heard days are.
fn before_trial(world: &World, trials: &Trials, mind: &Mind, way: Way, day: u64) -> Lately {
    let days = trials.days_for(way.key(), world.calendar().days_per_cycle());
    match trial_season(world, trials, way, day) {
        Some((first, _)) => {
            // As before when the season holds them all (the days kept
            // as many, at the world's start, as there are).
            let kept = days.min(u32::try_from(mind.days.len()).unwrap_or(u32::MAX));
            let own = u32::try_from(day - first + 1).unwrap_or(u32::MAX).min(kept);
            mind.lately(own).scaled(own, kept)
        }
        None => mind.lately(days),
    }
}

/// The day a trial of the hands counts its days from once it learnt a
/// deed on `day` (D57): that day, so the judge sees the days with the new
/// thing, but never so late that its days leave the season (D50, amended
/// 25 November 2026).
fn restarted_day(world: &World, trials: &Trials, trial: &Trial, day: u64) -> u64 {
    match trial_season(world, trials, trial.way, day) {
        Some((_, last)) => day
            .min(last.saturating_sub(u64::from(trials.trial_days)))
            .max(trial.started_day),
        None => day,
    }
}

/// Why `id` first went home from gathering today and what it carried,
/// told at nightfall (lot 5b, a measure of the review), when the callers
/// review their companions.
fn stopped(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    now: u64,
) -> Option<News> {
    let (why, stop_kj) = mind.stop.take().unwrap_or((STOP_NONE, 0));
    rules.needs.decisions.reviews().then(|| News::Stopped {
        body: id,
        why,
        stop_kj,
        evening_kj: carried_kj(world, rules, id),
        need_kj: need_kj_per_day(rules, body),
        at: now,
    })
}

/// What a body did its day, kept in its habit when decisions are on, and
/// told as [`News::Habit`] (D56). With the will tempered, its activities
/// are judged (D56): yesterday's look out by whether it found a place it
/// told new at the fire this dawn, today's walk to a place by whether it
/// gathered a day of its need, today's silence at the fire by whether its
/// children were fed (`kin_fed`: none of them hungry; `None`: no child);
/// a season ended (`season`), its will and confidences come back toward
/// its innate will first.
fn close_habit(
    (rules, days_per_cycle): (&Content, u32),
    body: &Body,
    id: BodyId,
    mind: &mut Mind,
    (day, gathered_kj, now): (u64, u64, u64),
    (kin_fed, season, indirect): (Option<bool>, bool, bool),
    news: &mut Vec<News>,
) {
    if season {
        mind.relax(&rules.needs.temperance);
    }
    let plan = mind.plan.take().filter(|p| u64::from(p.day) == day);
    let act = plan.map_or(Act::Nothing, |p| p.act);
    let bare = std::mem::take(&mut mind.bare_today);
    let decisions = &rules.needs.decisions;
    let need = need_kj_per_day(rules, body).max(1);
    let fed = gathered_kj >= need_kj_per_day(rules, body);
    if decisions.on() {
        let temper = &rules.needs.temperance;
        if temper.on() {
            let looked = mind
                .habit
                .last()
                .filter(|b| *b & 0x0f == Act::Looked.code());
            // An indirect success (PR 1 ter): one who joined its call or
            // followed its answer came back fed; it counts as its own day
            // of gathering fed, once a day.
            // A day of moving is not one of gathering (D56, amended 24
            // November 2026).
            let gathering = matches!(act, Act::Alone | Act::Called | Act::Joined)
                && !plan.is_some_and(|p| p.moving);
            let judged = [
                looked.map(|b| ("explore", b & HABIT_FOUND != 0)),
                gathering.then_some(("gather", fed || indirect)),
                (indirect && !gathering).then_some(("gather", true)),
                plan.filter(|_| act == Act::Nothing)
                    .and(kin_fed)
                    .map(|k| ("stay", k)),
            ];
            for (name, success) in judged.into_iter().flatten() {
                if let Some(i) = temper.activity(name) {
                    news.extend(mind.judge_day(temper, i, success, (id, now)));
                }
            }
        }
        let mut byte = act.code();
        if bare > 0 {
            byte |= HABIT_BARE;
        }
        if fed {
            byte |= HABIT_FED;
        }
        mind.habit.push(byte);
        let keep = usize::try_from(decisions.habit_days(days_per_cycle)).unwrap_or(usize::MAX);
        if mind.habit.len() > keep {
            let extra = mind.habit.len() - keep;
            mind.habit.drain(..extra);
        }
    }
    news.push(News::Habit {
        body: id,
        act,
        decided: plan.is_some(),
        kj_percent: u32::try_from(gathered_kj * 100 / need).unwrap_or(u32::MAX),
        bare,
        at: now,
    });
}

/// With the will tempered (D56): whether each parent's children are fed
/// tonight ([`kin_fed`]), and whether a season ends with this day (the
/// will and the confidences come back toward the innate then).
fn temper_today(
    world: &World,
    rules: &Content,
    day: u64,
    minds: &BTreeMap<BodyId, Mind>,
) -> (BTreeMap<BodyId, bool>, bool) {
    if !rules.needs.temperance.on() {
        return (BTreeMap::new(), false);
    }
    let season = u64::from(world.calendar().days_per_cycle() / 4).max(1);
    (
        kin_fed(world, rules, minds),
        day > 0 && day.is_multiple_of(season),
    )
}

/// Whether the children under `follows_mother_years` of each parent are
/// fed at nightfall (D56): none of them hungry. Parents without such a
/// child are not in it. With `temperance.kin_seen` (the audit of wakes,
/// step 6), only the children it sees: both at its camp at nightfall.
fn kin_fed(
    world: &World,
    rules: &Content,
    minds: &BTreeMap<BodyId, Mind>,
) -> BTreeMap<BodyId, bool> {
    let young = u64::from(rules.needs.decisions.follows_mother_years) * 1000;
    let seen_only = rules.needs.temperance.kin_seen;
    let sees = |parent: BodyId, child: &Body| {
        minds.get(&parent).is_some_and(|mind| {
            world
                .body(parent)
                .is_some_and(|p| pooling::at_camp(rules, p.pos(), mind))
                && pooling::at_camp(rules, child.pos(), mind)
        })
    };
    let mut fed: BTreeMap<BodyId, bool> = BTreeMap::new();
    for child in world.bodies() {
        if child.condition().vitality.points() == 0 || world.age_milli(child) >= young {
            continue;
        }
        let ok = child.condition().hunger.points() < HUNGRY;
        for parent in [child.mother(), child.father()].into_iter().flatten() {
            if seen_only && !sees(parent, child) {
                continue;
            }
            let entry = fed.entry(parent).or_insert(true);
            *entry = *entry && ok;
        }
    }
    fed
}

/// One called by name changed its mind (D56, PR 1 ter): the room kept for
/// it is given back.
fn unreserve(
    reserved: &mut BTreeMap<BodyId, (BodyId, PlaceKey)>,
    rooms: &mut BTreeMap<PlaceKey, (u32, u32, Option<BodyId>)>,
    id: BodyId,
) {
    if let Some((_, key)) = reserved.remove(&id)
        && let Some(room) = rooms.get_mut(&key)
    {
        room.1 = room.1.saturating_sub(1);
    }
}

/// One who followed another today (D56, PR 1 ter).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Follow {
    /// The follower.
    body: BodyId,
    /// The one followed.
    whom: BodyId,
    /// How ([`FOLLOW_JOINED`], [`FOLLOW_ASKED`], [`FOLLOW_TOLD`]).
    how: u8,
    /// The activity followed for, an index in `content::ACTIVITIES`.
    activity: u8,
    /// Back with a day of its need.
    fed: bool,
    /// Back with nothing.
    empty: bool,
    /// What it gathered, in per cent of a day of its need.
    kj_percent: u32,
}

/// The index of the activity `name` in `content::ACTIVITIES`.
fn activity_index(name: &str) -> u8 {
    crate::content::ACTIVITIES
        .iter()
        .position(|n| *n == name)
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(u8::MAX)
}

impl Group {
    /// The news of the group's end at nightfall (D56).
    fn ended_news(&self, leader: BodyId, now: u64, together: u64) -> News {
        let count = |set: &BTreeSet<BodyId>| u32::try_from(set.len()).unwrap_or(u32::MAX);
        let first = self.arrived.get(&leader).copied();
        let last = self.arrived.values().copied().max();
        News::GroupEnded {
            leader,
            place: self.called,
            last_place: self.place,
            members: u32::try_from(self.members.len()).unwrap_or(u32::MAX),
            followed: count(&self.followed),
            full: count(&self.full),
            left: count(&self.left),
            left_home_full: count(&self.home_full),
            end: self.ended.unwrap_or(if self.home {
                GroupEnd::Home
            } else {
                GroupEnd::Night
            }),
            stretch_ticks: match (first, last) {
                (Some(first), Some(last)) => last.saturating_sub(first),
                _ => 0,
            },
            together: first.map_or(0, |first| {
                count_u32(
                    self.arrived
                        .iter()
                        .filter(|&(m, &at)| *m != leader && at.abs_diff(first) <= together),
                )
            }),
            waited_ticks: self.waited,
            at: now,
        }
    }
}

/// How many, as a `u32`.
fn count_u32<T>(items: impl Iterator<Item = T>) -> u32 {
    u32::try_from(items.count()).unwrap_or(u32::MAX)
}

/// The standing of `who` among a mind's reputed ([`Mind::reputed`]):
/// its best credit in `who` today, 0 for one it holds nothing of (no
/// telepathy, amended 29 November 2026: never the teller's will).
fn standing_in(reputed: &[(u8, BodyId, u8)], who: BodyId) -> u8 {
    reputed
        .iter()
        .filter(|r| r.1 == who)
        .map(|r| r.2)
        .max()
        .unwrap_or(0)
}

/// Whether something it knows is ripe now (amended 29 November 2026; 1
/// December 2026): a kind it believes in season, by what it saw or was
/// told ([`Seasons`]); knowing none, nothing tells it to wait.
fn ripe_known(mind: &Mind) -> bool {
    mind.seasons.any_or_none()
}

/// Whether its group's caller has not reached the group's place yet
/// (D56): until then a member goes on, full or not.
///
/// No telepathy (amended 29 November 2026): a member is on the way until
/// it stands at the place itself; what its caller does out of its sight
/// it does not know ([`group_turn`] reads what it sees).
fn on_the_way(world: &World, groups: &BTreeMap<BodyId, Group>, id: BodyId, mind: &Mind) -> bool {
    plan_today(world, mind)
        .filter(|p| matches!(p.act, Act::Called | Act::Joined) && !p.moving)
        .and_then(|p| p.leader)
        .and_then(|l| groups.get(&l))
        .is_some_and(|g| {
            !g.arrived.contains_key(&id) && (g.members[0] != id || (g.ended.is_none() && !g.home))
        })
}

/// Ticks in `minutes` game minutes: a game minute is a 1,440th of the
/// game day, as the bodies feel it, not a minute of the calendar's
/// seconds (24 November 2026: the look behind read its 30 minutes as
/// calendar minutes, a quarter of a 2-hour day, 12 times too long).
fn game_minutes(world: &World, minutes: u32) -> u64 {
    u64::from(minutes) * world.calendar().ticks_per_day() / 1_440
}

/// The caller on its way looks behind (D56, decided by the project lead
/// on 23 November 2026): while it sees a member not yet there walking
/// behind it, farther than `behind_tiles`, it stops and waits,
/// `behind_wait_minutes` at most in a day; walking with none left behind, it goes on and looks
/// again in [`GROUP_WAIT_SECONDS`]. `None`: it waits, or walks on.
fn look_behind(
    world: &World,
    rules: &Content,
    g: &mut Group,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    d: Decision,
    now: u64,
) -> Option<Decision> {
    let dec = &rules.needs.decisions;
    let on_way = !g.arrived.contains_key(&id) && (body.is_walking() || g.held);
    if dec.behind_tiles == 0 || !on_way {
        g.started = true;
        if dec.behind_tiles > 0 && !g.arrived.contains_key(&id) {
            // Setting off, it will look behind in a moment.
            look_again(world, dec, mind, now);
        }
        return Some(d);
    }
    let most = game_minutes(world, dec.behind_wait_minutes);
    let behind = behind_of(world, rules, g, body);
    if !behind.is_empty() && g.waited < most {
        // A fact of its review (PR 1 ter): whom it waited for.
        g.waited_for.extend(behind);
        if g.held {
            g.waited += group_wait(world);
        }
        g.held = true;
        mind.doing = Doing::Nothing;
        mind.wake_at = Some(now + group_wait(world));
        // Walking, it stops where it stands.
        return body.is_walking().then_some(Decision {
            intention: Intention::MoveTo {
                body: id,
                target: body.pos(),
            },
            why: d.why,
        });
    }
    look_again(world, dec, mind, now);
    if g.held {
        g.held = false;
        return Some(d);
    }
    None
}

/// The members of `g` its caller `body` sees walking behind it, not yet
/// there, farther than `behind_tiles` (D56): those it waits for. One it
/// does not see, or that stands still, it cannot wait for. No telepathy
/// (amended 30 November 2026): one that left the group out of its sight
/// is not known to have left; seen walking behind, it is waited for.
fn behind_of(world: &World, rules: &Content, g: &Group, body: &Body) -> Vec<BodyId> {
    let reach = i32::try_from(rules.needs.decisions.behind_tiles).unwrap_or(i32::MAX);
    let sight = sight_at(world, rules, body.pos());
    g.members
        .iter()
        .skip(1)
        .filter(|m| {
            !g.arrived.contains_key(m)
                && world.body(**m).is_some_and(|b| {
                    b.is_walking()
                        && within(b.pos(), body.pos(), sight)
                        && !within(b.pos(), body.pos(), reach)
                })
        })
        .copied()
        .collect()
}

/// Whether a member of `g` its caller `body` waits for at dawn still
/// sleeps, stands out of its reach, or is seen busy (D56, amended 30
/// November 2026): eating, drinking, laying down or taking up, its hands
/// at work, as it sees one asleep. No telepathy: what it knows of one is
/// what it sees.
fn members_away(world: &World, rules: &Content, g: &Group, body: &Body) -> bool {
    let sight = sight_at(world, rules, body.pos());
    g.members.iter().skip(1).any(|m| {
        world.body(*m).is_some_and(|b| {
            b.condition().asleep
                || !within(b.pos(), body.pos(), crate::FOLLOW_TILES)
                || (within(b.pos(), body.pos(), sight) && seen_busy(g, b))
        })
    })
}

/// Whether `b`, a member of `g` in sight, is seen busy (amended 30
/// November 2026): at an act of its mouth or hands at its last thought,
/// gathering, or its hands at a making. Evident states.
fn seen_busy(g: &Group, b: &Body) -> bool {
    g.busy.contains(&b.id()) || b.work().is_some() || b.making().is_some()
}

/// Whether `intention` is an act a body does where it stands, its mouth
/// or its hands busy (amended 30 November 2026): not a walk, a sleep or
/// a wake.
fn at_an_act(intention: &Intention) -> bool {
    !matches!(
        intention,
        Intention::MoveTo { .. }
            | Intention::Follow { .. }
            | Intention::Teleport { .. }
            | Intention::Sleep { .. }
            | Intention::Wake { .. }
    )
}

/// A member of a group just thought (amended 30 November 2026): seen busy
/// while what it decided is an act where it stands, free otherwise
/// ([`members_away`]).
fn note_busy(
    world: &World,
    groups: &mut BTreeMap<BodyId, Group>,
    id: BodyId,
    mind: &Mind,
    decision: Option<&Decision>,
) {
    let Some(g) = plan_today(world, mind)
        .and_then(|p| p.leader)
        .filter(|&l| l != id)
        .and_then(|l| groups.get_mut(&l))
    else {
        return;
    };
    if decision.is_some_and(|d| at_an_act(&d.intention)) {
        g.busy.insert(id);
    } else {
        g.busy.remove(&id);
    }
}

/// The caller on its way looks behind again in [`GROUP_WAIT_SECONDS`]:
/// a thought then, or, with `behind_glance`, a glance (step 3 of the
/// audit of wakes).
fn look_again(world: &World, dec: &crate::content::Decisions, mind: &mut Mind, now: u64) {
    let at = now + group_wait(world);
    if dec.behind_glance {
        mind.glance = Some(Glance::Behind(at));
    } else {
        mind.wake_at = Some(at);
    }
}

/// What a mind watches without a thought (step 3 of the audit of wakes):
/// due when what it waits for comes, or what it watched is gone.
fn glance(
    world: &World,
    rules: &Content,
    groups: &BTreeMap<BodyId, Group>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    now: u64,
) {
    let Some(watch) = mind.glance else {
        return;
    };
    let wake = match watch {
        Glance::Behind(at) if now < at => return,
        Glance::Behind(_) => {
            let on_way = groups.get(&id).filter(|g| {
                g.members[0] == id && !g.arrived.contains_key(&id) && g.ended.is_none() && !g.home
            });
            match on_way {
                Some(g) if body.is_walking() => {
                    let most = game_minutes(world, rules.needs.decisions.behind_wait_minutes);
                    if g.waited >= most || behind_of(world, rules, g, body).is_empty() {
                        mind.glance = Some(Glance::Behind(now + group_wait(world)));
                        return;
                    }
                    true
                }
                _ => true,
            }
        }
        Glance::Members => groups
            .get(&id)
            .is_none_or(|g| g.started || !members_away(world, rules, g, body)),
        Glance::Caller(leader) => {
            let lead = world.body(leader);
            groups.get(&leader).is_none_or(|g| {
                g.home
                    || g.arrived.contains_key(&leader)
                    || lead.is_none_or(|l| {
                        l.is_walking() || !within(l.pos(), body.pos(), crate::FOLLOW_TILES)
                    })
            })
        }
        Glance::Own => objective::own_sets_off(world, rules, body),
        Glance::Lead(own) => objective::lead_calls(world, rules, body, own),
    };
    if wake {
        mind.glance = None;
        mind.due = true;
    }
}

/// What a member of a group does once it is there (D56).
enum Turn {
    /// Its plan goes on.
    Go,
    /// It goes home, gathering no more today.
    Home,
    /// It does this.
    Decide(Option<Decision>),
}

/// A member of a group at its turn (D56): one carrying what it wanted is
/// full; the caller calls the group home when it is full itself or when
/// `home_when_full_percent` of those still with it are; then the members
/// walk home behind it when within reach. One full before that waits by
/// the caller while it sees it, or goes home alone.
fn group_turn(
    world: &World,
    rules: &Content,
    groups: &mut BTreeMap<BodyId, Group>,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    full: bool,
    now: u64,
) -> Turn {
    let Some(plan) = plan_today(world, mind) else {
        return Turn::Go;
    };
    if !matches!(plan.act, Act::Called | Act::Joined) || plan.moving {
        return Turn::Go;
    }
    let Some(g) = plan.leader.and_then(|l| groups.get_mut(&l)) else {
        return Turn::Go;
    };
    let leader = g.members[0];
    let lead = world
        .body(leader)
        .filter(|b| b.condition().vitality.points() > 0);
    // No telepathy (amended 29 November 2026): a member knows of its
    // group what it sees of its caller. Out of its sight, the caller's
    // call home, its end or its death are not known: the member goes on
    // as it last saw. The night is seen by all.
    let sight = sight_at(world, rules, here);
    let in_sight = |at: Pos| within(at, here, sight);
    let seen = id == leader || lead.is_some_and(|b| in_sight(b.pos()));
    // Its caller's corpse seen lying ends the group for it (amended 30
    // November 2026: before, a member went on as if it lived).
    let corpse_seen = id != leader
        && g.corpse.and_then(|c| world.item(c)).is_some_and(
            |item| matches!(item.place(), crate::Place::Ground { pos } if in_sight(pos)),
        );
    if full {
        g.full.insert(id);
    }
    // On the way the group goes on: one full before it is there itself
    // has still promised its place, or followed its caller to it.
    let (home, ended) = if seen {
        (g.home, g.ended)
    } else if corpse_seen {
        (false, Some(GroupEnd::Night))
    } else {
        (false, None)
    };
    if !g.arrived.contains_key(&id) && ended.is_none() && !home {
        return Turn::Go;
    }
    if id == leader && !g.home && g.ended.is_none() {
        // The caller counts the members it sees, and the full among them
        // (one laden standing by, an evident state), never one out of
        // its sight.
        let around: Vec<BodyId> = g
            .members
            .iter()
            .skip(1)
            .copied()
            .filter(|m| {
                world
                    .body(*m)
                    .is_some_and(|b| b.condition().vitality.points() > 0 && in_sight(b.pos()))
            })
            .collect();
        let with = around.len() + 1;
        let laden = around.iter().filter(|m| g.full.contains(m)).count();
        let percent = usize::try_from(rules.needs.decisions.home_when_full_percent).unwrap_or(100);
        if full || laden * 100 >= with * percent {
            g.home = true;
        }
    }
    let (home, ended) = if seen {
        (g.home, g.ended)
    } else {
        (home, ended)
    };
    if home || ended.is_some() {
        plan_done(mind);
        if id != leader
            && let Some(lead) = lead
            && lead.is_walking()
            && within(lead.pos(), here, crate::FOLLOW_TILES)
        {
            g.followed.insert(id);
            mind.doing = Doing::Home;
            note_set_off(world, rules, (id, here, mind.ways.home), mind);
            if mind.stop.is_none() {
                let reason = if full { STOP_FULL } else { STOP_GROUP };
                mind.stop = Some((reason, carried_kj(world, rules, id)));
            }
            return Turn::Decide(Some(Decision {
                intention: Intention::Follow {
                    body: id,
                    leader,
                    target: mind.ways.home,
                },
                why: Why::Home,
            }));
        }
        return Turn::Home;
    }
    if full && id != leader {
        let sight = plant_sight_at(world, rules, here);
        if lead.is_some_and(|b| within(b.pos(), here, sight)) {
            mind.doing = Doing::Nothing;
            mind.wake_at = Some(now + hour(world) / 6);
            return Turn::Decide(None);
        }
        g.left.insert(id);
        g.home_full.insert(id);
        plan_done(mind);
        return Turn::Home;
    }
    Turn::Go
}

/// One who said it goes looking (D56) walks out its way from the camp,
/// leg after leg, each a sight farther than the last, looking from each
/// leg's end; its legs walked, it gathers as any day. [`Turn::Go`]: no
/// such plan, or its legs walked; [`Turn::Decide`]: what it does.
fn look_out(world: &World, rules: &Content, id: BodyId, here: Pos, mind: &mut Mind) -> Turn {
    let Some(plan) = plan_today(world, mind).filter(|p| p.act == Act::Looked) else {
        return Turn::Go;
    };
    if mind.doing == Doing::Exploring(Why::Gather) && !mind.stopped {
        return Turn::Decide(None);
    }
    if plan.legs >= rules.needs.decisions.look_legs {
        plan_done(mind);
        return Turn::Go;
    }
    let map = world.map();
    let reach = sight_at(world, rules, here);
    let legs = i32::try_from(plan.legs).unwrap_or(i32::MAX);
    let out = reach.saturating_mul(legs.saturating_add(2));
    let (dx, dy) = DIRECTIONS[usize::from(plan.octant) % 8];
    let camp = mind.ways.home;
    let (w, h) = (
        i32::try_from(map.width()).expect("fits") - 1,
        i32::try_from(map.height()).expect("fits") - 1,
    );
    let target = Pos::new(
        camp.x.saturating_add(dx.saturating_mul(out)).clamp(0, w),
        camp.y.saturating_add(dy.saturating_mul(out)).clamp(0, h),
    );
    if let Some(p) = mind.plan.as_mut() {
        p.legs += 1;
    }
    if target == here {
        plan_done(mind);
        return Turn::Go;
    }
    mind.doing = Doing::Exploring(Why::Gather);
    Turn::Decide(Some(Decision {
        intention: Intention::MoveTo { body: id, target },
        why: Why::Explore,
    }))
}

/// The place it knows bearing food now worth most, open
/// ([`place_open`]), but for `not` if given: what an hour of the fullest
/// plant seen there gave, less the farther (`Ways::worth_half_minutes`),
/// the more plants holding food breaking ties; with its worth. Nothing
/// of the world is read: a memory, and the seasons it saw or was told.
fn place_to_gather(
    world: &World,
    here: Pos,
    mind: &Mind,
    now: u64,
    side: i32,
    not: Option<PlaceKey>,
) -> Option<(PlaceKey, u64)> {
    let today = today(world);
    mind.places
        .iter()
        .filter(|(key, place)| {
            not != Some(**key)
                && !place.is_barred()
                && mind.out_of_reach.get(key) != Some(&today)
                && place.not_before.is_none_or(|tick| now >= tick)
        })
        .filter_map(|(key, place)| {
            let seen = place.bearing(&mind.seasons)?;
            let worth = worth(
                seen.best_kj,
                far(place_centre(*key, side), here),
                mind.walk_worth(),
            );
            Some((*key, worth, seen.holding))
        })
        .max_by_key(|&(key, worth, holding)| (worth, holding, std::cmp::Reverse(key)))
        .map(|(key, worth, _)| (key, worth))
}

/// A habit's byte (D56): the day it found a place new to it.
const HABIT_FOUND: u8 = 0x10;
/// A habit's byte (D56): the day it found a place it went to bare.
const HABIT_BARE: u8 = 0x20;
/// A habit's byte (D56): the day it gathered a day of its need or more.
const HABIT_FED: u8 = 0x40;

/// The best places `id` knows bearing food now, weighed from the camp at
/// its own pace (D56): what an hour of the fullest plant seen there gave,
/// less the farther, a far place the farther for one who walks slowly; at
/// most the content's `decisions.choices`, the best first. With each, the
/// room it has (what holds there by its memory, divided by
/// `plants_per_gatherer`, between 1 and `group_max`) and whether the body
/// saw it itself (a witness may call; a hearer goes alone).
fn choices(
    rules: &Content,
    world: &World,
    mind: &Mind,
    id: BodyId,
    camp: Pos,
) -> Vec<(PlaceKey, u32, bool)> {
    let dec = &rules.needs.decisions;
    let side = place_side(rules);
    let today = today(world);
    let now = world.tick().0;
    let mut ranked: Vec<(u64, u32, PlaceKey, u32, bool)> = mind
        .places
        .iter()
        .filter(|(key, place)| {
            mind.out_of_reach.get(key) != Some(&today)
                && !place.is_barred()
                && place.not_before.is_none_or(|tick| now >= tick)
        })
        .filter_map(|(key, place)| {
            let seen = place.bearing(&mind.seasons)?;
            let worth = worth(
                seen.best_kj,
                far(place_centre(*key, side), camp),
                mind.walk_worth(),
            );
            let room = (place.bearing_count(&mind.seasons) / dec.plants_per_gatherer.max(1))
                .clamp(1, dec.group_max.max(1));
            let own = place.access.is_none_or(|a| a.is_own(id));
            Some((worth, u32::from(seen.holding), *key, room, own))
        })
        .collect();
    ranked.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
    ranked
        .into_iter()
        .take(usize::try_from(dec.choices).unwrap_or(usize::MAX))
        .map(|(_, _, key, room, own)| (key, room, own))
        .collect()
}

/// The way, one of eight from the camp, where `mind` knows the fewest
/// places (D56): where one who goes looking goes; between ways as little
/// known, the first from a turn drawn from the seed, the body and the day.
fn least_known(mind: &Mind, rules: &Content, camp: Pos, seed: u64, id: BodyId, day: u64) -> u8 {
    let side = place_side(rules);
    let mut counts = [0_u32; 8];
    for &key in mind.places.keys() {
        let at = place_centre(key, side);
        let (dx, dy) = (at.x - camp.x, at.y - camp.y);
        if dx != 0 || dy != 0 {
            counts[octant(dx, dy)] += 1;
        }
    }
    let start =
        usize::try_from(scatter::roll(seed, purpose::FIRE_LOOK, &[u64::from(id.0), day, 1]) % 8)
            .expect("under eight");
    let least = counts.iter().copied().min().unwrap_or(0);
    let way = (0..8)
        .map(|i| (start + i) % 8)
        .find(|&i| counts[i] == least)
        .unwrap_or(start);
    u8::try_from(way).expect("under eight")
}

/// What a body standing at a place reads there ([`read_place`]).
struct PlaceRead {
    /// The plants it may pick, of the place, each with its crop and the
    /// grams left on it.
    picks: Vec<(Aim, Bears, u32)>,
    /// With patches, the plants bearing now around the place, as far as
    /// a patch of it reaches ([`patch_grams`]).
    patched: Vec<Patched>,
    /// The kinds bearing now seen there, with their crop, how many of
    /// their plants hold food and what the fullest gives an hour.
    bearing: Vec<(u16, Bears, u16, u64)>,
    /// A plant of the place is left alone for now.
    left_alone: bool,
    /// A mate of its group stands at a plant of the place.
    mate_at: bool,
}

/// Standing at the place `key` (`side` tiles wide) at the tick `now`, the
/// plants of its chunk it sees: of the place, those bearing now and not
/// spent there, not left alone, no mate at them (D56); around it, with
/// patches, those a patch of the place reaches. `None` if it does not
/// remember the place.
fn read_place(
    world: &World,
    rules: &Content,
    (food, bearers): (&Food, &mut Placed),
    mind: &Mind,
    taken: &[(ChunkPos, Source)],
    (key, now): (PlaceKey, u64),
) -> Option<PlaceRead> {
    let (side, reach) = (place_side(rules), patch_reach(rules));
    let chunk = place_centre(key, side).chunk();
    let corner = (key.0 * side, key.1 * side);
    let within = |t: Pos| near_place(t, corner, side, 0);
    let place = mind.places.get(&key)?;
    let mut read = PlaceRead {
        picks: Vec::new(),
        patched: Vec::new(),
        bearing: Vec::new(),
        left_alone: false,
        mate_at: false,
    };
    let held = bearers.held(world, food, chunk);
    let changes = world.changes_in(chunk);
    for (bearer, kind) in held.food() {
        let tile = bearer.at.tile();
        let Some(bears) = food.now(kind) else {
            continue;
        };
        let k = (chunk, bearer.source);
        let inside = within(tile);
        if inside && place.is_spent(kind, bears.year) {
            continue;
        }
        if mind.left_alone.get(&k).is_some_and(|&tick| now < tick) {
            read.left_alone |= inside;
            continue;
        }
        if taken.contains(&k) {
            // A mate of its group is at that one (D56): it sees it there,
            // and leaves it to the mate for now, as a plant it was refused
            // (amended 30 November 2026: before, a place whose every bush
            // had a mate at it read as nothing in season and was spent for
            // the crop's year).
            read.mate_at |= inside;
            continue;
        }
        if !inside && (reach == 0 || !near_place(tile, corner, side, reach)) {
            continue;
        }
        if inside && !read.bearing.iter().any(|b| b.0 == kind) {
            read.bearing.push((kind, bears, 0, 0));
        }
        let Some((_, left_g)) =
            world.ripe_of_crop_in(changes, bearer.source, bearer.at, bears.crop)
        else {
            continue;
        };
        if !inside {
            read.patched.push(Patched {
                tile,
                kind,
                left_g,
                alone: true,
            });
        } else if left_g > 0 {
            let aim = Aim {
                key: k,
                at: bearer.at,
                kind,
            };
            read.picks.push((aim, bears, left_g));
        }
    }
    Some(read)
}

/// How a plant ranks at its place ([`pick_in_place`]): its worth, the
/// nearer first, the key breaking ties.
type PickRank = (
    u64,
    std::cmp::Reverse<i64>,
    std::cmp::Reverse<(ChunkPos, Source)>,
);

/// Standing at the place `key`, the tree or plant there worth most now,
/// with that worth: of a kind bearing now and not spent there, not left
/// alone, by what an hour of it gives of what is left on it, less the
/// farther, and none holding less than [`GATHER_MIN_MINUTES`] of work. A
/// small plant not worth a step alone is weighed by its **patch**, the
/// plants of its kind around it ([`patch_grams`], D53 amended 25 November
/// 2026): the patch's grams pass the floor and give its hour, and the
/// body walks to the nearest plant of the best patch; that one picked
/// bare, the next choice here takes the next, so it picks the patch
/// plant after plant. The look refreshes what the place is remembered to hold
/// ([`Place::saw`]). Nothing worth a step: the place is left alone an
/// hour if a plant of it was, or had a mate of its group at it (amended
/// 30 November 2026), or its crop still ripens (D48: more
/// comes); else found bare for the year, by kind.
#[allow(
    clippy::too_many_arguments,
    reason = "one reading of one place, standing there"
)]
fn pick_in_place<'a>(
    world: &World,
    rules: &'a Content,
    food: &Food,
    bearers: &mut Placed,
    mind: &mut Mind,
    taken: &[(ChunkPos, Source)],
    key: PlaceKey,
    here: Pos,
    now: u64,
) -> Option<(Target<'a>, u64)> {
    let side = place_side(rules);
    let chunk = place_centre(key, side).chunk();
    let (x0, y0) = (key.0 * side, key.1 * side);
    let half = mind.walk_worth();
    let reach = patch_reach(rules);
    let PlaceRead {
        picks,
        mut patched,
        mut bearing,
        left_alone,
        mate_at,
    } = read_place(world, rules, (food, bearers), mind, taken, (key, now))?;
    let alone: Vec<Option<u64>> = picks
        .iter()
        .map(|&(_, bears, left_g)| {
            kj_of_an_hour(bears.kj, rules.crops[bears.crop].per_hour_g, left_g)
        })
        .collect();
    let by_patch = reach > 0 && alone.iter().any(Option::is_none);
    if by_patch {
        // Only when a plant here is not worth a step alone.
        patch_beside(
            world,
            rules,
            (food, bearers),
            taken,
            (chunk, (x0, y0)),
            &mut patched,
        );
    }
    let grams = if by_patch {
        patch_grams_of(&picks, &alone, patched, reach)
    } else {
        vec![0; picks.len()]
    };
    let mut best: Option<(PickRank, Target<'a>)> = None;
    for ((&(aim, bears, _), kj), grams) in picks.iter().zip(alone).zip(grams) {
        let Some(kj) = kj_with_patch(rules, bears, kj, grams) else {
            continue;
        };
        let i = bearing
            .iter()
            .position(|b| b.0 == aim.kind)
            .expect("a kind bearing there");
        bearing[i].2 = bearing[i].2.saturating_add(1);
        bearing[i].3 = bearing[i].3.max(kj);
        let d = far(aim.at.tile(), here);
        let rank = (
            worth(kj, d, half),
            std::cmp::Reverse(d),
            std::cmp::Reverse(aim.key),
        );
        if best.as_ref().is_none_or(|(b, _)| rank > *b) {
            best = Some((
                rank,
                Target {
                    aim,
                    gives: rules.crops[bears.crop].gives.as_str(),
                },
            ));
        }
    }
    let place = mind.places.get_mut(&key)?;
    for &(kind, _, holding, best_kj) in &bearing {
        place.saw(kind, 0, holding, best_kj);
    }
    place.looked_day = Some(u32::try_from(today(world)).unwrap_or(u32::MAX));
    if let Some((rank, target)) = best {
        return Some((target, rank.0));
    }
    // Nothing worth a step here.
    let later = now + RETRY_HOURS * hour(world);
    if mate_at {
        // Its mates are at what bears here: nothing is spent, nothing
        // found bare; it comes back later (amended 30 November 2026).
        place.not_before = Some(later);
        return None;
    }
    if left_alone {
        place.not_before = Some(later);
    }
    if bearing.is_empty() && !left_alone {
        // Nothing of what it remembered bearing stands there now in
        // season: left for the year, whatever it knew of the place.
        let known: Vec<u16> = place.kinds.iter().map(|k| k.kind).collect();
        for kind in known {
            if let Some(bears) = food.now(kind) {
                place.spend(kind, bears.year);
            }
        }
    }
    for (kind, bears, _, _) in bearing {
        if crops::ripening(&rules.crops[bears.crop], world.calendar(), world.tick()) {
            place.not_before = Some(later);
        } else {
            place.spend(kind, bears.year);
        }
    }
    if place.not_before != Some(later) {
        // Found bare (D56 counts it).
        mind.bare_today += 1;
    }
    None
}

/// The plants bearing now of the chunks beside `chunk`, the chunk of the
/// place whose corner is `corner`, as far as a patch of it reaches
/// (`thought.patch_tiles`), into `patched`: read only if already placed
/// or the turn allows it, those a mate is at left out.
fn patch_beside(
    world: &World,
    rules: &Content,
    (food, bearers): (&Food, &mut Placed),
    taken: &[(ChunkPos, Source)],
    (chunk, corner): (ChunkPos, (i32, i32)),
    patched: &mut Vec<Patched>,
) {
    let (side, reach) = (place_side(rules), patch_reach(rules));
    let (x0, y0) = corner;
    let (lo, hi) = (
        Pos::new(x0 - reach, y0 - reach).chunk(),
        Pos::new(x0 + side - 1 + reach, y0 + side - 1 + reach).chunk(),
    );
    for cy in lo.y..=hi.y {
        for cx in lo.x..=hi.x {
            let beside = ChunkPos::new(cx, cy);
            if beside == chunk {
                continue;
            }
            let Some(held) = bearers.get(world, food, beside) else {
                continue;
            };
            let changes = world.changes_in(beside);
            for (bearer, kind) in held.food() {
                let tile = bearer.at.tile();
                if !near_place(tile, corner, side, reach)
                    || taken.contains(&(beside, bearer.source))
                {
                    continue;
                }
                if let Some(bears) = food.now(kind)
                    && let Some((_, left_g)) =
                        world.ripe_of_crop_in(changes, bearer.source, bearer.at, bears.crop)
                {
                    patched.push(Patched {
                        tile,
                        kind,
                        left_g,
                        alone: true,
                    });
                }
            }
        }
    }
}

/// The grams of the patch of each of `picks` (a plant of the place, its
/// crop, the grams left on it) among `patched`, the plants around
/// ([`patch_grams`]); 0 for those worth a step `alone`.
fn patch_grams_of(
    picks: &[(Aim, Bears, u32)],
    alone: &[Option<u64>],
    mut patched: Vec<Patched>,
    reach: i32,
) -> Vec<u32> {
    let first = patched.len();
    patched.extend(
        picks
            .iter()
            .zip(alone)
            .map(|(&(aim, _, left_g), kj)| Patched {
                tile: aim.at.tile(),
                kind: aim.kind,
                left_g,
                alone: kj.is_some(),
            }),
    );
    patch_grams(&patched, reach).split_off(first)
}

/// Is `tile` within `reach` tiles of the place whose corner is `corner`,
/// `side` tiles wide: as far as a patch of it reaches.
fn near_place(tile: Pos, (x0, y0): (i32, i32), side: i32, reach: i32) -> bool {
    (x0 - reach..x0 + side + reach).contains(&tile.x)
        && (y0 - reach..y0 + side + reach).contains(&tile.y)
}

/// The tile to stand on at the place `key`: the walkable one nearest its
/// middle, `None` when none is (water, rock).
fn place_stand(world: &World, rules: &Content, key: PlaceKey, side: i32) -> Option<Pos> {
    let centre = place_centre(key, side);
    let (x0, y0) = (key.0 * side, key.1 * side);
    (y0..y0 + side)
        .flat_map(|y| (x0..x0 + side).map(move |x| Pos::new(x, y)))
        .filter(|&p| walkable(world.map(), rules, p))
        .min_by_key(|&p| (far(p, centre), p.y, p.x))
}

/// The place `key` could not be walked to: left alone for the day.
fn leave_for_today(world: &World, mind: &mut Mind, key: PlaceKey) {
    let today = today(world);
    mind.out_of_reach.retain(|_, day| *day == today);
    mind.out_of_reach.insert(key, today);
}

/// Goes for `goal`: to the place, or to the plant ([`go_gather`]).
fn go_for(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    goal: Goal<'_>,
    (why, news): (Why, &mut Vec<News>),
) -> Option<Decision> {
    match goal {
        Goal::Plant(target) => go_gather(world, rules, id, mind, target, why),
        Goal::Place(key, stand) => {
            mind.doing = Doing::ToPlace(key);
            let target = via_target(world, rules, (id, here, key, stand), mind, news);
            Some(Decision {
                intention: Intention::MoveTo { body: id, target },
                why,
            })
        }
    }
}

/// Where a body going to the place `key`, its tile to stand on `stand`,
/// walks now (D53, amended 26 November 2026): holding a passage to it and
/// not seeing `stand` on a clear line from `here`, it walks through the
/// passage, an elbow after the other, from the last it sees on a clear
/// line, then to `stand`; each leg is an ordinary walk, with the same
/// sight. To see is within its sight (amended 30 November 2026); at its
/// camp, seeing none, it takes the first elbow, found from there. Seeing
/// no elbow away from its camp (they were found from the camp), with no passage,
/// or with the passages off, straight to `stand`, as before; the passage
/// stays known.
fn via_target(
    world: &World,
    rules: &Content,
    (id, here, key, stand): (BodyId, Pos, PlaceKey, Pos),
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Pos {
    let passages = &rules.needs.passages;
    if !passages.on() {
        return stand;
    }
    let held = |mind: &Mind| -> Option<Vec<Pos>> {
        mind.places
            .get(&key)
            .and_then(|p| p.passage.as_ref())
            .filter(|p| passage_fresh(p, keep_days(world, passages), today_u32(world)))
            .map(|p| p.via.clone())
    };
    let next = match mind.via {
        Some((k, next)) if k == key => next,
        _ => {
            let map = world.map();
            // The elbows were found from the camp: a body uses them only
            // from where it sees one on a clear line, the last it sees;
            // seeing none, it walks straight as without them, the passage
            // still known (the project lead, 26 November 2026, on the
            // audit of the passages: the walk "à l'aveugle" removed).
            // Seen on a clear line: within its sight (amended 30 November
            // 2026: before, the line was tested on tiles it never saw).
            // At its camp, where the elbows were found from, it takes the
            // first when it sees none, as it was told.
            let sight = sight_at(world, rules, here);
            let sees = |to: Pos| within(here, to, sight) && clear_line(map, here, to);
            let at_camp = within(here, mind.ways.home, HOME_TILES);
            let from = held(mind).filter(|_| !sees(stand)).and_then(|via| {
                via.iter()
                    .rposition(|&e| sees(e))
                    .or((at_camp && !via.is_empty()).then_some(0))
            });
            let next = match from {
                Some(from) => {
                    let begun = Some((key, today_u32(world)));
                    if mind.via_begun != begun {
                        mind.via_begun = begun;
                        news.push(News::Passage {
                            body: id,
                            place: key,
                            step: PassageStep::Begun,
                            at: world.tick().0,
                        });
                    }
                    u8::try_from(from).unwrap_or(0)
                }
                None => VIA_STRAIGHT,
            };
            mind.via = Some((key, next));
            next
        }
    };
    if next == VIA_STRAIGHT {
        return stand;
    }
    held(mind)
        .and_then(|via| via.get(usize::from(next)).copied())
        .unwrap_or(stand)
}

/// Walks to the tree or plant `target`, or gathers from it when within
/// reach.
fn go_gather(
    world: &World,
    rules: &Content,
    id: BodyId,
    mind: &mut Mind,
    Target { aim, gives }: Target<'_>,
    why: Why,
) -> Option<Decision> {
    let body = world.body(id)?;
    let (dx, dy) = (
        i64::from(body.at().x - aim.at.x),
        i64::from(body.at().y - aim.at.y),
    );
    if dx * dx + dy * dy <= GATHER_REACH_MM * GATHER_REACH_MM {
        mind.doing = Doing::Gathering(aim);
        return Some(Decision {
            intention: Intention::Gather {
                body: id,
                chunk: aim.key.0,
                source: aim.key.1,
                gives: gives.to_owned(),
            },
            why,
        });
    }
    // A tree's trunk takes its tile: it stands beside it.
    let tile = aim.at.tile();
    let here = body.pos();
    let target = match aim.key.1 {
        Source::Plant(_) => tile,
        Source::Tree(_) => AROUND
            .iter()
            .filter(|&&(dx, dy)| (dx, dy) != (0, 0))
            .map(|&(dx, dy)| Pos::new(tile.x + dx, tile.y + dy))
            .filter(|&p| walkable(world.map(), rules, p))
            .min_by_key(|&p| (far(p, here), p.y, p.x))
            .unwrap_or(tile),
    };
    mind.doing = Doing::ToGather(aim);
    Some(Decision {
        intention: Intention::MoveTo { body: id, target },
        why,
    })
}

/// A walk to a plant ended. Out of reach of it, it stopped short: the
/// way there is not one it knows. Its whole place is left for the day,
/// or it would try every bush beyond the same river one after the other.
fn stopped_short(
    world: &World,
    rules: &Content,
    id: BodyId,
    mind: &mut Mind,
    aim: Aim,
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    let Some(body) = world.body(id) else {
        return;
    };
    let (dx, dy) = (
        i64::from(body.at().x - aim.at.x),
        i64::from(body.at().y - aim.at.y),
    );
    if dx * dx + dy * dy <= GATHER_REACH_MM * GATHER_REACH_MM {
        return;
    }
    mind.doing = Doing::Nothing;
    let side = place_side(rules);
    let place = place_of(aim.at.tile(), side);
    leave_for_today(world, mind, place);
    // Barred by water or rock short of a plant of a place it does not
    // stand on: the place is seen, not reached.
    if let Some(cause @ (Blockage::Water | Blockage::Rock)) = mind.blocked
        && !at_place(body.pos(), place, side)
    {
        bar(world, (id, place, cause), mind, (memory, news));
    }
}

/// `id` marks the place `key` it holds seen, not reached (D53, amended
/// 24 November 2026): its walk there was barred by water or rock.
/// Lasting until one stands there, unlike the day's
/// [`leave_for_today`]; told at its next fire like a denial.
fn bar(
    world: &World,
    (id, key, cause): (BodyId, PlaceKey, Blockage),
    mind: &mut Mind,
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    let day = today_u32(world);
    let Some(place) = mind.places.get_mut(&key) else {
        return;
    };
    if place.is_barred() {
        return;
    }
    place.barred = Some(Mark::Draft(day));
    mind.barred_new.push((key, day));
    // A passage that did not lead there is dropped (D53, amended 26
    // November 2026).
    if let Some(passage) = place.passage.take() {
        if let Some(access) = passage.access {
            memory.release(access.record);
        }
        mind.passages_new.retain(|k| *k != key);
        news.push(News::Passage {
            body: id,
            place: key,
            step: PassageStep::Failed {
                heard: passage.access.is_some_and(|a| !a.is_own(id)),
            },
            at: world.tick().0,
        });
    }
    news.push(News::Barred {
        body: id,
        place: key,
        cause: Some(cause),
        at: world.tick().0,
    });
}

/// `id` stands on the place under its feet: the day noted, and a mark of
/// seen, not reached, cleared (D53, amended 24 November 2026), its record
/// released.
fn stand_on(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    let key = place_of(here, place_side(rules));
    let Some(place) = mind.places.get_mut(&key) else {
        return;
    };
    let today = today_u32(world);
    let first = place.stood != Some(today);
    place.stood = Some(today);
    if let Some(mark) = place.barred.take() {
        if let Mark::Held(access) = mark {
            memory.release(access.record);
        }
        mind.barred_new.retain(|(k, _)| *k != key);
        news.push(News::Reached {
            body: id,
            place: key,
            at: world.tick().0,
        });
    }
    if first || mind.via.is_some_and(|(k, _)| k == key) {
        reached(world, rules, (id, here, key, first), mind, (memory, news));
    }
}

/// `id` stands at `here` on the place `key` of its notebook, the first
/// time today or at the end of a walk through a passage (D53, amended 26
/// November 2026). Through a passage, it arrived: the passage walked is
/// kept fresh. The `first` time today, a place that a straight walk from
/// its camp could not reach, water or rock in the way, is a place reached
/// beyond them; with the
/// passages on, holding none to it, it keeps one: the elbow of the way it
/// came ([`elbows`]), told at its next fire.
fn reached(
    world: &World,
    rules: &Content,
    (id, here, key, first): (BodyId, Pos, PlaceKey, bool),
    mind: &mut Mind,
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    let today = today_u32(world);
    let at = world.tick().0;
    let home = mind.ways.home;
    let passages = &rules.needs.passages;
    if let Some((_, next)) = mind.via.take_if(|(k, _)| *k == key)
        && next != VIA_STRAIGHT
    {
        let tiles = u64::try_from(far(home, here).isqrt()).unwrap_or(0);
        let milliminutes = mind.walk_milliminutes(tiles);
        if let Some(passage) = mind.places.get_mut(&key).and_then(|p| p.passage.as_mut()) {
            passage.day = today;
        }
        mind.via_begun = None;
        news.push(News::Passage {
            body: id,
            place: key,
            step: PassageStep::Arrived { milliminutes },
            at,
        });
    }
    let map = world.map();
    if !first
        || at_place(home, key, place_side(rules))
        || seen_clear(
            map,
            &eyes_of(world, rules, &mind.trail, [home, here]),
            (home, here),
        )
    {
        return;
    }
    news.push(News::Passage {
        body: id,
        place: key,
        step: PassageStep::Beyond,
        at,
    });
    if !passages.on() || mind.trail_home != home {
        return;
    }
    let Some(place) = mind.places.get_mut(&key) else {
        return;
    };
    if place
        .passage
        .as_ref()
        .is_some_and(|p| passage_fresh(p, keep_days(world, passages), today))
    {
        return;
    }
    let Some(via) = elbows(map, home, &mind.trail, here) else {
        return;
    };
    if let Some(old) = place.passage.take().and_then(|p| p.access) {
        memory.release(old.record);
    }
    place.passage = Some(Passage {
        via,
        day: today,
        access: None,
    });
    mind.passages_new.retain(|k| *k != key);
    mind.passages_new.push(key);
    news.push(News::Passage {
        body: id,
        place: key,
        step: PassageStep::Found,
        at,
    });
}

/// Its walk through a passage at a thought (D53, amended 26 November
/// 2026): going elsewhere than the place, the walk is over; its walk
/// ended at the elbow it walked to, it walks the next leg: `true`.
fn elbow_reached(mind: &mut Mind, here: Pos) -> bool {
    let Some((key, next)) = mind.via else {
        return false;
    };
    if mind.doing != Doing::ToPlace(key) {
        mind.via = None;
        return false;
    }
    let at = mind.stopped
        && next != VIA_STRAIGHT
        && mind
            .places
            .get(&key)
            .and_then(|p| p.passage.as_ref())
            .and_then(|p| p.via.get(usize::from(next)))
            .is_some_and(|&elbow| within(here, elbow, ELBOW_TILES));
    if at {
        mind.via = Some((key, next + 1));
    }
    at
}

/// A walk with no passage: straight to the place ([`Mind::via`]).
const VIA_STRAIGHT: u8 = u8::MAX;

/// A body within this many tiles of an elbow on each axis stands at it.
const ELBOW_TILES: i32 = 4;

/// The most points of its way looked back along for an elbow: a
/// thousand tiles of way (decided alone, 26 November 2026).
const ELBOW_SCAN: usize = 64;

/// Whether the passage is still held: found, heard or walked through
/// within `keep` days (0: the passages off).
fn passage_fresh(passage: &Passage, keep: u32, today: u32) -> bool {
    keep > 0 && today.saturating_sub(passage.day) <= keep
}

/// The days a passage is kept in `world`'s calendar: the content's
/// `passages.fade_seasons` (D09); 0 with the passages off.
fn keep_days(world: &World, passages: &crate::content::Passages) -> u32 {
    if passages.on() {
        passages.fade_days(world.calendar().days_per_cycle()).max(1)
    } else {
        0
    }
}

/// The elbows of a passage to `here` along `trail`, the way a body came
/// from `home`, the nearest home first (D53, amended 26 November 2026):
/// the first point of the last stretch of its way from which `here` lies
/// on a clear line (no water nor rock); when that elbow is not itself on
/// a clear line from `home`, the first point of the stretch before it
/// from which it does, if any. Two elbows at most, three legs; the first
/// leg is walked with the same sight as any walk. `None` when even the
/// way's last point does not see `here`.
fn elbows(map: &Map, home: Pos, trail: &[Pos], here: Pos) -> Option<Vec<Pos>> {
    let back = |end: usize, to: Pos| -> Option<usize> {
        let mut first = None;
        for i in (end.saturating_sub(ELBOW_SCAN)..end).rev() {
            if !clear_line(map, trail[i], to) {
                break;
            }
            first = Some(i);
        }
        first
    };
    let last = back(trail.len(), here)?;
    let elbow = trail[last];
    if clear_line(map, home, elbow) {
        return Some(vec![elbow]);
    }
    Some(match back(last, elbow) {
        Some(i) => vec![trail[i], elbow],
        None => vec![elbow],
    })
}

/// `way`, the way a body came from `home` (D53, amended 25 November
/// 2026): it stands at `to`. Near `home` it starts again; a point is kept
/// each [`TRAIL_STEP_TILES`] from the last; a loop is cut back to an
/// earlier point only when that point lies within a step along a clear
/// line, never across water or rock. `homeward`, it walks the way back:
/// it cuts it, never adds.
fn extend_way(map: &Map, way: &mut Vec<Pos>, (home, to): (Pos, Pos), homeward: bool) {
    let step = TRAIL_STEP_TILES * TRAIL_STEP_TILES;
    if far(to, home) < step {
        way.clear();
        return;
    }
    // Not a step from the last point yet: nothing new.
    if way.last().is_some_and(|&p| far(p, to) < step) {
        return;
    }
    if let Some(i) = way
        .iter()
        .position(|&p| far(p, to) < step && clear_line(map, p, to))
    {
        way.truncate(i + 1);
        return;
    }
    if homeward {
        return;
    }
    way.push(to);
    if way.len() > TRAIL_MAX {
        thin_way(map, way);
    }
}

/// A way grown past [`TRAIL_MAX`]: the points whose two neighbours see
/// each other along a clear line are let go, the oldest first, until a
/// quarter of the way is gone; if that is not enough, the oldest points
/// (the home end, from which it walks straight home).
fn thin_way(map: &Map, way: &mut Vec<Pos>) {
    let keep = TRAIL_MAX * 3 / 4;
    let mut i = 1;
    while way.len() > keep && i + 1 < way.len() {
        if clear_line(map, way[i - 1], way[i + 1]) {
            way.remove(i);
        }
        i += 1;
    }
    if way.len() > keep {
        let cut = way.len() - keep;
        way.drain(..cut);
    }
}

/// The most points of a way skipped between two kept ones when a way
/// walked is kept coarse ([`coarse_way`]): a waypoint at least every 128
/// tiles (decided alone, 30 November 2026).
const COARSE_SKIP: usize = 8;

/// A way walked between two homes kept coarse (D53, amended 30 November
/// 2026): from each point kept, the farthest point ahead it saw on a
/// clear line, no water nor rock that it saw from either end
/// ([`seen_clear`]), at most [`COARSE_SKIP`] points ahead; the points
/// between are let go. The waypoints left are its elbows round water and
/// rock, and one every few score tiles on open ground: some eight bytes a
/// waypoint, a few dozen for a thousand tiles of way.
fn coarse_way(map: &Map, rules: &Content, way: &mut Vec<Pos>) {
    if way.len() < 3 {
        return;
    }
    let mut kept = vec![way[0]];
    let mut i = 0;
    while i + 1 < way.len() {
        let mut j = i + 1;
        while j + 1 < way.len()
            && j + 1 - i <= COARSE_SKIP
            && seen_clear(
                map,
                &[way[i], way[j + 1]].map(|p| (p, day_sight_at(map, rules, p))),
                (way[i], way[j + 1]),
            )
        {
            j += 1;
        }
        kept.push(way[j]);
        i = j;
    }
    *way = kept;
}

/// Stopped short of its home `camp`, or at the point of its way it walked
/// back to (D53, amended 25 November 2026): the way home is the way it
/// came, point by point, the latest first; its way all walked back, home
/// from there. `None`: no way left it knows.
fn way_back(mind: &mut Mind, camp: Pos) -> Option<Pos> {
    let walked_back_to = mind.back_to.take();
    if let Some(p) = walked_back_to
        && mind.trail.last() == Some(&p)
    {
        mind.trail.pop();
    }
    if walked_back_to.is_some() && mind.trail.is_empty() {
        return Some(camp);
    }
    let p = *mind.trail.last()?;
    mind.back_to = Some(p);
    Some(p)
}

/// `id` sets off from `here` to its home `camp` by the way it walked
/// ([`News::WayRemembered`]).
fn way_remembered(world: &World, (id, here, camp): (BodyId, Pos, Pos), news: &mut Vec<News>) {
    news.push(News::WayRemembered {
        body: id,
        tiles: u32::try_from(far(here, camp).isqrt()).unwrap_or(u32::MAX),
        at: world.tick().0,
    });
}

/// `id`'s walk from `here` to its home `camp` stopped short with no way
/// left it knows ([`News::HomeWalkStopped`]).
fn home_walk_stopped(
    world: &World,
    (id, here, camp): (BodyId, Pos, Pos),
    mind: &Mind,
    news: &mut Vec<News>,
) {
    news.push(News::HomeWalkStopped {
        body: id,
        tiles: u32::try_from(far(here, camp).isqrt()).unwrap_or(u32::MAX),
        cause: mind.blocked,
        remembered: mind.home_ways.remembered,
        at: world.tick().0,
    });
}

/// Where a body walking home in the dark aims for `target` (a point of
/// its way, or its `camp`), from `here` (1 December 2026). In the light,
/// or seeing its goal: the goal. Seeing its camp (its people, its
/// shelter; there is no fire yet, the camp is seen no farther than the
/// ground): the camp. Otherwise it walks by its sense of its own motion,
/// which strays: by a tenth of the walk under an open sky, by the whole
/// walk under the trees (the content's `astray_*`), the share of the
/// line under trees weighing each, in a direction of its own; the stray,
/// once taken, holds for the rest of the dark.
fn in_the_dark(
    world: &World,
    rules: &Content,
    (id, here, camp, target): (BodyId, Pos, Pos, Pos),
    mind: &mut Mind,
) -> Pos {
    let Some(light) = rules.movement.light.as_ref() else {
        return target;
    };
    if !too_dark(world, rules, here) {
        mind.astray = None;
        return target;
    }
    let sight = sight_at(world, rules, here);
    if within(camp, here, sight) {
        mind.astray = None;
        return camp;
    }
    if within(target, here, sight) {
        return target;
    }
    let (dx, dy) = *mind.astray.get_or_insert_with(|| {
        let walk = i64::from(u32::try_from(far(here, target).isqrt()).unwrap_or(u32::MAX));
        let woods = wood_share_permille(world, here, target);
        let permille = i64::from(light.astray_open_permille) * (1000 - woods) / 1000
            + i64::from(light.astray_canopy_permille) * woods / 1000;
        let miss = walk * permille / 1000;
        // A direction of its own, from its id and the day.
        let turn = mix(u64::from(id.0) ^ today(world).wrapping_mul(0x9e37_79b9)) % 360;
        let (sin, cos) = sin_cos_permille(turn);
        (
            i32::try_from(miss * cos / 1000).unwrap_or(0),
            i32::try_from(miss * sin / 1000).unwrap_or(0),
        )
    });
    on_foot(world, rules, Pos::new(target.x + dx, target.y + dy), target)
}

/// The ground a body would come to walking for `aim` astray from
/// `target`: `aim` itself when walkable, else the first walkable point
/// back on the line from it to `target` (it walks till water or rock
/// stops it; the brain audit of 1 December 2026, B4).
fn on_foot(world: &World, rules: &Content, aim: Pos, target: Pos) -> Pos {
    const POINTS: i32 = 32;
    (0..=POINTS)
        .map(|i| {
            Pos::new(
                aim.x + (target.x - aim.x) * i / POINTS,
                aim.y + (target.y - aim.y) * i / POINTS,
            )
        })
        .find(|p| {
            world
                .map()
                .get(*p)
                .is_some_and(|t| rules.movement.cost(t).is_some())
        })
        .unwrap_or(target)
}

/// The share of the straight line from `a` to `b` that runs under trees,
/// in thousandths, read at some thirty-two points.
fn wood_share_permille(world: &World, a: Pos, b: Pos) -> i64 {
    const POINTS: i32 = 32;
    let wood = (0..=POINTS)
        .filter(|i| {
            let p = Pos::new(
                a.x + (b.x - a.x) * i / POINTS,
                a.y + (b.y - a.y) * i / POINTS,
            );
            world.map().get(p) == Some(Terrain::Forest)
        })
        .count();
    i64::try_from(wood).unwrap_or(0) * 1000 / i64::from(POINTS + 1)
}

/// The sine and cosine of `degrees`, in thousandths (a table every 15
/// degrees, linear between: enough for a direction).
fn sin_cos_permille(degrees: u64) -> (i64, i64) {
    const SIN: [i64; 7] = [0, 259, 500, 707, 866, 966, 1000];
    let sin_of = |d: i64| -> i64 {
        let d = d.rem_euclid(360);
        let (sign, d) = if d >= 180 { (-1, d - 180) } else { (1, d) };
        let d = if d > 90 { 180 - d } else { d };
        let (i, f) = (usize::try_from(d / 15).unwrap_or(0), d % 15);
        let next = SIN[(i + 1).min(6)];
        sign * (SIN[i] + (next - SIN[i]) * f / 15)
    };
    let d = i64::try_from(degrees).unwrap_or(0);
    (sin_of(d), sin_of(d + 90))
}

/// `id`, in the dark, came to where it thought its camp was and did not
/// see it ([`News::LostInTheDark`]). Lost in the dark is learnt (1
/// December 2026): it lives a mark, its episode holding what it perceived
/// of its walk home ([`learning::lost_mark`]).
fn lost_in_the_dark(
    world: &World,
    rules: &Content,
    (id, here, camp, seed): (BodyId, Pos, Pos, u64),
    mind: &mut Mind,
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    mind.doing = Doing::Nothing;
    let day = today_u32(world);
    let set_off = mind
        .learner
        .set_off
        .take()
        .filter(|s| s.day == day)
        .unwrap_or_else(|| set_off_seen(world, rules, (id, here, camp)));
    news.push(News::LostInTheDark {
        body: id,
        tiles: u32::try_from(far(here, camp).isqrt()).unwrap_or(u32::MAX),
        light: set_off.light,
        holds: holds_dark(rules, mind).is_some(),
        at: world.tick().0,
    });
    if let Some(body) = world.body(id) {
        learning::lost_mark(
            world,
            rules,
            seed,
            (id, body, mind),
            (set_off, memory, news),
        );
    }
}

/// The light a body at `here` sees (1 December 2026), by
/// [`memory::LIGHTS`]: too dark to see fruit within a hand's reach, the
/// dark; the sun under the horizon, the twilight; under the content's
/// `low_sun_degrees`, the sun low; else high. Without a light in the
/// content, the night by the hour or the sun high.
fn light_seen(world: &World, rules: &Content, here: Pos) -> u8 {
    if too_dark(world, rules, here) {
        return 3;
    }
    let low = rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.lost.as_ref())
        .map_or(0, |l| l.low_sun_degrees);
    match world.sun_degrees(rules) {
        Some(d) if d < 0 => 2,
        Some(d) if d < low => 1,
        _ => 0,
    }
}

/// What `id` sees as it sets off home from `here` to its `camp` (1
/// December 2026): the light, its walk home far or not, its way mostly
/// under trees or not.
fn set_off_seen(world: &World, rules: &Content, (id, here, camp): (BodyId, Pos, Pos)) -> SetOff {
    let lost = rules.needs.learning.as_ref().and_then(|l| l.lost.as_ref());
    let tiles = u64::try_from(far(here, camp).isqrt()).unwrap_or(u64::MAX);
    let minutes = world
        .body(id)
        .map_or(0, |b| worth::walk_minutes(world, rules, b, tiles));
    SetOff {
        day: today_u32(world),
        light: light_seen(world, rules, here),
        far: lost.is_some_and(|l| minutes >= u64::from(l.far_minutes)),
        woods: lost
            .is_some_and(|l| wood_share_permille(world, here, camp) >= i64::from(l.woods_permille)),
    }
}

/// `id` sets off home from `here` to its `camp` (1 December 2026): what it
/// sees then is kept for its episode if it gets lost, and told
/// ([`News::HomeSetOff`]). Nothing unless getting lost is learnt.
fn setting_off(
    world: &World,
    rules: &Content,
    (id, here, camp): (BodyId, Pos, Pos),
    mind: &mut Mind,
    news: &mut Vec<News>,
) {
    let Some(seen) = note_set_off(world, rules, (id, here, camp), mind) else {
        return;
    };
    news.push(News::HomeSetOff {
        body: id,
        tiles: u32::try_from(far(here, camp).isqrt()).unwrap_or(u32::MAX),
        light: seen.light,
        holds: holds_dark(rules, mind).is_some(),
        at: world.tick().0,
    });
}

/// What `id` sees as it sets off home ([`set_off_seen`]), kept for its
/// episode if it gets lost; nothing unless getting lost is learnt.
fn note_set_off(
    world: &World,
    rules: &Content,
    (id, here, camp): (BodyId, Pos, Pos),
    mind: &mut Mind,
) -> Option<SetOff> {
    rules.needs.learning.as_ref()?.lost.as_ref()?;
    let seen = set_off_seen(world, rules, (id, here, camp));
    mind.learner.set_off = Some(seen);
    Some(seen)
}

/// The belief of getting lost in the dark `mind` holds, if any (1
/// December 2026).
fn holds_dark<'m>(rules: &Content, mind: &'m Mind) -> Option<&'m learning::Held> {
    let lost = rules.needs.learning.as_ref()?.lost.as_ref()?;
    let kind = rules.needs.problems.kind_of(&lost.problem)?;
    mind.learner.beliefs.iter().find(|h| h.kind == kind)
}

/// Whether `id` at `here` sees nobody else around it, awake or asleep,
/// within its sight now (1 December 2026).
fn sees_nobody(world: &World, rules: &Content, (id, here): (BodyId, Pos)) -> bool {
    let sight = sight_at(world, rules, here);
    !world.bodies().iter().any(|b| {
        b.id() != id
            && b.condition().vitality.points() > 0
            && !world.is_infant(b, rules)
            && within(b.pos(), here, sight)
    })
}

/// Where a body sets off to its home `camp` from `here` (D53, amended 30
/// November 2026; the project lead: "Dans un cerveau, on ne part pas en
/// ligne droite. On se souvient du chemin pour aller à tel endroit"):
/// holding the way it walked between its home and the home it left
/// ([`HomeWays::remembered`]), by that way, its latest point first; else
/// straight, as before, the way it came walked only once stopped short.
/// Whether it set off by its way.
fn set_off(mind: &mut Mind, camp: Pos) -> (Pos, bool) {
    mind.back_to = None;
    if mind.home_ways.remembered
        && let Some(&p) = mind.trail.last()
    {
        mind.back_to = Some(p);
        return (p, true);
    }
    (camp, false)
}

/// The food the body carries that it should eat first: what spoils
/// first, not yet spoiled.
fn carried_food(world: &World, rules: &Content, id: BodyId) -> Option<ItemId> {
    let body = world.body(id)?;
    body.inventory()
        .filter_map(|item| world.item(item))
        .filter_map(|item| {
            let food = rules.material(item.material())?.food?;
            if world.is_spoiled(item.id(), rules) {
                return None;
            }
            let ends = item.made().0 + food.ticks_kept(world.calendar());
            Some((ends, item.id()))
        })
        .min()
        .map(|(_, item)| item)
}

/// [`decide`], with what its arms tell it (D50 and D57, amended 30
/// November 2026): its own strength felt before, a thing too heavy for
/// weaker arms to be tried again; and after, anything leaving its arms
/// by another way than its mouth makes its next armful a new one.
fn decide_with_arms(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    seed: u64,
) -> Option<Decision> {
    mind.handwork.feel_strength(
        body.arms_g(&rules.movement),
        body.capacity_g(&rules.movement),
    );
    if still_resting(world, rules, (id, body), mind, land.news) {
        return None;
    }
    let decision = decide(world, rules, land, id, mind, seed);
    if let Some((tiles, kj_per_hour)) = mind.set_off.take()
        && decision.is_some()
    {
        land.news.push(News::SetOff {
            body: id,
            tiles,
            kj_per_hour,
            at: world.tick().0,
        });
    }
    if decision
        .as_ref()
        .is_some_and(|d| lightens_arms(&d.intention))
    {
        mind.full_armful = None;
    }
    rest_or_walk(world, rules, (id, body), mind, decision, land.news)
}

/// Sat to rest (D61, amended 1 December 2026), the body stays sat until
/// its rest is over, or it falls asleep, or the night falls, or, weighed
/// again as it is now (its hunger and thirst grown), a rest no longer
/// wins: it gets up when a need presses, never to sit again at once,
/// since it is the same weighing that would sit it down.
fn still_resting(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> bool {
    let Some(sat) = mind.resting.as_mut() else {
        return false;
    };
    // A think clears the mind's wake: sat on, it wakes again when its
    // rest is over (left without one, it sat until a gauge woke it).
    let wake = |mind: &mut Mind, until: u64| {
        mind.wake_at = Some(mind.wake_at.map_or(until, |w| w.min(until)));
    };
    let now = world.tick().0;
    let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
    let left = sat.until.saturating_sub(now) / per_minute;
    let awake = now < sat.until && !body.condition().asleep && !too_dark(world, rules, body.pos());
    // Weighed again once a step of the law (two game minutes), as the
    // rest was weighed: not every tick.
    if awake && now < sat.weigh_at {
        let until = sat.until;
        wake(mind, until);
        return true;
    }
    let on = awake
        && ahead(world, rules, body, sat.exertion, sat.full)
            .is_some_and(|ahead| worth::sits_on(body.condition().spent(), &ahead, left));
    if on {
        sat.weigh_at = now + worth::STEP_MINUTES * per_minute;
        let until = sat.until;
        wake(mind, until);
        return true;
    }
    let sat = *sat;
    mind.resting = None;
    news.push(News::Stood {
        body: id,
        minutes: u32::try_from(now.min(sat.until).saturating_sub(sat.since) / per_minute)
            .unwrap_or(u32::MAX),
        at: now,
    });
    false
}

/// A body sat to rest (D61): since and until when, and the effort it
/// rests from, as it weighed it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sat {
    since: u64,
    until: u64,
    /// When it weighs again whether it sits on.
    weigh_at: u64,
    exertion: crate::content::Exertion,
    full: u64,
}

/// What `body` knows of `full` game minutes of `exertion` ahead, to weigh
/// a rest (D61): `None` without tiredness in the content.
fn ahead<'a>(
    world: &World,
    rules: &'a Content,
    body: &Body,
    exertion: crate::content::Exertion,
    full: u64,
) -> Option<worth::Ahead<'a>> {
    let tiredness = rules.needs.tiredness.as_ref()?;
    let c = body.condition();
    let need = u64::from(c.hunger.points().max(c.thirst.points()));
    Some(worth::Ahead {
        tiredness,
        needs: &rules.needs,
        fed: rules.needs.fed(c.gut_j),
        exertion,
        full,
        per_day: world.calendar().ticks_per_day(),
        sat_percent: 100 + u64::from(rules.needs.worth.need_percent) * need / 100,
    })
}

/// The effort ahead of `body` given `decision` (D61): the walk to its
/// target, or on to the end of its route; or the gathering it is at,
/// until its arms are full. In game minutes at its rested pace.
fn effort_ahead(
    world: &World,
    rules: &Content,
    body: &Body,
    decision: Option<&Decision>,
) -> Option<(crate::content::Exertion, u64)> {
    let here = body.pos();
    let walk_to = match decision {
        Some(Decision {
            intention: Intention::MoveTo { target, .. },
            ..
        }) => Some(*target),
        None => body.walk_end(),
        Some(_) => None,
    };
    if let Some(to) = walk_to.filter(|&to| !within(to, here, 1)) {
        let tiles = u64::try_from(far(here, to).isqrt()).unwrap_or(u64::MAX);
        let rested_cm = u64::from(rules.movement.walk_speed_cm_per_s)
            * u64::from(
                body.condition()
                    .pace_at(&rules.needs, crate::content::Spent::default()),
            )
            / 100;
        let full = tiles.saturating_mul(tile_umin(world, rested_cm)) / 1_000_000;
        let capacity = u64::from(rules.movement.carry_capacity_g.max(1));
        let load_permille =
            u32::try_from((u64::from(body.load_g()) * 1000 / capacity).min(1000)).unwrap_or(1000);
        let m_per_hour =
            u32::try_from(rested_cm * u64::from(world.calendar().seconds_per_day()) / 2_400)
                .unwrap_or(u32::MAX);
        return Some((
            crate::content::Exertion::Walk {
                load_permille,
                m_per_hour,
            },
            full,
        ));
    }
    // Gathering, or setting to it: its crop's rate, until its arms are
    // full.
    let crop = match decision {
        Some(Decision {
            intention: Intention::Gather { gives, .. },
            ..
        }) => rules.crops.iter().find(|c| c.gives == *gives),
        None => body
            .work()
            .and_then(|w| w.crop)
            .and_then(|c| rules.crops.get(c)),
        Some(_) => None,
    }?;
    let per_hour = u64::from(crop.per_hour_g.max(1));
    let room = u64::from(body.food_room_g(&rules.movement));
    Some((crate::content::Exertion::Gather, room * 60 / per_hour))
}

/// An effort weighed against a rest (D61, amended 1 December 2026):
/// walking, or gathering, the body weighs going on as tired as it is
/// against sitting a while then going on less tired
/// ([`worth::pause_or_walk`]), and rests when that costs less; going on,
/// it looks again where a rest would first win. Not asleep, not at night
/// (the night's sleep is its rest).
fn rest_or_walk(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    decision: Option<Decision>,
    news: &mut Vec<News>,
) -> Option<Decision> {
    if rules.needs.tiredness.is_none()
        || body.condition().asleep
        || too_dark(world, rules, body.pos())
    {
        return decision;
    }
    let Some((exertion, full)) = effort_ahead(world, rules, body, decision.as_ref()) else {
        return decision;
    };
    let Some(ahead) = ahead(world, rules, body, exertion, full) else {
        return decision;
    };
    let here = body.pos();
    let now = world.tick().0;
    let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
    let c = body.condition();
    match worth::pause_or_walk(c.spent(), &ahead) {
        worth::Pause::Rest { minutes } => {
            let until = now + minutes * per_minute;
            mind.resting = Some(Sat {
                since: now,
                until,
                weigh_at: now + worth::STEP_MINUTES * per_minute,
                exertion,
                full,
            });
            mind.wake_at = Some(mind.wake_at.map_or(until, |w| w.min(until)));
            mind.doing = Doing::Nothing;
            news.push(News::Rested {
                body: id,
                minutes: u32::try_from(minutes).unwrap_or(u32::MAX),
                short: c.tiredness.points(),
                deep: c.weariness.points(),
                gathering: exertion == crate::content::Exertion::Gather,
                walk_minutes: u32::try_from(full).unwrap_or(u32::MAX),
                home_tiles: u32::try_from(far(here, mind.ways.home).isqrt()).unwrap_or(u32::MAX),
                at: now,
            });
            Some(Decision {
                intention: Intention::MoveTo {
                    body: id,
                    target: here,
                },
                why: Why::Rest,
            })
        }
        worth::Pause::Walk { again_in } => {
            if let Some(m) = again_in {
                let at = now + m * per_minute;
                mind.wake_at = Some(mind.wake_at.map_or(at, |w| w.min(at)));
            }
            decision
        }
    }
}

/// Whether `intention` takes something out of the arms by another way
/// than the mouth (D50, amended 30 November 2026): laid down, kept at a
/// reserve, given to a young one, stowed or put in a thing.
fn lightens_arms(intention: &Intention) -> bool {
    matches!(
        intention,
        Intention::Drop { .. }
            | Intention::Keep { .. }
            | Intention::Feed { .. }
            | Intention::Stow { .. }
            | Intention::PutIn { .. }
    )
}

/// The energy of the food the body carries, not spoiled, in kilojoules.
pub fn carried_kj(world: &World, rules: &Content, id: BodyId) -> u64 {
    world.body(id).map_or(0, |body| {
        body.inventory()
            .filter_map(|item| world.item(item))
            .filter(|item| !world.is_spoiled(item.id(), rules))
            .filter_map(|item| {
                let food = rules.material(item.material())?.food?;
                Some(u64::from(food.energy_kj(item.mass_g())))
            })
            .sum()
    })
}

/// The tiles `body` walks at its pace on the reference ground through
/// the day's light left (none at night): the time it has to walk home.
fn light_left_tiles(world: &World, rules: &Content, body: &Body) -> u64 {
    let calendar = world.calendar();
    let now = world.time();
    let night_at =
        calendar.ticks_per_day() * u64::from(rules.needs.night_from_percent.get(now.season)) / 100;
    let seconds =
        night_at.saturating_sub(now.tick_of_day) / u64::from(calendar.ticks_per_second()).max(1);
    paced_cm(rules, body, rules.movement.walk_speed_cm_per_s) * seconds / 100
}

/// Whether `body` standing at `here` is past its point of no return
/// (D53, amended 25 November 2026): the straight walk to its camp `home`
/// at its pace takes the rest of the day's light or more (the straight
/// distance in walking time; a way around water is longer, never
/// shorter). `Err` with the earliest tick it may be, walking straight
/// away from its camp: the distance home grows at its pace while the
/// light left shrinks at the clock's, so half the gap.
fn past_no_return(
    world: &World,
    rules: &Content,
    body: &Body,
    (here, home): (Pos, Pos),
) -> Result<(), u64> {
    let home_tiles = u64::try_from(far(here, home).isqrt()).unwrap_or(u64::MAX);
    let left = light_left_tiles(world, rules, body);
    if home_tiles >= left {
        return Ok(());
    }
    let pace = u64::from(body.condition().pace_percent(&rules.needs)).max(1);
    let cm_per_s = (u64::from(rules.movement.walk_speed_cm_per_s) * pace / 100).max(1);
    let seconds = (left - home_tiles) * 100 / 2 / cm_per_s;
    let ticks = seconds * u64::from(world.calendar().ticks_per_second());
    Err(world.tick().0 + ticks.max(1))
}

/// The tiles `body` walks at its pace on the reference ground in
/// `trips.choice_beyond_minutes` game minutes (a 1,440th of the game day
/// each): home nearer than that, it does not choose, it goes home (the
/// project lead, 25 November 2026).
fn choice_tiles(world: &World, rules: &Content, body: &Body) -> u64 {
    let paced = paced_cm(rules, body, rules.movement.walk_speed_cm_per_s);
    minutes_tiles(world, paced, rules.needs.trips.choice_beyond_minutes)
}

/// Whether `body` at `here` is farther from its camp `home` than
/// [`choice_tiles`] (and than [`HOME_TILES`]): far enough to choose.
fn beyond_choice(world: &World, rules: &Content, body: &Body, (here, home): (Pos, Pos)) -> bool {
    !within(here, home, HOME_TILES)
        && u64::try_from(far(here, home).isqrt()).unwrap_or(u64::MAX)
            > choice_tiles(world, rules, body)
}

/// Whether the choice of [`trip_turn`] is due for `body` at `here`: past
/// its point of no return and beyond [`choice_tiles`]; else `Err` with
/// the earliest tick it may be, walking straight away from its camp.
fn turn_due(
    world: &World,
    rules: &Content,
    body: &Body,
    (here, home): (Pos, Pos),
) -> Result<(), u64> {
    past_no_return(world, rules, body, (here, home))?;
    if beyond_choice(world, rules, body, (here, home)) {
        return Ok(());
    }
    let home_tiles = u64::try_from(far(here, home).isqrt()).unwrap_or(u64::MAX);
    let short = choice_tiles(world, rules, body)
        .max(u64::try_from(HOME_TILES).unwrap_or(0))
        .saturating_add(1)
        .saturating_sub(home_tiles);
    let pace = u64::from(body.condition().pace_percent(&rules.needs)).max(1);
    let cm_per_s = (u64::from(rules.movement.walk_speed_cm_per_s) * pace / 100).max(1);
    let ticks = short * 100 / cm_per_s * u64::from(world.calendar().ticks_per_second());
    Err(world.tick().0 + ticks.max(1))
}

/// Whether the body sees food around it (D53, amended 25 November 2026):
/// a place it knows bearing now within its sight of plants, food lying
/// it saw there, or food it carries: hungry, it eats what it carries,
/// its hearth's share too (D58, amended 29 November 2026).
fn sees_food(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &Mind,
    food: &Food,
) -> bool {
    let sight = plant_sight_at(world, rules, here);
    let side = place_side(rules);
    mind.places.iter().any(|(key, place)| {
        !place.is_barred()
            && place.bears_in_sight(food)
            && within(place_centre(*key, side), here, sight)
    }) || mind.food.values().any(|&p| within(p, here, sight))
        || carried_food(world, rules, id).is_some()
}

/// The point of no return and the mornings away (D53, D56, amended 25
/// November 2026; the project lead: "il faut effectivement qu'ils
/// puissent réfléchir à faire demi-tour, quand c'est nécessaire, mais
/// aussi prendre la décision de dormir sur place et de continuer le
/// voyage"). Away from its camp, by day, once a day: when the walk home
/// would take the rest of the light ([`past_no_return`]), or at its first
/// thought of a morning it woke on a trip, the body chooses by what it
/// perceives. Hungry and seeing no food, it goes home, where its hearth's
/// reserve is (D58); seeing food, it stays out by the chance of its will
/// (`trips.stay_percent_by_will`); neither hungry nor seeing food, it
/// goes on by `trips.go_on_percent_by_will`; its way to sleep out (D50)
/// raises either chance to `trips.sleep_out_percent`; otherwise home. A
/// child the hearth feeds goes home. Not a turn forced on it: what it
/// chose leads its day ([`decide`]). Before its point of no return, it
/// notes the tick at which to look again ([`Mind::turn_at`]).
#[allow(
    clippy::too_many_lines,
    reason = "one choice read in order: due, perceived, drawn, told"
)]
fn trip_turn(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &mut Mind,
    (food, seed, hungry): (&Food, u64, bool),
    news: &mut Vec<News>,
) {
    let trips = &rules.needs.trips;
    if !trips.on() || too_dark(world, rules, here) {
        mind.turn_at = None;
        return;
    }
    let (home, day) = (mind.ways.home, today(world));
    // Within half an hour's walk of home it does not choose: its trip is
    // over, it goes home (the project lead, 25 November 2026).
    let away = beyond_choice(world, rules, body, (here, home));
    if !away {
        mind.trip_from = None;
    }
    if mind.out.is_some_and(|(d, _)| d == day) || mind.goal.is_some() || search::searching(mind) {
        mind.turn_at = None;
        return;
    }
    let when = if away && mind.trip_from.is_some() {
        TripWhen::Morning
    } else {
        match turn_due(world, rules, body, (here, home)) {
            Ok(()) => TripWhen::NoReturn,
            Err(at) => {
                mind.turn_at = Some(at);
                return;
            }
        }
    };
    mind.turn_at = None;
    let sighted = sees_food(world, rules, (id, here), mind, food);
    let child = rules.needs.pooling.on() && rules.needs.pooling.fed(world.age_milli(body));
    let chance = if child || (hungry && !sighted) {
        0
    } else if sighted {
        trips.stay_percent(mind.will, mind.ways.sleep_out)
    } else if hungry {
        0
    } else {
        trips.go_on_percent(mind.will, mind.ways.sleep_out)
    };
    // What staying out is worth against going home moves the will's
    // chance (D61): the same chance with every weight at zero.
    let tiles = far(here, home).isqrt();
    let weighed = (rules.needs.worth.on() && !child && (sighted || !hungry)).then(|| {
        let food_kj = (rules.needs.worth.food_percent > 0 && sighted)
            .then(|| best_in_sight_kj(world, rules, here, mind))
            .flatten();
        worth::trip_worth(
            world,
            rules,
            (id, body, here),
            mind,
            (u64::try_from(tiles).unwrap_or(u64::MAX), food_kj),
        )
    });
    let balance = weighed.map_or(0, worth::TripWorth::balance);
    let chance = if weighed.is_some() {
        u64::try_from(
            (i64::try_from(chance).unwrap_or(100) + rules.needs.worth.shift_percent(balance))
                .clamp(0, 100),
        )
        .unwrap_or(0)
    } else {
        chance
    };
    let roll = scatter::roll(seed, purpose::TRIP_TURN, &[u64::from(id.0), day]) % 100;
    let choice = match (roll < chance, sighted) {
        (false, _) => TripChoice::Home,
        (true, true) => TripChoice::Stay,
        (true, false) => TripChoice::On,
    };
    let nights = mind.trip_from.map_or(0, |from| {
        u32::try_from(day - from.min(day)).unwrap_or(u32::MAX)
    });
    if choice != TripChoice::Home && mind.trip_from.is_none() {
        mind.trip_from = Some(day);
    }
    mind.out = Some((day, choice));
    news.push(News::Turned {
        body: id,
        choice,
        when,
        hungry,
        sees_food: sighted,
        tiles: u32::try_from(tiles).unwrap_or(u32::MAX),
        nights,
        balance,
        felt: weighed.map_or(0, |w| w.felt),
        chance: u32::try_from(chance).unwrap_or(100),
        at: world.tick().0,
    });
}

/// What an hour of the best plant it sees bearing within its sight of
/// plants gives, in kilojoules, by its memory of it (D61): the food a
/// stay hopes for.
fn best_in_sight_kj(world: &World, rules: &Content, here: Pos, mind: &Mind) -> Option<u64> {
    let sight = plant_sight_at(world, rules, here);
    let side = place_side(rules);
    mind.places
        .iter()
        .filter(|(key, place)| !place.is_barred() && within(place_centre(**key, side), here, sight))
        .filter_map(|(_, place)| place.bearing(&mind.seasons).map(|seen| seen.best_kj))
        .max()
}

/// The body goes looking for what it needs ([`explore`]), unless its
/// last leg went nowhere: hemmed in, it waits for the next change (the
/// night, the day, a need growing pressing) rather than ask leg after leg
/// at once, each one out of a wider ring. `comings`: [`Food::comings`].
fn go_looking(
    world: &World,
    rules: &Content,
    id: BodyId,
    here: Pos,
    mind: &mut Mind,
    (seed, comings): (u64, u32),
    need: Why,
) -> Option<Decision> {
    if matches!(mind.doing, Doing::Exploring(_)) && mind.stopped && mind.set_off_from == Some(here)
    {
        mind.doing = Doing::Nothing;
        return None;
    }
    mind.set_off_from = Some(here);
    Some(explore(
        world.map(),
        rules,
        id,
        here,
        mind,
        (seed, today(world), comings),
        need,
    ))
}

/// The body goes looking for what it needs: a spiral out of its camp,
/// eight legs a ring, each ring a sight's length wider than the last (the
/// first direction chosen by the seed and the body), clamped to the map;
/// from each leg's end it looks, so the rings it walks sweep the land.
/// The spiral starts again by the camp each day (`day`), unless the body
/// is on a trip: it goes on with it. Looking for food (`Why::Hunger`, or
/// `Why::Explore` going on with a trip), a leg after which it looks again
/// found nothing worth going to: the land out to its end is known bare
/// that way ([`Bare`]), and each leg that way starts beyond it.
fn explore(
    map: &Map,
    rules: &Content,
    id: BodyId,
    here: Pos,
    mind: &mut Mind,
    (seed, day, comings): (u64, u64, u32),
    need: Why,
) -> Decision {
    if mind.walks_day != day {
        mind.walks_day = day;
        if mind.trip_from.is_none() {
            mind.walks = 0;
        }
        mind.leg = None;
    }
    let reach = i32::try_from(
        map.get(here)
            .map_or(1, |terrain| rules.movement.sight_tiles(terrain)),
    )
    .unwrap_or(1);
    let camp = mind.ways.home;
    let for_food = matches!(need, Why::Hunger | Why::Explore);
    if for_food {
        mind.fade_bare(camp, comings);
        if let Some(leg) = mind.leg.take()
            && matches!(mind.doing, Doing::Exploring(Why::Hunger | Why::Explore))
            && within(here, leg.to, reach)
        {
            let d = usize::from(leg.dir);
            mind.bare.tiles[d] = mind.bare.tiles[d].max(leg.out);
        }
    }
    let first = usize::try_from(mix(seed ^ u64::from(id.0)) % 8).expect("under eight");
    let (w, h) = (
        i32::try_from(map.width()).expect("fits") - 1,
        i32::try_from(map.height()).expect("fits") - 1,
    );
    // Going on with its trip (amended 25 November 2026, the project
    // lead): it looks on from where it stands, outward, in its trip's
    // direction (where it stands seen from its camp), beyond the land it
    // knows bare that way; never a spiral round the camp again.
    if for_food && mind.out == Some((day, TripChoice::On)) {
        let (cx, cy) = (here.x - camp.x, here.y - camp.y);
        let dir = if (cx, cy) == (0, 0) {
            first
        } else {
            octant(cx, cy)
        };
        let (dx, dy) = DIRECTIONS[dir];
        let now_out = cx.abs().max(cy.abs());
        let bare = i32::try_from(mind.bare.tiles[dir]).unwrap_or(i32::MAX);
        let step = now_out
            .max(bare)
            .saturating_add(reach)
            .saturating_sub(now_out);
        let target = Pos::new(
            here.x.saturating_add(dx.saturating_mul(step)).clamp(0, w),
            here.y.saturating_add(dy.saturating_mul(step)).clamp(0, h),
        );
        mind.leg = Some(Leg {
            dir: u8::try_from(dir).expect("under eight"),
            out: u32::try_from((target.x - camp.x).abs().max((target.y - camp.y).abs()))
                .unwrap_or(0),
            to: target,
        });
        mind.doing = Doing::Exploring(need);
        return Decision {
            intention: Intention::MoveTo { body: id, target },
            why: Why::Explore,
        };
    }
    let turn = usize::try_from(mind.walks % 8).expect("under eight");
    let ring = i32::try_from(mind.walks / 8 + 1).unwrap_or(i32::MAX);
    let dir = (first + turn) % 8;
    let (dx, dy) = DIRECTIONS[dir];
    mind.walks += 1;
    let beyond = if for_food {
        i32::try_from(mind.bare.tiles[dir]).unwrap_or(i32::MAX)
    } else {
        0
    };
    let out = reach.saturating_mul(ring).saturating_add(beyond);
    let target = Pos::new(
        camp.x.saturating_add(dx.saturating_mul(out)).clamp(0, w),
        camp.y.saturating_add(dy.saturating_mul(out)).clamp(0, h),
    );
    mind.leg = for_food.then(|| Leg {
        dir: u8::try_from(dir).expect("under eight"),
        out: u32::try_from((target.x - camp.x).abs().max((target.y - camp.y).abs())).unwrap_or(0),
        to: target,
    });
    mind.doing = Doing::Exploring(need);
    Decision {
        intention: Intention::MoveTo { body: id, target },
        why: Why::Explore,
    }
}

/// Halfway between two values, rounded down: a copy that lost a step
/// (D50): 32 copying 64 lands on 48, a search one and a half times as
/// wide instead of twice.
fn halfway(own: u64, theirs: u64) -> u64 {
    own.midpoint(theirs)
}

/// The eight directions, east first, turning clockwise on the screen.
const DIRECTIONS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// At nightfall, `id` under no trial nor call may change (D50, amended 24
/// November 2026): a move first, as a consequence of what it lived
/// ([`call_move`]; a child takes its mother's home), else a trial by the
/// chance of its will ([`wants_to_try`], [`start_trial`]). The news.
fn change_or_move(
    world: &World,
    rules: &Content,
    (memory, seed): (&Store, u64),
    (id, day, now): (BodyId, u64, u64),
    grown: bool,
    mind: &mut Mind,
) -> Vec<News> {
    let called = if grown {
        call_move(world, rules, memory, (id, day, now), mind)
    } else {
        Vec::new()
    };
    if !called.is_empty() {
        mind.changed_day = Some(day);
        return called;
    }
    // A move called from a belief it means to act on (D59, amended 27
    // November 2026).
    if grown {
        let called = acting::belief_call(world, rules, memory, (id, day, now), mind);
        if mind.calling.is_some() || mind.trial.is_some() {
            mind.changed_day = Some(day);
            return called;
        }
        if !called.is_empty() {
            return called;
        }
    }
    // A free moment for its things to think about (D50, amended 26
    // November 2026, the project lead's design): its top problem, tried
    // when something new lies around.
    let here = world.body(id).map_or(mind.ways.home, Body::pos);
    let mut news = problems::free_moment(world, rules, (memory, seed), (id, here, day, now), mind);
    if mind.trial.is_some() {
        return news;
    }
    if wants_to_try(&rules.needs.trials, seed, (id, day), mind)
        && let Some(begun) = start_trial(world, rules, (memory, seed), id, mind, (day, &mut news))
    {
        mind.changed_day = Some(day);
        news.push(begun);
        return news;
    }
    // A deed heard is tried more readily than an invention (D57, the
    // project lead, 25 November 2026): an extra chance, by its will and
    // the tellers it heard it from. But a deed whose result it knows,
    // and that brought it nothing, is not tried again for being told
    // again (amended 28 November 2026): a tale with nothing new to it
    // opens no trial, one with something new is tried for that.
    if rules.needs.hands.on() {
        let dated = handwork::heard_deeds_dated(memory, mind);
        let chance = handwork::heard_chance(rules, mind, &dated, (day, heard_days(world, rules).0));
        let heard: Vec<(Deed, u32)> = dated.iter().map(|&(d, n, _)| (d, n)).collect();
        if chance > 0
            && trial_fits(world, &rules.needs.trials, Way::Hands, day)
            && scatter::roll(seed, purpose::HANDS_HEARD, &[u64::from(id.0), day]) % 1000 < chance
        {
            weigh_tale(
                world,
                rules,
                seed,
                (id, day, now),
                mind,
                (&heard, &mut news),
            );
        }
    }
    news
}

/// `id`, whom the extra chance sets out to try the deeds `heard` on
/// `day`, weighs them against what it knows (D57, amended 28 November
/// 2026, the project lead: "one tries, and if it does not work and
/// brings nothing, one stops. One can take it up again later"): the
/// deeds whose result it knows, and that brought it nothing, are no aim
/// ([`handwork::sift`]). With something new to it left, a trial of its
/// hands aimed at that; with nothing, no trial. The whole tale is weighed
/// tonight either way: not again till heard again.
fn weigh_tale(
    world: &World,
    rules: &Content,
    seed: u64,
    (id, day, now): (BodyId, u64, u64),
    mind: &mut Mind,
    (heard, news): (&[(Deed, u32)], &mut Vec<News>),
) {
    let again = handwork::Again::of(rules, seed, id, day);
    let sifted = handwork::sift(mind, again, heard);
    if sifted.new.is_empty() {
        news.push(News::TaleKnown {
            body: id,
            deeds: sifted.known,
            at: now,
        });
    } else {
        mind.changed_day = Some(day);
        news.push(start_heard_deeds(
            world,
            rules,
            id,
            mind,
            (&sifted.new, day),
        ));
        news.extend(handwork::again_news(id, &sifted.again, now));
    }
    handwork::note_heard(mind, heard, day);
}

/// `id` sets out on `day` to try the deeds of the hands it heard and does
/// not know (D57, 25 November 2026): a trial of its hands aimed at them
/// all, as a body that knows them would do them; it learns those that
/// come to something in its own hands.
fn start_heard_deeds(
    world: &World,
    rules: &Content,
    id: BodyId,
    mind: &mut Mind,
    (heard, day): (&[(Deed, u32)], u64),
) -> News {
    let before = mind.ways;
    handwork::aim_at(mind, heard, day);
    let trials = &rules.needs.trials;
    mind.trial = Some(Trial {
        way: Way::Hands,
        before,
        started_day: day,
        before_days: before_trial(world, trials, mind, Way::Hands, day),
        heard: HeardDays::default(),
        caller: None,
        problem: None,
    });
    News::Trying {
        body: id,
        way: Way::Hands,
        before,
        after: mind.ways,
        heard: true,
        at: world.tick().0,
    }
}

/// `id` starts a trial on `day` (D50): one way moved by one step, drawn
/// from the world's seed, its id and the day: the worth distance twice or
/// half, the night out flipped, the store twice or half. The home is never
/// drawn (amended 24 November 2026, the project lead: "le déménagement est
/// une conséquence, pas une cause"): a move is called only from a push
/// felt here and a surprise lived there ([`call_move`]). The trial records
/// what the days before gave. A short trial whose days would leave the
/// season is not begun: it waits for the next season (`trial_fits`;
/// amended 25 November 2026).
#[allow(
    clippy::too_many_lines,
    reason = "the way heard first, then the way drawn, in order"
)]
fn start_trial(
    world: &World,
    rules: &Content,
    (memory, seed): (&Store, u64),
    id: BodyId,
    mind: &mut Mind,
    (day, news): (u64, &mut Vec<News>),
) -> Option<News> {
    let trials = &rules.needs.trials;
    // A kept way it heard at the fire comes first (D55): "I heard it
    // worked for N, I try it", the way as told, a step lost at times.
    // Not a tale of the hands whose every deed it knows the result of
    // (D57, amended 28 November 2026): that one opens no trial, and its
    // will draws a way as if it had heard nothing.
    let today = u32::try_from(day).unwrap_or(u32::MAX);
    let (whole, _) = heard_days(world, rules);
    let heard = heard_candidate(
        memory,
        (seed, &rules.needs.reputation, today, whole),
        id,
        mind,
    )
    .filter(|(way, theirs)| {
        if *way != Way::Hands {
            return true;
        }
        let told: Vec<(Deed, u32)> = theirs
            .hands
            .iter()
            .filter(|d| !mind.ways.hands.contains(*d))
            .map(|d| (d, 1))
            .collect();
        let sifted = handwork::sift(mind, handwork::Again::of(rules, seed, id, day), &told);
        if !told.is_empty() && sifted.new.is_empty() {
            news.push(News::TaleKnown {
                body: id,
                deeds: sifted.known,
                at: world.tick().0,
            });
            return false;
        }
        true
    });
    if let Some((way, theirs)) = heard {
        // A short trial waits for a season that can hold its days (D50,
        // amended 25 November 2026).
        if !trial_fits(world, trials, way, day) {
            return None;
        }
        let before = mind.ways;
        let before_days = before_trial(world, trials, mind, way, day);
        if way == Way::Hands {
            // Hearing does not make the hands able (D57; the lead's
            // knowledge model, 22 November 2026): it tries the deeds
            // heard, and learns those that come to something in its own
            // hands.
            let told: Vec<(Deed, u32)> = theirs
                .hands
                .iter()
                .filter(|d| !mind.ways.hands.contains(*d))
                .map(|d| (d, 1))
                .collect();
            let sifted = handwork::sift(mind, handwork::Again::of(rules, seed, id, day), &told);
            handwork::aim_at(mind, &sifted.new, day);
            news.extend(handwork::again_news(id, &sifted.again, world.tick().0));
        } else {
            copy_way(mind, way, &theirs, seed, &[u64::from(id.0), day], trials);
        }
        if mind.ways != before || way == Way::Hands {
            mind.trial = Some(Trial {
                way,
                before,
                started_day: day,
                before_days,
                heard: HeardDays::default(),
                caller: None,
                problem: None,
            });
            return Some(News::Trying {
                body: id,
                way,
                before,
                after: mind.ways,
                heard: true,
                at: world.tick().0,
            });
        }
    }
    // The candidates, each weighed by the lessons it heard (D50,
    // amended): a weight, never a ban.
    let r = scatter::roll(seed, purpose::TRIAL_WAY, &[u64::from(id.0), day]);
    let candidates = lessons(
        (rules, world.calendar().days_per_cycle()),
        memory,
        mind,
        day,
    );
    let draw = |candidates: &[(Way, bool, u64)], r: u64| {
        let total: u64 = candidates.iter().map(|c| c.2).sum();
        let mut at = r % total.max(1);
        for &(way, up, weight) in candidates {
            if at < weight {
                return (way, up);
            }
            at -= weight;
        }
        let last = candidates.last().expect("a candidate at least");
        (last.0, last.1)
    };
    let (way, up) = draw(&candidates, r);
    if !trial_fits(world, trials, way, day) {
        return None;
    }
    let before = mind.ways;
    let before_days = before_trial(world, trials, mind, way, day);
    match way {
        Way::WorthHalfMinutes => {
            mind.ways.worth_half_minutes = if up {
                before.worth_half_minutes.saturating_mul(2)
            } else {
                (before.worth_half_minutes / 2).max(1)
            };
        }
        Way::SleepOut => mind.ways.sleep_out = !before.sleep_out,
        Way::StockKj => {
            mind.ways.stock_kj = if up {
                before.stock_kj.saturating_mul(2)
            } else {
                (before.stock_kj / 2).max(1)
            };
        }
        // Never drawn: a move is a consequence ([`call_move`]).
        Way::Home => {}
        // Nothing moves yet (D57): what it draws and does in the days of
        // the trial does.
        Way::Hands => mind.handwork.drop_aim(),
    }
    if mind.ways == before && way != Way::Hands {
        // Nothing moved (a step that stays, at 1): no trial.
        return None;
    }
    mind.trial = Some(Trial {
        way,
        before,
        started_day: day,
        before_days,
        heard: HeardDays::default(),
        caller: None,
        problem: None,
    });
    Some(News::Trying {
        body: id,
        way,
        before,
        after: mind.ways,
        heard: false,
        at: world.tick().0,
    })
}

/// The steps `mind` may try on `day`, each with its weight (D50, amended
/// by the lessons of D55): the worth distance twice or half, the night
/// out or home, the store twice or half; never the home (amended 24
/// November 2026: a move is a consequence, [`call_move`]). Each starts at
/// 100; each trial heard at the fire of the same
/// change (the same way, the same direction) adds `lesson_weight` if it
/// was kept and takes it away if it was given up, whole for
/// `lesson_seasons` (in days of the world's cycle,
/// [`Trials::lesson_days`]), half for as long again, nothing after,
/// scaled by how much a body of this will heeds the lessons (`lesson_heed_by_will`);
/// never under `lesson_floor`: a weight, never a ban.
fn lessons(
    (rules, days_per_cycle): (&Content, u32),
    memory: &Store,
    mind: &Mind,
    day: u64,
) -> Vec<(Way, bool, u64)> {
    let trials = &rules.needs.trials;
    let heed = trials.heed_percent(mind.will);
    let mut candidates: Vec<(Way, bool, u64)> = vec![
        (Way::WorthHalfMinutes, true, 100),
        (Way::WorthHalfMinutes, false, 100),
        (Way::SleepOut, !mind.ways.sleep_out, 100),
        (Way::StockKj, true, 100),
        (Way::StockKj, false, 100),
    ];
    // The hands (D57): a gesture tried on what lies around, when the
    // content has them.
    if rules.needs.hands.on() {
        candidates.push((Way::Hands, true, 100));
    }
    let whole = u64::from(trials.lesson_days(days_per_cycle));
    if trials.lesson_weight == 0 || whole == 0 {
        return candidates;
    }
    let floor = u64::from(trials.lesson_floor);
    for access in &mind.heard_ways {
        let Some(Record::Trial {
            way,
            up,
            kept,
            day: rec_day,
            problem,
            ..
        }) = memory.get(access.record)
        else {
            continue;
        };
        // A lesson told with a problem it does not live is not its own
        // (D50, amended 26 November 2026).
        if problem.is_some_and(|k| !mind.carries(k)) {
            continue;
        }
        let age = day.saturating_sub(u64::from(*rec_day));
        let factor = if age < whole {
            100
        } else if age < 2 * whole {
            50
        } else {
            0
        };
        let delta = u64::from(trials.lesson_weight) * factor / 100 * heed / 100;
        if let Some(c) = candidates.iter_mut().find(|c| c.0 == *way && c.1 == *up) {
            c.2 = if *kept {
                c.2 + delta
            } else {
                c.2.saturating_sub(delta).max(floor)
            };
        }
    }
    candidates
}

/// The kept way `id` heard that it would try first (D55): among the
/// trial records it holds an access to, kept and differing from its own
/// ways, never a home (amended 24 November 2026: a home heard is not a
/// lived surprise, and a move is never drawn), the one whose teller fared
/// best during its trial, its credit next, the smaller record at a tie:
/// the way and the teller's ways to take it from.
///
/// Its credit rests on what it has seen of the teller, never the
/// teller's will (amended 29 November 2026: no telepathy).
fn heard_candidate(
    memory: &Store,
    (seed, rep, today, whole): (u64, &Reputation, u32, u64),
    id: BodyId,
    mind: &Mind,
) -> Option<(Way, Ways)> {
    mind.heard_ways
        .iter()
        .filter_map(|access| {
            let Record::Trial {
                body: teller,
                way,
                after,
                kept: true,
                during,
                day: rec_day,
                problem,
                ..
            } = memory.get(access.record)?
            else {
                return None;
            };
            // Told with a problem it does not live: no reason to try it
            // (D50, amended 26 November 2026).
            if problem.is_some_and(|k| !mind.carries(k))
                || way.same(&mind.ways, after)
                || *way == Way::Home
                || (*way == Way::Hands && after.hands.within(&mind.ways.hands))
            {
                return None;
            }
            let standing = mind.standing_of(memory, rep, *teller, today);
            let credit = aged_credit(
                memory::credit(
                    seed,
                    (id, mind.will),
                    (*teller, standing),
                    *rec_day,
                    access.day,
                ),
                (access.day, u64::from(today), whole),
            );
            Some((
                (during.fared(), credit, std::cmp::Reverse(access.record)),
                *way,
                *after,
            ))
        })
        .max_by_key(|(rank, ..)| *rank)
        .map(|(_, way, after)| (way, after))
}

/// The grid of the groves (D53, amended 24 November 2026): gathering is
/// noted over `trials.grove_tiles`, so a grove gathered here and there
/// adds up as the water drunk at again and again.
fn grove_side(rules: &Content) -> i32 {
    i32::try_from(rules.needs.trials.grove_tiles.max(1)).unwrap_or(i32::MAX)
}

/// How a body would fare living at `l`, by its own notes (D50, D53,
/// amended 24 November 2026), in per mille of a day of need: what lies
/// within its reach from there, less what its nights there lack. For each
/// [`Sense`] got by day ([`Sense::reach`]), each note that gave it, a day's
/// worth of it there less what walking from `l` there and back costs
/// (`walk`, its body's cost of a thousand tiles), the positive ones only:
/// food from all the groves, the best first, up to a day's need
/// ([`Walk::food_cap`], amended 30 November 2026), water
/// from the best drinking place, capped at a day; the walk to water counted as
/// many times a day as the body really drinks at a bank (amended 29
/// November 2026: before, once). Then the senses felt at night
/// (the cold, the company), from its own nights there, else from the
/// home's (`home`). Hunger and thirst at nightfall do not count: what is
/// within reach does. Nothing says water or a grove is good: only what
/// the body got, and how far it must walk to get it again. The project
/// lead, 24 November 2026: what matters is being near water and plenty of
/// fruits and plants; the cold is the same everywhere until fire and
/// caves come.
#[cfg(test)]
fn fare(l: &Lived, notes: &[Lived], sides: (i32, i32), home: Option<&Lived>, walk: Walk) -> i64 {
    fare_parts(l, notes, sides, home, walk).0
}

/// [`fare`], and in it what the trips to water cost: the walk from `l`
/// to the drinking place it counts and back, as many times a day as the
/// body really drinks at a bank (`walk.water_trips`; D53, amended 29
/// November 2026), in the same per mille of a day of need. 0 with no
/// water within reach.
fn fare_parts(
    l: &Lived,
    notes: &[Lived],
    (side, grove): (i32, i32),
    home: Option<&Lived>,
    walk: Walk,
) -> (i64, u64) {
    let centre = |n: &Lived| place_centre(n.place, if n.grove { grove } else { side });
    let here = centre(l);
    let mut grade: i64 = 0;
    let mut water_cost = 0;
    for sense in Sense::ALL {
        let Some(reach) = sense.reach() else {
            continue;
        };
        let s = sense as usize;
        let mut got: Vec<(u64, u64)> = notes
            .iter()
            .filter(|n| n.gains[s] > 0)
            .filter_map(|n| {
                let tiles = u64::try_from(far(here, centre(n)).isqrt()).unwrap_or(u64::MAX);
                let mut cost = walk.round_trip(tiles);
                // Water is walked to as many times a day as it is drunk
                // at a bank, not once (amended 29 November 2026).
                if let (Sense::Water, Some(trips)) = (sense, walk.water_trips) {
                    cost = cost.saturating_mul(trips) / 1000;
                }
                n.per_day(n.gains[s])
                    .checked_sub(cost)
                    .filter(|&v| v > 0)
                    .map(|v| (v, cost))
            })
            .collect();
        got.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        // Food adds up from every grove, no longer capped at a day, so
        // that abundance shows (amended 24 November 2026), up to a day's
        // need (amended 30 November 2026: beyond, a surplus counts
        // nothing); water is drunk at one place, a day's worth at most.
        let day = match reach {
            Reach::All => {
                let food = got.iter().map(|g| g.0).sum::<u64>();
                walk.food_cap.map_or(food, |cap| food.min(cap))
            }
            Reach::Best => {
                water_cost = got.first().map_or(0, |g| g.1);
                got.first().map_or(0, |g| g.0).min(1000)
            }
        };
        grade += i64::try_from(day).unwrap_or(i64::MAX);
    }
    let nights = if l.nights >= 1000 { Some(l) } else { home };
    let lost: u64 = nights.map_or(0, |n| {
        Sense::ALL
            .iter()
            .filter(|s| s.reach().is_none() && s.graded())
            .map(|&s| n.per_night(n.losses[s as usize]))
            .sum()
    });
    (grade - i64::try_from(lost).unwrap_or(i64::MAX), water_cost)
}

/// Whether `id` calls a move tonight (D50, D56, amended 24 November
/// 2026; the project lead: "le déménagement est une conséquence, pas une
/// cause"): only with a place it lived surprises at that repays the move
/// ([`lived_best`]), and only when it feels pushed here (its recent days
/// worse than its usual days of the season by `moving.push_permille`,
/// [`push_of`]) or the surprise there was huge (`moving.huge_times` the
/// threshold). With the fire and the decisions on, the call is held for
/// the dawn's fire ([`Calling`]), where each present decides for itself;
/// with no fire it goes alone at once. The news of it.
fn call_move(
    world: &World,
    rules: &Content,
    memory: &Store,
    (id, day, now): (BodyId, u64, u64),
    mind: &mut Mind,
) -> Vec<News> {
    let moving = &rules.needs.moving;
    if !moving.on() {
        return Vec::new();
    }
    let Some(c) = lived_best(world, rules, memory, mind) else {
        return Vec::new();
    };
    let pushed = mind.push >= u64::from(moving.push_permille);
    let huge = c.surprise_max
        >= u64::from(moving.surprise_permille).saturating_mul(u64::from(moving.huge_times));
    if !pushed && !huge {
        return Vec::new();
    }
    let per_year = world.calendar().days_per_cycle();
    let trial = Trial {
        way: Way::Home,
        before: mind.ways,
        started_day: day,
        before_days: mind.lately(rules.needs.trials.days_for(Way::Home.key(), per_year)),
        heard: HeardDays::default(),
        caller: None,
        problem: None,
    };
    let mut news = vec![News::MoveFelt {
        body: id,
        to: c.at,
        gain: c.gain,
        push: mind.push,
        surprise: c.surprise_max,
        huge: !pushed,
        at: now,
    }];
    if rules.needs.fire.on() && rules.needs.decisions.on() {
        mind.calling = Some(Calling {
            to: c.at,
            gain: c.gain,
            trial,
        });
    } else {
        mind.ways.home = c.at;
        mind.trial = Some(trial);
        news.push(News::Trying {
            body: id,
            way: Way::Home,
            before: trial.before,
            after: mind.ways,
            heard: false,
            at: now,
        });
    }
    news
}

/// One who joined a move has its home trial there judged (D56, amended
/// 24 November 2026): its credit in the caller at living moves by its own
/// body's verdict, `seen_gain` kept, `wear` given up.
fn believe_caller(
    rules: &Content,
    (id, day): (BodyId, u64),
    mind: &mut Mind,
    (trial, kept): (&Trial, bool),
    memory: &mut Store,
) {
    let Some(caller) = trial.caller else {
        return;
    };
    let rep = &rules.needs.reputation;
    let delta = if kept {
        i32::try_from(rep.seen_gain).unwrap_or(0)
    } else {
        -i32::try_from(rep.wear).unwrap_or(0)
    };
    let day = u32::try_from(day).unwrap_or(u32::MAX);
    mind.believe(
        (id, id),
        (activity_index("live"), caller),
        delta,
        (memory, rep, day),
    );
}

/// `id` goes to live at the home it called (D56, amended 24 November
/// 2026): its home trial begins. The home, and the news of the trial, if
/// it held a call.
fn go_to_live(
    rules: &Content,
    id: BodyId,
    mind: &mut Mind,
    (day, now): (u64, u64),
    news: &mut Vec<News>,
) -> Option<(Pos, News)> {
    let c = mind.calling.take()?;
    // A trial under way is cut short by the one that begins (amended 28
    // November 2026): one of the hands ends by its one verdict.
    if let Some(t) = mind.trial.take() {
        news.extend(handwork::cut_short(rules, (id, day, now), mind, &t));
    }
    let mut trial = c.trial;
    trial.before = mind.ways;
    mind.ways.home = c.to;
    mind.trial = Some(trial);
    Some((
        c.to,
        News::Trying {
            body: id,
            way: Way::Home,
            before: trial.before,
            after: mind.ways,
            heard: false,
            at: now,
        },
    ))
}

/// The living grown spouse of `body` not at this fire, if any (D56,
/// amended 24 November 2026): it postpones its decision on a call.
fn spouse_away(world: &World, body: &Body, present: &[BodyId]) -> Option<BodyId> {
    body.spouse().filter(|s| {
        !present.contains(s)
            && world.body(*s).is_some_and(|b| {
                b.condition().vitality.points() > 0 && world.age_milli(b) >= 16_000
            })
    })
}

/// A move called at the fire weighed in rounds (D56, amended 25 November
/// 2026, the project lead: "the fire's decision in rounds, a couple
/// weighing with each other's answer known"). First each listener says
/// whether the place itself is worth the move to it (`Weighed::worth`,
/// company and family aside): those it is worth raise a hand, "I'd come".
/// Then in rounds each weighs its going ([`weigh_move`]) knowing whose
/// hands are up, the caller's always (`always`): a raised hand is lowered
/// by one who would not go with them, until no hand moves; then a hand is
/// raised by one the hands up now pull (its spouse, its company), until
/// none rises. Each its own balance, no vote: it only knows the others'
/// answers, its spouse's among them, as one does at a fire where everyone
/// has spoken; nobody goes for company alone where nobody goes for the
/// place. The weighings of the last round, in the listeners' order,
/// `joined` for those whose hand is up. `teller`: whom each listener heard
/// it from.
#[allow(
    clippy::too_many_arguments,
    reason = "the fire's call and its listeners"
)]
fn weigh_in_rounds(
    world: &World,
    rules: &Content,
    (memory, seed, today): (&Store, u64, u32),
    minds: &BTreeMap<BodyId, Mind>,
    (teller, gain, to): (&dyn Fn(BodyId) -> BodyId, i64, Pos),
    (present, listeners, there_before): (&[BodyId], &[BodyId], u64),
    always: &dyn Fn(BodyId) -> bool,
    mother_of: &dyn Fn(BodyId) -> Option<BodyId>,
) -> Vec<Weighed> {
    let weigh = |id: BodyId, up: &BTreeSet<BodyId>| {
        let goes = |b: BodyId| always(b) || up.contains(&b);
        let going = |b: BodyId| goes(b) || mother_of(b).is_some_and(goes);
        weigh_move(
            world,
            rules,
            (memory, seed, today),
            (id, minds.get(&id)?),
            (teller(id), gain, to),
            (present, &going, there_before),
        )
    };
    let none = BTreeSet::new();
    let mut up: BTreeSet<BodyId> = listeners
        .iter()
        .copied()
        .filter(|&id| weigh(id, &none).is_some_and(|w| w.worth > MARGIN_PERMILLE))
        .collect();
    // Hands lowered: each gone set is smaller, so it ends.
    loop {
        let still: BTreeSet<BodyId> = up
            .iter()
            .copied()
            .filter(|&id| weigh(id, &up).is_some_and(|w| w.joined))
            .collect();
        if still == up {
            break;
        }
        up = still;
    }
    // Hands raised: each gone set is larger, so it ends.
    loop {
        let more: Vec<BodyId> = listeners
            .iter()
            .copied()
            .filter(|id| !up.contains(id) && weigh(*id, &up).is_some_and(|w| w.joined))
            .collect();
        if more.is_empty() {
            break;
        }
        up.extend(more);
    }
    listeners
        .iter()
        .filter_map(|&id| weigh(id, &up))
        .map(|w| Weighed {
            joined: up.contains(&w.body),
            ..w
        })
        .collect()
}

/// How a listener at the fire weighs a move called (D56, amended 24
/// November 2026; the project lead: no vote, "plusieurs individus"): the
/// gain the caller told, times its trust in the caller, plus the company
/// it would lack here less the company it would lack there, each by its
/// own sociability ([`crate::content::Company::lacking_permille`]). Here
/// are the others present who do not go; there, those who already said
/// they go, the caller first, and their children. A spouse counts as the
/// content's `company.spouse_counts` companions (the project lead, 24
/// November 2026): its going pulls without forcing. Its trust is its
/// credit in the caller at living if it believes it best at it, else the
/// credit of a teller ([`memory::credit`]) of the caller's standing with
/// it, what it saw of it and was told of it ([`Mind::standing_of`]; no
/// telepathy, amended 1 December 2026: before, the caller's hidden will).
/// Its family weighs apart and
/// besides ([`family_left`]). Less what the move costs it a
/// day from its own home ([`move_cost`]). It joins above a hundredth of
/// a day ([`MARGIN_PERMILLE`]). `there_before`: those who said they go
/// when a kept call was called, in hundredths of a body. `None`: it does
/// not weigh it: a child (its home is its mother's), or under a trial
/// (the world is judging it) unless it has a spouse.
fn weigh_move(
    world: &World,
    rules: &Content,
    (memory, seed, today): (&Store, u64, u32),
    (id, mind): (BodyId, &Mind),
    (caller, gain, to): (BodyId, i64, Pos),
    (present, going, there_before): (&[BodyId], &dyn Fn(BodyId) -> bool, u64),
) -> Option<Weighed> {
    let body = world.body(id)?;
    let spouse = body.spouse().filter(|s| {
        world
            .body(*s)
            .is_some_and(|b| b.condition().vitality.points() > 0)
    });
    // Under a trial, only a spouse hears it (the project lead, 24 November
    // 2026): if it joins, its trial ends unjudged. The caller weighs its
    // own going whatever (amended 30 November 2026).
    if (mind.trial.is_some() && spouse.is_none() && caller != id) || world.age_milli(body) < 16_000
    {
        return None;
    }
    let rep = &rules.needs.reputation;
    let trust = match mind.believed(memory, rep, activity_index("live"), today) {
        // The caller weighing its own going trusts itself.
        _ if caller == id => 100,
        Some((who, credit)) if who == caller => credit,
        _ => {
            let standing = mind.standing_of(memory, rep, caller, today);
            memory::credit(seed, (id, mind.will), (caller, standing), today, today)
        }
    };
    let company = &rules.needs.company;
    let (mut here, mut there) = (0u64, there_before);
    for &other in present.iter().filter(|&&o| o != id) {
        let weight = if Some(other) == spouse {
            u64::from(company.spouse_counts) * 100
        } else {
            100
        };
        if going(other) {
            there += weight;
        } else {
            here += weight;
        }
    }
    let lack = |others: u64| {
        i64::try_from(company.lacking_hundredths(mind.sociable, others)).unwrap_or(i64::MAX)
    };
    // What the move costs it a day, from its own home (D56, amended 24
    // November 2026): the gain must repay it.
    let cost = move_cost(world, rules, mind, (mind.ways.home, to));
    // A listener who lived there itself trusts its own notes, not the
    // tale (amended 24 November 2026).
    let (gain, trust) = match own_gain(rules, mind, to) {
        Some(own) if caller != id => (own, 100),
        _ => (gain, trust),
    };
    // What its beliefs of a place weigh (D59, amended 27 November 2026):
    // 0 without acting.
    let feared = acting::move_weight(world, rules, memory, mind, to);
    let balance = gain * i64::from(trust) / 100 - cost + lack(here) - lack(there)
        + family_left(world, rules, (id, spouse), going)
        + feared;
    Some(Weighed {
        body: id,
        balance,
        trust,
        home_fare: home_fare(rules, mind),
        joined: balance > MARGIN_PERMILLE,
        worth: gain * i64::from(trust) / 100 - cost + feared,
    })
}

/// What `mind`'s own notes say it would gain a day living at `to` rather
/// than at its home, season against season ([`season_grades`]), when it
/// lived a day or more in the grove or the place of `to` (amended 24
/// November 2026: a listener who knows the place uses its own notes).
fn own_gain(rules: &Content, mind: &Mind, to: Pos) -> Option<i64> {
    let sides = (place_side(rules), grove_side(rules));
    let home = place_of(mind.ways.home, sides.0);
    let walk = mind.walk(rules);
    [
        (place_of(to, sides.0), false),
        (place_of(to, sides.1), true),
    ]
    .into_iter()
    .filter(|&(key, grove)| {
        mind.lived
            .iter()
            .filter(|l| l.place == key && l.grove == grove)
            .map(Lived::lived)
            .sum::<u64>()
            >= 1000
    })
    .find_map(|at| season_grades(&mind.known(rules), at, home, sides, walk))
    .map(|(old, new)| new - old)
}

/// What `id`'s family weighs for its going, in per mille of a day of need
/// (D56, amended 24 November 2026; the project lead: "un poids de la
/// famille à part de la compagnie", added to it, "s'il y a des enfants,
/// il y a encore plus de poids"): each member who goes pulls it there,
/// each who stays holds it here, wherever they stand, whatever its
/// sociability and however many others are around. Its spouse counts
/// `family.spouse_permille`; each of its children too young to weigh a
/// move (under sixteen) `family.child_permille`, on its mother's side: a
/// child of `id`'s own body goes with it, and weighs nothing either way.
fn family_left(
    world: &World,
    rules: &Content,
    (id, spouse): (BodyId, Option<BodyId>),
    going: &dyn Fn(BodyId) -> bool,
) -> i64 {
    let family = &rules.needs.family;
    let alive = |b: BodyId| {
        world
            .body(b)
            .is_some_and(|body| body.condition().vitality.points() > 0)
    };
    let side = |weight: u32, goes: bool| {
        let weight = i64::from(weight);
        if goes { weight } else { -weight }
    };
    let mut pull = spouse.map_or(0, |s| side(family.spouse_permille, going(s)));
    if family.child_permille > 0 {
        for child in world.bodies() {
            let young = world.age_milli(child) < 16_000;
            let ours = child.mother() == Some(id) || child.father() == Some(id);
            if !young || !ours || !alive(child.id()) {
                continue;
            }
            if let Some(mother) = child.mother().filter(|&m| m != id && alive(m)) {
                pull += side(family.child_permille, going(mother));
            }
        }
    }
    pull
}

/// A hundredth of a day of need, in per mille: the margin a place must
/// beat the home by in the notebook ([`lived_best`]), and the margin a
/// listener's balance must pass to join a move ([`weigh_move`]).
const MARGIN_PERMILLE: i64 = 10;

/// How `mind` fares at its own home by its notes of this season ([`fare`],
/// [`grade_at`]): `None` when it never slept there.
fn home_fare(rules: &Content, mind: &Mind) -> Option<i64> {
    let sides = (place_side(rules), grove_side(rules));
    let home = place_of(mind.ways.home, sides.0);
    let slept: u64 = mind
        .lived
        .iter()
        .filter(|l| !l.grove && l.place == home)
        .map(|l| l.nights)
        .sum();
    if slept < 1000 {
        return None;
    }
    grade_at(
        &mind.known(rules),
        (home, false),
        (home, mind.season),
        sides,
        mind.walk(rules),
    )
}

/// A place a body may call a move to (D50, D56, amended 24 November
/// 2026): where it would live, how much better it would fare there than
/// at home a day, and its greatest surprise there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Candidate {
    /// The walkable tile nearest the place's middle.
    at: Pos,
    /// Its grade less the home's, season against season, per mille of a
    /// day of need.
    gain: i64,
    /// The greatest surprise lived there, per mille of a day of need.
    surprise_max: u64,
}

/// The best place `mind` could call a move to (D50, D56, amended 24
/// November 2026: a move is a consequence): any place or grove it lived
/// in, on as many days and nights as its will asks, faded as all its
/// notes (`trials.home_nights_by_will`: three for the timid, one for the
/// bold), whatever
/// it did there: gathered, drank or slept (amended 30 November 2026:
/// before, only a place of surprises or a bank it drank at, unfaded, so
/// homes went to the banks whatever the grade); never a place it only
/// heard of. Graded season against season with its home
/// ([`season_grades`]), the one grade that also judges the move; chosen by
/// what it gains a day less what the move costs a day ([`move_cost`]),
/// less what its beliefs remember of the place ([`acting::there_weight`],
/// amended 30 November 2026), and only above the margin, exactly (no
/// rounding). The home never slept at counts 0.
fn lived_best(world: &World, rules: &Content, memory: &Store, mind: &Mind) -> Option<Candidate> {
    let sides = (place_side(rules), grove_side(rules));
    let home = place_of(mind.ways.home, sides.0);
    // Days and nights lived, in thousandths as the notes count them.
    let days = u64::from(rules.needs.trials.home_nights(mind.will)).saturating_mul(1000);
    let walk = mind.walk(rules);
    // Its notes as it knows the land now ([`Mind::known`]).
    let known = mind.known(rules);
    let notes: &[Lived] = &known;
    let merged = season_view(notes, None);
    let ranked = merged
        .iter()
        .filter(|l| {
            // Any place lived on as many days as its will asks, whatever
            // made them (amended 30 November 2026): the grade alone says
            // whether the water near it weighs.
            (l.grove || l.place != home) && l.lived() >= days
        })
        .filter_map(|l| {
            let (old, new) = season_grades(notes, (l.place, l.grove), home, sides, walk)?;
            let side = if l.grove { sides.1 } else { sides.0 };
            let there = place_centre(l.place, side);
            // A place must beat the home by the margin once the move is
            // repaid (D56, amended 24 November 2026), and what it
            // remembers of the place weighs (D59, amended 30 November
            // 2026): a camp it fell ill at as its beliefs accuse.
            let net = new
                - old
                - move_cost(world, rules, mind, (mind.ways.home, there))
                - acting::there_weight(world, rules, memory, mind, there);
            Some((net, new - old, l))
        })
        .max_by_key(|(net, _, l)| (*net, !l.grove, l.lived(), std::cmp::Reverse(l.place)))
        .filter(|(net, ..)| *net > MARGIN_PERMILLE)?;
    let (_, gain, best) = ranked;
    let side = if best.grove { sides.1 } else { sides.0 };
    let centre = place_centre(best.place, side);
    let map = world.map();
    (0..=side / 2)
        .flat_map(|r| ring(centre, r))
        .find(|&at| map.is_passable(at))
        .map(|at| Candidate {
            at,
            gain,
            surprise_max: best.surprise_max,
        })
}

/// How far `body` walks in a day of the season, in tiles (D56, amended
/// 24 November 2026): its pace on the reference ground through the hours
/// of light. What "within a day" means to it.
fn day_walk_tiles(world: &World, rules: &Content, body: &Body) -> i64 {
    let reference = rules.movement.walk_speed_cm_per_s;
    i64::try_from(light_walk(world, rules, body, reference)).unwrap_or(i64::MAX)
}

/// How far `body` walks through the season's hours of light at its pace
/// on a ground of `speed_cm` per second (the reference ground's when it
/// cannot be walked), in tiles.
fn light_walk(world: &World, rules: &Content, body: &Body, speed_cm: u32) -> u64 {
    let speed_cm = if speed_cm > 0 {
        speed_cm
    } else {
        rules.movement.walk_speed_cm_per_s
    };
    let speed_cm = paced_cm(rules, body, speed_cm);
    let light = u64::from(world.calendar().seconds_per_day())
        * u64::from(rules.needs.night_from_percent.get(world.time().season))
        / 100;
    speed_cm * light / 100
}

/// How fast `body` walks at its pace on a ground of `speed_cm` per
/// second, in centimetres a second: the brain's one clock of a walk, read
/// as tiles in game minutes ([`minutes_tiles`]: the point of no return,
/// the choice away from the camp) or as game minutes a tile
/// ([`tile_umin`]: the mind's own, [`Mind::walk_milliminutes`]).
fn paced_cm(rules: &Content, body: &Body, speed_cm: u32) -> u64 {
    let pace = u64::from(body.condition().pace_percent(&rules.needs));
    u64::from(speed_cm) * pace / 100
}

/// The tiles walked at `speed_cm` per second in `minutes` game minutes, a
/// game minute being a 1,440th of the game day.
fn minutes_tiles(world: &World, speed_cm: u64, minutes: u32) -> u64 {
    let seconds = u64::from(minutes) * u64::from(world.calendar().seconds_per_day()) / 1_440;
    speed_cm * seconds / 100
}

/// What a tile walked at `speed_cm` per second takes, in millionths of a
/// game minute, a game minute being a 1,440th of the game day (11.25
/// seconds of the calendar v1's 16,200-second day, some 16 tiles on the
/// reference ground).
fn tile_umin(world: &World, speed_cm: u64) -> u64 {
    let per_day = u64::from(world.calendar().seconds_per_day()).max(1);
    144_000_000_000 / speed_cm.max(1).saturating_mul(per_day)
}

/// [`tile_umin`] at the reference ground's 1.43 m/s and the calendar v1's
/// 16,200-second day: a mind's until it is adopted into a world.
const REFERENCE_TILE_UMIN: u64 = 62_160;

/// Whether `to` lies farther from `at` than `body` walks in a day.
fn beyond_a_day(world: &World, rules: &Content, body: &Body, at: Pos, to: Pos) -> bool {
    let day = day_walk_tiles(world, rules, body);
    far(at, to) > day.saturating_mul(day)
}

/// `mind` sets off to live at `to` (D56, amended 24 November 2026): a
/// goal held while the walk is beyond a day, with the load it carries.
fn set_goal(world: &World, rules: &Content, id: BodyId, mind: &mut Mind, to: Pos) -> Option<News> {
    let body = world.body(id)?;
    if !beyond_a_day(world, rules, body, body.pos(), to) {
        return None;
    }
    let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
    let load_kj = carried_kj(world, rules, id);
    mind.goal = Some(HeldGoal {
        to: GoalTo::Home(to),
        day,
        load_kj,
    });
    Some(News::GoalSet {
        body: id,
        to: GoalTo::Home(to),
        tiles: u32::try_from(far(body.pos(), to).isqrt()).unwrap_or(u32::MAX),
        load_kj,
        at: world.tick().0,
    })
}

/// `id` goes back to its home given up (D50, D56, amended 30 November
/// 2026): beyond a day's walk, the way back is a journey with a goal, as
/// the move out was ([`set_goal`]). Before, the home went back at once
/// with no goal, and a body far away asked the same walk morning after
/// morning.
fn go_back(world: &World, rules: &Content, id: BodyId, mind: &mut Mind) -> Option<News> {
    let home = mind.ways.home;
    if mind.goal.is_some_and(|g| g.to == GoalTo::Home(home)) {
        return None;
    }
    set_goal(world, rules, id, mind, home)
}

/// Whether the goal `mind` holds ends now (D56, amended 24 November
/// 2026), and how: it got there, or the body says stop: half its
/// starting load gone, hungry with nothing to eat on it, thirsty with no
/// water it knows within a day's walk. Its aim no longer its home drops
/// it. Nothing counts the days.
fn goal_ends(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
    (thirsty, hungry): (bool, bool),
) -> Option<GoalEnd> {
    let goal = mind.goal?;
    let GoalTo::Home(to) = goal.to;
    if mind.ways.home != to {
        return Some(GoalEnd::Dropped);
    }
    if within(here, to, HOME_TILES) {
        return Some(GoalEnd::Arrived);
    }
    if goal.load_kj > 0 && carried_kj(world, rules, id).saturating_mul(2) < goal.load_kj {
        return Some(GoalEnd::Load);
    }
    if hungry && carried_food(world, rules, id).is_none() {
        return Some(GoalEnd::Hunger);
    }
    if thirsty && water_by(world.map(), here).is_none() {
        let day = day_walk_tiles(world, rules, body);
        let reach = day.saturating_mul(day);
        if !mind.water.values().any(|w| far(w.stand, here) <= reach) {
            return Some(GoalEnd::Thirst);
        }
    }
    None
}

/// The goal `mind` holds ends (D56, amended 24 November 2026). When the
/// body said stop on its way to a new home, the move is given up as a
/// trial is: its home goes back, its will learns it, and its credit in
/// the caller it followed wears. It comes back.
fn end_goal(
    rules: &Content,
    (id, now, day): (BodyId, u64, u32),
    mind: &mut Mind,
    end: GoalEnd,
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    let Some(goal) = mind.goal.take() else {
        return;
    };
    news.push(News::GoalEnded {
        body: id,
        to: goal.to,
        end,
        set_day: goal.day,
        at: now,
    });
    if mind.doing == Doing::Home {
        mind.doing = Doing::Nothing;
    }
    if !matches!(end, GoalEnd::Load | GoalEnd::Hunger | GoalEnd::Thirst) {
        return;
    }
    let GoalTo::Home(to) = goal.to;
    let Some(trial) = mind
        .trial
        .filter(|t| t.way == Way::Home && mind.ways.home == to)
    else {
        return;
    };
    trial.way.copy(&mut mind.ways, &trial.before);
    mind.trial = None;
    mind.learn_will(rules, false);
    if let Some(caller) = trial.caller {
        let rep = &rules.needs.reputation;
        let wear = -i32::try_from(rep.wear).unwrap_or(0);
        mind.believe(
            (id, id),
            (activity_index("live"), caller),
            wear,
            (memory, rep, day),
        );
    }
    news.push(News::Tried {
        body: id,
        way: Way::Home,
        kept: false,
        heard_days: trial.heard.days,
        heard_nights: trial.heard.nights,
        grades: None,
        lost: 0,
        turned: false,
        at: now,
    });
}

/// A move at its turn, by day (D56, amended 24 November 2026): one who
/// called it, joined it, or is the child of one who did, walks to the
/// new home today, behind its caller in a group ([`follow_or_wait`]);
/// one holding the goal walks there day after day. There, it lives its
/// day as anyone. [`Turn::Go`]: no move, or there.
fn move_turn(
    world: &World,
    rules: &Content,
    groups: &mut BTreeMap<BodyId, Group>,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    (now, news): (u64, &mut Vec<News>),
) -> Turn {
    let plan = plan_today(world, mind).filter(|p| p.moving);
    let leader = plan.and_then(|p| p.leader);
    let group = leader.and_then(|l| groups.get(&l));
    let group_to = group.and_then(|g| g.moves);
    let behind = group.is_some_and(|g| g.moves.is_some() && g.ended.is_none() && !g.home);
    let to = match (plan, group_to, mind.goal) {
        (Some(_), Some(to), _) => to,
        (Some(_), None, _) => mind.ways.home,
        (None, _, Some(goal)) => {
            let GoalTo::Home(to) = goal.to;
            to
        }
        (None, _, None) => return Turn::Go,
    };
    if within(here, to, HOME_TILES) {
        if plan.is_some() {
            plan_done(mind);
            if let Some(g) = leader.and_then(|l| groups.get_mut(&l)) {
                g.arrived.entry(id).or_insert(now);
                if g.members[0] == id {
                    g.home = true;
                }
            }
        }
        if mind.doing == Doing::Home {
            mind.doing = Doing::Nothing;
        }
        return Turn::Go;
    }
    // The way it walked between this home and the home it left (amended
    // 30 November 2026): walked as the way it came, from its start.
    let by_way = to == mind.ways.home && mind.home_ways.remembered;
    let target = if mind.doing == Doing::Home && mind.stopped {
        // Stopped short of it: by its way, point by point; with none,
        // it waits for the next change, as one stopped short of its camp
        // does.
        let Some(p) = by_way.then(|| way_back(mind, to)).flatten() else {
            home_walk_stopped(world, (id, here, to), mind, news);
            mind.doing = Doing::Nothing;
            return Turn::Decide(None);
        };
        p
    } else {
        let walking = world.body(id).is_some_and(Body::is_walking);
        if !behind && mind.doing == Doing::Home && walking {
            return Turn::Decide(None);
        }
        if mind.doing == Doing::Home {
            // On its way: where it walks now.
            mind.back_to.filter(|_| by_way).unwrap_or(to)
        } else if !by_way {
            mind.back_to = None;
            to
        } else {
            let (p, set) = set_off(mind, to);
            if set {
                way_remembered(world, (id, here, to), news);
            }
            p
        }
    };
    mind.doing = Doing::Home;
    let d = Decision {
        intention: Intention::MoveTo { body: id, target },
        why: Why::Home,
    };
    if behind {
        return Turn::Decide(follow_or_wait(world, rules, groups, id, mind, Some(d), now));
    }
    Turn::Decide(Some(d))
}

/// The tiles at `r` from `centre` on each axis, row by row.
fn ring(centre: Pos, r: i32) -> Vec<Pos> {
    let mut tiles = Vec::new();
    for dy in -r..=r {
        for dx in -r..=r {
            if dx.abs() == r || dy.abs() == r {
                tiles.push(Pos::new(centre.x + dx, centre.y + dy));
            }
        }
    }
    tiles
}

/// Which of the eight [`DIRECTIONS`] `(dx, dy)` points to: by the signs,
/// a diagonal when the lesser leg is at least half the greater.
fn octant(dx: i32, dy: i32) -> usize {
    let (ax, ay) = (i64::from(dx).abs(), i64::from(dy).abs());
    let diagonal = ax.min(ay) * 2 >= ax.max(ay);
    let (sx, sy) = (dx.signum(), dy.signum());
    let (ux, uy) = if diagonal {
        (sx, sy)
    } else if ax >= ay {
        (sx, 0)
    } else {
        (0, sy)
    };
    DIRECTIONS
        .iter()
        .position(|&d| d == (ux, uy))
        .expect("one of eight")
}

/// `SplitMix64`'s finaliser: a seed spread over 64 bits.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gauge;
    use crate::time::Calendar;

    fn rules() -> Content {
        Content::sample()
    }

    /// A field `side` tiles of grass, the camp at (5, 5), a river down
    /// column `river` (none when it is off the map), one body at `at`.
    fn field(side: u32, river: i32, at: Pos) -> World {
        let mut map = Map::filled(side, side, Terrain::Grass).with_camp(5, 5);
        for y in 0..i32::try_from(side).unwrap() {
            map.set(Pos::new(river, y), Terrain::Water);
        }
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        world.spawn_body(at);
        world
    }

    #[test]
    fn in_the_dark_a_body_strays_unless_it_sees_its_camp() {
        // 1 December 2026: on a moonless night, 400 tiles from its camp
        // across open grass, it aims 10 % of the walk off; across a wood,
        // the whole walk off; its camp seen, straight at it.
        let mut rules = rules();
        rules.movement.light = Some(crate::content::Light::placeholders());
        let mut map = Map::filled(1300, 1000, Terrain::Grass);
        let mut world = World::empty(Calendar::new(1, 2400).unwrap(), map.clone());
        let mut events = Vec::new();
        let midnight = 24 * u64::from(rules.needs.night_from_percent.get(world.time().season));
        world.advance(midnight + (2400 - midnight) / 2, &rules, &mut events);
        let (camp, here) = (Pos::new(500, 500), Pos::new(900, 500));
        assert!(too_dark(&world, &rules, here));
        let id = BodyId(9);
        let mut mind = Mind::new(camp);
        let aim = in_the_dark(&world, &rules, (id, here, camp, camp), &mut mind);
        let off = far(aim, camp).isqrt();
        assert!((35..=45).contains(&off), "open: {off} tiles off");
        // The stray holds for the rest of the dark.
        let again = in_the_dark(&world, &rules, (id, here, camp, camp), &mut mind);
        assert_eq!(aim, again);
        // Where its stray would take it off the land, it comes to the
        // last ground on the line (B4): a band of grass 40 tiles wide.
        let band = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(600, 40, Terrain::Grass),
        );
        let mut band = band;
        band.advance(midnight + (2400 - midnight) / 2, &rules, &mut events);
        let mut mind = Mind::new(Pos::new(5, 20));
        let aim = in_the_dark(
            &band,
            &rules,
            (id, Pos::new(405, 20), Pos::new(5, 20), Pos::new(5, 20)),
            &mut mind,
        );
        assert!(band.map().get(aim).is_some(), "off the land: {aim:?}");
        // Across a wood: lost.
        for x in 550..900 {
            for y in 0..1000 {
                map.set(Pos::new(x, y), Terrain::Forest);
            }
        }
        let mut woods = World::empty(Calendar::new(1, 2400).unwrap(), map);
        woods.advance(midnight + (2400 - midnight) / 2, &rules, &mut events);
        let mut mind = Mind::new(camp);
        let aim = in_the_dark(&woods, &rules, (id, here, camp, camp), &mut mind);
        assert!(far(aim, camp).isqrt() > 250, "woods: {aim:?}");
        // Its camp seen, some ten tiles off under the stars: straight at it.
        let mut mind = Mind::new(camp);
        let near = Pos::new(510, 500);
        assert_eq!(
            in_the_dark(&world, &rules, (id, near, camp, camp), &mut mind),
            camp
        );
        // In the light: the goal itself.
        let mut day = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(800, 200, Terrain::Grass),
        );
        day.advance(600, &rules, &mut events);
        let mut mind = Mind::new(camp);
        assert_eq!(
            in_the_dark(&day, &rules, (id, here, camp, camp), &mut mind),
            camp
        );
        assert_eq!(sin_cos_permille(0), (0, 1000));
        assert_eq!(sin_cos_permille(90), (1000, 0));
        assert_eq!(sin_cos_permille(225), (-707, -707));
    }

    #[test]
    fn walking_home_in_the_dark_it_comes_where_it_thought_its_camp_was_and_is_lost() {
        // The brain audit of 1 December 2026 (B2): a walk set straight for
        // its camp, ended where its stray took it, its camp not seen there:
        // lost, it lies down till the light, not "stopped, nothing seen".
        let mut rules = rules();
        rules.movement.light = Some(crate::content::Light::placeholders());
        // Lost in the dark is learnt (1 December 2026).
        rules.needs.learning = Some(crate::content::Learning::placeholders());
        rules.needs.problems = crate::content::Problems::placeholders();
        // Neither thirsty nor hungry: its night alone.
        (rules.needs.thirst_per_day, rules.needs.hunger_per_day) = (0, 0);
        let mut world = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(1300, 1000, Terrain::Grass),
        );
        let (camp, here) = (Pos::new(500, 500), Pos::new(860, 520));
        let id = world.spawn_body(here);
        let mut events = Vec::new();
        let midnight = 24 * u64::from(rules.needs.night_from_percent.get(world.time().season));
        world.advance(midnight + (2400 - midnight) / 2, &rules, &mut events);
        assert!(too_dark(&world, &rules, here));
        let mut brains = piloted_with(&world, &rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.ways.home = camp;
        mind.trail.clear();
        (mind.doing, mind.stopped, mind.back_to, mind.blocked) = (Doing::Home, true, None, None);
        let (mut bearers, mut shores) = (Placed::new(), Lru::new(BEARER_CHUNKS));
        let mut food = food_now(&world, &rules);
        let (mut memory, mut news) = (Store::new(), Vec::new());
        let mut land = Land {
            groups: &mut BTreeMap::new(),
            bearers: &mut bearers,
            shores: &mut shores,
            food: &mut food,
            memory: &mut memory,
            news: &mut news,
            reserves: &mut pooling::Reserves::default(),
        };
        let decision = decide(&world, &rules, &mut land, id, mind, 7);
        assert!(
            news.iter().any(|n| matches!(n, News::LostInTheDark { .. })),
            "{news:?} {decision:?} {:?}",
            mind.slot
        );
        assert!(
            !news
                .iter()
                .any(|n| matches!(n, News::HomeWalkStopped { .. }))
        );
        assert!(matches!(
            decision.map(|d| d.intention),
            Some(Intention::Sleep { .. }) | None
        ));
        // Lost, it keeps a mark and an episode of its walk home: set off
        // in the dark (it saw no set-off of its own today: as it finds
        // the sky now), alone, near nobody (1 December 2026).
        let kind = rules.needs.problems.kind_of("lost_dark").unwrap();
        assert!(mind.problems.iter().any(|p| p.kind == kind));
        let queue = mind.learner.queue(kind).expect("an episode");
        let Some(Record::Episode { clues, body, .. }) = memory.get(queue.episodes[0].0.record)
        else {
            panic!("an episode");
        };
        assert_eq!(*body, id);
        assert!(clues.contains(&memory::Clue::SetOffLight(3)), "{clues:?}");
        assert!(clues.contains(&memory::Clue::Alone));
        assert!(news.iter().any(|n| matches!(
            n,
            News::LostInTheDark {
                light: 3,
                holds: false,
                ..
            }
        )));
    }

    /// Runs `ticks` ticks with the brain piloting every body: each tick's
    /// events go to the brain, its decisions are queued for the next.
    /// Gives back every event and every decision.
    fn run(
        world: &mut World,
        brains: &mut Brains,
        ticks: u64,
    ) -> (Vec<Event>, Vec<(BodyId, Decision)>) {
        let rules = rules();
        let (mut all, mut decided) = (Vec::new(), Vec::new());
        let mut events = Vec::new();
        for _ in 0..ticks {
            events.clear();
            world.step(&rules, &mut events);
            for (body, decision) in brains.think(world, &rules, &events) {
                world.queue(decision.intention.clone());
                decided.push((body, decision));
            }
            all.extend(events.iter().cloned());
        }
        (all, decided)
    }

    /// `look` with nothing placed or found beforehand.
    fn look_alone(world: &World, rules: &Content, at: Pos, mind: &mut Mind) {
        let (mut bearers, mut shores) = (Placed::new(), Lru::new(BEARER_CHUNKS));
        let mut food = food_now(world, rules);
        let (mut memory, mut news) = (Store::new(), Vec::new());
        let mut land = Land {
            groups: &mut BTreeMap::new(),
            bearers: &mut bearers,
            shores: &mut shores,
            food: &mut food,
            memory: &mut memory,
            news: &mut news,
            reserves: &mut pooling::Reserves::default(),
        };
        look(world, rules, BodyId(1), at, mind, &mut land);
    }

    /// `decide` with nothing placed beforehand, what each kind bears now.
    fn decide_alone(
        world: &World,
        rules: &Content,
        id: BodyId,
        mind: &mut Mind,
    ) -> Option<Decision> {
        let (mut bearers, mut shores) = (Placed::new(), Lru::new(BEARER_CHUNKS));
        let mut food = food_now(world, rules);
        let (mut memory, mut news) = (Store::new(), Vec::new());
        let mut land = Land {
            groups: &mut BTreeMap::new(),
            bearers: &mut bearers,
            shores: &mut shores,
            food: &mut food,
            memory: &mut memory,
            news: &mut news,
            reserves: &mut pooling::Reserves::default(),
        };
        decide(world, rules, &mut land, id, mind, 7)
    }

    /// A place known to hold `count` of `kind`, all seen holding food,
    /// the fullest giving what an hour of a full one gives.
    fn place_with(food: &Food, kind: u16, count: u16) -> Place {
        Place {
            kinds: vec![Seen {
                kind,
                plants: count,
                holding: count,
                best_kj: food
                    .now(kind)
                    .map_or(food.best_kj[usize::from(kind)], |b| b.kj),
            }],
            spent: Vec::new(),
            not_before: None,
            access: None,
            looked_day: None,
            rumour_kj: 0,
            barred: None,
            stood: None,
            passage: None,
        }
    }

    /// What each kind bears at `world`'s tick.
    fn food_now(world: &World, rules: &Content) -> Food {
        let mut food = Food::default();
        food.refresh(world, rules);
        food
    }

    fn thirst(world: &mut World, points: u32) {
        world.bodies[0].condition.thirst = Gauge::at(points);
    }

    fn piloted(world: &World) -> Brains {
        let mut brains = Brains::new(7);
        let rules = rules();
        for body in world.bodies() {
            brains.adopt(world, &rules, body.id());
        }
        brains
    }

    /// Runs the valley `world` for `ticks` ticks, the brain piloting.
    fn run_valley(
        world: &mut World,
        rules: &Content,
        brains: &mut Brains,
        ticks: u64,
    ) -> (Vec<Event>, Vec<(BodyId, Decision)>) {
        let (mut all, mut decided) = (Vec::new(), Vec::new());
        let mut events = Vec::new();
        for _ in 0..ticks {
            events.clear();
            world.step(rules, &mut events);
            for (body, decision) in brains.think(world, rules, &events) {
                world.queue(decision.intention.clone());
                decided.push((body, decision));
            }
            all.extend(events.iter().cloned());
        }
        (all, decided)
    }

    /// The valley at midday of day 28, blackberries ripe, and a body
    /// born beside a bramble, with `hunger`, piloted.
    fn by_a_ripe_bramble(hunger: u32) -> (World, Content, BodyId, Brains) {
        use crate::crops::tests::{body_by, run_to, valley_with};
        let (mut world, rules, _, bramble) = valley_with("bramble");
        run_to(&mut world, &rules, 28);
        let id = body_by(&mut world, &bramble);
        let body = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
        // Its reserve short of `hunger` points' worth: as hungry.
        body.condition.deficit_j =
            u64::from(hunger) * u64::from(rules.needs.kj_per_hunger_point) * 1000;
        body.condition.hunger = Gauge::at(hunger);
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, id);
        near_sighted(&mut brains, id);
        (world, rules, id, brains)
    }

    /// Makes `id` weigh nearness hard (a plant's worth halved at a tile):
    /// the bramble beside it stays its choice, while the valley holds
    /// richer plants a short walk away that the default way (halved at 32
    /// tiles, [`worth_is_halved_at_half_an_hour_of_walk_not_at_its_square`]) would
    /// send it to. The tests on the bramble are about hunger, stores and
    /// night, not about the choice of plant.
    fn near_sighted(brains: &mut Brains, id: BodyId) {
        let mind = brains.minds.get_mut(&id).unwrap();
        // Halved at a walk of a game minute, a tile taking a game minute.
        mind.ways.worth_half_minutes = 1;
        mind.tile_umin = 1_000_000;
    }

    #[test]
    fn a_hungry_body_gathers_the_ripe_bramble_beside_it_and_eats() {
        let (mut world, rules, id, mut brains) = by_a_ripe_bramble(60);
        let (events, decided) = run_valley(&mut world, &rules, &mut brains, 30);
        assert!(
            matches!(
                decided[0].1,
                Decision { intention: Intention::Gather { ref gives, .. }, why: Why::Hunger }
                    if gives == "blackberries"
            ),
            "it gathers first: {:?}",
            decided[0]
        );
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::WorkStopped { body, grams, .. }
                if *body == id && *grams > 0)),
            "it picked some"
        );
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::BodyAte { body, .. } if *body == id)),
            "then ate what it carries: {decided:?}"
        );
    }

    #[test]
    fn by_day_carrying_little_it_gathers_a_store() {
        let (mut world, rules, id, mut brains) = by_a_ripe_bramble(0);
        assert_eq!(carried_kj(&world, &rules, id), 0);
        let (_, decided) = run_valley(&mut world, &rules, &mut brains, 30);
        assert!(
            matches!(
                decided[0].1,
                Decision {
                    intention: Intention::Gather { .. },
                    why: Why::Gather
                }
            ),
            "{:?}",
            decided[0]
        );
        assert!(
            carried_kj(&world, &rules, id) > 0,
            "it carries what it picked"
        );
    }

    #[test]
    fn it_does_not_ask_a_plant_holding_nothing_and_a_refused_gather_waits_an_hour() {
        use crate::Refusal;
        use crate::crops::tests::{body_by, run_to, valley_with};
        let (mut world, rules, chunk, bramble) = valley_with("bramble");
        // Day 21: the blackberries still ripen. Picked bare, the bramble
        // has nothing ripe, yet it is not spent: more comes. (Picked well
        // past bare: on this short calendar a tick ripens grams, on the
        // game's a dandelion ripens a gram in some minutes.)
        run_to(&mut world, &rules, 21);
        let crop = rules
            .crops
            .iter()
            .find(|c| c.gives == "blackberries")
            .unwrap();
        assert!(crops::ripening(crop, world.calendar(), world.tick()));
        let year = world.ripe_on(chunk, &bramble)[0].year;
        world.record_pick(chunk, bramble.source, "blackberries", year, 1_000_000);
        assert_eq!(world.ripe_on(chunk, &bramble), []);
        let id = body_by(&mut world, &bramble);
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, id);
        near_sighted(&mut brains, id);
        let ticks = hour(&world);
        let (events, decided) = run_valley(&mut world, &rules, &mut brains, ticks);
        let asked = |d: &Decision| matches!(&d.intention, Intention::Gather { source, .. } if *source == bramble.source);
        // Since 21 November 2026 it reads what is left on a plant before
        // walking to it: a bare one is not asked, so nothing is refused.
        assert!(
            !decided.iter().any(|(_, d)| asked(d)),
            "not asked while it holds nothing: {decided:?}"
        );
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::GatherRefused { .. })),
            "nothing to refuse"
        );
        let side = place_side(&rules);
        let place = &brains.mind(id).unwrap().places[&place_of(bramble.at.tile(), side)];
        assert!(
            place.spent.is_empty(),
            "the place is not spent: more comes, it comes back to it"
        );
        // A gather the world refuses all the same (a load full as it
        // began, a crumb picked by another just before): not asked again
        // before a later hour.
        let mind = brains.minds.get_mut(&id).unwrap();
        let key = (chunk, bramble.source);
        mind.doing = Doing::Gathering(Aim {
            key,
            at: bramble.at,
            kind: brains.food.numbers["bramble"],
        });
        let refused = Event::GatherRefused {
            body: id,
            gives: "blackberries".to_owned(),
            reason: Refusal::NothingRipe,
        };
        brains.notice(&[refused], &world, &rules);
        let mind = brains.mind(id).unwrap();
        assert!(mind.left_alone[&key] > world.tick().0);
        // A few are held at most: the soonest free forgotten first.
        let mut mind = mind.clone();
        for i in 0..LEFT_ALONE {
            let key = (
                chunk,
                Source::Plant(crate::crops::PlantKey {
                    x_mm: u16::try_from(i).unwrap(),
                    y_mm: 1,
                }),
            );
            mind.leave_alone(key, 1_000_000 + u64::try_from(i).unwrap());
        }
        assert_eq!(mind.left_alone.len(), LEFT_ALONE);
        assert!(
            !mind.left_alone.contains_key(&key),
            "the bramble, soonest free, went"
        );
    }

    #[test]
    fn it_leaves_a_plant_holding_crumbs_and_ranks_the_rest_by_what_is_left() {
        // An hour of a full dandelion gives 1,500 g; ten minutes, 250 g.
        assert_eq!(kj_of_an_hour(2850, 1500, 249), None, "crumbs");
        assert_eq!(kj_of_an_hour(2850, 1500, 250), Some(475), "ten minutes");
        assert_eq!(kj_of_an_hour(2850, 1500, 750), Some(1425), "half an hour");
        assert_eq!(
            kj_of_an_hour(2850, 1500, 9000),
            Some(2850),
            "an hour at most"
        );
        // Standing at the bramble's place, it picks the plant there worth
        // most by what is left on it; picked down to crumbs, that one is
        // left alone for the next; all bare, the place is spent for the
        // year (the blackberries ripe, nothing more comes).
        let (mut world, rules, id, mut brains) = by_a_ripe_bramble(0);
        let here = world.body(id).unwrap().pos();
        let side = place_side(&rules);
        let key = place_of(here, side);
        let food = food_now(&world, &rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.places
            .insert(key, place_with(&food, food.numbers["bramble"], 1));
        let mut picked = Vec::new();
        while let Some((target, _)) = pick_in_place(
            &world,
            &rules,
            &food,
            &mut brains.bearers,
            mind,
            &[],
            key,
            here,
            0,
        ) {
            assert!(
                !picked.contains(&target.aim.key),
                "picked bare, a plant is left alone: {picked:?}"
            );
            assert!(at_place(target.aim.at.tile(), key, side));
            let (year, left) = world
                .ripe_of_crop(
                    target.aim.key.0,
                    target.aim.key.1,
                    target.aim.at,
                    food.now(target.aim.kind).unwrap().crop,
                )
                .unwrap();
            world.record_pick(target.aim.key.0, target.aim.key.1, target.gives, year, left);
            picked.push(target.aim.key);
            assert!(picked.len() < 1000);
        }
        assert!(
            !picked.is_empty(),
            "it picked the place's plants one by one"
        );
        let place = &mind.places[&key];
        let bramble = food.numbers["bramble"];
        assert!(
            place.is_spent(bramble, food.now(bramble).unwrap().year),
            "all bare: spent for the year, {place:?}"
        );
        assert!(
            place_to_gather(&world, here, mind, 0, side, None).map(|p| p.0) != Some(key),
            "not chosen again this year"
        );
    }

    #[test]
    fn a_patch_sums_what_every_plant_of_its_kind_within_reach_holds() {
        // Plants drawn over a field across zero, of three kinds, some
        // bare, some worth a step alone, some huge: each patch is the
        // sum read plant by plant.
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut draw = |n: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % n
        };
        let plants: Vec<Patched> = (0..400)
            .map(|_| {
                let x = i32::try_from(draw(60)).unwrap() - 30;
                let y = i32::try_from(draw(60)).unwrap() - 30;
                let kind = u16::try_from(draw(3)).unwrap();
                let left_g = match draw(10) {
                    0 => 0,
                    1 => u32::MAX / 3,
                    _ => u32::try_from(draw(500)).unwrap(),
                };
                Patched {
                    tile: Pos::new(x, y),
                    kind,
                    left_g,
                    alone: draw(4) == 0,
                }
            })
            .collect();
        for reach in [1, 3, 4, 7] {
            let read: Vec<u32> = plants
                .iter()
                .map(|p| {
                    if p.alone {
                        return 0;
                    }
                    plants
                        .iter()
                        .filter(|o| {
                            o.kind == p.kind
                                && o.left_g > 0
                                && (o.tile.x - p.tile.x).abs() <= reach
                                && (o.tile.y - p.tile.y).abs() <= reach
                        })
                        .fold(0u32, |g, o| g.saturating_add(o.left_g))
                })
                .collect();
            assert_eq!(patch_grams(&plants, reach), read, "reach {reach}");
        }
    }

    #[test]
    fn a_patch_sums_the_plants_of_its_kind_around_each_small_one() {
        let plant = |x: i32, y: i32, kind: u16, left_g: u32, alone: bool| Patched {
            tile: Pos::new(x, y),
            kind,
            left_g,
            alone,
        };
        let plants = [
            plant(10, 10, 1, 30, false),
            plant(14, 6, 1, 40, false),   // 4 tiles off on each axis: in
            plant(15, 10, 1, 50, false),  // 5 tiles off: out (in the 2nd's)
            plant(11, 11, 2, 900, false), // another kind: out
            plant(-3, -3, 1, 20, false),
            plant(-6, -1, 1, 25, false), // across zero, 3 and 2 tiles off
            plant(9, 9, 1, 700, true),   // worth a step alone: summed in
        ];
        assert_eq!(
            patch_grams(&plants, 4),
            [
                30 + 40 + 700,
                40 + 30 + 50,
                50 + 40,
                900,
                20 + 25,
                25 + 20,
                0
            ],
            "each small plant's patch, itself counted; one worth a step alone is weighed alone"
        );
        // The floor is the patch's: a small plant passes with its patch,
        // one passing alone is weighed alone.
        let bears = Bears {
            crop: 0,
            year: 1,
            kj: 2850,
        };
        let rules = crate::crops::tests::content();
        let per_hour = rules.crops[0].per_hour_g;
        let floor = per_hour * GATHER_MIN_MINUTES / 60;
        assert_eq!(kj_with_patch(&rules, bears, None, floor - 1), None);
        assert_eq!(
            kj_with_patch(&rules, bears, None, floor),
            kj_of_an_hour(2850, per_hour, floor)
        );
        assert_eq!(kj_with_patch(&rules, bears, Some(7), per_hour), Some(7));
    }

    /// The valley at the world's richness 1.0 on day 3 of its first
    /// spring, a body hungry by its first nettle, piloted, the patches
    /// `patch_tiles` tiles wide. A nettle holds some 50 g then, under the
    /// 250 g of ten minutes' work; the nettles grow in clumps.
    fn by_a_nettle(patch_tiles: u32) -> (World, Content, BodyId, Brains) {
        use crate::crops::tests::{body_by, calendar, content, run_to};
        let mut rules = content();
        for crop in &mut rules.crops {
            crop.richness_permille = Some(1000);
        }
        rules.needs.thought.patch_tiles = patch_tiles;
        // Untired (D61): the patch's rule alone, no pause between plants.
        rules.needs.tiredness = None;
        let mut world = World::with_valley(calendar(), &rules, 256);
        let nettle = (0..8)
            .flat_map(|y| (0..8).map(move |x| ChunkPos::new(x, y)))
            .find_map(|c| {
                world
                    .bearers_in(c)
                    .iter()
                    .find(|b| &*b.kind == "nettle")
                    .cloned()
            })
            .expect("a nettle in the valley");
        run_to(&mut world, &rules, 3);
        let id = body_by(&mut world, &nettle);
        let body = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
        body.condition.deficit_j = 60 * u64::from(rules.needs.kj_per_hunger_point) * 1000;
        body.condition.hunger = Gauge::at(60);
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, id);
        near_sighted(&mut brains, id);
        (world, rules, id, brains)
    }

    #[test]
    fn a_patch_of_small_plants_passes_the_floor_where_one_alone_does_not() {
        // Standing at its first nettle's place, what it sees of the
        // nettles there: how many hold food worth a step, and what an
        // hour of the best gives.
        let nettles = |patch_tiles: u32| {
            let (world, rules, id, mut brains) = by_a_nettle(patch_tiles);
            let here = world.body(id).unwrap().pos();
            let key = place_of(here, place_side(&rules));
            let food = food_now(&world, &rules);
            let nettle = food.numbers["nettle"];
            let mind = brains.minds.get_mut(&id).unwrap();
            mind.places.insert(key, place_with(&food, nettle, 1));
            pick_in_place(
                &world,
                &rules,
                &food,
                &mut brains.bearers,
                mind,
                &[],
                key,
                here,
                0,
            );
            let seen = mind.places[&key]
                .kinds
                .iter()
                .find(|k| k.kind == nettle)
                .copied()
                .expect("the nettles seen");
            (seen.holding, seen.best_kj)
        };
        assert_eq!(nettles(0), (0, 0), "each nettle alone: none worth a step");
        let (holding, best_kj) = nettles(4);
        assert!(
            holding >= 2 && best_kj > 0,
            "the patch holds ten minutes of work: {holding} nettles, {best_kj} kJ an hour"
        );
    }

    #[test]
    fn a_body_picks_a_patch_plant_after_plant_in_one_go() {
        // A quarter of a day by the nettles: the plants it picked bare,
        // each holding less than ten minutes' work alone.
        let small_picked = |patch_tiles: u32| {
            let (mut world, rules, id, mut brains) = by_a_nettle(patch_tiles);
            let ticks = world.calendar().ticks_per_day() / 4;
            let (events, _) = run_valley(&mut world, &rules, &mut brains, ticks);
            events
                .iter()
                .filter_map(|e| match e {
                    Event::WorkStopped {
                        body,
                        gives,
                        grams,
                        why: crate::WorkEnd::Bare,
                    } if *body == id => {
                        let crop = rules.crops.iter().find(|c| c.gives == *gives)?;
                        let floor = crop.per_hour_g * GATHER_MIN_MINUTES / 60;
                        (*grams < floor).then(|| gives.clone())
                    }
                    _ => None,
                })
                .collect::<Vec<String>>()
        };
        assert_eq!(
            small_picked(0),
            Vec::<String>::new(),
            "each plant alone: no small one is worth a step"
        );
        let picked = small_picked(4);
        assert!(
            picked.len() >= 3,
            "small plants picked one after the other, each bare: {picked:?}"
        );
        assert!(
            picked.windows(2).any(|w| w[0] == w[1]),
            "two of the same patch in a row: {picked:?}"
        );
    }

    #[test]
    fn a_plant_worth_a_step_alone_is_chosen_as_before() {
        // The ripe bramble holds ten minutes' work alone: the patch changes
        // neither the plant chosen nor its worth.
        let choose = |patch_tiles: u32| {
            let (world, mut rules, id, mut brains) = by_a_ripe_bramble(0);
            rules.needs.thought.patch_tiles = patch_tiles;
            let here = world.body(id).unwrap().pos();
            let key = place_of(here, place_side(&rules));
            let food = food_now(&world, &rules);
            let mind = brains.minds.get_mut(&id).unwrap();
            mind.places
                .insert(key, place_with(&food, food.numbers["bramble"], 1));
            pick_in_place(
                &world,
                &rules,
                &food,
                &mut brains.bearers,
                mind,
                &[],
                key,
                here,
                0,
            )
            .map(|(target, worth)| (target.aim, target.gives.to_owned(), worth))
        };
        let before = choose(0).expect("the bramble");
        assert_eq!(choose(4), Some(before));
    }

    #[test]
    fn hungry_by_night_it_sleeps_unless_its_reserve_is_weak() {
        use crate::crops::tests::{body_by, run_to, valley_with};
        let night_by_the_bramble = |deficit_percent: u64| {
            let (mut world, rules, _, bramble) = valley_with("bramble");
            run_to(&mut world, &rules, 28);
            let mut events = Vec::new();
            for _ in 0..world.calendar().ticks_per_day() {
                events.clear();
                world.step(&rules, &mut events);
                if events.iter().any(|e| matches!(e, Event::NightFell { .. })) {
                    break;
                }
            }
            assert!(world.is_night(&rules), "night fell");
            let id = body_by(&mut world, &bramble);
            // The night it perceives is the dark, after the twilight (1
            // December 2026).
            let at = world.body(id).unwrap().pos();
            while !too_dark(&world, &rules, at) {
                events.clear();
                world.step(&rules, &mut events);
            }
            let body = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
            body.condition.deficit_j =
                body.condition.reserve_j(&rules.needs) * deficit_percent / 100;
            body.condition.hunger = Gauge::at(HUNGRY + 10);
            let mut brains = Brains::new(7);
            brains.adopt(&world, &rules, id);
            near_sighted(&mut brains, id);
            let ticks = hour(&world);
            let (_, decided) = run_valley(&mut world, &rules, &mut brains, ticks);
            decided
        };
        // Hungry with half its reserve left: it sleeps on it.
        let decided = night_by_the_bramble(50);
        assert!(
            !decided.iter().any(|(_, d)| d.why == Why::Hunger),
            "no gathering by night: {decided:?}"
        );
        assert!(
            decided.iter().any(|(_, d)| d.why == Why::Night),
            "it goes home or sleeps: {decided:?}"
        );
        // Weak, under a fifth of its reserve: it gathers the bramble by night.
        let decided = night_by_the_bramble(90);
        assert!(
            decided
                .iter()
                .any(|(_, d)| d.why == Why::Hunger
                    && matches!(d.intention, Intention::Gather { .. })),
            "weak, it gathers by night: {decided:?}"
        );
    }

    #[test]
    fn a_body_whose_load_is_full_does_not_choose_to_gather() {
        for hunger in [0, 60] {
            let (mut world, rules, id, mut brains) = by_a_ripe_bramble(hunger);
            let body = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
            body.load_g = body.capacity_g(&rules.movement);
            let (events, decided) = run_valley(&mut world, &rules, &mut brains, 30);
            assert!(
                !decided
                    .iter()
                    .any(|(_, d)| matches!(d.intention, Intention::Gather { .. })),
                "hunger {hunger}: {decided:?}"
            );
            assert!(
                !events
                    .iter()
                    .any(|e| matches!(e, Event::GatherRefused { .. })),
                "hunger {hunger}"
            );
        }
    }

    #[test]
    fn the_dawn_wakes_the_minds_one_after_the_other() {
        let mut world = field(64, 40, Pos::new(5, 5));
        for x in 6..12 {
            world.spawn_body(Pos::new(x, 6));
        }
        let rules = rules();
        let mut brains = piloted(&world);
        run(&mut world, &mut brains, 20);
        let thoughts = |b: &Brains| -> BTreeMap<BodyId, u64> {
            b.minds.iter().map(|(id, m)| (*id, m.thoughts)).collect()
        };
        let before = thoughts(&brains);
        let dawn = world.tick().0;
        let spread = WAKE_SPREAD_SECONDS * u64::from(world.calendar().ticks_per_second());
        brains.think(&world, &rules, &[Event::DayStarted { day: 2 }]);
        assert_eq!(thoughts(&brains), before, "none in the dawn's own tick");
        let mut woke: BTreeMap<BodyId, u64> = BTreeMap::new();
        let mut events = Vec::new();
        for _ in 0..spread {
            world.advance(1, &rules, &mut events);
            brains.think(&world, &rules, &[]);
            for (id, n) in thoughts(&brains) {
                if n > before[&id] {
                    woke.entry(id).or_insert(world.tick().0 - dawn);
                }
            }
        }
        for id in before.keys() {
            assert_eq!(
                woke.get(id),
                Some(&(u64::from(id.0) % spread)),
                "{id:?} thinks in its own tick"
            );
        }
    }

    #[test]
    fn new_land_is_placed_a_few_chunks_a_turn_and_learnt_whole() {
        use crate::crops::tests::{body_by, run_to, valley_with};
        let (mut world, mut rules, _, bramble) = valley_with("bramble");
        // Plants seen as far as the terrain's sight (60 on grass, 25
        // chunks): more than a turn places (D53's 30 tiles see nine).
        rules.needs.thought.plant_sight_tiles = 60;
        run_to(&mut world, &rules, 28);
        let id = body_by(&mut world, &bramble);
        let at = world.body(id).unwrap().pos();
        let mut brains = Brains::new(7);
        // Not adopted: nothing in sight placed beforehand.
        brains.minds.insert(id, Mind::new(world.map().camp()));
        let per_turn = usize::try_from(cold_chunks_at(&world, world.tick().0)).unwrap();
        assert!(per_turn > 0);
        brains.think(&world, &rules, &[]);
        assert_eq!(brains.bearers.chunks.len(), per_turn);
        let unseen = brains.minds[&id].unseen.len();
        assert!(unseen > 0, "the rest waits");
        let mut turns = 0;
        while !brains.minds[&id].unseen.is_empty() {
            brains.think(&world, &rules, &[]);
            turns += 1;
            assert!(brains.bearers.chunks.len() <= per_turn * (turns + 1));
        }
        assert_eq!(turns, unseen.div_ceil(per_turn));
        assert_eq!(brains.minds[&id].thoughts, 1, "learnt without a thought");
        // It knows what one look placing everything at once knows.
        let mut all = Placed::new();
        for chunk in brains.bearers.chunks.keys() {
            all.warm(&world, &brains.food, *chunk);
        }
        let mut whole = Mind::new(world.map().camp());
        let (mut shores, mut food) = (Lru::new(BEARER_CHUNKS), brains.food.clone());
        let (mut memory, mut news) = (Store::new(), Vec::new());
        let mut land = Land {
            groups: &mut BTreeMap::new(),
            bearers: &mut all,
            shores: &mut shores,
            food: &mut food,
            memory: &mut memory,
            news: &mut news,
            reserves: &mut pooling::Reserves::default(),
        };
        look(&world, &rules, id, at, &mut whole, &mut land);
        assert!(!whole.places.is_empty());
        // Standing on a place is noted by the thought, not by the look.
        let mut learnt = brains.minds[&id].places.clone();
        for place in learnt.values_mut() {
            place.stood = None;
        }
        assert_eq!(whole.places, learnt);
    }

    #[test]
    fn plants_are_seen_no_farther_than_the_thoughts_sight_water_at_the_terrains() {
        use crate::crops::tests::{body_by, run_to, valley_with};
        let (mut world, mut rules, _, bramble) = valley_with("bramble");
        run_to(&mut world, &rules, 28);
        let id = body_by(&mut world, &bramble);
        let at = world.body(id).unwrap().pos();
        let side = place_side(&rules);
        // Does a place's square touch the square of `tiles` around `at`?
        let touches = |key: &PlaceKey, tiles: i32| {
            let (x0, y0) = (key.0 * side, key.1 * side);
            x0 < at.x + tiles + 1
                && x0 + side > at.x - tiles
                && y0 < at.y + tiles + 1
                && y0 + side > at.y - tiles
        };
        let short = i32::try_from(rules.needs.thought.plant_sight_tiles).unwrap();
        let sight = sight_at(&world, &rules, at);
        assert!(
            short < sight,
            "the test wants a sight shorter than the terrain's"
        );
        let mut near = Mind::new(world.map().camp());
        look_alone(&world, &rules, at, &mut near);
        assert!(!near.places.is_empty());
        assert!(
            near.places.keys().all(|key| touches(key, short)),
            "a place seen past the thought's sight"
        );
        // With the terrain's sight for plants too, it sees farther.
        rules.needs.thought.plant_sight_tiles = u32::try_from(sight).unwrap();
        let mut far_sighted = Mind::new(world.map().camp());
        look_alone(&world, &rules, at, &mut far_sighted);
        assert!(
            far_sighted.places.keys().any(|key| !touches(key, short)),
            "nothing seen between 30 and 60 tiles"
        );
        // The water is seen at the terrain's sight either way.
        assert_eq!(near.water, far_sighted.water);
    }

    #[test]
    fn the_brains_hold_the_plants_of_a_bounded_land() {
        let world = field(64, 40, Pos::new(5, 5));
        let rules = rules();
        let mut placed = Placed::new();
        let mut food = Food::default();
        food.ready(&rules);
        let many = i32::try_from(BEARER_CHUNKS).unwrap() + 10;
        for x in 0..many {
            placed.warm(&world, &food, ChunkPos::new(x, 0));
        }
        assert_eq!(placed.chunks.len(), BEARER_CHUNKS);
        assert!(
            !placed.chunks.contains(&ChunkPos::new(0, 0)),
            "the least lately used went first"
        );
        assert!(placed.chunks.contains(&ChunkPos::new(many - 1, 0)));
    }

    #[test]
    fn worth_is_halved_at_half_an_hour_of_walk_not_at_its_square() {
        // Sixteen tiles a game minute: 480 tiles off is half an hour of
        // walk, the worth halved; 6 tiles off it is barely dented.
        let walk = (WORTH_HALF_MINUTES, 62_500);
        assert_eq!(
            worth(1000, far(Pos::new(0, 0), Pos::new(480, 0)), walk),
            500
        );
        assert_eq!(worth(1000, far(Pos::new(0, 0), Pos::new(6, 0)), walk), 987);
        // Twice as far (an hour) is worth a third, not a fifth.
        assert_eq!(
            worth(1000, far(Pos::new(0, 0), Pos::new(960, 0)), walk),
            333
        );
        // A way reaching twice as far halves at an hour.
        assert_eq!(
            worth(1000, far(Pos::new(0, 0), Pos::new(960, 0)), (60, 62_500)),
            500
        );
        // A slower walk (the forest's 0.95 m/s, some 10.7 tiles a game
        // minute) halves it nearer: at some 320 tiles.
        assert_eq!(
            worth(1000, far(Pos::new(0, 0), Pos::new(320, 0)), (30, 93_567)),
            500
        );
    }

    #[test]
    fn the_water_kept_is_the_nearest_to_home_or_to_a_place_it_knows() {
        let rules = rules();
        let side = place_side(&rules);
        let home = Pos::new(4000, 4000);
        let mut mind = Mind::new(home);
        // A grove it knows some 2,000 tiles east, two hours of walk.
        let grove = place_of(Pos::new(6000, 4000), side);
        mind.places.insert(grove, Place::default());
        let drink = |at: Pos| DrinkingPlace {
            stand: at,
            water: at,
        };
        // As many drinking places around home as it holds, one chunk apart.
        for i in 0..i32::try_from(MEMORY_PLACES).unwrap() {
            let at = Pos::new(home.x + (i % 8) * 32, home.y + (i / 8) * 32);
            mind.water.insert(at.chunk(), drink(at));
        }
        // The grove's water, and one as far that lies by nothing it knows.
        let by_grove = place_centre(grove, side);
        let lone = Pos::new(4000, 2000);
        mind.water.insert(by_grove.chunk(), drink(by_grove));
        mind.water.insert(lone.chunk(), drink(lone));
        trim_water(&mut mind, &rules);
        assert_eq!(mind.water.len(), MEMORY_PLACES);
        assert!(
            mind.water.contains_key(&by_grove.chunk()),
            "by the grove: kept"
        );
        assert!(
            !mind.water.contains_key(&lone.chunk()),
            "by nothing: forgotten"
        );
        assert!(
            !mind
                .water
                .contains_key(&Pos::new(home.x + 7 * 32, home.y + 7 * 32).chunk()),
            "the farthest from home goes too"
        );
    }

    #[test]
    fn the_notebook_keeps_a_far_rich_find_from_home_not_from_where_it_looks() {
        let (world, rules, id, _) = by_a_ripe_bramble(0);
        let home = world.body(id).unwrap().pos();
        let side = place_side(&rules);
        let own = place_of(home, side);
        let food = food_now(&world, &rules);
        let (bramble, hazel) = (food.numbers["bramble"], food.numbers["hazel"]);
        let keep = places_remembered(&rules);
        let mut mind = Mind::new(home);
        // A hazel corner 125 places off (some 2,000 tiles, two hours of
        // walk), and as many bramble corners as the notebook holds around
        // the home: one is too many.
        let far_off = (own.0 + 125, own.1);
        mind.places.insert(far_off, place_with(&food, hazel, 1));
        let mut ring = (0..).map(|i: i32| (own.0 + i % 7 - 3, own.1 + i / 7 - 3));
        while mind.places.len() <= keep {
            mind.places
                .insert(ring.next().unwrap(), place_with(&food, bramble, 3));
        }
        let mut memory = Store::new();
        trim_places(&food, &rules, &mut mind, &mut memory);
        assert_eq!(mind.places.len(), keep);
        // From home, two hours of walk to 52,000 kJ an hour of hazelnuts
        // is worth more than a bramble corner at the door (1,800 kJ): the
        // find is kept and a bramble corner forgotten, wherever the body
        // stood when it looked.
        assert!(mind.places.contains_key(&far_off));
        assert_eq!(mind.forgotten().0, 1);
    }

    #[test]
    fn it_goes_to_the_richer_place_unless_it_is_too_far() {
        let (world, rules, id, _) = by_a_ripe_bramble(0);
        let here = world.body(id).unwrap().pos();
        let side = place_side(&rules);
        let own = place_of(here, side);
        let east = |places: i32| (own.0 + places, own.1);
        let mut mind = Mind::new(here);
        let food = food_now(&world, &rules);
        let (bramble, hazel) = (food.numbers["bramble"], food.numbers["hazel"]);
        mind_saw_seasons(&food, &mut mind);
        mind.places.insert(own, place_with(&food, bramble, 3));
        mind.places.insert(east(2), place_with(&food, hazel, 1));
        // Blackberries give 1,800 kJ an hour, hazelnuts 52,000: the hazel
        // corner two places off is worth the walk.
        assert_eq!(
            place_to_gather(&world, here, &mind, 0, side, None).map(|p| p.0),
            Some(east(2))
        );
        // Sixty places off (some 960 tiles, an hour of walk), it still is:
        // the brain counts in walking time (24 November 2026), halved at
        // half an hour, and a hazel corner gives 29 times a bramble's.
        mind.places.remove(&east(2));
        mind.places.insert(east(60), place_with(&food, hazel, 1));
        assert_eq!(
            place_to_gather(&world, here, &mind, 0, side, None).map(|p| p.0),
            Some(east(60))
        );
        // A bramble corner as far, fuller, is not worth the hour.
        mind.places.insert(east(60), place_with(&food, bramble, 9));
        assert_eq!(
            place_to_gather(&world, here, &mind, 0, side, None).map(|p| p.0),
            Some(own)
        );
        // Two bramble corners alike but for their plants: its own,
        // nearest, first; then the two, either.
        mind.places.remove(&east(60));
        mind.places
            .insert((own.0, own.1 + 2), place_with(&food, bramble, 9));
        mind.places
            .insert((own.0, own.1 - 2), place_with(&food, bramble, 3));
        assert_eq!(
            place_to_gather(&world, here, &mind, 0, side, None).map(|p| p.0),
            Some(own),
            "its own, nearest"
        );
        mind.places.remove(&own);
        let chosen = place_to_gather(&world, here, &mind, 0, side, None)
            .map(|p| p.0)
            .unwrap();
        assert!(
            chosen == (own.0, own.1 + 2) || chosen == (own.0, own.1 - 2),
            "{chosen:?}"
        );
        // Spent for the year, a place is left; left alone for now, too.
        let year = food.now(bramble).unwrap().year;
        mind.places.get_mut(&chosen).unwrap().spend(bramble, year);
        let other = place_to_gather(&world, here, &mind, 0, side, None)
            .map(|p| p.0)
            .unwrap();
        assert_ne!(other, chosen);
        mind.places.get_mut(&other).unwrap().not_before = Some(10);
        mind.places.insert(east(60), place_with(&food, hazel, 1));
        assert_eq!(
            place_to_gather(&world, here, &mind, 0, side, None).map(|p| p.0),
            Some(east(60)),
            "the far hazel, all that is left"
        );
        mind.places.remove(&east(60));
        assert_eq!(
            place_to_gather(&world, here, &mind, 10, side, None).map(|p| p.0),
            Some(other),
            "the hour over"
        );
    }

    #[test]
    fn it_sticks_to_the_place_it_chose_for_an_hour_unless_it_is_spent() {
        let (mut world, rules, id, _) = by_a_ripe_bramble(0);
        let here = world.body(id).unwrap().pos();
        let side = place_side(&rules);
        let own = place_of(here, side);
        let east = |places: i32| (own.0 + places, own.1);
        let mut mind = Mind::new(here);
        let food = food_now(&world, &rules);
        let (bramble, hazel) = (food.numbers["bramble"], food.numbers["hazel"]);
        mind_saw_seasons(&food, &mut mind);
        mind.places.insert(east(2), place_with(&food, bramble, 3));
        let going_to = |world: &World, mind: &mut Mind| {
            decide_alone(world, &rules, id, mind);
            match mind.doing {
                Doing::ToPlace(key) => key,
                other => panic!("not going to a place: {other:?}"),
            }
        };
        // By day with no store, it sets off for the bramble corner.
        assert_eq!(going_to(&world, &mut mind), east(2));
        let chose_at = mind.chose_at.expect("a fresh choice");
        // A hazel corner, far richer, comes to mind: half an hour later
        // it keeps its choice.
        mind.places.insert(east(4), place_with(&food, hazel, 1));
        let mut events = Vec::new();
        let half = hour(&world) / 2;
        world.advance(half, &rules, &mut events);
        assert_eq!(going_to(&world, &mut mind), east(2));
        assert_eq!(mind.chose_at, Some(chose_at), "not chosen again");
        // The hour over, it chooses again, and takes the richer one.
        world.advance(hour(&world) - half, &rules, &mut events);
        assert_eq!(going_to(&world, &mut mind), east(4));
        assert_eq!(mind.chose_at, Some(world.tick().0));
        // Spent for the year, it is left at once for the other.
        let year = food.now(hazel).unwrap().year;
        mind.places.get_mut(&east(4)).unwrap().spend(hazel, year);
        assert_eq!(going_to(&world, &mut mind), east(2));
        // Out of reach today, likewise: nothing left to go to.
        leave_for_today(&world, &mut mind, east(2));
        decide_alone(&world, &rules, id, &mut mind);
        assert!(
            !matches!(mind.doing, Doing::ToPlace(_)),
            "the place is left: {:?}",
            mind.doing
        );
        // Arrived at a place, it picks a plant and keeps it likewise: a
        // body at the bramble's place, going to the bramble.
        let (mut world, rules, id, mut brains) = by_a_ripe_bramble(0);
        let here = world.body(id).unwrap().pos();
        brains.food.refresh(&world, &rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind_saw_seasons(&brains.food, mind);
        mind.places
            .insert(place_of(here, side), place_with(&food, bramble, 1));
        let target = pick_in_place(
            &world,
            &rules,
            &brains.food,
            &mut brains.bearers,
            mind,
            &[],
            place_of(here, side),
            here,
            0,
        )
        .expect("a plant at its place")
        .0;
        mind.doing = Doing::ToGather(target.aim);
        mind.chose_at = Some(world.tick().0);
        let mut events = Vec::new();
        world.advance(1, &rules, &mut events);
        let (chosen, fresh) = goal(
            &world,
            &rules,
            &brains.food,
            &mut brains.bearers,
            here,
            mind,
            world.tick().0,
        );
        assert!(!fresh, "kept");
        assert!(matches!(chosen, Some(Goal::Plant(t)) if t.aim.key == target.aim.key));
        // Left alone (a refused gather), it is not kept.
        mind.leave_alone(target.aim.key, world.tick().0 + 100);
        let (_, fresh) = goal(
            &world,
            &rules,
            &brains.food,
            &mut brains.bearers,
            here,
            mind,
            world.tick().0,
        );
        assert!(fresh, "chosen again");
    }

    #[test]
    fn it_forgets_what_bears_out_of_season_before_what_bears_now() {
        let (world, rules, id, _) = by_a_ripe_bramble(0);
        let here = world.body(id).unwrap().pos();
        let side = place_side(&rules);
        let own = place_of(here, side);
        let food = food_now(&world, &rules);
        let mut mind = Mind::new(here);
        // Wild garlic all around, an hour of it worth more than of
        // blackberries, but in the spring; one bramble corner bearing
        // now, farther than any.
        let keep = places_remembered(&rules);
        let garlic = food.numbers["wild_garlic"];
        let ring = i32::try_from(keep).unwrap();
        for i in 0..ring {
            mind_saw_seasons(&food, &mut mind);
            mind.places
                .insert((own.0 + i % 8, own.1 + i / 8), place_with(&food, garlic, 2));
        }
        assert_eq!(mind.places.len(), keep);
        let bramble = (own.0 + 20, own.1 + 20);
        let seen = BTreeMap::from([(
            bramble,
            vec![Seen {
                kind: food.numbers["bramble"],
                plants: 1,
                holding: 1,
                best_kj: food.now(food.numbers["bramble"]).unwrap().kj,
            }],
        )]);
        let (mut memory, mut news) = (Store::new(), Vec::new());
        remember_places(
            &food,
            &rules,
            (BodyId(1), 0, 0),
            &mut mind,
            seen,
            &mut memory,
            &mut news,
        );
        assert_eq!(mind.places.len(), keep);
        assert!(mind.places.contains_key(&bramble), "the bramble stays");
        assert!(
            !mind.places.contains_key(&(own.0 + 7, own.1 + ring / 8 - 1)),
            "the farthest garlic went"
        );
        assert_eq!(
            place_to_gather(&world, here, &mind, 0, side, None).map(|p| p.0),
            Some(bramble)
        );
    }

    #[test]
    fn stopped_short_of_a_plant_it_leaves_its_place_for_the_day() {
        let (mut world, rules, id, mut brains) = by_a_ripe_bramble(0);
        let food = food_now(&world, &rules);
        let side = place_side(&rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        let here = world.body(id).unwrap().pos();
        // A bramble corner said far away, out of reach.
        let far_at = FinePos::new(here.centre().x + 40_000, here.centre().y);
        let key = place_of(far_at.tile(), side);
        mind_saw_seasons(&food, mind);
        mind.places.clear();
        mind.places
            .insert(key, place_with(&food, food.numbers["bramble"], 2));
        let aim = Aim {
            key: (
                far_at.tile().chunk(),
                Source::Plant(crate::crops::PlantKey { x_mm: 1, y_mm: 1 }),
            ),
            at: far_at,
            kind: food.numbers["bramble"],
        };
        mind.doing = Doing::ToGather(aim);
        mind.stopped = true;
        stopped_short(
            &world,
            &rules,
            id,
            mind,
            aim,
            (&mut Store::new(), &mut Vec::new()),
        );
        assert_eq!(mind.doing, Doing::Nothing);
        assert_eq!(mind.out_of_reach.get(&key), Some(&today(&world)));
        assert_eq!(
            place_to_gather(&world, here, mind, 0, side, None).map(|p| p.0),
            None,
            "the place today"
        );
        let next_day = world.tick().0 + world.calendar().ticks_per_day();
        let mut events = Vec::new();
        world.advance(next_day - world.tick().0, &rules, &mut events);
        let mind = brains.minds.get(&id).unwrap();
        assert_eq!(
            place_to_gather(&world, here, mind, 0, side, None).map(|p| p.0),
            Some(key),
            "the next day, again"
        );
        // Stopped short of a place on the way there, the same.
        let mut mind = mind.clone();
        mind.doing = Doing::ToPlace(key);
        mind.stopped = true;
        decide_alone(&world, &rules, id, &mut mind);
        assert_eq!(mind.out_of_reach.get(&key), Some(&today(&world)));
    }

    #[test]
    fn barred_short_of_a_place_it_is_seen_not_reached_until_it_stands_on_it() {
        let (mut world, rules, id, mut brains) = by_a_ripe_bramble(0);
        let food = food_now(&world, &rules);
        let side = place_side(&rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        let here = world.body(id).unwrap().pos();
        let far_at = FinePos::new(here.centre().x + 40_000, here.centre().y);
        let key = place_of(far_at.tile(), side);
        mind_saw_seasons(&food, mind);
        mind.places.clear();
        mind.places
            .insert(key, place_with(&food, food.numbers["bramble"], 2));
        let aim = Aim {
            key: (
                far_at.tile().chunk(),
                Source::Plant(crate::crops::PlantKey { x_mm: 1, y_mm: 1 }),
            ),
            at: far_at,
            kind: food.numbers["bramble"],
        };
        // Its walk to a plant there ended barred (an obstacle, no way seen).
        mind.doing = Doing::ToGather(aim);
        mind.stopped = true;
        mind.blocked = Some(Blockage::Water);
        let mut news = Vec::new();
        stopped_short(
            &world,
            &rules,
            id,
            mind,
            aim,
            (&mut Store::new(), &mut news),
        );
        let day = u32::try_from(today(&world)).unwrap();
        assert_eq!(mind.places[&key].barred, Some(Mark::Draft(day)));
        assert_eq!(mind.barred_new, vec![(key, day)], "to tell at its fire");
        assert!(matches!(
            news[..],
            [News::Barred {
                cause: Some(Blockage::Water),
                ..
            }]
        ));
        // The next day it is still not chosen, nor called: the mark lasts.
        let next_day = world.tick().0 + world.calendar().ticks_per_day();
        let mut events = Vec::new();
        world.advance(next_day - world.tick().0, &rules, &mut events);
        let mind = brains.minds.get_mut(&id).unwrap();
        assert_eq!(place_to_gather(&world, here, mind, 0, side, None), None);
        assert!(!place_open(&world, mind, key, 0));
        let camp = mind.ways.home;
        assert_eq!(choices(&rules, &world, mind, id, camp).len(), 0);
        // Standing on it clears the mark: it is chosen again.
        let mut news = Vec::new();
        stand_on(
            &world,
            &rules,
            (id, far_at.tile()),
            mind,
            (&mut Store::new(), &mut news),
        );
        assert_eq!(mind.places[&key].barred, None);
        assert!(mind.barred_new.is_empty(), "a mark cleared is not told");
        assert!(matches!(news[..], [News::Reached { .. }]));
        assert_eq!(
            place_to_gather(&world, here, mind, 0, side, None).map(|p| p.0),
            Some(key)
        );
        // Barred on its way to the place itself, the same; merely stopped
        // (arrived short, nothing barring), only the day.
        let mut barred = mind.clone();
        barred.doing = Doing::ToPlace(key);
        barred.stopped = true;
        barred.blocked = Some(Blockage::Rock);
        decide_alone(&world, &rules, id, &mut barred);
        assert!(barred.places[&key].barred.is_some());
        let mut stopped = mind.clone();
        stopped.doing = Doing::ToPlace(key);
        stopped.stopped = true;
        stopped.blocked = None;
        decide_alone(&world, &rules, id, &mut stopped);
        assert_eq!(stopped.places[&key].barred, None);
        assert_eq!(stopped.out_of_reach.get(&key), Some(&today(&world)));
    }

    #[test]
    fn what_the_slots_cannot_hold_waits_the_freshest_first_and_what_grows_stale_is_let_go() {
        // B11 (amended 1 December 2026): eight novelties and six slots.
        let (world, rules, id, mut brains) = by_a_ripe_bramble(0);
        let food = food_now(&world, &rules);
        let side = place_side(&rules);
        let here = world.body(id).unwrap().pos();
        let day = u32::try_from(today(&world)).unwrap() + 5;
        let most = usize::try_from(rules.needs.fire.told_per_night).unwrap();
        let deed = |on: u16| Deed {
            gesture: crate::hands::Gesture::PickUp,
            on,
            with: NOTHING,
        };
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.places.clear();
        mind.judged = None;
        // The two oldest made the day before.
        for on in 0..u16::try_from(most + 2).unwrap() {
            let made = if on < 2 { day - 1 } else { day };
            mind.handwork.novel.push((deed(on), on, made));
        }
        let records = brains.memory.len();
        let mut news = Vec::new();
        let (slots, _) = mind.tell(
            &rules.needs.fire,
            &food,
            (here, side, day, 0),
            id,
            &mut brains.memory,
            &mut news,
        );
        assert_eq!(slots.len(), most);
        let waiting: Vec<u16> = mind.handwork.novel.iter().map(|(d, ..)| d.on).collect();
        assert_eq!(
            waiting,
            [0, 1],
            "the older two wait, the freshest told first"
        );
        assert_eq!(
            brains.memory.len(),
            records + most,
            "nothing written that was not told: no leak"
        );
        assert!(news.contains(&News::Untold {
            body: id,
            waiting: 2,
            forgotten: 0,
            at: 0
        }));
        // The next evening they are told, dated by the day they were made.
        let (slots, _) = mind.tell(
            &rules.needs.fire,
            &food,
            (here, side, day + 1, 0),
            id,
            &mut brains.memory,
            &mut Vec::new(),
        );
        assert_eq!(slots.len(), 2);
        assert!(
            slots
                .iter()
                .all(|r| brains.memory.get(*r).map(Record::day) == Some(day - 1))
        );
        assert!(mind.handwork.novel.is_empty(), "none waits");
        // One left untold its credit's whole age is let go.
        mind.handwork.novel.push((deed(40), 40, day));
        let mut news = Vec::new();
        let (slots, _) = mind.tell(
            &rules.needs.fire,
            &food,
            (here, side, day + memory::TRUST_DAYS, 0),
            id,
            &mut brains.memory,
            &mut news,
        );
        assert!(slots.is_empty() && mind.handwork.novel.is_empty());
        assert!(news.contains(&News::Untold {
            body: id,
            waiting: 0,
            forgotten: 1,
            at: 0
        }));
    }

    #[test]
    fn a_way_heard_weighs_whole_then_half_then_is_forgotten() {
        // B21 (amended 1 December 2026): by the law of a belief.
        let (rules, mut world, mut brains, ids) = learning::tests::valley(1);
        let id = ids[0];
        let (whole, total) = heard_days(&world, &rules);
        assert!(whole < total && total < u64::MAX);
        assert_eq!(aged_credit(80, (1, whole, whole)), 80);
        assert_eq!(aged_credit(80, (1, 1 + whole, whole)), 40);
        let (record, _) = brains.memory.intern(Record::Deed {
            body: BodyId(99),
            day: 1,
            deed: Deed {
                gesture: crate::hands::Gesture::PickUp,
                on: 0,
                with: NOTHING,
            },
            made: 0,
            will: 50,
        });
        brains.minds.get_mut(&id).unwrap().heard_ways.push(Access {
            record,
            by: BodyId(99),
            day: 1,
        });
        learning::tests::on_day(&mut world, total);
        brains.age_heard(&world, &rules);
        assert_eq!(brains.minds[&id].heard_ways.len(), 1, "not yet");
        learning::tests::on_day(&mut world, 1 + total);
        brains.age_heard(&world, &rules);
        assert!(brains.minds[&id].heard_ways.is_empty(), "forgotten");
        assert_eq!(brains.memory.get(record), None, "its record freed");
    }

    #[test]
    fn a_mark_is_told_like_a_denial_heard_by_who_holds_the_place_and_cleared_only_by_its_own_feet()
    {
        let (world, rules, id, mut brains) = by_a_ripe_bramble(0);
        let food = food_now(&world, &rules);
        let side = place_side(&rules);
        let here = world.body(id).unwrap().pos();
        let key = place_of(Pos::new(here.x + 40, here.y), side);
        let day = u32::try_from(today(&world)).unwrap();
        let mut held = place_with(&food, food.numbers["bramble"], 2);
        held.looked_day = Some(day);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.places.clear();
        mind.places.insert(key, held.clone());
        mind.places.get_mut(&key).unwrap().barred = Some(Mark::Draft(day));
        mind.barred_new.push((key, day));
        // Its telling: the mark apart from the slots, the place not told as
        // food; its draft now the record it holds (D55).
        let mut news = Vec::new();
        let memory = &mut brains.memory;
        let (slots, apart) = mind.tell(
            &rules.needs.fire,
            &food,
            (here, side, day, 0),
            id,
            memory,
            &mut news,
        );
        assert!(slots.iter().all(
            |r| !matches!(memory.get(*r), Some(Record::Place { place, .. }) if *place == key)
        ));
        assert!(matches!(
            apart[..],
            [r] if memory.get(r) == Some(&Record::Barred { place: key, day, witness: id })
        ));
        let record = apart[0];
        let own = Access {
            record,
            by: id,
            day,
        };
        assert_eq!(mind.places[&key].barred, Some(Mark::Held(own)));
        assert_eq!(memory.refs(record), 2, "the telling's and its own");
        // Heard: one who holds the place marks it; one who stood on it
        // since does not; one who does not know it learns nothing.
        let template = brains.minds[&id].clone();
        let (holds, stood, stranger) = (BodyId(901), BodyId(902), BodyId(903));
        for (other, place) in [
            (holds, Some(held.clone())),
            (
                stood,
                Some(Place {
                    stood: Some(day),
                    ..held.clone()
                }),
            ),
            (stranger, None),
        ] {
            let mut m = template.clone();
            m.places.clear();
            m.barred_new.clear();
            if let Some(p) = place {
                m.places.insert(key, p);
            }
            brains.minds.insert(other, m);
        }
        brains.news.clear();
        let present = [id, holds, stood, stranger];
        brains.hear_barred(&present, (record, id), (day, 0));
        assert_eq!(
            brains.minds[&holds].places[&key].barred,
            Some(Mark::Held(Access {
                record,
                by: id,
                day
            }))
        );
        assert_eq!(brains.memory.refs(record), 3, "and the listener's");
        assert_eq!(brains.minds[&stood].places[&key].barred, None);
        assert!(brains.minds[&stranger].places.is_empty());
        // That a mate stood there does not tell the way: nothing at the
        // fire clears a mark, only its own feet on the place.
        assert!(
            !brains
                .news
                .iter()
                .any(|n| matches!(n, News::Reached { .. }))
        );
        let mind = brains.minds.get_mut(&holds).unwrap();
        let mut news = Vec::new();
        stand_on(
            &world,
            &rules,
            (holds, Pos::new(here.x + 40, here.y)),
            mind,
            (&mut brains.memory, &mut news),
        );
        assert_eq!(mind.places[&key].barred, None);
        assert!(matches!(news[..], [News::Reached { .. }]));
        assert_eq!(brains.memory.refs(record), 2, "a mark cleared, released");
        // The teller gone, its access goes with it.
        let mut teller = brains.minds.remove(&id).unwrap();
        teller.forget_all(&mut brains.memory);
        assert_eq!(brains.memory.refs(record), 1, "the telling's alone");
    }

    /// The passages' rules (D53, amended 26 November 2026) on the sample.
    fn passages_rules() -> Content {
        let mut rules = rules();
        rules.needs.passages = crate::content::Passages::placeholders();
        rules
    }

    /// A river down x = 50 from the map's top to y = 190, a lake's end: the
    /// camp at (40, 5) on its west, one body there. Its way out went down
    /// the west bank, round the end, up the east bank and east to (70, 20),
    /// a place of its notebook where it stands.
    fn a_crossing() -> (World, BodyId, Mind, PlaceKey, Pos) {
        let mut map = Map::filled(200, 200, Terrain::Grass);
        for y in 0..190 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let id = world.spawn_body(Pos::new(40, 5));
        let mut mind = Mind::new(Pos::new(40, 5));
        let map = world.map().clone();
        for y in 5..=195 {
            mind.walked_to(&map, Pos::new(42, y));
        }
        for x in 42..=54 {
            mind.walked_to(&map, Pos::new(x, 195));
        }
        for y in (20..=195).rev() {
            mind.walked_to(&map, Pos::new(54, y));
        }
        for x in 54..=70 {
            mind.walked_to(&map, Pos::new(x, 20));
        }
        let here = Pos::new(70, 20);
        let key = place_of(here, place_side(&rules()));
        mind.places.insert(key, Place::default());
        (world, id, mind, key, here)
    }

    /// Walks `id` to `target` until its walk ends: where it stands, and
    /// what barred it, if anything.
    fn walk_to(
        world: &mut World,
        rules: &Content,
        id: BodyId,
        target: Pos,
    ) -> (Pos, Option<Blockage>) {
        world.queue(Intention::MoveTo { body: id, target });
        let mut events = Vec::new();
        for _ in 0..5000 {
            events.clear();
            world.step(rules, &mut events);
            for event in &events {
                match event {
                    Event::BodyBlocked { body, reason, .. }
                    | Event::MoveRefused { body, reason, .. }
                        if *body == id =>
                    {
                        return (world.body(id).unwrap().pos(), Some(*reason));
                    }
                    Event::BodyStopped { body, .. }
                        if *body == id && !world.body(id).unwrap().is_pausing() =>
                    {
                        return (world.body(id).unwrap().pos(), None);
                    }
                    _ => {}
                }
            }
        }
        panic!("the walk to {target:?} never ended");
    }

    #[test]
    fn a_crossing_is_remembered_by_the_elbows_of_the_way_it_came() {
        let rules = passages_rules();
        let (world, id, mut mind, key, here) = a_crossing();
        let map = world.map();
        let home = mind.ways.home;
        assert!(!clear_line(map, home, here), "the river between");
        let mut news = Vec::new();
        stand_on(
            &world,
            &rules,
            (id, here),
            &mut mind,
            (&mut Store::new(), &mut news),
        );
        let passage = mind.places[&key].passage.clone().expect("a passage kept");
        // The elbow sees the place across nothing; it is round the lake's
        // end, not seen from the camp, so a second elbow before it, on the
        // west bank, sees both the camp and the first.
        let [first, elbow] = passage.via[..] else {
            panic!("two elbows: {:?}", passage.via);
        };
        assert!(first.x < 50 && elbow.x >= 50, "{:?}", passage.via);
        assert!(clear_line(map, home, first));
        assert!(clear_line(map, first, elbow));
        assert!(clear_line(map, elbow, here));
        assert!(!clear_line(map, home, elbow));
        assert_eq!(passage.access, None, "a draft, told at the fire");
        assert_eq!(mind.passages_new, vec![key]);
        let steps: Vec<PassageStep> = news
            .iter()
            .filter_map(|n| match n {
                News::Passage { step, .. } => Some(*step),
                _ => None,
            })
            .collect();
        assert_eq!(steps, vec![PassageStep::Beyond, PassageStep::Found]);
        // Standing there again the same day: nothing new.
        let mut again = Vec::new();
        stand_on(
            &world,
            &rules,
            (id, here),
            &mut mind,
            (&mut Store::new(), &mut again),
        );
        assert!(again.is_empty(), "nothing new: {again:?}");
        // The passages off: the place is still reached beyond the water
        // (a measure), and no passage is kept.
        let (world, id, mut off, key, here) = a_crossing();
        let mut news = Vec::new();
        stand_on(
            &world,
            &self::rules(),
            (id, here),
            &mut off,
            (&mut Store::new(), &mut news),
        );
        assert_eq!(off.places[&key].passage, None);
        assert!(matches!(
            news[..],
            [News::Passage {
                step: PassageStep::Beyond,
                ..
            }]
        ));
    }

    #[test]
    fn a_place_reached_straight_from_the_camp_makes_no_passage() {
        let rules = passages_rules();
        let (world, id, mut mind, _, _) = a_crossing();
        // On the camp's side of the river, its way behind it.
        let here = Pos::new(30, 120);
        let key = place_of(here, place_side(&rules));
        mind.places.insert(key, Place::default());
        let mut news = Vec::new();
        stand_on(
            &world,
            &rules,
            (id, here),
            &mut mind,
            (&mut Store::new(), &mut news),
        );
        assert_eq!(mind.places[&key].passage, None);
        assert!(mind.passages_new.is_empty(), "no passage to tell");
        assert!(news.is_empty(), "not beyond the water: {news:?}");
    }

    #[test]
    #[allow(clippy::too_many_lines, reason = "one telling, read top to bottom")]
    fn a_passage_is_told_with_its_place_and_heard_by_who_knows_the_place() {
        let rules = passages_rules();
        let passages = &rules.needs.passages;
        let (world, id, mut mind, key, here) = a_crossing();
        let mut brains = Brains::new(7);
        let mut news = Vec::new();
        stand_on(
            &world,
            &rules,
            (id, here),
            &mut mind,
            (&mut brains.memory, &mut news),
        );
        let (night, dawn) = (0, 1);
        let told = mind.tell_passages(passages, &[], (night, dawn, 64, id), &mut brains.memory);
        let [record] = told[..] else {
            panic!("one passage told: {told:?}");
        };
        let via = mind.places[&key].passage.clone().unwrap().via;
        assert_eq!(
            brains.memory.get(record),
            Some(&Record::Passage {
                place: key,
                day: 0,
                witness: id,
                via: via.clone(),
            })
        );
        assert!(mind.passages_new.is_empty(), "told");
        // Told again with the place the next night: the same record.
        let place_told = brains
            .memory
            .intern(Record::Place {
                place: key,
                day: 1,
                witness: id,
                states: Vec::new(),
            })
            .0;
        let again = mind.tell_passages(passages, &[place_told], (1, 2, 64, id), &mut brains.memory);
        assert_eq!(again, vec![record], "it travels with the place");
        // Heard: one who knows the place, marked seen, not reached, holds
        // the way and the mark is lifted; one who does not know the place
        // learns nothing; one who holds a passage there keeps its own.
        let (knows, stranger, holds) = (BodyId(901), BodyId(902), BodyId(903));
        let marked = Place {
            barred: Some(Mark::Draft(0)),
            ..Place::default()
        };
        let own = Passage {
            via: vec![Pos::new(1, 1)],
            day: 0,
            access: None,
        };
        let home = mind.ways.home;
        brains.minds.insert(id, mind);
        for (other, place) in [
            (knows, Some(marked)),
            (stranger, None),
            (
                holds,
                Some(Place {
                    passage: Some(own.clone()),
                    ..Place::default()
                }),
            ),
        ] {
            let mut m = Mind::new(home);
            if let Some(p) = place {
                m.places.insert(key, p);
            }
            m.barred_new.push((key, 0));
            brains.minds.insert(other, m);
        }
        brains.hear_passage(
            &[id, knows, stranger, holds],
            (record, id),
            (night, dawn, 0),
        );
        let heard = brains.minds[&knows].places[&key].clone();
        assert_eq!(
            heard.passage,
            Some(Passage {
                via,
                day: dawn,
                access: Some(Access {
                    record,
                    by: id,
                    day: night
                })
            })
        );
        assert_eq!(heard.barred, None, "the way known, the mark lifted");
        assert!(brains.minds[&knows].barred_new.is_empty(), "nor told");
        assert!(brains.minds[&stranger].places.is_empty());
        assert_eq!(brains.minds[&holds].places[&key].passage, Some(own));
        assert!(matches!(
            brains.news[..],
            [News::Passage {
                body,
                step: PassageStep::Heard { lifted: true },
                ..
            }] if body == knows
        ));
        // Who knows a way is not barred by another's failure told.
        let barred = brains
            .memory
            .intern(Record::Barred {
                place: key,
                day: 0,
                witness: stranger,
            })
            .0;
        brains.hear_barred(&[knows, stranger], (barred, stranger), (night, 0));
        assert_eq!(brains.minds[&knows].places[&key].barred, None);
        // Gone, the listener's access goes with it.
        assert_eq!(
            brains.memory.refs(record),
            3,
            "the teller's, the listener's, the telling's"
        );
        let mut gone = brains.minds.remove(&knows).unwrap();
        gone.forget_all(&mut brains.memory);
        assert_eq!(brains.memory.refs(record), 2);
    }

    #[test]
    fn a_listener_walks_in_two_legs_through_the_passage_and_arrives() {
        let rules = passages_rules();
        let (mut world, id, finder, key, here) = a_crossing();
        let side = place_side(&rules);
        let stand = place_stand(&world, &rules, key, side).unwrap();
        // Straight from the camp, the river bars the walk.
        let mut straight = world.clone();
        let (stopped, _) = walk_to(&mut straight, &rules, id, stand);
        assert!(!at_place(stopped, key, side), "barred short: {stopped:?}");
        // The listener holds the finder's passage, heard at the fire.
        let mut mind = Mind::new(finder.ways.home);
        let via = {
            let mut f = finder;
            stand_on(
                &world,
                &rules,
                (id, here),
                &mut f,
                (&mut Store::new(), &mut Vec::new()),
            );
            f.places[&key].passage.clone().unwrap().via
        };
        mind.places.insert(
            key,
            Place {
                passage: Some(Passage {
                    via: via.clone(),
                    day: today_u32(&world),
                    access: None,
                }),
                ..Place::default()
            },
        );
        let mut news = Vec::new();
        let mut legs = Vec::new();
        let mut at = world.body(id).unwrap().pos();
        for _ in 0..4 {
            let decision = go_for(
                &world,
                &rules,
                (id, at),
                &mut mind,
                Goal::Place(key, stand),
                (Why::Gather, &mut news),
            )
            .unwrap();
            let Intention::MoveTo { target, .. } = decision.intention else {
                panic!("a walk");
            };
            legs.push(target);
            let (end, barred) = walk_to(&mut world, &rules, id, target);
            assert_eq!(barred, None, "a leg barred at {end:?}, to {target:?}");
            at = end;
            mind.stopped = true;
            if !elbow_reached(&mut mind, at) {
                break;
            }
        }
        assert_eq!(legs, vec![via[0], via[1], stand], "the legs");
        assert!(at_place(at, key, side));
        stand_on(
            &world,
            &rules,
            (id, at),
            &mut mind,
            (&mut Store::new(), &mut news),
        );
        assert_eq!(mind.via, None);
        let steps: Vec<PassageStep> = news
            .iter()
            .filter_map(|n| match n {
                News::Passage { step, .. } => Some(*step),
                _ => None,
            })
            .collect();
        assert!(
            matches!(
                steps[..],
                [PassageStep::Begun, PassageStep::Arrived { milliminutes }, PassageStep::Beyond]
                    if milliminutes > 0
            ),
            "{steps:?}"
        );
        // The passages off: straight, as before.
        let mut off = mind.clone();
        off.via = None;
        let decision = go_for(
            &world,
            &self::rules(),
            (id, Pos::new(40, 5)),
            &mut off,
            Goal::Place(key, stand),
            (Why::Gather, &mut Vec::new()),
        )
        .unwrap();
        assert_eq!(
            decision.intention,
            Intention::MoveTo {
                body: id,
                target: stand
            }
        );
        assert_eq!(off.via, None);
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "one passage's life, read top to bottom"
    )]
    fn a_passage_fades_is_told_within_its_bound_and_drops_when_it_fails() {
        let mut rules = passages_rules();
        rules.needs.passages.told_per_night = 1;
        let passages = rules.needs.passages.clone();
        let (world, id, mut mind, key, here) = a_crossing();
        let keep = keep_days(&world, &passages);
        assert_eq!(
            keep,
            world.calendar().days_per_cycle(),
            "four seasons, a cycle"
        );
        let mut memory = Store::new();
        stand_on(
            &world,
            &rules,
            (id, here),
            &mut mind,
            (&mut memory, &mut Vec::new()),
        );
        // Two more found tonight: one told, the others wait.
        let others = [(key.0 + 1, key.1), (key.0 + 2, key.1)];
        for other in others {
            let mut p = mind.places[&key].clone();
            p.passage.as_mut().unwrap().access = None;
            mind.places.insert(other, p);
            mind.passages_new.push(other);
        }
        let told = mind.tell_passages(&passages, &[], (0, 1, keep, id), &mut memory);
        assert_eq!(told.len(), 1);
        assert_eq!(mind.passages_new, others.to_vec(), "the rest another night");
        let told = mind.tell_passages(&passages, &[], (1, 2, keep, id), &mut memory);
        assert_eq!(told.len(), 1);
        assert_eq!(mind.passages_new.len(), 1);
        // A passage not walked for `fade_seasons` is forgotten, its record
        // released: the walk goes straight again.
        let record = told[0];
        let faded = 2 + keep + 1;
        assert_eq!(memory.refs(record), 2, "the telling's and its own");
        let none = mind.tell_passages(&passages, &[], (faded, faded, keep, id), &mut memory);
        assert!(none.is_empty(), "nothing left to tell");
        assert!(mind.places.values().all(|p| p.passage.is_none()));
        assert!(mind.passages_new.is_empty(), "the waiting one faded too");
        assert_eq!(memory.refs(record), 1, "the telling's alone");
        assert!(!passage_fresh(
            &Passage {
                via: Vec::new(),
                day: 0,
                access: None
            },
            keep,
            faded
        ));
        // Seeing no elbow from where it stands, it walks straight as
        // without the passage, which stays known.
        let (world, id, mut mind, key, here) = a_crossing();
        stand_on(
            &world,
            &rules,
            (id, here),
            &mut mind,
            (&mut Store::new(), &mut Vec::new()),
        );
        let stand = place_stand(&world, &rules, key, place_side(&rules)).unwrap();
        // A wall of rock down x = 30: from (20, 20) neither the place nor
        // any elbow lies on a clear line.
        let mut map = world.map().clone();
        for y in 0..200 {
            map.set(Pos::new(30, y), Terrain::Rock);
        }
        let walled = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let blind_at = Pos::new(20, 20);
        let via = mind.places[&key].passage.clone().unwrap().via;
        assert!(!via.iter().any(|&e| clear_line(walled.map(), blind_at, e)));
        let decision = go_for(
            &walled,
            &rules,
            (id, blind_at),
            &mut mind,
            Goal::Place(key, stand),
            (Why::Gather, &mut Vec::new()),
        )
        .unwrap();
        assert_eq!(
            decision.intention,
            Intention::MoveTo {
                body: id,
                target: stand
            },
            "no elbow seen: straight"
        );
        assert_eq!(mind.via, Some((key, VIA_STRAIGHT)));
        mind.via = None;
        let decision = go_for(
            &world,
            &rules,
            (id, Pos::new(60, 30)),
            &mut mind,
            Goal::Place(key, stand),
            (Why::Gather, &mut Vec::new()),
        )
        .unwrap();
        assert_eq!(
            decision.intention,
            Intention::MoveTo {
                body: id,
                target: stand
            },
            "the place seen from there: straight"
        );
        assert!(mind.places[&key].passage.is_some());
        // A walk through the passage barred by water: the passage is
        // dropped, the place marked seen, not reached.
        let (world, id, mut mind, key, here) = a_crossing();
        stand_on(
            &world,
            &rules,
            (id, here),
            &mut mind,
            (&mut Store::new(), &mut Vec::new()),
        );
        let mut news = Vec::new();
        bar(
            &world,
            (id, key, Blockage::Water),
            &mut mind,
            (&mut Store::new(), &mut news),
        );
        assert_eq!(mind.places[&key].passage, None);
        assert!(mind.places[&key].is_barred());
        assert!(mind.passages_new.is_empty(), "nor told");
        assert!(news.iter().any(|n| matches!(
            n,
            News::Passage {
                step: PassageStep::Failed { heard: false },
                ..
            }
        )));
    }

    #[test]
    fn water_or_rock_marks_the_place_for_good_and_no_way_only_for_the_day() {
        let (mut world, rules, id, mut brains) = by_a_ripe_bramble(0);
        let food = food_now(&world, &rules);
        let side = place_side(&rules);
        let here = world.body(id).unwrap().pos();
        let key = place_of(Pos::new(here.x + 40, here.y), side);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.places.clear();
        mind.places
            .insert(key, place_with(&food, food.numbers["bramble"], 2));
        let walked = |mind: &Mind, cause: Blockage| {
            let mut m = mind.clone();
            m.doing = Doing::ToPlace(key);
            m.stopped = true;
            m.blocked = Some(cause);
            decide_alone(&world, &rules, id, &mut m);
            m
        };
        // No way in sight (a trunk, the map's edge, an order refused):
        // left for the day, no mark.
        let no_way = walked(mind, Blockage::NoWay);
        assert_eq!(no_way.places[&key].barred, None);
        assert_eq!(no_way.marks_held(), 0);
        assert_eq!(no_way.out_of_reach.get(&key), Some(&today(&world)));
        // Water or rock: marked, and the mark does not fade.
        for cause in [Blockage::Water, Blockage::Rock] {
            assert!(walked(mind, cause).places[&key].is_barred());
        }
        let mut news = Vec::new();
        bar(
            &world,
            (id, key, Blockage::Water),
            mind,
            (&mut Store::new(), &mut news),
        );
        let later = world.tick().0
            + 2 * u64::from(world.calendar().days_per_cycle()) * world.calendar().ticks_per_day();
        let mut events = Vec::new();
        world.advance(later - world.tick().0, &rules, &mut events);
        let mind = brains.minds.get_mut(&id).unwrap();
        assert_eq!(mind.marks_held(), 1, "two years on, still held");
        // Only standing there clears it.
        let mut news = Vec::new();
        stand_on(
            &world,
            &rules,
            (id, Pos::new(here.x + 40, here.y)),
            mind,
            (&mut Store::new(), &mut news),
        );
        assert_eq!(mind.marks_held(), 0);
        assert!(matches!(news[..], [News::Reached { .. }]));
    }

    #[test]
    fn hungry_at_the_threshold_a_body_stays_hungry_until_fed_under_the_contents() {
        let mut world = field(16, 40, Pos::new(5, 5));
        let rules = rules();
        let id = world.bodies[0].id();
        let fed = rules.needs.thought.fed_under;
        assert!(fed < HUNGRY);
        let hungry_at = |world: &mut World, points: u32, was: bool| {
            world.bodies[0].condition.hunger = Gauge::at(points);
            pasts(world, &rules, id, was).2
        };
        assert!(
            !hungry_at(&mut world, HUNGRY - 1, false),
            "under the threshold, not yet"
        );
        assert!(hungry_at(&mut world, HUNGRY, false), "at the threshold");
        assert!(
            hungry_at(&mut world, HUNGRY - 1, true),
            "a mouthful does not feed it"
        );
        assert!(hungry_at(&mut world, fed, true), "nor the next");
        assert!(
            !hungry_at(&mut world, fed - 1, true),
            "fed under the content's point"
        );
        assert!(
            !hungry_at(&mut world, fed, false),
            "between the two, not hungry if it was not"
        );
        // Piloted beside a ripe bramble, hungry at 52: once its hunger
        // is under the threshold it is still hungry, and goes on eating.
        let (mut world, rules, id, mut brains) = by_a_ripe_bramble(HUNGRY + 2);
        let mut ticks = 0;
        while world.body(id).unwrap().condition().hunger.points() >= HUNGRY {
            run_valley(&mut world, &rules, &mut brains, 10);
            ticks += 10;
            assert!(ticks < 3000, "it never ate under the threshold");
        }
        assert!(
            brains.minds[&id].past.2,
            "under the threshold, still hungry"
        );
        let (_, decided) = run_valley(&mut world, &rules, &mut brains, 300);
        assert!(
            decided.iter().any(|(_, d)| d.why == Why::Hunger),
            "it goes on eating for hunger: {decided:?}"
        );
    }

    /// The repository's materials with the water's placeholders, the
    /// hands off: what the tests of water held in a hollow run under.
    fn wet_rules() -> Content {
        let mut rules = Content::from_ron(
            include_str!("../../../content/materials.ron"),
            crate::content::SAMPLE_SPAWNS,
            crate::content::SAMPLE_MOVEMENT,
            crate::content::SAMPLE_NEEDS,
        )
        .unwrap();
        rules.needs.hands.water = Some(crate::content::Water::placeholders());
        rules
    }

    #[test]
    fn water_in_a_hollow_carried_or_lying_in_sight_is_water_to_a_thirsty_body() {
        let rules = wet_rules();
        let mut world = field(64, 40, Pos::new(5, 5));
        let id = BodyId(1);
        let here = Pos::new(5, 5);
        let river = DrinkingPlace {
            stand: Pos::new(39, 5),
            water: Pos::new(40, 5),
        };
        // No hollow: nothing to say; it goes to the river as before.
        assert_eq!(
            hollow_to_drink(&world, &rules, (id, here), Some(river)),
            None
        );
        // An empty hollow lying beside it is no water.
        let bark = world.spawn_hollow("birch_bark", 200, Pos::new(9, 5), &rules);
        assert_eq!(
            hollow_to_drink(&world, &rules, (id, here), Some(river)),
            None
        );
        // With water, four tiles off, nearer than the river: it walks to it.
        world.pour_now(bark, 2000, &rules);
        assert_eq!(
            hollow_to_drink(&world, &rules, (id, here), Some(river)),
            Some(Intention::MoveTo {
                body: id,
                target: Pos::new(9, 5)
            })
        );
        // The river nearer than the hollow: the river, as before. Past its
        // sight of such things: not seen.
        let near = DrinkingPlace {
            stand: Pos::new(6, 5),
            water: Pos::new(6, 6),
        };
        assert_eq!(
            hollow_to_drink(&world, &rules, (id, here), Some(near)),
            None
        );
        assert_eq!(
            hollow_to_drink(&world, &rules, (id, Pos::new(1, 5)), Some(river)),
            None
        );
        // Within its reach: it drinks from it, whoever laid it there.
        assert_eq!(
            hollow_to_drink(&world, &rules, (id, Pos::new(8, 5)), Some(river)),
            Some(Intention::DrinkFrom {
                body: id,
                hollow: bark
            })
        );
        // One it carries comes first.
        let own = world.spawn_hollow("birch_bark", 200, here, &rules);
        world.queue(Intention::PickUp {
            body: id,
            item: own,
        });
        world.advance(1, &rules, &mut Vec::new());
        world.pour_now(own, 500, &rules);
        assert_eq!(
            hollow_to_drink(&world, &rules, (id, Pos::new(8, 5)), Some(river)),
            Some(Intention::DrinkFrom {
                body: id,
                hollow: own
            })
        );
        // Where water is no thing, nothing of this.
        let mut dry = rules.clone();
        dry.needs.hands.water = None;
        assert_eq!(hollow_to_drink(&world, &dry, (id, here), Some(river)), None);
    }

    #[test]
    fn a_thirsty_body_drinks_from_the_hollow_at_its_camp_rather_than_walk_to_the_river() {
        let rules = wet_rules();
        let mut world = field(64, 40, Pos::new(5, 5));
        let bark = world.spawn_hollow("birch_bark", 200, Pos::new(8, 6), &rules);
        world.pour_now(bark, 3000, &rules);
        thirst(&mut world, 60);
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, BodyId(1));
        let (mut all, mut events) = (Vec::new(), Vec::new());
        for _ in 0..200 {
            events.clear();
            world.step(&rules, &mut events);
            for (_, decision) in brains.think(&world, &rules, &events) {
                world.queue(decision.intention.clone());
            }
            all.extend(events.iter().cloned());
        }
        let drank: Vec<u32> = all
            .iter()
            .filter_map(|e| match e {
                Event::DrankFrom {
                    hollow,
                    ml,
                    carried: false,
                    ..
                } if *hollow == bark => Some(*ml),
                _ => None,
            })
            .collect();
        assert_eq!(drank.len(), 1, "one drink from the hollow: {drank:?}");
        assert!(world.bodies[0].condition.thirst.points() < THIRSTY);
        assert!(
            world.bodies[0].pos().x < 12,
            "it did not walk to the river: {:?}",
            world.bodies[0].pos()
        );
        assert_eq!(world.water_ml(bark, &rules), 3000 - drank[0]);
    }

    #[test]
    fn a_thirsty_body_walks_to_the_water_it_sees_and_drinks() {
        let mut world = field(64, 40, Pos::new(5, 5));
        thirst(&mut world, 60);
        let mut brains = piloted(&world);
        let (events, decided) = run(&mut world, &mut brains, 600);
        assert!(
            matches!(
                decided[0].1,
                Decision { intention: Intention::MoveTo { target, .. }, why: Why::Thirst } if target.x == 39
            ),
            "it walks to the bank: {:?}",
            decided[0]
        );
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::BodyDrank { at, .. } if at.x == 40)),
            "it drank at the river"
        );
        assert!(world.bodies[0].condition.thirst.points() < THIRSTY);
        assert!(
            decided.iter().any(|(_, d)| d.why == Why::Home),
            "and walks home after: {decided:?}"
        );
        let mind = brains.mind(BodyId(1)).unwrap();
        assert!(
            mind.drinking_places().count() >= 2,
            "it remembers the bank, a place a chunk"
        );
    }

    #[test]
    fn it_thinks_only_when_something_changes() {
        let mut world = field(64, 40, Pos::new(5, 5));
        let mut brains = piloted(&world);
        // Born: it thinks once; home by day, nothing pressing.
        let (_, decided) = run(&mut world, &mut brains, 1000);
        assert!(
            decided.is_empty(),
            "nothing to do at home by day: {decided:?}"
        );
        assert_eq!(
            brains.mind(BodyId(1)).unwrap().thoughts(),
            1,
            "its gauges rose, no threshold crossed"
        );
        // Thirst crosses the threshold: one more thought, a walk, in its
        // own tick (body 1: the next one, WAKE_SPREAD_SECONDS).
        thirst(&mut world, THIRSTY);
        let (_, decided) = run(&mut world, &mut brains, 2);
        assert_eq!(decided.len(), 1);
        assert_eq!(brains.mind(BodyId(1)).unwrap().thoughts(), 2);
    }

    #[test]
    fn knowing_no_water_it_goes_looking_and_finds_it() {
        // The river 150 tiles east: out of sight (60 on grass) from the camp.
        let mut world = field(200, 150, Pos::new(5, 5));
        thirst(&mut world, 60);
        let mut brains = piloted(&world);
        // Born at the camp it knows where the camp drinks: forgotten here,
        // to see it go looking.
        brains.minds.get_mut(&BodyId(1)).unwrap().water.clear();
        let (events, decided) = run(&mut world, &mut brains, 7000);
        assert_eq!(
            decided[0].1.why,
            Why::Explore,
            "nothing known: it goes looking"
        );
        assert!(
            events.iter().any(|e| matches!(e, Event::BodyDrank { .. })),
            "and drinks within the day: {:?}",
            decided.iter().map(|(_, d)| d.why).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_hungry_body_eats_the_food_it_saw() {
        let mut world = field(64, 60, Pos::new(5, 5));
        let berries = world.spawn_item("berries", 100, Pos::new(15, 9));
        world.bodies[0].condition.deficit_j =
            u64::from(HUNGRY + 10) * u64::from(rules().needs.kj_per_hunger_point) * 1000;
        world.bodies[0].condition.hunger = Gauge::at(HUNGRY + 10);
        let mut brains = piloted(&world);
        let (events, decided) = run(&mut world, &mut brains, 600);
        assert_eq!(decided[0].1.why, Why::Hunger);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::BodyAte { item, .. } if *item == berries)),
            "it ate the berries: {decided:?}"
        );
    }

    #[test]
    fn at_night_it_walks_home_and_sleeps_there() {
        let mut world = field(64, 60, Pos::new(30, 30));
        let mut brains = piloted(&world);
        // Born away from the camp by day: home first.
        let (_, decided) = run(&mut world, &mut brains, 1);
        assert_eq!(decided[0].1.why, Why::Home);
        let (events, decided) = run(&mut world, &mut brains, 7200);
        assert!(events.iter().any(|e| matches!(e, Event::NightFell { .. })));
        assert!(
            decided
                .iter()
                .any(|(_, d)| d.why == Why::Night && matches!(d.intention, Intention::Sleep { .. })),
            "it sleeps at night: {decided:?}"
        );
        let at = world.bodies[0].pos();
        assert!(
            (at.x - 5).abs() <= HOME_TILES && (at.y - 5).abs() <= HOME_TILES,
            "at home: {at:?}"
        );
    }

    #[test]
    fn the_way_it_came_keeps_a_point_a_step_cuts_its_loops_and_starts_again_at_home() {
        let map = Map::filled(2100, 40, Terrain::Grass);
        let mut mind = Mind::new(Pos::new(5, 5));
        for x in 5..=60 {
            mind.walked_to(&map, Pos::new(x, 5));
        }
        assert_eq!(
            mind.trail,
            vec![Pos::new(21, 5), Pos::new(37, 5), Pos::new(53, 5)]
        );
        // Back on a point kept: the loop is cut there.
        for x in (37..60).rev() {
            mind.walked_to(&map, Pos::new(x, 5));
        }
        assert_eq!(mind.trail, vec![Pos::new(21, 5), Pos::new(37, 5)]);
        // A long way is kept whole, never halved (the quick memory of the
        // trip, 25 November 2026).
        for x in 38..2000 {
            mind.walked_to(&map, Pos::new(x, 5));
        }
        assert_eq!(mind.trail.len(), (1997 - 21) / 16 + 1, "a point a step");
        assert!(mind.trail.windows(2).all(|w| w[1].x - w[0].x == 16));
        // On its way home it only cuts its way, never adds to it.
        let before = mind.trail.clone();
        mind.doing = Doing::Home;
        mind.walked_to(&map, Pos::new(1000, 30));
        assert_eq!(mind.trail, before);
        mind.doing = Doing::Nothing;
        // Home again: a new way.
        mind.walked_to(&map, Pos::new(6, 6));
        assert_eq!(mind.trail, Vec::new());
        // Another home, another way.
        mind.walked_to(&map, Pos::new(40, 5));
        mind.ways.home = Pos::new(40, 40);
        mind.walked_to(&map, Pos::new(40, 5));
        assert_eq!(mind.trail, vec![Pos::new(40, 5)]);
    }

    #[test]
    fn the_way_of_a_trip_is_never_cut_across_water_and_thinned_only_along_clear_lines() {
        // A river at x = 50: out along its west bank, over the ford at the
        // south, back up its east bank. The east bank passes within a step
        // of the west bank's points, across the water: never cut there.
        let mut map = Map::filled(200, 200, Terrain::Grass);
        for y in 0..190 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        let mut mind = Mind::new(Pos::new(40, 5));
        for y in 5..=195 {
            mind.walked_to(&map, Pos::new(42, y));
        }
        for x in 42..=54 {
            mind.walked_to(&map, Pos::new(x, 195));
        }
        for y in (20..=195).rev() {
            mind.walked_to(&map, Pos::new(54, y));
        }
        let west = mind.trail.iter().filter(|p| p.x == 42).count();
        assert_eq!(west, 11, "the west bank kept whole: {:?}", mind.trail);
        assert!(mind.trail.last().is_some_and(|p| p.x == 54 && p.y < 40));
        // Past its bound, the points whose neighbours see each other go
        // first, never one whose loss would cross the river.
        let mut long = mind.clone();
        long.trail = (0..=TRAIL_MAX)
            .map(|i| {
                let i = i32::try_from(i).unwrap();
                Pos::new(if i % 2 == 0 { 42 } else { 45 }, 1 + (i % 180))
            })
            .collect();
        thin_way(&map, &mut long.trail);
        assert!(long.trail.len() <= TRAIL_MAX * 3 / 4);
        // A zigzag between two rows of water, each point dry: no point's
        // neighbours see each other, so the oldest go, the latest kept.
        let n = i32::try_from(TRAIL_MAX).unwrap() + 1;
        let mut rows = Map::filled(u32::try_from(3 * n + 20).unwrap(), 30, Terrain::Grass);
        for x in 0..3 * n + 20 {
            rows.set(Pos::new(x, 10), Terrain::Water);
            rows.set(Pos::new(x, 20), Terrain::Water);
        }
        let zigzag: Vec<Pos> = (0..n)
            .map(|i| Pos::new(10 + 3 * i, if i % 2 == 0 { 10 } else { 20 }))
            .collect();
        for &p in &zigzag {
            rows.set(p, Terrain::Grass);
        }
        let mut wide = mind.clone();
        wide.trail.clone_from(&zigzag);
        thin_way(&rows, &mut wide.trail);
        assert_eq!(wide.trail.len(), TRAIL_MAX * 3 / 4);
        assert_eq!(wide.trail.last(), zigzag.last());
        assert!(wide.trail.windows(2).all(|w| w[0].y != w[1].y));
    }

    #[test]
    fn stopped_short_of_its_camp_it_walks_back_the_way_it_came_then_lies_down_at_night() {
        let rules = rules();
        let mut world = field(64, 30, Pos::new(40, 10));
        let mut brains = piloted(&world);
        let id = world.bodies[0].id();
        let mind = brains.minds.get_mut(&id).unwrap();
        let way = vec![Pos::new(20, 60), Pos::new(40, 60)];
        (mind.trail, mind.trail_home) = (way, mind.ways.home);
        // Stopped by the river on its way home: back the way it came, the
        // latest point first.
        (mind.doing, mind.stopped) = (Doing::Home, true);
        let back = decide_alone(&world, &rules, id, mind).expect("it walks back");
        let to = |target| Intention::MoveTo { body: id, target };
        assert_eq!(back.intention, to(Pos::new(40, 60)));
        // There (or stopped short of it): the point before.
        mind.stopped = true;
        let back = decide_alone(&world, &rules, id, mind).expect("on back");
        assert_eq!(back.intention, to(Pos::new(20, 60)));
        // Its way all walked back: home from there.
        mind.stopped = true;
        let home = decide_alone(&world, &rules, id, mind).expect("home");
        assert_eq!(home.intention, to(mind.ways.home));
        // Still stopped: by day it waits for a change, as before.
        mind.stopped = true;
        assert!(decide_alone(&world, &rules, id, mind).is_none());
        assert_eq!(mind.doing, Doing::Nothing);
        // At night, stopped with no way it knows, it lies down there
        // rather than stand awake till dawn.
        let mut events = Vec::new();
        while !world.is_night(&rules) {
            world.advance(50, &rules, &mut events);
        }
        for body in &mut world.bodies {
            (body.condition.thirst, body.condition.hunger) = (Gauge::at(0), Gauge::at(0));
        }
        let mind = brains.minds.get_mut(&id).unwrap();
        (mind.doing, mind.stopped) = (Doing::Home, true);
        let night = decide_alone(&world, &rules, id, mind).expect("it lies down");
        assert_eq!(night.intention, Intention::Sleep { body: id });
    }

    /// A field of 128 tiles, a lake from x 40 to 47 down to y 99, a body
    /// at `at`, its homes `a` (10, 50) and `b` (90, 50) on either side.
    fn lake_between(at: Pos) -> (World, Pos, Pos) {
        let mut map = Map::filled(128, 128, Terrain::Grass);
        for x in 40..48 {
            for y in 0..100 {
                map.set(Pos::new(x, y), Terrain::Water);
            }
        }
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        world.spawn_body(at);
        (world, Pos::new(10, 50), Pos::new(90, 50))
    }

    /// `mind` walks from `from` along `legs`, tile by tile, each leg
    /// straight along x or y.
    fn walk_legs(map: &Map, mind: &mut Mind, from: Pos, legs: &[Pos]) {
        let mut at = from;
        for &to in legs {
            while at != to {
                at = Pos::new(at.x + (to.x - at.x).signum(), at.y + (to.y - at.y).signum());
                mind.walked_to(map, at);
            }
        }
    }

    #[test]
    fn a_body_walks_back_between_its_homes_by_the_way_it_walked_round_the_water() {
        // The project lead, 30 November 2026: "Dans un cerveau, on ne part
        // pas en ligne droite. On se souvient du chemin pour aller à tel
        // endroit". It walked from its home A to its new home B round the
        // lake; its home going back to A, it sets off by that way, never
        // straight into the lake.
        let rules = trips_rules(0);
        let (world, a, b) = lake_between(Pos::new(90, 50));
        let map = world.map();
        assert!(!clear_line(map, b, a), "the straight line is barred");
        let id = world.bodies[0].id();
        let mut brains = piloted_with(&world, &rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        (mind.ways.home, mind.trail_home, mind.home_ways.left_home) = (a, a, a);
        // Its home moves to B: it walks there round the lake's end.
        mind.ways.home = b;
        walk_legs(
            map,
            mind,
            a,
            &[Pos::new(10, 110), Pos::new(90, 110), Pos::new(90, 50)],
        );
        mind.sync_trail(map, &rules, b);
        assert!(!mind.home_ways.open, "at its new home the way is walked");
        assert_eq!(mind.home_ways.left_home, a);
        let way = mind.home_ways.left.clone();
        assert!(way.len() >= 2, "{way:?}");
        assert!(way.len() < 25, "kept coarse: {way:?}");
        assert!(way.windows(2).all(|w| clear_line(map, w[0], w[1])));
        // Its home goes back to A (a trial given up): by the way it walked,
        // the latest point first, then point by point, then home.
        mind.ways.home = a;
        let mut news = Vec::new();
        let (mut bearers, mut shores) = (Placed::new(), Lru::new(BEARER_CHUNKS));
        let mut food = food_now(&world, &rules);
        let mut memory = Store::new();
        let mut land = Land {
            groups: &mut BTreeMap::new(),
            bearers: &mut bearers,
            shores: &mut shores,
            food: &mut food,
            memory: &mut memory,
            news: &mut news,
            reserves: &mut pooling::Reserves::default(),
        };
        let first = decide(&world, &rules, &mut land, id, mind, 7).expect("it sets off");
        let mut targets = vec![match first.intention {
            Intention::MoveTo { target, .. } => target,
            other => panic!("{other:?}"),
        }];
        assert_ne!(targets[0], a, "not straight into the lake");
        assert_eq!(Some(targets[0]), way.last().copied());
        assert!(news.iter().any(|n| matches!(n, News::WayRemembered { .. })));
        for _ in 0..=way.len() {
            mind.stopped = true;
            match decide_alone(&world, &rules, id, mind).map(|d| d.intention) {
                Some(Intention::MoveTo { target, .. }) => targets.push(target),
                other => panic!("{other:?}"),
            }
            if targets.last() == Some(&a) {
                break;
            }
        }
        assert_eq!(targets.last(), Some(&a), "{targets:?}");
        let mut legs = vec![b];
        legs.extend(&targets);
        assert!(
            legs.windows(2).all(|w| clear_line(map, w[0], w[1])),
            "no leg into the lake: {legs:?}"
        );
    }

    #[test]
    fn with_no_way_walked_between_its_homes_a_body_walks_home_straight_as_before() {
        let rules = trips_rules(0);
        let (world, a, b) = lake_between(Pos::new(90, 50));
        let id = world.bodies[0].id();
        let mut brains = piloted_with(&world, &rules);
        let mind = brains.minds.get_mut(&id).unwrap();
        // Its home was B; it never walked from A: its home now A.
        (mind.ways.home, mind.trail_home, mind.home_ways.left_home) = (b, b, b);
        mind.ways.home = a;
        let walk = decide_alone(&world, &rules, id, mind).expect("it goes home");
        assert_eq!(
            walk.intention,
            Intention::MoveTo {
                body: id,
                target: a
            }
        );
        assert!(!mind.home_ways.remembered);
        // Stopped by the lake, no way it came: it waits for a change.
        mind.stopped = true;
        assert!(decide_alone(&world, &rules, id, mind).is_none());
        assert_eq!(mind.doing, Doing::Nothing);
    }

    #[test]
    fn a_sleeper_wakes_only_when_parched() {
        let mut world = field(64, 40, Pos::new(5, 5));
        // Asleep and tired, short of collapsed: it would sleep on (a rested
        // body wakes with the day).
        world.bodies[0].condition.asleep = true;
        world.bodies[0].condition.fatigue = Gauge::at(COLLAPSED - 10);
        thirst(&mut world, THIRSTY + 5);
        let mut brains = piloted(&world);
        let (_, decided) = run(&mut world, &mut brains, 10);
        assert!(decided.is_empty(), "thirsty but not parched: it sleeps on");
        thirst(&mut world, PARCHED);
        let (events, decided) = run(&mut world, &mut brains, 600);
        assert_eq!(
            decided[0].1.why,
            Why::Thirst,
            "parched: it gets up and goes to drink"
        );
        assert!(events.iter().any(|e| matches!(e, Event::BodyDrank { .. })));
    }

    #[test]
    fn collapsed_of_fatigue_it_stays_down_until_it_has_slept_some_then_drinks() {
        // A field of 140 tiles, the river down column 130, the body at
        // the camp (5, 5) parched and a point short of collapsing: it sets
        // off for the water it knows, collapses on the way (the world lays
        // it down at full fatigue), and lies there until its fatigue is
        // under `COLLAPSED`, asked nothing meanwhile; then it rises, walks
        // on and drinks (22 November 2026: three bodies of the vivarium
        // died of thirst standing, woken at every tick by their pilot).
        let mut world = field(140, 130, Pos::new(5, 5));
        thirst(&mut world, PARCHED + 5);
        world.bodies[0].condition.fatigue = Gauge::at(99);
        let mut brains = piloted(&world);
        let id = world.bodies[0].id();
        // Awake a point of fatigue: 60 ticks at 120 points a day of 7,200.
        let (events, decided) = run(&mut world, &mut brains, 70);
        assert_eq!(decided.len(), 1, "one walk to the water: {decided:?}");
        assert!(matches!(decided[0].1.intention, Intention::MoveTo { .. }));
        let body = world.body(id).unwrap();
        let c = body.condition();
        assert!(
            c.asleep && c.fatigue.points() >= COLLAPSED,
            "laid down at full fatigue, resting since: {:?}",
            c.summary()
        );
        assert!(!body.is_walking(), "collapsed on its way");
        let collapsed_at = body.pos();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::BodyStopped { .. }))
        );
        // A tenth of the gauge takes 240 ticks at 300 points a day asleep.
        let (_, decided) = run(&mut world, &mut brains, 200);
        assert!(decided.is_empty(), "it stays down: {decided:?}");
        let body = world.body(id).unwrap();
        assert!(body.condition().asleep && body.pos() == collapsed_at);
        let (events, decided) = run(&mut world, &mut brains, 700);
        assert!(
            events.iter().any(|e| matches!(e, Event::BodyDrank { .. })),
            "risen under {COLLAPSED}, it walked on and drank: {decided:?}"
        );
        let drink = decided
            .iter()
            .position(|(_, d)| matches!(d.intention, Intention::Drink { .. }))
            .expect("a drink");
        assert!(drink <= 2, "a walk or two, then the drink: {decided:?}");
    }

    #[test]
    fn the_same_world_gives_the_same_thoughts_and_the_dead_are_forgotten() {
        let twice = || {
            let mut world = field(200, 150, Pos::new(5, 5));
            world.spawn_body(Pos::new(6, 5));
            thirst(&mut world, 60);
            let mut brains = piloted(&world);
            run(&mut world, &mut brains, 3000).1
        };
        assert_eq!(twice(), twice());
        let mut world = field(64, 40, Pos::new(5, 5));
        let mut brains = piloted(&world);
        world.bodies[0].condition.vitality = Gauge::at(0);
        run(&mut world, &mut brains, 1);
        assert!(brains.mind(BodyId(1)).is_none());
    }

    #[test]
    fn born_at_the_camp_it_knows_where_the_camp_drinks() {
        // The river 150 tiles east, out of sight of the camp.
        let mut world = field(200, 150, Pos::new(5, 5));
        thirst(&mut world, 60);
        let mut brains = piloted(&world);
        let places: Vec<_> = brains
            .mind(BodyId(1))
            .unwrap()
            .drinking_places()
            .copied()
            .collect();
        assert_eq!(
            places,
            vec![DrinkingPlace {
                stand: Pos::new(149, 5),
                water: Pos::new(150, 5)
            }]
        );
        let (events, decided) = run(&mut world, &mut brains, 400);
        assert_eq!(decided[0].1.why, Why::Thirst, "it walks straight there");
        assert!(events.iter().any(|e| matches!(e, Event::BodyDrank { .. })));
    }

    #[test]
    fn going_looking_it_walks_out_of_the_camp_in_rings() {
        let world = field(1000, 999, Pos::new(5, 5));
        let mut mind = Mind::new(Pos::new(5, 5));
        let targets: Vec<Pos> = (0..16)
            .map(|_| {
                match explore(
                    world.map(),
                    &rules(),
                    BodyId(1),
                    Pos::new(500, 500),
                    &mut mind,
                    (7, 0, 0),
                    Why::Thirst,
                )
                .intention
                {
                    Intention::MoveTo { target, .. } => target,
                    other => panic!("{other:?}"),
                }
            })
            .collect();
        let ring = |p: Pos| (p.x - 5).abs().max((p.y - 5).abs());
        assert!(
            targets[..8].iter().all(|p| ring(*p) <= 60),
            "the first ring a sight wide: {targets:?}"
        );
        assert!(
            targets[8..].iter().any(|p| ring(*p) > 60)
                && targets[8..].iter().all(|p| ring(*p) <= 120),
            "the second twice as wide: {targets:?}"
        );
    }

    #[test]
    fn the_spiral_starts_again_by_the_camp_each_day() {
        let world = field(1000, 999, Pos::new(5, 5));
        let mut mind = Mind::new(Pos::new(5, 5));
        let leg = |mind: &mut Mind, day: u64| match explore(
            world.map(),
            &rules(),
            BodyId(1),
            Pos::new(500, 500),
            mind,
            (7, day, 0),
            Why::Hunger,
        )
        .intention
        {
            Intention::MoveTo { target, .. } => target,
            other => panic!("{other:?}"),
        };
        let ring = |p: Pos| (p.x - 5).abs().max((p.y - 5).abs());
        let first = leg(&mut mind, 3);
        for _ in 0..40 {
            leg(&mut mind, 3);
        }
        assert!(ring(leg(&mut mind, 3)) > 60 * 5, "rings widen within a day");
        let next_day = leg(&mut mind, 4);
        assert_eq!(next_day, first, "the next day starts by the camp again");
        assert!(ring(next_day) <= 60);
    }

    #[test]
    fn a_leg_that_found_nothing_is_known_bare_and_the_next_day_starts_beyond_it() {
        let world = field(1000, 999, Pos::new(500, 500));
        let camp = Pos::new(500, 500);
        let mut mind = Mind::new(camp);
        let leg = |mind: &mut Mind, here: Pos, (day, comings): (u64, u32), need: Why| match explore(
            world.map(),
            &rules(),
            BodyId(1),
            here,
            mind,
            (7, day, comings),
            need,
        )
        .intention
        {
            Intention::MoveTo { target, .. } => target,
            other => panic!("{other:?}"),
        };
        let ring = |p: Pos| (p.x - camp.x).abs().max((p.y - camp.y).abs());
        // Day 3: its first leg, a sight out; there it looks again for food:
        // that way is known bare to its end.
        let first = leg(&mut mind, camp, (3, 0), Why::Hunger);
        assert_eq!(ring(first), 60);
        let second = leg(&mut mind, first, (3, 0), Why::Hunger);
        assert_eq!(ring(second), 60, "the next way is not known bare");
        let dir = octant(first.x - camp.x, first.y - camp.y);
        assert_eq!(mind.bare.tiles[dir], 60);
        assert!(
            mind.bare
                .holds(Pos::new(first.x.midpoint(camp.x), first.y.midpoint(camp.y)))
        );
        // Stopped short of the second leg: not known bare.
        let third = leg(&mut mind, Pos::new(800, 800), (3, 0), Why::Hunger);
        let second_dir = octant(second.x - camp.x, second.y - camp.y);
        assert_eq!(mind.bare.tiles[second_dir], 0);
        assert_ne!(third, second);
        // The next day: the spiral starts by the camp again, but that way
        // goes straight beyond what it knows bare.
        let next = leg(&mut mind, camp, (4, 0), Why::Hunger);
        assert_eq!(octant(next.x - camp.x, next.y - camp.y), dir);
        assert_eq!(ring(next), 120, "beyond the bare land");
        // Looking for water, the bare land does not count.
        let mut thirsty = mind.clone();
        thirsty.walks_day = 0;
        assert_eq!(ring(leg(&mut thirsty, camp, (5, 0), Why::Thirst)), 60);
        // A crop came on: what was bare may bear again.
        let fresh = leg(&mut mind, camp, (5, 1), Why::Hunger);
        assert_eq!(ring(fresh), 60);
        assert!(!mind.bare.any());
        // Another camp: what was bare around the old one is forgotten.
        mind.bare.tiles[dir] = 60;
        mind.ways.home = Pos::new(300, 300);
        mind.bare.fade(mind.ways.home, 1);
        assert!(!mind.bare.any());
    }

    /// The content with the trips' choice always out (`percent` 100) or
    /// never (0), whatever the will.
    fn trips_rules(percent: u32) -> Content {
        let mut rules = rules();
        rules.needs.trips = crate::content::Trips {
            stay_percent_by_will: vec![(0, percent)],
            go_on_percent_by_will: vec![(0, percent)],
            sleep_out_percent: 0,
            choice_beyond_minutes: 30,
        };
        rules
    }

    #[test]
    fn at_its_point_of_no_return_a_body_chooses_by_what_it_perceives() {
        let rules = trips_rules(100);
        let camp = Pos::new(5, 5);
        let mut world = field(1000, 999, Pos::new(600, 5));
        let id = world.bodies[0].id();
        let mut events = Vec::new();
        let turn = |world: &World, rules: &Content, mind: &mut Mind, hungry: bool| {
            let body = world.body(id).unwrap();
            let mut news = Vec::new();
            let food = food_now(world, rules);
            trip_turn(
                world,
                rules,
                (id, body, body.pos()),
                mind,
                (&food, 7, hungry),
                &mut news,
            );
            news
        };
        // In the morning, far but with the day before it: nothing to
        // choose yet, a tick to look again at.
        let mut mind = Mind::new(camp);
        assert_eq!(turn(&world, &rules, &mut mind, false), Vec::new());
        let at = mind.turn_at.expect("a tick to look again");
        assert!(at > world.tick().0);
        // Until the walk home takes the rest of the light.
        while past_no_return(
            &world,
            &rules,
            world.body(id).unwrap(),
            (Pos::new(600, 5), camp),
        )
        .is_err()
        {
            world.advance(10, &rules, &mut events);
        }
        assert!(!world.is_night(&rules));
        assert!(world.tick().0 >= at, "never earlier than it looked");
        let chosen = |hungry: bool, mind: &mut Mind| {
            let news = turn(&world, &rules, mind, hungry);
            match news[..] {
                [News::Turned { choice, when, .. }] => (choice, when),
                ref other => panic!("{other:?}"),
            }
        };
        // Hungry, no food in sight: home.
        let mut mind = Mind::new(camp);
        assert_eq!(
            chosen(true, &mut mind),
            (TripChoice::Home, TripWhen::NoReturn)
        );
        assert!(!mind.on_trip(today(&world)));
        // Once a day.
        assert_eq!(turn(&world, &rules, &mut mind, false), Vec::new());
        // Not hungry, no food in sight: it goes on.
        let mut mind = Mind::new(camp);
        assert_eq!(chosen(false, &mut mind).0, TripChoice::On);
        assert!(mind.on_trip(today(&world)));
        // Food in sight: it stays, hungry or not.
        let mut mind = Mind::new(camp);
        mind.food.insert(ItemId(1), Pos::new(605, 6));
        assert_eq!(chosen(true, &mut mind).0, TripChoice::Stay);
        // The timid by the content's chance (0 here): home, food or not.
        let never = trips_rules(0);
        let mut mind = Mind::new(camp);
        mind.food.insert(ItemId(1), Pos::new(605, 6));
        let news = turn(&world, &never, &mut mind, false);
        assert!(matches!(
            news[..],
            [News::Turned {
                choice: TripChoice::Home,
                ..
            }]
        ));
        // Its way to sleep out raises the chance.
        let mut way = never.clone();
        way.needs.trips.sleep_out_percent = 100;
        let mut mind = Mind::new(camp);
        mind.ways.sleep_out = true;
        let news = turn(&world, &way, &mut mind, false);
        assert!(matches!(
            news[..],
            [News::Turned {
                choice: TripChoice::On,
                ..
            }]
        ));
        // Off: nobody chooses.
        let mut off = rules.clone();
        off.needs.trips = crate::content::Trips::default();
        let mut mind = Mind::new(camp);
        assert_eq!(turn(&world, &off, &mut mind, false), Vec::new());
    }

    #[test]
    fn out_on_a_trip_it_sleeps_where_it_stands_and_chooses_again_each_morning() {
        let rules = trips_rules(100);
        let camp = Pos::new(5, 5);
        let mut world = field(1000, 999, Pos::new(600, 5));
        let id = world.bodies[0].id();
        let mut events = Vec::new();
        // By day, out by its choice while walking home: it stops there.
        let mut stay = Mind::new(camp);
        stay.out = Some((today(&world), TripChoice::Stay));
        world.queue(Intention::MoveTo {
            body: id,
            target: camp,
        });
        world.step(&rules, &mut events);
        let here = world.body(id).unwrap().pos();
        assert!(world.body(id).unwrap().is_walking());
        let stops = decide_alone(&world, &rules, id, &mut stay).expect("it stops");
        assert_eq!(
            stops.intention,
            Intention::MoveTo {
                body: id,
                target: here
            }
        );
        world.queue(stops.intention);
        world.step(&rules, &mut events);
        let mut mind = Mind::new(camp);
        mind.out = Some((today(&world), TripChoice::On));
        mind.trip_from = Some(today(&world));
        while !world.is_night(&rules) {
            world.advance(50, &rules, &mut events);
        }
        for body in &mut world.bodies {
            (body.condition.thirst, body.condition.hunger) = (Gauge::at(0), Gauge::at(0));
        }
        let night = decide_alone(&world, &rules, id, &mut mind).expect("it lies down");
        assert_eq!(night.intention, Intention::Sleep { body: id });
        // Without the trip, it walks home in the dark, as before.
        let mut day_trip = Mind::new(camp);
        let home = decide_alone(&world, &rules, id, &mut day_trip).expect("home");
        assert_eq!(
            home.intention,
            Intention::MoveTo {
                body: id,
                target: camp
            }
        );
        // The next morning, its first thought away: it chooses again.
        while world.is_night(&rules) {
            world.advance(50, &rules, &mut events);
        }
        for body in &mut world.bodies {
            (body.condition.thirst, body.condition.hunger) = (Gauge::at(0), Gauge::at(0));
            body.condition.asleep = false;
        }
        let body = world.body(id).unwrap();
        let mut news = Vec::new();
        let food = food_now(&world, &rules);
        trip_turn(
            &world,
            &rules,
            (id, body, body.pos()),
            &mut mind,
            (&food, 7, false),
            &mut news,
        );
        assert!(matches!(
            news[..],
            [News::Turned {
                choice: TripChoice::On,
                when: TripWhen::Morning,
                nights: 1,
                ..
            }]
        ));
        // Home again, the trip is over.
        mind.out = None;
        let mut at_home = field(1000, 999, Pos::new(6, 6));
        at_home.advance(world.tick().0, &rules, &mut events);
        let body = at_home.body(id).unwrap();
        trip_turn(
            &at_home,
            &rules,
            (id, body, body.pos()),
            &mut mind,
            (&food, 7, false),
            &mut news,
        );
        assert_eq!(mind.trip_from, None);
    }

    #[test]
    fn going_on_it_looks_on_from_where_it_stands_outward_beyond_the_bare_land() {
        let world = field(1000, 999, Pos::new(300, 100));
        let camp = Pos::new(100, 100);
        let mut mind = Mind::new(camp);
        mind.out = Some((4, TripChoice::On));
        let leg = |mind: &mut Mind, here: Pos, need: Why| match explore(
            world.map(),
            &rules(),
            BodyId(1),
            here,
            mind,
            (7, 4, 0),
            need,
        )
        .intention
        {
            Intention::MoveTo { target, .. } => target,
            other => panic!("{other:?}"),
        };
        // East of its camp: on east, a sight farther, from where it stands.
        assert_eq!(
            leg(&mut mind, Pos::new(300, 100), Why::Explore),
            Pos::new(360, 100)
        );
        // The land known bare out to 400 tiles that way: beyond it.
        let mut bare = Mind::new(camp);
        bare.out = Some((4, TripChoice::On));
        bare.bare.tiles[octant(1, 0)] = 400;
        assert_eq!(
            leg(&mut bare, Pos::new(300, 100), Why::Hunger),
            Pos::new(560, 100)
        );
        // South-west of its camp: on south-west (clamped to the map).
        assert_eq!(
            leg(&mut mind, Pos::new(40, 160), Why::Explore),
            Pos::new(0, 220)
        );
        // Not going on: the spiral round the camp, as before.
        let mut day = Mind::new(camp);
        let spiral = leg(&mut day, Pos::new(300, 100), Why::Hunger);
        assert!((spiral.x - camp.x).abs().max((spiral.y - camp.y).abs()) <= 60);
    }

    #[test]
    fn within_half_an_hour_of_home_it_does_not_choose_and_walks_home_even_at_night() {
        let rules = trips_rules(100);
        let camp = Pos::new(5, 5);
        let near = Pos::new(105, 5);
        let mut world = field(1000, 999, near);
        let id = world.bodies[0].id();
        let body = world.body(id).unwrap();
        // 100 tiles: within half an hour (30 game minutes of a 7,200 s
        // day are 150 s, some 214 tiles at its pace); 600 tiles: beyond.
        let tiles = choice_tiles(&world, &rules, body);
        assert!((100..600).contains(&tiles), "{tiles}");
        assert!(!beyond_choice(&world, &rules, body, (near, camp)));
        assert!(beyond_choice(
            &world,
            &rules,
            body,
            (Pos::new(605, 5), camp)
        ));
        let mut events = Vec::new();
        while past_no_return(&world, &rules, world.body(id).unwrap(), (near, camp)).is_err() {
            world.advance(5, &rules, &mut events);
        }
        assert!(!world.is_night(&rules));
        // Past its point of no return, but near: no choice, and a trip
        // it was on is over.
        let mut mind = Mind::new(camp);
        mind.trip_from = Some(today(&world).saturating_sub(1));
        let body = world.body(id).unwrap();
        let mut news = Vec::new();
        let food = food_now(&world, &rules);
        trip_turn(
            &world,
            &rules,
            (id, body, near),
            &mut mind,
            (&food, 7, false),
            &mut news,
        );
        assert_eq!(news, Vec::new());
        assert_eq!(mind.trip_from, None);
        // At night, out on a trip or by its way to sleep out, it walks
        // home in the dark from here.
        while !world.is_night(&rules) {
            world.advance(50, &rules, &mut events);
        }
        for body in &mut world.bodies {
            (body.condition.thirst, body.condition.hunger) = (Gauge::at(0), Gauge::at(0));
        }
        let home = Intention::MoveTo {
            body: id,
            target: camp,
        };
        let mut trip = Mind::new(camp);
        trip.out = Some((today(&world), TripChoice::Stay));
        assert_eq!(
            decide_alone(&world, &rules, id, &mut trip)
                .unwrap()
                .intention,
            home
        );
        let mut way = Mind::new(camp);
        way.ways.sleep_out = true;
        assert_eq!(
            decide_alone(&world, &rules, id, &mut way)
                .unwrap()
                .intention,
            home
        );
        // Without the trips' content, its way lays it down as before.
        let mut off = rules.clone();
        off.needs.trips = crate::content::Trips::default();
        let mut way = Mind::new(camp);
        way.ways.sleep_out = true;
        assert_eq!(
            decide_alone(&world, &off, id, &mut way).unwrap().intention,
            Intention::Sleep { body: id }
        );
    }

    #[test]
    fn a_camp_known_bare_around_weighs_less_against_a_place_lived_on_a_trip() {
        let mut rules = rules();
        rules.needs.trials.home_nights_by_will = vec![(0, 3), (70, 1)];
        let world = field(256, 250, Pos::new(5, 5));
        // Home (0, 0), fed by the grove (0, 0) by the camp and by the
        // grove (4, 4) far out; the place (8, 8) slept at once on a trip,
        // fed by the same two.
        let mut mind = Mind::new(Pos::new(5, 5));
        let day = |water: PlaceKey| {
            vec![
                picked((0, 0), 0, 1000),
                picked((4, 4), 0, 1000),
                drank(water, 0, 1000),
            ]
        };
        lived_at(
            &mut mind,
            (0, 0),
            3,
            &night_with([0; SENSES], 0, day((0, 0))),
            1000,
        );
        lived_at(
            &mut mind,
            (8, 8),
            1,
            &night_with([0; SENSES], 0, day((8, 8))),
            1000,
        );
        for l in mind
            .lived
            .iter_mut()
            .filter(|l| !l.grove && l.place == (8, 8))
        {
            l.surprise_max = 1000;
        }
        mind.will = 90;
        mind.walk_kilotile = 830;
        let best = |mind: &Mind| lived_best(&world, &rules, &Store::new(), mind).map(|c| c.gain);
        let before = best(&mind);
        // The land by the camp found bare this season: the grove (0, 0)
        // gives nothing now; the grove (4, 4) far out weighs more than
        // the home.
        let toward = octant(16 - 5, 16 - 5);
        mind.bare.tiles[toward] = 40;
        let after = best(&mind);
        assert!(
            after.is_some_and(|a| before.is_none_or(|b| a > b)),
            "{before:?} → {after:?}"
        );
        // Known bare around another camp: nothing changes.
        mind.bare.home = Pos::new(200, 200);
        assert_eq!(best(&mind), before);
    }

    #[test]
    fn a_day_ended_away_from_any_fire_surprises_against_its_own_usual_days() {
        let rules = moving_rules();
        let (world, mut brains) = camp_of(3, &rules);
        let day = u32::try_from(today(&world)).unwrap() - 1;
        let season = usize::from(season_of_day(&world, u64::from(day)).min(3));
        // 1 and 2 gathered away 1.2 days of need; 2 is at the fire, 1 lay
        // down out on its trip; both usually gather half a day.
        yesterdays(&mut brains, day, &[(1, false, 1200), (2, false, 1200)]);
        for id in [1, 2] {
            let mind = brains.minds.get_mut(&BodyId(id)).unwrap();
            mind.usual[season] = Usual {
                gathered: 500_000,
                weight: 1000,
                ..Usual::default()
            };
        }
        let circles = vec![(Pos::new(8, 8), vec![BodyId(2), BodyId(3)])];
        brains.away_surprise(&world, &rules, &circles);
        let surprised = |brains: &Brains, id: u32| {
            brains.minds[&BodyId(id)]
                .lived
                .iter()
                .filter(|l| l.grove && l.place == (0, 0))
                .map(|l| l.surprise_max)
                .max()
                .unwrap_or(0)
        };
        assert_eq!(surprised(&brains, 1), 700);
        assert_eq!(surprised(&brains, 2), 0, "at a fire, the fire judges");
        assert!(matches!(
            brains.news()[..],
            [News::Surprised {
                body: BodyId(1),
                stayers: 0,
                ..
            }]
        ));
    }

    #[test]
    fn each_body_goes_home_to_its_own_camp() {
        let mut world = field(200, 100, Pos::new(5, 5));
        world.spawn_body(Pos::new(150, 150));
        let rules = rules();
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, BodyId(1));
        brains.adopt_at(&world, &rules, BodyId(2), Pos::new(150, 150));
        assert_eq!(brains.mind(BodyId(2)).unwrap().home(), Pos::new(150, 150));
        // Its own camp's water: the river at column 100, the bank at 101.
        let places: Vec<_> = brains
            .mind(BodyId(2))
            .unwrap()
            .drinking_places()
            .copied()
            .collect();
        assert_eq!(
            places,
            vec![DrinkingPlace {
                stand: Pos::new(101, 150),
                water: Pos::new(100, 150)
            }]
        );
        world.bodies[1].condition.thirst = Gauge::at(60);
        let (events, _) = run(&mut world, &mut brains, 7200);
        assert!(events.iter().any(|e| matches!(
            e,
            Event::BodyDrank {
                body: BodyId(2),
                ..
            }
        )));
        let at = world.bodies[1].pos();
        assert!(
            (at.x - 150).abs() <= HOME_TILES && (at.y - 150).abs() <= HOME_TILES,
            "back at its camp for the night: {at:?}"
        );
    }

    #[test]
    fn stopped_short_of_the_water_far_from_its_camp_it_goes_back_there_first() {
        let mut world = field(64, 40, Pos::new(25, 5));
        thirst(&mut world, 60);
        let rules = rules();
        let id = world.bodies[0].id();
        let mut mind = Mind::new(Pos::new(5, 5));
        let place = DrinkingPlace {
            stand: Pos::new(39, 5),
            water: Pos::new(40, 5),
        };
        mind.water.insert(place.stand.chunk(), place);
        mind.doing = Doing::ToDrink(place);
        mind.stopped = true;
        let decision = decide_alone(&world, &rules, id, &mut mind).expect("a decision");
        assert_eq!(
            decision,
            Decision {
                intention: Intention::MoveTo {
                    body: id,
                    target: Pos::new(5, 5)
                },
                why: Why::Thirst
            }
        );
        assert_eq!(mind.drinking_places().count(), 1, "it keeps the place");
        // On its way: it goes on.
        mind.stopped = false;
        assert_eq!(decide_alone(&world, &rules, id, &mut mind), None);
        // Stopped short of it from the camp: it forgets it.
        world.bodies[0].at = Pos::new(5, 5).centre();
        mind.doing = Doing::ToDrink(place);
        mind.stopped = true;
        assert_eq!(decide_alone(&world, &rules, id, &mut mind), None);
        assert_eq!(mind.drinking_places().count(), 0);
    }

    #[test]
    fn pausing_before_a_rock_on_its_way_to_the_water_it_does_not_turn_back() {
        // A field of 140 tiles, the camp at (5, 5), a wall of rock down
        // column 70 from the map's edge to row 70, one pool at (120, 62);
        // the body at (20, 62) knows the pool, out of its sight (60
        // tiles). It walks straight (D32), stops short of the wall, its
        // goal kept, looks again, goes round the wall's end and drinks:
        // the stop before the wall is a pause, not a "stopped short far
        // from the camp" that sends it back there first (22 November
        // 2026: 241 such returns in 25 days of the vivarium).
        let mut map = Map::filled(140, 140, Terrain::Grass).with_camp(5, 5);
        for y in 0..=70 {
            map.set(Pos::new(70, y), Terrain::Rock);
        }
        map.set(Pos::new(120, 62), Terrain::Water);
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let id = world.spawn_body(Pos::new(20, 62));
        thirst(&mut world, 60);
        let mut brains = piloted(&world);
        let place = DrinkingPlace {
            stand: Pos::new(119, 62),
            water: Pos::new(120, 62),
        };
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.water.clear();
        mind.water.insert(place.stand.chunk(), place);
        let (events, decided) = run(&mut world, &mut brains, 3000);
        // Up to its drink (quenched, it walks home: another matter).
        let drank = events
            .iter()
            .position(|e| matches!(e, Event::BodyDrank { .. }))
            .expect("it drank");
        let before = &events[..drank];
        let stops = before
            .iter()
            .filter(|e| matches!(e, Event::BodyStopped { .. }))
            .count();
        assert_eq!(stops, 2, "it paused before the wall, then arrived");
        assert!(
            !before
                .iter()
                .any(|e| matches!(e, Event::BodyBlocked { .. })),
            "nothing barred it for good"
        );
        let camp = Pos::new(5, 5);
        assert!(
            !decided.iter().any(|(_, d)| d.why == Why::Thirst
                && matches!(
                    d.intention,
                    Intention::MoveTo { target, .. } if target == camp
                )),
            "thirsty, it never went back to the camp first: {decided:?}"
        );
    }

    #[test]
    fn hemmed_in_it_waits_for_the_next_change_rather_than_ask_leg_after_leg() {
        let mut world = field(64, 99, Pos::new(25, 5));
        thirst(&mut world, 60);
        let rules = rules();
        let id = world.bodies[0].id();
        let mut mind = Mind::new(Pos::new(5, 5));
        let first = decide_alone(&world, &rules, id, &mut mind).expect("it goes looking");
        assert_eq!(first.why, Why::Explore);
        // The leg ended where it set off.
        mind.stopped = true;
        assert_eq!(decide_alone(&world, &rules, id, &mut mind), None);
        assert_eq!(mind.doing, Doing::Nothing);
        // The next change: it tries a leg again.
        mind.stopped = false;
        assert!(decide_alone(&world, &rules, id, &mut mind).is_some());
    }

    #[test]
    fn it_looks_for_water_only_some_steps_away() {
        let world = field(64, 40, Pos::new(5, 5));
        let rules = rules();
        let mut mind = Mind::new(Pos::new(5, 5));
        look_alone(&world, &rules, Pos::new(5, 5), &mut mind);
        let seen: Vec<_> = mind.drinking_places().copied().collect();
        assert!(!seen.is_empty() && seen.iter().all(|p| p.stand.x == 39 || p.stand.x == 41));
        assert!(seen.iter().all(|p| p.water.x == 40));
        mind.water.clear();
        look_alone(&world, &rules, Pos::new(5, 5), &mut mind);
        assert_eq!(
            mind.drinking_places().count(),
            0,
            "the same place: not looked at again"
        );
        look_alone(&world, &rules, Pos::new(6, 5), &mut mind);
        assert_eq!(mind.drinking_places().count(), 0, "a step away: not yet");
        look_alone(&world, &rules, Pos::new(5 + LOOK_STEP, 5), &mut mind);
        assert!(mind.drinking_places().count() > 0, "a new place: looked at");
    }

    /// What `kind` bears now, read from the content by names: what the
    /// brains did before they numbered the kinds (the food table must say
    /// the same).
    fn by_names<'a>(world: &World, rules: &'a Content, kind: &str) -> Option<(&'a str, u64)> {
        rules.crops.iter().find_map(|crop| {
            if crop.on != kind || rules.material(&crop.gives).is_none_or(|m| m.food.is_none()) {
                return None;
            }
            let year = crops::in_season(crop, world.calendar(), world.tick())?;
            Some((crop.gives.as_str(), year))
        })
    }

    #[test]
    fn the_food_table_says_what_the_crops_say_all_year() {
        use crate::crops::tests::valley_with;
        let (mut world, rules, _, _) = valley_with("bramble");
        let mut food = Food::default();
        let day = world.calendar().ticks_per_day();
        let mut events = Vec::new();
        let (mut bearing, mut bare) = (0, 0);
        // Two years, each day at a later hour.
        for _ in 0..2 * world.calendar().days_per_cycle() {
            food.refresh(&world, &rules);
            for crop in &rules.crops {
                let numbered = food.numbers.get(&crop.on).copied();
                let now = numbered.and_then(|kind| food.now(kind)).map(|bears| {
                    assert_eq!(
                        bears.kj,
                        kj_per_hour(&rules, &crop.on, Some(&rules.crops[bears.crop].gives))
                    );
                    (rules.crops[bears.crop].gives.as_str(), bears.year)
                });
                assert_eq!(now, by_names(&world, &rules, &crop.on), "{}", crop.on);
                if let Some(kind) = numbered {
                    assert_eq!(
                        food.best_kj[usize::from(kind)],
                        kj_per_hour(&rules, &crop.on, None)
                    );
                    assert_eq!(food.name(kind), crop.on);
                }
                if now.is_some() {
                    bearing += 1;
                } else {
                    bare += 1;
                }
            }
            events.clear();
            world.advance(day + day / 7, &rules, &mut events);
        }
        assert!(bearing > 0 && bare > 0);
    }

    #[test]
    #[allow(clippy::too_many_lines, reason = "one scenario, round after round")]
    fn remembering_what_it_sees_keeps_what_learning_all_then_forgetting_kept() {
        use crate::crops::tests::{run_to, valley_with};
        let (mut world, rules, _, _) = valley_with("bramble");
        run_to(&mut world, &rules, 28);
        let food = food_now(&world, &rules);
        let kinds = u64::try_from(food.kinds.len()).unwrap();
        let here = Pos::new(100, 100);
        let (side, keep) = (place_side(&rules), places_remembered(&rules));
        // Before: every place seen went into the memory, then the least
        // worth were forgotten, ranked by the kinds' names.
        let forget = |places: &mut BTreeMap<PlaceKey, Place>| {
            let mut ranked: Vec<_> = places
                .iter()
                .map(|(key, place)| {
                    let (now, best) = place
                        .kinds
                        .iter()
                        .map(|seen| {
                            let kind = food.name(seen.kind);
                            match by_names(&world, &rules, kind) {
                                Some(_) if seen.holding > 0 => (true, seen.best_kj),
                                _ => (false, kj_per_hour(&rules, kind, None)),
                            }
                        })
                        .max()
                        .unwrap();
                    (
                        std::cmp::Reverse((
                            now,
                            worth(
                                best,
                                far(place_centre(*key, side), here),
                                (WORTH_HALF_MINUTES, REFERENCE_TILE_UMIN),
                            ),
                        )),
                        *key,
                    )
                })
                .collect();
            if ranked.len() > keep {
                ranked.select_nth_unstable(keep);
                for (_, key) in &ranked[keep..] {
                    places.remove(key);
                }
            }
        };
        for round in 0u64..5 {
            let mut mind = Mind::new(here);
            mind_saw_seasons(&food, &mut mind);
            let mut seen: BTreeMap<PlaceKey, Vec<Seen>> = BTreeMap::new();
            for i in 0..20 + round * 60 {
                let r = mix(i ^ (round << 32));
                let key = (
                    i32::try_from(r % 40).unwrap() - 20,
                    i32::try_from((r >> 8) % 40).unwrap() - 20,
                );
                let kind = u16::try_from((r >> 32) % kinds).unwrap();
                let plants = u16::try_from(1 + (r >> 40) % 9).unwrap();
                let holding = u16::try_from((r >> 44) % 3).unwrap().min(plants);
                let best_kj = if holding > 0 {
                    100 + (r >> 48) % 3000
                } else {
                    0
                };
                if i % 3 == 0 && mind.places.len() < keep {
                    mind.places
                        .entry(key)
                        .or_default()
                        .saw(kind, plants, holding, best_kj);
                } else {
                    let kinds = seen.entry(key).or_default();
                    match kinds.binary_search_by_key(&kind, |k| k.kind) {
                        Ok(i) => {
                            kinds[i].plants = kinds[i].plants.max(plants);
                            kinds[i].holding = holding;
                            kinds[i].best_kj = best_kj;
                        }
                        Err(i) => kinds.insert(
                            i,
                            Seen {
                                kind,
                                plants,
                                holding,
                                best_kj,
                            },
                        ),
                    }
                }
            }
            let mut all = mind.places.clone();
            for (key, kinds) in &seen {
                for seen in kinds {
                    all.entry(*key).or_default().saw(
                        seen.kind,
                        seen.plants,
                        seen.holding,
                        seen.best_kj,
                    );
                }
            }
            forget(&mut all);
            for key in seen.keys() {
                if let Some(place) = all.get_mut(key) {
                    place.looked_day = Some(0);
                }
            }
            let (mut memory, mut news) = (Store::new(), Vec::new());
            remember_places(
                &food,
                &rules,
                (BodyId(1), 0, 0),
                &mut mind,
                seen,
                &mut memory,
                &mut news,
            );
            assert_eq!(mind.places, all, "round {round}");
        }
    }

    #[test]
    fn a_look_finds_the_drinking_places_a_scan_of_every_tile_found() {
        use crate::crops::tests::valley_with;
        let (world, rules, _, _) = valley_with("bramble");
        let map = world.map();
        let camp = map.camp();
        // Before: every drinkable tile in sight, then the walkable tiles
        // around it, kept the nearest of each chunk.
        let scan = |at: Pos, water: &mut BTreeMap<ChunkPos, DrinkingPlace>| {
            let sight = sight_at(&world, &rules, at);
            let in_sight = |p: Pos| (p.x - at.x).abs() <= sight && (p.y - at.y).abs() <= sight;
            for y in at.y - sight..=at.y + sight {
                for x in at.x - sight..=at.x + sight {
                    let drink = Pos::new(x, y);
                    if !map.get(drink).is_some_and(Terrain::is_drinkable) {
                        continue;
                    }
                    for (dx, dy) in AROUND {
                        let stand = Pos::new(x + dx, y + dy);
                        if !in_sight(stand) || !walkable(map, &rules, stand) {
                            continue;
                        }
                        let place = DrinkingPlace {
                            stand,
                            water: drink,
                        };
                        water
                            .entry(stand.chunk())
                            .and_modify(|known| {
                                if (far(stand, at), stand.y, stand.x)
                                    < (far(known.stand, at), known.stand.y, known.stand.x)
                                {
                                    *known = place;
                                }
                            })
                            .or_insert(place);
                    }
                }
            }
            while water.len() > MEMORY_PLACES {
                let farthest = *water
                    .iter()
                    .max_by_key(|(chunk, place)| (far(place.stand, camp), **chunk))
                    .map(|(chunk, _)| chunk)
                    .unwrap();
                water.remove(&farthest);
            }
        };
        let (mut bearers, mut shores) = (Placed::new(), Lru::new(BEARER_CHUNKS));
        let mut food = food_now(&world, &rules);
        let mut mind = Mind::new(camp);
        let mut before = BTreeMap::new();
        let mut found = 0;
        for step in 0..80 {
            let at = Pos::new((step * 37) % 256, (step * 61) % 256);
            // Water only: its plants it looked at there already.
            mind.looked_from = None;
            mind.plants_from = Some(at);
            let (mut memory, mut news) = (Store::new(), Vec::new());
            let mut land = Land {
                groups: &mut BTreeMap::new(),
                bearers: &mut bearers,
                shores: &mut shores,
                food: &mut food,
                memory: &mut memory,
                news: &mut news,
                reserves: &mut pooling::Reserves::default(),
            };
            look(&world, &rules, BodyId(1), at, &mut mind, &mut land);
            scan(at, &mut before);
            assert_eq!(mind.water, before, "looking from {at:?}");
            found = found.max(before.len());
        }
        assert!(found > 3, "the valley's river seen");
    }

    /// `count` bodies on a field with a river, piloted, all due at once.
    fn crowd(count: i32) -> (World, Brains) {
        let mut world = field(64, 40, Pos::new(5, 5));
        for k in 1..count {
            world.spawn_body(Pos::new(5 + k % 8, 5 + k / 8));
        }
        let mut brains = piloted(&world);
        for mind in brains.minds.values_mut() {
            mind.due = true;
            mind.wake_at = None;
        }
        (world, brains)
    }

    #[test]
    fn past_its_share_of_work_the_due_minds_wait_their_turn_and_none_for_ever() {
        let rules = rules();
        let (mut world, mut brains) = crowd(30);
        // Calendar of one tick a second: a turn's share is the second's,
        // some four thoughts (a look over new land reads 25 chunks here).
        brains.work_per_second = 100;
        world.advance(1, &rules, &mut Vec::new());
        let thoughts =
            |brains: &Brains| -> Vec<u64> { brains.minds.values().map(Mind::thoughts).collect() };
        let decided = brains.think(&world, &rules, &[]);
        assert!(decided.is_sorted_by_key(|(id, _)| *id));
        let first: Vec<u64> = thoughts(&brains);
        let thought = first.iter().filter(|&&n| n == 1).count();
        assert!(thought > 0 && thought < 30, "{thought} thought");
        assert_eq!(brains.waiting(), 30 - thought);
        // Those that thought are the first by id; the others wait, due.
        assert!(first.is_sorted_by(|a, b| a >= b));
        assert!(brains.minds.values().all(|m| m.due == (m.thoughts == 0)));
        // The next turns go on from the first that waited; what a turn
        // spent past its share, less than a thought, is repaid.
        let mut turns = 1;
        while brains.waiting() > 0 {
            let waited = brains.next.unwrap();
            assert!(brains.owed < 26);
            brains.think(&world, &rules, &[]);
            turns += 1;
            assert_eq!(
                brains.minds[&waited].thoughts, 1,
                "the first that waited thinks first"
            );
            assert!(turns < 30, "none waits for ever");
        }
        assert!(thoughts(&brains).iter().all(|&n| n == 1), "each once");
        assert!(turns > 2);
    }

    #[test]
    fn while_the_crowd_fits_its_share_the_budget_changes_nothing() {
        let rules = rules();
        let run = |work_per_second| {
            let (mut world, mut brains) = crowd(30);
            for body in &mut world.bodies {
                body.condition.thirst = Gauge::at(60);
            }
            brains.work_per_second = work_per_second;
            let mut waited = 0;
            let (mut all, mut events) = (Vec::new(), Vec::new());
            for _ in 0..3000 {
                events.clear();
                world.step(&rules, &mut events);
                for (body, decision) in brains.think(&world, &rules, &events) {
                    world.queue(decision.intention.clone());
                    all.push((world.tick(), body, decision));
                }
                waited += brains.waiting();
            }
            (all, world.bodies().to_vec(), waited)
        };
        let (decided, bodies, waited) = run(THOUGHT_WORK_PER_SECOND);
        assert_eq!(waited, 0, "the crowd fits");
        assert!(decided.len() > 30);
        let (unbound, unbound_bodies, _) = run(1 << 40);
        assert_eq!(decided, unbound);
        assert_eq!(bodies, unbound_bodies);
    }

    /// The content's trials, every chance at `percent`: a body in distress
    /// for a day tries, and copies, whenever the chance says so.
    fn trials_at(percent: u32, loss: u32) -> Content {
        let mut rules = rules();
        rules.needs.trials = Trials {
            trial_after_days: 1,
            trial_days: 2,
            try_percent_by_will: vec![(0, percent)],
            imitate_tiles: 12,
            imitate_percent: percent,
            imitate_loss_percent: loss,
            ..Trials::default()
        };
        rules
    }

    /// Night falls on `world` for `brains`: the minds close their day.
    fn nightfall(world: &World, rules: &Content, brains: &mut Brains) -> Vec<News> {
        let day = u64::try_from(world.today()).unwrap();
        brains.think(world, rules, &[Event::NightFell { day }]);
        // The days as the habit keeps them (D56) are told every night.
        let mut news = brains.news();
        news.retain(|n| !matches!(n, News::Habit { .. }));
        news
    }

    /// Only `way` differs between `a` and `b`, and as a step would move it.
    fn one_step(way: Way, a: &Ways, b: &Ways) -> bool {
        let others = Way::ALL.iter().filter(|w| **w != way).all(|w| w.same(a, b));
        let twice = |x: u64, y: u64| y == x * 2 || y == (x / 2).max(1);
        others
            && match way {
                Way::WorthHalfMinutes => twice(a.worth_half_minutes, b.worth_half_minutes),
                Way::StockKj => twice(a.stock_kj, b.stock_kj),
                Way::SleepOut => a.sleep_out != b.sleep_out,
                Way::Home => a.home != b.home,
                Way::Hands => a.hands != b.hands,
            }
    }

    #[test]
    fn the_ways_default_to_the_constants_and_the_worth_is_the_old_one() {
        let home = Pos::new(5, 5);
        assert_eq!(
            Ways::at(home),
            Ways {
                worth_half_minutes: WORTH_HALF_MINUTES,
                sleep_out: false,
                stock_kj: STOCK_KJ,
                home,
                hands: Deeds::default(),
            }
        );
        let mind = Mind::new(home);
        assert_eq!(*mind.ways(), Ways::at(home));
        assert_eq!(mind.home(), home);
        // A tile a game minute: the worth reads the walk's minutes.
        for tiles in [0, 1, 32, 1000] {
            assert_eq!(
                worth(2850, tiles * tiles, (WORTH_HALF_MINUTES, 1_000_000)),
                2850 * WORTH_HALF_MINUTES / (WORTH_HALF_MINUTES + u64::try_from(tiles).unwrap())
            );
        }
        assert_eq!(
            worth(1000, 60 * 60, (60, 1_000_000)),
            500,
            "a way twice as wide halves at an hour"
        );
        // The content's trials absent: nobody tries nor copies.
        assert!(!rules().needs.trials.on());
    }

    /// The innate will (D50, amended 24 November 2026): drawn from the
    /// run's seed and the id, not the map's: the same body, the same seed,
    /// the same will; another seed, another will.
    #[test]
    fn the_will_is_drawn_from_the_run_seed_and_the_id_at_adoption() {
        let world = field(64, 40, Pos::new(5, 5));
        let a = piloted(&world).mind(BodyId(1)).unwrap().will();
        let b = piloted(&world).mind(BodyId(1)).unwrap().will();
        assert_eq!(a, b, "the same every time");
        let rules = rules();
        let will_of = |seed: u64, id: BodyId| {
            let mut brains = Brains::new(seed);
            brains.adopt(&world, &rules, id);
            brains.mind(id).unwrap().innate()
        };
        let id = BodyId(1);
        assert_eq!(will_of(3, id), will_of(3, id), "one seed, one will");
        assert_ne!(
            will_of(1, id),
            will_of(9, id),
            "another run seed, another will, the map the same"
        );
        let mut many = field(64, 40, Pos::new(5, 5));
        for k in 0..40 {
            many.spawn_body(Pos::new(6 + k % 8, 6 + k / 8));
        }
        let brains = piloted(&many);
        let wills: Vec<u8> = brains.minds.values().map(Mind::will).collect();
        assert!(wills.iter().all(|&w| w <= 100));
        assert!(
            wills.iter().any(|&w| w < 30) && wills.iter().any(|&w| w > 70),
            "{wills:?}"
        );
    }

    #[test]
    fn distress_is_counted_at_nightfall_hungry_or_with_no_gather_at_all() {
        let mut world = field(64, 40, Pos::new(5, 5));
        let rules = rules();
        let mut brains = piloted(&world);
        let id = BodyId(1);
        // Fed and nothing gathered: a day of distress.
        nightfall(&world, &rules, &mut brains);
        assert_eq!(brains.mind(id).unwrap().distress_days(), 1);
        // Gathered something, not hungry: the count falls back to nought.
        brains.minds.get_mut(&id).unwrap().gathered_today_kj = 500;
        nightfall(&world, &rules, &mut brains);
        assert_eq!(brains.mind(id).unwrap().distress_days(), 0);
        let days = &brains.mind(id).unwrap().days;
        assert_eq!(days.len(), 2);
        assert_eq!((days[0].gathered_kj, days[1].gathered_kj), (0, 500));
        // Gathered, but hungry at nightfall: distress again, two days running.
        world.bodies[0].condition.hunger = Gauge::at(HUNGRY);
        for _ in 0..2 {
            brains.minds.get_mut(&id).unwrap().gathered_today_kj = 500;
            nightfall(&world, &rules, &mut brains);
        }
        assert_eq!(brains.mind(id).unwrap().distress_days(), 2);
        // The days kept: twice trial_days (1 by default) at least two.
        assert!(brains.mind(id).unwrap().days.len() <= 4);
        // Fed and gathering but thirsty at nightfall: distress too (D50,
        // amended 23 November 2026).
        world.bodies[0].condition.hunger = Gauge::at(0);
        brains.minds.get_mut(&id).unwrap().gathered_today_kj = 500;
        nightfall(&world, &rules, &mut brains);
        assert_eq!(brains.mind(id).unwrap().distress_days(), 0);
        world.bodies[0].condition.thirst = Gauge::at(THIRSTY);
        brains.minds.get_mut(&id).unwrap().gathered_today_kj = 500;
        nightfall(&world, &rules, &mut brains);
        assert_eq!(brains.mind(id).unwrap().distress_days(), 1);
    }

    #[test]
    fn with_the_trials_absent_from_the_content_nothing_ever_happens() {
        let mut world = field(64, 40, Pos::new(5, 5));
        let rules = rules();
        let mut brains = piloted(&world);
        world.spawn_body(Pos::new(6, 5));
        brains.adopt(&world, &rules, BodyId(2));
        let before: Vec<Ways> = brains.minds.values().map(|m| m.ways).collect();
        for _ in 0..10 {
            let news = nightfall(&world, &rules, &mut brains);
            assert!(news.is_empty(), "{news:?}");
            for id in [BodyId(1), BodyId(2)] {
                brains.imitate(&world, &rules, id);
            }
        }
        let news = brains.news();
        assert!(news.is_empty(), "{news:?}");
        assert!(brains.minds.values().all(|m| m.trial.is_none()));
        assert_eq!(
            brains.minds.values().map(|m| m.ways).collect::<Vec<_>>(),
            before
        );
        assert!(brains.minds.values().all(|m| m.distress_days() == 10));
    }

    #[test]
    fn in_distress_long_enough_a_trial_moves_one_way_by_one_step() {
        let rules = trials_at(100, 0);
        let mut world = field(64, 40, Pos::new(5, 5));
        for k in 1..12 {
            world.spawn_body(Pos::new(5 + k % 6, 6 + k / 6));
        }
        let mut brains = piloted(&world);
        let mut events = Vec::new();
        world.advance(1, &rules, &mut events);
        // Day one closes: a day of distress each, one is the content's
        // threshold, and the chance is whole: everyone starts a trial.
        let news = nightfall(&world, &rules, &mut brains);
        assert_eq!(news.len(), brains.minds.len());
        let mut ways_tried = BTreeMap::new();
        for n in &news {
            let News::Trying {
                body,
                way,
                before,
                after,
                ..
            } = n
            else {
                panic!("{n:?}");
            };
            assert!(one_step(*way, before, after), "{n:?}");
            assert_eq!(*before, Ways::at(Pos::new(5, 5)));
            let mind = brains.mind(*body).unwrap();
            assert_eq!(*mind.ways(), *after);
            let trial = mind.trial().unwrap();
            assert_eq!((trial.way, trial.before), (*way, *before));
            assert_eq!(trial.started_day, 0);
            assert_eq!(
                trial.before_days,
                Lately {
                    distress_days: 1,
                    ..Lately::default()
                },
                "the bare day before"
            );
            *ways_tried.entry(*way).or_insert(0) += 1;
        }
        assert!(ways_tried.len() >= 3, "the draws spread: {ways_tried:?}");
        // Under a trial, no second one.
        let news = nightfall(&world, &rules, &mut brains);
        assert!(news.is_empty(), "{news:?}");
        // With the chance at nought, nobody tries.
        let never = trials_at(0, 0);
        let mut brains = piloted(&world);
        let news = nightfall(&world, &never, &mut brains);
        assert!(news.is_empty(), "{news:?}");
    }

    /// A trial of the worth distance judged at its second nightfall
    /// (`trial_days`: 2) against `before`: `first` is its first day as
    /// closed; the second day's gather, thinness, thirst and cold are set
    /// on the body and its mind. Whether it was kept, and the worth after.
    fn judged(
        before: Lately,
        first: Day,
        kj: u64,
        thin: bool,
        thirsty: bool,
        cold: bool,
    ) -> (bool, u64) {
        let rules = trials_at(0, 0);
        let id = BodyId(1);
        let mut world = World::empty(
            Calendar::new(1, 7200).unwrap(),
            Map::filled(64, 64, Terrain::Grass).with_camp(5, 5),
        );
        let mut events = Vec::new();
        world.advance(2 * world.calendar().ticks_per_day(), &rules, &mut events);
        world.spawn_body(Pos::new(5, 5));
        if thin {
            world.bodies[0].condition.deficit_j =
                world.bodies[0].condition.reserve_j(&rules.needs) * 6 / 10;
        }
        if thirsty {
            thirst(&mut world, THIRSTY);
        }
        let mut brains = piloted(&world);
        let mind = brains.minds.get_mut(&id).unwrap();
        let ways = *mind.ways();
        mind.ways.worth_half_minutes *= 2;
        mind.trial = Some(Trial {
            way: Way::WorthHalfMinutes,
            before: ways,
            started_day: 0,
            before_days: before,
            heard: HeardDays::default(),
            caller: None,
            problem: None,
        });
        mind.days = vec![first];
        mind.gathered_today_kj = kj;
        mind.cold_night = cold;
        let news = nightfall(&world, &rules, &mut brains);
        let mind = brains.mind(id).unwrap();
        assert!(mind.trial().is_none(), "judged");
        let kept = match news[..] {
            [
                News::Tried {
                    body,
                    way: Way::WorthHalfMinutes,
                    kept,
                    ..
                },
            ] if body == id => kept,
            _ => panic!("{news:?}"),
        };
        (kept, mind.ways().worth_half_minutes)
    }

    #[test]
    fn a_slow_way_is_judged_on_its_horizon_not_on_trial_days() {
        let mut rules = trials_at(0, 0);
        rules.needs.trials.horizon_seasons = vec![("stock_kj".to_owned(), 1)];
        let id = BodyId(1);
        let mut world = World::empty(
            Calendar::new(1, 7200).unwrap().with_cycle(16, 1).unwrap(),
            Map::filled(64, 64, Terrain::Grass).with_camp(5, 5),
        );
        let mut events = Vec::new();
        world.advance(5 * world.calendar().ticks_per_day(), &rules, &mut events);
        world.spawn_body(Pos::new(5, 5));
        let today = u64::try_from(world.today()).unwrap();
        let mut brains = piloted(&world);
        let mind = brains.minds.get_mut(&id).unwrap();
        let ways = *mind.ways();
        mind.ways.stock_kj *= 2;
        mind.trial = Some(Trial {
            way: Way::StockKj,
            before: ways,
            started_day: today - 2,
            before_days: Lately::default(),
            heard: HeardDays::default(),
            caller: None,
            problem: None,
        });
        let news = nightfall(&world, &rules, &mut brains);
        assert!(
            news.is_empty(),
            "two days of a season of four: not judged yet, {news:?}"
        );
        let mind = brains.minds.get_mut(&id).unwrap();
        let trial = mind.trial.as_mut().expect("still under trial");
        trial.started_day = today - 4;
        let news = nightfall(&world, &rules, &mut brains);
        assert!(
            matches!(
                news[..],
                [News::Tried {
                    way: Way::StockKj,
                    ..
                }]
            ),
            "judged on its fourth day: {news:?}"
        );
        assert!(brains.mind(id).unwrap().trial().is_none());
    }

    /// Four bodies in a cycle of sixteen days (seasons of four), short
    /// trials of two days whole in chance: the news of the nightfalls of
    /// days 2 to 6, day 3 gathered, every other bare.
    fn season_trials() -> (Vec<Vec<News>>, Brains) {
        let rules = trials_at(100, 0);
        let mut world = World::empty(
            Calendar::new(1, 7200).unwrap().with_cycle(16, 1).unwrap(),
            Map::filled(64, 64, Terrain::Grass).with_camp(5, 5),
        );
        let mut events = Vec::new();
        world.advance(2 * world.calendar().ticks_per_day(), &rules, &mut events);
        for k in 0..4 {
            world.spawn_body(Pos::new(5 + k, 6));
        }
        let mut brains = piloted(&world);
        let mut nights = Vec::new();
        // Kept alive and fresh: nobody drinks or eats here.
        let fresh = world.bodies[0].condition.clone();
        for day in 2..=6 {
            if day > 2 {
                world.advance(world.calendar().ticks_per_day(), &rules, &mut events);
                for body in &mut world.bodies {
                    body.condition = fresh.clone();
                }
            }
            assert_eq!(world.today(), day);
            if day == 3 {
                for mind in brains.minds.values_mut() {
                    mind.gathered_today_kj = 500;
                }
            }
            nights.push(nightfall(&world, &rules, &mut brains));
        }
        (nights, brains)
    }

    #[test]
    fn a_short_trial_waits_for_a_season_that_holds_its_days_and_its_before_is_of_that_season() {
        // D50, amended 25 November 2026: days 2 and 3 end the first
        // season (days 0 to 3); a trial of two days begun there would be
        // judged in the next: none begins, in distress and whole in
        // chance as they are.
        let (nights, brains) = season_trials();
        assert!(nights[0].is_empty(), "day 2: {:?}", nights[0]);
        assert!(nights[1].is_empty(), "day 3: {:?}", nights[1]);
        // Day 4 opens the second season: all four begin, the day before
        // their trial taken in their own season only (day 4, bare),
        // scaled to the trial's two days, not day 3's gather of autumn.
        assert_eq!(nights[2].len(), 4, "day 4: {:?}", nights[2]);
        for n in &nights[2] {
            let News::Trying { body, .. } = n else {
                panic!("{n:?}");
            };
            let tried = brains.minds[body].trial.is_none();
            assert!(tried, "judged on day 6 since");
        }
        // Within the season, judged as before: on day 6, two days on.
        assert!(nights[3].is_empty(), "day 5: {:?}", nights[3]);
        assert_eq!(nights[4].len(), 4, "day 6: {:?}", nights[4]);
        assert!(
            nights[4].iter().all(|n| matches!(n, News::Tried { .. })),
            "{:?}",
            nights[4]
        );
    }

    #[test]
    fn the_before_of_a_short_trial_is_taken_in_its_season_and_as_before_within_it() {
        let rules = trials_at(0, 0);
        let trials = &rules.needs.trials;
        let world = World::empty(
            Calendar::new(1, 7200).unwrap().with_cycle(16, 1).unwrap(),
            Map::filled(16, 16, Terrain::Grass),
        );
        let mut mind = Mind::new(Pos::new(5, 5));
        let gathered = |kj| Day {
            gathered_kj: kj,
            ..Day::default()
        };
        let bare = Day {
            bare: true,
            ..Day::default()
        };
        // Days 2 and 3 of the first season, gathered; day 4, bare, opens
        // the second.
        mind.days = vec![gathered(400), gathered(600), bare];
        assert_eq!(
            before_trial(&world, trials, &mind, Way::WorthHalfMinutes, 4),
            Lately {
                distress_days: 2,
                ..Lately::default()
            },
            "one day of its season, scaled to two"
        );
        // Day 5, in the same season as day 4: the two days, as before.
        mind.days.push(bare);
        assert_eq!(
            before_trial(&world, trials, &mind, Way::WorthHalfMinutes, 5),
            mind.lately(2)
        );
        // A way judged on its horizon keeps its days, whatever the season.
        let mut slow = rules.clone();
        slow.needs.trials.horizon_seasons = vec![("stock_kj".to_owned(), 1)];
        assert_eq!(
            before_trial(&world, &slow.needs.trials, &mind, Way::StockKj, 4),
            mind.lately(4)
        );
        assert!(trial_fits(&world, &slow.needs.trials, Way::StockKj, 3));
        assert!(!trial_fits(&world, trials, Way::WorthHalfMinutes, 3));
        assert!(trial_fits(&world, trials, Way::WorthHalfMinutes, 17));
        assert!(!trial_fits(&world, trials, Way::WorthHalfMinutes, 18));
        // A season too short to hold a trial: the rule cannot hold, the
        // trial begins and is judged as before.
        let tiny = World::empty(
            Calendar::new(1, 7200).unwrap().with_cycle(8, 1).unwrap(),
            Map::filled(16, 16, Terrain::Grass),
        );
        assert!(trial_fits(&tiny, trials, Way::WorthHalfMinutes, 1));
    }

    #[test]
    fn a_trial_of_the_hands_restarted_by_a_deed_learnt_still_ends_within_its_season() {
        let rules = trials_at(0, 0);
        let trials = &rules.needs.trials;
        let world = World::empty(
            Calendar::new(1, 7200).unwrap().with_cycle(16, 1).unwrap(),
            Map::filled(16, 16, Terrain::Grass),
        );
        let trial = Trial {
            way: Way::Hands,
            before: Ways::at(Pos::new(5, 5)),
            started_day: 4,
            before_days: Lately::default(),
            heard: HeardDays::default(),
            caller: None,
            problem: None,
        };
        // The season holds days 4 to 7: two days counted from day 5 at the
        // latest, whatever day after it the deed was learnt.
        assert_eq!(restarted_day(&world, trials, &trial, 5), 5);
        assert_eq!(restarted_day(&world, trials, &trial, 6), 5);
        assert_eq!(restarted_day(&world, trials, &trial, 7), 5);
    }

    #[test]
    fn the_same_seed_gives_the_same_trials_held_within_their_seasons() {
        let (a, _) = season_trials();
        let (b, _) = season_trials();
        assert_eq!(a, b);
    }

    #[test]
    fn the_worlds_judgement_keeps_a_better_way_and_reverts_a_worse_one() {
        let before = Lately {
            kj_per_day: 1000,
            thin_days: 1,
            ..Lately::default()
        };
        let day = |kj, thin| Day {
            gathered_kj: kj,
            thin,
            ..Day::default()
        };
        // More a day, thin no more often: kept.
        assert_eq!(
            judged(before, day(1500, false), 1500, true, false, false),
            (true, WORTH_HALF_MINUTES * 2)
        );
        // More a day but thin more often: reverted.
        assert_eq!(
            judged(before, day(1500, true), 1500, true, false, false),
            (false, WORTH_HALF_MINUTES)
        );
        // Nothing better: reverted.
        assert_eq!(
            judged(before, day(1000, true), 1000, false, false, false),
            (false, WORTH_HALF_MINUTES)
        );
        // The same a day, thin less often: kept.
        assert_eq!(
            judged(before, day(1000, false), 1000, false, false, false),
            (true, WORTH_HALF_MINUTES * 2)
        );
    }

    #[test]
    fn a_trial_that_gathers_more_but_thirsts_or_freezes_more_is_reverted() {
        let before = Lately {
            kj_per_day: 1000,
            cold_days: 1,
            ..Lately::default()
        };
        let day = |kj| Day {
            gathered_kj: kj,
            ..Day::default()
        };
        // Half as much more a day, but thirsty at the second nightfall:
        // one thirsty day where there was none: reverted.
        assert_eq!(
            judged(before, day(1500), 1500, false, true, false),
            (false, WORTH_HALF_MINUTES)
        );
        // More a day, cold no more often (one night, as before): kept.
        assert_eq!(
            judged(before, day(1500), 1500, false, false, true),
            (true, WORTH_HALF_MINUTES * 2)
        );
        // More a day, but cold two nights where it was one: reverted.
        assert_eq!(
            judged(
                before,
                Day {
                    cold: true,
                    ..day(1500)
                },
                1500,
                false,
                false,
                true
            ),
            (false, WORTH_HALF_MINUTES)
        );
        // The same a day, no cold night where there was one: kept.
        assert_eq!(
            judged(before, day(1000), 1000, false, false, false),
            (true, WORTH_HALF_MINUTES * 2)
        );
        // The days as closed carry every distress, and a day of any is a
        // day of distress.
        let world = field(64, 40, Pos::new(5, 5));
        let mut brains = piloted(&world);
        let mind = brains.minds.get_mut(&BodyId(1)).unwrap();
        mind.days = vec![
            day(1000),
            Day {
                thirsty: true,
                ..day(2000)
            },
            Day {
                hungry: true,
                bare: true,
                ..day(0)
            },
        ];
        assert_eq!(
            mind.lately(5),
            Lately {
                kj_per_day: 1000,
                thin_days: 0,
                thirsty_days: 1,
                cold_days: 0,
                distress_days: 2,
                ..Lately::default()
            }
        );
    }

    #[test]
    fn without_the_fire_the_best_mate_is_the_least_distressed_gathered_kj_breaking_ties() {
        let mut world = field(64, 40, Pos::new(5, 5));
        world.spawn_body(Pos::new(6, 5));
        world.spawn_body(Pos::new(7, 5));
        let (me, a, b) = (BodyId(1), BodyId(2), BodyId(3));
        let rules = trials_at(100, 0);
        assert!(!rules.needs.fire.on(), "the control: no fire");
        let day = |kj| Day {
            gathered_kj: kj,
            ..Day::default()
        };
        let camp = |a_day: Day, b_day: Day| {
            let mut brains = piloted(&world);
            brains.minds.get_mut(&me).unwrap().days = vec![day(1000)];
            let m = brains.minds.get_mut(&a).unwrap();
            m.days = vec![a_day];
            m.ways.sleep_out = true;
            m.will = 100;
            let m = brains.minds.get_mut(&b).unwrap();
            m.days = vec![b_day];
            m.ways.stock_kj = STOCK_KJ * 2;
            m.will = 100;
            brains.imitate_at_camp(&world, &rules, me);
            (brains.news(), *brains.mind(me).unwrap().ways())
        };
        // A gathered most but was thirsty, B gathered less than me: none
        // fared better than me, nothing copied.
        let (news, ways) = camp(
            Day {
                thirsty: true,
                ..day(3000)
            },
            day(500),
        );
        assert!(news.is_empty(), "{news:?}");
        assert_eq!(ways, Ways::at(Pos::new(5, 5)));
        // A gathered most but froze one night; B, less, in no distress:
        // B fared best, its store is copied.
        let (news, ways) = camp(
            Day {
                cold: true,
                ..day(3000)
            },
            day(2000),
        );
        assert!(
            matches!(news[..], [News::Copied { body, from, way: Way::StockKj, .. }] if body == me && from == b),
            "{news:?}"
        );
        assert_eq!(ways.stock_kj, STOCK_KJ * 2);
        assert!(!ways.sleep_out);
        // Neither in distress: the gathered kJ break the tie, A's night out
        // is copied.
        let (news, ways) = camp(day(3000), day(2000));
        assert!(
            matches!(news[..], [News::Copied { from, way: Way::SleepOut, .. }] if from == a),
            "{news:?}"
        );
        assert!(ways.sleep_out);
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "one camp's evening, the copy and its exceptions, in order"
    )]
    fn without_the_fire_a_body_at_the_camp_copies_the_best_mates_way_losing_a_step_at_times() {
        let mut world = field(64, 40, Pos::new(5, 5));
        world.spawn_body(Pos::new(6, 5));
        world.spawn_body(Pos::new(7, 5));
        let (me, mate, far) = (BodyId(1), BodyId(2), BodyId(3));
        let copy = |rules: &Content| {
            let mut brains = piloted(&world);
            let day = |kj| Day {
                gathered_kj: kj,
                ..Day::default()
            };
            brains.minds.get_mut(&me).unwrap().days = vec![day(1000)];
            let m = brains.minds.get_mut(&mate).unwrap();
            m.days = vec![day(3000)];
            m.ways.worth_half_minutes = WORTH_HALF_MINUTES * 2;
            m.will = 100;
            // Farther than imitate_tiles, gathering most of all: not a mate tonight.
            let f = brains.minds.get_mut(&far).unwrap();
            f.days = vec![day(9000)];
            f.ways.stock_kj = 1;
            brains.minds.get_mut(&far).unwrap().home_at_dusk = Pos::new(50, 5);
            brains.imitate_at_camp(&world, rules, me);
            (brains.news(), *brains.mind(me).unwrap().ways())
        };
        let (news, ways) = copy(&trials_at(100, 0));
        assert_eq!(
            ways.worth_half_minutes,
            WORTH_HALF_MINUTES * 2,
            "copied whole"
        );
        assert!(
            matches!(news[..], [News::Copied { body, from, way: Way::WorthHalfMinutes, lost: false, .. }] if body == me && from == mate),
            "{news:?}"
        );
        let (news, ways) = copy(&trials_at(100, 100));
        assert_eq!(
            ways.worth_half_minutes,
            WORTH_HALF_MINUTES * 3 / 2,
            "halfway: one and a half"
        );
        assert!(
            matches!(news[..], [News::Copied { lost: true, .. }]),
            "{news:?}"
        );
        assert_eq!(ways.stock_kj, STOCK_KJ, "the far one's way not copied");
        // The chance scaled by the mate's will: at will 0, never.
        let mut brains = piloted(&world);
        brains.minds.get_mut(&mate).unwrap().days = vec![Day {
            gathered_kj: 3000,
            ..Day::default()
        }];
        brains.minds.get_mut(&mate).unwrap().ways.sleep_out = true;
        brains.minds.get_mut(&mate).unwrap().will = 0;
        brains.imitate_at_camp(&world, &trials_at(100, 0), me);
        let news = brains.news();
        assert!(news.is_empty(), "{news:?}");
        // Once a night only, and never under a trial.
        let rules = trials_at(100, 0);
        let mut brains = piloted(&world);
        brains.minds.get_mut(&mate).unwrap().days = vec![Day {
            gathered_kj: 3000,
            ..Day::default()
        }];
        brains.minds.get_mut(&mate).unwrap().will = 100;
        brains.minds.get_mut(&mate).unwrap().ways.home = Pos::new(9, 9);
        brains.imitate_at_camp(&world, &rules, me);
        assert_eq!(
            brains.mind(me).unwrap().home(),
            Pos::new(9, 9),
            "the camp moved"
        );
        brains.minds.get_mut(&mate).unwrap().ways.sleep_out = true;
        brains.imitate_at_camp(&world, &rules, me);
        assert!(!brains.mind(me).unwrap().ways().sleep_out, "once a night");
        let mut brains = piloted(&world);
        brains.minds.get_mut(&mate).unwrap().days = vec![Day {
            gathered_kj: 3000,
            ..Day::default()
        }];
        brains.minds.get_mut(&mate).unwrap().will = 100;
        brains.minds.get_mut(&mate).unwrap().ways.sleep_out = true;
        let mind = brains.minds.get_mut(&me).unwrap();
        mind.trial = Some(Trial {
            way: Way::StockKj,
            before: mind.ways,
            started_day: 0,
            before_days: Lately::default(),
            heard: HeardDays::default(),
            caller: None,
            problem: None,
        });
        brains.imitate_at_camp(&world, &rules, me);
        assert!(brains.news().is_empty(), "under a trial, it copies nothing");
        // With the fire lit, lying down joins the fire and copies nothing
        // by itself: the mate's mind is not read.
        let mut lit = trials_at(100, 0);
        lit.needs.fire = Fire::placeholders();
        let mut brains = piloted(&world);
        brains.minds.get_mut(&mate).unwrap().days = vec![Day {
            gathered_kj: 3000,
            ..Day::default()
        }];
        brains.minds.get_mut(&mate).unwrap().will = 100;
        brains.minds.get_mut(&mate).unwrap().ways.sleep_out = true;
        brains.join_fire(&world, &lit, me);
        assert!(brains.news().is_empty(), "the fire reads no mind");
        assert!(brains.at_fire.values().any(|set| set.contains(&me)));
    }

    #[test]
    fn children_take_their_mothers_home_at_nightfall_and_a_carried_infant_its_carriers() {
        use crate::content::Sex;
        let rules = rules();
        let mut world = field(64, 40, Pos::new(5, 5));
        let mother = BodyId(1);
        let child = world.spawn_body(Pos::new(6, 5));
        let orphan = world.spawn_body(Pos::new(7, 5));
        let infant = world.spawn_body(Pos::new(8, 5));
        let father = world.spawn_body(Pos::new(9, 5));
        let per_year = u64::from(world.calendar().days_per_age_year());
        world.set_birth(mother, 30 * per_year, Sex::Female);
        world.set_birth(father, 30 * per_year, Sex::Male);
        world.set_birth(child, 5 * per_year, Sex::Male);
        world.set_birth(orphan, 5 * per_year, Sex::Female);
        world.set_birth(infant, 0, Sex::Female);
        world.set_parents(child, Some(mother), Some(father));
        world.set_parents(orphan, Some(BodyId(99)), Some(father));
        assert!(world.carry(father, infant));
        let mut brains = piloted(&world);
        brains.minds.get_mut(&mother).unwrap().ways.home = Pos::new(20, 20);
        brains.minds.get_mut(&father).unwrap().ways.home = Pos::new(30, 30);
        nightfall(&world, &rules, &mut brains);
        let home = |id| brains.mind(id).unwrap().home();
        assert_eq!(home(child), Pos::new(20, 20), "its mother's");
        assert_eq!(
            home(orphan),
            Pos::new(30, 30),
            "no mother known: its father's"
        );
        assert_eq!(home(infant), Pos::new(30, 30), "its carrier's");
        assert_eq!(home(mother), Pos::new(20, 20), "a grown body keeps its own");
        assert!(brains.minds.values().all(|m| m.home_at_dusk == m.ways.home));
    }

    #[test]
    fn a_carried_infant_keeps_the_way_its_carrier_walks_until_it_is_weaned() {
        // 25 November 2026: two infants weaned on their mother's way home,
        // beyond a river, had no way of their own: their walk home stopped
        // short day after day, and fed by the hearth (D58) they starved
        // there. Carried, an infant goes its carrier's way and keeps it.
        use crate::content::Sex;
        let rules = rules();
        let mut world = field(200, 150, Pos::new(5, 5));
        let mother = BodyId(1);
        let infant = world.spawn_body(Pos::new(5, 5));
        let per_year = u64::from(world.calendar().days_per_age_year());
        world.set_birth(mother, 30 * per_year, Sex::Female);
        world.set_birth(infant, 0, Sex::Female);
        assert!(world.carry(mother, infant));
        let mut brains = piloted(&world);
        nightfall(&world, &rules, &mut brains);
        let walk = |brains: &mut Brains, world: &World, xs: std::ops::RangeInclusive<i32>| {
            let events: Vec<Event> = xs
                .map(|x| Event::BodyMoved {
                    body: mother,
                    to: Pos::new(x, 5),
                    at: Pos::new(x, 5).centre(),
                    remaining: 0,
                })
                .collect();
            brains.count_gathers(&events, world, &rules);
        };
        walk(&mut brains, &world, 5..=60);
        let way = vec![Pos::new(21, 5), Pos::new(37, 5), Pos::new(53, 5)];
        assert_eq!(brains.minds[&mother].trail, way);
        assert_eq!(brains.minds[&infant].trail, way, "carried, it went her way");
        // Weaned, it walks its own: her steps are no longer its own.
        for body in &mut world.bodies {
            if body.id() == infant {
                body.carried_by = None;
            }
        }
        walk(&mut brains, &world, 61..=80);
        assert_eq!(brains.minds[&infant].trail, way);
        assert_ne!(brains.minds[&mother].trail, way);
    }

    #[test]
    fn the_same_seed_gives_the_same_trials_and_a_sleeper_out_lies_down_where_it_stands() {
        let rules = trials_at(60, 25);
        let twice = || {
            let mut world = field(200, 150, Pos::new(5, 5));
            for k in 1..6 {
                world.spawn_body(Pos::new(5 + k, 5));
            }
            let mut brains = piloted(&world);
            let mut news = Vec::new();
            let mut events = Vec::new();
            for _ in 0..3 * world.calendar().ticks_per_day() {
                events.clear();
                world.step(&rules, &mut events);
                for (_, decision) in brains.think(&world, &rules, &events) {
                    world.queue(decision.intention);
                }
                news.extend(brains.news());
            }
            (news, world.bodies().to_vec())
        };
        let (news, bodies) = twice();
        assert!(
            news.iter().any(|n| matches!(n, News::Trying { .. })),
            "hungry on a bare field, somebody tries: {news:?}"
        );
        assert_eq!((news, bodies), twice());
        // A body whose way is to sleep out lies down where night finds it;
        // the others walk home first.
        let mut world = field(64, 60, Pos::new(30, 30));
        let mut events = Vec::new();
        while !world.is_night(&rules) {
            world.advance(1, &rules, &mut events);
        }
        // Neither thirsty nor hungry: the night alone speaks.
        thirst(&mut world, 0);
        world.bodies[0].condition.hunger = Gauge::at(0);
        let id = world.bodies[0].id();
        let mut mind = Mind::new(Pos::new(5, 5));
        assert_eq!(
            decide_alone(&world, &rules, id, &mut mind),
            Some(Decision {
                intention: Intention::MoveTo {
                    body: id,
                    target: Pos::new(5, 5)
                },
                why: Why::Night
            })
        );
        let mut mind = Mind::new(Pos::new(5, 5));
        mind.ways.sleep_out = true;
        assert_eq!(
            decide_alone(&world, &rules, id, &mut mind),
            Some(Decision {
                intention: Intention::Sleep { body: id },
                why: Why::Night
            })
        );
    }

    // Company and the fire by place (D53, D55 amended 24 November 2026).

    /// The circle gathers by the home's place, not its tile: two
    /// neighbours a few tiles apart in one place of `place_tiles` sit at
    /// one fire, written once in the hearth at the place's middle.
    #[test]
    fn neighbours_in_one_place_share_one_fire() {
        let rules = fire_rules();
        let (mut world, mut brains) = camp_of(2, &rules);
        let ids: Vec<BodyId> = brains.minds.keys().copied().collect();
        // (5, 5) and (9, 10): two tiles, one place of 16.
        for (id, home) in ids.iter().zip([Pos::new(5, 5), Pos::new(9, 10)]) {
            let mind = brains.minds.get_mut(id).unwrap();
            mind.ways.home = home;
            mind.home_at_dusk = home;
            mind.night = Some(night_with([0; SENSES], 0, Vec::new()));
        }
        let news = night(&mut world, &rules, &mut brains, &ids);
        assert_eq!(
            brains.hearths().len(),
            1,
            "one fire: {:?}",
            brains.hearths()
        );
        let hearth = &brains.hearths()[&Pos::new(8, 8)];
        let Some(Record::Night { present, .. }) = brains.memory.get(hearth[0]) else {
            panic!("a night in the hearth");
        };
        assert_eq!(present.len(), 2);
        let others: Vec<u32> = news
            .iter()
            .filter_map(|n| match n {
                News::Company { others, .. } => Some(*others),
                _ => None,
            })
            .collect();
        assert_eq!(others, vec![1, 1], "each had the other");
    }

    /// The sociability is innate (D53, amended 24 November 2026): drawn
    /// from the run's seed and the id, 0 to 100, the same for the same
    /// seed, different from body to body and from seed to seed.
    #[test]
    fn sociability_is_drawn_from_the_seed_and_the_id() {
        let rules = fire_rules();
        let (world, _) = camp_of(12, &rules);
        let draw = |seed: u64| {
            let mut brains = Brains::new(seed);
            for body in world.bodies() {
                brains.adopt(&world, &rules, body.id());
            }
            brains
                .minds
                .values()
                .map(Mind::sociable)
                .collect::<Vec<_>>()
        };
        let first = draw(7);
        assert_eq!(first, draw(7), "the same seed, the same sociabilities");
        assert_ne!(first, draw(8), "another seed, others");
        assert!(first.iter().all(|&s| s <= 100));
        let distinct: BTreeSet<u8> = first.iter().copied().collect();
        assert!(distinct.len() > 6, "drawn body by body: {first:?}");
    }

    /// Company, felt at night at the fire, enters the night's notebook by
    /// sociability: with enough others nothing, with fewer in proportion,
    /// alone (not at the fire) the whole need; anyone counts alike.
    #[test]
    fn company_is_felt_at_the_fire_and_noted_with_the_night() {
        let mut rules = fire_rules();
        rules.needs.company = crate::content::Company::placeholders();
        let (mut world, mut brains) = camp_of(4, &rules);
        let ids: Vec<BodyId> = brains.minds.keys().copied().collect();
        for (id, sociable) in ids.iter().zip([100, 0, 50, 100]) {
            let mind = brains.minds.get_mut(id).unwrap();
            mind.sociable = sociable;
            mind.night = Some(night_with([0; SENSES], 0, Vec::new()));
        }
        // Three at the fire (two others each), the fourth not.
        night(&mut world, &rules, &mut brains, &ids[..3]);
        let lacked = |id: &BodyId| {
            let mind = &brains.minds[id];
            let l = mind
                .lived
                .iter()
                .find(|l| !l.grove)
                .expect("its night noted");
            l.per_night(l.losses[Sense::Company as usize])
        };
        let got: Vec<u64> = ids.iter().map(lacked).collect();
        assert_eq!(got, vec![666, 0, 250, 1000]);
    }

    /// Company is felt where one lies (D53, amended 25 November 2026): a
    /// band lying out together is not alone; one lying alone is.
    #[test]
    fn company_is_felt_where_one_lies_counting_those_lying_near() {
        let mut rules = fire_rules();
        rules.needs.company = crate::content::Company::placeholders();
        let (mut world, mut brains) = camp_of(5, &rules);
        let ids: Vec<BodyId> = brains.minds.keys().copied().collect();
        for id in &ids {
            let mind = brains.minds.get_mut(id).unwrap();
            mind.sociable = 100;
            mind.night = Some(night_with([0; SENSES], 0, Vec::new()));
        }
        // Two at the fire; two lying out together far from it, a third
        // lying out alone farther still. All asleep.
        for (i, at) in [
            (2, Pos::new(40, 40)),
            (3, Pos::new(43, 41)),
            (4, Pos::new(40, 10)),
        ] {
            world.bodies[i].at = at.centre();
        }
        for body in &mut world.bodies {
            body.condition.asleep = true;
        }
        let mut events = Vec::new();
        world.advance(world.calendar().ticks_per_day() / 2, &rules, &mut events);
        for (i, at) in [
            (2, Pos::new(40, 40)),
            (3, Pos::new(43, 41)),
            (4, Pos::new(40, 10)),
        ] {
            world.bodies[i].at = at.centre();
        }
        for body in &mut world.bodies {
            body.condition.asleep = true;
            (
                body.condition.thirst,
                body.condition.hunger,
                body.condition.cold,
            ) = (Gauge::at(0), Gauge::at(0), Gauge::at(0));
        }
        for &id in &ids[..2] {
            brains.join_fire(&world, &rules, id);
        }
        brains.vigil(&world, &rules);
        let news = brains.news();
        let others: Vec<u32> = ids
            .iter()
            .map(|id| {
                news.iter()
                    .find_map(|n| match n {
                        News::Company { body, others, .. } if body == id => Some(*others),
                        _ => None,
                    })
                    .expect("its company felt")
            })
            .collect();
        // Each at the fire has the other there, counted once; the two out
        // have each other; the lone one nobody.
        assert_eq!(others, vec![1, 1, 1, 1, 0]);
    }

    /// Company grades places and gives no order (D53, amended 24 November
    /// 2026): the same night with and without it leaves every way, plan
    /// and trial alike, and only the notebook differs.
    #[test]
    fn company_orders_nothing() {
        let run = |on: bool| {
            let (mut world, mut rules, mut brains, _, _) = deciding(4);
            rules.needs.company = if on {
                crate::content::Company::placeholders()
            } else {
                crate::content::Company::default()
            };
            let ids: Vec<BodyId> = brains.minds.keys().copied().collect();
            for mind in brains.minds.values_mut() {
                mind.sociable = 100;
                mind.night = Some(night_with([0; SENSES], 0, Vec::new()));
            }
            let news: Vec<News> = night(&mut world, &rules, &mut brains, &ids[..2])
                .into_iter()
                .filter(|n| !matches!(n, News::Company { .. }))
                .collect();
            let minds: Vec<_> = brains
                .minds
                .values()
                .map(|m| (m.ways, m.plan, m.trial.map(|t| t.way)))
                .collect();
            let notes: Vec<_> = brains.minds.values().map(|m| m.lived.clone()).collect();
            (news, minds, notes)
        };
        let (with, without) = (run(true), run(false));
        assert_eq!(with.0, without.0, "the same news");
        assert_eq!(with.1, without.1, "the same ways, plans and trials");
        assert_ne!(with.2, without.2, "only the notebook differs");
    }

    // The fire and the well (D55).

    /// The repository's content (its crops name the kinds), trials on as
    /// [`trials_at`] (100, 0), the fire on with the content's placeholders.
    fn fire_rules() -> Content {
        let mut rules = crate::crops::tests::content();
        let forced = trials_at(100, 0).needs.trials;
        rules.needs.trials = Trials {
            trial_after_days: forced.trial_after_days,
            trial_days: forced.trial_days,
            try_percent_by_will: forced.try_percent_by_will,
            imitate_percent: forced.imitate_percent,
            imitate_loss_percent: forced.imitate_loss_percent,
            ..rules.needs.trials
        };
        rules.needs.fire = Fire::placeholders();
        rules
    }

    /// A field where brambles bear, `count` bodies at one camp, every
    /// body's will at 0 (nobody goes looking), the fire and the decisions
    /// of the placeholders (D56); the bramble's number and the camp.
    fn deciding(count: u32) -> (World, Content, Brains, u16, Pos) {
        let (mut world, mut rules, first, _) = by_a_ripe_bramble(0);
        rules.needs.fire = Fire::placeholders();
        rules.needs.decisions = crate::content::Decisions::placeholders();
        let at = world.body(first).unwrap().pos();
        for k in 1..count {
            let k = i32::try_from(k).unwrap();
            world.spawn_body(Pos::new(at.x + k % 3, at.y + k / 3));
        }
        let mut brains = piloted_with(&world, &rules);
        let camp = brains.minds[&first].ways.home;
        for mind in brains.minds.values_mut() {
            mind.will = 0;
            mind.ways.home = camp;
            mind.home_at_dusk = camp;
        }
        let bramble = brains.food.numbers["bramble"];
        seasons_seen(&world, &rules, &mut brains);
        (world, rules, brains, bramble, camp)
    }

    /// Every mind has seen each kind's season as it is now (amended 1
    /// December 2026: a season is known by seeing or being told).
    fn seasons_seen(world: &World, rules: &Content, brains: &mut Brains) {
        brains.food.refresh(world, rules);
        let day = u32::try_from(today(world)).unwrap();
        let kinds = u16::try_from(brains.food.kinds.len()).unwrap();
        for mind in brains.minds.values_mut() {
            for kind in 0..kinds {
                mind.seasons.learn(kind, brains.food.now(kind), day, false);
            }
        }
    }

    /// One mind has seen each kind's season as it is in `food` now.
    fn mind_saw_seasons(food: &Food, mind: &mut Mind) {
        let kinds = u16::try_from(food.kinds.len()).unwrap();
        for kind in 0..kinds {
            mind.seasons.learn(kind, food.now(kind), 0, false);
        }
    }

    /// The decisions of one evening at `camp` among `present` (D56).
    fn decide_evening(
        world: &World,
        rules: &Content,
        brains: &mut Brains,
        camp: Pos,
        present: &[BodyId],
    ) -> Vec<News> {
        brains.food.refresh(world, rules);
        let day = u32::try_from(today(world)).unwrap();
        brains.fire_decide(world, rules, (camp, day - 1, world.tick().0), present, true);
        brains.news()
    }

    fn act_of(brains: &Brains, id: BodyId) -> (Act, Option<PlaceKey>, Option<BodyId>) {
        let plan = brains.minds[&id].plan.expect("a plan");
        (plan.act, plan.place, plan.leader)
    }

    /// A mind of `innate` will holding the placeholders' confidences
    /// (D50 amended, D56).
    fn tempered(innate: u8) -> (Mind, Temperance) {
        let temper = Temperance::placeholders();
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.set_innate(innate, &temper);
        (mind, temper)
    }

    #[test]
    fn the_first_failures_cost_nothing_and_the_bold_bear_more_of_them() {
        let temper = Temperance::placeholders();
        assert_eq!((temper.bears(5), temper.bears(95)), (2, 5));
        let (mut timid, mut bold) = (
            Confidence {
                milli: 50_000,
                failures: 0,
                successes: 0,
            },
            Confidence {
                milli: 50_000,
                failures: 0,
                successes: 0,
            },
        );
        for _ in 0..5 {
            timid.fail(temper.bears(5), temper.failure_milli);
            bold.fail(temper.bears(95), temper.failure_milli);
        }
        // The timid: free, free, then 1, 2, 3 points; the bold: all free.
        assert_eq!(timid.milli, 44_000);
        assert_eq!(bold.milli, 50_000);
        // A sixth costs the bold its first point, the timid four more.
        timid.fail(temper.bears(5), temper.failure_milli);
        bold.fail(temper.bears(95), temper.failure_milli);
        assert_eq!((timid.milli, bold.milli), (40_000, 49_000));
    }

    #[test]
    fn a_success_weighs_more_the_later_it_comes_and_forgets_the_streak() {
        let temper = Temperance::placeholders();
        let early = temper.success_milli(2, 0, 25);
        let late = temper.success_milli(2, 6, 25);
        assert!(early > 0 && late == early * 7, "{early} {late}");
        let mut c = Confidence {
            milli: 20_000,
            failures: 6,
            successes: 0,
        };
        c.succeed(late);
        assert_eq!(c.failures, 0);
        assert_eq!(c.milli, 20_000 + u32::try_from(late).unwrap());
    }

    #[test]
    fn average_luck_keeps_the_will_where_it_is_bad_luck_wears_it_good_luck_raises_it() {
        let temper = Temperance::placeholders();
        // Gains and losses over many draws, unclamped, by a fixed
        // sequence (a linear congruence: the same everywhere).
        let run = |bears: u32, percent: u64| {
            let (mut gains, mut losses, mut failures) = (0_u64, 0_u64, 0_u32);
            let mut x: u64 = 12_345;
            for _ in 0..400_000 {
                x = x
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                if (x >> 33) % 100 < percent {
                    gains += temper.success_milli(bears, failures, temper.kept_percent);
                    failures = 0;
                } else {
                    failures += 1;
                    losses +=
                        u64::from(temper.failure_milli) * u64::from(failures.saturating_sub(bears));
                }
            }
            (gains, losses)
        };
        for bears in [2, 4, 6] {
            let (gains, losses) = run(bears, 25);
            let gap = gains.abs_diff(losses) * 100 / losses;
            assert!(gap <= 3, "bears {bears}: gains {gains}, losses {losses}");
            let (gains, losses) = run(bears, 15);
            assert!(gains < losses, "bad luck wears it: bears {bears}");
            let (gains, losses) = run(bears, 40);
            assert!(gains > losses, "good luck raises it: bears {bears}");
        }
    }

    #[test]
    fn a_day_that_succeeds_is_worth_the_odds_against_it() {
        let temper = Temperance::placeholders();
        assert_eq!(
            temper.day_success_milli(75),
            333,
            "explore: a third of a failure"
        );
        assert_eq!(temper.day_success_milli(50), 1_000, "gather: one failure");
        assert_eq!(temper.day_success_milli(90), 111, "stay: a ninth");
        // Over a hundred days at the expected rate, the successes weigh
        // what the failures would if each one cost.
        for percent in [50_u32, 75, 90] {
            let gains = temper.day_success_milli(percent) * u64::from(percent);
            let costs = u64::from(temper.failure_milli) * u64::from(100 - percent);
            assert!(
                gains.abs_diff(costs) <= 100,
                "{percent} %: {gains} against {costs}"
            );
        }
        let (mut mind, temper) = tempered(20);
        let explore = temper.activity("explore").unwrap();
        let before = mind.confidence[explore].milli;
        mind.judge_day(&temper, explore, true, (BodyId(1), 0));
        assert_eq!(
            mind.confidence[explore].milli,
            before + 333,
            "a place found counts"
        );
    }

    #[test]
    fn the_temperament_comes_back_half_its_gap_in_two_age_years() {
        let (mut mind, temper) = tempered(10);
        mind.will = 90;
        mind.confidence[1].milli = 90_000;
        // A season, two age-years at calendar v1.
        mind.relax(&temper);
        assert!((48..=52).contains(&mind.will), "{}", mind.will);
        assert!((48..=52).contains(&mind.confidence[1].points()));
        assert_eq!(mind.confidence[0].points(), 10, "at its innate already");
    }

    #[test]
    fn each_activity_keeps_its_own_streak() {
        let (mut mind, temper) = tempered(5);
        let at = (BodyId(1), 0);
        for _ in 0..3 {
            mind.judge_day(&temper, 0, false, at);
        }
        let news = mind.judge_day(&temper, 1, false, at);
        assert_eq!(
            (mind.confidence[0].failures, mind.confidence[1].failures),
            (3, 1)
        );
        assert!(matches!(
            news,
            Some(News::Judged {
                activity: 1,
                success: false,
                confidence: 5,
                ..
            })
        ));
        mind.judge_day(&temper, 1, true, at);
        assert_eq!(
            (mind.confidence[0].failures, mind.confidence[1].failures),
            (3, 0)
        );
        assert_eq!(
            mind.confidence[0].points(),
            4,
            "explore paid its third failure"
        );
        assert!(mind.confidence[1].milli > 5_000, "gather gained");
        assert_eq!(mind.will, 5, "the will moves by trials, not by days");
    }

    #[test]
    fn going_looking_is_its_habit_times_its_confidence_and_never_falls_to_nothing() {
        let (_, mut rules, _, _) = by_a_ripe_bramble(0);
        rules.needs.decisions = crate::content::Decisions::placeholders();
        rules.needs.temperance = Temperance::placeholders();
        let (mut mind, _) = tempered(20);
        assert_eq!(
            mind.lean_to_look(&rules),
            100,
            "even: no habit, even confidence"
        );
        mind.confidence[0].milli = 60_000;
        assert_eq!(mind.lean_to_look(&rules), 260);
        mind.habit.push(Act::Looked.code() | HABIT_FOUND);
        assert_eq!(
            mind.lean_to_look(&rules),
            150 * 260 / 100,
            "a look out that found weighs as in PR 1, times the confidence"
        );
        mind.habit.clear();
        mind.confidence[0].milli = 0;
        mind.confidence[1].milli = 100_000;
        assert_eq!(
            mind.lean_to_look(&rules),
            u64::from(rules.needs.decisions.habit_floor),
            "a weight, never a ban"
        );
    }

    #[test]
    fn being_joined_at_the_fire_gives_its_caller_confidence() {
        let (world, mut rules, mut brains, bramble, camp) = deciding(3);
        rules.needs.temperance = Temperance::placeholders();
        rules.needs.decisions.look_percent_by_will = vec![(0, 0)];
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let p = (here.0 + 1, here.1);
        let food = brains.food.clone();
        for (id, mind) in &mut brains.minds {
            mind.places.insert(p, place_with(&food, bramble, 6));
            mind.set_innate(
                if *id == BodyId(3) { 60 } else { 20 },
                &rules.needs.temperance,
            );
        }
        decide_evening(
            &world,
            &rules,
            &mut brains,
            camp,
            &[BodyId(1), BodyId(2), BodyId(3)],
        );
        assert_eq!(act_of(&brains, BodyId(3)).0, Act::Called);
        let caller = &brains.minds[&BodyId(3)];
        // Two joined: half a point each, to its will and its gathering.
        assert_eq!((caller.will, caller.will_rest), (61, 0));
        assert_eq!(caller.confidence[1].milli, 61_000);
        assert_eq!(brains.minds[&BodyId(1)].will, 20, "joining gives nothing");
    }

    #[test]
    fn a_streak_of_successes_weighs_more_and_a_failure_ends_it() {
        let temper = Temperance::placeholders();
        assert_eq!(temper.streak_success_milli(50, 0), 1_000);
        assert_eq!(
            temper.streak_success_milli(50, 2),
            1_500,
            "halfway to twice"
        );
        assert_eq!(temper.streak_success_milli(50, 4), 2_000);
        assert_eq!(temper.streak_success_milli(50, 9), 2_000, "held beyond");
        let (mut mind, temper) = tempered(20);
        let gather = temper.activity("gather").unwrap();
        let at = (BodyId(1), 0);
        let mut gains = Vec::new();
        for _ in 0..3 {
            let before = mind.confidence[gather].milli;
            mind.judge_day(&temper, gather, true, at);
            gains.push(mind.confidence[gather].milli - before);
        }
        assert_eq!(gains, [1_000, 1_250, 1_500]);
        mind.judge_day(&temper, gather, false, at);
        assert_eq!(mind.confidence[gather].successes, 0, "a failure ends it");
        let before = mind.confidence[gather].milli;
        mind.judge_day(&temper, gather, true, at);
        assert_eq!(mind.confidence[gather].milli - before, 1_000);
    }

    #[test]
    fn a_follower_back_fed_counts_once_as_its_callers_day_of_gathering() {
        let (world, mut rules, id, _) = by_a_ripe_bramble(0);
        rules.needs.decisions = crate::content::Decisions::placeholders();
        rules.needs.temperance = Temperance::placeholders();
        let body = world.body(id).unwrap();
        let judged_gather = |act: Act, indirect: bool| {
            let (mut mind, _) = tempered(20);
            mind.plan = Some(Plan {
                day: 3,
                act,
                place: None,
                leader: None,
                octant: 0,
                legs: 0,
                done: false,
                asked: None,
                moving: false,
            });
            let mut news = Vec::new();
            close_habit(
                (&rules, world.calendar().days_per_cycle()),
                body,
                id,
                &mut mind,
                (3, 0, 0),
                (Some(true), false, indirect),
                &mut news,
            );
            news.iter()
                .filter_map(|n| match n {
                    News::Judged {
                        activity: 1,
                        success,
                        ..
                    } => Some(*success),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            judged_gather(Act::Called, false),
            [false],
            "back with nothing"
        );
        assert_eq!(
            judged_gather(Act::Called, true),
            [true],
            "a member came back fed"
        );
        assert_eq!(
            judged_gather(Act::Nothing, true),
            [true],
            "it stayed, the one it answered came back fed: once"
        );
        assert_eq!(judged_gather(Act::Nothing, false), Vec::<bool>::new());
    }

    #[test]
    fn each_body_believes_its_own_best_a_belief_wears_and_fades() {
        let rep = crate::content::Reputation::placeholders();
        let mut memory = Store::new();
        let (a, b) = (BodyId(1), BodyId(2));
        let (x, y) = (BodyId(7), BodyId(8));
        let gather = activity_index("gather");
        let (mut ma, mut mb) = (Mind::new(Pos::new(0, 0)), Mind::new(Pos::new(0, 0)));
        assert!(ma.believe((a, a), (gather, x), 20, (&mut memory, &rep, 10)));
        assert!(mb.believe((b, b), (gather, x), 20, (&mut memory, &rep, 10)));
        assert_eq!(ma.believed(&memory, &rep, gather, 10), Some((x, 20)));
        let record = ma.reputed[0].access.record;
        assert_eq!(memory.refs(record), 2, "one record, held by each");
        // Each its own: b followed y and came back fed; a did not.
        assert!(!mb.believe((b, b), (gather, y), 10, (&mut memory, &rep, 10)));
        assert!(mb.believe((b, b), (gather, y), 30, (&mut memory, &rep, 11)));
        assert_eq!(mb.believed(&memory, &rep, gather, 11), Some((y, 30)));
        assert_eq!(ma.believed(&memory, &rep, gather, 11), Some((x, 19)));
        assert_eq!(memory.refs(record), 1, "b let it go");
        // Worn by a follower back empty, faded by the days.
        assert!(ma.believe((a, a), (gather, x), -15, (&mut memory, &rep, 12)));
        assert_eq!(ma.believed(&memory, &rep, gather, 12), Some((x, 3)));
        assert_eq!(ma.believed(&memory, &rep, gather, 14), Some((x, 1)));
        assert_eq!(ma.believed(&memory, &rep, gather, 15), None, "faded");
        assert!(
            !ma.believe((a, a), (gather, a), 50, (&mut memory, &rep, 15)),
            "never itself"
        );
        assert!(
            !ma.believe(
                (a, a),
                (activity_index("stay"), x),
                50,
                (&mut memory, &rep, 15)
            ),
            "an activity not reputed"
        );
        ma.forget_all(&mut memory);
        assert_eq!(memory.refs(record), 0);
    }

    #[test]
    fn a_caller_judges_a_companion_over_several_outings_never_on_one() {
        let dec = crate::content::Decisions::placeholders();
        let mut mind = Mind::new(Pos::new(0, 0));
        let who = BodyId(5);
        let fact = |day, flags| Fact { who, day, flags };
        mind.note(fact(1, FACT_WAITED), dec.facts_kept);
        assert_eq!(mind.review(who, &dec), Review::Unsaid, "one bad day");
        mind.note(fact(2, 0), dec.facts_kept);
        mind.note(fact(3, FACT_LITTLE), dec.facts_kept);
        assert_eq!(
            mind.review(who, &dec),
            Review::Aside,
            "two of its last three"
        );
        mind.note(fact(4, FACT_ASIDE), dec.facts_kept);
        assert_eq!(mind.review(who, &dec), Review::Unsaid, "judged anew");
        mind.note(fact(5, 0), dec.facts_kept);
        mind.note(fact(6, 0), dec.facts_kept);
        assert_eq!(mind.review(who, &dec), Review::Good, "two good in a row");
        for day in 7..50 {
            mind.note(fact(day, 0), dec.facts_kept);
        }
        assert_eq!(mind.companions.len(), 32, "facts_kept");
    }

    /// Three at a camp knowing a place `p` with room for all; 3 bold.
    fn reviewing() -> (World, Content, Brains, PlaceKey, Pos) {
        let (world, mut rules, mut brains, bramble, camp) = deciding(3);
        rules.needs.temperance = Temperance::placeholders();
        rules.needs.reputation = crate::content::Reputation::placeholders();
        rules.needs.decisions.look_percent_by_will = vec![(0, 0)];
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let p = (here.0 + 1, here.1);
        let food = brains.food.clone();
        for (id, mind) in &mut brains.minds {
            mind.places.insert(p, place_with(&food, bramble, 12));
            mind.set_innate(
                if *id == BodyId(3) { 60 } else { 20 },
                &rules.needs.temperance,
            );
        }
        (world, rules, brains, p, camp)
    }

    #[test]
    fn the_caller_calls_the_good_first_and_sets_aside_the_slow_but_not_its_child() {
        let (mut world, rules, mut brains, p, camp) = reviewing();
        let (one, two, lead) = (BodyId(1), BodyId(2), BodyId(3));
        let keep = rules.needs.decisions.facts_kept;
        let mind = brains.minds.get_mut(&lead).unwrap();
        for day in 1..=2 {
            mind.note(
                Fact {
                    who: one,
                    day,
                    flags: FACT_WAITED,
                },
                keep,
            );
            mind.note(
                Fact {
                    who: two,
                    day,
                    flags: 0,
                },
                keep,
            );
        }
        let all = [one, two, lead];
        let news = decide_evening(&world, &rules, &mut brains, camp, &all);
        assert!(news.iter().any(|n| matches!(n,
            News::Aside { leader, body, .. } if *leader == lead && *body == one)));
        assert_eq!(act_of(&brains, two), (Act::Joined, Some(p), Some(lead)));
        assert_ne!(act_of(&brains, one).2, Some(lead), "refused");
        assert_eq!(
            brains.minds[&one].confidence[1].failures, 1,
            "a failure, borne free"
        );
        let review = news.iter().find_map(|n| match n {
            News::Evening { review, .. } => Some(*review),
            _ => None,
        });
        assert_eq!(
            review.map(|r| (r.named, r.aside, r.refused)),
            Some((1, 1, 1))
        );
        // The next evening it was set aside: judged anew, it may come.
        let news = decide_evening(&world, &rules, &mut brains, camp, &all);
        assert!(!news.iter().any(|n| matches!(n, News::Aside { .. })));
        // Its own child it never sets aside.
        world.set_parents(one, None, Some(lead));
        let mind = brains.minds.get_mut(&lead).unwrap();
        for day in 3..=4 {
            mind.note(
                Fact {
                    who: one,
                    day,
                    flags: FACT_LITTLE,
                },
                keep,
            );
        }
        let news = decide_evening(&world, &rules, &mut brains, camp, &all);
        assert!(!news.iter().any(|n| matches!(n, News::Aside { .. })));
        assert_eq!(act_of(&brains, one).2, Some(lead));
    }

    #[test]
    fn the_review_holds_only_to_the_parts_it_is_given() {
        let note = |brains: &mut Brains, keep: u32, (one, two, lead): (BodyId, BodyId, BodyId)| {
            let mind = brains.minds.get_mut(&lead).unwrap();
            for day in 1..=2 {
                mind.note(
                    Fact {
                        who: one,
                        day,
                        flags: FACT_WAITED,
                    },
                    keep,
                );
                mind.note(
                    Fact {
                        who: two,
                        day,
                        flags: 0,
                    },
                    keep,
                );
            }
        };
        let trio = (BodyId(1), BodyId(2), BodyId(3));
        let all = [trio.0, trio.1, trio.2];
        let evening = |parts: &[&str]| {
            let (world, mut rules, mut brains, _, camp) = reviewing();
            rules.needs.decisions.review_parts = parts.iter().map(|&p| p.to_owned()).collect();
            note(&mut brains, rules.needs.decisions.facts_kept, trio);
            let news = decide_evening(&world, &rules, &mut brains, camp, &all);
            let review = news.iter().find_map(|n| match n {
                News::Evening { review, .. } => Some((review.named, review.aside)),
                _ => None,
            });
            let named = news.iter().any(|n| matches!(n, News::Named { .. }));
            (review, named, brains.minds[&trio.0].confidence[1].failures)
        };
        assert_eq!(evening(&[]), (Some((0, 0)), false, 0), "the facts alone");
        assert_eq!(
            evening(&["set_aside"]),
            (Some((0, 1)), false, 0),
            "set aside, free"
        );
        assert_eq!(
            evening(&["set_aside", "aside_costs"]),
            (Some((0, 1)), false, 1),
            "set aside, at a cost"
        );
        assert_eq!(evening(&["names"]), (Some((1, 0)), true, 0), "named only");
    }

    #[test]
    fn one_with_no_place_asks_whom_it_believes_best_and_goes_where_it_is_told() {
        let (world, rules, mut brains, p, camp) = reviewing();
        let (asker, answerer) = (BodyId(1), BodyId(2));
        let side = place_side(&rules);
        let q = (p.0 + 2, p.1);
        let bramble = brains.food.numbers["bramble"];
        let food = brains.food.clone();
        let day = u32::try_from(today(&world)).unwrap();
        let (record, _) = brains.memory.intern(Record::Place {
            place: q,
            day: day - 1,
            witness: answerer,
            states: vec![(bramble, 2)],
        });
        for (id, mind) in &mut brains.minds {
            mind.places.clear();
            if *id == answerer {
                let mut place = place_with(&food, bramble, 12);
                place.access = Some(Access {
                    record,
                    by: answerer,
                    day: day - 1,
                });
                mind.places.insert(q, place);
            }
        }
        let rep = rules.needs.reputation.clone();
        let mind = brains.minds.get_mut(&asker).unwrap();
        mind.believe(
            (asker, asker),
            (activity_index("explore"), answerer),
            40,
            (&mut brains.memory, &rep, day),
        );
        let all = [asker, answerer, BodyId(3)];
        let before = (brains.clone(), world.tick());
        let news = decide_evening(&world, &rules, &mut brains, camp, &all);
        assert!(news.iter().any(|n| matches!(n,
            News::Asked { body, of, place: Some(at), .. }
                if *body == asker && *of == answerer && *at == q)));
        let plan = brains.minds[&asker].plan.unwrap();
        assert_eq!(plan.place, Some(q), "where it was told");
        assert_eq!(plan.asked, Some((answerer, activity_index("explore"))));
        assert!(within(place_centre(q, side), camp, 200));
        // The third believes nobody: it does not ask.
        assert_eq!(
            news.iter()
                .filter(|n| matches!(n, News::Asked { .. }))
                .count(),
            1
        );
        // The same world, the same answers.
        let (mut again, _) = before;
        let replay = decide_evening(&world, &rules, &mut again, camp, &all);
        assert_eq!(news, replay);
        assert_eq!(again.minds[&asker].plan, brains.minds[&asker].plan);
    }

    #[test]
    fn at_nightfall_a_follower_back_fed_believes_its_caller_and_the_caller_notes_who_it_waited_for()
    {
        let (world, rules, mut brains, p, _) = reviewing();
        let (member, lead) = (BodyId(1), BodyId(3));
        let day = today(&world);
        let day32 = u32::try_from(day).unwrap();
        let plan = |act, leader| Plan {
            day: day32,
            act,
            place: Some(p),
            leader,
            octant: 0,
            legs: 0,
            done: false,
            asked: None,
            moving: false,
        };
        brains.minds.get_mut(&member).unwrap().plan = Some(plan(Act::Joined, Some(lead)));
        brains.minds.get_mut(&lead).unwrap().plan = Some(plan(Act::Called, Some(lead)));
        let need = need_kj_per_day(&rules, world.body(member).unwrap());
        brains.minds.get_mut(&member).unwrap().gathered_today_kj = need;
        brains.groups.insert(
            lead,
            Group {
                day: day32,
                called: p,
                place: p,
                members: vec![lead, member],
                taken: BTreeMap::new(),
                full: BTreeSet::new(),
                followed: BTreeSet::new(),
                left: BTreeSet::new(),
                home_full: BTreeSet::new(),
                busy: BTreeSet::new(),
                corpse: None,
                arrived: BTreeMap::new(),
                dawn: 0,
                home: false,
                ended: None,
                held: false,
                waited: 0,
                started: true,
                waited_for: BTreeSet::from([member]),
                moves: None,
            },
        );
        let follows = brains.follows_today(&world, &rules, day);
        assert_eq!(follows.len(), 1);
        assert!(follows[0].fed && follows[0].whom == lead && follows[0].how == FOLLOW_JOINED);
        // It gathered its day's need, but ate it on the way: its caller
        // sees it back with nothing (no telepathy, amended 1 December
        // 2026).
        let mut ate = brains.clone();
        ate.review_day(&world, &rules, day, &follows);
        assert_eq!(
            ate.minds[&lead].companions[0].flags,
            FACT_WAITED | FACT_LITTLE,
            "what it ate unseen is not what it brought"
        );
        // It laid it at the hearth in its caller's sight.
        brains.minds.get_mut(&member).unwrap().put_seen_kj = need;
        brains.review_day(&world, &rules, day, &follows);
        let rep = &rules.needs.reputation;
        assert_eq!(
            brains.minds[&member].believed(&brains.memory, rep, activity_index("gather"), day32),
            Some((lead, 20))
        );
        assert_eq!(
            brains.minds[&lead].companions,
            [Fact {
                who: member,
                day: day32,
                flags: FACT_WAITED
            }],
            "it waited for it; it came back fed"
        );
        assert_eq!(brains.accounts, [(lead, vec![member], (1, 1, 0))]);
    }

    #[test]
    fn the_bold_speak_first_a_witness_calls_for_what_it_saw_and_a_place_taken_whole_is_passed_over()
    {
        let (world, rules, mut brains, bramble, camp) = deciding(3);
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let (p, q) = ((here.0 + 1, here.1), (here.0 + 3, here.1));
        let food = brains.food.clone();
        for mind in brains.minds.values_mut() {
            // P: four brambles holding, room for two; Q: one, room for one.
            mind.places.insert(p, place_with(&food, bramble, 4));
            mind.places.insert(q, place_with(&food, bramble, 1));
        }
        // 3 is the boldest and speaks first, then 1, then 2.
        brains.minds.get_mut(&BodyId(3)).unwrap().will = 60;
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 50;
        brains.minds.get_mut(&BodyId(2)).unwrap().will = 30;
        let mut rules = rules;
        rules.needs.decisions.look_percent_by_will = vec![(0, 0)];
        let news = decide_evening(
            &world,
            &rules,
            &mut brains,
            camp,
            &[BodyId(1), BodyId(2), BodyId(3)],
        );
        assert_eq!(
            act_of(&brains, BodyId(3)),
            (Act::Called, Some(p), Some(BodyId(3)))
        );
        assert_eq!(
            act_of(&brains, BodyId(1)),
            (Act::Joined, Some(p), Some(BodyId(3)))
        );
        // P's room taken whole: 2 passes it over, calls Q, nobody joins:
        // it goes alone.
        assert_eq!(act_of(&brains, BodyId(2)), (Act::Alone, Some(q), None));
        assert_eq!(
            brains.groups[&BodyId(3)].members,
            vec![BodyId(3), BodyId(1)]
        );
        assert!(
            news.iter().any(|n| matches!(
                n,
                News::Evening {
                    skipped: 1,
                    calls_full: 1,
                    ..
                }
            )),
            "{news:?}"
        );
    }

    #[test]
    fn a_place_only_heard_of_is_gone_to_alone_and_takes_room_by_its_told_state() {
        let (world, rules, mut brains, bramble, camp) = deciding(3);
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let r = (here.0 + 1, here.1 + 1);
        let food = brains.food.clone();
        for (i, mind) in brains.minds.values_mut().enumerate() {
            // Heard of from body 9, as two brambles holding: room for one.
            let mut place = place_with(&food, bramble, 2);
            place.access = Some(Access {
                record: 1,
                by: BodyId(9),
                day: 1,
            });
            mind.places.insert(r, place);
            mind.will = u8::try_from(30 - i).unwrap();
        }
        let mut rules = rules;
        rules.needs.decisions.look_percent_by_will = vec![(0, 0)];
        decide_evening(
            &world,
            &rules,
            &mut brains,
            camp,
            &[BodyId(1), BodyId(2), BodyId(3)],
        );
        assert_eq!(act_of(&brains, BodyId(1)), (Act::Alone, Some(r), None));
        // Nobody leads on hearsay; the room taken, the others say nothing.
        assert_eq!(act_of(&brains, BodyId(2)).0, Act::Nothing);
        assert_eq!(act_of(&brains, BodyId(3)).0, Act::Nothing);
        assert!(brains.groups.is_empty());
    }

    #[test]
    fn a_child_takes_its_mothers_decision() {
        let (mut world, rules, mut brains, bramble, camp) = deciding(5);
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let p = (here.0 + 1, here.1);
        let food = brains.food.clone();
        for mind in brains.minds.values_mut() {
            mind.places.insert(p, place_with(&food, bramble, 4));
        }
        // 3 is a child of ten whose mother is 2, 4 one of five, 5 one of
        // six whose mother is away; 1 speaks first.
        for (child, years, mother) in [(3, 10, Some(2)), (4, 5, Some(2)), (5, 6, Some(9))] {
            world.set_birth(BodyId(child), years * 50, crate::Sex::Female);
            world
                .bodies
                .iter_mut()
                .find(|b| b.id() == BodyId(child))
                .unwrap()
                .mother = mother.map(BodyId);
        }
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 50;
        brains.minds.get_mut(&BodyId(5)).unwrap().will = 100;
        let mut rules = rules;
        rules.needs.decisions.look_percent_by_will = vec![(0, 0)];
        rules.needs.pooling = crate::content::Pooling::placeholders();
        decide_evening(
            &world,
            &rules,
            &mut brains,
            camp,
            &[BodyId(1), BodyId(2), BodyId(3), BodyId(4), BodyId(5)],
        );
        // 29 November 2026: children under eight took 16 % of the fire's
        // choices, gathered nothing in any, and a toddler called a group
        // 28 times. A child its hearth feeds says nothing, its mother
        // there or not, and is no member of a group (amended 30 November
        // 2026).
        for small in [BodyId(4), BodyId(5)] {
            assert_eq!(act_of(&brains, small), (Act::Nothing, None, None));
        }
        assert_eq!(
            act_of(&brains, BodyId(1)),
            (Act::Called, Some(p), Some(BodyId(1)))
        );
        assert_eq!(
            act_of(&brains, BodyId(2)),
            (Act::Joined, Some(p), Some(BodyId(1)))
        );
        // Past the room, with its mother all the same.
        assert_eq!(
            act_of(&brains, BodyId(3)),
            (Act::Joined, Some(p), Some(BodyId(1)))
        );
        assert_eq!(brains.groups[&BodyId(1)].members.len(), 3);
    }

    #[test]
    fn going_looking_is_drawn_by_will_toward_the_least_known_way_and_weighed_by_habit() {
        let (world, rules, mut brains, bramble, camp) = deciding(2);
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let food = brains.food.clone();
        for mind in brains.minds.values_mut() {
            // Places east only: west, south and north are the least known.
            mind.places
                .insert((here.0 + 2, here.1), place_with(&food, bramble, 2));
        }
        let mut rules = rules;
        rules.needs.decisions.look_percent_by_will = vec![(0, 0), (100, 100)];
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 100;
        decide_evening(&world, &rules, &mut brains, camp, &[BodyId(1), BodyId(2)]);
        let plan = brains.minds[&BodyId(1)].plan.unwrap();
        assert_eq!(plan.act, Act::Looked);
        assert_ne!(
            DIRECTIONS[usize::from(plan.octant)],
            (1, 0),
            "not the known way"
        );
        // A will of 0 never looks.
        assert_ne!(act_of(&brains, BodyId(2)).0, Act::Looked);
        // The habit: two days looked and found, one for nothing: +50 %.
        let dec = &rules.needs.decisions;
        let mut mind = Mind::new(camp);
        let looked = Act::Looked.code();
        mind.habit = vec![
            looked | HABIT_FOUND,
            looked | HABIT_FOUND,
            looked,
            Act::Alone.code(),
        ];
        assert_eq!(mind.look_weight(dec), 150);
        mind.habit = vec![looked; 10];
        assert_eq!(
            mind.look_weight(dec),
            u64::from(dec.habit_floor),
            "never under the floor"
        );
    }

    #[test]
    fn the_same_evening_gives_the_same_decisions_and_without_them_nothing_is_said() {
        let (world, rules, brains, bramble, camp) = deciding(5);
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let food = brains.food.clone();
        let mut brains = brains;
        for (i, mind) in brains.minds.values_mut().enumerate() {
            let i = i32::try_from(i).unwrap();
            mind.places
                .insert((here.0 + 1 + i % 2, here.1), place_with(&food, bramble, 3));
            mind.will = u8::try_from(20 + 15 * i).unwrap();
        }
        let present: Vec<BodyId> = brains.minds.keys().copied().collect();
        let mut again = brains.clone();
        let a = decide_evening(&world, &rules, &mut brains, camp, &present);
        let b = decide_evening(&world, &rules, &mut again, camp, &present);
        assert_eq!(a, b);
        let mut off = rules.clone();
        off.needs.decisions = crate::content::Decisions::default();
        let mut quiet = brains.clone();
        for mind in quiet.minds.values_mut() {
            mind.plan = None;
        }
        quiet.groups.clear();
        let news = decide_evening(&world, &off, &mut quiet, camp, &present);
        assert!(news.is_empty(), "{news:?}");
        assert!(quiet.minds.values().all(|m| m.plan.is_none()));
    }

    /// `id` drew at nightfall a home of its own notebook at `to`, `gain`
    /// better (D56, amended 24 November 2026): held for the dawn's fire.
    fn calling_at(world: &World, brains: &mut Brains, id: BodyId, to: Pos, gain: i64) {
        let day = today(world);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.calling = Some(Calling {
            to,
            gain,
            trial: Trial {
                way: Way::Home,
                before: mind.ways,
                started_day: day,
                before_days: Lately::default(),
                heard: HeardDays::default(),
                caller: None,
                problem: None,
            },
        });
    }

    /// What the move called at the evening weighed, listener by listener.
    fn weighed_of(news: &[News]) -> Vec<Weighed> {
        news.iter()
            .find_map(|n| match n {
                News::MoveCalled { weighed, .. } => Some(weighed.clone()),
                _ => None,
            })
            .expect("a move called")
    }

    #[test]
    fn a_move_called_at_the_fire_is_joined_by_some_and_not_by_others_each_at_its_balance() {
        let (world, mut rules, mut brains, _, camp) = deciding(8);
        rules.needs.company = crate::content::Company::placeholders();
        // The move's cost aside here: its own test weighs it.
        rules.needs.trials.move_repay_seasons = 100_000;
        let to = Pos::new(camp.x + 40, camp.y);
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 90;
        for (&id, mind) in &mut brains.minds {
            // The second needs no company; the others need a crowd.
            mind.sociable = if id == BodyId(2) { 0 } else { 100 };
        }
        calling_at(&world, &mut brains, BodyId(1), to, 400);
        let present: Vec<BodyId> = (1..=8).map(BodyId).collect();
        let news = decide_evening(&world, &rules, &mut brains, camp, &present);
        assert_eq!(
            act_of(&brains, BodyId(1)),
            (Act::Moves, None, Some(BodyId(1)))
        );
        assert_eq!(
            act_of(&brains, BodyId(2)),
            (Act::Joined, None, Some(BodyId(1)))
        );
        let weighed = weighed_of(&news);
        assert_eq!(weighed.len(), 7, "each who heard it weighed it");
        // The loner: the gain told at its trust, nothing to lack.
        assert!(weighed[0].joined && weighed[0].balance > MARGIN_PERMILLE);
        assert_eq!(weighed[0].balance, 400 * i64::from(weighed[0].trust) / 100);
        // The sociable: weighed in rounds, each knowing the others' answers
        // (D56, amended 25 November 2026), the crowd goes together: none
        // would lack anyone there. Each its own balance.
        for w in &weighed[1..] {
            assert!(w.joined && w.balance > MARGIN_PERMILLE, "{w:?}");
            assert_eq!(act_of(&brains, w.body).0, Act::Joined);
        }
        // Each who joined opened its own trial of the home there, judged
        // alone; they walk as one group.
        for id in (1..=8).map(BodyId) {
            let mind = &brains.minds[&id];
            assert_eq!(mind.ways.home, to);
            assert!(mind.calling.is_none());
            let trial = mind.trial.expect("its trial");
            assert_eq!((trial.way, trial.before.home), (Way::Home, camp));
            assert!(mind.plan.unwrap().moving);
        }
        assert_eq!(
            brains.minds[&BodyId(2)].trial.unwrap().caller,
            Some(BodyId(1))
        );
        let group = &brains.groups[&BodyId(1)];
        assert_eq!(
            (group.members.clone(), group.moves),
            ((1..=8).map(BodyId).collect(), Some(to))
        );
        // The sociable when the others stay, each busy with a trial of its
        // own: two go, five stay here; the crowd it would lack weighs more
        // than the gain told.
        let (world, mut rules, mut brains, _, camp) = deciding(8);
        rules.needs.company = crate::content::Company::placeholders();
        rules.needs.trials.move_repay_seasons = 100_000;
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 90;
        for (&id, mind) in &mut brains.minds {
            mind.sociable = if id == BodyId(2) { 0 } else { 100 };
        }
        calling_at(&world, &mut brains, BodyId(1), to, 400);
        busy(&mut brains, 4..=8);
        let news = decide_evening(&world, &rules, &mut brains, camp, &present);
        let weighed = weighed_of(&news);
        let third = weighed.iter().find(|w| w.body == BodyId(3)).unwrap();
        assert!(
            !third.joined && third.balance <= MARGIN_PERMILLE,
            "{third:?}"
        );
        assert_eq!(brains.minds[&BodyId(3)].ways.home, camp);
        assert!(brains.minds[&BodyId(3)].trial.is_none());
        // With nobody to join it, the caller weighs its own going as a
        // listener would (amended 30 November 2026; before, it went alone
        // whatever): a loner goes alone, the sociable stays and forgets.
        let alone = |caller_sociable: u8| {
            let (world, mut rules, mut brains, _, camp) = deciding(3);
            rules.needs.company = crate::content::Company::placeholders();
            rules.needs.trials.move_repay_seasons = 100_000;
            for (&id, mind) in &mut brains.minds {
                mind.sociable = if id == BodyId(1) {
                    caller_sociable
                } else {
                    100
                };
            }
            calling_at(&world, &mut brains, BodyId(1), to, 300);
            // The two others stay, each busy with a trial of its own.
            busy(&mut brains, 2..=3);
            let present = [BodyId(1), BodyId(2), BodyId(3)];
            let news = decide_evening(&world, &rules, &mut brains, camp, &present);
            let own = news
                .iter()
                .find_map(|n| match n {
                    News::MoveCalled { own, .. } => *own,
                    _ => None,
                })
                .expect("it weighed its own going");
            (own, brains, camp)
        };
        let (own, brains, _) = alone(0);
        assert!(own.joined, "{own:?}");
        assert_eq!(act_of(&brains, BodyId(1)).0, Act::Moves);
        assert_eq!(brains.minds[&BodyId(1)].ways.home, to);
        assert!(!brains.groups.contains_key(&BodyId(1)));
        let (own, brains, camp) = alone(100);
        assert!(!own.joined && own.worth == 300, "{own:?}");
        assert_eq!(act_of(&brains, BodyId(1)).0, Act::Nothing);
        assert_eq!(brains.minds[&BodyId(1)].ways.home, camp);
        assert!(brains.minds[&BodyId(1)].calling.is_none(), "it forgets");
    }

    /// The call is the evening's first word (D56, amended 24 November
    /// 2026): one bolder than the caller, who would have spoken before it,
    /// hears and weighs it too.
    #[test]
    fn a_move_call_is_the_first_word_and_the_bolder_hear_it() {
        let (world, mut rules, mut brains, _, camp) = deciding(3);
        rules.needs.company = crate::content::Company::placeholders();
        let to = Pos::new(camp.x + 40, camp.y);
        for (&id, mind) in &mut brains.minds {
            mind.sociable = 0;
            mind.will = if id == BodyId(2) { 90 } else { 10 };
        }
        calling_at(&world, &mut brains, BodyId(1), to, 400);
        let present = [BodyId(1), BodyId(2), BodyId(3)];
        let news = decide_evening(&world, &rules, &mut brains, camp, &present);
        assert_eq!(act_of(&brains, BodyId(1)).0, Act::Moves);
        let weighed = weighed_of(&news);
        assert!(
            weighed.iter().any(|w| w.body == BodyId(2)),
            "the bolder one weighed the call: {weighed:?}"
        );
        assert_eq!(weighed.len(), 2, "everyone present but the caller");
    }

    /// `ids` are busy with a trial of their own: they do not weigh a call
    /// (D56), they stay where they are.
    fn busy(brains: &mut Brains, ids: impl IntoIterator<Item = u32>) {
        for id in ids {
            let mind = brains.minds.get_mut(&BodyId(id)).unwrap();
            mind.trial = Some(Trial {
                way: Way::StockKj,
                before: mind.ways,
                started_day: 0,
                before_days: Lately::default(),
                heard: HeardDays::default(),
                caller: None,
                problem: None,
            });
        }
    }

    #[test]
    fn a_couple_weighs_a_call_in_rounds_each_knowing_the_others_answer() {
        // The caller bold, a couple 2 and 3 who need no company but hold to
        // each other, the others busy with trials of their own.
        let (mut world, mut rules, mut brains, _, camp) = deciding(6);
        rules.needs.company = crate::content::Company::placeholders();
        rules.needs.family = crate::content::Family::placeholders();
        rules.needs.trials.move_repay_seasons = 100_000;
        wed(&mut world, BodyId(2), BodyId(3));
        for (&id, mind) in &mut brains.minds {
            mind.sociable = 0;
            mind.will = if id == BodyId(1) { 90 } else { 10 };
        }
        let to = Pos::new(camp.x + 40, camp.y);
        calling_at(&world, &mut brains, BodyId(1), to, 200);
        busy(&mut brains, 4..=6);
        let present: Vec<BodyId> = (1..=6).map(BodyId).collect();
        let news = decide_evening(&world, &rules, &mut brains, camp, &present);
        let weighed = weighed_of(&news);
        let w = |b: u32| *weighed.iter().find(|w| w.body == BodyId(b)).unwrap();
        // Each finds the place worth it, but not worth leaving its spouse:
        // one after the other, each saw the other staying and said no. In
        // rounds each knows the other's answer: they go together.
        let spouse = i64::from(rules.needs.family.spouse_permille);
        for b in [2, 3] {
            let w = w(b);
            assert!(
                w.worth > MARGIN_PERMILLE && w.worth - spouse <= MARGIN_PERMILLE,
                "{w:?}"
            );
            assert!(w.joined, "{w:?}");
            assert_eq!(w.balance, w.worth + spouse, "its spouse goes: it pulls");
            assert_eq!(brains.minds[&BodyId(b)].ways.home, to);
            // Its trial will be judged with what it weighed beside the
            // place (amended 30 November 2026).
            assert_eq!(brains.minds[&BodyId(b)].joined_ties, spouse);
        }
    }

    #[test]
    fn a_spouse_who_goes_pulls_the_other_without_forcing_it() {
        // `count` at the fire, the caller bold, the second a loner who
        // joins, the third of sociability 60, its spouse or not.
        let third = |count: u32, gain: i64, spouses: bool| {
            let (mut world, mut rules, mut brains, _, camp) = deciding(count);
            rules.needs.company = crate::content::Company::placeholders();
            // The move's cost and the family aside here: their own tests
            // weigh them.
            rules.needs.trials.move_repay_seasons = 100_000;
            rules.needs.family = crate::content::Family::default();
            for mind in brains.minds.values_mut() {
                mind.sociable = 60;
            }
            brains.minds.get_mut(&BodyId(1)).unwrap().will = 90;
            brains.minds.get_mut(&BodyId(2)).unwrap().sociable = 0;
            if spouses {
                for (a, b) in [(2, 3), (3, 2)] {
                    let body = world
                        .bodies
                        .iter_mut()
                        .find(|x| x.id() == BodyId(a))
                        .unwrap();
                    body.spouse = Some(BodyId(b));
                }
            }
            calling_at(
                &world,
                &mut brains,
                BodyId(1),
                Pos::new(camp.x + 40, camp.y),
                gain,
            );
            // The others stay, each busy with a trial of its own.
            busy(&mut brains, 4..=count);
            let present: Vec<BodyId> = (1..=count).map(BodyId).collect();
            let news = decide_evening(&world, &rules, &mut brains, camp, &present);
            let weighed = weighed_of(&news);
            assert!(weighed[0].joined, "the loner goes");
            assert_eq!(rules.needs.company.spouse_counts, 3);
            weighed[1]
        };
        // Balanced: three would stay here, two go there. A mate stays; a
        // spouse, its spouse gone, would lack it as three companions and
        // joins.
        let (mate, spouse) = (third(6, 100, false), third(6, 100, true));
        assert!(!mate.joined, "{mate:?}");
        assert!(spouse.joined, "{spouse:?}");
        // Strongly against it, seven staying here and little told: the
        // spouse feels the pull and still stays.
        let (mate, spouse) = (third(10, 30, false), third(10, 30, true));
        assert!(spouse.balance > mate.balance);
        assert!(!spouse.joined, "{spouse:?}");
    }

    #[test]
    fn the_family_weighs_apart_from_company_and_more_with_children() {
        // Six at the fire, the caller bold, nobody sociable: company
        // weighs nothing. The second is the caller's spouse or not, with
        // `children` young ones whose mother is the caller.
        let second = |family: bool, spouse: bool, children: u32| {
            let (mut world, mut rules, mut brains, _, camp) = deciding(6 + children);
            rules.needs.company = crate::content::Company::placeholders();
            rules.needs.family = if family {
                crate::content::Family::placeholders()
            } else {
                crate::content::Family::default()
            };
            rules.needs.trials.move_repay_seasons = 100_000;
            for mind in brains.minds.values_mut() {
                mind.sociable = 0;
            }
            brains.minds.get_mut(&BodyId(1)).unwrap().will = 90;
            if spouse {
                for (a, b) in [(1, 2), (2, 1)] {
                    let body = world
                        .bodies
                        .iter_mut()
                        .find(|x| x.id() == BodyId(a))
                        .unwrap();
                    body.spouse = Some(BodyId(b));
                }
            }
            for k in 0..children {
                let child = BodyId(7 + k);
                world.set_birth(child, 5 * 50, crate::Sex::Female);
                let body = world.bodies.iter_mut().find(|b| b.id() == child).unwrap();
                body.mother = Some(BodyId(1));
                body.father = Some(BodyId(2));
            }
            calling_at(
                &world,
                &mut brains,
                BodyId(1),
                Pos::new(camp.x + 40, camp.y),
                100,
            );
            let present: Vec<BodyId> = (1..=6 + children).map(BodyId).collect();
            let news = decide_evening(&world, &rules, &mut brains, camp, &present);
            *weighed_of(&news)
                .iter()
                .find(|w| w.body == BodyId(2))
                .unwrap()
        };
        // A loner: its spouse who goes pulls it by the family alone.
        let (alone, wed) = (second(false, true, 0), second(true, true, 0));
        assert_eq!(wed.balance - alone.balance, 250);
        // A stranger to the caller feels no family.
        assert_eq!(
            second(true, false, 0).balance,
            second(false, false, 0).balance
        );
        // Its two young children go with their mother: more weight still.
        let with_children = second(true, true, 2);
        assert_eq!(
            with_children.balance - second(false, true, 2).balance,
            250 + 2 * 100
        );
    }

    #[test]
    fn one_with_its_own_call_weighs_going_alone_with_its_family() {
        // Eight at the fire, nobody sociable: company weighs nothing. 1,
        // the boldest, calls east for too little for anyone; 2 holds its
        // own call west, worth 200 to it, and is the father of two young
        // children whose mother 3 stays, busy with a trial of her own.
        let second = |family: bool| {
            let (mut world, mut rules, mut brains, _, camp) = deciding(8);
            rules.needs.company = crate::content::Company::placeholders();
            rules.needs.family = if family {
                crate::content::Family::placeholders()
            } else {
                crate::content::Family::default()
            };
            rules.needs.trials.move_repay_seasons = 100_000;
            for (&id, mind) in &mut brains.minds {
                mind.sociable = 0;
                mind.will = match id.0 {
                    1 => 90,
                    2 => 50,
                    _ => 10,
                };
            }
            busy(&mut brains, 3..=6);
            for k in 0..2 {
                let child = BodyId(7 + k);
                world.set_birth(child, 5 * 50, crate::Sex::Female);
                world.set_parents(child, Some(BodyId(3)), Some(BodyId(2)));
            }
            let west = Pos::new(camp.x - 40, camp.y);
            calling_at(
                &world,
                &mut brains,
                BodyId(1),
                Pos::new(camp.x + 40, camp.y),
                5,
            );
            calling_at(&world, &mut brains, BodyId(2), west, 200);
            let present: Vec<BodyId> = (1..=8).map(BodyId).collect();
            decide_evening(&world, &rules, &mut brains, camp, &present);
            let mind = &brains.minds[&BodyId(2)];
            (
                mind.ways.home,
                mind.calling.is_some(),
                mind.trial.is_some(),
                camp,
                west,
            )
        };
        // No family weighing: it goes alone to its own place, as before.
        let (home, calling, trial, _, west) = second(false);
        assert_eq!((home, calling, trial), (west, false, true));
        // Its two children stay with their mother: 2 × 100 hold it here
        // against its 200 (amended 30 November 2026: before, it went
        // whatever). It stays and forgets its call.
        let (home, calling, trial, camp, _) = second(true);
        assert_eq!((home, calling, trial), (camp, false, false));
    }

    #[test]
    fn one_who_joined_a_move_is_judged_alone_and_can_come_back() {
        let (world, rules, mut brains, _, camp) = deciding(2);
        assert!(today(&world) > 5);
        let to = Pos::new(camp.x + 40, camp.y);
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 90;
        for mind in brains.minds.values_mut() {
            mind.sociable = 0;
        }
        calling_at(&world, &mut brains, BodyId(1), to, 400);
        decide_evening(&world, &rules, &mut brains, camp, &[BodyId(1), BodyId(2)]);
        assert_eq!(brains.minds[&BodyId(2)].ways.home, to);
        // The one who joined lived worse there by its own days: its trial,
        // begun long enough ago, is given up at nightfall; the caller's,
        // begun today, goes on.
        let joined = brains.minds.get_mut(&BodyId(2)).unwrap();
        let trial = joined.trial.as_mut().unwrap();
        trial.started_day = 0;
        trial.before_days = Lately {
            kj_per_day: 5000,
            ..Lately::default()
        };
        joined.days = vec![Day::default()];
        let news = nightfall(&world, &rules, &mut brains);
        assert!(
            news.iter().any(|n| matches!(
                n,
                News::Tried {
                    body: BodyId(2),
                    way: Way::Home,
                    kept: false,
                    ..
                }
            )),
            "{news:?}"
        );
        assert_eq!(brains.minds[&BodyId(2)].ways.home, camp, "it comes back");
        assert_eq!(brains.minds[&BodyId(1)].ways.home, to);
        assert!(brains.minds[&BodyId(1)].trial.is_some());
    }

    #[test]
    fn a_walk_takes_game_minutes_at_the_pace_felt() {
        // The calendar v1: a 16,200-second day, a game minute of 11.25 s.
        let world = World::empty(
            Calendar::new(10, 16_200).unwrap(),
            Map::filled(8, 8, Terrain::Grass),
        );
        assert_eq!(tile_umin(&world, 143), REFERENCE_TILE_UMIN);
        let mut mind = Mind::new(Pos::new(4, 4));
        // The reference ground's 1.43 m/s: 16 tiles a game minute, half an
        // hour some 483 tiles.
        assert_eq!(mind.walk_milliminutes(16), 994);
        assert_eq!(mind.walk_milliminutes(483) / 1000, 30);
        // Felt in the forest (0.95 m/s): half an hour is some 321 tiles.
        mind.tile_umin = tile_umin(&world, 95);
        assert_eq!(mind.walk_milliminutes(321) / 1000, 30);
        // The old 2-hour day: a game minute of 5 s, half an hour 215 tiles.
        let old = World::empty(
            Calendar::new(10, 7_200).unwrap(),
            Map::filled(8, 8, Terrain::Grass),
        );
        mind.tile_umin = tile_umin(&old, 143);
        assert_eq!(mind.walk_milliminutes(215) / 1000, 30);
        // Adopted, a mind walks the reference ground at its body's pace.
        let mut world = World::empty(
            Calendar::new(10, 16_200).unwrap(),
            Map::filled(8, 8, Terrain::Grass).with_camp(4, 4),
        );
        let id = world.spawn_body(Pos::new(4, 4));
        let rules = rules();
        let brains = piloted_with(&world, &rules);
        assert_eq!(brains.minds[&id].tile_umin, REFERENCE_TILE_UMIN);
    }

    #[test]
    #[allow(clippy::too_many_lines, reason = "one goal followed day after day")]
    fn a_goal_is_held_across_days_lies_down_at_night_and_ends_when_the_body_says_stop() {
        let rules = rules();
        // A short day: a day's walk is some sixty tiles.
        let map = Map::filled(400, 64, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(1, 72).unwrap(), map);
        let id = world.spawn_body(Pos::new(5, 5));
        let mut brains = piloted_with(&world, &rules);
        let body = world.body(id).unwrap();
        let day = i32::try_from(day_walk_tiles(&world, &rules, body)).unwrap();
        assert!((40..80).contains(&day), "{day}");
        let (near, to) = (Pos::new(5 + day / 2, 5), Pos::new(5 + 3 * day, 5));
        let mind = brains.minds.get_mut(&id).unwrap();
        let camp = mind.ways.home;
        assert!(
            set_goal(&world, &rules, id, mind, near).is_none(),
            "within a day"
        );
        let before = mind.ways;
        mind.ways.home = to;
        mind.trial = Some(Trial {
            way: Way::Home,
            before,
            started_day: 0,
            before_days: Lately::default(),
            heard: HeardDays::default(),
            caller: None,
            problem: None,
        });
        assert!(matches!(
            set_goal(&world, &rules, id, mind, to),
            Some(News::GoalSet { tiles, .. }) if i64::from(tiles) == i64::from(3 * day)
        ));
        // By day it walks there, its day's choice aside.
        let walk = decide_alone(&world, &rules, id, mind).expect("it walks");
        assert_eq!(
            walk.intention,
            Intention::MoveTo {
                body: id,
                target: to
            }
        );
        // At night it lies down where it stands, the goal kept.
        let mut events = Vec::new();
        world.advance(50, &rules, &mut events);
        assert!(world.is_night(&rules));
        for body in &mut world.bodies {
            (body.condition.thirst, body.condition.hunger) = (Gauge::at(0), Gauge::at(0));
        }
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.doing = Doing::Nothing;
        let night = decide_alone(&world, &rules, id, mind).expect("it lies down");
        assert_eq!(night.intention, Intention::Sleep { body: id });
        assert!(mind.goal.is_some());
        // The next day, thirsty with water known within a day: it drinks
        // first, the goal kept.
        world.advance(30, &rules, &mut events);
        assert!(!world.is_night(&rules));
        let water = Pos::new(5 + day / 2, 6);
        mind.water.insert(
            water.chunk(),
            DrinkingPlace {
                stand: water,
                water,
            },
        );
        for body in &mut world.bodies {
            (body.condition.thirst, body.condition.hunger) = (Gauge::at(THIRSTY), Gauge::at(0));
            body.condition.asleep = false;
        }
        mind.past = pasts(&world, &rules, id, false);
        let drink = decide_alone(&world, &rules, id, mind).expect("it drinks");
        assert_eq!(drink.why, Why::Thirst);
        assert!(mind.goal.is_some());
        // Hungry with nothing on it: the body says stop. The move is
        // given up as a trial is: its home goes back.
        for body in &mut world.bodies {
            (body.condition.thirst, body.condition.hunger) = (Gauge::at(0), Gauge::at(HUNGRY));
        }
        let mut news = Vec::new();
        let (mut bearers, mut shores) = (Placed::new(), Lru::new(BEARER_CHUNKS));
        let mut food = food_now(&world, &rules);
        let mut memory = Store::new();
        let mut land = Land {
            groups: &mut BTreeMap::new(),
            bearers: &mut bearers,
            shores: &mut shores,
            food: &mut food,
            memory: &mut memory,
            news: &mut news,
            reserves: &mut pooling::Reserves::default(),
        };
        decide(&world, &rules, &mut land, id, mind, 7);
        assert!(mind.goal.is_none());
        assert_eq!((mind.ways.home, mind.trial), (camp, None));
        assert!(news.iter().any(|n| matches!(
            n,
            News::GoalEnded {
                end: GoalEnd::Hunger,
                ..
            }
        )));
        assert!(news.iter().any(|n| matches!(
            n,
            News::Tried {
                way: Way::Home,
                kept: false,
                ..
            }
        )));
        // Half the load it set off with gone: stop as well.
        mind.ways.home = to;
        mind.goal = Some(HeldGoal {
            to: GoalTo::Home(to),
            day: 0,
            load_kj: 1000,
        });
        let body = world.body(id).unwrap();
        assert_eq!(
            goal_ends(&world, &rules, (id, body, body.pos()), mind, (false, false)),
            Some(GoalEnd::Load)
        );
    }

    #[test]
    fn a_far_home_given_up_is_walked_to_as_a_journey() {
        // The diagnosis of 30 November 2026: a home given up went back at
        // once with no journey, and a body far away asked the same walk
        // morning after morning.
        let rules = trips_rules(0);
        let map = Map::filled(400, 64, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(1, 72).unwrap(), map);
        let id = world.spawn_body(Pos::new(5, 5));
        let mut brains = piloted_with(&world, &rules);
        let body = world.body(id).unwrap();
        let day = i32::try_from(day_walk_tiles(&world, &rules, body)).unwrap();
        let old = Pos::new(5 + 3 * day, 5);
        let mind = brains.minds.get_mut(&id).unwrap();
        let mut before = mind.ways;
        before.home = old;
        let trial = Trial {
            way: Way::Home,
            before,
            started_day: 0,
            before_days: Lately::default(),
            heard: HeardDays::default(),
            caller: None,
            problem: None,
        };
        mind.trial = Some(trial);
        // Never slept at the new home: given up; the old home is three
        // days off, the way back a journey with a goal.
        let mut news = Vec::new();
        judge_due(
            (&world, &rules),
            (id, 9, 0, world.calendar().days_per_cycle()),
            (body, mind, &mut Store::new()),
            (&trial, &mut news),
        );
        assert_eq!(mind.ways.home, old);
        assert!(
            matches!(news[..], [News::Tried { kept: false, .. }, News::GoalSet { tiles, .. }] if i64::from(tiles) == i64::from(3 * day)),
            "{news:?}"
        );
        // By day it walks there.
        let walk = decide_alone(&world, &rules, id, mind).expect("it walks");
        assert_eq!(
            walk.intention,
            Intention::MoveTo {
                body: id,
                target: old
            }
        );
        assert_eq!(mind.doing, Doing::Home);
    }

    /// Makes `a` and `b` spouses.
    fn wed(world: &mut World, a: BodyId, b: BodyId) {
        for (x, y) in [(a, b), (b, a)] {
            world
                .bodies
                .iter_mut()
                .find(|body| body.id() == x)
                .unwrap()
                .spouse = Some(y);
        }
    }

    #[test]
    fn a_spouse_under_a_trial_hears_the_call_and_joining_ends_its_trial_unjudged() {
        let (mut world, mut rules, mut brains, _, camp) = deciding(4);
        rules.needs.company = crate::content::Company::placeholders();
        let to = Pos::new(camp.x + 40, camp.y);
        wed(&mut world, BodyId(2), BodyId(3));
        for (&id, mind) in &mut brains.minds {
            mind.sociable = 0;
            mind.will = if id == BodyId(1) { 90 } else { 10 };
            if id == BodyId(2) || id == BodyId(4) {
                // Under a trial of its worth distance.
                let before = mind.ways;
                mind.ways.worth_half_minutes *= 2;
                mind.trial = Some(Trial {
                    way: Way::WorthHalfMinutes,
                    before,
                    started_day: 0,
                    before_days: Lately::default(),
                    heard: HeardDays::default(),
                    caller: None,
                    problem: None,
                });
            }
        }
        calling_at(&world, &mut brains, BodyId(1), to, 400);
        let present: Vec<BodyId> = (1..=4).map(BodyId).collect();
        let news = decide_evening(&world, &rules, &mut brains, camp, &present);
        let weighed = weighed_of(&news);
        // The spouse under a trial weighed it and joined; one under a trial
        // with no spouse did not hear it.
        assert!(
            weighed.iter().any(|w| w.body == BodyId(2) && w.joined),
            "{weighed:?}"
        );
        assert!(weighed.iter().all(|w| w.body != BodyId(4)));
        let unheard = news.iter().find_map(|n| match n {
            News::MoveCalled { unheard, .. } => Some(unheard.clone()),
            _ => None,
        });
        assert_eq!(unheard, Some(vec![(BodyId(4), Unheard::Trial)]));
        // Its trial ended unjudged: the way back, the will as it was, its
        // home trial toward the call begun.
        let mind = &brains.minds[&BodyId(2)];
        assert_eq!(mind.ways.worth_half_minutes, WORTH_HALF_MINUTES);
        assert_eq!(mind.will, 10);
        let trial = mind.trial.unwrap();
        assert_eq!(
            (trial.way, trial.caller, mind.ways.home),
            (Way::Home, Some(BodyId(1)), to)
        );
        assert!(!news.iter().any(|n| matches!(n, News::Tried { .. })));
    }

    #[test]
    fn an_absent_spouse_postpones_the_decision_then_both_weigh_it_together() {
        let (mut world, mut rules, mut brains, _, camp) = deciding(4);
        rules.needs.company = crate::content::Company::placeholders();
        let to = Pos::new(camp.x + 40, camp.y);
        wed(&mut world, BodyId(2), BodyId(4));
        for (&id, mind) in &mut brains.minds {
            mind.sociable = 0;
            mind.will = if id == BodyId(1) { 90 } else { 10 };
        }
        calling_at(&world, &mut brains, BodyId(1), to, 400);
        // The first evening, its spouse away: it does not weigh the call,
        // it keeps it.
        let news = decide_evening(
            &world,
            &rules,
            &mut brains,
            camp,
            &[BodyId(1), BodyId(2), BodyId(3)],
        );
        let weighed = weighed_of(&news);
        assert!(weighed.iter().all(|w| w.body != BodyId(2)));
        assert!(news.iter().any(|n| matches!(
            n,
            News::MoveCalled { unheard, .. } if unheard == &vec![(BodyId(2), Unheard::SpouseAway)]
        )));
        let kept = brains.minds[&BodyId(2)].kept_call.expect("kept");
        assert_eq!((kept.to, kept.caller, kept.gain), (to, BodyId(1), 400));
        assert_eq!(
            kept.there, 200,
            "the caller and the loner who said it comes (in rounds, D56 amended 25 November 2026)"
        );
        assert_eq!(brains.minds[&BodyId(2)].ways.home, camp);
        // The next evening, its spouse there: it tells the call, each
        // weighs it; the spouse trusts the one who tells it.
        let news = decide_evening(
            &world,
            &rules,
            &mut brains,
            camp,
            &[BodyId(2), BodyId(3), BodyId(4)],
        );
        let (caller, from, weighed) = news
            .iter()
            .find_map(|n| match n {
                News::MoveCalled {
                    caller,
                    from: Some(from),
                    weighed,
                    ..
                } => Some((*caller, *from, weighed.clone())),
                _ => None,
            })
            .expect("the call told again");
        assert_eq!((caller, from), (BodyId(2), BodyId(1)));
        assert_eq!(
            weighed
                .iter()
                .map(|w| (w.body, w.joined))
                .collect::<Vec<_>>(),
            [(BodyId(2), true), (BodyId(4), true)]
        );
        assert_eq!(
            act_of(&brains, BodyId(2)),
            (Act::Moves, None, Some(BodyId(2)))
        );
        assert_eq!(
            act_of(&brains, BodyId(4)),
            (Act::Joined, None, Some(BodyId(2)))
        );
        for (id, by) in [(BodyId(2), BodyId(1)), (BodyId(4), BodyId(2))] {
            let mind = &brains.minds[&id];
            assert_eq!(mind.ways.home, to);
            assert_eq!(mind.trial.unwrap().caller, Some(by));
        }
        assert!(brains.minds[&BodyId(2)].kept_call.is_none());
        assert_eq!(brains.groups[&BodyId(2)].moves, Some(to));
        assert_ne!(act_of(&brains, BodyId(3)).0, Act::Joined);
    }

    #[test]
    fn a_caller_with_its_spouse_away_waits_then_calls_with_the_spouse_present() {
        let (mut world, mut rules, mut brains, _, camp) = deciding(4);
        rules.needs.company = crate::content::Company::placeholders();
        let to = Pos::new(camp.x + 40, camp.y);
        wed(&mut world, BodyId(1), BodyId(4));
        for (&id, mind) in &mut brains.minds {
            mind.sociable = 0;
            mind.will = if id == BodyId(1) { 90 } else { 10 };
        }
        calling_at(&world, &mut brains, BodyId(1), to, 400);
        // Its spouse away: no call tonight, it keeps it and its home.
        let news = decide_evening(
            &world,
            &rules,
            &mut brains,
            camp,
            &[BodyId(1), BodyId(2), BodyId(3)],
        );
        assert!(!news.iter().any(|n| matches!(n, News::MoveCalled { .. })));
        let mind = &brains.minds[&BodyId(1)];
        assert_eq!(mind.calling.map(|c| (c.to, c.gain)), Some((to, 400)));
        assert_eq!(mind.ways.home, camp);
        assert_ne!(act_of(&brains, BodyId(1)).0, Act::Moves);
        // At no fire, with a spouse alive, it does not go alone either.
        assert!(spouse_away(&world, world.body(BodyId(1)).unwrap(), &[]).is_some());
        // Its spouse there: the same call, the spouse weighing it like any
        // listener.
        let news = decide_evening(
            &world,
            &rules,
            &mut brains,
            camp,
            &[BodyId(1), BodyId(2), BodyId(3), BodyId(4)],
        );
        let (caller, to_called, gain) = news
            .iter()
            .find_map(|n| match n {
                News::MoveCalled {
                    caller,
                    to,
                    gain,
                    from: None,
                    ..
                } => Some((*caller, *to, *gain)),
                _ => None,
            })
            .expect("the call");
        assert_eq!((caller, to_called, gain), (BodyId(1), to, 400));
        assert!(weighed_of(&news).iter().any(|w| w.body == BodyId(4)));
        assert_eq!(
            act_of(&brains, BodyId(1)),
            (Act::Moves, None, Some(BodyId(1)))
        );
    }

    #[test]
    fn after_its_spouse_says_no_the_caller_weighs_its_own_going() {
        // Ten at the fire: the caller 1, its spouse 2 (most sociable: it
        // stays with the seven others), a loner 3 who says it comes. The
        // caller is a loner (the gain outweighs what it would lack) or
        // most sociable (alone there, it would lack its spouse and all).
        let evening = |caller_sociable: u8| {
            let (mut world, mut rules, mut brains, _, camp) = deciding(10);
            rules.needs.company = crate::content::Company::placeholders();
            // The family aside: it would pull the spouse after the caller
            // (its own test weighs it).
            rules.needs.family = crate::content::Family::default();
            let to = Pos::new(camp.x + 40, camp.y);
            wed(&mut world, BodyId(1), BodyId(2));
            for (&id, mind) in &mut brains.minds {
                (mind.will, mind.sociable) = match id.0 {
                    1 => (90, caller_sociable),
                    2 => (10, 100),
                    3 => (50, 0),
                    _ => (10, 60),
                };
            }
            calling_at(&world, &mut brains, BodyId(1), to, 300);
            // The seven others stay, each busy with a trial of its own.
            busy(&mut brains, 4..=10);
            let present: Vec<BodyId> = (1..=10).map(BodyId).collect();
            let news = decide_evening(&world, &rules, &mut brains, camp, &present);
            let own = news
                .iter()
                .find_map(|n| match n {
                    News::MoveCalled { own, .. } => Some(*own),
                    _ => None,
                })
                .expect("the call")
                .expect("it weighed its own going");
            let weighed = weighed_of(&news);
            let said = |b: u32| weighed.iter().find(|w| w.body == BodyId(b)).unwrap().joined;
            assert!(!said(2), "the spouse says no");
            assert!(said(3), "the loner says it comes");
            (own, brains, to, camp)
        };
        // Cares strongly: it goes alone, as ever, the loner behind it.
        let (own, brains, to, _) = evening(0);
        assert!(own.joined && own.trust == 100, "{own:?}");
        assert_eq!(
            act_of(&brains, BodyId(1)),
            (Act::Moves, None, Some(BodyId(1)))
        );
        assert_eq!(
            act_of(&brains, BodyId(3)),
            (Act::Joined, None, Some(BodyId(1)))
        );
        for b in [1, 3] {
            assert_eq!(brains.minds[&BodyId(b)].ways.home, to);
        }
        assert_eq!(
            brains.minds[&BodyId(2)].ways.home,
            brains.minds[&BodyId(2)].home_at_dusk
        );
        // Cares weakly: it stays with its spouse and forgets its call; the
        // one who said it comes stays too; no trial is opened.
        let (own, brains, _, camp) = evening(100);
        assert!(!own.joined, "{own:?}");
        for b in [1, 3] {
            let mind = &brains.minds[&BodyId(b)];
            assert_eq!(act_of(&brains, BodyId(b)).0, Act::Nothing);
            assert_eq!(mind.ways.home, camp);
            assert!(mind.trial.is_none());
        }
        assert!(brains.minds[&BodyId(1)].calling.is_none(), "it forgets");
        assert!(!brains.groups.contains_key(&BodyId(1)));
    }

    #[test]
    fn a_caller_who_stays_forgets_then_decides_afresh_on_a_new_call() {
        let (mut world, mut rules, mut brains, _, camp) = deciding(10);
        rules.needs.company = crate::content::Company::placeholders();
        wed(&mut world, BodyId(1), BodyId(2));
        for (&id, mind) in &mut brains.minds {
            (mind.will, mind.sociable) = match id.0 {
                1 => (90, 100),
                2 => (10, 100),
                _ => (10, 60),
            };
        }
        let present: Vec<BodyId> = (1..=10).map(BodyId).collect();
        // The others stay, each busy with a trial of its own.
        busy(&mut brains, 3..=10);
        // A small gain: its spouse says no, it stays and forgets.
        let first = Pos::new(camp.x + 40, camp.y);
        calling_at(&world, &mut brains, BodyId(1), first, 120);
        let news = decide_evening(&world, &rules, &mut brains, camp, &present);
        assert!(news.iter().any(|n| matches!(
            n,
            News::MoveCalled { own: Some(w), .. } if !w.joined
        )));
        assert!(brains.minds[&BodyId(1)].calling.is_none());
        assert!(brains.minds[&BodyId(1)].trial.is_none());
        // The next evening it tells nothing of it: no call.
        let news = decide_evening(&world, &rules, &mut brains, camp, &present);
        assert!(!news.iter().any(|n| matches!(n, News::MoveCalled { .. })));
        // A new and far better place: called afresh, its spouse weighs it
        // again, as a couple.
        let second = Pos::new(camp.x, camp.y + 40);
        calling_at(&world, &mut brains, BodyId(1), second, 3000);
        let news = decide_evening(&world, &rules, &mut brains, camp, &present);
        let w = weighed_of(&news);
        let spouse = w
            .iter()
            .find(|w| w.body == BodyId(2))
            .expect("weighed afresh");
        assert!(spouse.joined, "{spouse:?}");
        for b in [1, 2] {
            assert_eq!(brains.minds[&BodyId(b)].ways.home, second);
        }
    }

    #[test]
    fn a_member_waits_for_its_caller_then_walks_behind_it() {
        let (mut world, rules, mut brains, bramble, camp) = deciding(2);
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let p = (here.0 + 3, here.1);
        let food = brains.food.clone();
        for mind in brains.minds.values_mut() {
            mind.places.insert(p, place_with(&food, bramble, 4));
        }
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 50;
        let mut rules = rules;
        rules.needs.decisions.look_percent_by_will = vec![(0, 0)];
        decide_evening(&world, &rules, &mut brains, camp, &[BodyId(1), BodyId(2)]);
        assert_eq!(act_of(&brains, BodyId(2)).0, Act::Joined);
        let decide_now = |world: &World, brains: &mut Brains, id: BodyId| {
            let mut mind = brains.minds.remove(&id).unwrap();
            let mut news = Vec::new();
            let mut land = Land {
                groups: &mut brains.groups,
                bearers: &mut brains.bearers,
                shores: &mut brains.shores,
                food: &mut brains.food,
                memory: &mut brains.memory,
                news: &mut news,
                reserves: &mut pooling::Reserves::default(),
            };
            let decision = decide(world, &rules, &mut land, id, &mut mind, 7);
            brains.minds.insert(id, mind);
            decision
        };
        // The caller has not set off: the member waits by it.
        assert_eq!(decide_now(&world, &mut brains, BodyId(2)), None);
        // The caller sets off; the member walks behind it.
        let lead = decide_now(&world, &mut brains, BodyId(1)).expect("it goes");
        assert!(
            matches!(lead.intention, Intention::MoveTo { .. }),
            "{lead:?}"
        );
        world.queue(lead.intention);
        let mut events = Vec::new();
        world.advance(2, &rules, &mut events);
        assert!(world.body(BodyId(1)).unwrap().is_walking());
        let follow = decide_now(&world, &mut brains, BodyId(2)).expect("it goes");
        assert!(
            matches!(
                follow.intention,
                Intention::Follow {
                    leader: BodyId(1),
                    ..
                }
            ),
            "{follow:?}"
        );
        assert!(brains.groups[&BodyId(1)].followed.contains(&BodyId(2)));
    }

    #[test]
    fn the_look_behind_waits_game_minutes_a_share_of_the_day() {
        let map = || Map::filled(8, 8, Terrain::Grass).with_camp(4, 4);
        // Today's day, 2 real hours at 10 ticks a second: half an hour of
        // the day is 1,500 ticks (2.5 real minutes), not 18,000.
        let today = World::empty(Calendar::new(10, 7_200).unwrap(), map());
        assert_eq!(game_minutes(&today, 30), 1_500);
        // The same share of a longer day.
        let longer = World::empty(Calendar::new(10, 16_200).unwrap(), map());
        assert_eq!(game_minutes(&longer, 30), 3_375);
        assert_eq!(
            game_minutes(&longer, 1_440),
            longer.calendar().ticks_per_day()
        );
    }

    #[test]
    fn the_caller_looks_behind_waits_for_one_left_far_then_goes_on() {
        let (mut world, rules, mut brains, bramble, camp) = deciding(2);
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let p = (here.0 + 3, here.1);
        let food = brains.food.clone();
        for mind in brains.minds.values_mut() {
            mind.places.insert(p, place_with(&food, bramble, 4));
        }
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 50;
        let mut rules = rules;
        rules.needs.decisions.look_percent_by_will = vec![(0, 0)];
        assert_eq!(rules.needs.decisions.behind_tiles, 24);
        decide_evening(&world, &rules, &mut brains, camp, &[BodyId(1), BodyId(2)]);
        let decide_now = |world: &World, brains: &mut Brains, id: BodyId| {
            let mut mind = brains.minds.remove(&id).unwrap();
            let mut news = Vec::new();
            let mut land = Land {
                groups: &mut brains.groups,
                bearers: &mut brains.bearers,
                shores: &mut brains.shores,
                food: &mut brains.food,
                memory: &mut brains.memory,
                news: &mut news,
                reserves: &mut pooling::Reserves::default(),
            };
            let decision = decide(world, &rules, &mut land, id, &mut mind, 7);
            brains.minds.insert(id, mind);
            decision
        };
        let mut events = Vec::new();
        let lead = decide_now(&world, &mut brains, BodyId(1)).expect("it goes");
        world.queue(lead.intention);
        world.advance(2, &rules, &mut events);
        assert!(world.body(BodyId(1)).unwrap().is_walking());
        // None left behind: it walks on and looks again later.
        assert_eq!(decide_now(&world, &mut brains, BodyId(1)), None);
        // Its member is taken far behind, and it sees it walking after it:
        // it stops where it stands.
        let at = world.body(BodyId(1)).unwrap().pos();
        world.queue(Intention::Teleport {
            body: BodyId(2),
            target: Pos::new(at.x + 40, at.y),
        });
        world.advance(1, &rules, &mut events);
        // It walks toward its caller, in its sight.
        world.queue(Intention::MoveTo {
            body: BodyId(2),
            target: at,
        });
        world.advance(1, &rules, &mut events);
        let far = world.body(BodyId(2)).unwrap().pos();
        assert!(
            (far.x - at.x).abs() > 30 && world.body(BodyId(2)).unwrap().is_walking(),
            "{far:?} {at:?} {events:?}"
        );
        let stop = decide_now(&world, &mut brains, BodyId(1)).expect("it stops");
        let at = world.body(BodyId(1)).unwrap().pos();
        assert!(
            matches!(stop.intention, Intention::MoveTo { target, .. } if target == at),
            "{stop:?}"
        );
        assert!(brains.groups[&BodyId(1)].held);
        world.queue(stop.intention);
        world.advance(2, &rules, &mut events);
        assert!(!world.body(BodyId(1)).unwrap().is_walking());
        // Still far: it waits, and its wait is counted.
        assert_eq!(decide_now(&world, &mut brains, BodyId(1)), None);
        assert!(brains.groups[&BodyId(1)].waited > 0);
        // Its member comes within reach: it goes on to the place.
        world.queue(Intention::Teleport {
            body: BodyId(2),
            target: Pos::new(at.x - 3, at.y),
        });
        world.advance(1, &rules, &mut events);
        let go = decide_now(&world, &mut brains, BodyId(1)).expect("it goes on");
        assert!(
            matches!(go.intention, Intention::MoveTo { target, .. } if target != at),
            "{go:?}"
        );
        assert!(!brains.groups[&BodyId(1)].held);
    }

    /// The brains piloting every body of `world` under `rules`.
    fn piloted_with(world: &World, rules: &Content) -> Brains {
        let mut brains = Brains::new(7);
        for body in world.bodies() {
            brains.adopt(world, rules, body.id());
        }
        brains
    }

    /// A field with `count` bodies at the camp (5, 5), the world a day
    /// old, piloted.
    fn camp_of(count: i32, rules: &Content) -> (World, Brains) {
        let mut world = field(64, 60, Pos::new(5, 5));
        for k in 1..count {
            world.spawn_body(Pos::new(5 + k % 3, 5 + k / 3));
        }
        let mut events = Vec::new();
        world.advance(world.calendar().ticks_per_day(), rules, &mut events);
        let brains = piloted_with(&world, rules);
        (world, brains)
    }

    /// The night: every body of `present` lies down at the camp, the day
    /// turns (everybody kept fed and watered: the fire is what is
    /// tested), and the fire is read at dawn. The news of the night.
    fn night(
        world: &mut World,
        rules: &Content,
        brains: &mut Brains,
        present: &[BodyId],
    ) -> Vec<News> {
        for &id in present {
            brains.join_fire(world, rules, id);
        }
        // The day turns in eighths, every gauge put back between them:
        // a bare field in the repository's content freezes and parches
        // a body in a night, and the fire is what is tested here.
        let mut events = Vec::new();
        for _ in 0..8 {
            world.advance(world.calendar().ticks_per_day() / 8, rules, &mut events);
            for body in &mut world.bodies {
                body.condition.thirst = Gauge::at(0);
                body.condition.hunger = Gauge::at(0);
                body.condition.cold = Gauge::at(0);
                body.condition.fatigue = Gauge::at(0);
                body.condition.deficit_j = 0;
            }
        }
        brains.vigil(world, rules);
        brains.news()
    }

    /// A place `key` seen by `id` holding `holding` of `kind`, remembered
    /// (its look's day: today).
    fn saw_place(
        world: &World,
        rules: &Content,
        brains: &mut Brains,
        id: BodyId,
        key: PlaceKey,
        kind: u16,
        holding: u16,
    ) {
        let food = brains.food.clone();
        let best = food.best_kj[usize::from(kind)];
        let seen = BTreeMap::from([(
            key,
            vec![Seen {
                kind,
                plants: holding.max(1),
                holding,
                best_kj: if holding > 0 { best } else { 0 },
            }],
        )]);
        let day = u32::try_from(today(world)).unwrap();
        let mind = brains.minds.get_mut(&id).unwrap();
        remember_places(
            &food,
            rules,
            (id, day, world.tick().0),
            mind,
            seen,
            &mut brains.memory,
            &mut brains.news,
        );
    }

    /// A kept trial of `teller` written in the well and heard by `id`:
    /// "`teller` tried `way` and kept it".
    fn heard_kept(
        brains: &mut Brains,
        (id, teller, day): (BodyId, BodyId, u32),
        way: Way,
        after: Ways,
        will: u8,
    ) -> RecordId {
        let (record, _) = brains.memory.intern(Record::Trial {
            body: teller,
            day,
            way,
            after,
            up: true,
            kept: true,
            will,
            before: Lately::default(),
            during: Lately {
                kj_per_day: 3000,
                ..Lately::default()
            },
            problem: None,
        });
        brains.minds.get_mut(&id).unwrap().heard_ways.push(Access {
            record,
            by: teller,
            day,
        });
        record
    }

    #[test]
    fn at_the_fire_a_place_is_told_as_a_record_written_once_and_the_listener_gets_the_record_not_the_world()
     {
        let rules = fire_rules();
        let (mut world, mut brains) = camp_of(3, &rules);
        let (teller, other, listener) = (BodyId(1), BodyId(2), BodyId(3));
        let kind = brains.food.numbers["bramble"];
        let key = (2, 2);
        // Two looks at the same thing the same day: one record.
        saw_place(&world, &rules, &mut brains, teller, key, kind, 5);
        saw_place(&world, &rules, &mut brains, other, key, kind, 7);
        let news = night(&mut world, &rules, &mut brains, &[teller, other, listener]);
        let told: Vec<(BodyId, RecordId)> = news
            .iter()
            .filter_map(|n| match n {
                News::Told { body, record, .. } => Some((*body, *record)),
                _ => None,
            })
            .collect();
        assert_eq!(told.len(), 2, "{news:?}");
        assert_eq!(
            told[0].1, told[1].1,
            "the same place, the same state, the same day: one number"
        );
        let record = told[0].1;
        assert_eq!(brains.memory.len(), 2, "the place, and the night");
        assert_eq!(
            brains.memory.get(record).and_then(Record::witness),
            Some(teller),
            "signed by the first who told it"
        );
        // The listener holds an access to the teller's record, by the
        // teller, and its place says what the record says (full), not
        // what the world holds (nothing).
        let mind = brains.mind(listener).unwrap();
        let believes: Vec<(PlaceKey, Access)> = mind.believes().collect();
        assert_eq!(believes.len(), 1, "{believes:?}");
        assert_eq!(believes[0].0, key);
        assert_eq!(believes[0].1.record, record);
        let from = believes[0].1.by;
        assert!(
            from == teller || from == other,
            "from the teller it credits most: {from:?}"
        );
        let place = &mind.places[&key];
        assert_eq!(place.kinds[0].holding, 4, "full: four and more");
        assert!(
            place.kinds[0].best_kj < brains.food.best_kj[usize::from(kind)],
            "worth less by its credit"
        );
        assert!(place.kinds[0].best_kj > 0);
        // The credit was judged once: asked again, the same.
        let heard: Vec<u8> = news
            .iter()
            .filter_map(|n| match n {
                News::Heard { body, credit, .. } if *body == listener => Some(*credit),
                _ => None,
            })
            .collect();
        assert_eq!(heard.len(), 1);
        // A stranger's standing is 0: its will is never read.
        let again = memory::credit_lasting(
            brains.seed,
            (listener, brains.mind(listener).unwrap().will()),
            (from, 0),
            (1, 1, 2),
            record_days(
                (&world, &rules, &brains.food),
                brains.memory.get(record),
                &brains.mind(listener).unwrap().seasons,
                &mut KindDays::new(),
            ),
        );
        assert_eq!(heard[0], again);
        // The tellers hold their own record, the listener its access, and
        // the night its two tellings.
        assert_eq!(brains.memory.refs(record), 5);
        assert_eq!(brains.hearths()[&Pos::new(8, 8)].len(), 1);
    }

    #[test]
    fn a_place_heard_is_believed_less_as_it_ages_as_fast_as_what_it_bears_goes() {
        let rules = fire_rules();
        let (mut world, mut brains) = camp_of(2, &rules);
        let (teller, listener) = (BodyId(1), BodyId(2));
        let leaves = brains.food.numbers["dandelion"];
        let roots = brains.food.numbers["cattail"];
        brains.food.refresh(&world, &rules);
        let crop = |kind| brains.food.now(kind).map(|b| b.crop);
        let quick = told_days(&world, &rules, crop(leaves));
        let slow = told_days(&world, &rules, crop(roots));
        assert!(
            quick < slow,
            "leaves picked in minutes are old news before roots: {quick} {slow} days"
        );
        saw_place(&world, &rules, &mut brains, teller, (2, 2), leaves, 5);
        saw_place(&world, &rules, &mut brains, teller, (3, 3), roots, 5);
        night(&mut world, &rules, &mut brains, &[teller, listener]);
        let believed = |brains: &Brains, key: PlaceKey, kind: u16| {
            brains.mind(listener).unwrap().places[&key].kinds[0].best_kj * 100
                / brains.food.best_kj[usize::from(kind)]
        };
        let (leaves_1, roots_1) = (
            believed(&brains, (2, 2), leaves),
            believed(&brains, (3, 3), roots),
        );
        assert!(
            leaves_1 < roots_1,
            "told the same evening, at dawn the leaves are believed less: {leaves_1} {roots_1}"
        );
        // A day more, nobody at the fire: what it holds ages.
        night(&mut world, &rules, &mut brains, &[]);
        let roots_2 = believed(&brains, (3, 3), roots);
        assert!(
            roots_2 < roots_1,
            "a day older, believed less: {roots_2} {roots_1}"
        );
        assert_eq!(
            believed(&brains, (2, 2), leaves),
            leaves_1,
            "the leaves lost all their age's credit already"
        );
    }

    #[test]
    fn a_denial_takes_no_slot_outlives_the_place_forgotten_and_reaches_only_who_held_the_record() {
        let mut rules = fire_rules();
        rules.needs.fire.told_per_night = 1;
        rules.needs.fire.denied_per_night = 1;
        rules.needs.thought.places_remembered = 3;
        let (mut world, mut brains) = camp_of(4, &rules);
        let (teller, finder, holder, stranger) = (BodyId(1), BodyId(2), BodyId(3), BodyId(4));
        let kind = brains.food.numbers["bramble"];
        let (rumour, other, good) = ((4, 4), (5, 5), (0, 0));
        // Night 1: the teller tells the rumour (its one slot); the
        // stranger is away. Night 1 b: the other place, the same way.
        saw_place(&world, &rules, &mut brains, teller, rumour, kind, 5);
        night(&mut world, &rules, &mut brains, &[teller, finder, holder]);
        saw_place(&world, &rules, &mut brains, teller, other, kind, 5);
        night(&mut world, &rules, &mut brains, &[teller, finder, holder]);
        let held = |brains: &Brains, id: BodyId, key: PlaceKey| {
            brains
                .mind(id)
                .unwrap()
                .believes()
                .find(|(k, _)| *k == key)
                .map(|(_, a)| a.record)
        };
        let r_rumour = held(&brains, holder, rumour).expect("heard");
        let r_other = held(&brains, holder, other).expect("heard");
        // The finder finds both bare, then sees good places: the bare
        // ones are forgotten first, their denials kept apart.
        saw_place(&world, &rules, &mut brains, finder, rumour, kind, 0);
        saw_place(&world, &rules, &mut brains, finder, other, kind, 0);
        for key in [good, (1, 0), (0, 1)] {
            saw_place(&world, &rules, &mut brains, finder, key, kind, 6);
        }
        assert!(
            !brains.mind(finder).unwrap().places.contains_key(&rumour),
            "forgotten: three places remembered, the farthest last"
        );
        brains.news();
        let news = night(&mut world, &rules, &mut brains, &[finder, holder, stranger]);
        let told: Vec<RecordId> = news
            .iter()
            .filter_map(|n| match n {
                News::Told { body, record, .. } if *body == finder => Some(*record),
                _ => None,
            })
            .collect();
        assert_eq!(
            told.len(),
            2,
            "a good place in its one slot, and a denial: {news:?}"
        );
        let denial = told[1];
        assert!(
            matches!(brains.memory.get(denial), Some(Record::Place { place, states, .. }) if *place == rumour && states.iter().all(|s| s.1 == 0)),
            "the rumour worth most (the smaller place at a tie), denied"
        );
        assert_eq!(
            held(&brains, holder, rumour),
            Some(denial),
            "who held it replaces it"
        );
        assert_eq!(
            held(&brains, holder, other),
            Some(r_other),
            "one denial a night: the other rumour is kept"
        );
        assert_ne!(r_rumour, denial);
        assert!(
            held(&brains, stranger, good).is_some(),
            "the good news is heard"
        );
        assert!(
            !brains.mind(stranger).unwrap().places.contains_key(&rumour),
            "a denial adds no place to who never held it"
        );
    }

    #[test]
    fn a_strong_credit_is_kept_before_a_weak_one_and_a_child_keeps_fewer() {
        let mut rules = fire_rules();
        rules.needs.fire.heard_max = 1;
        rules.needs.reputation = crate::content::Reputation::placeholders();
        let (mut world, mut brains) = camp_of(3, &rules);
        let (strong, weak, listener) = (BodyId(1), BodyId(2), BodyId(3));
        let kind = brains.food.numbers["bramble"];
        // The strong is the one the listener saw come back fed (amended
        // 29 November 2026: its standing, never its will, which is
        // the weak one's greater here).
        brains.minds.get_mut(&strong).unwrap().will = 0;
        brains.minds.get_mut(&weak).unwrap().will = 100;
        let day32 = u32::try_from(today(&world)).unwrap();
        let rep = rules.needs.reputation.clone();
        let mind = brains.minds.get_mut(&listener).unwrap();
        mind.believe(
            (listener, listener),
            (activity_index("gather"), strong),
            100,
            (&mut brains.memory, &rep, day32),
        );
        saw_place(&world, &rules, &mut brains, strong, (2, 2), kind, 5);
        saw_place(&world, &rules, &mut brains, weak, (3, 3), kind, 5);
        night(&mut world, &rules, &mut brains, &[strong, weak, listener]);
        let believes: Vec<(PlaceKey, Access)> = brains.mind(listener).unwrap().believes().collect();
        assert_eq!(believes.len(), 1);
        assert_eq!(
            believes[0].1.by, strong,
            "one thing kept: the one it has seen worth believing"
        );
        // A two-year-old keeps `heard_by_age` things and not one more.
        let mut rules = fire_rules();
        rules.needs.fire.heard_by_age = vec![(2, 3), (16, 24)];
        rules.needs.fire.told_per_night = 10;
        let (mut world, mut brains) = camp_of(3, &rules);
        let (teller, grown, child) = (BodyId(1), BodyId(2), BodyId(3));
        let per_year = i64::from(world.calendar().days_per_age_year());
        world.bodies[2].born_day = world.today() - 2 * per_year;
        for k in 0..8_i32 {
            saw_place(&world, &rules, &mut brains, teller, (2 + k, 2), kind, 5);
        }
        night(&mut world, &rules, &mut brains, &[teller, grown, child]);
        assert_eq!(brains.mind(grown).unwrap().believes().count(), 8);
        assert_eq!(
            brains.mind(child).unwrap().believes().count(),
            3,
            "three at two years"
        );
    }

    #[test]
    fn a_place_heard_and_found_bare_makes_a_new_dated_record_the_present_replace_and_the_absent_keep()
     {
        // The 226/231 example of the proposal.
        let rules = fire_rules();
        let (mut world, mut brains) = camp_of(4, &rules);
        let (b14, b7, b9, b22) = (BodyId(1), BodyId(2), BodyId(3), BodyId(4));
        let kind = brains.food.numbers["bramble"];
        let key = (2, 2);
        saw_place(&world, &rules, &mut brains, b14, key, kind, 5);
        let news = night(&mut world, &rules, &mut brains, &[b14, b7, b9, b22]);
        let r226 = news
            .iter()
            .find_map(|n| match n {
                News::Told { record, .. } => Some(*record),
                _ => None,
            })
            .unwrap();
        for id in [b7, b9, b22] {
            assert_eq!(
                brains.mind(id).unwrap().believes().next().unwrap().1.record,
                r226
            );
        }
        // The next day, 7 goes and finds the place bare: a rumour dispelled.
        saw_place(&world, &rules, &mut brains, b7, key, kind, 0);
        let news = brains.news();
        assert!(
            matches!(news[..], [News::Dispelled { body, place, record, from, .. }] if body == b7 && place == key && record == r226 && from == b14),
            "{news:?}"
        );
        assert_eq!(
            brains.mind(b7).unwrap().believes().count(),
            0,
            "7 dropped 226"
        );
        assert_eq!(
            brains.memory.refs(r226),
            4,
            "14, 9, 22 and the night hold it"
        );
        // At that night's fire, 14 is absent: 7 tells the bare place, 9
        // replaces 226 by the later record, 22 (absent) keeps 226.
        let news = night(&mut world, &rules, &mut brains, &[b7, b9]);
        let r231 = news
            .iter()
            .find_map(|n| match n {
                News::Told { body, record, .. } if *body == b7 => Some(*record),
                _ => None,
            })
            .unwrap();
        assert_ne!(r231, r226, "immutable: a new record, dated day 2");
        assert_eq!(brains.memory.get(r231).map(Record::day), Some(2));
        assert_eq!(
            brains.mind(b9).unwrap().believes().next().unwrap().1.record,
            r231
        );
        assert_eq!(
            brains
                .mind(b22)
                .unwrap()
                .believes()
                .next()
                .unwrap()
                .1
                .record,
            r226
        );
        assert_eq!(
            brains
                .mind(b14)
                .unwrap()
                .believes()
                .next()
                .unwrap()
                .1
                .record,
            r226
        );
        assert_eq!(
            brains.mind(b9).unwrap().places[&key].kinds[0].holding,
            0,
            "9 believes it bare now"
        );
        // The older record told again at a later fire does not replace
        // the later one.
        let news = night(&mut world, &rules, &mut brains, &[b14, b9]);
        assert!(
            !news
                .iter()
                .any(|n| matches!(n, News::Heard { body, .. } if *body == b9)),
            "9 keeps the later record: {news:?}"
        );
    }

    #[test]
    fn forgetting_frees_the_record_at_its_last_access_and_the_dead_release_theirs() {
        let mut rules = fire_rules();
        rules.needs.fire.hearth_seasons = 1;
        let (mut world, mut brains) = camp_of(2, &rules);
        // A cycle of four days: the hearth's season is one night.
        world.calendar = world.calendar.with_cycle(4, 1).unwrap();
        let (teller, listener) = (BodyId(1), BodyId(2));
        let kind = brains.food.numbers["bramble"];
        saw_place(&world, &rules, &mut brains, teller, (2, 2), kind, 5);
        let news = night(&mut world, &rules, &mut brains, &[teller, listener]);
        let record = news
            .iter()
            .find_map(|n| match n {
                News::Told { record, .. } => Some(*record),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            brains.memory.refs(record),
            3,
            "the teller, the listener, the night"
        );
        // A night more: the hearth keeps one, the older night is freed.
        saw_place(&world, &rules, &mut brains, teller, (3, 3), kind, 5);
        night(&mut world, &rules, &mut brains, &[teller, listener]);
        assert_eq!(brains.memory.refs(record), 2);
        // The listener forgets the place: one access fewer.
        brains
            .minds
            .get_mut(&listener)
            .unwrap()
            .forget_place((2, 2), &mut brains.memory);
        assert_eq!(brains.memory.refs(record), 1);
        // The teller dies: its accesses are released, the record is freed.
        world.bodies[0].condition.vitality = Gauge::at(0);
        brains.think(&world, &rules, &[]);
        assert_eq!(brains.memory.get(record), None, "freed at its last access");
    }

    #[test]
    fn imitate_copies_a_way_heard_said_and_nothing_unheard() {
        let mut rules = fire_rules();
        rules.needs.reputation = crate::content::Reputation::placeholders();
        let (world, mut brains) = camp_of(2, &rules);
        let (me, mate) = (BodyId(1), BodyId(2));
        // It saw the mate come back fed (amended 29 November 2026: the
        // credit, and the chance to copy, rest on that, never on the
        // mate's will).
        let rep = rules.needs.reputation.clone();
        let day32 = u32::try_from(today(&world)).unwrap();
        let mind = brains.minds.get_mut(&me).unwrap();
        mind.will = 0;
        mind.believe(
            (me, me),
            (activity_index("gather"), mate),
            100,
            (&mut brains.memory, &rep, day32),
        );
        // The mate fares best and sleeps out, but said nothing: no copy.
        let m = brains.minds.get_mut(&mate).unwrap();
        m.days = vec![Day {
            gathered_kj: 9000,
            ..Day::default()
        }];
        m.ways.sleep_out = true;
        m.will = 100;
        brains.imitate(&world, &rules, me);
        assert!(brains.news().is_empty(), "nobody reads another's mind");
        assert!(!brains.mind(me).unwrap().ways().sleep_out);
        // Heard it said at the fire that it kept its night out: copied.
        let theirs = *brains.mind(mate).unwrap().ways();
        heard_kept(&mut brains, (me, mate, 1), Way::SleepOut, theirs, 100);
        brains.imitate(&world, &rules, me);
        let news = brains.news();
        assert!(
            matches!(news[..], [News::Copied { body, from, way: Way::SleepOut, .. }] if body == me && from == mate),
            "{news:?}"
        );
        assert!(brains.mind(me).unwrap().ways().sleep_out);
        // A home heard is not copied (D56, amended 24 November 2026: a
        // move is called at the fire, each weighs it); under a trial it
        // copies nothing.
        let mut home = theirs;
        home.home = Pos::new(9, 9);
        let before = brains.mind(me).unwrap().home();
        heard_kept(&mut brains, (me, mate, 2), Way::Home, home, 100);
        brains.imitate(&world, &rules, me);
        assert_eq!(brains.mind(me).unwrap().home(), before, "no home copied");
        assert_eq!(brains.news(), Vec::new());
        let mut wide = theirs;
        wide.worth_half_minutes = WORTH_HALF_MINUTES * 2;
        // A lost step lands halfway.
        let rules = {
            let mut r = fire_rules();
            r.needs.trials.imitate_loss_percent = 100;
            r
        };
        heard_kept(&mut brains, (me, mate, 4), Way::WorthHalfMinutes, wide, 100);
        brains.imitate(&world, &rules, me);
        let news = brains.news();
        assert_eq!(
            brains.mind(me).unwrap().ways().worth_half_minutes,
            WORTH_HALF_MINUTES * 3 / 2,
            "{news:?}"
        );
        let mind = brains.minds.get_mut(&me).unwrap();
        mind.ways.worth_half_minutes = WORTH_HALF_MINUTES;
        mind.trial = Some(Trial {
            way: Way::StockKj,
            before: mind.ways,
            started_day: 0,
            before_days: Lately::default(),
            heard: HeardDays::default(),
            caller: None,
            problem: None,
        });
        brains.imitate(&world, &rules, me);
        assert!(brains.news().is_empty(), "under a trial, it copies nothing");
    }

    /// The brain's daily draws (D50, amended 24 November 2026) come from
    /// the run's seed, not the map's: on the same map, another run seed
    /// tries other ways on other days.
    #[test]
    fn the_way_tried_is_drawn_from_the_run_seed() {
        let rules = fire_rules();
        let (world, brains) = camp_of(2, &rules);
        let me = BodyId(1);
        let tried = |seed: u64| -> Vec<Option<Way>> {
            (1..=40)
                .map(|day| {
                    let mut mind = Mind::new(Pos::new(5, 5));
                    start_trial(
                        &world,
                        &rules,
                        (&brains.memory, seed),
                        me,
                        &mut mind,
                        (day, &mut Vec::new()),
                    )
                    .and(mind.trial.map(|t| t.way))
                })
                .collect()
        };
        assert_eq!(tried(3), tried(3), "one seed, the same ways");
        assert_ne!(
            tried(1),
            tried(9),
            "another run seed, other ways, the map the same"
        );
    }

    #[test]
    fn in_distress_a_kept_way_heard_is_the_first_trial_and_a_home_heard_is_never_tried() {
        let rules = fire_rules();
        let (world, mut brains) = camp_of(2, &rules);
        let (me, mate) = (BodyId(1), BodyId(2));
        let mut theirs = *brains.mind(mate).unwrap().ways();
        theirs.stock_kj = STOCK_KJ * 2;
        heard_kept(&mut brains, (me, mate, 1), Way::StockKj, theirs, 50);
        let mind = brains.minds.get_mut(&me).unwrap();
        let news = start_trial(
            &world,
            &rules,
            (&brains.memory, brains.seed),
            me,
            mind,
            (3, &mut Vec::new()),
        );
        assert!(
            matches!(news, Some(News::Trying { way: Way::StockKj, after, .. }) if after.stock_kj == STOCK_KJ * 2),
            "{news:?}"
        );
        assert_eq!(mind.trial.unwrap().way, Way::StockKj);
        // A moved home heard is never tried (amended 24 November 2026: a
        // move is a consequence): a way of its own.
        let mut mind = Mind::new(Pos::new(5, 5));
        let mut home = theirs;
        home.home = Pos::new(9, 9);
        let (record, _) = brains.memory.intern(Record::Trial {
            body: mate,
            day: 1,
            way: Way::Home,
            after: home,
            up: true,
            kept: true,
            will: 50,
            before: Lately::default(),
            during: Lately::default(),
            problem: None,
        });
        mind.heard_ways.push(Access {
            record,
            by: mate,
            day: 1,
        });
        let news = start_trial(
            &world,
            &rules,
            (&brains.memory, brains.seed),
            me,
            &mut mind,
            (3, &mut Vec::new()),
        );
        assert!(
            matches!(news, Some(News::Trying { way, .. }) if way != Way::Home),
            "{news:?}"
        );
    }

    #[test]
    fn asleep_out_or_away_a_body_hears_nothing_and_the_same_seed_gives_the_same_nights() {
        let rules = fire_rules();
        let (mut world, mut brains) = camp_of(3, &rules);
        let (teller, out, away) = (BodyId(1), BodyId(2), BodyId(3));
        let kind = brains.food.numbers["bramble"];
        saw_place(&world, &rules, &mut brains, teller, (2, 2), kind, 5);
        // `out` sleeps out: it never lay down at the camp. `away` lies
        // down past `imitate_tiles` of the camp: not in the circle.
        brains.minds.get_mut(&away).unwrap().home_at_dusk = Pos::new(40, 40);
        let news = night(&mut world, &rules, &mut brains, &[teller, away]);
        assert!(news.is_empty(), "a teller alone tells nobody: {news:?}");
        assert_eq!(brains.mind(out).unwrap().believes().count(), 0);
        assert_eq!(brains.mind(away).unwrap().believes().count(), 0);
        // Same seed, same nights.
        let twice = || {
            let mut world = field(200, 150, Pos::new(5, 5));
            for k in 1..6 {
                world.spawn_body(Pos::new(5 + k, 5));
            }
            let mut brains = piloted(&world);
            let mut news = Vec::new();
            let mut events = Vec::new();
            for _ in 0..4 * world.calendar().ticks_per_day() {
                events.clear();
                world.step(&rules, &mut events);
                for (_, decision) in brains.think(&world, &rules, &events) {
                    world.queue(decision.intention);
                }
                news.extend(brains.news());
            }
            let records: Vec<(RecordId, Record, u32)> = brains
                .memory
                .records()
                .map(|(id, r, refs)| (id, r.clone(), refs))
                .collect();
            (news, records, brains.hearths().clone())
        };
        let (news, records, hearths) = twice();
        assert!(!hearths.is_empty(), "nights were held: {news:?}");
        assert_ne!(records.len(), 0);
        assert_eq!((news, records, hearths), twice());
    }

    /// A trial of `me` judged at nightfall with `heard` days of unchanged
    /// mates summed, its own last day gathering `kj`: kept?
    fn judged_against(heard: HeardDays, before: Lately, kj: u64) -> bool {
        let rules = fire_rules();
        let mut world = World::empty(
            Calendar::new(1, 7200).unwrap(),
            Map::filled(64, 64, Terrain::Grass).with_camp(5, 5),
        );
        let mut events = Vec::new();
        world.advance(2 * world.calendar().ticks_per_day(), &rules, &mut events);
        world.spawn_body(Pos::new(5, 5));
        let mut brains = piloted_with(&world, &rules);
        let me = BodyId(1);
        let mind = brains.minds.get_mut(&me).unwrap();
        let ways = mind.ways;
        mind.ways.worth_half_minutes *= 2;
        mind.trial = Some(Trial {
            way: Way::WorthHalfMinutes,
            before: ways,
            started_day: 0,
            before_days: before,
            heard,
            caller: None,
            problem: None,
        });
        mind.days = vec![Day {
            gathered_kj: kj,
            ..Day::default()
        }];
        mind.gathered_today_kj = kj;
        let news = nightfall(&world, &rules, &mut brains);
        match news[..] {
            [
                News::Tried {
                    kept, heard_days, ..
                },
            ] => {
                assert_eq!(heard_days, heard.days);
                kept
            }
            _ => panic!("{news:?}"),
        }
    }

    #[test]
    fn a_trial_is_judged_against_the_heard_days_of_unchanged_mates_and_against_itself_when_it_heard_nobody()
     {
        let rules = fire_rules();
        let (world, _) = camp_of(1, &rules);
        let need = world.bodies[0].condition().need_j_per_day(&rules.needs) / 1000;
        let before = Lately {
            kj_per_day: 100,
            ..Lately::default()
        };
        // Gathering 2,000 kJ a day where the week before gave 100: better
        // than itself. But the mates who changed nothing gathered three
        // needs a day: no better than them, given up.
        let luck = HeardDays {
            kj_percent: 300 * 4,
            days: 4,
            nights: 2,
            ..HeardDays::default()
        };
        assert!(
            judged_against(HeardDays::default(), before, 2000),
            "against itself: kept"
        );
        assert!(
            !judged_against(luck, before, 2000),
            "a week of shared luck keeps nothing"
        );
        // The mates gathered half a need a day and were thin: better than them, kept.
        let lean = HeardDays {
            kj_percent: 50 * 4,
            thin: 4,
            days: 4,
            nights: 2,
            ..HeardDays::default()
        };
        assert!(
            judged_against(lean, before, need),
            "better than the mates: kept"
        );
        // Equal to the mates on every count: not better, given up.
        let same = HeardDays {
            kj_percent: 100 * 4,
            days: 4,
            nights: 2,
            ..HeardDays::default()
        };
        assert!(!judged_against(same, before, need));
    }

    #[test]
    fn at_the_fire_a_body_in_trial_sums_the_days_of_the_mates_who_changed_nothing() {
        let rules = fire_rules();
        let (mut world, mut brains) = camp_of(3, &rules);
        let (me, steady, changed) = (BodyId(1), BodyId(2), BodyId(3));
        let day = |kj| Day {
            gathered_kj: kj,
            thin: true,
            ..Day::default()
        };
        let mind = brains.minds.get_mut(&me).unwrap();
        mind.days = vec![day(100)];
        mind.trial = Some(Trial {
            way: Way::StockKj,
            before: mind.ways,
            started_day: 1,
            before_days: Lately::default(),
            heard: HeardDays::default(),
            caller: None,
            problem: None,
        });
        brains.minds.get_mut(&steady).unwrap().days = vec![day(2000)];
        let m = brains.minds.get_mut(&changed).unwrap();
        m.days = vec![day(9000)];
        m.changed_day = Some(1);
        night(&mut world, &rules, &mut brains, &[me, steady, changed]);
        let heard = brains.mind(me).unwrap().trial().unwrap().heard;
        assert_eq!(
            (heard.days, heard.nights, heard.thin),
            (1, 1, 1),
            "the steady mate's day only"
        );
        let need = world.bodies[1].condition().need_j_per_day(&rules.needs) / 1000;
        assert_eq!(heard.kj_percent, 2000 * 100 / need);
    }

    #[test]
    fn a_body_tells_at_most_told_per_night_things_its_judged_way_first() {
        let mut rules = fire_rules();
        rules.needs.fire.told_per_night = 3;
        let (mut world, mut brains) = camp_of(2, &rules);
        let (teller, listener) = (BodyId(1), BodyId(2));
        let kind = brains.food.numbers["bramble"];
        for k in 0..2_i32 {
            saw_place(&world, &rules, &mut brains, teller, (2 + k, 2), kind, 5);
        }
        let mind = brains.minds.get_mut(&teller).unwrap();
        mind.judged = Some(Judged {
            way: Way::StockKj,
            after: mind.ways,
            up: true,
            kept: true,
            before: Lately::default(),
            during: Lately::default(),
            grades: None,
            problem: None,
            lost: 0,
            turned: false,
        });
        let news = night(&mut world, &rules, &mut brains, &[teller, listener]);
        let told: Vec<RecordId> = news
            .iter()
            .filter_map(|n| match n {
                News::Told { record, .. } => Some(*record),
                _ => None,
            })
            .collect();
        assert_eq!(told.len(), 3, "{news:?}");
        assert!(
            matches!(brains.memory.get(told[0]), Some(Record::Trial { .. })),
            "its way first"
        );
        assert_eq!(brains.mind(listener).unwrap().heard_ways().len(), 1);
        assert_eq!(brains.mind(listener).unwrap().believes().count(), 2);
        // Told once: the next night, nothing changed, nothing is told.
        let news = night(&mut world, &rules, &mut brains, &[teller, listener]);
        assert!(
            !news.iter().any(|n| matches!(n, News::Told { .. })),
            "{news:?}"
        );
        // Four places more than it may tell a night: the rest wait for
        // the next night.
        for k in 0..4_i32 {
            saw_place(&world, &rules, &mut brains, teller, (2 + k, 3), kind, 5);
        }
        let told = |news: &[News]| {
            news.iter()
                .filter(|n| matches!(n, News::Told { .. }))
                .count()
        };
        assert_eq!(
            told(&night(&mut world, &rules, &mut brains, &[teller, listener])),
            3
        );
        assert_eq!(
            told(&night(&mut world, &rules, &mut brains, &[teller, listener])),
            1
        );
    }

    // The will and the lessons (D50 amended, 23 November 2026).

    #[test]
    fn the_innate_will_is_drawn_skewed_most_timid_an_adventurer_or_two_in_twenty_five() {
        let rules = fire_rules();
        let trials = &rules.needs.trials;
        assert_eq!(trials.will_at(0), 5);
        assert_eq!(trials.will_at(800), 20);
        assert_eq!(trials.will_at(930), 40);
        assert_eq!(trials.will_at(1000), 90);
        let wills: Vec<u8> = (0..1000).map(|p| trials.will_at(p)).collect();
        let timid = wills.iter().filter(|&&w| w <= 20).count();
        let bold = wills.iter().filter(|&&w| w >= 60).count();
        assert!(timid >= 800, "{timid}");
        assert!(
            (20..=70).contains(&bold),
            "{bold} of 1,000: one or two in twenty-five"
        );
        // Over a tribe, drawn from the seed and the ids: the same shape,
        // and the same every time.
        let mut many = field(64, 40, Pos::new(5, 5));
        for k in 0..99 {
            many.spawn_body(Pos::new(6 + k % 10, 6 + k / 10));
        }
        let wills: Vec<u8> = piloted_with(&many, &rules)
            .minds
            .values()
            .map(Mind::will)
            .collect();
        assert_eq!(
            wills,
            piloted_with(&many, &rules)
                .minds
                .values()
                .map(Mind::will)
                .collect::<Vec<_>>()
        );
        let timid = wills.iter().filter(|&&w| w <= 20).count();
        let bold = wills.iter().filter(|&&w| w >= 60).count();
        assert!(
            timid >= 70 && (1..=12).contains(&bold),
            "timid {timid}, bold {bold}: {wills:?}"
        );
        // Flat without a table, as before.
        assert_eq!(Trials::default().will_at(500), 50);
    }

    #[test]
    fn a_will_of_zero_never_tries() {
        let mut rules = fire_rules();
        rules.needs.trials.try_percent_by_will = crate::crops::tests::content()
            .needs
            .trials
            .try_percent_by_will;
        assert_eq!(rules.needs.trials.try_percent(0), 0);
        assert!(rules.needs.trials.try_percent(100) > 0);
        let mut world = World::empty(
            Calendar::new(1, 7200).unwrap(),
            Map::filled(64, 64, Terrain::Grass).with_camp(5, 5),
        );
        let mut events = Vec::new();
        world.advance(2 * world.calendar().ticks_per_day(), &rules, &mut events);
        world.spawn_body(Pos::new(5, 5));
        let mut brains = piloted_with(&world, &rules);
        let mind = brains.minds.get_mut(&BodyId(1)).unwrap();
        mind.will = 0;
        mind.distress_days = 100;
        for _ in 0..30 {
            let news = nightfall(&world, &rules, &mut brains);
            assert!(news.is_empty(), "{news:?}");
            brains.minds.get_mut(&BodyId(1)).unwrap().distress_days = 100;
        }
    }

    #[test]
    fn a_kept_trial_raises_the_will_and_an_abandoned_one_lowers_it_within_bounds() {
        // The fixed steps: the rule without the content's temperance.
        let mut rules = fire_rules();
        rules.needs.temperance = Temperance::default();
        let judged = |will: u8, kept: bool| {
            let mut world = World::empty(
                Calendar::new(1, 7200).unwrap(),
                Map::filled(64, 64, Terrain::Grass).with_camp(5, 5),
            );
            let mut events = Vec::new();
            world.advance(2 * world.calendar().ticks_per_day(), &rules, &mut events);
            world.spawn_body(Pos::new(5, 5));
            let mut brains = piloted_with(&world, &rules);
            let mind = brains.minds.get_mut(&BodyId(1)).unwrap();
            mind.will = will;
            let ways = mind.ways;
            mind.ways.worth_half_minutes *= 2;
            mind.trial = Some(Trial {
                way: Way::WorthHalfMinutes,
                before: ways,
                started_day: 0,
                before_days: Lately {
                    kj_per_day: if kept { 100 } else { 5000 },
                    ..Lately::default()
                },
                heard: HeardDays::default(),
                caller: None,
                problem: None,
            });
            let kj = 1000;
            mind.days = vec![Day {
                gathered_kj: kj,
                ..Day::default()
            }];
            mind.gathered_today_kj = kj;
            let news = nightfall(&world, &rules, &mut brains);
            assert!(
                matches!(news[..], [News::Tried { kept: k, .. }] if k == kept),
                "{news:?}"
            );
            brains.mind(BodyId(1)).unwrap().will()
        };
        assert_eq!(judged(50, true), 55);
        assert_eq!(judged(50, false), 45);
        assert_eq!(judged(98, true), 100, "bounded above");
        assert_eq!(judged(3, false), 0, "bounded below");
    }

    #[test]
    fn a_trial_of_the_hands_with_nothing_new_within_reach_is_not_judged() {
        // D57, amended 25 November 2026 (the project lead): "I could not
        // try" is not "it did not work".
        let mut rules = fire_rules();
        rules.needs.temperance = Temperance::default();
        let ended = |gestured: bool| {
            let mut world = World::empty(
                Calendar::new(1, 7200).unwrap(),
                Map::filled(64, 64, Terrain::Grass).with_camp(5, 5),
            );
            let mut events = Vec::new();
            world.advance(2 * world.calendar().ticks_per_day(), &rules, &mut events);
            world.spawn_body(Pos::new(5, 5));
            let mut brains = piloted_with(&world, &rules);
            let mind = brains.minds.get_mut(&BodyId(1)).unwrap();
            mind.will = 50;
            mind.trial = Some(Trial {
                way: Way::Hands,
                before: mind.ways,
                started_day: 0,
                before_days: Lately::default(),
                heard: HeardDays::default(),
                caller: None,
                problem: None,
            });
            mind.handwork.gestured = gestured;
            let news = nightfall(&world, &rules, &mut brains);
            let mind = brains.mind(BodyId(1)).unwrap();
            assert!(mind.trial.is_none(), "the trial is over either way");
            (news, mind.will(), mind.judged.is_some())
        };
        // Nothing new begun in its days: not judged, nothing to tell, the
        // will as it was, no failure counted.
        let (news, will, told) = ended(false);
        assert!(matches!(news[..], [News::Untried { .. }]), "{news:?}");
        assert_eq!(will, 50);
        assert!(!told, "no lesson for the fire");
        // A gesture begun that gave nothing: judged and given up, as before.
        let (news, will, told) = ended(true);
        assert!(
            matches!(news[..], [News::Tried { kept: false, .. }]),
            "{news:?}"
        );
        assert_eq!(will, 45);
        assert!(told, "a lesson for the fire");
    }

    /// `me` holds a heard trial record of `way` `up`, `kept`, dated `day`.
    fn heard_lesson(brains: &mut Brains, me: BodyId, (way, up, kept, day): (Way, bool, bool, u32)) {
        let (record, _) = brains.memory.intern(Record::Trial {
            body: BodyId(2),
            day,
            way,
            after: Ways::at(Pos::new(5, 5)),
            up,
            kept,
            will: 50,
            before: Lately::default(),
            during: Lately::default(),
            problem: None,
        });
        brains.minds.get_mut(&me).unwrap().heard_ways.push(Access {
            record,
            by: BodyId(2),
            day,
        });
    }

    fn weight_of(candidates: &[(Way, bool, u64)], way: Way, up: bool) -> u64 {
        candidates
            .iter()
            .find(|c| c.0 == way && c.1 == up)
            .unwrap()
            .2
    }

    #[test]
    fn a_heard_failure_lowers_the_candidate_a_success_raises_it_by_the_listeners_will_and_it_fades()
    {
        let rules = fire_rules();
        let (world, mut brains) = camp_of(1, &rules);
        let me = BodyId(1);
        let per_year = world.calendar().days_per_cycle();
        let weights = |brains: &Brains, will: u8, day: u64| {
            let mut mind = brains.mind(me).unwrap().clone();
            mind.will = will;
            lessons((&rules, per_year), &brains.memory, &mind, day)
        };
        let before = weights(&brains, 0, 10);
        assert!(before.iter().all(|c| c.2 == 100), "{before:?}");
        // Five ways, and the hands (D57).
        assert_eq!(before.len(), 6);
        assert!(before.iter().any(|c| c.0 == Way::Hands));
        assert!(
            before.iter().all(|c| c.0 != Way::Home),
            "a move is never drawn (amended 24 November 2026)"
        );
        // A failure heard of storing more, a success of sleeping out.
        heard_lesson(&mut brains, me, (Way::StockKj, true, false, 10));
        heard_lesson(&mut brains, me, (Way::SleepOut, true, true, 10));
        let timid = weights(&brains, 0, 10);
        assert_eq!(
            weight_of(&timid, Way::StockKj, true),
            50,
            "a failure: half the weight"
        );
        assert_eq!(
            weight_of(&timid, Way::StockKj, false),
            100,
            "not the other direction"
        );
        assert_eq!(
            weight_of(&timid, Way::SleepOut, true),
            150,
            "a success: half more"
        );
        let bold = weights(&brains, 100, 10);
        assert_eq!(
            weight_of(&bold, Way::StockKj, true),
            85,
            "an adventurer heeds 30 %"
        );
        assert_eq!(weight_of(&bold, Way::SleepOut, true), 115);
        // Two failures more: never under the floor.
        heard_lesson(&mut brains, me, (Way::StockKj, true, false, 11));
        heard_lesson(&mut brains, me, (Way::StockKj, true, false, 12));
        assert_eq!(
            weight_of(&weights(&brains, 0, 12), Way::StockKj, true),
            10,
            "a weight, never a ban"
        );
        // A lesson fades: half after lesson_days, nothing after twice.
        let lesson = u64::from(rules.needs.trials.lesson_days(per_year));
        assert_eq!(
            weight_of(&weights(&brains, 0, 10 + lesson), Way::SleepOut, true),
            125
        );
        assert_eq!(
            weight_of(&weights(&brains, 0, 10 + 2 * lesson), Way::SleepOut, true),
            100
        );
    }

    #[test]
    fn an_adventurer_tries_what_the_timid_gave_up() {
        let rules = fire_rules();
        let (world, mut brains) = camp_of(1, &rules);
        let me = BodyId(1);
        // Every change but one heard given up, twice each (a teller judges
        // one trial of a way a day: each on its own day).
        for (i, (way, up)) in [
            (Way::WorthHalfMinutes, true),
            (Way::WorthHalfMinutes, false),
            (Way::SleepOut, true),
            (Way::StockKj, true),
            (Way::Home, true),
            (Way::Hands, true),
        ]
        .into_iter()
        .enumerate()
        {
            let day = u32::try_from(i).unwrap();
            heard_lesson(&mut brains, me, (way, up, false, 1 + 2 * day));
            heard_lesson(&mut brains, me, (way, up, false, 2 + 2 * day));
        }
        let tries = |brains: &Brains, will: u8| {
            let mut given_up = 0;
            for day in 10..50 {
                let mut mind = brains.mind(me).unwrap().clone();
                mind.will = will;
                if let Some(News::Trying {
                    way, before, after, ..
                }) = start_trial(
                    &world,
                    &rules,
                    (&brains.memory, brains.seed),
                    me,
                    &mut mind,
                    (day, &mut Vec::new()),
                ) && (way != Way::StockKj || step_up(way, &before, &after))
                {
                    given_up += 1;
                }
            }
            given_up
        };
        let (timid, bold) = (tries(&brains, 0), tries(&brains, 100));
        assert!(
            timid < bold,
            "the timid tried the given-up {timid} times in 40 days, the adventurer {bold}"
        );
        assert!(timid <= 12, "{timid}");
    }

    /// `nights` nights noted at `place`, each with these marks.
    fn lived_at(mind: &mut Mind, place: PlaceKey, nights: u32, night: &Night, keep: u64) {
        for _ in 0..nights {
            mind.note_night(place, night, keep, (0, 16));
        }
    }

    /// A night with these losses, this walk and the day's acts.
    fn night_with(losses: [u64; SENSES], walk: u64, day: Vec<DayAct>) -> Night {
        Night { losses, walk, day }
    }

    /// Drunk at a place (16 tiles); `saved` the walk there and back.
    fn drank(place: PlaceKey, saved: u64, drunk: u64) -> DayAct {
        DayAct {
            place,
            grove: false,
            spot: place,
            saved,
            gains: [0, drunk, 0, 0],
            banks: 0,
        }
    }

    /// Gathered in a grove (64 tiles); `saved` the walk there and back.
    fn picked(grove: PlaceKey, saved: u64, gathered: u64) -> DayAct {
        DayAct {
            place: grove,
            grove: true,
            spot: grove,
            saved,
            gains: [gathered, 0, 0, 0],
            banks: 0,
        }
    }

    #[test]
    fn near_home_and_near_the_camp_are_game_minutes_of_walk() {
        // A grove's middle is near home within four game minutes of walk:
        // 64 tiles on the reference ground, some 43 in the forest.
        let mut mind = Mind::new(Pos::new(0, 0));
        let near =
            |mind: &Mind, tiles: u64| mind.walk_milliminutes(tiles) <= GROVE_NEAR_MINUTES * 1000;
        assert!(near(&mind, 64) && !near(&mind, 66));
        mind.tile_umin = 93_567;
        assert!(near(&mind, 42) && !near(&mind, 44));
        // What a day was: its best grove near home or not.
        let day = |at: i32| {
            let night = night_with([0; SENSES], 0, vec![picked((at, 0), 0, 1000)]);
            yesterday_of(&night, 1, |p: Pos| p.x < 100, 64).near
        };
        assert!(day(1), "a grove whose middle lies 96 tiles off: near");
        assert!(!day(2), "160 tiles off: not");
        // The evening's near the camp: three game minutes, 48 tiles on
        // the reference ground (the content's `decisions.near_camp_minutes`).
        assert_eq!(
            crate::content::Decisions::placeholders().near_camp_minutes,
            3
        );
        let fresh = Mind::new(Pos::new(0, 0));
        assert!(fresh.walk_milliminutes(48) <= 3000 && fresh.walk_milliminutes(49) > 3000);
    }

    /// A night cold through, nothing else lacking: the cold is out of
    /// the grade while nothing gives warmth (amended 24 November 2026).
    const COLD: [u64; SENSES] = [0, 0, 1000, 0];

    /// A night fully alone, nothing else lacking: a loss the grade counts.
    const LONELY: [u64; SENSES] = [0, 0, 0, 1000];

    /// Where a move would go, every place it lived counted as lived long
    /// enough (amended 30 November 2026: a place lived on fewer days than
    /// its will asks is no candidate): its place on the 16 and the 64
    /// grids.
    fn goes(world: &World, rules: &Content, mind: &Mind) -> Option<(PlaceKey, PlaceKey)> {
        let mut any = rules.clone();
        any.needs.trials.home_nights_by_will = vec![(0, 0)];
        lived_best(world, &any, &Store::new(), mind)
            .map(|c| c.at)
            .map(|to| {
                (
                    place_of(to, place_side(rules)),
                    place_of(to, grove_side(rules)),
                )
            })
    }

    /// The fare of the place `place` (a grove or not) in `mind`'s notes.
    fn fare_of(rules: &Content, mind: &Mind, place: PlaceKey, grove: bool) -> i64 {
        let sides = (place_side(rules), grove_side(rules));
        let home = mind.lived.iter().find(|l| !l.grove && l.place == (0, 0));
        let l = mind
            .lived
            .iter()
            .find(|l| l.place == place && l.grove == grove)
            .unwrap();
        fare(l, &mind.lived, sides, home, mind.walk(rules))
    }

    #[test]
    fn a_place_near_known_water_and_groves_beats_one_with_the_same_groves_and_no_water() {
        let rules = rules();
        let sides = (place_side(&rules), grove_side(&rules));
        // Slept at home (0, 0), the cold alike everywhere; a grove gives a
        // day of food at (1, 1) of the 64 grid; water drunk only at the
        // place (4, 4) of the 16 grid, beside the grove.
        let mut mind = Mind::new(Pos::new(8, 8));
        mind.walk_kilotile = 13;
        let day = vec![picked((1, 1), 0, 1000), drank((4, 4), 0, 1000)];
        lived_at(&mut mind, (0, 0), 3, &night_with(COLD, 0, day), 1000);
        let home = mind
            .lived
            .iter()
            .find(|l| !l.grove && l.place == (0, 0))
            .copied();
        let at = |place: PlaceKey| Lived {
            place,
            days: 1000,
            ..Lived::default()
        };
        // By the water and the grove, or some 800 tiles from both.
        let (by, beyond) = (at((5, 5)), at((40, 40)));
        let fare_at = |l: &Lived| fare(l, &mind.lived, sides, home.as_ref(), mind.walk(&rules));
        // Water and food within reach; the cold of the home's nights does
        // not count while nothing gives warmth (amended 24 November 2026).
        assert_eq!(fare_at(&by), 2000);
        // Far away, both cost the walk there and back.
        assert!(
            fare_at(&by) - fare_at(&beyond) > MARGIN_PERMILLE,
            "{}",
            fare_at(&beyond)
        );
        // With nothing drunk anywhere, no water counts.
        let mut dry = Mind::new(Pos::new(8, 8));
        lived_at(
            &mut dry,
            (0, 0),
            3,
            &night_with(COLD, 0, vec![picked((1, 1), 0, 1000)]),
            1000,
        );
        let dry_home = dry
            .lived
            .iter()
            .find(|l| !l.grove && l.place == (0, 0))
            .copied();
        assert!(
            fare(&by, &dry.lived, sides, dry_home.as_ref(), mind.walk(&rules)) < fare_at(&by) - 900
        );
    }

    #[test]
    fn a_far_grove_costs_clearly_more_than_a_near_one_in_time() {
        let rules = rules();
        let sides = (place_side(&rules), grove_side(&rules));
        // A grove at (1, 1) of the 64 grid gives a day of food; a place
        // beside it, and one some 800 tiles away.
        let mut mind = Mind::new(Pos::new(8, 8));
        let day = vec![picked((1, 1), 0, 1000)];
        lived_at(&mut mind, (0, 0), 3, &night_with([0; SENSES], 0, day), 1000);
        let at = |place: PlaceKey| Lived {
            place,
            days: 1000,
            ..Lived::default()
        };
        let (near, far_off) = (at((5, 5)), at((40, 40)));
        let gap = |walk: Walk| {
            let fare_at = |l: &Lived| fare(l, &mind.lived, sides, None, walk);
            fare_at(&near) - fare_at(&far_off)
        };
        // Its energy alone: the far grove costs a few hundredths of a day.
        let energy = Walk {
            kilotile: 13,
            day_tiles: 0,
            day_worth: 1000,
            water_trips: None,
            food_cap: None,
        };
        assert!(gap(energy) < 30, "{}", gap(energy));
        // Its time too: a day's light walks 6000 tiles, a day gathers a
        // day of need; the round trip of some 1600 tiles is a quarter of
        // the day's light, a quarter of a day not gathering.
        let timed = Walk {
            day_tiles: 6000,
            ..energy
        };
        assert!(gap(timed) > 200, "{}", gap(timed));
        // What a day of light is worth is what it gathered lately, else
        // the placeholder.
        assert_eq!(
            mind.walk(&rules).day_worth,
            u64::from(rules.needs.trials.idle_day_permille)
        );
        mind.gathered = (1500 * 3000, 3000);
        assert_eq!(mind.walk(&rules).day_worth, 1500);
    }

    #[test]
    fn a_home_with_groves_around_no_longer_grades_near_minus_two_thousand() {
        let rules = rules();
        let sides = (place_side(&rules), grove_side(&rules));
        // Hungry and thirsty half a day at nightfall, cold a third, alone
        // a fifth: before, only its own grove counted and the nightfall's
        // hunger and thirst were taken off.
        let mut mind = Mind::new(Pos::new(8, 8));
        mind.walk_kilotile = 13;
        let day = vec![
            drank((0, 0), 0, 1000),
            picked((1, 0), 0, 600),
            picked((0, 1), 0, 600),
        ];
        lived_at(
            &mut mind,
            (0, 0),
            3,
            &night_with([500, 500, 300, 200], 0, day),
            1000,
        );
        let home = mind
            .lived
            .iter()
            .find(|l| !l.grove && l.place == (0, 0))
            .copied()
            .unwrap();
        let grade = fare(&home, &mind.lived, sides, Some(&home), mind.walk(&rules));
        // The groves around, adding up to a day's need (amended 30
        // November 2026: no further), the water at home, less the company
        // of its nights; the cold does not count (amended 24 November
        // 2026).
        assert_eq!(grade, 1800);
        assert_eq!(home_fare(&rules, &mind), Some(grade));
    }

    #[test]
    fn a_place_is_graded_on_the_trips_to_water_a_day_really_asks() {
        // Water 320 tiles from the place, a day's worth drunk there; a
        // grove as far. A walk there and back costs 8 of energy and 100
        // of time: 108 thousandths of a day of need.
        let here = Lived {
            nights: 1000,
            ..Lived::default()
        };
        let water = Lived {
            place: (20, 0),
            days: 1000,
            gains: [0, 1_000_000, 0, 0],
            ..Lived::default()
        };
        let grove = Lived {
            place: (5, 0),
            grove: true,
            days: 1000,
            gains: [2_000_000, 0, 0, 0],
            ..Lived::default()
        };
        let walk = |water_trips| Walk {
            kilotile: 13,
            day_tiles: 6400,
            day_worth: 1000,
            water_trips,
            food_cap: None,
        };
        assert_eq!(walk(None).round_trip(320), 108);
        let parts = |notes: &[Lived], trips| fare_parts(&here, notes, (16, 64), None, walk(trips));
        // One round trip, as before; then as many as it really makes,
        // at the same price each: nothing weighs water more than the
        // walk it is.
        assert_eq!(parts(&[here, water], None), (892, 108));
        assert_eq!(parts(&[here, water], Some(1000)), (892, 108));
        assert_eq!(parts(&[here, water], Some(2100)), (774, 226));
        assert_eq!(parts(&[here, water], Some(0)), (1000, 0));
        // Food is counted as it was, whatever the trips to water.
        let food = parts(&[here, grove], None);
        assert_eq!(food, (1885, 0));
        assert_eq!(parts(&[here, grove], Some(2100)), food);
        assert_eq!(parts(&[here, grove, water], Some(2100)).0, 1885 + 774);
    }

    #[test]
    fn food_beyond_a_days_need_adds_nothing_and_company_decides() {
        // Two places far apart (each counts only its own food): one gives
        // three and a half days of need of food a day and lonely nights,
        // the other two days and nights in company; water alike.
        let place = |place: PlaceKey, food: u64, losses: [u64; SENSES]| Lived {
            place,
            nights: 1000,
            gains: [food * 1000, 1_000_000, 0, 0],
            losses: losses.map(|v| v * 1000),
            ..Lived::default()
        };
        let (rich, together) = (
            place((0, 0), 3500, LONELY),
            place((40, 40), 2000, [0; SENSES]),
        );
        let notes = [rich, together];
        let walk = |food_cap| Walk {
            kilotile: 100_000,
            day_tiles: 0,
            day_worth: 0,
            water_trips: None,
            food_cap,
        };
        let grade = |l: &Lived, cap| fare(l, &notes, (16, 64), None, walk(cap));
        // No ceiling: the surplus outweighs the company.
        assert_eq!((grade(&rich, None), grade(&together, None)), (3500, 3000));
        // Up to a day's need (amended 30 November 2026): both feed it
        // fully, the surplus counts nothing, company decides.
        let cap = Some(FOOD_CAP_PERMILLE);
        assert_eq!((grade(&rich, cap), grade(&together, cap)), (1000, 2000));
        // Under the need, scarcity counts whole.
        let poor = place((0, 0), 600, [0; SENSES]);
        assert_eq!(fare(&poor, &[poor], (16, 64), None, walk(cap)), 1600);
        // Every body's grade has the ceiling.
        let mind = Mind::new(Pos::new(5, 5));
        assert_eq!(mind.walk(&rules()).food_cap, Some(1000));
    }

    /// A home trial toward `to` begun from `mind`'s home, joined after
    /// `caller` if given.
    fn home_trial(mind: &mut Mind, to: Pos, caller: Option<BodyId>) -> Trial {
        let trial = Trial {
            way: Way::Home,
            before: mind.ways,
            started_day: 0,
            before_days: Lately::default(),
            heard: HeardDays::default(),
            caller,
            problem: None,
        };
        mind.ways.home = to;
        mind.trial = Some(trial);
        trial
    }

    #[test]
    fn the_old_home_is_judged_with_the_land_known_bare_as_it_was_chosen() {
        let mut rules = rules();
        rules.needs.trials.home_nights_by_will = vec![(0, 1)];
        let world = field(256, 250, Pos::new(5, 5));
        let mut mind = Mind::new(Pos::new(5, 5));
        mind.walk_kilotile = 1000;
        // Home (0, 0) fed by its grove; (8, 8), slept at twice, feeds a
        // little more with its water at hand.
        let home_day = vec![picked((0, 0), 0, 800), drank((0, 0), 0, 1000)];
        lived_at(&mut mind, (0, 0), 3, &night_with(COLD, 0, home_day), 1000);
        let there = DayAct {
            gains: [900, 1000, 0, 0],
            ..drank((8, 8), 0, 0)
        };
        lived_at(
            &mut mind,
            (8, 8),
            2,
            &night_with(COLD, 0, vec![there]),
            1000,
        );
        // The land around the camp seen bare: its grove gives nothing now.
        mind.bare.tiles = [60; 8];
        let chosen = lived_best(&world, &rules, &Store::new(), &mind).expect("a move");
        assert_eq!(place_of(chosen.at, 16), (8, 8));
        // It moves; what it knew bare around the camp it left goes with it.
        let trial = home_trial(&mut mind, chosen.at, None);
        mind.fade_bare(chosen.at, 0);
        assert!(mind.bare_left.is_some() && !mind.bare.any());
        // Judged on the same notes it chose by (amended 30 November 2026:
        // before, the judge read the old grove whole and found less).
        let (old, new) = home_grades(&rules, &mind, &trial, 0).unwrap();
        assert_eq!(new - old, chosen.gain);
        let mut forgot = mind.clone();
        forgot.bare_left = None;
        let (old_whole, _) = home_grades(&rules, &forgot, &trial, 0).unwrap();
        assert!(old_whole > old, "{old_whole} > {old}");
        // Back home, it knows its land bare again; a crop come on, it
        // forgets both.
        mind.fade_bare(Pos::new(5, 5), 0);
        assert!(mind.bare.any() && mind.bare_left.is_none());
        mind.fade_bare(chosen.at, 0);
        mind.fade_bare(chosen.at, 1);
        assert!(!mind.bare.any() && mind.bare_left.is_none());
    }

    #[test]
    fn a_joiners_trial_is_judged_with_the_company_and_family_it_weighed() {
        let rules = rules();
        let mut mind = Mind::new(Pos::new(5, 5));
        mind.walk_kilotile = 1000;
        let home_day = vec![picked((0, 0), 0, 800), drank((0, 0), 0, 1000)];
        lived_at(&mut mind, (0, 0), 3, &night_with(COLD, 0, home_day), 1000);
        let to = place_centre((8, 8), 16);
        mind.joined_ties = 250;
        // A joiner: the ties it weighed are added to the new home.
        let trial = home_trial(&mut mind, to, Some(BodyId(9)));
        let day = vec![DayAct {
            gains: [700, 1000, 0, 0],
            ..drank((8, 8), 0, 0)
        }];
        lived_at(&mut mind, (8, 8), 3, &night_with(COLD, 0, day), 1000);
        let (old, new) = home_grades(&rules, &mind, &trial, 0).unwrap();
        // A caller's own trial: no ties added.
        let own = Trial {
            caller: None,
            ..trial
        };
        let (old_own, new_own) = home_grades(&rules, &mind, &own, 0).unwrap();
        assert_eq!((old, new), (old_own, new_own + 250));
        assert!(new_own - old_own <= MARGIN_PERMILLE && new - old > MARGIN_PERMILLE);
    }

    #[test]
    fn any_place_lived_on_enough_days_may_be_called_a_move_to_and_its_days_fade() {
        let mut rules = rules();
        rules.needs.trials.home_nights_by_will = vec![(0, 1)];
        rules.needs.moving.water_trips = true;
        let world = field(256, 250, Pos::new(5, 5));
        let mut mind = Mind::new(Pos::new(5, 5));
        mind.walk_kilotile = 1000;
        // Its water some 180 tiles away, drunk there twice a day: no
        // surprise lived anywhere.
        let day = |banks| {
            vec![DayAct {
                banks,
                ..drank((8, 8), 50, 1000)
            }]
        };
        lived_at(&mut mind, (0, 0), 2, &night_with(COLD, 0, day(2)), 1000);
        let to = |rules: &Content, mind: &Mind| {
            lived_best(&world, rules, &Store::new(), mind)
                .map(|c| (place_of(c.at, 16), c.surprise_max))
        };
        // The bank it stood at, lived two days: a place it may call a move
        // to, with no surprise there; only a push here makes it call.
        assert_eq!(to(&rules, &mind), Some(((8, 8), 0)));
        // Measured: its grade there, the trips to water costing nothing
        // in it, against two walks a day in its home's.
        let there = lived_best(&world, &rules, &Store::new(), &mind).unwrap().at;
        let trips = |at| mind.water_in_grade(&rules, at).map(|g| g.1);
        assert_eq!(trips(there), Some(0));
        assert!(trips(Pos::new(5, 5)) > Some(0));
        // The timid ask for more days lived there.
        rules.needs.trials.home_nights_by_will = vec![(0, 3)];
        assert_eq!(to(&rules, &mind), None);
        rules.needs.trials.home_nights_by_will = vec![(0, 1)];
        // Water drunk there from a hollow: days lived there all the same
        // (amended 30 November 2026: whatever made them; before, only a
        // bank stood at, or a surprise).
        let mut held = Mind::new(Pos::new(5, 5));
        held.walk_kilotile = 1000;
        lived_at(&mut held, (0, 0), 2, &night_with(COLD, 0, day(0)), 1000);
        assert_eq!(to(&rules, &held), Some(((8, 8), 0)));
        // Its days there fade as all its notes: two nights at home
        // without going there, each keeping half, and it is no longer
        // lived enough (before 30 November 2026, its days at a bank never
        // faded).
        lived_at(&mut mind, (0, 0), 2, &night_with(COLD, 0, vec![]), 500);
        assert_eq!(to(&rules, &mind), None);
    }

    #[test]
    fn a_grove_gathered_often_becomes_a_candidate_without_any_surprise() {
        let mut rules = rules();
        rules.needs.trials.home_nights_by_will = vec![(0, 3)];
        let world = field(256, 250, Pos::new(5, 5));
        let mut mind = Mind::new(Pos::new(5, 5));
        mind.walk_kilotile = 1000;
        // Little food in its home's grove; a rich grove some 200 tiles
        // off, gathered every day; no surprise lived anywhere (before 30
        // November 2026, never a candidate).
        let day = vec![picked((0, 0), 20, 300), picked((2, 2), 400, 950)];
        let grove = |mind: &Mind| {
            lived_best(&world, &rules, &Store::new(), mind).map(|c| place_of(c.at, 64))
        };
        lived_at(
            &mut mind,
            (0, 0),
            2,
            &night_with(COLD, 0, day.clone()),
            1000,
        );
        assert_eq!(grove(&mind), None, "two days: the timid ask three");
        lived_at(&mut mind, (0, 0), 1, &night_with(COLD, 0, day), 1000);
        assert_eq!(grove(&mind), Some((2, 2)));
    }

    #[test]
    fn water_or_food_win_by_what_lies_within_reach_and_its_walk() {
        let mut rules = rules();
        rules.needs.trials.home_nights_by_will = vec![(0, 1)];
        let world = field(256, 250, Pos::new(5, 5));
        let home = Pos::new(5, 5);
        // A walk of a tile costs a thousandth of a day here, to read the
        // rule: what lies within reach counts less its walk there and back.
        let at_home = |day: Vec<DayAct>| {
            let mut mind = Mind::new(home);
            mind.walk_kilotile = 1000;
            lived_at(&mut mind, (0, 0), 2, &night_with(COLD, 0, day), 1000);
            mind
        };
        // A little food in its home's grove, a day's water at (8, 8), some
        // 180 tiles away: living by the water saves more walking than the
        // grove's walk costs. The grove's middle, (2, 2) of the places,
        // nearer the water, grades as well and costs less to move to: it
        // wins (D56, amended 24 November 2026: the move must repay its
        // cost).
        let mind = at_home(vec![picked((0, 0), 20, 600), drank((8, 8), 50, 1000)]);
        assert!(fare_of(&rules, &mind, (8, 8), false) > fare_of(&rules, &mind, (0, 0), false));
        assert_eq!(goes(&world, &rules, &mind).map(|g| g.0), Some((2, 2)));
        // Home gives water and food within reach, a richer grove far off:
        // no move, the water there being far.
        let mind = at_home(vec![
            drank((0, 0), 0, 1000),
            picked((0, 0), 0, 500),
            picked((2, 2), 50, 3000),
        ]);
        assert_eq!(goes(&world, &rules, &mind), None);
        // Never lived anywhere: no trial.
        assert_eq!(goes(&world, &rules, &Mind::new(home)), None);
    }

    #[test]
    fn the_nights_and_the_walk_count_in_the_same_fare_and_the_timid_waits() {
        let mut rules = rules();
        rules.needs.trials.home_nights_by_will = vec![(0, 3), (70, 1)];
        let world = field(256, 250, Pos::new(5, 5));
        let fed = vec![drank((0, 0), 0, 1000), picked((0, 0), 0, 1000)];
        // Alone at home every night, not at (1, 0) where it slept once,
        // fed and watered alike: (1, 0) fares better.
        let mut mind = Mind::new(Pos::new(5, 5));
        lived_at(
            &mut mind,
            (0, 0),
            3,
            &night_with(LONELY, 0, fed.clone()),
            1000,
        );
        lived_at(
            &mut mind,
            (1, 0),
            1,
            &night_with([0; SENSES], 0, fed.clone()),
            1000,
        );
        // The days lived its will asks (amended 30 November 2026: before,
        // days of surprise): one for the bold, three for the timid.
        let at = |mind: &Mind| {
            lived_best(&world, &rules, &Store::new(), mind).map(|c| place_of(c.at, 16))
        };
        mind.will = 0;
        assert_eq!(at(&mind), None, "one night: not enough");
        mind.will = 90;
        assert_eq!(at(&mind), Some((1, 0)));
        lived_at(
            &mut mind,
            (1, 0),
            2,
            &night_with([0; SENSES], 0, fed.clone()),
            1000,
        );
        mind.will = 0;
        assert_eq!(at(&mind), Some((1, 0)), "three nights");
        // The water far away: free to walk, home and water tie: no move.
        let mut mind = Mind::new(Pos::new(5, 5));
        let day = vec![picked((0, 0), 0, 1000), drank((8, 8), 0, 1000)];
        lived_at(
            &mut mind,
            (0, 0),
            3,
            &night_with(COLD, 0, day.clone()),
            1000,
        );
        assert_eq!(goes(&world, &rules, &mind), None);
        // A third of a day's food to walk there and back: the water wins
        // over the home; the grove's middle, (2, 2) of the places, nearer
        // the water and cheaper to move to, wins over the water's place.
        mind.walk_kilotile = 830;
        assert!(fare_of(&rules, &mind, (8, 8), false) > fare_of(&rules, &mind, (0, 0), false) + 10);
        assert_eq!(goes(&world, &rules, &mind).map(|g| g.0), Some((2, 2)));
    }

    #[test]
    fn a_home_trial_is_kept_by_its_grade_over_a_season_despite_worse_first_days() {
        let mut rules = rules();
        rules.needs.trials.horizon_seasons = vec![("home".to_owned(), 1)];
        assert_eq!(rules.needs.trials.days_for("home", 50), 12, "a season");
        let world = field(256, 250, Pos::new(5, 5));
        let body = &world.bodies[0];
        let side = place_side(&rules);
        // The old home (0, 0): fed and watered, lonely nights. The new one
        // (8, 8), lived since the move: fed and watered, in company.
        let fed =
            |grove: PlaceKey, water: PlaceKey| vec![picked(grove, 0, 1000), drank(water, 0, 1000)];
        let lived = |new_nights: [u64; SENSES]| {
            let mut mind = Mind::new(Pos::new(5, 5));
            lived_at(
                &mut mind,
                (0, 0),
                5,
                &night_with(LONELY, 0, fed((0, 0), (0, 0))),
                950,
            );
            lived_at(
                &mut mind,
                (8, 8),
                10,
                &night_with(new_nights, 0, fed((2, 2), (8, 8))),
                950,
            );
            let before = mind.ways;
            mind.ways.home = place_centre((8, 8), side);
            // Its first days there were worse than before: the move, the
            // settling, hungry and bare.
            mind.days = vec![
                Day {
                    hungry: true,
                    bare: true,
                    ..Day::default()
                };
                3
            ];
            let trial = Trial {
                way: Way::Home,
                before,
                started_day: 0,
                before_days: Lately {
                    kj_per_day: 5000,
                    ..Lately::default()
                },
                heard: HeardDays::default(),
                caller: None,
                problem: None,
            };
            (mind, trial)
        };
        let (mind, trial) = lived([0; SENSES]);
        let (kept, judged) = judge(&rules, 50, body, &mind, &trial);
        // The old judge would give it up; the grade keeps it.
        assert!(!judged.during.better_than(&trial.before_days));
        assert!(kept, "graded better than the old home by the margin");
        // As lonely there as at the old home: no better, given up.
        let (mind, trial) = lived(LONELY);
        assert!(!judge(&rules, 50, body, &mind, &trial).0);
    }

    #[test]
    fn a_far_barely_better_place_is_refused_while_a_near_one_is_taken() {
        let mut rules = rules();
        rules.needs.trials.home_nights_by_will = vec![(0, 1)];
        // The cycle of before the calendar v1, seasons of 12 days: the
        // margins below are read on a move repaid over 12 days.
        let mut map = Map::filled(256, 256, Terrain::Grass).with_camp(5, 5);
        for y in 0..256 {
            map.set(Pos::new(250, y), Terrain::Water);
        }
        let calendar = Calendar::new(1, 7200).unwrap().with_cycle(50, 1).unwrap();
        let mut world = World::empty(calendar, map);
        world.spawn_body(Pos::new(5, 5));
        let days = rules
            .needs
            .trials
            .move_repay_days(world.calendar().days_per_cycle());
        // Its home (0, 0) lacks a tenth of a day of company each night; a
        // place near, (1, 0), or some 200 tiles off, (12, 0), lacks none:
        // each a tenth of a day better. A day's light walks 600 tiles, a
        // day gathers a day of need.
        let with = |place: PlaceKey, lack: u64| {
            let mut mind = Mind::new(Pos::new(5, 5));
            (mind.walk_kilotile, mind.day_tiles) = (13, 600);
            mind.gathered = (1000 * 1000, 1000);
            lived_at(
                &mut mind,
                (0, 0),
                3,
                &night_with([0, 0, 0, lack], 0, vec![]),
                1000,
            );
            lived_at(
                &mut mind,
                place,
                1,
                &night_with([0; SENSES], 0, vec![]),
                1000,
            );
            mind
        };
        let cost = |mind: &Mind, place: PlaceKey| {
            move_cost(
                &world,
                &rules,
                mind,
                (mind.ways.home, place_centre(place, 16)),
            )
        };
        let (near, far_off) = (with((1, 0), 100), with((12, 0), 100));
        // Each move: the walk there, and a day of settling, over a season.
        assert!(cost(&near, (1, 0)) >= 1000 / i64::from(days));
        assert!(cost(&far_off, (12, 0)) > cost(&near, (1, 0)) + 20);
        assert!(100 - cost(&near, (1, 0)) > MARGIN_PERMILLE);
        assert!(100 - cost(&far_off, (12, 0)) <= MARGIN_PERMILLE);
        assert_eq!(goes(&world, &rules, &near).map(|g| g.0), Some((1, 0)));
        assert_eq!(goes(&world, &rules, &far_off), None, "not worth the move");
        // Clearly better, the far place repays its cost.
        let far_better = with((12, 0), 300);
        assert_eq!(
            goes(&world, &rules, &far_better).map(|g| g.0),
            Some((12, 0))
        );
        // A listener weighs the same cost from its own home.
        let called = |mind: &Mind, gain: i64| gain - cost(mind, (12, 0));
        assert!(called(&far_off, 100) <= MARGIN_PERMILLE);
    }

    #[test]
    fn old_days_fade_a_grove_and_a_place_are_apart_and_the_notes_keep_eight() {
        let mut mind = Mind::new(Pos::new(5, 5));
        // A grove and the place of the same key are two notes.
        let day = vec![drank((0, 0), 0, 1000), picked((0, 0), 0, 400)];
        lived_at(&mut mind, (0, 0), 1, &night_with(COLD, 0, day), 950);
        assert_eq!(mind.lived_places(), 2);
        let grove = *mind.lived.iter().find(|l| l.grove).unwrap();
        assert_eq!((grove.days, grove.gains), (1000, [400_000, 0, 0, 0]));
        // A place turned bad: the last nights weigh more.
        let mut turned = Mind::new(Pos::new(5, 5));
        lived_at(
            &mut turned,
            (0, 0),
            30,
            &night_with([0, 0, 0, 0], 0, vec![]),
            950,
        );
        lived_at(&mut turned, (0, 0), 30, &night_with(COLD, 0, vec![]), 950);
        let l = turned.lived[0];
        assert!(
            l.per_night(l.losses[Sense::Warmth as usize]) >= 700,
            "{l:?}"
        );
        // Not gathered there any more: its days fade away and it goes.
        lived_at(&mut mind, (0, 0), 200, &night_with(COLD, 0, vec![]), 950);
        assert!(!mind.lived.iter().any(|l| l.grove));
        // Nine groves: the least lived gives up its room.
        let mut many = Mind::new(Pos::new(5, 5));
        for k in 0..9 {
            let day = vec![picked((k, 1), 0, 100)];
            lived_at(
                &mut many,
                (0, 0),
                u32::try_from(9 - k).unwrap(),
                &night_with(COLD, 0, day),
                1000,
            );
        }
        assert_eq!(many.lived_places(), LIVED_MAX);
        assert!(
            many.lived.iter().any(|l| l.place == (8, 1)),
            "the newest is noted"
        );
        assert!(!many.lived.iter().any(|l| l.grove && l.place == (7, 1)));
    }

    #[test]
    fn a_drink_counts_the_thirst_since_the_last_and_the_walk_there_and_back_is_what_it_would_save()
    {
        let mut rules = rules();
        rules.needs.walk_j_per_m = 130;
        let (world, mut brains) = camp_of(1, &rules);
        let me = BodyId(1);
        let per_day = world.calendar().ticks_per_day();
        let now = world.tick().0;
        let side = place_side(&rules);
        let body = &world.bodies[0];
        // Out of the home's place the steps count; back in it, nought.
        let step = |to: Pos| Event::BodyMoved {
            body: me,
            to,
            at: FinePos::new(0, 0),
            remaining: 0,
        };
        let out: Vec<Event> = (0..25).map(|k| step(Pos::new(20 + k, 5))).collect();
        brains.count_gathers(&out, &world, &rules);
        assert_eq!(brains.mind(me).unwrap().from_home, 25);
        // Its last drink half a day ago: half a day's thirst, where it
        // stands; the 25 tiles there and back what living there saves.
        brains.minds.get_mut(&me).unwrap().drank_at = now - per_day / 2;
        let drink = Event::BodyDrank {
            body: me,
            at: Pos::new(6, 5),
        };
        brains.count_gathers(std::slice::from_ref(&drink), &world, &rules);
        let here = place_of(body.pos(), side);
        let saved = walk_permille(&rules, body, 50);
        // 50 m at 130 J of 10,000 kJ: 6.5 J a thousandth, 0 by default.
        assert_eq!(
            saved,
            50 * 130 * 1000 / body.condition().need_j_per_day(&rules.needs)
        );
        let mind = brains.minds.get_mut(&me).unwrap();
        // A drink at a bank (D53, amended 29 November 2026).
        let at_bank = |banks| DayAct {
            banks,
            ..drank(here, saved, 500)
        };
        assert_eq!(mind.day_places, vec![at_bank(1)]);
        // Again at once: nothing more. A day or more since: a day's.
        mind.acted_at((here, false, here), saved, [0; SENSES]);
        mind.drank_at = 0;
        brains.count_gathers(std::slice::from_ref(&drink), &world, &rules);
        let mind = brains.minds.get_mut(&me).unwrap();
        assert_eq!(mind.day_places[0].gains, [0, 1500, 0, 0]);
        assert_eq!(mind.day_places[0].banks, 2);
        // A drink from a hollow is no drink at a bank: the event that
        // follows says so.
        let from_hollow = Event::DrankFrom {
            body: me,
            hollow: ItemId(9),
            at: Pos::new(40, 25),
            ml: 500,
            carried: true,
            stale: false,
        };
        brains.count_gathers(&[drink.clone(), from_hollow], &world, &rules);
        let mind = brains.minds.get_mut(&me).unwrap();
        assert_eq!(mind.day_places[0].banks, 2);
        // The night folds the day's drinks at a bank into the trips a
        // day asks of it: two a day here; unknown before its first
        // night, and with the content's `moving.water_trips` off.
        let mut on = rules.clone();
        on.needs.moving.water_trips = true;
        assert_eq!(mind.water_trips_milli(&on), None);
        let mut days = mind.clone();
        night_of(&world, &rules, (body, 0, 0), &mut days);
        assert_eq!(days.water_trips_milli(&on), Some(2000));
        on.needs.moving.water_trips = false;
        assert_eq!(days.water_trips_milli(&on), None);
        // At most eight places a day; the night takes them, and the walk.
        for k in 0..20 {
            mind.acted_at(((k, 3), true, (k, 3)), 0, [1, 0, 0, 0]);
        }
        assert_eq!(mind.day_places.len(), LIVED_MAX);
        mind.walked_today = 1000;
        let night = night_of(&world, &rules, (body, 0, 0), mind);
        assert_eq!(night.day.len(), LIVED_MAX);
        assert_eq!(night.walk, walk_permille(&rules, body, 1000));
        assert_eq!((mind.day_places.len(), mind.walked_today), (0, 0));
    }

    #[test]
    fn with_nothing_wrong_only_the_bold_try_and_seldom() {
        let mut trials = rules().needs.trials;
        trials.try_percent_by_will = vec![(0, 0), (100, 30)];
        trials.trial_after_days = 2;
        trials.calm_try_permille_by_will = vec![(0, 0), (40, 0), (100, 20)];
        trials.try_floor_permille = 0;
        let tries = |trials: &Trials, will: u8, distress: u32| {
            let mut mind = Mind::new(Pos::new(5, 5));
            mind.will = will;
            mind.distress_days = distress;
            (0..5000)
                .filter(|&day| wants_to_try(trials, 9, (BodyId(3), day), &mind))
                .count()
        };
        // Calm: the timid never, the bold about one day in fifty.
        assert_eq!(tries(&trials, 20, 0), 0);
        let bold = tries(&trials, 100, 0);
        assert!((60..=140).contains(&bold), "{bold}");
        assert!(tries(&trials, 70, 0) < bold);
        // In distress: the distress' chance, far greater.
        assert!(tries(&trials, 100, 2) > 1000);
        // None when the content holds none.
        trials.calm_try_permille_by_will = vec![(0, 0)];
        assert_eq!(tries(&trials, 100, 0), 0);
        assert_eq!(trials.calm_try_permille(100), 0);
    }

    #[test]
    fn every_will_tries_at_least_at_the_floor_calm_or_in_distress() {
        // The project lead, 25 November 2026: 0.1 % a journée for all,
        // a will of 0 included.
        let mut trials = rules().needs.trials;
        trials.try_percent_by_will = vec![(0, 0), (100, 30)];
        trials.trial_after_days = 2;
        trials.calm_try_permille_by_will = vec![(0, 0), (40, 0), (100, 20)];
        let tries = |trials: &Trials, will: u8, distress: u32| {
            let mut mind = Mind::new(Pos::new(5, 5));
            mind.will = will;
            mind.distress_days = distress;
            (0..20_000)
                .filter(|&day| wants_to_try(trials, 9, (BodyId(3), day), &mind))
                .count()
        };
        trials.try_floor_permille = 0;
        assert_eq!((tries(&trials, 0, 0), tries(&trials, 0, 2)), (0, 0));
        let bold = tries(&trials, 100, 0);
        trials.try_floor_permille = 1;
        for (will, distress) in [(0, 0), (0, 2), (20, 0)] {
            let n = tries(&trials, will, distress);
            assert!(
                (5..=40).contains(&n),
                "will {will}, distress {distress}: {n}"
            );
        }
        assert_eq!(tries(&trials, 100, 0), bold, "above the floor, unchanged");
    }

    /// The rules of moving as a consequence (amended 24 November 2026):
    /// the fire, the decisions and the placeholders of `moving`.
    fn moving_rules() -> Content {
        let mut rules = crate::crops::tests::content();
        rules.needs.fire = Fire::placeholders();
        rules.needs.decisions = crate::content::Decisions::placeholders();
        rules.needs.moving = crate::content::Moving::placeholders();
        rules.needs.trials.home_nights_by_will = vec![(0, 3), (70, 1)];
        rules
    }

    /// A mind at home (0, 0), alone every night there, and in company
    /// one night at (1, 0), fed and watered alike: (1, 0) grades better.
    fn better_next_door() -> Mind {
        let fed = vec![drank((0, 0), 0, 1000), picked((0, 0), 0, 1000)];
        let mut mind = Mind::new(Pos::new(5, 5));
        lived_at(
            &mut mind,
            (0, 0),
            3,
            &night_with(LONELY, 0, fed.clone()),
            1000,
        );
        lived_at(&mut mind, (1, 0), 1, &night_with([0; SENSES], 0, fed), 1000);
        mind.will = 90;
        mind
    }

    /// Marks a surprise at the place (1, 0), the greatest `max` per
    /// mille.
    fn surprised_at_next_door(mind: &mut Mind, max: u64) {
        for l in mind.lived.iter_mut().filter(|l| l.place == (1, 0)) {
            l.surprise_max = max;
        }
    }

    #[test]
    fn no_move_happens_to_a_place_lived_on_fewer_days_than_its_will_asks() {
        let rules = moving_rules();
        let world = field(256, 250, Pos::new(5, 5));
        let mut mind = better_next_door();
        mind.push = 1000;
        // Better graded, pushed hard, but lived a night where the timid
        // ask three: no move (amended 30 November 2026: before, a
        // surprise was asked whatever the days).
        mind.will = 0;
        assert_eq!(
            call_move(&world, &rules, &Store::new(), (BodyId(1), 3, 0), &mut mind),
            []
        );
        assert!(mind.calling.is_none());
        // The bold ask one, no surprise there: the move is felt.
        mind.will = 90;
        let news = call_move(&world, &rules, &Store::new(), (BodyId(1), 3, 0), &mut mind);
        assert!(
            matches!(news[..], [News::MoveFelt { huge: false, .. }]),
            "{news:?}"
        );
        assert_eq!(mind.calling.map(|c| place_of(c.to, 16)), Some((1, 0)));
        // Moving off (the control, `--no-moves`): never.
        let mut off = rules.clone();
        off.needs.moving = crate::content::Moving::default();
        let mut mind = better_next_door();
        mind.push = 1000;
        surprised_at_next_door(&mut mind, 4000);
        assert_eq!(
            call_move(&world, &off, &Store::new(), (BodyId(1), 3, 0), &mut mind),
            []
        );
        // A move is never drawn as a trial (amended 24 November 2026).
        for day in 0..200 {
            let mut m = better_next_door();
            surprised_at_next_door(&mut m, 400);
            let tried = start_trial(
                &world,
                &rules,
                (&Store::default(), 7),
                BodyId(1),
                &mut m,
                (day, &mut Vec::new()),
            );
            assert!(!matches!(tried, Some(News::Trying { way: Way::Home, .. })));
        }
    }

    #[test]
    fn a_surprise_without_push_is_told_but_nobody_moves() {
        let rules = moving_rules();
        let world = field(256, 250, Pos::new(5, 5));
        let mut mind = better_next_door();
        surprised_at_next_door(&mut mind, 400);
        // Not pushed: a story for the fire, no call.
        mind.push = 99;
        assert_eq!(
            call_move(&world, &rules, &Store::new(), (BodyId(1), 3, 0), &mut mind),
            []
        );
        assert!(mind.calling.is_none());
        // Pushed by a tenth of a day: it calls.
        mind.push = 100;
        assert_ne!(
            call_move(&world, &rules, &Store::new(), (BodyId(1), 3, 0), &mut mind),
            []
        );
        assert!(mind.calling.is_some());
    }

    #[test]
    fn a_huge_surprise_moves_anyway() {
        let rules = moving_rules();
        let world = field(256, 250, Pos::new(5, 5));
        let mut mind = better_next_door();
        mind.push = 0;
        // Four times the threshold: a day of need more, without a push.
        surprised_at_next_door(&mut mind, 999);
        assert_eq!(
            call_move(&world, &rules, &Store::new(), (BodyId(1), 3, 0), &mut mind),
            []
        );
        surprised_at_next_door(&mut mind, 1000);
        let news = call_move(&world, &rules, &Store::new(), (BodyId(1), 3, 0), &mut mind);
        assert!(
            matches!(
                news[..],
                [News::MoveFelt {
                    huge: true,
                    push: 0,
                    ..
                }]
            ),
            "{news:?}"
        );
        // With no fire to call it at, it goes at once, its trial begun.
        let mut alone = rules.clone();
        alone.needs.fire = Fire::default();
        let mut mind = better_next_door();
        surprised_at_next_door(&mut mind, 1000);
        let news = call_move(&world, &alone, &Store::new(), (BodyId(1), 3, 0), &mut mind);
        assert!(matches!(
            news[..],
            [News::MoveFelt { .. }, News::Trying { way: Way::Home, .. }]
        ));
        assert_eq!(place_of(mind.ways.home, 16), (1, 0));
        assert!(mind.trial.is_some());
    }

    /// Each of `days` (id, near, gathered, at the grove (0, 0) standing at
    /// the place (2, 2)) as its yesterday, the day `day`.
    fn yesterdays(brains: &mut Brains, day: u32, days: &[(u32, bool, u64)]) {
        for &(id, near, gathered) in days {
            brains.minds.get_mut(&BodyId(id)).unwrap().yesterday = Some(Yesterday {
                day,
                gathered,
                grove: (gathered > 0).then_some(((0, 0), gathered, (2, 2), 0)),
                near,
            });
        }
    }

    #[test]
    fn a_surprise_is_against_the_stayers_of_the_same_day_and_a_spouse_only_hears_it() {
        let rules = moving_rules();
        let (mut world, mut brains) = camp_of(4, &rules);
        wed(&mut world, BodyId(1), BodyId(2));
        let present: Vec<BodyId> = (1..=4).map(BodyId).collect();
        let day = u32::try_from(today(&world)).unwrap() - 1;
        let camp = Pos::new(5, 5);
        // 1 gathered away 1.2 days of need; 2 and 3 near home half a day
        // each; 4 near home, nothing: it tells nothing of near home.
        yesterdays(
            &mut brains,
            day,
            &[
                (1, false, 1200),
                (2, true, 500),
                (3, true, 500),
                (4, true, 0),
            ],
        );
        brains.fire_surprise(&world, &rules, (camp, day, 0), &present);
        let news = brains.news();
        assert!(
            news.iter().any(|n| matches!(
                n,
                News::Surprised {
                    body: BodyId(1),
                    gain: 700,
                    stayers: 2,
                    spouse: Some(BodyId(2)),
                    ..
                }
            )),
            "{news:?}"
        );
        let note = |brains: &Brains, id: u32| {
            brains.minds[&BodyId(id)]
                .lived
                .iter()
                .find(|l| l.grove && l.place == (0, 0))
                .copied()
                .unwrap_or_default()
        };
        assert_eq!(note(&brains, 1).surprise_max, 700);
        // The spouse hears it as any listener (no telepathy, amended 1
        // December 2026): a tale is not a day lived.
        assert_eq!(note(&brains, 2).lived(), 0, "a spouse's tale is not lived");
        assert_eq!(note(&brains, 3).lived(), 0, "a tale is not a day lived");
        // Clearly more, not a little more: under the threshold, nothing.
        let (world, mut brains) = camp_of(4, &rules);
        yesterdays(
            &mut brains,
            day,
            &[(1, false, 749), (2, true, 500), (3, true, 500)],
        );
        brains.fire_surprise(&world, &rules, (camp, day, 0), &present);
        assert!(
            !brains
                .news()
                .iter()
                .any(|n| matches!(n, News::Surprised { .. }))
        );
        // No stayer that day and no usual days of its own: no yardstick, no
        // surprise.
        let (world, mut brains) = camp_of(4, &rules);
        yesterdays(&mut brains, day, &[(1, false, 5000), (2, false, 100)]);
        brains.fire_surprise(&world, &rules, (camp, day, 0), &present);
        assert!(
            !brains
                .news()
                .iter()
                .any(|n| matches!(n, News::Surprised { .. }))
        );
        // No stayer that day: its own usual days of the season are the
        // yardstick (amended 25 November 2026).
        let (world, mut brains) = camp_of(4, &rules);
        yesterdays(&mut brains, day, &[(1, false, 1000), (2, false, 100)]);
        let season = usize::from(season_of_day(&world, u64::from(day)).min(3));
        brains.minds.get_mut(&BodyId(1)).unwrap().usual[season].add(&Usual {
            gathered: 400,
            ..Usual::default()
        });
        brains.fire_surprise(&world, &rules, (camp, day, 0), &present);
        let news = brains.news();
        assert!(
            news.iter().any(|n| matches!(
                n,
                News::Surprised {
                    body: BodyId(1),
                    gain: 600,
                    stayers: 0,
                    stayers_gathered: 400,
                    ..
                }
            )),
            "{news:?}"
        );
        assert!(
            !news.iter().any(|n| matches!(
                n,
                News::Surprised {
                    body: BodyId(2),
                    ..
                }
            )),
            "no usual days of its own"
        );
    }

    #[test]
    fn a_listener_goes_and_sees_then_decides_from_its_own_day() {
        let mut rules = moving_rules();
        // Everyone who believes it goes: the test reads the gesture.
        rules.needs.moving.see_percent_by_will = vec![(0, 100), (100, 100)];
        let (world, mut brains) = camp_of(5, &rules);
        let present: Vec<BodyId> = (1..=5).map(BodyId).collect();
        let day = u32::try_from(today(&world)).unwrap() - 1;
        let camp = Pos::new(5, 5);
        let kind = brains.food.numbers["bramble"];
        for id in [3, 5] {
            saw_place(&world, &rules, &mut brains, BodyId(id), (2, 2), kind, 5);
        }
        // 5 lived at that grove itself: it trusts its own notes.
        brains.minds.get_mut(&BodyId(5)).unwrap().lived.push(Lived {
            place: (0, 0),
            grove: true,
            days: 1000,
            ..Lived::default()
        });
        for mind in brains.minds.values_mut() {
            mind.ways.home = camp;
            mind.home_at_dusk = camp;
        }
        yesterdays(
            &mut brains,
            day,
            &[
                (1, false, 1500),
                (2, true, 400),
                (3, true, 400),
                (4, true, 400),
                (5, true, 400),
            ],
        );
        brains.fire_surprise(&world, &rules, (camp, day, 0), &present);
        let news = brains.news();
        let saw: Vec<BodyId> = news
            .iter()
            .filter_map(|n| match n {
                News::GoSee {
                    body,
                    from: BodyId(1),
                    place: (2, 2),
                    ..
                } => Some(*body),
                _ => None,
            })
            .collect();
        assert!(saw.contains(&BodyId(3)), "{news:?}");
        assert!(!saw.contains(&BodyId(5)), "its own notes, not the tale");
        assert!(!saw.contains(&BodyId(1)));
        // The tale moves nobody: no candidate from it.
        assert!(
            brains.minds[&BodyId(3)]
                .lived
                .iter()
                .all(|l| l.surprise_max == 0)
        );
        // At the fire it says it goes there, alone: a day of gathering.
        brains.fire_decide(&world, &rules, (camp, day, 0), &present, true);
        assert_eq!(act_of(&brains, BodyId(3)), (Act::Alone, Some((2, 2)), None));
        // Its own day there, clearly better than the stayers': its own
        // surprise, in its own notes.
        let next = day + 1;
        yesterdays(
            &mut brains,
            next,
            &[(3, false, 1500), (2, true, 400), (4, true, 400)],
        );
        brains.fire_surprise(&world, &rules, (camp, next, 0), &present);
        assert!(
            brains.minds[&BodyId(3)]
                .lived
                .iter()
                .any(|l| l.grove && l.surprise_max > 0)
        );
        // Its own day there no better: nothing.
        let (world, mut brains) = camp_of(5, &rules);
        yesterdays(
            &mut brains,
            next,
            &[(3, false, 500), (2, true, 400), (4, true, 400)],
        );
        brains.fire_surprise(&world, &rules, (camp, next, 0), &present);
        assert!(
            brains.minds[&BodyId(3)]
                .lived
                .iter()
                .all(|l| l.surprise_max == 0)
        );
    }

    #[test]
    fn a_home_is_judged_winter_against_winter() {
        let rules = moving_rules();
        // The old home (0, 0): rich in summer (season 1) from its grove
        // (0, 0), poor in winter (3). The new home (8, 8), lived in winter,
        // its grove (2, 2) giving twice the old winter's.
        let (old, new) = ((0, 0), (8, 8));
        let notes = |old_winter: bool| {
            let mut mind = Mind::new(place_centre(new, 16));
            mind.walk_kilotile = 1000;
            let at_old = |food| vec![picked((0, 0), 0, food), drank(old, 0, 1000)];
            for _ in 0..5 {
                mind.note_night(
                    old,
                    &night_with([0; SENSES], 0, at_old(2000)),
                    1000,
                    (1, 16),
                );
                if old_winter {
                    mind.note_night(old, &night_with([0; SENSES], 0, at_old(300)), 1000, (3, 16));
                }
                let at_new = vec![picked((2, 2), 0, 600), drank(new, 0, 1000)];
                mind.note_night(new, &night_with([0; SENSES], 0, at_new), 1000, (3, 16));
            }
            let mut before = mind.ways;
            before.home = place_centre(old, 16);
            let trial = Trial {
                way: Way::Home,
                before,
                started_day: 0,
                before_days: Lately::default(),
                heard: HeardDays::default(),
                caller: None,
                problem: None,
            };
            (mind, trial)
        };
        // Last winter at the old home is in its notes: winter against
        // winter, the new home is better.
        let (mind, trial) = notes(true);
        let (was, is) = home_grades(&rules, &mind, &trial, 0).unwrap();
        assert!(is - was > MARGIN_PERMILLE, "{was} {is}");
        assert!(judge(&rules, 50, &world_body(), &mind, &trial).0);
        // Against the old home's summer it would have lost.
        let (mind, trial) = notes(false);
        let (was, is) = home_grades(&rules, &mind, &trial, 0).unwrap();
        assert!(is < was, "{was} {is}");
    }

    fn world_body() -> Body {
        field(256, 250, Pos::new(5, 5)).bodies[0].clone()
    }

    #[test]
    fn the_push_is_its_recent_days_against_its_usual_days_of_the_season() {
        let walk = Walk {
            kilotile: 1000,
            day_tiles: 0,
            day_worth: 0,
            water_trips: None,
            food_cap: None,
        };
        let day = |gathered, tiles, drink, nights| Usual {
            gathered,
            tiles,
            drink,
            nights,
            weight: 0,
        };
        let sum = |days: &[Usual]| {
            let mut u = Usual::default();
            for d in days {
                u.add(d);
            }
            u
        };
        let usual = sum(&[day(1000, 400, 50, 0); 4]);
        assert_eq!(
            push_of(&sum(&[day(1000, 400, 50, 0)]), &usual, walk),
            0,
            "as usual"
        );
        assert_eq!(
            push_of(&sum(&[day(1000, 400, 50, 0)]), &Usual::default(), walk),
            0,
            "no usual yet"
        );
        // Twice the walk for the same harvest: 400 tiles more.
        assert_eq!(push_of(&sum(&[day(1000, 800, 50, 0)]), &usual, walk), 400);
        // 100 tiles farther to drink, there and back.
        assert_eq!(push_of(&sum(&[day(1000, 400, 150, 0)]), &usual, walk), 200);
        // Hungrier nights.
        assert_eq!(push_of(&sum(&[day(1000, 400, 50, 300)]), &usual, walk), 300);
        // Better than usual: no push, never under nothing.
        assert_eq!(push_of(&sum(&[day(2000, 200, 0, 0)]), &usual, walk), 0);
    }

    #[test]
    fn an_empty_visit_counts_a_day_of_nothing_and_opens_no_note() {
        let mut mind = Mind::new(Pos::new(5, 5));
        lived_at(
            &mut mind,
            (0, 0),
            1,
            &night_with([0; SENSES], 0, vec![picked((1, 1), 0, 1000)]),
            1000,
        );
        let grove = |mind: &Mind| {
            *mind
                .lived
                .iter()
                .find(|l| l.grove && l.place == (1, 1))
                .unwrap()
        };
        assert_eq!(grove(&mind).per_day(grove(&mind).gains[0]), 1000);
        // Back there, nothing found: half a day a day.
        lived_at(
            &mut mind,
            (0, 0),
            1,
            &night_with([0; SENSES], 0, vec![picked((1, 1), 0, 0)]),
            1000,
        );
        assert_eq!(grove(&mind).per_day(grove(&mind).gains[0]), 500);
        // Nothing found at a grove it never noted: no note opened.
        lived_at(
            &mut mind,
            (0, 0),
            1,
            &night_with([0; SENSES], 0, vec![picked((3, 3), 0, 0)]),
            1000,
        );
        assert!(mind.lived.iter().all(|l| l.place != (3, 3)));
        // A note waits for its season: winter's do not fade in summer.
        mind.note_night((0, 0), &night_with([0; SENSES], 0, vec![]), 500, (3, 16));
        assert_eq!(grove(&mind).days, 2000, "season 0's notes kept");
        assert_eq!(mind.lived_places(), 2);
    }

    #[test]
    fn a_new_home_keeps_its_room_among_old_notes_of_other_seasons() {
        // Eight places lived long in spring (season 0), notes that do not
        // fade in summer.
        let mut mind = Mind::new(place_centre((20, 20), 16));
        for k in 0..8 {
            lived_at(
                &mut mind,
                (k, 0),
                10,
                &night_with([0; SENSES], 0, vec![]),
                1000,
            );
        }
        // Summer at the new home (20, 20), a new grove each day: the home
        // is never pushed out, the least lived of this season goes first.
        for k in 0..5 {
            let day = vec![picked((10 + k, 10), 0, 500)];
            mind.note_night((20, 20), &night_with([0; SENSES], 0, day), 950, (1, 16));
        }
        assert_eq!(mind.lived_places(), LIVED_MAX);
        let home: u64 = mind
            .lived
            .iter()
            .filter(|l| !l.grove && l.place == (20, 20))
            .map(|l| l.nights)
            .sum();
        assert!(home >= 4000, "{home}");
    }

    #[test]
    fn a_listener_who_lived_there_weighs_a_call_by_its_own_notes() {
        let rules = moving_rules();
        let mind = better_next_door();
        let to = place_centre((1, 0), 16);
        let own = own_gain(&rules, &mind, to).unwrap();
        assert!(own > MARGIN_PERMILLE, "{own}");
        assert_eq!(own_gain(&rules, &mind, place_centre((9, 9), 16)), None);
    }

    // No telepathy (29 November 2026): a body knows what it sees, what it
    // remembers and what it is told, nothing else.

    /// A passable tile out of the sight of who stands at `at`.
    fn out_of_sight(world: &World, rules: &Content, at: Pos) -> Pos {
        let sight = sight_at(world, rules, at);
        (1..200)
            .flat_map(|k| {
                [
                    Pos::new(at.x + sight + k, at.y),
                    Pos::new(at.x - sight - k, at.y),
                ]
            })
            .find(|&q| world.map().is_passable(q) && sight_at(world, rules, q) < far_tiles(q, at))
            .expect("a tile out of sight")
    }

    fn far_tiles(a: Pos, b: Pos) -> i32 {
        (a.x - b.x).abs().max((a.y - b.y).abs())
    }

    /// A group of `lead` and `member` at `p` today, both arrived, the
    /// member joined.
    fn group_today(
        world: &World,
        brains: &mut Brains,
        (lead, member): (BodyId, BodyId),
        p: PlaceKey,
    ) {
        let day32 = u32::try_from(today(world)).unwrap();
        let plan = |act| Plan {
            day: day32,
            act,
            place: Some(p),
            leader: Some(lead),
            octant: 0,
            legs: 0,
            done: false,
            asked: None,
            moving: false,
        };
        brains.minds.get_mut(&member).unwrap().plan = Some(plan(Act::Joined));
        brains.minds.get_mut(&lead).unwrap().plan = Some(plan(Act::Called));
        brains.groups.insert(
            lead,
            Group {
                day: day32,
                called: p,
                place: p,
                members: vec![lead, member],
                taken: BTreeMap::new(),
                full: BTreeSet::new(),
                followed: BTreeSet::new(),
                left: BTreeSet::new(),
                home_full: BTreeSet::new(),
                busy: BTreeSet::new(),
                corpse: None,
                arrived: BTreeMap::from([(lead, 0), (member, 0)]),
                dawn: 0,
                home: false,
                ended: None,
                held: false,
                waited: 0,
                started: true,
                waited_for: BTreeSet::new(),
                moves: None,
            },
        );
    }

    /// `id`'s group turn where it stands.
    fn turn_of(
        world: &World,
        rules: &Content,
        brains: &mut Brains,
        id: BodyId,
        full: bool,
    ) -> Turn {
        let here = world.body(id).unwrap().pos();
        let mut mind = brains.minds.remove(&id).unwrap();
        let turn = group_turn(
            world,
            rules,
            &mut brains.groups,
            (id, here),
            &mut mind,
            full,
            world.tick().0,
        );
        brains.minds.insert(id, mind);
        turn
    }

    #[test]
    fn a_member_out_of_its_callers_sight_does_not_know_the_call_home() {
        let (mut world, rules, mut brains, _, camp) = deciding(2);
        let (lead, member) = (BodyId(1), BodyId(2));
        let p = place_of(camp, place_side(&rules));
        group_today(&world, &mut brains, (lead, member), p);
        brains.groups.get_mut(&lead).unwrap().home = true;
        let at = world.body(lead).unwrap().pos();
        let away = out_of_sight(&world, &rules, at);
        world.teleport(member, away, &rules, &mut Vec::new());
        assert!(
            matches!(
                turn_of(&world, &rules, &mut brains, member, false),
                Turn::Go
            ),
            "out of sight it goes on as it last saw"
        );
        assert!(!brains.minds[&member].plan.unwrap().done);
        // Its caller in sight: it sees it go home.
        world.teleport(member, Pos::new(at.x + 1, at.y), &rules, &mut Vec::new());
        assert!(!matches!(
            turn_of(&world, &rules, &mut brains, member, false),
            Turn::Go
        ));
        assert!(brains.minds[&member].plan.unwrap().done);
    }

    #[test]
    fn a_caller_counts_full_only_the_members_it_sees() {
        let (mut world, rules, mut brains, _, camp) = deciding(2);
        let (lead, member) = (BodyId(1), BodyId(2));
        let p = place_of(camp, place_side(&rules));
        group_today(&world, &mut brains, (lead, member), p);
        // The member full, out of its caller's sight.
        brains.groups.get_mut(&lead).unwrap().full.insert(member);
        let at = world.body(lead).unwrap().pos();
        let away = out_of_sight(&world, &rules, at);
        world.teleport(member, away, &rules, &mut Vec::new());
        assert!(matches!(
            turn_of(&world, &rules, &mut brains, lead, false),
            Turn::Go
        ));
        assert!(
            !brains.groups[&lead].home,
            "it does not know the member is full"
        );
        // Laden by it: it sees it, and calls the group home.
        world.teleport(member, Pos::new(at.x + 1, at.y), &rules, &mut Vec::new());
        let _ = turn_of(&world, &rules, &mut brains, lead, false);
        assert!(brains.groups[&lead].home);
    }

    #[test]
    fn a_member_out_of_sight_is_on_the_way_until_it_stands_at_the_place() {
        let (world, rules, mut brains, _, camp) = deciding(2);
        let (lead, member) = (BodyId(1), BodyId(2));
        let p = place_of(camp, place_side(&rules));
        group_today(&world, &mut brains, (lead, member), p);
        let g = brains.groups.get_mut(&lead).unwrap();
        g.arrived.remove(&member);
        // Its caller there and calling home, unseen: the member still goes.
        g.home = true;
        assert!(on_the_way(
            &world,
            &brains.groups,
            member,
            &brains.minds[&member]
        ));
        assert!(!on_the_way(
            &world,
            &brains.groups,
            lead,
            &brains.minds[&lead]
        ));
        brains
            .groups
            .get_mut(&lead)
            .unwrap()
            .arrived
            .insert(member, 0);
        assert!(!on_the_way(
            &world,
            &brains.groups,
            member,
            &brains.minds[&member]
        ));
    }

    #[test]
    fn at_nightfall_the_caller_judges_only_the_members_it_sees() {
        let (mut world, rules, mut brains, p, _) = reviewing();
        let (member, lead) = (BodyId(1), BodyId(3));
        group_today(&world, &mut brains, (lead, member), p);
        brains
            .groups
            .get_mut(&lead)
            .unwrap()
            .waited_for
            .insert(member);
        let day = today(&world);
        let at = world.body(lead).unwrap().pos();
        let away = out_of_sight(&world, &rules, at);
        world.teleport(member, away, &rules, &mut Vec::new());
        let mut out = brains.clone();
        out.review_day(&world, &rules, day, &[]);
        assert!(out.minds[&lead].companions.is_empty(), "unseen, not judged");
        assert_eq!(out.accounts, [(lead, vec![member], (0, 0, 0))]);
        // Back by its caller at nightfall: seen, it is judged.
        world.teleport(member, Pos::new(at.x + 1, at.y), &rules, &mut Vec::new());
        brains.review_day(&world, &rules, day, &[]);
        assert_eq!(brains.minds[&lead].companions.len(), 1);
        assert_eq!(brains.accounts, [(lead, vec![member], (1, 0, 1))]);
    }

    #[test]
    fn a_newborn_is_given_no_water_and_lives_at_its_mothers_home() {
        // Its mother lives by the river at (150, 150), far from the first
        // camp at (5, 5); the river runs down column 100.
        let mut world = field(200, 100, Pos::new(150, 150));
        let rules = rules();
        let mut brains = Brains::new(7);
        brains.adopt_at(&world, &rules, BodyId(1), Pos::new(150, 150));
        assert_eq!(brains.mind(BodyId(1)).unwrap().drinking_places().count(), 1);
        let born = world.spawn_body(Pos::new(150, 150));
        brains.adopt_born(&world, &rules, born, BodyId(1));
        let mind = brains.mind(born).unwrap();
        assert_eq!(mind.home(), Pos::new(150, 150), "its mother's home");
        assert_eq!(mind.drinking_places().count(), 0, "nothing given at birth");
        // Carried to the bank, it sees the water there.
        world.teleport(born, Pos::new(102, 150), &rules, &mut Vec::new());
        let mut mind = brains.minds.remove(&born).unwrap();
        let mut land = Land {
            groups: &mut brains.groups,
            bearers: &mut brains.bearers,
            shores: &mut brains.shores,
            food: &mut brains.food,
            memory: &mut brains.memory,
            news: &mut Vec::new(),
            reserves: &mut pooling::Reserves::default(),
        };
        look(
            &world,
            &rules,
            born,
            Pos::new(102, 150),
            &mut mind,
            &mut land,
        );
        assert!(mind.drinking_places().count() > 0, "seen, known");
    }

    #[test]
    fn a_tellers_credit_rests_on_what_the_listener_saw_of_it_never_its_will() {
        let rules = {
            let mut r = rules();
            r.needs.reputation = crate::content::Reputation::placeholders();
            r
        };
        let rep = &rules.needs.reputation;
        let (me, teller) = (BodyId(1), BodyId(2));
        let mut memory = Store::new();
        let mut mind = Mind::new(Pos::new(5, 5));
        assert_eq!(mind.standing_of(&memory, rep, teller, 3), 0, "a stranger");
        mind.believe(
            (me, me),
            (activity_index("gather"), teller),
            40,
            (&mut memory, rep, 3),
        );
        let standing = mind.standing_of(&memory, rep, teller, 3);
        assert!(standing > 0, "seen back fed");
        let credit = |s| memory::credit(7, (me, 20), (teller, s), 3, 3);
        assert!(credit(standing) > credit(0));
    }

    #[test]
    fn a_move_callers_trust_rests_on_what_the_listener_saw_of_it() {
        // No telepathy (amended 1 December 2026): a listener trusts a
        // caller by its standing with it, never by the caller's will.
        let rules = {
            let mut r = rules();
            r.needs.reputation = crate::content::Reputation::placeholders();
            r
        };
        let rep = &rules.needs.reputation;
        let mut world = field(64, 60, Pos::new(5, 5));
        let year = u64::from(world.calendar().days_per_age_year());
        let (me, caller) = (BodyId(1), world.spawn_body(Pos::new(6, 5)));
        world.set_birth(me, 30 * year, crate::content::Sex::Female);
        world.set_birth(caller, 30 * year, crate::content::Sex::Male);
        let mut memory = Store::new();
        let mut mind = Mind::new(Pos::new(5, 5));
        let present = [me, caller];
        let trust = |memory: &Store, mind: &Mind| {
            weigh_move(
                &world,
                &rules,
                (memory, 7, 3),
                (me, mind),
                (caller, 500, Pos::new(40, 40)),
                (&present, &|b| b == caller, 0),
            )
            .unwrap()
            .trust
        };
        let stranger = trust(&memory, &mind);
        mind.believe(
            (me, me),
            (activity_index("gather"), caller),
            40,
            (&mut memory, rep, 3),
        );
        assert!(
            mind.standing_of(&memory, rep, caller, 3) > 0,
            "seen back fed"
        );
        assert!(trust(&memory, &mind) > stranger, "trusted by what it saw");
    }

    #[test]
    fn the_seasons_it_knows_are_those_it_saw_or_was_told() {
        // No telepathy (amended 1 December 2026): a kind's season is what
        // the body last saw a plant of it bear, or was last told; never
        // the calendar.
        let (world, rules, brains, bramble, _) = deciding(1);
        let mut food = brains.food.clone();
        food.refresh(&world, &rules);
        let ripe = food.now(bramble);
        assert!(ripe.is_some(), "the bramble is ripe");
        let mut mind = Mind::new(Pos::new(5, 5));
        assert!(ripe_known(&mind), "knowing none, nothing tells it to wait");
        mind.places.insert((0, 0), place_with(&food, bramble, 4));
        assert!(
            mind.places[&(0, 0)].bearing(&mind.seasons).is_none(),
            "a place in its notes, the season of its kind never seen"
        );
        // Seen bearing nothing: out of season, though it bears.
        mind.seasons.learn(bramble, None, 3, false);
        assert!(!ripe_known(&mind), "what it knows is out of season");
        assert!(mind.places[&(0, 0)].bearing(&mind.seasons).is_none());
        // Told it bears, on a day before it looked: still what it saw.
        mind.seasons.learn(bramble, ripe, 2, true);
        assert!(!ripe_known(&mind));
        // Seen bearing since: a crop came on.
        let comings = mind.seasons.comings;
        mind.seasons.learn(bramble, ripe, 4, false);
        assert!(ripe_known(&mind));
        assert!(mind.places[&(0, 0)].bearing(&mind.seasons).is_some());
        assert_eq!(mind.seasons.comings, comings + 1);
    }

    #[test]
    fn no_line_of_the_brain_reads_another_minds_will_or_names_a_suspect() {
        let sources = [
            include_str!("brain.rs"),
            include_str!("brain/learning.rs"),
            include_str!("brain/acting.rs"),
            include_str!("brain/search.rs"),
            include_str!("memory.rs"),
        ];
        // Spelt in pieces, so that this test does not name them itself.
        let hidden = [
            concat!("gone", "_wills"),
            concat!("teller_will", ")"),
            concat!("caller", "_will"),
            concat!("tm.", "will"),
            concat!("Clue::Camp(t.", "from)"),
            concat!("CampAge(t.", "from_age)"),
        ];
        for source in sources {
            let code = source.split("\n#[cfg(test)]\nmod tests").next().unwrap();
            for word in hidden {
                assert!(!code.contains(word), "the brain reads {word}");
            }
        }
    }

    #[test]
    fn a_bush_with_a_mate_at_it_is_left_for_later_never_spent() {
        // 30 November 2026: every bush taken by a mate read as nothing in
        // season, and the place was spent for the crop's year.
        let (world, rules, id, mut brains) = by_a_ripe_bramble(0);
        let here = world.body(id).unwrap().pos();
        let key = place_of(here, place_side(&rules));
        let food = food_now(&world, &rules);
        let bramble = food.numbers["bramble"];
        let year = food.now(bramble).unwrap().year;
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.places.insert(key, place_with(&food, bramble, 1));
        // A mate at each bush of the place, one after the other.
        let mut taken = Vec::new();
        while let Some((target, _)) = pick_in_place(
            &world,
            &rules,
            &food,
            &mut brains.bearers,
            mind,
            &taken,
            key,
            here,
            0,
        ) {
            taken.push(target.aim.key);
            assert!(taken.len() < 1000);
        }
        assert!(!taken.is_empty(), "a bush to share");
        let place = &mind.places[&key];
        assert!(!place.is_spent(bramble, year), "never spent for the year");
        assert_eq!(
            place.not_before,
            Some(RETRY_HOURS * hour(&world)),
            "left for later"
        );
        assert_eq!(mind.bare_today, 0, "not found bare");
    }

    #[test]
    fn the_caller_waits_for_a_member_it_sees_busy_as_for_a_sleeper() {
        let (world, rules, mut brains, _, camp) = deciding(2);
        let (lead, member) = (BodyId(1), BodyId(2));
        let p = place_of(camp, place_side(&rules));
        group_today(&world, &mut brains, (lead, member), p);
        let g = brains.groups.get_mut(&lead).unwrap();
        (g.started, g.arrived) = (false, BTreeMap::new());
        let lead_body = world.body(lead).unwrap();
        assert!(!members_away(
            &world,
            &rules,
            &brains.groups[&lead],
            lead_body
        ));
        // The member drinks by it: busy, it is not ready.
        let at = world.body(member).unwrap().pos();
        let drink = Decision {
            intention: Intention::Drink { body: member, at },
            why: Why::Thirst,
        };
        let mind = brains.minds[&member].clone();
        note_busy(&world, &mut brains.groups, member, &mind, Some(&drink));
        assert!(members_away(
            &world,
            &rules,
            &brains.groups[&lead],
            lead_body
        ));
        // Its drink done, it stands free: ready.
        note_busy(&world, &mut brains.groups, member, &mind, None);
        assert!(!members_away(
            &world,
            &rules,
            &brains.groups[&lead],
            lead_body
        ));
    }

    #[test]
    fn a_member_follows_its_caller_as_long_as_it_sees_it_walking() {
        let (mut world, rules, mut brains, bramble, camp) = deciding(2);
        let side = place_side(&rules);
        let here = place_of(camp, side);
        let p = (here.0 + 3, here.1);
        let food = brains.food.clone();
        for mind in brains.minds.values_mut() {
            mind.places.insert(p, place_with(&food, bramble, 4));
        }
        brains.minds.get_mut(&BodyId(1)).unwrap().will = 50;
        let mut rules = rules;
        rules.needs.decisions.look_percent_by_will = vec![(0, 0)];
        decide_evening(&world, &rules, &mut brains, camp, &[BodyId(1), BodyId(2)]);
        let decide_now = |world: &World, brains: &mut Brains, id: BodyId| {
            let mut mind = brains.minds.remove(&id).unwrap();
            let mut news = Vec::new();
            let mut land = Land {
                groups: &mut brains.groups,
                bearers: &mut brains.bearers,
                shores: &mut brains.shores,
                food: &mut brains.food,
                memory: &mut brains.memory,
                news: &mut news,
                reserves: &mut pooling::Reserves::default(),
            };
            let decision = decide(world, &rules, &mut land, id, &mut mind, 7);
            brains.minds.insert(id, mind);
            decision
        };
        let lead = decide_now(&world, &mut brains, BodyId(1)).expect("it goes");
        world.queue(lead.intention);
        let mut events = Vec::new();
        world.advance(2, &rules, &mut events);
        assert!(world.body(BodyId(1)).unwrap().is_walking());
        // The member some thirty tiles off, beyond FOLLOW_TILES, in sight.
        let at = world.body(BodyId(1)).unwrap().pos();
        let sight = sight_at(&world, &rules, at);
        let off = (20..sight)
            .map(|k| Pos::new(at.x - k, at.y))
            .find(|&q| {
                world.map().is_passable(q)
                    && far_tiles(q, at) > crate::FOLLOW_TILES
                    && far_tiles(q, at) < sight_at(&world, &rules, q)
            })
            .expect("a tile in sight beyond reach");
        world.teleport(BodyId(2), off, &rules, &mut events);
        let walk = decide_now(&world, &mut brains, BodyId(2)).expect("it goes");
        assert!(
            matches!(
                walk.intention,
                Intention::Follow { leader: BodyId(1), target, .. } if target == at
            ),
            "it walks to where it sees its caller: {walk:?}"
        );
        assert!(
            !brains.groups[&BodyId(1)].followed.contains(&BodyId(2)),
            "not yet on its way"
        );
    }

    #[test]
    fn a_member_gone_home_full_alone_is_counted_apart_from_one_lost() {
        let (mut world, rules, mut brains, _, camp) = deciding(2);
        let (lead, member) = (BodyId(1), BodyId(2));
        let p = place_of(camp, place_side(&rules));
        group_today(&world, &mut brains, (lead, member), p);
        let at = world.body(lead).unwrap().pos();
        let away = out_of_sight(&world, &rules, at);
        world.teleport(member, away, &rules, &mut Vec::new());
        assert!(matches!(
            turn_of(&world, &rules, &mut brains, member, true),
            Turn::Home
        ));
        let g = &brains.groups[&lead];
        assert!(g.left.contains(&member) && g.home_full.contains(&member));
        let News::GroupEnded {
            left,
            left_home_full,
            ..
        } = g.ended_news(lead, 0, 0)
        else {
            panic!("the group's end");
        };
        assert_eq!((left, left_home_full), (1, 1));
    }

    #[test]
    fn a_caller_waits_for_a_member_it_sees_walking_behind_even_one_that_left() {
        let (mut world, rules, mut brains, _, camp) = deciding(2);
        let (lead, member) = (BodyId(1), BodyId(2));
        let p = place_of(camp, place_side(&rules));
        group_today(&world, &mut brains, (lead, member), p);
        let at = world.body(lead).unwrap().pos();
        let reach = i32::try_from(rules.needs.decisions.behind_tiles).unwrap();
        let back = (reach + 4..reach + 30)
            .flat_map(|k| {
                [
                    Pos::new(at.x - k, at.y),
                    Pos::new(at.x + k, at.y),
                    Pos::new(at.x, at.y + k),
                    Pos::new(at.x, at.y - k),
                ]
            })
            .find(|&q| {
                world.map().is_passable(q) && far_tiles(q, at) < sight_at(&world, &rules, at)
            })
            .expect("a tile behind in sight");
        let mut events = Vec::new();
        world.teleport(member, back, &rules, &mut events);
        world.queue(Intention::MoveTo {
            body: member,
            target: at,
        });
        world.advance(1, &rules, &mut events);
        assert!(world.body(member).unwrap().is_walking());
        let g = brains.groups.get_mut(&lead).unwrap();
        g.arrived.remove(&member);
        // It left the group out of its caller's sight: the caller does not
        // know it.
        g.left.insert(member);
        let g = &brains.groups[&lead];
        assert_eq!(
            behind_of(&world, &rules, g, world.body(lead).unwrap()),
            vec![member]
        );
    }

    #[test]
    fn a_member_seeing_its_callers_corpse_ends_its_group() {
        let (mut world, rules, mut brains, _, camp) = deciding(2);
        let (lead, member) = (BodyId(1), BodyId(2));
        let p = place_of(camp, place_side(&rules));
        group_today(&world, &mut brains, (lead, member), p);
        let at = world.body(lead).unwrap().pos();
        let away = out_of_sight(&world, &rules, at);
        world.teleport(member, away, &rules, &mut Vec::new());
        let mut events = Vec::new();
        world.die(lead, crate::Death::Dehydrated, &rules, &mut events);
        brains.search_events(&events, &rules);
        assert!(brains.groups[&lead].corpse.is_some());
        assert!(
            matches!(
                turn_of(&world, &rules, &mut brains, member, false),
                Turn::Go
            ),
            "out of sight, it goes on"
        );
        assert!(!brains.minds[&member].plan.unwrap().done);
        world.teleport(member, Pos::new(at.x + 1, at.y), &rules, &mut Vec::new());
        assert!(matches!(
            turn_of(&world, &rules, &mut brains, member, false),
            Turn::Home
        ));
        assert!(brains.minds[&member].plan.unwrap().done);
    }

    #[test]
    fn a_line_is_barred_only_by_water_the_body_saw() {
        let rules = Content::sample();
        let mut map = Map::filled(300, 20, Terrain::Grass);
        for y in 0..20 {
            map.set(Pos::new(150, y), Terrain::Water);
        }
        let (a, b) = (Pos::new(5, 10), Pos::new(295, 10));
        assert!(!clear_line(&map, a, b), "the river is there");
        assert!(
            seen_clear(
                &map,
                &[a, b].map(|p| (p, day_sight_at(&map, &rules, p))),
                (a, b)
            ),
            "never seen, it is not known to bar the way"
        );
        let trail = [Pos::new(140, 10)];
        assert!(
            !seen_clear(
                &map,
                &[a, b]
                    .iter()
                    .chain(&trail)
                    .map(|&p| (p, day_sight_at(&map, &rules, p)))
                    .collect::<Vec<_>>(),
                (a, b)
            ),
            "seen on its way"
        );
    }

    #[test]
    fn a_heard_place_lasts_by_what_the_listener_believes_of_its_kind() {
        // No telepathy (amended 1 December 2026): never to the season's
        // true end; a kind it saw bearing nothing since is old news.
        let rules = fire_rules();
        let (mut world, mut brains) = camp_of(2, &rules);
        let (teller, listener) = (BodyId(1), BodyId(2));
        let roots = brains.food.numbers["cattail"];
        brains.food.refresh(&world, &rules);
        saw_place(&world, &rules, &mut brains, teller, (3, 3), roots, 5);
        night(&mut world, &rules, &mut brains, &[teller, listener]);
        let mind = &brains.minds[&listener];
        let record = mind.places[&(3, 3)].access.unwrap().record;
        assert!(mind.seasons.now(roots).is_some(), "told bearing");
        let days = |known: &Seasons| {
            record_days(
                (&world, &rules, &brains.food),
                brains.memory.get(record),
                known,
                &mut KindDays::new(),
            )
        };
        let crop = brains.food.now(roots).map(|b| b.crop);
        assert_eq!(
            days(&mind.seasons),
            told_days(&world, &rules, crop),
            "as told"
        );
        let mut since = mind.seasons.clone();
        since.learn(roots, None, u32::MAX - 1, false);
        assert_eq!(days(&since), 1, "seen bearing nothing since: old news");
    }
}
