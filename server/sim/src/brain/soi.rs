//! Knowing oneself (lot 2 of the brain's rebuild, 22 December 2026; the
//! plan `synthese-meilleur-systeme.md` § 2, piece 3).
//!
//! The head knows its body only by what it believes of it. Every forecast
//! its weighing makes of its body (how fast its thirst, hunger and sleep
//! rise, what its fat holds, what its stomach takes, how cold a night is,
//! how dark frightens) is read here, in one place.
//!
//! Step 1 (the switch): every reading goes through [`Soi`], which still
//! gives the law, so the runs stay the same to the bit.

use crate::content::Content;
use crate::time::Season;
use crate::{Body, Condition, Pos, World};

/// What a body believes of its own body (lot 2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Soi;

impl Soi {
    /// Its thirst's rise a journée now, in thousandths of a point.
    pub(super) fn thirst_day(&self, world: &World, rules: &Content) -> i64 {
        let n = &rules.needs;
        i64::from(n.thirst_per_day) * i64::from(n.thirst_heat_percent.get(world.time().season)) * 10
    }

    /// Its hunger gauge's rise a journée, in thousandths of a point.
    pub(super) fn hunger_day(&self, rules: &Content, _body: &Body) -> i64 {
        i64::from(rules.needs.hunger_per_day) * 1000
    }

    /// What its fever burns more a journée while it shows, in per mille of
    /// a day of its need.
    pub(super) fn fever(&self, rules: &Content, body: &Body) -> i64 {
        super::fever_of(rules, body)
    }

    /// Its whole fat reserve, in per mille of journées of its need.
    pub(super) fn reserve(&self, rules: &Content, body: &Body) -> i64 {
        let need = super::need_kj_per_day(rules, body).max(1);
        i64::try_from(body.condition().reserve_j(&rules.needs) / need).unwrap_or(i64::MAX)
    }

    /// The journées from its fat spent to its death, in thousandths of a
    /// per mille of a journée of need.
    pub(super) fn starve(&self, rules: &Content) -> i64 {
        100 * 1_000_000 / i64::from(rules.needs.starving_per_day.max(1))
    }

    /// The fat its body lacks, in per mille of journées of its need.
    pub(super) fn lean(&self, rules: &Content, body: &Body) -> i64 {
        super::lean_of(rules, body)
    }

    /// The share of its fat it has left, in per cent.
    pub(super) fn fat_left_percent(&self, rules: &Content, body: &Body) -> u64 {
        super::pooling::fat_left_percent(rules, body)
    }

    /// What its stomach will take of a meal `minutes` ahead, having eaten
    /// `eaten_kj` before it, in kilojoules.
    pub(super) fn stomach_room_kj(
        &self,
        rules: &Content,
        c: &Condition,
        minutes: u64,
        eaten_kj: u64,
    ) -> u64 {
        super::shadow::provisional_stomach_room_kj(&rules.needs, c, minutes, eaten_kj)
    }

    /// The cold a night out of every warmth raises in `season`, points a
    /// day of night.
    pub(super) fn night_cold(&self, rules: &Content, season: Season) -> u32 {
        crate::night_cold(&rules.needs, season)
    }

    /// The cold a journée's warmth relieves, points a day.
    pub(super) fn cold_relief(&self, rules: &Content) -> u32 {
        rules.needs.cold_relief_per_day
    }

    /// The fear of the dark it expects standing at `pos` over the ticks
    /// `from..to` from now, by a fire or not, in per mille minutes.
    pub(super) fn dark_ahead(
        &self,
        world: &World,
        rules: &Content,
        pos: Pos,
        span: (u64, u64),
        fire: bool,
    ) -> u64 {
        world.dark_fear_ahead(pos, rules, span, fire)
    }

    /// Its sleep need's rise awake and fall asleep, points a day.
    pub(super) fn sleep_rates(&self, rules: &Content) -> (u64, u64) {
        (
            u64::from(rules.needs.fatigue_per_day_awake),
            u64::from(rules.needs.rest_per_day_asleep),
        )
    }

    /// Whether its sleep need rises by the law's pressure (the content's
    /// `sleep`) in its reckoning.
    pub(super) fn sleep_law<'a>(&self, rules: &'a Content) -> Option<&'a crate::content::Sleep> {
        rules.needs.sleep.as_ref()
    }

    /// How fast effort tires it and rest restores it, per mille of the
    /// species' form.
    pub(super) fn tires_restores(&self) -> (u64, u64) {
        (1000, 1000)
    }
}
