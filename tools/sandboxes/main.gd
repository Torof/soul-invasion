extends Control
## Soul Invasion — sandboxes: a window to run, stop, describe, create and
## delete the sandboxes (git worktrees beside the game's folder) and the
## game itself. A local tool: its code is tools/sandboxes/ of the repository,
## linked into ~/.local/share/soul-launcher (tools/bin/install.sh), where its
## data and logs stay. It drives the commands soul-play, soul-try and
## soul-stop (tools/bin/, linked into ~/.local/bin).

const BASE := "/home/torof/Desktop/projets-en-cours"
const GAME := BASE + "/soul invasion"
const PREFIX := "soul-invasion-"

var home := OS.get_environment("HOME")
var data_dir := home + "/.local/share/soul-launcher"
## Saved: per sandbox its description, favourite and options.
var data := {"sandboxes": {}, "game": {}}
## Per sandbox: path, branch, when (unix time of the last commit), size.
var infos := {}
## Build folders left without their sandbox: name -> size.
var orphans := {}
## What runs: "game" and sandbox names.
var running := {}
## Work under way per sandbox ("création…", "suppression…").
var busy := {}
## Per sandbox, the controls whose state changes: state label, run button,
## delete button.
var _rows := {}

var _list: VBoxContainer
var _scroll: ScrollContainer
var _game_state: Label
var _game_button: Button
var _status: Label
var _scanning := false
var _polling := false


func _ready() -> void:
	var screen := DisplayServer.screen_get_size()
	get_window().content_scale_factor = clampf(float(screen.y) / 1200.0, 1.0, 2.0)
	get_window().title = "Soul Invasion — sandboxes"
	_load()
	_build()
	_scan()
	var timer := Timer.new()
	timer.wait_time = 2.0
	timer.autostart = true
	timer.timeout.connect(_poll)
	add_child(timer)
	# Development: SOUL_LAUNCHER_SHOT=path saves the window and quits.
	var shot := OS.get_environment("SOUL_LAUNCHER_SHOT")
	if not shot.is_empty():
		await get_tree().create_timer(8.0).timeout
		get_viewport().get_texture().get_image().save_png(shot)
		get_tree().quit()


# --- Data ---------------------------------------------------------------

func _load() -> void:
	var path := data_dir + "/sandboxes.json"
	if FileAccess.file_exists(path):
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if parsed is Dictionary:
			data = parsed
	if not data.has("sandboxes"):
		data["sandboxes"] = {}
	if not data.has("game"):
		data["game"] = {}


func _save() -> void:
	var file := FileAccess.open(data_dir + "/sandboxes.json", FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(data, "  ", true))


func _entry(name: String) -> Dictionary:
	var all: Dictionary = data["sandboxes"]
	if not all.has(name):
		all[name] = {"description": "", "favourite": false, "small": false, "night": false}
	return all[name]


# --- Shell --------------------------------------------------------------

## Runs `command` in bash, blocking: [exit code, standard output]. Call it
## from a worker thread, never the window's (but for quick git queries).
static func sh(command: String) -> Array:
	var output: Array = []
	var home_dir := OS.get_environment("HOME")
	var path := "%s/.local/bin:%s/.cargo/bin:%s" % [home_dir, home_dir, OS.get_environment("PATH")]
	var code := OS.execute("bash", ["-c", "export PATH=%s; %s" % [q(path), command]], output, false)
	return [code, "".join(output)]


static func q(text: String) -> String:
	return "'" + text.replace("'", "'\\''") + "'"


## Runs `work` on a worker thread, then `done` with its result on the
## window's thread.
func _in_background(work: Callable, done: Callable) -> void:
	WorkerThreadPool.add_task(func() -> void:
		var result: Variant = work.call()
		done.call_deferred(result))


## "il y a 3 h" from a unix time.
static func ago(when: int) -> String:
	var seconds := int(Time.get_unix_time_from_system()) - when
	if when <= 0:
		return "?"
	if seconds < 60:
		return "à l'instant"
	if seconds < 3600:
		return "il y a %d min" % (seconds / 60)
	if seconds < 86400:
		return "il y a %d h" % (seconds / 3600)
	return "il y a %d j" % (seconds / 86400)


## "10 nov. 2026, 14 h 05" from a unix time.
static func day(when: int) -> String:
	if when <= 0:
		return "?"
	var d := Time.get_datetime_dict_from_unix_time(when + int(Time.get_time_zone_from_system()["bias"]) * 60)
	var months := ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."]
	return "%d %s %d, %d h %02d" % [d["day"], months[int(d["month"]) - 1], d["year"], d["hour"], d["minute"]]


static func human(kilobytes: int) -> String:
	if kilobytes >= 1 << 20:
		return "%.1f Go" % (float(kilobytes) / float(1 << 20))
	return "%d Mo" % (kilobytes >> 10)


# --- Looking ------------------------------------------------------------

func _scan() -> void:
	if _scanning:
		return
	_scanning = true
	_set_status("Lecture des sandboxes…")
	_in_background(_scan_work, _scan_done)


static func _scan_work() -> Dictionary:
	var found := {}
	var listed: String = sh("git -C %s worktree list --porcelain" % q(GAME))[1]
	var name := ""
	for line in listed.split("\n"):
		if line.begins_with("worktree "):
			var path := line.substr(9)
			name = ""
			if path != GAME and path.get_file().begins_with(PREFIX) and DirAccess.dir_exists_absolute(path + "/client"):
				name = path.get_file().substr(PREFIX.length())
				found[name] = {"path": path, "branch": "sans branche"}
		elif line.begins_with("branch ") and name != "":
			found[name]["branch"] = line.substr(7).replace("refs/heads/", "")
	for each: String in found:
		var info: Dictionary = found[each]
		var p: String = info["path"]
		info["when"] = int(String(sh("git -C %s log -1 --format=%%ct" % q(p))[1]).strip_edges())
		# A worktree's .git file is written when the sandbox is made.
		info["created"] = int(String(sh("stat -c %%Y %s" % q(p + "/.git"))[1]).strip_edges())
		info["pr"] = ""
		# Summed here: OS.execute drops "$1" from a command (no awk).
		var kb := 0
		for line in String(sh("du -sk %s %s 2>/dev/null" % [q(p), q(p + "-target")])[1]).split("\n", false):
			kb += int(line.get_slice("\t", 0))
		info["size"] = human(kb)
	# The pull request of each branch, open or merged (one call for all).
	var prs: String = sh("bash %s" % q(OS.get_environment("HOME") + "/.local/share/soul-launcher/prs.sh"))[1]
	for line in prs.split("\n", false):
		var parts := line.split(" ")
		if parts.size() < 3:
			continue
		for each: String in found:
			var info: Dictionary = found[each]
			if info["branch"] == parts[0] and String(info["pr"]).is_empty():
				info["pr"] = "PR #%s %s" % [parts[1], {"MERGED": "fusionnée : à supprimer", "OPEN": "ouverte", "CLOSED": "fermée"}.get(parts[2], parts[2])]
	var lost := {}
	var targets: String = sh("ls -d %s/%s*-target 2>/dev/null" % [q(BASE), PREFIX])[1]
	for target in targets.split("\n", false):
		var each := target.get_file().substr(PREFIX.length()).trim_suffix("-target")
		if not found.has(each):
			lost[each] = human(int(String(sh("du -sk %s | cut -f1" % q(target))[1]).strip_edges()))
	return {"found": found, "lost": lost}


func _scan_done(result: Dictionary) -> void:
	_scanning = false
	infos = result["found"]
	orphans = result["lost"]
	_set_status("%d sandboxes" % infos.size())
	_fill()
	_poll()


## What runs, every two seconds: only the state of each row changes.
func _poll() -> void:
	if _polling:
		return
	_polling = true
	var work := func() -> Dictionary:
		var now := {}
		for line in String(sh("soul-stop --running")[1]).split("\n", false):
			now[line.strip_edges()] = true
		return now
	var done := func(now: Dictionary) -> void:
		_polling = false
		running = now
		_show_states()
	_in_background(work, done)


func _port(name: String) -> String:
	var file := "%s/%s%s-target/.soul-port" % [BASE, PREFIX, name]
	if name == "work":
		return "7779"
	if FileAccess.file_exists(file):
		return FileAccess.get_file_as_string(file).strip_edges()
	return "?"


# --- Window -------------------------------------------------------------

func _build() -> void:
	var margin := MarginContainer.new()
	margin.set_anchors_preset(Control.PRESET_FULL_RECT)
	for side in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 16)
	add_child(margin)
	var page := VBoxContainer.new()
	page.add_theme_constant_override("separation", 12)
	margin.add_child(page)

	var title := Label.new()
	title.text = "Soul Invasion — sandboxes"
	title.add_theme_font_size_override("font_size", 26)
	page.add_child(title)

	# The game and what acts on everything.
	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 10)
	page.add_child(top)
	var game := Label.new()
	game.text = "Mon jeu (port 7777) :"
	top.add_child(game)
	_game_state = Label.new()
	top.add_child(_game_state)
	_game_button = Button.new()
	_game_button.text = "Lancer"
	_game_button.pressed.connect(_toggle_game)
	top.add_child(_game_button)
	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(spacer)
	for pair in [["Nouvelle sandbox", _new_dialog], ["Rafraîchir", _scan], ["Tout arrêter", _stop_all]]:
		var b := Button.new()
		b.text = pair[0]
		b.pressed.connect(pair[1])
		top.add_child(b)

	page.add_child(HSeparator.new())
	_scroll = ScrollContainer.new()
	_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	page.add_child(_scroll)
	_list = VBoxContainer.new()
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", 10)
	_scroll.add_child(_list)

	_status = Label.new()
	_status.modulate = Color(1, 1, 1, 0.6)
	page.add_child(_status)


func _set_status(text: String) -> void:
	if _status != null:
		_status.text = text


## Builds the list from what is known; favourites first.
func _fill() -> void:
	for child in _list.get_children():
		child.queue_free()
	_rows.clear()
	var names: Array = infos.keys()
	names.sort_custom(func(a: String, b: String) -> bool:
		var fa: bool = _entry(a)["favourite"]
		var fb: bool = _entry(b)["favourite"]
		if fa != fb:
			return fa
		# Then the newest first.
		var ca: int = infos[a].get("created", 0)
		var cb: int = infos[b].get("created", 0)
		if ca != cb:
			return ca > cb
		return a < b)
	for name: String in names:
		_list.add_child(_row(name))
	if not orphans.is_empty():
		_list.add_child(HSeparator.new())
		var head := Label.new()
		head.text = "Dossiers de compilation sans sandbox (recompilables, supprimables sans risque)"
		_list.add_child(head)
		for name: String in orphans:
			var line := HBoxContainer.new()
			var label := Label.new()
			label.text = "%s-target  (%s)" % [name, orphans[name]]
			label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			line.add_child(label)
			var b := Button.new()
			b.text = "Supprimer"
			b.pressed.connect(_delete_orphan.bind(name))
			line.add_child(b)
			_list.add_child(line)
	_show_states()
	# Back to the top, favourites in view, once the new rows are laid out.
	for _frame in 3:
		await get_tree().process_frame
	_scroll.scroll_vertical = 0


## Updates the state of the game and of each row, nothing else (a
## description being typed keeps its focus).
func _show_states() -> void:
	var game_runs := running.has("game")
	_game_state.text = "en marche" if game_runs else "arrêté"
	_game_state.modulate = Color(0.5, 1, 0.5) if game_runs else Color(1, 1, 1, 0.6)
	_game_button.text = "Arrêter" if game_runs else "Lancer"
	for name: String in _rows:
		var row: Dictionary = _rows[name]
		var state: Label = row["state"]
		var run: Button = row["run"]
		var delete: Button = row["delete"]
		var runs := running.has(name)
		if busy.has(name):
			state.text = "  " + str(busy[name])
			state.modulate = Color(1, 0.85, 0.4)
		elif runs:
			state.text = "  en marche, port %s" % _port(name)
			state.modulate = Color(0.5, 1, 0.5)
		else:
			state.text = ""
		run.text = "Arrêter" if runs else "Lancer"
		run.disabled = busy.has(name)
		delete.disabled = busy.has(name)


func _row(name: String) -> Control:
	var info: Dictionary = infos[name]
	var entry := _entry(name)
	var panel := PanelContainer.new()
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	panel.add_child(row)

	var star := Button.new()
	star.text = "★" if entry["favourite"] else "☆"
	star.flat = true
	star.add_theme_font_size_override("font_size", 26)
	star.add_theme_color_override("font_color", Color(1, 0.8, 0.3) if entry["favourite"] else Color(1, 1, 1, 0.5))
	star.tooltip_text = "Favori : en haut de la liste"
	star.pressed.connect(func() -> void:
		entry["favourite"] = not entry["favourite"]
		_save()
		_fill())
	row.add_child(star)

	var middle := VBoxContainer.new()
	middle.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(middle)
	var head := HBoxContainer.new()
	middle.add_child(head)
	var title := Label.new()
	title.text = name
	title.add_theme_font_size_override("font_size", 20)
	head.add_child(title)
	var state := Label.new()
	head.add_child(state)
	var description := LineEdit.new()
	description.text = entry["description"]
	description.placeholder_text = "Description : ce que permet cette sandbox"
	description.text_changed.connect(func(text: String) -> void:
		entry["description"] = text
		_save())
	middle.add_child(description)
	var details := Label.new()
	details.text = "créée le %s · modifiée %s · branche %s · %s sur le disque" % [day(info.get("created", 0)), ago(info.get("when", 0)), info["branch"], info.get("size", "?")]
	details.modulate = Color(1, 1, 1, 0.6)
	middle.add_child(details)
	if not String(info.get("pr", "")).is_empty():
		var pr := Label.new()
		pr.text = info["pr"]
		pr.modulate = Color(1, 0.6, 0.4) if String(info["pr"]).contains("supprimer") else Color(0.6, 0.85, 1)
		head.add_child(pr)

	var options := VBoxContainer.new()
	row.add_child(options)
	for pair in [["small", "Petite carte", "Une vallée de 768 cases : démarre en quelques secondes"], ["night", "Vraies nuits", "Jours et nuits comme dans le jeu ; sinon un jour sans fin"]]:
		var box := CheckBox.new()
		box.text = pair[1]
		box.tooltip_text = pair[2]
		box.button_pressed = entry.get(pair[0], false)
		box.toggled.connect(func(on: bool) -> void:
			entry[pair[0]] = on
			_save())
		options.add_child(box)

	var actions := GridContainer.new()
	actions.columns = 2
	row.add_child(actions)
	var run := Button.new()
	run.custom_minimum_size = Vector2(110, 0)
	run.pressed.connect(func() -> void:
		if running.has(name):
			_stop(name)
		else:
			_launch(name))
	actions.add_child(run)
	var folder := Button.new()
	folder.text = "Dossier"
	folder.pressed.connect(func() -> void: OS.shell_open(info["path"]))
	actions.add_child(folder)
	var log_button := Button.new()
	log_button.text = "Journal"
	log_button.pressed.connect(_show_log.bind(name))
	actions.add_child(log_button)
	var delete := Button.new()
	delete.text = "Supprimer"
	delete.pressed.connect(_delete_dialog.bind(name))
	actions.add_child(delete)
	_rows[name] = {"state": state, "run": run, "delete": delete}
	return panel


# --- Acting -------------------------------------------------------------

func _launch(name: String) -> void:
	var entry := _entry(name)
	var options := ""
	if entry.get("small", false):
		options += " --small"
	if entry.get("night", false):
		options += " --night"
	var log_path := "%s/logs/%s.log" % [data_dir, name]
	sh("setsid -f soul-try%s %s > %s 2>&1 < /dev/null" % [options, q(name), q(log_path)])
	busy[name] = "démarrage… (la première fois, la compilation prend quelques minutes)"
	_show_states()
	get_tree().create_timer(6.0).timeout.connect(func() -> void:
		busy.erase(name)
		_poll())


func _stop(name: String) -> void:
	busy[name] = "arrêt…"
	_show_states()
	var done := func(_code: int) -> void:
		busy.erase(name)
		_poll()
	_in_background(func() -> int: return sh("soul-stop %s" % q(name))[0], done)


func _toggle_game() -> void:
	if running.has("game"):
		_set_status("Arrêt de ton jeu…")
		var done := func(_code: int) -> void:
			_set_status("Ton jeu est arrêté.")
			_poll()
		_in_background(func() -> int: return sh("soul-stop game")[0], done)
	else:
		sh("setsid -f soul-play > %s 2>&1 < /dev/null" % q(data_dir + "/logs/game.log"))
		_set_status("Ton jeu démarre (le serveur met une minute ou deux).")


func _stop_all() -> void:
	_set_status("Arrêt de tout…")
	var done := func(_code: int) -> void:
		_set_status("Tout est arrêté.")
		_poll()
	_in_background(func() -> int: return sh("soul-stop")[0], done)


func _show_log(name: String) -> void:
	var text := ""
	for path in ["%s/logs/%s-preparation.log" % [data_dir, name], "%s/logs/%s.log" % [data_dir, name]]:
		if FileAccess.file_exists(path):
			var lines := FileAccess.get_file_as_string(path).split("\n")
			text += "== %s ==\n%s\n" % [path.get_file(), "\n".join(lines.slice(maxi(0, lines.size() - 80)))]
	var dialog := AcceptDialog.new()
	dialog.title = "Journal — " + name
	var view := TextEdit.new()
	view.text = text if not text.is_empty() else "(pas encore de journal : il apparaît au premier lancement)"
	view.editable = false
	view.custom_minimum_size = Vector2(1000, 560)
	dialog.add_child(view)
	add_child(dialog)
	dialog.popup_centered()


func _new_dialog() -> void:
	var dialog := ConfirmationDialog.new()
	dialog.title = "Nouvelle sandbox"
	dialog.ok_button_text = "Créer"
	var form := VBoxContainer.new()
	form.custom_minimum_size = Vector2(640, 0)
	dialog.add_child(form)
	var name_label := Label.new()
	name_label.text = "Nom (minuscules, chiffres, tirets) :"
	form.add_child(name_label)
	var name_edit := LineEdit.new()
	form.add_child(name_edit)
	var from_label := Label.new()
	from_label.text = "Partir de :"
	form.add_child(from_label)
	var from := OptionButton.new()
	from.add_item("main (à jour)")
	form.add_child(from)
	var taken: String = sh("git -C %s worktree list --porcelain | sed -n 's|^branch refs/heads/||p'" % q(GAME))[1]
	var branches: String = sh("git -C %s branch --format='%%(refname:short)'" % q(GAME))[1]
	for branch in branches.split("\n", false):
		if branch != "main" and not (branch in taken.split("\n", false)):
			from.add_item(branch)
	var description_label := Label.new()
	description_label.text = "Description :"
	form.add_child(description_label)
	var description := LineEdit.new()
	form.add_child(description)
	var note := Label.new()
	note.text = "La sandbox est préparée (serveur compilé, client importé) : quelques minutes."
	note.modulate = Color(1, 1, 1, 0.6)
	form.add_child(note)
	dialog.confirmed.connect(func() -> void:
		var name := name_edit.text.strip_edges()
		var valid := RegEx.create_from_string("^[a-z0-9][a-z0-9-]*$")
		if valid.search(name) == null or infos.has(name) or name.ends_with("-target") or DirAccess.dir_exists_absolute("%s/%s%s" % [BASE, PREFIX, name]):
			_set_status("Nom refusé : « %s » (déjà pris, ou caractères non permis)." % name)
			return
		var source := "" if from.selected == 0 else from.get_item_text(from.selected)
		var entry := _entry(name)
		entry["description"] = description.text
		_save()
		_create(name, source))
	add_child(dialog)
	dialog.popup_centered()
	name_edit.grab_focus()


func _create(name: String, branch: String) -> void:
	var path := "%s/%s%s" % [BASE, PREFIX, name]
	busy[name] = "création et préparation… (quelques minutes)"
	infos[name] = {"path": path, "branch": branch if branch != "" else "sandbox/" + name, "when": int(Time.get_unix_time_from_system()), "size": "?"}
	_fill()
	var log_path := "%s/logs/%s-preparation.log" % [data_dir, name]
	var add := ""
	if branch == "":
		add = "git -C %s fetch -q origin && git -C %s worktree add -q -b %s %s origin/main" % [q(GAME), q(GAME), q("sandbox/" + name), q(path)]
	else:
		add = "git -C %s worktree add -q %s %s" % [q(GAME), q(path), q(branch)]
	var prepare := "cd %s/server && CARGO_TARGET_DIR=%s cargo build -q --release -p server && godot --headless --path %s/client --import && touch %s/client/.godot/.soul-imported" % [q(path), q(path + "-target"), q(path), q(path)]
	var work := func() -> Array:
		var made := sh("(%s) > %s 2>&1" % [add, q(log_path)])
		if made[0] != 0:
			return made
		return sh("(%s) >> %s 2>&1" % [prepare, q(log_path)])
	var done := func(result: Array) -> void:
		busy.erase(name)
		_set_status("%s : %s" % [name, "prête" if result[0] == 0 else "échec, voir son journal"])
		_scan()
	_in_background(work, done)


func _delete_dialog(name: String) -> void:
	var info: Dictionary = infos[name]
	var p: String = info["path"]
	var dirty := String(sh("git -C %s status --porcelain" % q(p))[1]).split("\n", false).size()
	var ahead := int(String(sh("git -C %s rev-list --count @{u}..HEAD 2>/dev/null || git -C %s rev-list --count origin/main..HEAD" % [q(p), q(p)])[1]).strip_edges())
	var dialog := ConfirmationDialog.new()
	dialog.title = "Supprimer « %s » ?" % name
	dialog.ok_button_text = "Supprimer"
	var text := "Le dossier de la sandbox et sa compilation (%s) seront supprimés." % info.get("size", "?")
	if info["branch"] != "sans branche":
		text += "\nLa branche git « %s » est gardée : le travail reste récupérable." % info["branch"]
	if dirty > 0:
		text += "\n\n⚠ %d fichier(s) modifié(s) jamais enregistré(s) dans git : ils seront perdus." % dirty
	if ahead > 0:
		text += "\n⚠ %d commit(s) pas encore envoyé(s) sur GitHub (ils restent dans la branche locale)." % ahead
	dialog.dialog_text = text
	dialog.confirmed.connect(_delete.bind(name))
	add_child(dialog)
	dialog.popup_centered()


func _delete(name: String) -> void:
	var p: String = infos[name]["path"]
	if not p.begins_with(BASE + "/" + PREFIX) or p == GAME or name.is_empty():
		return
	busy[name] = "suppression…"
	_show_states()
	var work := func() -> int:
		sh("soul-stop %s" % q(name))
		sh("git -C %s worktree remove --force --force %s" % [q(GAME), q(p)])
		sh("rm -rf %s %s" % [q(p), q(p + "-target")])
		sh("git -C %s worktree prune" % q(GAME))
		return 0
	var done := func(_code: int) -> void:
		busy.erase(name)
		(data["sandboxes"] as Dictionary).erase(name)
		_save()
		_set_status("%s supprimée." % name)
		_scan()
	_in_background(work, done)


func _delete_orphan(name: String) -> void:
	var target := "%s/%s%s-target" % [BASE, PREFIX, name]
	var dialog := ConfirmationDialog.new()
	dialog.title = "Supprimer %s-target ?" % name
	dialog.dialog_text = "Un dossier de compilation sans sandbox (%s).\nIl ne contient que des fichiers recompilables." % orphans[name]
	var done := func(_code: int) -> void:
		_set_status("%s-target supprimé." % name)
		_scan()
	dialog.confirmed.connect(func() -> void:
		_in_background(func() -> int: return sh("rm -rf %s" % q(target))[0], done))
	add_child(dialog)
	dialog.popup_centered()
