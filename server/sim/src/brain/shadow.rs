//! The weighing by sequences, in shadow (lot P0 of the thought, 14
//! December 2026; the studies of `content/ai-reserve/review/plan/bloc-4/`,
//! the law of `pensee-science`, the pieces of `pensee-reel`, the cost and
//! the counters of `pensee-faisable`).
//!
//! A thought weighs short sequences of two or three steps, made of what
//! the body holds (`H`), one rival (`R`) and « endure » (doing nothing for
//! them for now). The six moments of a held idea are six orderings: go on
//! (`H`, then `R`), finish first (`H` to its stopping point, `R`, the rest
//! of `H`), set aside (`R`, then `H`, the walk back paid), on the way (the
//! same, `R` lying nearer `H`'s goal than where it stands), replace (`R`
//! alone, `H` let go) and endure. Each is worth, in per mille of a day of
//! need (D61):
//!
//! - **what it relieves**, need by need when it relieves it: a point of
//!   thirst is a day's thirst over `thirst_per_day`; food eaten or laid by
//!   for the store its kilojoules over the day's need;
//! - **less the walk**, the straight line times its learnt detour
//!   ([`super::carte::Carte::detour_permille`]: never a search of a way),
//!   at its pace and its walk's energy as it felt it;
//! - **less the price of time**: each minute, each need it does not serve
//!   weighs by its own curve, summed (both wait during the minute):
//!   hunger by its urgency (N9: the fat its body lacks as days of need,
//!   and its fever felt), thirst by D61's rest law (its level times
//!   `worth.need_percent`); a minute is worth its day's worth over the
//!   day's light. D61's rest law takes the greater of the two instead of
//!   their sum: an inconsistency named, to align in lot P1;
//! - **less twice what it loses** of what is already its own
//!   (`moving.loss_percent`, Tversky and Kahneman 1992; the project lead,
//!   14 December 2026: the expected end of a goal decided counts): the net
//!   `H` still promises, at the chance it believes in, when a sequence
//!   lets it go; a gesture cut, the minutes it put in (the world loses a
//!   cut gesture whole: a simplification, named);
//! - all to one horizon, the end of the longest; past its last step each
//!   counts the rest at its usual rate (Keramati et al. 2016).
//!
//! A sequence must beat going on by more than the doubt of the two
//! estimates (D66). In this lot the shadow **decides nothing**: it runs
//! beside the rank, reads the body, its memory and what the rank chose,
//! writes nothing anywhere, draws nothing, never searches a way, and tells
//! what it would have chosen ([`Shade`]). `R` is what the rank chose when
//! it chose something else than `H`; when it went on, the best of what the
//! head holds without looking (its known water, what it carries, its
//! hearth's share) by its bound. Lot P1 forms `R` from the proposers by
//! their bound. The walk home and a walk to a place are outside the group
//! here: their worth is the trip's weighing's (`weigh::plans`), not kept.

use super::rank::Step;
use super::{
    Body, Content, Decision, Doing, Food, Intention, Means, Mind, Pos, World, carried_kj, doubt,
    far, grove_side, kj_per_hour, need_kj_per_day, place_side, today_u32, urgency, worth,
};
use crate::BodyId;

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
            Kind::Endure => "endure",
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
    /// Neither.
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

/// What the shadow would have chosen at a thought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shade {
    /// The rank's proposer that answered.
    pub step: &'static str,
    /// What the rank did first.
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
    /// Going on wins with the double loss, and would lose without it.
    pub stubborn: bool,
    /// Endure wins over a rival that answers a need it feels.
    pub frozen: bool,
    /// Endure wins while `H` is held: cut with nothing in its place.
    pub cut_nothing: bool,
    /// `H` taken up again after `R` in the winner: the game minutes before.
    pub resume_after: Option<u64>,
    /// Sequences weighed (all of them computed whole).
    pub sequences: u8,
    /// Searches of a way made while weighing: must be 0.
    pub paths: u64,
}

/// The shadow at a thought: off, the thought outside its group, or
/// weighed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shadowed {
    /// Not run.
    Off,
    /// Neither what it held nor what the rank chose is of its group.
    Outside,
    /// Weighed.
    Weighed(Shade),
}

/// A piece: what it does, where, how long, how fast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Piece {
    key: Key,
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
}

/// The held goal, read before the rank (its proposers write the mind).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Held {
    piece: Option<Piece>,
}

/// The laws of a body at a thought, read once.
struct Laws {
    need: u64,
    /// A minute of its day, in thousandths of a per mille.
    minute: i64,
    need_percent: i64,
    loss_percent: i64,
    /// Thirst and hunger rise, in thousandths of a point a minute.
    thirst_rate: i64,
    hunger_rate: i64,
    thirst_per_day: i64,
    kj_per_point: i64,
    kilotile: i64,
    detour: i64,
    light_min: u64,
}

/// A sequence's state as it is projected.
#[derive(Debug, Clone, Copy)]
struct State {
    min: u64,
    pos: Pos,
    /// Thousandths of a point.
    thirst: i64,
    hunger: i64,
    /// Thousandths of a per mille of a day of need.
    urgency: i64,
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
fn gather(
    rules: &Content,
    mind: &Mind,
    (kind, gives): (&str, Option<&str>),
    (at, store, want_kj): (Pos, bool, u64),
) -> Piece {
    let kj = kj_per_hour(rules, kind, gives);
    let room_kj = crop_of(rules, kind, gives)
        .and_then(|i| rules.material(&rules.crops[i].gives)?.food)
        .map_or(u64::MAX, |f| {
            u64::from(mind.room_g) * u64::from(f.energy_kj_per_kg) / 1000
        });
    let minutes = (want_kj.min(room_kj) * 60)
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
    }
}

fn want_kj(rules: &Content, body: &Body, store: bool, home_seen: (u64, u64)) -> u64 {
    if store {
        home_seen.1
    } else {
        u64::from(body.condition().hunger.points()) * u64::from(rules.needs.kj_per_hunger_point)
    }
}

/// Whether a means gathers for its store rather than to eat.
fn for_store(means: Option<Means>) -> bool {
    matches!(means, Some(Means::GatherStore))
}

/// What `id` holds before its thought, as a piece, when it is one the
/// shadow weighs: the gathering, the gesture, a walk to gather, drink or
/// eat.
pub(super) fn held(
    world: &World,
    rules: &Content,
    food: &Food,
    (id, body): (BodyId, &Body),
    mind: &Mind,
) -> Held {
    let _ = id;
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
            }),
        };
    }
    let means = mind.slot.active().map(|o| o.means);
    let store = for_store(means);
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
            .map(|mut p| {
                p.doubt = place_doubt(world, rules, mind, p.key.at);
                p
            }),
        Doing::ToDrink(place) => Some(Piece {
            key: Key {
                kind: Kind::Drink,
                at: place.stand,
            },
            minutes: 0,
            stop: 0,
            kj: 0,
            done: 0,
            doubt: 0,
        }),
        Doing::ToEat(_, at) => Some(Piece {
            key: Key {
                kind: Kind::Eat,
                at,
            },
            minutes: 0,
            stop: 0,
            kj: u64::MAX,
            done: 0,
            doubt: 0,
        }),
        _ => None,
    };
    Held { piece }
}

/// Its doubt of a place it gathers at (D66), with the content's `doubt`.
fn place_doubt(world: &World, rules: &Content, mind: &Mind, at: Pos) -> u8 {
    if rules.needs.doubt.is_none() {
        return 0;
    }
    let per_year = world.calendar().days_per_cycle();
    doubt::own_doubt(
        mind,
        at,
        (place_side(rules), grove_side(rules)),
        today_u32(world),
        per_year / 4,
    )
}

/// The rank's choice as a piece of the group, read from the proposer
/// that answered, its decision and what the mind does now.
fn chosen(
    world: &World,
    rules: &Content,
    food: &Food,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    (step, decision): (Step, Option<&Decision>),
) -> Option<Piece> {
    let here = body.pos();
    let target = match decision.map(|d| &d.intention) {
        Some(Intention::MoveTo { target, .. }) => *target,
        _ => here,
    };
    let plain = |kind, kj| Piece {
        key: Key { kind, at: target },
        minutes: 0,
        stop: 0,
        kj,
        done: 0,
        doubt: 0,
    };
    match step {
        Step::Thirst => Some(plain(Kind::Drink, 0)),
        Step::EatCarried => Some(plain(Kind::EatCarried, carried_kj(world, rules, id))),
        Step::EatAtHearth => Some(plain(Kind::EatHearth, mind.home_seen.0)),
        Step::Hunger | Step::GatherStore => {
            let store = step == Step::GatherStore;
            let want = want_kj(rules, body, store, mind.home_seen);
            match mind.doing {
                Doing::ToGather(aim) | Doing::Gathering(aim) => {
                    let kind = food.kinds.get(usize::from(aim.kind))?;
                    let mut p = gather(rules, mind, (kind, None), (aim.at.tile(), store, want));
                    p.doubt = place_doubt(world, rules, mind, p.key.at);
                    Some(p)
                }
                Doing::ToEat(_, at) => Some(Piece {
                    key: Key {
                        kind: Kind::Eat,
                        at,
                    },
                    ..plain(Kind::Eat, u64::MAX)
                }),
                _ if matches!(decision.map(|d| &d.intention), Some(Intention::Eat { .. })) => {
                    Some(plain(Kind::EatCarried, carried_kj(world, rules, id)))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

impl Laws {
    fn of(world: &World, rules: &Content, body: &Body, mind: &Mind) -> Self {
        let need = need_kj_per_day(rules, body).max(1);
        let season = world.time().season;
        let light_min =
            (1_440 * u64::from(rules.needs.night_from_percent.get(season)) / 100).max(1);
        let walk = mind.walk(rules);
        let n = &rules.needs;
        let per_day = |p: u32, percent: u32| i64::from(p) * i64::from(percent) * 10 / 1_440;
        Laws {
            need,
            minute: i64::try_from(walk.day_worth * 1000 / light_min).unwrap_or(i64::MAX),
            need_percent: i64::from(n.worth.need_percent),
            loss_percent: i64::from(n.moving.loss_percent),
            thirst_rate: per_day(n.thirst_per_day, n.thirst_heat_percent.get(season)),
            hunger_rate: per_day(n.hunger_per_day, 100),
            thirst_per_day: i64::from(n.thirst_per_day.max(1)),
            kj_per_point: i64::from(n.kj_per_hunger_point.max(1)),
            kilotile: i64::try_from(walk.kilotile).unwrap_or(i64::MAX),
            detour: i64::try_from(mind.carte.detour_permille()).unwrap_or(1000),
            light_min: mind.light_umin / 1_000_000,
        }
    }

    /// `m` minutes pass: each need it does not serve rises and weighs by
    /// its own curve, the two summed.
    fn pass(&self, s: &mut State, m: u64) {
        if m == 0 {
            return;
        }
        let mi = i64::try_from(m).unwrap_or(i64::MAX);
        let thirst_mid = (s.thirst + self.thirst_rate * mi / 2).min(100_000);
        let urgency_mid = s.urgency + mi * 1_000_000 / 1_440 / 2;
        // Thirst: D61's rest law; a minute weighs its level × need_percent.
        let thirst = i128::from(mi)
            * i128::from(self.minute)
            * i128::from(self.need_percent)
            * i128::from(thirst_mid)
            / 10_000_000;
        // Hunger: N9's urgency, in per mille of a day of need.
        let hunger =
            i128::from(mi) * i128::from(self.minute) * i128::from(urgency_mid.max(0)) / 1_000_000;
        s.value -= i64::try_from(thirst + hunger).unwrap_or(i64::MAX);
        s.thirst = (s.thirst + self.thirst_rate * mi).min(100_000);
        s.hunger = (s.hunger + self.hunger_rate * mi).min(100_000);
        s.urgency += mi * 1_000_000 / 1_440;
        s.min += m;
    }

    /// It walks to `to`: the straight line times its learnt detour, at its
    /// pace, its energy as it felt it.
    fn walk(&self, world: &World, rules: &Content, body: &Body, s: &mut State, to: Pos) {
        let straight = u64::try_from(far(s.pos, to).isqrt()).unwrap_or(0);
        let tiles = straight * u64::try_from(self.detour).unwrap_or(1000) / 1000;
        if tiles == 0 {
            return;
        }
        let m = worth::walk_minutes(world, rules, body, tiles);
        self.pass(s, m);
        s.value -= i64::try_from(tiles).unwrap_or(i64::MAX) * self.kilotile;
        s.pos = to;
    }

    /// It eats `kj` at most: what its appetite takes.
    fn eat(&self, s: &mut State, kj: u64, chance: i64) -> u64 {
        let appetite = u64::try_from(s.hunger.max(0) * self.kj_per_point / 1000).unwrap_or(0);
        let eaten = kj.min(appetite);
        let permille = i64::try_from(eaten * 1_000_000 / self.need).unwrap_or(i64::MAX);
        let relieved = eaten.min(s.hunger_owed);
        s.hunger_owed -= relieved;
        s.value +=
            i64::try_from(relieved * 1_000_000 / self.need).unwrap_or(i64::MAX) * chance / 100;
        s.hunger -= i64::try_from(eaten).unwrap_or(0) * 1000 / self.kj_per_point;
        s.urgency = (s.urgency - permille).max(0);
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
        self.walk(world, rules, body, s, p.key.at);
        let chance = 100 - i64::from(p.doubt) / 2;
        let minutes = match part {
            Part::Whole | Part::Again => p.minutes,
            Part::ToStop => p.stop,
            Part::Rest => p.minutes.saturating_sub(p.stop),
        };
        match p.key.kind {
            Kind::Drink => {
                s.value += s.thirst_owed * 1000 / self.thirst_per_day * chance / 100;
                s.thirst_owed = 0;
                s.thirst = 0;
            }
            Kind::EatCarried => {
                let eaten = self.eat(s, s.carried, chance);
                s.carried -= eaten;
            }
            Kind::EatHearth => {
                let eaten = self.eat(s, s.share, chance);
                s.share -= eaten;
            }
            Kind::Eat if p.kj == u64::MAX => {
                self.eat(s, u64::MAX, chance);
            }
            Kind::Eat => {
                let minutes = minutes.min(self.light_min.saturating_sub(s.min));
                self.pass(s, minutes);
                self.eat(s, p.kj * minutes / 60, chance);
            }
            Kind::Store => {
                let minutes = minutes.min(self.light_min.saturating_sub(s.min));
                self.pass(s, minutes);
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
                self.pass(s, m);
                // No worth of the gesture is kept: its time, at its usual
                // rate (a simplification, named).
                if part != Part::ToStop || p.stop == p.minutes {
                    s.value += i64::try_from(p.minutes + p.done).unwrap_or(0) * self.minute;
                }
            }
            Kind::Endure => {}
        }
    }

    /// To the horizon: the rest at its usual rate, its needs still rising.
    fn tail(&self, s: &mut State, horizon: u64) {
        let m = horizon.saturating_sub(s.min);
        self.pass(s, m);
        s.value += i64::try_from(m).unwrap_or(0) * self.minute;
    }
}

/// The best rival by its bound among what the head holds without looking:
/// its nearest water where its thirst ceased, what it carries, its
/// hearth's share. Only when the rank went on.
fn bound_rival(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    laws: &Laws,
) -> Option<Piece> {
    let c = body.condition();
    let here = body.pos();
    let walk_cost = |to: Pos| far(here, to).isqrt() * laws.detour / 1000 * laws.kilotile;
    let mut best: Option<(i64, Piece)> = None;
    let mut offer = |bound: i64, p: Piece| {
        if bound > 0 && best.is_none_or(|(b, _)| bound > b) {
            best = Some((bound, p));
        }
    };
    let plain = |kind, at, kj| Piece {
        key: Key { kind, at },
        minutes: 0,
        stop: 0,
        kj,
        done: 0,
        doubt: 0,
    };
    if c.thirst.points() > 0
        && let Some(q) = mind
            .water_memory()
            .iter()
            .min_by_key(|q| (far(here, q.place.stand), q.place.stand))
    {
        let at = q.place.stand;
        let bound = i64::from(c.thirst.points()) * 1_000_000 / laws.thirst_per_day - walk_cost(at);
        offer(bound, plain(Kind::Drink, at, 0));
    }
    let appetite = u64::from(c.hunger.points()) * u64::try_from(laws.kj_per_point).unwrap_or(0);
    let eat_bound = |kj: u64| i64::try_from(kj.min(appetite) * 1_000_000 / laws.need).unwrap_or(0);
    let carried = carried_kj(world, rules, id);
    if carried > 0 {
        offer(eat_bound(carried), plain(Kind::EatCarried, here, carried));
    }
    let home = mind.ways.home;
    if mind.home_seen.0 > 0 {
        offer(
            eat_bound(mind.home_seen.0) - walk_cost(home),
            plain(Kind::EatHearth, home, mind.home_seen.0),
        );
    }
    best.map(|(_, p)| p)
}

/// A sequence: its moment and its steps.
struct Sequence {
    moment: Moment,
    steps: [(Option<Piece>, Part); 3],
    lets_h_go: bool,
}

/// The shadow at `id`'s thought: what it would have chosen, beside the
/// rank (`step`, `decision`), from what it held before (`held`).
#[allow(
    clippy::too_many_lines,
    reason = "the sequences formed, projected and compared, top to bottom"
)]
pub(super) fn weigh(
    world: &World,
    rules: &Content,
    food: &Food,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    (before, step, decision): (Held, Option<Step>, Option<&Decision>),
) -> Shadowed {
    let paths = mind.carte.cost.paths.get();
    let Some(step) = step else {
        return Shadowed::Outside;
    };
    let hold = before.piece;
    let picked = if step == Step::Continue {
        None
    } else {
        match chosen(world, rules, food, (id, body), mind, (step, decision)) {
            Some(p) => Some(p),
            None => return Shadowed::Outside,
        }
    };
    if hold.is_none() && picked.is_none() {
        return Shadowed::Outside;
    }
    let laws = Laws::of(world, rules, body, mind);
    // The rank's first; the rival.
    let (rank, rival) = match (picked, hold) {
        (Some(p), Some(hold)) if p.key == hold.key => {
            (hold.key, bound_rival(world, rules, (id, body), mind, &laws))
        }
        (Some(p), _) => (p.key, Some(p)),
        (None, Some(hold)) => (hold.key, bound_rival(world, rules, (id, body), mind, &laws)),
        (None, None) => return Shadowed::Outside,
    };
    let rival = rival.filter(|rival| hold.is_none_or(|hold| hold.key != rival.key));
    choose(
        world,
        rules,
        (id, body),
        mind,
        (laws, hold, rival),
        (rank, step, paths),
    )
}

/// The sequences of `hold` (what it held), `rival` and enduring, formed,
/// projected and compared; `rank` what the rank did first.
#[allow(
    clippy::too_many_lines,
    reason = "the sequences formed, projected and compared, top to bottom"
)]
fn choose(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    (laws, hold, rival): (Laws, Option<Piece>, Option<Piece>),
    (rank, step, paths): (Key, Step, u64),
) -> Shadowed {
    let c = body.condition();
    let start = State {
        min: 0,
        pos: body.pos(),
        thirst: i64::from(c.thirst.points()) * 1000,
        hunger: i64::from(c.hunger.points()) * 1000,
        urgency: urgency(world, rules, id) * 1000,
        carried: carried_kj(world, rules, id),
        share: mind.home_seen.0,
        store_left: mind.home_seen.1,
        thirst_owed: i64::from(c.thirst.points()) * 1000,
        hunger_owed: u64::from(c.hunger.points()) * u64::from(rules.needs.kj_per_hunger_point),
        value: 0,
    };
    let here = body.pos();
    let endure = Piece {
        key: Key {
            kind: Kind::Endure,
            at: here,
        },
        minutes: 0,
        stop: 0,
        kj: 0,
        done: 0,
        doubt: 0,
    };
    let mut seqs: Vec<Sequence> = Vec::with_capacity(6);
    let seq = |moment, steps, lets_h_go| Sequence {
        moment,
        steps,
        lets_h_go,
    };
    match (hold, rival) {
        (Some(hold), Some(rival)) => {
            seqs.push(seq(
                Moment::Continue,
                [
                    (Some(hold), Part::Whole),
                    (Some(rival), Part::Whole),
                    (None, Part::Whole),
                ],
                false,
            ));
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
            // R first: on the way when it lies nearer H's goal than where
            // it stands, else set aside.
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
                [
                    (Some(rival), Part::Whole),
                    (Some(hold), back),
                    (None, Part::Whole),
                ],
                false,
            ));
            seqs.push(seq(
                Moment::Replace,
                [
                    (Some(rival), Part::Whole),
                    (None, Part::Whole),
                    (None, Part::Whole),
                ],
                true,
            ));
            seqs.push(seq(
                Moment::Endure,
                [
                    (Some(endure), Part::Whole),
                    (None, Part::Whole),
                    (None, Part::Whole),
                ],
                true,
            ));
        }
        (Some(hold), None) => {
            seqs.push(seq(
                Moment::Continue,
                [
                    (Some(hold), Part::Whole),
                    (None, Part::Whole),
                    (None, Part::Whole),
                ],
                false,
            ));
            seqs.push(seq(
                Moment::Endure,
                [
                    (Some(endure), Part::Whole),
                    (None, Part::Whole),
                    (None, Part::Whole),
                ],
                true,
            ));
        }
        (None, Some(rival)) => {
            seqs.push(seq(
                Moment::Take,
                [
                    (Some(rival), Part::Whole),
                    (None, Part::Whole),
                    (None, Part::Whole),
                ],
                false,
            ));
            seqs.push(seq(
                Moment::Endure,
                [
                    (Some(endure), Part::Whole),
                    (None, Part::Whole),
                    (None, Part::Whole),
                ],
                false,
            ));
        }
        (None, None) => return Shadowed::Outside,
    }
    let ctx = (world, rules, body);
    // Each projected to its end; then all to the longest's.
    let mut ends: Vec<State> = seqs
        .iter()
        .map(|q| {
            let mut s = start;
            for (p, part) in q.steps {
                if let Some(p) = p {
                    laws.piece(ctx, &mut s, &p, part);
                }
            }
            s
        })
        .collect();
    let horizon = ends.iter().map(|s| s.min).max().unwrap_or(0);
    // Enduring is doing nothing to the horizon: its needs rise, it gains
    // nothing (the usual rate is what a day of doing brings, not of
    // waiting). The others count the rest at their usual rate.
    for (q, s) in seqs.iter().zip(&mut ends) {
        if q.moment == Moment::Endure {
            let m = horizon.saturating_sub(s.min);
            laws.pass(s, m);
        } else {
            laws.tail(s, horizon);
        }
    }
    // What H still promises of net, at its chance: lost twice when let go.
    let held_loss = hold.map_or(0, |hold| {
        let mut s = start;
        laws.piece(ctx, &mut s, &hold, Part::Whole);
        let net = s.value.max(0) * (100 - i64::from(hold.doubt) / 2) / 100;
        let cut = if hold.key.kind == Kind::Gesture {
            i64::try_from(hold.done).unwrap_or(0) * laws.minute
        } else {
            0
        };
        (net + cut) * laws.loss_percent / 100
    });
    let gesture_again = hold
        .filter(|hold| hold.key.kind == Kind::Gesture)
        .map_or(0, |hold| {
            i64::try_from(hold.done).unwrap_or(0) * laws.minute * laws.loss_percent / 100
        });
    let values = |with_loss: bool| -> Vec<i64> {
        seqs.iter()
            .zip(&ends)
            .map(|(q, s)| {
                let taken = if !with_loss {
                    0
                } else if q.lets_h_go {
                    held_loss
                } else if matches!(q.moment, Moment::SetAside | Moment::OnTheWay) {
                    gesture_again
                } else {
                    0
                };
                s.value - taken
            })
            .collect()
    };
    let doubt_of = |q: &Sequence| q.steps[0].0.map_or(0, |p| i64::from(p.doubt));
    let pick = |v: &[i64]| -> (usize, i64) {
        let best = (0..v.len())
            .max_by_key(|&i| (v[i], usize::MAX - i))
            .unwrap_or(0);
        if seqs[0].moment != Moment::Continue || best == 0 {
            return (best, 0);
        }
        // To change, beat going on by more than the doubt of the two.
        let margin =
            (v[0].abs() * doubt_of(&seqs[0]) + v[best].abs() * doubt_of(&seqs[best])) / 200;
        if v[best] - v[0] > margin {
            (best, v[best] - v[0] - margin)
        } else {
            (0, 0)
        }
    };
    let with = values(true);
    let (win, above) = pick(&with);
    let (win_free, _) = pick(&values(false));
    let q = &seqs[win];
    let moment = q.moment;
    let first = q.steps[0].0.map_or(endure.key, |p| p.key);
    let idea = (hold.is_some() && rival.is_some()).then_some(match moment {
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
    // Frozen: enduring wins over a rival that answers a need it feels
    // (water for its thirst, food for its hunger).
    let answers = rival.is_some_and(|r| match r.key.kind {
        Kind::Drink => c.thirst.points() > 0,
        Kind::Eat | Kind::EatCarried | Kind::EatHearth => c.hunger.points() > 0,
        _ => false,
    });
    Shadowed::Weighed(Shade {
        step: step.name(),
        rank,
        first,
        moment,
        idea,
        finish_minutes: if moment == Moment::FinishFirst {
            hold.map_or(0, |hold| hold.stop)
        } else {
            0
        },
        above_margin: above,
        stubborn: moment == Moment::Continue && seqs[win_free].moment != Moment::Continue,
        frozen: moment == Moment::Endure && answers,
        cut_nothing: moment == Moment::Endure && hold.is_some(),
        resume_after,
        sequences: u8::try_from(seqs.len()).unwrap_or(u8::MAX),
        paths: mind.carte.cost.paths.get() - paths,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crops::tests::{calendar, content};
    use crate::{Gauge, Pos};

    /// A grown body at a camp of the valley, its mind adopted there; its
    /// thirst at `thirst`, its hunger at nothing.
    fn one(thirst: u32) -> (World, Content, super::super::Brains, BodyId) {
        let mut rules = content();
        rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
        let mut world = World::with_valley(calendar(), &rules, 256);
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
        (world, rules, brains, id)
    }

    /// Gathering for its store here, two hours of it left at a plant
    /// giving 600 kJ an hour; what it wants of its store, all of it.
    fn gathering(at: Pos) -> Held {
        Held {
            piece: Some(Piece {
                key: Key {
                    kind: Kind::Store,
                    at,
                },
                minutes: 120,
                stop: 120,
                kj: 600,
                done: 0,
                doubt: 0,
            }),
        }
    }

    fn shade_of(
        world: &World,
        rules: &Content,
        brains: &mut super::super::Brains,
        id: BodyId,
        water: Pos,
    ) -> Shade {
        let mind = brains.minds.get_mut(&id).expect("its mind");
        mind.home_seen = (0, 10_000);
        let body = world.body(id).expect("its body");
        let here = body.pos();
        let decision = Decision {
            intention: Intention::MoveTo {
                body: id,
                target: water,
            },
            why: super::super::Why::Thirst,
        };
        let food = Food::default();
        match weigh(
            world,
            rules,
            &food,
            (id, body),
            mind,
            (gathering(here), Some(Step::Thirst), Some(&decision)),
        ) {
            Shadowed::Weighed(shade) => shade,
            other => panic!("weighed: {other:?}"),
        }
    }

    #[test]
    fn a_thirsty_gatherer_by_the_water_drinks_first_and_its_gathering_waits() {
        // Thirst at 70, the water three tiles away: two hours more of
        // thirst cost more than the walk there and back. The rival is
        // taken now, the gathering set aside, never let go.
        let (world, rules, mut brains, id) = one(70);
        let here = world.bodies[0].pos();
        let shade = shade_of(
            &world,
            &rules,
            &mut brains,
            id,
            Pos::new(here.x + 3, here.y),
        );
        assert_eq!(shade.rank.kind, Kind::Drink);
        assert!(
            matches!(shade.moment, Moment::SetAside | Moment::OnTheWay),
            "{shade:?}"
        );
        assert_eq!(shade.idea, Some(Idea::Now));
        assert_eq!(shade.first, shade.rank, "as the rank");
        assert!(shade.resume_after.is_some());
        assert_eq!(shade.paths, 0, "no way searched");
        assert_eq!(shade.sequences, 4);
    }

    #[test]
    fn a_gatherer_barely_thirsty_goes_on_and_keeps_the_water_for_after() {
        // Thirst at 5, the water far: going on, and the water after. The
        // rank's thirst would have cut the gathering: the shadow would have
        // chosen otherwise, and the idea is kept for later.
        let (world, rules, mut brains, id) = one(5);
        let here = world.bodies[0].pos();
        let shade = shade_of(
            &world,
            &rules,
            &mut brains,
            id,
            Pos::new(here.x + 60, here.y),
        );
        assert_eq!(shade.moment, Moment::Continue, "{shade:?}");
        assert_eq!(shade.idea, Some(Idea::Later));
        assert_ne!(shade.first, shade.rank, "otherwise than the rank");
        assert!(!shade.frozen && !shade.cut_nothing);
    }

    #[test]
    fn with_nothing_held_a_gathering_is_taken_rather_than_endured() {
        // Enduring gains nothing to the horizon while its needs rise: an
        // hour of gathering for its store is worth more.
        let (world, rules, mut brains, id) = one(0);
        let mind = brains.minds.get_mut(&id).expect("its mind");
        mind.home_seen = (0, 10_000);
        let body = world.body(id).expect("its body");
        let here = body.pos();
        let r = Piece {
            key: Key {
                kind: Kind::Store,
                at: Pos::new(here.x + 2, here.y),
            },
            minutes: 60,
            stop: 60,
            kj: 600,
            done: 0,
            doubt: 0,
        };
        let laws = Laws::of(&world, &rules, body, mind);
        let shade = match choose(
            &world,
            &rules,
            (id, body),
            mind,
            (laws, None, Some(r)),
            (r.key, Step::GatherStore, 0),
        ) {
            Shadowed::Weighed(shade) => shade,
            other => panic!("weighed: {other:?}"),
        };
        assert_eq!(shade.moment, Moment::Take, "{shade:?}");
        assert!(!shade.frozen);
    }
    /// The shade of `choose` for what it held and one rival, the rank's
    /// step given.
    fn chosen_shade(
        world: &World,
        rules: &Content,
        brains: &mut super::super::Brains,
        id: BodyId,
        (hold, rival, step): (Option<Piece>, Piece, Step),
    ) -> Shade {
        let mind = brains.minds.get_mut(&id).expect("its mind");
        mind.home_seen = (0, 10_000);
        let body = world.body(id).expect("its body");
        let laws = Laws::of(world, rules, body, mind);
        match choose(
            world,
            rules,
            (id, body),
            mind,
            (laws, hold, Some(rival)),
            (rival.key, step, 0),
        ) {
            Shadowed::Weighed(shade) => shade,
            other => panic!("weighed: {other:?}"),
        }
    }

    #[test]
    fn going_on_won_by_the_double_loss_alone_is_stubbornness() {
        // Barely thirsty, the water a step away, two hours of gathering
        // held: drinking first would win without the double loss of the
        // gathering's delay; with it, going on wins.
        let (world, rules, mut brains, id) = one(2);
        let here = world.bodies[0].pos();
        let held = gathering(here).piece;
        let water = Piece {
            key: Key {
                kind: Kind::Drink,
                at: Pos::new(here.x + 1, here.y),
            },
            minutes: 2,
            stop: 2,
            kj: 0,
            done: 0,
            doubt: 0,
        };
        let shade = chosen_shade(&world, &rules, &mut brains, id, (held, water, Step::Thirst));
        assert_eq!(shade.moment, Moment::Continue, "{shade:?}");
        assert!(shade.stubborn, "{shade:?}");
        assert!(!shade.frozen && !shade.cut_nothing);
    }

    #[test]
    fn enduring_over_a_rival_for_a_felt_need_is_frozen() {
        // Hungry, nothing held, the only food it knows a plant three
        // kilometres off giving next to nothing: the walk costs more than
        // it brings, it endures. Its hunger felt and the rival food: the
        // shade says frozen, a fair choice here (no rival worth the way).
        let (mut world, rules, mut brains, id) = one(0);
        world.bodies[0].condition.hunger = Gauge::at(10);
        let here = world.bodies[0].pos();
        let plant = Piece {
            key: Key {
                kind: Kind::Eat,
                at: Pos::new(here.x + 3000, here.y),
            },
            minutes: 20,
            stop: 20,
            kj: 0,
            done: 0,
            doubt: 0,
        };
        let shade = chosen_shade(&world, &rules, &mut brains, id, (None, plant, Step::Hunger));
        assert_eq!(shade.moment, Moment::Endure, "{shade:?}");
        assert!(shade.frozen, "{shade:?}");
        assert!(!shade.cut_nothing, "nothing held");
    }
}
