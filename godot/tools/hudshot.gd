extends SceneTree
## HUD screenshots: a seeded match frozen mid-lane with the console set to show every
## button state at once, then the shop, a spell, an item and a relic tooltip, and the
## title screen (where the menu has one) and the hero select.
## Each still is taken at 1920x1080 and again rendered natively at 1280x720. Windowed only
## (from inside godot/, in the usual unfocused, off-screen window):
##   godot --path godot --resolution 1280x720 --position 30000,30000 -s tools/hudshot.gd -- --dir OUT [--hero 0] [--seed 7]
## The states: Q ready and hovered, W cooling down, the dearest ability short of mana, a
## skill point to spend on E; a buff, a shield and a debuff on the hero; items of every
## tier with the active one recharging; an enemy hero inspected; the Tide Ember and two
## Deep Pearls held. Then the moment W comes off cooldown and a cast of E is refused,
## with R still to learn and a Pearl healing. Older HUDs without some
## of these states still draw the rest, so the tool shoots before/after pairs.

var dir := ""
var hud_script: GDScript = load("res://scripts/hud.gd")

func _initialize() -> void:
	_run.call_deferred()

func _run() -> void:
	var args := {}
	var a := OS.get_cmdline_user_args()
	for i in a.size():
		if a[i].begins_with("--") and i + 1 < a.size():
			args[a[i].substr(2)] = a[i + 1]
	dir = String(args.get("dir", "user://hudshot"))
	DirAccess.make_dir_recursive_absolute(dir)
	DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_NO_FOCUS, true)
	if ClassDB.class_exists("Icons") or ResourceLoader.exists("res://scripts/icons.gd"):
		var icons: GDScript = load("res://scripts/icons.gd")
		icons.call("load_all")
	var world := World.new()
	root.add_child(world)
	world.build()
	world.set_quality("balanced")
	var audio := Sfx.new()
	root.add_child(audio)
	audio.toggle_mute()
	await world.render_minimap()
	var hero := int(args.get("hero", "0"))
	# the hero select first
	_scale(true)
	var menu := Menu.new()
	root.add_child(menu)
	menu.setup(world, audio)
	menu._select(hero)
	if not menu.cards_done:
		await menu.cards_ready
	await _wait(0.8)
	# menus with a title screen: shoot it, then the hero select once its splash is in
	if menu.has_method("show_select"):
		await _both("title")
		menu.show_select()
		var waited := 0.0
		while menu.has_method("splash_settled") and not menu.splash_settled() and waited < 6.0:
			await _wait(0.1)
			waited += 0.1
		await _wait(0.3)
	await _both("menu")
	menu.queue_free()
	await _wait(0.2)
	var b := Battle.new()
	root.add_child(b)
	b.start(world, audio, hero, false, int(args.get("seed", "7")))
	b.bridge.set_autopilot(true)
	b.input_enabled = false
	if b.loading:
		await b.loaded
	# seven minutes of autopilot, then shopping at the fountain and back to the lane
	while b.bridge.time() < 420.0 and b.bridge.winner() < 0:
		b.bridge.tick()
	b.bridge.set_autopilot(false)
	b.bridge.test_quiet()
	# the hero on the mid lane, a third of the way from our fountain
	var me := SimBridge.fountain(0).lerp(SimBridge.fountain(1), 0.34)
	var f := SimBridge.fountain(0)
	b.bridge.test_place(0, f.x, f.y)
	b.bridge.test_gold(20000)
	var counts: PackedInt32Array = b.bridge.hero_state(0)["items"]
	for k in counts.size():
		while counts[k] > 0:
			b.bridge.sell(k)
			counts[k] -= 1
	# a component, two finished upgrades, boots and an active, leaving a slot empty
	for k in [0, 7, 11, 3]:
		b.bridge.buy(k)
	var act := SimBridge.active_items()
	b.bridge.buy(act[0])
	b.bridge.test_place(0, me.x, me.y)
	# an enemy hero beside us, hit by our abilities so the inspect panel has effects to show
	var foe := -1
	for i in range(5, 10):
		var row := i * Defs.U_STRIDE
		if int(b.cur[row + Defs.U_TEAM]) != int(b.cur[Defs.me_row + Defs.U_TEAM]) and b.cur[row + Defs.U_HP] > 0.0:
			foe = i
			break
	if foe >= 0:
		var at := me + Vector2(170, -60)
		b.bridge.test_place(foe, at.x, at.y)
		var full := float(b.cur[foe * Defs.U_STRIDE + Defs.U_MHP])
		for slot in 3:
			b.bridge.test_hp(foe, full)
			b.bridge.test_ready(slot, 1)
			b.bridge.cast(slot, at.x, at.y)
			for t in 12:
				b.bridge.tick()
		b.bridge.test_hp(foe, full * 0.62)
	for t in 4:
		b.bridge.tick()
	b.bridge.take_cues()
	b.bridge.take_spawned()
	b.cur = b.bridge.units()
	b.prev = b.cur
	b.acc = 0.0
	b.rig.follow = true
	b.select(foe)
	await _wait(1.2)
	# freeze: the battle stops updating, the HUD draws the state set here
	b.set_process(false)
	var hud: Hud = b.hud
	hud.set_process(false)
	var st: Dictionary = b.bridge.hero_state(0)
	st = st.duplicate(true)
	var spells: Array = b.spells
	st["ranks"] = PackedInt32Array([3, 2, 2, 1])
	st["level"] = 7
	st["points"] = 1
	st["can_learn"] = PackedInt32Array([0, 0, 1, 0])
	var cd := PackedFloat32Array([0.0, 6.4, 0.0, 0.0])
	var tot := PackedFloat32Array([float(spells[0][3]), float(spells[1][3]), float(spells[2][3]), float(spells[3][3])])
	st["cd"] = cd
	st["cd_total"] = tot
	# mana for every ability but the dearest
	var dear := 0
	for k in 4:
		if float(spells[k][2]) > float(spells[dear][2]):
			dear = k
	var others := 0.0
	for k in 4:
		if k != dear:
			others = maxf(others, float(spells[k][2]))
	st["mana"] = minf(others + 5.0, float(spells[dear][2]) - 1.0)
	hud._toast_t = 0.0
	var s: Dictionary = st["status"]
	s["haste"] = 2.6
	s["shield"] = 140.0
	s["slow"] = 1.7
	s["slow_pct"] = 0.3
	var icd: PackedFloat32Array = st.get("item_cd", PackedFloat32Array([0, 0, 0]))
	var itot: PackedFloat32Array = st.get("item_cd_total", PackedFloat32Array([30, 30, 30]))
	if icd.size() > 0:
		icd[0] = itot[0] * 0.55
		st["item_cd"] = icd
	# Tharvok's relics: the Tide Ember (its icon on our faces too) and two Deep Pearls
	st["ember"] = 236.0
	st["pearls"] = 2
	st["pearl_ready"] = true
	st["pearl_heal"] = 0.0
	if b.jungle.has("embers"):
		var embers: PackedFloat32Array = b.jungle["embers"]
		embers[0] = 236.0
		b.jungle["embers"] = embers
	b.stats = st
	if "_status_max" in hud:
		hud._status_max = {"haste": 4.0, "shield": 200.0, "slow": 2.5, "ember": 300.0}
		hud._lift[0] = 1.0
	await _both("hud_states")
	# the moment W's cooldown ends and a cast of E is refused, with R yet to learn
	st["ranks"] = PackedInt32Array([3, 2, 2, 0])
	st["can_learn"] = PackedInt32Array([0, 0, 0, 1])
	if "_ready_t" in hud:
		cd[1] = 0.0
		st["cd"] = cd
		hud._lift[0] = 0.0
		hud._ready_t[1] = 0.55
		hud._fail_t[2] = 0.6
		# a Deep Pearl healing (the other waits, greyed, until it ends)
		st["pearl_heal"] = 3.1
		st["pearl_ready"] = false
		if "_status_max" in hud:
			hud._status_max["pearl_t"] = 5.0
		await _both("hud_flash")
		st["pearl_heal"] = 0.0
		st["pearl_ready"] = true
		hud._ready_t[1] = 0.0
		hud._fail_t[2] = 0.0
	# tooltips, drawn over the HUD as a hover draws them
	var top := CanvasLayer.new()
	top.layer = 20
	root.add_child(top)
	var over := Control.new()
	over.set_anchors_preset(Control.PRESET_FULL_RECT)
	over.mouse_filter = Control.MOUSE_FILTER_IGNORE
	over.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	top.add_child(over)
	var tip: Array = [null]
	over.draw.connect(func() -> void:
		if tip[0] != null:
			tip[0].draw(over))
	var spell_tip := func(slot: int) -> Object:
		var n: Dictionary = b.bridge.ability_numbers(slot)
		var vp := over.get_viewport_rect().size
		var takes := 3
		for m in hud_script.get_script_method_list():
			if m["name"] == "spell_tooltip":
				takes = (m["args"] as Array).size()
		if takes >= 4:
			return hud_script.call("spell_tooltip", n, slot, vp, hero)
		return hud_script.call("spell_tooltip", n, slot, vp)
	b.bridge.test_ready(0, 3)
	tip[0] = spell_tip.call(0)
	await _both("tooltip_spell", over)
	tip[0] = hud_script.call("item_tooltip", b.shop_items[11], 11, true, Vector2(1920, 1080))
	await _both("tooltip_item", over)
	for m in hud_script.get_script_method_list():
		if m["name"] == "relic_tooltip":
			tip[0] = hud_script.call("relic_tooltip", "ember", st, Vector2(1920, 1080))
			await _both("tooltip_relic", over)
			break
	tip[0] = null
	# the shop
	b.toggle_shop()
	st["gold"] = 1350
	await _both("shop")
	quit()

## Shoot `name` at 1920x1080 (the canvas scaled into the window) and again rendered at the
## window's own 1280x720; `extra` is another canvas to redraw (a tooltip layer).
func _both(name: String, extra: Control = null) -> void:
	for native in [false, true]:
		_scale(not native)
		await _wait(0.5, extra)
		await _snap("%s_%s" % [name, "720" if native else "1080"])
	_scale(true)

func _scale(full_hd: bool) -> void:
	var w := root
	w.content_scale_size = Vector2i(1920, 1080)
	if full_hd:
		w.content_scale_mode = Window.CONTENT_SCALE_MODE_VIEWPORT
		w.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_KEEP
	else:
		w.content_scale_mode = Window.CONTENT_SCALE_MODE_CANVAS_ITEMS
		w.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_EXPAND

func _wait(s: float, extra: Control = null) -> void:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < s * 1000.0:
		for n in root.get_children():
			if n is Battle and (n as Battle).hud:
				(n as Battle).hud.root.queue_redraw()
		if extra:
			extra.queue_redraw()
		await process_frame

func _snap(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img := root.get_texture().get_image()
	img.save_png(dir.path_join(name + ".png"))
	print("shot ", name, " ", img.get_width(), "x", img.get_height())
