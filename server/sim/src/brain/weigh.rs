//! The one weighing (D61, amended 5 December 2026; the project lead: «
//! tout doit venir d'un choix du cerveau… Ce qu'on essaie de coder, c'est
//! des règles logiques de la façon de fonctionner du cerveau. Jamais tu
//! dois faire ça ou tu ne dois pas faire ça »).
//!
//! Away from its camp, a body compares its plans to the next dawn, each
//! priced in per mille of its day of need (kilojoules as their share of
//! its day's) by what it perceives and holds:
//!
//! - **Home now**: the walk home its map gives ([`Mind::walk_home`]), at
//!   its pace in the dark as it learnt it for the part past the light, in
//!   the state it is in ([`worth::trip_worth`]); the night with its
//!   family and company; the share of its hearth's reserve it knows of,
//!   as much as its stomach takes; the risk its beliefs put on that walk (the dark, as it
//!   accuses a walk set off in the light it sees now).
//! - **Lie here**: the walk home tomorrow, rested; the night with whom it
//!   would lie here; its hearth's share and the food lying in its sight it
//!   picks up, as much as its stomach takes, which waits for it until the
//!   morning (a meal sooner is no more food; the pain of a hungry night is
//!   not priced: a simplification, named); the risk its beliefs put on a
//!   night out here ([`night_out_risk`]).
//! - **Stay and gather** (food in its sight, its store not met): lie here,
//!   and gather what the light left gives at the best plant it sees.
//! - **Go on looking** (no food in its sight, its store not met): lie out
//!   there, and what it hopes of the land it does not know, over the light
//!   left ([`Mind::hope_of_unknown`]).
//!
//! Each plan gathers during the light its walks leave: home gathers near
//! home what is left of the light once home (at the rate it sees here: a
//! simplification, named), so that in the morning the plans differ only by
//! the walk and the night, and at its point of no return only staying
//! gathers. Food is worth one count, where it arrives (the evening one
//! weighing, 17 December 2026): eaten, or laid at its hearth within what
//! its arms carry; the food lying in its sight is picked up by every plan
//! before it goes, and what waits on the plants tomorrow is no gain of
//! staying (Lee 1979; Kelly 2013). Its thirst counts as any need, felt
//! until the drink each plan gives it, the walk to the water walked
//! tonight. The best plan wins: no dice (the project lead, 5 December
//! 2026); the idea it holds tonight is let go only for a plan worth more
//! over it account by account, a loss counted twice a gain
//! ([`Plans::chosen`]). Its will is a weight of its own: the cautious count
//! the risk heavier (`worth.risk_percent_by_will`), the bold the hope of
//! the unknown (the will already weighs [`Mind::hope_of_unknown`]).
//!
//! Without a way home it knows (lost in the dark: it came where it thought
//! its camp was and neither sees nor hears it), going home is no plan: it
//! has nowhere to aim.

use super::{
    Body, BodyId, Content, Mind, Pos, Store, World, best_in_sight_kj, dark_risk, light_seen,
    need_kj_per_day, octant, plant_sight_at, today_u32, too_dark, within, worth,
};
use crate::memory::{Clue, Record, Sign};

/// The plans a body away weighs ([`plans`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Plan {
    /// Home now.
    Home,
    /// Lie where it stands tonight, gathering what it sees while the
    /// light lasts.
    Stay,
    /// Go on looking farther, and lie out there.
    On,
    /// Lie where it stands tonight, gathering nothing.
    Lie,
}

/// Each plan's worth to the next dawn, in per mille of its day of need
/// (D61's unit: a kilojoule is a thousandth of its day's kilojoules over
/// a thousand); `None` for a plan it cannot make.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Plans {
    pub home: Option<i64>,
    pub stay: Option<i64>,
    pub on: Option<i64>,
    pub lie: i64,
    /// The fatigue it felt as it weighed (D61's `felt`).
    pub felt: u32,
    /// Each plan's worth by what it is made of, in the order of [`Plan`]
    /// (home, stay, go on, lie): what the idea it holds is weighed against
    /// account by account ([`Plans::chosen`]).
    pub parts: [Option<Parts>; 4],
}

/// What a plan is worth made of, each in per mille of its day of need
/// (the evening one weighing, 17 December 2026): the accounts a held
/// idea is let go on, one by one ([`Parts::over`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Parts {
    /// Its walk home, tonight or tomorrow rested ([`worth::trip_worth`]).
    pub walk: i64,
    /// The company and family of its night ([`worth::night_ties`]).
    pub ties: i64,
    /// The food it eats and lays at its hearth, once, where it arrives.
    pub food: i64,
    /// The risk its fears put on it, by its caution.
    pub risk: i64,
    /// The cold of the night left, as the fires it believes spare it.
    pub cold: i64,
    /// The sleep its walk in the dark takes from its night.
    pub sleep: i64,
    /// Its thirst, felt until the drink the plan gives it.
    pub thirst: i64,
}

impl Parts {
    /// Its worth, the sum of its accounts.
    pub fn value(&self) -> i64 {
        self.walk + self.ties + self.food + self.risk + self.cold + self.sleep + self.thirst
    }

    fn accounts(&self) -> [i64; 7] {
        [
            self.walk,
            self.ties,
            self.food,
            self.risk,
            self.cold,
            self.sleep,
            self.thirst,
        ]
    }

    /// What it is worth over `held`, the idea it holds, account by
    /// account: a gain counted once, a loss `loss_percent` of a gain (the
    /// reference-dependent choice, Tversky and Kahneman 1991, *Quarterly
    /// Journal of Economics* 106: 1039–1061; `moving.loss_percent`, as the
    /// weighing by sequences lets a goal held go and the bed holds its
    /// place).
    pub fn over(&self, held: &Parts, loss_percent: i64) -> i64 {
        self.accounts()
            .iter()
            .zip(held.accounts())
            .map(|(&a, b)| {
                let d = a - b;
                if d >= 0 { d } else { d * loss_percent / 100 }
            })
            .sum()
    }
}

impl Plans {
    /// The plan worth most; a tie goes to the first of home, stay, go on,
    /// lie.
    pub fn best(&self) -> Plan {
        let mut best = (Plan::Lie, self.lie);
        for (plan, worth) in [
            (Plan::On, self.on),
            (Plan::Stay, self.stay),
            (Plan::Home, self.home),
        ] {
            if let Some(w) = worth
                && w >= best.1
            {
                best = (plan, w);
            }
        }
        best.0
    }

    /// The best plan out here (stay, go on or lie): where it sleeps is
    /// the same.
    fn best_out(&self) -> Plan {
        let mut best = (Plan::Lie, self.lie);
        for (plan, worth) in [(Plan::On, self.on), (Plan::Stay, self.stay)] {
            if let Some(w) = worth
                && w >= best.1
            {
                best = (plan, w);
            }
        }
        best.0
    }

    fn parts_of(&self, plan: Plan) -> Option<Parts> {
        self.parts[plan as usize]
    }

    /// Where it sleeps tonight, one idea (the evening one weighing, 17
    /// December 2026): home, or out here by its best plan out. `held`,
    /// the idea it holds today (home, or out): another wins only worth
    /// more over it account by account, a loss `loss_percent` of a gain
    /// ([`Parts::over`]); none held, the best plan.
    pub fn chosen(&self, held: Option<bool>, loss_percent: i64) -> Plan {
        let out = self.best_out();
        let (Some(home), Some(out_parts)) = (self.parts_of(Plan::Home), self.parts_of(out)) else {
            return self.best();
        };
        match held {
            None => self.best(),
            Some(true) if out_parts.over(&home, loss_percent) > 0 => out,
            Some(true) => Plan::Home,
            Some(false) if home.over(&out_parts, loss_percent) > 0 => Plan::Home,
            Some(false) => out,
        }
    }

    /// The best plan out against home (the balance D61 told; home with no
    /// way: the best plan out).
    pub fn balance(&self) -> i64 {
        let out = [self.stay, self.on]
            .into_iter()
            .flatten()
            .fold(self.lie, i64::max);
        out - self.home.unwrap_or(0)
    }
}

/// What a body weighs with that the caller knows (the thought's own
/// reading).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Seen {
    /// It sees food around it ([`super::sees_food`]).
    pub sighted: bool,
    /// What it still wants to gather today, in kilojoules (its store not
    /// met; 0: met).
    pub wanted_kj: u64,
    /// The share of its hearth's reserve it knows of, in kilojoules.
    pub hearth_kj: u64,
    /// The walk home it would make from here, in tiles, as its map gives
    /// it; `None` when it knows no way home (lost).
    pub home_tiles: Option<u64>,
    /// What its arms can still take, in kilojoules of the food it sees to
    /// gather (`u64::MAX`: no bound it knows).
    pub room_kj: u64,
}

/// The weight of a risk for a body of `will`, in per cent
/// (`worth.risk_percent_by_will`; empty, 100).
pub(super) fn caution_percent(rules: &Content, will: u8) -> i64 {
    let curve = &rules.needs.worth.risk_percent_by_will;
    let (Some(first), Some(last)) = (curve.first(), curve.last()) else {
        return 100;
    };
    let w = i64::from(will);
    if w <= i64::from(first.0) {
        return i64::from(first.1);
    }
    for pair in curve.windows(2) {
        let ((a, va), (b, vb)) = (pair[0], pair[1]);
        let (a, va, b, vb) = (i64::from(a), i64::from(va), i64::from(b), i64::from(vb));
        if (a..b).contains(&w) {
            return va + (vb - va) * (w - a) / (b - a);
        }
    }
    i64::from(last.1)
}

/// The plans of `id` at `here`, its camp `camp` ([`Plans`]).
#[allow(
    clippy::too_many_lines,
    reason = "one weighing of the night, its accounts read top to bottom"
)]
pub(super) fn plans(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    mind: &Mind,
    memory: &Store,
    seen: Seen,
) -> Plans {
    let need_kj = need_kj_per_day(rules, body);
    let need = i64::try_from(need_kj.max(1)).unwrap_or(i64::MAX);
    // Kilojoules in per mille of its day.
    let pm = |kj: i64| kj.saturating_mul(1000) / need;
    let caution = caution_percent(rules, mind.will);
    let tiles = seen.home_tiles.unwrap_or(0);
    let tw = worth::trip_worth(world, rules, (id, body, here), mind, (tiles, None));
    let dark = too_dark(world, rules, here);
    let light_min = if dark { 0 } else { mind.light_umin / 1_000_000 };
    // Its fears of a night lying here, the night it has left; of its walk
    // home, by the unit of their count (D, 15 December 2026: one reading
    // of beliefs, [`fear_parts`]), its minutes in the dark at its learnt
    // pace there (6 December 2026: a flat price laid bodies down a minute
    // from their fire, to dodge a small chance of the very night out they
    // chose; measured, the lost grow with the walk: 1 in 288 under 3
    // minutes, 11 % beyond half an hour).
    let night_risk = night_out_risk(world, rules, (id, body, here, camp), mind, memory, None);
    let (night_left, night_whole) = night_ahead(world, mind);
    let lie_risk =
        night_risk * i64::try_from(night_left * 1000 / night_whole.max(1)).unwrap_or(1000) / 1000;
    // Food is worth one count, where it arrives (the evening one weighing,
    // 17 December 2026; the !Kung bring 7 to 15 kg to camp from each
    // outing and food is eaten and shared there, Lee 1979; a forager goes
    // as far as it can come back from in the day, Kelly 2013): eaten, or
    // laid at its hearth within what its arms carry. Each plan picks up
    // the food lying in its sight before it goes, as much as its arms
    // take; its hearth's share waits for it either way (a meal sooner is
    // no more food); what waits on the plants tomorrow is no gain of
    // staying. Before, food lying counted twice in staying (eaten, then
    // picked), its gathering bounded by its store's want and never by its
    // arms, and an hour of the best plant it saw eaten as a meal.
    let hunger_kj = u64::from(body.condition().hunger.points()) * need_kj.max(1) / 100;
    let sight_kj = if seen.sighted {
        best_in_sight_kj(world, rules, here, mind).unwrap_or(0)
    } else {
        0
    };
    let room = seen.room_kj;
    let lying_kj: u64 = if seen.sighted {
        let sight = plant_sight_at(world, rules, here);
        mind.food
            .values()
            .filter(|(p, _)| within(*p, here, sight))
            .map(|&(_, kj)| kj)
            .sum()
    } else {
        0
    };
    let carried = lying_kj.min(room);
    let room_left = room.saturating_sub(carried);
    // A meal tonight or at dawn, its hearth's share and what it picks up:
    // at most what its stomach takes (lot S2, 16 December 2026).
    let meal = pm(
        i64::try_from((seen.hearth_kj.saturating_add(carried)).min(hunger_kj)).unwrap_or(i64::MAX),
    );
    // What gathering gives over `minutes` of light at `rate` kilojoules an
    // hour, its picking burn taken: at most what it wants, and what its
    // arms still take.
    let burn = i64::try_from(mind.effort_j.1 / 1000).unwrap_or(0);
    let bound = i64::try_from(seen.wanted_kj.min(room_left)).unwrap_or(i64::MAX);
    let gathered = |rate: i64, minutes: u64| {
        let net = (rate - burn).max(0) * i64::try_from(minutes).unwrap_or(0) / 60;
        pm(net.min(bound))
    };
    // Its hope of the unknown, seeing nothing to gather here (On).
    let hope = (!seen.sighted && seen.wanted_kj > 0 && light_min > 0)
        .then(|| {
            let (dx, dy) = (here.x - camp.x, here.y - camp.y);
            let dir = u8::try_from(octant(dx, dy)).unwrap_or(0);
            mind.hope_of_unknown(world, rules, (id, dir))
        })
        .filter(|&hope| hope > 0);
    // The looking it would do today, wherever it sleeps (the forager's
    // day, 15 December 2026): what it sees here, else its hope of the
    // unknown.
    let rate_here = hope.map_or(i64::try_from(sight_kj).unwrap_or(0), |h| h + burn);
    // The cold of the night left, weighed as any lack (the night weighed,
    // 12 December 2026): lying here, as much as the fires near it spare it
    // of it; at its camp, as much as the fire it believes nearest its home
    // spares it (lot P3). Priced as D66 prices the cold felt, the time it
    // takes to undo.
    let cold = night_cold_ahead(world, rules, mind);
    let lie_cold = cold * i64::from(1000 - world.warmth_permille(id)) / 1000;
    // Its thirst, as any need (the evening one weighing, 17 December 2026:
    // before, the dark weighed home against lying here knowing nothing of
    // it, and a thirsty body near water went to drink, turned home at the
    // dark, and went again): felt each minute until the drink a plan gives
    // it, at the price the weighing by sequences gives a minute of it
    // ([`super::shadow::ThirstLaw`]); the walk to the water the nearest it
    // knows open, from here or from its camp, walked tonight as any walk;
    // not drinking tonight, felt the night left.
    let per_minute = (world.calendar().ticks_per_day() / 1440).max(1);
    let night_min = night_left / per_minute;
    let thirst_kpm = (body.condition().thirst.points() > 0
        && world.water_carried(id, rules).is_empty())
    .then(|| {
        super::shadow::ThirstLaw::of(world, rules, 0)
            .per_minute(i64::from(body.condition().thirst.points()) * 1000)
    })
    .filter(|&k| k > 0);
    let thirst_of = |min: u64| -> i64 {
        thirst_kpm.map_or(0, |k| {
            -(k.saturating_mul(i64::try_from(min).unwrap_or(i64::MAX)) / 1000)
        })
    };
    let straight = |a: Pos, b: Pos| u64::try_from(super::far(a, b).isqrt()).unwrap_or(u64::MAX);
    let water_here = thirst_kpm
        .and_then(|_| super::rank::known_water(world, rules, mind, here))
        .map(|w| (w, straight(here, w)));
    let water_camp = thirst_kpm
        .and_then(|_| super::rank::known_water(world, rules, mind, camp))
        .map(|w| straight(camp, w));
    let lie_parts = {
        let base = Parts {
            walk: -tw.out.cost,
            ties: tw.out.gain,
            food: meal,
            risk: -(lie_risk * caution / 100),
            cold: -lie_cold,
            sleep: 0,
            thirst: thirst_of(light_min + night_min),
        };
        // To the water near and back to lie here: the walk now, the part
        // past the light walked in the dark, its sleep and its fears.
        let drink = water_here.map(|(_, t)| {
            let to = worth::walk_minutes(world, rules, body, t);
            let dark_min = dark_minutes(mind, (to * 2, light_min));
            let fear = walk_fear(
                world,
                rules,
                (id, body, here, camp),
                mind,
                memory,
                (dark_min, 0),
            );
            Parts {
                walk: base.walk - worth::walk_now_cost(world, rules, body, mind, t * 2),
                risk: base.risk - fear * caution / 100,
                sleep: -dark_walk_cost(world, rules, body, mind, dark_min).1,
                thirst: thirst_of(to),
                ..base
            }
        });
        drink.filter(|d| d.value() > base.value()).unwrap_or(base)
    };
    let lie = lie_parts.value();
    // Home by a walk of `walk_tiles`, its thirst stilled after `drink_min`.
    let home_by = |walk_tiles: u64, drink_min: u64| -> Parts {
        let tw = worth::trip_worth(world, rules, (id, body, here), mind, (walk_tiles, None));
        let walk_min = worth::walk_minutes(world, rules, body, walk_tiles);
        let walk_dark = walk_min > light_min;
        let dark_min = dark_minutes(mind, (walk_min, light_min));
        let food = meal + gathered(rate_here, light_min.saturating_sub(walk_min));
        let base = tw.home.value() + food;
        // Its fears of its walk home ([`walk_fear`]): being lost costs it
        // the night out it would then lie, as this weighing prices lying
        // out against home (P, the night weighed, 12 December 2026).
        let walk_risk = if walk_dark {
            walk_fear(
                world,
                rules,
                (id, body, here, camp),
                mind,
                memory,
                (dark_min, (base - lie).max(0)),
            )
        } else {
            0
        };
        // At its camp, by the fire it believes alive nearest its home,
        // whoever's (lot P3, « tout feu réchauffe »); its minutes walking
        // there in the dark, at its learnt pace, out of every warmth and
        // lost to its sleep (15 December 2026).
        let (walked, sleep_lost) = dark_walk_cost(world, rules, body, mind, dark_min);
        let warmth = i64::from(super::bed::tonight(mind).1);
        let home_cold =
            cold * walked / 1000 + cold * (1000 - walked) / 1000 * (1000 - warmth) / 1000;
        Parts {
            walk: -tw.home.cost,
            ties: tw.home.gain,
            food,
            risk: -(walk_risk * caution / 100),
            cold: -home_cold,
            sleep: -sleep_lost,
            thirst: thirst_of(drink_min),
        }
    };
    let home_parts = seen.home_tiles.map(|way| {
        let walk_min = worth::walk_minutes(world, rules, body, way);
        let mut best = home_by(way, light_min + night_min);
        // Drinking on the way, at the water near; or from its camp.
        let mut ways = Vec::with_capacity(2);
        if let Some((w, t)) = water_here {
            let on = mind.walk_home(rules, w);
            ways.push((t + on, worth::walk_minutes(world, rules, body, t)));
        }
        if let Some(t) = water_camp {
            ways.push((
                way + 2 * t,
                walk_min + worth::walk_minutes(world, rules, body, t),
            ));
        }
        for (walk, drink) in ways {
            let parts = home_by(walk, drink);
            if parts.value() > best.value() {
                best = parts;
            }
        }
        best
    });
    let stay_parts = (seen.sighted && seen.wanted_kj > 0 && light_min > 0).then(|| Parts {
        food: lie_parts.food + gathered(rate_here, light_min),
        ..lie_parts
    });
    let on_parts = hope.map(|_| Parts {
        food: lie_parts.food + gathered(rate_here, light_min),
        ..lie_parts
    });
    Plans {
        home: home_parts.map(|p| p.value()),
        stay: stay_parts.map(|p| p.value()),
        on: on_parts.map(|p| p.value()),
        lie,
        felt: tw.felt,
        parts: [home_parts, stay_parts, on_parts, Some(lie_parts)],
    }
}

/// What `dark_min` minutes walked in the dark (at its learnt pace,
/// [`dark_minutes`]) take from its night (15 December 2026): the share of
/// the night left they spend, in per mille, out of every warmth; and the
/// sleep they take, priced as the weighing by sequences prices it, the
/// fatigue it would feel at dawn over the day's light
/// (`worth.tired_permille_per_hour`, D61), against lying now.
fn dark_walk_cost(
    world: &World,
    rules: &Content,
    body: &Body,
    mind: &Mind,
    dark_min: u64,
) -> (i64, i64) {
    let (left, _) = night_ahead(world, mind);
    let per_minute = (world.calendar().ticks_per_day() / 1440).max(1);
    let walked = (dark_min * per_minute).min(left) * 1000 / left.max(1);
    let n = &rules.needs;
    let c = body.condition();
    let left_min = left / per_minute;
    let walk = (dark_min).min(left_min);
    let deep = u32::try_from(c.spent().deep / crate::content::SPENT_POINT).unwrap_or(100);
    let sleep = u64::from(c.fatigue.points());
    let down = u64::from(n.rest_per_day_asleep);
    let up = u64::from(n.fatigue_per_day_awake);
    let lie = sleep.saturating_sub(left_min * down / 1440);
    let home = (sleep.saturating_sub((left_min - walk) * down / 1440) + walk * up / 1440).min(100);
    let felt = |s: u64| i64::from(n.worth.felt(u32::try_from(s).unwrap_or(100), deep));
    let day_light = i64::from(n.night_from_percent.get(world.time().season)) * 1440 / 100;
    let price =
        day_light * i64::from(n.worth.tired_permille_per_hour) * (felt(home) - felt(lie)).max(0)
            / 100
            / 60;
    (i64::try_from(walked).unwrap_or(1000), price)
}

/// The cold the night left will raise in a body out of every warmth, in
/// per mille of its day of need (the night weighed, 12 December 2026): the
/// night's cold of the season (`cold_per_day_at_night` ×
/// `cold_season_percent`) over the share of the night left, at most a
/// full gauge, priced as D66 prices the cold felt: the time its relief
/// takes (a point of the gauge is `1,000 / cold_relief_per_day` per mille
/// of a day). 0 without a cold of the night or its relief.
pub(super) fn night_cold_ahead(world: &World, rules: &Content, mind: &Mind) -> i64 {
    let needs = &rules.needs;
    let relief = i64::from(needs.cold_relief_per_day);
    if relief == 0 {
        return 0;
    }
    let (left, whole) = night_ahead(world, mind);
    let per_day = world.calendar().ticks_per_day().max(1);
    let rise = u64::from(crate::night_cold(needs, world.time().season));
    let points = (rise * left.min(whole) / per_day).min(100);
    i64::try_from(points).unwrap_or(100) * 1000 / relief
}

/// A night out as a body perceives it, for its fears (D, 15 December
/// 2026): walking (set off in the light it sees, loaded or not) or lying;
/// alone or not, its walk home far or not, under trees or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Out {
    /// Walking: the light it set off in ([`crate::memory::LIGHTS`]) and
    /// whether it is loaded; `None`, lying.
    pub(super) walk: Option<(u8, bool)>,
    pub(super) alone: bool,
    pub(super) far: bool,
    pub(super) woods: bool,
}

/// Whether a fear's `suspects` accuse `out` (D, 15 December 2026): every
/// suspect that says something of it holds, as its count counts an
/// occasion ([`super::fears::occasion`]); the light one set off in and a
/// load say nothing of a night lying. A belief that suspects nothing
/// accuses every night out of its kind. Before, three readings: a walk in
/// the dark judged by every suspect, a night lying by the share of them
/// that held, and a trip's walk home by its own.
pub(super) fn accuses(
    world: &World,
    rules: &Content,
    suspects: &[crate::memory::Suspect],
    out: Out,
) -> bool {
    let mut counted = 0;
    for s in suspects {
        let holds = match s.clue {
            Clue::SetOffLight(l) => match out.walk {
                Some((light, _)) => light >= l,
                None => continue,
            },
            Clue::Loaded => match out.walk {
                Some((_, loaded)) => loaded,
                None => continue,
            },
            Clue::Alone => out.alone,
            Clue::Walk(w) => out.far == (w == 1),
            Clue::Woods => out.woods,
            Clue::Moon => world.moon_lights(rules),
            Clue::Season(season) => super::season_of_day(world, super::today(world)) == season,
            _ => false,
        };
        if !holds {
            return false;
        }
        counted += 1;
    }
    counted > 0 || suspects.is_empty()
}

/// The risk its fears put on a night out, in per mille of its day of need
/// (D, 15 December 2026, the project lead: one reading of beliefs): each
/// fear it holds accuses the night out as it perceives it ([`accuses`]),
/// walking or lying, weighed by its count ([`super::fears::weight`]):
/// the share of its occasions so that went badly × what the bad costs.
/// Returned apart by the unit of their count: (by the walk, by the night).
/// The dark counts walks ending in the dark, lost or home: a walk pays it
/// whole, at `lost_price`, the night out it would then lie; a night lain
/// says nothing of it. The beasts count nights out, lived through or
/// killed: a night pays it whole, a walk by the share of the night its
/// minutes in the dark are ([`dark_share`]), at its own death. Before, a
/// walk in the dark read the dark's belief alone, a night out the beasts'
/// alone, each by its own reading of the suspects; and a trip's walk home
/// the dark's alone. No count (the fears not counted), the belief's
/// strength × `acting.fear_tenths` ([`dark_risk`]). No belief, nothing:
/// the ignorant make the error.
pub(super) fn fear_parts(
    world: &World,
    rules: &Content,
    mind: &Mind,
    memory: &Store,
    (out, lost_price): (&Out, i64),
) -> (i64, i64) {
    let Some(learning) = rules.needs.learning.as_ref() else {
        return (0, 0);
    };
    let lost = learning
        .lost
        .as_ref()
        .and_then(|l| rules.needs.problems.kind_of(&l.problem));
    let beasts = night_out_kinds(rules);
    let cycle = world.calendar().days_per_cycle();
    let day = today_u32(world);
    let (mut by_walk, mut by_night) = (0, 0);
    for held in &mind.learner.beliefs {
        let of_walk = Some(held.kind) == lost;
        if (!of_walk || out.walk.is_none()) && !beasts.contains(&held.kind) {
            continue;
        }
        let Some(Record::Belief {
            sign: Sign::Fear,
            suspects,
            ..
        }) = memory.get(held.access.record)
        else {
            continue;
        };
        if !accuses(world, rules, suspects, *out) {
            continue;
        }
        let weight = if super::fears::night_kind(rules, held.kind).is_some() {
            let price = if of_walk {
                lost_price
            } else {
                super::fears::death_permille(world, rules)
            };
            super::fears::weight(world, rules, held, price)
        } else {
            dark_risk(rules, held.strength_on(learning, day, cycle))
        };
        if of_walk {
            by_walk += weight;
        } else {
            by_night += weight;
        }
    }
    (by_walk, by_night)
}

/// [`fear_parts`] of a walk home set off now from `here`, `dark_min` of
/// its minutes in the dark: the whole of its risk, in per mille of its day
/// of need, before its caution.
pub(super) fn walk_fear(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    mind: &Mind,
    memory: &Store,
    (dark_min, lost_price): (u64, i64),
) -> i64 {
    if dark_min == 0 {
        return 0;
    }
    let out = walk_out(world, rules, (id, body, here, camp), mind);
    let (walk, night) = fear_parts(world, rules, mind, memory, (&out, lost_price));
    walk + night * dark_share(world, mind, dark_min) / 1000
}

/// A walk home set off now from `here` as it perceives it ([`Out`]): the
/// light it sees, its load, nobody in its sight, its walk home far, its way
/// mostly under trees.
pub(super) fn walk_out(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    mind: &Mind,
) -> Out {
    let loaded = rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.lost.as_ref())
        .is_some_and(|l| {
            let can = u64::from(body.capacity_g(&rules.movement));
            can > 0 && u64::from(body.load_g()) * 100 >= can * u64::from(l.loaded_percent)
        });
    let seen = super::set_off_seen(world, rules, (id, here, camp));
    Out {
        walk: Some((light_seen(world, rules, here), loaded)),
        alone: super::sees_nobody(world, rules, (id, here)),
        far: night_far(world, rules, (body, here, camp), mind),
        woods: seen.woods,
    }
}

/// The risk its fears put on a night lying out at `here`, in per mille of
/// its day of need, the whole night ([`fear_parts`], by the night; 5
/// December 2026, one reading since D): alone (nobody lying with it), its
/// walk home far, under trees, as it perceives it here.
///
/// `night`: whom it would lie with here ([`worth::night_here`]), when the
/// caller counted it already; else counted here, once (the cost study of
/// 6 December 2026: [`out_kj`] counted it, then each belief again).
pub(super) fn night_out_risk(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    mind: &Mind,
    memory: &Store,
    night: Option<worth::Night>,
) -> i64 {
    if rules.needs.learning.is_none() || night_out_kinds(rules).is_empty() {
        return 0;
    }
    let night = night.unwrap_or_else(|| worth::night_here(world, rules, (id, mind), here));
    let out = Out {
        walk: None,
        alone: night.others == 0,
        far: night_far(world, rules, (body, here, camp), mind),
        woods: world.map().get(here) == Some(crate::map::Terrain::Forest),
    };
    fear_parts(world, rules, mind, memory, (&out, 0)).1
}

/// Whether lying at `here` is far from its camp: its walk home there is
/// the content's `lost.far_minutes` or more (the same « far » its
/// episodes note; a seer of a body a beast killed judges « far » so,
/// [`super::learning::seer_reads`]).
pub(super) fn night_far(
    world: &World,
    rules: &Content,
    (body, here, _camp): (&Body, Pos, Pos),
    mind: &Mind,
) -> bool {
    let far_minutes = rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.lost.as_ref())
        .map_or(u64::MAX, |l| u64::from(l.far_minutes));
    worth::walk_minutes(world, rules, body, mind.walk_home(rules, here)) >= far_minutes
}

/// The kinds of problem whose harm comes to a body lying out at night
/// (5 December 2026): a death by a beast (the learning's `beast`), the
/// placeholder of the real animals to come.
pub(super) fn night_out_kinds(rules: &Content) -> Vec<u8> {
    rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.beast.as_ref())
        .and_then(|b| rules.needs.problems.kind_of(&b.problem))
        .into_iter()
        .collect()
}

/// The minutes a walk of `walk_min` minutes at its day's pace walks in
/// the dark, `light_min` minutes of light left: the part past the light,
/// at its pace in the dark as it learnt it ([`Mind::night_pace`]; its
/// day's pace if it never walked in the dark). The walk home of [`plans`]
/// and a search of a way round in the dark (the dark weighed, 8 December
/// 2026) read it alike.
pub(super) fn dark_minutes(mind: &Mind, (walk_min, light_min): (u64, u64)) -> u64 {
    let pace = u64::from(mind.night_pace.unwrap_or(1000).clamp(1, 1000));
    walk_min.saturating_sub(light_min) * 1000 / pace
}

/// The share of the night ahead as `mind` knows it ([`night_ahead`]), in
/// per mille of the whole night, that `dark_min` minutes of walking in the
/// dark spend ([`dark_minutes`]): the measure its beliefs price a walk in
/// the dark by, as a night out by the hours out in it (6 December 2026).
pub(super) fn dark_share(world: &World, mind: &Mind, dark_min: u64) -> i64 {
    let (night_left, night_whole) = night_ahead(world, mind);
    let per_minute = (world.calendar().ticks_per_day() / 1440).max(1);
    let ticks = dark_min * per_minute;
    i64::try_from(ticks.min(night_left) * 1000 / night_whole.max(1)).unwrap_or(1000)
}

/// The night ahead of a body as it knows it (its [`super::Sky`], never the
/// calendar), in ticks: what is left of it and its whole length. By day,
/// the whole night lies ahead; in the night, the night it last lived less
/// what passed since it saw the sky darken. A body that never lived a
/// night counts one tick of a night of one: a night out is the whole.
pub(super) fn night_ahead(world: &World, mind: &Mind) -> (u64, u64) {
    let whole = mind.sky.night_ticks().max(1);
    let now = world.tick().0;
    let left = match (mind.sky.dusk, mind.sky.dawn) {
        (Some(dusk), dawn) if dawn.is_none_or(|d| dusk > d) => {
            whole.saturating_sub(now.saturating_sub(dusk))
        }
        _ => whole,
    };
    (left, whole)
}

/// What a night lying out at `here` costs `id` against its night at home,
/// in kilojoules of its day (the one weighing, 5 December 2026): the
/// company and family it would lack lying here ([`worth::night_here`])
/// beyond what it would lack at home, read alike, and the risk its
/// beliefs put on a night out here ([`night_out_risk`]), by its caution.
/// A place it would gather at and lie at tonight is priced as here: whom
/// it would lie with there, it does not know. `u64::MAX` (no such plan):
/// the frame off.
///
/// A child that lives by another's voice lies not out by choice (D69,
/// step 3): `u64::MAX` too, but while its search of a way round home goes
/// on (the dark weighed, 8 December 2026; the project lead: « encore une
/// règle écrite… Il va falloir réfléchir à un système »). Then its night
/// out is priced, and what it weighs going on against: the same, and the
/// law of attachment, its figure lying elsewhere tonight (« ma figure dort
/// là-bas »): its force ([`super::attachment_force_in`]), the alarm whole
/// in the dark. Before, its price was without end, and the light written
/// cut its search instead. Computed only then: its walks by day are
/// weighed as before.
pub(super) fn out_kj(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
    memory: &Store,
) -> u64 {
    if !rules.needs.worth.on() {
        return u64::MAX;
    }
    let child = rules.needs.pooling.on()
        && super::voiced_by_other(
            world,
            rules,
            (body, mind),
            false,
            u64::from(rules.needs.pooling.fed_until_years) * 1000,
        );
    let searching_home = mind.detour.is_some_and(|d| d.goal == mind.ways.home);
    if child && !searching_home {
        return u64::MAX;
    }
    let attached = if child && figure_away(world, rules, (mind, here)) {
        super::attachment_force_in(world, rules, (body, mind), too_dark(world, rules, here)).max(0)
    } else {
        0
    };
    let night = worth::night_here(world, rules, (id, mind), here);
    let at_home = worth::night_here(world, rules, (id, mind), mind.ways.home);
    let lack = |n| i64::try_from(worth::night_ties(rules, mind.sociable, n)).unwrap_or(0);
    let ties = (lack(night) - lack(at_home)).max(0);
    let risk = night_out_risk(
        world,
        rules,
        (id, body, here, mind.ways.home),
        mind,
        memory,
        Some(night),
    ) * caution_percent(rules, mind.will)
        / 100;
    let permille = u64::try_from(ties + risk + attached).unwrap_or(0);
    permille * need_kj_per_day(rules, body) / 1000
}

/// Whether `mind`'s attachment figure, alive, would lie elsewhere than
/// with it tonight were it to lie at `here`: not within the fire's reach
/// of it (`trials.imitate_tiles`, whom it would lie with,
/// [`worth::night_here`]).
fn figure_away(world: &World, rules: &Content, (mind, here): (&Mind, Pos)) -> bool {
    let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
    // Where it sees it, else where it last saw it (E4, 12 December 2026).
    super::figure_of(world, mind)
        .and_then(|f| world.body(f))
        .filter(|f| {
            f.condition().vitality.points() > 0
                && within(f.pos(), here, super::sight_at(world, rules, here))
        })
        .map(crate::Body::pos)
        .or(mind.figure_seen)
        .is_some_and(|at| !within(at, here, reach))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{Map, Terrain};
    use crate::memory::Suspect;
    use crate::time::Calendar;

    #[test]
    fn a_fear_accuses_a_night_out_when_all_it_suspects_that_says_something_holds() {
        // D (15 December 2026, one reading of beliefs): as its count counts
        // an occasion. A belief of beasts suspecting « alone » and « far »
        // accuses a night lying alone and far, not one in company or near;
        // the light one set off in says nothing of a night lying, and does
        // of a walk; a belief that suspects nothing accuses every night.
        let rules = Content::sample();
        let world = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(8, 8, Terrain::Grass),
        );
        let suspect = |clue| Suspect { clue, kind: 0 };
        let lying = |alone, far| Out {
            walk: None,
            alone,
            far,
            woods: false,
        };
        let beasts = [suspect(Clue::Alone), suspect(Clue::Walk(1))];
        assert!(accuses(&world, &rules, &beasts, lying(true, true)));
        assert!(
            !accuses(&world, &rules, &beasts, lying(false, true)),
            "in company"
        );
        assert!(
            !accuses(&world, &rules, &beasts, lying(true, false)),
            "near"
        );
        let dark = [suspect(Clue::Alone), suspect(Clue::SetOffLight(2))];
        assert!(
            accuses(&world, &rules, &dark, lying(true, true)),
            "the light says nothing of lying"
        );
        let walking = |light| Out {
            walk: Some((light, false)),
            ..lying(true, true)
        };
        assert!(accuses(&world, &rules, &dark, walking(2)));
        assert!(
            !accuses(&world, &rules, &dark, walking(1)),
            "set off in more light"
        );
        assert!(
            accuses(&world, &rules, &[], lying(false, false)),
            "suspects nothing"
        );
    }
}
