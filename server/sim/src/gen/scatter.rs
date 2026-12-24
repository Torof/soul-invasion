//! Placing things on the ground, one scheme for all (D39, the lightness
//! audit's placement report): every thing is decided by a cell or a tile
//! in **absolute coordinates**, from a hash of the seed, a purpose and
//! that cell. Nothing is drawn from a stream, nothing looks at what was
//! placed before, nothing needs the whole map: any chunk, built alone and
//! in any order, places the same things, and the cost follows the chunks
//! asked for, never the map's size.
//!
//! Three building blocks:
//!
//! - a **hashed chance per tile** ([`roll`], [`chance`]): salt and pepper,
//!   the ground's natural items;
//! - a **jittered grid** ([`Grid`]): one thing at most per cell, nudged
//!   off the cell's centre; things keep a spacing without any check
//!   between them (the trees);
//! - a **nested cell** ([`Grid::parent`]): a coarse cell that groups the
//!   fine ones, to decide something for all of them at once (an opening
//!   in the woods; later a clump, a scree).
//!
//! Every random choice names its **purpose**, a constant of [`purpose`]:
//! two layers drawing at the same place never draw the same thing, and a
//! new layer never moves an old one.
//!
//! Integers only (D24).

use super::hash;
use crate::map::FinePos;

/// The purposes of world generation's random choices: one constant per
/// kind of choice, all different (`purposes_are_all_different`). Some are
/// older salts, mixed into the seed (`seed ^ salt`) rather than hashed
/// after it; they are listed so that no new purpose takes one, and keep
/// their value so that the worlds they make do not change.
pub(crate) mod purpose {
    /// The trees' grid: whether a cell holds a tree, where, which kind.
    pub(crate) const TREE_CELL: u64 = 0x7ee_ce11;
    /// The trees' openings: a nested cell left empty.
    pub(crate) const TREE_GAP: u64 = 0x7ee_6a95;
    /// Lone and riverside trees, one on their tile.
    pub(crate) const TREE_TILE: u64 = 0x7ee_711e;
    /// A kind of tree's stands (hashed with the kind's index).
    pub(crate) const TREE_STAND: u64 = 0x7ee_57a4;
    /// The big trees' wide grid: whether a cell holds one, where, which.
    pub(crate) const TREE_BIG: u64 = 0x7ee_b196;
    /// The mother trees: where they stand, and their kind.
    pub(crate) const TREE_MOTHER: u64 = 0x7ee_3077;
    /// The trees of the meadows, on their own grid.
    pub(crate) const TREE_MEADOW: u64 = 0x7ee_3ead;
    /// The ground's natural items (an older salt).
    pub(crate) const NATURAL_ITEM: u64 = 0x5eed_17e5;
    /// Whether a natural item taken comes back, a journée (the dead
    /// wood, block 2, lot B1).
    pub(crate) const NATURAL_BACK: u64 = 0x5eed_bac4;
    /// The flora's patches and the plants in them (an older salt).
    pub(crate) const FLORA_PATCH: u64 = 0x9a7c;
    /// The mushrooms on their host's trunk (an older salt).
    pub(crate) const FLORA_TRUNK: u64 = 0xf_107a;
    /// A kind of flora's stands (an older salt, hashed with the kind).
    pub(crate) const FLORA_STAND: u64 = 0x5_7a4d;
    /// The ground's breath, for the flora (an older salt).
    pub(crate) const FLORA_BREATH: u64 = 0xb4ea;
    /// The valley's background wetness (an older salt).
    pub(crate) const WETNESS: u64 = 0x77e7;
    /// The woods' massifs, their detail, their fine grain, their ragged
    /// rims, and the clearings and copses (older salts).
    pub(crate) const WOODS_MASSIF: u64 = 0x00f0_4e57;
    pub(crate) const WOODS_DETAIL: u64 = 0x00de_7a11;
    pub(crate) const WOODS_FINE: u64 = 0x0000_f17e;
    pub(crate) const WOODS_RIM: u64 = 0x001a_99ed;
    /// (No longer drawn since 10 November 2026; kept so no new purpose
    /// takes it.)
    #[cfg_attr(not(test), allow(dead_code, reason = "read by tests and Debug only"))]
    pub(crate) const WOODS_PATCHES: u64 = 0x0a4_7eee;
    /// The rivers' stream (an older salt, added to the seed).
    pub(crate) const RIVERS: u64 = 0x5157;
    /// The woods' round patches, a kind each (10 November 2026: decided
    /// cell by cell).
    pub(crate) const WOODS_CLEARING: u64 = 0x00c1_ea41;
    pub(crate) const WOODS_WOODLET: u64 = 0x00b0_5c07;
    pub(crate) const WOODS_COPSE: u64 = 0x00c0_95e5;
    /// The riparian noise: how thick the woods by the water are, stretch
    /// by stretch (11 November 2026).
    pub(crate) const WOODS_RIPARIAN: u64 = 0x0041_9a41;
    /// The density noise: how close the trees stand, region by region
    /// (11 November 2026).
    pub(crate) const WOODS_DENSITY: u64 = 0x00de_4517;
    /// The rock regions: a coarse cell's site and its rock (13 November
    /// 2026, generator version 2).
    pub(crate) const ROCK_REGION: u64 = 0x0a0c_4e61;
    /// The rock regions' ragged borders, a shift east and one south.
    pub(crate) const ROCK_BORDER_X: u64 = 0x0a0c_b0d1;
    pub(crate) const ROCK_BORDER_Y: u64 = 0x0a0c_b0d2;
    /// The atlas (`sim::plan`, 13 November 2026, outside the game): the
    /// continent's outline and its warp, the strokes drawn from the seed,
    /// the uplift's broad swell and a range's peaks and cols, the first
    /// ground's roughness, the three covers of rock, the latitude, and the
    /// region's site, detail, river nodes, meanders and ragged borders.
    pub(crate) const PLAN_LAND: u64 = 0x91a7_1a4d;
    pub(crate) const PLAN_WARP_X: u64 = 0x91a7_3a01;
    pub(crate) const PLAN_WARP_Y: u64 = 0x91a7_3a02;
    pub(crate) const PLAN_STROKES: u64 = 0x91a7_5743;
    pub(crate) const PLAN_SWELL: u64 = 0x91a7_5e11;
    pub(crate) const PLAN_PEAKS: u64 = 0x91a7_9eac;
    pub(crate) const PLAN_ROUGH: u64 = 0x91a7_4096;
    pub(crate) const PLAN_CHALK: u64 = 0x91a7_c4a1;
    pub(crate) const PLAN_LIMESTONE: u64 = 0x91a7_1153;
    pub(crate) const PLAN_SANDSTONE: u64 = 0x91a7_5a4d;
    pub(crate) const PLAN_LATITUDE: u64 = 0x91a7_1a71;
    pub(crate) const PLAN_SITE: u64 = 0x91a7_5173;
    pub(crate) const PLAN_DETAIL: u64 = 0x91a7_de7a;
    pub(crate) const PLAN_NODE: u64 = 0x91a7_40de;
    pub(crate) const PLAN_MEANDER: u64 = 0x91a7_3ea4;
    pub(crate) const PLAN_BORDER: u64 = 0x91a7_b04d;
    /// The relief look test (`sim::plan::window`, generator version 3):
    /// the small hills on a tile, a brook's bend in its cell, the ragged
    /// border between the forest and the open.
    pub(crate) const PLAN_HILLS: u64 = 0x91a7_4111;
    pub(crate) const PLAN_BROOK: u64 = 0x91a7_b400;
    pub(crate) const PLAN_EDGE: u64 = 0x91a7_ed9e;
    /// The natural river of the window (15 November 2026): the course's
    /// detail below the region's cell, and the stream each cell's banks
    /// walk from.
    pub(crate) const PLAN_FINE: u64 = 0x91a7_f14e;
    pub(crate) const PLAN_BANK: u64 = 0x91a7_ba4b;
    /// The atlas's tuning (13 November 2026): the folds that bring each
    /// rock up in patches, the small lakes the land keeps and the size a
    /// lake drains down to, the winds and the sea currents, the warmth's
    /// anomalies, the ragged borders between biomes, and how wide a river's
    /// widest riffle spreads in a cell.
    pub(crate) const PLAN_FOLDS: u64 = 0x91a7_f01d;
    pub(crate) const PLAN_LAKES: u64 = 0x91a7_1a6e;
    pub(crate) const PLAN_WIND: u64 = 0x91a7_3141;
    pub(crate) const PLAN_CURRENT: u64 = 0x91a7_c0c0;
    pub(crate) const PLAN_WARMTH: u64 = 0x91a7_3a73;
    pub(crate) const PLAN_ECOTONE: u64 = 0x91a7_ec07;
    pub(crate) const PLAN_REACH: u64 = 0x91a7_4eac;
    /// A map made from a recipe (`plan::recipe`): its ground's noise, its
    /// shapes' wandering borders, its woods' patches.
    pub(crate) const PLAN_RECIPE: u64 = 0x91a7_4ec1;

    /// The life rule's draws (lot 3 C, D49), not generation but salted
    /// apart from it: the hour of a body's daily draw, a woman's
    /// conception at a season's start, a newborn's sex, a mother's death
    /// in childbirth, a body's death of illness or old age.
    pub(crate) const LIFE_HOUR: u64 = 0x11fe_4042;
    /// The run's seed mixed into the map's for the life rule's draws
    /// (`World::set_life_seed`), so runs on one land live apart.
    pub(crate) const LIFE_SEED: u64 = 0x11fe_5eed;
    /// A body's innate strength of desire (`crate::desire`), salted
    /// apart from the life rule's draws.
    pub(crate) const DESIRE_STRENGTH: u64 = 0x11fe_de51;
    /// See `LIFE_HOUR`.
    pub(crate) const LIFE_CONCEIVE: u64 = 0x11fe_c04c;
    /// See `LIFE_HOUR`.
    pub(crate) const LIFE_SEX: u64 = 0x11fe_5e35;
    /// See `LIFE_HOUR`.
    pub(crate) const LIFE_CHILDBIRTH: u64 = 0x11fe_b147;
    /// See `LIFE_HOUR`.
    pub(crate) const LIFE_DEATH: u64 = 0x11fe_dea7;
    /// Illness as episodes (D49, amended 26 November 2026), salted apart
    /// from the life rule's draws: whether a body falls ill today, and
    /// whether an episode ending kills it.
    pub(crate) const ILLNESS_FALL: u64 = 0x11fe_1111;
    /// See `ILLNESS_FALL`.
    pub(crate) const ILLNESS_DEATH: u64 = 0x11fe_1dea;
    /// See `ILLNESS_FALL`: the journées from catching to the signs (D68).
    pub(crate) const ILLNESS_INCUBATION: u64 = 0x11fe_1bca;
    /// A sleeper woken by a neighbour lying down or getting up (D70).
    pub(crate) const WOKEN_BY_NEIGHBOUR: u64 = 0x11fe_ab1e;
    /// The names (D72): a tribe's habit of side at its founding, a
    /// founder's names, a newborn's name made of its family's syllables.
    pub(crate) const NAME_SIDE: u64 = 0x0d72_51de;
    /// See `NAME_SIDE`.
    pub(crate) const NAME_FOUNDER: u64 = 0x0d72_f0de;
    /// See `NAME_SIDE`.
    pub(crate) const NAME_MINT: u64 = 0x0d72_3147;
    /// See `NAME_SIDE`: which grandparent a newborn is named after.
    pub(crate) const NAME_PICK: u64 = 0x0d72_91c4;

    /// The brains' trials (D50), salted apart too: a body's will at
    /// adoption, whether it starts a trial today, which way it moves and
    /// which way round, whether it copies a camp-mate tonight, which way,
    /// and whether the copy loses a step.
    pub(crate) const TRIAL_WILL: u64 = 0x0d50_3111;
    /// See `TRIAL_WILL`.
    pub(crate) const TRIAL_TRY: u64 = 0x0d50_7e57;
    /// See `TRIAL_WILL`.
    pub(crate) const TRIAL_WAY: u64 = 0x0d50_3a7a;
    /// See `TRIAL_WILL`: whether a body with nothing wrong tries all the
    /// same today (D50, amended 24 November 2026).
    pub(crate) const TRIAL_CALM: u64 = 0x0d50_ca1f;
    /// See `TRIAL_WILL`.
    pub(crate) const TRIAL_COPY: u64 = 0x0d50_c0b1;
    /// See `TRIAL_WILL`. Since D55 only the control without the fire draws
    /// the way copied (the fire copies the way heard).
    pub(crate) const TRIAL_COPY_WAY: u64 = 0x0d50_c0b2;

    /// A body's reserve toward the word at birth (decision lot 3b, 20
    /// December 2026): from the seed and its id, never inherited. (Before,
    /// `FIRE_CREDIT`, the die of a credit, gone with lot 3b.)
    pub(crate) const WORD_RESERVE: u64 = 0x1220_3b0d;
    /// Which tale a listener catches at a fire among tales of equal credit
    /// and equal freshness (decision lot 3b): chance, from the seed, the
    /// listener, the teller, what the tale says and the journée.
    pub(crate) const FIRE_CAUGHT: u64 = 0x1220_ca07;
    /// A body's tolerance of the unknown at birth (decision lot 3c, 21
    /// December 2026): from the seed and its id, never inherited.
    pub(crate) const UNKNOWN_TOLERANCE: u64 = 0x1221_70e1;
    /// The rank a body draws in its belief of a place (decision lot 3c):
    /// from the seed, the body, the place and what it knows of it.
    pub(crate) const BELIEF_DRAW: u64 = 0x1221_b0d7;

    /// The evening's decisions (D56): whether a present goes looking
    /// tomorrow, and which way when two are as little known.
    pub(crate) const FIRE_LOOK: u64 = 0x0d56_100c;

    /// A body's innate sociability (D53, amended 24 November 2026): drawn
    /// from the seed and its id at adoption, never inherited.
    pub(crate) const SOCIABILITY: u64 = 0x0d53_c0a9;
    /// A body's innate care for the young's coming days (D58): drawn even
    /// from the content's range, from the run's seed and its id, never
    /// inherited, fixed for life.
    pub(crate) const HEARTH_CARE: u64 = 0x0d58_ca4e;
    /// A body's innate attachment (D69, the children's lot, 3 December
    /// 2026): drawn even from the content's range, from the run's seed and
    /// its id, never inherited, fixed for life.
    pub(crate) const ATTACHMENT: u64 = 0x0d68_a77a;
    /// A body's innate pair bond (D70, amended 4 December 2026): drawn
    /// skewed from the content's table, from the run's seed and its id,
    /// never inherited, fixed for life.
    pub(crate) const BOND: u64 = 0x0d70_b04d;
    /// A body's patience at birth (decision lot 2, 19 December 2026): its
    /// own part, beside the Willpower's lean, from the seed and its id.
    pub(crate) const PATIENCE: u64 = 0x1219_9a71;
    /// A body's fear of losing at birth (decision lot 2): from the seed and
    /// its id, never inherited.
    pub(crate) const LOSS_FEAR: u64 = 0x1219_1055;
    /// Whether a night apart from its spouse is felt as missing it (D70,
    /// amended 4 December 2026): from the run's seed, its id and the
    /// journée, at the chance of its innate bond.
    pub(crate) const BOND_NIGHT: u64 = 0x0d70_b0a1;

    /// The hands (D57): the gesture a body in a trial of its hands tries,
    /// and the thing it tries it on.
    pub(crate) const HANDS_GESTURE: u64 = 0x0d57_9e57;
    /// See `HANDS_GESTURE`.
    pub(crate) const HANDS_THING: u64 = 0x0d57_7419;
    /// The extra chance to try a deed heard (D57, 25 November 2026).
    pub(crate) const HANDS_HEARD: u64 = 0x0d57_4ea2;
    /// The chance to begin a trial of the hands where a problem was just
    /// lived (D50, amended 26 November 2026).
    pub(crate) const PROBLEM_TRY: u64 = 0x0d50_9b1e;

    /// Learning causes (D59): whether a body marked notices that its
    /// problem comes back, and which suspects it keeps among more.
    pub(crate) const LEARN_NOTICE: u64 = 0x0d59_0071;
    /// See `LEARN_NOTICE`.
    pub(crate) const LEARN_SUSPECT: u64 = 0x0d59_5005;
    /// The starting memory (1 December 2026): the strength each founder
    /// holds a starting belief with.
    pub(crate) const LEARN_START: u64 = 0x0d59_57a7;
    /// The starting memory of lengths (2 December 2026): how far off the
    /// truth each founder remembers the light, the night and each kind's
    /// season.
    pub(crate) const LEARN_LENGTH: u64 = 0x0d59_1e9a;
    /// The founders' waters (O66, 3 December 2026): whether each founder
    /// remembers a drinking place around its camp, and the journée it
    /// last drank there.
    pub(crate) const LEARN_WATER: u64 = 0x0d66_3a7e;

    /// What its effort costs, as a body believes it at birth (K13, 3
    /// December 2026): each of its three beliefs' innate factor.
    pub(crate) const LEARN_EFFORT: u64 = 0x0d13_eff0;
    /// The absences a founder remembers (7 December 2026): the factor
    /// each of its counts is drawn with.
    pub(crate) const SEARCH_START: u64 = 0x0d07_ab5e;

    /// A tree's own share of its kind's girth (D57, amended 27 November
    /// 2026), by where it stands.
    pub(crate) const TRUNK: u64 = 0x0d57_7a0c;

    /// A beast at night (5 December 2026, the placeholder of the real
    /// animals): whether a body asleep out of its camp is killed this hour.
    pub(crate) const BEAST_NIGHT: u64 = 0x0b3a_5711;

    /// Every purpose, to check that they differ.
    #[cfg(test)]
    pub(crate) const ALL: [u64; 97] = [
        PATIENCE,
        LOSS_FEAR,
        BEAST_NIGHT,
        LIFE_SEED,
        TREE_CELL,
        TREE_GAP,
        TREE_TILE,
        TREE_STAND,
        TREE_BIG,
        TREE_MOTHER,
        TREE_MEADOW,
        NATURAL_ITEM,
        NATURAL_BACK,
        FLORA_PATCH,
        FLORA_TRUNK,
        FLORA_STAND,
        FLORA_BREATH,
        WETNESS,
        WOODS_MASSIF,
        WOODS_DETAIL,
        WOODS_FINE,
        WOODS_RIM,
        WOODS_PATCHES,
        RIVERS,
        WOODS_CLEARING,
        WOODS_WOODLET,
        WOODS_COPSE,
        WOODS_RIPARIAN,
        WOODS_DENSITY,
        ROCK_REGION,
        ROCK_BORDER_X,
        ROCK_BORDER_Y,
        PLAN_LAND,
        PLAN_WARP_X,
        PLAN_WARP_Y,
        PLAN_STROKES,
        PLAN_SWELL,
        PLAN_PEAKS,
        PLAN_ROUGH,
        PLAN_CHALK,
        PLAN_LIMESTONE,
        PLAN_SANDSTONE,
        PLAN_LATITUDE,
        PLAN_SITE,
        PLAN_DETAIL,
        PLAN_NODE,
        PLAN_MEANDER,
        PLAN_BORDER,
        PLAN_HILLS,
        PLAN_BROOK,
        PLAN_EDGE,
        PLAN_FINE,
        PLAN_BANK,
        PLAN_FOLDS,
        PLAN_LAKES,
        PLAN_WIND,
        PLAN_CURRENT,
        PLAN_WARMTH,
        PLAN_ECOTONE,
        PLAN_REACH,
        PLAN_RECIPE,
        LIFE_HOUR,
        LIFE_CONCEIVE,
        LIFE_SEX,
        LIFE_CHILDBIRTH,
        LIFE_DEATH,
        NAME_SIDE,
        NAME_FOUNDER,
        NAME_MINT,
        NAME_PICK,
        TRIAL_WILL,
        TRIAL_TRY,
        TRIAL_WAY,
        TRIAL_CALM,
        TRIAL_COPY,
        TRIAL_COPY_WAY,
        WORD_RESERVE,
        FIRE_CAUGHT,
        UNKNOWN_TOLERANCE,
        BELIEF_DRAW,
        FIRE_LOOK,
        SOCIABILITY,
        ATTACHMENT,
        BOND,
        BOND_NIGHT,
        HANDS_GESTURE,
        HANDS_THING,
        TRUNK,
        HANDS_HEARD,
        PROBLEM_TRY,
        LEARN_NOTICE,
        LEARN_SUSPECT,
        LEARN_START,
        LEARN_LENGTH,
        LEARN_WATER,
        LEARN_EFFORT,
        SEARCH_START,
    ];
}

/// Most keys a roll takes after the seed and the purpose.
const MOST_KEYS: usize = 6;

/// A random number fixed by the seed, a purpose and a few keys (a cell, a
/// tile, an index): `hash(seed, purpose, keys...)`.
pub(crate) fn roll(seed: u64, purpose: u64, keys: &[u64]) -> u64 {
    assert!(
        keys.len() <= MOST_KEYS,
        "a roll takes at most {MOST_KEYS} keys"
    );
    let mut values = [0_u64; MOST_KEYS + 2];
    values[0] = seed;
    values[1] = purpose;
    values[2..2 + keys.len()].copy_from_slice(keys);
    hash(&values[..2 + keys.len()])
}

/// A chance of `per_mille` thousandths, fixed by the seed, a purpose and
/// a few keys: the same answer every time it is asked.
pub(crate) fn chance(per_mille: u32, seed: u64, purpose: u64, keys: &[u64]) -> bool {
    roll(seed, purpose, keys) % 1000 < u64::from(per_mille)
}

/// A number in `-range..=range`, from a roll.
pub(crate) fn offset(roll: u64, range: i32) -> i32 {
    let span = u64::from(range.unsigned_abs()) * 2 + 1;
    i32::try_from(roll % span).expect("within the range") - range
}

/// The index drawn among `weights` by `roll`, each with a chance in
/// proportion to its weight; `None` when every weight is zero.
pub(crate) fn weighted(weights: &[u64], roll: u64) -> Option<usize> {
    let total: u64 = weights.iter().sum();
    if total == 0 {
        return None;
    }
    let mut left = roll % total;
    weights.iter().position(|w| {
        if left < *w {
            true
        } else {
            left -= w;
            false
        }
    })
}

/// A coordinate as a hash key (two's complement: negative cells are keys
/// like any other).
#[allow(
    clippy::cast_sign_loss,
    reason = "values checked non-negative by the surrounding rule"
)]
pub(crate) const fn key(v: i64) -> u64 {
    v as u64
}

/// A jittered grid on the ground, in millimetres from the grid's origin:
/// cells of `cell` a side, each holding one point at most, nudged up to
/// `jitter` off its cell's centre on each axis. With `offset_rows`, every
/// other row is shifted by half a cell, like the bricks of a wall: the
/// points pack more evenly and show no straight rows along the
/// diagonals, which the isometric view turns into the screen's lines.
/// Two points stand at least `cell - 2 × jitter` apart.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Grid {
    /// Side of a cell, in millimetres.
    pub(crate) cell: i32,
    /// Farthest a point stands from its cell's centre, on each axis, in
    /// millimetres: under half a cell.
    pub(crate) jitter: i32,
    /// Odd rows shifted by half a cell.
    pub(crate) offset_rows: bool,
}

/// Where a map lies on its world: its tile (0, 0) in the world's tiles.
/// Everything drawn from the seed and a position (the woods' noises and
/// round patches, the trees' grids, the plants, the rocks, the hills) is
/// keyed on the world's position, not the map's, so the same ground
/// drawn through two maps holds the same things and two windows of the
/// continent differ (D39; the windows all held the same woods before
/// 15 November 2026). The valley's frame is the origin: its draws are
/// what they were.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Frame {
    x: i32,
    y: i32,
}

impl Frame {
    /// The frame of a map that is its own world: the valley's.
    pub(crate) const ORIGIN: Self = Self { x: 0, y: 0 };

    /// The frame of a map whose tile (0, 0) is the world's tile `at`.
    pub(crate) const fn at((x, y): (i32, i32)) -> Self {
        Self { x, y }
    }

    /// The world's tile under the map's tile `(x, y)`.
    pub(crate) const fn tile(self, x: i32, y: i32) -> (i32, i32) {
        (x + self.x, y + self.y)
    }

    /// The same, as hash keys.
    pub(crate) fn keys(self, x: i32, y: i32) -> (u64, u64) {
        let (x, y) = self.tile(x, y);
        (key(i64::from(x)), key(i64::from(y)))
    }

    /// The world's millimetres under the map's millimetre `(x, y)`.
    pub(crate) fn mm(self, x: i32, y: i32) -> (i64, i64) {
        (
            i64::from(x) + i64::from(self.x) * 1000,
            i64::from(y) + i64::from(self.y) * 1000,
        )
    }
}

impl Grid {
    /// The point of the world's cell `(cx, cy)` for `seed` and `purpose`,
    /// in the millimetres of the map framed by `frame`.
    pub(crate) fn point(&self, frame: Frame, seed: u64, purpose: u64, cx: i64, cy: i64) -> FinePos {
        debug_assert!(self.jitter * 2 < self.cell, "jitter under half a cell");
        let c = i64::from(self.cell);
        let shift = if self.offset_rows && cy.rem_euclid(2) == 1 {
            c / 2
        } else {
            0
        };
        let nudge = |axis: u64| {
            i64::from(offset(
                roll(seed, purpose, &[key(cx), key(cy), axis]),
                self.jitter,
            ))
        };
        let (ox, oy) = frame.mm(0, 0);
        let x = cx * c + c / 2 + shift + nudge(0) - ox;
        let y = cy * c + c / 2 + nudge(1) - oy;
        FinePos::new(
            i32::try_from(x).expect("on the grid of fine positions"),
            i32::try_from(y).expect("on the grid of fine positions"),
        )
    }

    /// The world's cells whose point may fall in the rectangle from
    /// `(x0, y0)` included to `(x1, y1)` excluded, in the millimetres of
    /// the map framed by `frame`, row by row: a few more than those whose
    /// point does, which the caller keeps by where the point lands.
    pub(crate) fn cells_over(
        &self,
        frame: Frame,
        (x0, y0): (i32, i32),
        (x1, y1): (i32, i32),
    ) -> impl Iterator<Item = (i64, i64)> {
        let c = i64::from(self.cell);
        let (x0, y0) = frame.mm(x0, y0);
        let (x1, y1) = frame.mm(x1, y1);
        // A point lies within its cell, shifted by at most half a cell
        // more: one cell of margin on each side covers it.
        let (cx0, cx1) = (x0.div_euclid(c) - 1, x1.div_euclid(c) + 1);
        let (cy0, cy1) = (y0.div_euclid(c) - 1, y1.div_euclid(c) + 1);
        (cy0..=cy1).flat_map(move |cy| (cx0..=cx1).map(move |cx| (cx, cy)))
    }

    /// The nested cell of `factor` × `factor` cells that cell `(cx, cy)`
    /// belongs to: what is decided for it holds for all of them.
    pub(crate) fn parent(cx: i64, cy: i64, factor: i64) -> (i64, i64) {
        (cx.div_euclid(factor), cy.div_euclid(factor))
    }
}

#[cfg(test)]
mod tests {
    //! Golden values: a change that moves one of them moves every tree.

    use super::{Frame, Grid, chance, offset, purpose, roll, weighted};

    #[test]
    fn purposes_are_all_different() {
        let mut all = purpose::ALL.to_vec();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), purpose::ALL.len());
    }

    #[test]
    fn rolls_are_pinned() {
        assert_eq!(roll(1, purpose::TREE_CELL, &[]), 0x0d42_15e4_84e6_a944);
        assert_eq!(
            roll(1, purpose::TREE_CELL, &[3, 4, 0]),
            0xe444_9316_9c82_5893
        );
        assert_eq!(
            roll(7, purpose::TREE_TILE, &[u64::MAX]),
            0x2204_87bb_2d6c_d595
        );
        // The same as the hash of the whole list.
        assert_eq!(roll(9, 2, &[5, 6]), crate::r#gen::hash(&[9, 2, 5, 6]));
    }

    #[test]
    fn chances_hold_their_share() {
        let hits = (0..10_000_u64)
            .filter(|i| chance(300, 1, purpose::TREE_GAP, &[*i]))
            .count();
        assert!((2_800..3_200).contains(&hits), "{hits}");
        assert!(!chance(0, 1, purpose::TREE_GAP, &[1]));
        assert!(chance(1000, 1, purpose::TREE_GAP, &[1]));
    }

    #[test]
    fn offsets_stay_in_their_range() {
        for r in 0..2_000_u64 {
            let o = offset(roll(1, 2, &[r]), 7);
            assert!((-7..=7).contains(&o));
        }
        assert_eq!(offset(12_345, 0), 0);
    }

    #[test]
    fn weighted_draws_follow_the_weights() {
        assert_eq!(weighted(&[0, 0], 5), None);
        assert_eq!(weighted(&[0, 3, 0], 7), Some(1));
        let mut count = [0; 3];
        for r in 0..9_000_u64 {
            count[weighted(&[1, 2, 6], roll(3, 4, &[r])).expect("some weight")] += 1;
        }
        assert!((800..1_200).contains(&count[0]), "{count:?}");
        assert!((1_700..2_300).contains(&count[1]), "{count:?}");
        assert!((5_600..6_400).contains(&count[2]), "{count:?}");
    }

    #[test]
    fn grid_points_keep_their_spacing_and_their_rows_shift() {
        let grid = Grid {
            cell: 4000,
            jitter: 1400,
            offset_rows: true,
        };
        let mut points = Vec::new();
        for cy in -6..6 {
            for cx in -6..6 {
                let p = grid.point(Frame::ORIGIN, 1, purpose::TREE_CELL, cx, cy);
                // Within its cell, shifted half a cell on odd rows.
                let shift = if cy.rem_euclid(2) == 1 { 2000 } else { 0 };
                let centre = (cx * 4000 + 2000 + shift, cy * 4000 + 2000);
                assert!((i64::from(p.x) - centre.0).abs() <= 1400, "{p:?}");
                assert!((i64::from(p.y) - centre.1).abs() <= 1400, "{p:?}");
                points.push(p);
            }
        }
        for (i, a) in points.iter().enumerate() {
            for b in &points[i + 1..] {
                let (dx, dy) = (i64::from(a.x - b.x), i64::from(a.y - b.y));
                assert!(dx * dx + dy * dy >= 1200 * 1200, "{a:?} {b:?}");
            }
        }
        assert_eq!(
            grid.point(Frame::ORIGIN, 1, purpose::TREE_CELL, 3, -2),
            crate::map::FinePos::new(14_770, -5_258)
        );
    }

    #[test]
    fn the_cells_over_a_rectangle_hold_every_point_in_it() {
        let grid = Grid {
            cell: 4000,
            jitter: 1400,
            offset_rows: true,
        };
        let (lo, hi) = ((32_000, -32_000), (64_000, 0));
        let listed: Vec<_> = grid.cells_over(Frame::ORIGIN, lo, hi).collect();
        for cy in -20..20 {
            for cx in -5..25 {
                let p = grid.point(Frame::ORIGIN, 5, purpose::TREE_CELL, cx, cy);
                if (lo.0..hi.0).contains(&p.x) && (lo.1..hi.1).contains(&p.y) {
                    assert!(listed.contains(&(cx, cy)), "{cx}, {cy}");
                }
            }
        }
    }

    #[test]
    fn nested_cells_group_their_cells() {
        assert_eq!(Grid::parent(0, 0, 3), (0, 0));
        assert_eq!(Grid::parent(2, 5, 3), (0, 1));
        assert_eq!(Grid::parent(-1, -3, 3), (-1, -1));
    }
}
