//! What a choice is worth (D61; the project lead, 30 November 2026:
//! "avant d'agir, chacun compare ce qu'il espère y gagner, ce que ça lui
//! coûtera et ce qu'il risque, selon ce qu'il veut à ce moment-là et dans
//! l'état où il est, fatigué ou effrayé. Après coup, il juge avec les
//! mêmes poids").
//!
//! One frame, two readers. At the trip's choice ([`super::trip_turn`])
//! each option is worth its gain hoped less its cost less its risk, in
//! per mille of a day of need; the balance of staying out against going
//! home moves the will's chance by the content's curve, so that each body
//! keeps its own inclination and a weight at zero changes nothing. The
//! judge of a trial ([`super::judge`]) takes from the days it lived the
//! same costs and the same lacks, by the same weights.
//!
//! - **Gain**: the company and the family it would sleep with
//!   ([`night_ties`]: what it would lack, the weights a move is chosen
//!   with, by its sociability); the food it sees around it (an hour of the
//!   best plant in sight, the objective's piece, weight at zero).
//! - **Cost**: the walk home, now in the state it is in, or after a night
//!   of rest ([`walk_cost`]): the same walk costs more to a tired body. The
//!   day's other work is taken as the same whatever it chooses.
//! - **Risk**: nothing yet; it comes with fear, the next piece.
//!
//! What it knows, no more: its own state (an evident one), what it sees
//! around it (who lies within the fire's reach, the food in sight), and
//! who slept at its fire the last night it slept at home.

use crate::content::Content;
use crate::map::Pos;
use crate::{Body, BodyId, World};

use super::{Mind, need_kj_per_day, paced_cm, tile_umin, within};

/// A choice's worth, in per mille of a day of need (D61).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Worth {
    /// What it hopes to gain.
    pub gain: i64,
    /// What it will cost.
    pub cost: i64,
    /// What it risks (nothing yet: fear comes next).
    pub risk: i64,
}

impl Worth {
    /// Its gain less its cost less its risk.
    pub fn value(self) -> i64 {
        self.gain - self.cost - self.risk
    }
}

/// The members of its family a body lies apart from a night (D61, as
/// D56's `family_left` counts them for a move).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Apart {
    /// Its living spouse lies elsewhere.
    pub spouse: bool,
    /// Its living children under sixteen who lie elsewhere.
    pub children: u32,
}

/// Who a body would sleep with, as it knows it: the others within the
/// fire's reach and whether its spouse is among them; its family apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Night {
    /// The others with it.
    pub others: u32,
    /// Its spouse among them.
    pub spouse_here: bool,
    /// Its family apart.
    pub apart: Apart,
}

/// What a night lacks a body of sociability `sociable` in company and in
/// family, in per mille of a day of need (D61; with D50's weights of
/// 30 November 2026, the project lead: "On va faire rentrer le poids de
/// la famille. Il y a aussi le poids de la solitude. Certains qui aiment
/// bien la solitude auront plus de facilité à dormir dehors, mais ceux qui
/// n'aiment pas vont plus rentrer chez eux"). The weights a move is
/// chosen with: the company too few others leave it lacking, its spouse
/// counting `company.spouse_counts` companions
/// ([`crate::content::Company::lacking_hundredths`]); each member of its
/// family apart, its spouse `family.spouse_permille`, each young child
/// `family.child_permille`. Each part by its weight in the frame
/// (`worth.company_percent`, `worth.family_percent`): zero, nothing.
pub(super) fn night_ties(rules: &Content, sociable: u8, night: Night) -> u64 {
    let (company, family, worth) = (
        &rules.needs.company,
        &rules.needs.family,
        &rules.needs.worth,
    );
    let alone = if worth.company_percent == 0 {
        0
    } else {
        let mut hundredths = u64::from(night.others) * 100;
        if night.spouse_here {
            hundredths += u64::from(company.spouse_counts.saturating_sub(1)) * 100;
        }
        company.lacking_hundredths(sociable, hundredths) * u64::from(worth.company_percent) / 100
    };
    let apart = if worth.family_percent == 0 {
        0
    } else {
        let spouse = if night.apart.spouse {
            u64::from(family.spouse_permille)
        } else {
            0
        };
        (spouse + u64::from(family.child_permille) * u64::from(night.apart.children))
            * u64::from(worth.family_percent)
            / 100
    };
    alone + apart
}

/// Whether the frame weighs the family or the company at all.
pub(super) fn weighs_ties(rules: &Content) -> bool {
    let worth = &rules.needs.worth;
    worth.on() && (worth.family_percent > 0 || worth.company_percent > 0)
}

/// What `id` standing at `here` would sleep with if it lay here tonight:
/// the others it sees within the fire's reach (`trials.imitate_tiles`),
/// its spouse among them or not, its young children here or not.
pub(super) fn night_here(world: &World, rules: &Content, id: BodyId, here: Pos) -> Night {
    let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
    let spouse = world.body(id).and_then(Body::spouse);
    let mut night = Night::default();
    let mut spouse_alive = false;
    for b in world.bodies() {
        if b.id() == id || b.condition().vitality.points() == 0 {
            continue;
        }
        let near = within(b.pos(), here, reach);
        let infant = world.is_infant(b, rules);
        if near && !infant {
            night.others += 1;
        }
        if Some(b.id()) == spouse {
            spouse_alive = true;
            night.spouse_here = near;
        }
        let child =
            (b.mother() == Some(id) || b.father() == Some(id)) && world.age_milli(b) < 16_000;
        if child && !near {
            night.apart.children += 1;
        }
    }
    night.apart.spouse = spouse_alive && !night.spouse_here;
    night
}

/// The minutes of walking `tiles` takes `body` at its pace on the
/// reference ground (a game minute a 1,440th of the game day).
pub(super) fn walk_minutes(world: &World, rules: &Content, body: &Body, tiles: u64) -> u64 {
    let cm = paced_cm(rules, body, rules.movement.walk_speed_cm_per_s);
    tiles.saturating_mul(tile_umin(world, cm)) / 1_000_000
}

/// What walking `minutes` costs a body starting with a need for sleep of
/// `sleep` points and a tiredness of `tired` points, in per mille of a day
/// of need (D61): each hour `worth.walk_permille_per_hour`, and
/// `worth.tired_permille_per_hour` more at full fatigue felt
/// ([`crate::content::Worth::felt`]), in proportion below; the fatigue
/// felt taken halfway between its start and its end, both gauges rising
/// as the body walks.
pub(super) fn walk_cost(rules: &Content, (sleep, tired): (u32, u32), minutes: u64) -> i64 {
    let worth = &rules.needs.worth;
    if worth.walk_permille_per_hour == 0 && worth.tired_permille_per_hour == 0 {
        return 0;
    }
    let rise = |per_day: u32, from: u32| {
        let up = u64::from(per_day) * minutes / 1_440;
        u32::try_from((u64::from(from) + up).min(100)).unwrap_or(100)
    };
    let walking = rules.needs.tiredness.as_ref().map_or(0, |t| t.walk_per_day);
    let start = worth.felt(sleep, tired);
    let end = worth.felt(
        rise(rules.needs.fatigue_per_day_awake, sleep),
        rise(walking, tired),
    );
    let per_hour = u64::from(worth.walk_permille_per_hour) * 100
        + u64::from(worth.tired_permille_per_hour) * u64::from(start + end) / 2;
    i64::try_from(minutes * per_hour / 6_000).unwrap_or(i64::MAX)
}

/// The tiredness `body` will wake with after tonight's sleep (its need for
/// sleep spent): what it has now less a night's rest asleep, the night as
/// long as the season's.
pub(super) fn rested(world: &World, rules: &Content, body: &Body) -> u32 {
    let Some(tiredness) = &rules.needs.tiredness else {
        return 0;
    };
    let night_percent = 100u64.saturating_sub(u64::from(
        rules.needs.night_from_percent.get(world.time().season),
    ));
    let rest = u64::from(tiredness.rest_asleep_per_day) * night_percent / 100;
    u32::try_from(u64::from(body.condition().tiredness.points()).saturating_sub(rest)).unwrap_or(0)
}

/// What the trip's choice weighs, staying out against going home (D61):
/// both options' worth and the fatigue it feels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct TripWorth {
    /// Going home now.
    pub home: Worth,
    /// Staying out (or going on) tonight, home after a night's rest.
    pub out: Worth,
    /// The fatigue it feels now, 0 to 100.
    pub felt: u32,
}

impl TripWorth {
    /// Staying out's worth less going home's.
    pub fn balance(self) -> i64 {
        self.out.value() - self.home.value()
    }
}

/// The worth of going home now and of staying out tonight for `body` at
/// `here`, `home_tiles` from its home (D61). The walk home costs what it
/// costs now, or after tonight's rest ([`walk_cost`], [`rested`]); the
/// night is worth what it would lack it, here with whom it sees, at home
/// with whom it slept the last night it slept there ([`Mind::home_night`]);
/// the food it sees (`food_kj`, an hour of the best plant in sight) by
/// `worth.food_percent`. The walk back from farther after going on is not
/// counted, nor the food hoped beyond: the objective's piece.
pub(super) fn trip_worth(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
    (home_tiles, food_kj): (u64, Option<u64>),
) -> TripWorth {
    let c = body.condition();
    let (sleep, tired) = (c.fatigue.points(), c.tiredness.points());
    let minutes = walk_minutes(world, rules, body, home_tiles);
    let mut trip = TripWorth {
        felt: rules.needs.worth.felt(sleep, tired),
        ..TripWorth::default()
    };
    trip.home.cost = walk_cost(rules, (sleep, tired), minutes);
    trip.out.cost = walk_cost(rules, (0, rested(world, rules, body)), minutes);
    if weighs_ties(rules) {
        let out = night_here(world, rules, id, here);
        let at_home = mind.home_night.unwrap_or(out);
        let lack = |night| i64::try_from(night_ties(rules, mind.sociable, night)).unwrap_or(0);
        trip.out.gain -= lack(out);
        trip.home.gain -= lack(at_home);
    }
    let food = u64::from(rules.needs.worth.food_percent);
    if food > 0
        && let Some(kj) = food_kj
    {
        let need = need_kj_per_day(rules, body).max(1);
        trip.out.gain += i64::try_from(kj * 1000 / need * food / 100).unwrap_or(0);
    }
    trip
}

/// What a day's effort cost, in per mille of a day of need (D61): the
/// same weights as a walk's ([`walk_cost`]) over its ticks of effort and
/// the fatigue felt over them ([`World::effort_today`]).
pub(super) fn toil_of(world: &World, rules: &Content, effort: crate::Effort) -> u64 {
    let (ticks, felt) = (effort.ticks, effort.felt);
    let worth = &rules.needs.worth;
    let per_day = world.calendar().ticks_per_day().max(1);
    let hours_x100 = u64::from(worth.walk_permille_per_hour) * 100 * u64::from(ticks)
        + u64::from(worth.tired_permille_per_hour) * felt;
    hours_x100 * 24 / per_day / 100
}

/// The game minutes of a step of the walk, looked at for a rest (D61).
const STEP_MINUTES: u64 = 15;

/// The minutes a rest is weighed by, and the longest weighed.
const REST_STEP_MINUTES: u64 = 10;

/// What a tired body on a walk weighs (D61; the project lead, 1 December
/// 2026: the tiredness "doit fluctuer et être un danger rapidement, mais
/// aussi très facilement redescendre avec le sommeil et le repos").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pause {
    /// Sitting `minutes` now, then walking, takes less time than walking
    /// on slowed: it rests.
    Rest {
        /// How long it rests, in game minutes.
        minutes: u64,
    },
    /// Walking on takes no longer; looked at again after `again_in` game
    /// minutes of walk, when a rest would win, if ever before it arrives.
    Walk {
        /// When to look again, in game minutes of walk.
        again_in: Option<u64>,
    },
}

/// The rest, in game minutes, that makes a walk of `full` rested minutes
/// from `tired` points shortest, rest and walk counted together (0: none
/// shortens it), and that total. As the project lead put it (1 December
/// 2026): going on now at its slowed pace, against sitting a while then
/// going on at the pace it has once rested; neither counts the tiredness
/// the walk will bring back (both alike: no foresight).
fn best_rest(pace: &dyn Fn(u32) -> u64, resting: u64, tired: u32, full: u64) -> (u64, u64) {
    let walk = |t: u32| (full * 100).div_ceil(pace(t).max(1));
    let mut best = (0, walk(tired));
    if resting == 0 {
        return best;
    }
    // Rested to nothing in this many minutes: no use resting longer.
    let to_zero = (u64::from(tired) * 1_440).div_ceil(resting);
    let mut rest = REST_STEP_MINUTES;
    while rest < to_zero + REST_STEP_MINUTES {
        let after = u64::from(tired).saturating_sub(resting * rest / 1_440);
        let total = rest + walk(u32::try_from(after).unwrap_or(0));
        if total < best.1 {
            best = (rest, total);
        }
        rest += REST_STEP_MINUTES;
    }
    best
}

/// Whether `body`, with `full` game minutes of walk left at its rested
/// pace and carrying `load_g`, rests now or walks on (D61): the frame's
/// cost in time, two options, the same arrival. Going on now at its
/// slowed pace, its tiredness rising as it walks; or sitting a while,
/// its tiredness falling at rest awake, then going on faster. It rests
/// when that arrives sooner. No threshold: a pause, a halt halfway or
/// none come of the comparison. Walking on, it looks again at the first
/// point of its walk where a rest would win.
pub(super) fn pause_or_walk(rules: &Content, body: &Body, full: u64) -> Pause {
    let Some(tiredness) = &rules.needs.tiredness else {
        return Pause::Walk { again_in: None };
    };
    let c = body.condition();
    let rested = u64::from(c.pace_at(&rules.needs, 0)).max(1);
    let pace = |t: u32| u64::from(c.pace_at(&rules.needs, t)) * 100 / rested;
    let walking = u64::from(
        tiredness
            .effort_per_day(
                (true, false, false),
                (body.load_g(), rules.movement.carry_capacity_g),
            )
            .unwrap_or(0),
    );
    let resting = u64::from(tiredness.rest_awake_per_day);
    let tired = c.tiredness.points();
    let (rest, _) = best_rest(&pace, resting, tired, full);
    if rest > 0 {
        return Pause::Rest { minutes: rest };
    }
    // Where along the walk would a rest first win? Looked at every
    // quarter of an hour of walk.
    let mut walked = 0;
    let mut t = tired;
    let mut left = full;
    while left > 0 {
        let step = STEP_MINUTES;
        // The rested minutes a quarter of an hour covers from `t`, and the
        // tiredness it adds.
        let covered = (pace(t) * step / 100).clamp(1, left);
        walked += step;
        left -= covered;
        t = u32::try_from((u64::from(t) + walking * step / 1_440).min(100)).unwrap_or(100);
        if left > 0 && best_rest(&pace, resting, t, left).0 > 0 {
            return Pause::Walk {
                again_in: Some(walked),
            };
        }
    }
    Pause::Walk { again_in: None }
}
