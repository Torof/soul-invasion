# The planet's map: which mechanism lives where

## Rule of work for a round on the model

1. **Try small.** A change of a mechanism is tried on its bench scene
   (`banc`, under a second to a few seconds) and on two seeds (14 and 9),
   with the try build. Not on thirty seeds.
2. **The thirty seeds run once, at the end**, through the bilan
   (`tools/bilan.sh vNN OUT_DIR`), with the release build.
3. **The proof** (`tools/preuve.py`) says whether the worlds changed. A
   tooling change must leave it identical. A change of the model moves it:
   save the new reference (`--save`) in the same commit. The bilan has
   one line a section in the proof: a round that adds rows to the bilan
   moves the lines of the sections it touched, and only those.
4. **One archive of the page, no more**: `tools/page.py --previous NN`
   keeps the page before it as `carte-vNN.html` (the previous version
   only). Older archives are not regenerated, and no copy is made per try.
5. Read this map and the module of the mechanism you change. The two
   files of several thousand lines are gone: no module is over 800 lines.

## The commands

All from `server/`, with `CARGO_TARGET_DIR=~/.cache/soul-sim/target-planete`
and under `soul-cap`.

| What | Command | Measured (27 Nov 2026, 16 threads) |
|---|---|---|
| Does it compile | `cargo check -p planet --all-targets` | under 1 s after a one-line change |
| **Try**: a bench scene | `cargo run --profile essai -p planet --example banc -- rift` | build 3 s, a scene about 1 s, the six together 4 s |
| **Try**: two seeds, numbers only | `PLANET_OUT=dir PLANET_SEEDS=14,9 cargo run --profile essai -p planet --example planet` | build 3 s, two planets 5 s |
| Tests | `cargo test --profile essai -p planet --lib` | build 2 s, tests 11 s |
| **Final**: the bilan on 30 seeds | `planet/tools/bilan.sh v12 OUT_DIR` | 2 min (was 7 min on one thread) |
| **Final**: the identity proof | `planet/tools/preuve.py` | 3 min (planets with layers 1 min, bilan 2 min) |
| The page for seeds 14 and 9 | `planet/tools/page.py --out DIR --version 12 --previous 11` | 70 s |
| A sheet of 12 steps | `planet/tools/planche.py DIR 14 1 out.png` | 1 s |
| The edges' shapes on six seeds, against the baseline in `tools/repere/` | `planet/tools/bilan.sh --shapes v25 OUT_DIR` | 3 min |
| A seed's history as a strip of frames, plates coloured, read without a browser | `planet/tools/histoire.py DIR SEED OUT.png [--every 1 --from A --to B --crop ...]` | seconds |
| A close-up of the page's "today" view as a picture (no browser) | `planet/tools/gros_plan.py DIR 44 7 12 3000 out.png` | 5 s |

The `essai` profile (workspace `Cargo.toml`) is the release profile at
`opt-level = 1` with incremental compilation, overflow checks and debug
assertions: the build of a one-line change is about twice as fast as
release, a planet about 15 % slower, and an integer overflow panics
instead of wrapping. The worlds are the same under every profile
(integers only). `cargo test` without `--lib` also builds the examples a
second time: use `--lib`.

`PLANET_THREADS=n` sets the threads of `planet`, `bilan` and `banc`
(default: every core). What they write does not depend on it, except the
seconds a planet takes.

## Where things are

`src/lib.rs` only declares the modules and re-exports their names.

| File | What it holds |
|---|---|
| `math.rs`, `noise.rs`, `hash.rs` | Fixed-point trigonometry and vectors; seeded draws and noise. |
| `sphere.rs` | The grid: `FACE`² × 6 cells of one area, neighbours, `cell_of`, `spread`, `quantile`. The cell count is a constant (`CELLS`). |
| `history/` | **The model**: the plates' history, one mechanism a module (below). |
| `history/bounds/` | **The plates' boundaries as objects** (versions 22 to 26). `trench.rs`: a trench is a line of hinges that keeps its polarity and its slab, born whole of a compressive front that gives way (or a margin), lengthened only at its tips, dead for a cause (`Trenches`, `Hinge`, `TrenchLog`). `ridge.rs` (version 24): a ridge is a staircase of segments and transform faults written once from the line it tore along, born of the start, a rift or plates that part with a gap, dead when its plates close; new floor is made at its line (`Ridges`, `RidgePoint`, `RidgeLog`). Version 25: a line is torn straight through the floor that gave way (`trench::taut`, within a cell) and runs on only ahead of its tip (`trench::ahead`), not along the grid's outline. Version 26: the edge of two plates beside a trench or a ridge of theirs is that line's edge, no compressive front (`trench::beside`, `trench::ridge_edge`). The module's header says where the seam with the boundaries still read on the grid lies. |
| `today.rs` | Today's plates and the kinds of their boundaries (`Layout`, `Kind`, `classify`). Subduction is one kind with a polarity (version 22): `Kind::Trench` the side that sinks, `Kind::Arc` the side that rides, whatever its crust. |
| `mosaic.rs` | What the supercontinent's crust is made of at the start (`Mosaic`, version 13): old cores of many sizes (30 to 46 older plates over the sphere, borders warped by `CORE_WARP`) welded by belts 200 to 900 km wide; a belt's crust is youngest on its axis and grades to its cores' age at its edges. `start.rs` reads it (ages, old ranges and troughs); nothing else does. |
| `detail.rs` | **The detail stage** (first trial, 28 Nov 2026, not wired into the page): `Detail::at(point)` gives the height and land or sea of any point a few km fine, a pure function of the seed and the point, from the cells around it (their heights blended smoothly, the coast cut, relief finer than a cell, hotspot volcanoes). `Detail::smooth` is its first stage alone. Drawn by `examples/detail.rs` (windows and the whole planet; `tools/comparaison.py` sets two windows side by side with a scale). What is simulated and what is drawn by rule: the module's head. |
| `planet.rs` | `Planet`: the history, then heights, landmasses, hollows; `at_step(t)`. The sea is the history's (`History::sea_at`): the planet computes no level of its own (version 16). Under the sea the depth drawn is the water's (`history::depth`); a hollow the sea does not reach is land (`basin`). The trenches' deeps, the island arcs and the hotspots' chains on the ocean floor are drawn here only: the history's count of the water does not know them (the map holds some 0.5 % more water than the setting; a row of the bilan). |
| `site.rs`, `zoom.rs` | Our continent: its site on a subduction margin, its shape across the margin. |
| `tests.rs` | The tests. |
| `examples/planet.rs` | Draws seeds: maps, the page's layers (`PLANET_LAYERS`), `graine-N.json`. |
| `examples/bilan.rs` | The one measuring tool: a table over many seeds, a JSON per version. Sections: 1 flips, 2 rigid pieces, 3 plates, 4 crust kept, 5 water inside the continents, 6 crust and its plate, 7 rifts (with the troughs begun on plates carrying a crumb and the tension at a trough's start), 9 collisions (begun, one step only, stopped by their pile, how long they last, those between two real continents, the thickest pile, today's continents), 10 the engine (the step the plates start to move, trenches and ridges through time, the ocean floor's age, plates not born for lack of a name), 11 relief and sea (land above 2,000 and 4,000 m, the thickest crust, the oldest range still standing, crust under water), 12 the sea and the sediment (the water the map holds, the land at the start, through the history and today, the sea's level through time and what moves it: the floor's mean depth and its area; crust under the sea against closed basins, the shelf's width, what wore against what was laid and where, the sediment's thickness, the shelves built out), 13 compared with the real (the hypsometric curve, the ocean floor's age and the floor made and gone a year, the cells of each kind of boundary, the plates' sizes and speeds, the ranges by age, the crust by thickness, island arcs, trenches born at a pushed margin, plates born of a rift or cut off, plates welded or ended otherwise, and the plates' count, by quarter of the history, the sediment made as crust taken and sediment taken up again, a line a planet), 8 seconds. |
| `examples/banc.rs` | The bench: small written scenes, one mechanism each, a sheet of their steps. |
| `tools/` | `preuve.py` (identity proof), `bilan.sh`, `page.py` + `carte.html` (the page), `planche.py` (sheets), `gros_plan.py` (close-ups of the atlas), `formes.py` and `repere/` (the edges' shapes: the baseline of version 21 and each version's figures since). |

## The settings

A world's character is `Settings` (`history/settings.rs`): each field is
documented there with its default. The lead's file `monde-defaut.ron`
(review folder) lists the same fields in French; `--settings file.ron`
reads it, a missing field takes its default.

The planet's water (`water_m`) is the one free quantity of the sea
(version 16): `land_per_mille` and `sea_follows_floor` are gone. To try
another volume: a RON file `(water_m: 3500)` and `--settings`.

A mechanism's own tuning constants sit at the top of its module (for
example `RIFT_WIDTH_KM` in `history/rifts.rs`, `WEAR_M_MY` in
`history/wear.rs`). The draws' purposes (`P_*`) are in `history/mod.rs`.

## The history, a mechanism a module

`history/mod.rs` is the table of contents: `run` = `start::begin`, then
`advance` once per step, then `record::finish`. **`advance` lists the
mechanisms in the order a step runs them**: read it first.

The state they all work on is `World` (`history/state.rs`): the crust
(pieces of continent, bits of ocean floor), the grid's view of it
(`plate`, `rock`, `top`), the plates' turns, the mantle's heat, the
events' records and the layers kept for each step. What the mechanisms
of one step hand to one another is `world.step` (`Step`, same file).
Each mechanism is a function `fn name(world: &mut World)` that begins by
naming the parts of the world it uses.

| Order in a step | Function | Module | What it does |
|---|---|---|---|
| start | `begin` | `start.rs` | Supercontinent, first plates, ocean floor, relief, heat, plumes, first forces. **The start relief is the crust's** (version 16; a ramp from the edge until then): whole cold crust on the platform everywhere; an old failed rift's belt thinned to 30 km on its axis (`OLD_RIFT_THICK`) and as low as that gives (750 m); an old mountain belt with what the model's own wear (`wear::worn_to`, version 18) has left of a 35 km root after its age (`OLD_ROOT`: 2.5 km at 100 My, 0.5 km at 500). Since version 14 the supercontinent's plates carry no floor: the ocean's plates reach its rim, their floor oldest far from their ridges, and a slab hangs wherever that floor meets the supercontinent (`hung`); those slabs pull from step 0, and the mantle starts cold around them. |
| 1 | `begin_step` | `crust.rs` | Clears what the last step left on each cell of crust. |
| 2 | `stopped` | `collisions.rs` | **A collision its pile has stopped** (version 15): the two plates the forces of the last step turned as one (`World::locked`, see step 21) are one plate from now on; the journal says `EndedWelded`. No count of quiet steps, no speed under which plates "weld", no block pushed out sideways (the escape script is gone). |
| 3 | `troughs` | `rifts.rs` | Rifts. **A trough begins where the tension across a plate is more than its section holds** (version 15, in place of "stretches at 1 mm a year on a plate with some continent"): the tension is how fast the two sides of a line would part times the drag they share (`forces::parting`: a small side is carried for little, so a crumb does not stretch); the section is every cell of the plate along the line, each holding as its lithosphere is strong (`holds`: a continent's crust by its thickness and the inverse of `weak`, the ocean floor by the square root of its age); `Settings::crust_holds` (300) is what a cell of the strongest crust holds. The same test, on the trough's own thinned line, says whether it goes on. Troughs grow cell by cell toward the weakest way through the crust `RIFT_AHEAD_KM` (368 km) ahead of each tip (`ahead`), stretch and thin it (each cell from the day it was reached), cut the plate once they cross it, then unzip; or are abandoned. `weak`: cold, warm mantle, a suture or failed rift of the history, the crust's age: so the mosaic's belts are weak and its cores strong. |
| 4 | `turn` | `crust.rs` | The plates turn: pieces change their turn, bits of floor move, and are sorted by cell. |
| 5 | `meet` | `collisions.rs` | Pieces that meet: crust run under another piece piles on it (suture): on the thinnest crust of that plate within `PILE_REACH` cells (4, some 370 km) of the crust above, on whatever piece of that plate, so a range squeezed on widens. No ceiling on a pile's thickness (version 15; 70 km until then, the rest "waited under"). The crust and the sediment run under are added as crust (`Rock::thicken`): the height follows (version 18; a docking no longer "raises by 500 m"). |
| 6 | `sink_and_dock` | `trenches.rs` | Floor under a continent sinks (active margin); terranes and arcs dock. **An arc is crust added** (version 18, `arcs_grow`; until then a height aimed at, 2,200 m, with no crust): each km² of floor swallowed adds `ARC_ADD_M` (1,000 m × km²) of crust to the plate riding over it (the Earth: some 3 km³ of arc crust for 3 km² of floor a year), around the arc's line 180 km behind the edge (`ARC_LINE_KM`), or on the cell itself for an island arc; the height follows from the thickness and wear takes it back. **Version 22**: a terrane docks only where a trench's hinge says its plate sinks there (`bounds::trench`). |
| 7 | `draw_floor` | `trenches.rs` | The grid's view; ocean under ocean (the older sinks). **Island arcs grow** (version 18; born whole until then, 25 km thick on one cell in five drawn by lot after four steps): the floor riding over a sinking floor thickens by `ARC_ADD_M` for each cell of floor swallowed under it and rises under the sea as crust floats (`floor_bed` reads its thickness); at 15 km (`ARC_CRUST_THICK`: too light to sink, Cloos 1993) it is an island arc's crust, standing where that floor stood (`Rock::stand_at`), and goes on growing at step 6. **Version 22: the trench's line decides** (`bounds::trench`, the hinges; until then the plate whose floor was older on the whole sank, asked again at each step): the floor of the sinking plate dies behind the line, the riding plate shows there, an empty cell beside a line belongs to its side's plate, and the floor swallowed feeds the arc on a line `ARC_BEHIND_KM` (150 km) behind the hinge. Where two floors meet with no trench yet, the older sinks, decided once for the two plates on the cells where they meet. |
| 8 | `holes_and_gaps` | `floor.rs` | Holes of the floor's sampling mended; a gap beside stretched crust filled with that crust's own width while any is left; other gaps between parting plates filled with new floor; rift margins. |
| 9 | `specks` | `plates.rs` | A lone cell of a plate joins the plate around it. |
| 10 | `piles_and_silt` | `wear.rs` | Piles flow; shelves build out (version 16: floor beside a continent that sediment has buried up to the sea's level becomes a cell of that continent, made of the floor's 7 km and of what lies on it; until then a plate's silt built 20 km of crust at once on a coast drawn by lot). Piles wear at step 18 with the rest. Version 15: crust flows out from under a pile as the sixth power of what it has above a continent's 35 km (`THICK_SPREAD`: 6 ‰ of the difference a step at 50 km, 130 at 60, the whole at 70), worked out in `SPREAD_PARTS` parts of a step: a range keeps its root, a plateau is flat and widens. **Version 18: it flows toward any crust that touches it** (`Land::beside`: another piece lying against it, the other side of a front; in its own piece only until then, so arcs docked on one another, pieces of one cell, stood 100 to 200 km thick), and the volume is kept between cells of unlike area. A km of extra crust stands 150 m higher (`ISOSTASY_M`, `crust.rs`). |
| 11 | `margins_give_way` | `trenches.rs` | **A trench is born, for a cause** (version 17; from version 14 it was a timer: the floor bent 10 m a My under its own weight and gave way at 1,500 m, and `sag` was never reset, so every margin of one age gave way together and the plates multiplied without end). An old passive margin does not give way by itself (Stern 2004; Cloetingh et al. 1989; Mueller and Phillips 1991); the plates must push it (induced initiation: Gurnis et al. 2004; Stern and Gerya 2018; Crameri et al. 2020). The floor of one ocean (the floor of a plate in one piece) and the rest of its plate are two sides joined along the margin: each would turn as the forces on it alone turn it against the mantle's drag (slabs, suction, ridges, the mantle's heat: the reading `forces::parting` makes for a rift's line), and where they would close, the push across the margin is that speed times the drag they share. The margin's whole section holds as a plate's section holds a rift's tension (`rifts::holds` and `tension`, the same `Settings::crust_holds`): each shore cell as the weaker of its crust and of the floor beside it, the floor by the square root of its age, so a young margin is weak and an old one strong. Where the push is more than the section holds at this step and at the one before (`Rock::pressed`, written anew at each step: a shore that is no margin any more keeps nothing), and the floor is old enough to sink (`slab_weight`, 10 My), the margin gives way: that ocean's floor on this plate becomes a plate (`BornOfTrench` in the journal) and a slab hangs where it gave way. The other way a trench comes to a margin is the one the model had (step 16): a trench runs on along a boundary between two plates a cell a step. A trench running on along a margin inside one plate (tearing the floor off its own continent next to a hanging slab) was tried and left out: it made 13, 44, 56 and 54 plates a quarter of a 600 My history, the same runaway by another door. No force of a collision's pile or of a rift's bridge is counted in the push (as for rifts). Version 22: the new trench is a line of hinges with no slab yet (`Trenches::give_way`). |
| 12 | `one_piece` | `plates.rs` | A plate is one piece: parts cut off become plates or are captured, crumbs absorbed; plates parted. |
| 13 | `hotspots_mark` | `heat.rs` | Hotspots mark and lift the crust over them. |
| 14 | `compact` | `crust.rs` | Dead crust leaves the record; what the view hides is counted. |
| 15 | `margins_sink` | `rifts.rs` | The crust beside a new ocean sinks (a rifted margin). |
| 16 | `look_at` | `forces.rs` | What the plates do now: kinds of boundaries, margins (`look`). **A trench is a state** (version 14, `World::hung`): floor that sinks under another plate goes on sinking where a slab hung at the step before, there or a cell away, however slowly the plates close (it began at 2 mm a year, `FORCE_LEAST_UM`), and its slab pulls by its weight; the slab is lost where the plates part at 2 mm a year. So a trench lasts through a slow spell, moves with its plates, and runs on along a boundary a cell a step. **Version 22: the trench is an object** (`bounds::trench`; `World::hung` and the slabs' three grids are gone). `look` first lets the trenches read the plates (`Trenches::read`: each hinge is kept on its edge, its slab grows by what went down, hinges are born where an edge closes on a floor that can sink and lost where the plates part), then reads the other kinds from the motion (`read_motion`, which never says trench). The pull is the hinges': by km of line and by the slab's length up to 660 km. **The seam**: lines command for trenches; ridges, faults and collisions are still read on the grid at each step. |
| 17 | `warm_step` | `heat.rs` | The mantle's heat under the crust as it lies (`warm`). |
| 18 | `sea_and_weather` | `wear.rs` | **One sea, from a volume of water** (version 16). `level`: the sea stands where the planet's water (`Settings::water_m`, 3,650 m over the whole sphere, never changing) fills the basins of the relief as it stands; it rises from the deepest floor and enters a cell only from a cell it covers, so a hollow it does not reach holds none. Recorded per step (`History::sea_at`), it is the base level of wear and the level the maps draw. Nothing sets the share of land. Every height the history keeps is the ground's with no water on it (`crust.rs`: `stands` for a continent, `floor_bed` for the floor by its age and its sediment; `WATER_SINKS`: water pushes down what it covers by 30 % of its depth). The datum is 2,500 m of water above a ridge's crest; a continent's whole cold crust stands 300 m above it (`PLATFORM_M`). Then `weather`: warm crust cools, slopes level (rock goes to the lower cell), and **ground wears as its height above its base level times its relief** (version 18, `WEAR_M_MY`, `worn`: `x · r / 6,000` m of rock a My; the base level is the sea and inland a river's slope up from it, `GRADE_M` a cell; until then 2 % a step of the height above "300 m over the sea", with no crust taken, and 2.5 % of a pile's excess); what wears is crust taken off the top (`Rock::wear`), or sediment taken up again; it gives what each cell shed, and **`settle` lays all of it** (version 16): down the steepest slope of the grid's ground, each cell on the way keeping what raises it to `GRADE_M` (10 m) above the lowest water or ground beside it: a pit fills to its rim, a sea's first cells to the sea's level, the rest goes on to the ocean floor at the continent's foot. Sediment raises the ground by 24 % of its thickness (`SILT_LIFTS`). `Rock::silt` and `Rock::laid` keep its thickness and its date (`History::silt_at`, `laid_at`); `History::budget` what wore and where it was laid, step by step: what wears is laid, to the m·km² (under a metre over a cell waits for the next step, `World::dust`). Sediment on the floor moves and sinks with the floor. |
| 19 | `progress` | `collisions.rs` | Collisions begin, last, end: between continents only (a terrane or an arc that meets a continent docks, step 6). Each record (`Collision`) keeps its two continents' sizes, its dates (begun, ended), how it ended (`stopped`: by its pile), the middle of its front, the way it squeezed and its thickest crust. The piles at the fronts (`Step::piles`): the thickest crust at or a cell from each side of a cell where two plates' continents touch, as a weight (`forces::pile_weight`). |
| 20 | `write` | `record.rs` | The step's layers and its journal of events. |
| 21 | `next` | `forces.rs` | The forces and the plates' turns for the next step (`drive`): the crust that still joins two plates a rift has cut holds them there (`Bridge`); boundaries that open, lava floods. **A pile pushes back** (version 15, in place of the grip that took a share of the speed away): a force on the two plates, `Settings::pile_push` times the pile's weight (the difference of the squares of its thickness and a continent's) at each side of their front, against their closing only. While the forces press harder the plates close, slower; once the pile holds all they press with, the two turn as one (`Drive::locked`) if they are in a collision, or stop closing if a rift had cut them. |

Steps 1 to 15 do not run at step 0. Other things a module holds:
`pieces.rs` the rigid pieces (`Land`: lattice, `cover`, `kin`, `spread`),
the grid's view (`paint`, `seats`) and who rides over whom
(`precedence`); `crust.rs` the records a crust carries (`Rock`, `Bit`,
`Mark`, the named causes of a change of height); `plates.rs` the merge
of two plates (`absorb`) and the parts of a plate (`parts`);
`record.rs` the public records and `History`.

A plate's name is its id, below `MAXP` (64). A new plate takes a new
name while any is left; after that, the names of the plates that are
gone are given again (`World::free_names` and `name`, `state.rs`). A
plate that finds no name is not born and is counted
(`History::unnamed`, a row of the bilan that must be 0).

## One ledger: a height is a thickness (version 18)

A crust carries no height. `Rock` keeps its thickness (`thick`, tenths
of a km, and `fine`, the metres beyond), its heat (`warm`, m: stretched
crust, a rift's shoulders, a plume, a young floor under an arc; it
cools by `COOLING` a step) and its sediment (`silt`). Its height is
worked out (`Rock::high`, `stands`): 300 m for a whole 35 km, 150 m a
km above or below, plus `warm`, plus 24 % of the sediment. Every change
goes through `Rock::thicken`, `heat`, `lay`, `wear`, `thinned` or
`change`, which write the change of height to its cause (`why`): the
test `a_crust_changes_height_only_by_a_named_cause` holds by
construction. What the history records is unchanged for its readers:
`high_at` is the height without the lift of the crust beyond 35 km,
`stands(high, thick, margins)` adds it. The causes mean: 3 "arc" crust
an arc added, 4 "dock" crust piled on it below 35 km (a docking, a
collision), 5 "plume" its heat, 7 "level" rock slid or crust flowed.
The grain (`rough`, `broad`) is still a height with no crust under it:
the one thing left outside the ledger.

`Budget::crust` (version 18) is the crust wear took in a step; the
bilan's section 13 gives the sediment made as crust taken plus sediment
taken up again, and nothing else.

## A collision's slab (version 18)

`forces::look`: the slab that hung at a trench goes on hanging from the
edge of the continent that followed its floor down (`World::slab_of`,
`slab_left`), and pulls that plate under the other one. Each step its
pull is less by the buoyancy of the crust dragged under
(`CRUST_FLOATS_KM2`: 14,000 km² of crust section hold a slab of full
weight, some 400 km of whole crust); at nothing it has broken off.
Until then the pull ended with the last cell of floor.

## The bench

`cargo run --profile essai -p planet --example banc -- [scene…]` runs
written scenes on the real model (`history::run_scene`: the model's own start and
steps, on continents and plates laid by hand), prints a line of numbers a step and writes
`banc-<scene>.png`, a sheet of its steps, in `PLANET_OUT` (default the
current folder). With no name, every scene.

| Scene | What is written | What it shows |
|---|---|---|
| `rift` | One continent of 3,000 km on its plate, the forces free, 32 steps. | Nothing tears in 160 My: the lid's heat alone pulls less than the section holds, and since version 17 no trench is born at its quiet margin to pull harder. Rifts are seen in the worlds, where slabs pull from step 0. |
| `collision` | Two continents driven at each other at 60 mm a year each for 6 steps, then left to the forces (`Scene::free_from`), 20 steps. | They meet and pile up; the slabs beside the front go on pulling, the pile grows to some 60-70 km (75-90 until version 17, with no wear of the crust), flows sideways and pushes back, then wears by 2 km a step once the front is quiet. The scene's two plates are the two hemispheres, so the pull never ends and this collision does not stop: a stop is seen in the worlds (the bilan's section 9). |
| `trench` | An ocean plate driven under a continent that stands still. | An active margin and its arc. |
| `arcs` | Two ocean plates driven at each other, no continent near. | The older floor sinks, island arcs grow. |
| `carried` | A continent carried 20 steps by its plate. | A rigid piece: its cells unchanged, and no trough (version 15: a continent its plate simply carries does not stretch). |
| `margin` | A continent of 2,800 km alone on its plate with the old floor around it, the forces free, 30 steps. | A quiet margin holds (version 17): nothing pushes the floor on its continent, no trench is born in 150 My. (Until then the floor gave way at step 20, by the clock.) No written scene shows a pushed margin giving way: that is seen in the worlds (the bilan's section 13, trenches born by quarter). |

To add a scene, write a function like these in `examples/banc.rs` and
name it in `SCENES`. A scene is not "well under a second": it runs on
the planet's whole grid, whose cell count (`CELLS`, 60,000) and radius
are constants, so its time is the time of its 14 to 20 steps (about 1 s).
A smaller sphere would need `FACE` and `RADIUS_KM` chosen at build or run
time, which touches the grid's constants and the thresholds in km²: a
change of the model's code, not done in the tooling round.

## The journal and the page

The history keeps a journal (`History::journal`, `history/record.rs`:
`Event`, `What`): for each step, what happened to the plates, with its
cause and its place. A plate born (of which rift, of which margin giving way, cut off which plate), a plate ended (welded, crumb, enclosed,
no cell left), a plate that moves as one with another (`MovesWith`: the
map then draws them as one) or alone again, a rift begun or abandoned, a
collision begun, terranes docked, islands risen. Recording only: no
mechanism reads it.

`examples/planet.rs` writes it beside the layers (`h<seed>-journal.js`)
and the page shows it: in "Histoire", the list of the step's events in
French (a click marks the place), and the button "Frise des plaques", one
bar per plate drawn from its birth to its end. The address
`carte.html#histoire-9-12-frise` opens seed 9 at step 12 with the strip.
