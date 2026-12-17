class_name Harness
extends Node
## Scripted runs for tools/shoot.sh: screenshots of key moments of an autopilot match,
## a frame-rate measurement in the midlane fight, and a headless smoke match that plays
## to a winner through the full client (cues, views, VFX, HUD) to catch script errors.

var main: Node
var args := {}
var dir := ""
var shot_failed := false

func run(m: Node, a: Dictionary) -> void:
	main = m
	args = a
	var code := 0
	if a.has("smoke"):
		code = await _smoke()
	elif a.has("hitch"):
		await _hitch()
	elif a.has("variants"):
		# launched as --fps --variants DIR (main.gd starts the harness for --fps)
		await _variants()
	elif a.has("fps"):
		await _fps()
	else:
		dir = String(a["shoot"])
		DirAccess.make_dir_recursive_absolute(dir)
		get_tree().process_frame.connect(_draw_hidden)
		if a.has("ending"):
			await _shoot_ending()
		else:
			await _shoot()
		if shot_failed:
			code = 1
	# (--sound) stop the audio and let the server drop its playbacks before quitting, or
	# their streams are reported still in use at exit
	if main.audio and not main.audio.muted:
		main.audio.toggle_mute()  # muted, nothing starts again (music, ambience, lines)
		main.audio.stop_all()
		await get_tree().create_timer(0.25).timeout
	get_tree().quit(code)

# ------------------------------------------------------------------ helpers

## macOS stops drawing a window that is wholly covered (a full-screen video, another
## space), and every wait on a drawn frame would then hang: draw those frames by hand.
func _draw_hidden() -> void:
	if not DisplayServer.window_can_draw():
		RenderingServer.force_draw(false)

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func _wait(seconds: float) -> void:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < seconds * 1000.0:
		await get_tree().process_frame

## Advance the sim instantly (no drawing); views catch up on the next frame.
func _advance(b: Battle, ticks: int) -> PackedFloat32Array:
	for i in ticks:
		if b.bridge.winner() >= 0:
			break
		b.bridge.tick()
	b.bridge.take_cues()
	var spawned := b.bridge.take_spawned()
	b.cur = b.bridge.units()
	b.prev = b.cur
	b.acc = 0.0
	return spawned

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

## Hero indexes in a clash the player can see: at least two visible heroes per side
## within 1300 units and `fight_size` in all. Fogged or invisible enemies (F_HIDDEN)
## aren't drawn, so they don't count. `around` >= 0 wants the clash around that hero.
func _heroes_fighting(b: Battle, around := -1) -> Array:
	for i in 10:
		if not _seen(b, i) or (around >= 0 and i != around):
			continue
		var p := _pos(b, i)
		var group := [i]
		var sides := [0, 0]
		sides[int(b.cur[i * Defs.U_STRIDE + Defs.U_TEAM])] += 1
		for j in 10:
			if j == i or not _seen(b, j):
				continue
			if _pos(b, j).distance_to(p) < 1300.0:
				group.append(j)
				sides[int(b.cur[j * Defs.U_STRIDE + Defs.U_TEAM])] += 1
		if sides[0] >= 2 and sides[1] >= 2 and group.size() >= fight_size:
			return group
	return []

## Unit `i` is alive, not hidden/invisible, and inside the player's team sight.
## Structures stay on the map through fog, so F_HIDDEN alone isn't sufficient.
func _seen(b: Battle, i: int) -> bool:
	return _alive(b, i) and int(b.cur[i * Defs.U_STRIDE + Defs.U_FLAGS]) & Defs.F_HIDDEN == 0 and b._sees(_pos(b, i))

## Unit `i`'s view, feet to head, projects inside the viewport and clear of everything
## the HUD covers in play (Hud.covered_rects: top bar, tallies, minimap, console).
func _in_clear_view(b: Battle, i: int) -> bool:
	var v := b.units.view(i)
	if v == null or not v.visible:
		return false
	var vp := get_viewport().get_visible_rect().size
	var inner := Rect2(Vector2(12, 12), vp - Vector2(24, 24))
	var feet := v.global_position
	for p in [feet, feet + Vector3(0, v.height, 0)]:
		if b.rig.cam.is_position_behind(p):
			return false
		var sp := b.rig.cam.unproject_position(p)
		if not inner.has_point(sp):
			return false
		for r in Hud.covered_rects(vp):
			if r.has_point(sp):
				return false
	return true

## The heroes of `group` the player sees inside the clear part of the screen.
func _framed(b: Battle, group: Array) -> Array:
	return group.filter(func(i): return _seen(b, i) and _in_clear_view(b, i))

## Visible tower targeting hero `hero_idx`, or -1.
func _tower_targeting(b: Battle, hero_idx: int) -> int:
	var n := b.cur.size() / Defs.U_STRIDE
	for i in range(10, n):
		var o := i * Defs.U_STRIDE
		if int(b.cur[o + Defs.U_KIND]) != Defs.K_TOWER or not _seen(b, i):
			continue
		if int(b.cur[o + Defs.U_TGT]) == hero_idx:
			return i
	return -1

## True when `src` currently has a ranged basic-attack projectile flying at `tgt`.
func _has_projectile(b: Battle, src: int, tgt: int) -> bool:
	var ps := b.bridge.projectiles()
	for k in range(0, ps.size(), Defs.P_STRIDE):
		if int(ps[k + 8]) == src and int(ps[k + 9]) == tgt:
			return true
	return false

func _look(b: Battle, p: Vector2, zoom := 1.0) -> void:
	b.rig.zoom = zoom
	b.rig.zoom_goal = zoom
	b.rig.jump(p, true) # scripted focus always stops hero follow

## `small`: also save the shot at 1280x720 (`<name>_720.png`), the size a 720p window
## shows the same 1920x1080 layout at, to judge small text.
func _snap(name: String, small := false) -> void:
	await RenderingServer.frame_post_draw
	var img := get_viewport().get_texture().get_image()
	var path := dir.path_join(name + ".png")
	if img.save_png(path) != OK:
		_missed(name)
		return
	print("shot ", path, " ", img.get_width(), "x", img.get_height())
	if small:
		img.resize(1280, 720, Image.INTERPOLATE_LANCZOS)
		img.save_png(dir.path_join(name + "_720.png"))

## A new autopilot match. `shoot_loading`: hold its loading screen a moment and shoot it.
func _new(hero: int, seed: int, shoot_loading := false) -> Battle:
	var b: Battle = main.start_battle(hero, false, seed)
	b.bridge.set_autopilot(true)
	b.input_enabled = false
	if shoot_loading:
		b.loading_hold = 1.5  # read when the (deferred) load begins
		var t := Time.get_ticks_msec()
		while b.loading and Time.get_ticks_msec() - t < 20000 and \
				(b._loading_screen == null or b._loading_screen._bar < 0.6):
			await get_tree().process_frame
		if b.loading:
			await _snap("00_loading", true)
		else:
			_missed("00_loading")
	if b.loading:
		await b.loaded
	return b

# ------------------------------------------------------------------ screenshots

func _missed(name: String) -> void:
	shot_failed = true
	push_error("Could not capture " + name)

## Only count non-structure units in the player's sight.
func _visible_near(b: Battle, at: Vector2, radius: float) -> Array:
	var group := []
	for i in b.cur.size() / Defs.U_STRIDE:
		if int(b.cur[i * Defs.U_STRIDE + Defs.U_KIND]) >= Defs.K_TOWER or not _seen(b, i):
			continue
		if _pos(b, i).distance_to(at) <= radius:
			group.append(i)
	return group

func _both_sides(b: Battle, group: Array, minimum: int) -> bool:
	var sides := [0, 0]
	for i in group:
		var team := int(b.cur[i * Defs.U_STRIDE + Defs.U_TEAM])
		if team < 2: # (jungle creatures and Tharvok are on neither side)
			sides[team] += 1
	return mini(sides[0], sides[1]) >= minimum

func _centre(b: Battle, group: Array) -> Vector2:
	var sum := Vector2.ZERO
	for i in group:
		sum += _pos(b, i)
	return sum / group.size()

## Sim time stays fixed while the views spawn, fog syncs and the camera settles.
## Let any respawn restore follow first, then jump and check the actual projection.
func _frame_subject(b: Battle, at: Vector2, zoom: float) -> void:
	await _frames(2)
	b.fx.clear_transient()
	if Fog.current != null:
		Fog.current.sync()
	_look(b, at, zoom)
	await _wait(0.35)

enum Shot { LANE, BRIDGE, TOWER, FIGHT, ASSAULT, CAMP, BOSS }

## Tharvok's fights come at no fixed point of a match: once set, every later combat shot's
## search also shoots the first one Dawn sees (Shot.BOSS, 13_tharvok), then goes on.
var _boss_wanted := false
var _boss_shot := false

## Map sim unit id -> HP for every currently visible unit (alive, not hidden, in sight).
func _seen_hp(b: Battle) -> Dictionary:
	var out := {}
	for i in b.cur.size() / Defs.U_STRIDE:
		if _seen(b, i):
			var o := i * Defs.U_STRIDE
			out[int(b.cur[o + Defs.U_ID])] = b.cur[o + Defs.U_HP]
	return out

## Highest HP seen for `id` in `history` (excluding the latest entry) within `window`
## seconds of `now`, returning [loss, peak_hp, dt] or [0.0, cur_hp, 0.0] if none.
func _recent_loss(history: Array, id: int, cur_hp: float, window: float, now: float) -> Array:
	var best_hp := cur_hp
	var best_t := now
	for k in range(history.size() - 1):
		var t: float = history[k][0]
		if now - t > window:
			continue
		var snap: Dictionary = history[k][1]
		if snap.has(id) and float(snap[id]) > best_hp:
			best_hp = float(snap[id])
			best_t = t
	return [best_hp - cur_hp, best_hp, now - best_t]

func _combat_group(b: Battle, shot: Shot, i: int, anchor := Vector2.ZERO) -> Array:
	var o := i * Defs.U_STRIDE
	var kind := int(b.cur[o + Defs.U_KIND])
	match shot:
		Shot.LANE:
			if kind != Defs.K_MELEE and kind != Defs.K_RANGED:
				return []
			var wave := _visible_near(b, _pos(b, i), 550)
			if wave.size() >= 6 and wave[0] < 10 and _both_sides(b, wave, 2):
				return wave
		Shot.BRIDGE:
			if kind >= Defs.K_TOWER or _pos(b, i).distance_to(anchor) > 650.0:
				return []
			var wave := _visible_near(b, anchor, 650)
			if wave.size() >= 6 and _both_sides(b, wave, 3):
				return wave
		Shot.TOWER:
			if kind != Defs.K_HERO:
				return []
			var t := _tower_targeting(b, i)
			if t >= 0 and (b.cur[t * Defs.U_STRIDE + Defs.U_PHASE] >= 0.0 or _has_projectile(b, t, i)):
				return [t, i]
		Shot.FIGHT:
			if kind != Defs.K_HERO:
				return []
			var heroes := _heroes_fighting(b, i)
			if 0 in heroes or b.bridge.time() > 660.0:
				return heroes
		Shot.ASSAULT:
			if kind != Defs.K_CORE or int(b.cur[o + Defs.U_FLAGS]) & Defs.F_INVULN:
				return []
			var attackers := []
			for j in _visible_near(b, _pos(b, i), 800):
				var q: int = j * Defs.U_STRIDE
				if b.cur[q + Defs.U_TEAM] != b.cur[o + Defs.U_TEAM] and int(b.cur[q + Defs.U_TGT]) == i:
					attackers.append(j)
			if not attackers.is_empty():
				return [i] + attackers
		Shot.CAMP:
			# a jungle creature fighting a Dawn hero (its target); before 10:00 one of a
			# medium, large or elder camp (not the small imps) with two or more creatures
			# still standing
			var t := int(b.cur[o + Defs.U_TGT])
			if kind != Defs.K_NEUTRAL or t < 0 or t >= 10 or not _seen(b, t) or int(b.cur[t * Defs.U_STRIDE + Defs.U_TEAM]) != 0:
				return []
			if int(b.cur[o + Defs.U_HERO]) == 0 and b.bridge.time() < 600.0:
				return []
			var camp := []
			for j in _visible_near(b, _pos(b, i), 400):
				if int(b.cur[j * Defs.U_STRIDE + Defs.U_KIND]) == Defs.K_NEUTRAL:
					camp.append(j)
			if camp.size() >= 2 or b.bridge.time() > 600.0:
				return [i, t] + camp.filter(func(j): return j != i)
		Shot.BOSS:
			# Tharvok and the heroes in his fight (his target, and those striking him)
			if kind != Defs.K_BOSS:
				return []
			var heroes := []
			for h in 10:
				if _seen(b, h) and _pos(b, h).distance_to(_pos(b, i)) < 900.0 \
						and (int(b.cur[o + Defs.U_TGT]) == h or int(b.cur[h * Defs.U_STRIDE + Defs.U_TGT]) == i):
					heroes.append(h)
			if not heroes.is_empty():
				return [i] + heroes
	return []

## Look for recent HP lost by the very same visible unit (within ~1 s for tower shots,
## 0.2 s for lane/bridge/fight/assault/camp/boss) by sampling before/after `_advance`.
## Don't advance between choosing the subject and validating the rendered frame.
## A missed Shot.BOSS is only reported: Dawn may never see Tharvok fought.
func _combat_shot(b: Battle, shot: Shot, name: String, zoom: float, deadline: float, anchor := Vector2.ZERO) -> void:
	var history: Array = [[b.bridge.time(), _seen_hp(b)]]
	while b.bridge.time() < deadline and b.bridge.winner() < 0:
		var spawned := _advance(b, 6)
		var now := b.bridge.time()
		history.append([now, _seen_hp(b)])
		while history.size() > 2 and now - float(history[0][0]) > 1.05:
			history.pop_front()
		if not b.me_alive() or b.bridge.winner() >= 0:
			continue
		if shot == Shot.FIGHT:
			fight_size = 6 if now < 660.0 else 4
		if _boss_wanted and not _boss_shot and shot != Shot.BOSS:
			if await _try_shot(b, Shot.BOSS, "13_tharvok", 1.0, history, spawned):
				_boss_shot = true
				continue
		if await _try_shot(b, shot, name, zoom, history, spawned, anchor):
			if shot == Shot.BOSS:
				_boss_shot = true
			return
	if shot == Shot.BOSS:
		print("shoot 13_tharvok: Dawn never saw Tharvok fought this match")
	else:
		_missed(name)

## One sample of `_combat_shot`: frame each visible unit that just lost HP and whose
## `_combat_group` is non-empty, and shoot the first that frames cleanly. True if shot.
func _try_shot(b: Battle, shot: Shot, name: String, zoom: float, history: Array, spawned: PackedFloat32Array, anchor := Vector2.ZERO) -> bool:
	var window := 1.05 if shot == Shot.TOWER else 0.25
	var now := b.bridge.time()
	for i in b.cur.size() / Defs.U_STRIDE:
		if not _seen(b, i):
			continue
		var o := i * Defs.U_STRIDE
		var id := int(b.cur[o + Defs.U_ID])
		var cur_hp := b.cur[o + Defs.U_HP]
		var dmg := _recent_loss(history, id, cur_hp, window, now)
		if float(dmg[0]) < 1.0:
			continue
		var group := _combat_group(b, shot, i, anchor)
		if group.is_empty():
			continue
		var at: Vector2
		if shot == Shot.BRIDGE:
			at = anchor.lerp(_centre(b, group), 0.7)
		elif shot == Shot.TOWER:
			at = _pos(b, group[0]).lerp(_pos(b, i), 0.5)
		elif shot == Shot.CAMP:
			at = _pos(b, i).lerp(_pos(b, group[1]), 0.4)
		elif shot == Shot.BOSS:
			at = _pos(b, i).lerp(SimBridge.fountain(0), 0.05)
		else:
			at = _pos(b, i).lerp(_centre(b, group), 0.5)
		await _frame_subject(b, CameraRig.follow_point(at, zoom), zoom)
		var framed := _framed(b, group)
		if b.rig.follow or i not in framed:
			continue
		if shot == Shot.TOWER or shot == Shot.ASSAULT:
			if framed.size() < 2:
				continue
		elif shot == Shot.CAMP:
			# the creature and the hero it fights
			if group[1] not in framed:
				continue
		elif shot == Shot.BOSS:
			# Tharvok and at least one hero in his fight
			if framed.size() < 2:
				continue
		elif not _both_sides(b, framed, 2):
			continue
		if shot == Shot.TOWER:
			b.select(group[0])
		elif shot == Shot.ASSAULT or shot == Shot.CAMP or shot == Shot.BOSS:
			b.select(i)
		elif shot == Shot.FIGHT:
			var pick := i
			if pick == 0:
				for j in framed:
					if int(b.cur[j * Defs.U_STRIDE + Defs.U_TEAM]) != int(b.cur[Defs.me_row + Defs.U_TEAM]):
						pick = j
						break
				if pick == 0:
					for j in framed:
						if j > 0:
							pick = j
							break
			b.select(pick)
		# Show only effects spawned during this sample, after the views exist.
		b._handle_spawned(spawned)
		await _frames(3)
		print("shoot %s %s target=%d id=%d hp=%.1f->%.1f in %.1fs protected=%s visible=%s framed=%d/%d follow=%s" % [
			name, Defs.clock(now), i, id, float(dmg[1]), cur_hp, float(dmg[2]),
			bool(int(b.cur[o + Defs.U_FLAGS]) & Defs.F_INVULN), b._sees(_pos(b, i)), framed.size(), group.size(), b.rig.follow])
		await _snap(name)
		b.select(-1)
		return true
	return false

func _shoot() -> void:
	# the title, then hero select (every hero's with --select-all)
	var menu := Menu.new()
	main.add_child(menu)
	menu.setup(main.world, main.audio)
	var t := Time.get_ticks_msec()
	while Art.peek(Art.MENU) == null and Time.get_ticks_msec() - t < 10000:
		await get_tree().process_frame
	if not menu.cards_done:
		await menu.cards_ready
	await _wait(1.0)
	await _snap("00_title", true)
	menu.show_select()
	var picks := range(Defs.HEROES.size()) if args.has("select-all") else [int(args.get("hero", "1"))]
	for h in picks:
		menu._select(h)
		t = Time.get_ticks_msec()
		while not menu.splash_settled() and Time.get_ticks_msec() - t < 10000:
			await get_tree().process_frame
		await _wait(0.3)
		await _snap("00_menu" if picks.size() == 1 else "00_select_%s" % Art.splash(h), true)
	menu.activate(false)  # as a match start does: the splashes go, the 3D world comes back
	menu.queue_free()
	await _frames(2)

	var b: Battle = await _new(int(args.get("hero", "0")), int(args.get("seed", "7")), true)
	b.time_scale = 0.0
	_advance(b, 30 * 24)
	await _frame_subject(b, SimBridge.fountain(0).lerp(Vector2(2400, 2400), 0.18), 1.1)
	if b.rig.follow:
		_missed("01_base")
	else:
		await _snap("01_base")
	_advance(b, 30 * 21)
	await _combat_shot(b, Shot.LANE, "02_lane_clash", 1.0, 100.0)
	await _combat_shot(b, Shot.LANE, "03_lane_closeup", 0.8, 150.0)
	# HUD: shop and scoreboard
	b.toggle_shop()
	await _wait(0.4)
	await _snap("04_shop")
	b.toggle_shop()
	b.scoreboard = true
	await _wait(0.3)
	await _snap("05_scoreboard")
	b.scoreboard = false
	# the height tiers: Dusk's bottom-lane ramp up onto its base plateau (its cliffs face
	# the camera; Dawn's face away), a jungle ledge's cliff and ramp (both fogged darker
	# while no one of Dawn's stands up there), a river cliff bank
	var rp := MapGen.ramps()
	var ramp_at := func(r: int, toward_top: float) -> Vector2:
		var top := Vector2(rp[r * 7], rp[r * 7 + 1])
		var foot := Vector2(rp[r * 7 + 2], rp[r * 7 + 3])
		return foot.lerp(top, toward_top)
	_look(b, ramp_at.call(5, 0.5), 0.85)
	await _wait(1.2)
	await _snap("12_ramp")
	_look(b, ramp_at.call(6, 0.9), 0.85)
	await _wait(1.2)
	await _snap("13_ledge")
	_look(b, Vector2(1200, 1104), 0.85)
	await _wait(1.2)
	await _snap("14_river_bank")
	# a side shop's raft and a hidden shop's stall
	var sites := SimBridge.shop_sites()
	for j in [0, 2]:
		_look(b, Vector2(sites[j * 3 + 1], sites[j * 3 + 2]), 0.7)
		await _wait(1.2)
		await _snap("15_side_shop" if j == 0 else "15_hidden_shop")
	# the stone mid bridge at ~1:50, beside the 2D client's docs/shots/2d-midbridge.png
	var mb := MapGen.bridges()
	var mid := Vector2(mb[2], mb[3])
	_advance(b, maxi(0, int((100.0 - b.bridge.time()) * 30.0)))
	await _combat_shot(b, Shot.BRIDGE, "10_midbridge", 0.85, 320.0, mid)
	# the jungle: a Dawn hero fighting a camp, the creature in the inspect panel
	await _combat_shot(b, Shot.CAMP, "12_camp_fight", 0.72, 840.0)
	# from here on, the first Tharvok fight Dawn sees is shot on the way (13_tharvok)
	_boss_wanted = true
	await _combat_shot(b, Shot.TOWER, "06_tower_dive", 0.95, 900.0)
	await _combat_shot(b, Shot.FIGHT, "07_teamfight", 1.1, 1500.0)
	await _combat_shot(b, Shot.ASSAULT, "08_base_assault", 1.0, 3000.0)
	if not _boss_shot:
		await _combat_shot(b, Shot.BOSS, "13_tharvok", 1.0, 4000.0)
	if _until(b, func(bb): return bb.bridge.winner() >= 0, 4000.0, 60) or b.bridge.winner() >= 0:
		b.cur = b.bridge.units()
		if Fog.current != null:
			Fog.current.sync()
		# the ending: the camera on the fallen core as it collapses, then the results
		while b.finale_t < 1.4:
			await get_tree().process_frame
		await _snap("09_finale")
		await _wait(Battle.FINALE + 0.8)
		await _snap("11_end", true)
	else:
		_missed("09_finale")
		_missed("11_end")
	print("shoot done: winner=", b.bridge.winner(), " time=", Defs.clock(b.bridge.time()))

## --shoot DIR --ending: an autopilot match played to its end at once, then the ending as
## the player sees it: the fallen core 0.4, 1.2 and 2.0 s into the finale, and the results.
func _shoot_ending() -> void:
	var b: Battle = await _new(int(args.get("hero", "0")), int(args.get("seed", "7")))
	# skip to a core near death, watch its last seconds live, as the main shoot does
	var low := func(bb: Battle) -> int:
		var n := bb.cur.size() / Defs.U_STRIDE
		for i in range(10, n):
			var o := i * Defs.U_STRIDE
			if int(bb.cur[o + Defs.U_KIND]) == Defs.K_CORE and _seen(bb, i) \
					and bb.cur[o + Defs.U_HP] < bb.cur[o + Defs.U_MHP] * 0.25:
				return i
		return -1
	if _until(b, func(bb): return low.call(bb) >= 0, 4000.0, 30):
		var core: int = low.call(b)
		await _frames(2)
		if Fog.current != null:
			Fog.current.sync()
		_look(b, _pos(b, core), 1.0)
		var t0 := Time.get_ticks_msec()
		while b.bridge.winner() < 0 and Time.get_ticks_msec() - t0 < 60000:
			await get_tree().process_frame
	if not (_until(b, func(bb): return bb.bridge.winner() >= 0, 4000.0, 60) or b.bridge.winner() >= 0):
		_missed("ending")
		return
	if Fog.current != null:
		Fog.current.sync()
	for t in [0.4, 1.2, 2.0]:
		while b.finale_t < t:
			await get_tree().process_frame
		await _snap("ending_%.1f" % t)
	while not b.ended:
		await get_tree().process_frame
	await _wait(0.8)
	await _snap("ending_results", true)
	print("shoot ending: winner=%d at %s, camera %.0f units from the fallen core" % [
		b.bridge.winner(), Defs.clock(b.bridge.time()),
		b.rig.focus.distance_to(CameraRig.follow_point(Vector2(b.cur[b.finale_core * Defs.U_STRIDE + Defs.U_X], b.cur[b.finale_core * Defs.U_STRIDE + Defs.U_Y]), b.rig.zoom))])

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
	var b: Battle = await _new(int(args.get("hero", "0")), int(args.get("seed", "7")))
	# --follow: the camera stays on the hero, as in the hitch run (--at SECONDS of game
	# time, default 90), instead of the midlane fight at 1:02
	if args.has("follow"):
		_advance(b, int(30 * float(args.get("at", "90"))))
		b.rig.follow = true
	elif String(args.get("scene", "")) == "teamfight":
		if _until(b, func(bb): return not _heroes_fighting(bb).is_empty(), 1500.0, 10):
			var g := _heroes_fighting(b)
			var c := Vector2.ZERO
			for i in g:
				c += _pos(b, i)
			b.rig.follow = false
			_look(b, c / g.size(), 1.0)
	else:
		_advance(b, 30 * 62)
		b.rig.follow = false
		_look(b, _hotspot(b), 1.0)
	await _wait(1.5)
	var size := get_viewport().get_texture().get_size()
	if args.has("ablate"):
		await _ablate(b)
		return
	var lane := await _measure(float(args.get("seconds", "10")))
	print("FPS midlane %dx%d: avg %.1f fps (%.2f ms), 1%% low %.1f fps, %d frames" % [size.x, size.y, lane["fps"], lane["ms"], lane["low1"], lane["frames"]])
	print("CPU script: battle %.2f ms, bars %.2f ms, hud %.2f ms" % [b.cpu_ms, b.overlay.cpu_ms, b.hud.cpu_ms])
	print("SYNC attack release: mean %.3f s, max %.3f s over %d releases" % [b.sync_err_sum / maxf(b.sync_err_n, 1), b.sync_err_max, b.sync_err_n])
	print("SYNC cast release: mean %.3f s, max %.3f s over %d wound-up casts" % [b.cast_err_sum / maxf(b.cast_err_n, 1), b.cast_err_max, b.cast_err_n])
	if _until(b, func(bb): return not _heroes_fighting(bb).is_empty(), 1500.0, 10):
		var g := _heroes_fighting(b)
		var c := Vector2.ZERO
		for i in g:
			c += _pos(b, i)
		_look(b, c / g.size(), 1.0)
		await _wait(1.0)
		var tf := await _measure(6.0)
		print("FPS teamfight %dx%d: avg %.1f fps (%.2f ms), 1%% low %.1f fps" % [size.x, size.y, tf["fps"], tf["ms"], tf["low1"]])
		print("CPU script: battle %.2f ms, bars %.2f ms, hud %.2f ms" % [b.cpu_ms, b.overlay.cpu_ms, b.hud.cpu_ms])

## The grid of the single terrain mesh the chunked, height-tiered terrain is measured against.
const LO_GRID := 320

## Switch features off one at a time and report the GPU time each saves.
func _ablate(b: Battle) -> void:
	var w: World = main.world
	var e: Environment = w.env.environment
	var vp := get_viewport()
	var vp_rid := vp.get_viewport_rid()
	if args.has("freeze"):
		b.time_scale = 0.0
		await _frames(6)
	var sample_n := maxi(5, int(args.get("samples", "21")))
	var settle_n := maxi(3, int(args.get("settle", "10")))
	# Measure median GPU ms over `sample_n` frames after `settle_n` frames, plus draws/prims.
	var measure := func() -> Array:
		for _s in settle_n:
			await get_tree().process_frame
		var vals := PackedFloat32Array()
		vals.resize(sample_n)
		for k in sample_n:
			await get_tree().process_frame
			vals[k] = RenderingServer.viewport_get_measured_render_time_gpu(vp_rid)
		vals.sort()
		return [vals[sample_n / 2],
			int(Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME)),
			int(Performance.get_monitor(Performance.RENDER_TOTAL_PRIMITIVES_IN_FRAME) / 1000)]
	var msaa := vp.msaa_3d
	# the framing before round 1 (vertical FOV 40, 26 m back), at the same focus and pitch
	var old_cam := Camera3D.new()
	b.add_child(old_cam)
	old_cam.fov = 40.0
	old_cam.far = b.rig.cam.far
	var cam_xf := b.rig.cam.global_transform
	var foc := cam_xf.origin - cam_xf.basis.z * CameraRig.DIST * b.rig.zoom
	b.rig.follow = false
	var pitch := CameraRig.pitch_at(b.rig.zoom)
	old_cam.global_transform = Transform3D(Basis(), foc + Vector3(0, sin(pitch), cos(pitch)) * 26.0 * b.rig.zoom).looking_at(foc, Vector3.UP)
	b.rig.cam.make_current()
	var base_m: Array = await measure.call()
	print("ABLATE base gpu %.2f ms  draws %d  prims %dk  (%s)" % [base_m[0], base_m[1], base_m[2],
		"frozen" if args.has("freeze") else "live"])
	var groups := {}
	for c in w.get_children():
		if c is MultiMeshInstance3D:
			var key := "mm_%d_tris" % (c as MultiMeshInstance3D).multimesh.mesh.get_faces().size()
			if not groups.has(key):
				groups[key] = []
			groups[key].append(c)
	var count := func(list: Array) -> String:
		var inst := 0
		var tris := 0
		for c: MultiMeshInstance3D in list:
			inst += c.multimesh.instance_count
			tris += c.multimesh.instance_count * c.multimesh.mesh.get_faces().size() / 3
		return "%d chunks, %d instances, %dk tris" % [list.size(), inst, tris / 1000]
	print("ABLATE trees: %s; shrubs: %s; rocks: %s; props: %s; grass and flowers: %s; shadow proxies: %s" % [count.call(w.tree_nodes),
		count.call(w.shrub_nodes), count.call(w.rock_nodes), count.call(w.prop_nodes), count.call(w.grass_nodes),
		count.call(w.shadow_proxies)])
	# a shadow-only proxy stops casting by hiding (cast_shadow OFF would draw it in the main pass)
	var casting := func(list: Array, on: bool) -> void:
		for c in list:
			if not is_instance_valid(c):
				continue
			var g := c as GeometryInstance3D
			if not g.has_meta("cast"):
				g.set_meta("cast", g.cast_shadow)
			if g.get_meta("cast") == GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY:
				g.visible = on
			else:
				g.cast_shadow = g.get_meta("cast") if on else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var showing := func(list: Array, on: bool) -> void:
		for c in list:
			if is_instance_valid(c):
				(c as Node3D).visible = on
	var unit_views_of := func(kinds: Array) -> Array:
		var out := []
		for v in b.units.views.values():
			if is_instance_valid(v) and (v as UnitView).kind in kinds:
				out.append(v)
		return out
	var unit_meshes_of := func(kinds: Array) -> Array:
		var out := []
		for v: UnitView in unit_views_of.call(kinds):
			for mi in v.model.find_children("*", "GeometryInstance3D", true, false):
				out.append(mi)
		return out
	var unit_models_of := func(kinds: Array) -> Array:
		var out := []
		for v: UnitView in unit_views_of.call(kinds):
			if v.model != null:
				out.append(v.model)
		return out
	var fx_decals := []
	var fx_lights := []
	var fx_particles := []
	for c in b.fx.find_children("*", "", true, false):
		if c is Decal:
			fx_decals.append(c)
		elif c is OmniLight3D:
			fx_lights.append(c)
		elif c is GPUParticles3D:
			fx_particles.append(c)
	var world_lights := []
	for c in w.find_children("*", "OmniLight3D", true, false):
		world_lights.append(c)
	for v: UnitView in b.units.views.values():
		if is_instance_valid(v):
			for c in v.find_children("*", "OmniLight3D", true, false):
				world_lights.append(c)
	var foliage_orig_mats := []
	var foliage_lite_sh := Shader.new()
	var fol_sh: Shader = load("res://shaders/foliage.gdshader")
	var fol_inc: String = FileAccess.get_file_as_string("res://shaders/foliage.gdshaderinc")
	var fol_lite_code := "shader_type spatial;\nrender_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert_wrap, specular_disabled;\n" + fol_inc
	fol_lite_code = fol_lite_code.replace(
		"vec3 face = normalize(cross(dFdx(VERTEX), dFdy(VERTEX)));\n\tif (dot(face, VERTEX) > 0.0) {\n\t\tface = -face;\n\t}\n\tNORMAL = normalize(mix(NORMAL, normalize(normalize(NORMAL) * 0.75 + face * 0.25), 1.0 - COLOR.a));",
		"")
	fol_lite_code = fol_lite_code.replace(
		"float leaf = texture(leaf_noise, lpos.xz * 0.35 + lpos.y * 0.21).r;",
		"float leaf = 0.5;")
	foliage_lite_sh.code = fol_lite_code
	var foliage_lite_cache := {}
	for c: MultiMeshInstance3D in w.tree_nodes + w.shrub_nodes + w.prop_nodes:
		if c.material_override is ShaderMaterial and (c.material_override as ShaderMaterial).shader == fol_sh:
			var om := c.material_override as ShaderMaterial
			if not foliage_lite_cache.has(om):
				var lm := om.duplicate() as ShaderMaterial
				lm.shader = foliage_lite_sh
				foliage_lite_cache[om] = lm
			foliage_orig_mats.append([c, om, foliage_lite_cache[om]])
	var unit_decals := []
	for v: UnitView in b.units.views.values():
		if not is_instance_valid(v):
			continue
		for d in [v.ring, v.select_ring]:
			if d != null and d.visible:
				unit_decals.append(d)
	var fountain_fx := []
	for c in w.find_children("*", "GPUParticles3D", true, false):
		fountain_fx.append(c)
	var jungle_stones := []
	if b.jungle_marks:
		for c in b.jungle_marks.get_children():
			if c is MultiMeshInstance3D:
				jungle_stones.append(c)
	# terrain shader variants, made from its source with one part cut
	var tcode: String = w.terrain_mat.shader.code
	var tvar := func(cuts: Array) -> ShaderMaterial:
		var code := tcode
		for c: Array in cuts:
			code = code.replace(c[0], c[1])
		var m := w.terrain_mat.duplicate() as ShaderMaterial
		var sh := Shader.new()
		sh.code = code
		m.shader = sh
		return m
	var t_nonormal: ShaderMaterial = tvar.call([["NORMAL_MAP = n;", ""], ["NORMAL_MAP_DEPTH = 0.8 * use_normals;", ""]])
	var t_nolayers: ShaderMaterial = tvar.call([["if (sp.r > 0.02)", "if (false)"], ["if (sp.g > 0.02)", "if (false)"],
		["if (sp.a > 0.02)", "if (false)"], ["if (sp.b > 0.02)", "if (false)"]])
	# the height tiers' cliff work: the cliff map's lip, foot and plateau tints, strata
	var t_nocliff: ShaderMaterial = tvar.call([["vec4 cm = texture(cliff_map, cuv);", "vec4 cm = vec4(0.0);"],
		["rock *= 0.84 + 0.26 * smoothstep(-0.35, 0.35, sin(bed));", ""]])
	var t_flat: ShaderMaterial = tvar.call([["float gl = luma(texture(grass_tex, ug).rgb);", "float gl = 0.5;"],
		["vec3 n = use_normals > 0.5 ? texture(grass_nrm, ug).rgb : vec3(0.5, 0.5, 1.0);", "vec3 n = vec3(0.5, 0.5, 1.0);"]])
	var t_lambert: ShaderMaterial = tvar.call([["diffuse_burley", "diffuse_lambert"]])
	var t_mips := _terrain_variant(w, true, true)
	var t_mips_aniso := _terrain_variant(w, true, true)
	var sh_aniso := Shader.new()
	sh_aniso.code = tcode.replace("filter_linear_mipmap,", "filter_linear_mipmap_anisotropic,")
	t_mips_aniso.shader = sh_aniso
	var t_raw := _terrain_variant(w, false, false)
	# 160x160 coarse terrain chunks (1/4 triangles of 320x320)
	var coarse_terrain := _coarse_terrain(w, 2)
	# fog-of-war 1-tap shader variant (vs the tier-aware 4-tap per grid, 8 while fading)
	var fog_orig_shader: Shader = Fog.current._mat.shader if Fog.current else null
	var fog_1tap := Shader.new()
	if fog_orig_shader:
		fog_1tap.code = fog_orig_shader.code.replace(
			"float f = blend >= 0.999 ? fog(fog_new, uv, high, up)\n\t\t: mix(fog(fog_old, uv, high, up), fog(fog_new, uv, high, up), blend);",
			"float f = texture(fog_new, uv).a;")
	# rock 1-tap shader variant (when baked == 1.0, skip 3-tap triplanar)
	var rock_orig_mats := []
	var rock_1tap_shader := Shader.new()
	var rock_sh: Shader = load("res://shaders/rock.gdshader")
	rock_1tap_shader.code = rock_sh.code.replace(
		"vec3 t = texture(rock_tex, wpos.zy * s).rgb * w.x + texture(rock_tex, wpos.xz * s).rgb * w.y + texture(rock_tex, wpos.xy * s).rgb * w.z;",
		"vec3 t = texture(rock_tex, wpos.xz * s).rgb;")
	var rock_1tap_mat := ShaderMaterial.new()
	rock_1tap_mat.shader = rock_1tap_shader
	rock_1tap_mat.set_shader_parameter("rock_tex", load("res://assets/textures/cliff_albedo.jpg"))
	rock_1tap_mat.set_shader_parameter("baked", 1.0)
	for c: MultiMeshInstance3D in w.rock_nodes + w.prop_nodes:
		if c.material_override is ShaderMaterial and (c.material_override as ShaderMaterial).shader == rock_sh:
			rock_orig_mats.append([c, c.material_override])
	# half-tri tree meshes (370 vs 740)
	var half_trees := []
	var half_by_mesh := {}
	for sp: Dictionary in World.SPECIES:
		var orig := Forest.bake(sp["name"], World.TREE_TRIS, World.TREE_SHADOW_TRIS)
		var lite := Forest.bake(sp["name"], World.TREE_TRIS / 2, 0)
		if not orig.is_empty() and not lite.is_empty():
			half_by_mesh[orig[0]] = lite[0]
	for c: MultiMeshInstance3D in w.tree_nodes:
		if half_by_mesh.has(c.multimesh.mesh):
			half_trees.append([c.multimesh, c.multimesh.mesh, half_by_mesh[c.multimesh.mesh]])
	var whole := _whole_terrain(w)
	var whole_lo := _whole_terrain(w, LO_GRID)
	var split_mode := w.sun.directional_shadow_mode
	var ssaa := vp.screen_space_aa
	var scaling := vp.scaling_3d_mode
	var scale_val := vp.scaling_3d_scale
	var lod_thresh := vp.mesh_lod_threshold
	var bicubic := w.quality == "high"
	var atlas_size := 4096 if w.quality == "high" else 2048
	var shadow_qual := RenderingServer.SHADOW_QUALITY_SOFT_MEDIUM if w.quality == "high" else RenderingServer.SHADOW_QUALITY_SOFT_LOW
	var steps := [
		["terrain (all)", func(on): w.terrain.visible = on],
		["terrain %dx%d (vs %dx%d coarse)" % [World.TERRAIN_RES, World.TERRAIN_RES, World.TERRAIN_RES / 2, World.TERRAIN_RES / 2], func(on):
			w.terrain.visible = on
			coarse_terrain.visible = not on],
		["terrain in %d chunks (one mesh)" % w.terrain_chunks.size(), func(on):
			w.terrain.visible = on
			whole.visible = not on],
		["terrain mesh: %d chunks (one %d grid)" % [w.terrain_chunks.size(), LO_GRID], func(on):
			w.terrain.visible = on
			whole_lo.visible = not on],
		["terrain shadow casting", func(on): casting.call(w.terrain_chunks, on)],
		["terrain shader (plain mat)", func(on): w.set_terrain_material(w.terrain_mat if on else StandardMaterial3D.new())],
		["terrain normal map", func(on): w.set_terrain_material(w.terrain_mat if on else t_nonormal)],
		["terrain dirt/sand/plaza/cliff layers", func(on): w.set_terrain_material(w.terrain_mat if on else t_nolayers)],
		["terrain grass albedo+normal fetch", func(on): w.set_terrain_material(w.terrain_mat if on else t_flat)],
		["terrain cliff map and strata", func(on): w.set_terrain_material(w.terrain_mat if on else t_nocliff)],
		["terrain diffuse burley (lambert)", func(on): w.set_terrain_material(w.terrain_mat if on else t_lambert)],
		["terrain missing mipmaps (mips+BC)", func(on): w.set_terrain_material(w.terrain_mat if on else t_mips)],
		["terrain missing mipmaps (mips+aniso)", func(on): w.set_terrain_material(w.terrain_mat if on else t_mips_aniso)],
		["terrain texture compression (raw)", func(on): w.set_terrain_material(w.terrain_mat if on else t_raw)],
		["sun shadows (all)", func(on): w.sun.shadow_enabled = on],
		["shadow 2 splits (1 split)", func(on): w.sun.directional_shadow_mode = split_mode if on else DirectionalLight3D.SHADOW_ORTHOGONAL],
		["shadow atlas 2048 (1024)", func(on): RenderingServer.directional_shadow_atlas_set_size(atlas_size if on else 1024, true)],
		["shadow filter SOFT_LOW (HARD)", func(on): RenderingServer.directional_soft_shadow_filter_set_quality(shadow_qual if on else RenderingServer.SHADOW_QUALITY_HARD)],
		["shadow split blending", func(on): w.sun.directional_shadow_blend_splits = on],
		["shadow distance 62 m (48 m)", func(on): w.sun.directional_shadow_max_distance = 62.0 if on else 48.0],
		["shadow distance 62 m (40 m)", func(on): w.sun.directional_shadow_max_distance = 62.0 if on else 40.0],
		["tree shadow casting", func(on): casting.call(w.tree_nodes + w.shadow_proxies, on)],
		["shrub shadow casting", func(on): casting.call(w.shrub_nodes, on)],
		["rock shadow casting", func(on): casting.call(w.rock_nodes, on)],
		["prop shadow casting", func(on): casting.call(w.prop_nodes, on)],
		["jungle stones shadow casting", func(on): casting.call(jungle_stones, on)],
		["unit shadow casting (all)", func(on): casting.call(unit_meshes_of.call([Defs.K_HERO, Defs.K_MELEE, Defs.K_RANGED, Defs.K_NEUTRAL, Defs.K_BOSS, Defs.K_TOWER, Defs.K_CORE]), on)],
		["creep+neutral shadow casting", func(on): casting.call(unit_meshes_of.call([Defs.K_MELEE, Defs.K_RANGED, Defs.K_NEUTRAL]), on)],
		["hero outlines (material_overlay)", func(on):
			for v: UnitView in unit_views_of.call([Defs.K_HERO]):
				if v.alive:
					v._set_outline(on)],
		["glow (all)", func(on): e.glow_enabled = on],
		["glow levels 1-4 (1-2 only)", func(on):
			e.set_glow_level(3, 0.5 if on else 0.0)
			e.set_glow_level(4, 0.2 if on else 0.0)],
		["ssao (off -> on)", func(on): e.ssao_enabled = not on],
		["environment fog", func(on): e.fog_enabled = on],
		["color adjustment", func(on): e.adjustment_enabled = on],
		["debanding", func(on): vp.use_debanding = on],
		["fxaa (off)", func(on): vp.screen_space_aa = ssaa if on else Viewport.SCREEN_SPACE_AA_DISABLED],
		["fxaa -> msaa 2x", func(on):
			vp.msaa_3d = msaa if on else Viewport.MSAA_2X
			vp.screen_space_aa = ssaa if on else Viewport.SCREEN_SPACE_AA_DISABLED],
		["shadow 1 split + 48m + no blend", func(on):
			w.sun.directional_shadow_mode = split_mode if on else DirectionalLight3D.SHADOW_ORTHOGONAL
			w.sun.directional_shadow_max_distance = 62.0 if on else 48.0
			w.sun.directional_shadow_blend_splits = on],
		["fog aerial perspective (0.25 -> 0)", func(on): e.fog_aerial_perspective = 0.25 if on else 0.0],
		["MetalFX -> FSR 1.0", func(on): vp.scaling_3d_mode = scaling if on else Viewport.SCALING_3D_MODE_FSR],
		["MetalFX upscale (bilinear)", func(on): vp.scaling_3d_mode = scaling if on else Viewport.SCALING_3D_MODE_BILINEAR],
		["3D scale 0.75 (1.0 native)", func(on): vp.scaling_3d_scale = scale_val if on else 1.0],
		["3D scale 0.75 (0.65)", func(on): vp.scaling_3d_scale = scale_val if on else 0.65],
		["trees (all)", func(on): showing.call(w.tree_nodes + w.shadow_proxies, on)],
		["tree meshes 740 tris (370 tris)", func(on):
			for cm: Array in half_trees:
				(cm[0] as MultiMesh).mesh = cm[1] if on else cm[2]],
		["opaque trees (all on fade twin)", func(on): w.canopy_fade.warm(not on)],
		["foliage dFdx+leaf_noise", func(on):
			for triple: Array in foliage_orig_mats:
				(triple[0] as MultiMeshInstance3D).material_override = triple[1] if on else triple[2]],
		["shrubs", func(on): showing.call(w.shrub_nodes, on)],
		["rocks", func(on): showing.call(w.rock_nodes, on)],
		["rock triplanar (1-tap)", func(on):
			for pair: Array in rock_orig_mats:
				(pair[0] as MultiMeshInstance3D).material_override = pair[1] if on else rock_1tap_mat],
		["props", func(on): showing.call(w.prop_nodes, on)],
		["grass and flowers", func(on): showing.call(w.grass_nodes, on)],
		["visibility-range fades (early-Z)", func(on):
			for c in w.get_children():
				if c is GeometryInstance3D and (c as GeometryInstance3D).visibility_range_end > 0.0:
					(c as GeometryInstance3D).visibility_range_fade_mode = (GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF
						if on else GeometryInstance3D.VISIBILITY_RANGE_FADE_DISABLED)],
		["units (all)", func(on): b.units.visible = on],
		["heroes visible", func(on): showing.call(unit_models_of.call([Defs.K_HERO]), on)],
		["creeps visible", func(on): showing.call(unit_models_of.call([Defs.K_MELEE, Defs.K_RANGED]), on)],
		["neutrals+boss visible", func(on): showing.call(unit_models_of.call([Defs.K_NEUTRAL, Defs.K_BOSS]), on)],
		["structures visible", func(on): showing.call(unit_models_of.call([Defs.K_TOWER, Defs.K_CORE]), on)],
		["unit ring decals", func(on): showing.call(unit_decals, on)],
		["mesh_lod_threshold 1.0 (4.0)", func(on): vp.mesh_lod_threshold = lod_thresh if on else 4.0],
		["HUD live 3D portrait", func(on):
			if b.hud and b.hud.portrait:
				if on:
					b.hud.apply_quality(w.quality)
				else:
					b.hud.portrait.render_target_update_mode = SubViewport.UPDATE_DISABLED],
		["HUD portrait 20 Hz (every frame)", func(on):
			if b.hud and b.hud.portrait:
				if on:
					b.hud.apply_quality(w.quality)
				else:
					b.hud.portrait.render_target_update_mode = SubViewport.UPDATE_ALWAYS],
		["quality light caps (all on)", func(on):
			if on:
				b.apply_quality(w.quality)
			else:
				showing.call(world_lights + fx_lights, true)],
		["fx layer (particles+proj+zones)", func(on): b.fx.visible = on],
		["fx decals only", func(on): showing.call(fx_decals, on)],
		["fx particles only", func(on): showing.call(fx_particles, on)],
		["omni lights (world+units+fx)", func(on): showing.call(world_lights + fx_lights, on)],
		["fountain particles", func(on): showing.call(fountain_fx, on)],
		["landmarks (bridges+shrines+wards)", func(on):
			for c in w.get_children():
				if c is Node3D and not (c is MultiMeshInstance3D) and c != w.terrain and c != w.water and c != w.sun and c != whole and c != whole_lo and c != coarse_terrain:
					(c as Node3D).visible = on],
		["water (visible)", func(on): w.water.visible = on],
		["water clear -> refracting", func(on): w.water.material_override = w.water_mats[0] if on else w.water_mats[1]],
		["fog of war pass", func(on):
			if Fog.current:
				Fog.current.visible = on],
		["fog of war 8-tap (1-tap)", func(on):
			if Fog.current and fog_orig_shader:
				Fog.current._mat.shader = fog_orig_shader if on else fog_1tap],
		["health bars (overlay)", func(on): b.overlay.visible = on],
		["hud (2D canvas)", func(on): b.hud.visible = on],
	]
	var only: PackedStringArray = String(args.get("steps", "")).split(",", false)
	var reps := maxi(1, int(args.get("repeat", "3")))
	# Symmetric A/B/A/B/.../A paired measurement: delta_k = 0.5*(A_k + A_{k+1}) - B_k cancels linear drift.
	for st in steps:
		if not only.is_empty() and not Array(only).any(func(o: String) -> bool: return String(st[0]).contains(o)):
			continue
		var saves: Array[float] = []
		var a_sum := 0.0
		var b_sum := 0.0
		var a_m: Array = await measure.call()
		var d_draws := 0
		var d_prims := 0
		for r in reps:
			st[1].call(false)
			var b_m: Array = await measure.call()
			st[1].call(true)
			var a_next: Array = await measure.call()
			var a_mid: float = 0.5 * (float(a_m[0]) + float(a_next[0]))
			saves.append(a_mid - float(b_m[0]))
			a_sum += a_mid
			b_sum += float(b_m[0])
			d_draws = int(a_m[1]) - int(b_m[1])
			d_prims = int(a_m[2]) - int(b_m[2])
			a_m = a_next
		saves.sort()
		var spread := "" if reps == 1 else "  [%s]" % ", ".join(saves.map(func(x: float) -> String: return "%+.2f" % x))
		print("ABLATE %-36s gpu %.2f -> %.2f  saves %+.2f ms  dDraws %+4d  dPrims %+5dk%s" % [
			st[0], a_sum / reps, b_sum / reps, saves[reps / 2], -d_draws, -d_prims, spread])
	coarse_terrain.queue_free()
	whole.queue_free()
	whole_lo.queue_free()

## Subsampled terrain chunks (`step` = 2 -> 160x160 grid, 1/4 triangles), hidden by default.
func _coarse_terrain(w: World, step: int) -> Node3D:
	var root := Node3D.new()
	var verts := w.mg.vertices()
	var nrms := w.mg.normals()
	var uvs := w.mg.uvs()
	var side := int(round(sqrt(float(verts.size()))))
	var cells := side - 1
	for cj in World.TERRAIN_CHUNKS:
		var j0 := cj * cells / World.TERRAIN_CHUNKS
		var j1 := (cj + 1) * cells / World.TERRAIN_CHUNKS
		for ci in World.TERRAIN_CHUNKS:
			var i0 := ci * cells / World.TERRAIN_CHUNKS
			var i1 := (ci + 1) * cells / World.TERRAIN_CHUNKS
			var v := PackedVector3Array()
			var nn := PackedVector3Array()
			var uu := PackedVector2Array()
			var cw := 0
			var ch := 0
			var j := j0
			while j <= j1:
				var i := i0
				var row_n := 0
				while i <= i1:
					var idx := j * side + i
					v.append(verts[idx])
					nn.append(nrms[idx])
					uu.append(uvs[idx])
					row_n += 1
					i += step
				cw = row_n - 1
				ch += 1
				j += step
			var arrays := []
			arrays.resize(Mesh.ARRAY_MAX)
			arrays[Mesh.ARRAY_VERTEX] = v
			arrays[Mesh.ARRAY_NORMAL] = nn
			arrays[Mesh.ARRAY_TEX_UV] = uu
			arrays[Mesh.ARRAY_INDEX] = World._grid_indices(cw, ch - 1)
			var mesh := ArrayMesh.new()
			mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
			var chunk := MeshInstance3D.new()
			chunk.mesh = mesh
			chunk.material_override = w.terrain_mat
			chunk.layers = 1 | World.DECAL_LAYER
			chunk.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
			root.add_child(chunk)
	root.visible = false
	w.add_child(root)
	return root

## The terrain as the single mesh it was before chunking (hidden): the chunks' reference.
## `res` > 0 builds it from a fresh MapGen at that grid size instead of the world's.
func _whole_terrain(w: World, res := 0) -> MeshInstance3D:
	var mg := w.mg
	if res > 0:
		mg = MapGen.new()
		mg.build(res, 1024)
	var whole := MeshInstance3D.new()
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = mg.vertices()
	arr[Mesh.ARRAY_NORMAL] = mg.normals()
	arr[Mesh.ARRAY_TEX_UV] = mg.uvs()
	arr[Mesh.ARRAY_INDEX] = mg.indices()
	whole.mesh = ArrayMesh.new()
	(whole.mesh as ArrayMesh).add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	whole.material_override = w.terrain_mat
	whole.layers = w.terrain_chunks[0].layers
	whole.visible = false
	w.add_child(whole)
	return whole

## The terrain material with its textures rebuilt: with or without mipmaps, block-compressed
## as imported (BC1 albedo, BC5 normals) or raw RGBA8.
func _terrain_variant(w: World, mipmaps: bool, compressed: bool) -> ShaderMaterial:
	var m := w.terrain_mat.duplicate() as ShaderMaterial
	for k: String in ["grass_tex", "grass_nrm", "dirt_tex", "dirt_nrm", "cliff_tex", "cliff_nrm", "plaza_tex",
			"plaza_nrm", "pebble_tex", "pebble_nrm"]:
		var img := (w.terrain_mat.get_shader_parameter(k) as Texture2D).get_image()
		img.decompress()
		if mipmaps:
			img.generate_mipmaps()
		if compressed:
			img.compress(Image.COMPRESS_S3TC,
				Image.COMPRESS_SOURCE_NORMAL if k.ends_with("_nrm") else Image.COMPRESS_SOURCE_SRGB)
		m.set_shader_parameter(k, ImageTexture.create_from_image(img))
	return m

## --fps --variants DIR: the same paused moments (the base at 0:25, the hero's lane at 1:30, the
## midlane fight) shot once per rendering variant, for side-by-side comparison. "asis" is shot
## first and last: the control for what changes between two snaps anyway (shader time runs on).
func _variants() -> void:
	dir = String(args["variants"])
	DirAccess.make_dir_recursive_absolute(dir)
	process_mode = Node.PROCESS_MODE_ALWAYS
	var w: World = main.world
	var mips := _terrain_variant(w, true, true)
	var raw := _terrain_variant(w, false, false)
	var terrain := func(m: Material, on: bool) -> void: w.set_terrain_material(m if on else w.terrain_mat)
	var whole := _whole_terrain(w)
	# [name, func(on)]: on applies the variant, off restores the shipped setting
	var variants := [
		["asis", func(_on): pass],
		["mips", func(on): terrain.call(mips, on)],
		["raw", func(on): terrain.call(raw, on)],
		["glow_bicubic", func(on): RenderingServer.environment_glow_set_use_bicubic_upscale(on or w.quality == "high")],
		["no_split_blend", func(on): w.sun.directional_shadow_blend_splits = not on],
		["terrain_whole", func(on):
			w.terrain.visible = not on
			whole.visible = on],
		["asis2", func(_on): pass],
	]
	var only: PackedStringArray = String(args.get("only", "")).split(",", false)
	var b: Battle = await _new(int(args.get("hero", "0")), int(args.get("seed", "7")))
	var spots := [["base", 25.0, SimBridge.fountain(0).lerp(Vector2(2400, 2400), 0.18), 1.1],
		["lane", 90.0, Vector2.ZERO, 1.0], ["midfight", 62.0, Vector2(-1, -1), 1.0]]
	spots.sort_custom(func(x, y): return x[1] < y[1])
	for sp: Array in spots:
		_advance(b, maxi(0, int((float(sp[1]) - b.bridge.time()) * 30.0)))
		var at: Vector2 = sp[2]
		if at == Vector2.ZERO:
			at = CameraRig.follow_point(b.me_pos(), 1.0)
		elif at == Vector2(-1, -1):
			at = _hotspot(b)
		_look(b, at, sp[3])
		await _wait(1.0)
		get_tree().paused = true
		await _frames(10)
		for v: Array in variants:
			if not only.is_empty() and not v[0].begins_with("asis") and not only.has(v[0]):
				continue
			v[1].call(true)
			await _frames(10)
			await _snap("%s_%s" % [sp[0], v[0]])
			v[1].call(false)
		get_tree().paused = false

# ------------------------------------------------------------------ hitches

## Pipeline compilations so far: canvas, mesh, surface, draw, specialization.
func _pipelines() -> PackedInt32Array:
	var out := PackedInt32Array()
	for m in [Performance.PIPELINE_COMPILATIONS_CANVAS, Performance.PIPELINE_COMPILATIONS_MESH,
			Performance.PIPELINE_COMPILATIONS_SURFACE, Performance.PIPELINE_COMPILATIONS_DRAW,
			Performance.PIPELINE_COMPILATIONS_SPECIALIZATION]:
		out.append(int(Performance.get_monitor(m)))
	return out

static func _pct(sorted: PackedFloat32Array, q: float) -> float:
	if sorted.is_empty():
		return 0.0
	return sorted[clampi(int(round(q * (sorted.size() - 1))), 0, sorted.size() - 1)]

## A hitch: a frame of at least this many microseconds (measured in whole microseconds,
## so a 33.3 ms frame counts; 30 fps is 33,333).
const HITCH_USEC := 33000

## Frame-time recorder: plays an autopilot match in real time with the camera on the hero,
## as a player sees it, then jumps to the first teamfight (six heroes, else four) and
## records that too, the camera kept on the fight. Every frame over 25 ms, or that compiles
## a pipeline, is logged with what the client did in it (sim ticks, views spawned, models
## instantiated, cues, new nodes, pipeline compiles, script time per section). Summary and spikes go to the file
## given after --hitch; --teamfight SECONDS sets the fight window (default 30, 0 skips it).
## The machine's load (1/5/15-minute load averages and the busiest processes) is sampled
## before and after and written to the same file, so a run on a busy machine shows it.
func _hitch() -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	RenderingServer.viewport_set_measure_render_time(get_viewport().get_viewport_rid(), true)
	var load_start := _machine_load("start")
	var seconds := float(args.get("seconds", "180"))
	var fight_s := float(args.get("teamfight", "30"))
	var path := String(args["hitch"])
	if path.is_empty():
		path = "user://hitch.txt"
	var b: Battle = await _new(int(args.get("hero", "0")), int(args.get("seed", "7")))
	b.rig.follow = true
	await _frames(2)
	var runs := [["match", await _record(b, seconds, Callable())]]
	if fight_s > 0.0 and b.bridge.winner() < 0:
		fight_size = 6
		var found := _until(b, func(bb): return not _heroes_fighting(bb).is_empty(), 1100.0, 10)
		if not found:
			fight_size = 4
			found = _until(b, func(bb): return not _heroes_fighting(bb).is_empty(), 1500.0, 10)
		if found:
			b.rig.follow = false
			var centre := Vector2.ZERO
			var track := func() -> void:
				var g := _heroes_fighting(b)
				if g.is_empty():
					return
				var c := Vector2.ZERO
				for i in g:
					c += _pos(b, i)
				centre = c / g.size()
				_look(b, centre, 1.0)
			track.call()
			# the jump spawns a whole board of views at once: let that settle unrecorded
			await _wait(1.5)
			runs.append(["teamfight", await _record(b, fight_s, track)])
	var load_end := _machine_load("end")
	var lines: Array[String] = []
	lines.append_array(load_start)
	for r in runs:
		lines.append_array(_hitch_summary(r[0], r[1]))
	lines.append_array(load_end)
	lines.append("SYNC attack release: mean %.3f s, max %.3f s over %d releases; cast release: mean %.3f s, max %.3f s over %d wound-up casts" % [
		b.sync_err_sum / maxf(b.sync_err_n, 1), b.sync_err_max, b.sync_err_n,
		b.cast_err_sum / maxf(b.cast_err_n, 1), b.cast_err_max, b.cast_err_n])
	for l in lines:
		print(l)
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f:
		for l in lines:
			f.store_line(l)
		f.store_line("")
		f.store_line("frame, game clock, frame time, main-thread CPU time in the frame (and its share of the frame), process and render CPU of the previous frame, GPU, sim ticks, views spawned, models instantiated, cues, node delta, pipeline compiles, process context switches in the frame (voluntary/involuntary, all threads) | script ms by section, wall/CPU (>= 1 ms wall) | cause tags")
		for r in runs:
			f.store_line("-- %s" % r[0])
			for s in r[1]["spikes"]:
				f.store_line(s)
		f.close()
	print("hitch done: ", ProjectSettings.globalize_path(path))

## Record every frame for `seconds` of real time (or until the match ends). `track`, when
## valid, is called every 15 frames (it keeps the camera on a fight).
func _record(b: Battle, seconds: float, track: Callable) -> Dictionary:
	var vp_rid := get_viewport().get_viewport_rid()
	var frames := PackedFloat32Array()
	var gpus := PackedFloat32Array()
	var stamps := PackedFloat32Array()
	var compiles := 0
	var spikes: Array[String] = []
	var causes := {}
	# worst time per script section over the whole run, and frames with any section > 4 ms
	var section_max := {}
	var cpu_max := {}
	var cpu_sum := {}
	var over4 := 0
	var over4_cpu := 0
	# hitches (HITCH_USEC or longer) with no work the recorder can attribute: no pipeline
	# compile, model instantiation, sim catch-up, heavy script or GPU frame. The recorder
	# can't tell a descheduled main thread from a blocked one or from engine work it
	# doesn't measure, so these stay "unclassified"; how many of them the main thread
	# spent mostly off its CPU is counted alongside, as a hint only.
	var unclassified := 0
	var unclassified_offcpu := 0
	var hitches := 0
	var has_cpu := Perf.has_cpu()
	var csw_prev := SimBridge.context_switches()
	var cpu_prev := SimBridge.thread_cpu_usec()
	var clock0 := b.bridge.time()
	var start := Time.get_ticks_usec()
	var t_prev := start
	var pc_prev := _pipelines()
	var nodes_prev := int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT))
	Perf.take()
	while Time.get_ticks_usec() - start < seconds * 1000000.0 and b.bridge.winner() < 0:
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		var frame_us := now - t_prev
		var ms := frame_us / 1000.0
		t_prev = now
		var csw := SimBridge.context_switches()
		var d_vol := csw[0] - csw_prev[0]
		var d_invol := csw[1] - csw_prev[1]
		csw_prev = csw
		var cpu_now := SimBridge.thread_cpu_usec()
		var cpu_ms := (cpu_now - cpu_prev) / 1000.0
		cpu_prev = cpu_now
		var p := Perf.take()
		var pc := _pipelines()
		var nodes := int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT))
		var d_pc := 0
		var pc_kinds := []
		for k in pc.size():
			var d := pc[k] - pc_prev[k]
			d_pc += d
			if d > 0:
				pc_kinds.append("%s %d" % [["canvas", "mesh", "surface", "draw", "spec"][k], d])
		var d_nodes := nodes - nodes_prev
		pc_prev = pc
		nodes_prev = nodes
		compiles += d_pc
		frames.append(ms)
		gpus.append(RenderingServer.viewport_get_measured_render_time_gpu(vp_rid))
		stamps.append((now - start) / 1000000.0)
		if track.is_valid() and frames.size() % 15 == 0:
			track.call()
		var us: Dictionary = p["usec"]
		var cu: Dictionary = p["cpu"]
		var heavy := false
		var heavy_cpu := false
		for k: String in us:
			var v := int(us[k])
			var c := int(cu.get(k, 0))
			if v > int(section_max.get(k, 0)):
				section_max[k] = v
			if c > int(cpu_max.get(k, 0)):
				cpu_max[k] = c
			cpu_sum[k] = int(cpu_sum.get(k, 0)) + c
			# top-level script sections (the sim tick is Rust, sub-sections hold a "/" or ":")
			var top := k != "sim" and not ("/" in k or ":" in k)
			heavy = heavy or (top and v > 4000)
			heavy_cpu = heavy_cpu or (top and c > 4000)
		over4 += int(heavy)
		over4_cpu += int(heavy_cpu)
		var gpu_now := RenderingServer.viewport_get_measured_render_time_gpu(vp_rid)
		var hitch := frame_us >= HITCH_USEC
		hitches += int(hitch)
		if ms > 25.0 or heavy or d_pc > 0:
			var parts := []
			var script_us := 0
			for k in ["cues", "units", "fx", "hud", "bars"]:
				script_us += int(us.get(k, 0))
			var keys := us.keys()
			keys.sort_custom(func(a, b): return int(us[a]) > int(us[b]))
			for k: String in keys:
				var v := int(us[k])
				if v >= 1000:
					parts.append("%s %.1f/%.1f" % [k, v / 1000.0, int(cu.get(k, 0)) / 1000.0])
			var gpu := RenderingServer.viewport_get_measured_render_time_gpu(vp_rid)
			var rcpu := RenderingServer.viewport_get_measured_render_time_cpu(vp_rid) + RenderingServer.get_frame_setup_time_cpu()
			var proc := Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0
			var tags := []
			if d_pc > 0: tags.append("pipeline compile")
			if int(p["models"]) > 0: tags.append("model instantiate")
			if int(p["ticks"]) > 2: tags.append("sim catch-up")
			if script_us > 8000: tags.append("script > 8 ms")
			elif heavy: tags.append("script section > 4 ms")
			if gpu > 25.0: tags.append("gpu > 25 ms")
			if tags.is_empty():
				tags.append("unclassified")
				if hitch:
					unclassified += 1
					unclassified_offcpu += int(has_cpu and cpu_ms < ms * 0.6)
			if hitch:
				tags.append("HITCH")
			spikes.append("%6d  %s  %6.1f ms  main-thread cpu %5.1f (%3.0f%%)  process %5.1f  render-cpu %5.1f  gpu %5.1f  draws %4d  prims %4dk  ticks %d  views %2d  models %2d  cues %3d  nodes %+4d  pipelines %+d %s  csw %d/%d | %s | %s" % [
				frames.size(), Defs.clock(b.bridge.time()), ms, cpu_ms, 100.0 * cpu_ms / maxf(ms, 0.001), proc, rcpu, gpu,
				Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME),
				Performance.get_monitor(Performance.RENDER_TOTAL_PRIMITIVES_IN_FRAME) / 1000,
				p["ticks"], p["views"], p["models"], p["cues"],
				d_nodes, d_pc, ("(" + ", ".join(pc_kinds) + ")") if not pc_kinds.is_empty() else "",
				d_vol, d_invol, ", ".join(parts), ", ".join(tags)])
			for t in tags:
				if t != "HITCH":
					causes[t] = int(causes.get(t, 0)) + 1
	return {"frames": frames, "gpus": gpus, "stamps": stamps, "compiles": compiles, "spikes": spikes, "causes": causes, "clock0": clock0,
		"clock1": b.bridge.time(), "seconds": (Time.get_ticks_usec() - start) / 1000000.0,
		"section_max": section_max, "over4": over4, "cpu_max": cpu_max, "cpu_sum": cpu_sum, "over4_cpu": over4_cpu,
		"hitches": hitches, "unclassified": unclassified, "unclassified_offcpu": unclassified_offcpu, "has_cpu": has_cpu}

func _hitch_summary(label: String, r: Dictionary) -> Array[String]:
	var frames: PackedFloat32Array = r["frames"]
	var total_s: float = r["seconds"]
	var sorted := frames.duplicate()
	sorted.sort()
	var over20 := 0
	for f in frames:
		over20 += int(f > 20.0)
	var lines: Array[String] = []
	var size := get_viewport().get_texture().get_size()
	lines.append("HITCH %s: %d frames over %.0f s (game %s-%s), %dx%d, quality %s" % [label, frames.size(), total_s,
		Defs.clock(r["clock0"]), Defs.clock(r["clock1"]), size.x, size.y, main.world.quality])
	lines.append("HITCH %s frame ms: p50 %.1f  p90 %.1f  p99 %.1f  max %.1f  avg fps %.1f" % [label, _pct(sorted, 0.5), _pct(sorted, 0.9),
		_pct(sorted, 0.99), sorted[sorted.size() - 1] if not sorted.is_empty() else 0.0, frames.size() / maxf(total_s, 0.001)])
	lines.append("HITCH %s hitches (frames of %d us or more): %d, over 20 ms: %d; pipelines compiled: %d" % [label, HITCH_USEC, r["hitches"], over20, r["compiles"]])
	# GPU time per frame (the viewport's measured render time), overall and per 30 s of
	# the run: a fanless laptop throttles under a long vsync-off run, so it drifts upward
	var gpus: PackedFloat32Array = r["gpus"]
	var stamps: PackedFloat32Array = r["stamps"]
	var gs := gpus.duplicate()
	gs.sort()
	var gsum := 0.0
	for g in gpus:
		gsum += g
	var windows := []
	var w_sum := 0.0
	var w_n := 0
	var w_end := 30.0
	for k in gpus.size():
		if stamps[k] > w_end:
			windows.append("%.1f" % (w_sum / maxf(w_n, 1)))
			w_sum = 0.0
			w_n = 0
			w_end += 30.0
		w_sum += gpus[k]
		w_n += 1
	if w_n > 0:
		windows.append("%.1f" % (w_sum / w_n))
	lines.append("HITCH %s gpu ms: avg %.1f  p50 %.1f  p90 %.1f  p99 %.1f  max %.1f; avg per 30 s: %s" % [label, gsum / maxf(gpus.size(), 1),
		_pct(gs, 0.5), _pct(gs, 0.9), _pct(gs, 0.99), gs[gs.size() - 1] if not gs.is_empty() else 0.0, ", ".join(windows)])
	lines.append("HITCH %s unclassified hitches (no compile, model, sim catch-up, script over 8 ms or GPU over 25 ms to blame): %d%s" % [label, r["unclassified"],
		(", %d of them with the main thread on its CPU under 60%% of the frame (waiting or descheduled: the recorder can't tell which)" % r["unclassified_offcpu"]) if r["has_cpu"] else ""])
	var cl := []
	var causes: Dictionary = r["causes"]
	for k in causes:
		cl.append("%s %d" % [k, causes[k]])
	lines.append("HITCH %s spike causes (frames over 25 ms or with a compile or a heavy script section; tags overlap): %s" % [label, ", ".join(cl) if not cl.is_empty() else "none"])
	var smax: Dictionary = r["section_max"]
	var top := []
	for k: String in ["sim", "cues", "units", "fx", "hud", "bars", "canopy"]:
		top.append("%s %.1f" % [k, int(smax.get(k, 0)) / 1000.0])
	lines.append("HITCH %s worst ms per section in any frame (wall): %s; frames with a script section over 4 ms: %d" % [label, ", ".join(top), r["over4"]])
	if r["has_cpu"]:
		var cmax: Dictionary = r["cpu_max"]
		var ctop := []
		for k: String in ["sim", "cues", "units", "fx", "hud", "bars", "canopy"]:
			ctop.append("%s %.1f" % [k, int(cmax.get(k, 0)) / 1000.0])
		lines.append("HITCH %s worst ms per section in any frame (main-thread CPU): %s; frames with a script section over 4 ms of CPU: %d" % [label, ", ".join(ctop), r["over4_cpu"]])
		var csum: Dictionary = r["cpu_sum"]
		var avg := []
		for k: String in ["sim", "cues", "units", "fx", "hud", "bars", "canopy"]:
			avg.append("%s %.2f" % [k, int(csum.get(k, 0)) / 1000.0 / maxf(frames.size(), 1)])
		lines.append("HITCH %s average ms per frame per section (main-thread CPU): %s" % [label, ", ".join(avg)])
	var subs := []
	var keys := smax.keys()
	keys.sort_custom(func(a, b): return int(smax[a]) > int(smax[b]))
	for k: String in keys:
		if ("/" in k or ":" in k) and int(smax[k]) >= 500 and subs.size() < 12:
			subs.append("%s %.1f" % [k, int(smax[k]) / 1000.0])
	lines.append("HITCH %s worst sub-sections (ms): %s" % [label, ", ".join(subs) if not subs.is_empty() else "none over 0.5"])
	return lines

## The machine's load now, as LOAD lines for the hitch file: wall-clock time, the 1/5/15-
## minute load averages and the processes using the most CPU (a one-second `top` sample
## on macOS, `ps` elsewhere). Run before and after a recording, never during one.
func _machine_load(when: String) -> Array[String]:
	var lines: Array[String] = []
	var stamp := Time.get_datetime_string_from_system(false, true)
	var avg := ""
	var out := []
	if OS.get_name() == "macOS":
		if OS.execute("/usr/sbin/sysctl", ["-n", "vm.loadavg"], out) == 0 and not out.is_empty():
			avg = String(out[0]).replace("{", "").replace("}", "").strip_edges()
	elif FileAccess.file_exists("/proc/loadavg"):
		var parts := FileAccess.get_file_as_string("/proc/loadavg").split(" ", false)
		if parts.size() >= 3:
			avg = "%s %s %s" % [parts[0], parts[1], parts[2]]
	var cores := OS.get_processor_count()
	lines.append("LOAD %s %s: load average 1/5/15 min %s (%d logical CPUs)" % [when, stamp, avg if avg != "" else "unavailable", cores])
	var procs := _top_processes(8)
	lines.append("LOAD %s top CPU: %s" % [when, ", ".join(procs) if not procs.is_empty() else "unavailable"])
	return lines

## The `n` processes using the most CPU now: "name pid N.N%".
func _top_processes(n: int) -> Array[String]:
	var rows: Array[String] = []
	var out := []
	if OS.get_name() == "macOS":
		# two samples a second apart: the second one's %CPU covers that second
		if OS.execute("/usr/bin/top", ["-l", "2", "-s", "1", "-n", str(n), "-o", "cpu", "-stats", "pid,cpu,command"], out) == 0 and not out.is_empty():
			var text := String(out[0])
			var at := text.rfind("PID")
			if at >= 0:
				for line in text.substr(at).split("\n", false).slice(1):
					var f := line.strip_edges().split(" ", false)
					if f.size() >= 3:
						rows.append("%s %s %s%%" % [" ".join(f.slice(2)), f[0], f[1]])
	if rows.is_empty() and OS.execute("ps", ["-Ao", "pcpu=,pid=,comm="], out) == 0 and not out.is_empty():
		var all := []
		for line in String(out[-1]).split("\n", false):
			var f := line.strip_edges().split(" ", false)
			if f.size() >= 3 and f[0].is_valid_float():
				all.append([f[0].to_float(), f[1], " ".join(f.slice(2)).get_file()])
		all.sort_custom(func(a, b): return a[0] > b[0])
		for r in all.slice(0, n):
			rows.append("%s %s %.1f%%" % [r[2], r[1], r[0]])
	return rows

# ------------------------------------------------------------------ smoke

func _smoke() -> int:
	var t0 := Time.get_ticks_msec()
	var b: Battle = main.start_battle(int(args.get("hero", "0")), false, int(args.get("seed", "11")))
	b.bridge.set_autopilot(true)
	# wait for the load with a deadline: a stalled load fails the smoke and says where it
	# stopped (card progress) instead of leaving the run hanging
	var lt := Time.get_ticks_msec()
	var lf := Engine.get_process_frames()
	while b.loading and Time.get_ticks_msec() - lt < 240000:
		await get_tree().process_frame
	if b.loading:
		var card = b._loading_screen
		print("SMOKE FAIL: the match never finished loading in %d s (%d frames; card %s, progress %.2f, bar %.2f)" % [
			(Time.get_ticks_msec() - lt) / 1000, Engine.get_process_frames() - lf,
			"up" if card else "none", card.progress if card else -1.0, card._bar if card else -1.0])
		return 1
	b.fixed_step = 0.5
	b.max_steps = 20
	var frames := 0
	var vp := get_viewport().get_visible_rect().size
	# 60 minutes: about one bot match in fifty runs past 45 (docs/balance.md)
	while b.bridge.winner() < 0 and b.bridge.time() < 3600.0:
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
				# the shop's own paths: pick an item on each tab, set it as the goal, quick-buy
				var tab: Array = Hud.tab_items(frames / 40 % Hud.shelf_count())
				b.hud.pick_item(tab[frames / 120 % tab.size()])
				b.toggle_goal(b.hud._shop_pick)
				b.quick_buy()
			9:
				b.toggle_shop()
			11:
				b.use_slot(frames / 40 % 6, vp * 0.5 + Vector2(80, 0))
			27:
				b.courier(frames / 40 % 5 != 4)
			29:
				# now and then the player's own Lodestar Scroll: T, then a click on the
				# minimap by the fountain (refused while it recharges or when too close)
				if frames % 1200 == 29:
					b.begin_tp_aim()
					if b.aim_tp:
						b.minimap_click(SimBridge.fountain(0), MOUSE_BUTTON_LEFT)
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
			35:
				b.drink_pearl()
	if b.paused:
		b.set_paused(false)
	await _frames(3)
	var w := b.bridge.winner()
	var end_ok := await _smoke_ending(b) if w >= 0 else false
	print("SMOKE %s winner=%d time=%s score=%s frames=%d views=%d wall=%.1fs" % [
		"OK" if w >= 0 and end_ok else "FAIL", w, Defs.clock(b.bridge.time()), b.bridge.score(), frames,
		b.units.views.size(), (Time.get_ticks_msec() - t0) / 1000.0])
	print("SMOKE sync: attack release mean %.3f s over %d; cast release mean %.3f s, max %.3f s over %d wound-up casts" % [
		b.sync_err_sum / maxf(b.sync_err_n, 1), b.sync_err_n, b.cast_err_sum / maxf(b.cast_err_n, 1), b.cast_err_max, b.cast_err_n])
	if b.audio and not b.audio.muted:
		# (--sound) what the player would have heard: hero lines, announcer lines, music states
		var keys: Array = b.audio.stats.keys()
		keys.sort()
		print("SMOKE audio: " + ", ".join(keys.map(func(k): return "%s %d" % [k, b.audio.stats[k]])))
	var landed := b.bridge.tp_landed()
	print("SMOKE teleports: Lodestar Scrolls read to the end: Dawn %d, Dusk %d" % [landed[0], landed[1]])
	var slain: PackedFloat32Array = b.jungle.get("slain", PackedFloat32Array())
	print("SMOKE jungle: %d views built outside their pools %s; Tharvok slain %d times%s" % [
		b.units.unpooled, b.units.unpooled_by, slain.size() / 2, (" (first at %s)" % Defs.clock(slain[0])) if slain.size() > 0 else ""])
	return 0 if w >= 0 and end_ok else 1

## The ending, watched frame by frame once a core has fallen: player input is off, the
## camera closes on the fallen core while its collapse plays (its view keeps animating),
## the results wait out Battle.FINALE, then input comes back for the results panel.
func _smoke_ending(b: Battle) -> bool:
	var core := b.finale_core
	if core < 0:
		print("SMOKE ending: no fallen core found")
		return false
	var cb := core * Defs.U_STRIDE
	var want := CameraRig.follow_point(Vector2(b.cur[cb + Defs.U_X], b.cur[cb + Defs.U_Y]), b.rig.zoom)
	var d0 := b.rig.focus.distance_to(want)
	var early := false
	var input_on := false
	var t := Time.get_ticks_msec()
	while not b.ended and Time.get_ticks_msec() - t < 8000:
		early = early or b.hud._end != 0
		input_on = input_on or b.input_enabled
		await get_tree().process_frame
	var waited := (Time.get_ticks_msec() - t) / 1000.0
	# the rig keeps its focus off the map edge: a corner core is reached as near as that allows
	var at := b.rig.focus
	b.rig.focus = want
	b.rig._clamp()
	var reach := b.rig.focus
	b.rig.focus = at
	var d1 := at.distance_to(reach)
	var v := b.units.view(core)
	var dying := v.dying if v else 0.0
	await _frames(2)
	var ok := b.ended and b.hud._end != 0 and not early and not input_on and b.input_enabled \
		and d1 < 60.0 and dying > Battle.FINALE * 0.6 and is_zero_approx(b.overlay.canvas.modulate.a)
	print("SMOKE ending %s: %s core fell; orders off through the finale (%s), camera %.0f -> %.0f units from it (%.0f short of the core where the map edge stops it), collapse played %.1f s, bar opacity %.2f, results after %.1f s more (shown early %s)" % [
		"OK" if ok else "FAIL", Defs.TEAM_NAME[1 - b.bridge.winner()], not input_on, d0, d1,
		reach.distance_to(want), dying, b.overlay.canvas.modulate.a, waited, early])
	return ok
