extends Node
## App shell: builds the battlefield once, then switches between the champion select and
## matches. Command-line (after `--`):
##   --hero N --play         skip the menu and start a match
##   --shoot DIR             scripted autopilot match, writes screenshots to DIR
##   --fps                   measure frame rate in a midlane fight and quit
##   --hitch FILE            record every frame's time over a real-time autopilot match
##   --smoke                 headless: play a full autopilot match through the whole client
## Harness runs (shoot, fps, hitch) render 1920x1080 inside whatever window they get, so
## tools/shoot.sh can keep that window small, unfocused and out of the way.

var world: World
var audio: Sfx
var menu: Menu
var battle: Battle
var args := {}

func _ready() -> void:
	# Build after the first frame: a shader created while the engine is still starting
	# the main scene is never freed, and the headless run ended with "1 RID allocations
	# of type ...DummyShader were leaked at exit".
	await get_tree().process_frame
	args = _parse(OS.get_cmdline_user_args())
	if _harness() and DisplayServer.get_name() != "headless":
		var w := get_window()
		w.content_scale_mode = Window.CONTENT_SCALE_MODE_VIEWPORT
		w.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_KEEP
		w.content_scale_size = Vector2i(1920, 1080)
		DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_NO_FOCUS, true)
	world = World.new()
	add_child(world)
	world.build()
	world.set_quality(String(args.get("quality", "balanced")))
	audio = Sfx.new()
	add_child(audio)
	if args.has("mute") or _harness() or args.has("smoke"):
		audio.toggle_mute()
	await world.render_minimap()
	if _harness() or args.has("smoke"):
		var h := Harness.new()
		add_child(h)
		h.run(self, args)
		return
	menu = Menu.new()
	add_child(menu)
	menu.setup(world, audio)
	menu.play.connect(start_battle)
	if args.has("play"):
		start_battle(int(args.get("hero", "0")), not args.has("ranked"))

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

func start_battle(hero: int, practice: bool, seed := -1) -> Battle:
	if battle:
		battle.queue_free()
		battle = null
	if menu:
		menu.activate(false)
	battle = Battle.new()
	add_child(battle)
	battle.start(world, audio, hero, practice, seed)
	battle.leave.connect(_on_leave.bind(hero, practice))
	return battle

func _on_leave(restart: bool, hero: int, practice: bool) -> void:
	if restart:
		start_battle.call_deferred(hero, practice)
		return
	battle.queue_free()
	battle = null
	if menu:
		menu.activate(true)

## Static caches hold materials and textures; drop them while the renderer still exists.
func _exit_tree() -> void:
	Models._dressed.clear()
	Models._scenes.clear()
	Fx._spark_mats.clear()
	Fx._tex_cache.clear()
	Fx._spark_tex = null
	Fx._res.clear()
	Fx._quads.clear()
	Fx._ramp_tex = null
	Cursors._tex.clear()
	Portrait.heads.clear()
	Ui._boxes.clear()
	UnitView._ring_tex = null
	UnitView._sel_tex = null
	Landmarks._ward_tex.clear()

func _unhandled_input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and not e.echo:
		match (e as InputEventKey).physical_keycode:
			KEY_M:
				audio.toggle_mute()
			KEY_G:
				world.set_quality("high" if world.quality == "balanced" else "balanced")
				if battle:
					battle.hud.toast("Graphics: %s" % world.quality.capitalize())
			KEY_F:
				var full := DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN
				DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED if full else DisplayServer.WINDOW_MODE_FULLSCREEN)
			KEY_ESCAPE:
				if battle == null and menu and menu.visible:
					get_tree().quit()
