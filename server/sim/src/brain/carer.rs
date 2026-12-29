//! A young child keeps to its carer it sees (D56 and D47, amended 1
//! December 2026, lot C, O16 of the brain audit).
//!
//! Before, a child under the content's `decisions.follows_mother_years`
//! took its mother's decision at the morning fire (her group, her place
//! alone) and then lived the day on its own: it went home alone in the
//! evening instead of going with her, and of 280 children lost in the dark
//! in six runs, 274 were lost without their mother. The real process
//! (Konner 2005, quoting Blurton Jones 1993 for the Hadza and Hill and
//! Hurtado for the Ache; Draper 1976 for the !Kung): a young child stays
//! with the carer it sees, walks where she walks and goes home when she
//! goes; its own sight and pace limit it, and when it loses sight of her
//! it looks for her where it last saw her. Nothing here reads a mind:
//! what a child knows of its carer is what its eyes give.
//!
//! - **Its carer**: with the dependence count deciding (D69, step 2, the
//!   children's lot of 3 December 2026: no age written), its person by
//!   the count (who fed, carried and lay near it most lately: its mother,
//!   a grandmother, anyone), while what others give it, raised by the
//!   alarm its body feels (the dark among it), is half or more of what it
//!   eats (`dependence.keeps_to_permille`); a body that feeds itself keeps
//!   to nobody. Without the count, as before: its mother while she lives,
//!   else its father, under `decisions.follows_mother_years`. **With the
//!   law of attachment** (D69, amended 8 December 2026): its figure, while
//!   its attachment (the curve at its age, its innate attachment, its
//!   alarm, the dark among it) is `keeps_to_permille` of the full force or
//!   more, whoever feeds it ([`by_attachment`]); left in camp by day when
//!   grown ones are there besides her, within its sight of the camp
//!   ([`stays_in_camp`]); in the dark it lies by her.
//! - **Seen**: within its own sight from where it stands, alive, lying or
//!   standing, awake or asleep ([`super::sight_at`], the same eyes as a
//!   grown body's: a simplification, named).
//! - **She walks away**: it walks behind her ([`crate::Intention::Follow`]:
//!   her way whole when near, else to where it sees her), at its own pace.
//!   A child its hearth feeds, standing at its camp, lets her go: it is
//!   left in camp (D58; with the dependence count, one its hearth feeds
//!   more than any one person, D69 step 3; !Kung and Hadza children of
//!   some three to eight stay in camp when their mothers go out).
//! - **She stands in its sight**: it lives its own day, but no walk of its
//!   own takes it beyond its sight of her (the leash, [`leashed`]), but for
//!   thirst: neither its end nor, along the part of its way it sees, any
//!   point where, with the sight it will have there, it would no longer
//!   see her (lot 3d of the mental map, 4 December 2026: before, only the
//!   end was asked, with its sight from where it stood; its first step
//!   into a wood, or one tile beyond its sight of her, lost her, it walked
//!   back to her, saw her and set off again, every tick, 8,925 times on
//!   seed 503). In the dark, near her, it lies down by her.
//! - **Out of its sight**: it walks to where it last saw her, if it saw
//!   her lately enough (`decisions.carer_look_minutes`, by day and by
//!   night); there, not seeing her, it has lost her ([`News::CarerLost`])
//!   and lives on by its own rules. At its camp by night it does not go
//!   looking.
//!
//! Between two thoughts it watches her ([`glance`]): it thinks when she
//! walks away, stops, comes into or goes out of its sight.

use super::objective::Means;
use super::{Decision, Doing, Mind, News, Turn, Why, sight_at, within};
use crate::content::Content;
use crate::{Body, BodyId, Intention, Pos, World};

/// What a child knows of its carer, by its eyes (O16).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Carer {
    /// Its carer, where and when it last saw her.
    pub(super) seen: Option<(BodyId, Pos, u64)>,
    /// What it watches of her between two thoughts.
    pub(super) watch: Option<(BodyId, Watch)>,
    /// Where it saw her standing at its last thought: no walk of its own
    /// takes it out of its sight of that place.
    pub(super) leash: Option<Pos>,
    /// The watch woke it: it leaves its work to think.
    pub(super) called: bool,
}

/// What an exit of its turn read of its carer by its eyes, and rests on
/// ([`super::rests`]): kept when, read other, its turn would have gone
/// another way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fact {
    /// Whether it sees her ([`sees`]).
    Seen(BodyId),
    /// Whether it sees a grown one besides her standing in its camp
    /// ([`grown_by`]).
    GrownBy(BodyId),
}

/// `fact` as its eyes read it now, between two thoughts.
pub(super) fn reads(
    world: &World,
    rules: &Content,
    ties: &super::pooling::Ties,
    (body, mind): (&Body, &Mind),
    fact: Fact,
) -> bool {
    let here = body.pos();
    match fact {
        Fact::Seen(carer) => world
            .body(carer)
            .is_some_and(|her| sees(world, rules, here, her)),
        Fact::GrownBy(carer) => {
            let in_camp = super::pooling::camp_reach(rules, ties, mind);
            grown_by(world, rules, (body.id(), here, &in_camp, carer))
        }
    }
}

/// What its turn's exit rests on is kept: the facts that, read other,
/// would have sent its turn another way.
fn rest_on(mind: &mut Mind, facts: &[(Fact, bool)]) {
    for &(fact, was) in facts {
        mind.rests.keep(super::rests::Fact::Carer(fact), was);
    }
}

/// What a child watches of its carer between two thoughts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Watch {
    /// Standing in its sight: it thinks when she walks away or goes out
    /// of its sight.
    Near,
    /// Walking behind her: it thinks when she stops or goes out of its
    /// sight.
    Behind,
    /// Looking for her: it thinks when it sees her.
    Looking,
}

/// The carer `body` keeps to: with the dependence count deciding (D69,
/// step 2; the project lead, 3 December 2026, "aucun âge écrit"), its
/// person by the count when what others give it, raised by its alarm (the
/// dark among it), is enough ([`super::keeps_to`]): whoever fed it,
/// mother, grandmother or none. Else its mother alive, else its father,
/// for a child walking on its own feet younger than the content's
/// `decisions.follows_mother_years`; none otherwise.
pub(super) fn carer_of(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    dark: u32,
) -> Option<BodyId> {
    let dep = &rules.needs.dependence;
    if dep.decides() && dep.attachment_permille > 0 {
        return by_attachment(world, rules, (body, mind), dark);
    }
    if dep.decides() {
        return super::keeps_to(world, rules, (body, mind), dark);
    }
    let young = u64::from(rules.needs.decisions.follows_mother_years) * 1000;
    if world.age_milli(body) >= young || world.is_infant(body, rules) {
        return None;
    }
    let alive = |id: Option<BodyId>| {
        id.filter(|&k| {
            world
                .body(k)
                .is_some_and(|b| b.condition().vitality.points() > 0)
        })
    };
    alive(body.mother()).or_else(|| {
        // Else one it knows its parent (the father is a belief, 29
        // December 2026: before, the register's father).
        mind.kin_known(super::circle::Kinship::Parent)
            .find_map(|p| alive(Some(p)))
    })
}

/// The carer by the law of attachment (D69, amended 8 December 2026, the
/// study of the families on the move: the leash was the last place that
/// still read who fed it, so a child of three who gathered for itself
/// was held by nobody all day): its figure, alive, while its attachment
/// ([`super::attachment_force_in`]: the curve at its age, its innate
/// attachment, the alarm its body feels, the dark among it) is at least
/// `dependence.keeps_to_permille` of the full force; never when carried
/// (its carrier holds it). With innate attachment and no alarm, to some
/// nine years; an anxious child longer, a bold one to five; in the dark,
/// longer still.
fn by_attachment(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    dark: u32,
) -> Option<BodyId> {
    let dep = &rules.needs.dependence;
    if body.carried_by().is_some() || dep.keeps_to_permille == 0 {
        return None;
    }
    let figure = super::figure_of(world, mind)?;
    let force = super::attachment_force_in(world, rules, (body, mind), dark);
    let needed = i64::from(dep.attachment_permille) * i64::from(dep.keeps_to_permille) / 1000;
    (force >= needed).then_some(figure)
}

/// Whether a child at `here` with its carer `carer` stays in camp when she
/// goes: at its camp, and, by the law of attachment, grown ones there
/// besides her (the study of the families on the move, 8 December 2026:
/// Hadza and !Kung children under five stay in camp with a grandmother or
/// older ones when their mother goes far; Blurton Jones, Hawkes and
/// O'Connell; Draper 1976); without the law, one its hearth feeds (D58,
/// `fed`).
fn stays_in_camp(
    world: &World,
    rules: &Content,
    (id, here, in_camp, carer): (BodyId, Pos, &dyn Fn(Pos) -> bool, BodyId),
    fed: bool,
) -> bool {
    if !in_camp(here) {
        return false;
    }
    if rules.needs.dependence.attachment_permille == 0 {
        return fed;
    }
    grown_by(world, rules, (id, here, in_camp, carer))
}

/// Whether one at `here` sees a grown one besides `carer` standing in its
/// camp ([`stays_in_camp`]'s reading by sight).
fn grown_by(
    world: &World,
    rules: &Content,
    (id, here, in_camp, carer): (BodyId, Pos, &dyn Fn(Pos) -> bool, BodyId),
) -> bool {
    let grown = u64::from(rules.needs.life.mate_years.0) * 1000;
    // The grown ones it sees there (E4, 12 December 2026: within its
    // sight, never read on everybody).
    let sight = sight_at(world, rules, here);
    world.bodies().iter().any(|b| {
        b.id() != id
            && b.id() != carer
            && b.carried_by().is_none()
            && b.condition().vitality.points() > 0
            && world.age_milli(b) >= grown
            && in_camp(b.pos())
            && within(here, b.pos(), sight)
            && !b.is_walking()
    })
}

/// Whether one standing on `here` sees `carer`: within its sight, on its
/// own feet (not carried).
fn sees(world: &World, rules: &Content, here: Pos, carer: &Body) -> bool {
    carer.carried_by().is_none() && within(carer.pos(), here, sight_at(world, rules, here))
}

/// Whether `carer` is seen from `here` walking away: she walks, and her
/// next step does not bring her nearer.
fn walks_away(carer: &Body, here: Pos) -> bool {
    carer.is_walking()
        && carer
            .route()
            .next()
            .is_none_or(|next| super::far(next.tile(), here) >= super::far(carer.pos(), here))
}

/// The child's turn with its carer, at a thought (O16):
/// [`Turn::Decide`] with what it does when its carer decides it (walk
/// behind her, look for her, lie down by her), [`Turn::Go`] when it lives
/// on by its own rules; then [`leashed`] keeps its walks within its sight
/// of her. `fed`: a child its hearth feeds (D58).
pub(super) fn turn(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    in_camp: &dyn Fn(Pos) -> bool,
    mind: &mut Mind,
    fed: bool,
    news: &mut Vec<News>,
) -> Turn {
    let watch_was = mind.carer.watch.take();
    mind.rests
        .let_go(|f| matches!(f, super::rests::Fact::Carer(_)));
    let called = std::mem::take(&mut mind.carer.called);
    mind.carer.leash = None;
    // Its fear of the falling light, whole in the dark: one reading.
    let dark = world.dark_fear_permille(here, rules);
    let night = dark >= 1000;
    let Some(carer) = carer_of(world, rules, (body, mind), dark) else {
        mind.carer = Carer::default();
        return Turn::Go;
    };
    let Some(her) = world.body(carer) else {
        return Turn::Go;
    };
    let left_in_camp = stays_in_camp(world, rules, (id, here, in_camp, carer), fed);
    // Left in camp by the grown ones it sees there: its staying rests on
    // them, by day whether it sees her or not.
    let by_grown = left_in_camp && rules.needs.dependence.attachment_permille > 0;
    if !sees(world, rules, here, her) {
        let at_camp = in_camp(here);
        let turn = look_for(
            world,
            rules,
            (id, body, here, carer),
            mind,
            (night, at_camp, left_in_camp),
            (watch_was, called, news),
        );
        if matches!(turn, Turn::Go) {
            // It lives on without her: seen again, or the grown ones it
            // stays by gone, its turn would go another way.
            if by_grown {
                rest_on(mind, &[(Fact::GrownBy(carer), true)]);
            }
            if !by_grown || night {
                rest_on(mind, &[(Fact::Seen(carer), false)]);
            }
        }
        return turn;
    }
    mind.carer.seen = Some((carer, her.pos(), world.tick().0));
    if walks_away(her, here) {
        if left_in_camp {
            if rules.needs.dependence.attachment_permille > 0 {
                mind.carer.leash = Some(camp);
                rest_on(mind, &[(Fact::GrownBy(carer), true)]);
            }
            return Turn::Go;
        }
        mind.doing = Doing::Carer(carer);
        mind.carer.watch = Some((carer, Watch::Behind));
        mind.slot.chooses(super::going::Going::Follow);
        return decide(
            mind,
            Intention::Follow {
                body: id,
                leader: carer,
                target: her.pos(),
            },
            Means::BehindCarer,
        );
    }
    // In the dark its attachment wants her, in camp or not (D69, amended
    // 8 December 2026: left in camp is by day).
    let by_attachment = rules.needs.dependence.attachment_permille > 0;
    if night && (!left_in_camp || by_attachment) {
        // In the dark it lies down by her, or walks to her first.
        mind.carer.watch = Some((carer, Watch::Near));
        // By her: next to her, or (D70, her tile and those around taken)
        // on a free tile two from her.
        let by_her = within(her.pos(), here, 1)
            || (rules.needs.place.is_some()
                && within(her.pos(), here, 2)
                && world.lying_on(here, id).is_none());
        if by_her {
            mind.doing = Doing::Nothing;
            if body.condition().asleep {
                return Turn::Decide(None);
            }
            return decide(mind, Intention::Sleep { body: id }, Means::ByCarer);
        }
        mind.doing = Doing::Carer(carer);
        return decide(mind, Intention::move_to(id, her.pos()), Means::ToCarer);
    }
    if mind.doing == Doing::Carer(carer) {
        mind.doing = Doing::Nothing;
    }
    if !left_in_camp {
        mind.carer.leash = Some(her.pos());
        mind.carer.watch = Some((carer, Watch::Near));
    } else if rules.needs.dependence.attachment_permille > 0 {
        // Left in camp, it stays within its sight of the camp.
        mind.carer.leash = Some(camp);
        rest_on(mind, &[(Fact::GrownBy(carer), true)]);
    }
    Turn::Go
}

/// `intention`, decided for its carer, its means said.
fn decide(mind: &mut Mind, intention: Intention, means: Means) -> Turn {
    mind.slot.say(means);
    Turn::Decide(Some(Decision {
        intention,
        why: Why::Carer,
    }))
}

/// Its carer out of its sight (O16): it walks to where it last saw her,
/// if it saw her lately enough (`decisions.carer_look_minutes`, by day
/// and by night), never left in camp nor from its camp by night; there,
/// or stopped short of it, not seeing her, it has lost her.
fn look_for(
    world: &World,
    rules: &Content,
    (id, body, here, carer): (BodyId, &Body, Pos, BodyId),
    mind: &mut Mind,
    (night, at_camp, left_in_camp): (bool, bool, bool),
    (watch_was, called, news): (Option<(BodyId, Watch)>, bool, &mut Vec<News>),
) -> Turn {
    let now = world.tick().0;
    let looking =
        mind.doing == Doing::Carer(carer) && matches!(watch_was, Some((_, Watch::Looking)));
    let mut lost = |mind: &mut Mind| {
        mind.carer.seen = None;
        if matches!(mind.doing, Doing::Carer(_)) {
            mind.doing = Doing::Nothing;
        }
        news.push(News::CarerLost {
            body: id,
            carer,
            at: now,
        });
        Turn::Go
    };
    let Some((_, at, when)) = mind.carer.seen.filter(|s| s.0 == carer) else {
        return Turn::Go;
    };
    let (by_day, by_night) = rules.needs.decisions.carer_look_minutes;
    let minutes = if night { by_night } else { by_day };
    let lately =
        now.saturating_sub(when) <= u64::from(minutes) * world.calendar().ticks_per_day() / 1440;
    if !lately || left_in_camp || (night && at_camp) {
        if matches!(mind.doing, Doing::Carer(_)) {
            mind.doing = Doing::Nothing;
        }
        return Turn::Go;
    }
    if within(at, here, 1) {
        return lost(mind);
    }
    if looking && !body.is_walking() && mind.barred(world, rules, (here, at)) {
        // Its map holds what bars the way to the place: it cannot reach it.
        return lost(mind);
    }
    if looking && body.is_walking() && !called {
        // On its way there: it goes on.
        mind.carer.watch = watch_was;
        return Turn::Decide(None);
    }
    mind.doing = Doing::Carer(carer);
    mind.carer.watch = Some((carer, Watch::Looking));
    decide(mind, Intention::move_to(id, at), Means::LookForCarer)
}

/// `decision`, by the leash of a child that sees its carer standing
/// (O16): a walk of its own whose end lies beyond its sight of her is not
/// taken, nor one whose way, as far as it sees it, takes it where it would
/// not see her ([`keeps_her`], lot 3d), but for thirst; it stays, and
/// thinks again when she walks.
pub(super) fn leashed(
    world: &World,
    rules: &Content,
    (here, mind): (Pos, &mut Mind),
    decision: Option<Decision>,
) -> Option<Decision> {
    let (Some(d), Some(her)) = (decision.as_ref(), mind.carer.leash) else {
        return decision;
    };
    let (Intention::MoveTo { target, .. } | Intention::Follow { target, .. }) = d.intention else {
        return decision;
    };
    if d.why == Why::Thirst || d.why == Why::Carer {
        return decision;
    }
    let sight = sight_at(world, rules, here);
    if within(target, her, sight) && keeps_her(world, rules, (here, sight, her), &d.intention) {
        return decision;
    }
    mind.doing = Doing::Nothing;
    mind.slot.say(Means::ByCarer);
    None
}

/// Whether a walk of its own keeps a child at `here`, seeing `sight`
/// tiles, in its sight of its carer standing at `her`, all along the part
/// of its way it sees (lot 3d of the mental map): the way its legs would
/// take ([`World::way_planned`]: the way it sees round what it sees, or
/// straight on), tile by tile within its sight, each with the sight it
/// will have there ([`sight_at`]: the wood's edge it sees ahead). What it
/// does not see of its way, it cannot weigh. A walk behind someone is
/// weighed by its end alone.
fn keeps_her(
    world: &World,
    rules: &Content,
    (here, sight, her): (Pos, i32, Pos),
    intention: &Intention,
) -> bool {
    let Intention::MoveTo { body, target, .. } = *intention else {
        return true;
    };
    let mut from = here;
    for point in world.way_planned(body, target, rules) {
        let (dx, dy) = (i64::from(point.x - from.x), i64::from(point.y - from.y));
        let steps = dx.abs().max(dy.abs());
        for k in 1..=steps {
            let at = |d: i64, o: i32| {
                o + i32::try_from((2 * d * k + steps).div_euclid(2 * steps)).unwrap_or(0)
            };
            let p = Pos::new(at(dx, from.x), at(dy, from.y));
            if !within(p, here, sight) {
                // Beyond its sight: the rest of its way it does not see.
                return true;
            }
            if !within(her, p, sight_at(world, rules, p)) {
                return false;
            }
        }
        from = point;
    }
    true
}

/// What a child watches of its carer, between two thoughts (O16): its
/// last sight of her kept while it sees her, and a thought when what it
/// waits for comes.
pub(super) fn glance(world: &World, rules: &Content, body: &Body, mind: &mut Mind) {
    let Some((carer, watch)) = mind.carer.watch else {
        return;
    };
    let here = body.pos();
    let her = world
        .body(carer)
        .filter(|b| b.condition().vitality.points() > 0);
    let seen = her.filter(|b| sees(world, rules, here, b));
    if let Some(b) = seen {
        mind.carer.seen = Some((carer, b.pos(), world.tick().0));
    }
    let wake = match (watch, seen) {
        (_, None) => watch != Watch::Looking || her.is_none(),
        (Watch::Near, Some(b)) => walks_away(b, here),
        (Watch::Behind, Some(b)) => !b.is_walking(),
        (Watch::Looking, Some(_)) => true,
    };
    if wake {
        mind.carer.watch = None;
        mind.carer.called = true;
        // She sets off in its sight: walking behind her again is the
        // following it chose, no new thought (the light brain, lot 3,
        // [`behind_again`]); seeing it cannot, it thinks.
        if watch == Watch::Near && seen.is_some_and(|b| walks_away(b, here)) && !mind.due {
            mind.going = Some(super::going::Going::Follow);
            mind.go_on = Some(super::Wake::Glance);
        } else {
            mind.wake(super::Wake::Glance);
        }
    }
}

/// Its carer, seen, sets off again (the light brain, lot 3): it walks
/// behind her as its thought chose before, with no new thought. Not when
/// its carer is another now, out of its sight, not walking away, or when,
/// fed by its hearth at its camp, it is left in camp: then it thinks.
pub(super) fn behind_again(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    in_camp: &dyn Fn(Pos) -> bool,
    mind: &mut Mind,
    fed: bool,
) -> Option<Decision> {
    let carer = carer_of(world, rules, (body, mind), 0)?;
    let her = world
        .body(carer)
        .filter(|b| b.condition().vitality.points() > 0)?;
    if !sees(world, rules, here, her)
        || !walks_away(her, here)
        || stays_in_camp(world, rules, (id, here, in_camp, carer), fed)
    {
        return None;
    }
    mind.carer.called = false;
    mind.carer.leash = None;
    mind.carer.seen = Some((carer, her.pos(), world.tick().0));
    mind.carer.watch = Some((carer, Watch::Behind));
    mind.doing = Doing::Carer(carer);
    Some(Decision {
        intention: Intention::Follow {
            body: id,
            leader: carer,
            target: her.pos(),
        },
        why: Why::Carer,
    })
}
