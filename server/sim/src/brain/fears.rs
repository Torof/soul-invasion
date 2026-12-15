//! The fears of the night learnt by their count (P, the night weighed, 12
//! December 2026; the project lead's yes of 8 December to the objectives'
//! synthesis, § 9: « les peurs ne sont pas encore apprises »).
//!
//! Before, a belief of the dark or of the beasts weighed its strength, the
//! gravest episode it came from (100, 60 or 30 points), × `fear_tenths`:
//! a tenth lost night added nothing, a hundred walks home in the dark
//! without harm took nothing away, and it weighed the same whatever the
//! bad cost. Now each keeps D66's count ([`Tally`]): its occasions, in the
//! circumstances it accuses (done) or not, gone well or badly, lived and
//! heard apart.
//!
//! - **The dark**: a walk that ends in the dark is an occasion; home, it
//!   went well; lost, badly ([`super::learning::lost_mark`]).
//! - **The beasts**: a night lain out of its camp and lived through is a
//!   good occasion; a body a beast killed, seen, a bad one, read on the
//!   scene ([`super::learning::beast_mark`]).
//! - **Told**: a belief told at the fire carries its count, heard at the
//!   count's `heard_percent` × the credit in the teller (D66, Yaniv 2004),
//!   one source; the founders hold the tradition's count as heard.
//!
//! Its weight on a plan is the share of its occasions in those
//! circumstances that went badly × what the bad costs: the dark, the night
//! out it then lies (its own weighing's price of lying out against home);
//! the beasts, its own death (`fears.death_cycles`, counted as a loss,
//! `moving.loss_percent`). It fades as the belief does: whole
//! `whole_seasons` from its renewal, then half. Nothing names a fear's
//! size: it is what was lived and told.
//!
//! Lightness: a count (48 bytes) on each belief held; an occasion walks
//! the beliefs of its kind.

use super::causes::{DONE_BAD, DONE_GOOD, NOT_BAD, NOT_GOOD, Tally};
use super::learning::Held;
use super::{
    Brains, HOME_TILES, Mind, News, NightLived, World, season_of_day, today, today_u32, too_dark,
    within,
};
use crate::BodyId;
use crate::content::Content;
use crate::memory::{Clue, Record, Store, Suspect};

/// A count's whole occasion, in its cells' hundredths.
const WHOLE: u64 = 100;

/// Whether the fears of the night are counted ([`crate::content::Fears`]).
pub(super) fn on(rules: &Content) -> bool {
    rules
        .needs
        .learning
        .as_ref()
        .is_some_and(|l| l.fears.is_some())
}

/// Whether `kind` is a fear of the night counted: `Some(true)` the beasts,
/// `Some(false)` the dark; `None` any other, or the count off.
pub(super) fn night_kind(rules: &Content, kind: u8) -> Option<bool> {
    let learning = rules.needs.learning.as_ref()?;
    learning.fears.as_ref()?;
    let of = |problem: &str| rules.needs.problems.kind_of(problem);
    if learning.lost.as_ref().and_then(|l| of(&l.problem)) == Some(kind) {
        return Some(false);
    }
    if learning.beast.as_ref().and_then(|b| of(&b.problem)) == Some(kind) {
        return Some(true);
    }
    None
}

/// Whether a belief of `kind` keeps D66's count: every belief a mark
/// leaves, when the fears are counted (lot D2, 13 December 2026: the law
/// of the instant is the law of every mark; before, the fears of the
/// night and the burn alone, each named).
pub(super) fn counted(rules: &Content, _kind: u8) -> bool {
    on(rules)
}

/// A count heard weighs this share of a lived one, in per cent (D66's
/// `causes.heard_percent`; without the count's rules, 30, its value).
fn heard_percent(rules: &Content) -> u64 {
    rules
        .needs
        .causes
        .as_ref()
        .map_or(30, |c| u64::from(c.heard_percent))
}

fn cell(value: u64) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// The tradition's count of a starting belief, `bad` and `good`
/// occasions in its circumstances, held as heard.
pub(super) fn tradition(rules: &Content, (bad, good): (u32, u32)) -> Tally {
    let share = heard_percent(rules);
    let mut count = Tally::default();
    count.heard[DONE_BAD] = cell(u64::from(bad) * share);
    count.heard[DONE_GOOD] = cell(u64::from(good) * share);
    count
}

/// The count `told` as a listener of `credit` holds it: the teller's whole
/// count (what it lived and what it heard) × `heard_percent` × the credit,
/// its own heard count replaced (one source); and what the bad cost the
/// teller as it felt it, at the same share (lot D2: « j'ai eu mal sept
/// journées » is heard, not felt; only the lived gives the whole price).
pub(super) fn heard(rules: &Content, told: &Tally, credit: u8) -> Tally {
    let share = heard_percent(rules) * u64::from(credit);
    let mut count = Tally::default();
    for i in 0..4 {
        let whole = u64::from(told.lived[i]) * WHOLE + u64::from(told.heard[i]);
        count.heard[i] = cell(whole * share / 10_000);
    }
    count.felt = u32::try_from(u64::from(told.felt) * share / 10_000).unwrap_or(u32::MAX);
    count
}

/// A belief of `kind` told with `told` as a listener of `credit` holds
/// it: its count heard if a fear of the night or the burn ([`heard`],
/// [`counted`]), else `None`.
pub(super) fn told_count(rules: &Content, kind: u8, told: &Tally, credit: u8) -> Option<Tally> {
    counted(rules, kind).then(|| heard(rules, told, credit))
}

/// The news of `what` `body` lived in its night.
pub(super) fn news(body: BodyId, what: NightLived, at: u64) -> News {
    News::Night { body, what, at }
}

/// The share of its occasions in the circumstances it accuses that went
/// badly, in per mille; `None` with no such occasion.
pub(super) fn chance_permille(count: &Tally) -> Option<i64> {
    let at = |i: usize| u64::from(count.lived[i]) * WHOLE + u64::from(count.heard[i]);
    let (bad, good) = (at(DONE_BAD), at(DONE_GOOD));
    let all = bad + good;
    (all > 0).then(|| i64::try_from(bad * 1000 / all).unwrap_or(1000))
}

/// What a fear's cause adds to its bad, in per mille (block 4, 15
/// December 2026, D59 and D66 amended; Rescorla 1968): the share of its
/// occasions gone badly when what it accuses was there, less the share
/// when it was not, compared within its circumstances as D66 compares a
/// deed ([`Tally::compared`], the count's fall reads the same contrast,
/// [`cleared`]); with nothing compared yet, the share when it was there
/// alone; never under zero. `None` with no occasion it accuses.
pub(super) fn contrast_permille(count: &Tally) -> Option<i64> {
    let chance = chance_permille(count)?;
    // The share of good occasions done less not done: the bad's, turned.
    Some(count.compared().map_or(chance, |good| -good).max(0))
}

/// Whether a fear's count clears its cause (block 4, 15 December 2026,
/// D59 and D66 amended): D66's fall law read for a bad — both sides
/// counted `causes.each_side` times or more, and the bad coming as often
/// without what it accuses as with it, or more, within its circumstances
/// ([`Tally::compared`]): nothing for nothing does not fall (Rescorla
/// 1968: no contrast, no cause). A rare bad seldom met is no contrast
/// gone: a count too small to show its difference ([`Tally::mixed`])
/// keeps it. Before, three episodes without its suspects made it fall
/// whatever the count.
pub(super) fn cleared(rules: &Content, count: &Tally) -> bool {
    let Some(causes) = rules.needs.causes.as_ref() else {
        return false;
    };
    let (done, not) = count.sides();
    let need = u64::from(causes.each_side) * WHOLE;
    if done < need || not < need {
        return false;
    }
    count.compared().is_some_and(|good| good >= 0)
}

/// What a fear `held` puts on a plan whose bad costs `price` per mille of
/// a day of need: what its cause adds to the bad ([`contrast_permille`])
/// × the price, half once its belief is older than its whole seasons
/// (D59's fading).
pub(super) fn weight(world: &World, rules: &Content, held: &Held, price: i64) -> i64 {
    let Some(chance) = contrast_permille(&held.count) else {
        return 0;
    };
    let w = chance * price.max(0) / 1000;
    let whole = rules.needs.learning.as_ref().map_or(u32::MAX, |l| {
        l.belief_days(world.calendar().days_per_cycle()).0
    });
    if today_u32(world).saturating_sub(held.renewed) >= whole {
        w / 2
    } else {
        w
    }
}

/// What its own death weighs to a body, in per mille of a day of need:
/// `fears.death_cycles` cycles of days of need, counted as a loss
/// (`moving.loss_percent`).
pub(super) fn death_permille(world: &World, rules: &Content) -> i64 {
    let cycles = rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.fears.as_ref())
        .map_or(0, |f| i64::from(f.death_cycles));
    let days = i64::from(world.calendar().days_per_cycle());
    let loss = i64::from(rules.needs.moving.loss_percent.max(100));
    cycles * days * 1000 * loss / 100
}

/// `x` millionths to the power `hundredths` / 100, in millionths
/// (`x` at most a million): the whole powers multiplied, the fraction bit
/// by bit by square roots, in integers (the same on every machine).
pub(super) fn power_millionths(x: u64, hundredths: u32) -> u64 {
    const ONE: u128 = 1 << 40;
    let x = u128::from(x.min(1_000_000)) * ONE / 1_000_000;
    let mut out = ONE;
    for _ in 0..hundredths / 100 {
        out = out * x / ONE;
    }
    let (mut frac, mut root) = (hundredths % 100, x);
    for _ in 0..24 {
        if frac == 0 {
            break;
        }
        root = (root * ONE).isqrt();
        frac *= 2;
        if frac >= 100 {
            frac -= 100;
            out = out * root / ONE;
        }
    }
    u64::try_from(out * 1_000_000 / ONE).unwrap_or(u64::MAX)
}

/// What a pain of `pain` (0 to 100) costs as it is felt, in per mille of
/// a day of need (lot D2, 13 December 2026; the project lead: « la
/// douleur, c'est une jauge à part… à 90 ou 100, c'est la peur de la
/// mort »): its own death ([`death_permille`]) × the pain's share of the
/// gauge to the power `pain.price_exponent_hundredths` (Stevens's power
/// law; Price et al. 1983: unpleasantness grows as heat pain's intensity
/// to the power 1.81). At the top of the gauge it is its own death: no
/// gain buys it, from the curve alone. 0 without the content's `pain` or
/// the fears' count.
pub(super) fn pain_price(world: &World, rules: &Content, pain: u8) -> i64 {
    let Some(law) = rules.needs.pain.as_ref() else {
        return 0;
    };
    let share = power_millionths(
        u64::from(pain.min(100)) * 10_000,
        law.price_exponent_hundredths,
    );
    death_permille(world, rules) * i64::try_from(share).unwrap_or(i64::MAX) / 1_000_000
}

/// What its learnt beliefs put on standing on a tile it sees burning, or
/// on lying down there to sleep (`lying`: its beliefs that accuse being
/// asleep there count too) (block 2, lot L3, round 3; the project lead,
/// 13 December 2026:
/// « faire des erreurs, du danger, se tromper, se brûler… garder
/// potentiellement des erreurs »): the gravest of its beliefs, whatever
/// their problem, that accuse what a step there holds (every suspect
/// among: something burning underfoot, this season), its count's share of
/// occasions gone badly × what the bad cost as it felt it (lot D2: the
/// pain's price, [`weight`]). No ban: 0 for one who has not learnt it (a
/// first burn, a child, one never told), and nothing seen burning carries
/// nothing (the dark hides embers beyond their glow).
pub(super) fn underfoot_cost(
    world: &World,
    rules: &Content,
    (mind, memory): (&Mind, &Store),
    lying: bool,
) -> i64 {
    if !on(rules) {
        return 0;
    }
    let season = Clue::Season(season_of_day(world, today(world)));
    let clues = if lying {
        vec![Clue::Underfoot, Clue::Asleep, season]
    } else {
        vec![Clue::Underfoot, season]
    };
    mind.learner
        .beliefs
        .iter()
        .filter(|h| h.count.felt > 0)
        .filter(|h| {
            matches!(memory.get(h.access.record),
                Some(Record::Belief { suspects, .. }) if among(suspects, &clues))
        })
        .map(|h| weight(world, rules, h, i64::from(h.count.felt)))
        .max()
        .unwrap_or(0)
}

/// What its learnt beliefs put on its hands (block 4, 15 December 2026;
/// the coordinator: « the hands read the burn belief exactly as the feet
/// already do »): each belief, whatever its problem, that accuses a thing
/// held, with its suspects and its weight, its count's share of occasions
/// gone badly × what the bad cost as it felt it ([`weight`], as
/// [`underfoot_cost`] reads it); and what the body is in now: the season,
/// and something burning under its feet when it sees it. Read at its
/// thought, its hands price each gesture by them ([`hands_price`]). Empty
/// for one who has not learnt it: no ban, no lesson but the count's.
pub(super) fn hands_fears(
    world: &World,
    rules: &Content,
    (mind, memory): (&Mind, &Store),
    here: crate::Pos,
) -> (Vec<(Vec<Clue>, i64)>, Vec<Clue>) {
    if !on(rules) {
        return (Vec::new(), Vec::new());
    }
    let fears: Vec<(Vec<Clue>, i64)> = mind
        .learner
        .beliefs
        .iter()
        .filter(|h| h.count.felt > 0)
        .filter_map(|h| match memory.get(h.access.record) {
            Some(Record::Belief { suspects, .. })
                if suspects.iter().any(|s| matches!(s.clue, Clue::Held(_))) =>
            {
                let w = weight(world, rules, h, i64::from(h.count.felt));
                (w > 0).then(|| (suspects.iter().map(|s| s.clue).collect(), w))
            }
            _ => None,
        })
        .collect();
    if fears.is_empty() {
        return (fears, Vec::new());
    }
    let mut now = vec![Clue::Season(season_of_day(world, today(world)))];
    if burning_seen(world, rules, here, here).is_some() {
        now.push(Clue::Underfoot);
    }
    (fears, now)
}

/// What the beliefs of `fears` put on a gesture that has its hands hold
/// things of the kinds `held`, the body in the circumstances `now`
/// ([`hands_fears`]): the gravest of those whose every suspect is among
/// them, in per mille of a day of need; 0 when none.
pub(super) fn hands_price(fears: &[(Vec<Clue>, i64)], now: &[Clue], held: &[u16]) -> i64 {
    fears
        .iter()
        .filter(|(suspects, _)| {
            suspects.iter().all(|c| match c {
                Clue::Held(k) => held.contains(k),
                c => now.contains(c),
            })
        })
        .map(|&(_, w)| w)
        .max()
        .unwrap_or(0)
}

/// Whether a body at `here` sees `tile` burning, and in flames
/// (`Some(true)`) or embers: the ground, or a thing lying there. An
/// evident perception (2 December 2026): flames within its sight, embers
/// within their glow ([`crate::burning::FireLight::ember_seen_tiles`]).
pub(super) fn burning_seen(
    world: &World,
    rules: &Content,
    here: crate::Pos,
    tile: crate::Pos,
) -> Option<bool> {
    let things = world
        .items_near(tile, 0)
        .iter()
        .filter(|i| i.pos() == Some(tile))
        .filter_map(|i| world.burning(i.id()))
        .max();
    let flames = world.ground_burning(tile).into_iter().chain(things).max()?;
    let reach = if flames {
        world.sight_tiles_at(here, rules)
    } else {
        rules
            .burning
            .as_ref()
            .map_or(0, |b| b.light.ember_seen_tiles)
    };
    within(here, tile, i32::try_from(reach).unwrap_or(i32::MAX)).then_some(flames)
}

/// An occasion of the fear `kind` for `id`: each belief of it `mind` holds
/// counts it, done when `accused` says its suspects held, gone `bad` (of
/// `price` as felt, lot D2) or well, in today's season (D66's
/// circumstance). A fear of the night is told as news of the night; any
/// other is counted the same, without it.
pub(super) fn occasion(
    world: &World,
    rules: &Content,
    (id, mind, memory): (BodyId, &mut Mind, &Store),
    (kind, bad, price): (u8, bool, u32),
    mut accused: impl FnMut(&[Suspect]) -> bool,
    news: &mut Vec<News>,
) {
    if !counted(rules, kind) {
        return;
    }
    let beast = night_kind(rules, kind);
    let season = usize::from(season_of_day(world, today(world)));
    for held in mind.learner.beliefs.iter_mut().filter(|h| h.kind == kind) {
        let Some(Record::Belief { suspects, .. }) = memory.get(held.access.record) else {
            continue;
        };
        let done = accused(suspects);
        let at = match (done, bad) {
            (true, false) => DONE_GOOD,
            (true, true) => DONE_BAD,
            (false, false) => NOT_GOOD,
            (false, true) => NOT_BAD,
        };
        if bad {
            held.count.live_bad(at, season, price);
        } else {
            held.count.live(at, season);
        }
        if let Some(beast) = beast {
            news.push(News::Night {
                body: id,
                what: NightLived::Fear { beast, done, bad },
                at: world.tick().0,
            });
        }
    }
}

/// The law of the instant (lot D2, 13 December 2026; D59 and D66
/// amended): `id` lived a mark of `kind` gone badly, of `price` as felt,
/// holding no belief of it. What was there at the mark's instant
/// (`instant`, as its senses read it then; the season is the count's
/// stratum, never a cause, D66's list (a)) is held at once as its own
/// belief, of `strength`, its count born of this occasion done and gone
/// badly: a strong pain learns at once, a small one little (Annau and
/// Kamin 1961), and what was there only before (the meal of yesterday,
/// the camp) is left to D59's slow noticing (Cohen 1968: the later the
/// harm after the act, the less it teaches). Nothing names a cause.
/// Nothing when a belief of `kind` it holds accuses what was there (its
/// occasion is counted on it; block 4, 15 December 2026: one belief a
/// cause, before one a problem), nothing was there at the instant, or the
/// fears are not counted.
pub(super) fn born_at_instant(
    world: &World,
    rules: &Content,
    (id, mind, memory): (BodyId, &mut Mind, &mut Store),
    (kind, instant, price, strength): (u8, &[Clue], u32, u8),
    news: &mut Vec<News>,
) -> Option<crate::memory::RecordId> {
    let learning = rules.needs.learning.as_ref()?;
    // One belief a cause (block 4, 15 December 2026, D59 amended): born
    // when no belief it holds of `kind` accuses what was there.
    let accused = |h: &Held| {
        h.kind == kind
            && matches!(memory.get(h.access.record),
                Some(Record::Belief { suspects, .. }) if among(suspects, instant))
    };
    if !on(rules) || mind.learner.beliefs.iter().any(accused) {
        return None;
    }
    let mut suspects: Vec<Suspect> = instant
        .iter()
        .filter(|c| !matches!(c, Clue::Season(_)))
        .map(|&clue| Suspect {
            clue,
            kind: learning.kind_of(clue.name()).unwrap_or(u8::MAX),
        })
        .collect();
    if suspects.is_empty() {
        return None;
    }
    suspects.sort_unstable();
    suspects.dedup();
    super::learning::make_room(learning, mind, (id, kind, world.tick().0), memory, news);
    let record = super::learning::hold_own(
        mind,
        (id, today_u32(world), kind),
        (suspects, strength),
        memory,
    );
    let season = usize::from(season_of_day(world, today(world)));
    if let Some(held) = mind.learner.beliefs.last_mut() {
        held.count.live_bad(DONE_BAD, season, price);
    }
    if let Some(beast) = night_kind(rules, kind) {
        news.push(News::Night {
            body: id,
            what: NightLived::Fear {
                beast,
                done: true,
                bad: true,
            },
            at: world.tick().0,
        });
    }
    Some(record)
}

/// Whether every suspect is among the `clues` perceived.
pub(super) fn among(suspects: &[Suspect], clues: &[Clue]) -> bool {
    !suspects.is_empty() && suspects.iter().all(|s| clues.contains(&s.clue))
}

/// `id` is at its home: its walk home ends there. Ended in the dark, it
/// is a good occasion of the fear of the dark, in the circumstances it
/// perceived as it set off and now ([`super::learning::perceive_lost`],
/// what an episode of getting lost would have held). Its walk forgotten
/// either way. Nothing unless the fears are counted.
pub(super) fn walk_home_ended(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &crate::Body, crate::Pos),
    (mind, memory): (&mut Mind, &Store),
    news: &mut Vec<News>,
) {
    if !on(rules) || !super::fire::at_home(mind, here) {
        return;
    }
    let Some(set) = mind.learner.set_off.take() else {
        return;
    };
    if set.day != today_u32(world) || !too_dark(world, rules, here) {
        return;
    }
    let Some(learning) = rules.needs.learning.as_ref() else {
        return;
    };
    let Some(lost) = learning.lost.as_ref() else {
        return;
    };
    let Some(kind) = rules.needs.problems.kind_of(&lost.problem) else {
        return;
    };
    let (clues, _) =
        super::learning::perceive_lost(world, rules, lost, (body, here), (set, today(world)));
    occasion(
        world,
        rules,
        (id, mind, memory),
        (kind, false, 0),
        |suspects| among(suspects, &clues),
        news,
    );
}

impl Brains {
    /// At dawn, each body that lay out of its camp (beyond
    /// `beasts.camp_tiles` of the home its mind holds) and lived the night
    /// through counts a good occasion of its fear of the beasts, in the
    /// circumstances it accuses if they held where it lay
    /// ([`super::weigh::accuses`]: alone, far, under trees, the moon,
    /// the season). Nothing unless the fears are counted.
    pub(super) fn fears_at_dawn(&mut self, world: &World, rules: &Content) {
        if !on(rules) {
            return;
        }
        let Some(kind) = rules
            .needs
            .learning
            .as_ref()
            .and_then(|l| l.beast.as_ref())
            .and_then(|b| rules.needs.problems.kind_of(&b.problem))
        else {
            return;
        };
        let reach = rules.needs.beasts.as_ref().map_or(HOME_TILES, |b| {
            i32::try_from(b.camp_tiles).unwrap_or(i32::MAX)
        });
        let mut news = Vec::new();
        for b in world.bodies() {
            if b.carried_by().is_some()
                || b.condition().vitality.points() == 0
                || world.is_infant(b, rules)
            {
                continue;
            }
            let Some(mind) = self.minds.get_mut(&b.id()) else {
                continue;
            };
            let (here, camp) = (b.pos(), mind.ways.home);
            if within(here, camp, reach) || !mind.learner.beliefs.iter().any(|h| h.kind == kind) {
                continue;
            }
            let alone = super::worth::night_here(world, rules, (b.id(), mind), here).others == 0;
            let far = super::weigh::night_far(world, rules, (b, here, camp), mind);
            occasion(
                world,
                rules,
                (b.id(), mind, &self.memory),
                (kind, false, 0),
                |suspects| {
                    let out = super::weigh::Out {
                        walk: None,
                        alone,
                        far,
                        woods: world.map().get(here) == Some(crate::map::Terrain::Forest),
                    };
                    super::weigh::accuses(world, rules, suspects, out)
                },
                &mut news,
            );
        }
        self.news.extend(news);
    }
}

#[cfg(test)]
mod tests {
    use super::super::Mind;
    use super::super::learning::Held;
    use super::*;
    use crate::map::{Map, Terrain};
    use crate::memory::{Access, Sign};
    use crate::time::Calendar;
    use crate::{Pos, World};

    fn rules() -> Content {
        let mut rules = crate::crops::tests::content();
        rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
        rules
    }

    /// A mind holding a belief of `problem` accusing `suspects`, with
    /// `count`.
    fn holding(
        rules: &Content,
        problem: &str,
        suspects: Vec<Suspect>,
        count: Tally,
    ) -> (Mind, Store, u8) {
        let kind = rules.needs.problems.kind_of(problem).unwrap();
        let mut memory = Store::new();
        let (record, _) = memory.intern(Record::Belief {
            body: BodyId(1),
            day: 0,
            kind,
            sign: Sign::Fear,
            suspects,
        });
        let mut mind = Mind::new(Pos::new(5, 5));
        mind.learner.beliefs.push(Held {
            kind,
            access: Access {
                record,
                by: BodyId(1),
                day: 0,
            },
            renewed: 0,
            against: 0,
            credit: 100,
            fresh: false,
            tradition: true,
            strength: 30,
            lesson: false,
            count,
        });
        (mind, memory, kind)
    }

    fn dark_walk() -> Vec<Suspect> {
        vec![Suspect {
            clue: Clue::SetOffLight(3),
            kind: 0,
        }]
    }

    #[test]
    fn a_fear_of_the_dark_grows_with_each_walk_lost_and_fades_with_each_walk_home() {
        // P (the night weighed, 12 December 2026): the fear of the dark
        // is its count, the share of its walks in the dark that ended
        // lost, lived and heard, × what being lost costs; no strength.
        let rules = rules();
        let world = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(8, 8, Terrain::Grass),
        );
        // The founders' tradition: one walk in four lost.
        let tradition = tradition(&rules, (1, 3));
        assert_eq!(chance_permille(&tradition), Some(250));
        let (mut mind, memory, kind) = holding(&rules, "lost_dark", dark_walk(), tradition);
        let mut news = Vec::new();
        let walk = |mind: &mut Mind, news: &mut Vec<News>, set_off_light: u8, bad: bool| {
            let clues = [Clue::SetOffLight(set_off_light)];
            occasion(
                &world,
                &rules,
                (BodyId(1), mind, &memory),
                (kind, bad, 0),
                |s| among(s, &clues),
                news,
            );
        };
        let chance = |mind: &Mind| chance_permille(&mind.learner.beliefs[0].count).unwrap();
        // Lost, set off in the dark: it grows.
        walk(&mut mind, &mut news, 3, true);
        let after_lost = chance(&mind);
        assert!(after_lost > 250, "{after_lost}");
        // Home safe, set off in the dark, again and again: it fades.
        for _ in 0..6 {
            walk(&mut mind, &mut news, 3, false);
        }
        let after_safe = chance(&mind);
        assert!(after_safe < after_lost && after_safe < 250, "{after_safe}");
        // A walk set off in the light it does not accuse: nothing moves.
        walk(&mut mind, &mut news, 0, true);
        assert_eq!(chance(&mind), after_safe);
        assert!(news.iter().any(|n| matches!(
            n,
            News::Night {
                what: NightLived::Fear {
                    beast: false,
                    done: false,
                    bad: true
                },
                ..
            }
        )));
        // Its weight is what its cause adds to being lost × the price
        // (block 4, 15 December 2026, D66 amended): lost once in one walk
        // set off in the light, once in seven set off in the dark, the
        // dark adds nothing.
        let held = mind.learner.beliefs[0];
        assert_eq!(contrast_permille(&held.count), Some(0));
        assert_eq!(weight(&world, &rules, &held, 400), 0);
    }

    #[test]
    fn a_fear_told_carries_its_count_at_the_heard_share_and_the_credit() {
        // Told at the fire, the count is heard at `causes.heard_percent`
        // (30) × the credit in the teller (D66, Yaniv 2004): the chance it
        // tells is kept, its weight against what the listener lives is
        // less.
        let rules = rules();
        let mut told = Tally::default();
        told.lived[DONE_BAD] = 2;
        told.lived[DONE_GOOD] = 6;
        told.heard[DONE_GOOD] = 100;
        let heard = heard(&rules, &told, 50);
        // 2 lived × 100 × 30 % × 50 %, and 7 × 100 likewise.
        assert_eq!(heard.heard[DONE_BAD], 30);
        assert_eq!(heard.heard[DONE_GOOD], 105);
        assert_eq!(heard.lived, [0; 4], "heard, not lived");
        assert_eq!(chance_permille(&heard), Some(222));
        // The beasts: a death weighs a cycle of days of need, as a loss.
        let world = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(8, 8, Terrain::Grass),
        );
        let days = i64::from(world.calendar().days_per_cycle());
        let loss = i64::from(rules.needs.moving.loss_percent.max(100));
        assert_eq!(death_permille(&world, &rules), days * 1000 * loss / 100);
        // The tradition of the beasts: the world's own rate, 1 in 290.
        assert_eq!(chance_permille(&tradition(&rules, (1, 289))), Some(3));
    }

    #[test]
    fn the_price_of_pain_grows_as_a_power_up_to_its_own_death() {
        // Lot D2 (the project lead: « à 90 ou 100, c'est la peur de la
        // mort… un non définitif »): the price of a pain grows as its
        // intensity to the power 1.81 (Price et al. 1983), and at the top
        // of the gauge it is its own death; nothing caps it there.
        assert_eq!(power_millionths(1_000_000, 181), 1_000_000);
        assert_eq!(power_millionths(250_000, 200), 62_500);
        assert!(power_millionths(250_000, 50).abs_diff(500_000) <= 1);
        // 0.7 to the power 1.81 is 0.52436.
        assert!(power_millionths(700_000, 181).abs_diff(524_360) <= 50);
        let rules = rules();
        let world = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(8, 8, Terrain::Grass),
        );
        let death = death_permille(&world, &rules);
        let prices: Vec<i64> = (0..=100).map(|p| pain_price(&world, &rules, p)).collect();
        assert_eq!(prices[0], 0);
        assert_eq!(prices[100], death, "the top of the gauge is its own death");
        assert!(
            prices.windows(2).all(|w| w[1] > w[0]),
            "it grows with the pain"
        );
        assert!(2 * prices[50] < prices[100], "faster at the top");
        // A blister (70) costs about half a death, a red burn (30) an
        // eighth of one.
        assert!((death / 2..death * 6 / 10).contains(&prices[70]));
        assert!((death / 10..death / 8).contains(&prices[30]));
    }
}
