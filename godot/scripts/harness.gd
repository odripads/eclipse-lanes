class_name Harness
extends Node
## Scripted runs for tools/shoot.sh: screenshots of key moments of an autopilot match,
## a frame-rate measurement in the midlane fight, and a headless smoke match that plays
## to a winner through the full client (cues, views, VFX, HUD) to catch script errors.

var main: Node
var args := {}
var dir := ""

func run(m: Node, a: Dictionary) -> void:
	main = m
	args = a
	var code := 0
	if a.has("smoke"):
		code = await _smoke()
	elif a.has("fps"):
		await _fps()
	else:
		dir = String(a["shoot"])
		DirAccess.make_dir_recursive_absolute(dir)
		await _shoot()
	get_tree().quit(code)

# ------------------------------------------------------------------ helpers

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func _wait(seconds: float) -> void:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < seconds * 1000.0:
		await get_tree().process_frame

## Advance the sim instantly (no drawing); views catch up on the next frame.
func _advance(b: Battle, ticks: int) -> void:
	for i in ticks:
		if b.bridge.winner() >= 0:
			break
		b.bridge.tick()
	b.bridge.take_cues()
	b.bridge.take_spawned()
	b.cur = b.bridge.units()
	b.prev = b.cur
	b.acc = 0.0

func _until(b: Battle, cond: Callable, max_t: float, step := 10) -> bool:
	while b.bridge.time() < max_t and b.bridge.winner() < 0:
		_advance(b, step)
		if cond.call(b):
			return true
	return false

func _pos(b: Battle, i: int) -> Vector2:
	var o := i * Defs.U_STRIDE
	return Vector2(b.cur[o + Defs.U_X], b.cur[o + Defs.U_Y])

func _alive(b: Battle, i: int) -> bool:
	return b.cur[i * Defs.U_STRIDE + Defs.U_HP] > 0.0

## Centre of the busiest clash: the unit with the most allies and enemies close by.
func _hotspot(b: Battle, radius := 800.0) -> Vector2:
	var n := b.cur.size() / Defs.U_STRIDE
	var best := -1.0
	var at := b.me_pos()
	for i in n:
		var o := i * Defs.U_STRIDE
		if not _alive(b, i) or int(b.cur[o + Defs.U_KIND]) >= Defs.K_TOWER:
			continue
		var p := _pos(b, i)
		var team := int(b.cur[o + Defs.U_TEAM])
		var allies := 0.0
		var enemies := 0.0
		var sum := Vector2.ZERO
		var cnt := 0
		for j in n:
			var q := j * Defs.U_STRIDE
			if not _alive(b, j) or int(b.cur[q + Defs.U_KIND]) >= Defs.K_TOWER:
				continue
			var pj := _pos(b, j)
			if pj.distance_to(p) > radius:
				continue
			var w := 3.0 if j < 10 else 1.0
			if int(b.cur[q + Defs.U_TEAM]) == team:
				allies += w
			else:
				enemies += w
			sum += pj
			cnt += 1
		var score := minf(allies, enemies) * 2.0 + allies + enemies
		if score > best:
			best = score
			at = sum / maxf(cnt, 1)
	return at

var fight_size := 6

func _heroes_fighting(b: Battle) -> Array:
	# hero indexes in a clash with at least two heroes per side within 1300 units and
	# `fight_size` heroes in all
	for i in 10:
		if not _alive(b, i):
			continue
		var p := _pos(b, i)
		var group := [i]
		var sides := [0, 0]
		sides[int(b.cur[i * Defs.U_STRIDE + Defs.U_TEAM])] += 1
		for j in 10:
			if j == i or not _alive(b, j):
				continue
			if _pos(b, j).distance_to(p) < 1300.0:
				group.append(j)
				sides[int(b.cur[j * Defs.U_STRIDE + Defs.U_TEAM])] += 1
		if sides[0] >= 2 and sides[1] >= 2 and group.size() >= fight_size:
			return group
	return []

func _tower_on_hero(b: Battle) -> int:
	var n := b.cur.size() / Defs.U_STRIDE
	for i in range(10, n):
		var o := i * Defs.U_STRIDE
		if int(b.cur[o + Defs.U_KIND]) != Defs.K_TOWER or not _alive(b, i):
			continue
		var t := int(b.cur[o + Defs.U_TGT])
		if t >= 0 and t < 10 and b.cur[o + Defs.U_PHASE] >= 0.0:
			return i
	return -1

func _look(b: Battle, p: Vector2, zoom := 1.0) -> void:
	b.rig.zoom = zoom
	b.rig.zoom_goal = zoom
	b.rig.jump(p)

func _snap(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img := get_viewport().get_texture().get_image()
	var path := dir.path_join(name + ".png")
	img.save_png(path)
	print("shot ", path, " ", img.get_width(), "x", img.get_height())

func _new(hero: int, seed: int) -> Battle:
	var b: Battle = main.start_battle(hero, false, seed)
	b.bridge.set_autopilot(true)
	b.input_enabled = false
	return b

# ------------------------------------------------------------------ screenshots

func _shoot() -> void:
	# champion select
	var menu := Menu.new()
	main.add_child(menu)
	menu.setup(main.world, main.audio)
	menu._select(int(args.get("hero", "1")))
	await _wait(1.2)
	await _snap("00_menu")
	menu.queue_free()
	await _frames(2)

	var b := _new(int(args.get("hero", "0")), int(args.get("seed", "7")))
	# base at the start: the Dawn plateau, fountain and core
	_advance(b, 30 * 24)
	_look(b, SimBridge.fountain(0).lerp(Vector2(2400, 2400), 0.18), 1.3)
	await _wait(1.5)
	await _snap("01_base")
	# first lane clash, ~1:10
	_advance(b, maxi(0, int((64.0 - b.bridge.time()) * 30.0)))
	b.rig.follow = false
	for k in 6:
		_look(b, _hotspot(b), 1.0)
		await _wait(1.0)
	await _snap("02_lane_clash")
	b.rig.zoom_goal = 0.8
	_look(b, _hotspot(b, 500.0), 0.8)
	await _wait(1.2)
	await _snap("03_lane_closeup")
	# HUD: shop and scoreboard
	b.toggle_shop()
	await _wait(0.4)
	await _snap("04_shop")
	b.toggle_shop()
	b.scoreboard = true
	await _wait(0.3)
	await _snap("05_scoreboard")
	b.scoreboard = false
	# tower dive
	if _until(b, func(bb): return _tower_on_hero(bb) >= 0, 900.0, 6):
		var t := _tower_on_hero(b)
		var tgt := int(b.cur[t * Defs.U_STRIDE + Defs.U_TGT])
		_look(b, _pos(b, t).lerp(_pos(b, tgt), 0.5), 1.05)
		await _wait(0.9)
		await _snap("06_tower_dive")
	# teamfight: hold out for six heroes, settle for four late in the game
	fight_size = 6
	var found := _until(b, func(bb): return not _heroes_fighting(bb).is_empty(), 1100.0, 10)
	if not found:
		fight_size = 4
		found = _until(b, func(bb): return not _heroes_fighting(bb).is_empty(), 1500.0, 10)
	if found:
		var g := _heroes_fighting(b)
		var c := Vector2.ZERO
		for i in g:
			c += _pos(b, i)
		_look(b, c / g.size(), 1.15)
		for k in 4:
			await _wait(0.5)
			var g2 := _heroes_fighting(b)
			if not g2.is_empty():
				c = Vector2.ZERO
				for i in g2:
					c += _pos(b, i)
				_look(b, c / g2.size(), 1.15)
		await _snap("07_teamfight")
	# assault on a base: a core under attack
	var core_hit := func(bb: Battle) -> bool:
		var n := bb.cur.size() / Defs.U_STRIDE
		for i in range(10, n):
			var o := i * Defs.U_STRIDE
			if int(bb.cur[o + Defs.U_KIND]) == Defs.K_CORE and bb.cur[o + Defs.U_HP] < bb.cur[o + Defs.U_MHP] * 0.9 and bb.cur[o + Defs.U_HP] > 0.0:
				return true
		return false
	if _until(b, core_hit, 3000.0, 30):
		var n := b.cur.size() / Defs.U_STRIDE
		for i in range(10, n):
			var o := i * Defs.U_STRIDE
			if int(b.cur[o + Defs.U_KIND]) == Defs.K_CORE and b.cur[o + Defs.U_HP] < b.cur[o + Defs.U_MHP] * 0.9:
				_look(b, _pos(b, i).lerp(_hotspot(b), 0.4), 1.25)
				break
		await _wait(1.5)
		await _snap("08_base_assault")
	_until(b, func(bb): return bb.bridge.winner() >= 0, 4000.0, 60)
	b.cur = b.bridge.units()
	await _wait(2.0)
	await _snap("09_end")
	print("shoot done: winner=", b.bridge.winner(), " time=", Defs.clock(b.bridge.time()))

# ------------------------------------------------------------------ fps

func _measure(seconds: float) -> Dictionary:
	var deltas: Array[float] = []
	var last := Time.get_ticks_usec()
	var end := Time.get_ticks_msec() + int(seconds * 1000.0)
	while Time.get_ticks_msec() < end:
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		deltas.append((now - last) / 1000.0)
		last = now
	deltas.sort()
	var vp_rid := get_viewport().get_viewport_rid()
	print("  process %.2f ms  gpu %.2f ms  render-cpu %.2f ms  draws %d  prims %dk  objects %d" % [
		Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0,
		RenderingServer.viewport_get_measured_render_time_gpu(vp_rid),
		RenderingServer.viewport_get_measured_render_time_cpu(vp_rid),
		Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME),
		Performance.get_monitor(Performance.RENDER_TOTAL_PRIMITIVES_IN_FRAME) / 1000,
		Performance.get_monitor(Performance.RENDER_TOTAL_OBJECTS_IN_FRAME)])
	var sum := 0.0
	for d in deltas:
		sum += d
	var avg := sum / deltas.size()
	var p99: float = deltas[int(deltas.size() * 0.99) - 1]
	return {"fps": 1000.0 / avg, "ms": avg, "low1": 1000.0 / p99, "frames": deltas.size()}

func _fps() -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	RenderingServer.viewport_set_measure_render_time(get_viewport().get_viewport_rid(), true)
	var b := _new(0, int(args.get("seed", "7")))
	_advance(b, 30 * 62)
	b.rig.follow = false
	_look(b, _hotspot(b), 1.0)
	await _wait(2.0)
	var size := get_viewport().get_texture().get_size()
	if args.has("ablate"):
		await _ablate(b)
		return
	var lane := await _measure(float(args.get("seconds", "10")))
	print("FPS midlane %dx%d: avg %.1f fps (%.2f ms), 1%% low %.1f fps, %d frames" % [size.x, size.y, lane["fps"], lane["ms"], lane["low1"], lane["frames"]])
	print("CPU script: battle %.2f ms, bars %.2f ms, hud %.2f ms" % [b.cpu_ms, b.overlay.cpu_ms, b.hud.cpu_ms])
	print("SYNC attack release: mean %.3f s, max %.3f s over %d releases" % [b.sync_err_sum / maxf(b.sync_err_n, 1), b.sync_err_max, b.sync_err_n])
	if _until(b, func(bb): return not _heroes_fighting(bb).is_empty(), 1500.0, 10):
		var g := _heroes_fighting(b)
		var c := Vector2.ZERO
		for i in g:
			c += _pos(b, i)
		_look(b, c / g.size(), 1.15)
		await _wait(1.0)
		var tf := await _measure(6.0)
		print("FPS teamfight %dx%d: avg %.1f fps (%.2f ms), 1%% low %.1f fps" % [size.x, size.y, tf["fps"], tf["ms"], tf["low1"]])
		print("CPU script: battle %.2f ms, bars %.2f ms, hud %.2f ms" % [b.cpu_ms, b.overlay.cpu_ms, b.hud.cpu_ms])

## Switch features off one at a time and report the GPU time each saves.
func _ablate(b: Battle) -> void:
	var w: World = main.world
	var e: Environment = w.env.environment
	var vp_rid := get_viewport().get_viewport_rid()
	var gpu := func() -> float:
		await _wait(1.5)
		var acc := 0.0
		for k in 20:
			await get_tree().process_frame
			acc += RenderingServer.viewport_get_measured_render_time_gpu(vp_rid)
		return acc / 20.0
	print("ABLATE base gpu %.2f ms" % await gpu.call())
	var groups := {}
	for c in w.get_children():
		if c is MultiMeshInstance3D:
			var mesh_name := str((c as MultiMeshInstance3D).multimesh.mesh.get_rid())
			var key := "mm_%d_tris" % (c as MultiMeshInstance3D).multimesh.mesh.get_faces().size()
			if not groups.has(key):
				groups[key] = []
			groups[key].append(c)
	var steps := [
		["sun shadows", func(on): w.sun.shadow_enabled = on],
		["ssao", func(on): e.ssao_enabled = on],
		["glow", func(on): e.glow_enabled = on],
		["fog", func(on): e.fog_enabled = on],
		["msaa", func(on): get_viewport().msaa_3d = Viewport.MSAA_2X if on else Viewport.MSAA_DISABLED],
		["water", func(on): w.water.visible = on],
		["terrain", func(on): w.terrain.visible = on],
		["terrain shadow casting", func(on): w.terrain.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if on else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF],
		["terrain shader (plain mat)", func(on): w.terrain.material_override = w.terrain_mat if on else StandardMaterial3D.new()],
		["units", func(on): b.units.visible = on],
	]
	for key in groups:
		var list: Array = groups[key]
		steps.append([key + " x%d chunks" % list.size(), func(on): for c in list: c.visible = on])
	for st in steps:
		st[1].call(false)
		var t: float = await gpu.call()
		st[1].call(true)
		print("ABLATE without %-28s gpu %.2f ms" % [st[0], t])

# ------------------------------------------------------------------ smoke

func _smoke() -> int:
	var t0 := Time.get_ticks_msec()
	var b: Battle = main.start_battle(int(args.get("hero", "0")), false, int(args.get("seed", "11")))
	b.bridge.set_autopilot(true)
	b.fixed_step = 0.5
	b.max_steps = 20
	var frames := 0
	var vp := get_viewport().get_visible_rect().size
	while b.bridge.winner() < 0 and b.bridge.time() < 2700.0:
		await get_tree().process_frame
		frames += 1
		# poke every player-facing path the way a person would
		match frames % 40:
			3:
				for s in 4:
					b.learn(s)
			7:
				b.toggle_shop()
				b.buy(frames / 40 % 6)
			9:
				b.toggle_shop()
			13:
				b.command(vp * 0.5 + Vector2(120, -40), false)
			17:
				b.begin_aim(frames / 40 % 4)
			19:
				b.cast(frames / 40 % 4, vp * 0.5)
			23:
				b.scoreboard = true
			25:
				b.scoreboard = false
			29:
				b.set_paused(true)
			30:
				b.set_paused(false)
			33:
				b.minimap_click(Vector2(2400, 2400), MOUSE_BUTTON_LEFT)
				b.rig.follow = true
	await _frames(3)
	var w := b.bridge.winner()
	print("SMOKE %s winner=%d time=%s score=%s frames=%d views=%d wall=%.1fs" % [
		"OK" if w >= 0 else "FAIL", w, Defs.clock(b.bridge.time()), b.bridge.score(), frames,
		b.units.views.size(), (Time.get_ticks_msec() - t0) / 1000.0])
	return 0 if w >= 0 else 1
