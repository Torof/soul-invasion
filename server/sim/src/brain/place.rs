//! The place weighed (lot D1 of the moves, 11 December 2026; the project
//! lead, 8 December: « je suis d'accord avec toutes tes suggestions…
//! beaucoup plus réaliste »; the design
//! `content/ai-reserve/review/vivarium/lot-5/demenagements/3-une-conception-legere.md`
//! and its two audits, laws 1 to 3).
//!
//! Everyone, caller or listener, weighs a move alike, on its own accounts:
//! **going and staying, each against its usual life**; what lasts is summed
//! over the stay it expects, each journée discounted by its own patience
//! (Ainslie and Mazur; decision lot 2, 19 December 2026: a dial of each,
//! [`super::dials`], before one `moving.half_value_seasons` for all); what
//! happens once counts once. **What it leaves of its own** (its food laid,
//! its fire) is a loss, weighed by its own fear of losing
//! ([`super::whose::owner_loss`]); the walk, the fears and a place worse
//! than home count as they are (decision lot 2: before, everything below
//! its usual life counted `moving.loss_percent`, an idea or a walk as a
//! thing held).
//!
//! - **Law 1, the push**: its recent days worse than its usual days of the
//!   season ([`super::push_of`]), felt by every body each nightfall: staying
//!   is that loss going on; a better place makes up for it.
//! - **Law 2, now before later, a loss before a gain**: the departure's
//!   cost is sure and at once: the walk by the way its map knows
//!   (its routes, past the water it crossed) and a whole journée of need
//!   lost to settling ([`SETTLING_PERMILLE`]; kept provisional until the
//!   packing of the objectives, lot 1b), counted once, as a loss. The gain is
//!   read at a draw of what it believes of the place (decision lot 3c,
//!   [`super::belief`]; before, at the low end of its notes, the same for
//!   all, `moving.known_days`).
//! - **Law 3, the place lived**: the nights it slept at a place hold it
//!   there (`moving.place_attach_permille` times its innate attachment);
//!   a death of one of its own it saw, and the illness its beliefs place
//!   there, push it away; all of it around the place too, less and less
//!   with the distance (Shepard 1987), at the scale of its own reach (the
//!   distance it usually gathers at from home, [`Mind::reach_tiles`]).
//!
//! The expected stay is its usual stay at a campement, a faded mean
//! (`moving.stay_keep_permille`), the stay under way counted; a founder
//! expects a season (a simplification, named). Nothing here is read in a
//! thought: at nightfall and at the fire only.

use super::{Mind, PlaceKey, far, place_centre, place_of, place_side};
use crate::content::Content;
use crate::memory::{RecordId, Store};
use crate::{BodyId, Pos, World};

/// Where a mind lives, and how long it usually stays (lot D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stay {
    /// Its home when this stay began.
    at: Pos,
    /// The journée this stay began.
    since: u32,
    /// Its usual stay, in thousandths of a journée, faded; `None` before
    /// its first change of campement.
    usual: Option<u64>,
}

impl Stay {
    /// A stay begun at `home` at the world's start.
    pub(super) fn new(home: Pos) -> Self {
        Self {
            at: home,
            since: 0,
            usual: None,
        }
    }

    /// At nightfall on `today`: a home farther than `chain` tiles from
    /// where this stay began is a new campement (D64): the stay ends,
    /// folded into its usual stay at `keep` per mille, a founder's prior a
    /// season (`season` journées). Whether a new stay began.
    pub(super) fn night(
        &mut self,
        home: Pos,
        today: u32,
        (chain, keep, season): (u32, u32, u32),
    ) -> bool {
        if far(home, self.at) <= i64::from(chain).pow(2) {
            return false;
        }
        let lived = u64::from(today.saturating_sub(self.since)) * 1000;
        let prior = self.usual.unwrap_or(u64::from(season) * 1000);
        let keep = u64::from(keep.min(1000));
        self.usual = Some((prior * keep + lived * (1000 - keep)) / 1000);
        self.at = home;
        self.since = today;
        true
    }

    /// The journées it expects to stay at a new campement on `today`: its
    /// usual stay, or the stay under way when it is longer (audit A: a
    /// camp lived sixty journées does not expect a season); at least one.
    pub(super) fn expected(&self, today: u32, season: u32) -> u64 {
        let usual = self.usual.unwrap_or(u64::from(season) * 1000);
        let now = u64::from(today.saturating_sub(self.since)) * 1000;
        (usual.max(now) / 1000).max(1)
    }
}

/// A death of one of its own it saw (lot D1, law 3): where the body lay,
/// and what the tie weighed, in per mille of a day of need, faded as its
/// notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DeathSeen {
    /// Where the body lay.
    pub(super) at: Pos,
    /// What the tie weighed, faded.
    pub(super) weight: u64,
}

/// The deaths a mind keeps, the oldest forgotten first.
pub(super) const DEATHS_KEPT: usize = 8;

/// The sum of `stay` journées, each `d` journées ahead worth
/// `H / (H + d)` of one now (`H` its patience in journées,
/// [`Mind::half_days`]; 0: no discount), in thousandths of a journée.
pub(super) fn discounted(stay: u64, half_days: u64) -> i64 {
    let sum = if half_days == 0 {
        stay * 1000
    } else {
        (1..=stay).map(|d| half_days * 1000 / (half_days + d)).sum()
    };
    i64::try_from(sum).unwrap_or(i64::MAX)
}

/// The journées without one who is not there and of whom nothing says
/// when it is there again, as a mind counts them now, in thousandths (the
/// hearth, step 1, 26 December 2026; **in shadow, a trial, not a law
/// validated**: read by the move's trace alone, [`super::moved`]). No end and no bound: what is
/// lost weighs less as it gets older, as every memory does
/// ([`super::belief::aged`]: `season / (season + d)` at `d` journées),
/// and each journée ahead counts by its patience ([`discounted`]:
/// `H / (H + d)`); the two together sum to a finite time, the patience
/// alone does not (its sum grows without end). The sum over every
/// journée ahead of `H·S / ((H + d)(S + d))`, by its closed form: the
/// harmonic steps between the two when they differ, else its first `H`
/// terms and what is left past them. `None` with no patience to
/// discount by (`half_days` 0) or no season: no finite sum.
pub(super) fn without_end(half_days: u64, season: u64) -> Option<i64> {
    const UNIT: u128 = 1_000_000_000;
    if half_days == 0 || season == 0 {
        return None;
    }
    let (lo, hi) = (
        u128::from(half_days.min(season)),
        u128::from(half_days.max(season)),
    );
    let sum = if lo == hi {
        let near: u128 = (1..=lo)
            .map(|d| lo * lo * UNIT / ((lo + d) * (lo + d)))
            .sum();
        // Past them: between 1 / (2H + 1) and 1 / 2H of H², at the middle.
        near + lo * lo * UNIT * 2 / (4 * lo + 1)
    } else {
        let steps: u128 = (lo + 1..=hi).map(|k| UNIT / k).sum();
        lo * hi * steps / (hi - lo)
    };
    i64::try_from(sum / (UNIT / 1000)).ok()
}

/// A journée lost to settling, in per mille of a day of need: a whole
/// journée of need (the design's « une journée environ »; lot D1, round 2,
/// the project lead, 11 December 2026). Before, a day of the body's own
/// gathering, as main's `move_cost` counted it: some 190 ‰ at the median,
/// so a calm mind proposed for a gain of 20 to 35 ‰ a journée.
pub(super) const SETTLING_PERMILLE: u64 = 1000;

/// What a value felt at `d` tiles from where it lies keeps of itself, in
/// per mille, at the scale `reach` (Shepard 1987: `e^(-d / reach)`): at a
/// tenth of its reach, 905; at its reach, 368; at four reaches, 18.
pub(super) fn falls(d: u64, reach: u64) -> u64 {
    // 2^-k/8, k = 0 to 8, in millionths.
    const EIGHTHS: [u64; 9] = [
        1_000_000, 917_004, 840_896, 771_105, 707_107, 648_420, 594_604, 545_254, 500_000,
    ];
    if reach == 0 {
        return if d == 0 { 1000 } else { 0 };
    }
    // e^-x = 2^-(x log2 e), in thousandths of halvings.
    let halvings = d.saturating_mul(1000) / reach * 1443 / 1000;
    let (whole, part) = (halvings / 1000, halvings % 1000);
    if whole >= 20 {
        return 0;
    }
    let i = usize::try_from(part / 125).unwrap_or(7).min(7);
    let r = part % 125;
    let v = EIGHTHS[i] - (EIGHTHS[i] - EIGHTHS[i + 1]) * r / 125;
    (v >> whole) / 1000
}

/// What a fear of a place weighs here and at a place weighed, and the
/// belief that weighs the most for going ([`super::acting::fears`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fears {
    /// Here, as it perceives now, per mille of a day of need.
    pub(super) here: i64,
    /// There, as it remembers it.
    pub(super) there: i64,
    /// The belief whose fear of here less there weighs the most, and its
    /// problem.
    pub(super) top: Option<(RecordId, u8)>,
}

/// One body's frame for weighing a move from its home to `to` (lot D1):
/// all but the gain a journée there, which the weighing gives
/// ([`Frame::worth`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Frame {
    /// The journées it expects to stay, discounted, in thousandths.
    stay: i64,
    /// The push it feels, a journée: a measure only since food per mouth
    /// (12 December 2026), folded into the world « I stay », whose food
    /// per mouth is weighed as it will be ([`super::stay_share`]).
    pub(super) push: i64,
    /// What the place lived holds it to a journée there less here.
    pub(super) attach: i64,
    /// What happens once, staying against going, each against its usual
    /// life (the walk, settling, the fears, the deaths, what it leaves of
    /// its own).
    pub(super) once: i64,
    /// What it leaves of its own going, once, weighed by its fear of
    /// losing (decision lot 2).
    pub(super) left: i64,
    /// The departure's cost, once, unweighed: the walk and settling.
    pub(super) cost: i64,
    /// The walk by the way its map knows, in tiles.
    pub(super) tiles: u64,
    /// The fear of here less there, once, unweighed.
    pub(super) fear: i64,
    /// The belief that weighs the most for going.
    pub(super) belief: Option<(RecordId, u8)>,
    /// Its reach, in tiles ([`Mind::reach_tiles`]).
    pub(super) reach: u64,
}

impl Frame {
    /// The journées it expects to stay, discounted, in thousandths (the
    /// move's trace, [`super::moved`]).
    pub(super) fn stay(&self) -> i64 {
        self.stay
    }

    /// What going to the place is worth against staying, `delta` the
    /// gain a journée there over home it believes: the place alone, in
    /// per mille of a day of need over its stay.
    pub(super) fn worth(&self, delta: i64) -> i64 {
        (delta + self.attach).saturating_mul(self.stay) / 1000 + self.once
    }

    /// What a journée sooner there is worth, the move weighed at `balance`
    /// over its stay (decision lot 4, [`super::HeldGoal::per_day`]): the
    /// balance spread over the journées it expects to stay.
    pub(super) fn per_day(&self, balance: i64) -> i64 {
        balance.saturating_mul(1000) / self.stay.max(1)
    }

    /// What its ties weigh over its stay, `per_day` what they weigh a
    /// journée for going, already weighed account by account, a gain once
    /// and a lost tie by its fear of losing ([`super::worlds::ties`]; the groups held in
    /// minds, lot 1, 12 December 2026: one currency with the land's).
    /// Before, every tie counted as a loss, gained or lost.
    pub(super) fn ties(&self, per_day: i64) -> i64 {
        per_day.saturating_mul(self.stay) / 1000
    }

    /// Whether the fear of a belief weighs the most of its reasons to go,
    /// its place `worth` at `delta` and its ties `ties` (audit B: the
    /// trial of a belief by the act, D59, born of the weighing).
    pub(super) fn feared_most(&self, delta: i64, ties: i64) -> Option<(RecordId, u8)> {
        let fear = self.fear;
        let place = self.worth(delta) - self.once;
        (fear > 0 && fear >= place && fear >= ties)
            .then_some(self.belief)
            .flatten()
    }
}

impl Mind {
    /// Its reach: the distance from home it usually gathers at, in tiles
    /// (lot D1; audit B: read in its own days, never the vivarium's
    /// measure), faded as its notes; a grove's side before its first
    /// gathering.
    pub(super) fn reach_tiles(&self, rules: &Content) -> u64 {
        let (sum, weight) = self.reach;
        if weight == 0 {
            return u64::from(rules.needs.trials.grove_tiles.max(1));
        }
        (sum / weight).max(1)
    }

    /// What the places it slept at hold it to at `p`, a journée, in per
    /// mille of a day of need (law 3): each place's nights over what its
    /// notes keep at most, times `moving.place_attach_permille` and its
    /// innate attachment, falling with the distance at its reach. Each
    /// note's nights count less as it ages away from the place, on
    /// `today`, by the forgetting of every memory ([`super::belief::aged`]:
    /// half at a season of `season` journées, a third at two; decision lot
    /// 4, 21 December 2026). Before, a home left long ago held as on the
    /// day it was left: its nights faded only while its season was lived.
    pub(super) fn attached_at(
        &self,
        rules: &Content,
        p: Pos,
        reach: u64,
        (today, season): (u32, u32),
    ) -> i64 {
        let moving = &rules.needs.moving;
        if moving.place_attach_permille == 0 {
            return 0;
        }
        let keep = u64::from(rules.needs.trials.lived_keep_permille.min(999));
        // The nights a note holds at most, faded each night it is lived.
        let full = 1_000_000 / (1000 - keep);
        let side = place_side(rules);
        let most = u64::from(moving.place_attach_permille) * u64::from(self.attach) / 100;
        let mut by_place: Vec<(PlaceKey, u64)> = Vec::new();
        for l in self.lived.iter().filter(|l| !l.grove && l.nights > 0) {
            let nights = super::belief::aged(l.nights, today.saturating_sub(l.last), season);
            match by_place.iter_mut().find(|(k, _)| *k == l.place) {
                Some((_, n)) => *n += nights,
                None => by_place.push((l.place, nights)),
            }
        }
        // Place to place, centre to centre: whole anywhere in a place.
        let at = place_centre(place_of(p, side), side);
        let sum: u64 = by_place
            .iter()
            .map(|&(key, nights)| {
                let d = u64::try_from(far(at, place_centre(key, side)).isqrt()).unwrap_or(u64::MAX);
                most * nights.min(full) / full * falls(d, reach) / 1000
            })
            .sum();
        i64::try_from(sum).unwrap_or(i64::MAX)
    }

    /// What the deaths of its own it saw weigh at `p`, once (law 3): each
    /// its tie a journée over the time of mourning (the groups held in
    /// minds, lot 1, 12 December 2026: the journées its memory of the
    /// death still holds, faded as its notes, `trials.lived_keep_permille`;
    /// before, the tie of a single journée).
    fn deaths_near(&self, rules: &Content, p: Pos, reach: u64) -> i64 {
        let keep = u64::from(rules.needs.trials.lived_keep_permille.min(999));
        let mourning = 1_000_000 / (1000 - keep);
        let sum: u64 = self
            .deaths_seen
            .iter()
            .map(|d| {
                let tiles = u64::try_from(far(p, d.at).isqrt()).unwrap_or(u64::MAX);
                d.weight.saturating_mul(mourning) / 1000 * falls(tiles, reach) / 1000
            })
            .sum();
        i64::try_from(sum).unwrap_or(i64::MAX)
    }
}

/// `id`'s frame for a move from its home to `to` (lot D1): the push it
/// feels, its expected stay discounted by its patience, the place lived
/// here and there, the walk by its map and settling, its fears and its
/// dead, here and there, and what it leaves of its own.
pub(super) fn frame(
    world: &World,
    rules: &Content,
    (memory, seed): (&Store, u64),
    (id, mind): (BodyId, &Mind),
    to: Pos,
) -> Frame {
    let home = mind.ways.home;
    let today = u32::try_from(super::today(world)).unwrap_or(u32::MAX);
    let season = (world.calendar().days_per_cycle() / 4).max(1);
    let stay = mind.stay.expected(today, season);
    let stay = discounted(stay, mind.half_days(rules, season));
    let reach = mind.reach_tiles(rules);
    let walk = mind.walk(rules);
    // The walk by the way its map knows between its home and the place,
    // its routes walked either way, else the straight line times its
    // learnt detour (law 2; the case of 11 December 2026: a move of 3,330
    // tiles across a river priced as the crow flies and spread over
    // sixteen journées). Not the way of a choice by day
    // ([`Mind::walk_cost`]), which enters its map from what it sees, a
    // landmark across a river at the straight line.
    let tiles = mind.walk_home(rules, to);
    // The walk paid at need, as settling (the groups held in minds, lot
    // 1: before, its time at what the body gathers in a day).
    let cost =
        i64::try_from(walk.at_need(tiles).saturating_add(SETTLING_PERMILLE)).unwrap_or(i64::MAX);
    let fears = super::acting::fears(world, rules, memory, mind, to);
    let left = super::whose::owner_loss(
        rules,
        mind,
        left_at(world, rules, (id, seed), mind, to),
        true,
    );
    let stay_once = -(fears.here + mind.deaths_near(rules, home, reach));
    let go_once = -(cost + fears.there + mind.deaths_near(rules, to, reach));
    Frame {
        stay,
        push: i64::try_from(mind.push).unwrap_or(i64::MAX),
        attach: mind.attached_at(rules, to, reach, (today, season))
            - mind.attached_at(rules, home, reach, (today, season)),
        once: go_once - stay_once - left,
        left,
        cost,
        tiles,
        fear: fears.here - fears.there,
        belief: fears.top,
        reach,
    }
}

/// What `id` leaves of its own going to live at `to`, unweighed, in per
/// mille of a day of need (decision lot 2; the possession card, step 2):
/// the food it laid that lies away from `to`, as it believes it holds
/// (its hands' memory: a move takes it away without its things), against
/// what its body burns a day, and its fire ([`super::fire::left_at`]).
fn left_at(world: &World, rules: &Content, (id, seed): (BodyId, u64), mind: &Mind, to: Pos) -> i64 {
    let Some(body) = world.body(id) else {
        return 0;
    };
    let chain = i32::try_from(rules.needs.camps.chain_tiles).unwrap_or(i32::MAX);
    let away = |p: Pos| (p.x - to.x).abs() > chain || (p.y - to.y).abs() > chain;
    let kj = super::pooling::laid_kj_where(world, rules, body.pos(), mind, away);
    let need = super::need_kj_per_day(rules, body).max(1);
    let food = i64::try_from(kj.saturating_mul(1000) / need).unwrap_or(i64::MAX);
    food.saturating_add(super::fire::left_at(world, rules, (id, seed), mind, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_falls_with_the_distance_at_the_scale_of_the_reach() {
        // Shepard's law at a reach of 250 tiles: the design's 93 % at 19
        // m, 60 % at 120 m, nearly nothing at 1 km.
        assert_eq!(falls(0, 250), 1000);
        let at = |d| falls(d, 250);
        assert!((925..=929).contains(&at(19)), "{}", at(19));
        assert!((615..=622).contains(&at(120)), "{}", at(120));
        assert!(at(1000) < 20, "{}", at(1000));
        assert!(at(250) > 360 && at(250) < 372, "{}", at(250));
    }

    #[test]
    fn a_season_ahead_is_worth_half_and_a_season_sums_to_eleven_journees() {
        // The design's sum: a season of sixteen journées, half at a
        // season, 10.85 full journées.
        let s = discounted(16, 16);
        assert!((10_800..=10_900).contains(&s), "{s}");
        assert_eq!(discounted(16, 0), 16_000);
    }

    /// The edge a run cannot show: the time without one who is not there
    /// is the sum, journée after journée, of what its patience keeps of a
    /// journée ahead times what a memory keeps at that age, and it ends
    /// by itself, where the patience alone never does.
    #[test]
    fn what_is_lost_fades_as_a_memory_does_and_the_time_without_ends_by_itself() {
        for (half, season) in [(8u64, 16u64), (16, 16), (40, 16), (1, 16), (16, 3)] {
            let n = 200_000u64;
            let direct: u128 = (1..=n)
                .map(|d| {
                    let kept = crate::brain::belief::aged(
                        1_000_000_000_000,
                        u32::try_from(d).unwrap(),
                        u32::try_from(season).unwrap(),
                    );
                    u128::from(kept) * u128::from(half) / u128::from(half + d)
                })
                .sum();
            // What is left past the last journée summed: H·S / n.
            let whole = i64::try_from(direct / 1_000_000_000).unwrap()
                + i64::try_from(half * season * 1000 / n).unwrap();
            let closed = without_end(half, season).unwrap();
            assert!(
                (closed - whole).abs() <= 25,
                "{half} {season}: {closed} {whole}"
            );
        }
        // Half at a season both ways: some ten journées and a half.
        let t = without_end(8, 16).unwrap();
        assert!((10_500..=10_700).contains(&t), "{t}");
        // More than a stay of thirteen journées, less than a cycle.
        assert!(t > discounted(13, 8) && t < discounted(64, 8));
        // The patience alone has no end: it grows with every journée more.
        // (each fourfold of the journées adds as much again).
        assert!(discounted(1000, 8) > discounted(250, 8) + 8_000);
        assert!(discounted(4000, 8) > discounted(1000, 8) + 8_000);
        assert_eq!(without_end(0, 16), None);
    }

    #[test]
    fn the_stay_under_way_counts_and_a_change_of_campement_folds_it() {
        let mut stay = Stay::new(Pos::new(0, 0));
        // A founder expects a season, until the stay under way is longer.
        assert_eq!(stay.expected(10, 16), 16);
        assert_eq!(stay.expected(60, 16), 60);
        // A home moved a few tiles is the same campement.
        stay.night(Pos::new(10, 0), 30, (30, 667, 16));
        assert_eq!(stay.expected(30, 16), 30);
        // Moved away after 40 journées: its usual stay leans to 40.
        stay.night(Pos::new(500, 0), 40, (30, 667, 16));
        assert_eq!(stay.expected(41, 16), 23);
    }
}
