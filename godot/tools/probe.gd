extends SceneTree
## Headless regression probe for the client and bridge fixes of critic round 1 (findings
## 1-5). Run it after `sh godot/build.sh`:
##
##   godot --headless --path godot -s tools/probe.gd
##
## Prints one PROBE line per check and exits non-zero when any check fails.
##   casts   every player cast reaches take_spawned() after its wind-up, tagged, and only once
##   shop    only an item row buys, and only on a right-click or a double-click; upgrade
##           rows (shop 6-11) pick and buy the same way
##   hidden  F_HIDDEN enemies can't be picked, hovered, targeted or seen on the minimap
##   aim     a unit-target aim at a creep's centre takes that creep; heroes win near ties
##   camera  650 units all round the hero stay on screen and clear of the HUD at the
##           default zoom and fully zoomed out, at 16:9 and 16:10
##   select  a left click selects (no order), Esc clears, a left click with a spell armed
##           casts it; unit_info() for the inspect panel; hero_state() console stats;
##           a right click on an inventory slot arms a sale and a second one sells
##   canopy  a tree whose canopy hides part of a hero (the player, or an enemy hero up
##           the screen or off to the side) from the default camera fades, including trees
##           2-3.5 m south of the hero; trees north of an enemy hero don't
##   fog     the critic's round-3 match (hero 8, seed 7, bots): no enemy level-up, deny,
##           creep or summon death or spell effect the player's team couldn't see reaches
##           the client; an enemy hero falling in the fog arrives as news only
##   items   the active items' shop rows (shop 12-14) sit in the Armory clear of the console
##           and buy one copy each; Z/X/C use them with cooldowns in hero_state(); the
##           Gloamwell rises on schedule with public cues and the shrine() state the HUD reads

var fails := 0

func _init() -> void:
	call_deferred("_run")

func _check(name: String, ok: bool, detail: String) -> void:
	print("PROBE %-7s %s  %s" % [name, "PASS" if ok else "FAIL", detail])
	if not ok:
		fails += 1

func _run() -> void:
	_casts()
	_shop()
	_hidden_pick()
	_aim_and_hidden_target()
	_camera()
	_select()
	_canopy()
	_fog()
	_items()
	print("PROBE done: %d failed" % fails)
	quit(1 if fails > 0 else 0)

# ------------------------------------------------------------------ 1: player casts

func _casts() -> void:
	# the critic's trials: [hero, slot], cast at a point in front of the Dawn base.
	# Spells have a cast point (wind-up), so the visual arrives on the tick the spell
	# goes off: collect take_spawned() through the wind-up and require the cast's
	# effect to arrive tagged with hero and slot, and each effect to arrive only once.
	for trial in [[0, 0], [1, 0], [2, 0], [4, 1], [7, 2], [8, 2], [9, 1]]:
		var h: int = trial[0]
		var slot: int = trial[1]
		var g := SimBridge.new()
		g.new_match(h, false, 7)
		g.learn(slot)
		var cast := g.cast(slot, 480.0, 4200.0)
		var batches: Array = [g.take_spawned()]
		for t in 45:
			g.tick()
			batches.append(g.take_spawned())
		var first_tick := -1
		var first := PackedFloat32Array()
		var dup := 0
		var seen: Array = []
		for bi in batches.size():
			var b: PackedFloat32Array = batches[bi]
			for k in range(0, b.size(), Defs.E_STRIDE):
				var key := [b[k], b[k + 2], b[k + 3], b[k + 4], b[k + 5], b[k + 8]]
				if key in seen:
					dup += 1
				seen.append(key)
				if first_tick < 0 and int(b[k + 9]) == h and int(b[k + 10]) == slot:
					first_tick = bi
					first = b.slice(k, k + Defs.E_STRIDE)
		var tagged := first.size() > 0 and int(first[11]) == 0
		_check("casts", cast and tagged and dup == 0,
			"%s: cast=%s tagged effect after %d ticks (%.2f s wind-up) kind=%d, repeated=%d" % [
				SimBridge.spells(h)[slot][0], cast, first_tick, first_tick / 30.0,
				int(first[0]) if first.size() > 0 else -1, dup])

# ------------------------------------------------------------------ 2: shop clicks

func _click(hud: Hud, at: Vector2, button := MOUSE_BUTTON_LEFT, double := false) -> void:
	var e := InputEventMouseButton.new()
	e.button_index = button
	e.pressed = true
	e.double_click = double
	e.position = at
	e.global_position = at
	hud._input(e)

func _shop() -> void:
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(8, false, 7)
	b.bridge.fast_forward(30 * 400)
	b.shop_items = SimBridge.shop()
	b.stats = b.bridge.hero_state(0)
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	root.add_child(b)
	b.toggle_shop()
	hud.rects = Hud.shop_rects(Vector2(1920, 1080))
	var panel: Rect2 = hud.rects["shop_panel"]
	var row := func(i: int) -> Rect2: return hud.rects["shop_row%d" % i]
	var gold := func() -> int: return int(b.bridge.hero_state(0)["gold"])
	var g0: int = gold.call()
	var misses := {
		"heading": panel.position + Vector2(100, 35),
		"title bar right": panel.position + Vector2(panel.size.x - 40, 50),
		"gap between rows": Vector2(row.call(0).get_center().x, row.call(0).end.y + 4),
		"below the last row": Vector2(panel.get_center().x, panel.end.y - 10),
	}
	for what: String in misses:
		_click(hud, misses[what])
		_click(hud, misses[what], MOUSE_BUTTON_RIGHT)
		_click(hud, misses[what], MOUSE_BUTTON_LEFT, true)
		_check("shop", gold.call() == g0, "left, right and double click on the %s: gold %d -> %d" % [what, g0, gold.call()])
	_click(hud, row.call(0).get_center())
	_check("shop", gold.call() == g0 and hud._shop_pick == 0,
		"single left click on Ember Blade picks the row without buying: gold %d -> %d" % [g0, gold.call()])
	var cost3 := int(b.shop_items[3][2])
	_click(hud, row.call(3).get_center(), MOUSE_BUTTON_RIGHT)
	var g1: int = gold.call()
	_check("shop", g1 == g0 - cost3, "right click on Swift Boots buys it: gold %d -> %d (cost %d)" % [g0, g1, cost3])
	var cost2 := int(b.shop_items[2][2])
	_click(hud, row.call(2).get_center())
	_click(hud, row.call(2).get_center(), MOUSE_BUTTON_LEFT, true)
	var g2: int = gold.call()
	_check("shop", g2 == g1 - cost2, "double click on Focus Prism buys it once: gold %d -> %d (cost %d)" % [g1, g2, cost2])
	# upgrades: their rows share the layout and the click rules. Galeborne Greaves uses the
	# Swift Boots bought above, so it costs its full price minus the boots.
	var up := 9
	var waited := 0
	while gold.call() < b.bridge.price(up) and waited < 40:
		b.bridge.fast_forward(30 * 30)
		waited += 1
	var count := func(k: int) -> int: return (b.bridge.hero_state(0)["items"] as PackedInt32Array)[k]
	var g3: int = gold.call()
	var price: int = b.bridge.price(up)
	_check("shop", hud.rects.has("shop_row%d" % up) and hud.rects.has("upgrade_panel") and price < int(b.shop_items[up][2]),
		"upgrade rows share Hud.shop_rects: shop_row%d in layout, Galeborne Greaves costs %d of %d with Swift Boots held" % [up, price, int(b.shop_items[up][2])])
	_click(hud, row.call(up).get_center())
	_check("shop", gold.call() == g3 and hud._shop_pick == up and count.call(up) == 0,
		"single left click on Galeborne Greaves picks the upgrade row without buying: gold %d -> %d, pick %d" % [g3, gold.call(), hud._shop_pick])
	_click(hud, row.call(up).get_center(), MOUSE_BUTTON_RIGHT)
	var g4: int = gold.call()
	_check("shop", g4 == g3 - price and count.call(up) == 1 and count.call(3) == 0,
		"right click on Galeborne Greaves buys the upgrade: gold %d -> %d (price %d), greaves %d, boots left %d" % [g3, g4, price, count.call(up), count.call(3)])
	# sell the greaves back (half price) so the next upgrade is affordable before the
	# idle player's match ends
	b.sell(up)
	var up2 := 8
	while gold.call() < b.bridge.price(up2) and waited < 160:
		b.bridge.fast_forward(30 * 30)
		waited += 1
	var g5: int = gold.call()
	var price2: int = b.bridge.price(up2)
	_click(hud, row.call(up2).get_center())
	_click(hud, row.call(up2).get_center(), MOUSE_BUTTON_LEFT, true)
	_check("shop", gold.call() == g5 - price2 and count.call(up2) == 1,
		"double click on Duskglass Diadem (Focus Prism held) buys the upgrade once: gold %d -> %d (price %d)" % [g5, gold.call(), price2])
	b.free()

# ------------------------------------------------------------------ 3: hidden enemies

func _hidden_pick() -> void:
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	var units := UnitLayer.new()
	view.add_child(units)
	var enemy := UnitView.new()
	enemy.team = 1
	enemy.alive = true
	units.add_child(enemy)
	units.by_index = [null, enemy]
	var cur := PackedFloat32Array()
	cur.resize(2 * Defs.U_STRIDE)
	var b := Defs.U_STRIDE
	cur[b + Defs.U_TEAM] = 1
	cur[b + Defs.U_HP] = 123
	var hero := Vector2(2400, 2400)
	cam.global_transform = CameraRig.view_at(Defs.w(hero.x, hero.y + CameraRig.FOLLOW_OFFSET), 1.0)
	enemy.global_position = Defs.w(hero.x + 150, hero.y)
	var feet := cam.unproject_position(enemy.global_position)
	var chest := cam.unproject_position(enemy.global_position + Vector3(0, 1.0, 0))
	for hidden in [false, true]:
		cur[b + Defs.U_FLAGS] = Defs.F_ALIVE | (Defs.F_HIDDEN if hidden else 0)
		var at_feet := units.pick(cam, feet, cur, 0)
		var at_chest := units.pick(cam, chest, cur, 0)
		var on_map := Hud.minimap_shows(cur, b)
		if hidden:
			_check("hidden", at_feet == -1 and at_chest == -1 and not on_map,
				"F_HIDDEN enemy: pick at feet %d, at chest %d, on minimap %s" % [at_feet, at_chest, on_map])
		else:
			_check("hidden", at_feet == 1 and at_chest == 1 and on_map,
				"same enemy visible (control): pick at feet %d, at chest %d, on minimap %s" % [at_feet, at_chest, on_map])
	view.free()

# ------------------------------------------------------------------ 4: aim magnetism

func _aim_and_hidden_target() -> void:
	# Morwen (Q: unit target, 700 reach) on autopilot, as in the critic's probe
	var g := SimBridge.new()
	g.new_match(8, false, 7)
	g.set_autopilot(true)
	var creep_cases := 0
	var creep_bad := 0
	var worst := ""
	var tie_cases := 0
	var tie_bad := 0
	var hidden_cases := 0
	var hidden_bad := 0
	var st := Defs.U_STRIDE
	for it in range(30 * 600):
		g.tick()
		g.take_cues()
		g.take_spawned()
		if it % 15 != 0:
			continue
		var u := g.units()
		if u[Defs.U_HP] <= 0.0:
			continue
		var me := Vector2(u[Defs.U_X], u[Defs.U_Y])
		var n := u.size() / st
		for j in range(24, n):
			var o := j * st
			if u[o + Defs.U_HP] <= 0.0 or int(u[o + Defs.U_TEAM]) != 1 or int(u[o + Defs.U_KIND]) > Defs.K_RANGED:
				continue
			var cp := Vector2(u[o + Defs.U_X], u[o + Defs.U_Y])
			if me.distance_to(cp) > 690.0:
				continue
			# only the interesting aims: an enemy hero within 260 of the creep
			var near_hero := 1e9
			for h in range(5, 10):
				var q := h * st
				if u[q + Defs.U_HP] > 0.0 and int(u[q + Defs.U_FLAGS]) & Defs.F_HIDDEN == 0:
					near_hero = minf(near_hero, cp.distance_to(Vector2(u[q + Defs.U_X], u[q + Defs.U_Y])))
			if near_hero > 260.0:
				continue
			creep_cases += 1
			var pick := g.preview_target(0, cp.x, cp.y)
			var ok := pick == j or (pick >= 5 and pick < 10 and near_hero < 50.0)
			if not ok:
				creep_bad += 1
				if worst == "":
					worst = " (first miss at %s: picked %d, hero %.0f units off)" % [Defs.clock(g.time()), pick, near_hero]
		# near tie: aim straight at an enemy hero with an enemy creep close by
		for h in range(5, 10):
			var q := h * st
			if u[q + Defs.U_HP] <= 0.0:
				continue
			var hp := Vector2(u[q + Defs.U_X], u[q + Defs.U_Y])
			if me.distance_to(hp) > 690.0:
				continue
			if int(u[q + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
				hidden_cases += 1
				var pick := g.preview_target(0, hp.x, hp.y)
				hidden_bad += int(pick == h)
				continue
			var creep_near := false
			for j in range(24, n):
				var o := j * st
				if u[o + Defs.U_HP] > 0.0 and int(u[o + Defs.U_TEAM]) == 1 and hp.distance_to(Vector2(u[o + Defs.U_X], u[o + Defs.U_Y])) < 120.0:
					creep_near = true
					break
			if creep_near:
				tie_cases += 1
				tie_bad += int(g.preview_target(0, hp.x, hp.y) != h)
	_check("aim", creep_cases > 0 and creep_bad == 0,
		"aim at the centre of a creep with an enemy hero within 260: %d of %d took the creep (or a hero under 50 units off)%s" % [creep_cases - creep_bad, creep_cases, worst])
	_check("aim", tie_cases > 0 and tie_bad == 0,
		"aim at an enemy hero with an enemy creep within 120: %d of %d took the hero" % [tie_cases - tie_bad, tie_cases])
	_check("hidden", hidden_bad == 0,
		"aim at an F_HIDDEN enemy hero in reach: %d of %d aims targeted it (sim preview_target)" % [hidden_bad, hidden_cases])

# ------------------------------------------------------------------ 6: select, inspect, sell

func _key(b: Battle, key: Key) -> void:
	var e := InputEventKey.new()
	e.physical_keycode = key
	e.pressed = true
	b._unhandled_input(e)

func _select() -> void:
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(0, false, 7)
	b.bridge.learn(0)
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	b.spells = SimBridge.spells(0)
	b.shop_items = SimBridge.shop()
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	var rig := CameraRig.new()
	rig.cam = cam
	b.rig = rig
	var units := UnitLayer.new()
	view.add_child(units)
	b.units = units
	root.add_child(b)
	# the Dusk outer tower and inner tower of the first lane, the Dusk core, the Dawn core
	var st := Defs.U_STRIDE
	var n := b.cur.size() / st
	var find := func(kind: int, team: int, tier: int) -> int:
		for i in n:
			if int(b.cur[i * st + Defs.U_KIND]) == kind and int(b.cur[i * st + Defs.U_TEAM]) == team \
					and (tier < 0 or int(b.cur[i * st + Defs.U_TIER]) == tier):
				return i
		return -1
	var outer: int = find.call(Defs.K_TOWER, 1, 0)
	var inner: int = find.call(Defs.K_TOWER, 1, 1)
	var core1: int = find.call(Defs.K_CORE, 1, -1)
	var core0: int = find.call(Defs.K_CORE, 0, -1)
	# stand-in views: the enemy tower right of the screen centre, our core left of it
	var hero := Vector2(2400, 2400)
	cam.global_transform = CameraRig.view_at(Defs.w(hero.x, hero.y + CameraRig.FOLLOW_OFFSET), 1.0)
	units.by_index.resize(n)
	var place := func(i: int, team: int, kind: int, dx: float) -> Vector2:
		var v := UnitView.new()
		v.team = team
		v.kind = kind
		v.alive = true
		units.add_child(v)
		units.by_index[i] = v
		v.global_position = Defs.w(hero.x + dx, hero.y)
		return cam.unproject_position(v.global_position + Vector3(0, 1.0, 0))
	var at_enemy: Vector2 = place.call(outer, 1, Defs.K_TOWER, 260.0)
	var at_ally: Vector2 = place.call(core0, 0, Defs.K_CORE, -260.0)
	var me0 := Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y])
	var left := func(at: Vector2) -> void:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = true
		e.position = at
		e.global_position = at
		b._unhandled_input(e)
	left.call(at_enemy)
	for t in 15:
		b.bridge.tick()
	b.cur = b.bridge.units()
	var moved := Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y]).distance_to(me0)
	_check("select", b.selected == outer and moved < 1.0 and int(b.cur[Defs.U_TGT]) < 0,
		"left click on the enemy tower selects it without an order: selected %d (tower %d), hero moved %.0f, target %d" % [
			b.selected, outer, moved, int(b.cur[Defs.U_TGT])])
	_key(b, KEY_ESCAPE)
	_check("select", b.selected == -1, "Esc clears the selection: selected %d" % b.selected)
	left.call(at_enemy)
	b.aim_slot = 0
	left.call(at_ally)
	for t in 20:
		b.bridge.tick()
	b.cur = b.bridge.units()
	var cd: PackedFloat32Array = b.bridge.hero_state(0)["cd"]
	_check("select", b.aim_slot == -1 and cd[0] > 0.0 and b.selected == outer,
		"left click with Q armed casts it (selection kept): aim %d, Q cooldown %.1f, selected %d" % [b.aim_slot, cd[0], b.selected])
	# the inspect panel's data
	var ui_o: Dictionary = b.bridge.unit_info(outer)
	var ui_i: Dictionary = b.bridge.unit_info(inner)
	var ui_c: Dictionary = b.bridge.unit_info(core1)
	var keys := ["kind", "team", "level", "hp", "max_hp", "mana", "max_mana", "damage", "range", "speed",
		"attack_speed", "armor", "respawn", "tier", "owner", "invulnerable", "status"]
	var missing := keys.filter(func(k): return not ui_o.has(k))
	var title: Array = hud._unit_title(ui_o, Defs.K_TOWER, 1, false)
	var state: Array = hud._unit_state(ui_i, Defs.K_TOWER, float(ui_i["hp"]))
	_check("select", missing.is_empty() and not bool(ui_o["invulnerable"]) and bool(ui_i["invulnerable"])
			and bool(ui_c["invulnerable"]) and String(title[0]) == "Dusk outer tower" and String(state[0]).begins_with("Protected"),
		"unit_info: missing %s, outer protected %s, inner %s, core %s, title \"%s\", inner line \"%s\"" % [
			missing, ui_o["invulnerable"], ui_i["invulnerable"], ui_c["invulnerable"], title[0], state[0]])
	var hs: Dictionary = b.bridge.hero_state(0)
	var tot: PackedFloat32Array = hs.get("cd_total", PackedFloat32Array())
	var stat_keys := ["assists", "ap", "cdr", "lifesteal", "attack_speed", "armor", "cd_total"]
	var stat_missing := stat_keys.filter(func(k): return not hs.has(k))
	_check("select", stat_missing.is_empty() and tot.size() == 4 and absf(tot[0] - float(b.spells[0][3])) < 0.01,
		"hero_state console stats: missing %s, Q cooldown total %.2f (base %.2f, no CDR)" % [
			stat_missing, tot[0] if tot.size() > 0 else -1.0, float(b.spells[0][3])])
	# inventory: right click arms the sale, a second one sells
	b.bridge.fast_forward(30 * 200)
	b.bridge.buy(0)
	b.stats = b.bridge.hero_state(0)
	var items: PackedInt32Array = b.stats["items"]
	var g0 := int(b.stats["gold"])
	hud.rects = {"inv0": Rect2(1500, 950, 62, 62)}
	_click(hud, Vector2(1531, 981), MOUSE_BUTTON_RIGHT)
	var after1: PackedInt32Array = b.bridge.hero_state(0)["items"]
	var armed := hud._sell_slot == 0 and after1[0] == items[0]
	_click(hud, Vector2(1531, 981), MOUSE_BUTTON_RIGHT)
	var hs2: Dictionary = b.bridge.hero_state(0)
	var after2: PackedInt32Array = hs2["items"]
	_check("select", items[0] == 1 and armed and after2[0] == 0 and int(hs2["gold"]) == g0 + SimBridge.sell_value(0),
		"right click on an inventory slot: held %d, first click armed %s (kept %d), second sold (left %d, gold %d -> %d, +%d)" % [
			items[0], armed, after1[0], after2[0], g0, int(hs2["gold"]), SimBridge.sell_value(0)])
	b.queue_free()
	view.queue_free()

# ------------------------------------------------------------------ 5: camera framing

func _camera() -> void:
	for size: Vector2i in [Vector2i(1920, 1080), Vector2i(1920, 1200)]:
		var view := SubViewport.new()
		view.size = size
		root.add_child(view)
		var cam := Camera3D.new()
		view.add_child(cam)
		cam.current = true
		cam.fov = CameraRig.FOV
		var vp := Vector2(size)
		var covered := Hud.covered_rects(vp)
		var screen := Rect2(Vector2(4, 4), vp - Vector2(8, 8))
		for z in [CameraRig.ZMIN, 1.0, CameraRig.ZMAX]:
			var hero := Vector2(2400, 2400)
			var focus := CameraRig.follow_point(hero, z)
			cam.global_transform = CameraRig.view_at(Defs.w(focus.x, focus.y), z)
			var worst := 1e9
			var worst_dir := ""
			for k in 32:
				var a := TAU * k / 32.0
				var p := hero + Vector2(sin(a), -cos(a)) * 650.0
				var s := cam.unproject_position(Defs.w(p.x, p.y))
				# clearance: pixels to the nearest screen edge or HUD panel (negative: hidden)
				var c := minf(minf(s.x - screen.position.x, screen.end.x - s.x), minf(s.y - screen.position.y, screen.end.y - s.y))
				for r in covered:
					if r.has_point(s):
						c = minf(c, -minf(minf(s.x - r.position.x, r.end.x - s.x), minf(s.y - r.position.y, r.end.y - s.y)))
					else:
						c = minf(c, s.distance_to(s.clamp(r.position, r.end)))
				if c < worst:
					worst = c
					worst_dir = "%d°" % roundi(rad_to_deg(a))
			var hs := cam.unproject_position(Defs.w(hero.x, hero.y))
			var north := cam.unproject_position(Defs.w(hero.x, hero.y - 650))
			var south := cam.unproject_position(Defs.w(hero.x, hero.y + 650))
			var line := "%dx%d zoom %.2f: hero y %.0f, 650 north y %.0f, 650 south y %.0f (console top %.0f); tightest of 32 directions %s, %.0f px clear" % [
				size.x, size.y, z, hs.y, north.y, south.y, Hud.console_rect(vp).position.y, worst_dir, worst]
			if z < 1.0:
				print("PROBE camera info  " + line)
			else:
				_check("camera", worst > 0.0, line)
		view.free()

# ------------------------------------------------------------------ round 2: canopy fade

## The canopy fade against an oracle: segments from a hero's shins, waist and chest to the
## default camera, tested against the canopy triangles (local y >= 2 m, where the foliage
## shader dithers) of the tree's real mesh. Heroes stand 2-3.5 m north of sampled trees
## (the tree is south of them, toward the camera); the camera follows the player, or the
## player stands 520 units south of (enemy up the screen) or 700 west of the hero.
func _canopy() -> void:
	var world := World.new()
	root.add_child(world)
	world.build()
	var fade := world.canopy_fade
	var hulls := {}
	var hidden := func(id: int, feet: Vector3, chest: float, eye: Vector3) -> bool:
		var mmi: MultiMeshInstance3D = fade.chunks[fade.chunk_of[id]][0]
		var mesh := mmi.multimesh.mesh
		if not hulls.has(mesh):
			var faces := mesh.get_faces()
			var top := PackedVector3Array()
			# the crown: a forged tree's mesh says where it starts (Forest.bake)
			var from: float = mesh.get_meta("canopy_from", 2.0)
			for f in range(0, faces.size(), 3):
				if faces[f].y >= from and faces[f + 1].y >= from and faces[f + 2].y >= from:
					top.append_array([faces[f], faces[f + 1], faces[f + 2]])
			var tm := TriangleMesh.new()
			tm.create_from_faces(top)
			hulls[mesh] = tm
		var inv := (mmi.get_meta("xforms")[fade.inst[id]] as Transform3D).affine_inverse()
		for h: float in [0.3, 0.3 + (chest - 0.3) * 0.5, chest]:
			var a := feet + Vector3.UP * h
			if not (hulls[mesh] as TriangleMesh).intersect_segment(inv * a, inv * eye).is_empty():
				return true
		return false
	# every 23rd tree inside the playable square
	var trees := []
	for id in fade.cx.size():
		var sx: float = fade.cx[id] / Defs.S
		var sy: float = fade.cz[id] / Defs.S
		if id % 23 == 0 and sx > 300.0 and sx < Defs.SIZE - 300.0 and sy > 300.0 and sy < Defs.SIZE - 300.0:
			trees.append(id)
	var chest := minf(2.0 * 0.55, 1.6)
	var cases := [["player", Vector2.ZERO], ["enemy hero up the screen", Vector2(0, 520)], ["enemy hero to the side", Vector2(-700, 0)]]
	var calls := 0
	var t0 := Time.get_ticks_usec()
	for c: Array in cases:
		var player: bool = c[0] == "player"
		var by_d := []
		var misses := 0
		var hides_n := 0
		var fades_n := 0
		for d in [2.0, 2.5, 3.0, 3.5]:
			var hides := 0
			var fades := 0
			for id: int in trees:
				var hero := Vector2(fade.cx[id], fade.cz[id] - d) / Defs.S
				var me: Vector2 = hero + c[1]
				var focus := CameraRig.follow_point(me, 1.0)
				var eye := CameraRig.view_at(world.at(focus.x, focus.y), 1.0).origin
				var feet := world.at(hero.x, hero.y)
				var out := {}
				fade.covering(feet, chest, eye, player, out)
				calls += 1
				if hidden.call(id, feet, chest, eye):
					hides += 1
					if out.has(id):
						fades += 1
					else:
						misses += 1
			by_d.append("%.1f m: %d of %d" % [d, fades, hides])
			hides_n += hides
			fades_n += fades
		_check("canopy", misses == 0 and hides_n > 0, "%s: trees 2-3.5 m south that hide the hero fade (%s; %d sampled trees per distance)" % [
			c[0], ", ".join(by_d), trees.size()])
	# an enemy hero's own back: canopies 2.5-3.5 m north of it (away from the camera) stay solid
	var wrong := 0
	var total := 0
	for d in [2.5, 3.0, 3.5]:
		for id: int in trees:
			var hero := Vector2(fade.cx[id], fade.cz[id] + d) / Defs.S
			var focus := CameraRig.follow_point(hero + Vector2(0, 520), 1.0)
			var eye := CameraRig.view_at(world.at(focus.x, focus.y), 1.0).origin
			var out := {}
			fade.covering(world.at(hero.x, hero.y), chest, eye, false, out)
			calls += 1
			total += 1
			if out.has(id) and not hidden.call(id, world.at(hero.x, hero.y), chest, eye):
				wrong += 1
	_check("canopy", wrong == 0, "enemy hero: trees 2.5-3.5 m north of it that don't hide it stay solid: %d of %d faded" % [wrong, total])
	var us := Time.get_ticks_usec()
	for k in 200:
		var id: int = trees[k % trees.size()]
		fade.covering(Vector3(fade.cx[id], fade.cy[id] - 2.0, fade.cz[id] - 2.5), chest, Vector3(fade.cx[id], 30, fade.cz[id] + 20), false, {})
	print("PROBE canopy info  covering() %.1f us a unit (headless, 200 calls); %d checks run" % [(Time.get_ticks_usec() - us) / 200.0, calls])
	world.free()

# ------------------------------------------------------------------ round 3: fog leaks

func _fog() -> void:
	# The critic's measurement: every cue and spawned effect the client receives, checked
	# against the player's team's sight at the tick it arrives.
	var g := SimBridge.new()
	g.new_match(8, false, 7)
	g.set_autopilot(true)
	var n := SimBridge.vision_size()
	var cell := SimBridge.vision_cell()
	var counts := {"level": 0, "deny": 0, "death": 0, "hero": 0, "effect": 0}
	var leaks := {"level": 0, "deny": 0, "death": 0, "hero": 0, "effect": 0}
	var t0 := Time.get_ticks_msec()
	while g.winner() < 0 and g.time() < 1500.0:
		g.tick()
		var c := g.take_cues()
		var s := g.take_spawned()
		if c.is_empty() and s.is_empty():
			continue
		var grid := g.vision_grid()
		var u := g.units()
		var sees := func(p: Vector2) -> bool:
			return grid[clampi(int(p.y / cell), 0, n - 1) * n + clampi(int(p.x / cell), 0, n - 1)] != 0
		for b in range(0, c.size(), Defs.C_STRIDE):
			var t := int(c[b])
			var a := int(c[b + 4])
			if t not in [Defs.Cue.LEVEL_UP, Defs.Cue.DENY, Defs.Cue.DEATH]:
				continue
			if int(u[a * Defs.U_STRIDE + Defs.U_TEAM]) != 1:
				continue
			var p := Vector2(c[b + 2], c[b + 3])
			var key := ""
			if t == Defs.Cue.LEVEL_UP:
				key = "level"
			elif t == Defs.Cue.DENY:
				key = "deny"
			elif a < 10:
				key = "hero"
			elif a >= 24:
				key = "death"
			if key == "":
				continue
			counts[key] += 1
			var fogged: bool = not sees.call(p) or (key == "level" and int(u[a * Defs.U_STRIDE + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0)
			# a hero's death in the fog may arrive only as news (no position to show)
			if fogged and not (key == "hero" and c[b + Defs.C_NEWS] == 1.0):
				leaks[key] += 1
		for b in range(0, s.size(), Defs.E_STRIDE):
			if int(s[b + 1]) != 1:
				continue
			counts["effect"] += 1
			if not sees.call(Vector2(s[b + 2], s[b + 3])) and not sees.call(Vector2(s[b + 4], s[b + 5])):
				leaks["effect"] += 1
	var ok := true
	for k in leaks:
		ok = ok and leaks[k] == 0
	_check("fog", ok and counts["level"] > 0 and counts["effect"] > 0,
		"%.0f s of hero 8 seed 7 in %d ms: enemy cues and effects the client got %s, of them out of sight %s" % [
			g.time(), Time.get_ticks_msec() - t0, counts, leaks])

# ------------------------------------------------------------------ items and the Gloamwell

func _items() -> void:
	var act := SimBridge.active_items()
	_check("items", act == PackedInt32Array([12, 13, 14]) and SimBridge.shop().size() == 15,
		"active items are shop 12-14 of %d: %s" % [SimBridge.shop().size(), act])
	# layout: the active rows lie inside the Armory, apart, and above the console
	var vp := Vector2(1920, 1080)
	var lay := Hud.shop_rects(vp)
	var panel: Rect2 = lay["shop_panel"]
	var console := Hud.console_rect(vp)
	var ok := true
	var last := Rect2()
	for k in act:
		var r: Rect2 = lay.get("shop_row%d" % k, Rect2())
		ok = ok and panel.encloses(r) and r.size.y > 20.0 and not r.intersects(console)
		ok = ok and not r.intersects(lay["shop_row%d" % (SimBridge.base_items() - 1)])
		if last.size.y > 0.0:
			ok = ok and not r.intersects(last)
		last = r
	# ...and the panel stops above the gold bag (a click there closes the shop)
	var bag := Rect2(console.position.x + console.size.x - 222 - 2, console.position.y + 16 - 56, 212, 40)
	_check("items", ok and not panel.intersects(console) and not panel.intersects(bag),
		"active rows inside the Armory %s, apart, clear of the console %s and the gold bag %s" % [panel, console, bag])
	# buy the Clearwater Charm with a right click on its row, once
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(8, false, 7)
	b.bridge.fast_forward(30 * 420)
	b.shop_items = SimBridge.shop()
	b.stats = b.bridge.hero_state(0)
	b.cur = b.bridge.units()
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	root.add_child(b)
	b.toggle_shop()
	hud.rects = lay
	var st := func() -> Dictionary: return b.bridge.hero_state(0)
	var g0 := int(st.call()["gold"])
	var charm := act[0]
	_click(hud, (lay["shop_row%d" % charm] as Rect2).get_center(), MOUSE_BUTTON_RIGHT)
	var g1 := int(st.call()["gold"])
	_click(hud, (lay["shop_row%d" % charm] as Rect2).get_center(), MOUSE_BUTTON_RIGHT)
	var held := (st.call()["items"] as PackedInt32Array)[charm]
	_check("items", g1 == g0 - int(b.shop_items[charm][2]) and int(st.call()["gold"]) == g1 and held == 1,
		"right click on the Clearwater Charm buys one copy: gold %d -> %d -> %d, held %d" % [g0, g1, int(st.call()["gold"]), held])
	# Z: use it; its cooldown shows in hero_state() and a second press is refused
	b.stats = st.call()
	b.use_item(0, Vector2.ZERO)
	var cd := st.call()["item_cd"] as PackedFloat32Array
	var total := st.call()["item_cd_total"] as PackedFloat32Array
	var ready := st.call()["item_ready"] as PackedInt32Array
	var used := false
	var cues := b.bridge.take_cues()
	for k in cues.size() / Defs.C_STRIDE:
		var i := k * Defs.C_STRIDE
		used = used or (int(cues[i]) == Defs.Cue.ITEM_USE and int(cues[i + 4]) == 0 and int(cues[i + 5]) == 0)
	_check("items", used and absf(cd[0] - total[0]) < 0.01 and ready[0] == 0 and not b.bridge.use_item(0, 0.0, 0.0),
		"Z uses the Charm: ITEM_USE cue %s, cooldown %.1f of %.1f, ready %d, second use refused" % [used, cd[0], total[0], ready[0]])
	b.queue_free()
	# the Gloamwell: dormant, then risen at 2:00 with a public SHRINE_RISE cue
	var g := SimBridge.new()
	g.new_match(8, false, 7)
	g.fast_forward(30 * 110)
	var before := g.shrine()
	var rose := -1
	var after := {}
	var at := 0.0
	for t in 30 * 15:
		g.tick()
		var c := g.take_cues()
		for k in c.size() / Defs.C_STRIDE:
			if int(c[k * Defs.C_STRIDE]) == Defs.Cue.SHRINE_RISE and rose < 0:
				rose = int(c[k * Defs.C_STRIDE + 5])
				after = g.shrine()
				at = g.time()
	_check("items", not bool(before["active"]) and float(before["next"]) > 0.0 and rose == 0
			and bool(after.get("active", false)) and int(after["spot"]) == 0 and absf(at - 120.0) < 0.1,
		"the Gloamwell rises at %.1f s with a public cue (spot %d): before active %s next %.1f s, then active %s at (%.0f, %.0f)" % [
			at, rose, before["active"], before["next"], after.get("active", false), after.get("x", 0.0), after.get("y", 0.0)])
