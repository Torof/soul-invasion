//! The coming journées as moments (D76 amended, 28 December 2026; the
//! model
//! `content/ai-reserve/review/plan/cerveau/modele-prevoir-et-garder-2026-12-25.md`,
//! its § 2 and its steps 1 and 3; the project lead, 25 December 2026:
//! « un ratio entre la connaissance du besoin du stock et combien le
//! stock que j'ai va durer, sans oublier le pourrissement »).
//!
//! **Read by the weighing in one place** (step 3, 28 December 2026): the
//! moments at a list's end (`super::far`) take the journées to come from
//! `ahead`: what each asks and its next answer's price. The outing and
//! the counts below stay a measure, read by no choice: the weighing
//! prices a list's walks and effort itself. A guard test fails if a file
//! of the weighing names this module anywhere else.
//!
//! **The law.** A head lived a need every journée it lived: each journée
//! to come is a moment as a far moment is (`super::far`), nearer and
//! sure. It holds four things: in how many journées; what it asks (what
//! the head believes it and those its hand feeds eat in a journée, the
//! far moment's own reading); and what it costs with nothing made ready,
//! **the lesser of two**: the need itself gone unanswered, or its next
//! answer made on that journée. What is left that will still be good then
//! is worth, at each moment, the share of the moment it relieves times
//! that cost, faded by the person's patience as a far moment is. What
//! relieved one moment relieves no other: the nearest first, and of two
//! things left the one believed to end sooner first. A moment already
//! relieved whole is worth nothing more.
//!
//! **The next answer's price** is the reading of a point
//! (`super::dwell`) made from where it sleeps, with the spots its
//! memory keeps today (`super::asks::spots`) that it believes will still
//! answer on that journée: what a journée's asking costs from there, walks
//! and effort, the share the light leaves unanswered costing the need
//! itself. A spot still answers on a journée while the head believes its
//! crop bears: as long as its last crop bore as it lived it
//! (`super::Seasons::bears_for`); one it never lived to its end it
//! believes as it last saw it. With no spot left on a journée there is no
//! next answer: the moment costs the need itself.
//!
//! **A thing made ready for later costs an outing** (amended 28 December
//! 2026, the lot after the first measure: priced at the hands, with no
//! walk and no load, an hour of a food that keeps was worth more than it
//! cost whatever was laid). What its hands could leave today is what one
//! visit to a spot its memory keeps brings: the load its arms take there,
//! an hour of the plant at most (`super::load`, the daily choice's own,
//! as `super::asks::spots` reads it), at the cost of that visit, the walk
//! there and back and the effort at the spot (`super::dwell::visit`). It
//! is **the very reading that prices the next answer** on a later
//! journée: the outing today and the answer then are one price. Of
//! several spots giving one food, the cheapest for what it gives, as the
//! reading of a point takes its best answer.
//!
//! **How far it reads**: as far as anything left, or anything an outing
//! would leave, is believed to keep; past that nothing left relieves
//! anything and there is nothing to read.
//!
//! **No number of ours.** Every quantity is one the brain already holds:
//! its usual day's eating and its mouths' (`super::eaten::asks`), what
//! each food keeps ([`super::store::Stores::keep`]), what it laid as it
//! knows it (`super::pooling::laid_lots`), what it carries, its
//! patience (`super::Mind::half_days`), the walk as it learnt it
//! (`super::asks::walk`).
//!
//! Simplifications, named: a journée that falls within a far moment held
//! is counted here as any other (« a need is counted once » is the lot
//! that lets a weighing read this); the head foresees no crop coming on
//! (nothing it holds says when one comes: the period, in shadow, its own
//! lot); what tonight still asks is eaten first from what is left and is
//! given no worth here (the weighing's own, until « tonight » is the
//! nearest moment); journée by journée, never by doubling lengths. Of
//! the outing (the main session's rulings, 28 December 2026, not the
//! project lead's): the fatigue its hands feel is not in its cost (the
//! reading of a point holds the effort's energy and the walk's
//! tiredness only); its arms are read empty, a hollow carried and the
//! food already in them not counted; the walk home is paid whole a
//! visit, not by the share of the arms the load fills; the light left
//! today is not read.

use std::collections::BTreeMap;

use super::{Mind, asks, dwell, pooling, season_days, today_u32};
use crate::content::Content;
use crate::{Body, World};

/// One moment to come as the head holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Moment {
    /// What it asks, kJ.
    need_kj: u64,
    /// What it costs with nothing made ready, per mille of the need
    /// itself: its next answer's price, at most the whole.
    price: u64,
    /// What its distance leaves of it, per mille (its patience).
    fade: u64,
}

/// A thing left: its kilojoules, and the last journée to come it is
/// believed still good at (0: tonight only).
type Lot = (u64, u32);

/// The moments to come of one head, tonight first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Coming {
    moments: Vec<Moment>,
}

impl Coming {
    /// What `lots` relieve of each moment, kJ (the module's law: the
    /// nearest moment first, the lot ending soonest first, once).
    fn relieved(&self, lots: &[Lot]) -> Vec<u64> {
        let mut left: Vec<(u32, u64)> = lots.iter().map(|&(kj, last)| (last, kj)).collect();
        left.sort_unstable();
        let mut from = 0;
        self.moments
            .iter()
            .zip(0_u32..)
            .map(|(m, d)| {
                while left.get(from).is_some_and(|l| l.0 < d) {
                    from += 1;
                }
                let mut lacks = m.need_kj;
                for lot in &mut left[from..] {
                    let takes = lot.1.min(lacks);
                    lot.1 -= takes;
                    lacks -= takes;
                    if lacks == 0 {
                        break;
                    }
                }
                m.need_kj - lacks
            })
            .collect()
    }

    /// What `relieved` is worth over the journées to come, in millionths
    /// of a day of `need` kJ: tonight apart (the weighing's own).
    fn worth(&self, need: u64, relieved: &[u64]) -> u64 {
        let need = u128::from(need.max(1));
        let sum: u128 = self
            .moments
            .iter()
            .zip(relieved)
            .skip(1)
            .map(|(m, &kj)| {
                u128::from(kj) * 1_000_000 / need * u128::from(m.price) / 1000 * u128::from(m.fade)
                    / 1000
            })
            .sum();
        u64::try_from(sum).unwrap_or(u64::MAX)
    }
}

/// What a journée's asking of `asks` per mille of a day of need costs
/// from `home` with the spots `answers`, per mille of the need itself
/// (the module's text): 1000, the need itself.
fn price(
    home: crate::Pos,
    asks_permille: u64,
    answers: Vec<dwell::Answer>,
    land: &Land<'_>,
) -> u64 {
    if asks_permille == 0 || answers.is_empty() {
        return 1000;
    }
    let asked = [
        land.water.clone(),
        dwell::Asked {
            asks: asks_permille,
            worth: i64::try_from(asks_permille).unwrap_or(i64::MAX),
            answers,
        },
    ];
    let got = dwell::read(home, &asked, &land.ground)[1];
    let unanswered = asks_permille * (1000 - got.served.min(1000)) / 1000;
    let cost = u64::try_from(got.cost).unwrap_or(0) + unanswered;
    (cost * 1000 / asks_permille).min(1000)
}

/// All a price reads ([`price`]): where from, what is asked, the spots
/// that answer, the drink beside, the light, and what its walks read.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Priced {
    home: crate::Pos,
    asks_permille: u64,
    answers: Vec<dwell::Answer>,
    water: dwell::Asked,
    light: u64,
    walks: asks::WalkReads,
}

/// What [`price`] answered the last times it was asked, by all it read
/// (the lightening pass, 28 December 2026: a head's moments are read
/// again at each of its thoughts and at each step of a load, and the
/// same journées were priced again from the same point with the same
/// spots and the same walks; on seed 611 over 32 journées, a twentieth
/// of the run). A cache: two minds are the same whatever they keep here.
#[derive(Debug, Clone, Default)]
pub(super) struct Prices(std::cell::RefCell<Vec<(Priced, u64)>>);

/// The answers [`Prices`] keeps, the oldest dropped first (« réglé »).
const PRICES_KEPT: usize = 16;

impl PartialEq for Prices {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Prices {}

impl Prices {
    /// [`price`] of `asked` on `land`, kept: worked out only for what
    /// was not asked before.
    fn of(&self, asked: Priced, land: &Land<'_>) -> u64 {
        let fresh = |a: &Priced| price(a.home, a.asks_permille, a.answers.clone(), land);
        let mut kept = self.0.borrow_mut();
        if let Some((_, known)) = kept.iter().find(|(a, _)| *a == asked) {
            debug_assert_eq!(*known, fresh(&asked), "a price kept is the price");
            return *known;
        }
        let found = fresh(&asked);
        if kept.len() >= PRICES_KEPT {
            kept.remove(0);
        }
        kept.push((asked, found));
        found
    }
}

/// The land as the reading of a point is handed it, and the drink a
/// journée asks beside.
struct Land<'a> {
    ground: dwell::Ground<'a>,
    water: dwell::Asked,
}

/// A walk's two ends.
type Leg = (i32, i32, i32, i32);

/// The walks of one head from point to point, each read once
/// (`super::asks::walk`).
struct Walks<'a> {
    world: &'a World,
    rules: &'a Content,
    mind: &'a Mind,
    known: std::cell::RefCell<BTreeMap<Leg, (u64, i64)>>,
}

impl<'a> Walks<'a> {
    fn new(world: &'a World, rules: &'a Content, mind: &'a Mind) -> Self {
        Walks {
            world,
            rules,
            mind,
            known: std::cell::RefCell::default(),
        }
    }

    /// The walk one way from `a` to `b`: its minutes and its cost.
    fn walk(&self, a: crate::Pos, b: crate::Pos) -> (u64, i64) {
        *self
            .known
            .borrow_mut()
            .entry((a.x, a.y, b.x, b.y))
            .or_insert_with(|| asks::walk(self.world, self.rules, self.mind, (a, b)))
    }
}

/// What an outing of its hands would leave of one food, as it believes
/// it (the module's text).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Outing {
    /// The food, its place in the content.
    food: u16,
    /// The load one visit brings, kJ.
    kj: u64,
    /// The journées it believes it keeps.
    keeps: u32,
    /// What the visit costs, in millionths of a day of need: the walk
    /// there and back and the effort at the spot.
    cost: u64,
}

/// A spot as an outing is read from it: the food it gives and the
/// journées that food keeps, the spot, and what the walk to it costs one
/// way, per mille of a day of need.
type Visit = ((u16, u32), dwell::Answer, i64);

/// The outing for each food of `visits`, for a body needing `need_kj` a
/// journée: the visit that costs the least for what it gives (the
/// module's text), of two as cheap the one the reading of a point takes.
fn cheapest(visits: impl IntoIterator<Item = Visit>, need_kj: u64) -> Vec<Outing> {
    let mut by: BTreeMap<u16, ((u128, i32, i32), Outing)> = BTreeMap::new();
    for ((food, keeps), spot, walk) in visits {
        let kj = spot.gives * need_kj / 1000;
        if keeps == 0 || kj == 0 {
            continue;
        }
        let cost = u64::try_from(dwell::visit(walk, &spot)).unwrap_or(0);
        let key = (
            u128::from(cost) * 1_000_000 / u128::from(spot.gives),
            spot.at.y,
            spot.at.x,
        );
        let outing = Outing {
            food,
            kj,
            keeps,
            cost,
        };
        match by.get_mut(&food) {
            Some(held) if held.0 <= key => {}
            Some(held) => *held = (key, outing),
            None => {
                by.insert(food, (key, outing));
            }
        }
    }
    by.into_values().map(|(_, outing)| outing).collect()
}

/// The outings its hands could make now: for each food a spot of `spots`
/// gives, that it believes keeps a journée at least, its cheapest visit.
fn outings(
    rules: &Content,
    (body, mind): (&Body, &Mind),
    spots: &[(u16, dwell::Answer)],
    walks: &Walks<'_>,
) -> Vec<Outing> {
    let visits = spots.iter().filter_map(|&(kind, spot)| {
        let food = super::store::crop_food(rules, mind.seasons.now(kind)?.crop)?;
        let keeps = mind.stores.keep(food)?.days;
        (keeps > 0).then(|| {
            let walk = walks.walk(mind.ways.home, spot.at).1;
            ((food, keeps), spot, walk)
        })
    });
    cheapest(visits, super::need_kj_per_day(rules, body))
}

/// What `mind` laid as it knows it from `here`, or with `arms` what it
/// carries, as lots: each with the last journée to come it believes it
/// good at.
fn lots(world: &World, rules: &Content, (here, mind): (crate::Pos, &Mind), arms: bool) -> Vec<Lot> {
    let per_day = world.calendar().ticks_per_day().max(1);
    let (now, today) = (world.tick().0, u64::from(today_u32(world)));
    let lot = |kj: u64, ends: u64| {
        (kj > 0 && ends >= now).then(|| {
            let last = (ends / per_day).saturating_sub(today);
            (kj, u32::try_from(last).unwrap_or(u32::MAX))
        })
    };
    // Its heaps are read only when asked for (the lightening pass, 28
    // December 2026: read and thrown away for what it carries).
    let laid = if arms {
        Vec::new()
    } else {
        pooling::laid_lots(world, rules, here, mind)
    };
    let laid = laid.into_iter().filter_map(|(kj, ends)| lot(kj, ends));
    let carried = mind.arms.items.iter().filter(|_| arms).filter_map(|c| {
        let food = c.food?;
        let days = u64::from(mind.stores.keep(food)?.days);
        lot(
            mind.stores.kj_of(food, u64::from(c.grams)),
            c.made.0.saturating_add(days.saturating_mul(per_day)),
        )
    });
    laid.chain(carried).collect()
}

/// The moments to come of `mind`, read as far as `far` journées: tonight,
/// then each journée (the module's law), with what a journée asks, kJ.
/// `known`: the spots that answer today, and its walks.
fn read(
    (world, rules): (&World, &Content),
    (body, mind): (&Body, &Mind),
    far: u32,
    known: (&[(u16, dwell::Answer)], &Walks<'_>),
) -> (Coming, u64) {
    let today = today_u32(world);
    let own = mind.stores.need_kj();
    let (whole, tonight) = super::eaten::asks(world, rules, body, mind);
    let eats = own + whole;
    let mut moments = vec![Moment {
        need_kj: own.saturating_sub(mind.stores.eaten_today()) + tonight,
        price: 0,
        fade: 0,
    }];
    if eats == 0 || far == 0 {
        return (Coming { moments }, eats);
    }
    // The spots that answer today, each with the journées its head
    // believes its kind bears still (none believed: no end).
    let spots: Vec<(u32, dwell::Answer)> = known
        .0
        .iter()
        .filter_map(|&(kind, answer)| {
            let bears = mind.seasons.now(kind)?;
            let left = mind.seasons.bears_for(kind, bears, today);
            Some((left.unwrap_or(u32::MAX), answer))
        })
        .collect();
    let walk = |a: crate::Pos, b: crate::Pos| known.1.walk(a, b);
    let land = Land {
        ground: dwell::Ground {
            walk: &walk,
            light: asks::light(world, rules),
        },
        water: asks::water(rules, mind),
    };
    let asks_permille = eats * 1000 / super::need_kj_per_day(rules, body).max(1);
    let half = mind.half_days(rules, season_days(world));
    // One price while the same spots answer: read again only past a
    // journée one of them ends at.
    let mut held: Option<(u32, u64)> = None;
    let mut walks: Option<asks::WalkReads> = None;
    for d in 1..=far {
        let until = spots
            .iter()
            .map(|s| s.0)
            .filter(|&left| left >= d)
            .min()
            .unwrap_or(u32::MAX);
        let price = match held {
            Some((upto, price)) if upto == until => price,
            _ => {
                let asked = Priced {
                    home: mind.ways.home,
                    asks_permille,
                    answers: spots.iter().filter(|s| s.0 >= d).map(|s| s.1).collect(),
                    water: land.water.clone(),
                    light: land.ground.light,
                    walks: walks
                        .get_or_insert_with(|| asks::walk_reads(world, rules, mind))
                        .clone(),
                };
                mind.coming_prices.of(asked, &land)
            }
        };
        held = Some((until, price));
        moments.push(Moment {
            need_kj: eats,
            price,
            fade: if half == 0 {
                1000
            } else {
                half * 1000 / (half + u64::from(d))
            },
        });
    }
    (Coming { moments }, eats)
}

/// The journées to come as a weighing reads them ([`super::far`]): what
/// tonight still asks, kJ; each journée after it, the nearest first, with
/// what it asks, kJ, and its next answer's price per mille of the need
/// itself; and what the head laid and what it carries, as lots.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Ahead {
    pub(super) tonight: u64,
    pub(super) days: Vec<(u64, u64)>,
    pub(super) laid: Vec<Lot>,
    pub(super) carried: Vec<Lot>,
}

/// The journées to come of `mind` as its weighing reads them, its heaps
/// as it knows them from where it stands: read as far as anything it
/// laid or carries, or the food of a spot its memory keeps, is believed
/// to keep (the module's text).
pub(super) fn ahead(world: &World, rules: &Content, body: &Body, mind: &Mind) -> Ahead {
    let laid = lots(world, rules, (body.pos(), mind), false);
    let carried = lots(world, rules, (body.pos(), mind), true);
    let spots = asks::spots(rules, (body, mind), today_u32(world));
    let far = spots
        .iter()
        .filter_map(|&(kind, _)| {
            let food = super::store::crop_food(rules, mind.seasons.now(kind)?.crop)?;
            Some(mind.stores.keep(food)?.days)
        })
        .chain(laid.iter().chain(&carried).map(|l| l.1))
        .max()
        .unwrap_or(0);
    let walks = Walks::new(world, rules, mind);
    let (coming, _) = read((world, rules), (body, mind), far, (&spots, &walks));
    let mut moments = coming.moments.iter();
    Ahead {
        tonight: moments.next().map_or(0, |m| m.need_kj),
        days: moments.map(|m| (m.need_kj, m.price)).collect(),
        laid,
        carried,
    }
}

/// What one food's hour was counted as (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FoodRow {
    /// The weighings an outing for it could be made at.
    pub offered: u64,
    /// Those where the outing's load left for later is worth more than
    /// the outing costs.
    pub worth_more: u64,
    /// Those where every journée it reaches is relieved whole already.
    pub covered: u64,
    /// The farthest journée relieved more with the load, over
    /// `worth_more`: where its food is eaten, or where an older thing it
    /// spared is.
    pub ahead: BTreeMap<u32, u64>,
    /// The farthest journée ever relieved more with a load of it.
    pub farthest: u32,
    /// The load's worth summed over `offered`, per mille of a day of
    /// need.
    pub worth: u64,
}

/// What a season's weighings and closes were counted as (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    /// The grown people's weighings.
    pub weighings: u64,
    /// Those an outing for a food that keeps could be made at: a spot
    /// its memory keeps gives one today.
    pub offered: u64,
    /// Those where the best such outing (the most its load is worth above
    /// its cost) is worth more than it costs.
    pub worth_more: u64,
    /// Those where every food's load reaches only journées relieved whole
    /// already.
    pub covered: u64,
    /// The farthest journée the best outing relieves, over `worth_more`.
    pub ahead: BTreeMap<u32, u64>,
    /// By food.
    pub foods: BTreeMap<u16, FoodRow>,
    /// The best outing's cost summed over `offered`, per mille of a day
    /// of need.
    pub cost: u64,
    /// Tomorrow's price summed over the weighings, per mille of the need
    /// itself, and the weighings where tomorrow has no next answer.
    pub tomorrow: (u64, u64),
    /// The grown people's closes of a journée.
    pub closes: u64,
    /// At a close, the journées to come that what it laid relieves, in
    /// tenths of a journée's asking.
    pub days: BTreeMap<u32, u64>,
}

/// What a run counted of the coming journées, by season (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Run {
    /// Spring, summer, autumn, winter.
    pub seasons: [Row; 4],
}

impl Run {
    /// `other` joined to it.
    fn add(&mut self, other: Run) {
        fn join(into: &mut BTreeMap<u32, u64>, from: BTreeMap<u32, u64>) {
            for (k, n) in from {
                *into.entry(k).or_default() += n;
            }
        }
        for (row, o) in self.seasons.iter_mut().zip(other.seasons) {
            row.weighings += o.weighings;
            row.offered += o.offered;
            row.worth_more += o.worth_more;
            row.covered += o.covered;
            join(&mut row.ahead, o.ahead);
            row.cost += o.cost;
            row.tomorrow.0 += o.tomorrow.0;
            row.tomorrow.1 += o.tomorrow.1;
            row.closes += o.closes;
            join(&mut row.days, o.days);
            for (food, f) in o.foods {
                let into = row.foods.entry(food).or_default();
                into.offered += f.offered;
                into.worth_more += f.worth_more;
                into.covered += f.covered;
                join(&mut into.ahead, f.ahead);
                into.farthest = into.farthest.max(f.farthest);
                into.worth += f.worth;
            }
        }
    }
}

/// Whether the measure counts `body`: a grown person.
fn grown(world: &World, body: &Body) -> bool {
    world.age_milli(body) >= super::sequel::ADULT_YEARS * 1000
}

/// `mind` weighed: what an outing of its hands left for later would be
/// worth at its journées to come, against what it costs, counted. Read
/// by nothing.
pub(super) fn count(world: &World, rules: &Content, body: &Body, mind: &mut Mind) {
    if !grown(world, body) {
        return;
    }
    let (outings, held, (coming, eats)) = {
        let mind = &*mind;
        let walks = Walks::new(world, rules, mind);
        let spots = asks::spots(rules, (body, mind), today_u32(world));
        let outings = outings(rules, (body, mind), &spots, &walks);
        let mut held = lots(world, rules, (mind.ways.home, mind), false);
        held.extend(lots(world, rules, (mind.ways.home, mind), true));
        let far = outings
            .iter()
            .map(|o| o.keeps)
            .chain(held.iter().map(|l| l.1))
            .max()
            .unwrap_or(0)
            .max(1);
        let read = read((world, rules), (body, mind), far, (&spots, &walks));
        (outings, held, read)
    };
    let need = mind.stores.need_kj().max(1);
    let row = &mut mind.coming.seasons[world.time().season as usize];
    row.weighings += 1;
    if let Some(m) = coming.moments.get(1) {
        row.tomorrow.0 += m.price;
        row.tomorrow.1 += u64::from(m.price >= 1000);
    }
    if eats == 0 || outings.is_empty() {
        return;
    }
    let before = coming.relieved(&held);
    let base = coming.worth(need, &before);
    row.offered += 1;
    let (mut best, mut all_covered) = ((i128::MIN, 0, 0), true);
    for h in outings {
        let mut with = held.clone();
        with.push((h.kj, h.keeps));
        let after = coming.relieved(&with);
        let worth = coming.worth(need, &after).saturating_sub(base);
        let ahead = (1_u32..)
            .zip(after.iter().zip(&before).skip(1))
            .filter(|(_, (a, b))| a > b)
            .map(|(d, _)| d)
            .last()
            .unwrap_or(0);
        let covered = coming
            .moments
            .iter()
            .zip(&before)
            .skip(1)
            .take(h.keeps as usize)
            .all(|(m, &kj)| kj >= m.need_kj);
        all_covered &= covered;
        let f = row.foods.entry(h.food).or_default();
        f.offered += 1;
        f.covered += u64::from(covered);
        f.farthest = f.farthest.max(ahead);
        f.worth += worth / 1000;
        if worth > h.cost {
            f.worth_more += 1;
            *f.ahead.entry(ahead).or_default() += 1;
        }
        best = best.max((i128::from(worth) - i128::from(h.cost), ahead, h.cost));
    }
    row.covered += u64::from(all_covered);
    row.cost += best.2 / 1000;
    if best.0 > 0 {
        row.worth_more += 1;
        *row.ahead.entry(best.1).or_default() += 1;
    }
}

/// `mind`'s journée closed: the journées to come that what it laid
/// relieves are counted, and what its weighings counted joins `run`.
/// Read by nothing.
pub(super) fn close(world: &World, rules: &Content, body: &Body, mind: &mut Mind, run: &mut Run) {
    if grown(world, body) {
        let (laid, (coming, eats)) = {
            let mind = &*mind;
            let laid = lots(world, rules, (mind.ways.home, mind), false);
            let far = laid.iter().map(|l| l.1).max().unwrap_or(0);
            let walks = Walks::new(world, rules, mind);
            let spots = asks::spots(rules, (body, mind), today_u32(world));
            let read = read((world, rules), (body, mind), far, (&spots, &walks));
            (laid, read)
        };
        let row = &mut mind.coming.seasons[world.time().season as usize];
        row.closes += 1;
        let kj: u64 = coming.relieved(&laid).iter().skip(1).sum();
        let tenths = (kj * 10).checked_div(eats).unwrap_or(0);
        *row.days
            .entry(u32::try_from(tenths).unwrap_or(u32::MAX))
            .or_default() += 1;
    }
    run.add(std::mem::take(&mut mind.coming));
}

impl super::Brains {
    /// What the run counted of the coming journées (the vivarium's
    /// measure).
    #[must_use]
    pub fn coming_measure(&self) -> Run {
        self.coming_run.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coming(days: &[(u64, u64, u64)]) -> Coming {
        Coming {
            moments: std::iter::once(Moment {
                need_kj: 0,
                price: 0,
                fade: 0,
            })
            .chain(days.iter().map(|&(need_kj, price, fade)| Moment {
                need_kj,
                price,
                fade,
            }))
            .collect(),
        }
    }

    /// The edges of the law a run cannot show apart: a thing left
    /// relieves once, the nearest journée first and what ends soonest
    /// first; past what it keeps it relieves nothing; a journée relieved
    /// whole is worth nothing more; a journée is worth its next answer's
    /// price, the need itself with none; tonight is given no worth.
    #[test]
    fn what_is_left_relieves_the_nearest_journees_once_at_their_next_answers_price() {
        let need = 10_000;
        // Three journées asking a day each: a cheap answer the first two,
        // none the third; no fading.
        let c = coming(&[(need, 100, 1000), (need, 100, 1000), (need, 1000, 1000)]);
        // What keeps one journée and what keeps three: the first is eaten
        // first, so the second still reaches the third.
        let r = c.relieved(&[(10_000, 3), (10_000, 1)]);
        assert_eq!(r, vec![0, 10_000, 10_000, 0]);
        assert_eq!(c.worth(need, &r), 100_000 + 100_000);
        // What keeps one journée only is worth nothing past it, however
        // much of it.
        let r = c.relieved(&[(90_000, 1)]);
        assert_eq!(r, vec![0, 10_000, 0, 0]);
        // A journée relieved whole is worth nothing more: a second day's
        // worth goes to the next, a fourth to none.
        let three = c.relieved(&[(30_000, 3)]);
        assert_eq!(c.relieved(&[(40_000, 3)]), three);
        // The journée with no next answer is worth the need itself.
        assert_eq!(c.worth(need, &three), 100_000 + 100_000 + 1_000_000);
        // Tonight eats first and is given no worth here.
        let mut t = c.clone();
        t.moments[0].need_kj = 5_000;
        let r = t.relieved(&[(10_000, 3)]);
        assert_eq!(r, vec![5_000, 5_000, 0, 0]);
        assert_eq!(t.worth(need, &r), 50_000);
        // Patience fades the far.
        let f = coming(&[(need, 1000, 500)]);
        assert_eq!(f.worth(need, &f.relieved(&[(10_000, 1)])), 500_000);
    }

    /// The outing's law: what a visit leaves is the load the spot gives,
    /// never the plant's whole hour beyond it; it costs the walk there
    /// and back and the effort at the spot, so the same spot farther
    /// costs more; of two spots giving one food the cheapest for what it
    /// gives is taken, each food apart; a food that keeps no journée is
    /// no outing.
    #[test]
    fn a_thing_made_ready_costs_the_walk_there_and_back_and_brings_one_load() {
        let spot = |x: i32, gives: u64| dwell::Answer {
            at: crate::Pos::new(x, 0),
            gives,
            minutes: 60,
            effort: 20_000,
        };
        let need = 10_000;
        // One spot a walk of 15 per mille away, its load a fifth of a day.
        let one = cheapest([((7, 64), spot(100, 200), 15)], need);
        assert_eq!(
            one,
            vec![Outing {
                food: 7,
                kj: 2_000,
                keeps: 64,
                cost: 2 * 15_000 + 20_000,
            }]
        );
        // At the hands, no walk: the effort alone; the same spot farther
        // costs its walk more, for the same load.
        assert_eq!(cheapest([((7, 64), spot(0, 200), 0)], need)[0].cost, 20_000);
        let far = cheapest([((7, 64), spot(900, 200), 150)], need);
        assert_eq!((far[0].kj, far[0].cost), (2_000, 320_000));
        // Two spots of one food: the far one with the fuller load is the
        // cheaper for what it gives (70 for 400 against 50 for 200), and
        // another food keeps its own.
        let both = cheapest(
            [
                ((7, 64), spot(100, 200), 15),
                ((7, 64), spot(200, 400), 25),
                ((9, 2), spot(100, 100), 15),
            ],
            need,
        );
        assert_eq!(both.len(), 2);
        assert_eq!((both[0].food, both[0].kj, both[0].cost), (7, 4_000, 70_000));
        assert_eq!((both[1].food, both[1].kj, both[1].keeps), (9, 1_000, 2));
        // What keeps no journée, or a spot giving nothing, is no outing.
        let none = cheapest([((7, 0), spot(1, 200), 1), ((8, 5), spot(1, 0), 1)], need);
        assert_eq!(none, vec![]);
    }

    /// The weighing reads the coming journées in one place, the moments
    /// at a list's end (`far.rs`, by [`ahead`]): no other file of the
    /// weighing names the module beyond the one line that has it counted,
    /// and the mind and the run hold the measure in one place each.
    #[test]
    fn the_weighing_reads_the_coming_journees_in_one_place() {
        let far = include_str!("far.rs");
        let law = far.split("\nmod tests {").next().expect("the module");
        assert_eq!(law.matches("coming::").count(), 1, "read in one line");
        assert_eq!(law.matches("coming::ahead(").count(), 1);
        for (file, text) in [
            ("far.rs", far),
            ("shadow.rs", include_str!("shadow.rs")),
            ("weigh.rs", include_str!("weigh.rs")),
            ("worth.rs", include_str!("worth.rs")),
            ("cost.rs", include_str!("cost.rs")),
            ("place.rs", include_str!("place.rs")),
            ("belief.rs", include_str!("belief.rs")),
            ("going.rs", include_str!("going.rs")),
            ("pooling.rs", include_str!("pooling.rs")),
            ("store.rs", include_str!("store.rs")),
            ("course.rs", include_str!("course.rs")),
        ] {
            assert!(
                file == "far.rs" || !text.contains("coming::"),
                "{file} reads the coming journées"
            );
            assert!(
                !text.contains(".coming.") && !text.contains("coming_run"),
                "{file} reads the measure of the coming journées"
            );
        }
        let rank = include_str!("rank.rs");
        assert_eq!(rank.matches("coming::").count(), 1, "counted in one line");
        assert_eq!(rank.matches("coming::count(").count(), 1);
        assert!(!rank.contains(".coming.") && !rank.contains("coming_run"));
        let brain = include_str!("../brain.rs");
        let whole = brain.split("\nmod tests {").next().expect("the module");
        assert_eq!(
            whole.matches("coming::").count(),
            7,
            "the mind's and the run's fields, each one's start, the close; \
             the prices a mind keeps (a cache) and their start"
        );
    }

    /// The law's text names no kind of thing: no food, no season, no act.
    #[test]
    fn the_law_names_no_kind() {
        let text = include_str!("coming.rs");
        let law = text
            .split("/// What one food's hour was counted as")
            .next()
            .expect("the law");
        let code: String = law
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
            .to_lowercase();
        for named in [
            "hazel", "berr", "autumn", "winter", "summer", "spring", "reserve", "gather",
        ] {
            assert!(!code.contains(named), "the law names « {named} »");
        }
    }
}
