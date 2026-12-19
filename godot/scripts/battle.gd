class_name Battle
extends Node
## One match. Steps the Rust sim at a fixed 30 Hz, interpolates snapshots for drawing,
## turns player input into SimBridge orders (same controls as the 2D client) and fans the
## sim's cues out to units, VFX, overlay, HUD, minimap and audio.
## Every order the player gives goes through `issue()`: offline it applies at once, as
## the direct order calls did; online (net.gd) it goes to the host, which schedules it a
## few ticks ahead for every peer alike, and the sim's answer comes back at that tick.

signal leave(mode: String)

const TICK := Defs.TICK
const SLOT_KEYS := [KEY_Q, KEY_W, KEY_E, KEY_R]
## Keys 1-6 use the item in that inventory slot (a Watchlight's or a Lodestar Scroll's
## key aims it; a click plants the ward or picks where to teleport).
const SLOT_ITEM_KEYS := [KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6]
## Reads a Lodestar Scroll: aim on key down, then a left click (in the world or on the
## minimap) picks the allied tower or fountain nearest it; a right click cancels.
const TP_KEY := KEY_T
## The Watchlight's aim colour.
const WARD_COL := Color8(250, 226, 150)
## The Lodestar Scroll's aim colour, and the landing markers' (their team's, lightened).
const TP_COL := Color8(156, 204, 255)
## Items whose use aims at a point (sim economy.rs use_item_by), by icon slug: a step
## ("dash", up to its reach toward the point) or a strike on the enemy nearest the point
## ("point", within its reach of the hero). A click on one in the inventory aims it.
const AIMED_ITEMS := {"wayglass_shard": [550.0, "dash"], "skyrift_shard": [800.0, "dash"],
	"blink_dagger": [1200.0, "dash"], "hushfall_scepter": [700.0, "point"],
	"wyrdwood_staff": [700.0, "point"], "arcflare_wand": [800.0, "point"]}
## An armed item's aim colour.
const ITEM_AIM_COL := Color8(120, 226, 255)
static var _aimed := {}
## The Gloamwell's colour, and how many seconds before a rising its spot is marked.
const SHRINE_COL := Color8(150, 236, 214)
const SHRINE_WARN := 12.0
## Kill-streak banners for 3..9+ kills, the announcer's words.
const STREAK_NAMES := ["Bloodlust", "Relentless", "Untamed", "Merciless", "Ascendant", "Mythic", "Total Eclipse"]

var bridge := SimBridge.new()
## The online session (net.gd) of a networked match; null offline.
var net: Net = null
var world: World
var units: UnitLayer
var fx: Fx
var rig: CameraRig
var overlay: Overlay
var hud: Hud
var audio: Sfx

var hero := 0
var prev := PackedFloat32Array()
var cur := PackedFloat32Array()
var proj := PackedFloat32Array()
var acc := 0.0
var time_scale := 1.0
## Harness overrides: fixed sim seconds per frame (0 = real time) and a step cap.
var fixed_step := 0.0
var max_steps := 10
var paused := false
var shop_open := false
var scoreboard := false
var aim_slot := -1
## A Watchlight's slot key pressed: a ward is being aimed (fx.aim shows its range and spot).
var aim_ward := false
## T or a Lodestar Scroll's slot key pressed: a teleport is being aimed (fx.aim marks the
## landing beside the allied tower or at the fountain nearest the cursor).
var aim_tp := false
## The Lodestar Scroll's shop index and channel seconds (SimBridge.tp_info).
var tp_item := -1
var tp_channel := 3.0
## Tab is down: the scoreboard shows, unless the shop is open, where Tab + left click on
## an item makes it the quick-buy goal instead (hud.gd).
var tab_held := false
var attack_armed := false
## A plain click on an aimed item in the inventory (AIMED_ITEMS: Blink Dagger, Wayglass
## Shard ...) arms it: its slot (0-5) waits for a left click on the world or the minimap,
## which uses it there; a right click or Esc lets it be. Keys 1-6 still use items at once,
## toward the cursor.
var aim_item := -1
## The talent key (default O) armed a pick: 1 takes the left talent of the open tier, 2
## the right; Esc lets it be. `talent_open` keeps the talent tree open (the key, or a click
## on its button beside the abilities): a click on a lit talent there takes it.
var talent_armed := false
var talent_open := false
## SimBridge.fortify_state() at the last refresh (the HUD's Fortify button reads it).
var fortify_st := {}
## Talent picks waiting at the last refresh (a new one is announced once).
var _talent_points_seen := 0
## Who right click, attack-move, stop and hold command: 0 the hero, 1 the player's
## controllable summons (Select Other Units, default §), 2 both (Select All Units, F2).
var unit_mode := 0
## Vespera's Stone Form (`stone_form_cd`), refreshed with the stats for the HUD's button.
var stone_cd := -1.0
var input_enabled := true
var stats := {}
var _auto_toasts: Array[String] = []
## The backpack's slots as the last drain of auto-purchases saw them: a gain since then
## is where an auto-buy went.
var _pack_seen := PackedInt32Array()
var spells: Array = []
## SimBridge.ability(hero, slot) for Q W E R: aim kind, ranges, tooltip numbers.
var abilities: Array = []
## While a spell is armed: SimBridge.aim_plan at the cursor, as drawn (see aim_at).
var aim_plan := {}
var shop_items: Array = []
## SimBridge.shrine() this frame (the HUD's minimap and Favor chip read it).
var shrine := {}
## SimBridge.counterplay() this frame: Landslide pin counts and Deathmark binds, as
## Dawn may know them (fx draws the leash, the overlay the pin and step strips).
var counter := PackedFloat32Array()
## The player's own courier (SimBridge.courier(Defs.me)), refreshed with `stats`.
var courier_state := {}
## Landing markers for the teleports Dawn sees (SimBridge.teleports): a ring and a beam
## each, one pool for the match, team-tinted materials (prewarmed in _load).
var teleports := PackedFloat32Array()
var _tp_marks: Array[Node3D] = []
var _tp_mats: Array[StandardMaterial3D] = []
## SimBridge.pings() this frame (x, y, kind, age, hero per ping of Dawn's), their markers
## (a widening ring and a short beam each, one material per marker so each fades on its
## own, prewarmed in _load) and how long a ping shows (SimBridge.ping_life).
var pings := PackedFloat32Array()
var _ping_marks: Array[Node3D] = []
var _ping_mats: Array[StandardMaterial3D] = []
var ping_life := 4.0
## Allied bot indices currently answering a ping or chat-wheel call.
var ping_responders := PackedInt32Array()
## `Y` radial chat wheel state (open while Y is held, or clicked; Esc/right-click cancels).
var chat_wheel_open := false
var chat_wheel_center := Vector2.ZERO
var chat_wheel_mouse := Vector2.ZERO
var chat_wheel_sector := -1
var chat_wheel_offset := 0
var _chat_wheel_sim := Vector2.ZERO
var _shrine_mark: Node3D
var _shrine_mat: StandardMaterial3D
## SimBridge.jungle() this frame: camps, Tharvok's pit and what Dawn knows of him, the
## ground items Dawn sees, each hero's Tide Ember (the HUD and minimap read it).
var jungle := {}
var jungle_marks: JungleMarks
var last_lock := -1
## The unit a left click selected for the inspect panel (-1: none) and its sim id, so the
## selection drops when that unit dies and a new spawn takes its index.
var selected := -1
var selected_id := -1
var ended := false
## The ending: seconds since a core fell (-1 before), the fallen core's row, and the input
## setting to restore once the results show. Orders stop, the camera eases to the core
## and its collapse plays out (units and effects keep animating) for FINALE seconds.
var finale_t := -1.0
var finale_core := -1
var _input_before := true
var _collapse_t := 0.0
const FINALE := 2.2
## Each team's core is exposed (attackable), by the sim's rule (Game::invulnerable, read
## through unit_info): set once, when the tower fall that exposed it is announced.
var core_open := [false, false]
var _was_alive := true
## True while the match loads (pools, warm-up); the sim waits and input is ignored.
var loading := false
signal loaded
## Shortest time the loading screen stays up once loaded (main.gd: about 2.5 s in play,
## 0 in harness and smoke runs), so the art and a tip register.
var loading_hold := 0.0
var _loading_screen: LoadingScreen
var _wave_seen := 0
## The player's team's sight grid, read at most once per sim time (see `_sees`).
var _vision := PackedByteArray()
var _vision_t := -1.0
var _sim_dirty := true
var _last_sim_t := -1.0
## Attack sync check: |clip time - authored release time| at each release cue (seconds).
var sync_err_sum := 0.0
var sync_err_n := 0
var sync_err_max := 0.0
## Same for spells: cast clip position vs its release frame when the spell goes off.
var cast_err_sum := 0.0
var cast_err_n := 0
var cast_err_max := 0.0

func start(w: World, a: Sfx, h: int, practice: bool, seed := -1) -> void:
	bridge.new_match(h, practice, seed)
	_begin(w, a, h, 0)

## An online match (net.gd): the lineup, human seats, seed and bot levels every peer
## shares. This peer plays, and sees the match as, hero slot `seat`; its orders go to the
## host, which applies them at the tick it schedules, on every peer alike.
func start_online(w: World, a: Sfx, session: Net, seat: int, lineup: PackedInt32Array, human_mask: int,
		seed: int, difficulty: PackedInt32Array) -> void:
	net = session
	bridge.set_match_roster(lineup, human_mask, false, seed)
	for team in 2:
		bridge.set_difficulty(team, difficulty[team] if team < difficulty.size() else 1)
	bridge.set_view_seat(seat)
	_begin(w, a, bridge.hero_of(seat), seat)
	add_child(NetHud.make(self))

func _begin(w: World, a: Sfx, h: int, seat: int) -> void:
	world = w
	audio = a
	hero = h
	# every read of "the player's" state follows this seat (0 offline)
	Defs.set_me(seat)
	if audio:
		audio.hero_voice = h
	issue(SimBridge.CMD_AUTO_BUY, [Settings.get_auto_buy_default()])
	spells = SimBridge.spells(h)
	shop_items = SimBridge.shop()
	units = UnitLayer.new()
	units.world = w
	add_child(units)
	fx = Fx.new()
	add_child(fx)
	fx.setup(w, units)
	rig = CameraRig.new()
	add_child(rig)
	rig.setup(w)
	fx.cam_rig = rig
	cur = bridge.units()
	prev = cur
	stats = bridge.hero_state(Defs.me)
	fortify_st = bridge.fortify_state()
	courier_state = bridge.courier(Defs.me)
	var tpi := bridge.tp_info()
	tp_item = int(tpi["item"])
	tp_channel = float(tpi["channel"])
	shrine = bridge.shrine()
	_shrine_mark = _make_shrine_mark()
	add_child(_shrine_mark)
	_make_tp_marks()
	_make_ping_marks()
	ping_life = SimBridge.ping_life()
	jungle = bridge.jungle()
	jungle_marks = JungleMarks.new()
	add_child(jungle_marks)
	jungle_marks.setup(w, jungle)
	rig.jump(_follow_target(), false)
	rig.follow = true
	overlay = Overlay.new()
	add_child(overlay)
	overlay.setup(self)
	hud = Hud.new()
	add_child(hud)
	hud.setup(self)
	add_child(Fog.make(self))  # fog of war (fog.gd); added before loading so its shader warms up
	loading = true
	_load.call_deferred()

## Loading screen (loading.gd) while the match prepares: creep views are pooled up front,
## and every unit model, effect and HUD panel is drawn once behind the screen so models
## never instantiate, and pipelines never compile, in the middle of a fight.
func _load() -> void:
	var card := LoadingScreen.new()
	_loading_screen = card
	add_child(card)
	card.setup(hero, bridge.practice(), loading_hold)
	# the results screen's backdrop, on a worker thread (already cached after the menu)
	Art.request(Art.MENU)
	if audio:
		audio.loading_music()
	await get_tree().process_frame
	var t0 := Time.get_ticks_msec()
	Icons.load_all()
	if audio:
		audio.preload_all()
	card.progress = 0.15
	units.prewarm()
	card.progress = 0.35
	# the opening board (heroes, towers, cores) gets its views now, not on the first frame
	units.update(prev, cur, 1.0, 0.0)
	# every model that can appear, both tints, in a grid in front of the camera
	var stage := Node3D.new()
	add_child(stage)
	var names := []
	var in_match := {}  # only this match's heroes can appear
	for i in 10:
		in_match[int(cur[i * Defs.U_STRIDE + Defs.U_HERO])] = true
	for team in 2:
		for h in in_match:
			names.append([Models.name_for(Defs.K_HERO, h, team), team])
		# Watchlights too: their glow and additive halo compiled when the first ward was
		# planted (a 388 ms frame at 2:20 in a seed-7 hitch run)
		for k in [Defs.K_MELEE, Defs.K_RANGED, Defs.K_TOWER, Defs.K_CORE, Defs.K_COURIER, Defs.K_WARD]:
			names.append([Models.name_for(k, -1, team), team])
	names.append([Models.summon_name(6), 0])
	# Bramgar's Spirit Bear and True Form, Vespera's Familiars (both skins), both tints
	for team in 2:
		names.append(["summon_bear", team])
		names.append(["summon_familiar", team])
		if in_match.has(14):
			var form := Models.form_name("hero14")
			names.append([form, team] if form != "" else ["hero14", team, Models.BEAR_FORM_TINT])
	names.append(["rubble", 0])
	# the jungle's creatures and Tharvok, in their own colours
	for n in Defs.NEUTRAL_MODELS.size():
		names.append([Models.name_for(Defs.K_NEUTRAL, n, Defs.NEUTRAL), Defs.NEUTRAL])
	names.append([Models.name_for(Defs.K_BOSS, -1, Defs.NEUTRAL), Defs.NEUTRAL])
	var at := rig.focus
	for k in names.size():
		var m := Models.instantiate(names[k][0])
		stage.add_child(m)
		Models.dress(m, names[k][0], names[k][1], names[k][2] if names[k].size() > 2 else Color(0, 0, 0, 0))
		if names[k][0] == "summon_familiar" and names[k][1] == 1 and not Models.is_forge("summon_familiar"):
			# the Stone Form skin compiles behind the card too
			for mi in m.find_children("*", "MeshInstance3D", true, false):
				if mi.has_meta("gargoyle_skin"):
					(mi as MeshInstance3D).material_override = Models.familiar_material(true)
		var g := Vector2((k % 8) - 3.5, (k / 8) - 2.0) * 160.0
		m.global_position = world.at(at.x + g.x, at.y + g.y)
		var ap := m.find_child("AnimationPlayer", true, false) as AnimationPlayer
		if ap and ap.get_animation_list().size() > 0:
			ap.play(ap.get_animation_list()[0])
	# the shop stalls are world props, often out of view at the start: draw one of each
	# (side, hidden, side on its raft) here too, so their materials compile behind the
	# card and not when a stall first comes into view mid-match
	var stalls: Array[Node3D] = [Landmarks.shop_stall(false), Landmarks.shop_stall(true), Landmarks.shop_stall(false, true)]
	for s in stalls.size():
		var k := names.size() + s
		stage.add_child(stalls[s])
		var g := Vector2((k % 8) - 3.5, (k / 8) - 2.0) * 160.0
		stalls[s].global_position = world.at(at.x + g.x, at.y + g.y)
	# a tower between the camera and the player's hero turns see-through
	# (UnitView.fade_tower): draw one that way too, so that pipeline compiles here
	var tower_name := Models.name_for(Defs.K_TOWER, -1, 0)
	var veiled := Models.instantiate(tower_name)
	stage.add_child(veiled)
	Models.dress(veiled, tower_name, 0)
	for mesh in veiled.find_children("*", "GeometryInstance3D", true, false):
		(mesh as GeometryInstance3D).transparency = 0.65
	var kv := names.size() + stalls.size()
	veiled.global_position = world.at(at.x + ((kv % 8) - 3.5) * 160.0, at.y + ((kv / 8) - 2.0) * 160.0)
	# an invisible allied hero (the invisibility state the sim keeps) sets per-mesh transparency on a
	# skinned, outlined hero: stage one behind the loading card so that pipeline compiles here
	var veiled_hero_name := Models.name_for(Defs.K_HERO, hero, Defs.me_team)
	var veiled_hero := Models.instantiate(veiled_hero_name)
	stage.add_child(veiled_hero)
	Models.dress(veiled_hero, veiled_hero_name, Defs.me_team)
	warm_translucent_hero(veiled_hero, Defs.me_team)
	var kh := kv + 1
	veiled_hero.global_position = world.at(at.x + ((kh % 8) - 3.5) * 160.0, at.y + ((kh / 8) - 2.0) * 160.0)
	var hap := veiled_hero.find_child("AnimationPlayer", true, false) as AnimationPlayer
	if hap and hap.get_animation_list().size() > 0:
		hap.play(hap.get_animation_list()[0])
	# hit-flash overlay on both skinned and static meshes (UnitView.on_hit): warm behind loading
	var flash_hero := Models.instantiate(veiled_hero_name)
	stage.add_child(flash_hero)
	Models.dress(flash_hero, veiled_hero_name, 0)
	var hf_mat := UnitView.hit_flash_material()
	for mi in flash_hero.find_children("*", "MeshInstance3D", true, false):
		(mi as MeshInstance3D).material_overlay = hf_mat
	var kf := kh + 1
	flash_hero.global_position = world.at(at.x + ((kf % 8) - 3.5) * 160.0, at.y + ((kf / 8) - 2.0) * 160.0)
	var fap := flash_hero.find_child("AnimationPlayer", true, false) as AnimationPlayer
	if fap and fap.get_animation_list().size() > 0:
		fap.play(fap.get_animation_list()[0])
	var flash_static := MeshInstance3D.new()
	flash_static.mesh = BoxMesh.new()
	flash_static.material_overlay = hf_mat
	stage.add_child(flash_static)
	flash_static.global_position = world.at(at.x, at.y, 1.0)
	card.progress = 0.55
	var made := fx.warm_up(at)
	# the creatures' slam, mend, fire splash and bash, and Tharvok's shockwave, in ochre
	var to := at + Vector2(240, -120)
	for kind in [18, 5, 10, 7]:
		fx.spell(kind, Defs.NEUTRAL, at, to, 200.0, 0.6, -1, -1)
	jungle_marks.warm_up(at)
	# the ranged creatures' shot colours (fx._paint_proj makes these materials on first use)
	for shot: Color in Fx.WILD_SHOT.values():
		Fx.glow_material(shot.lightened(0.5))
		Fx.glow_material(Color(shot, 0.6))
	# the Gloamwell's marker, in view once so its material compiles behind the card
	_shrine_mark.visible = true
	_shrine_mark.global_position = world.at(at.x, at.y)
	# a teleport landing marker in each team's tint, likewise
	for team in 2:
		_tp_marks[team].visible = true
		_tp_marks[team].global_position = world.at(at.x + 200.0 * (team * 2 - 1), at.y + 160.0)
		_tp_mats[team].albedo_color = Color(Defs.TEAM[team].lightened(0.35), 0.6)
	# and a ping marker in each call's colour
	for k in _ping_marks.size():
		_ping_marks[k].visible = true
		_ping_marks[k].global_position = world.at(at.x - 300.0 + 120.0 * k, at.y - 200.0)
		_ping_mats[k].albedo_color = Color(Defs.PING_C[k % 4], 0.6)
	# the procedural icons (items, glyphs, effects) render into one atlas behind the card
	Icons.start_bake(self)
	var heads := _start_heads()
	shop_open = true
	scoreboard = true
	hud.warm_text()
	card.progress = 0.65
	for k in 4:
		await get_tree().process_frame
		card.progress = 0.7 + 0.05 * k
	_keep_heads(heads)
	Icons.finish_bake()
	shop_open = false
	scoreboard = false
	hud.end_warm_text()
	fx.clear_transient()
	for n: Node in made:
		if is_instance_valid(n):
			n.queue_free()
	stage.queue_free()
	card.progress = 0.95
	await get_tree().process_frame
	print("LOAD %d ms (pools + warm-up)" % (Time.get_ticks_msec() - t0))
	card.progress = 1.0
	while not card.finished():
		await get_tree().process_frame
	card.queue_free()
	_loading_screen = null
	loading = false
	if audio:
		audio.match_start()
	loaded.emit()

## Compile the same outline hull and overlay used by a live invisible allied hero.
static func warm_translucent_hero(model: Node3D, team: int) -> void:
	var outline := UnitView.outline_material(team)
	for mi in model.find_children("*", "MeshInstance3D", true, false):
		var mesh := mi as MeshInstance3D
		if mesh.mesh and not mesh.mesh.has_meta("outline_ready"):
			var keep: Array[Material] = []
			for si in mesh.get_surface_override_material_count():
				keep.append(mesh.get_surface_override_material(si))
			mesh.mesh = Models.outline_mesh(mesh.mesh)
			for si in mini(keep.size(), mesh.get_surface_override_material_count()):
				mesh.set_surface_override_material(si, keep[si])
		mesh.material_overlay = outline
		mesh.transparency = 0.6

## The ten heroes' faces for the HUD: one small Portrait viewport each, all rendering at
## once behind the loading card; _keep_heads() stores the stills and frees them.
func _start_heads() -> Array:
	var ports: Array = []
	if DisplayServer.get_name() == "headless":
		return ports
	for i in mini(10, cur.size() / Defs.U_STRIDE):
		var b := i * Defs.U_STRIDE
		var h := int(cur[b + Defs.U_HERO])
		var team := int(cur[b + Defs.U_TEAM])
		if Portrait.head(h, team) != null:
			continue
		var p := Portrait.new()
		add_child(p)
		p.setup(Vector2i(132, 100), false)
		p.show_unit(Models.name_for(Defs.K_HERO, h, team), team)
		ports.append([h * 2 + team, p])
	return ports

func _keep_heads(ports: Array) -> void:
	for e in ports:
		var p: Portrait = e[1]
		var img := p.get_texture().get_image()
		if img:
			Portrait.heads[e[0]] = ImageTexture.create_from_image(img)
		p.queue_free()

func me_pos() -> Vector2:
	return Vector2(cur[Defs.me_row + Defs.U_X], cur[Defs.me_row + Defs.U_Y])

func me_alive() -> bool:
	return cur[Defs.me_row + Defs.U_HP] > 0.0

func _follow_target() -> Vector2:
	var v := units.view(Defs.me) if units else null
	if v and v.alive:
		return Defs.sim_of(v.global_position)
	return me_pos()

# ------------------------------------------------------------------ frame

## Script time spent in this node's frame update (ms, smoothed) for the fps report.
var cpu_ms := 0.0
## When the player last read that Tharvok blocked their hit (sim seconds).
var _pit_told := -100.0

func _process(dt: float) -> void:
	var t0 := Time.get_ticks_usec()
	_frame(dt)
	cpu_ms = lerpf(cpu_ms, (Time.get_ticks_usec() - t0) / 1000.0, 0.05)

func _frame(dt: float) -> void:
	if loading:
		return
	dt = minf(dt, 0.1)
	# online one player's menu never stops the match: only the host's pause does, for all
	var halted := paused and (net == null or net.is_host())
	var running := not halted and bridge.winner() < 0
	if bridge.winner() >= 0 and finale_t < 0.0:
		_begin_finale()
	# the world keeps moving through the ending (the sim has stopped); a pause freezes it
	var animating := not halted
	units.process_mode = Node.PROCESS_MODE_INHERIT if animating else Node.PROCESS_MODE_DISABLED
	fx.process_mode = units.process_mode
	var steps := 0
	# sim seconds this frame (Practice runs the sim at 82%)
	var sim_dt := 0.0
	if running and net != null and net.catching_up:
		# far behind (a rejoin, a slow load, a long stall): fast-forward, nothing drawn of it
		net.catch_up(bridge, 24.0)
		cur = bridge.units()
		prev = cur
		acc = 0.0
		_sim_dirty = true
		running = false
	if running:
		sim_dt = fixed_step if fixed_step > 0.0 else dt * time_scale * (0.82 if bridge.practice() else 1.0)
		if net != null:
			# a peer behind the host's clock runs a little fast until it has caught up
			sim_dt *= net.pace()
		acc += sim_dt
		var ts := Perf.start()
		while acc >= TICK and bridge.winner() < 0:
			# online tick N runs once the host has closed turn N (and nobody lags far behind)
			if net != null and not net.ready_for(bridge.ticks() + 1):
				acc = minf(acc, TICK * 2.0)
				break
			prev = cur
			if net != null:
				net.apply_turn(bridge)
			bridge.tick()
			if net != null:
				net.ticked(bridge)
			cur = bridge.units()
			acc -= TICK
			steps += 1
			if steps >= max_steps:
				acc = 0.0
				break
		Perf.ticks += steps
		Perf.add_since("sim", ts)
	var alpha := clampf(acc / TICK, 0.0, 1.0)
	# the sim's snapshots change only with a step or a player action (`_sim_dirty`)
	var sim_t := bridge.time()
	if steps > 0 or _sim_dirty or sim_t != _last_sim_t:
		_sim_dirty = false
		_last_sim_t = sim_t
		stats = bridge.hero_state(Defs.me)
		stone_cd = stone_form_cd() if hero == 15 else -1.0
		_announce_talent()
		var blocked := float(stats.get("pit_blocked", -100.0))
		if blocked > _pit_told + 5.0:
			_pit_told = blocked
			hud.toast("Tharvok blocks the hit    •    Move closer to the pit")
		fortify_st = bridge.fortify_state()
		# the summons gone (fallen, expired): orders and selection rings go back to the hero
		if unit_mode != 0 and (stats.get("controllables", PackedInt32Array()) as PackedInt32Array).is_empty():
			unit_mode = 0
		courier_state = bridge.courier(Defs.me)
		_update_shrine()
		jungle = bridge.jungle()
		counter = bridge.counterplay()
		proj = bridge.projectiles()
		pings = bridge.pings()
		ping_responders = bridge.ping_answering()
		# (in the ending no cast is under way: the sim stopped mid wind-up)
		units.cast_phases = bridge.cast_phases() if finale_t < 0.0 else PackedFloat32Array()
	jungle_marks.update(dt if animating else 0.0, jungle["drops"])
	_update_tp_marks()
	_update_ping_marks()
	var tc := Perf.start()
	_drain_auto_purchases()
	_handle_cues(bridge.take_cues())
	_handle_spawned(bridge.take_spawned())
	Perf.add_since("cues", tc)
	var udt := dt if animating else 0.0
	# gameplay timing (warning rings, Shendra's glide) keeps the sim's clock; in the ending,
	# with the sim stopped, it runs on in real time like the rest of the world
	var gdt := sim_dt if running else udt
	UnitView.sim_dt = gdt
	fx.sim_dt = gdt
	_check_selection()
	units.hovered = _hover_index()
	units.selected = selected
	units.unit_mode = unit_mode
	var tu := Perf.start()
	units.update(prev, cur, alpha, udt)
	Perf.add_since("units", tu)
	var alive := me_alive()
	if alive and not _was_alive:
		rig.follow = true
	_was_alive = alive
	rig.locked = not input_enabled
	if finale_t >= 0.0 and finale_core >= 0 and not paused:
		var b := finale_core * Defs.U_STRIDE
		var want := CameraRig.follow_point(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]), rig.zoom)
		rig.follow = false
		rig.focus = rig.focus.lerp(want, 1.0 - exp(-3.5 * dt))
	rig.update(dt, _follow_target(), alive, hud.blocks_edge_pan())
	var lock := bridge.structure_lock() if alive else -1
	fx.set_lock(lock)
	if lock >= 0 and last_lock < 0 and audio:
		audio.ui("alarm")
	last_lock = lock
	var show_range := (Input.is_key_pressed(KEY_ALT) or Input.is_key_pressed(KEY_META)) and input_enabled
	var tf := Perf.start()
	fx.update(udt, proj, alpha, cur, bridge, show_range, counter)
	Perf.add_since("fx", tf)
	_update_aim()
	_update_cursor()
	if audio:
		audio.listener = rig.focus
		audio.clock = bridge.time()
		audio.jungle_tick(jungle, cur)
		if _wave_seen == 0 and finale_t < 0.0:
			audio.pre_horn(bridge.next_wave() - bridge.time())
	if finale_t >= 0.0 and not paused:
		finale_t += dt
		# the collapse keeps throwing dust and crystal shards until the results show
		_collapse_t -= dt
		if _collapse_t <= 0.0 and finale_t < FINALE and finale_core >= 0:
			_collapse_t = 0.3
			_collapse_fx(false)
	if finale_t >= FINALE and not ended:
		ended = true
		input_enabled = _input_before
		hud.show_end(bridge.winner() == Defs.me_team)

## A core fell: stop taking orders, settle every unit out of its swing (the sim no longer
## moves them), and turn the camera to the fallen core while it collapses.
func _begin_finale() -> void:
	_sim_dirty = true
	finale_t = 0.0
	var loser := 1 - bridge.winner()
	finale_core = core_row(loser)
	_input_before = input_enabled
	input_enabled = false
	aim_slot = -1
	aim_ward = false
	aim_tp = false
	aim_item = -1
	attack_armed = false
	talent_armed = false
	talent_open = false
	close_chat_wheel()
	select(-1)
	if paused:
		set_paused(false)
	if shop_open:
		toggle_shop()
	scoreboard = false
	cur = settled(cur)
	prev = cur
	acc = 0.0
	hud.banner("Core Destroyed", "The %s core has fallen" % Defs.TEAM_NAME[loser], 1 - loser)
	if finale_core >= 0:
		_collapse_fx(true)
		_collapse_t = 0.3

## Dust and the loser's crystal shards round the fallen core; `big` is the first blast.
func _collapse_fx(big: bool) -> void:
	var b := finale_core * Defs.U_STRIDE
	var at := world.at(cur[b + Defs.U_X], cur[b + Defs.U_Y], 0.0)
	var loser := 1 - bridge.winner()
	for k in (3 if big else 2):
		fx.burst("dust", at + Vector3(randf_range(-2.0, 2.0), 0.6 + randf() * 3.0, randf_range(-2.0, 2.0)),
			Color(0.72, 0.64, 0.52, 0.85), 40, 2.5)
	fx.burst("level", at + Vector3(randf_range(-1.0, 1.0), 1.0 + randf() * 2.5, randf_range(-1.0, 1.0)),
		Defs.TEAM[loser].lightened(0.3), 60 if big else 24)
	if big:
		fx._shockwave(at, 6.2, Defs.TEAM[loser].lightened(0.25), 0.85, true)
	rig.shake(0.6 if big else 0.12)

## `rows` with every swing and channel over (phase -1): what the views show once the sim
## has stopped, so nobody holds an attack pose through the ending.
static func settled(rows: PackedFloat32Array) -> PackedFloat32Array:
	var out := rows.duplicate()
	for b in range(0, out.size(), Defs.U_STRIDE):
		out[b + Defs.U_PHASE] = -1.0
		out[b + Defs.U_CHAN] = 0.0
	return out

func _hover_index() -> int:
	if not input_enabled or hud.mouse_over_ui():
		return -1
	# what a right click here would act on (so the attack cursor tells the truth)
	return units.pick(rig.cam, get_viewport().get_mouse_position(), cur, Defs.me_team, units.bar_rects, true)

# ------------------------------------------------------------------ orders

## Give order `kind` (SimBridge.CMD_*) with the order call's arguments `args`. Offline it
## applies now, as the order calls did; online it goes to the host and applies at the tick
## the host schedules, on every peer alike. `done` gets the sim's answer either way: null,
## a bool, an int, ground_order's dictionary or a courier delivery's name.
func issue(kind: int, args: Array, done := Callable()) -> void:
	var bytes := SimBridge.command_bytes(kind, args)
	if bytes.is_empty():
		push_error("Battle.issue: order %d can't take %s" % [kind, args])
		return
	_sim_dirty = true
	if net != null:
		net.send_order(bytes, done)
		return
	var answer: Variant = bridge.exec_command(Defs.me, bytes)
	if done.is_valid():
		done.call(answer)

## `issue` for several orders ([kind, args] each); `done` gets their answers, in order,
## once all have applied.
func issue_all(orders: Array, done := Callable()) -> void:
	var answers := []
	answers.resize(orders.size())
	var left := [orders.size()]
	for k in orders.size():
		issue(orders[k][0], orders[k][1], func(r: Variant) -> void:
			answers[k] = r
			left[0] -= 1
			if left[0] == 0 and done.is_valid():
				done.call(answers)
		)

## An order's yes/no answer (false for none).
static func said_yes(r: Variant) -> bool:
	return typeof(r) == TYPE_BOOL and r

## An order's numeric answer (`otherwise` for none).
static func said_int(r: Variant, otherwise := -1) -> int:
	return int(r) if typeof(r) == TYPE_INT else otherwise

# ------------------------------------------------------------------ input

func _unhandled_input(e: InputEvent) -> void:
	if not input_enabled or loading or (net != null and net.catching_up):
		return
	if e is InputEventMouseMotion:
		if chat_wheel_open:
			var mm := e as InputEventMouseMotion
			var m := (hud.root.make_input_local(mm) as InputEventMouseMotion).position if hud and hud.root else mm.position
			update_chat_wheel_mouse(m)
			get_viewport().set_input_as_handled()
		return
	if e is InputEventMouseButton:
		var mb := e as InputEventMouseButton
		if chat_wheel_open:
			get_viewport().set_input_as_handled()
			if not mb.pressed:
				return
			if mb.button_index == MOUSE_BUTTON_LEFT:
				var m := (hud.root.make_input_local(mb) as InputEventMouseButton).position if hud and hud.root else mb.position
				update_chat_wheel_mouse(m)
				confirm_chat_wheel()
			elif mb.button_index == MOUSE_BUTTON_RIGHT:
				close_chat_wheel()
			return
		if not mb.pressed:
			return
		match mb.button_index:
			MOUSE_BUTTON_WHEEL_UP:
				rig.wheel(1.0)
			MOUSE_BUTTON_WHEEL_DOWN:
				rig.wheel(-1.0)
			MOUSE_BUTTON_RIGHT:
				if is_armed():
					disarm()
				else:
					command(mb.position, false)
			MOUSE_BUTTON_LEFT:
				# left click selects and inspects; with a spell armed it confirms the cast,
				# after A it attack-moves; with Alt (or Meta on swapped Windows keyboards) held it pings.
				# Right click gives orders.
				if mb.shift_pressed:
					return
				if (mb.alt_pressed or mb.meta_pressed) and not (aim_tp or aim_ward or aim_slot >= 0 or aim_item >= 0):
					ping(rig.sim_at(mb.position))
					return
				if aim_tp:
					teleport(rig.sim_at(mb.position))
				elif aim_ward:
					plant(mb.position)
				elif aim_slot >= 0:
					cast(aim_slot, mb.position)
				elif aim_item >= 0:
					var s := aim_item
					aim_item = -1
					aim_plan = {}
					use_slot_at(s, rig.sim_at(mb.position))
				elif attack_armed:
					attack_armed = false
					command(mb.position, true)
				else:
					select_at(mb.position)
		return
	if not (e is InputEventKey):
		return
	var k := e as InputEventKey
	# the scoreboard shows while Tab is held: its release counts under the pause panel too
	if not k.pressed and k.physical_keycode == KEY_TAB:
		tab_held = false
		scoreboard = false
	# select_hero (default F1) centres on the hero, and follows it while held: its release counts anywhere
	if not k.pressed and Settings.matches_event("select_hero", k):
		rig.hero_key(false, _follow_target())
		return
	# chat wheel release (default Y / U) confirms hovered slice, or closes if in centre
	if not k.pressed and (Settings.matches_event("chat_wheel_1", k) or Settings.matches_event("chat_wheel_2", k)):
		if chat_wheel_open:
			confirm_chat_wheel()
			get_viewport().set_input_as_handled()
		return
	if hud.modal():
		if k.pressed and not k.echo and k.physical_keycode == KEY_ESCAPE and paused and not ended and not hud.settings_open():
			set_paused(false)
		return
	var slot := _skill_slot_for(k)
	if not k.pressed:
		if slot >= 0 and slot == aim_slot:
			# quick cast: cancel if released over blocking UI so it never casts behind it
			release_quick_cast(slot, get_viewport().get_mouse_position())
		return
	if k.echo:
		return
	if k.physical_keycode == KEY_ESCAPE and chat_wheel_open:
		close_chat_wheel()
		get_viewport().set_input_as_handled()
		return
	if talent_armed and k.physical_keycode in [KEY_1, KEY_2, KEY_ESCAPE]:
		if k.physical_keycode == KEY_ESCAPE:
			close_talents()
		else:
			pick_talent(0 if k.physical_keycode == KEY_1 else 1)
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("talents", k):
		# the tree opens (armed for 1 / 2 when a pick waits); pressed again it closes
		if talent_armed or (talent_open and not _talent_pick_ready()):
			close_talents()
		else:
			arm_talent()
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("fortify", k):
		try_fortify()
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("select_other", k):
		select_other_group()
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("select_all", k):
		set_unit_mode(2)
		get_viewport().set_input_as_handled()
		return
	var ctrl := k.ctrl_pressed or k.meta_pressed
	# Vespera with Familiars aloft: one key drops them all into Stone Form where they fly,
	# whoever is being commanded (it shares D with Hold, which stays hers until she has them)
	if Settings.matches_event("stone_form", k) and not ctrl and has_familiars():
		stone_form()
		get_viewport().set_input_as_handled()
		return
	# commanding the summons alone, Q is their own ability (Stone Form, the bear's recall)
	if slot == 0 and unit_mode == 1 and not ctrl:
		unit_specials()
		get_viewport().set_input_as_handled()
		return
	if slot >= 0:
		if ctrl:
			learn(slot)
		elif Settings.get_quick_cast_skills() and not (aim_kind(slot) in ["passive", "self"]):
			release_quick_cast(slot, get_viewport().get_mouse_position())
		else:
			begin_aim(slot)
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("tp", k):
		if Settings.get_quick_cast_items():
			_quick_tp(get_viewport().get_mouse_position())
		else:
			begin_tp_aim()
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("select_hero", k):
		if unit_mode != 0:
			set_unit_mode(0)
		rig.hero_key(true, _follow_target())
		get_viewport().set_input_as_handled()
		return
	var item_slot := _item_slot_for(k)
	if item_slot >= 0:
		# (an item armed by a click lets go: the key uses its own item toward the cursor)
		aim_item = -1
		use_slot(item_slot, get_viewport().get_mouse_position())
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("attack", k):
		if me_alive():
			disarm()
			attack_armed = true
		return
	if Settings.matches_event("stop", k):
		if unit_mode != 0:
			for u in bridge.owned_controllables(Defs.me):
				issue(SimBridge.CMD_UNIT_STOP, [u])
		if unit_mode != 1:
			issue(SimBridge.CMD_STOP, [])
		disarm()
		return
	if Settings.matches_event("hold", k):
		if unit_mode != 0:
			for u in bridge.owned_controllables(Defs.me):
				issue(SimBridge.CMD_UNIT_HOLD, [u])
		if unit_mode != 1:
			issue(SimBridge.CMD_HOLD, [])
		disarm()
		return
	if Settings.matches_event("home", k):
		if me_alive():
			issue(SimBridge.CMD_HOME, [])
			hud.toast("Returning to base")
		return
	if Settings.matches_event("shop", k):
		toggle_shop()
		return
	if Settings.matches_event("quick_buy", k):
		quick_buy()
		return
	if Settings.matches_event("courier", k):
		courier(not k.shift_pressed)
		return
	if Settings.matches_event("chat_wheel_1", k):
		open_chat_wheel(Vector2.INF, 0)
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("chat_wheel_2", k):
		open_chat_wheel(Vector2.INF, 6)
		get_viewport().set_input_as_handled()
		return
	if Settings.matches_event("taunt", k):
		if audio and me_alive():
			audio.hero_taunt()
		return
	if Settings.matches_event("pearl", k):
		drink_pearl()
		return
	match k.physical_keycode:
		KEY_TAB:
			# with the shop open Tab is the goal modifier (Tab + click), not the scoreboard
			tab_held = true
			scoreboard = not shop_open
		KEY_ESCAPE:
			if talent_panel_open():
				close_talents()
			elif shop_open:
				toggle_shop()
			elif is_armed():
				disarm()
			elif selected >= 0:
				select(-1)
			elif bridge.winner() < 0:
				set_paused(not paused)

func _skill_slot_for(k: InputEventKey) -> int:
	for i in 4:
		if Settings.matches_event("skill_%d" % i, k):
			return i
	return -1

func _item_slot_for(k: InputEventKey) -> int:
	for i in 6:
		if Settings.matches_event("item_%d" % i, k):
			return i
	return -1

func _quick_tp(screen: Vector2) -> void:
	if not me_alive():
		return
	var info := bridge.tp_info()
	if not bool(info["ready"]) or bool(info["reading"]):
		begin_tp_aim()
		return
	var mm := hud.minimap_under_mouse() if hud else Vector2.INF
	if mm != Vector2.INF:
		teleport(mm)
		return
	var ui_pt := hud.root.get_canvas_transform().affine_inverse() * screen if hud != null and hud.root != null else screen
	if hud != null and hud.mouse_over_ui_at(ui_pt):
		return
	teleport(rig.sim_at(screen))

## Left click at a screen point: select the unit drawn there for the inspect panel; the
## ground or your own hero clears it (the console already shows your hero).
func select_at(screen: Vector2) -> void:
	select(units.pick(rig.cam, screen, cur, Defs.me_team))

func select(i: int) -> void:
	if i < 0 or i == Defs.me or i * Defs.U_STRIDE >= cur.size():
		selected = -1
		selected_id = -1
		return
	selected = i
	selected_id = int(cur[i * Defs.U_STRIDE + Defs.U_ID])
	if audio:
		audio.ui("ui_click")

## Drop the selection once its unit is gone: a new unit in its slot, a dead creep or
## structure, or an enemy that turned invisible. Dead heroes stay selected (respawn timer).
func _check_selection() -> void:
	if selected < 0:
		return
	var b := selected * Defs.U_STRIDE
	if b >= cur.size() or int(cur[b + Defs.U_ID]) != selected_id \
			or int(cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0 \
			or (selected >= 10 and cur[b + Defs.U_HP] <= 0.0):
		selected = -1
		selected_id = -1

## Y or the death screen's banner: pay to come back now.
func try_buyback() -> void:
	if me_alive() or ended or stats.get("ember_reviving", false):
		return
	issue(SimBridge.CMD_BUYBACK, [], func(r: Variant) -> void:
		if said_yes(r):
			hud.toast("Bought back")
			if audio:
				audio.ui("buy")
			return
		if audio:
			audio.ui("error")
		if float(stats["buyback_cd"]) > 0.0:
			hud.toast("Buyback ready in %ds" % ceili(float(stats["buyback_cd"])))
		else:
			hud.toast("Buyback needs %d gold" % int(stats["buyback_cost"]))
	)

## V: drink a Deep Pearl (heals to full over five seconds; a blow breaks it).
func drink_pearl() -> void:
	if int(stats.get("pearls", 0)) <= 0:
		return
	if not me_alive():
		return
	issue(SimBridge.CMD_PEARL, [], func(r: Variant) -> void:
		if not said_yes(r):
			if audio:
				audio.ui("error")
			hud.toast("The Deep Pearl isn't ready")
	)

func apply_settings() -> void:
	if rig:
		rig.apply_settings()
	if world:
		apply_quality(Settings.get_quality())

func apply_quality(q: String) -> void:
	if units:
		units.apply_quality(q)
	if hud:
		hud.apply_quality(q)
	if jungle_marks:
		jungle_marks.apply_quality(q)
	if fx:
		fx.apply_quality(q)
	if Fog.current and is_instance_valid(Fog.current):
		Fog.current.apply_quality(q)

func set_paused(on: bool) -> void:
	paused = on
	hud.show_pause(on)
	# online only the host's pause stops the match, for everyone (see _frame)
	if net != null and net.is_host():
		net.set_paused(on)

func toggle_shop() -> void:
	shop_open = not shop_open
	if shop_open:
		scoreboard = false
		# (the shop and the talent tree share the middle of the screen: one at a time)
		close_talents()
	hud.show_shop(shop_open)
	if audio:
		audio.ui("ui_shop_open" if shop_open else "ui_click")

## Right click / A-click at a screen point: a unit you may attack under the cursor wins
## over the ground and over any ally drawn there. An enemy, or an ally you may deny, is
## attacked by its sim id (attack_unit); anything else is a move (or attack-move) to the
## ground under the cursor, even over an ally's body (walking to its feet instead could
## turn the hero back the way it came).
func command(screen: Vector2, attack: bool) -> void:
	if unit_mode != 0:
		var mode := unit_mode
		var ordered := order_units(screen, attack)
		if mode == 1:
			if not ordered:
				set_unit_mode(0)
			return
	var i := units.pick(rig.cam, screen, cur, Defs.me_team, units.bar_rects, true)
	var at := rig.sim_at(screen)
	# an attack the sim turns down (other than on a protected structure) goes to the ground
	if i >= 0 and i != Defs.me and attack_unit(i, func() -> void: order_at(at, attack, i)):
		return
	# a right click on a ground item (Tide Ember, Deep Pearl) walks over and takes it
	if not attack and i < 0:
		var drop := JungleMarks.drop_at(jungle.get("drops", PackedFloat32Array()), at, 90.0)
		if drop >= 0:
			issue(SimBridge.CMD_PICK_UP, [drop], func(r: Variant) -> void:
				if said_yes(r):
					fx.click_marker(world.at(at.x, at.y), false)
				else:
					order_at(at, attack, i)
			)
			return
	order_at(at, attack, i)

## Right click (or attack-move) for the player's controllable summons: attack the enemy
## clicked, else go to the ground (they keep to it until a stop). False without any.
func order_units(screen: Vector2, attack: bool) -> bool:
	var mine := bridge.owned_controllables(Defs.me)
	if mine.is_empty():
		return false
	var me_team := Defs.me_team
	var i := units.pick(rig.cam, screen, cur, me_team, units.bar_rects, true)
	var foe := i >= 0 and i != Defs.me and attackable(i) and int(cur[i * Defs.U_STRIDE + Defs.U_TEAM]) != me_team
	var at := rig.sim_at(screen).clamp(Vector2.ZERO, Vector2(Defs.SIZE, Defs.SIZE))
	var orders := []
	for u in mine:
		if foe:
			orders.append([SimBridge.CMD_UNIT_ATTACK, [u, i, int(cur[i * Defs.U_STRIDE + Defs.U_ID])]])
		else:
			orders.append([SimBridge.CMD_UNIT_GROUND, [u, at.x, at.y, attack]])
	if foe:
		at = Vector2(cur[i * Defs.U_STRIDE + Defs.U_X], cur[i * Defs.U_STRIDE + Defs.U_Y])
	var alone := unit_mode == 1
	issue_all(orders, func(answers: Array) -> void:
		if answers.any(func(r: Variant) -> bool: return said_yes(r)):
			fx.click_marker(world.at(at.x, at.y), attack or foe)
		elif alone and unit_mode == 1:
			# none of them could take the order: back to commanding the hero
			set_unit_mode(0)
	)
	return true

## The player's living Familiars (unit indices).
func familiars() -> PackedInt32Array:
	var out := PackedInt32Array()
	for u in stats.get("controllables", PackedInt32Array()) as PackedInt32Array:
		var at := u * Defs.U_STRIDE + Defs.U_CC
		if at < cur.size() and int(cur[at]) & Defs.CC_SUMMON_FAMILIAR != 0:
			out.append(u)
	return out

func has_familiars() -> bool:
	return hero == 15 and not familiars().is_empty()

## Seconds until the first Familiar can take Stone Form (0: ready now, -1: no Familiar).
func stone_form_cd() -> float:
	var best := -1.0
	for u in familiars():
		var cd := float(bridge.unit_info(u).get("stone_cd", 0.0))
		if best < 0.0 or cd < best:
			best = cd
	return best

## D (stone_form): every Familiar that can drops into Stone Form at once, without
## selecting them first.
func stone_form() -> void:
	var orders := []
	for u in familiars():
		orders.append([SimBridge.CMD_UNIT_SPECIAL, [u]])
	if orders.is_empty():
		hud.toast("No Familiars to command")
		return
	issue_all(orders, func(answers: Array) -> void:
		if answers.any(func(r: Variant) -> bool: return said_yes(r)):
			if audio:
				audio.ui("ui_click")
		else:
			var cd := stone_form_cd()
			hud.toast("Stone Form ready in %d s" % ceili(cd) if cd > 0.0 else "Stone Form not ready")
	)

## Q while commanding the summons: each uses its own ability (a Familiar's Stone Form,
## the Spirit Bear's recall).
func unit_specials() -> void:
	var orders := []
	for u in bridge.owned_controllables(Defs.me):
		orders.append([SimBridge.CMD_UNIT_SPECIAL, [u]])
	if orders.is_empty():
		hud.toast("Not ready")
		return
	issue_all(orders, func(answers: Array) -> void:
		if answers.any(func(r: Variant) -> bool: return said_yes(r)):
			if audio:
				audio.ui("ui_click")
		else:
			hud.toast("Not ready")
	)

## Who the player's orders go to (see `unit_mode`), announced in a toast.
func set_unit_mode(mode: int) -> void:
	var mine := bridge.owned_controllables(Defs.me)
	if mode != 0 and mine.is_empty():
		unit_mode = 0
		hud.toast("No units to command")
		return
	unit_mode = mode
	disarm()
	match mode:
		0:
			hud.toast("Commanding your hero")
		1:
			hud.toast("Commanding %d unit%s    •    Q their ability    •    %s your hero" % [
				mine.size(), "" if mine.size() == 1 else "s", Settings.label_for("select_hero")])
		2:
			hud.toast("Commanding your hero and %d unit%s" % [mine.size(), "" if mine.size() == 1 else "s"])

## Select Other Units (default §): the orders go to the summons alone; pressed again while
## they have them, the camera jumps to the first summon (as the hero's F1 jumps to it).
func select_other_group() -> void:
	var mine := bridge.owned_controllables(Defs.me)
	if unit_mode == 1 and not mine.is_empty():
		var b := mine[0] * Defs.U_STRIDE
		if rig != null and b + Defs.U_Y < cur.size():
			rig.jump(CameraRig.follow_point(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]), rig.zoom))
		return
	set_unit_mode(1)

## The hero's chip above the console: the orders go back to the hero; clicked again (already
## commanding it) the camera centres on the hero and follows it.
func select_hero_group() -> void:
	if unit_mode != 0:
		set_unit_mode(0)
	elif rig != null:
		rig.jump(CameraRig.follow_point(_follow_target(), rig.zoom), false)
		rig.follow = true

## The Fortify key (default J) or the button by the minimap: five seconds in which the
## team's towers, core and lane creeps take no damage (one team cooldown). A refusal says
## why: already on, or recharging. True when the order went out (online the sim answers
## when its turn applies).
func try_fortify() -> bool:
	if ended or finale_t >= 0.0:
		return false
	issue(SimBridge.CMD_FORTIFY, [], func(r: Variant) -> void: _fortified(said_yes(r)))
	return true

## The sim's answer to `try_fortify`.
func _fortified(ok: bool) -> void:
	fortify_st = bridge.fortify_state()
	if ok:
		# the cue (Defs.Cue.FORTIFY) brings the toast and the chime
		_sim_dirty = true
		return
	var left := float(fortify_st.get("left", 0.0))
	var cd := float(fortify_st.get("cd", 0.0))
	if audio:
		audio.ui("error")
	if left > 0.0:
		hud.toast("Your structures are already Fortified    •    %.1f s left" % left)
	elif cd > 0.0:
		hud.toast("Fortify is recharging    •    %d:%02d" % [ceili(cd) / 60, ceili(cd) % 60])
	else:
		hud.toast("Can't Fortify now")

## The talent tree shows above the abilities: opened by the talent key (armed for 1 / 2
## when a pick waits) or by its button beside them (for clicking).
func talent_panel_open() -> bool:
	return talent_armed or talent_open

func close_talents() -> void:
	talent_armed = false
	talent_open = false

## A pick waits: a talent point and a tier open at the hero's level.
func _talent_pick_ready() -> bool:
	return int(stats.get("talent_points", 0)) > 0 and _open_talent_tier() >= 0

## The talent button beside the abilities: open or close the tree. Opened by a click it is
## not armed, so keys 1 and 2 still use items; a click on a lit talent takes it.
func toggle_talent_panel() -> void:
	if talent_panel_open():
		close_talents()
	else:
		if shop_open:
			toggle_shop()
		stats = bridge.hero_state(Defs.me)
		talent_open = true
	if audio:
		audio.ui("ui_click")

## The player's hero's talent tree (SimBridge.talents, fetched once): four tiers of
## [left label, right label, level].
var _talent_tree: Array = []
var _talent_tree_hero := -1

func talent_tree() -> Array:
	var h := bridge.hero()
	if h != _talent_tree_hero:
		_talent_tree = SimBridge.talents(h)
		_talent_tree_hero = h
	return _talent_tree

## The lowest talent tier the player may pick now (-1 when none).
func _open_talent_tier() -> int:
	var picks: PackedInt32Array = stats.get("talents", PackedInt32Array())
	var level := int(stats.get("level", 1))
	var tree := talent_tree()
	for tier in mini(picks.size(), tree.size()):
		if picks[tier] == 0 and level >= int(tree[tier][2]):
			return tier
	return -1

## The talent key: open the tree, armed so 1 takes the left talent of the open tier and 2
## the right; without a pick waiting it only shows the tree.
func arm_talent() -> void:
	if shop_open:
		toggle_shop()
	stats = bridge.hero_state(Defs.me)
	talent_open = true
	var tier := _open_talent_tier()
	if int(stats.get("talent_points", 0)) <= 0 or tier < 0:
		talent_armed = false
		hud.toast("No talent to pick    •    Talents come at levels 10, 15, 20 and 25")
		return
	var row: Array = talent_tree()[tier]
	talent_armed = true
	hud.toast("Talent (level %d):    [1] %s    •    [2] %s" % [int(row[2]), row[0], row[1]])

## Keys 1 / 2 with the talent key armed: take that side of the open tier; the tree closes.
func pick_talent(side: int) -> void:
	if pick_talent_tier(_open_talent_tier(), side):
		close_talents()

## Take talent `side` (0 left, 1 right) of `tier` (0-3). The keys disarm after one pick
## (1 and 2 are item keys again); a tree opened for clicking stays open while picks wait.
func pick_talent_tier(tier: int, side: int) -> bool:
	talent_armed = false
	if tier < 0 or not bridge.can_pick_talent(tier, side):
		if audio:
			audio.ui("error")
		hud.toast("No talent to pick")
		return false
	issue(SimBridge.CMD_TALENT, [tier, side], func(r: Variant) -> void: _talent_taken(said_yes(r), tier, side))
	return true

## The sim's answer to a talent pick (`pick_talent_tier`).
func _talent_taken(ok: bool, tier: int, side: int) -> void:
	if not ok:
		if audio:
			audio.ui("error")
		hud.toast("No talent to pick")
		return
	_sim_dirty = true
	stats = bridge.hero_state(Defs.me)
	_talent_points_seen = int(stats.get("talent_points", 0))
	if not _talent_pick_ready():
		talent_open = false
	if audio:
		audio.play("level_up", 0.5, 0.12)
	if fx != null and units != null:
		var v := units.view(Defs.me)
		if v != null and v.alive and v.is_visible_in_tree():
			fx.burst("level", v.global_position + Vector3(0, 0.25, 0), Defs.GOLD.lightened(0.25), 36)
	hud.toast("Talent    •    %s" % String(talent_tree()[tier][side]))

## A talent pick just came in: say which key opens it.
func _announce_talent() -> void:
	var n := int(stats.get("talent_points", 0))
	if n > _talent_points_seen and hud:
		hud.toast("Talent ready    •    press %s" % Settings.label_for("talents"))
	_talent_points_seen = n

## Unit `i` may be attacked by the player: a visible enemy, or an ally it may deny.
func attackable(i: int) -> bool:
	var b := i * Defs.U_STRIDE
	if i < 0 or i == Defs.me or b >= cur.size() or cur[b + Defs.U_HP] <= 0.0:
		return false
	var flags := int(cur[b + Defs.U_FLAGS])
	if flags & Defs.F_HIDDEN != 0:
		return false
	return int(cur[b + Defs.U_TEAM]) != Defs.me_team or flags & Defs.F_DENY != 0

## Order an attack on unit `i`, the unit picked on screen, by its sim id. False when it
## can't be attacked (the caller orders the ground). The sim's answer: a protected enemy
## structure says so; any other refusal runs `refused` (the caller's ground order).
## Online the marker and the hero's acknowledgement come at once, as the click lands.
func attack_unit(i: int, refused := Callable()) -> bool:
	if not attackable(i):
		return false
	var b := i * Defs.U_STRIDE
	var at := Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y])
	var now := net != null
	if now:
		fx.click_marker(world.at(at.x, at.y), true)
		if audio:
			audio.hero_order(true)
	issue(SimBridge.CMD_ATTACK, [i, int(cur[b + Defs.U_ID])], func(r: Variant) -> void:
		match said_int(r):
			0:
				if not now:
					fx.click_marker(world.at(at.x, at.y), true)
					if audio:
						audio.hero_order(true)
			1:
				hud.toast(protected_text(i))
				if audio:
					audio.ui("error")
				if not now:
					fx.click_marker(world.at(at.x, at.y), true)
			_:
				if refused.is_valid():
					refused.call()
	)
	return true

## Move (or attack-move) to sim point `target`; `picked` is the unit under the click, if
## any. The marker goes where the sim sends the hero (open ground beside trees); online
## it goes down at once, at the click.
func order_at(target: Vector2, attack: bool, picked := -1) -> void:
	target = target.clamp(Vector2.ZERO, Vector2(Defs.SIZE, Defs.SIZE))
	var enemy := picked >= 0 and int(cur[picked * Defs.U_STRIDE + Defs.U_TEAM]) != Defs.me_team
	var now := net != null
	if now and me_alive():
		if audio:
			audio.hero_order(attack)
		fx.click_marker(world.at(target.x, target.y), attack or enemy)
	issue(SimBridge.CMD_GROUND, [target.x, target.y, attack], func(r: Variant) -> void:
		var accepted: Dictionary = r if r is Dictionary else {}
		if now or not bool(accepted.get("ok", false)):
			return
		var mark: Vector2 = accepted["goal"]
		if audio and me_alive():
			audio.hero_order(attack)
		fx.click_marker(world.at(mark.x, mark.y), attack or enemy)
	)

## Why enemy structure `i` can't be attacked yet, as the sim rules it (Game::invulnerable):
## each tower until the previous tier in its lane falls; the core until any lane's T3
## any one lane have fallen.
func protected_text(i: int) -> String:
	var b := i * Defs.U_STRIDE
	if i >= 0 and b < cur.size() and int(cur[b + Defs.U_KIND]) == Defs.K_CORE:
		return "Protected    •    " + Hud.CORE_RULE
	return "Protected    •    " + Hud.TOWER_RULE

func begin_aim(slot: int) -> void:
	attack_armed = false
	aim_ward = false
	aim_tp = false
	aim_item = -1
	if aim_kind(slot) == "passive":
		hud.toast("%s is a passive    •    always on once learned" % spells[slot][0])
		return
	if aim_kind(slot) == "self":
		cast(slot, get_viewport().get_mouse_position())
	else:
		aim_slot = slot

## The player's ability `slot` as SimBridge.ability() describes it (fetched once).
func ability(slot: int) -> Dictionary:
	if abilities.size() != 4:
		abilities = []
		for s in 4:
			abilities.append(SimBridge.ability(bridge.hero(), s))
	return abilities[clampi(slot, 0, 3)]

## How ability `slot` is aimed: "line", "cone", "point", "dash", "unit", "ally", "self"
## or "passive" (nothing to cast).
func aim_kind(slot: int) -> String:
	return String(ability(slot).get("aim", "self"))

## Where a cast aimed at screen point `screen` goes (sim units): unit-target abilities
## take the centre of the picked unit; ground and directional abilities use terrain.
## The sim's unit-target rule takes the unit nearest this point, so a creep under the
## cursor is hit even with a hero close by; the aim preview uses the same point.
func cast_point(screen: Vector2, slot: int) -> Vector2:
	if aim_kind(slot) in ["unit", "ally"]:
		var i := units.pick(rig.cam, screen, cur, Defs.me_team)
		if i >= 0 and i != Defs.me:
			var b := i * Defs.U_STRIDE
			return Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y])
	return rig.sim_at(screen)

## Ability `slot` aimed at screen point `screen`: SimBridge.aim_plan for cast_point(screen, slot),
## the one targeting rule for both the preview (what fx.aim draws) and the release
## (cast() sends the plan's point), so the spell lands where the preview shows.
func aim_at(slot: int, screen: Vector2) -> Dictionary:
	var at := cast_point(screen, slot)
	return bridge.aim_plan(slot, at.x, at.y)

## Keys 1-6: use the item in inventory slot `s` toward the ground under screen point
## `screen` (the Wayglass Shard steps that way, the Hushfall Scepter silences the enemy
## hero nearest it; the rest go off where the hero stands). A refusal says why.
func use_slot(s: int, screen: Vector2) -> void:
	var target := rig.sim_at(screen) if rig else (me_pos() if cur.size() > Defs.me_row + Defs.U_Y else Vector2.ZERO)
	var slots: PackedInt32Array = stats.get("slots", PackedInt32Array())
	var k: int = slots[s] if s < slots.size() else -1
	# a Watchlight's slot key aims it (a click plants it), a Lodestar Scroll's aims a
	# teleport, as T does (a click picks the tower)
	if k >= 0 and k == SimBridge.ward_item():
		if Settings.get_quick_cast_items():
			var wi := bridge.ward_info()
			if me_alive() and int(wi["held"]) > 0 and not bool(wi.get("disabled", false)):
				var ui_pt := hud.root.get_canvas_transform().affine_inverse() * screen if hud != null and hud.root != null else screen
				if hud == null or not hud.mouse_over_ui_at(ui_pt):
					plant(screen)
					return
		begin_ward_aim()
		return
	if k >= 0 and k == tp_item:
		if Settings.get_quick_cast_items():
			_quick_tp(screen)
		else:
			begin_tp_aim()
		return
	var j := int(shop_items[k][7]) if k >= 0 else -1
	issue(SimBridge.CMD_USE_SLOT, [s, target.x, target.y], func(r: Variant) -> void:
		if said_yes(r):
			hud.press_item(j)
			return
		hud.fail_item(j)
		if audio:
			audio.ui("error")
		if k < 0:
			hud.toast("Slot %d is empty" % (s + 1))
			return
		_refused(k, j)
	)

## A plain click on inventory slot `s` (hud.gd; a drag moves the item instead): an item
## aimed at a point (AIMED_ITEMS) waits for a left click on the world or the minimap, a
## Watchlight or a Lodestar Scroll aims as its key does, any other use goes off at once.
func click_slot(s: int) -> void:
	var slots: PackedInt32Array = stats.get("slots", PackedInt32Array())
	var k: int = slots[s] if s >= 0 and s < slots.size() else -1
	if k < 0:
		return
	if k == SimBridge.ward_item():
		begin_ward_aim()
	elif k == tp_item:
		begin_tp_aim()
	elif item_reach(k) > 0.0:
		begin_item_aim(s)
	else:
		use_slot(s, get_viewport().get_mouse_position())

## Arm the aimed item in inventory slot `s`: a refusal (recharging, short of mana, still
## settling from the backpack, the Blink Dagger locked) says why at once, as its key would.
func begin_item_aim(s: int) -> void:
	var slots: PackedInt32Array = stats.get("slots", PackedInt32Array())
	var k: int = slots[s] if s >= 0 and s < slots.size() else -1
	if k < 0:
		return
	var j := int(shop_items[k][7])
	if j < 0 or not me_alive() or String(bridge.item_refusal(j)) != "":
		hud.fail_item(j)
		if audio:
			audio.ui("error")
		_refused(k, j)
		return
	disarm()
	aim_item = s

## The armed item in inventory slot `s` used toward sim point `target` (a left click on the
## world or the minimap). A refusal says why.
func use_slot_at(s: int, target: Vector2) -> void:
	var slots: PackedInt32Array = stats.get("slots", PackedInt32Array())
	var k: int = slots[s] if s >= 0 and s < slots.size() else -1
	var j := int(shop_items[k][7]) if k >= 0 else -1
	if k < 0:
		hud.fail_item(j)
		if audio:
			audio.ui("error")
		return
	issue(SimBridge.CMD_USE_SLOT, [s, target.x, target.y], func(r: Variant) -> void:
		if said_yes(r):
			hud.press_item(j)
			return
		hud.fail_item(j)
		if audio:
			audio.ui("error")
		_refused(k, j)
	)

## How far shop item `k`'s use reaches when it aims at a point (AIMED_ITEMS), else 0.
static func item_reach(k: int) -> float:
	if _aimed.is_empty():
		for slug: String in AIMED_ITEMS:
			var i := Icons.item_by_slug(slug)
			if i >= 0:
				_aimed[i] = AIMED_ITEMS[slug]
	return float((_aimed[k] as Array)[0]) if _aimed.has(k) else 0.0

## "dash" (a step toward the point) or "point" (the enemy nearest it) for an aimed item.
static func item_aim_kind(k: int) -> String:
	item_reach(k)
	return String((_aimed[k] as Array)[1]) if _aimed.has(k) else ""

## The Blink Dagger's shop index (-1 if the shop has none).
static func blink_item() -> int:
	return Icons.item_by_slug("blink_dagger")

## Use active item `slot` (an index into SimBridge.active_items()) toward screen point
## `screen`, wherever it sits in the inventory.
func use_item(slot: int, screen: Vector2) -> void:
	var target := rig.sim_at(screen) if rig else (me_pos() if cur.size() > Defs.me_row + Defs.U_Y else Vector2.ZERO)
	issue(SimBridge.CMD_USE_ITEM, [slot, target.x, target.y], func(r: Variant) -> void:
		if said_yes(r):
			hud.press_item(slot)
			return
		hud.fail_item(slot)
		if audio:
			audio.ui("error")
		_refused(SimBridge.active_items()[slot], slot)
	)

## Why item `k` (active index `j`, -1 for none) could not be used.
func _refused(k: int, j: int) -> void:
	var item_name := String(shop_items[k][0]) if k >= 0 and k < shop_items.size() else "That item"
	if j >= 0 and bridge.item_refusal(j) == "blink_locked":
		hud.toast("Blink Dagger is disabled for %d s after damage from an enemy hero or summon" % ceili(float(stats.get("blink_lock", 0.0))))
		return
	var counts: PackedInt32Array = stats.get("items", PackedInt32Array())
	var cd: PackedFloat32Array = stats.get("item_cd", PackedFloat32Array())
	var why := String(bridge.item_refusal(j)) if j >= 0 else ""
	if j < 0:
		hud.toast("%s has no use    •    Its bonuses always count" % item_name)
	elif k >= counts.size() or counts[k] == 0:
		hud.toast("No %s in your bag    •    Buy it in the Armory (B)" % item_name)
	elif j < cd.size() and cd[j] > 0.0:
		hud.toast("%s is recharging    •    %d s" % [item_name, ceili(cd[j])])
	elif not me_alive():
		hud.toast("Respawning")
	elif why == "inactive":
		# moved out of the backpack away from a shop: it wakes after BACKPACK_CD
		var slots: PackedInt32Array = stats.get("slots", PackedInt32Array())
		var bcd: PackedFloat32Array = stats.get("backpack_cd", PackedFloat32Array())
		var s := slots.find(k)
		var left := bcd[s] if s >= 0 and s < bcd.size() else 0.0
		hud.toast("%s is waking from the backpack    •    %d s" % [item_name, ceili(left)])
	elif why == "no_mana":
		hud.toast("Not enough mana for the %s" % item_name)
	else:
		hud.toast("%s can't be used now    •    Stunned, rooted or no target" % item_name)

## True while any spell, item, Watchlight, Lodestar Scroll or attack-move is armed.
func is_armed() -> bool:
	return aim_slot >= 0 or aim_ward or aim_tp or attack_armed or aim_item >= 0

## Quick-cast key release: cancel cleanly if the cursor sits over blocking UI (shop,
## inventory, scoreboard, minimap, console) instead of casting behind it.
func release_quick_cast(slot: int, screen: Vector2) -> bool:
	var ui_pt := hud.root.get_canvas_transform().affine_inverse() * screen if hud != null and hud.root != null else screen
	if hud != null and hud.mouse_over_ui_at(ui_pt):
		disarm()
		return false
	cast(slot, screen)
	return true

## No spell, item, ward, teleport or attack-move armed any more.
func disarm() -> void:
	aim_slot = -1
	aim_ward = false
	aim_tp = false
	aim_item = -1
	attack_armed = false
	aim_plan = {}

## A Watchlight's slot key: aim it (range ring, spot and walk preview). Without one, say so.
func begin_ward_aim() -> void:
	if not me_alive():
		return
	var info := bridge.ward_info()
	if int(info["held"]) <= 0:
		if audio:
			audio.ui("error")
		if int(info["stock"]) > 0:
			hud.toast("No Watchlight    •    %d g in the Armory (B), %d in stock" % [int(info["price"]), int(info["stock"])])
		else:
			hud.toast("No Watchlight    •    The Armory restocks in %d s" % ceili(float(info["restock"])))
		return
	if bool(info.get("disabled", false)):
		if audio:
			audio.ui("error")
		hud.toast("Watchlight can't be planted now    •    Items are disabled")
		return
	disarm()
	aim_ward = true

## T or a Lodestar Scroll's slot key: aim a teleport (fx.aim marks where the hero would
## land: beside the allied tower nearest the cursor, or at the fountain). A refusal says
## why: no scroll in the bag, recharging, silenced, or already reading one.
func begin_tp_aim() -> void:
	if not me_alive():
		return
	var info := bridge.tp_info()
	if bool(info["reading"]):
		hud.toast("Teleporting    •    %.1f s    •    Any order breaks it" % float(info["left"]))
		return
	if bool(info["ready"]):
		disarm()
		aim_tp = true
		return
	_tp_refused(info)

## Why the Lodestar Scroll can't be read now (SimBridge.tp_info `info`).
func _tp_refused(info: Dictionary) -> void:
	if audio:
		audio.ui("error")
	hud.fail_item(int(shop_items[tp_item][7]) if tp_item >= 0 else -1)
	if int(info["held"]) <= 0:
		if int(info.get("cargo", 0)) > 0:
			hud.toast("Your Lodestar Scroll is already on the courier")
		elif int(info["owned"]) > 0:
			hud.toast("Your Lodestar Scroll is in the stash    •    C sends the courier")
		else:
			hud.toast("No Lodestar Scroll    •    %d g in the Armory (B)" % int(info["price"]))
	elif float(info["cd"]) > 0.0:
		hud.toast("Lodestar Scroll is recharging    •    %d s" % ceili(float(info["cd"])))
	else:
		hud.toast("Can't teleport now    •    Stunned, silenced or in the air")

## Alt/Meta + click at sim point `p` (the world or the minimap under the click): ping it for
## the team. The allied bots answer the call (fight, push, defend or gather there, by
## what lies under it); the marker, chime and minimap rings follow from the sim's cue.
func ping(p: Vector2) -> void:
	issue(SimBridge.CMD_PING, [p.x, p.y], func(r: Variant) -> void:
		var kind := said_int(r)
		if kind >= 0:
			pings = bridge.pings()
			ping_responders = bridge.ping_answering()
			var ack_words := ["On my way!", "Pushing!", "Defending!", "On my way!"]
			_show_rally_ack(bridge.last_call_responders(), ack_words[clampi(kind, 0, 3)], false)
			return
		if audio:
			audio.ui("error")
		hud.toast("Too many pings    •    Wait a moment")
	)

## Open the `Y`/`U` 6-option radial chat wheel centred near the cursor.
func open_chat_wheel(at_canvas := Vector2.INF, offset := 0) -> void:
	if loading or ended or finale_t >= 0.0 or (hud != null and hud.modal()):
		return
	chat_wheel_offset = offset
	disarm()
	var vp := hud._vp if hud != null else Vector2(1920, 1080)
	var m := at_canvas
	if m == Vector2.INF:
		m = hud.root.get_local_mouse_position() if (hud != null and hud.root != null) else vp * 0.5
	var mm := hud.minimap_under_mouse() if (hud != null and hud.root != null) else Vector2.INF
	if mm != Vector2.INF:
		_chat_wheel_sim = mm
	elif rig != null and rig.world != null and rig.cam != null and (hud == null or not hud.mouse_over_ui()):
		_chat_wheel_sim = rig.sim_at(get_viewport().get_mouse_position())
	else:
		_chat_wheel_sim = me_pos() if cur.size() > Defs.U_Y else Vector2(2400, 2400)
	chat_wheel_center = Hud.clamp_wheel_center(m, vp)
	chat_wheel_mouse = chat_wheel_center
	chat_wheel_sector = -1
	chat_wheel_open = true
	if audio:
		audio.ui("ui_click")

## Track cursor aim on the radial chat wheel in HUD canvas coordinates.
func update_chat_wheel_mouse(canvas_pos: Vector2) -> void:
	chat_wheel_mouse = canvas_pos
	var next := Hud.wheel_sector_at(chat_wheel_center, canvas_pos)
	if next != chat_wheel_sector:
		chat_wheel_sector = next
		if next >= 0 and audio:
			audio.ui("ui_hover")

## Close the radial chat wheel without firing a directive.
func close_chat_wheel() -> void:
	chat_wheel_open = false
	chat_wheel_sector = -1

## Confirm the currently hovered slice (on `Y` release or left-click), then close the wheel.
func confirm_chat_wheel() -> bool:
	var sector := chat_wheel_sector
	close_chat_wheel()
	if sector >= 0:
		return fire_chat_wheel(chat_wheel_offset + sector)
	return false

## Execute tactical chat-wheel directive `call` (0..5) toward `target` (or the captured spot).
func fire_chat_wheel(call: int, target := Vector2.INF) -> bool:
	if call < 0 or call >= Defs.CHAT_LABEL.size():
		return false
	var at := target
	if at == Vector2.INF:
		if call == 5 and me_alive():
			at = me_pos()
		elif _chat_wheel_sim != Vector2.ZERO:
			at = _chat_wheel_sim
		else:
			at = me_pos() if cur.size() > Defs.me_row + Defs.U_Y else Vector2(2400, 2400)
	var answered := [false]
	issue(SimBridge.CMD_CHAT, [call, at.x, at.y], func(r: Variant) -> void:
		if said_int(r) >= 0:
			answered[0] = true
			pings = bridge.pings()
			ping_responders = bridge.ping_answering()
			_show_rally_ack(bridge.last_call_responders(), Defs.CHAT_ACK[call], call == 3)
			return
		if audio:
			audio.ui("error")
		hud.toast("Too many calls    •    Wait a moment")
	)
	# offline the sim has answered already; online the call is on its way
	return answered[0] or net != null

## Show HUD rally count + hero names and brief world callouts over responding allied bots.
func _show_rally_ack(responders: PackedInt32Array, world_word: String, retreating: bool) -> void:
	var names := PackedStringArray()
	for j in responders:
		names.append(_hero_name(j))
		if overlay != null and units != null:
			var v := units.view(j)
			if v != null and v.alive:
				overlay.popup(world_word, v.head() + Vector3(0, 0.45, 0), Defs.TEAM[Defs.me_team].lightened(0.28), 1.05)
	# with no bot on the side there is nobody to answer: the players have heard it
	var bots := false
	for j in range(Defs.me_team * 5, Defs.me_team * 5 + 5):
		bots = bots or not bridge.is_human(j)
	if hud != null and bots:
		hud.rally_ack(responders.size(), names, retreating)

## Read the Lodestar Scroll toward sim point `p` (the world or the minimap under a
## click): a 3 s channel, then the hero steps out beside the allied tower nearest `p`,
## or at the fountain. Enemies who see the landing see it coming.
func teleport(p: Vector2) -> void:
	aim_tp = false
	aim_plan = {}
	if not me_alive():
		return
	var plan := bridge.tp_plan(p.x, p.y)
	issue(SimBridge.CMD_TELEPORT, [p.x, p.y], func(r: Variant) -> void:
		if said_yes(r):
			hud.press_item(int(shop_items[tp_item][7]))
			return
		if bool(plan["too_close"]) and bool(bridge.tp_info()["ready"]):
			if audio:
				audio.ui("error")
			hud.toast("Too close to teleport    •    Pick a farther tower or the fountain")
		else:
			_tp_refused(bridge.tp_info())
	)

## Plant a Watchlight at the ground under screen point `screen` (the hero walks into
## range first).
func plant(screen: Vector2) -> void:
	aim_ward = false
	aim_plan = {}
	var target := rig.sim_at(screen)
	issue(SimBridge.CMD_PLANT, [target.x, target.y], func(r: Variant) -> void:
		if said_yes(r):
			return
		if audio:
			audio.ui("error")
		if bool(bridge.ward_info().get("disabled", false)):
			hud.toast("Watchlight can't be planted now    •    Items are disabled")
		else:
			hud.toast("No Watchlight to plant")
	)

func cast(slot: int, screen: Vector2) -> void:
	aim_slot = -1
	aim_ward = false
	aim_tp = false
	aim_plan = {}
	var plan := aim_at(slot, screen)
	var target: Vector2 = plan["at"]
	issue(SimBridge.CMD_CAST, [slot, target.x, target.y], func(r: Variant) -> void:
		if said_yes(r):
			hud.press_slot(slot)
		else:
			_cast_refused(slot)
	)

## Why ability `slot` didn't go off (the sim turned the cast down).
func _cast_refused(slot: int) -> void:
	hud.fail_slot(slot)
	if audio:
		audio.ui("error")
	var cd: PackedFloat32Array = stats["cd"]
	var ranks: PackedInt32Array = stats["ranks"]
	var block := bridge.cast_block(slot)
	var msg := "No valid target in reach"
	if not me_alive():
		msg = "Respawning"
	elif block == "stunned":
		msg = "Stunned"
	elif block == "taunted":
		msg = "Taunted    •    Can't cast"
	elif block == "hexed":
		msg = "Hexed    •    Can't cast"
	elif block == "silenced":
		msg = "Silenced    •    Can't cast"
	elif block == "rooted":
		msg = "Rooted    •    Can't move"
	elif slot == 3 and int(stats["level"]) < 6:
		msg = "Ultimate unlocks at level 6"
	elif ranks[slot] == 0:
		msg = "Not learned yet    •    Ctrl + key to learn"
	elif cd[slot] > 0.0:
		msg = "On cooldown"
		if audio:
			audio.hero_refused("notready")
	elif float(stats["mana"]) < float(spells[slot][2]):
		msg = "Need more mana"
		if audio:
			audio.hero_refused("nomana")
	elif aim_kind(slot) == "unit":
		msg = "No enemy there"
	elif aim_kind(slot) == "ally":
		msg = "No allied hero there"
	hud.toast(msg)

func learn(slot: int) -> void:
	var rank := bridge.rank(Defs.me, slot)
	issue(SimBridge.CMD_LEARN, [slot], func(r: Variant) -> void:
		if said_yes(r):
			if audio:
				audio.ui("ui_click")
			hud.toast("%s    •    Rank %d" % [spells[slot][0], rank + 1])
			hud.flash_slot(slot)
		elif bridge.skill_points(Defs.me) == 0:
			hud.toast("No skill points    •    Level up to earn one")
		elif rank >= SimBridge.max_rank(slot):
			hud.toast("Already at max rank")
		else:
			hud.toast("Rank %d needs level %d" % [rank + 1, SimBridge.rank_level(slot, rank)])
	)

## Where a bought item went, said after the item's name: the backpack's 3 slots carry
## items without their effects or uses until a drag puts them in slots 1-6.
const IN_BAG := "In your bag"
const IN_BACKPACK := "In your backpack (inactive: drag it to slots 1–6)"
const IN_STASH := "In the stash: C sends the courier"

## Buy shop item `slot`: a completed item buys whatever parts and recipes are missing.
## A refusal says why: one owned already, no room, unavailable stock or gold. `then`
## runs once the sim has answered (bought or not).
func buy(slot: int, announce := -1, then := Callable()) -> void:
	var reach := int(stats.get("reach", 0))
	var deal: Dictionary = bridge.purchase_plan(slot)
	var plan := Hud.buy_plan(shop_items, slot, stats)
	var before_have := Hud._have(stats) if announce >= 0 and stats.has("items") else PackedInt32Array()
	var before_bag: PackedInt32Array = (stats.get("items", PackedInt32Array()) as PackedInt32Array).duplicate()
	var before_pack: PackedInt32Array = (stats.get("backpack", PackedInt32Array()) as PackedInt32Array).duplicate()
	issue(SimBridge.CMD_BUY, [slot], func(r: Variant) -> void:
		_bought(said_yes(r), slot, announce, reach, deal, plan, before_have, before_bag, before_pack)
		if then.is_valid():
			then.call()
	)

## The sim's answer to `buy(slot, announce)`, with what the shop knew when it was asked.
func _bought(ok: bool, slot: int, announce: int, reach: int, deal: Dictionary, plan: Vector2i,
		before_have: PackedInt32Array, before_bag: PackedInt32Array, before_pack: PackedInt32Array) -> void:
	if ok:
		_sim_dirty = true
		if audio:
			audio.ui("buy")
			audio.hero_say("buy")
		var after := bridge.hero_state(Defs.me)
		# (fresh now: a second buy before the next tick compares against this one)
		stats = after
		var after_have := Hud._have(after) if announce >= 0 and after.has("items") else PackedInt32Array()
		var after_bag: PackedInt32Array = after.get("items", PackedInt32Array())
		var after_pack: PackedInt32Array = after.get("backpack", PackedInt32Array())
		var announced_formed := announce >= 0 and announce < after_have.size() and announce < before_have.size() \
			and after_have[announce] > before_have[announce]
		var announced_waiting := announce >= 0 and int(after.get("quick_waiting", -1)) == announce
		var names := PackedStringArray()
		for k in deal["formed"]:
			names.append(String(shop_items[k][0]))
		if announced_formed or announced_waiting:
			names = PackedStringArray([String(shop_items[announce][0])])
		elif names.is_empty():
			names.append(String(shop_items[slot][0]))
		var what := ", ".join(names)
		var dest := String(deal["destination"])
		if announced_waiting or bool(deal["pending"]):
			hud.toast("%s    •    Parts and recipe paid; C combines them on delivery" % what)
		elif announced_formed:
			# the goal formed where its parts were: the bag, the backpack (a full bag) or the stash
			var where := IN_STASH
			if announce < after_bag.size() and announce < before_bag.size() and after_bag[announce] > before_bag[announce]:
				where = IN_BAG
			elif _backpack_gained(before_pack, after_pack, announce):
				where = IN_BACKPACK
			hud.toast("%s    •    %s" % [what, where])
		elif dest == "stash":
			hud.toast("%s    •    %s" % [what, IN_STASH])
		elif dest == "mixed":
			# the carried share went to the backpack when the bag gained nothing
			var packed := _backpack_gained(before_pack, after_pack) and not _bag_gained(before_bag, after_bag)
			hud.toast("%s    •    %s" % [what, "In your backpack (inactive) and stash" if packed else "In your bag and stash"])
		elif dest == "backpack":
			hud.toast("%s    •    %s" % [what, IN_BACKPACK])
		else:
			hud.toast("%s    •    %s" % [what, IN_BAG])
		return
	if audio:
		audio.ui("error")
	var now := bridge.price_now(slot)
	var ward := SimBridge.ward_item()
	var reason := String(deal["reason"])
	if now < 0:
		if reason == "no_space":
			hud.toast("Inventory and stash are full    •    Right-click an item to sell")
		elif reason == "waiting":
			hud.toast("%s is paid    •    C brings its parts together" % shop_items[slot][0])
		elif slot == ward and int(bridge.ward_info()["stock"]) <= 0:
			hud.toast("No Watchlights in stock    •    One more in %d s" % ceili(float(bridge.ward_info()["restock"])))
		elif slot == ward or reason == "owned":
			hud.toast("You already own the %s" % shop_items[slot][0])
		elif int(shop_items[slot][6]) == 4 and reach & 4 == 0:
			hud.toast("%s is sold only at the hidden shops" % shop_items[slot][0])
		elif plan.x == slot:
			hud.toast("%s is sold only at the %s" % [shop_items[slot][0], Hud.shop_places(int(shop_items[slot][6]))])
		elif plan.x >= 0:
			hud.toast("%s needs the %s    •    Sold only at the %s" % [shop_items[slot][0], shop_items[plan.x][0],
				Hud.shop_places(int(shop_items[plan.x][6]))])
		else:
			hud.toast("%s is not available here" % shop_items[slot][0])
	else:
		hud.toast("Not enough gold    •    %d needed" % now)

## Sell one shop item `slot` from the inventory, at any shop.
func sell(slot: int) -> void:
	issue(SimBridge.CMD_SELL, [slot], func(r: Variant) -> void:
		if said_yes(r):
			if audio:
				audio.ui("buy")
			hud.toast("Sold %s for %d gold" % [shop_items[slot][0], SimBridge.sell_value(slot)])
		else:
			if audio:
				audio.ui("error")
			hud.toast("Nothing to sell" if int(stats.get("reach", 0)) != 0 else "Sell at a shop    •    Press H to walk home")
	)

## Sell one shop item `slot` from the stash, at the base shop.
func sell_stash(slot: int) -> void:
	issue(SimBridge.CMD_SELL_STASH, [slot], func(r: Variant) -> void:
		if said_yes(r):
			if audio:
				audio.ui("buy")
			hud.toast("Sold %s for %d gold" % [shop_items[slot][0], SimBridge.sell_value(slot)])
		else:
			if audio:
				audio.ui("error")
			hud.toast("Sell from the stash at your fountain    •    Or send it out with C")
	)

## Whether the backpack's slots (shop items, -1 empty) went from `before` to `after` by
## gaining an item (item `k` only, if given).
static func _backpack_gained(before: PackedInt32Array, after: PackedInt32Array, k := -1) -> bool:
	var left := Array(before)
	for item in after:
		if item < 0:
			continue
		var at := left.find(item)
		if at >= 0:
			left.remove_at(at)
		elif k < 0 or item == k:
			return true
	return false

## Whether the bag's counts per shop item (hero_state "items") grew anywhere.
static func _bag_gained(before: PackedInt32Array, after: PackedInt32Array) -> bool:
	for k in mini(before.size(), after.size()):
		if after[k] > before[k]:
			return true
	return false

## Sell one shop item `item` from the backpack, at any shop. True when the order went out.
func sell_backpack(item: int) -> bool:
	if item < 0 or item >= shop_items.size():
		return false
	issue(SimBridge.CMD_SELL_BACKPACK, [item], func(r: Variant) -> void:
		if said_yes(r):
			_sim_dirty = true
			stats = bridge.hero_state(Defs.me)
			if audio:
				audio.ui("buy")
			hud.toast("Sold %s for %d gold" % [shop_items[item][0], SimBridge.sell_value(item)])
			return
		if audio:
			audio.ui("error")
		hud.toast("Nothing to sell" if int(stats.get("reach", 0)) != 0 else "Sell at a shop    •    Press H to walk home")
	)
	return true

## Make completed item `slot` the quick-buy goal, or stop it being the goal.
func toggle_goal(slot: int) -> void:
	var goal := -1 if int(stats.get("goal", -1)) == slot else slot
	issue(SimBridge.CMD_GOAL, [goal], func(r: Variant) -> void:
		if not said_yes(r):
			if audio:
				audio.ui("error")
			if int(shop_items[slot][3]) != 1:
				hud.toast("%s has no parts    •    Only an upgrade can be the quick-buy goal" % shop_items[slot][0])
			else:
				hud.toast("You already own the %s" % shop_items[slot][0])
			return
		stats = bridge.hero_state(Defs.me)
		if audio:
			audio.ui("ui_click")
		hud.toast("Quick-buy: %s    •    Auto-buy %s" % [shop_items[goal][0], "on" if bool(stats.get("auto_buy", true)) else "off"] if goal >= 0 else "Quick-buy cleared")
	)

## Tab + left click on shop item `slot` (hud.gd): make it the quick-buy goal, or stop
## it being the goal, as the shop's Quick-buy button does (only an upgrade has parts).
func tab_goal(slot: int) -> void:
	if slot >= 0 and slot < shop_items.size():
		toggle_goal(slot)

func clear_goal() -> void:
	if int(stats.get("goal", -1)) >= 0:
		toggle_goal(int(stats["goal"]))

func toggle_auto_buy() -> void:
	var enabled := not bool(stats.get("auto_buy", true))
	issue(SimBridge.CMD_AUTO_BUY, [enabled], func(_r: Variant) -> void:
		stats = bridge.hero_state(Defs.me)
	)
	hud.toast("Auto-buy %s" % ("on" if enabled else "off"))
	if audio:
		audio.ui("ui_click")

func _drain_auto_purchases() -> void:
	var pack: PackedInt32Array = stats.get("backpack", PackedInt32Array())
	for k in bridge.take_auto_purchases():
		if k >= 0 and k < shop_items.size():
			var message := "Auto-buy: %s" % shop_items[k][0]
			# (a full bag: it went to the backpack, inactive until dragged into the bag)
			if _backpack_gained(_pack_seen, pack, k):
				message += "    •    " + IN_BACKPACK
			_auto_toasts.erase(message)
			_auto_toasts.append(message)
	_pack_seen = pack
	while _auto_toasts.size() > 8:
		_auto_toasts.pop_front()
	if hud != null and not _auto_toasts.is_empty() and hud._toast_t <= 0.0:
		hud.toast(_auto_toasts.pop_front())
		if audio:
			audio.ui("buy")

## N or right-click: buy the quick-buy goal's next part (T is the Lodestar Scroll, G the graphics quality).
func quick_buy() -> void:
	var next := int(stats.get("quick_next", -1))
	if next < 0:
		if audio:
			audio.ui("error")
		var waiting := int(stats.get("quick_waiting", -1))
		if waiting >= 0:
			hud.toast("%s is paid    •    C brings its parts together" % shop_items[waiting][0])
		else:
			hud.toast("No quick-buy goal    •    Pick an upgrade in the shop, then Quick-buy")
		return
	buy(next, int(stats.get("quick_forms", -1)), func() -> void:
		# the last part bought at the base shop: the goal itself (its recipe) right after
		stats = bridge.hero_state(Defs.me)
		var goal := int(stats.get("goal", -1))
		if goal >= 0 and int(stats.get("quick_next", -1)) == goal and int(stats.get("reach", 0)) & 1:
			buy(goal, -1, func() -> void: stats = bridge.hero_state(Defs.me))
	)

## C sends the courier out with the stash; Shift + C calls it home.
func courier(deliver: bool) -> void:
	if not deliver:
		issue(SimBridge.CMD_RECALL, [])
		if audio:
			audio.ui("ui_click")
		hud.toast("Courier returning")
	else:
		issue(SimBridge.CMD_DELIVER, [], func(r: Variant) -> void: _delivery(String(r) if r is String else ""))

## The sim's answer to C (send the courier with the stash): `result` names the outcome.
func _delivery(result: String) -> void:
	if result == "queued" or result == "already_queued":
		if audio:
			audio.ui("ui_click")
		if String(courier_state.get("errand", "")) == "dead":
			hud.toast("The courier was slain    •    It brings your stash when it is back in %d s" % ceili(float(courier_state.get("back_in", 0.0))))
		elif result == "already_queued":
			var pending: Dictionary = bridge.courier(Defs.me)
			hud.toast("Return-and-fetch queued for the new stash items" if bool(pending.get("refetch", false)) else "Courier delivery is already queued")
		else:
			hud.toast("Courier on its way with your stash")
	else:
		if audio:
			audio.ui("error")
		match result:
			"no_space":
				hud.toast("No room for the stash items    •    Sell or combine something first")
			"unavailable":
				hud.toast("The courier waits until you respawn")
			_:
				hud.toast("Your stash is empty")

## A click on the minimap at sim point `p`: shares the field's armed priority order.
## Right-click cancels any armed aim before issuing a move order; left-click confirms TP
## or attack-move, cancels non-minimap aims (spell/ward), or jumps the camera when idle.
## Middle and auxiliary mouse buttons are ignored so camera middle-drag never sends an order.
func minimap_click(p: Vector2, button: int) -> void:
	if button != MOUSE_BUTTON_LEFT and button != MOUSE_BUTTON_RIGHT:
		return
	if button == MOUSE_BUTTON_RIGHT:
		if is_armed():
			disarm()
		else:
			order_at(p, false)
		return
	if aim_tp:
		teleport(p)
	elif aim_item >= 0:
		# an armed item aims at the minimap point (a step goes as far as it reaches)
		var si := aim_item
		aim_item = -1
		aim_plan = {}
		use_slot_at(si, p)
	elif aim_ward or aim_slot >= 0:
		disarm()
	elif attack_armed:
		attack_armed = false
		order_at(p, true)
	else:
		rig.jump(p)

## The armed spell's preview: the plan a release at the cursor would follow (aim_at).
func _update_aim() -> void:
	if aim_tp and me_alive():
		# the cursor over the minimap aims there; anywhere else at the ground under it
		var tp := hud.minimap_under_mouse()
		if tp == Vector2.INF:
			tp = rig.sim_at(get_viewport().get_mouse_position())
		aim_plan = bridge.tp_plan(tp.x, tp.y)
		fx.aim(aim_plan, TP_COL if not bool(aim_plan["too_close"]) else Color(0.62, 0.62, 0.62))
		return
	aim_tp = false
	if aim_ward and me_alive():
		if hud != null and hud.mouse_over_ui():
			aim_plan = {}
			fx.aim({}, Color.WHITE)
			return
		var wp := rig.sim_at(get_viewport().get_mouse_position())
		aim_plan = bridge.ward_plan(wp.x, wp.y)
		var wv := units.view(Defs.me)
		fx.aim(aim_plan if bool(aim_plan.get("ready", false)) else {}, WARD_COL, wv.global_position if wv else Vector3.INF)
		return
	aim_ward = false
	if aim_item >= 0 and me_alive():
		_update_item_aim()
		return
	aim_item = -1
	if aim_slot < 0 or not me_alive():
		aim_slot = -1 if not me_alive() else aim_slot
		aim_plan = {}
		fx.aim({}, Color.WHITE)
		return
	if hud != null and hud.mouse_over_ui():
		aim_plan = {}
		fx.aim({}, Color.WHITE)
		return
	aim_plan = aim_at(aim_slot, get_viewport().get_mouse_position())
	var col: Color = Defs.SPELL_COLORS[hero][aim_slot] if hero < Defs.SPELL_COLORS.size() else Defs.GOLD
	var v := units.view(Defs.me)
	# Vitrael's glass wall (hero 12, slot 1) previews as the wall itself
	var wall := Fx.GLASS_WALL if hero == 12 and aim_slot == 1 else 0.0
	fx.aim(aim_plan, col, v.global_position if v else Vector3.INF, wall)

## The armed item's preview (aim_item): its reach round the hero, and where a click would
## send it: a step's landing (clamped to its reach), or the point it strikes nearest.
func _update_item_aim() -> void:
	var slots: PackedInt32Array = stats.get("slots", PackedInt32Array())
	var k: int = slots[aim_item] if aim_item < slots.size() else -1
	if k < 0 or item_reach(k) <= 0.0:
		disarm()
		fx.aim({}, Color.WHITE)
		return
	var at := hud.minimap_under_mouse() if hud else Vector2.INF
	if at == Vector2.INF:
		if hud != null and hud.mouse_over_ui():
			aim_plan = {}
			fx.aim({}, Color.WHITE)
			return
		at = rig.sim_at(get_viewport().get_mouse_position())
	var from := me_pos()
	var reach := item_reach(k)
	var dash := item_aim_kind(k) == "dash"
	var dest := from + (at - from).limit_length(reach) if dash else at
	aim_plan = {"aim": "dash" if dash else "point", "from": from, "dest": dest, "at": at,
		"radius": 0.0, "range": reach, "walk": false}
	var v := units.view(Defs.me)
	fx.aim(aim_plan, ITEM_AIM_COL, v.global_position if v else Vector3.INF)

func _update_cursor() -> void:
	var kind := "point"
	if aim_slot >= 0 or aim_ward or aim_tp or aim_item >= 0:
		kind = "aim"
	elif attack_armed:
		kind = "attack"
	elif units.hovered >= 0 and attackable(units.hovered):
		kind = "attack"
	elif units.hovered < 0 and not _cursor_ground_open():
		kind = "blocked"
	Cursors.use(kind)

## The ground under the mouse is open (units can stand there); true over the HUD.
func _cursor_ground_open() -> bool:
	if not input_enabled or hud.mouse_over_ui() or rig == null:
		return true
	var at := rig.sim_at(get_viewport().get_mouse_position())
	if at.x < 0.0 or at.y < 0.0 or at.x >= Defs.SIZE or at.y >= Defs.SIZE:
		return false
	return bridge.walkable(at.x, at.y)

# ------------------------------------------------------------------ cues

func _handle_cues(c: PackedFloat32Array) -> void:
	Perf.cues += c.size() / 8
	var n := c.size() / Defs.C_STRIDE
	var me_team := Defs.me_team
	var fell: Array = []   # teams that lost a tower this batch
	var has_chat_wheel := false
	for k in n:
		if int(c[k * Defs.C_STRIDE]) == Defs.Cue.CHAT_WHEEL:
			has_chat_wheel = true
			break
	for k in n:
		var b := k * Defs.C_STRIDE
		var t := int(c[b])
		var pos := Vector2(c[b + 2], c[b + 3])
		var a := int(c[b + 4])
		var x := int(c[b + 5])
		match t:
			Defs.Cue.ATTACK_RELEASE:
				var sv := units.view(a)
				if sv:
					sv.on_attack_release()
					if sv.anim and sv.state == "attack" and sv.anim.is_playing():
						var err := absf(sv.anim.current_animation_position - sv._release_time("attack"))
						sync_err_sum += err
						sync_err_n += 1
						sync_err_max = maxf(sync_err_max, err)
			Defs.Cue.ATTACK_HIT:
				_hit(a, x, pos)
			Defs.Cue.CRIT:
				var ctv := units.view(x)
				if ctv and not _hidden(x):
					var csv := units.view(a)
					fx.hit_spark(ctv.chest(), true, Color(1.0, 0.86, 0.35), true)
					ctv.on_hit(csv.global_position if csv else Vector3.INF)
			Defs.Cue.CAST_START:
				# the wind-up follows the sim's cast point (cast_phases); CAST releases it
				var v := units.view(a)
				if v:
					v.cast_begin()
			Defs.Cue.CAST:
				var v := units.view(a)
				if v:
					if v.state == "cast" and v.anim and v.anim.is_playing():
						var err := absf(v.anim.current_animation_position - v._release_time("cast"))
						cast_err_sum += err
						cast_err_n += 1
						cast_err_max = maxf(cast_err_max, err)
					v.cast_release()
			Defs.Cue.BOUNTY:
				if a == Defs.me:
					overlay.popup("+%d" % x, world.at(pos.x, pos.y, 2.6), Defs.GOLD)
			Defs.Cue.TARGET_LOST:
				if a == Defs.me:
					fx.click_marker(world.at(pos.x, pos.y), false)
					hud.toast("Target lost    •    Moving to the last visible destination")
			Defs.Cue.DENY:
				# the bridge drops denies the player's team didn't see; keep the marker
				# off cells in the fog all the same (fog of war)
				var dt_team := _team_of(a)
				if dt_team == me_team or _sees(pos):
					overlay.popup("!", world.at(pos.x, pos.y, 2.4), Defs.TEAM[dt_team].lightened(0.2), 1.4)
			Defs.Cue.LEVEL_UP:
				var v := units.view(a)
				if v and not _hidden(a):
					fx.level_up(v)
				if a == Defs.me:
					hud.toast("Level %d reached" % int(stats["level"]))
			Defs.Cue.FIRST_BLOOD:
				hud.banner("First Blood", _hero_name(a), _team_of(a))
			Defs.Cue.MULTI_KILL:
				var names := ["", "", "Double Kill", "Triple Kill", "Massacre", "Annihilation"]
				hud.banner(names[clampi(x, 2, 5)], _hero_name(a), _team_of(a))
			Defs.Cue.STREAK:
				# the banner names match the announcer's lines (vo_streak3 .. vo_streak9)
				if x >= 3:
					hud.banner(STREAK_NAMES[mini(x, 9) - 3], "%s · %d kills in a row" % [_hero_name(a), x], _team_of(a))
			Defs.Cue.TOWER_FALL:
				hud.banner("Tower Destroyed", "%s lost a tower" % Defs.TEAM_NAME[a], 1 - a)
				fell.append(a)
			Defs.Cue.TOWER_UNDER_ATTACK:
				if a == me_team:
					hud.alert("Your tower is under attack", pos)
			Defs.Cue.FORTIFY:
				# a team's Fortify (a = team; audio.react plays the chime): its towers, core
				# and lane creeps wear the golden dome while U_CC has CC_FORTIFIED
				var fteam := clampi(a, 0, 1)
				var secs := float(fortify_st.get("duration", 5.0))
				if fteam == me_team:
					hud.toast("Your structures are Fortified    •    %d s" % roundi(secs))
				else:
					hud.toast("%s Fortified their structures    •    %d s" % [Defs.TEAM_NAME[fteam], roundi(secs)])
			Defs.Cue.ITEM_USE:
				# the Blink Dagger: cyan-gold warp rings where the hero left (the cue's spot) and
				# where it landed, read from the sim now (the player's own blink lands before the
				# next tick refreshes `cur`); a landing in the fog shows nothing there
				if x == blink_active() and fx != null and world != null and a >= 0 and not _hidden(a):
					var now := bridge.units()
					var ab := a * Defs.U_STRIDE
					var arr := pos
					if ab + Defs.U_Y < now.size() and int(now[ab + Defs.U_FLAGS]) & Defs.F_HIDDEN == 0:
						arr = Vector2(now[ab + Defs.U_X], now[ab + Defs.U_Y])
					fx.blink_warp(world.at(pos.x, pos.y), world.at(arr.x, arr.y))
			Defs.Cue.DEATH:
				# news: an enemy hero fell in the fog (kill feed only, no shake)
				if a < 10 and c[b + Defs.C_NEWS] == 0.0:
					rig.shake_at(world.at(pos.x, pos.y), 0.15 if a != Defs.me else 0.3)
					if a == Defs.me:
						hud.on_player_death(bridge.recent_hits())
						disarm()
			Defs.Cue.LEARN:
				if a == Defs.me:
					hud.flash_slot(x)
			Defs.Cue.RESPAWN:
				if a == Defs.me:
					rig.follow = true
			# Impacts shake once through their spawned effect, never the cue as well.
			Defs.Cue.SHRINE_RISE:
				hud.alert("The Gloamwell rises in the %s river" % ("north" if x % 2 == 0 else "south"), pos)
			Defs.Cue.MISS:
				if not _hidden(x):
					var tv := units.view(x)
					var at := tv.head() + Vector3(0, 0.3, 0) if tv and tv.alive else world.at(pos.x, pos.y, 2.4)
					var label := "miss"
					if a == Defs.me:
						label = "Evaded" if int(c[b + 6]) == 1 else "Uphill miss"
					overlay.popup(label, at, Color(0.92, 0.9, 0.86), 1.05 if a == Defs.me or x == Defs.me else 0.85)
			Defs.Cue.PLANT:
				if a == Defs.me:
					var wi := bridge.ward_info()
					hud.toast("Watchlight planted    •    It sees %d around for %d min" % [int(wi["sight"]), int(float(wi["life"]) / 60.0)])
			Defs.Cue.SHRINE_CLAIM:
				var claimed := clampi(x, 0, 1)
				hud.banner("Gloamwell Claimed", "%s carries its Favor" % Defs.TEAM_NAME[claimed], claimed)
			Defs.Cue.NEUTRAL_SKILL:
				# 0 a Stone Warden's slam, 1 a Shaman's mend (their cast clips), 2 Tharvok's
				# shockwave, 3 his bash (his slam)
				var nv := units.view(a)
				if nv != null:
					nv.skill(["cast", "cast", "shockwave", "slam"][clampi(x, 0, 3)], x == 0 or x == 2)
			Defs.Cue.BOSS_SLAIN:
				var slayers := clampi(x, 0, 1)
				hud.banner("The Undertide Falls", "%s slew Tharvok" % Defs.TEAM_NAME[slayers], slayers)
			Defs.Cue.PICKUP:
				if _team_of(a) == me_team:
					var item: String = Defs.DROP_NAMES[clampi(x, 0, 1)]
					hud.toast("%s took the %s" % [_hero_name(a), item] if a != Defs.me else "You took the %s" % item)
			Defs.Cue.EMBER_SAVE:
				hud.banner("The Tide Ember Burns", "%s will rise where they fell" % _hero_name(a), _team_of(a))
				if a == Defs.me:
					# down until the Ember revives: no spell, ward, teleport or attack stays armed
					disarm()
			Defs.Cue.EMBER_REVIVE:
				var v := units.view(a)
				if v and not _hidden(a):
					fx.level_up(v)
				if a == Defs.me:
					rig.follow = true
			Defs.Cue.EMBER_FADE:
				if a == Defs.me:
					hud.toast("Your Tide Ember faded unused")
			Defs.Cue.PEARL_USE:
				if a == Defs.me:
					hud.toast("Deep Pearl: healing to full (a blow breaks it)")
			Defs.Cue.PEARL_BREAK:
				if a == Defs.me:
					hud.toast("A blow broke the Deep Pearl's heal")
			Defs.Cue.TELEPORT_START:
				if a != Defs.me and _team_of(a) != me_team:
					hud.toast("%s is teleporting in" % _hero_name(a))
			Defs.Cue.TELEPORT:
				var tv := units.view(a)
				if tv and not _hidden(a):
					fx.warp_rings(tv.global_position, tv.global_position, Defs.TEAM[tv.team])
					fx.level_up(tv)
			Defs.Cue.TELEPORT_CANCEL:
				if a == Defs.me:
					hud.toast("Teleport broken    •    The scroll is kept")
			Defs.Cue.PING:
				hud.team_ping(pos, x, a, _hero_name(a), bridge.ping_target(pos.x, pos.y, x, a), has_chat_wheel)
			Defs.Cue.CHAT_WHEEL:
				hud.team_chat(x, a, _hero_name(a))
				if audio:
					audio.chat_wheel(x)
	if audio:
		var ta := Perf.start()
		audio.react(c, cur)
		audio.counterplay(counter, cur)
		Perf.add_since("cues/audio", ta)
		var wave := bridge.wave()
		if _wave_seen == 0 and wave > 0:
			audio.wave_started()
		_wave_seen = wave
	# after the tower's own banner and announcer line
	for team in fell:
		_core_check(team)

## The Gloamwell in the world: a glowing ring on the ground the size of its claim
## circle and a pale pillar of light while it stands, a faint ring in the seconds
## before it rises. The ring takes on the colour of the side whose claim is building.
func _make_shrine_mark() -> Node3D:
	var mark := Node3D.new()
	mark.name = "Gloamwell"
	var mat := StandardMaterial3D.new()
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	mat.cull_mode = BaseMaterial3D.CULL_DISABLED
	mat.albedo_color = SHRINE_COL
	_shrine_mat = mat
	var r := float(shrine.get("radius", 260.0)) * Defs.S
	var ring := MeshInstance3D.new()
	var tm := TorusMesh.new()
	tm.inner_radius = r - 0.18
	tm.outer_radius = r + 0.18
	tm.rings = 48
	tm.ring_segments = 6
	ring.mesh = tm
	ring.material_override = mat
	ring.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	ring.position.y = 0.6
	mark.add_child(ring)
	var pillar := MeshInstance3D.new()
	pillar.name = "Pillar"
	var cm := CylinderMesh.new()
	cm.top_radius = 0.35
	cm.bottom_radius = 0.7
	cm.height = 6.0
	cm.cap_top = false
	cm.cap_bottom = false
	cm.radial_segments = 16
	pillar.mesh = cm
	pillar.material_override = mat
	pillar.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	pillar.position.y = 3.0
	mark.add_child(pillar)
	mark.visible = false
	return mark

## The pool of teleport landing markers: a ring on the ground and a pale beam each, in
## two shared team materials (unshaded, additive), hidden until a teleport shows.
func _make_tp_marks() -> void:
	for team in 2:
		var mat := StandardMaterial3D.new()
		mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		mat.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
		mat.cull_mode = BaseMaterial3D.CULL_DISABLED
		mat.albedo_color = Color(Defs.TEAM[team].lightened(0.35), 0.6)
		_tp_mats.append(mat)
	var r := 95.0 * Defs.S
	for k in 10:
		var mark := Node3D.new()
		mark.name = "Teleport%d" % k
		var ring := MeshInstance3D.new()
		ring.name = "Ring"
		var tm := TorusMesh.new()
		tm.inner_radius = r - 0.14
		tm.outer_radius = r + 0.14
		tm.rings = 40
		tm.ring_segments = 6
		ring.mesh = tm
		ring.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		ring.position.y = 0.5
		mark.add_child(ring)
		var beam := MeshInstance3D.new()
		beam.name = "Beam"
		var cm := CylinderMesh.new()
		cm.top_radius = 0.2
		cm.bottom_radius = 0.55
		cm.height = 7.0
		cm.cap_top = false
		cm.cap_bottom = false
		cm.radial_segments = 12
		beam.mesh = cm
		beam.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		beam.position.y = 3.5
		mark.add_child(beam)
		for m: MeshInstance3D in [ring, beam]:
			m.material_override = _tp_mats[k % 2]
		var fill := Fx.decal("fill_disc", Vector2(r * 2.0, r * 2.0), Color(Defs.TEAM[k % 2].lightened(0.3), 0.55))
		fill.name = "Fill"
		mark.add_child(fill)
		var rune := Fx.decal("rune_ring", Vector2(r * 2.3, r * 2.3), Color(Defs.TEAM[k % 2].lightened(0.4), 0.85))
		rune.name = "Rune"
		mark.add_child(rune)
		mark.visible = false
		add_child(mark)
		_tp_marks.append(mark)

## Show a marker at each teleport Dawn sees (its own heroes' always, an enemy's where it
## has vision of the landing): the ring tightens, the inner fill disc grows and outer
## rune ticks rotate as the channel runs out.
func _update_tp_marks() -> void:
	teleports = bridge.teleports() if finale_t < 0.0 else PackedFloat32Array()
	if _tp_marks.is_empty():
		return
	var tps := teleports
	var n := mini(tps.size() / 5, _tp_marks.size())
	var now_s := Time.get_ticks_msec() * 0.001
	var pulse := 0.75 + 0.25 * sin(now_s * 8.0)
	var base_d := 95.0 * Defs.S * 2.0
	for team in 2:
		_tp_mats[team].albedo_color = Color(Defs.TEAM[team].lightened(0.35), 0.7 * pulse)
	for k in _tp_marks.size():
		var mark := _tp_marks[k]
		if k >= n:
			mark.visible = false
			continue
		var b := k * 5
		var team := clampi(int(tps[b + 1]), 0, 1)
		var left := clampf(tps[b + 4] / maxf(tp_channel, 0.1), 0.0, 1.0)
		var prog := 1.0 - left
		mark.visible = true
		mark.global_position = world.at(tps[b + 2], tps[b + 3])
		var ring := mark.get_node("Ring") as MeshInstance3D
		ring.material_override = _tp_mats[team]
		ring.scale = Vector3.ONE * (1.0 + 0.6 * left)
		var beam := mark.get_node("Beam") as MeshInstance3D
		beam.material_override = _tp_mats[team]
		beam.scale = Vector3(1.0, 0.35 + 0.65 * prog, 1.0)
		beam.position.y = 3.5 * beam.scale.y
		var fill := mark.get_node("Fill") as Decal
		var fd := base_d * lerpf(0.12, 1.05, prog)
		fill.size = Vector3(fd, 4.0, fd)
		fill.modulate = Color(Defs.TEAM[team].lightened(0.25), 0.25 + 0.65 * prog)
		var rune := mark.get_node("Rune") as Decal
		rune.rotation.y = now_s * 1.8 + float(k)
		rune.modulate = Color(Defs.TEAM[team].lightened(0.4), (0.65 + 0.35 * prog) * pulse)

## The pool of ping markers: a ring on the ground and a short beam each, unshaded and
## additive, one material per marker (its call's colour, fading with its age).
func _make_ping_marks() -> void:
	var r := 70.0 * Defs.S
	for k in 6:
		var mat := StandardMaterial3D.new()
		mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		mat.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
		mat.cull_mode = BaseMaterial3D.CULL_DISABLED
		mat.albedo_color = Color(Defs.PING_C[0], 0.6)
		_ping_mats.append(mat)
		var mark := Node3D.new()
		mark.name = "Ping%d" % k
		var ring := MeshInstance3D.new()
		ring.name = "Ring"
		var tm := TorusMesh.new()
		tm.inner_radius = r - 0.12
		tm.outer_radius = r + 0.12
		tm.rings = 40
		tm.ring_segments = 6
		ring.mesh = tm
		ring.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		ring.position.y = 0.45
		mark.add_child(ring)
		var beam := MeshInstance3D.new()
		beam.name = "Beam"
		var cm := CylinderMesh.new()
		cm.top_radius = 0.05
		cm.bottom_radius = 0.3
		cm.height = 5.0
		cm.cap_top = false
		cm.cap_bottom = false
		cm.radial_segments = 10
		beam.mesh = cm
		beam.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		beam.position.y = 2.5
		mark.add_child(beam)
		for m: MeshInstance3D in [ring, beam]:
			m.material_override = mat
		mark.visible = false
		add_child(mark)
		_ping_marks.append(mark)

## Show a marker at each of Dawn's pings (the newest when there are more than the pool):
## the ring widens three times over the ping's life and the beam sinks as it fades.
func _update_ping_marks() -> void:
	if _ping_marks.is_empty():
		return
	var total := pings.size() / 5 if finale_t < 0.0 else 0
	var n := mini(total, _ping_marks.size())
	for k in _ping_marks.size():
		var mark := _ping_marks[k]
		if k >= n:
			mark.visible = false
			continue
		var b := (total - n + k) * 5
		var life := clampf((pings[b + 3] + acc) / maxf(ping_life, 0.1), 0.0, 1.0)
		var wave := fmod(life * 3.0, 1.0)
		mark.visible = true
		mark.global_position = world.at(pings[b], pings[b + 1])
		_ping_mats[k].albedo_color = Color(Defs.PING_C[clampi(int(pings[b + 2]), 0, 3)], 0.9 * (1.0 - life) * (0.45 + 0.55 * (1.0 - wave)))
		var ring := mark.get_node("Ring") as MeshInstance3D
		ring.scale = Vector3.ONE * (0.5 + 1.5 * wave)
		var beam := mark.get_node("Beam") as MeshInstance3D
		beam.scale = Vector3(1.0, 1.0 - 0.7 * life, 1.0)
		beam.position.y = 2.5 * beam.scale.y

func _update_shrine() -> void:
	shrine = bridge.shrine()
	if _shrine_mark == null:
		return
	var active: bool = shrine["active"]
	_shrine_mark.visible = active or float(shrine["next"]) < SHRINE_WARN
	if not _shrine_mark.visible:
		return
	_shrine_mark.global_position = world.at(shrine["x"], shrine["y"])
	(_shrine_mark.get_node("Pillar") as Node3D).visible = active
	var need := maxf(float(shrine["claim_time"]), 0.1)
	var mine := clampf(float(shrine["claim"]) / need, 0.0, 1.0)
	var theirs := clampf(float(shrine["enemy_claim"]) / need, 0.0, 1.0)
	var col := SHRINE_COL
	if mine > theirs:
		col = col.lerp(Defs.TEAM[Defs.me_team], mine)
	elif theirs > 0.0:
		col = col.lerp(Defs.TEAM[1 - Defs.me_team], theirs)
	var pulse := 0.75 + 0.25 * sin(Time.get_ticks_msec() * 0.004)
	col.a = (0.8 if active else 0.3) * pulse
	_shrine_mat.albedo_color = col

func _hit(src: int, tgt: int, pos: Vector2) -> void:
	var tv := units.view(tgt)
	if tv == null:
		return
	var sb := src * Defs.U_STRIDE
	if sb >= cur.size():
		return
	var kind := int(cur[sb + Defs.U_KIND])
	var melee := cur[sb + Defs.U_RANGE] <= 250.0 and kind != Defs.K_TOWER and kind != Defs.K_CORE
	var col := Color(-1, 0, 0)
	if kind == Defs.K_TOWER or kind == Defs.K_CORE:
		col = Defs.TEAM[int(cur[sb + Defs.U_TEAM])].lightened(0.3)
	elif kind == Defs.K_HERO:
		col = Defs.ACCENT[int(cur[sb + Defs.U_HERO]) % Defs.ACCENT.size()].lightened(0.35)
	var at := tv.chest()
	var sv := units.view(src)
	if sv and melee:
		# nudge the spark towards the attacker so it reads on the near side of the body
		at += (sv.global_position - tv.global_position).normalized() * 0.35
	fx.hit_spark(at, melee, col)
	tv.on_hit(sv.global_position if sv else Vector3.INF)
	if tgt == Defs.me or src == Defs.me:
		overlay.flash_bar(tgt)

func _handle_spawned(s: PackedFloat32Array) -> void:
	var n := s.size() / Defs.E_STRIDE
	for k in n:
		var b := k * Defs.E_STRIDE
		var t0 := Perf.start()
		fx.spell(int(s[b]), int(s[b + 1]), Vector2(s[b + 2], s[b + 3]), Vector2(s[b + 4], s[b + 5]),
			s[b + 6], s[b + 8], int(s[b + 9]), int(s[b + 10]), s[b + 12] != 0.0)
		Perf.add_since("cues/spell%d" % int(s[b]), t0)

## Row of team `team`'s core in `cur`, or -1.
func core_row(team: int) -> int:
	for i in range(10, cur.size() / Defs.U_STRIDE):
		var b := i * Defs.U_STRIDE
		if int(cur[b + Defs.U_KIND]) == Defs.K_CORE and int(cur[b + Defs.U_TEAM]) == team:
			return i
	return -1

## Team `team` lost a tower: if that left its core attackable (in the sim), say so once,
## with a banner and the announcer.
func _core_check(team: int) -> void:
	if team < 0 or team > 1 or core_open[team]:
		return
	var core := core_row(team)
	if core < 0:
		return
	var info: Dictionary = bridge.unit_info(core)
	if bool(info.get("invulnerable", true)) or float(info.get("hp", 0.0)) <= 0.0:
		return
	core_open[team] = true
	var mine := team == Defs.me_team
	var sub := "Your base lost its base tower in a lane: defend the core" if mine \
		else "%s lost a base tower in a lane: their core can be attacked" % Defs.TEAM_NAME[team]
	hud.banner("Core Exposed", sub, 1 - team)
	if audio:
		audio.announce("vo_core_ours" if mine else "vo_core_theirs")

## Fog of war for presentation: the player's team sees sim point `p` now.
func _sees(p: Vector2) -> bool:
	var n := bridge.vision_size()
	var cell := bridge.vision_cell()
	if _vision_t != bridge.time() or _vision.is_empty():
		_vision = bridge.vision_grid()
		_vision_t = bridge.time()
	var i := clampi(int(p.x / cell), 0, n - 1)
	var j := clampi(int(p.y / cell), 0, n - 1)
	return _vision[j * n + i] != 0

## Unit `i` is hidden from the player (an enemy in the fog or invisible).
func _hidden(i: int) -> bool:
	var b := i * Defs.U_STRIDE
	return b < cur.size() and int(cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0

func _hero_name(i: int) -> String:
	if i < 0 or i >= 10:
		return ""
	return Defs.HEROES[int(cur[i * Defs.U_STRIDE + Defs.U_HERO]) % Defs.HEROES.size()]

func _team_of(i: int) -> int:
	if i < 0 or i * Defs.U_STRIDE >= cur.size():
		return 0
	return int(cur[i * Defs.U_STRIDE + Defs.U_TEAM])

## The Blink Dagger's index in SimBridge.active_items() (its ITEM_USE cue's b), -1 if none.
var _blink_active := -2

func blink_active() -> int:
	if _blink_active == -2:
		_blink_active = SimBridge.active_items().find(blink_item())
	return _blink_active
