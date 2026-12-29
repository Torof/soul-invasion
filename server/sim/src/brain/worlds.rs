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
use super::{Mind, far, within};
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
    /// Near it by so much in each world, per mille, staying then going,
    /// with no place said (the lack of what is expected, in shadow,
    /// [`super::presence`]: a presence it counted on, a presence it had).
    /// Such worlds have no places: the mouths are not read, and its care
    /// for a child is the child's figure's part, the mind near it by so
    /// much, as a night apart reads it ([`super::worth::own_apart`]).
    Near(i64, i64),
}

impl Lives {
    /// How near it lives to `p`, in per mille (the groups held in minds,
    /// lot 1: one slope, [`falls`] at the mind's `reach`; before, a
    /// campement's chain for the company and the family, the slope for
    /// the share of its own).
    fn near(self, p: Pos, reach: u64) -> i64 {
        match self {
            Lives::With => 1000,
            Lives::Near(..) => 0,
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

/// The fills of a mind's needs in one world, per mille: how much of each
/// need those near fill (food per mouth and belonging, 12 December 2026).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fills {
    /// The intimate need: a refuge near.
    pub(super) intimate: i64,
    /// The relational need: one's own near.
    pub(super) relational: i64,
    /// The collective need, the night's safety: those held « us » near.
    pub(super) collective: i64,
}

/// What a mind's ties weigh going rather than staying (lot 1; the groups
/// held in minds, lot 1; food per mouth and belonging), in per mille of a
/// day of need, a journée.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Ties {
    /// All of them, account by account, a loss weighing its fear of
    /// losing times a gain (decision lot 2: its own dial): the four lacks (the food of its
    /// children apart: [`Ties::care_going`]).
    pub(super) per_day: i64,
    /// The night's safety (the collective need), going rather than
    /// staying, unweighed.
    pub(super) safety: i64,
    /// Of `per_day`, the safety as weighed.
    pub(super) safety_held: i64,
    /// The intimate and relational needs and the care, going rather than
    /// staying, unweighed: its own.
    pub(super) mine: i64,
    /// What those its choice touches gain or lose going rather than
    /// staying, as it weighs them (E1 of the cell), weighed.
    pub(super) theirs: i64,
    /// Those near it going, it among them: the mouths the food there is
    /// shared among, as it knows them (the hosts among them).
    pub(super) heads: u64,
    /// Of `heads`, those too young to gather (`pooling.fed_until_years`,
    /// their age as seen).
    pub(super) young: u64,
    /// Those near its home staying, it among them: the mouths at home.
    pub(super) heads_home: u64,
    /// Of `heads_home`, those too young to gather.
    pub(super) young_home: u64,
    /// Its care for its children who eat where it eats (with it in both
    /// worlds), per mille summed: their food is weighed with its own.
    pub(super) care_going: u64,
    /// Its fills staying and going (the vivarium's measure).
    pub(super) here: Fills,
    /// Its fills going.
    pub(super) there: Fills,
    /// Each lack going rather than staying, weighed: intimate,
    /// relational, collective, care (its children's figure and safety).
    pub(super) held: [i64; 4],
    /// The intimate, relational and collective needs and the care, going
    /// rather than staying, unweighed (the lack of what is expected, in
    /// shadow).
    pub(super) needs: [i64; 4],
}

/// One union: `1 - Π(1 - x)`, the inputs `x` in millionths, kept as the
/// product of what stays empty (B, D: each one fills a part of what is
/// still empty; the next fills only what remains).
#[derive(Clone, Copy)]
struct Union(i128);

impl Union {
    const WHOLE: i128 = 1_000_000;

    fn new() -> Self {
        Self(Self::WHOLE)
    }

    /// One more input, in millionths (negative: one who pushes away).
    fn add(&mut self, x: i128) {
        let left = (Self::WHOLE - x.min(Self::WHOLE)).max(0);
        self.0 = self.0 * left / Self::WHOLE;
    }

    /// What is filled, per mille.
    fn fill(self) -> i64 {
        i64::try_from((Self::WHOLE - self.0) / 1000).unwrap_or(0)
    }
}

/// What `body`'s ties weigh going rather than staying, in the worlds `w`:
/// the one weighing of a move's ties, at the fire, at nightfall and in a
/// home trial's judge (food per mouth and belonging, 12 December 2026;
/// the synthesis § 5 and 6). **Four lacks**, each filled by the union law
/// `1 - Π(1 - input × near ÷ scale)`, never a sum: the **intimate** need
/// by the refuge of each (the good it holds of it) and the attachment to
/// its figure (D69), at the scale of one; the **relational** by the
/// strength of each tie (its recent hours, Hall's curve), at
/// `moving.relational_scale`; the **collective**, the night's safety, by
/// those it holds « us » ([`super::circle::Close::us`]), at the company's
/// enough (D53, 2 to 6 by the sociability); and the **care**, its
/// children's own needs at its care by the curve (their figure near,
/// their safety; their food with its own, [`Ties::care_going`]). Each
/// need weighs `moving.*_permille` at its emptiest times the sociability
/// (réglé, B), the intimate raised by its alarm as a child's attachment
/// is (D69: `dependence.alarm_percent`; B: fear seeks the refuge). Each
/// account a gain once, a loss its own fear of losing times a gain
/// (decision lot 2, 19 December 2026: a tie is held; before, one
/// `moving.loss_percent` for all), against the world
/// it stays in. One with it in both worlds weighs nothing either way;
/// one whose place it never knew, nothing, as one whose home it
/// doubts ([`Mind::lives_at`]). Nothing is read from the
/// world: who lives where, alive or not, is its notebook, what it saw at
/// the fire, and the words said there.
#[allow(
    clippy::too_many_lines,
    clippy::similar_names,
    clippy::many_single_char_names,
    reason = "the four lacks read in one pass over its own, each here and there"
)]
pub(super) fn ties(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    w: &Worlds,
) -> Ties {
    let id = body.id();
    let m = &rules.needs.moving;
    let chain = i32::try_from(rules.needs.camps.chain_tiles).unwrap_or(i32::MAX);
    let reach = mind.reach_tiles(rules);
    let loss = mind.loss_percent(rules);
    let v = |x: i64| if x >= 0 { x } else { x * loss / 100 };
    let today = super::today_u32(world);
    let lives = |b: BodyId| (w.lives)(b).or_else(|| mind.lives_at(b, today).map(Lives::At));
    let young_days = i64::from(rules.needs.pooling.fed_until_years)
        * i64::from(world.calendar().days_per_age_year().max(1));
    let young = |born: i64| world.today() - born < young_days;
    // The mouths near each home, it among them (the hosts as mouths).
    let (mut heads, mut heads_home, mut young_to, mut young_home) = (1u64, 1u64, 0u64, 0u64);
    let mut mouth = |l: Lives, born: i64| {
        let (to, home) = match l {
            Lives::With => (true, true),
            Lives::Near(..) => (false, false),
            Lives::At(q) => (within(q, w.to, chain), within(q, w.from, chain)),
        };
        let y = u64::from(young(born));
        heads += u64::from(to);
        young_to += y * u64::from(to);
        heads_home += u64::from(home);
        young_home += y * u64::from(home);
    };
    let born_of = |b: BodyId| {
        mind.close(b)
            .map(|c| c.born)
            .or_else(|| world.body(b).map(Body::born_day))
            .unwrap_or(0)
    };
    for &b in w.seen.iter().filter(|&&b| b != id && (w.alive)(b)) {
        if let Some(l) = lives(b) {
            mouth(l, born_of(b));
        }
    }
    for c in mind
        .circle(rules)
        .filter(|c| c.who != id && !w.seen.contains(&c.who) && (w.alive)(c.who))
    {
        if let Some(l) = lives(c.who) {
            mouth(l, c.born);
        }
    }
    // The enough of the night's safety, in hundredths of a body.
    let enough = i128::from(rules.needs.company.enough_hundredths(mind.sociable).max(1));
    let scale = i128::from(m.relational_scale.max(1));
    // Its figure (E2 of the cell): the figure's part of its intimate need
    // filled by it alone, at its attachment; the rest by the union of the
    // others, at its sociability.
    let held_fig = mind.attachment(world, rules, body, w.alive);
    let part = i128::from(held_fig.part);
    let near = |l: Lives| match l {
        Lives::Near(here, there) => (i128::from(here), i128::from(there)),
        _ => (
            i128::from(l.near(w.from, reach)),
            i128::from(l.near(w.to, reach)),
        ),
    };
    // Each other of its notebook, where it believes it lives: its inputs
    // to the unions here and there, in millionths.
    let mut people: Vec<Person> = Vec::new();
    let mut figure_near = (0i128, 0i128);
    let mut children: Vec<(Lives, u64, u64)> = Vec::new();
    let mut seen_us: Vec<Lives> = Vec::new();
    for c in mind
        .circle(rules)
        .filter(|c| c.who != id && (w.alive)(c.who))
    {
        let Some(l) = lives(c.who) else {
            continue;
        };
        let (h, t) = near(l);
        let fig = held_fig.figure == Some(c.who);
        if fig {
            figure_near = (h, t);
        }
        let refuge = if fig {
            0
        } else {
            i128::from(mind.refuge(rules, c.who))
        };
        let s = i128::from(c.strength(rules));
        let us = c.us();
        if us {
            seen_us.push(l);
        }
        let mut cared = false;
        if c.child {
            let days = u64::try_from(world.today() - c.born).unwrap_or(0);
            let age = days * 1000 / u64::from(world.calendar().days_per_age_year().max(1));
            let care = super::care_permille(rules, mind, age);
            if care > 0 {
                children.push((l, care, age));
                cared = true;
            }
        }
        people.push(Person {
            who: c.who,
            fig,
            cared,
            intimate: (refuge * h, refuge * t),
            relational: (s * h / scale, s * t / scale),
            collective: us.then(|| (h * 100_000 / enough, t * 100_000 / enough)),
        });
    }
    let column = |f: &dyn Fn(&Person) -> Option<i128>| -> Without {
        Without::of(&people.iter().filter_map(f).collect::<Vec<_>>())
    };
    let i_here = column(&|p| Some(p.intimate.0));
    let i_there = column(&|p| Some(p.intimate.1));
    let r_here = column(&|p| Some(p.relational.0));
    let r_there = column(&|p| Some(p.relational.1));
    let c_here = column(&|p| p.collective.map(|c| c.0));
    let c_there = column(&|p| p.collective.map(|c| c.1));
    let intimate_fill = |fig: i128, others: i64| {
        i64::try_from((part * fig + (1000 - part) * i128::from(others)) / 1000).unwrap_or(0)
    };
    let here = Fills {
        intimate: intimate_fill(figure_near.0, i_here.full),
        relational: r_here.full,
        collective: c_here.full,
    };
    let there = Fills {
        intimate: intimate_fill(figure_near.1, i_there.full),
        relational: r_there.full,
        collective: c_there.full,
    };
    let social = i64::from(mind.sociable.min(100));
    let alarm = i64::try_from(super::alarm_permille(world, rules, (body, mind), 0)).unwrap_or(0);
    let raise = 100 + i64::from(rules.needs.dependence.alarm_percent) * alarm / 1000;
    let weigh = |permille: u32, fill: i64| i64::from(permille) * fill / 1000 * social / 100;
    // The intimate need: the figure's part at its attachment (a law of
    // the brain, D69, whatever its sociability), the rest at its
    // sociability.
    let im = i64::from(m.intimate_permille);
    let p64 = held_fig.part;
    let figure_value = |fig: i128| {
        im * p64 / 1000 * i64::try_from(fig).unwrap_or(0) / 1000 * held_fig.weight / 100
    };
    let rest_value = |others: i64| im * (1000 - p64) / 1000 * others / 1000 * social / 100;
    let intimate = |fig: i128, others: i64| figure_value(fig) + rest_value(others);
    let d_intimate = (intimate(figure_near.1, i_there.full) - intimate(figure_near.0, i_here.full))
        * raise
        / 100;
    let d_relational = weigh(m.relational_permille, there.relational)
        - weigh(m.relational_permille, here.relational);
    let d_collective = weigh(m.collective_permille, there.collective)
        - weigh(m.collective_permille, here.collective);
    // The care: each child's own needs where it lives in each world, at
    // its care: its figure's part, the curve at its age, filled by it
    // alone as it believes (it holds its tie to it to be its own to it:
    // a simplification, said), the rest by its other parent as the mind
    // knows it (its spouse) (E2 of the cell: before, a union of the two,
    // so that one parent replaced the other); the safety of those it
    // holds « us » near the child (it among them where it lives); its
    // food with its own when it eats where it does.
    let spouse = body
        .spouse()
        .and_then(|s| lives(s).filter(|_| (w.alive)(s)));
    let place = |l: Lives, going: bool| match l {
        Lives::With | Lives::Near(..) => {
            if going {
                w.to
            } else {
                w.from
            }
        }
        Lives::At(q) => q,
    };
    let mut care_going = 0u64;
    let mut d_care = 0i64;
    let mut care_plain = 0i64;
    for &(l, care, age) in &children {
        if l == Lives::With {
            care_going += care;
        }
        let its_part = i128::from(rules.needs.ages.attachment_percent(age).min(100)) * 10;
        let mut needs = [0i64; 2];
        if let Lives::Near(here, there) = l {
            let part = i64::try_from(its_part).unwrap_or(0);
            needs = [
                im * part / 1000 * here / 1000,
                im * part / 1000 * there / 1000,
            ];
        }
        for (k, going) in [(0, false), (1, true)] {
            if matches!(l, Lives::Near(..)) {
                break;
            }
            let at = place(l, going);
            let me = if going { w.to } else { w.from };
            let mine = i128::from(falls_at(me, at, reach));
            let other = spouse.map_or(0, |s| i128::from(falls_at(place(s, going), at, reach)));
            let figure = (its_part * mine + (1000 - its_part) * other) / 1000;
            let mut safe = Union::new();
            safe.add(mine * 100_000 / enough);
            for &u in &seen_us {
                let n = i128::from(falls_at(place(u, going), at, reach));
                safe.add(n * 100_000 / enough);
            }
            needs[k] = im * i64::try_from(figure).unwrap_or(0) / 1000
                + i64::from(m.collective_permille) * safe.fill() / 1000;
        }
        let cared = (needs[1] - needs[0]) * i64::try_from(care).unwrap_or(0) / 1000;
        care_plain += cared;
        d_care += v(cared);
    }
    // A child of its own it knows of and never saw lives with its mother
    // (the projection audit, Fenush: never « at its home »): its needs
    // are hers to fill; it eats where she does.
    for &(mother, _) in &mind.expecting {
        if mother != id && (w.alive)(mother) && lives(mother) == Some(Lives::With) {
            care_going += super::care_permille(rules, mind, 0);
        }
    }
    // Those its choice touches (E1 of the cell, 16 December 2026; the
    // study's L1: Kelley and Thibaut 1978, Aron et al. 1991, Baumeister
    // et al. 1994): each of its own but its children (their lot is its
    // care, D69) loses or gains what it fills of their needs, near them
    // in one world and not the other, and it weighs that by its own
    // beliefs: it holds what it is to them to be what they are to it (a
    // simplification, said: what it would lack of them, the union's
    // margin, is what they would lack of it), at the weight of their rank
    // among its ties, 1 / (1 + k·N) (Jones and Rachlin 2006), a loss
    // twice a gain as its own. One with it in both worlds gains or loses
    // nothing of it.
    let mut theirs = 0i64;
    if let Some(k) = m.others_k_permille {
        let ranks = mind.ranks(world, rules, body, (&held_fig, w.alive));
        let (mut ii, mut ri, mut ci) = (0usize, 0usize, 0usize);
        for p in &people {
            let (i, r) = (ii, ri);
            ii += 1;
            ri += 1;
            let c = p.collective.map(|_| {
                ci += 1;
                ci - 1
            });
            if p.cared {
                continue;
            }
            let margin = |going: bool| -> i64 {
                let (iu, ru, cu) = if going {
                    (&i_there, &r_there, &c_there)
                } else {
                    (&i_here, &r_here, &c_here)
                };
                let intimate = if p.fig {
                    figure_value(if going { figure_near.1 } else { figure_near.0 })
                } else {
                    rest_value(iu.full) - rest_value(iu.without[i])
                };
                let collective = c.map_or(0, |c| {
                    weigh(m.collective_permille, cu.full)
                        - weigh(m.collective_permille, cu.without[c])
                });
                intimate + weigh(m.relational_permille, ru.full)
                    - weigh(m.relational_permille, ru.without[r])
                    + collective
            };
            let n = ranks
                .iter()
                .find(|x| x.0 == p.who)
                .map_or(u64::MAX / 2, |x| x.1);
            let at_rank = 1_000_000 / (1000 + u64::from(k).saturating_mul(n)).max(1);
            let lot = (margin(true) - margin(false)) * i64::try_from(at_rank).unwrap_or(0) / 1000;
            theirs += v(lot);
        }
    }
    let held = [v(d_intimate), v(d_relational), v(d_collective), d_care];
    Ties {
        per_day: held.iter().sum::<i64>() + theirs,
        safety: d_collective,
        safety_held: held[2],
        mine: d_intimate + d_relational + d_care,
        theirs,
        heads,
        young: young_to,
        heads_home,
        young_home,
        care_going,
        here,
        there,
        held,
        needs: [d_intimate, d_relational, d_collective, care_plain],
    }
}

/// One of a mind's own as a move's weighing reads it (E1 of the cell):
/// its inputs to the unions of the mind's needs, here and there, in
/// millionths.
struct Person {
    who: BodyId,
    /// Its figure: its part is not of the unions.
    fig: bool,
    /// A child of its own it cares for: its lot is the care.
    cared: bool,
    intimate: (i128, i128),
    relational: (i128, i128),
    /// Held « us »: its input to the night's safety.
    collective: Option<(i128, i128)>,
}

/// A union's fill, per mille, and its fill without each input in turn
/// (E1 of the cell: what each one adds).
struct Without {
    full: i64,
    without: Vec<i64>,
}

impl Without {
    fn of(xs: &[i128]) -> Self {
        let left: Vec<i128> = xs
            .iter()
            .map(|&x| (Union::WHOLE - x.min(Union::WHOLE)).max(0))
            .collect();
        let n = left.len();
        let mut pre = vec![Union::WHOLE; n + 1];
        for i in 0..n {
            pre[i + 1] = pre[i] * left[i] / Union::WHOLE;
        }
        let mut suf = vec![Union::WHOLE; n + 1];
        for i in (0..n).rev() {
            suf[i] = suf[i + 1] * left[i] / Union::WHOLE;
        }
        let fill = |p: i128| i64::try_from((Union::WHOLE - p) / 1000).unwrap_or(0);
        Self {
            full: fill(pre[n]),
            without: (0..n)
                .map(|i| fill(pre[i] * suf[i + 1] / Union::WHOLE))
                .collect(),
        }
    }
}

/// How near one living at `q` is to `p`, per mille, at `reach` ([`falls`]).
fn falls_at(q: Pos, p: Pos, reach: u64) -> u64 {
    let d = u64::try_from(far(q, p).isqrt()).unwrap_or(u64::MAX);
    falls(d, reach)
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
    (w.lives)(who)
        .or(mind.lives_at(who, super::today_u32(world)).map(Lives::At))
        .map_or(0, |l| {
            mind.tie_of(world, rules, body, c) * (l.near(w.to, reach) - l.near(w.from, reach))
                / 1000
        })
}

#[cfg(test)]
mod tests {
    use super::Union;

    #[test]
    fn the_union_law_saturates() {
        // Food per mouth and belonging (12 December 2026, B and D): a need
        // is filled by the union of its inputs, 1 - Π(1 - x), never their
        // sum: each more fills less, the whole never passed.
        let filled = |inputs: &[i128]| {
            let mut u = Union::new();
            for &x in inputs {
                u.add(x);
            }
            u.fill()
        };
        assert_eq!(filled(&[]), 0);
        assert_eq!(filled(&[500_000]), 500);
        assert_eq!(filled(&[500_000, 500_000]), 750);
        assert_eq!(filled(&[500_000; 3]), 875);
        assert_eq!(filled(&[1_000_000, 500_000]), 1000, "whole, no more");
        assert_eq!(filled(&[2_000_000]), 1000);
        let mut last = 0;
        let mut step = i64::MAX;
        for n in 1..=20 {
            let now = filled(&vec![100_000; n]);
            assert!(now > last && now - last <= step && now < 1000, "{n}: {now}");
            (step, last) = (now - last, now);
        }
    }
}
