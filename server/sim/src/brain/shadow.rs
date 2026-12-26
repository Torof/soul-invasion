//! The weighing by sequences (lot P0 of the thought built it in shadow,
//! lot P1 switched it on for its group, 14 December 2026; the studies of
//! `content/ai-reserve/review/plan/bloc-4/`, the law of `pensee-science`,
//! the pieces of `pensee-reel`, the cost and the counters of
//! `pensee-faisable`).
//!
//! A thought weighs short sequences of two or three steps, made of what
//! the body holds (`H`), a rival (`R`) and « endure » (nothing done for
//! `R` now). The moments of a held idea are orderings: go on (`H`, then
//! `R`), finish first (`H` to its stopping point, `R`, the rest of `H`),
//! set aside (`R`, then `H`, the walk back paid), on the way (the same, `R`
//! lying nearer `H`'s goal than where it stands), replace (`R` alone, `H`
//! let go), endure (`H` without serving `R`'s need; with nothing held, the
//! body's usual life goes on) and take (`R`, nothing held). Each is worth,
//! in per mille of a day of need (D61):
//!
//! - **what it relieves**: a need answered is worth the discomfort it
//!   spares, felt each minute after it within the horizon (below, the
//!   price of time), and the danger it takes away; a drink's leftover past
//!   the horizon priced in closed form, its felt level over its rise a day
//!   (D61's time its relief takes), a meal's not (E, 15 December 2026, a
//!   simplification named at [`Laws::eat`]; before, food eaten was its
//!   kilojoules over the day's need); food laid by for the store, its
//!   kilojoules over the day's need;
//! - **less the walk**, the straight line times its learnt detour
//!   ([`super::carte::Carte::detour_permille`]: never a search of a way),
//!   at its pace and its walk's energy as it felt it;
//! - **less the effort at the fatigue it feels** (D61's weights: each hour
//!   walked or gathered `worth.tired_permille_per_hour` at full fatigue
//!   felt, in proportion below), its fatigue carried through each piece by
//!   its body's own law ([`crate::content::Tiredness::spend`]); at the
//!   horizon, the fatigue it ends with is paid over the light its day
//!   still holds;
//! - **less the price of time**: each minute, each need it does not serve
//!   weighs by its own curve, summed (both wait during the minute): hunger
//!   the day's hunger by D61's rest law (its level times
//!   `worth.need_percent`; E, 15 December 2026: before by its urgency, N9);
//!   thirst by its own price ([`ThirstLaw`], lot S1, 15 December 2026: its
//!   felt level priced as a pain of that level, the minutes of its whole
//!   road summing to its own death); exhaustion pays its share of its
//!   death; D61's rest law sums them the same way since lot P1;
//! - **the price of a minute** is what a minute brings now: the lesser of
//!   its day's worth over the day's light and the best rate of gathering
//!   its head offers now (Charnov 1976; Niv et al. 2007: opportunity cost
//!   is the best alternative actually on offer). Past the last step each
//!   sequence counts the rest at it (Keramati et al. 2016); enduring with
//!   nothing held is the usual life at it, its body resting meanwhile.
//!   (In P0's shadow the day's worth alone made enduring win 10,832 times
//!   on seed 611, 10,740 of them over a hungry body's gathering below its
//!   past days' average: the average counted as if it were on offer.);
//! - **nothing counted twice** (decision lot 4, 21 December 2026, the
//!   v3 § 9.2): a sequence that lets `H` go lacks what `H` would have
//!   brought, and that is all it loses; the time already put in counts
//!   only where the world truly loses it, forward: a gesture set aside
//!   ends with nothing in the world ([`crate::World::make`]), so taken up
//!   again it is done whole, its minutes walked through again. Before,
//!   what `H` still promised was taken twice from every sequence that let
//!   it go (`moving.loss_percent`), and a gesture cut lost its minutes put
//!   in twice besides.
//!
//! **The projection (23 December 2026; D61 amended; the model
//! `content/ai-reserve/review/plan/cerveau/modele-une-pesee-sous-couches-2026-12-23.md`
//! § 2.3).** A list is worth what it does. Every list is read to one
//! moment: tonight's bed, the sleep, tomorrow's wake, and on to the end of
//! the longest list; at its key moments (the end of each act, the fall of
//! the night, the dawn), each stretch between two in closed form, from what
//! the head believes of its own body ([`super::soi`]) and of its places.
//! What the bullets above say of the horizon is replaced by this:
//!
//! - **a list that stays relieves nothing**: its needs go on rising to that
//!   moment, felt each minute awake ([`Laws::rest_to`]). Before, the
//!   minutes of light it sat earned a gathering's minute (the price of
//!   time) and, past the horizon, it was lent the answer the rival took
//!   (`Laws::after`): both lists ended with the same meal, and staying won
//!   the tie;
//! - **time has no price of its own**: what an hour costs is what the
//!   needs not served become in it;
//! - **putting an answer off is the list that stays**: it carries its
//!   needs felt to tomorrow's wake, and the dawn is news that weighs
//!   again; no list says « the same answer after the sleep »;
//! - **a need is felt awake, not asleep**, as its body's law has it; at
//!   the loss that kills, it weighs asleep too ([`Laws::pass`]);
//! - **the night** enters by its prices alone: its fears of a walk in the
//!   dark, the cold away from its bed, and the fatigue it wakes with,
//!   lived through tomorrow's light ([`Laws::wake`]);
//! - **nothing is valued past that moment** (the fat it ends with, the
//!   thirst left): a simplification, named.
//!
//! A sequence must beat going on by more than the doubt of the two
//! estimates (D66). The rivals come from the group's proposers by their
//! bound (what they relieve at today's level, less the straight walk's
//! energy); the best is weighed whole, the second only if its bound beats
//! what the best gained over going on (N3 § 3.7). Nothing here writes the
//! mind, the world or the memory, draws, or searches a way: the thought
//! ([`super::rank`]) enacts the winner's first step through its proposer.

use super::company_day::{CompanyWeighed, Reader as CompanyReader};
use super::expect::{self, Expectation, Holder, Holds};
use super::others::Others;
use super::rank::Step;
use super::{
    Body, Content, Doing, Food, Mind, Pos, World, carried_kj, far, grove_side, kj_per_hour,
    need_kj_per_day, place_of, place_side, today_u32, worth,
};
use crate::content::{Exertion, Needs, SPENT_POINT, Spent, Tiredness};
use crate::{BodyId, ItemId};

/// What a piece of a sequence does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Drink at a water.
    Drink,
    /// Eat at its hearth's reserve.
    EatHearth,
    /// Gather to eat, or eat food lying there.
    Eat,
    /// Gather for its store.
    Store,
    /// The gesture its hands are at.
    Gesture,
    /// The next act of a way of doing it keeps (lot 1 of « apprendre »).
    Way,
    /// Its project: the walk toward the home it chose (decision lot 4).
    Project,
    /// Nothing for now.
    Endure,
    /// Its bed, the last objective of its list (weighing step 3, 23
    /// December 2026): the walk to where its list sleeps.
    Bed,
    /// The act for two with a person that wakes its body's desire, or
    /// that turned to it (the appreciation's lot 4a, 24 December 2026,
    /// `brain::desire`): the walk to that person, then its wait there.
    Embrace,
    /// Lay where it sleeps what it carries (25 December 2026): the walk
    /// there, then what its arms held is laid, its arms free.
    Lay,
    /// Its night beside one of its own (D79 amended, 29 December 2026,
    /// the appreciation's lot 5): the walk to where it believes one of
    /// its notebook sleeps. Worth nothing by itself: its list ends there,
    /// and the night it would lie there is priced as every night is.
    Beside,
}

impl Kind {
    /// Every kind of objective there is, in the order of the measures
    /// ([`Kind::index`], whose match refuses a kind not listed).
    pub const ALL: [Kind; 12] = [
        Kind::Drink,
        Kind::EatHearth,
        Kind::Eat,
        Kind::Store,
        Kind::Gesture,
        Kind::Way,
        Kind::Project,
        Kind::Endure,
        Kind::Bed,
        Kind::Embrace,
        Kind::Lay,
        Kind::Beside,
    ];

    /// Its place in [`Kind::ALL`].
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Kind::Drink => 0,
            Kind::EatHearth => 1,
            Kind::Eat => 2,
            Kind::Store => 3,
            Kind::Gesture => 4,
            Kind::Way => 5,
            Kind::Project => 6,
            Kind::Endure => 7,
            Kind::Bed => 8,
            Kind::Embrace => 9,
            Kind::Lay => 10,
            Kind::Beside => 11,
        }
    }

    /// Its name in the report.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Drink => "drink",
            Kind::EatHearth => "eat_hearth",
            Kind::Eat => "eat",
            Kind::Store => "store",
            Kind::Gesture => "gesture",
            Kind::Way => "way",
            Kind::Project => "project",
            Kind::Endure => "endure",
            Kind::Bed => "bed",
            Kind::Embrace => "embrace",
            Kind::Lay => "lay",
            Kind::Beside => "beside",
        }
    }

    /// The need it answers: thirst (0) or hunger (1).
    pub(super) fn need(self) -> Option<usize> {
        match self {
            Kind::Drink => Some(0),
            Kind::EatHearth | Kind::Eat => Some(1),
            _ => None,
        }
    }
}

/// A piece's kind and where it is done: what tells two firsts apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// What it does.
    pub kind: Kind,
    /// Where.
    pub at: Pos,
}

/// The moment a sequence is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Moment {
    /// `H` to its end, then `R`.
    Continue,
    /// `H` to its stopping point, `R`, then the rest of `H`.
    FinishFirst,
    /// `R`, then `H`.
    SetAside,
    /// `R` on the way to `H`'s goal, then `H`.
    OnTheWay,
    /// `R` alone, `H` let go.
    Replace,
    /// `H` without serving `R`'s need; nothing held, the usual life.
    Endure,
    /// Nothing held: `R` taken.
    Take,
}

impl Moment {
    /// Every moment, in the report's order.
    pub const ALL: [Moment; 7] = [
        Moment::Continue,
        Moment::FinishFirst,
        Moment::SetAside,
        Moment::OnTheWay,
        Moment::Replace,
        Moment::Endure,
        Moment::Take,
    ];

    /// Its name in the report.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Moment::Continue => "continue",
            Moment::FinishFirst => "finish_first",
            Moment::SetAside => "set_aside",
            Moment::OnTheWay => "on_the_way",
            Moment::Replace => "replace",
            Moment::Endure => "endure",
            Moment::Take => "take",
        }
    }
}

/// An idea come while `H` is held: what the winning sequence does of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idea {
    /// Taken now.
    Now,
    /// Kept for after `H`.
    Later,
    /// Left.
    Left,
}

/// What the weighing chose at a thought, for the counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shade {
    /// The proposer whose answer the winner enacts first (`continue` for
    /// what it held).
    pub step: &'static str,
    /// What the thought did first: the winner's first since lot P1.
    pub rank: Key,
    /// What the winning sequence does first.
    pub first: Key,
    /// The winning sequence's moment.
    pub moment: Moment,
    /// With `H` held and a rival: what the winner does of the rival.
    pub idea: Option<Idea>,
    /// Finish first: the game minutes to `H`'s stopping point.
    pub finish_minutes: u64,
    /// A change: by how much the winner beats going on above the margin,
    /// in thousandths of a per mille of a day of need.
    pub above_margin: i64,
    /// Going on wins with the double loss, and would lose without it: none
    /// since decision lot 4 (nothing counts twice), kept for the report.
    pub stubborn: bool,
    /// Endure wins over a rival that answers a need it feels.
    pub frozen: bool,
    /// `H` let go with nothing in its place: none since lot P1 (enduring
    /// keeps `H`), kept for the report.
    pub cut_nothing: bool,
    /// `H` taken up again after `R` in the winner: the game minutes before.
    pub resume_after: Option<u64>,
    /// Sequences weighed (all of them computed whole).
    pub sequences: u8,
    /// Searches of a way made while weighing: must be 0.
    pub paths: u64,
}

/// The weighing at a thought: off, the thought outside its group, or
/// weighed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shadowed {
    /// Not counted.
    Off,
    /// Neither what it held nor any rival is of its group.
    Outside,
    /// Weighed.
    Weighed(Shade),
}

/// A piece: what it does, where, how long, how fast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Piece {
    pub(super) key: Key,
    /// Game minutes of work at its place, to its end (gathering: until
    /// what it wants or its arms are met, by the light left; a gesture:
    /// what is left of it).
    minutes: u64,
    /// Game minutes to its stopping point (the plant in hand bare, the
    /// gesture done); `minutes` when it has none before its end.
    stop: u64,
    /// Gathering: kilojoules an hour. Eating: kilojoules there.
    kj: u64,
    /// A gesture: the minutes put in already, lost if cut.
    done: u64,
    /// Its doubt of the place (D66), per cent.
    doubt: u8,
    /// A way of doing: what its count says it is worth, in thousandths of
    /// a per mille of a day of need, signed (lot 1 of « apprendre »).
    gain: i64,
    /// The person an act for two is with.
    who: Option<BodyId>,
    /// A gathering: the journées its head believes what it gathers keeps
    /// (0: unknown, or not a gathering); read by its far moments alone
    /// ([`super::far`]).
    keeps: u32,
    /// A gathering: the kilojoules a kilogram of what it gathers holds
    /// (0: not known, its arms not read).
    kg_kj: u32,
    /// A meal of a thing lying: the thing, whose it believes it read by
    /// the meal's weighing ([`super::heap::against`]).
    thing: Option<ItemId>,
}

impl Piece {
    /// A piece done at once where it lies: a drink, a meal of `kj`.
    pub(super) fn at(kind: Kind, at: Pos, kj: u64) -> Self {
        Piece {
            key: Key { kind, at },
            minutes: 0,
            stop: 0,
            kj,
            done: 0,
            doubt: 0,
            gain: 0,
            who: None,
            keeps: 0,
            kg_kj: 0,
            thing: None,
        }
    }

    /// The same piece, a meal of the thing `item` lying there.
    pub(super) fn of(self, item: ItemId) -> Self {
        Piece {
            thing: Some(item),
            ..self
        }
    }

    /// The same piece, what it gathers believed to keep `keeps` journées.
    pub(super) fn keeping(self, keeps: u32) -> Self {
        Piece { keeps, ..self }
    }

    /// The act for two with `who`, standing at `at`: the walk there, its
    /// `minutes`, worth `gain` thousandths of a per mille of a day of
    /// need calmed (the appreciation's lot 4a, [`super::desire`]).
    pub(super) fn embrace(at: Pos, who: BodyId, minutes: u64, gain: i64) -> Self {
        Piece {
            minutes,
            stop: minutes,
            gain,
            who: Some(who),
            ..Piece::at(Kind::Embrace, at, 0)
        }
    }

    /// The person its act for two is with.
    pub(super) fn who(&self) -> Option<BodyId> {
        self.who
    }

    /// A piece looked for: where it lies is not known; the walk counted is
    /// the least it can be (out of its sight, `at`), and its chance a
    /// half, as a memory fully doubted (D66: as likely as not).
    pub(super) fn looked(kind: Kind, at: Pos, kj: u64) -> Self {
        Piece {
            doubt: 100,
            ..Piece::at(kind, at, kj)
        }
    }

    /// The next act of a way of doing at `at`, of `minutes`, worth
    /// `gain` per mille of a day of need by its count (lot 1 of
    /// « apprendre », 16 December 2026).
    pub(super) fn way(at: Pos, minutes: u64, gain: i64) -> Self {
        Piece {
            minutes,
            stop: minutes,
            gain: gain.saturating_mul(1000),
            ..Piece::at(Kind::Way, at, 0)
        }
    }

    /// Its night beside one of its own: the walk to `at`, where it
    /// believes that one sleeps; `gain`, what its night there would lack
    /// it less than its night at home, per mille of a day of need: its
    /// bound only ([`bound`]), the list's night being priced by its bed.
    pub(super) fn beside(at: Pos, gain: i64) -> Self {
        Piece {
            gain: gain.saturating_mul(1000),
            ..Piece::at(Kind::Beside, at, 0)
        }
    }

    /// Its project (decision lot 4): the walk toward `to`, the home it
    /// chose, worth `per_day` per mille of a day of need a journée sooner
    /// there ([`super::HeldGoal::per_day`]).
    pub(super) fn project(to: Pos, per_day: i64) -> Self {
        Piece {
            gain: per_day.saturating_mul(1000),
            ..Piece::at(Kind::Project, to, 0)
        }
    }

    /// The same piece, its doubt of the place given.
    pub(super) fn doubted(self, doubt: u8) -> Self {
        Piece { doubt, ..self }
    }
}

/// A rival: the proposer that answers it, and its piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rival {
    pub(super) step: Step,
    pub(super) piece: Piece,
    /// What its piece makes possible next, with the proposer that answers
    /// it: weighed after it in the same list, and held as the list's
    /// next objective (25 December 2026: its arms free, laying is worth
    /// the armful they can take).
    pub(super) then: Option<(Step, Piece)>,
}

impl Rival {
    /// The rival of `step` doing `piece`, nothing after it.
    pub(super) fn of(step: Step, piece: Piece) -> Self {
        Rival {
            step,
            piece,
            then: None,
        }
    }
}

/// What it held when it thought, as a piece the weighing weighs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Held {
    piece: Option<Piece>,
}

impl Held {
    /// Its piece.
    pub(super) fn piece(self) -> Option<Piece> {
        self.piece
    }
}

/// The glance between thoughts (N3 § 3.6, point 4): at its last thought,
/// its thirst and hunger, what the best answer to each lacked to win, and
/// what a point more of hunger adds to its answer, in thousandths of a per
/// mille (a drink's, by its law: [`ThirstLaw::relief`]). A need rising
/// wakes the mind when what its answer gained meanwhile pays what it
/// lacked. The price of time moving meanwhile is not followed (a
/// simplification, named).
///
/// With them, the bound its best answer to each need had then
/// ([`bound`]), for the eye on its walk (the attention lot, 17 December
/// 2026, [`super::eye`]): an answer it sees on its way wakes it when its
/// bound now beats that one's by what it lacked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Glance {
    at: [u32; 2],
    lack: [i64; 2],
    hunger_per_point: i64,
    answer: [Option<i64>; 2],
}

impl Default for Glance {
    fn default() -> Self {
        Glance {
            at: [0; 2],
            lack: [i64::MAX; 2],
            hunger_per_point: 0,
            answer: [None; 2],
        }
    }
}

impl Glance {
    /// A glance at its needs `at` (thirst, hunger) where only `need`'s
    /// answer lacks `lack` to win: no weighing behind it.
    pub(super) fn lacking(at: [u32; 2], need: usize, lack: i64) -> Self {
        let mut glance = Glance {
            at,
            ..Glance::default()
        };
        glance.lack[need] = lack;
        glance
    }

    /// With the bound its best answer to each need had at the thought
    /// (thirst, hunger), `None` for a need with none offered.
    pub(super) fn answered(mut self, answer: [Option<i64>; 2]) -> Self {
        self.answer = answer;
        self
    }

    /// Whether an answer to `need` its eye meets, of bound `now`, would
    /// change what it weighed (the attention lot, 17 December 2026): it
    /// beats the bound its best answer had at the thought by what that
    /// answer lacked to win, and by something. A pure read of the glance:
    /// no weighing.
    pub(super) fn seen_wakes(&self, need: usize, now: i64) -> bool {
        match (self.lack[need], self.answer[need]) {
            (i64::MAX, _) | (_, None) => false,
            (lack, Some(then)) => {
                let gained = now.saturating_sub(then);
                gained > 0 && gained >= lack
            }
        }
    }

    /// Whether an answer to `need` come to its hands, of bound `now`,
    /// would change what it weighed (weigh on news, 23 December 2026: one
    /// law with [`Glance::seen_wakes`]): `new`, it had no such answer when
    /// it weighed, and the answer is worth something; else it beats the
    /// bound its best answer had by what that answer lacked.
    pub(super) fn at_hand_wakes(&self, need: usize, now: i64, new: bool) -> bool {
        (new && now > 0) || self.seen_wakes(need, now)
    }

    /// The points each need (thirst, hunger) has to reach for what its
    /// answer gained to pay what it lacked at the weighing, a point at
    /// least (the gauge's grain); `None`, no answer weighed, or the gauge
    /// cannot rise so far. The same inequality as [`Glance::wakes`], read
    /// ahead (weigh on news, 23 December 2026: the hour it foresees).
    pub(super) fn points_to_pay(&self, thirst_relief: impl Fn(u32) -> i64) -> [Option<u32>; 2] {
        let thirst = (self.lack[0] != i64::MAX)
            .then(|| {
                (self.at[0] + 1..=crate::GAUGE_MAX)
                    .find(|&p| thirst_relief(p) - thirst_relief(self.at[0]) >= self.lack[0])
            })
            .flatten();
        let hunger = (self.lack[1] != i64::MAX && self.hunger_per_point > 0)
            .then(|| {
                let lack = self.lack[1].max(0);
                let n = (lack + self.hunger_per_point - 1) / self.hunger_per_point;
                u32::try_from(n.max(1))
                    .ok()
                    .map(|n| self.at[1].saturating_add(n))
                    .filter(|&p| p <= crate::GAUGE_MAX)
            })
            .flatten();
        [thirst, hunger]
    }

    /// Its needs (thirst, hunger) at the weighing.
    pub(super) fn at(&self) -> [u32; 2] {
        self.at
    }

    /// Whether its needs now (thirst, hunger) wake it, a drink at a thirst
    /// of `p` points relieving `thirst_relief(p)`.
    pub(super) fn wakes(&self, now: [u32; 2], thirst_relief: impl Fn(u32) -> i64) -> bool {
        let gain = |i: usize| {
            if i == 0 {
                thirst_relief(now[0]) - thirst_relief(self.at[0])
            } else {
                i64::from(now[1] - self.at[1]) * self.hunger_per_point
            }
        };
        (0..2).any(|i| self.lack[i] != i64::MAX && now[i] > self.at[i] && gain(i) >= self.lack[i])
    }
}

/// What a drink at a thirst of `points` relieves now to one whose fear of
/// losing is `loss` (the glance's law, [`ThirstLaw::relief`]).
pub(super) fn thirst_relief(
    world: &World,
    rules: &Content,
    (soi, points): (&super::soi::Soi, u32),
    loss: i64,
) -> i64 {
    ThirstLaw::of(world, rules, (Some(soi), 0), loss).relief(i64::from(points) * 1000)
}

/// Where tonight's plan sleeps (lot P3 of the thought, the night weighed
/// in the group): its bed, home or where it lies out, by its evening's
/// plans ([`super::weigh::plans`]), and the warmth it believes it finds
/// there, in thousandths of the night's cold its fires spare it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Night {
    pub(super) bed: Pos,
    pub(super) warmth: u32,
}

/// The price of the dark on a walk, read of the end of it farthest from
/// the bed of the list read, by that bed: by the walk, and by the night.
pub(super) type DarkOf<'a> = dyn Fn(Pos, Night) -> (i64, i64) + 'a;

/// A reading of the dark kept: the walk's end and the bed it was read by.
type DarkRead = ((Pos, Pos), (i64, i64));

/// The beds a list may sleep in (weighing step 3, 23 December 2026: the
/// bed is the last objective of the list; before, one bed for every list,
/// chosen outside the weighing by the evening's idea, `weigh::plans`).
/// Every list is read to each bed it could sleep in, and holds the better:
/// its bed at home, the walk to it part of the list, its dark priced by
/// its fears ([`Laws::walk`]); or where the list ends, lying out there.
/// Each night is priced by what the head believes of the place: its cold
/// by the warmth it believes there, and `price` (the company and family
/// its night lacks there, [`super::worth::night_ties`]; lying out, what
/// its fears put on a night out, [`super::weigh::night_out_risk`]): the
/// readings the evening's plans made, read here of each list.
pub(super) struct Beds<'a> {
    /// Its bed at home and its warmth; `None`: it knows no way home.
    pub(super) home: Option<Night>,
    /// Whether a list may lie out where it ends (a child that lives by
    /// another's voice sleeps home, D69: a written piece, kept, A1b).
    pub(super) out: bool,
    /// Its home, where a list that lies out is read on to after its wake.
    pub(super) camp: Pos,
    /// Whether a place is within its camp: a list that ends there sleeps
    /// in its bed.
    pub(super) at_camp: &'a dyn Fn(Pos) -> bool,
    /// The warmth it believes at a place it would lie out at.
    pub(super) warmth: &'a dyn Fn(Pos) -> u32,
    /// What a night at a bed costs it beside its cold, lying out or not,
    /// in thousandths of a per mille of a day of need.
    pub(super) price: &'a dyn Fn(Pos, bool) -> i64,
}

impl Beds<'_> {
    /// The night a list is first read with: home, or where it stands.
    fn first(&self, here: Pos) -> Night {
        self.home.unwrap_or(Night {
            bed: here,
            warmth: (self.warmth)(here),
        })
    }
}

/// An objective of the course a weighing chose, after its first (the held
/// list, 23 December 2026; [`super::course`]): a piece of its winning
/// sequence, kept with what it is (its piece: what, where), why (the need
/// its kind serves), who offers it (its rival's proposer; `None`, what it
/// held) and what it expected of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Entry {
    pub(super) piece: Piece,
    /// Its rival's proposer; `None`: what it held.
    pub(super) step: Option<Step>,
    /// What the weighing read of it when it chose it ([`Expectation`]):
    /// the minutes of its walk and of its work to the state it wants, and
    /// the net it expected of it alone, at its chance.
    pub(super) expects: Expectation,
}

impl Entry {
    /// What tells it from another.
    pub(super) fn key(&self) -> Key {
        self.piece.key
    }

    /// An entry of `kind` at `at` expecting `expects`, for a test.
    #[cfg(test)]
    pub(super) fn test(kind: Kind, at: Pos, expects: i64) -> Self {
        Entry {
            piece: Piece::at(kind, at, 0),
            step: None,
            expects: Expectation::test((0, 0), expects),
        }
    }

    /// A gathering: its place is where it goes on.
    pub(super) fn gathers(&self) -> bool {
        matches!(self.piece.key.kind, Kind::Store)
            || (self.piece.key.kind == Kind::Eat && self.piece.kj != u64::MAX)
    }

    /// Its piece as its head reads it now: a gathering until what it
    /// wants now, by the light left; anything else as it was.
    pub(super) fn piece_now(&self, mind: &Mind) -> Piece {
        if !self.gathers() {
            return self.piece;
        }
        let store = self.piece.key.kind == Kind::Store;
        let want = want_kj(mind, store, self.piece.keeps);
        gather_at(mind, self.piece.kj, (self.piece.key.at, store, want))
            .in_arms(self.piece.kg_kj, mind)
            .doubted(self.piece.doubt)
            .keeping(self.piece.keeps)
    }
}

/// An objective that came back to its mind at a weighing with nothing
/// held (law 6 of the validated model, [`super::course`]): its piece as
/// read now, and the strength of its memory, in thousandths.
#[derive(Debug, Clone, Copy)]
pub(super) struct Recall {
    pub(super) piece: Piece,
    pub(super) strength: u64,
}

/// What the weighing chose: the counters, what to do first, the glance
/// and the rest of its course.
#[derive(Debug, Clone, Copy)]
pub(super) struct Weighed {
    pub(super) shade: Shade,
    pub(super) first: First,
    pub(super) glance: Glance,
    /// The first objective of its winning sequence, with what the
    /// weighing read of it (every objective holds its expectation, 23
    /// December 2026, [`super::expect`]); nothing of the group, staying.
    pub(super) first_entry: Entry,
    /// The objectives of its winning sequence after its first, in order
    /// (the held list).
    pub(super) rest: [Option<Entry>; 2],
    /// Its bed at home as its winning list reads it: its walk there from
    /// where the list ends. The thought keeps it when the list sleeps
    /// home, away from it ([`super::rank`]).
    pub(super) bed_entry: Option<Entry>,
    /// Whether its winning list sleeps in its bed at home; else where the
    /// list ends, lying out (weighing step 3, [`Beds`]).
    pub(super) sleeps_home: bool,
    /// Its winning list lying out against sleeping home, in per mille of
    /// a day of need (0 with one bed only): told with its turn.
    pub(super) out_over_home: i64,
    /// Its bed at home, away from it: its list's last objective, set by
    /// the thought ([`super::rank`]).
    pub(super) bed: Option<Pos>,
    /// What it held was an objective come back to its mind ([`Recall`]).
    pub(super) recalled: bool,
    /// An objective offered to come back did not pay its recall even
    /// fresh in its memory: its reason is gone.
    pub(super) recall_dead: bool,
    /// Its far moments decided: without them another list won; the
    /// nearest's thing (a measure).
    pub(super) far_decided: Option<super::noted::Noted>,
    /// Its winning list as counted and as its body's load would price
    /// it, when it carries something (a measure, [`super::heap`]).
    pub(super) loaded: Option<super::heap::Loaded>,
    /// An owner's loss weighed against one of its lists, and whether it
    /// decided (a measure, [`super::heap::against`]).
    pub(super) owner: Option<bool>,
    /// Its lists priced by its company, by day away from its home (D85
    /// amended, in shadow: a measure, read by no choice).
    pub(super) company: Option<CompanyWeighed>,
    /// The need its winner serves, if any.
    served: Option<usize>,
}

impl Weighed {
    /// A need whose answer was not weighed (lot S1, 15 December 2026): it
    /// wakes the mind when what its answer gained pays `lack`, what parted
    /// it from being weighed, unless the winner serves it. Before, a need
    /// with no answer weighed never woke it: a thirst under its line at the
    /// last thought rose unseen through a long gathering.
    pub(super) fn unweighed(&mut self, need: usize, lack: i64) {
        if self.served != Some(need) && self.glance.lack[need] == i64::MAX {
            self.glance.lack[need] = lack;
        }
    }

    /// Its glance beside a thought another step answered (lot P2 of the
    /// thought): what that answer did is not what the weighing would
    /// choose when its winner serves a need, so that need lacks nothing to
    /// win and wakes it as it rises.
    pub(super) fn glance_beside(&self) -> Glance {
        let mut glance = self.glance;
        if let (First::Rival(_), Some(need)) = (self.first, self.served) {
            glance.lack[need] = 0;
        }
        glance
    }
}

/// What the winner does first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum First {
    /// What it held goes on.
    Held,
    /// The rival of this proposer.
    Rival(Step),
    /// Nothing of the group: its usual life (the rank's other steps).
    Nothing,
}

/// The laws of a body at a thought, read once.
struct Laws<'a> {
    needs: &'a Needs,
    tiredness: Option<&'a Tiredness>,
    need: u64,
    /// The price of a minute, in thousandths of a per mille: what a
    /// minute brings now.
    minute: i64,
    tired_permille_per_hour: i64,
    /// Thirst rises, in thousandths of a point a minute; its hunger runs
    /// its course as it believes it ([`super::soi::HungerForm`], lot 2
    /// follow-up).
    thirst_rate: i64,
    hunger: super::soi::HungerForm,
    /// Its pressing hunger's course as it believes it
    /// ([`super::soi::PressForm`], felt hunger, 23 December 2026).
    press: super::soi::PressForm<'a>,
    kj_per_point: i64,
    kilotile: i64,
    detour: i64,
    m_per_hour: u32,
    light_min: u64,
    /// Its belief of the dark (D61's risk on a walk that ends past the
    /// light), and a tile's minutes at its pace, in millionths.
    /// The day's light, in minutes.
    day_light: u64,
    /// Its thirst's price ([`ThirstLaw`]), its hunger's ([`FoodLaw`]);
    /// the day's hunger's weight.
    thirst: ThirstLaw<'a>,
    food: FoodLaw,
    need_percent: i64,
    /// The hunger gauge's rise (its room to eat), points a day; its fever's
    /// burn, felt each minute, in per mille of a day of need (D68).
    hunger_per_day: i64,
    fever: i64,
    /// Its fears of a walk in the dark, by its caution, in per mille of
    /// its day of need, by the unit of their count (D, 15 December 2026,
    /// [`super::weigh::fear_parts`]): by the walk, and by the night (a walk
    /// pays its share of the night in the dark); read of each walk that
    /// reaches past the light, by the end of it farthest from its bed,
    /// once an end.
    dark: std::cell::RefCell<Vec<DarkRead>>,
    dark_of: &'a DarkOf<'a>,
    mind: &'a Mind,
    rules: &'a Content,
    /// Where the list read now sleeps, and its warmth there.
    night: std::cell::Cell<Night>,
    /// The night's cold of the season, points a day out of every warmth,
    /// and a point's relief, points a day (D66's price of the cold).
    cold_rise: i64,
    cold_relief: i64,
    /// The journée, for what its holders keep ([`Holds::least`]).
    today: u32,
    /// Read by the one weighing in shadow only (weighing step 5, 23
    /// December 2026): its stretches are cut at the body's key moments
    /// ([`Laws::to_line`]), and food gathered for its store is carried to
    /// its bed, worth the hunger it fills there ([`Laws::pot`]). Off, the
    /// weighing that decides reads as before.
    shadow: std::cell::Cell<bool>,
    cut: std::cell::Cell<bool>,
    /// The journées of a year of age, and today, for the age of one seen.
    per_year: u64,
    day: i64,
    /// The stretches it read, cut at key moments (a measure).
    stretches: std::cell::Cell<u32>,
    /// The load its walks are priced under, per mille of a full load: 0
    /// in every weighing (a falsity, named: the model
    /// `modele-possession-et-valeur-2026-12-25.md`, its lot 3 removes
    /// it); its body's own only while the measure of [`super::heap`]
    /// reads the lists again, changing no choice.
    load: std::cell::Cell<u32>,
    /// The body whose lists these are, where it stands, and what is at
    /// its hand there now, as it perceives it: a water, a heap it laid
    /// ([`Laws::hand`]).
    body: &'a Body,
    here: Pos,
    water_here: bool,
    heap_here: bool,
    /// What its stomach holds full as it believes it, in kilojoules
    /// (`u64::MAX`: nothing bounds it).
    stomach_kj: u64,
}

/// How a minute is spent, for its fatigue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spend {
    Walk,
    Gather,
    Hands,
    Rest,
    /// The act for two: awake, at an effort of gathering's order (D73).
    Act,
    /// Awake and still, waiting for a person: no minute of it is slept.
    Awake,
}

/// A sequence's state as it is projected.
#[derive(Debug, Clone, Copy)]
struct State {
    min: u64,
    pos: Pos,
    /// Thousandths of a point.
    thirst: i64,
    hunger: i64,
    /// The fat its body lacks (its exhaustion), in thousandths of a per
    /// mille of a day of need, now and at the thought less what it ate
    /// since (lot S2).
    urgency: i64,
    fat_owed: i64,
    carried: u64,
    share: u64,
    store_left: u64,
    /// What it gathered past what tonight asks, kJ at its chance, and the
    /// journées it believes it keeps (the least of its gatherings'): what
    /// the list leaves for its far moments ([`super::far`]).
    stored: u64,
    stored_keeps: u32,
    /// What it carried that the list laid, kJ ([`Kind::Lay`]); and
    /// whether the list lays what it carries when it comes to where it
    /// sleeps (the act « carry home and lay », [`Kind::Store`]).
    laid: u64,
    lays: bool,
    /// What its far moments added to its value ([`Laws::far`]).
    far: i64,
    /// What the loss of those it believes a thing of took from its
    /// value ([`super::heap::against`]).
    owed: i64,
    /// What it lacks at the thought and has not relieved yet: thirst in
    /// thousandths of a point, hunger in kilojoules. A sequence relieves
    /// what is lacking now; what its needs rise meanwhile is the price of
    /// time, not a relief: else a need left to grow would be worth more
    /// relieved later.
    thirst_owed: i64,
    hunger_owed: u64,
    /// What its liver lacks as it believes it goes, joules
    /// ([`super::soi::PressForm`]): with its gut, its pressing hunger, the
    /// one a minute of waiting weighs (felt hunger, 23 December 2026;
    /// `hunger` is its appetite, what it would eat). And its pressing
    /// hunger at the thought not relieved yet, thousandths of a point.
    liver: i64,
    press_owed: i64,
    /// Its gut as it believes it goes ([`super::soi::Gut`]).
    gut: super::soi::Gut,
    /// Its fatigues, and its need for sleep (held as it is: a
    /// simplification, named).
    spent: Spent,
    sleep: u32,
    fed: bool,
    /// What it eats in the sequence so far, in kilojoules: its stomach
    /// fuller by it ([`super::soi::Soi::stomach_room_kj`]).
    ate_kj: u64,
    /// Its meal is on: its hunger opened it and its satiety has not
    /// closed it ([`super::hand`], [`Laws::mouth`]).
    meal: bool,
    /// Thousandths of a per mille of a day of need.
    value: i64,
    /// The minutes priced since the door last read them, with their
    /// holders ([`Laws::entry`]).
    read: expect::Read,
}

/// No address: its body's rest is priced nowhere.
const NOWHERE: expect::Address = ((0, 0), (0, 0));

/// Where a deed done at `at` is kept.
fn at(at: Pos) -> expect::Address {
    ((0, 0), (at.x, at.y))
}

/// What a step does of a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Whole,
    ToStop,
    Rest,
    Again,
}

fn crop_of(rules: &Content, kind: &str, gives: Option<&str>) -> Option<usize> {
    rules
        .crops
        .iter()
        .position(|c| c.on == kind && gives.is_none_or(|g| g == c.gives))
}

/// The gathering piece of the plant `kind` at `at`: its rate and its end.
pub(super) fn gather(
    rules: &Content,
    mind: &Mind,
    (kind, gives): (&str, Option<&str>),
    (at, store, want_kj): (Pos, bool, u64),
) -> Piece {
    gather_at(mind, kj_per_hour(rules, kind, gives), (at, store, want_kj))
        .in_arms(kg_kj_of(rules, kind, gives), mind)
        .keeping(keeps_of(rules, mind, kind, gives))
}

/// The journées `mind` believes what the plant `kind` gives keeps (0:
/// it does not know).
pub(super) fn keeps_of(rules: &Content, mind: &Mind, kind: &str, gives: Option<&str>) -> u32 {
    crop_of(rules, kind, gives)
        .and_then(|i| super::store::crop_food(rules, i))
        .and_then(|food| mind.stores.keep(food))
        .map_or(0, |k| k.days)
}

/// A gathering at `kj` an hour at `at`, until what it wants, by the light
/// left.
pub(super) fn gather_at(mind: &Mind, kj: u64, (at, store, want_kj): (Pos, bool, u64)) -> Piece {
    let minutes = want_kj
        .saturating_mul(60)
        .checked_div(kj)
        .unwrap_or(0)
        .min(mind.light_umin / 1_000_000);
    Piece {
        key: Key {
            kind: if store { Kind::Store } else { Kind::Eat },
            at,
        },
        minutes,
        stop: minutes,
        kj,
        done: 0,
        doubt: 0,
        gain: 0,
        who: None,
        keeps: 0,
        kg_kj: 0,
        thing: None,
    }
}

/// The kilojoules a kilogram of what the plant `kind` gives holds (0: no
/// food of the content).
pub(super) fn kg_kj_of(rules: &Content, kind: &str, gives: Option<&str>) -> u32 {
    crop_of(rules, kind, gives)
        .and_then(|i| rules.material(&rules.crops[i].gives)?.food)
        .map_or(0, |f| f.energy_kj_per_kg)
}

impl Piece {
    /// What the head weighed is what the body does (25 December 2026): a
    /// gathering of a food of `kg_kj` kilojoules a kilogram ends where
    /// its arms are full, as its body has them now ([`Mind::room_g`]):
    /// its minutes bounded by what they take. Before, only a plant in
    /// sight was read so; a place remembered was weighed to all it
    /// wanted, three times what its arms took.
    pub(super) fn in_arms(mut self, kg_kj: u32, mind: &Mind) -> Self {
        self.kg_kj = kg_kj;
        // A gathering it eats of fills no arms while its mouth is open:
        // its satiety ends it (the outing as lived, 26 December 2026).
        if kg_kj > 0 && self.key.kind == Kind::Store {
            let room_kj = u64::from(mind.room_g) * u64::from(kg_kj) / 1000;
            self.minutes = self
                .minutes
                .min(room_kj.saturating_mul(60).checked_div(self.kj).unwrap_or(0));
            self.stop = self.minutes;
        }
        self
    }
}

/// What it wants of a gathering. To eat of: nothing sizes it (the outing
/// as lived, 26 December 2026): the light bounds it, and its visit ends
/// where its satiety closes its mouth ([`Laws::gather_lived`]). For
/// later, what a kilojoule more would still relieve: what tonight still
/// asks (the nearest moment, [`super::store::refresh_store`]) and what its
/// far moments lack of a food keeping `keeps` journées
/// ([`super::far::Fars::lacking`]). Past that, one more is worth nothing
/// by the weighing's own law: the piece ends there.
///
/// Before (26 December 2026): a gathering to eat of lasted its whole
/// appetite, a length its body never lives. Before (25 December 2026),
/// for later: what tonight asks alone, a ceiling written by us; the far
/// moment's lot removed it.
pub(super) fn want_kj(mind: &Mind, store: bool, keeps: u32) -> u64 {
    if store {
        mind.home_seen.1.saturating_add(mind.far.lacking(keeps))
    } else {
        u64::MAX
    }
}

/// What `id` holds before its thought, as a piece the weighing weighs:
/// the gathering, the gesture, a walk to gather, drink or eat. `store`:
/// what it does is for its store.
pub(super) fn held(
    world: &World,
    rules: &Content,
    food: &Food,
    body: &Body,
    mind: &Mind,
    store: bool,
) -> Held {
    let now = world.tick().0;
    let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
    let here = body.pos();
    if let Some(m) = body.making()
        && m.until.0 > now
    {
        let left = (m.until.0 - now) / per_minute;
        let full = u64::from(rules.needs.hands.gesture_minutes);
        return Held {
            piece: Some(Piece {
                key: Key {
                    kind: Kind::Gesture,
                    at: here,
                },
                minutes: left,
                stop: left,
                kj: 0,
                done: full.saturating_sub(left),
                doubt: 0,
                gain: 0,
                who: None,
                keeps: 0,
                kg_kj: 0,
                thing: None,
            }),
        };
    }
    let piece = match mind.doing {
        Doing::Gathering(aim) => {
            let Some(work) = body.work() else {
                return Held::default();
            };
            let kind = food.kinds.get(usize::from(aim.kind)).map(String::as_str);
            kind.map(|kind| {
                let mut p = gather(
                    rules,
                    mind,
                    (kind, Some(&*work.gives)),
                    (
                        here,
                        store,
                        want_kj(mind, store, keeps_of(rules, mind, kind, Some(&*work.gives))),
                    ),
                );
                // The plant in hand, seen: what it still bears.
                if let Some(crop) = work.crop
                    && let Some((_, grams)) =
                        world.ripe_of_crop(work.chunk, work.bearer.source, work.bearer.at, crop)
                {
                    let per_hour = u64::from(rules.crops[crop].per_hour_g.max(1));
                    p.stop = (u64::from(grams) * 60 / per_hour).min(p.minutes);
                }
                p
            })
        }
        Doing::ToGather(aim) => food
            .kinds
            .get(usize::from(aim.kind))
            .map(|kind| {
                gather(
                    rules,
                    mind,
                    (kind, None),
                    (
                        aim.at.tile(),
                        store,
                        want_kj(mind, store, keeps_of(rules, mind, kind, None)),
                    ),
                )
            })
            .map(|p| p.doubted(place_doubt(world, rules, mind, p.key.at))),
        Doing::ToDrink(place) => Some(Piece::at(Kind::Drink, place.stand, 0)),
        Doing::ToEat(_, at) => Some(Piece::at(Kind::Eat, at, u64::MAX)),
        // The act for two it went for or waits at: as it was offered.
        Doing::ToEmbrace(who) | Doing::Embracing(who) => {
            mind.embrace.kept.filter(|p| p.who == Some(who))
        }
        _ => None,
    };
    // Its project, held while nothing else is (decision lot 4): the walk
    // toward the home it chose, while it believes light is left.
    let piece = piece.or_else(|| {
        let goal = mind.goal?;
        let super::GoalTo::Home(to) = goal.to;
        (mind.light_umin >= 1_000_000 && !super::within(here, to, super::HOME_TILES))
            .then(|| Piece::project(to, goal.per_day))
    });
    Held { piece }
}

/// Its doubt of a place it gathers at (D66), with the content's `doubt`:
/// what its age took of its memory there (decision lot 3c,
/// [`super::belief::forgotten`]).
pub(super) fn place_doubt(world: &World, rules: &Content, mind: &Mind, at: Pos) -> u8 {
    if rules.needs.doubt.is_none() {
        return 0;
    }
    let per_year = world.calendar().days_per_cycle();
    super::belief::forgotten(
        mind,
        at,
        (place_side(rules), grove_side(rules)),
        today_u32(world),
        per_year / 4,
    )
}

impl<'a> Laws<'a> {
    fn of(
        world: &World,
        rules: &'a Content,
        body: &'a Body,
        mind: &'a Mind,
        offered_kj_per_hour: Option<u64>,
        (dark_of, night): (&'a DarkOf<'a>, Night),
    ) -> Self {
        let need = need_kj_per_day(rules, body).max(1);
        let season = world.time().season;
        let light_min =
            (1_440 * u64::from(rules.needs.night_from_percent.get(season)) / 100).max(1);
        let walk = mind.walk(rules);
        let n = &rules.needs;
        // What a minute brings now: the lesser of its usual and the best
        // gathering on offer (Charnov 1976; Niv et al. 2007).
        let usual = walk.day_worth * 1000 / light_min;
        let minute = offered_kj_per_hour.map_or(usual, |kj| usual.min(kj * 1_000_000 / need / 60));
        Laws {
            needs: n,
            tiredness: n.tiredness.as_ref(),
            need,
            minute: i64::try_from(minute).unwrap_or(i64::MAX),
            tired_permille_per_hour: i64::from(n.worth.tired_permille_per_hour),
            thirst_rate: mind.soi.thirst_day(world, rules) / 1_440,
            hunger: mind.soi.hunger_form(world, rules, body),
            press: mind.soi.press_form(rules, body),
            kj_per_point: i64::from(n.kj_per_hunger_point.max(1)),
            kilotile: i64::try_from(walk.kilotile).unwrap_or(i64::MAX),
            detour: i64::try_from(mind.carte.detour_permille()).unwrap_or(1000),
            m_per_hour: worth::m_per_hour(world, rules),
            light_min: mind.light_umin / 1_000_000,
            dark: std::cell::RefCell::new(Vec::new()),
            dark_of,
            mind,
            rules,
            day_light: light_min,
            thirst: ThirstLaw::of(
                world,
                rules,
                (Some(&mind.soi), i64::try_from(minute).unwrap_or(i64::MAX)),
                mind.loss_percent(rules),
            ),
            food: FoodLaw::of(world, rules, (body, &mind.soi), mind.loss_percent(rules)),
            need_percent: i64::from(n.worth.need_percent),
            hunger_per_day: i64::from(n.hunger_per_day.max(1)),
            fever: mind.soi.fever(rules, body),
            night: std::cell::Cell::new(night),
            cold_rise: i64::from(mind.soi.night_cold(rules, season)),
            cold_relief: i64::from(mind.soi.cold_relief(rules)),
            today: today_u32(world),
            shadow: std::cell::Cell::new(false),
            cut: std::cell::Cell::new(true),
            per_year: u64::from(world.calendar().days_per_age_year()),
            day: world.today(),
            stretches: std::cell::Cell::new(0),
            load: std::cell::Cell::new(0),
            body,
            here: body.pos(),
            water_here: super::water_by(world.map(), body.pos()).is_some(),
            heap_here: super::pooling::heap_at_hand(world, rules, body.pos(), mind).is_some(),
            stomach_kj: mind.soi.stomach_room_kj(rules, body, 1_000_000, 0),
        }
    }

    /// Whether a water is at its hand at `at` in a list: where it stands
    /// now, the water it perceives there; elsewhere, a bank it knows.
    fn at_water(&self, at: Pos) -> bool {
        if at == self.here {
            return self.water_here;
        }
        self.mind
            .water
            .values()
            .any(|w| (w.stand.x - at.x).abs() <= 1 && (w.stand.y - at.y).abs() <= 1)
    }

    /// Whether its heaps are at its hand at `at` in a list: where it
    /// stands now, a heap it laid within its hand's reach, as the world
    /// has it; elsewhere, where it sleeps, where a list lays what it
    /// carries ([`Kind::Lay`]'s reading, kept).
    fn at_heap(&self, at: Pos) -> bool {
        if at == self.here {
            return self.heap_here;
        }
        at == self.mind.ways.home
    }

    /// Whether its hunger is open in `s`, as it believes its body goes:
    /// its meal on, or the body's own law of a hunger opening
    /// ([`crate::Condition::hungry`]).
    fn open(&self, s: &State) -> bool {
        s.meal || self.press.level(s.liver, &s.gut) >= 1000 || self.hunger.opens(&s.gut)
    }

    /// Its mouth takes of `kj` at hand what its open hunger takes, and
    /// gives back what it ate: its meal goes on while it could take all
    /// of it, and closes where its satiety stops it.
    fn mouth(&self, s: &mut State, kj: u64, chance: i64) -> u64 {
        if kj == 0 || !self.open(s) {
            return 0;
        }
        let eaten = self.eat(self.body, s, kj, chance);
        s.meal = eaten == kj;
        eaten
    }

    /// The body's law inside a list (the outing as lived, 26 December
    /// 2026, [`super::hand`]): awake in `s`, a signal of its body open
    /// and its answer at hand, it takes it. Its thirst felt at a water,
    /// it drinks; its hunger open, it eats of its heap where the list
    /// stands at it, then of what it carries (D58's written order, kept).
    /// Every list is read with it, the one that stays as the others.
    /// Before, a list ate only by a piece of its own, and staying by a
    /// full heap relieved nothing.
    fn hand(&self, s: &mut State) {
        if self.needs.worth.thirst_felt(s.thirst) > 0 && self.at_water(s.pos) {
            s.thirst = 0;
            s.thirst_owed = 0;
        }
        if s.share > 0 && self.at_heap(s.pos) {
            s.share -= self.mouth(s, s.share, 100);
        }
        if s.carried > 0 {
            s.carried -= self.mouth(s, s.carried, 100);
        }
    }

    /// What it burns a day spending its minutes at `spend`, awake, as it
    /// believes.
    fn exertion(&self, spend: Spend, fed: bool) -> Exertion {
        match spend {
            Spend::Walk => Exertion::Walk {
                load_permille: self.load.get(),
                m_per_hour: self.m_per_hour,
            },
            Spend::Gather | Spend::Act => Exertion::Gather,
            Spend::Hands => Exertion::Hands,
            Spend::Rest | Spend::Awake => Exertion::Rest { asleep: false, fed },
        }
    }

    /// The minutes, `left` at most, to the next key moment of its body
    /// (weighing step 5, 23 December 2026): a need crossing a line of its
    /// body's own law, as it believes its body goes ([`super::soi`]). Its
    /// thirst beginning to be felt (`worth.thirst_felt_from`): the gap
    /// over its pace. Its pressing hunger felt, a whole point of its
    /// gauge ([`crate::Condition::hungry`]): found on its believed course,
    /// as the hour it foresees is ([`super::foresee`]). No line of ours.
    fn to_line(&self, s: &State, left: u64, spend: Spend) -> u64 {
        let mut next = left;
        let from = i64::from(self.needs.worth.thirst_felt_from) * 1000;
        if s.thirst < from && self.thirst_rate > 0 {
            let m = (from - s.thirst + self.thirst_rate - 1) / self.thirst_rate;
            next = next.min(u64::try_from(m).unwrap_or(left).max(1));
        }
        let burn = self.hunger.burn(Some(self.exertion(spend, s.fed)));
        let level = |m: u64| {
            self.press.level(
                self.press.after(s.liver, &s.gut, m),
                &self.hunger.after(&s.gut, m, burn),
            )
        };
        if level(0) < 1000 && level(next) >= 1000 {
            let (mut lo, mut hi) = (0, next);
            while hi - lo > 1 {
                let mid = lo + (hi - lo) / 2;
                if level(mid) >= 1000 {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            next = hi;
        }
        // Food at its hand: the moment its hunger opens, or, open and its
        // stomach full, the moment its stomach has room again by its own
        // step, a hundredth of it ([`crate::Condition::full`]).
        if s.carried > 0 || (s.share > 0 && self.at_heap(s.pos)) {
            let open_at = |m: u64| {
                let g = self.hunger.after(&s.gut, m, burn);
                self.press.level(self.press.after(s.liver, &s.gut, m), &g) >= 1000
                    || self.hunger.opens(&g)
            };
            let room_at = |m: u64| {
                self.mind
                    .soi
                    .stomach_room_kj(self.rules, self.body, s.min + m, s.ate_kj)
                    >= (self.stomach_kj / 100).max(1)
            };
            let first = |next: u64, at: &dyn Fn(u64) -> bool| {
                if !at(next) {
                    return next;
                }
                let (mut lo, mut hi) = (0, next);
                while hi - lo > 1 {
                    let mid = lo + (hi - lo) / 2;
                    if at(mid) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                hi
            };
            if !self.open(s) {
                next = first(next, &open_at);
            } else if s.hunger > 0 && self.stomach_kj != u64::MAX {
                next = first(next, &room_at);
            }
        }
        next.max(1)
    }

    /// The pot at its bed (weighing step 5, 23 December 2026; the model's
    /// § 2.3: food has one worth, the hunger it fills in the one who eats
    /// it): arrived at `bed`, the food it carries there fills its own
    /// hunger as it believes it then, and the hunger it imagines of those
    /// it believes sleep there ([`Others::lying_at`]), each through its
    /// tie, less what it saw on its heaps. Each kilojoule goes where it is
    /// worth the most (a point of a small body's hunger is fewer
    /// kilojoules); it is worth its share of that eater's day of need,
    /// through the tie, as food laid by was its share of its own day.
    /// One still nursed eats nothing of it. Simplifications, named: the
    /// fat's road of nobody is read; what it eats of it does not lower
    /// its hunger through the night.
    fn pot(&self, body: &Body, s: &mut State, others: &Others, own_day: i64) -> Tonight {
        let kj_point = u64::try_from(self.kj_per_point).unwrap_or(1).max(1);
        let per_year = self.per_year.max(1);
        // (size, tie, owed, group): itself, a small one, a grown one.
        let mut eaters: Vec<(u64, u64, u64, usize)> = Vec::with_capacity(6);
        let own = u64::try_from(s.hunger.max(0)).unwrap_or(0) * kj_point / 1000;
        let own_size = u64::from(body.condition().size_permille.max(1));
        eaters.push((own_size, 1000, own, 0));
        for o in others.lying_at(s.pos) {
            let age = u64::try_from(self.day - o.born).unwrap_or(0) * 1000 / per_year;
            if self.rules.needs.ages.is_infant(age) {
                continue;
            }
            let size = u64::from(o.size.max(1));
            let level = u64::try_from(o.hunger_after(own_day, s.min)).unwrap_or(0);
            let owed = level * kj_point / 1000 * size / 1000;
            let tie = u64::try_from(o.tie).unwrap_or(0);
            eaters.push((size, tie, owed, if o.size < 1000 { 1 } else { 2 }));
        }
        let mut asked = [0_u64; 3];
        for e in &eaters {
            asked[e.3] += e.2 * e.1 / 1000;
        }
        // By the worth of a kilojoule: its tie over its size.
        let mut order: Vec<usize> = (0..eaters.len()).collect();
        order.sort_by_key(|&i| (std::cmp::Reverse(eaters[i].1 * 1_000_000 / eaters[i].0), i));
        let (mut seen, mut carried) = (s.share, s.carried);
        let mut own_fed = own == 0;
        for i in order {
            let (size, tie, mut owed, _) = eaters[i];
            let from_seen = owed.min(seen);
            seen -= from_seen;
            owed -= from_seen;
            let eaten = owed.min(carried);
            carried -= eaten;
            owed -= eaten;
            // Its share of that eater's day of need, through the tie.
            let need = (self.need * size / 1000).max(1);
            let worth = u128::from(eaten) * 1_000_000 * u128::from(tie) / u128::from(need) / 1000;
            s.value += i64::try_from(worth).unwrap_or(i64::MAX);
            if i == 0 {
                own_fed = owed == 0;
            }
        }
        let small = |kj: u64| u32::try_from(kj).unwrap_or(u32::MAX);
        Tonight {
            to_bed: u32::try_from(s.min).unwrap_or(u32::MAX),
            // Its hunger open at its bed by its body's whole law
            // ([`crate::Condition::hungry`]; weighing step 6, 24 December
            // 2026): its pressing hunger felt, or its appetite outweighing
            // its satiety, both as it believes its gut goes. Before, the
            // pressing hunger alone: foreseen 16 % of the evenings, had
            // 47 % (seed 611).
            hungry: !own_fed
                && (self.press.level(s.liver, &s.gut) >= 1000 || self.hunger.opens(&s.gut)),
            thirsty: self.needs.worth.thirst_felt(s.thirst) > 0,
            bed: s.pos,
            carried_kj: small(s.carried),
            seen_kj: small(s.share),
            asked_kj: asked.map(small),
            wanted_kj: small(self.mind.home_seen.1),
        }
    }

    /// The cold of `minutes` of night at `warmth` thousandths spared, in
    /// thousandths of a per mille of its day of need: the season's night
    /// cold over those minutes, a point priced by the time its relief takes
    /// (D66, as the evening's plans price it).
    fn cold(&self, minutes: i64, warmth: u32) -> i64 {
        if self.cold_relief == 0 || minutes <= 0 {
            return 0;
        }
        let out = 1000 - i64::from(warmth.min(1000));
        minutes * self.cold_rise * out * 1000 / (1_440 * self.cold_relief)
    }

    /// The warmth it believes at `at` for the night: its bed's there, none
    /// elsewhere.
    fn warmth_at(&self, at: Pos) -> u32 {
        let night = self.night.get();
        if at == night.bed { night.warmth } else { 0 }
    }

    /// Its minutes of night between `from` and `to`.
    fn night_minutes(&self, from: u64, to: u64) -> i64 {
        i64::try_from(to.saturating_sub(from)).unwrap_or(0) - self.day_minutes(from, to)
    }

    /// The fatigue it feels in `s`, 0 to 100 (D61).
    fn felt(&self, s: &State) -> i64 {
        let deep = u32::try_from(s.spent.deep / SPENT_POINT).unwrap_or(100);
        i64::from(self.needs.worth.felt(s.sleep, deep))
    }

    /// What its thirst costs over `mi` minutes from `at` thousandths of a
    /// point, `slept_i` of them asleep, no drink in them.
    fn thirst_over(&self, at: i64, mi: i64, slept_i: i64) -> i128 {
        let top = 100_000 - at.min(100_000);
        let to_top = if self.thirst_rate > 0 {
            top / self.thirst_rate
        } else if top > 0 {
            i64::MAX
        } else {
            0
        };
        let at_top = (mi - to_top.min(mi)).min(slept_i);
        // Its thirst over the stretch is the area under its body's curve
        // from its level at the start to its level at the end
        // ([`ThirstLaw::over`]; 28 December 2026): the same hours without
        // a drink cost the same however a list cuts them. Before, the
        // whole stretch at its middle's level: the curve bends upwards
        // from its threshold, so one long stretch was read under its
        // pieces (seed 611, 547 minutes of light without a drink: staying
        // 248,885, the same hours with a gathering and the walk home
        // 351,500, the area 571,000 for both). At the gauge's top it
        // rises no more: those minutes at the top's price. Its minutes
        // awake, in their share of the stretch (a simplification, named:
        // a stretch is all light or all night but for a walk across the
        // fall of the night).
        let from = at.min(100_000);
        let to = (from + self.thirst_rate * mi).min(100_000);
        let top = i128::from(self.thirst.per_minute(100_000));
        let whole = if self.thirst_rate > 0 {
            // Its minutes rising are its rise over its pace, to the
            // fraction; the others at the top.
            let rate = i128::from(self.thirst_rate);
            (self.thirst.over(from, to, to - from)
                + (i128::from(mi) * rate - i128::from(to - from)) * top)
                / rate
        } else {
            i128::from(mi) * i128::from(self.thirst.per_minute(from))
        };
        whole * i128::from(mi - slept_i) / i128::from(mi.max(1)) + i128::from(at_top) * top
    }

    /// `m` minutes pass: each need it does not serve rises and weighs by
    /// its own curve, the two summed; an effort is paid at the fatigue it
    /// feels, and its fatigues move by its body's law.
    #[allow(
        clippy::too_many_lines,
        reason = "a stretch read whole: cut at its body's moments, each need priced along it"
    )]
    fn pass(&self, s: &mut State, m: u64, spend: Spend, by: (Holder, expect::Address)) {
        if m == 0 {
            return;
        }
        if self.cut.get() {
            // The one weighing in shadow: read from key moment to key
            // moment of its body (weighing step 5).
            self.cut.set(false);
            let mut left = m;
            while left > 0 {
                // Awake, its body takes what is at its hand ([`Laws::hand`]).
                if spend != Spend::Rest || self.day_minutes(s.min, s.min + 1) > 0 {
                    self.hand(s);
                }
                let step = self.to_line(s, left, spend).min(left);
                self.pass(s, step, spend, by);
                self.stretches.set(self.stretches.get() + 1);
                left -= step;
            }
            self.cut.set(true);
            return;
        }
        s.read.priced(m, by);
        let mi = i64::try_from(m).unwrap_or(i64::MAX);
        // Its minutes of light: a minute of night is priced by the sleep
        // it brings or loses, not the day's usual (P1).
        let dm = self.day_minutes(s.min, s.min + m);
        // Its minutes of night not spent at an effort are slept, the
        // others awake; a night's minute walked is a minute's sleep lost.
        let night = m.saturating_sub(u64::try_from(dm).unwrap_or(0));
        let slept = if spend == Spend::Rest { night } else { 0 };
        // What it burns meanwhile, by what it does, as it believes.
        let exertion = self.exertion(spend, s.fed);
        let awake = self.hunger.burn(Some(exertion));
        let asleep = self.hunger.burn(Some(Exertion::Rest {
            asleep: true,
            fed: s.fed,
        }));
        let slept_i = i64::try_from(slept).unwrap_or(0);
        let burn = (awake * (mi - slept_i) + asleep * slept_i) / mi.max(1);
        // The same time costs the same in every list (the trial « même
        // temps, même coût », 25 December 2026): a stretch pays the sum
        // of what each of its instants costs, its needs read along it;
        // before, its minutes × the price of its middle, and the pain's
        // curve bending upwards, one long stretch paid less than the
        // same minutes cut in several.
        // Thirst: a minute of light weighs its price at its felt level
        // (lot S1, 15 December 2026; before, its felt level ×
        // need_percent).
        // A need is felt awake, not asleep (the body's law: lot S1 for its
        // thirst, the felt hunger for its hunger; the projection, 23
        // December 2026: before, felt by the light, and a walk in the
        // night cost no thirst while the same walk at dawn did). Its
        // minutes at the loss that kills weigh asleep too: its death does
        // not wait for the wake (a need reaching its death inside a list
        // is that list's cost, a truth of the body; before, the closed
        // form of what a sequence left lacking carried it).
        let awake_min = mi - slept_i;
        let thirst = self.thirst_over(s.thirst, mi, slept_i);
        let share = |whole: i128| whole * i128::from(awake_min) / i128::from(mi.max(1));
        // The pressing hunger, felt (E, 15 December 2026; lot S2, 16
        // December 2026, [`FoodLaw`]; felt hunger, 23 December 2026:
        // before, its appetite): a minute weighs its felt level ×
        // need_percent, felt from the first point (the hunger hormone rises
        // towards the meal, Cummings et al. 2001); its exhaustion, its fat spent, priced as a
        // pain of its level. Its fever's burn, felt (D68). Its felt level
        // summed minute by minute along the stretch (what its liver lacks
        // then, with its stomach as it goes, stilled by its thirst then),
        // twice over (the trapeze's halves kept whole).
        // Read while it can still move: its thirst felt whole stills it
        // for good, and its liver empty with its thirst held, it stays.
        let felt_at = |k: u64| {
            let ki = i64::try_from(k).unwrap_or(i64::MAX);
            let press = self.press.level(
                self.press.after(s.liver, &s.gut, k),
                &self.hunger.stomach_after(&s.gut, k),
            );
            let dry = self
                .needs
                .worth
                .thirst_felt((s.thirst + self.thirst_rate.saturating_mul(ki)).min(100_000));
            (i128::from(self.food.day_felt(press, dry)), press, dry)
        };
        let mut felt_twice: i128 = 0;
        if awake_min > 0 {
            let mut at = felt_at(0);
            let mut k = 0;
            while k < m && at.2 < 100_000 {
                if at.1 >= 100_000 && self.thirst_rate <= 0 {
                    felt_twice += 2 * at.0 * i128::from(m - k);
                    break;
                }
                let next = felt_at(k + 1);
                felt_twice += at.0 + next.0;
                at = next;
                k += 1;
            }
        }
        let lean_to = s.urgency + mi * 1_000_000 / 1_440;
        let hunger = i128::from(self.minute)
            * (i128::from(self.need_percent) * share(felt_twice) / 20
                + i128::from(awake_min) * i128::from(self.fever) * 1000)
            / 1_000_000
            + self.food.over(s.urgency, lean_to, (awake_min, mi));
        s.value -= i64::try_from(thirst + hunger).unwrap_or(i64::MAX);
        // Its sleep need moves (P1, 14 December 2026; held before), by
        // its minutes slept and awake.
        let soi = &self.mind.soi;
        let awake = soi.sleep_after(self.rules, s.sleep, false, m - slept);
        s.sleep = soi.sleep_after(self.rules, awake, true, slept);
        if self.tiredness.is_some() {
            // Its effort tires it and its rest restores it as it believes
            // (lot 2): the law's form, its short and deep fatigue each at
            // its own pace.
            if slept > 0 {
                soi.spend(
                    self.rules,
                    &mut s.spent,
                    Exertion::Rest {
                        asleep: true,
                        fed: s.fed,
                    },
                    slept,
                );
            }
            if !matches!(spend, Spend::Rest | Spend::Awake) {
                // D61: an hour of effort, tired_permille_per_hour at full
                // fatigue felt.
                s.value -= mi * self.tired_permille_per_hour * 1000 * self.felt(s) / 100 / 60;
            }
            soi.spend(self.rules, &mut s.spent, exertion, m - slept);
        }
        s.thirst = (s.thirst + self.thirst_rate * mi).min(100_000);
        let (rise, gut) = self.hunger.rise(&s.gut, m, burn);
        s.hunger = (s.hunger + rise).clamp(0, 100_000);
        s.liver = self.press.after(s.liver, &s.gut, m);
        s.gut = gut;
        s.urgency += mi * 1_000_000 / 1_440;
        s.min += m;
    }

    /// The straight line to `to` times its learnt detour, in tiles; to its
    /// camp, the walk home it believes, as the evening's plans read it
    /// ([`Mind::walk_home`]: the time it lived, with its doubt).
    fn tiles(&self, from: Pos, to: Pos) -> u64 {
        if to == self.mind.ways.home && from != to {
            return self.mind.walk_home(self.rules, from);
        }
        let straight = u64::try_from(far(from, to).isqrt()).unwrap_or(0);
        straight * u64::try_from(self.detour).unwrap_or(1000) / 1000
    }

    /// Where a gathering at `at` is kept: its grove (the unit a place is
    /// judged by).
    fn grove(&self, at: Pos) -> expect::Address {
        ((0, 0), place_of(at, grove_side(self.rules)))
    }

    /// A gathering of `minutes` at `rate` kilojoules an hour at `at`, as
    /// it believes it now: the minutes it gathers, its rate, and who
    /// priced them. What it spent in that grove without what it wanted is
    /// the least it expects to spend for it ([`super::expect`]): the same
    /// yield over those minutes, a lower rate. Its place prices it to what
    /// it wants; the light left cutting it short, the sky does, and
    /// nothing is read to its state.
    fn gathering(
        &self,
        s: &State,
        (minutes, rate): (u64, u64),
        at: Pos,
    ) -> (u64, u64, (Holder, expect::Address)) {
        let grove = self.grove(at);
        let least = self.mind.expect.of(Holder::Place).least(grove, self.today);
        let (minutes, rate) = if least > minutes && minutes > 0 {
            (least, rate * minutes / least)
        } else {
            (minutes, rate)
        };
        let light = self.light_left(s.min);
        if minutes >= light {
            (light, rate, (Holder::Sky, NOWHERE))
        } else {
            (minutes, rate, (Holder::Place, grove))
        }
    }

    /// An objective of a list, read as the list reaches it (the one door,
    /// [`super::expect`]): `p` done from where `s` stands, with what the
    /// projection priced of it and its `net`.
    fn entry(
        &self,
        ctx: (&World, &Content, &Body),
        s: &mut State,
        (p, part): (&Piece, Part),
        (step, net): (Option<Step>, i64),
    ) -> Entry {
        s.read = expect::Read::default();
        self.piece(ctx, s, p, part);
        Entry {
            piece: *p,
            step,
            expects: Expectation::read(s.read, net),
        }
    }

    /// It walks to `to`: the straight line times its learnt detour, at its
    /// pace, its energy as it felt it. Its minutes past the light left are
    /// priced as the evening's plans price the walk home
    /// ([`super::weigh::plans`]): its fears of the walk, by its caution,
    /// by the unit of their count (D, 15 December 2026): the dark's whole,
    /// the beasts' in the share of the night those minutes are
    /// ([`super::weigh::dark_share`]). Without the beliefs, nothing: the
    /// ignorant make the error.
    fn walk(&self, world: &World, rules: &Content, body: &Body, s: &mut State, to: Pos) {
        let tiles = self.tiles(s.pos, to);
        if tiles == 0 {
            return;
        }
        // The slope between its ends, on the straight line (M2 of
        // « apprendre », lot 2: the world's law, Tobler and Minetti; the
        // ground between read as one grade, a simplification, named).
        let (pace, effort) = slope_of(world, (s.pos, to));
        // Its walk home is the time it lived it, its slopes in it (the
        // way home is the way lived, 17 December 2026): no slope again.
        let pace = if to == self.mind.ways.home && s.pos != to {
            1000
        } else {
            pace
        };
        let by_day = worth::walk_minutes(world, rules, body, tiles) * 1000 / u64::from(pace.max(1));
        // Its minutes past the light are walked at its pace in the dark as
        // it learnt it ([`super::weigh::dark_minutes`], as the evening's
        // plans and its hour home read them; 23 December 2026: before, at
        // its day's pace, a walk in the dark weighed half as long as it
        // would live it). Its light read over the walk at its day's pace
        // (a simplification, named).
        let light = u64::try_from(self.day_minutes(s.min, s.min + by_day)).unwrap_or(0);
        let dark_min = super::weigh::dark_minutes(self.mind, (by_day, light));
        let m = by_day.min(light) + dark_min;
        // What it spent on this way without arriving is the least it
        // expects of it ([`super::expect`]).
        // Kept by where it goes, wherever it sets off from: set off again
        // from another place, it has still not arrived.
        let way = (Holder::Way, at(to));
        let m = m.max(self.mind.expect.of(Holder::Way).least(way.1, self.today));
        if dark_min > 0 {
            // Read of this walk, by the end of it farthest from its bed.
            let night = self.night.get();
            let bed = night.bed;
            let end = if super::far(to, bed) >= super::far(s.pos, bed) {
                to
            } else {
                s.pos
            };
            let known = self
                .dark
                .borrow()
                .iter()
                .find(|(p, _)| *p == (end, bed))
                .map(|r| r.1);
            let (by_walk, by_night) = known.unwrap_or_else(|| {
                let read = (self.dark_of)(end, night);
                self.dark.borrow_mut().push(((end, bed), read));
                read
            });
            s.value -=
                by_walk * 1000 + by_night * super::weigh::dark_share(world, self.mind, dark_min);
            // Walking in the night, no fire warms it.
            s.value -= self.cold(i64::try_from(dark_min).unwrap_or(0), 0);
        }
        self.pass(s, m, Spend::Walk, way);
        s.value -=
            i64::try_from(tiles).unwrap_or(i64::MAX) * self.kilotile * i64::from(effort) / 1000;
        s.pos = to;
    }

    /// It eats `kj` at most: what its appetite takes, and what it
    /// believes its stomach will take when it is there
    /// ([`super::soi::Soi::stomach_room_kj`], lot 2).
    fn eat(&self, body: &Body, s: &mut State, kj: u64, chance: i64) -> u64 {
        let appetite = u64::try_from(s.hunger.max(0) * self.kj_per_point / 1000).unwrap_or(0);
        let room = self
            .mind
            .soi
            .stomach_room_kj(self.rules, body, s.min, s.ate_kj);
        let eaten = kj.min(appetite).min(room);
        s.ate_kj = s.ate_kj.saturating_add(eaten);
        let permille = i64::try_from(eaten * 1_000_000 / self.need).unwrap_or(i64::MAX);
        let relieved = eaten.min(s.hunger_owed);
        s.hunger_owed -= relieved;
        // A meal is worth the day's hunger it stills: felt each minute
        // after it, and what it would cost left to its next answer
        // ([`Laws::after`]); at its chance (E, 15 December 2026: one law
        // for every need; before, its kilojoules as days of need, whatever
        // the fat it held).
        // Lot S2: its day's hunger stilled at once, and off its fat
        // lacking, its exhaustion.
        // Its hunger as the meal leaves it, by its believed course: its
        // gut fuller, at its chance.
        let mut fed = s.gut;
        self.mind.soi.gut_ate(
            self.rules,
            body,
            &mut fed,
            eaten * u64::try_from(chance.clamp(0, 100)).unwrap_or(0) / 100,
        );
        s.hunger = (s.hunger + self.hunger.level(&fed) / 1000 - self.hunger.level(&s.gut) / 1000)
            .clamp(0, 100_000);
        // Its pressing hunger stilled at once by what its stomach holds.
        let stilled = self.press.level(s.liver, &s.gut) - self.press.level(s.liver, &fed);
        s.press_owed = (s.press_owed - stilled).max(0);
        s.gut = fed;
        s.urgency = (s.urgency - permille * chance / 100).max(0);
        s.fat_owed = (s.fat_owed - permille * chance / 100).max(0);
        if eaten > 0 {
            s.fed = true;
        }
        eaten
    }

    /// The piece `p` done, whole or a part of it.
    fn piece(
        &self,
        (world, rules, body): (&World, &Content, &Body),
        s: &mut State,
        p: &Piece,
        part: Part,
    ) {
        if p.key.kind == Kind::Project {
            self.project((world, rules, body), s, p);
            return;
        }
        self.walk(world, rules, body, s, p.key.at);
        let chance = 100 - i64::from(p.doubt) / 2;
        let minutes = match part {
            Part::Whole | Part::Again => p.minutes,
            Part::ToStop => p.stop,
            Part::Rest => p.minutes.saturating_sub(p.stop),
        };
        match p.key.kind {
            Kind::Drink => {
                // A drink is worth the thirst it stills: felt each minute
                // after it, and what it would cost left to its next answer
                // ([`Laws::after`]); at its chance (E, 15 December 2026:
                // one law for every need).
                s.thirst_owed = s.thirst_owed * (100 - chance) / 100;
                s.thirst = s.thirst * (100 - chance) / 100;
            }
            Kind::EatHearth => {
                let eaten = self.eat(body, s, s.share, chance);
                s.share -= eaten;
            }
            Kind::Eat if p.kj == u64::MAX => {
                let eaten = self.eat(body, s, u64::MAX, chance);
                // Using a thing is weighed with what it does to those it
                // believes it of (law 3 of the belonging, D82).
                if let Some(item) = p.thing {
                    let owed = super::heap::against(world, rules, (body, self.mind), item, eaten)
                        * chance
                        / 100;
                    s.value -= owed;
                    s.owed += owed;
                }
            }
            Kind::Eat => {
                // A gathering it eats of, read as its body lives it (the
                // outing as lived, 26 December 2026): its mouth eats as
                // its hands pick, and the visit ends where its satiety
                // closes its mouth, the bell its body already lives
                // ([`super::going`]: sated, it thinks); what its mouth
                // left is in its arms. Before, the meal was read after
                // the whole gathering, often at nightfall where it was
                // worth nothing, and the gathering lasted its whole
                // appetite.
                let (minutes, rate, place) = self.gathering(s, (minutes, p.kj), p.key.at);
                let left = self.gather_lived(s, (minutes, rate, place), chance, None);
                s.carried += left * u64::try_from(chance.clamp(0, 100)).unwrap_or(0) / 100;
            }
            Kind::Store => self.store(s, p, minutes, chance),
            Kind::Gesture => {
                let m = if part == Part::Again {
                    p.minutes + p.done
                } else {
                    minutes
                };
                self.pass(s, m, Spend::Hands, (Holder::Gesture, at(p.key.at)));
                // No worth of the gesture is kept: its time, at the price
                // of a minute (a simplification, named).
                if part != Part::ToStop || p.stop == p.minutes {
                    s.value += i64::try_from(p.minutes + p.done).unwrap_or(0) * self.minute;
                }
            }
            Kind::Way => {
                // What its count says the way is worth, at its chance, for
                // its act's minutes (lot 1 of « apprendre », 16 December
                // 2026: the kept deed weighed as everything else; before,
                // done by the written rank whenever its hands lacked what
                // it gives).
                let count = (Holder::Count, at(p.key.at));
                let least = self
                    .mind
                    .expect
                    .of(Holder::Count)
                    .least(count.1, self.today);
                self.pass(s, minutes.max(least), Spend::Hands, count);
                if part != Part::ToStop || p.stop == p.minutes {
                    s.value += p.gain * chance / 100;
                }
            }
            Kind::Embrace => {
                // The act for two: its minutes by the person, whose past
                // answers are the least it expects to wait again (one
                // more holder, [`super::expect`]); worth the desire it
                // calms, at its chance.
                let Some(who) = p.who else {
                    return;
                };
                let person = (Holder::Person, expect::person(who));
                let least = self
                    .mind
                    .expect
                    .of(Holder::Person)
                    .least(person.1, self.today);
                // Awake all along, the night too: its wait still, the
                // act at its effort.
                self.pass(s, least.saturating_sub(minutes), Spend::Awake, person);
                self.pass(s, minutes, Spend::Act, person);
                if part != Part::ToStop || p.stop == p.minutes {
                    s.value += p.gain * chance / 100;
                }
            }
            Kind::Lay => {
                // Come to where it sleeps (the walk above), what it
                // carries is laid: left there for its far moments
                // ([`Laws::far`]), and at hand for its meal there. The
                // laying's own minutes are not read (a simplification,
                // named).
                s.laid = s.laid.saturating_add(s.carried);
                s.share = s.share.saturating_add(s.carried);
                s.carried = 0;
            }
            Kind::Project | Kind::Endure | Kind::Bed | Kind::Beside => {}
        }
    }

    /// A gathering of `rate` kilojoules an hour as its body lives it, for
    /// `cap` minutes at most (the outing as lived, 26 December 2026; the
    /// project lead: « on mange en cueillant et on ramène les surplus »):
    /// while its hunger is open its mouth takes first of what its hands
    /// pick ([`Laws::mouth`]), the rest goes to its arms. `arms`: it
    /// gathers until its arms hold that much; none, until its satiety
    /// closes its mouth. Gives back what its arms hold of it. Its mouth
    /// open, it is read by the step of its gauge, the time its hands take
    /// a point of it (no step of ours).
    fn gather_lived(
        &self,
        s: &mut State,
        (cap, rate, place): (u64, u64, (Holder, expect::Address)),
        chance: i64,
        arms: Option<u64>,
    ) -> u64 {
        let point = u64::try_from(self.kj_per_point).unwrap_or(1).max(1);
        let burn = self.hunger.burn(Some(Exertion::Gather));
        // No gathering outlasts a day's light.
        let (mut left, mut picked, mut held) = (cap.min(self.day_light), 0_u64, 0_u64);
        while left > 0 && rate > 0 && arms.is_none_or(|a| held < a) {
            let step = if self.open(s) {
                (point * 60).div_ceil(rate).clamp(1, left)
            } else {
                let Some(arms) = arms else {
                    break;
                };
                // Its mouth closed: to its arms' fill, or to the moment
                // its hunger opens again.
                let fill = ((arms - held) * 60).div_ceil(rate).clamp(1, left);
                let open_at = |m: u64| {
                    let g = self.hunger.after(&s.gut, m, burn);
                    self.press.level(self.press.after(s.liver, &s.gut, m), &g) >= 1000
                        || self.hunger.opens(&g)
                };
                if open_at(fill) {
                    let (mut lo, mut hi) = (0, fill);
                    while hi - lo > 1 {
                        let mid = lo + (hi - lo) / 2;
                        if open_at(mid) {
                            hi = mid;
                        } else {
                            lo = mid;
                        }
                    }
                    hi
                } else {
                    fill
                }
            };
            self.pass(s, step, Spend::Gather, place);
            picked += rate * step;
            let kj = picked / 60;
            picked %= 60;
            let eaten = self.mouth(s, kj, chance);
            if arms.is_none() && eaten < kj {
                // Its satiety closed its mouth: the visit's bell.
                return held + kj - eaten;
            }
            held += kj - eaten;
            left -= step;
        }
        arms.map_or(held, |a| held.min(a))
    }

    /// A gathering for its store done for `minutes` at its chance: what
    /// tonight still asks, and the rest left for its far moments.
    fn store(&self, s: &mut State, p: &Piece, minutes: u64, chance: i64) {
        // Read as its body lives it (the outing as lived, 26 December
        // 2026): its hunger open, its mouth eats first of what its hands
        // pick, and the gathering goes on until its arms hold what the
        // piece wanted, the light bounding it. Before, a gathering for
        // its store fed nobody on the way.
        let (minutes, rate, place) = self.gathering(s, (minutes, p.kj), p.key.at);
        let wanted = rate * minutes / 60;
        let cap = self.light_left(s.min).max(minutes);
        let all = self.gather_lived(s, (cap, rate, place), chance, Some(wanted));
        if self.shadow.get() {
            // The one weighing in shadow: carried to its bed, worth
            // the hunger it fills there ([`Laws::pot`]).
            s.carried += all * u64::try_from(chance.clamp(0, 100)).unwrap_or(0) / 100;
            return;
        }
        // What tonight still asks of it is worth its share of a
        // day of need, the nearest moment; the rest is left for
        // its far moments, worth what they give it at the list's
        // end ([`Laws::far`]). Before (25 December 2026): past
        // what tonight asks, worth nothing (the « tonight » cap).
        // The act is « carry home and lay »: what it holds is
        // laid when the list comes to where it sleeps
        // ([`Laws::far`]).
        s.lays = true;
        let kj = all.min(s.store_left);
        s.store_left -= kj;
        let permille = i64::try_from(kj * 1_000_000 / self.need).unwrap_or(i64::MAX);
        s.value += permille * chance / 100;
        let rest = (all - kj) * u64::try_from(chance.clamp(0, 100)).unwrap_or(0) / 100;
        if rest > 0 {
            s.stored_keeps = if s.stored == 0 {
                p.keeps
            } else {
                s.stored_keeps.min(p.keeps)
            };
            s.stored += rest;
        }
    }

    /// Its project walked (decision lot 4): toward the home it chose while
    /// the light holds, the night falling first on the straight line. A
    /// journée sooner there is worth what the project is worth a journée
    /// (Sutton, Precup and Singh 1999: leaving today or tomorrow differ by
    /// the day): arrived today, all of it; short of it, the share of a
    /// journée's walk it walked (a simplification, named: the arrival
    /// comes that much sooner).
    fn project(&self, (world, rules, body): (&World, &Content, &Body), s: &mut State, p: &Piece) {
        let tiles = self.tiles(s.pos, p.key.at);
        let left = self.light_left(s.min);
        if tiles == 0 || left == 0 {
            return;
        }
        let full = worth::walk_minutes(world, rules, body, tiles).max(1);
        let walked = if full <= left {
            tiles
        } else {
            tiles * left / full
        };
        if walked == 0 {
            return;
        }
        let to = if walked == tiles {
            p.key.at
        } else {
            toward(s.pos, p.key.at, (walked, tiles))
        };
        self.walk(world, rules, body, s, to);
        let day_tiles = (tiles * self.day_light / full).max(1);
        s.value += if walked == tiles {
            p.gain
        } else {
            p.gain * i64::try_from(walked.min(day_tiles)).unwrap_or(0)
                / i64::try_from(day_tiles).unwrap_or(1)
        };
    }

    /// What a point more of its pressing hunger adds to a meal's worth
    /// (the glance): a point of it felt, stilled by its ketosis (felt
    /// hunger, 23 December 2026: before, a point of its appetite, with the
    /// share of its road's death a point more of food walked back; a
    /// point more that presses is no more food eaten).
    fn hunger_per_point(&self) -> i64 {
        1_000_000 / self.hunger_per_day * (1_000_000 - self.food.ketosis) / 1_000_000
    }

    /// It rests where it stands until `until`: its needs go on rising, its
    /// body rests, its minutes of night are slept at the warmth it believes
    /// there; nothing earned, nothing relieved (the projection, 23 December
    /// 2026: a list that stays relieves nothing by itself; before, the
    /// minutes of light it sat earned a gathering's minute, the price of
    /// time, and staying beat a meal by that credit). Read at its key
    /// moments: the fall of the night, the dawn, the next fall.
    fn rest_to(&self, s: &mut State, until: u64) {
        let dawn = self.dawn();
        for key in [self.light_min, dawn, dawn + self.day_light, until] {
            let to = key.min(until);
            if to <= s.min {
                continue;
            }
            s.value -= self.cold(self.night_minutes(s.min, to), self.warmth_at(s.pos));
            self.pass(s, to - s.min, Spend::Rest, (Holder::Body, NOWHERE));
        }
    }

    /// Tomorrow's dawn, in minutes from the thought: its light left, then
    /// the season's night.
    fn dawn(&self) -> u64 {
        self.light_min + 1_440 - self.day_light.min(1_440)
    }

    /// The minutes from `from` to `to` that the light holds, today's left
    /// and tomorrow's: a minute of night brings its sleep (P1).
    fn day_minutes(&self, from: u64, to: u64) -> i64 {
        let dawn = self.dawn();
        let within = |a: u64, b: u64| to.min(b).saturating_sub(from.max(a));
        i64::try_from(within(0, self.light_min) + within(dawn, dawn + self.day_light)).unwrap_or(0)
    }

    /// The light left at `at`, in minutes: today's, or tomorrow's past its
    /// dawn.
    fn light_left(&self, at: u64) -> u64 {
        let dawn = self.dawn();
        if at < self.light_min {
            self.light_min - at
        } else if at >= dawn {
            (dawn + self.day_light).saturating_sub(at)
        } else {
            0
        }
    }

    /// To tonight's bed, in the light when it can: it rests where it
    /// stands until the last minute that reaches its bed before the night
    /// falls, then walks there; the night fallen, it walks now, the dark
    /// paid by its walk ([`Laws::walk`]).
    fn to_bed(&self, (world, rules, body): (&World, &Content, &Body), s: &mut State) {
        let bed = self.night.get().bed;
        if s.pos == bed {
            return;
        }
        let walk = worth::walk_minutes(world, rules, body, self.tiles(s.pos, bed));
        self.rest_to(s, self.light_min.saturating_sub(walk));
        self.walk(world, rules, body, s, bed);
    }

    /// The far moments at the list's end (the far moment's lot, 25
    /// December 2026, [`super::far`]): what it leaves that will still be
    /// there is worth the need relieved then, at the moment's chance,
    /// faded by its patience; against what it would leave doing nothing
    /// (`base`), so a list that leaves nothing more adds nothing.
    ///
    /// What is held is not yet laid (25 December 2026): the list leaves
    /// what it had laid, what it laid of what it carried ([`Kind::Lay`]),
    /// and, when it sleeps where it lays (`home`), what the act « carry
    /// home and lay » brought there in its arms ([`Kind::Store`]).
    /// Before, all it carried counted as laid, whatever the list did.
    fn far(&self, s: &mut State, base: i64, home: bool) {
        if self.mind.far.is_empty() {
            return;
        }
        // What the list laid went to its heaps there (`share`): what it
        // had laid is the rest.
        let old = s.share.saturating_sub(s.laid);
        let comes = home && s.lays;
        let laid = s.laid.saturating_add(if comes { s.carried } else { 0 });
        let new = if comes {
            (s.stored, s.stored_keeps)
        } else {
            (0, 0)
        };
        let v = self.mind.far.worth(self.need, (old, laid), new) - base;
        s.value += v;
        s.far += v;
    }

    /// At tomorrow's wake: the fatigue it wakes with is lived through
    /// tomorrow's light (D61's weights; P1: the fatigue it lies down with
    /// is lived through tomorrow's light; the projection, 23 December
    /// 2026: read at the wake, every list's; before, at the end of the
    /// longest sequence, over the light its day still held).
    fn wake(&self, s: &mut State) {
        self.rest_to(s, self.dawn());
        if self.tiredness.is_none() {
            return;
        }
        let light = i64::try_from(self.day_light).unwrap_or(0);
        s.value -= light * self.tired_permille_per_hour * 1000 * self.felt(s) / 100 / 60;
    }
}

/// A rival's bound: what it relieves at today's level, less the straight
/// walk's energy; a gathering, at most what it lacks; a piece looked for,
/// at its chance.
pub(super) fn bound(
    (world, rules): (&World, &Content),
    body: &Body,
    mind: &Mind,
    piece: &Piece,
) -> i64 {
    let c = body.condition();
    let need = need_kj_per_day(rules, body).max(1);
    let kilotile = i64::try_from(mind.walk(rules).kilotile).unwrap_or(i64::MAX);
    let detour = i64::try_from(mind.carte.detour_permille()).unwrap_or(1000);
    let (_, effort) = slope_of(world, (body.pos(), piece.key.at));
    let walk =
        far(body.pos(), piece.key.at).isqrt() * detour / 1000 * kilotile * i64::from(effort) / 1000;
    let appetite = u64::from(c.hunger.points()) * u64::from(rules.needs.kj_per_hunger_point);
    // A meal: its kilojoules as days of need, and the share of its road's
    // death they walk back (lot S2, [`FoodLaw::relief`]).
    let law = FoodLaw::of(world, rules, (body, &mind.soi), mind.loss_percent(rules));
    let lean = mind.soi.lean(rules, body) * 1000;
    let food = |kj: u64| {
        let days = i64::try_from(kj.min(appetite) * 1_000_000 / need).unwrap_or(i64::MAX);
        days + law.relief(lean, days)
    };
    let relief = match piece.key.kind {
        Kind::Drink => ThirstLaw::of(world, rules, (Some(&mind.soi), 0), mind.loss_percent(rules))
            .relief(i64::from(c.thirst.points()) * 1000),
        Kind::EatHearth => food(piece.kj),
        Kind::Eat => food(u64::MAX),
        Kind::Store => {
            // What tonight still asks of it, and what its far moments
            // give the rest ([`super::far`]).
            let all = piece.kj.saturating_mul(piece.minutes) / 60;
            let near = all.min(mind.home_seen.1);
            let far = mind
                .far
                .worth(need, (u64::MAX, u64::MAX), (all - near, piece.keeps))
                - mind.far.worth(need, (u64::MAX, 0), (0, 0));
            i64::try_from(near * 1_000_000 / need)
                .unwrap_or(0)
                .saturating_add(far)
        }
        // What its far moments give what it carries, once laid.
        Kind::Lay => {
            mind.far.worth(need, (u64::MAX, u64::MAX), (0, 0))
                - mind.far.worth(need, (u64::MAX, 0), (0, 0))
        }
        Kind::Way | Kind::Project | Kind::Embrace | Kind::Beside => piece.gain,
        Kind::Gesture | Kind::Endure | Kind::Bed => 0,
    };
    relief * (100 - i64::from(piece.doubt) / 2) / 100 - walk
}

/// What thirst costs as it is felt (lot S1, 15 December 2026; the signals
/// audit, S1; the project lead: « à 40 on commence déjà à avoir envie de
/// boire… au-dessus on pense qu'à ça », lines to be seen, never written).
/// Its felt level ([`crate::content::Worth::thirst_felt`]: nothing below
/// the osmotic threshold, a straight line to the intolerable, whole to the
/// loss that kills) is priced as a pain of the same level (lot D2: to the
/// power `pain.price_exponent_hundredths`, Price et al. 1983; at the
/// scale's top, its own death). A minute of light at the top weighs so
/// that the minutes of light of its whole unanswered road, from the
/// threshold to the loss that kills at the season's rate, sum to its own
/// death: a law of the curve and the body's rate, no number of its own.
/// The night's minutes are priced by the sleep they bring (P1): its
/// thirst keeps it awake by the law of sleep. Without the price of death
/// or the pain's curve in the content (the test worlds), a minute weighs
/// its felt level × `worth.need_percent` of a minute's worth, as before.
#[derive(Debug, Clone, Copy)]
pub(super) struct ThirstLaw<'a> {
    worth: &'a crate::content::Worth,
    /// The pain's exponent, in hundredths; 0 without it.
    power: u32,
    /// Its own death, and the area of its road's felt share from the
    /// threshold to the gauge's top, in thousandths of a point.
    death: i64,
    road: i64,
    /// Thirst's rise a minute of light, in thousandths of a point.
    rise: i64,
    /// Without the price of death: a minute's worth, `need_percent` and
    /// `thirst_per_day`.
    minute: i64,
    need_percent: i64,
    per_day: i64,
}

impl<'a> ThirstLaw<'a> {
    /// Its law in `world` now, a minute worth `minute` (read only without
    /// the price of death).
    pub(super) fn of(
        world: &World,
        rules: &'a Content,
        (soi, minute): (Option<&super::soi::Soi>, i64),
        loss: i64,
    ) -> Self {
        let n = &rules.needs;
        let season = world.time().season;
        let light = i64::from(n.night_from_percent.get(season)).max(1) * 1_440 / 100;
        let power = n.pain.as_ref().map_or(0, |p| p.price_exponent_hundredths);
        let (from, whole) = Self::span(&n.worth);
        let road = (whole - from) * 100 / i64::from(power + 100) + (100_000 - whole);
        ThirstLaw {
            worth: &n.worth,
            power,
            death: super::fears::death_permille(world, rules, loss).saturating_mul(1000),
            road: road.max(1),
            // Its rise as it believes it; without a head (the rest's
            // reckoning of lot 3a), the law.
            rise: soi.map_or_else(
                || i64::from(n.thirst_per_day) * i64::from(n.thirst_heat_percent.get(season)) * 10,
                |soi| soi.thirst_day(world, rules),
            ) / light,
            minute,
            need_percent: i64::from(n.worth.need_percent),
            per_day: i64::from(n.thirst_per_day.max(1)),
        }
    }

    /// The threshold and the intolerable, in thousandths of a point.
    fn span(worth: &crate::content::Worth) -> (i64, i64) {
        let from = i64::from(worth.thirst_felt_from) * 1000;
        let whole = i64::from(worth.thirst_intolerable.max(worth.thirst_felt_from + 1)) * 1000;
        (from, whole.min(100_000))
    }

    /// Whether the price of death and the pain's curve hold its law.
    fn priced(&self) -> bool {
        self.death > 0 && self.power > 0
    }

    /// Its felt level's price share at `thirst` thousandths, in millionths:
    /// a pain of that level's share of its death.
    fn share(&self, thirst: i64) -> i64 {
        let felt = u64::try_from(self.worth.thirst_felt(thirst)).unwrap_or(0);
        i64::try_from(super::fears::power_millionths(felt * 10, self.power)).unwrap_or(0)
    }

    /// What a minute of light at `thirst` thousandths of a point costs, in
    /// thousandths of a per mille of a day of need.
    pub(super) fn per_minute(&self, thirst: i64) -> i64 {
        if !self.priced() {
            let felt = i128::from(self.worth.thirst_felt(thirst));
            let w = i128::from(self.minute) * i128::from(self.need_percent) * felt / 10_000_000;
            return i64::try_from(w).unwrap_or(i64::MAX);
        }
        let w = i128::from(self.death) * i128::from(self.rise) * i128::from(self.share(thirst))
            / i128::from(self.road)
            / 1_000_000;
        i64::try_from(w).unwrap_or(i64::MAX)
    }

    /// The area under its felt weight from an empty gauge to `thirst`
    /// thousandths of a point: its price share in millionths (without the
    /// price of death, its felt level), summed over each thousandth of a
    /// point on the way up. The closed form of its curve: a power from the
    /// threshold to the intolerable, whole from there.
    fn area(&self, thirst: i64) -> i128 {
        let (from, whole) = Self::span(self.worth);
        let up = i128::from((thirst.min(whole) - from).max(0));
        let past = i128::from((thirst.min(100_000) - whole).max(0));
        if self.priced() {
            up * i128::from(self.share(thirst.min(whole))) * 100 / i128::from(self.power + 100)
                + past * 1_000_000
        } else {
            up * i128::from(self.worth.thirst_felt(thirst.min(whole))) / 2 + past * 100_000
        }
    }

    /// What `minutes` of light cost while its thirst rises from `from` to
    /// `to` thousandths of a point, in thousandths of a per mille of a day
    /// of need: the area under [`ThirstLaw::per_minute`] along that rise,
    /// exact, so the same rise cut into pieces sums to the same cost.
    /// Without a rise, those minutes at its level.
    pub(super) fn over(&self, from: i64, to: i64, minutes: i64) -> i128 {
        let m = i128::from(minutes);
        if to <= from {
            return m * i128::from(self.per_minute(from));
        }
        let mean = |scale: i128| scale * (self.area(to) - self.area(from)) / i128::from(to - from);
        if self.priced() {
            mean(m * i128::from(self.death) * i128::from(self.rise))
                / i128::from(self.road)
                / 1_000_000
        } else {
            mean(m * i128::from(self.minute) * i128::from(self.need_percent)) / 10_000_000
        }
    }

    /// What a drink at `thirst` thousandths of a point relieves, in
    /// thousandths of a per mille of a day of need: the price its felt
    /// level cost on its way up, the share of its road's death it walked
    /// (D61's time its relief takes). Without the price of death, its felt
    /// level over its rise a day, as before.
    pub(super) fn relief(&self, thirst: i64) -> i64 {
        if !self.priced() {
            return self.worth.thirst_felt(thirst) * 1000 / self.per_day;
        }
        let (from, whole) = Self::span(self.worth);
        let up = (thirst.min(whole) - from).max(0);
        let rising = i128::from(up) * i128::from(self.share(thirst.min(whole))) * 100
            / i128::from(self.power + 100)
            / 1_000_000;
        let felt_whole = i128::from((thirst.min(100_000) - whole).max(0));
        let area = rising + felt_whole;
        i64::try_from(i128::from(self.death) * area / i128::from(self.road)).unwrap_or(i64::MAX)
    }
}

/// What hunger costs as it is felt (lot S2, 16 December 2026; the signals
/// audit, S2; the project lead, 14 December 2026: « la faim, c'est un peu
/// la même chose, mais c'est pas la même barre »): two signals, as in the
/// body.
///
/// - **The day's hunger** ([`crate::Condition::hunger_felt`]): what its
///   stomach can still take today, stilled by its ketosis and its thirst.
///   In a sequence its ketosis is held as it is (a simplification, named:
///   it moves over journées). A minute weighs it by D61's rest law, as
///   before (its felt level × `worth.need_percent` of a minute's worth);
///   left at the horizon, its felt level over its rise a day.
/// - **Exhaustion** ([`crate::Condition::exhaustion_felt`]): the share of
///   its fat reserve spent, priced as a pain of that level (the pain's
///   power, Price et al. 1983; at the top, its own death), as thirst's
///   ([`ThirstLaw`]): the minutes of light of its whole road without food,
///   from a full reserve to its death (the reserve spent, then its
///   last reserve, its muscle and its last fat), sum to its own death. Left
///   at the horizon, the share of that road the food it still lacks would
///   walk back. Before (E, 15 December 2026), its death was priced only
///   past the fat its body held, and nothing before.
#[derive(Debug, Clone, Copy)]
pub(super) struct FoodLaw {
    /// The share of its pressing hunger its ketosis, held, stills
    /// ([`crate::content::Needs::dulled_ppm`]); its hunger gauge's points a
    /// journée of its need (the gauge's unit: a point is a share of its
    /// need), in thousandths.
    ketosis: i64,
    /// The pain's exponent, in hundredths (0 without it); its own death;
    /// its fat reserve and its starving span, in thousandths of a per mille
    /// of a day of need; the area of its road; its fat's fall a minute of
    /// light, in the same unit.
    power: u32,
    death: i64,
    reserve: i64,
    /// From its fat spent to its death, the same unit.
    starve: i64,
    road: i64,
    rise: i64,
}

impl FoodLaw {
    /// Its law in `world` now.
    pub(super) fn of(
        world: &World,
        rules: &Content,
        (body, soi): (&Body, &super::soi::Soi),
        loss: i64,
    ) -> Self {
        let n = &rules.needs;
        let c = body.condition();
        let season = world.time().season;
        let light = i64::from(n.night_from_percent.get(season)).max(1) * 1_440 / 100;
        let power = n.pain.as_ref().map_or(0, |p| p.price_exponent_hundredths);
        let reserve = soi.reserve(rules, body).saturating_mul(1000);
        let starve = soi.starve(rules);
        FoodLaw {
            ketosis: i64::try_from(n.dulled_ppm(c.ketosis)).unwrap_or(0),
            power,
            death: super::fears::death_permille(world, rules, loss).saturating_mul(1000),
            reserve: reserve.max(1),
            starve,
            road: (reserve * 100 / i64::from(power + 100) + starve).max(1),
            rise: 1_000_000 / light,
        }
    }

    /// Whether the price of death and the pain's curve hold its law.
    fn priced(&self) -> bool {
        self.death > 0 && self.power > 0
    }

    /// Its pressing hunger felt, in thousandths of a point, its liver's
    /// signal at `hunger` thousandths, its thirst felt at `thirst`
    /// ([`crate::Condition::hunger_felt`]).
    fn day_felt(&self, hunger: i64, thirst: i64) -> i64 {
        let out = i128::from(hunger.clamp(0, 100_000)) * i128::from(1_000_000 - self.ketosis)
            / 1_000_000
            * i128::from(100_000 - thirst.clamp(0, 100_000))
            / 100_000;
        i64::try_from(out).unwrap_or(0)
    }

    /// Its exhaustion's share at `lean` (its fat lacking), in millionths:
    /// a pain of that level's.
    fn share(&self, lean: i64) -> i64 {
        let felt =
            u64::try_from(lean.clamp(0, self.reserve) * 1_000_000 / self.reserve).unwrap_or(0);
        i64::try_from(super::fears::power_millionths(felt, self.power)).unwrap_or(0)
    }

    /// What a minute of light costs with its fat spent felt at `fat`
    /// thousandths of a point ([`crate::FeltHunger::fat`], lot 1a): the
    /// same pain, read on the feeling rather than on its fat.
    pub(super) fn felt_per_minute(&self, fat: u64) -> i64 {
        let share = super::fears::power_millionths(fat.min(100_000) * 10, self.power);
        self.per_minute_at(i64::try_from(share).unwrap_or(i64::MAX))
    }

    /// What a minute of light costs at its exhaustion's `share`.
    fn per_minute_at(&self, share: i64) -> i64 {
        if !self.priced() {
            return 0;
        }
        let w = i128::from(self.death) * i128::from(self.rise) * i128::from(share)
            / i128::from(self.road)
            / 1_000_000;
        i64::try_from(w).unwrap_or(i64::MAX)
    }

    /// The area of its road to `lean`: its felt share summed along it.
    fn area(&self, lean: i64) -> i128 {
        let within = lean.clamp(0, self.reserve);
        let rising = i128::from(within) * i128::from(self.share(within)) * 100
            / i128::from(self.power + 100)
            / 1_000_000;
        rising + i128::from((lean - self.reserve).max(0))
    }

    /// What a stretch costs as its fat lacking goes from `from` to `to`
    /// (a millionth of a journée a 1,440th of a minute), `awake` of its
    /// `minutes` awake: the sum of what each instant costs
    /// ([`FoodLaw::per_minute`] along its fall), read as one running total
    /// at its two ends, so that a span costs the same however it is cut.
    /// Below the loss that kills, felt awake; past it, asleep too.
    fn over(&self, from: i64, to: i64, (awake, minutes): (i64, i64)) -> i128 {
        if !self.priced() {
            return 0;
        }
        let total = |lean: i64| {
            i128::from(self.death) * i128::from(self.rise) * self.area(lean) * 1_440
                / (i128::from(self.road) * 1_000_000)
        };
        let kills = self.reserve + self.starve;
        (total(to.min(kills)) - total(from.min(kills))) * i128::from(awake)
            / i128::from(minutes.max(1))
            + total(to.max(kills))
            - total(from.max(kills))
    }

    /// What food of `owed` (fat lacking, the same unit) relieves at `lean`:
    /// the share of its road's death it walks back.
    pub(super) fn relief(&self, lean: i64, owed: i64) -> i64 {
        if !self.priced() {
            return 0;
        }
        let back = self.area(lean) - self.area(lean - owed.clamp(0, lean.max(0)));
        i64::try_from(i128::from(self.death) * back / i128::from(self.road)).unwrap_or(i64::MAX)
    }
}

/// A sequence: its moment, its steps and the rival it holds.
#[derive(Clone, Copy)]
struct Sequence {
    moment: Moment,
    steps: [(Option<Piece>, Part); 3],
    lets_h_go: bool,
    rival: Option<usize>,
}

/// The sequences of `hold` with `rival` (the rival's index `r`).
fn sequences_with(
    hold: Option<Piece>,
    (r, rival, then): (usize, Piece, Option<Piece>),
    here: Pos,
) -> Vec<Sequence> {
    let seq = |moment, steps, lets_h_go| Sequence {
        moment,
        steps,
        lets_h_go,
        rival: Some(r),
    };
    let none = (None, Part::Whole);
    // What the rival makes possible next follows it, where the list has
    // room for it.
    let then = (then, Part::Whole);
    let Some(hold) = hold else {
        return vec![seq(
            Moment::Take,
            [(Some(rival), Part::Whole), then, none],
            false,
        )];
    };
    let mut seqs = vec![seq(
        Moment::Continue,
        [(Some(hold), Part::Whole), (Some(rival), Part::Whole), then],
        false,
    )];
    if hold.stop < hold.minutes {
        seqs.push(seq(
            Moment::FinishFirst,
            [
                (Some(hold), Part::ToStop),
                (Some(rival), Part::Whole),
                (Some(hold), Part::Rest),
            ],
            false,
        ));
    }
    // R first: on the way when it lies nearer H's goal than where it
    // stands, else set aside.
    let on_way = far(rival.key.at, hold.key.at) < far(here, hold.key.at);
    let back = if hold.key.kind == Kind::Gesture {
        Part::Again
    } else {
        Part::Whole
    };
    seqs.push(seq(
        if on_way {
            Moment::OnTheWay
        } else {
            Moment::SetAside
        },
        [(Some(rival), Part::Whole), (Some(hold), back), then],
        false,
    ));
    seqs.push(seq(
        Moment::Replace,
        [(Some(rival), Part::Whole), then, none],
        true,
    ));
    seqs
}

/// Where a thought's lists start from: its body as it feels it now.
fn start_of(world: &World, rules: &Content, (id, body): (BodyId, &Body), mind: &Mind) -> State {
    let here = body.pos();
    let c = body.condition();
    let gut = mind.soi.gut_felt(rules, body);
    let press = mind.soi.press_form(rules, body);
    State {
        min: 0,
        pos: here,
        thirst: i64::from(c.thirst.points()) * 1000,
        hunger: i64::from(c.hunger.points()) * 1000,
        gut,
        urgency: mind.soi.lean(rules, body) * 1000,
        fat_owed: mind.soi.lean(rules, body) * 1000,
        carried: carried_kj(world, rules, id),
        share: mind.home_seen.0,
        store_left: mind.home_seen.1,
        stored: 0,
        stored_keeps: 0,
        laid: 0,
        lays: false,
        far: 0,
        owed: 0,
        thirst_owed: i64::from(c.thirst.points()) * 1000,
        hunger_owed: u64::from(c.hunger.points()) * u64::from(rules.needs.kj_per_hunger_point),
        liver: press.lack(c.liver_signal_ppm(&rules.needs), &gut),
        press_owed: press.level(press.lack(c.liver_signal_ppm(&rules.needs), &gut), &gut),
        spent: c.felt_spent(&rules.needs),
        sleep: c.fatigue.points(),
        fed: rules.needs.fed(c.gut_j),
        ate_kj: 0,
        meal: mind.at_meal,
        value: 0,
        read: expect::Read::default(),
    }
}

/// A list read to tomorrow's wake in each bed it could sleep in, and the
/// better of them (weighing step 3, 23 December 2026, [`Beds`]): its state
/// there, whether it sleeps at home, and lying out against home, in per
/// mille of a day of need (0 with one bed only). Home: from where the list
/// ends to its bed, in the light when it can, the night, the wake. Lying out where the list ends: the night there, the wake, then
/// its walk home.
///
/// PROVISIONAL, named, to be replaced: a list that lies out is read on to
/// its home after its wake, as the evening's « lie » plan counted « the
/// walk home tomorrow, rested ». It presumes a choice (it goes home
/// tomorrow); it goes when staying and going home are objectives (the
/// model's steps 10 and 11). Without it a night out would save a walk it
/// never pays.
fn to_wake(
    laws: &Laws<'_>,
    ctx: (&World, &Content, &Body),
    (start, steps): (State, &[(Option<Piece>, Part); 3]),
    beds: &Beds<'_>,
) -> (State, bool, i64) {
    let (world, rules, body) = ctx;
    // What its far moments give what it holds already, whatever it does.
    let base = laws.mind.far.worth(laws.need, (start.share, 0), (0, 0));
    let pieces = |night: Night| {
        laws.night.set(night);
        let mut s = start;
        for (p, part) in steps {
            if let Some(p) = p {
                laws.piece(ctx, &mut s, p, *part);
            }
        }
        s
    };
    let home = beds.home.map(|night| {
        // From where its list ends, to its bed (24 December 2026: a place
        // is walked back to only when the list still holds something to
        // do there, and then that is a piece of it). Before, every list
        // was first walked back « where its usual life goes on », the
        // place of what it held: the same list cost a walk more or less by
        // what was held, the list doing the other thing first always
        // spared it, and a body thirsty and hungry turned round at each
        // thought between food 50 tiles behind it and its water 1,400
        // ahead, 220 times in a journée, and died of thirst (seed 611,
        // person 33, journée 28).
        let mut s = pieces(night);
        laws.to_bed(ctx, &mut s);
        laws.wake(&mut s);
        laws.far(&mut s, base, true);
        s.value -= (beds.price)(night.bed, false);
        s
    });
    // Where its list ends, read with any night: its pieces end there.
    let end = steps
        .iter()
        .rev()
        .find_map(|(p, _)| p.map(|p| p.key.at))
        .unwrap_or(start.pos);
    let lies_out = beds.out && !(beds.at_camp)(end);
    let out = (lies_out || home.is_none()).then(|| {
        let mut s = pieces(Night {
            bed: end,
            warmth: (beds.warmth)(end),
        });
        let bed = s.pos;
        laws.night.set(Night {
            bed,
            warmth: (beds.warmth)(bed),
        });
        laws.wake(&mut s);
        laws.far(&mut s, base, false);
        s.value -= (beds.price)(bed, true);
        if beds.home.is_some() {
            laws.walk(world, rules, body, &mut s, beds.camp);
        }
        (s, bed)
    });
    match (home, out) {
        (Some(h), Some((o, _))) if o.value > h.value => (o, false, (o.value - h.value) / 1000),
        (Some(h), Some((o, _))) => (h, true, (o.value - h.value) / 1000),
        (Some(h), None) => (h, true, 0),
        (None, Some((o, _))) => (o, false, 0),
        (None, None) => (start, false, 0),
    }
}

/// Where it sleeps tonight when nothing is held and nothing offered: the
/// list that stays, read to each bed ([`to_wake`]); whether at home, and
/// lying out against home.
pub(super) fn stays_home(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    (dark_of, beds): (&DarkOf<'_>, &Beds<'_>),
) -> (bool, i64) {
    let laws = Laws::of(
        world,
        rules,
        body,
        mind,
        None,
        (dark_of, beds.first(body.pos())),
    );
    let start = start_of(world, rules, (id, body), mind);
    let none = (None, Part::Whole);
    let (_, home, balance) = to_wake(
        &laws,
        (world, rules, body),
        (start, &[none, none, none]),
        beds,
    );
    (home, balance)
}

/// The weighing at `id`'s thought: what it held (`hold`) and the group's
/// rivals (by their bound, best first), weighed by sequences.
#[allow(
    clippy::too_many_lines,
    reason = "the sequences formed, projected and compared, top to bottom"
)]
pub(super) fn weigh(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    (hold, all, recall): (Option<Piece>, &[(i64, Rival)], Option<Recall>),
    (dark_of, beds): (&DarkOf<'_>, &Beds<'_>),
) -> Option<Weighed> {
    // Nothing held, an objective not done may come back to its mind
    // (law 6): weighed as what it holds, if it pays its recall (below).
    let recall = recall.filter(|_| hold.is_none());
    let hold = hold.or(recall.map(|r| r.piece));
    if hold.is_none() && all.is_empty() {
        return None;
    }
    let paths = mind.carte.cost.paths.get();
    let here = body.pos();
    let rivals: Vec<(i64, Rival)> = all
        .iter()
        .filter(|(_, r)| hold.is_none_or(|h| h.key != r.piece.key))
        .take(2)
        .copied()
        .collect();
    // The best rate of gathering its head offers now.
    let offered = hold
        .iter()
        .chain(rivals.iter().map(|(_, r)| &r.piece))
        .filter(|p| {
            matches!(p.key.kind, Kind::Store)
                || (p.key.kind == Kind::Eat && p.kj != u64::MAX && p.minutes > 0)
        })
        .map(|p| p.kj)
        .max();
    let laws = Laws::of(
        world,
        rules,
        body,
        mind,
        offered,
        (dark_of, beds.first(here)),
    );
    let c = body.condition();
    let start = start_of(world, rules, (id, body), mind);
    let none = (None, Part::Whole);
    // The baseline: H alone (going on, and enduring the rivals' needs), or
    // nothing held, the usual life.
    let base = Sequence {
        moment: if hold.is_some() && rivals.is_empty() {
            Moment::Continue
        } else {
            Moment::Endure
        },
        steps: [(hold, Part::Whole), none, none],
        lets_h_go: false,
        rival: None,
    };
    // Staying is always a list (the projection, 23 December 2026: before,
    // with nothing held and the best gathering on offer worth less than
    // its usual, that gathering stood for its usual life and staying was
    // not weighed).
    let mut seqs = Vec::with_capacity(14);
    seqs.push(base);
    let ctx = (world, rules, body);
    // Every list sleeps in the better of its beds and wakes there (lot
    // P3: the night's place weighed in the group; the projection: every
    // list read to tomorrow's wake; weighing step 3: its bed its own).
    let project = |seqs: &[Sequence]| -> Vec<(State, bool, i64)> {
        let mut ends: Vec<(State, bool, i64)> = seqs
            .iter()
            .map(|q| to_wake(&laws, ctx, (start, &q.steps), beds))
            .collect();
        // One moment for every list: tomorrow's wake, the latest of them;
        // the others rest till then, their needs rising.
        let horizon = ends.iter().map(|(s, ..)| s.min).max().unwrap_or(0).max(1);
        for (s, ..) in &mut ends {
            laws.rest_to(s, horizon);
        }
        ends
    };
    // What H still promises of net, at its chance: what it expects of the
    // goal it holds, for its glance (decision lot 4: no longer taken from
    // the sequences that let it go, which lack it already).
    let held_net = hold.map_or(0, |hold| {
        let mut s = start;
        laws.piece(ctx, &mut s, &hold, Part::Whole);
        s.value.max(0) * (100 - i64::from(hold.doubt) / 2) / 100
    });
    // The objective come back (law 6 of the validated model, 22 December
    // 2026): what it would add now, by its Will and the strength of its
    // memory, pays the price of a recall ([`super::willpower::recalls`])
    // or it stays asleep, and the weighing is made without it. Fresh in
    // its memory and still not paying, its reason is gone.
    // `moving.recall_price` is RÉGLÉ for places (per mille of a day over a
    // stay, by the journées lived there); it is read here in another unit
    // (thousandths of a per mille, by the uses of the memory, worn):
    // réglé, unit to settle.
    if let Some(r) = recall
        && !super::willpower::recalls(rules, mind.will, (held_net, r.strength))
    {
        let dead = !super::willpower::recalls(rules, mind.will, (held_net, 1000));
        let mut without = weigh(
            world,
            rules,
            (id, body),
            mind,
            (None, all, None),
            (dark_of, beds),
        );
        if let Some(w) = without.as_mut() {
            w.recall_dead = dead;
        }
        return without;
    }
    let values =
        |ends: &[(State, bool, i64)]| -> Vec<i64> { ends.iter().map(|(s, ..)| s.value).collect() };
    // The best rival weighed whole; the second only if its bound beats
    // what the best gained over the baseline. A rival left unweighed keeps
    // what its bound lacked, for its need's glance.
    let mut unweighed: Option<(usize, i64)> = None;
    for (i, (bound, rival)) in rivals.iter().enumerate() {
        if i > 0 {
            let ends = project(&seqs);
            let v = values(&ends);
            let best = v.iter().copied().max().unwrap_or(0);
            let baseline = seqs.first().filter(|q| q.rival.is_none()).map(|_| v[0]);
            if let Some(b) = baseline.filter(|b| *bound <= best - b) {
                unweighed = rival
                    .piece
                    .key
                    .kind
                    .need()
                    .map(|need| (need, (best - b - bound).max(1)));
                break;
            }
        }
        seqs.extend(sequences_with(
            hold,
            (i, rival.piece, rival.then.map(|t| t.1)),
            here,
        ));
    }
    let ends = project(&seqs);
    // Going on, what a change must beat: H then its first rival, else H
    // alone; nothing held, no margin.
    let cont = seqs
        .iter()
        .position(|q| q.moment == Moment::Continue)
        .unwrap_or(0);
    let doubt_of = |q: &Sequence| q.steps[0].0.map_or(0, |p| i64::from(p.doubt));
    let starts_h = |q: &Sequence| {
        hold.is_some() && !q.lets_h_go && !matches!(q.moment, Moment::SetAside | Moment::OnTheWay)
    };
    let pick = |v: &[i64]| -> (usize, i64) {
        let best = (0..v.len())
            .max_by_key(|&i| (v[i], usize::MAX - i))
            .unwrap_or(0);
        if hold.is_none() || starts_h(&seqs[best]) {
            return (best, 0);
        }
        // To change, beat going on by more than the doubt of the two.
        let on = (0..v.len())
            .filter(|&i| starts_h(&seqs[i]))
            .max_by_key(|&i| (v[i], usize::MAX - i))
            .unwrap_or(cont);
        let margin =
            (v[on].abs() * doubt_of(&seqs[on]) + v[best].abs() * doubt_of(&seqs[best])) / 200;
        if v[best] - v[on] > margin {
            (best, v[best] - v[on] - margin)
        } else {
            (on, 0)
        }
    };
    let with = values(&ends);
    let (win, above) = pick(&with);
    // Whether its far moments decided (a measure): without what they
    // add, another list wins.
    let far_decided = !mind.far.is_empty() && {
        let without: Vec<i64> = ends.iter().map(|(s, ..)| s.value - s.far).collect();
        pick(&without).0 != win
    };
    // Whether an owner's loss decided (a measure): without what it
    // weighs against a list, another list wins.
    let owner = ends.iter().any(|(s, ..)| s.owed > 0).then(|| {
        let without: Vec<i64> = ends.iter().map(|(s, ..)| s.value + s.owed).collect();
        pick(&without).0 != win
    });
    // What it would have counted with the load its body has (the heap
    // measured, 25 December 2026, [`super::heap`]): the same lists read
    // again by the same laws, its walks under its load as its body would
    // walk them. A measure: what the reading touched is put back, and no
    // choice reads it.
    let load = super::heap::load_permille(rules, body);
    let loaded = (load > 0).then(|| {
        let (paths, dark) = (mind.carte.cost.paths.get(), laws.dark.borrow().clone());
        laws.load.set(load);
        let true_values = values(&project(&seqs));
        laws.load.set(0);
        mind.carte.cost.paths.set(paths);
        *laws.dark.borrow_mut() = dark;
        super::heap::Loaded {
            counted: with[win],
            under_load: true_values[win],
            flips: pick(&true_values).0 != win,
        }
    });
    // What its lists would be worth priced by its company (D85 amended,
    // in shadow, [`CompanyReader`]): by day away from its home, the same
    // lists read again by the same laws, each less what its hours cost of
    // company with those it believes where they are spent, beside two
    // walks no list holds, home now and to where it believes one of its
    // own today. A measure: what the reading touched is put back, and no
    // choice reads it.
    let company = (laws.light_min > 0 && !(beds.at_camp)(here))
        .then(|| CompanyReader::asked(world, rules, (body, mind)))
        .flatten()
        .map(|reader| {
            let (paths, dark) = (mind.carte.cost.paths.get(), laws.dark.borrow().clone());
            let walk_to = |to: Pos| Sequence {
                moment: Moment::Take,
                steps: [(Some(Piece::way(to, 0, 0)), Part::Whole), none, none],
                lets_h_go: hold.is_some(),
                rival: None,
            };
            let mut all = seqs.clone();
            let home = beds.home.map(|_| {
                all.push(walk_to(beds.camp));
                all.len() - 1
            });
            let own = reader.own_elsewhere(&[here, beds.camp]).map(|(to, by)| {
                all.push(walk_to(to));
                (all.len() - 1, by)
            });
            let ends = project(&all);
            // Each list's hours and where: its pieces, the light left
            // where it ends, its walk to its bed.
            let hours = |q: &Sequence, sleeps_home: bool| -> Vec<(Pos, u64)> {
                let end = q
                    .steps
                    .iter()
                    .rev()
                    .find_map(|(p, _)| p.map(|p| p.key.at))
                    .unwrap_or(here);
                let night = match beds.home {
                    Some(night) if sleeps_home => night,
                    _ => Night {
                        bed: end,
                        warmth: (beds.warmth)(end),
                    },
                };
                laws.night.set(night);
                let mut s = start;
                let mut out = Vec::with_capacity(5);
                for (p, part) in &q.steps {
                    if let Some(p) = p {
                        let from = s.min;
                        laws.piece(ctx, &mut s, p, *part);
                        out.push((s.pos, s.min - from));
                    }
                }
                let walk = if s.pos == night.bed {
                    0
                } else {
                    worth::walk_minutes(world, rules, body, laws.tiles(s.pos, night.bed))
                };
                let left = laws.light_min.saturating_sub(s.min);
                out.push((s.pos, left.saturating_sub(walk)));
                out.push((night.bed, walk.min(left)));
                out
            };
            let prices: Vec<i64> = all
                .iter()
                .zip(&ends)
                .map(|(q, e)| reader.price(&hours(q, e.1)))
                .collect();
            let net: Vec<i64> = ends
                .iter()
                .zip(&prices)
                .map(|(e, p)| e.0.value - p)
                .collect();
            let (mut chosen, _) = pick(&net[..seqs.len()]);
            let mut class = if chosen == win { 0 } else { 3 };
            for (i, c) in [(home, 1), (own.map(|o| o.0), 2)] {
                if let Some(i) = i.filter(|&i| net[i] > net[chosen]) {
                    (chosen, class) = (i, c);
                }
            }
            let first_of = |q: &Sequence| {
                q.steps[0]
                    .0
                    .map_or((Kind::Endure, here), |p| (p.key.kind, p.key.at))
            };
            let read = |i: usize| (ends[i].0.value, prices[i]);
            let home_tiles = mind.walk_home(rules, here);
            mind.carte.cost.paths.set(paths);
            *laws.dark.borrow_mut() = dark;
            CompanyWeighed {
                at: world.tick().0,
                real: first_of(&seqs[win]),
                held: starts_h(&seqs[win]),
                real_value: ends[win].0.value,
                real_price: prices[win],
                pick: class,
                pick_first: first_of(&all[chosen]),
                pick_value: ends[chosen].0.value,
                pick_price: prices[chosen],
                home: home.map(read),
                own: own.map(|(i, by)| (by, ends[i].0.value, prices[i])),
                level: reader.level(),
                home_minutes: worth::walk_minutes(world, rules, body, home_tiles),
            }
        });
    let q = &seqs[win];
    // What follows reads its winner's pieces in its winner's night.
    let sleeps_home = ends[win].1;
    let end = q
        .steps
        .iter()
        .rev()
        .find_map(|(p, _)| p.map(|p| p.key.at))
        .unwrap_or(here);
    laws.night.set(match beds.home {
        Some(night) if sleeps_home => night,
        _ => Night {
            bed: end,
            warmth: (beds.warmth)(end),
        },
    });
    let moment = q.moment;
    let first_piece = q.steps[0].0;
    let first = match (first_piece, q.rival) {
        (Some(_), Some(r)) if !starts_h(q) => First::Rival(rivals[r].1.step),
        (Some(_), _) if hold.is_some() => First::Held,
        _ => First::Nothing,
    };
    let endure_key = Key {
        kind: Kind::Endure,
        at: here,
    };
    let first_key = first_piece.map_or(endure_key, |p| p.key);
    let idea = (hold.is_some() && !rivals.is_empty()).then_some(match moment {
        Moment::Continue | Moment::FinishFirst => Idea::Later,
        Moment::Endure => Idea::Left,
        _ => Idea::Now,
    });
    let resume_after = match moment {
        Moment::FinishFirst | Moment::SetAside | Moment::OnTheWay => {
            let mut s = start;
            for (p, part) in q.steps.iter().take(2) {
                if let Some(p) = p {
                    laws.piece(ctx, &mut s, p, *part);
                }
            }
            Some(s.min)
        }
        _ => None,
    };
    // Frozen: enduring wins over a rival that answers a need it feels.
    let answers = |p: &Piece| match p.key.kind {
        Kind::Drink => c.thirst.points() > 0,
        Kind::Eat | Kind::EatHearth => c.felt_hunger(&rules.needs).felt() && !c.full(&rules.needs),
        _ => false,
    };
    let frozen =
        hold.is_none() && moment == Moment::Endure && rivals.iter().any(|(_, r)| answers(&r.piece));
    // The glance: what the best answer to each need lacked to win; none
    // for the need the winner serves, or with no answer weighed.
    let mut glance = Glance {
        at: [c.thirst.points(), c.pressing_points(&rules.needs)],
        lack: [i64::MAX; 2],
        hunger_per_point: laws.hunger_per_point(),
        answer: [None; 2],
    };
    let served = first_piece.and_then(|p| p.key.kind.need());
    for (need, lack) in glance.lack.iter_mut().enumerate() {
        if served == Some(need) {
            continue;
        }
        // Its answer not weighed, it wakes when its bound would beat what
        // it lacked (lot S1, 15 December 2026).
        if let Some((_, short)) = unweighed.filter(|u| u.0 == need) {
            *lack = short;
        }
        if let Some(best) = seqs
            .iter()
            .zip(&with)
            .filter(|(q, _)| q.steps[0].0.and_then(|p| p.key.kind.need()) == Some(need))
            .map(|(_, v)| *v)
            .max()
        {
            *lack = (with[win] - best).max(0);
        }
    }
    // The one door (every objective holds its expectation, 23 December
    // 2026, [`super::expect`]): the winner's pieces read in its order, each
    // from where the one before ends, with the minutes the projection
    // priced of it and their holders; and the net it expected of it alone,
    // at its chance. Before, its first was kept as a name and a place, and
    // the minutes of every piece were read then dropped.
    let net_of = |p: &Piece| {
        let mut s = start;
        laws.piece(ctx, &mut s, p, Part::Whole);
        s.value.max(0) * (100 - i64::from(p.doubt) / 2) / 100
    };
    let step_of = |p: &Piece| {
        if hold.is_some_and(|h| h.key == p.key) {
            None
        } else {
            q.rival.map(|r| match rivals[r].1 {
                Rival {
                    piece,
                    then: Some((step, then)),
                    ..
                } if then.key == p.key && piece.key != p.key => step,
                rival => rival.step,
            })
        }
    };
    let mut at_end = start;
    let mut entries = [None; 3];
    for (slot, (p, part)) in entries.iter_mut().zip(q.steps.iter()) {
        let Some(p) = p else { continue };
        *slot = Some(laws.entry(ctx, &mut at_end, (p, *part), (step_of(p), net_of(p))));
    }
    let first_entry = entries[0].unwrap_or_else(|| {
        let stays = Piece::at(Kind::Endure, here, 0);
        laws.entry(ctx, &mut at_end, (&stays, Part::Whole), (None, 0))
    });
    // The held list: the winner's pieces after its first, in its order.
    let mut rest = [None; 2];
    for (slot, e) in rest.iter_mut().zip(entries.iter().skip(1)) {
        // The rest of what it finishes first: one objective.
        *slot = e.filter(|e| first_piece.is_none_or(|f| f.key != e.key()));
    }
    // Its bed at home: its walk there from where its list ends.
    let bed_entry = beds.home.filter(|_| sleeps_home).map(|night| {
        let bed = Piece::at(Kind::Bed, night.bed, 0);
        laws.entry(ctx, &mut at_end, (&bed, Part::Whole), (None, 0))
    });
    let step = match first {
        First::Rival(step) => step.name(),
        First::Held => "continue",
        First::Nothing => "endure",
    };
    Some(Weighed {
        shade: Shade {
            step,
            rank: first_key,
            first: first_key,
            moment,
            idea,
            finish_minutes: if moment == Moment::FinishFirst {
                hold.map_or(0, |hold| hold.stop)
            } else {
                0
            },
            above_margin: above,
            stubborn: false,
            frozen,
            cut_nothing: false,
            resume_after,
            sequences: u8::try_from(seqs.len()).unwrap_or(u8::MAX),
            paths: mind.carte.cost.paths.get() - paths,
        },
        first,
        glance,
        first_entry,
        rest,
        bed_entry,
        sleeps_home,
        out_over_home: ends[win].2,
        bed: None,
        recalled: recall.is_some(),
        recall_dead: false,
        far_decided: far_decided.then(|| mind.far.nearest()).flatten(),
        loaded,
        owner,
        company,
        served,
    })
}

/// What a choice does first, in the classes the open weighing and the
/// rank are compared by (lot 3.0, the one weighing in shadow, 22 December
/// 2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// Drink.
    Drink,
    /// Eat: what it carries, at its hearth, food lying, gathering to eat.
    Eat,
    /// Gather for its store.
    Store,
    /// Its hands: a gesture, a way of doing, a look.
    Hands,
    /// Walk home now.
    Home,
    /// Stay where it stands.
    Stay,
    /// What the open weighing does not propose yet (explore, a group, its
    /// kin, its carer, feeding a young one, laying down, its fire, its
    /// project).
    Other,
}

impl Act {
    /// Every class, in order: the index of [`Open::values`].
    pub const ALL: [Act; 7] = [
        Act::Drink,
        Act::Eat,
        Act::Store,
        Act::Hands,
        Act::Home,
        Act::Stay,
        Act::Other,
    ];

    /// Its name in the report.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Act::Drink => "drink",
            Act::Eat => "eat",
            Act::Store => "store",
            Act::Hands => "hands",
            Act::Home => "home",
            Act::Stay => "stay",
            Act::Other => "other",
        }
    }

    /// The class of a piece's kind.
    pub(super) fn of(kind: Kind) -> Self {
        match kind {
            Kind::Drink => Act::Drink,
            Kind::EatHearth | Kind::Eat => Act::Eat,
            // Laying is of its store: what it brought, left.
            Kind::Store | Kind::Lay => Act::Store,
            Kind::Gesture | Kind::Way => Act::Hands,
            Kind::Project | Kind::Embrace | Kind::Beside => Act::Other,
            Kind::Endure => Act::Stay,
            Kind::Bed => Act::Home,
        }
    }
}

/// What the open weighing chose at a thought (lot 3.0): the class of its
/// winner, and the best course of each class it weighed, in thousandths
/// of a per mille of a day of need (`None`: not proposed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open {
    /// What its winner does first.
    pub chose: Act,
    /// The best course of each class ([`Act::ALL`]'s order).
    pub values: [Option<i64>; 7],
    /// Courses projected.
    pub courses: u8,
    /// What the best course of each class foresees for tonight
    /// ([`Act::ALL`]'s order; weighing step 5, 23 December 2026).
    pub tonight: [Option<Tonight>; 7],
    /// The others it holds, the strongest ties first, as it imagines them
    /// at the fall of the night.
    pub others: [Option<Imagined>; 6],
    /// The stretches read, cut at the key moments, and the others held.
    pub stretches: u16,
    /// The others it holds.
    pub others_held: u8,
}

/// What a course foresees for tonight, read as it reaches its bed
/// (weighing step 5, 23 December 2026; a measure of the shadow).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tonight {
    /// The minutes from the thought to its bed.
    pub to_bed: u32,
    /// Its pressing hunger felt there, the food at its bed not filling it.
    pub hungry: bool,
    /// Its thirst felt there.
    pub thirsty: bool,
    /// Where it lies.
    pub bed: Pos,
    /// The food it carries there and the food it saw on its heaps, in
    /// kilojoules.
    pub carried_kj: u32,
    /// The food it saw on its heaps, in kilojoules.
    pub seen_kj: u32,
    /// The hunger foreseen there, in kilojoules through the tie: its own,
    /// the small ones', the grown ones'.
    pub asked_kj: [u32; 3],
    /// What its written reserve still wants, in kilojoules.
    pub wanted_kj: u32,
}

/// One other as the mind imagines it at the fall of the night (weighing
/// step 5; a measure of the shadow).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Imagined {
    /// Who.
    pub who: BodyId,
    /// Where it believes it sleeps, if anywhere it can tell.
    pub bed: Option<Pos>,
    /// Its hunger imagined then, in thousandths of a point.
    pub hunger: i64,
    /// Smaller than a grown body, as seen.
    pub small: bool,
    /// The minutes since it last saw it.
    pub since: u32,
}

/// The one weighing, in shadow (lot 3.0, 22 December 2026; the plan's
/// piece 4, « imaginer et peser »): the proposers bring options from what
/// it perceives and remembers (what it holds, the group's rivals, staying
/// where it stands, its home), and one weighing imagines each option's
/// course up to tonight's bed, read in one currency: what it fills of its
/// felt lacks as its head believes its body ([`Laws`], [`super::soi`]).
///
/// A course: the option's act; then it rests where the act leaves it until
/// it sets off for tonight's bed; the walk there; the night there till
/// dawn; what it still lacks answered from there at dawn
/// ([`Laws::after`]). When it sets off is no hour written: the cheapest of
/// a few departures in closed form (right after the act, the last minute
/// that reaches the bed in the light, the fall of the dark), the dark
/// entering only by its price: its fears of a walk in the dark, the cold
/// walked in it, and the night's cold where it rests. Every course ends at
/// one horizon, so a minute earns nothing by itself: no usual life
/// credited, no walk back to where it stands. To change what it holds, a
/// course must beat it by more than the doubt of the two (D66).
///
/// Weighing step 5 (23 December 2026): its stretches are cut at the key
/// moments of its body ([`Laws::to_line`]); its held list is read whole;
/// the others in its head ([`super::others`]) enter by the pot at its bed
/// ([`Laws::pot`]: food carried there is worth the hunger it fills, its
/// own and its own's through the tie); and what each class's best course
/// foresees for tonight is kept ([`Tonight`]), to be set against what
/// happens.
///
/// It decides nothing: it writes neither the mind, the world nor the
/// memory, and searches no way.
#[allow(
    clippy::too_many_lines,
    reason = "the options formed, each course projected and compared, top to bottom"
)]
pub(super) fn open(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    (hold, rivals, home): (Option<Piece>, &[(i64, Rival)], Option<Pos>),
    (dark_of, night): (&DarkOf<'_>, Night),
) -> Open {
    // The options: what it holds, every rival offered, its home (walked to
    // now, its own heaps eaten there as it remembers them when hungry),
    // and staying here.
    let mut options: Vec<(Act, [Option<Piece>; 3], u8)> = Vec::with_capacity(rivals.len() + 3);
    if let Some(h) = hold {
        // Its held list read whole: what it is on, then what follows
        // (weighing step 5).
        let mut after = mind.course.after(h.key).iter().map(|e| e.piece);
        options.push((
            Act::of(h.key.kind),
            [Some(h), after.next(), after.next()],
            h.doubt,
        ));
    }
    for (_, r) in rivals {
        if hold.is_some_and(|h| h.key == r.piece.key) {
            continue;
        }
        options.push((
            Act::of(r.piece.key.kind),
            [Some(r.piece), None, None],
            r.piece.doubt,
        ));
    }
    let c = body.condition();
    let hungry = c.felt_hunger(&rules.needs).felt() && !c.full(&rules.needs);
    if let Some(home) = home {
        let meal = (hungry && mind.home_seen.0 > 0)
            .then(|| Piece::at(Kind::EatHearth, home, mind.home_seen.0));
        options.push((
            Act::Home,
            [Some(Piece::at(Kind::Endure, home, 0)), meal, None],
            0,
        ));
    }
    options.push((Act::Stay, [None, None, None], 0));
    let offered = options
        .iter()
        .filter_map(|(_, p, _)| p[0])
        .filter(|p| {
            matches!(p.key.kind, Kind::Store)
                || (p.key.kind == Kind::Eat && p.kj != u64::MAX && p.minutes > 0)
        })
        .map(|p| p.kj)
        .max();
    let laws = Laws::of(world, rules, body, mind, offered, (dark_of, night));
    laws.shadow.set(true);
    laws.cut.set(true);
    // The others in its head, and its own hunger's rise a journée as it
    // believes it: the pace it imagines theirs by.
    let others = Others::of(world, rules, (body, mind));
    let own_day = laws
        .hunger
        .rise(&super::soi::Gut::default(), 1_440, laws.hunger.burn(None))
        .0;
    let start = start_of(world, rules, (id, body), mind);
    let ctx = (world, rules, body);
    let bed = laws.night.get().bed;
    // Each option's act, then each departure for its bed; at its bed, the
    // pot there and what it foresees for tonight.
    let mut courses: Vec<(usize, State, Tonight)> = Vec::with_capacity(options.len() * 3);
    for (i, (_, pieces, _)) in options.iter().enumerate() {
        let mut s = start;
        for p in pieces.iter().flatten() {
            laws.piece(ctx, &mut s, p, Part::Whole);
        }
        if s.pos == bed {
            let tonight = laws.pot(body, &mut s, &others, own_day);
            courses.push((i, s, tonight));
            continue;
        }
        let walk = worth::walk_minutes(world, rules, body, laws.tiles(s.pos, bed));
        let mut leaves = vec![s.min];
        for at in [laws.light_min.saturating_sub(walk), laws.light_min] {
            if at > s.min && !leaves.contains(&at) {
                leaves.push(at);
            }
        }
        for at in leaves {
            let mut t = s;
            laws.rest_to(&mut t, at);
            laws.walk(world, rules, body, &mut t, bed);
            let tonight = laws.pot(body, &mut t, &others, own_day);
            courses.push((i, t, tonight));
        }
    }
    // One horizon: tomorrow's wake in tonight's bed.
    let mut best: Vec<Option<(i64, Tonight)>> = vec![None; options.len()];
    for (i, s, tonight) in &mut courses {
        laws.wake(s);
        if best[*i].is_none_or(|b| s.value > b.0) {
            best[*i] = Some((s.value, *tonight));
        }
    }
    let value = |i: usize| best[i].map_or(i64::MIN, |b| b.0);
    let mut win = (0..options.len())
        .max_by_key(|&i| (value(i), usize::MAX - i))
        .unwrap_or(0);
    // What it holds is the first option: to change, beat it by more than
    // the doubt of the two (D66).
    if hold.is_some() && win != 0 {
        let (on, b) = (value(0), value(win));
        let margin =
            (on.abs() * i64::from(options[0].2) + b.abs() * i64::from(options[win].2)) / 200;
        if b - on <= margin {
            win = 0;
        }
    }
    let mut values = [None; 7];
    let mut tonight = [None; 7];
    for (i, (act, _, _)) in options.iter().enumerate() {
        let k = Act::ALL.iter().position(|a| a == act).unwrap_or(6);
        if values[k].is_none_or(|v: i64| value(i) > v) {
            values[k] = Some(value(i));
            tonight[k] = best[i].map(|b| b.1);
        }
    }
    // The others as it imagines them at the fall of the night, the
    // strongest ties first.
    let mut by_tie: Vec<&super::others::Other> = others.list.iter().collect();
    by_tie.sort_by_key(|o| (std::cmp::Reverse(o.tie), o.who));
    let mut imagined = [None; 6];
    for (slot, o) in imagined.iter_mut().zip(by_tie) {
        *slot = Some(Imagined {
            who: o.who,
            bed: o.bed,
            hunger: o.hunger_after(own_day, laws.light_min),
            small: o.size < 1000,
            since: u32::try_from(o.since).unwrap_or(u32::MAX),
        });
    }
    Open {
        chose: options[win].0,
        values,
        courses: u8::try_from(courses.len()).unwrap_or(u8::MAX),
        tonight,
        others: imagined,
        stretches: u16::try_from(laws.stretches.get()).unwrap_or(u16::MAX),
        others_held: u8::try_from(others.list.len()).unwrap_or(u8::MAX),
    }
}

/// The point `part.0` of `part.1` parts of the straight line from `from`
/// to `to`.
fn toward(from: Pos, to: Pos, (walked, of): (u64, u64)) -> Pos {
    let (w, o) = (
        i64::try_from(walked).unwrap_or(0),
        i64::try_from(of.max(1)).unwrap_or(1),
    );
    let step = |a: i32, b: i32| {
        let d = i64::from(b) - i64::from(a);
        a + i32::try_from(d * w / o).unwrap_or(0)
    };
    Pos::new(step(from.x, to.x), step(from.y, to.y))
}

/// The pace and the effort, per mille of the flat's, of the straight walk
/// from `from` to `to` (M2 of « apprendre », lot 2): the grade between
/// its ends' heights; the flat's on a map with no heights.
fn slope_of(world: &World, (from, to): (Pos, Pos)) -> (u32, u32) {
    let (Some(a), Some(b)) = (world.height_dm(from), world.height_dm(to)) else {
        return (1000, 1000);
    };
    let run = far(from, to).isqrt().max(1);
    // Decimetres over tiles (metres): a hundred per mille a decimetre a
    // tile.
    let grade = i64::from(i32::from(b) - i32::from(a)) * 100 / run;
    let grade = i32::try_from(grade).unwrap_or(0);
    (
        crate::slope_pace_permille(grade),
        crate::slope_effort_permille(grade),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Calendar;
    use crate::crops::tests::content;
    use crate::{Gauge, Pos};

    /// A grown body at a camp of the valley, its mind adopted there; its
    /// thirst at `thirst`, its hunger at nothing.
    fn one(thirst: u32) -> (World, Content, super::super::Brains, BodyId) {
        let mut rules = content();
        rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
        // The game's journée: 4 h 30 of real time, a tick a second.
        let mut world = World::with_valley(Calendar::new(1, 16_200).unwrap(), &rules, 256);
        let id = world.spawn_at_camp().expect("grass by the camp");
        world.set_birth(
            id,
            30 * u64::from(world.calendar().days_per_age_year()),
            crate::content::Sex::Female,
        );
        world.bodies[0].condition.thirst = Gauge::at(thirst);
        world.bodies[0].condition.hunger = Gauge::at(0);
        world.bodies[0].condition.press_at(0);
        let mut brains = super::super::Brains::new(7);
        let camp = world.bodies[0].pos();
        brains.adopt_at(&world, &rules, id, camp);
        brains.minds.get_mut(&id).expect("its mind").home_seen = (0, 10_000);
        (world, rules, brains, id)
    }

    /// `one` with a second body by its camp, a child of its own in its
    /// notebook, 5 years old as it saw it born.
    fn with_child(hunger: u32) -> (World, Content, super::super::Brains, BodyId, BodyId) {
        let (mut world, rules, mut brains, id) = one(8);
        let camp = world.bodies[0].pos();
        let child = world.spawn_near(camp).expect("room by the camp");
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 5 * years, crate::content::Sex::Female);
        world.bodies[1].condition.size_permille = 450;
        world.bodies[1].condition.hunger = Gauge::at(hunger);
        let born = world.bodies[1].born_day();
        brains
            .minds
            .get_mut(&id)
            .expect("its mind")
            .own
            .push(super::super::circle::Close {
                who: child,
                weight: 200_000,
                peak: 200_000,
                kin: true,
                child: true,
                born,
                at: Some(camp),
                seen: None,
                gone_from: None,
                seen_gone: false,
            });
        (world, rules, brains, id, child)
    }

    #[test]
    fn one_out_of_sight_changes_nothing_of_what_is_believed_of_it() {
        // Weighing step 5 (23 December 2026), no telepathy: what a mind
        // holds of one of its own is written at a sighting, and by nothing
        // else. Out of its sight the other may starve or walk away: the
        // mind believes what it last saw, till it sees it again.
        use super::super::others::{Others, see_own};
        let (mut world, rules, mut brains, id, child) = with_child(20);
        let camp = world.bodies[0].pos();
        let held = |world: &World, brains: &super::super::Brains| {
            let mind = brains.minds.get(&id).expect("its mind");
            let body = world.body(id).expect("its body");
            Others::of(world, &rules, (body, mind)).list
        };
        // Never seen: not held.
        world.bodies[1].at = Pos::new(camp.x + 200, camp.y).centre();
        assert!(held(&world, &brains).is_empty(), "never seen, not held");
        // Seen by its camp: held as it shows.
        world.bodies[1].at = Pos::new(camp.x + 1, camp.y).centre();
        see_own(&world, &rules, camp, brains.minds.get_mut(&id).unwrap());
        let seen = held(&world, &brains);
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].who, child);
        assert_eq!((seen[0].hunger, seen[0].size), (20_000, 450));
        assert_eq!(seen[0].bed, Some(Pos::new(camp.x + 1, camp.y)));
        let kept = brains.minds.get(&id).unwrap().own[0].seen;
        // Out of its sight it starves, grows and walks off: nothing the
        // mind holds of it moves.
        world.bodies[1].at = Pos::new(camp.x + 200, camp.y + 50).centre();
        world.bodies[1].condition.hunger = Gauge::at(90);
        world.bodies[1].condition.size_permille = 900;
        let unseen = held(&world, &brains);
        assert_eq!(
            (unseen[0].hunger, unseen[0].size, unseen[0].since),
            (seen[0].hunger, seen[0].size, seen[0].since),
            "read out of sight"
        );
        // Where it believes it: where it knows it lives, from its memory.
        assert_eq!(unseen[0].bed, Some(camp));
        // Standing where it believed it and not seeing it, it believes it
        // there no more now; what it showed last is still what it showed,
        // and one absence does not say it sleeps there no more (D79
        // amended, 28 December 2026: where it lives is another belief).
        see_own(&world, &rules, camp, brains.minds.get_mut(&id).unwrap());
        assert_eq!(brains.minds.get(&id).unwrap().own[0].seen, kept);
        assert_eq!(brains.minds[&id].own[0].believed_at(), None);
        let gone = held(&world, &brains);
        assert_eq!((gone[0].hunger, gone[0].size), (20_000, 450));
        assert_eq!(gone[0].bed, Some(camp), "out, not moved away");
        // Seen again, it is held as it shows now.
        world.bodies[1].at = Pos::new(camp.x + 1, camp.y).centre();
        see_own(&world, &rules, camp, brains.minds.get_mut(&id).unwrap());
        let again = held(&world, &brains);
        assert_eq!((again[0].hunger, again[0].size), (90_000, 900));
        // Imagined since: risen at the pace the mind gives it, its own.
        assert_eq!(again[0].hunger_after(48_000, 30), 91_000);
    }

    #[test]
    fn one_not_seen_where_it_was_believed_is_believed_there_no_more_whichever_memory_held_the_place()
     {
        // D79 amended (28 December 2026): « un fait vérifié est un fait
        // avéré ». A mind holds two places of one of its own, where it
        // lives and where it last saw it; standing in sight of either and
        // not seeing it strikes that one, and a sighting gives both back.
        use super::super::others::see_own;
        let (mut world, rules, mut brains, id, _) = with_child(20);
        let camp = world.bodies[0].pos();
        let far = Pos::new(camp.x + 200, camp.y);
        let look = |world: &World, brains: &mut super::super::Brains, here: Pos| {
            see_own(world, &rules, here, brains.minds.get_mut(&id).unwrap());
            let c = &brains.minds[&id].own[0];
            (
                c.believed_at(),
                c.last_seen().map(|s| s.at),
                c.seen.map(|s| s.at),
            )
        };
        // Seen far from where it lives: both places are believed.
        world.bodies[1].at = far.centre();
        assert_eq!(
            look(&world, &mut brains, far),
            (Some(camp), Some(far), Some(far))
        );
        // It walks off. From the camp, not seen there: the home is struck,
        // the place last seen, out of sight, still believed.
        world.bodies[1].at = Pos::new(camp.x, camp.y + 300).centre();
        assert_eq!(
            look(&world, &mut brains, camp),
            (None, Some(far), Some(far))
        );
        // Standing where it last saw it, not seen there: struck too, at
        // the first look and at every later one; what it saw stays.
        assert_eq!(look(&world, &mut brains, far), (None, None, Some(far)));
        assert_eq!(look(&world, &mut brains, camp), (None, None, Some(far)));
        // Seen again, where it now stands: believed again.
        let now = Pos::new(camp.x, camp.y + 300);
        assert_eq!(
            look(&world, &mut brains, now),
            (Some(camp), Some(now), Some(now))
        );
    }

    #[test]
    fn the_same_hours_without_a_drink_cost_the_same_thirst_however_a_list_cuts_them() {
        // 28 December 2026: its thirst over a stretch is the area under
        // its body's curve, so one long rest and the same minutes cut into
        // a walk, a gathering and rests sum to the same cost; before, each
        // stretch at its middle's level, and the one long stretch was
        // read well under its pieces.
        use super::super::others::see_own;
        let (world, rules, mut brains, id, _) = with_child(50);
        let camp = world.bodies[0].pos();
        see_own(&world, &rules, camp, brains.minds.get_mut(&id).unwrap());
        let mind = brains.minds.get(&id).expect("its mind");
        let body = world.body(id).expect("its body");
        let night = Night {
            bed: camp,
            warmth: 0,
        };
        let dark = |_: Pos, _: Night| (0, 0);
        let laws = Laws::of(&world, &rules, body, mind, None, (&dark, night));
        let start = start_of(&world, &rules, (id, body), mind);
        let (law, rate) = (laws.thirst, laws.thirst_rate);
        assert!(rate > 0);
        // The law: from below its threshold to the gauge's top and past
        // it, whole or in pieces of any length.
        let from = start.thirst.min(5_000);
        let whole = law.over(from, from + rate * 2_000, 2_000);
        let mut cut = 0;
        let mut at = from;
        for m in [14, 26, 475, 32, 1, 900, 552] {
            cut += law.over(at, at + rate * m, m);
            at += rate * m;
        }
        assert!(whole > 0);
        assert!((whole - cut).abs() <= 7, "{whole} whole, {cut} cut");
        // Not its middle's level: felt for the first time at the very end,
        // the stretch costs something; never felt, nothing.
        let line = i64::from(rules.needs.worth.thirst_felt_from) * 1000;
        assert_eq!(law.over(0, line, 100), 0);
        assert!(
            law.over(line, line + rate * 400, 400)
                > 400 * i128::from(law.per_minute(line + rate * 200))
        );
        // The weighing's reading, awake: one stretch and its pieces, to
        // the gauge's top and past it; asleep, only its minutes at the top.
        let at = start.thirst.min(5_000);
        let all = 100_000 / rate + 300;
        let one = laws.thirst_over(at, all, 0);
        let (mut pieces, mut level, mut left) = (0, at, all);
        for m in [14, 26, 475, 32, i64::MAX] {
            let m = m.min(left);
            pieces += laws.thirst_over(level, m, 0);
            level = (level + rate * m).min(100_000);
            left -= m;
        }
        assert!((one - pieces).abs() <= 5, "{one} whole, {pieces} cut");
        assert_eq!(laws.thirst_over(line, 300, 300), 0);
        assert_eq!(
            laws.thirst_over(100_000, 300, 300),
            300 * i128::from(law.per_minute(100_000))
        );
    }

    #[test]
    fn a_span_of_time_costs_the_same_whole_or_in_two_pieces() {
        // The trial « même temps, même coût » (25 December 2026): a
        // stretch pays the sum of what each of its instants costs, so
        // the same minutes cost the same however a list cuts them.
        // Before, each piece paid its minutes × the price of its middle,
        // and one long stretch cost less than the same span in two. (Its
        // thirst: the test above, 28 December 2026.)
        let (world, rules, brains, id) = one(9);
        let mind = brains.minds.get(&id).expect("its mind");
        let body = world.body(id).expect("its body");
        let night = Night {
            bed: body.pos(),
            warmth: 0,
        };
        let dark = |_: Pos, _: Night| (0, 0);
        let laws = Laws::of(&world, &rules, body, mind, None, (&dark, night));
        let start = start_of(&world, &rules, (id, body), mind);
        // Its fat spent, the same.
        let lean = |m: i64| laws.food.reserve / 2 + m * 1_000_000 / 1_440;
        assert_eq!(
            laws.food.over(lean(0), lean(144), (144, 144))
                + laws.food.over(lean(144), lean(432), (288, 288)),
            laws.food.over(lean(0), lean(432), (432, 432)),
        );
        // A whole stretch awake, every need together: the same value to
        // the body's rounding (its liver and its fat move by whole
        // joules a piece), a thousandth of what the span costs at most.
        // (An effort's fatigue is still paid at the fatigue felt where
        // its stretch begins: not this trial's.)
        let by = (Holder::Body, NOWHERE);
        let span: u64 = 400;
        for spend in [Spend::Awake, Spend::Rest] {
            let (mut one, mut two) = (start, start);
            laws.pass(&mut one, span, spend, by);
            laws.pass(&mut two, span / 3, spend, by);
            laws.pass(&mut two, span - span / 3, spend, by);
            assert!(one.value < start.value, "the span costs");
            let cost = start.value - one.value;
            assert!(
                (one.value - two.value).abs() <= cost / 1000 + 2,
                "whole {} and in two {}",
                one.value,
                two.value
            );
            assert_eq!((one.min, one.thirst), (two.min, two.thirst));
        }
    }

    #[test]
    fn a_stretch_is_cut_where_a_need_of_its_body_crosses_its_line_and_the_pot_fills_its_own() {
        // Weighing step 5 (23 December 2026), the shadow's reading: a
        // stretch ends at the minute its thirst begins to be felt, by the
        // pace it believes; food carried to its bed is worth the hunger it
        // imagines of the child it believes sleeps there, and nothing more
        // without it.
        use super::super::others::{Others, see_own};
        let (world, rules, mut brains, id, _) = with_child(50);
        let camp = world.bodies[0].pos();
        see_own(&world, &rules, camp, brains.minds.get_mut(&id).unwrap());
        let mind = brains.minds.get(&id).expect("its mind");
        let body = world.body(id).expect("its body");
        let night = Night {
            bed: camp,
            warmth: 0,
        };
        let dark = |_: Pos, _: Night| (0, 0);
        let laws = Laws::of(&world, &rules, body, mind, None, (&dark, night));
        let start = start_of(&world, &rules, (id, body), mind);
        let from = i64::from(rules.needs.worth.thirst_felt_from) * 1000;
        assert!(start.thirst < from && laws.thirst_rate > 0);
        // The window ends where its thirst crosses, by the gap over its
        // pace; a line of its hunger crossed sooner cuts it sooner.
        let gap =
            u64::try_from((from - start.thirst + laws.thirst_rate - 1) / laws.thirst_rate).unwrap();
        assert!((1..1_440).contains(&gap), "felt within the journée");
        let m = laws.to_line(&start, 1_440, Spend::Rest);
        let burn = laws
            .hunger
            .burn(Some(laws.exertion(Spend::Rest, start.fed)));
        let press = |m: u64| {
            laws.press.level(
                laws.press.after(start.liver, &start.gut, m),
                &laws.hunger.after(&start.gut, m, burn),
            )
        };
        if m < gap {
            assert!(press(m) >= 1000 && press(m - 1) < 1000, "its hunger's line");
        } else {
            assert_eq!(m, gap, "its thirst's line");
        }
        assert_eq!(
            laws.to_line(&start, gap.min(m) - 1, Spend::Rest),
            gap.min(m) - 1
        );
        // Cut, it reads more stretches to the same minute and the same
        // body. Every list is read cut now, its body's law read at each
        // of its moments (the outing as lived, 26 December 2026); before,
        // the weighing that decided read one stretch.
        let by = (Holder::Body, NOWHERE);
        let (mut whole, mut cut) = (start, start);
        assert!(laws.cut.get());
        laws.cut.set(false);
        laws.pass(&mut whole, 600, Spend::Rest, by);
        assert_eq!(laws.stretches.get(), 0);
        laws.cut.set(true);
        laws.pass(&mut cut, 600, Spend::Rest, by);
        assert!(laws.stretches.get() >= 2);
        assert_eq!((cut.min, cut.thirst), (whole.min, whole.thirst));
        // The pot at its bed.
        let others = Others::of(&world, &rules, (body, mind));
        let mut carrying = start;
        carrying.carried = 5_000;
        let (mut alone, mut with) = (carrying, carrying);
        let none = laws.pot(body, &mut alone, &Others::default(), 48_000);
        let some = laws.pot(body, &mut with, &others, 48_000);
        assert_eq!(none.asked_kj, [0, 0, 0]);
        assert_eq!(alone.value, carrying.value, "nobody's hunger to fill");
        assert!(some.asked_kj[1] > 0, "the child's hunger, imagined");
        assert_eq!(some.asked_kj[2], 0);
        assert!(with.value > carrying.value);
        // One it believes sleeps elsewhere asks nothing of this bed.
        let mut far = carrying;
        far.pos = Pos::new(camp.x + 300, camp.y);
        assert_eq!(laws.pot(body, &mut far, &others, 48_000).asked_kj[1], 0);
    }

    fn water_at(at: Pos) -> (i64, Rival) {
        (
            1,
            Rival {
                step: Step::Thirst,
                piece: Piece::at(Kind::Drink, at, 0),
                then: None,
            },
        )
    }

    fn weighed(
        world: &World,
        rules: &Content,
        brains: &super::super::Brains,
        id: BodyId,
        (hold, rivals): (Option<Piece>, &[(i64, Rival)]),
    ) -> Weighed {
        weighed_fearing(world, rules, brains, id, (hold, rivals), (0, 0))
    }

    /// The same, its fears of a walk in the dark at `dark` (by the walk,
    /// by the night), in per mille of its day of need.
    fn weighed_fearing(
        world: &World,
        rules: &Content,
        brains: &super::super::Brains,
        id: BodyId,
        (hold, rivals): (Option<Piece>, &[(i64, Rival)]),
        dark: (i64, i64),
    ) -> Weighed {
        let mind = brains.minds.get(&id).expect("its mind");
        let body = world.body(id).expect("its body");
        weigh(
            world,
            rules,
            (id, body),
            mind,
            (hold, rivals, None),
            (
                &|_, _| dark,
                // One bed, its home: these tests read the lists' pieces.
                &Beds {
                    home: Some(Night {
                        bed: mind.ways.home,
                        warmth: 0,
                    }),
                    out: false,
                    camp: mind.ways.home,
                    at_camp: &|_| false,
                    warmth: &|_| 0,
                    price: &|_, _| 0,
                },
            ),
        )
        .expect("weighed")
    }

    /// The lot's laws in one small world (P1, 14 December 2026; the
    /// projection, 23 December 2026): at its camp in the night, a water
    /// ten minutes off. Far gone in thirst, it goes now: at the loss that
    /// kills, its thirst weighs asleep too. Thirsty at 30, it sleeps:
    /// staying is the list that puts its drink off, a need is felt awake
    /// and not asleep, and the dawn is news that weighs again; whether it
    /// fears the dark or not, the walk now costs it more than its sleep.
    /// Before, a list « the same answer after the sleep » was formed for
    /// its thirst and hunger alone, a case written for two needs.
    #[test]
    fn at_night_by_its_camp_a_thirst_waits_for_dawn_and_far_gone_goes() {
        let night = |thirst: u32, vitality: u32, dark: (i64, i64)| {
            let (mut world, rules, mut brains, id) = one(thirst);
            // Deep in the night: a tenth of the journée past its fall.
            world.tick.0 = world.calendar().ticks_per_day() * 85 / 100;
            // The day awake behind it: drowsy, as at any nightfall.
            world.bodies[0].condition.fatigue = Gauge::at(90);
            world.bodies[0].condition.vitality = Gauge::at(vitality);
            brains.minds.get_mut(&id).expect("its mind").light_umin = 0;
            let here = world.bodies[0].pos();
            let at = Pos::new(here.x + 240, here.y);
            let w = weighed_fearing(&world, &rules, &brains, id, (None, &[water_at(at)]), dark);
            (w.first, w.shade)
        };
        let (first, shade) = night(100, 90, (500, 0));
        assert_eq!(first, First::Rival(Step::Thirst), "{shade:?}");
        let (first, shade) = night(30, 100, (500, 0));
        assert_eq!(first, First::Nothing, "{shade:?}");
        let (first, shade) = night(30, 100, (0, 0));
        assert_eq!(first, First::Nothing, "{shade:?}");
    }

    /// Gathering for its store here, two hours of it left at a plant
    /// giving 600 kJ an hour.
    fn gathering(at: Pos) -> Piece {
        Piece {
            key: Key {
                kind: Kind::Store,
                at,
            },
            minutes: 120,
            stop: 120,
            kj: 600,
            done: 0,
            doubt: 0,
            gain: 0,
            who: None,
            keeps: 0,
            kg_kj: 0,
            thing: None,
        }
    }

    /// A fifth of the journée gone: its mind knows the light it has left
    /// till nightfall, as each thought sets it.
    fn morning(world: &mut World, rules: &Content, brains: &mut super::super::Brains, id: BodyId) {
        world.tick.0 = world.calendar().ticks_per_day() / 5;
        let night = u64::from(rules.needs.night_from_percent.get(world.time().season));
        brains.minds.get_mut(&id).expect("its mind").light_umin =
            1_440 * (night - 20) / 100 * 1_000_000;
    }

    /// A gatherer, thirsty at `thirst` in the morning, a water `tiles` off
    /// as its rival and as its usual life's answer: what it does first.
    fn gatherer(thirst: u32, tiles: i32) -> First {
        let (mut world, rules, mut brains, id) = one(thirst);
        morning(&mut world, &rules, &mut brains, id);
        let here = world.bodies[0].pos();
        let at = Pos::new(here.x + tiles, here.y);
        let w = weighed(
            &world,
            &rules,
            &brains,
            id,
            (Some(gathering(here)), &[water_at(at)]),
        );
        w.first
    }

    #[test]
    fn a_thirsty_gatherer_by_the_water_drinks_first_and_its_gathering_waits() {
        // Thirst at 23 (old 70, lot S1's gauge to death), the water three
        // tiles away: two hours more of thirst felt cost more than the
        // walk there and back.
        assert_eq!(gatherer(23, 3), First::Rival(Step::Thirst));
    }

    /// The far moment's lot, its laws together in one small world (25
    /// December 2026, [`super::super::far`]): a body fed in the morning,
    /// what tonight asks met, two hours of gathering at 15 MJ an hour
    /// twenty tiles off; what it does first, by the far moment it holds
    /// the journées it believes the food keeps, and what it remembers
    /// laid at home (`laid`, kJ).
    fn for_later(
        far: Option<super::super::far::Fars>,
        keeps: u32,
        (laid, tiles): (u64, i32),
    ) -> (First, bool) {
        let (mut world, rules, mut brains, id) = one(0);
        morning(&mut world, &rules, &mut brains, id);
        let here = world.bodies[0].pos();
        {
            let mind = brains.minds.get_mut(&id).expect("its mind");
            mind.home_seen = (laid, 0);
            mind.far = far.unwrap_or_default();
        }
        let piece = Piece {
            kj: 15_000,
            ..gathering(Pos::new(here.x + tiles, here.y))
        }
        .keeping(keeps);
        let rival = Rival {
            step: Step::GatherStore,
            piece,
            then: None,
        };
        // The same place gathered to eat of: its mouth is fed there either
        // way (the outing as lived, 26 December 2026); what is weighed is
        // filling its arms beyond its meal.
        let meal = Rival {
            step: Step::Hunger,
            piece: Piece {
                key: Key {
                    kind: Kind::Eat,
                    at: piece.key.at,
                },
                keeps: 0,
                ..piece
            },
            then: None,
        };
        let body = world.body(id).expect("its body");
        let mind = brains.minds.get(&id).expect("its mind");
        let b = bound((&world, &rules), body, mind, &piece);
        let m = bound((&world, &rules), body, mind, &meal.piece);
        let w = weighed(
            &world,
            &rules,
            &brains,
            id,
            (None, &[(m, meal), (b, rival)]),
        );
        (w.first, w.far_decided.is_some())
    }

    #[test]
    fn what_a_list_leaves_for_a_far_moment_is_weighed_and_can_lose() {
        // Rewritten to the law (the outing as lived, 26 December 2026):
        // its mouth is fed at the place either way, so the choice the far
        // moment makes is the project lead's « est-ce que je vais stocker
        // ou pas ? »: eating there, or filling its arms there too. Before,
        // the gathering for later fed nobody and was weighed against
        // staying.
        use super::super::far::Fars;
        let goes = First::Rival(Step::GatherStore);
        let eats = First::Rival(Step::Hunger);
        let first = |far, keeps, held| for_later(far, keeps, held).0;
        // No far moment held, what tonight asks met: it eats there and
        // fills no arms.
        assert_eq!(first(None, 64, (0, 200)), eats);
        // A hunger of four days of need twenty journées ahead, as likely
        // as not, a patience of a season: nuts that keep are gathered.
        let lean = || Some(Fars::one(20, (30_000, 0), 500, 16));
        assert_eq!(first(lean(), 64, (0, 200)), goes);
        // Berries that rot in three journées are not there then.
        assert_eq!(first(lean(), 3, (0, 200)), eats);
        // Its heaps covering the hunger it knew, one more is worth nothing.
        assert_eq!(
            first(
                Some(Fars::one(20, (30_000, 30_000), 500, 16)),
                64,
                (30_000, 200)
            ),
            eats
        );
        // Seen once and with little patience, the same nuts a long walk
        // off: the weighing says no.
        let weak = || Some(Fars::one(20, (30_000, 0), 200, 1));
        assert_eq!(first(weak(), 64, (0, 1_500)), eats);
        assert_eq!(first(weak(), 64, (0, 200)), goes);
    }

    /// The lot's laws together in one small world (25 December 2026): a
    /// body at its home in the morning, 8 MJ of nuts in its arms, a
    /// hunger of four days of need twenty journées ahead. What it holds
    /// is not yet laid: staying leaves nothing there, laying leaves what
    /// it carried, and that is the whole of what laying is worth. A
    /// gathering weighed is what its arms take: room for 500 g of a food
    /// of 10 MJ a kilogram is 5 MJ, twenty minutes at 15 MJ an hour,
    /// whatever it lacks; come home, the act « carry home and lay » has
    /// laid what its arms held; lying out, it laid nothing.
    #[test]
    fn what_is_held_is_not_yet_laid_and_a_gathering_is_what_its_arms_take() {
        use super::super::far::Fars;
        let (mut world, rules, mut brains, id) = one(0);
        morning(&mut world, &rules, &mut brains, id);
        {
            let mind = brains.minds.get_mut(&id).expect("its mind");
            mind.home_seen = (0, 0);
            mind.far = Fars::one(20, (30_000, 0), 500, 16).carrying(8_000);
            mind.room_g = 500;
        }
        let mind = brains.minds.get(&id).expect("its mind");
        let body = world.body(id).expect("its body");
        let home = mind.ways.home;
        let night = Night {
            bed: home,
            warmth: 0,
        };
        let dark = |_: Pos, _: Night| (0, 0);
        let laws = Laws::of(&world, &rules, body, mind, None, (&dark, night));
        let ctx = (&world, &rules, body);
        let mut start = start_of(&world, &rules, (id, body), mind);
        start.carried = 8_000;
        let beds = |home: Option<Night>| Beds {
            home,
            out: false,
            camp: night.bed,
            at_camp: &|_| false,
            warmth: &|_| 0,
            price: &|_, _| 0,
        };
        let none = (None, Part::Whole);
        let far_of = |first: Option<Piece>, home: Option<Night>| {
            to_wake(
                &laws,
                ctx,
                (start, &[(first, Part::Whole), none, none]),
                &beds(home),
            )
            .0
            .far
        };
        let worth = |laid: u64, new: u64| mind.far.worth(laws.need, (0, laid), (new, 64));
        assert_eq!(far_of(None, Some(night)), 0, "held, not laid");
        let lay = Piece::at(Kind::Lay, home, 0);
        assert!(worth(8_000, 0) > 0);
        let laid = far_of(Some(lay), Some(night));
        assert_eq!(laid, worth(8_000, 0));
        assert_eq!(bound((&world, &rules), body, mind, &lay), worth(8_000, 0));
        let nuts = gather_at(mind, 15_000, (home, true, 30_000))
            .in_arms(10_000, mind)
            .keeping(64);
        assert_eq!(nuts.minutes, 20);
        // Its mouth eats of what its hands pick and of what its arms hold
        // when its hunger opens through the day (the outing as lived, 26
        // December 2026): its far moment finds what its mouth left, more
        // than the laying alone. Before, the whole 8 MJ and 5 MJ.
        let more = far_of(Some(nuts), Some(night));
        assert!(laid < more && more < worth(8_000, 5_000), "{more}");
        assert_eq!(far_of(Some(nuts), None), 0, "lying out, nothing is laid");
        // Its arms free, laying is worth the armful they can then take:
        // the list « lay, then gather » is weighed whole, and the
        // gathering is held as its next objective, its own proposer's.
        let away = Piece {
            key: Key {
                kind: Kind::Store,
                at: Pos::new(home.x + 20, home.y),
            },
            ..nuts
        };
        let rival = Rival {
            step: Step::PutDown,
            piece: lay,
            then: Some((Step::GatherStore, away)),
        };
        let w = weighed(&world, &rules, &brains, id, (None, &[(1, rival)]));
        assert_eq!(w.first, First::Rival(Step::PutDown));
        assert_eq!(w.first_entry.step, Some(Step::PutDown));
        let next = w.rest[0].expect("the gathering follows");
        assert_eq!((next.step, next.key()), (Some(Step::GatherStore), away.key));
        // With nothing after it and nothing in its arms, laying is worth
        // nothing: it stays.
        let w = weighed(
            &world,
            &rules,
            &brains,
            id,
            (None, &[(1, Rival::of(Step::PutDown, lay))]),
        );
        assert_eq!(w.first, First::Nothing);
    }

    #[test]
    fn a_gatherer_not_yet_thirsty_drinks_before_two_hours_of_gathering() {
        // Thirst at 7, under the line it is felt from
        // (`worth.thirst_felt_from`, 10), the water a walk away: the same
        // walk before or after its two hours of gathering, and drunk
        // first its thirst is not felt through them (the projection, 23
        // December 2026). With the thirst of a stretch its area alone (28
        // December 2026) the gathering came first; every list read from
        // key moment to key moment of its body, with its hand's law
        // inside (the outing as lived, 30 December 2026), the drink
        // comes first again.
        assert_eq!(gatherer(7, 60), First::Rival(Step::Thirst));
    }

    #[test]
    fn staying_relieves_nothing_a_thirst_felt_goes_to_the_water_it_knows() {
        // The projection (23 December 2026): thirsty at 15 by its camp in
        // the morning, nothing held, a water 100 tiles off its rival.
        // Staying relieves nothing: its thirst goes on rising through the
        // day, felt each minute of light, and the walk costs less. Before
        // (E, 15 December 2026), staying was lent the drink of a water at
        // hand past the horizon, and this test asserted that credit.
        let (mut world, rules, mut brains, id) = one(15);
        morning(&mut world, &rules, &mut brains, id);
        let here = world.bodies[0].pos();
        let far = Pos::new(here.x + 100, here.y);
        let w = weighed(&world, &rules, &brains, id, (None, &[water_at(far)]));
        assert_eq!(w.first, First::Rival(Step::Thirst), "{:?}", w.shade);
    }

    /// The projection's laws in one small world (23 December 2026): a
    /// hunger that presses, a gathering it knows 200 tiles off. In the
    /// morning it goes: staying, its hunger presses all the day's light.
    /// With the light about to fall and the dark feared, the same answer
    /// after its sleep wins: nothing pressed asleep, the dark not walked.
    #[test]
    fn a_pressing_hunger_goes_to_the_food_it_knows_by_day_and_keeps_it_for_dawn_at_nightfall() {
        let first = |light_min: u64| {
            let (mut world, rules, mut brains, id) = one(0);
            morning(&mut world, &rules, &mut brains, id);
            world.bodies[0].condition.hunger = Gauge::at(80);
            world.bodies[0].condition.press_at(80);
            brains.minds.get_mut(&id).expect("its mind").light_umin = light_min * 1_000_000;
            let here = world.bodies[0].pos();
            let piece = Piece {
                key: Key {
                    kind: Kind::Eat,
                    at: Pos::new(here.x + 200, here.y),
                },
                minutes: 60,
                stop: 60,
                kj: 1_500,
                done: 0,
                doubt: 0,
                gain: 0,
                who: None,
                keeps: 0,
                kg_kj: 0,
                thing: None,
            };
            let rival = (
                1,
                Rival {
                    step: Step::Hunger,
                    piece,
                    then: None,
                },
            );
            let w = weighed_fearing(&world, &rules, &brains, id, (None, &[rival]), (500, 0));
            (w.first, w.shade)
        };
        let (went, shade) = first(600);
        assert_eq!(went, First::Rival(Step::Hunger), "{shade:?}");
        let (kept, shade) = first(5);
        assert_eq!(kept, First::Nothing, "{shade:?}");
    }

    #[test]
    fn hungry_when_a_minute_of_its_hunger_costs_a_minute_of_its_work() {
        // Lot S2 (16 December 2026): the yes/no readers read what the
        // weighing pays; its day's hunger weighs a minute of work only at
        // a day's room, its exhaustion a pain of its fat spent.
        let (mut world, rules, brains, id) = one(0);
        let reserve = world.bodies[0].condition.reserve_j(&rules.needs);
        let mut at = |room: u32, ketosis: u32, spent_percent: u64| {
            let c = &mut world.bodies[0].condition;
            c.hunger = Gauge::at(room);
            c.press_at(room);
            c.ketosis = ketosis;
            c.deficit_j = reserve * spent_percent / 100;
            super::super::feels_hungry(&world, &rules, &world.bodies[0], brains.mind(id))
        };
        assert!(!at(0, 0, 0), "fed");
        assert!(!at(60, 0, 0), "60 points: 60 % of a minute");
        assert!(at(100, 0, 0), "a day's room: a minute");
        assert!(!at(100, 500_000, 0), "half stilled by its ketosis");
        assert!(!at(1, 0, 10), "a tenth of its fat spent: little");
        // Model B (23 December 2026): its road without food is longer (17
        // journées of fat, 12 of last reserve), so its death is spread over
        // more minutes: its exhaustion alone weighs a minute of work from
        // about half its fat spent (two fifths, on lot 1d's 5 journées).
        assert!(!at(1, 1_000_000, 40), "two fifths spent: not yet");
        assert!(
            at(1, 1_000_000, 60),
            "three fifths spent, whatever its ketosis"
        );
        // Lot 1a (21 December 2026): its head reads only what it feels;
        // full (no room left today), it feels no hunger, whatever its fat.
        assert!(!at(0, 0, 60), "full: three fifths spent, nothing felt");
    }

    #[test]
    fn exhaustion_s_road_without_food_sums_to_its_death_and_a_meal_walks_its_share_back() {
        // Lot S2 (16 December 2026): exhaustion, the share of its fat
        // spent, is priced as a pain of its level; the minutes of light of
        // its whole road without food, from a full reserve to its death,
        // sum to its own death, and a meal walks back the share of the
        // road its food covers.
        let (world, rules, _, id) = one(0);
        let body = world.body(id).expect("its body");
        let soi = super::super::soi::Soi::innate(&world, &rules);
        let law = FoodLaw::of(&world, &rules, (body, &soi), 200);
        assert!(law.priced());
        let starve = soi.starve(&rules);
        let end = law.reserve + starve;
        let (mut lean, mut sum) = (0, 0_i64);
        while lean < end {
            sum += law.per_minute_at(law.share(lean + law.rise / 2));
            lean += law.rise;
        }
        assert!(
            (sum - law.death).abs() * 100 < law.death,
            "{sum} against {}",
            law.death
        );
        assert!(
            law.per_minute_at(law.share(law.reserve / 2)) * 2
                < law.per_minute_at(law.share(law.reserve)),
            "convex"
        );
        assert_eq!(
            law.per_minute_at(law.share(0)),
            0,
            "a full reserve costs nothing"
        );
        // A day of food at half its reserve walks back more than at a
        // tenth, and the whole road's food its death.
        let day = 1_000_000;
        assert!(law.relief(law.reserve / 2, day) > law.relief(law.reserve / 10, day));
        let whole = law.relief(end, end);
        assert!((whole - law.death).abs() * 100 < law.death, "{whole}");
    }

    /// The hour it foresees reads its glance's own inequality ahead
    /// (weigh on news, 23 December 2026): the points a need has to reach
    /// for its answer to pay what it lacked, a point at least; none with
    /// no answer weighed, or past the top of its gauge. An answer come to
    /// its hands wakes it when it had none, or by what the last lacked.
    #[test]
    fn the_glance_read_ahead_and_an_answer_come_to_hand() {
        let glance = Glance {
            at: [10, 40],
            lack: [3_000, 0],
            hunger_per_point: 500,
            answer: [Some(1_000), None],
        };
        // A drink relieves a thousand a point: three points pay 3000.
        let relief = |p: u32| i64::from(p) * 1_000;
        assert_eq!(glance.points_to_pay(relief), [Some(13), Some(41)]);
        let far = Glance {
            lack: [i64::MAX, 40_000],
            ..glance
        };
        // No answer weighed for its thirst; its hunger cannot rise 80
        // points from 40.
        assert_eq!(far.points_to_pay(relief), [None, None]);
        // In its hands: one it did not hold, worth something; or one that
        // beats its last answer by what it lacked.
        assert!(glance.at_hand_wakes(1, 1, true));
        assert!(!glance.at_hand_wakes(1, 0, true));
        assert!(!glance.at_hand_wakes(0, 3_999, false));
        assert!(glance.at_hand_wakes(0, 4_000, false));
    }
    /// The guard of the one door (every objective holds its expectation,
    /// 23 December 2026, [`super::expect`]): every kind of objective there
    /// is ([`Kind::ALL`], whose match refuses a kind not listed) is read by
    /// the projection into an expectation, and the one mechanism reads it:
    /// its walk passed by far, the holder of its way is corrected; its
    /// work passed by far, the holder that priced it. The kinds the
    /// weighing prices at no minute to their state when they lie at hand
    /// are named here (a meal, a drink, staying, its bed, laying what it
    /// carries: no minute; its hands' deeds: the step under way, not the work to its state): they
    /// hold nothing to compare in time, and this fails if that list
    /// changes.
    #[test]
    fn every_kind_of_objective_holds_its_expectation_and_the_one_mechanism_reads_it() {
        use super::super::expect::{Beliefs, Serving};
        let (world, rules, mut brains, id) = one(30);
        // Its meal open: a gathering it eats of lasts while its mouth
        // takes (the outing as lived, 26 December 2026).
        brains.minds.get_mut(&id).expect("its mind").at_meal = true;
        let mind = brains.minds.get(&id).expect("its mind");
        let body = world.body(id).expect("its body");
        let here = body.pos();
        let night = Night {
            bed: mind.ways.home,
            warmth: 0,
        };
        let laws = Laws::of(&world, &rules, body, mind, None, (&|_, _| (0, 0), night));
        let start = start_of(&world, &rules, (id, body), mind);
        let ctx = (&world, &rules, body);
        let piece = |kind: Kind, at: Pos| match kind {
            Kind::Drink | Kind::EatHearth | Kind::Endure | Kind::Bed | Kind::Lay | Kind::Beside => {
                Piece::at(kind, at, 0)
            }
            Kind::Eat | Kind::Store => Piece {
                minutes: 30,
                stop: 30,
                ..Piece::at(kind, at, 600)
            },
            Kind::Gesture => Piece {
                minutes: 30,
                stop: 30,
                ..Piece::at(kind, at, 0)
            },
            Kind::Way => Piece::way(at, 30, 5),
            Kind::Project => Piece::project(at, 5),
            Kind::Embrace => Piece::embrace(at, BodyId(2), 15, 5),
        };
        let read = |kind: Kind, at: Pos| {
            let mut s = start;
            laws.entry(ctx, &mut s, (&piece(kind, at), Part::Whole), (None, 0))
        };
        let far_off = Pos::new(here.x + 40, here.y);
        let mut timeless = Vec::new();
        for kind in Kind::ALL {
            assert_eq!(Kind::ALL[kind.index()], kind);
            // Away from it, every kind holds its walk, and its walk passed
            // by far is news that corrects its way.
            let e = read(kind, far_off);
            assert!(e.expects.timed(), "{kind:?} away holds nothing");
            // Every holder has lived a gap: its usual.
            let mut beliefs = Beliefs::default();
            for by in Holder::ALL {
                beliefs.of_mut(by).lived(((0, 0), (0, 0)), 10, 10);
            }
            let mut serving = Serving::begin(&e.expects, beliefs.now(0, 10));
            let late = beliefs.now(1_000_000, 10);
            let rang = serving
                .glance(&e.expects, false, late)
                .unwrap_or_else(|| panic!("{kind:?}: its walk is not read"));
            assert_eq!(rang.by, Holder::Way, "{kind:?}");
            assert!(
                beliefs
                    .of_mut(rang.by)
                    .at_least(rang.address, rang.minutes, 1)
            );
            assert!(beliefs.of(rang.by).least(rang.address, 1) > 0, "{kind:?}");
            // At hand: its work, if the weighing prices it any minute.
            let e = read(kind, here);
            if !e.expects.timed() {
                timeless.push(kind);
                continue;
            }
            let mut serving = Serving::begin(&e.expects, beliefs.now(0, 10));
            let rang = serving
                .glance(&e.expects, true, late)
                .unwrap_or_else(|| panic!("{kind:?}: its work is not read"));
            assert_ne!(rang.by, Holder::Way, "{kind:?}");
            assert!(
                beliefs
                    .of_mut(rang.by)
                    .at_least(rang.address, rang.minutes, 1)
            );
            assert!(beliefs.of(rang.by).least(rang.address, 1) > 0, "{kind:?}");
        }
        assert_eq!(
            timeless,
            [
                Kind::Drink,
                Kind::EatHearth,
                Kind::Gesture,
                Kind::Way,
                Kind::Project,
                Kind::Endure,
                Kind::Bed,
                Kind::Lay,
                Kind::Beside
            ],
            "the kinds priced at no minute to their state at hand"
        );
    }
    /// The appreciation's lot 4a, its laws together on a small world: a
    /// woman and a man in each other's sight, neither wed nor kin, fed
    /// and rested. The body of each is woken by the other; one walks to
    /// the other and turns to it, the other answers of its own weighing,
    /// and the act made calms both and is written, as any good lived, on
    /// the page each holds of the other. Nobody is sent: one whose body
    /// the other does not wake (its kin, marked from childhood) is never
    /// weighed.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn two_in_sight_whose_bodies_wake_meet_make_the_act_and_write_it_on_each_others_page() {
        use super::super::circle::Kinship;
        use super::super::page::Need;
        let (mut world, rules, mut brains, woman) = one(8);
        let camp = world.bodies[0].pos();
        let man = world.spawn_near(camp).expect("room by the camp");
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(man, 30 * years, crate::content::Sex::Male);
        brains.adopt_at(&world, &rules, man, camp);
        brains.minds.get_mut(&man).expect("his mind").home_seen = (0, 10_000);
        morning(&mut world, &rules, &mut brains, woman);
        morning(&mut world, &rules, &mut brains, man);
        let felt = |w: &World, id| w.desire_permille(&rules, w.body(id).expect("alive"));
        assert!(felt(&world, woman) > 0 && felt(&world, man) > 0);
        // Kin marked from childhood wakes nothing, a spouse does.
        {
            let (her, him) = (world.body(woman).unwrap(), world.body(man).unwrap());
            let mind = brains.minds.get_mut(&woman).unwrap();
            assert!(super::super::desire::wakes(
                &world,
                &rules,
                (her, mind),
                him
            ));
            mind.known_kin.push((man, Kinship::Sibling));
            assert!(!super::super::desire::wakes(
                &world,
                &rules,
                (her, mind),
                him
            ));
            mind.known_kin.pop();
            mind.known_kin.push((man, Kinship::Spouse));
            assert!(super::super::desire::wakes(
                &world,
                &rules,
                (her, mind),
                him
            ));
            mind.known_kin.pop();
        }
        // Direct kin by the world's lineage wakes nothing either (the
        // written rule, provisional, [`World::direct_kin`]).
        world.set_parents(man, Some(woman), None);
        {
            let (her, him) = (world.body(woman).unwrap(), world.body(man).unwrap());
            let mind = &brains.minds[&woman];
            assert!(!super::super::desire::wakes(
                &world,
                &rules,
                (her, mind),
                him
            ));
        }
        world.set_parents(man, None, None);
        // An ask the other's weighing did not answer is seen by the asker
        // who sees it: one disappointment, and the act held no more; the
        // other not having weighed yet, nothing is seen.
        {
            use super::super::Doing;
            let day = super::super::soi::At::of(&world, &rules);
            let chance = |b: &super::super::Brains| {
                super::super::desire::chance(&rules, &b.minds[&woman], man, day)
            };
            let her = brains.minds.get_mut(&woman).unwrap();
            her.embrace.asked = Some(man);
            her.doing = Doing::Embracing(man);
            brains.embrace_asks.push((woman, man));
            brains.minds.get_mut(&man).unwrap().due = true;
            brains.see_answers(&world, &rules);
            assert_eq!(brains.minds[&woman].doing, Doing::Embracing(man));
            assert_eq!(chance(&brains), 500);
            let his = brains.minds.get_mut(&man).unwrap();
            (his.due, his.doing) = (false, Doing::Nothing);
            brains.see_answers(&world, &rules);
            assert_eq!(brains.minds[&woman].doing, Doing::Nothing);
            assert!(brains.minds[&woman].embrace.asked.is_none());
            assert!(chance(&brains) < 500, "one disappointment");
            assert_eq!(brains.embrace_asks.len(), 0);
            // Nothing of it is left for what follows.
            brains.minds.get_mut(&woman).unwrap().pages = super::super::page::Pages::default();
        }
        let (mut events, mut made, mut asked) = (Vec::new(), Vec::new(), 0);
        for _ in 0..1_200 {
            events.clear();
            world.step(&rules, &mut events);
            for (_, decision) in brains.think(&world, &rules, &events) {
                world.queue(decision.intention.clone());
            }
            for e in &events {
                match *e {
                    crate::Event::EmbraceAsked { .. } => asked += 1,
                    crate::Event::Embraced { calmed, .. } => made.push(calmed),
                    _ => {}
                }
            }
            if !made.is_empty() {
                break;
            }
        }
        assert!(asked >= 1, "one turned to the other");
        assert_eq!(made.len(), 1, "the other answered: the act");
        assert!(made[0].0 > 0 && made[0].1 > 0, "{made:?}");
        assert_eq!(felt(&world, woman), 0, "calmed");
        assert_eq!(felt(&world, man), 0, "calmed");
        // Lot 2's door wrote the good of the act, and nothing else of it.
        let worth = i64::from(rules.needs.desire.as_ref().unwrap().worth_permille);
        for (who, other, calmed) in [(woman, man, made[0]), (man, woman, made[0])] {
            let good = brains.minds[&who].pages.good_of(other, Need::Desire);
            assert!(
                good == worth * i64::from(calmed.0) || good == worth * i64::from(calmed.1),
                "{good}"
            );
            assert_eq!(brains.minds[&who].pages.first_of(Need::Desire), Some(other));
        }
    }

    /// The edge the runs cannot show cleanly (24 December 2026,
    /// [`super::super::eye::person_ahead`]): two in each other's sight,
    /// some tiles apart, each walking to the other at the same moment.
    /// Each sees the other as it walks: they meet on the way, one turns
    /// to the other there, and neither comes to where the other stood.
    /// (Before, each walked to the tile the other had left and looked at
    /// nothing on its way: they passed each other and never met.)
    #[test]
    fn two_walking_to_each_other_meet_on_the_way_and_one_asks() {
        // Two tiles apart, each a tick's walk from the other's tile (the
        // scene of the defect); and farther, an odd and an even gap.
        for gap in [2, 5, 8] {
            meet_on_the_way(gap);
        }
    }

    /// [`two_walking_to_each_other_meet_on_the_way_and_one_asks`], the
    /// two `gap` tiles apart.
    fn meet_on_the_way(gap: i32) {
        use super::super::Why;
        let (mut world, rules, mut brains, woman) = one(8);
        let from_her = world.bodies[0].pos();
        let from_him = Pos::new(from_her.x + gap, from_her.y);
        let man = world.spawn_body(from_him);
        let years = u64::from(world.calendar().days_per_age_year());
        world.set_birth(man, 30 * years, crate::content::Sex::Male);
        brains.adopt_at(&world, &rules, man, from_her);
        brains.minds.get_mut(&man).expect("his mind").home_seen = (0, 10_000);
        morning(&mut world, &rules, &mut brains, woman);
        morning(&mut world, &rules, &mut brains, man);
        let at = |w: &World, id| w.body(id).expect("alive").pos();
        let (mut events, mut walked, mut asked) = (Vec::new(), [0_u32; 2], None);
        for _ in 0..600 {
            events.clear();
            world.step(&rules, &mut events);
            for (id, decision) in brains.think(&world, &rules, &events) {
                if decision.why == Why::Desire
                    && matches!(decision.intention, crate::Intention::MoveTo { .. })
                {
                    walked[usize::from(id == man)] += 1;
                }
                world.queue(decision.intention.clone());
            }
            assert!(
                at(&world, woman) != from_him && at(&world, man) != from_her,
                "{gap} apart: one came to where the other stood, they passed each other"
            );
            if events
                .iter()
                .any(|e| matches!(e, crate::Event::EmbraceAsked { .. }))
            {
                asked = Some((at(&world, woman), at(&world, man)));
                break;
            }
        }
        assert!(
            walked[0] >= 1 && walked[1] >= 1,
            "{gap} apart, both walked: {walked:?}"
        );
        let (her, him) = asked.unwrap_or_else(|| panic!("{gap} apart: nobody turned to the other"));
        assert!(
            (her.x - him.x).abs() <= 1 && (her.y - him.y).abs() <= 1,
            "{gap} apart, within reach of each other: {her:?} {him:?}"
        );
        assert!(
            her != from_her && him != from_him,
            "{gap} apart, each had walked a part of the way: {her:?} {him:?}"
        );
    }
}
