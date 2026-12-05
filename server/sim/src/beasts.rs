//! Deaths by beasts (5 December 2026; the project lead: « les animaux
//! peuvent tuer : dehors la nuit, seul, loin du camp, c'est dangereux »):
//! a law of the world, never a behaviour, and the placeholder of the real
//! animals: when they come, they replace this law, and the belief the
//! people hold of it stays.
//!
//! Each hour of the night, a body asleep out of every camp (beyond
//! `camp_tiles` of the fire of every campement of living people, D64's,
//! [`World::nearest_fire`]) may be killed: `ppm_per_hour` alone and far
//! from every camp, `near_permille` of it within `far_minutes` of one,
//! `company_permille` of it with another body not an infant within
//! `company_tiles`. The danger is sleeping out of a camp, not having a
//! home (amended the same day): a body with no home, or in a world with no
//! campement, sleeping away from every camp is the most exposed. The
//! outcome is death: the world holds no injury yet (named).
//! The body lies where it died, and the death's cause, [`Death::Beast`],
//! is the marks a beast leaves on it: whoever sees it lives the episode.
//!
//! Lightness: a draw an hour of the night for each body asleep out of its
//! camp, a look at the bodies around it only for those.

use crate::content::{Beasts, Content};
use crate::r#gen::scatter::{self, purpose};
use crate::{BodyId, Death, Event, Pos, World};

/// Whether `a` and `b` stand within `tiles` of each other on each axis.
fn within(a: Pos, b: Pos, tiles: i32) -> bool {
    (a.x - b.x).abs() <= tiles && (a.y - b.y).abs() <= tiles
}

impl World {
    /// The beasts' hour (5 December 2026): at night, each body asleep out
    /// of its camp is killed at the chance its circumstances give
    /// ([`World::beast_ppm`]). Nothing without the content's `beasts`, or
    /// by day.
    pub(crate) fn beasts_hour(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let Some(beasts) = &rules.needs.beasts else {
            return;
        };
        if beasts.ppm_per_hour == 0 || !self.is_night(rules) {
            return;
        }
        let seed = self.life_dice();
        let tick = self.tick().0;
        let killed: Vec<BodyId> = self
            .bodies
            .iter()
            .filter(|b| b.condition.asleep && b.condition.vitality.points() > 0)
            .map(crate::Body::id)
            .filter(|&id| {
                let ppm = self.beast_ppm(rules, beasts, id);
                ppm > 0
                    && scatter::roll(seed, purpose::BEAST_NIGHT, &[u64::from(id.0), tick])
                        % 1_000_000
                        < ppm
            })
            .collect();
        for id in killed {
            self.die(id, Death::Beast, rules, events);
        }
    }

    /// The chance, in millionths, that a beast kills `id` this hour, asleep
    /// where it lies: none in a camp; else the content's, lessened near a
    /// camp and in company.
    #[must_use]
    pub fn beast_ppm(&self, rules: &Content, beasts: &Beasts, id: BodyId) -> u64 {
        let Some(body) = self.body(id) else {
            return 0;
        };
        let here = body.pos();
        let fire = self.nearest_fire(here);
        let camp = i32::try_from(beasts.camp_tiles).unwrap_or(i32::MAX);
        if fire.is_some_and(|f| within(here, f, camp)) {
            return 0;
        }
        let mut ppm = u64::from(beasts.ppm_per_hour);
        if fire.is_some_and(|f| !self.beast_far(rules, beasts, (here, f))) {
            ppm = ppm * u64::from(beasts.near_permille) / 1000;
        }
        let reach = i32::try_from(beasts.company_tiles).unwrap_or(i32::MAX);
        let company = self.bodies.iter().any(|b| {
            b.id() != id
                && b.condition.vitality.points() > 0
                && within(b.pos(), here, reach)
                && !self.is_infant(b, rules)
        });
        if company {
            ppm = ppm * u64::from(beasts.company_permille) / 1000;
        }
        ppm
    }

    /// The fire of the campement of living people nearest `at` (D64, as the
    /// brains last told, [`World::set_camps`]), if any.
    #[must_use]
    pub fn nearest_fire(&self, at: Pos) -> Option<Pos> {
        self.camps
            .iter()
            .filter(|(b, _)| self.body(**b).is_some())
            .map(|(_, &(_, fire))| fire)
            .min_by_key(|f| {
                let (dx, dy) = (i64::from(f.x - at.x), i64::from(f.y - at.y));
                (dx * dx + dy * dy, f.x, f.y)
            })
    }

    /// Whether `here` lies far from `home`: `far_minutes` or more of
    /// walking straight at the reference pace (`movement.walk_speed_cm_per_s`)
    /// on this world's clock.
    fn beast_far(&self, rules: &Content, beasts: &Beasts, (here, home): (Pos, Pos)) -> bool {
        let (dx, dy) = (i64::from(here.x - home.x), i64::from(here.y - home.y));
        let tiles = u64::try_from(dx * dx + dy * dy).unwrap_or(u64::MAX).isqrt();
        // A tile at the reference pace, in millionths of a game minute
        // (1,440 game minutes a day, a tile a metre).
        let speed_cm = u64::from(rules.movement.walk_speed_cm_per_s).max(1);
        let per_day = u64::from(self.calendar.seconds_per_day()).max(1);
        let tile_umin = 144_000_000_000 / speed_cm.saturating_mul(per_day);
        tiles.saturating_mul(tile_umin) / 1_000_000 >= u64::from(beasts.far_minutes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;

    /// A grass field at midnight with the beasts of the content, `id`
    /// asleep at `at`, a campement's fire at (500, 500), its own.
    fn night(at: Pos) -> (Content, World, BodyId) {
        let mut rules = Content::sample();
        rules.needs.beasts = Some(Beasts::placeholders());
        let mut world = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(1300, 1000, Terrain::Grass),
        );
        let id = world.spawn_body(at);
        world.set_camps([(id, 0, Pos::new(500, 500))]);
        let midnight = 24 * u64::from(rules.needs.night_from_percent.get(world.time().season));
        world.advance(midnight + (2400 - midnight) / 2, &rules, &mut Vec::new());
        assert!(world.is_night(&rules));
        world.bodies[0].condition.asleep = true;
        (rules, world, id)
    }

    #[test]
    fn a_beast_kills_more_alone_and_far_from_the_camp_and_never_in_it() {
        let beasts = Beasts::placeholders();
        let far = Pos::new(1200, 500);
        let (rules, world, id) = night(far);
        assert_eq!(world.beast_ppm(&rules, &beasts, id), 480);
        // Near its camp, out of it: 300 per mille of it.
        let (rules, world, id) = night(Pos::new(530, 500));
        assert_eq!(world.beast_ppm(&rules, &beasts, id), 144);
        // In its camp: none.
        let (rules, world, id) = night(Pos::new(510, 500));
        assert_eq!(world.beast_ppm(&rules, &beasts, id), 0);
        // In company, far: a tenth.
        let (rules, mut world, id) = night(far);
        world.spawn_body(Pos::new(far.x + 3, far.y));
        assert_eq!(world.beast_ppm(&rules, &beasts, id), 48);
        // The danger is sleeping out of a camp, not having one: of no
        // campement, near another's fire, as near; in a world with no
        // campement at all, the most exposed.
        let (rules, mut world, id) = night(Pos::new(530, 500));
        let other = world.spawn_body(Pos::new(500, 500));
        world.set_camps([(other, 3, Pos::new(500, 500))]);
        assert_eq!(world.beast_ppm(&rules, &beasts, id), 144);
        let (rules, mut world, id) = night(Pos::new(530, 500));
        world.set_camps(std::iter::empty());
        assert_eq!(world.beast_ppm(&rules, &beasts, id), 480);
    }

    #[test]
    fn a_body_killed_by_a_beast_lies_where_it_died_of_that_cause() {
        // Every hour sure, to see the law's outcome.
        let far = Pos::new(1200, 500);
        let (mut rules, mut world, id) = night(far);
        rules.needs.beasts.as_mut().unwrap().ppm_per_hour = 1_000_000;
        let mut events = Vec::new();
        world.beasts_hour(&rules, &mut events);
        assert!(world.body(id).is_none());
        assert!(events.iter().any(|e| matches!(e,
            Event::BodyDied { body, cause: Death::Beast, at, .. } if *body == id && *at == far)));
        // Awake, or by day, no beast comes.
        let (mut rules, mut world, id) = night(far);
        rules.needs.beasts.as_mut().unwrap().ppm_per_hour = 1_000_000;
        world.bodies[0].condition.asleep = false;
        world.beasts_hour(&rules, &mut Vec::new());
        assert!(world.body(id).is_some());
    }
}
