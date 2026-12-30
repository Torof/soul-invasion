//! The nights, counted (15 December 2026, the project lead's seven
//! classes, beside the older `nights_out`). The JSON's `night_classes`
//! block:
//! each grown body (sixteen and more), each night from the end of the
//! light (`night_from_percent` of the season) to the dawn, in exactly one
//! class, by where it fell asleep in that window (asleep already when the
//! light ended counts as lain there then):
//!
//! 1. all night at camp: lain once at camp, asleep still at dawn;
//! 2. at camp, risen before dawn: lain once at camp, awake at dawn;
//! 3. at camp, up in the night and lain again at camp;
//! 4. several places: lain in more than one place;
//! 5. at another campement's hearths (one place);
//! 6. out all night (one place, beyond every campement);
//! 7. never lain down.
//!
//! "At camp" is lain within its own campement as the code knows it: the
//! spot whose campement by the chain ([`sim::campement::Campements::fire_by_chain`],
//! D64: the nearest home within `camps.chain_tiles` of it) is the one of
//! its own home at the end of the light. Two lays out are one place when
//! within `camps.chain_tiles` of each other, the same scale. Each class
//! is split by sex and age band (16–49, 50 and more); 4, 6 and 7 by
//! caught by the night or chosen while there was light (its mind on a
//! trip it chose, [`sim::brain::Mind::on_trip`], when the light ended);
//! 6 by alone or in company (another body lain within `camps.chain_tiles`)
//! and with a fire or without (a fire's warmth felt when it lay down);
//! 5 by whose campement it is (its partner's, a parent's, another's).
//! Separately, each couple's night (a body and its partner, the other of
//! its latest observed pair at the dawns before,
//! [`crate::observed::Observed::partner`]; lot 9, step 2): side by side (its last lays within
//! `place.bond_felt_tiles`), or apart, and then which one left its own
//! campement. A measure: no rule reads it.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::brain::Brains;
use sim::content::{Content, Sex};
use sim::map::Pos;
use sim::{Body, BodyId, Event, World};

/// The classes, in the lead's order.
const CLASSES: [&str; 7] = [
    "at_camp_all_night",
    "at_camp_risen_before_dawn",
    "at_camp_up_and_lain_again",
    "several_places",
    "at_another_campement",
    "out_all_night",
    "never_lain",
];

/// Where a lay was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// Its own campement.
    Camp,
    /// Another campement, by its fire.
    Other(Pos),
    /// Beyond every campement.
    Out,
}

/// A lay: its tile, where it was, and whether a fire warmed it then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Lay {
    at: Pos,
    spot: Spot,
    warm: bool,
}

/// One grown body's night, from the end of the light.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "a night's facts, each yes or no"
)]
struct Night {
    /// Its campement's fire when the light ended.
    fire: Option<Pos>,
    female: bool,
    old: bool,
    /// On a trip it chose when the light ended.
    chosen: bool,
    asleep: bool,
    lays: Vec<Lay>,
    /// Its ticks since the light ended.
    ticks: u32,
    /// Of them, within its campement's reach, asleep or awake.
    camp_ticks: u32,
    /// Where it stood last tick, and whether that is in its campement.
    stood: Option<(Pos, bool)>,
    /// Of its ticks since the light ended, those it walked.
    walked: u32,
}

/// One class's count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Tally {
    /// By sex (women, men) and age band (16–49, 50 and more).
    by: [[u64; 2]; 2],
    /// Caught by the night, chosen while there was light (4, 6, 7).
    caught: u64,
    chosen: u64,
    /// Alone or in company, without or with a fire (6).
    company: [[u64; 2]; 2],
    /// Whose campement (5): its partner's
    /// ([`crate::observed::Observed::partner`]), a parent's, another's.
    whose: [u64; 3],
}

/// The couples' nights.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Couples {
    nights: u64,
    side_by_side: u64,
    apart_at_camp: u64,
    apart_at_camp_two_homes: u64,
    she_left: u64,
    he_left: u64,
    both_away: u64,
}

/// The nights probe ([`crate::Report::night_classes`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NightsProbe {
    /// The light has ended and no dawn came since.
    dark: bool,
    open: BTreeMap<BodyId, Night>,
    /// Each grown body's home when the light ended.
    homes: BTreeMap<BodyId, Pos>,
    nights: u64,
    classes: [Tally; 7],
    couples: Couples,
    /// The couples as they live ([`crate::couples`], 24 December 2026).
    pub lived: crate::couples::Lived,
    /// The couples as we observe them ([`crate::observed`], 30 December
    /// 2026).
    pub observed: crate::observed::Observed,
}

/// The straight distance's square between two tiles.
fn dist2(a: Pos, b: Pos) -> i64 {
    let (dx, dy) = (i64::from(a.x - b.x), i64::from(a.y - b.y));
    dx * dx + dy * dy
}

fn within(a: Pos, b: Pos, tiles: u32) -> bool {
    dist2(a, b) <= i64::from(tiles) * i64::from(tiles)
}

impl NightsProbe {
    /// A tick: the light's end opens the nights, each falling asleep is a
    /// lay, the dawn closes and counts them.
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
    ) {
        // The dawn counts the night as it stood before it: the dawn's own
        // tick may wake the sleepers.
        if events.iter().any(|e| matches!(e, Event::DayStarted { .. })) {
            self.dawn((world, brains, content));
            self.dark = false;
            return;
        }
        let dark = world.is_night(content);
        let chain = content.needs.camps.chain_tiles;
        if dark && !self.dark {
            self.open_nights(world, brains, chain);
        }
        self.dark = dark || self.dark;
        if self.dark {
            for b in world.bodies() {
                let Some(n) = self.open.get_mut(&b.id()) else {
                    continue;
                };
                let asleep = b.condition().asleep;
                if asleep && !n.asleep {
                    n.lays.push(lay_of(world, brains, (b, n.fire), chain));
                }
                n.asleep = asleep;
                n.ticks += 1;
                n.walked += u32::from(b.is_walking());
                n.camp_ticks +=
                    u32::from(asleep && n.lays.last().is_some_and(|l| l.spot == Spot::Camp));
            }
        }
    }

    /// Whether `id`'s night, to the dawn now, was a night out (16
    /// December 2026, the project lead: « si je dors à côté, à 50 mètres,
    /// je suis quand même chez moi… un périmètre autour du camp… si la
    /// personne est réveillée avant l'aube, c'est ok »): at camp when it
    /// lay down to sleep within its campement (the chain's reach,
    /// `camps.chain_tiles`, D64) and stood within it for more than half
    /// the night's ticks since the light ended, asleep or up; else out.
    /// `None`: no night of it open (not grown when the light ended, or no
    /// tick of night yet). Read at the dawn's tick before
    /// [`NightsProbe::tick`] closes the nights.
    #[must_use]
    pub fn out(&self, id: BodyId) -> Option<bool> {
        let n = self.open.get(&id).filter(|n| n.ticks > 0)?;
        let lain = n.lays.iter().any(|l| l.spot == Spot::Camp);
        Some(!lain || 2 * n.camp_ticks <= n.ticks)
    }

    /// The minutes `id` walked in its night since the light ended (17
    /// December 2026, the evening one weighing: read beside
    /// [`NightsProbe::out`], whose half-night line a late return crosses
    /// by a few minutes; the minutes walked move by as much). `None` as
    /// [`NightsProbe::out`]. Read at the dawn's tick before
    /// [`NightsProbe::tick`] closes the nights.
    #[must_use]
    pub fn walked_minutes(&self, id: BodyId, ticks_per_day: u64) -> Option<u32> {
        let n = self.open.get(&id).filter(|n| n.ticks > 0)?;
        let per_minute = (ticks_per_day / 1440).max(1);
        Some(u32::try_from(u64::from(n.walked) / per_minute).unwrap_or(u32::MAX))
    }

    /// The light ended: each living grown body's night opens.
    fn open_nights(&mut self, world: &World, brains: &Brains, chain: u32) {
        let day = world.tick().0 / world.calendar().ticks_per_day().max(1);
        let camps = brains.campements();
        self.open.clear();
        self.homes.clear();
        for b in world.bodies() {
            if b.condition().vitality.points() == 0 || world.age_milli(b) < 16_000 {
                continue;
            }
            let mind = brains.mind(b.id());
            let fire = camps.of(b.id()).and_then(|c| camps.camp(c)).map(|c| c.fire);
            if let Some(m) = mind {
                self.homes.insert(b.id(), m.home());
            }
            let asleep = b.condition().asleep;
            let mut n = Night {
                fire,
                female: b.sex() == Sex::Female,
                old: world.age_milli(b) >= 50_000,
                chosen: mind.is_some_and(|m| m.on_trip(day)),
                asleep,
                lays: Vec::new(),
                ticks: 0,
                camp_ticks: 0,
                stood: None,
                walked: 0,
            };
            if asleep {
                n.lays.push(lay_of(world, brains, (b, fire), chain));
            }
            self.open.insert(b.id(), n);
        }
    }

    /// The dawn: each night counted in its class, then the couples.
    fn dawn(&mut self, (world, brains, content): (&World, &Brains, &Content)) {
        let chain = content.needs.camps.chain_tiles;
        let felt = content
            .needs
            .place
            .as_ref()
            .map_or(1, |p| p.bond_felt_tiles);
        let camps = brains.campements();
        let alive = |id: BodyId| {
            world
                .body(id)
                .filter(|b| b.condition().vitality.points() > 0)
        };
        // Where each body lay last tonight: the grown by their lays, the
        // young asleep where they are.
        let mut lain: Vec<(BodyId, Pos)> = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0)
            .filter_map(|b| match self.open.get(&b.id()) {
                Some(n) => n.lays.last().map(|l| (b.id(), l.at)),
                None => b.condition().asleep.then(|| (b.id(), b.pos())),
            })
            .collect();
        lain.sort_unstable();
        for (&id, n) in &self.open {
            let Some(b) = alive(id) else { continue };
            self.nights += 1;
            let class = class_of(n, chain);
            let t = &mut self.classes[class];
            t.by[usize::from(!n.female)][usize::from(n.old)] += 1;
            if matches!(class, 3 | 5 | 6) {
                if n.chosen {
                    t.chosen += 1;
                } else {
                    t.caught += 1;
                }
            }
            if class == 5 {
                let last = n.lays.last().expect("one place out");
                let company = lain
                    .iter()
                    .any(|&(o, at)| o != id && within(at, last.at, chain));
                t.company[usize::from(company)][usize::from(last.warm)] += 1;
            }
            if class == 4
                && let Some(Lay {
                    spot: Spot::Other(fire),
                    ..
                }) = n.lays.first()
            {
                let camp = camps.camps().find(|c| c.fire == *fire);
                let has = |o: Option<BodyId>| {
                    o.is_some_and(|o| camp.is_some_and(|c| c.members.contains(&o)))
                };
                let i = if has(self.observed.partner(id)) {
                    0
                } else if has(b.mother()) || has(b.father()) {
                    1
                } else {
                    2
                };
                t.whose[i] += 1;
            }
        }
        for (id, s) in self.observed.couples() {
            let Some(n) = self.open.get(&id).filter(|_| alive(id).is_some()) else {
                continue;
            };
            let Some(m) = self.open.get(&s).filter(|_| alive(s).is_some()) else {
                continue;
            };
            let c = &mut self.couples;
            c.nights += 1;
            let at = |n: &Night, id: BodyId| {
                n.lays
                    .last()
                    .map_or_else(|| alive(id).map_or(Pos::new(0, 0), Body::pos), |l| l.at)
            };
            if within(at(n, id), at(m, s), felt) {
                c.side_by_side += 1;
                continue;
            }
            let home = |n: &Night| n.lays.last().is_some_and(|l| l.spot == Spot::Camp);
            let (her, him) = if n.female { (n, m) } else { (m, n) };
            match (home(her), home(him)) {
                (true, true) => {
                    c.apart_at_camp += 1;
                    c.apart_at_camp_two_homes +=
                        u64::from(self.homes.get(&id) != self.homes.get(&s));
                }
                (false, true) => c.she_left += 1,
                (true, false) => c.he_left += 1,
                (false, false) => c.both_away += 1,
            }
        }
        self.lived_dawn((world, brains, content));
        self.open.clear();
        self.homes.clear();
    }

    /// The dawn of the couples as they live ([`crate::couples::Lived`]):
    /// each living grown body's last lay of the night and its campement
    /// by the chain.
    fn lived_dawn(&mut self, (world, brains, content): (&World, &Brains, &Content)) {
        let needs = &content.needs;
        let scales = crate::couples::Scales {
            side: needs.place.as_ref().map_or(1, |p| p.bond_felt_tiles),
            near: needs.moving.circle_near_tiles,
            voice: needs.trials.imitate_tiles,
        };
        let chain = needs.camps.chain_tiles;
        let lain: Vec<crate::couples::Lain> = self
            .open
            .iter()
            .filter_map(|(&id, n)| {
                world
                    .body(id)
                    .filter(|b| b.condition().vitality.points() > 0)?;
                let last = n.lays.last();
                let fire = last.and_then(|l| brains.campements().fire_by_chain(l.at, chain));
                Some(crate::couples::Lain {
                    id,
                    at: last.map(|l| l.at),
                    fire,
                    own: last.is_some_and(|l| l.spot == Spot::Camp),
                })
            })
            .collect();
        let day = world.tick().0 / world.calendar().ticks_per_day().max(1);
        let figures = brains
            .standings_held(world, content)
            .into_iter()
            .filter_map(|(id, figure, _)| Some((id, figure?)))
            .collect();
        for b in world.bodies() {
            if let (Some(mother), Some(father)) = (b.mother(), b.father()) {
                self.observed.child(b.id(), mother, father);
            }
        }
        self.observed
            .dawn(day + 1, &lain, &figures, |a, b| world.direct_kin(a, b));
        let observed = &self.observed;
        self.lived
            .dawn(day, scales, &lain, |id| observed.partner(id));
    }

    /// The JSON block.
    #[must_use]
    pub fn json(&self) -> Value {
        let mut classes = serde_json::Map::new();
        for (i, (name, t)) in CLASSES.iter().zip(&self.classes).enumerate() {
            let mut v = json!({
                "n": t.by.iter().flatten().sum::<u64>(),
                "women_16_49": t.by[0][0],
                "women_50_plus": t.by[0][1],
                "men_16_49": t.by[1][0],
                "men_50_plus": t.by[1][1],
            });
            if matches!(i, 3 | 5 | 6) {
                v["caught_by_night"] = json!(t.caught);
                v["chosen_in_light"] = json!(t.chosen);
            }
            if i == 4 {
                v["partner_s"] = json!(t.whose[0]);
                v["parent_s"] = json!(t.whose[1]);
                v["other_s"] = json!(t.whose[2]);
            }
            if i == 5 {
                v["alone_no_fire"] = json!(t.company[0][0]);
                v["alone_fire"] = json!(t.company[0][1]);
                v["company_no_fire"] = json!(t.company[1][0]);
                v["company_fire"] = json!(t.company[1][1]);
            }
            classes.insert((*name).to_owned(), v);
        }
        let c = &self.couples;
        json!({
            "grown_nights": self.nights,
            "classes": classes,
            "couples": {
                "nights": c.nights,
                "side_by_side": c.side_by_side,
                "apart_at_camp": c.apart_at_camp,
                "apart_at_camp_two_homes": c.apart_at_camp_two_homes,
                "she_left": c.she_left,
                "he_left": c.he_left,
                "both_away": c.both_away,
            },
        })
    }
}

/// A lay where `b` stands now.
fn lay_of(world: &World, brains: &Brains, (b, fire): (&Body, Option<Pos>), chain: u32) -> Lay {
    let at = b.pos();
    let spot = match brains.campements().fire_by_chain(at, chain) {
        Some(f) if Some(f) == fire => Spot::Camp,
        Some(f) => Spot::Other(f),
        None => Spot::Out,
    };
    Lay {
        at,
        spot,
        warm: world.warmth_permille(b.id()) > 0,
    }
}

/// Two lays at one place: one campement, or out within `chain` tiles.
fn one_place(a: &Lay, b: &Lay, chain: u32) -> bool {
    match (a.spot, b.spot) {
        (Spot::Camp, Spot::Camp) => true,
        (Spot::Other(f), Spot::Other(g)) => f == g,
        (Spot::Out, Spot::Out) => within(a.at, b.at, chain),
        _ => false,
    }
}

/// A night's class, from 0 (the lead's 1) to 6 (his 7).
fn class_of(n: &Night, chain: u32) -> usize {
    let Some(first) = n.lays.first() else {
        return 6;
    };
    if !n.lays.iter().all(|l| one_place(first, l, chain)) {
        return 3;
    }
    match first.spot {
        Spot::Camp if n.lays.len() >= 2 => 2,
        Spot::Camp if !n.asleep => 1,
        Spot::Camp => 0,
        Spot::Other(_) => 4,
        Spot::Out => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lay(x: i32, spot: Spot) -> Lay {
        Lay {
            at: Pos::new(x, 0),
            spot,
            warm: false,
        }
    }

    fn night(lays: Vec<Lay>, asleep: bool) -> Night {
        Night {
            fire: None,
            female: true,
            old: false,
            chosen: false,
            asleep,
            lays,
            ticks: 0,
            camp_ticks: 0,
            stood: None,
            walked: 0,
        }
    }

    #[test]
    fn each_night_falls_in_one_class_by_its_lays() {
        let camp = lay(0, Spot::Camp);
        let out = |x| lay(x, Spot::Out);
        let cases = [
            (night(vec![camp], true), 0),
            (night(vec![camp], false), 1),
            (night(vec![camp, camp], true), 2),
            (night(vec![camp, out(500)], true), 3),
            (night(vec![out(500), out(900)], true), 3),
            (night(vec![lay(0, Spot::Other(Pos::new(9, 9)))], true), 4),
            (night(vec![out(500), out(510)], true), 5),
            (night(vec![], false), 6),
        ];
        for (n, class) in cases {
            assert_eq!(class_of(&n, 30), class, "{n:?}");
        }
    }

    #[test]
    fn a_night_at_camp_is_lain_there_and_spent_there_more_than_half() {
        // 16 December 2026, the project lead: « si je dors à côté, à 50
        // mètres, je suis quand même chez moi… si la personne est réveillée
        // avant l'aube, c'est ok ».
        let mut probe = NightsProbe::default();
        let id = BodyId(1);
        let mut at = |lays: Vec<Lay>, camp_ticks: u32| {
            let mut n = night(lays, false);
            (n.ticks, n.camp_ticks) = (10, camp_ticks);
            probe.open.insert(id, n);
            probe.out(id)
        };
        let camp = lay(0, Spot::Camp);
        assert_eq!(at(vec![camp], 6), Some(false), "up before dawn, at camp");
        assert_eq!(at(vec![camp], 5), Some(true), "back in the second half");
        assert_eq!(
            at(vec![lay(90, Spot::Out)], 10),
            Some(true),
            "never lain at camp"
        );
        assert_eq!(NightsProbe::default().out(id), None, "no night open");
    }
}
