//! The plants' recipe (D81): where the kinds that gain ground on the spot
//! stand, in two steps, nothing played, nothing kept. A chunk is made
//! from its own place (D39).
//!
//! 1. **The place says who and how much.** Where a kind can live is its
//!    niche as the content states it. Where several kinds of one layer of
//!    the ground can live, each takes its part of that ground: the
//!    content's own density there (`per_thousand` × the patch × the
//!    niche's fit), against the others' on a layer that is full (the
//!    plants'), its own share on one that is not (the shrubs').
//! 2. **The spread says the form.** Each kind has **hearts** on a grid of
//!    the world, each drawn from the seed, the kind and the cell, its
//!    size drawn around the radius the played spread measured for the
//!    kind (`pays_mm`). A heart counts on a tile when its draw falls
//!    within its kind's part of that tile's ground, so richer ground
//!    carries more hearts, and wider ones. A plant's heart is its kind's
//!    alone, lobed, ragged and holed, thicker than a patch of the
//!    content; around it a **halo** thins along the kind's seed shadow,
//!    and the halos of a layer's kinds mix. Two hearts of different kinds
//!    never touch: between them lies the mix.
//! 3. A kind that does not gain ground on the spot (birds sow it) is
//!    **scattered**: the content's chance on every tile of its niche.
//!
//! The other kinds (the mushrooms, a kind on a trunk, a kind with no
//! sheet, a kind that outruns its own long jump) are placed as before
//! (D37's stands).
//!
//! A chunk reads only the grid cells its tiles' hearts may come from: no
//! pass over the map, nothing kept between chunks. Integers only (D24):
//! the seed shadow is a lognormal law read from a table of the normal
//! law's tail and a base-2 logarithm in fixed point.
//!
//! Where the figures come from: a kind's sheet is the content's
//! (`content/flora.ron`, each line marked field or réglé); `pays_mm` is
//! measured on the spread played for 150 years (the card
//! `content/ai-reserve/review/plan/monde/propagation-lot1-ombre-2026-12-26.md`,
//! « Les chiffres qu'une loi légère pourrait lire »); every constant
//! below is réglé (set by eye, no source) unless it says otherwise.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "values bounded by the world size and the content ranges; values checked non-negative by the surrounding rule"
)]

use std::cell::OnceCell;

use serde::{Deserialize, Serialize};

use super::{Family, Grouping, GrowsOn, Kind};
use crate::r#gen::scatter::{key, purpose};
use crate::r#gen::{NoiseArea, hash};

/// A kind's sheet: how it gains ground (`content/flora.ron`, `spread`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spread {
    /// What it gains a year on the spot, in millimetres; 0 for a kind
    /// that does not spread on the spot (it is scattered).
    pub step_mm: u32,
    /// Its seed shadow, the shape of a halo: where half of its seeds
    /// have fallen, and 99 % of them, in millimetres (unread when the
    /// step is 0).
    #[serde(default)]
    pub shadow_mm: (u32, u32),
    /// Its long jump: where half of the jumps fall, and 99 % of them, in
    /// metres. `None`: none known.
    #[serde(default)]
    pub jump_m: Option<(u32, u32)>,
    /// The median radius of a heart, in millimetres: measured on the
    /// spread played for 150 years (the card of 26 December 2026);
    /// `None`: not measured.
    #[serde(default)]
    pub pays_mm: Option<u32>,
}

/// What is wrong with a sheet, if anything.
#[must_use]
pub fn check(spread: &Spread) -> Option<&'static str> {
    let ordered = |(half, most): (u32, u32)| half > 0 && half < most && most / half <= 64;
    if spread.step_mm > 0 && !ordered(spread.shadow_mm) {
        return Some("a seed shadow is half below 99 %, at most 64 times apart");
    }
    if spread.step_mm > 100_000 {
        return Some("a step is at most 100 m a year");
    }
    if spread
        .jump_m
        .is_some_and(|jump| !ordered(jump) || jump.1 > 5000)
    {
        return Some("a long jump is half below 99 %, at most 5 km");
    }
    None
}

/// A whole, in millionths.
pub(super) const ONE: u64 = 1_000_000;
/// The normal law's upper tail in millionths, at 0, 1/8, 2/8... 4
/// standard deviations (a table of the law, as one of sines would be).
const TAIL: [u32; 33] = [
    500_000, 450_262, 401_294, 353_830, 308_538, 265_986, 226_627, 190_787, 158_655, 130_295,
    105_650, 84_566, 66_807, 52_081, 40_059, 30_396, 22_750, 16_793, 12_224, 8774, 6210, 4332,
    2980, 2020, 1350, 889, 577, 369, 233, 144, 88, 53, 32,
];
/// Where the normal law leaves 1 % above, in 65536ths (2.326348).
const Z99: i64 = 152_460;
/// The natural logarithm of 2, in 65536ths.
const LN2: u64 = 45_426;
/// Steps of a shadow's table in one radius (a choice of the calculation).
const STEPS: u64 = 32;

/// The recipe's own salt among the hearts' draws.
const RECIPE: u64 = 0x2ec1;
/// The time against which a kind's step is held to its long jump, in
/// years (réglé): a kind that in that time outruns its own long jump
/// fills its niche, and is placed as before (the dandelion, the fern).
const OUTRUN_YEARS: u64 = 100;
/// A heart's median radius for a metre of yearly step, in metres, for a
/// kind the played spread did not measure: the same measure's ratio
/// (kinds of a 1 m step: 17 to 24 m, median 21; the card's table).
const PAYS_A_STEP: u64 = 21;
/// The smallest median radius, in millimetres: the smallest the same
/// measure gives.
const LEAST_PAYS_MM: u64 = 4500;
/// The front of a shrub's heart is irregular: its radius at a tile is
/// its heart's times a noise of the kind, from `FRONT_LEAST` thousandths
/// over `FRONT_SPAN` (réglé).
const FRONT_LEAST: u64 = 600;
const FRONT_SPAN: u64 = 800;
/// A heart is no wider than this many of its kind's median radius
/// (réglé; the sizes are drawn along the kind's seed shadow stretched to
/// the median: one in six above twice the median).
const WIDEST_HEART: u64 = 4;
/// How far a heart's halo reaches, in thousandths of the heart's radius
/// (réglé, a bound of the calculation: beyond, a thrown seed's shadow
/// leaves about one chance in nine).
const HALO: u64 = 3000;
/// A heart does not come nearer another kind's heart than this, in
/// thousandths of that heart's radius: between two hearts lies the thin
/// mix (réglé).
const APART: u32 = 1500;
/// A heart's outline: broad lobes (its radius from half to one and a
/// half along a noise as wide as the kind's median radius) and a ragged
/// rim (0.8 to 1.2 along a noise of `RAGGED` tiles); it is holed with
/// grass where a noise of `HOLES` tiles passes `HOLE`; and it stands
/// from `THIN_HEART` thousandths of its cap to all of it along the
/// ragged noise. All réglé.
const RAGGED: u32 = 4;
const HOLES: u32 = 6;
const HOLE: u32 = 680;
const THIN_HEART: u64 = 400;
/// In a heart a kind stands thicker than a patch of the content: plants
/// a thousand square metres in a carpet's heart, in a clump's (réglé;
/// the content's caps: 2200 and 900).
const HEART_CARPET_PER_1000_M2: u64 = 6000;
const HEART_CLUMP_PER_1000_M2: u64 = 2500;
/// The places that are a band along the water, not a ground of their
/// own, and waterlogged ground: the kinds that live only there have a
/// layer to themselves (a kind of the water stays one when it bears
/// soaked ground too).
const BANDS: [&str; 4] = ["bank", "stream", "shallows", "soaked"];
/// Most layers of the ground (a family, on the water or not).
const MOST_LAYERS: usize = 8;

/// The base-2 logarithm of `x`, both in 65536ths (`x` above 0): the
/// integer part from the leading bit, the rest bit by bit by squaring.
fn log2(x: u64) -> i64 {
    let top = i64::from(x.ilog2());
    let mut y = if top >= 16 {
        x >> (top - 16)
    } else {
        x << (16 - top)
    };
    let mut out = (top - 16) << 16;
    for bit in (0..16).rev() {
        y = (y * y) >> 16;
        if y >= 2 << 16 {
            y >>= 1;
            out += 1 << bit;
        }
    }
    out
}

/// The normal law's share above `z` (in 65536ths), in millionths.
fn tail(z: i64) -> u64 {
    let a = z.unsigned_abs();
    let above = if a >= 4 << 16 {
        0
    } else {
        let (i, part) = ((a >> 13) as usize, a & 0x1fff);
        let (here, next) = (u64::from(TAIL[i]), u64::from(TAIL[i + 1]));
        here - (here - next) * part / 0x2000
    };
    if z < 0 { ONE - above } else { above }
}

/// A seed shadow as a table: the share of seeds falling beyond each
/// distance, in millionths, by steps of a [`STEPS`]th of the distance half
/// of them reach, up to where 1 % is left (a lognormal law set by its
/// half and its 99 %).
#[derive(Debug, Clone)]
struct Shadow {
    /// The share beyond step `i`; the last is where 1 % is left.
    beyond: Vec<u32>,
}

impl Shadow {
    /// The shadow of half `half` and 99 % `most` (any unit, the same).
    fn new(half: u32, most: u32) -> Self {
        let ratio = log2((u64::from(most) << 16) / u64::from(half)).max(1);
        let last = STEPS * u64::from(most) / u64::from(half);
        let beyond = (0..=last)
            .map(|i| {
                if i == 0 {
                    return ONE as u32;
                }
                tail(Z99 * log2((i << 16) / STEPS) / ratio) as u32
            })
            .collect();
        Self { beyond }
    }

    /// The share left at `distance` from the middle of a shadow whose
    /// half falls at `radius` (both above 0, the same unit), in
    /// millionths.
    fn at(&self, distance: u64, radius: u64) -> u64 {
        let t = distance * STEPS * 256 / radius;
        let (i, part) = ((t >> 8) as usize, t & 0xff);
        if i + 1 >= self.beyond.len() {
            return 0;
        }
        let (here, next) = (u64::from(self.beyond[i]), u64::from(self.beyond[i + 1]));
        here - (here - next) * part / 256
    }

    /// The distance beyond which the share `share` (millionths) falls,
    /// for a half at `half`: a draw of the law from a uniform one. The
    /// last hundredth falls where 99 % does, never beyond.
    fn reach(&self, share: u64, half: u64) -> u64 {
        let last = self.beyond.len() - 1;
        let i = self.beyond.partition_point(|b| u64::from(*b) >= share);
        if i > last {
            return half * last as u64 / STEPS;
        }
        // Between step i - 1 (at or above the share) and step i (below).
        let (above, below) = (u64::from(self.beyond[i - 1]), u64::from(self.beyond[i]));
        let part = (above - share) * 256 / (above - below).max(1);
        half * ((i as u64 - 1) * 256 + part) / (STEPS * 256)
    }
}

/// The ground a patch of `kind` covers, in mm²: its group's disc.
fn patch_mm2(kind: &Kind) -> u64 {
    let radius = match kind.grouping {
        Grouping::Single => 0,
        Grouping::Clump(r) | Grouping::Carpet(r) | Grouping::Ring(r) => millimetres(r),
    };
    355 * radius * radius / 113
}

/// A length of the content, in metres, as millimetres.
#[allow(
    clippy::float_arithmetic,
    reason = "one multiplication, the same result on every machine; the content gives lengths in metres"
)]
fn millimetres(metres: f32) -> u64 {
    (metres * 1000.0) as u64
}

/// How a kind is placed.
enum Way {
    /// As before the recipe (D37's stands).
    Before,
    /// The content's chance on every tile of its niche.
    Scattered,
    /// In hearts: its seed shadow, and the share of its ground it holds,
    /// in millionths.
    Hearts(Shadow, u64),
}

/// How `kind` is placed, from its sheet.
fn way(kind: &Kind) -> Way {
    let Some(spread) = kind.spread else {
        return Way::Before;
    };
    if matches!(kind.family, Family::Tree | Family::Mushroom)
        || kind.on == GrowsOn::Trunk
        || kind.per_thousand == 0
    {
        return Way::Before;
    }
    if spread.step_mm == 0 {
        // It does not gain ground on the spot: sown from afar, or not at
        // all (no long jump known).
        return if spread.jump_m.is_some() {
            Way::Scattered
        } else {
            Way::Before
        };
    }
    let edge = || Shadow::new(spread.shadow_mm.0, spread.shadow_mm.1);
    // What its patches cover of its niche in the content (a single plant
    // holds its tile).
    let share = u64::from(kind.per_thousand) * patch_mm2(kind).max(1_000_000) / 1000;
    if share >= ONE {
        // Its patches already cover its niche: a plant has its whole
        // ground for share (the reed); a shrub is placed as before.
        return if kind.family == Family::Shrub || kind.on != GrowsOn::Ground {
            Way::Before
        } else {
            Way::Hearts(edge(), ONE)
        };
    }
    let outruns = spread.jump_m.is_some_and(|(_, most)| {
        u64::from(spread.step_mm) * OUTRUN_YEARS >= u64::from(most) * 1000
    });
    if outruns {
        return Way::Before;
    }
    Way::Hearts(edge(), share)
}

/// A kind that comes in hearts.
#[derive(Debug, Clone)]
struct Pays {
    /// A heart's median radius, in millimetres.
    radius_mm: u64,
    /// Side of its grid, in millimetres: a cell as wide as the mean
    /// heart's disc.
    cell_mm: i64,
    /// Its seed shadow, and where half of its seeds fall, in millimetres.
    edge: Shadow,
    half_mm: u64,
    /// Its weight on its ground, in millionths, before the niche's fit.
    weight: u64,
    /// Patches a tile at the content's cap, in millionths.
    core: u64,
    /// Side of its front's noise, in tiles.
    front: u32,
    /// Its layer of the ground.
    layer: usize,
    /// Whether its layer is full (a plant's: dense hearts with a halo on
    /// ground rich or poor; a shrub's is not, its hearts plain discs
    /// with an irregular front).
    full: bool,
    /// How far a heart may hold, in thousandths of its radius.
    far: u64,
    /// On a full layer: patches a tile in a heart, in millionths; the
    /// widest heart, in millimetres.
    heart_core: u64,
    widest_mm: u64,
}

/// The recipe of a content's flora.
#[derive(Debug)]
pub(super) struct Recipe {
    pays: Vec<Option<Pays>>,
    scattered: Vec<bool>,
    layers: usize,
}

/// A heart at a tile.
#[derive(Debug, Clone, Copy)]
struct Slot {
    /// How far the tile lies from it, in thousandths of its radius there.
    far: u32,
    /// Its kind.
    kind: u16,
    /// On a full layer: how thick it stands there, in thousandths of its
    /// cap; else its radius there, in millimetres.
    size: u32,
}

const NO_HEART: Slot = Slot {
    far: u32::MAX,
    kind: u16::MAX,
    size: 0,
};

/// What the recipe makes of a window of tiles: per tile and layer, the
/// heart that holds it and the nearest heart of another kind.
#[derive(Debug)]
pub(super) struct Held {
    layers: usize,
    slots: Vec<[Slot; 2]>,
    /// Per tile then kind: the chance left by the halo of the kind's
    /// nearest heart, in millionths.
    halos: Vec<u32>,
}

/// How a kind stands on a tile ([`Recipe::shares`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stand {
    /// Outside any heart of its layer: its share of the tile.
    Mix,
    /// In a heart of its own.
    Heart,
    /// In a heart of another kind of its layer: barred.
    Barred,
}

impl Recipe {
    /// The recipe of the flora `kinds`.
    pub(super) fn new(kinds: &[Kind]) -> Self {
        let mut layer_of: Vec<(Family, bool)> = Vec::new();
        let mut pays = Vec::new();
        let mut scattered = Vec::new();
        for kind in kinds {
            let way = way(kind);
            scattered.push(matches!(way, Way::Scattered));
            let (Way::Hearts(edge, share), Some(spread)) = (way, kind.spread) else {
                pays.push(None);
                continue;
            };
            let band = kind
                .habitats
                .iter()
                .all(|(place, weight)| *weight == 0 || BANDS.contains(&place.as_str()));
            let at = (kind.family, band);
            let layer = layer_of.iter().position(|l| *l == at).unwrap_or_else(|| {
                layer_of.push(at);
                layer_of.len() - 1
            });
            // The plants' layers are full: the kinds of a layer split all
            // the ground they can live on. A shrub holds the content's
            // own share of its ground, the rest of the shrubs' layer
            // staying open (full, it would be a thicket over the whole
            // meadow).
            let full = kind.family != Family::Shrub;
            let radius_mm = spread.pays_mm.map_or_else(
                || (u64::from(spread.step_mm) * PAYS_A_STEP).max(LEAST_PAYS_MM),
                u64::from,
            );
            // Alone on a layer that is not full, hearts overlap by
            // chance: to hold a share s, their grounds sum to -ln(1 - s).
            let weight = if full {
                share
            } else {
                let depth = (-log2(65_536 - share * 65_536 / ONE)).max(0) as u64 * LN2 / 65_536;
                depth * ONE / 65_536
            };
            // Patches a tile for a density: a patch keeps its count,
            // within the disc of its square (355 / 452) and thinned to
            // its rim (7 / 10).
            let count = u64::from(super::patch_count(kind));
            let carpet = matches!(kind.grouping, Grouping::Carpet(_));
            let a_tile =
                |per_1000_m2: u64| (per_1000_m2 * 4520 * 1000 / (count * 355 * 7)).min(ONE);
            let core = a_tile(if carpet {
                super::CARPET_PER_1000_M2
            } else {
                super::CLUMP_PER_1000_M2
            });
            let heart_core = a_tile(if carpet {
                HEART_CARPET_PER_1000_M2
            } else {
                HEART_CLUMP_PER_1000_M2
            });
            let widest_mm = radius_mm * WIDEST_HEART;
            // The ground of a heart, on average, against the median's
            // disc: the sizes' law read at 64 even draws.
            let ground = if full {
                (0..64_u64)
                    .map(|i| {
                        let r = edge
                            .reach((2 * i + 1) * ONE / 128, radius_mm)
                            .min(widest_mm);
                        r * r
                    })
                    .sum::<u64>()
                    / 64
            } else {
                radius_mm * radius_mm
            };
            pays.push(Some(Pays {
                radius_mm,
                cell_mm: (355 * ground / 113).isqrt().max(1000) as i64,
                edge,
                half_mm: u64::from(spread.shadow_mm.0),
                weight,
                core,
                front: (radius_mm / 1000).clamp(3, 24) as u32,
                layer,
                full,
                far: if full { HALO } else { 1000 },
                heart_core,
                widest_mm,
            }));
        }
        assert!(layer_of.len() <= MOST_LAYERS, "few layers of the ground");
        Self {
            pays,
            scattered,
            layers: layer_of.len().max(1),
        }
    }

    /// Whether kind `k` comes in hearts.
    pub(super) fn holds(&self, k: usize) -> bool {
        self.pays[k].is_some()
    }

    /// Whether kind `k` is scattered.
    pub(super) fn scattered(&self, k: usize) -> bool {
        self.scattered[k]
    }

    /// The chance, in millionths, that a patch of kind `k` starts on a
    /// tile of which it holds `share` (millionths), standing there as
    /// `stand` says.
    pub(super) fn chance(&self, k: usize, share: u64, stand: Stand) -> u64 {
        let Some(pays) = &self.pays[k] else { return 0 };
        match stand {
            // As thick as the heart's cap says there.
            Stand::Heart if pays.full => pays.heart_core * share / ONE,
            Stand::Barred if pays.full => 0,
            // Its share of the tile, a patch of the content's cap.
            _ => share * pays.core / ONE,
        }
    }

    /// Who holds each tile of the window `wide` tiles a side whose first
    /// tile is the world's `first`, for `seed`; `fits` giving, tile by
    /// tile (row by row) then kind by kind, how well the kind grows
    /// there, in thousandths; `rich`, tile by tile, how rich the ground
    /// is, in thousandths.
    #[allow(
        clippy::too_many_lines,
        reason = "one reading of a heart, top to bottom"
    )]
    pub(super) fn held(
        &self,
        seed: u64,
        first: (i32, i32),
        wide: i32,
        fits: &[u16],
        rich: &[u16],
    ) -> Held {
        let kinds = self.pays.len();
        let tiles = (wide * wide) as usize;
        // What the kinds of each layer weigh together on each tile.
        let mut sums = vec![0_u64; tiles * self.layers];
        for (k, pays) in self.pays.iter().enumerate() {
            let Some(pays) = pays else { continue };
            for tile in 0..tiles {
                let fit = u64::from(fits[tile * kinds + k]);
                if fit > 0 {
                    sums[tile * self.layers + pays.layer] += pays.weight * fit / 1000;
                }
            }
        }
        let mut slots = vec![[NO_HEART; 2]; tiles * self.layers];
        let mut halos = vec![0_u32; tiles * kinds];
        let (x0, y0) = (i64::from(first.0) * 1000, i64::from(first.1) * 1000);
        let span = i64::from(wide) * 1000;
        let last = (first.0 + wide - 1, first.1 + wide - 1);
        for (k, pays) in self.pays.iter().enumerate() {
            let Some(pays) = pays else { continue };
            // Its part of a tile's ground, in millionths: against the
            // others' on a full layer, its own otherwise (against all
            // when they would hold more than the ground).
            let part = |tile: usize| {
                let fit = u64::from(fits[tile * kinds + k]);
                if fit == 0 {
                    return 0;
                }
                let sum = sums[tile * self.layers + pays.layer];
                let against = if pays.full { sum } else { sum.max(ONE) };
                let part = pays.weight * fit / 1000 * ONE / against.max(1);
                // Poor ground carries fewer hearts.
                if pays.full {
                    part * u64::from(rich[tile]) / 1000
                } else {
                    part
                }
            };
            let most = (0..tiles).map(part).max().unwrap_or(0);
            if most == 0 {
                continue;
            }
            let front = NoiseArea::new(seed ^ hash(&[RECIPE, k as u64]), pays.front, first, last);
            let ragged: OnceCell<[NoiseArea; 2]> = OnceCell::new();
            // The widest a heart of the kind may reach, lobes and rim
            // at their most (1.5 × 1.2).
            let widest = if pays.full {
                pays.widest_mm * 18 / 10
            } else {
                pays.radius_mm * (FRONT_LEAST + FRONT_SPAN) / 1000
            };
            let widest_reach = (widest * pays.far / 1000) as i64;
            let cells = |lo: i64, hi: i64| {
                (lo - widest_reach).div_euclid(pays.cell_mm)
                    ..=(hi + widest_reach).div_euclid(pays.cell_mm)
            };
            for cy in cells(y0, y0 + span) {
                for cx in cells(x0, x0 + span) {
                    let drawn = hash(&[
                        seed,
                        purpose::FLORA_HEART,
                        RECIPE,
                        k as u64,
                        key(cx),
                        key(cy),
                    ]);
                    // A heart counts where its draw falls within its
                    // kind's part of the ground.
                    let level = 1 + drawn % ONE;
                    if level > most {
                        continue;
                    }
                    // A heart's size: drawn along its kind's seed shadow
                    // stretched to the median radius.
                    let (heart_mm, reach) = if pays.full {
                        let heart_mm = pays
                            .edge
                            .reach(1 + hash(&[drawn, 3]) % ONE, pays.radius_mm)
                            .clamp(1000, pays.widest_mm);
                        (heart_mm, (heart_mm * 18 / 10 * pays.far / 1000) as i64)
                    } else {
                        (pays.radius_mm, widest_reach)
                    };
                    let hx = cx * pays.cell_mm + (hash(&[drawn, 1]) % pays.cell_mm as u64) as i64;
                    let hy = cy * pays.cell_mm + (hash(&[drawn, 2]) % pays.cell_mm as u64) as i64;
                    if hx + reach < x0 || hx - reach >= x0 + span {
                        continue;
                    }
                    if hy + reach < y0 || hy - reach >= y0 + span {
                        continue;
                    }
                    let tiles_of = |h: i64, o: i64| {
                        ((h - reach - o).div_euclid(1000)).clamp(0, i64::from(wide) - 1)
                            ..=((h + reach - o).div_euclid(1000)).clamp(0, i64::from(wide) - 1)
                    };
                    for ty in tiles_of(hy, y0) {
                        let dy = y0 + ty * 1000 + 500 - hy;
                        for tx in tiles_of(hx, x0) {
                            let dx = x0 + tx * 1000 + 500 - hx;
                            let d2 = (dx * dx + dy * dy) as u64;
                            if d2 > (reach * reach) as u64 {
                                continue;
                            }
                            let tile = (ty * i64::from(wide) + tx) as usize;
                            if level > part(tile) {
                                continue;
                            }
                            let (at_x, at_y) = (first.0 + tx as i32, first.1 + ty as i32);
                            let noise = u64::from(front.at(at_x, at_y));
                            let (radius, size) = if pays.full {
                                let [rim, holes] = ragged.get_or_init(|| {
                                    [(1, RAGGED), (2, HOLES)].map(|(salt, cell)| {
                                        NoiseArea::new(
                                            seed ^ hash(&[RECIPE, k as u64, salt]),
                                            cell,
                                            first,
                                            last,
                                        )
                                    })
                                });
                                let rim = u64::from(rim.at(at_x, at_y));
                                if holes.at(at_x, at_y) > HOLE {
                                    // Grass shows through.
                                    continue;
                                }
                                // Broad lobes, a ragged rim, and smaller
                                // on poorer ground.
                                let radius = heart_mm * (500 + noise) / 1000
                                    * (800 + 400 * rim / 1000)
                                    / 1000
                                    * (u64::from(rich[tile]) * 1000).isqrt()
                                    / 1000;
                                (radius, THIN_HEART + (1000 - THIN_HEART) * rim / 1000)
                            } else {
                                let radius =
                                    heart_mm * (FRONT_LEAST + FRONT_SPAN * noise / 1000) / 1000;
                                (radius, radius)
                            };
                            let d = d2.isqrt();
                            let far = d * 1000 / radius.max(1);
                            if far > pays.far {
                                continue;
                            }
                            if pays.full {
                                if far > 1000 {
                                    // The halo: twice the seed shadow's
                                    // share left at that distance (whole
                                    // at the rim), the nearest heart's.
                                    let left = (2 * pays.edge.at(d, radius.max(1))).min(ONE);
                                    let halo = &mut halos[tile * kinds + k];
                                    *halo = (*halo).max(left as u32);
                                }
                                if far > u64::from(APART) {
                                    continue;
                                }
                            }
                            let new = Slot {
                                far: far as u32,
                                kind: k as u16,
                                size: size as u32,
                            };
                            let [holder, next] = &mut slots[tile * self.layers + pays.layer];
                            if new.far < holder.far {
                                if holder.kind != new.kind {
                                    *next = *holder;
                                }
                                *holder = new;
                            } else if new.kind != holder.kind && new.far < next.far {
                                *next = new;
                            }
                        }
                    }
                }
            }
        }
        Held {
            layers: self.layers,
            slots,
            halos,
        }
    }

    /// The share of the `tile`-th tile of `held` each kind holds, in
    /// millionths, written into `share`, and how it stands there, into
    /// `stand` (the kinds that hold none of it are left as they are:
    /// clear both first).
    pub(super) fn shares(&self, held: &Held, tile: usize, share: &mut [u64], stand: &mut [Stand]) {
        let kinds = self.pays.len();
        let mut hearted = [false; MOST_LAYERS];
        for (layer, [holder, next]) in held.slots[tile * held.layers..(tile + 1) * held.layers]
            .iter()
            .enumerate()
        {
            if holder.kind == u16::MAX {
                continue;
            }
            // How much of the tile a heart leaves at its own end: none
            // where it may hold no further, all from where 99 % of its
            // seeds would still fall inside.
            let own = |slot: &Slot| {
                let pays = self.pays[usize::from(slot.kind)]
                    .as_ref()
                    .expect("a kind of hearts");
                let inside = (pays.far - u64::from(slot.far)) * u64::from(slot.size) / 1000;
                (pays, ONE - pays.edge.at(inside, pays.half_mm))
            };
            let pays = self.pays[usize::from(holder.kind)]
                .as_ref()
                .expect("a kind of hearts");
            if pays.full {
                // A heart is its kind's alone, as thick as its ragged
                // noise says, and never touches another kind's: near
                // one, the ground is left to the thin mix.
                if holder.far <= 1000 && !(next.kind != u16::MAX && next.far <= APART) {
                    share[usize::from(holder.kind)] = u64::from(holder.size) * 1000;
                    stand[usize::from(holder.kind)] = Stand::Heart;
                    hearted[layer] = true;
                }
                continue;
            }
            let (_, mut mine) = own(holder);
            if next.kind != u16::MAX {
                // The neighbour comes in along its seed shadow: half and
                // half on the line between the two.
                let (theirs, their_own) = own(next);
                let (a, b) = (u64::from(holder.size), u64::from(next.size));
                let line = u64::from(next.far - holder.far) * a * b / (1000 * (a + b).max(1));
                let coming = theirs.edge.at(line, theirs.half_mm) / 2 * their_own / ONE;
                mine = mine * (ONE - coming) / ONE;
                share[usize::from(next.kind)] += coming;
            }
            share[usize::from(holder.kind)] += mine;
        }
        // Outside the hearts, the halos of a layer's kinds run into one
        // another: each its own chance, all brought back to the whole
        // tile where they would hold more. In a heart, the other kinds
        // of the layer are barred.
        let halos = &held.halos[tile * kinds..(tile + 1) * kinds];
        let mut sums = [0_u64; MOST_LAYERS];
        for (k, pays) in self.pays.iter().enumerate() {
            let Some(pays) = pays else { continue };
            if !pays.full || stand[k] == Stand::Heart {
                continue;
            }
            if hearted[pays.layer] {
                stand[k] = Stand::Barred;
            } else {
                sums[pays.layer] += u64::from(halos[k]);
            }
        }
        for (k, pays) in self.pays.iter().enumerate() {
            if let Some(pays) = pays
                && pays.full
                && stand[k] == Stand::Mix
            {
                share[k] = u64::from(halos[k]) * ONE / sums[pays.layer].max(ONE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The edge the runs cannot show: a seed shadow is whole at its
    /// middle, one in two where half of the seeds fall, one in a hundred
    /// where 99 % do, and nothing beyond; a draw of it never falls
    /// beyond that end.
    #[test]
    fn a_shadow_is_one_in_two_at_its_half_and_nothing_beyond_its_end() {
        for (half, most) in [(1000, 5000), (100, 1000), (2000, 15_000)] {
            let shadow = Shadow::new(half, most);
            let (half, most) = (u64::from(half), u64::from(most));
            assert_eq!(shadow.at(0, half), ONE);
            let at_half = shadow.at(half, half);
            assert!((495_000..=505_000).contains(&at_half), "{at_half}");
            let at_end = shadow.at(most - 1, half);
            assert!((9_000..=12_000).contains(&at_end), "{at_end}");
            assert_eq!(shadow.at(most, half), 0);
            assert_eq!(shadow.at(10 * most, half), 0);
            // The last draw falls where 99 % does; the middle one at the half.
            assert!(shadow.reach(1, half) <= most);
            assert!(shadow.reach(0, half) <= most);
            let middle = shadow.reach(ONE / 2, half);
            assert!(
                (half * 98 / 100..=half * 102 / 100).contains(&middle),
                "{middle}"
            );
            assert!(shadow.reach(ONE, half) < half / 8);
        }
    }
}
