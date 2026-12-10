extends Node
## The connection to the server (autoload `Net`).
##
## Owns the single WebSocket (D25), speaks the handshake, and turns server
## messages into signals. Decides nothing about the world (D03, D05).

signal connected(tick: int, body: int)
signal world_state(width: int, height: int, chunk_size: int, materials: Array, night: bool)
## The clock: {"tick", "ticks_per_second", "ticks_per_day", "days_per_year",
## "time_scale_permille"}, with world_state.
signal clock(clock: Dictionary)
## The kinds of tree, sent with the world's state, before it.
signal species(species: Array)
signal chunk(x: int, y: int, chunk: Dictionary)
## The fruit of a chunk held moved, nothing else of it (protocol v29,
## D48): the level each of its trees and plants shows now, in the order of
## its frame (Protocol.decode_chunk's `fruit` and `plant_fruit`).
signal chunk_fruit(x: int, y: int, fruit: PackedByteArray, plant_fruit: PackedByteArray)
## The bodies standing in a chunk, right after its frame (when any).
signal chunk_bodies(x: int, y: int, bodies: Array)
## The kinds of shrub, plant and mushroom ({id, name, family, height_cm}),
## in the order chunks' plants refer to them.
signal flora(flora: Array)
signal chunk_hidden(x: int, y: int)
signal body_walks(body: int, at: Vector2, route: Array, arrivals: Array, speed_cm_per_s: int, tick: int)
signal body_stopped(body: int, at: Vector2)
signal body_left(body: int)
## A new order that could not even set off (protocol v21): reason as for
## body_blocked, what the body sees barring its way.
signal move_refused(body: int, x: int, y: int, reason: String)
## The piloted body stopped for good short of tile (x, y), at `at` (mm):
## reason: water | rock | no_way (BlockedNotice has the words).
signal body_blocked(body: int, at: Vector2, x: int, y: int, reason: String)
## What the piloted body thinks as it decides how to go on (protocol v22),
## about the place `at` (mm): kind skirting (side left | right), way_seen
## or no_way (UiWords has the words).
signal body_thinks(body: int, kind: String, side: String, at: Vector2)
signal body_condition(body: int, condition: Dictionary)
signal body_sleeps(body: int, asleep: bool)
signal body_died(body: int, cause: String)
signal body_assigned(body: int)
signal item_added(item: Dictionary, by: int)
signal item_removed(item: int, x: int, y: int, by: int)
## act: pick_up | drop | hold | stow | eat; reason: unknown | out_of_reach |
## not_carried | too_heavy | not_food | not_water.
signal act_refused(body: int, act: String, item: int, reason: String)
## held: {} or {"id", "material"}; carried: Array of the same.
signal inventory(body: int, held: Dictionary, carried: Array, load_g: int, capacity_g: int)
signal body_holds(body: int, item: Dictionary)
signal night_fell(day: int)
## A new season began at dawn (protocol v24): spring | summer | autumn |
## winter, of `year` (from 1).
signal season_started(year: int, season: String)
## A drink at tile (x, y) was refused (protocol v24): reason out_of_reach |
## not_water | unknown.
signal drink_refused(body: int, x: int, y: int, reason: String)
signal day_started(day: int, tick: int)
signal disconnected(reason: String)
## Development tools on (the server runs with --dev): the whole map,
## coarse, one letter a cell of `cell` tiles (see the protocol).
signal dev_overview(cell: int, width: int, height: int, cells: String)
## The land around the body, coarse, to draw past the chunks held: one
## letter a cell of `cell` tiles from cell (x, y) (see the protocol).
signal far_view(cell: int, x: int, y: int, width: int, height: int, cells: String)

const DEFAULT_URL := "ws://127.0.0.1:7777"
## Seconds between two attempts to come back once the connection is lost
## (the server restarted, say). Zero: never.
const RECONNECT_AFTER := 3.0
## Seconds between two attempts while this client has never been
## welcomed yet (the server just starting beside it): sooner.
const FIRST_TRY_AFTER := 0.3
## The main thread's time a frame for the messages come in, in
## microseconds: at least one is handled, the rest wait for the next frame
## in the order they came. Before (audit F2, 18 November 2026), a frame
## handled all of them: the 361 chunks of a login in one frame of 0.4 to
## 0.6 s, the eight the screen shows built only after the others.
const PACKET_BUDGET_USEC := 6000

var _peer := WebSocketPeer.new()
var _state := WebSocketPeer.STATE_CLOSED
var _hello_sent := false
var _url := DEFAULT_URL
var _reconnect_in := 0.0
## Whether a server ever welcomed this client.
var _ever_welcomed := false
## The content ids of the world's materials, in order: a chunk frame names
## its items' materials by their index.
var _material_ids := PackedStringArray()

## The chunk frames held, in view and lately left behind (D4), in
## memory only, and the world they belong to: kept across a
## reconnection to the same world.
var frames := FrameCache.new()
var world_id := ""
## Whether the last `world_state` was of the world already held: the
## chunks held are kept, not built again.
var same_world := false

## The window of chunks held, as the server's last `view` told it, and
## those of it not received yet on this connection, as a frame or a
## `chunk_same` (chunk -> true): the loading screen lifts once none is
## left (window_received). The server sends `view` before the chunks.
var window := Rect2i()
var _window_told := false
var _window_due: Dictionary = {}
var _received_here: Dictionary = {}

## True once the server has welcomed us.
var is_ready := false
## Whether the server runs with --dev (it sent its overview).
var dev := false
## The body this client pilots, or -1 when only watching.
var body := -1


func connect_to(url: String = DEFAULT_URL) -> void:
	_hello_sent = false
	is_ready = false
	dev = false
	body = -1
	_window_told = false
	_window_due.clear()
	_received_here.clear()
	_url = url
	_reconnect_in = 0.0
	_peer = WebSocketPeer.new()
	# The development overview is the largest message (up to 512 × 512
	# letters); Godot's default inbound buffer (64 KiB) would drop it.
	_peer.inbound_buffer_size = 1 << 20
	var err := _peer.connect_to_url(url)
	if err != OK:
		disconnected.emit("cannot connect to %s (error %d)" % [url, err])
		_reconnect_in = _retry_after()
	else:
		# Connecting: a refusal shows as the peer closed at the next poll,
		# which must count as a loss and be retried (the server not up yet).
		_state = WebSocketPeer.STATE_CONNECTING


## Development only: stand the body near a tile at once (--dev servers).
func send_dev_teleport(x: int, y: int) -> void:
	if is_ready and body >= 0 and dev:
		_send(Protocol.dev_teleport(x, y))


func send_move_to(x: int, y: int) -> void:
	if is_ready and body >= 0:
		_send(Protocol.move_to(x, y))


func send_eat(item: int) -> void:
	if is_ready and body >= 0:
		_send(Protocol.eat(item))


func send_drink(x: int, y: int) -> void:
	if is_ready and body >= 0:
		_send(Protocol.drink(x, y))


func send_pick_up(item: int) -> void:
	if is_ready and body >= 0:
		_send(Protocol.pick_up(item))


func send_drop(item: int) -> void:
	if is_ready and body >= 0:
		_send(Protocol.drop(item))


func send_hold(item: int) -> void:
	if is_ready and body >= 0:
		_send(Protocol.hold(item))


func send_stow(item: int) -> void:
	if is_ready and body >= 0:
		_send(Protocol.stow(item))


func send_sleep() -> void:
	if is_ready and body >= 0:
		_send(Protocol.sleep())


func send_wake() -> void:
	if is_ready and body >= 0:
		_send(Protocol.wake())


func _send(message: Dictionary) -> void:
	_peer.send_text(Protocol.encode(message))


func _exit_tree() -> void:
	# Leave with a closing handshake rather than a reset.
	if _peer.get_ready_state() == WebSocketPeer.STATE_OPEN:
		_peer.close()
		_peer.poll()


func _process(_delta: float) -> void:
	_peer.poll()
	var state := _peer.get_ready_state()
	if state == WebSocketPeer.STATE_OPEN:
		if not _hello_sent:
			_hello_sent = true
			_send(Protocol.hello(world_id, frames.held()))
		var started := Time.get_ticks_usec()
		while _peer.get_available_packet_count() > 0:
			if Time.get_ticks_usec() - started >= PACKET_BUDGET_USEC:
				break
			var t := DevTiming.start()
			DevWatchdog.phase = DevWatchdog.NETWORK
			var packet := _peer.get_packet()
			if _peer.was_string_packet():
				_handle(Protocol.decode(packet.get_string_from_utf8()))
			elif Protocol.binary_kind(packet) == Protocol.BINARY_FAR_VIEW:
				_handle_far_view(packet)
			else:
				_handle_chunk(packet)
			DevWatchdog.phase = DevWatchdog.ELSEWHERE
			DevTiming.add("network messages", t)
	elif state == WebSocketPeer.STATE_CLOSED and _state != WebSocketPeer.STATE_CLOSED:
		is_ready = false
		disconnected.emit("connection closed (code %d), retrying" % _peer.get_close_code())
		_reconnect_in = _retry_after()
	_state = state
	if _reconnect_in > 0.0 and RECONNECT_AFTER > 0.0:
		_reconnect_in -= _delta
		if _reconnect_in <= 0.0:
			connect_to(_url)


## Seconds before the next attempt to connect.
func _retry_after() -> float:
	return RECONNECT_AFTER if _ever_welcomed else FIRST_TRY_AFTER


## A fine point from the wire, in millimetres.
static func point(p: Variant) -> Vector2:
	if p is Dictionary:
		return Vector2(float(p.get("x", 0)), float(p.get("y", 0)))
	return Vector2.ZERO


## The ticks a walk reaches its waypoints at (`arrivals`), as ints.
static func arrivals(list: Variant) -> Array:
	var ticks: Array = []
	if list is Array:
		for t: Variant in list:
			ticks.append(int(t))
	return ticks


## A chunk's binary frame: decoded (Protocol.decode_chunk) and told.
func _handle_chunk(bytes: PackedByteArray) -> void:
	var decoded := Protocol.decode_chunk(bytes, _material_ids)
	if decoded.is_empty():
		push_warning("a chunk frame that does not decode (%d bytes)" % bytes.size())
		return
	frames.received(Vector2i(int(decoded["x"]), int(decoded["y"])), bytes)
	_came(Vector2i(int(decoded["x"]), int(decoded["y"])))
	chunk.emit(int(decoded["x"]), int(decoded["y"]), decoded)


## The far view's binary message: decoded (Protocol.decode_far_view) and
## told.
func _handle_far_view(bytes: PackedByteArray) -> void:
	var far := Protocol.decode_far_view(bytes)
	if far.is_empty():
		push_warning("a far view that does not decode (%d bytes)" % bytes.size())
		return
	far_view.emit(int(far["cell"]), int(far["x"]), int(far["y"]), int(far["width"]), int(far["height"]), str(far["cells"]))


## `chunk_same`: the chunk is held at that version already, or kept out
## of view (shown again from its frame), or the server is told it is not.
func _same(x: int, y: int, version: int) -> void:
	var key := Vector2i(x, y)
	match frames.same(key, version):
		FrameCache.HELD:
			_came(key)
		FrameCache.RESTORED:
			_came(key)
			var decoded := Protocol.decode_chunk(frames.live[key], _material_ids)
			chunk.emit(x, y, decoded)
		FrameCache.MISSING:
			_send(Protocol.chunk_missing(x, y))


## Chunk `key` came on this connection (its frame, or `chunk_same`).
func _came(key: Vector2i) -> void:
	_received_here[key] = true
	_window_due.erase(key)


## Whether every chunk of the window held came on this connection: false
## until the server told the window (`view`).
func window_received() -> bool:
	return _window_told and _window_due.is_empty()


## `chunk_fruit` (v29, D48): the levels put in the frame held, so a later
## `chunk_same` shows them, and told; if the chunk is not held at that
## version with as many trees and plants, the server is told it is
## missing and sends its frame.
func _fruit(x: int, y: int, version: int, trees: String, plants: String) -> void:
	var key := Vector2i(x, y)
	var fruit := Protocol.fruit_levels(trees)
	var plant_fruit := Protocol.fruit_levels(plants)
	var held: PackedByteArray = frames.live.get(key, PackedByteArray())
	var with := PackedByteArray()
	if fruit["ok"] and plant_fruit["ok"] and FrameCache.version_of(held) == version:
		with = Protocol.with_fruit(held, fruit["levels"], plant_fruit["levels"])
	if with.is_empty():
		_send(Protocol.chunk_missing(x, y))
		return
	frames.live[key] = with
	chunk_fruit.emit(x, y, fruit["levels"], plant_fruit["levels"])


## `view`: the chunks held outside the window are left, their frames kept.
func _view(held: Rect2i) -> void:
	window = held
	_window_told = true
	_window_due.clear()
	for key: Vector2i in _received_here.keys():
		if not held.has_point(key):
			_received_here.erase(key)
	for y in range(held.position.y, held.end.y):
		for x in range(held.position.x, held.end.x):
			if not _received_here.has(Vector2i(x, y)):
				_window_due[Vector2i(x, y)] = true
	for key in frames.view(held):
		chunk_hidden.emit(key.x, key.y)


func _handle(message: Dictionary) -> void:
	match message.get("type", ""):
		"welcome":
			if int(message.get("protocol_version", 0)) != Protocol.PROTOCOL_VERSION:
				disconnected.emit("server speaks protocol v%s" % message.get("protocol_version"))
				_peer.close()
				return
			is_ready = true
			_ever_welcomed = true
			var assigned: Variant = message.get("body")
			body = int(assigned) if assigned != null else -1
			connected.emit(int(message.get("tick", 0)), body)
		"world_state":
			var world := str(message.get("world", ""))
			same_world = not world.is_empty() and world == world_id
			if not same_world:
				frames.clear()
			world_id = world
			_material_ids.clear()
			for m in message.get("materials", []):
				_material_ids.append(str(m.get("id", "")))
			species.emit(message.get("species", []))
			flora.emit(message.get("flora", []))
			world_state.emit(
				int(message.get("width", 0)),
				int(message.get("height", 0)),
				int(message.get("chunk_size", 0)),
				message.get("materials", []),
				bool(message.get("night", false))
			)
			clock.emit(message.get("clock", {}))
		"chunk_bodies":
			chunk_bodies.emit(int(message.get("x", 0)), int(message.get("y", 0)), message.get("bodies", []))
		"chunk_same":
			_same(int(message.get("x", 0)), int(message.get("y", 0)), int(message.get("version", -1)))
		"chunk_fruit":
			_fruit(
				int(message.get("x", 0)),
				int(message.get("y", 0)),
				int(message.get("version", -1)),
				str(message.get("trees", "")),
				str(message.get("plants", ""))
			)
		"view":
			_view(Rect2i(
				int(message.get("x", 0)),
				int(message.get("y", 0)),
				int(message.get("width", 0)),
				int(message.get("height", 0))
			))
		"body_left":
			body_left.emit(int(message.get("body", -1)))
		"dev_overview":
			dev = true
			dev_overview.emit(
				int(message.get("cell", 8)),
				int(message.get("width", 0)),
				int(message.get("height", 0)),
				str(message.get("cells", ""))
			)
		"body_condition":
			body_condition.emit(int(message.get("body", -1)), message.get("condition", {}))
		"body_sleeps":
			body_sleeps.emit(int(message.get("body", -1)), bool(message.get("asleep", false)))
		"body_died":
			body_died.emit(int(message.get("body", -1)), str(message.get("cause", "")))
		"body_assigned":
			var assigned: Variant = message.get("body")
			body = int(assigned) if assigned != null else -1
			body_assigned.emit(body)
		# `by`: the body that laid, took or ate it (v31); -1 when the
		# world's own (left out on the wire).
		"item_added":
			item_added.emit(message.get("item", {}), int(message.get("by", -1)))
		"item_removed":
			item_removed.emit(
				int(message.get("item", -1)),
				int(message.get("x", 0)),
				int(message.get("y", 0)),
				int(message.get("by", -1))
			)
		"act_refused":
			act_refused.emit(
				int(message.get("body", -1)),
				str(message.get("act", "")),
				int(message.get("item", -1)),
				str(message.get("reason", ""))
			)
		"inventory":
			var held: Variant = message.get("held")
			inventory.emit(
				int(message.get("body", -1)),
				held if held is Dictionary else {},
				message.get("carried", []),
				int(message.get("load_g", 0)),
				int(message.get("capacity_g", 0))
			)
		"body_holds":
			var item: Variant = message.get("item")
			body_holds.emit(int(message.get("body", -1)), item if item is Dictionary else {})
		"night_fell":
			night_fell.emit(int(message.get("day", 0)))
		"body_walks":
			var route: Array = []
			for p in message.get("route", []):
				route.append(point(p))
			body_walks.emit(
				int(message.get("body", -1)),
				point(message.get("at", {})),
				route,
				arrivals(message.get("arrivals", [])),
				int(message.get("speed_cm_per_s", 0)),
				int(message.get("tick", 0))
			)
		"body_stopped":
			body_stopped.emit(int(message.get("body", -1)), point(message.get("at", {})))
		"move_refused":
			move_refused.emit(
				int(message.get("body", -1)),
				int(message.get("x", 0)),
				int(message.get("y", 0)),
				str(message.get("reason", ""))
			)
		"body_blocked":
			body_blocked.emit(
				int(message.get("body", -1)),
				point(message.get("at", {})),
				int(message.get("x", 0)),
				int(message.get("y", 0)),
				str(message.get("reason", ""))
			)
		"body_thinks":
			var thought: Dictionary = message.get("thought", {})
			body_thinks.emit(
				int(message.get("body", -1)),
				str(thought.get("kind", "")),
				str(thought.get("side", "")),
				point(message.get("at", {}))
			)
		"day_started":
			day_started.emit(int(message.get("day", 0)), int(message.get("tick", 0)))
		"season_started":
			season_started.emit(int(message.get("year", 1)), str(message.get("season", "")))
		"drink_refused":
			drink_refused.emit(
				int(message.get("body", -1)),
				int(message.get("x", 0)),
				int(message.get("y", 0)),
				str(message.get("reason", ""))
			)
		"protocol_mismatch":
			disconnected.emit("server expects protocol v%s" % message.get("expected"))
		"pong":
			pass
		_:
			push_warning("unknown server message: %s" % message.get("type", ""))
