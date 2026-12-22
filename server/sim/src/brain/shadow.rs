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
//! A sequence must beat going on by more than the doubt of the two
//! estimates (D66). The rivals come from the group's proposers by their
//! bound (what they relieve at today's level, less the straight walk's
//! energy); the best is weighed whole, the second only if its bound beats
//! what the best gained over going on (N3 § 3.7). Nothing here writes the
//! mind, the world or the memory, draws, or searches a way: the thought
//! ([`super::rank`]) enacts the winner's first step through its proposer.

use super::rank::Step;
use super::{
    Body, Content, Doing, Food, Mind, Pos, World, carried_kj, far, grove_side, kj_per_hour,
    need_kj_per_day, place_side, today_u32, worth,
};
use crate::BodyId;
use crate::content::{Exertion, Needs, SPENT_POINT, Spent, Tiredness};

/// What a piece of a sequence does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Drink at a water.
    Drink,
    /// Eat what it carries.
    EatCarried,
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
}

impl Kind {
    /// Its name in the report.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Drink => "drink",
            Kind::EatCarried => "eat_carried",
            Kind::EatHearth => "eat_hearth",
            Kind::Eat => "eat",
            Kind::Store => "store",
            Kind::Gesture => "gesture",
            Kind::Way => "way",
            Kind::Project => "project",
            Kind::Endure => "endure",
        }
    }

    /// The need it answers: thirst (0) or hunger (1).
    pub(super) fn need(self) -> Option<usize> {
        match self {
            Kind::Drink => Some(0),
            Kind::EatCarried | Kind::EatHearth | Kind::Eat => Some(1),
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
        }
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

/// Where it was in the goal it holds (lot P1; the basket of lot P2 keeps
/// several): what, its plan's step (0, `H` now; 1, `H` after `R`), the
/// net it expects of it, in thousandths of a per mille, and since when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Where {
    pub(super) key: Key,
    pub(super) step: u8,
    pub(super) expects: i64,
    pub(super) since: u64,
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

/// What the weighing chose: the counters, what to do first, the glance
/// and where it is in what it holds.
#[derive(Debug, Clone, Copy)]
pub(super) struct Weighed {
    pub(super) shade: Shade,
    pub(super) first: First,
    pub(super) glance: Glance,
    pub(super) plan: Option<Where>,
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
    /// The best gathering on offer is worth less a minute than its usual:
    /// the usual is not on offer now.
    offer_binds: bool,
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
    /// pays its share of the night in the dark); read once, when a walk
    /// first reaches past the light.
    dark: std::cell::OnceCell<(i64, i64)>,
    dark_of: &'a dyn Fn() -> (i64, i64),
    mind: &'a Mind,
    rules: &'a Content,
    /// Where tonight's plan sleeps, and its warmth there.
    night: Night,
    /// The night's cold of the season, points a day out of every warmth,
    /// and a point's relief, points a day (D66's price of the cold).
    cold_rise: i64,
    cold_relief: i64,
}

/// How a minute is spent, for its fatigue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spend {
    Walk,
    Gather,
    Hands,
    Rest,
    /// The usual life: the same whatever it chooses (D61).
    Usual,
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
    /// Thousandths of a per mille of a day of need.
    value: i64,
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
    gather_at(mind, kj_per_hour(rules, kind, gives), (at, store, want_kj)).with_room(
        crop_of(rules, kind, gives)
            .and_then(|i| rules.material(&rules.crops[i].gives)?.food)
            .map_or(u64::MAX, |f| {
                u64::from(mind.room_g) * u64::from(f.energy_kj_per_kg) / 1000
            }),
        want_kj,
        mind,
    )
}

/// A gathering at `kj` an hour at `at`, until what it wants, by the light
/// left.
pub(super) fn gather_at(mind: &Mind, kj: u64, (at, store, want_kj): (Pos, bool, u64)) -> Piece {
    let minutes = (want_kj * 60)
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
    }
}

impl Piece {
    /// Its minutes bounded by what its arms take (`room_kj`).
    fn with_room(mut self, room_kj: u64, want_kj: u64, mind: &Mind) -> Self {
        self.minutes = (want_kj.min(room_kj) * 60)
            .checked_div(self.kj)
            .unwrap_or(0)
            .min(mind.light_umin / 1_000_000);
        self.stop = self.minutes;
        self
    }
}

/// What it wants of a gathering: its hunger, or its store.
pub(super) fn want_kj(rules: &Content, body: &Body, store: bool, home_seen: (u64, u64)) -> u64 {
    if store {
        home_seen.1
    } else {
        u64::from(body.condition().hunger.points()) * u64::from(rules.needs.kj_per_hunger_point)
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
            }),
        };
    }
    let home_seen = mind.home_seen;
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
                    (here, store, want_kj(rules, body, store, home_seen)),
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
                    (aim.at.tile(), store, want_kj(rules, body, store, home_seen)),
                )
            })
            .map(|p| p.doubted(place_doubt(world, rules, mind, p.key.at))),
        Doing::ToDrink(place) => Some(Piece::at(Kind::Drink, place.stand, 0)),
        Doing::ToEat(_, at) => Some(Piece::at(Kind::Eat, at, u64::MAX)),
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
        body: &Body,
        mind: &'a Mind,
        offered_kj_per_hour: Option<u64>,
        (dark_of, night): (&'a dyn Fn() -> (i64, i64), Night),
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
            offer_binds: minute < usual,
            tired_permille_per_hour: i64::from(n.worth.tired_permille_per_hour),
            thirst_rate: mind.soi.thirst_day(world, rules) / 1_440,
            hunger: mind.soi.hunger_form(world, rules, body),
            press: mind.soi.press_form(rules, body),
            kj_per_point: i64::from(n.kj_per_hunger_point.max(1)),
            kilotile: i64::try_from(walk.kilotile).unwrap_or(i64::MAX),
            detour: i64::try_from(mind.carte.detour_permille()).unwrap_or(1000),
            m_per_hour: worth::m_per_hour(world, rules),
            light_min: mind.light_umin / 1_000_000,
            dark: std::cell::OnceCell::new(),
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
            night,
            cold_rise: i64::from(mind.soi.night_cold(rules, season)),
            cold_relief: i64::from(mind.soi.cold_relief(rules)),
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
        if at == self.night.bed {
            self.night.warmth
        } else {
            0
        }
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

    /// `m` minutes pass: each need it does not serve rises and weighs by
    /// its own curve, the two summed; an effort is paid at the fatigue it
    /// feels, and its fatigues move by its body's law.
    fn pass(&self, s: &mut State, m: u64, spend: Spend) {
        if m == 0 {
            return;
        }
        let mi = i64::try_from(m).unwrap_or(i64::MAX);
        // Its minutes of light: a minute of night is priced by the sleep
        // it brings or loses, not the day's usual (P1).
        let dm = self.day_minutes(s.min, s.min + m);
        // Its minutes of night not spent at an effort are slept, the
        // others awake; a night's minute walked is a minute's sleep lost.
        let night = (s.min + m).saturating_sub(s.min.max(self.light_min));
        let slept = if matches!(spend, Spend::Rest | Spend::Usual) {
            night
        } else {
            0
        };
        // What it burns meanwhile, by what it does, as it believes.
        let awake = self.hunger.burn(match spend {
            Spend::Walk => Some(Exertion::Walk {
                load_permille: 0,
                m_per_hour: self.m_per_hour,
            }),
            Spend::Gather => Some(Exertion::Gather),
            Spend::Hands => Some(Exertion::Hands),
            Spend::Rest => Some(Exertion::Rest {
                asleep: false,
                fed: s.fed,
            }),
            Spend::Usual => None,
        });
        let asleep = self.hunger.burn(Some(Exertion::Rest {
            asleep: true,
            fed: s.fed,
        }));
        let slept_i = i64::try_from(slept).unwrap_or(0);
        let burn = (awake * (mi - slept_i) + asleep * slept_i) / mi.max(1);
        let thirst_mid = (s.thirst + self.thirst_rate * mi / 2).min(100_000);
        // Its pressing hunger at the middle: what its liver lacks then,
        // with its gut as it goes.
        let gut_mid = self.hunger.after(&s.gut, m / 2, burn);
        let press_mid = self
            .press
            .level(self.press.after(s.liver, &s.gut, m / 2), &gut_mid);
        let felt_mid = self
            .food
            .day_felt(press_mid, self.needs.worth.thirst_felt(thirst_mid));
        let lean_mid = s.urgency + mi * 1_000_000 / 1_440 / 2;
        // Thirst: a minute of light weighs its price at its felt level
        // (lot S1, 15 December 2026; before, its felt level ×
        // need_percent).
        let thirst = i128::from(dm) * i128::from(self.thirst.per_minute(thirst_mid));
        // The pressing hunger, felt (E, 15 December 2026; lot S2, 16
        // December 2026, [`FoodLaw`]; felt hunger, 23 December 2026:
        // before, its appetite): a minute weighs its felt level ×
        // need_percent, felt from the first point (the hunger hormone rises
        // towards the meal, Cummings et al. 2001); its exhaustion, its fat spent, priced as a
        // pain of its level. Its fever's burn, felt (D68).
        let hunger = i128::from(dm)
            * i128::from(self.minute)
            * (i128::from(self.need_percent) * i128::from(felt_mid) / 10
                + i128::from(self.fever) * 1000)
            / 1_000_000
            + i128::from(dm) * i128::from(self.food.per_minute(lean_mid));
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
            let m = m - slept;
            let exertion = match spend {
                Spend::Walk => Some(Exertion::Walk {
                    load_permille: 0,
                    m_per_hour: self.m_per_hour,
                }),
                Spend::Gather => Some(Exertion::Gather),
                Spend::Hands => Some(Exertion::Hands),
                Spend::Rest => Some(Exertion::Rest {
                    asleep: false,
                    fed: s.fed,
                }),
                Spend::Usual => None,
            };
            if matches!(spend, Spend::Walk | Spend::Gather | Spend::Hands) {
                // D61: an hour of effort, tired_permille_per_hour at full
                // fatigue felt.
                s.value -= mi * self.tired_permille_per_hour * 1000 * self.felt(s) / 100 / 60;
            }
            if let Some(exertion) = exertion {
                soi.spend(self.rules, &mut s.spent, exertion, m);
            }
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
        let m = worth::walk_minutes(world, rules, body, tiles) * 1000 / u64::from(pace.max(1));
        let dark_min = (s.min + m).saturating_sub(s.min.max(self.light_min));
        if dark_min > 0 {
            let (by_walk, by_night) = *self.dark.get_or_init(self.dark_of);
            s.value -=
                by_walk * 1000 + by_night * super::weigh::dark_share(world, self.mind, dark_min);
            // Walking in the night, no fire warms it.
            s.value -= self.cold(i64::try_from(dark_min).unwrap_or(0), 0);
        }
        self.pass(s, m, Spend::Walk);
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
            Kind::EatCarried => {
                let eaten = self.eat(body, s, s.carried, chance);
                s.carried -= eaten;
            }
            Kind::EatHearth => {
                let eaten = self.eat(body, s, s.share, chance);
                s.share -= eaten;
            }
            Kind::Eat if p.kj == u64::MAX => {
                self.eat(body, s, u64::MAX, chance);
            }
            Kind::Eat => {
                let minutes = minutes.min(self.light_min.saturating_sub(s.min));
                self.pass(s, minutes, Spend::Gather);
                self.eat(body, s, p.kj * minutes / 60, chance);
            }
            Kind::Store => {
                let minutes = minutes.min(self.light_min.saturating_sub(s.min));
                self.pass(s, minutes, Spend::Gather);
                let kj = (p.kj * minutes / 60).min(s.store_left);
                s.store_left -= kj;
                let permille = i64::try_from(kj * 1_000_000 / self.need).unwrap_or(i64::MAX);
                s.value += permille * chance / 100;
            }
            Kind::Gesture => {
                let m = if part == Part::Again {
                    p.minutes + p.done
                } else {
                    minutes
                };
                self.pass(s, m, Spend::Hands);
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
                self.pass(s, minutes, Spend::Hands);
                if part != Part::ToStop || p.stop == p.minutes {
                    s.value += p.gain * chance / 100;
                }
            }
            Kind::Project | Kind::Endure => {}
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
        let left = self.light_min.saturating_sub(s.min);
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

    /// To the horizon: the rest at the price of a minute, its needs still
    /// rising; resting, its body rests meanwhile. Its usual life's minutes
    /// of light earn a gathering's minute, and cost its effort (decision
    /// lot 4: before, they earned it for nothing, and a gathering held
    /// lost to its own usual life but for the promise counted twice); its
    /// minutes of night are its sleep.
    fn tail(&self, s: &mut State, horizon: u64, spend: Spend) {
        let from = s.min;
        s.value -= self.cold(self.night_minutes(from, horizon), self.warmth_at(s.pos));
        let day = self.day_minutes(from, horizon);
        if matches!(spend, Spend::Usual) {
            let light = u64::try_from(day).unwrap_or(0);
            self.pass(s, light, Spend::Gather);
            self.pass(s, horizon.saturating_sub(from + light), spend);
        } else {
            self.pass(s, horizon.saturating_sub(from), spend);
        }
        s.value += day * self.minute;
    }

    /// It rests where it stands until `until` (lot 3.0): its needs rise,
    /// its body rests, its minutes of night are slept at the warmth it
    /// believes there; nothing earned.
    fn rest_to(&self, s: &mut State, until: u64) {
        if until <= s.min {
            return;
        }
        s.value -= self.cold(self.night_minutes(s.min, until), self.warmth_at(s.pos));
        self.pass(s, until - s.min, Spend::Rest);
    }

    /// The minutes from `from` to `to` that its light still holds: a
    /// minute of night brings its sleep, not the day's usual (P1).
    fn day_minutes(&self, from: u64, to: u64) -> i64 {
        i64::try_from(
            to.min(self.light_min)
                .saturating_sub(from.min(self.light_min)),
        )
        .unwrap_or(0)
    }

    /// Past the horizon: what it still lacks is answered from where its
    /// usual life goes on, when it goes on (in the night, at dawn), by
    /// what answers it there now (`answers`, from its own map and beliefs,
    /// in the proposers' order), each at its own cost: its walk there and
    /// back, as every sequence's, its energy, its minutes at the price of
    /// a minute, the dark past the light, and the need felt each minute
    /// till it is answered (E, 15 December 2026, the leftover at the
    /// horizon paid till its next answer: at hand, cheap; far, dear).
    /// With no answer it knows, or one that costs more than leaving it,
    /// the need costs its closed form ([`Laws::leftover`]). Before, a
    /// drink was worth its closed form wherever its water was, and a
    /// meal its kilojoules as days of need: hunger at its camp's hearth
    /// outweighed a thirst (P1, 14 December 2026: what a sequence leaves
    /// lacking is never free).
    fn after(&self, ctx: (&World, &Content, &Body), s: &mut State, answers: &[Piece]) {
        for p in answers {
            let owed = match p.key.kind {
                Kind::Drink => s.thirst_owed > 0,
                Kind::EatCarried | Kind::EatHearth | Kind::Eat => s.hunger_owed > 0,
                _ => false,
            };
            if !owed {
                continue;
            }
            let mut t = *s;
            t.value = 0;
            // In the night, its usual life is its sleep: it answers at
            // dawn, its need rising meanwhile.
            if t.min >= self.light_min {
                let dawn = self.light_min + 1_440 - self.day_light.min(1_440);
                let night = dawn.saturating_sub(t.min);
                self.pass(&mut t, night, Spend::Usual);
            }
            self.piece(ctx, &mut t, p, Part::Whole);
            // And back where its usual life goes on, as every sequence.
            self.walk(ctx.0, ctx.1, ctx.2, &mut t, s.pos);
            // Its answer costs the need felt each minute till it is
            // answered, the walk and the minutes; left unanswered, the need
            // costs its closed form (lot S2: no danger apart, its road's
            // death in its minutes, as thirst's).
            let value = t.value - self.day_minutes(s.min, t.min) * self.minute;
            let left = self.leftover(s, p.key.kind);
            if value + left > 0 {
                s.value += value;
                // Its thirst as that answer leaves it, as its owed (21
                // December 2026: before, the thirst it stood with at the
                // horizon stayed and kept masking its hunger's closed form,
                // [`FoodLaw::day_felt`]; a body thirsty by water it saw,
                // with no answer to its hunger, priced the drink later
                // cheaper than the drink now, and stood dying of thirst).
                s.thirst = t.thirst;
                s.thirst_owed = t.thirst_owed;
                s.hunger_owed = t.hunger_owed;
                s.press_owed = t.press_owed;
                s.liver = t.liver;
                s.hunger = t.hunger;
                s.ate_kj = t.ate_kj;
                s.urgency = t.urgency;
                s.fat_owed = t.fat_owed;
                s.carried = t.carried;
                s.share = t.share;
            }
        }
        // What no answer it knows stills: felt till its danger, in closed
        // form.
        s.value -= self.leftover(s, Kind::Drink) + self.leftover(s, Kind::Eat);
    }

    /// What a need left at the horizon costs with no answer to it, in
    /// closed form (E, 15 December 2026: the fallback of the leftover
    /// felt till its next answer, [`Laws::after`]): its felt level over
    /// its rise a day, the time its relief takes (D61), of what it lacks at
    /// the thought (what its needs rise meanwhile is the price of time).
    fn leftover(&self, s: &State, kind: Kind) -> i64 {
        match kind {
            Kind::Drink => self.thirst.relief(s.thirst_owed),
            // Lot S2: the pressing hunger it feels at the thought, over
            // its rise a day (felt hunger, 23 December 2026: before, its
            // appetite); and the share of its road's death the fat it
            // lacks at the thought would walk back (as thirst's, its road
            // to that level).
            Kind::EatCarried | Kind::EatHearth | Kind::Eat => {
                if s.hunger_owed == 0 {
                    return 0;
                }
                let thirst = self.needs.worth.thirst_felt(s.thirst);
                self.food.day_left(self.food.day_felt(s.press_owed, thirst))
                    + self.food.relief(s.fat_owed, s.fat_owed)
            }
            _ => 0,
        }
    }

    /// At the horizon: the fatigue it ends with, paid over the light its
    /// day still holds (D61's weights).
    fn end(&self, s: &mut State, horizon: u64) {
        // The night after the horizon, till dawn: where it stands if the
        // night has fallen, else in its bed, where every sequence ends it.
        let dawn = self.light_min + 1_440 - self.day_light.min(1_440);
        let at = if horizon >= self.light_min {
            s.pos
        } else {
            self.night.bed
        };
        s.value -= self.cold(self.night_minutes(horizon, dawn), self.warmth_at(at));
        if self.tiredness.is_none() {
            return;
        }
        // In the night, the fatigue it lies down with is lived through
        // tomorrow's light (P1: before, nothing).
        let left = if horizon < self.light_min {
            self.light_min - horizon
        } else {
            self.day_light
        };
        let left = i64::try_from(left).unwrap_or(0);
        s.value -= left * self.tired_permille_per_hour * 1000 * self.felt(s) / 100 / 60;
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
    carried: u64,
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
        Kind::EatCarried => food(carried),
        Kind::EatHearth => food(piece.kj),
        Kind::Eat => food(u64::MAX),
        Kind::Store => i64::try_from(mind.home_seen.1 * 1_000_000 / need).unwrap_or(0),
        Kind::Way | Kind::Project => piece.gain,
        Kind::Gesture | Kind::Endure => 0,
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
    day_points: i64,
    /// The pain's exponent, in hundredths (0 without it); its own death;
    /// its fat reserve and its starving span, in thousandths of a per mille
    /// of a day of need; the area of its road; its fat's fall a minute of
    /// light, in the same unit.
    power: u32,
    death: i64,
    reserve: i64,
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
            day_points: i64::from(n.hunger_per_day.max(1)) * 1000,
            power,
            death: super::fears::death_permille(world, rules, loss).saturating_mul(1000),
            reserve: reserve.max(1),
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

    /// Its day's hunger felt at `felt` left at the horizon: the journées
    /// of its need it lacks (D61's time its relief takes; lot 2 follow-up:
    /// in its body's terms, never its gauge's learnt rise), in thousandths
    /// of a per mille of a day of need.
    fn day_left(&self, felt: i64) -> i64 {
        felt.max(0) * 1_000_000 / self.day_points.max(1)
    }

    /// Its exhaustion's share at `lean` (its fat lacking), in millionths:
    /// a pain of that level's.
    fn share(&self, lean: i64) -> i64 {
        let felt =
            u64::try_from(lean.clamp(0, self.reserve) * 1_000_000 / self.reserve).unwrap_or(0);
        i64::try_from(super::fears::power_millionths(felt, self.power)).unwrap_or(0)
    }

    /// What a minute of light at `lean` costs, in thousandths of a per
    /// mille of a day of need.
    pub(super) fn per_minute(&self, lean: i64) -> i64 {
        self.per_minute_at(self.share(lean))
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
struct Sequence {
    moment: Moment,
    steps: [(Option<Piece>, Part); 3],
    lets_h_go: bool,
    rival: Option<usize>,
}

/// The sequences of `hold` with `rival` (the rival's index `r`).
fn sequences_with(hold: Option<Piece>, (r, rival): (usize, Piece), here: Pos) -> Vec<Sequence> {
    let seq = |moment, steps, lets_h_go| Sequence {
        moment,
        steps,
        lets_h_go,
        rival: Some(r),
    };
    let none = (None, Part::Whole);
    let Some(hold) = hold else {
        return vec![seq(
            Moment::Take,
            [(Some(rival), Part::Whole), none, none],
            false,
        )];
    };
    let mut seqs = vec![seq(
        Moment::Continue,
        [(Some(hold), Part::Whole), (Some(rival), Part::Whole), none],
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
        [(Some(rival), Part::Whole), (Some(hold), back), none],
        false,
    ));
    seqs.push(seq(
        Moment::Replace,
        [(Some(rival), Part::Whole), none, none],
        true,
    ));
    seqs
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
    (hold, rivals): (Option<Piece>, &[(i64, Rival)]),
    (life, answers, dark_of, night): (Pos, &[Piece], &dyn Fn() -> (i64, i64), Night),
) -> Option<Weighed> {
    if hold.is_none() && rivals.is_empty() {
        return None;
    }
    let paths = mind.carte.cost.paths.get();
    let here = body.pos();
    let rivals: Vec<(i64, Rival)> = rivals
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
    let laws = Laws::of(world, rules, body, mind, offered, (dark_of, night));
    let c = body.condition();
    let gut = mind.soi.gut_felt(rules, body);
    let press = mind.soi.press_form(rules, body);
    let start = State {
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
        thirst_owed: i64::from(c.thirst.points()) * 1000,
        hunger_owed: u64::from(c.hunger.points()) * u64::from(rules.needs.kj_per_hunger_point),
        liver: press.lack(c.liver_signal_ppm(&rules.needs), &gut),
        press_owed: press.level(press.lack(c.liver_signal_ppm(&rules.needs), &gut), &gut),
        spent: c.felt_spent(&rules.needs),
        sleep: c.fatigue.points(),
        fed: rules.needs.fed(c.gut_j),
        ate_kj: 0,
        value: 0,
    };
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
    // Nothing held, and the best gathering on offer worth less than its
    // usual: its usual life now is that gathering, a rival here; no other
    // is on offer to endure for (the price of a minute, above).
    let mut seqs = Vec::with_capacity(12);
    if hold.is_some() || !laws.offer_binds {
        seqs.push(base);
    }
    let ctx = (world, rules, body);
    let project = |seqs: &[Sequence]| -> Vec<State> {
        let mut ends: Vec<State> = seqs
            .iter()
            .map(|q| {
                let mut s = start;
                for (p, part) in q.steps {
                    if let Some(p) = p {
                        laws.piece(ctx, &mut s, &p, part);
                    }
                }
                // Back where its usual life goes on (a simplification,
                // named: where it stands, H's place, or home when it walks
                // home by its choice; the truer law values the tail from
                // where the last step leaves it).
                laws.walk(world, rules, body, &mut s, life);
                // Where tonight's plan sleeps, every sequence ends: the
                // night falling before it would be there, it walks there
                // (lot P3: before, the night's place was the rank's alone,
                // weighed after).
                let bed = laws.night.bed;
                let to_bed = worth::walk_minutes(world, rules, body, laws.tiles(s.pos, bed));
                if s.pos != bed && s.min + to_bed >= laws.light_min {
                    laws.walk(world, rules, body, &mut s, bed);
                }
                s
            })
            .collect();
        // A minute at least: the weighing counts in minutes, and what it
        // leaves for after is answered no sooner than the next.
        let horizon = ends.iter().map(|s| s.min).max().unwrap_or(0).max(1);
        for (q, s) in seqs.iter().zip(&mut ends) {
            let resting = hold.is_none() && q.rival.is_none();
            laws.tail(s, horizon, if resting { Spend::Rest } else { Spend::Usual });
            laws.end(s, horizon);
            laws.after(ctx, s, answers);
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
    let values = |ends: &[State]| -> Vec<i64> { ends.iter().map(|s| s.value).collect() };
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
        seqs.extend(sequences_with(hold, (i, rival.piece), here));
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
    let q = &seqs[win];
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
        Kind::Eat | Kind::EatCarried | Kind::EatHearth => {
            c.felt_hunger(&rules.needs).felt() && !c.full(&rules.needs)
        }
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
    let now = world.tick().0;
    let plan = match (first, hold) {
        (First::Held, Some(h)) => Some(Where {
            key: h.key,
            step: 0,
            expects: held_net,
            since: now,
        }),
        (First::Rival(_), Some(h)) if !q.lets_h_go => Some(Where {
            key: h.key,
            step: 1,
            expects: held_net,
            since: now,
        }),
        (First::Rival(_), _) => first_piece.map(|p| Where {
            key: p.key,
            step: 0,
            expects: with[win],
            since: now,
        }),
        _ => None,
    };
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
        plan,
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
            Kind::EatCarried | Kind::EatHearth | Kind::Eat => Act::Eat,
            Kind::Store => Act::Store,
            Kind::Gesture | Kind::Way => Act::Hands,
            Kind::Project => Act::Other,
            Kind::Endure => Act::Stay,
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
    (answers, dark_of, night): (&[Piece], &dyn Fn() -> (i64, i64), Night),
) -> Open {
    let here = body.pos();
    // The options: what it holds, every rival offered, its home (walked to
    // now, its own heaps eaten there as it remembers them when hungry),
    // and staying here.
    let mut options: Vec<(Act, [Option<Piece>; 2], u8)> = Vec::with_capacity(rivals.len() + 3);
    if let Some(h) = hold {
        options.push((Act::of(h.key.kind), [Some(h), None], h.doubt));
    }
    for (_, r) in rivals {
        if hold.is_some_and(|h| h.key == r.piece.key) {
            continue;
        }
        options.push((
            Act::of(r.piece.key.kind),
            [Some(r.piece), None],
            r.piece.doubt,
        ));
    }
    let c = body.condition();
    let hungry = c.felt_hunger(&rules.needs).felt() && !c.full(&rules.needs);
    if let Some(home) = home {
        let meal = (hungry && mind.home_seen.0 > 0)
            .then(|| Piece::at(Kind::EatHearth, home, mind.home_seen.0));
        options.push((Act::Home, [Some(Piece::at(Kind::Endure, home, 0)), meal], 0));
    }
    options.push((Act::Stay, [None, None], 0));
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
    let gut = mind.soi.gut_felt(rules, body);
    let press = mind.soi.press_form(rules, body);
    let start = State {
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
        thirst_owed: i64::from(c.thirst.points()) * 1000,
        hunger_owed: u64::from(c.hunger.points()) * u64::from(rules.needs.kj_per_hunger_point),
        liver: press.lack(c.liver_signal_ppm(&rules.needs), &gut),
        press_owed: press.level(press.lack(c.liver_signal_ppm(&rules.needs), &gut), &gut),
        spent: c.felt_spent(&rules.needs),
        sleep: c.fatigue.points(),
        fed: rules.needs.fed(c.gut_j),
        ate_kj: 0,
        value: 0,
    };
    let ctx = (world, rules, body);
    let bed = laws.night.bed;
    // Each option's act, then each departure for its bed.
    let mut courses: Vec<(usize, State)> = Vec::with_capacity(options.len() * 3);
    for (i, (_, pieces, _)) in options.iter().enumerate() {
        let mut s = start;
        for p in pieces.iter().flatten() {
            laws.piece(ctx, &mut s, p, Part::Whole);
        }
        if s.pos == bed {
            courses.push((i, s));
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
            courses.push((i, t));
        }
    }
    // One horizon: tonight's bed, the night falling.
    let horizon = courses
        .iter()
        .map(|(_, s)| s.min)
        .max()
        .unwrap_or(0)
        .max(laws.light_min)
        .max(1);
    let mut best: Vec<Option<i64>> = vec![None; options.len()];
    for (i, s) in &mut courses {
        laws.rest_to(s, horizon);
        laws.end(s, horizon);
        laws.after(ctx, s, answers);
        best[*i] = Some(best[*i].map_or(s.value, |b| b.max(s.value)));
    }
    let value = |i: usize| best[i].unwrap_or(i64::MIN);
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
    for (i, (act, _, _)) in options.iter().enumerate() {
        let k = Act::ALL.iter().position(|a| a == act).unwrap_or(6);
        values[k] = Some(values[k].map_or(value(i), |v: i64| v.max(value(i))));
    }
    Open {
        chose: options[win].0,
        values,
        courses: u8::try_from(courses.len()).unwrap_or(u8::MAX),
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

    fn water_at(at: Pos) -> (i64, Rival) {
        (
            1,
            Rival {
                step: Step::Thirst,
                piece: Piece::at(Kind::Drink, at, 0),
            },
        )
    }

    fn weighed(
        world: &World,
        rules: &Content,
        brains: &super::super::Brains,
        id: BodyId,
        (hold, rivals, after): (Option<Piece>, &[(i64, Rival)], &[Piece]),
    ) -> Weighed {
        let mind = brains.minds.get(&id).expect("its mind");
        let body = world.body(id).expect("its body");
        let life = hold.map_or(body.pos(), |h| h.key.at);
        weigh(
            world,
            rules,
            (id, body),
            mind,
            (hold, rivals),
            (
                life,
                after,
                &|| (0, 0),
                Night {
                    bed: mind.ways.home,
                    warmth: 0,
                },
            ),
        )
        .expect("weighed")
    }

    /// The lot's laws in one small world (P1, 14 December 2026): at its
    /// camp in the night, a water ten minutes off; thirsty, it stays lying
    /// and drinks at dawn; far gone in thirst, it goes now.
    #[test]
    fn at_night_by_its_camp_a_thirst_waits_for_dawn_and_a_thirst_far_gone_goes() {
        let water = |world: &World| {
            let here = world.bodies[0].pos();
            Pos::new(here.x + 240, here.y)
        };
        let night = |thirst: u32, vitality: u32| {
            let (mut world, rules, mut brains, id) = one(thirst);
            // Deep in the night: a tenth of the journée past its fall.
            world.tick.0 = world.calendar().ticks_per_day() * 85 / 100;
            // The day awake behind it: drowsy, as at any nightfall.
            world.bodies[0].condition.fatigue = Gauge::at(90);
            world.bodies[0].condition.vitality = Gauge::at(vitality);
            brains.minds.get_mut(&id).expect("its mind").light_umin = 0;
            let at = water(&world);
            let w = weighed(
                &world,
                &rules,
                &brains,
                id,
                (None, &[water_at(at)], &[Piece::at(Kind::Drink, at, 0)]),
            );
            (w.first, w.shade)
        };
        let (first, shade) = night(100, 90);
        assert_eq!(first, First::Rival(Step::Thirst), "{shade:?}");
        let (first, shade) = night(30, 100);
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
            (
                Some(gathering(here)),
                &[water_at(at)],
                &[Piece::at(Kind::Drink, at, 0)],
            ),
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

    #[test]
    fn a_gatherer_not_yet_thirsty_goes_on_and_keeps_the_water_for_after() {
        // Thirst at 7, under the line it is felt from
        // (`worth.thirst_felt_from`, 10): nothing felt meanwhile, the walk
        // not worth it now.
        assert_eq!(gatherer(7, 60), First::Held);
    }

    #[test]
    fn a_thirst_left_at_the_horizon_costs_till_its_next_answer_cheap_at_hand_dear_with_none() {
        // E (15 December 2026, the leftover paid till its next answer):
        // thirsty at 15 by its camp, nothing held, a water 100 tiles off
        // its rival. With a water two tiles from its usual life, its thirst
        // is answered there at the cost of that walk: the far one is not
        // worth it. With no water it knows there, its thirst left costs
        // what its road to death prices it (lot S1): it goes.
        let first = |after: &[Piece]| {
            let (mut world, rules, mut brains, id) = one(15);
            morning(&mut world, &rules, &mut brains, id);
            let here = world.bodies[0].pos();
            let far = Pos::new(here.x + 100, here.y);
            weighed(&world, &rules, &brains, id, (None, &[water_at(far)], after)).first
        };
        // Lot S1: at 20 and over, the water of its usual life, answered
        // only past the horizon (P1's frame), loses to any water ahead.
        let (world, ..) = one(15);
        let here = world.bodies[0].pos();
        let at_hand = Piece::at(Kind::Drink, Pos::new(here.x + 2, here.y), 0);
        assert_eq!(
            first(&[at_hand]),
            First::Nothing,
            "at hand: it drinks there in its usual life"
        );
        assert_eq!(
            first(&[]),
            First::Rival(Step::Thirst),
            "none known: it goes"
        );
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
            sum += law.per_minute(lean + law.rise / 2);
            lean += law.rise;
        }
        assert!(
            (sum - law.death).abs() * 100 < law.death,
            "{sum} against {}",
            law.death
        );
        assert!(
            law.per_minute(law.reserve / 2) * 2 < law.per_minute(law.reserve),
            "convex"
        );
        assert_eq!(law.per_minute(0), 0, "a full reserve costs nothing");
        // A day of food at half its reserve walks back more than at a
        // tenth, and the whole road's food its death.
        let day = 1_000_000;
        assert!(law.relief(law.reserve / 2, day) > law.relief(law.reserve / 10, day));
        let whole = law.relief(end, end);
        assert!((whole - law.death).abs() * 100 < law.death, "{whole}");
    }
}
