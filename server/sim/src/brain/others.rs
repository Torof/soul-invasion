//! The others in me (lot 4a, 22 December 2026; the study
//! `content/ai-reserve/review/plan/cerveau/etude-autres-2026-12-22.md`).
//!
//! **One felt lack of the others**, at every hour, each person weighed by
//! what was lived with it: the strength of the tie (its hours,
//! `h / (h + moving.friend_points)`, Hall 2019), the refuge it was (its
//! help seen), for a child of its own its care at the child's age (D69),
//! for its figure its attachment. A close one weighs much, a familiar one a
//! little, a stranger nothing: no case is written. Apart, its lack rises
//! with the time since it was last seen, felt as hunger is after as long
//! unfed (Tomova et al. 2020: ten hours alone and ten hours fasting move
//! the same midbrain craving; the size of one person's lack against
//! hunger is not measured: `others.felt_as_hunger_permille`, réglé). The
//! persons are united, never summed (`1 − Π(1 − x)`, as the move's needs).
//!
//! **What it perceives of them** enters through the same tie: their
//! hunger seen when it sees them (an evident cue, the gauge: a
//! simplification, named, D5), and out of sight imagined from the last it
//! saw, rising at a body's pace ([`Other::hunger_after`]). The food it
//! carries to a bed where they lie fills that hunger, at its tie
//! ([`super::shadow`]'s carried worth): the reason to carry home, never a
//! written reserve.
//!
//! What it does not know it does not weigh: one never seen anywhere, or
//! believed dead (no course of its can answer that lack, so it moves no
//! choice; the tie stays, lot 4a's L5).

use super::{Mind, care_permille, figure_permille, sight_at, within};
use crate::content::Content;
use crate::{Body, BodyId, Pos, World};

/// One other as the mind holds it at a thought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Other {
    pub(super) who: BodyId,
    /// Where it believes it is.
    pub(super) at: Pos,
    /// The tie, per mille.
    pub(super) tie: i64,
    /// The minutes since it last saw it (0: in sight now).
    pub(super) since: u64,
    /// Its hunger as it saw it last, in thousandths of a point.
    pub(super) hunger: i64,
    /// Its size, per mille of a grown body's (its need with it).
    pub(super) size: u32,
    /// Its fat lacking as the mind believes it, in millionths of a journée
    /// of its own need (the block's pot, 22 December 2026): the thinness
    /// its body showed when it last saw it ([`crate::Condition::exhaustion_felt`],
    /// a child seen thin), of the reserve the mind believes of its own
    /// body ([`super::soi::Soi::reserve`]). Simplifications, named: kept as
    /// last seen, not imagined falling since; the reserve its own, in
    /// shares of their need.
    pub(super) lean: i64,
    /// Whether it believes it is at `at`: not where it went and did not
    /// see it (lot 4a, L3), till it sees it again.
    pub(super) known: bool,
    /// Where it believes it sleeps tonight: where it saw it lying the most
    /// nights ([`Mind::bed_of`]), else where it believes it is (the
    /// block's fix, 22 December 2026; before, where it last saw it).
    pub(super) bed: Pos,
}

impl Other {
    /// Its hunger `elapsed` minutes from now as the mind imagines it: as
    /// last seen, risen since at a body's pace (its gauge's points a day),
    /// in thousandths of a point.
    pub(super) fn hunger_after(&self, rules: &Content, elapsed: u64) -> i64 {
        let rise = i64::from(rules.needs.hunger_per_day) * 1000 / 1_440;
        let minutes = i64::try_from(self.since + elapsed).unwrap_or(i64::MAX / 2);
        (self.hunger + rise.saturating_mul(minutes)).clamp(0, 100_000)
    }
}

/// The others a mind weighs at a thought.
#[derive(Debug, Clone, Default)]
pub(super) struct Others {
    pub(super) list: Vec<Other>,
    /// Within this many tiles of where it believes one is, it is with it.
    reach: i32,
    /// A minute apart, in thousandths of a point of the hunger it is felt
    /// as, and the scale of that feeling (`others.felt_as_hunger_permille`).
    rise: i64,
    scale: i64,
}

impl Others {
    /// The others `body`'s mind weighs now: its notebook's, each by its
    /// tie, where it sees it or else believes it is.
    pub(super) fn of(world: &World, rules: &Content, (body, mind): (&Body, &Mind)) -> Self {
        let scale = i64::from(rules.needs.others.felt_as_hunger_permille);
        let mut out = Others {
            list: Vec::new(),
            reach: sight_at(world, rules, body.pos()),
            rise: i64::from(rules.needs.hunger_per_day) * 1000 / 1_440,
            scale,
        };
        if scale == 0 {
            return out;
        }
        // The fat a thinness shown lacks, of the reserve it believes.
        let reserve = mind.soi.reserve(rules, body);
        let thin_lean = |thin: i64| thin.saturating_mul(reserve) / 100;
        let here = body.pos();
        let now = world.tick().0;
        let per_day = world.calendar().ticks_per_day().max(1);
        let (today, season) = (super::today_u32(world), super::season_days(world));
        for c in mind.circle(rules).filter(|c| c.who != body.id()) {
            if mind.absences.assumed.iter().any(|a| a.who == c.who) {
                continue;
            }
            let tie = tie(world, rules, (body, mind), c);
            if tie == 0 {
                continue;
            }
            let seen = world.body(c.who).filter(|b| {
                b.condition().vitality.points() > 0 && within(b.pos(), here, out.reach)
            });
            let other = if let Some(b) = seen {
                Other {
                    who: c.who,
                    at: b.pos(),
                    tie,
                    since: 0,
                    hunger: i64::from(b.condition().hunger.points()) * 1000,
                    size: b.condition().size_permille,
                    lean: thin_lean(shown(rules, b)),
                    known: true,
                    bed: mind.bed_of(c.who, today, season).unwrap_or(b.pos()),
                }
            } else {
                let Some((tick, pos, hunger, size, thin)) = c.seen else {
                    continue;
                };
                let at = super::worlds::seen_at(mind, c.who).unwrap_or(pos);
                Other {
                    who: c.who,
                    at,
                    tie,
                    since: now.saturating_sub(tick) * 1_440 / per_day,
                    hunger,
                    size,
                    lean: thin_lean(thin),
                    known: c.gone_from != Some(at),
                    bed: mind.bed_of(c.who, today, season).unwrap_or(at),
                }
            };
            out.list.push(other);
        }
        out
    }

    /// Whether it is with `o` standing at `pos`.
    pub(super) fn with(&self, o: &Other, pos: Pos) -> bool {
        o.known && within(o.at, pos, self.reach)
    }

    /// The lack of `o` alone it feels standing at `pos`, `elapsed`
    /// minutes from now, as [`Others::felt`] reads it (lot 4a, L4).
    pub(super) fn felt_of(&self, o: Other, pos: Pos, elapsed: u64) -> i64 {
        Others {
            list: vec![o],
            ..self.clone()
        }
        .felt(pos, elapsed)
    }

    /// The lack of those apart it feels standing at `pos`, `elapsed`
    /// minutes from now, as the hunger level it is felt as, in thousandths
    /// of a point: each apart by its tie and the time since it saw it,
    /// united.
    pub(super) fn felt(&self, pos: Pos, elapsed: u64) -> i64 {
        self.felt_apart(elapsed, |o| !self.with(o, pos))
    }

    /// The lack it feels tonight lying at `pos`, `elapsed` minutes from
    /// now: of those it does not believe sleep there ([`Other::bed`]).
    pub(super) fn felt_tonight(&self, pos: Pos, elapsed: u64) -> i64 {
        self.felt_apart(elapsed, |o| !within(o.bed, pos, self.reach))
    }

    /// The lack of those `apart` says are apart, `elapsed` minutes from
    /// now ([`Others::felt`]).
    fn felt_apart(&self, elapsed: u64, apart: impl Fn(&Other) -> bool) -> i64 {
        let mut keep: i128 = 1_000_000;
        for o in self.list.iter().filter(|o| apart(o)) {
            let minutes = i64::try_from(o.since + elapsed).unwrap_or(i64::MAX / 2);
            let level = self.rise.saturating_mul(minutes).min(100_000);
            // Its share, in millionths: the tie × the level, at the scale.
            let x = i128::from(o.tie) * i128::from(level) * i128::from(self.scale) / 100_000;
            keep = keep * (1_000_000 - x.clamp(0, 1_000_000)) / 1_000_000;
        }
        i64::try_from((1_000_000 - keep) / 10).unwrap_or(0)
    }

    /// Those it would lie with at `pos` tonight: those it believes sleep
    /// there ([`Other::bed`]).
    pub(super) fn lying_at(&self, pos: Pos) -> impl Iterator<Item = &Other> + '_ {
        self.list
            .iter()
            .filter(move |o| within(o.bed, pos, self.reach))
    }
}

/// The tie `mind` holds to `c`, per mille (lot 4a): the strength of its
/// hours, the refuge it was, for a child of its own its care at the
/// child's age (D69), for its figure its attachment; the greatest.
pub(super) fn tie(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    c: &super::circle::Close,
) -> i64 {
    let per_year = u64::from(world.calendar().days_per_age_year().max(1));
    let mut tie = c.strength(rules).max(c.refuge(rules));
    if c.child {
        let age = u64::try_from(world.today() - c.born).unwrap_or(0) * 1000 / per_year;
        tie = tie.max(i64::try_from(care_permille(rules, mind, age)).unwrap_or(0));
    }
    if mind.figure == Some(c.who) {
        tie = tie.max(figure_permille(world, rules, (body, mind)));
    }
    tie.clamp(0, 1000)
}

/// The tie `mind` holds to `who`, per mille: by its notebook
/// ([`tie`]); one it does not hold there, nothing.
pub(super) fn tie_to(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    who: BodyId,
) -> i64 {
    mind.close(who)
        .map_or(0, |c| tie(world, rules, (body, mind), c))
}

/// Where `mind` believes `who` is from `here`: where it sees it, else
/// where it last saw it or knows it lives (lot 4a, L3); none where it went
/// and did not see it.
pub(super) fn believed_at(
    world: &World,
    rules: &Content,
    here: Pos,
    mind: &Mind,
    who: BodyId,
) -> Option<Pos> {
    if let Some(b) = world.body(who).filter(|b| {
        b.condition().vitality.points() > 0 && within(b.pos(), here, sight_at(world, rules, here))
    }) {
        return Some(b.pos());
    }
    let c = mind.own.iter().find(|c| c.who == who)?;
    let (_, pos, _, _, _) = c.seen?;
    let at = super::worlds::seen_at(mind, who).unwrap_or(pos);
    (c.gone_from != Some(at)).then_some(at)
}

/// Whether, standing at `here`, it is with `who` (lot 4a, L3): it sees it
/// alive, within its sight ([`Others::with`] of one in sight). A join
/// ends there.
pub(super) fn joined(world: &World, rules: &Content, here: Pos, who: BodyId) -> bool {
    world.body(who).is_some_and(|b| {
        b.condition().vitality.points() > 0 && within(b.pos(), here, sight_at(world, rules, here))
    })
}

/// What `mind` keeps of each of its own it sees now (lot 4a): where and
/// when, its hunger and its size as they show. Read at each thought. The
/// ones it went to where it believed them and did not see there.
pub(super) fn see_own(world: &World, rules: &Content, here: Pos, mind: &mut Mind) -> Vec<BodyId> {
    let mut missed = Vec::new();
    if rules.needs.others.felt_as_hunger_permille == 0 {
        return missed;
    }
    let sight = sight_at(world, rules, here);
    let now = world.tick().0;
    // One it believed dead, seen alive anywhere: the belief goes (lot 4a,
    // L5; before, only sitting at a veillée within earshot undid it).
    let day = super::today_u32(world);
    let back: Vec<(BodyId, u32)> = mind
        .absences
        .assumed
        .iter()
        .filter(|a| {
            world.body(a.who).is_some_and(|b| {
                b.condition().vitality.points() > 0 && within(b.pos(), here, sight)
            })
        })
        .map(|a| (a.who, a.since))
        .collect();
    for (who, since) in back {
        mind.absences.assumed.retain(|a| a.who != who);
        let nights = day.saturating_sub(since).saturating_sub(1).max(1);
        mind.absences.back_after(who, nights);
    }
    // Where it believed one was and stands in sight of now, not seeing
    // it: it believes it no longer is there (lot 4a, L3: arriving without
    // seeing lowers the belief; no counter, no loop).
    let believed: Vec<(usize, Pos)> = mind
        .own
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let (_, pos, _, _, _) = c.seen?;
            Some((i, super::worlds::seen_at(mind, c.who).unwrap_or(pos)))
        })
        .collect();
    for (i, at) in believed {
        let c = &mut mind.own[i];
        let seen = world
            .body(c.who)
            .is_some_and(|b| b.condition().vitality.points() > 0 && within(b.pos(), here, sight));
        if !seen && within(at, here, sight) && c.gone_from != Some(at) {
            c.gone_from = Some(at);
            missed.push(c.who);
        }
    }
    for c in &mut mind.own {
        if let Some(b) = world.body(c.who)
            && b.condition().vitality.points() > 0
            && within(b.pos(), here, sight)
        {
            c.gone_from = None;
            let condition = b.condition();
            c.seen = Some((
                now,
                b.pos(),
                i64::from(condition.hunger.points()) * 1000,
                condition.size_permille,
                shown(rules, b),
            ));
        }
    }
    missed
}

/// The thinness `b`'s body shows, as an eye reads it: the share of its fat
/// spent, in thousandths of a point ([`crate::Condition::exhaustion_felt`];
/// the block's pot, 22 December 2026: wasting is seen, a child seen thin).
pub(super) fn shown(rules: &Content, b: &crate::Body) -> i64 {
    i64::try_from(b.condition().exhaustion_felt(&rules.needs)).unwrap_or(0)
}

/// Between thoughts (lot 4a, L4; before, a young child's watch of its
/// carer, `carer::glance`): one its last weighing weighed departs from
/// where its course expected it (seen elsewhere, gone out of its sight,
/// not there where it stands in sight of it); it wakes when the lack that
/// adds over its course's next stretch (to its next thought, or an hour)
/// passes what its course led the best other by (D66: the departure could
/// change its weighing). A departure that does not becomes what it
/// expects.
pub(super) fn glance(
    world: &World,
    rules: &Content,
    body: &Body,
    mind: &mut Mind,
    now: u64,
) -> bool {
    let here = body.pos();
    let reach = sight_at(world, rules, here);
    let mut departed: Vec<(usize, Option<Pos>)> = Vec::new();
    for (i, &(who, at, seen_then)) in mind.others_expected.iter().enumerate() {
        let seen = world
            .body(who)
            .filter(|b| b.condition().vitality.points() > 0 && within(b.pos(), here, reach))
            .map(Body::pos);
        let gone = match seen {
            Some(p) => !within(p, at, reach),
            None => seen_then || within(at, here, reach),
        };
        if gone {
            departed.push((i, seen));
        }
    }
    if departed.is_empty() {
        return false;
    }
    let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
    let stretch = mind
        .wake_at
        .map_or(60, |w| w.saturating_sub(now) / per_minute)
        .clamp(1, 1_440);
    let lead = mind.need_glance.others_lead;
    let price = mind.need_glance.apart_price;
    let others = Others::of(world, rules, (body, mind));
    let mut wake = false;
    for &(i, _) in &departed {
        let (who, _, _) = mind.others_expected[i];
        let Some(o) = others.list.iter().find(|o| o.who == who) else {
            continue;
        };
        // Apart from now on: its lack rising from here over the stretch.
        let apart = Other {
            known: false,
            since: 0,
            ..*o
        };
        let mut cost: i64 = 0;
        let mut m = 0;
        while m < stretch {
            let dm = (stretch - m).min(60);
            let felt = others.felt_of(apart, here, m + dm / 2);
            cost = cost.saturating_add(
                i64::try_from(i128::from(dm) * i128::from(price) * i128::from(felt) / 1_000_000)
                    .unwrap_or(i64::MAX),
            );
            m += dm;
        }
        if cost > 0 && cost >= lead {
            wake = true;
        }
    }
    if wake {
        // What it lived is what it expects now (law 3 of the model: a fact
        // seen is a fact): the one seen elsewhere where it saw it, the one
        // not seen nowhere it could tell; its weighing reads them so, and
        // the same departure does not wake it again at the next tick.
        mind.others_lived = departed
            .iter()
            .map(|&(i, seen)| (mind.others_expected[i].0, seen))
            .collect();
        mind.others_expected.clear();
        return true;
    }
    for (i, seen) in departed {
        let e = &mut mind.others_expected[i];
        match seen {
            Some(p) => (e.1, e.2) = (p, true),
            None => e.2 = false,
        }
    }
    false
}
