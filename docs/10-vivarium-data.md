# The vivarium's data: the report as JSON

Since 22 November 2026 (D41 amended, D52), the vivarium writes its report twice: the HTML page
(`--out FILE`) and, beside it, the same report as data, `FILE` with `.json` in place of its
extension (`report.html` → `report.json`). The laboratory (`tools/lab/`) reads the data and never
parses the page. Since lab 6 (23 November 2026) the project lead reads the lab's run page; the
vivarium's own page is a minimal technical one (settings, end counts, the map, the timing), and
`--page full` writes the former long page.

The file is written by `server/vivarium/src/json.rs` (`Report::json`), the only writer. Objects
are on their own lines, arrays inline, so it reads and stays small: a run of two tribes of 25 over
twenty years weighs some 300 KB of data, plus the food and relief maps (some 100 and 200 KB),
plus the map's picture (`map.data_uri`, about 760 KB on
the vivarium's world: the PNG is stored uncompressed, as on the page), against several megabytes
for its page, and the bodies' positions at noon (`positions`, one day a line) some 20 bytes a body
a day: 50 bodies over twenty years weigh about a megabyte. Nothing in it is per tick: the curves
are the samples the page already thins to at most 1,200 points, and the presence grid and the
positions take the living once a day. **The chronicle is not in the file**: it is on the full page,
and the people's own lines of life are under `people`.

Everything is deterministic (the same settings give the same file, byte for byte) but
`meta.timing`: the wall and birth seconds, and `run_date`, the date of the run read from the OS
clock, the only field no seed decides.

## Conventions

- `format` is raised when a key changes meaning or goes away; a new key does not raise it.
- Days count from 1 (the run's first day); ticks from 0. A year (`years[]`, a season's year) is
  the cycle of four seasons, `meta.days_per_year` days; an age (`adult_years`, the ages of the
  people) is counted in age-years of `meta.days_per_age_year` days (D09, amended 24 November
  2026). Today the two are the same, 50 days.
- Tribes are named by their letter, `"A"` or `"B"`, in the order of `meta.camps`; the arrays "by
  tribe" under `curves` follow the same order.
- Positions are `[x, y]` in tiles of one metre, `x` growing east and `y` south.
- Food is in kilojoules (a person needs about 10,000 a day). "Hours" are person-hours: the gauges
  are sampled once a game hour, 24 a person-day, so `thin_hours / 24` is the page's "days thin".
- A key whose value may be `null` is marked so. A test (`the_data_holds_the_documented_keys_and_no_other`)
  walks every key below against a run and every key of a run against this table: `[]` stands for
  every element of an array, `*` for any key of an object.

## The keys

| Key | Meaning | Unit or form |
|---|---|---|
| `meta.format` | The format marker, `1` since 22 November 2026, `2` since 26 November 2026 (the ways' `worth_half_tiles` became `worth_half_minutes`), `3` since 3 December 2026 (`chain.away[]`: `stopped` and `stopped_by` gone, `exhausted` now overcome on its feet) | integer |
| `meta.settings.world` | The world; `"vivarium-wide"` the vivarium's zone twice as wide, `"vivarium-huge"` the same zone 16,384 m a side (24 November 2026) | `"vivarium"`, `"vivarium-wide"`, `"vivarium-huge"`, `"patch"`, or `"recette:<name>:<seed>"`, a map made from a recipe (D71, 6 December 2026) |
| `meta.settings.side` | A patch's side; `null` on the vivarium's world | tiles |
| `meta.settings.people` | People born at each camp: the whole band with the pyramid start, the grown alone with the founders' | count |
| `meta.settings.start` | How a camp is born (`--start`, the life lot, 25 November 2026): `"pyramid"`, a band of every age shaped on the Hadza and the !Kung (D41, amended), the default since then; `"founders"`, the grown of `adult_years` with `children` and `infants`, as every run before; a run without the key is a founders' run | `"pyramid"` or `"founders"` |
| `meta.settings.children` | The founders' children born at each camp (0 with the pyramid start) | count |
| `meta.settings.infants` | The founders' infants born at each camp (0 with the pyramid start) | count |
| `meta.settings.adult_years` | The founders' grown ages at the start, first to second (unused with the pyramid start) | `[years, years]` |
| `meta.settings.fed` | Food without limit (`--fed`) | boolean |
| `meta.settings.brain` | The people think (false: the control run without a brain) | boolean |
| `meta.settings.tribes` | Tribes, 1 or 2 | count |
| `meta.settings.days` | Game days run | days |
| `meta.settings.ticks_per_second` | The cadence: ticks a game second (the game runs at 10) | ticks |
| `meta.settings.seed` | The run's seed | integer |
| `meta.settings.trials` | The brains try, judge and copy their ways (false: `--no-trials`) | boolean |
| `meta.settings.strikes` | The journées a strike was placed by hand by camp A at mid-afternoon (`--strike D`, 2 December 2026, D63): a scene of fire beside the band; empty in the experiment | list of journées |
| `meta.settings.hands_known` | Grown founders of each tribe who know the deeds of a container from birth, a diagnostic of D57 (`--hands-known`); 0 in the experiment | count |
| `meta.settings.fire` | The evening fire and the common memory, D55 (false: `--no-fire`); since 23 November 2026 | boolean |
| `meta.settings.decisions` | The decisions at the evening fire, D56 (false: `--no-decisions`); since 23 November 2026 | boolean |
| `meta.settings.moves` | Moving home as a consequence (amended 24 November 2026); `false`: the control run, `--no-moves`, nobody is surprised nor moves home | boolean |
| `meta.settings.learning` | Learning causes, believe without acting (D59, 27 November 2026); `false`: the control run, `--no-learning`, the content's `learning` section replaced by none and the problems it marks (`ill_gut`, `ill_chest`) taken out: behaviour bit for bit the run's before the change | boolean |
| `meta.settings.learning_act` | Learning causes, acting (D59, amended 27 November 2026); `false`: `--learning-believe-only`, the content's `learning.acting` replaced by none: beliefs come to, told and taken, no lever, no weight on moves, no trial | boolean |
| `meta.settings.search` | The search for an absent kin (D56, amended 27 November 2026); `false`: the control run, `--no-search`, the content's `search` section replaced by none: behaviour bit for bit the run's before the change | boolean |
| `meta.settings.objective_thirst` | Thirst through the objective slot the new way (D60, second step, 28 November 2026); `true`: `--objective-thirst`, the content's `objective.thirst` set: water seen is drunk by reflex, else a place where its thirst ceased is walked to, else it walks on and looks; nobody is born knowing its camp's water (the founding adults hold it as a memory of their own) and nobody walks back to its camp to find the way to water. `false`, the default: the written way, bit for bit | boolean |
| `meta.settings.water_held` | Water held in a hollow (D57, amended 29 November 2026); `false`: the control run, `--no-water-held`, the content's `hands.water` replaced by none: nothing is filled nor drunk from a hollow, behaviour bit for bit the run's before the change | boolean |
| `meta.settings.thirst_problem` | Thirst lived as a problem (D57, amended 29 November 2026, second amendment of the day); `false`: the control run, `--no-thirst-problem`, the kind `thirst` taken out of the content's problems: a walk to drink is remembered by nobody, behaviour bit for bit the run's before the change | boolean |
| `meta.settings.water_trips` | A place judged on the water trips really made (D53, amended 29 November 2026); `false`: the control run, `--no-water-trips`, the content's `moving.water_trips` off: one round trip to water in a place's grade, and only a place of surprises called a move to, behaviour bit for bit the run's before the change | boolean |
| `meta.settings.written_judge` | The control run of the judge that names no gesture (D57, amended 29 November 2026, on by default that evening); `true`: `--written-judge`, the content's `problems.judge_on_outcome` cleared, the code naming the deed that answers each problem, the written way; `false`, the default: the content's judge, which names no gesture | boolean |
| `meta.settings.old_illness` | The control run of illness as episodes (`--old-illness`, D49, amended 26 November 2026): the old rule, a background death by age alone, the content's `illness` section replaced by none; a run without the key is of the old rule when its content had no such section | bool |
| `meta.settings.content` | The content directory given, its last component; `null` when found from the working directory | string |
| `meta.map_tiles` | The world's size | `[width, height]` tiles |
| `meta.camps` | The camps' starting positions, A first | `[[x, y], …]` |
| `meta.days_per_year` | The length of a year: the cycle of four seasons, the nature clock (`--days-per-cycle`) | days |
| `meta.age_years_per_cycle` | Age-years in a cycle, the clock of ages (`--age-years-per-cycle`; D09, amended 24 November 2026); 1 today, the age-year being the cycle | count |
| `meta.days_per_age_year` | The length of an age-year: `days_per_year / age_years_per_cycle` | days |
| `meta.seconds_per_day` | The length of a game day (`--seconds-per-day`) | game seconds |
| `meta.ticks_per_day` | The length of a day at this cadence | ticks |
| `meta.ticks` | Ticks run | ticks |
| `meta.rates[].name` | A rate of `content/needs.ron` the people live by | string |
| `meta.rates[].rate` | Its value | points of 100 a game day |
| `meta.timing.wall_s` | The run's wall time | seconds |
| `meta.timing.birth_s` | The world's birth | seconds |
| `meta.timing.run_date` | When the run was written, from the OS clock | `"2026-11-22T15:04:00Z"`, UTC |
| `meta.timing.helpers` | Helper threads placing the chunks' plants ahead of the bodies (`--helpers`, D51 amended); 0 is the simulation thread alone, what the lab passes for runs side by side. Timing: the pages are the same whatever the number | count |
| `meta.timing.placed` | Chunks whose plants were placed over the run, by the helpers and the simulation thread together (a chunk twice when both placed it at once) | count |
| `meta.timing.placed_ahead` | Of those, the chunks the helpers placed ahead | count |
| `meta.timing.land_made` | Chunks of land the run made itself until its end, the picture's apart: tiles, woods, water (D51 amended 25 November 2026) | `[count, count, count]` |
| `meta.timing.land_kept` | Chunks of land read from the file kept (`--no-land-cache`: none): tiles, woods, water | `[count, count, count]` |
| `meta.timing.ground_made` | Chunks of trees and of bearers the run placed until its end, the food map's apart (D51 amended 25 November 2026) | `[count, count]` |
| `meta.timing.ground_kept` | Chunks of trees and of bearers read from the file kept on this world with this content (`--no-land-cache`: none) | `[count, count]` |
| `meta.timing.land_checked` | Chunks of land, then of trees and bearers, the run held before taking the kept files and found the same as theirs: the check that lets a file written by another build be read (D51 amended 25 November 2026) | `[count, count]` |
| `meta.timing.land_prepared_s` | Seconds on the wall the run spent preparing the whole land, then its trees and plants, on all cores, when no whole file was kept; 0 when it read them | `[seconds, seconds]` |
| `meta.timing.learning_s` | Seconds on the wall the brains spent in their learning (D59): the ailments' marks, the episodes and beliefs, the tales of beliefs at dawn; 0 without it | seconds |
| `meta.timing.search_s` | Seconds on the wall the brains spent in the search for absent kin (D56): the dead noted, the searchers' watch each tick, the fire's noticing and telling; the searcher's own turn in its thought is counted with the thoughts; 0 without it | seconds |
| `meta.timing.brain` | What the run cost, part by part (the light brain's measuring tool, 5 December 2026): the counts are the same on any machine, the seconds are not. Since 5 December 2026 | object |
| `meta.timing.brain.thoughts` | Thoughts over the run; since 23 December 2026 an act's end with no weighing is not one (`wakes` counts both, as the rows by wake and by age do) | count |
| `meta.timing.brain.wakes` | Thoughts and act ends with no weighing together. Since 23 December 2026 | count |
| `meta.timing.brain.act_ends_no_weighing_per_person_day` | Act ends tested with no weighing (`held_act_ends`) a person-journée. Since 23 December 2026 | ratio |
| `meta.timing.brain.person_days` | The living counted at each journée's first tick, summed: person-journées | count |
| `meta.timing.brain.thoughts_per_person_day` | Thoughts a person-journée | ratio |
| `meta.timing.brain.by_wake.blocked`, `.arrived`, `.ate_drank`, `.gathered`, `.hands`, `.refused`, `.dawn_dusk`, `.need`, `.drowsy`, `.dark`, `.body_thirst`, `.body_hunger`, `.turn`, `.timer`, `.glance`, `.seen`, `.again`, `.hearth`, `.search`, `.other` | Thoughts by what woke each one, the first of: its walk blocked or refused; it stopped (arrived, or short); a mouthful or a draught; its gathering stopped; its hands (a gesture made or refused, a thing taken or laid); a drink, a gather or a meal refused, food spoiling in hand; the dawn or the dusk; a gauge past a threshold; drowsy; the dark fell where it stands; its body's signal of thirst, or of hunger, began or ended (`body_thirst`, `body_hunger`, D84, 27 December 2026); its point of no return; a time it set itself; what it watched without a thought moved; something its eye met on its walk, new to it, that could change what it weighs (`seen`, the attention lot, 17 December 2026: a water or food it sees on its way, a tile burning on its way ahead, the place it walks to seen closed; its `by_wake_changed` tells the thoughts that changed its walk, the rest did not); its own thought asked for another; the hearth (pooling, a meal handed, a child grown); a search for one missing; anything else | count each |
| `meta.timing.brain.by_wake_changed.blocked`, `.arrived`, `.ate_drank`, `.gathered`, `.hands`, `.refused`, `.dawn_dusk`, `.need`, `.drowsy`, `.dark`, `.body_thirst`, `.body_hunger`, `.turn`, `.timer`, `.glance`, `.seen`, `.again`, `.hearth`, `.search`, `.other` | The register of the door of wakes (every wake of a mind goes through one door, 6 December 2026): of the thoughts each cause of `by_wake` started, those that changed something, what the mind is about or a new order to its body (not the one its last thought or piece of its activity gave); the rest took up the same thing again. Since 6 December 2026 | count each |
| `meta.timing.brain.by_wake_same.blocked`, `.arrived`, `.ate_drank`, `.gathered`, `.hands`, `.refused`, `.dawn_dusk`, `.need`, `.drowsy`, `.dark`, `.body_thirst`, `.body_hunger`, `.turn`, `.timer`, `.glance`, `.seen`, `.again`, `.hearth`, `.search`, `.other` | The same register, coarse (the definition of the measure of wakes, 6 December 2026): of the thoughts each cause of `by_wake` started, those that took up the same thing again: after the thought the mind does the same thing at the same place (the same gathering corner, the same walk to camp, the same gesture for a meal or its hands), or takes up again what it did that journée before a bite or a sip. Moving to the next corner is a change. Since 6 December 2026 | count each |
| `meta.timing.brain.pieces.corner`, `.meal`, `.lay`, `.feed`, `.leg`, `.follow`, `.hands`, `.look` | The pieces of an activity a body did with no thought, the thought that set it going made once (the light brain, lot 3, 5 December 2026): the next plant of its corner, the next mouthful of what it carries, the next heap laid at its hearth's reserve, the next mouthful to a young one, the next point of its way, walking behind its carer again; since 6 December 2026 the next step of its hands' work (a thing let go, laid down or taken up before the gesture), and the next leg of a search for food (`look`, nothing seen like food at the last one's end). Since 5 December 2026 | count each |
| `meta.timing.brain.map.evicted`, `.thrown`, `.thrown_by_room`, `.paths` | The mental maps' room and shortest ways (keep what is read, 7 December 2026), summed over every map, the dead's too: routes and landmarks let go to make room; shortest ways found (from a landmark, from where it stood) and held, thrown away when the map's landmarks or routes changed, and of them those thrown by making room; searches of shortest ways by the routes | count |
| `meta.timing.brain.explore_arrivals` | Thoughts woken by a stop while the body was looking for something (any search: for food, the morning's look out, water): the legs of a search that were thoughts, not pieces (lot C of the wakes). Since 6 December 2026 | count |
| `meta.timing.brain.pieces_per_person_day` | Those pieces, all kinds, a person-journée | ratio |
| `meta.timing.brain.weighings`, `.weighings_per_person_day` | The weighings (weigh on news, 23 December 2026): the thoughts that weighed the course again, because a news asked for it; infants' thoughts are not counted. An act's end that is no news is not one (`held_act_ends`). Since 23 December 2026 | count, ratio |
| `meta.timing.brain.weighings_by_news.list_ended`, `.promise_missed`, `.at_hand`, `.need`, `.foreseen_hour`, `.body_or_sky` | The weighings by the kind of news: its list ended or is empty; an act did not give what it promised; an answer to a need came within its sight or its hands; a need grew by enough to pay what its answer lacked; the hour it foresaw for its course came; its body, the sky or the others (the dawn, the dark, sleep, its own hour, its hearth, its carer, a search). Since 23 December 2026 | count each |
| `meta.timing.brain.weighings_by_news_detail.no_objective`, `.staying`, `.ceased`, `.at_camp`, `.activity_done`, `.nothing_ordered`, `.refused`, `.no_next_piece`, `.stopped_short`, `.cannot_go_on`, `.far_worse`, `.seen_walking`, `.seen_at_act_end`, `.in_hands`, `.need`, `.foreseen_hour`, `.body_or_sky` | The same weighings, each kind by its cases. List ended: it holds no objective; it only stays; the felt thing at its objective's root ceased; it stands at the camp its objective wanted; its activity at hand is done (a meal, laying down, feeding, its hands); what it held ordered nothing. Promise missed: the world refused its act; its activity found no next piece; it stopped short of where its walk went; what it held could not go on. At hand: an answer seen on its walk; seen at an act's end; in its hands. Since 23 December 2026 | count each |
| `meta.timing.brain.held_act_ends` | The acts' ends that were no news: the rank read with no weighing, what it held going on (weigh on news, 23 December 2026). They are counted apart: in `wakes`, not in `thoughts` nor in `weighings`. Since 23 December 2026 | count |
| `meta.timing.brain.held_list.activity_done.meal.weighed`, `.next_went` | The held list (weighing step 2, 23 December 2026): the acts' ends where the state the first objective wanted was seen (an activity at hand done; a corner left its arms full, its store met or its hunger sated; the need it served ceased), by whether the next objective of its list went with no weighing (`next_went`) or it weighed (`weighed`: nothing after it in its list, or other news). |
| `meta.timing.brain.held_list.activity_done.lay.weighed`, `.next_went` | The same, for the activity `lay` | count |
| `meta.timing.brain.held_list.activity_done.feed.weighed`, `.next_went` | The same, for the activity `feed` | count |
| `meta.timing.brain.held_list.activity_done.hands.weighed`, `.next_went` | The same, for the activity `hands` | count |
| `meta.timing.brain.held_list.activity_done.corner_filled.weighed`, `.next_went` | The same, for the activity `corner_filled` | count |
| `meta.timing.brain.held_list.need_ceased.weighed`, `.next_went` | The same, where the need the objective served ceased | count |
| `meta.timing.brain.held_list.gathering_on.in_its_grove`, `.elsewhere_or_nothing`, `.other_news_first` | The gatherings that went on with no weighing, their objective's state not seen (a corner that gave no next plant, or the gathering its list held): its proposer answered in the same grove (`needs.trials.grove_tiles`); elsewhere or nothing, which is news (it weighs at its next turn); other news weighed first. |
| `meta.timing.brain.held_list.came_back` | The objectives not done that came back to a mind at a weighing with nothing held and were taken (`moving.recall_price`, read in another unit than the one it was tuned in: réglé, unit to settle). Since 23 December 2026 | count |
| `meta.timing.brain.expectation.far_worse_by_objective.drink`, `.eat_hearth`, `.eat`, `.store`, `.gesture`, `.way`, `.project`, `.endure`, `.bed`, `.embrace`, `.lay`, `.beside` (the night beside one of its own, D79 amended 29 December 2026) | Every objective holds its expectation (23 December 2026): the news of a result far worse than usual (what it spent on its first objective passed what its weighing read of it by more than the worst of its lived gaps, its state not there), by kind of objective | count |
| `meta.timing.brain.expectation.corrections_by_holder.way`, `.place`, `.count`, `.gesture`, `.body`, `.sky`, `.person` | Of those news, the ones that corrected a belief (what it spent without the state coming kept as the least it expects to spend again), by the holder of the belief; a holder with no gap lived corrects nothing | count |
| `meta.timing.brain.expectation.changed_after` | The weighings after such a news that changed what it does first | count |
| `meta.timing.brain.by_age.infant.thoughts`, `.person_days`, `.per_person_day` | The thinkers under 3 (in years of age): their thoughts, their person-journées, the thoughts a person-journée | count, count, ratio |
| `meta.timing.brain.by_age.child.thoughts`, `.person_days`, `.per_person_day` | The thinkers 3 to 15 (in years of age): their thoughts, their person-journées, the thoughts a person-journée | count, count, ratio |
| `meta.timing.brain.by_age.adult.thoughts`, `.person_days`, `.per_person_day` | The thinkers 16 to 49 (in years of age): their thoughts, their person-journées, the thoughts a person-journée | count, count, ratio |
| `meta.timing.brain.by_age.elder.thoughts`, `.person_days`, `.per_person_day` | The thinkers 50 and older (in years of age): their thoughts, their person-journées, the thoughts a person-journée | count, count, ratio |
| `meta.timing.brain.seconds.look`, `.look_water`, `.look_food`, `.look_plants`, `.decide`, `.sweep`, `.think_rest`, `.think`, `.map_room`, `.map_paths`, `.world_step`, `.path_search`, `.probes`, `.loop` | Seconds on the wall: the look (and its parts: the water, the food lying, the trees and plants bearing), the decision, the sweep over every mind each tick, the rest of the brain's turn, the whole turn, of it the mental maps making room and searching their shortest ways (7 December 2026; within the look, the decision and the rest), the world's step, the walks' searches within it, the vivarium's own counting (the loop less the world and the brain), the whole run of ticks | seconds each |
| `meta.timing.brain.seconds.look_plants_parts.placing`, `.bearing`, `.places`, `.remembering` | Within `look_plants`, four parts (the looks' stopwatch split, D75, 25 December 2026; measures only): placing a chunk's plants where the brains hold them; reading what each bears now (the tallies by place and kind counted again); building the places of 16 tiles from them (the tallies read in sight, the patches, the bare places); remembering the places and trimming them to those kept. What is left of `look_plants` is none of the four: why it reads again, the seasons learnt, the wood and the matters its gestures ask for | seconds each |
| `meta.timing.brain.us_per_thought` | The brain's turn over its thoughts | microseconds |
| `meta.timing.brain.ms_per_person_day` | The brain's turn over the person-journées | milliseconds |
| `meta.memory.written` | Records written to the common memory over the run (D55) | count |
| `meta.memory.freed` | Records freed, their last access dropped | count |
| `meta.memory.held` | Records held at the end, those of `records` | count |
| `meta.factors[].key` | A value of `content/needs.ron` by its path in the file, objects walked into (`trials.trial_days`, `night_from_percent.winter`); the lab's factor cards (lab 6) read them by key, an unknown key shown as it is | string |
| `meta.factors[].value` | Its value as written in the content: a number, a text, a list; a list of objects kept whole as its JSON text | as in the content |
| `years[].tribe` | The tribe | `"A"` or `"B"` |
| `years[].year` | The year, from 1 | integer |
| `years[].first_day` | Its first day | day |
| `years[].last_day` | Its last day, or the run's | day |
| `years[].population` | Alive at the year's end | count |
| `years[].population_before` | Alive at the year's start | count |
| `years[].growth_permille` | The growth over the year, (end − start) × 1000 / start, rounded towards zero; `null` when nobody was alive at the start | per mille |
| `years[].births` | Born in the year | count |
| `years[].deaths.*` | Died in the year, by cause: `illness`, `old_age`, `childbirth`, `hunger`, `thirst`, `cold`, `burnt` (2 December 2026, D63), `beast` (5 December 2026: killed by a beast, asleep out of its camp at night, `sim::beasts`) | count |
| `years[].deaths_total` | Died in the year | count |
| `years[].hunger_seasons` | The season of each death of hunger | `["winter", …]` |
| `years[].intervals_days` | Each birth's interval since its mother's birth before it | `[days, …]` |
| `years[].interval_days_mean` | Their mean, rounded down; `null` without any | days |
| `years[].fifteen.turned` | Children born in the run who turned fifteen by the year's end | count |
| `years[].fifteen.alive` | How many of them were alive to | count |
| `years[].fertile_women.total` | Women of 16 to 42 alive at the year's end | count |
| `years[].fertile_women.without_partner` | Of them, without a living partner (`people[].partners`) and without a man of the tribe, himself without one and no near kin, they could take (lot 9 step 2, 30 December 2026: before, `without_spouse`, by the world's register) | count |
| `years[].trials` | Trials started in the year (D50) | count |
| `years[].kept` | Trials judged in the year and kept | count |
| `years[].copied` | Ways copied from camp-mates in the year | count |
| `years[].homes_moved` | Homes moved in the year: each project of a home set (decision lot 4: before, by a trial or a copy) | count |
| `years[].couples.taken_again` | The partners its members had in the year after their first (`people[].partners`: each change of the observed partner; lot 9 step 2, before the register's spouses taken) | count |
| `years[].home_moves[].day` | A home moved in the year (from the brain's news): the day | day |
| `years[].home_moves[].body` | Whose | integer |
| `years[].home_moves[].from` | The home before | `[x, y]` |
| `years[].home_moves[].to` | The home after | `[x, y]` |
| `years[].home_moves[].how` | `"project"` (a move chosen, held as a project till there; decision lot 4: `"trial"`, `"copy"` and `"reverted"` are gone with the home trial) | string |
| `years[].ways.minds` | Minds read at the year's end among the living; the whole object is `null` when none | count |
| `years[].ways.home_grade_permille.min` | How the tribe's living grade their own home by their notebook at the year's end (D53, amended 24 November 2026), the lowest; the whole object `null` when none slept at home | per mille of a day of need |
| `years[].ways.home_grade_permille.median` | Its median | per mille of a day of need |
| `years[].ways.home_grade_permille.max` | Its highest | per mille of a day of need |
| `years[].ways.sleep_out` | How many of them sleep out (`median_worth_minutes`, the median walk that halved a plant's worth, written until 2 December 2026: the way gone, D53, a trip weighed by its net rate) | count |
| `years[].ways.median_stock_kj` | The median of the reserve they want (since 3 December 2026 their own estimate, O11: a journée's eating times the journées the food they carry keeps; before, the way `stock_kj`) | kJ |
| `years[].ways.stock_kj.q1` | The first quartile of what they store before resting (D55: the lead's metric) | kJ |
| `years[].ways.stock_kj.median` | Its median, the same as `median_stock_kj` | kJ |
| `years[].ways.stock_kj.q3` | Its third quartile | kJ |
| `years[].camp` | The camp at the year's end, the median home of the living; `null` when no mind was read | `[x, y]` |
| `years[].food.start_kj` | Held by the tribe at the year's start (N1, 10 December 2026: carried by its living, plus the food lying that its people laid, the dead's too, counted from the named events); the whole object is `null` for a year the run did not reach | kJ |
| `years[].food.gathered_kj` | Gathered in the year | kJ |
| `years[].food.eaten_kj` | Eaten | kJ |
| `years[].food.spoiled_kj` | Spoiled while carried, or lying where one of the tribe laid it | kJ |
| `years[].food.end_kj` | Held at the year's end (or the run's), as `start_kj` | kJ |
| `years[].food.taken_kj` | Came into the tribe's stock from another tribe's laid food, or from food nobody laid (N1) | kJ |
| `years[].food.given_kj` | Left the tribe's stock for another tribe's (N1) | kJ |
| `years[].food.lost_kj` | What the flows do not tell: `start + gathered + taken − eaten − spoiled − given − end` (N1: the books close; before, left on the ground by the dead and the hearth's ledger, up to 2.9 GJ a tribe-year) | kJ |
| `years[].food.thin_hours` | A living person thin (fat reserve under half) | person-hours |
| `years[].food.weak_hours` | A living person weak (under a fifth) | person-hours |
| `years[].food.stored_kj.noon_mean` | Carried by the tribe's living at noon, the mean of the year's noons (D55: the stored food, the lead's metric); `null` without a noon | kJ |
| `years[].food.stored_kj.noon_min` | The least carried at a noon of the year | kJ |
| `years[].food.stored_kj.end` | Carried at the year's end, the same as `end_kj` | kJ |
| `years[].fire.nights` | Nights with something told at the tribe's fire in the year (D55) | count |
| `years[].fire.told` | Records told at it over the year | count |
| `years[].fire.heard` | Records heard and held, one per listener | count |
| `years[].fire.dispelled` | Rumours dispelled in the year: a body went where a teller had said and found nothing | count |
| `years[].knowledge.places` | Distinct places some living member of the tribe knew of at the year's end, seen (D53) or heard of (D55); the whole object is `null` when no mind was read | count |
| `years[].knowledge.recorded` | Of them, places some living member holds an access to a record of (D55): told at a fire, or heard | count |
| `years[].knowledge.heard_only` | Of them, places no living member saw itself: known by hearsay only | count |
| `years[].knowledge.accesses` | Accesses to places held by the living, all places and bodies | count |
| `years[].knowledge.accesses_heard` | Of them, accesses got from a teller | count |
| `years[].knowledge.where` | The places themselves (since 23 November 2026, the lab's map): each place's key, its 16-tile square, and 1 when some living member saw it itself, 0 when known by hearsay only; in key order, the first 1,000 (`places` counts them all) | `[[x, y, seen], …]` |
| `years[].decisions.evenings` | Evenings the tribe's fire said decisions (D56): two or more lay down at the camp | count |
| `years[].decisions.full_told_evenings` | Of them, evenings someone told a place full (the look out is drawn half as often then) | count |
| `years[].decisions.said.*` | What each present said at the fire, by what: `alone` (went alone to a place of its choice, D56), `called` (called others to a place it saw), `joined` (joined a call), `looked` (said it goes looking), `nothing` (no plan: absent from the fire, a child without its mother there, a child its hearth feeds (under the pooling's `fed_until_years`, amended 30 November 2026: it says nothing, unless it goes with its mother moving home; with the dependence count, one that depends on others, D69 step 3), one carrying enough, or the decisions off), `moves` (called a move to the home its notebook graded best, D56 amended 24 November 2026; who joined it counts in `joined`) | count |
| `years[].decisions.calls_full` | Calls joined by as many as the plants their caller knew there (O14, 4 December 2026; before, as many as the caller saw room for) | count |
| `years[].decisions.joins_crowded` | Joins where as many as the plants the joiner knew there already went: its share split (O14, 4 December 2026; replaces `calls_skipped`, the choices passed over, the place's room taken) | count |
| `years[].decisions.absent` | Members of the camp not at its fire on an evening of decisions, summed over the evenings | person-evenings |
| `years[].decisions.groups.formed` | Groups formed at the fire: a caller and one or more who joined | count |
| `years[].decisions.groups.members` | Their members, the callers counted | count |
| `years[].decisions.groups.followed` | Members who walked behind their caller at least once that day (`Follow`, on the way there or home) | count |
| `years[].decisions.groups.full` | Members who carried what they wanted before the group went home | count |
| `years[].decisions.groups.left` | Members who left their group on the way (lost sight of the caller, the place out of reach, or went home full alone); the sum of the two next keys | count |
| `years[].decisions.groups.left_lost` | Of `left`, those who lost sight of their caller when it moved the group on, or could not reach the place (since 30 November 2026) | count |
| `years[].decisions.groups.left_home_full` | Of `left`, those who went home full alone, out of their caller's sight (since 30 November 2026) | count |
| `years[].decisions.groups.ended.*` | How the groups ended: `home` (the caller called them home), `bare` (the place bare and nothing to go on to), `night` (night came first, or the caller died), `blocked` (the caller could not walk to the place: seen, not reached, D53 amended 24 November 2026; told as `bare` before) | count |
| `years[].decisions.ways_remembered` | Walks home set off by the body's map (D53, amended 30 November 2026, then 4 December 2026): the straight line home crossing water or rock it saw, a way known back along its thread or from a landmark it sees, then by its routes, point by point, rather than straight | count |
| `years[].decisions.lost_in_dark` | Walks home in the dark that ended where the body thought its camp was, the camp not seen (there is no fire yet): it lay down there (1 December 2026) | count |
| `years[].decisions.home_walks_stopped.*` | Walks home (or to a move's new home) stopped short with no way left the body knew (D53, amended 30 November 2026), by what stopped them: `water` or `rock` seen ahead, `no_way` (nothing barred the walk ahead, yet no way was found: `Blockage::NoWay`; apart since 2 December 2026, B5, before counted in `none_seen`), `none_seen` (stopped with nothing seen stopping it); `by_remembered_way`, those of them that had walked by their map (4 December 2026: before, by the way walked between two homes). Since lot 2 of the mental map (4 December 2026) a walk home the body does not set off on, its line barred by an obstacle its map keeps and no way round known, counts here too, by the obstacle's cause; before, the body tried again at the next change | count |
| `years[].decisions.groups.moved_on` | Groups that found their place bare and went on to the caller's next | count |
| `years[].decisions.groups.stretch_ticks.mean` | The stretch of a group: from its caller's arrival at the place to its last member's; the mean over the groups where both arrived; `null` without one | ticks |
| `years[].decisions.groups.stretch_ticks.max` | The longest | ticks |
| `years[].decisions.groups.stretch_ticks.groups` | The groups measured | count |
| `years[].decisions.groups.together` | Members who stood at the place within a minute of their caller (the caller not counted): those who walked with it | count |
| `years[].decisions.groups.waited_ticks` | Ticks the callers waited on the way for a member left behind ("look behind", D56) | ticks |
| `years[].decisions.groups.waited_groups` | Groups whose caller waited so | count |
| `years[].decisions.days_by_act.*` | Days lived by adults and children with a day of their own, by what they had said (the keys of `said`) | person-days |
| `years[].decisions.trips.found.*` | Places found: seen by one and told at the fire to a listener who did not know them, by what the finder did that day | count |
| `years[].decisions.trips.bare.*` | Places gone to and found bare, by what was done that day | count |
| `years[].decisions.trips.fed_days.*` | Days one gathered a day of its need or more, by what was done that day | person-days |
| `years[].decisions.wills.minds` | The tribe's living whose mind was read at the year's end (D50, amended) | count |
| `years[].decisions.wills.bold` | Of them, the bold: a will of `temperance.bold_will` (40) or more | count |
| `years[].decisions.judged.successes.*` | Days of each activity judged a success in the year (D56): `explore` (a look out that found a place told new), `gather` (a walk to a place that gathered a day of need), `stay` (a silence at the fire with its children fed) | person-days |
| `years[].decisions.judged.failures.*` | And judged a failure | person-days |
| `years[].decisions.review.named` | Companions a caller called first, by name, at the evening's review (D56, PR 1 ter): its last outings with them good | count |
| `years[].decisions.review.set_aside` | Companions told "not with us tomorrow": bad on enough of their last outings with that caller (waited for, or back with less than a day of need) | count |
| `years[].decisions.review.refused` | Calls one set aside would have joined, refused | count |
| `years[].decisions.review.weighed_joins` | Joins weighed by a reputation: the call of whom one believes best at gathering taken first | count |
| `years[].decisions.review.asked` | Questions asked at the fire ("where is food?") by one with no place to go | count |
| `years[].decisions.review.answered` | Of them, answered with a place it can go to | count |
| `years[].decisions.review.said_nothing.stocked` | Who said nothing at the fire because it carries its stock and a day's need (D56, PR 1 ter: a measure of the « nothing » days) | count |
| `years[].decisions.review.said_nothing.no_place` | Who said nothing knowing no place bearing now | count |
| `years[].decisions.review.said_nothing.all_taken` | Who said nothing, every place it weighed taken whole (after a question, if any) | count |
| `years[].decisions.need_percent_by_act.*` | What was gathered on a day, in per cent of a day of the need, on average, by what had been said; `null` without a day | per cent |
| `years[].decisions.review.set_aside_days.*` | What those set aside did that day, by act (`alone`, `called`, `joined`, `looked`, `nothing`, `moves`) | person-days |
| `years[].decisions.review.set_aside_fed_days.*` | Of them, the days they gathered a day of their need | person-days |
| `years[].decisions.follows.*.days` | Days one followed another (D56, PR 1 ter): `joined` its call, `asked` it and went where it answered, `told` (went alone to a place another found and told) | person-days |
| `years[].decisions.follows.*.fed` | Of them, back with a day of its need | person-days |
| `years[].decisions.follows.*.empty` | Of them, back with nothing | person-days |
| `years[].decisions.follows.*.mean_need_percent` | What the follower gathered, in per cent of a day of its need, on average; `null` without a day | per cent |
| `years[].decisions.distance_noon_tiles.mothers` | Mean distance at noon from its camp, on each axis the larger, of an adult (16 years or more) carrying an infant; `null` without one | tiles |
| `years[].decisions.distance_noon_tiles.mother_noons` | The noons measured | count |
| `years[].decisions.distance_noon_tiles.others` | The same for the other adults | tiles |
| `years[].decisions.distance_noon_tiles.other_noons` | The noons measured | count |
| `years[].decisions.night.woke_cold` | Woken in the dark by the law of sleep, its cold at `problems.cold_woke_points` or more (the night weighed, 12 December 2026; D63 amended): the cold lived there | count |
| `years[].decisions.night.ate_in_dark` | Ate what lay at its hand in its night (J3 gone, D61 amended 12 December 2026) | count |
| `years[].decisions.night.dark.*` | Walks ended in the dark, occasions of a belief of the dark's count (D59 amended 12 December 2026): `good_accused`, `good_other` home, in the circumstances the belief accuses or not; `lost_accused`, `lost_other` lost | count |
| `years[].decisions.night.beast.*` | Occasions of a belief of the beasts' count (D59 amended 12 December 2026): `safe_accused`, `safe_other` a night out lived through, in the circumstances it accuses or not; `killed_accused`, `killed_other` a body a beast killed, seen | count |
| `years[].decisions.night.counts_heard` | A fear's count heard at the fire, carried by the belief told | count |
| `found[].tribe` | The tribe | `"A"` or `"B"` |
| `found[].tried.*` | Trials started over the run, by the kind of the step: `sleep_out`, `sleep_home`, `store_more`, `store_less`, `home_moved` (`wider` and `narrower` until 2 December 2026, the way `worth_half_minutes` gone) | count |
| `found[].kept.*` | Trials judged and kept, by kind | count |
| `found[].copied.*` | Ways copied from camp-mates, by kind | count |
| `found[].heard.trials` | Trials whose step was a kept way heard at the fire (D55) | count |
| `found[].heard.copies` | Ways copied by hearsay: with the fire lit every copy, without it none (the control copies by proximity) | count |
| `found[].heard.dispelled` | Rumours dispelled over the run, every one: the sum of the tribe's `years[].fire.dispelled` (before 23 November 2026 it counted only the rumours kept in `rumours[]`, at most 1,000) | count |
| `found[].by_will[].band` | Trials by the will of the body when it started (D50, amended): the band, `timid` (0 to 20), `middling` (21 to 50) or `bold` (51 to 100) | string |
| `found[].by_will[].from` | The band's lowest will | 0 to 100 |
| `found[].by_will[].to` | Its highest | 0 to 100 |
| `found[].by_will[].tried` | Trials started by bodies of that will | count |
| `found[].by_will[].kept` | Of them, judged and kept | count |
| `people[].id` | The person's number, the N of the page's "Kana (N)" | integer |
| `people[].name` | As the page names it: its name and its number, `"Kana (21)"` (D72, 10 December 2026); `"person N"` before, and in a run whose content has no `names.ron` | `"Kana (21)"` or `"person N"` |
| `people[].tribe` | Its tribe | `"A"` or `"B"` |
| `people[].sex` | `"woman"`, `"man"`, or `null` on a world without life | string |
| `people[].born` | `"start"` for those born at the departure, else its birth day | `"start"` or day |
| `people[].born_day` | Its birth day; 1 for those born before the world | day |
| `people[].age_days_at_start` | Its age on day one, for those born at the departure; `null` for those born in the run | days |
| `people[].born_at` | Where it was born; `null` if unknown | `[x, y]` |
| `people[].died.day` | The day it died; the whole object is `null` while alive at the end | day |
| `people[].died.tick` | The tick | tick |
| `people[].died.cause` | Of what: `illness`, `old_age`, `childbirth`, `hunger`, `thirst`, `cold`, `burnt`, `beast` | string |
| `people[].died.season` | The season | `"winter"` |
| `people[].died.at` | Where | `[x, y]` |
| `people[].mother` | Its mother's id; `null` when unknown | integer |
| `people[].father` | Its father's id; `null` when unknown | integer |
| `people[].partners[].day` | The day a partner became so: 1 for the one the start paired it with (the start kit's pairs), then the day of the dawn its observed partner changed (the other of its latest observed pair, `couples_observed`). Lot 9 step 2, 30 December 2026: before, `people[].spouses[]`, the world's register; the families and the years' tables stand on it | day |
| `people[].partners[].id` | That partner | integer |
| `people[].children` | Children whose mother or father it is | count |
| `people[].lost` | The days it lost an unborn child | `[day, …]` |
| `people[].will` | Its will (D50), once its mind was read; `null` before | 0 to 100 |
| `people[].will_start` | Its will when its mind was first read: the innate (D50, amended); `null` for a mind never read | 0 to 100 |
| `people[].company.sociable` | Its innate sociability (D53, amended 24 November 2026), once a night of it was felt; `null` before | 0 to 100 |
| `people[].company.nights` | Nights it felt company or its lack, at dawn, the fire lit (an infant feels none) | count |
| `people[].company.alone` | Of them, the nights at no fire: slept out, or alone at its camp | count |
| `people[].believes[].place` | A place it held an access to at the end, or at its death (D55): the place's key, its 16-tile square | `[x, y]` |
| `people[].believes[].record` | The record it believes of it | integer |
| `people[].believes[].seen` | Whether it saw it itself (false: heard) | boolean |
| `people[].believes[].by` | Who it has it from: itself, or the teller | integer |
| `people[].believes[].day` | The day it got it | day |
| `people[].ways.sleep_out` | Its ways at the end, or at its death (D50); the whole object is `null` for a mind never read (`worth_half_minutes`, the walk that halved a plant's worth, written until 2 December 2026: the way gone, D53, a trip weighed by its net rate). Whether it sleeps out | boolean |
| `people[].ways.stock_kj` | The reserve it wanted at the end (its own estimate since 3 December 2026, O11) | kJ |
| `people[].ways.home` | Its home | `[x, y]` |
| `people[].trials[].day` | A trial's first day | day |
| `people[].trials[].step` | The kind of the step, as `found` names them | string |
| `people[].trials[].words` | The step in words, as the page tells it | string |
| `people[].trials[].judged_day` | The day the world judged it; `null` while under trial, if it died first, or if it ended unjudged | day |
| `people[].trials[].kept` | Whether it was kept; `null` while unjudged | boolean |
| `people[].trials[].untried_day` | A trial of the hands ended unjudged (25 November 2026): the day, its hands having found nothing new to try within reach; `null` otherwise | day |
| `people[].trials[].will` | Its will when it started the trial; `null` for a mind not read then | 0 to 100 |
| `people[].trials[].heard` | Whether the step was a kept way heard at the fire (D55) | boolean |
| `people[].trials[].grades_permille` | A home trial judged (D50, amended 24 November 2026): the old home's grade and the new one's by the body's notes, `[old, new]`; always `null` since decision lot 4 (no home trial) | per mille of a day of need |
| `people[].copied` | Ways it copied from camp-mates | count |
| `people[].thin_hours` | Hours its fat reserve was under half | person-hours |
| `people[].weak_hours` | Hours it was under a fifth | person-hours |
| `people[].fat_by_journee.first` | Its fat reserve at each journée's end (24 December 2026, the same study): the first journée it has a gauge in, from 1; `null` with none. The fasts of a journée or more are `hunger_signals.fasts_over_a_journee` | day |
| `people[].fat_by_journee.percent` | One figure a journée it lived from `first` on: the last of the journée's 24 gauges, in percent of its own whole reserve (the gauge read at a journée's last tick closes that journée) | `[0 to 100, …]` |
| `people[].gathered_kj` | What it gathered over the run | kJ |
| `people[].meals` | Meals eaten | count |
| `people[].drinks` | Times it drank | count |
| `people[].thoughts` | Times its brain thought | count |
| `people[].habit.days.*` | Its days by what it had said at the fire (D56; the keys of `years[].decisions.said`) | days |
| `people[].habit.found` | Places it found and told at the fire to one who did not know them | count |
| `people[].habit.bare` | Places it went to and found bare | count |
| `people[].habit.years[].year` | A year of its habit | year |
| `people[].habit.years[].days.*` | Its days that year by what it had said | days |
| `people[].habit.years[].fed_days.*` | Of them, the days it gathered a day of its need or more | days |
| `people[].habit.years[].found.*` | Places it found that year, by what it did the day it found them | count |
| `people[].habit.years[].will` | Its will at the year's end (D50, amended: tempered); `null` if its mind was not read then | 0 to 100 |
| `people[].habit.years[].confidence.*` | Its confidence in each activity at the year's end (D56; `explore`, `gather`, `stay`), the lab's vocation is the highest; `null` when none is held | 0 to 100 |
| `people[].habit.years[].successes.*` | Its days of each activity judged a success that year | days |
| `people[].habit.years[].failures.*` | And judged a failure | days |
| `people[].lines[].day` | A line of its life: its birth, its spouse, its children, their weaning, a lost child, its trials, its death; never a thought, a meal, a drink or a gather | day |
| `people[].lines[].tick` | The tick | tick |
| `people[].lines[].what` | The line, as the chronicle says it | string |
| `records[].id` | A record of the common memory at the end (D55): its number | integer |
| `records[].kind` | `place`, `water`, `trial`, or `passage` (the elbows of a way to a place across water or rock, D53 amended 26 November 2026)  (`barred`, a place seen, not reached, is gone with lot 2 of the mental map, 4 December 2026; `night` is gone on 7 December 2026: the well keeps no night, the nights are in `hearth`) | string |
| `records[].day` | Its day | day |
| `records[].witness` | Who saw it first, or the trial's body | integer |
| `records[].refs` | Accesses holding it (people only since 7 December 2026: before, the hearths' nights held nine records in ten) | count |
| `records[].place` | A place record: the place's key; `null` for another kind, as every key of one kind is | `[x, y]` |
| `records[].states` | Its states, each a kind of food and the bucket of plants bearing it (`place_buckets`) | `[[kind, bucket], …]` |
| `records[].way` | A trial record: the way, `sleep_out`, `home` or `hands` (`stock_kj` until 3 December 2026, `worth_half_minutes` until 2 December 2026, `worth_half_tiles` until 26 November 2026) | string |
| `records[].up` | Whether the step went up (out, more; a home moved is up) | boolean |
| `records[].kept` | Whether the trial was kept | boolean |
| `records[].will` | The body's will when it was judged | 0 to 100 |
| `hearth[].tribe` | The nights of a tribe's hearths the run logged as they were held (D55, amended 7 December 2026: the well keeps none), the last `hearth_seasons` of each camp (D09), a camp with no night for a cycle dropped: the tribe | `"A"` or `"B"` |
| `hearth[].nights[].day` | A night: the day that closed with it | day |
| `hearth[].nights[].camp` | Where the first of the gathering lay (since 12 December 2026, F1: a gathering is those whom no voice links to any other, each hearing only those within `trials.imitate_tiles`; before, the middle of the place where the circle gathered, D55, amended 24 November 2026) | `[x, y]` |
| `hearth[].nights[].present` | How many lay down within that gathering | count |
| `hearth[].nights[].told[].record` | A record told | integer |
| `hearth[].nights[].told[].by` | Its teller | integer |
| `hearth[].nights[].told[].what.*` | The record as it was when told, with the keys of `records[]` (a thing told that nobody kept leaves the well the next turn) | object |
| `rumours[].day` | A rumour dispelled (D55), the first 1,000 of the run only (the counts in `years[].fire.dispelled` and `found[].heard.dispelled` take them all; a camp of 25 dispels about 27 a day, mostly at a look in passing): the day | day |
| `rumours[].tribe` | The tribe of who went | `"A"` or `"B"` |
| `rumours[].body` | Who went where a teller had said and found nothing | integer |
| `rumours[].place` | The place | `[x, y]` |
| `rumours[].record` | The record it had believed | integer |
| `rumours[].from` | Who had told it | integer |
| `seasons[].tribe` | The exploration's measure (lot 5b, PR 1 ter), one entry per tribe and season of the run (a quarter of the year, counted from the run's start): the tribe | `"A"` or `"B"` |
| `seasons[].season` | The season, from 0 at the run's start (`season % 4`: 0 spring … 3 winter) | integer |
| `seasons[].noons` | Noons of a living body past infancy counted in the season | count |
| `seasons[].bearing_known_x10` | The places a body believes bearing food today (its own knowledge and what it heard), mean over the noons, × 10; `null` without noons | integer |
| `seasons[].lived_x10` | The places its notebook holds (D53, amended 24 November 2026: slept, drank or gathered at, eight at most), mean over the noons, × 10; `null` without noons | integer |
| `seasons[].will_x10` | Its will (0 to 100), mean over the noons, × 10 | integer |
| `seasons[].explore_x10` | Its confidence in exploring (D56, 0 to 100), mean over the noons, × 10 | integer |
| `seasons[].days` | Person-days closed in the season | count |
| `seasons[].looked` | Of them, days gone looking for a new place | count |
| `seasons[].out` | Of them, days out (anything but nothing) | count |
| `seasons[].bare` | Places found bare in the season | count |
| `seasons[].lookers_will_x10` | The will at noon of those who looked, mean over their looked days, × 10; `null` without one | integer |
| `seasons[].lookers_explore_x10` | Their confidence in exploring, likewise | integer |
| `bilan.standing.*.days` | The review's measure (lot 5b: by what way being named or set aside changes what each carries), over the whole run, by the day's standing: `named` (called first by name at the fire), `set_aside`, then by what it said, `joined`, `called`, `alone`, `looked`, `nothing`: person-days | count |
| `bilan.standing.*.why.*` | Of them, why it first went home from gathering: `never` (it never went home from gathering), `full` (it carried what it wanted), `group` (its group went home, itself not full; since 2 December 2026, S9, a member not full gathers on, so this is rare), `nothing_left` (nothing it knew of left to gather, not full; since 2 December 2026, O3, it goes home then only carrying food or hungry with food at its hearth, or by its choice of the evening, and otherwise stays where it stands), `night` | count |
| `bilan.standing.*.gathered_x10` | What it gathered, in per cent of a day of its need, × 10, on average | integer |
| `bilan.standing.*.at_stop_x10` | What it carried when it first went home, likewise, over the days it went | integer |
| `bilan.standing.*.evening_x10` | What it carried at nightfall, likewise | integer |
| `bilan.standing.*.cut_short_x10` | What it carried when it went home not full (`group` or `nothing_left`), likewise | integer |
| `bilan.groups.stable_permille` | Members of a group two days running: the share of today's mates who were yesterday's, per mille, on average | per mille |
| `bilan.groups.members_two_days` | How many such member-days | count |
| `bilan.groups.same_caller` | Of the followers two days running, those who followed the same caller | count |
| `bilan.groups.followers_two_days` | Followers two days running | count |
| `bilan.couples.*` | At each dawn (each a dawn of conception since O63, 4 December 2026; before, life's `conceive_nights` first days of a quarter of an age-year), each fertile woman with a partner in the world, a man (the other of her latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, her written spouse), not with child from before and carrying no infant: `met` (he within reach, reserve enough), `apart` (he too far only), `thin` (her reserve leaves her no chance only: weak, since fertility follows the gain, 25 November 2026), `apart_and_thin` | count |
| `bilan.confidence.everyone_x10` | The confidence in gathering (D56, 0 to 100) at every noon of a living body past infancy, × 10, on average | integer |
| `bilan.confidence.set_aside_before_x10` | That of the set aside at the noon before the fire that set them aside | integer |
| `bilan.confidence.named_before_x10` | That of the named, likewise | integer |
| `bilan.confidence.set_aside_after` | By day since the day set aside (0: its noon, to 14): `[mean × 10, noons]` | `[[integer, count], …]` |
| `bilan.confidence.named_after` | The same for the named | `[[integer, count], …]` |
| `bilan.who.set_aside.*` | Who was set aside, by band at the noon before: `child` (under 12), `young` (12 to 15), `man`, `woman` (16 to 59), `mother` (with child or carrying an infant), `elder` (60 and over) | count |
| `bilan.who.named.*` | Who was named, likewise | count |
| `bilan.who.noons.*` | Every noon counted, by band: what the others are set against | count |
| `curves.points` | Samples kept, at most 1,200 | count |
| `curves.every` | One sample kept every so many of the 24 a day | count |
| `curves.ticks` | The tick of each sample | `[tick, …]` |
| `curves.days` | Its day | `[day, …]` |
| `curves.alive` | Bodies alive | `[count, …]` |
| `curves.alive_by_tribe` | The same by tribe, in the order of the camps | `[[count, …], …]` |
| `curves.thin_by_tribe` | The living thin, by tribe | `[[count, …], …]` |
| `curves.weak_by_tribe` | The living weak, by tribe | `[[count, …], …]` |
| `curves.reserve_by_tribe` | The mean fat reserve of the living, by tribe | `[[percent of full, …], …]` |
| `curves.hunger` | Mean hunger of the living | `[points of 100, …]` |
| `curves.thirst` | Mean thirst | `[points, …]` |
| `curves.fatigue` | Mean fatigue | `[points, …]` |
| `presence[].tribe` | Where a tribe's living were over a year: the tribe | `"A"` or `"B"` |
| `presence[].year` | The year | integer |
| `presence[].cell_tiles` | The side of a cell, 32 | tiles |
| `presence[].cells` | Each cell where somebody stood at noon, with the count of living bodies there over the year's noons (one a day); cells at zero omitted; `cx = x / 32`, `cy = y / 32` | `[[cx, cy, count], …]` |
| `positions` | Where every living body stood at noon, day by day (the lab's map of the movements): each day in order, with its living bodies in id order, each `[id, x, y]`; a body dead by noon is not there, so a day's list is the living of `people` that noon. One day a line in the file | `[[day, [[id, x, y], …]], …]` |
| `walks` | The walks as they were (4 December 2026), so that the lab draws a person's real line over a journée instead of straight lines from noon to noon: each body's turning points go to the file beside this one, `NAME.walks.jsonl` (below, « Beside the data: the walks »); here, what they add up to. A measure: no rule reads it | |
| `walks.chunk_tiles` | The side of a chunk, the unit of the map seen | tiles |
| `walks.chunks` | The chunks of the whole map, land and sea | count |
| `walks.seen_chunks` | The chunks seen by at least one living body over the run: within its sight (the world's `sight_tiles_at`, by day and by night) at each dawn, each noon and each time it stepped into another chunk | count |
| `walks.seen_by_day` | The chunks seen so far, at the end of each journée a new one was seen | `[[day, chunks], …]` |
| `walks.path_searches`, `path_searches_failed` | The walks the world planned (D32: each order to walk and each look again), and of them those whose search was made and found no way to the target: the target stood in sight (a target beyond sight is never searched for, the way is looked for within sight). Before 7 December 2026 `path_searches_failed` counted every walk set off with no way found, the targets beyond sight among them: that count is `walks_with_no_way` | count |
| `walks.walks_with_no_way` | The walks set off with no way found to the target, whether searched for or beyond sight: they went straight, past or along an obstacle, or nowhere (`World::path_searches`; `path_searches_failed`'s meaning before 7 December 2026) | count |
| `walks.path_searches_in_sight`, `path_searches_in_sight_failed` | Of those walks, the ones whose target stood within the body's sight when it set off, and of them those whose search found no way to it within sight and budget: the walks a way search could have served and did not | count |
| `walks.plans_by_kind.*.plans`, `in_sight`, `under_10` | The walks the world planned (lesson 6 of the paths, 8 December 2026), by kind of walk: the why of the order the body set off on (`gather`, `hunger`, `home`, `thirst`, `explore`, …), `again` for a look again after a straight walk or a skirt, `unnamed` for an order the trace did not name (`sim::PlanNote`). `plans`; of them `in_sight`, the target in sight; `under_10`, under 10 tiles away on the longer axis | count |
| `walks.plans_by_kind.*.step`, `kept`, `searched` | How each was had: the straight step (no search), the same plan read back, or searched | count |
| `walks.plans_by_kind.*.path`, `past`, `skirt`, `straight`, `give_up` | What it set off on: a way to the target, a way past the obstacle on its line, along an obstacle, straight on, or nowhere | count |
| `walks.plans_by_kind.*.work` | The tiles their searches expanded, as counted against the cap of work (D32) | tiles |
| `walks.ways_asked.walk`, `look`, `leash` | The searches asked of the memory of searches made lately and those it answered (`World::ways_asked`), as `[asked, answered]`, by who asked: a walk set off, a brain's look at a way in its sight, a carer's leash | count |
| `walks.grown_days` | The grown (sixteen and more, standing at dawn) counted at each dawn: grown-journées | count |
| `walks.grown_walked_m` | What the grown walked along their turning points (straight from point to point), summed; `/ grown_days` is metres a grown body a journée | metres |
| `walks.trace_points` | The turning points written in `NAME.walks.jsonl` | count |
| `move_calls[]` | Each move called at a fire (D56, amended 24 November 2026), in order | list |
| `move_calls[].day`, `.tribe`, `.caller`, `.caller_partner` | The day (from 1), the caller's tribe, the caller, its partner (the other of its latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, the world's written spouse) | |
| `move_calls[].camp`, `.to`, `.tiles` | The fire, the new home, the distance between | `[x, y]`, tiles |
| `move_calls[].gain_permille`, `.caller_home_fare_permille` | The gain the caller told, and how it fared at its old home, by its own notes | per mille of a day of need |
| `move_calls[].weighed[]` | Each listener who weighed it, in its last round (D56, amended 25 November 2026: the call weighed in rounds; lot D1 of the moves, 11 December 2026: one weighing for all, the proposer's own in `caller_weighed`): `body`, `spouse`, `balance_permille` (the place's worth plus its ties over its stay), `trust` (0 to 100), `home_fare_permille` (its own home's grade, `null` if it never slept there), `joined` (its hand up at the end), `worth_permille` (the place alone, `place::Frame::worth`: the gain believed against its push over the stay it expects, discounted, less the departure's cost once, its place lived, fears and dead, and what it leaves of its own; decision lot 2, 19 December 2026: only what it leaves weighs its fear of losing, before every loss `moving.loss_percent`), `gain_permille`, `push_permille`, `cost_permille`, `left_permille`, `ties_permille`, `belief` (below) | |
| `move_calls[].weighed[].body`, `.partner`, `.balance_permille`, `.trust`, `.home_fare_permille`, `.joined`, `.worth_permille` | The listener, its partner (as `caller_partner`), its balance, its trust in the caller, its home's grade, whether it joined, the new home's worth to it (above) | |
| `move_calls[].weighed[].doubt` | Its doubt of the tale (D67, 3 December 2026): the chance the place is no better than home (decision lot 3c: a hundred less `held_permille` / 10; before, a hundred less `trust`); 0 when it knows the place itself | 0 to 100 |
| `move_calls[].weighed[].held_permille` | Decision lot 3c (21 December 2026): the chance its belief of the place holds as noted or told rather than no better than home, by its evidence: its own journées there, aged (half at a season), against `moving.known_days`; a tale alone, its credit; a tale beside its notes, the word's share | 0 to 1000 |
| `move_calls[].weighed[].drawn_permille` | Decision lot 3c: the share of what it believes that its one draw of the belief read (its rank, moved by its tolerance of the unknown, at the belief's width √(p (1 − p))); `gain_permille` is the gain at that share | 0 to 1000 |
| `move_calls[].weighed[].doubted` | How it took the tale: `off` (no doubt in the content), `own` (its own notes of the place, or it called), `moot` (the tale's truth does not decide: the place itself, its beliefs of it counted, would be worth the move even if no better than home, or not even if as told), `accepted` (decided on what it believed: the place believed worth it, its company and family still weighing), `verify` (goes to see first: a day there, then weighs it again at the next fire, a call with `kept_from` its caller), `refused` (decided on what it believed: the place believed so little it is not worth it, refused without going) | string |
| `move_calls[].weighed[].sick` | Its illness showed as it weighed the tale (its own signs, felt; not while it incubates): its urgency counted its fever (N9, 3 December 2026) | bool |
| `move_calls[].weighed[].gain_permille`, `.push_permille`, `.cost_permille`, `.ties_permille` | Lot D1 (11 December 2026): the gain a journée it believed there (its own notes at the low end of what they tell, else the tale times its trust), the push it felt at its last nightfall, the departure's cost once (the walk by its map and a journée of settling, unweighed), its ties a journée (company, family, attachment there less here; since lot 1 of the groups held in minds, 12 December 2026, account by account, a loss weighing its fear of losing times a gain (decision lot 2: its own dial; before, `moving.loss_percent`): the safety of the nights and each person of its notebook once) | per mille of a day of need |
| `move_calls[].weighed[].left_permille` | Decision lot 2 (19 December 2026): what it would leave of its own going, once: its food laid away from the place, as it believes it holds, against its day's need, and its fire at home when it lit or fed it, its nights over its stay; times its own fear of losing | per mille of a day of need |
| `move_calls[].weighed[].belief` | Lot D1: the fear of a belief weighed the most of its reasons to go; if it went, its move is that belief's trial (D59, `learning.acting.called`) | bool |
| `move_calls[].kept_from` | A listener back from a day at the place telling what it found (D67, a check): who first called it; `null` otherwise. Lot D1: no call is kept for a spouse any more | integer |
| `move_calls[].weighed[].safety_permille` | Lot 1 of the groups held in minds (12 December 2026): of `ties_permille`, the safety of the nights as weighed, a journée (D53's company, once, by how many will sleep near it, a loss weighing `moving.loss_percent`). Also in `caller_weighed` | per mille of a day of need |
| `move_calls[].weighed[].mine_permille`, `.food_share_permille` | Lot D2 (11 December 2026): of `ties_permille`, the share of its own (its circle near the place less near home, a journée, by its sociability, a day of need at most; since lot 1 of the groups held in minds, its notebook near the place less near home, each person once by its weight, unweighed); its share of the food there among the hands raised and those it knows live there, per mille (O14: 1000 while it knows a plant bearing there for each). Also in `caller_weighed` | per mille of a day of need; per mille |
| `move_calls[].weighed[].with` | Lot 1 of the moves (11 December 2026): to whom it said « je viens si tu viens » at the fire (its hand follows that one's: those who heard count it with that one in both worlds), `null` if it said it to nobody. Also in `caller_weighed` | body id |
| `move_calls[].alone` | Food per mouth and belonging (12 December 2026): the one who proposed found nobody to weigh it and weighed its own going alone (`go_alone`); `weighed` is then empty and `caller_weighed` its weighing | bool |
| `move_calls[].weighed[].stay_share_permille` | Food per mouth (12 December 2026): what a mouth gets at its home in the world « I stay » as it believes, from the light returns heard at its fire (`food_share_permille`: what a mouth would get at the place, among those it sees going and those there). Also in `caller_weighed` | per mille of a day of need |
| `move_calls[].weighed[].fills_here`, `.fills_there` | Belonging (12 December 2026): its three needs filled staying and going, `[intimate, relational, collective]`, each by the union law of its inputs (the help seen and its figure; its ties' strength over 15; « us » near at the company's enough). Also in `caller_weighed` | per mille of each need |
| `move_calls[].weighed[].lacks_permille` | Belonging: its five accounts of going against staying, weighed (a loss counted twice), `[intimate, relational, collective, care, food]`; the food is the place's food per mouth against « I stay », raised by its urgency. Also in `caller_weighed` | per mille of a day of need, a journée |
| `move_calls[].caller_weighed` | How the one who proposed weighed its own going, trusting itself (lot D1 of the moves, 11 December 2026: a hand among the others, weighed in the same rounds; before, only when its spouse said no): `balance_permille`, `joined`, `worth_permille`, `gain_permille`, `push_permille`, `cost_permille`, `ties_permille`, `belief`, as `weighed[]`; `null` for a check told back | |
| `move_calls[].unheard[]` | Each present grown who did not weigh it: `body`, `partner`, `why` (`before`: its day was said before (it went with an earlier proposal, or told a check); `child`: under sixteen where a child does not decide, or carried; decision lot 4: `trial` is gone, everyone hears). Lot D1: `spouse_away` and `child_away` are gone (no call is kept for one away) | |
| `move_calls[].caller_weighed.balance_permille`, `.joined`, `.worth_permille`, `.gain_permille`, `.push_permille`, `.cost_permille`, `.left_permille`, `.ties_permille`, `.safety_permille`, `.mine_permille`, `.food_share_permille`, `.stay_share_permille`, `.fills_here`, `.fills_there`, `.lacks_permille`, `.belief`, `.with` | The caller's own weighing, key for key as `weighed[]` (above) | |
| `move_calls[].weighed[].reread_permille`, `move_calls[].caller_weighed.reread_permille` | The balance re-read, in shadow, deciding nothing (D79, 26 December 2026, the model's step 1): `[ties once, ties once and no deaths]`. The first is the place's worth plus its ties a journée read once (the night to come in each world), never times its stay; the second leaves out of the place the deaths of its own it saw (a sum over journées to come too). `balance_permille` is the reading that decides. Also in `caller_weighed` | per mille of a day of need |
| `move_calls[].unheard[].body`, `.partner`, `.why` | Who did not weigh it, its partner (as `caller_partner`), why (above) | |
| `moving.felt[]` | Each move felt at nightfall, then proposed at the dawn's fire (amended 24 November 2026: a move is a consequence; lot D1, 11 December 2026: the best place it lived whose worth alone is above nothing, pushed or not), in order | list |
| `moving.felt[].day`, `.body`, `.tribe` | The day, who, its tribe | |
| `moving.felt[].gain_permille`, `.push_permille`, `.surprise_permille` | The new home's grade less the old one's, season against season; how much worse its recent days were than its usual days of the season; its greatest surprise there | per mille of a day of need |
| `moving.felt[].mine_permille` | Lot D2 (11 December 2026): when the proposal is « where my own live » (its circle elsewhere), the share of its own near the place less near home, a journée; 0 for a place its notes make best | per mille of a day of need |
| `moving.felt[].worth_permille`, `.cost_permille`, `.fear_permille`, `.water_permille` | Lot D1 (11 December 2026): the place's worth alone to it (as `move_calls[].weighed[].worth_permille`), the departure's cost once (the walk by its map and a journée of settling), the fear of its beliefs here less there, what the walks to water cost a journée at home less there (its grade's own measure) | per mille of a day of need |
| `moving.felt[].tiles`, `.reach_tiles` | The walk there by the way its map knows (its routes, else the straight line times its learnt detour); its reach, the faded mean distance of its gatherings (the scale its place lived and its fears fall by) | tiles |
| `moving.days[]` | Lot 1 of the moves (11 December 2026): each grown body's day as its push felt it, at each dawn: `[day, body, gathered, tiles, push]`, the journée, who, the food it gathered (per mille of a day of need), the tiles it walked less its walks to drink, and its push that nightfall against the first days of its stay (per mille of a day of need) | list of 5 integers |
| `moving.surprised[]` | Each surprise lived: a day gathering at a grove away from home that gave clearly more than the present who stayed near home and gathered that day, in order; or, for a day that ended away from any fire (out on a trip, amended 25 November 2026), more than its own usual days of the season (`stayers` 0, never told) | list |
| `moving.surprised[].day`, `.body`, `.tribe`, `.stayers` | The day it was told, who, its tribe, how many stayers it was compared with (0: none stayed near home that day, it was compared with its own usual days of the season, amended 25 November 2026) | |
| `moving.surprised[].gain_permille`, `.stayers_gathered_permille` | How much more it gathered there; the stayers' mean that day, or its own usual day's when `stayers` is 0 | per mille of a day of need |
| `moving.go_see[]` | Each day gone to see a surprise told at the fire, in order | list |
| `moving.go_see[].day`, `.body`, `.tribe`, `.from` | The day, who, its tribe, the teller | |
| `moving.verified[]` | Each verification (D67, 3 December 2026), in order | list |
| `moving.verified[].day` | The day | |
| `moving.verified[].body` | Who verified | integer |
| `moving.verified[].tribe` | Its tribe | |
| `moving.verified[].from` | Who had told it (itself for its own memory) | integer |
| `moving.verified[].kind` | What it looked at: `passing` (a place heard of, looked at: D55's first look), `call` (a move called, gone to see before deciding), `own` (its own memory of a place, gone to see before calling a move), `lived` (the word it went on, checked at the dawn after a journée lived at the new home against the home left; decision lot 4: before, `trial`, a home trial lived after following a call) | string |
| `moving.verified[].told` | What was told: for `call` and `own` the gain a day, per mille of a day of need; 0 otherwise | |
| `moving.verified[].found` | What it found: for `call` its own day there graded as the gain a day; for `own` the gain of the best place its notes give now; `null` when it never lived a day there, no place won, or for `passing` and `lived` | |
| `moving.verified[].confirmed` | Found as told: a place as told (passing), its own day there making the move worth it to the body (call; before 3 December 2026, `doubt.found_percent` of the gain told), the call made to the same grove (own), the trial kept (trial) | bool |
| `moving.verified[].trust_before` | Its own record of the teller at that activity before (−100 to 100; 0 for its own memory) | |
| `moving.verified[].trust_after` | The same, after | |
| `moving.recalled[]` | How many of its lived places came to mind at each nightfall weighing of a move of its own (decision lot 5: a place comes to mind at the price of a thought, `moving.recall_price`), as a histogram | list |
| `moving.recalled[].count` | Places that came to mind | integer |
| `moving.recalled[].weighings` | Weighings that recalled that many | integer |
| `moving.own_doubt[]` | Each doubt of its own memory before calling a move (D67), when not nothing | list |
| `moving.own_doubt[].day` | The day | |
| `moving.own_doubt[].body` | Who | integer |
| `moving.own_doubt[].tribe` | Its tribe | |
| `moving.own_doubt[].doubt` | Its doubt, 0 to 100: the chance its notes there do not hold (decision lot 3c: their journées there, each counting half at a season old, against `moving.known_days`; before, how old its last day there was against a season, at least 50 for notes of another season) | |
| `moving.own_doubt[].doubted` | What it did: `accepted` (it calls), `verify` (it goes to see first), `refused` (no call), `moot` | string |
| `moving.pushed[]` | By tribe and year, the push felt | list |
| `moving.pushed[].tribe` | The tribe | `"A"` or `"B"` |
| `moving.pushed[].year` | The year | integer |
| `moving.pushed[].dawns` | The grown bodies' dawns that year | count |
| `moving.pushed[].pushed` | Those of them whose push at the last nightfall reached `moving.push_permille` | count |
| `moving.utility[]` | Each move's utility (the lead's measure): the mover against the stayers over the season after | list |
| `moving.utility[].day`, `.body`, `.tribe` | The day it set off, who, its tribe | |
| `moving.utility[].mover_hungry_nights` | Its nightfalls hungry over the season after | count |
| `moving.utility[].stayers`, `.stayers_hungry_nights_milli` | The grown of its tribe alive throughout who moved neither in the season before nor in that one; their mean hungry nightfalls over the same days, in thousandths | |
| `moving.utility[].mover_drink_tiles_before`, `.mover_drink_tiles_after` | The mover's mean tiles from home to its first drink of the day, the days it drank, over the season before it set off and the season after (24 November 2026, the movers' water); null when it never drank there | tiles |
| `moving.utility[].stayers_drink_tiles_after` | The stayers' mean of theirs over the season after; null when none drank | tiles |
| `hands` | The hands (D57, 24 November 2026): the first invention, the container; present in every run, empty without `hands` in the content | object |
| `hands.first` | The first container made in the run: `day`, `age_year_x10` (its age-year × 10, from 0), `body`, `tribe`, `heard_before` (it had heard a deed of the hands told), `material` (the material folded); null without one | object or null |
| `hands.first_listener_made` | The first container made by another body after hearing a deed of the hands told: `day`, `body`, `tribe`, `nights_after_first` (days after the first container); null without one | object or null |
| `hands.made` | Containers made | count |
| `hands.remakes` | Of them, by a body whose own container had torn before | count |
| `hands.makers` | The bodies that made one | count |
| `hands.told[].day`, `.record`, `.teller`, `.tribe`, `.what`, `.heard`, `.missed` | Each telling at a fire of a kept trial of the hands or of a novelty of the hands (D57, 25 November 2026), in order: `day`, `record`, `teller`, `tribe`, `what` (`kept trial`, or the novelty's deed: `pick up flint`, `cut birch with flint`, `fold birch_bark`), `heard` (who believed it that night), `missed` (its tribe's living past infancy not at that fire) | list |
| `hands.heard` | Bodies that heard a deed of the hands told | count |
| `hands.heard_never_tried` | Of them, those that never began a trial of the deeds heard | count |
| `hands.heard_across_tribes` | Hearings by a listener of the other tribe than its teller (0 while camps do not visit) | count |
| `hands.gestures.*.*` | By gesture (`cut`, `fold`, `put in`, `take out`, `strike`, `lay on`: a thing carried laid on a thing lying within reach, 2 December 2026, D63): `done` (ended), `gave` (something came of it); a pick-up is D35's act and not counted here | `{done, gave}` |
| `hands.tried[].*` | Every cut, fold and put-in ended, grouped by what it was done on and with (D57, amended 27 November 2026: a gesture may give nothing, or break the thing): `gesture` (`cut`, `fold`, `put in`), `on` (the material folded or put, or the species of the tree cut), `with` (the material of the tool of a cut, or of the thing a put-in was made in, `hollow …` when it is folded into a hollow; `null` for a fold), and how many `gave` something, gave `nothing`, `broke` the thing | list |
| `hands.made_of.*` | The containers made, by the material folded (`birch_bark`, `butterbur_leaf`, ...) | count |
| `hands.known.*` | By deed (`pick up flint`, `cut birch with flint`, `fold birch_bark`, ...): the living past infancy who know it at the run's end | count |
| `hands.cuts_with.*` | By the material of the tool (`flint`, `pebble`, `branch`, ...): the cuts `done` and those that `gave` something | `{done, gave}` |
| `hands.barks_dropped` | Cuts whose bark or branch fell at the cutter's feet, its load too full to take it (D57, amended 25 November 2026: a body no longer cuts what it cannot carry, so only a load filled during the gesture counts here) | count |
| `hands.trees.cuts.trunk.*` | The cuts ended on a trunk, the cuts being counted by the part of the tree cut (D57, amended 27 November 2026, trees in parts); each `done` and `gave` (something came of it: a bark, chips, a green branch). In `hands.tried[]` and in the deeds' names a cut on a branch is told apart: `on` is `birch branch`, the deed `cut birch branch with flint` | `{done, gave}` |
| `hands.trees.cuts.branch.*` | The same for the cuts on a branch | `{done, gave}` |
| `hands.trees.bites` | Cuts that bit a trunk's living wood: the tool worked it, chips fell and the tree's notch deepened | count |
| `hands.trees.chips_g` | The chips that fell from the trunks bitten | grams |
| `hands.trees.branches_taken` | Green branches taken off standing trees | count |
| `hands.trees.felled[]` | The trees felled, in the order they fell: `day`, `body` and `tribe` (who gave the last cut; the notch is the sum of every cutter's), `species`, `trunk_mm` (how thick its trunk was), `log_g` (the log it left) | list |
| `hands.work.in_a_trial.*` | The gestures ended by a body in a trial of its hands (D57, amended 28 November 2026, "seen is not kept"): `gestures`, those that `led_to_food` (read backwards from each put-in of food that held: the thing it was put in, the gesture that gave that thing, the thing that gesture was done on or with, and so on), and `led_percent` | `{gestures, led_to_food, led_percent}` |
| `hands.work.outside.*` | The same for the gestures ended outside any trial of the hands: the deeds kept, done again | `{gestures, led_to_food, led_percent}` |
| `hands.work.deeds_seen` | Deeds seen give a thing in a trial of the hands, each counted once a trial (`News::DeedSeen`): a memory, not a deed kept | count |
| `hands.work.deeds_kept` | Deeds the hands kept at a trial's end, being of a chain that relieved a lived problem (`News::DeedKept`) | count |
| `hands.work.deeds_kept_own` | Of `deeds_kept`, those kept as a kept trial's own: all of them since the one verdict of 28 November 2026 (before, the rest were left by a trial not kept whose chain had served) | count |
| `hands.work.barks_lifted` | Pieces of bark lifted off trunks (`Event::BarkLifted`) | count |
| `hands.work.trees_felled` | The trees felled (the length of `hands.trees.felled[]`) | count |
| `hands.work.trials_kept` | The trials of the hands ended judged, by their one verdict (D50 and D57, amended 28 November 2026): kept if and only if a chain of the trial served its lived problem (`News::Tried` of the hands). A trial ended unjudged (nothing tried, lapsed, cut short with no chain) is in neither | count |
| `hands.work.trials_not_kept` | The trials of the hands ended judged and not kept, by the same verdict (see `hands.work.trials_kept`) | count |
| `hands.work.not_as_told` | Deeds done for what they give on a thing that did not give it into the hands, remembered of that thing and not done again on it (`News::NotAsTold`; D57, amended 28 November 2026) | count |
| `hands.work.known_results.*` | A known result is not tried again (D57, amended 28 November 2026, third round): `tales_all_known` (tales of the hands that would have opened a trial and did not, the listener knowing what every deed of them gives: `News::TaleKnown`); `set_aside_at_draws` (different gestures set aside at a draw because the body remembers the thing they give, which brought it nothing, summed over the draws: `News::Skipped`, `known`; those set aside for having given nothing stay in `hands.put_in.skipped_for_a_failure_remembered`); `taken_up_again_heard` and `taken_up_again_drawn` (deeds of a known result taken up again once its memory has grown uncertain (since 4 December 2026, D66 amended; before, by the rare chance `again_permille`), as the aim of a tale or drawn in a trial: `News::TakenUpAgain`) | counts |
| `hands.work.known_results.memory.*` | The memory of results of the living past infancy at the last age-year's end, a deed counted once a person: `people`; `median` and `max` results remembered a person (what gave a thing and is not kept, plus what gave nothing); `gave_a_thing_median` and `gave_a_thing_max` (the first kind alone); `bytes_median` and `bytes_max` (six bytes a result); `null` with nobody | counts, bytes |
| `hands.work.free_hands.*` | Free hands (D57, amended 28 November 2026): the things `laid` at the feet for a gesture; `taken_back` (of them `taken_back_late`, after the body had gone beyond its hands' sight); `left` behind (the body went beyond its hands' sight of them; such a thing may still be taken back late, or lost); `taken_by_another` (the carrier seen); `gone` where they lay (eaten, spoiled, torn); `let_be` (not wanted any more, or not carried with what was preferred); `forgotten` (not seen for `hands.laid_days`, told; N1, 10 December 2026: before, past 32 things the oldest was forgotten silently); `at_fire_gone` and `at_fire_forgotten`, the same of the things laid at a hearth to stay | counts |
| `hands.put_in.*` | The put-in as a gesture (D57, amended 27 November 2026: nothing holds by itself), over the run: `hollow_makers` (people who folded a thing into a hollow), `found_put_in` (of them, who then put a thing in a hollow and it held) and `never_found` (who never did); `days_from_hollow_to_put_in` (the days between a person's first hollow and its first put-in that held: `min`, `median`, the lower of two, `max`; `null` when nobody found it); `people_who_put_in` (all who had a put-in hold, makers or not); `tried` (the put-ins ended: `held`, `nothing`); `skipped_for_a_failure_remembered` (different gestures set aside at a draw because the body remembered they gave nothing in its hands, summed over the draws); `people_who_failed` (who had a cut, a fold or a put-in give nothing or break the thing) and `same_failure_repeated` (each such person's most repeated failure of one same gesture, on the same kind with the same kind: `min`, `median`, `max`; `null` when none failed); `knowers_by_hollow` (the living past infancy who know a put-in of food in each kind of hollow, counted once a hollow whatever the foods their deeds name: a put-in known serves for any loose food); `known[]` (the deeds the living past infancy know at the run's end: `deed`, `knowers`, and `from_a_kept_trial`, those of them who hold it from a kept trial of their own, the rest holding it from a trial under way or from `--hands-known`) | object |
| `hands.put_in.knowers_by_hollow.*` | The living past infancy who know a put-in of food in each kind of hollow, keyed by `hollow <material>` (the start kit, 20 December 2026: founders hold it from birth) | count |
| `hands.put_in.tried.*` | The put-ins ended (see `hands.put_in.*`): `held`, `nothing` | count |
| `hands.put_in.days_from_hollow_to_put_in.*` | `min`, `median`, `max` (see `hands.put_in.*`); the object is `null` when nobody found it | days |
| `hands.put_in.same_failure_repeated.*` | `min`, `median`, `max` (see `hands.put_in.*`); the object is `null` when nobody failed | count |
| `hands.put_in.known[].*` | `deed`, `knowers`, `from_a_kept_trial` (see `hands.put_in.*`) | name, count |
| `hands.tribes[]` | One per tribe | list |
| `hands.tribes[].put_in.*` | The same for the tribe alone, as `hands.put_in` | object |
| `hands.tribes[].put_in.tried.*` | The put-ins ended (see `hands.put_in.*`): `held`, `nothing` | count |
| `hands.tribes[].put_in.days_from_hollow_to_put_in.*` | `min`, `median`, `max` (see `hands.put_in.*`); the object is `null` when nobody found it | days |
| `hands.tribes[].put_in.same_failure_repeated.*` | `min`, `median`, `max` (see `hands.put_in.*`); the object is `null` when nobody failed | count |
| `hands.tribes[].put_in.known[].*` | `deed`, `knowers`, `from_a_kept_trial` (see `hands.put_in.*`) | name, count |
| `hands.tribes[].put_in.knowers_by_hollow.*` | The same as `hands.put_in.knowers_by_hollow.*`, within the tribe | count |
| `hands.tribes[].tribe` | Its name | `"A"` or `"B"` |
| `hands.tribes[].first` | Its first container, as `hands.first`: the second tribe finding it alone, or not | object or null |
| `hands.tribes[].makers` | Its bodies that made one | count |
| `hands.tribes[].told` | Tellings by its tellers | count |
| `hands.tribes[].heard_from_tribe` | Listeners of a teller of this tribe | count |
| `hands.tribes[].years[]` | By age-year from 1 | list |
| `hands.tribes[].years[].age_year` | The age-year | from 1 |
| `hands.tribes[].years[].living` | Living past infancy at its end | count |
| `hands.tribes[].years[].carriers` | Of them, carrying a container | count |
| `hands.tribes[].years[].served_carriers` | Of the living, carrying a thing that once served them (a flint whose cut gave something, a container that held food beyond the arms), kept by their memory of use (D57, 25 November 2026) | count |
| `hands.tribes[].years[].made` | Containers made | count |
| `hands.tribes[].years[].remade` | Of them, remakes after a tear | count |
| `hands.tribes[].years[].torn` | Containers torn | count |
| `hands.tribes[].years[].trials` | Trials of the hands begun | count |
| `hands.tribes[].years[].trials_heard` | Of them, on a tale heard | count |
| `hands.tribes[].years[].kept` | Trials of the hands kept | count |
| `hands.tribes[].years[].untried` | Trials of the hands ended unjudged, no gesture new to the hands having been begun in their days, nothing new being within reach (D57, amended 25 November 2026): no lesson told, no will moved | count |
| `hands.tribes[].years[].drew_free` | Trials of the hands begun on no tale that drew a gesture at random | count |
| `hands.tribes[].years[].drew_heard` | Trials of the hands begun on a tale that drew a gesture at random, no gesture heard being possible there (D57, amended 25 November 2026); `drew_free + drew_heard` are the trials that truly tried something new | count |
| `hands.tribes[].years[].tools_taken` | Tools taken up for a cut known or heard, when none was carried (D57, amended 25 November 2026: "cut a birch with a flint" holds the flint) | count |
| `hands.tribes[].years[].home_with_kj` | The food carried at nightfall by the grown at home (within `HOME_TILES` of it) with a container, a night's mean; null without such a night | kJ |
| `hands.tribes[].years[].home_with_nights` | The nights counted | count |
| `hands.tribes[].years[].home_without_kj` | The same without a container | kJ |
| `hands.tribes[].years[].home_without_nights` | The nights counted | count |
| `hands.tribes[].years[].noon_tiles_x10` | The grown's distance from home at noon, on each axis the larger, mean × 10 | tiles × 10 |
| `hands.tribes[].years[].home_changes` | Homes changed in the age-year (`home_changes`) | count |
| `settlements[]` | The settlements at each year's end and the run's (24 November 2026): the living whose homes lie within 64 tiles (`SETTLEMENT_TILES`, its own measure since 24 November 2026, no longer `mate_within_tiles`) of one another on each axis, link by link; an infant counted at its carrier's home, a body without a mind where it stands | list |
| `settlements[].year` | The year | integer |
| `settlements[].groups[]` | Its settlements, the largest first | list |
| `settlements[].groups[].at` | The mean of its homes | `[x, y]` tiles |
| `settlements[].groups[].people` | The living there | count |
| `settlements[].groups[].by_tribe` | Of them, the first and the second tribe's | `[count, count]` |
| `home_changes[]` | Each grown body's home changed between two dawns, whatever moved it (24 November 2026, why daughter villages); since D70 (3 December 2026) only a change of more than `HOME_TILES` (6) tiles on an axis: the spot one lies on shifting within its home's reach is no move, against the settlements of the dawn before: the others' homes linked within `SETTLEMENT_TILES` (64) on each axis, link by link; a village is such a settlement of 10 or more that does not reach the old home | list |
| `home_changes[].day` | The dawn it was seen | day |
| `home_changes[].body` | Who | id |
| `home_changes[].tribe` | Its tribe | 0 or 1 |
| `home_changes[].from` | The home before | `[x, y]` tiles |
| `home_changes[].to` | The home after | `[x, y]` tiles |
| `home_changes[].with` | The other grown bodies whose home changed the same dawn to within reach of this new home | count |
| `home_changes[].left_people` | The people of the settlements the old home reached, the mover out | count |
| `home_changes[].joined_people` | The people of the settlements the new home reaches, the mover out | count |
| `home_changes[].villages` | The villages there were | count |
| `home_changes[].knew_villages` | Of them, those the mover knew a place within reach of | count |
| `home_changes[].nearest_village` | The nearest village to the new home, `{tiles, people}`; null without any | object or null |
| `home_changes[].known_places` | The places the mover knew of | count |
| `home_changes[].camp_from` | The campement (D64's number) the old home was of at the dawn before (2 December 2026, the lab's thread of departures); null without any | id or null |
| `home_changes[].camp_to` | The campement the new home is of at this dawn; null without any | id or null |
| `nights_apart[]` | The fertile couples' dawns, by age-year from the first (24 November 2026, the project lead: births need couples together at night): every dawn of a fertile woman not with child whose partner, a man, is in the world (the other of her latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, her written spouse); apart is farther than `mate_within_tiles` on either axis. Each dawn apart has one cause, the first that holds for one of the two away from its home | list, one per year |
| `nights_apart[].dawns` | The fertile couples' dawns | dawns |
| `nights_apart[].together` | Those spent together | dawns |
| `nights_apart[].homes_apart` | Apart: their homes farther apart than `mate_within_tiles` | dawns |
| `nights_apart[].sleep_out` | Apart: one away from home sleeps out by its way (D50) | dawns |
| `nights_apart[].goal` | Apart: one away from home holds a goal beyond a day (D56) | dawns |
| `nights_apart[].home_trial` | Apart: one away from home is on its home trial | dawns |
| `nights_apart[].caught_out` | Apart: none of these; the night caught one out | dawns |
| `nights_out[]` | The grown bodies' dawns, by age-year from the first (25 November 2026, the project lead: do small groups ever spend nights out together?); away is a night spent out of its campement (16 December 2026, the project lead: « si je dors à côté, à 50 mètres, je suis quand même chez moi… un périmètre autour du camp… si la personne est réveillée avant l'aube, c'est ok »): at camp when it lay down to sleep within its campement, the homes chained within `camps.chain_tiles` (D64, the reach that links homes into one campement; the campement it belonged to when the light ended), and stood within it, asleep or up, for more than half the night's ticks from the light's end (`night_from_percent`) to the dawn; otherwise away (`NightsProbe::out`, the same night as `night_classes`). Before 16 December 2026, away was a last lay farther from its home's tile than the fire's reach (`trials.imitate_tiles`), kept as `off_tile` | list, one per year |
| `nights_out[].dawns` | The grown bodies' dawns | dawns |
| `nights_out[].away` | Those away from home: the night spent out of its campement | dawns |
| `nights_out[].off_tile` | Those whose last lay since the dawn before (or where they stand, never lain) was farther from their home's tile than the fire's reach on either axis: the count before 16 December 2026, kept to read beside `away` | dawns |
| `nights_out[].asleep` | Of them, asleep | dawns |
| `nights_out[].in_company` | Of them, with two or more other grown bodies away from their own homes lying within the fire's reach: a group's night out | dawns |
| `nights_out[].dark_walk_min` | The minutes the grown bodies walked in their nights, from the light's end (`night_from_percent`) to the dawn, all of them (17 December 2026, the evening one weighing: read beside `away`, whose half-night line a late return crosses by a few minutes); over `dawns`, a person-night's | minutes |
| `nights_out_by_day` | The grown bodies' dawns and those of them away from home (as `nights_out[].away`), dawn by dawn, as `[dawns, away]` (1 December 2026: to read the nights out against the moon's phase) | list of pairs |
| `pooling.on` | Food pooled at the hearth (D58, 25 November 2026), its own block: whether food was pooled (the content's `pooling` section on and the fire lit; `--no-pooling` turns it off) | `true` or `false` |
| `pooling.care` | Whether the care for the young's coming days was on (`--no-care` turns it off) | `true` or `false` |
| `pooling.fed_until_years` | The age the hearth feeds a child until; 0 when who the hearth feeds is read from the dependence count (`pooling.by_count`, D69 step 3) | years |
| `pooling.totals.*` | Over the run, all hearths: `put_kj` put down at a reserve, `eaten_kj` eaten from one, `eaten_young_kj` of it eaten by the young (under sixteen), `spoiled_kj` spoiled there. Since 18 December 2026 (D58 amended, the pile removed): the food laid where its layers sleep, `put_kj` laid, `eaten_kj` eaten off such a heap (by anyone, a handful handed included), `spoiled_kj` spoiled lying | kJ |
| `pooling.hunger_bar.*.*` | The hunger bar (D58, amended 25 November 2026), over the run: the meals of the hearth's food a hungry body ate because its hunger gave way, `on_the_way` (food it carried for its hearth, eaten away from the reserve) and `despite_the_young` (from the reserve, when the young of the hearth would otherwise have kept it), each split `very_hungry` (fat left under `very_hungry_fat_percent`, its will not keeping it that game day) and `starving` (under `starving_fat_percent`). Counted when the body decides the meal, one an eating gesture; all zero without the content's bar Since 29 November 2026 (D58 amended: a hungry body eats from what it carries before it lays it down, whatever its fat or its will) `on_the_way` is always 0; `despite_the_young` is unchanged. Since 18 December 2026 (D58 amended, the pile removed) nothing is the hearth's food any more: it stays 0. | meals |
| `pooling.children.*` | `young` and `under_eight`, the bodies under sixteen and under eight at some point of the run (born in it, or that young at the start); `dead_before_sixteen` and `dead_before_eight`, of them dead before that age; `born`, born in the run | bodies |
| `pooling.parents.*` | The grown (sixteen and more) at each nightfall who are parents of a living child under eight: `body_days`; `out`, the body-days it went farther from its home than `HOME_TILES` (6) on either axis at some step (to drink too); `gathered`, the body-days it gathered something; `tiles`, tiles walked in all, `tiles_per_day` a body-day; `fatigue_at_nightfall`, the mean fatigue then; `thin`, `weak`, the body-days thin or weak at nightfall | body-days, tiles, points |
| `pooling.others.*` | The same for the other grown | body-days, tiles, points |
| `pooling.days[].*` | Day by day (from 1): `day`; `reserve_dawn_kj` (all reserves at dawn), `put_kj`, `eaten_kj`, `spoiled_kj`; `grown` and `out` (the grown at nightfall, and those that went out that day), `out_percent`; `gathered` and `gathered_percent` (those that gathered something that day: going out to drink is not working); `gathering_for` (the bodies that set out at dawn to gather for their hearth beyond their own store), `seen_kj` and `cared_kj` (what for: their own seen hungry, their care, before the greater is taken) | kJ, bodies, % |
| `pooling.days[].hearths[].*` | Each hearth that day: `camp` (`[x, y]`, its place's middle), `dawn_kj`, `put_kj`, `eaten_kj`, `eaten_young_kj`, `spoiled_kj`. Since 18 December 2026: each campement's food laid where its layers sleep, `camp` its fire (the layer's, or the eater's for `eaten_kj`), `dawn_kj` the heaps lying at dawn | kJ |
| `pooling.days[].eaters.*` | Who ate at the hearths that day (the food carried home, 25 November 2026): `under_eight_kj` (children under eight, fed by the hearth), `eight_to_sixteen_kj`, `parents_kj` (the grown parents of a living child under eight, read at the day's first tick), `others_kj` (the other grown) Since 18 December 2026: who ate off the food laid where its layers sleep. | kJ |
| `pooling.eaters.*` | The same over the run | kJ |
| `pooling.hunger_deaths[].*` | Every death of hunger (measures only, 25 November 2026), read at the body's last living tick, its vitality under a point (it thinks no more, eats no more, carries the same until it dies): `day`, `body` (its id), `tribe`, `at` (`[x, y]`, where it died); `carried_kj`, the food it carried, not spoiled; `hearth_kj`, of it what it carried for its hearth (D58, not its own to eat), `own_kj` the rest; `camp_tiles`, from where it died to its hearth's camp, on the longer axis; `ticks_since_meal` and `hours_since_meal` (game ticks and whole game hours, a 24th of the game day, since it last ate anything, `null` if it never ate in the run); `age_years` (whole age-years), `will` (0 to 100), `parent_under_8` (a parent of a living child under eight); `reserve_kj`, its hearth's reserve then (0: empty; `null` without pooling); `hunger`, its hunger gauge (0 to 100). Every field but `day`, `body`, `tribe`, `at` and the meal is `null` when its vitality emptied in one tick (no last living tick seen) | kJ, tiles, ticks, game days, age-years, points |
| `pooling.arms.parents.*` | The gathers of the grown parents of a living child under eight (read at the day's first tick), ended over the run: `gathers` (every gather ended); `full`, those ended because the body could carry no more; of them `full_arms` (its arms alone full: no container, its loose food at `movement.hands_g` by its size, D57), `full_containers` (arms and containers full), `full_load` (its whole load full, `carry_capacity_g`); `left_kj`, what the plant still held of that crop when a gather ended full (left there, for later or for others); `left_unknown`, full gathers whose plant could not be read (begun and ended in one tick); `gathered_kj`, what the full gathers had gathered | gathers, kJ |
| `pooling.arms.others.*` | The same for the other grown | gathers, kJ |
| `pooling.arms.young.*` | The same for the young (under sixteen) | gathers, kJ |
| `pooling.hollows.*` | The hollows in gathering (D57, amended 20 December 2026: a hollow held takes the arms; one gathers into a hollow set down): `laid`, hollows a body set down (for any reason); `gathers`, gathers begun into a hollow lying; `full`, of them those ended with the hollow full; `gathered_g`, the grams gathered into hollows lying; `taken_with_food`, hollows taken up with food in them, and `taken_food_g`, that food; `taken`, hollows taken up with food or not; `left`, hollows a body left behind (went beyond its hands' sight of, or let be), once a body and a hollow, and of them `left_with_food` with food in them then, `left_food_g` that food | counts, g |
| `pooling.trips_home.*` | The trips home of the grown (from 20 December 2026): each coming back within `sim::brain::HOME_TILES` of its camp after it went beyond (the outings of `gathering_measure`): `trips`; `food_g`, the loose food it carried then; `food_g_per_trip`; `with_hollow`, the trips home with food in a hollow carried; `hollow_g`, that food | trips, g |
| `pooling.hungry_hours.awake`, `.food_in_arms`, `.sitting` | Once a game hour, every body past infancy awake with its hunger at 90 points or more; of them, those with food in their arms or a hollow they hold, and those sitting (not walking, not gathering, no gesture under way). Since 23 December 2026 | body-hours |
| `pooling.arms.hunger_at_full_arms.*` | The hunger gauge at each gather ended with the arms alone full: `tenths`, eleven counts by tenth of the gauge, the first for 0–9 points, the last for 100 (full); `full_by_reserve`, of those at 100, four counts by the fat reserve left (0–24 %, 25–49 %, 50–74 %, 75–100 %): the gauge full only says the fat is burning, the reserve says how near starving | gathers |
| `pooling.intake.parents.*` | The grown parents of a living child under eight (at the day's first tick), each body's season by class (a body changing class in a season counts in both): `adult_seasons`, `body_days` (nightfalls lived), `eaten_kj` (everything it ate, from nightfall to nightfall), `hearth_kj` (of it, from its hearth's reserve), `need_kj` (its day's burn at each nightfall, walking not counted: some 6 % more), `eaten_percent` (eaten against need, all its days); then the adult-seasons by their own eaten against need: `under_half`, `half_to_three_quarters`, `three_quarters_to_full`, `full_or_more` | kJ, body-days, %, adult-seasons |
| `pooling.intake.others.*` | The same for the other grown | kJ, body-days, %, adult-seasons |
| `pooling.intake.seasons[].*` | The same season by season: `cycle` (from 1), `season`, then `parents` and `others` | cycles |
| `pooling.intake.seasons[].parents.*` | That season's parents, as `pooling.intake.parents` | as above |
| `pooling.intake.seasons[].others.*` | That season's other grown, as `pooling.intake.others` | as above |
| `pooling.carrying.*.*` | Hunger while carrying food for the hearth (25 November 2026): histograms of the hunger gauge, each `tenths` and `full_by_reserve` as `pooling.arms.hunger_at_full_arms` (the brain's `HUNGRY` is 50, the sixth tenth). Sampled at **every thought** of a body holding food for its hearth (what it carries for its hearth, or put down at that thought, no more than the food it carries): `ate_own`, it chose to eat food it carries; `ate_hearth`, to eat at its hearth's reserve; `ate_lying`, food lying about; then, hungry (gauge at 50 or more) and not eating: `hungry_putting_down`, it put food down at its hearth; `hungry_blocked`, anything else, all it carries being its hearth's (nothing of its own to eat, D58); `hungry_own_left`, anything else with food of its own beyond it. And **once a game hour**, every body holding food for its hearth: `hours_blocked` (all it carries its hearth's), `hours_own_left` (food of its own beyond it). A thought is the brain's: a body walking home thinks seldom (D53), so the hourly counts weigh the time held Since 29 November 2026 a hungry body eats what it carries first (D58 amended): `hungry_putting_down` and `hungry_blocked` are left only to the rare thoughts that answer something else first (thirst, a young one fed). Since 18 December 2026 (D58 amended, the pile removed) no food is carried for the hearth: it stays empty. | thoughts, body-hours |
| `conception.gain_days` | The conceptions (measures only, 25 November 2026), their own block: the content's `conceive_gain_days`, the dawns over which a woman's reserve gain is read (D49, amended 23 December 2026: fertility follows the energy balance; before 25 November `gate_percent`, the reserve gate) | dawns |
| `conception.by_gain.*.*` | The checks that reached the draw (every condition met) by the woman's reserve gain (`Body::reserve_gain_percent`, the mean a day over the last `gain_days` dawns, in per cent of her day's need): the law's classes since 23 December 2026 (before: `falling`, `slow`, `good`): `even` (0 or above), `deficit_to_8`, `deficit_to_22`, `deficit_to_42`, `deficit_over_42`; each with `met` (the checks) and `conceived` (those that conceived) | checks |
| `conception.checks.*` | Every check of a fertile woman (16 to 42) at a dawn the world's conception rule runs (every dawn since O63, 4 December 2026; before, the quarter's first `conceive_nights` days), by the first condition that barred her, in the rule's order: `pregnant` (with child already); `weak` (under the content's `weak_percent` of her reserve: no chance; until 25 November 2026 `reserve_0_25`, `reserve_25_50`, `reserve_50_80`, under the old gate); `infant` (an infant in her arms); `no_act` (no act of a man held in her body's window, `life.conceive_window_days`, `World::seed_held`; since 29 December 2026, the child comes from the act, D49 amended: before, `never_wed`, `widowed`, `parted` for no spouse and `spouse_far` for her spouse beyond `mate_within_tiles`); `draw_no` (every condition met, the quarter's draw said no; also one who died in that very tick); `conceived`. Read on the world just before the tick that runs the rule (what runs before it in that tick touches no body), whether she conceived read just after it from her pregnancy | checks |
| `conception.woman_quarters.*` | The same by woman-quarter (a woman's quarter of an age-year, checked on every dawn, each with its own draw since O63, so the checks over-count): `conceived` when she conceived on one check; else the condition that barred every check of the quarter, under the same keys; `mixed` otherwise; `total`, the woman-quarters checked | woman-quarters |
| `conception.lost[]` | Every pregnancy lost (D49: she grew weak), in order: `day` (from 1), `mother` (the body's id), `reserve_percent` (her reserve left then, in per cent of the whole, read at the loss's tick) | day, id, % |
| `conception.fathers.*` | The conceptions by who the father is to the mother at that dawn (29 December 2026, the child comes from the act; before, `conception.spouse_far[]`, the checks barred by her spouse being far): `partner` (her partner, the other of her latest observed pair, `couples_observed`), `other` (another man while she has a partner in the world), `no_partner` (a man while she has none, or only one gone from the world). Lot 9 step 2, 30 December 2026: before, `spouse` / `other` / `unwed`, by the world's register | conceptions |
| `conception.fathers_first_act.*` | The same conceptions against the second reading of the observed pairs (`couples_observed.first_act`, 30 December 2026): `partner` (the father one of her first act partners at the latest dawn she was in such a pair), `other` (another man while one of them is in the world), `no_partner` (a man while she has none, or only ones gone from the world) | conceptions |
| `conception.held.*` | The living children born in the run, at its end, by who holds them his in his own head (29 December 2026, the father is a belief; the register is read here by the measure only): `children` (how many), `partner` (their mother's partner at the run's end, the other of her latest observed pair, holds it his; lot 9 step 2, 30 December 2026: before, `spouse`, her written one), `register_father` (the man of the act holds it his), `another` (a man who is neither does), `nobody` (no living man does). A child may count in several | children |
| `conception.lore.*` | The living heads at the run's end, by what each holds of a child to come (29 December 2026, `sim::brain::child`; a measure, the source of no decision): `founders` and `born` (the heads of each kind, the infants among them), `founders_length` and `born_length` (those who hold a length a child takes to come: lived by a mother, told at the fire, or the start kit's word), `founders_act_gives` and `born_act_gives` (those who hold that a child comes of an act between a man and a woman), `expecting_begun` (the times, over the run, a man began to believe a child to come his: he saw her belly when her body showed it, held an act made with her, and held that a child comes of an act) | heads, times |
| `conception.births` | Children born in the run | count |
| `conception.birth_days` | Their days, in order | days from 1 |
| `conception.seasons[].*` | Season by season of the run: `cycle` (from 1), `season`; at every dawn, `fertile_dawns` (the fertile women), `rising` (of them, their reserve gain over 0; `above_gate` until 25 November 2026), `free_dawns` (the fertile women neither with child nor with an infant in her arms) and `free_rising` (of them, rising) | woman-dawns |
| `meetings.hour_ticks` | The meetings between tribes (measures only, 25 November 2026; the project lead doubted the tribes never meet, read at noon alone), their own block: the world is read at the first tick of every game hour, every this many ticks (a day's ticks over 24) | ticks |
| `meetings.hours` | Game hours read | hours |
| `meetings.hours_in_sight` | Hours with at least one pair in sight: two living bodies of different tribes, neither carried, within the sight of one of them (the sim's own, `World::sight_tiles_at`, D32: by the ground each stands on, 60 tiles on open ground, 25 in the heart of a wood; tiles on the longer axis, a tile a metre) | hours |
| `meetings.pair_hours` | Pairs in sight, summed over the hours | pair-hours |
| `meetings.pairs` | Distinct pairs of bodies ever in sight | pairs |
| `meetings.first_day` | The day of the first hour with a pair in sight; `null` when none | day from 1 |
| `meetings.first_hour` | Its game hour, 0 at dawn to 23; `null` when none | hour |
| `meetings.seen[].*` | The first 12 hours with a pair in sight, in order: `day`, `hour`, the nearest pair in sight that hour, `a` and `b` (body ids, the lower first) with `a_at` and `b_at` (`[x, y]` tiles), `tiles` between them (longer axis), `pairs` in sight that hour | day, hour, id, tiles, pairs |
| `meetings.seasons[].*` | Season by season of the run: `cycle` (from 1), `season`, `hours` read, `hours_in_sight`; the nearest two bodies of different tribes over its hours, in sight or not: `nearest_tiles`, `nearest_day`, `nearest_hour`, `nearest_at` (two `{body, at}`, `at` as `[x, y]` tiles); `null` with fewer than two tribes alive. The cost: the living sorted by x once an hour, then a sweep comparing a body only with those within the larger of the widest sight and the nearest found so far on x (every pair at worst, 1,770 comparisons an hour for sixty bodies), and one look at the ground under each body: measured at 6 µs an hour for sixty bodies, 0.06 s over 400 journées | cycles, hours, tiles, day, hour, id |
| `meetings.seasons[].nearest_at[].*` | The season's nearest two: `body` (id) and `at` (`[x, y]` tiles) | id, tiles |
| `reach[]` | How far the living went, year by year (24 November 2026, the brain in walking time: "Faut le passer non en mètres, mais en temps de marche"). A walk is in game minutes (a 1,440th of the game day) of each one's own walk, at the pace it felt at its last nightfall on the ground it lay on (the reference ground's before any), straight from its home; tiles beside | list |
| `reach[].year` | The year | integer |
| `reach[].gathers` | The gathers ended that year | count |
| `reach[].gather_minutes_x10_median` | Where each gather ended, from the gatherer's home: the median | tenths of a game minute |
| `reach[].gather_minutes_x10_p90` | The same, the 90th centile | tenths of a game minute |
| `reach[].gather_tiles_median` | The median in tiles | tiles |
| `reach[].gather_tiles_p90` | The 90th centile in tiles | tiles |
| `reach[].notebook_places_mean` | The places in the notebook of each grown one at each dawn (D53), on average, rounded down | count |
| `reach[].notebook_farthest_minutes_x10_median` | The notebook's farthest place from home, at each dawn of each grown one: the median | tenths of a game minute |
| `reach[].notebook_farthest_minutes_x10_max` | The same, the most | tenths of a game minute |
| `reach[].notebook_farthest_tiles_median` | The median in tiles | tiles |
| `reach[].notebook_farthest_tiles_max` | The most in tiles | tiles |
| `reach[].forgotten` | The places the notebooks forgot for want of room (`thought.places_remembered`) | count |
| `reach[].forgotten_tiles_mean` | How far from home they lay, on average, rounded down | tiles |
| `problems.on` | The problems (D50 and D57, amended 26 November 2026), their own block, last: whether the content remembers any (`content/needs.ron`, section `problems`); `false` in the control run `--no-problems` | bool |
| `problems.person_days` | The living counted once a day, summed: the person-days the rates below are taken over | person-days |
| `problems.kinds[].*` | Each kind of the content, in its order: `refusal` (today `full`: a gathering stopped with the arms full, the plant still bearing, nothing it carries lying in a hollow; lived once an armful since 30 November 2026: filled again after it only ate from them, the same armful is not lived again) (`property`, the label that tied it to a property of the materials, is gone since 27 November 2026: no decision read it; since 2 December 2026, D63, also `cold`, woken at dawn with the cold gauge at the content's `cold_woke_points`, 50, or more, and `burnt`, a burn, a mark of D59 that no trial answers); `lived` (times a body lived it), `lived_per_1000_person_days`, `lived_hungry` (of them, lived at the brain's `HUNGRY`, 50, or more); empty when off | count, per 1,000 person-days |
| `problems.kinds[].trials.*` | The trials of the hands begun from it: `waited` (times the will made a body mean to try it and it could not begin there and then: not free, or nothing new to gesture around; the problem waits on its list), `began`, `began_on_the_spot` (there and then, where it was lived), `began_later` (at a later free moment, a calm thought by day or nightfall, from the top of its things to think about), `began_on_a_tale` (of them, aimed first at deeds told at the fire with the same problem), `kept` (a later gathering stopped full found the body carrying more than its arms alone, and its hands learnt something), `abandoned` (`gives_up_seasons` passed with the problem lived again unmoved), `untried` (ended unjudged: nothing new tried), `lapsed` (ended unjudged: its time out, the problem never back). Each is also a trial of the hands in `hands` and in the trial lines | trials |
| `problems.first_container_day` | The day the first container was made (the same as `hands.first.day`); `null` when none | day from 1 |
| `problems.drew_free` | Gestures drawn at random in trials of the hands begun on no tale, over the run (the sum of `hands.tribes[].years[].drew_free`) | trials |
| `problems.drew_heard` | The same in trials begun on a tale (the sum of `drew_heard`) | trials |
| `problems.cycles[].*` | At each cycle's last tick, and the run's: `cycle` (from 1), `living` (infants aside), `carriers` (of them, carrying a container), `mean_will` (their mean will, 0 to 100, rounded to the point) | cycle, bodies, will |
| `problems.carry.*` | The act « carry home and lay » (the store found, 21 December 2026; D50, D58, D66 amended the same day): `drawn` (times a trial's draw gave it), `told` (founders who hold it from the start kit), `kept[]` (each kept by a trial judged on its problem: `day`, `body`, `problem`, the refusal its trial was begun from), `fell[]` (each count fallen: `day`, `body`), `faded`, `holders_end[]` (the bodies alive holding it at the last cycle's end, or the run's) | counts, days from 1, body ids |
| `problems.judge.on_outcome` | The judge of this run (D57, amended 29 November 2026): `true` when it names no gesture (`--judge-on-outcome`), `false` for the written way. Every key below is counted in both ways, for comparison; in the written way a deed kept is a superstition only in the rare trial kept from another problem's chain | boolean |
| `problems.judge.kinds[].*` | By the kind of problem the kept trial was begun from (`none`: a trial of the hands begun from no problem), read from the hands' news of the deeds kept (`DeedKept`), one kept trial being the deeds said together: `refusal`, `kept_trials`, `true_keeps` (trials that kept the deed the written way names for that problem, a put-in of loose food for `full` and of water for `thirst`, or a deed of its chain in the trial's thread: the fold that gave that hollow, the cut that gave that bark, the flint taken up for that cut), `superstitions_only` (trials that kept none of those), `kept_from_a_tale` (of the kept trials, those begun aimed at deeds told at the fire with the same problem), `deeds_kept`, `superstitions_kept` (deeds kept off that chain) | trials, deeds |
| `problems.judge.first_true_keep[].*` | By tribe and kind lived: `tribe`, `refusal`, `first_lived_day` (the first day someone of the tribe lived it), `first_true_keep_day` (the first day someone of the tribe kept a true answer to it; `null` when none), `journees` (the one less the other; `null` when none) | day from 1, journées |
| `problems.judge.kept_trials[].*` | Each kept trial, in order: `day`, `body`, `tribe`, `refusal`, `from_a_tale`, `deeds[]` (`deed`, its name as in `hands`, and `superstition`). The hands say their kept deeds at their next thought after the verdict: a trial kept in the run's last journée or two may not have said them yet, and is then counted in `problems.kinds[].trials.kept` but not here | day, id |
| `problems.judge.kept_trials[].deeds[].*` | Each deed of a kept trial: `deed`, its name as in `hands`, and `superstition` | name, flag |
| `problems.judge.fates[].*` | What became of the deeds kept (piece 3 of fire, 2 December 2026: does experience undo a superstition?), by the problem the trial was begun from (`refusal`): `superstitions` and `true` (the deeds kept of each class; for `cold`, a true deed is one on the chain of a thing that burned), of them `superstitions_dropped` and `true_dropped` (their body, alive, no longer held them on a later day), and `superstitions_never_redone` and `true_never_redone` (never done again after the keep) | deeds |
| `problems.judge.counts.on` | The count of what follows is played (D66): the content holds the section `causes` | bool |
| `problems.judge.counts.bands[].*` | Each deed kept under the count, by the game minutes a done occasion took it (`band`: `free` under a minute, `up_to_10_min`, `over_10_min`; the study's test (a)) and by `class` (`superstition`: kept from a problem, off the chain of the deed the written way names, as `fates`; `true`: on it; `no_problem`: kept from no problem, it only fades): `kept`, of them `fell` (its balance under zero, both sides counted), `faded` (neither done again nor heard of for its whole and half seasons), `died_holding`, `held` at the run's end, `judged` (both sides counted `each_side` times, or fallen), `fell_of_a_count_heard` (its own lived count would not have made it fall) | deeds |
| `problems.judge.counts.held_doubt_mean` | The mean doubt of the counts held at the run's end, 0 (sure) to 100 (nothing known): the most of short, mixed and heard (`Tally::doubt`) | 0–100 |
| `problems.judge.counts.told` | Counts told at the fires (the night after they moved, `told_per_night` a teller at most) | tellings |
| `problems.judge.counts.told_fell` | Of them, told as fallen ("it does not work") | tellings |
| `problems.judge.counts.told_listeners` | The listeners the counts told reached, summed | listeners |
| `problems.judge.counts.heard` | Counts heard by a listener keeping the same deed and newer than the one it held | hearings |
| `problems.judge.counts.heard_fell` | Of them, told as fallen | hearings |
| `problems.judge.counts.chosen.*` | The ways of doing the weighing chose and the hands then did, by deed (D57 amended 16 December 2026) | choices |
| `problems.judge.counts.looks.looks.*.*` | Far looks made (lot 2 of « apprendre », 17 December 2026; D53's amendment): `leg` at the end of a leg of a search, `chosen` by the weighing, `drawn` in a trial; by the ground where it stood (`rising`, `neither`, `falling`: the land all around) | looks |
| `problems.judge.counts.looks.gaining.*.*` | Of them, the looks whose outcome was above 0 (a water learnt nearer its home than any it knew), the same split | looks |
| `problems.judge.counts.looks.gain_permille.*.*` | Their outcomes summed, the same split: the walk spared over the stay, in the weighing's unit (D67's amendment) | per mille of a day of need |
| `problems.judge.counts.looks.chosen` | Looks the weighing chose (each choice, the walk to a point in view included) | choices |
| `problems.judge.counts.looks.chosen_elsewhere` | Of them, at a point in view, not where it stood | choices |
| `problems.judge.counts.looks.fell` | Counts of looks that fell (worth less than their minutes) or faded | counts |
| `problems.judge.counts.looks.waters_found` | Waters learnt from afar, one a look at most | waters |
| `problems.judge.counts.looks.woods_found` | Kinds of trees learnt from afar, in the one wood a look at most | kinds |
| `problems.judge.counts.seen.good` | Occasions an onlooker saw go well through things another's gestures made or filled (lot 3a of « apprendre », 17 December 2026; D57's amendment): food carried in a thing beyond the arms, water drunk from a hollow away from any drinking place; one an onlooker and a deed walked back | occasions |
| `problems.judge.counts.seen.bad` | Occasions an onlooker saw go badly: a gesture that burnt its doer | occasions |
| `problems.judge.counts.seen.learnt` | Deeds an onlooker's hands kept from what it saw, new to them | deeds |
| `problems.judge.counts.seen.learnt_held` | Of them, still held at the run's end by a living body | deeds |
| `problems.judge.counts.seen.learnt_fell` | Of them, fallen by their count | deeds |
| `problems.judge.counts.seen.learnt_chosen` | The times the weighing chose a deed learnt by sight | choices |
| `problems.judge.counts.seen.by_deed.*` | The deeds learnt by sight, by deed (its name as in `hands`) | deeds |
| `problems.judge.counts.seen.list[].*` | Each deed learnt by sight, in order: `day`, `body` (who saw), `from` (who did it), `deed` | — |
| `problems.judge.counts.lives[].*` | Each deed kept, in order: `body`, `deed`, `refusal`, `superstition`, `kept_day`, `end_day`, `end` (`fell`, `faded`, `died`, `held`), `fell_of_heard`, `cost_minutes` (a done occasion's mean), `done_hundredths` and `not_done_hundredths` (its occasions on each side, lived, seen and heard, in hundredths), `doubt`, `effect_permille` (the share of good occasions done less not done), `shown_percent` (that difference against what its count can show, 100 just shown: under it the count is mixed), `journees_held`, `worth_permille` (what doing it is worth at the run's end, done less not done, in per mille of a day of need, D66 amended 16 December 2026), `chosen` (the times the weighing chose it), `by_sight` (kept from what it saw another do, lot 3a of « apprendre ») | — |
| `problems.judge.redone.*` | The deeds kept done again since they were kept, counted once a day from each keeper's own count of the times its hands did a deed with something coming of it (a gesture that gave nothing is not counted): `keepers` (bodies that kept a deed in the run), `keeper_journees` (their living days, from the day of their first keep), `true` and `superstitions` (gestures done again, by the class the deed was kept with), `per_1000_keeper_journees` (all of them), `superstition_permille` (the superstitions' share), `true_minutes` and `superstition_minutes` (their game minutes: `hands.gesture_minutes` each, a taking up counted 0), `superstition_minutes_per_1000_person_journees` (the superstitions' noise cost over `problems.person_days`) | gestures, game minutes |
| `goals[]` | Each goal held over several days (D56, amended 24 November 2026): `body`, `tribe`, `day` set, `to`, `tiles`, `load_kj` carried then, `end` (`arrived`, `dropped`, `null` while held at the end; decision lot 4: `load`, `hunger` and `thirst` are gone, the day's weighing holds the project or not), `end_day`. Every move chosen is one (decision lot 4: before, only a home beyond a day's walk) | |
| `map.data_uri` | The page's picture of the map at the run's end, the same PNG: the terrain, the camps red, the living white, the dead black | `"data:image/png;base64,…"` |
| `map.tiles_per_pixel` | The scale: one pixel is so many tiles a side (5 on the vivarium's world) | tiles |
| `map.tiles` | The world's size | `[width, height]` tiles |
| `map.pixels` | The picture's size | `[width, height]` pixels |
| `map.legend.*` | The colours of the dots: `camp`, `alive`, `dead` | `[r, g, b]` |
| `bearers.chunk_tiles` | The food map (lab 6): the side of its cell, one chunk | tiles |
| `bearers.margin_chunks` | The map covers only the chunks a tribe's living stood in at some noon (`presence`) and so many chunks around: the whole world would cost some 45 s a run | chunks |
| `bearers.seasons` | The order of the four counts of a cell | `["spring", "summer", "autumn", "winter"]` |
| `bearers.kinds` | The kinds of plants and trees that bear something, in the order of their first meeting | `["apple", …]` |
| `bearers.cells` | Each covered chunk with bearers, placed as the world places them for the bodies: `cx`, `cy` (a chunk's column and row), the bearers in season in each of the four seasons (a kind is in season in a season when it bears on some day of it, in the world's second year), and the three most numerous kinds with their counts, the most numerous first (`kind` an index into `kinds`) | `[[cx, cy, [sp, su, au, wi], [[kind, count], …]], …]` |
| `land_food.ring_tiles` | The land's food (25 November 2026, measures only): what the trees and plants hold, day by day, had nobody picked any (D45, D48), worked out once after the run on the chunks of the food map (`bearers`) and every chunk within the wider ring of a tribe's camp at some noon. The two rings around a camp, on the longer axis | `[500, 1000]` tiles |
| `land_food.grid.cell_tiles` | The whole map by cells (24 December 2026, the study of tribe B's lean spring: is there food farther than the rings, and how far): the side of a cell. Every chunk of the map is read for the grid, once, after the run; `chunks`, `plants`, `bears_g`, `days` and `camps` still count only the land measured | 256 tiles |
| `land_food.grid.cells` | Each cell's column and row, in the order of `days_kj`'s figures | `[[column, row], …]` |
| `land_food.grid.days_kj` | For each noon in the order of `days`, the kilojoules on the plants of each cell, untouched as `days` is | `[[kJ, …], …]` |
| `land_food.chunks` | The chunks measured (a chunk is 32 × 32 tiles, about 0.001 km²) | count |
| `land_food.crops` | The crops, in the order of `content/crops.ron`: `"kind/material"` | `["hazel/hazelnuts", …]` |
| `land_food.kj_per_kg` | Each crop's material's energy (`materials.ron`), in the same order | kJ a kg |
| `land_food.plants` | Each crop's trees or plants on the land measured | count |
| `land_food.bears_g` | Each crop's grams on the land measured, before any picking, crop-year by crop-year from the first (a crop running into the next year counts in the year it began): its kind's lean, usual or rich year around each plant times the plant's share (`World::bears_of_crop`) | `[[grams, …], …]` |
| `land_food.days` | Each noon of the run: the day (from 1), the kilojoules on the plants of the whole land measured then (each crop's `bears_g` of the year on its plant times its curve, `ripen`), and per tribe, in the order of the camps, its camp that noon (the median home of its living past infancy) with the kilojoules within each ring of it, or `null` when the tribe has no living. Untouched: picks are stored by the crop's year, so a past day's leftovers cannot be read after the run | `[[day, kJ, [[[x, y], [kJ, kJ]] or null, …]], …]` |
| `land_food.picked_g` | What each tribe picked, season by season of the run (the `WorkStopped` events' grams): the season from 0 (the first spring; 4 is the second spring), the tribe (0 or 1), and each crop's grams in the order of `crops` | `[[season, tribe, [grams, …]], …]` |
| `land_food.camps[].at` | Each camp a tribe had at some noon, in the order first met | `[x, y]` |
| `land_food.camps[].bears_g` | Each crop's grams within each ring of that camp, before any picking, crop-year by crop-year: what a change of the crops' seasons or curves would put near the camp, worked out without a run | `[[[grams, …], [grams, …]], …]` per crop, rings in the order of `ring_tiles` |
| `relief.cell_tiles` | The relief map (lab 6): one height every so many tiles, twice the map picture's scale | tiles |
| `relief.size` | Its size | `[columns, rows]` |
| `relief.known` | Whether the world has heights (the vivarium's atlas has; a flat test world has not, every height then 0) | `true` or `false` |
| `relief.dm` | The heights at the cells' centres, row by row from the north-west | `[decimetres, …]` |
| `chain.ticks_per_hour` | La chaîne du manque (24 November 2026, the project lead: "Déménager, l'épuisement, aller loin très important… explorer très important"): the measures the rest of the data did not hold, kept by `server/vivarium/src/chain.rs`, a probe that reads the world and the minds and changes nothing. A game hour: a twenty-fourth of a game day | ticks |
| `chain.years[].tribe` | A tribe's year of the chain (the season's year, as `years[]`): the tribe | `"A"` or `"B"` |
| `chain.years[].year` | The year, from 1 | integer |
| `chain.years[].lived_hours` | The living (vitality above 0), counted once a game hour, as the curves' samples count them | person-hours |
| `chain.years[].walker_hours` | Of them, those past infancy: who walk on their own | person-hours |
| `chain.years[].need_kj` | What the living burn: a twenty-fourth of each one's day's need each game hour (a child less, a nursing woman more, an infant nothing); `years[].food.eaten_kj` is set against it, with `walk_kj` | kJ |
| `chain.years[].walk_kj` | What the walkers' walking cost on top of the day's need, as the world charges it (`walk_j_per_m`, less for a smaller body) | kJ |
| `chain.years[].walked_m` | The walkers' walking: the straight stretch between their positions tick after tick, summed | metres |
| `chain.years[].gathering_ticks` | Ticks a walker spent at a work: gathering at a plant or tree (D45); `/ ticks_per_hour` is game hours | ticks |
| `chain.away[]` | Why a grown body away from home at dawn is there, by age-year from the first, in the order of `nights_out` (whose `away` its keys share out): by how it lay down last (since 3 December 2026 what its brain was told that day, from dawn, no longer the walks barred since the dawn before: `stopped` and `stopped_by` gave way to `lost`, `no_way`, `no_way_by`, `chose_here` and `lay_other`), asleep still or since the dawn before (the rested wake with the day, at the dawn's own tick, so `nights_out[].asleep` misses them) | list, one per year |
| `chain.away[].exhausted` | Overcome on its feet: it fell asleep without lying down, its fatigue at the law's `upright_collapse_points` (D34, amended 3 December 2026), or full | dawns |
| `chain.away[].exhausted_walking` | Of them, overcome while walking (it had moved the tick before) | dawns |
| `chain.away[].lost` | Lay down by its brain away from home on the day it was lost in the dark (`News::LostInTheDark`, D61), neither by its way nor for a goal | dawns |
| `chain.away[].no_way` | Lay down by its brain away from home where a walk home stopped with no way left (`News::HomeWalkStopped`, D53), not having moved since, and not lost | dawns |
| `chain.away[].no_way_by.*` | Of them, what stopped that walk, the last of the day: `water`, `rock`, `no_way` or `none` (nothing seen) | dawns |
| `chain.away[].chose_here` | Lay down by its brain away from home on the day it chose to stay where it stood at the dark (`News::Turned`, `stay`, when `dark`), neither lost nor stopped | dawns |
| `chain.away[].lay_other` | Lay down by its brain away from home with none of the above told that day (the dark or drowsiness found it on a plain errand) | dawns |
| `chain.away[].sleep_out` | Laid down where it stood, its way being to sleep out (D50): by choice | dawns |
| `chain.away[].goal` | Laid down where it stood, holding a goal beyond a day (D56): by choice | dawns |
| `chain.away[].trip` | Laid down where it stood, out on a trip it chose at its point of no return or on a morning away (D53, D56, amended 25 November 2026): by choice; counted before `sleep_out` | dawns |
| `chain.away[].lay_at_home` | Laid down within the fire's reach of its home: its home moved away from it since | dawns |
| `chain.away[].awake` | Awake at dawn and never lay down since the dawn before: it walked or stood the night through | dawns |
| `chain.away[].woke` | Awake at dawn, having lain down since the dawn before and risen in the night (to drink, or called away): on its feet away from home; whoever rose with the day (the rested rise at the dawn's own tick) is told by how it lay down | dawns |
| `chain.away[].unseen` | Asleep, its lying down not seen | dawns |
| `chain.away[].fatigue_mean` | The fatigue at lying down of those who lay down away (all but `awake`, `woke` and `unseen`), on average; `null` without one | points of 100 |
| `chain.looks` | Every looking day (`Act::Looked`, D56), in order: the day it closed (its nightfall), the tribe (0 or 1), and the farthest it stood from its home that day, on the longer axis, looked at once a game minute | `[[day, tribe, tiles], …]` |
| `chain.outings` | Every outing of a grown body beyond the fire's reach of its home (`trials.imitate_tiles`), as it ended, in order (25 November 2026): the day it woke home again, the tribe (0 or 1), the nights it woke away (0: out and back by the next dawn), and the farthest it stood from its home, on the longer axis, looked at once a game minute; then who went, as it was when the outing began (the first game minute it stood beyond the fire's reach): its will (0 to 100), whether it was a parent of a living child under 8 age-years, of one under 16, its sex (`"female"` or `"male"`), and its age in whole age-years. An outing still open at the end, or ended by death, is not there | `[[day, tribe, nights, tiles, will, parent_under_8, parent_under_16, sex, age_years], …]` |
| `chain.turns.no_return.*` | What the bodies chose away from home when the straight walk home took the rest of the day's light (`News::Turned`, D53, D56, amended 25 November 2026): `home`, `stay` (food in sight, it stays out) or `on` (it goes on with its trip) | choices |
| `chain.turns.morning.*` | The same, on a morning they woke on a trip | choices |
| `carte.dawns_stopped_by_water` | The mental map, lot 1: the routes (D53, amended 26 November 2026 for the passages, then 4 December 2026: the passages replaced by the map's routes), its own block, last: the body-days on which a walk was barred by water (`Event::BodyBlocked` or `MoveRefused` with `Blockage::Water`), once a body a day | body-days |
| `carte.obstacles.kept.*` | Walks barred that kept an obstacle on the body's map (lot 2 of the mental map, 4 December 2026, D53 amended; before, `carte.marks` counted the marks of seen, not reached it replaced), by what the body saw barring its line: `water`, `rock` (`Event::BodyBlocked` or `MoveRefused`; `News::ObstacleKept`). Lot 2 counted a third key, `no_way` (a walk refused with nothing seen ahead, its goal kept); since lot 2b such a walk keeps the water or rock in its view on its line, counted here by it, or nothing (`carte.obstacles.none_seen`) | walks |
| `carte.obstacles.none_seen` | Walks refused with no way found and no water nor rock in the body's view on their line (a trunk, a thicket): nothing kept (lot 2b, 4 December 2026) | walks |
| `carte.obstacles.new` | Of them, those that made an obstacle new to the map (no obstacle of the body in that place square before; else the one there was renewed: its spot, cause, sight and journée) | walks |
| `carte.obstacles.faded.*` | Obstacles let go (`News::ObstacleFaded`), by why: `room` (the map full, used least, it went first; the one lived longest ago among those used as often), `doubt` (unlived for a season, fully doubted by its age, D67). Before 6 December 2026, also `beyond` and `route`: crossing or going round an obstacle let it go; it no longer does (D53, amended that day) | obstacles |
| `carte.obstacles.crossed` | Obstacles crossed or gone round (`News::ObstacleCrossed`, 6 December 2026): the body stood on the obstacle's other side for the first time since it was barred there, or walked a route past it; the obstacle is lived again, kept, and the route kept as its passage | obstacles |
| `carte.memory.routes_forgotten`, `turns_kept` | Routes a full map forgot, the least used first (`News::RouteForgotten`, 6 December 2026), and the turns round water or rock they left as landmarks (`turn`) | routes, turns |
| `carte.memory.found_again` | Bodies lost off their way in the dark that saw a landmark or a point of a route on a way home and took that way rather than lie lost (`News::WayFoundAgain`, 6 December 2026) | walks |
| `carte.memory.seen.route_new` | Ways a body saw another walk, from a place its map knows to a place it knows or a ford, all in its sight, new to its map (`News::MapSeen`, lot C, 21 December 2026) | events |
| `carte.memory.seen.route_again` | Ways it knew, seen walked again on a journée it had not (a use more once a journée) | events |
| `carte.memory.seen.ford_new` | Fords it saw another wade, new to its map | events |
| `carte.memory.seen.ford_again` | Fords it knew, seen waded again on a journée it had not | events |
| `carte.memory.seen.walked` | Ways or fords known by sight only, then walked or stood on by the body itself | events |
| `carte.memory.seen.joined` | Its waters or rocks known as one: what it saw of each joined within its eyes' sight | events |
| `carte.detours.*` | The searches of a way round (lot 2b of the mental map, 4 December 2026, D53 amended; `News::Detour`): a goal whose line an obstacle the body keeps bars, with no way its map knows (home, a water, a place bearing food, a leg of looking out). `began` (a search to a goal new to it), `walked` (a point of it walked to: a ford seen, or the first open bearing on its side), `turned` (back in sight of where it began, or nothing open on its side: the other side, once), `gave_up` (no way round: both sides went round, or nothing open) | steps |
| `carte.arrivals.*` | Arrivals at a landmark of a body's map (`News::Route` with `RouteStep::Arrived`), by kind: `home` (a step within 16 tiles of its home, coming from elsewhere), `water` (a drink at a water place), `gathered` (a gather that gave food), `ford` (a step on a ford tile, coming from elsewhere), `turn` (a step within 4 tiles of a turn a forgotten route left, coming from elsewhere; 6 December 2026). Since 6 December 2026 a step within 16 tiles of home counts as home only on a clear line to it, not across water or rock | arrivals |
| `carte.landmarks_new.*` | Of them, the landmarks new to the map, by the same kinds | landmarks |
| `carte.routes.learnt` | Routes learnt new: arriving at a landmark, the thread walked from the landmark it started at became a route | routes |
| `carte.routes.redone` | Routes walked again: the thread joined two landmarks a route already joined; the route counts one time more and keeps the shorter of its two ways | walks |
| `carte.routes.people` | The bodies that learnt or walked a route at least once | bodies |
| `carte.routes.by_person` | Each such body, by id: `[id, learnt, redone]` | ids, routes, walks |
| `carte.walks.begun` | Walks by the map to a place begun: the place's stand not seen on a clear line, the straight line to it crossing water or rock the body saw, a way known by its map; once a place a day | walks |
| `carte.walks.reached` | Of them, those that stood on the place at the end | walks |
| `carte.walks.failed` | Walks by the map to a place stopped short of the place (since lot 2, 4 December 2026, the route is kept: what barred the walk is kept as an obstacle; before, the route was forgotten) | walks |
| `carte.size.samples` | The living's maps read at the noons (a map a noon) | maps |
| `carte.size.landmarks_x10`, `routes_x10`, `redone_x10`, `elbows_x10`, `thread_x10`, `obstacles_x10` | Means over those maps, in tenths: landmarks, routes, routes walked more than once, elbows of the routes, points of the day's thread, obstacles held (lot 2); `null` with no sample | tenths |
| `carte.size.bytes` | The mean bytes a map takes (its landmarks, routes, elbows, thread and walk; `Carte::size`) | bytes |
| `carte.size.bytes_max` | The most bytes one map took at a noon | bytes |
| `carte.size.most_times` | The most times one route was walked | walks |
| `carte.last_noon.people` | The living read at the run's last noon | bodies |
| `carte.last_noon.routes_by_times.*` | The routes they held then, by the times each was walked: `1`, `2`, `3-5`, `6-10`, `11+` | routes |
| `carte.beyond_reached` | Places of their notebooks the bodies stood on, the first time a day, that a straight walk from their camp could not reach, water or rock on the line (the map's truth, `clear_line`; before 4 December 2026, the water the body saw along the way it came) | body-place-days |
| `carte.beyond_places` | The distinct places of `beyond_reached` | places |
| `carte.gathered_kj` | What the living gathered, the gathers' kilojoules (`Event::WorkStopped`) | kJ |
| `carte.gathered_kj_beyond` | Of it, what was gathered where the straight line from the gatherer's home crosses water or rock (`sim::map::line_clear`, the brain's clear line) | kJ |
| `carte.camps[].*` | The same by home (`Mind::home`, the camp), in order of the home: `home` (`[x, y]`), `beyond_reached`, `beyond_places`, `gathers`, `gathers_beyond`, `gathered_kj`, `gathered_kj_beyond`; the land around a camp decides most of the beyond (the audit of 26 November 2026) | tiles, counts, kJ |
| `carte.farthest_by_map_minutes_x10` | The farthest place reached by a walk by the map: the straight walk from the walker's home to where it stood, at its own pace (`Mind::walk_milliminutes`); 0 when none | tenths of a game minute |
| `illness.on` | Illness as episodes (D49, amended 26 November 2026), its own block, last: whether the content holds an `illness` section (`content/needs.ron`); `false`, and no other key, under the old rule (the section absent, or the control run `--old-illness`) | bool |
| `illness.body_days` | The bodies counted at each dawn, summed: the body-days the sick days are taken over | body-days |
| `illness.sick_body_days.*` | Of them, ill at dawn, by ailment: `gut`, `chest` | body-days |
| `illness.episodes_all` | Episodes begun over the run (`Event::FellIll`; since D68, 3 December 2026, the day its signs show, after its incubation) | episodes |
| `illness.episodes_caught` | Of them, those whose draw fell on the share the hearth's sick added (contagion); since D68, those caught by the breath of a sick near | episodes |
| `illness.episodes[].*` | Episodes begun by `ailment` (`gut` or `chest`), `season` of the day it began (`spring` … `winter`) and `age` band (`0-1`, `2-4`, `5-14`, `15-39`, `40-59`, `60+`, in age-years): `episodes`, and of them `caught` | episodes |
| `illness.ends[].*` | Episodes ended (`Event::IllnessEnded`) by `ailment`, `age` band and `thinness` at the end (`fat`: at least `thin_percent` of its reserve left; `thin`: under it; `weak`: under `weak_percent`): `healed`, `died`. A body dead of something else while ill is in neither | episodes |
| `illness.deaths_columns` | The columns of `illness.deaths`: `day`, `ailment`, `age`, `thinness`, `reserve_percent`, `hearth_members`, `hearth_fouling`, and since D68 `thirst`, `route` | names |
| `illness.deaths` | Every death of illness, in order: the day (from 1), the ailment, the age band, the thinness band, the reserve left (percent), its hearth's members and fouling (body-nights) the dawn of the day it fell ill | rows |
| `illness.hearth_places` | The distinct hearth places of `illness.hearths` | places |
| `illness.hearths_columns` | The columns of `illness.hearths`: `day`, `x`, `y`, `members`, `sick_gut`, `sick_chest`, `fouling` | names |
| `illness.hearths` | Camp fouling over time: at each dawn, each hearth place with two members or more (a hearth is the square of `thought.place_tiles` its members' homes lie in, as the brains told them; a body without a home stands for its own), the day, the place's column and row (in places, not tiles), its members, its sick of the gut and of the chest at dawn, and its fouling (the body-nights slept in the place, fading `fouling_keep_permille` a dawn, whole body-nights) | rows |
| `illness.moves_all` | Camps moved: at a dawn, the homes of some bodies told in another place than the dawn before, counted once by (place left, place reached) | moves |
| `illness.moves_with_sick` | Of them, those whose place left had sick members at the dawn before | moves |
| `illness.moves_columns` | The columns of `illness.moves`: `day`, `from_x`, `from_y`, `to_x`, `to_y`, `movers`, `members_before`, `sick_gut_before`, `sick_chest_before`, `fouling_left`, `fouling_reached` | names |
| `illness.moves` | Every camp moved, in order: the dawn, the places left and reached, the bodies whose home moved so, the place left's members and sick at the dawn before, and the fouling of both places then (body-nights): to read, later, whether those who leave a fouled camp fare better | rows |
| `illness.caught_by[].*` | Catches (D68, `Event::Infected`, the draw that catches, before the incubation) by `ailment` and `route`: `swallowed` (the gut: its age's background, the fouled place, stale water, one draw), `carried` (the chest's own: what the nose carries, by age and season), `breath` (the chest from a sick near): `caught` | catches |
| `illness.breaths_columns` | The columns of `illness.breaths`: `day`, `body`, `age`, `from`, `nights`, `hours`, `tiles`, `one_home` | names |
| `illness.breaths` | Every catch by the breath (D68), in order: the day of the draw, who caught it and its age band, the sick it was near longest since its draw before (a night as eight hours), the nights it lay within `near_tiles` of it and the hours awake near it, the nearest it was (tiles, the larger axis), and whether the two held one home | rows |
| `illness.episodes_per_person` | Episodes shown by each body seen at a dawn: `[episodes, bodies]` pairs (D68) | rows |
| `illness.gauges_at_dawn[].*` | At each dawn, by `who` (`healthy`, `gut`, `chest`: the sick whose signs show): `body_dawns`, the mean `thirst_hundredths` and `fatigue_hundredths` (gauge points × 100) | body-dawns, points × 100 |
| `illness.walks_grown[].*` | The grown's days (16 and more, not infants) read at their last tick, by `who` (`healthy`, `sick`: its signs shown at that tick): `body_days`, `walking_ticks` and `walked_kj` summed — the study's test (c), how far the sick walk (D68, amended 3 December 2026) | body-days, ticks, kJ |
| `illness.dried_healed` | Episodes ended healed that had dried (a dawn of the episode at `dry_thirst_points` of thirst or more; D68, amended 3 December 2026) | episodes |
| `illness.dried_died` | Episodes ended in death that had dried | episodes |
| `learning.on` | Learning causes, believe without acting (D59, 27 November 2026), its own block, last: whether the content holds a `learning` section (`content/needs.ron`); `false`, and no other key, without it (or in the control run `--no-learning`). Its bands of will: `timid` under 20, `middle` 20 to 49, `willing` 50 and more, the will of the body at the step | bool |
| `learning.marks.*.own` | Marks lived, by problem (`ill_gut`, `ill_chest`, `lost_dark`, `burnt`, `beast`): falling ill (`Event::FellIll`); for `lost_dark` (1 December 2026), a walk home that ended lost in the dark; for `burnt` (2 December 2026, D63), a burn (`Event::Burnt`); `beast` is never lived as one's own (its own death) | count |
| `learning.marks.*.kin` | The same: a kin (spouse, child under 16, parent) seen sick at its fire at dawn; for `beast` (5 December 2026), a body killed by a beast seen lying, whoever's, once by each who sees it | count |
| `learning.marks.*.own_believed` | Of the own marks, those lived while holding a belief of the problem already (lot D2 of pain, 13 December 2026: a burn after a belief) | count |
| `learning.came[].*` | Each belief come to by a body (`own` true: born of its own marks, by the noticing or the law of the instant) or taken at the fire (`own` false): its `problem`, the `body`, the `tick` (lot D2: when the beliefs form) | list |
| `learning.noticed.*` | Times a body marked noticed its problem comes back (the draw by will), by band | count |
| `learning.saw_nothing.*` | Of them, the times nothing was there in each episode it laid side by side, by band | count |
| `learning.believed.*` | Beliefs come to by cross-checking (new, or another than the one held), by band of the one who came to it | count |
| `learning.started` | Beliefs held from the starting memory (the content's `learning.starting`, 1 December 2026): given to the founders at the world's birth, counted apart from `believed` | count |
| `learning.living_by_band.*` | The living with a mind, by band, counted at each sample of `learning.seasons` and summed: what `noticed` and `believed` are read against | body-samples |
| `learning.born_by_verdict.*` | Beliefs come to, by verdict against the illness rule (the vivarium reads it; no body does): `true` (each suspect true or partly, one true), `partly`, `false` (no suspect true). A suspect is true when the content makes it raise the ailment: an old or settled camp for the gut (its fouling), the season whose percent is over 100, many at the fire for the chest, a cold night for the chest, someone sick at the fire (contagion); partly: the camp itself and the place drunk at for the gut (where the fouling is, but leaving for good is not the cure), some at the fire for the chest, many for the gut; false: what was eaten, and every other | count |
| `learning.renewed.lived` | Beliefs renewed by a mark whose episode held all their suspects, or by coming to the same again | count |
| `learning.renewed.heard` | Beliefs renewed by hearing the same told at the fire | count |
| `learning.countered` | Episodes lived without a held belief's suspects, short of making it fall | count |
| `learning.told` | Beliefs told at a fire (each teller, each belief, each night) | count |
| `learning.listeners` | The others present at those tellings, summed | count |
| `learning.copied` | Beliefs taken by a listener | count |
| `learning.copied_tradition` | Of them, taken without carrying the problem: by a child, the tradition (a grown who never got lost and takes a belief of the dark believing its teller enough, 1 December 2026, is counted in `copied`, not here) | count |
| `learning.told_away` | Of `told`, told by a parent to its children lying by it out of a circle they shared (D59, amended 2 December 2026) | count |
| `learning.copied_away` | Of `copied`, taken so from a parent | count |
| `learning.told_again` | Of `told`, told again, not fresh, the evening's situation recalling its problem (D59, amended 2 December 2026) | count |
| `learning.copied_again` | Of `copied`, taken from such a telling | count |
| `learning.forgotten.*` | Beliefs let go, by why: `faded` (not renewed in `whole_seasons` + `half_seasons`), `countered` (`counter_examples` episodes without its suspects), `replaced` (by its holder's own new one, or one heard believed more). Beliefs gone with their holder's death are not counted | count |
| `learning.beliefs[].belief` | A belief by its content, the problem then its suspects joined by ` + `: `camp` (its camp, whichever), `camp_age:new`/`settled`/`old`, `season:spring` … `winter`, `crowd:few`/`some`/`many`, `cold_night`, `sick_at_fire`, `near_cough` and `drank_kept:unknown`/`fresh`/`old` (D68, amended 3 December 2026), `ate:<material>`, `drank_there` (where it drank, whichever); for `lost_dark` (1 December 2026): `set_off:high_sun`/`low_sun`/`twilight`/`dark`, `walk:near`/`far`, `woods`, `moon`, `alone`, `loaded`; for `burnt` (2 December 2026): `held:<material>` (the glowing thing its hand held), `underfoot` (something burnt where it stood or lay), `asleep`, `season:…`; for `beast` (5 December 2026): `alone`, `walk:near`/`far` (from the nearest camp), `woods`, `moon`, `season:…`; the most born first | text |
| `learning.beliefs[].verdict` | Its verdict, as in `born_by_verdict`; for `lost_dark`, against the dark's stray: setting off in the dark and a way under trees true, the twilight and a far walk partly, the rest false; for `burnt`, against the burn's law: what the hand held and what burnt underfoot true, the sleep partly, the season false; for `beast`, against the beasts' law: alone and far true, the rest false | `true`, `partly`, `false` |
| `learning.beliefs[].kinds` | The kind of cause of each suspect, from the content (`place`, `season`, `weather`, `company`, `food`, `water`, `gesture`, `light`, `way`): recorded, read by no rule yet | names |
| `learning.beliefs[].born.*` | Times it was come to, by band | count |
| `learning.beliefs[].started` | Times it was held from the starting memory | count |
| `learning.beliefs[].told` | Times it was told | count |
| `learning.beliefs[].copied` | Times it was taken | count |
| `learning.beliefs[].copied_tradition` | Of them, by the tradition | count |
| `learning.beliefs[].forgotten` | Times it was let go | count |
| `learning.seasons[].day` | A sample at each season's first day: the day (from 0) | day |
| `learning.seasons[].living` | The living then | count |
| `learning.seasons[].holders` | Of them, holding at least one belief | count |
| `learning.seasons[].own` | Beliefs held that their holder came to | count |
| `learning.seasons[].heard` | Beliefs held that their holder took from a teller | count |
| `learning.seasons[].started` | Beliefs held from the starting memory (neither `own`, `heard` nor `tradition`) | count |
| `learning.seasons[].tradition` | Of those heard, taken without carrying the problem | count |
| `learning.seasons[].children_tradition` | Of those, held by a child now (under `child_years`) | count |
| `learning.seasons[].by_verdict.*` | Beliefs held, by verdict | count |
| `learning.seasons[].by_content` | The twelve beliefs most held, with their holders | `[[text, count], …]` |
| `learning.acting.on` | Acting (D59, amended 27 November 2026): whether the content's `learning` section holds `acting`; `false` in `--learning-believe-only`, where only `moves` and `seasons` still count | bool |
| `learning.acting.would.*` | Marks that agreed with a belief whose suspects give a lever not built yet, by lever (`prepare`, `keep_apart`, `avoid`, `drink_elsewhere`, `otherwise`): where it would apply | count |
| `learning.acting.called` | Moves made the trial of a belief (lot D1 of the moves, 11 December 2026): one who went, at the fire or alone, whose fear of the belief weighed the most of its reasons to go. Before, a call drawn by the will at a free nightfall | count |
| `learning.acting.stayed` | Moves made a belief's trial that did not happen: its home unchanged at the next dawn (lot D1: rare, the trial is set only when it goes) | count |
| `learning.acting.lessons_told` | Beliefs told at a fire as a lesson: a trial from them was kept | count |
| `learning.acting.mourned` | Episodes held at their gravest by a kin when it learnt that their sick died of it (seeing the body, or told at the fire; since 29 November 2026, no longer at the death itself) | count |
| `learning.acting.trials.belief.*` | Trials from a belief's call: `begun`, then their end, `kept` (the ills its holder perceived in the season after at most `keep_percent` of the season before), `abandoned` (not fewer: its belief countered), `unjudged` (fewer than `judge_nights` dawns away, no ill before, or a new move ended it) | count |
| `learning.acting.trials.chance.*` | The same for trials by chance: a move for another reason by one carrying an ill problem; kept, it leaves a belief of what the body noticed in its own episodes before it left (since 29 November 2026; before, the camp left and its age, named by the code), none when it noticed nothing | count |
| `learning.acting.moves.belief` | Moves home by grown bodies (their home's place changed) from a belief's call, the caller's or one followed | count |
| `learning.acting.moves.other` | Moves home by grown bodies for any other reason | count |
| `learning.acting.seasons[].day` | Each season's first day (from 0) | day |
| `learning.acting.seasons[].moves_belief` | Moves from a belief in the season | count |
| `learning.acting.seasons[].moves_other` | Moves for other reasons in the season | count |
| `learning.acting.seasons[].nights_at_leaving_belief` | The nights in a row the movers from a belief had slept at the camp they left, summed: divided by `moves_belief`, the camp's age at leaving | nights |
| `learning.acting.seasons[].nights_at_leaving_other` | The same for the other moves | nights |
| `learning.acting.seasons[].gut_ills` | Gut ills lived in the season (own marks) | count |
| `learning.acting.seasons[].person_days` | The living counted each day of the season, summed | body-days |
| `learning.acting.seasons[].gut_per_10k_person_days` | `gut_ills` per ten thousand `person_days`, rounded down | rate |
| `search.on` | The search for an absent kin (D56, amended 27 November 2026), its own block, last: whether the content holds a `search` section (`content/needs.ron`); `false`, and no other key, without it (or under `--no-search`) | boolean |
| `search.absences_noticed` | Close ones (spouse, parent, child) noticed absent at a dawn's fire, out longer than the noticer knows it to stay out (O53, 4 December 2026; before, not seen for `search.after_nights` nights): once an absence | count |
| `search.searches_begun` | Searchers set off: since O53 (4 December 2026) each kin moved enough goes, so an absence may count several (an absence no one went for: the last place known was the camp itself, no kin grown and free, or none moved enough) | count |
| `search.search_tiles_mean` | The straight distance from the searcher to the place it set off to (said, or last seen), its mean, rounded down | tiles |
| `search.found_alive` | Searches ended by seeing the absent alive | count |
| `search.found_dead` | Searches where the absent's body, or its infant lying alone, was seen | count |
| `search.not_found` | Searches ended with nothing seen: standing at the place, or stopped short of it | count |
| `search.not_found_stopped_short` | Of them, stopped short of the place (water, rock, no way) | count |
| `search.infants_seen_lying` | Infants lying alone where their carrier died, seen by a grown one awake who then went to take one up (D47, amended 1 December 2026: an orphan lies until one who sees it takes it up), once a seer and an infant | count |
| `search.infants_seen_after_ticks` | The ticks from the carrier's death to that sight, summed over `infants_seen_lying` | ticks |
| `search.infants_taken` | Infants lying alone taken up by a searcher | count |
| `search.infants_brought_home` | Of them, carried to the searcher's camp | count |
| `search.infants_given_to_a_woman` | Of them, given there by one without milk to a woman seen nursing (O21, 4 December 2026; before, by a man to any grown woman) | count |
| `search.infants_survived_a_season` | Infants brought home still alive a season (a quarter of `meta.days_per_year`) later | count |
| `search.infants_died_within_a_season` | Infants brought home dead before that | count |
| `search.infants_season_not_over` | Infants brought home alive when the run ended less than a season later | count |
| `search.searches_told_by_a_child` | Of `searches_begun`, those a grown one who is no kin of the absent's began on a child's word at the fire | count |
| `search.heard_alive` | Times a kin heard at a fire that a searcher found its close one alive | count |
| `search.not_noticed.within_usual_absence` | Close ones away a night or more (before O53, `search.after_nights` nights) and not missed, by cause, once an absence and a kin: out no longer than the longest absence that kin knows it came back from | count |
| `search.not_noticed.known_to_live_elsewhere` | The same: known by that kin to live at another hearth (said at a shared fire, said when found, told by who found it) | count |
| `search.not_noticed.seen_at_camp` | The same: seen from the fire, at the camp | count |
| `search.not_noticed.told_dead` | Kin who heard at a fire that a searcher found their close one dead: they wait for it no more | count |
| `search.records[].day` | One record an absence noticed (and one more for each further kin who went for it, O53, 4 December 2026), or not noticed for a cause of `not_noticed` (27 November 2026, a measure for the audit of useless searches): the day of the fire (from 0) | day |
| `search.records[].absent.id` | The absent's body | id |
| `search.records[].absent.age_years` | Its age at the probe's last daily look (null: never looked at) | years |
| `search.records[].absent.sex` | Its sex | `female`, `male` |
| `search.records[].kin.id` | The kin who went; with no search, the first kin who noticed, the most moved (its care against its hunger; before O53, spouse, then parent, then child) | id |
| `search.records[].kin.age_years` | Its age, as the absent's | years |
| `search.records[].kin.sex` | Its sex | `female`, `male` |
| `search.records[].absent_is_kin_s` | What the absent is to that kin; with `told_by_child`, to the child; null when `told_dead`. `refuge`: the one the head holds as its refuge (named `spouse` until 30 December 2026, lot 9 step 6a) | `refuge`, `child`, `parent` |
| `search.records[].noticed` | Whether the absence was noticed; `false`: a record of `not_noticed`, its search fields null | boolean |
| `search.records[].not_noticed_because` | Not noticed, the cause: `within_usual_absence`, `known_to_live_elsewhere`, `seen_at_camp`, `told_dead`; null when noticed | name |
| `search.records[].told_by_child` | The child who told the fire, when the searcher (`kin`) is a grown one who is no kin of the absent's; null otherwise | id |
| `search.records[].noticers` | The kin at that fire who noticed the same absent that dawn | count |
| `search.records[].nights_since_seen` | The nights since that kin last saw the absent | nights |
| `search.records[].absent_alive` | Whether the absent was alive then: the vivarium's knowledge, no body's | boolean |
| `search.records[].same_hearth` | Whether the absent's home and the kin's were then the same camp (within the brains' `HOME_TILES`); the vivarium reads both minds, a dead absent's home is the last the probe saw; null when unknown | boolean |
| `search.records[].homes_apart_tiles` | The distance between the two homes then, on the longer axis | tiles |
| `search.records[].other_hearth_days` | With another hearth: the days since the later of the two took its home (the probe looks once a day); null with the same hearth | days |
| `search.records[].said_where` | Whether the absent had said, at the last fire the two shared, where it was going | boolean |
| `search.records[].search_began` | Whether a kin set off | boolean |
| `search.records[].why_not` | With no search, why the first kin with a reason stayed: `last_known_place_is_the_camp`, `too_young`, `already_searching`, `holds_a_goal`, `moving_home`, `a_grown_kin_at_the_fire_knows` (noticed by children alone, a grown kin present did not miss the absent and said why), `no_grown_one_answered_the_children` (amended 1 December 2026: a child told the fire and no grown one's own care made it go), `no_kin_moved_enough` (O53, 4 December 2026: each kin's care for the absent was no more than its hunger); null with a search | name |
| `search.records[].went_to` | With a search, what it went to | `place_said`, `last_seen` |
| `search.records[].to` | That place | `[x, y]` |
| `search.records[].to_tiles` | The distance from where the searcher set off to that place, on the longer axis | tiles |
| `search.records[].walked_tiles` | The tiles the searcher walked from setting off to the result (to the end of the run when none) | tiles |
| `search.records[].result` | How the search ended: `found_alive`, `found_dead`, `not_found` (standing at the place), `stopped_short`; null with no search, or one not ended | name |
| `search.records[].result_day` | The day of the result | day |
| `search.records[].found_where` | Found alive, where the absent stood: `at_searcher_camp`, `at_another_camp` (its own home, another hearth), `sleeping_out` (asleep away from both), `awake_out` | name |
| `search.records[].found_tiles_from_kin_camp` | Found alive: its distance then from the searcher's home | tiles |
| `search.assumed_dead.count` | Lost long, believed dead (7 December 2026): close ones a mind believed dead by its own reading of a long absence (D49, amended 7 December 2026): once a mind and an absent | count |
| `search.assumed_dead.truly_dead` | Of them, the absent was dead then: the vivarium's knowledge, no body's | count |
| `search.assumed_dead.alive` | Of them, the absent was alive then | count |
| `search.assumed_dead.records[]` | One record a belief | list |
| `search.assumed_dead.records[].day` | The day | day |
| `search.assumed_dead.records[].body` | Who believed | id |
| `search.assumed_dead.records[].absent` | The absent believed dead | id |
| `search.assumed_dead.records[].absent_is_kin_s` | What the absent was to it | `refuge`, `child`, `parent` |
| `search.assumed_dead.records[].nights` | The nights since it last saw the absent | nights |
| `search.assumed_dead.records[].truly_dead` | Whether the absent was dead then (the vivarium's knowledge) | boolean |
| `search.came_back.count` | Close ones believed dead who sat at their kin's fire again, alive | count |
| `search.came_back.records[]` | One record a return | list |
| `search.came_back.records[].day` | The day | day |
| `search.came_back.records[].body` | Who had believed it dead | id |
| `search.came_back.records[].who` | Who came back | id |
| `search.came_back.records[].nights` | The nights it was out, as that mind counts them | nights |
| `search.tales.told` | Absences ended told at a fire by who lived them (came back after so many nights, or died away), to someone who counts them | count |
| `search.tales.of_deaths` | Of them, deaths away | count |
| `search.tales.heard` | The hearers who counted them, summed | count |
| `objectives.on` | The objective slot (D60, 28 November 2026), its own block, last: whether the content holds an `objective` section (`content/needs.ron`); `false`, and no other key, without it | boolean |
| `objectives.person_days` | The living counted once a day: the block's denominator | person-days |
| `objectives.born` | Objectives born: a decision whose want, for whom and root differ from the active one's and match none waiting | count |
| `objectives.means_taken` | Means taken: the first of each objective, and each other means it takes, once an objective (gathering, eating, gathering again: two) | count |
| `objectives.by_source` | The means taken, by where they come from | object |
| `objectives.by_source.*` | One source: `reflex` (a feeling present, a thing perceived, an act or two), `written` (written by us in the cascade), `weighed` (chosen by its own weighing, D61, not by an order we wrote: where it gathers, its trip's plans, the move, the search for its kin, the walk home in the dark; lot 0a of the objectives, 9 December 2026), `kept_deed`, `trial`; with the new way of thirst, `own_memory` (a place where it lived its thirst ceasing), `starting_memory` (a founder's, not lived yet) and `heard` (a water noted, seen on its way or heard of); later `seen`, `belief` | count |
| `objectives.reflex_or_written_permille` | The share of the means taken that are `reflex` or `written`: **the starting figure, to bring down step by step** (`weighed` is out of it since lot 0a, 9 December 2026) | per mille |
| `objectives.by_means` | The means taken, by means | object |
| `objectives.by_means.*` | One means of the cascade, by its name (`drink_here`, `to_known_water`, `gather_store`, `go_home`, `sleep`…; with the new way of thirst, `to_noted_water`: it walks to a water it saw or heard of and never drank at (O5, 4 December 2026; `behind_own` and `camp_for_water` are gone); `unlabelled`: a decision no branch named) | count |
| `objectives.by_root` | The objectives born, by the felt thing at their root | object |
| `objectives.by_root.*` | One root: `thirst`, `hunger`, `fatigue` (fell asleep where it stood), `young_hungry`, `kin_absent`, `refusal` (a problem lived), `carer_away` (the attachment alarm: a young child's carer walking away, out of its sight, or kept by; `by_carer` too since lot 0a), and since lot 0a (9 December 2026) `hunger_ahead` (hunger foreseen: gathering for its store, the food carried home, the day's group and look out, its trip's plans), `hearth_hunger_ahead` (its hearth's hunger foreseen: putting down at the reserve), `push` (the lack lived here, D56: the move), `drowsy` (lying down for the night, walking home by night); `none_found` (no felt thing: a trial of its hands begun from no problem, a deed its hands keep). The new roots are named, not judged: only `thirst`, `hunger` and `fatigue` are read as ceased | count |
| `objectives.by_want` | The objectives born, by what they want | object |
| `objectives.by_want.*` | One want: `cease`, `have_food`, `have_hearth_food`, `have_made`, `be_at_camp`, `be_at_bed`, `be_at_new_home`, `be_at_group_place`, `be_at_farther`, `be_at_here` | count |
| `objectives.ends` | The objectives ended, by how | object |
| `objectives.ends.*` | One end: `ceased` (the felt thing at the root ceased), `reached` (lying down for the night, it sleeps), `refused` (the world refused and the cascade let it go), `replaced` (pushed out of the waiting ones), `dropped` (let go by the cascade as written, no root to judge it by); `cost` (given up by a clock) is gone since O50, 4 December 2026 | count |
| `objectives.open_at_the_end` | Objectives born and not ended: those of the living at the run's end, and those of the dead | count |
| `objectives.cost_minutes_by_end` | What the ended ones cost, summed by end: the time each was the active one | object |
| `objectives.cost_minutes_by_end.*` | One end's sum | game minutes |
| `objectives.interrupted` | Times an objective was set to wait | count |
| `objectives.resumed` | Times a waiting one took the slot again | count |
| `objectives.levels[]` | The objectives born, by level | array |
| `objectives.levels[].level` | The level: 1 serves no other objective, 2 serves one of level 1… (all 1 until a refusal sets an objective under another) | integer |
| `objectives.levels[].objectives` | Objectives born at that level | count |
| `objectives.deepest_level_by_person[]` | The people, by the deepest level any of their objectives reached | array |
| `objectives.deepest_level_by_person[].level` | That level | integer |
| `objectives.deepest_level_by_person[].people` | People whose deepest is that level | count |
| `objectives.unlabelled` | Decisions no branch of the cascade named: holes in the trace, 0 expected (closed by lot 0a, 9 December 2026: a rest on its walk serves the objective under way) | count |
| `objectives.water_memory` | The places where a thirst ceased, as the minds hold them at the run's end (D60, second step): "here my thirst ceased", written by drinking there and by nothing else, but a founding adult's start | object |
| `objectives.water_memory.on` | Whether the run played the new way of thirst (`--objective-thirst`); `false`: every other key of the object is 0 | boolean |
| `objectives.water_memory.living` | The living at the end, infants aside | count |
| `objectives.water_memory.holding` | Of them, those holding at least one place | count |
| `objectives.water_memory.places` | The places they hold, summed (`objective.water_places` each at most, one a chunk) | count |
| `objectives.water_memory.places_lived` | Of those places, the ones their holder drank at; the others are founders' starting memories never lived | count |
| `objectives.water_memory.children` | The living under sixteen, infants aside | count |
| `objectives.water_memory.children_holding` | Of them, those holding at least one place: nothing was given to them, they drank there | count |
| `objectives.thought` | The counters of the thought's moments (lot P0 of the thought, 14 December 2026; the study `pensee-faisable` § 4): what the rank did (`rank`, what happened: on main, the « before ») and what the weighing by sequences would have chosen at the same thoughts (`shadow`, with `--shadow`; it decides nothing). A moment the rank does not have is 0 there by construction. The thoughts by cause of waking are `meta.timing.brain.by_wake` | object |
| `objectives.thought.rank` | What the rank did, read from the slot's news and each thought's | object |
| `objectives.thought.rank.idea_now` | An objective of another root took the slot at the tick the one it held left it: an idea taken now | count |
| `objectives.thought.rank.idea_later` | An idea kept for after what it holds: 0, nothing keeps it | count |
| `objectives.thought.rank.replace` | Of `idea_now`, those where the one it held ended (« dropped ») rather than waited | count |
| `objectives.thought.rank.finish_first` | Finish what it holds to its stopping point, then the idea: 0, it does not exist | count |
| `objectives.thought.rank.set_aside_label` | Times one was set to wait (`objectives.interrupted`): a label, nothing keeps it | count |
| `objectives.thought.rank.let_go` | The objectives ended, by cause: `need_gone` (ceased), `impossible` (refused by the world), `pushed_out_of_the_basket` (replaced, the waiting list full), `without_root` (dropped: the cascade moved on), `worth_less_than_enduring` (0: endure does not exist) | object |
| `objectives.thought.rank.let_go.*` | One cause | count |
| `objectives.thought.rank.taken_up_again` | A waiting one taking the slot again: `from_plan` (0: no plan holds it) and `by_chance` (the rank fell on it again, `objectives.resumed`) | object |
| `objectives.thought.rank.taken_up_again.*` | One way | count |
| `objectives.thought.rank.stale_idea` | The good error of the stale idea: an objective ended refused, the world saying no where it went (a plant bare, a water gone) | count |
| `objectives.thought.rank.stubborn` | Stubbornness: 0, the rank weighs no loss | count |
| `objectives.thought.rank.loop_cut` | The bug of the loop: an objective that took the slot and left it at the same tick or the next | count |
| `objectives.thought.rank.loop_taken_again` | Of them, those taken again at the person's next taking of the slot | count |
| `objectives.thought.rank.loop_cut_done_at_once` | Of them, those ended by their need gone or their want come: an act done at once (a drink, a mouthful), not a loop | count |
| `objectives.thought.rank.back_and_forth` | The bug of the back-and-forth: A, then B, then A within one journée, B neither ceased, reached nor refused, the thought back to A woken only by `again`, `timer` or `other` (nothing seen, heard, arrived at, no need past a line) | count |
| `objectives.thought.rank.cut_with_nothing` | The bug of the cut with nothing: an objective left the slot (set to wait or dropped) and nothing took it at that tick, or a decision no branch named | count |
| `objectives.thought.rank.frozen` | The bug of the frozen: 0, endure does not exist (`objectives.unanswered` counts the needs left unanswered) | count |
| `objectives.thought.rank.gestures_cut` | Gestures not done when the body took another intention (the world loses a cut gesture whole) | count |
| `objectives.thought.rank.gesture_minutes_lost` | The minutes those gestures had taken | game minutes |
| `objectives.thought.shadow` | What the weighing by sequences would have chosen (`--shadow`): at each thought it forms at most six sequences of what the body held (`H`), one rival (`R`: the rank's choice, or when the rank went on, the best of its known water, what it carries, its hearth's share by its bound) and endure, worth what they relieve less the walk, the price of time (each need by its own curve, summed) and twice what they lose, to one horizon; a change must beat going on by more than the doubt of the two (`sim::brain::shadow`) | object |
| `objectives.thought.shadow.on` | Whether the shadow ran | boolean |
| `objectives.thought.shadow.weighed` | Thoughts it weighed | count |
| `objectives.thought.shadow.outside_the_group` | Thoughts it did not: neither what the body held nor the rank's choice is of its group (gathering, the gesture, a walk to gather, drink or eat; thirst, eating carried or at the hearth, gathering to eat or for the store) | count |
| `objectives.thought.shadow.by_moment` | The winning sequences, by moment | object |
| `objectives.thought.shadow.by_moment.*` | One moment: `continue` (H, then R), `finish_first` (H to its stopping point, R, the rest of H), `set_aside` (R, then H), `on_the_way` (the same, R nearer H's goal than where it stands), `replace` (R alone), `endure` (neither), `take` (nothing held: R) | count |
| `objectives.thought.shadow.otherwise` | Thoughts where its first step is not the rank's | count |
| `objectives.thought.shadow.otherwise_permille` | The same, over the thoughts weighed | per mille |
| `objectives.thought.shadow.otherwise_by_step_and_moment` | The same, by the rank's proposer that answered and the moment that won, `step>moment` | object |
| `objectives.thought.shadow.otherwise_by_step_and_moment.*` | One pair | count |
| `objectives.thought.shadow.otherwise_by_hour` | The same, by the game hour of the thought (24) | array |
| `objectives.thought.shadow.idea` | With H held and a rival: `now` (the winner starts with R), `later` (H first, R after), `left` (endure) | object |
| `objectives.thought.shadow.idea.*` | One | count |
| `objectives.thought.shadow.finish_first_minutes` | The minutes to H's stopping point, summed over the finish-firsts | game minutes |
| `objectives.thought.shadow.replace_above_margin_permille` | How far a replace beat going on above the margin, on average | per mille of a day of need |
| `objectives.thought.shadow.stubborn` | The good error of stubbornness: going on wins with the double loss, and would lose without it | count |
| `objectives.thought.shadow.frozen` | The bug of the frozen: endure wins over a rival that answers a need it feels (water for its thirst, food for its hunger) | count |
| `objectives.thought.shadow.cut_with_nothing` | The bug of the cut with nothing: endure wins while H is held | count |
| `objectives.thought.shadow.taken_up_again_planned` | Winners taking H up again after R (finish first, set aside, on the way): the planned resumptions | count |
| `objectives.thought.shadow.taken_up_again_after_minutes` | Their minutes before H is taken up again, on average | game minutes |
| `objectives.thought.shadow.loop_cut` | Its loop: its first step changed at a thought at most a tick after the last | count |
| `objectives.thought.shadow.loop_taken_again` | Of them, the first chosen again at the next change | count |
| `objectives.thought.shadow.back_and_forth` | Its back-and-forth: firsts A, B, A within one journée, the thought back to A woken only by `again`, `timer` or `other` | count |
| `objectives.thought.shadow.sequences_per_thought_milli` | Its sequences per thought weighed (all computed whole), in thousandths | thousandths |
| `objectives.thought.shadow.sequences_max` | The most at one thought | count |
| `objectives.thought.shadow.paths_searched` | Searches of a way made while it weighed: must be 0 | count |
| `objectives.unanswered` | The felt things left unanswered, by felt thing: `thirst` (thirsty, awake, and not after water), `hunger` (hungry, awake, and after neither food nor water), `cold` (cold to the full, awake or asleep) | object |
| `objectives.unanswered.*.person_days` | Person-days with a thought that left it unanswered | person-days |
| `objectives.unanswered.*.again_the_day_after` | Of them, those that followed such a day for the same person: the same ones, day after day | person-days |
| `objectives.unanswered.*.longest_days_in_a_row` | The longest row of such days for one person | days |
| `objectives.unanswered.*.people` | People it happened to at least once | count |
| `stores.minds` | The reserve learnt (O11, 3 December 2026), its own block: the living minds read at the end of the run | count |
| `stores.keeps.kit` | The keeps of food the living believe at the end (how many journées a food keeps) that came from the founders' start kit | count |
| `stores.keeps.told` | Those told at a fire | count |
| `stores.keeps.lived` | Those lived: a food rotted in their arms, or eaten still good | count |
| `stores.keeps.seen` | Those seen: a food their eyes met rotten where it lay | count |
| `stores.keep_permille_median.kit` | A keep held from the start kit against the world's, the median (none: null) | per mille |
| `stores.keep_permille_median.told` | The same, of those told | per mille |
| `stores.keep_permille_median.lived` | The same, of those lived | per mille |
| `stores.keep_permille_median.seen` | The same, of those seen | per mille |
| `stores.keep_error_permille_mean` | How far a keep believed is from the world's, the mean of the absolute differences | per mille |
| `stores.need.kit` | Their journée's eating from the start kit (a founder's first four journées) | count |
| `stores.need.lived` | Their journée's eating lived: the mean of their last four journées' meals | count |
| `stores.need_error_permille_mean` | How far that journée's eating is from the body's need, the mean of the absolute differences | per mille |
| `stores.wanted_kj_median` | The median of the reserve the living want (a journée's eating times the journées of the lean season they know, at most those the food they carry most of keeps; 3 December 2026); `null` with none | kJ |
| `stores.rotted` | Over the run: a keep believed shorter, a food having rotted in the arms sooner | count |
| `stores.seen_rotten` | Over the run: a keep believed shorter, a food seen rotten where it lay | count |
| `stores.ate_good` | Over the run: a keep believed longer, a food eaten still good later | count |
| `stores.named.days` | Over the run, weighing step 6 (the `eaten` module): the journées of one a mind's hand feeds (an infant apart) closed with that one seen, a page pooled | count |
| `stores.named.believed_kj` | Summed over those: what the mind believed that one eats in a journée | kJ |
| `stores.named.seen_kj` | Summed over those: what the mind saw that one eat in the journée | kJ |
| `stores.named.sight_milli` | Summed over those: the share of the journée the mind had that one in sight; `seen_kj` over it is a journée's eating as seen | thousandths of a journée |
| `stores.named.eaten_kj` | Summed over those: what that one truly ate in the journée (the truth, no mind reads it) | kJ |
| `stores.named.rang` | Of those, the journées that one was seen far worse than usual: fed what was believed of it and hungry still | count |
| `stores.named.floors` | Of those, the ones that left a least expected (a gap lived before) | count |
| `stores.told` | Over the run: a keep taken from a tale at a fire | count |
| `stores.lean.lived` | The living who know a lean season they lived: their longest stretch of hungry journées (eating less than half their usual eating; 3 December 2026) | count |
| `stores.lean.told` | Those who know one heard told at a fire, longer than their own | count |
| `stores.lean.none` | Those who know none: never hungry so long, nor told | count |
| `stores.lean_days_mean` | The journées of the lean season known, the mean of those who know one (the reserve wanted is a journée's eating times this, at most the keep) | journées |
| `stores.lean_told` | Over the run: a lean season taken from a tale at a fire | count |
| `stores.yields.kit` | What an hour of each food crop gives as the living believe it at the end (N3, 4 December 2026): the grams an hour they believe (lot 14: the hour is grams, worth what they believe a kilogram of its food feeds), those from the founders' start kit (the law's, each founder off it its own way) | count |
| `stores.yields.told` | Those told at a fire, from one who lived the crop's hour | count |
| `stores.yields.lived` | Those lived: the grams of their own gatherings of the crop over their hours at it | count |
| `stores.yield_error_permille_mean` | How far an hour believed, in kJ (its grams at the kilogram believed), is from the law's (a body of usual pace, the crop in its prime), the mean of the absolute differences; a lived one holds the body's own pace and the crop's state when gathered | per mille |
| `stores.yields_lived` | Over the run: an hour of a crop believed anew from a gathering | count |
| `stores.yields_told` | Over the run: an hour of a crop taken from a tale at a fire | count |
| `stores.energies.kit` | What a kilogram of each food feeds as the living believe it at the end (N3, K3, 4 December 2026), those from the founders' start kit | count |
| `stores.energies.told` | Those told at a fire, from one who lived it | count |
| `stores.energies.lived` | Those lived: what their own meals of the food gave them over their grams (the fullness felt) | count |
| `stores.energy_error_permille_mean` | How far a kilogram believed is from the law's, the mean of the absolute differences | per mille |
| `stores.energies_lived` | Over the run: a kilogram of a food believed anew from a meal | count |
| `stores.energies_told` | Over the run: a kilogram of a food taken from a tale at a fire | count |
| `effort.minds` | What the living believe their effort costs (K13, 3 December 2026), its own block: the living minds read at the end of the run | count |
| `effort.learning` | Of them, those who learnt from at least one journée (a dawn they were thin at, after a dusk they were thin at: the journée's spending felt) | count |
| `effort.journees_learnt` | Over the run: the journées a body learnt what its effort costs from | count |
| `effort.journees_mean` | The journées learnt from, the mean over the living who learnt | count |
| `effort.innate_error_permille.rest` | How far the living's innate belief of their resting journée's cost is from the world's, the mean of the absolute differences | per mille |
| `effort.innate_error_permille.walk` | The same, of a tile walked | per mille |
| `effort.innate_error_permille.gather` | The same, of an hour gathered | per mille |
| `effort.error_permille.rest` | How far their belief is from the world's at the end, the same mean: below the innate error when learning works | per mille |
| `effort.error_permille.walk` | The same, of a tile walked | per mille |
| `effort.error_permille.gather` | The same, of an hour gathered | per mille |
| `soi.minds` | What the living believe of their bodies (lot 2, 22 December 2026), its own block: the living minds read at the end of the run | count |
| `soi.lived` | Over the run: beliefs of their bodies moved by what was lived (a journée closed at dawn, a meal's fill) | count |
| `soi.told` | Over the run: beliefs taken in part from a tale at a fire | count |
| `soi.moved.thirst_spring` | Of the living, those whose belief `thirst_spring` moved since their birth or the world's start | count |
| `soi.moved.thirst_summer` | Of the living, those whose belief `thirst_summer` moved since their birth or the world's start | count |
| `soi.moved.thirst_autumn` | Of the living, those whose belief `thirst_autumn` moved since their birth or the world's start | count |
| `soi.moved.thirst_winter` | Of the living, those whose belief `thirst_winter` moved since their birth or the world's start | count |
| `soi.moved.hunger` | Of the living, those whose belief `hunger` moved since their birth or the world's start | count |
| `soi.moved.hunger_sick` | Of the living, those whose belief `hunger_sick` moved since their birth or the world's start | count |
| `soi.moved.press` | Of the living, those whose belief `press` moved since their birth or the world's start | count |
| `soi.moved.reserve` | Of the living, those whose belief `reserve` moved since their birth or the world's start | count |
| `soi.moved.starve` | Of the living, those whose belief `starve` moved since their birth or the world's start | count |
| `soi.moved.stomach` | Of the living, those whose belief `stomach` moved since their birth or the world's start | count |
| `soi.moved.stomach_sick` | Of the living, those whose belief `stomach_sick` moved since their birth or the world's start | count |
| `soi.moved.passes` | Of the living, those whose belief `passes` moved since their birth or the world's start | count |
| `soi.moved.passes_sick` | Of the living, those whose belief `passes_sick` moved since their birth or the world's start | count |
| `soi.moved.cold_spring` | Of the living, those whose belief `cold_spring` moved since their birth or the world's start | count |
| `soi.moved.cold_summer` | Of the living, those whose belief `cold_summer` moved since their birth or the world's start | count |
| `soi.moved.cold_autumn` | Of the living, those whose belief `cold_autumn` moved since their birth or the world's start | count |
| `soi.moved.cold_winter` | Of the living, those whose belief `cold_winter` moved since their birth or the world's start | count |
| `soi.moved.relief` | Of the living, those whose belief `relief` moved since their birth or the world's start | count |
| `soi.moved.dark_open` | Of the living, those whose belief `dark_open` moved since their birth or the world's start | count |
| `soi.moved.dark_woods` | Of the living, those whose belief `dark_woods` moved since their birth or the world's start | count |
| `soi.moved.dark_fire` | Of the living, those whose belief `dark_fire` moved since their birth or the world's start | count |
| `soi.moved.sleep_up` | Of the living, those whose belief `sleep_up` moved since their birth or the world's start | count |
| `soi.moved.sleep_down` | Of the living, those whose belief `sleep_down` moved since their birth or the world's start | count |
| `soi.moved.tires_short` | Of the living, those whose belief `tires_short` moved since their birth or the world's start | count |
| `soi.moved.tires_deep` | Of the living, those whose belief `tires_deep` moved since their birth or the world's start | count |
| `soi.moved.restores_short` | Of the living, those whose belief `restores_short` moved since their birth or the world's start | count |
| `soi.moved.restores_deep` | Of the living, those whose belief `restores_deep` moved since their birth or the world's start | count |
| `soi.error_permille.thirst_spring` | How far the living's belief `thirst_spring` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.thirst_summer` | How far the living's belief `thirst_summer` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.thirst_autumn` | How far the living's belief `thirst_autumn` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.thirst_winter` | How far the living's belief `thirst_winter` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.hunger` | How far the living's belief `hunger` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.hunger_sick` | How far the living's belief `hunger_sick` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.press` | How far the living's belief `press` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.reserve` | How far the living's belief `reserve` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.starve` | How far the living's belief `starve` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.stomach` | How far the living's belief `stomach` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.stomach_sick` | How far the living's belief `stomach_sick` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.passes` | How far the living's belief `passes` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.passes_sick` | How far the living's belief `passes_sick` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.cold_spring` | How far the living's belief `cold_spring` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.cold_summer` | How far the living's belief `cold_summer` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.cold_autumn` | How far the living's belief `cold_autumn` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.cold_winter` | How far the living's belief `cold_winter` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.relief` | How far the living's belief `relief` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.dark_open` | How far the living's belief `dark_open` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.dark_woods` | How far the living's belief `dark_woods` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.dark_fire` | How far the living's belief `dark_fire` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.sleep_up` | How far the living's belief `sleep_up` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.sleep_down` | How far the living's belief `sleep_down` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.tires_short` | How far the living's belief `tires_short` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.tires_deep` | How far the living's belief `tires_deep` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.restores_short` | How far the living's belief `restores_short` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `soi.error_permille.restores_deep` | How far the living's belief `restores_deep` is from their own body's law (its size, age and sex) at the end, the mean of the signed differences: over 0, they believe more | per mille |
| `water.on` | Water (D57, amended 29 November 2026), its own block, last; read by `tools/lab/journal.py RUN.json water`, several runs side by side. Whether water is a thing in this run: the content holds `hands.water` (`false` under `--no-water-held`). The trips, the drinks at a bank and the camps' distance to water are counted in every run; ratios are in thousandths and volumes in millilitres, whole numbers | boolean |
| `water.bands[].band` | The age band: `under_4`, `4_to_7`, `8_to_15`, `adults` (16 to 54), `elders` (55 and more), by the age at the moment counted; an infant carried is in none | string |
| `water.bands[].person_days` | The living of the band, counted each dawn, summed: its person-journées | body-days |
| `water.bands[].trips` | Trips to drink ended by a drink. A trip runs from the first walk a body decides for its thirst to its drink, one way: the walk back is not counted. A drink with no walk before it is no trip | count |
| `water.bands[].trips_per_person_day_milli` | `trips` a person-journée; `null` with no person-journée | thousandths, or null |
| `water.bands[].trips_given_up` | Trips that ended without a drink: a walk decided for something else, or its death (a death is counted with the adults) | count |
| `water.bands[].minutes_per_trip_milli` | The game minutes of a trip, its mean; `null` with no trip | thousandths of a game minute, or null |
| `water.bands[].metres_per_trip_milli` | The metres its feet covered in a trip, its mean; `null` with no trip | thousandths of a metre, or null |
| `water.bands[].minutes_per_person_day_milli` | The game minutes of the trips, a person-journée | thousandths of a game minute, or null |
| `water.bands[].metres_per_person_day_milli` | The metres of the trips, a person-journée | thousandths of a metre, or null |
| `water.bands[].drinks` | Drinks, whatever the source, with a trip before or not | count |
| `water.bands[].drinks_per_person_day_milli` | `drinks` a person-journée | thousandths, or null |
| `water.bands[].drinks_by_source.bank` | The band's drinks taken at running water (a river, a ford, a brook) | count |
| `water.bands[].drinks_by_source.hollow_held` | The band's drinks taken from a hollow in the drinker's arms | count |
| `water.bands[].drinks_by_source.hollow_at_hearth` | The band's drinks taken from a hollow lying in the place of the drinker's hearth (the square of `thought.place_tiles` its home lies in) | count |
| `water.bands[].drinks_by_source.hollow_lying_elsewhere` | The band's drinks taken from a hollow lying anywhere else | count |
| `water.drinks_by_source.bank` | Drinks of all ages taken at running water (a river, a ford, a brook) | count |
| `water.drinks_by_source.hollow_held` | Drinks of all ages taken from a hollow in the drinker's arms | count |
| `water.drinks_by_source.hollow_at_hearth` | Drinks of all ages taken from a hollow lying in the place of the drinker's hearth (the square of `thought.place_tiles` its home lies in) | count |
| `water.drinks_by_source.hollow_lying_elsewhere` | Drinks of all ages taken from a hollow lying anywhere else | count |
| `water.drinks_from_a_hollow_filled_by_another` | Of the drinks from a hollow, those from one last filled by another body than the drinker | count |
| `water.fills.all` | Put-ins of water that filled a hollow (`Event::WaterFilled`) | count |
| `water.fills.in_a_trial_of_the_hands` | Of them, those made by a body then in a trial of its hands | count |
| `water.fills.outside_a_trial` | Of them, those made by a body in no trial of its hands: a deed it keeps, done again at a bank | count |
| `water.fills.people` | The people who filled a hollow at least once | count |
| `water.fills.rows[].day` | The fills, the first 200, in order: the journée | day |
| `water.fills.rows[].body` | Who | body id |
| `water.fills.rows[].age` | Its age | age-years |
| `water.fills.rows[].ml` | What went in | millilitres |
| `water.fills.rows[].hollow_carried` | Whether it carried the hollow; `false`: the hollow lay within its reach | boolean |
| `water.fills.rows[].in_a_trial` | Whether it was in a trial of its hands | boolean |
| `water.ml.filled` | Water put in hollows over the run | millilitres |
| `water.ml.drunk_from_hollows` | Water drunk from hollows | millilitres |
| `water.ml.lost.leaked` | Water that seeped out of its hollow, journée after journée, by the hollow's tightness | millilitres |
| `water.ml.lost.spilt` | Water poured out, or run out at its carrier's death | millilitres |
| `water.ml.lost.torn` | Water gone with a hollow torn, or taken apart from it | millilitres |
| `water.ml.gone_stale` | Water told stale at the start of the first journée that found it kept past `hands.water.stale_days`, as it then was | millilitres |
| `water.ml.carried_mean_at_dawn` | Water in the hollows carried, at dawn, its mean over the dawns; `null` before the first dawn | millilitres, or null |
| `water.ml.kept_lying_mean_at_dawn` | Water in the hollows lying on the ground, at dawn, its mean | millilitres, or null |
| `water.ml.carried_mean_at_nightfall` | Water in the hollows carried, at nightfall, its sum over the nightfalls divided by the dawns counted | millilitres, or null |
| `water.ml.kept_lying_mean_at_nightfall` | The same for the hollows lying on the ground | millilitres, or null |
| `water.stale.drinks` | Drinks of stale water (the world knows; nothing showed it to the drinker) | count |
| `water.stale.people` | The people who took one at least | count |
| `water.stale.followed_by_the_gut` | Episodes of the gut begun the journée of a stale drink of that body or the next | count |
| `water.stale.gut_episodes_all` | Episodes of the gut begun in the run, whatever was drunk: the yardstick | count |
| `water.camp_to_water.person_days` | Person-journées counted for the distance: each dawn, each body with a home (infants carried left out) | body-days |
| `water.camp_to_water.within_100_m_milli` | The share of them whose home lay within 100 m of the nearest drinkable tile, straight line; `null` with none counted | thousandths, or null |
| `water.camp_to_water.within_200_m_milli` | The share of them whose home lay within 200 m of the nearest drinkable tile, straight line; `null` with none counted | thousandths, or null |
| `water.camp_to_water.within_300_m_milli` | The share of them whose home lay within 300 m of the nearest drinkable tile, straight line; `null` with none counted | thousandths, or null |
| `water.founders[]` | The founders the brain pilots, not carried, at the start (O66, 3 December 2026): one row each | rows |
| `water.founders[].body` | Who | body id |
| `water.founders[].held` | The waters it remembered at the start (`Brains::recalled_waters`): drinking places, one a chunk | count |
| `water.founders[].nearest_m` | The nearest of them, from its camp, straight line; `null` with none | metres, or null |
| `water.founders[].first_drink_minutes` | Its first drink of the run, any water: game minutes since the start; `null` if it never drank | minutes, or null |
| `water.founders[].first_drink_m` | Where it stood for that drink, from its camp, straight line; `null` if it never drank | metres, or null |
| `ties_deaths.learnt[]` | The deaths learnt by those whose ties weighed the dead (N8, 3 December 2026: those it saw stay at a home it left, its spouse, its child, its child's mother), in order: `body`, `dead`, `told` (told at a fire or by a finder; else seen lying), `after_days_milli` (from the death, in thousandths of a journée) | rows |
| `ties_deaths.learnt[].body`, `.dead`, `.told`, `.after_days_milli` | Who learnt it, the dead, whether it was told, and after how long (above) | |
| `ties_deaths.unheard[]` | Those still to learn a death at the end of the run: `body`, `dead` | rows |
| `ties_deaths.unheard[].body`, `.dead` | Who has still to learn it, and the dead (above) | body ids |
| `gathering_measure.rates.columns` | Gathering by patch, step 0 (7 December 2026): the names of the columns of `by_season[].bodies[]` | names |
| `gathering_measure.rates.by_season[].season` | By season from the first (`season`, 0 for the run's first sixteen journées), each body that gathered or walked out | index |
| `gathering_measure.rates.by_season[].bodies[]` | One row a body, in the order of `rates.columns`: `body` (id), `kj` (the food it gathered that season, by the content's energy), `hand_min` (game minutes its hands picked food), `out_kj` (the food gathered on its outings), `out_min` (game minutes out), `outings`. An outing runs from the step that takes the body out of reach of its home (`HOME_TILES`, on each axis) to the step that brings it back, and counts in the season it began; one not ended by the end of the run is not counted | rows |
| `gathering_measure.rates.by_season[].hand_kj_per_hour.*`, `gathering_measure.rates.by_season[].out_kj_per_hour.*` | Over the bodies of the season with minutes in the hand (out): `bodies`, and the lower quartile, median and upper quartile (`p25`, `median`, `p75`) of their rate, food gathered over an hour in the hand (out), an hour a 24th of a journée | kilojoules an hour |
| `gathering_measure.looks.*` | What the looks did of the trees and plants in view (`sim::brain::LOOKS`): `near` none, the body under a step (8 tiles) from where it last looked at them; `remembered` a look of the journée under a step away over the same ground, nothing changed in view; read again: `moved` no look kept under a step away over the same chunks, `own_pinches` only its own pinches of fruit changed the view since the nearest such look, `pinches` only pinches changed it (others' among them), `changed` something else changed it (a thing laid or taken, a tree felled); `unplaced` of the looks read again, those not kept (a chunk not placed that turn) | count |
| `gathering_measure.corners.runs`, `plants`, `plants_per_run_x10`, `by_plants`, `by_plants_last_and_more` | The runs of a corner's plants done with no thought (the pieces), from the thought that set the corner going to its end: `runs`, `plants` gathered in them, `plants_per_run_x10`, `by_plants` (runs by plants gathered, the last bin `by_plants_last_and_more` and more) | count |
| `gathering_measure.corners.ends.*.runs`, `.plants` | By why the run ended, `sim::brain::CORNER_ENDS`, each `runs` and `plants`: the first gate the piece found closed, the half rule, the zero line, no plant of its kind, the walk's steps (`passes`), a rest taken, or a thought woken by something else, `woken` | count |
| `gathering_measure.arrived_by_doing.*` | The thoughts woken by an arrival (`meta.timing.brain.by_wake.arrived`), by what the mind was about when it thought (`sim::brain::ARRIVED_DOING`) | count |
| `water.moves.calls` | Moves a body felt and proposed from its own notes (`News::MoveFelt`: a place it lived whose worth alone is above nothing, lot D1), whatever the run's settings | count |
| `water.moves.calls_to_a_place_of_no_surprise` | Of them, those to a place where the caller lived no surprise: from 29 November 2026 a place where it drank at a bank (none under `--no-water-trips`); from 30 November 2026 any place lived on as many days as its will asks, whatever it did there (D50, amended that day), so under `--no-water-trips` too | count |
| `water.moves.homes_changed` | Homes changed, whoever called and why (`News::Trying` of the way home: the caller, each one who followed, a move on a belief) | count |
| `water.moves.rows[].day` | The homes changed, the first 200, in order: the journée | day |
| `water.moves.rows[].body` | Who | body id |
| `water.moves.rows[].from_water_m` | The metres from the home left to the nearest drinkable tile, straight line | metres |
| `water.moves.rows[].to_water_m` | The same from the new home | metres |
| `water.moves.rows[].trips_a_day_milli` | The trips to water a day asks of the mover: the drinks it really takes at a bank a day, faded as its notes; `null` when a place's grade counts one round trip (`--no-water-trips`, or no night lived yet) | thousandths, or null |
| `water.moves.rows[].from_grade` | The grade of the home left by the mover's own notes of this season (`fare`), in per mille of a day of need; `null` with no note of it | per mille of a day of need, or null |
| `water.moves.rows[].from_water_trips_cost` | In that grade, what the trips to water cost: the walk to the drinking place it counts and back, energy and time, times the trips a day; the same unit | per mille of a day of need, or null |
| `water.moves.rows[].to_grade` | The grade of the new home, likewise | per mille of a day of need, or null |
| `water.moves.rows[].to_water_trips_cost` | The trips' cost in it | per mille of a day of need, or null |
| `water.thirst_problem.on` | Thirst lived as a problem (D57, amended 29 November 2026): the content's problems hold the kind `thirst` (`false` under `--no-thirst-problem` or `--no-problems`). Counted from the brain's news of that kind | boolean |
| `water.thirst_problem.lived` | Times the problem was lived: thirst called a body and it drank `problems.thirst_walk_tiles` or farther from where it was called | count |
| `water.thirst_problem.people` | The people who lived it at least once | count |
| `water.thirst_problem.waited` | Times its will made a body mean to try it and it could not begin there and then | count |
| `water.thirst_problem.trials_begun` | Trials of the hands begun from it | count |
| `water.thirst_problem.trials_begun_later` | Of them, those begun at a later free moment, not where it was lived | count |
| `water.thirst_problem.trials_begun_on_a_tale` | Of them, those aimed first at deeds told at the fire with the same problem | count |
| `water.thirst_problem.kept` | Trials from it kept: thirst came again and the body drank where it stood, of water its own hands had put in a thing during the trial; with `--judge-on-outcome` (D57, amended 29 November 2026), thirst came `problems.thirst_walk_tiles` or farther from every drinking place the body knows and it drank where it stood (from a hollow), after the trial did something new (what it kept: `problems.judge`) | count |
| `water.thirst_problem.given_up_walked_again` | Trials from it given up: their time out, the body walked to drink again and nothing of the trial served | count |
| `water.thirst_problem.unjudged_nothing_new_tried` | Trials from it ended unjudged: no new gesture was made | count |
| `water.thirst_problem.unjudged_never_walked_again` | Trials from it ended unjudged: their time out, the problem never lived again | count |
| `water.thirst_problem.keepers.people` | The trials kept, one row each (`rows`) | count |
| `water.thirst_problem.keepers.trips_per_person_day_milli_before` | The keepers' trips to drink a journée until their trial was kept, all keepers summed; `null` with none | thousandths, or null |
| `water.thirst_problem.keepers.trips_per_person_day_milli_after` | The same from then to the run's end or their death | thousandths, or null |
| `water.thirst_problem.keepers.rows[].body` | Who | body id |
| `water.thirst_problem.keepers.rows[].day` | The journée its trial was kept | day |
| `water.thirst_problem.keepers.rows[].trips_before` | Its trips to drink until then | count |
| `water.thirst_problem.keepers.rows[].days_before` | Its dawns until then | days |
| `water.thirst_problem.keepers.rows[].trips_after` | Its trips to drink since | count |
| `water.thirst_problem.keepers.rows[].days_after` | Its dawns since | days |
| `learnt.fire.passed[]` | Each fire passed to another home of its campement (N2a, 3 December 2026): `day` (the journée), `residents` (who lived there then) | rows |
| `learnt.fire.passed[].day`, `.residents` | The journée it passed, and who lived there then | journée, count |
| `learnt.fire.learnt_at_circle` | Bodies who saw their campement's fire elsewhere than they last saw it, sitting at the evening's circle (`missed` and `learnt_by_sight`, the reserve's, went with the pile on 18 December 2026, D58 amended) | count |
| `learnt.products.lived` | At the end, over the living (O47, 3 December 2026): of the deeds each keeps, saw give a thing or heard told (a take left out), those whose product it knows by its own hands | deeds |
| `learnt.products.told` | Of them, known by a tale that named the product | deeds |
| `learnt.products.unknown` | Of them, not known until tried | deeds |
| `learnt.meal_order.taken` | The meal order believed (3 December 2026): over the run, the heaps taken from a reserve to eat or to feed a young one, each the heap the taker believed spoils first (its age as seen and the keep it believes of its food, O11) | count |
| `learnt.meal_order.not_the_worlds_first` | Of them, those that were not the world's first to spoil in that reserve: where a belief and the world part | count |
| `fatigue.morning.bodies` | Fatigue (D61), its own block, last: the grown bodies (16 years and more, alive) counted each morning (an eighth of the day after dawn), summed over the days | body-days |
| `fatigue.morning.sleep_x10` | Their mean need for sleep in the morning (`fatigue`, 0 to 100), in tenths of a point; `null` with none | tenths, or null |
| `fatigue.morning.tired_x10` | Their mean short fatigue (`tiredness`, 0 to 100: the breath and muscles of the moment) | tenths, or null |
| `fatigue.morning.deep_x10` | Their mean deep fatigue (`weariness`, 0 to 100: the day's wear) | tenths, or null |
| `fatigue.morning.productivity_x10` | Their mean productivity from the two fatigues alone, in per cent (100 rested) | tenths, or null |
| `fatigue.morning.worn_permille` | The share of them under 80 % of their productivity | thousandths, or null |
| `fatigue.noon.*` | As `fatigue.morning.*`, at noon | as above |
| `fatigue.dusk.*` | As `fatigue.morning.*`, at each nightfall | as above |
| `fatigue.collapses` | Bodies laid down asleep by a full need for sleep, wherever they stood: counted once each, until their need falls below full | count |
| `fatigue.sleeps.by_day` | Sleeps of the grown ended in the run that began by day, before nightfall (D34, amended 1 December 2026: the law of sleep, the same by day and by night) | count |
| `fatigue.sleeps.by_day_minutes_mean` | Their mean length, in game minutes; `null` with none | minutes, or null |
| `fatigue.sleeps.by_day_from_dawn_hour` | Their count by the hour after dawn they began (24 values, 0 the first hour of light) | counts |
| `fatigue.sleeps.by_night` | Sleeps of the grown ended in the run that began at night | count |
| `fatigue.sleeps.by_night_minutes_mean` | Their mean length, in game minutes; `null` with none | minutes, or null |
| `fatigue.sleeps.by_night_from_dawn_hour` | Their count by the hour after dawn they began (24 values) | counts |
| `fatigue.rests.near_home` | Pauses chosen by the frame (D61: a body sits when rest and effort cost it less so), the body within the fire's reach of its home (`trials.imitate_tiles`) | count |
| `fatigue.rests.near_home_minutes_mean` | Their mean length meant, in game minutes; `null` with none | minutes, or null |
| `fatigue.rests.away` | As `fatigue.rests.near_home`, the body farther from its home | count |
| `fatigue.rests.away_minutes_mean` | As `fatigue.rests.near_home_minutes_mean` | minutes, or null |
| `fatigue.rests.from_gathering` | Of the pauses, those sat from gathering (the others from a walk) | count |
| `fatigue.rests.stood_under_10` | Pauses got up from (`News::Stood`) after under 10 game minutes sat | count |
| `fatigue.rests.stood_10_to_60` | After 10 to 60 minutes | count |
| `fatigue.rests.stood_over_60` | After more than 60 minutes | count |
| `fatigue.rests.stood_minutes` | The minutes sat in them, summed | minutes |
| `fatigue.walked_ticks` | The grown bodies' ticks walking awake, summed at each day's last tick | ticks |
| `fatigue.walked_slowed_permille` | Of them, the share walked slower for tiredness | thousandths, or null |
| `fatigue.effort.grown_days` | The grown bodies' days counted at each day's last tick | body-days |
| `fatigue.effort.walking_ticks` | Their ticks walking | ticks |
| `fatigue.effort.walk_pace_x10` | Their mean pace walking, in per cent of a grown rested body's, all causes (tiredness, weakness, illness, age, an infant carried) | tenths, or null |
| `fatigue.effort.gathering_ticks` | Their ticks gathering | ticks |
| `fatigue.effort.gather_pace_x10` | Their mean rate gathering, as `walk_pace_x10` | tenths, or null |
| `fatigue.effort.gathered_g` | The grams they gathered | grams |
| `fatigue.effort.hands_ticks` | Their ticks working with the hands | ticks |
| `fatigue.effort.idle_ticks` | Their ticks awake without toil | ticks |
| `fatigue.effort.toil_ticks` | Their ticks of toil awake | ticks |
| `fatigue.effort.burnt_kj` | The energy they burnt over the whole days (D61, amended 1 December 2026: rest at its share, effort by its intensity) | kJ |
| `fatigue.effort.walked_kj` | Of it, what the walk burnt | kJ |
| `fatigue.effort.thirst_toil_upt` | Their thirst's rise over the ticks of toil, in millionths of a point | millionths |
| `fatigue.effort.thirst_idle_upt` | Over the ticks awake without toil | millionths |
| `fatigue.turns.home.count` | The trip choices (D53, D61) to go home | count |
| `fatigue.turns.home.balance_mean` | The mean of what staying out was worth against going home, at those choices, per mille of a day of need: 0 with the frame off or at zero | per mille, or null |
| `fatigue.turns.home.felt_mean` | The mean fatigue felt at those choices (0 to 100) | points, or null |
| `fatigue.turns.stay.count` | As `fatigue.turns.home.count`, to stay out where it sees food | count |
| `fatigue.turns.stay.balance_mean` | As `fatigue.turns.home.balance_mean` | per mille, or null |
| `fatigue.turns.stay.felt_mean` | As `fatigue.turns.home.felt_mean` | points, or null |
| `fatigue.turns.on.count` | As `fatigue.turns.home.count`, to go on with its trip | count |
| `fatigue.turns.on.balance_mean` | As `fatigue.turns.home.balance_mean` | per mille, or null |
| `fatigue.turns.on.felt_mean` | As `fatigue.turns.home.felt_mean` | points, or null |
| `fatigue.periods[]` | One record a period of 16 journées, from the first (the drift of the lived ways) | list |
| `fatigue.periods[].from_day` | Its first journée | day |
| `fatigue.periods[].grown_days` | The grown bodies' days in it | body-days |
| `fatigue.periods[].looked` | The grown bodies whose ways were read at the period's first noon | bodies |
| `fatigue.periods[].sleep_out` | Of them, those holding the sleep-out way (`worth_half_minutes.*`, how many held each value of that way, written until 2 December 2026: the way gone, D53) | bodies |
| `fatigue.periods[].gathers` | Gatherings begun by grown bodies in the period | count |
| `fatigue.periods[].gather_tiles_mean` | Their mean distance from the gatherer's home (the larger of the two axes) | tiles, or null |
| `fatigue.periods[].nearest_tiles_mean` | Each gatherer's nearest gathering to its home in the period, averaged over the gatherers | tiles, or null |
| `fatigue.periods[].set_offs` | `News::SetOff` told: a place to gather chosen fresh and new (the measuring tool counts a trip once, the first set-off after the body's last gathering stopped, from the journal) | count |
| `fatigue.periods[].set_off_tiles_mean` | Their mean distance | tiles, or null |
| `fatigue.periods[].little` | Of them, those where an hour of the best plant seen there gave under 1,000 kJ (a tenth of a grown day's need): set off for little | count |
| `fatigue.periods[].tried.*.kept` | The trials judged in the period, by way: those kept | count |
| `fatigue.periods[].tried.*.back` | Those given back | count |
| `fatigue.periods[].copied.*` | The copies in the period, by way | count |
| `fire_presence` | Who is at the evening fire (D55), its own block, last (2 December 2026, the study of the tradition: before it the circles were read only through their proxies). Counted at each dawn from the brain's own circles (`News::Company`, its `at_fire`), for each living body past infancy. Since 12 December 2026 (F1) `present` means it heard someone at the talk, wherever it lay (within `trials.imitate_tiles` of another); `at_camp` still reads its home | |
| `fire_presence.nights` | The dawns that told a night | count |
| `fire_presence.by_age.*` | By age band at that dawn: `under_8` (past infancy), `8_12`, `12_16`, `grown` | |
| `fire_presence.by_age.*.dawns` | Its dawns | dawns |
| `fire_presence.by_age.*.present` | Of them, in its camp's circle that night | dawns |
| `fire_presence.by_age.*.at_camp` | Of them, lying at its camp at dawn: within the fire's reach (`trials.imitate_tiles`) of its home on either axis | dawns |
| `fire_presence.by_age.*.missed` | At its camp at dawn but out of the circle | dawns |
| `fire_presence.by_age.*.missed_asleep_at_dusk` | Of those, already asleep when the night fell (read by the vivarium at the tick of nightfall) | dawns |
| `lack` | The lack of what is expected, in shadow (D79, 26 December 2026), its own block: at each dawn the brain's own reading of each head's night (`News::Lack`), read by no choice. The thing expected is one of its notebook lying in its night | |
| `lack.needs` | The needs a presence serves, the order of every array below: `intimate`, `relational`, `collective` (its own three), `care` (its care for a child of its own: the child's figure's part at its care) | names |
| `lack.heads_read`, `.above_zero_at_end` | The heads read at least one night; of them, those whose level (the needs together) is above zero at their last night read | heads |
| `lack.highest.body`, `.day`, `.level_permille` | The highest level seen (the needs together), whose and at which night; `lack.highest` is `null` with nobody read | per mille of a day of need |
| `lack.heads[].body`, `.nights[].day` | A head and each of its nights, by the day the night closed | id; journée |
| `lack.heads[].nights[].level_permille` | Its level in each need after the night: the level of the night before, faded as every memory (half at a season), answered by what was received in the share it gives of what was expected, plus what was expected and not received | per mille of a day of need |
| `lack.heads[].nights[].expected_permille`, `.received_permille` | What the night was expected to fill of each need (each of its notebook near by the chance it comes, `worlds::ties`), and what those who lay there filled | per mille of a day of need |
| `lack.heads[].nights[].fed[].who`, `.chance_permille`, `.came`, `.counted`, `.gone`, `.share_permille` | Each one it expected at all or who came: who, the chance (the chance it came as the mind held it lying down, a counted belief), whether it came, `counted` (the mind counted on it: the night moved its chance; false through an absence no longer than those it lived of it), `gone` (believed dead, still counted on), `share_permille` (what its absence alone left lacking of what was expected, the needs together; 0 if it came) | |
| `lack.by_day` | Company as a signal of the body that runs all day (D85, 28 December 2026), in shadow: read by no choice. Its level rises at each hour of the clock by what it expected of that hour of the journée (those of its notebook, each near by the chance it lived of it at that same hour the journées before; D85 amended, lot 3) and those within earshot (`trials.imitate_tiles`) do not fill, at the pressing hunger's rise in an hour of a fast (`company.alone_hour_percent`), and is answered by those within earshot in the share they fill (`News::CompanyDay`) | |
| `lack.by_day.hours_columns`, `.set_offs_columns`, `.weighings_columns`, `.fires_columns` | The names of the columns of `hours[]`'s readings, of `set_offs[]`, of `weighings[]` and of `fires[]` | names |
| `lack.by_day.hours` | `[body, [[…], …]]`: each living body past infancy and its readings, one an hour of the clock, by `hours_columns`: the tick; its level after the hour in each need (`lack.needs`'s order); what it expected of that hour of the journée (`expected_permille`; before lot 3, `own_would_fill_permille`: what all of its own near would fill) and what those within earshot fill, the needs together; its pressing hunger (`Condition::hunger_felt`); `at_home` (D85 amended), 1 when it stands within a voice's reach (`trials.imitate_tiles`) of its home | tick; millionths of a day of need; per mille of a day of need; thousandths of a point |
| `lack.by_day.set_offs` | Each set-off home by the rank's rule (`home_by_day`, a body not already walking home; `News::CompanyHome`), by `set_offs_columns`: the body, the tick, whether the night had come (1), its level then (the needs together), what those of its notebook it believes live within the fire's reach of its home would answer of it, what the walk home costs it now (`worth::walk_now_cost`, D61's price: a rested body's walk costs nothing there) and the walk's minutes by the way its map knows | id; tick; 0/1; millionths of a day of need (two); per mille of a day of need; game minutes |
| `lack.by_day.kinds` | The names of the kinds of act, by the number `weighings[]` gives them | names |
| `lack.by_day.weighings` | D85 amended, in shadow (`News::CompanyWeighed`): each weighing by day away from home, its lists read again and priced by the company (each list's value less what its hours cost of the signal with those the head believes where they are spent: where it heard them say at the fire they go today, else where it saw them this journée, else where they live), beside two walks no list holds, home now and to where it believes one of its own today. By `weighings_columns`: the body, the tick; the real winner's first act (`kinds`), where, whether it goes on with what it held, its value and its price; `pick`, what the priced reading takes (0 the same list, 1 home now, 2 to one of its own believed today, 3 another of its lists), its first act, where, its value and price; whether a way home is known, home now's value and price; by what the one it would walk to is believed (0 none, 1 said, 2 seen, 3 lives), that walk's value and price; its level; the minutes of its walk home. Read by no choice | tick; millionths of a day of need; minutes |
| `lack.by_day.fires` | D85 amended, in shadow (`News::CompanyFire`): each head after each evening's talk, by `fires_columns`: the body, the journée the words are for, those of its notebook, those of them it heard say where they go that journée; then its own outing said, priced: the places it weighed (-1: none), whether it said one of them, whether one of its own it had heard had said that place, whether one had said any place it weighed, whether the priced reading takes another place (each place worth what it nets an hour less what its outing costs of company an hour), whether one of its own had said that one; what the place said costs of company, its outing's minutes, its level then | counts; 0 or 1; millionths of a day of need; minutes |
| `lack.by_day.fire_words` | `[body, day, [[who, place_x, place_y], …]]`: the words each head holds after each evening's talk, each of its own it heard and the place said (a place's key) | |
| `campements` | The campements (D64), its own block, last (2 December 2026): the homes chained within `camps.chain_tiles` (30) of each other, numbered by the world, read from the brain's own table. The older `years[].camp` and `settlements` are kept, unchanged, for the lab only | |
| `campements.cycles` | At each cycle's end (and the run's last tick), every campement | |
| `campements.cycles[].cycle` | The cycle | cycle |
| `campements.cycles[].camps` | Its campements, by number | |
| `campements.cycles[].camps[].id` | The campement's number | |
| `campements.cycles[].camps[].fire` | Its fire: where the home of its oldest resident (who slept most nights there) stood when the fire passed to it; it stays there while that one holds it (D70) `[x, y]` | tiles |
| `campements.cycles[].camps[].homes` | Its homes, each tile once, `[x, y]` | tiles |
| `campements.cycles[].camps[].people` | The ids of who lives there (every mind whose home is one of them) | ids |
| `campements.cycles[].camps[].by_tribe` | Its people by tribe (the vivarium's label: the mother's at birth), first then second | people |
| `campements.events` | Every change of a campement, in order | |
| `campements.events[].day` | Its day | day |
| `campements.events[].kind` | `born` (a home set far from every other, or the homes of a campement that died set elsewhere), `fused` (`other` touched `camp`, older, and is now of it), `split` (a part of more than one person went apart from `camp` as `other`), `left_alone` (one person left `camp` alone to live with no other home within 30 m, as `other`: a solitaire, not a fission; since 2 December 2026, counted as `split` before), `died` (its last home left) | |
| `campements.events[].camp` | The campement: the one born, the one that keeps its number, the one that died | |
| `campements.events[].other` | `born`: the campement its people came from when that one died meanwhile, else null; `fused`: the one fused into `camp`; `split`: the part gone apart; `left_alone`: the solitaire's campement; `died`: null | |
| `campements.counts` | How many of each kind | |
| `campements.counts.*` | `born`, `fused`, `split`, `left_alone`, `died` | count |
| `campements.rebuilds` | How many times the chain was built again (only when a home moved) | count |
| `place` | Where one lies (D70), its own block, last (3 December 2026): an hour before each dawn, every living body lying, a carried infant apart (it lies with its carrier). Distances are straight, tile to tile, in tenths of a metre; each summary is over the whole run (`run`) and over its last 16 journées (`last_16`). A measure: no rule reads it; the real to compare with is the study's § b.5 (1–2 m in the Ju/'hoansi ring, 4.8 m Efe, 7.8 m !Kung between neighbouring hearths) | |
| `place.sleepers` | Sleepers counted, a body an hour before a dawn | person-dawns |
| `place.carried` | Carried infants at those hours (not among the sleepers) | person-dawns |
| `place.nearest_sleeper.*.*` | Each sleeper's distance to the nearest other: `run` and `last_16`, each `n`, `p25_dm`, `median_dm`, `p75_dm`, `within_1m_permille`, `within_2m_permille`, `within_8m_permille` (absent but `n` when none) | dm, ‰ |
| `place.nearest_other_family.*.*` | The same, to the nearest sleeper of another family: a child under sixteen is its living mother's family, a married body its couple's, any other its own (the measure's definition, no rule) | dm, ‰ |
| `place.partners.*.*` | The same, between a body and its partner both lying, once a couple (the other of its latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, `place.spouses`, the written spouses. The families of `other_family` and the couples of `couples_last_16` stand on the same partner) | dm, ‰ |
| `place.mother_small_child.*.*` | The same, between a child under five not carried and its mother, both lying | dm, ‰ |
| `place.shared_tiles` | Tile-dawns holding two sleepers or more | count |
| `place.most_on_a_tile` | The most sleepers seen on one tile | count |
| `place.woken_by_neighbour.*` | Sleepers woken when a body lay down, got up or took a step `one_tile` or `two_tiles` from them (`farther` if the content reaches farther) | count |
| `place.place_taken` | Bodies the world refused a tile another lay on (the brain looks first: only two choosing one tile in one tick) | count |
| `place.couples_last_16.*` | Over the last 16 journées, each couple with at least four nights both lying: `couples`, `together` (within 2 m on half its nights or more), `apart` (under a tenth), `between`, and each couple's share `within_2m_permille_by_couple` (amended D70, 4 December 2026) | count, ‰ |
| `night_classes.grown_nights` | The nights counted (15 December 2026, the project lead's seven classes, beside the older `nights_out`): each living body of sixteen and more when the light ends (`night_from_percent` of the season), one night to the next dawn; a body dead before the dawn is not counted | nights |
| `night_classes.classes.*.n` | Each night in exactly one class, by where it fell asleep between the light's end and the dawn (asleep already at the light's end counts as lain there): `at_camp_all_night` (lain once at camp, asleep at dawn), `at_camp_risen_before_dawn` (lain once at camp, awake at dawn), `at_camp_up_and_lain_again` (lain again at camp), `several_places` (lain in more than one place), `at_another_campement` (one place, another campement's), `out_all_night` (one place beyond every campement), `never_lain`. At camp: the spot's campement by D64's chain (`Campements::fire_by_chain`, the nearest home within `camps.chain_tiles`) is its own home's at the light's end. Two lays out are one place within `camps.chain_tiles` of each other; the dawn reads the tick before it | nights |
| `night_classes.classes.*.women_16_49`, `women_50_plus`, `men_16_49`, `men_50_plus` | Each class by sex and age band at the light's end | nights |
| `night_classes.classes.several_places.caught_by_night`, `chosen_in_light` | Chosen: its mind on a trip it chose when the light ended (`Mind::on_trip`); caught: not | nights |
| `night_classes.classes.out_all_night.caught_by_night`, `chosen_in_light` | As `several_places`'s | nights |
| `night_classes.classes.never_lain.caught_by_night`, `chosen_in_light` | As `several_places`'s | nights |
| `night_classes.classes.out_all_night.alone_no_fire`, `alone_fire`, `company_no_fire`, `company_fire` | Company: another body lain within `camps.chain_tiles` of its last lay (the young asleep where they are); fire: a fire's warmth felt (`World::warmth_permille` above 0) when it lay down | nights |
| `night_classes.classes.at_another_campement.partner_s`, `parent_s`, `other_s` | Whose campement: its partner (the other of its latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, the world's written spouse) a member, else a parent's, else another's | nights |
| `night_classes.couples.*` | Each couple's night, both counted, a couple being a body and its partner as the dawns before observed them (the other of its latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, the written spouses): `side_by_side` (last lays within `place.bond_felt_tiles`), else `apart_at_camp` (both at camp; of them `apart_at_camp_two_homes`, their homes at the light's end apart), `she_left` / `he_left` (that one not at camp), `both_away`; `nights` all of them | nights |
| `thirst_spells.felt_from`, `samples_a_journee` | The thirst spells (15 December 2026, the thought's thirst gate), read from each person's gauges sampled 24 times a journée: a spell from the first sample at or above 29 points (`worth.thirst_felt_from`, about 1 % of body mass; the same line for a content without it) to the first under it | points, samples |
| `thirst_spells.grown.spells`, `thirst_spells.grown.open_at_death_or_end`, `thirst_spells.grown.past_3_percent`, `thirst_spells.grown.peak_points.*`, `thirst_spells.grown.peak_body_hundredths_percent.*`, `thirst_spells.grown.hours.*`, `thirst_spells.young.spells`, `thirst_spells.young.open_at_death_or_end`, `thirst_spells.young.past_3_percent`, `thirst_spells.young.peak_points.*`, `thirst_spells.young.peak_body_hundredths_percent.*`, `thirst_spells.young.hours.*` | Grown (16 and more at the spell's start) and young: `spells`, `open_at_death_or_end` (counted, its peak kept), `peak_points` and `peak_body_hundredths_percent` (`median`, `p90`, `max`; a point 3.5 hundredths of a per cent, D57), `past_3_percent` (spells whose peak passes 3 % of body mass), `hours` (`median`, `p90`, `max` of a spell's length) | spells, points, hundredths of a per cent, hours |
| `thirst_spells.past_3_percent_spells` | Each spell past 3 %, grown or young: `[person, start tick, peak's tick, end tick, peak points]` | ticks, points |
| `hunger_signals.samples_a_journee` | The hunger's two signals (lot S2, 16 December 2026), read from each person's signals sampled 24 times a journée: its day's hunger felt (`Condition::hunger_felt`), its exhaustion felt (`Condition::exhaustion_felt`), its ketosis and its liver's sugar left | samples |
| `hunger_signals.grown.hours_by_day_hunger_tenths`, `hunger_signals.grown.hours_by_exhaustion_tenths`, `hunger_signals.grown.hours_in_ketosis`, `hunger_signals.grown.fasts.n`, `hunger_signals.grown.fasts.over_a_journee`, `hunger_signals.grown.fasts.hours.*`, `hunger_signals.grown.fasts.peak_day_hunger.*`, `hunger_signals.grown.fasts.ketosis_at_end_percent.*`, `hunger_signals.young.hours_by_day_hunger_tenths`, `hunger_signals.young.hours_by_exhaustion_tenths`, `hunger_signals.young.hours_in_ketosis`, `hunger_signals.young.fasts.n`, `hunger_signals.young.fasts.over_a_journee`, `hunger_signals.young.fasts.hours.*`, `hunger_signals.young.fasts.peak_day_hunger.*`, `hunger_signals.young.fasts.ketosis_at_end_percent.*`, `hunger_signals.grown.hours_full`, `hunger_signals.grown.hours_full_fat_spent`, `hunger_signals.young.hours_full`, `hunger_signals.young.hours_full_fat_spent` | Grown (16 and more at the sample) and young: the hours by tenths (0 to 10) of the day's hunger felt and of exhaustion felt; the hours with a ketosis of half or more; the fasts, each spell from the first sample with the liver's sugar spent to the first with some back (`n`, `over_a_journee`, `hours` `median`, `p90`, `max`; the peak of the day's hunger felt in it, `median`, `max`; its ketosis at its end, `median`, `max`); a fast open at a death or the run's end counted; `hours_full`, the hours felt full (lot 1a, 21 December 2026: the day's room eaten, `Condition::full`), and `hours_full_fat_spent`, of them those with fat spent | hours, fasts, points, per cent |
| `hunger_signals.stomach.grown_kj_a_journee.*`, `hunger_signals.stomach.meals`, `hunger_signals.stomach.meals_ending_full`, `hunger_signals.stomach.meals_ending_stomach_full`, `hunger_signals.stomach.women_refills_tenths_of_journee.*` | The stomach (lot 1b, 22 December 2026): the kJ eaten a grown person-journée with a meal (`n`, `median`, `p90`, `max`); the meals, those after which the eater felt full (`Condition::full`), and of them those with its stomach full; the grown women's refills, each spell from thin (half the fat spent felt) to 80 % of the reserve (`n`, `open` at the run's end or a death, `median`, `max`) | kJ, meals, tenths of a journée |
| `hunger_signals.fasts_over_a_journee` | Each fast of a journée or more, grown or young: `[person, start tick, end tick]` | ticks |
| `burning` | Fire in the world (D62), its own block, last (2 December 2026, `etude-feu-monde-2026-12-02.md`): what the world alone did; the brain does not use fire yet. Read from the world's record of its fires at the run's end (`sim::burning::FireLog`). A run whose content has no `burning.ron` writes `{"on": false}` alone | |
| `burning.on` | Whether the content had the laws of fire | bool |
| `burning.fires` | The fires: each from its start (a lightning strike that lit something) to its last ember | count |
| `burning.per_cycle_milli` | Fires a cycle of 64 journées (the run's journées counted), in thousandths | thousandths |
| `burning.struck_nothing` | Strikes that fell where nothing burns: water, rock, wet ground with no tree near | count |
| `burning.by_season.*` | Fires by the season they started in (`spring`, `summer`, `autumn`, `winter`; a season with none is absent) | count |
| `burning.by_biome.*.fires` | Fires by the biome they started in (`valley` on a world with none) | count |
| `burning.by_biome.*.tiles` | The ground they burnt | tiles (m²) |
| `burning.by_biome.*.strikes` | The strikes there, lit or not | count |
| `burning.flame_minutes.median` | How long a fire flamed: from its start to the last minute anything of it flamed, over the fires out; the median | minutes of the clock (1/1440 journée) |
| `burning.flame_minutes.most` | The longest | minutes |
| `burning.smoulder_minutes.median` | How long it then smouldered: from its last flame to its last ember; the median | minutes |
| `burning.smoulder_minutes.most` | The longest | minutes |
| `burning.tiles` | Ground burnt, all fires | tiles (m²) |
| `burning.bounded` | Fires that reached the bound of tiles (`burning.ron`, `most_tiles`: 1 ha) | count |
| `burning.food_g` | Crops burnt on the plants (and on the struck trees), counted as the grams of the cycle they bore or still held | grams |
| `burning.things` | Things the fires set burning: the struck trees' dropped branches, the dead wood on the burnt ground | count |
| `burning.flared` | Struck trees whose smouldering ended in flames again (a holdover fire coming out) | count |
| `burning.fires_seen` | Fires at least one body saw (`World::burning_seen_from`) | count |
| `burning.seen.body_days` | Bodies that saw a fire (`World::burning_seen_from`: flames by day within sight, by night far under an open sky and within the forest's sight under trees; embers within 5 tiles), by journée | count |
| `burning.seen.bodies` | The distinct bodies | count |
| `burning.lit_nights.body_nights` | Bodies that stood at night where a fire's light was at least 0.1 lux (the full moon's), by journée | count |
| `burning.lit_nights.bodies` | The distinct bodies | count |
| `burning.warm_nights.body_nights` | Bodies a fire warmed at night (some of the night's cold kept off), by journée | count |
| `burning.warm_nights.bodies` | The distinct bodies | count |
| `burning.at_hand.body_days` | Bodies within the hands' sight (`near_tiles`, 4) of a burning thing lying on the ground, where a trial of the hands could see it, by journée (2 December 2026, D63) | count |
| `burning.at_hand.bodies` | The distinct bodies | count |
| `burning.at_hand.minutes` | The minutes spent so, summed over the bodies | body-minutes |
| `burning.warmth_minutes_permille` | The thousandths of the night's cold kept off, summed over bodies and minutes warmed | thousandths × minutes |
| `burning.brands.things` | Burning things carried by a body (picked up while they burned, by chance: no mind knows fire) | count |
| `burning.brands.bodies` | The distinct carriers | count |
| `burning.list[]` | Each fire, in order | |
| `burning.list[].id` | Its number, from 1 |  |
| `burning.list[].cause` | What lit it: `lightning`, `kit` (a couple's kit fire, block 2, lot L3) |  |
| `burning.list[].day` | The journée it started |  |
| `burning.list[].at` | Where: [x, y] | tiles |
| `burning.list[].biome` | The biome there, `valley` with none |  |
| `burning.list[].tree` | Whether it began in a struck tree | bool |
| `burning.list[].season` | The season it started in |  |
| `burning.list[].cycle` | The cycle, from 1 |  |
| `burning.list[].flame_minutes` | How long it flamed so far | minutes |
| `burning.list[].smoulder_minutes` | How long it smouldered after, null while it burns at the end | minutes, or null |
| `burning.list[].tiles` | The ground it burnt | tiles |
| `burning.list[].bounded` | Whether it reached the bound of tiles | bool |
| `burning.list[].things` | The things it set burning | count |
| `burning.list[].food_g` | The crops it burnt | grams |
| `burning.list[].roasted_g` | Of them, the seeds and nuts it left roasted on the ground (piece 3 of fire, 2 December 2026, `burning.ron` `feeds`) | grams |
| `burning.list[].animals` | The small animals it killed, left on the ground | count |
| `burning.list[].flared` | Whether its struck tree flared again | bool |
| `burning.list[].seen_by` | The bodies that saw it | count |
| `burning.list[].fed` | The things hands made catch for it (2 December 2026, D63): laid on it and caught, or caught in turn from only such things | count |
| `burning.list[].fed_by` | The bodies whose laying made something of it catch | body ids |
| `burning.list[].kept_minutes` | The minutes it burnt beyond its natural death (the minute nothing of it burnt but what hands made catch) to its last ember, or to the run's end; 0 when hands did not keep it | minutes |
| `burning.list[].lit_tick`, `out_tick` | The tick it was lit, and the tick its last ember died (null while it burns at the end); a kit fire's (`cause` `kit`) are read for the fires alive at each dawn (block 2, lot L3) | ticks |
| `burning.per_day` | Ticks a journée, to read those ticks by journée | ticks |
| `burning.hearth` | The family fire (block 2, lot L3, 13 December 2026, D62 amended): what bodies did for their fire | |
| `burning.hearth.lay`, `take`, `to_wood`, `brought` | Branches a body decided to lay on its fire's embers; to take up for its fire (lying at hand or on its way home); walks it took to a place where it saw wood; branches it came home carrying for its fire | count |
| `burning.hearth.warmed_nights` | Each body a fire warmed at night to a quarter of the warmth it needs or more, by the journée of the night's dawn | [body, journée] |
| `burning.hearth.woke_cold` | Each body the cold woke at night, by the journée of the night's dawn | [body, journée] |
| `burning.hearth.alive_at_dawn` | The tiles a lying thing burns on at each dawn: the fires alive | [journée, count] |
| `burning.hearth.brought_list` | Each branch brought home for the fire: its grams and the tiles from where it lay | [body, tick, grams, tiles] |
| `burning.hands` | What bodies did with fire (2 December 2026, D63, `etude-feu-vecu-2026-12-02.md`) | |
| `burning.hands.burns.*` | The burns (the law of `burning.ron`, `hurt`): `count`, the distinct `bodies`, of them in `flames` (else embers), by a thing `held` (let go), `asleep` when burnt; `dead`, the bodies a burn killed; `list[]`, each with `body`, `day`, `flames`, `held`, `asleep`, and since lot D1 of pain (13 December 2026) `depth` (of its deepest wound that minute: 1 red, 2 blisters, 3 deep, by `needs.ron`'s `pain.burns`; 0 none), its `peak` of pain and the gauge of `pain` right after; `by_depth`, the burns by that depth from 0; `pain_most`, the gauge's highest after a burn | count |
| `burning.hands.burns.list[].*`, `burning.hands.lays.list[].*`, `burning.hands.breaks.list[].*` | Each burn, laying or pull of those `list`s, its keys as told above (rows of their own since lot L4, 13 December 2026, when the short check run first burnt someone and laid on fire) | list |
| `burning.hands.lays.*` | The layings of a thing on another (the gesture `lay on`): `count`, the distinct `bodies`, `on_fire` (one of the two burnt), `caught` (the thing caught); `list[]`, each laying on fire with `body`, `day`, `caught` (the fire's number, or null) | count |
| `burning.hands.lays.against_trees`, `against_burning_trees`, `caught_from_trees` | Of the layings, those against a standing tree (piece 3 of fire, 2 December 2026), against one that flamed or smouldered, and those whose thing caught from the tree; `list[].tree` says a laying was against a tree | count |
| `burning.hands.breaks.*` | The pulls of the bare hands at a standing tree's branch (the gesture `break off`, piece 3 of fire): `count`, the distinct `bodies`, `on_fire` (the tree flamed or smouldered), `brands` (a burning branch came away); `list[]`, each pull at a burning tree with `body`, `day`, `gave` | count |
| `burning.feeds.*` | What burns left to eat (piece 3 of fire): `roasted_g` (seeds and nuts left roasted) and `animals` (small animals killed) over the fires, `things` (the pieces of food left), and the meals of them: `meals`, `eaten_g`, the distinct `eaters` and `eater_days` (body and journée) | grams, count |
| `burning.hands.fed_fires` | Fires hands fed (`list[].fed` at least 1) | count |
| `burning.hands.kept_fires` | Fires that burnt beyond their natural death by what hands made catch | count |
| `burning.hands.kept_minutes.*` | Those minutes beyond: the `sum` over the fires, the `most` of one | minutes |
| `children` | The children under glass (the children's lot, 3 December 2026, D69), its own block, last: each dawn (two ticks after it), each living body under sixteen by age band (the measure's bands, never a rule); each death under sixteen; each mother's change of camp with her children | |
| `children.near_tiles` | How near, on either axis, lying near another counts | tiles |
| `children.bands[]` | One a band | list |
| `children.bands[].band` | Its ages in years (`0-1`, `2-4`, `5-7`, `8-11`, `12-15`) | text |
| `children.bands[].dawns` | Child-dawns of the band | count |
| `children.bands[].mother_alive` | Of them, its mother alive | count |
| `children.bands[].near_mother` | Of those, lying within `near_tiles` of her | count |
| `children.bands[].camp_apart` | Of those, lying at that dawn beyond a campement's reach of her (`camps.chain_tiles`, D64, the straight distance between the two bodies, as `night_classes` reads a body lain in company). Before 29 December 2026 it compared the written homes (its home's hearth camp not its mother's), which counted an infant in arms the dawn after its mother chose a move, its own home being written later | count |
| `children.bands[].alone` | Dawns no living body of sixteen or more lay within `near_tiles` of it | count |
| `children.bands[].person.*` | Its tie by the dependence count (D69): its person, `mother`, `father`, `grandparent`, `sibling`, `other`; `hearth` when its hearth's reserve fed it more than any one person (amended 3 December 2026); `none` | count |
| `children.bands[].apart_person.*` | The same, on the dawns counted in `camp_apart`: with whom it lives apart | count |
| `children.bands[].strength_permille` | The mean strength of its tie: the share of what it ate that others gave it (D69) | ‰ |
| `children.bands[].went_with_mother` | At a mother's change of camp (dawn to dawn), her children of the band whose camp is hers after it | count |
| `children.bands[].stayed_behind` | Those whose camp is not hers after it | count |
| `children.mother_moves` | Mothers' changes of camp with a living child under sixteen | count |
| `children.left[]` | Each child under sixteen that stayed when its mother changed camp (8 December 2026): `day`, `child`, `mother`, `age_milli` | |
| `children.deaths[]` | Each death under sixteen: `body`, `day`, `age_milli`, `cause` (the `people[].died.cause` keys), `nearest_grown_tiles` (to the nearest living body of sixteen or more; null if none), `mother_tiles` (null if she is dead or unknown), `person` and `person_tiles` (its person by the dependence count and how far), `strength_permille` | list |
| `inventory.growing_percent` | A list is flagged when its size per person alive grew by more than this over the last two cycles (25) | per cent |
| `inventory.taken[]` | What grows (7 December 2026, the project lead: « qu'il n'y ait pas des listes qui augmentent de façon infinie »): every list of the world and the minds not bounded by construction, counted at the run's start, at each cycle's end and at the run's end (`sim::inventory`, `vivarium/src/inventory.rs`; what is not counted and why: below the table). Each list is `[total, per person alive]` | list of objects |
| `inventory.taken[].at` | `"start"`, `"cycle"` (a cycle's end) or `"end"` | text |
| `inventory.taken[].cycle` | Cycles ended by then | count |
| `inventory.taken[].day` | Journées elapsed by then | journées |
| `inventory.taken[].alive` | Bodies alive then: the divisor of the sizes per person | count |
| `inventory.taken[].growing.*` | The lists flagged: whose size per person grew by more than `growing_percent` since the last cycle's end two cycles before at least (the start is no base: the founders' minds start empty; a list from nothing is not flagged), each `[before, now]` a person; also told on stderr, one line an inventory | `[per person, per person]` |
| `inventory.taken[].lying.*` | The items lying on the ground, by material (corpses included) | `[total, per person]` |
| `inventory.taken[].lying_camp.*` | Of them, those laid in a camp (`world/items/lying_camp`'s), by material (7 December 2026) | `[total, per person]` |
| `inventory.taken[].food_lying.*.*` | The food lying, by material and age since it was made: `journee` (its first), `season` (its first season), `cycle` (its first cycle), `older` | `[total, per person]` |
| `inventory.taken[].lists.world/bodies` | Bodies alive | `[total, per person]` |
| `inventory.taken[].lists.world/body/route`, `world/body/carried` | Summed over the bodies: the waypoints of their walks under way; the items they carry | `[total, per person]` |
| `inventory.taken[].lists.world/items`, `world/items/carried`, `world/items/lying_camp`, `world/items/lying_away` | The items the world stores (the ground's own natural ones are drawn per chunk, never stored): all; carried; lying within `HOME_NIGHT_TILES` (12) of a home or a campement's fire (laid in a camp); lying elsewhere | `[total, per person]` |
| `inventory.taken[].lists.world/corpses`, `world/remains` | The corpses lying; the bones left where a corpse rotted, one a death until they weather away (D49, amended 7 December 2026) | `[total, per person]` |
| `inventory.taken[].lists.world/ground/chunks`, `world/food_ground/chunks`, `world/food_ground/items`, `world/by_chunk` | The chunks with stored items lying (lesson 3); of them, the chunks with food lying and that food (lesson 2 bis); the chunks with a body standing | `[total, per person]` |
| `inventory.taken[].lists.world/changes/chunks`, `world/changes/taken`, `world/changes/felled`, `world/changes/scars`, `world/changes/planted`, `world/changes/built`, `world/changes/picked` | What men changed (D28): the chunks changed; summed over them, the natural items taken, the trees felled, scarred and planted, what was built, the crops picked | `[total, per person]` |
| `inventory.taken[].lists.world/effort`, `world/homes`, `world/camps` | By body: the day's toil (D61), the home its mind holds, its campement's fire (D64) | `[total, per person]` |
| `inventory.taken[].lists.world/fouling` | The places a camp fouled (D49), fading | `[total, per person]` |
| `inventory.taken[].lists.world/hearths`, `world/breath`, `world/drank_stale` | The illness's dawn counts (hearths and the cold), what each body breathed of the sick since its draw (D68), who drank stale water | `[total, per person]` |
| `inventory.taken[].lists.world/ground_cache/felled`, `world/ground_cache/versions` | The placed trees' cache: the chunks with trees felled, the chunks changed by men | `[total, per person]` |
| `inventory.taken[].lists.world/fires/things`, `world/fires/ground`, `world/fires/trees`, `world/fires/burnt`, `world/fires/warmth`, `world/fires/natural`, `world/fires/hearths`, `world/fires/kit` | What burns (D62): things, ground tiles, trees; the chunks burnt; the bodies a fire warms; the chunks whose natural items burn; the hearths laid bare and the founders holding their kit fire (block 2, lot L3) | `[total, per person]` |
| `inventory.taken[].lists.events/fire_log/fires`, `events/fire_log/seen`, `events/fire_log/lit_nights`, `events/fire_log/warm_nights`, `events/fire_log/warmed_nights`, `events/fire_log/at_hand`, `events/fire_log/brands`, `events/fire_log/burns`, `events/fire_log/burnt_dead`, `events/fire_log/lays`, `events/fire_log/breaks`, `events/fire_log/left_food` | The world's log of fire (`World::fire_log`, a measure never emptied): every fire; the bodies by journée that saw one, stood in its light at night, were warmed, had one at hand; the brands carried; the burns; the burnt dead; every `lay on` and `break off`; the food a burn left | `[total, per person]` |
| `inventory.taken[].lists.events/brains/news`, `events/brains/nights`, `events/brains/campements`, `events/brains/fire_moves` | What waits for its reader: the trials' news, the nights at the fires, the campements' events, the fires moved (a measure never emptied) | `[total, per person]` |
| `inventory.taken[].lists.events/mind/carte/faded`, `events/mind/carte/map_news`, `events/mind/detour_news`, `events/mind/seasons/noted`, `events/mind/handwork/kept_news`, `events/mind/handwork/shown` | Summed over the minds, what waits for its reader: obstacles let go and other news of the mental map, the searches of a way round, the changes of belief on the crops, the deeds a trial left kept, the gestures done not yet shown to those around (lot 3a of « apprendre ») | `[total, per person]` |
| `inventory.taken[].lists.well/records/place`, `well/records/water`, `well/records/trial`, `well/records/deed`, `well/records/episode`, `well/records/belief` | The well's live records (the one memory), by kind | `[total, per person]` |
| `inventory.taken[].lists.well/slots`, `well/free`, `well/index` | The well's numbers ever given (freed ones included), those freed, its index of live records | `[total, per person]` |
| `inventory.taken[].lists.brains/minds` | The minds | `[total, per person]` |
| `inventory.taken[].lists.brains/camp_waters`, `brains/camp_waters/places`, `brains/laid_food`, `brains/laid_food/food`, `brains/bearers`, `brains/bearers/yearly` | The minds' shared memos: the camps whose drinking places were found and those places (O66); the chunks whose food lying was read and that food (lesson 2); the chunks whose bearing plants were placed (held least recently used out) and their crops' years kept (lesson 2) | `[total, per person]` |
| `inventory.taken[].lists.brains/bearers/yearly/bytes` | The bytes those crops' years hold: each year kept and its grams and picks a plant of its kind (7 December 2026), with each chunk's index of its plants among their kind (8 December 2026) | `[bytes, per person]` |
| `inventory.taken[].lists.brains/pending`, `brains/at_fire`, `brains/groups`, `brains/carried`, `brains/searching` | The minds whose look left chunks unseen; who lay at each fire tonight; the day's groups (D56); the infants carried; the minds on a search | `[total, per person]` |
| `inventory.taken[].lists.brains/corpses`, `brains/unmourned`, `brains/copied`, `brains/left_lying` | The corpse of each body dead (D56); the kin who have not learnt a death yet (until 29 December 2026 also `brains/unwidowed`, the spouses: the written widowhood left); the ways copied out of their teller's sight; the infants lying alone | `[total, per person]` |
| `inventory.taken[].lists.brains/deaths/unheard`, `brains/deaths/known`, `brains/deaths/learnt`, `brains/deaths/beast` | The deaths: not learnt yet by a tie, who knows each, those learnt, the bodies a beast killed still lying | `[total, per person]` |
| `inventory.taken[].lists.brains/ties/handed`, `brains/ties/feeding`, `brains/ties/dependent` | Since 18 December 2026 (D58 amended, the pile removed): the reserves' lists are gone; the young handed food this turn, the food set out to feed a young one by hand, who depends on others by its count (D69) | `[total, per person]` |
| `inventory.taken[].lists.brains/campements/homes`, `brains/campements/of`, `brains/campements/camps`, `brains/campements/members`, `brains/campements/camp_homes`, `brains/campements/nights`, `brains/campements/at` | The campements (D64): the homes synced, each body's campement, the campements, their members and homes, the nights each body slept at its own, each home's campement | `[total, per person]` |
| `inventory.taken[].lists.mind/water`, `mind/water_found`, `mind/food`, `mind/places`, `mind/denials`, `mind/looks`, `mind/left_alone`, `mind/unseen` | Summed over the minds: the drinking places known, those found to tell, the food seen, the places of plants bearing food (D53), the bare places to deny, the journée's looks, the plants left alone, the chunks in sight not yet learnt | `[total, per person]` |
| `inventory.taken[].lists.mind/book`, `mind/corner_plants`, `mind/joined_left`, `mind/kin`, `mind/nurses`, `mind/findings`, `mind/ranks/worth`, `mind/dark_fear/suspects`, `mind/arms/items` | Summed over the minds: the people its trust book keeps (lot 3a), the plants of its corner, those it left joining a move, the close ones it last saw (the absences a search reads), the women it saw nursing at its last dawn's fire (D47, amended 9 December 2026), what its searches found, the places ranked by worth (lesson 3), the dark's suspects, what its arms hold | `[total, per person]` |
| `inventory.taken[].lists.mind/counts/held`, `mind/counts/fallen`, `mind/counts/felt`, `mind/dependence/by`, `mind/dependence/gave` | Summed over the minds: the things it counts (causes), those fallen since its last fire, what each problem cost it; who fed or carried it lately, whom it fed (D69) | `[total, per person]` |
| `inventory.taken[].lists.mind/handwork/barred`, `mind/handwork/holding`, `mind/handwork/practised`, `mind/handwork/served`, `mind/handwork/made_kinds`, `mind/handwork/novel`, `mind/handwork/tried_heard`, `mind/handwork/failed`, `mind/handwork/results`, `mind/handwork/kept`, `mind/handwork/seen`, `mind/handwork/trial_seen`, `mind/handwork/thread`, `mind/handwork/eased`, `mind/handwork/amiss`, `mind/handwork/heavy`, `mind/handwork/taking`, `mind/handwork/along`, `mind/handwork/watched` | Summed over the minds, its hands (D57): the things barred, what it holds, the deeds practised, the kinds that served, made, the novelties to tell, the heard deeds tried, the failures (gestures that gave nothing) and their journées, the deeds kept and seen, the trial's thread and what eased in it, the deeds amiss, the things too heavy, those to take up, the gestures it saw others do (lot 3a of « apprendre ») | `[total, per person]` |
| `inventory.taken[].lists.mind/handwork/laid`, `mind/whose/seen` | Summed over the minds (N1, 10 December 2026): the things each laid and remembers, at its feet or at a hearth, kept `hands.laid_days` at most; the things it saw another lay, believed theirs | `[total, per person]` |
| `inventory.taken[].lists.mind/handwork/practised/bytes`, `mind/handwork/tried_heard/bytes`, `mind/handwork/seen/bytes`, `mind/handwork/watched/bytes` | Summed over the minds, the bytes those four lists hold, their room used or not (7 December 2026) | `[bytes, per person]` |
| `inventory.taken[].lists.mind/carte/landmarks`, `mind/carte/obstacles`, `mind/carte/routes`, `mind/carte/route_elbows`, `mind/carte/thread` | Summed over the minds, its mental map: landmarks (obstacles apart), obstacles, routes and their elbows, the day's thread | `[total, per person]` |
| `inventory.taken[].lists.mind/stores/keeps`, `mind/learner/ate_today`, `mind/learner/episodes`, `mind/learner/beliefs`, `mind/slot/waiting`, `mind/slot/quenched`, `mind/bed/pending`, `mind/bed/own`, `mind/bed/saw` | Summed over the minds: the stores it believes (N3); what it ate since dawn, its episodes and beliefs (D50); its objectives waiting and the places its thirst ceased (D60); the nights by the sick not judged yet, its own sought at night, and the ones it saw lying or sick tonight (D70, amended 9 December 2026) | `[total, per person]` |
| `inventory.taken[].lists.mind/course/rest`, `mind/course/asleep` | Summed over the minds, its held list (weighing step 2, 23 December 2026): the objectives of its course still to come after the one it is on, and those not done, asleep, that live by the memory's law | `[total, per person]` |
| `inventory.taken[].lists.mind/beds` | Summed over the minds (weighing step 5, 23 December 2026): the places where it saw one of its own lying by night, counted night after night (where it believes each sleeps); the beds of one no longer in its notebook go with it | `[total, per person]` |
| `inventory.taken[].lists.mind/expect/least` | Summed over the minds, what the holders of its beliefs keep of minutes spent without the state coming (every objective holds its expectation, 23 December 2026): one entry a place gone to, a grove or a deed, erased when lived to its state | `[total, per person]` |
| `wood.near_tiles`, `wood.far_tiles` | The two reaches around a campement's fire the dead wood is counted within: the camp (20) and the walk for wood (100) (block 2, lot B1, 13 December 2026; `vivarium/src/wood.rs`, read by block 2's `feu.py`; it changes nothing in the run) | tiles |
| `wood.rows[]` | The dead wood counted at each season's end and at the run's end | list of objects |
| `wood.rows[].day` | Journées elapsed by then | journées |
| `wood.rows[].taken` | The natural items taken off the ground and not come back, over the world (`World::taken_count`) | count |
| `wood.rows[].branches.lying_away`, `.lying_camp`, `.carried` | The branches kept as items: lying farther than 20 tiles from every campement's fire, lying within 20 tiles of one, carried | count |
| `wood.rows[].camps[]` | Each campement then | list of objects |
| `wood.rows[].camps[].id`, `.fire`, `.people`, `.g20`, `.g100` | Its number, its fire (`[x, y]`), its members, and the grams of dead wood (`branch`) lying within 20 and 100 tiles of its fire, the ground's own and the branches laid (`World::lying_g_within`) | count, tiles, count, grams |

## What the inventory does not count, and why

A list is bounded by construction when a cap holds it, when it has one entry a kind of the content,
or when it is emptied at every turn; the inventory counts every other (7 December 2026). Not counted:

- **Capped**: a mind's places of the day and places lived (`LIVED_MAX`), its last days (twice the
  longest trial), its ways heard (`fire.heard_max`), its habit (its last days), its overruns
  (`clock::RETURNS_KEPT`), its goals given up (`GIVEN_UP`), its companions' facts
  (`decisions.facts_kept`), the deeds told (`TOLD_KEPT`), the things laid at its feet (content),
  its filled hollows (`KEPT_HOLLOWS`), its days eaten (`DAYS_EATEN`); a body's skirts (content) and
  a woman's reserve at her last dawns (`conceive_gain_days`); the world's last dead
  (`FALLEN_KEPT`), its planned walks (`PLAN_SLOTS`); the map's landmarks and routes are capped too
  (`carte.landmarks`, `carte.routes`, 128 each) but counted, as the project lead asked.
- **One a kind**: a mind's confidence (one an activity), its problems and its learner's
  queues (one a problem; the episodes in them are counted), its seasons' kinds and spans and its
  stores' yields and energies (one a kind of food or a crop), a place's kinds and bare years (one a
  kind of plant); the brains' food table; the world's content tables (kinds of tree, rock, flora,
  crops, spawns).
- **Emptied at every turn**: who fell asleep, the goers, what tonight's fires told, and the deaths
  learnt; the world's intentions waiting and its path searches (one a
  body at most).
- **Held least recently used out**: the minds' shores, the world's placed trees, walkable links,
  rocks, bearing plants and natural items, the map's tiles and woods (each a fixed capacity); the
  mental map's caches (one answer each, of its landmarks).

## The well counted (`--count-well`)

`well`, last in the file and only with `--count-well` (the well's lot 1, 9 December 2026; the
project lead, 8 December: « prendre des métriques… réfléchir au fonctionnement actuel »): what the
inventory did not count, at each season's end (`sim::brain::counted`, `vivarium/src/well.rs`).
Without the flag nothing is noted, the run is as it was and the key is absent; with it, the run
is the same to the bit (its notes change no mind, no memo, no order), and the noting costs some
4.5 % of the run's instructions (611 × 96 on map C′: 2.3 % hashing the places ranked, 2.1 % the
plants read).

| Key | Meaning | Unit |
|---|---|---|
| `well[]` | One a season's end, the first season's first | list of objects |
| `well[].day`, `well[].alive` | Journées elapsed by then; bodies alive | journées; count |
| `well[].figures.season` | The season counted, from 1 | count |
| `well[].figures.chunks/held` | Chunks whose trees and plants bearing food the brains hold (`Placed`) | count |
| `well[].figures.chunks/held/bearers_sole` | Of them, those whose bearers' list the brains hold alone (`Arc::strong_count` 1): only those lists are the brains' memory; the others are the world's ground cache's too | count |
| `well[].figures.chunks/held/read_this_season`, `read_last_season`, `unread_two_seasons` | Of them, last read by a mind this season, the season before, or neither | count |
| `well[].figures.bytes/held/bearers_sole`, `bytes/held/bearers_shared` | The bearers' lists (with their `Arc` header), held alone or shared with the world | bytes |
| `well[].figures.bytes/held/kinds`, `of_kind`, `yearly`, `tallies` | Per held chunk, summed: each bearer's kind number, its place among its kind, the year's crops (`Yearly`: room and arrays), the plants tallied by place and kind (`Tallies`: its four lists). Kinds, places and the tallied plants' indices are kept narrow since 9 December 2026 (a byte each up to 256, two up to 65,536, four beyond) | bytes |
| `well[].figures.bytes/held/tallies/states`, `groups`, `plants`, `left` | `tallies` part by part (9 December 2026): what each kind bears now, the groups by place and kind, the plants' indices, the grams left on each; `held/tallies/*` counts their entries | bytes; count |
| `well[].figures.bytes/held/yearly/entries`, `grams`, `taken` | `yearly` part by part (9 December 2026): the entries' room, what each plant bears in the year, what was picked off it; `held/yearly` counts the entries, `held/yearly/plants` the plants they keep | bytes; count |
| `well[].figures.held/bearers`, `held/bearers/most` | The bearers of the held chunks, and the most one chunk holds (past 256, its indices take two bytes) | count |
| `well[].figures.bytes/held/lru` | The cache itself: its packed entries' room (each with a `Held` inline and its chain) and its index by chunk; `bytes/held/lru/held_inline` is the `Held`s' part of it | bytes |
| `well[].figures.bytes/held/placed_set`, `chunks/let_go`, `chunks/placed_again` | The bound (the well's lot 2, 9 December 2026): the chunks ever placed, a bit each (`Placed::ever`, pages of 32 × 32 chunks); since the world began, the chunks let go after a whole journée unread (`DAYS_UNREAD`, a season before 9 December 2026) and those placed again after, out of the turn's count | bytes; count |
| `well[].figures.chunks/shores`, `bytes/shores/lists`, `bytes/shores/lru` | The places to drink at: chunks held, their lists' room, the cache's entries and index; let go with the plants after a journée unread (9 December 2026) | count; bytes |
| `well[].figures.chunks/laid_food`, `bytes/laid_food/table`, `bytes/laid_food/food` | The food lying read: chunks, the table by chunk, the food lists' room | count; bytes |
| `well[].figures.reads/season/bearers`, `reads/season/shores`, `reads/season/either` | Chunks a mind read this season: their trees and plants (a use of `Placed`, not a peek), their places to drink, either: the working set a bound by season keeps | count |
| `well[].figures.world/picks`, `bytes/world/picks` | The world's picks (D45, the world by level of detail, lot 2, 9 December 2026): what men picked, kept in the chunks' changes, and the room they take (`World::picks_held`) | count; bytes |
| `well[].figures.minds` | Minds counted | count |
| `well[].figures.bytes/map/landmarks`, `bytes/map/landmarks/bank_eyes`, `bytes/map/routes`, `bytes/map/thread`, `bytes/map/memos` | Summed over the minds, the mental maps' room: landmarks (of it, the six bank eyes every landmark carries), routes with their elbows, the day's thread and the walk, the memos of what it asked (lines barred, water known, barred by, leads, ways, ways from a landmark, lived index, neighbours) | bytes |
| `well[].figures.map/obstacles` | Landmarks that are obstacles, the only ones whose bank eyes serve | count |
| `well[].figures.judged/gather`, `judged/gather_here`, `judged/whole` | Since the start: places ranked at the gathering choice (`place_to_gather`) by what they are worth to the mind wherever it stands (what it saw bearing, its belief of the kind's hour, its arms' room); the same with where it stands and how it weighs a trip now; places weighed whole (walks, barred, worth) | count |
| `well[].figures.judged/read`, `judged/read_place` | Since the start: places read standing at them (`read_place`) by every input it reads of each plant (its hour believed, spent, left alone, a mate at it, grams left, barred from where it stands); the same, what bars it aside | count |
| `well[].figures.judged/*/again`, `judged/*/same` | Of those, the judgements of a place the mind had judged before; of them, those on the same inputs as its last judgement of it | count |

## The grid of sectors measured

At each season's end (D75, lot 1, 25 December 2026): what the world's grid of sectors says grows in a sample of sectors, against the same counted thing by thing. No mind reads the grid; the block changes nothing in the run. The sample is the sectors of the three sizes each living body stands in, each once.

| Field | Meaning | Unit |
|---|---|---|
| `sectors.sides_tiles` | The three sizes of sector, a side | tiles |
| `sectors.kinds` | The kinds registered: each species of tree, then each kind of the flora | count |
| `sectors.differing` | Over the run, the sampled sectors whose counts differ from the exact count: **0, or a bug** | count |
| `sectors.seasons[].day` | The journées elapsed at this season's end | journées |
| `sectors.seasons[].sampled` | The sectors of the sample, by size (32, 128, 512 tiles) | counts |
| `sectors.seasons[].chunks`, `.things` | The chunks of the sample on the map, each once, and the trees and plants growing in them, counted thing by thing | count |
| `sectors.seasons[].most_kinds.chunk`, `.vast` | The most kinds one chunk of the sample holds, and one 512-tile sector | count |
| `sectors.seasons[].differing`, `.differences` | This season's sectors differing from the exact count, and the first five told | count; text |
| `sectors.seasons[].read`, `.computed`, `.recomputed` | Since the run's start, by size: the sectors asked of the grid; those counted for the first time; those counted again (a chunk whose version moved, a wider sector with a change under it) | counts |
| `sectors.seasons[].held`, `.bytes` | The sectors the grid holds counted, by size, and the room they take (keys, stamps, counts, and the changes counted under the wider sectors) | counts; bytes |
| `sectors.seasons[].seconds.placing`, `.grid`, `.exact` | On the wall, this season's measure: placing the sample's land where it was not yet (the trees and bearers the grid reuses); reading the sample from the grid; counting it thing by thing | seconds |

## What follows what (`sequels`)

`sequels`, after `sectors` (D76, lot 1 of « the far moment », 25 December 2026): each mind's memory of « after this came that, at such a delay » (`sim::brain::sequel`); since the far moment's lot the weighing reads the far moments held (`sim::brain::far`). A note is written `source:what+` when the thing begins and `source:what-` when it ends: `crop:<kind>` a kind's crop believed come on or ended, `lean:0` a hungry journée (it ate less than half its usual), `day:thin`, `day:thirsty`, `day:hungry` (at nightfall) and `day:cold` (the night before) the marks of its day, `close:0` a close one missed then back, `dead:0` a close one learnt dead, `child:0` its spouse seen with child then a newborn of its own seen, `worse:<kind of objective>` a result far worse than usual. The delays are in doubling lengths: 1, 2, 3–4, 5–8, 9–16, 17–32, 33–64, 65 journées and more.

| Field | Meaning | Unit |
|---|---|---|
| `sequels.notes[].source`, `.what`, `.begins`, `.count` | Over the run, the notes taken by kind: the two marks of hunger read side by side at `lean` and at `day` / `hungry` | count |
| `sequels.first_sights` | Kinds first seen or told bearing: no change of a belief, so no note and no sign (a defect counted, not mended) | count |
| `sequels.again_by_gap` | A note taken again, by the journées since the same note before (doubling lengths): the first cases are beliefs that flicker, the cycle's return falls in 33–64 | counts |
| `sequels.came`, `sequels.nothing` | The times a sequel counted its thing come, and the times a sign came again with nothing since | count |
| `sequels.nothing_by_gap` | Those « nothing », by the journées since the sign's note before: within a few journées, a flickering belief is refuting a sequel (a defect counted, not mended) | counts |
| `sequels.left`, `sequels.left_unsized` | Sequels that found no room among the 16 of their like or left for a worthier one; those of them whose thing has no size | count |
| `sequels.sizes[].source`, `.what`, `.by_bits`, `.sum_permille` | The things with a size that ended over the run, by kind (lot 1b): how many by the bits of their size (0; 1; 2–3; 4–7; … 256–511 is the tenth class; the last open), and their sizes summed. A size is what the journées the thing lasted lost of what it touches | count; ‰ of a day of need |
| `sequels.back`, `sequels.back_whole` | The look-backs of those things, by the journées from the thing's beginning back to the last thing touching the same that weighed as much (doubling lengths); and those that found none as heavy, back to the mind's first note | counts |
| `sequels.recalls[].source`, `.what`, `.begins`, `.count` | Far moments recalled by a sign, by the thing recalled | count |
| `sequels.recalls_total`, `sequels.person_days`, `sequels.recalls_per_1000_person_days` | All the recalls; the journées closed by a mind (infants apart); the recalls for a thousand of them | count |
| `sequels.moments_came`, `sequels.moments_passed` | Far moments let go because their thing came; and those let go past the latest delay their thing ever came at | count |
| `sequels.far_decided[]`, `sequels.far_decided_total` | The weighings a far moment decided (D76 amended, the far moment's lot): without what the far moments add, another list would have won; by the thing expected of the nearest moment held (`source`, `what`, `begins`, `count`) | count |
| `sequels.days[].far_weighings`, `.for_later_offered`, `.for_later_chosen`, `.far_decided` | Each journée: the weighings made by a mind holding a far moment food relieves; those a gathering for later was offered to as a rival; those that chose it; and those the far moments decided | count |
| `sequels.minds`, `sequels.kept_total`, `sequels.kept_median`, `sequels.kept_max` | At the end: the living minds, and the sequels they keep (16 at most each) | count |
| `sequels.pairs[].sign_source`, `.thing`, `.sequels`, `.came`, `.nothing` | At the end, the sequels kept by the source of their sign and by their thing: how many, their times come and nothing | count |
| `sequels.pairs[].again`, `.once`, `.refuted`, `.mixed` | How those stand: came twice or more at one delay and never failed; came once, never failed; failed as often as it came; neither. Only a crop's sign follows the world's calendar: a sequel true against it is a `crop` sign standing `again`, which needs two cycles lived | count |
| `sequels.people[].body`, `.years`, `.noted`, `.recalled` | Each living mind with a sequel, a recall or a period: its age, the kinds of note it ever took, the far moments it was recalled | count |
| `sequels.people[].held[].sign`, `.thing`, `.since`, `.usual`, `.latest`, `.chance_permille`, `.size_permille` | The far moments it holds: the sign that recalled it, the thing, the journée recalled, the usual and the latest delay, its chance, the size the thing came with (0: a thing with no size) | journées; ‰; ‰ of a day of need |
| `sequels.people[].past` | The things with a size it lived and still looks back to, each `[what it touched, the journée it began, its size]`: one is kept while none touching the same since weighed as much, so the first of each is the heaviest it ever lived | —; journée; ‰ of a day of need |
| `sequels.people[].periods` | The things that came back after themselves (D76, the period, in shadow), each `[thing, the times it came back by the delay since its coming before (doubling lengths), those delays summed by the same lengths, the journée it last came back at each, whether the thing has a size]`; a mind is listed with a period alone | —; count; journées; journée; — |
| `sequels.people[].kept` | Its sequels, each `[sign, thing, the times come by delay, the times nothing, the sizes of the thing summed over its times in ‰ of a day of need, whether the thing has a size]` | — |
| `sequels.days[].day`, `.minds`, `.moments`, `.holding` | Each journée's close: the minds, the far moments they hold, the minds holding one at least | count |
| `sequels.days[].adults`, `.adults_knowing_food_that_keeps`, `.hour_kj_median` | The adults (16 years and more); those who believe a food bearing now, of which they know the keep and the hour; what an hour of the best gives, the median | count; kJ |
| `sequels.days[].cost_permille_median` | What an hour of gathering costs an adult: its hands' effort at the fatigue it feels, and what gathering burns above rest | ‰ of a day of need |
| `sequels.days[].adults_with_worth`, `.worth_permille_median`, `.worth_over_cost` | The adults holding a far moment of hunger or of their body melting (lot 1c) for which a food they know keeps long enough; what an hour of it would be worth then (law 5: its share of a day of need, at most the size the hunger came with, times the chance, faded by the adult's patience); those for whom it passes the cost. In shadow: nobody acts on it | count; ‰ of a day of need |
| `sequels.days[].chance_permille_median`, `.left_days_median`, `.size_permille_median` | Of those moments: the chance, the journées left to the usual delay, the size the hunger came with | ‰; journées; ‰ of a day of need |
| `sequels.days[].hours[]` | Each of those adults: `[body, worth, cost, chance, journées left, size]` | ‰ of a day of need; ‰; journées |
| `sequels.coming[].season`, `.weighings`, `.closes` | The coming journées as moments (D76 amended, 28 December 2026, step 1 of « prévoir et garder »; since its step 3 the weighing reads the journées' asking and price at a list's end, `sim::brain::far`, and these counts of the outing stay a measure read by no choice; `sim::brain::coming`), by season: the weighings of the grown (16 years and more) and their closes of a journée | —; count |
| `sequels.coming[].days_tenths` | At a close, the journées to come that what the person laid relieves, the nearest first and what ends soonest eaten first, each `[tenths of a journée's asking (its own eating and its mouths'), closes]` | tenths of a journée; count |
| `sequels.coming[].offered`, `.worth_more`, `.covered`, `.ahead`, `.cost` | The weighings where an outing could be made for a food that keeps a journée at least: a spot the memory keeps gives one today (from 28 December 2026; before, an hour of the hands at any food believed bearing, priced with no walk); those where the best such outing (the most its load, left for later, is worth above the visit's cost: the walk there and back and the effort at the spot) is worth more than it costs; those where every food's load reaches only journées relieved whole already; over `worth_more`, the farthest journée relieved more with the best outing's load (where its food is eaten, or where an older thing it spared is: what rots is eaten first and spares what keeps), each `[journées ahead, weighings]`; the best outing's cost summed over `offered` | count; journées; ‰ of a day of need |
| `sequels.coming[].tomorrow_price`, `.tomorrow_bare` | What tomorrow costs with nothing made ready, summed over the weighings: its next answer's price as the reading of the point slept at gives it, the need itself (1000) with no answer; and the weighings where tomorrow has none | ‰ of the need itself; count |
| `sequels.coming[].foods[].food`, `.offered`, `.worth_more`, `.covered`, `.ahead`, `.farthest`, `.worth` | The same by food (its material's id): the weighings an outing for it could be made at (its cheapest visit for what it gives), those where its load is worth more than the outing costs, those where all it reaches is relieved already, the farthest journée relieved more with it over `worth_more`, the farthest ever (past its own keep only by what it spared), and its worth summed over `offered` | count; journées; ‰ of a day of need |

## The memory of tracts measured

At each season's end (D77, lot 2 of the perception, 25 December 2026): what each living mind keeps of its land by tracts, squares of eight places filled by what its eye reads. No choice reads a tract; the block changes nothing in the run. A figure given as `.median`, `.least`, `.most` is over the living minds.

| Key | What | Unit |
|---|---|---|
| `tracts.side_tiles` | The side of a tract | tiles |
| `tracts.seasons[].day` | The journées elapsed at this season's end | journées |
| `tracts.seasons[].minds` | The living minds read | count |
| `tracts.seasons[].tribe_tracts` | The tracts the living of each tribe hold together (A, B) | counts |
| `tracts.seasons[].tracts.median`, `.least`, `.most` | The tracts a mind holds | count |
| `tracts.seasons[].walked.median`, `.least`, `.most` | Those it stood in while looking | count |
| `tracts.seasons[].glimpsed.median`, `.least`, `.most` | Those it saw only from outside | count |
| `tracts.seasons[].seen_mj.median`, `.least`, `.most` | What its tracts stood for when seen: the food on the plants of each at the noon of the journée it was last seen, untouched, from the land's food by cells (`land_food.grid`) by the tract's share of its cell's surface. The world's truth, never given to the mind; an approximation | megajoules |
| `tracts.seasons[].stale_permille.median`, `.least`, `.most` | Of its tracts, those whose cell bears nothing at this season's last noon | per mille |
| `tracts.seasons[].tribe_share_permille.median`, `.least`, `.most` | Of the tracts its tribe's living hold together, those it holds | per mille |
| `tracts.seasons[].sure_permille.median`, `.least`, `.most` | How sure its tracts still are, their mean: the law of time (`trust.apart_days`) on the journées since each was seen, worked out at the read | per mille |
| `tracts.seasons[].bytes.median`, `.least`, `.most` | The room its tracts take | bytes |
| `tracts.seasons[].people[].body`, `.tribe` | Each mind: its body and its tribe | id; 0 or 1 |
| `tracts.seasons[].people[].walked`, `.glimpsed` | Its tracts walked, and only glimpsed | counts |
| `tracts.seasons[].people[].plants` | The trees and plants its eye read in them, each place counted once | count |
| `tracts.seasons[].people[].seen_mj`, `.stale` | What they stood for when seen, and those whose cell bears nothing at this season's last noon | megajoules; count |
| `tracts.seasons[].people[].tribe_share_permille`, `.sure_permille`, `.bytes` | As above, this mind's | per mille; per mille; bytes |

## The belonging by the effort seen (`belonging`)

`belonging`, after `lack` (D80, 26 December 2026, in shadow: read by no choice; the block changes nothing in the run). What each mind holds of whose the things are, by the effort it put into them and the effort it judged of those it saw lay them, and what it expects of what each one brings.

| Key | What | Unit |
|---|---|---|
| `belonging.unit` | the unit of every effort below | millionths of a day of the body's need |
| `belonging.layings.own` | layings by a living body, its own effort poured into the thing | count |
| `belonging.layings.seen_sized`, `.seen_unknown` | layings seen by another mind awake in sight: judged by the seer's own lived yield of that food, or of a thing it never gathered itself (the name kept, no size) | count, one a seer |
| `belonging.brought.served`, `.unserved` | the things a mind saw another bring, closed: they served it (it ate of them, was warmed by them) or were gone or forgotten unserved | count |
| `belonging.end.laid`, `.named` | **the world's truth**: the things lying at the run's end that a hand laid, and those of them some living mind holds a name for (the rest are « someone's ») | count |
| `belonging.heaps.of_many_hands`, `.layings_onto_another_s` | **the world's truth** (D80 amended 27 December 2026: a heap takes what any hand lays on it): the heaps of food two hands or more laid into, over the run; the layings that joined a heap another hand had fed | count |
| `belonging.layings_near_another_s.food_layings`, `.same_tile`, `.within_1`, `.within_3` | **the world's truth**: every laying of food by a body; those with a heap of the same food another hand fed lying on the very tile (the heap it joined, if so), within one tile, within three (each counted in the wider ones too) | count |
| `belonging.bites_off_partner_fed.bites`, `.grams`, `.of_a_heap_it_fed_too` | **the world's truth**: the bites a body ate off a lying heap its partner laid into (the other of its latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, `bites_off_spouse_fed`, the written spouse), their grams, and those of them off a heap it laid into too | count, grams, count |
| `belonging.rows[].day`, `.body`, `.partner` | at each dawn, one row for each living body with a living partner (as above; before, `.spouse`): the journée beginning, the body, its partner | ids |
| `belonging.rows[].near` | **the world's truth**: the living bodies within 30 tiles of it at that dawn | ids |
| `belonging.rows[].things[].kind`, `.mine`, `.others` | each thing its mind holds: the thing's material, or `fire` for what burns on a tile; its own effort in it; `[who, effort]` for each other it saw put effort into it, `null` when it cannot judge the size | |
| `belonging.rows[].expects` | `[who, chance]` for each one of whose things it lived something: the chance it expects the next thing that one brings to serve it | per mille |

## The heap measured (`heap`)

`heap`, after `tracts` (the model « possession et valeur », lot 1, 25 December 2026; D78): one measuring tool, five readings. It reads the world's truth and gives nothing to a mind; the block changes nothing in the run. A heap several laid into is mixed: what leaves it leaves each layer's share in proportion. The seasons are numbered from 0 at the run's start; a run ending inside a season reads it as it stands.

| Key | What | Unit |
|---|---|---|
| `heap.note` | The units, in a line | text |
| `heap.total.layings`, `.laid_kj` | The whole run: the layings of food where its layer sleeps, and what they held; what is taken up from a heap and laid again is no new laying | count; kilojoules |
| `heap.total.eaten_kj`, `.rotted_kj`, `.gone_otherwise_kj` | Of it, eaten (off the heap, or from the arms that took it up), rotted, and gone by the world's own | kilojoules |
| `heap.total.eaten_by_kj.*` | The eaten, by who ate against who laid: `layer` (the one who laid it), `fed_by_layer` (one the layer's hand gave to lately, `sim::brain::dependence`), `same_camp` (one of the layer's campement), `other`, `layer_dead` | kilojoules |
| `heap.total.eaten_by_others_seen_kj.*` | The eaten by any but the layer, by what the eater had seen: `remembers_seeing` (it remembers seeing another lay into this heap, the provisional rule's memory), `saw_once` (it did, and no longer remembers), `never_saw` | kilojoules |
| `heap.total.eaten_detail_kj.*.*` | The same, each class of eater by what it had seen | kilojoules |
| `heap.total.taken_up_kj` | Taken up from a heap into arms (followed there: eaten, it is counted eaten) | kilojoules |
| `heap.total.taken_up_by_kj.*` | The same, by who took against who laid (the classes of `eaten_by_kj`) | kilojoules |
| `heap.by_tribe[].tribe` | The tribe of the layer | 0 or 1 |
| `heap.by_tribe[].layings`, `.laid_kj` | By the layer's tribe: the layings of food where its layer sleeps, and what they held; what is taken up from a heap and laid again is no new laying | count; kilojoules |
| `heap.by_tribe[].eaten_kj`, `.rotted_kj`, `.gone_otherwise_kj` | Of it, eaten (off the heap, or from the arms that took it up), rotted, and gone by the world's own | kilojoules |
| `heap.by_tribe[].eaten_by_kj.*` | The eaten, by who ate against who laid: `layer` (the one who laid it), `fed_by_layer` (one the layer's hand gave to lately, `sim::brain::dependence`), `same_camp` (one of the layer's campement), `other`, `layer_dead` | kilojoules |
| `heap.by_tribe[].eaten_by_others_seen_kj.*` | The eaten by any but the layer, by what the eater had seen: `remembers_seeing` (it remembers seeing another lay into this heap, the provisional rule's memory), `saw_once` (it did, and no longer remembers), `never_saw` | kilojoules |
| `heap.by_tribe[].eaten_detail_kj.*.*` | The same, each class of eater by what it had seen | kilojoules |
| `heap.by_tribe[].taken_up_kj` | Taken up from a heap into arms (followed there: eaten, it is counted eaten) | kilojoules |
| `heap.by_tribe[].taken_up_by_kj.*` | The same, by who took against who laid (the classes of `eaten_by_kj`) | kilojoules |
| `heap.by_season_and_tribe[].season`, `.tribe` | The season of the event and the tribe of the layer | number; 0 or 1 |
| `heap.by_season_and_tribe[].layings`, `.laid_kj` | By season and tribe: the layings of food where its layer sleeps, and what they held; what is taken up from a heap and laid again is no new laying | count; kilojoules |
| `heap.by_season_and_tribe[].eaten_kj`, `.rotted_kj`, `.gone_otherwise_kj` | Of it, eaten (off the heap, or from the arms that took it up), rotted, and gone by the world's own | kilojoules |
| `heap.by_season_and_tribe[].eaten_by_kj.*` | The eaten, by who ate against who laid: `layer` (the one who laid it), `fed_by_layer` (one the layer's hand gave to lately, `sim::brain::dependence`), `same_camp` (one of the layer's campement), `other`, `layer_dead` | kilojoules |
| `heap.by_season_and_tribe[].eaten_by_others_seen_kj.*` | The eaten by any but the layer, by what the eater had seen: `remembers_seeing` (it remembers seeing another lay into this heap, the provisional rule's memory), `saw_once` (it did, and no longer remembers), `never_saw` | kilojoules |
| `heap.by_season_and_tribe[].eaten_detail_kj.*.*` | The same, each class of eater by what it had seen | kilojoules |
| `heap.by_season_and_tribe[].taken_up_kj` | Taken up from a heap into arms (followed there: eaten, it is counted eaten) | kilojoules |
| `heap.by_season_and_tribe[].taken_up_by_kj.*` | The same, by who took against who laid (the classes of `eaten_by_kj`) | kilojoules |
| `heap.left_found_again[].season`, `.day`, `.grown`, `.with_a_finding` | « What I left, I find again », in shadow (`sim::brain::heap`), at each season's end: the grown living read, and those with a finding kept | number; journées; counts |
| `heap.left_found_again[].found_share_permille.tenth`, `.median`, `.ninth` | Over those: the share found again, the mean of what each keeps (its last eight findings at most) | per mille |
| `heap.left_found_again[].found_share_permille.under_250`, `.250_to_500`, `.500_to_750`, `.750_to_900`, `.900_to_1000`, `.whole` | The same share, the grown by band | counts |
| `heap.left_found_again[].findings_since_birth_of_the_living.whole`, `.less`, `.gone` | The findings of the living since their birth: found as remembered, found less, gone | counts |
| `heap.left_found_again[].persons[].id`, `.name`, `.tribe` | Each grown mind | id; text; 0 or 1 |
| `heap.left_found_again[].persons[].gaps_permille` | Its lived gaps one a thing found again (lot 1's grain), the share missing at each of its last, the newest last. Since the lot 2's step in shadow (25 December 2026) the expectation's holder keeps one gap a return instead (`return_gaps_permille`) | per mille |
| `heap.left_found_again[].persons[].found_share_permille`, `.worst_gap_permille` | Its mean share found again, and its worst gap; none with no finding | per mille |
| `heap.left_found_again[].persons[].found_whole`, `.found_less`, `.found_gone` | Its findings since its birth | counts |
| `heap.left_found_again[].persons[].will` | Its will, what picks its usual within its lived gaps (0 the cautious: the worst; 100 the bold: the middle). Since 25 December 2026 (the lot 2's step in shadow), as every row below | 0 to 100 |
| `heap.left_found_again[].persons[].return_gaps_permille`, `.return_gaps_where_it_sleeps_permille`, `.return_gaps_elsewhere_permille` | Its last returns, one a look of its hands at which things it left came back into their sight: the share missing by quantity (the grams it remembered against the grams there) of all that came back, of what was laid to stay where it sleeps, and of the rest | per mille |
| `heap.left_found_again[].persons[].returns` | Its returns since its birth: whole, less, gone | counts |
| `heap.left_found_again[].persons[].hope_a_things_by_the_usual_permille`, `.hope_b_things_mean_permille`, `.hope_c_returns_by_the_usual_permille`, `.hope_c_where_it_sleeps_permille`, `.hope_c_elsewhere_permille` | What it would expect to find again of what it leaves, read by no choice: by the law's reader of a usual on its gaps a thing (A), by their mean (B), by the law's reader on its returns (C), and C on the returns where it sleeps and elsewhere; none lived, none | per mille |
| `heap.left_found_again[].persons[].counted_gaps_permille`, `.hope_counted_by_the_usual_permille` | The far moments it held with food counted as laid for them, come or let go: the share missing then of the most it had counted for each, the newest last; and the hope of it by the law's reader | per mille |
| `heap.left_found_again[].persons[].moments_lived`, `.moments_held_counted`, `.moments_held_most_kj` | Such moments lived since its birth; those it holds now with something counted, and the most counted for one of them | counts; kilojoules |
| `heap.left_found_again[].persons[].outcomes_day_counted_there_came_since_thing` | Its last such moments: the journée, the most it had counted, what it counted as laid and still good then, whether the moment's thing came (else it was let go), the journée it first counted something for it, and the thing (who noted it, its number there) | journée; kilojoules; kilojoules; yes or no; journée; text; number |
| `heap.heaps_seen.by_season[].season`, `.body_days_remembering_food_laid`, `.body_days_seeing_some_missing` | What the grown see their heaps lose (a display): the journées of a grown body that woke remembering food it laid, and those on which its hands' looks saw some missing, its own eating apart | number; counts |
| `heap.heaps_seen.by_season[].share_missing_permille.median`, `.three_quarters`, `.ninth` | Over those journées: what it saw missing in the journée against what it remembered at dawn | per mille |
| `heap.heaps_seen.by_season[].remembered_at_dawn_kj`, `.seen_missing_kj` | The same, summed | kilojoules |
| `heap.heaps_seen.persons[].id`, `.name`, `.tribe` | Each grown body | id; text; 0 or 1 |
| `heap.heaps_seen.persons[].days_day_remembered_kj_seen_missing_kj` | Its journées: the food it remembered laid at dawn, and what it saw missing of it until the next dawn | journée; kilojoules; kilojoules |
| `heap.carried[].season`, `.most_g` | What the grown carry, by season; the most one carried at a dawn or a dusk | number; grams |
| `heap.carried[].at_dawn.grown`, `.loose_food_in_arms_g`, `.food_in_a_hollow_g`, `.whole_things_g`, `.over_10_kg` | Summed over the season's dawns: the grown counted, their grams by class, and those carrying over ten kilograms (a baby on the back is no load of the world's yet) | counts; grams |
| `heap.carried[].at_dusk.grown`, `.loose_food_in_arms_g`, `.food_in_a_hollow_g`, `.whole_things_g`, `.over_10_kg` | The same at the dusks | counts; grams |
| `heap.carried[].still_minutes_by_kg.*` | The grown's minutes awake and not walking, by the kilograms carried: `0`, `0-5`, `5-10`, `10-15`, `15-20`, `20+` | game minutes |
| `heap.carried[].walking_minutes_by_kg.*` | Their minutes walking, by the same bands | game minutes |
| `heap.load_weighed[].season`, `.weighings`, `.carrying` | What the weighing would have counted with the true load: the weighings that chose a list, and those made by a body carrying something | number; counts |
| `heap.load_weighed[].winner_as_counted_millionths`, `.winner_under_its_load_millionths` | Over those carrying: their winning lists as counted (every walk at load zero), and read again with the walks under the body's load | millionths of a day of need |
| `heap.load_weighed[].another_list_wins_under_its_load` | Those whose winner another list beats under the load (counted; no choice changed) | count |
| `heap.load_weighed[].an_owner_s_loss_weighed`, `.an_owner_s_loss_decided` | D82 (27 December 2026): the weighings where the loss of those the head believes a thing of weighed against a list (law 3 of the belonging, a meal of food it saw another lay), and those of them it decided: without it another list won | counts |
| `heap.hours_by_food_the_partner_laid.awake_remembering`, `.within_a_voice`, `.and_hungry` | Read once an hour for each body awake that has a partner (the other of its latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, `heap.married_hours_by_food_the_spouse_laid`, the written spouse): it remembers food it saw its partner lay, still lying; of those hours, within a voice's reach of it (`trials.imitate_tiles`); of those, feeling hunger | hours |
| `heap.hours_by_food_the_partner_laid.hungry_by_cause.*` | The `and_hungry` hours by the first cause that holds, each hour a line of `NAME.hungry-hours.jsonl` (below, « Beside the data: the hungry hours », where the causes are listed) | hours |
| `heap.layers[].id`, `.name`, `.tribe` | The twelve who laid the most | id; text; 0 or 1 |
| `heap.layers[].layings`, `.laid_kj` | This layer's heaps over the run: the layings of food where its layer sleeps, and what they held; what is taken up from a heap and laid again is no new laying | count; kilojoules |
| `heap.layers[].eaten_kj`, `.rotted_kj`, `.gone_otherwise_kj` | Of it, eaten (off the heap, or from the arms that took it up), rotted, and gone by the world's own | kilojoules |
| `heap.layers[].eaten_by_kj.*` | The eaten, by who ate against who laid: `layer` (the one who laid it), `fed_by_layer` (one the layer's hand gave to lately, `sim::brain::dependence`), `same_camp` (one of the layer's campement), `other`, `layer_dead` | kilojoules |
| `heap.layers[].eaten_by_others_seen_kj.*` | The eaten by any but the layer, by what the eater had seen: `remembers_seeing` (it remembers seeing another lay into this heap, the provisional rule's memory), `saw_once` (it did, and no longer remembers), `never_saw` | kilojoules |
| `heap.layers[].eaten_detail_kj.*.*` | The same, each class of eater by what it had seen | kilojoules |
| `heap.layers[].taken_up_kj` | Taken up from a heap into arms (followed there: eaten, it is counted eaten) | kilojoules |
| `heap.layers[].taken_up_by_kj.*` | The same, by who took against who laid (the classes of `eaten_by_kj`) | kilojoules |
| `heap.layers[].by_whom_kj[].what`, `.who`, `.name`, `.kj` | Who ate (`eaten`) or took up (`taken_up`) of its heaps | text; id; text; kilojoules |
| `heap.story.id`, `.name` | The one who laid the most | id; text |
| `heap.story.lines` | Its heaps line by line: journée, first minute after dawn, `laid` / `eaten` / `taken_up` / `rotted_or_gone`, who (id, name), kilojoules that journée | rows |
| `heap.total.whose.bites`, `.eaten_kj` | The whole run: whose a heap was believed and what « take » would have weighed (the model « whose a thing is », lot 1, 25 December 2026; D78 amended), of every bite eaten off a lying heap another laid (what is eaten from the arms that took it up is not weighed; in shadow, no choice reads the belief): those bites (one a layer's share of a bite), and what they held | count; kilojoules |
| `heap.total.whose.believed_by_door_kj.*.*` | By the door of the eater's belief: `own_too` (its hands remember laying into it), `seen_laid` (it saw it laid and remembers), `by_the_sleeper` (it saw one sleep there, or sleeps there itself), `someone_s_unknown` (laid by a hand where it knows no sleeper), `nobody_s`; each by the belief against who truly laid it: `right` (the layer is among those it believed it of), `wrong`, `names_nobody` | kilojoules |
| `heap.total.whose.believed_its_own_too_kj` | Of them, those it believed its own too (it sleeps there itself, or laid into it) | kilojoules |
| `heap.total.whose.take_would_have_weighed_kj.*` | What « take » would have weighed: `holds_no_far_moment` (the eater holds no far moment: the heap would leave nothing to any), `heap_exceeds` (the bite takes nothing from what the heap would leave to its own far moments in the owner's place), `heap_short_take_wins` (it takes something, and its gain outweighs the owner's loss at its tie), `heap_short_take_loses` | kilojoules |
| `heap.total.whose.take_would_have_weighed_detail_kj.*.*.*` | The same, by what the eater is to the layer (`household`: the same home; `same_camp`; `other_camp`; `layer_dead`), then by its tie with those it believed the heap of (`a_tie`; `no_tie`: none, or it names nobody) | kilojoules |
| `heap.total.whose.take_loses_at_its_strongest_tie_kj` | Those that would have lost with the whole loss at the strongest of its ties (a heap believed of several is counted lost in equal shares, each at its tie) | kilojoules |
| `heap.by_tribe[].whose.bites`, `.eaten_kj` | By the layer's tribe: the bites eaten off a lying heap another laid, and what they held | count; kilojoules |
| `heap.by_tribe[].whose.believed_by_door_kj.*.*` | By the door of the eater's belief, each against who truly laid it | kilojoules |
| `heap.by_tribe[].whose.believed_its_own_too_kj` | Of them, those it believed its own too (it sleeps there itself, or laid into it) | kilojoules |
| `heap.by_tribe[].whose.take_would_have_weighed_kj.*` | What « take » would have weighed, by verdict | kilojoules |
| `heap.by_tribe[].whose.take_would_have_weighed_detail_kj.*.*.*` | The same, by what the eater is to the layer, then by its tie | kilojoules |
| `heap.by_tribe[].whose.take_loses_at_its_strongest_tie_kj` | Those that would have lost with the whole loss at the strongest of its ties | kilojoules |
| `heap.by_season_and_tribe[].whose.bites`, `.eaten_kj` | By season and the layer's tribe: the bites eaten off a lying heap another laid, and what they held | count; kilojoules |
| `heap.by_season_and_tribe[].whose.believed_by_door_kj.*.*` | By the door of the eater's belief, each against who truly laid it | kilojoules |
| `heap.by_season_and_tribe[].whose.believed_its_own_too_kj` | Of them, those it believed its own too (it sleeps there itself, or laid into it) | kilojoules |
| `heap.by_season_and_tribe[].whose.take_would_have_weighed_kj.*` | What « take » would have weighed, by verdict | kilojoules |
| `heap.by_season_and_tribe[].whose.take_would_have_weighed_detail_kj.*.*.*` | The same, by what the eater is to the layer, then by its tie | kilojoules |
| `heap.by_season_and_tribe[].whose.take_loses_at_its_strongest_tie_kj` | Those that would have lost with the whole loss at the strongest of its ties | kilojoules |
| `heap.layers[].whose.bites`, `.eaten_kj` | Each of the twelve layers: the bites eaten off a lying heap another laid, and what they held | count; kilojoules |
| `heap.layers[].whose.believed_by_door_kj.*.*` | By the door of the eater's belief, each against who truly laid it | kilojoules |
| `heap.layers[].whose.believed_its_own_too_kj` | Of them, those it believed its own too (it sleeps there itself, or laid into it) | kilojoules |
| `heap.layers[].whose.take_would_have_weighed_kj.*` | What « take » would have weighed, by verdict | kilojoules |
| `heap.layers[].whose.take_would_have_weighed_detail_kj.*.*.*` | The same, by what the eater is to the layer, then by its tie | kilojoules |
| `heap.layers[].whose.take_loses_at_its_strongest_tie_kj` | Those that would have lost with the whole loss at the strongest of its ties | kilojoules |
| `heap.meals_off_another_s_heap.note` | What a meal is here, in a line | text |
| `heap.meals_off_another_s_heap.by_season[].season`, `.meals`, `.kj` | By season: the meals (the bites of one eater at one lying heap another laid, less than an hour apart), and what they held | number; count; kilojoules |
| `heap.meals_off_another_s_heap.by_season[].would_lose`, `.would_lose_kj` | Of them, those that would have lost the weighing (half or more of their kilojoules in bites whose take would have lost), and what they held | count; kilojoules |
| `heap.meals_off_another_s_heap.would_have_lost_the_most[].season`, `.day`, `.minute` | The forty meals that would have lost the most: when (the minute after dawn) | numbers |
| `heap.meals_off_another_s_heap.would_have_lost_the_most[].eater`, `.eater_name`, `.layer`, `.layer_name`, `.eater_is` | Who ate, who truly laid, and what the eater is to the layer (`household`, `same_camp`, `other_camp`, `layer_dead`) | id; text |
| `heap.meals_off_another_s_heap.would_have_lost_the_most[].kj`, `.lost_kj` | What it ate of another's laying, and of it in bites whose take would have lost | kilojoules |
| `heap.meals_off_another_s_heap.would_have_lost_the_most[].gain_millionths`, `.against_millionths` | Its gain and what weighed against, summed over its bites | millionths of the eater's day of need |
| `heap.meals_off_another_s_heap.would_have_lost_the_most[].bite.*` | Its first bite that would have lost: `door`, `believed_of` (names), `believed_its_own_too`, `far_moments_held`, `heap_believed_kj`, `gain_millionths`, `loss_millionths` (before the loss law and the tie), `tie_permille`, `against_millionths`, `against_at_strongest_tie_millionths` | object |

## The circles

`circles`, near the end of the file, before `couples_lived` and `trust` (lot 0 of the groups held in minds, 12
December 2026; the projection audit `lot-5/demenagements/audit-projection`, § 8, the project
lead: « je suis d'accord avec absolument tout »): each mind's own (lot D2's circle,
`sim::brain::Brains::circles_held`) at each season's end, as the mind keeps them: its kin first,
then the heaviest, at most twice `moving.circle_size` others. A reading of the minds, the run the
same to the bit.

| Key | Meaning | Unit |
|---|---|---|
| `circles[]` | One a season's end, the first season's first, one a line | list of objects |
| `circles[].day` | Journées elapsed by then | journées |
| `circles[].minds[]` | Each mind, by id: `[body, own]` | list of pairs |
| `circles[].minds[][1][]` | Each of its own, `[who, count, kin, tie, refuge]` (food per mouth and belonging, 12 December 2026: `count` in thousandths of an hour awake within earshot, an hour among more than four shared, a night near its waking hour; `tie` what it fills alone of the mind's needs a journée, `Mind::tie_of`; `refuge` the refuge it is to the mind, per mille, read since 29 December 2026 from the good the mind holds of it on its page, `Mind::refuge`; before, the acts of help seen from it, in thousandths): whom; the life shared in points, about hours (nights near, walks, the evening talk heard); since the « nothing read from a register » lot (12 December 2026) faded only at the dawns spent apart, never for kin; 1 for kin the mind knows by what it lived (its wedding, a birth lived or seen, being told at the talk; spouse, parent, child, brother or sister), else 0; since lot 1 of the groups held in minds (12 December 2026), what the notebook weighs it a journée (`Mind::tie_of`: the learnt tie, the care for its child and the attachment to its figure by the curve) | list of quintuples; the tie in per mille of a day of need |

## The moves traced

`move_read_switches` and `move_reads`, before `circles` (the study of moving camp, lot 0, 25
December 2026: `content/ai-reserve/review/plan/cerveau/demenagement-etude-2026-12-25.md`, § A5;
D56 amended): each weighing of a move as the brain tells it when asked
(`sim::brain::Brains::trace_moves`, `sim::brain::moved`), its nightfall's thought and each hand at
a fire as it stood in the last round, with which reading of « home » and of « there » it used and
its balance under each shadow reading. A measure the brain reads none of; the run the same to the
bit. All values in per mille of a day of need unless said.

| Key | Meaning | Unit |
|---|---|---|
| `move_read_switches[]` | The names of the twelve balances of `move_reads[].shadow`, in order: `main` the weighing's own; `a` one measure (a place it has a note of read by that note wherever it stands, home and elsewhere alike); `b1` a mouth's food counts up to a day of its need, `b2` up to what its body can still take a journée (`takes_a_day`), the walk to the groves that feed it still counted; `c` the belief at its mean instead of its draw; joined by `+` | list of strings |
| `move_reads[]` | One a weighing, in order, one a line | list of objects |
| `move_reads[].day`, `.body`, `.age_milli`, `.partner` | The day, who weighed, its age in thousandths of a year, its partner (the other of its latest observed pair, `couples_observed`; lot 9 step 2, 30 December 2026: before, the world's written spouse) then | day from 1; id; thousandths; id or null |
| `move_reads[].caller`, `.home[]`, `.to[]` | Who told the place (itself for its own thought or proposal), its home, the place weighed | id; tile; tile |
| `move_reads[].thought`, `.alone`, `.joined` | Its nightfall's thought of a move (else a hand at a fire); weighed alone at no fire; its hand up for the place at the end (a thought: worth proposing) | booleans |
| `move_reads[].balance` | Its balance over its stay, the weighing's own | per mille |
| `move_reads[].home_read` | Which reading of its home's food the weighing used: `notes_now` its own notes of this season, `heard` what a mouth got there lately as heard at its fire, `notes_other_season`, `nothing` (a full day) | string |
| `move_reads[].there_read` | The same for the place: `notes_now`, `notes_other_season`, `tale`, `notes_and_tale`, `unknown_as_home` (nothing known of its food: weighed as home's) | string |
| `move_reads[].here.raw`, `.heads`, `.young`, `.missing_permille`, `.share` | Home as read: the figure (what one gathers there a journée; what a mouth got, when heard; null unknown), the mouths counted there, those too young to gather, the share of the land around seen bare, what a mouth gets as the weighing counted it | per mille; counts; per mille |
| `move_reads[].there.raw`, `.heads`, `.young`, `.missing_permille`, `.share` | The same for the place weighed | as above |
| `move_reads[].rest`, `.food`, `.urgency`, `.ties` | A journée: what the place gives beside its food over home (its water); the food term (the mouth's share there less at home, and its children's eating with it at its care; since 30 December 2026 no longer raised by its urgency); its urgency (thinness and fever: a measure, read by its doubt of a tale alone); its ties | per mille |
| `move_reads[].held`, `.drawn` | The chance its belief of the place holds, and the share its draw read | per mille |
| `move_reads[].stay`, `.attach` | The journées it expects to stay, discounted; the place lived, there less here, a journée | thousandths of a journée; per mille |
| `move_reads[].once`, `.cost`, `.left` | What counts once, going against staying; of it the walk and settling; of it what it leaves of its own, weighed | per mille |
| `move_reads[].fat_percent`, `.takes_a_day` | Its fat left as it feels it; what its body can still take a journée (a day of need and the fat it lacks, within what its gut passes: `b2`'s bound) | per cent; per mille |
| `move_reads[].unbound[]` | What a mouth would get with no bound, by the weighing's own reading: there, at home | per mille |
| `move_reads[].unknown`, `.reread[]` | Under `a`: a side with neither note nor tale, left as weighed; whether home's reading and the place's changed | booleans |
| `move_reads[].shadow[]` | Its balance under each of `move_read_switches`, at first order (the hands as they stood) | per mille |
| `place_reads[]` | The names of the four balances of `move_reads[].place.balance` (the place read one way, lot 1 step 1, 25 December 2026, `sim::brain::dwell`; in shadow): what a journée asks of food, `r5` a day of need for each mouth (the food cap, provisional) or `body` what its body takes a journée; a need unknown from a point, `a` nothing counted or `b` what the places it lived at give on average by the same reading | names |
| `move_reads[].place.spots` | The places of its notebook that answer a gathering at this weighing, and those among them whose grove holds a floor longer than a visit (the reading prices each answer as the daily weighing does, floors included: lot 1 step 2, piece A, 25 December 2026, `sim::brain::asks::floored`; in shadow) | counts |
| `move_reads[].place.before` | What the weigher really did (a measure, 25 December 2026; nothing reads it): the journée before's minutes gathering, minutes walking (every walk, at its own clock of distance), food eaten and food gathered in per mille of a day of its need (the gathered `-1` when it kept no such day), then this journée's minutes gathering and walking so far | minutes, per mille |
| `move_reads[].place.balance[]`, `.home[]`, `.to[]` | Under each of `place_reads`: the weighing's balance, at first order; what a journée lived from its home brings (each need's worth served less its cost); the same from the place weighed | per mille |
| `move_reads[].place.lived` | The places it lived at, which `b` averages over | count |
| `move_reads[].place.r5[]`, `.body[]` | The needs read, one for each objective of the daily weighing answered at a spot its memory keeps (today `drink` and `eat`): `kind`; `worth` answered whole; `home` and `to`, each `served` (per mille), `cost` (per mille of a day of need a journée), `minutes` a journée, `known` (a spot it knows answers it for less than it is worth); `prior_home`, `prior_to` (what its lived places give of it on average, served and cost, by the mouths of each side; null: none answers it); `tale` (unknown from the place by its memory, what a mouth gets by the tale's figure; else null); `tracts[]` (unknown by its notebook from its home, from the place, and the tracts would make it known: a count) | as said |

## The return measured (`gather_ends`)

`gather_end_columns` and `gather_ends`, after `move_reads` (the return measured, 26 December 2026:
`content/ai-reserve/review/plan/cerveau/retour-au-lieu-de-la-veille-2026-12-26.md`): one row for
each gathering at a place as it ends, read by `tools/retour/retour.py`. A gathering at a place
runs from a body's first pick of food there to its last before it steps out of the place (the
square of `thought.place_tiles` its first plant stands in and half a side around, where the brain
holds a body to stand at a place), lies down to sleep, or dies; one still going at the run's end
ends there. A measure the brain reads none of; the run the same to the bit.

| Key | Meaning | Unit |
|---|---|---|
| `gather_end_columns` | The names of a row's values, in order | names |
| `gather_ends[]` | One row a gathering, one a line, in the order they ended: `body` (id); `day` and `tick` (the journée of its last pick's end, from 1, and the tick from that journée's dawn, as in the walks file); `ticks` (from its first pick's start to its last pick's end); `x`, `y` (the tile where the plants it picked stand, weighted by what each gave); `kind` (the material it gathered most of; null: nothing); `kj` (the food gathered, by the content's energy); `hand_min` (game minutes its hands picked); `picks` (the picks that gave something); `held_plants`, `held_holding`, `held_best_kj` (what its own mind holds, as it quits, of the squares it picked in: the trees and plants bearing food it saw there, how many held food at its last look, what an hour of the fullest gave then; the belief, not the world's truth, and the brain keeps no sum in kilojoules; null: its mind holds no place there); `held_closed` (`searched` or `mates` when its mind holds the place out of its choices, else null); `world_kj`, `world_holding` (the world's fact, not the mind's: the food on the plants of those squares then, and the plants holding some); `corner_end` (why its last corner's run there ended, one of `gathering_measure.corners.ends`' names; null: none ended); `work_end` (how its last pick ended: `bare`, `full`, `interrupted`); `next` (what took it away: `walk:WHY:MEANS` the order to walk given after its last pick, as the walks file names it, `sleep:WHY`, `died`, `end`; null: it stepped out with no new order) | rows |

## The couples as they live

`couples_lived`, after `circles` and before `trust` (the appreciation's lot 1, 24 December 2026:
the measuring tool; the study `plan/cerveau/appreciation-etude-globale-2026-12-24`, § 3 « Ce
qu'est alors être un couple » and § 7; the project lead: « Je suis pour ce chantier »). Each
night, where each grown body (sixteen and more, the nights' own measure, `night_classes`) lay
last, and for each pair of them how near; at each season's end, each mind's figure and its own
by the rank of their ties, to read beside `circles` where each of a couple stands on the
other's page. Written by `vivarium/src/couples.rs` from the nights probe's lays; a measure, no
rule reads it and the run is the same to the bit. The partners (the observed pairs,
`couples_observed`) are marked, never used to choose what is counted.

| Key | Meaning | Unit |
|---|---|---|
| `couples_lived.tiles.side` | A night's nearness, the nearest scale: lying side by side (`place.bond_felt_tiles`) | tiles, straight distance |
| `couples_lived.tiles.near` | Near: the night that counts on a page (`moving.circle_near_tiles`) | tiles |
| `couples_lived.tiles.voice` | Within voice (`trials.imitate_tiles`) | tiles |
| `couples_lived.days[]` | The journées elapsed at each counted night's dawn (the journée that night closes), in order: the index of every letter below | journées |
| `couples_lived.bodies[]` | Each grown body, `[id, nights]`: one letter a night of `days`, by its last lay: `c` in its own campement (by the chain, `camps.chain_tiles`, D64), `o` in another's, `x` beyond every campement, `-` never lain down, `_` not in the measure that night (not grown yet, dead) | list of pairs |
| `couples_lived.pairs[]` | Each pair of grown bodies ever partners or ever lain within voice, `[a, b, nights]`, the lower id first: one letter a night of `days`, the nearest scale that holds between their last lays: `s` side by side, `n` near, `v` within voice, `h` in one campement by the chain, `a` apart, `z` one of them never lay down, `_` one of them not in the measure. **Upper case when one is the other's partner that night** (the other of its latest observed pair, this dawn's included, `couples_observed`; lot 9 step 2, 30 December 2026: before, when the world wrote them spouses). The pairs never partners and never within voice are left out | list of triples |
| `couples_lived.standings[]` | One a season's end, as `circles[]` | list of objects |
| `couples_lived.standings[].day` | Journées elapsed by then; the hours and the refuge of each page are `circles[]`'s at the same `day` | journées |
| `couples_lived.standings[].minds[]` | Each mind, `[body, figure, own]`: the one it turns to (`Mind::attachment`, the greatest refuge; `null` with none) and its own from the heaviest tie (`Mind::ranks`, nobody held dead, as the night's reading does) | list of triples |
| `couples_lived.pages[]` | One a season's end (the appreciation's lot 2, 24 December 2026, in shadow: the pages of `sim::brain`, the good and the harm each mind saw of each person; read by no rule, the run the same to the bit) | list of objects |
| `couples_lived.pages[].day` | Journées elapsed by then | journées |
| `couples_lived.pages[].minds[]` | Each mind holding a page, `[body, loss, of]`: its fear of losing in percent of a gain (`Mind::loss_percent`), and each person's page `[who, good, harm]`, `good` and `harm` one figure a need of `page_needs`. A gain or a loss of a need of its body, priced as its weighing prices it, written when it saw who caused it (through a thing: whoever it saw lay it or take it; through a body within reach: the hand that feeds it, those of its night), split among every cause, the share of a cause not seen written on nobody; faded as the notebook's hours on a dawn apart, kin as anyone. The harm is unweighed: read it times `loss` percent | thousandths of a per mille of a day of the mind's need |
| `couples_lived.page_needs[]` | The needs a page is written in, in order: `hunger` (a meal, `shadow::FoodLaw`), `cold` (the night's cold a fire spares, read once an hour, split among the things burning within its warmth, each alike), `company` (the night's company, D53, split among those present), `own` (food it laid, eaten or taken by another's hand: its kilojoules as days of its need), `desire` (the act for two, D73: the desire it calmed, on the page of the person it was made with), `care` (a little one's need relieved by its hand, at its care, on the page of that little one: D69 amended 30 December 2026) | names |
| `couples_lived.asks[]` | Each time a body turned to another for the act for two and that one had not turned to it (D73, the appreciation's lot 4a, 24 December 2026), `[tick, by, of, felt]`: `felt` the asker's desire then (until 30 December 2026 a fourth figure `wed`, the world's register, stood before `felt`: lot 9 step 6a, the world no longer marries) | ticks, ids, per mille |
| `couples_lived.acts[]` | Each act made to its end, `[tick, a, b, calmed_a, calmed_b, night]`: the desire each body had that the act calmed (0: a body the other does not wake), `night` 1 in the dark hours (until 30 December 2026 a fourth figure `wed` stood before `calmed_a`). An ask with no act after it was not answered, or the act was cut | ticks, ids, per mille, 0/1 |
| `couples_lived.acts_cut_by_sleep[]` | Each act for two cut by the sleep of one of the two, lying (D73, amended 30 December 2026), `[tick, first, second]`: it gave nothing and is not in `acts` | rows |
| `couples_lived.after_dark_act.both_lie_there` | The acts ended in the dark after which, at the next dawn, each of the two lay last on the tile it held at the act's end (D73, amended 30 December 2026) | acts |
| `couples_lived.after_dark_act.one_stays` | Those after which one of the two did | acts |
| `couples_lived.after_dark_act.both_go` | Those after which neither did | acts |
| `couples_lived.page_moves.seen[]` | The door's counter since the start, by need of `page_needs`: the moves written, a person seen as a cause | counts |
| `couples_lived.page_moves.several[]` | Of those, the moves with more than one person seen | counts |
| `couples_lived.page_moves.own[]` | The moves of its own deed alone (what it gathered or laid itself) | counts |
| `couples_lived.page_moves.unseen[]` | The moves with no cause seen: written on nobody | counts |
| `couples_lived.page_moves.unpriced` | The things of its own taken by another's hand that the weighing has no price for (not food) | count |
| `couples_lived.page_moves.given[]` | The good written on pages since the start, by need of `page_needs`, summed | thousandths of a per mille of a day of need |
| `couples_lived.page_moves.taken[]` | The harm written on pages since the start, by need, summed, unweighed by the fear of losing | thousandths of a per mille of a day of need |
| `couples_lived.page_moves.spared` | The things of its own taken by another's hand that left its moments short of nothing: no harm written (the appreciation's lot 6) | count |
| `couples_lived.page_moves.downs[]` | The let-downs written (the appreciation's lot 6): a good counted on of a person and not received, which lowered the good held of it | counts |
| `couples_lived.page_moves.let_down[]` | What the let-downs took off the pages, summed | thousandths of a per mille of a day of need |
| `couples_lived.page_moves.care_other` | The gains of care written on a carer's page of a little one it does not hold its own child (D69 amended 30 December 2026: a meal handed, a journée carried), since the start | count |
| `couples_lived.page_moves.care_other_given` | Those gains, summed | thousandths of a per mille of a day of need |

The tool that reads it is the chantier's one measuring script (`bilan.py`, kept beside the
runs): the written couples' nights by nearness against the other grown pairs not kin, the
nights in a row, each woman of fertile years' nights with no spouse lying near, the two pages
of each written couple (hours, refuge, rank, figure), the partings and reunions read from the
nights, and those with two written spouses.

## The couples as we observe them

`couples_observed`, after `couples_lived` and before `trust` (30 December 2026, a measuring
tool; the decision of 29 December 2026: no « married » box in any head, a couple is what we
observe). An observed couple at a dawn is two grown bodies (sixteen and more, the nights' own
measure, `night_classes`), each the one the other turns to (the figure of
`couples_lived.standings`, `Brains::standings_held`: the greatest refuge of `Mind::attachment`,
nobody held dead, read here at every dawn), whose last lays of the night were in one campement
by the chain (`Campements::fire_by_chain`, `camps.chain_tiles`, D64: the `h` of
`couples_lived.pairs` or nearer at the same fire). Written by `vivarium/src/observed.rs` from
the nights probe's lays; no register is read (the world marries nobody since 30 December 2026,
lot 9 step 6a: `last_dawn_also_written`, `written_last_dawn` and `written_not_observed` left
with it). A measure: no rule and no brain reads it, and the run is the same to the bit.

**A body's partner** (lot 9, step 2, 30 December 2026): the other of its latest observed pair,
none while it was never observed in one. Every measure that means « the two of a couple »
stands on it and no longer on the register: `night_classes.couples`, `place.partners`,
`nights_apart`, `bilan.couples`, `conception.fathers` and `.held`, `belonging`, `heap`'s
hours by the partner's food, the moves' `partner`, `couples_lived.pairs`' upper case, and
`people[].partners` (after the start's own pairs), which the families and the years' tables
read. Two bodies may each hold a different partner (one observed since with another); a pair
is then counted once for each who holds it.

**Two readings, told apart** (30 December 2026, a measuring tool; the run is the same to the
bit). The reading above is the **« mutual refuge »** pairs: it keeps its keys and stays what a
body's partner stands on. A study of a long run showed it both adds and hides (parent and
child, two with no act; pairs with many acts together never counted), so each of its pairs now
says its kind (`kin`, `acts`, `neither`; the kin are read from the world's register, the
vivarium being the observer) and is written on its own line (`pairs[]`). A second reading
stands beside it under `first_act`, the **« mutual first act partner »** pairs: at each dawn,
two living grown bodies (the nights' own measure) neither of whom held more acts for two with
anyone else than with the other over the last 16 journées (one season: a measure's window, no
law of the world), with 2 acts together in that window at least. On a tie a body is in a pair
with each of its equal firsts. `conception.fathers_first_act` is `conception.fathers` against
this second reading.

| Key | Meaning | Unit |
|---|---|---|
| `couples_observed.dawns` | The dawns counted | dawns |
| `couples_observed.pairs_last_dawn` | The pairs observed at the last dawn | pairs |
| `couples_observed.pair_dawns` | The pairs observed, summed over every dawn | pair-dawns |
| `couples_observed.pairs_ever` | The distinct pairs observed at one dawn at least | pairs |
| `couples_observed.median_dawns` | Their median length: the dawns each was observed, in a row or not (the lower of the two middle ones with an even count; 0 with none) | dawns |
| `couples_observed.births` | The births of the run | births |
| `couples_observed.births_of_observed` | Of them, those whose mother and the register's father were an observed pair at the last dawn before the birth | births |
| `couples_observed.kinds_last_dawn.kin`, `.acts`, `.neither` | The « mutual refuge » pairs of the last dawn by kind: `kin` (direct kin by the world's register, `World::direct_kin`: parent, child, sibling, grandparent, grandchild), else `acts` (the two held one act for two together at least in the run, `Event::Embraced`), else `neither` | pairs |
| `couples_observed.kinds_ever.kin`, `.acts`, `.neither` | The same over every pair ever observed (`pairs_ever`) | pairs |
| `couples_observed.pairs[].a`, `.b` | Each « mutual refuge » pair ever observed, one line each: its two ids, the lower first | ids |
| `couples_observed.pairs[].kind` | Its kind: `kin`, `acts` or `neither`, as above | |
| `couples_observed.pairs[].first_dawn`, `.last_dawn`, `.dawns` | The day (from 1) the first dawn it was observed at opened, the same for the last, and the dawns it was observed at, in a row or not | day, day, dawns |
| `couples_observed.pairs[].acts` | The acts for two the two held together in the whole run, observed then or not | acts |
| `couples_observed.pairs[].children` | Their children by the register (one the mother, the other the father): those alive at a dawn of the run or born in it | children |
| `couples_observed.pairs[].nights_one_campement` | The nights of the whole run both were grown and alive at the dawn and their last lays were in one campement by the chain | nights |
| `couples_observed.pairs[].nights_within_2` | Of the nights both lay, those with the last lays within 2 tiles (a measure's reach) | nights |
| `couples_observed.first_act.window_dawns`, `.least_acts` | The second reading's window (the acts ended since the sixteenth dawn before: sixteen journées, one season) and its floor of acts together in it. A measure's window and floor, no law of the world | dawns, acts |
| `couples_observed.first_act.pairs_last_dawn`, `.pair_dawns`, `.pairs_ever`, `.median_dawns` | The same totals as above for the « mutual first act partner » pairs | pairs, pair-dawns, pairs, dawns |
| `couples_observed.first_act.births_of_observed` | Of `births`, those whose mother and the register's father were a « mutual first act partner » pair at the last dawn before the birth | births |
| `couples_observed.first_act.pairs[].a`, `.b`, `.first_dawn`, `.last_dawn`, `.dawns`, `.acts`, `.children`, `.nights_one_campement`, `.nights_within_2` | Each « mutual first act partner » pair ever seen, one line each, as `couples_observed.pairs[]` (no kind: the acts are their reading) | |

## The doubt read from what was lived alike

`doubt_alike`, after `couples_lived` (30 December 2026, `sim::brain::alike`, D66's amendment of
that day). What a head doubts, it believes from its own lived rate over the other things of the
same kind, « as likely as not » (500 per mille) only with nothing lived alike: in force for the
asks of the act for two; counted in shadow, read by no choice, for the places it gathers at.

| Field | Meaning | Unit |
|---|---|---|
| `doubt_alike.asks_by_state_seen[].state`, `.asks`, `.yes` | The asks of the act for two ended, by the state the asked one was seen in when the asker turned to it (one entry a state of `sim::brain::Shown`), and those answered | name, counts |
| `doubt_alike.asks_new`, `asks_new_yes` | The asks of the act for two ended that were made of a person never asked, and those answered | counts |
| `doubt_alike.asks_new_none` | Of `asks_new`, those made by a head with no other ask lived: 500 stays | count |
| `doubt_alike.asks_new_prior_by_10[]` | What it believed at those asks (the head's asks of the other people, answered per mille, each person's count weighing by its occasions now), by steps of 10 per mille, 0 to 1,000 | counts |
| `doubt_alike.asks_known`, `asks_known_yes` | The asks ended made of a person asked before, and those answered | counts |
| `doubt_alike.askers` | At the run's end, the minds holding an act with someone | count |
| `doubt_alike.partner_above_stranger_now`, `partner_above_stranger_half` | Of them, those whose partner of the most acts is believed likelier to answer than a person never asked: as the weighing reads it (both from its other asks), and as the half read it before (against 500) | counts |
| `doubt_alike.food[].kind`, `.looks`, `.bore`, `.held_sum`, `.shadow_sum`, `.new_looks`, `.new_bore`, `.new_prior_sum`, `.new_none` | By kind: `looks` (the places read standing there, once a place and a journée in a row, believed bearing this kind, the read ending bearing or found bare; mates at it or a crop still coming tell neither) and `bore`; `held_sum` (what the weighing believed, its doubt of the place read at a half) and `shadow_sum` (the doubt read from its other places of the kind looked at since it saw the crop come on, bearing over all), per mille, summed over the looks; `new_looks`, `new_bore`, `new_prior_sum`, `new_none`: the same for the places wholly doubted (never gathered at), the shadow's prior alone, and the looks with nothing lived alike | counts, per mille summed |

## Trust counted (`--count-trust`)

`trust`, last in the file and only with `--count-trust` (trust's lot 0, 9 December 2026; the
study `lot-5/confiance`, the project lead: « c'est un oui pour tout »): what each mind holds of
the others at each season's end, read as its decisions read it (`sim::brain::trusted`,
`vivarium/src/trust.rs`), and the run's calls and verifications by outcome. Without the flag
nothing is read and the key is absent; with it, the run is the same to the bit (the reading is
a function of the minds; the credit's jitter is a stateless hash).

| Key | Meaning | Unit |
|---|---|---|
| `trust.seasons[]` | One a season's end, the first season's first | list of objects |
| `trust.seasons[].day` | Journées elapsed by then | journées |
| `trust.seasons[].minds[]` | Each mind, by id | list of objects |
| `trust.seasons[].minds[].body` | Whose mind | integer |
| `trust.seasons[].minds[].held[]` | Each person its trust book keeps (lot 3a, 20 December 2026), by id; never itself | list of objects |
| `trust.seasons[].minds[].held[].who` | Whom | integer |
| `trust.seasons[].minds[].held[].trust` | Its trust in that one (`Mind::trust`): (right − wrong) / (right + wrong + prior) of what it lived of that one's word, faded, the figure's start in; 0 is a stranger | −100 to 100 |
| `trust.seasons[].minds[].held[].credit` | Its credit in that one's word that day, the word's law (`Mind::credit`, lot 3b, 20 December 2026): the book's reading when it checks, the kit's `trust.stranger_percent` when not | 1 to 100 |
| `trust.seasons[].minds[].held[].stranger` | A stranger's credit (the kit's, `trust.stranger_percent`) | 1 to 100 |
| `trust.seasons[].minds[].held[].checked` | Whether it pays the thought of checking that one (`brain::willpower::checks`, lot 3b) | boolean |
| `trust.seasons[].minds[].held[].right` | The evidence: what it lived of that one's word found as told, faded to that day | hundredths of a unit |
| `trust.seasons[].minds[].held[].wrong` | The same, found false (a wrong counts double fresh) | hundredths of a unit |
| `trust.seasons[].minds[].below_stranger` | How many of `held` it credits below a stranger | count |
| `trust.seasons[].minds[].checked` | How many of `held` it checks (lot 3b) | count |
| `trust.seasons[].minds[].spread` | `held`'s credits: `mean`, `sd` (population), `min`, `max`, rounded to whole points; `null` with nobody held | object or `null` |
| `trust.seasons[].minds[].spread.mean`, `.sd`, `.min`, `.max` | | points |
| `trust.calls.off`, `.own`, `.moot`, `.accepted`, `.verify`, `.refused` | The listeners of the run's calls to move (`move_calls[].weighed[]`) by how they took the tale (`doubted`): `verify` went to see | count |
| `trust.verified.*` | The run's verifications (`moving.verified[]`) by what was looked at: `passing`, `call`, `own`, `lived` | object |
| `trust.verified.*.confirmed`, `.refuted` | Found as told, and not | count |

## Beside the data: the walks

`NAME.walks.jsonl`, written beside `NAME.json` (4 December 2026), one JSON object a line. The
first line says how to read the others: `format` (1), `ticks_per_day`, `night_from_percent` (the
content's, spring to winter: the dark begins at that share of the journée, which begins at dawn)
and `codes`, the reasons the points name. Then one line a journée with a point, in order:
`{"day": N, "people": {"id": [tick, x, y, code, tick, x, y, code, …]}}`, a body's points in
order, `tick` counted from the journée's dawn, `x` and `y` the tile, `code` an index into `codes`;
the last line is the dawn the run's last tick begins, where each one stood at the end.
The line through a body's points is its walk: a route is straight from waypoint to waypoint, and a
new walk sets off from where the body stands. A carried infant has no point.

The codes: `dawn` (where it stood at dawn); `walk:WHY:MEANS` (it set off on the walk its brain
ordered: `WHY` the brain's `Why` in snake case, `MEANS` the means its objective took, empty when it
had none); `turn` (a waypoint of its route passed: its way turns); `arrive` (the route's end
reached); `stop` (it stopped short of its route's end); `again` (it walked on toward the same
target after looking again); `skirt` (it walks along an obstacle, seeing no way past); `noway`
(it sees no way and stops); `refused:BLOCKAGE` (an order to walk could not even set off);
`blocked:BLOCKAGE` (it stopped for good short of its target), `BLOCKAGE` one of `water`, `rock`,
`no_way`; `pause:WHY:MEANS` (ordered to stay where it stands: a rest, a stop); `sleep:WHY:MEANS`
(it lies down to sleep). A turn or an arrival on the tile of the point before is not written;
a point of the same tick and tile as the one before replaces it.

## Beside the data: the hungry hours

`NAME.hungry-hours.jsonl`, written beside `NAME.json` (27 December 2026), one JSON object a line:
each hour a body with a partner, awake, showed some hunger (`Condition::hunger_shown`) within a voice
(`trials.imitate_tiles`) of food it remembers seeing its partner lay, still lying; the hours
`heap.hours_by_food_the_partner_laid.and_hungry` counts. A measure read by no choice: it
tells why the body is not eating that food. The thing told is the nearest one still good to eat,
else the nearest.

Each line holds:

- `body`, `tick`, `day`, `hour`: who, the tick, the journée and its hour from dawn (0 to 23) (id; tick; number; number).
- `pressing_hunger`: its pressing hunger (`Condition::pressing_points`) (points).
- `hungry`: `Condition::hungry`: the body's signal that opens a meal; under it no meal is offered (boolean).
- `stomach_full`: `Condition::full`: no meal is offered where it stands (boolean).
- `night`: `World::is_night` (boolean).
- `act`: what its body does: `carried`, `working` (a gathering), `making` (a gesture of its hands), `walking`, `lying`, `pausing`, `idle`, the first that holds (text).
- `ate_minutes_ago`: since its last meal off anything; `null` when it never ate (game minutes).
- `item`, `tiles`: the thing, and how far it lies (the larger of the two gaps) (id; tiles).
- `things_near`: the things of its spouse within the voice (count).
- `spoiled`: the thing has spoiled (`World::is_spoiled`) (boolean).
- `own_heap_too`: its own hands laid on it too (`Brains::laid_heap`): eaten through the hearth meal (boolean).
- `in_food_known`: the thing is among the food its mind holds (`Brains::food_known`), what its hunger's answers read (boolean).
- `weighed_step`, `weighed_first`: the weighing at its last thought (`Brains::last_weighed`): the proposer whose answer won, and what the winner does first (`shadow::Kind`'s name); `null` when that thought weighed nothing. Whether a meal was among the rivals is not told: the list of rivals does not leave the weighing (text or `null`).
- `cause`: the first that holds: `not_hungry_no_meal_offered`; `ate_within_the_hour`; `food_spoiled`; `own_heap_too`; `not_in_the_food_it_knows`; `night_and_farther_than_a_tile` (the rank offers food lying beyond its reach by day only); `stomach_full_at_hand`; then by its last weighing `a_meal_won_the_weighing`, `weighed_and_KIND_won`, `no_weighing_at_its_last_thought` (text).

## Beside the data: a scene of the theatre (`--scene-at`)

With `--scene-at D:H:M --scene-watch A,B` (D74, 24 December 2026) the vivarium writes no report:
it replays the run to that instant, copies it and plays the copy `--scene-minutes` game minutes
(30 by default). The stories are printed; with `--scene-out DIR` each copy's two texts are written,
in French, under `DIR/origine/` (nothing changed) and `DIR/variante-N/` (one `--scene-variant`
each: `food <kJ> near <person>`, `fire near <person>`, `fat <percent> of <person>`):

- `histoire.txt`: the cast (name, age, ties, state in words), the place and the hour, then what
  happens, a sentence a fact, in order. A sentence told again keeps its first line with
  « (N fois, jusqu'à H) ». After a variant's story, its first difference with the scene of origin.
- `trace.txt`: a line a thought of a watched person (`tick`, hour, who, `réveil`: what woke it;
  `marche`: the rank's step; `rang` and `ouverte`: the class the rank took and the one the open
  weighing would; the seven classes' values, `-` where none; `acte` and `pourquoi`; then the
  gauges: `faim`, `soif`, `sommeil`, `froid`, `souffle` in points, `graisse` in percent of its
  reserve, `douleur`), a line « sans pensée depuis H » when a gauge crosses a tenth with no thought
  since, and a line `nouvelle` for every other news of the person.

Both begin with the scene's address (seed, journée, hour, persons, world, content, the sources'
commit) and the **fidelity line**: the copy left as it is against the run going on for the same
minutes, turn by turn; ✅ identical, or ❌ with the first turn and what differs. Nothing else in a
scene's texts is a verdict. Hours and minutes are the body clock's; a journée begins at dawn, so
`59:21:10` is in the night that ends journée 59.

## Beside the data: the lab's series file

The laboratory (D52) keeps a series in `<runs-dir>/<series>/serie.json` (the full layout is in
`tools/lab/README.md`). Its pages read the keys below there; `plan.answer`, `runs[].note` and
`runs[].ref` are optional, written by hand or by the AI session, and an older file without them
opens all the same.

Listed here, not in a table: the keys of the tables above are the data file's own, and a test
of the vivarium walks them.

- `plan.question`: the series' question, at the top of its page (text).
- `plan.answer`: the answer, one or two sentences written when the series ends (24 November
  2026); without it the page says "Réponse : pas encore écrite" (text).
- `runs[].note`: the run's name for a human eye, what makes it differ (`"3 kg · richesse 7,3 ·
  graine 1"`); the page adds the seed when the note does not say it. Without a note, the run is
  named by the settings that differ between the series' runs, and its seed (text).
- `runs[].ref`: the run it is compared with (24 November 2026): `"series/run"`, possibly a run of
  another series, or a run of the same series alone; its cells are coloured against that run's
  (text).

The series' table reads from each run's data: `people` (at the start, births, deaths and those of
hunger, alive at the end), `nights_apart` (the couples together at dawn: `together` over `dawns`),
`positions` with `years[].camp` (the median distance at noon, on the longer axis, of the bodies
to their tribe's camp of that year, else of the year before, in the spring of each year: the
first quarter of `meta.days_per_year`), `home_changes` (counted) and `meta.timing.wall_s`. A run
written before a key shows "—" in its column.

## Not in the file

- The chronicle (on the full page, `--page full`), the map's picture, the families' pages (worked out from `people`:
  mother, father, partners, children), the ages table (worked out from `born_day` and `sex`).
- The camp's median position per day: the vivarium works it out once a year (`years[].camp`), not
  per day; the lab can take it from `positions` (the median of a tribe's bodies at noon). The
  presence grid (`presence`) and the positions (`positions`) are the two things sampled for the
  data alone, once a day at noon: where the living of each tribe were, and each body one by one.
