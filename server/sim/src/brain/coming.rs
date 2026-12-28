//! The coming journées as moments, IN SHADOW (D76 amended, 28 December
//! 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-prevoir-et-garder-2026-12-25.md`,
//! its § 2 and its step 1; the project lead, 25 December 2026: « un ratio
//! entre la connaissance du besoin du stock et combien le stock que j'ai
//! va durer, sans oublier le pourrissement »).
//!
//! **Read by no choice.** This file computes and counts; no weighing, no
//! list and no act reads what it holds. A guard test fails if a file of
//! the weighing names it beyond the one line that has it counted.
//!
//! **The law.** A head lived a need every journée it lived: each journée
//! to come is a moment as a far moment is ([`super::far`]), nearer and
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
//! ([`super::dwell`]) made from where it sleeps, with the spots its
//! memory keeps today ([`super::asks::spots`]) that it believes will still
//! answer on that journée: what a journée's asking costs from there, walks
//! and effort, the share the light leaves unanswered costing the need
//! itself. A spot still answers on a journée while the head believes its
//! crop bears: as long as its last crop bore as it lived it
//! ([`super::Seasons::bears_for`]); one it never lived to its end it
//! believes as it last saw it. With no spot left on a journée there is no
//! next answer: the moment costs the need itself.
//!
//! **How far it reads**: as far as anything left, or anything an hour of
//! its hands would leave, is believed to keep; past that nothing left
//! relieves anything and there is nothing to read.
//!
//! **No number of ours.** Every quantity is one the brain already holds:
//! its usual day's eating and its mouths' ([`super::eaten::asks`]), what
//! each food keeps ([`super::store::Stores::keep`]), what it laid as it
//! knows it ([`super::pooling::laid_lots`]), what it carries, its
//! patience ([`super::Mind::half_days`]), the hour's cost as the far
//! moment's measure counts it ([`super::sequel::hour_cost`]).
//!
//! Simplifications, named: a journée that falls within a far moment held
//! is counted here as any other (« a need is counted once » is the lot
//! that lets a weighing read this); the head foresees no crop coming on
//! (nothing it holds says when one comes: the period, in shadow, its own
//! lot); what tonight still asks is eaten first from what is left and is
//! given no worth here (the weighing's own, until « tonight » is the
//! nearest moment); journée by journée, never by doubling lengths.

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

/// The land as the reading of a point is handed it, and the drink a
/// journée asks beside.
struct Land<'a> {
    ground: dwell::Ground<'a>,
    water: dwell::Asked,
}

/// What an hour of its hands would leave of one food, as it believes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Hour {
    /// The food, its place in the content.
    food: u16,
    /// What the hour gives, kJ.
    kj: u64,
    /// The journées it believes it keeps.
    keeps: u32,
}

/// The hours its hands could give now: each food a kind it believes
/// bearing gives, that it believes keeps a journée at least, at the most
/// an hour of it gives.
fn hours(rules: &Content, mind: &Mind) -> Vec<Hour> {
    let mut by: BTreeMap<u16, Hour> = BTreeMap::new();
    for bears in mind.seasons.kinds.iter().filter_map(|k| k.1) {
        let Some(food) = super::store::crop_food(rules, bears.crop) else {
            continue;
        };
        let Some(keeps) = mind.stores.keep(food).map(|k| k.days) else {
            continue;
        };
        let Some(kj) = mind.stores.yield_kj(bears.crop) else {
            continue;
        };
        if keeps == 0 || kj == 0 {
            continue;
        }
        let hour = by.entry(food).or_insert(Hour { food, kj, keeps });
        hour.kj = hour.kj.max(kj);
    }
    by.into_values().collect()
}

/// What `mind` laid and, with `arms`, what it carries, as lots: each
/// with the last journée to come it believes it good at.
fn lots(world: &World, rules: &Content, mind: &Mind, arms: bool) -> Vec<Lot> {
    let per_day = world.calendar().ticks_per_day().max(1);
    let (now, today) = (world.tick().0, u64::from(today_u32(world)));
    let lot = |kj: u64, ends: u64| {
        (kj > 0 && ends >= now).then(|| {
            let last = (ends / per_day).saturating_sub(today);
            (kj, u32::try_from(last).unwrap_or(u32::MAX))
        })
    };
    let laid = pooling::laid_lots(world, rules, mind.ways.home, mind)
        .into_iter()
        .filter_map(|(kj, ends)| lot(kj, ends));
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
fn read(world: &World, rules: &Content, body: &Body, mind: &Mind, far: u32) -> (Coming, u64) {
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
    let spots: Vec<(u32, dwell::Answer)> = asks::spots(rules, (body, mind), today)
        .into_iter()
        .filter_map(|(kind, answer)| {
            let bears = mind.seasons.now(kind)?;
            let left = mind.seasons.bears_for(kind, bears, today);
            Some((left.unwrap_or(u32::MAX), answer))
        })
        .collect();
    let walks = std::cell::RefCell::new(BTreeMap::new());
    let walk = |a: crate::Pos, b: crate::Pos| {
        *walks
            .borrow_mut()
            .entry((a.x, a.y, b.x, b.y))
            .or_insert_with(|| asks::walk(world, rules, mind, (a, b)))
    };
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
                let answers = spots.iter().filter(|s| s.0 >= d).map(|s| s.1).collect();
                price(mind.ways.home, asks_permille, answers, &land)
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

/// What one food's hour was counted as (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FoodRow {
    /// The weighings an hour of it could be given at.
    pub offered: u64,
    /// Those where the hour left for later is worth more than it costs.
    pub worth_more: u64,
    /// Those where every journée it reaches is relieved whole already.
    pub covered: u64,
    /// The farthest journée relieved more with the hour, over
    /// `worth_more`: where its food is eaten, or where an older thing it
    /// spared is.
    pub ahead: BTreeMap<u32, u64>,
    /// The farthest journée ever relieved more with an hour of it.
    pub farthest: u32,
    /// The hour's worth summed over `offered`, per mille of a day of
    /// need.
    pub worth: u64,
}

/// What a season's weighings and closes were counted as (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    /// The grown people's weighings.
    pub weighings: u64,
    /// Those an hour of a food that keeps could be given at.
    pub offered: u64,
    /// Those where the best such hour is worth more than it costs.
    pub worth_more: u64,
    /// Those where every food's hour reaches only journées relieved whole
    /// already.
    pub covered: u64,
    /// The farthest journée the best hour relieves, over `worth_more`.
    pub ahead: BTreeMap<u32, u64>,
    /// By food.
    pub foods: BTreeMap<u16, FoodRow>,
    /// The hour's cost summed over `offered`, per mille of a day of need.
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

/// `mind` weighed: what an hour of its hands left for later would be
/// worth at its journées to come, counted. Read by nothing.
pub(super) fn count(world: &World, rules: &Content, body: &Body, mind: &mut Mind) {
    if !grown(world, body) {
        return;
    }
    let hours = hours(rules, mind);
    let held = lots(world, rules, mind, true);
    let far = hours
        .iter()
        .map(|h| h.keeps)
        .chain(held.iter().map(|l| l.1))
        .max()
        .unwrap_or(0)
        .max(1);
    let (coming, eats) = read(world, rules, body, mind, far);
    let need = mind.stores.need_kj().max(1);
    let cost = super::sequel::hour_cost(rules, body, mind);
    let row = &mut mind.coming.seasons[world.time().season as usize];
    row.weighings += 1;
    if let Some(m) = coming.moments.get(1) {
        row.tomorrow.0 += m.price;
        row.tomorrow.1 += u64::from(m.price >= 1000);
    }
    if eats == 0 || hours.is_empty() {
        return;
    }
    let before = coming.relieved(&held);
    let base = coming.worth(need, &before);
    row.offered += 1;
    row.cost += cost;
    let (mut best, mut all_covered) = ((0, 0), true);
    for h in hours {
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
        if worth > cost * 1000 {
            f.worth_more += 1;
            *f.ahead.entry(ahead).or_default() += 1;
        }
        best = best.max((worth, ahead));
    }
    row.covered += u64::from(all_covered);
    if best.0 > cost * 1000 {
        row.worth_more += 1;
        *row.ahead.entry(best.1).or_default() += 1;
    }
}

/// `mind`'s journée closed: the journées to come that what it laid
/// relieves are counted, and what its weighings counted joins `run`.
/// Read by nothing.
pub(super) fn close(world: &World, rules: &Content, body: &Body, mind: &mut Mind, run: &mut Run) {
    if grown(world, body) {
        let laid = lots(world, rules, mind, false);
        let far = laid.iter().map(|l| l.1).max().unwrap_or(0);
        let (coming, eats) = read(world, rules, body, mind, far);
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

    /// No choice reads the coming journées: the files of the weighing
    /// never name the module beyond the one line that has it counted, and
    /// the mind and the run hold it in one place each.
    #[test]
    fn no_weighing_reads_the_coming_journees() {
        for (file, text) in [
            ("far.rs", include_str!("far.rs")),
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
                !text.contains("coming::"),
                "{file} reads the coming journées"
            );
            assert!(
                !text.contains(".coming.") && !text.contains("coming_run"),
                "{file} reads the coming journées"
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
            5,
            "the mind's and the run's fields, each one's start, the close"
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
