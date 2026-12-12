extends Node
## App shell: builds the battlefield once, then switches between the champion select and
## matches. Command-line (after `--`):
##   --hero N --play         skip the menu and start a match
##   --shoot DIR             scripted autopilot match, writes screenshots to DIR
##   --fps                   measure frame rate in a midlane fight and quit
##   --smoke                 headless: play a full autopilot match through the whole client

var world: World
var audio: Sfx
var menu: Menu
var battle: Battle
var args := {}

func _ready() -> void:
	args = _parse(OS.get_cmdline_user_args())
	world = World.new()
	add_child(world)
	world.build()
	world.set_quality(String(args.get("quality", "balanced")))
	audio = Sfx.new()
	add_child(audio)
	if args.has("mute") or args.has("smoke") or args.has("shoot") or args.has("fps"):
		audio.toggle_mute()
	await world.render_minimap()
	if args.has("shoot") or args.has("fps") or args.has("smoke"):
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
