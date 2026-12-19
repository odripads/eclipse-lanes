extends SceneTree
## Spell effect contact sheets: the real spells, staged through Fx (the same spell(), zone,
## missile and projectile entry points a match uses) on the real lit battlefield at the match
## camera, with two heroes for scale. Needs a window; run it off-screen, with a fixed step so
## particles keep in time with the sheet's clock:
##   sh tools/offscreen.sh --fixed-fps 30 -s tools/fxsheet.gd -- OUT.png [--hero 2,3] [--spell 2:0,5:3]
##       rows = spells, columns = telegraph, contact, +0.1, +0.25, +0.5, +1.0 s
##   ... -- OUT.png --grey 1     every area spell side by side at its peak, in greyscale
##   ... -- OUT.png --shots 1    every ranged hero's basic attack shot, close up
## Options: --px 400x320 (a cell), --at X,Y (sim units), --times 0,0.1,0.3 (from contact),
## --colour 1 (with --grey: keep the colours), --quality balanced|high|low, --wide 1.4,
## --trees 1 (keep the foliage)

const DT := 1.0 / 30.0
const NAMES := [
	["Shackleshot", "Powershot", "Windrun", "Focus Volley"],
	["Great Cleave", "Warcry", "Storm Hammer", "God's Strength"],
	["Crystal Nova", "Arcane Mend", "Frostbite", "Glacial Comet"],
	["Avalanche", "Craggy Exterior", "Aftershock", "Landslide"],
	["Phantom Strike", "Stifling Dagger", "Venom Edge", "Deathmark"],
	["Dragonfire", "Ignite", "Light Strike Array", "Inferno"],
	["Sprout", "Living Grove", "Nature's Call", "Overgrowth"],
	["Counter Helix", "Battle Fervor", "Berserker's Call", "Culling Blade"],
	["Soul Drain", "Hex", "Earth Spike", "Wraith Swarm"],
	["Scatter Shot", "Clockwork Grenade", "Shrapnel", "Big Bertha"],
	["Magic Missile", "Wave of Terror", "Shrike Cry", "Nether Swap"],
	["Overwhelming Odds", "Press the Attack", "", "Duel"],
	["Shardstrike", "Glass Wall", "Refraction", "Kinetic Field"],
	["Peal", "Ward Chime", "Hallowed Grave", "Choir of Bells"],
	["Summon Spirit Bear", "Spirit Link", "Savage Roar", "True Form"],
	["Grave Chill", "Soul Assumption", "", "Summon Familiars"]]
## The area spells of the greyscale sheet, with the moment (from contact) each is judged at.
const AREAS := [["2:0", 0.2], ["2:3", 0.2], ["3:2", 0.22], ["3:3", 1.2], ["3:0", 0.15], ["5:0", 0.15],
	["5:1", 1.2], ["5:2", 0.15], ["5:3", 0.35], ["6:1", 1.5], ["6:3", 0.45], ["7:0", 0.8], ["7:2", 0.17],
	["8:2", 0.3], ["8:3", 1.5], ["9:0", 0.12], ["9:1", 0.15], ["9:2", 1.5], ["9:3", 0.35], ["10:1", 0.2],
	["10:2", 0.2], ["11:0", 0.15], ["11:3", 0.6], ["12:0", 0.15], ["12:2", 1.2], ["12:3", 0.5],
	["13:0", 0.2], ["13:3", 0.35], ["14:2", 0.2], ["14:3", 0.3], ["15:9", 0.15], ["1:0", 0.12],
	["1:2", 0.12], ["0:3", 1.2], ["0:1", 0.2], ["2:1", 0.4], ["12:1", 1.0]]

var _opt := {"px": "400x320", "at": "1500,3300", "hero": "", "spell": "", "grey": "", "shots": "", "colour": "",
	"times": "", "quality": "balanced", "wide": "1.0", "heroes": "1", "cols": "7", "trees": ""}
var out := ""
var world: World
var fx: Fx
var units: UnitLayer
var vp: SubViewport
var cam: Camera3D
var label: Label
var here := Vector2.ZERO
var clock := 0.0
var missiles: Array = []
var zones: Array = []
var shots: Array = []
var models := {}

func _initialize() -> void:
	var a := OS.get_cmdline_user_args()
	out = a[0]
	var i := 1
	while i + 1 < a.size():
		_opt[a[i].trim_prefix("--")] = a[i + 1]
		i += 2
	_run.call_deferred()

func _run() -> void:
	world = World.new()
	root.add_child(world)
	world.build()
	world.set_quality(_opt["quality"])
	root.msaa_3d = Viewport.MSAA_DISABLED
	root.disable_3d = true
	if _opt["trees"] == "":   # foliage over the marks would hide what is being judged
		for n: Node3D in world.tree_nodes + world.shrub_nodes + world.shadow_proxies:
			n.visible = false
	var xy := String(_opt["at"]).split(",")
	here = Vector2(float(xy[0]), float(xy[1]))
	var px := String(_opt["px"]).split("x")
	vp = SubViewport.new()
	vp.size = Vector2i(int(px[0]), int(px[1]))
	vp.world_3d = root.world_3d
	vp.msaa_3d = Viewport.MSAA_2X
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	root.add_child(vp)
	cam = Camera3D.new()
	cam.near = 0.5
	cam.far = 220.0
	vp.add_child(cam)
	cam.current = true
	label = Label.new()
	label.position = Vector2(6, 2)
	label.add_theme_font_size_override("font_size", 17)
	label.add_theme_color_override("font_outline_color", Color.BLACK)
	label.add_theme_constant_override("outline_size", 6)
	vp.add_child(label)
	units = UnitLayer.new()
	units.world = world
	root.add_child(units)
	fx = Fx.new()
	root.add_child(fx)
	fx.setup(world, units)
	_frame(here, 30.0)   # warm-up only counts for what the camera sees
	var t0 := Time.get_ticks_usec()
	var made := fx.warm_up(here)
	print("warm_up %.1f ms" % ((Time.get_ticks_usec() - t0) / 1000.0))
	for k in 4:
		await process_frame
	fx.clear_transient()
	for n: Node in made:
		n.queue_free()
	for k in 2:
		await process_frame
	var c0 := _compiled()
	if _opt["grey"] != "":
		await _grey()
	elif _opt["shots"] != "":
		await _shots()
	else:
		await _sheet()
	print("pipelines compiled while casting: ", _compiled() - c0)
	quit()

func _pipes() -> Array:
	return [Performance.PIPELINE_COMPILATIONS_CANVAS, Performance.PIPELINE_COMPILATIONS_MESH,
			Performance.PIPELINE_COMPILATIONS_SURFACE, Performance.PIPELINE_COMPILATIONS_DRAW,
			Performance.PIPELINE_COMPILATIONS_SPECIALIZATION].map(func(m: int) -> int: return int(Performance.get_monitor(m)))

func _compiled() -> int:
	return _pipes().reduce(func(a: int, b: int) -> int: return a + b, 0)

# ------------------------------------------------------------------ what the sim sends

## A spell as the sim plays it: {"ev": [[t, kind, from, to, radius, duration, slot]], "mi":
## [[t0, t1, kind, from, to]], "zo": [[t0, t1, kind, from, to, radius, follow]], "hit": contact time,
## "w": metres of ground across the cell, "c": where the camera looks}. Positions are offsets.
func _script(h: int, s: int) -> Dictionary:
	var c := Vector2(-190, 60)   # the caster
	var t := Vector2(60, -20)    # the target
	var d := (t - c).normalized()
	var o := Vector2.ZERO
	var k := "%d:%d" % [h, s]
	match k:
		"0:0": return {"ev": [[0, 1, c, t, 40, .3], [0, 7, t, t, 40, .5], [0, 8, t, t + d * 190, 30, 1.6]], "hit": 0.0, "w": 13}
		"0:1": return {"ev": [[0, 2, c * 2, c * 2 + d * 900, 60, .35]], "hit": 0.0, "w": 22, "u": [c * 2, t]}
		"0:2": return {"ev": [[0, 3, o, o, 60, 4.]], "hit": 0.0, "w": 9, "u": [o]}
		"0:3": return {"ev": [[0, 4, c * 1.8, t, 300, .4]], "zo": [[0, 3, 23, t, t, 300, 0]], "hit": 0.2, "w": 17, "u": [c * 1.8, t]}
		"1:0": return {"ev": [[0, 1, o, o, 270, .35]], "hit": 0.0, "w": 14, "u": [o, Vector2(150, 40)]}
		"1:1": return {"ev": [[0, 2, o, o, 50, 4.]], "hit": 0.0, "w": 9, "u": [o]}
		"1:2": return {"ev": [[0, 3, c, t, 255, .3], [.27, 7, t, t, 255, .5]], "mi": [[0, .27, 7, c, t]], "hit": 0.27, "w": 14}
		"1:3": return {"ev": [[0, 4, o, o, 80, .6]], "hit": 0.0, "w": 9, "u": [o]}
		"2:0": return {"ev": [[0, 1, c, t, 150, .4]], "hit": 0.0, "w": 11}
		"2:1": return {"ev": [[0, 5, o, o, 40, .6, 1], [0, 5, t * 3, t * 3, 40, .6, 1], [0, 2, o, o, 500, .5]], "hit": 0.0, "w": 23, "u": [o, t * 3]}
		"2:2": return {"ev": [[0, 3, c, t, 40, .4], [0, 20, t, t, 60, .5]], "hit": 0.0, "w": 10}
		"2:3": return {"ev": [[0, 4, c * 1.8, t, 320, .8], [.8, 4, t, t, 320, .5, 3, -2]], "hit": 0.8, "w": 16, "u": [c * 1.8, t]}
		"3:0": return {"ev": [[.4, 7, t, t, 40, .6]], "mi": [[0, .4, 18, c * 1.4, t]], "hit": 0.4, "w": 11}
		"3:1": return {"ev": [[0, 18, o, o, 70, .5]], "hit": 0.0, "w": 9, "u": [o]}
		"3:2": return {"ev": [[0, 18, o, o, 300, .5]], "hit": 0.0, "w": 15, "u": [o, Vector2(190, 20)]}
		"3:3": return {"ev": [[0, 18, t, t, 400, .5], [1.5, 18, t, t, 90, .5]], "zo": [[0, 3, 18, t, t, 400, 0]], "hit": 0.2, "w": 20, "u": [c * 2.4, t]}
		"4:0": return {"ev": [[0, 14, c, c, 50, .4], [0, 21, c, t + d * 70, 30, .25]], "hit": 0.0, "w": 11, "u": [t + d * 70, t]}
		"4:1": return {"ev": [[0, 2, c, t, 40, .25], [.25, 17, t, t, 40, .4]], "mi": [[0, .25, 0, c, t]], "hit": 0.25, "w": 10}
		"4:2": return {"ev": [[0, 17, o, o, 50, .5]], "hit": 0.0, "w": 8, "u": [o]}
		"4:3": return {"ev": [[0, 14, c, c, 50, .4], [0, 21, c, t + d * 70, 30, .25], [0, 15, t, t, 0, .5]], "hit": 0.0, "w": 10, "u": [t + d * 70, t]}
		"5:0": return {"ev": [[.4, 10, t, t, 220, .5]], "mi": [[0, .4, 10, c * 1.5, t]], "hit": 0.4, "w": 13}
		"5:1": return {"ev": [[0, 10, t, t, 250, .4]], "zo": [[0, 4, 10, t, t, 250, 0]], "hit": 0.1, "w": 14}
		"5:2": return {"ev": [[0, 3, c * 1.5, t, 225, .5], [0, 16, t, t, 225, .5], [.5, 10, t, t, 225, .5]], "hit": 0.5, "w": 13}
		"5:3": return {"ev": [[0, 10, o, o, 450, .7]], "hit": 0.0, "w": 22, "u": [o, Vector2(250, 30)]}
		"6:0": return {"ev": [[0, 8, c, t, 40, .5]], "hit": 0.0, "w": 10}
		"6:1": return {"ev": [[0, 11, o, o, 450, .6]], "zo": [[0, 5, 11, o, o, 450, 1]], "hit": 0.2, "w": 22, "u": [o, Vector2(200, 40)]}
		"6:2": return {"ev": [[0, 12, t, t, 60, .6]], "hit": 0.0, "w": 10, "u": [c]}
		"6:3": return {"ev": [[0, 8, Vector2(280, 40), Vector2(280, 40), 40, .6], [0, 11, o, o, 600, .8]], "hit": 0.0, "w": 28, "u": [o, Vector2(280, 40)]}
		"7:0": return {"zo": [[0, 2, 22, o, o, 250, 1]], "hit": 0.2, "w": 13, "u": [o, Vector2(150, 40)]}
		"7:1": return {"ev": [[0, 2, o, o, 60, .5]], "hit": 0.0, "w": 9, "u": [o]}
		"7:2": return {"ev": [[0, 3, o, o, 300, .5]], "hit": 0.0, "w": 15, "u": [o, Vector2(190, 20)]}
		"7:3": return {"ev": [[0, 4, c * .6, t, 60, .5], [0, 15, t, t, 60, .5]], "hit": 0.0, "w": 9, "u": [c * .6, t]}
		"8:0": return {"ev": [[.4, 5, c, c, 40, .6, 0, -1]], "mi": [[0, .4, 19, c, t]], "hit": 0.4, "w": 10}
		"8:1": return {"ev": [[0, 2, c, t, 40, .3], [0, 9, t, t, 40, .6]], "hit": 0.0, "w": 10}
		"8:2": return {"ev": [[0, 3, c * 2, c * 2 + d * 800, 80, .45]], "hit": 0.0, "w": 20, "u": [c * 2, t]}
		"8:3": return {"ev": [[.5, 19, o, Vector2(260, 40), 0, .3, 0, -1], [1.0, 19, o, Vector2(260, 40), 0, .3, 0, -1], [1.5, 19, o, Vector2(260, 40), 0, .3, 0, -1]],
			"zo": [[0, 6, 19, o, o, 500, 1]], "hit": 0.5, "w": 23, "u": [o, Vector2(260, 40)]}
		"9:0": return {"ev": [[0, 13, c, c + d * 500, 500, .35]], "hit": 0.0, "w": 16}
		"9:1": return {"ev": [[0, 16, t, t, 220, .5], [.5, 10, t, t, 220, .5]], "mi": [[0, .5, 10, c * 1.5, t]], "hit": 0.5, "w": 13}
		"9:2": return {"ev": [[0, 3, c * 2.0, t, 300, .4]], "zo": [[0, 6, 23, t, t, 300, 0]], "hit": 0.2, "w": 16, "u": [c * 2, t]}
		"9:3": return {"ev": [[0, 16, t, t, 300, 1.5], [1.5, 10, t, t, 300, .5]], "hit": 1.5, "w": 16, "u": [t]}
		"10:0": return {"ev": [[0, 1, c, t, 40, .25], [.22, 7, t, t, 40, .6]], "mi": [[0, .22, 7, c, t]], "hit": 0.22, "w": 10}
		"10:1": return {"ev": [[0, 2, c * 2, c * 2 + d * 800, 55, .35]], "hit": 0.0, "w": 20, "u": [c * 2, t]}
		"10:2": return {"ev": [[0, 9, Vector2(190, 20), Vector2(190, 20), 40, .6], [0, 3, o, o, 325, .5]], "hit": 0.0, "w": 16, "u": [o, Vector2(190, 20)]}
		"10:3": return {"ev": [[0, 4, c, t * 2, 60, .5], [0, 21, t * 2, c, 30, .4]], "hit": 0.0, "w": 12, "u": [c, t * 2]}
		"11:0": return {"ev": [[0, 13, c * .8, c * .8 + d * 325, 325, .3]], "hit": 0.0, "w": 12, "u": [c * .8, t * .5]}
		"11:1": return {"ev": [[0, 2, o, o, 60, .5]], "hit": 0.0, "w": 9, "u": [o]}
		"11:3": return {"ev": [[0, 4, Vector2(-75, 10), Vector2(75, -10), 0, 3.0]], "hit": 0.0, "w": 12, "u": [Vector2(-75, 10), Vector2(75, -10)]}
		"12:0": return {"ev": [[0, 16, t, t, 175, .5], [.5, 24, t, t, 175, .5]], "hit": 0.5, "w": 12}
		"12:1": return {"ev": [[0, 24, t, t, 60, .4], [0, 24, t + d.orthogonal() * 300, t - d.orthogonal() * 300, 20, .4]],
			"zo": [[0, 3.5, 24, t + d.orthogonal() * 300, t - d.orthogonal() * 300, 20, 0]], "hit": 0.1, "w": 16}
		"12:2": return {"ev": [[0, 24, t, t, 275, .5]], "zo": [[0, 4, 20, t, t, 275, 0]], "hit": 0.1, "w": 15}
		"12:3":
			var z: Array = []
			for q in 12:
				z.append([0, 3, 24, t + Vector2.from_angle(q / 12.0 * TAU) * 330, t + Vector2.from_angle((q + 1) / 12.0 * TAU) * 330, 20, 0])
			return {"ev": [[0, 24, t, t, 330, .6]], "zo": z, "hit": 0.0, "w": 18, "u": [c * 2.4, t]}
		"13:0": return {"ev": [[0, 1, c * 1.8, c * 1.8 + d * 700, 70, .35]], "hit": 0.0, "w": 19, "u": [c * 1.8, t]}
		"13:1": return {"ev": [[0, 2, c, t, 40, .5], [0, 5, t, t, 40, .6, 1]], "hit": 0.0, "w": 10}
		"13:2": return {"ev": [[0, 3, c, t, 40, 3.0]], "hit": 0.0, "w": 10}
		"13:3": return {"ev": [[0, 5, o, o, 40, .6, 0, -1], [0, 5, Vector2(350, 60), Vector2(350, 60), 40, .6, 0, -1], [0, 4, o, o, 700, .7]], "hit": 0.0, "w": 32, "u": [o, Vector2(350, 60)]}
		"14:0": return {"ev": [[0, 12, t, t, 70, .6]], "hit": 0.0, "w": 10, "u": [c]}
		"14:1": return {"ev": [[0, 2, c, t * 1.5, 40, .5]], "hit": 0.0, "w": 11}
		"14:2": return {"ev": [[0, 9, Vector2(200, 20), Vector2(200, 20), 40, .5], [0, 3, o, o, 375, .5]], "hit": 0.0, "w": 19, "u": [o, Vector2(200, 20)]}
		"14:3": return {"ev": [[0, 4, o, o, 220, .7], [0, 12, o, o, 80, .6]], "hit": 0.0, "w": 13, "u": [o]}
		"15:0": return {"ev": [[0, 20, t, t, 60, .6], [0, 19, t, c, 0, .4]], "hit": 0.0, "w": 10}
		"15:1": return {"ev": [[.4, 19, t, t, 50, .5]], "mi": [[0, .4, 19, c, t]], "hit": 0.4, "w": 10}
		"15:3": return {"ev": [[0, 12, Vector2(40, 120), Vector2(40, 120), 60, .6], [0, 12, Vector2(40, -120), Vector2(40, -120), 60, .6]], "hit": 0.0, "w": 12, "u": [o]}
		"15:9": return {"ev": [[0, 16, o, o, 325, .5, 3, -1], [.5, 18, o, o, 325, .6, 3], [.5, 7, o, o, 60, .5, 3]], "hit": 0.5, "w": 16, "u": [Vector2(180, 20)], "name": "Stone Form"}
	return {}

# ------------------------------------------------------------------ staging

func _model(name: String) -> Node3D:
	if not models.has(name):
		var m := Models.instantiate(name)
		root.add_child(m)
		Models.dress(m, name, 0)
		var ap := m.find_child("AnimationPlayer", true, false) as AnimationPlayer
		if ap:
			var clip: String = Models.spec(name)["clips"].get("idle", "idle")
			if ap.has_animation(clip):
				ap.play(clip)
		models[name] = m
	return models[name]

func _frame(at: Vector2, metres: float) -> void:
	var tgt := world.at(at.x, at.y, 1.0)
	cam.global_transform = CameraRig.view_at(tgt, 1.0)
	var aspect := float(vp.size.x) / vp.size.y
	cam.fov = rad_to_deg(2.0 * atan(metres / aspect * 0.5 / CameraRig.DIST))

func _step(sc: Dictionary, h: int, s: int, team: int) -> void:
	for e: Array in sc.get("ev", []):
		if clock - DT < float(e[0]) - 1e-4 and clock >= float(e[0]) - 1e-4:
			var slot: int = e[6] if e.size() > 6 else s
			var hero: int = e[7] if e.size() > 7 else h
			if hero == -1:
				slot = -1
			fx.spell(e[1], team, here + e[2], here + e[3], e[4], e[5], hero, slot)
	var m := PackedFloat32Array()
	for e: Array in sc.get("mi", []):
		if clock >= e[0] - 1e-4 and clock < float(e[1]) - 1e-4:
			var k: float = (clock - e[0]) / (e[1] - e[0])
			var p: Vector2 = here + (e[3] as Vector2).lerp(e[4], k)
			var q: Vector2 = here + e[4]
			m.append_array([p.x, p.y, q.x, q.y, team, e[2], h, s, (e[3] as Vector2).distance_to(e[4]) / (e[1] - e[0]), 0])
	var z := PackedFloat32Array()
	for e: Array in sc.get("zo", []):
		if clock >= e[0] - 1e-4 and clock < float(e[1]):
			var a: Vector2 = here + e[3]
			var b: Vector2 = here + e[4]
			z.append_array([a.x, a.y, b.x, b.y, e[5], team, e[2], e[1] - clock, 0, -1, 0, h])
	fx._draw_zones(z, PackedFloat32Array(), 1.0, DT)
	fx._draw_missiles(m, 1.0, DT)
	fx._tick_live(DT)

func _play(h: int, s: int, times: Array) -> Array:
	var sc := _script(h, s)
	if sc.is_empty():
		return []
	for n: Node3D in models.values():
		n.visible = false
	var us: Array = sc.get("u", [Vector2(-190, 60), Vector2(60, -20)])
	var centre := Vector2.ZERO
	if _opt["heroes"] == "1":
		for k in us.size():
			var nm := "hero%d" % h if k == 0 and (us.size() > 1 or us[0].length() < 250) else "hero1"
			if k == 0 and h == 14 and s == 3:
				nm = "hero14"
			var m := _model(nm)
			m.visible = true
			var p: Vector2 = here + us[k]
			m.global_position = world.at(p.x, p.y)
			m.rotation.y = atan2(250.0, -80.0) if k == 0 else atan2(-250.0, 80.0)
	var span: float = float(sc["w"]) * float(_opt["wide"])
	_frame(here + centre, span)
	label.text = sc.get("name", NAMES[h][s] if s < 4 else "")
	fx.clear_transient()
	for k in 4:  # let the last spell's zones and missiles go
		_idle(0.4)
		await process_frame
	fx.clear_transient()
	await process_frame
	clock = -DT
	var cells: Array = []
	var t: Array = []
	for x: float in times:
		t.append(snappedf(maxf(float(sc["hit"]) + x, DT), DT))
	while cells.size() < t.size():
		clock += DT
		_step(sc, h, s, 0)
		if clock + 1e-3 >= t[cells.size()]:
			await RenderingServer.frame_post_draw
			var img := vp.get_texture().get_image()
			img.convert(Image.FORMAT_RGB8)
			while cells.size() < t.size() and clock + 1e-3 >= t[cells.size()]:
				cells.append(img)
		await process_frame
	return cells

func _idle(dt: float) -> void:
	fx._draw_zones(PackedFloat32Array(), PackedFloat32Array(), 1.0, dt)
	fx._draw_missiles(PackedFloat32Array(), 1.0, dt)
	fx._tick_live(dt)

# ------------------------------------------------------------------ sheets

func _save(cells: Array, cols: int) -> void:
	var px := vp.size
	var rows := ceili(float(cells.size()) / cols)
	var sheet := Image.create(px.x * cols, px.y * rows, false, Image.FORMAT_RGB8)
	for k in cells.size():
		sheet.blit_rect(cells[k], Rect2i(Vector2i.ZERO, px), Vector2i((k % cols) * px.x, (k / cols) * px.y))
	sheet.save_png(out)
	print("fxsheet saved ", out, " ", sheet.get_size())

func _sheet() -> void:
	var todo: Array = []
	if _opt["spell"] != "":
		for k in String(_opt["spell"]).split(","):
			todo.append([int(k.get_slice(":", 0)), int(k.get_slice(":", 1))])
	else:
		var hs: Array = range(16)
		if _opt["hero"] != "":
			hs = Array(String(_opt["hero"]).split(",")).map(func(x): return int(x))
		for h: int in hs:
			for s in [0, 1, 2, 3, 9]:
				if not _script(h, s).is_empty():
					todo.append([h, s])
	var times := [-9.0, 0.034, 0.1, 0.25, 0.5, 1.0]
	if _opt["times"] != "":
		times = Array(String(_opt["times"]).split(",")).map(func(x): return float(x))
	var cells: Array = []
	for hs: Array in todo:
		var tt := times.duplicate()
		if tt[0] == -9.0:  # the telegraph: two thirds of the way to the hit, or the first frame
			tt[0] = -0.34 * float(_script(hs[0], hs[1])["hit"])
		var c0 := _pipes()
		cells.append_array(await _play(hs[0], hs[1], tt))
		if _pipes() != c0:
			print("  compiled in ", hs, " canvas/mesh/surface/draw/special ", c0, " -> ", _pipes())
	_save(cells, times.size())

func _grey() -> void:
	var cells: Array = []
	for a: Array in AREAS:
		var h := int(String(a[0]).get_slice(":", 0))
		var s := int(String(a[0]).get_slice(":", 1))
		var got: Array = await _play(h, s, [a[1]])
		if _opt["colour"] == "":
			(got[0] as Image).convert(Image.FORMAT_L8)
			(got[0] as Image).convert(Image.FORMAT_RGB8)
		cells.append(got[0])
	_save(cells, int(_opt["cols"]))

## Basic attack shots: one per ranged hero, two thirds of the way to its target.
func _shots() -> void:
	for n: Node3D in models.values():
		n.visible = false
	var cells: Array = []
	_frame(here, 7.0)
	for h in [0, 2, 5, 6, 8, 9, 12, 13, 14, 15]:
		label.text = Defs.HEROES[h]
		var from := here + Vector2(-150, 50)
		var to := here + Vector2(170, -60)
		for k in 8:
			var p := from.lerp(to, k / 12.0)
			fx._draw_projectiles(PackedFloat32Array([p.x, p.y, to.x, to.y, 0, Defs.K_HERO, h, 900.0, 90 + h, 91]), 1.0)
			if k == 7:
				await RenderingServer.frame_post_draw
				var img := vp.get_texture().get_image()
				img.convert(Image.FORMAT_RGB8)
				cells.append(img)
			await process_frame
	_save(cells, 5)
