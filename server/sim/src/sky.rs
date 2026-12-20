//! The sky's light and what a body sees by it (D34 amended, 1 December
//! 2026; the project lead: "créer la nuit, le noir, la vision, le fait
//! qu'on ne voit plus, le fait qu'on ne peut pas retrouver son camp").
//!
//! The light falling on the ground is the sun's, by its height above or
//! under the horizon (day, then twilight, then night), the moon's, by its
//! phase and its height, and the stars', under a forest's canopy a share
//! of it. What a body sees by that light is the real law of the threshold
//! of visibility (Adrian 1989): the smallest difference of luminance a
//! human eye tells, by the size of the thing seen and the luminance of
//! the ground around it. A thing of a given size and contrast is seen as
//! far as its angular size stays above that threshold.
//!
//! Light and sight are not world generation (D24): they move bodies, as
//! [`crate::FinePos::distance_to`] does, so they are computed with floats.
//! The maths library's logarithms and powers may differ in the last bit
//! between platforms; every result is rounded to whole millimetres of
//! sight or to a whole gram of a picking rate before the simulation uses
//! it.
#![allow(
    clippy::float_arithmetic,
    clippy::disallowed_methods,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "light and sight are not generation (D24): float maths, rounded to whole \
              millimetres before the simulation reads them"
)]

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

use crate::content::{Light, Target};

/// What the law of light gave before, for the light it was weighed by
/// (amended 3 December 2026, the waste hunt): the same sky, dusk or
/// luminance is read once, not at every look of every thought (4.8 % of a
/// run). A pure memo: the same answers, in the same order.
#[derive(Default)]
struct Memo {
    light: Option<Light>,
    /// The sky's light of the last moment asked: (day, tick of the day,
    /// ticks a day, dusk) and its lux.
    sky: Option<((u64, u64, u64, u64), f64)>,
    /// The tick of the dark by (ticks a day, dusk).
    dark: BTreeMap<(u64, u64, bool), u64>,
    /// The distance seen by (luminance's bits, target's size and contrast):
    /// found by a hash of its key (the tables by number, 8 December 2026:
    /// the tree's walk was 0.7 % of a run), its order never read.
    seen: HashMap<(u64, u32, u32), u32, BuildHasherDefault<Mix>>,
    /// The lux of the dark ([`dark_lux`]).
    dark_lux: Option<f64>,
    /// A day's fear of the falling light minute by minute
    /// ([`fear_day`]), by (day, ticks a day, dusk, under a canopy).
    fear: BTreeMap<(u64, u64, u64, bool), std::rc::Rc<FearDay>>,
    /// A whole day's fear of the falling light ([`fear_day_total`]), by
    /// the same key: a walk read days ahead asks each day it spans, more
    /// than [`fear_day`]'s tables hold (22 December 2026, the lightening
    /// pass: up to 1,221 journées in one weighing, each table made anew).
    fear_total: BTreeMap<(u64, u64, u64, bool), u64>,
}

/// The fear of the falling light over a day, minute by minute
/// ([`fear_day`]): the sky's own light each minute (the sun's, the moon's,
/// the stars'), and the fear it gives summed from the dawn.
#[derive(Debug)]
pub struct FearDay {
    /// The sky's light each minute of the day, in lux, before any canopy.
    pub sky: Vec<f64>,
    /// The fear summed from the dawn to each minute (its start), in per
    /// mille minutes: `sum[m]` the minutes before `m`.
    pub sum: Vec<u64>,
}

/// A hash of a few words, multiplied and folded in: a memo's, whose order
/// is never read, so any spread will do (no seed, no crate).
#[derive(Default)]
struct Mix(u64);

impl Hasher for Mix {
    fn finish(&self) -> u64 {
        // The high bits, best mixed, folded onto the low ones the table
        // picks its bucket by.
        self.0 ^ (self.0 >> 32)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }

    fn write_u32(&mut self, n: u32) {
        self.write_u64(u64::from(n));
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

/// The entries of [`Memo::seen`] kept before it is cleared.
const SEEN_KEPT: usize = 4_096;

thread_local! {
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
}

/// `f` on the memo of `light`, emptied when the light is another.
fn memo<R>(light: &Light, f: impl FnOnce(&mut Memo) -> R) -> R {
    MEMO.with_borrow_mut(|memo| {
        if memo.light.as_ref() != Some(light) {
            *memo = Memo {
                light: Some(light.clone()),
                ..Memo::default()
            };
        }
        f(memo)
    })
}

/// One minute of arc, in radians.
const ARC_MINUTE: f64 = std::f64::consts::PI / 10_800.0;

/// The farthest sight the law gives, in millimetres: ten kilometres,
/// far beyond any sight the content allows by day.
pub const FARTHEST_MM: u32 = 10_000_000;

/// The light where the sky is open, in lux, at `tick_of_day` ticks after
/// dawn in a day of `per_day` ticks whose dark begins at `dusk_tick`, on
/// the world's day `day` (from 1).
#[must_use]
pub fn sky_lux(light: &Light, day: u64, tick_of_day: u64, per_day: u64, dusk_tick: u64) -> f64 {
    let key = (day, tick_of_day, per_day, dusk_tick);
    if let Some(lux) = memo(light, |m| {
        m.sky.filter(|(k, _)| *k == key).map(|(_, lux)| lux)
    }) {
        return lux;
    }
    let lux = sky_lux_weighed(light, day, tick_of_day, per_day, dusk_tick);
    memo(light, |m| m.sky = Some((key, lux)));
    lux
}

/// [`sky_lux`] weighed.
fn sky_lux_weighed(light: &Light, day: u64, tick_of_day: u64, per_day: u64, dusk_tick: u64) -> f64 {
    let sun = sun_lux(light, sun_altitude(light, tick_of_day, per_day, dusk_tick));
    sun + moon_lux(light, day, tick_of_day, per_day, dusk_tick)
        + f64::from(light.starlight_micro_lux) / 1_000_000.0
}

/// The sun's height above (or under) the horizon, in degrees, at
/// `tick_of_day` ticks after dawn in a day of `per_day` ticks whose dark
/// begins at `dusk_tick`: an arc over the day, a sinking under the
/// horizon through the night, deepest halfway between dusk and dawn.
/// What every grown body reads of the sky (the project lead, 1 December
/// 2026: an evident perception, not a knowledge).
#[must_use]
pub fn sun_altitude(light: &Light, tick_of_day: u64, per_day: u64, dusk_tick: u64) -> f64 {
    let per_day = per_day.max(2);
    let dusk = dusk_tick.clamp(1, per_day - 1) as f64;
    let tick = tick_of_day.min(per_day - 1) as f64;
    let per_day = per_day as f64;
    let hours = |ticks: f64| ticks * 24.0 / per_day;
    if tick < dusk {
        f64::from(light.noon_altitude_deg) * (std::f64::consts::PI * tick / dusk).sin()
    } else {
        let from_dusk = hours(tick - dusk);
        let to_dawn = hours(per_day - tick);
        -f64::from(light.sun_sink_deg_per_hour) * from_dusk.min(to_dawn)
    }
}

/// [`sun_altitude`] in whole degrees, rounded.
#[must_use]
pub fn sun_degrees(light: &Light, tick_of_day: u64, per_day: u64, dusk_tick: u64) -> i32 {
    sun_altitude(light, tick_of_day, per_day, dusk_tick).round() as i32
}

/// Whether the moon lights the sky, above the stars' own glow.
#[must_use]
pub fn moon_lights(
    light: &Light,
    day: u64,
    tick_of_day: u64,
    per_day: u64,
    dusk_tick: u64,
) -> bool {
    moon_lux(light, day, tick_of_day, per_day, dusk_tick)
        > f64::from(light.starlight_micro_lux) / 1_000_000.0
}

/// The tick of the day at which the sun alone (and the stars) leaves too
/// little light on open ground to see fruit within a hand's reach, in a
/// day of `per_day` ticks whose dark begins at `dusk_tick`: the end of
/// the twilight, as a body reads it on the sun's height (1 December
/// 2026). The moon is not counted: whether it will rise and light the
/// night is not read on the sun.
#[must_use]
pub fn open_dark_tick(light: &Light, per_day: u64, dusk_tick: u64) -> u64 {
    dark_tick(light, per_day, dusk_tick, false)
}

/// [`open_dark_tick`] on open ground, or under the canopy of a wood
/// (`forest`), where the dark comes sooner (7 December 2026, step 3 of
/// the core refound: the hour a body sets itself is read on the light
/// where it gathers).
#[must_use]
pub fn dark_tick(light: &Light, per_day: u64, dusk_tick: u64, forest: bool) -> u64 {
    let key = (per_day, dusk_tick, forest);
    if let Some(tick) = memo(light, |m| m.dark.get(&key).copied()) {
        return tick;
    }
    let tick = dark_tick_weighed(light, per_day, dusk_tick, forest);
    memo(light, |m| m.dark.insert(key, tick));
    tick
}

/// [`dark_tick`] weighed.
fn dark_tick_weighed(light: &Light, per_day: u64, dusk_tick: u64, forest: bool) -> u64 {
    let per_day = per_day.max(2);
    let dusk = dusk_tick.clamp(1, per_day - 1);
    let stars = f64::from(light.starlight_micro_lux) / 1_000_000.0;
    let dark = |tick: u64| {
        let sun = through_canopy(
            light,
            sun_lux(light, sun_altitude(light, tick, per_day, dusk)),
            forest,
        );
        seen_mm_weighed(light, &light.fruit, ground_luminance(light, sun + stars)) < light.reach_mm
    };
    // Bisection between a time still light (dusk on open ground; under
    // the canopy, halfway to it from the day's start) and the middle of
    // the night.
    let (mut lo, mut hi) = (dusk, dusk + (per_day - dusk) / 2);
    if forest {
        lo = dusk / 2;
        if dark(lo) {
            return lo;
        }
    }
    if !dark(hi) {
        return per_day;
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if dark(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

/// The light on the ground under which fruit within a hand's reach is no
/// longer seen, in lux: the dark as a body perceives it (the threshold of
/// [`dark_tick`] and the brain's dark), whatever brings that light.
#[must_use]
pub fn dark_lux(light: &Light) -> f64 {
    if let Some(lux) = memo(light, |m| m.dark_lux) {
        return lux;
    }
    let dark = |log: f64| {
        seen_mm_weighed(
            light,
            &light.fruit,
            ground_luminance(light, 10f64.powf(log)),
        ) < light.reach_mm
    };
    // Bisection on the logarithm of the light, from a millionth of a lux
    // to a hundred thousand.
    let (mut lo, mut hi) = (-6.0_f64, 5.0_f64);
    for _ in 0..48 {
        let mid = f64::midpoint(lo, hi);
        if dark(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let lux = 10f64.powf(hi);
    memo(light, |m| m.dark_lux = Some(lux));
    lux
}

/// The fear of the falling light at `lux` on the ground, in per mille
/// (the falling light, 17 December 2026; Bowlby 1973: the dark is one of
/// the natural clues to danger, feared unlearnt; Grillon et al. 1997: the
/// dark alone raises the adult's startle): nothing at or above
/// `fear_from_lux` (Boyce et al. 2000), whole at the dark ([`dark_lux`]),
/// along the logarithm of the light between, as the eye feels it.
#[must_use]
pub fn fear_permille(light: &Light, lux: f64) -> u32 {
    if light.fear_from_lux == 0 {
        return 0;
    }
    let from = f64::from(light.fear_from_lux);
    if lux >= from {
        return 0;
    }
    let dark = dark_lux(light);
    if lux <= dark || dark >= from {
        return 1000;
    }
    ((from.ln() - lux.ln()) / (from.ln() - dark.ln()) * 1000.0)
        .round()
        .clamp(0.0, 1000.0) as u32
}

/// [`fear_permille`] under `sky` lux of open sky, through a canopy
/// (`forest`) or not, with `fire` lux of what burns near: a fire adds
/// nothing by day ([`crate::World::lux_at`]).
#[must_use]
pub fn fear_lit(light: &Light, sky: f64, forest: bool, fire: f64) -> u32 {
    let ground = through_canopy(light, sky, forest);
    let lit = if ground >= 100.0 {
        ground
    } else {
        ground + fire
    };
    fear_permille(light, lit)
}

/// The fear of the falling light over the day `day` of `per_day` ticks
/// whose dark begins at `dusk_tick`, under a canopy (`forest`) or in the
/// open, minute by minute ([`FearDay`]): what the sky's course gives,
/// read once a day.
#[must_use]
pub fn fear_day(
    light: &Light,
    day: u64,
    per_day: u64,
    dusk_tick: u64,
    forest: bool,
) -> std::rc::Rc<FearDay> {
    let key = (day, per_day, dusk_tick, forest);
    if let Some(f) = memo(light, |m| m.fear.get(&key).cloned()) {
        return f;
    }
    let per_day = per_day.max(1);
    let sky: Vec<f64> = (0..1440_u64)
        .map(|m| sky_lux_weighed(light, day, m * per_day / 1440, per_day, dusk_tick))
        .collect();
    let mut sum = Vec::with_capacity(1441);
    sum.push(0_u64);
    for &lux in &sky {
        sum.push(sum.last().copied().unwrap_or(0) + u64::from(minute_fear(light, lux, forest)));
    }
    let f = std::rc::Rc::new(FearDay { sky, sum });
    memo(light, |m| {
        if m.fear.len() >= 16 {
            m.fear.clear();
        }
        m.fear.insert(key, std::rc::Rc::clone(&f));
    });
    f
}

/// The fear of the falling light over the whole day `day`, as
/// [`fear_day`] sums it to its end: the same minutes, summed the same way,
/// kept apart from its tables (the lightening pass, 22 December 2026).
#[must_use]
pub fn fear_day_total(light: &Light, day: u64, per_day: u64, dusk_tick: u64, forest: bool) -> u64 {
    let key = (day, per_day, dusk_tick, forest);
    if let Some(total) = memo(light, |m| m.fear_total.get(&key).copied()) {
        return total;
    }
    let per_day = per_day.max(1);
    let total = (0..1440_u64)
        .map(|m| sky_lux_weighed(light, day, m * per_day / 1440, per_day, dusk_tick))
        .fold(0_u64, |sum, lux| {
            sum + u64::from(minute_fear(light, lux, forest))
        });
    memo(light, |m| {
        if m.fear_total.len() >= FEAR_TOTALS_KEPT {
            m.fear_total.clear();
        }
        m.fear_total.insert(key, total);
    });
    total
}

/// The whole days' fears [`fear_day_total`] keeps before it is cleared.
const FEAR_TOTALS_KEPT: usize = 65_536;

/// The fear of a minute under `lux` of open sky ([`fear_day`]).
fn minute_fear(light: &Light, lux: f64, forest: bool) -> u32 {
    fear_permille(light, through_canopy(light, lux, forest))
}

/// The sun's light on open ground at `altitude` degrees, in lux.
#[must_use]
pub fn sun_lux(light: &Light, altitude: f64) -> f64 {
    10f64.powf(curve(&light.sun_log_lux_by_altitude, altitude) / 1000.0)
}

/// The moon's light on open ground, in lux: 0 under the horizon.
#[must_use]
pub fn moon_lux(light: &Light, day: u64, tick_of_day: u64, per_day: u64, dusk_tick: u64) -> f64 {
    let per_day = per_day.max(2);
    let dusk = dusk_tick.clamp(1, per_day - 1) as f64;
    let tick = tick_of_day.min(per_day - 1) as f64;
    let per_day = per_day as f64;
    // The sun's hour angle, -90° at dawn, 90° at dusk, 270° at the next
    // dawn: the day and the night each span half a turn, as the light
    // sets them.
    let hour_angle = if tick < dusk {
        -90.0 + 180.0 * tick / dusk
    } else {
        90.0 + 180.0 * (tick - dusk) / (per_day - dusk)
    };
    // The moon: its age in the synodic month gives its elongation from
    // the sun, so how far behind the sun it rises and how much of its
    // face is lit.
    let month = f64::from(light.moon_month_hundredths.max(1)) / 100.0;
    let age = ((day.saturating_sub(1) as f64 + tick / per_day) / month).fract();
    let elongation = 360.0 * age;
    let moon_hour_angle = (hour_angle - elongation).to_radians();
    let moon_altitude = f64::from(light.noon_altitude_deg) * moon_hour_angle.cos();
    if moon_altitude > 0.0 {
        // Its brightness by phase angle (Krisciunas & Schaefer 1991):
        // a quarter moon gives about a tenth of the full moon's light.
        let phase = (180.0 - elongation).abs();
        let magnitudes = 0.026 * phase + 4.0e-9 * phase.powi(4);
        f64::from(light.full_moon_milli_lux) / 1000.0
            * 10f64.powf(-0.4 * magnitudes)
            * moon_altitude.to_radians().sin()
    } else {
        0.0
    }
}

/// The light on the ground under a forest's canopy (`forest`) or in the
/// open, of `sky` lux of open sky.
#[must_use]
pub fn through_canopy(light: &Light, sky: f64, forest: bool) -> f64 {
    if forest {
        sky * f64::from(light.canopy_permille) / 1000.0
    } else {
        sky
    }
}

/// The luminance of the ground under `lux` of light, in candelas a
/// square metre: a matte ground of the content's reflectance.
#[must_use]
pub fn ground_luminance(light: &Light, lux: f64) -> f64 {
    lux * f64::from(light.ground_reflectance_permille) / 1000.0 / std::f64::consts::PI
}

/// How far a body sees `target` on a ground of luminance `luminance`, in
/// millimetres: the threshold of visibility (Adrian 1989, "Visibility of
/// targets: model for calculation", with his k of 2.6). 0 when it is not
/// seen at any distance.
#[must_use]
pub fn seen_mm(light: &Light, target: &Target, luminance: f64) -> u32 {
    let key = (
        luminance.to_bits(),
        target.size_mm,
        target.contrast_permille,
    );
    if let Some(mm) = memo(light, |m| m.seen.get(&key).copied()) {
        return mm;
    }
    let mm = seen_mm_weighed(light, target, luminance);
    memo(light, |m| {
        if m.seen.len() >= SEEN_KEPT {
            m.seen.clear();
        }
        m.seen.insert(key, mm);
    });
    mm
}

/// [`seen_mm`] weighed.
fn seen_mm_weighed(light: &Light, target: &Target, luminance: f64) -> u32 {
    let lb = luminance.max(1.0e-9);
    let log = lb.log10();
    let (phi, l) = if lb >= 0.6 {
        (
            (4.1925 * lb.powf(0.1556)).log10() + 0.1684 * lb.powf(0.5867),
            0.05946 * lb.powf(0.466),
        )
    } else if lb > 0.004_18 {
        (
            10f64.powf(-0.072 + 0.3372 * log + 0.0866 * log * log),
            10f64.powf(-1.256 + 0.319 * log),
        )
    } else {
        (
            10f64.powf(0.028 + 0.173 * log),
            10f64.powf(-0.891 + 0.5275 * log + 0.0227 * log * log),
        )
    };
    let k = f64::from(light.adrian_k_tenths.max(1)) / 10.0;
    let difference = f64::from(target.contrast_permille) / 1000.0 * lb;
    let room = (difference / k).sqrt() - l;
    if room <= 0.0 {
        return 0;
    }
    // The smallest angle seen, in minutes of arc, and the distance at
    // which the target is that small.
    let angle = phi / room;
    let mm = f64::from(target.size_mm) / (angle * ARC_MINUTE).tan();
    if mm.is_finite() {
        mm.round().clamp(0.0, f64::from(FARTHEST_MM)) as u32
    } else {
        FARTHEST_MM
    }
}

/// Linear interpolation in a curve of (degrees, value) by rising degrees,
/// held at its ends.
fn curve(points: &[(i32, i32)], at: f64) -> f64 {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return 0.0;
    };
    if at <= f64::from(first.0) {
        return f64::from(first.1);
    }
    if at >= f64::from(last.0) {
        return f64::from(last.1);
    }
    points
        .windows(2)
        .find(|w| at <= f64::from(w[1].0))
        .map_or(f64::from(last.1), |w| {
            let (x0, y0) = (f64::from(w[0].0), f64::from(w[0].1));
            let (x1, y1) = (f64::from(w[1].0), f64::from(w[1].1));
            y0 + (y1 - y0) * (at - x0) / (x1 - x0).max(1.0e-9)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lux_at(hour_of_night: f64, day: u64) -> f64 {
        // A day of 2400 ticks, dark from 1680 (70 %): 7.2 hours of night.
        let tick = 1680.0 + hour_of_night * 100.0;
        sky_lux(&Light::placeholders(), day, tick as u64, 2400, 1680)
    }

    #[test]
    fn the_day_is_bright_the_twilight_fades_and_the_moon_follows_its_phases() {
        let light = Light::placeholders();
        let noon = sky_lux(&light, 1, 840, 2400, 1680);
        assert!(noon > 10_000.0, "{noon}");
        // At dusk, the sun on the horizon: some hundreds of lux.
        let dusk = sky_lux(&light, 1, 1680, 2400, 1680);
        assert!((300.0..1500.0).contains(&dusk), "{dusk}");
        // A moonless midnight (day 1, the new moon): starlight.
        let new = lux_at(3.6, 1);
        assert!((0.001..0.004).contains(&new), "{new}");
        // The full moon (half a month on) at midnight: a few tenths.
        let full = lux_at(3.6, 16);
        assert!((0.1..0.4).contains(&full), "{full}");
        // A first quarter (a week on), high in the evening once the
        // twilight is over, gives about a tenth of the full moon's light.
        let quarter = lux_at(1.8, 8);
        assert!((0.005..0.05).contains(&quarter), "{quarter}");
    }

    #[test]
    fn the_open_dark_comes_once_the_twilight_is_over() {
        // A day of 2400 ticks, dark from 1680 (70 %): the sun sinks 11° an
        // hour; fruit at hand is lost some 1.2 hours after the sun is down,
        // the sun some 13° under the horizon (near the end of the nautical
        // twilight).
        let light = Light::placeholders();
        let at = open_dark_tick(&light, 2400, 1680);
        assert!((1760..1850).contains(&at), "{at}");
        let lux = sun_lux(&light, sun_altitude(&light, at, 2400, 1680));
        assert!(lux < 1.0, "{lux}");
    }

    #[test]
    fn under_a_canopy_the_dark_comes_sooner() {
        // Step 3 of the core refound (7 December 2026): the hour a body
        // sets itself is read on the light where it gathers.
        let light = Light::placeholders();
        let open = open_dark_tick(&light, 2400, 1680);
        let wood = dark_tick(&light, 2400, 1680, true);
        assert!(wood < open, "{wood} {open}");
        assert!(wood > 1200, "{wood}: by day, light enough in a wood");
        assert_eq!(dark_tick(&light, 2400, 1680, false), open);
    }

    #[test]
    fn a_body_is_seen_far_by_day_less_under_the_moon_little_under_the_stars() {
        let light = Light::placeholders();
        let seen = |lux| seen_mm(&light, &light.body, ground_luminance(&light, lux));
        // By day, some two kilometres: far past any sight of the content.
        assert!(seen(10_000.0) > 1_000_000, "{}", seen(10_000.0));
        // Full moon: some 170 m; starlight: some 20 m; under a canopy by
        // starlight: nothing.
        assert!((120_000..250_000).contains(&seen(0.25)), "{}", seen(0.25));
        assert!((10_000..30_000).contains(&seen(0.002)), "{}", seen(0.002));
        assert_eq!(seen(0.002 * 0.02), 0);
        // Fruit among leaves: seen within the day's 30 m, a few metres
        // under the full moon, a hand's breadth under the stars.
        let fruit = |lux| seen_mm(&light, &light.fruit, ground_luminance(&light, lux));
        assert!(fruit(1_000.0) > 30_000);
        assert!((2_000..8_000).contains(&fruit(0.25)), "{}", fruit(0.25));
        assert!(fruit(0.002) < 700, "{}", fruit(0.002));
    }
}
