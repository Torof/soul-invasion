//! The worlds weighed (lot 1 of the moves, 11 December 2026; the project
//! lead: « que les 3 systèmes personne, famille, campement, voire même
//! tribu d'ailleurs, puissent s'interchanger… je veux pas qu'on souffle,
//! mais je veux des modèles qui s'établissent naturellement »; the
//! synthesis
//! `content/ai-reserve/review/vivarium/lot-5/demenagements/etude-3-niveaux/tour-2/synthese-2026-12-11.md`
//! and the design `C-systeme.md` of the same round).
//!
//! A world is « I live at this place, and these people live near me ». A
//! move compares two: staying at its home, going to a place. **One
//! function** says what its ties are worth going rather than staying
//! (amended by the groups held in minds, lot 1, 12 December 2026): the
//! safety of the nights, once, by how many will sleep near it, and each
//! person of its notebook once ([`super::circle`]: the learnt tie, the
//! care for its child, the attachment to its figure), where the mind
//! expects it in each world; before, the company of D53, the share of its
//! own (D2), its spouse and children (#536, D69) and its figure (D69), so
//! that one person entered three or four terms. Who lives where is what
//! it perceives: the hands raised at the fire, those it saw at the fire,
//! where its notebook last saw it live, and one sentence said aloud at
//! the fire, « je viens si tu viens »: one who said it to the mind, or
//! keeps to it, is with it in both worlds ([`Lives::With`]), so that tie
//! no longer pushes it either way (D2's circular count: two spouses each
//! going because the other goes). Nothing here names a family, a
//! campement or a tribe: places, people seen, ties that weigh.

use super::place::falls;
use super::{Mind, child_care, far, within};
use crate::content::Content;
use crate::{Body, BodyId, Pos, World};

/// Where another lives in a world a mind weighs (lot 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lives {
    /// With it, wherever it lives: it comes if it comes (said at the
    /// fire), or keeps to it.
    With,
    /// At a place, whatever it does.
    At(Pos),
}

impl Lives {
    /// How near it lives to `p`, in per mille (the groups held in minds,
    /// lot 1: one slope, [`falls`] at the mind's `reach`; before, a
    /// campement's chain for the company and the family, the slope for
    /// the share of its own).
    fn near(self, p: Pos, reach: u64) -> i64 {
        match self {
            Lives::With => 1000,
            Lives::At(q) => {
                let d = u64::try_from(far(q, p).isqrt()).unwrap_or(u64::MAX);
                i64::try_from(falls(d, reach)).unwrap_or(0)
            }
        }
    }
}

/// Two worlds a mind weighs (lot 1): it lives at `from` (staying) or at
/// `to` (going); each other lives where `lives` says, as it believes.
pub(super) struct Worlds<'a> {
    /// Its home staying.
    pub(super) from: Pos,
    /// Its home going.
    pub(super) to: Pos,
    /// Those it saw beside its notebook: at the fire tonight, or those it
    /// left at the home it left.
    pub(super) seen: &'a [BodyId],
    /// Where each lives, as it believes; `None`: where its notebook last
    /// saw it live, else unknown (weighing nothing).
    pub(super) lives: &'a dyn Fn(BodyId) -> Option<Lives>,
    /// Whom it believes alive (its notebook keeps whom it believed alive
    /// at dawn; a death learnt since).
    pub(super) alive: &'a dyn Fn(BodyId) -> bool,
}

/// What a mind's ties weigh going rather than staying (lot 1; the groups
/// held in minds, lot 1), in per mille of a day of need, a journée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Ties {
    /// All of them, account by account, a loss weighing
    /// `moving.loss_percent` of a gain: the safety of the nights and each
    /// person of its notebook.
    pub(super) per_day: i64,
    /// The safety of the nights, going rather than staying, unweighed.
    pub(super) safety: i64,
    /// Of `per_day`, the safety as weighed.
    pub(super) safety_held: i64,
    /// Its notebook, going rather than staying, unweighed: each person
    /// once, where it will live.
    pub(super) mine: i64,
    /// Those near it going, it among them: the heads the food there is
    /// shared among, as it knows them (O14).
    pub(super) heads: u64,
}

/// What `body`'s ties weigh going rather than staying, in the worlds `w`:
/// the one weighing of a move's ties, at the fire, at nightfall and in a
/// home trial's judge (the groups held in minds, lot 1, 12 December 2026).
/// Two accounts, in one currency with the land's: **the safety of the
/// nights** (D53's company, once, a place's account: what it lacks with
/// those who will sleep near it, `company.lacking_hundredths`, each other
/// near by the slope), and **each person of its notebook once**, its
/// weight ([`Mind::tie_of`]) by how near it lives to the place less to
/// home. Each account a gain once, a loss `moving.loss_percent`, against
/// the world it stays in. One with it in both worlds weighs nothing either
/// way; one whose place it never knew, nothing. Nothing is read from the
/// world: who lives where, alive or not, is its notebook, what it saw at
/// the fire, and the words said there.
pub(super) fn ties(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    w: &Worlds,
) -> Ties {
    let id = body.id();
    let chain = i32::try_from(rules.needs.camps.chain_tiles).unwrap_or(i32::MAX);
    let reach = mind.reach_tiles(rules);
    let loss = i64::from(rules.needs.moving.loss_percent.max(100));
    let v = |x: i64| if x >= 0 { x } else { x * loss / 100 };
    let lives =
        |b: BodyId| (w.lives)(b).or_else(|| mind.close(b).and_then(|c| c.at).map(Lives::At));
    // The safety: each other near, in thousandths of a body; and the
    // heads near the place within a campement's chain, for the food
    // there (O14, lot 2's).
    let (mut here, mut there, mut heads) = (0i64, 0i64, 1u64);
    let mut count = |l: Lives| {
        here += l.near(w.from, reach);
        there += l.near(w.to, reach);
        heads += u64::from(match l {
            Lives::With => true,
            Lives::At(q) => within(q, w.to, chain),
        });
    };
    for &b in w.seen.iter().filter(|&&b| b != id && (w.alive)(b)) {
        if let Some(l) = lives(b) {
            count(l);
        }
    }
    for c in mind
        .circle(rules)
        .filter(|c| c.who != id && !w.seen.contains(&c.who) && (w.alive)(c.who))
    {
        if let Some(l) = lives(c.who) {
            count(l);
        }
    }
    let company = &rules.needs.company;
    let lack = |others: i64| {
        let hundredths = u64::try_from(others / 10).unwrap_or(0);
        i64::try_from(company.lacking_hundredths(mind.sociable, hundredths)).unwrap_or(i64::MAX)
    };
    let safety = lack(here) - lack(there);
    // Each person of its notebook once, where it will live.
    let mut persons = 0;
    let mut held = 0;
    let mut person = |weight: i64, l: Lives| {
        let d = weight * (l.near(w.to, reach) - l.near(w.from, reach)) / 1000;
        persons += d;
        held += v(d);
    };
    for c in mind
        .circle(rules)
        .filter(|c| c.who != id && (w.alive)(c.who))
    {
        if let Some(l) = lives(c.who) {
            person(mind.tie_of(world, rules, body, c), l);
        }
    }
    // A child of its own it knows of and never saw lives with its mother
    // (the projection audit, Fenush: never « at its home »).
    for &(mother, _) in &mind.expecting {
        if let Some(l) = lives(mother).filter(|_| mother != id && (w.alive)(mother)) {
            let born = i64::from(rules.needs.moving.tie_permille)
                + i64::try_from(child_care(rules, mind, 0)).unwrap_or(i64::MAX);
            person(born, l);
        }
    }
    let safety_held = v(safety);
    Ties {
        per_day: held + safety_held,
        safety,
        safety_held,
        mine: persons,
        heads,
    }
}

/// Where `mind` last saw `b` live, as it believes: by its notebook, else
/// by what it keeps of its kin (the fire they last sat at, or where it
/// learnt it lives).
pub(super) fn seen_at(mind: &Mind, b: BodyId) -> Option<Pos> {
    mind.close(b)
        .and_then(|c| c.at)
        .or_else(|| mind.kin.get(&b).map(super::search::KinSeen::lives_where))
}

/// The two others among `among` whose ties weigh the most to `body` (lot
/// 1): those to whom it would say « je viens si tu viens » first, each by
/// its weight in its notebook ([`Mind::tie_of`]; the groups held in minds,
/// lot 1: one weight per person); the lower number at a tie. Nobody with
/// no weight.
pub(super) fn heaviest(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    among: &[BodyId],
) -> Vec<BodyId> {
    let id = body.id();
    let mut ranked: Vec<(i64, BodyId)> = among
        .iter()
        .filter(|&&b| b != id)
        .filter_map(|&b| {
            let c = mind.circle(rules).find(|c| c.who == b)?;
            let weight = mind.tie_of(world, rules, body, c);
            (weight > 0).then_some((weight, b))
        })
        .collect();
    ranked.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.into_iter().take(2).map(|(_, b)| b).collect()
}

/// What `who` alone, of `body`'s notebook, weighs going rather than
/// staying in the worlds `w`, unweighed: its weight times how much nearer
/// it lives to the place than to home (the tests' reading of one person).
#[cfg(test)]
pub(super) fn one(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    w: &Worlds,
    who: BodyId,
) -> i64 {
    let reach = mind.reach_tiles(rules);
    let Some(c) = mind.close(who) else {
        return 0;
    };
    (w.lives)(who).or(c.at.map(Lives::At)).map_or(0, |l| {
        mind.tie_of(world, rules, body, c) * (l.near(w.to, reach) - l.near(w.from, reach)) / 1000
    })
}
