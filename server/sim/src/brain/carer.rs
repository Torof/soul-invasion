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
//!   else its father, under `decisions.follows_mother_years`.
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
//!   thirst. In the dark, near her, it lies down by her.
//! - **Out of its sight**: it walks to where it last saw her, if it saw
//!   her lately enough (`decisions.carer_look_minutes`, by day and by
//!   night); there, not seeing her, it has lost her ([`News::CarerLost`])
//!   and lives on by its own rules. At its camp by night it does not go
//!   looking.
//!
//! Between two thoughts it watches her ([`glance`]): it thinks when she
//! walks away, stops, comes into or goes out of its sight.

use super::objective::Means;
use super::{Decision, Doing, HOME_TILES, Mind, News, Turn, Why, sight_at, too_dark, within};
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
fn carer_of(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    night: bool,
) -> Option<BodyId> {
    if rules.needs.dependence.decides() {
        return super::keeps_to(world, rules, (body, mind), night);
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
    alive(body.mother()).or_else(|| alive(body.father()))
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
    mind: &mut Mind,
    fed: bool,
    news: &mut Vec<News>,
) -> Turn {
    let watch_was = mind.carer.watch.take();
    let called = std::mem::take(&mut mind.carer.called);
    mind.carer.leash = None;
    let night = too_dark(world, rules, here);
    let Some(carer) = carer_of(world, rules, (body, mind), night) else {
        mind.carer = Carer::default();
        return Turn::Go;
    };
    let Some(her) = world.body(carer) else {
        return Turn::Go;
    };
    let left_in_camp = fed && within(camp, here, HOME_TILES);
    if !sees(world, rules, here, her) {
        let at_camp = within(camp, here, HOME_TILES);
        return look_for(
            world,
            rules,
            (id, body, here, carer),
            mind,
            (night, at_camp, left_in_camp),
            (watch_was, called, news),
        );
    }
    mind.carer.seen = Some((carer, her.pos(), world.tick().0));
    if walks_away(her, here) {
        if left_in_camp {
            return Turn::Go;
        }
        mind.doing = Doing::Carer(carer);
        mind.carer.watch = Some((carer, Watch::Behind));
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
    if night && !left_in_camp {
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
        return decide(
            mind,
            Intention::MoveTo {
                body: id,
                target: her.pos(),
            },
            Means::ToCarer,
        );
    }
    if mind.doing == Doing::Carer(carer) {
        mind.doing = Doing::Nothing;
    }
    if !left_in_camp {
        mind.carer.leash = Some(her.pos());
        mind.carer.watch = Some((carer, Watch::Near));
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
    decide(
        mind,
        Intention::MoveTo {
            body: id,
            target: at,
        },
        Means::LookForCarer,
    )
}

/// `decision`, by the leash of a child that sees its carer standing
/// (O16): a walk of its own whose end lies beyond its sight of her is not
/// taken, but for thirst; it stays, and thinks again when she walks.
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
    if within(target, her, sight) {
        return decision;
    }
    mind.doing = Doing::Nothing;
    mind.slot.say(Means::ByCarer);
    None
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
        mind.due = true;
    }
}
