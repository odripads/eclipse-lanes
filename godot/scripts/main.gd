extends Node
## App shell: builds the battlefield once, then switches between the hero select and
## matches. Command-line (after `--`):
##   --hero N --play         skip the menu and start a match
##   --difficulty easy|normal|hard   how sharply the enemy bots play (default normal)
##   --shoot DIR             scripted autopilot match, writes screenshots to DIR
##   --fps                   measure frame rate in a midlane fight and quit
##   --hitch FILE            record every frame's time over a real-time autopilot match
##   --smoke                 headless: play a full autopilot match through the whole client
##   --music-volume V        music level 0..1 (default 1)
##   --sound                 keep the sound on in a harness run (hitch, fps)
##   --watch [--at S] [--seconds S]  spectate an autopilot match with sound, camera on the
##                           hero; --at skips ahead to game time S, --seconds quits after S
##   --net-test host|join    headless online test (net_test.gd, tools/nettest.sh): --net-ip,
##                           --net-port, --net-seconds, --sim-delay/--sim-jitter/--sim-loss
## Harness runs (shoot, fps, hitch) render 1920x1080 inside whatever window they get, so
## tools/shoot.sh can keep that window small, unfocused and out of the way.

var world: World
var audio: Sfx
var menu: Menu
var battle: Battle
## The online session (Play Online): one for the app's life, shared by the lobby and the
## online matches it starts.
var net: Net
var lobby: Lobby
var args := {}
## Seconds the loading screen stays up at least, once loaded (a key or click skips it).
const LOADING_HOLD := 2.5

var _rec_label: Label
var _fullscreen := false
var _windowed_pos := Vector2i(-1, -1)
var _windowed_size := Vector2i(1600, 900)

func is_fullscreen() -> bool:
	if OS.get_name() == "macOS":
		return _fullscreen
	var m := DisplayServer.window_get_mode()
	return m == DisplayServer.WINDOW_MODE_FULLSCREEN or m == DisplayServer.WINDOW_MODE_EXCLUSIVE_FULLSCREEN

func toggle_fullscreen() -> void:
	set_fullscreen(not is_fullscreen())

func _apply_fullscreen_bounds() -> void:
	if not _fullscreen or OS.get_name() != "macOS" or DisplayServer.get_name() == "headless":
		return
	var scr := DisplayServer.window_get_current_screen()
	DisplayServer.window_set_position(DisplayServer.screen_get_position(scr))
	DisplayServer.window_set_size(DisplayServer.screen_get_size(scr))

func set_fullscreen(enable: bool) -> void:
	if DisplayServer.get_name() == "headless":
		_fullscreen = false
		return
	if OS.get_name() == "macOS":
		var scr := DisplayServer.window_get_current_screen()
		if enable:
			var cur_mode := DisplayServer.window_get_mode()
			if not _fullscreen and cur_mode == DisplayServer.WINDOW_MODE_WINDOWED \
					and not DisplayServer.window_get_flag(DisplayServer.WINDOW_FLAG_BORDERLESS):
				var cur_size := DisplayServer.window_get_size()
				if cur_size.x > 0 and cur_size.y > 0:
					_windowed_pos = DisplayServer.window_get_position()
					_windowed_size = cur_size
			if cur_mode == DisplayServer.WINDOW_MODE_FULLSCREEN \
					or cur_mode == DisplayServer.WINDOW_MODE_EXCLUSIVE_FULLSCREEN:
				DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
			SimBridge.set_macos_fullscreen_chrome(true)
			DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_BORDERLESS, true)
			DisplayServer.window_set_position(DisplayServer.screen_get_position(scr))
			DisplayServer.window_set_size(DisplayServer.screen_get_size(scr))
			_fullscreen = true
			_apply_fullscreen_bounds.call_deferred()
		else:
			SimBridge.set_macos_fullscreen_chrome(false)
			DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_BORDERLESS, false)
			DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
			var usable := DisplayServer.screen_get_usable_rect(scr)
			var w := Vector2i(mini(_windowed_size.x, usable.size.x), mini(_windowed_size.y, usable.size.y))
			if w.x <= 0 or w.y <= 0:
				w = Vector2i(mini(1600, usable.size.x), mini(900, usable.size.y))
			var p := _windowed_pos
			if p.x < usable.position.x or p.y < usable.position.y \
					or p.x + w.x > usable.end.x or p.y + w.y > usable.end.y:
				p = usable.position + (usable.size - w) / 2
			DisplayServer.window_set_size(w)
			DisplayServer.window_set_position(p)
			_fullscreen = false
		return
	_fullscreen = enable
	DisplayServer.window_set_mode(
		DisplayServer.WINDOW_MODE_EXCLUSIVE_FULLSCREEN if enable else DisplayServer.WINDOW_MODE_WINDOWED)

func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_IN or what == NOTIFICATION_WM_WINDOW_FOCUS_IN:
		if _fullscreen and OS.get_name() == "macOS" and DisplayServer.get_name() != "headless":
			SimBridge.set_macos_fullscreen_chrome(true)
			_apply_fullscreen_bounds.call_deferred()

## A small red REC tag in the top-left corner while a recording runs (Recorder).
func _rec_tag() -> void:
	var layer := CanvasLayer.new()
	layer.layer = 100
	add_child(layer)
	_rec_label = Label.new()
	_rec_label.position = Vector2(12, 8)
	_rec_label.add_theme_font_size_override("font_size", 18)
	_rec_label.add_theme_color_override("font_color", Color(1.0, 0.25, 0.2))
	_rec_label.add_theme_color_override("font_outline_color", Color.BLACK)
	_rec_label.add_theme_constant_override("outline_size", 6)
	_rec_label.visible = false
	layer.add_child(_rec_label)

func _process(_dt: float) -> void:
	Recorder.poll()
	if _rec_label == null:
		return
	_rec_label.visible = Recorder.active()
	if Recorder.active():
		if Recorder.blocked():
			_rec_label.text = "REC blocked: turn on Godot in System Settings > Privacy & Security > Screen & System Audio Recording, then reopen Eclipse"
		else:
			var t := int(Recorder.elapsed())
			_rec_label.text = "● REC %d:%02d" % [t / 60, t % 60]

func _ready() -> void:
	# Build after the first frame: a shader created while the engine is still starting
	# the main scene is never freed, and the headless run ended with "1 RID allocations
	# of type ...DummyShader were leaked at exit".
	await get_tree().process_frame
	Settings.load_settings()
	args = _parse(OS.get_cmdline_user_args())
	# the title's backdrop and the loading screen load on worker threads while the world builds
	Art.request(Art.MENU)
	Art.request(Art.LOADING)
	# painted ability icons and the HUD chrome, for the hero select and every match
	Icons.load_all()
	if _harness() and DisplayServer.get_name() != "headless":
		var w := get_window()
		w.content_scale_mode = Window.CONTENT_SCALE_MODE_VIEWPORT
		w.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_KEEP
		w.content_scale_size = Vector2i(1920, 1080)
		DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_NO_FOCUS, true)
	elif DisplayServer.get_name() != "headless" and not args.has("smoke") \
			and not args.has("watch") and not args.has("windowed"):
		set_fullscreen(Settings.get_fullscreen())
	world = World.new()
	add_child(world)
	world.build()
	world.set_quality(String(args.get("quality", Settings.get_quality())))
	audio = Sfx.new()
	add_child(audio)
	audio.apply_settings()
	if args.has("music-volume"):
		audio.set_music_volume(float(args["music-volume"]))
	if args.has("mute") or ((_harness() or args.has("smoke") or args.has("net-test")) and not args.has("sound")):
		audio.toggle_mute()
	net = Net.new()
	net.name = "Net"
	add_child(net)
	net.match_starting.connect(_online_start)
	await world.render_minimap()
	if _harness() or args.has("smoke"):
		var h := Harness.new()
		add_child(h)
		h.run(self, args)
		return
	if args.has("net-test"):
		var test := NetTest.new()
		add_child(test)
		test.run(self, args)
		return
	if Recorder.available():
		_rec_tag()
	menu = Menu.new()
	add_child(menu)
	menu.difficulty = _difficulty_arg()
	menu.setup(world, audio)
	menu.play.connect(start_battle)
	menu.online.connect(open_lobby)
	if args.has("play"):
		start_battle(int(args.get("hero", "0")), not args.has("ranked"))
	elif args.has("watch"):
		_watch()

func _watch() -> void:
	var b := start_battle(int(args.get("hero", "0")), false, int(args.get("seed", "7")))
	b.bridge.set_autopilot(true)
	b.input_enabled = false
	if b.loading:
		await b.loaded
	var skip := int(30.0 * float(args.get("at", "0")))
	for i in skip:
		if b.bridge.winner() >= 0:
			break
		b.bridge.tick()
	if skip > 0:
		b.bridge.take_cues()
		b.bridge.take_spawned()
		b.cur = b.bridge.units()
		b.prev = b.cur
		b.acc = 0.0
	if args.has("scan"):
		_scan(b)
		return
	b.rig.follow = true
	var secs := float(args.get("seconds", "0"))
	if secs > 0.0:
		get_tree().create_timer(secs).timeout.connect(get_tree().quit)

func _harness() -> bool:
	return args.has("shoot") or args.has("fps") or args.has("hitch")

static func _parse(a: PackedStringArray) -> Dictionary:
	var out := {}
	var i := 0
	while i < a.size():
		var k := a[i]
		if k.begins_with("--"):
			k = k.substr(2)
			if i + 1 < a.size() and not a[i + 1].begins_with("--"):
				out[k] = a[i + 1]
				i += 1
			else:
				out[k] = ""
		i += 1
	return out

## Prints one line per game second: time, whether the hero is alive, and how many
## allied / enemy heroes are within 1300 units of it (used to pick a lively stretch to record).
func _scan(b: Battle) -> void:
	var until := float(args.get("scan", "1800"))
	while b.bridge.time() < until and b.bridge.winner() < 0:
		for i in 30:
			b.bridge.tick()
		b.bridge.take_cues()
		b.bridge.take_spawned()
		var u := b.bridge.units()
		var hp := u[Defs.U_HP]
		var me := Vector2(u[Defs.U_X], u[Defs.U_Y])
		var near := [0, 0]
		for j in range(1, 10):
			var o := j * Defs.U_STRIDE
			if u[o + Defs.U_HP] > 0.0 and Vector2(u[o + Defs.U_X], u[o + Defs.U_Y]).distance_to(me) < 1300.0:
				near[int(u[o + Defs.U_TEAM])] += 1
		print("SCAN %d %d %d %d" % [int(b.bridge.time()), 1 if hp > 0.0 else 0, near[0], near[1]])
	get_tree().quit()

func start_battle(hero: int, practice: bool, seed := -1) -> Battle:
	if battle:
		battle.queue_free()
		battle = null
	if menu:
		menu.activate(false)
	battle = Battle.new()
	# in play the loading screen stays up a moment so its art and tip register
	battle.loading_hold = 0.0 if _harness() or args.has("smoke") else LOADING_HOLD
	add_child(battle)
	battle.start(world, audio, hero, practice, seed)
	# the enemy bots play at the menu's (or --difficulty's) level; allies stay normal
	battle.bridge.set_difficulty(1, menu.difficulty if menu else _difficulty_arg())
	battle.leave.connect(_on_leave.bind(hero, practice))
	return battle

func _difficulty_arg() -> int:
	var d := String(args.get("difficulty", "normal")).to_lower()
	return {"easy": 0, "0": 0, "hard": 2, "2": 2}.get(d, 1)

func _on_leave(mode: String, hero: int, practice: bool) -> void:
	if mode == "rematch":
		start_battle.call_deferred(hero, practice)
		return
	if battle:
		battle.queue_free()
		battle = null
	if menu:
		menu.activate(true)
		if mode == "home":
			menu.show_title()

## Play Online (the title's button), or back to it after an online match: the lobby over
## the dimmed vale, on `page`, with `status` under it.
func open_lobby(page: Lobby.Page = Lobby.Page.CHOICE, status := "") -> void:
	if lobby != null:
		lobby.queue_free()
	if menu:
		menu.show_online()
	lobby = Lobby.new()
	add_child(lobby)
	lobby.setup(net, audio, page)
	lobby.set_status(status)
	lobby.back.connect(_close_lobby)

func _close_lobby() -> void:
	if lobby != null:
		lobby.queue_free()
		lobby = null
	net.close()
	if menu:
		menu.show_title()

## The host started a match, or this peer is rejoining one (Net.match_starting): the
## lobby makes way for the Battle, which tells the session once it has loaded.
func _online_start(s: Dictionary) -> void:
	if lobby != null:
		lobby.queue_free()
		lobby = null
	if battle:
		battle.queue_free()
		battle = null
	if menu:
		menu.activate(false)
	battle = Battle.new()
	battle.loading_hold = 0.0 if args.has("net-test") or bool(s.get("rejoin", false)) else LOADING_HOLD
	add_child(battle)
	battle.start_online(world, audio, net, int(s["seat"]), s["lineup"], int(s["mask"]), int(s["seed"]),
		s["difficulty"])
	battle.loaded.connect(net.local_loaded)
	battle.leave.connect(_on_online_leave)

## Out of an online match: home (a bot takes the hero; the host's leaving ends it for
## everyone), back to the session's lobby after the result, or rejoining after the line
## to the host dropped.
func _on_online_leave(mode: String) -> void:
	if battle:
		battle.queue_free()
		battle = null
	if menu:
		menu.activate(true)
	match mode:
		"rejoin":
			var err := net.rejoin()
			open_lobby(Lobby.Page.JOIN, "Reconnecting to %s..." % net.host_address if err == OK \
				else "Couldn't reconnect (error %d)" % err)
		"rematch":
			if net.is_online():
				net.back_to_lobby()
				open_lobby(Lobby.Page.ROOM)
			else:
				open_lobby(Lobby.Page.CHOICE)
		_:
			net.leave()
			if menu:
				menu.show_title()

## Static caches hold materials and textures; drop them while the renderer still exists.
## The dressed unit materials (Models._dressed) stay: the views using them are deleted
## after this, and headless a render instance updated as its node goes then read them
## freed ("material is null" at quit). Script teardown frees them, renderer still up.
func _exit_tree() -> void:
	Recorder.stop()
	if OS.get_name() == "macOS" and DisplayServer.get_name() != "headless":
		SimBridge.set_macos_fullscreen_chrome(false)
	Models._scenes.clear()
	Fx._spark_mats.clear()
	Fx._tex_cache.clear()
	Fx._spark_tex = null
	Fx._streak_tex = null
	Fx._res.clear()
	Fx._quads.clear()
	Fx._ramp_tex = null
	Cursors._tex.clear()
	Portrait.heads.clear()
	Ui._boxes.clear()
	UnitView._ring_tex = null
	UnitView._hero_ring_tex = null
	UnitView._hero_glow_tex = null
	UnitView._sel_tex = null
	UnitView._hover_tex = null
	UnitView._outline_mats.clear()
	UnitView._hit_flash_mat = null
	Landmarks._ward_tex.clear()
	Art.clear()

func _unhandled_input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and not e.echo:
		match (e as InputEventKey).physical_keycode:
			KEY_M:
				audio.toggle_mute()
			KEY_F9:
				if Recorder.available():
					Recorder.toggle()
					if battle:
						battle.hud.toast("Recording to %s" % Recorder.folder() if Recorder.active() else "Recording saved")
			KEY_G:
				var next_q := "high" if world.quality == "balanced" else "balanced"
				world.set_quality(next_q)
				Settings.set_quality(next_q)
				if not _harness() and not args.has("smoke"):
					Settings.save_settings()
				if battle:
					battle.apply_quality(world.quality)
					battle.hud.toast("Graphics: %s" % world.quality.capitalize())
			KEY_F:
				toggle_fullscreen()
				Settings.fullscreen = is_fullscreen()
				if not _harness() and not args.has("smoke"):
					Settings.save_settings()
			KEY_ESCAPE:
				# hero select goes back to the title (menu.gd); Esc on the title quits
				if battle == null and menu and menu.visible and menu.screen == Menu.Screen.TITLE \
						and (menu.settings_ui == null or not menu.settings_ui.is_open()):
					get_tree().quit()
