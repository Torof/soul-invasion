//! The one weighing (lot 3.0 built it in shadow, lot 3a lets it decide,
//! 22 December 2026; the plan's piece 4, « imaginer et peser »). Before
//! it, the weighing by sequences (lots P0 to P2 of the thought, 14
//! December 2026) weighed short orderings of what the body held and a
//! rival, walked each back to where the body stood, and credited
//! « nothing » with its usual life; both are gone with it.
//!
//! The proposers bring options from what the head perceives and
//! remembers: what it holds, each answer the needs propose (the group's
//! rivals), its home, and staying where it stands. Each option's course is
//! imagined up to tonight's bed ([`open`]), and is worth, in per mille of
//! a day of need (D61):
//!
//! - **what it relieves**: a need answered is worth the discomfort it
//!   spares, felt each minute after it within the horizon (below, the
//!   price of time), and the danger it takes away; what a need still lacks
//!   at the horizon is answered from the bed at dawn, or priced in closed
//!   form ([`Laws::after`]); food laid by for the store, its kilojoules
//!   over the day's need;
//! - **less the walk**, the straight line times its learnt detour
//!   ([`super::carte::Carte::detour_permille`]: never a search of a way),
//!   at its pace and its walk's energy as it felt it;
//! - **less the effort at the fatigue it feels** (D61's weights: each hour
//!   walked or gathered `worth.tired_permille_per_hour` at full fatigue
//!   felt, in proportion below), its fatigue carried through each piece by
//!   its body's law as it believes it; at the horizon, the fatigue it ends
//!   with is paid over the light its day still holds;
//! - **less the price of time**: each minute, each need it does not serve
//!   weighs by its own curve, summed: hunger by [`FoodLaw`], thirst by
//!   [`ThirstLaw`] (the minutes of its whole road summing to its own
//!   death), its fever's burn;
//! - **the price of a minute** is what a minute brings now: the lesser of
//!   its day's worth over the day's light and the best rate of gathering
//!   its head offers now (Charnov 1976; Niv et al. 2007: opportunity cost
//!   is the best alternative actually on offer).
//!
//! Every course ends at one horizon, so a minute earns nothing by itself.
//! A course must beat what it holds by more than the doubt of the two
//! estimates (D66). Nothing here writes the mind, the world or the memory,
//! draws, or searches a way: the thought ([`super::rank`]) enacts the
//! winner's first step through its proposer.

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
    /// Take wood for its fire, worth its nights of fire laid at its camp
    /// bed tonight (lot 3b: before, a passenger of the walk home).
    Wood,
    /// The gesture its hands are at.
    Gesture,
    /// The next act of a way of doing it keeps (lot 1 of « apprendre »).
    Way,
    /// Its project: the walk toward the home it chose (decision lot 4).
    Project,
    /// The walk to where it believes one it weighs is (lot 4a, L3): its
    /// lack of it ended there, priced along the course by where it stands
    /// ([`super::others::Others::felt`]).
    Join,
    /// The walk to one it weighs and its gift there (lot 4b): food it
    /// carries handed, worth what it fills of its felt lack of the other's
    /// hunger through the tie; or the infant it carries handed to a woman
    /// who nurses, worth the infant's hunger her milk stills.
    Give,
    /// Food it saw another lay, eaten where it lies (lot 4b): its relief,
    /// less what it believes the layer loses felt through the tie, at the
    /// chance it believes the layer lets it.
    Take,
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
            Kind::Wood => "wood",
            Kind::Gesture => "gesture",
            Kind::Way => "way",
            Kind::Project => "project",
            Kind::Join => "join",
            Kind::Give => "give",
            Kind::Take => "take",
            Kind::Endure => "endure",
        }
    }

    /// The need it answers: thirst (0) or hunger (1).
    pub(super) fn need(self) -> Option<usize> {
        match self {
            Kind::Drink => Some(0),
            Kind::EatCarried | Kind::EatHearth | Kind::Eat | Kind::Take => Some(1),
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
    pub sequences: u32,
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
    /// A gathering: the most minutes it can go on, by what its arms take
    /// and the light left (lot 3b: weighed at its lengths); else
    /// `minutes`.
    most: u64,
    /// A gathering: the kilojoules its arms take beyond what they hold
    /// (lot 4a: what it gathers past what it eats is carried only so far;
    /// before, the weighing carried all it gathered, its arms unbounded).
    room: u64,
    /// A gift: to whom (lot 4b).
    who: BodyId,
    /// A search for food: the way its legs go ([`Way`]); `None` for every
    /// other piece.
    way: Option<Way>,
}

/// The way a search for food goes, imagined leg after leg (the search's
/// loop, 22 December 2026): from where it stands, `cross` tiles over the
/// land it knows to its first leg's end in land unseen, then a leg of
/// `sight` tiles each further hour, the way `dir` ([`super::DIRECTIONS`]).
/// Each leg in land unseen is hoped to give an hour of the land it
/// believes (the land unseen believed as the land known,
/// [`super::search_hope`]). Two simplifications, named: past its first
/// leg in land unseen, the land is imagined unseen; the legs imagined do
/// not read water or rock, only the map's edge and an edge of the land it
/// saw stop them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Way {
    pub(super) dir: u8,
    pub(super) sight: u32,
    pub(super) cross: u32,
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
            most: 0,
            room: u64::MAX,
            who: BodyId(0),
            way: None,
        }
    }

    /// A gift to `who` at `at` (lot 4b): `kj` of the food it carries, or
    /// none for the infant it carries, worth `gain` in thousandths of a
    /// per mille of a day of need.
    pub(super) fn give(at: Pos, who: BodyId, kj: u64, gain: i64) -> Self {
        Piece {
            gain,
            who,
            ..Piece::at(Kind::Give, at, kj)
        }
    }

    /// Food another laid, `kj` at `at`, taken (lot 4b): the layer's loss
    /// felt through the tie, `loss`, in thousandths of a per mille of a
    /// day of need; its doubt the chance it believes the layer refuses
    /// (D66: a doubt of 200 is no chance).
    pub(super) fn take(at: Pos, kj: u64, loss: i64, refused_permille: i64) -> Self {
        Piece {
            gain: -loss,
            doubt: u8::try_from((refused_permille * 2 / 10).clamp(0, 200)).unwrap_or(200),
            ..Piece::at(Kind::Take, at, kj)
        }
    }

    /// A piece looked for: where it lies is not known; the walk counted is
    /// the least it can be (out of its sight, `at`), and its chance a
    /// half, as a memory fully doubted (D66: as likely as not).
    pub(super) fn looked(kind: Kind, at: Pos, kj: u64) -> Self {
        Piece::at(kind, at, kj).looked_for()
    }

    /// The same piece, looked for: its chance a half, as a memory fully
    /// doubted (D66; a search for food in land unseen, the search's loop,
    /// 22 December 2026: before, weighed sure while a place seen was
    /// doubted).
    pub(super) fn looked_for(self) -> Self {
        Piece { doubt: 100, ..self }
    }

    /// The next act of a way of doing at `at`, of `minutes`, worth
    /// `gain` per mille of a day of need by its count (lot 1 of
    /// « apprendre », 16 December 2026).
    pub(super) fn way(at: Pos, minutes: u64, gain: i64) -> Self {
        Piece {
            minutes,
            stop: minutes,
            most: minutes,
            gain: gain.saturating_mul(1000),
            ..Piece::at(Kind::Way, at, 0)
        }
    }

    /// Wood for its fire at `at`, worth `gain` per mille of a day of need
    /// laid at its camp bed tonight ([`super::fire::wood_target`], lot 3b).
    pub(super) fn wood(at: Pos, gain: i64) -> Self {
        Piece {
            gain: gain.saturating_mul(1000),
            ..Piece::at(Kind::Wood, at, 0)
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

    /// The same gathering, walked leg after leg the way `way` (a search
    /// for food, the search's loop, 22 December 2026).
    pub(super) fn along(self, way: Way) -> Self {
        Piece {
            way: Some(way),
            ..self
        }
    }
}

/// A rival: the proposer that answers it, and its piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rival {
    pub(super) step: Step,
    pub(super) piece: Piece,
}

/// The glance between thoughts: the wake law (lot 3b; the plan's « un but
/// porte ce qu'il attend ; une surprise le réveille »). The course it
/// chose expects its thirst, its hunger and the fatigue it feels to move
/// by its body as it believes it ([`super::soi`]) along its first act, and
/// the dark to fall where its course puts it when its light ends. A
/// thought comes when what it perceives departs from that: a need or its
/// fatigue past what the course foresaw, by what that departure is worth
/// against the course's lead over the best course that answers it (what
/// that answer lacked to win); the dark seen before the course expected
/// it ([`Glance::dark_early`]). A need rising as foreseen wakes nothing:
/// the course priced it. The need its course's head answers is watched
/// as any, against what would change its choice, its lead (lot « rempli »,
/// 22 December 2026: a meal ended early, its hunger rising again, departs;
/// a gauge at its top its course expected to fall departs; before, that
/// need was silenced for the whole course). Before, a need woke the mind when it rose since
/// the thought by what its answer lacked, foreseen or not, fatigue was not
/// glanced at, and the hour a body set itself for its outing rang
/// (`returns::ring`).
///
/// With them, the bound its best answer to each need had then ([`bound`]),
/// for the eye on its walk (the attention lot, 17 December 2026,
/// [`super::eye`]): an answer it sees on its way wakes it when its bound
/// now beats that one's by what it lacked: a thing seen the course did not
/// count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Glance {
    /// Its thirst, hunger and fatigue felt at its thought, in thousandths
    /// of a point, and the tick of the thought.
    at: [i64; 3],
    tick: u64,
    /// What its course expected each to be where its first act begins
    /// (its walk there done), in thousandths of a point, that many game
    /// minutes from its thought; then what it expected each to move by a
    /// game minute along its act, in thousandths of a point (lot
    /// « rempli », 22 December 2026: a need watched against its course's
    /// own line, which rises on the walk and falls only at the act; before,
    /// one straight line from the thought to the act's end).
    begins: ([i64; 3], i64),
    rate: [i64; 3],
    lack: [i64; 3],
    hunger_per_point: i64,
    /// What a point of fatigue felt costs its course, in thousandths of a
    /// per mille of a day of need: paid over the light left (D61).
    tired_per_point: i64,
    answer: [Option<i64>; 2],
    /// The tick its course expected the dark from, where it stands.
    dark_from: Option<u64>,
    /// What its course led the best other by (lot 4a, L4): one it weighs
    /// departing from where its course expected it wakes it when the lack
    /// that adds over its course's next stretch passes it.
    pub(super) others_lead: i64,
    /// A minute of its lack of the others, felt as hunger is, at its
    /// price ([`Laws::pass_hour`]'s): per thousandth of a point felt, in
    /// millionths of a thousandth of a per mille of a day of need.
    pub(super) apart_price: i64,
}

impl Default for Glance {
    fn default() -> Self {
        Glance {
            at: [0; 3],
            tick: 0,
            begins: ([0; 3], 0),
            rate: [0; 3],
            lack: [i64::MAX; 3],
            hunger_per_point: 0,
            tired_per_point: 0,
            answer: [None; 2],
            dark_from: None,
            others_lead: i64::MAX,
            apart_price: 0,
        }
    }
}

impl Glance {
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

    /// Its course kept at a weighing (law 3 of the model « tenir les
    /// objectifs »: a fact seen is a fact): each need's rise a minute as it
    /// lived it since `before` was set, where it rose faster than its
    /// weighing imagined, stands for its line, from what it feels now
    /// (`now`, thousandths of a point, at `tick`). Before, each weighing
    /// drew its line again by its head's rate, the same excess woke it at
    /// once, and with its lead nought it weighed again.
    #[must_use]
    pub(super) fn lived(
        mut self,
        before: &Glance,
        (now, tick, per_minute): ([i64; 3], u64, u64),
    ) -> Self {
        let ticks = tick.saturating_sub(before.tick);
        if before.tick == 0 || ticks == 0 {
            return self;
        }
        let ticks = i64::try_from(ticks).unwrap_or(i64::MAX);
        let per_minute = i64::try_from(per_minute).unwrap_or(1);
        for (i, &now) in now.iter().enumerate() {
            let lived = (now - before.at[i]) * per_minute / ticks;
            if lived > self.rate[i] {
                self.rate[i] = lived;
                self.begins.0[i] = self.begins.0[i].max(now + lived * self.begins.1);
            }
        }
        self
    }

    /// Whether the dark it sees now at `tick` came before its course
    /// expected it: the light lower than expected. With no course, any dark
    /// falling is news.
    pub(super) fn dark_early(&self, tick: u64) -> bool {
        self.dark_from.is_none_or(|from| tick < from)
    }

    /// Whether what it feels now (thirst, hunger, fatigue felt, in points)
    /// at `tick`, a game minute being `per_minute` ticks, departs from what
    /// its course expected by what the course's lead over its answer was,
    /// a drink at a thirst of `p` points relieving `thirst_relief(p)`.
    pub(super) fn wakes(
        &self,
        (now, tick, per_minute): ([i64; 3], u64, u64),
        thirst_relief: impl Fn(i64) -> i64,
    ) -> bool {
        // Its minutes since, to the tick (in thousandths): a line drawn by
        // the whole minute stood still a minute while its gauge rose each
        // tick, and that rise, seen to the thousandth, departed from it.
        let elapsed = i64::try_from(tick.saturating_sub(self.tick) * 1000 / per_minute.max(1))
            .unwrap_or(i64::MAX);
        (0..3).any(|i| {
            if self.lack[i] == i64::MAX {
                return false;
            }
            let (begin, walk) = (self.begins.0[i], self.begins.1 * 1000);
            let expected = if elapsed < walk {
                let at = self.at[i];
                at + (begin - at) * elapsed / walk
            } else {
                begin + self.rate[i] * (elapsed - walk) / 1000
            }
            .max(0);
            let past = now[i] - expected;
            if past <= 0 {
                return false;
            }
            let worth = match i {
                0 => thirst_relief(now[0]) - thirst_relief(expected),
                1 => past * self.hunger_per_point / 1000,
                _ => past * self.tired_per_point / 1000,
            };
            worth > 0 && worth >= self.lack[i]
        })
    }
}

/// What a drink at a thirst of `milli` thousandths of a point relieves now to one whose fear of
/// losing is `loss` (the glance's law, [`ThirstLaw::relief`]).
pub(super) fn thirst_relief(
    world: &World,
    rules: &Content,
    (soi, milli): (&super::soi::Soi, i64),
    loss: i64,
) -> i64 {
    ThirstLaw::of(world, rules, (Some(soi), 0), loss).relief(milli)
}

/// Tonight's beds (lot 3b, the bed in the weighing): its camp bed, when
/// it knows a way there ([`super::bed::tonight`]), and the night it
/// believes a bed at any point brings ([`Night::at`]). Each course ends at
/// one of them: its camp bed, or where its act leaves it.
#[derive(Clone, Copy)]
pub(super) struct Night<'a> {
    pub(super) bed: Option<Pos>,
    /// The night a bed at a point brings, as its head believes it: the
    /// warmth it believes there, in thousandths of the night's cold
    /// spared, and what the night there costs beside the cold, its company
    /// and its own apart and the fears that accuse a night lying there,
    /// in thousandths of a per mille of its day of need.
    pub(super) at: &'a dyn Fn(Pos) -> (u32, i64),
    /// The others it weighs (lot 4a, [`super::others`]): their lack apart
    /// priced each minute and each night, their hunger filled by the food
    /// it carries to their bed.
    pub(super) others: &'a super::others::Others,
}

/// What it believes of the journées ahead, for the food it carries to its
/// bed (lot 3b, [`Laws::carried_worth`]): what the places it knows bearing
/// now give an hour, with the journées it believes their crop still bears
/// (its crops lived, [`super::CropsLived`]); its lean season known, the
/// journées a run of them gave nothing it knew; the journées it believes
/// the food it carries keeps; its patience's half-value, in journées.
#[derive(Debug, Clone, Default)]
pub(super) struct Ahead {
    pub(super) bearing: Vec<(u64, u32)>,
    pub(super) lean_days: u32,
    pub(super) keep_days: u32,
    pub(super) half_days: u64,
}

impl Ahead {
    /// What the places it knows give in journée `d` from now, kJ an hour:
    /// the best whose crop it believes still bears then; `None` when it
    /// believes none does.
    fn rate(&self, d: u32) -> Option<u64> {
        self.bearing
            .iter()
            .filter(|&&(_, left)| left > d)
            .map(|&(kj, _)| kj)
            .max()
    }

    /// The journée the last crop it knows bearing ends, as it believes.
    fn last(&self) -> u32 {
        self.bearing
            .iter()
            .map(|&(_, left)| left)
            .max()
            .unwrap_or(0)
    }
}

/// What the weighing chose: the counters, what to do first, the glance
/// and where it is in what it holds.
#[derive(Debug, Clone)]
pub(super) struct Weighed {
    pub(super) shade: Shade,
    pub(super) first: First,
    /// Its first goal is the one it held, going on (lot T2: before, the
    /// option « what it holds », `First::Held`).
    pub(super) going_on: bool,
    pub(super) glance: Glance,
    /// The game minutes from now its course's next act comes (the act's
    /// end, its setting off for its bed, the fall of the night where it
    /// rests): a thought then, its own next step, no hour written.
    pub(super) next: Option<u64>,
    /// Its course lies out tonight, not at its camp bed.
    pub(super) out: bool,
    /// A gathering won: the kilojoules its course gathers.
    pub(super) gather_kj: Option<u64>,
    /// A search for food won: the way its legs go ([`Way::dir`]), the one
    /// its course was weighed along (the search weighed from where it
    /// stands, 22 December 2026).
    pub(super) way: Option<u8>,
    /// The needs (thirst, hunger) its winning course answers.
    served: [bool; 2],
    /// The winning course whole (lot T1, the course held): what the thought
    /// keeps of it ([`Course`]).
    pub(super) kept: Kept,
    /// The persons it knows and their cues at this weighing (in sight,
    /// hunger believed): what touches one anew brings it to mind.
    pub(super) persons: Vec<(BodyId, bool, bool)>,
}

/// A goal of its list (lot T2, the list of goals, 22 December 2026; the
/// plan « tenir les objectifs », § 2 points 0 to 5; the project lead: « les
/// objectifs c'est une liste permanente mais mouvante »): what does it (its
/// proposer, as the weighing names its acts), its piece (the state wanted,
/// where), the game minute from the thought it may start at (a rest before
/// it: « I rest, and drink at nightfall »), the thoughts that read it (its
/// uses, the memory law's, lot T3), its project when it is one
/// (decision lot 4: before, held apart, `HeldGoal`), and, after its list's
/// head, what it adds to its list (its gain over the list without it, as
/// imagined when it entered or news touched it: what is far in time is
/// imagined by what it brings, the near in its detail; construal level,
/// Trope and Liberman 2010) with its cues then ([`cues`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Goal {
    pub(super) first: First,
    pub(super) piece: Piece,
    pub(super) start: u64,
    pub(super) uses: u32,
    pub(super) project: Option<super::Project>,
    pub(super) adds: Option<i64>,
    pub(super) cued: (bool, bool),
}

impl Goal {
    /// A goal `first` does, `piece`, at once, read by no thought yet.
    pub(super) fn of(first: First, piece: Piece) -> Self {
        Goal {
            first,
            piece,
            start: 0,
            uses: 0,
            project: None,
            adds: None,
            cued: (false, false),
        }
    }

    /// Whether `other` is the same goal: the same act on the same thing
    /// (its place; the one it walks to or gives to; its search's way; its
    /// project).
    pub(super) fn same(&self, other: &Goal) -> bool {
        if self.first != other.first || self.piece.key.kind != other.piece.key.kind {
            return false;
        }
        match self.first {
            First::Join(_) | First::Give(..) | First::Project | First::Home => true,
            _ => match (self.piece.way_dir(), other.piece.way_dir()) {
                (Some(a), Some(b)) => a == b,
                (None, None) => self.piece.key.at == other.piece.key.at,
                _ => false,
            },
        }
    }

    /// The need it answers: thirst (0) or hunger (1).
    pub(super) fn need(&self) -> Option<usize> {
        self.piece.key.kind.need()
    }
}

/// What the weighing kept of its winning course (lot T1, 22 December
/// 2026; lot T2: its goals, as many as its course holds): each goal with
/// the game minutes from the thought it starts and ends at and what it
/// brings, kilojoules ([`food_of`]); the minute it sets off for its camp
/// bed. The thought makes its [`Course`] of it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Kept {
    pub(super) goals: Vec<(Goal, u64, u64, u64)>,
    /// The game minute it sets off for its camp bed, if it does.
    pub(super) leave: Option<u64>,
    /// The game minute the light ends, where its course rests then.
    pub(super) dark: Option<u64>,
    /// The winning course's value, and what it would take for the choice
    /// to change: its lead over the best other, the doubt of the two
    /// counted where what it holds is one (D66).
    pub(super) value: i64,
    pub(super) lead: i64,
}

/// The course its weighing chose, held whole (lot T1, the course held, 22
/// December 2026; the plan « tenir les objectifs », § 2 points 1–3): its
/// stages in order, the one it is at, and what its weighing expected. An
/// act's end is only a test of what the act promised, seen; the next
/// stage then goes on with no weighing ([`super::rank`]). It is weighed
/// again only on news: what it lives or sees departs from what the course
/// expected by its lead (the wake law of lot 3b, [`Glance`], extended to
/// what an act reports). Its goals are the list (lot T2): what is new is
/// inserted at its best place among them. Bratman 1987: an intention once
/// taken is not deliberated again at each step, only on a reason; Miller,
/// Galanter and Pribram 1960: test, operate, test, exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Course {
    pub(super) stages: Vec<Stage>,
    /// The stage it is at.
    pub(super) at: usize,
    /// The game day it was weighed on: its stages end at tonight's bed.
    pub(super) day: u64,
    /// The tick it was weighed at, and a game minute's ticks.
    pub(super) tick: u64,
    pub(super) per_minute: u64,
    /// Its glance, kept while the course is (a simplification, named: the
    /// needs it expected along its first act are kept for its later
    /// stages; it wakes only on a need above them, so it errs toward
    /// waking).
    pub(super) glance: Glance,
    /// The course's value at its weighing, and its lead ([`Kept::lead`]).
    pub(super) value: i64,
    pub(super) lead: i64,
    /// The search's doubt at its weighing (D66), per cent.
    pub(super) doubt: u8,
    /// The game minute from the thought the light ends, where its course
    /// rests then.
    pub(super) dark: Option<u64>,
}

/// A stage of a held course: a goal of its list, or tonight's bed (its
/// walk to its camp bed at the minute it sets off, its rest there); the
/// game minute from the thought it starts at, and what it promises in
/// food, kilojoules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stage {
    pub(super) first: First,
    pub(super) piece: Option<Piece>,
    pub(super) from: u64,
    /// The game minute from the thought it ends at, when its length is a
    /// time the weighing chose; and that length, counted from when it
    /// begins (lot T2: a later goal begins when the one before it ends).
    pub(super) until: Option<u64>,
    pub(super) lasts: Option<u64>,
    pub(super) food: u64,
    /// What it carried and its hunger, in thousandths of a point, and the
    /// things in its arms, when the stage began: what the stage brought is
    /// measured from them.
    pub(super) base: (u64, i64),
    pub(super) things: usize,
    /// Tonight's bed, not a goal of its list: filled by the night slept.
    pub(super) bed: bool,
    /// Imagined in its detail (its list's head when weighed, or its
    /// bed): a stage held by what it adds is weighed when it comes.
    pub(super) near: bool,
    /// The thoughts that read it (lot T3, its uses), and its project.
    pub(super) uses: u32,
    pub(super) project: Option<super::Project>,
    /// What it adds and its cues, a goal held after its head.
    pub(super) adds: Option<i64>,
    pub(super) cued: (bool, bool),
}

impl Stage {
    /// The goal it is, from the game minute `now_min` of its course.
    pub(super) fn goal(&self, now_min: u64) -> Option<Goal> {
        let piece = self.piece?;
        (!self.bed).then_some(Goal {
            first: self.first,
            piece,
            start: self.from.saturating_sub(now_min),
            uses: self.uses,
            project: self.project,
            adds: self.adds,
            cued: self.cued,
        })
    }
}

impl Course {
    /// The stage it is at.
    pub(super) fn current(&self) -> Option<&Stage> {
        self.stages.get(self.at)
    }

    /// The stage after the one it is at.
    pub(super) fn after(&self) -> Option<&Stage> {
        self.stages.get(self.at + 1)
    }

    /// The tick of the game minute `m` from its thought.
    pub(super) fn tick_of(&self, m: u64) -> u64 {
        self.tick + m * self.per_minute
    }

    /// The game minute from its thought the tick `now` is.
    pub(super) fn minute_of(&self, now: u64) -> u64 {
        now.saturating_sub(self.tick) / self.per_minute.max(1)
    }

    /// What it would take for its choice to change ([`Kept::lead`]).
    pub(super) fn lead(&self) -> i64 {
        self.lead
    }

    /// What `kj` of food lacking is worth to it: the one value of a point
    /// of its hunger eaten at its weighing ([`FoodLaw::kj_worth`], law 4),
    /// the same price that wakes it when its hunger departs from what its
    /// course expected.
    pub(super) fn kj_worth(&self, rules: &Content, kj: u64) -> i64 {
        let per_point = i64::from(rules.needs.kj_per_hunger_point.max(1));
        i64::try_from(kj)
            .unwrap_or(i64::MAX)
            .saturating_mul(self.glance.hunger_per_point)
            / per_point
    }
}

/// What a body has from `carried` kilojoules in its arms and `hunger`
/// thousandths of a point then, to `carried_now` and `hunger_now`: what it gathered into
/// its arms and what it ate, by the fall of its hunger (one measure, read
/// alike in the course imagined and in the body).
pub(super) fn food_of(
    rules: &Content,
    (carried, hunger): (u64, i64),
    (carried_now, hunger_now): (u64, i64),
) -> u64 {
    let per_point = i64::from(rules.needs.kj_per_hunger_point);
    let ate = u64::try_from((hunger - hunger_now).max(0) * per_point / 1000).unwrap_or(0);
    carried_now.saturating_sub(carried).saturating_add(ate)
}

impl Weighed {
    /// A need whose answer was not weighed (lot S1, 15 December 2026): it
    /// wakes the mind when its departure from what its course expected
    /// pays `lack`, what parted it from being weighed, unless the winner
    /// answers it.
    pub(super) fn unweighed(&mut self, need: usize, lack: i64) {
        if !self.served[need] && self.glance.lack[need] == i64::MAX {
            self.glance.lack[need] = lack;
        }
    }
}

/// What a goal does: the proposer that enacts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum First {
    /// The rival of this proposer.
    Rival(Step),
    /// It walks home now.
    Home,
    /// It stays where it stands, resting (lot 3a).
    Stay,
    /// It walks to where it believes this one it weighs is (lot 4a, L3).
    Join(crate::BodyId),
    /// It gives this one what it carries (lot 4b): food, or, `true`, the
    /// infant it carries to a woman who nurses.
    Give(crate::BodyId, bool),
    /// Its project: the walk toward the home it chose (decision lot 4; lot
    /// T2: a goal of its list as any other).
    Project,
}

/// A goal of its list as [`open`] weighs it: the goal, the course it is
/// imagined by at its head, its row of courses from each hour.
type Listed = (Goal, usize, usize);

/// What it holds for [`open`]: its list (the goals of its course from the
/// stage it is at, lot T2), the rivals offered, its home to walk to, the
/// goals that came back to its mind (lot T3), and what its proposers
/// offered at its last weighing.
type Holds<'a> = (
    &'a [Goal],
    &'a [(i64, Rival)],
    Option<Pos>,
    &'a [Goal],
    &'a [Goal],
);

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
    /// Its fever's burn, felt each minute, in per mille of a day of need
    /// (D68).
    fever: i64,
    /// Its fears of a walk in the dark, by its caution, in per mille of
    /// its day of need, by the unit of their count (D, 15 December 2026,
    /// [`super::dark::fear_parts`]): by the walk, and by the night (a walk
    /// pays its share of the night in the dark); read once, when a walk
    /// first reaches past the light.
    dark: std::cell::OnceCell<(i64, i64)>,
    dark_of: &'a dyn Fn() -> (i64, i64),
    mind: &'a Mind,
    rules: &'a Content,
    /// Tonight's beds, and the night each brings.
    night: Night<'a>,
    /// What it believes of the journées ahead, for the food it carries.
    ahead: &'a Ahead,
    /// The night's cold of the season, points a day out of every warmth,
    /// and a point's relief, points a day (D66's price of the cold).
    cold_rise: i64,
    cold_relief: i64,
}

/// The slice a course's time is priced by, in game minutes (lot 3b; a
/// step of the reckoning, réglé: the same hour a gathering is weighed at
/// its lengths by).
const HOUR: u64 = 60;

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
    /// The wood it carries for its fire, worth its nights laid at its camp
    /// bed tonight, in thousandths of a per mille of a day of need.
    wood: i64,
    /// What it lacks at the thought and has not relieved yet: thirst in
    /// thousandths of a point, hunger in kilojoules. A sequence relieves
    /// what is lacking now; what its needs rise meanwhile is the price of
    /// time, not a relief: else a need left to grow would be worth more
    /// relieved later.
    thirst_owed: i64,
    hunger_owed: u64,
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
    /// Its needs are as the dawn leaves them ([`Laws::after`]).
    dawn: bool,
    /// The food it handed in the course, and to whom (lot 4b): that one's
    /// hunger at dawn the less.
    given: Option<(BodyId, u64)>,
    /// The bed its course ends at, for its pot: its camp bed; none, where
    /// it stands ([`Laws::bed_of`]).
    bed: Option<Pos>,
    /// Thousandths of a per mille of a day of need.
    value: i64,
}

/// What a step does of a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Whole,
    ToStop,
    Again,
}

fn crop_of(rules: &Content, kind: &str, gives: Option<&str>) -> Option<usize> {
    rules
        .crops
        .iter()
        .position(|c| c.on == kind && gives.is_none_or(|g| g == c.gives))
}

/// The gathering piece of the plant `kind` at `at`: its rate and its end
/// (what it wants: its hunger), and the most it can go on, by its arms.
pub(super) fn gather(
    rules: &Content,
    mind: &Mind,
    (kind, gives): (&str, Option<&str>),
    (at, want_kj): (Pos, u64),
) -> Piece {
    gather_at(mind, kj_per_hour(rules, kind, gives), (at, want_kj)).with_room(
        arms_kj(rules, mind, Some((kind, gives))),
        want_kj,
        mind,
    )
}

/// The kilojoules its arms take beyond what they hold, of the food of the
/// plant `kind` (its room, [`super::handwork::trip_room_g`], at that
/// food's energy); of a food not known yet (a search), at the mean energy
/// of the foods the land's crops give (a simplification, named).
pub(super) fn arms_kj(rules: &Content, mind: &Mind, plant: Option<(&str, Option<&str>)>) -> u64 {
    let energy = |i: usize| {
        rules
            .material(&rules.crops[i].gives)
            .and_then(|m| m.food)
            .map(|f| u64::from(f.energy_kj_per_kg))
    };
    let per_kg = if let Some((kind, gives)) = plant {
        crop_of(rules, kind, gives).and_then(energy)
    } else {
        let all: Vec<u64> = (0..rules.crops.len()).filter_map(energy).collect();
        (!all.is_empty()).then(|| all.iter().sum::<u64>() / all.len() as u64)
    };
    per_kg.map_or(u64::MAX, |e| u64::from(mind.room_g) * e / 1000)
}

/// A gathering at `kj` an hour at `at`, until what it wants, by the light
/// left; the most it can go on, the light left (lot 3b: what it carries
/// beyond its hunger is weighed, [`Laws::carried_worth`]; before, the
/// written reserve, `Stores::wanted`).
pub(super) fn gather_at(mind: &Mind, kj: u64, (at, want_kj): (Pos, u64)) -> Piece {
    let light = mind.light_umin / 1_000_000;
    let minutes = (want_kj * 60).checked_div(kj).unwrap_or(0).min(light);
    Piece {
        key: Key {
            kind: Kind::Eat,
            at,
        },
        minutes,
        stop: minutes,
        kj,
        done: 0,
        doubt: 0,
        gain: 0,
        most: if kj == 0 { minutes } else { light },
        room: u64::MAX,
        who: BodyId(0),
        way: None,
    }
}

impl Piece {
    /// Its arms taking `room_kj` more (lot 4a): it gathers what it wants
    /// to eat, which its arms do not carry, and goes on at most while its
    /// arms take more, by the light (before, its hunger was bounded by its
    /// arms, and a gathering at a place it knew went on to the dark).
    pub(super) fn with_room(mut self, room_kj: u64, want_kj: u64, mind: &Mind) -> Self {
        let light = mind.light_umin / 1_000_000;
        self.minutes = (want_kj * 60).checked_div(self.kj).unwrap_or(0).min(light);
        self.stop = self.minutes;
        self.most = (want_kj.saturating_add(room_kj).saturating_mul(60))
            .checked_div(self.kj)
            .unwrap_or(0)
            .min(light)
            .max(self.minutes);
        self.room = room_kj;
        self
    }

    /// A search's way ([`Way::dir`]), and its hope, kilojoules an hour.
    pub(super) fn way_dir(&self) -> Option<u8> {
        self.way.map(|w| w.dir)
    }

    pub(super) fn kj(&self) -> u64 {
        self.kj
    }

    /// What it brings beside a need's relief (a way, a gift, wood).
    pub(super) fn gain(&self) -> i64 {
        self.gain
    }

    /// The same piece, its kilojoules and its doubt as `now` reads them.
    pub(super) fn believed_as(self, now: &Piece) -> Self {
        Piece {
            kj: now.kj,
            doubt: now.doubt,
            ..self
        }
    }

    /// The same gathering, `minutes` long.
    fn lasting(mut self, minutes: u64) -> Self {
        self.minutes = minutes;
        self.stop = self.stop.min(minutes);
        self
    }

    /// A gathering it may weigh at other lengths than till its hunger:
    /// shorter, by the hour, or longer, past its hunger.
    fn lengthens(&self) -> bool {
        self.key.kind == Kind::Eat
            && self.kj != u64::MAX
            && self.kj > 0
            && (self.most > self.minutes || self.minutes > HOUR)
    }
}

/// What it wants of a gathering to eat: its hunger.
pub(super) fn want_kj(rules: &Content, body: &Body) -> u64 {
    u64::from(body.condition().hunger.points()) * u64::from(rules.needs.kj_per_hunger_point)
}

/// What `id` holds before its thought, as the goals the weighing weighs
/// (lot T2, the list): the gesture its body is at, then the goals of its
/// held course from the stage it is at (lot T1: before, rebuilt at each
/// thought from what it was doing, one act), the one it is at as it sees
/// it now: the plant in its hand, the one it walks to join where it
/// believes it is. Its walk home under way is held; tonight's bed to come
/// is chosen again by the weighing. Before lot T2, its project was held
/// apart when nothing else was.
pub(super) fn held(
    world: &World,
    rules: &Content,
    food: &Food,
    body: &Body,
    mind: &Mind,
) -> Vec<Goal> {
    let now = world.tick().0;
    let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
    let here = body.pos();
    let mut out = Vec::new();
    if let Some(m) = body.making()
        && m.until.0 > now
    {
        let left = (m.until.0 - now) / per_minute;
        let full = u64::from(rules.needs.hands.gesture_minutes);
        out.push(Goal::of(
            First::Rival(Step::Hands),
            Piece {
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
                most: left,
                room: u64::MAX,
                who: BodyId(0),
                way: None,
            },
        ));
    }
    let Some(course) = mind
        .course
        .as_ref()
        .filter(|c| c.day == super::today(world))
    else {
        // No course weighed today (its first thought, or a walk home past
        // midnight): its walk home under way is what it holds.
        if mind.doing == Doing::Home {
            out.push(Goal::of(
                First::Home,
                Piece::at(Kind::Endure, mind.ways.home, 0),
            ));
        }
        return out;
    };
    let now_min = course.minute_of(now);
    for (i, stage) in course.stages.iter().enumerate().skip(course.at) {
        let current = i == course.at && now_min >= stage.from;
        // Its walk to its bed under way is held; to come, it is the
        // course's end, chosen again.
        let mut goal = match stage.goal(now_min) {
            Some(g) => g,
            None if current && stage.first == First::Home => match stage.piece {
                Some(p) => Goal {
                    uses: stage.uses,
                    ..Goal::of(First::Home, p)
                },
                None => continue,
            },
            None => continue,
        };
        if current {
            match (stage.first, mind.doing) {
                // The plant in hand, seen: what it still bears.
                (_, Doing::Gathering(aim)) if goal.piece.key.kind == Kind::Eat => {
                    let Some(work) = body.work() else {
                        continue;
                    };
                    let Some(kind) = food.kinds.get(usize::from(aim.kind)).map(String::as_str)
                    else {
                        continue;
                    };
                    let mut g = gather(
                        rules,
                        mind,
                        (kind, Some(&*work.gives)),
                        (here, want_kj(rules, body)),
                    );
                    if let Some(crop) = work.crop
                        && let Some((_, grams)) =
                            world.ripe_of_crop(work.chunk, work.bearer.source, work.bearer.at, crop)
                    {
                        let per_hour = u64::from(rules.crops[crop].per_hour_g.max(1));
                        g.stop = (u64::from(grams) * 60 / per_hour).min(g.minutes);
                    }
                    goal.piece = g;
                }
                // Its walk to one it weighs (lot 4a, L3), where it believes
                // it is, while it is not with it: the joining ends where it
                // sees it.
                (First::Join(who), _) => {
                    let Some(at) = (!super::others::joined(world, rules, here, who))
                        .then(|| super::others::believed_at(world, rules, here, mind, who))
                        .flatten()
                    else {
                        continue;
                    };
                    goal.piece = Piece::at(Kind::Join, at, 0);
                }
                // The gesture its body is at is that act.
                (First::Rival(Step::Hands), _) if !out.is_empty() => continue,
                _ => {}
            }
        }
        if out.iter().any(|g| g.same(&goal)) {
            continue;
        }
        out.push(goal);
    }
    out
}

/// The stage of its held course it is at, its course weighed today (its
/// stages end at tonight's bed).
pub(super) fn held_stage(world: &World, mind: &Mind) -> Option<Stage> {
    let course = mind.course.as_ref()?;
    (course.day == super::today(world))
        .then(|| course.current().copied())
        .flatten()
        .filter(|s| s.first != First::Stay)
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
        (dark_of, night, ahead): (&'a dyn Fn() -> (i64, i64), Night<'a>, &'a Ahead),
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
            fever: mind.soi.fever(rules, body),
            night,
            ahead,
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

    /// The warmth it believes at `at` for the night ([`Night::at`]).
    fn warmth_at(&self, at: Pos) -> u32 {
        (self.night.at)(at).0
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
        // Priced hour by hour (lot 3b: before, a long pass was priced at
        // its midpoint, and a whole day's stay weighed about a tenth more
        // than its hours priced one by one).
        let mut left = m;
        while left > 0 {
            let hour = left.min(HOUR);
            self.pass_hour(s, hour, spend);
            left -= hour;
        }
    }

    /// At most an hour passes ([`Laws::pass`]).
    fn pass_hour(&self, s: &mut State, m: u64, spend: Spend) {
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
        let hunger_mid = (s.hunger + self.hunger.rise(&s.gut, m / 2, burn).0).clamp(0, 100_000);
        let felt_mid = self
            .food
            .day_felt(hunger_mid, self.needs.worth.thirst_felt(thirst_mid));
        let lean_mid = s.urgency + mi * 1_000_000 / 1_440 / 2;
        // Thirst: a minute of light weighs its price at its felt level
        // (lot S1, 15 December 2026; before, its felt level ×
        // need_percent).
        let thirst = i128::from(dm) * i128::from(self.thirst.per_minute(thirst_mid));
        // The day's hunger, felt (E, 15 December 2026; lot S2, 16 December
        // 2026, [`FoodLaw`]): a minute weighs its felt level ×
        // need_percent, felt from the first point (the hunger hormone rises
        // towards the meal, Cummings et al. 2001); its exhaustion, its fat spent, priced as a
        // pain of its level. Its fever's burn, felt (D68).
        let hunger = i128::from(dm)
            * i128::from(self.minute)
            * (i128::from(self.need_percent) * i128::from(felt_mid) / 10
                + i128::from(self.fever) * 1000)
            / 1_000_000
            + i128::from(dm) * i128::from(self.food.per_minute(lean_mid));
        // The others apart (lot 4a): their lack felt as hunger is, a
        // minute of light at its price, where it stands meanwhile.
        let apart = self.night.others.felt(s.pos, s.min + m / 2);
        let apart = i128::from(dm)
            * i128::from(self.minute)
            * (i128::from(self.need_percent) * i128::from(apart) / 10)
            / 1_000_000;
        s.value -= i64::try_from(thirst + hunger + apart).unwrap_or(i64::MAX);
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
    /// ([`super::dark::plans`]): its fears of the walk, by its caution,
    /// by the unit of their count (D, 15 December 2026): the dark's whole,
    /// the beasts' in the share of the night those minutes are
    /// ([`super::dark::dark_share`]). Without the beliefs, nothing: the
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
                by_walk * 1000 + by_night * super::dark::dark_share(world, self.mind, dark_min);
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
        let eaten = kj.min(self.takes(body, s));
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
                // From its hands to its mouth by the one pot (22 December
                // 2026): a handful eaten while what it fills of its own
                // lack now outweighs what it was worth carried to the bed.
                // Before, it ate all its stomach took, and the others had
                // only what was left.
                let pot = self.pot((world, rules, body), s, Self::bed_of(s), s.carried);
                let (_, _, want) = self.split(body, s, &pot, (0, 0));
                let eaten = self.eat(body, s, want, chance);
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
                // Hour by hour (the meal as it is gathered, 22 December
                // 2026): each slice gathered, what it gave eaten as it gave
                // it, its hunger the less for the hours after; the rest it
                // carries (lot 3b: before, gathered past its hunger was
                // worth nothing, or the written reserve's kilojoules). Before,
                // the whole length passed at its hunger, the meal at its
                // end: a gathering relieved nothing in its day.
                let chance = u64::try_from(chance).unwrap_or(0);
                let gathered_by = |m: u64| p.kj * m / 60 * chance / 100;
                let (mut done, mut room) = (0, p.room);
                // Each hour's yield parted between its mouth and its arms
                // by the one pot (22 December 2026; lot 4a's law, fix b,
                // inside the course): before, each hour was eaten first up
                // to its stomach's room, and only the rest reached its
                // arms. The pot is read once, as the gathering begins (a
                // simplification, named: its dawn as it would rest from
                // there, though it gathers on).
                let upto = s.carried.saturating_add(room.min(gathered_by(minutes)));
                let mut pot = self.pot((world, rules, body), s, Self::bed_of(s), upto);
                let mut legs = 0_u32;
                while done < minutes {
                    let mut slice = (minutes - done).min(HOUR);
                    // A search: before each hour, its leg walked, from
                    // where it stands to its first leg's end in land
                    // unseen, then a sight further each hour ([`Way`]);
                    // its hour as the light its walk leaves.
                    if let Some(way) = p.way {
                        let out = if legs == 0 { way.cross } else { way.sight };
                        let Some(to) = self.leg_end(world, s.pos, way.dir, out) else {
                            break;
                        };
                        self.walk(world, rules, body, s, to);
                        legs += 1;
                        slice = slice.min(self.light_min.saturating_sub(s.min));
                        if slice == 0 {
                            break;
                        }
                    }
                    self.pass(s, slice, Spend::Gather);
                    let gathered = gathered_by(done + slice) - gathered_by(done);
                    done += slice;
                    self.part(body, s, &mut pot, gathered, &mut room);
                }
            }
            Kind::Wood => {
                s.wood = s.wood.saturating_add(p.gain * chance / 100);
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
            Kind::Give if p.kj == 0 => {
                // The infant handed: its hunger stilled by her milk.
                s.value += p.gain;
            }
            Kind::Give => {
                // Food handed: what it fills of the other's hunger felt
                // through the tie, in proportion to what it still carries;
                // what it carries the less is worth the less at its bed.
                let given = p.kj.min(s.carried);
                s.carried -= given;
                s.value += p.gain * i64::try_from(given).unwrap_or(0)
                    / i64::try_from(p.kj.max(1)).unwrap_or(1);
                s.given = Some((p.who, given));
            }
            Kind::Take => {
                // Its meal, at the chance the layer lets it; the layer's
                // loss felt through the tie, in proportion to what it eats.
                let eaten = self.eat(body, s, p.kj, chance);
                s.value += p.gain * i64::try_from(eaten).unwrap_or(0)
                    / i64::try_from(p.kj.max(1)).unwrap_or(1)
                    * chance
                    / 100;
            }
            Kind::Project | Kind::Join | Kind::Endure => {}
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
            // What it carries it eats in its bed, wherever that is.
            let p = if p.key.kind == Kind::EatCarried {
                Piece {
                    key: Key {
                        kind: Kind::EatCarried,
                        at: t.pos,
                    },
                    ..*p
                }
            } else {
                *p
            };
            self.piece(ctx, &mut t, &p, Part::Whole);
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
                s.hunger = t.hunger;
                s.dawn |= s.min >= self.light_min;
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
            // Lot S2: the day's hunger it lacks at the thought, felt, over
            // its rise a day; and the share of its road's death the fat it
            // lacks at the thought would walk back (as thirst's, its road
            // to that level).
            Kind::EatCarried | Kind::EatHearth | Kind::Eat => {
                if s.hunger_owed == 0 {
                    return 0;
                }
                let owed =
                    i64::try_from(s.hunger_owed).unwrap_or(i64::MAX) * 1000 / self.kj_per_point;
                let thirst = self.needs.worth.thirst_felt(s.thirst);
                self.food.day_left(self.food.day_felt(owed, thirst))
                    + self.food.relief(s.fat_owed, s.fat_owed)
            }
            _ => 0,
        }
    }

    /// At the horizon, in its bed (where the course ends it: its camp
    /// bed, or where its act left it): the night there till dawn, as its
    /// head believes it (lot 3b: the cold at the warmth it believes there,
    /// its company and its own apart, the fears that accuse a night lying
    /// there, [`Night::at`]); its wood laid at its camp bed; the fatigue it
    /// ends with, paid over the light its day still holds (D61's weights).
    fn end(&self, s: &mut State, horizon: u64) {
        let dawn = self.light_min + 1_440 - self.day_light.min(1_440);
        let (warmth, night) = (self.night.at)(s.pos);
        // The others apart tonight, felt through the night (lot 4a): its
        // share of a day of their lack, felt as hunger is; apart, those it
        // does not believe sleep at its bed ([`super::others::Other::bed`]).
        let dark = self.night_minutes(horizon, dawn);
        let felt = self
            .night
            .others
            .felt_tonight(s.pos, horizon + u64::try_from(dark / 2).unwrap_or(0));
        let apart = self.food.day_left(felt) * dark / 1_440;
        s.value -= self.cold(dark, warmth) + night + apart;
        if self.night.bed == Some(s.pos) {
            s.value += s.wood;
        }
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

    /// What the food it carries to its bed is worth (lot 3b; the plan's
    /// horizon law, « jusqu'à la prochaine réponse de chaque besoin »):
    /// the hunger its head expects there at dawn, by its body as it
    /// believes it through the night, and the hunger it imagines of those it
    /// weighs lying there, in one pot (lot 4a); then, each journée
    /// after while it believes the food keeps, its expected shortfall: its
    /// day's eating less what the places it knows give in that journée by
    /// its beliefs (their crops as it lived them; after the last it knows
    /// ends, nothing, for as many journées as its lean season known),
    /// felt as hunger, and what the land does give, the gathering minutes
    /// the food spares; each journée discounted by its patience (a journée
    /// `half_days` ahead worth half, Ainslie). Before, the written reserve
    /// (`Stores::wanted`) and a gathering for it worth its kilojoules.
    /// Read from its beliefs only: what it does not know is worth nothing
    /// (a lean season never lived is not foreseen).
    /// What a gift is worth (lot 4b), in thousandths of a per mille of a
    /// day of need: the other's hunger it fills and its fat's road, felt as
    /// its own are (a meal's law, [`FoodLaw::kj_worth`]) through the tie,
    /// its fat as it last saw its body thin. Food:
    /// `kj` of it, a point of a small body's hunger fewer kilojoules. The
    /// infant handed (`infant`): its hunger whole, stilled by her milk; its
    /// tie the notebook's, else its care for an infant (D69's curve, any
    /// infant, as the care law reads it).
    fn give_worth(
        &self,
        world: &World,
        rules: &Content,
        mind: &Mind,
        (who, kj, infant): (BodyId, u64, bool),
    ) -> i64 {
        let Some(other) = world.body(who) else {
            return 0;
        };
        let held = self.night.others.list.iter().find(|o| o.who == who);
        let tie = held.map_or_else(
            || {
                let age = world.age_milli(other);
                i64::try_from(super::care_permille(rules, mind, age))
                    .unwrap_or(0)
                    .min(1000)
            },
            |o| o.tie,
        );
        let point = u64::try_from(self.kj_per_point).unwrap_or(1).max(1);
        let their_point = (point * u64::from(other.condition().size_permille) / 1000).max(1);
        let kj = if infant {
            u64::from(other.condition().hunger.points()) * their_point
        } else {
            kj
        };
        // Its fat as it saw its body (the block's pot: a meal's law for
        // every eater, [`FoodLaw::kj_worth`]).
        let lean = held.map_or(0, |o| o.lean);
        self.at_dawn(kj, their_point, lean) * tie / 1000
    }

    /// What the food it carries is worth at its bed (lot 3b; lot 4a's
    /// one pot, [`Laws::pot`]).
    fn carried_worth(&self, ctx: (&World, &Content, &Body), s: &State) -> i64 {
        if s.carried == 0 {
            return 0;
        }
        let pot = self.pot(ctx, s, s.pos, s.carried);
        self.pot_worth(&pot, s.carried, pot.own_owed())
    }

    /// Where it believes it lies tonight, for the food it carries: the
    /// bed its course ends at, its camp bed for a course that sets off for
    /// it, else where it stands (a simplification, named: a second act
    /// after the read may move it). Before (22 December 2026), its camp
    /// bed while light was left, then where it stood whatever the course:
    /// at dusk the food carried home was worth only to itself.
    /// The end of a leg of a search `out` tiles from `from` the way `dir`
    /// ([`Way`]): none past the map's edge or an edge of the land it saw.
    fn leg_end(&self, world: &World, from: Pos, dir: u8, out: u32) -> Option<Pos> {
        let to = super::aimed_at(
            from,
            usize::from(dir) % 8,
            i32::try_from(out).unwrap_or(i32::MAX),
        );
        let last = super::last_tile(world.map());
        let on = (0..=last.x).contains(&to.x) && (0..=last.y).contains(&to.y);
        (on && !self.mind.carte.beyond_edge(to, last)).then_some(to)
    }

    fn bed_of(s: &State) -> Pos {
        s.bed.unwrap_or(s.pos)
    }

    /// The one pot at `bed` (lot 4a): its own hunger at dawn, by its body
    /// resting through the night, and the hunger it imagines at dawn of
    /// each it weighs who lies at `bed`, each felt as it feels its own,
    /// with its fat's road (a meal's law, [`FoodLaw::kj_worth`]: its own fat
    /// at dawn as its head believes its body; the others' as it saw their
    /// bodies thin, [`super::others::Other::lean`]), the others' through
    /// their tie; then the journées ahead while the food keeps. Read far
    /// enough to hold `upto` kilojoules. A simplification, named: the
    /// others' road to their death is read by its own law of food, in
    /// shares of their own need.
    fn pot(&self, ctx: (&World, &Content, &Body), s: &State, bed: Pos, upto: u64) -> Pot {
        let need = self.need;
        let kj_point = u64::try_from(self.kj_per_point).unwrap_or(1).max(1);
        // Its hunger at dawn, its body resting through the night.
        let dawn = self.light_min + 1_440 - self.day_light.min(1_440);
        let mut t = *s;
        if t.min < dawn && !s.dawn {
            let gap = dawn - t.min;
            self.pass(&mut t, gap, Spend::Rest);
        }
        // Each kilojoule goes where it fills the most of that felt lack: a
        // point of a small body's hunger is fewer kilojoules. Before, its
        // own dawn hunger took the food first, priced at what the land's
        // answer at dawn spared, which counted the dawn meal's relief and
        // not the carried food's (most often nothing): food under its own
        // appetite was worth nothing to anyone.
        let mut eaters: Vec<Eater> = Vec::with_capacity(4);
        let own = u64::try_from(t.hunger.max(0)).unwrap_or(0) * kj_point / 1000;
        // Its own fat at dawn, as its head believes its body (lot 2).
        eaters.push((kj_point, 1000, own, t.fat_owed));
        let elapsed = dawn.max(s.min);
        for o in self.night.others.lying_at(bed) {
            let their_point = (kj_point * u64::from(o.size) / 1000).max(1);
            let level = u64::try_from(o.hunger_after(ctx.1, elapsed)).unwrap_or(0);
            // What it handed that one today it will not need at dawn.
            let handed = s.given.filter(|g| g.0 == o.who).map_or(0, |g| g.1);
            let owed = (level * their_point / 1000).saturating_sub(handed);
            eaters.push((their_point, o.tie, owed, o.lean));
        }
        // By the felt worth of its first kilojoule: a point of its hunger
        // and of its fat's road, through its tie, over its point's size (a
        // thin child seen first).
        let first = |e: &Eater| i128::from(self.at_dawn(e.0, e.0, e.3)) * i128::from(e.1);
        let mut order: Vec<usize> = (0..eaters.len()).collect();
        order.sort_by(|&a, &b| {
            let (ea, eb) = (&eaters[a], &eaters[b]);
            (first(eb) * i128::from(ea.0)).cmp(&(first(ea) * i128::from(eb.0)))
        });
        let own = order.iter().position(|&i| i == 0).unwrap_or(0);
        let eaters: Vec<Eater> = order.into_iter().map(|i| eaters[i]).collect();
        let mut held: u64 = eaters.iter().map(|e| e.2).sum();
        let mut days = Vec::new();
        let a = self.ahead;
        let last = a.last();
        for d in 1..a.keep_days {
            if held >= upto {
                break;
            }
            let rate = a.rate(d);
            // What the land gives that journée as it believes: none past
            // the last crop it knows, for its lean season known; past that
            // it knows nothing, and counts nothing.
            if rate.is_none() && d > last.saturating_add(a.lean_days) {
                break;
            }
            let rate = rate.unwrap_or(0);
            let gives = rate * self.day_light / 60;
            let short = need.saturating_sub(gives);
            // What the land gives, the food spares its gathering minutes.
            let spared = if rate > 0 {
                (need - short.min(need)).min(gives)
            } else {
                0
            };
            held = held.saturating_add(short).saturating_add(spared);
            days.push((i64::from(d), short, spared, rate));
        }
        Pot { eaters, own, days }
    }

    /// What `kj` relieve of an eater whose point is `point` kilojoules,
    /// its fat lacking `lean`, eaten at dawn: the one value
    /// ([`FoodLaw::kj_worth`]), no light before its horizon.
    fn at_dawn(&self, kj: u64, point: u64, lean: i64) -> i64 {
        self.food
            .kj_worth(kj, (point, self.need_of(point)), (lean, 0), (0, 0))
    }

    /// The need a journée of a body whose hunger point is `point`
    /// kilojoules, its own the measure ([`Laws::pot`]).
    fn need_of(&self, point: u64) -> u64 {
        let kj_point = u64::try_from(self.kj_per_point).unwrap_or(1).max(1);
        (u128::from(self.need) * u128::from(point) / u128::from(kj_point))
            .try_into()
            .unwrap_or(u64::MAX)
            .max(1)
    }

    /// What `carried` kilojoules are worth in `pot`, its own dawn hunger
    /// at `own` kilojoules.
    fn pot_worth(&self, pot: &Pot, carried: u64, own: u64) -> i64 {
        let mut left = carried;
        if left == 0 {
            return 0;
        }
        let kj_point = u64::try_from(self.kj_per_point).unwrap_or(1).max(1);
        let own_lean = pot.eaters.get(pot.own).map_or(0, |e| e.3);
        let mut worth = 0;
        for (i, &(point, tie, owed, lean)) in pot.eaters.iter().enumerate() {
            let owed = if i == pot.own { own } else { owed };
            let fed = left.min(owed);
            if fed == 0 {
                continue;
            }
            worth += self.at_dawn(fed, point, lean) * tie / 1000;
            left -= fed;
            if left == 0 {
                return worth;
            }
        }
        let half = i64::try_from(self.ahead.half_days.max(1)).unwrap_or(i64::MAX);
        for &(d, short, spared, rate) in &pot.days {
            if left == 0 {
                break;
            }
            let mut day = 0;
            let short = short.min(left);
            if short > 0 {
                // What it lacks that journée, eaten then: the one value, its
                // fat as at its dawn (a simplification, named).
                day += self.at_dawn(short, kj_point, own_lean);
                left -= short;
            }
            let spared = spared.min(left);
            if spared > 0 {
                let minutes = i64::try_from(spared * 60 / rate).unwrap_or(0);
                day += minutes * self.minute;
                left -= spared;
            }
            worth += day * half / (half + d);
        }
        worth
    }

    /// What its stomach takes now: its appetite, and what it believes its
    /// stomach holds still ([`super::soi::Soi::stomach_room_kj`], lot 2):
    /// the bound of every meal ([`Laws::eat`]).
    fn takes(&self, body: &Body, s: &State) -> u64 {
        let appetite = u64::try_from(s.hunger.max(0) * self.kj_per_point / 1000).unwrap_or(0);
        appetite.min(
            self.mind
                .soi
                .stomach_room_kj(self.rules, body, s.min, s.ate_kj),
        )
    }

    /// What `x` kilojoules eaten at `s` relieve of its own need: the one
    /// value ([`FoodLaw::kj_worth`]) at its state and the light it has
    /// left (a simplification, named: its gauge the less by the handful's
    /// points, read at the handful's start).
    fn eaten_now(&self, s: &State, x: u64) -> i64 {
        let point = u64::try_from(self.kj_per_point).unwrap_or(1).max(1);
        self.food.kj_worth(
            x,
            (point, self.need),
            (s.urgency, self.needs.worth.thirst_felt(s.thirst)),
            (self.day_minutes(s.min, self.light_min), self.minute),
        )
    }

    /// Food at hand parted by the one value (law 4, 23 December 2026):
    /// `hand` kilojoules its hand yields, each handful to its mouth or its
    /// arms (`room` left in them) where it relieves the most, its own need
    /// now or the pot at its bed; then what it carries, a handful eaten
    /// while that relieves more than keeping it. Its mouth takes what its
    /// stomach takes ([`Laws::takes`]); past its stomach and its arms,
    /// left. What goes to its mouth from its hand, to its arms, and to its
    /// mouth from its arms. Before (22 December 2026), the hand's split and
    /// the arms' were two loops, and what it ate was priced apart from
    /// what it kept.
    fn split(
        &self,
        body: &Body,
        s: &State,
        pot: &Pot,
        (hand, room): (u64, u64),
    ) -> (u64, u64, u64) {
        let mut stomach = self.takes(body, s);
        let (mut carried, mut room, mut owed) = (s.carried, room, pot.own_owed());
        let (mut left, mut mouth, mut arms) = (hand, 0, 0);
        let mut at = *s;
        while left > 0 && (stomach > 0 || room > 0) {
            // A handful: to the next edge of the pot, of its stomach, of
            // its arms.
            let mut x = left;
            if stomach > 0 {
                x = x.min(stomach);
            }
            if room > 0 {
                x = x.min(room).min(pot.free(carried, owed));
            }
            if owed > 0 {
                x = x.min(owed);
            }
            let x = x.max(1).min(left);
            let now = self.pot_worth(pot, carried, owed);
            let carry = (room > 0).then(|| self.pot_worth(pot, carried + x, owed) - now);
            let eat = (stomach > 0).then(|| {
                self.eaten_now(&at, x) + self.pot_worth(pot, carried, owed.saturating_sub(x)) - now
            });
            let to_mouth = match (eat, carry) {
                (Some(e), Some(c)) => e >= c,
                (Some(_), None) => true,
                _ => false,
            };
            if to_mouth {
                mouth += x;
                stomach -= x.min(stomach);
                owed = owed.saturating_sub(x);
                at.hunger -= i64::try_from(x * 1000).unwrap_or(0) / self.kj_per_point.max(1);
            } else {
                room -= x.min(room);
                carried = carried.saturating_add(x);
                arms += x;
            }
            left -= x;
        }
        let mut held = 0;
        while stomach > 0 && carried > 0 {
            let mut x = stomach.min(carried).min(pot.last(carried, owed));
            if owed > 0 {
                x = x.min(owed);
            }
            let x = x.max(1).min(carried);
            let keep = self.pot_worth(pot, carried, owed);
            let eat =
                self.eaten_now(&at, x) + self.pot_worth(pot, carried - x, owed.saturating_sub(x));
            if eat < keep {
                break;
            }
            held += x;
            carried -= x;
            stomach -= x.min(stomach);
            owed = owed.saturating_sub(x);
            at.hunger -= i64::try_from(x * 1000).unwrap_or(0) / self.kj_per_point.max(1);
        }
        (mouth, arms, held)
    }

    /// An hour's yield `gathered`, parted between its mouth and its arms
    /// (`room` left in them) by the one value ([`Laws::split`]).
    fn part(&self, body: &Body, s: &mut State, pot: &mut Pot, gathered: u64, room: &mut u64) {
        let own = pot.own_owed();
        let (hand, arms, held) = self.split(body, s, pot, (gathered, *room));
        *room -= arms.min(*room);
        s.carried = s.carried.saturating_add(arms);
        let eaten = self.eat(body, s, hand + held, 100);
        // What its stomach did not take after all: from its hand first,
        // what its arms held stays there; its hand's rest its arms take.
        let from_held = eaten.saturating_sub(hand).min(held);
        s.carried -= from_held.min(s.carried);
        *room += from_held;
        let kept = hand.saturating_sub(eaten).min(*room);
        *room -= kept;
        s.carried = s.carried.saturating_add(kept);
        pot.eaters[pot.own].2 = own.saturating_sub(eaten);
    }
}

/// An eater at its bed (lot 4a, [`Laws::pot`]): its point's kilojoules,
/// its tie, what it lacks at dawn in kilojoules, and its fat lacking as
/// the carrier believes it, in millionths of a journée of its own need.
type Eater = (u64, i64, u64, i64);

/// The one pot at its bed (lot 4a, [`Laws::pot`]), in the order a
/// kilojoule carried goes: those who lie there at dawn, each its point's
/// kilojoules, its tie and what it lacks; then each journée ahead, what
/// the land falls short of its need, what its gathering minutes the food
/// spares, and the land's rate, kilojoules an hour.
struct Pot {
    eaters: Vec<Eater>,
    own: usize,
    days: Vec<(i64, u64, u64, u64)>,
}

impl Pot {
    fn own_owed(&self) -> u64 {
        self.eaters.get(self.own).map_or(0, |e| e.2)
    }

    /// The tiers' sizes, its own at `own`.
    fn sizes(&self, own: u64) -> impl Iterator<Item = u64> + '_ {
        self.eaters
            .iter()
            .enumerate()
            .map(move |(i, e)| if i == self.own { own } else { e.2 })
            .chain(self.days.iter().flat_map(|d| [d.1, d.2]))
            .filter(|&n| n > 0)
    }

    /// What the tier the next kilojoule past `carried` fills still takes
    /// (no edge past the last).
    fn free(&self, carried: u64, own: u64) -> u64 {
        let mut at = 0u64;
        for n in self.sizes(own) {
            at = at.saturating_add(n);
            if at > carried {
                return at - carried;
            }
        }
        u64::MAX
    }

    /// What `carried` holds in the last tier it reaches.
    fn last(&self, carried: u64, own: u64) -> u64 {
        let mut at = 0u64;
        for n in self.sizes(own) {
            if at.saturating_add(n) >= carried {
                return carried - at;
            }
            at = at.saturating_add(n);
        }
        carried - at.min(carried)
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
    let point = u64::from(rules.needs.kj_per_hunger_point.max(1));
    let appetite = u64::from(c.hunger.points()) * point;
    // A meal: the one value of its kilojoules eaten now (law 4,
    // [`FoodLaw::kj_worth`]), at the usual worth of a minute, the most a
    // minute brings ([`Laws::of`]). Before, its kilojoules as days of need
    // and the share of its road's death they walk back.
    let law = FoodLaw::of(world, rules, (body, &mind.soi), mind.loss_percent(rules));
    let lean = mind.soi.lean(rules, body) * 1000;
    let thirst = rules
        .needs
        .worth
        .thirst_felt(i64::from(c.thirst.points()) * 1000);
    let day =
        (1_440 * u64::from(rules.needs.night_from_percent.get(world.time().season)) / 100).max(1);
    let minute = i64::try_from(mind.walk(rules).day_worth * 1000 / day).unwrap_or(i64::MAX);
    let light = i64::try_from((mind.light_umin / 1_000_000).min(day)).unwrap_or(0);
    let food = |kj: u64| {
        law.kj_worth(
            kj.min(appetite),
            (point, need),
            (lean, thirst),
            (light, minute),
        )
    };
    let relief = match piece.key.kind {
        Kind::Drink => ThirstLaw::of(world, rules, (Some(&mind.soi), 0), mind.loss_percent(rules))
            .relief(i64::from(c.thirst.points()) * 1000),
        Kind::EatCarried => food(carried),
        Kind::EatHearth => food(piece.kj),
        Kind::Eat => food(u64::MAX),
        Kind::Way | Kind::Project | Kind::Wood | Kind::Give => piece.gain,
        Kind::Take => food(piece.kj) + piece.gain,
        Kind::Gesture | Kind::Join | Kind::Endure => 0,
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
///   vitality falling by `starving_per_day`), sum to its own death. Left
///   at the horizon, the share of that road the food it still lacks would
///   walk back. Before (E, 15 December 2026), its death was priced only
///   past the fat its body held, and nothing before.
#[derive(Debug, Clone, Copy)]
pub(super) struct FoodLaw {
    /// Its ketosis held, in millionths; its hunger gauge's points a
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
    /// The day's hunger's weight on a minute of light (`worth.need_percent`).
    need_percent: i64,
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
            ketosis: i64::from(c.ketosis.min(1_000_000)),
            day_points: i64::from(n.hunger_per_day.max(1)) * 1000,
            power,
            death: super::fears::death_permille(world, rules, loss).saturating_mul(1000),
            reserve: reserve.max(1),
            road: (reserve * 100 / i64::from(power + 100) + starve).max(1),
            rise: 1_000_000 / light,
            need_percent: i64::from(n.worth.need_percent),
        }
    }

    /// Whether the price of death and the pain's curve hold its law.
    fn priced(&self) -> bool {
        self.death > 0 && self.power > 0
    }

    /// Its day's hunger felt, in thousandths of a point, its hunger gauge
    /// at `hunger` thousandths, its thirst felt at `thirst`
    /// ([`crate::Condition::hunger_felt`]).
    pub(super) fn day_felt(&self, hunger: i64, thirst: i64) -> i64 {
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
    pub(super) fn day_left(&self, felt: i64) -> i64 {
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

    /// The one value of a kilojoule (law 4 of the model « tenir les
    /// objectifs », 23 December 2026): what `kj` relieve of their eater's
    /// need from when they are eaten, the same for every kilojoule and
    /// every eater (its own mouth now, its arms for the bed, its kin at
    /// dawn, a gift, a take, a kilojoule lacking at a test). The eater: a
    /// point of its hunger is `point` kilojoules, its journée's need
    /// `need`, its fat lacking `lean` (millionths of a journée of its
    /// need), its thirst felt `thirst` (it masks the day's hunger,
    /// [`crate::Condition::hunger_felt`]). Eaten with `light` minutes of
    /// light left before the night, each worth `minute` (D61): the day's
    /// hunger they still and the pain of its fat they spare each of those
    /// minutes, as each minute prices them ([`Laws::pass`]); then, at the
    /// horizon, the day's hunger they leave unfelt and the share of its
    /// fat's road they walk back. Before (22 December 2026), four values:
    /// eaten while gathering, its minutes of light and its dawn without
    /// its fat (at night less than the same kilojoule kept for its own
    /// dawn: the hungry kept its meal); carried, its dawn with its fat;
    /// lacking at a test, a point at the glance's price; a rival's bound,
    /// its kilojoules as days of need.
    pub(super) fn kj_worth(
        &self,
        kj: u64,
        (point, need): (u64, u64),
        (lean, thirst): (i64, i64),
        (light, minute): (i64, i64),
    ) -> i64 {
        let points = i64::try_from(kj * 1000 / point.max(1)).unwrap_or(i64::MAX);
        let owed =
            i64::try_from(u128::from(kj) * 1_000_000 / u128::from(need.max(1))).unwrap_or(i64::MAX);
        let light = i128::from(light.max(0));
        let felt = i128::from(self.day_felt(points, thirst));
        let minutes =
            light * i128::from(minute) * i128::from(self.need_percent) * felt / 10 / 1_000_000
                + light
                    * i128::from(
                        self.per_minute(lean) - self.per_minute(lean.saturating_sub(owed).max(0)),
                    );
        i64::try_from(minutes)
            .unwrap_or(i64::MAX)
            .saturating_add(self.day_left(self.day_felt(points, 0)))
            .saturating_add(self.relief(lean, owed))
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

/// The one weighing (lot 3.0 built it in shadow, 22 December 2026; lot 3a
/// lets it decide, the plan's piece 4, « imaginer et peser »; lot T2, the
/// list of goals): the proposers bring what is new from what it perceives
/// and remembers (the group's rivals, its home, joining, giving, the
/// goals come back to its mind), and one weighing imagines courses of its
/// goals up to tonight's bed, read in one currency: what it fills of its
/// felt lacks as its head believes its body ([`Laws`], [`super::soi`]).
///
/// A course: its goals in order, each from the minute it may start; then
/// it rests where the last leaves it until it sets off for tonight's bed;
/// the walk there; the night there till dawn; what it still lacks answered
/// from there at dawn ([`Laws::after`]). Staying is the course of no goal:
/// resting where it stands till it sets off. When it sets off is no hour
/// written: the cheapest of a few departures in closed form (right after
/// its acts, the last minute that reaches the bed in the light, the fall
/// of the dark), the dark entering only by its price. Every course of a
/// pass ends at one horizon, so a minute earns nothing by itself.
///
/// The list (lot T2; the plan « tenir les objectifs », § 2 points 4 and
/// 5; Hayes-Roth and Hayes-Roth 1979: errands inserted one by one, the one
/// on the way seized, the small one let go when the day lacks): it starts
/// from the goals it holds, and moves one goal a pass: a new one inserted
/// at each place of the list (at its best place, at its lengths and, first,
/// at the hours it may rest before it), a goal taken out, a goal replaced
/// by a new one, the goal under way at another length, or no goal at all.
/// The best move is kept when it beats the course it has by more than the
/// doubt of the two (D66: counted where the goal it holds first is the one
/// changed); a pass with no such move ends it. Each new thing is moved in
/// once and each goal out once, so the passes end. Before, an option was
/// one act and at most one second act.
///
/// It writes neither the mind, the world nor the memory, and searches no
/// way: the thought ([`super::rank`]) enacts the winner's first step
/// through its proposer.
#[allow(
    clippy::too_many_lines,
    reason = "the new things formed, each course projected, the moves compared, top to bottom"
)]
pub(super) fn open(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    (held, rivals, home, recalled, offered_before): Holds,
    (answers, dark_of, night, ahead): (&[Piece], &dyn Fn() -> (i64, i64), Night, &Ahead),
) -> Weighed {
    let paths = mind.carte.cost.paths.get();
    let here = body.pos();
    let c = body.condition();
    let hungry = c.felt_hunger(&rules.needs).felt() && !c.full(&rules.needs);
    // The new things: every rival offered, its home (walked to now) and
    // its own heaps eaten there as it remembers them when hungry, joining
    // one it weighs, giving, the nurse, and the goals come back to its
    // mind; each one not already a goal of its list. What this thought
    // brings (`true`: a goal come back to its mind, a rival its proposers
    // did not offer at its last weighing, a thing seen) is placed at its
    // best place in its list; what it knew already competes as the head
    // of its list alone (as before lot T2).
    let mut fresh: Vec<Goal> = Vec::with_capacity(rivals.len() + recalled.len() + 4);
    let mut brought: Vec<bool> = Vec::with_capacity(fresh.capacity());
    let add = |fresh: &mut Vec<Goal>, brought: &mut Vec<bool>, g: Goal, new: bool| {
        if !held.iter().any(|h| h.same(&g)) && !fresh.iter().any(|f| f.same(&g)) {
            fresh.push(g);
            brought.push(new);
        }
    };
    // The goals come back to its mind first, with their uses (lot T3,
    // [`super::rank`]).
    for g in recalled {
        add(&mut fresh, &mut brought, *g, true);
    }
    for (_, r) in rivals {
        let g = Goal::of(First::Rival(r.step), r.piece);
        let new = !offered_before.iter().any(|o| o.same(&g));
        add(&mut fresh, &mut brought, g, new);
    }
    let held_home = held
        .iter()
        .find(|g| g.first == First::Home)
        .map(|g| g.piece.key.at);
    if let Some(home) = home.filter(|_| held_home.is_none()) {
        add(
            &mut fresh,
            &mut brought,
            Goal::of(First::Home, Piece::at(Kind::Endure, home, 0)),
            false,
        );
    }
    if let Some(home) = home.or(held_home)
        && hungry
        && mind.home_seen > 0
    {
        add(
            &mut fresh,
            &mut brought,
            Goal::of(
                First::Rival(Step::EatAtHearth),
                Piece::at(Kind::EatHearth, home, mind.home_seen),
            ),
            false,
        );
    }
    // The infant it carries and cannot nurse (O21: no milk of its own),
    // handed to a woman who nurses (lot 4b).
    for (infant, nurse, at) in super::search::nurses_for(world, rules, (id, body), mind) {
        add(
            &mut fresh,
            &mut brought,
            Goal::of(First::Give(nurse, true), Piece::give(at, infant, 0, 0)),
            false,
        );
    }
    let offered = held
        .iter()
        .chain(fresh.iter())
        .map(|g| g.piece)
        .filter(|p| p.key.kind == Kind::Eat && p.kj != u64::MAX && p.minutes > 0)
        .map(|p| p.kj)
        .max();
    let laws = Laws::of(world, rules, body, mind, offered, (dark_of, night, ahead));
    // Joining one it weighs (lot 4a, L3): the walk to where it believes
    // it is, one it is not with now. Where it went and did not find it, it
    // believes it no longer is ([`super::others::see_own`]). Giving (lot
    // 4b): the food it carries handed to one it weighs, seen or where it
    // believes it is, as much as that one's hunger asks (seen, or imagined
    // from the last it saw).
    // A person comes to its mind as a goal as every memory does (lot T2,
    // the recall on a cue; the lot « association », the recall's law for
    // every memory): when a cue touches that one (seen anew, its hunger
    // believed risen anew), and when what joining it or giving it adds
    // over the best its mind holds of the same (with those come before it
    // in this call), times its will and its memory of that one (the hours
    // lived near it, faded, as journées: [`super::circle::Close::hours`]),
    // pays the price ([`super::willpower::recalls`]); the strongest
    // memories first. Before, every one cued came. Its cues now: in sight,
    // its hunger believed.
    let persons: Vec<(BodyId, bool, bool)> = night
        .others
        .list
        .iter()
        .filter(|o| o.known)
        .map(|o| (o.who, o.since == 0, o.hunger_after(rules, 0) > 0))
        .collect();
    let cued = |who: BodyId, owed: bool| {
        let now = persons.iter().find(|p| p.0 == who);
        let then = mind.persons.iter().find(|p| p.0 == who);
        match (now, then) {
            (Some(n), Some(t)) => (n.1 && !t.1) || (owed && n.2 && !t.2),
            _ => true,
        }
    };
    // Its memory of one, in thousandths of a journée.
    let memory_of = |who: BodyId| {
        mind.close(who)
            .map_or(0, |c| u64::try_from(c.hours().max(0)).unwrap_or(0) / 24)
    };
    let need_kj = i64::try_from(super::need_kj_per_day(rules, body).max(1)).unwrap_or(i64::MAX);
    let per_point = i64::from(rules.needs.kj_per_hunger_point);
    // What joining `o` brings: the lack of it alone it feels apart, per
    // mille of a day of need.
    let join_worth = |o: &super::others::Other| {
        night.others.felt_of(*o, here, 0).saturating_mul(per_point) / need_kj
    };
    let give_of = |o: &super::others::Other| {
        let their_point =
            (u64::from(rules.needs.kj_per_hunger_point) * u64::from(o.size) / 1000).max(1);
        let owed = u64::try_from(o.hunger_after(rules, 0)).unwrap_or(0) * their_point / 1000;
        owed.min(carried_kj(world, rules, id))
    };
    let mut best_join = held
        .iter()
        .filter_map(|g| match g.first {
            First::Join(who) => night.others.list.iter().find(|o| o.who == who),
            _ => None,
        })
        .map(join_worth)
        .max()
        .unwrap_or(0)
        .max(0);
    let mut best_give = held
        .iter()
        .filter_map(|g| match g.first {
            First::Give(who, false) => {
                Some(laws.give_worth(world, rules, mind, (who, g.piece.kj, false)) / 1000)
            }
            _ => None,
        })
        .max()
        .unwrap_or(0)
        .max(0);
    let mut by_memory: Vec<&super::others::Other> =
        night.others.list.iter().filter(|o| o.known).collect();
    by_memory.sort_by_key(|o| (std::cmp::Reverse(memory_of(o.who)), o.who));
    let carried_now = carried_kj(world, rules, id);
    for o in by_memory {
        let strength = memory_of(o.who);
        if !night.others.with(o, here) && cued(o.who, false) {
            let w = join_worth(o);
            if super::willpower::recalls(rules, mind.will, (w - best_join, strength)) {
                best_join = best_join.max(w);
                add(
                    &mut fresh,
                    &mut brought,
                    Goal::of(First::Join(o.who), Piece::at(Kind::Join, o.at, 0)),
                    false,
                );
            }
        }
        if carried_now > 0
            && cued(o.who, true)
            && world
                .body(o.who)
                .is_some_and(|b| !world.is_infant(b, rules))
        {
            let kj = give_of(o);
            if kj > 0 {
                let w = laws.give_worth(world, rules, mind, (o.who, kj, false)) / 1000;
                if super::willpower::recalls(rules, mind.will, (w - best_give, strength)) {
                    best_give = best_give.max(w);
                    add(
                        &mut fresh,
                        &mut brought,
                        Goal::of(First::Give(o.who, false), Piece::give(o.at, o.who, kj, 0)),
                        false,
                    );
                }
            }
        }
    }
    // The gifts priced by its own law of hunger, felt for the other
    // through the tie (as the food it carries to their bed, lot 4a).
    let mut current: Vec<Goal> = held.to_vec();
    for g in current.iter_mut().chain(fresh.iter_mut()) {
        if let First::Give(_, infant) = g.first {
            g.piece.gain = laws.give_worth(world, rules, mind, (g.piece.who, g.piece.kj, infant));
        }
    }
    let start = State {
        min: 0,
        pos: here,
        // As it feels them now (law 3 of the model: a fact seen is a fact):
        // its thirst and hunger at their level, not their whole points, the
        // line its glance then watches starting where it lives (before, up
        // to a point under it, and the gauge's next whole point a departure).
        thirst: c.thirst.milli(),
        hunger: c.hunger.milli(),
        gut: mind.soi.gut_felt(rules, body),
        urgency: mind.soi.lean(rules, body) * 1000,
        fat_owed: mind.soi.lean(rules, body) * 1000,
        carried: carried_kj(world, rules, id),
        share: mind.home_seen,
        wood: 0,
        thirst_owed: i64::from(c.thirst.points()) * 1000,
        hunger_owed: u64::from(c.hunger.points()) * u64::from(rules.needs.kj_per_hunger_point),
        spent: c.felt_spent(&rules.needs),
        sleep: c.fatigue.points(),
        fed: rules.needs.fed(c.gut_j),
        ate_kj: 0,
        dawn: false,
        given: None,
        bed: None,
        value: 0,
    };
    let ctx = (world, rules, body);
    // Falling asleep where it rests, felt (the body's sleep law now).
    let drowsy = !c.asleep && world.sleep_holds(body, rules) == Some(true);
    // What it carries it eats where it stands, wherever its acts left it
    // (as past the horizon, [`Laws::after`]).
    let at_hand = |p: &Piece, pos: Pos| {
        if p.key.kind == Kind::EatCarried {
            Piece {
                key: Key {
                    kind: Kind::EatCarried,
                    at: pos,
                },
                ..*p
            }
        } else {
            *p
        }
    };
    // A course of `goals` imagined to its bed, before the horizon: each
    // goal from the minute it may start; then its bed, where its acts
    // leave it or its camp bed at each departure. Read twice only when the
    // course reads its pot (a gathering, a meal from its arms) and it knows
    // a camp bed.
    let project = |goals: &[Goal]| -> Vec<Projected> {
        let reads_pot = goals.iter().any(|g| {
            g.piece.key.kind == Kind::EatCarried
                || (g.piece.key.kind == Kind::Eat && g.piece.kj != u64::MAX)
        });
        let ends: &[End] = match night.bed {
            Some(_) if reads_pot => &[End::Camp, End::Here],
            _ => &[End::Either],
        };
        let mut out = Vec::with_capacity(4);
        for &end in ends {
            let mut s = start;
            s.bed = if end == End::Camp { night.bed } else { None };
            let mut marks = Vec::with_capacity(goals.len());
            for g in goals {
                if s.min < g.start {
                    laws.rest_to(&mut s, g.start);
                }
                let (from, carried, hunger) = (s.min, s.carried, s.hunger);
                let p = at_hand(&g.piece, s.pos);
                laws.piece(ctx, &mut s, &p, Part::Whole);
                marks.push((
                    from,
                    s.min,
                    food_of(rules, (carried, hunger), (s.carried, s.hunger)),
                ));
            }
            let act = s.min;
            if end != End::Camp || night.bed == Some(s.pos) {
                out.push(Projected {
                    leave: None,
                    camp: night.bed == Some(s.pos),
                    act,
                    marks: marks.clone(),
                    s,
                });
            }
            if end == End::Here {
                continue;
            }
            let Some(bed) = night.bed.filter(|&b| b != s.pos) else {
                continue;
            };
            let walk = worth::walk_minutes(world, rules, body, laws.tiles(s.pos, bed));
            let mut leaves = vec![s.min];
            // Drowsy, as its body tells it, a rest is its sleep: it sets
            // off for its bed at its acts' end or not at all.
            for at in [laws.light_min.saturating_sub(walk), laws.light_min] {
                if at > s.min && !leaves.contains(&at) && !drowsy {
                    leaves.push(at);
                }
            }
            for at in leaves {
                let mut t = s;
                laws.rest_to(&mut t, at);
                laws.walk(world, rules, body, &mut t, bed);
                out.push(Projected {
                    leave: Some(at),
                    camp: true,
                    act,
                    marks: marks.clone(),
                    s: t,
                });
            }
        }
        out
    };
    // A course's worth at `horizon`: its best bed.
    let finish = |p: &Projected, horizon: u64| -> i64 {
        let mut s = p.s;
        laws.rest_to(&mut s, horizon);
        laws.end(&mut s, horizon);
        laws.after(ctx, &mut s, answers);
        s.value + laws.carried_worth(ctx, &s)
    };
    let horizon_of = |projected: &[Vec<Projected>]| {
        projected
            .iter()
            .flatten()
            .map(|p| p.s.min)
            .max()
            .unwrap_or(0)
            .max(laws.light_min)
            .max(1)
    };
    let best_of = |projected: &[Projected], horizon: u64| -> Option<(i64, usize)> {
        let mut best: Option<(i64, usize)> = None;
        for (k, p) in projected.iter().enumerate() {
            let v = finish(p, horizon);
            if best.is_none_or(|(b, _)| v > b) {
                best = Some((v, k));
            }
        }
        best
    };
    // The lengths a goal may be weighed at (a gathering, by the hour from
    // its first, till its hunger is met, and to what its arms take or the
    // light: lot 3b, the best of the lengths it imagines, Charnov 1976).
    let lengths = |p: &Piece| -> Vec<u64> {
        let mut out = Vec::new();
        if p.lengthens() {
            let mut m = HOUR;
            while m < p.most {
                if m != p.minutes {
                    out.push(m);
                }
                m += HOUR;
            }
            if p.most != p.minutes {
                out.push(p.most);
            }
        }
        out
    };
    let held_first = held.first().copied();
    let is_held_first = |goals: &[Goal]| {
        held_first
            .zip(goals.first())
            .is_some_and(|(h, g)| h.same(g))
    };
    let is_held = |g: &Goal| held.iter().any(|h| h.same(g));
    // What is done now is chosen among what can be done now, each
    // imagined alone to its end and its bed (as before lot T2): its head,
    // each later goal of its list, each new thing, staying. A goal after
    // its head is worth what it brings when it comes: imagined from each
    // hour to nightfall, from the state imagined then, its worth over
    // staying; a candidate head reads it at the hour that head ends, so a
    // delay costs what its needs rise meanwhile (the price of time; lot
    // T2: the near in its detail, the far by what it brings, construal
    // level, Trope and Liberman 2010). Each is imagined once a thought.
    let mut projs: Vec<Vec<Projected>> = vec![project(&[])];
    // Each goal's row: itself from each hour, the first its start; a
    // rival known already, its first hour only, the one hour it is read at
    // while it competes as its list's head alone, the rest imagined if it
    // enters its list (lot « rempli », 22 December 2026: before, each hour
    // to nightfall, and nine in ten of those courses were never read).
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut row_goal: Vec<(Goal, bool)> = Vec::new();
    let grow = |g: Goal, row: &mut Vec<usize>, projs: &mut Vec<Vec<Projected>>, whole: bool| {
        let mut at = g.start;
        for _ in 0..row.len() {
            at = (at / HOUR + 1) * HOUR;
        }
        while row.is_empty() || (whole && at < laws.light_min) {
            let mut h = g;
            h.start = at;
            projs.push(project(&[h]));
            row.push(projs.len() - 1);
            at = (at / HOUR + 1) * HOUR;
        }
    };
    let row_of = |g: Goal,
                  whole: bool,
                  projs: &mut Vec<Vec<Projected>>,
                  rows: &mut Vec<Vec<usize>>,
                  row_goal: &mut Vec<(Goal, bool)>| {
        let mut row = Vec::new();
        grow(g, &mut row, projs, whole);
        rows.push(row);
        row_goal.push((g, whole));
        rows.len() - 1
    };
    // A goal of its list: the goal, the course it is imagined by at its
    // head, its row.
    let mut cur: Vec<(Goal, usize, usize)> = current
        .iter()
        .map(|&g| {
            let r = row_of(g, true, &mut projs, &mut rows, &mut row_goal);
            (g, rows[r][0], r)
        })
        .collect();
    let fresh_row: Vec<usize> = fresh
        .iter()
        .zip(&brought)
        .map(|(&g, &b)| row_of(g, b, &mut projs, &mut rows, &mut row_goal))
        .collect();
    // Its head under way at its other lengths.
    let head_lengths: Vec<(Goal, usize, usize)> =
        cur.first().map_or_else(Vec::new, |&(h, _, r)| {
            lengths(&h.piece)
                .into_iter()
                .map(|l| {
                    let mut g = h;
                    g.piece = g.piece.lasting(l);
                    projs.push(project(&[g]));
                    (g, projs.len() - 1, r)
                })
                .collect()
        });
    // What it brings, at its head: at its lengths, and at the hours it
    // may rest before it (its row).
    let mut refined: Vec<(usize, (Goal, usize, usize))> = Vec::new();
    for (n, new) in fresh.iter().enumerate().filter(|&(n, _)| brought[n]) {
        let r = fresh_row[n];
        for l in lengths(&new.piece) {
            let mut g = *new;
            g.piece = g.piece.lasting(l);
            projs.push(project(&[g]));
            refined.push((n, (g, projs.len() - 1, r)));
        }
        for (i, &k) in rows[r].iter().enumerate().skip(1) {
            let mut g = *new;
            g.start = new.start.max((new.start / HOUR + i as u64) * HOUR);
            refined.push((n, (g, k, r)));
        }
    }
    let horizon = horizon_of(&projs);
    let mut worth: Vec<Option<(i64, usize)>> = projs.iter().map(|p| best_of(p, horizon)).collect();
    let stay_v = worth[0].map_or(0, |(v, _)| v);
    let mut used = vec![false; fresh.len()];
    let mut relengthed = false;
    let (won_at, value, lead, others_lead, lacks, (stay_value, held_doubt)) = loop {
        // A rival known already come into its list: its other hours
        // imagined now, read if a goal comes before it.
        for &(_, _, r) in &cur {
            if !row_goal[r].1 {
                row_goal[r].1 = true;
                grow(row_goal[r].0, &mut rows[r], &mut projs, true);
            }
        }
        while worth.len() < projs.len() {
            worth.push(best_of(&projs[worth.len()], horizon));
        }
        let adds = |r: usize, at: u64| added(&rows, &worth, stay_v, (r, at));
        let worth_of = |list: &[Listed]| listed_worth(&projs, &worth, &adds, list);
        // The moves of this pass: index 0 is the course it has.
        let mut cands: Vec<(Vec<Listed>, Move)> = vec![(cur.clone(), Move::Same)];
        if !cur.is_empty() {
            cands.push((Vec::new(), Move::Stay));
        }
        if cur.len() > 1 {
            for i in 0..cur.len() {
                let mut g = cur.clone();
                g.remove(i);
                cands.push((g, Move::Out(i)));
            }
            for i in 1..cur.len() {
                let mut g = cur.clone();
                let up = g.remove(i);
                g.insert(0, up);
                cands.push((g, Move::Up(i)));
            }
        }
        if !relengthed && !cur.is_empty() {
            for &h in &head_lengths {
                let mut g = cur.clone();
                g[0] = h;
                cands.push((g, Move::Length));
            }
        }
        for (n, &r) in fresh_row.iter().enumerate().filter(|&(n, _)| !used[n]) {
            let new = (fresh[n], rows[r][0], r);
            // At its head, at its lengths and hours if it brings it.
            let heads = std::iter::once(new)
                .chain(refined.iter().filter(|(m, _)| *m == n).map(|&(_, o)| o));
            for h in heads {
                let mut g = cur.clone();
                g.insert(0, h);
                cands.push((g, Move::In(n)));
                if !brought[n] {
                    break;
                }
            }
            // Known already: its list's head alone.
            if !brought[n] || cur.is_empty() {
                continue;
            }
            // After its head, by what it adds when it comes.
            let mut g = cur.clone();
            g.insert(1, new);
            cands.push((g, Move::In(n)));
            for i in 0..cur.len() {
                let mut g = cur.clone();
                g[i] = new;
                cands.push((g, Move::For(n, i)));
            }
        }
        // A new thing after its head that adds nothing when it comes is
        // no other course: by its own law it would leave at once (ties
        // leave), and its tie is no lead.
        let head_end = cur
            .first()
            .and_then(|&(_, k, _)| worth[k].map(|(_, j)| projs[k][j].act))
            .unwrap_or(0);
        let values: Vec<Option<i64>> = cands
            .iter()
            .map(|(g, m)| match *m {
                Move::In(n)
                    if g.len() > 1
                        && g[1].0.same(&fresh[n])
                        && adds(fresh_row[n], head_end) <= 0 =>
                {
                    None
                }
                _ => worth_of(g),
            })
            .collect();
        let value = |k: usize| values[k].unwrap_or(i64::MIN);
        let v_cur = value(0);
        // The course without each of its goals: what each brings it.
        let without = |i: usize| {
            if cur.len() == 1 {
                (1..cands.len()).find(|&k| cands[k].1 == Move::Stay)
            } else {
                (1..cands.len()).find(|&k| cands[k].1 == Move::Out(i))
            }
            .map(value)
        };
        // The doubt of the two (D66), where a goal it holds is replaced:
        // each weighs what its doubtful goal brings its course, its value
        // over the same course without it (the fix of 22 December 2026:
        // before, the whole course's value).
        let margin = |k: usize| match cands[k].1 {
            Move::For(n, i) if is_held(&cur[i].0) => without(i).map_or(0, |rest| {
                let held_gain = v_cur.saturating_sub(rest).max(0);
                let new_gain = value(k).saturating_sub(rest).max(0);
                (held_gain * i64::from(cur[i].0.piece.doubt)
                    + new_gain * i64::from(fresh[n].piece.doubt))
                    / 200
            }),
            _ => 0,
        };
        // The best move, and whether it beats the course it has. A goal
        // is held for what it brings: it leaves when its course without
        // it is worth as much (ties leave; « on se met un objectif jusqu'à
        // ce qu'il soit rempli »).
        let leaves = |k: usize| matches!(cands[k].1, Move::Out(_) | Move::Stay);
        let best = (1..cands.len())
            .filter(|&k| values[k].is_some())
            .max_by_key(|&k| {
                (
                    value(k).saturating_sub(margin(k)),
                    leaves(k),
                    usize::MAX - k,
                )
            });
        if let Some(k) = best
            && (value(k) - v_cur > margin(k)
                || (leaves(k) && value(k) >= v_cur)
                || values[0].is_none())
        {
            match cands[k].1 {
                Move::In(n) | Move::For(n, _) => used[n] = true,
                Move::Length => relengthed = true,
                Move::Same | Move::Stay | Move::Out(_) | Move::Up(_) => {}
            }
            cur = cands.swap_remove(k).0;
            continue;
        }
        // No move beats it: what it would take for its choice to change
        // (lot T1): its lead over each move, the doubt of the two counted
        // where a goal it holds is replaced (D66); the least.
        // Its course keeps the advance of the doubt of what it holds when
        // it is weighed again (law 7 of the model « tenir les objectifs »;
        // D66): each goal it held, what it brings its course at its doubt,
        // for every departure, never only where a new goal replaces it.
        let held = (0..cur.len())
            .filter(|&i| is_held(&cur[i].0))
            .filter_map(|i| {
                without(i).map(|rest| {
                    v_cur.saturating_sub(rest).max(0) * i64::from(cur[i].0.piece.doubt) / 200
                })
            })
            .fold(0_i64, i64::saturating_add);
        let lead = (1..cands.len())
            .filter(|&k| values[k].is_some())
            .map(|k| {
                v_cur
                    .saturating_sub(value(k))
                    .saturating_add(margin(k).max(held))
            })
            .min()
            .unwrap_or(i64::MAX)
            .max(0);
        // The others (lot 4a, L4): what its course led the best other by.
        let others_lead = (1..cands.len())
            .filter(|&k| values[k].is_some())
            .map(value)
            .max()
            .map_or(i64::MAX, |b| (v_cur - b).max(0).saturating_add(held));
        // What the best course whose first goal answers each need lacked.
        let mut lacks = [None; 2];
        for (need, lack) in lacks.iter_mut().enumerate() {
            *lack = (1..cands.len())
                .filter(|&k| values[k].is_some())
                .filter(|&k| cands[k].0.first().and_then(|g| g.0.need()) == Some(need))
                .map(value)
                .max()
                .map(|b| (v_cur - b).max(0).saturating_add(held));
        }
        let stay_value = (1..cands.len())
            .find(|&k| cands[k].1 == Move::Stay)
            .map(value);
        let won_at = cur.first().map_or(0, |&(_, k, _)| k);
        break (won_at, v_cur, lead, others_lead, lacks, (stay_value, held));
    };
    let sequences = projs.iter().map(Vec::len).sum::<usize>();
    let adds = |r: usize, at: u64| added(&rows, &worth, stay_v, (r, at));
    // Its goals after its head: what each adds, kept with it.
    let head_ends = cur
        .first()
        .and_then(|&(_, k, _)| worth[k].map(|(_, j)| projs[k][j].act))
        .unwrap_or(0);
    let current: Vec<Goal> = cur
        .iter()
        .enumerate()
        .map(|(i, &(g, _, r))| Goal {
            adds: (i > 0).then(|| adds(r, head_ends)),
            ..g
        })
        .collect();
    let winner = worth[won_at].map(|(_, j)| projs.swap_remove(won_at).swap_remove(j));
    let won = winner.as_ref();
    // Its first goal set at a later hour: it rests till then.
    let rests = current.first().map_or(0, |g| g.start);
    // Going on: its head the one it held, and the act its body does now
    // (the diagnosis of 22 December 2026: a later goal of its list come to
    // its head was called « continue », and the body went on with its old
    // act, already done).
    let going_on = rests == 0
        && is_held_first(&current)
        && current
            .first()
            .is_some_and(|g| super::rank::doing_now(g.first, mind.doing));
    let mut first = current
        .first()
        .filter(|_| rests == 0)
        .map_or(First::Stay, |g| g.first);
    // Its head as imagined in its detail; the goals after it held by what
    // they add, imagined when they come.
    let mut goals: Vec<(Goal, u64, u64, u64)> = won.map_or_else(Vec::new, |w| {
        let end = w.marks.last().map_or(0, |m| m.1);
        current
            .iter()
            .enumerate()
            .map(|(i, g)| match w.marks.get(i) {
                Some(&(from, end, food)) => (*g, from, end, food),
                None => (*g, end, end, 0),
            })
            .collect()
    });
    // Staying, its course sets off for its camp bed now: it walks home.
    if first == First::Stay
        && won.is_some_and(|c| c.camp && c.leave == Some(0))
        && let Some(bed) = night.bed.filter(|&b| b != here)
    {
        first = First::Home;
        goals.push((
            Goal::of(First::Home, Piece::at(Kind::Endure, bed, 0)),
            0,
            0,
            0,
        ));
    }
    let first_piece = current.first().filter(|_| rests == 0).map(|g| g.piece);
    // What it does first, for the counters.
    let first_key = first_piece.map_or(
        Key {
            kind: Kind::Endure,
            at: here,
        },
        |p| p.key,
    );
    let moment = match first {
        _ if going_on => Moment::Continue,
        First::Stay => Moment::Endure,
        _ if held_first.is_some() => Moment::Replace,
        _ => Moment::Take,
    };
    // Frozen: staying wins over a rival that answers a need it feels.
    let answers_felt = |p: &Piece| match p.key.kind {
        Kind::Drink => c.thirst.points() > 0,
        Kind::Eat | Kind::EatCarried | Kind::EatHearth => hungry,
        _ => false,
    };
    let frozen = first == First::Stay && rivals.iter().any(|(_, r)| answers_felt(&r.piece));
    // Its course's next act: its first act's end, the minute its second
    // goal may start, its setting off for its bed, the fall of the night
    // where it rests; its own, not an hour written. Lot T1: an act ends by
    // its own event (the water drunk, the camp reached), a test, not a
    // timer; only an act whose length is a time it chose (a gathering, a
    // search) ends at its minute.
    let first_ends = won.and_then(|w| w.marks.first()).map_or(0, |m| m.1);
    let next = won.and_then(|c| {
        [
            Some(rests),
            first_piece.filter(timed).map(|_| first_ends),
            current
                .get(1)
                .map(|g| g.start)
                .filter(|&at| at > first_ends),
            c.leave,
            (c.act < laws.light_min).then_some(laws.light_min),
        ]
        .into_iter()
        .flatten()
        .filter(|&m| m > 0)
        .min()
    });
    // The glance: what its course expects of its needs and fatigue along
    // its first stretch, its walk to its act then its act, and what the
    // best answer to each lacked to win; for the need its head answers,
    // what would change its choice, its lead (lot « rempli », 22 December
    // 2026: before, that need was silenced, and a meal ended early woke
    // nothing as its hunger rose again); none with no answer weighed.
    // A need a later goal of its list answers keeps its glance: rising
    // beyond what its course expected while its head runs, it departs, and
    // it weighs (the diagnosis of 22 December 2026; before, any goal of
    // the list silenced it, and a head ending late woke nothing).
    let served = [0, 1].map(|need| current.first().is_some_and(|g| g.need() == Some(need)));
    let span = next.unwrap_or(HOUR).max(1);
    let mut along = start;
    let mut begins = start;
    match first_piece {
        Some(p) if p.key.kind != Kind::Endure && p.key.kind != Kind::Project => {
            laws.walk(world, rules, body, &mut begins, p.key.at);
            laws.piece(
                ctx,
                &mut along,
                &p.lasting(p.minutes.min(span)),
                Part::Whole,
            );
        }
        _ => laws.rest_to(&mut along, span),
    }
    let walk = i64::try_from(begins.min.saturating_sub(start.min)).unwrap_or(0);
    let minutes = i64::try_from(along.min.saturating_sub(begins.min).max(1)).unwrap_or(1);
    let felt = |s: &State| laws.felt(s) * 1000;
    let mut glance = Glance {
        at: [c.thirst.milli(), c.hunger.milli(), laws.felt(&start) * 1000],
        tick: world.tick().0,
        begins: ([begins.thirst, begins.hunger, felt(&begins)], walk),
        rate: [
            (along.thirst - begins.thirst) / minutes,
            (along.hunger - begins.hunger) / minutes,
            (felt(&along) - felt(&begins)) / minutes,
        ],
        lack: [i64::MAX; 3],
        // A point of its hunger, at the one value of its kilojoules eaten
        // now (law 4; before, a price of its own).
        hunger_per_point: laws.eaten_now(&start, u64::try_from(laws.kj_per_point).unwrap_or(1)),
        tired_per_point: laws.tired_permille_per_hour * 1000 / 100
            * i64::try_from(laws.light_min).unwrap_or(0)
            / 60,
        answer: [None; 2],
        dark_from: None,
        others_lead,
        apart_price: laws.minute * laws.need_percent / 10,
    };
    for (need, lack) in glance.lack.iter_mut().take(2).enumerate() {
        if served[need] {
            *lack = lead;
            continue;
        }
        if let Some(l) = lacks[need] {
            *lack = l;
        }
    }
    // Fatigue: what its course led the course that rests by.
    if first != First::Stay
        && let Some(stay) = stay_value
    {
        glance.lack[2] = (value - stay).max(0).saturating_add(held_doubt);
    }
    // The dark: where its course stands at the light's end, expected then.
    if !super::too_dark(world, rules, here) {
        let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
        glance.dark_from = Some(world.tick().0 + laws.light_min * per_minute);
    }
    let step = match first {
        _ if going_on => "continue",
        First::Rival(step) => step.name(),
        First::Home => "home",
        First::Stay => "stay",
        First::Join(_) => "join",
        First::Give(..) => "give",
        First::Project => "project",
    };
    Weighed {
        shade: Shade {
            step,
            rank: first_key,
            first: first_key,
            moment,
            idea: None,
            finish_minutes: 0,
            above_margin: 0,
            stubborn: false,
            frozen,
            cut_nothing: false,
            resume_after: None,
            sequences: u32::try_from(sequences).unwrap_or(u32::MAX),
            paths: mind.carte.cost.paths.get() - paths,
        },
        first,
        going_on,
        glance,
        next,
        out: won.is_some_and(|c| !c.camp),
        gather_kj: first_piece
            .filter(|p| p.key.kind == Kind::Eat && p.kj != u64::MAX)
            .map(|p| p.kj * p.minutes / 60),
        way: first_piece.and_then(|p| p.way).map(|w| w.dir),
        served,
        kept: Kept {
            goals,
            leave: won.filter(|c| c.camp).and_then(|c| c.leave),
            dark: won
                .filter(|c| c.act < laws.light_min)
                .map(|_| laws.light_min),
            value,
            lead,
        },
        persons,
    }
}

/// What a goal of row `r` adds coming at the game minute `at` (its row's
/// last hour past it): its worth alone then over staying's, `stay_v`.
fn added(
    rows: &[Vec<usize>],
    worth: &[Option<(i64, usize)>],
    stay_v: i64,
    (r, at): (usize, u64),
) -> i64 {
    let row = &rows[r];
    let i = usize::try_from(at.div_ceil(HOUR)).unwrap_or(usize::MAX);
    let k = row[i.min(row.len() - 1)];
    worth[k].map_or(i64::MIN / 4, |(v, _)| v.saturating_sub(stay_v))
}

/// A list's worth: its head alone, and what its goals after it add when
/// they come, its head ended (`adds`). A need once answered has nothing
/// left to fill (satiation): per need its head leaves, the best add for
/// that need; a goal of no need adds what it adds.
fn listed_worth(
    projs: &[Vec<Projected>],
    worth: &[Option<(i64, usize)>],
    adds: &dyn Fn(usize, u64) -> i64,
    list: &[Listed],
) -> Option<i64> {
    let Some(&(h, hk, _)) = list.first() else {
        return worth[0].map(|(v, _)| v);
    };
    let (mut sum, j) = worth[hk]?;
    let ends = projs[hk][j].act;
    let mut by_need = [None::<i64>; 2];
    for &(g, _, r) in &list[1..] {
        let add = adds(r, ends);
        match g.need() {
            Some(n) if n < 2 && h.need() == Some(n) => {}
            Some(n) if n < 2 => by_need[n] = Some(by_need[n].map_or(add, |b| b.max(add))),
            _ => sum = sum.saturating_add(add),
        }
    }
    Some(
        by_need
            .iter()
            .flatten()
            .fold(sum, |a, &b| a.saturating_add(b)),
    )
}

/// An act whose length is a time it chose (a gathering, a search), not
/// an event (lot T1).
pub(super) fn timed(p: &Piece) -> bool {
    p.key.kind == Kind::Eat && p.kj != u64::MAX && p.kj > 0
}

/// Where a course is read to end tonight, for its pot ([`open`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    /// It sets off for its camp bed.
    Camp,
    /// It lies where it is.
    Here,
    /// Either: its pot is not read before its horizon.
    Either,
}

/// A move of the list in a pass of [`open`] (lot T2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Move {
    /// The course it has.
    Same,
    /// No goal: staying where it stands.
    Stay,
    /// Its goal at this place taken out.
    Out(usize),
    /// Its goal under way at another length.
    Length,
    /// This new thing inserted.
    In(usize),
    /// This new thing in place of its goal at this place.
    For(usize, usize),
    /// Its goal at this place done first, before its head.
    Up(usize),
}

/// A course imagined ([`open`]): when it sets off for its camp bed,
/// whether it sleeps there, the minute its acts end, each goal's minutes
/// from its thought (its start, its end) and what it brings, kilojoules
/// ([`food_of`]); its state before the horizon.
struct Projected {
    leave: Option<u64>,
    camp: bool,
    act: u64,
    marks: Vec<(u64, u64, u64)>,
    s: State,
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
        let mut brains = super::super::Brains::new(7);
        let camp = world.bodies[0].pos();
        brains.adopt_at(&world, &rules, id, camp);
        brains.minds.get_mut(&id).expect("its mind").home_seen = 10_000;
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
        (holding, rivals, after): (Option<Piece>, &[(i64, Rival)], &[Piece]),
    ) -> Weighed {
        let mind = brains.minds.get(&id).expect("its mind");
        let body = world.body(id).expect("its body");
        let held: Vec<Goal> = holding
            .map(|p| {
                let step = if p.key.kind == Kind::Drink {
                    Step::Thirst
                } else {
                    Step::Hunger
                };
                Goal::of(First::Rival(step), p)
            })
            .into_iter()
            .collect();
        open(
            world,
            rules,
            (id, body),
            mind,
            (&held, rivals, None, &[], &[]),
            (
                after,
                &|| (0, 0),
                Night {
                    bed: Some(mind.ways.home),
                    at: &|_| (0, 0),
                    others: &super::super::others::Others::default(),
                },
                &Ahead::default(),
            ),
        )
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
        assert_eq!(first, First::Stay, "{shade:?}");
    }

    /// Gathering here, two hours of it left at a plant giving 600 kJ an
    /// hour (lot 3b: before, for its store).
    fn gathering(at: Pos) -> Piece {
        Piece {
            key: Key {
                kind: Kind::Eat,
                at,
            },
            minutes: 120,
            stop: 120,
            kj: 600,
            done: 0,
            doubt: 0,
            gain: 0,
            most: 120,
            room: u64::MAX,
            who: BodyId(0),
            way: None,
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
        // not worth it now. Whether it gathers on or rests is what its
        // food is worth to it (lot 4a, restated: before, the written store
        // and the usual life's credit made the gathering win; this world
        // gives its gathering no worth, no hunger, no one waiting).
        assert_ne!(gatherer(7, 60), First::Rival(Step::Thirst));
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
        // At hand, the water is a rival as the proposers offer it (lot 4a,
        // restated: before, the usual life answered it before the horizon,
        // a credit gone with lot 3a): it drinks there, not far.
        let (mut world, rules, mut brains, id) = one(15);
        morning(&mut world, &rules, &mut brains, id);
        let here = world.bodies[0].pos();
        let (near, far) = (Pos::new(here.x + 2, here.y), Pos::new(here.x + 100, here.y));
        let w = weighed(
            &world,
            &rules,
            &brains,
            id,
            (None, &[water_at(far), water_at(near)], &[]),
        );
        assert_eq!(w.first, First::Rival(Step::Thirst), "at hand: it drinks");
        assert_eq!(w.shade.first.at, near, "at hand, not far");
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
            c.ketosis = ketosis;
            c.deficit_j = reserve * spent_percent / 100;
            super::super::feels_hungry(&world, &rules, &world.bodies[0], brains.mind(id))
        };
        assert!(!at(0, 0, 0), "fed");
        assert!(!at(60, 0, 0), "60 points: 60 % of a minute");
        assert!(at(100, 0, 0), "a day's room: a minute");
        assert!(!at(100, 500_000, 0), "half stilled by its ketosis");
        assert!(!at(1, 0, 10), "a tenth of its fat spent: little");
        assert!(
            at(1, 1_000_000, 40),
            "two fifths spent, whatever its ketosis"
        );
        // Lot 1a (21 December 2026): its head reads only what it feels;
        // full (no room left today), it feels no hunger, whatever its fat.
        assert!(!at(0, 0, 40), "full: two fifths spent, nothing felt");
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
        let starve = 100 * 1_000_000 / i64::from(rules.needs.starving_per_day.max(1));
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
