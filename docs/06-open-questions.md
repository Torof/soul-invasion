# 06 — Open Questions

What remains to be decided, with the moment it will need to be settled.

## To be settled during the first version

- **Plans in real time** (24 November 2026, the calendar v1): a soul's plan for its absent body would be written in real time (on the tick, never the wall clock, D24), its strength the soul's will; how long a plan lasts by mastery is content. To be settled with the piloting milestone.
- **Do animals age one year per season?** (24 November 2026, the calendar v1): people age on the age-year (8 game days), nature turns on the cycle (64); the animals, when they come, follow one or the other.
- **The cycle's lore name** (24 November 2026): the cycle of four seasons is not a "year" of the people's ages; what the people of the world call it is a lore question.
- **The daily chances to try and learn, per life** (24 November 2026, the calendar v1): a life to sixty holds **480 game days** at 8 game days an age-year, against **3,000** today; every chance drawn a day (trials, lessons, the bold's search) gives about six times fewer tries a generation. Whether those chances rise, and by how much, is set by measure in the vivarium after the switch (lot 2).
- **The starting fauna** in its details (beyond the first deer herd of the vivarium): after the NPCs and their stories. Also to check: that an unseen valley takes account of what happened around it.
- **Caves, rock and stone** (13 November 2026): a direction, not a design. Rock shelters first, then true caves as roofed areas in the same map, like the inside of a house; a geology layer by region driving caves (limestone only), flint (chalk and limestone outcrops, river gravel), boulders and clay. The geology layer itself is built (D42: four rocks in regions, invisible, simulation only); the rest still needs its own design page: how the layer is generated, how a roofed area is drawn and entered, what it changes for light, cold and shelter.
- **The exact number of NPCs** in a valley (the valley's size is settled: D31, 3072×3072 tiles since 8 November 2026, meant to grow much further).
- **Floors** (D31): the first version builds on one level. Upper floors and cellars need a third coordinate in the grid, the rendering and the paths; decide when the first player wants a staircase.
- Simple rules for soul points.
- Form of the interface for tool assembly and intentions. First form settled with D35 (6 November 2026): hover names, right-click context menu, inventory panel; assembly still open.
- **The animation tool for bodies** (the rendering itself is settled: pure 2D isometric, D02, `07` and `09`).

## Generator blind spots (15 November 2026)

What the atlas → region → window generator does not do yet, found while building the continent's safety net (D41, `plan::net`, `windows_sheet`). Each line says what would reveal the gap; none is decided.

- **Jungle and steppe have no species of their own**: every forest biome is drawn with the valley's kinds (`species.ron`: oak, pine, birch...), the jungle included; the open biomes' trees are the lone trees' kinds of the region's stands. Revealed by the jungle sheet beside the broadleaf one (the same dots), and by any species list per biome.
- **Mountains**: the heights and the slopes are drawn (D43, D44), but nothing changes with altitude: no alpine meadow, no conifers above 1,500 m, no cliff, no scree; an alpine cell is a meadow on the region's slopes. Revealed by a window on a cell over 1,500 m (the net's hills stratum; seed 14 has under fifty alpine cells and no tundra, so the net cannot judge the cold biomes on it: run it on a cold seed).
- **Coasts and the sea**: the window draws no sea. A coastal cell's sea is land below the sea's level, grass with trees, and the brooks that drain to the sea are dropped a cell short. Revealed by the net's coast stratum (`SeaAsLand`, dry brook ends) and the sheets of coastal cells.
- **Deserts**: a meadow with the meadow's plants and no trees (the content asks none), no sand, no rock, no wadi. Revealed by the desert sheet.
- **Lakes' shores**: a lake is a flat level with the ground drawn down to it over a wandering shore; no beach, no reed belt, no marsh; a brook ends at the lake cell's centre. Revealed by a lake cell among the sampled windows.
- **Great rivers over 500 m³/s**: drawn at the width their flow gives them (`measure::width_cm`), no island, no arm; the atlas finds no dry-shod crossing on them, so a great river cuts the land for good (the atlas's detours measure it). Revealed by the net's great-river stratum: the ford check has nothing to check there.
- **Marsh**: an open biome with the open ground's trees, no wet ground, no reeds, no standing water. Revealed by the marsh sheet.
- **Rivers of 1 to 40 m³/s between the atlas's crossings**: the atlas's crossings are the only fords; a river whose mean depth is over 50 cm is water from bank to bank wherever the atlas found no crossing, so a small river cuts the land between its crossings (one ≤ 50 cm deep is a ford all along). Revealed by `measure::longest_dry_km` on the atlas and by a net invariant still to write: from any bank, a way across within a few kilometres.
- **Tributaries' approach** (the join itself is fixed, #239): on seed 14 the sheets show the junctions, and the net has no invariant yet for two distinct courses running side by side. Revealed by an invariant on the distance between two stems' courses (never under two widths over 100 m unless they join).
- **Seasons absent from the atlas**: the coldest season is estimated from the mean (`coldest_tenths`), the low water from a share of the discharge; the fords are drawn at the mean discharge. Revealed by a winter window: the river at low water, its fords elsewhere and wider.

What the first sampling found (108 windows of seed 14, 54 of them breaking an invariant), left as findings:

- **The woods are the same drawing in every window**: the valley's woods are keyed by the window's own tile coordinates (`Woods::new(side, side, ...)`), not the continent's, so every forest window of the atlas shows the same massifs, the same clearings and the same openings at the same places (the broadleaf, jungle, conifer and mixed sheets, tile for tile), and two windows that overlap do not agree. Revealed by any two sheets side by side; the fix is an origin for the woods' noises.
- **Pits**: a tile lower than its eight neighbours off the water in every window (the rounding of the hills' noise to the decimetre, up to a thousand a window, 1 dm deep) and, ~~in 16 windows, pits of 2 to 6 dm~~ (mended: 16 → 1 with the valleys, and the last, five pits of 2 to 3 dm on a steppe lake's shore at (390, 476), on 16 November 2026: a lake's shore wandered as fast as the forest's border, 20 m on noises of 40 and 11 tiles, and the point a tile read its lake share at ran back on itself, folding the shore's slope; it wanders on noises of 120 and 40 tiles now and never runs back along an axis, `window::SHORE_WANDER_CELLS`; the shore's 11 m wiggles are gone, a look for the lead's eye. `Pits` 1 window → 0).
- **Lakes' shores in 64 m squares** (the steppe, desert and wooded-steppe sheets): the shore wanders 20 m, not enough to hide the cell.
- **Biome borders in blocks** on the alpine sheet: the forest patches inside the alpine cells keep the 64 m cells' corners (the border wanders 28 m).
- Seed 14 holds 3 alpine cells, 3 mixed-forest, 6 conifer and no tundra among the sampled: the cold biomes are barely measured on it.

## To be settled later

- **Detailed reincarnation**: point scale, penalties, distinction between abandonment and death suffered.
- **Soul powers**: list, counterparts, counters, progression. Each power has its own moment (12 November 2026), still to set for each. A final name for the *Dethroner*. Proposed on 12 November, not decided: being reborn into the heirs of a player one has unmasked (a soul hunter's power); **the Vampire**, a body that sleeps while its player is offline, hidden in a cave, which the world, if it finds it, burns, imprisons, watches or worships, and which wakes decades later into a changed world and a legend about it (open: **does the sleeping body age?**); powers that lengthen or strengthen plans.
- **Plans** (proposed 12 November 2026): about 2 game days at first, up to about 4 (a real night) with mastery after a few lives, a ceiling around 12 for the greatest souls, never a week; fading gently. To be revised.
- **Conditional plans** ("if it rains, stay at camp"): to be discussed again. Combat already forbids conditional commands, and a conditional plan quickly looks like a robot playing for you.
- **Mastery in two parts** (proposed): the soul's own, gained slowly from life to life, and **the bond with the body**, which grows with the time spent in it (an old warrior long inhabited obeys better than one taken yesterday).
- **The screen form** of the plan, the journal, the book of the soul and the ghost.
- **Karma for acts done while the soul is absent**: when the body follows its plan or its own life, offline or after the plan faded, do its acts weigh on the soul's karma, and how much?
- **Rebirth only into a body without a soul** (proposed): another player's king stays theirs.
- **No in-game space where souls talk** (proposed): it would unmask the players. A forum outside the game is no problem.
- **What the player must see of who knows what** (proposed): the source in every bubble; asking "who told you?"; one's own rumour coming back changed; behaviours that change.
- **How far NPC-only regions advance**: should a region without players reach villages within a century, or stay close to the Stone Age?
- **The pieces of a society** (proposed, welcomed on 12 November 2026): recognition ("he is chief") is a belief; obedience is each one's choice (fear, loyalty, interest, habit, the wish to leave); a group's rules are data (who proposes, who approves, at what threshold), never applied automatically; property exists because others recognise it, with no lock; the freedom to leave, and the **cost of leaving**, which separates a kingdom from a free band; different lands; NPCs imitating people of prestige, so local customs drift apart.
- **Towards the kingdom** (the kingdom study, 12 November 2026): the institution as an object distinct from its founder, which outlives them (the greatest risk); three brakes from the start (distance, the consent of the counted people, death and a moving density); the polity sheet above communities; a finite list of civil project types the rules can read; pruning the dead. Open as well: a kingdom of about 3,000 people has the shape of a kingdom, not its population, unless peoples are larger; whether to build a mock-up chronicle first.
- **What the soul carries: karma, Willpower, prestige** (raised 5 November 2026). All three are consequences of acts, at different levels and with different effects. Karma belongs to the soul: hidden, it judges what was done across lives and shapes powers, titles and rebirth (D30). Prestige belongs to the body: what the world thinks of this inhabitant (D7), dying with it or passed on in part by heirs. Willpower is the body's (D12) — and may also be the soul's: the strength with which it holds its body, resists, persists; a strong soul in a weak body, or the reverse. Effects to settle: karma → what the soul *may* (powers, limits, price); the soul's Willpower → what it *holds*; prestige → what the world *allows* it (to follow, obey, banish). Strengths and weaknesses from their imbalance. To decide with soul points and reincarnation.
- **Bloodline Bond**: counterparts, limits (distance, extermination, bond-breaker).
- **Karma**: what is measured, without allowing it to be gamed.
- **Seats**: conditions for becoming a Demon Lord or the Emperor; the Emperor's hidden tree; extended lifespan.
- **Starting state of the world**: number of tribes, relations, beliefs.
- **Seizure of power** in the tribe (strength and prestige).
- **Intuitions** of skilled characters.
- **AI-generated speech** for NPCs, then free conversation.
- **Multiplayer**, hosting, costs, moderation. Before exposing the server beyond `127.0.0.1`: TLS, an idle timeout or server-side ping for clients that stop reading, rate-limited logging (milestone 1 audit).
- **The natures of knowledge and the shape of know-how** (22 November 2026, direction given by the project lead, to be settled at the invention-substrate lot). (1) "Rumour", "information" and "knowledge" are **not** kinds of record: they are a body's perception of a record (seen by itself? how many independent witnesses? how old?), a function computed when needed and never stored (the 19 November rule); the lab may show the three words. (2) Four natures of knowledge: **facts of the world** (places, water: dated, perishable, verified by looking), **lessons** (a trial kept or lost, dated, a weight), **know-how** (making a bow, cutting wood: not dated, not bound to a place, verified by doing; hearing of it is not knowing it), **events** (nights, deaths, finds: the chronicle). (3) The shape of know-how: elementary gestures are records written once (the content substrate: materials × gestures × properties, D30); a craft recipe is a bundle id listing gesture ids; a variant is a **new** bundle referencing the old gestures plus one (as 226 → 231), so the history keeps who found what and from what; a trade (the forge) is a bundle of bundles: the culture of the craft. Mastery lives in the body, never in the id: its accesses to the gestures it practised, with a practice count; an apprentice who heard of the trade knows it exists and who holds it, and gains a gesture by practising beside one who has it. (4) The lead's firm rule: **no levels anywhere in the game** ("on essaie de se passer totalement des niveaux"): knowledge is held as techniques, gestures, assemblies, matters; never a number on a bundle ("forge level 3" is a disguised outcome). (5) The lead will put an audit agent on this whole knowledge system later, looking for defects.
- **End of the world** and nihilists: how hard it should be.
- **Final name** of the game (check the availability of "Soul Invasion") and name of the world.
- **Origin of the souls** (the great mystery).
- **Age rating** and treatment of dark themes.
- Participatory **business model**.

## Closed

Questions a decision has answered since they were raised, kept here one line each so the answer can be found.

- **The rhythms of time and the length of the year** (13 November 2026): settled on 24 November 2026 by the calendar v1 (D09 amended): a game day of 16,200 s, four seasons of 16 game days, an age-year of 8 game days; long durations written in their own unit since 25 November 2026 (D09 amended).
- **The settings counted in days at the switch to v1** (24 November 2026): the project lead validated the table the same day; they are written in seasons since 25 November 2026 (D09 amended). The daily chances to try per life stay open above.
- **The land's richness**: `richness_permille` 1000, the project lead's choice of 25 November 2026 from the richness series (D45 amended).
- **The continent born at every world birth** (generator blind spot, 15 November 2026): each continent is born once and kept in its own SQLite file since 19 November 2026 (D28 amended).
- **AI to invent for the NPCs**: closed on 22 November 2026 (D50): the NPCs invent by their own trials, judged by the world; no AI in the game.
