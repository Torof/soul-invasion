//! Seeing is learning (lot 3a of « apprendre », 17 December 2026; the
//! project lead, 9 December 2026: « copier demande de voir »; 15 December
//! 2026: « il faut que la découverte soit gardée, comprise et transmise »).
//!
//! A deed of the hands done by another within sight, with what came of it
//! shown to the eye, is an occasion of the count the onlooker holds of it,
//! first-hand, read as a lived one on its seen side (Bandura 1977: one
//! learns from what an act brings another, without paying it oneself;
//! Hewlett et al. 2011, Lew-Levy et al. 2017: hunter-gatherer children
//! learn mostly by watching and doing beside). One law for every deed and
//! both signs:
//!
//! - **Seen**: the doer within the onlooker's sight of small things, the
//!   sight that tells a fruit among leaves (D53, `plant_sight_at`: shorter
//!   by night), the onlooker awake. Each gesture seen is remembered with
//!   its things for the longest window a problem reads.
//! - **What came of it**: what the eye shows, never what is in the doer's
//!   head. Food carried in a thing beyond the arms (the full arms eased),
//!   water drunk from a hollow away from any drinking place (the thirst
//!   eased): walked back through the gestures seen, from the thing that
//!   served, by the trial's own law ([`handwork::back_from`]). A burn: the
//!   cry, the thing let go: the gesture it came of, gone badly at the pain
//!   shown. The cold eased shows nothing to the eye: it teaches nothing
//!   by sight.
//! - **A look** by another (`Act::Look`) is no deed: what it found is in
//!   its head. It is never learnt by seeing it.
//!
//! What the onlooker does with what it holds then is its weighing's, as
//! for any way it keeps; a link of the chain done out of its sight is left
//! to its own trial.

use super::handwork::{self, Deed, Made};
use super::{Brains, News, causes};
use crate::content::Content;
use crate::{BodyId, Event, ItemId, Pos, World};

/// What one saw come of a doer's gestures.
#[derive(Debug, Clone, Copy)]
enum Shown {
    /// A problem `kind` eased through things its gestures made or filled.
    Eased(u8),
    /// The gesture `deed` hurt it, its pain `pain` shown.
    Hurt(Deed, u8),
}

impl Brains {
    /// The walks each awake body sees others walk this turn (lot C of the
    /// brain rebuild, 21 December 2026): a body stepping onto a tile within
    /// its sight ([`super::sight_at`], the dark shortening it) is watched
    /// by its map ([`super::carte::Carte::watch`]); one gone out of its
    /// sight is let go, and so are all for one lying down. A carried body
    /// does not walk.
    pub(super) fn see_walks(&mut self, world: &World, rules: &Content, events: &[Event]) {
        let (now, day) = (world.tick().0, super::today_u32(world));
        let map = world.map();
        let tps = u64::from(world.calendar().ticks_per_second()).max(1);
        let per_tick = u64::from(rules.movement.walk_speed_cm_per_s) * 10 / tps;
        let by_day = |p: Pos| super::day_sight_at(map, rules, p);
        let pos = |id: BodyId| world.body(id).map(crate::Body::pos);
        let mut eyes: Vec<(BodyId, Pos, i32)> = Vec::new();
        for (&id, mind) in &mut self.minds {
            match world.body(id).filter(|b| !b.is_lying()) {
                Some(body) => {
                    let here = body.pos();
                    let sight = super::sight_at(world, rules, here);
                    mind.carte.watching(|who| {
                        pos(BodyId(who)).is_some_and(|p| super::within(here, p, sight))
                    });
                    eyes.push((id, here, sight));
                }
                None => mind.carte.watching(|_| false),
            }
        }
        let mut watched = false;
        for event in events {
            match event {
                Event::BodyMoved { body, to, .. } => {
                    if world.body(*body).is_none_or(|b| b.carried_by().is_some()) {
                        continue;
                    }
                    for &(id, here, sight) in &eyes {
                        if id == *body || !super::within(here, *to, sight) {
                            continue;
                        }
                        let Some(mind) = self.minds.get_mut(&id) else {
                            continue;
                        };
                        let keep = mind.keep(rules);
                        mind.carte.watch(
                            map,
                            &by_day,
                            (body.0, *to, now, per_tick),
                            (here, sight, day, super::ELBOW_TILES),
                            keep,
                        );
                        watched = true;
                    }
                }
                Event::BodyStopped { body, .. } => {
                    for &(id, _, _) in &eyes {
                        if let Some(mind) = self.minds.get_mut(&id) {
                            mind.carte.watch_stopped(body.0);
                        }
                    }
                }
                _ => {}
            }
        }
        if watched {
            for &(id, _, _) in &eyes {
                if let Some(mind) = self.minds.get_mut(&id) {
                    self.news.extend(super::map_news(id, &mut mind.carte, now));
                }
            }
        }
    }

    /// The gestures each body did since the last turn, remembered by every
    /// other awake body that has it within its sight of small things (lot
    /// 3a of « apprendre »).
    pub(super) fn see_done(&mut self, world: &World, rules: &Content) {
        let shown: Vec<(BodyId, Pos, Vec<Made>)> = self
            .minds
            .iter_mut()
            .filter(|(_, m)| !m.handwork.shown.is_empty())
            .filter_map(|(&id, m)| {
                let made = std::mem::take(&mut m.handwork.shown);
                Some((id, world.body(id)?.pos(), made))
            })
            .collect();
        if shown.is_empty() || rules.needs.causes.is_none() {
            return;
        }
        let now = world.tick().0;
        let span = longest_window(world, rules);
        for (&id, mind) in &mut self.minds {
            let Some(body) = world.body(id).filter(|b| !b.is_lying()) else {
                continue;
            };
            let here = body.pos();
            let sight = super::plant_sight_at(world, rules, here);
            let mut saw = false;
            for (doer, at, made) in &shown {
                if *doer == id || !within(here, *at, sight) {
                    continue;
                }
                saw = true;
                for m in made {
                    mind.handwork.watched.push((*doer, *m, now));
                }
            }
            if saw {
                let watched = &mut mind.handwork.watched;
                watched.retain(|(_, _, t)| now.saturating_sub(*t) <= span);
                if watched.len() > handwork::THREAD {
                    let over = watched.len() - handwork::THREAD;
                    watched.drain(..over);
                }
            }
        }
    }

    /// `doer`'s problem `kind` eased in sight through `things` (lot 3a of
    /// « apprendre »): every awake body that sees it counts the gestures
    /// it saw make or fill them within the problem's window, as gone well.
    pub(super) fn see_eased(
        &mut self,
        world: &World,
        rules: &Content,
        (doer, kind): (BodyId, u8),
        things: &[ItemId],
    ) {
        if things.is_empty() {
            return;
        }
        self.see_shown(world, rules, doer, (Shown::Eased(kind), things));
    }

    /// `doer` burnt by `deed`, its pain `pain` shown (lot 3a of
    /// « apprendre »): every awake body that sees it counts that gesture
    /// as gone badly.
    pub(super) fn see_hurt(
        &mut self,
        world: &World,
        rules: &Content,
        (doer, deed): (BodyId, Deed),
        pain: u8,
    ) {
        self.see_shown(world, rules, doer, (Shown::Hurt(deed, pain), &[]));
    }

    fn see_shown(
        &mut self,
        world: &World,
        rules: &Content,
        doer: BodyId,
        (shown, things): (Shown, &[ItemId]),
    ) {
        if rules.needs.causes.is_none() {
            return;
        }
        let Some(at) = world.body(doer).map(crate::Body::pos) else {
            return;
        };
        let now = world.tick().0;
        let window = match shown {
            Shown::Eased(kind) => problem_window(world, rules, kind),
            Shown::Hurt(..) => 0,
        };
        let mut news = Vec::new();
        for (&id, mind) in &mut self.minds {
            if id == doer {
                continue;
            }
            let Some(body) = world.body(id).filter(|b| !b.is_lying()) else {
                continue;
            };
            let here = body.pos();
            if !within(here, at, super::plant_sight_at(world, rules, here)) {
                continue;
            }
            let (deeds, kind, good, price) = match shown {
                Shown::Eased(kind) => {
                    let thread: Vec<Made> = mind
                        .handwork
                        .watched
                        .iter()
                        .filter(|(who, _, t)| *who == doer && now.saturating_sub(*t) <= window)
                        .map(|(_, m, _)| *m)
                        .collect();
                    let mut deeds = Vec::new();
                    handwork::back_from(&thread, things, |_| true, &mut deeds);
                    (deeds, Some(kind), true, 0)
                }
                // Priced as the seer prices its own pain (decision lot 2:
                // its death by its own fear of losing).
                Shown::Hurt(deed, pain) => {
                    let price =
                        super::fears::pain_price(world, rules, pain, mind.loss_percent(rules));
                    (
                        vec![deed],
                        None,
                        false,
                        u32::try_from(price.max(0)).unwrap_or(u32::MAX),
                    )
                }
            };
            for deed in deeds {
                let Some((new, fell)) =
                    causes::seen(world, rules, (id, mind), (doer, deed, kind), (good, price))
                else {
                    continue;
                };
                news.push(News::SeenDone {
                    body: id,
                    from: doer,
                    deed,
                    good,
                    new,
                    at: now,
                });
                news.extend(fell);
            }
        }
        self.news.extend(news);
    }
}

/// Whether `there` lies within `sight` tiles of `here` on each axis.
fn within(here: Pos, there: Pos, sight: i32) -> bool {
    (here.x - there.x).abs() <= sight && (here.y - there.y).abs() <= sight
}

/// The ticks of the problem `kind`'s window: what an occasion of it walks
/// back.
fn problem_window(world: &World, rules: &Content, kind: u8) -> u64 {
    let Some(causes) = &rules.needs.causes else {
        return 0;
    };
    let cycle = world.calendar().days_per_cycle();
    rules
        .needs
        .problems
        .kinds
        .get(usize::from(kind))
        .and_then(|k| causes.window_days(&k.refusal, cycle))
        .map_or(0, |days| u64::from(days) * world.calendar().ticks_per_day())
}

/// The longest window a problem reads, in ticks: how long a gesture seen
/// is remembered.
fn longest_window(world: &World, rules: &Content) -> u64 {
    (0..rules.needs.problems.kinds.len())
        .filter_map(|k| u8::try_from(k).ok())
        .map(|k| problem_window(world, rules, k))
        .max()
        .unwrap_or(0)
}
