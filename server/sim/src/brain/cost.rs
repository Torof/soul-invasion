//! What the brain costs, a measure (the light brain's step 0, 5 December
//! 2026): how many thoughts, by what woke each one and by the thinker's
//! age, and the wall time of its parts. The one measuring tool of the
//! light brain's lots (`content/ai-reserve/review/vivarium/lot-5/plan-cerveau-leger-2026-12-05.md`):
//! the vivarium writes it in its report's timing (`meta.timing.brain`,
//! D52), each lot compares to the last. No rule reads it: the counts are
//! the same whatever the machine, the times are not.

use std::time::Instant;

use super::{Doing, Intention, PlaceKey, place_of};
use crate::map::Pos;

/// What a mind is about, as the register of wakes reads it (the
/// measure of wakes, 6 December 2026): the activity and its place, a
/// gathering by its corner (the place it lies in), a drink by where it
/// stands, a meal by where the food lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Act {
    Gather(PlaceKey),
    Drink(Pos),
    Eat(Pos),
    Other(Doing),
}

impl Act {
    pub(super) const NOTHING: Act = Act::Other(Doing::Nothing);

    /// What `doing` is about, for places `side` tiles wide.
    pub(super) fn of(doing: Doing, side: i32) -> Act {
        match doing {
            Doing::Gathering(a) | Doing::ToGather(a) => Act::Gather(place_of(a.at.tile(), side)),
            Doing::ToDrink(d) => Act::Drink(d.stand),
            Doing::ToEat(_, at) => Act::Eat(at),
            other => Act::Other(other),
        }
    }
}

/// The kind of an order, as the register of wakes reads it: a walk, a
/// halt (a walk to where it stands), or the order's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OrderKind {
    Halt,
    Walk,
    Other(std::mem::Discriminant<Intention>),
}

impl OrderKind {
    /// The kind of `order`, given at `here`.
    pub(super) fn of(order: &Intention, here: Pos) -> OrderKind {
        match order {
            Intention::MoveTo { target, .. } if *target == here => OrderKind::Halt,
            Intention::MoveTo { .. } => OrderKind::Walk,
            other => OrderKind::Other(std::mem::discriminant(other)),
        }
    }
}

/// Did a thought take up the same thing again (the measure of wakes, 6
/// December 2026)? After it, the mind does the same thing at the same
/// place (`was` then `now`), or takes up again, its hands free, what it
/// did last today (`before`, a bite or a sip between); with no order,
/// the same activity; with an order and nothing to be about before and
/// after, an order of the same kind as its last (`told`, `order`).
/// Moving to the next corner is a change.
pub(super) fn same_again(
    (was, now): (Act, Act),
    before: Option<Act>,
    (told, order): (Option<OrderKind>, Option<OrderKind>),
) -> bool {
    if was == Act::NOTHING && before == Some(now) {
        return true;
    }
    match order {
        None => now == was,
        Some(order) => now == was && (now != Act::NOTHING || told == Some(order)),
    }
}

/// What woke a mind for a thought, the first of [`Wake::ALL`] it was
/// woken by since its last thought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wake {
    /// Its walk was blocked or refused.
    Blocked,
    /// It stopped: arrived, or stopped short; or its walk to a person
    /// ended on its way, that person seen within its reach (the eye on
    /// its walk, `eye::person_ahead`).
    Arrived,
    /// It ate or drank (a mouthful, a draught).
    Ate,
    /// Its gathering stopped (a plant picked, or the work ended).
    Gathered,
    /// Its hands: a gesture made or refused, a thing taken or laid.
    Hands,
    /// A drink, a gather or a meal refused, or food spoiling in its hands.
    Refused,
    /// The dawn or the dusk.
    DawnDusk,
    /// A gauge crossed a threshold (thirst, hunger, sleep, collapse).
    Need,
    /// It grew drowsy.
    Drowsy,
    /// The dark fell where it stands.
    Dark,
    /// Its body's signal of thirst began or ended (D84).
    Thirst,
    /// Its body's signal of hunger began or ended (D84).
    Hunger,
    /// Its point of no return came.
    Turn,
    /// A time it set itself came (a wait, a group's hour).
    Timer,
    /// What it watched without a thought moved: its group's caller, the
    /// child it carries for.
    Glance,
    /// Something its eye met on its walk, new to it, that could change
    /// what it weighs (the attention lot, 17 December 2026: the brain's
    /// eye).
    Seen,
    /// Its own thought asked for another (stopped short of its goal).
    Again,
    /// The hearth: pooling, a meal handed, a child grown.
    Hearth,
    /// A search for one missing.
    Search,
    /// Anything else: a place taken, a mind new.
    Other,
}

impl Wake {
    /// Every cause, in the order a thought is told by when several woke it.
    pub const ALL: [Wake; 20] = [
        Wake::Blocked,
        Wake::Arrived,
        Wake::Ate,
        Wake::Gathered,
        Wake::Hands,
        Wake::Refused,
        Wake::DawnDusk,
        Wake::Need,
        Wake::Drowsy,
        Wake::Dark,
        Wake::Thirst,
        Wake::Hunger,
        Wake::Turn,
        Wake::Timer,
        Wake::Glance,
        Wake::Seen,
        Wake::Again,
        Wake::Hearth,
        Wake::Search,
        Wake::Other,
    ];

    /// Its name in the report.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Wake::Blocked => "blocked",
            Wake::Arrived => "arrived",
            Wake::Ate => "ate_drank",
            Wake::Gathered => "gathered",
            Wake::Hands => "hands",
            Wake::Refused => "refused",
            Wake::DawnDusk => "dawn_dusk",
            Wake::Need => "need",
            Wake::Drowsy => "drowsy",
            Wake::Dark => "dark",
            Wake::Thirst => "body_thirst",
            Wake::Hunger => "body_hunger",
            Wake::Turn => "turn",
            Wake::Timer => "timer",
            Wake::Glance => "glance",
            Wake::Seen => "seen",
            Wake::Again => "again",
            Wake::Hearth => "hearth",
            Wake::Search => "search",
            Wake::Other => "other",
        }
    }

    /// Its bit in a mind's [`Woke`].
    #[must_use]
    pub(super) const fn bit(self) -> u32 {
        1 << (self as u32)
    }
}

/// The news a weighing answers (weigh on news, 23 December 2026), each
/// with the kind of news it is ([`NEWS_KINDS`]): its list ended or is
/// empty; an act did not give what it promised; an answer to a need came
/// within its sight or its hands; a need grew by enough to pay what its
/// answer lacked; the hour it foresaw for its course came; its body, the
/// sky or the others spoke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum News {
    /// List ended: it holds no objective.
    NoObjective,
    /// List ended: it only stays.
    Staying,
    /// List ended: the felt thing at its objective's root ceased.
    Ceased,
    /// List ended: it stands at the camp its objective wanted to be at.
    AtCamp,
    /// List ended: its activity at hand is done (a meal, laying down,
    /// feeding, its hands).
    Done,
    /// List ended: what it held ordered nothing.
    NothingOrdered,
    /// Promise missed: the world refused its act.
    Refused,
    /// Promise missed: its activity found no next piece (its corner, its
    /// walk short of its end, its carer, its search).
    NoNextPiece,
    /// Promise missed: it stopped short of where its walk went.
    StoppedShort,
    /// Promise missed: what it held could not go on.
    CannotGoOn,
    /// Promise missed: its first objective cost far more than usual
    /// without its state coming (`brain::expect`).
    FarWorse,
    /// At hand: an answer seen on its walk.
    SeenWalking,
    /// At hand: an answer seen at an act's end.
    SeenAtEnd,
    /// At hand: an answer in its hands.
    InHands,
    /// A need grown by enough to pay what its answer lacked.
    Need,
    /// The hour it foresaw for its course came, the course not ended.
    Foreseen,
    /// Its body, the sky or the others: the dawn, the dark, sleep, its
    /// own hour, its hearth, its carer, a search.
    BodyOrSky,
}

/// The activities at hand a body ends by the state its objective wanted,
/// in the order of [`Chain::done`]: its meal, laying down, feeding, its
/// hands, and a corner left its arms full, its store met or its hunger
/// sated.
pub const DONE: [&str; 5] = ["meal", "lay", "feed", "hands", "corner_filled"];

/// The held list's measure (weighing step 2, 23 December 2026): at an
/// act's end, the state its first objective wanted seen, whether the
/// next objective of its list went with no weighing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Chain {
    /// The activities done ([`DONE`]'s order): weighed (nothing after
    /// it in its list, or other news), and the next gone by itself.
    pub done: [[u64; 2]; 5],
    /// The needs ceased, the same two ways.
    pub ceased: [u64; 2],
    /// The corners that gave no next plant, their objective's state not
    /// seen: its gathering went on in its grove with no weighing; its
    /// proposer answered elsewhere or nothing (news); other news weighed
    /// first.
    pub grove: [u64; 3],
    /// The objectives not done that came back to a mind at a weighing
    /// and were taken.
    pub recalled: u64,
}

/// The measure of the expectation every objective holds (23 December
/// 2026, `brain::expect`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Expected {
    /// The news of a result far worse than usual, by kind of objective
    /// ([`super::ShadowKind::ALL`]'s order).
    pub news: [u64; super::ShadowKind::ALL.len()],
    /// The corrections, by the holder of the belief
    /// ([`super::BeliefHolder::ALL`]'s order).
    pub corrected: [u64; 7],
    /// The weighings after one that changed what it does first.
    pub changed: u64,
}

/// The names of `News`'s cases, in their order.
pub const NEWS: [&str; 17] = [
    "no_objective",
    "staying",
    "ceased",
    "at_camp",
    "activity_done",
    "nothing_ordered",
    "refused",
    "no_next_piece",
    "stopped_short",
    "cannot_go_on",
    "far_worse",
    "seen_walking",
    "seen_at_act_end",
    "in_hands",
    "need",
    "foreseen_hour",
    "body_or_sky",
];

/// The kinds of news, and the cases of [`NEWS`] each holds (from, to).
pub const NEWS_KINDS: [(&str, usize, usize); 6] = [
    ("list_ended", 0, 6),
    ("promise_missed", 6, 11),
    ("at_hand", 11, 14),
    ("need", 14, 15),
    ("foreseen_hour", 15, 16),
    ("body_or_sky", 16, 17),
];

/// The causes a mind was woken by since its last thought, as bits.
pub(super) type Woke = u32;

/// The cause a thought is told by: the first of [`Wake::ALL`] in `woke`,
/// [`Wake::Other`] if none.
pub(super) fn cause(woke: Woke) -> Wake {
    Wake::ALL
        .into_iter()
        .find(|w| woke & w.bit() != 0)
        .unwrap_or(Wake::Other)
}

/// The kinds of pieces done with no thought (the light brain, lot 3): a
/// corner's next plant, a meal's next mouthful, the next heap laid at the
/// hearth, the next mouthful to a young one, the next leg of a walk by
/// the map, walking behind one's carer again; the next step of its
/// hands' work; the next leg of a search for food.
pub const PIECES: [&str; 8] = super::going::Going::KINDS;

/// The age groups thoughts are counted by.
pub const AGES: [&str; 4] = ["infant", "child", "adult", "elder"];

/// What a look did of the trees and plants in view (the measure of
/// gathering by patch, step 0, 7 December 2026), in [`Cost::looks`]'s
/// order: none, the body under a step ([`super::LOOK_STEP`]) from where
/// it last looked at them; remembered, a look of the journée from under
/// a step away over the same ground, nothing changed in view; or read
/// again, because no look was kept under a step away over the same
/// chunks (it moved), because only its own pinches changed the view,
/// because only pinches changed it (others' among them), or because
/// something else changed it (a thing laid or taken, a tree felled).
pub const LOOKS: [&str; 6] = [
    "near",
    "remembered",
    "moved",
    "own_pinches",
    "pinches",
    "changed",
];

/// Why a corner's run of plants ended (step 0 of gathering by patch), in
/// [`Cost::corner_ends`]'s order: the piece's own reading
/// (the brain's `going` module) refused the next plant for the first of these, or a
/// thought was woken by something else while it gathered (`woken`).
pub const CORNER_ENDS: [&str; 21] = [
    "asleep_or_resting",
    "hour_out",
    "hunger",
    "at_work",
    "carer_called",
    "dark",
    "sleep",
    "going_home",
    "fed_by_hearth",
    "no_room",
    "store_met",
    "aim_lost",
    "other_doing",
    "left_the_square",
    "place_closed",
    "no_plant_read",
    "zero_line",
    "no_plant",
    "passes",
    "rest",
    "woken",
];

/// Why a corner's run of plants ended, [`CORNER_ENDS`]'s names in their
/// order (step 0 of gathering by patch): a measure, no rule reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CornerEnd {
    AsleepOrResting,
    HourOut,
    Hunger,
    AtWork,
    CarerCalled,
    Dark,
    Sleep,
    GoingHome,
    FedByHearth,
    NoRoom,
    StoreMet,
    AimLost,
    OtherDoing,
    LeftTheSquare,
    PlaceClosed,
    NoPlantRead,
    ZeroLine,
    NoPlant,
    Passes,
    Rest,
    Woken,
}

/// The plants of a corner's run are counted up to this, the last bin
/// holding this many and more ([`Cost::corner_plants`]).
pub const CORNER_PLANTS_MAX: usize = 31;

/// What a thought woken by an arrival was about, in
/// [`Cost::arrived_by`]'s order (step 0 of gathering by patch).
pub const ARRIVED_DOING: [&str; 14] = [
    "nothing",
    "to_drink",
    "to_eat",
    "exploring",
    "home",
    "to_place",
    "to_gather",
    "gathering",
    "to_reserve",
    "to_hands",
    "to_feed",
    "search",
    "carer",
    "embrace",
];

/// The age group of an age in thousandths of a year: under 3, under 16,
/// under 50, then the elders.
#[must_use]
pub fn age_group(age_milli: u64) -> usize {
    match age_milli / 1000 {
        0..3 => 0,
        3..16 => 1,
        16..50 => 2,
        _ => 3,
    }
}

/// The parts of a turn timed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Parts {
    /// Looking around (the brain's `look`), each thought.
    pub look: u64,
    /// Of which the water in sight.
    pub look_water: u64,
    /// Of which the food lying in sight.
    pub look_food: u64,
    /// Of which the trees and plants bearing food.
    pub look_plants: u64,
    /// Of the trees and plants bearing food, four parts (the looks'
    /// stopwatch split, 25 December 2026, D75; measures only): placing a
    /// chunk's plants where the brains hold them; reading what each
    /// bears now; building the places from them (the tallies read in
    /// sight, the patches, the bare places); remembering the places and
    /// trimming them to those kept. The rest of `look_plants` is none of
    /// the four: why it reads again, the seasons it learns, the wood and
    /// the matters its gestures ask for.
    pub look_plants_parts: [u64; 4],
    /// Deciding, each thought: the decision, its place to lie, its way.
    pub decide: u64,
    /// The sweep over every mind, each tick.
    pub sweep: u64,
    /// The whole of [`super::Brains::think`], the parts above included.
    pub think: u64,
    /// Of it, the mental maps making room: routes and landmarks let go
    /// (keep what is read, 7 December 2026).
    pub map_room: u64,
    /// Of it, the mental maps searching their shortest ways by their
    /// routes.
    pub map_paths: u64,
}

/// The brain's cost over a run. Two costs are equal by their counts:
/// the times are the machine's.
#[derive(Debug, Clone, Default)]
pub struct Cost {
    /// Thoughts by cause ([`Wake::ALL`]'s order) and age group ([`AGES`]).
    pub thoughts: [[u64; 4]; 20],
    /// The register of the door of wakes (6 December 2026): by cause
    /// ([`Wake::ALL`]'s order), the thoughts that changed something: what
    /// the mind is about, or a new order to its body (not the one its
    /// last thought or piece gave). The others took up the same thing
    /// again.
    pub changed: [u64; 20],
    /// The same register, coarse: by cause, the thoughts that took up the
    /// same thing again (`same_again`): the same activity at the same
    /// place, or what it did before a bite or a sip.
    pub same: [u64; 20],
    /// The minds swept, summed over the ticks: a mind-tick each.
    pub mind_ticks: u64,
    /// The pieces of an activity a body did with no thought (the light
    /// brain, lot 3), by kind ([`PIECES`]'s order).
    pub pieces: [u64; 8],
    /// The weighings, by the news that asked for each ([`NEWS`]'s order;
    /// weigh on news, 23 December 2026): the thoughts that weighed its
    /// course again. An act's end that was no news is not one.
    pub weighings: [u64; 17],
    /// The acts' ends that were no news: what it held went on with no
    /// weighing (weigh on news, 23 December 2026).
    pub held: u64,
    /// The held list (weighing step 2, 23 December 2026): what followed
    /// the states its objectives wanted ([`Chain`]).
    pub chain: Chain,
    /// The expectation every objective holds (23 December 2026): the
    /// news of a far worse result and what followed ([`Expected`]).
    pub expected: Expected,
    /// The thoughts woken by a stop while it looked for something (lot C
    /// of the wakes, 6 December 2026): the legs of a search that were
    /// thoughts, not pieces.
    pub explore_arrivals: u64,
    /// The looks at the trees and plants in view, by what they did
    /// ([`LOOKS`]'s order).
    pub looks: [u64; 6],
    /// Of the looks read again, those not kept for a later one: a chunk
    /// in view could not be placed that turn.
    pub looks_unplaced: u64,
    /// The runs of a corner's plants done with no thought, by how many
    /// plants were gathered in them (0 to [`CORNER_PLANTS_MAX`], the last
    /// that many and more).
    pub corner_plants: [u64; CORNER_PLANTS_MAX + 1],
    /// The same runs by why they ended ([`CORNER_ENDS`]'s order).
    pub corner_ends: [u64; 22],
    /// The plants gathered in the runs, by why the run ended.
    pub corner_ends_plants: [u64; 22],
    /// The thoughts woken by an arrival, by what the mind was about
    /// ([`ARRIVED_DOING`]'s order).
    pub arrived_by: [u64; 14],
    /// Wall time of each part, in nanoseconds.
    pub nanos: Parts,
    /// The mental maps' room and shortest ways (keep what is read, 7
    /// December 2026), summed over every map, the dead's too: routes and
    /// landmarks let go to make room.
    pub map_evicted: u64,
    /// The shortest ways found and held that a change of the maps'
    /// landmarks or routes threw away.
    pub map_thrown: u64,
    /// Of them, those making room threw away.
    pub map_thrown_by_room: u64,
    /// The searches of shortest ways by the maps' routes.
    pub map_paths: u64,
}

impl PartialEq for Cost {
    fn eq(&self, other: &Self) -> bool {
        (
            self.thoughts,
            self.changed,
            self.same,
            self.mind_ticks,
            (
                self.pieces,
                self.weighings,
                self.held,
                self.chain,
                self.expected,
            ),
            self.explore_arrivals,
            (self.looks, self.looks_unplaced, self.corner_plants),
            (self.corner_ends, self.corner_ends_plants, self.arrived_by),
        ) == (
            other.thoughts,
            other.changed,
            other.same,
            other.mind_ticks,
            (
                other.pieces,
                other.weighings,
                other.held,
                other.chain,
                other.expected,
            ),
            other.explore_arrivals,
            (other.looks, other.looks_unplaced, other.corner_plants),
            (
                other.corner_ends,
                other.corner_ends_plants,
                other.arrived_by,
            ),
        )
    }
}

impl Eq for Cost {}

impl Cost {
    /// A corner's run of `plants` ended for `end` (step 0 of gathering by
    /// patch).
    pub(super) fn corner_run(&mut self, plants: u32, end: CornerEnd) {
        let i = end as usize;
        self.corner_ends[i] += 1;
        self.corner_ends_plants[i] += u64::from(plants);
        let bin = usize::try_from(plants).map_or(CORNER_PLANTS_MAX, |p| p.min(CORNER_PLANTS_MAX));
        self.corner_plants[bin] += 1;
    }

    /// Takes what the map `cost` counted since last taken.
    pub(super) fn take_map(&mut self, cost: &super::carte::MapCost) {
        self.map_evicted += cost.evicted.take();
        self.map_thrown += cost.thrown.take();
        self.map_thrown_by_room += cost.thrown_by_room.take();
        self.map_paths += cost.paths.take();
        self.nanos.map_room += cost.room_ns.take();
        self.nanos.map_paths += cost.paths_ns.take();
    }

    /// Every thought counted.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.thoughts.iter().flatten().sum()
    }
}

/// Nanoseconds since `started`, saturated.
pub(super) fn since(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// Nanoseconds from `started` to `until`, saturated.
pub(super) fn since_until(started: Instant, until: Instant) -> u64 {
    u64::try_from(until.duration_since(started).as_nanos()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thought_is_told_by_its_first_cause() {
        assert_eq!(cause(0), Wake::Other);
        assert_eq!(cause(Wake::Need.bit() | Wake::Arrived.bit()), Wake::Arrived);
        assert_eq!(cause(Wake::Timer.bit()), Wake::Timer);
        for (i, w) in Wake::ALL.into_iter().enumerate() {
            assert_eq!(w as usize, i);
        }
    }

    #[test]
    fn a_corner_run_is_counted_by_its_end_and_its_plants() {
        assert_eq!(CornerEnd::Woken as usize, CORNER_ENDS.len() - 1);
        assert_eq!(CORNER_ENDS[CornerEnd::ZeroLine as usize], "zero_line");
        let mut cost = Cost::default();
        cost.corner_run(3, CornerEnd::ZeroLine);
        cost.corner_run(40, CornerEnd::Woken);
        assert_eq!(cost.corner_ends[CornerEnd::ZeroLine as usize], 1);
        assert_eq!(cost.corner_ends_plants[CornerEnd::Woken as usize], 40);
        assert_eq!(cost.corner_plants[3], 1);
        assert_eq!(cost.corner_plants[CORNER_PLANTS_MAX], 1);
    }

    #[test]
    fn ages_fall_in_their_groups() {
        assert_eq!(age_group(2_999), 0);
        assert_eq!(age_group(3_000), 1);
        assert_eq!(age_group(16_000), 2);
        assert_eq!(age_group(50_000), 3);
    }
}
