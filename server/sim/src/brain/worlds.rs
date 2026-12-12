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
//! function** says what its ties are worth going rather than staying,
//! each tie where the mind expects it in each world: the company of D53
//! (each other near it), the share of its own (D2), its spouse and its
//! children (#536, D69), its figure (D69). Who lives where is what it
//! perceives: the hands raised at the fire, those it saw at the fire,
//! where its circle was last seen to live, and one sentence said aloud at
//! the fire, « je viens si tu viens »: one who said it to the mind, or
//! keeps to it, is with it in both worlds ([`Lives::With`]), so that tie
//! no longer pushes it either way (D2's circular count: two spouses each
//! going because the other goes). Nothing here names a family, a
//! campement or a tribe: places, people seen, ties that weigh.

use super::{Mind, attachment_force, child_weight, circle, figure_of, within};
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
    /// Whether it lives near `p` (within a campement's chain, D64).
    fn near(self, p: Pos, chain: i32) -> bool {
        match self {
            Lives::With => true,
            Lives::At(q) => within(q, p, chain),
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
    /// Those it saw beside its circle: at the fire tonight, or those it
    /// left at the home it left.
    pub(super) seen: &'a [BodyId],
    /// Where each lives, as it believes; `None`: where its circle last
    /// saw it live, else unknown.
    pub(super) lives: &'a dyn Fn(BodyId) -> Option<Lives>,
    /// Whom of its family it believes alive.
    pub(super) alive: &'a dyn Fn(BodyId) -> bool,
    /// Whom of the others it believes alive (those seen at the fire are,
    /// and its circle keeps whom it believes alive at each dawn).
    pub(super) others_alive: &'a dyn Fn(BodyId) -> bool,
    /// Its children dead whose death it has not learnt (N8): believed
    /// alive.
    pub(super) unheard: &'a [&'a Body],
}

/// What a mind's ties weigh going rather than staying (lot 1), in per
/// mille of a day of need, a journée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Ties {
    /// All of them: the company, the share of its own, its family, its
    /// attachment.
    pub(super) per_day: i64,
    /// Of them, the share of its own (D2).
    pub(super) mine: i64,
    /// Those near it going, it among them: the heads the food there is
    /// shared among, as it knows them (O14).
    pub(super) heads: u64,
}

/// What `body`'s ties weigh going rather than staying, in the worlds `w`
/// (lot 1): the one weighing of a move's ties, at the fire, at nightfall
/// and in a home trial's judge. Each tie weighs its weight where the other
/// lives near the place, less where it lives near home; one with it in
/// both worlds weighs nothing either way.
pub(super) fn ties(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    w: &Worlds,
) -> Ties {
    let id = body.id();
    let chain = i32::try_from(rules.needs.camps.chain_tiles).unwrap_or(i32::MAX);
    let circle_at = |b: BodyId| mind.own.iter().find(|c| c.who == b).map(|c| c.at);
    let lives = |b: BodyId| (w.lives)(b).or_else(|| circle_at(b).map(Lives::At));
    // The company of D53: each other near it, each a companion; and the
    // heads near the place, for the food there.
    let (mut here, mut there, mut heads) = (0u64, 0u64, 1u64);
    let mut count = |l: Lives| {
        here += 100 * u64::from(l.near(w.from, chain));
        let near = l.near(w.to, chain);
        there += 100 * u64::from(near);
        heads += u64::from(near);
    };
    for &b in w.seen.iter().filter(|&&b| b != id && (w.others_alive)(b)) {
        if let Some(l) = lives(b) {
            count(l);
        }
    }
    for c in mind
        .circle(rules)
        .filter(|c| c.who != id && !w.seen.contains(&c.who) && (w.others_alive)(c.who))
    {
        if let Some(l) = lives(c.who) {
            count(l);
        }
    }
    let company = &rules.needs.company;
    let lack = |others: u64| {
        i64::try_from(company.lacking_hundredths(mind.sociable, others)).unwrap_or(i64::MAX)
    };
    // The share of its own (D2): its circle near the place less near
    // home, at its reach.
    let (by_home, by_place) = circle::shares(
        rules,
        mind.circle(rules).filter(|c| (w.others_alive)(c.who)),
        &|c| match lives(c.who) {
            Some(Lives::With) => None,
            Some(Lives::At(p)) => Some(p),
            None => Some(c.at),
        },
        (w.from, w.to),
        mind.reach_tiles(rules),
    );
    let need = i64::from(company.alone_permille) * i64::from(mind.sociable.min(100)) / 100;
    let own_share = need * (by_place - by_home) / 1000;
    let pull = family(world, rules, (body, mind), w) + attachment(world, rules, (body, mind), w);
    Ties {
        per_day: lack(here) - lack(there) + own_share + pull,
        mine: own_share,
        heads,
    }
}

/// Where `mind` last saw `b` live, as it believes: by its circle, else
/// by what it keeps of its kin (the fire they last sat at, or where it
/// learnt it lives).
pub(super) fn seen_at(mind: &Mind, b: BodyId) -> Option<Pos> {
    mind.own
        .iter()
        .find(|c| c.who == b)
        .map(|c| c.at)
        .or_else(|| mind.kin.get(&b).map(super::search::KinSeen::lives_where))
}

/// Where `b`, one of its family, lives in the worlds `w`: as `w` says,
/// else where it last saw it live, else at its home as far as it knows.
fn kin_lives(mind: &Mind, w: &Worlds, b: BodyId) -> Lives {
    (w.lives)(b)
        .or_else(|| seen_at(mind, b).map(Lives::At))
        .unwrap_or(Lives::At(w.from))
}

/// What `l`, near the place, weighs going rather than staying: `weight`
/// near the place, less `weight` near home.
fn side(rules: &Content, w: &Worlds, l: Lives, weight: i64) -> i64 {
    let chain = i32::try_from(rules.needs.camps.chain_tiles).unwrap_or(i32::MAX);
    weight * (i64::from(l.near(w.to, chain)) - i64::from(l.near(w.from, chain)))
}

/// What `body`'s family weighs going rather than staying in the worlds
/// `w` (D56, amended 24 November 2026; the project lead: "un poids de la
/// famille à part de la compagnie", "s'il y a des enfants, il y a encore
/// plus de poids"; amended by lot 1 of the moves, 11 December 2026: each
/// where it lives in each world): its spouse `family.spouse_permille`;
/// with the dependence count deciding and attachment on (D69, amended 8
/// December 2026), each child of its own by the curve at its age and its
/// own care ([`child_weight`]); without the count, each child under
/// sixteen `family.child_permille` on its mother's side. One with it in
/// both worlds (it keeps to it, or is carried by it) weighs nothing.
pub(super) fn family(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    w: &Worlds,
) -> i64 {
    let id = body.id();
    let fam = &rules.needs.family;
    let mut pull = body.spouse().filter(|&s| (w.alive)(s)).map_or(0, |s| {
        side(
            rules,
            w,
            kin_lives(mind, w, s),
            i64::from(fam.spouse_permille),
        )
    });
    let dep = &rules.needs.dependence;
    let ours = |c: &Body| c.mother() == Some(id) || c.father() == Some(id);
    if dep.decides() && dep.attachment_permille > 0 {
        let children = world
            .bodies()
            .iter()
            .chain(w.unheard.iter().copied())
            .filter(|c| ours(c) && (w.alive)(c.id()));
        for child in children {
            let weight = i64::try_from(child_weight(world, rules, mind, child)).unwrap_or(i64::MAX);
            pull += side(rules, w, kin_lives(mind, w, child.id()), weight);
        }
    } else if fam.child_permille > 0 && !dep.decides() {
        for child in world.bodies() {
            if world.age_milli(child) >= 16_000 || !ours(child) || !(w.alive)(child.id()) {
                continue;
            }
            if let Some(mother) = child.mother().filter(|&m| m != id && (w.alive)(m)) {
                pull += side(
                    rules,
                    w,
                    kin_lives(mind, w, mother),
                    i64::from(fam.child_permille),
                );
            }
        }
    }
    pull
}

/// What `body`'s attachment weighs going rather than staying in the
/// worlds `w` (D69, amended 8 December 2026: the law of attachment, aimed
/// at a person, never the hearth): its figure near the place pulls it
/// there by its force ([`attachment_force`]), near home holds it; one it
/// knows to live at another hearth weighs nothing (leaving here does not
/// leave it).
pub(super) fn attachment(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    w: &Worlds,
) -> i64 {
    let Some(figure) = figure_of(world, mind) else {
        return 0;
    };
    let elsewhere = mind
        .kin
        .get(&figure)
        .is_some_and(super::search::KinSeen::lives_elsewhere);
    let l = (w.lives)(figure)
        .or_else(|| {
            mind.own
                .iter()
                .find(|c| c.who == figure)
                .map(|c| Lives::At(c.at))
        })
        .or((!elsewhere).then_some(Lives::At(w.from)));
    l.map_or(0, |l| {
        side(rules, w, l, attachment_force(world, rules, (body, mind)))
    })
}

/// The two others among `among` whose ties weigh the most to `body` (lot
/// 1): those to whom it would say « je viens si tu viens » first. Its
/// spouse, a child of its own by the curve at its age, its figure by its
/// attachment, and each of its circle by its share; the lower number at a
/// tie. Nobody with no weight.
pub(super) fn heaviest(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    among: &[BodyId],
) -> Vec<BodyId> {
    let id = body.id();
    let company = &rules.needs.company;
    let need = u64::from(company.alone_permille) * u64::from(mind.sociable.min(100)) / 100;
    let full = circle::whole(rules);
    let all: u64 = mind
        .circle(rules)
        .map(|c| u64::from(c.weight).min(full))
        .sum();
    let figure = figure_of(world, mind);
    let mut ranked: Vec<(u64, BodyId)> = among
        .iter()
        .filter(|&&b| b != id)
        .filter_map(|&b| {
            let other = world.body(b)?;
            let mut weight = 0;
            if body.spouse() == Some(b) {
                weight += u64::from(rules.needs.family.spouse_permille);
            }
            if other.mother() == Some(id) || other.father() == Some(id) {
                weight += child_weight(world, rules, mind, other);
            }
            if figure == Some(b) {
                weight += u64::try_from(attachment_force(world, rules, (body, mind))).unwrap_or(0);
            }
            if let Some(c) = mind.circle(rules).find(|c| c.who == b) {
                weight += need * u64::from(c.weight).min(full) / all.max(1);
            }
            (weight > 0).then_some((weight, b))
        })
        .collect();
    ranked.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.into_iter().take(2).map(|(_, b)| b).collect()
}
