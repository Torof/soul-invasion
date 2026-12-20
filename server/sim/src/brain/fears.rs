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
//!   word's share (its credit in the teller weighed by its reserve, the
//!   word's law of lot 3b, [`crate::memory::word_share`]), one source; the
//!   founders hold the tradition's count as their people's word, by the
//!   same law.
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

fn cell(value: u64) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// The tradition's count of a starting belief, `bad` and `good`
/// occasions in its circumstances, held as heard at `share` per mille of
/// a lived one (its people's word, the word's law).
pub(super) fn tradition((bad, good): (u32, u32), share: u32) -> Tally {
    let share = u64::from(share);
    let mut count = Tally::default();
    count.heard[DONE_BAD] = cell(u64::from(bad) * share / 10);
    count.heard[DONE_GOOD] = cell(u64::from(good) * share / 10);
    count
}

/// Whether `kind` is the burn's problem (`learning.burn`), its count kept.
pub(super) fn burn_kind(rules: &Content, kind: u8) -> bool {
    on(rules)
        && rules
            .needs
            .learning
            .as_ref()
            .and_then(|l| l.burn.as_ref())
            .and_then(|b| rules.needs.problems.kind_of(&b.problem))
            == Some(kind)
}

/// What the tradition tells a burn underfoot costs (the project lead, 16
/// December 2026: « le feu, c'est évident… on connaît les précautions.
/// C'est de l'apprentissage… quelque chose qu'ils ont déjà appris »): the
/// pain a minute in flames gives by the world's law (`burning.hurt`'s
/// flames points, the depth they burn to, `pain.burns`), at its price as
/// felt ([`pain_price`]), heard as told at `share` per mille (the word's
/// law; lot D2: only the lived gives the whole price). 0 without the
/// burn's or the pain's laws.
pub(super) fn burn_told_price(world: &World, rules: &Content, loss: i64, share: u32) -> u32 {
    let (Some(hurt), Some(pain)) = (
        rules.burning.as_ref().and_then(|b| b.hurt),
        rules.needs.pain.as_ref(),
    ) else {
        return 0;
    };
    let Some((_, depth)) = pain.burn_depth(hurt.flames_points) else {
        return 0;
    };
    let peak = u8::try_from(depth.peak.min(100)).unwrap_or(100);
    let price = u64::try_from(pain_price(world, rules, peak, loss)).unwrap_or(0);
    u32::try_from(price * u64::from(share) / 1000).unwrap_or(u32::MAX)
}

/// What a step onto a tile it sees burning costs `body`'s walk, in the
/// walk's units (10 a tile of the reference ground; block 4, 16 December
/// 2026): `learnt`, what its beliefs put on such a step
/// ([`underfoot_cost`]), against what walking a tile costs it now
/// ([`super::worth::walk_cost`], by the thousand tiles), both in per mille
/// of a day of need: the walk goes round a fire while the way round costs
/// it less than the burn it fears. 0 for one who has not learnt it;
/// walking costing it nothing, any way round is worth it.
pub(super) fn heed(
    world: &World,
    rules: &Content,
    (body, soi): (&crate::Body, &super::soi::Soi),
    learnt: i64,
) -> u32 {
    if learnt <= 0 {
        return 0;
    }
    let c = body.condition();
    let minutes = super::worth::walk_minutes(world, rules, body, 1000);
    let walked = super::worth::walk_cost(
        (rules, soi),
        (c.fatigue.points(), c.deep_points(&rules.needs)),
        minutes,
        super::worth::m_per_hour(world, rules),
    );
    if walked <= 0 {
        return u32::MAX;
    }
    let heed =
        i128::from(learnt) * 1000 * i128::from(crate::map::STRAIGHT_COST) / i128::from(walked);
    u32::try_from(heed).unwrap_or(u32::MAX)
}

/// The count `told` as a listener holds it at the word's `share` (per
/// mille of a lived one, [`crate::memory::word_share`]): the teller's
/// whole count (what it lived and what it heard) × the share, its own
/// heard count replaced (one source); and what the bad cost the teller as
/// it felt it, at the same share (lot D2: « j'ai eu mal sept journées »
/// is heard, not felt; only the lived gives the whole price).
pub(super) fn heard(told: &Tally, share: u32) -> Tally {
    let share = u64::from(share);
    let mut count = Tally::default();
    for i in 0..4 {
        let whole = u64::from(told.lived[i]) * WHOLE + u64::from(told.heard[i]);
        count.heard[i] = cell(whole * share / 1000);
    }
    count.felt = u32::try_from(u64::from(told.felt) * share / 1000).unwrap_or(u32::MAX);
    count.gained = u32::try_from(u64::from(told.gained) * share / 1000).unwrap_or(u32::MAX);
    count
}

/// A belief of `kind` told with `told` as a listener holds it at the
/// word's `share`: its count heard if a fear of the night or the burn
/// ([`heard`], [`counted`]), else `None`.
pub(super) fn told_count(rules: &Content, kind: u8, told: &Tally, share: u32) -> Option<Tally> {
    counted(rules, kind).then(|| heard(told, share))
}

/// The news of `what` `body` lived in its night.
pub(super) fn news(body: BodyId, what: NightLived, at: u64) -> News {
    News::Night { body, what, at }
}

/// The share of its occasions in the circumstances it accuses that went
/// badly, in per mille; `None` with no such occasion.
#[cfg(test)]
pub(super) fn chance_permille(count: &Tally) -> Option<i64> {
    let at = |i: usize| u64::from(count.lived[i]) * WHOLE + u64::from(count.heard[i]);
    let (bad, good) = (at(DONE_BAD), at(DONE_GOOD));
    let all = bad + good;
    (all > 0).then(|| i64::try_from(bad * 1000 / all).unwrap_or(1000))
}

/// What a fear `held` puts on a plan whose bad would cost `price` per
/// mille of a day of need: what a plan in its circumstances carries by
/// its count, a loss ([`Tally::mean_done`], lot 1 of « apprendre », 16
/// December 2026: one law for what is sought and what is shunned, each
/// plan carrying the side of the count it is on, the bad at `price`),
/// half once its belief is older than
/// its whole seasons (D59's fading). The plan that shuns it (the way
/// round, the night lain out) is priced by its own pieces: what came
/// without its circumstances is not taken off (the study `brulures-
/// croyance`, lot 2ter, and this lot's first judging round: read as a
/// contrast, a fear of the dark lost without its suspects too weighed
/// nothing, and nights out went from 72 to 257 on seed 611).
pub(super) fn weight(world: &World, rules: &Content, held: &Held, price: i64) -> i64 {
    let price = u32::try_from(price.max(0)).unwrap_or(u32::MAX);
    let Some(mean) = held.count.mean_done(price) else {
        return 0;
    };
    let w = (-mean).max(0);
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
/// `fears.death_cycles` cycles of days of need, counted as a loss, by its
/// own fear of losing `loss` in percent (decision lot 2, 19 December 2026:
/// its own life is what it holds most, [`super::Mind::loss_percent`];
/// before, one `moving.loss_percent` for all).
pub(super) fn death_permille(world: &World, rules: &Content, loss: i64) -> i64 {
    let cycles = rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.fears.as_ref())
        .map_or(0, |f| i64::from(f.death_cycles));
    let days = i64::from(world.calendar().days_per_cycle());
    cycles * days * 1000 * loss / 100
}

/// `x` millionths to the power `hundredths` / 100, in millionths
/// (`x` at most a million): the whole powers multiplied, the fraction bit
/// by bit by square roots, in integers (the same on every machine).
pub(super) fn power_millionths(x: u64, hundredths: u32) -> u64 {
    let x = x.min(1_000_000);
    // The last answers, by their question (the lightening pass, 22
    // December 2026: a body's thirst and hunger are read again and again
    // on the same few values, each a chain of square roots).
    let slot = usize::try_from(
        (x ^ u64::from(hundredths).rotate_left(20)).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 52,
    )
    .unwrap_or(0);
    if let Some(out) = POWERS.with_borrow(|kept| {
        kept[slot]
            .filter(|&(kx, kh, _)| kx == x && kh == hundredths)
            .map(|k| k.2)
    }) {
        return out;
    }
    let out = power_weighed(x, hundredths);
    POWERS.with_borrow_mut(|kept| kept[slot] = Some((x, hundredths, out)));
    out
}

/// The answers [`power_millionths`] keeps, one a slot.
const POWERS_KEPT: usize = 4_096;

thread_local! {
    /// The answers [`power_millionths`] keeps.
    static POWERS: std::cell::RefCell<Vec<Option<(u64, u32, u64)>>> =
        std::cell::RefCell::new(vec![None; POWERS_KEPT]);
}

/// [`power_millionths`] weighed.
fn power_weighed(x: u64, hundredths: u32) -> u64 {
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
        root = floor_root(root * ONE);
        frac *= 2;
        if frac >= 100 {
            frac -= 100;
            out = out * root / ONE;
        }
    }
    u64::try_from(out * 1_000_000 / ONE).unwrap_or(u64::MAX)
}

/// The whole square root of `n`, rounded down: [`u128::isqrt`]'s, found
/// from the float root and set right in integers, so the same on every
/// machine (the lightening pass, 22 December 2026: the integer search
/// alone was a seventh of a run).
#[allow(
    clippy::disallowed_methods,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::float_arithmetic,
    reason = "a first guess only: the integer steps below make it exact"
)]
fn floor_root(n: u128) -> u128 {
    // Its two words made a float apart (a u128's own conversion is a
    // slow call), the root back through a u64 (it fits: under 2^64).
    let (hi, lo) = ((n >> 64) as u64, n as u64);
    let float = hi as f64 * 18_446_744_073_709_551_616.0 + lo as f64;
    let mut r = u128::from(float.sqrt() as u64);
    while r.checked_mul(r).is_none_or(|sq| sq > n) {
        r -= 1;
    }
    while (r + 1).checked_mul(r + 1).is_some_and(|sq| sq <= n) {
        r += 1;
    }
    r
}

/// What a pain of `pain` (0 to 100) costs as it is felt, in per mille of
/// a day of need (lot D2, 13 December 2026; the project lead: « la
/// douleur, c'est une jauge à part… à 90 ou 100, c'est la peur de la
/// mort »): its own death ([`death_permille`]) × the pain's share of the
/// gauge to the power `pain.price_exponent_hundredths` (Stevens's power
/// law; Price et al. 1983: unpleasantness grows as heat pain's intensity
/// to the power 1.81). At the top of the gauge it is its own death: no
/// gain buys it, from the curve alone. 0 without the content's `pain` or
/// the fears' count. `loss`: its fear of losing, as its death reads it.
pub(super) fn pain_price(world: &World, rules: &Content, pain: u8, loss: i64) -> i64 {
    let Some(law) = rules.needs.pain.as_ref() else {
        return 0;
    };
    let share = power_millionths(
        u64::from(pain.min(100)) * 10_000,
        law.price_exponent_hundredths,
    );
    death_permille(world, rules, loss) * i64::try_from(share).unwrap_or(i64::MAX) / 1_000_000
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
    // What it perceives now, the same for every act (L2 of « apprendre »).
    let around = super::causes::perceived(world, rules, id);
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
        held.count.note(at, &around);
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
/// Nothing when it holds a belief of `kind` (its occasion is counted on
/// it), nothing was there at the instant, or the fears are not counted.
pub(super) fn born_at_instant(
    world: &World,
    rules: &Content,
    (id, mind, memory): (BodyId, &mut Mind, &mut Store),
    (kind, instant, price, strength): (u8, &[Clue], u32, u8),
    news: &mut Vec<News>,
) -> Option<crate::memory::RecordId> {
    let learning = rules.needs.learning.as_ref()?;
    if !on(rules) || mind.learner.beliefs.iter().any(|h| h.kind == kind) {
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
        let tradition = tradition((1, 3), 300);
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
        // Nothing lived without the dark: its weight is the chance × the
        // price of being lost.
        let held = mind.learner.beliefs[0];
        assert_eq!(weight(&world, &rules, &held, 400), after_safe * 400 / 1000);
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
        // Lost without the dark too: a plan in the dark still carries what
        // its walks so brought (lot 1 of « apprendre »: what comes without
        // its circumstances is the plan that shuns them, priced apart).
        let held = mind.learner.beliefs[0];
        assert_eq!(weight(&world, &rules, &held, 400), after_safe * 400 / 1000);
    }

    #[test]
    fn a_fear_told_carries_its_count_at_the_heard_share_and_the_credit() {
        // Told at the fire, the count is heard at the word's share (lot
        // 3b: the credit in the teller weighed by the listener's reserve):
        // the chance it tells is kept, its weight against what the
        // listener lives is less.
        let rules = rules();
        let mut told = Tally::default();
        told.lived[DONE_BAD] = 2;
        told.lived[DONE_GOOD] = 6;
        told.heard[DONE_GOOD] = 100;
        let heard = heard(&told, 150);
        // 2 lived × 100 × 15 %, and 7 × 100 likewise.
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
        assert_eq!(death_permille(&world, &rules, 169), days * 1000 * 169 / 100);
        // The tradition of the beasts: the world's own rate, 1 in 290.
        assert_eq!(chance_permille(&tradition((1, 289), 300)), Some(3));
    }

    #[test]
    fn the_float_guided_root_is_the_integer_root() {
        // Squares, their neighbours and a spread of the values
        // `power_millionths` asks (under 2^80), and the widest.
        let mut n: u128 = 1;
        while n < 1 << 63 {
            for m in [n - 1, n, n + 1, n * n - 1, n * n, n * n + 1] {
                assert_eq!(floor_root(m), m.isqrt(), "{m}");
            }
            n = n * 3 + 7;
        }
        assert_eq!(floor_root(u128::MAX), u128::MAX.isqrt());
        assert_eq!(floor_root(0), 0);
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
        let death = death_permille(&world, &rules, 200);
        let prices: Vec<i64> = (0..=100)
            .map(|p| pain_price(&world, &rules, p, 200))
            .collect();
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
