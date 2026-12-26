extends SceneTree

## Tree kinds whose image is shorter than their size calls for (their
## Midjourney source was too small, 18 November 2026): the walnut, the
## sweet chestnut, and the oak and the alder drawn anew that day (made on
## a square frame), the wild cherry's second image (square too), until
## they are made again bigger.
const SHORT_TREE_IMAGES := ["walnut", "chestnut", "oak", "alder", "wild_cherry"]
## Minimal headless test runner for the client.
##
## Run with: godot --headless --path client -s tests/run_tests.gd
## Exits with a non-zero code if any assertion fails, so CI can gate on it.

var _failures := 0
var _checks := 0
## A folder of this run's own for what the client would keep in the
## player's `user://` (the water detail's cache): the tests never write
## there (the second security audit of 20 November 2026, N5). Removed at
## the end.
var _scratch := ""


func _init() -> void:
	_scratch = OS.get_temp_dir().path_join("soul-invasion-client-tests-%d" % OS.get_process_id())
	DirAccess.make_dir_recursive_absolute(_scratch)
	ChunkView.detail_cache = _scratch.path_join("water_detail_%d.png" % ChunkView.DETAIL_SIDE)
	_test_protocol_round_trip()
	_test_protocol_rejects_garbage()
	_test_protocol_wire_format_matches_server()
	_test_iso_round_trip()
	_test_iso_neighbours_are_distinct()
	_test_main_scene_lets_clicks_reach_the_world()
	_test_chunk_of_matches_the_server()
	_test_time_of_day()
	_test_tooltips()
	_test_ground_art_is_reachable()
	_test_inventory_lines_and_refusals()
	_test_the_year_and_its_seasons()
	_test_drink_is_offered_at_running_water_within_reach()
	_test_brooks_are_lines_on_the_ground()
	_test_trees_stand_on_their_foot()
	_test_the_water_meshes_blur_as_three_boxes()
	_test_the_terrain_grid_holds_bytes()
	_test_the_ground_index_says_what_each_canvas_draws()
	_test_each_ground_canvas_covers_only_its_rows()
	_test_the_ground_pages_render_what_came_in_or_changed()
	_test_currents_decode()
	_test_the_golden_chunk_decodes()
	_test_the_golden_far_view_decodes()
	_test_a_far_view_past_the_servers_size_is_refused_before_it_is_built()
	_test_the_water_detail_cache_is_read_back_from_its_file()
	_test_the_golden_server_messages_are_handled()
	_test_the_golden_client_messages_are_built_the_same()
	_test_a_chunks_fruit_alone_comes_into_its_frame()
	_test_a_tree_shows_its_fruit_as_sprites_at_its_points()
	_test_a_shrub_shows_its_berries_as_sprites_at_its_points()
	_test_the_berries_lie_in_the_flora_atlas_clear_of_the_plants()
	_test_a_flat_chunk_has_no_heights_and_a_chunks_heights_are_kept()
	_test_the_slopes_are_read_over_two_tiles_and_off_until_a_chunk_has_heights()
	_test_the_slopes_worked_out_on_workers_give_the_same_bytes()
	_test_the_turf_set_is_made_off_the_main_thread_from_the_same_images()
	_test_the_slope_overlay_tells_a_summit_and_a_col_from_a_ring()
	_test_the_slope_turf_is_a_family_of_tiles_chosen_per_cell()
	_test_the_tint_dials_turn_the_flat_grass_and_the_slope_turf_and_reset()
	_test_tree_images_are_clean()
	_test_tree_images_import_compressed_with_mipmaps()
	_test_tree_feet_are_whole()
	_test_loading_waits_for_the_valley()
	_test_dev_map_turns_as_the_game()
	_test_perf_overlay_reports()
	_test_plants_are_named_and_coloured()
	_test_trees_sharpness_eases_with_the_zoom()
	_test_the_sway_shader_reads_each_pixel_once()
	_test_the_zoom_steps_through_round_levels_up_to_2_5()
	_test_the_bounds_of_the_chunks_held()
	_test_the_camera_stops_at_the_band()
	_test_the_watcher_sees_the_client_files()
	_test_the_first_connection_is_tried_again_soon()
	_test_the_view_follows_the_body_tile_by_tile()
	_test_the_stable_hash_is_the_servers()
	_test_the_items_mesh_is_built_once_per_change()
	_test_the_redraw_queue_holds_each_chunk_once_and_paces_itself()
	_test_a_redraw_rebuilds_only_when_the_ground_around_changed()
	_test_no_shipped_script_names_a_dev_class()
	_test_the_watchdog_reports_a_stalled_frame()
	_test_trees_are_drawn_only_where_the_view_reaches()
	_test_tall_plants_are_drawn_only_where_the_view_reaches()
	_test_tree_shadows_are_sixteen_sided()
	_test_trees_sort_with_bodies_by_their_foot()
	_test_the_bounds_held_are_kept_as_chunks_come_and_go()
	_test_grounds_built_on_workers_are_laid_nearest_first_within_the_budget()
	_test_grounds_wait_their_turn_and_quitting_waits_for_them()
	_test_the_reach_s_margin_grows_as_the_zoom_pulls_back()
	_test_a_drag_is_smoothed_and_the_view_laid_on_whole_pixels()
	_test_the_fog_uniforms_are_sent_only_when_they_change()
	_test_a_redraw_past_the_cameras_reach_waits_for_the_camera()
	_test_the_chunks_the_camera_reaches_are_found_exactly()
	_test_a_chunk_is_built_when_the_reach_touches_it_and_released_after_the_grace()
	_test_the_depth_behind_the_mouse_is_found_again_only_when_it_may_change()
	_test_the_fog_rings_leave_only_what_is_clear()
	_test_the_fog_rings_are_built_when_the_ground_moves()
	_test_the_far_view_leaves_its_hole_only_under_built_ground()
	_test_the_water_meshes_cover_the_water_once()
	_test_the_water_meshes_join_across_chunks()
	_test_the_water_meshes_measure_the_bank()
	_test_the_water_meshes_merge_the_deep_water()
	_test_a_brooks_current_is_its_tiles_own()
	_test_tree_images_follow_the_stands_that_hold_them()
	_test_tree_images_hold_their_finest_level_only_up_close()
	_test_tree_outlines_hold_every_texel()
	_test_the_frame_cache_keeps_what_left_the_view()
	_test_the_net_knows_when_the_window_came()
	_test_the_net_keeps_the_chunks_of_the_same_world_only()
	_test_a_body_told_at_each_chunk_keeps_walking_its_route()
	_test_a_new_route_told_while_walking_turns_from_where_the_body_is_shown()
	_test_only_the_bodies_the_screen_may_show_are_walked_and_one_coming_in_is_where_it_should_be()
	_test_the_clock_catches_up_with_the_ticks_walks_are_told_at()
	_test_a_blocked_body_is_decoded_and_its_notice_shows_then_fades()
	_test_a_refused_order_says_why_in_a_thought()
	_test_a_thread_keeps_its_last_twenty_and_shows_three_newest_last()
	_test_a_thread_scrolls_back_to_the_oldest_and_down_to_the_newest()
	_test_the_focus_has_older_above_and_newer_below_while_scrolling()
	_test_a_thread_folds_when_left_alone_and_unfolds()
	_test_a_thread_left_alone_longer_leaves_only_the_icon()
	_test_the_icon_reopens_on_the_newest_and_so_does_a_new_bubble()
	_test_a_placed_thought_is_clicked_from_the_history()
	_test_body_thinks_decodes_and_has_its_words()
	_test_the_recentre_button_shows_while_the_camera_does_not_follow()


## Once the main loop runs: the tests that wait for frames, then the end.
func _initialize() -> void:
	await process_frame
	_test_the_tint_keys_step_the_tints_and_backspace_resets()
	_test_the_turf_keys_lay_one_tile_and_turn_the_angle_dial()
	_remove_scratch()
	print("client tests: %d checks, %d failures" % [_checks, _failures])
	quit(1 if _failures > 0 else 0)


## Removes the run's folder and what the tests left in it.
func _remove_scratch() -> void:
	if _scratch.is_empty() or not DirAccess.dir_exists_absolute(_scratch):
		return
	for name in DirAccess.get_files_at(_scratch):
		DirAccess.remove_absolute(_scratch.path_join(name))
	DirAccess.remove_absolute(_scratch)


func _check(condition: bool, what: String) -> void:
	_checks += 1
	if not condition:
		_failures += 1
		push_error("FAIL: " + what)


func _test_protocol_round_trip() -> void:
	var message := Protocol.ping(42)
	var back := Protocol.decode(Protocol.encode(message))
	_check(back.get("type") == "ping", "ping type survives round trip")
	_check(int(back.get("nonce")) == 42, "ping nonce survives round trip")


func _test_protocol_rejects_garbage() -> void:
	_check(Protocol.decode("not json").is_empty(), "garbage decodes to empty")
	_check(Protocol.decode("[1, 2]").is_empty(), "array decodes to empty")
	_check(Protocol.decode("{\"nonce\": 1}").is_empty(), "missing type decodes to empty")


func _test_protocol_wire_format_matches_server() -> void:
	# Must match the `wire_format_is_tagged_snake_case` test in the Rust protocol crate.
	_check(Protocol.encode(Protocol.ping(1)) == "{\"type\":\"ping\",\"nonce\":1}", "ping wire format matches server")
	_check(Protocol.encode(Protocol.move_to(2, 3)) == "{\"type\":\"move_to\",\"x\":2,\"y\":3}", "move_to wire format matches server")
	_check(Protocol.hello().get("protocol_version") == Protocol.PROTOCOL_VERSION, "hello carries protocol version")
	_check(Protocol.encode(Protocol.dev_teleport(7, 9)) == "{\"type\":\"dev_teleport\",\"x\":7,\"y\":9}", "dev_teleport wire format matches server")
	_check(Protocol.encode(Protocol.drink(4, 6)) == "{\"type\":\"drink\",\"x\":4,\"y\":6}", "drink wire format matches server")


func _test_iso_round_trip() -> void:
	for y in range(-3, 40):
		for x in range(-3, 40):
			var centre := Iso.tile_to_screen(x, y)
			var back := Iso.screen_to_tile(centre)
			if back != Vector2i(x, y):
				_check(false, "tile (%d, %d) round trips through its centre, got %s" % [x, y, back])
				return
	_check(true, "every tile round trips through its centre")
	# A point just inside the diamond edges still maps to the same tile.
	var c := Iso.tile_to_screen(5, 7)
	_check(Iso.screen_to_tile(c + Vector2(Iso.TILE_W * 0.24, 0)) == Vector2i(5, 7), "east inner edge")
	_check(Iso.screen_to_tile(c + Vector2(0, Iso.TILE_H * 0.24)) == Vector2i(5, 7), "south inner edge")


func _test_iso_neighbours_are_distinct() -> void:
	var seen := {}
	for y in 8:
		for x in 8:
			seen[Iso.tile_to_screen(x, y)] = true
	_check(seen.size() == 64, "64 tiles project to 64 distinct centres")
	_check(Iso.tile_to_screen(1, 0).x > Iso.tile_to_screen(0, 0).x, "x grows to the east")
	_check(Iso.tile_to_screen(0, 1).x < Iso.tile_to_screen(0, 0).x, "y grows to the west")
	_check(Iso.tile_to_screen(1, 1).y > Iso.tile_to_screen(0, 0).y, "both grow to the south")


func _test_main_scene_lets_clicks_reach_the_world() -> void:
	# A full-window Control with the default STOP filter swallows every mouse
	# event before the world's `_unhandled_input` sees it: no hover, no walking.
	# Read as text: loading the scene would compile scripts that need the `Net`
	# autoload, which this runner does not have.
	var text := FileAccess.get_file_as_string("res://main.tscn")
	var start := text.find("[node name=\"Main\"")
	_check(start >= 0, "main scene has a Main node")
	var end := text.find("[node ", start + 1)
	var main_block := text.substr(start, end - start if end >= 0 else -1)
	_check(main_block.contains("mouse_filter = 2"), "Main node ignores mouse events (MOUSE_FILTER_IGNORE)")
	# The interface lives in a CanvasLayer: the world camera must not move it.
	_check(text.contains("[node name=\"Ui\" type=\"CanvasLayer\""), "the interface has its own canvas layer")
	_check(text.contains("[node name=\"Hud\" type=\"PanelContainer\" parent=\"Ui\"]"), "the HUD is in it")
	_check(text.contains("[node name=\"Help\" type=\"Label\" parent=\"Ui\"]"), "the help line is in it")


func _test_time_of_day() -> void:
	# The day starts at dawn, 06:00; 58 % of the day is 20:00 (night falls).
	_check(GameClock.time_of_day(0.0, 72000.0) == Vector2i(6, 0), "dawn at the day's first tick")
	_check(GameClock.time_of_day(36000.0, 72000.0) == Vector2i(18, 0), "half a day later it is 18:00")
	_check(GameClock.time_of_day(72000.0 * 0.58, 72000.0) == Vector2i(19, 55), "night falls just before 20:00")
	_check(GameClock.time_of_day(72000.0 * 0.9, 72000.0) == Vector2i(3, 36), "past midnight wraps")
	_check(GameClock.time_of_day(72000.0 * 3.5, 72000.0) == Vector2i(18, 0), "later days wrap the same way")
	# Between two server messages the clock runs at the announced pace.
	var clock := GameClock.new()
	clock.set_clock({"tick": 100, "ticks_per_second": 10, "ticks_per_day": 72000, "time_scale_permille": 2000}, 1000)
	_check(is_equal_approx(clock.tick_at(1000), 100.0), "the tick just told")
	_check(is_equal_approx(clock.tick_at(3000), 140.0), "two real seconds at double pace: 40 ticks")
	clock.sync(500.0, 3000)
	_check(is_equal_approx(clock.tick_at(3500), 510.0), "resynced on a day start")


func _test_tooltips() -> void:
	var flint := {"name": "Flint", "mass_g": 400, "edible": false, "description": "A hard stone."}
	_check(Tooltip.describe_item(flint) == "Flint · 400 g\nA hard stone.", "an item: name, mass, description")
	var log := {"name": "Log", "mass_g": 25000, "edible": false, "description": ""}
	_check(Tooltip.describe_item(log) == "Log · 25.0 kg", "kilograms past a thousand grams, no empty line")
	var berries := {"name": "Berries", "mass_g": 100, "edible": true, "description": "Ripe."}
	_check(Tooltip.describe_item(berries).begins_with("Berries · 100 g · edible"), "edible is said")
	_check(Tooltip.describe_item(berries, 2400).begins_with("Berries · 2.4 kg · edible"), "an item's own grams")
	_check(Tooltip.describe_item(berries, 40).begins_with("Berries · 40 g"), "a heap lighter than its piece")
	_check(Tooltip.describe_body(2, true, false) == "body 2 · asleep", "a sleeping body")
	_check(Tooltip.describe_body(1, false, true) == "body 1 (you)", "the piloted body")


func _test_inventory_lines_and_refusals() -> void:
	var flint := {"name": "Flint", "mass_g": 400}
	_check(Tooltip.inventory_line(flint, true) == "[in hand] Flint · 400 g", "the item in hand is marked")
	_check(Tooltip.inventory_line({"name": "Log", "mass_g": 25000}, false) == "Log · 25.0 kg", "kilograms")
	_check(Tooltip.inventory_line(flint, false, 50) == "Flint · 50 g", "the item's own grams, not its piece's")
	_check(Tooltip.inventory_line(flint, true, 1300) == "[in hand] Flint · 1.3 kg", "its own kilograms")
	_check(Tooltip.load_line(1900, 20000) == "1.9 / 20.0 kg", "the load over the capacity")
	_check(Tooltip.refusal_words("pick_up", "too_heavy") == "cannot pick up: too heavy", "a refusal in words")
	_check(Tooltip.refusal_words("eat", "not_food") == "cannot eat: not food", "another")
	# A4 (the second security audit of 20 November 2026): `unknown` on a
	# thing the client draws is a thing past the eyes, not a thing that
	# is not there.
	_check(Tooltip.refusal_words("pick_up", "unknown") == "cannot pick up: no such thing", "unknown, unseen")
	_check(Tooltip.refusal_words("pick_up", "unknown", true) == "cannot pick up: too far to tell", "unknown, but drawn: too far")
	_check(Tooltip.refusal_words("pick_up", "out_of_reach", true) == "cannot pick up: out of reach", "the other reasons as before")


func _test_the_year_and_its_seasons() -> void:
	# Must agree with `a_tick_has_a_year_and_a_season` in the Rust sim: 50
	# days cut 13, 12, 13, 12.
	var cases := [[1, "spring", 1], [13, "spring", 1], [14, "summer", 1], [25, "summer", 1],
		[26, "autumn", 1], [38, "autumn", 1], [39, "winter", 1], [50, "winter", 1], [51, "spring", 2], [114, "summer", 3]]
	for case: Array in cases:
		var day: int = case[0]
		_check(GameClock.season_of(day, 50) == case[1] and GameClock.year_of(day, 50) == case[2], "day %d: %s of year %d" % case)
	_check(GameClock.day_of(0.0, 72000.0) == 1 and GameClock.day_of(71999.0, 72000.0) == 1 and GameClock.day_of(72000.0, 72000.0) == 2, "days count from 1")
	# The HUD's clock line: day, hour, day or night, season and year.
	_check(GameClock.clock_line(72000.0 * 13, 72000.0, 50, false) == "Day 14 · 06:00 · day · summer, year 1", "the season and year beside the day")
	_check(GameClock.clock_line(72000.0 * 50 + 36000.0, 72000.0, 50, true) == "Day 51 · 18:00 · night · spring, year 2", "a new year")
	_check(GameClock.season_line(2, "winter") == "winter begins · year 2", "a season begins")
	# The clock takes the year's length from the server.
	var clock := GameClock.new()
	clock.set_clock({"tick": 0, "ticks_per_second": 10, "ticks_per_day": 72000, "days_per_year": 12, "time_scale_permille": 1000}, 0)
	_check(clock.days_per_year == 12, "the year told by the server")


func _test_drink_is_offered_at_running_water_within_reach() -> void:
	var here := Vector2i(10, 10)
	for terrain: String in ["water", "ford", "brook"]:
		_check(TerrainGrid.can_drink(terrain, Vector2i(11, 9), here), "drink at %s beside the body" % terrain)
	_check(TerrainGrid.can_drink("brook", here, here), "drink where one stands in a brook")
	_check(not TerrainGrid.can_drink("water", Vector2i(12, 10), here), "not beyond reach")
	_check(not TerrainGrid.can_drink("grass", Vector2i(11, 10), here), "not on grass")
	_check(not TerrainGrid.can_drink("", Vector2i(11, 10), here), "not on an unknown tile")
	# The context menu offers it, through the intention the server judges.
	var world := FileAccess.get_file_as_string("res://world/world_view.gd")
	_check(world.contains("TerrainGrid.can_drink(terrain_at(tile), tile, piloted_tile())") and world.contains("\"label\": \"drink\"") and world.contains("Net.send_drink(tile.x, tile.y)"), "the menu's drink entry")
	_check(Tooltip.refusal_words("drink", "not_water") == "cannot drink: no running water there", "a refused drink in words")
	# The thirst gauge sits with the others.
	var scene := FileAccess.get_file_as_string("res://main.tscn")
	_check(scene.contains("[node name=\"Thirst\" type=\"ProgressBar\" parent=\"Ui/Hud/Rows/Gauges\"]"), "the thirst gauge is in the HUD")
	var hud := FileAccess.get_file_as_string("res://ui/hud.gd")
	_check(hud.contains("_thirst.value = float(condition.get(\"thirst\", 0))"), "the thirst gauge follows the condition")


func _test_chunk_of_matches_the_server() -> void:
	# Must agree with `Pos::chunk` on the server: floor division, chunk (0, 0)
	# holding tiles 0..32.
	_check(Iso.chunk_of(Vector2i(0, 0), 32) == Vector2i(0, 0), "tile (0, 0) is in chunk (0, 0)")
	_check(Iso.chunk_of(Vector2i(31, 32), 32) == Vector2i(0, 1), "tile (31, 32) is in chunk (0, 1)")
	_check(Iso.chunk_of(Vector2i(-1, -33), 32) == Vector2i(-1, -2), "negative tiles floor")
	# A tile's centre in millimetres lands exactly where the tile is drawn.
	_check(Iso.point_to_screen(Vector2(5500, 7500)) == Iso.tile_to_screen(5, 7), "point and tile agree on the centre")
	_check(Iso.point_to_screen(Vector2(500, 500)) == Vector2.ZERO, "tile (0, 0) centres on the origin")
	# The format contract: one metre is 64 px at scale 1, both ways.
	_check(Iso.TILE_W == 64.0 and Iso.TILE_H == 32.0, "a cell is a 64 × 32 diamond")
	_check(Iso.tile_to_screen(1, 0).x - Iso.tile_to_screen(0, 0).x == 32.0, "one metre east is half a diamond across")
	_check(Iso.PX_PER_M == Iso.TILE_W, "height uses the same scale as width")


func _test_ground_art_is_reachable() -> void:
	# The validated art lives in content/art/, reached as res://art/ through
	# the client/art link; the grass texture is the first of it.
	_check(ResourceLoader.exists("res://art/ground/ground_grass_01_summer.webp"), "the grass texture is importable")
	var uvs := ChunkView.ground_uvs(4, 8)
	_check(uvs[0] == Vector2(1.0, 2.0) and uvs[2] == Vector2(1.25, 2.25), "a tile maps to its square of the 4 m texture")
	_check(ResourceLoader.exists("res://art/ground/ground_grass_02_summer.webp"), "the worn grass is importable")
	_check(ResourceLoader.exists("res://world/ground.gdshader"), "the ground shader is there")
	var material := ChunkView.ground_material("grass")
	_check(material.shader != null and material.get_shader_parameter("noise_texture") != null, "the ground material has its shader and noise")
	_check(material.get_shader_parameter("has_worn") == true, "the grass material has its worn layer")
	# A wood spills over the grass beside it: the shared corners are opaque,
	# the far ones fade, and a tile far from any wood is not in the fringe.
	var view := ChunkView.new()
	var tiles: Array = []
	for y in 6:
		for x in 6:
			tiles.append("forest" if x < 2 else "grass")
	view.show_chunk(Vector2i.ZERO, 6, tiles, [], {})
	var fringe := view.fringe("forest")
	var by_tile: Dictionary = {}
	for spill in fringe:
		by_tile[spill["tile"]] = spill["alphas"]
	_check(by_tile.has(Vector2i(2, 3)) and by_tile[Vector2i(2, 3)][0] == 1.0 and by_tile[Vector2i(2, 3)][3] == 1.0, "the grass tile touching the wood is opaque on that side")
	_check(by_tile.has(Vector2i(3, 3)) and by_tile[Vector2i(3, 3)][1] < by_tile[Vector2i(3, 3)][0], "one tile further the spill fades")
	_check(not by_tile.has(Vector2i(5, 3)), "three tiles away the grass is itself")
	# Water knows its banks: a water tile touching grass is near on that
	# side, and open water far from any bank is not in the shore.
	var water: Array = []
	for y in 8:
		for x in 8:
			water.append("grass" if x < 2 else "water")
	view.show_chunk(Vector2i.ZERO, 8, water, [], {})
	var banks := view.shore("water")
	_check(banks.has(Vector2i(2, 4)) and banks[Vector2i(2, 4)][0] == 1.0 and banks[Vector2i(2, 4)][1] < 1.0, "the water tile at the bank is nearest on the bank's side")
	_check(not banks.has(Vector2i(7, 4)), "open water far from the bank has no shore")
	view.free()
	# The development watcher knows the shader and every ground texture,
	# and a reload from the files leaves the materials usable.
	var watched := DevWatcher.watched()
	_check(watched.has("res://world/ground.gdshader") and watched.has(ChunkView.GROUND_SPEC) and watched.has("res://art/ground/ground_grass_01_summer.webp"), "the watcher lists the shader, the spec and the ground textures")
	var spec := ChunkView.ground_spec()
	_check(spec.has("grass") and spec.has("forest") and spec.has("water"), "the ground spec names the three textured terrains")
	_check(ChunkView.ground_params("forest").get("base_tint") is Color, "a list of three numbers in the spec is a colour")
	ChunkView.reload_art()
	_check(ChunkView.ground_material("grass").shader.code.contains("void fragment()") and ChunkView.ground_texture("grass") != null, "a live reload reads the shader and textures from their files")
	# Decorations: their images load, and a tile's hash is fixed and spread.
	_check(ChunkView.decor_textures("tuft").size() > 5 and ChunkView.decor_textures("pebble").size() > 5 and ChunkView.decor_textures("flower").size() > 5, "the tuft, pebble and flower decorations are there")
	_check(ChunkView.tile_hash(3, 7, 1) == ChunkView.tile_hash(3, 7, 1) and ChunkView.tile_hash(3, 7, 1) != ChunkView.tile_hash(4, 7, 1), "a tile's hash is fixed and differs from its neighbour's")
	var forest := ChunkView.ground_material("forest")
	_check(forest != material and forest.get_shader_parameter("base_tint") != material.get_shader_parameter("base_tint"), "the forest has its own material, in the shade")


## A small map for the brooks: grass, a river along x = 30..34, and a
## brook from a spring at (5, 10) winding east to the river, two wide for
## a stretch. Returns tile -> terrain.
func _brook_map() -> Dictionary:
	var map := {}
	for y in range(0, 40):
		for x in range(0, 40):
			map[Vector2i(x, y)] = "water" if x >= 30 and x <= 34 else "grass"
	var path: Array = []
	for x in range(5, 12):
		path.append(Vector2i(x, 10))
	for k in range(0, 5):
		path.append(Vector2i(12 + k, 11 + k))
	for x in range(17, 30):
		path.append(Vector2i(x, 15))
	for t: Vector2i in path:
		map[t] = "brook"
	# Two wide from x = 20 to 26.
	for x in range(20, 27):
		map[Vector2i(x, 16)] = "brook"
	return map


func _test_brooks_are_lines_on_the_ground() -> void:
	var map := _brook_map()
	var terrain := func(t: Vector2i) -> String: return str(map.get(t, ""))
	# Thinning keeps a line one wide and wears a band two wide to one.
	var line := {Vector2i(0, 0): true, Vector2i(1, 0): true, Vector2i(2, 1): true, Vector2i(3, 1): true}
	_check(BrookLines.thin(line).size() == 4, "a thin brook stays as it is")
	var band := {}
	for x in 8:
		band[Vector2i(x, 0)] = true
		band[Vector2i(x, 1)] = true
	var thinned := BrookLines.thin(band)
	_check(thinned.size() <= 9 and BrookLines.chains(thinned).size() == 1, "a band two wide thins to one line: %s" % [thinned.keys()])
	# The whole brook is one line from its spring to its mouth.
	var lines := BrookLines.lay(terrain, Vector2i(0, 0), Vector2i(40, 40))
	_check(lines.size() == 1, "one brook, one line: %d" % lines.size())
	if lines.size() != 1:
		return
	var brook: Dictionary = lines[0]
	var ends: Array = (brook["ends"] as Array).duplicate()
	ends.sort()
	_check(ends == ["mouth", "spring"], "a spring and a mouth: %s" % [ends])
	# It runs from its spring towards its mouth.
	var pts: PackedVector2Array = brook["pts"]
	var widths: PackedFloat32Array = brook["widths"]
	var alphas: PackedFloat32Array = brook["alphas"]
	var spring := 0 if pts[0].x < pts[pts.size() - 1].x else pts.size() - 1
	var mouth := pts.size() - 1 - spring
	_check(widths[spring] == 0.0, "the spring ends in a point")
	_check(alphas[mouth] == 0.0 and pts[mouth].x > 29.5, "the mouth runs into the river and fades: %s" % [pts[mouth]])
	# The line keeps to the brook's tiles (and the river at its mouth).
	var strays := 0
	for p in pts:
		var t := Vector2i(roundi(p.x), roundi(p.y))
		var near := false
		for dy in range(-1, 2):
			for dx in range(-1, 2):
				var at := str(map.get(t + Vector2i(dx, dy), ""))
				near = near or at == "brook" or at == "water"
		strays += 0 if near else 1
	_check(strays == 0, "%d points of the line stray from the brook" % strays)
	# Wider where the brook is two wide, never wider than its tiles.
	var narrow := 0.0
	var wide := 0.0
	for i in pts.size():
		_check(widths[i] <= 2.0 * BrookLines.WATER_SHARE * (1.0 + BrookLines.WOBBLE) + 1e-4, "width %f within the tiles" % widths[i])
		if absf(pts[i].x - 9.0) < 0.5:
			narrow = widths[i]
		if absf(pts[i].x - 23.0) < 0.5 and pts[i].y > 14.0:
			wide = widths[i]
	_check(wide > narrow * 1.4, "two wide draws wider: %f against %f" % [wide, narrow])
	# The same, every time.
	_check(str(BrookLines.lay(terrain, Vector2i(0, 0), Vector2i(40, 40))) == str(lines), "a brook is laid the same every time")
	# A chunk's window gives the same segments as the whole map, so chunks
	# join without a seam; and a brook cut by the window is not a spring.
	for chunk: Vector2i in [Vector2i(0, 0), Vector2i(16, 0), Vector2i(16, 16)]:
		var lo := chunk
		var hi := chunk + Vector2i(16, 16)
		var margin := Vector2i(BrookLines.MARGIN, BrookLines.MARGIN)
		var local := BrookLines.lay(terrain, lo - margin, hi + margin)
		_check(_owned(local, lo, hi) == _owned(lines, lo, hi), "chunk %s draws the same brook as the map" % [chunk])
	var cut := BrookLines.lay(terrain, Vector2i(0, 0), Vector2i(10, 40))
	_check(cut.size() == 1 and (cut[0]["ends"] as Array).has("cut"), "a brook cut by the window is not a spring")


## The segments of `lines` a chunk of tiles [lo, hi) draws, rounded.
func _owned(lines: Array, lo: Vector2i, hi: Vector2i) -> Array:
	var out: Array = []
	for line: Dictionary in lines:
		var pts: PackedVector2Array = line["pts"]
		var widths: PackedFloat32Array = line["widths"]
		for i in pts.size() - 1:
			if BrookLines.owns(line, i, lo, hi):
				out.append([pts[i].snapped(Vector2(0.001, 0.001)), pts[i + 1].snapped(Vector2(0.001, 0.001)), snappedf(widths[i], 0.001)])
	out.sort()
	return out


func _test_trees_stand_on_their_foot() -> void:
	# Every kind of tree of the content has at least one image (or a
	# stand-in's), sharp
	# enough for its height on screen (D40) up close.
	var text := FileAccess.get_file_as_string("res://../content/species.ron")
	if text.is_empty():
		text = FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://").path_join("../content/species.ron"))
	var ids: Array = []
	var heights: Dictionary = {}
	var re := RegEx.new()
	re.compile("id: \"([a-z_]+)\", name: \"[^\"]*\", height_m: ([0-9.]+)")
	for m in re.search_all(text):
		ids.append(m.get_string(1))
		heights[m.get_string(1)] = float(m.get_string(2))
	_check(ids.size() >= 6, "the content names its kinds of tree: %s" % [ids])
	for id: String in ids:
		# Or its stand-in's, until its own (Trees.STAND_INS).
		var images := Trees.textures(Trees.looks_as(id))
		_check(not images.is_empty(), "the %s has an image" % id)
		for t: Texture2D in images:
			_check(t.get_height() >= 760, "%s image is tall enough: %d" % [id, t.get_height()])
	# A tree stands on its foot, its size within the jitter, the same every
	# time; neighbours do not all show the same image.
	var oak: Array = Trees.textures("oak")
	var at := Vector2(12_400, 30_700)
	var r := Trees.rect(at, 400, oak[0])
	var foot := Iso.point_to_screen(at)
	_check(r.end.y == foot.y and absf(r.get_center().x - foot.x) < 0.01, "a tree stands on its foot")
	var tall := Scale.shown(4.0) * Iso.PX_PER_M
	_check(absf(r.size.y - tall) <= tall * Trees.SIZE_JITTER + 0.01, "a tree's size stays within its jitter")
	_check(Trees.rect(at, 400, oak[0]) == r and Trees.variant(at, 2) == Trees.variant(at, 2), "the same tree every time")
	# One image a species; two for the willow that lines every bank and
	# for the oak, whose large stands showed one drawing repeated
	# (18 November 2026).
	_check(oak.size() == 2, "the oak has two images")
	var willow: Array = Trees.textures("willow")
	_check(willow.size() == 2, "the willow has two images")
	var shown := {}
	for i in 20:
		shown[Trees.variant(Vector2(1000 * i + 300, 4_500), willow.size())] = true
	_check(shown.size() == willow.size(), "neighbouring willows show both images")


## The water's line, one convolution of the tiles, gives at the lattice
## points what the three box blurs of the tiles drawn at PX pixels gave
## (the way the distance-field texture was computed, kept here as the
## reference).
func _test_the_water_meshes_blur_as_three_boxes() -> void:
	var size := 32
	var n := size + 2 * WaterMeshes.MARGIN
	var px := WaterMeshes.PX
	var w := n * px
	var noise := FastNoiseLite.new()
	noise.frequency = 0.05
	var terrain := func(t: Vector2i) -> String: return "water" if noise.get_noise_2d(t.x + WaterMeshes.MARGIN, t.y + WaterMeshes.MARGIN) < -0.05 else "grass"
	var lo := Vector2i.ZERO
	var prepared := WaterMeshes.prepare(WaterMeshes.block_of(terrain, lo, size), lo, size, Callable())
	var mask: PackedFloat32Array = prepared["mask"]
	var field := PackedFloat32Array()
	field.resize(w * w)
	for y in w:
		for x in w:
			field[y * w + x] = mask[floori(float(y) / px) * n + floori(float(x) / px)]
	for _pass in WaterMeshes.BLUR_PASSES:
		_box_rows(field, w, WaterMeshes.BLUR)
		_box_columns(field, w, WaterMeshes.BLUR)
	var out: Array = []
	WaterMeshes.build(prepared, out)
	var d: PackedFloat32Array = out[3]
	var l := px * size + 6
	var worst := 0.0
	for b in l:
		for a in l:
			# Lattice point a lies on the boundary between the pixels
			# (MARGIN * PX + a - 2) and the next: the mean of the two.
			var x := WaterMeshes.MARGIN * px + a - 2
			var y := WaterMeshes.MARGIN * px + b - 2
			var v := (field[y * w + x] + field[y * w + x + 1] + field[(y + 1) * w + x] + field[(y + 1) * w + x + 1]) / 4.0
			var expected := -WaterMeshes.sigma() * WaterMeshes.probit(clampf(v, 0.0005, 0.9995))
			worst = maxf(worst, absf(d[b * l + a] - expected))
	_check(worst < 1e-4, "the lattice's distances as the three blurs gave them (worst difference %f)" % worst)
	# A point asked for on its own reads the same field.
	var asked := 0.0
	for b in range(0, l, 7):
		for a in range(0, l, 5):
			var at := Vector2(lo) + Vector2(float(a) / px - 0.25, float(b) / px - 0.25)
			asked = maxf(asked, absf(WaterMeshes.distance_at(prepared, at) - d[b * l + a]))
	_check(asked < 1e-4, "a point asked for alone reads the lattice's value (worst difference %f)" % asked)


## One box blur along the rows, its edges held (the former smoothing).
func _box_rows(field: PackedFloat32Array, w: int, radius: int) -> void:
	var line := PackedFloat32Array()
	line.resize(w)
	var span := 2 * radius + 1
	for y in w:
		var row := y * w
		var sum := 0.0
		for k in range(-radius, radius + 1):
			sum += field[row + clampi(k, 0, w - 1)]
		for x in w:
			line[x] = sum / span
			sum += field[row + mini(x + radius + 1, w - 1)] - field[row + maxi(x - radius, 0)]
		for x in w:
			field[row + x] = line[x]


func _box_columns(field: PackedFloat32Array, w: int, radius: int) -> void:
	var line := PackedFloat32Array()
	line.resize(w)
	var span := 2 * radius + 1
	for x in w:
		var sum := 0.0
		for k in range(-radius, radius + 1):
			sum += field[clampi(k, 0, w - 1) * w + x]
		for y in w:
			line[y] = sum / span
			sum += field[mini(y + radius + 1, w - 1) * w + x] - field[maxi(y - radius, 0) * w + x]
		for y in w:
			field[y * w + x] = line[y]


func _test_the_terrain_grid_holds_bytes() -> void:
	var codes := TerrainGrid.codes(["grass", "water", "ford", "brook"])
	_check(codes == PackedByteArray([TerrainGrid.GRASS, TerrainGrid.WATER, TerrainGrid.FORD, TerrainGrid.BROOK]), "the names come as codes: %s" % codes)
	_check(TerrainGrid.name_of(TerrainGrid.code_of("sand")) == "sand" and TerrainGrid.code_of("sand") > TerrainGrid.ROCK, "a terrain new to the client gets a code of its own")
	_check(TerrainGrid.name_of(TerrainGrid.UNKNOWN) == "", "unknown has no name")
	# A block across the grid's edge reads back whole, at its place.
	var lo := Vector2i(TerrainGrid.TILES - 2, 5 * TerrainGrid.TILES - 1)
	var block := PackedByteArray([1, 2, 3, 4, 5, 6, 1, 2, 3])
	TerrainGrid.write(lo, 3, block)
	_check(TerrainGrid.window(lo, 3, 3) == block, "a block straddling the grid's edges reads back")
	_check(TerrainGrid.at(lo + Vector2i(2, 1)) == 6 and TerrainGrid.name_at(lo + Vector2i(1, 1)) == "brook", "one tile at a time too")
	# A chunk hidden is forgotten, unless a newer one took its place.
	var chunk := Vector2i(32 * 30, 32 * 30)
	var ones := PackedByteArray()
	ones.resize(32 * 32)
	ones.fill(TerrainGrid.GRASS)
	TerrainGrid.write(chunk, 32, ones)
	var later := chunk + Vector2i(TerrainGrid.TILES, 0)
	var twos := ones.duplicate()
	twos.fill(TerrainGrid.FOREST)
	TerrainGrid.write(later, 32, twos)
	TerrainGrid.clear(chunk, 32)
	_check(TerrainGrid.at(later) == TerrainGrid.FOREST, "hiding a chunk leaves the one laid at its place since")
	TerrainGrid.clear(later, 32)
	_check(TerrainGrid.at(later) == TerrainGrid.UNKNOWN, "hiding the chunk forgets its tiles")


## A chunk's build writes in the ground index which canvases draw each
## tile: the forest on its tiles and, with a fading opacity at the
## corners, over the grass beside it; the grass under the water at the
## bank, nothing under the water away from it (the meshes draw it).
func _test_the_ground_index_says_what_each_canvas_draws() -> void:
	var origin := Vector2i(320, 320)
	var tiles: Array = []
	for y in 32:
		for x in 32:
			tiles.append("forest" if x < 10 else ("water" if x >= 24 else "grass"))
	var map_size := WaterMeshes.map_size
	WaterMeshes.map_size = Vector2i(1024, 1024)
	var view := ChunkView.new()
	view.show_chunk(origin, 32, tiles, [], {})
	view._draw_ground_layers()
	WaterMeshes.map_size = map_size
	var at := func(x: int, y: int) -> PackedByteArray: return GroundIndex.at(origin + Vector2i(x, y))
	var grass := int(GroundIndex.BITS["grass"])
	var forest := int(GroundIndex.BITS["forest"])
	_check(at.call(5, 5)[0] == forest, "the wood is the forest's: %s" % at.call(5, 5))
	_check(at.call(10, 5)[0] == grass | GroundIndex.FRINGE and at.call(10, 5)[1] == 255, "the grass at the wood's edge, under its spill, opaque at the shared corner: %s" % at.call(10, 5))
	_check(at.call(11, 5)[1] == 170 and at.call(12, 5)[1] == 85 and at.call(13, 5)[1] == 0, "the spill fades over two tiles")
	_check(at.call(12, 5)[0] == grass | GroundIndex.FRINGE and at.call(13, 5)[0] == grass, "and stops after them")
	_check(at.call(22, 5)[0] == grass and at.call(23, 5)[0] == grass, "the land up to the water is its own: %s %s" % [at.call(22, 5), at.call(23, 5)])
	_check(at.call(24, 5)[0] == grass and at.call(25, 5)[0] == 0 and at.call(30, 5)[0] == 0, "the grass lies under the water at the bank only, the water meshes draw the rest: %s %s %s" % [at.call(24, 5), at.call(25, 5), at.call(30, 5)])
	var shown: Array = []
	for child in view.get_children():
		if child is ChunkView.GroundCanvas and (child as ChunkView.GroundCanvas).shown:
			shown.append((child as ChunkView.GroundCanvas).terrain)
	shown.sort()
	_check(shown == ["forest", "grass"], "one canvas a terrain drawn, none for the water: %s" % [shown])
	view.free()
	TerrainGrid.clear(origin, 32)
	# The marsh (D71, protocol v33): grass whose ground is waterlogged is
	# the grass's canvas, marked; the forest spills over it as over grass,
	# and the land under the water's bank beside it is marsh.
	var wet: Array = []
	for y in 32:
		for x in 32:
			wet.append("forest" if x < 10 else ("water" if x >= 24 else "marsh"))
	WaterMeshes.map_size = Vector2i(1024, 1024)
	var marsh_view := ChunkView.new()
	marsh_view.show_chunk(origin, 32, wet, [], {})
	marsh_view._draw_ground_layers()
	WaterMeshes.map_size = map_size
	var marsh := grass | GroundIndex.WATERLOGGED
	_check(TerrainGrid.code_of("marsh") == TerrainGrid.MARSH and TerrainGrid.MARSH == 7, "the marsh is terrain 7, as the server's protocol says")
	_check(at.call(15, 5)[0] == marsh, "the marsh is the grass's canvas, marked waterlogged: %s" % at.call(15, 5))
	_check(at.call(10, 5)[0] == marsh | GroundIndex.FRINGE and at.call(5, 5)[0] == forest, "the wood spills over the marsh as over the grass: %s" % at.call(10, 5))
	_check(at.call(24, 5)[0] == marsh and at.call(25, 5)[0] == 0, "the marsh lies under the water at the bank: %s" % at.call(24, 5))
	shown = []
	for child in marsh_view.get_children():
		if child is ChunkView.GroundCanvas and (child as ChunkView.GroundCanvas).shown:
			shown.append((child as ChunkView.GroundCanvas).terrain)
	shown.sort()
	_check(shown == ["forest", "grass"], "the marsh has no canvas of its own: %s" % [shown])
	marsh_view.free()
	TerrainGrid.clear(origin, 32)
	# Its tiles: six, there, one a square of 16 m of the map, always the
	# same at the same place, and all six used.
	var paths := ChunkView.marsh_paths()
	_check(paths.size() == 6, "the marsh has six tiles: %d" % paths.size())
	for path: String in paths:
		_check(ResourceLoader.exists(path), "the marsh tile is there: %s" % path)
	var used := {}
	for cy in range(-8, 8):
		for cx in range(-8, 8):
			used[ChunkView.marsh_tile_at(Vector2i(cx * 16, cy * 16), 6)] = true
	_check(used.size() == 6, "every tile of the six is laid somewhere: %s" % [used.keys()])
	_check(ChunkView.marsh_tile_at(Vector2i(1872, 3088), 6) == ChunkView.marsh_tile_at(Vector2i(1872 + 15, 3088), 6), "one tile a square of 16 m, taken in the sheared space")
	_check(ChunkView.marsh_tile_at(Vector2i(-1, -1), 6) == ChunkView.marsh_tile_at(Vector2i(-16, -1), 6), "west and north of the origin too")
	_check(ChunkView.marsh_tile_at(Vector2i(1872, 3088), 6) == ChunkView.slope_turf_variant(Vector2i(117, 251), 6), "chosen by the hash of the square, the shader's")
	# The world lays the same tiles (server/sim/src/marsh.rs): the squares
	# pinned for both sides, and the tiles of content/marsh.ron in the
	# order of ground.json.
	var content_dir := ProjectSettings.globalize_path("res://").path_join("../content")
	var pinned := 0
	for line: String in FileAccess.get_file_as_string(content_dir.path_join("references/marsh-squares.txt")).split("\n"):
		if line.begins_with("#") or line.strip_edges().is_empty():
			continue
		var n := line.split(" ", false)
		_check(ChunkView.marsh_tile_at(Vector2i(int(n[0]), int(n[1])), 6) == int(n[2]), "the world's tile on the pinned square: %s" % line)
		pinned += 1
	_check(pinned >= 12, "the pinned squares are read: %d" % pinned)
	var world_tiles := PackedStringArray()
	var image_at := RegEx.create_from_string("image:\\s*\"(\\w+)\"")
	for found: RegExMatch in image_at.search_all(FileAccess.get_file_as_string(content_dir.path_join("marsh.ron"))):
		world_tiles.append("res://art/ground/%s.webp" % found.get_string(1))
	_check(world_tiles == paths, "the world's marsh tiles are the client's, in order: %s" % [world_tiles])
	var grass_material := ChunkView.ground_material("grass")
	ChunkView.want_marsh()
	var set: Texture2DArray = grass_material.get_shader_parameter("marsh_set")
	_check(ChunkView.marsh_drawn and int(grass_material.get_shader_parameter("marsh_tiles")) == 6 and set != null and set.get_layers() == 6 and set.get_width() == 2048, "with the first marsh the grass's canvas holds the six tiles, 2048 px each")
	_check(ChunkView.ground_material("forest").get_shader_parameter("marsh_tiles") == null, "the forest's canvas lays no marsh")


## Each ground canvas draws the rows of tiles it covers, not the whole
## chunk (B9): its rectangles cover exactly the tiles whose index bits
## meet its mask (the forest's own and its spill), each once, and a run
## going on from the row above extends its rectangle.
func _test_each_ground_canvas_covers_only_its_rows() -> void:
	var origin := Vector2i(352, 320)
	var tiles: Array = []
	for y in 32:
		for x in 32:
			var glade := x >= 3 and x < 6 and y >= 10 and y < 13
			tiles.append("water" if x >= 24 else ("forest" if x < 10 and not glade else "grass"))
	var map_size := WaterMeshes.map_size
	WaterMeshes.map_size = Vector2i(1024, 1024)
	var view := ChunkView.new()
	view.show_chunk(origin, 32, tiles, [], {})
	view._draw_ground_layers()
	WaterMeshes.map_size = map_size
	var rects := {}
	for child in view.get_children():
		if child is ChunkView.GroundCanvas and (child as ChunkView.GroundCanvas).shown:
			var canvas := child as ChunkView.GroundCanvas
			rects[canvas.terrain] = canvas.rows
			var mask := GroundBuild.canvas_mask(canvas.terrain)
			var covered := PackedByteArray()
			covered.resize(32 * 32)
			for r in range(0, canvas.rows.size(), 4):
				for y in range(canvas.rows[r + 1], canvas.rows[r + 3]):
					for x in range(canvas.rows[r], canvas.rows[r + 2]):
						covered[y * 32 + x] += 1
			var wrong := 0
			for y in 32:
				for x in 32:
					var own := int(GroundIndex.at(origin + Vector2i(x, y))[0]) & mask != 0
					if covered[y * 32 + x] != (1 if own else 0):
						wrong += 1
			_check(wrong == 0, "the %s canvas covers its own tiles, each once, and no other: %d wrong" % [canvas.terrain, wrong])
	_check(rects.keys().size() == 2 and rects.has("forest") and rects.has("grass"), "the forest and the grass are drawn, the water by its meshes: %s" % [rects.keys()])
	_check(rects.get("forest") == PackedInt32Array([0, 0, 13, 32]), "the wood and its spill over the glade and the meadow, one rectangle: %s" % [rects.get("forest")])
	_check(rects.get("grass") == PackedInt32Array([10, 0, 25, 32, 3, 10, 6, 13]), "the meadow to the bank, and the glade apart: %s" % [rects.get("grass")])
	_check(GroundBuild.rows_of(PackedByteArray([1, 0, 1, 1, 0, 0, 1, 1, 0]), 3, 1) == PackedInt32Array([0, 0, 1, 2, 2, 0, 3, 1, 0, 2, 2, 3]), "runs split where they change")
	view.free()
	TerrainGrid.clear(origin, 32)


## The land's screen pages (GroundPages, PageLedger, D39): the screen's own
## pages are rendered at once, the ring's a few a frame nearest first; the
## camera sliding renders only the pages it brings in; a change of the
## ground renders the pages over it, a new scale or look every page.
func _test_the_ground_pages_render_what_came_in_or_changed() -> void:
	var size := PageLedger.SIZE
	_check(PageLedger.most_held(Vector2(3072, 1728)) == 48, "48 pages at most for the 3072 x 1728 screen: %d" % PageLedger.most_held(Vector2(3072, 1728)))
	var ledger := PageLedger.new()
	# A screen of 3 x 2 pages, laid on the grid.
	var screen := Rect2(0, 0, 3 * size, 2 * size)
	_check(ledger.see(screen, 6.0).is_empty(), "nothing dropped at first")
	_check(ledger.pages.size() == 5 * 4 and ledger.stale() == 20, "the screen and its ring held, all stale: %d pages, %d stale" % [ledger.pages.size(), ledger.stale()])
	var first := ledger.due()
	var on_screen := 0
	for key in first:
		if PageLedger.rect_of(key).intersects(screen):
			on_screen += 1
	_check(first.size() == 6 + PageLedger.AHEAD_PER_FRAME and on_screen == 6, "the screen's 6 pages at once and %d of the ring: %s" % [PageLedger.AHEAD_PER_FRAME, first])
	var frames := 1
	while ledger.stale() > 0 and frames < 10:
		ledger.due()
		frames += 1
	_check(frames == ceili(14.0 / PageLedger.AHEAD_PER_FRAME), "the ring done a few pages a frame: %d frames" % frames)
	_check(ledger.due().is_empty(), "nothing more to render while nothing moves")
	# The camera slides by whole pixels inside the ring: nothing new.
	_check(ledger.see(screen.grow_individual(-100, -37, 100, 37), 6.0).is_empty() and ledger.due().is_empty(), "a slide within the ring renders nothing")
	# A slide of a page to the east: a column comes in, one goes.
	var east := Rect2(screen.position + Vector2(size, 0), screen.size)
	var dropped := ledger.see(east, 6.0)
	var due := ledger.due()
	_check(dropped.size() == 4 and dropped.all(func(k: Vector2i) -> bool: return k.x == -1), "the west column dropped: %s" % [dropped])
	_check(due.size() == 4 and due.all(func(k: Vector2i) -> bool: return k.x == 4), "the column brought in rendered, none other: %s" % [due])
	# The ground under one point changes: the page over it again.
	ledger.dirty(Rect2(size * 2 + 10, size + 10, 20, 20))
	var again := ledger.due()
	_check(again.size() == 1 and again[0] == Vector2i(2, 1), "a change renders the page over it: %s" % [again])
	# On a corner of four pages: the four.
	ledger.dirty(Rect2(size * 2 - 3, size - 3, 6, 6))
	_check(ledger.due().size() == 4, "a change across a corner renders its four pages")
	ledger.dirty(Rect2(-50 * size, 0, 10, 10))
	_check(ledger.stale() == 0, "a change off the pages renders nothing")
	# The night (a look): every page, the screen's at once.
	ledger.dirty_all()
	_check(ledger.stale() == 20 and ledger.due().size() == 6 + PageLedger.AHEAD_PER_FRAME, "a new look renders every page, the screen's first")
	while ledger.stale() > 0:
		ledger.due()
	# A zoom step: every page dropped and held anew.
	dropped = ledger.see(east, 4.8)
	_check(dropped.size() == 20 and ledger.stale() == 20, "a new scale drops every page: %d dropped, %d stale" % [dropped.size(), ledger.stale()])
	# A teleport: the screen far away, every page new.
	while ledger.stale() > 0:
		ledger.due()
	dropped = ledger.see(Rect2(Vector2(90000, -40000), screen.size), 4.8)
	_check(dropped.size() == 20 and ledger.stale() == ledger.pages.size(), "a teleport renders every page there")
	# A screen off the grid: its pages and ring, floors below zero.
	ledger = PageLedger.new()
	ledger.see(Rect2(-700, -10, 3072, 1728), 6.0)
	_check(ledger.pages.has(Vector2i(-2, -1)) and ledger.pages.has(Vector2i(5, 3)) and ledger.pages.size() <= PageLedger.most_held(Vector2(3072, 1728)), "a screen off the grid held whole: %d pages" % ledger.pages.size())
	# A chunk's ground laid: the pages over its diamond, grown by a tile.
	GroundPages._changed.clear()
	GroundPages.changed_tiles(Vector2i(32, 64), 32)
	var r: Rect2 = GroundPages._changed[0] if not GroundPages._changed.is_empty() else Rect2()
	var top := Iso.tile_to_screen(32, 64)
	var bottom := Iso.tile_to_screen(64, 96)
	_check(r.has_point(top) and r.has_point(bottom) and r.has_point(Iso.tile_to_screen(64, 64)) and r.has_point(Iso.tile_to_screen(32, 96)), "a chunk's change covers its diamond: %s" % r)
	_check(r.size.x < 34 * Iso.TILE_W + 2 * Iso.TILE_H + 1 and r.size.y < 34 * Iso.TILE_H + 2 * Iso.TILE_H + 1, "and not much more: %s" % r)
	GroundPages._changed.clear()


## The standing layer's shader (trees.gdshader) writes COLOR first and
## never reads it in fragment(): Godot's own read of TEXTURE into COLOR is
## then dead code the driver drops, and a tree pixel samples its image once
## (the double read cost 1.2 to 1.4 ms of a forest frame, 19 Nov 2026).
## What is neither tree nor fruit is drawn as the default shader draws it.
func _test_the_sway_shader_reads_each_pixel_once() -> void:
	var code := FileAccess.get_file_as_string("res://world/trees.gdshader")
	var start := code.find("void fragment() {")
	_check(start >= 0, "the sway shader has a fragment()")
	var body := code.substr(start + "void fragment() {".length())
	var statements := PackedStringArray()
	for line in body.split("\n"):
		var s := line.strip_edges()
		if not s.is_empty() and not s.begins_with("//"):
			statements.append(s)
	_check(statements.size() > 0 and statements[0] == "COLOR = vec4(0.0);", "COLOR is written before anything else: %s" % (statements[0] if statements.size() > 0 else ""))
	# Every COLOR left once the comments are dropped is written, never read.
	var statements_only := "\n".join(statements)
	var reads := 0
	var at := statements_only.find("COLOR")
	while at >= 0:
		if statements_only.substr(at, 8) != "COLOR = ":
			reads += 1
		at = statements_only.find("COLOR", at + 5)
	_check(reads == 0, "fragment() never reads COLOR (%d reads)" % reads)
	_check(statements.has("COLOR = tint * texture(TEXTURE, UV);"), "the rest is drawn as the default shader draws it")


func _test_trees_sharpness_eases_with_the_zoom() -> void:
	_check(Trees.sharpness(2.0) == -1.0 and Trees.sharpness(1.0) == -1.0, "a level sharper up close")
	_check(Trees.sharpness(0.5) == 0.0 and Trees.sharpness(0.35) == 0.0, "the hardware's own level far away")
	_check(is_equal_approx(Trees.sharpness(0.75), -0.5), "eased in between")


func _test_the_zoom_steps_through_round_levels_up_to_2_5() -> void:
	_check(Zoom.MAX == 2.5 and Zoom.clamped(4.0) == 2.5, "the closest zoom is 2.5")
	_check(Zoom.next(1.5, 1) == 2.0 and Zoom.next(2.0, 1) == 2.5, "the wheel steps 1.5, 2, 2.5")
	_check(Zoom.next(2.5, 1) == 2.5, "no closer than 2.5")
	_check(Zoom.next(1.5, -1) == 1.25 and Zoom.next(0.4, -1) == 0.4, "and back down to 0.4")
	_check(Zoom.next(1.7, 1) == 2.0 and Zoom.next(1.7, -1) == 1.5, "from between two levels, the next one")


func _test_plants_are_named_and_coloured() -> void:
	var flora := [
		{"id": "bramble", "name": "Bramble", "family": "shrub", "height_cm": 90},
		{"id": "porcini", "name": "Porcini", "family": "mushroom", "height_cm": 15},
	]
	_check(Array(Tooltip.describe_plants([0, 1, 0, 0], flora)) == ["Bramble ×3", "Porcini"], "a tile's plants are named, counted")
	_check(Tooltip.describe_plants([7, -1], flora).is_empty(), "an unknown kind is left out")
	# Every kind of the flora has its images in the atlas, and a plant
	# stands on its foot, at the game's scale.
	_check(ChunkView.flora_atlas() != null, "the flora's atlas loads")
	for id: String in ["bramble", "dandelion", "porcini", "wild_flax", "yarrow", "woad", "birch_polypore"]:
		_check(ChunkView.flora_variants(id).size() == 2, "%s has two images" % id)
	var region: Rect2 = ChunkView.flora_variants("porcini")[0]
	var r := ChunkView.plant_rect(Vector2(3500, 7500), flora[1], region)
	var foot := Iso.point_to_screen(Vector2(3500, 7500))
	_check(is_equal_approx(r.end.y, foot.y) and is_equal_approx(r.get_center().x, foot.x), "a plant's foot is on its place")
	_check(is_equal_approx(Scale.shown(2.0), 2.0) and is_equal_approx(Scale.shown(1.0), 1.0), "from 1 to 3 m, the true height")
	_check(is_equal_approx(Scale.shown(0.08), 0.16) and is_equal_approx(Scale.shown(0.3), 0.6), "up to 30 cm, twice the height")
	var rising := true
	var last := -1.0
	for i: int in range(0, 61):
		var h := Scale.shown(i * 0.05)
		rising = rising and h > last
		last = h
	_check(rising, "a taller thing is never drawn shorter")
	_check(Scale.shown(20.0) > 6.5 and Scale.shown(20.0) < 12.0 and is_equal_approx(Scale.shown(3.0), 3.0), "above, eased towards reality, without a jump")
	_check(r.size.y < 0.4 * Iso.PX_PER_M, "a mushroom stays small, though drawn twice its height")
	_check(ChunkView.plant_tint(flora[1]) != Color.WHITE and ChunkView.plant_tint(flora[0]) == Color.WHITE, "small plants are drawn brighter")
	_check(ChunkView.plant_stands(flora[0]) and not ChunkView.plant_stands(flora[1]), "a bramble stands among the trees, a mushroom lies on the ground")


func _test_perf_overlay_reports() -> void:
	var perf := PerfOverlay.new()
	var text := perf.report(12.5)
	_check(text.contains("fps") and text.contains("12.5 ms") and text.contains("frame step") and text.contains("draw calls") and text.contains("wind on") and text.contains("fog rings (F7)") and text.contains("streaks on (F11)"), "the counters report: %s" % text)
	# F5: the ground plain, then exactly as it was.
	var grass := ChunkView.ground_material("grass")
	var real := grass.shader
	ChunkView.set_plain_ground(true)
	_check(grass.shader != real and grass.shader.code.contains("COLOR = vec4"), "F5 draws the ground plain")
	ChunkView.set_plain_ground(false)
	_check(grass.shader == real, "F5 again gives the ground its own shader back")
	DevTiming.enabled = true
	var t := DevTiming.start()
	DevTiming.add("chunk builds", t)
	DevTiming.tally("tree redraws")
	var lines := perf.breakdown(DevTiming.take(), 1)
	DevTiming.enabled = false
	_check(lines.contains("scripts measured") and lines.contains("chunk builds") and lines.contains("tree redraws: 1") and DevTiming.take().is_empty(), "the breakdown reports and starts again: %s" % lines)
	perf.free()


func _test_dev_map_turns_as_the_game() -> void:
	var map := DevMap.new()
	var top := Vector2(500, 90)
	# Turned as the game: x runs down to the right, y down to the left.
	_check(map._to_screen(Vector2(10, 0), 2.0, top) == top + Vector2(20, 10), "x runs down to the right")
	_check(map._to_screen(Vector2(0, 10), 2.0, top) == top + Vector2(-20, 10), "y runs down to the left")
	var cell := Vector2(123.5, 37.25)
	_check(map._to_cell(map._to_screen(cell, 3.0, top), 3.0, top).distance_to(cell) < 1e-3, "a click lands on the cell drawn there")
	map.show_overview(8, 2, 1, "gw")
	_check(map.available(), "the overview is kept")
	map.free()
	# Painted as bytes, the overview is the one set_pixel painted, every
	# letter and an unknown one included.
	var cells := "gfwobr?x"
	var painted := Image.create(4, 2, false, Image.FORMAT_RGBA8)
	for y in 2:
		for x in 4:
			painted.set_pixel(x, y, DevMap.COLOURS.get(cells[y * 4 + x], Color.MAGENTA))
	var as_bytes := DevMap.image_of(4, 2, cells, DevMap.COLOURS, Color.MAGENTA)
	_check(as_bytes.get_size() == painted.get_size() and as_bytes.get_data() == painted.get_data(), "the overview as bytes is the overview set_pixel painted")
	_check(DevMap.image_of(2, 1, "g\u00e9", DevMap.COLOURS, Color.MAGENTA).get_data() == DevMap.image_of(2, 1, "g?", DevMap.COLOURS, Color.MAGENTA).get_data(), "a letter past ASCII is painted cell by cell, unknown")


func _test_loading_waits_for_the_valley() -> void:
	var p := LoadingProgress.new()
	_check(not p.done(10_000) and p.fraction() == 0.0, "nothing in yet: loading")
	p.has_world = true
	_check(not p.done(10_000), "the world but no chunk yet: loading")
	p.chunk_came(1_000)
	p.chunk_came(1_100)
	p.view_ready = true
	p.window_received = true
	p.built = 1
	_check(not p.done(5_000), "a chunk still to build: loading")
	p.built = 2
	p.window_received = false
	_check(not p.done(5_000), "chunks of the window still to come: loading")
	p.window_received = true
	p.view_ready = false
	_check(not p.done(5_000), "the screen's chunks not built: loading")
	p.view_ready = true
	p.fields = 1
	_check(not p.done(5_000), "a riverbank still smoothing: loading")
	p.fields = 0
	_check(p.done(1_100) and p.fraction() == 1.0, "the window in, all built: done at once, no quiet wait")
	p.chunk_came(2_000)
	_check(p.fraction() < 1.0 and p.stage() == "Laying the ground" and not p.done(2_000), "a new chunk sets it back")
	# A teleport onto the tile the body stands on: no chunk comes; the
	# screen lifts once the view holds what the screen shows, and quiet.
	var still := LoadingProgress.new()
	still.has_world = true
	still.start(3_000)
	_check(not still.done(9_000), "no chunk, the view not ready: loading")
	still.view_ready = true
	_check(not still.done(3_000 + LoadingProgress.QUIET_MSEC - 1), "the view ready, but chunks may still come: loading")
	_check(still.done(3_000 + LoadingProgress.QUIET_MSEC), "the view ready and quiet since the screen came up: done")
	still.fields = 1
	_check(not still.done(9_000), "a ground still on a worker: loading")
	still.fields = 0
	still.chunk_came(3_600)
	_check(not still.done(9_000), "a chunk came after all, its window not told: loading")
	still.window_received = true
	still.built = 1
	_check(still.done(3_600), "its window in and built: done")


## The bounds of the chunks held, in chunks.
func _test_the_bounds_of_the_chunks_held() -> void:
	var keys: Array = []
	for y in range(-2, 3):
		for x in range(-2, 3):
			keys.append(Vector2i(x, y))
	_check(Iso.chunk_bounds(keys) == Rect2i(-2, -2, 5, 5), "all held: 5 x 5")
	_check(Iso.chunk_bounds([]) == Rect2i(), "nothing held: empty")


## The camera stops at the band past the detailed ground, whatever the
## zoom: the middle of each edge of the screen at most (the corners show
## fog), or every corner with `corners` 1.
func _test_the_camera_stops_at_the_band() -> void:
	var lo := Vector2(0, 0)
	var hi := Vector2(416, 416)
	var within := func(tile: Vector2) -> bool:
		return tile.x >= lo.x - 10.01 and tile.y >= lo.y - 10.01 and tile.x <= hi.x + 10.01 and tile.y <= hi.y + 10.01
	for view: Vector2 in [Vector2(1600, 900) / 0.4, Vector2(3840, 2160) / 0.4, Vector2(1280, 720)]:
		for corners: float in [0.0, 1.0]:
			var area := Iso.camera_area(lo, hi, view, 10.0, corners)
			_check(area.size.x > 0.0 and area.size.y > 0.0, "room to move at %s" % view)
			var points := [Vector2(-1, 0), Vector2(1, 0), Vector2(0, -1), Vector2(0, 1)]
			if corners == 1.0:
				points = [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]
			for centre: Vector2 in [area.position, area.end, Vector2(area.position.x, area.end.y)]:
				for p: Vector2 in points:
					var px := p * view / 2.0
					var tile := centre + Vector2((px.x / 32.0 + px.y / 16.0) / 2.0, (px.y / 16.0 - px.x / 32.0) / 2.0)
					_check(within.call(tile), "the screen stops at the band (%s): %s" % [corners, tile])


## The limit of the view moves with the body, tile by tile, and stays
## inside the ground held with room for the band and the fog.
func _test_the_view_follows_the_body_tile_by_tile() -> void:
	# 19 chunks held around chunk 50, as the server holds them.
	var held := Rect2(Vector2(41, 41) * 32, Vector2(19, 19) * 32)
	var body := Vector2(50 * 32 + 16.5, 50 * 32 + 16.5)
	var limit := Iso.view_limit(body, 288.0, held, 0.0)
	_check(limit.position == body - Vector2(288, 288) and limit.end == body + Vector2(288, 288), "288 tiles around the body: %s" % limit)
	var step := Iso.view_limit(body + Vector2(1, 0), 288.0, held, 0.0)
	_check(step.position.x == limit.position.x + 1.0, "a tile east, the limit a tile east")
	for x in [0.0, 31.9]:
		var at := Vector2(50 * 32 + x, 50 * 32 + 16.0)
		var l := Iso.view_limit(at, 288.0, held, 0.0)
		_check(is_equal_approx(maxf(l.position.x, held.position.x), l.position.x) and l.end.x <= held.end.x + 0.001,
			"the view never passes the chunks held, wherever the body stands in its chunk: %s" % at)
		_check(l.size.x > 572.0, "and reaches nearly 288 tiles each way: %s" % l.size)


## In development the client restarts when one of its files changes: the
## watcher sees the scripts and the images, not Godot's cache nor the
## ground's files, which reload live.
func _test_the_watcher_sees_the_client_files() -> void:
	var files := DevWatcher.scan()
	_check(files.has("res://main.gd") and files.has("res://world/world_view.gd"), "the scripts are watched")
	_check(files.has("res://world/trees.gdshader"), "the shaders are watched")
	_check(not files.has("res://world/ground.gdshader"), "the ground's shader reloads live, no restart")
	_check(files.keys().all(func(p: String) -> bool: return not p.contains("/.godot/") and not p.ends_with(".import")), "never Godot's cache")


## Until a server has welcomed it, the client tries again soon (the
## server may be starting beside it); afterwards it waits longer.
func _test_the_first_connection_is_tried_again_soon() -> void:
	var net: Node = load("res://net/client.gd").new()
	_check(net._retry_after() == net.FIRST_TRY_AFTER, "never welcomed: it tries again soon")
	net._ever_welcomed = true
	_check(net._retry_after() == net.RECONNECT_AFTER, "once welcomed: it waits longer")
	net.free()


func _test_currents_decode() -> void:
	# Must agree with `current_code` on the server: heading × 256 + speed.
	_check(WaterMeshes.current_vector(0) == Vector2.ZERO, "no current on land")
	var south := WaterMeshes.current_vector(0 * 256 + 50)
	_check(south.distance_to(Vector2(0, 0.5)) < 1e-4, "heading 0 runs +y at 0.5 m/s: %s" % south)
	var east := WaterMeshes.current_vector(4 * 256 + 35)
	_check(east.distance_to(Vector2(0.35, 0)) < 1e-4, "heading 4 runs +x: %s" % east)


## The lines of a golden file the server's protocol tests keep
## (`the_golden_messages_are_the_clients`), decoded; a line that does not
## decode is a failed check.
func _golden_messages(name: String) -> Array[Dictionary]:
	var text := FileAccess.get_file_as_string("res://tests/fixtures/" + name)
	var out: Array[Dictionary] = []
	for line in text.split("\n", false):
		var message := Protocol.decode(line)
		_check(not message.is_empty(), "%s: a golden line decodes: %s" % [name, line.left(60)])
		if not message.is_empty():
			out.append(message)
	return out


## One of each server message, as the server writes it (its test
## `the_golden_messages_are_the_clients` keeps
## tests/fixtures/server_messages_v33.jsonl), handled by the client as a
## message from the socket: every signal fires with the fields read back.
## A key renamed on one side only breaks this test or the server's.
func _test_the_golden_server_messages_are_handled() -> void:
	var messages := _golden_messages("server_messages_v33.jsonl")
	_check(messages.size() == 37, "37 golden server messages: %d" % messages.size())
	var ClientScript: GDScript = load("res://net/client.gd")
	var net: Node = ClientScript.new()
	var got: Array = []
	var note := func(kind: String) -> Callable:
		return func(a: Variant = null, b: Variant = null, c: Variant = null, d: Variant = null, e: Variant = null, f: Variant = null) -> void:
			got.append([kind, a, b, c, d, e, f])
	net.connected.connect(note.call("connected"))
	net.world_state.connect(note.call("world_state"))
	net.clock.connect(note.call("clock"))
	net.species.connect(note.call("species"))
	net.flora.connect(note.call("flora"))
	net.chunk_bodies.connect(note.call("chunk_bodies"))
	net.body_walks.connect(note.call("body_walks"))
	net.body_stopped.connect(note.call("body_stopped"))
	net.body_left.connect(note.call("body_left"))
	net.move_refused.connect(note.call("move_refused"))
	net.body_blocked.connect(note.call("body_blocked"))
	net.body_thinks.connect(note.call("body_thinks"))
	net.body_condition.connect(note.call("body_condition"))
	net.body_sleeps.connect(note.call("body_sleeps"))
	net.body_died.connect(note.call("body_died"))
	net.body_assigned.connect(note.call("body_assigned"))
	net.item_added.connect(note.call("item_added"))
	net.item_removed.connect(note.call("item_removed"))
	net.act_refused.connect(note.call("act_refused"))
	net.inventory.connect(note.call("inventory"))
	net.body_holds.connect(note.call("body_holds"))
	net.night_fell.connect(note.call("night_fell"))
	net.season_started.connect(note.call("season_started"))
	net.drink_refused.connect(note.call("drink_refused"))
	net.day_started.connect(note.call("day_started"))
	net.disconnected.connect(note.call("disconnected"))
	net.dev_overview.connect(note.call("dev_overview"))
	var kinds := {}
	for message in messages:
		var kind := str(message.get("type", ""))
		kinds[kind] = true
		match kind:
			# These two answer the server on the socket (`chunk_missing`)
			# when the chunk is not held: their fields are read here instead.
			"chunk_same":
				_check([int(message["x"]), int(message["y"]), int(message["version"])] == [5, -4, 3], "chunk_same carries x, y, version")
			"chunk_fruit":
				_check([int(message["x"]), int(message["y"]), int(message["version"]), str(message["trees"]), str(message["plants"])] == [-5, 4, 2, "083", ""], "chunk_fruit carries x, y, version, trees, plants")
				_check(Protocol.fruit_levels(str(message["trees"]))["levels"] == PackedByteArray([0, 8, 3]), "its trees' fruit decodes to levels")
			_:
				net._handle(message)
	_check(kinds.size() == 28, "28 kinds of server message: %d" % kinds.size())
	var found := func(kind: String) -> Array:
		for g: Array in got:
			if g[0] == kind:
				return g
		return []
	var has := func(expected: Array) -> bool:
		for g: Array in got:
			if g.slice(0, expected.size()) == expected:
				return true
		return false
	_check(has.call(["connected", 7, 1]), "welcome: tick 7, body 1")
	_check(has.call(["connected", 7, -1]), "welcome without a body: -1")
	_check(net.window == Rect2i(-2, 3, 19, 17), "view: the window held is %s" % net.window)
	_check(has.call(["dev_overview", 8, 2, 2, "gfwr"]), "dev_overview: cell, width, height, cells")
	var mismatch: Array = found.call("disconnected")
	_check(mismatch.size() > 1 and str(mismatch[1]).begins_with("server expects protocol v1"), "protocol_mismatch: expected, got %s" % [mismatch])
	_check(has.call(["day_started", 2, 72000]), "day_started: day, tick")
	_check(has.call(["season_started", 2, "autumn"]), "season_started: year, season")
	_check(has.call(["night_fell", 3]), "night_fell: day")
	_check(has.call(["body_sleeps", 2, true]), "body_sleeps: body, asleep")
	_check(has.call(["body_died", 1, "froze"]), "body_died: body, cause")
	_check(has.call(["body_died", 2, ""]), "body_died without a cause (the lead's secret, lot B): an empty cause")
	_check(has.call(["body_assigned", 2]), "body_assigned: body")
	_check(has.call(["body_assigned", -1]), "body_assigned without a body: -1")
	_check(has.call(["item_removed", 12, 1, 2, -1]), "item_removed: item, x, y, no one (-1)")
	_check(has.call(["item_removed", 78, 1, 2, 5]), "item_removed: by the body that took it (v31)")
	_check(has.call(["act_refused", 1, "pick_up", 12, "too_heavy"]), "act_refused: body, act, item, reason")
	_check(has.call(["drink_refused", 1, 3, -4, "not_water"]), "drink_refused: body, x, y, reason")
	_check(has.call(["body_holds", 1, {}]), "body_holds without an item: {}")
	_check(has.call(["body_stopped", 1, Vector2(6500, 9500)]), "body_stopped: body, at")
	_check(has.call(["body_left", 1]), "body_left: body")
	_check(has.call(["move_refused", 1, 4, 5, "water"]), "move_refused: body, x, y, reason")
	_check(has.call(["body_blocked", 1, Vector2(34700, 40500), 40, 40, "water"]), "body_blocked: body, at, x, y, reason")
	_check(has.call(["body_blocked", 1, Vector2.ZERO, 4, 5, "no_way"]), "body_blocked on the spot: no_way")
	_check(has.call(["body_thinks", 1, "skirting", "left", Vector2(7500, 2500)]), "body_thinks: skirting left")
	_check(has.call(["body_thinks", 1, "skirting", "right", Vector2.ZERO]), "body_thinks: skirting right")
	_check(has.call(["body_thinks", 1, "way_seen", "", Vector2(1, 2)]), "body_thinks: way seen, no side")
	_check(has.call(["body_thinks", 1, "no_way", "", Vector2(3, 4)]), "body_thinks: no way")
	_check(has.call(["body_walks", 1, Vector2(4500, 5500), [Vector2(6500, 5500), Vector2(6500, 9500)], [23, 51], 143, 9]), "body_walks: body, at, route, arrivals, speed, tick")
	_check(has.call(["world_state", 256, 256, 32]), "world_state: width, height, chunk_size")
	var world: Array = found.call("world_state")
	_check(world.size() > 5 and world[4] is Array and world[4].size() == 1 and str(world[4][0].get("id")) == "flint" and int(world[4][0].get("mass_g")) == 400 and world[5] == true, "world_state: its materials and the night")
	var species: Array = found.call("species")
	_check(species.size() > 1 and species[1] is Array and species[1].size() == 1 and str(species[1][0].get("id")) == "oak" and int(species[1][0].get("height_cm")) == 400, "world_state: its species")
	var flora: Array = found.call("flora")
	_check(flora.size() > 1 and flora[1] is Array and flora[1].size() == 1 and str(flora[1][0].get("family")) == "shrub", "world_state: its flora")
	var clock: Array = found.call("clock")
	_check(clock.size() > 1 and clock[1] is Dictionary and int(clock[1].get("ticks_per_day")) == 72000 and int(clock[1].get("days_per_year")) == 50 and int(clock[1].get("time_scale_permille")) == 1000, "world_state: its clock")
	var bodies: Array = found.call("chunk_bodies")
	_check(bodies.size() > 3 and bodies[1] == 5 and bodies[2] == -1 and bodies[3] is Array and bodies[3].size() == 1, "chunk_bodies: x, y and one body")
	if bodies.size() > 3 and bodies[3] is Array and bodies[3].size() == 1:
		var b: Dictionary = bodies[3][0]
		_check(int(b.get("id")) == 1 and ClientScript.point(b.get("at")) == Vector2(160500, 500) and int(b.get("speed_cm_per_s")) == 143 and b.get("asleep") == false, "chunk_bodies: the body's id, place, pace and sleep")
		_check(b.get("holds") is Dictionary and str(b["holds"].get("material")) == "flint" and int(b["holds"].get("mass_g")) == 400 and ClientScript.arrivals(b.get("arrivals")) == [80], "chunk_bodies: what it holds and its arrivals")
	var condition: Array = found.call("body_condition")
	_check(condition.size() > 2 and condition[1] == 1 and condition[2] is Dictionary and [int(condition[2].get("vitality")), int(condition[2].get("hunger")), int(condition[2].get("thirst")), int(condition[2].get("cold")), int(condition[2].get("fatigue")), condition[2].get("asleep")] == [88, 40, 75, 0, 65, false], "body_condition: the six gauges")
	var added: Array = found.call("item_added")
	_check(added.size() > 2 and added[1] is Dictionary and int(added[1].get("id")) == 77 and [int(added[1].get("x")), int(added[1].get("y"))] == [1, 2] and str(added[1].get("material")) == "corpse" and int(added[1].get("mass_g")) == 60000 and added[2] == -1, "item_added: the item, its place, material and mass, no one (-1)")
	var laid := got.filter(func(g: Array) -> bool: return g[0] == "item_added" and g[1] is Dictionary and int(g[1].get("id")) == 78)
	_check(laid.size() == 1 and laid[0][2] == 4, "item_added: by the body that laid it (v31)")
	var inventory: Array = found.call("inventory")
	_check(inventory.size() > 5 and inventory[1] == 1 and inventory[2] is Dictionary and int(inventory[2].get("id")) == 5 and inventory[3] is Array and inventory[3].size() == 1 and str(inventory[3][0].get("material")) == "berries" and inventory[4] == 500 and inventory[5] == 20000, "inventory: body, held, carried, load, capacity")
	net.free()


## One of each client message, as the server expects it (its test
## `the_golden_messages_are_the_clients` keeps
## tests/fixtures/client_messages_v33.jsonl): the client builds the same
## from the same values, `stow` and `chunk_missing` included.
func _test_the_golden_client_messages_are_built_the_same() -> void:
	var messages := _golden_messages("client_messages_v33.jsonl")
	_check(messages.size() == 14, "14 golden client messages: %d" % messages.size())
	var kinds := {}
	for golden in messages:
		var kind := str(golden.get("type", ""))
		kinds[kind] = true
		var built := {}
		match kind:
			"hello":
				built = Protocol.hello("0123456789abcdef", [[3, -1, 0], [4, 7, 12]]) if golden.has("held") else Protocol.hello()
			"ping":
				built = Protocol.ping(42)
			"move_to":
				built = Protocol.move_to(3, -1)
			"eat":
				built = Protocol.eat(12)
			"pick_up":
				built = Protocol.pick_up(12)
			"drop":
				built = Protocol.drop(12)
			"hold":
				built = Protocol.hold(12)
			"stow":
				built = Protocol.stow(12)
			"drink":
				built = Protocol.drink(4, -2)
			"sleep":
				built = Protocol.sleep()
			"wake":
				built = Protocol.wake()
			"dev_teleport":
				built = Protocol.dev_teleport(1500, -2)
			"chunk_missing":
				built = Protocol.chunk_missing(3, -1)
		_check(not built.is_empty(), "the client builds a %s" % kind)
		# Both through JSON, so the numbers compare alike.
		var same := Protocol.decode(Protocol.encode(built))
		_check(same == golden, "%s is built as the server expects: %s against %s" % [kind, Protocol.encode(built), Protocol.encode(golden)])
	_check(kinds.size() == 13, "13 kinds of client message: %d" % kinds.size())


## The chunk frame the server's protocol writes (its test
## `the_golden_chunk_is_the_clients` keeps tests/fixtures/chunk_v33.bin):
## every field read back. A change of the layout on one side only breaks
## this test or the server's.
func _test_the_golden_chunk_decodes() -> void:
	var bytes := FileAccess.get_file_as_bytes("res://tests/fixtures/chunk_v33.bin")
	_check(bytes.size() == 160, "the golden chunk is there: %d bytes" % bytes.size())
	_check(Protocol.binary_kind(bytes) == Protocol.BINARY_CHUNK, "a chunk frame")
	var c := Protocol.decode_chunk(bytes, PackedStringArray(["m0", "m1", "m2", "m3", "m4"]))
	_check(not c.is_empty(), "the golden chunk decodes")
	if c.is_empty():
		return
	_check([c["x"], c["y"], c["version"]] == [3, -2, 7], "its place and version: %s" % [[c["x"], c["y"], c["version"]]])
	_check(c["tiles"] == PackedByteArray([1, 2, 3, 4, 5, 6, 1, 3, 2, 2, 1, 7, 6, 6, 6, 5]), "its tiles, a tile of marsh among them (code 7, protocol v33): %s" % c["tiles"])
	_check(c["currents"] == PackedInt32Array([0, 0, 1059, 50, 3073, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4095]), "its currents: %s" % c["currents"])
	_check(c["heights"] == PackedInt32Array([0, 1, -1, 7, 32767, -32768, 120, 121, 0, 0, 0, 0, 5, 4, 3, 2]), "its heights: %s" % c["heights"])
	_check(c["trees"] == PackedInt32Array([2, 43_999, -8_000, 0, 13_500, -5_750]), "its trees: %s" % c["trees"])
	_check(c["fruit"] == PackedByteArray([8, 3]), "their fruit, full and three eighths: %s" % c["fruit"])
	_check(c["plants"] == PackedInt32Array([11, 12_700, -4_100, 300, 14_000, -7_900]), "its plants, a kind past 255 among them: %s" % c["plants"])
	_check(c["plant_fruit"] == PackedByteArray([0, 5]), "their fruit, none and five eighths: %s" % c["plant_fruit"])
	var items: Array = c["items"]
	_check(items == [
		{"id": 281_474_976_710_698, "x": 15, "y": -7, "material": "", "mass_g": 70_123},
		{"id": 4_503_668_346_716_227, "x": 13, "y": -8, "material": "m4"},
		{"id": 4_503_668_346_717_120, "x": 15, "y": -5, "material": "m0"},
	], "its items: %s" % [items])
	for cut in [10, 30, 86, 120, bytes.size() - 1]:
		_check(Protocol.decode_chunk(bytes.slice(0, cut), PackedStringArray()).is_empty(), "a frame cut short is refused: %d bytes" % cut)
	var longer := bytes.duplicate()
	longer.append(0)
	_check(Protocol.decode_chunk(longer, PackedStringArray()).is_empty(), "a frame with bytes past it is refused")
	var dry := Protocol.decode_chunk(bytes, PackedStringArray())
	var stand := Trees.Stand.new(dry["trees"], {"oak": 2_200}, PackedStringArray(["oak", "pine", "birch"]))
	_check(Array(stand.kinds) == ["birch", "oak"] and stand.at[1] == Vector2(13_500, -5_750), "a stand reads the trees as they come")
	stand.release()



## The far view the server's protocol writes (its test
## `the_golden_far_view_is_the_clients` keeps tests/fixtures/far_v33.bin,
## protocol v30): its runs read back as the letters the JSON far view
## carried, and the net tells them as before.
func _test_the_golden_far_view_decodes() -> void:
	var bytes := FileAccess.get_file_as_bytes("res://tests/fixtures/far_v33.bin")
	_check(Protocol.binary_kind(bytes) == Protocol.BINARY_FAR_VIEW, "a far view")
	var far := Protocol.decode_far_view(bytes)
	var cells := "..gggg" + "f".repeat(130) + "wobr"
	_check(far == {"cell": 8, "x": -3, "y": 40, "width": 20, "height": 7, "cells": cells}, "every field read back: %s" % [far])
	_check(Protocol.decode_far_view(bytes.slice(0, bytes.size() - 1)).is_empty(), "a far view cut short is refused")
	_check(Protocol.decode_chunk(bytes, PackedStringArray()).is_empty(), "a far view is no chunk")
	_check(Protocol.decode_far_view(FileAccess.get_file_as_bytes("res://tests/fixtures/chunk_v33.bin")).is_empty(), "a chunk is no far view")
	var net: Node = load("res://net/client.gd").new()
	var told: Array = []
	net.far_view.connect(func(cell: int, x: int, y: int, width: int, height: int, letters: String) -> void: told.append([cell, x, y, width, height, letters]))
	net._handle_far_view(bytes)
	_check(told == [[8, -3, 40, 20, 7, cells]], "the net tells it as the JSON far view was told")
	net.free()


## A far view's bytes for `width` × `height` cells of one letter, in one
## run (the audit's `4-far-view-bomb.gd`): 22 bytes for four million cells.
func _far_view_of_one_run(width: int, height: int) -> PackedByteArray:
	var bytes := PackedByteArray()
	bytes.resize(Protocol.FAR_VIEW_HEADER)
	bytes[0] = Protocol.BINARY_FAR_VIEW
	bytes.encode_u16(2, 8)
	bytes.encode_s32(4, 0)
	bytes.encode_s32(8, 0)
	bytes.encode_u16(12, width)
	bytes.encode_u16(14, height)
	bytes.append(103) # 'g'
	var n := width * height
	while true:
		var byte := n & 0x7F
		n >>= 7
		if n > 0:
			bytes.append(byte | 0x80)
		else:
			bytes.append(byte)
			break
	return bytes


## The second security audit of 20 November 2026, C2: the far view's size
## comes from the message, and its runs were built before anything checked
## it (22 bytes into four million letters, 16 MB). The server's far view,
## 256 × 256, decodes; one cell more is refused before a run is built.
func _test_a_far_view_past_the_servers_size_is_refused_before_it_is_built() -> void:
	var whole := Protocol.decode_far_view(_far_view_of_one_run(256, 256))
	_check(whole.get("width", 0) == 256 and str(whole.get("cells", "")).length() == Protocol.FAR_VIEW_CELLS_MAX, "the server's far view decodes whole")
	_check(Protocol.decode_far_view(_far_view_of_one_run(257, 256)).is_empty(), "one cell past the server's: refused")
	var before := OS.get_static_memory_usage()
	_check(Protocol.decode_far_view(_far_view_of_one_run(2048, 2048)).is_empty(), "the audit's bomb: refused")
	_check(OS.get_static_memory_usage() - before < (1 << 20), "and nothing built for it")


## The second security audit of 20 November 2026, N5: the water detail's
## cache, saved as PNG under a `.webp` name, never loaded and was made
## again at every start. Made once here, in this run's own folder, it
## reads back from its file.
func _test_the_water_detail_cache_is_read_back_from_its_file() -> void:
	_check(ChunkView.detail_cache.begins_with(_scratch), "the tests' own folder, not the player's")
	# Made by an earlier test's water material, or here: either way kept.
	_check(ChunkView.detail_texture() != null, "the detail texture is made")
	_check(FileAccess.file_exists(ChunkView.detail_cache), "and kept")
	var back := Image.load_from_file(ProjectSettings.globalize_path(ChunkView.detail_cache))
	_check(back != null and back.get_width() == ChunkView.DETAIL_SIDE, "the file reads back as the image saved: its name says its format")


## Protocol v29 (D48): a chunk's fruit alone, its levels one digit a tree
## or a plant, goes into the frame held (so a later `chunk_same` shows
## it) and is told; the rest of the frame is untouched. A frame with
## other counts, or levels that are not levels, are refused.
func _test_a_chunks_fruit_alone_comes_into_its_frame() -> void:
	var levels := Protocol.fruit_levels("0812")
	_check(levels["ok"] and levels["levels"] == PackedByteArray([0, 8, 1, 2]), "digits read as levels: %s" % [levels])
	_check(not Protocol.fruit_levels("19")["ok"] and not Protocol.fruit_levels("1a")["ok"], "past the top level, or no digit: refused")
	_check(Protocol.fruit_levels("")["ok"], "no tree: no level")
	var bytes := FileAccess.get_file_as_bytes("res://tests/fixtures/chunk_v33.bin")
	var with := Protocol.with_fruit(bytes, PackedByteArray([1, 3]), PackedByteArray([7, 0]))
	var before := Protocol.decode_chunk(bytes, PackedStringArray())
	var after := Protocol.decode_chunk(with, PackedStringArray())
	_check(after["fruit"] == PackedByteArray([1, 3]) and after["plant_fruit"] == PackedByteArray([7, 0]), "the levels put in: %s %s" % [after.get("fruit"), after.get("plant_fruit")])
	var differ := 0
	for i in bytes.size():
		differ += int(bytes[i] != with[i])
	after["fruit"] = before["fruit"]
	after["plant_fruit"] = before["plant_fruit"]
	_check(str(after) == str(before) and differ == 3, "nothing else of the frame moved: %d bytes" % differ)
	_check(Protocol.with_fruit(bytes, PackedByteArray([1]), PackedByteArray([7, 0])).is_empty(), "another count of trees: refused")
	_check(Protocol.with_fruit(bytes, PackedByteArray([1, 3]), PackedByteArray()).is_empty(), "another count of plants: refused")
	_check(Protocol.with_fruit(bytes.slice(0, 60), PackedByteArray([1, 3]), PackedByteArray([7, 0])).is_empty(), "a frame cut short: refused")
	# The net puts them in the frame held, and tells them.
	var net: Node = load("res://net/client.gd").new()
	var told: Array = []
	net.chunk_fruit.connect(func(x: int, y: int, fruit: PackedByteArray, plant_fruit: PackedByteArray) -> void:
		told.append([x, y, fruit, plant_fruit]))
	net.frames.received(Vector2i(3, -2), bytes)
	net._handle(Protocol.decode('{"type":"chunk_fruit","x":3,"y":-2,"version":7,"trees":"13","plants":"70"}'))
	_check(told == [[3, -2, PackedByteArray([1, 3]), PackedByteArray([7, 0])]], "told: %s" % [told])
	_check(net.frames.live[Vector2i(3, -2)] == with, "the frame held carries them")
	net.free()
	# A stand shows them in place: its trees' levels set (none shown here,
	# so none drawn again).
	var trees := PackedInt32Array([0, 0, 0, 0, 4_000, 0])
	var stand := Trees.Stand.new(trees, {"wild_pear": 1_200}, PackedStringArray(["wild_pear"]), PackedByteArray([8, 3]))
	_check(stand.set_fruit(PackedByteArray([2, 3])) == 0 and stand.fruit == PackedByteArray([2, 3]), "the stand's levels moved: %s" % [stand.fruit])
	stand.release()


## A tree showing fruit (D48) is drawn bare with its fruit's sprites hung
## at its image's points: its level's share of them, the first ones
## (spread over the crown); a kind without sprites (the birch) is drawn
## bare.
func _test_a_tree_shows_its_fruit_as_sprites_at_its_points() -> void:
	_check(Trees.FRUIT_LEVELS == 8, "eight levels, as the server's")
	var shown := [0, 1, 4, 7, 8].map(func(level: int) -> int: return Trees.fruit_shown(16, level))
	_check(shown == [0, 2, 8, 14, 16], "the level's share of the points: %s" % [shown])
	_check(Trees.fruit_shown(30, 4) == 15 and Trees.fruit_shown(5, 3) == 2, "rounded: %d %d" % [Trees.fruit_shown(30, 4), Trees.fruit_shown(5, 3)])
	_check(Trees.fruit_shown(0, Trees.FRUIT_LEVELS) == 0, "no points, no fruit")
	_check(Trees.fruit_sprites("wild_pear").size() == 4 and Trees.fruit_sheet("wild_pear") != null, "the pear has four sprites in one texture")
	_check(Trees.fruit_sprites("birch").is_empty() and Trees.fruit_sheet("birch") == null, "the birch has none")
	var sheet := Trees.fruit_sheet("wild_pear")
	for r: Rect2 in Trees.fruit_sprites("wild_pear"):
		_check(Rect2(Vector2.ZERO, Vector2(sheet.get_size())).encloses(r), "a sprite inside its texture: %s" % r)
	Trees.textures("wild_pear")
	var index := Trees.image_index("wild_pear", Vector2.ZERO)
	var points := Trees.fruit_points(index)
	_check(points.size() >= 8, "the pear's image has its points: %d" % points.size())
	for p: Vector2 in points:
		_check(p.x > 0.0 and p.x < 1.0 and p.y > 0.0 and p.y < 0.8, "a point within the crown: %s" % p)
	_check(Trees.fruit_points(-1).is_empty(), "no image, no points")
	# The fruit's marker is the shader's fruit (alpha 0.79 to 0.87), never a
	# tree's (0.90 to 0.98), whatever its flags; green how high it hangs.
	for flags in 4:
		var c := Trees.fruit_marker(900.0, 0.7, Vector2(1, 2), flags)
		_check(c.a > 0.79 and c.a < 0.87 and is_equal_approx(c.g, 0.7), "a fruit's marker, flags %d: %s" % [flags, c])
		_check(c.b == Trees.marker(900.0, Vector2(1, 2), flags).b, "the fruit sways in its tree's phase")
	# Every tree's fruit, whatever it shows, is one kind (its images bare).
	var trees := PackedInt32Array([0, 0, 0, 0, 4_000, 0, 0, 8_000, 0])
	var stand := Trees.Stand.new(trees, {"wild_pear": 1_200}, PackedStringArray(["wild_pear"]), PackedByteArray([8, 3]))
	_check(Array(stand.kinds) == ["wild_pear"] and Array(stand.fruit) == [8, 3, 0], "one kind, each tree its fruit, the last none: %s %s" % [stand.kinds, stand.fruit])
	stand.release()


## A kind of tree with no images of its own yet would be drawn with its
## stand-in's, at its own height; since 18 November 2026 every kind has
## its own.
func _test_a_tree_without_images_is_drawn_with_a_stand_in() -> void:
	_check(Trees.STAND_INS.is_empty(), "no tree borrows another's images: %s" % [Trees.STAND_INS])
	for id: String in ["wild_cherry", "wild_fig", "wild_apple", "oak"]:
		_check(not Trees.paths(id).is_empty() and Trees.looks_as(id) == id, "the %s looks as itself" % id)
	var trees := PackedInt32Array([0, 0, 0, 1, 4_000, 0])
	var stand := Trees.Stand.new(trees, {"wild_fig": 2_000, "hazel": 600}, PackedStringArray(["wild_fig", "hazel"]))
	_check(Array(stand.kinds) == ["wild_fig", "hazel"], "each drawn with its own images: %s" % [stand.kinds])
	_check(stand.heights[0] == 2_000 and stand.heights[1] == 600, "each at its own height: %s" % [stand.heights])
	stand.release()

## A shrub showing berries (D48) is drawn bare with its berries' sprites
## hung at its image's points, right after it, at its scale: its level's
## share of them, the first ones, none without its data.
func _test_a_shrub_shows_its_berries_as_sprites_at_its_points() -> void:
	var flora := [
		{"id": "bramble", "name": "Bramble", "family": "shrub", "height_cm": 60},
		{"id": "elder", "name": "Elder", "family": "shrub", "height_cm": 250},
	]
	_check(ChunkView.flora_atlas() != null, "the flora's atlas loads")
	var at := Vector2(3_500, 7_500)
	var region := ChunkView.plant_region(at, flora[0])
	var variant := ChunkView.plant_variant(at, ChunkView.flora_variants("bramble").size())
	_check(ChunkView.flora_variants("bramble")[variant] == region, "a plant's variant is its region's")
	# A tiny data of its own: six points on each bramble image, two sprites.
	var images := {}
	for n in ChunkView.flora_variants("bramble").size():
		var r: Rect2 = ChunkView.flora_variants("bramble")[n]
		var points: Array = []
		for k in 6:
			points.append([r.size.x * (k + 1) / 7.0, r.size.y / 2.0])
		images["bramble_%02d" % (n + 1)] = {"image": [r.size.x, r.size.y], "points": points}
	ChunkView.set_berries({"images": images, "kinds": {"bramble": {"sprites": [[0, 0, 8, 8], [8, 0, 8, 8]]}}})
	var rect := ChunkView.plant_rect(at, flora[0], region)
	var full := ChunkView.berries_of(at, flora[0], rect, region, Trees.FRUIT_LEVELS)
	var half := ChunkView.berries_of(at, flora[0], rect, region, 4)
	_check(full.size() == 6 and half.size() == 3, "level 8, all six; level 4, the first three: %d %d" % [full.size(), half.size()])
	_check(str(half) == str(full.slice(0, 3)), "the first ones, as the full load hangs them")
	_check(ChunkView.berries_of(at, flora[0], rect, region, Trees.FRUIT_NONE).is_empty(), "none shows none")
	_check(ChunkView.berries_of(at, flora[1], rect, region, Trees.FRUIT_LEVELS).is_empty(), "a kind without data shows none")
	var scale := rect.size.y / region.size.y
	var hung := true
	for k in full.size():
		var b: Array = full[k]
		var r: Rect2 = b[0]
		var point := rect.position + Vector2(rect.size.x * (k + 1) / 7.0, rect.size.y / 2.0)
		# A sprite hangs from the middle of its top edge, flipped or not.
		var middle := r.position.x + r.size.x / 2.0
		hung = hung and is_equal_approx(middle, point.x) and is_equal_approx(r.position.y, point.y)
		hung = hung and is_equal_approx(absf(r.size.x), 8.0 * scale) and is_equal_approx(r.size.y, 8.0 * scale)
		hung = hung and b.size() == 2 and (b[1] == Rect2(0, 0, 8, 8) or b[1] == Rect2(8, 0, 8, 8))
	_check(hung, "each sprite hangs from its point at its plant's scale")
	_check(str(full) == str(ChunkView.berries_of(at, flora[0], rect, region, Trees.FRUIT_LEVELS)), "the same every time")
	# The layer draws each shrub's berries right after it, with its tint,
	# from the same atlas: every draw is [rect, atlas region, tint].
	var plants := PackedInt32Array([0, int(at.x), int(at.y), 0, 9_000, 9_000])
	var draws := ChunkView.PlantLayer.draws_of(plants, flora, PackedByteArray([8, 0]))
	var one_texture := true
	for d: Array in draws:
		one_texture = one_texture and d.size() == 3
	_check(draws.size() == 2 + 6 and one_texture and draws[0][1] == region and draws[1][1] in [Rect2(0, 0, 8, 8), Rect2(8, 0, 8, 8)] and draws[6][1] in [Rect2(0, 0, 8, 8), Rect2(8, 0, 8, 8)] and ChunkView.flora_variants("bramble").has(draws[7][1]), "a laden bramble, then its six berries, then a bare one, all from the atlas: %d" % draws.size())
	_check(ChunkView.PlantLayer.draws_of(plants, flora).size() == 2, "without fruit, bare")
	# Drawn as one triangle array: a quad a draw, in their order (each over
	# those before it), the tint as given (a small plant's is above 1), a
	# rect of negative width laid over its width from its position,
	# mirrored, as the renderer lays it.
	var atlas := Vector2(64, 32)
	var arrays := ChunkView.PlantLayer.arrays_of([[Rect2(10, 20, 8, 16), Rect2(8, 0, 8, 16), ChunkView.SMALL_LIGHT],
		[Rect2(30, 20, -4, 4), Rect2(0, 0, 8, 8), Color.WHITE]], atlas)
	var points: PackedVector2Array = arrays[0]
	var uvs: PackedVector2Array = arrays[1]
	var colours: PackedColorArray = arrays[2]
	var indices: PackedInt32Array = arrays[3]
	_check(points == PackedVector2Array([Vector2(10, 20), Vector2(18, 20), Vector2(18, 36), Vector2(10, 36), Vector2(30, 20), Vector2(34, 20), Vector2(34, 24), Vector2(30, 24)]), "each draw a quad over its rect, in order: %s" % points)
	_check(uvs.slice(0, 4) == PackedVector2Array([Vector2(0.125, 0), Vector2(0.25, 0), Vector2(0.25, 0.5), Vector2(0.125, 0.5)]), "its region of the atlas")
	_check(uvs.slice(4, 8) == PackedVector2Array([Vector2(0.125, 0), Vector2(0, 0), Vector2(0, 0.25), Vector2(0.125, 0.25)]), "a negative width mirrors the image")
	_check(colours[0] == ChunkView.SMALL_LIGHT and colours[3] == ChunkView.SMALL_LIGHT and colours[4] == Color.WHITE, "the tint kept, above 1 too")
	_check(indices == PackedInt32Array([0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]), "two triangles a quad, in the draws' order")
	_check(ChunkView.PlantLayer.arrays_of([], atlas).is_empty() and ChunkView.PlantLayer.arrays_of(draws, Vector2.ZERO).is_empty(), "nothing to draw, or no atlas: nothing")
	var layer := ChunkView.PlantLayer.new()
	ChunkView.flora_atlas()
	layer.set_plants(plants, flora, PackedByteArray([8, 0]))
	_check(layer.quads() == draws.size(), "the layer holds a quad a draw: %d" % layer.quads())
	layer.free()
	# A tall shrub among the trees keeps its berries for its canvas item.
	var tall := [{"id": "bramble", "name": "Bramble", "family": "shrub", "height_cm": 90}]
	var stand := PlantStand.new(PackedInt32Array([0, int(at.x), int(at.y)]), tall, PackedByteArray([4]))
	_check(stand.size() == 1 and (stand.berries.get(0, []) as Array).size() == 3, "a tall bramble at level 4 hangs three")
	var parent := RenderingServer.canvas_item_create()
	stand.parent = parent
	stand.show_cells(Trees.Stand.cell_range(stand.rect(0)))
	_check(stand.items.has(0), "shown with its berries")
	# Its fruit alone moves (`chunk_fruit`): its berries as a stand made
	# anew hangs them, drawn again in place.
	var item: RID = stand.items[0]
	stand.set_fruit(PackedInt32Array([0, int(at.x), int(at.y)]), tall, PackedByteArray([8]))
	var anew := PlantStand.new(PackedInt32Array([0, int(at.x), int(at.y)]), tall, PackedByteArray([8]))
	_check(str(stand.berries) == str(anew.berries) and (stand.berries[0] as Array).size() == 6 and stand.items[0] == item, "level 8 now: six, in the same canvas item")
	stand.set_fruit(PackedInt32Array([0, int(at.x), int(at.y)]), tall, PackedByteArray([0]))
	_check(stand.berries.is_empty(), "picked bare: none")
	stand.release()
	RenderingServer.free_rid(parent)
	# The game's own data, as read (none while its art is not there).
	ChunkView.read_berries()


## The shrubs' berries are sprites of the flora's atlas (audit F3,
## 19 November 2026), so a plant and its berries draw from one texture:
## each kind's sprites inside the atlas, in a block on a 64-px grid and at
## least 32 px clear of every plant's image, so no mipmap level a plant is
## read at mixes the two, and no berry sheet of their own any more.
func _test_the_berries_lie_in_the_flora_atlas_clear_of_the_plants() -> void:
	var atlas := ChunkView.flora_atlas()
	var fruit: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(ChunkView.FLORA_FRUIT))
	var plants: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(ChunkView.FLORA_RECTS))
	var whole := Rect2(Vector2.ZERO, atlas.get_size())
	var kinds: Dictionary = fruit["kinds"]
	_check(kinds.size() >= 14, "the berry kinds are there: %d" % kinds.size())
	for kind: String in kinds:
		var sprites: Array = kinds[kind]["sprites"]
		var block := Rect2()
		for r: Array in sprites:
			var sprite := Rect2(r[0], r[1], r[2], r[3])
			block = sprite if block.size == Vector2.ZERO else block.merge(sprite)
		_check(whole.encloses(block), "%s's berries lie in the atlas" % kind)
		var around := block.grow(8 + 32)
		var clear := true
		for name: String in plants:
			var p: Array = plants[name]
			clear = clear and not around.intersects(Rect2(p[0], p[1], p[2], p[3]))
		_check(clear, "%s's berries are 32 px clear of every plant" % kind)
		_check(int(block.position.x - 8) % 64 == 0 and int(block.position.y - 8) % 64 == 0, "%s's block starts on the 64-px grid: %s" % [kind, block.position])
		_check(not ResourceLoader.exists("res://art/flora/fruit/%s.webp" % kind), "%s has no sheet of its own" % kind)


## Every tree image and fruit sheet is imported compressed for the
## graphics card, with its mipmaps (as every tree before it): Godot's
## defaults for a new file are neither, four times the memory and a
## shimmer from afar (the wild cherry, the wild fig and nine fruit sheets
## came in so on 18 November 2026).
func _test_tree_images_import_compressed_with_mipmaps() -> void:
	var files: Array[String] = []
	for dir: String in [Trees.DIR, Trees.DIR.path_join("fruit"), "res://art/flora"]:
		for file in DirAccess.get_files_at(dir):
			if file.ends_with(".webp.import"):
				files.append(dir.path_join(file))
	_check(files.size() >= 31, "the trees', their fruit's images and the flora's atlas are found: %d" % files.size())
	for path in files:
		var text := FileAccess.get_file_as_string(path)
		_check(text.contains("compress/mode=2") and text.contains("mipmaps/generate=true"), "%s is compressed, with mipmaps" % path.get_file())


## Every tree image stands on its foot (no empty rows under it, so it is
## anchored where it stands) and holds no pale opaque speck of the
## background it was cut from (the birches, white of bark, aside).
func _test_tree_images_are_clean() -> void:
	var dir := DirAccess.open(Trees.DIR)
	if dir == null:
		_check(false, "the trees' folder is there")
		return
	for file in dir.get_files():
		if not file.ends_with("_summer.webp"):
			continue
		var image: Image = (load(Trees.DIR + file) as Texture2D).get_image()
		if image.is_compressed():
			image.decompress()
		var w := image.get_width()
		var h := image.get_height()
		var foot := false
		for x in w:
			if image.get_pixel(x, h - 1).a > 0.8:
				foot = true
				break
		_check(foot, "%s stands on its foot" % file)
		# Pale by nature: the birch's and the ash's bark, the linden's
		# flowers, the wild fig's smooth grey bark.
		if file.begins_with("birch") or file.begins_with("ash") or file.begins_with("linden") or file.begins_with("wild_fig"):
			continue
		# A speck is the white background left in the image: pale and
		# colourless. The light the trees are drawn with is pale too, but
		# yellow (a leaf's lit edge, about 255, 255, 220).
		var pale := 0
		for y in range(0, h, 2):
			for x in range(0, w, 2):
				var c := image.get_pixel(x, y)
				if c.a > 0.4 and minf(c.r, minf(c.g, c.b)) > 0.73 and maxf(c.r, maxf(c.g, c.b)) - minf(c.r, minf(c.g, c.b)) < 0.08:
					pale += 1
		_check(pale < 15, "%s has no pale specks: %d" % [file, pale])


## Every tree's foot (the lowest 8 % of its image) ends in one whole trunk
## base: no hole where the ground would show through (grass or an outline
## cleared from inside the trunk), and no speck or stroke apart from the
## tree (an outline left behind by grass cleared around it). Read on every
## other pixel, which still sees a hole or a stroke a few pixels wide.
func _test_tree_feet_are_whole() -> void:
	var dir := DirAccess.open(Trees.DIR)
	if dir == null:
		_check(false, "the trees' folder is there")
		return
	for file in dir.get_files():
		if not file.ends_with("_summer.webp"):
			continue
		var image: Image = (load(Trees.DIR + file) as Texture2D).get_image()
		if image.is_compressed():
			image.decompress()
		image.convert(Image.FORMAT_RGBA8)
		var data := image.get_data()
		var full_w := image.get_width()
		var full_h := image.get_height()
		var top := full_h - int(full_h * 0.08)
		# The band, every other pixel: true where the tree is.
		var w := floori(full_w / 2.0)
		var h := floori((full_h - top) / 2.0)
		var solid := PackedByteArray()
		solid.resize(w * h)
		for y in h:
			var row := (top + y * 2) * full_w
			for x in w:
				solid[y * w + x] = 1 if data[(row + x * 2) * 4 + 3] >= 128 else 0
		# Clear pixels reached from the band's edges are the background;
		# any other clear pixel is a hole.
		var outside := _reach(solid, w, h, 0, true)
		var holes := 0
		for i in w * h:
			if solid[i] == 0 and outside[i] == 0:
				holes += 1
		# Tree pixels reached from the band's top row are the tree; any
		# other is a speck apart.
		var tree := _reach(solid, w, h, 1, false)
		var specks := 0
		for i in w * h:
			if solid[i] == 1 and tree[i] == 0:
				specks += 1
		_check(holes < 5, "%s has no hole in its foot: %d" % [file, holes])
		_check(specks < 5, "%s has no speck apart from its foot: %d" % [file, specks])


## The cells of `cells` (w x h) equal to `value` reached, through cells of
## that value, from the top row, and with `all_edges` from the other three
## edges too: 1 where reached.
static func _reach(cells: PackedByteArray, w: int, h: int, value: int, all_edges: bool) -> PackedByteArray:
	var seen := PackedByteArray()
	seen.resize(w * h)
	var todo: Array[int] = []
	for x in w:
		todo.append(x)
		if all_edges:
			todo.append((h - 1) * w + x)
	if all_edges:
		for y in h:
			todo.append(y * w)
			todo.append(y * w + w - 1)
	# The background through its sides (4 neighbours), the tree through
	# its corners too (8): a thin outline running diagonally holds.
	var steps: Array[Vector2i] = [Vector2i(1, 0), Vector2i(-1, 0), Vector2i(0, 1), Vector2i(0, -1)]
	if value == 1:
		steps.append_array([Vector2i(1, 1), Vector2i(1, -1), Vector2i(-1, 1), Vector2i(-1, -1)])
	while not todo.is_empty():
		var i: int = todo.pop_back()
		if seen[i] == 1 or cells[i] != value:
			continue
		seen[i] = 1
		var x := i % w
		var y := floori(float(i) / w)
		for s in steps:
			var nx := x + s.x
			var ny := y + s.y
			if nx >= 0 and nx < w and ny >= 0 and ny < h and seen[ny * w + nx] == 0:
				todo.append(ny * w + nx)
	return seen


## The client's hash is the server's `sim::gen::hash`, bit for bit: the
## same golden values as `hash_is_pinned` in `server/sim/src/gen.rs`
## (written signed: the server's u64 in two's complement).
func _test_the_stable_hash_is_the_servers() -> void:
	_check(StableHash.of([]) == -7046029254386353131, "hash of nothing (0x9e3779b97f4a7c15)")
	_check(StableHash.of([0]) == 4184946803900360070, "hash of 0 (0x3a13eaf202632586)")
	_check(StableHash.of([1]) == -649073454667991946, "hash of 1 (0xf6fe0721c560f476)")
	_check(StableHash.of([1, 2, 3]) == -783912511994487019, "hash of 1, 2, 3 (0xf51efbb943959f15)")
	_check(StableHash.of([-1, 0x9a7c, 7]) == -8449944619587469277, "hash of u64::MAX, 0x9a7c, 7 (0x8abbc42361c40023)")
	_check(StableHash.of([1, 2]) != StableHash.of([2, 1]), "the order matters")
	var seen := {}
	for i in 2000:
		var b := StableHash.below([i, 5], 7)
		_check(b >= 0 and b < 7, "a draw below 7 is in 0..7")
		seen[b] = true
		var u := StableHash.unit([i, 9])
		_check(u >= 0.0 and u < 1.0, "a unit draw is in [0, 1)")
	_check(seen.size() == 7, "every value below 7 comes out")


## The discs of a chunk's items (branches, pebbles) are one mesh, built
## when the items change and kept across the chunk's redraws: every
## neighbour coming or going redraws a chunk, and rebuilding 64-segment
## discs each time cost seconds a teleport (10 November 2026).
func _test_the_items_mesh_is_built_once_per_change() -> void:
	var view := ChunkView.new()
	var tiles: Array = []
	for i in 16:
		tiles.append("grass")
	var looks := {"branch": Color.SADDLE_BROWN}
	var items: Array = [{"id": 1, "x": 1, "y": 2, "material": "branch"}]
	view.show_chunk(Vector2i.ZERO, 4, tiles, items, looks)
	_check(view.items_built == 1 and view._items_mesh != null, "the mesh is built when the items arrive")
	view.show_chunk(Vector2i.ZERO, 4, tiles, items.duplicate(true), looks)
	_check(view.items_built == 1, "the same items again: not built again")
	items.append({"id": 2, "x": 1, "y": 2, "material": "branch"})
	view.show_chunk(Vector2i.ZERO, 4, tiles, items, looks)
	_check(view.items_built == 2 and view._items_mesh.get_surface_count() == 1, "an item laid: built again, one surface")
	view.show_chunk(Vector2i.ZERO, 4, tiles, [], looks)
	_check(view.items_built == 3 and view._items_mesh == null, "no items left: no mesh")
	view.free()


## A chunk shown or hidden asks its eight neighbours to redraw: the queue
## holds each chunk once, hands out a few a frame within its budget (at
## least one), and forgets chunks freed meanwhile.
func _test_the_redraw_queue_holds_each_chunk_once_and_paces_itself() -> void:
	var queue := RedrawQueue.new()
	var chunks: Array = []
	for i in 5:
		chunks.append(Node.new())
	queue.add(chunks[0])
	queue.add(chunks[0])
	queue.add(chunks[1])
	_check(queue.size() == 2, "a chunk asked twice is held once")
	var slow := queue.take(2000.0, 1500.0)
	_check(slow.size() == 1 and slow[0] == chunks[0] and queue.size() == 1, "too costly for two a frame: one, the oldest first")
	for c: Node in chunks:
		queue.add(c)
	var quick := queue.take(2000.0, 100.0)
	_check(quick.size() == 5 and queue.size() == 0, "cheap redraws all fit the budget: %d" % quick.size())
	var gone := Node.new()
	queue.add(gone)
	queue.add(chunks[2])
	gone.free()
	var left := queue.take()
	_check(left == [chunks[2]] and queue.size() == 0, "a chunk freed meanwhile is dropped")
	for c: Node in chunks:
		c.free()


## Redrawn because a neighbour came or went, a chunk rebuilds its ground
## only when the tiles around it changed; redrawn for anything else, it
## keeps what it built. So a redraw never asks for more redraws: the
## queue only drains.
func _test_a_redraw_rebuilds_only_when_the_ground_around_changed() -> void:
	var tiles: Array = []
	for i in 16:
		tiles.append("grass")
	var hashes := {}
	var view := ChunkView.new()
	view.tiles_hash = func(k: Vector2i) -> int: return int(hashes.get(k, 0))
	view.show_chunk(Vector2i(400, 400), 4, tiles, [], {})
	hashes[Vector2i(100, 100)] = 7
	var alone := view._terrain_signature()
	_check(alone == view._terrain_signature(), "nothing changed around: the same signature, nothing to rebuild")
	hashes[Vector2i(101, 100)] = 9
	_check(alone != view._terrain_signature(), "a neighbour came: the signature changes, the ground rebuilds")
	hashes.erase(Vector2i(101, 100))
	_check(alone == view._terrain_signature(), "it went: back to the signature of before")
	view.free()
	TerrainGrid.clear(Vector2i(400, 400), 4)


## The development watchdog (only with --dev) reports a frame that takes
## over STALL_SECONDS, then every REPORT_EVERY, saying what the main
## thread was doing.
func _test_no_shipped_script_names_a_dev_class() -> void:
	# The export leaves dev/ out (export_presets.cfg): a shipped script that
	# named DevWatcher, SlopeOverlay or GroundLab would no longer parse there.
	_check(FileAccess.get_file_as_string("res://export_presets.cfg").contains("dev/*"), "the export leaves dev/ out")
	var names: Array[String] = []
	for file in DirAccess.get_files_at("res://dev"):
		if file.ends_with(".gd"):
			for line in FileAccess.get_file_as_string("res://dev/" + file).split("\n"):
				if line.begins_with("class_name "):
					names.append(line.substr(11).strip_edges())
	var offenders: Array[String] = []
	var todo: Array[String] = ["res://"]
	while not todo.is_empty():
		var dir: String = todo.pop_back()
		for sub in DirAccess.get_directories_at(dir):
			if not (dir == "res://" and sub in ["dev", "tests", "tools", "art"]) and not sub.begins_with("."):
				todo.append(dir + sub + "/")
		for file in DirAccess.get_files_at(dir):
			if file.ends_with(".gd"):
				var text := FileAccess.get_file_as_string(dir + file)
				for n in names:
					if text.contains(n):
						offenders.append(dir + file)
	_check(offenders.is_empty(), "shipped scripts name nothing of dev/: %s" % str(offenders))


func _test_the_watchdog_reports_a_stalled_frame() -> void:
	_check(not DevWatchdog.report_due(1.9, 0.0) and DevWatchdog.report_due(2.0, 0.0), "the first report at 2 s")
	_check(not DevWatchdog.report_due(4.0, 2.0) and DevWatchdog.report_due(5.0, 2.0), "then one every 3 s")
	var watcher := FileAccess.get_file_as_string("res://dev/watcher.gd")
	_check(not DevWatchdog.held and watcher.contains("DevWatchdog.held = true") and FileAccess.get_file_as_string("res://diag/watchdog.gd").contains("and not held:"), "the watcher's restart holds the watchdog while the project imports, so a long import is reported, never given up on")
	var line := DevWatchdog.report(2.5, 120, DevWatchdog.CHUNK_BUILD)
	_check(line.contains("2.5 s") and line.contains("frame 120") and line.contains("chunk build"), "the report says how long, which frame and what was running: %s" % line)
	_check(DevWatchdog.phase_name(99) == "?" and DevWatchdog.phase_name(DevWatchdog.NETWORK).begins_with("network messages"), "every phase has a name")
	_check(DevWatchdog.phase == DevWatchdog.ELSEWHERE, "between frames the main thread is in the engine")


## A stand of oaks and pines on a grid, as the server sends them.
func _stand_of_trees(side: int) -> Trees.Stand:
	var trees: Array = []
	for j in side:
		for i in side:
			trees.append({"at": {"x": 1_700 + 3_100 * i, "y": 2_300 + 2_900 * j}, "species": "oak" if (i + j) % 3 else "pine"})
	trees.append({"at": {"x": 9_000, "y": 9_000}, "species": "no_such_tree"})
	var stand := Trees.Stand.new(trees, {"oak": 2_200, "pine": 3_000})
	# Its images read at once, as the game's frame would within a moment.
	Trees.poll(Time.get_ticks_msec(), true)
	return stand


func _test_trees_are_drawn_only_where_the_view_reaches() -> void:
	var stand := _stand_of_trees(10)
	var parent := RenderingServer.canvas_item_create()
	stand.parent = parent
	_check(stand.size() == 101 and stand.images[100] == -1, "a kind with no image is kept, never drawn")
	# Every tree whose image meets the view has a canvas item, and only the
	# trees whose image covers a cell the view touches; the view moves.
	for seen: Rect2 in [Rect2(-300, 200, 640, 360), Rect2(-100, 400, 640, 360), Rect2(-900, -200, 2560, 1440), Rect2(5000, 5000, 100, 100), Rect2(-300, 200, 640, 360)]:
		var cells := Trees.Stand.cell_range(seen)
		stand.show_cells(cells)
		var exact := true
		for i in stand.size():
			if stand.images[i] < 0:
				exact = exact and not stand.items.has(i)
				continue
			var r := stand.rect(i)
			var near := Trees.Stand.cell_range(r).intersects(cells)
			if r.intersects(seen) and not stand.items.has(i):
				exact = false
			if stand.items.has(i) != near:
				exact = false
		_check(exact, "the trees drawn are those whose image meets the view's cells: %s" % seen)
	var big := stand.items.size()
	stand.show_cells(Trees.Stand.cell_range(Rect2(800, 260, 200, 120)))
	_check(not stand.items.is_empty() and stand.items.size() < big / 4, "a small view at the stand's corner draws a few trees: %d" % stand.items.size())
	stand.show_cells(Trees.Stand.cell_range(Rect2(5000, 5000, 100, 100)))
	_check(stand.items.is_empty(), "a view away from the stand draws none of it")
	stand.show_cells(Trees.Stand.cell_range(Rect2(-300, 200, 640, 360)))
	# Going out of view gives the canvas items back, to be used again.
	var pooled := Trees._pool.size()
	var held := stand.items.size()
	stand.show_cells(Rect2i())
	_check(stand.items.is_empty() and Trees._pool.size() == pooled + held, "out of view, the trees give their canvas items back")
	stand.show_cells(Trees.Stand.cell_range(Rect2(-300, 200, 640, 360)))
	_check(stand.items.size() == held and Trees._pool.size() == pooled, "back in view, they take them again")
	# The see-through flags are kept, drawn or not.
	stand.set_flags(3, 2)
	stand.release()
	_check(stand.items.is_empty() and stand.flags[3] == 2 and stand.refs.count(0) == stand.size(), "released, nothing is held but the flags")
	# The cells of one view less another's, without overlap or gap.
	var a := Rect2i(0, 0, 10, 8)
	for b: Rect2i in [Rect2i(3, 2, 4, 3), Rect2i(-5, -5, 8, 30), Rect2i(20, 20, 3, 3), Rect2i(0, 0, 10, 8), Rect2i()]:
		var area := 0
		var apart := true
		var parts := Trees.Stand.minus(a, b)
		for p: Rect2i in parts:
			area += p.get_area()
			apart = apart and not (b.has_area() and p.intersects(b))
			for q: Rect2i in parts:
				apart = apart and (p == q or not p.intersects(q))
		var common := a.intersection(b).get_area() if b.has_area() and a.intersects(b) else 0
		_check(apart and area + common == a.get_area(), "a view less another: %s less %s" % [a, b])
	RenderingServer.free_rid(parent)


func _test_tall_plants_are_drawn_only_where_the_view_reaches() -> void:
	var flora := [
		{"id": "bramble", "name": "Bramble", "family": "shrub", "height_cm": 90},
		{"id": "porcini", "name": "Porcini", "family": "mushroom", "height_cm": 15},
	]
	# A field of brambles and mushrooms, and a kind unknown, as a chunk
	# brings them (kind, x, y).
	var plants := PackedInt32Array()
	var kept: Array = []
	for j in 12:
		for i in 12:
			var k := 0 if (i + j) % 3 else 1
			var at := Vector2(1_100 + 2_300 * i, 900 + 2_100 * j)
			plants.append_array([k, int(at.x), int(at.y)])
			if k == 0:
				kept.append(at)
	plants.append_array([7, 5_000, 5_000])
	var stand := PlantStand.new(plants, flora)
	_check(stand.size() == kept.size() and stand.size() == 96, "only the tall plants of a known kind are kept, in the server's order: %d" % stand.size())
	var placed := true
	for i in stand.size():
		var at: Vector2 = kept[i]
		var region := ChunkView.plant_region(at, flora[0])
		placed = placed and stand.feet[i] == Iso.point_to_screen(at) and stand.region(i) == region and stand.rect(i) == ChunkView.plant_rect(at, flora[0], region)
	_check(placed, "each tall plant keeps its foot, its image and its rectangle, as its node had")
	var parent := RenderingServer.canvas_item_create()
	stand.parent = parent
	for seen: Rect2 in [Rect2(-300, 200, 640, 360), Rect2(-100, 400, 640, 360), Rect2(-900, -200, 2560, 1440), Rect2(5000, 5000, 100, 100), Rect2(-300, 200, 640, 360)]:
		var cells := Trees.Stand.cell_range(seen)
		stand.show_cells(cells)
		var exact := true
		for i in stand.size():
			var r := stand.rect(i)
			if r.intersects(seen) and not stand.items.has(i):
				exact = false
			if stand.items.has(i) != Trees.Stand.cell_range(r).intersects(cells):
				exact = false
		_check(exact, "the tall plants drawn are those whose image meets the view's cells: %s" % seen)
	_check(not stand.items.is_empty() and stand.items.size() < stand.size(), "a view on part of the field draws part of it: %d" % stand.items.size())
	var pooled := Trees._pool.size()
	var held := stand.items.size()
	stand.show_cells(Rect2i())
	_check(stand.items.is_empty() and Trees._pool.size() == pooled + held, "out of view, the tall plants give their canvas items back")
	stand.show_cells(Trees.Stand.cell_range(Rect2(-300, 200, 640, 360)))
	stand.release()
	_check(stand.items.is_empty() and stand.refs.count(0) == stand.size() and stand.shown == Rect2i(), "released, nothing is held")
	_check(PlantStand.new(PackedInt32Array([1, 100, 100]), flora).size() == 0, "a chunk of mushrooms has no tall plant")
	RenderingServer.free_rid(parent)


func _test_tree_shadows_are_sixteen_sided() -> void:
	# A shadow's rim: sixteen vertices round the ellipse, the polygon's area
	# the ellipse's within 2 %.
	for size: Vector2 in [Vector2(200, 97), Vector2(58, 29), Vector2(10, 10)]:
		var centre := Vector2(31, -12)
		var rim := Trees.shadow_polygon(centre, size)
		var area := 0.0
		for j in rim.size():
			area += rim[j].cross(rim[(j + 1) % rim.size()])
		area = absf(area) / 2.0
		var ellipse := PI * size.x * size.y / 4.0
		_check(rim.size() == 16 and absf(area / ellipse - 1.0) < 0.02, "a shadow is 16-sided, its area the ellipse's: %d vertices, %.4f" % [rim.size(), area / ellipse])
	# Two shadows a tree, each its middle, its knee ring and its rim, in one
	# triangle array; opaque in the middle, clear at the rim.
	var rects: Array[Rect2] = [Rect2(-50, -300, 100, 300), Rect2(400, -100, 60, 180)]
	var mesh := Trees.shadow_mesh(rects, PackedVector2Array([Vector2(0, 0), Vector2(430, 80)]))
	var points: PackedVector2Array = mesh[0]
	var colours: PackedColorArray = mesh[1]
	var indices: PackedInt32Array = mesh[2]
	_check(points.size() == 4 * 33 and colours.size() == points.size() and indices.size() == 4 * 48 * 3, "two shadows a tree, 33 vertices and 48 triangles each")
	_check(is_equal_approx(colours[0].a, Trees.CROWN_SHADE) and is_equal_approx(colours[33].a, Trees.FOOT_SHADE) and colours[32].a == 0.0, "dark in the middle, clear at the rim")


func _test_trees_sort_with_bodies_by_their_foot() -> void:
	# The renderer sorts trees, tall plants and bodies by the point their
	# canvas item stands on (y-sort): a tree's is its foot, the bottom
	# middle of its image, so a body behind it (less x + y) is drawn first
	# and hidden, one in front drawn over it.
	var stand := _stand_of_trees(3)
	for i in stand.size() - 1:
		var foot := Iso.point_to_screen(stand.at[i])
		var r := stand.rect(i)
		_check(is_equal_approx(r.end.y, foot.y) and absf(r.get_center().x - foot.x) < 0.01, "tree %d's image stands on its foot" % i)
		var behind := Iso.point_to_screen(stand.at[i] - Vector2(450, 450))
		var front := Iso.point_to_screen(stand.at[i] + Vector2(450, 450))
		_check(behind.y < foot.y and front.y > foot.y and r.has_point(behind - Vector2(0, 30)), "a body behind tree %d sorts before it, one in front after" % i)
	# Each tree's canvas item hangs from the stand's y-sorted node, at its
	# foot, ordered as the server sent the trees when two feet tie.
	var holder := Node2D.new()
	holder.y_sort_enabled = true
	stand.parent = holder.get_canvas_item()
	stand.show_cells(Trees.Stand.cell_range(Rect2(-2000, -2000, 4000, 4000)))
	_check(stand.items.size() == stand.size() - 1, "every tree in view has its canvas item")
	stand.release()
	holder.free()
	Trees.free_pool()
	_check(Trees._pool.is_empty(), "the pool is freed with the world")



## The bounds of the chunks held are kept as chunks come and go, never
## found again over every key unless one at the edge went.
func _test_the_bounds_held_are_kept_as_chunks_come_and_go() -> void:
	var ledger := ViewLedger.new()
	var chunks := {}
	_check(ledger.bounds(chunks) == Rect2i(), "nothing held: empty bounds")
	for key: Vector2i in [Vector2i(3, 3), Vector2i(5, 4), Vector2i(4, 6), Vector2i(7, 7)]:
		chunks[key] = true
		ledger.hold(key)
	_check(ledger.bounds(chunks) == Rect2i(3, 3, 5, 5) and not ledger.held_stale, "four chunks: the bounds grew to them")
	chunks.erase(Vector2i(5, 4))
	ledger.drop(Vector2i(5, 4))
	_check(not ledger.held_stale and ledger.bounds(chunks) == Rect2i(3, 3, 5, 5), "one inside went: nothing to find again")
	chunks.erase(Vector2i(7, 7))
	ledger.drop(Vector2i(7, 7))
	_check(ledger.held_stale and ledger.bounds(chunks) == Rect2i(3, 3, 2, 4) and not ledger.held_stale, "the corner went: found again, narrower")
	_check(ledger.bounds(chunks) == Iso.chunk_bounds(chunks.keys()), "the same bounds as over every key")


## A slow drag trembled: the picture is laid on whole screen pixels, so
## every layer rounds the same way as the view moves.
func _test_a_drag_is_smoothed_and_the_view_laid_on_whole_pixels() -> void:
	for at: Vector2 in [Vector2(10.3, -4.71), Vector2(1234.567, 89.01), Vector2(-0.49, 0.51)]:
		for scale: float in [0.4 * 1.92, 1.0, 2.5 * 1.92]:
			var shown := (at + ViewLedger.snapped_offset(at, scale)) * scale
			_check(shown.is_equal_approx(shown.round()), "laid on a whole pixel: %s at %s" % [at, scale])
			_check(ViewLedger.snapped_offset(at, scale).length() * scale <= 0.71, "never more than half a pixel off")


## A chunk's ground is worked out on a worker (GroundBuild) and laid on
## the main thread the same, bit for bit, as built in line; the grounds
## done are laid nearest the camera first, as many a frame as fit the
## budget but at least one; a chunk freed with its ground under way lets
## the task finish on its own (C3).
func _test_grounds_built_on_workers_are_laid_nearest_first_within_the_budget() -> void:
	var was: Array = ChunkView.waiting
	ChunkView.waiting = []
	# Room on the workers for the four below (a test machine may have few
	# threads: the turns are tested on their own).
	var was_at_once := ChunkView.builds_at_once
	ChunkView.builds_at_once = 8
	var map_size := WaterMeshes.map_size
	WaterMeshes.map_size = Vector2i(1024, 1024)
	var tiles: Array = []
	for y in 32:
		for x in 32:
			tiles.append("forest" if x < 10 else ("water" if x >= 24 else "grass"))
	# In line, then on a worker, the same chunk: the same ground.
	var origin := Vector2i(320, 320)
	var inline := ChunkView.new()
	inline.show_chunk(origin, 32, tiles, [], {})
	inline._draw_ground_layers()
	var index_inline: Array = []
	for y in 33:
		for x in 33:
			index_inline.append(GroundIndex.at(origin + Vector2i(x, y)))
	var worked := ChunkView.new()
	worked.show_chunk(origin, 32, tiles, [], {})
	GroundIndex.write(origin, 32, PackedByteArray(range(32 * 32).map(func(_i: int) -> int: return 0)), PackedByteArray(range(33 * 33).map(func(_i: int) -> int: return 0)))
	worked.start_build()
	_check(ChunkView.waiting.has(worked) and not worked.is_built(), "started: waiting, not built yet")
	while not worked.ground_ready():
		OS.delay_msec(1)
	_check(ChunkView.lay_ready(0, Iso.tile_to_screen(336, 336)) == 1 and worked.is_built() and not ChunkView.waiting.has(worked), "done: laid, no longer waiting")
	var index_worked: Array = []
	for y in 33:
		for x in 33:
			index_worked.append(GroundIndex.at(origin + Vector2i(x, y)))
	_check(index_worked == index_inline, "the ground index the same as built in line")
	_check(worked._flats.size() == inline._flats.size() and worked._decor_cache.size() == inline._decor_cache.size(), "the same flat tiles and decorations")
	var meshes := func(view: ChunkView) -> Array:
		var out: Array = []
		for canvas: ChunkView.WaterCanvas in view._water_canvases():
			out.append(canvas.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX] if canvas.mesh != null else null)
		return out
	_check(meshes.call(worked) == meshes.call(inline) and meshes.call(worked)[0] != null, "the same water meshes")
	worked.start_build()
	_check(not ChunkView.waiting.has(worked), "laid and nothing changed around: nothing more to build")
	inline.free()
	worked.free()
	# Four chunks done at once: the nearest the camera laid first, one
	# when the budget is spent at once, then the rest.
	var views: Array = []
	for at: Vector2i in [Vector2i(160, 96), Vector2i(96, 128), Vector2i(64, 64), Vector2i(128, 96)]:
		var view := ChunkView.new()
		view.show_chunk(at, 32, tiles, [], {})
		view.start_build()
		views.append(view)
	_check(ChunkView.waiting.size() == 4, "four grounds on the workers")
	while not views.all(func(v: ChunkView) -> bool: return v.ground_ready()):
		OS.delay_msec(1)
	var camera := Iso.tile_to_screen(100, 140)
	_check(ChunkView.lay_ready(0, camera) == 1 and (views[1] as ChunkView).is_built() and ChunkView.waiting.size() == 3, "no budget: one laid, the nearest")
	_check(ChunkView.lay_ready(1_000_000, camera) == 3 and views.all(func(v: ChunkView) -> bool: return v.is_built()) and ChunkView.waiting.is_empty(), "budget enough: the rest laid")
	_check(ChunkView.lay_ready(0, camera) == 0, "nothing done: nothing laid")
	# Freed with its ground under way: the task finishes on its own.
	var gone := ChunkView.new()
	gone.show_chunk(Vector2i(192, 192), 32, tiles, [], {})
	gone.start_build()
	gone.free()
	_check(ChunkView.waiting.is_empty() and ChunkView._orphans.size() == 1, "freed: no longer waiting, its task left to finish")
	var waited := 0
	while not ChunkView._orphans.is_empty() and waited < 5000:
		ChunkView.lay_ready(0, camera)
		OS.delay_msec(1)
		waited += 1
	_check(ChunkView._orphans.is_empty(), "and forgotten once done")
	for view: ChunkView in views:
		view.free()
	for at: Vector2i in [origin, Vector2i(160, 96), Vector2i(96, 128), Vector2i(64, 64), Vector2i(128, 96), Vector2i(192, 192)]:
		TerrainGrid.clear(at, 32)
	WaterMeshes.map_size = map_size
	ChunkView.waiting = was
	ChunkView.builds_at_once = was_at_once


## At most ChunkView.builds_at_once grounds are on the workers, the
## screen's own aside (given out at once): the others wait their turn and
## are given out nearest the camera first, or at once when the screen
## reaches them (`hurry`); one drawn before its turn is worked out in
## line, the same; one dropped before its turn
## costs no task, and a worker skips a ground dropped before it started;
## quitting waits for every ground on the workers (audit F6: the main
## thread waited 20 s behind every ground and every dropped one).
func _test_grounds_wait_their_turn_and_quitting_waits_for_them() -> void:
	var was: Array = ChunkView.waiting
	var was_at_once := ChunkView.builds_at_once
	ChunkView.waiting = []
	ChunkView.builds_at_once = 1
	var map_size := WaterMeshes.map_size
	WaterMeshes.map_size = Vector2i(1024, 1024)
	var tiles: Array = []
	for y in 32:
		for x in 32:
			tiles.append("forest" if x < 10 else ("water" if x >= 24 else "grass"))
	var make := func(at: Vector2i) -> ChunkView:
		var view := ChunkView.new()
		view.show_chunk(at, 32, tiles, [], {})
		return view
	ChunkView.lay_ready(0, Vector2.ZERO)
	var first: ChunkView = make.call(Vector2i(64, 64))
	var second: ChunkView = make.call(Vector2i(160, 96))
	var third: ChunkView = make.call(Vector2i(96, 128))
	for view: ChunkView in [first, second, third]:
		view.start_build()
	_check(first._task >= 0 and second._task < 0 and third._task < 0 and ChunkView._turns.size() == 2 and ChunkView.waiting.size() == 3, "one ground on a worker, two waiting their turn")
	var screen: ChunkView = make.call(Vector2i(192, 192))
	screen.build_at_once = true
	screen.start_build()
	_check(screen._task >= 0, "the screen's own given out at once")
	# Reached by the screen before its turn: worked out here, the same as
	# built in line.
	var inline: ChunkView = make.call(Vector2i(96, 128))
	inline._draw_ground_layers()
	third._lay_task()
	_check(third.is_built() and not ChunkView._turns.has(third) and not ChunkView.waiting.has(third), "before its turn: worked out in line and laid")
	_check(third._flats.size() == inline._flats.size() and third._decor_cache.size() == inline._decor_cache.size(), "the same flat tiles and decorations")
	var orphans := ChunkView._orphans.size()
	second.free()
	_check(ChunkView._turns.is_empty() and ChunkView._orphans.size() == orphans and ChunkView.waiting.size() == 2, "freed before its turn: forgotten, no task")
	# The turns go nearest the camera first.
	first._lay_task()
	screen._lay_task()
	var busy: ChunkView = make.call(Vector2i(320, 320))
	var far: ChunkView = make.call(Vector2i(32, 32))
	var near: ChunkView = make.call(Vector2i(256, 256))
	for view: ChunkView in [busy, far, near]:
		view.start_build()
	_check(busy._task >= 0 and far._task < 0 and near._task < 0, "the worker busy: two waiting their turn")
	while not busy.ground_ready():
		OS.delay_msec(1)
	_check(ChunkView.lay_ready(1_000_000, Iso.tile_to_screen(270, 270)) == 1 and busy.is_built(), "the done one laid")
	_check(near._task >= 0 and far._task < 0, "and the nearest given out next")
	far.hurry()
	_check(far._task >= 0 and far.build_at_once and ChunkView._turns.is_empty(), "the screen reaching one: given out at once, past its turn")
	# A worker skips a ground dropped before it started.
	var input := inline._gather(true)
	var dropped := ChunkView.GroundTask.new()
	dropped.dropped = true
	ChunkView._work(input, dropped)
	var kept := ChunkView.GroundTask.new()
	ChunkView._work(input, kept)
	_check(dropped.out.is_empty() and not dropped.started and kept.started and kept.out.size() == 1, "a dropped ground skipped, a kept one worked out")
	# Quitting: every ground on the workers waited for, the turns forgotten.
	_check(ChunkView.finish_all() >= 1, "quitting waits for the ground on a worker")
	_check(ChunkView.waiting.is_empty() and ChunkView._turns.is_empty() and ChunkView._orphans.is_empty() and near._task < 0 and far._task < 0, "nothing left under way")
	for view: ChunkView in [first, third, screen, inline, busy, far, near]:
		view.free()
	for at: Vector2i in [Vector2i(64, 64), Vector2i(160, 96), Vector2i(96, 128), Vector2i(192, 192), Vector2i(320, 320), Vector2i(32, 32), Vector2i(256, 256)]:
		TerrainGrid.clear(at, 32)
	WaterMeshes.map_size = map_size
	ChunkView.waiting = was
	ChunkView.builds_at_once = was_at_once


## The camera's reach is the screen and a margin of chunks that grows as
## the zoom pulls back (the grounds are laid before the screen gets
## there); a new margin moves the reach even if the screen stayed (C3).
func _test_the_reach_s_margin_grows_as_the_zoom_pulls_back() -> void:
	_check(ViewLedger.margin_for(2.5) == 1 and ViewLedger.margin_for(1.5) == 1, "close up: a chunk")
	_check(ViewLedger.margin_for(1.0) == 2 and ViewLedger.margin_for(0.7) == 2, "the middle zooms: two")
	_check(ViewLedger.margin_for(0.4) == 3 and ViewLedger.margin_for(0.25) == 3, "pulled back: three")
	var ledger := ViewLedger.new()
	ledger.chunk_size = 32
	var bounds := Rect2i(0, 0, 40, 40)
	var screen := Rect2(Iso.tile_to_screen(640, 640) - Vector2(960, 540), Vector2(1920, 1080))
	_check(ledger.see(screen, 1), "seen")
	var one := ledger.chunks_touching(ledger.reach, bounds).size()
	_check(not ledger.see(screen, 1) and ledger.see(screen, 3), "the same screen with a wider margin: moved")
	var three := ledger.chunks_touching(ledger.reach, bounds).size()
	_check(three > one and ledger.reach.encloses(ledger.shown), "a wider margin reaches more chunks: %d -> %d" % [one, three])
	var keys: Array[Vector2i] = [Vector2i(25, 25), Vector2i(20, 20), Vector2i(22, 20)]
	_check(ViewLedger.nearest_first(keys, ledger, screen.get_center()) == [Vector2i(20, 20), Vector2i(22, 20), Vector2i(25, 25)], "the margin built nearest the screen's middle first")
	# Built within the budget counted from the first build, and at least
	# one a frame: with no budget left, one a frame, nearest first, then
	# none left (at zoom 0.4 sorting the margin alone took the budget, none
	# was ever built and the reach was planned again every frame, F4).
	var built: Array[Vector2i] = []
	var build := func(key: Vector2i) -> void: built.append(key)
	var left := [] as Array[Vector2i]
	left.assign(keys)
	var frames := 0
	while frames < 10:
		frames += 1
		var more := ledger.build_paced(left, screen.get_center(), 0, build)
		left.assign(keys.filter(func(k: Vector2i) -> bool: return not built.has(k)))
		if not more:
			break
	_check(built == [Vector2i(20, 20), Vector2i(22, 20), Vector2i(25, 25)] and frames == 3, "with no budget, one chunk a frame, nearest first, then done: %s in %d frames" % [built, frames])
	built.clear()
	_check(not ledger.build_paced(keys, screen.get_center(), 1_000_000, build) and built.size() == 3, "within the budget, all of them at once")


## The fog's uniforms go to the graphics card only when their value
## changes: as the body walks, the limit's two corners, nothing else.
func _test_the_fog_uniforms_are_sent_only_when_they_change() -> void:
	var far := FarView.new()
	far._ready()
	far.set_held(Vector2(10, 10), Vector2(500, 500), 24.0, 0.7, 0.7, 14.0)
	far.set_cover(Vector2(30, 30), Vector2(480, 480), 35.0, 0.7, 29.0)
	_check(far.uniforms_sent == 12, "the first time, every uniform: %d" % far.uniforms_sent)
	far.set_held(Vector2(10, 10), Vector2(500, 500), 24.0, 0.7, 0.7, 14.0)
	far.set_cover(Vector2(30, 30), Vector2(480, 480), 35.0, 0.7, 29.0)
	_check(far.uniforms_sent == 12, "the same again: none")
	far.set_held(Vector2(11, 10), Vector2(501, 500), 24.0, 0.7, 0.7, 14.0)
	far.set_cover(Vector2(31, 30), Vector2(481, 480), 35.0, 0.7, 29.0)
	_check(far.uniforms_sent == 16, "a tile east: the four corners, nothing else: %d" % far.uniforms_sent)
	far.free()


## A chunk whose neighbour came or went redraws at once when the camera
## can reach it, and waits for the camera otherwise.
func _test_a_redraw_past_the_cameras_reach_waits_for_the_camera() -> void:
	var ledger := ViewLedger.new()
	ledger.chunk_size = 4
	var near := Node.new()
	var key := Vector2i(11, 10)
	_check(not ledger.within_reach(key), "nothing seen yet: nothing within reach")
	ledger.mark_stale(near, key)
	_check(ledger.wake().is_empty() and ledger.stale.get(near) == key, "past the reach: marked, not woken")
	var rect := ledger.chunk_rect(key)
	_check(ledger.see(Rect2(rect.end + Vector2(1000, 1000), Vector2(100, 100))) and ledger.wake().is_empty(), "the screen moved, still a few chunks away: not woken")
	_check(not ledger.see(Rect2(rect.end + Vector2(1000, 1000), Vector2(100, 100))), "the same screen: nothing to look at")
	ledger.see(Rect2(rect.end + Vector2(10, 10), Vector2(100, 100)))
	_check(ledger.within_reach(key) and ledger.wake() == [near] and ledger.stale.is_empty(), "the camera within a chunk: woken, once")
	var gone := Node.new()
	ledger.mark_stale(gone, key)
	gone.free()
	_check(ledger.wake().is_empty() and ledger.stale.is_empty(), "a view freed meanwhile is forgotten")
	near.free()


## The chunks the camera's reach touches are found exactly, row by row:
## the same as asking each chunk (ViewLedger.touches), and the same as
## cutting the chunk's diamond of ground with the rectangle.
func _test_the_chunks_the_camera_reaches_are_found_exactly() -> void:
	var ledger := ViewLedger.new()
	ledger.chunk_size = 8
	var bounds := Rect2i(2, 2, 12, 12)
	var rng := RandomNumberGenerator.new()
	rng.seed = 11
	var agreed := 0
	var touched := 0
	for trial in 40:
		var centre := Iso.tile_to_screen(rng.randi_range(16, 112), rng.randi_range(16, 112)) + Vector2(rng.randf_range(-40, 40), rng.randf_range(-40, 40))
		var size := Vector2(rng.randf_range(10, 900), rng.randf_range(10, 500))
		var rect := Rect2(centre - size / 2.0, size)
		var found := ledger.chunks_touching(rect, bounds)
		var each: Array[Vector2i] = []
		for y in range(bounds.position.y, bounds.end.y):
			for x in range(bounds.position.x, bounds.end.x):
				var key := Vector2i(x, y)
				# The diamond of the chunk's ground: its tiles' diamonds start
				# half a tile before their centre (ChunkView.GroundCanvas).
				var lo := key * ledger.chunk_size
				var hi := lo + Vector2i(ledger.chunk_size, ledger.chunk_size)
				var up := Vector2(0, -Iso.TILE_H / 2.0)
				var diamond := PackedVector2Array([Iso.tile_to_screen(lo.x, lo.y) + up, Iso.tile_to_screen(hi.x, lo.y) + up, Iso.tile_to_screen(hi.x, hi.y) + up, Iso.tile_to_screen(lo.x, hi.y) + up])
				var corners := PackedVector2Array([rect.position, Vector2(rect.end.x, rect.position.y), rect.end, Vector2(rect.position.x, rect.end.y)])
				var area := 0.0
				for part: PackedVector2Array in Geometry2D.intersect_polygons(diamond, corners):
					area += _polygon_area(part)
				var cut := area > 1e-3
				if ledger.touches(rect, key) == cut:
					agreed += 1
				if ledger.touches(rect, key):
					each.append(key)
		touched += each.size()
		_check(found == each, "trial %d: the rows give what each chunk says: %s vs %s" % [trial, found, each])
	_check(agreed == 40 * 144, "the chunk touches the rectangle exactly when its diamond cuts it: %d of %d agree" % [agreed, 40 * 144])
	_check(touched > 40, "the trials touched chunks: %d" % touched)
	_check(ledger.chunks_touching(Rect2(), bounds).is_empty() and ledger.chunks_touching(Rect2(0, 0, 10, 10), Rect2i()).is_empty(), "no rectangle or no bounds: nothing")
	_check(ledger.chunks_touching(Rect2(-100000, -100000, 10, 10), bounds).is_empty(), "a rectangle far outside the bounds: nothing")


static func _polygon_area(points: PackedVector2Array) -> float:
	var twice := 0.0
	for i in points.size():
		var a := points[i]
		var b := points[(i + 1) % points.size()]
		twice += a.x * b.y - b.x * a.y
	return absf(twice) / 2.0


## A chunk held is built when the camera's reach touches it, at once
## when the screen may show it (its ground, or what stands on it), paced
## in the margin around; released after the grace once the reach left
## it; and the reach coming back within the grace builds nothing twice,
## so the camera jittering on an edge costs nothing (C1, C5).
func _test_a_chunk_is_built_when_the_reach_touches_it_and_released_after_the_grace() -> void:
	var ledger := ViewLedger.new()
	ledger.chunk_size = 32
	var held := {}
	for y in 10:
		for x in 10:
			held[Vector2i(x, y)] = true
			ledger.hold(Vector2i(x, y))
	var centre := Iso.tile_to_screen(5 * 32 + 16, 5 * 32 + 16)
	var screen := Rect2(centre - Vector2(10, 10), Vector2(20, 20))
	_check(ledger.plan(0, held)["at_once"].is_empty(), "nothing seen yet: nothing to build")
	_check(ledger.see(screen) and not ledger.see(screen), "the screen moved, then stayed")
	var plan: Dictionary = ledger.plan(1000, held)
	var at_once: Array = plan["at_once"]
	var paced: Array = plan["paced"]
	_check(at_once.has(Vector2i(5, 5)) and at_once.has(Vector2i(4, 4)), "the chunk under the screen and the one above, whose trees may reach it: at once")
	_check(not at_once.has(Vector2i(6, 6)) and paced.has(Vector2i(6, 6)), "the chunk below, a chunk away: in the margin, paced")
	_check(not at_once.has(Vector2i(9, 9)) and not paced.has(Vector2i(9, 9)), "a chunk far off: not built")
	for key: Vector2i in at_once:
		_check(ledger.touches(ledger.shown, key) and ledger.within_reach(key), "at once: the screen may show it")
	for key: Vector2i in paced:
		_check(not ledger.touches(ledger.shown, key) and ledger.within_reach(key), "paced: in the reach, past what the screen may show")
	_check(plan["release"].is_empty() and ledger.leaving.is_empty(), "nothing built yet: nothing leaving")
	var built: Array = at_once + paced
	for key: Vector2i in built:
		ledger.mark_built(key)
	plan = ledger.plan(1100, held)
	_check(plan["at_once"].is_empty() and plan["paced"].is_empty() and plan["release"].is_empty() and ledger.leaving.is_empty(), "built: nothing more to do")
	ledger.mark_released(Vector2i(4, 4))
	_check(ledger.plan(1100, held)["at_once"] == [Vector2i(4, 4)], "a chunk released while in reach is asked for again")
	ledger.mark_built(Vector2i(4, 4))
	# The camera goes far away: the built chunks start their grace.
	var away := Rect2(Iso.tile_to_screen(16, 16) - Vector2(10, 10), Vector2(20, 20))
	ledger.see(away)
	plan = ledger.plan(2000, held)
	_check(plan["release"].is_empty() and ledger.leaving.size() == built.size() and int(ledger.leaving[Vector2i(5, 5)]) == 2000, "away: every built chunk leaving, none released yet")
	_check(plan["at_once"].has(Vector2i(0, 0)), "the chunk under the camera there: at once")
	# Back within the grace: nothing to build, the grace cancelled.
	ledger.see(screen)
	plan = ledger.plan(2500, held)
	_check(plan["at_once"].is_empty() and plan["paced"].is_empty() and plan["release"].is_empty(), "back within the grace: nothing built twice")
	_check(not ledger.leaving.has(Vector2i(5, 5)) and not ledger.leaving.has(Vector2i(6, 6)), "the chunks the reach came back to keep their nodes")
	# Away for good: released once the grace is over, not before.
	ledger.see(away)
	ledger.plan(3000, held)
	_check(ledger.plan(3000 + ViewLedger.RELEASE_GRACE_MSEC - 1, held)["release"].is_empty(), "a moment before the grace is over: kept")
	var release: Array = ledger.plan(3000 + ViewLedger.RELEASE_GRACE_MSEC, held)["release"]
	_check(release.size() == built.size() and release.has(Vector2i(5, 5)), "the grace over: every chunk the reach left is released")
	for key: Vector2i in release:
		ledger.mark_released(key)
	_check(ledger.leaving.is_empty() and not ledger.built.has(Vector2i(5, 5)), "released: no longer built nor leaving")
	# Only what is held is built: a chunk the server never sent is skipped.
	held.erase(Vector2i(0, 0))
	_check(not ledger.plan(6000, held)["at_once"].has(Vector2i(0, 0)), "a chunk not held is never built")


## What lies behind the mouse among the items is looked for again only
## when the mouse or the items held changed.
func _test_the_depth_behind_the_mouse_is_found_again_only_when_it_may_change() -> void:
	var ledger := ViewLedger.new()
	var items := {Vector2i(6, 6): [{"id": 1, "x": 201, "y": 201, "material": "branch"}]}
	var mouse := Iso.point_to_screen(Vector2(201_500, 201_500))
	_check(ledger.items_depth_near(items, 1, mouse, 76.8) == 403_000.0, "an item under the mouse: its depth")
	items[Vector2i(6, 6)].append({"id": 2, "x": 200, "y": 200, "material": "branch"})
	_check(ledger.items_depth_near(items, 1, mouse, 76.8) == 403_000.0, "the same mouse and version: not looked for again")
	_check(ledger.items_depth_near(items, 2, mouse, 76.8) == 401_000.0, "an item laid (a new version): looked for again, the farther one found")
	_check(ledger.items_depth_near(items, 2, mouse + Vector2(400, 0), 76.8) == INF, "away from them all: nothing")
## A veil's ring leaves a hole only where the haze is exactly nothing
## (fog.gdshader: the noise moves its distance by at most half a tile,
## so the hole's vertices lie at least half a tile inside), and its
## triangles share every inner edge by index, so no pixel is drawn twice
## nor missed along a seam.
func _test_the_fog_rings_leave_only_what_is_clear() -> void:
	var cases := [
		# [held, corner]: the view's own veils, a corner larger than the half
		# size, no corner, a narrow strip, and a limit with no room at all.
		[Rect2(Vector2(1037.3, 500.7), Vector2(476, 476)), 14.0],
		[Rect2(Vector2(1052.3, 515.7), Vector2(506, 506)), 29.0],
		[Rect2(Vector2(10, 10), Vector2(40, 60)), 100.0],
		[Rect2(Vector2(10, 10), Vector2(40, 60)), 0.0],
		[Rect2(Vector2(0, 0), Vector2(3, 200)), 64.0],
		[Rect2(Vector2(0, 0), Vector2(1, 1)), 64.0],
	]
	for c: Array in cases:
		var held: Rect2 = c[0]
		var corner: float = c[1]
		var outer := held.grow(FarView.VEIL_REACH)
		var mesh := FarView.ring(outer, held, corner, FarView.HOLE_INSET)
		var points: PackedVector2Array = mesh["points"]
		var indices: PackedInt32Array = mesh["indices"]
		if held.size.x <= 2.0 * FarView.HOLE_INSET or held.size.y <= 2.0 * FarView.HOLE_INSET:
			_check(points.size() == 4 and indices.size() == 6, "no room for a hole: a plain quad (%s)" % held)
			continue
		_check(points.size() == 12 and indices.size() == 36, "12 vertices, 12 triangles (%s)" % held)
		var worst := -INF
		for i in range(4, 12):
			worst = maxf(worst, FarView.fog_distance(points[i], held.position, held.end, corner))
		_check(worst <= -0.5, "every hole vertex is where the veil is 0: sdf %.3f at %s corner %s" % [worst, held, corner])
		# Along each hole edge too (the chord of an arc lies inside it).
		for i in range(4, 12):
			var a := points[i]
			var b := points[4 + (i - 4 + 1) % 8]
			for k in range(1, 8):
				var t := a.lerp(b, k / 8.0)
				worst = maxf(worst, FarView.fog_distance(t, held.position, held.end, corner))
		_check(worst <= -0.5, "every point of the hole's edges is where the veil is 0: sdf %.3f (%s)" % [worst, held])
		var edges := {}
		for t in range(0, indices.size(), 3):
			for e in 3:
				var u := indices[t + e]
				var v := indices[t + (e + 1) % 3]
				var edge := Vector2i(mini(u, v), maxi(u, v))
				edges[edge] = int(edges.get(edge, 0)) + 1
		var once := 0
		var twice := 0
		for edge: Vector2i in edges:
			var outer_edge := edge.x < 4 and edge.y < 4
			var hole_edge := edge.x >= 4 and edge.y >= 4
			if edges[edge] == 1:
				once += 1
				_check(outer_edge or hole_edge, "an edge drawn once is on the outer contour or the hole: %s" % edge)
			elif edges[edge] == 2:
				twice += 1
				_check(not outer_edge and not hole_edge, "an edge drawn twice is between two triangles: %s" % edge)
			else:
				_check(false, "an edge drawn %d times: %s" % [edges[edge], edge])
		_check(once == 12 and twice == 12, "12 contour edges, 12 shared edges: %d, %d" % [once, twice])
	# The quad: no texture needed, the veils exist without the far view.
	var veils := FarView.new()
	veils._ready()
	_check(veils.ring_builds() == [0, 0], "no ring before the ground held is known")
	veils.free()


## A veil's ring is built when the ground held or its corner moves, and
## never otherwise: the shader's values may be set again as often as
## WorldView likes.
func _test_the_fog_rings_are_built_when_the_ground_moves() -> void:
	var veils := FarView.new()
	veils._ready()
	veils.set_held(Vector2(100, 100), Vector2(600, 600), 50.0, 0.7, 0.7, 14.0)
	veils.set_cover(Vector2(85, 85), Vector2(615, 615), 35.0, 0.7, 29.0)
	_check(veils.ring_builds() == [1, 1], "a ring each once the ground held is known: %s" % str(veils.ring_builds()))
	veils.set_held(Vector2(100, 100), Vector2(600, 600), 50.0, 0.7, 0.7, 14.0)
	veils.set_cover(Vector2(85, 85), Vector2(615, 615), 35.0, 0.7, 29.0)
	_check(veils.ring_builds() == [1, 1], "the same ground again: nothing built")
	veils.set_held(Vector2(101, 100), Vector2(601, 600), 50.0, 0.7, 0.7, 14.0)
	_check(veils.ring_builds() == [2, 1], "the ground a tile east: the haze's ring built again, the cover's not")
	veils.set_cover(Vector2(85, 85), Vector2(615, 615), 35.0, 0.7, 30.0)
	_check(veils.ring_builds() == [2, 2], "another corner: the cover's ring built again")
	veils.free()


## The far view is drawn with a hole under the view's limit only when
## every chunk under it is held and built, none is waiting to build and
## none is missing from the bounds held; and only from the frame after.
func _test_the_far_view_leaves_its_hole_only_under_built_ground() -> void:
	var chunks := {}
	var held := {}
	for y in range(3, 8):
		for x in range(3, 8):
			var chunk := ChunkView.new()
			chunk._last_signature = 1
			chunks[Vector2i(x, y)] = chunk
			held[Vector2i(x, y)] = true
	var bounds := Rect2i(3, 3, 5, 5)
	var limit := Rect2(Vector2(140.5, 130.25), Vector2(80, 90))
	# The chunks the screen shows: three under the limit, one outside it.
	var shown: Array[Vector2i] = [Vector2i(4, 4), Vector2i(5, 5), Vector2i(6, 6), Vector2i(3, 3)]
	_check(FarView.limit_built(limit, chunks, held, bounds, 32, shown), "all built under the limit: the hole may be left")
	chunks[Vector2i(6, 6)]._last_signature = 0
	_check(not FarView.limit_built(limit, chunks, held, bounds, 32, shown), "a chunk shown under the limit not built: no hole")
	chunks[Vector2i(6, 6)].build_at_once = true
	_check(FarView.limit_built(limit, chunks, held, bounds, 32, shown), "a chunk shown under the limit that builds this frame: the hole may be left")
	chunks[Vector2i(6, 6)].build_at_once = false
	var unbuilt: ChunkView = chunks[Vector2i(6, 6)]
	chunks.erase(Vector2i(6, 6))
	_check(not FarView.limit_built(limit, chunks, held, bounds, 32, shown), "a chunk shown under the limit with no view (C1, data only): no hole")
	chunks[Vector2i(6, 6)] = unbuilt
	unbuilt._last_signature = 1
	chunks[Vector2i(3, 3)]._last_signature = 0
	_check(FarView.limit_built(limit, chunks, held, bounds, 32, shown), "a chunk not built outside the limit: the hole may be left")
	var unseen: ChunkView = chunks[Vector2i(5, 4)]
	chunks.erase(Vector2i(5, 4))
	_check(FarView.limit_built(limit, chunks, held, bounds, 32, shown), "a chunk under the limit the screen does not show, not built (C1): the hole may be left")
	chunks[Vector2i(5, 4)] = unseen
	_check(not FarView.limit_built(Rect2(Vector2(96, 96), Vector2(100, 100)), chunks, held, bounds, 32, shown), "the limit touching that chunk's last tile: no hole")
	held.erase(Vector2i(7, 3))
	_check(not FarView.limit_built(limit, chunks, held, bounds, 32, shown), "a chunk missing from the bounds held: no hole")
	_check(not FarView.limit_built(limit, chunks, {}, Rect2i(), 32, shown), "nothing held: no hole")
	for chunk: ChunkView in chunks.values():
		chunk.free()
	_check(not FarView.hole_drawn(true, 10, 10) and FarView.hole_drawn(true, 10, 11) and not FarView.hole_drawn(false, 10, 11), "the hole is drawn from the frame after it is complete")
	# The far view's own ring: the hole is the limit, no corner, no inset.
	var mesh := FarView.ring(Rect2(Vector2(-1000, -1000), Vector2(2048, 2048)), limit, 0.0, 0.0)
	_check((mesh["points"] as PackedVector2Array).size() == 12 and (mesh["indices"] as PackedInt32Array).size() == 36, "the far view's ring has the same form")
	_check((FarView.ring(Rect2(Vector2(0, 0), Vector2(10, 10)), limit, 0.0, 0.0)["points"] as PackedVector2Array).size() == 4, "a hole outside the far view: the plain quad")


## The water meshes (WaterMeshes): every water tile of a chunk is covered
## once, by the water mesh or the bank mesh; the bank mesh lies only along
## the line between water and land; the arrays are whole.
func _test_the_water_meshes_cover_the_water_once() -> void:
	# A river six tiles wide, x in [40, 46), crossing the chunk (32, 0).
	var river := func(t: Vector2i) -> String: return "water" if t.x >= 40 and t.x < 46 else "grass"
	var runs := func(_t: Vector2i) -> Vector2: return Vector2(0.0, 0.5)
	var lo := Vector2i(32, 0)
	var size := 32
	var prepared := WaterMeshes.prepare(WaterMeshes.block_of(river, lo, size), lo, size, runs)
	_check(not prepared.is_empty(), "a block with water prepares")
	var out: Array = []
	WaterMeshes.build(prepared, out)
	var classes: PackedByteArray = out[2]
	# Cell (i, j) spans the tile centres (i, j) to (i + 1, j + 1) of the
	# chunk: the four cells around a water tile's centre cover it, each by
	# one mesh.
	var missed := 0
	var twice := 0
	for y in range(1, size - 1):
		for x in range(1, size - 1):
			if river.call(lo + Vector2i(x, y)) != "water":
				continue
			for c: Vector2i in [Vector2i(x - 1, y - 1), Vector2i(x, y - 1), Vector2i(x - 1, y), Vector2i(x, y)]:
				var k := classes[c.y * size + c.x]
				if k == 0:
					missed += 1
				elif k != 1 and k != 2:
					twice += 1
	_check(missed == 0 and twice == 0, "every water tile is covered once: %d quarters missed, %d odd" % [missed, twice])
	# Bank cells only along the line: the cells between the tile centres
	# 36 and 37 (3 tiles from the water) carry nothing, the cell across
	# the line (39 to 40) the bank, the river's middle (42 to 43) the water.
	_check(classes[10 * size + (36 - 32)] == 0, "far from the water, no cell: %d" % classes[10 * size + 4])
	_check(classes[10 * size + (39 - 32)] == 2, "across the line, a bank cell: %d" % classes[10 * size + 7])
	_check(classes[10 * size + (42 - 32)] == 1, "in the middle of the river, a water cell: %d" % classes[10 * size + 10])
	var water: Dictionary = out[0]
	var bank: Dictionary = out[1]
	for mesh: Dictionary in [water, bank]:
		var points: PackedVector2Array = mesh["points"]
		var uvs: PackedVector2Array = mesh["uvs"]
		var ok := (uvs.is_empty() if mesh == water else points.size() == uvs.size()) and points.size() == (mesh["colours"] as PackedColorArray).size()
		var indices: PackedInt32Array = mesh["indices"]
		var strip: PackedInt32Array = mesh["strip"]
		ok = ok and indices.size() % 3 == 0 and strip.size() >= 4
		for i in indices:
			if i < 0 or i >= points.size():
				ok = false
		for i in strip:
			if i < 0 or i >= points.size():
				ok = false
		_check(ok, "the mesh's arrays are whole (%d points, %d strip indices, %d indices)" % [points.size(), strip.size(), indices.size()])
	# The water mesh carries the current: the colour's green is the y
	# component, 0.5 m/s over 2 either way.
	var colours: PackedColorArray = water["colours"]
	var points: PackedVector2Array = water["points"]
	var middle := points.find(WaterMeshes.to_screen(Vector2(43.0, 16.0)))
	_check(middle >= 0 and absf(colours[middle].g - 0.625) < 0.01 and absf(colours[middle].r - 0.5) < 0.01, "the vertices carry the current: %s" % (colours[middle] if middle >= 0 else Color.BLACK))
	_check(middle >= 0 and absf(colours[middle].b - clampf(3.0 / WaterMeshes.DEPTH_TILES, 0.0, 1.0)) < 0.1, "and the depth, three tiles from either bank: %s" % (colours[middle] if middle >= 0 else Color.BLACK))
	# A block without water prepares to nothing.
	var land := func(_t: Vector2i) -> String: return "grass"
	_check(WaterMeshes.prepare(WaterMeshes.block_of(land, lo, size), lo, size, runs).is_empty(), "a dry block has no meshes")


## Two chunks side by side build the same values for the lattice points
## they share, to the bit: no seam.
func _test_the_water_meshes_join_across_chunks() -> void:
	# A river running east, y in [10, 16), bending a tile at x = 70, with
	# a ford at the border between the chunks (32, 0) and (64, 0).
	var river := func(t: Vector2i) -> String:
		var top := 10 if t.x < 70 else 11
		if t.y >= top and t.y < top + 6:
			return "ford" if t.x >= 60 and t.x < 68 else "water"
		return "grass"
	var runs := func(t: Vector2i) -> Vector2: return Vector2(0.3 + 0.01 * t.x, 0.0)
	var meshes: Array = []
	for lo: Vector2i in [Vector2i(32, 0), Vector2i(64, 0)]:
		var out: Array = []
		WaterMeshes.build(WaterMeshes.prepare(WaterMeshes.block_of(river, lo, 32), lo, 32, runs), out)
		meshes.append(out)
	var shared := 0
	var differ := 0
	for m in 2:
		var a: Dictionary = meshes[0][m]
		var b: Dictionary = meshes[1][m]
		if a.is_empty() or b.is_empty():
			continue
		var by_point: Dictionary = {}
		var pa: PackedVector2Array = a["points"]
		for i in pa.size():
			by_point[pa[i]] = i
		var pb: PackedVector2Array = b["points"]
		for j in pb.size():
			if not by_point.has(pb[j]):
				continue
			var i: int = by_point[pb[j]]
			shared += 1
			var auv: PackedVector2Array = a["uvs"]
			var buv: PackedVector2Array = b["uvs"]
			if (not auv.is_empty() and auv[i] != buv[j]) or (a["colours"] as PackedColorArray)[i] != (b["colours"] as PackedColorArray)[j]:
				differ += 1
	_check(shared >= 20 and differ == 0, "the chunks share %d vertices on their border, %d differ" % [shared, differ])


## The bank mesh carries the distance to the water's line as the field
## measured it: zero on the line, the tiles inland, a step smoothed.
func _test_the_water_meshes_measure_the_bank() -> void:
	var stepped := func(t: Vector2i) -> String: return "water" if t.x >= (40 if t.y < 16 else 41) else "grass"
	var lo := Vector2i(32, 0)
	var out: Array = []
	WaterMeshes.build(WaterMeshes.prepare(WaterMeshes.block_of(stepped, lo, 32), lo, 32, Callable()), out)
	var d: PackedFloat32Array = out[3]
	var l := WaterMeshes.PX * 32 + 6
	# Lattice point a lies a / PX - 0.25 tiles from the chunk's first tile.
	var at := func(x: float, y: float) -> float:
		var a := int(round((x - lo.x + 0.25) * WaterMeshes.PX))
		var b := int(round((y - lo.y + 0.25) * WaterMeshes.PX))
		return d[b * l + a]
	_check(absf(at.call(40.0, 8.0)) < 0.15, "the edge at x = 40: %f" % at.call(40.0, 8.0))
	_check(absf(at.call(38.5, 8.0) - 1.5) < 0.2, "1.5 tiles inland: %f" % at.call(38.5, 8.0))
	_check(absf(at.call(41.5, 8.0) + 1.5) < 0.2, "1.5 tiles out in the water: %f" % at.call(41.5, 8.0))
	_check(absf(at.call(40.5, 16.0)) < 0.25, "the step is smoothed: %f at its middle" % at.call(40.5, 16.0))
	# The bank's vertices carry it: a vertex of the bank mesh at (40, 8)
	# has a distance near zero and a width within the bank's dials.
	var bank: Dictionary = out[1]
	var points: PackedVector2Array = bank["points"]
	var uvs: PackedVector2Array = bank["uvs"]
	var found := -1
	for i in points.size():
		if points[i] == WaterMeshes.to_screen(Vector2(40.0, 8.0)):
			found = i
	_check(found >= 0 and absf(uvs[found].x) < 0.15 and uvs[found].y >= 0.0 and uvs[found].y <= WaterMeshes.WIDTH_MAX * WaterMeshes.BEACH_WIDE + 0.001, "a bank vertex on the line: %s" % (uvs[found] if found >= 0 else Vector2.INF))
	_check(absf(WaterMeshes.probit(0.975) - 1.96) < 0.01, "the inverse normal curve: %f" % WaterMeshes.probit(0.975))
	# A ford is water for the bank, and the water mesh carries it.
	var forded := func(t: Vector2i) -> String: return "ford" if t.x >= 40 and t.x < 60 and t.y >= 8 and t.y < 24 else ("water" if t.x >= 40 and t.x < 60 else "grass")
	var fout: Array = []
	WaterMeshes.build(WaterMeshes.prepare(WaterMeshes.block_of(forded, lo, 32), lo, 32, Callable()), fout)
	var fd: PackedFloat32Array = fout[3]
	_check(fd[int(round((16.0 + 0.25) * WaterMeshes.PX)) * l + int(round((50.0 - lo.x + 0.25) * WaterMeshes.PX))] < -1.0, "a ford is water for the bank")
	var fwater: Dictionary = fout[0]
	var fpoints: PackedVector2Array = fwater["points"]
	var fcolours: PackedColorArray = fwater["colours"]
	var inside := fpoints.find(WaterMeshes.to_screen(Vector2(50.0, 16.0)))
	var away := fpoints.find(WaterMeshes.to_screen(Vector2(50.0, 30.0)))
	_check(inside >= 0 and fcolours[inside].a > 0.7, "inside the ford the vertices carry it: %s" % (fcolours[inside] if inside >= 0 else Color.BLACK))
	_check(away >= 0 and fcolours[away].a < 0.05, "deep water away from the ford carries none: %s" % (fcolours[away] if away >= 0 else Color.BLACK))


## The lattice point a vertex of a water mesh stands at (the inverse of
## WaterMeshes.to_screen, for the chunk at `lo`).
func _lattice_of(point: Vector2, lo: Vector2i) -> Vector2i:
	var wx := point.x / Iso.TILE_W + (point.y + Iso.TILE_H / 2.0) / Iso.TILE_H
	var wy := (point.y + Iso.TILE_H / 2.0) / Iso.TILE_H - point.x / Iso.TILE_W
	return Vector2i(roundi((wx - lo.x + 0.25) * WaterMeshes.PX), roundi((wy - lo.y + 0.25) * WaterMeshes.PX))


## The deep water is merged into half-tile quads where nothing varies,
## without a T-junction: a merged quad's edge beside a finer quad keeps
## the vertex in its middle; the chunk's own edge keeps every lattice
## point, so the neighbouring chunk joins it; the bank stays fine.
func _test_the_water_meshes_merge_the_deep_water() -> void:
	# A river twenty tiles wide, x in [40, 60), crossing the chunk (32, 0),
	# running south.
	var river := func(t: Vector2i) -> String: return "water" if t.x >= 40 and t.x < 60 else "grass"
	var runs := func(_t: Vector2i) -> Vector2: return Vector2(0.0, 0.5)
	var lo := Vector2i(32, 0)
	var out: Array = []
	WaterMeshes.build(WaterMeshes.prepare(WaterMeshes.block_of(river, lo, 32), lo, 32, runs), out)
	var classes: PackedByteArray = out[2]
	var deep := 0
	for k in classes:
		if k == 1:
			deep += 1
	var water: Dictionary = out[0]
	var points: PackedVector2Array = water["points"]
	var indices: PackedInt32Array = water["indices"]
	var strip: PackedInt32Array = water["strip"]
	# A strip draws a triangle an index past its first two (the joins'
	# flat ones counted too): with the fans, well under the unmerged count.
	var triangles := indices.size() / 3 + strip.size() - 2
	_check(deep > 300 and triangles < deep * 32 / 2, "the deep water is merged: %d triangles for %d deep cells (%d unmerged)" % [triangles, deep, deep * 32])
	_check(int(water["bytes"]) == points.size() * WaterMeshes.WATER_VERTEX_BYTES + (indices.size() + strip.size()) * WaterMeshes.INDEX_BYTES, "the bytes counted: %d" % int(water["bytes"]))
	_check(int(water["bytes_before"]) > 3 * int(water["bytes"]), "well under what the same cells weighed before: %d of %d" % [int(water["bytes"]), int(water["bytes_before"])])
	var lattice: Dictionary = {}
	for i in points.size():
		lattice[_lattice_of(points[i], lo)] = i
	var t_junctions := 0
	var long_edges := 0
	for k in range(0, indices.size(), 3):
		for e in 3:
			var a: Vector2i = _lattice_of(points[indices[k + e]], lo)
			var b: Vector2i = _lattice_of(points[indices[k + (e + 1) % 3]], lo)
			var step := b - a
			if (absi(step.x) == 2 and step.y == 0) or (absi(step.y) == 2 and step.x == 0):
				long_edges += 1
				if lattice.has(a + step / 2):
					t_junctions += 1
	_check(long_edges > 0 and t_junctions == 0, "no merged edge passes a finer quad's vertex: %d of %d" % [t_junctions, long_edges])
	# The chunk's edge keeps every lattice point of the deep rows.
	var on_edge: Array = []
	for at: Vector2i in lattice:
		if at.y == 3:
			on_edge.append(at.x)
	on_edge.sort()
	var gaps := 0
	for i in range(1, on_edge.size()):
		if on_edge[i] - on_edge[i - 1] != 1:
			gaps += 1
	_check(on_edge.size() > 60 and gaps == 0, "the chunk's edge keeps its fine vertices: %d points, %d gaps" % [on_edge.size(), gaps])
	# The bank mesh stays fine: all of it one strip of quarter quads, no
	# step of the strip longer than a lattice step but at the joins
	# between runs (a repeated index, then the next run's first).
	var bank: Dictionary = out[1]
	var bpoints: PackedVector2Array = bank["points"]
	var bstrip: PackedInt32Array = bank["strip"]
	var long_bank := 0
	for k in range(1, bstrip.size()):
		if bstrip[k] == bstrip[k - 1] or (k >= 2 and bstrip[k - 1] == bstrip[k - 2]):
			continue
		var step: Vector2i = _lattice_of(bpoints[bstrip[k]], lo) - _lattice_of(bpoints[bstrip[k - 1]], lo)
		if absi(step.x) > 1 or absi(step.y) > 1:
			long_bank += 1
	_check((bank["indices"] as PackedInt32Array).is_empty() and bstrip.size() > 100 and long_bank == 0, "the bank mesh stays at a quarter tile: %d long steps in a strip of %d" % [long_bank, bstrip.size()])
	# Where the current twists within a tile (the four tiles around a
	# point running two ways), the quads stay fine: fewer cells merge. (A
	# current that only shears is linear between tile centres and merges
	# as a still one does.)
	var swings := func(t: Vector2i) -> Vector2: return Vector2(1.0 if (t.x < 50) == (t.y < 16) else -1.0, 0.5)
	var sout: Array = []
	WaterMeshes.build(WaterMeshes.prepare(WaterMeshes.block_of(river, lo, 32), lo, 32, swings), sout)
	var stwisted: int = (sout[0]["strip"] as PackedInt32Array).size()
	_check(stwisted > strip.size(), "a varying current keeps more quads: %d > %d strip indices" % [stwisted, strip.size()])


## A brook's water runs as its own tiles say: each vertex of its ribbon
## carries the current of the tile under it, never an average over the
## tiles around, so the legs of a tight meander, two tiles apart and
## running opposite ways, each keep their own way; at the mouth the
## ribbon fades out where the river's water begins.
func _test_a_brooks_current_is_its_tiles_own() -> void:
	# Grass, a river east of x = 30, and a brook from a spring at (5, 10)
	# east, back west two rows down, then east again to the river: three
	# legs with one tile of grass between them.
	var path: Array[Vector2i] = []
	for x in range(5, 13):
		path.append(Vector2i(x, 10))
	path.append(Vector2i(12, 11))
	for x in range(12, 5, -1):
		path.append(Vector2i(x, 12))
	path.append(Vector2i(6, 13))
	for x in range(6, 30):
		path.append(Vector2i(x, 14))
	var brook: Dictionary = {}
	var current: Dictionary = {}
	for k in path.size():
		brook[path[k]] = true
		var next: Vector2i = path[k + 1] if k + 1 < path.size() else path[k] + Vector2i(1, 0)
		current[path[k]] = Vector2(next - path[k]).normalized() * 0.3
	var terrain := func(t: Vector2i) -> String:
		if brook.has(t):
			return "brook"
		return "water" if t.x >= 30 else "grass"
	var current_at := func(t: Vector2i) -> Vector2: return current.get(t, Vector2.ZERO)
	var lo := Vector2i.ZERO
	var size := 32
	var prepared := WaterMeshes.prepare(WaterMeshes.block_of(terrain, lo, size), lo, size, current_at)
	var to_river := func(p: Vector2) -> float: return WaterMeshes.distance_at(prepared, p)
	var lines := BrookLines.lay(terrain, lo - Vector2i(BrookLines.MARGIN, BrookLines.MARGIN), lo + Vector2i(size + BrookLines.MARGIN, size + BrookLines.MARGIN))
	_check(lines.size() == 1 and (lines[0]["ends"] as Array).has("spring") and (lines[0]["ends"] as Array).has("mouth"), "one brook from its spring to its mouth: %s" % [lines.map(func(l: Dictionary) -> Array: return l["ends"])])
	var line: Dictionary = lines[0]
	var pts: PackedVector2Array = line["pts"]
	var earth: PackedFloat32Array = line["earth"]
	# The line's course from the spring to the mouth, whichever way its
	# points are ordered.
	var sign := 1.0 if (line["ends"] as Array)[0] == "spring" else -1.0
	var mesh := BrookLines.mesh([line], lo, lo + Vector2i(size, size), current_at, to_river)
	var points: PackedVector2Array = mesh["points"]
	var colours: PackedColorArray = mesh["colours"]
	var uvs: PackedVector2Array = mesh["uvs"]
	var indices: PackedInt32Array = mesh["indices"]
	# (A band folded at a tight corner is not drawn, as before: this
	# meander turns on a tile.)
	_check(points.size() >= 4 * (pts.size() - 1) / 2 and points.size() % 4 == 0 and indices.size() == points.size() / 4 * 6, "a band of four vertices a segment: %d vertices, %d indices for %d points" % [points.size(), indices.size(), pts.size()])
	_check(uvs.size() == points.size() and colours.size() == points.size(), "every vertex carries its lateral place and its colour")
	# Across each band, the two edges lie on opposite sides of the axis
	# (the shader draws from the distance to it) and carry the same
	# half-width.
	var one_sided := 0
	for k in range(0, points.size(), 4):
		if uvs[k].x <= 0.0 or uvs[k + 1].x <= 0.0 or uvs[k + 2].x >= 0.0 or uvs[k + 3].x >= 0.0 or uvs[k].y != uvs[k + 3].y or uvs[k].y < 0.0:
			one_sided += 1
	_check(one_sided == 0, "%d bands do not straddle their brook's axis" % one_sided)
	# Every vertex's flow runs along the brook's course, at its tile's own
	# pace: the vertices of segment i belong to points i and i + 1.
	var against := 0
	var slowed := 0
	var at := 0
	var segment := 0
	var flows := BrookLines.flows_of(line, current_at)
	while at + 3 < points.size():
		# Find the segment this band belongs to: its first vertex lies at
		# point i's left edge.
		while segment < pts.size() - 1 and BrookLines.to_screen(pts[segment] + BrookLines._normal(pts, segment) * ((line["widths"] as PackedFloat32Array)[segment] / 2.0 + BrookLines.SHADER_MARGIN)) != points[at]:
			segment += 1
		var along := (pts[segment + 1] - pts[segment]).normalized() * sign
		for k in 4:
			var c := colours[at + k]
			var flow := Vector2(c.r * 2.0 - 1.0, c.g * 2.0 - 1.0) * WaterMeshes.FLOW_MAX
			if flow.dot(along) <= 0.0:
				against += 1
			if absf(flow.length() - 0.3) > 2.0 * WaterMeshes.FLOW_MAX / 255.0:
				slowed += 1
		at += 4
	_check(segment < pts.size() - 1, "every band found its segment")
	_check(against == 0, "%d vertices run against the brook's course" % against)
	_check(slowed == 0, "%d vertices run at another pace than their tile's 0.3 m/s" % slowed)
	# The tiles' own currents, not a mean: at the middle of the west leg
	# the point's flow is west, at the legs beside it east.
	var west := 0
	var east := 0
	for i in pts.size():
		if earth[i] == 0.0:
			continue
		var tile := Vector2i(roundi(pts[i].x), roundi(pts[i].y))
		if tile.y == 12 and tile.x >= 8 and tile.x <= 10:
			west += 1 if flows[i].x < -0.29 else 0
		elif (tile.y == 10 or tile.y == 14) and tile.x >= 8 and tile.x <= 10:
			east += 1 if flows[i].x > 0.29 else 0
	_check(west >= 3 and east >= 6, "the legs keep their own way: %d points west on the middle leg, %d east beside it" % [west, east])
	# The mouth: full on the land, gone in the river's water.
	var mouth_full := 0
	var mouth_gone := 0
	var mouth_half := 0
	for i in points.size():
		var p := pts[0]
		var world := Vector2(points[i].x / Iso.TILE_W + (points[i].y + Iso.TILE_H / 2.0) / Iso.TILE_H, (points[i].y + Iso.TILE_H / 2.0) / Iso.TILE_H - points[i].x / Iso.TILE_W)
		p = world
		var d: float = to_river.call(p)
		if d > 0.3:
			if colours[i].b > 0.99:
				mouth_full += 1
		elif d < -0.6:
			if colours[i].b < 0.01:
				mouth_gone += 1
			else:
				mouth_half += 1
	_check(mouth_full > 100 and mouth_gone > 4 and mouth_half == 0, "the brook is whole on the land (%d vertices) and gone in the river's water (%d gone, %d not): its mouth fades on the river's line" % [mouth_full, mouth_gone, mouth_half])
	# The same brook drawn from its mouth to its spring runs the same way:
	# the flow comes from the tiles, never from the order of the line.
	var reversed := line.duplicate()
	for key: String in ["pts", "widths", "alphas", "earth"]:
		var arr: Variant = line[key].duplicate()
		arr.reverse()
		reversed[key] = arr
	var ends: Array = (line["ends"] as Array).duplicate()
	ends.reverse()
	reversed["ends"] = ends
	var back := BrookLines.mesh([reversed], lo, lo + Vector2i(size, size), current_at, to_river)
	var by_point: Dictionary = {}
	for i in points.size():
		by_point[points[i]] = colours[i]
	var bpoints: PackedVector2Array = back["points"]
	var bcolours: PackedColorArray = back["colours"]
	var differ := 0
	for i in bpoints.size():
		if not by_point.has(bpoints[i]) or by_point[bpoints[i]] != bcolours[i]:
			differ += 1
	_check(bpoints.size() == points.size() and differ == 0, "drawn mouth to spring, the brook's vertices carry the same flow and fade: %d of %d differ" % [differ, bpoints.size()])
## The images of a kind of tree are read when a stand first holds it and
## freed after the grace once no stand holds it (weight rule 4): the
## holds follow the stands' making and release, parked ones included (a
## parked stand is not released); a stand made while its images are read
## shows nothing until they are in, then exactly what it would have.
func _test_tree_images_follow_the_stands_that_hold_them() -> void:
	var now := Time.get_ticks_msec()
	# Every kind out of memory to start from, whatever the tests before held.
	Trees.unload_all()
	_check(not Trees.loaded("oak") and Trees.holds("oak") == 0, "nothing held, nothing in memory")
	var trees: Array = []
	for i in 6:
		trees.append({"at": {"x": 1_700 + 3_100 * i, "y": 2_300}, "species": "oak" if i % 2 else "pine"})
	var first := Trees.Stand.new(trees, {"oak": 2_200, "pine": 3_000})
	_check(Trees.holds("oak") == 1 and Trees.holds("pine") == 1, "a stand holds its kinds")
	_check(not first.built and first.images.count(-1) == first.size(), "made while its images are read, the stand shows no tree")
	first.parent = RenderingServer.canvas_item_create()
	first.show_cells(Trees.Stand.cell_range(Rect2(-4000, -4000, 8000, 8000)))
	_check(first.items.is_empty(), "no tree gets a canvas item before its image is in")
	Trees.poll(now, true)
	_check(Trees.loaded("oak") and Trees.loaded("pine") and first.built, "the images in, the stand is built")
	_check(first.items.size() == first.size(), "and shows at once the trees the view asked for meanwhile")
	var same := Trees.Stand.new(trees, {"oak": 2_200, "pine": 3_000})
	_check(same.built and same.rects == first.rects and same.images == first.images, "a stand made with its kinds in memory is built at once, the same")
	_check(Trees.holds("oak") == 2, "two stands hold the oak")
	same.release()
	first.release()
	var grace := int(Trees.UNLOAD_GRACE_S * 1000.0)
	var released := Time.get_ticks_msec()
	_check(Trees.holds("oak") == 0 and Trees.loaded("oak"), "both released: nothing holds the oak, its images stay for the grace")
	Trees.poll(released + grace - 1)
	_check(Trees.loaded("oak") and Trees.loaded("pine"), "within the grace, both stay")
	var third := Trees.Stand.new([trees[1]], {"oak": 2_200})
	Trees.poll(released + grace + 1)
	_check(Trees.loaded("oak") and not Trees.loaded("pine"), "after the grace, the pine (held by no stand) is freed and the oak (held again) kept")
	var slot := third.images[0]
	third.release()
	released = Time.get_ticks_msec()
	Trees.poll(released + grace - 1)
	_check(Trees.loaded("oak"), "released again: kept until a new grace is over")
	Trees.poll(released + grace + 1)
	_check(not Trees.loaded("oak") and Trees.image(slot) == null, "then the oak's images are freed, their slots emptied")
	var again := Trees.Stand.new([trees[1]], {"oak": 2_200})
	Trees.poll(now, true)
	_check(again.built and again.images[0] == slot and Trees.image(slot) != null, "held again, the images come back in the same slots")
	again.release()
	RenderingServer.free_rid(first.parent)
	Trees.free_pool()
	Trees.unload_all()
	_check(Trees.memory().is_empty(), "the world going, every image is freed at once")


## A tree image is held without its finest mip level (its own BC7 blocks,
## a quarter of its weight) unless a tree of its kind is shown at a zoom
## where the card may read that level; it gets it then, keeping its
## texture (the trees drawn need no new drawing), and gives it up
## FINE_GRACE_S after it is no longer needed, zoomed out or out of view.
func _test_tree_images_hold_their_finest_level_only_up_close() -> void:
	# The levels are the imported texture's own blocks.
	var path := Trees.paths("oak")[0]
	var whole := Trees.read_image(path, 0)
	var coarse := Trees.read_image(path, Trees.COARSE)
	_check(whole.has("image") and coarse.has("image"), "an oak image is read from its imported file, whole and without its finest level")
	if not whole.has("image") or not coarse.has("image"):
		return
	var imported := (load(path) as Texture2D)
	var a: Image = whole["image"]
	var b: Image = coarse["image"]
	_check(a.get_data() == imported.get_image().get_data(), "read whole, it is the imported texture, block for block")
	_check(b.get_width() == a.get_width() / 2 and b.get_height() == a.get_height() / 2 and b.get_data() == a.get_data().slice(a.get_data().size() - b.get_data().size()), "read without its finest level, it is the whole one's chain from its second level")
	_check(whole["size"] == Vector2i(imported.get_width(), imported.get_height()) and coarse["size"] == whole["size"], "both report the imported texture's size")
	_check(int(coarse["bytes"]) * 4 < int(whole["bytes"]) * 1.01 and int(coarse["bytes"]) * 4 > int(whole["bytes"]) * 0.99, "without its finest level it weighs a quarter: %d against %d" % [coarse["bytes"], whole["bytes"]])
	# The rule: on the lead's screen (canvas stretched 2.4 times), every
	# kind is read whole from zoom 0.8 on and never at 0.6 and below, as
	# the card picks its levels (the measured threshold, about 0.73).
	var text := FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://").path_join("../content/species.ron"))
	var re := RegEx.new()
	re.compile("id: \"([a-z_]+)\", name: \"[^\"]*\", height_m: ([0-9.]+)")
	var kinds := 0
	for m in re.search_all(text):
		var texels := 0
		for p: String in Trees.paths(m.get_string(1)):
			var h := int(Trees.read_image(p, Trees.COARSE).get("texels", 0))
			texels = h if texels == 0 else mini(texels, h)
		if texels == 0:
			continue
		kinds += 1
		var cm := int(float(m.get_string(2)) * 100.0)
		# Images shorter than their kind's size (flora_art reports them;
		# nothing is ever enlarged) are read whole from a farther zoom,
		# until they are made again.
		if m.get_string(1) in SHORT_TREE_IMAGES:
			_check(Trees.fine_read(texels, cm, 0.8, 2.4), "the %s (short) needs its finest level from zoom 0.8" % m.get_string(1))
		else:
			_check(not Trees.fine_read(texels, cm, 0.6, 2.4) and Trees.fine_read(texels, cm, 0.8, 2.4), "the %s needs its finest level from zoom 0.8 on a 3072 screen, not at 0.6" % m.get_string(1))
		_check(not Trees.fine_read(texels, cm, 0.4, 2.4) and Trees.fine_read(texels, cm, 2.5, 1.0), "the %s: never at the farthest zoom, always at the nearest" % m.get_string(1))
	_check(kinds >= 6, "every kind with images is checked: %d" % kinds)
	# A level of detail of exactly 1 + FINE_MARGIN at zoom 1 (bias -1).
	var cm := 2_200
	var px := Scale.shown(22.0) * Iso.PX_PER_M * (1.0 + Trees.SIZE_JITTER)
	var edge := int(px * pow(2.0, 2.0 + Trees.FINE_MARGIN))
	_check(Trees.fine_read(edge - 2, cm, 1.0, 1.0) and not Trees.fine_read(edge + 2, cm, 1.0, 1.0), "the threshold is a level of detail of 1 + FINE_MARGIN for the largest tree")
	# In the game: held coarse, sharpened when shown up close, kept for the
	# grace, softened after it; a kind not in view is never sharpened.
	Trees.unload_all()
	var trees: Array = []
	for i in 6:
		trees.append({"at": {"x": 1_700 + 3_100 * i, "y": 2_300}, "species": "oak"})
	var seen := Trees.Stand.new(trees, {"oak": 2_200})
	var unseen := Trees.Stand.new([{"at": {"x": 1_700, "y": 2_300}, "species": "pine"}], {"pine": 2_500})
	var now := Time.get_ticks_msec()
	Trees.view(0.4, 2.4)
	Trees.poll(now, true)
	seen.parent = RenderingServer.canvas_item_create()
	seen.show_cells(Trees.Stand.cell_range(Rect2(-4000, -4000, 8000, 8000)))
	var index := seen.images[0]
	var rid := Trees.image(index).get_rid()
	var coarse_mb: int = Trees.memory()["oak"]
	Trees.poll(now, true)
	_check(seen.built and not seen.items.is_empty() and not Trees.fine("oak") and not Trees.fine("pine"), "far away, the kinds are held without their finest level")
	Trees.view(2.5, 2.4)
	Trees.poll(now, true)
	_check(Trees.fine("oak") and Trees.sharpening().is_empty(), "up close, the oak shown gets its finest level")
	_check(not Trees.fine("pine"), "the pine, held but not shown, does not")
	_check(Trees.image(index).get_rid() == rid and Trees.image(index).get_width() == imported.get_width(), "the oak's texture keeps its RID and its size: the trees drawn with it are not drawn again")
	var fine_mb: int = Trees.memory()["oak"]
	_check(fine_mb > coarse_mb * 3.9 and fine_mb < coarse_mb * 4.1, "and weighs four times more: %d against %d" % [fine_mb, coarse_mb])
	Trees.view(0.4, 2.4)
	var grace := int(Trees.FINE_GRACE_S * 1000.0)
	Trees.poll(now, true)
	Trees.poll(now + grace - 1, true)
	_check(Trees.fine("oak"), "zoomed out, the oak keeps it for the grace")
	Trees.poll(now + grace + 1, true)
	_check(not Trees.fine("oak") and Trees.memory()["oak"] == coarse_mb and Trees.image(index).get_rid() == rid, "then gives it up, the same texture")
	Trees.view(2.5, 2.4)
	Trees.poll(now + grace + 2, true)
	_check(Trees.fine("oak"), "zoomed in again, it gets it back")
	seen.show_cells(Rect2i())
	Trees.poll(now + grace + 3, true)
	Trees.poll(now + 2 * grace + 2, true)
	_check(Trees.fine("oak"), "out of view, it keeps it for the grace")
	Trees.poll(now + 2 * grace + 4, true)
	_check(not Trees.fine("oak"), "then gives it up")
	seen.release()
	unseen.release()
	RenderingServer.free_rid(seen.parent)
	Trees.free_pool()
	Trees.unload_all()
	Trees.view(0.0, 1.0)


## Every tree image's outline (TreeOutline, art/trees/outlines.json) holds
## every texel the sway shader can draw of it: at every mipmap level the
## game reads, as the card holds the texture, with the filter's reach, the
## wind's largest bend at each row and the pixel of safety. A left and a
## right chain of at most MOST_VERTICES vertices, triangulated; and the
## game draws the image with it.
func _test_tree_outlines_hold_every_texel() -> void:
	var dir := DirAccess.open(Trees.DIR)
	if dir == null:
		_check(false, "the trees' folder is there")
		return
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(Trees.OUTLINES))
	_check(parsed is Dictionary, "the outlines are written (tools/tree_outlines.gd)")
	if not parsed is Dictionary:
		return
	var outlines: Dictionary = parsed
	for file in dir.get_files():
		if not file.ends_with(".webp"):
			continue
		var texture: Texture2D = load(Trees.DIR + file)
		var w := texture.get_width()
		var h := texture.get_height()
		var entry: Variant = outlines.get(file)
		_check(entry is Dictionary, "%s has an outline (else run tools/tree_outlines.gd)" % file)
		if not entry is Dictionary:
			continue
		var size: Array = entry.get("texture", [])
		_check(size.size() == 2 and int(size[0]) == w and int(size[1]) == h, "%s's outline is for its size (else run tools/tree_outlines.gd)" % file)
		# The texels are the card's: the image padded to the compression's blocks.
		var image := texture.get_image()
		var padded: Array = entry.get("image", [])
		_check(padded.size() == 2 and int(padded[0]) == image.get_width() and int(padded[1]) == image.get_height(), "%s's outline is in the texels of the image as held" % file)
		h = image.get_height()
		var points := PackedVector2Array()
		for p: Array in entry.get("points", []):
			points.append(Vector2(float(p[0]), float(p[1])))
		_check(points.size() >= 4 and points.size() <= TreeOutline.MOST_VERTICES, "%s's outline has 4 to %d vertices (%d)" % [file, TreeOutline.MOST_VERTICES, points.size()])
		_check(Geometry2D.triangulate_polygon(points).size() == 3 * (points.size() - 2), "%s's outline triangulates" % file)
		# What it must hold, from the texture as the card holds it.
		var req := TreeOutline.required(image)
		var left: PackedFloat32Array = req["left"]
		var right: PackedFloat32Array = req["right"]
		var top: int = req["top"]
		var monotone := true
		var short := 0.0
		for y in range(top, h):
			var mid := TreeOutline.span(points, float(y) + 0.5)
			if int(mid["crossings"]) != 2:
				monotone = false
			# The polygon's span over the whole row: the narrowest it gets
			# at the row's edges and at any vertex within the row.
			var heights: Array[float] = [float(y), float(y + 1)]
			for v: Vector2 in points:
				if v.y > float(y) and v.y < float(y + 1):
					heights.append(v.y)
			for t: float in heights:
				var s := TreeOutline.span(points, t)
				short = maxf(short, maxf(float(s["left"]) - left[y], right[y] - float(s["right"])))
		_check(monotone, "%s's outline is a left and a right chain" % file)
		_check(short < 1e-3, "%s's outline holds every texel the shader may draw, bent and filtered (short by %.2f texels)" % [file, short])
	# The game draws with them.
	var oak: Array = Trees.textures("oak")
	if oak.is_empty():
		return
	var index := Trees.image_index("oak", Vector2(1_500, 2_500))
	var hull := Trees.hull(index)
	_check(hull.size() >= 4 and hull.size() <= TreeOutline.MOST_VERTICES and Trees.hull_indices(index).size() == 3 * (hull.size() - 2), "an oak is drawn as its outline, triangulated")
	var r := Trees.rect(Vector2(1_500, 2_500), 2_200, oak[0])
	var stand := Trees.Stand.new([{"at": {"x": 1_500, "y": 2_500}, "species": "oak"}], {"oak": 2_200})
	stand.parent = RenderingServer.canvas_item_create()
	stand.show_cells(Trees.Stand.cell_range(r))
	_check(stand.items.size() == 1, "the oak shown has its canvas item")
	stand.release()
	RenderingServer.free_rid(stand.parent)
	Trees.free_pool()


## A chunk frame's header alone: all FrameCache reads of a frame.
static func _frame_header(x: int, y: int, version: int) -> PackedByteArray:
	var bytes := PackedByteArray()
	bytes.resize(Protocol.CHUNK_HEADER)
	bytes.encode_s32(4, x)
	bytes.encode_s32(8, y)
	bytes.encode_u32(12, version)
	return bytes


## D4: the frames of the chunks left behind are kept, the least recently
## hidden forgotten first, in the order the server's mirror keeps them;
## `chunk_same` shows one again only at its version.
func _test_the_frame_cache_keeps_what_left_the_view() -> void:
	var cache := FrameCache.new()
	cache.capacity = 3
	for c: Array in [[0, 0, 0], [1, 0, 0], [0, 1, 2], [5, 5, 1]]:
		cache.received(Vector2i(c[0], c[1]), _frame_header(c[0], c[1], c[2]))
	var outside: Array[Vector2i] = [Vector2i(5, 5)]
	_check(cache.view(Rect2i(0, 0, 2, 2)) == outside, "what lies outside the window leaves")
	_check(cache.is_kept(Vector2i(5, 5)) and not cache.live.has(Vector2i(5, 5)), "kept, out of view")
	var left := cache.view(Rect2i(5, 5, 1, 1))
	var in_order: Array[Vector2i] = [Vector2i(0, 0), Vector2i(1, 0), Vector2i(0, 1)]
	_check(left == in_order, "left in rows, then columns: %s" % [left])
	_check(cache.kept_count() == 3 and not cache.is_kept(Vector2i(5, 5)), "the least recently hidden is forgotten first")
	_check(cache.same(Vector2i(0, 1), 2) == FrameCache.RESTORED, "a kept frame at its version comes back")
	_check(FrameCache.version_of(cache.live[Vector2i(0, 1)]) == 2, "in view again, with its frame")
	_check(cache.same(Vector2i(0, 1), 2) == FrameCache.HELD, "in view at that version: nothing to do")
	_check(cache.same(Vector2i(1, 0), 7) == FrameCache.MISSING, "another version: missing")
	_check(not cache.is_kept(Vector2i(1, 0)), "and the stale frame forgotten")
	_check(cache.same(Vector2i(9, 9), 0) == FrameCache.MISSING, "never held: missing")
	_check(cache.held() == [[0, 0, 0], [0, 1, 2]], "held: the kept first, then those in view: %s" % [cache.held()])
	var hello := Protocol.hello("w", cache.held())
	_check(hello["held"]["world"] == "w" and hello["held"]["chunks"].size() == 2, "hello tells them")
	_check(not Protocol.hello().has("held"), "a first hello holds nothing")
	cache.clear()
	_check(cache.live.is_empty() and cache.kept_count() == 0, "cleared")


## Audit F3: the net knows when every chunk of the window the server
## told (`view`) came on this connection, as a frame or a `chunk_same`
## for a frame held; the loading screen lifts on it.
func _test_the_net_knows_when_the_window_came() -> void:
	var net: Node = load("res://net/client.gd").new()
	_check(not net.window_received(), "no window told yet: not received")
	net._handle({"type": "view", "x": 3, "y": -2, "width": 2, "height": 1})
	_check(not net.window_received(), "the window told, nothing came")
	net._handle_chunk(FileAccess.get_file_as_bytes("res://tests/fixtures/chunk_v33.bin"))
	_check(not net.window_received(), "one of two came")
	net.frames.received(Vector2i(4, -2), _frame_header(4, -2, 0))
	net._handle({"type": "chunk_same", "x": 4, "y": -2, "version": 0})
	_check(net.window_received(), "the other held already, told so: all came")
	net._handle({"type": "view", "x": 4, "y": -2, "width": 2, "height": 1})
	_check(not net.window_received(), "the window moved: its new chunk still to come")
	net.frames.received(Vector2i(5, -2), _frame_header(5, -2, 1))
	net._handle({"type": "chunk_same", "x": 5, "y": -2, "version": 1})
	_check(net.window_received(), "and come")
	net.connect_to("ws://127.0.0.1:1")
	_check(not net.window_received(), "a new connection: its window not told yet")
	net.free()


## D4: the view message lets go of what lies outside, and a reconnection
## keeps the chunks held only when the world is the same.
func _test_the_net_keeps_the_chunks_of_the_same_world_only() -> void:
	var net: Node = load("res://net/client.gd").new()
	var hidden: Array = []
	net.chunk_hidden.connect(func(x: int, y: int) -> void: hidden.append(Vector2i(x, y)))
	net._handle({"type": "world_state", "world": "first", "materials": []})
	_check(not net.same_world, "a first world is new")
	for x in 3:
		net.frames.received(Vector2i(x, 0), _frame_header(x, 0, 0))
	net._handle({"type": "view", "x": 1, "y": 0, "width": 2, "height": 1})
	_check(hidden == [Vector2i(0, 0)], "the chunk outside the window is hidden: %s" % [hidden])
	_check(net.frames.is_kept(Vector2i(0, 0)), "its frame kept")
	net._handle({"type": "world_state", "world": "first", "materials": []})
	_check(net.same_world and net.frames.live.size() == 2 and net.frames.is_kept(Vector2i(0, 0)), "the same world: everything kept")
	net._handle({"type": "world_state", "world": "second", "materials": []})
	_check(not net.same_world and net.frames.live.is_empty() and net.frames.kept_count() == 0, "another world: nothing reused")
	net.free()


## A crowd costs what the screen shows (BodyCrowd): of bodies walking
## all around, only those the screen may show are walked on; one whose
## walk brings it on screen, or which the screen pans onto, is shown at
## once where its walk has it, every frame.
func _test_only_the_bodies_the_screen_may_show_are_walked_and_one_coming_in_is_where_it_should_be() -> void:
	var crowd := BodyCrowd.new()
	var rng := RandomNumberGenerator.new()
	rng.seed = 11
	var bodies := {}
	var truth := {}
	for id in 300:
		var at := Vector2(rng.randf_range(-100000, 250000), rng.randf_range(-100000, 250000))
		var route: Array = []
		var arrivals: Array = []
		var p := at
		for leg in 5:
			p += Vector2(rng.randf_range(-1, 1), rng.randf_range(-1, 1)).normalized() * rng.randf_range(2000, 30000)
			route.append(p)
			arrivals.append(40 * (leg + 1) + rng.randi_range(0, 30))
		var walk := BodyWalk.told({}, at, route, arrivals, 0.0, 1400.0, 0.0) if id % 7 != 0 else BodyWalk.standing(at)
		bodies[id] = walk
		truth[id] = walk.duplicate(true)
		crowd.told(id, walk)
	# One body walks from far off the screen straight across it.
	bodies[999] = BodyWalk.told({}, Vector2(-60000, 60000), [Vector2(-30000, 60000), Vector2(0, 60000), Vector2(60000, 60000), Vector2(120000, 60000)], [60, 120, 240, 360], 0.0, 1400.0, 0.0)
	truth[999] = (bodies[999] as Dictionary).duplicate(true)
	crowd.told(999, bodies[999])
	var screen := Vector2(1280, 720) / 0.4
	var centre := Iso.point_to_screen(Vector2(60000, 60000))
	var wrong := 0
	var hidden_shown := 0
	var most := 0
	var crossed := false
	for frame in 400:
		var now := frame * 1.0
		# The camera pans east for a while, then jumps (a teleport).
		if frame == 300:
			centre = Iso.point_to_screen(Vector2(20000, 100000))
		else:
			centre += Vector2(6, 2)
		var seen := Rect2(centre - screen / 2.0, screen)
		crowd.watch(seen, bodies)
		crowd.step(bodies, 0.0, now)
		most = maxi(most, crowd.shown.size())
		for id: int in bodies:
			var want: Dictionary = truth[id]
			BodyWalk.advance(want, 0.0, now)
			if not seen.has_point(Iso.point_to_screen(want["at"])):
				continue
			if id == 999:
				crossed = true
			if not crowd.shown.has(id):
				hidden_shown += 1
			elif (bodies[id]["at"] as Vector2).distance_to(want["at"]) > 0.01:
				wrong += 1
	_check(crossed, "the body walking in crosses the screen")
	_check(hidden_shown == 0, "every body on screen is shown (%d frames left one out)" % hidden_shown)
	_check(wrong == 0, "every body on screen stands where its walk has it (%d frames off)" % wrong)
	_check(most > 0 and most < 150, "only some of the crowd are walked on (%d of 301 at most)" % most)
	# One off the screen whose walk never comes near is left as it was.
	crowd.clear()
	var away := BodyWalk.told({}, Vector2(500000, 500000), [Vector2(510000, 500000)], [100], 0.0, 1400.0, 0.0)
	var kept: Dictionary = away.duplicate(true)
	crowd.watch(Rect2(centre - screen / 2.0, screen), {7: away})
	crowd.step({7: away}, 0.0, 50.0)
	_check(not crowd.shown.has(7) and away == kept, "a body far off the screen is not walked on")
	crowd.keep(7, {7: away})
	crowd.step({7: away}, 0.0, 50.0)
	_check(crowd.shown.has(7) and (away["at"] as Vector2).distance_to(Vector2(505000, 500000)) < 1.0, "the piloted body is always walked on")


func _test_a_body_told_at_each_chunk_keeps_walking_its_route() -> void:
	# Told at tick 100 at (0, 5 m): 20 m of grass reached at tick 240
	# (fast), 10 m of forest reached at tick 380 (slow, the pace changes
	# there), then a turn south, 10 m reached at tick 450.
	var a := Vector2(20000, 5000)
	var b := Vector2(30000, 5000)
	var end := Vector2(30000, 15000)
	var route := [a, b, end]
	var arrivals := [240, 380, 450]
	var body := BodyWalk.told({}, Vector2(0, 5000), route, arrivals, 100.0, 1430.0, 100.0)
	_check(body["at"] == Vector2(0, 5000), "seen first: where the server says")
	var near := func(at: Vector2, want: Vector2) -> bool: return at.distance_to(want) < 1.0
	BodyWalk.advance(body, 0.0, 170.0)
	_check(near.call(body["at"], Vector2(10000, 5000)), "on the fast stretch: half way at half time")
	BodyWalk.advance(body, 0.0, 240.0)
	_check(near.call(body["at"], a), "at the change of pace on time")
	BodyWalk.advance(body, 0.0, 310.0)
	_check(near.call(body["at"], Vector2(25000, 5000)), "on the slow stretch: half its 10 m at half its time")
	# Told again as it walks into the next chunk (x 32 m is not reached:
	# the same walk told at tick 380 at b): it agrees, nothing moves.
	BodyWalk.advance(body, 0.0, 380.0)
	var shown: Vector2 = body["at"]
	var again := BodyWalk.told(body, b, [end], [450], 380.0, 1430.0, 380.0)
	_check(near.call(again["at"], shown), "told again: where it is shown, no jump")
	BodyWalk.advance(again, 0.0, 415.0)
	_check(near.call(again["at"], Vector2(30000, 10000)), "and walks on by time after the turn")
	# Told a little off (within 3 m): walked on from where it is shown, to
	# the next waypoint on time.
	var off := BodyWalk.told(again, Vector2(30000, 11000), [end], [450], 415.0, 1430.0, 415.0)
	_check(near.call(off["at"], Vector2(30000, 10000)), "a little off: no jump")
	BodyWalk.advance(off, 0.0, 450.0)
	_check(near.call(off["at"], end), "and on time at the end")
	_check(not BodyWalk.advance(off, 0.0, 460.0), "then it stands")
	# Far from where it is shown (a new order, a refusal): where told.
	var far := BodyWalk.told(again, Vector2(0, 0), [Vector2(1000, 0)], [500], 415.0, 1430.0, 415.0)
	_check(far["at"] == Vector2(0, 0), "told far from where it is shown: stands where told")
	# A message without arrivals walks at the nominal speed, as before.
	var nominal := BodyWalk.told({}, Vector2(0, 0), [Vector2(2860, 0)], [], 0.0, 1430.0, 0.0)
	BodyWalk.advance(nominal, 1.0, 0.0)
	_check(near.call(nominal["at"], Vector2(1430, 0)), "no arrivals: the nominal speed")


func _test_a_new_route_told_while_walking_turns_from_where_the_body_is_shown() -> void:
	# Found in play (12 November 2026): a new destination clicked while
	# walking sent the body back about a tile in a dash, then on its new
	# way. Walking east at 1.43 m/s (143 mm a tick), it is sent north at
	# tick 150: its new route sets off where the world has it then, a
	# change of pace half a metre on. The client, its clock a few ticks off
	# the world's (ahead or behind), shows it elsewhere when told: it turns
	# from there, never dashing nor standing still, and joins its route.
	var pace := 20000.0 / 140.0
	var turn := Vector2(50.0 * pace, 5000.0)
	var route := [turn + Vector2(0, -500), Vector2(turn.x, -5000)]
	var arrivals := [154, 220]
	for now: float in [153.0, 147.0]:
		var east := BodyWalk.told({}, Vector2(0, 5000), [Vector2(20000, 5000)], [240], 100.0, 1430.0, 100.0)
		BodyWalk.advance(east, 0.0, now)
		var shown: Vector2 = east["at"]
		var north := BodyWalk.told(east, turn, route, arrivals, 150.0, 1430.0, now)
		var why := "clock %s: " % ("ahead" if now > 150.0 else "behind")
		_check(north["at"].distance_to(shown) < 1.0, why + "turns from where it is shown")
		var dash := 0.0
		var still := INF
		var at: Vector2 = north["at"]
		var t := now
		while BodyWalk.advance(north, 0.0, t + 0.25):
			t += 0.25
			var step: float = at.distance_to(north["at"])
			dash = maxf(dash, step)
			still = minf(still, step)
			at = north["at"]
		_check(dash <= 1.6 * pace * 0.25, why + "never a dash (%.0f mm in a quarter tick)" % dash)
		_check(still > 0.25 * pace * 0.25, why + "never standing still on its way (%.0f mm)" % still)
		_check(north["at"] == route[1], why + "where the world has it at the end")


func _test_the_clock_catches_up_with_the_ticks_walks_are_told_at() -> void:
	# Set at the welcome, read two seconds late (a busy first frame): the
	# clock runs 20 ticks behind the world. A walk told at a later tick
	# sets it right; a walk told at a tick past (a message that waited)
	# never sets it back.
	var clock := GameClock.new()
	clock.set_clock({"tick": 1000, "ticks_per_second": 10, "time_scale_permille": 1000}, 0)
	_check(is_equal_approx(clock.tick_at(5000), 1050.0), "set at the welcome")
	clock.catch_up(1070.0, 5000)
	_check(is_equal_approx(clock.tick_at(5000), 1070.0), "caught up by a walk told later")
	_check(is_equal_approx(clock.tick_at(6000), 1080.0), "and runs on from there")
	clock.catch_up(1060.0, 6000)
	_check(is_equal_approx(clock.tick_at(6000), 1080.0), "never set back by a tick past")



## F4, protocol v20: `body_blocked` decodes into the signal, the reason
## has its words, and the cross at the feet shows, whole, then fades.
func _test_a_blocked_body_is_decoded_and_its_notice_shows_then_fades() -> void:
	var net: Node = load("res://net/client.gd").new()
	var got: Array = []
	net.body_blocked.connect(func(body: int, at: Vector2, x: int, y: int, reason: String) -> void:
		got.append([body, at, x, y, reason]))
	var wire := "{\"type\":\"body_blocked\",\"body\":1,\"at\":{\"x\":34700,\"y\":40500},\"x\":40,\"y\":40,\"reason\":\"water\"}"
	net._handle(Protocol.decode(wire))
	_check(got == [[1, Vector2(34700, 40500), 40, 40, "water"]], "body_blocked decodes: %s" % [got])
	net.free()

	_check(UiWords.blocked("water") == "Bloqué : l'eau est trop profonde", "water in words")
	_check(UiWords.blocked("rock") == "Bloqué : la falaise barre le chemin", "the cliff in words")
	_check(UiWords.blocked("no_way") == "Bloqué : aucun passage en vue", "no way in words")
	_check(UiWords.blocked("lava") == UiWords.blocked("no_way"), "an unknown reason reads as no way")
	var notice := BlockedNotice.new()
	_check(not notice.shown(0) and notice.alpha(0) == 0.0, "nothing before it is told")
	notice.show(Vector2(1500, 2500), 10_000)
	_check(notice.at == Vector2(1500, 2500), "the place")
	_check(notice.shown(10_000) and notice.alpha(10_000) == 1.0, "whole at once")
	var fading := 10_000 + BlockedNotice.SHOW_MS - BlockedNotice.FADE_MS / 2
	_check(is_equal_approx(notice.alpha(fading), 0.5), "half faded: %f" % notice.alpha(fading))
	_check(notice.alpha(10_000 + BlockedNotice.SHOW_MS - BlockedNotice.FADE_MS) == 1.0, "whole until the fade")
	_check(not notice.shown(10_000 + BlockedNotice.SHOW_MS) and notice.alpha(10_000 + BlockedNotice.SHOW_MS) == 0.0, "gone after")
	notice.show(Vector2.ZERO, 20_000)
	notice.clear()
	_check(not notice.shown(20_001), "cleared at once")


## Protocol v21: an order refused at once (the body at the bank, sent
## across the water) carries what the body sees; it reaches the thought
## bubble as the same words as a stop on the way, tied to where the body
## stands, so a click takes the camera there.
func _test_a_refused_order_says_why_in_a_thought() -> void:
	var net: Node = load("res://net/client.gd").new()
	var got: Array = []
	net.move_refused.connect(func(body: int, x: int, y: int, reason: String) -> void:
		got.append([body, x, y, reason]))
	# The wire as the server's `wire_format_is_tagged_snake_case` writes it.
	net._handle(Protocol.decode("{\"type\":\"move_refused\",\"body\":1,\"x\":4,\"y\":5,\"reason\":\"water\"}"))
	_check(got == [[1, 4, 5, "water"]], "move_refused decodes with its reason: %s" % [got])
	net.free()
	# As WorldView._on_move_refused does with it, the body standing at the bank.
	var thoughts := BubbleThread.new()
	var stands := Vector2(800_500, 99_700)
	thoughts.push("", UiWords.blocked(str(got[0][3])), stands, true, 1000)
	var said := str(thoughts.shown().back()["text"])
	_check(said == "Bloqué : l'eau est trop profonde", "the bubble says why: %s" % said)
	_check(thoughts.place_at(0) == stands, "and a click takes the camera to the body")


## Each side keeps its last KEPT bubbles in order of arrival (no wait:
## a bubble enters the thread at once) and shows the SHOWN newest, the
## newest last; the same bubble told twice is kept once, at its new place.
func _test_a_thread_keeps_its_last_twenty_and_shows_three_newest_last() -> void:
	var thread := BubbleThread.new()
	_check(thread.size() == 0 and thread.shown().is_empty() and not thread.folded(100_000), "nothing at first")
	thread.push("", "a", Vector2.ZERO, false, 1000)
	thread.push("", "b", Vector2.ZERO, false, 1001)
	_check(_texts(thread.shown()) == ["a", "b"], "two told at once, both shown, the newest last: %s" % [_texts(thread.shown())])
	thread.clear()
	for i in BubbleThread.KEPT + 5:
		thread.push("", str(i), Vector2.ZERO, false, 1000 + i)
	_check(thread.size() == BubbleThread.KEPT, "no more than %d kept: %d" % [BubbleThread.KEPT, thread.size()])
	_check(_texts(thread.shown()) == ["22", "23", "24"], "the three newest, the newest last: %s" % [_texts(thread.shown())])
	thread.push("", "24", Vector2(3, 4), true, 2000)
	_check(thread.size() == BubbleThread.KEPT and thread.place_at(2) == Vector2(3, 4), "the same line told again: kept once, at its new place")
	thread.push("Corps 3", "24", Vector2.ZERO, false, 2001)
	_check(_texts(thread.shown()) == ["23", "24", "24"], "the same line by someone else is a new bubble")


## Hovering, the wheel moves the focus back to the oldest kept and down
## again to the newest; a new bubble brings it back to the newest.
func _test_a_thread_scrolls_back_to_the_oldest_and_down_to_the_newest() -> void:
	var thread := BubbleThread.new()
	for i in BubbleThread.KEPT + 5:
		thread.push("", str(i), Vector2.ZERO, false, 1000)
	_check(thread.max_scroll() == BubbleThread.KEPT - 1, "the range, to the oldest: %d" % thread.max_scroll())
	thread.scroll(1)
	_check(_texts(thread.shown()) == ["22", "23", "24"], "one back: %s" % [_texts(thread.shown())])
	thread.scroll(100)
	_check(thread.scrolled() == thread.max_scroll() and _texts(thread.shown()) == ["5", "6", "7"],
			"no further than the oldest kept: %s" % [_texts(thread.shown())])
	thread.scroll(-1)
	_check(_texts(thread.shown()) == ["5", "6", "7"], "and down again: %s" % [_texts(thread.shown())])
	thread.scroll(-1)
	_check(_texts(thread.shown()) == ["6", "7", "8"], "the window follows the focus: %s" % [_texts(thread.shown())])
	thread.scroll(-100)
	_check(thread.scrolled() == 0 and _texts(thread.shown()) == ["22", "23", "24"], "no further than the newest")
	thread.scroll(4)
	thread.push("", "new", Vector2.ZERO, false, 2000)
	_check(thread.scrolled() == 0 and thread.shown().back()["text"] == "new", "a new bubble shows at the bottom")
	var short := BubbleThread.new()
	short.push("", "a", Vector2.ZERO, false, 0)
	short.push("", "b", Vector2.ZERO, false, 0)
	short.scroll(5)
	_check(short.max_scroll() == 1 and short.scrolled() == 1 and short.focus_slot() == 0,
			"two: the focus goes back to the first, the second below it")


## Scrolling, the bubble in focus has the older ones above it and, until
## it is the newest, a newer one below it: what the stack draws whole and
## what it blurs.
func _test_the_focus_has_older_above_and_newer_below_while_scrolling() -> void:
	var thread := BubbleThread.new()
	_check(thread.focus_slot() == -1, "no focus when nothing is kept")
	for i in 6:
		thread.push("", str(i), Vector2.ZERO, false, 1000)
	var seen: Array[String] = []
	for step in thread.max_scroll() + 1:
		var window := _texts(thread.shown())
		var slot := thread.focus_slot()
		var focus := int(window[slot])
		seen.append("%s@%d" % [window, slot])
		_check(focus == 5 - step, "the focus goes back one bubble a notch: %s" % seen.back())
		for i in window.size():
			_check(int(window[i]) - focus == i - slot, "older above, newer below it, in order: %s" % seen.back())
		var below := window.size() - 1 - slot
		_check((below == 0) == (step == 0), "a newer bubble below the focus unless it is the newest: %s" % seen.back())
		_check(slot > 0 or focus == 0, "an older bubble above it unless it is the oldest: %s" % seen.back())
		thread.scroll(1)
	thread.scroll(-100)
	_check(thread.focus_slot() == 2 and _texts(thread.shown()) == ["3", "4", "5"], "back on the newest, nothing below it")


## Left alone FOLD_MS (nothing new, no hover), the stack folds into one
## small bubble, its newest line shortened; a new bubble or the mouse
## unfolds it, and the delay starts again when the mouse leaves.
func _test_a_thread_folds_when_left_alone_and_unfolds() -> void:
	var thread := BubbleThread.new()
	thread.push("Corps 3", "Ah, t'es là !", Vector2.ZERO, false, 1000)
	_check(not thread.folded(1000 + BubbleThread.FOLD_MS - 1), "open until the delay")
	_check(thread.folded(1000 + BubbleThread.FOLD_MS), "folded after it")
	_check(thread.folded_text() == "Corps 3 : Ah, t'es là !", "the folded bubble says who and what: %s" % thread.folded_text())
	var later := 1000 + BubbleThread.FOLD_MS * 2
	thread.push("Voix d'essai", "Une ligne bien trop longue pour tenir dans la petite bulle.", Vector2.ZERO, false, later)
	_check(not thread.folded(later), "a new bubble unfolds it")
	_check(thread.folded_text().length() <= BubbleThread.FOLDED_CHARS and thread.folded_text().ends_with("…"),
			"a long line shortened: %s" % thread.folded_text())
	var hover_at := later + BubbleThread.FOLD_MS + 100
	_check(thread.folded(hover_at), "folded again")
	for i in 3:
		thread.push("", str(i), Vector2.ZERO, false, hover_at - 50)
	thread.scroll(2)
	thread.hover(true, hover_at)
	_check(not thread.folded(hover_at), "the mouse unfolds it")
	_check(not thread.folded(hover_at + BubbleThread.FOLD_MS * 3), "and it stays open while hovered")
	thread.scroll(2)
	var left := hover_at + BubbleThread.FOLD_MS * 3
	thread.hover(false, left)
	_check(not thread.folded(left + BubbleThread.FOLD_MS - 1) and thread.folded(left + BubbleThread.FOLD_MS),
			"the delay starts again when the mouse leaves")
	thread.hover(true, left + BubbleThread.FOLD_MS)
	_check(thread.scrolled() == 0, "unfolded by the mouse, it opens on the newest")


## Left alone HIDE_MS with nothing new, the folded bubble goes too: only
## the icon stays, and hovering it does not open the stack.
func _test_a_thread_left_alone_longer_leaves_only_the_icon() -> void:
	var thread := BubbleThread.new()
	_check(not thread.hidden(1_000_000), "no icon with nothing kept")
	for i in 4:
		thread.push("", str(i), Vector2.ZERO, false, 1000)
	_check(thread.folded(1000 + BubbleThread.FOLD_MS) and not thread.hidden(1000 + BubbleThread.FOLD_MS),
			"after 8 s, the newest only, folded")
	_check(thread.folded(1000 + BubbleThread.HIDE_MS - 1) and not thread.hidden(1000 + BubbleThread.HIDE_MS - 1),
			"folded until 25 s")
	var gone := 1000 + BubbleThread.HIDE_MS
	_check(thread.hidden(gone) and not thread.folded(gone), "then the icon only")
	thread.hover(true, gone + 10)
	_check(thread.hidden(gone + 10), "the mouse on the icon does not open it")
	thread.hover(false, gone + 20)
	_check(thread.hidden(gone + 20), "nor leaving it")


## Clicked, the icon opens the stack on the newest, whole; a new bubble
## opens it too, on itself.
func _test_the_icon_reopens_on_the_newest_and_so_does_a_new_bubble() -> void:
	var thread := BubbleThread.new()
	for i in 6:
		thread.push("", str(i), Vector2.ZERO, false, 1000)
	thread.hover(true, 1000)
	thread.scroll(3)
	thread.hover(false, 2000)
	var gone := 2000 + BubbleThread.HIDE_MS
	_check(thread.hidden(gone) and thread.scrolled() == 3, "left scrolled back, then iconised")
	thread.reopen(gone + 100)
	_check(not thread.hidden(gone + 100) and not thread.folded(gone + 100), "the click opens it, unfolded")
	_check(thread.scrolled() == 0 and thread.focus_slot() == 2 and thread.shown().back()["text"] == "5",
			"on the newest: %s" % [_texts(thread.shown())])
	_check(thread.folded(gone + 100 + BubbleThread.FOLD_MS), "and folds again when left alone")
	var again := gone + 100 + BubbleThread.HIDE_MS
	_check(thread.hidden(again), "iconised again")
	thread.push("Corps 3", "Te revoilà.", Vector2.ZERO, false, again + 1)
	_check(not thread.hidden(again + 1) and not thread.folded(again + 1), "a new bubble opens it")
	_check(thread.scrolled() == 0 and thread.shown().back()["text"] == "Te revoilà.", "on itself, at the bottom")


## A thought tied to a place stays clickable back in the history: its
## slot in the window gives its place; a thought with none gives null.
func _test_a_placed_thought_is_clicked_from_the_history() -> void:
	var thread := BubbleThread.new()
	thread.push("", "a", Vector2(1, 2), true, 1000)
	for line in ["b", "c", "d"]:
		thread.push("", line, Vector2.ZERO, false, 1000)
	_check(thread.place_at(0) == null and thread.place_at(2) == null, "the window b, c, d: none tied to a place")
	thread.scroll(2)
	_check(_texts(thread.shown()) == ["a", "b", "c"] and thread.place_at(0) == Vector2(1, 2),
			"scrolled back, the first thought still takes the camera to its place")
	_check(thread.place_at(-1) == null and thread.place_at(3) == null, "no slot outside the window")


func _texts(entries: Array[Dictionary]) -> Array[String]:
	var texts: Array[String] = []
	for entry in entries:
		texts.append(str(entry["text"]))
	return texts
## Protocol v22: `body_thinks` decodes into the signal, as the server's
## `wire_format_is_tagged_snake_case` writes it, and each thought has its
## words.
func _test_body_thinks_decodes_and_has_its_words() -> void:
	var net: Node = load("res://net/client.gd").new()
	var got: Array = []
	net.body_thinks.connect(func(body: int, kind: String, side: String, at: Vector2) -> void:
		got.append([body, kind, side, at]))
	net._handle(Protocol.decode("{\"type\":\"body_thinks\",\"body\":1,\"thought\":{\"kind\":\"skirting\",\"side\":\"right\"},\"at\":{\"x\":1500,\"y\":2500}}"))
	net._handle(Protocol.decode("{\"type\":\"body_thinks\",\"body\":1,\"thought\":{\"kind\":\"no_way\"},\"at\":{\"x\":1,\"y\":2}}"))
	_check(got == [[1, "skirting", "right", Vector2(1500, 2500)], [1, "no_way", "", Vector2(1, 2)]], "body_thinks decodes: %s" % [got])
	net.free()
	_check(UiWords.thought("skirting", "left") == "Pas de passage ici… je longe vers la gauche", "skirting left in words")
	_check(UiWords.thought("skirting", "right") == "Pas de passage ici… je longe vers la droite", "skirting right in words")
	_check(UiWords.thought("way_seen", "") == "Je vois un passage, j'y vais", "a way seen in words")
	_check(UiWords.thought("no_way", "") == "Je ne sais pas où aller", "no way in words")
	_check(UiWords.thought("dreaming", "") == UiWords.thought("no_way", ""), "an unknown thought reads as no way")


## The recentre button shows only while the camera does not follow the
## body, as WorldView tells it (following_changed); a click glides the
## camera back over CameraGlide.SECONDS, eased, following the body as it
## walks.
func _test_the_recentre_button_shows_while_the_camera_does_not_follow() -> void:
	var button := RecentreButton.new()
	button.show_for(false)
	_check(button.visible, "shown after a drag")
	button.show_for(true)
	_check(not button.visible, "hidden once the camera follows again")
	button.free()
	var main := FileAccess.get_file_as_string("res://main.gd")
	_check(main.contains("_world.following_changed.connect(recentre.show_for)"), "the button listens to the camera")
	_check(main.contains("recentre.recentre.connect(_world.recentre)"), "and its click recentres it")
	var world := FileAccess.get_file_as_string("res://world/world_view.gd")
	_check(world.contains("following_changed.emit(value)"), "the world tells each change of _following")
	var glide := CameraGlide.new()
	glide.start(Vector2.ZERO)
	var half := glide.step(CameraGlide.SECONDS / 2.0, Vector2(100, 0))
	_check(glide.active and half.x > 50.0 and half.x < 100.0, "quick at first: %s" % half)
	var there := glide.step(CameraGlide.SECONDS / 2.0, Vector2(110, 0))
	_check(not glide.active and there == Vector2(110, 0), "on the body, which walked meanwhile: %s" % there)


## A frame with no heights (every world but the test worlds) decodes to
## an empty `heights`; a chunk's heights laid in the HeightIndex are read
## back tile by tile, negative ones too, and an unsaid tile is told apart.
func _test_a_flat_chunk_has_no_heights_and_a_chunks_heights_are_kept() -> void:
	var bytes := PackedByteArray()
	bytes.resize(Protocol.CHUNK_HEADER)
	bytes.encode_u8(0, Protocol.BINARY_CHUNK)
	bytes.encode_u8(1, 0)
	bytes.encode_u8(2, 2)
	bytes.encode_s32(4, 3)
	bytes.encode_s32(8, -2)
	bytes.encode_u32(12, 7)
	# Its ground, two bytes: a palette of one terrain, grass.
	bytes.append_array(PackedByteArray([2, 0, 0, 0, 1, 1]))
	bytes.append_array(PackedByteArray([0, 0, 0, 0, 0, 0, 0, 0]))
	var flat := Protocol.decode_chunk(bytes, PackedStringArray())
	_check(not flat.is_empty() and (flat["heights"] as PackedInt32Array).is_empty(), "a flat world's chunk has no heights")
	HeightIndex.clear()
	_check(not HeightIndex.known(Vector2i(64, 96)) and not HeightIndex.any, "nothing said yet")
	HeightIndex.write(Vector2i(64, 96), 2, PackedInt32Array([10, -25, 0, 32767]))
	_check(HeightIndex.any and HeightIndex.known(Vector2i(65, 97)), "a chunk's heights are known")
	_check(HeightIndex.height_dm(Vector2i(64, 96)) == 10 and HeightIndex.height_dm(Vector2i(65, 96)) == -25, "read back in decimetres: %d %d" % [HeightIndex.height_dm(Vector2i(64, 96)), HeightIndex.height_dm(Vector2i(65, 96))])
	_check(is_equal_approx(HeightIndex.level(Vector2i(65, 97)), 3276.7), "and in metres")
	_check(not HeightIndex.known(Vector2i(66, 96)) and HeightIndex.height_dm(Vector2i(66, 96)) == 0, "a tile no chunk said is unknown")
	HeightIndex.write(Vector2i(64, 96), 2, PackedInt32Array([1, 2, 3]))
	_check(HeightIndex.height_dm(Vector2i(64, 96)) == 10, "heights not one a tile are refused")
	HeightIndex.clear()


## The slopes (D44): the rise under a tile is the difference of the
## farthest known tiles within SPAN on either side over their distance,
## in metres a tile; at a chunk's edge the tile itself stands in for the
## unknown side; and the ground draws no slope until a chunk has heights,
## the look's images being there to draw them with.
func _test_the_slopes_are_read_over_two_tiles_and_off_until_a_chunk_has_heights() -> void:
	HeightIndex.clear()
	ChunkView.set_slopes_drawn(0)
	var grass := ChunkView.ground_material("grass")
	_check(grass.get_shader_parameter("slopes_drawn") == 0 and grass.get_shader_parameter("slope_index") == HeightIndex.texture(), "the ground draws no slope until a chunk has heights, and reads the slope index")
	_check(is_equal_approx(float(grass.get_shader_parameter("slope_break_turn")), 165.0) and grass.get_shader_parameter("slope_turf_set") != null and grass.get_shader_parameter("slope_streaks") != null, "the look's dials and images are on the ground: %s" % grass.get_shader_parameter("slope_break_turn"))
	_check(ResourceLoader.exists(ChunkView.SLOPE_LOOK["slope_streaks"]), "the streaks are there")
	for tile: String in ChunkView.SLOPE_LOOK["slope_turf_set"]:
		_check(ResourceLoader.exists(tile), "%s is there" % tile)
	# A 4 × 4 chunk rising 1 m a tile along x (10 dm), flat along y.
	var ramp := PackedInt32Array()
	for y in 4:
		for x in 4:
			ramp.append(10 * x)
	HeightIndex.write(Vector2i(200, 300), 4, ramp)
	_check(is_equal_approx(HeightIndex.rise(Vector2i(202, 301), Vector2i(1, 0)), 1.0), "inside, the rise along x over two tiles each way is 1 m a tile: %s" % HeightIndex.rise(Vector2i(202, 301), Vector2i(1, 0)))
	_check(is_equal_approx(HeightIndex.rise(Vector2i(202, 301), Vector2i(0, 1)), 0.0), "and 0 along y")
	_check(is_equal_approx(HeightIndex.rise(Vector2i(200, 301), Vector2i(1, 0)), 1.0), "at the west edge, the tile itself stands in for the unknown side: %s" % HeightIndex.rise(Vector2i(200, 301), Vector2i(1, 0)))
	_check(is_equal_approx(HeightIndex.rise(Vector2i(199, 301), Vector2i(1, 0)), 0.0), "a tile no chunk said has no rise")
	HeightIndex.clear()
	_check(is_equal_approx(HeightIndex.rise(Vector2i(202, 301), Vector2i(1, 0)), 0.0) and not HeightIndex.any, "cleared, the slopes are gone")


## The slopes worked out on the workers (step 4 of the lightening, 19
## November 2026) give the slope texture the same bytes, chunk after
## chunk, as working them out in line did: overlapping chunks, one across
## the ring's corner, one sent again with other heights; a ground laid
## through a ticket has the slopes of the chunks come before it.
func _test_the_slopes_worked_out_on_workers_give_the_same_bytes() -> void:
	HeightIndex.clear()
	var tiles := GroundIndex.TILES
	var heights := PackedInt32Array()
	heights.resize(tiles * tiles)
	var known := PackedByteArray()
	known.resize(tiles * tiles)
	var expected := PackedByteArray()
	expected.resize(tiles * tiles * 4)
	var chunks := [[Vector2i(200, 300), 0], [Vector2i(206, 300), 1], [Vector2i(203, 305), 2],
		[Vector2i(tiles - 3, tiles - 4), 3], [Vector2i(-2, -1), 4], [Vector2i(206, 300), 5]]
	var size := 6
	var first := 0
	for chunk: Array in chunks:
		var lo: Vector2i = chunk[0]
		var seed: int = chunk[1]
		var said := PackedInt32Array()
		for y in size:
			for x in size:
				said.append((x * 37 + y * 11 + seed * 53) % 97 * 3 - 120 + seed * x * y)
		HeightIndex.write(lo, size, said)
		if first == 0:
			first = HeightIndex.ticket()
		# The same, in line, as before the workers.
		for y in size:
			for x in size:
				var i := posmod(lo.y + y, tiles) * tiles + posmod(lo.x + x, tiles)
				heights[i] = said[y * size + x]
				known[i] = 1
		for y in range(-HeightIndex.SPAN, size + HeightIndex.SPAN):
			for x in range(-HeightIndex.SPAN, size + HeightIndex.SPAN):
				var tile := Vector2i(lo.x + x, lo.y + y)
				var i := posmod(tile.y, tiles) * tiles + posmod(tile.x, tiles)
				if known[i] == 0:
					continue
				expected.encode_half(4 * i, HeightIndex._rise_in(heights, known, tile, Vector2i(1, 0)))
				expected.encode_half(4 * i + 2, HeightIndex._rise_in(heights, known, tile, Vector2i(0, 1)))
	HeightIndex.lay_through(first)
	_check(HeightIndex.pending() == chunks.size() - 1, "laid through the first chunk's ticket, the others are still under way or waiting: %d" % HeightIndex.pending())
	_check(HeightIndex.settle() == chunks.size() - 1 and HeightIndex.pending() == 0, "settled, every chunk's slopes are laid")
	_check(HeightIndex.bytes() == expected, "the slope texture holds the same bytes as working the slopes out in line")
	var steep := 0
	for i in range(0, expected.size(), 4):
		if expected.decode_half(i) != 0.0:
			steep += 1
	_check(steep > 100, "and the chunks did slope: %d tiles" % steep)
	HeightIndex.clear()
	_check(HeightIndex.bytes().count(0) == tiles * tiles * 4, "cleared, the texture is empty")


## The turf set is made on a worker (step 4 of the lightening): its tiles'
## images are read from their imported files, the same bytes as the loaded
## textures give back; the slopes go on once it is made and the loading
## screen waits for it meanwhile.
func _test_the_turf_set_is_made_off_the_main_thread_from_the_same_images() -> void:
	var tiles: Array = ChunkView.SLOPE_LOOK["slope_turf_set"]
	for path: String in tiles:
		var read := ChunkView.imported_image(path)
		var loaded := (load(path) as Texture2D).get_image()
		_check(read != null and loaded != null and read.get_format() == loaded.get_format() and read.get_size() == loaded.get_size() and read.has_mipmaps() == loaded.has_mipmaps() and read.get_data() == loaded.get_data(), "%s read from its imported file is the loaded texture's image, mipmaps too" % path.get_file())
	_check(ChunkView.imported_image("res://world/ground.json") == null, "a file with no image is refused")
	var was_drawn := ChunkView.slopes_drawn
	ChunkView.set_slopes_drawn(0)
	var paths := PackedStringArray(tiles)
	var made := ChunkView.make_turf_set(paths, true)
	var kept := ChunkView.slope_turf_set(paths)
	_check(made != null and made.get_layers() == kept.get_layers() and made.get_width() == kept.get_width() and made.get_format() == kept.get_format() and made.has_mipmaps() == kept.has_mipmaps(), "the set made off the main thread is made of those images, as the one kept")
	var grass := ChunkView.ground_material("grass")
	ChunkView.want_slopes()
	_check(ChunkView.slopes_drawn == 1 and grass.get_shader_parameter("slope_turf_set") == kept and not ChunkView.turf_pending(), "the set made already, the slopes go on at once")
	ChunkView.set_slopes_drawn(0)
	ChunkView._turf_sets.clear()
	ChunkView.want_slopes()
	_check(ChunkView.turf_pending() and ChunkView.slopes_drawn == 0 and grass.get_shader_parameter("slope_turf_set") == ChunkView.turf_stand_in(), "otherwise a worker makes it, and the slopes wait for it")
	ChunkView.poll_turf(true)
	var set := grass.get_shader_parameter("slope_turf_set") as Texture2DArray
	_check(not ChunkView.turf_pending() and ChunkView.slopes_drawn == 1 and set != null and set.get_layers() == 20 and ChunkView.slope_turf_set(paths) == set, "made, the slopes go on with it, and it is kept")
	ChunkView.set_slopes_drawn(was_drawn)


## The turf family (D44): the look names N tiles, built at load into one
## texture array of N layers (angles × variants, angles 1 today) that
## every land's ground carries with its count; the shader lays one tile
## a cell of the turf's repetition by a hash ChunkView mirrors bit for
## bit (lowbias32), which spreads the tiles over the cells, every tile
## used and none dominant; with one tile every cell reads layer 0, so
## the picture is the single texture's as before; the overlay's key G
## swaps the family for its first tile alone and back.
func _test_the_slope_turf_is_a_family_of_tiles_chosen_per_cell() -> void:
	for dial: String in ["slope_streaks", "slope_turf_set", "slope_turf_variants", "slope_turf_angles", "slope_angle_first", "slope_angle_last", "slope_angle_per_metre", "slope_break_turn", "slope_streak_mix", "slope_streak_pale", "slope_turf_px", "slope_tint"]:
		_check(ChunkView.SLOPE_LOOK.has(dial), "the look keeps its dial %s" % dial)
	var tiles: Array = ChunkView.SLOPE_LOOK["slope_turf_set"]
	var variants: int = ChunkView.SLOPE_LOOK["slope_turf_variants"]
	_check(tiles.size() == 20 and variants == 5 and int(ChunkView.SLOPE_LOOK["slope_turf_angles"]) == 4, "the family holds four rows of five tiles: %d tiles, %d variants" % [tiles.size(), variants])
	_check(tiles[0].ends_with("mountain_turf_20_1.webp") and tiles[5].ends_with("mountain_turf_32_1.webp") and tiles[19].ends_with("mountain_turf_55_5.webp"), "the rows go from 20 to 55 degrees, five tiles a row, in order")
	var family := ChunkView.slope_turf_set(PackedStringArray(tiles))
	_check(family.get_layers() == 20 and family.get_width() == 1536 and family.get_height() == 1536, "the set is a texture array of twenty layers of 1536 px: %d layers, %d px" % [family.get_layers(), family.get_width()])
	_check(ChunkView.slope_turf_set(PackedStringArray(tiles)) == family, "built once and kept")
	var grass := ChunkView.ground_material("grass")
	var forest := ChunkView.ground_material("forest")
	var water := ChunkView.ground_material("water")
	# While no slope is drawn the ground carries a 1 × 1 stand-in, not the
	# 63 MB set (audit F5); the set goes on with the first slope.
	var was_drawn := ChunkView.slopes_drawn
	ChunkView.set_slopes_drawn(0)
	var stand_in := grass.get_shader_parameter("slope_turf_set") as Texture2DArray
	_check(stand_in == ChunkView.turf_stand_in() and stand_in.get_layers() == 1 and stand_in.get_width() == 1 and forest.get_shader_parameter("slope_turf_set") == stand_in, "with no slope drawn the land's grounds carry a one-texel stand-in, not the set")
	ChunkView.set_slopes_drawn(1)
	_check(grass.get_shader_parameter("slope_turf_set") == family and forest.get_shader_parameter("slope_turf_set") == family and int(grass.get_shader_parameter("slope_turf_variants")) == 5 and int(grass.get_shader_parameter("slope_turf_angles")) == 4 and is_equal_approx(float(forest.get_shader_parameter("slope_angle_per_metre")), 60.0) and water.get_shader_parameter("slope_turf_set") == null, "every land's ground carries the set, its counts and the angle dial, not the water")
	ChunkView.set_slopes_drawn(0)
	_check(grass.get_shader_parameter("slope_turf_set") == stand_in, "the slopes off, the stand-in is back")
	ChunkView.set_slopes_drawn(was_drawn)
	# The row from the steepness: 20° + 60°/m × rise, to 55°, the nearest of four rows (20, 32, 43, 55).
	_check(ChunkView.slope_turf_row(0.0, 4, 60.0) == 0 and ChunkView.slope_turf_row(0.08, 4, 60.0) == 0 and ChunkView.slope_turf_row(0.2, 4, 60.0) == 1 and ChunkView.slope_turf_row(0.4, 4, 60.0) == 2 and ChunkView.slope_turf_row(0.6, 4, 60.0) == 3 and ChunkView.slope_turf_row(5.0, 4, 60.0) == 3, "the steepness gives the row: flat 0, 0.2 m the second, 0.4 m the third, 0.6 m and beyond the last")
	_check(ChunkView.slope_turf_row(0.2, 4, 120.0) == 2 and ChunkView.slope_turf_row(0.2, 4, 0.0) == 0 and ChunkView.slope_turf_row(5.0, 1, 60.0) == 0, "the dial scales the rise; with one row every cell reads row 0")
	var rows_in_order := true
	for i in range(1, 60):
		rows_in_order = rows_in_order and ChunkView.slope_turf_row(i * 0.02, 4, 60.0) >= ChunkView.slope_turf_row((i - 1) * 0.02, 4, 60.0)
	_check(rows_in_order, "a steeper cell never takes a gentler row")
	# The hash, against lowbias32's known values (the shader's, bit for bit).
	_check(ChunkView.slope_turf_hash(0) == 0 and ChunkView.slope_turf_hash(1) == 1753845952 and ChunkView.slope_turf_hash(123456789) == 2834422664 and ChunkView.slope_turf_hash(-1) == 1734902346 and ChunkView.slope_turf_hash(-7) == 2805832651, "the hash is lowbias32 on 32 unsigned bits, negatives as the GPU reads them: %d %d %d" % [ChunkView.slope_turf_hash(1), ChunkView.slope_turf_hash(-1), ChunkView.slope_turf_hash(-7)])
	var counts := PackedInt32Array()
	counts.resize(5)
	for x in range(-10, 10):
		for y in range(-10, 10):
			var variant := ChunkView.slope_turf_variant(Vector2i(x, y), 5)
			_check(variant >= 0 and variant < 5, "a cell's tile is one of the five")
			counts[variant] += 1
	var spread := true
	for count in counts:
		spread = spread and count > 0 and count <= 160
	_check(spread, "over 20 × 20 cells every tile is laid and none covers over 40 %%: %s" % counts)
	_check(ChunkView.slope_turf_variant(Vector2i(3, 4), 5) != ChunkView.slope_turf_variant(Vector2i(4, 3), 5) or ChunkView.slope_turf_variant(Vector2i(1, 2), 5) != ChunkView.slope_turf_variant(Vector2i(2, 1), 5), "x and y are not interchangeable")
	# One tile: every cell reads layer 0 and the array is the one texture.
	var single := ChunkView.slope_turf_set(PackedStringArray([tiles[0]]))
	var all_zero := true
	for x in range(-10, 10):
		for y in range(-10, 10):
			all_zero = all_zero and ChunkView.slope_turf_variant(Vector2i(x, y), 1) == 0
	_check(single.get_layers() == 1 and single.get_width() == 1536 and all_zero, "with one tile the array has one layer and every cell reads it: unchanged")
	var shader := FileAccess.get_file_as_string("res://world/ground.gdshader")
	_check(shader.contains("uniform sampler2DArray slope_turf_set : repeat_enable, filter_linear_mipmap_anisotropic;") and shader.contains("uniform int slope_turf_variants = 1;") and shader.contains("uniform int slope_turf_angles = 1;") and not shader.contains("sampler2D slope_turf "), "the shader reads the set as a texture array with the counts, one variant by default")
	_check(shader.contains("x *= 0x7feb352du;") and shader.contains("x *= 0x846ca68bu;") and shader.contains("angle * slope_turf_variants + slope_turf_variant(ivec2(cell))") and shader.contains("int angle = slope_turf_row(cell, flip);"), "the shader's hash is lowbias32 and its layer is the steepness's row × variants + the hash's variant")
	_check(shader.contains("uniform float slope_angle_first = 20.0;") and shader.contains("uniform float slope_angle_last = 55.0;") and shader.contains("uniform float slope_angle_per_metre = 60.0;") and shader.contains("texture(slope_index, at / index_tiles)"), "the shader's row reads the steepness at the cell's middle, 20° + 60°/m × rise to 55° by default")


## The tint dials (D44, the overlay's second line): the slope turf's tint
## is a uniform of the look with the lead's value as its default, set on
## every land's ground and not the water's; the flat grass's tint is the
## meadow's base_tint, on its material alone (the forest floor keeps its
## own); the overlay's arrows with Shift and Ctrl step them and Backspace
## puts both back, the line showing the numbers.
func _test_the_tint_dials_turn_the_flat_grass_and_the_slope_turf_and_reset() -> void:
	var shader := FileAccess.get_file_as_string("res://world/ground.gdshader")
	var look: Vector3 = ChunkView.SLOPE_LOOK["slope_tint"]
	_check(shader.contains("uniform vec3 slope_tint : source_color = vec3(0.94, 1.02, 0.92);") and not shader.contains("SLOPE_TINT"), "the slope tint is a uniform whose default is the look's value")
	_check(look == Vector3(0.94, 1.02, 0.92) and ChunkView.slope_tint == look and ChunkView.flat_tint == Vector3.ONE, "the tints start at the look's and the spec's")
	var grass := ChunkView.ground_material("grass")
	var forest := ChunkView.ground_material("forest")
	var water := ChunkView.ground_material("water")
	var forest_base: Variant = forest.get_shader_parameter("base_tint")
	_check(grass.get_shader_parameter("slope_tint") == look and forest.get_shader_parameter("slope_tint") == look, "every land's ground carries the look's slope tint")
	ChunkView.set_slope_tint(Vector3(0.5, 0.6, 0.7))
	_check(grass.get_shader_parameter("slope_tint") == Vector3(0.5, 0.6, 0.7) and forest.get_shader_parameter("slope_tint") == Vector3(0.5, 0.6, 0.7) and water.get_shader_parameter("slope_tint") == null, "a slope tint set reaches every land's ground, not the water's")
	ChunkView.set_flat_tint(Vector3(0.9, 0.9, 0.9))
	_check(grass.get_shader_parameter("base_tint") == Vector3(0.9, 0.9, 0.9) and forest.get_shader_parameter("base_tint") == forest_base, "a flat tint set reaches the meadow's material and leaves the forest floor its own")
	ChunkView.reset_tints()
	_check(grass.get_shader_parameter("slope_tint") == look and grass.get_shader_parameter("base_tint") == Vector3.ONE and ChunkView.flat_tint == Vector3.ONE, "reset puts both tints back")
	_check(SlopeOverlay.brighter(Vector3.ONE, true).is_equal_approx(Vector3(1.05, 1.05, 1.05)) and SlopeOverlay.brighter(Vector3.ONE, false).is_equal_approx(Vector3(0.95, 0.95, 0.95)), "a step of brightness is ×1.05 or ×0.95 on the three channels")
	_check(SlopeOverlay.warmer(Vector3.ONE, true).is_equal_approx(Vector3(1.03, 1.0, 1.0)) and SlopeOverlay.warmer(Vector3.ONE, false).is_equal_approx(Vector3(0.97, 1.0, 1.0)), "a step of warmth is ×1.03 or ×0.97 on the red channel")
	_check(SlopeOverlay.tint_words(look) == "(0.94, 1.02, 0.92)", "the tints are told to two decimals: %s" % SlopeOverlay.tint_words(look))


## The overlay's keys themselves, on an overlay in the running tree (its
## labels are made on _ready): Shift+arrows the flat grass, Ctrl+arrows
## the slope turf, an arrow alone nothing, Backspace both back.
func _test_the_tint_keys_step_the_tints_and_backspace_resets() -> void:
	var look: Vector3 = ChunkView.SLOPE_LOOK["slope_tint"]
	var grass := ChunkView.ground_material("grass")
	var forest := ChunkView.ground_material("forest")
	ChunkView.reset_tints()
	var ramp := PackedInt32Array()
	ramp.resize(16)
	HeightIndex.write(Vector2i(200, 300), 4, ramp)
	var overlay := SlopeOverlay.new()
	root.add_child(overlay)
	overlay._unhandled_key_input(_key(KEY_UP, true, false))
	_check(grass.get_shader_parameter("base_tint").is_equal_approx(Vector3(1.05, 1.05, 1.05)), "Shift+Up brightens the flat grass")
	overlay._unhandled_key_input(_key(KEY_LEFT, true, false))
	_check(ChunkView.flat_tint.is_equal_approx(Vector3(1.05 * 0.97, 1.05, 1.05)) and ChunkView.slope_tint == look, "Shift+Left cools the flat grass and leaves the slope")
	overlay._unhandled_key_input(_key(KEY_DOWN, false, true))
	overlay._unhandled_key_input(_key(KEY_RIGHT, false, true))
	_check(forest.get_shader_parameter("slope_tint").is_equal_approx(Vector3(0.94 * 0.95 * 1.03, 1.02 * 0.95, 0.92 * 0.95)), "Ctrl+Down then Ctrl+Right dim and warm the slope turf on every ground")
	overlay._apply()
	_check(overlay._label.text.contains("flat (1.02, 1.05, 1.05)") and overlay._label.text.contains("slope (0.92, 0.97, 0.87)") and overlay._label.text.contains("Shift+arrows"), "the line tells both tints and the keys: %s" % overlay._label.text)
	overlay._unhandled_key_input(_key(KEY_LEFT, false, false))
	_check(ChunkView.flat_tint.is_equal_approx(Vector3(1.05 * 0.97, 1.05, 1.05)), "an arrow alone turns nothing")
	overlay._unhandled_key_input(_key(KEY_BACKSPACE, false, false))
	_check(ChunkView.flat_tint == Vector3.ONE and ChunkView.slope_tint == look and grass.get_shader_parameter("base_tint") == Vector3.ONE and overlay._label.text.contains("slope (0.94, 1.02, 0.92)"), "Backspace puts both back and the line says so")
	overlay.free()
	HeightIndex.clear()


## A key press, with Shift or Ctrl held.
static func _key(keycode: Key, shift: bool, ctrl: bool) -> InputEventKey:
	var key := InputEventKey.new()
	key.keycode = keycode
	key.pressed = true
	key.shift_pressed = shift
	key.ctrl_pressed = ctrl
	return key


func _test_the_slope_overlay_tells_a_summit_and_a_col_from_a_ring() -> void:
	var summit := PackedFloat32Array()
	var col := PackedFloat32Array()
	var slope := PackedFloat32Array()
	var flat := PackedFloat32Array()
	for i in 16:
		var angle := TAU * i / 16.0
		summit.append(100.0 - 5.0 - 2.0 * cos(angle))
		col.append(100.0 + 10.0 * cos(2.0 * angle))
		slope.append(100.0 + 10.0 * cos(angle))
		flat.append(100.0 + 0.5 * cos(angle))
	_check(SlopeOverlay.classify_ring(100.0, summit) == "summit", "a ring all lower is a summit")
	_check(SlopeOverlay.classify_ring(100.0, col) == "col", "two higher and two lower arcs are a col")
	_check(SlopeOverlay.classify_ring(100.0, slope) == "", "one higher and one lower arc is a slope")
	_check(SlopeOverlay.classify_ring(100.0, flat) == "", "a ring within a metre is flat")
	summit[3] = -1.0
	_check(SlopeOverlay.classify_ring(100.0, summit) == "", "an unknown height on the ring says nothing")


## The overlay's turf keys, on an overlay in the running tree: G the
## first tile alone and the family back, Page Up and Page Down the
## angle dial, Backspace the dial back.
func _test_the_turf_keys_lay_one_tile_and_turn_the_angle_dial() -> void:
	var tiles: Array = ChunkView.SLOPE_LOOK["slope_turf_set"]
	var family := ChunkView.slope_turf_set(PackedStringArray(tiles))
	var single := ChunkView.slope_turf_set(PackedStringArray([tiles[0]]))
	var grass := ChunkView.ground_material("grass")
	var forest := ChunkView.ground_material("forest")
	var was_drawn := ChunkView.slopes_drawn
	ChunkView.set_slopes_drawn(1)
	# Key G: the first tile alone, then the family back.
	var ramp := PackedInt32Array()
	ramp.resize(16)
	HeightIndex.write(Vector2i(200, 300), 4, ramp)
	var overlay := SlopeOverlay.new()
	root.add_child(overlay)
	overlay._unhandled_key_input(_key(KEY_G, false, false))
	_check(ChunkView.slope_turf_single and grass.get_shader_parameter("slope_turf_set") == single and int(forest.get_shader_parameter("slope_turf_variants")) == 1 and int(forest.get_shader_parameter("slope_turf_angles")) == 1 and overlay._label.text.contains("tile 1 alone"), "G lays the first tile alone on every ground, counts 1, and the line says so")
	overlay._unhandled_key_input(_key(KEY_G, false, false))
	_check(not ChunkView.slope_turf_single and grass.get_shader_parameter("slope_turf_set") == family and int(grass.get_shader_parameter("slope_turf_variants")) == 5 and int(grass.get_shader_parameter("slope_turf_angles")) == 4 and overlay._label.text.contains("family of 5 × 4 angles"), "G again lays the family back")
	# Page Up and Page Down: the angle dial, 5 °/m a press, never below 0; Backspace puts it back.
	overlay._unhandled_key_input(_key(KEY_PAGEUP, false, false))
	_check(is_equal_approx(ChunkView.slope_angle_per_metre, 65.0) and is_equal_approx(float(forest.get_shader_parameter("slope_angle_per_metre")), 65.0) and overlay._label.text.contains("20° + 65°/m × rise, to 55°"), "Page Up adds 5 °/m on every ground and the line says so")
	for i in 20:
		overlay._unhandled_key_input(_key(KEY_PAGEDOWN, false, false))
	_check(is_equal_approx(ChunkView.slope_angle_per_metre, 0.0) and is_equal_approx(float(grass.get_shader_parameter("slope_angle_per_metre")), 0.0), "Page Down takes 5 °/m and stops at 0")
	overlay._unhandled_key_input(_key(KEY_BACKSPACE, false, false))
	_check(is_equal_approx(ChunkView.slope_angle_per_metre, 60.0) and is_equal_approx(float(grass.get_shader_parameter("slope_angle_per_metre")), 60.0), "Backspace puts the dial back to the look's")
	overlay.free()
	HeightIndex.clear()
	ChunkView.set_slopes_drawn(was_drawn)
