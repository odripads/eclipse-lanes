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
##   controls F1 centres on the hero (held, it follows); T aims a Lodestar Scroll (a click
##           on the minimap reads it, an order breaks it, a read lands by the tower); a
##           Watchlight is aimed from its slot key only; Tab + click in the shop sets the
##           quick-buy goal with no scoreboard
##   hidden  F_HIDDEN enemies can't be picked, hovered, targeted or seen on the minimap
##   orders  a right click (UnitLayer.pick with prefer_foes) anywhere it touches an enemy
##           attacks that enemy, even where the player's own hero is drawn over it; a move
##           order into the trees ends on open ground on the hero's side of them
##           (SimBridge.move_goal, where the click marker goes) and the cursor reads the
##           ground there as blocked (SimBridge.walkable)
##   aim     a unit-target aim at a creep's centre takes that creep; heroes win near ties
##   camera  650 units all round the hero stay on screen and clear of the HUD at the
##           default zoom and fully zoomed out, at 16:9 and 16:10
##   select  a left click selects (no order), Esc clears, a left click with a spell armed
##           casts it; unit_info() for the inspect panel; hero_state() console stats;
##           a right click on an inventory slot arms a sale and a second one sells
##   canopy  a tree whose canopy hides part of a hero (the player, or an enemy hero up
##           the screen or off to the side) from the default camera fades, including trees
##           2-3.5 m south of the hero; trees north of an enemy hero don't
##   preview (round 3) every point, dash and unit-target ability, in range, out of range and
##           cancelled: the aim preview (SimBridge.aim_plan, drawn by Fx.aim) shows where
##           the cast lands, which unit it takes and whether the hero walks first; a
##           cancelled cast spends nothing and lands nowhere
##   picks   (round 3) a 10-minute match with the client's real unit views: a click on the
##           chest or the health bar of an enemy creep, a deniable ally or an enemy hero in
##           attack reach picks that unit (never the other team), and the attack order
##           names it by sim id
##   core    (round 3) the structure rules the inspect panel states are the sim's: each
##           tower is protected by the previous tier in its lane, and a core until any lane's
##           T3 falls (other lanes' outer towers down leaves it protected);
##           the fall that exposes a core brings the Core Exposed banner and announcer line
##   numbers (round 3) every ability's tooltip, at every rank with ability power and
##           cooldown items: its numbers are the sim's (SimBridge.ability data with the
##           hero's AP and attack damage now) and its cooldown is the one a cast leaves;
##           the console's DMG is the damage a basic attack deals now (buffs included)
##   audio   (round 3) a line announced while muted is dropped (unmuting plays nothing),
##           and a scene change (to the menu, or a new match) drops the queued lines
##   overlay (round 3) with the real HUD drawn, a click inside the death recap or the
##           scoreboard never reaches a shop row under it (no gold spent); the recap moves
##           clear of the shop panels while the shop is open
##   fog     the critic's round-3 match (hero 8, seed 7, bots): no enemy level-up, deny,
##           creep or summon death or spell effect the player's team couldn't see reaches
##           the client; an enemy hero falling in the fog arrives as news only
##   tiers   the height tiers: Dawn's hero below a jungle ledge doesn't see onto it, does
##           from on top, and a Watchlight planted below sees up; the 3D ground stands at
##           each tier's height beside every cliff, and climbs each ramp steadily
##   items   the active items' shop rows (shop 12-14) sit in the Armory clear of the console
##           and buy one copy each; Z/X/C use them with cooldowns in hero_state(); the
##           Gloamwell rises on schedule with public cues and the shrine() state the HUD reads
##   jungle  the neutral camps and Tharvok, the Undertide: names, kind codes and cue codes
##           agree between the sim and Defs; Tharvok stands in his pit from the start (team 2,
##           kind 6) and jungle() holds what the minimap and HUD read; the camps fill at
##           0:30; every creature and the boss has a model (a forge one, or a recoloured
##           creep body); a 12-minute bot match drawn through the real unit layer builds no
##           view outside its pools; the inspect panel names creatures and Tharvok; a right
##           click picks a ground item; hero_state() carries the Ember and the Pearls
##   art     the painted key art: every texture (menu, loading, a splash per hero) loads (at once and on worker threads) at
##           1280x720, imported lossless; the menu keeps the 3D world off and frees the
##           splashes when a match starts; the loading screen holds and skips as stated
##           and has 15+ tips that fit on one line; every text drawn straight onto the art
##           (title, hero select with each hero's splash, loading) clears a contrast
##           floor against the painting and scrims under it
##   icons   every hero's painted ability sheet and the HUD chrome load; each (hero, slot)
##           draws the painting of its own quadrant (fingerprints from tools/slice_icons.gd);
##           item tiers follow the recipes; the ability buttons, their frames and the effect
##           row fit the console; tooltip icons and glyphs stay inside their panels, clear of
##           the text (checked with the tooltips)
##   audio   every clip Sfx names (effects and their takes, announcer, music) loads and all
##           10 heroes' 24 voice lines resolve; announcer queue rules
##   music   the front end's title, hero select and loading themes; the in-match music's
##           priority-plus-hysteresis steps, its tracks, the laning
##           beds alternating, the ending's stinger handing over to the loading theme
##   voice   one hero line at a time (a weightier one cuts in), category cooldowns, acks
##           sharing one, quiet under the announcer; the boss, Ember and camp hooks' lines
##   sound   the jungle by ear: each jungle cue the sim sends (Tharvok's bite, bash,
##           shockwave and fall, the creatures' shots, hits, skills and deaths, the Tide
##           Ember taken, burning, rising and fading, the Deep Pearl taken, drunk and broken)
##           plays the generated clips and announcer lines through one set of hooks, with no
##           stand-in fallbacks; Tharvok's fall and an Ember save duck the mix; the boss
##           music is wanted while he fights near the camera; jungle_tick() finds the pit,
##           says the wilds awaken once, hears a camp fill only in sight near the camera,
##           and says Tharvok is back once the team sees him
##   wave2   level 30 (XP to max, 15 ability points, talent picks at 10/15/20/25, attribute
##           bonuses, every tier unlocked by 30) and all 16 heroes' talent trees; the 16
##           hero cards and Shift + 6; Bramgar and Vespera's models, voices and spells;
##           the Spirit Bear and the Familiars as controllable units (orders, Stone Form,
##           True Form); two human slots driven through the *_for and *_for_team calls
##   online  (wave 4) the title's Play Online entry; the lobby's pages over a hosting
##           session; every order as a command answers and plays as the old direct call
##           (offline at once); the view seat; two sessions over ENet on localhost: another
##           build refused by name, orders from both peers at their ticks, every hash equal,
##           a dropped client's hero to the bots, its rejoin through the turn log, a desync
##           caught on both sides

var fails := 0

func _init() -> void:
	call_deferred("_run")

func _check(name: String, ok: bool, detail: String) -> void:
	print("PROBE %-7s %s  %s" % [name, "PASS" if ok else "FAIL", detail])
	if not ok:
		fails += 1

func _run() -> void:
	# PROBE_ONLY=_aim_truth,_deny_picks runs just those sections
	var only := OS.get_environment("PROBE_ONLY")
	if only != "":
		for section in only.split(","):
			await call(section.strip_edges())
		_freeze()
		print("PROBE done: %d failed" % fails)
		quit(1 if fails > 0 else 0)
		return
	_casts()
	_shop()
	_controls()
	_pings()
	_recorder_audio()
	_meta_ping_and_chat_wheel()
	_hidden_pick()
	_orders()
	_free_movement_picker()
	_protected_ground_orders()
	_terrain_ray_roundtrip()
	_aim_and_hidden_target()
	_camera()
	_boundary()
	_select()
	_canopy()
	_aim_truth()
	_deny_picks()
	_core_rule()
	_numbers()
	_tooltips()
	await _audio()
	await _overlay_priority()
	_freeze()
	_fog()
	_items()
	_escapes()
	_danger_info()
	_counterplay()
	_homage()
	await _art()
	_jungle()
	_tiers()
	_icons()
	_round6()
	_round7()
	_settings_and_home()
	_wave1()
	_wave2()
	_wave2_keys()
	await _wave3()
	_freeze()
	await _online()
	await _audio_assets()
	await _audio_rules()
	await _audio_jungle()
	_freeze()
	print("PROBE done: %d failed" % fails)
	quit(1 if fails > 0 else 0)

# ------------------------------------------------------------------ 1: player casts

## Sections leave their nodes in the tree and don't run frames; before frames run (a
## section that awaits them, or quitting) stop those nodes' own loops.
func _freeze() -> void:
	for n in root.get_children():
		n.process_mode = Node.PROCESS_MODE_DISABLED

func _casts() -> void:
	# the critic's trials: [hero, slot], cast at a point in front of the Dawn base.
	# Spells have a cast point (wind-up), so the visual arrives on the tick the spell
	# goes off: collect take_spawned() through the wind-up and require the cast's
	# effect to arrive tagged with hero and slot, and each effect to arrive only once.
	for trial in [[0, 1], [1, 0], [2, 0], [5, 2], [7, 2], [8, 2], [9, 1], [10, 1]]:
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

func _click(hud: Hud, at: Vector2, button := MOUSE_BUTTON_LEFT, double := false, shift := false) -> void:
	var e := InputEventMouseButton.new()
	e.button_index = button
	e.pressed = true
	e.double_click = double
	e.shift_pressed = shift
	e.position = at
	e.global_position = at
	hud._input(e)

func _shop() -> void:
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(8, false, 7)
	_check("shop", bool(b.bridge.hero_state(0).get("auto_buy", false)), "quick-buy automation defaults on")
	b.bridge.set_auto_buy(false)
	b.bridge.fast_forward(30 * 400)
	# from here on the idle player's match must not end before the last buy: no more
	# waves, bots stand still (gold still trickles in)
	b.bridge.test_quiet()
	b.shop_items = SimBridge.shop()
	b.stats = b.bridge.hero_state(0)
	b.courier_state = b.bridge.courier(0)
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	root.add_child(b)
	hud.init_shop(b.bridge.hero())
	var vp := Vector2(1920, 1080)
	# no draw here: the probe lays the rects out as a draw would, after each change
	var relay := func() -> void:
		b.stats = b.bridge.hero_state(0)
		b.courier_state = b.bridge.courier(0)
		hud.rects = Hud.shop_rects(vp, hud._shop_tab, hud._shop_pick)
		hud.rects.merge(Hud.satchel_rects(vp))
	# open the shelf item `k` sits on, as its tab's click would
	var open_on := func(k: int) -> void:
		hud._shop_tab = Hud.item_tab(k)
		relay.call()
	var st := func() -> Dictionary: return b.bridge.hero_state(0)
	var gold := func() -> int: return int(b.bridge.hero_state(0)["gold"])
	var count := func(k: int) -> int: return (b.bridge.hero_state(0)["items"] as PackedInt32Array)[k]
	b.toggle_shop()
	# it opens on the hero's next suggestion, on that item's tab
	var build := SimBridge.builds(b.bridge.hero())
	_check("shop", b.shop_open and build.size() == 8 and hud._shop_pick == build[0] and hud._shop_tab == Hud.item_tab(build[0]),
		"the shop opens on the first suggestion, %s (tab %d): pick %d, tab %d" % [
			b.shop_items[build[0]][0], Hud.item_tab(build[0]), hud._shop_pick, hud._shop_tab])
	# shelves: every item on exactly one, Boots first and Consumables last
	var shelved := {}
	var shelves_ok := Hud.shelf_count() == 6 and Hud.shelf_name(0) == "Boots" and Hud.shelf_name(5) == "Consumables"
	for t in Hud.shelf_count():
		for k in Hud.tab_items(t):
			shelves_ok = shelves_ok and not shelved.has(k) and Hud.item_tab(k) == t
			shelved[k] = true
	# Consumables: Flask, Tea, Powder, the Watchlight and the Lodestar Scroll
	_check("shop", shelves_ok and shelved.size() == b.shop_items.size() and Hud.tab_items(5).size() == 5,
		"six shelves hold every one of the %d items once (%d shelved); Consumables %d" % [
			b.shop_items.size(), shelved.size(), Hud.tab_items(5).size()])
	# tabs: a click opens one, and the grid holds exactly that shelf's items, in tier rows
	for t in [1, 0]:
		relay.call()
		_click(hud, (hud.rects["shop_tab%d" % t] as Rect2).get_center())
	relay.call()
	var boots: Array = Hud.tab_items(0)
	var grid_ok := hud._shop_tab == 0
	for k in b.shop_items.size():
		grid_ok = grid_ok and hud.rects.has("shop_row%d" % k) == boots.has(k)
	var panel: Rect2 = hud.rects["shop_panel"]
	var cells := 0
	var tiers := [0, 0, 0, 0]
	for k in boots:
		var r: Rect2 = hud.rects["shop_row%d" % k]
		grid_ok = grid_ok and panel.encloses(r) and not r.intersects(hud.rects["shop_details"])
		for k2 in boots:
			grid_ok = grid_ok and (k2 == k or not r.intersects(hud.rects["shop_row%d" % k2]))
			# a lower tier's row sits above a higher tier's
			if Hud.tier_of(k2) > Hud.tier_of(k):
				grid_ok = grid_ok and (hud.rects["shop_row%d" % k2] as Rect2).position.y >= r.end.y
		tiers[Hud.tier_of(k)] += 1
		cells += 1
	_check("shop", grid_ok and tiers == [1, 3, 3, 0],
		"tab clicks: the Boots grid holds its %d items apart inside the panel and nothing else, rows Basic %d, Upgrade %d, Final %d" % [
			cells, tiers[0], tiers[1], tiers[2]])
	var row := func(i: int) -> Rect2: return hud.rects["shop_row%d" % i]
	var g0: int = gold.call()
	var c0: Rect2 = row.call(boots[0])
	var misses := {
		"heading": panel.position + Vector2(100, 35),
		"title bar right": panel.position + Vector2(panel.size.x - 40, 50),
		"gap between items": Vector2(c0.end.x + 3, c0.get_center().y),
		"gap between rows": Vector2(c0.get_center().x, c0.end.y + 3),
		"below the grid": Vector2(c0.get_center().x, panel.end.y - 8),
	}
	for what: String in misses:
		_click(hud, misses[what])
		_click(hud, misses[what], MOUSE_BUTTON_RIGHT)
		_click(hud, misses[what], MOUSE_BUTTON_LEFT, true)
		_check("shop", gold.call() == g0, "left, right and double click on the %s: gold %d -> %d" % [what, g0, gold.call()])
	open_on.call(0)
	_click(hud, row.call(0).get_center())
	_check("shop", gold.call() == g0 and hud._shop_pick == 0,
		"single left click on Ember Blade picks it without buying: gold %d -> %d" % [g0, gold.call()])
	# the upgrade tree: Swift Boots' details show a card for each boots upgrade it builds
	# into, each card a chip for the final boots that upgrade builds into in turn; a
	# click on a card or a chip picks that item and never buys it
	var swift := 3
	open_on.call(swift)
	_click(hud, row.call(swift).get_center())
	relay.call()
	var ups := Array(Hud.builds_into(swift))
	var det: Rect2 = hud.rects["shop_details"]
	var tree_cards := hud._shop_pick == swift and ups.size() >= 3
	var finals: Array = []
	var uses := {}
	var chip := 0
	for j in ups.size():
		var u: int = ups[j]
		var card: Rect2 = hud.rects.get("shop_into%d" % j, Rect2())
		tree_cards = tree_cards and det.encloses(card) and bool(b.shop_items[u][8]) and Hud.item_tab(u) == 0 \
			and Hud.tier_of(u) == Icons.Tier.UPGRADE
		for k2 in range(j):
			tree_cards = tree_cards and not card.intersects(hud.rects["shop_into%d" % k2])
		for fin in Hud.builds_into(u):
			var cr2: Rect2 = hud.rects.get("shop_next%d" % chip, Rect2())
			tree_cards = tree_cards and card.encloses(cr2) and hud.shop_item_at("shop_next%d" % chip) == fin \
				and Hud.tier_of(fin) == Icons.Tier.FINAL and bool(b.shop_items[fin][8])
			finals.append(fin)
			uses[Hud.active_name(fin)] = true
			chip += 1
	tree_cards = tree_cards and finals.size() >= 3 and uses.size() == finals.size() and not uses.has("")
	_check("shop", tree_cards,
		"Swift Boots builds into %d boots upgrades (%s), shown as cards in the details, and on into %d boots finals with their own actives (%s)" % [
			ups.size(), ", ".join(PackedStringArray(ups.map(func(u): return String(b.shop_items[u][0])))), finals.size(),
			", ".join(PackedStringArray(finals.map(func(fin): return "%s: %s" % [b.shop_items[fin][0], Hud.active_name(fin)])))])
	var g_tree: int = gold.call()
	_click(hud, (hud.rects["shop_into1"] as Rect2).get_center())
	var walked: bool = hud._shop_pick == ups[1]
	relay.call()
	_click(hud, (hud.rects["shop_into0"] as Rect2).get_center())
	walked = walked and hud._shop_pick == Hud.builds_into(ups[1])[0]
	relay.call()
	var up_part: bool = (Hud.details_layout(det, hud._shop_pick)["parts"] as Array).size() >= 2 and hud.shop_item_at("shop_part0") == ups[1]
	hud.pick_item(swift)
	relay.call()
	_click(hud, (hud.rects["shop_next0"] as Rect2).get_center())
	walked = walked and hud._shop_pick == finals[0]
	_check("shop", walked and up_part and gold.call() == g_tree,
		"clicking down the cards walks Swift Boots -> %s -> %s (built from it), a chip picks %s; none buys: gold %d -> %d" % [
			b.shop_items[ups[1]][0], b.shop_items[Hud.builds_into(ups[1])[0]][0], b.shop_items[finals[0]][0], g_tree, gold.call()])
	g0 = gold.call()
	open_on.call(3)
	var cost3 := int(b.shop_items[3][2])
	_click(hud, row.call(3).get_center(), MOUSE_BUTTON_RIGHT)
	var g1: int = gold.call()
	_check("shop", g1 == g0 - cost3 and count.call(3) == 1,
		"right click on Swift Boots buys it into the bag: gold %d -> %d (cost %d)" % [g0, g1, cost3])
	var cost2 := int(b.shop_items[2][2])
	open_on.call(2)
	_click(hud, row.call(2).get_center())
	_click(hud, row.call(2).get_center(), MOUSE_BUTTON_LEFT, true)
	var g2: int = gold.call()
	_check("shop", g2 == g1 - cost2, "double click on Focus Prism buys it once: gold %d -> %d (cost %d)" % [g1, g2, cost2])
	# the recipe tree: Galeborne Greaves with the boots held shows them owned, the Bastion
	# Plate and the recipe missing, and costs its price less the boots; Starwell Orb's
	# Duskglass Diadem shows its own parts, the Focus Prism bought above owned
	var up := 9
	var marks := Hud.recipe_marks(b.shop_items, up, hud._have(st.call()), st.call()["recipes"])
	var parts: Array = marks[0]
	var deep := Hud.recipe_marks(b.shop_items, 11, hud._have(st.call()), st.call()["recipes"])
	var dparts: Array = deep[0]
	var tree_ok: bool = parts.size() == 2 and parts[0][0] == 3 and parts[0][1] and parts[1][0] == 1 and not parts[1][1] \
		and not marks[1] and b.bridge.price(up) == int(b.shop_items[up][2]) - cost3
	var deep_ok: bool = dparts.size() == 2 and dparts[0][0] == 8 and not dparts[0][1] and (dparts[0][2] as Array).size() == 2 \
		and dparts[0][2][0] == [2, true] and dparts[0][2][1] == [5, false] and dparts[1][0] == 24 and not dparts[1][1]
	_check("shop", tree_ok and deep_ok,
		"recipe trees: Greaves %s (price %d of %d), Starwell Orb %s" % [marks, b.bridge.price(up), int(b.shop_items[up][2]), deep])
	# what a part builds into: the details of a basic list its upgrades; clicking one picks it
	hud.pick_item(1)
	relay.call()
	var into: Array = []
	for u in b.shop_items.size():
		if (b.shop_items[u][4] as PackedInt32Array).has(1):
			into.append(u)
	var listed := Hud.builds_into(1)
	_click(hud, (hud.rects["shop_into0"] as Rect2).get_center())
	_check("shop", into.size() >= 3 and listed.size() == into.size() and hud._shop_pick == listed[0] and gold.call() == g2,
		"Bastion Plate builds into %s; a click on the first card picks %s without buying" % [
			into.map(func(u): return b.shop_items[u][0]), b.shop_items[hud._shop_pick][0]])
	# quick-buy: the Greaves' Quick-buy button makes it the goal; right-clicking the
	# satchel's slot buys its next part, pays the last recipe and forms the Greaves
	hud.pick_item(up)
	relay.call()
	_click(hud, (hud.rects["shop_goal"] as Rect2).get_center())
	var hs: Dictionary = st.call()
	_check("shop", int(hs["goal"]) == up and int(hs["quick_next"]) == 1 and int(hs["quick_price"]) == b.bridge.price(up) and int(hs["quick_forms"]) == up,
		"the Quick-buy button sets %s as the goal: next %d, combined part + recipe %d g, forms %s" % [b.shop_items[up][0], int(hs["quick_next"]), int(hs["quick_price"]), b.shop_items[int(hs["quick_forms"])][0]])
	var waited := 0
	while gold.call() < b.bridge.price(up) and waited < 40:
		b.bridge.fast_forward(30 * 30)
		waited += 1
	var g3: int = gold.call()
	var price: int = b.bridge.price(up)
	var home := SimBridge.fountain(0)
	b.bridge.test_place(0, home.x, home.y)
	relay.call()
	_click(hud, (hud.rects["quick_buy"] as Rect2).get_center(), MOUSE_BUTTON_RIGHT)
	_check("shop", count.call(up) == 1 and count.call(3) == 0 and count.call(1) == 0 and g3 - gold.call() == price and hud._toast.begins_with("Galeborne Greaves"),
		"a right-click on the quick-buy slot buys the Bastion Plate, pays the recipe and forms the Greaves: held %d, boots %d, plate %d, gold %d -> %d (price %d), toast \"%s\"" % [
			count.call(up), count.call(3), count.call(1), g3, gold.call(), price, hud._toast])
	b.sell(up)
	assert(b.bridge.set_goal(up))
	relay.call()
	_click(hud, (hud.rects["quick_buy"] as Rect2).get_center(), MOUSE_BUTTON_RIGHT, false, true)
	_check("shop", int(st.call()["goal"]) == -1, "Shift + right-click clears the quick-buy goal without buying")
	# away from every shop a purchase waits in the stash, and the courier brings it
	var f := SimBridge.fountain(0)
	var away := f + (Vector2(2400, 2400) - f).normalized() * (SimBridge.shop_radius() + 500.0)
	b.bridge.test_place(0, away.x, away.y)
	open_on.call(0)
	var reach := int(st.call()["reach"])
	var held0: int = count.call(0)
	var g4: int = gold.call()
	_click(hud, row.call(0).get_center(), MOUSE_BUTTON_RIGHT)
	hs = st.call()
	var stash: PackedInt32Array = hs["stash"]
	_check("shop", reach == 0 and stash[0] == 1 and count.call(0) == held0 and g4 - gold.call() == int(b.shop_items[0][2]),
		"away from shops (reach %d) a right-click buys Ember Blade into the stash: stash %d, bag %d -> %d, gold %d -> %d" % [
			reach, stash[0], held0, count.call(0), g4, gold.call()])
	relay.call()
	_click(hud, (hud.rects["courier_go"] as Rect2).get_center())
	var cr: Dictionary = b.bridge.courier(0)
	# the player's own courier: it fetches the stash at its spot by the fountain, then delivers
	var sent := String(cr["errand"]) in ["fetch", "deliver"] and int(cr["hero"]) == 0
	# it empties the stash at the fountain at once, then walks out: wait for the hand-over
	var t := 0
	while t < 30 * 90 and count.call(0) == held0:
		b.bridge.tick()
		t += 1
	_check("shop", sent and (st.call()["stash"] as PackedInt32Array)[0] == 0 and count.call(0) == held0 + 1,
		"Deliver sends the courier (%s) and it hands the Ember Blade over in %.1f s: stash %d, bag %d" % [
			cr["errand"], t / 30.0, (st.call()["stash"] as PackedInt32Array)[0], count.call(0)])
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

# ------------------------------------------------------------------ orders

## Playtest 2: "clicking an enemy makes the hero walk backwards". The player's hero stands
## just in front of an enemy hero (the camera looks up the map, so it is drawn over the
## enemy's legs). Every screen point the enemy's body touches, a right click's pick
## (prefer_foes) takes the enemy; plain pick (selection) may still take the hero in front,
## and must somewhere, or this proves nothing. Then a move order on a point in the trees
## beside the mid lane: it ends on open ground, nearer the click than the hero was and
## no farther from the hero than the click, and the cursor's walkability test reads the
## click point blocked and the lane open.
func _orders() -> void:
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	var units := UnitLayer.new()
	view.add_child(units)
	var mine := UnitView.new()
	mine.team = 0
	var foe := UnitView.new()
	foe.team = 1
	for v: UnitView in [mine, foe]:
		v.alive = true
		v.height = 2.0
		units.add_child(v)
	var cur := PackedFloat32Array()
	cur.resize(2 * Defs.U_STRIDE)
	for i in 2:
		var b := i * Defs.U_STRIDE
		cur[b + Defs.U_TEAM] = i
		cur[b + Defs.U_HP] = 500
		cur[b + Defs.U_FLAGS] = Defs.F_ALIVE
	var hero := Vector2(2400, 2400)
	cam.global_transform = CameraRig.view_at(Defs.w(hero.x, hero.y + CameraRig.FOLLOW_OFFSET), 1.0)
	mine.global_position = Defs.w(hero.x, hero.y)
	foe.global_position = Defs.w(hero.x + 20, hero.y - 60)
	var top := cam.unproject_position(foe.global_position + Vector3(0, 2.4, 0))
	var bottom := cam.unproject_position(mine.global_position)
	var touched := 0
	var right_ok := 0
	var plain_mine := 0
	var bad := ""
	var y := top.y - 20.0
	while y < bottom.y + 20.0:
		var x := top.x - 80.0
		while x < top.x + 80.0:
			var m := Vector2(x, y)
			units.by_index = [null, foe]
			var on_foe := units.pick(cam, m, cur, 0, {}) == 1
			units.by_index = [mine, foe]
			if on_foe:
				touched += 1
				var right := units.pick(cam, m, cur, 0, {}, true)
				if right == 1:
					right_ok += 1
				elif bad == "":
					bad = "at (%.0f, %.0f) the right click took %d" % [m.x, m.y, right]
				if units.pick(cam, m, cur, 0, {}) == 0:
					plain_mine += 1
			x += 3.0
		y += 3.0
	_check("orders", touched > 50 and right_ok == touched and plain_mine > 0,
		"enemy hero behind the player's: a right click on %d of %d points touching it takes it %s (a plain pick takes the player's own hero at %d of them)" % [
			right_ok, touched, bad, plain_mine])
	view.free()
	# a move order into the trees beside the mid lane stops this side of them
	var g := SimBridge.new()
	g.new_match(8, false, 7)
	g.test_quiet()
	var from := Vector2(1500, 3300)
	g.test_place(0, from.x, from.y)
	var side := Vector2(1, 1).normalized()
	var click := Vector2(-1, -1)
	for k in range(4, 40):
		var p := from + side * (k * 24.0)
		if not g.walkable(p.x, p.y):
			click = p + side * 40.0
			break
	var given := false
	var goal := Vector2(-1, -1)
	if click.x >= 0.0:
		given = g.order(click.x, click.y, false)
		goal = g.move_goal(click.x, click.y)
	var near_side := goal.x >= 0.0 and g.walkable(goal.x, goal.y) and goal.distance_to(click) < from.distance_to(click) \
		and goal.distance_to(from) <= from.distance_to(click) + 1.0
	_check("orders", click.x >= 0.0 and not g.walkable(click.x, click.y) and g.walkable(from.x, from.y) and given and near_side,
		"a move order at (%.0f, %.0f) in the trees %.0f from the hero (walkable %s, the lane %s): given %s, ends at (%.0f, %.0f), %.0f from the click on open ground %s" % [
			click.x, click.y, from.distance_to(click), g.walkable(click.x, click.y), g.walkable(from.x, from.y), given,
			goal.x, goal.y, goal.distance_to(click), g.walkable(goal.x, goal.y)])

# ------------------------------------------------------------------ Track 4 movement regressions

func _free_movement_picker() -> void:
	var world := _light_world()
	root.add_child(world)
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	cam.near = 0.5
	var layer := UnitLayer.new()
	layer.world = world
	view.add_child(layer)
	var tower := UnitView.new()
	layer.add_child(tower)
	tower.alive = true
	tower.kind = Defs.K_TOWER
	tower.team = 0
	tower.height = 7.0
	var tower_at := Vector2(1322.5, 4415.0)
	tower.global_position = world.at(tower_at.x, tower_at.y)
	layer.by_index.resize(16)
	layer.by_index[15] = tower
	var cur := PackedFloat32Array()
	cur.resize(16 * Defs.U_STRIDE)
	cur[Defs.U_TEAM] = 0
	cur[Defs.U_HP] = 1000.0
	cur[Defs.U_FLAGS] = Defs.F_ALIVE
	var tb := 15 * Defs.U_STRIDE
	cur[tb + Defs.U_ID] = 1015.0
	cur[tb + Defs.U_TEAM] = 0.0
	cur[tb + Defs.U_KIND] = Defs.K_TOWER
	cur[tb + Defs.U_HP] = 3712.0
	cur[tb + Defs.U_MHP] = 7500.0
	cur[tb + Defs.U_FLAGS] = Defs.F_ALIVE | Defs.F_DENY
	cur[tb + Defs.U_X] = tower_at.x
	cur[tb + Defs.U_Y] = tower_at.y
	var cases := 0
	var bad := 0
	var depths := ""
	for focus: Vector2 in [Vector2(3200, 1700), Vector2(2940, 1840)]:
		for zoom: float in [0.8, 1.0, 1.25]:
			cam.global_transform = CameraRig.view_at(world.at(focus.x, focus.y), zoom)
			var local_feet := cam.global_transform.affine_inverse() * tower.global_position
			var local_head := cam.global_transform.affine_inverse() * (tower.global_position + Vector3(0, 6.3, 0))
			if zoom == 1.0:
				depths += " (%.0f,%.0f): %.2f/%.2f" % [focus.x, focus.y, -local_feet.z, -local_head.z]
			var exact := Vector2(1012, 456) if focus.x == 3200.0 else Vector2(1460, 148)
			for prefer: bool in [false, true]:
				for m: Vector2 in [exact, Vector2(960, 540), Vector2(100, 100), Vector2(1800, 900)]:
					cases += 1
					var picked := layer.pick(cam, m, cur, 0, {}, prefer)
					if picked == 15:
						bad += 1
	_check("picker", bad == 0,
		"Astra off-screen deniable tower: %d/%d false picks at 2 foci x 3 zooms; depths%s" % [bad, cases, depths])

	var rig := CameraRig.new()
	rig.cam = cam
	rig.world = world
	view.add_child(rig)
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(10, false, 7)
	b.bridge.test_quiet()
	b.bridge.test_hp(14, 0)
	b.bridge.test_hp(15, 1000)
	b.bridge.test_place(0, 3200, 1700)
	b.cur = b.bridge.units()
	cur[tb + Defs.U_ID] = b.cur[tb + Defs.U_ID]
	b.units = layer
	b.world = world
	b.rig = rig
	view.add_child(b)
	var fx := Fx.new()
	view.add_child(fx)
	fx.setup(world, layer)
	b.fx = fx
	b.abilities = [{"aim": "point"}, {"aim": "dash"}, {"aim": "unit"}, {"aim": "line"}]
	cam.global_transform = CameraRig.view_at(world.at(3200, 1700), 1.0)
	var lane := Vector2(1012, 456)
	b.command(lane, false)
	var plain := b.bridge.order_kind()
	b.command(lane, true)
	var armed := b.bridge.order_kind()
	var ground := rig.sim_at(lane)
	var spell_ground := b.cast_point(lane, 1)
	_check("picker", plain == "move" and armed == "attack_move" and spell_ground.distance_to(ground) < 0.01,
		"empty lane RMB=%s, A-click=%s; directional spell uses terrain %s" % [plain, armed, spell_ground.distance_to(ground) < 0.01])

	cam.global_transform = CameraRig.view_at(world.at(tower_at.x, tower_at.y), 1.0)
	var chest := cam.unproject_position(tower.global_position + Vector3(0, 4.0, 0))
	var visible_body := layer.pick(cam, chest, cur, 0, {}, false) == 15
	var visible_foes := layer.pick(cam, chest, cur, 0, {}, true) == 15
	var point_aim: Vector2 = b.cast_point(chest, 0)
	var terrain_at_chest := rig.sim_at(chest)
	var bars := {15: Rect2(4, 500, 90, 10)}
	var bar_pick := layer.pick(cam, Vector2(40, 505), cur, 0, bars, false)
	var a := cam.unproject_position(tower.global_position)
	var side := cam.unproject_position(tower.global_position + cam.global_basis.x)
	var px_per_m := a.distance_to(side)
	cam.global_transform.origin += cam.global_basis.x * ((a.x - 4.0) / px_per_m)
	var edge := cam.unproject_position(tower.global_position)
	var edge_pick := layer.pick(cam, edge, cur, 0, {}, false)
	_check("picker", visible_body and visible_foes and bar_pick == 15 and edge_pick == 15
			and point_aim.distance_to(terrain_at_chest) < 0.01,
		"visible body %s/%s, edge body %d, drawn bar %d; point aim terrain %s" % [
			visible_body, visible_foes, edge_pick, bar_pick, point_aim.distance_to(terrain_at_chest) < 0.01])
	cam.global_transform = CameraRig.view_at(world.at(tower_at.x, tower_at.y), 1.0)
	b.command(chest, false)
	var deny_target := int(b.bridge.units()[Defs.U_TGT])
	_check("picker", b.bridge.order_kind() == "attack" and deny_target == 15,
		"normal visible deny remains attack on unit %d" % deny_target)

	var creep := UnitView.new()
	layer.add_child(creep)
	creep.alive = true
	creep.kind = Defs.K_MELEE
	creep.team = 1
	creep.height = 2.0
	layer.by_index.resize(17)
	layer.by_index[16] = creep
	cur.resize(17 * Defs.U_STRIDE)
	var cb := 16 * Defs.U_STRIDE
	cur[cb + Defs.U_TEAM] = 1.0
	cur[cb + Defs.U_KIND] = Defs.K_MELEE
	cur[cb + Defs.U_HP] = 420.0
	cur[cb + Defs.U_FLAGS] = Defs.F_ALIVE
	cam.global_transform = CameraRig.view_at(world.at(3200, 1700), 1.0)
	var straddle_bad := 0
	for depth: float in [cam.near - 0.05, cam.near + 0.1]:
		creep.global_position = cam.global_transform * Vector3(0, 0, -depth)
		for prefer: bool in [false, true]:
			if layer.pick(cam, Vector2(960, 540), cur, 0, {}, prefer) == 16:
				straddle_bad += 1
	_check("picker", straddle_bad == 0,
		"enemy creep across/behind near plane: %d false body picks" % straddle_bad)
	view.free()
	world.free()

func _protected_ground_orders() -> void:
	var world := _light_world()
	root.add_child(world)
	var layer := UnitLayer.new()
	layer.world = world
	root.add_child(layer)
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	root.add_child(b)
	b.bridge.new_match(10, false, 7)
	b.bridge.test_quiet()
	b.cur = b.bridge.units()
	b.world = world
	b.units = layer
	var fx := Fx.new()
	root.add_child(fx)
	fx.setup(world, layer)
	b.fx = fx
	var accepted_count := 0
	var marker_count := 0
	var protected_count := 0
	for i: int in [22, 29]:
		var o := i * Defs.U_STRIDE
		var c := Vector2(b.cur[o + Defs.U_X], b.cur[o + Defs.U_Y])
		var direct: Dictionary = b.bridge.ground_order(c.x, c.y, false)
		var goal: Vector2 = direct.get("goal", Vector2.INF)
		if bool(direct.get("ok", false)) and goal.is_finite() and b.bridge.order_kind() == "move":
			accepted_count += 1
		b.order_at(c, false)
		var field := Vector2(fx._click.position.x / Defs.S, fx._click.position.z / Defs.S)
		if field.distance_to(goal) < 0.01:
			marker_count += 1
		b.minimap_click(c, MOUSE_BUTTON_RIGHT)
		var mapped := Vector2(fx._click.position.x / Defs.S, fx._click.position.z / Defs.S)
		if mapped.distance_to(goal) < 0.01:
			marker_count += 1
		if b.bridge.attack_unit(i, int(b.cur[o + Defs.U_ID])) == 1:
			protected_count += 1
	_check("ground", accepted_count == 2 and marker_count == 4 and protected_count == 2,
		"protected inner/core ground accepted %d/2, field+map markers %d/4, explicit attacks refused %d/2" % [
			accepted_count, marker_count, protected_count])
	b.bridge.test_hp(0, 0)
	var before := fx._click.position
	var dead: Dictionary = b.bridge.ground_order(2400, 2400, false)
	b.order_at(Vector2(2400, 2400), false)
	_check("ground", not bool(dead.get("ok", true)) and String(dead.get("reason", "")) == "dead" and fx._click.position == before,
		"dead player explicit rejection %s, no marker painted" % [dead])
	b.free()
	fx.free()
	layer.free()
	world.free()

func _terrain_ray_roundtrip() -> void:
	var world := _light_world()
	root.add_child(world)
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	cam.near = 0.5
	var sites: Array[Vector2] = [
		Vector2(720, 816), Vector2(3056, 3088),
		Vector2(930, 2240), Vector2(2240, 930), Vector2(3773, 1027),
		Vector2(2448, 3952), Vector2(2400, 2400), Vector2(510, 510),
		Vector2(4290, 4290), Vector2(64, 2400),
	]
	var samples := 0
	var bad := 0
	var worst_screen := 0.0
	var worst_height := 0.0
	var worst_ground := 0.0
	var detail := ""
	for zoom: float in [0.8, 1.0, 1.25]:
		for site: Vector2 in sites:
			cam.global_transform = CameraRig.view_at(world.at(site.x, site.y), zoom)
			for offset: Vector2 in [Vector2.ZERO, Vector2(12, 0), Vector2(-12, 0), Vector2(0, 12), Vector2(0, -12)]:
				var p := site + offset
				var original := world.at(p.x, p.y)
				var screen := cam.unproject_position(original)
				var hit := world.ray_ground(cam.project_ray_origin(screen), cam.project_ray_normal(screen))
				var projected := cam.unproject_position(hit)
				var screen_error := projected.distance_to(screen)
				var height_error := absf(hit.y - world.height(hit.x / Defs.S, hit.z / Defs.S))
				var ground_error := Vector2(hit.x / Defs.S, hit.z / Defs.S).distance_to(p)
				samples += 1
				worst_screen = maxf(worst_screen, screen_error)
				worst_height = maxf(worst_height, height_error)
				worst_ground = maxf(worst_ground, ground_error)
				if not hit.is_finite() or screen_error > 1.5 or height_error > 0.03 or ground_error > 8.0:
					bad += 1
					if detail == "":
						detail = "z %.2f site %s offset %s: screen %.3f, height %.4f, ground %.2f" % [
							zoom, site, offset, screen_error, height_error, ground_error]
	_check("rays", bad == 0,
		"%d bank/ramp/lip/deck/rim rays at 3 zooms: %d bad; worst screen %.3f px, height %.4f m, ground %.2f sim %s" % [
			samples, bad, worst_screen, worst_height, worst_ground, detail])
	view.free()
	world.free()

# ------------------------------------------------------------------ 4: aim magnetism

func _aim_and_hidden_target() -> void:
	# Malvessa (Q: unit target, 700 reach) on autopilot, as in the critic's probe
	var g := SimBridge.new()
	g.new_match(8, false, 7)
	g.set_autopilot(true)
	var creep_cases := 0
	var creep_bad := 0
	var creep_hidden := 0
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
		for j in range(30, n):
			var o := j * st
			if u[o + Defs.U_HP] <= 0.0 or int(u[o + Defs.U_TEAM]) != 1 or int(u[o + Defs.U_KIND]) > Defs.K_RANGED:
				continue
			# a creep in the fog can't be clicked or aimed at: use only seen ones
			if int(u[o + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
				continue
			var cp := Vector2(u[o + Defs.U_X], u[o + Defs.U_Y])
			if me.distance_to(cp) > 690.0:
				continue
			# a creep in the fog can't be targeted (spell_target refuses it), so aiming at
			# it rightly takes whatever visible unit is next: not a miss
			if int(u[o + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
				creep_hidden += 1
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
					worst = " (first miss at %s: picked %d, hero %.0f units off, creep flags %d)" % [Defs.clock(g.time()), pick, near_hero, int(u[o + Defs.U_FLAGS])]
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
			for j in range(30, n):
				var o := j * st
				if u[o + Defs.U_HP] > 0.0 and int(u[o + Defs.U_TEAM]) == 1 and hp.distance_to(Vector2(u[o + Defs.U_X], u[o + Defs.U_Y])) < 120.0:
					creep_near = true
					break
			if creep_near:
				tie_cases += 1
				tie_bad += int(g.preview_target(0, hp.x, hp.y) != h)
	# staged near ties too, so the check doesn't rest on how this seed's lanes happen to
	# play out (a seed can go ten minutes without one): at 0:50, a Dusk hero 420 from
	# Malvessa on the mid lane with one of its creeps 40 to 110 off it, on four sides
	var staged := 0
	var staged_bad := 0
	var g2 := SimBridge.new()
	g2.new_match(8, false, 7)
	g2.fast_forward(30 * 50)
	var u2 := g2.units()
	var creep := -1
	for j in range(30, u2.size() / st):
		var o := j * st
		if u2[o + Defs.U_HP] > 0.0 and int(u2[o + Defs.U_TEAM]) == 1 and int(u2[o + Defs.U_KIND]) <= Defs.K_RANGED:
			creep = j
			break
	var foe := 5
	var at := Vector2(2100, 2700)
	g2.test_place(0, 1800, 3000)
	g2.test_place(foe, at.x, at.y)
	for d in ([40.0, 80.0, 110.0] if creep >= 0 else []):
		for a in 4:
			var cp: Vector2 = at + Vector2.from_angle(a * PI * 0.5) * float(d)
			g2.test_place(creep, cp.x, cp.y)
			if int(g2.units()[foe * st + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
				continue
			staged += 1
			staged_bad += int(g2.preview_target(0, at.x, at.y) != foe)
	_check("aim", creep_cases > 0 and creep_bad == 0,
		"aim at the centre of a creep with an enemy hero within 260: %d of %d took the creep (or a hero under 50 units off; %d creeps in the fog skipped)%s" % [creep_cases - creep_bad, creep_cases, creep_hidden, worst])
	_check("aim", staged > 0 and tie_bad == 0 and staged_bad == 0,
		"aim at an enemy hero with an enemy creep within 120: %d of %d took the hero in the match, %d of %d staged ones (creep 40-110 off)" % [tie_cases - tie_bad, tie_cases, staged - staged_bad, staged])
	_check("hidden", hidden_bad == 0,
		"aim at an F_HIDDEN enemy hero in reach: %d of %d aims targeted it (sim preview_target)" % [hidden_bad, hidden_cases])

# ------------------------------------------------------------------ 6: select, inspect, sell

func _key(b: Battle, key: Key) -> void:
	var e := InputEventKey.new()
	e.physical_keycode = key
	e.pressed = true
	b._unhandled_input(e)

func _key_up(b: Battle, key: Key) -> void:
	var e := InputEventKey.new()
	e.physical_keycode = key
	e.pressed = false
	b._unhandled_input(e)

## The first playtest's controls, sent through Battle._unhandled_input as keys arrive:
##   F1      a tap centres the camera on the hero at once and leaves it there; held, the
##           camera follows the hero until the key is let go, then stays put
##   1-6     a Watchlight's slot key aims it; T never does
##   T       aims a Lodestar Scroll: the plan lands beside the allied tower nearest the
##           aim, a right click cancels, a minimap click reads it (the channel and its
##           landing marker show), S breaks it and keeps the scroll; a read to the end lands
##           there, spends the scroll and starts its cooldown, and T then refuses
##   Tab     with the shop open, Tab + click on an upgrade makes it the quick-buy goal (no
##           scoreboard, nothing bought, a double click doesn't undo it, a plain click only
##           picks); with the shop closed Tab still shows the scores
func _controls() -> void:
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(8, false, 7)
	b.bridge.test_quiet()
	b.shop_items = SimBridge.shop()
	b.stats = b.bridge.hero_state(0)
	b.cur = b.bridge.units()
	var tpi := b.bridge.tp_info()
	b.tp_item = int(tpi["item"])
	b.tp_channel = float(tpi["channel"])
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	var world := _light_world()
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	var rig := CameraRig.new()
	rig.cam = cam
	rig.world = world
	b.rig = rig
	b.add_child(rig)
	root.add_child(b)
	hud.init_shop(b.bridge.hero())
	# F1 tapped: on the hero at once, and left there once the key is up
	var me := Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y])
	var want := CameraRig.follow_point(me, rig.zoom)
	rig.follow = false
	rig.focus = Vector2(2400, 2400)
	_key(b, KEY_F1)
	var tap_at := rig.focus
	var held_down := rig.held
	_key_up(b, KEY_F1)
	var hero := me
	for k in 10:
		hero += Vector2(36, -24)
		rig.update(0.1, hero, true, true)
	var tap_stays := rig.focus.distance_to(want)
	# held: it follows the walking hero, and stops when let go
	_key(b, KEY_F1)
	for k in 20:
		hero += Vector2(36, -24)
		rig.update(0.1, hero, true, true)
	var lag := rig.focus.distance_to(CameraRig.follow_point(hero, rig.zoom))
	var held_mid := rig.held
	# the "Follow hero" button stays away while F1 holds the camera on the hero
	var button_held := hud.follow_button_shown()
	_key_up(b, KEY_F1)
	var button_after := hud.follow_button_shown()
	var let_go := rig.focus
	for k in 10:
		hero += Vector2(36, -24)
		rig.update(0.1, hero, true, true)
	var drift := rig.focus.distance_to(let_go)
	_check("controls", tap_at.distance_to(want) < 1.0 and held_down and tap_stays < 1.0 and held_mid and lag < 60.0
			and not rig.held and drift < 0.5 and not rig.follow and not button_held and button_after,
		"F1: a tap centres on the hero (%.1f off) and stays (%.1f off after it walks on); held, the camera follows %.0f behind (Follow button shown %s); let go, it drifts %.1f (button %s)" % [
			tap_at.distance_to(want), tap_stays, lag, button_held, drift, button_after])
	# a Watchlight from its slot key; T aims a teleport instead
	b.bridge.test_gold(1500)
	var waited := 0
	while int(b.bridge.ward_info()["stock"]) <= 0 and waited < 10:
		b.bridge.fast_forward(30 * 30)
		waited += 1
	var ward_bought := b.bridge.buy(SimBridge.ward_item())
	b.stats = b.bridge.hero_state(0)
	b.cur = b.bridge.units()
	var ws := (b.stats["slots"] as PackedInt32Array).find(SimBridge.ward_item())
	var ss := (b.stats["slots"] as PackedInt32Array).find(b.tp_item)
	if ws >= 0:
		_key(b, (KEY_1 + ws) as Key)
	var ward_aim := b.aim_ward and not b.aim_tp
	_key(b, KEY_T)
	var t_aim := b.aim_tp and not b.aim_ward
	_key(b, KEY_ESCAPE)
	var esc := not b.aim_tp and not b.aim_ward
	if ss >= 0:
		_key(b, (KEY_1 + ss) as Key)
	else:
		_key(b, KEY_T)
	var slot_aim := b.aim_tp and not b.aim_ward
	_check("controls", ward_bought and ws >= 0 and ward_aim and t_aim and esc and ss < 0 and slot_aim,
		"a Watchlight (slot %d) aims from its key %s; T then aims a teleport %s, not the ward; Esc clears both %s; dedicated TP has no item slot and aims from T %s" % [
			ws + 1, ward_aim, t_aim, esc, slot_aim])
	# T: aim a teleport at Dawn's mid outer tower
	var tw := -1
	for i in range(10, b.cur.size() / Defs.U_STRIDE):
		var o := i * Defs.U_STRIDE
		if int(b.cur[o + Defs.U_KIND]) == Defs.K_TOWER and int(b.cur[o + Defs.U_TEAM]) == 0 \
				and int(b.cur[o + Defs.U_LANE]) == 1 and int(b.cur[o + Defs.U_TIER]) == 0:
			tw = i
	var tp_at := Vector2(b.cur[tw * Defs.U_STRIDE + Defs.U_X], b.cur[tw * Defs.U_STRIDE + Defs.U_Y]) if tw >= 0 else Vector2.ZERO
	var aim_at := tp_at + Vector2(150, -150)
	_key(b, KEY_T)
	var aiming := b.aim_tp
	var plan := b.bridge.tp_plan(aim_at.x, aim_at.y)
	b.aim_plan = plan
	var mm_aim := hud.minimap_tp_targets()
	var mm_aim_ok := bool(mm_aim["aiming"]) and (mm_aim["landing"] as Vector2).distance_to(plan["dest"]) < 1.0 \
		and (mm_aim["tower"] as Vector2).distance_to(tp_at) < 1.0
	var dest: Vector2 = plan["dest"]
	var plan_ok := int(plan["structure"]) == tw and dest.distance_to(tp_at) > 100.0 and dest.distance_to(tp_at) <= 360.0 \
		and not bool(plan["too_close"]) and bool(plan["ready"])
	var rc := InputEventMouseButton.new()
	rc.button_index = MOUSE_BUTTON_RIGHT
	rc.pressed = true
	b._unhandled_input(rc)
	var cancelled := not b.aim_tp
	_key(b, KEY_T)
	hud._toast = ""
	hud._toast_t = 0.0
	b.bridge.take_cues()
	hud._vp = Vector2(1920, 1080)
	hud.rects["minimap"] = Hud.map_rect(hud._vp)
	var mm_rect: Rect2 = hud.rects["minimap"]
	var alt_click := InputEventMouseButton.new()
	alt_click.button_index = MOUSE_BUTTON_LEFT
	alt_click.pressed = true
	alt_click.alt_pressed = true
	alt_click.position = mm_rect.position + aim_at / Defs.SIZE * mm_rect.size
	alt_click.global_position = alt_click.position
	hud._input(alt_click)
	var alt_confirmed := not b.aim_tp
	b._handle_cues(b.bridge.take_cues())
	b.teleports = b.bridge.teleports()
	var no_tp_toast := hud._toast_t <= 0.0
	var mm_chan := hud.minimap_tp_targets()
	var mm_chan_list: Array = mm_chan["channeling"]
	var mm_chan_ok := mm_chan_list.size() == 1 and (mm_chan_list[0]["landing"] as Vector2).distance_to(dest) < 1.0 \
		and (mm_chan_list[0]["tower"] as Vector2).distance_to(tp_at) < 1.0
	# P1 #14: channel bar and warning/toast rows never overlap at 1920x1080 or 1920x1248
	var ch_clear := true
	for sz: Vector2 in [Vector2(1920, 1080), Vector2(1920, 1248)]:
		var ch := Hud.channel_rect(sz)
		var warn := Hud.message_rect(sz, 520.0, 46.0)
		var tst := Hud.message_rect(sz, 480.0, 42.0)
		var st_y := Hud.status_origin(sz).y
		ch_clear = ch_clear and warn.end.y < ch.position.y and tst.end.y < ch.position.y and ch.end.y < st_y
	_check("controls", ch_clear and no_tp_toast and mm_aim_ok and mm_chan_ok,
		"P1 #14 TP HUD: channel/message clear at 1080p & 1248p %s, no overlapping TP start toast %s, minimap TP aim %s & channel %s" % [
			ch_clear, no_tp_toast, mm_aim_ok, mm_chan_ok])
	var info := b.bridge.tp_info()
	var marks := b.bridge.teleports()
	var reading := alt_confirmed and bool(info["reading"]) and not b.aim_tp and marks.size() == 5 and int(marks[0]) == 0 \
		and int(marks[1]) == 0 and Vector2(marks[2], marks[3]).distance_to(dest) < 1.0
	# P0 #09: middle-click and auxiliary buttons over the minimap must never issue a move or break TP
	var mm_vp := Vector2(1920, 1080)
	hud._vp = mm_vp
	hud.rects = {"minimap": Hud.map_rect(mm_vp)}
	var mm_mid := (hud.rects["minimap"] as Rect2).get_center()
	var mm_focus0 := rig.focus
	for btn: int in [MOUSE_BUTTON_MIDDLE, MOUSE_BUTTON_XBUTTON1]:
		_click(hud, mm_mid, btn)
	for t in 3:
		b.bridge.tick()
	var tp_kept := bool(b.bridge.tp_info()["reading"]) and b.bridge.teleports().size() == 5 \
		and rig.focus.distance_to(mm_focus0) < 0.5 and not hud._drag_map
	_key(b, KEY_S)
	info = b.bridge.tp_info()
	var broke := not bool(info["reading"]) and int(info["held"]) == 1 and float(info["cd"]) <= 0.0 and b.bridge.teleports().is_empty()
	# middle/aux click over minimap while idle and while attack-armed: no move order, arming stays
	b.cur = b.bridge.units()
	var pos_idle0 := Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y])
	for btn: int in [MOUSE_BUTTON_MIDDLE, MOUSE_BUTTON_XBUTTON1]:
		_click(hud, mm_mid, btn)
	for t in 10:
		b.bridge.tick()
	b.cur = b.bridge.units()
	var idle_still := Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y]).distance_to(pos_idle0) < 1.0 and rig.focus.distance_to(mm_focus0) < 0.5
	b.attack_armed = true
	for btn: int in [MOUSE_BUTTON_MIDDLE, MOUSE_BUTTON_XBUTTON1]:
		_click(hud, mm_mid, btn)
	for t in 10:
		b.bridge.tick()
	b.cur = b.bridge.units()
	var armed_still := b.attack_armed and Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y]).distance_to(pos_idle0) < 1.0
	b.attack_armed = false
	_check("controls", tp_kept and idle_still and armed_still,
		"minimap middle/aux clicks ignored: TP channel kept %s, idle stayed put %s, attack-armed kept and stayed put %s" % [
			tp_kept, idle_still, armed_still])
	_key(b, KEY_T)
	b.minimap_click(aim_at, MOUSE_BUTTON_LEFT)
	for t in ceili(b.tp_channel * 30.0) + 3:
		b.bridge.tick()
	b.cur = b.bridge.units()
	info = b.bridge.tp_info()
	var landed := Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y])
	var land_ok := landed.distance_to(dest) < 60.0 and landed.distance_to(tp_at) > 80.0 and int(info["held"]) == 0 \
		and float(info["cd"]) > 60.0 and not bool(info["reading"])
	_key(b, KEY_T)
	var refused := not b.aim_tp
	_check("controls", tw >= 0 and aiming and plan_ok and cancelled and reading and broke and land_ok and refused,
		"T: aims a teleport %s landing (%.0f, %.0f), %.0f from the mid tower (unit %d, plan %d); right click cancels %s; a minimap click reads it %s (marker %s); S breaks it and keeps the scroll %s; read to the end it lands %.0f from the plan, %.0f from the tower, scroll spent, cooldown %.0f s %s; T then refuses %s" % [
			aiming, dest.x, dest.y, dest.distance_to(tp_at), tw, int(plan["structure"]), cancelled, reading, marks, broke,
			landed.distance_to(dest), landed.distance_to(tp_at), float(info["cd"]), land_ok, refused])
	# Away from the shops that sell it, a bought scroll waits in the stash for the
	# courier (or the trip home), not in the scroll slot.
	assert(b.bridge.buy(b.tp_item))
	info = b.bridge.tp_info()
	var outbound_ok := int(info["held"]) == 0 and int(info["owned"]) == 1 and int(info["cargo"]) == 0
	_check("controls", outbound_ok,
		"a TP bought away from its shops waits in the stash: held %d, owned %d, cargo %d" % [
			int(info["held"]), int(info["owned"]), int(info["cargo"])])
	# Tab + click in the open shop: the quick-buy goal, no scoreboard, nothing bought
	var vp := Vector2(1920, 1080)
	# auto-buy would spend on the new goal at once; this check is about what Tab + click does
	b.bridge.set_auto_buy(false)
	b.toggle_shop()
	var up := 9
	hud._shop_tab = Hud.item_tab(up)
	hud.rects = Hud.shop_rects(vp, hud._shop_tab)
	var g0 := int(b.bridge.hero_state(0)["gold"])
	_key(b, KEY_TAB)
	var no_board := b.tab_held and not b.scoreboard
	var cell: Rect2 = hud.rects["shop_row%d" % up]
	_click(hud, cell.get_center())
	_click(hud, cell.get_center(), MOUSE_BUTTON_LEFT, true)
	# and with Tab down a right-click (which buys in the shop) does nothing
	_click(hud, cell.get_center(), MOUSE_BUTTON_RIGHT)
	var hs := b.bridge.hero_state(0)
	var goal_ok := int(hs["goal"]) == up and int(hs["gold"]) == g0 and not b.scoreboard
	_key_up(b, KEY_TAB)
	var released := not b.tab_held and not b.scoreboard
	var other := -1
	for k in Hud.tab_items(hud._shop_tab):
		if k != up and other < 0:
			other = k
	_click(hud, (hud.rects["shop_row%d" % other] as Rect2).get_center())
	var pick_only := int(b.bridge.hero_state(0)["goal"]) == up and hud._shop_pick == other
	b.toggle_shop()
	_key(b, KEY_TAB)
	var board := b.scoreboard
	_key_up(b, KEY_TAB)
	_check("controls", no_board and goal_ok and released and pick_only and board and not b.scoreboard,
		"Tab in the open shop shows no scores %s; Tab + click (and a double click, then a right-click) sets %s as the quick-buy goal and buys nothing %s (goal %d, gold %d -> %d); let go %s; a plain click on %s only picks it %s; shop closed, Tab shows the scores %s" % [
			no_board, b.shop_items[up][0], goal_ok, int(hs["goal"]), g0, int(hs["gold"]), released, b.shop_items[other][0], pick_only, board])
	b.queue_free()
	view.queue_free()
	world.queue_free()

## Pings, sent as the clicks arrive: Alt + left click on the field pings the ground under
## the cursor (on an enemy tower: a push), the sim's cue reaches the HUD (minimap rings in
## the call's colour) and the marker shows there; Dawn's bots take up the call and head
## for the tower; a fourth ping within 5 s is refused with a toast; Alt + click on the
## minimap pings that spot (a gathering) without moving the camera.
func _pings() -> void:
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(8, false, 7)
	# four minutes in: the bots are in their lanes
	b.bridge.fast_forward(30 * 240)
	b.bridge.take_cues()
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	var world := _light_world()
	b.world = world
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	var rig := CameraRig.new()
	rig.cam = cam
	rig.world = world
	b.rig = rig
	b.add_child(rig)
	root.add_child(b)
	b._make_ping_marks()
	# Dusk's mid outer tower, under the middle of the screen
	var tw := -1
	for i in range(10, b.cur.size() / Defs.U_STRIDE):
		var o := i * Defs.U_STRIDE
		if int(b.cur[o + Defs.U_KIND]) == Defs.K_TOWER and int(b.cur[o + Defs.U_TEAM]) == 1 \
				and int(b.cur[o + Defs.U_LANE]) == 1 and int(b.cur[o + Defs.U_TIER]) == 0:
			tw = i
	var tp := Vector2(b.cur[tw * Defs.U_STRIDE + Defs.U_X], b.cur[tw * Defs.U_STRIDE + Defs.U_Y]) if tw >= 0 else Vector2(2400, 2400)
	rig.follow = false
	rig.jump(tp)
	var centre := Vector2(960, 540)
	var under := rig.sim_at(centre)
	var near_bots: Array[float] = []
	for j in range(1, 5):
		near_bots.append(Vector2(b.cur[j * Defs.U_STRIDE + Defs.U_X], b.cur[j * Defs.U_STRIDE + Defs.U_Y]).distance_to(tp))
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = true
	e.alt_pressed = true
	e.position = centre
	b._unhandled_input(e)
	var ps := b.bridge.pings()
	var placed := ps.size() == 5 and Vector2(ps[0], ps[1]).distance_to(under) < 1.0 and int(ps[2]) == 1 and int(ps[4]) == 0
	var cues := b.bridge.take_cues()
	var cue_ok := false
	for k in range(0, cues.size(), Defs.C_STRIDE):
		if int(cues[k]) == Defs.Cue.PING and int(cues[k + 4]) == 0 and int(cues[k + 5]) == 1:
			cue_ok = true
	b._handle_cues(cues)
	b.pings = ps
	var mm_rings0 := hud.minimap_ping_rings()
	var rings := mm_rings0.size() == 1 and (mm_rings0[0][2] as Color).is_equal_approx(Defs.PING_C[1])
	var call_labeled := hud._alert == "Push mid tower" and hud._alert_t > 0.0
	# P2 #24: minimap ping ring pauses when battle.paused and keeps independent red tower alarms
	b.paused = true
	hud.alert("Your tower is under attack", Vector2(1200, 3600))
	hud._process(5.0)
	var paused_rings := hud.minimap_ping_rings()
	var paused_ok := paused_rings.size() == 2
	b.paused = false
	hud._process(3.5) # expires the 3 s red alarm, keeps the sim-backed 4 s team ping
	var alarm_split_ok := hud._pings.is_empty() and hud.minimap_ping_rings().size() == 1
	b._update_ping_marks()
	var mark := b._ping_marks[0]
	var mark_ok := mark.visible and Vector2(mark.global_position.x, mark.global_position.z).distance_to(under * Defs.S) < 0.1 \
		and not b._ping_marks[1].visible
	var answering := b.bridge.ping_answering()
	# ten seconds on, the bots on the call are nearer the tower
	for t in 300:
		b.bridge.tick()
	b.pings = b.bridge.pings()
	var expired_ok := hud.minimap_ping_rings().is_empty()
	b.cur = b.bridge.units()
	var closer := 0
	for j in answering:
		var d := Vector2(b.cur[j * Defs.U_STRIDE + Defs.U_X], b.cur[j * Defs.U_STRIDE + Defs.U_Y]).distance_to(tp)
		if d < near_bots[j - 1] - 300.0 or d < 900.0:
			closer += 1
	_check("pings", tw >= 0 and placed and cue_ok and rings and call_labeled and paused_ok and alarm_split_ok and expired_ok and mark_ok and answering.size() >= 2 and closer >= 2,
		"Alt + click on Dusk's mid tower (unit %d, %.0f off) pings it as a push %s (%s); cue %s, minimap rings %s, player label \"%s\" %s, pause-safe %s, red alarm independent %s, sim expiry %s, marker %s; %d bots take call (%s), %d closer" % [
			tw, under.distance_to(tp), placed, ps, cue_ok, rings, hud._alert, call_labeled, paused_ok, alarm_split_ok, expired_ok, mark_ok, answering.size(), answering, closer])
	# the rate limit: three pings in any five seconds
	b.bridge.take_cues()
	var spot := Vector2(1500, 1500)
	var n_ok := 0
	for k in 3:
		if b.bridge.ping(spot.x + 40.0 * k, spot.y) >= 0:
			n_ok += 1
	hud._toast = ""
	b.ping(spot)
	var refused := hud._toast.begins_with("Too many pings") and b.bridge.pings().size() / 5 == 3
	for t in 160:
		b.bridge.tick()
	b.bridge.take_cues()
	# Alt + click on the minimap: a ping there (open ground: a gathering), the camera stays
	var vp := Vector2(1920, 1080)
	hud._vp = vp
	hud.rects = {"minimap": Hud.map_rect(vp)}
	var mm: Rect2 = hud.rects["minimap"]
	# Dawn's jungle by its hard camp, away from towers and lanes
	var click := mm.position + mm.size * Vector2(0.3125, 0.3125)
	var want := hud._map_point(click)
	var focus0 := rig.focus
	hud._pings.clear()
	var me := InputEventMouseButton.new()
	me.button_index = MOUSE_BUTTON_LEFT
	me.pressed = true
	me.alt_pressed = true
	me.position = click
	me.global_position = click
	hud._input(me)
	ps = b.bridge.pings()
	var last := ps.size() - 5
	var mm_ok := last >= 0 and Vector2(ps[last], ps[last + 1]).distance_to(want) < 1.0 and int(ps[last + 2]) == 3 \
		and rig.focus.distance_to(focus0) < 0.5 and not hud._drag_map
	b._handle_cues(b.bridge.take_cues())
	b.pings = ps
	var mm_all := hud.minimap_ping_rings()
	var mm_rings := mm_all.size() == 1 and (mm_all[0][2] as Color).is_equal_approx(Defs.PING_C[3]) and hud._alert.begins_with("Gather")
	_check("pings", n_ok == 3 and refused and mm_ok and mm_rings,
		"three pings in a moment pass (%d), a fourth is refused with a toast %s; Alt + click on the minimap pings that spot as a gathering, the camera stays %s, rings in the gather colour with label \"%s\" %s" % [
			n_ok, refused, mm_ok, hud._alert, mm_rings])
	b.queue_free()
	view.queue_free()
	world.queue_free()

func _recorder_audio() -> void:
	# Master bus AudioEffectCapture hookup + teardown without disturbing existing effects.
	var master := AudioServer.get_bus_index(Recorder.AUDIO_BUS)
	var before_n := AudioServer.get_bus_effect_count(master)
	var attached := Recorder.attach_audio_capture()
	var during_n := AudioServer.get_bus_effect_count(master)
	var cap_ok := attached and Recorder.has_audio_capture() and during_n == before_n + 1 \
		and AudioServer.get_bus_effect(master, during_n - 1) is AudioEffectCapture \
		and AudioServer.is_bus_effect_enabled(master, during_n - 1)
	# Stream synthetic stereo f32le PCM frames to a temp file and verify byte length.
	var tmp_a := "/tmp/eclipse_probe_audio_%d.f32" % OS.get_process_id()
	var tmp_v := "/tmp/eclipse_probe_video_%d.mp4" % OS.get_process_id()
	var tmp_o := "/tmp/eclipse_probe_muxed_%d.mp4" % OS.get_process_id()
	var rate := 48000
	var n_frames := 24000  # 0.5 s stereo
	var frames := PackedVector2Array()
	frames.resize(n_frames)
	for i in n_frames:
		var s := 0.2 * sin(TAU * 440.0 * float(i) / float(rate))
		frames[i] = Vector2(s, -s)
	var fa := FileAccess.open(tmp_a, FileAccess.WRITE)
	var wrote := Recorder.write_pcm_frames(fa, frames)
	if fa != null:
		fa.flush()
		fa.close()
	var pcm_size := Recorder._file_size(tmp_a)
	Recorder.detach_audio_capture()
	var after_n := AudioServer.get_bus_effect_count(master)
	var detached_ok := not Recorder.has_audio_capture() and after_n == before_n
	var trim_ok := absf(Recorder.compute_audio_trim(48000, 48000, 0.75, 0.0) - 0.25) < 0.01 \
		and Recorder.compute_audio_trim(0, 48000, 1.0, 0.0) == 0.0
	var mux_ok := true
	var streams_ok := true
	var fallback_ok := true
	if FileAccess.file_exists(Recorder.FFMPEG):
		var out := []
		var mk_rc := OS.execute(Recorder.FFMPEG, ["-y", "-nostdin", "-hide_banner", "-loglevel", "error",
			"-f", "lavfi", "-i", "color=c=navy:s=160x90:r=30:d=0.4",
			"-c:v", "libx264", "-pix_fmt", "yuv420p", tmp_v], out, true)
		mux_ok = mk_rc == 0 and Recorder.mux_video_and_audio(tmp_v, tmp_a, tmp_o, rate, 0.1)
		if mux_ok and FileAccess.file_exists(Recorder.FFPROBE):
			var pout := []
			var prc := OS.execute(Recorder.FFPROBE, ["-v", "error", "-show_entries", "stream=codec_type,codec_name",
				"-of", "default=noprint_wrappers=1:nokey=1", tmp_o], pout, false)
			var txt := String(pout[0]) if not pout.is_empty() else ""
			streams_ok = prc == 0 and txt.contains("video") and txt.contains("audio") and txt.contains("aac")
		# Graceful fallback when audio file is missing or zero-length.
		var empty_a := "/tmp/eclipse_probe_empty_%d.f32" % OS.get_process_id()
		var ef := FileAccess.open(empty_a, FileAccess.WRITE)
		if ef != null:
			ef.close()
		fallback_ok = not Recorder.mux_video_and_audio(tmp_v, empty_a, tmp_o + ".nope.mp4", rate, 0.0)
		DirAccess.remove_absolute(empty_a)
	for p in [tmp_a, tmp_v, tmp_o, tmp_o + ".nope.mp4"]:
		if FileAccess.file_exists(p):
			DirAccess.remove_absolute(p)
	_check("rec_aud", cap_ok and detached_ok and wrote == n_frames and pcm_size == n_frames * 8 and trim_ok and mux_ok and streams_ok and fallback_ok,
		"AudioEffectCapture hookup %s (effects %d->%d->%d), pcm %d frames (%d bytes), trim %s, ffmpeg mux %s (video+aac %s), zero-audio fallback %s" % [
			cap_ok, before_n, during_n, after_n, wrote, pcm_size, trim_ok, mux_ok, streams_ok, fallback_ok])

func _meta_ping_and_chat_wheel() -> void:
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	var world := _light_world()
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.world = world
	b.bridge.new_match(0, false, 7)
	b.bridge.fast_forward(60)
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	b.spells = SimBridge.spells(0)
	b.shop_items = SimBridge.shop()
	b.jungle = b.bridge.jungle()
	b.shrine = b.bridge.shrine()
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	var rig := CameraRig.new()
	rig.cam = cam
	rig.world = world
	b.rig = rig
	b.add_child(rig)
	b.units = UnitLayer.new()
	b.fx = Fx.new()
	b.overlay = Overlay.new()
	b.add_child(b.units)
	b.add_child(b.fx)
	b.add_child(b.overlay)
	b.ping_life = SimBridge.ping_life()
	root.add_child(b)
	b.bridge.take_cues()
	# 1. Windows-keyboard Meta + Left-Click on 3D world pings Dusk's mid outer tower + rally ack.
	var tw := -1
	for i in range(10, b.cur.size() / Defs.U_STRIDE):
		var o := i * Defs.U_STRIDE
		if int(b.cur[o + Defs.U_KIND]) == Defs.K_TOWER and int(b.cur[o + Defs.U_TEAM]) == 1 \
				and int(b.cur[o + Defs.U_LANE]) == 1 and int(b.cur[o + Defs.U_TIER]) == 0:
			tw = i
	var tp := Vector2(b.cur[tw * Defs.U_STRIDE + Defs.U_X], b.cur[tw * Defs.U_STRIDE + Defs.U_Y])
	rig.follow = false
	rig.jump(tp)
	var centre := Vector2(960, 540)
	var under := rig.sim_at(centre)
	var we := InputEventMouseButton.new()
	we.button_index = MOUSE_BUTTON_LEFT
	we.pressed = true
	we.meta_pressed = true
	we.position = centre
	b._unhandled_input(we)
	var ps := b.bridge.pings()
	var world_meta_ok := ps.size() == 5 and Vector2(ps[0], ps[1]).distance_to(under) < 1.0 and int(ps[2]) == 1
	var ack_ok := b.bridge.last_call_responders().size() >= 1 and hud._rally_ack_t > 0.0 and hud._rally_ack.contains("responding")
	# 2. Windows-keyboard Meta + Left-Click on minimap pings without moving camera.
	var vp := Vector2(1920, 1080)
	hud._vp = vp
	hud.rects = {"minimap": Hud.map_rect(vp)}
	var mm: Rect2 = hud.rects["minimap"]
	var mclick := mm.position + mm.size * Vector2(0.29, 0.44)
	var mwant := hud._map_point(mclick)
	var focus0 := rig.focus
	var me := InputEventMouseButton.new()
	me.button_index = MOUSE_BUTTON_LEFT
	me.pressed = true
	me.meta_pressed = true
	me.position = mclick
	me.global_position = mclick
	hud._input(me)
	ps = b.bridge.pings()
	var last := ps.size() - 5
	var mm_meta_ok := last >= 5 and Vector2(ps[last], ps[last + 1]).distance_to(mwant) < 1.0 \
		and int(ps[last + 2]) == 3 and rig.focus.distance_to(focus0) < 0.5
	# Verify Cmd/Meta + Q skill learning still works with no conflict.
	var rank0 := b.bridge.rank(0, 0)
	var lq := InputEventKey.new()
	lq.physical_keycode = KEY_Q
	lq.pressed = true
	lq.meta_pressed = true
	b._unhandled_input(lq)
	var learn_ok := b.bridge.rank(0, 0) == rank0 + 1
	_check("metapng", world_meta_ok and ack_ok and mm_meta_ok and learn_ok,
		"Meta+LeftClick world ping %s (rally ack \"%s\" %s), minimap ping %s, Meta+Q learn %s" % [
			world_meta_ok, hud._rally_ack, ack_ok, mm_meta_ok, learn_ok])

	# 3. `Y` hotkey 6-option radial chat wheel: open, hover all 6 sectors, right-click & Esc cancel
	#    (zero leaked move/attack orders), select via Y release AND via left-click, verify sim chat_messages.
	b.bridge.stop()
	b.bridge.take_cues()
	var y_down := InputEventKey.new()
	y_down.physical_keycode = KEY_Y
	y_down.pressed = true
	b._unhandled_input(y_down)
	var open_ok := b.chat_wheel_open and b.chat_wheel_sector == -1 \
		and hud.mouse_over_ui_at(b.chat_wheel_center) and hud.blocks_edge_pan_at(b.chat_wheel_center)
	var hover_ok := true
	for s in 6:
		var pt := Hud.wheel_sector_center(b.chat_wheel_center, s)
		var mv := InputEventMouseMotion.new()
		mv.position = pt
		mv.global_position = pt
		hud._input(mv)
		if b.chat_wheel_sector != s:
			hover_ok = false
	# Right-click cancels wheel cleanly without issuing any move/attack order.
	var rc := InputEventMouseButton.new()
	rc.button_index = MOUSE_BUTTON_RIGHT
	rc.pressed = true
	rc.position = Hud.wheel_sector_center(b.chat_wheel_center, 0)
	rc.global_position = rc.position
	hud._input(rc)
	var rc_cancel_ok := not b.chat_wheel_open and b.bridge.order_kind() == "idle" and b.bridge.chat_messages().is_empty()
	# Esc cancels wheel without pausing the match.
	b._unhandled_input(y_down)
	var esc := InputEventKey.new()
	esc.physical_keycode = KEY_ESCAPE
	esc.pressed = true
	b._unhandled_input(esc)
	var esc_cancel_ok := not b.chat_wheel_open and not b.paused and b.bridge.chat_messages().is_empty()
	# Open with Y, hover sector 0 (Push!), release Y -> executes Push! and writes [Allies] callout.
	b._unhandled_input(y_down)
	var mv0 := InputEventMouseMotion.new()
	mv0.position = Hud.wheel_sector_center(b.chat_wheel_center, 0)
	mv0.global_position = mv0.position
	hud._input(mv0)
	var y_up := InputEventKey.new()
	y_up.physical_keycode = KEY_Y
	y_up.pressed = false
	b._unhandled_input(y_up)
	var cues_push := b.bridge.take_cues()
	b._handle_cues(cues_push)
	var msgs1 := b.bridge.chat_messages()
	var release_ok := not b.chat_wheel_open and msgs1.size() == 1 and int(msgs1[0][2]) == 0 \
		and String(msgs1[0][3]).contains("[Allies]") and String(msgs1[0][3]).contains("Push!") \
		and hud._chat_feed.size() == 1 and hud._rally_ack_t > 0.0
	# Open with Y, left-click sector 2 (Take Tharvok!) -> executes via click without world order.
	b._unhandled_input(y_down)
	var lc2 := InputEventMouseButton.new()
	lc2.button_index = MOUSE_BUTTON_LEFT
	lc2.pressed = true
	lc2.position = Hud.wheel_sector_center(b.chat_wheel_center, 2)
	lc2.global_position = lc2.position
	hud._input(lc2)
	var cues_boss := b.bridge.take_cues()
	b._handle_cues(cues_boss)
	var msgs2 := b.bridge.chat_messages()
	var click_ok := not b.chat_wheel_open and msgs2.size() == 2 and int(msgs2[1][2]) == 2 \
		and String(msgs2[1][3]).contains("Take Tharvok!") and hud._chat_feed.size() == 2
	# Open with Y, hover sector 3 (Get Back!), release Y -> triggers disengage feedback.
	b._unhandled_input(y_down)
	var mv3 := InputEventMouseMotion.new()
	mv3.position = Hud.wheel_sector_center(b.chat_wheel_center, 3)
	mv3.global_position = mv3.position
	hud._input(mv3)
	b._unhandled_input(y_up)
	b._handle_cues(b.bridge.take_cues())
	var msgs3 := b.bridge.chat_messages()
	var back_ok := msgs3.size() == 3 and int(msgs3[2][2]) == 3 and String(msgs3[2][3]).contains("Get Back!")
	_check("wheel", open_ok and hover_ok and rc_cancel_ok and esc_cancel_ok and release_ok and click_ok and back_ok,
		"Y wheel open %s, 6-sector hover %s, right-click cancel %s, Esc cancel %s, Y-release Push! %s, left-click Tharvok! %s, Get Back! %s" % [
			open_ok, hover_ok, rc_cancel_ok, esc_cancel_ok, release_ok, click_ok, back_ok])
	b.queue_free()
	view.queue_free()
	world.queue_free()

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
	var world := _light_world()
	root.add_child(world)
	rig.world = world
	b.world = world
	b.rig = rig
	b.add_child(rig)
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
	b.bridge.test_ready(1, 1)
	_key(b, KEY_W)
	left.call(at_ally)
	for t in 20:
		b.bridge.tick()
	b.cur = b.bridge.units()
	var cd: PackedFloat32Array = b.bridge.hero_state(0)["cd"]
	_check("select", b.aim_slot == -1 and cd[1] > 0.0 and b.selected == outer,
		"left click with W armed casts it (selection kept): aim %d, W cooldown %.1f, selected %d" % [b.aim_slot, cd[1], b.selected])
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
	# inventory: right click arms the sale, a second one sells; the Lodestar Scroll every
	# hero starts with can't be sold, so two right clicks on it arm and sell nothing
	b.bridge.fast_forward(30 * 200)
	b.bridge.buy(0)
	b.stats = b.bridge.hero_state(0)
	var items: PackedInt32Array = b.stats["items"]
	var slots: PackedInt32Array = b.stats["slots"]
	var scroll := int(b.bridge.tp_info()["item"])
	var s0 := slots.find(0)
	var sc := slots.find(scroll)
	var g0 := int(b.stats["gold"])
	hud.rects = {"inv%d" % s0: Rect2(1500, 950, 62, 62), "inv%d" % sc: Rect2(1570, 950, 62, 62)}
	_click(hud, Vector2(1601, 981), MOUSE_BUTTON_RIGHT)
	_click(hud, Vector2(1601, 981), MOUSE_BUTTON_RIGHT)
	var hs1: Dictionary = b.bridge.hero_state(0)
	var kept: int = (hs1["items"] as PackedInt32Array)[scroll]
	var unsold := sc < 0 and hud._sell_slot == -1 and kept == 0 and int(hs1["tp_scrolls"]) > 0 and int(hs1["gold"]) == g0
	_click(hud, Vector2(1531, 981), MOUSE_BUTTON_RIGHT)
	var after1: PackedInt32Array = b.bridge.hero_state(0)["items"]
	var armed := s0 >= 0 and hud._sell_slot == s0 and after1[0] == items[0]
	_click(hud, Vector2(1531, 981), MOUSE_BUTTON_RIGHT)
	var hs2: Dictionary = b.bridge.hero_state(0)
	var after2: PackedInt32Array = hs2["items"]
	_check("select", unsold and items[0] == 1 and armed and after2[0] == 0 and int(hs2["gold"]) == g0 + SimBridge.sell_value(0),
		"right click on an inventory slot: the scroll (slot %d) twice sells nothing %s (kept %d); held %d in slot %d, first click armed %s (kept %d), second sold (left %d, gold %d -> %d, +%d)" % [
			sc + 1, unsold, kept, items[0], s0 + 1, armed, after1[0], after2[0], g0, int(hs2["gold"]), SimBridge.sell_value(0)])
	b.queue_free()
	view.queue_free()
	world.queue_free()

# ------------------------------------------------------------------ 5: camera framing

func _camera() -> void:
	var edge_default := CameraRig.new()
	_check("camera", CameraRig.EDGE_PAN_DEFAULT and edge_default.edge_pan and CameraRig.PAN_SPEED >= 1200.0,
		"edge pan defaults on at %.0f sim units/s, with no startup delay" % CameraRig.PAN_SPEED)
	edge_default.free()
	var chest := Vector3(0, 1, 0)
	var eye := Vector3(0, 26, 18)
	_check("camera", UnitView.tower_occludes(Vector3(0, 0, 2), 7, chest, eye)
		and not UnitView.tower_occludes(Vector3(4, 0, 2), 7, chest, eye)
		and not UnitView.tower_occludes(Vector3(0, 0, -2), 7, chest, eye),
		"only a tower between the camera and the local hero fades")
	var battle := Battle.new()
	battle.bridge.new_match(9, false, 7)
	battle.cur = battle.bridge.units()
	var bars := Overlay.new()
	bars.setup(battle)
	bars._boss_box = Rect2(885, 400, 150, 30)
	bars._hero_i.append(0)
	bars._hero_anchor.append(Vector2(960, 435))
	bars._hero_tag.append(-1)
	bars._hero_chan.append(0)
	bars._layout_heroes(1.0, Vector2(1920, 1080))
	_check("camera", bars._hero_box[0].end.y < bars._boss_box.position.y,
		"Kardun's plate clears Tharvok's name and bar")
	bars.free()
	battle.free()
	var edge_hud := Hud.new()
	edge_hud.rects = {"topbar": Hud.top_rect(Vector2(1920, 1080))}
	var top_free := not edge_hud.blocks_edge_pan_at(Vector2(960, 2.0))
	var top_body := edge_hud.blocks_edge_pan_at(Vector2(960, 24.0))
	edge_hud._pause = true
	var top_modal := edge_hud.blocks_edge_pan_at(Vector2(960, 2.0))
	edge_hud._pause = false
	edge_hud._drag_map = true
	var top_drag := edge_hud.blocks_edge_pan_at(Vector2(960, 2.0))
	edge_hud.free()
	_check("camera", top_free and top_body and top_modal and top_drag,
		"topmost 4 px strip over clock bar allows north edge-pan %s (body blocks %s, modal blocks %s, active drag blocks %s)" % [
			top_free, top_body, top_modal, top_drag])
	for size: Vector2i in [Vector2i(1920, 1080), Vector2i(1920, 1200), Vector2i(1920, 1248)]:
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
			_check("camera", worst > 0.0, line)
		var rig := CameraRig.new()
		view.add_child(rig)
		rig.cam = cam
		rig.focus = Vector2(2400, 2400)
		cam.global_transform = CameraRig.view_at(Defs.w(2400, 2400), 1.0)
		var fx := Fx.new()
		fx.cam_rig = rig
		fx._shake(Defs.w(100, 100), 0.28)
		fx._shake(Defs.w(2400, 3700), 0.28) # within 1400, below the viewport
		var quiet := rig._trauma == 0.0
		fx._shake(Defs.w(2400, 2400), 0.28)
		_check("camera", quiet and is_equal_approx(rig._trauma, 0.28),
			"offscreen impacts add zero shake, one centred impact adds 0.28")
		fx.free()
		view.free()

# ------------------------------------------------------------------ map boundary

func _boundary() -> void:
	for aspect in [16.0 / 9.0, 16.0 / 10.0]:
		for z in [CameraRig.ZMIN, CameraRig.ZMAX]:
			var ok := true
			var detail := ""
			for corner in [Vector2.ZERO, Vector2(Defs.SIZE, 0), Vector2(Defs.SIZE, Defs.SIZE), Vector2(0, Defs.SIZE)]:
				var focus := CameraRig.clamp_focus(corner, z, aspect)
				var centred := focus.distance_to(corner) < 0.1
				var f := CameraRig.footprint(z, aspect)
				var lo := focus + f.position
				var hi := focus + f.end
				var covered := lo.x >= MapGen.extent_origin() and lo.y >= MapGen.extent_origin() \
					and hi.x <= MapGen.extent_origin() + MapGen.extent_size() and hi.y <= MapGen.extent_origin() + MapGen.extent_size()
				ok = ok and centred and covered
				detail += " [focus %.0f,%.0f; view %.0f,%.0f .. %.0f,%.0f]" % [focus.x, focus.y, lo.x, lo.y, hi.x, hi.y]
			_check("boundary", ok, "aspect %.2f zoom %.2f: corner focuses stay centred and their footprints fit the extended terrain:%s" % [aspect, z, detail])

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
	var outer := 0
	for node: MultiMeshInstance3D in world.tree_nodes:
		for xf: Transform3D in node.get_meta("xforms"):
			var x := xf.origin.x / Defs.S
			var y := xf.origin.z / Defs.S
			if minf(minf(x, y), minf(Defs.SIZE - x, Defs.SIZE - y)) < -900.0:
				outer += 1
	_check("boundary", outer > 100, "extended skirt has %d rim trees beyond the shared layout's forest" % outer)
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
	var cases := [["player", Vector2.ZERO], ["enemy hero up the screen", Vector2(0, 520)], ["enemy hero to the side", Vector2(-400, 0)]]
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

# ------------------------------------------------------------------ round 3: aim = cast

## A World with only its height field (enough for Fx and the camera's ground ray).
func _light_world() -> World:
	var w := World.new()
	w.mg = MapGen.new()
	w.mg.build(World.TERRAIN_RES, 1024)
	return w

## The first effect a cast of hero `h`'s `slot` by the player spawns in `batch`
## (take_spawned rows tagged with the caster), else an empty array.
static func _own_effect(batch: PackedFloat32Array, h: int, slot: int) -> PackedFloat32Array:
	for k in range(0, batch.size(), Defs.E_STRIDE):
		if int(batch[k + 11]) == 0 and int(batch[k + 9]) == h and int(batch[k + 10]) == slot:
			return batch.slice(k, k + Defs.E_STRIDE)
	return PackedFloat32Array()

## Dashes start on open ground in the Dawn half of the mid lane (from the fountain they
## would land on the Dawn core, which then shoves the hero out): a zero-length aim of
## dash `slot` gives the nearest open ground (the plan's dest).
static func _open_start(g: SimBridge, slot: int) -> void:
	var s0 := Vector2(1900, 2900)
	g.test_place(0, s0.x, s0.y)
	var open: Vector2 = g.aim_plan(slot, s0.x, s0.y)["dest"]
	g.test_place(0, open.x, open.y)

## Round 3, P0 1. For every point, dash and unit-target ability at full rank, aimed from
## the Dawn fountain toward the map centre: in range, out of range, and cancelled.
##   point  the preview's spot (plan dest, and Fx's drawn area) is where the spell lands,
##          also from 400 beyond the cast range, where the plan says the hero walks first
##   dash   lands on the plan's end (clamped to its reach), the hero there too
##   unit   the plan's target (an enemy hero, a second one 230 units off) is the one hit,
##          in range and from 350 beyond it, where the plan says the hero walks first
##   cancel a new order while walking (point, unit) or during the cast point (dash) spends
##          no mana or cooldown and nothing lands
func _aim_truth() -> void:
	var world := _light_world()
	root.add_child(world)
	var layer := UnitLayer.new()
	layer.world = world
	root.add_child(layer)
	var fx := Fx.new()
	root.add_child(fx)
	fx.setup(world, layer)
	var dir := Vector2(1, -1).normalized()
	var cases := {"point": [0, 0], "dash": [0, 0], "unit": [0, 0], "cancel": [0, 0]}
	var fails_by := {"point": [], "dash": [], "unit": [], "cancel": []}
	for h in SimBridge.playable_heroes():
		for slot in 4:
			var ab: Dictionary = SimBridge.ability(h, slot)
			var kind: String = ab["aim"]
			if kind != "point" and kind != "dash" and kind != "unit":
				continue
			var name: String = SimBridge.spells(h)[slot][0]
			var reach: float = float(ab["range"]) if kind != "dash" else float((ab["reach"] as PackedFloat32Array)[3])
			for far in [false, true]:
				var g := SimBridge.new()
				g.new_match(h, false, 7)
				g.test_quiet()
				g.test_ready(slot, 4)
				if kind == "dash":
					_open_start(g, slot)
				var u := g.units()
				var me := Vector2(u[Defs.U_X], u[Defs.U_Y])
				var d := reach * 0.6 if not far else reach + (350.0 if kind == "unit" else 400.0)
				var aim := me + dir * d
				if kind == "unit":
					g.test_place(5, aim.x, aim.y)
					var side := aim + dir.orthogonal() * 230.0
					g.test_place(6, side.x, side.y)
				var plan: Dictionary = g.aim_plan(slot, aim.x, aim.y)
				fx.aim(plan, Color.WHITE)
				var drawn := Defs.sim_of(fx._aim_area.global_position)
				var mana0 := float(g.hero_state(0)["mana"])
				var ok := g.cast(slot, aim.x, aim.y)
				var got := _own_effect(g.take_spawned(), h, slot)
				var hit := -1
				for t in 240:
					if not got.is_empty() and (kind != "unit" or hit >= 0):
						break
					g.tick()
					var cues := g.take_cues()
					var batch := g.take_spawned()
					var e := _own_effect(batch, h, slot)
					if got.is_empty():
						got = e
					if kind == "unit" and hit < 0:
						# where the spell struck: a missile's impact cue, else its effect;
						# the unit it struck is the one of the two standing there
						var spots: Array[Vector2] = []
						for k in range(0, cues.size(), Defs.C_STRIDE):
							if int(cues[k]) == Defs.Cue.SPELL_IMPACT and int(cues[k + 4]) == 0 and int(cues[k + 5]) == slot:
								spots.append(Vector2(cues[k + 2], cues[k + 3]))
						var missile := slot == 0 and (h == 3 or h == 8)  # Avalanche, Soul Drain
						if not missile:
							for k in range(0, batch.size(), Defs.E_STRIDE):
								if int(batch[k + 11]) == 0 and int(batch[k + 10]) == slot:
									spots.append(Vector2(batch[k + 4], batch[k + 5]))
						if not spots.is_empty():
							var nu := g.units()
							var p5 := Vector2(nu[5 * Defs.U_STRIDE + Defs.U_X], nu[5 * Defs.U_STRIDE + Defs.U_Y])
							var p6 := Vector2(nu[6 * Defs.U_STRIDE + Defs.U_X], nu[6 * Defs.U_STRIDE + Defs.U_Y])
							var d5 := 1e9
							var d6 := 1e9
							for q in spots:
								d5 = minf(d5, q.distance_to(p5))
								d6 = minf(d6, q.distance_to(p6))
							hit = 5 if d5 < d6 else 6
				var line := ""
				var good := ok
				match kind:
					"point", "dash":
						var dest: Vector2 = plan["dest"]
						var landed := Vector2(got[4], got[5]) if not got.is_empty() else Vector2(-1, -1)
						var want_walk: bool = far and kind == "point"
						good = good and landed.distance_to(dest) < 1.0 and drawn.distance_to(dest) < 1.0 \
							and bool(plan["walk"]) == want_walk and bool(plan["ready"])
						if kind == "dash":
							var nu := g.units()
							var at := Vector2(nu[Defs.U_X], nu[Defs.U_Y])
							good = good and at.distance_to(dest) < 1.0 and me.distance_to(dest) <= reach + 1.0
						elif not far:
							good = good and dest.distance_to(aim) < 1.0
						var nu2 := g.units()
						line = "%s %s: aimed %.0f away, preview %.0f (walk %s, ready %s), drawn %.0f, landed %.0f, off by %.1f, hero %.1f from it" % [
							name, "out of range" if far else "in range", d, me.distance_to(dest), plan["walk"], plan["ready"],
							me.distance_to(drawn), me.distance_to(landed), landed.distance_to(dest),
							Vector2(nu2[Defs.U_X], nu2[Defs.U_Y]).distance_to(dest)]
					"unit":
						good = good and int(plan["target"]) == 5 and hit == 5 and bool(plan["walk"]) == far
						line = "%s %s: aimed %.0f away, preview target %d (walk %s), hit %d" % [
							name, "out of range" if far else "in range", d, int(plan["target"]), plan["walk"], hit]
				cases[kind][0] += 1
				if good:
					cases[kind][1] += 1
				else:
					fails_by[kind].append(line)
				if far:
					print("PROBE preview info  " + line)
				# cancelled: the same aim again, then a new order before it lands
				g.new_match(h, false, 7)
				g.test_quiet()
				g.test_ready(slot, 4)
				if kind == "dash":
					_open_start(g, slot)
				if kind == "unit":
					g.test_place(5, aim.x, aim.y)
				mana0 = float(g.hero_state(0)["mana"])
				var started := g.cast(slot, aim.x, aim.y)
				g.take_spawned()
				if kind == "dash":
					g.stop()
				else:
					# out of range: cancel the walk; in range: cancel the cast point at once
					for t in (8 if far else 0):
						g.tick()
					g.take_spawned()
					var away := me - dir * 200.0
					g.order(away.x, away.y, false)
				var leaked := 0
				for t in 120:
					g.tick()
					g.take_cues()
					if not _own_effect(g.take_spawned(), h, slot).is_empty():
						leaked += 1
				var st: Dictionary = g.hero_state(0)
				var cd: PackedFloat32Array = st["cd"]
				var spent := float(st["mana"]) < mana0 - 0.5 or cd[slot] > 0.0
				cases["cancel"][0] += 1
				if started and leaked == 0 and not spent:
					cases["cancel"][1] += 1
				elif fails_by["cancel"].size() < 4:
					fails_by["cancel"].append("%s %s: started %s, effects %d, spent %s" % [name, "far" if far else "near", started, leaked, spent])
	for kind: String in ["point", "unit"]:
		_check("preview", cases[kind][0] > 0 and cases[kind][0] == cases[kind][1],
			"%s abilities, in and out of range: preview matched the cast in %d of %d %s" % [
				kind, cases[kind][1], cases[kind][0], fails_by[kind]])
	# mobility is cut to two enemy-targeted engages: no ground dash is left to preview
	_check("preview", cases["dash"][0] == 0,
		"dash abilities left in the roster: %d (Phantom Strike and Nether Swap target enemies)" % cases["dash"][0])
	_check("preview", cases["cancel"][0] > 0 and cases["cancel"][0] == cases["cancel"][1],
		"cancelled casts (a new order while walking, stop in the cast point): %d of %d spent nothing and landed nowhere %s" % [
			cases["cancel"][1], cases["cancel"][0], fails_by["cancel"]])
	_aim_battle(world, fx, layer)
	fx.free()
	layer.free()
	world.free()

## The same rule through the client's input path: Rylith's Crystal Nova armed, a
## right-click cancels it (nothing cast); armed again and released on a ground point 1150
## units away, it lands where Battle.aim_at's preview said.
func _aim_battle(world: World, fx: Fx, layer: UnitLayer) -> void:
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
	b.bridge.new_match(2, false, 7)
	b.bridge.test_quiet()
	b.bridge.test_ready(0, 4)
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	b.spells = SimBridge.spells(2)
	var rig := CameraRig.new()
	rig.cam = cam
	rig.world = world
	b.rig = rig
	b.add_child(rig)
	b.units = layer
	b.fx = fx
	b.world = world
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	root.add_child(b)
	var me := Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y])
	var target := me + Vector2(1, -1).normalized() * 1150.0
	cam.global_transform = CameraRig.view_at(world.at(target.x, target.y), 1.0)
	var screen := cam.unproject_position(world.at(target.x, target.y))
	var click := func(button: int) -> void:
		var e := InputEventMouseButton.new()
		e.button_index = button
		e.pressed = true
		e.position = screen
		e.global_position = screen
		b._unhandled_input(e)
	b.begin_aim(0)
	click.call(MOUSE_BUTTON_RIGHT)
	for t in 60:
		b.bridge.tick()
	var cd: PackedFloat32Array = b.bridge.hero_state(0)["cd"]
	_check("preview", b.aim_slot == -1 and cd[0] == 0.0 and b.bridge.take_spawned().is_empty(),
		"Battle: Crystal Nova armed, right-click cancels: aim %d, cooldown %.1f" % [b.aim_slot, cd[0]])
	# P1 #15: quick-cast release over blocking UI (shop, inventory, minimap) cancels instead of casting behind it;
	# right-click on minimap with armed aim cancels without moving; Alt+click on minimap while armed does not ping.
	var vp15 := Vector2(1920, 1080)
	hud._vp = vp15
	hud.rects = {
		"shop_panel": Hud.shop_panel_rect(vp15),
		"minimap": Hud.map_rect(vp15),
		"inv0": Rect2(Hud.console_rect(vp15).end.x - 220, Hud.console_rect(vp15).position.y + 30, 62, 62),
	}
	var ui_cancel_ok := true
	for rkey: String in ["shop_panel", "inv0", "minimap"]:
		b.begin_aim(0)
		var fired := b.release_quick_cast(0, (hud.rects[rkey] as Rect2).get_center())
		ui_cancel_ok = ui_cancel_ok and not fired and b.aim_slot == -1
	var pos0 := Vector2(b.cur[Defs.U_X], b.cur[Defs.U_Y])
	var mm_c := (hud.rects["minimap"] as Rect2).get_center()
	b.begin_aim(0)
	var alt_ev := InputEventMouseButton.new()
	alt_ev.button_index = MOUSE_BUTTON_LEFT
	alt_ev.pressed = true
	alt_ev.alt_pressed = true
	alt_ev.position = mm_c
	alt_ev.global_position = mm_c
	hud._input(alt_ev)
	var no_ping_armed := b.bridge.pings().is_empty() and b.aim_slot == -1
	b.begin_aim(0)
	_click(hud, mm_c, MOUSE_BUTTON_RIGHT)
	var rc_disarmed_spell := b.aim_slot == -1
	b.aim_ward = true
	_click(hud, mm_c, MOUSE_BUTTON_RIGHT)
	var rc_disarmed_ward := not b.aim_ward
	b.attack_armed = true
	_click(hud, mm_c, MOUSE_BUTTON_RIGHT)
	var rc_disarmed_atk := not b.attack_armed
	for t in 15:
		b.bridge.tick()
	var u15 := b.bridge.units()
	var stayed_put := Vector2(u15[Defs.U_X], u15[Defs.U_Y]).distance_to(pos0) < 1.0
	var cd15: PackedFloat32Array = b.bridge.hero_state(0)["cd"]
	_check("preview", ui_cancel_ok and no_ping_armed and rc_disarmed_spell and rc_disarmed_ward and rc_disarmed_atk and stayed_put and cd15[0] == 0.0,
		"P1 #15 armed UI priority: quick-cast release over shop/inv/minimap cancelled %s, Alt+click armed skipped ping %s, minimap right-click disarmed spell %s/ward %s/atk %s without moving %s (cd %.1f)" % [
			ui_cancel_ok, no_ping_armed, rc_disarmed_spell, rc_disarmed_ward, rc_disarmed_atk, stayed_put, cd15[0]])
	hud.rects.clear()
	b.begin_aim(0)
	var plan := b.aim_at(0, screen)
	click.call(MOUSE_BUTTON_LEFT)
	var landed := Vector2(-1, -1)
	for t in 240:
		b.bridge.tick()
		var e := _own_effect(b.bridge.take_spawned(), 2, 0)
		if not e.is_empty():
			landed = Vector2(e[4], e[5])
			break
	var dest: Vector2 = plan["dest"]
	_check("preview", bool(plan["walk"]) and dest.distance_to(target) < 6.0 and landed.distance_to(dest) < 1.0,
		"Battle: Crystal Nova released on a spot %.0f away (range 800): preview %.0f away, walks %s, landed %.1f from it" % [
			me.distance_to(target), me.distance_to(dest), plan["walk"], landed.distance_to(dest)])
	b.free()
	view.free()

# ------------------------------------------------------------------ round 3: deny picks

## Round 3, P0 2, the critic's sample: Malvessa (seed 7) on autopilot for 10 minutes, read
## twice a second with the camera following her. Every creep, deniable ally and enemy
## hero in her attack reach gets the client's real view (UnitLayer.update: pooled, dressed
## models and their heights), and a click on its projected chest, and on the centre of the
## health bar the overlay draws above it, must pick that unit. Before round 3, 104 of 426
## chest clicks on deniable allies picked the other team. The first 20 deny picks are
## then ordered (SimBridge.attack_unit, as a right click) and must become the hero's target.
func _deny_picks() -> void:
	var world := _light_world()
	root.add_child(world)
	var vp := SubViewport.new()
	vp.size = Vector2i(1920, 1080)
	root.add_child(vp)
	var cam := Camera3D.new()
	vp.add_child(cam)
	cam.current = true
	cam.fov = CameraRig.FOV
	var layer := UnitLayer.new()
	layer.world = world
	vp.add_child(layer)
	layer.prewarm()
	var g := SimBridge.new()
	g.new_match(8, false, 7)
	g.set_autopilot(true)
	var bhost := Battle.new()
	bhost.set_process(false)
	bhost.set_process_unhandled_input(false)
	bhost.units = layer
	bhost.world = world
	var rig := CameraRig.new()
	rig.cam = cam
	rig.world = world
	bhost.rig = rig
	var ov := Overlay.new()
	ov.setup(bhost)
	ov.set_process(false)
	var st := Defs.U_STRIDE
	var names := ["enemy creeps", "deniable allies", "enemy heroes"]
	var tried := [0, 0, 0]
	var bar_tried := [0, 0, 0]
	var wrong := [[0, 0], [0, 0], [0, 0]]       # chest, bar: picked another unit
	var wrong_team := [[0, 0], [0, 0], [0, 0]]  # ... of the other team
	var hero_outer_tried := 0
	var hero_outer_wrong := 0
	var examples: Array = []
	var orders := 0
	var orders_ok := 0
	var prev := g.units()
	for frame in 1200:
		g.fast_forward(15)
		var u := g.units()
		if u[Defs.U_HP] <= 0.0:
			prev = u
			continue
		layer.cast_phases = g.cast_phases()
		layer.update(u, u, 1.0, 0.0)
		prev = u
		var me := Vector2(u[Defs.U_X], u[Defs.U_Y])
		var focus := CameraRig.follow_point(me, 1.0)
		cam.global_transform = CameraRig.view_at(world.at(focus.x, focus.y), 1.0)
		bhost.cur = u
		bhost.counter = g.counterplay()
		ov.layout_bars(cam, Vector2(vp.size), 1.0)
		var bars := layer.bar_rects
		var n := u.size() / st
		for i in range(1, n):
			var b := i * st
			var v := layer.view(i)
			if v == null or not v.alive or int(u[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
				continue
			var kind := int(u[b + Defs.U_KIND])
			if kind >= Defs.K_TOWER or u[b + Defs.U_OWNER] >= 0:
				continue
			var p := Vector2(u[b + Defs.U_X], u[b + Defs.U_Y])
			if me.distance_to(p) > u[Defs.U_RANGE] + u[b + Defs.U_RAD] + u[Defs.U_RAD] * 0.5:
				continue
			var team := int(u[b + Defs.U_TEAM])
			var j := 0
			if team == 0:
				if int(u[b + Defs.U_FLAGS]) & Defs.F_DENY == 0:
					continue
				j = 1
			elif kind == Defs.K_HERO:
				j = 2
			tried[j] += 1
			var clicks := [cam.unproject_position(v.chest())]
			var has_bar := bars.has(i)
			if has_bar:
				bar_tried[j] += 1
				clicks.append((bars[i] as Rect2).get_center())
			else:
				clicks.append(Vector2(-1, -1))
			for c in 2:
				if clicks[c].x < 0.0:
					continue
				var pick := layer.pick(cam, clicks[c], u, 0, bars)
				if pick != i:
					# A chest click covered by any drawn HP bar on top, or a creep bar
					# covered by an opaque hero frame drawn on top of it, is expected to
					# target the unit whose visible frame covers that pixel.
					var on_top_bar := pick >= 0 and bars.has(pick) and (bars[pick] as Rect2).has_point(clicks[c]) \
						and (c == 0 or (i >= 10 and pick < 10))
					if not on_top_bar:
						wrong[j][c] += 1
						if pick >= 0 and int(u[pick * st + Defs.U_TEAM]) != team:
							wrong_team[j][c] += 1
							if examples.size() < 4:
								examples.append("%s: %s click on %d picked %d" % [Defs.clock(g.time()), ["chest", "bar"][c], i, pick])
			if j == 2 and has_bar:
				var hr: Rect2 = bars[i]
				for side: float in [0.15, 0.85]:
					var outer := Vector2(hr.position.x + hr.size.x * side, hr.get_center().y)
					hero_outer_tried += 1
					if layer.pick(cam, outer, u, 0, bars, true) != i or layer.pick(cam, outer, u, 0, bars, false) != i:
						hero_outer_wrong += 1
			if j == 1 and orders < 20:
				var pick := layer.pick(cam, clicks[1] if has_bar else clicks[0], u, 0, bars)
				if pick > 0:
					orders += 1
					g.set_autopilot(false)
					var res := g.attack_unit(pick, int(u[pick * st + Defs.U_ID]))
					g.tick()
					var tgt := int(g.units()[Defs.U_TGT])
					g.set_autopilot(true)
					if res == 0 and tgt == pick:
						orders_ok += 1
					elif examples.size() < 6:
						examples.append("%s: attack order on deniable %d gave %d, target %d" % [Defs.clock(g.time()), pick, res, tgt])
	# P1 #10 explicit crowded case: two stacked enemy hero frames raised above a crowded
	# wave where an enemy hero's outer HP frame sits right over an enemy creep's body.
	var g2 := SimBridge.new()
	g2.new_match(8, false, 7)
	g2.fast_forward(30 * 50)
	var u2 := g2.units()
	var creep_i := -1
	for i in range(10, u2.size() / st):
		var o := i * st
		if u2[o + Defs.U_HP] > 0.0 and int(u2[o + Defs.U_TEAM]) == 1 and int(u2[o + Defs.U_KIND]) <= Defs.K_RANGED:
			creep_i = i
			break
	var stack_ok := false
	var stack_detail := ""
	if creep_i >= 0:
		var spot := Vector2(2100, 2700)
		g2.test_place(0, spot.x - 160.0, spot.y + 120.0)
		g2.test_place(5, spot.x, spot.y)
		g2.test_place(6, spot.x + 8.0, spot.y - 8.0)
		g2.test_place(creep_i, spot.x + 48.0, spot.y - 125.0)
		u2 = g2.units()
		layer.cast_phases = g2.cast_phases()
		layer.update(u2, u2, 1.0, 0.0)
		var focus2 := CameraRig.follow_point(Vector2(u2[Defs.U_X], u2[Defs.U_Y]), 1.0)
		cam.global_transform = CameraRig.view_at(world.at(focus2.x, focus2.y), 1.0)
		bhost.cur = u2
		bhost.counter = g2.counterplay()
		ov.layout_bars(cam, Vector2(vp.size), 1.0)
		if layer.bar_rects.has(5) and layer.bar_rects.has(6):
			var r5: Rect2 = layer.bar_rects[5]
			var r6: Rect2 = layer.bar_rects[6]
			# whichever model is taller carries the upper frame; they must never overlap
			var raised := not r5.intersects(r6)
			var outer_r := Vector2(r6.position.x + r6.size.x * 0.85, r6.get_center().y)
			var outer_l := Vector2(r6.position.x + r6.size.x * 0.15, r6.get_center().y)
			var pr := layer.pick(cam, outer_r, u2, 0, layer.bar_rects, true)
			var pl := layer.pick(cam, outer_l, u2, 0, layer.bar_rects, false)
			stack_ok = raised and pr == 6 and pl == 6
			stack_detail = "apart %s (y %.0f-%.0f and %.0f-%.0f), outer-right right-click %d, outer-left plain %d" % [raised, r6.position.y, r6.end.y, r5.position.y, r5.end.y, pr, pl]
	for j in 3:
		print("PROBE picks info  %s in reach: %d (bars %d); chest clicks wrong unit %d (other team %d), bar clicks wrong unit %d (other team %d)" % [
			names[j], tried[j], bar_tried[j], wrong[j][0], wrong_team[j][0], wrong[j][1], wrong_team[j][1]])
	_check("picks", tried[1] > 100 and bar_tried[1] > 100 and wrong_team[1][0] == 0 and wrong_team[1][1] == 0 and wrong[1][1] == 0,
		"deniable allies: %d sampled (%d real bars), chest clicks picked the other team %d times (was 104 of 426), bar clicks missed %d %s" % [
			tried[1], bar_tried[1], wrong_team[1][0], wrong[1][1], examples])
	_check("picks", bar_tried[2] > 0 and hero_outer_tried > 0 and hero_outer_wrong == 0 and wrong_team[0][0] + wrong_team[2][0] == 0 and wrong[0][1] + wrong[2][1] == 0 and stack_ok,
		"enemy creeps and heroes: %d real hero bars (%d outer-half samples, %d wrong), stacked hero frame (%s), chest other-team %d, bar misses %d (of %d)" % [
			bar_tried[2], hero_outer_tried, hero_outer_wrong, stack_detail, wrong_team[0][0] + wrong_team[2][0], wrong[0][1] + wrong[2][1], bar_tried[0] + bar_tried[2]])
	_check("picks", orders > 0 and orders_ok == orders,
		"right-click on a deniable ally's bar/chest attacks it by id: %d of %d became the hero's target" % [orders_ok, orders])
	ov.free()
	rig.free()
	bhost.free()
	layer.free()
	vp.free()
	world.free()

# ------------------------------------------------------------------ round 3: overlay input

## Right-click `at` on the HUD (and double-click it too, unless `once`): the gold spent.
func _spend_at(hud: Hud, b: Battle, at: Vector2, once := false) -> int:
	var g0 := int(b.bridge.hero_state(0)["gold"])
	_click(hud, at, MOUSE_BUTTON_RIGHT)
	if not once:
		_click(hud, at, MOUSE_BUTTON_LEFT, true)
	return g0 - int(b.bridge.hero_state(0)["gold"])

## Draw the HUD for real (its rects come from the draw) and wait for it.
func _draw_hud_now(hud: Hud, b: Battle) -> void:
	b.stats = b.bridge.hero_state(0)
	b.cur = b.bridge.units()
	hud.root.queue_redraw()
	await process_frame
	await process_frame

func _overlay_priority() -> void:
	_freeze()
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
	b.bridge.new_match(8, false, 7)
	# the critic's case: rich enough for any upgrade, dead in the enemy fountain
	var top := 0
	for i in SimBridge.shop().size():
		top = maxi(top, b.bridge.price(i))
	# (gold comes from test_gold below: waiting for it could outlast the match)
	b.bridge.fast_forward(30 * 420)
	b.bridge.test_place(0, 4680.0, 120.0)
	for t in 900:
		if float(b.bridge.hero_state(0)["hp"]) <= 0.0:
			break
		b.bridge.tick()
	# the death costs gold: top it back up so every item stays affordable
	if int(b.bridge.hero_state(0)["gold"]) < top:
		b.bridge.test_gold(top + 100)
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	b.spells = SimBridge.spells(8)
	b.shop_items = SimBridge.shop()
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.root.draw.connect(hud._draw_all)
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	var rig := CameraRig.new()
	rig.cam = cam
	b.rig = rig
	view.add_child(rig)
	rig.set_process(false)
	var units := UnitLayer.new()
	view.add_child(units)
	b.units = units
	view.add_child(b)
	# no game loop: the probe steps the sim and draws the HUD itself
	b.set_process(false)
	b.set_process_unhandled_input(false)
	hud.set_process(false)
	b.toggle_shop()
	await _draw_hud_now(hud, b)
	var st: Dictionary = b.stats
	var dead := float(st["hp"]) <= 0.0 and float(st["respawn"]) > 3.0 and b.bridge.winner() < 0 \
		and int(st["gold"]) >= top
	var rows: Array = hud.rects.keys().filter(func(k): return String(k).begins_with("shop_row"))
	var recap: Rect2 = hud.rects.get("recap", Rect2())
	var clash: Array = []
	for k in hud.rects:
		var name := String(k)
		if name != "recap" and (name.begins_with("shop") or name == "satchel" or name == "buyback_btn") \
				and recap.intersects(hud.rects[k]):
			clash.append(name)
	_check("overlay", dead and b.shop_open and rows.size() == Hud.tab_items(hud._shop_tab).size() and recap.size.x > 0.0 and clash.is_empty(),
		"dead %s (respawn %.0f s, gold %d, every item affordable, winner %d) with the shop open (%d items drawn): the drawn recap %s overlaps %s" % [
			dead, float(st["respawn"]), int(st["gold"]), b.bridge.winner(), rows.size(), recap,
			clash if not clash.is_empty() else "no shop item, panel or the buyback button"])
	var spent := 0
	for at in [recap.get_center(), recap.position + Vector2(20, 20), recap.end - Vector2(20, 20)]:
		spent += _spend_at(hud, b, at)
	_check("overlay", spent == 0 and hud.hit_at(recap.get_center()) == "recap",
		"clicks inside the recap: hit \"%s\", gold spent %d" % [hud.hit_at(recap.get_center()), spent])
	# the critic's click: the recap where it was drawn before (centred), over the shop's
	# grid. A blocking overlay keeps the item under it from buying.
	var g0 := int(b.bridge.hero_state(0)["gold"])
	var items0: PackedInt32Array = b.bridge.hero_state(0)["items"]
	var old := Rect2(1920 * 0.5 - 290, 250, 580, 150 + 2 * 32)
	hud._block("recap", old)
	var critic := Vector2.ZERO
	var under := ""
	for k in rows:
		if under == "" and old.has_point((hud.rects[k] as Rect2).get_center()):
			under = k
			critic = (hud.rects[k] as Rect2).get_center()
	var hit := hud.hit_at(critic)
	spent = _spend_at(hud, b, critic)
	_check("overlay", under != "" and hit == "recap" and spent == 0 and b.bridge.hero_state(0)["items"] == items0,
		"the critic's right-click at %s inside a recap drawn over %s (%s, %d g): hit \"%s\", gold %d -> %d" % [
			critic, under, b.shop_items[int(under.substr(8))][0] if under != "" else "-",
			b.bridge.price(int(under.substr(8))) if under != "" else 0, hit, g0, int(b.bridge.hero_state(0)["gold"])])
	# the scoreboard (Tab) over the shop, its fullest shelf open: no row under it buys;
	# with it closed the same points do (so the points really are on rows)
	var fullest := 0
	for t in Hud.shelf_count():
		if Hud.tab_items(t).size() > Hud.tab_items(fullest).size():
			fullest = t
	hud._shop_tab = fullest
	b.scoreboard = true
	await _draw_hud_now(hud, b)
	rows = hud.rects.keys().filter(func(k): return String(k).begins_with("shop_row"))
	var board: Rect2 = hud.rects.get("scoreboard", Rect2())
	var covered: Array = []
	for k in rows:
		var r: Rect2 = hud.rects[k]
		var at := Vector2(clampf(r.get_center().x, board.position.x + 4, board.end.x - 4), r.get_center().y)
		if r.has_point(at) and board.has_point(at):
			covered.append([k, at])
	spent = 0
	var hits := {}
	for c in covered:
		hits[hud.hit_at(c[1])] = true
		spent += _spend_at(hud, b, c[1])
	_check("overlay", covered.size() >= 8 and spent == 0 and hits.keys() == ["scoreboard"],
		"Tab scoreboard over %d rows of the %s shelf: hits %s, gold spent %d" % [covered.size(), Hud.shelf_name(fullest), hits.keys(), spent])
	b.scoreboard = false
	await _draw_hud_now(hud, b)
	var c0: Array = covered[0] if not covered.is_empty() else ["", Vector2.ZERO]
	var price := b.bridge.price(int(String(c0[0]).substr(8))) if c0[0] != "" else 0
	spent = _spend_at(hud, b, c0[1], true)
	_check("overlay", c0[0] != "" and spent == price and price > 0,
		"scoreboard closed: the same right-click on %s buys it (spent %d of %d)" % [c0[0], spent, price])
	# Repeat the death with a Tide Ember. Exercise the actual Y handler and banner.
	b.toggle_shop()
	var g := b.bridge
	g.new_match(8, false, 7)
	g.test_quiet()
	g.test_gold(5000)
	g.buy(0)
	g.test_place(0, 3540, 3700)
	var boss := int(g.jungle().boss)
	g.test_hp(boss, 1)
	g.attack_unit(boss, int(g.units()[boss * Defs.U_STRIDE]))
	g.fast_forward(60)
	var drops: PackedFloat32Array = g.jungle().drops
	if not drops.is_empty():
		g.pick_up(int(drops[0]))
		g.fast_forward(90)
	g.test_place(0, 4680, 120)
	g.test_hp(0, 1)
	g.tick()
	for ticks in [0, 147]:
		g.fast_forward(ticks)
		await _draw_hud_now(hud, b)
		var banner: Rect2 = hud.rects.get("ember_revive", Rect2())
		_key(b, KEY_Y)
		_click(hud, banner.get_center())
		# no buyback and no selling while the Ember revives; a purchase waits in the
		# stash, as any bought away from a shop does, and nothing reaches the bag
		var before := g.hero_state(0)
		var blocked := not g.buyback() and not g.sell(0)
		var stashed := g.buy(0)
		var after := g.hero_state(0)
		_check("ember", blocked and stashed and after.ember_reviving and not after.can_buyback
			and not after.can_shop and after.hp == 0 and before.gold == b.stats.gold
			and after.gold == before.gold - g.price(0) and after.items == before.items
			and after.stash[0] == before.stash[0] + 1 and after.buyback_cd == 0
			and banner.has_area() and not hud.rects.has("buyback_btn"),
			"seed 7 at %.1fs: Y, banner, buyback and selling blocked, a purchase stashed; HP %d, gold %d -> %d, stash %d -> %d, cooldown %d" % [
				ticks / 30.0, after.hp, before.gold, after.gold, before.stash[0], after.stash[0], after.buyback_cd])
	g.fast_forward(5)
	var risen := g.hero_state(0)
	_check("ember", risen.hp > 0 and not risen.ember_reviving and risen.buyback_cd == 0 and risen.deaths == 0,
		"free revive after five seconds: HP %d, deaths %d, cooldown %d" % [risen.hp, risen.deaths, risen.buyback_cd])
	view.queue_free()

# ------------------------------------------------------------------ round 3: structure rules

func _core_rule() -> void:
	var st := Defs.U_STRIDE
	# [team whose towers fall, lane]: each enemy lane, and one of our own (by denies)
	for trial in [[1, 0], [1, 1], [1, 2], [0, 2]]:
		var team: int = trial[0]
		var lane: int = trial[1]
		var b := Battle.new()
		b.set_process(false)
		b.set_process_unhandled_input(false)
		b.bridge.new_match(0, false, 7)
		b.bridge.test_quiet()
		b.cur = b.bridge.units()
		b.stats = b.bridge.hero_state(0)
		var hud := Hud.new()
		hud.set_process(false)
		hud.battle = b
		hud.root = Control.new()
		hud.add_child(hud.root)
		b.hud = hud
		b.add_child(hud)
		var sfx := Sfx.new()
		b.audio = sfx
		b.add_child(sfx)
		root.add_child(b)
		b.process_mode = Node.PROCESS_MODE_DISABLED
		var g := b.bridge
		var n := b.cur.size() / st
		var tower := func(l: int, tier: int) -> int:
			for i in n:
				var r := i * st
				if int(b.cur[r + Defs.U_KIND]) == Defs.K_TOWER and int(b.cur[r + Defs.U_TEAM]) == team \
						and int(b.cur[r + Defs.U_LANE]) == l and int(b.cur[r + Defs.U_TIER]) == tier:
					return i
			return -1
		var core: int = b.core_row(team)
		var shown := func(i: int) -> String:
			var u: Dictionary = g.unit_info(i)
			return String(hud._unit_state(u, int(u["kind"]), float(u["hp"]))[0])
		var guarded := func(i: int) -> bool: return bool(g.unit_info(i)["invulnerable"])
		# a tower falls the way it does in play: left on 1 hp, the player's hero attacks
		# (an allied one is a deny); the client handles the sim's tower-fall cues
		var fall := func(i: int) -> void:
			hud._banners.clear()
			sfx._voice.clear()
			g.test_hp(i, 1.0)
			g.test_hp(0, 1000000.0)
			var r := i * st
			g.test_place(0, b.cur[r + Defs.U_X] - 150.0, b.cur[r + Defs.U_Y] + 150.0)
			g.attack_unit(i, int(b.cur[r + Defs.U_ID]))
			for t in 600:
				g.tick()
				b.cur = g.units()
				var c := g.take_cues()
				var keep := PackedFloat32Array()
				for k in range(0, c.size(), Defs.C_STRIDE):
					if int(c[k]) == Defs.Cue.TOWER_FALL:
						keep.append_array(c.slice(k, k + Defs.C_STRIDE))
				b._handle_cues(keep)
				if float(g.unit_info(i)["hp"]) <= 0.0:
					break
			if float(g.unit_info(i)["hp"]) > 0.0:
				g.test_damage(0, i, 10.0, false)
				var c := g.take_cues()
				var keep := PackedFloat32Array()
				for k in range(0, c.size(), Defs.C_STRIDE):
					if int(c[k]) == Defs.Cue.TOWER_FALL:
						keep.append_array(c.slice(k, k + Defs.C_STRIDE))
				b._handle_cues(keep)
		var banner := func() -> String:
			var out := PackedStringArray()
			for x in hud._banners:
				out.append(String(x[0]))
			return ", ".join(out)
		var side: String = Defs.TEAM_NAME[team]
		var base: int = tower.call(lane, 2)
		var inner: int = tower.call(lane, 1)
		var outer: int = tower.call(lane, 0)
		var core_rule := "Protected    •    " + Hud.CORE_RULE
		var tower_rule := "Protected    •    " + Hud.TOWER_RULE
		var ok0: bool = guarded.call(core) and shown.call(core) == core_rule and guarded.call(inner) \
			and shown.call(inner) == tower_rule and guarded.call(base) and not guarded.call(outer)
		for l in 3:
			if l != lane:
				fall.call(tower.call(l, 0))
		var ok1: bool = guarded.call(core) and shown.call(core) == core_rule and guarded.call(inner) \
			and shown.call(inner) == tower_rule and not b.core_open[team]
		_check("core", ok0 and ok1,
			"%s lane %d: at the start and with the other two lanes' outer towers down, the core shows \"%s\" (sim protected %s) and the inner tower \"%s\" (sim protected %s)" % [
				side, lane, shown.call(core), guarded.call(core), shown.call(inner), guarded.call(inner)])
		fall.call(outer)
		var ok2: bool = not guarded.call(inner) and not shown.call(inner).begins_with("Protected") \
			and guarded.call(core) and not b.core_open[team] and banner.call() == "Tower Destroyed"
		_check("core", ok2,
			"%s lane %d outer tower down: inner tower attackable (sim %s, panel \"%s\"), core still protected (sim %s), banners [%s]" % [
				side, lane, not guarded.call(inner), shown.call(inner), guarded.call(core), banner.call()])
		fall.call(inner)
		var ok2b: bool = not guarded.call(base) and guarded.call(core) and not b.core_open[team]
		_check("core", ok2b,
			"%s lane %d inner tower down: base tower attackable (sim %s), core still protected (sim %s)" % [
				side, lane, not guarded.call(base), guarded.call(core)])
		fall.call(base)
		var line := "vo_core_ours" if team == 0 else "vo_core_theirs"
		var sub: String = hud._banners[-1][1] if not hud._banners.is_empty() else ""
		var ok3: bool = not guarded.call(core) and not shown.call(core).begins_with("Protected") and b.core_open[team] \
			and banner.call().ends_with("Tower Destroyed, Core Exposed") and line in sfx._voice
		_check("core", ok3,
			"%s lane %d base tower down: core attackable (sim %s, panel \"%s\"), banners [%s] \"%s\", announcer %s" % [
				side, lane, not guarded.call(core), shown.call(core), banner.call(), sub, sfx._voice])
		b.queue_free()

# ------------------------------------------------------------------ round 3: tooltip numbers

## Measure every string again from the drawn baseline, including the four cells
## of each stat row. Check containment and pairwise intersections independently.
func _tooltip_bounds(tip: Hud.Tooltip, vp: Vector2, label: String, bad: PackedStringArray) -> void:
	if tip.runs.is_empty() or not Rect2(Vector2.ZERO, vp).encloses(tip.panel) or tip.panel.intersects(Hud.console_rect(vp)):
		bad.append("%s panel %s" % [label, tip.panel])
	var boxes: Array[Rect2] = []
	for run in tip.runs:
		var font: Font = run.font
		var size: int = run.size
		var extent := font.get_string_size(run.text, HORIZONTAL_ALIGNMENT_LEFT, -1, size)
		var box := Rect2(tip.panel.position + run.pos - Vector2(0, font.get_ascent(size)), extent)
		if not tip.panel.grow(-8).encloses(box):
			bad.append("%s overflow '%s' %s in %s" % [label, run.text, box, tip.panel])
		for j in boxes.size():
			if boxes[j].intersects(box):
				bad.append("%s collision '%s' / '%s'" % [label, tip.runs[j].text, run.text])
		boxes.append(box)
	# the header icon and the glyphs beside numbers: inside the panel, clear of every run
	var art: Array = []
	if tip.icon.size.x > 0.0:
		art.append(["icon", Rect2(tip.panel.position + tip.icon.position, tip.icon.size)])
	for mk in tip.marks:
		var mr: Rect2 = mk.rect
		art.append([mk.kind, Rect2(tip.panel.position + mr.position, mr.size)])
	for a in art:
		if not tip.panel.grow(-8).encloses(a[1]):
			bad.append("%s %s %s outside %s" % [label, a[0], a[1], tip.panel])
		for j in boxes.size():
			if boxes[j].intersects(a[1]):
				bad.append("%s %s over '%s'" % [label, a[0], tip.runs[j].text])

func _tooltips() -> void:
	var bad := PackedStringArray()
	var shop := SimBridge.shop()
	var checked := 0
	var vp := Vector2(1920, 1080) # minimum canvas, other aspect ratios expand it
	for cdr in [0, 40]:
		for k in shop.size():
			for sell in [false, true]:
				_tooltip_bounds(Hud.item_tooltip(shop[k], k, sell, vp), vp, shop[k][0], bad)
		for h in SimBridge.playable_heroes():
			var g := SimBridge.new()
			g.new_match(h, false, 7)
			if cdr > 0:
				g.test_gold(5000)
				g.buy(8)
				g.buy(8)
			if roundi(float(g.hero_state(0)["cdr"]) * 100) != cdr:
				bad.append("missing %d%% cooldown reduction" % cdr)
			for slot in 4:
				for rank in range(0, SimBridge.max_rank(slot) + 1):
					if rank > 0:
						g.test_ready(slot, rank)
					var n := g.ability_numbers(slot)
					_tooltip_bounds(Hud.spell_tooltip(n, slot, vp, h), vp, "%s rank %d %d%%" % [n.name, n.rank, cdr], bad)
				checked += 1
	var real_fonts := Ui.body() != ThemeDB.fallback_font and (Ui.display() as FontVariation).base_font != ThemeDB.fallback_font
	_check("tooltips", real_fonts and shop.size() == 54 and checked == 8 * SimBridge.playable_heroes() and bad.is_empty(),
		"%d items (sale on/off), %d spells (all ranks) at 0%% and 40%% CDR, game fonts %s, %d layout errors %s" % [
			shop.size(), checked / 2, real_fonts, bad.size(), "; ".join(bad.slice(0, 5))])
	# P2 #25 & #26: unsellable Lodestar Scroll tooltip omits sale price and notes T/slot key;
	# scoreboard item hover tooltip names item & tier cleanly within viewport bounds.
	var g_tp := SimBridge.new()
	g_tp.new_match(0, false, 7)
	var tp_k := int(g_tp.tp_info()["item"])
	var scroll_tip := Hud.item_tooltip(shop[tp_k], tp_k, true, vp, 0, tp_k)
	var scroll_texts := PackedStringArray()
	for run in scroll_tip.runs:
		scroll_texts.append(String(run.text))
	var joined := " | ".join(scroll_texts)
	var scroll_ok := not joined.contains("Right-click to sell") and joined.contains("Cannot be sold") and joined.contains("Press T (or 1)")
	var sb_bad := PackedStringArray()
	var sb_at := Rect2(1300, 320, 22, 22)
	for k in shop.size():
		var st := Hud.scoreboard_item_tooltip(shop[k], k, sb_at, vp)
		if st.runs.size() < 2 or String(st.runs[0].text) != String(shop[k][0]) or not String(st.runs[1].text).begins_with(Icons.TIER_NAMES[Icons.item_tier(k)]):
			sb_bad.append("scoreboard tip %d" % k)
		_tooltip_bounds(st, vp, "sb %s" % shop[k][0], sb_bad)
	_check("tooltips", scroll_ok and sb_bad.is_empty(),
		"P2 #25/#26: Lodestar Scroll tooltip honest & names slot key %s; all %d scoreboard hover tooltips valid (%d errors %s)" % [
			scroll_ok, shop.size(), sb_bad.size(), "; ".join(sb_bad.slice(0, 4))])

## A 4x4 grid of mean colours over `r` of `img` (as tools/slice_icons.gd fingerprints a
## source cell), as 0..255 floats.
static func _fingerprint(img: Image, r: Rect2i) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	var step := Vector2(r.size) / 4.0
	for gy in 4:
		for gx in 4:
			var sum := Vector3.ZERO
			var n := 0
			for y in range(r.position.y + int(gy * step.y), r.position.y + int((gy + 1) * step.y)):
				for x in range(r.position.x + int(gx * step.x), r.position.x + int((gx + 1) * step.x)):
					var c := img.get_pixel(x, y)
					sum += Vector3(c.r, c.g, c.b)
					n += 1
			var m := sum / maxf(n, 1) * 255.0
			out.append_array([m.x, m.y, m.z])
	return out

static func _rms(a: PackedFloat32Array, hexes: Array) -> float:
	var s := 0.0
	for k in 16:
		var c := Color.html(String(hexes[k]))
		var want := Vector3(c.r, c.g, c.b) * 255.0
		var d := Vector3(a[k * 3], a[k * 3 + 1], a[k * 3 + 2]) - want
		s += d.length_squared()
	return sqrt(s / 48.0)

func _icons() -> void:
	Icons.load_all()
	# every painted hero's sheet (and its greyed copy) loads at 256 px; the painted set is
	# fingerprints.json (slice_icons.gd writes both). A hero with no painting yet keeps its
	# procedural glyphs (assets/icons/README.md): it must have no stray sheet and a glyph
	# for every slot, and the detail line names it so the missing art stays visible.
	var prints: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(Icons.DIR + "spells/fingerprints.json"))
	var missing := PackedStringArray()
	var glyphs_only := PackedStringArray()
	for h in Defs.HEROES.size():
		if prints and not prints.has(Defs.slug(h)):
			var glyphs: Array = Defs.SPELL_GLYPHS[h] if h < Defs.SPELL_GLYPHS.size() else []
			var drawn := glyphs.size() == 4
			for g in glyphs:
				drawn = drawn and String(g) != ""
			if Icons.spell_sheet(h) != null or not drawn:
				missing.append(Defs.HEROES[h])
			else:
				glyphs_only.append(Defs.HEROES[h])
			continue
		var tex := Icons.spell_sheet(h)
		if tex == null or Icons.spell_sheet(h, true) == null or tex.get_width() != 256 or tex.get_height() != 256:
			missing.append(Defs.HEROES[h])
	var chrome := PackedStringArray()
	for n in ["bevel_gold", "ornate_gold", "bevel", "glow", "ring", "sheen", "slot_empty", "sweep"]:
		if Icons.ui(n) == null:
			chrome.append(n)
	var sweep := Icons.ui("sweep")
	var painted := Icons.painted_heroes()
	_check("icons", missing.is_empty() and chrome.is_empty() and sweep != null and sweep.get_width() == 1024 \
			and prints != null and painted.size() >= 10,
		"painted sheets for %s; procedural glyphs (no painting yet) for %s; missing sheets %s, missing chrome %s" % [
			", ".join(painted), glyphs_only, missing, chrome])
	# each painted (hero, slot) draws its own quadrant: the region the HUD samples
	# (spell_region) matches that slot's source painting, and no other slot of the hero
	# comes closer
	var wrong := PackedStringArray()
	var worst := 0.0
	var pairs := 0
	for h in Defs.HEROES.size():
		var name := Defs.slug(h)
		if prints and not prints.has(name):
			continue
		var img := Image.load_from_file(Icons.DIR + "spells/%s.png" % name)
		var fp: Array = prints.get(name, []) if prints else []
		if img == null or fp.size() != 4:
			wrong.append("%s: no sheet or fingerprints" % name)
			continue
		for slot in 4:
			var reg := Rect2i(Icons.spell_region(slot).grow(1.0))
			var got := _fingerprint(img, reg)
			var best := -1
			var best_d := INF
			for s in 4:
				var d := _rms(got, fp[s])
				if d < best_d:
					best_d = d
					best = s
			var own := _rms(got, fp[slot])
			worst = maxf(worst, own)
			pairs += 1
			if best != slot or own > 8.0:
				wrong.append("%s %s: nearest painting is %s (own %.1f)" % [name, Hud.SLOT_NAMES[slot], Hud.SLOT_NAMES[best], own])
	_check("icons", wrong.is_empty() and pairs == 4 * (Defs.HEROES.size() - glyphs_only.size()),
		"%d (hero, slot) pairs draw their own quadrant: worst colour distance to its source %.1f of 255%s" % [
			pairs, worst, "" if wrong.is_empty() else ": " + "; ".join(wrong.slice(0, 6))])
	# item tiers follow the upgrade tree: basic parts, upgrades (which build on into
	# something), finals and consumables; and every item has a painted icon of its own
	var tiers := PackedStringArray()
	var shop := SimBridge.shop()
	var built_into := {}
	for k in shop.size():
		for p in (shop[k][4] as PackedInt32Array):
			built_into[int(p)] = true
	var icon_hashes := {}
	var counts := [0, 0, 0, 0]
	for k in shop.size():
		var t := Icons.item_tier(k)
		var cat := int(shop[k][3])
		var want: int = Icons.Tier.CONSUMABLE if cat == 2 else (Icons.Tier.BASIC if cat == 0 \
			else (Icons.Tier.UPGRADE if built_into.has(k) else Icons.Tier.FINAL))
		if t != want:
			tiers.append("%s %s (want %s)" % [shop[k][0], Icons.TIER_NAMES[t], Icons.TIER_NAMES[want]])
		counts[clampi(t, 0, 3)] += 1
		var file := Icons.DIR + "items/%s.png" % Icons.slug(String(shop[k][0]))
		if Icons.item_texture(k) == null or not FileAccess.file_exists(file):
			tiers.append("%s has no painted icon" % shop[k][0])
		else:
			var h := hash(FileAccess.get_file_as_bytes(file))
			if icon_hashes.has(h):
				tiers.append("%s shares %s's icon" % [shop[k][0], shop[icon_hashes[h]][0]])
			icon_hashes[h] = k
	_check("icons", tiers.is_empty() and icon_hashes.size() == shop.size(),
		"item tiers: %d basic, %d upgrade, %d final, %d consumable; %d painted icons, all different%s" % [
			counts[0], counts[1], counts[2], counts[3], icon_hashes.size(), "" if tiers.is_empty() else "; wrong: " + ", ".join(tiers.slice(0, 8))])
	# the console: four ability buttons with their frames (bevel band 5 px, the ultimate's
	# corner studs ~11 px), apart, inside the console, clear of the stat grid and the
	# inventory; the effect row and the skill prompt above the console clear of the gold bag
	var clash := PackedStringArray()
	for vp in [Vector2(1920, 1080), Vector2(1920, 1200), Vector2(2560, 1080)]:
		var con := Hud.console_rect(vp)
		var inv := Rect2(con.end.x - 222 - 2, con.position.y + 14, 214, 140)
		var bag := Rect2(con.end.x - 222 - 2, con.position.y + 16 - 56, 212, 40)
		var grid_end := con.position.x + 190 + 3 * 80 + 33 + 44
		var outer: Array[Rect2] = []
		for i in 4:
			var r := Hud.ability_rect(vp, i)
			var o := r.grow(11.0 if i == 3 else 5.0)
			outer.append(o)
			if not con.encloses(o) or o.intersects(inv) or o.position.x < grid_end:
				clash.append("%s %s at %s" % [vp, Hud.SLOT_NAMES[i], o])
		for i in 3:
			if outer[i].intersects(outer[i + 1]):
				clash.append("%s %s / %s" % [vp, Hud.SLOT_NAMES[i], Hud.SLOT_NAMES[i + 1]])
		if Hud.ability_rect(vp, 3).size.x <= Hud.ability_rect(vp, 0).size.x:
			clash.append("ultimate not larger")
		var row := Rect2(Hud.status_origin(vp), Vector2(Hud.ability_rect(vp, 3).end.x - Hud.status_origin(vp).x, Hud.STATUS_SIZE))
		if row.end.y > con.position.y - 4 or row.intersects(bag) or row.intersects(Rect2(bag.position.x, bag.position.y - 40, bag.size.x, 32)):
			clash.append("%s effect row %s" % [vp, row])
	# status tooltips, laid out like the others
	var bad := PackedStringArray()
	var vp0 := Vector2(1920, 1080)
	for s: Array in Icons.STATUS:
		var at := Rect2(Hud.status_origin(vp0), Vector2(Hud.STATUS_SIZE, Hud.STATUS_SIZE))
		_tooltip_bounds(Hud.status_tooltip(s, 3.5, {"armor": 8.0, "slow_pct": 0.3}, at, vp0), vp0, String(s[1]), bad)
	_check("icons", clash.is_empty() and bad.is_empty(),
		"ability buttons %s / %s px with frames fit the console beside the stats and inventory at 3 aspects; effect row clear of the gold bag; %d effect tooltips laid out%s" % [
			Hud.ABILITY_SIZE, Hud.ULT_SIZE, Icons.STATUS.size(), "" if clash.is_empty() and bad.is_empty() else ": " + "; ".join((clash + bad).slice(0, 6))])
	# Tharvok's relics: their own tier, effect rows showing the relic (fed from hero_state()
	# by Hud.effects), times from the sim, tooltips laid out like the others, and chip icons
	# inside their chips left of the text, above the gold bag (with or without the Favor)
	var rel := PackedStringArray()
	if Icons.TIER_NAMES.size() != Icons.TIER_COLS.size() or Icons.TIER_NAMES[Icons.Tier.RELIC] != "Relic" \
			or Icons.RELICS.size() != SimBridge.drop_names().size():
		rel.append("relic tier or names")
	for key in ["ember", "pearl_t"]:
		var row := Icons.status_row(key)
		if row.is_empty() or not String(row[5]).begins_with("relic:") or not bool(row[2]):
			rel.append("effect row %s %s" % [key, row])
	var times := Hud.relic_times()
	if times.size() != 3 or times[0] < 60.0 or times[1] <= 0.0 or times[2] <= 0.0:
		rel.append("relic times %s" % times)
	var fx := Hud.effects({"status": {"stun": 1.0}, "ember": 120.0, "pearl_heal": 2.5})
	if float(fx.get("ember", 0.0)) != 120.0 or float(fx.get("pearl_t", 0.0)) != 2.5 or float(fx.get("stun", 0.0)) != 1.0:
		rel.append("effects() %s" % fx)
	var held := {"ember": 200.0, "pearls": 2, "pearl_ready": false, "pearl_heal": 2.0}
	for name in Icons.RELICS:
		_tooltip_bounds(Hud.relic_tooltip(name, held, vp0), vp0, "%s tooltip" % name, rel)
	var bag0 := Rect2(Hud.console_rect(vp0).end.x - 224, Hud.console_rect(vp0).position.y - 40, 212, 40)
	for up in [40.0, 80.0]:
		for w in [212.0, 103.0]:
			var chip := Rect2(bag0.position.x, bag0.position.y - up, w, 32)
			var ic := Hud.relic_icon_rect(chip)
			if not chip.grow(-2.0).encloses(ic.grow(1.5)) or ic.end.x + 1.5 > chip.position.x + Hud.RELIC_TEXT_X - 3.0:
				rel.append("chip %s icon %s" % [chip, ic])
	# the minimap's jungle: every camp's emblem and the pit's inside the minimap, apart from
	# each other and from the towers' keeps (about 7 px round)
	var g := SimBridge.new()
	g.new_match(0, false, 7)
	var j := g.jungle()
	var mr := Hud.map_rect(vp0)
	var spots: Array = []
	var camps: PackedFloat32Array = j["camps"]
	for b in range(0, camps.size(), 5):
		var kind := clampi(int(camps[b + 2]), 0, 3)
		spots.append([mr.position + Vector2(camps[b], camps[b + 1]) / Defs.SIZE * mr.size, Hud.MM_CAMP_R[kind] + 2.5, "camp %d" % (b / 5)])
	spots.append([mr.position + (j["pit"] as Vector2) / Defs.SIZE * mr.size, Hud.MM_PIT_R + 2.5, "pit"])
	var keeps: Array = []
	var u := g.units()
	for i in u.size() / Defs.U_STRIDE:
		var row := i * Defs.U_STRIDE
		if int(u[row + Defs.U_KIND]) == Defs.K_TOWER:
			keeps.append(mr.position + Vector2(u[row + Defs.U_X], u[row + Defs.U_Y]) / Defs.SIZE * mr.size)
	var closest := INF
	for a in spots.size():
		var sa: Array = spots[a]
		if not mr.grow(-1.0).encloses(Rect2(sa[0] - Vector2.ONE * sa[1], Vector2.ONE * sa[1] * 2.0)):
			rel.append("%s outside the minimap" % sa[2])
		for k in keeps:
			if (sa[0] as Vector2).distance_to(k) < float(sa[1]) + 7.0:
				rel.append("%s over a tower" % sa[2])
		for b2 in range(a + 1, spots.size()):
			var sb: Array = spots[b2]
			var gap := (sa[0] as Vector2).distance_to(sb[0]) - float(sa[1]) - float(sb[1])
			closest = minf(closest, gap)
			if gap < 2.0:
				rel.append("%s / %s overlap" % [sa[2], sb[2]])
	_check("icons", rel.is_empty(),
		"relics: tier %s, effect rows %s, times %s, tooltips and chips laid out; minimap: %d camp emblems and the pit, closest gap %.0f px, clear of %d towers%s" % [
			Icons.TIER_NAMES[Icons.Tier.RELIC], Icons.RELICS, times, camps.size() / 5, closest, keeps.size(),
			"" if rel.is_empty() else ": " + "; ".join(rel.slice(0, 6))])
var _f32buf := PackedFloat32Array([0.0])

## `x` rounded to single precision, as the sim's f32 arithmetic leaves it.
func _f32(x: float) -> float:
	_f32buf[0] = x
	return _f32buf[0]

func _numbers() -> void:
	var dt := 1.0 / 30.0
	var bad := PackedStringArray()
	var rows_checked := 0
	var casts_checked := 0
	var ap_seen := 0.0
	var cdr_seen := 0.0
	var casts_wanted := 0
	for h in SimBridge.playable_heroes():
		var g := SimBridge.new()
		g.new_match(h, false, 7)
		g.test_quiet()
		g.test_gold(20000)
		# Duskglass Diadem (power, cooldown), a cooldown item, the big power item
		for k in [8, 4, 11]:
			g.buy(k)
		var hs: Dictionary = g.hero_state(0)
		ap_seen = float(hs["ap"])
		cdr_seen = float(hs["cdr"])
		for slot in 4:
			var raw: Array = SimBridge.ability(h, slot)["stats"]
			var name: String = SimBridge.spells(h)[slot][0]
			for rank in range(1, SimBridge.max_rank(slot) + 1):
				g.test_ready(slot, rank)
				hs = g.hero_state(0)
				var n: Dictionary = g.ability_numbers(slot)
				var tip := Hud.ability_tip(n)
				var shown: Array = (tip["rows"] as Array).slice((tip["rows"] as Array).size() - raw.size())
				var totals: PackedFloat32Array = hs["cd_total"]
				if absf(float(n["cooldown"]) - totals[slot]) > 0.001 or not String(tip["head"]).contains(Hud.secs(totals[slot])):
					bad.append("%s rank %d: cooldown %s, console %.2f" % [name, rank, tip["head"], totals[slot]])
				for k in raw.size():
					var r: Array = raw[k]
					var base: PackedFloat32Array = r[2]
					# in single precision, step by step, as the sim works it out (a value
					# on a rounding tie must round the way the sim's does)
					var want := func(rk: int) -> String:
						var v := _f32(_f32(base[rk - 1] + _f32(float(r[3]) * float(hs["ap"]))) + _f32(float(r[4]) * float(hs["damage"])))
						return Hud.tip_value(v, r[1])
					var now: String = want.call(rank)
					var nxt: String = want.call(rank + 1) if rank < SimBridge.max_rank(slot) else ""
					if nxt == now:
						nxt = ""
					rows_checked += 1
					if shown[k][0] != r[0] or shown[k][1] != now or shown[k][2] != nxt:
						bad.append("%s rank %d %s: shows %s -> %s, sim %s -> %s" % [name, rank, r[0], shown[k][1], shown[k][2], now, nxt])
			# the cooldown a cast leaves is the one the tooltip states
			var aim_kind: String = SimBridge.ability(h, slot)["aim"]
			if aim_kind == "passive":
				continue
			casts_wanted += 1
			_open_start(g, slot)
			var me: Vector2 = g.aim_plan(slot, 0, 0)["from"]
			var at := me + Vector2(1, -1).normalized() * (150.0 if h == 7 and slot == 3 else 260.0)
			# an ally spell goes on the allied hero standing there
			g.test_place(1 if aim_kind == "ally" else 5, at.x, at.y)
			g.test_ready(slot, SimBridge.max_rank(slot))
			g.test_hp(1 if aim_kind == "ally" else 5, 5000.0)
			g.test_mana(0, 100000.0)
			var want_cd := float(g.ability_numbers(slot)["cooldown"])
			g.cast(slot, at.x, at.y)
			var seen := -1.0
			for t in 60:
				g.tick()
				var cd: float = (g.hero_state(0)["cd"] as PackedFloat32Array)[slot]
				if cd > 0.0:
					seen = cd
					break
			casts_checked += 1
			if seen < want_cd - dt - 0.002 or seen > want_cd + 0.002:
				bad.append("%s: tooltip cooldown %.2f, the cast left %.2f" % [name, want_cd, seen])
			g.test_place(1 if aim_kind == "ally" else 5, 4300, 500)
	_check("numbers", bad.is_empty() and rows_checked > 300 and casts_checked == casts_wanted and casts_wanted >= 40,
		"%d tooltip numbers at every rank (with %d AP and %d%% cooldown reduction) and %d cast cooldowns match the sim%s" % [
			rows_checked, roundi(ap_seen), roundi(cdr_seen * 100.0), casts_checked, "" if bad.is_empty() else ": " + "; ".join(bad.slice(0, 6))])
	# the console's DMG: Svardan's God's Strength adds its bonus damage
	var gj := SimBridge.new()
	gj.new_match(1, false, 7)
	gj.test_quiet()
	gj.test_ready(3, 1)
	var before: Dictionary = gj.hero_state(0)
	gj.cast(3, 0, 0)
	for t in 30:
		gj.tick()
	var after: Dictionary = gj.hero_state(0)
	var c0: Array = Hud.stat_cells(before)[0]
	var c1: Array = Hud.stat_cells(after)[0]
	var bonus := float(SimBridge.ability(1, 3)["stats"][0][2][0])
	_check("numbers", c0[1] == "%d" % roundi(float(before["damage_base"])) and c1[1] == "%d" % roundi(float(after["damage_base"]) + bonus)
			and c1[2] == Hud.BUFFED,
		"console DMG: %s before God's Strength, %s during it (base %d + %d bonus, shown green %s)" % [
			c0[1], c1[1], roundi(float(after["damage_base"])), roundi(bonus), c1[2] == Hud.BUFFED])

# ------------------------------------------------------------------ round 3: announcer

func _audio() -> void:
	var sfx := Sfx.new()
	root.add_child(sfx)
	sfx.process_mode = Node.PROCESS_MODE_DISABLED
	# the critic's case: muted, a line is announced, then the sound comes back
	if not sfx.muted:
		sfx.toggle_mute()
	sfx.announce("vo_battle")
	var queued_muted := sfx._voice.duplicate()
	sfx.toggle_mute()
	sfx._process(0.01)
	var played := sfx._announcer.stream.resource_path if sfx._announcer.stream else "nothing"
	_check("audio", queued_muted.is_empty() and played == "nothing",
		"a line announced while muted: queue %s, after unmuting the announcer plays %s" % [queued_muted, played])
	# lines queued in a match don't follow the player to the menu, and a new match
	# starts with its own welcome only
	sfx.match_start()
	sfx.announce("vo_tower_lost")
	sfx.announce("vo_streak3")
	var in_match := sfx._voice.duplicate()
	sfx.set_scene("menu")
	var at_menu := sfx._voice.duplicate()
	sfx.announce("vo_double")
	sfx.match_start()
	_check("audio", in_match.size() == 3 and at_menu.is_empty() and not sfx._announcer.playing and sfx._voice == ["vo_welcome"],
		"scene changes: in the match %s, at the menu %s (announcer playing %s), a new match %s" % [
			in_match, at_menu, sfx._announcer.playing, sfx._voice])
	# Round 4, P2-10: counterplay by ear and ducking. A foe beside the camera: its pin
	# count passes a third, two thirds, then pins; a bind on it breaks with time left;
	# the same rows unseen make no sound; a big event ducks incidental hits.
	sfx.listener = Vector2(1000, 1000)
	var st := SimBridge.COUNTER_STRIDE
	var cur := PackedFloat32Array()
	cur.resize(10 * Defs.U_STRIDE)
	var foe := 5
	cur[foe * Defs.U_STRIDE + Defs.U_X] = 1000.0
	cur[foe * Defs.U_STRIDE + Defs.U_Y] = 1000.0
	var row := func(pin: float, bind: float, seen: bool) -> PackedFloat32Array:
		var c := PackedFloat32Array()
		c.resize(10 * st)
		c[foe * st] = pin
		c[foe * st + 1] = bind
		c[foe * st + 3] = -1.0
		c[foe * st + 5] = 1.0 if seen else 0.0
		return c
	var heard := func() -> Array: return sfx._last.keys()
	sfx._last.clear()
	sfx.counterplay(row.call(0.6, 0.0, true), cur)
	var third: Array = heard.call()
	sfx.counterplay(row.call(1.1, 0.0, true), cur)
	var two: Array = heard.call()
	cur[foe * Defs.U_STRIDE + Defs.U_FLAGS] = Defs.F_STUN
	sfx.counterplay(row.call(0.0, 0.0, true), cur)
	var pinned: Array = heard.call()
	var ducked := sfx.duck_gain()
	cur[foe * Defs.U_STRIDE + Defs.U_FLAGS] = 0
	sfx.counterplay(row.call(0.0, 3.0, true), cur)
	sfx.counterplay(row.call(0.0, 0.0, true), cur)
	var snapped: Array = heard.call()
	sfx._last.clear()
	sfx.counterplay(row.call(0.0, 3.0, false), cur)
	sfx.counterplay(row.call(0.9, 0.0, false), cur)
	var unseen: Array = heard.call()
	_check("audio", third == ["boulder@0.55"] and two.has("boulder@0.7") and pinned.has(Sfx.PIN_SFX)
			and ducked < 0.5 and Sfx.BIND_BREAK_SFX.all(func(c): return snapped.has(c))
			and unseen.is_empty(),
		"counterplay by ear: a third %s, two thirds %s, the pin %s (incidental gain then %.2f), a broken bind %s, unseen rows %s" % [
			third, two, pinned, ducked, snapped, unseen])
	# the Gloamwell claim is its own sound, not a spell's
	var claim := PackedFloat32Array()
	claim.resize(Defs.C_STRIDE)
	claim[0] = Defs.Cue.SHRINE_CLAIM
	claim[4] = -1
	claim[5] = 0
	sfx._last.clear()
	sfx._duck_until = 0.0
	sfx.react(claim, cur)
	var claimed: Array = heard.call()
	var claim_duck := sfx.duck_gain()
	_check("audio", claimed.has(Sfx.CLAIM_OURS[0]) and claimed.has(Sfx.CLAIM_OURS[1]) and not claimed.has("heal")
			and claim_duck < 0.5,
		"Gloamwell claimed by Dawn: %s (incidental gain %.2f)" % [claimed, claim_duck])
	cur[foe * Defs.U_STRIDE + Defs.U_KIND] = Defs.K_BOSS
	var swing := PackedFloat32Array([Defs.Cue.ATTACK_HIT, 0, 1000, 1000, foe, 0, 0, 0])
	sfx._last.clear()
	sfx.react(swing, cur)
	var light: Array = heard.call()
	sfx._last.clear()
	swing[0] = Defs.Cue.NEUTRAL_SKILL
	swing[5] = 3
	sfx.react(swing, cur)
	var bash: Array = heard.call()
	# his own clips (on_boss_event): a bite for a plain hit, a slam and a stun for a bash
	_check("audio", light.has("tharvok_bite") and not light.has("stun_bash")
			and bash.has("tharvok_slam") and bash.has("stun_bash") and not bash.has("tharvok_bite"),
		"Tharvok hit %s, stun %s" % [light, bash])
	# stop the music match_start began before freeing the node (a player freed while
	# playing leaves its stream to the audio server at exit)
	await _free_sfx(sfx)

## Stop an Sfx node's players, free it, and give the audio server time to drop their
## playbacks (it does so over its next mixes and frames; quitting before that reports
## their streams still in use at exit).
func _free_sfx(sfx: Sfx) -> void:
	sfx.stop_all()
	await process_frame
	await create_timer(0.1).timeout
	sfx.free()
	await create_timer(0.15).timeout
	await process_frame

## Every clip the client names (effects and their takes, announcer lines, music) loads,
## and every hero's 24 voice lines resolve.
func _audio_assets() -> void:
	var sfx := Sfx.new()
	root.add_child(sfx)
	sfx.process_mode = Node.PROCESS_MODE_DISABLED
	var names := Sfx.all_clips()
	var missing: Array[String] = []
	for n in names:
		if sfx._stream(n) == null:
			missing.append(n)
	_check("audio", missing.is_empty() and names.size() > 150,
		"files: %d clips named (effects, takes, announcer, music), missing %s" % [names.size(), missing])
	var lines_missing: Array[String] = []
	var short: Array[String] = []
	for h in Sfx.VOICES.size():
		for line in Sfx.VOICE_LINES:
			var clip := Sfx.voice_clip(h, line)
			var st := sfx._stream(clip)
			if st == null:
				lines_missing.append(clip)
			elif st.get_length() < 0.2:
				short.append(clip)
	var unknown: Array[String] = []
	for cat in Sfx.HERO_LINES:
		for line in Sfx.HERO_LINES[cat][0]:
			if not Sfx.VOICE_LINES.has(line) and not Sfx.CAST_LINES.has(line):
				unknown.append("%s:%s" % [cat, line])
	# spell lines (cast_q/w/e) are optional per hero, but a hero has all of them or none
	var cast_voiced: Array[String] = []
	for h in Sfx.VOICES.size():
		var n := 0
		for line in Sfx.CAST_LINES:
			if sfx._stream(Sfx.voice_clip(h, line)) != null:
				n += 1
		if n == Sfx.CAST_LINES.size():
			cast_voiced.append(Sfx.VOICES[h])
		elif n > 0:
			lines_missing.append("%s: %d of %d spell lines" % [Sfx.VOICES[h], n, Sfx.CAST_LINES.size()])
	sfx.preload_hero(Sfx.VOICES.find("kessa"))
	var kessa_casts := sfx.hero_has("cast_q")
	sfx.preload_hero(0)
	var veyra_casts := sfx.hero_has("cast_q")
	sfx.hero_voice = -1
	_check("audio", lines_missing.is_empty() and short.is_empty() and unknown.is_empty()
		and Sfx.VOICES.size() == Defs.HEROES.size() and cast_voiced.size() >= 4 and kessa_casts and not veyra_casts,
		"voices: %d heroes x %d lines (spell lines for %s), missing %s, under 0.2 s %s, categories naming unknown lines %s" % [
			Sfx.VOICES.size(), Sfx.VOICE_LINES.size(), cast_voiced, lines_missing, short, unknown])
	await _free_sfx(sfx)

## The music state machine, the stinger's hand-over, the hero voice channel and the new
## announcer hooks.
func _audio_rules() -> void:
	var sfx := Sfx.new()
	root.add_child(sfx)
	sfx.process_mode = Node.PROCESS_MODE_DISABLED
	# the front end's flow (muted, so only the tracks move): the title's theme, the hero
	# select's, then the loading screen's
	sfx.muted = true
	var flow := []
	sfx.menu_screen("title")
	sfx.enter_menu()
	flow.append(sfx.music_track())
	sfx.menu_screen("select")
	flow.append(sfx.music_track())
	sfx.loading_music()
	flow.append(sfx.music_track())
	_check("music", flow == ["menu_theme", "hero_select", "loading"],
		"front end: title, hero select, loading play %s" % [flow])
	# music: priority plus hysteresis (muted, so only the states and tracks move)
	sfx._in_match = true
	var t0 := 1000.0
	sfx._set_music_state("laning", t0)
	var steps := [
		["fight", 1.0, "laning"],    # a fight can't cut in within MIN_SWITCH of a change
		["fight", 6.5, "fight"],
		["laning", 7.0, "fight"],    # calmer: wanted CALM_HOLD s and the state held DWELL s
		["laning", 14.0, "fight"],
		["laning", 25.0, "laning"],
		["jungle", 32.0, "laning"],  # the jungle bed waits its MUSIC_ENTER 6 s
		["jungle", 38.5, "jungle"],
		["boss", 39.0, "jungle"],
		["boss", 45.0, "boss"],
		["siege", 46.0, "boss"],     # lower than the boss: holds
		["laning", 50.0, "boss"],
		["boss", 52.0, "boss"],      # flicker back: the calm clock restarts
		["laning", 60.0, "boss"],
		["laning", 66.5, "laning"],
	]
	var got: Array[String] = []
	var bad := false
	for s in steps:
		sfx.music_step(s[0], t0 + float(s[1]))
		got.append("%s@%s>%s" % [s[0], s[1], sfx.music_state()])
		bad = bad or sfx.music_state() != s[2]
	_check("music", not bad, "hysteresis: " + ", ".join(got))
	sfx._set_music_state("fight", t0 + 100.0)
	var fight_track := sfx.music_track()
	sfx._set_music_state("boss", t0 + 120.0)
	var boss_track := sfx.music_track()
	_check("music", fight_track == "battle_mid" and boss_track == "boss"
		and Sfx.next_pass("laning") == "laning_2" and Sfx.next_pass("laning_2") == "laning"
		and Sfx.next_pass("battle_mid") == "battle_mid",
		"tracks: fight %s, boss %s; laning beds alternate %s > %s > %s" % [fight_track, boss_track,
			"laning", Sfx.next_pass("laning"), Sfx.next_pass("laning_2")])
	# the ending: the stinger plays, then the loading theme, at the music volume setting
	sfx.muted = false
	sfx._tracks.clear()
	sfx._music_name = ""
	sfx.set_music_volume(0.5)
	sfx.end_music(true)
	var stinger := sfx.music_track()
	var tr: Dictionary = sfx._tracks.back()
	(tr["p"] as AudioStreamPlayer).stop()
	tr["t0"] = sfx._now() - 2.0
	sfx._fade_music(0.1)
	var after := sfx.music_track()
	sfx._fade_music(Sfx.XFADE)
	var top: Dictionary = sfx._tracks.back()
	var want_db := linear_to_db(float(Sfx.MUSIC["loading"][2]) * 0.5)
	var db := (top["p"] as AudioStreamPlayer).volume_db
	_check("music", stinger == "victory" and after == "loading" and not sfx._in_match and absf(db - want_db) < 0.1,
		"ending: stinger %s, then %s at %.1f dB (want %.1f, music volume 0.5)" % [stinger, after, db, want_db])
	for x in sfx._tracks:
		(x["p"] as AudioStreamPlayer).stop()
	sfx._tracks.clear()
	# the hero voice: one line at a time; a weightier one cuts in, the rest wait their turn
	sfx.preload_hero(3)
	var said_kill := sfx.hero_say("kill", true)
	var said_level := sfx.hero_say("level", true)
	var said_death := sfx.hero_say("death", true)
	var said_move := sfx.hero_say("move", true)
	var voices := 1 if sfx._hero_player.playing else 0
	for p in sfx._pool:
		if p.playing and p.stream and p.stream.resource_path.contains("/voice/"):
			voices += 1
	var now_line: String = sfx._hero_player.stream.resource_path.get_file() if sfx._hero_player.stream else ""
	sfx._hero_player.stop()
	sfx._hero_busy_until = 0.0
	var kill_again := sfx.hero_say("kill", true)
	var said_ack := sfx.hero_say("move", true)
	sfx._hero_busy_until = 0.0
	var ack_again := sfx.hero_say("attack", true)
	sfx._hero_busy_until = 0.0
	sfx._hero_cd.clear()
	sfx.announce("vo_battle")
	var buy_over_announcer := sfx.hero_say("buy", true)
	var lowhp_over_announcer := sfx.hero_say("lowhp", true)
	_check("voice", said_kill and not said_level and said_death and not said_move and voices <= 1
		and now_line == "death.ogg" and not kill_again and said_ack and not ack_again
		and not buy_over_announcer and lowhp_over_announcer,
		"kill %s, level while speaking %s, death cuts in %s (%s, %d voice), move while busy %s, kill on cooldown %s, move %s then attack %s (shared cooldown), buy over the announcer %s, low health %s" % [
			said_kill, said_level, said_death, now_line, voices, said_move, kill_again, said_ack,
			ack_again, buy_over_announcer, lowhp_over_announcer])
	sfx._hero_player.stop()
	# announcer hooks: queued once each, capped, a priority-0 line only when the announcer is free
	sfx._quiet_announcer()
	sfx._ann_cd.clear()
	sfx.on_boss_event("death", Vector2(2400, 2400), 1)
	sfx.on_ember_event("pickup", 3, Vector2(2400, 2400))
	sfx.on_camp_spawn(Vector2.INF, true)
	sfx.on_camp_spawn(Vector2.INF, true)
	sfx.announce("vo_denied", 0)
	var queued := sfx._voice.duplicate()
	sfx._quiet_announcer()
	sfx._horn_max = -1.0
	sfx._said30 = false
	sfx.pre_horn(45.0)
	sfx.pre_horn(29.9)
	var long_wait := sfx._voice.duplicate()
	sfx._quiet_announcer()
	sfx._horn_max = -1.0
	sfx._said30 = false
	sfx.pre_horn(8.0)
	sfx.pre_horn(0.5)
	_check("voice", queued == ["vo_boss_slain_dusk", "vo_ember_claimed", "vo_wilds_awaken"]
		and long_wait == ["vo_thirty_seconds"] and sfx._voice.is_empty(),
		"announcer: hooks queue %s; a 45 s wait for the horn says %s, an 8 s one %s" % [queued, long_wait, sfx._voice])
	await _free_sfx(sfx)

## A cue row for Sfx.react(): type, time, x, y, a, b, id(a), news.
func _cue_row(t: int, p: Vector2, a: int, b: int) -> PackedFloat32Array:
	return PackedFloat32Array([t, 0.0, p.x, p.y, a, b, a, 0.0])

func _audio_jungle() -> void:
	var sfx := Sfx.new()
	root.add_child(sfx)
	sfx.process_mode = Node.PROCESS_MODE_DISABLED
	sfx.muted = false
	sfx._in_match = true
	sfx.listener = Vector2(3600, 3600)
	# the board: ten heroes (the player at the camera), Tharvok, a Mire Imp, a Hollow Shaman
	# and a Stone Warden by the camera, and an Elder Drake hidden in the fog
	var st := Defs.U_STRIDE
	var cur := PackedFloat32Array()
	cur.resize(15 * st)
	var put := func(i: int, team: int, kind: int, sub: int, p: Vector2, flags: int) -> void:
		var b := i * st
		cur[b + Defs.U_ID] = i
		cur[b + Defs.U_TEAM] = team
		cur[b + Defs.U_KIND] = kind
		cur[b + Defs.U_HERO] = sub
		cur[b + Defs.U_X] = p.x
		cur[b + Defs.U_Y] = p.y
		cur[b + Defs.U_HP] = 500.0
		cur[b + Defs.U_MHP] = 500.0
		cur[b + Defs.U_FLAGS] = flags
	for i in 10:
		put.call(i, 0 if i < 5 else 1, Defs.K_HERO, i, Vector2(3600, 3600) if i == 0 else Vector2(400 + 300 * i, 400), 0)
	var pit := Vector2(3700, 3700)
	put.call(10, Defs.NEUTRAL, Defs.K_BOSS, -1, pit, 0)
	put.call(11, Defs.NEUTRAL, Defs.K_NEUTRAL, 0, Vector2(3550, 3650), 0)
	put.call(12, Defs.NEUTRAL, Defs.K_NEUTRAL, 2, Vector2(3650, 3550), 0)
	put.call(13, Defs.NEUTRAL, Defs.K_NEUTRAL, 3, Vector2(3650, 3650), 0)
	put.call(14, Defs.NEUTRAL, Defs.K_NEUTRAL, 5, Vector2(4150, 3600), Defs.F_HIDDEN)
	var at := Vector2(3620, 3620)
	# each step: the cues, then the clips that must play and the announcer lines queued
	var steps := [
		["bite", [[Defs.Cue.ATTACK_HIT, at, 10, 0]], ["tharvok_bite", "tharvok_roar"], []],
		["bash", [[Defs.Cue.NEUTRAL_SKILL, at, 10, 3]], ["tharvok_slam", "stun_bash"], []],
		["shockwave", [[Defs.Cue.NEUTRAL_SKILL, pit, 10, 2]], ["tharvok_shockwave"], []],
		["slam", [[Defs.Cue.NEUTRAL_SKILL, at, 13, 0]], ["warden_attack@0.8", "stun_bash"], []],
		["mend", [[Defs.Cue.NEUTRAL_SKILL, at, 12, 1]], ["shaman_cast"], []],
		["imp hit", [[Defs.Cue.ATTACK_HIT, at, 11, 0]], ["imp_attack"], []],
		["shaman shot", [[Defs.Cue.ATTACK_RELEASE, at, 12, 0], [Defs.Cue.ATTACK_HIT, at, 12, 0]], ["shaman_cast@1.2", "magic_hit@1.2"], []],
		["imp death", [[Defs.Cue.DEATH, at, 11, 0]], ["imp_death"], []],
		["boss death", [[Defs.Cue.DEATH, pit, 10, 0]], [], []],
		["slain", [[Defs.Cue.BOSS_SLAIN, pit, 0, 0]], ["tharvok_death"], ["vo_boss_slain_dawn"]],
		["ember taken", [[Defs.Cue.PICKUP, pit, 0, Defs.DROP_EMBER]], ["ember_pickup"], ["vo_ember_claimed"]],
		["pearl taken", [[Defs.Cue.PICKUP, pit, 0, Defs.DROP_PEARL]], ["pearl@1.25"], []],
		["ember save", [[Defs.Cue.EMBER_SAVE, at, 0, 6]], ["ember_revive"], ["vo_ember_revive"]],
		["ember rise", [[Defs.Cue.EMBER_REVIVE, at, 0, -1]], ["respawn"], []],
		["ember fade", [[Defs.Cue.EMBER_FADE, at, 0, -1]], ["ember_fade"], ["vo_ember_fades"]],
		["pearl drink", [[Defs.Cue.PEARL_USE, at, 0, -1]], ["pearl"], []],
		["pearl break", [[Defs.Cue.PEARL_BREAK, at, 0, -1]], ["pearl@0.65", "ward_destroy@1.3"], []],
	]
	var bad: Array[String] = []
	var heard := {}
	var ducked := {}
	var boss_music := false
	for step in steps:
		sfx._last.clear()
		sfx._quiet_announcer()
		sfx._duck_until = 0.0
		var c := PackedFloat32Array()
		for row in step[1]:
			c.append_array(_cue_row(row[0], row[1], row[2], row[3]))
		sfx.react(c, cur)
		var played: Array = sfx._last.keys()
		heard[step[0]] = played
		ducked[step[0]] = sfx.duck_gain() < 1.0
		if step[0] == "bite":
			boss_music = sfx._music_wanted()[0] == "boss"
		var want: Array = step[2]
		var lines: Array = step[3]
		var ok := played.size() == want.size() and want.all(func(n): return played.has(n)) and sfx._voice == lines
		if not ok:
			bad.append("%s: %s %s" % [step[0], played, sfx._voice])
	var fallbacks := ["boss_bash", "boss_shockwave", "boss_death", "ember_pickup", "ember_burn",
		"ember_revive", "pearl_drink", "pearl_break"]
	var consts: Dictionary = sfx.get_script().get_script_constant_map()
	_check("sound", bad.is_empty() and not consts.has("JUNGLE_SFX") and not consts.has("JUNGLE_VO")
		and not sfx.has_method("_or") and not Sfx.all_clips().has("vo_tharvok_slain"),
		"jungle cues play the generated clips through the hooks, no stand-ins (%s)%s" % [
			", ".join(heard.keys().map(func(k): return "%s %s" % [k, heard[k]])),
			("; wrong: " + "; ".join(bad)) if not bad.is_empty() else ""])
	_check("sound", boss_music and ducked["slain"] and ducked["ember save"] and not ducked["pearl drink"]
		and sfx._boss_until < 0.0,
		"boss music wanted while Tharvok fights by the camera %s, then dropped at his fall %s; Tharvok slain ducks %s, an Ember save ducks %s, a Pearl drunk doesn't %s" % [
			boss_music, sfx._boss_until < 0.0, ducked["slain"], ducked["ember save"], not ducked["pearl drink"]])
	# jungle_tick: the pit, the wilds awakening once, a fill heard only in sight by the camera
	sfx._last.clear()
	sfx._quiet_announcer()
	sfx._ann_cd.clear()
	var camps := PackedFloat32Array([3650, 3650, 2, 0, 0,  4150, 3600, 3, 1, 0,  900, 900, 0, 0, 0])
	var j := {"pit": pit, "boss_up": true, "camps": camps}
	sfx.jungle_tick(j, cur)
	var before: Array = sfx._last.keys()
	for k in 3:
		camps[k * 5 + 4] = 1.0
	j["camps"] = camps
	sfx.jungle_tick(j, cur)
	var first_fill: Array = sfx._last.keys()
	var first_lines := sfx._voice.duplicate()
	sfx._last.clear()
	sfx._quiet_announcer()
	camps[4] = 0.0
	sfx.jungle_tick(j, cur)
	camps[4] = 1.0
	sfx.jungle_tick(j, cur)
	var refill: Array = sfx._last.keys()
	var refill_lines := sfx._voice.duplicate()
	sfx._quiet_announcer()
	j["boss_up"] = false
	sfx.jungle_tick(j, cur)
	var gone_lines := sfx._voice.duplicate()
	j["boss_up"] = true
	sfx.jungle_tick(j, cur)
	var back_lines := sfx._voice.duplicate()
	_check("sound", sfx._boss_pit == pit and before.is_empty() and first_fill == ["camp_respawn"]
		and first_lines == ["vo_wilds_awaken"] and refill == ["camp_respawn"] and refill_lines.is_empty()
		and gone_lines.is_empty() and back_lines == ["vo_boss_respawn"],
		"jungle_tick: pit %s; first fill plays %s and says %s (the fogged camp and the far one stay quiet); a refill in sight plays %s, says %s; Tharvok known gone says %s, seen back says %s" % [
			sfx._boss_pit, first_fill, first_lines, refill, refill_lines, gone_lines, back_lines])
	await _free_sfx(sfx)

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
			# a tower's or a core's fall is public news (Game::cue_seen), seen or not
			elif int(u[a * Defs.U_STRIDE + Defs.U_KIND]) not in [Defs.K_TOWER, Defs.K_CORE]:
				key = "death"
			if key == "":
				continue
			counts[key] += 1
			# F_HIDDEN is the end of the tick's: for a hero that stepped out of sight after
			# levelling up where Dawn saw it (the cue's spot), it says fog, not invisibility,
			# so it only counts while the hero still stands where Dawn sees
			var at := Vector2(u[a * Defs.U_STRIDE + Defs.U_X], u[a * Defs.U_STRIDE + Defs.U_Y])
			var invisible: bool = int(u[a * Defs.U_STRIDE + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0 and sees.call(at)
			var fogged: bool = not sees.call(p) or (key == "level" and invisible)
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
	var shop := SimBridge.shop()
	var act_ok := act.size() == 27
	for j in act.size():
		act_ok = act_ok and int(shop[act[j]][7]) == j
	# the Lodestar Scroll: a consumable with a use, never sold
	var scroll := -1
	for k in shop.size():
		if String(shop[k][0]) == "Lodestar Scroll":
			scroll = k
	_check("items", act_ok and shop.size() == 54 and SimBridge.ward_item() == 39 and int(shop[39][7]) == -1 and scroll >= 0
			and act.has(scroll) and String(shop[scroll][0]) == "Lodestar Scroll" and not SimBridge.sellable(scroll),
		"%d items with a use among %d, each knowing its cooldown slot: %s; the Watchlight %d; the Lodestar Scroll %d (sellable %s)" % [
			act.size(), shop.size(), act, SimBridge.ward_item(), scroll, SimBridge.sellable(scroll)])
	# layout: every tab's grid inside the shop and apart; the shop clear of the console, the
	# gold bag (a click there closes it) and the satchel; the satchel on screen, clear of the
	# console and the minimap
	var vp := Vector2(1920, 1080)
	var console := Hud.console_rect(vp)
	var bag := Rect2(console.position.x + console.size.x - 222 - 2, console.position.y + 16 - 56, 212, 40)
	var sat := Hud.satchel_rect(vp)
	var ok := true
	var panel := Rect2()
	for t in Hud.shelf_count():
		var lay := Hud.shop_rects(vp, t)
		panel = lay["shop_panel"]
		for k in Hud.tab_items(t):
			var r: Rect2 = lay.get("shop_row%d" % k, Rect2())
			ok = ok and panel.encloses(r) and r.size.y > 60.0 and not r.intersects(lay["shop_details"])
		for j in 8:
			ok = ok and panel.encloses(lay["shop_rec%d" % j])
		for j in Hud.shelf_count():
			ok = ok and panel.encloses(lay["shop_tab%d" % j])
		ok = ok and panel.encloses(lay["shop_details"]) and (lay["shop_details"] as Rect2).encloses(lay["shop_buy"])
	# every item picked: its recipe chips and builds-into cards inside the details pane,
	# apart, above the buy button; every item it builds into has a card (or is counted)
	var crowded := PackedStringArray()
	for k in shop.size():
		var lay := Hud.shop_rects(vp, Hud.item_tab(k), k)
		var d: Rect2 = lay["shop_details"]
		var buy: Rect2 = lay["shop_buy"]
		var dl := Hud.details_layout(d, k)
		var pieces: Array = []
		for key in lay:
			var name := String(key)
			if name.begins_with("shop_part") or name.begins_with("shop_into"):
				pieces.append(lay[key])
		for r: Rect2 in pieces:
			if not d.encloses(r) or r.end.y > buy.position.y - 20.0:
				crowded.append("%s %s" % [shop[k][0], r])
		var cards: Array = dl["cards"]
		for i in cards.size():
			for j in i:
				if (cards[i] as Rect2).intersects(cards[j]):
					crowded.append("%s cards %d/%d" % [shop[k][0], i, j])
		if cards.size() + int(dl["more"]) != Hud.builds_into(k).size() or cards.size() < mini(Hud.builds_into(k).size(), 5):
			crowded.append("%s shows %d of %d" % [shop[k][0], cards.size(), Hud.builds_into(k).size()])
	ok = ok and crowded.is_empty()
	if not crowded.is_empty():
		print("  crowded details: ", "; ".join(crowded.slice(0, 6)))
	var sl := Hud.satchel_rects(vp)
	for k in sl:
		ok = ok and sat.encloses(sl[k])
	_check("items", ok and not panel.intersects(console) and not panel.intersects(bag) and not panel.intersects(sat)
			and Rect2(Vector2.ZERO, vp).encloses(sat) and not sat.intersects(console) and not sat.intersects(Hud.map_rect(vp)),
		"shop %s with every tab's grid inside, clear of the console %s, the gold bag %s and the satchel %s" % [panel, console, bag, sat])
	# buy the Clearwater Charm with a right click on its cell, once: its parts come with it
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(8, false, 7)
	b.bridge.fast_forward(30 * 420)
	b.bridge.test_gold(2000)
	b.shop_items = shop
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
	b.set_process(false)
	hud.init_shop(b.bridge.hero())
	b.toggle_shop()
	var charm := act[0]
	hud._shop_tab = Hud.item_tab(charm)
	hud.rects = Hud.shop_rects(vp, hud._shop_tab)
	var st := func() -> Dictionary: return b.bridge.hero_state(0)
	var g0 := int(st.call()["gold"])
	var full := int(b.shop_items[charm][2])
	_click(hud, (hud.rects["shop_row%d" % charm] as Rect2).get_center(), MOUSE_BUTTON_RIGHT)
	var g1 := int(st.call()["gold"])
	_click(hud, (hud.rects["shop_row%d" % charm] as Rect2).get_center(), MOUSE_BUTTON_RIGHT)
	var held := (st.call()["items"] as PackedInt32Array)[charm]
	_check("items", g1 == g0 - full and int(st.call()["gold"]) == g1 and held == 1,
		"right click on the Clearwater Charm buys one, parts and recipe included: gold %d -> %d -> %d (full %d), held %d" % [
			g0, g1, int(st.call()["gold"]), full, held])
	# keys 1-6: use the item in that slot; its cooldown shows in hero_state() and a second
	# press is refused
	b.stats = st.call()
	var slots: PackedInt32Array = b.stats["slots"]
	var s := slots.find(charm)
	b.use_slot(s, Vector2.ZERO)
	var cd := st.call()["item_cd"] as PackedFloat32Array
	var total := st.call()["item_cd_total"] as PackedFloat32Array
	var ready := st.call()["item_ready"] as PackedInt32Array
	var used := false
	var cues := b.bridge.take_cues()
	for k in cues.size() / Defs.C_STRIDE:
		var i := k * Defs.C_STRIDE
		used = used or (int(cues[i]) == Defs.Cue.ITEM_USE and int(cues[i + 4]) == 0 and int(cues[i + 5]) == 0)
	_check("items", s >= 0 and used and absf(cd[0] - total[0]) < 0.01 and ready[0] == 0 and not b.bridge.use_slot(s, 0.0, 0.0),
		"key %d uses the Charm: ITEM_USE cue %s, cooldown %.1f of %.1f, ready %d, second use refused" % [s + 1, used, cd[0], total[0], ready[0]])
	b.queue_free()
	# the mid-tier boots: their own smaller actives and cooldowns, through the same bridge
	var boot_sim := SimBridge.new()
	boot_sim.new_match(8, false, 7)
	boot_sim.test_quiet()
	boot_sim.test_gold(20000)
	var bought_boots := true
	for k in [25, 26, 9]:
		bought_boots = boot_sim.buy(k) and bought_boots
	var quick := act.find(25)
	var quick_speed := float(boot_sim.hero_state(0)["speed"])
	var quick_used := boot_sim.use_item(quick, 0.0, 0.0)
	var quick_state := boot_sim.hero_state(0)
	_check("items", bought_boots and quick >= 0 and quick_used
			and absf(float(quick_state["speed"]) - quick_speed * 1.22) < 0.5
			and absf(float(quick_state["status"]["haste"]) - 2.5) < 0.01
			and absf(float(quick_state["item_cd"][quick]) - 24.0) < 0.01,
		"Hasteweave Boots: Quickstep raises speed %.1f -> %.1f for %.1f s (cooldown %.1f)" % [
			quick_speed, float(quick_state["speed"]), float(quick_state["status"]["haste"]), float(quick_state["item_cd"][quick])])
	var well := act.find(26)
	var well_at := _hero_at(boot_sim)
	boot_sim.test_place(1, well_at.x + 500.0, well_at.y)
	boot_sim.test_place(2, well_at.x + 700.0, well_at.y)
	boot_sim.test_place(5, well_at.x + 200.0, well_at.y)
	for i in [0, 1, 2, 5]:
		boot_sim.test_mana(i, 0.0)
	var well_used := boot_sim.use_item(well, well_at.x, well_at.y)
	_check("items", well >= 0 and well_used
			and float(boot_sim.hero_state(0)["mana"]) > 0.0 and float(boot_sim.hero_state(1)["mana"]) > 0.0
			and float(boot_sim.hero_state(2)["mana"]) == 0.0 and float(boot_sim.hero_state(5)["mana"]) == 0.0
			and absf(float(boot_sim.hero_state(0)["item_cd"][well]) - 48.0) < 0.01,
		"Sunstride Sabatons: Welltap fills self/near ally %.0f/%.0f, leaves far ally/enemy %.0f/%.0f (cooldown %.1f)" % [
			float(boot_sim.hero_state(0)["mana"]), float(boot_sim.hero_state(1)["mana"]),
			float(boot_sim.hero_state(2)["mana"]), float(boot_sim.hero_state(5)["mana"]),
			float(boot_sim.hero_state(0)["item_cd"][well])])
	var steadfast := act.find(9)
	boot_sim.test_status(0, "slow", 3.0)
	var steadfast_used := boot_sim.use_item(steadfast, well_at.x, well_at.y)
	var steadfast_state := boot_sim.hero_state(0)
	_check("items", steadfast >= 0 and steadfast_used and float(steadfast_state["status"]["slow"]) == 0.0
			and absf(float(steadfast_state["status"]["shield"]) - 108.0) < 0.01
			and absf(float(steadfast_state["item_cd"][steadfast]) - 34.0) < 0.01,
		"Galeborne Greaves: Steadfast sheds the slow and shields %.0f (cooldown %.1f)" % [
			float(steadfast_state["status"]["shield"]), float(steadfast_state["item_cd"][steadfast])])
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

# ------------------------------------------------------------------ height tiers

func _tiers() -> void:
	var g := SimBridge.new()
	g.new_match(0, false, 7)
	g.test_quiet()
	g.test_gold(2000)
	var n := SimBridge.vision_size()
	var cell := SimBridge.vision_cell()
	var seen := func(p: Vector2) -> bool:
		var grid := g.vision_grid()
		return grid[clampi(int(p.y / cell), 0, n - 1) * n + clampi(int(p.x / cell), 0, n - 1)] != 0
	# Dawn's structures, to keep the trial clear of their sight
	var u := g.units()
	var dawn: Array[Vector2] = []
	for i in range(10, 30):
		if int(u[i * Defs.U_STRIDE + Defs.U_TEAM]) == 0:
			dawn.append(Vector2(u[i * Defs.U_STRIDE + Defs.U_X], u[i * Defs.U_STRIDE + Defs.U_Y]))
	# a walkable jungle ledge (beyond the top of a ledge ramp, 6-17) out of sight of every
	# Dawn structure, and the mid ground beyond the ramp's foot
	var top := Vector2(-1, -1)
	var below := Vector2(-1, -1)
	var best := 0.0
	var rp := MapGen.ramps()
	for r in range(6, rp.size() / 7):
		var rtop := Vector2(rp[r * 7], rp[r * 7 + 1])
		var foot := Vector2(rp[r * 7 + 2], rp[r * 7 + 3])
		var dir := (rtop - foot).normalized()
		var p := rtop + dir * 110.0
		var clear := INF
		for d in dawn:
			clear = minf(clear, d.distance_to(p))
		if clear > best and SimBridge.tier_at(p.x, p.y) == 2:
			best = clear
			top = p
			below = foot - dir * 140.0
	# what Dawn sees within 900 of its hero, by tier (no other Dawn unit is near)
	var lit := func(at: Vector2) -> Array:
		var by := [0, 0, 0]
		var grid := g.vision_grid()
		for j in n:
			for i in n:
				var c := (Vector2(i, j) + Vector2(0.5, 0.5)) * cell
				if c.distance_to(at) < 900.0 and grid[j * n + i] != 0:
					by[SimBridge.tier_at(c.x, c.y)] += 1
		return by
	g.test_place(0, below.x, below.y)
	for t in 8:
		g.tick()
	var from_below: Array = lit.call(below)
	var blind_up: bool = not seen.call(top) and from_below[2] == 0 and from_below[1] > 0
	g.test_place(0, top.x, top.y)
	for t in 8:
		g.tick()
	var from_top: Array = lit.call(top)
	var sees_down: bool = seen.call(top) and from_top[2] > 0 and from_top[1] > 0
	_check("tiers", top.x >= 0 and blind_up and sees_down,
		"Dawn's hero on mid ground at (%.0f, %.0f) sees river, mid, high cells %s (not the ledge at (%.0f, %.0f) %.0f units off); from the ledge %s (%.0f from Dawn's nearest structure)" % [
			below.x, below.y, from_below, top.x, top.y, top.distance_to(below), from_top, best])
	# a Watchlight planted on the mid ground sees up onto the ledge with no one there
	var f := SimBridge.fountain(0)
	g.test_place(0, f.x, f.y)
	var bought := g.buy(SimBridge.ward_item())
	g.test_place(0, below.x, below.y)
	var planted := g.plant(below.x, below.y)
	for t in 30:
		g.tick()
	g.test_place(0, f.x, f.y)
	for t in 8:
		g.tick()
	var ward_sees: bool = seen.call(top)
	_check("tiers", bought and planted and ward_sees,
		"a Watchlight bought %s and planted %s at (%.0f, %.0f) sees up onto the ledge with the hero home: %s" % [
			bought, planted, below.x, below.y, ward_sees])
	# the 3D ground: each tier's height beside every cliff, ramps climbing steadily
	var mg := MapGen.new()
	var t0 := Time.get_ticks_msec()
	mg.build(World.TERRAIN_RES, 1024)
	var build_ms := Time.get_ticks_msec() - t0
	var th := MapGen.tier_heights()
	var pts := MapGen.cliff_edge_points(24.0)
	var bad := 0
	var worst := ""
	var counts := [0, 0, 0]
	for k in range(0, pts.size(), 3):
		var tier := int(pts[k + 2])
		var h := mg.height(pts[k], pts[k + 1])
		counts[tier] += 1
		var ok := absf(h - th[tier]) < 0.35 if tier > 0 else (h > th[0] - 0.05 and h < th[0] + 0.62)
		if not ok:
			bad += 1
			if worst == "":
				worst = "tier %d at (%.0f, %.0f) stands %.2f m" % [tier, pts[k], pts[k + 1], h]
	_check("tiers", pts.size() > 300 and bad == 0 and counts[0] > 0 and counts[2] > 0,
		"%d points beside the cliffs (river, mid, high %s) stand at their tier's height %s; %d off %s (MapGen %d ms)" % [
			pts.size() / 3, counts, th, bad, worst, build_ms])
	var ramps := MapGen.ramps()
	var climb_bad := 0
	var detail := ""
	for k in range(0, ramps.size(), 7):
		var rtop := Vector2(ramps[k], ramps[k + 1])
		var foot := Vector2(ramps[k + 2], ramps[k + 3])
		var dir := (rtop - foot).normalized()
		var lo := ramps[k + 5]
		var hi := ramps[k + 6]
		var prev := -INF
		var steady := true
		var hs: Array = []
		for s in 25:
			var p := foot - dir * 30.0 + (rtop + dir * 30.0 - (foot - dir * 30.0)) * (s / 24.0)
			var h := mg.height(p.x, p.y)
			hs.append(h)
			steady = steady and h >= prev - 0.03
			prev = maxf(prev, h)
		var ends := absf(hs[0] - lo) < 0.2 and absf(hs[24] - hi) < 0.2
		if not (steady and ends):
			climb_bad += 1
			if detail == "":
				detail = "ramp %d: %.2f -> %.2f m (tiers %.2f -> %.2f), steady %s" % [k / 7, hs[0], hs[24], lo, hi, steady]
	_check("tiers", ramps.size() == 126 and climb_bad == 0,
		"%d ramps climb steadily from their foot to their top's tier height; %d not %s" % [ramps.size() / 7, climb_bad, detail])
	# P1 #12: front-to-back terrain raycast hits north-facing cliff lips across all zooms
	var w := World.new()
	w.mg = mg
	var rview := SubViewport.new()
	rview.size = Vector2i(1920, 1080)
	root.add_child(rview)
	var rcam := Camera3D.new()
	rview.add_child(rcam)
	rcam.current = true
	rcam.fov = CameraRig.FOV
	var lips: Array[Vector2] = []
	for k in range(0, pts.size(), 3):
		if int(pts[k + 2]) != 2:
			continue
		var lx: float = pts[k]
		var ly: float = pts[k + 1]
		if lx < 400.0 or lx > Defs.SIZE - 400.0 or ly < 400.0 or ly > Defs.SIZE - 400.0:
			continue
		if mg.height(lx, ly) - mg.height(lx, ly - 70.0) > 1.3:
			lips.append(Vector2(lx, ly))
			if lips.size() >= 12:
				break
	var ray_cases := 0
	var ray_bad := 0
	var ray_note := ""
	for z: float in [CameraRig.ZMIN, 1.0, CameraRig.ZMAX]:
		for lip in lips:
			var foc := Vector2(lip.x, lip.y + 340.0)
			rcam.global_transform = CameraRig.view_at(w.at(foc.x, foc.y), z)
			var base_s := rcam.unproject_position(w.at(lip.x, lip.y))
			for dy: float in [-8.0, -3.0, 0.0, 3.0, 8.0]:
				var sc := base_s + Vector2(0.0, dy)
				if sc.x < 10.0 or sc.x > 1910.0 or sc.y < 10.0 or sc.y > 1070.0:
					continue
				var ro := rcam.project_ray_origin(sc)
				var rd := rcam.project_ray_normal(sc)
				var got := w.ray_ground(ro, rd)
				# ultra-fine 0.02 m front-to-back oracle for first surface crossing
				var t0_ref := maxf(0.0, (World.RAY_H_MAX - ro.y) / rd.y)
				var t1_ref := maxf(t0_ref + 0.01, (World.RAY_H_MIN - ro.y) / rd.y)
				var ref_t := t1_ref
				var t_cur := t0_ref
				while t_cur <= t1_ref:
					var rp_ref := ro + rd * t_cur
					if rp_ref.y <= mg.height(rp_ref.x / Defs.S, rp_ref.z / Defs.S):
						ref_t = t_cur
						break
					t_cur += 0.02
				var ref_p := ro + rd * ref_t
				var got_t := (got - ro).dot(rd)
				ray_cases += 1
				if absf(got_t - ref_t) > 0.16 or absf(got.y - ref_p.y) > 0.12:
					ray_bad += 1
					if ray_note == "":
						ray_note = "z=%.2f lip(%.0f,%.0f) dy=%.0f: got t=%.2f y=%.2f vs first-hit t=%.2f y=%.2f" % [
							z, lip.x, lip.y, dy, got_t, got.y, ref_t, ref_p.y]
	_check("tiers", lips.size() >= 6 and ray_cases > 100 and ray_bad == 0,
		"cliff-lip raycast across 3 zooms (%d north-facing lips, %d rays): %d projected past first hit %s" % [
			lips.size(), ray_cases, ray_bad, ray_note])
	rview.free()
	w.free()

# ------------------------------------------------------------------ round 4: escapes

## Round 4, P0-1 and P0-2. The critic's seed-7 retreat: Rylith orders Crystal Nova out
## of range, then steps away with the Wayglass Shard; six seconds without input must see
## no walk back and no Crystal Nova spent. Then the critic's sweep (29 midlane origins x
## 72 aims, 900 out) for the Shard (item_landing; no hero spell blinks to the ground any
## more): no preview past the reach, and a real step lands on the preview.
static func _hero_at(g: SimBridge) -> Vector2:
	var a := g.units()
	return Vector2(a[Defs.U_X], a[Defs.U_Y])

func _escape_match() -> SimBridge:
	var g := SimBridge.new()
	g.new_match(2, false, 7)
	g.test_quiet()
	g.test_ready(2, 4)
	g.test_ready(0, 1)
	g.test_gold(5000)
	g.buy(13)
	return g

func _escapes() -> void:
	var g := _escape_match()
	g.test_place(0, 2200.0, 2600.0)
	g.hold()
	var queued := g.cast(0, 3150.0, 1650.0)
	var stepped := g.use_item(1, 1500.0, 3300.0)
	var landed := _hero_at(g)
	var drift := 0.0
	for t in 180:
		g.tick()
		drift = maxf(drift, _hero_at(g).distance_to(landed))
	var qcd := float((g.hero_state(0)["cd"] as Array)[0])
	_check("escape", queued and stepped and drift < 0.01 and qcd == 0.0,
		"seed 7: Crystal Nova queued %s, Shard step %s to (%.0f, %.0f); 6 s without input: moved %.2f, Q cooldown %.2f" % [
			queued, stepped, landed.x, landed.y, drift, qcd])
	# the Shard sweep (no hero spell blinks to the ground any more): preview never past
	# the reach, and a real step lands on the preview
	var reach := 550.0
	var worst := 0.0
	var over := 0
	var n := 0
	var mismatched := 0
	var tried := 0
	var unsettled := 0
	var lines := []
	g = _escape_match()
	for x in range(1000, 3850, 100):
		var origin := Vector2(x, 4800 - x)
		g.test_place(0, origin.x, origin.y)
		if origin.distance_to(g.item_landing(origin.x, origin.y)) > 0.1:
			continue
		for i in 72:
			var aim := origin + Vector2.RIGHT.rotated(TAU * i / 72.0) * 900.0
			var dest: Vector2 = g.item_landing(aim.x, aim.y)
			var d := origin.distance_to(dest)
			n += 1
			worst = maxf(worst, d - reach)
			if d > reach + 0.01:
				over += 1
			# every sixth aim: really step and compare. Let the hero settle first (an
			# origin on a tower's footprint is shoved off it), then preview from where
			# it stands and step at once.
			if i % 6 == 0:
				g.test_place(0, origin.x, origin.y)
				var rest := _hero_at(g)
				for t in 60:
					g.fast_forward(1)
					var now := _hero_at(g)
					if now == rest:
						break
					rest = now
				g.fast_forward(1)
				if _hero_at(g) != rest:
					unsettled += 1
					continue
				tried += 1
				g.test_cooldowns_clear()
				dest = g.item_landing(aim.x, aim.y)
				var ok := g.use_item(1, aim.x, aim.y)
				var at := _hero_at(g)
				if not ok or at.distance_to(dest) > 0.5:
					mismatched += 1
					if lines.size() < 3:
						lines.append("Shard (%.0f, %.0f)->(%.0f, %.0f): preview (%.0f, %.0f) landed (%.0f, %.0f)" % [
							origin.x, origin.y, aim.x, aim.y, dest.x, dest.y, at.x, at.y])
				g.test_place(0, origin.x, origin.y)
	_check("escape", n > 1600 and over == 0 and mismatched == 0 and tried > 300,
		"the Shard, %d midlane aims 900 out: %d previews past reach (worst %+.3f), %d of %d steps from rest off their preview (%d skipped: hero still shoved) %s" % [
			n, over, worst, mismatched, tried, unsettled, lines])
	# Rylith's E is Frostbite now: it targets a foe, it never moves her
	g = _escape_match()
	g.test_place(0, 2200.0, 2600.0)
	var frost: Dictionary = g.aim_plan(2, 2600.0, 2300.0)
	_check("escape", String(frost["aim"]) == "unit" and SimBridge.spells(2)[2][0] == "Frostbite",
		"Rylith's E is %s, aimed at a %s (no ground blink left in her kit)" % [SimBridge.spells(2)[2][0], frost["aim"]])

# ------------------------------------------------------------------ round 4: danger and damage info

## A Battle with a HUD that runs no frames of its own (the critic's hud_checks set-up).
func _still_battle(hero: int, seed: int) -> Battle:
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(hero, false, seed)
	b.bridge.test_quiet()
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	b.hud = hud
	b.add_child(hud)
	root.add_child(b)
	return b

## Claim the Gloamwell for Dawn with the player (it rises at 2:00 in the north river).
static func _claim_shrine(g: SimBridge) -> void:
	g.fast_forward(30 * 121)
	var sh := g.shrine()
	g.test_place(0, float(sh["x"]), float(sh["y"]))
	g.fast_forward(95)

## Round 4, P1-5. The enemy fountain warning and minimap use the burn radius (250), not
## the 550 healing ring: at 249 the warning names the fountain; at 251 and 450, under
## the Dusk core's lock, it names the core; unlocked, nothing. Tooltips keep the base
## damage and add a "with Favor" row while the Favor lasts; the Gloamwell's world meter
## names the claim, the contest and the reward, and a hidden enemy in the ring reveals
## nothing.
func _danger_info() -> void:
	var b := _still_battle(2, 7)
	var f := SimBridge.fountain(1)
	var u := b.bridge.units()
	var core := -1
	for k in range(10, u.size() / Defs.U_STRIDE):
		if int(u[k * Defs.U_STRIDE + Defs.U_KIND]) == Defs.K_CORE and int(u[k * Defs.U_STRIDE + Defs.U_TEAM]) == 1:
			core = k
	var cp := Vector2(u[core * Defs.U_STRIDE + Defs.U_X], u[core * Defs.U_STRIDE + Defs.U_Y])
	var got := []
	var ok := core >= 0
	for d in [249, 251, 450]:
		for lock in [core, -1]:
			var p := f + f.direction_to(cp) * float(d)
			b.bridge.test_place(0, p.x, p.y)
			b.cur = b.bridge.units()
			b.stats = b.bridge.hero_state(0)
			b.last_lock = lock
			var w: String = b.hud._warning(b.stats)
			var want := "Enemy fountain" if d < 250 else ("Core targeting you" if lock >= 0 else "")
			ok = ok and (w.begins_with(want) if want != "" else w == "")
			got.append("%d%s: '%s'" % [d, " locked" if lock >= 0 else "", w.get_slice("    ", 0)])
	b.last_lock = -1
	var mm_ok := Hud.minimap_fountain_radius(1, 0) == SimBridge.fountain_burn_radius() \
		and Hud.minimap_fountain_radius(0, 0) == SimBridge.fountain_radius()
	_check("danger", ok and mm_ok, "enemy fountain warning (burn %.0f): %s; minimap rings: enemy %.0f, ours %.0f" % [
		SimBridge.fountain_burn_radius(), ", ".join(got), Hud.minimap_fountain_radius(1, 0), Hud.minimap_fountain_radius(0, 0)])
	b.queue_free()
	# Favor: base and boosted numbers side by side
	var g := SimBridge.new()
	g.new_match(2, false, 7)
	g.test_quiet()
	g.test_ready(0, 1)
	var before: Dictionary = Hud.ability_tip(g.ability_numbers(0))
	_claim_shrine(g)
	g.test_ready(0, 1)
	var n: Dictionary = g.ability_numbers(0)
	var tip: Dictionary = Hud.ability_tip(n)
	var rows: Array = tip["rows"]
	var dmg_row := -1
	for k in rows.size():
		if rows[k][0] == "Damage":
			dmg_row = k
	var fav_ok: bool = float(n["favor"]) > 0.0 and dmg_row >= 0 and dmg_row + 1 < rows.size() \
		and String(rows[dmg_row + 1][0]).strip_edges() == "with Favor" \
		and rows[dmg_row][1] == "%d" % roundi(105.0 + 1.1 * float(n["ap"])) \
		and rows[dmg_row + 1][1] == "%d" % roundi((105.0 + 1.1 * float(n["ap"])) * 1.15) \
		and (before["rows"] as Array).size() == rows.size() - 1
	var shown := []
	for r in rows:
		shown.append("%s %s%s" % [String(r[0]).strip_edges(), r[1], (" -> " + r[2]) if r[2] != "" else ""])
	# the drawn tooltip (painted icon, header of mana, cooldown and reach): the aim rows still
	# lead its header, and the Damage row and its Favor row sit in the body, inside the panel
	var vp1 := Vector2(1920, 1080)
	var drawn := Hud.spell_tooltip(n, 0, vp1, 2)
	var texts := []
	for run in drawn.runs:
		texts.append(String(run.text).strip_edges())
	var tip_bad := PackedStringArray()
	_tooltip_bounds(drawn, vp1, "Crystal Nova with Favor", tip_bad)
	var drawn_ok: bool = int(tip["lead"]) == int(before["lead"]) and texts.has("Damage") and texts.has("with Favor") \
		and tip_bad.is_empty()
	_check("danger", fav_ok and drawn_ok, "Crystal Nova with %.0f s of Favor: %s (one more row than without: %d -> %d); drawn: %d aim rows in the header, Damage and with Favor in the body%s" % [
		float(n["favor"]), ", ".join(shown), (before["rows"] as Array).size(), rows.size(), int(tip["lead"]),
		"" if tip_bad.is_empty() else ": " + "; ".join(tip_bad)])
	# the shrine meter: claiming, contested, a hidden enemy, the reward
	g = SimBridge.new()
	g.new_match(2, false, 7)
	g.test_quiet()
	g.fast_forward(30 * 121)
	var sh := g.shrine()
	var at := Vector2(float(sh["x"]), float(sh["y"]))
	g.test_place(0, at.x, at.y)
	g.fast_forward(40)
	var claiming := Overlay.shrine_text(g.shrine())
	var foe := 5
	g.test_place(foe, at.x + 120.0, at.y)
	g.fast_forward(2)
	var contested := Overlay.shrine_text(g.shrine())
	var c_flag := bool(g.shrine()["contested"])
	# the same enemy, out of sight (moved far off): it must not show as a contest
	g.test_place(foe, at.x + 1400.0, at.y + 1400.0)
	g.fast_forward(2)
	var away := g.shrine()
	_check("danger", claiming[0].begins_with("Dawn claiming") and claiming[1] == "Favor: +15% spell damage  •  +20 speed  •  60 s"
			and contested[0].begins_with("Contested") and c_flag and not bool(away["contested"]),
		"Gloamwell meter: '%s' / '%s'; an enemy steps in: '%s' (contested %s); it leaves: contested %s" % [
			claiming[0], claiming[1], contested[0], c_flag, away["contested"]])

## Round 4, P1-6. Landslide's count and Deathmark's leash, as Dawn may know them.
##   pin     the foe's pin strip fills without falling back towards the pin and leaves
##           the moment it pins
##   shield  a shield has a strip of its own, shown at full health
##   leash   our Mortessa's bind shows its ring round her and the step pips on the foe
##   hidden  an enemy Mortessa binding the player: seen, her ring and tether show; hidden,
##           no binder, no ring, and standing in the Gloamwell she is no contest
##   glow    at most three status looks show on one hero, the most urgent first
func _counterplay() -> void:
	var world := _light_world()
	root.add_child(world)
	var layer := UnitLayer.new()
	layer.world = world
	root.add_child(layer)
	var fx := Fx.new()
	root.add_child(fx)
	fx.setup(world, layer)
	var foe := 5
	# Landslide (Tor's R) under a rooted enemy hero
	var b := _still_battle(3, 7)
	var g := b.bridge
	var ov := Overlay.new()
	ov.battle = b
	var at := Vector2(2200, 2600)
	g.test_place(0, at.x, at.y)
	g.test_place(foe, at.x + 250.0, at.y)
	g.test_status(foe, "root", 1e6)
	g.test_ready(3, 1)
	var cast := g.cast(3, at.x + 250.0, at.y)
	var last := 0.0
	var peak := 0.0
	var rose := 0
	var fell := false
	var strip := false
	var pinned := false
	for t in 150:
		g.tick()
		b.cur = g.units()
		b.counter = g.counterplay()
		if int(b.cur[foe * Defs.U_STRIDE + Defs.U_FLAGS]) & Defs.F_STUN != 0:
			pinned = true
			break
		var f := ov.pin_frac(foe)
		strip = strip or ov.hero_strips(foe).has("pin")
		fell = fell or f + 1e-4 < last
		rose += 1 if f > last else 0
		peak = maxf(peak, f)
		last = f
	var after := ov.pin_frac(foe)
	var gone := not ov.hero_strips(foe).has("pin")
	_check("counterplay", cast and pinned and strip and not fell and peak > 0.8 and rose > 20 and after == 0.0 and gone,
		"Landslide: cast %s, pinned %s; strip shown %s, rose %d times to %.2f of %.1f s, fell back %s; after the pin %.2f, strip gone %s" % [
			cast, pinned, strip, rose, peak, SimBridge.pin_time(), fell, after, gone])
	# a shield gets its own strip, at full health too
	g.test_hp(0, b.cur[Defs.U_MHP])
	g.test_status(0, "shield", 120.0)
	b.cur = g.units()
	var full := b.cur[Defs.U_HP] >= b.cur[Defs.U_MHP] - 0.5
	var sh := ov.hero_strips(0)
	_check("counterplay", full and sh.has("shield"), "a 120 shield at full health (%s): strips %s" % [full, sh])
	# our Mortessa binds a foe: ring round her, pips on the foe
	b = _still_battle(4, 7)
	g = b.bridge
	ov.battle = b
	g.test_place(0, at.x, at.y)
	g.test_place(foe, at.x + 200.0, at.y)
	g.test_ready(3, 1)
	var bound := g.cast(3, at.x + 200.0, at.y)
	for t in 30:
		g.tick()
		if g.counterplay()[foe * SimBridge.COUNTER_STRIDE + 1] > 0.0:
			break
	b.cur = g.units()
	b.counter = g.counterplay()
	layer.update(b.cur, b.cur, 1.0, 0.0)
	fx.update(0.0, PackedFloat32Array(), 1.0, b.cur, g, false, b.counter)
	var o := foe * SimBridge.COUNTER_STRIDE
	var ours := [b.counter[o + 1], int(b.counter[o + 2]), int(b.counter[o + 3]), ov.bind_steps(foe), fx.binds_shown()]
	_check("counterplay", bound and ours[0] > 0.0 and ours[1] == 3 and ours[2] == 0 and ours[3] == 3 and ours[4] == 1,
		"our Mortessa binds unit %d: %.1f s left, %d steps, binder %d, pips %d, leash rings %d" % ([foe] + ours))
	# an enemy Mortessa binds the player
	var seed := -1
	var sable := -1
	for sd in range(1, 80):
		var probe := SimBridge.new()
		probe.new_match(0, false, sd)
		for i in range(5, 10):
			if probe.hero_of(i) == 4:
				seed = sd
				sable = i
		if sable >= 0:
			break
	if sable < 0:
		_check("counterplay", false, "no seed in 1-79 deals Dusk a Mortessa")
		ov.free()
		return
	b = _still_battle(0, seed)
	g = b.bridge
	ov.battle = b
	g.test_place(0, at.x, at.y)
	g.test_place(sable, at.x + 200.0, at.y)
	var by_foe := g.test_cast(sable, 3, at.x, at.y)
	for t in 30:
		g.tick()
		if g.counterplay()[1] > 0.0:
			break
	b.cur = g.units()
	b.counter = g.counterplay()
	layer.update(b.cur, b.cur, 1.0, 0.0)
	fx.update(0.0, PackedFloat32Array(), 1.0, b.cur, g, false, b.counter)
	var seen := [b.counter[1], int(b.counter[2]), int(b.counter[3]), b.counter[4], fx.binds_shown()]
	g.test_status(sable, "invis", 3.0)
	b.cur = g.units()
	b.counter = g.counterplay()
	layer.update(b.cur, b.cur, 1.0, 0.0)
	fx.update(0.0, PackedFloat32Array(), 1.0, b.cur, g, false, b.counter)
	var hid_flag := int(b.cur[sable * Defs.U_STRIDE + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0
	var srow := b.counter.slice(sable * SimBridge.COUNTER_STRIDE, (sable + 1) * SimBridge.COUNTER_STRIDE)
	var hid := [b.counter[1], int(b.counter[3]), b.counter[4], fx.binds_shown(), srow[5]]
	_check("counterplay", by_foe and seen[0] > 0.0 and seen[2] == sable and seen[3] > 0.0 and seen[4] == 1
			and hid_flag and hid[0] > 0.0 and hid[1] == -1 and hid[2] == 0.0 and hid[3] == 0 and hid[4] == 0.0,
		"Dusk's Mortessa (unit %d, seed %d) binds the player: seen %.1f s, %d steps, binder %d at %.0f, rings %d; hidden (%s): %.1f s, binder %d at %.0f, rings %d, her row valid %.0f" % ([sable, seed] + seen + [hid_flag] + hid))
	# hidden in the Gloamwell: no contest
	g.fast_forward(30 * 121)
	var shr := g.shrine()
	var c := Vector2(float(shr["x"]), float(shr["y"]))
	g.test_place(0, c.x, c.y)
	g.test_place(sable, c.x + 120.0, c.y)
	g.test_status(sable, "invis", 0.0)
	var vis_contest := bool(g.shrine()["contested"])
	g.test_status(sable, "invis", 3.0)
	var hid_contest := bool(g.shrine()["contested"])
	_check("counterplay", vis_contest and not hid_contest,
		"the Mortessa 120 from the Gloamwell's heart: seen, contested %s; hidden, contested %s" % [vis_contest, hid_contest])
	# glow: a hero stunned, rooted, silenced, shielded and slowed shows three looks
	g.test_status(0, "stun", 2.0)
	g.test_status(0, "root", 2.0)
	g.test_status(0, "silence", 2.0)
	g.test_status(0, "shield", 200.0)
	b.cur = g.units()
	layer.update(b.cur, b.cur, 1.0, 0.0)
	var me := layer.view(0)
	if me:
		me._status_visuals(0.0)
	var looks := me.status_shown() if me else -1
	var top := me != null and me.status.has("stun") and (me.status["stun"] as Node3D).visible \
		and me.status.has("root") and (me.status["root"] as Node3D).visible \
		and not (me.status.has("shield") and (me.status["shield"] as Node3D).visible)
	_check("counterplay", looks == UnitView.STATUS_MAX and top,
		"stunned, rooted, silenced and shielded: %d looks (cap %d), stun and root shown, shield bubble left to its strip: %s" % [
			looks, UnitView.STATUS_MAX, top])
	ov.free()
# ------------------------------------------------------------------ 2015 homage: names, slugs, disables

const OLD_HERO_NAMES := "Veyra|Mordren|Aethra|Grothak|Sable|Pyra|Thorne|Grimjaw|Morwen|Brannoc|Kessa|Haldor|Yselle|Wenna"
const OLD_SPELL_NAMES := ["Vault", "Charge", "Ironquake", "Blink", "Smoke Veil", "Flame Dash", "Leap",
	"Barrow Frost", "Rocket Boots", "Talon Dive", "Skyfall", "Sidestep", "Unbound Edge", "Beckon"]

## The 2015-homage roster.
##   names   display names and titles match the sim, and so do the asset keys
##           (HERO_SLUGS), which players never read; no old hero or spell name is left
##   assets  each hero's splash, spell sheet and voice folder resolve through its slug
##   badges  taunt, stun, root and hex each show their frame pill, their look on the
##           model and their word in the inspect panel
##   casts   a sample of the reworked disables lands on a foe; Phantom Strike refuses
##           empty ground and steps in beside an enemy
func _homage() -> void:
	var names := SimBridge.hero_names()
	var slugs := SimBridge.hero_slugs()
	var titles := SimBridge.hero_titles()
	var old := RegEx.create_from_string("\\b(" + OLD_HERO_NAMES + ")\\b")
	var bad := PackedStringArray()
	for h in Defs.HEROES.size():
		if Defs.HEROES[h] != names[h] or Defs.TITLES[h] != titles[h] or Defs.HERO_SLUGS[h] != slugs[h] or Defs.slug(h) != slugs[h]:
			bad.append("%d: %s/%s, %s/%s, %s/%s" % [h, Defs.HEROES[h], names[h], Defs.TITLES[h], titles[h], Defs.HERO_SLUGS[h], slugs[h]])
		var shown := "%s, %s" % [Defs.HEROES[h], Defs.TITLES[h]]
		for sp in SimBridge.spells(h):
			shown += " | %s: %s" % [sp[0], sp[1]]
			if OLD_SPELL_NAMES.has(String(sp[0])):
				bad.append("%s still has %s" % [Defs.HEROES[h], sp[0]])
		var m := old.search(shown)
		if m:
			bad.append("%s shows '%s'" % [Defs.HEROES[h], m.get_string()])
		# heroes made after the rename carry their own name as their key (Bramgar, Vespera)
		if Defs.HERO_SLUGS[h] != Defs.HEROES[h].to_lower() and RegEx.create_from_string("(?i)\\b" + Defs.HERO_SLUGS[h] + "\\b").search(shown):
			bad.append("%s shows its asset key" % Defs.HEROES[h])
	_check("homage", bad.is_empty() and names.size() == 16 and Defs.HEROES.size() == 16 and Defs.TITLES.size() == 16,
		"%d heroes: names, titles and asset keys match the sim, none shows an old name or its key (%s, %s ... %s, %s) %s" % [
			names.size(), Defs.HEROES[0], Defs.TITLES[0], Defs.HEROES[13], Defs.TITLES[13], bad])
	# assets by slug, never by display name
	var miss := PackedStringArray()
	for h in Defs.HEROES.size():
		var slug := Defs.slug(h)
		var voice := Sfx.DIR + Sfx.voice_clip(h, "spawn1")
		if Art.splash(h) != slug or not ResourceLoader.exists(Art.path(Art.splash(h))):
			miss.append("%s splash" % Defs.HEROES[h])
		if Icons.spell_sheet(h) == null:
			miss.append("%s spell sheet" % Defs.HEROES[h])
		if (Sfx.VOICES[h] != slug and Sfx.VOICES[h] != Sfx.BORROWED_VOICES.get(h, "")) or not (ResourceLoader.exists(voice + ".ogg") or ResourceLoader.exists(voice + ".wav")):
			miss.append("%s voice" % Defs.HEROES[h])
		if Defs.HEROES[h].to_lower() != slug and ResourceLoader.exists(Art.path(Defs.HEROES[h].to_lower())):
			miss.append("%s has a splash under its display name" % Defs.HEROES[h])
	_check("homage", miss.is_empty(), "splash, spell sheet and voice of all %d heroes found by asset key (%s -> %s.jpg, %s) %s" % [
		Defs.HEROES.size(), Defs.HEROES[10], Art.splash(10), Sfx.voice_clip(10, "spawn1"), miss])
	# the disable badges on an enemy hero
	var world := _light_world()
	root.add_child(world)
	var layer := UnitLayer.new()
	layer.world = world
	root.add_child(layer)
	var b := _still_battle(0, 7)
	var g := b.bridge
	var foe := 5
	var at := Vector2(2200, 2600)
	g.test_place(0, at.x, at.y)
	g.test_place(foe, at.x + 250.0, at.y)
	var rows := PackedStringArray()
	var all_good := true
	for want in [["taunt", 5, "Taunted"], ["stun", 0, "Stunned"], ["root", 2, "Rooted"], ["hex", 6, "Hexed"]]:
		for k in ["taunt", "stun", "root", "hex", "silence"]:
			g.test_status(foe, k, 0.0)
		g.test_status(foe, want[0], 3.0)
		b.cur = g.units()
		layer.update(b.cur, b.cur, 1.0, 0.0)
		var o := foe * Defs.U_STRIDE
		var tag := Overlay._tag_of(int(b.cur[o + Defs.U_FLAGS]), int(b.cur[o + Defs.U_CC]))
		var v := layer.view(foe)
		if v:
			v._status_visuals(0.0)
		var look := v != null and v.status.has(want[0]) and (v.status[want[0]] as Node3D).visible
		var u: Dictionary = g.unit_info(foe)
		var word: String = b.hud._unit_state(u, Defs.K_HERO, float(u["hp"]))[0]
		var good: bool = tag == want[1] and look and word.begins_with(want[2])
		all_good = all_good and good
		rows.append("%s: pill %s, look %s, panel '%s'" % [want[0], Overlay.TAGS[tag] if tag >= 0 else "none", look, word])
	_check("homage", all_good and Defs.U_STRIDE == SimBridge.UNIT_STRIDE,
		"badges on an enemy hero (stride %d): %s" % [SimBridge.UNIT_STRIDE, "; ".join(rows)])
	layer.free()
	world.free()
	b.free()
	# sample casts of the reworked disables, each on an enemy hero standing still
	var casts := PackedStringArray()
	var landed := 0
	var trials := [[0, 0, "stun"], [1, 2, "stun"], [2, 2, "root"], [5, 2, "stun"], [7, 2, "taunt"],
		[8, 1, "hex"], [8, 2, "stun"], [10, 0, "stun"], [11, 3, "taunt"]]
	for tr in trials:
		var h: int = tr[0]
		var slot: int = tr[1]
		var gb := SimBridge.new()
		gb.new_match(h, false, 7)
		gb.test_quiet()
		var dist := 150.0 if h == 7 or h == 11 else 350.0
		gb.test_place(0, at.x, at.y)
		gb.test_place(foe, at.x + dist, at.y)
		var cast := gb.test_cast(0, slot, at.x + dist, at.y)
		var seen := -1
		for t in 90:
			gb.tick()
			var cur := gb.units()
			var o := foe * Defs.U_STRIDE
			var fl := int(cur[o + Defs.U_FLAGS])
			var cc := int(cur[o + Defs.U_CC])
			var on := false
			match String(tr[2]):
				"stun": on = fl & Defs.F_STUN != 0
				"root": on = fl & Defs.F_ROOT != 0
				"taunt": on = cc & Defs.CC_TAUNT != 0
				"hex": on = cc & Defs.CC_HEX != 0
			if on:
				seen = t
				break
		if cast and seen >= 0:
			landed += 1
		casts.append("%s %s%s" % [SimBridge.spells(h)[slot][0], tr[2], " after %d ticks" % seen if seen >= 0 else " never (cast %s)" % cast])
	_check("homage", landed == trials.size(), "%d of %d disables land: %s" % [landed, trials.size(), "; ".join(casts)])
	# Phantom Strike: enemy units only, never empty ground
	var gp := SimBridge.new()
	gp.new_match(4, false, 7)
	gp.test_quiet()
	gp.test_place(0, at.x, at.y)
	gp.test_place(foe, at.x + 500.0, at.y)
	var on_ground := gp.test_cast(0, 0, at.x - 400.0, at.y + 400.0)
	for t in 20:
		gp.tick()
	var stayed := _hero_at(gp).distance_to(at) < 5.0
	var struck := gp.test_cast(0, 0, at.x + 500.0, at.y)
	for t in 30:
		gp.tick()
	var beside := _hero_at(gp).distance_to(Vector2(at.x + 500.0, at.y))
	_check("homage", not on_ground and stayed and struck and beside < 150.0,
		"Phantom Strike: on empty ground cast %s (stayed %s); on an enemy cast %s, ends %.0f from it" % [
			on_ground, stayed, struck, beside])

# ------------------------------------------------------------------ art: key art screens

func _art() -> void:
	_freeze()
	# every texture loads at once, at 1280x720, imported lossless (never VRAM-compressed)
	var bad := PackedStringArray()
	for n in Art.names():
		var p := Art.path(n)
		var t: Texture2D = load(p) as Texture2D if ResourceLoader.exists(p) else null
		var cfg := ConfigFile.new()
		var mode := -1
		if cfg.load(p + ".import") == OK:
			mode = int(cfg.get_value("params", "compress/mode", -1))
		if t == null or t.get_size() != Vector2(1280, 720) or mode != 0:
			bad.append("%s (%s, compress mode %d)" % [n, "missing" if t == null else str(t.get_size()), mode])
	_check("art", bad.is_empty(), "%d textures load at 1280x720 with compress mode 0 (lossless): %s" % [
		Art.names().size(), "all of %s" % ", ".join(Art.names()) if bad.is_empty() else ", ".join(bad)])
	# and on ResourceLoader's worker threads, as the menu asks for them
	Art.clear()
	var t0 := Time.get_ticks_msec()
	for n in Art.names():
		Art.request(n)
	var waiting: Array = Array(Art.names())
	while not waiting.is_empty() and Time.get_ticks_msec() - t0 < 15000:
		waiting = waiting.filter(func(n): return Art.peek(n) == null)
		await process_frame
	var sized := Array(Art.names()).filter(func(n): return Art.peek(n) != null and Art.peek(n).get_size() == Vector2(1280, 720))
	_check("art", waiting.is_empty() and sized.size() == Art.names().size(),
		"threaded loads: %d of %d ready at 1280x720 after %d ms (still loading: %s)" % [
			sized.size(), Art.names().size(), Time.get_ticks_msec() - t0, waiting])
	# the menu: 3D off behind the art, the splashes freed when a match starts, back after
	Art.clear()
	var menu := Menu.new()
	root.add_child(menu)
	menu.setup(null, null)
	var splashes := range(Defs.HEROES.size()).map(func(h): return Art.splash(h))
	var held_menu := Array(Art.held())
	var off_3d := root.disable_3d
	menu.activate(false)
	var held_match := Array(Art.held())
	var on_3d := not root.disable_3d
	menu.activate(true)
	var held_back := Array(Art.held())
	var all_in := func(held: Array) -> bool: return splashes.all(func(s): return held.has(s))
	_check("art", all_in.call(held_menu) and off_3d and on_3d and splashes.all(func(s): return not held_match.has(s))
			and all_in.call(held_back) and menu.screen == Menu.Screen.SELECT and held_match.has(Art.MENU),
		"menu: 3D off behind it %s, on for the match %s; splashes held in the menu %s, after a match starts %s (menu art kept %s), back at hero select %s" % [
			off_3d, on_3d, all_in.call(held_menu), splashes.filter(func(s): return held_match.has(s)),
			held_match.has(Art.MENU), all_in.call(held_back)])
	# the loading screen: it waits for the load, holds `hold` seconds, and a key ends the hold
	var ls := LoadingScreen.new()
	root.add_child(ls)
	ls.setup(3, true, 2.0)
	ls.progress = 0.6
	var steps := func(seconds: float) -> void:
		for k in int(seconds * 10.0):
			ls._process(0.1)
	steps.call(1.0)
	var mid_load := ls.finished()
	ls.progress = 1.0
	steps.call(0.6)
	var held := ls.finished()
	steps.call(1.0)
	var after_hold := ls.finished()
	var ls2 := LoadingScreen.new()
	root.add_child(ls2)
	ls2.setup(3, true, 30.0)
	ls2.progress = 1.0
	for k in 15:
		ls2._process(0.1)
	var before_key := ls2.finished()
	var key := InputEventKey.new()
	key.pressed = true
	key.physical_keycode = KEY_SPACE
	ls2._input(key)
	var quick := LoadingScreen.new()
	root.add_child(quick)
	quick.setup(3, true, 0.0)
	quick.progress = 1.0
	_check("art", not mid_load and not held and after_hold and not before_key and ls2.finished() and quick.finished(),
		"loading screen: done mid-load %s, 1.6 s in with a 2 s hold %s, at 2.6 s %s; a 30 s hold %s until a key, then %s; no hold (harness) %s at once" % [
			mid_load, held, after_hold, before_key, ls2.finished(), quick.finished()])
	# 15+ tips, each on one line in the band (23 px, between the TIP label and the margin)
	var long := LoadingScreen.TIPS.filter(func(s): return Ui.width_of(s, 23) > 1920.0 - 240.0 - 64.0)
	_check("art", LoadingScreen.TIPS.size() >= 15 and long.is_empty(),
		"%d loading tips, %d too wide for one line %s" % [LoadingScreen.TIPS.size(), long.size(), long])
	# contrast of every text drawn straight onto the art, against the painting and scrims:
	# at 16:9 (1920x1080, the layout a 720p or a 1080p window shows) and at 1920x1248 (an
	# M2 Air's fullscreen, where the canvas grows taller and the art crops differently)
	var report := []
	var failed := 0
	var drawn := true
	for size: Vector2i in [Vector2i(1920, 1080), Vector2i(1920, 1248)]:
		var view := SubViewport.new()
		view.size = size
		root.add_child(view)
		var m2 := Menu.new()
		view.add_child(m2)
		m2.setup(null, null)
		var l2 := LoadingScreen.new()
		view.add_child(l2)
		l2.setup(3, true, 0.0)
		var vp := Vector2(size)
		await process_frame
		await process_frame
		var screens := [
			["title", Art.MENU, m2.said.duplicate(), Menu.title_scrims(vp), [Vector2(0.2, 0.35), Vector2(0.8, 0.65)], [1.01, 1.03]],
			["loading", Art.LOADING, l2.said.duplicate(), LoadingScreen.scrims(vp), [Vector2(0.5, 0.4)], [1.0, 1.02]]]
		m2.show_select()
		for h in Defs.HEROES.size():
			m2._select(h)
			await process_frame
			await process_frame
			screens.append(["select %s" % Art.splash(h), Art.splash(h), m2.said.duplicate(), Menu.select_scrims(vp),
				[Menu.SPLASH_FOCUS], [1.01, 1.03]])
		var lines := []
		for sc in screens:
			var img := Image.new()
			img.load_jpg_from_buffer(FileAccess.get_file_as_bytes(Art.path(sc[1])))
			var margin := 99.0
			var low := ""
			var below := []
			for box in sc[2]:
				var c := 99.0
				for focus in sc[4]:
					for zoom in sc[5]:
						c = minf(c, _contrast(img, vp, zoom, focus, sc[3], box[0], box[1]))
				var need := 3.0 if int(box[2]) >= 24 else 4.5
				if c < need:
					below.append("\"%s\" %.1f:1" % [String(box[4]).left(24), c])
				if c / need < margin:
					margin = c / need
					low = "%.1f:1 (%d px \"%s\")" % [c, int(box[2]), String(box[4]).left(24)]
			failed += below.size()
			# title: the name, the tagline and the key hint (its buttons sit on panels)
			drawn = drawn and (sc[2] as Array).size() >= 3
			lines.append("%s %d texts, lowest %s%s" % [sc[0], (sc[2] as Array).size(), low,
				"" if below.is_empty() else ", below the floor: " + ", ".join(below)])
		report.append("%dx%d: %s" % [size.x, size.y, "; ".join(lines)])
		m2.activate(false)
		view.queue_free()
		await process_frame
	_check("art", failed == 0 and drawn,
		"text contrast over the art (WCAG floor 4.5:1, 3:1 from 24 px; 90th-percentile background, outlines ignored): %s" % [
			" | ".join(report)])
	for n in [ls, ls2, quick]:
		n.queue_free()
	menu.activate(false)
	menu.queue_free()
	await process_frame
	Art.clear()

## Contrast of `col` text against the art under `box` (screen coordinates in a `vp`
## screen): the painting as `Art.cover` draws it at `zoom` and `focus`, darkened by the
## screen's `scrims`, its 90th-percentile luminance (the bright patches behind the text).
func _contrast(img: Image, vp: Vector2, zoom: float, focus: Vector2, scrims: Array, box: Rect2, col: Color) -> float:
	var src := Art.cover_region(Vector2(img.get_size()), Rect2(Vector2.ZERO, vp), zoom, focus)
	var lums := PackedFloat32Array()
	var step := 3.0
	var y := box.position.y + 1.0
	while y < box.end.y:
		var x := box.position.x + 1.0
		while x < box.end.x:
			var tp := src.position + Vector2(x, y) / vp * src.size
			var c := img.get_pixel(clampi(int(tp.x), 0, img.get_width() - 1), clampi(int(tp.y), 0, img.get_height() - 1))
			for s in scrims:
				var a := Art.band_alpha(x if int(s[0]) == 0 else y, s[1], s[2], s[4], s[5])
				c = c.lerp(Color(s[3], 1.0), a)
			lums.append(c.srgb_to_linear().get_luminance())
			x += step
		y += step
	if lums.is_empty():
		return 99.0
	lums.sort()
	var bg := lums[mini(lums.size() - 1, int(lums.size() * 0.9))]
	var fg := Color(col, 1.0).srgb_to_linear().get_luminance()
	return (maxf(bg, fg) + 0.05) / (minf(bg, fg) + 0.05)

# ------------------------------------------------------------------ the jungle

func _jungle() -> void:
	# names and codes: the sim's tables and the client's constants agree
	var names_ok := SimBridge.neutral_names() == PackedStringArray(Defs.NEUTRAL_NAMES) \
		and SimBridge.neutral_models() == PackedStringArray(Defs.NEUTRAL_MODELS) \
		and SimBridge.boss_name() == Defs.BOSS_NAME and SimBridge.drop_names() == PackedStringArray(Defs.DROP_NAMES)
	_check("jungle", names_ok and Defs.Cue.NEUTRAL_SKILL == 30 and Defs.Cue.PEARL_BREAK == 37,
		"creature, boss and item names match the sim (%s); jungle cues are 30-37 (%d-%d)" % [
			SimBridge.neutral_names(), Defs.Cue.NEUTRAL_SKILL, Defs.Cue.PEARL_BREAK])
	# every creature and the boss resolves to a model: never a grey box
	var missing := []
	var forged := []
	for name in Defs.NEUTRAL_MODELS + [Defs.BOSS_MODEL]:
		var sp := Models.spec(name)
		if sp.is_empty() or not sp.has("scene"):
			missing.append(name)
		elif Models.is_forge(name):
			# (a borrowed body is a forge creep's, so spec "forge" can't tell them apart)
			forged.append(name)
	# Tharvok's forge model: uncapped (4.6 m authored, about 7.4 m drawn, never the lane
	# creeps' 2.3 m), his attack is his bite, his skills have clips of their own
	var bs := Models.spec(Defs.BOSS_MODEL)
	var boss_ok := true
	var boss_note := "borrowed body"
	if Models.is_forge(Defs.BOSS_MODEL):
		var tall := float(bs["height"]) * (bs["scale"] as Vector3).y * Models.CHARACTER_SCALE
		var cl: Dictionary = bs["clips"]
		boss_ok = tall > 6.0 and cl["attack"] == "bite" and cl["shockwave"] == "shockwave" and cl["slam"] == "slam" \
			and cl["roar"] == "roar" and cl["death"] == "death" and float(bs["release"].get("slam", -1.0)) > 0.0
		boss_note = "Tharvok %.1f m, attack %s, cast %s, slam release %.2f s" % [tall, cl["attack"], cl["cast"], float(bs["release"].get("slam", -1.0))]
	_check("jungle", missing.is_empty() and boss_ok,
		"models for every creature and Tharvok; forge %s, the rest borrow a creep body; missing %s; %s" % [forged, missing, boss_note])
	# the opening board: Tharvok in his pit, the jungle dictionary the HUD reads
	var g := SimBridge.new()
	g.new_match(8, false, 7)
	var st := Defs.U_STRIDE
	var j := g.jungle()
	var u := g.units()
	var boss := -1
	for i in u.size() / st:
		if int(u[i * st + Defs.U_KIND]) == Defs.K_BOSS:
			boss = i
	var keys := ["camps", "pit", "boss_up", "boss_seen", "boss_visible", "boss", "drops", "embers", "slain"]
	var have := keys.filter(func(k: String) -> bool: return j.has(k))
	var pit: Vector2 = j.get("pit", Vector2.ZERO)
	var at := Vector2(u[boss * st + Defs.U_X], u[boss * st + Defs.U_Y]) if boss >= 0 else Vector2(-1e4, 0)
	_check("jungle", have.size() == keys.size() and boss >= 0 and int(u[boss * st + Defs.U_TEAM]) == Defs.NEUTRAL
		and at.distance_to(pit) < 60.0 and (j["camps"] as PackedFloat32Array).size() == 50
		and bool(j["boss_up"]) and (j["embers"] as PackedFloat32Array).size() == 10,
		"Tharvok (unit %d, team %d) %.0f from his pit %s; jungle() keys %d of %d, %d camps, boss up %s" % [
			boss, int(u[boss * st + Defs.U_TEAM]) if boss >= 0 else -1, at.distance_to(pit), pit,
			have.size(), keys.size(), (j["camps"] as PackedFloat32Array).size() / 5, j.get("boss_up")])
	# the camps fill at 0:30 with jungle creatures (kind 5, team 2, creature index 0-5)
	var empty_before := 0
	for i in u.size() / st:
		if int(u[i * st + Defs.U_KIND]) == Defs.K_NEUTRAL and u[i * st + Defs.U_HP] > 0.0:
			empty_before += 1
	g.fast_forward(30 * 32)
	u = g.units()
	var wild := 0
	var odd := 0
	var kinds := {}
	for i in u.size() / st:
		var b := i * st
		if int(u[b + Defs.U_KIND]) != Defs.K_NEUTRAL or u[b + Defs.U_HP] <= 0.0:
			continue
		wild += 1
		var n := int(u[b + Defs.U_HERO])
		kinds[n] = true
		if int(u[b + Defs.U_TEAM]) != Defs.NEUTRAL or n < 0 or n > 5:
			odd += 1
	_check("jungle", empty_before == 0 and wild >= 20 and odd == 0 and kinds.size() == 6,
		"no creatures before 0:30 (%d); at 0:32 %d creatures of %d kinds, %d with a wrong team or index" % [empty_before, wild, kinds.size(), odd])
	# inspect panel: creatures and Tharvok are named, with their camp, bounty and skill
	var hud := Hud.new()
	var info_c := {}
	for i in u.size() / st:
		if int(u[i * st + Defs.U_KIND]) == Defs.K_NEUTRAL and int(u[i * st + Defs.U_HERO]) == 3:
			info_c = g.unit_info(i)
			break
	var info_b := g.unit_info(boss)
	var t_c: Array = hud._unit_title(info_c, Defs.K_NEUTRAL, Defs.NEUTRAL, false) if not info_c.is_empty() else ["", ""]
	var t_b: Array = hud._unit_title(info_b, Defs.K_BOSS, Defs.NEUTRAL, false)
	var s_c: Array = hud._unit_state(info_c, Defs.K_NEUTRAL, float(info_c.get("hp", 1.0))) if not info_c.is_empty() else ["", Color()]
	_check("jungle", t_c[0] == "Stone Warden" and String(t_c[1]).begins_with("Large camp") and int(info_c.get("bounty", 0)) > 0
		and t_b[0] == "Tharvok" and String(t_b[1]) == "The Undertide  •  150 g each" and int(info_b.get("bounty_last", 0)) == 150 and String(info_b.get("skill", "")) != "" and String(s_c[0]).begins_with("Slams"),
		"inspect: %s / %s / %s; %s / %s" % [t_c[0], t_c[1], s_c[0], t_b[0], t_b[1]])
	hud.free()
	# a right click near a seen ground item picks it (id), and nothing far from one
	var drops := PackedFloat32Array([7, Defs.DROP_EMBER, 1000, 1000, 200, 9, Defs.DROP_PEARL, 1400, 1400, 250])
	var near := JungleMarks.drop_at(drops, Vector2(1040, 980), 90.0)
	var near2 := JungleMarks.drop_at(drops, Vector2(1390, 1420), 90.0)
	var far := JungleMarks.drop_at(drops, Vector2(1200, 1200), 90.0)
	_check("jungle", near == 7 and near2 == 9 and far == -1, "drop picks: %d, %d, far %d" % [near, near2, far])
	var hs := g.hero_state(0)
	var rel := ["ember", "pearls", "pearl_heal", "pearl_ready"].filter(func(k: String) -> bool: return hs.has(k))
	_check("jungle", rel.size() == 4 and float(hs["ember"]) == 0.0 and int(hs["pearls"]) == 0 and not g.use_pearl(),
		"hero_state() relic keys %s; no Ember or Pearl yet, V refused" % [rel])
	# pools: 12 minutes of a bot match drawn through the real unit layer (camps filling
	# and stacking, pulls, the boss) never builds a view outside its pool
	var world := _light_world()
	root.add_child(world)
	var layer := UnitLayer.new()
	layer.world = world
	root.add_child(layer)
	layer.prewarm()
	var m := SimBridge.new()
	m.new_match(8, false, 7)
	m.set_autopilot(true)
	var prev := m.units()
	var most := 0
	for frame in 1440:
		m.fast_forward(15)
		var cur := m.units()
		layer.update(prev, cur, 1.0, 0.5)
		prev = cur
		var live := 0
		for i in cur.size() / st:
			if int(cur[i * st + Defs.U_KIND]) == Defs.K_NEUTRAL and cur[i * st + Defs.U_HP] > 0.0:
				live += 1
		most = maxi(most, live)
	_check("jungle", layer.unpooled == 0 and most > 0,
		"12 min through the unit layer: %d views built outside the pools (up to %d creatures alive at once)" % [layer.unpooled, most])
	layer.queue_free()
	world.queue_free()


# ------------------------------------------------------------------ Round 6 sim regressions

func _round6() -> void:
	var act := SimBridge.active_items()
	for case in [[9, 3], [43, 9], [6, 0]]:
		var g := SimBridge.new()
		g.new_match(0, false, 7)
		g.test_quiet()
		g.test_place(0, 2400.0, 2400.0)
		g.test_gold(20000)
		g.test_item(0, case[1], 1)
		var goal: int = case[0]
		var set := g.set_goal(goal)
		var waiting: Dictionary = g.hero_state(0)
		var dispatched := g.courier_deliver_result()
		g.fast_forward(30 * 90)
		var done: Dictionary = g.hero_state(0)
		var events := g.take_auto_purchases()
		g.fast_forward(30 * 10)
		var after: Dictionary = g.hero_state(0)
		_check("round6", set and int(waiting.get("quick_waiting", -1)) == goal and dispatched == "queued"
				and int(done["goal"]) == -1 and int(done["owned"][goal]) == 1
				and int(after["owned"][goal]) == 1 and int(after["owned"][case[1]]) == 0 and events.size() <= 8,
			"#01/#02 %s: paid waiting %d, courier %s, completed once, goal %d, auto events %d" % [
				SimBridge.shop()[goal][0], int(waiting.get("quick_waiting", -1)), dispatched, int(done["goal"]), events.size()])

	var full := SimBridge.new()
	full.new_match(0, false, 7)
	full.test_quiet()
	full.test_place(0, 2400.0, 2400.0)
	full.test_gold(20000)
	full.test_item(0, 40, 0)
	for k in [0, 2, 4, 5, 22, 3]:
		full.test_item(0, k, 1)
	full.test_recipe(6, 1)
	var bought_parts: bool = full.buy(15) and full.buy(21)
	var full_dispatch := full.courier_deliver_result()
	full.fast_forward(30 * 90)
	var full_state: Dictionary = full.hero_state(0)
	var occupied := 0
	for k in full_state["slots"]:
		occupied += int(k >= 0)
	_check("round6", bought_parts and full_dispatch == "queued" and int(full_state["items"][6]) == 1 and occupied == 6,
		"#03 three-component delivery into a full bag: dispatch %s, Cleaver %d, slots %d" % [
			full_dispatch, int(full_state["items"][6]), occupied])

	var hidden := SimBridge.new()
	hidden.new_match(0, false, 7)
	hidden.test_quiet()
	var hp := _hero_at(hidden)
	hidden.test_place(5, hp.x + 100.0, hp.y)
	hidden.test_item(5, 36, 2)
	hidden.test_item(5, 31, 1)
	hidden.test_status(5, "invis", 30.0)
	var flask_used := hidden.test_use_item(5, act.find(36), hp.x + 100.0, hp.y)
	var private_fx := hidden.take_spawned()
	hidden.test_status(5, "dusted", 10.0)
	var fang_used := hidden.test_use_item(5, act.find(31), hp.x + 100.0, hp.y)
	var dusted_fx := hidden.take_spawned()
	_check("round6", flask_used and private_fx.is_empty() and fang_used and not dusted_fx.is_empty(),
		"#07 hidden Flask effects %d on a lit cell; dusted Fang effects %d" % [private_fx.size(), dusted_fx.size()])

	var ground := SimBridge.new()
	ground.new_match(0, false, 7)
	ground.test_quiet()
	var ground_at := _hero_at(ground)
	ground.test_place(5, ground_at.x + 200.0, ground_at.y)
	var gu := ground.units()
	var enemy_at := Vector2(gu[5 * Defs.U_STRIDE + Defs.U_X], gu[5 * Defs.U_STRIDE + Defs.U_Y])
	var enemy_id := int(gu[5 * Defs.U_STRIDE + Defs.U_ID])
	var move: Dictionary = ground.ground_order(enemy_at.x, enemy_at.y, false)
	var move_kind := ground.order_kind()
	var amove: Dictionary = ground.ground_order(enemy_at.x, enemy_at.y, true)
	var amove_kind := ground.order_kind()
	var pinned := ground.attack_unit(5, enemy_id) == 0
	_check("round6", bool(move.get("ok", false)) and move_kind == "move" and bool(amove.get("ok", false)) and amove_kind == "attack_move" and pinned and ground.order_kind() == "attack",
		"#08 exact enemy-position ground orders: %s / %s; explicit unit order %s" % [move_kind, amove_kind, ground.order_kind()])

	var cast := SimBridge.new()
	cast.new_match(12, false, 7)
	cast.test_quiet()
	cast.test_ready(0, 1)
	cast.test_place(0, 700.0, 3300.0)
	var walk_plan: Dictionary = cast.aim_plan(0, 1500.0, 2600.0)
	var stand: Vector2 = walk_plan["stand"]
	var first: Vector2 = walk_plan["first"]
	_check("round6", bool(walk_plan["walk"]) and cast.walkable(stand.x, stand.y) and cast.walkable(first.x, first.y)
			and stand.distance_to(Vector2(1500.0, 2600.0)) <= 840.0,
		"#11 walk-to-cast stand %s and first corner %s are reachable within range" % [stand, first])

	var courier := SimBridge.new()
	courier.new_match(0, false, 7)
	courier.test_quiet()
	courier.test_place(0, 2400.0, 2400.0)
	courier.test_gold(10000)
	var sent: bool = courier.buy(3) and courier.courier_deliver_result() == "queued"
	courier.fast_forward(30 * 4)
	var cargo: Dictionary = courier.courier(0)
	var mid_buy := courier.buy(1)
	var second := courier.courier_deliver_result()
	var refetch: Dictionary = courier.courier(0)
	courier.fast_forward(30 * 90)
	var delivered: Dictionary = courier.hero_state(0)
	_check("round6", sent and mid_buy and second == "already_queued" and bool(refetch["refetch"])
			and int(cargo["cargo"][3]) == 1 and int(delivered["items"][3]) == 1 and int(delivered["items"][1]) == 1,
		"#16 cargo count %d, second C %s with refetch %s, both items delivered %s" % [
			int(cargo["cargo"][3]), second, refetch["refetch"], int(refetch["deliveries"]) >= 1])

	var shop := SimBridge.new()
	shop.new_match(0, false, 7)
	shop.test_quiet()
	shop.test_gold(20000)
	shop.test_item(0, 40, 0)
	for k in [3, 1, 2, 4, 5, 15]:
		shop.test_item(0, k, 1)
	var spill: Dictionary = shop.purchase_plan(0)
	var bought_spill := shop.buy(0)
	shop.test_place(0, 2400.0, 2400.0)
	shop.test_item(0, 1, 0)
	shop.test_item(0, 3, 1)
	var pending: Dictionary = shop.purchase_plan(9)
	_check("round6", bool(spill["ok"]) and String(spill["destination"]) == "backpack" and bought_spill
			and bool(pending["ok"]) and bool(pending["pending"]),
		"#17 full-bag purchase destination %s; split Greaves pending %s" % [spill["destination"], pending["pending"]])

	var toggle := SimBridge.new()
	toggle.new_match(0, false, 7)
	toggle.test_quiet()
	toggle.test_gold(20000)
	var bought_toggle: bool = toggle.buy(31) and toggle.buy(7) and toggle.buy(30)
	var fang_on: bool = toggle.test_use_item(0, act.find(31), 0.0, 0.0)
	var on_state: Dictionary = toggle.hero_state(0)
	var on_cues := toggle.take_cues()
	var blood_cue := false
	for b in range(0, on_cues.size(), Defs.C_STRIDE):
		blood_cue = blood_cue or (int(on_cues[b]) == Defs.Cue.BLOOD_MOON and int(on_cues[b + 5]) == 1)
	toggle.fast_forward(40)
	var fang_off: bool = toggle.test_use_item(0, act.find(31), 0.0, 0.0)
	var off_state: Dictionary = toggle.hero_state(0)
	var shell: bool = toggle.test_use_item(0, act.find(7), 0.0, 0.0)
	var mirror: bool = toggle.test_use_item(0, act.find(30), 0.0, 0.0)
	var defensive: Dictionary = toggle.hero_state(0)
	_check("round6", bought_toggle and fang_on and bool(on_state["bloodmoon"]) and fang_off and not bool(off_state["bloodmoon"])
			and shell and mirror and float(defensive["status"]["block_t"]) > 5.0 and float(defensive["status"]["mirror"]) > 3.0
			and blood_cue,
		"#20 Blood Moon on/off %s/%s; Stoneshell %.1f s, Mirror %.1f s" % [
			on_state["bloodmoon"], off_state["bloodmoon"], defensive["status"]["block_t"], defensive["status"]["mirror"]])

	var miss := SimBridge.new()
	miss.new_match(0, false, 7)
	miss.test_quiet()
	miss.test_place(0, 2400.0, 2400.0)
	var mp := _hero_at(miss)
	miss.test_place(5, mp.x + 300.0, mp.y)
	miss.test_item(5, 34, 1)
	miss.test_hp(5, 100000.0)
	miss.test_status(5, "stun", 100.0)
	var mu := miss.units()
	var started := miss.attack_unit(5, int(mu[5 * Defs.U_STRIDE + Defs.U_ID])) == 0
	var miss_cause := -1
	for t in 30 * 30:
		miss.tick()
		var cues := miss.take_cues()
		for b in range(0, cues.size(), Defs.C_STRIDE):
			if int(cues[b]) == Defs.Cue.MISS and int(cues[b + 4]) == 0:
				miss_cause = int(cues[b + 6])
				break
		if miss_cause >= 0:
			break
	_check("round6", miss_cause == 1,
		"#27 in-flight evasion preserved: started %s, order %s, cause %d after %.1f s (1 = Evaded)" % [
			started, miss.order_kind(), miss_cause, miss.time()])

func _wave1() -> void:
	var g := SimBridge.new()
	g.new_match(0, false, 7)
	g.test_quiet()
	var spells: Array = g.spells(0)
	var tower_count := 0
	var units := g.units()
	for b in range(0, units.size(), Defs.U_STRIDE):
		if int(units[b + Defs.U_KIND]) == Defs.K_TOWER:
			tower_count += 1
	_check("wave1", String(spells[0][0]) == "Shackleshot" and String(spells[1][0]) == "Powershot" \
		and String(spells[2][0]) == "Windrun" and tower_count == 18,
		"Windra Q/W/E = %s/%s/%s; %d towers across six lanes" % [spells[0][0], spells[1][0], spells[2][0], tower_count])

	var initial := g.hero_state(0)
	_check("wave1", int(initial["tp_scrolls"]) == 1 and (initial["backpack"] as PackedInt32Array).size() == 3 \
		and (initial["backpack_cd"] as PackedFloat32Array).size() == 6 and (initial["stash_slots"] as PackedInt32Array).size() == 6,
		"dedicated TP x1, three backpack slots, six activation timers and six ordered stash slots")
	g.test_item(0, 0, 1)
	var moved := g.move_item_slot(0, 0, 1, 0)
	g.test_place(0, 2400, 2400)
	moved = g.move_item_slot(1, 0, 0, 0) and moved
	var bag := g.hero_state(0)
	_check("wave1", moved and (bag["backpack_cd"] as PackedFloat32Array)[0] > 5.9,
		"active/backpack move works anywhere; returning to active applies %.2f s cooldown" % (bag["backpack_cd"] as PackedFloat32Array)[0])

	for k in [50, 51, 52]:
		g.test_item(0, k, 1)
	g.tick()
	var status: Dictionary = g.hero_state(0)["status"]
	var tower_status: Dictionary = g.unit_info(13)["status"]
	_check("wave1", float(status["aura_vlad"]) > 0.0 and float(status["aura_cuirass"]) > 0.0 \
		and float(status["aura_cloak"]) > 0.0 and float(tower_status["aura_cuirass"]) > 0.0,
		"three aura items expose hero and allied-tower status bits")

	g.test_item(0, 53, 1)
	var blink := g.active_items().find(53)
	var from := Vector2(2400, 2400)
	g.test_place(0, from.x, from.y)
	var used := g.test_use_item(0, blink, from.x + 1200, from.y)
	var pos := float(g.units()[Defs.U_X])
	g.test_status(0, "blink_lock", 3.0)
	_check("wave1", used and absf(pos - from.x - 1200) < 1.0 and g.item_refusal(blink) == "blink_locked",
		"Blink Dagger steps 1200, then reports blink_locked for 3 s")

	var fortified := g.fortify()
	var fs := g.fortify_state()
	var tower := g.units()
	var cc := int(tower[13 * Defs.U_STRIDE + Defs.U_CC])
	_check("wave1", fortified and float(fs["left"]) > 4.9 and float(fs["cd"]) > 299.0 and (cc & Defs.CC_FORTIFIED) != 0,
		"Fortify: %.2f s left, %.1f s cooldown, U_CC fortified bit %d" % [fs["left"], fs["cd"], cc & Defs.CC_FORTIFIED])
	var labels := g.chat_wheel_names()
	var answered := g.chat_wheel(8, 2400, 2400)
	_check("wave1", labels.size() == 12 and String(labels[6]) == "Split Up & Farm!" \
		and String(labels[11]) == "Need Wards!" and answered >= 0,
		"second chat wheel exposes all 12 labels and Good Job returns %d responders" % answered)

# ------------------------------------------------------------------ wave 2

## Give hero slot `slot` exactly enough XP to reach level `lv` (no further).
func _level_to(g: SimBridge, slot: int, lv: int) -> void:
	for guard in 64:
		var st := g.hero_state(slot)
		if int(st["level"]) >= lv:
			return
		g.grant_xp(slot, float(st["xp_needed"]) - float(st["xp"]) + 0.5)

## Unit `i`'s U_CC word (crowd control and summon flags).
func _cc_of(g: SimBridge, i: int) -> int:
	var u := g.units()
	return int(u[i * Defs.U_STRIDE + Defs.U_CC]) if (i + 1) * Defs.U_STRIDE <= u.size() else 0

func _pos_of(g: SimBridge, i: int) -> Vector2:
	var u := g.units()
	return Vector2(u[i * Defs.U_STRIDE + Defs.U_X], u[i * Defs.U_STRIDE + Defs.U_Y])

func _ticks(g: SimBridge, n: int) -> void:
	for k in n:
		g.tick()

func _wave2() -> void:
	# --- level 30 and the talent tree
	var g := SimBridge.new()
	g.new_match(0, false, 7)
	g.test_quiet()
	var max_level := int(g.call("max_level"))
	_level_to(g, 0, 9)
	var at9 := g.hero_state(0)
	var none_at9 := int(at9["talent_points"]) == 0 and not g.can_pick_talent(0, 0)
	_level_to(g, 0, 10)
	var at10 := g.hero_state(0)
	var can10 := int(at10["talent_points"]) == 1 and g.can_pick_talent(0, 0)
	var picked10 := g.pick_talent(0, 1)
	var after10 := g.hero_state(0)
	var t10 := after10["talents"] as PackedInt32Array
	var twice := g.pick_talent(0, 0)
	_check("wave2", max_level == 30 and none_at9 and can10 and picked10 and not twice and t10.size() == 4 \
			and t10[0] == 2 and int(after10["talent_points"]) == 0,
		"max level %d; no talent before 10 (%s); at 10 one pick (%s), the right side taken (talents %s), no second pick of a tier (%s)" % [
			max_level, none_at9, can10, t10, twice])
	_level_to(g, 0, 25)
	var at25 := g.hero_state(0)
	var pts25 := int(at25["talent_points"])
	var picks := g.pick_talent(1, 0) and g.pick_talent(2, 1) and g.pick_talent(3, 0)
	_level_to(g, 0, 30)
	g.grant_xp(0, 1e7)
	var at30 := g.hero_state(0)
	var t30 := at30["talents"] as PackedInt32Array
	var ranks := at30["ranks"] as PackedInt32Array
	var spent := 0
	for r in ranks:
		spent += r
	var all_open := t30.size() == 4 and t30[0] == 3 and t30[1] == 3 and t30[2] == 3 and t30[3] == 3
	_check("wave2", pts25 == 3 and picks and int(at30["level"]) == 30 and all_open \
			and spent + int(at30["points"]) == 15 and int(at30["bonus_attrs"]) == 21 and int(at30["talent_points"]) == 0,
		"three picks waiting at 25 (%d), taken %s; level %d caps, talents %s (27-30 open the other sides), %d ability points in all, +%d to each attribute" % [
			pts25, picks, at30["level"], t30, spent + int(at30["points"]), at30["bonus_attrs"]])
	var bad := PackedStringArray()
	for h in 16:
		var tree: Array = g.call("talents", h)
		if tree.size() != 4:
			bad.append("%d: %d tiers" % [h, tree.size()])
			continue
		for tier in 4:
			var row: Array = tree[tier]
			if row.size() < 3 or String(row[0]) == "" or String(row[1]) == "" or String(row[0]) == String(row[1]) \
					or int(row[2]) != [10, 15, 20, 25][tier]:
				bad.append("%d tier %d: %s" % [h, tier, row])
	var sample: Array = g.call("talents", 14)
	_check("wave2", bad.is_empty() and SimBridge.playable_heroes() == 16,
		"all 16 heroes have four talent tiers (two distinct labels, levels 10/15/20/25), e.g. Bramgar %s %s" % [
			sample[0] if sample.size() > 0 else "-", bad])

	# --- the roster: cards, hotkeys, models, voices, spells
	var menu := Menu.new()
	root.add_child(menu)
	menu.setup(null, null)
	menu.show_select()
	var key := InputEventKey.new()
	key.pressed = true
	key.physical_keycode = KEY_6
	key.shift_pressed = true
	menu._select_input(key)
	var picked_hero := menu.hero
	var cards := menu._cards.size()
	var splashed := not menu._no_splash.has(14) and not menu._no_splash.has(15)
	menu.activate(false)
	menu.queue_free()
	_check("wave2", cards == 16 and Menu.PITCH.size() == 16 and Defs.ROLES.size() == 16 and Defs.ACCENT.size() == 16 \
			and Defs.SPELL_COLORS.size() == 16 and Defs.SPELL_GLYPHS.size() == 16 and picked_hero == 15 and splashed,
		"16 hero cards (pitches, roles, accents, spell colours and glyphs), Shift + 6 picks %s, Bramgar and Vespera splashes %s" % [
			Defs.HEROES[clampi(picked_hero, 0, 15)], splashed])
	var models_ok := true
	var heights := {}
	for n in ["hero14", "hero15", "summon_bear", "summon_familiar", "summon_treant"]:
		var m := Models.instantiate(n)
		Models.dress(m, n, 0)
		root.add_child(m)
		heights[n] = Portrait._bounds(m).end.y
		models_ok = models_ok and m.get_child_count() > 0
		m.free()
	var skins := 0
	var fam := Models.instantiate("summon_familiar")
	for mi in fam.find_children("*", "MeshInstance3D", true, false):
		if mi.has_meta("gargoyle_skin"):
			skins += 1
	fam.free()
	var naming := Models.summon_name_for("bear") == "summon_bear" and Models.summon_name_for("familiar") == "summon_familiar" \
		and Models.summon_name_for(Defs.CC_CONTROLLABLE | Defs.CC_SUMMON_BEAR, 14) == "summon_bear" \
		and Models.summon_name_for(Defs.CC_CONTROLLABLE | Defs.CC_SUMMON_FAMILIAR, 15) == "summon_familiar" \
		and Models.summon_name_for(0, 6) == "summon_treant" and Models.summon_name_for("", 6) == "summon_treant"
	_check("wave2", models_ok and naming and (skins >= 6 or Models.is_forge("summon_familiar")) and float(heights["summon_bear"]) > float(heights["summon_treant"]) \
			and float(heights["summon_familiar"]) < float(heights["summon_bear"]),
		"models: hero14, hero15, Spirit Bear (%.1f m, treant %.1f m) and stone Familiar (%.1f m, %d stone-skin parts); summon_name_for picks by kind %s" % [
			heights["summon_bear"], heights["summon_treant"], heights["summon_familiar"], skins, naming])
	var voiced := true
	for h in [14, 15]:
		var clip := Sfx.DIR + Sfx.voice_clip(h, "spawn1")
		voiced = voiced and (ResourceLoader.exists(clip + ".ogg") or ResourceLoader.exists(clip + ".wav"))
	var sb: Array = SimBridge.spells(14)
	var sv: Array = SimBridge.spells(15)
	_check("wave2", voiced and Sfx.VOICES[14] == "thorne" and Sfx.VOICES[15] == "morwen" and Sfx.SPELL_SFX.size() == 16 \
			and Sfx.LAUNCH_SFX.size() == 16 and Sfx.IMPACT_SFX.size() == 16 and sb.size() == 4 and sv.size() == 4 \
			and String(sb[0][0]) == "Summon Spirit Bear" and String(sb[3][0]) == "True Form" \
			and String(sv[0][0]) == "Grave Chill" and String(sv[3][0]) == "Summon Familiars",
		"voices %s/%s resolve; Bramgar %s/%s/%s/%s, Vespera %s/%s/%s/%s" % [Sfx.VOICES[14], Sfx.VOICES[15],
			sb[0][0], sb[1][0], sb[2][0], sb[3][0], sv[0][0], sv[1][0], sv[2][0], sv[3][0]])

	# --- Bramgar: the Spirit Bear as a unit the player orders, and True Form
	g = SimBridge.new()
	g.new_match(14, false, 7)
	g.test_quiet()
	_level_to(g, 0, 6)
	g.test_place(0, 2400, 2400)
	var learned := g.learn(0) and g.learn(3)
	g.test_ready(0, 1)
	var cast_q := g.cast(0, 2450, 2400)
	_ticks(g, 20)
	var mine := g.owned_controllables(0)
	var bear := mine[0] if mine.size() > 0 else -1
	var info: Dictionary = g.unit_info(bear) if bear >= 0 else {}
	var bear_cc := _cc_of(g, bear) if bear >= 0 else 0
	var bear_flags := (bear_cc & Defs.CC_CONTROLLABLE) != 0 and (bear_cc & Defs.CC_SUMMON_BEAR) != 0
	var moved := 0.0
	var ordered := false
	var stopped := false
	if bear >= 0:
		var from := _pos_of(g, bear)
		ordered = g.order_unit_ground(bear, from.x + 500, from.y, false)
		_ticks(g, 75)
		moved = _pos_of(g, bear).distance_to(from)
		stopped = g.order_unit_stop(bear)
	_check("wave2", learned and cast_q and mine.size() == 1 and String(info.get("summon_kind", "")) == "bear" \
			and bool(info.get("controllable", false)) and bear_flags and ordered and moved > 200.0 and stopped,
		"Bramgar learns Q and R at 6 (%s), the Spirit Bear rises (%s, %d controllables, kind '%s', U_CC %d) and walks %.0f on its own order, then stops (%s)" % [
			learned, cast_q, mine.size(), info.get("summon_kind", ""), bear_cc, moved, stopped])
	g.test_ready(3, 1)
	var cast_r := g.cast(3, _pos_of(g, 0).x, _pos_of(g, 0).y)
	_ticks(g, 20)
	var form := float(g.hero_state(0)["bear_form"])
	var hero_cc := _cc_of(g, 0)
	_check("wave2", cast_r and form > 0.0 and (hero_cc & Defs.CC_BEAR_FORM) != 0,
		"True Form: %.1f s left, U_CC bear-form bit %d" % [form, hero_cc & Defs.CC_BEAR_FORM])

	# --- Vespera: two Familiars, Stone Form
	g = SimBridge.new()
	g.new_match(15, false, 7)
	g.test_quiet()
	_level_to(g, 0, 6)
	g.test_place(0, 2400, 2400)
	var learned_r := g.learn(3)
	g.test_ready(3, 1)
	var summoned := g.cast(3, 2400, 2400)
	_ticks(g, 20)
	var fams := g.owned_controllables(0)
	var f := fams[0] if fams.size() > 0 else -1
	var fam_info: Dictionary = g.unit_info(f) if f >= 0 else {}
	var stone := g.unit_special(f) if f >= 0 else false
	_ticks(g, 3)
	var stone_cd := float(g.unit_info(f).get("stone_cd", 0.0)) if f >= 0 else 0.0
	var fam_cc := _cc_of(g, f) if f >= 0 else 0
	_check("wave2", learned_r and summoned and fams.size() == 2 and String(fam_info.get("summon_kind", "")) == "familiar" \
			and (fam_cc & Defs.CC_SUMMON_FAMILIAR) != 0 and stone and stone_cd > 0.0,
		"Vespera summons %d Familiars (%s, kind '%s'); Stone Form goes off (%s), %.1f s cooldown" % [
			fams.size(), summoned, fam_info.get("summon_kind", ""), stone, stone_cd])

	# --- two human slots: the *_for orders and the per-team views
	g = SimBridge.new()
	g.new_match(0, false, 7)
	g.set_match_roster(PackedInt32Array([0, 1, 2, 3, 4, 14, 6, 7, 8, 15]), 1 | 32, false, 7)
	g.test_quiet()
	var mask := int(g.human_mask())
	var row5 := int(g.units()[5 * Defs.U_STRIDE + Defs.U_HERO])
	var learned5 := g.learn_for(5, 0)
	var start5 := _pos_of(g, 5)
	var goal5 := start5 + (Vector2(2400, 2400) - start5).normalized() * 600.0
	var order5 = g.ground_order_for(5, goal5.x, goal5.y, false)
	_ticks(g, 60)
	var walked5 := _pos_of(g, 5).distance_to(start5)
	var cast5 := g.cast_for(5, 0, _pos_of(g, 5).x, _pos_of(g, 5).y)
	_ticks(g, 20)
	var bears5 := g.owned_controllables(5).size()
	var other_bear := g.order_unit_stop_for(0, g.owned_controllables(5)[0]) if bears5 > 0 else true
	var dusk := g.units_for_team(1)
	var cues1 = g.cues_for_team(1)
	var cues_ok := typeof(cues1) == TYPE_PACKED_FLOAT32_ARRAY and (cues1 as PackedFloat32Array).size() % Defs.C_STRIDE == 0
	var single := g.units().size() >= 30 * Defs.U_STRIDE and int(g.hero_state(0)["level"]) >= 1 \
		and bool((g.ground_order(2400, 2400, false) as Dictionary).get("ok", false))
	_check("wave2", mask == 33 and row5 == 14 and learned5 and walked5 > 200.0 and cast5 and bears5 == 1 and not other_bear \
			and dusk.size() > 0 and dusk.size() % Defs.U_STRIDE == 0 and cues_ok and single and order5 is Dictionary,
		"roster with humans 0 and 5 (mask %d): slot 5 is %s, learns Q (%s), walks %.0f on ground_order_for, casts its bear (%s, %d), slot 0 can't order it (%s); Dusk's view %d floats, cues_for_team ok %s; single-player calls still work %s" % [
			mask, Defs.HEROES[clampi(row5, 0, 15)], learned5, walked5, cast5, bears5, other_bear, dusk.size(), cues_ok, single])

func _round7() -> void:
	var g := SimBridge.new()
	g.new_match(2, false, 7)
	g.test_quiet()
	g.test_ready(0, 1)
	var from := Vector2(700, 3300)
	g.test_place(0, from.x, from.y)
	var stand_ok := 0
	for k in 96:
		var aim := from + Vector2.RIGHT.rotated(TAU * k / 96.0) * 805.0
		if g.walkable(aim.x, aim.y):
			continue
		var plan := g.aim_plan(0, aim.x, aim.y)
		if not bool(plan.get("walk", false)):
			continue
		var stand: Vector2 = plan["stand"]
		if stand.distance_to(from) > 0.0 and stand.distance_to(aim) <= 800.0:
			stand_ok += 1
	_check("round7", stand_ok > 0,
		"#11 tree-edge aims plan against the original 800-range cast disc: %d forward stand points" % stand_ok)

	var no_space := Hud.watchlight_refusal("no_space", 2, 2)
	var limited := Hud.watchlight_refusal("owned", 2, 2)
	_check("round7", no_space.contains("No room") and not no_space.contains("most you may") and limited.contains("most you may"),
		"#17 Watchlight refusal stays distinct: no-space \"%s\"; carry-limit \"%s\"" % [no_space, limited])

	var model := Models.instantiate(Models.name_for(Defs.K_HERO, 0, 0))
	root.add_child(model)
	Models.dress(model, Models.name_for(Defs.K_HERO, 0, 0), 0)
	Battle.warm_translucent_hero(model, 0)
	var meshes := model.find_children("*", "MeshInstance3D", true, false)
	var outlined := not meshes.is_empty()
	for mi in meshes:
		var mesh := mi as MeshInstance3D
		outlined = outlined and mesh.mesh.has_meta("outline_ready") and mesh.material_overlay != null and mesh.transparency >= 0.59
	_check("round7", outlined,
		"#28 translucent hero warm-up uses runtime outline hulls and material overlays on %d meshes" % meshes.size())
	model.queue_free()

	_macos_fullscreen_safe()

func _macos_fullscreen_safe() -> void:
	var MainScript: Script = load("res://scripts/main.gd")
	var m: Node = MainScript.new()
	m.args = {"smoke": ""}
	var stay_windowed := not bool(m.is_fullscreen())
	m.set_fullscreen(true)
	var headless_still_off := not bool(m.is_fullscreen())
	m.free()
	var restored := true
	var opts := 0
	if OS.get_name() == "macOS":
		var ok: bool = SimBridge.set_macos_fullscreen_chrome(false)
		opts = SimBridge.macos_presentation_options()
		restored = ok and opts == 0
	_check("display", stay_windowed and headless_still_off and restored,
		"headless stays windowed (%s/%s) and macOS presentation chrome restores safely (opts=%d)" % [
			stay_windowed, headless_still_off, opts])

## Settings persistence/rebind/reset, SettingsUi opening in battle, btn_home returning to Title,
## and reusable VFX/animation helpers.
func _settings_and_home() -> void:
	var tmp := "user://probe_settings_test.cfg"
	Settings.reset_defaults(false)
	var def_q := Settings.key_for("skill_0") == KEY_Q and Settings.label_for("skill_0") == "Q"
	var sec_ok := Settings.matches_key("select_other", KEY_SECTION) and Settings.matches_key("select_other", KEY_QUOTELEFT)
	var swapped := Settings.set_key("skill_0", KEY_W, true)
	var swap_ok := swapped == "skill_1" and Settings.key_for("skill_0") == KEY_W and Settings.key_for("skill_1") == KEY_Q
	Settings.quick_cast_skills = true
	Settings.set_pan_speed(1.5)
	Settings.set_master_volume(0.65)
	Settings.set_quality("high")
	var saved_ok := Settings.save_settings(tmp) == OK
	Settings.reset_defaults(false)
	Settings.load_settings(tmp)
	var loaded_ok := Settings.key_for("skill_0") == KEY_W and Settings.key_for("skill_1") == KEY_Q \
		and Settings.get_quick_cast_skills() and is_equal_approx(Settings.get_pan_speed(), 1.5) \
		and is_equal_approx(Settings.get_master_volume(), 0.65) and Settings.get_quality() == "high"
	Settings.reset_defaults(false)
	var reset_ok := Settings.key_for("skill_0") == KEY_Q and not Settings.get_quick_cast_skills() \
		and is_equal_approx(Settings.get_pan_speed(), 1.0) and Settings.get_quality() == "balanced"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(tmp))
	_check("settings", def_q and sec_ok and swap_ok and saved_ok and loaded_ok and reset_ok,
		"defaults=%s select_other_fallback=%s swap=%s save=%s load=%s reset=%s" % [
			def_q, sec_ok, swap_ok, saved_ok, loaded_ok, reset_ok])

	# SettingsUi opening in battle (top-left gear button & pause modal) + btn_home leave("home")
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(0, false, 7)
	b.shop_items = SimBridge.shop()
	b.cur = b.bridge.units()
	b.prev = b.cur
	b.stats = b.bridge.hero_state(0)
	b.courier_state = b.bridge.courier(0)
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	root.add_child(b)
	hud.open_settings(0)
	var opened_in_battle := hud.settings_open() and hud.modal()
	hud.settings_ui.close()
	var closed_clean := not hud.settings_open() and not hud.modal()
	# Simulate pause modal btn_home click emitting leave("home") and returning menu to Title
	var left_modes: Array[String] = []
	b.leave.connect(func(mode: String) -> void: left_modes.append(mode))
	b.set_paused(true)
	var home_rect := Rect2(960.0 + 110.0, 92.0 + 760.0 - 118.0, 230.0, 56.0)
	hud.rects["btn_home"] = home_rect
	_click(hud, home_rect.get_center())
	var home_emitted := left_modes.size() == 1 and left_modes[0] == "home"
	var m := Menu.new()
	root.add_child(m)
	m.setup(null, null)
	m.activate(true)
	if home_emitted:
		m.show_title()
	var back_to_title := m.screen == Menu.Screen.TITLE and Menu.TITLE_KEYS.has("settings")
	root.remove_child(m)
	m.free()
	root.remove_child(b)
	b.free()
	_check("settings_ui_home", opened_in_battle and closed_clean and home_emitted and back_to_title,
		"open=%s close=%s btn_home=%s title=%s" % [opened_in_battle, closed_clean, home_emitted, back_to_title])

	# VFX helpers (aura_rings, fortify_dome, stretched spark texture) + UnitView hit_flash_material
	var aura := Fx.aura_rings([Defs.GOLD, Defs.TEAM[0]])
	Fx.tick_aura(aura, 0.1)
	var dome := Fx.fortify_dome(2.2)
	var vfx_ok := aura.get_child_count() >= 3 and dome.get_child_count() >= 3 \
		and Fx.streak_dot() != null and UnitView.hit_flash_material() != null
	aura.free()
	dome.free()
	Fx._spark_mats.clear()
	Fx._tex_cache.clear()
	Fx._spark_tex = null
	Fx._streak_tex = null
	Fx._res.clear()
	Fx._quads.clear()
	Fx._ramp_tex = null
	UnitView._hit_flash_mat = null
	_check("vfx_helpers", vfx_ok, "aura_rings, fortify_dome, streak_dot, hit_flash_material ready")

## The new keys, sent through Battle._unhandled_input as they arrive: the talent key (O) shows
## the open tier and 1 takes its left talent; Select Other Units (§) hands right click, S and Q
## to Bramgar's Spirit Bear (Q recalls it); F1 gives the orders back to the hero. Set in
## Dawn's base, where nothing strikes the bear (a struck bear can't be recalled for 3 s).
func _wave2_keys() -> void:
	var b := Battle.new()
	b.set_process(false)
	b.set_process_unhandled_input(false)
	b.bridge.new_match(14, false, 7)
	b.bridge.test_quiet()
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.add_child(hud.root)
	b.hud = hud
	b.add_child(hud)
	var world := _light_world()
	var view := SubViewport.new()
	view.size = Vector2i(1920, 1080)
	root.add_child(view)
	var cam := Camera3D.new()
	view.add_child(cam)
	cam.current = true
	var rig := CameraRig.new()
	rig.cam = cam
	rig.world = world
	b.rig = rig
	b.add_child(rig)
	root.add_child(b)
	# a node with _process turns processing back on when it enters the tree
	b.set_process(false)
	b.set_process_unhandled_input(false)
	hud.set_process(false)
	_level_to(b.bridge, 0, 10)
	b.stats = b.bridge.hero_state(0)
	b.cur = b.bridge.units()
	_key(b, Settings.key_for("talents") as Key)
	var armed := b.talent_armed
	_key(b, KEY_1)
	var picked := (b.bridge.hero_state(0)["talents"] as PackedInt32Array)[0] == 1 and not b.talent_armed
	# the bear, then the summons alone under the keys
	b.bridge.test_place(0, 700, 4100)
	b.bridge.learn(0)
	b.bridge.test_ready(0, 1)
	b.bridge.cast(0, 760, 4060)
	_ticks(b.bridge, 20)
	b.cur = b.bridge.units()
	var bear := -1
	var mine := b.bridge.owned_controllables(0)
	if mine.size() > 0:
		bear = mine[0]
	_key(b, Settings.key_for("select_other") as Key)
	var mode_units := b.unit_mode == 1
	var hero_at := _pos_of(b.bridge, 0)
	if bear >= 0:
		b.bridge.order_unit_ground(bear, 1050, 3750, false)
	_ticks(b.bridge, 45)
	_key(b, Settings.key_for("stop") as Key)
	var bear_free := bear >= 0 and not bool(b.bridge.unit_info(bear).get("manual", true))
	var hero_still := _pos_of(b.bridge, 0).distance_to(hero_at) < 5.0
	b.bridge.test_cooldowns_clear()
	var far := _pos_of(b.bridge, bear).distance_to(_pos_of(b.bridge, 0)) if bear >= 0 else 0.0
	_key(b, KEY_Q)
	_ticks(b.bridge, 2)
	var near := _pos_of(b.bridge, bear).distance_to(_pos_of(b.bridge, 0)) if bear >= 0 else 1e9
	_key(b, KEY_F1)
	_key_up(b, KEY_F1)
	var back := b.unit_mode == 0
	_check("wave2", armed and picked and bear >= 0 and mode_units and bear_free and hero_still and far > 300.0 and near < 250.0 and back,
		"talent key arms a pick (%s), 1 takes the left talent (%s); Select Other Units commands the bear (%s): S stops it, not the hero (%s, %s), Q recalls it (%.0f -> %.0f); F1 gives the orders back (%s)" % [
			armed, picked, mode_units, bear_free, hero_still, far, near, back])
	b.queue_free()
	view.queue_free()
	world.queue_free()

# ------------------------------------------------------------------ Wave 4: online play

## Wave 4, online play. The title's Play Online entry and the lobby's pages over a real
## hosting session; every order as a command (Battle.issue offline: exec_command) answers
## and changes the match as the old direct call did, at once; the view seat (a peer
## playing slot 5 reads Dusk's hero as its own); then two Net sessions over ENet on
## localhost, each stepping a bare sim the way Battle._frame does: a different build is
## turned away with both versions named, orders from both peers come back at their ticks,
## every state hash agrees, a dropped client's hero goes to the bots while the host plays
## on, the client rejoins with its token, fast-forwards through the turn log and plays in
## step again, and a forced difference is caught as a desync on both sides.
func _online() -> void:
	_online_menu()
	_online_routing()
	_online_view_seat()
	await _online_loopback()

func _online_menu() -> void:
	var m := Menu.new()
	root.add_child(m)
	m.setup(null, null)
	m.activate(true)
	var pressed := [0]
	m.online.connect(func() -> void: pressed[0] += 1)
	m._title_press("online")
	var label := String(m._title_label("online")[0])
	m.show_online()
	var screen_ok := m.screen == Menu.Screen.ONLINE
	# (activate(false) lets the hero splashes it asked for go, as a match start does)
	m.activate(false)
	root.remove_child(m)
	m.free()
	_check("online", Menu.TITLE_KEYS.has("online") and pressed[0] == 1 and label == "Play Online" and screen_ok,
		"the title lists Play Online (%s, \"%s\"), pressing it asks Main for the lobby (%d), whose backdrop is the dimmed vale (%s)" % [
			Menu.TITLE_KEYS.has("online"), label, pressed[0], screen_ok])

## The old direct order calls a command stands for (SimBridge's view-seat wrappers).
static func _old_order(g: SimBridge, name: String, a: Array) -> Variant:
	match name:
		"learn":
			return g.learn(a[0])
		"buy":
			return g.buy(a[0])
		"move_item":
			return g.move_item_slot(a[0], a[1], a[2], a[3])
		"sell_backpack":
			return g.sell_backpack(a[0])
		"ground":
			return g.ground_order(a[0], a[1], a[2])
		"cast":
			return g.cast(a[0], a[1], a[2])
		"ping":
			return g.ping(a[0], a[1])
		"auto_buy":
			g.set_auto_buy(a[0])
			return null
		"deliver":
			return g.courier_deliver_result()
		"stop":
			g.stop()
			return null
		"hold":
			g.hold()
			return null
	return null

func _online_routing() -> void:
	var old := SimBridge.new()
	var cmd := SimBridge.new()
	for g: SimBridge in [old, cmd]:
		g.new_match(14, false, 7)
		g.test_quiet()
		g.fast_forward(30 * 20)
		g.test_gold(2000)
	# the cheapest basic item the base shop sells (and buys back): bought, dragged to the
	# backpack and sold from there
	var basic := -1
	var shop := SimBridge.shop()
	for k in shop.size():
		var row: Array = shop[k]
		if int(row[3]) == 0 and int(row[6]) & 1 and SimBridge.sellable(k) \
				and (basic < 0 or int(row[2]) < int(shop[basic][2])):
			basic = k
	var trials := [
		["learn", SimBridge.CMD_LEARN, [0]],
		["buy", SimBridge.CMD_BUY, [basic]],
		["move_item", SimBridge.CMD_MOVE_ITEM, [0, 0, 1, 0]],
		["sell_backpack", SimBridge.CMD_SELL_BACKPACK, [basic]],
		["ground", SimBridge.CMD_GROUND, [2600.0, 2200.0, false]],
		["cast", SimBridge.CMD_CAST, [0, 1100.0, 3700.0]],
		["ping", SimBridge.CMD_PING, [1300.0, 3500.0]],
		["auto_buy", SimBridge.CMD_AUTO_BUY, [false]],
		["deliver", SimBridge.CMD_DELIVER, []],
		["hold", SimBridge.CMD_HOLD, []],
		["ground", SimBridge.CMD_GROUND, [3000.0, 1800.0, true]],
		["stop", SimBridge.CMD_STOP, []],
	]
	var bad := PackedStringArray()
	var items := []
	for t: Array in trials:
		if String(t[0]) == "move_item":
			# from the six slots' one holding the item just bought, to the backpack's first
			var held: PackedInt32Array = cmd.hero_state(0).get("slots", PackedInt32Array())
			t[2] = [0, maxi(held.find(basic), 0), 1, 0]
		var want: Variant = _old_order(old, String(t[0]), t[2])
		var got: Variant = cmd.exec_command(0, SimBridge.command_bytes(int(t[1]), t[2]))
		if str(want) != str(got):
			bad.append("%s: old %s, command %s" % [t[0], want, got])
		if String(t[0]) in ["buy", "move_item", "sell_backpack"]:
			items.append(got)
		old.fast_forward(15)
		cmd.fast_forward(15)
	old.fast_forward(300)
	cmd.fast_forward(300)
	var same := old.state_hash() == cmd.state_hash()
	var cast := SimBridge.command_bytes(SimBridge.CMD_CAST, [2, 100.0, 200.0])
	var wire_ok := SimBridge.command_kind(cast) == SimBridge.CMD_CAST \
		and SimBridge.command_bytes(SimBridge.CMD_GROUND, [1.0]).is_empty() \
		and SimBridge.command_bytes(250, []).is_empty() \
		and SimBridge.command_bytes(SimBridge.CMD_CAST, [2, "x", 1.0]).is_empty()
	# the item bought goes to the backpack by drag and is sold from there
	var drag_ok := items == [true, true, true]
	_check("online", bad.is_empty() and same and wire_ok and drag_ok,
		"%d orders as commands answer as the old calls did %s and leave the same match 10 s on (%s); buy, drag to the backpack and sell from it answer %s; a command's kind reads back, short, unknown or mistyped arguments make none (%s)" % [
			trials.size(), " ".join(bad), same, items, wire_ok])
	# Battle.issue offline: the sim answers before issue returns, one batch answer for issue_all
	var b := _still_battle(14, 7)
	Defs.set_me(0)
	var answers := []
	b.issue(SimBridge.CMD_LEARN, [1], func(r: Variant) -> void: answers.append(r))
	var at_once := answers.size() == 1 and typeof(answers[0]) == TYPE_BOOL
	var batch := []
	b.issue_all([[SimBridge.CMD_STOP, []], [SimBridge.CMD_PING, [1200.0, 3600.0]]],
		func(rs: Array) -> void: batch.append(rs))
	var all_ok := batch.size() == 1 and (batch[0] as Array).size() == 2 and batch[0][0] == null \
		and typeof(batch[0][1]) == TYPE_INT
	root.remove_child(b)
	b.free()
	_check("online", at_once and all_ok, "offline every order goes through Battle.issue and its answer comes at once (%s: %s), issue_all answers once with each order's answer (%s: %s)" % [
		at_once, answers, all_ok, batch])

func _online_view_seat() -> void:
	var g := SimBridge.new()
	var lineup := SimBridge.deal_lineup(99, PackedInt32Array([3, -1, -1, -1, -1, 7, -1, -1, -1, -1]))
	g.set_match_roster(lineup, (1 << 0) | (1 << 5), false, 99)
	g.set_view_seat(5)
	Defs.set_me(5)
	var u := g.units()
	var dealt := lineup.size() == 10 and lineup[0] == 3 and lineup[5] == 7
	var seat_ok := g.view_seat() == 5 and g.hero() == 7 and g.hero_of(5) == 7 and g.is_human(0) and g.is_human(5) \
		and not g.is_human(1) and not g.is_human(6)
	var me_ok := Defs.me == 5 and Defs.me_row == 5 * Defs.U_STRIDE and Defs.me_team == 1 \
		and int(u[Defs.me_row + Defs.U_TEAM]) == 1 and int(u[Defs.me_row + Defs.U_HERO]) == 7
	Defs.set_me(0)
	_check("online", dealt and seat_ok and me_ok, "a lineup dealt around the humans' picks (%s: %s); a peer in slot 5 sees through it (%s) and reads Dusk's hero as its own (%s)" % [
		dealt, lineup, seat_ok, me_ok])

## A probe peer: its Net and the bare sim it steps (made when the match starts).
func _net_peer(n: Net, present: bool) -> Dictionary:
	var p := {"net": n, "g": null, "hashes": {}, "present": present, "ended": "", "notices": [], "builds": 0}
	n.persist = false
	var on_start := func(s: Dictionary) -> void:
		var g := SimBridge.new()
		g.set_match_roster(s["lineup"], int(s["mask"]), false, int(s["seed"]))
		var levels: PackedInt32Array = s["difficulty"]
		for team in 2:
			g.set_difficulty(team, levels[team])
		g.set_view_seat(int(s["seat"]))
		p["g"] = g
		p["builds"] = int(p["builds"]) + 1
		n.local_loaded()
	n.match_starting.connect(on_start)
	n.hashed.connect(func(t: int, h: int) -> void: p["hashes"][t] = h)
	n.ended.connect(func(reason: String, _r: bool) -> void: p["ended"] = reason)
	n.notice.connect(func(text: String) -> void: p["notices"].append(text))
	return p

## Step a probe peer the way Battle._frame does: catch up when far behind, else up to
## `most` ticks, each turn applied before its tick.
func _net_step(p: Dictionary, most: int) -> void:
	var n: Net = p["net"]
	var g: SimBridge = p["g"]
	if g == null or n.phase != Net.Phase.PLAYING:
		return
	if n.catching_up:
		n.catch_up(g, 40.0)
		return
	for k in most:
		if g.winner() >= 0 or not n.ready_for(g.ticks() + 1):
			return
		n.apply_turn(g)
		if bool(p["present"]):
			g.tick()
			g.take_cues()
			g.take_spawned()
		else:
			g.fast_forward(1)
		n.ticked(g)

## Run both peers until `done` holds or `secs` pass: false on the timeout.
func _net_run(hp: Dictionary, cp: Dictionary, done: Callable, secs: float, orders := Callable()) -> bool:
	var stop := Time.get_ticks_msec() + int(secs * 1000.0)
	while not bool(done.call()):
		if Time.get_ticks_msec() > stop:
			return false
		_net_step(hp, 3)
		_net_step(cp, 6)
		if orders.is_valid():
			orders.call()
		await process_frame
	return true

static func _agree(a: Dictionary, b: Dictionary, after := 0) -> Vector2i:
	var same := 0
	var differ := 0
	for t: int in a:
		if t > after and b.has(t):
			if int(a[t]) == int(b[t]):
				same += 1
			else:
				differ += 1
	return Vector2i(same, differ)

func _online_loopback() -> void:
	var port := 24713
	var host := Net.new()
	root.add_child(host)
	var hp := _net_peer(host, true)
	var hosted := host.host(port, "Hosty", false) == OK
	# the host's lobby: addresses, both sides, this player's pick and Start
	var lobby := Lobby.new()
	root.add_child(lobby)
	lobby.setup(host, null, Lobby.Page.ROOM)
	var room_ok := lobby._start != null and lobby._sides.size() == 2 and lobby._team_buttons.size() == 2 \
		and lobby._hero_pick != null and lobby._hero_pick.item_count == SimBridge.playable_heroes() \
		and lobby._bots_pick != null and lobby._addresses.get_child_count() > 0
	lobby.show_page(Lobby.Page.JOIN)
	var join_ok := lobby.ip_edit != null and lobby.port_edit != null and lobby.port_edit.text == str(Settings.online_port)
	lobby.show_page(Lobby.Page.CHOICE)
	var choice_ok := lobby.name_edit != null
	root.remove_child(lobby)
	lobby.free()
	var tail := Net.local_addresses()
	var labels_ok := true
	for a: Array in tail:
		labels_ok = labels_ok and a.size() == 2 and String(a[0]).split(".").size() == 4
	var cgnat_ok := Net.unreachable("100.101.7.9") and Net.unreachable("192.168.1.4") and Net.unreachable("10.0.0.2") \
		and not Net.unreachable("36.70.12.4") and not Net.unreachable("100.128.0.1")
	_check("online", hosted and room_ok and join_ok and choice_ok and labels_ok and cgnat_ok,
		"hosting on %d (%s); the room shows addresses, both sides, side, hero, bots and Start (%s); Join asks address and port (%s), the first page the name (%s); %d local addresses labelled (%s); carrier-grade NAT and private addresses read as unreachable (%s)" % [
			port, hosted, room_ok, join_ok, choice_ok, tail.size(), labels_ok, cgnat_ok])

	# a different build is turned away by name
	var raw := ENetMultiplayerPeer.new()
	raw.create_client("127.0.0.1", port)
	var refusal := ""
	var sent := false
	var stop := Time.get_ticks_msec() + 5000
	while refusal == "" and Time.get_ticks_msec() < stop:
		await process_frame
		if raw.get_connection_status() == MultiplayerPeer.CONNECTION_DISCONNECTED:
			break
		raw.poll()
		if not sent and raw.get_connection_status() == MultiplayerPeer.CONNECTION_CONNECTED:
			raw.set_target_peer(1)
			raw.transfer_mode = MultiplayerPeer.TRANSFER_MODE_RELIABLE
			raw.put_packet(var_to_bytes([Net.M_HELLO, Net.PROTOCOL, "0badc0de00000000-w0", "Old", "Windows", ""]))
			sent = true
		while raw.get_available_packet_count() > 0:
			var msg: Variant = bytes_to_var(raw.get_packet())
			if msg is Array and (msg as Array).size() > 1 and int(msg[0]) == Net.M_REFUSE:
				refusal = String(msg[1])
	raw.close()
	var named := refusal.contains("Different versions") and refusal.contains("0badc0de") \
		and refusal.contains(Net.short_build(Net.build_id()))
	_check("online", named, "a client of another build is refused with both versions named: \"%s\"" % refusal)

	# a client joins and picks Dusk; the host starts
	var client := Net.new()
	root.add_child(client)
	var cp := _net_peer(client, false)
	client.join("127.0.0.1", port, "Clienty")
	var is_joined := func() -> bool: return client.phase == Net.Phase.LOBBY and host.players.size() == 2
	var joined: bool = await _net_run(hp, cp, is_joined, 10.0)
	host.pick(0, 2)
	client.pick(1, 6)
	var is_picked := func() -> bool:
		return host.players.has(client.my_peer) and int(host.players[client.my_peer]["team"]) == 1 \
			and int(host.players[client.my_peer]["hero"]) == 6
	var picked: bool = await _net_run(hp, cp, is_picked, 10.0)
	var why := host.start_match() if joined and picked else "no client"
	var is_started := func() -> bool:
		return host.phase == Net.Phase.PLAYING and client.phase == Net.Phase.PLAYING and cp["g"] != null
	var started: bool = await _net_run(hp, cp, is_started, 15.0)
	var seat := client.my_seat
	var hg: SimBridge = hp["g"]
	var setup_ok := started and why == "" and host.my_seat == 0 and seat == 5 and hg != null \
		and hg.is_human(0) and hg.is_human(5) and not hg.is_human(1) and hg.hero_of(5) == 6 and hg.hero_of(0) == 2
	_check("online", setup_ok, "a client joins (%s), takes Dusk with hero 6 (%s), the host starts (%s): seats %d and %d, humans in exactly those slots, everyone's sim built from the same setup (%s)" % [
		joined, picked, why if why != "" else "ok", host.my_seat, seat, setup_ok])
	if not setup_ok:
		host.close()
		client.close()
		root.remove_child(host)
		root.remove_child(client)
		host.free()
		client.free()
		return

	# orders from both peers, in step for 330 ticks
	var got := {"host": [], "client": []}
	var given := [false, false]
	var give := func() -> void:
		var cg: SimBridge = cp["g"]
		if not given[0] and hg.ticks() >= 20:
			given[0] = true
			host.send_order(SimBridge.command_bytes(SimBridge.CMD_LEARN, [0]), func(r: Variant) -> void: got["host"].append(r))
			host.send_order(SimBridge.command_bytes(SimBridge.CMD_GROUND, [2200.0, 2600.0, true]), func(r: Variant) -> void: got["host"].append(r))
		if not given[1] and cg != null and cg.ticks() >= 25:
			given[1] = true
			client.send_order(SimBridge.command_bytes(SimBridge.CMD_LEARN, [0]), func(r: Variant) -> void: got["client"].append(r))
			client.send_order(SimBridge.command_bytes(SimBridge.CMD_GROUND, [2600.0, 2200.0, true]), func(r: Variant) -> void: got["client"].append(r))
			client.send_order(SimBridge.command_bytes(SimBridge.CMD_PING, [2500.0, 2300.0]), func(r: Variant) -> void: got["client"].append(r))
	var is_stepped := func() -> bool:
		var cg: SimBridge = cp["g"]
		return hg.ticks() >= 330 and cg.ticks() >= 330 and host.hash_ticks >= 300
	var stepped: bool = await _net_run(hp, cp, is_stepped, 30.0, give)
	var agree := _agree(hp["hashes"], cp["hashes"])
	var answers_ok := (got["host"] as Array).size() == 2 and typeof(got["host"][0]) == TYPE_BOOL \
		and got["host"][1] is Dictionary and (got["client"] as Array).size() == 3 \
		and typeof(got["client"][0]) == TYPE_BOOL and got["client"][1] is Dictionary and typeof(got["client"][2]) == TYPE_INT
	var checks_before := host.hash_checks
	_check("online", stepped and answers_ok and agree.x >= 10 and agree.y == 0 and host.desync.is_empty() and host.hash_checks >= 10,
		"two peers over ENet stepped to %d / %d ticks (%s): each peer's orders came back with their answers (%s: host %s, client %s); %d checkpoint hashes agree, %d differ; the host matched %d client hashes up to tick %d" % [
			hg.ticks(), (cp["g"] as SimBridge).ticks(), stepped, answers_ok, got["host"], got["client"], agree.x, agree.y,
			host.hash_checks, host.hash_ticks])

	# the client drops: the bots take its hero, the host plays on
	var dropped_peer := client.my_peer
	client.close()
	var leave_at := [-1]
	var is_handed := func() -> bool:
		if leave_at[0] < 0 and not hg.is_human(seat):
			leave_at[0] = hg.ticks()
		return leave_at[0] >= 0 and hg.ticks() >= leave_at[0] + 60
	var handed: bool = await _net_run(hp, cp, is_handed, 15.0)
	var told := ", ".join(PackedStringArray(hp["notices"]))
	_check("online", handed and host.players.has(dropped_peer) and not bool(host.players[dropped_peer]["connected"]) \
		and told.contains("left: a bot plays"),
		"the client drops: from tick %d a bot plays its hero (%s) and the host plays on to %d; the host says \"%s\"" % [
			leave_at[0], handed, hg.ticks(), told])

	# it comes back with its token: the log replays and the seat is the player's again
	var back_from := hg.ticks()
	var rejoined := client.rejoin() == OK
	var is_back := func() -> bool:
		var cg: SimBridge = cp["g"]
		return int(cp["builds"]) == 2 and not client.catching_up and hg.is_human(seat) and cg.is_human(seat) \
			and cg.ticks() >= back_from + 90 and host.hash_ticks >= back_from + 60
	var caught: bool = await _net_run(hp, cp, is_back, 30.0)
	var after := _agree(hp["hashes"], cp["hashes"], back_from)
	_check("online", rejoined and caught and after.x >= 2 and after.y == 0 and host.hash_checks > checks_before + 5 \
		and host.desync.is_empty(),
		"the client rejoins with its token (%s), rebuilds the match, fast-forwards the turn log and takes its seat back (%s); %d checkpoint hashes after the return agree, %d differ; the host's matched hashes went from %d to %d" % [
			rejoined, caught, after.x, after.y, checks_before, host.hash_checks])

	# a difference is caught: both sides stop with a desync
	var cg2: SimBridge = cp["g"]
	if cg2 != null:
		cg2.test_place(5, 1000.0, 1000.0)
	var is_desynced := func() -> bool: return not host.desync.is_empty() and String(cp["ended"]) != ""
	var caught_desync: bool = await _net_run(hp, cp, is_desynced, 15.0)
	_check("online", caught_desync and String(cp["ended"]).begins_with("Out of sync") and String(hp["ended"]).begins_with("Out of sync")
			and String(hp["ended"]).contains("with Clienty") and String(cp["ended"]).contains("with the host"),
		"a forced difference on the client is caught at tick %d (%s): the host says \"%s\", the client \"%s\"" % [
			int(host.desync.get("tick", -1)), caught_desync, hp["ended"], cp["ended"]])
	host.close()
	client.close()
	root.remove_child(host)
	root.remove_child(client)
	host.free()
	client.free()

## Helper: a left press on `from`, the pointer moved to `to` with the button held, and the
## release there, through Hud._input (a move under Hud.DRAG_THRESHOLD px stays a click).
func _drag(hud: Hud, from: Vector2, to: Vector2) -> void:
	var down := InputEventMouseButton.new()
	down.button_index = MOUSE_BUTTON_LEFT
	down.button_mask = MOUSE_BUTTON_MASK_LEFT
	down.pressed = true
	down.position = from
	down.global_position = from
	hud._input(down)
	var mv := InputEventMouseMotion.new()
	mv.button_mask = MOUSE_BUTTON_MASK_LEFT
	mv.position = to
	mv.global_position = to
	hud._input(mv)
	var up := InputEventMouseButton.new()
	up.button_index = MOUSE_BUTTON_LEFT
	up.pressed = false
	up.position = to
	up.global_position = to
	hud._input(up)

## The centre of HUD rect `key` as the last draw laid it out (Vector2.INF when not drawn).
func _drawn(hud: Hud, key: String) -> Vector2:
	return (hud.rects[key] as Rect2).get_center() if hud.rects.has(key) else Vector2.INF

## Wave 3 through the HUD as drawn (a 1920x1080 view; every click lands on a rect the draw
## laid out): items dragged between the inventory, the backpack and the stash, a click that
## moves less than the drag threshold still using the item, the backpack's wake-up and its
## two-click sale, the Lodestar Scroll's own slot, the Blink Dagger aimed by a click (its warp
## rings) and locked by hero damage, the three team auras (carrier rings, status icons),
## Fortify (button, key, cue toast, domes built hidden and shown), the talent tree (its
## button, a click on a talent, the talent key then 1 or Esc), the second chat wheel (U),
## and the unit groups: rings under every commanded unit and the clickable chips.
func _wave3() -> void:
	_freeze()
	# the default keys, whatever this machine's settings file holds (nothing is saved)
	Settings.reset_defaults(false)
	var world := _light_world()
	root.add_child(world)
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
	b.bridge.new_match(14, false, 7)
	b.bridge.test_quiet()
	b.hero = 14
	b.spells = SimBridge.spells(14)
	b.shop_items = SimBridge.shop()
	var tpi := b.bridge.tp_info()
	b.tp_item = int(tpi["item"])
	b.tp_channel = float(tpi["channel"])
	b.world = world
	var units := UnitLayer.new()
	units.world = world
	view.add_child(units)
	b.units = units
	var fx := Fx.new()
	view.add_child(fx)
	fx.setup(world, units)
	b.fx = fx
	var rig := CameraRig.new()
	rig.cam = cam
	rig.world = world
	b.rig = rig
	view.add_child(rig)
	rig.set_process(false)
	var hud := Hud.new()
	hud.set_process(false)
	hud.battle = b
	hud.root = Control.new()
	hud.root.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.root.draw.connect(hud._draw_all)
	hud.add_child(hud.root)
	hud.init_shop(14)
	b.hud = hud
	b.add_child(hud)
	view.add_child(b)
	# no game loop: the probe steps the sim, feeds the input and draws the HUD itself
	b.set_process(false)
	b.set_process_unhandled_input(false)
	hud.set_process(false)

	# --- 1. items at the fountain: drag and drop, the backpack's sale, the Lodestar slot
	var f0 := SimBridge.fountain(0)
	b.bridge.test_place(0, f0.x, f0.y)
	b.bridge.test_gold(5000)
	b.bridge.buy(0)
	b.bridge.buy(1)
	var st := b.bridge.hero_state(0)
	var item_a := int((st["slots"] as PackedInt32Array)[0])
	var item_b := int((st["slots"] as PackedInt32Array)[1])
	await _draw_hud_now(hud, b)
	var drawn := true
	for key in ["inv0", "inv5", "bp0", "bp2", "stash0", "tp_slot", "fortify_btn", "talent_btn"]:
		drawn = drawn and hud.rects.has(key)
	var inv0 := _drawn(hud, "inv0")
	var inv1 := _drawn(hud, "inv1")
	var bp0 := _drawn(hud, "bp0")
	var bp1 := _drawn(hud, "bp1")
	var stash0 := _drawn(hud, "stash0")
	_drag(hud, inv0, bp0)
	st = b.bridge.hero_state(0)
	var to_bp := item_a >= 0 and (st["backpack"] as PackedInt32Array)[0] == item_a and (st["slots"] as PackedInt32Array)[0] == -1
	_drag(hud, bp0, inv0)
	st = b.bridge.hero_state(0)
	var shop_wake := (st["slots"] as PackedInt32Array)[0] == item_a and float((st["backpack_cd"] as PackedFloat32Array)[0]) <= 0.0
	_drag(hud, inv0, stash0)
	st = b.bridge.hero_state(0)
	var to_stash := (st["slots"] as PackedInt32Array)[0] == -1 and (st["stash_slots"] as PackedInt32Array)[0] == item_a
	_drag(hud, stash0, inv0)
	st = b.bridge.hero_state(0)
	var from_stash := (st["slots"] as PackedInt32Array)[0] == item_a
	_drag(hud, inv1, bp1)
	var g0 := int(b.bridge.hero_state(0)["gold"])
	_click(hud, bp1, MOUSE_BUTTON_RIGHT)
	var sale_armed := hud._bp_sell_slot == 1 and (b.bridge.hero_state(0)["backpack"] as PackedInt32Array)[1] == item_b
	_click(hud, bp1, MOUSE_BUTTON_RIGHT)
	st = b.bridge.hero_state(0)
	var bp_sold := (st["backpack"] as PackedInt32Array)[1] == -1 and int(st["gold"]) == g0 + SimBridge.sell_value(item_b)
	var tp_c := _drawn(hud, "tp_slot")
	var tp0 := int(b.bridge.hero_state(0)["tp_scrolls"])
	_click(hud, tp_c, MOUSE_BUTTON_RIGHT)
	var tp1 := int(b.bridge.hero_state(0)["tp_scrolls"])
	b.stats = b.bridge.hero_state(0)
	_click(hud, tp_c, MOUSE_BUTTON_LEFT)
	var tp_armed := b.aim_tp
	b.disarm()
	_check("wave3", drawn and to_bp and shop_wake and to_stash and from_stash and sale_armed and bp_sold and tp1 == tp0 + 1 and tp_armed,
		"slots drawn %s; at the fountain dragged inventory -> backpack %s, back awake at once %s, -> stash %s and back %s; a backpack right click arms the sale %s, the second sells %s; the Lodestar slot's right click buys (%d -> %d), its left click aims %s" % [
			drawn, to_bp, shop_wake, to_stash, from_stash, sale_armed, bp_sold, tp0, tp1, tp_armed])

	# --- away from any shop: the backpack's wake-up, the stash refused, item clicks
	var away := Vector2(2400.0, 2400.0)
	b.bridge.test_place(0, away.x, away.y)
	b.stats = b.bridge.hero_state(0)
	_drag(hud, inv0, bp0)
	_drag(hud, bp0, inv0)
	st = b.bridge.hero_state(0)
	var waking := float((st["backpack_cd"] as PackedFloat32Array)[0])
	var sleeps := (st["slots"] as PackedInt32Array)[0] == item_a and waking > 5.5 and hud._toast.contains("wakes in")
	await _draw_hud_now(hud, b)
	_drag(hud, inv0, stash0)
	var stash_refused := (b.bridge.hero_state(0)["slots"] as PackedInt32Array)[0] == item_a and hud._toast.contains("base shop")
	# a click that moves 3 px is no drag: the Emberveil Cloak's Barrier goes off
	b.bridge.test_item(0, 52, 1)
	b.bridge.test_mana(0, 600.0)
	b.bridge.test_cooldowns_clear()
	await _draw_hud_now(hud, b)
	var cloak_s := (b.stats["slots"] as PackedInt32Array).find(52)
	var cloak_j := SimBridge.active_items().find(52)
	var cloak_at := _drawn(hud, "inv%d" % cloak_s)
	_drag(hud, cloak_at, cloak_at + Vector2(3.0, 2.0))
	st = b.bridge.hero_state(0)
	var cloak_used := cloak_s >= 0 and cloak_j >= 0 and float((st["item_cd"] as PackedFloat32Array)[cloak_j]) > 0.0
	# a click on the Blink Dagger aims it; the minimap click sends the hero, warp rings at both ends
	b.bridge.test_item(0, 53, 1)
	b.bridge.test_cooldowns_clear()
	await _draw_hud_now(hud, b)
	var blink_s := (b.stats["slots"] as PackedInt32Array).find(53)
	var blink_at := _drawn(hud, "inv%d" % blink_s)
	_drag(hud, blink_at, blink_at + Vector2(2.0, -2.0))
	var aimed := blink_s >= 0 and b.aim_item == blink_s
	b.bridge.take_cues()
	var live0 := fx._live.size()
	b.minimap_click(away + Vector2(800.0, 0.0), MOUSE_BUTTON_LEFT)
	var stepped := _pos_of(b.bridge, 0).distance_to(away)
	b._handle_cues(b.bridge.take_cues())
	var warp := fx._live.size() > live0
	# hero damage locks it: the red sweep drawn, a click refused with the reason
	b.bridge.test_status(0, "blink_lock", 3.0)
	b.bridge.test_cooldowns_clear()
	await _draw_hud_now(hud, b)
	var locked := float(b.stats.get("blink_lock", 0.0)) > 2.5 and (int(b.cur[Defs.U_CC]) & Defs.CC_BLINK_LOCK) != 0
	_drag(hud, blink_at, blink_at)
	var lock_refused := b.aim_item < 0 and hud._toast.contains("disabled")
	var aims_known := true
	for slug: String in Battle.AIMED_ITEMS:
		var k := Icons.item_by_slug(slug)
		aims_known = aims_known and k >= 0 and Battle.item_reach(k) == float(Battle.AIMED_ITEMS[slug][0])
	_check("wave3", sleeps and stash_refused and cloak_used and aimed and stepped > 300.0 and warp and locked and lock_refused and aims_known,
		"away from shops: out of the backpack it sleeps %.1f s (%s), the stash refuses (%s); a 3 px click uses the Emberveil Cloak (%s); a click aims the Blink Dagger (%s), the minimap click steps %.0f with warp rings (%s); locked by hero damage %s, a click then refused %s ('%s'); every aimed item known %s" % [
			waking, sleeps, stash_refused, cloak_used, aimed, stepped, warp, locked, lock_refused, hud._toast, aims_known])

	# --- 2. the team auras: rings under the carrier, the four status icons
	for k in [50, 51]:
		b.bridge.test_item(0, k, 1)
	# an enemy hero beside the player carrying a Sovereign Cuirass: its armour shatter
	b.bridge.test_item(5, 51, 1)
	var me := _pos_of(b.bridge, 0)
	b.bridge.test_place(5, me.x + 300.0, me.y)
	b.bridge.tick()
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	units.update(b.cur, b.cur, 1.0, 0.05)
	var hero_v := units.view(0)
	var carry := int(b.cur[Defs.U_CC]) & UnitView.AURA_CARRY_MASK
	var aura_ring := carry == UnitView.AURA_CARRY_MASK and hero_v != null and hero_v._aura_node != null and hero_v._aura_node.visible
	var effects := Hud.effects(b.stats)
	var shown: Array = []
	for key: String in ["aura_vlad", "aura_cuirass", "aura_cuirass_debuff", "aura_cloak"]:
		var row := Icons.status_row(key)
		var art := Icons.item_by_slug(String(row[5]).get_slice(":", 1)) if not row.is_empty() else -1
		if float(effects.get(key, 0.0)) > 0.0 and art >= 0:
			shown.append(key)
	await _draw_hud_now(hud, b)
	_check("wave3", aura_ring and shown.size() == 4,
		"carrying all three auras: carrier bits %d, ground rings shown %s; status icons with item art %s" % [carry, aura_ring, shown])

	# --- 3. Fortify: domes built hidden with the views; J (its default key, nothing else on
	# it) fortifies and then refuses; once recharged the drawn button does the same
	var tower_i := -1
	for i in range(10, b.cur.size() / Defs.U_STRIDE):
		var bt := i * Defs.U_STRIDE
		if int(b.cur[bt + Defs.U_KIND]) == Defs.K_TOWER and int(b.cur[bt + Defs.U_TEAM]) == 0 and b.cur[bt + Defs.U_HP] > 0.0:
			tower_i = i
			break
	for n in 60:
		if tower_i < 0 or units.view(tower_i) != null:
			break
		units.update(b.cur, b.cur, 1.0, 0.05)
	var tv := units.view(tower_i) if tower_i >= 0 else null
	var dome_built := tv != null and tv._fortify_dome != null and not tv._fortify_dome.visible
	var on_j: Array = []
	for action: String in Settings.DEFAULT_KEYS:
		if int(Settings.DEFAULT_KEYS[action]) == KEY_J:
			on_j.append(action)
	var j_bound := on_j == ["fortify"] and Settings.key_for("fortify") == KEY_J and Settings.label_for("fortify") == "J"
	b.fortify_st = b.bridge.fortify_state()
	await _draw_hud_now(hud, b)
	b.bridge.take_cues()
	_key(b, KEY_J)
	var j_fortified := float(b.bridge.fortify_state()["left"]) > 0.0 and float(b.fortify_st.get("left", 0.0)) > 0.0
	b._handle_cues(b.bridge.take_cues())
	var cue_msg := hud._toast
	var cue_toast := cue_msg.contains("Your structures are Fortified")
	var no_banner := true
	for bn: Array in hud._banners:
		no_banner = no_banner and not String(bn[0]).contains("Fortif")
	b.cur = b.bridge.units()
	units.update(b.cur, b.cur, 1.0, 0.05)
	var dome_on := tv != null and tv._fortify_dome != null and tv._fortify_dome.visible
	await _draw_hud_now(hud, b)
	_key(b, KEY_J)
	var j_refused := hud._toast.contains("already Fortified")
	# five minutes on: the domes are gone, Fortify is ready, the drawn button fortifies
	# (each hero home first: idle side by side they would trade blows all that time)
	var f1 := SimBridge.fountain(1)
	b.bridge.test_place(0, f0.x, f0.y)
	b.bridge.test_place(5, f1.x, f1.y)
	b.bridge.fast_forward(30 * 301)
	b.cur = b.bridge.units()
	units.update(b.cur, b.cur, 1.0, 0.05)
	var dome_off := tv != null and tv._fortify_dome != null and not tv._fortify_dome.visible
	b.fortify_st = b.bridge.fortify_state()
	await _draw_hud_now(hud, b)
	_click(hud, _drawn(hud, "fortify_btn"), MOUSE_BUTTON_LEFT)
	var btn_fortified := float(b.bridge.fortify_state()["left"]) > 0.0
	b._handle_cues(b.bridge.take_cues())
	await _draw_hud_now(hud, b)
	_click(hud, _drawn(hud, "fortify_btn"), MOUSE_BUTTON_LEFT)
	var btn_refused := hud._toast.contains("already Fortified")
	_check("wave3", Defs.C_FORTIFY == 51 and dome_built and j_bound and j_fortified and cue_toast and no_banner and dome_on and j_refused \
			and dome_off and btn_fortified and btn_refused,
		"tower dome built hidden %s; J is fortify's key alone, its keycap 'J' (%s, on J by default: %s); J fortifies %s, the cue's toast %s ('%s'), no banner %s, dome shown %s; J again refuses %s; recharged (dome gone %s) the drawn button fortifies %s, again refuses %s ('%s')" % [
			dome_built, j_bound, on_j, j_fortified, cue_toast, cue_msg, no_banner, dome_on, j_refused, dome_off, btn_fortified, btn_refused, hud._toast])

	# --- 4. the talent tree: its button opens it unarmed, a click on a lit talent takes it;
	# the talent key arms 1 / 2 and Esc closes; opened by the button, 1 stays an item key
	_level_to(b.bridge, 0, 10)
	await _draw_hud_now(hud, b)
	_click(hud, _drawn(hud, "talent_btn"), MOUSE_BUTTON_LEFT)
	var opened := b.talent_panel_open() and not b.talent_armed
	await _draw_hud_now(hud, b)
	var opts := hud.rects.has("talent_0_0") and hud.rects.has("talent_0_1") and hud.rects.has("talent_3_1")
	# a toast while the tree is open (the level-up one) sits above it, not over the talents
	var toast_r := hud._message_rect(480.0, 42.0)
	var toast_clear := hud.rects.has("talent_panel") and toast_r.position.y > 0.0 \
		and not toast_r.intersects(hud.rects["talent_panel"] as Rect2)
	_click(hud, _drawn(hud, "talent_0_1"), MOUSE_BUTTON_LEFT)
	st = b.bridge.hero_state(0)
	var click_pick := (st["talents"] as PackedInt32Array)[0] == 2 and int(st["talent_points"]) == 0 and not b.talent_panel_open()
	_level_to(b.bridge, 0, 15)
	b.stats = b.bridge.hero_state(0)
	_key(b, Settings.key_for("talents") as Key)
	var key_armed := b.talent_armed and b.talent_panel_open()
	_key(b, KEY_ESCAPE)
	var esc_closed := not b.talent_panel_open() and (b.bridge.hero_state(0)["talents"] as PackedInt32Array)[1] == 0
	_key(b, Settings.key_for("talents") as Key)
	_key(b, KEY_1)
	st = b.bridge.hero_state(0)
	var key_pick := (st["talents"] as PackedInt32Array)[1] == 1 and not b.talent_panel_open() and not b.talent_armed
	_level_to(b.bridge, 0, 20)
	await _draw_hud_now(hud, b)
	_click(hud, _drawn(hud, "talent_btn"), MOUSE_BUTTON_LEFT)
	_key(b, KEY_1)
	var item_key := (b.bridge.hero_state(0)["talents"] as PackedInt32Array)[2] == 0 and b.talent_panel_open()
	await _draw_hud_now(hud, b)
	_click(hud, _drawn(hud, "talent_2_0"), MOUSE_BUTTON_LEFT)
	var click_pick2 := (b.bridge.hero_state(0)["talents"] as PackedInt32Array)[2] == 1
	b.close_talents()
	_check("wave3", opened and opts and toast_clear and click_pick and key_armed and esc_closed and key_pick and item_key and click_pick2,
		"the drawn button opens the tree unarmed %s with its talents drawn %s and toasts above it %s; a click takes the right level 10 talent and the tree closes %s; the talent key arms %s, Esc closes without a pick %s, then 1 takes the left level 15 talent %s; opened by the button 1 stays an item key %s, a click takes the level 20 talent %s" % [
			opened, opts, toast_clear, click_pick, key_armed, esc_closed, key_pick, item_key, click_pick2])

	# --- 5. the second chat wheel (U): drawn with its header and icons, a sector fired
	_key(b, Settings.key_for("chat_wheel_2") as Key)
	var u_open := b.chat_wheel_open and b.chat_wheel_offset == 6
	await _draw_hud_now(hud, b)
	var wheel_drawn := hud.rects.has("chat_wheel")
	var mv_w := InputEventMouseMotion.new()
	mv_w.position = Hud.wheel_sector_center(b.chat_wheel_center, 5)
	mv_w.global_position = mv_w.position
	hud._input(mv_w)
	await _draw_hud_now(hud, b)
	var hot := b.chat_wheel_sector
	_key_up(b, Settings.key_for("chat_wheel_2") as Key)
	b._handle_cues(b.bridge.take_cues())
	var msgs := b.bridge.chat_messages()
	var u_fired := not b.chat_wheel_open and not msgs.is_empty() and int(msgs[msgs.size() - 1][2]) == 11 \
		and String(msgs[msgs.size() - 1][3]).contains("Need Wards!")
	_check("wave3", u_open and wheel_drawn and hot == 5 and u_fired,
		"U opens the second wheel (offset 6) %s, drawn %s with sector %d hot; the release sends Need Wards! %s" % [u_open, wheel_drawn, hot, u_fired])

	# --- 6. the unit groups: a ring under every unit the player commands, the chips
	b.bridge.learn(0)
	b.bridge.test_ready(0, 1)
	var hp := _pos_of(b.bridge, 0)
	b.bridge.cast(0, hp.x + 60.0, hp.y)
	_ticks(b.bridge, 20)
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	var mine := b.bridge.owned_controllables(0)
	var bear := mine[0] if not mine.is_empty() else -1
	units.unit_mode = 0
	units.update(b.cur, b.cur, 1.0, 0.05)
	var bv := units.view(bear) if bear >= 0 else null
	var ring0 := hero_v != null and hero_v.select_ring != null and hero_v.select_ring.visible \
		and (bv == null or bv.select_ring == null or not bv.select_ring.visible)
	_key(b, Settings.key_for("select_other") as Key)
	units.unit_mode = b.unit_mode
	units.update(b.cur, b.cur, 1.0, 0.05)
	var ring1 := b.unit_mode == 1 and hero_v != null and not hero_v.select_ring.visible \
		and bv != null and bv.select_ring != null and bv.select_ring.visible
	rig.jump(Vector2(500.0, 500.0), false)
	_key(b, Settings.key_for("select_other") as Key)
	var bear_at := _pos_of(b.bridge, bear) if bear >= 0 else Vector2.ZERO
	var centred := b.unit_mode == 1 and rig.focus.distance_to(CameraRig.follow_point(bear_at, rig.zoom)) < 50.0
	_key(b, Settings.key_for("select_all") as Key)
	units.unit_mode = b.unit_mode
	units.update(b.cur, b.cur, 1.0, 0.05)
	var ring2 := b.unit_mode == 2 and hero_v != null and hero_v.select_ring.visible and bv != null and bv.select_ring.visible
	await _draw_hud_now(hud, b)
	var chips := hud.rects.has("group_hero") and hud.rects.has("group_summons") and hud.rects.has("group_all")
	_click(hud, _drawn(hud, "group_hero"), MOUSE_BUTTON_LEFT)
	var chip_h := b.unit_mode == 0
	_click(hud, _drawn(hud, "group_summons"), MOUSE_BUTTON_LEFT)
	var chip_s := b.unit_mode == 1
	_click(hud, _drawn(hud, "group_all"), MOUSE_BUTTON_LEFT)
	var chip_a := b.unit_mode == 2
	_check("wave3", bear >= 0 and ring0 and ring1 and centred and ring2 and chips and chip_h and chip_s and chip_a,
		"rings: hero alone %s, § the bear alone %s, § again centres on it %s, F2 both %s; chips drawn %s, clicks hero %s, units %s, all %s" % [
			ring0, ring1, centred, ring2, chips, chip_h, chip_s, chip_a])

	# --- 7. a full bag: a buy lands in the backpack, carried but inactive, and the shop's
	# purchase line and the buy's toast say so; so does a quick-buy goal formed there, bought
	# by hand or by auto-buy
	var home := SimBridge.fountain(0)
	b.bridge.test_place(0, home.x, home.y)
	b.bridge.test_gold(20000)
	b.bridge.set_goal(-1)
	for k in b.shop_items.size():
		b.bridge.test_item(0, k, 0)
	for k in (b.bridge.hero_state(0)["backpack"] as PackedInt32Array):
		if k >= 0:
			b.bridge.sell_backpack(k)
	# six finished items (no boots, none stacking) fill slots 1-6
	var fillers: Array = []
	for k in b.shop_items.size():
		var it: Array = b.shop_items[k]
		if fillers.size() < 6 and int(it[3]) == 1 and not bool(it[8]) and not bool(it[9]) and Hud.builds_into(k).is_empty():
			fillers.append(k)
	for k in fillers:
		b.bridge.test_item(0, k, 1)
	var greaves := -1
	for k in b.shop_items.size():
		if String(b.shop_items[k][0]) == "Galeborne Greaves":
			greaves = k
	var first := int((b.shop_items[greaves][4] as PackedInt32Array)[0])
	b.stats = b.bridge.hero_state(0)
	var bag_full := fillers.size() == 6 and not (b.stats["slots"] as PackedInt32Array).has(-1)
	var plan_dest := String(b.bridge.purchase_plan(first)["destination"])
	if not b.shop_open:
		b.toggle_shop()
	hud.pick_item(first)
	await _draw_hud_now(hud, b)
	var line := hud._shop_status
	var line_ok := line.begins_with("Lands in your backpack") and line.contains("inactive")
	# (it fits the details pane even after "Owned × 2")
	var fits := Ui.width_of("Owned × 2    •    " + line, 14) <= Hud.details_rect(Vector2(1920, 1080)).size.x - 28.0
	b.buy(first)
	st = b.bridge.hero_state(0)
	var packed := (st["backpack"] as PackedInt32Array).has(first) and (st["items"] as PackedInt32Array)[first] == 0
	var toast1 := hud._toast
	var said1 := toast1 == "%s    •    %s" % [b.shop_items[first][0], Battle.IN_BACKPACK]
	# the goal bought by hand (auto-buy off: setting a goal would buy it at once)
	b.bridge.set_auto_buy(false)
	b.bridge.set_goal(greaves)
	b.stats = b.bridge.hero_state(0)
	var forms := int(b.stats["quick_forms"]) == greaves
	b.quick_buy()
	st = b.bridge.hero_state(0)
	var pack: PackedInt32Array = st["backpack"]
	var formed_packed := pack.has(greaves) and not pack.has(first) and (st["items"] as PackedInt32Array)[greaves] == 0
	var toast2 := hud._toast
	var said2 := toast2 == "%s    •    %s" % [b.shop_items[greaves][0], Battle.IN_BACKPACK]
	# the same goal bought by auto-buy (on by default) the moment it is set
	b.bridge.sell_backpack(greaves)
	b.buy(first)
	b._auto_toasts.clear()
	b._drain_auto_purchases()
	b.bridge.set_auto_buy(true)
	b.bridge.set_goal(greaves)
	b.stats = b.bridge.hero_state(0)
	hud._toast_t = 0.0
	b._drain_auto_purchases()
	var toast3 := hud._toast
	var said3 := toast3 == "Auto-buy: %s    •    %s" % [b.shop_items[greaves][0], Battle.IN_BACKPACK] \
		and (b.stats["backpack"] as PackedInt32Array).has(greaves)
	if b.shop_open:
		b.toggle_shop()
	_check("wave3", bag_full and plan_dest == "backpack" and line_ok and fits and packed and said1 and forms and formed_packed and said2 and said3,
		"a full bag (%s): the %s's plan says backpack (%s), the shop's line '%s' (%s, fits %s); bought, it is in the backpack %s, toast '%s' (%s); the quick-buy goal forms %s in the backpack %s, toast '%s' (%s); by auto-buy '%s' (%s)" % [
			bag_full, b.shop_items[first][0], plan_dest, line, line_ok, fits, packed, toast1, said1, forms, formed_packed, toast2, said2, toast3, said3])

	# --- 8. D: Vespera's Familiars drop into Stone Form at once, whoever is commanded; without
	# any Familiar the key is Hold's; the HUD button does the same
	b.bridge.new_match(15, false, 7)
	b.bridge.test_quiet()
	b.hero = 15
	b.unit_mode = 0
	b.selected = -1
	_level_to(b.bridge, 0, 6)
	b.bridge.test_place(0, 2400, 2400)
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	hud._toast = ""
	_key(b, Settings.key_for("stone_form") as Key)
	var free_hold := Settings.key_for("stone_form") == KEY_D and Settings.key_for("hold") == KEY_D \
		and not b.has_familiars() and not hud._toast.contains("Stone Form")
	b.bridge.learn(3)
	b.bridge.test_ready(3, 1)
	b.bridge.cast(3, 2400, 2400)
	_ticks(b.bridge, 20)
	b.cur = b.bridge.units()
	b.stats = b.bridge.hero_state(0)
	var fams := b.familiars()
	_key(b, Settings.key_for("stone_form") as Key)
	_ticks(b.bridge, 2)
	b.cur = b.bridge.units()
	var all_stone := fams.size() == 2
	for u in fams:
		all_stone = all_stone and _cc_of(b.bridge, u) & Defs.CC_STONE_FORM != 0
	b.stone_cd = b.stone_form_cd()
	hud._toast = ""
	await _draw_hud_now(hud, b)
	var btn := hud.rects.has("stone_form_btn")
	_click(hud, _drawn(hud, "stone_form_btn"), MOUSE_BUTTON_LEFT)
	var told := hud._toast.begins_with("Stone Form ready in")
	_check("stone", free_hold and all_stone and b.unit_mode == 0 and b.stone_cd > 10.0 and btn and told,
		"D holds without Familiars %s; with %d aloft it turns both to stone %s while the hero stays commanded; %.1f s cooldown, button %s, again: '%s'" % [
			free_hold, fams.size(), all_stone, b.stone_cd, btn, hud._toast])

	view.queue_free()
	world.queue_free()
	await process_frame
	Fx._spark_mats.clear()
	Fx._tex_cache.clear()
	Fx._spark_tex = null
	Fx._streak_tex = null
	Fx._res.clear()
	Fx._quads.clear()
	Fx._ramp_tex = null
	UnitView._hit_flash_mat = null
	UnitView._ring_tex = null
	UnitView._hero_ring_tex = null
	UnitView._hero_glow_tex = null
	UnitView._sel_tex = null
	UnitView._hover_tex = null
	UnitView._outline_mats.clear()
