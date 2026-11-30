//! The plates' history (version 4, the lead's 26 November: « la géologie,
//! c'est des plaques qui bougent »). The plates are what moves, through
//! the whole history; the continents ride on them.
//!
//! 1. **A supercontinent**: one warped cap carrying all the continental
//!    crust, a mosaic (version 13): old cores (cratons) welded by wide
//!    belts of younger, weaker crust.
//! 2. **Plates.** The supercontinent lies on its own plates (a warped,
//!    weighted Voronoi of its crust) and oceanic plates share the rest of
//!    the sphere, up to its rim (version 14): the old ocean around a
//!    supercontinent sinks under it, and a slab hangs all along the rim
//!    from the start. At every step each cell belongs to exactly one plate;
//!    each plate turns about its own Euler pole and carries all its crust,
//!    oceanic and continental, with the crust's record.
//! 3. **Forces, a balance on each plate at each step** (version 6). A
//!    plate's turn comes from the forces on its cells, summed as a
//!    torque: slab pull, the strongest, draws a plate toward every trench
//!    where it sinks, the more the older (heavier) its floor there; the
//!    same slab draws the plate riding over it toward the trench (trench
//!    suction: the pull a plate all continent has); ridges push, a
//!    little; the mantle carries the continents down the slope of its
//!    heat; a collision's front resists. Against them the mantle's drag,
//!    which grows with speed and is stronger under continental keels.
//!    **The mantle's heat** is one layer on the grid: warm under a large
//!    continent (a lid), cold where slabs sink, with the deep mantle's
//!    own provinces; it lingers and spreads. The heat under the
//!    supercontinent is what breaks it (no scripted upwelling), and
//!    plumes rise where it is hottest.
//! 4. **Divergent boundaries** leave gaps: new oceanic crust of age 0
//!    fills them from both sides, so the ocean floor carries symmetric age
//!    stripes.
//! 5. **Convergent boundaries.** Where two plates claim a cell, oceanic
//!    crust sinks and is destroyed: always under a continent, and the
//!    older, denser one under the younger (decided where the trench is
//!    born, version 22, below); the riding edge of an ocean grows an
//!    island arc. Continental crust never sinks: continent
//!    against continent is a collision, a process: the crust run under
//!    piles up, thicker and higher, and its weight pushes back on the two
//!    plates, harder as it thickens (version 15); they slow, and once the
//!    pile holds all the forces press them with they turn as one and are
//!    one plate. No grip on their speed, no count of quiet steps, no
//!    block pushed out sideways. A pile flows out at its base only where
//!    it is very thick, and wears from the top slowly: a range keeps its
//!    root for hundreds of millions of years. A terrane or an arc against
//!    a continent is accreted to its plate.
//!    **A suture holds** (version 19): where a collision has closed, one
//!    crust joins the two plates, and they part again only by tearing
//!    it, under a pull greater than its section holds (the rifts' own
//!    measure, `forces::drive_from`); under less they are one plate. And
//!    the pile's push is read on the speeds the plates really reach, so
//!    it slows two continents and never sends them apart.
//!    **A continent's edge folds above a trench** (version 19): where
//!    the forces other than the trench's own suction push a continent on
//!    its trench faster than the slab's hinge falls back, half of the
//!    advance beyond that shortens its margin, whose crust is piled
//!    behind the edge (`trenches::margins_fold`): a range along an
//!    ocean, as high as its thickened crust floats.
//!    **A trench is a state** (version 14), not only a motion: where a
//!    slab hangs it pulls by its weight however slowly the plates close,
//!    and is lost only where they part. **And a trench is born, for a
//!    cause** (version 17): a passive margin gives way where the plates
//!    push its floor on its continent harder than the margin's section
//!    holds, two steps running; that floor is then a plate of its own
//!    and begins to sink (`trenches::margins_give_way`). A quiet margin
//!    holds however old it is. An ocean that opened can close.
//!    **An edge's kind is read on the edge, not on a cell** (version
//!    21). The normal toward the plate across is read over a stretch of
//!    the edge (`forces::facing`): a cell's own sides know eight
//!    directions, and a straight edge askew through the grid changed
//!    kind from cell to cell (trench, fault, ridge) with them. A trench
//!    moves with the plate that rides over it: its slab is looked for
//!    as far as that plate's edge has gone in a step, not one cell
//!    away. And the riding side of a trench is an arc wherever the
//!    floor across sinks under it, however askew the plates close: a
//!    trench is a state on both its sides. Today's map shows these
//!    kinds, the history's own, and reads none again.
//!    **A trench is an object, a line that remembers** (version 22,
//!    the lead's 29 November: an edge is a consequence that is born,
//!    lives and dies for a named cause, never guessed again at each
//!    step from the plates' motion). [`bounds`] holds the trenches: a
//!    trench is a line of hinges, rigid in the frame of the plate that
//!    rides. Each hinge keeps its two plates and which one sinks,
//!    decided once at its birth by the floor there (ocean under
//!    continent, of two floors the older) and carried since: the old
//!    reading (the plate whose floor is older on the whole sinks, asked
//!    again at each step) is gone. Each hinge keeps its slab: the
//!    length that went down, which pulls the more the longer it hangs,
//!    down to the base of the upper mantle (660 km), and the floor's
//!    age. The pull is counted by km of line, not by cell: a trench
//!    askew through the grid pulls as a straight one. The floor that
//!    passes the line is swallowed there, and the arc is fed on a line
//!    behind the hinge. Subduction is one kind with a polarity: the
//!    side that rides is `Kind::Arc` whatever its crust. **The seam**:
//!    for trenches the lines command and the grid watches (the kind of
//!    a cell beside a hinge is the hinge's word); ridges, faults and
//!    collisions are still read at each step from the plates' motion
//!    (`forces::look`), and that reading never says "trench" any more
//!    (until version 24, when ridges and their faults became objects
//!    too: see below).
//!    **A trench is born and dies for a cause** (version 23). Until
//!    then a trench was born at once wherever two plates closed at 2 mm
//!    a year on a floor that could sink, with nothing to resist. Now an
//!    edge with no trench where the forces press two plates on each
//!    other is a **compressive front**: its floor pushes back as hard
//!    as it takes for them not to close, up to what it holds (the
//!    measure of a rift's tension and of a margin's push,
//!    `Settings::crust_holds`); nothing sinks, and the two plates slow
//!    (`forces::drive_from`). Pressed with more than it holds at two
//!    steps running, it gives way: a trench is born where the plates
//!    close, the older floor sinks, with the slab the push forced down
//!    (`Birth::Front`). A trench runs on along its edge only onto floor
//!    heavy enough to sink. It dies where the floor that comes to its
//!    hinge is too young and thin to carry its slab (a ridge has come
//!    to the trench), where the light crust it drags breaks the slab
//!    off (version 18), where its plates are torn apart, where crust
//!    that cannot sink jams it. **The hinge stands on its line, not on
//!    a side of the grid**: the grid cuts a moving edge otherwise at
//!    each step, and a hinge lives while its edge passes within half a
//!    cell of it along the line; a side of the grid inside a line takes
//!    the slab of the hinge beside it. What is not built yet: a jammed
//!    trench does not jump behind the block that jams it (a docking
//!    still moves the edge to the block's outline, and the hinges are
//!    set again there), and the plates' bookkeeping (`plates`) still
//!    gives parts of plates to their neighbours by size: `TrenchLog`
//!    counts the hinges each of these costs.
//!    **One line for one front, and ridges as objects** (version 24).
//!    A trench is born whole of the front that gives way (forced
//!    convergence piled up per cell to the slab a trench begins with,
//!    and an easier tear at a free end), lengthens only at its tips
//!    where the front beyond gave way, and is never filled in nor run on
//!    for free. A ridge is an object too (`bounds::ridge`): born of the
//!    start's edges, of a rift, or where plates part along an edge and
//!    new floor truly opens; written once from the line it tore along
//!    as a staircase of segments square to the parting and transform
//!    faults along it, which keep their names; it dies when its plates
//!    close across it. New floor is made at its line and belongs to the
//!    plate on its side of the nearest segment (no neighbours' vote,
//!    save where no ridge is near), and carries its segment's name: two
//!    segments' floors meet at a fracture zone. Faults no ridge carries
//!    are still read from the plates' motion.
//!    **Lines are torn, not traced** (version 25, the lead's 29
//!    November: « il faut le régler au début »). Until then the lines
//!    took their shape from the grid's outline of the plates, which the
//!    bookkeeping makes (spare bits filling holes, parts given away by
//!    size, blocks docking along their own outline): a trench born on
//!    the grid's staircase, run on round a plate's corner into a ring,
//!    laid again on an outline that moved; a ridge cut at every tooth
//!    into a maze of short segments. Now a tear runs straight through
//!    the floor that gave way, as a crack does, bending only where its
//!    line strays more than a cell (`bounds::trench::taut`); a line runs
//!    on only ahead of its tip; a hinge the bookkeeping left with no
//!    edge is lost, not moved. The detail stage draws a ridge by its
//!    crests near a trench too (it drew the cells' vote there).
//!    **A trench is born only clear of a trench of the same plates**
//!    (version 26). Two plates have one edge, and where a trench stands
//!    on it its slab takes their closing. The second edge of the same
//!    two plates the grid's sampling shows beside a trench's line is
//!    that trench's edge, not a front: it neither resists nor gives way
//!    (`bounds::trench`). Until then it gave way into a second trench
//!    parallel to the first, a strip of plate between. The same holds
//!    at a ridge: the edge of its two plates within a crest's reach is
//!    the ridge's edge, which opens or slides along its transforms, and
//!    no front; it is a front again once the ridge has died (until then
//!    a bit of it that closed gave way into a trench laid on the ridge,
//!    which died at once on floor too young to carry its slab). And the
//!    floor's holes beside a ridge are floor of the plate on their side
//!    of its crest, a hole with one plate's floor all around is that
//!    plate's, and where two plates' floors lie on one another beside a
//!    crest each shows on its side of it (`floor`, `trenches`): the
//!    line, not the nearest free bit of any plate, says whose floor lies
//!    there.
//! 6. **The break-up only opens.** Plates whose continents touch and have
//!    not parted move as one while the forces press them together: a
//!    boundary inside a continent exists only once it opens.
//! 7. **Rifts** (version 11, the lead's 27 November: « de vrais
//!    rifts »). The world starts with few plates, the supercontinent on
//!    one: plates are born of rifts, and a rift is a process. Where the
//!    forces on a plate's two sides would pull them apart and the
//!    lithosphere is weak (a warm mantle under it, an old suture, an old
//!    failed rift), a trough begins: the crust along it stretches, thins
//!    and sinks step after step, slowly at first, faster as it necks;
//!    its tips grow toward the weakest crust ahead. Once the trough has
//!    crossed its continent and its crust has given way, the plate is
//!    cut in two along it, each side keeping its lattice (the two shores
//!    fit), and the forces alone part them. A trough the pull has left
//!    is abandoned: a failed rift, its thinned crust a basin. No size
//!    threshold, no drawn date, no push added. Where a plume stands near
//!    a boundary that opens, the continent is flooded with basalt.
//! 8. **Hotspots** mark the crust passing over them, a mark a million
//!    years, carried with the crust: their chains bend as the plates
//!    turned, and are as old as the history.
//! 9. **Relief** (version 7, the lead's 27 November). A continent's
//!    height is carried by its crust, like its thickness, and changes
//!    only when something happens to that crust: a collision piles it up
//!    and it floats higher; a rift stretches it and it sinks, then sinks
//!    as much again as it cools (a passive margin's shelf); an arc, a
//!    docking terrane or a plume raise it where they act; high ground
//!    wears down slowly and its sediment fills the low ground. The
//!    supercontinent starts with a relief of its own, once. Nothing is
//!    recomputed from where the crust happens to lie.
//!
//! Moving the crust. The ocean floor (version 5) is a set of bits at
//! their exact places; each step every bit turns with its plate, and the
//! grid only draws them: each cell shows one bit (the winner where
//! several meet), a bit shows in one cell at most, and nothing is copied.
//!
//! The continents (version 10, the lead's 27 November: « de vraies
//! pièces rigides ») are rigid pieces. Every cell of continental crust
//! lives for good in its piece's own frame (the grid's lattice as it lay
//! when the piece was born) with the turn that places the frame on the
//! planet today. Moving a piece changes its turn only: nothing in it is
//! resampled, ever. A piece changes only by named events applied in its
//! frame: a collision's front (its cells run under another piece pile on
//! it), a rift (the piece is cut in two, each half keeping the lattice,
//! so the two shores fit for good), an arc or a docking, wear, silt. The
//! planet's grid is a view of the pieces (each cell shows the crust over
//! its centre), drawn for the forces and for the neighbourhood queries
//! (who touches whom): no state of a continent lives on it. Today's
//! plates are the plates of the last step.

use crate::{
    CELLS, Kind, Mosaic, ONE, OldKind, P_RELIEF, RADIUS_KM, Sphere, TAU, V3, add, bump, classify,
    cos, cross, dot, draw, east_at, fbm3, hash, km_between, latitude, norm, normalize, north_at,
    quantile, random_unit, scale, sin, step, sub, warp,
};

mod bounds;
mod collisions;
mod crust;
mod floor;
mod forces;
mod heat;
mod pieces;
mod plates;
mod record;
mod rifts;
mod settings;
mod start;
mod state;
mod trenches;
mod wear;

use self::{bounds::*, heat::*, plates::*, rifts::*, start::*, state::*};
pub use self::{
    bounds::{Birth, RidgeBirth, RidgeLog, RidgePoint, SLAB_FULL_KM, TrenchLog, TrenchPoint},
    crust::*,
    forces::*,
    pieces::*,
    record::*,
    settings::*,
    state::Scene,
};

// The draws' purposes.
pub(super) const P_UP: u64 = 0x0c50_0101;
pub(super) const P_SUPER: u64 = 0x0c50_0102;
pub(super) const P_FRAG: u64 = 0x0c50_0103;
pub(super) const P_HEAT: u64 = 0x0c50_0104;
pub(super) const P_HOT: u64 = 0x0c50_010d;
pub(super) const P_TERRANE: u64 = 0x0c50_0106;
pub(super) const P_AGE: u64 = 0x0c50_0107;
pub(super) const P_OCEAN: u64 = 0x0c50_0108;

/// The history of the planet born from `seed`.
pub fn run(seed: u64, s: &Settings, sphere: &Sphere, mosaic: &Mosaic) -> History {
    let mut world = begin(seed, s, sphere, mosaic, None);
    for t in 0..=s.steps {
        advance(&mut world, t);
    }
    finish(world)
}

/// The history of a written scene (the bench): the model's own steps on
/// continents and plates laid by hand.
pub fn run_scene(seed: u64, s: &Settings, sphere: &Sphere, scene: &Scene) -> History {
    let (_, mosaic) = Mosaic::draw(seed, sphere);
    let mut world = begin(seed, s, sphere, &mosaic, Some(scene));
    world.impose();
    for t in 0..=s.steps {
        advance(&mut world, t);
        if t + 1 < scene.free_from {
            world.impose();
        }
    }
    finish(world)
}

/// One step of the history: the mechanisms, in the order they run. Step
/// 0 only reads the world as it starts.
pub(crate) fn advance(world: &mut World, t: usize) {
    let s = world.s;
    world.step = Step::new(t, ((s.steps - t) as i64 * s.step_my) as u16);
    if t > 0 {
        world.free_names();
        crust::begin_step(world);
        collisions::stopped(world);
        rifts::troughs(world);
        crust::turn(world);
        trenches::margins_fold(world);
        collisions::meet(world);
        trenches::sink_and_dock(world);
        trenches::draw_floor(world);
        floor::holes_and_gaps(world);
        plates::specks(world);
        wear::piles_and_silt(world);
        trenches::margins_give_way(world);
        plates::one_piece(world);
        heat::hotspots_mark(world);
        crust::compact(world);
        rifts::margins_sink(world);
    } else {
        for c in &mut world.land.cells {
            c.shown = true;
        }
    }
    forces::look_at(world);
    heat::warm_step(world);
    wear::sea_and_weather(world);
    collisions::progress(world);
    record::write(world);
    forces::next(world);
}
