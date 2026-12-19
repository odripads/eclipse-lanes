class_name Hud
extends CanvasLayer
## In-match interface, drawn immediate-mode at the 1920x1080 base canvas (wider/taller
## windows extend it): bottom console with a live 3D portrait, HP/MP/XP, four abilities
## with cooldown sweeps, rank pips and learn badges, six item slots and gold; minimap;
## top bar with score and clock; kill feed, announcer banners, toasts, danger warnings,
## death recap, shop, scoreboard (Tab), pause and victory/defeat screens.

const SLOT_NAMES := ["Q", "W", "E", "R"]
## The protection rules as the sim runs them (Game::invulnerable in src/sim.rs): each
## tower is protected by the previous tier in its lane; the core opens once any lane's T3 falls.
const TOWER_RULE := "Destroy the previous tower in this lane first"
const CORE_RULE := "Destroy the base tower of any one lane first"

var battle: Battle
var root: Control
var portrait: Portrait
var minimap_tex: Texture2D
var rects := {}
## Blocking overlays drawn this frame over other panels (death recap, scoreboard), in
## draw order: [name, rect]. A click inside one goes to it and nothing underneath.
var _blockers: Array = []
var _tooltip: Tooltip
var _toast := ""
var _toast_t := 0.0
var _banners: Array = []      # [title, subtitle, team, age]
var _pings: Array = []        # [sim pos, age, colour]
var _alert := ""
var _alert_t := 0.0
var _alert_c: Color = Defs.TEAM[1]
## Allied bot response pill shown above ping/chat alerts (never overwrites `_alert`).
var _rally_ack := ""
var _rally_ack_t := 0.0
var _rally_ack_n := 0
var _rally_retreat := false
## Team-only radial chat-wheel log: [sim_time, text, call_idx].
var _chat_feed: Array = []
var _flash := [0.0, 0.0, 0.0, 0.0]
var _shop := false
var _pause := false
var _end := 0                 # 0 playing, 1 victory, 2 defeat
var _end_t := 0.0
var _recap: Array = []
var _drag_map := false
## Moving items by drag and drop (SimBridge.move_item_slot) between the inventory (zone 0,
## slots inv0-5), the backpack (zone 1, bp0-2) and the stash (zone 2, stash0-5; at the
## base shop only). A left press on an item starts a candidate (_drag_from_zone >= 0); it
## turns into a drag once the pointer moves DRAG_THRESHOLD px, else the release is a plain
## click (use the item, pick it in the shop, or send the courier for the stash).
const DRAG_THRESHOLD := 6.0
const BACKPACK_HINT := "Backpack    •    Inactive: no bonuses or use    •    Drag into slots 1-6 to wake it (6 s, instant at a shop)"
var _drag_from_zone := -1
var _drag_from_idx := -1
var _drag_item := -1
var _drag_start := Vector2.ZERO
var _drag_pos := Vector2.ZERO
var _drag_active := false
## Backpack slot a right click armed for selling at a shop (-1 none), its item, and the
## seconds left to confirm with a second right click (as for the inventory).
var _bp_sell_slot := -1
var _bp_sell_item := -1
var _bp_sell_t := 0.0
## Shop item the last single left click picked (-1 none): the details pane shows it;
## a right-click or a double-click on an item buys, Tab + left click makes it the
## quick-buy goal.
var _shop_pick := -1
## The picked item's purchase line as last drawn (where a buy lands, or why it can't).
var _shop_status := ""
## The shop's open tab: 0 Basics, 1 Upgrades, 2 Consumables.
var _shop_tab := 0
## Stash slot a right click armed for selling at the base shop (-1 none), its item,
## and the seconds left to confirm.
var _stash_slot := -1
var _stash_item := -1
var _stash_t := 0.0
## The hero's suggested items (SimBridge.builds), how many of them are early ones, and
## stash slots per hero: fixed for the match, fetched once.
var _build := PackedInt32Array()
var _early := 3
var _stash_n := 6
## SimBridge.shop_sites(): [site (1 side, 2 hidden), x, y] per shop away from the bases.
var _sites := PackedFloat32Array()
## Inventory slot a right click armed for selling (-1 none), the item in it, and the
## seconds left to confirm with a second right click on it.
var _sell_slot := -1
var _sell_item := -1
var _sell_t := 0.0
## Loading: draw the glyphs of the HUD's rarer font sizes once (see warm_text).
var _warm := false
var _feed: Array = []     # the kill feed, fetched again only when its stamp changes
var _feed_stamp := -1
var _mm_creeps := PackedInt32Array()   # minimap: creeps and heroes to draw this frame
var _mm_heroes := PackedInt32Array()
var _t := 0.0
var _vp := Vector2(1920, 1080)
## Button feedback, each 1 at its start and falling to 0: an ability's ready flash (its
## cooldown just ended), refused cast and press; the same for the active items (by
## SimBridge.active_items() index); hover lift per ability and inventory slot (0..1).
var _ready_t := [0.0, 0.0, 0.0, 0.0]
var _fail_t := [0.0, 0.0, 0.0, 0.0]
var _press_t := [0.0, 0.0, 0.0, 0.0]
var _lift := [0.0, 0.0, 0.0, 0.0]
var _cd_prev := [0.0, 0.0, 0.0, 0.0]
var _item_ready_t := [0.0, 0.0, 0.0]
var _item_fail_t := [0.0, 0.0, 0.0]
var _item_press_t := [0.0, 0.0, 0.0]
var _item_cd_prev := [0.0, 0.0, 0.0]
var _inv_lift := [0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
## The most seconds left (the shield: its strength) each effect on the player, and on the
## inspected unit, has shown since it began: the base of its duration sweep.
var _status_max := {}
var _inspect_max := {}
var _inspect_unit := -1
## Left edge of the skill-point prompt drawn this frame (the status row stops short of it).
var _prompt_left := INF
var _fountains: Array[Vector2] = []
## Where each hero's courier waits at its fountain (SimBridge.courier_homes), by hero.
var _courier_homes := PackedVector2Array()
var _fountain_r := 0.0
var _fountain_burn_r := 0.0
var settings_ui: SettingsUi

func setup(b: Battle) -> void:
	battle = b
	layer = 5
	root = Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	# icons are drawn well below their texture size: sample their mipmaps
	root.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	root.draw.connect(_draw_all)
	add_child(root)
	settings_ui = SettingsUi.new()
	add_child(settings_ui)
	settings_ui.setup({"world": b.world, "audio": b.audio, "battle": b, "app": b.get_parent()})
	portrait = Portrait.new()
	add_child(portrait)
	portrait.setup(Vector2i(192, 192), false)
	portrait.show_unit(Models.name_for(Defs.K_HERO, b.hero, Defs.me_team), Defs.me_team)
	apply_quality(b.world.quality if b.world else "medium")
	minimap_tex = b.world.minimap
	_fountains = [SimBridge.fountain(0), SimBridge.fountain(1)]
	_courier_homes = SimBridge.courier_homes()
	_fountain_r = SimBridge.fountain_radius()
	_fountain_burn_r = SimBridge.fountain_burn_radius()
	init_shop(b.hero)

## The shop's fixed data for hero `hero`: its suggested items, the stash's size and the
## shops away from the bases (setup calls it; probes without a world call it directly).
func init_shop(hero: int) -> void:
	_build = SimBridge.builds(hero)
	_early = SimBridge.build_early()
	_stash_n = SimBridge.stash_slots()
	_sites = SimBridge.shop_sites()
	_size_item_fx()
	_shop_data()

## Size the per-active flash, press and cooldown arrays to the sim's actives, all at rest.
## init_shop does it; a HUD built without a shop (probes) does it on its first item draw.
func _size_item_fx() -> void:
	var n := actives().size()
	for a in [_item_ready_t, _item_fail_t, _item_press_t, _item_cd_prev]:
		a.resize(n)
		a.fill(0.0)

func apply_quality(q: String) -> void:
	if portrait == null:
		return
	portrait.msaa_3d = Viewport.MSAA_DISABLED if q == "low" else Viewport.MSAA_2X
	portrait.set_rate(0.0 if q == "low" else (-1.0 if q == "high" else 20.0))

# ------------------------------------------------------------------ api used by Battle

func toast(s: String) -> void:
	_toast = s
	_toast_t = 2.4

func banner(title: String, sub: String, team: int) -> void:
	if _banners.size() < 4:
		_banners.append([title, sub, team, 0.0])

## Loading: show a toast and a banner holding every glyph the HUD uses, so their first
## rasterisation happens behind the loading card; end_warm_text() clears them.
func warm_text() -> void:
	var abc := "ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789 •·%+-/:!?'()"
	toast(abc)
	banner(abc, abc, 0)
	banner(abc, abc, 1)
	_warm = true

func end_warm_text() -> void:
	_toast_t = 0.0
	_banners.clear()
	_warm = false

## Font size, font and outline of text that only shows in some moments (a hero dying, a
## unit inspected): drawn once while loading so no glyph is rasterised mid-fight.
const WARM_FONTS := [[28, "display", 4], [19, "bold", 0], [17, "bold", 0], [15, "bold", 0],
	[14, "body", 0], [13, "bold", 2], [12, "body", 0], [30, "display", 3], [30, "display", 4],
	[34, "display", 0], [20, "display", 0], [20, "display", 4], [24, "display", 4], [20, "bold", 0],
	[19, "bold", 3], [16, "bold", 0], [16, "body", 0], [15, "bold", 3], [14, "bold", 0], [14, "bold", 3],
	[13, "body", 0], [13, "bold", 0], [12, "bold", 0], [12, "bold", 2], [11, "bold", 0], [11, "bold", 2],
	[10, "bold", 0], [15, "body", 0], [17, "bold", 3]]

func _warm_fonts() -> void:
	var abc := "ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789 •·%+-/:!?'()–×§[]&"
	for w in WARM_FONTS:
		var f: Font = Ui.display() if w[1] == "display" else (Ui.bold() if w[1] == "bold" else null)
		Ui.text(root, abc, Vector2(0, -40), w[0], Color(1, 1, 1, 0.02), f, HORIZONTAL_ALIGNMENT_LEFT, -1, w[2])

func alert(s: String, at: Vector2) -> void:
	_alert = s
	_alert_t = 3.0
	_alert_c = Defs.TEAM[1]
	_pings.append([at, 0.0, Defs.TEAM[1]])
	if battle and battle.audio:
		battle.audio.ping()

## A ping by the player's team at sim point `at` (Alt/Meta + click, or a bot telling what it
## goes to do): rings on the minimap read from battle.pings (sim age/lifetime), the ping
## chime plays, bots name who calls for what, and the player gets a brief confirmation of
## the resolved intent and target.
func team_ping(at: Vector2, kind: int, src: int, who: String, target := PackedInt32Array(), silent_sound := false) -> void:
	var k := clampi(kind, 0, 3)
	if not silent_sound and battle and battle.audio:
		battle.audio.ping()
	if src != Defs.me:
		_alert = "%s %s" % [who, Defs.PING_SAY[k]]
		_alert_t = 3.0
		_alert_c = Defs.PING_C[k]
	else:
		_alert = _ping_call_text(at, k, target)
		_alert_t = 2.0
		_alert_c = Defs.PING_C[k]

## Show clear allied bot acknowledgment feedback after a player ping or chat-wheel directive.
func rally_ack(count: int, names: PackedStringArray, retreating := false) -> void:
	_rally_ack_n = count
	_rally_retreat = retreating
	_rally_ack_t = 2.8
	if count <= 0:
		_rally_ack = "No allies free to respond"
	elif retreating:
		_rally_ack = "%s falling back" % names[0] if count == 1 else "%d allies falling back  ·  %s" % [count, ", ".join(names)]
	else:
		_rally_ack = "%s responding" % names[0] if count == 1 else "%d allies responding  ·  %s" % [count, ", ".join(names)]

## Append a team-only `[Allies] <Hero>: <Call>` chat-wheel callout to the HUD chat log.
func team_chat(call: int, src: int, who: String) -> void:
	var k := clampi(call, 0, Defs.CHAT_LABEL.size() - 1)
	var t := battle.bridge.time() if (battle != null and battle.bridge != null and battle.bridge.has_match()) else 0.0
	var line := "[Allies] %s: %s" % [who, Defs.CHAT_LABEL[k]]
	_chat_feed.append([t, line, k])
	while _chat_feed.size() > 5:
		_chat_feed.pop_front()
	if src != Defs.me:
		_alert = line
		_alert_t = 3.0
		_alert_c = Defs.CHAT_C[k]

## Concise confirmation of a player ping's resolved call and visible target (zero fog leak).
func _ping_call_text(at: Vector2, k: int, target := PackedInt32Array()) -> String:
	var verb: String = Defs.PING_LABEL[clampi(k, 0, 3)]
	if battle == null or battle.cur.is_empty():
		return verb
	var cur := battle.cur
	var st := Defs.U_STRIDE
	var n := cur.size() / st
	var me_team := int(cur[Defs.me_row + Defs.U_TEAM])
	var lanes := ["top", "mid", "bot"]
	if target.size() == 2:
		var on := target[0]
		if on < 0 or on >= n:
			return "%s here" % verb
		var ob := on * st
		if int(cur[ob + Defs.U_ID]) != target[1] or cur[ob + Defs.U_HP] <= 0.0:
			return "%s here" % verb
		var resolved_kind := int(cur[ob + Defs.U_KIND])
		if k == 0:
			if resolved_kind == Defs.K_BOSS:
				return "%s Tharvok" % verb
			if on < 10:
				return "%s %s" % [verb, Defs.HEROES[posmod(int(cur[ob + Defs.U_HERO]), Defs.HEROES.size())]]
		elif k == 1 or k == 2:
			if resolved_kind == Defs.K_CORE:
				return "%s %s Core" % [verb, Defs.TEAM_NAME[int(cur[ob + Defs.U_TEAM])]]
			if resolved_kind == Defs.K_TOWER:
				return "%s %s tower" % [verb, lanes[clampi(int(cur[ob + Defs.U_LANE]), 0, 2)]]
		return "%s here" % verb
	if k == 0:
		var best_d := 320.0
		var name := ""
		for i in mini(10, n):
			var b := i * st
			if cur[b + Defs.U_HP] <= 0.0 or int(cur[b + Defs.U_TEAM]) == me_team:
				continue
			if int(cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
				continue
			var d := at.distance_to(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]))
			if d < best_d:
				best_d = d
				name = Defs.HEROES[posmod(int(cur[b + Defs.U_HERO]), Defs.HEROES.size())]
		return "%s %s" % [verb, name] if name != "" else "%s here" % verb
	if k == 1 or k == 2:
		var want_team := (1 - me_team) if k == 1 else me_team
		var best_d := 380.0
		var label := ""
		for i in range(10, n):
			var b := i * st
			if cur[b + Defs.U_HP] <= 0.0 or int(cur[b + Defs.U_TEAM]) != want_team:
				continue
			var kind := int(cur[b + Defs.U_KIND])
			if kind != Defs.K_TOWER and kind != Defs.K_CORE:
				continue
			var d := at.distance_to(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]))
			if d < best_d:
				best_d = d
				if kind == Defs.K_CORE:
					label = "%s Core" % Defs.TEAM_NAME[want_team]
				else:
					label = "%s tower" % lanes[clampi(int(cur[b + Defs.U_LANE]), 0, 2)]
		return "%s %s" % [verb, label] if label != "" else "%s here" % verb
	var pit: Vector2 = battle.jungle.get("pit", Vector2.INF)
	if pit != Vector2.INF and at.distance_to(pit) < 320.0:
		return "%s at Tharvok" % verb
	if bool(battle.shrine.get("active", false)):
		var sp := Vector2(float(battle.shrine.get("x", -1e5)), float(battle.shrine.get("y", -1e5)))
		if at.distance_to(sp) < 320.0:
			return "%s at Gloamwell" % verb
	return "%s here" % verb

## All active minimap ping rings: independent red structure/shrine alarms plus Dawn's live
## sim pings (driven by battle.pings age and battle.ping_life, pausing cleanly when paused).
## Each entry: [sim_pos, age, colour, life].
func minimap_ping_rings() -> Array:
	var out: Array = []
	for pg in _pings:
		out.append([pg[0], float(pg[1]), pg[2], 3.0])
	if battle != null and battle.finale_t < 0.0:
		var ps := battle.pings
		var life := maxf(battle.ping_life, 0.1)
		for k in ps.size() / 5:
			var b := k * 5
			var age := float(ps[b + 3]) + battle.acc
			if age >= 0.0 and age < life:
				out.append([Vector2(ps[b], ps[b + 1]), age, Defs.PING_C[clampi(int(ps[b + 2]), 0, 3)], life])
	return out

func flash_slot(i: int) -> void:
	if i >= 0 and i < 4:
		_flash[i] = 0.6

## Ability `i` was refused (on cooldown, short of mana, silenced ...): its button flashes
## red and shakes.
func fail_slot(i: int) -> void:
	if i >= 0 and i < 4:
		_fail_t[i] = 1.0

## Ability `i` went off: its button dips.
func press_slot(i: int) -> void:
	if i >= 0 and i < 4:
		_press_t[i] = 1.0

## Active item `j` (SimBridge.active_items() index) was refused, or went off.
func fail_item(j: int) -> void:
	if j >= 0 and j < _item_fail_t.size():
		_item_fail_t[j] = 1.0

func press_item(j: int) -> void:
	if j >= 0 and j < _item_press_t.size():
		_item_press_t[j] = 1.0

## Open or close the shop; it opens on the hero's next suggested item.
func show_shop(on: bool) -> void:
	_shop = on
	_shop_pick = -1
	if on and battle != null and not battle.stats.is_empty():
		var next := _build_done(_have(battle.stats)).find(0)
		if next >= 0:
			pick_item(_build[next])

## Open the shop on item `k`: its tab, picked, details showing.
func pick_item(k: int) -> void:
	_shop_pick = k
	_shop_tab = item_tab(k)

func show_pause(on: bool) -> void:
	_pause = on

func show_end(victory: bool) -> void:
	_end = 1 if victory else 2
	_end_t = 0.0
	if portrait:
		portrait.play("victory" if victory else "death")

func on_player_death(hits: Array) -> void:
	_recap = hits.duplicate()

func open_settings(initial_tab := -1) -> void:
	if settings_ui == null:
		settings_ui = SettingsUi.new()
		add_child(settings_ui)
		if battle:
			settings_ui.setup({"world": battle.world, "audio": battle.audio, "battle": battle, "app": battle.get_parent()})
		else:
			settings_ui.setup({})
	settings_ui.open(initial_tab)

func settings_open() -> bool:
	return settings_ui != null and settings_ui.is_open()

func modal() -> bool:
	return _pause or _end != 0 or settings_open()

func mouse_over_ui() -> bool:
	if root == null:
		return modal()
	return mouse_over_ui_at(root.get_local_mouse_position())

func mouse_over_ui_at(m: Vector2) -> bool:
	if modal() or (battle != null and battle.chat_wheel_open):
		return true
	for k in rects:
		if (rects[k] as Rect2).has_point(m):
			return true
	return false

## The sim point under the mouse while it is over the minimap, else Vector2.INF (an
## aimed Lodestar Scroll aims there).
func minimap_under_mouse() -> Vector2:
	var m := root.get_local_mouse_position()
	if rects.has("minimap") and (rects["minimap"] as Rect2).has_point(m):
		return _map_point(m)
	return Vector2.INF

func blocks_edge_pan() -> bool:
	if root == null:
		return modal()
	return blocks_edge_pan_at(root.get_local_mouse_position())

## Reserve the topmost strip (CameraRig.TOP_EDGE_OVERRIDE) for north edge-pan outside
## modal screens and active drags so the top bar never creates a wide dead zone.
func blocks_edge_pan_at(m: Vector2) -> bool:
	if modal() or _drag_map or _drag_active or (battle != null and battle.chat_wheel_open):
		return true
	if m.y >= 0.0 and m.y < CameraRig.TOP_EDGE_OVERRIDE and not Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
		return false
	return mouse_over_ui_at(m)

## Losing the window mid-drag drops the item where it was (the release never arrives).
func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT and _drag_from_zone >= 0:
		_clear_drag()

func _clear_drag() -> void:
	_drag_from_zone = -1
	_drag_from_idx = -1
	_drag_item = -1
	_drag_active = false

## A left press on item `item` in `zone` slot `idx` at canvas point `m`: a candidate drag.
func _begin_drag(zone: int, idx: int, item: int, m: Vector2) -> void:
	_drag_from_zone = zone
	_drag_from_idx = idx
	_drag_item = item
	_drag_start = m
	_drag_pos = m
	_drag_active = false

## An item dragged from `zone` slot `idx` let go over `dst` ([zone, idx], or [] off the
## slots): moved or swapped there (an item drag order, SimBridge.CMD_MOVE_ITEM), else a
## sound and the reason.
func _drop_item(zone: int, idx: int, dst: Array) -> void:
	if dst.is_empty() or (int(dst[0]) == zone and int(dst[1]) == idx):
		return
	var to_zone := int(dst[0])
	var to_idx := int(dst[1])
	battle.issue(SimBridge.CMD_MOVE_ITEM, [zone, idx, to_zone, to_idx],
		func(r: Variant) -> void: _item_dropped(Battle.said_yes(r), zone, to_zone, to_idx))

## The sim's answer to an item drag (`_drop_item`).
func _item_dropped(ok: bool, zone: int, to_zone: int, to_idx: int) -> void:
	if ok:
		battle._sim_dirty = true
		battle.stats = battle.bridge.hero_state(Defs.me)
		_sell_slot = -1
		_bp_sell_slot = -1
		_stash_slot = -1
		if battle.audio:
			battle.audio.ui("ui_click")
		if to_zone == 0 and zone == 1:
			var cd: PackedFloat32Array = battle.stats.get("backpack_cd", PackedFloat32Array())
			var left := cd[to_idx] if to_idx < cd.size() else 0.0
			if left > 0.0:
				toast("%s wakes in %d s    •    Instant when moved at a shop" % [battle.shop_items[_slot_item(battle.stats, 0, to_idx)][0], ceili(left)])
		return
	if battle.audio:
		battle.audio.ui("error")
	if zone == 2 or to_zone == 2:
		toast("The stash is reached at the base shop    •    C sends the courier")
	else:
		toast("That item can't move there")

## Which item slot [zone, idx] canvas point `m` lies over (zone 0 inv, 1 backpack, 2 stash), else [].
func _slot_at(m: Vector2) -> Array:
	for s in 6:
		var r: Rect2 = rects.get("inv%d" % s, Rect2())
		if r.has_area() and r.has_point(m):
			return [0, s]
	for s in 3:
		var r: Rect2 = rects.get("bp%d" % s, Rect2())
		if r.has_area() and r.has_point(m):
			return [1, s]
	for s in _stash_n:
		var r: Rect2 = rects.get("stash%d" % s, Rect2())
		if r.has_area() and r.has_point(m):
			return [2, s]
	return []

## Ordered stash slots (6 ints, -1 empty) from hero_state, falling back to compacted counts.
static func ordered_stash(st: Dictionary) -> PackedInt32Array:
	if st.has("stash_slots"):
		return st["stash_slots"] as PackedInt32Array
	var out := PackedInt32Array()
	out.resize(6)
	out.fill(-1)
	var list := stash_slots(st.get("stash", PackedInt32Array()))
	for i in mini(list.size(), 6):
		out[i] = int(list[i])
	return out

func _slot_item(st: Dictionary, zone: int, idx: int) -> int:
	if idx < 0:
		return -1
	match zone:
		0:
			var slots: PackedInt32Array = st.get("slots", PackedInt32Array())
			return slots[idx] if idx < slots.size() else -1
		1:
			var bp: PackedInt32Array = st.get("backpack", PackedInt32Array())
			return bp[idx] if idx < bp.size() else -1
		2:
			var st_slots := ordered_stash(st)
			return st_slots[idx] if idx < st_slots.size() else -1
	return -1

# ------------------------------------------------------------------ input

func _input(e: InputEvent) -> void:
	if battle == null or not battle.input_enabled or battle.loading or settings_open():
		if _drag_from_zone >= 0:
			_clear_drag()
		return
	if battle.chat_wheel_open:
		if e is InputEventMouseMotion:
			var mm := e as InputEventMouseMotion
			var lm := (root.make_input_local(mm) as InputEventMouseMotion).position if root != null else mm.position
			battle.update_chat_wheel_mouse(lm)
			get_viewport().set_input_as_handled()
			return
		if e is InputEventMouseButton:
			var wmb := e as InputEventMouseButton
			get_viewport().set_input_as_handled()
			if not wmb.pressed:
				return
			if wmb.button_index == MOUSE_BUTTON_LEFT:
				var lm := (root.make_input_local(wmb) as InputEventMouseButton).position if root != null else wmb.position
				battle.update_chat_wheel_mouse(lm)
				battle.confirm_chat_wheel()
			elif wmb.button_index == MOUSE_BUTTON_RIGHT:
				battle.close_chat_wheel()
			return
	if e is InputEventMouseMotion and _drag_from_zone >= 0:
		var dm := e as InputEventMouseMotion
		# the button came up where the HUD never heard it (outside the window): no drag
		if dm.button_mask & MOUSE_BUTTON_MASK_LEFT == 0:
			_clear_drag()
			return
		_drag_pos = (root.make_input_local(dm) as InputEventMouseMotion).position if root != null else dm.position
		if not _drag_active and _drag_pos.distance_to(_drag_start) > DRAG_THRESHOLD:
			_drag_active = true
		if _drag_active:
			get_viewport().set_input_as_handled()
		return
	if e is InputEventMouseMotion and _drag_map:
		if Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
			var p := _map_point(root.get_local_mouse_position())
			battle.rig.jump(p)
		else:
			_drag_map = false
		return
	if not (e is InputEventMouseButton):
		return
	var mb := e as InputEventMouseButton
	if not mb.pressed:
		if mb.button_index == MOUSE_BUTTON_LEFT:
			_drag_map = false
			if _drag_from_zone >= 0:
				var lm := (root.make_input_local(mb) as InputEventMouseButton).position if root != null else mb.position
				var fz := _drag_from_zone
				var fi := _drag_from_idx
				var fitem := _drag_item
				var dragged := _drag_active or lm.distance_to(_drag_start) > DRAG_THRESHOLD
				_clear_drag()
				get_viewport().set_input_as_handled()
				if dragged:
					_drop_item(fz, fi, _slot_at(lm))
				elif _shop and fz != 2:
					# with the shop open a click on a held item shows its recipe
					pick_item(fitem)
				elif fz == 0:
					battle.click_slot(fi)
				elif fz == 2:
					battle.courier(true)
		return
	if mb.button_index == MOUSE_BUTTON_WHEEL_UP or mb.button_index == MOUSE_BUTTON_WHEEL_DOWN:
		return
	# the click's own position (not the pointer's now), in the HUD's canvas space
	var m := (root.make_input_local(mb) as InputEventMouseButton).position
	var hit := hit_at(m)
	if modal():
		get_viewport().set_input_as_handled()
		if mb.button_index != MOUSE_BUTTON_LEFT:
			return
		match hit:
			"btn_resume":
				battle.set_paused(false)
			"btn_settings":
				open_settings(0)
			"btn_rematch":
				battle.leave.emit("rematch")
			"btn_menu":
				battle.leave.emit("select")
			"btn_home":
				battle.leave.emit("home")
		if hit.begins_with("btn") and hit != "btn_settings" and battle.audio:
			battle.audio.ui("ui_click")
		return
	if mb.button_index != MOUSE_BUTTON_LEFT and mb.button_index != MOUSE_BUTTON_RIGHT:
		return
	if hit == "":
		return
	get_viewport().set_input_as_handled()
	var left := mb.button_index == MOUSE_BUTTON_LEFT
	var right := mb.button_index == MOUSE_BUTTON_RIGHT
	if hit.begins_with("shop_row") or hit.begins_with("shop_rec") or hit.begins_with("shop_part") \
			or hit.begins_with("shop_into") or hit.begins_with("shop_next"):
		# buying is deliberate: right-click or double-click an item; a single left
		# click only picks it (the details pane shows its recipe). Headings, gaps and
		# the frame never buy.
		var i := shop_item_at(hit)
		if i < 0:
			return
		if battle.tab_held:
			# Tab + click: the quick-buy goal, as the Quick-buy button sets it (the second
			# click of a double click neither buys nor clears it again). With Tab down a
			# click never buys: a right-click does nothing.
			if left and not mb.double_click:
				pick_item(i)
				battle.tab_goal(i)
			return
		if mb.button_index == MOUSE_BUTTON_RIGHT or (left and mb.double_click):
			battle.buy(i)
		elif left:
			pick_item(i)
			if battle.audio:
				battle.audio.ui("ui_click")
		return
	if hit.begins_with("shop_tab"):
		if left:
			_shop_tab = clampi(int(hit.substr(8)), 0, shelf_count() - 1)
			if battle.audio:
				battle.audio.ui("ui_click")
		return
	if hit == "shop_buy":
		if left and _shop_pick >= 0:
			battle.buy(_shop_pick)
		return
	if hit == "shop_goal":
		if left and _shop_pick >= 0:
			battle.toggle_goal(_shop_pick)
		return
	if hit == "quick_buy":
		if left or (mb.button_index == MOUSE_BUTTON_RIGHT and not mb.shift_pressed):
			battle.quick_buy()
		elif mb.button_index == MOUSE_BUTTON_RIGHT and mb.shift_pressed:
			battle.clear_goal()
		return
	if hit == "quick_auto":
		if left:
			battle.toggle_auto_buy()
		return
	if hit == "courier_go" or hit == "courier_home":
		if left:
			battle.courier(hit == "courier_go")
		return
	# a plain left press on an item may become a drag (see DRAG_THRESHOLD); Alt, Shift and
	# Ctrl clicks keep their old meaning (none on items, the courier on the stash)
	var plain := not (mb.alt_pressed or mb.shift_pressed or mb.ctrl_pressed or mb.meta_pressed)
	if hit.begins_with("stash"):
		var s := int(hit.substr(5))
		if mb.button_index == MOUSE_BUTTON_RIGHT:
			_stash_click(s)
		elif left:
			var item := _slot_item(battle.stats, 2, s)
			if item >= 0 and plain:
				_begin_drag(2, s, item, m)
			else:
				battle.courier(true)
		return
	if hit == "tp_slot":
		# the Lodestar Scroll's own slot: a click aims a teleport (as T does), a right
		# click buys one more scroll
		if left:
			battle.begin_tp_aim()
		elif right and battle.tp_item >= 0:
			battle.buy(battle.tp_item)
		return
	if hit.begins_with("bp"):
		var s := int(hit.substr(2))
		var item := _slot_item(battle.stats, 1, s)
		if right:
			_backpack_sell_click(s)
		elif left and item >= 0:
			if plain:
				_begin_drag(1, s, item, m)
			elif _shop:
				pick_item(item)
		return
	if hit == "minimap":
		var p := _map_point(m)
		if left and (mb.alt_pressed or mb.meta_pressed) and not (battle.aim_tp or battle.aim_ward or battle.aim_slot >= 0):
			# Idle Alt/Meta + left-click pings; armed clicks follow the same route as unmodified ones.
			battle.ping(p)
			return
		if right:
			battle.minimap_click(p, MOUSE_BUTTON_RIGHT)
			return
		if left:
			if not battle.is_armed():
				_drag_map = true
			battle.minimap_click(p, MOUSE_BUTTON_LEFT)
		return
	if hit.begins_with("inv"):
		var s := int(hit.substr(3))
		if mb.button_index == MOUSE_BUTTON_RIGHT:
			_sell_click(s)
		elif left:
			var item := _slot_item(battle.stats, 0, s)
			if item >= 0 and plain:
				_begin_drag(0, s, item, m)
			elif item >= 0 and _shop:
				pick_item(item)
		return
	if hit.begins_with("top_hero"):
		if left:
			_top_hero_click(int(hit.substr(8)), mb.double_click)
		return
	if not left:
		return
	if hit.begins_with("learn"):
		battle.learn(int(hit.substr(5)))
	elif hit.begins_with("ability"):
		battle.begin_aim(int(hit.substr(7)))
	elif hit == "fortify_btn":
		battle.try_fortify()
	elif hit == "talent_btn":
		battle.toggle_talent_panel()
	elif hit.begins_with("talent_"):
		var parts := hit.split("_")
		if parts.size() == 3:
			battle.pick_talent_tier(int(parts[1]), int(parts[2]))
	elif hit == "group_hero":
		battle.select_hero_group()
	elif hit == "group_summons":
		battle.select_other_group()
	elif hit == "group_all":
		battle.set_unit_mode(2)
	elif hit == "stone_form_btn":
		battle.stone_form()
	elif hit == "bag":
		battle.toggle_shop()
	elif hit == "pearl":
		battle.drink_pearl()
	elif hit == "pause_btn":
		battle.set_paused(true)
	elif hit == "settings_btn":
		open_settings(0)
	elif hit == "follow_btn":
		battle.rig.follow = true
	elif hit == "buyback_btn":
		battle.try_buyback()

## The shop item a shop hit name stands for: a grid cell ("shop_row<k>"), a suggested
## item ("shop_rec<j>"), a part in the picked item's recipe ("shop_part<j>"), a card for
## what the picked item builds into ("shop_into<j>") or a chip on a card for what that
## builds into in turn ("shop_next<j>"); -1 for none.
func shop_item_at(hit: String) -> int:
	var n := battle.shop_items.size()
	if hit.begins_with("shop_row"):
		var k := int(hit.substr(8))
		return k if k >= 0 and k < n else -1
	var j := int(hit.substr(8)) if hit.begins_with("shop_rec") else int(hit.substr(9))
	if hit.begins_with("shop_rec"):
		return _build[j] if j >= 0 and j < _build.size() else -1
	if _shop_pick < 0 or _shop_pick >= n:
		return -1
	if hit.begins_with("shop_next"):
		var next: Array = details_layout(details_rect(_vp), _shop_pick)["next"]
		return int(next[j][1]) if j >= 0 and j < next.size() else -1
	var list: PackedInt32Array = battle.shop_items[_shop_pick][4] if hit.begins_with("shop_part") else _into[_shop_pick]
	return list[j] if j >= 0 and j < list.size() else -1

## Right click on inventory slot `s`: the first click arms the sale and says what it pays,
## a second one on the same slot within the toast's time sells. Away from the shop the
## click only says why it can't.
func _sell_click(s: int) -> void:
	var slots: PackedInt32Array = battle.stats.get("slots", PackedInt32Array())
	if s >= slots.size() or slots[s] < 0:
		return
	var item: int = slots[s]
	if not SimBridge.sellable(item):
		_sell_slot = -1
		if battle.audio:
			battle.audio.ui("error")
		toast("The %s can't be sold" % battle.shop_items[item][0])
		return
	if int(battle.stats.get("reach", 0)) == 0:
		battle.sell(item)
		_sell_slot = -1
		return
	if _sell_slot == s and _sell_item == item and _sell_t > 0.0:
		_sell_slot = -1
		_sell_t = 0.0
		battle.sell(item)
		return
	_sell_slot = s
	_sell_item = item
	_sell_t = 2.4
	toast("Sell %s for %d g?    •    Right-click again to confirm" % [battle.shop_items[item][0], SimBridge.sell_value(item)])
	if battle.audio:
		battle.audio.ui("ui_click")

## Right click on stash slot `s`: like an inventory slot, at the base shop the first
## click arms the sale and a second one sells; away from it the click says why not.
func _stash_click(s: int) -> void:
	var stash := ordered_stash(battle.stats)
	if s < 0 or s >= stash.size() or stash[s] < 0:
		return
	var item: int = stash[s]
	if not SimBridge.sellable(item):
		_stash_slot = -1
		if battle.audio:
			battle.audio.ui("error")
		toast("The %s can't be sold" % battle.shop_items[item][0])
		return
	if int(battle.stats.get("reach", 0)) & 1 == 0:
		battle.sell_stash(item)
		_stash_slot = -1
		return
	if _stash_slot == s and _stash_item == item and _stash_t > 0.0:
		_stash_slot = -1
		_stash_t = 0.0
		battle.sell_stash(item)
		return
	_stash_slot = s
	_stash_item = item
	_stash_t = 2.4
	toast("Sell %s from the stash for %d g?    •    Right-click again to confirm" % [battle.shop_items[item][0], SimBridge.sell_value(item)])
	if battle.audio:
		battle.audio.ui("ui_click")

## Right click on backpack slot `s`: like an inventory slot, at a shop the first click
## arms the sale and a second one sells; away from a shop the click says why not.
func _backpack_sell_click(s: int) -> void:
	var item := _slot_item(battle.stats, 1, s)
	if item < 0:
		return
	if not SimBridge.sellable(item):
		_bp_sell_slot = -1
		if battle.audio:
			battle.audio.ui("error")
		toast("The %s can't be sold" % battle.shop_items[item][0])
		return
	if int(battle.stats.get("reach", 0)) == 0:
		battle.sell_backpack(item)
		_bp_sell_slot = -1
		return
	if _bp_sell_slot == s and _bp_sell_item == item and _bp_sell_t > 0.0:
		_bp_sell_slot = -1
		_bp_sell_t = 0.0
		battle.sell_backpack(item)
		return
	_bp_sell_slot = s
	_bp_sell_item = item
	_bp_sell_t = 2.4
	toast("Sell %s from the backpack for %d g?    •    Right-click again to confirm" % [battle.shop_items[item][0], SimBridge.sell_value(item)])
	if battle.audio:
		battle.audio.ui("ui_click")

## Left click on a top-bar portrait inspects that hero (your own clears the inspect
## panel); a double click also moves the camera to it.
func _top_hero_click(i: int, double: bool) -> void:
	var b := i * Defs.U_STRIDE
	if b >= battle.cur.size():
		return
	var hidden := int(battle.cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0
	if i == Defs.me or hidden:
		battle.select(-1)
	else:
		battle.select(i)
	if double and not hidden and battle.cur[b + Defs.U_HP] > 0.0:
		if i == Defs.me:
			battle.rig.follow = true
		else:
			battle.rig.jump(Vector2(battle.cur[b + Defs.U_X], battle.cur[b + Defs.U_Y]))

## The HUD element under canvas point `m`: a blocking overlay (death recap, scoreboard)
## holding it, topmost first, so nothing under one takes the click; else the smallest
## rect holding it (buttons drawn later sit on top of their panels); else "".
func hit_at(m: Vector2) -> String:
	for k in range(_blockers.size() - 1, -1, -1):
		if (_blockers[k][1] as Rect2).has_point(m):
			return _blockers[k][0]
	var hit := ""
	for k in rects:
		if (rects[k] as Rect2).has_point(m):
			if hit == "" or (rects[k] as Rect2).get_area() < (rects[hit] as Rect2).get_area():
				hit = k
	return hit

func _map_rect() -> Rect2:
	return map_rect(_vp)

## Register a blocking overlay drawn now (see hit_at).
func _block(name: String, r: Rect2) -> void:
	rects[name] = r
	_blockers.append([name, r])

## The death recap's panel for `rows` damage sources: centred, or with the shop open,
## left of the Upgrades panel when it fits there (shopping while dead stays possible).
static func recap_rect(vp: Vector2, rows: int, shop_open: bool) -> Rect2:
	var r := Rect2(vp.x * 0.5 - 290, 250, 580, 150 + rows * 32)
	if shop_open:
		var up: Rect2 = shop_panel_rect(vp)
		var x := up.position.x - 16 - r.size.x
		if x >= 14.0:
			r.position.x = x
	return r

# ------------------------------------------------------------------ layout (shared with probes)

static func map_rect(vp: Vector2) -> Rect2:
	var s := 300.0
	return Rect2(14, vp.y - s - 14, s, s)

## Fortification (Glyph) button tucked right beside the minimap, clear of the console.
static func fortify_rect(vp: Vector2) -> Rect2:
	var m := map_rect(vp)
	var con := console_rect(vp)
	var x := m.end.x + 14.0
	var s := 52.0
	if x + s <= con.position.x - 6.0:
		return Rect2(x, m.end.y - s - 4.0, s, s)
	return Rect2(x, minf(m.end.y - s - 4.0, con.position.y - s - 12.0), s, s)

## Talent Tree emblem button inside the console, directly left of the Q/W/E/R skill bar.
static func talent_btn_rect(vp: Vector2) -> Rect2:
	var con := console_rect(vp)
	return Rect2(con.position.x + 458.0, con.position.y + 8.0, 48.0, 40.0)

## The talent tree's panel (four tiers, a left and a right talent each) over the ability
## bar, clear above the status icons and the skill-point prompt.
static func talent_panel_rect(vp: Vector2) -> Rect2:
	var con := console_rect(vp)
	var cx := (ability_rect(vp, 0).position.x + ability_rect(vp, 3).end.x) * 0.5
	var w := 556.0
	var h := 272.0
	var x := clampf(cx - w * 0.5, 16.0, vp.x - w - 16.0)
	return Rect2(x, status_origin(vp).y - h - 8.0, w, h)

static func console_rect(vp: Vector2) -> Rect2:
	var cw := 1140.0
	var ch := 178.0
	return Rect2(maxf(vp.x * 0.5 - cw * 0.5, 340.0), vp.y - ch - 8.0, cw, ch)

## The ability buttons in the console: three ABILITY_SIZE px painted icons ABILITY_STEP
## apart from (ABILITY_X, ABILITY_Y), then the ultimate, ULT_SIZE px in its ornate frame
## with ULT_GAP more room for the frame's corner studs. Frames, pips and names sit round
## these icon rects.
const ABILITY_SIZE := 84.0
const ULT_SIZE := 88.0
const ABILITY_X := 518.0
const ABILITY_Y := 22.0
const ABILITY_STEP := 96.0
const ULT_GAP := 6.0

static func ability_rect(vp: Vector2, slot: int) -> Rect2:
	var con := console_rect(vp)
	var x := con.position.x + ABILITY_X + slot * ABILITY_STEP
	if slot == 3:
		var d := (ULT_SIZE - ABILITY_SIZE) * 0.5
		return Rect2(x + ULT_GAP, con.position.y + ABILITY_Y - d, ULT_SIZE, ULT_SIZE)
	return Rect2(x, con.position.y + ABILITY_Y, ABILITY_SIZE, ABILITY_SIZE)

## The row of effect icons on the player, above the console over the health bar.
const STATUS_SIZE := 34.0
const STATUS_STEP := 40.0

static func status_origin(vp: Vector2) -> Vector2:
	var con := console_rect(vp)
	return Vector2(con.position.x + 190.0, con.position.y - 46.0)

## Channel panel sits on its own row above the status icons, strictly below toasts/warnings
## at every canvas height (1920x1080, 1920x1248, ...).
static func channel_rect(vp: Vector2) -> Rect2:
	var con := console_rect(vp)
	return Rect2(vp.x * 0.5 - 200.0, con.position.y - 108.0, 400.0, 50.0)

## Warning, alert and toast strip: always 12 px clear above the channel panel.
static func message_rect(vp: Vector2, w: float, h: float) -> Rect2:
	var ch := channel_rect(vp)
	return Rect2(vp.x * 0.5 - w * 0.5, ch.position.y - 12.0 - h, w, h)

## Screen areas the HUD always covers during play (frames included): the top bar, the
## personal tally, the pause button, the minimap, the console and the satchel.
static func covered_rects(vp: Vector2) -> Array[Rect2]:
	return [top_rect(vp), Rect2(8, 6, 342, 56), Rect2(vp.x - 142, 6, 134, 56),
		map_rect(vp).grow(14), console_rect(vp).grow(6), satchel_rect(vp).grow(6)]

## The top bar: score and clock in the middle, five hero portraits a side.
static func top_rect(vp: Vector2) -> Rect2:
	return Rect2(vp.x * 0.5 - TOP_INNER - 5 * TOP_STEP, 0, (TOP_INNER + 5 * TOP_STEP) * 2.0, 66)

## Hero portrait slots on the top bar: TOP_SLOT big, TOP_STEP apart, Dawn's from
## TOP_INNER left of the centre outwards, Dusk's from TOP_INNER right of it.
const TOP_SLOT := Vector2(66, 50)
const TOP_STEP := 72.0
const TOP_INNER := 200.0

## Portrait slot `k` (0-4, left to right) of `team` on the top bar.
static func top_slot(vp: Vector2, team: int, k: int) -> Rect2:
	var cx := vp.x * 0.5
	var x := cx - TOP_INNER - (5 - k) * TOP_STEP + (TOP_STEP - TOP_SLOT.x) if team == 0 else cx + TOP_INNER + k * TOP_STEP
	return Rect2(x, 6, TOP_SLOT.x, TOP_SLOT.y)

## The inspect panel, above the minimap.
static func inspect_rect(vp: Vector2) -> Rect2:
	var m := map_rect(vp)
	return Rect2(m.position.x - 8, m.position.y - 8 - 12 - 172, m.size.x + 16, 172)
## The shop ("shop_panel"), right of centre under the top bar: its title and the shops
## in reach, the hero's suggested items ("shop_rec0".."shop_rec7", SimBridge.builds), a
## tab per shelf ("shop_tab0".."shop_tab5": Boots, Attack, Defence, Magic, Support,
## Consumables; SimBridge.shelf_names), the open shelf's items in tier rows, Basic, then
## Upgrade, then Final ("shop_row<k>", k a shop() index), lines joining each item to
## what it builds into, and right of them the picked item's details ("shop_details"):
## its tier, what it does, the recipe it is built from ("shop_part<j>"), a card per item
## it builds into ("shop_into<j>"), each with chips for what that builds into in turn
## ("shop_next<j>"), "shop_buy" and, for an upgrade, "shop_goal" (make it the quick-buy
## goal). A right-click or a double-click on any item buys it; a single left click
## picks it, so clicking down the cards walks an item's upgrade tree.
const SHOP_W := 1040.0
const SHOP_H := 700.0
const SHOP_COLS := 6
const SHOP_CELL := Vector2(78, 94)
const SHOP_STEP := Vector2(84, 100)
const REC_STEP := 52.0
## The shelf tabs' row, and where the grid and the details pane start under it.
const TAB_Y := 114.0
const TAB_H := 44.0
const GRID_Y := 172.0
## A tier row's heading above its cells, and the gap after the row.
const TIER_LABEL_H := 22.0
const TIER_GAP := 8.0
## Tier headings in the grid (Icons.Tier order: Basic, Upgrade, Final, Consumable).
const TIER_HEADS := ["BASIC", "UPGRADE", "FINAL", "CONSUMABLE"]
## The details pane: its description's lines, and a builds-into card's height range.
const DESC_SIZE := 15
const DESC_STEP := 18.0
const DESC_LINES := 4
const CARD_MIN := 34.0
const CARD_MAX := 62.0
const CARD_GAP := 5.0
## The details pane: where the description starts, and a card's price column.
const DESC_TOP := 78.0
const PRICE_COL := 86.0

static func shop_panel_rect(vp: Vector2) -> Rect2:
	return Rect2(vp.x - 16 - SHOP_W, 84, SHOP_W, SHOP_H)

## The picked item's details, right of the grid.
static func details_rect(vp: Vector2) -> Rect2:
	var r := shop_panel_rect(vp)
	var x := r.position.x + 24 + SHOP_COLS * SHOP_STEP.x + 8
	return Rect2(x, r.position.y + GRID_Y, r.end.x - 20 - x, r.size.y - GRID_Y - 18)

## Every clickable piece of the shop with shelf `tab` open and item `pick` picked (-1
## none; see shop_panel_rect).
static func shop_rects(vp: Vector2, tab := 0, pick := -1) -> Dictionary:
	var r := shop_panel_rect(vp)
	var out := {"shop_panel": r}
	var x0 := r.position.x
	var y0 := r.position.y
	var early := SimBridge.build_early()
	for j in 8:
		out["shop_rec%d" % j] = Rect2(x0 + 150 + j * REC_STEP + (12 if j >= early else 0), y0 + 62, 44, 44)
	var tabs := shelf_count()
	var tw := (SHOP_W - 48.0 - (tabs - 1) * 6.0) / tabs
	for t in tabs:
		out["shop_tab%d" % t] = Rect2(x0 + 24 + t * (tw + 6.0), y0 + TAB_Y, tw, TAB_H)
	var cells: Dictionary = shelf_layout(vp, tab)["cells"]
	for k in cells:
		out["shop_row%d" % k] = cells[k]
	var d := details_rect(vp)
	out["shop_details"] = d
	out["shop_buy"] = Rect2(d.position.x + 14, d.end.y - 52, 196, 40)
	out["shop_goal"] = Rect2(d.position.x + 220, d.end.y - 52, d.size.x - 234, 40)
	if pick >= 0 and pick < _tree.size():
		var lay := details_layout(d, pick)
		var parts: Array = lay["parts"]
		for j in parts.size():
			out["shop_part%d" % j] = parts[j]
		var cards: Array = lay["cards"]
		for j in cards.size():
			out["shop_into%d" % j] = cards[j]
		var next: Array = lay["next"]
		for j in next.size():
			out["shop_next%d" % j] = next[j][0]
	return out

## The open shelf's grid: its items in tier rows, Basic, Upgrade, Final (and
## Consumable), each row centred and wrapping at SHOP_COLS, in shelf order (each row
## sits under what it builds from): {"rows": [[tier, heading y], ...], "cells": {k:
## Rect2}, "end": the y under the last row}.
static func shelf_layout(vp: Vector2, tab: int) -> Dictionary:
	var r := shop_panel_rect(vp)
	var x0 := r.position.x + 24
	var y := r.position.y + GRID_Y
	var by_tier: Array = [[], [], [], []]
	for k in tab_items(tab):
		by_tier[clampi(tier_of(k), 0, 3)].append(k)
	var rows: Array = []
	var cells := {}
	for t in 4:
		var row: Array = by_tier[t]
		if row.is_empty():
			continue
		rows.append([t, y])
		y += TIER_LABEL_H
		for start in range(0, row.size(), SHOP_COLS):
			var n := mini(SHOP_COLS, row.size() - start)
			var left := x0 + (SHOP_COLS - n) * SHOP_STEP.x * 0.5
			for j in n:
				cells[row[start + j]] = Rect2(left + j * SHOP_STEP.x, y, SHOP_CELL.x, SHOP_CELL.y)
			y += SHOP_STEP.y
		y += TIER_GAP
	return {"rows": rows, "cells": cells, "end": y}

## Where the details pane `d` puts item `k`'s pieces (shop_rects and _details share it):
## {"desc": its description's lines, "tree": the y of its "Built from" recipe (-1 for an
## item without one), "parts": the recipe's part chips, "sub": whether a part shows its
## own parts under it, "into": the y of its "Builds into" heading (-1 for none), "cards":
## a card per item it builds into (at most what fits; "more" counts the rest), "next":
## [chip, item] per item a card's item builds into in turn}.
static func details_layout(d: Rect2, k: int) -> Dictionary:
	_shop_data()
	var shop := _shop_rows
	var out := {"desc": PackedStringArray(), "tree": -1.0, "parts": [], "sub": false, "end": d.position.y + DESC_TOP,
		"into": -1.0, "cards": [], "next": [], "more": 0}
	if k < 0 or k >= shop.size():
		return out
	var x := d.position.x + 14
	var lines := wrapped(String(shop[k][1]), DESC_SIZE, d.size.x - 28)
	if lines.size() > DESC_LINES:
		var cut := lines.slice(0, DESC_LINES)
		cut[DESC_LINES - 1] = cut[DESC_LINES - 1] + " …"
		lines = cut
	out["desc"] = lines
	var y := d.position.y + DESC_TOP + lines.size() * DESC_STEP + 10
	var parts: PackedInt32Array = shop[k][4]
	if not parts.is_empty():
		out["tree"] = y
		var chips: Array = []
		var sub := false
		for j in parts.size():
			chips.append(Rect2(x + j * 60, y + 22, 40, 40))
			sub = sub or not (shop[parts[j]][4] as PackedInt32Array).is_empty()
		out["parts"] = chips
		out["sub"] = sub
		y += 22 + 40 + (38 if sub else 0) + 10
	out["end"] = y
	var into: PackedInt32Array = _into[k]
	if into.is_empty():
		return out
	out["into"] = y
	var top := y + 24
	var bottom := d.end.y - 80
	var n := into.size()
	var fit := maxi(1, int((bottom - top + CARD_GAP) / (CARD_MIN + CARD_GAP)))
	if n > fit:
		out["more"] = n - fit
		n = fit
	var h := clampf((bottom - top - (n - 1) * CARD_GAP) / maxf(n, 1), CARD_MIN, CARD_MAX)
	var cards: Array = []
	var next: Array = []
	for j in n:
		var c := Rect2(x + 16, top + j * (h + CARD_GAP), d.size.x - 28 - 16, h)
		cards.append(c)
		var later: PackedInt32Array = _into[into[j]]
		var shown := mini(later.size(), 3)
		var s := minf(26.0, h - 10.0)
		for i in shown:
			var chip := Rect2(c.end.x - 8 - PRICE_COL - (shown - i) * (s + 4), c.get_center().y - s * 0.5, s, s)
			next.append([chip, later[i]])
	out["cards"] = cards
	out["next"] = next
	return out

## A text's lines wrapped to `width` at `size`, once per text, size and width.
static var _wraps := {}

static func wrapped(s: String, size: int, width: float) -> PackedStringArray:
	var key := "%d|%d|%s" % [size, int(width), s]
	if _wraps.has(key):
		return _wraps[key]
	var out := PackedStringArray()
	var part := ""
	for word in s.split(" ", false):
		var candidate := word if part.is_empty() else part + " " + word
		if not part.is_empty() and Ui.width_of(candidate, size) > width:
			out.append(part)
			part = word
		else:
			part = candidate
	if not part.is_empty():
		out.append(part)
	_wraps[key] = out
	return out

## The satchel, right of the console: the quick-buy slot ("quick_buy"), the stash
## ("stash0".."stash5") and the courier's buttons ("courier_go", "courier_home").
static func satchel_rect(vp: Vector2) -> Rect2:
	var con := console_rect(vp)
	var x := con.end.x + 12
	return Rect2(x, con.position.y, minf(vp.x - 14 - x, 400.0), con.size.y)

static func satchel_rects(vp: Vector2) -> Dictionary:
	var r := satchel_rect(vp)
	var out := {
		"satchel": r,
		"quick_buy": Rect2(r.position.x + 12, r.position.y + 12, 46, 46),
		"quick_auto": Rect2(r.end.x - 54, r.position.y + 12, 42, 46),
	}
	for s in SimBridge.stash_slots():
		out["stash%d" % s] = Rect2(r.position.x + 74 + s * 44, r.position.y + 70, 38, 38)
	var w := (r.size.x - 34) * 0.5
	out["courier_go"] = Rect2(r.position.x + 12, r.end.y - 46, w, 34)
	out["courier_home"] = Rect2(r.position.x + 22 + w, r.end.y - 46, w, 34)
	return out

## Projected unit bars stay below this screen y: the top HUD (score, clock, hero
## portraits, the personal tally and the pause button) ends above it ...
const TOP_SAFE := 76.0
## ... and below this one in the follow-hero button's column while the button shows.
const FOLLOW_SAFE := 128.0

## The highest screen y a unit bar may reach at screen x (see TOP_SAFE, FOLLOW_SAFE).
static func bar_safe_top(vp: Vector2, x: float, follow_button: bool) -> float:
	if follow_button and absf(x - vp.x * 0.5) < 150.0:
		return FOLLOW_SAFE
	return TOP_SAFE

## The "Follow hero" button shows: the camera roams, the hero lives, and neither
## the shop nor an end screen covers the top of the screen, and no core is falling (the
## ending holds the camera on it).
func follow_button_shown() -> bool:
	return battle != null and battle.rig != null and not (battle.rig.follow or battle.rig.held) and battle.me_alive() \
		and not _shop and _end == 0 and battle.finale_t < 0.0

static var _shop_rows: Array = []     # SimBridge.shop(), fetched once
static var _shelves: Array = []       # shop indices per shelf (tab), in tree order
static var _shelf_names := PackedStringArray()
static var _tree: Array = []          # SimBridge.shop_tree(): [shelf, tier, active, passive, brief] per item
static var _inside: Array = []        # per shop index: PackedByteArray, 1 for every item in its tree
static var _into: Array = []          # per shop index: the items it is a direct part of, cheapest first
static var _active_of := PackedInt32Array()   # per shop index: its active_items() index, -1 none

## SimBridge.shop(), shelves and upgrade tree worked into the tables the shop draws
## from, once.
static func _shop_data() -> void:
	if not _shelves.is_empty():
		return
	var shop := SimBridge.shop()
	var n := shop.size()
	_shop_rows = shop
	_tree = SimBridge.shop_tree()
	_shelf_names = SimBridge.shelf_names()
	_into = []
	_inside = []
	_active_of.resize(n)
	for k in n:
		_into.append(PackedInt32Array())
		_active_of[k] = int(shop[k][7])
	for u in n:
		for p in (shop[u][4] as PackedInt32Array):
			var into: PackedInt32Array = _into[p]
			if not into.has(u):
				into.append(u)
			_into[p] = into
	for k in n:
		var into: Array = Array(_into[k])
		into.sort_custom(func(a: int, b: int) -> bool: return int(shop[a][2]) * 64 + a < int(shop[b][2]) * 64 + b)
		_into[k] = PackedInt32Array(into)
	for u in n:
		var row := PackedByteArray()
		row.resize(n)
		var stack: Array = [u]
		while not stack.is_empty():
			var v: int = stack.pop_back()
			for p in (shop[v][4] as PackedInt32Array):
				row[p] = 1
				stack.append(p)
		_inside.append(row)
	var shelves: Array = []
	for s in _shelf_names.size():
		shelves.append(Array(SimBridge.shelf_items(s)))
	_shelves = shelves

## How many shelves (tabs) the shop has.
static func shelf_count() -> int:
	_shop_data()
	return _shelves.size()

static func shelf_name(t: int) -> String:
	_shop_data()
	return _shelf_names[clampi(t, 0, _shelf_names.size() - 1)]

## Shop indices on shelf `t` (0 Boots, 1 Attack, 2 Defence, 3 Magic, 4 Support,
## 5 Consumables), in tree order.
static func tab_items(t: int) -> Array:
	_shop_data()
	return _shelves[clampi(t, 0, _shelves.size() - 1)]

## The shelf (tab) item `k` sits on.
static func item_tab(k: int) -> int:
	_shop_data()
	return int(_tree[k][0]) if k >= 0 and k < _tree.size() else 0

## Item `k`'s tier (Icons.Tier: 0 Basic, 1 Upgrade (it builds into something), 2 Final,
## 3 Consumable).
static func tier_of(k: int) -> int:
	_shop_data()
	return int(_tree[k][1]) if k >= 0 and k < _tree.size() else 0

## Item `k`'s active ability's name, "" without one.
static func active_name(k: int) -> String:
	_shop_data()
	return String(_tree[k][2]) if k >= 0 and k < _tree.size() else ""

## Item `k`'s passive or aura's name ("Bash", "Aura"), "" without one.
static func passive_name(k: int) -> String:
	_shop_data()
	return String(_tree[k][3]) if k >= 0 and k < _tree.size() else ""

## What item `k` gives, in one line.
static func brief(k: int) -> String:
	_shop_data()
	return String(_tree[k][4]) if k >= 0 and k < _tree.size() else ""

## The items `k` builds into, directly.
static func builds_into(k: int) -> PackedInt32Array:
	_shop_data()
	return _into[k] if k >= 0 and k < _into.size() else PackedInt32Array()

## Item `k` goes into completed item `u`, directly or inside one of its parts.
static func goes_into(u: int, k: int) -> bool:
	_shop_data()
	return u >= 0 and u < _inside.size() and k >= 0 and (_inside[u] as PackedByteArray)[k] == 1

## Item `k`'s index into SimBridge.active_items() (its cooldown slot), -1 without a use.
static func active_of(k: int) -> int:
	_shop_data()
	return _active_of[k] if k >= 0 and k < _active_of.size() else -1

## Stash counts (one per shop() entry) as its slots: a stack takes one.
static func stash_slots(counts: PackedInt32Array) -> Array:
	_shop_data()
	var slots: Array = []
	for k in counts.size():
		if counts[k] <= 0:
			continue
		if tier_of(k) == 3:
			slots.append(k)
		else:
			for c in counts[k]:
				slots.append(k)
	return slots

## Whether the minimap shows the unit at row `b`: alive and not hidden from the player.
static func minimap_shows(cur: PackedFloat32Array, b: int) -> bool:
	return cur[b + Defs.U_HP] > 0.0 and int(cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN == 0

func _map_point(m: Vector2) -> Vector2:
	var r := _map_rect()
	return ((m - r.position) / r.size * Defs.SIZE).clamp(Vector2.ZERO, Vector2(Defs.SIZE, Defs.SIZE))

func _to_map(p: Vector2) -> Vector2:
	var r := _map_rect()
	return r.position + p / Defs.SIZE * r.size

# ------------------------------------------------------------------ frame

func _process(dt: float) -> void:
	_t += dt
	_toast_t -= dt
	_alert_t -= dt
	_rally_ack_t -= dt
	if _end:
		_end_t += dt
	for k in 4:
		_flash[k] = maxf(_flash[k] - dt, 0.0)
	if _sell_slot >= 0:
		_sell_t -= dt
		if _sell_t <= 0.0:
			_sell_slot = -1
	if _stash_slot >= 0:
		_stash_t -= dt
		if _stash_t <= 0.0:
			_stash_slot = -1
	if _bp_sell_slot >= 0:
		_bp_sell_t -= dt
		if _bp_sell_t <= 0.0:
			_bp_sell_slot = -1
	if not _banners.is_empty():
		_banners[0][3] += dt
		if _banners[0][3] > 2.8:
			_banners.pop_front()
	if battle == null or not battle.paused:
		for p in _pings:
			p[1] += dt
		_pings = _pings.filter(func(p): return p[1] < 3.0)
	_hover_tick()
	_feedback(dt)
	root.queue_redraw()

## A soft tick when the pointer moves onto a button or a shop row.
var _hover_key := ""
var _hover_at := Vector2.INF
func _hover_tick() -> void:
	if root == null:
		return
	var m := root.get_local_mouse_position()
	if m == _hover_at:
		return
	_hover_at = m
	var hit := hit_at(m)
	if not (hit.begins_with("btn") or hit.ends_with("_btn") or hit.begins_with("shop_row")):
		hit = ""
	if hit != _hover_key:
		_hover_key = hit
		if hit != "" and battle and battle.audio:
			battle.audio.ui("ui_hover")

## Ease the buttons' flashes, presses and hover lifts; start an ability's or an active
## item's ready flash on the frame its cooldown ends; follow the effects on the player
## for their duration sweeps.
func _feedback(dt: float) -> void:
	for k in 4:
		_ready_t[k] = maxf(_ready_t[k] - dt * 1.8, 0.0)
		_fail_t[k] = maxf(_fail_t[k] - dt * 2.4, 0.0)
		_press_t[k] = maxf(_press_t[k] - dt * 6.0, 0.0)
	for j in _item_ready_t.size():
		_item_ready_t[j] = maxf(_item_ready_t[j] - dt * 1.8, 0.0)
		_item_fail_t[j] = maxf(_item_fail_t[j] - dt * 2.4, 0.0)
		_item_press_t[j] = maxf(_item_press_t[j] - dt * 6.0, 0.0)
	if battle == null or battle.stats.is_empty():
		return
	var st: Dictionary = battle.stats
	var cd: PackedFloat32Array = st.get("cd", PackedFloat32Array())
	var ranks: PackedInt32Array = st.get("ranks", PackedInt32Array())
	var m := root.get_local_mouse_position()
	for k in mini(4, mini(cd.size(), ranks.size())):
		if _cd_prev[k] > 0.0 and cd[k] <= 0.0 and ranks[k] > 0:
			_ready_t[k] = 1.0
		_cd_prev[k] = cd[k]
		var hot := (rects.get("ability%d" % k, Rect2()) as Rect2).has_point(m)
		_lift[k] = move_toward(_lift[k], 1.0 if hot else 0.0, dt * 9.0)
	var icd: PackedFloat32Array = st.get("item_cd", PackedFloat32Array())
	for j in mini(_item_cd_prev.size(), icd.size()):
		if _item_cd_prev[j] > 0.0 and icd[j] <= 0.0:
			_item_ready_t[j] = 1.0
		_item_cd_prev[j] = icd[j]
	for s in 6:
		var hot := (rects.get("inv%d" % s, Rect2()) as Rect2).has_point(m)
		_inv_lift[s] = move_toward(_inv_lift[s], 1.0 if hot else 0.0, dt * 9.0)
	_track_status(effects(st), _status_max)

## The effects on the player for the effect row: hero_state()["status"] with Tharvok's
## relics added, the Tide Ember (seconds before it fades) and a Deep Pearl's heal.
static func effects(st: Dictionary) -> Dictionary:
	var s: Dictionary = (st.get("status", {}) as Dictionary).duplicate()
	if st.has("ember"):
		s["ember"] = float(st["ember"])
		s["pearl_t"] = float(st.get("pearl_heal", 0.0))
	return s

static var _relic_times := PackedFloat32Array()

## SimBridge.relic_times() (Tide Ember life, its revive delay, a Deep Pearl's heal), once.
static func relic_times() -> PackedFloat32Array:
	if _relic_times.is_empty():
		_relic_times = SimBridge.relic_times()
	return _relic_times

## Keep in `seen` the most each effect in `status` has shown since it began (a refresh
## starts it again), and forget the ones that ended.
static func _track_status(status: Dictionary, seen: Dictionary) -> void:
	for row: Array in Icons.STATUS:
		var key: String = row[0]
		var v := float(status.get(key, 0.0))
		if v <= 0.0:
			seen.erase(key)
		elif v > float(seen.get(key, 0.0)) + 0.05:
			seen[key] = v

var cpu_ms := 0.0

func _draw_all() -> void:
	var t0 := Perf.start()
	_draw_hud()
	Perf.add_since("hud", t0)
	cpu_ms = lerpf(cpu_ms, Perf.since(t0) / 1000.0, 0.05)

func _draw_hud() -> void:
	if battle == null or battle.stats.is_empty():
		return
	_vp = root.get_viewport_rect().size
	rects.clear()
	_blockers.clear()
	_tooltip = null
	var st: Dictionary = battle.stats
	# Keep the collapse clear even if the player died or had the shop open.
	if _end != 0:
		_modal()
		return
	if battle.finale_t >= 0.0:
		_top_bar()
		_banner()
		return
	_danger(st)
	var t := Perf.start()
	_top_bar()
	Perf.add_since("hud/top", t)
	t = Perf.start()
	_kill_feed()
	Perf.add_since("hud/feed", t)
	t = Perf.start()
	_minimap()
	_fortify_button()
	Perf.add_since("hud/minimap", t)
	t = Perf.start()
	_inspect()
	Perf.add_since("hud/inspect", t)
	t = Perf.start()
	_console(st)
	_unit_group_chips(st)
	_satchel(st)
	Perf.add_since("hud/console", t)
	t = Perf.start()
	_status_row(st)
	# (under the toasts, so a pick's toast reads over the open tree)
	if battle.talent_panel_open() and not modal():
		_talent_panel(st)
	_messages(st)
	_chat_log()
	Perf.add_since("hud/messages", t)
	if _shop:
		_shop_panel(st)
	_economy(st)
	if _drag_active:
		_draw_drag_overlay(st)
	# Keep a hovered slot's description above toasts, status chips and the shop.
	if _tooltip != null and not _drag_active:
		_tooltip.draw(root)
	# (a Tide Ember revive is no death: its recap would be the last one's)
	if float(st["hp"]) <= 0.0 and _end == 0 and not st.get("ember_reviving", false):
		_death_recap(st)
	_banner()
	if battle.scoreboard and not modal():
		_scoreboard()
	if battle.chat_wheel_open and not modal():
		_chat_wheel()
	if modal():
		_modal()
	if _warm:
		_warm_fonts()

# ------------------------------------------------------------------ pieces

func _danger(st: Dictionary) -> void:
	var w := _warning(st)
	if w == "":
		return
	var a := 0.32 + 0.16 * sin(_t * 6.0)
	var c := Color(Defs.TEAM[1], a)
	for k in 6:
		var g := float(k) * 6.0
		root.draw_rect(Rect2(Vector2(g, g), _vp - Vector2(g, g) * 2.0), Color(c, a * (1.0 - k / 6.0)), false, 6.0)

func _warning(st: Dictionary) -> String:
	if float(st["hp"]) <= 0.0 or _end != 0:
		return ""
	var me := battle.me_pos()
	# the enemy fountain burns only within its burn radius (its 550 heal ring is harmless)
	var foe := 1 - Defs.me_team
	var enemy_fountain: Vector2 = _fountains[foe] if _fountains.size() == 2 else SimBridge.fountain(foe)
	var burn_r := _fountain_burn_r if _fountains.size() == 2 else SimBridge.fountain_burn_radius()
	if me.distance_to(enemy_fountain) <= burn_r:
		return "Enemy fountain    •    Leave the red zone"
	if battle.last_lock >= 0:
		var k := int(battle.cur[battle.last_lock * Defs.U_STRIDE + Defs.U_KIND])
		return ("Tower" if k == Defs.K_TOWER else "Core") + " targeting you    •    Retreat"
	if float(st["hp"]) / maxf(float(st["max_hp"]), 1.0) < 0.3:
		return "Low health    •    %s to walk home" % Settings.label_for("home")
	return ""

func _top_bar() -> void:
	var cx := _vp.x * 0.5
	var r := Rect2(cx - 190, -6, 380, 72)
	Ui.frame(root, r)
	var sc := battle.bridge.score()
	Ui.mid(root, str(sc[0]), cx - 118, 48, 38, Defs.TEAM[0], Ui.display(), 4)
	Ui.mid(root, str(sc[1]), cx + 118, 48, 38, Defs.TEAM[1], Ui.display(), 4)
	Ui.mid(root, Defs.clock(battle.bridge.time()), cx, 40, 26, Defs.LIGHT, Ui.bold())
	Ui.mid(root, "Dawn  ·  Dusk", cx, 58, 12, Defs.SOFT)
	rects["topbar"] = top_rect(_vp)
	_top_heroes()
	# left: personal tally + compact Settings gear button
	var st: Dictionary = battle.stats
	var l := Rect2(14, 12, 330, 44)
	Ui.panel(root, l, Defs.INK, Color(Defs.SOFT, 0.4))
	Ui.fit(root, "%d / %d / %d    •    %d / %d LH / DN    •    Tab" % [st["kills"], st["deaths"], st.get("assists", 0), st["cs"], st["denies"]], l.get_center().x, l.position.y + 29, 18, Defs.LIGHT, 312)
	var sr := Rect2(l.end.x + 8, 12, 44, 44)
	rects["settings_btn"] = sr
	var shot := sr.has_point(root.get_local_mouse_position())
	Ui.panel(root, sr, Defs.SLATE_HI if shot else Defs.INK, Defs.GOLD if shot else Color(Defs.GOLD, 0.5), 6, 2 if shot else 1, false)
	_draw_gear_icon(sr.get_center(), 9.0, Defs.GOLD if shot else Defs.LIGHT)
	if shot and not modal():
		_tooltip = _small_tip("Settings    •    Hotkeys, gameplay, audio & video", sr)
	var y := 82.0
	if battle.bridge.practice():
		Ui.text(root, "Practice", Vector2(22, y), 18, Defs.GOLD, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 3)
		y += 26
	if battle.audio and battle.audio.muted:
		Ui.text(root, "Muted   [M]", Vector2(22, y), 18, Defs.LIGHT, null, HORIZONTAL_ALIGNMENT_LEFT, -1, 3)
	# right: pause button
	var p := Rect2(_vp.x - 136, 12, 122, 44)
	_button(p, "II    Esc", "pause_btn", false, 18)
	if follow_button_shown():
		_button(Rect2(cx - 130, 80, 260, 40), "Follow hero    •    %s" % Settings.label_for("select_hero"), "follow_btn", false, 17)

func _draw_gear_icon(c: Vector2, r: float, col: Color) -> void:
	for k in 8:
		var a := TAU * float(k) / 8.0
		var dir := Vector2(cos(a), sin(a))
		root.draw_line(c + dir * (r * 0.72), c + dir * (r * 1.25), col, 3.0, true)
	root.draw_arc(c, r * 0.78, 0.0, TAU, 24, col, 2.8, true)
	root.draw_circle(c, r * 0.34, Defs.INK)
	root.draw_arc(c, r * 0.34, 0.0, TAU, 16, col, 1.5, true)

## Five portraits a side flanking the clock: each hero's face over a health strip; dead
## heroes darken under their respawn timer, the player's slot is framed in gold and the
## inspected hero's in white.
func _top_heroes() -> void:
	var cur := battle.cur
	var stride := Defs.U_STRIDE
	var mine := int(cur[Defs.me_row + Defs.U_TEAM])
	var seen := [0, 0]
	for i in mini(10, cur.size() / stride):
		var b := i * stride
		var team := int(cur[b + Defs.U_TEAM]) & 1
		var k: int = seen[team]
		seen[team] = k + 1
		if k >= 5:
			continue
		var r := top_slot(_vp, team, k)
		rects["top_hero%d" % i] = r
		root.draw_rect(r.grow(2), Color(0, 0, 0, 0.9))
		_hero_badge(r, int(cur[b + Defs.U_HERO]), team)
		var strip := Rect2(r.position.x, r.end.y + 3, r.size.x, 5)
		if cur[b + Defs.U_HP] <= 0.0:
			root.draw_rect(r, Color(0.06, 0.0, 0.0, 0.68))
			Ui.mid(root, "%d" % ceili(cur[b + Defs.U_RESP]), r.get_center().x, r.get_center().y + 11, 28, Defs.LIGHT, Ui.display(), 4)
			root.draw_rect(strip, Color(0.04, 0.06, 0.08, 0.9))
		elif int(cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
			root.draw_rect(r, Color(0.02, 0.03, 0.05, 0.4))
			root.draw_rect(strip, Color(0.04, 0.06, 0.08, 0.9))
		else:
			var hp := clampf(cur[b + Defs.U_HP] / maxf(cur[b + Defs.U_MHP], 1.0), 0.0, 1.0)
			Ui.bar(root, strip, hp, Color8(46, 160, 92) if team == mine else Color8(206, 62, 58))
		var edge := Color(Defs.TEAM[team], 0.85)
		if i == Defs.me:
			edge = Defs.GOLD
		elif i == battle.selected:
			edge = Color.WHITE
		root.draw_rect(r, edge, false, 2.0)
		if i != Defs.me and cur[b + Defs.U_HP] > 0.0 and battle.ping_responders.has(i):
			var pip := Vector2(r.position.x + 8, r.position.y + 8)
			root.draw_circle(pip, 6.0, Color(0.02, 0.05, 0.07, 0.9))
			root.draw_circle(pip, 4.2, Defs.GOLD)
		if holds_ember(i):
			ember_mark(Vector2(r.end.x - 7, r.position.y + 7), 7.0)

## Hero `i` carries a Tide Ember (which hero holds one is public, as Tharvok's fall is).
func holds_ember(i: int) -> bool:
	var e: PackedFloat32Array = battle.jungle.get("embers", PackedFloat32Array())
	return i >= 0 and i < e.size() and e[i] > 0.0

## A hero's face in `r`: its rendered head (Portrait.head) over the hero's accent colour,
## or the name's initial until a head exists (headless runs never render one).
func _hero_badge(r: Rect2, h: int, team: int) -> void:
	h = posmod(h, Defs.HEROES.size())
	var top := Defs.ACCENT[h].darkened(0.55)
	var low := Color(0.04, 0.06, 0.08)
	root.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]),
		PackedColorArray([top, top, low, low]))
	var tex := Portrait.head(h, team)
	if tex:
		root.draw_texture_rect(tex, r, false)
	else:
		Ui.mid(root, Defs.HEROES[h].left(1), r.get_center().x, r.get_center().y + 11, 30, Defs.ACCENT[h].lightened(0.3), Ui.display(), 3)

func _kill_feed() -> void:
	if _shop:
		return
	var stamp := battle.bridge.event_stamp()
	if stamp != _feed_stamp:
		_feed_stamp = stamp
		_feed = battle.bridge.events()
	var ev := _feed
	var now := battle.bridge.time()
	var y := 74.0
	var shown := 0
	for k in range(ev.size() - 1, -1, -1):
		var e: Array = ev[k]
		if now - float(e[0]) > 7.0 or shown >= 4:
			break
		# opaque rows, names in their team's colour; a row fades only in its last 0.6 s
		var a := 1.0 - smoothstep(6.4, 7.0, now - float(e[0]))
		var r := Rect2(_vp.x - 470, y, 456, 34)
		var fr: Array = _feed_runs(String(e[1]))
		var runs: Array = fr[0]
		var accent := Defs.SOFT
		for run in runs:
			if run[2]:
				accent = run[1]
				break
		Ui.panel(root, r, Color(Defs.INK, 0.97 * a), Color(accent, 0.55 * a), 4, 1, false)
		root.draw_rect(Rect2(r.position.x + 1, r.position.y + 1, 4, r.size.y - 2), Color(accent, a))
		if float(fr[1]) > 430.0:
			Ui.fit(root, String(e[1]), r.get_center().x, r.position.y + 23, 17, Color(Defs.LIGHT, a), 430)
		else:
			var x := r.get_center().x - float(fr[1]) * 0.5
			for run in runs:
				Ui.text(root, run[0], Vector2(x, r.position.y + 23), 17, Color(run[1], a), Ui.bold() if run[2] else null, HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
				x += float(run[3])
		y += 39
		shown += 1

static var _feed_re: RegEx
var _feed_cache := {}   # kill-feed line -> [runs, total width]

## A kill-feed line as runs of [text, colour, bold, width]: "Windra (Dawn) slew Mogrul
## (Dusk)" shows the two names bold in their team colours around a plain "slew"; a bare
## "Dawn" or "Dusk" is coloured too.
func _feed_runs(text: String) -> Array:
	if _feed_cache.has(text):
		return _feed_cache[text]
	if _feed_re == null:
		_feed_re = RegEx.create_from_string("([A-Z][A-Za-z']*) \\((Dawn|Dusk)\\)|\\b(Dawn|Dusk)\\b")
	var runs: Array = []
	var at := 0
	for m in _feed_re.search_all(text):
		if m.get_start() > at:
			runs.append([text.substr(at, m.get_start() - at), Defs.LIGHT, false])
		var named := m.get_string(1) != ""
		var side := m.get_string(2) if named else m.get_string(3)
		runs.append([m.get_string(1) if named else side, Defs.TEAM[0 if side == "Dawn" else 1].lightened(0.15), true])
		at = m.get_end()
	if at < text.length():
		runs.append([text.substr(at), Defs.LIGHT, false])
	var total := 0.0
	for run in runs:
		run.append(Ui.width_of(run[0], 17, Ui.bold() if run[2] else null))
		total += run[3]
	var out := [runs, total]
	_feed_cache[text] = out
	return out

## The radius the minimap draws round team `t`'s fountain for a player of `me_team`:
## the healing ring for our own, the burn radius (the zone that hurts) for the enemy's.
static func minimap_fountain_radius(t: int, me_team: int) -> float:
	return SimBridge.fountain_radius() if t == me_team else SimBridge.fountain_burn_radius()

func _minimap() -> void:
	var r := _map_rect()
	rects["minimap"] = r
	Ui.frame(root, r.grow(8))
	if minimap_tex:
		root.draw_texture_rect(minimap_tex, r, false)
	else:
		root.draw_rect(r, Color(0.12, 0.2, 0.12))
	Fog.minimap(root, r)  # fog of war over the map (fog.gd)
	# fountains: our healing ring faintly; the enemy's burning ring, the one that hurts
	var me_team := int(battle.cur[Defs.me_row + Defs.U_TEAM]) if not battle.cur.is_empty() else 0
	for t in 2:
		var f := _to_map(_fountains[t] if _fountains.size() == 2 else SimBridge.fountain(t))
		var ring_r := (_fountain_r if t == me_team else _fountain_burn_r) if _fountains.size() == 2 else minimap_fountain_radius(t, me_team)
		var fr := ring_r / Defs.SIZE * r.size.x
		if t == me_team:
			root.draw_circle(f, fr, Color(Defs.TEAM[t], 0.18))
		else:
			root.draw_circle(f, fr, Color(Defs.TEAM[t], 0.35))
			root.draw_arc(f, fr, 0, TAU, 24, Color(Defs.TEAM[t].lightened(0.3), 0.9), 1.5, true)
	_mm_shrine()
	_mm_jungle()
	_mm_shops()
	var cur := battle.cur
	var st := Defs.U_STRIDE
	var n := cur.size() / st
	# structures, creeps, then heroes on top: one pass draws structures and sorts the rest
	_mm_creeps.clear()
	_mm_heroes.clear()
	for i in n:
		var b := i * st
		if not minimap_shows(cur, b):
			continue
		var kind := int(cur[b + Defs.U_KIND])
		if kind == Defs.K_TOWER or kind == Defs.K_CORE:
			_mm_keep(_to_map(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y])), int(cur[b + Defs.U_TEAM]) & 1, kind == Defs.K_CORE)
		elif kind == Defs.K_MELEE or kind == Defs.K_RANGED or kind == Defs.K_NEUTRAL:
			_mm_creeps.append(i)
		elif kind == Defs.K_HERO:
			# the player's own disc first: drawn last, on top
			if i == Defs.me:
				_mm_heroes.insert(0, i)
			else:
				_mm_heroes.append(i)
		elif kind == Defs.K_WARD:
			# a ward: a small eye diamond in the team's colour
			var wp := _to_map(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]))
			var wc: Color = Defs.TEAM[int(cur[b + Defs.U_TEAM])].lightened(0.35)
			root.draw_colored_polygon(PackedVector2Array([wp + Vector2(0, -5), wp + Vector2(4, 0), wp + Vector2(0, 5), wp + Vector2(-4, 0)]), Color(0, 0, 0, 0.85))
			root.draw_colored_polygon(PackedVector2Array([wp + Vector2(0, -3.5), wp + Vector2(2.6, 0), wp + Vector2(0, 3.5), wp + Vector2(-2.6, 0)]), wc)
		elif kind == Defs.K_COURIER:
			# couriers: only your own team's, and an ally's only once it leaves its spot at
			# the fountain (five wait there side by side); yours in gold and a size larger
			var team := int(cur[b + Defs.U_TEAM])
			var whose := int(cur[b + Defs.U_OWNER])
			var cp := Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y])
			if team != me_team:
				continue
			if whose != Defs.me and whose >= 0 and whose < _courier_homes.size() and cp.distance_to(_courier_homes[whose]) < 90.0:
				continue
			var p := _to_map(cp)
			var big := 6.0 if whose == Defs.me else 4.5
			var d := PackedVector2Array([p + Vector2(0, -big), p + Vector2(big * 0.83, 0), p + Vector2(0, big), p + Vector2(-big * 0.83, 0)])
			root.draw_colored_polygon(d, Color(0, 0, 0, 0.9))
			var inner := big - 1.5
			var e := PackedVector2Array([p + Vector2(0, -inner), p + Vector2(inner * 0.78, 0), p + Vector2(0, inner), p + Vector2(-inner * 0.78, 0)])
			root.draw_colored_polygon(e, Defs.GOLD if whose == Defs.me else Defs.TEAM[team].lightened(0.25))
	for i in _mm_creeps:
		var b := i * st
		var p := _to_map(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]))
		root.draw_rect(Rect2(p - Vector2(2, 2), Vector2(4, 4)), Defs.TEAM[int(cur[b + Defs.U_TEAM])])
	# heroes as portrait discs, the player's last so it stays on top
	for k in range(_mm_heroes.size() - 1, -1, -1):
		var i := _mm_heroes[k]
		var b := i * st
		_mm_hero(_to_map(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y])), int(cur[b + Defs.U_HERO]), int(cur[b + Defs.U_TEAM]) & 1, i == Defs.me)
	_mm_teleports(me_team)
	for pg in minimap_ping_rings():
		var p := _to_map(pg[0])
		var age: float = pg[1]
		var col: Color = pg[2]
		var life: float = maxf(float(pg[3]), 0.1)
		var fade := 1.0 - smoothstep(0.75, 1.0, age / life)
		for k in 2:
			var tt := fmod(age + k * 0.5, 1.0)
			root.draw_arc(p, 6.0 + tt * 26.0, 0, TAU, 32, Color(col, (1.0 - tt) * fade), 2.5, true)
	# camera frame
	var q := battle.rig.frustum_quad()
	var pts := PackedVector2Array()
	for v in q:
		var mp := _to_map(v)
		mp.x = clampf(mp.x, r.position.x, r.end.x)
		mp.y = clampf(mp.y, r.position.y, r.end.y)
		pts.append(mp)
	if pts.size() == 4:
		pts.append(pts[0])
		root.draw_polyline(pts, Color(1, 1, 1, 0.85), 1.5, true)

## The team's Fortify button beside the minimap (a click or the fortify key, J): a shield
## with its keycap, a slow gold pulse while ready, a cooldown sweep with M:SS while it
## recharges, and a bright rim with the seconds left while the team's structures are
## Fortified (battle.fortify_st, read once a sim tick).
func _fortify_button() -> void:
	var r := fortify_rect(_vp)
	rects["fortify_btn"] = r
	var fs: Dictionary = battle.fortify_st
	var left := float(fs.get("left", 0.0))
	var cd := float(fs.get("cd", 0.0))
	var full_cd := maxf(float(fs.get("cooldown", 300.0)), 1.0)
	var active := left > 0.0
	var ready := not active and cd <= 0.0
	var m := root.get_local_mouse_position()
	var hot := r.has_point(m)
	var c := r.get_center()
	if active:
		Icons.draw_glow(root, r, Color(Defs.GOLD.lightened(0.25), 0.55 + 0.25 * sin(_t * 8.0)), 1.28)
	elif ready:
		var pulse := 0.55 + 0.45 * sin(_t * 3.2)
		Icons.draw_glow(root, r, Color(Defs.GOLD, 0.22 * pulse + (0.15 if hot else 0.0)), 1.15)
	var bg := Color(0.22, 0.16, 0.05, 0.96) if active else (Defs.SLATE_HI if (hot and ready) else Defs.INK)
	var border := Defs.GOLD.lightened(0.28) if active else (Defs.GOLD if ready else Color(Defs.SOFT, 0.4))
	Ui.panel(root, r, bg, border, 6, 2 if (active or ready) else 1, false)
	if ready:
		# the ready pulse rides on top: a panel colour that changed every frame would build
		# a new panel style and carving every frame (and flush Ui's carving cache)
		root.draw_rect(r.grow(1.0), Color(Defs.GOLD.lightened(0.2), 0.2 + 0.3 * (0.5 + 0.5 * sin(_t * 3.2))), false, 1.5)
	# ornate shield glyph
	var sh_col := Defs.GOLD.lightened(0.3) if active else (Defs.GOLD if ready else Color(Defs.SOFT, 0.5))
	Ui.glyph(root, "shield", c + Vector2(0, 1.0), 16.5, sh_col, Color(Defs.LIGHT, 0.65 if (active or ready) else 0.25))
	if cd > 0.0 and not active:
		Icons.draw_sweep(root, r, clampf(cd / full_cd, 0.0, 1.0), Color(0.03, 0.05, 0.08, 0.72))
		var secs_i := ceili(cd)
		Ui.mid(root, "%d:%02d" % [secs_i / 60, secs_i % 60], c.x, c.y + 6.0, 15, Color.WHITE, Ui.bold(), 3)
	elif active:
		Ui.mid(root, "%.1f" % left, c.x, c.y + 6.0, 17, Color.WHITE, Ui.bold(), 3)
	# keycap badge
	var key := Rect2(r.position + Vector2(2, 2), Vector2(17, 16))
	root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.86))
	root.draw_rect(key, Color(Defs.GOLD, 0.6 if (ready or active) else 0.3), false, 1.0)
	Ui.fit(root, Settings.label_for("fortify"), key.get_center().x, key.end.y - 3.5, 11, Defs.LIGHT if (ready or active) else Defs.SOFT, key.size.x - 2, Ui.bold())
	if hot and not modal():
		var state_s := "Active    •    %.1f s left" % left if active else ("Ready" if ready else "Ready in %d:%02d" % [ceili(cd) / 60, ceili(cd) % 60])
		_tooltip = _small_tip("Fortify (%s)    •    %s    •    Your towers, core and lane creeps take no damage for 5 s" % [
			Settings.label_for("fortify"), state_s], r)

## Nearest allied tower (or fountain) sim position for a teleport landing at `land`, or the
## explicitly selected `struct_i` unit index when aiming.
func _tp_anchor_sim(me_team: int, land: Vector2, struct_i := -2) -> Vector2:
	var cur := battle.cur
	var st := Defs.U_STRIDE
	if struct_i >= 0 and struct_i * st + Defs.U_Y < cur.size():
		return Vector2(cur[struct_i * st + Defs.U_X], cur[struct_i * st + Defs.U_Y])
	var home: Vector2 = _fountains[me_team] if _fountains.size() == 2 else SimBridge.fountain(me_team)
	if struct_i == -1:
		return home
	var best := home
	var best_d := land.distance_to(home)
	for i in range(10, cur.size() / st):
		var b := i * st
		if cur[b + Defs.U_HP] <= 0.0 or int(cur[b + Defs.U_TEAM]) != me_team:
			continue
		if int(cur[b + Defs.U_KIND]) != Defs.K_TOWER:
			continue
		var tp := Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y])
		var d := land.distance_to(tp)
		if d < best_d:
			best_d = d
			best = tp
	return best

## The Lodestar Scroll's minimap feedback targets right now (used by _mm_teleports and probes):
## when aiming T, the selected tower/fountain and snapped landing; when channeling, active
## visible teleport landings.
func minimap_tp_targets() -> Dictionary:
	var out := {"aiming": false, "too_close": false, "tower": Vector2.INF, "landing": Vector2.INF, "channeling": []}
	if battle == null or battle.cur.is_empty():
		return out
	var me_team := int(battle.cur[Defs.me_row + Defs.U_TEAM])
	if battle.aim_tp and not battle.aim_plan.is_empty() and battle.aim_plan.has("dest"):
		var dest: Vector2 = battle.aim_plan["dest"]
		out["aiming"] = true
		out["too_close"] = bool(battle.aim_plan.get("too_close", false))
		out["landing"] = dest
		out["tower"] = _tp_anchor_sim(me_team, dest, int(battle.aim_plan.get("structure", -1)))
	var tps := battle.teleports
	if tps.is_empty() and battle.finale_t < 0.0 and battle.bridge != null:
		tps = battle.bridge.teleports()
	var list: Array = []
	for k in tps.size() / 5:
		var b := k * 5
		var land := Vector2(tps[b + 2], tps[b + 3])
		var hero_i := int(tps[b])
		var entry := {
			"hero": hero_i,
			"team": clampi(int(tps[b + 1]), 0, 1),
			"landing": land,
			"left": float(tps[b + 4]),
			"tower": _tp_anchor_sim(me_team, land) if hero_i == Defs.me else Vector2.INF,
		}
		list.append(entry)
	out["channeling"] = list
	return out

## Draw the selected tower and snapped TP landing spot on the minimap while aiming and
## channeling T, plus any other teleports Dawn sees.
func _mm_teleports(me_team: int) -> void:
	var info := minimap_tp_targets()
	var me_m := _to_map(battle.me_pos()) if not battle.cur.is_empty() else Vector2.ZERO
	var pulse := 0.65 + 0.35 * sin(_t * 7.0)
	if bool(info["aiming"]):
		var col: Color = Color(0.62, 0.66, 0.72) if bool(info["too_close"]) else Battle.TP_COL
		var tm := _to_map(info["tower"] as Vector2)
		var lm := _to_map(info["landing"] as Vector2)
		root.draw_line(me_m, lm, Color(col, 0.45), 1.5, true)
		root.draw_arc(tm, 11.5, 0, TAU, 28, Color(col, 0.9 * pulse), 2.2, true)
		root.draw_circle(lm, 4.5, Color(0, 0, 0, 0.85))
		root.draw_circle(lm, 3.0, col)
		root.draw_arc(lm, 7.0 + 3.0 * pulse, 0, TAU, 24, Color(col, 0.95), 2.0, true)
	for tp: Dictionary in info["channeling"]:
		var hero_i := int(tp["hero"])
		var team := int(tp["team"])
		var lm := _to_map(tp["landing"] as Vector2)
		var frac := clampf(float(tp["left"]) / maxf(battle.tp_channel, 0.1), 0.0, 1.0)
		var col: Color = Battle.TP_COL if hero_i == Defs.me else Defs.TEAM[team].lightened(0.35)
		if hero_i == Defs.me:
			var tw: Vector2 = tp["tower"]
			if tw != Vector2.INF:
				root.draw_arc(_to_map(tw), 11.5, 0, TAU, 28, Color(col, 0.85), 2.0, true)
			root.draw_line(me_m, lm, Color(col, 0.6), 1.6, true)
		root.draw_arc(lm, 5.5 + 13.0 * frac, 0, TAU, 28, Color(col, 0.95), 2.2, true)
		root.draw_circle(lm, 4.2, Color(0, 0, 0, 0.85))
		root.draw_circle(lm, 2.8, col)

const MM_HERO_R := 11.0
const DISC_N := 20
static var _disc := PackedVector2Array()
static var _disc_dir := PackedVector2Array()
static var _disc_uv := PackedVector2Array()
static var _white := PackedColorArray([Color.WHITE])

## A hero on the minimap: its rendered face (Portrait.head) in a disc ringed in its team's
## colour, gold for the player; a dot in the hero's colour until faces exist (headless).
func _mm_hero(p: Vector2, h: int, team: int, me: bool) -> void:
	var rad := MM_HERO_R + (1.0 if me else 0.0)
	root.draw_circle(p + Vector2(0, 1.5), rad + 2.5, Color(0, 0, 0, 0.5))
	root.draw_circle(p, rad + 2.0, Color(0, 0, 0, 0.92))
	root.draw_circle(p, rad + 0.5, Defs.GOLD if me else Defs.TEAM[team].lightened(0.1))
	var inner := rad - 1.6
	root.draw_circle(p, inner, Defs.TEAM_DEEP[team].darkened(0.35))
	var tex := Portrait.head(posmod(h, Defs.HEROES.size()), team)
	if tex == null:
		root.draw_circle(p, inner * 0.55, Defs.ACCENT[posmod(h, Defs.HEROES.size())])
		return
	if _disc_dir.is_empty():
		_disc.resize(DISC_N)
		for k in DISC_N:
			var a := TAU * k / DISC_N
			_disc_dir.append(Vector2(cos(a), sin(a)))
			# the face sits in the middle of the 132 x 100 head render, a little high
			_disc_uv.append(Vector2(0.5 + cos(a) * 0.33, 0.44 + sin(a) * 0.43))
	for k in DISC_N:
		_disc[k] = p + _disc_dir[k] * inner
	root.draw_polygon(_disc, _white, _disc_uv, tex)

## A tower (or, larger, a core) on the minimap: a crenellated keep in its team's colour.
func _mm_keep(p: Vector2, team: int, core: bool) -> void:
	var col: Color = Defs.TEAM[team]
	var w := 13.0 if core else 9.0
	var h := 10.0 if core else 8.0
	var merlons := 4 if core else 3
	var mw := (w - (merlons - 1)) / merlons
	var top := p.y - h * 0.5
	root.draw_rect(Rect2(p.x - w * 0.5 - 1.5, top - 4.5, w + 3.0, h + 6.0), Color(0, 0, 0, 0.9))
	root.draw_rect(Rect2(p.x - w * 0.5, top, w, h), col.darkened(0.12))
	root.draw_rect(Rect2(p.x - w * 0.5, top, w, 1.5), col.lightened(0.35))
	for k in merlons:
		root.draw_rect(Rect2(p.x - w * 0.5 + k * (mw + 1.0), top - 3.0, mw, 3.0), col.lightened(0.12))
	if core:
		root.draw_rect(Rect2(p.x - 1.5, p.y + 0.5, 3.0, h * 0.5 - 0.5), Color(0, 0, 0, 0.75))

## The jungle on the minimap: each camp's emblem, its creature in a ring of the jungle's
## ochre (gold for the elder camps), sized by the camp, greyed once Dawn knows it is
## empty; and Tharvok's on his pit, bright while he is up as far as Dawn knows, greyed
## and crossed while he is down, both faded when nobody has looked into the pit lately.
const MM_CAMP_R: Array[float] = [5.5, 6.0, 7.0, 8.0]
const MM_PIT_R := 8.5

func _mm_jungle() -> void:
	var j: Dictionary = battle.jungle
	if j.is_empty():
		return
	var camps: PackedFloat32Array = j["camps"]
	for b in range(0, camps.size(), 5):
		var kind := clampi(int(camps[b + 2]), 0, Icons.CAMP_EMBLEMS - 1)
		Icons.draw_emblem(root, _to_map(Vector2(camps[b], camps[b + 1])), MM_CAMP_R[kind], kind,
			camp_ring(kind), camps[b + 4] <= 0.5)
	var pit := _to_map(j["pit"])
	var fresh: bool = j["boss_visible"] or battle.bridge.time() - float(j["boss_seen"]) < 30.0
	var a := 1.0 if fresh else 0.55
	var up := bool(j["boss_up"])
	Icons.draw_emblem(root, pit, MM_PIT_R, Icons.BOSS_EMBLEM, Defs.BOSS_C, not up, a)
	if not up:
		var k := MM_PIT_R * 0.5
		root.draw_line(pit + Vector2(-k, -k), pit + Vector2(k, k), Color(Defs.SOFT, a * 0.85), 1.5, true)
		root.draw_line(pit + Vector2(k, -k), pit + Vector2(-k, k), Color(Defs.SOFT, a * 0.85), 1.5, true)

## A camp emblem's ring: the jungle's ochre, gold round the elder camps.
static func camp_ring(kind: int) -> Color:
	return Defs.GOLD if kind >= 3 else Defs.TEAM[Defs.NEUTRAL]

## The side and hidden shops on the minimap (SimBridge.shop_sites): a small coin, teal
## for a side shop and violet for a hidden one.
func _mm_shops() -> void:
	for j in _sites.size() / 3:
		var p := _to_map(Vector2(_sites[j * 3 + 1], _sites[j * 3 + 2]))
		var c: Color = HIDDEN_C if _sites[j * 3] > 1.5 else SIDE_C
		root.draw_circle(p, 5.5, Color(0, 0, 0, 0.85))
		root.draw_circle(p, 4.0, c)
		root.draw_circle(p, 1.6, Color(0.05, 0.06, 0.08))

## The Gloamwell on the minimap: a gem at its spot while it stands, with the claim Dawn
## sees building as an arc around it, and a faint ring in the seconds before it rises.
func _mm_shrine() -> void:
	var sh: Dictionary = battle.shrine
	if sh.is_empty():
		return
	var active: bool = sh["active"]
	if not active and float(sh["next"]) > Battle.SHRINE_WARN:
		return
	var p := _to_map(Vector2(sh["x"], sh["y"]))
	var s := 8.0
	if not active:
		root.draw_arc(p, s, 0, TAU, 20, Color(Battle.SHRINE_COL, 0.6), 2.0, true)
		return
	var pulse := 0.8 + 0.2 * sin(_t * 5.0)
	var gem := func(k: float) -> PackedVector2Array:
		return PackedVector2Array([p + Vector2(0, -k), p + Vector2(k, 0), p + Vector2(0, k), p + Vector2(-k, 0)])
	root.draw_colored_polygon(gem.call(s + 2.0), Color(0, 0, 0, 0.9))
	root.draw_colored_polygon(gem.call(s), Color(Battle.SHRINE_COL, pulse))
	var need := maxf(float(sh["claim_time"]), 0.1)
	for t in 2:
		var c := float(sh["claim"]) if t == 0 else float(sh["enemy_claim"])
		if c > 0.0:
			# (the claims are the player's side's and the enemy's, whichever those are)
			root.draw_arc(p, s + 5.0 + 3.0 * t, -PI * 0.5, -PI * 0.5 + TAU * clampf(c / need, 0.0, 1.0), 20, Defs.TEAM[Defs.me_team if t == 0 else 1 - Defs.me_team], 2.5, true)

## The inspect panel for the unit a left click selected (Battle.selected), above the
## minimap: face or emblem, name, level, health and mana, damage, armour, attack and move
## speed, and what holds it (stunned, respawning, protected by a tower ...).
func _inspect() -> void:
	var i := battle.selected
	if i < 0 or _end != 0:
		return
	var u: Dictionary = battle.bridge.unit_info(i)
	if u.is_empty():
		return
	var r := inspect_rect(_vp)
	rects["inspect"] = r
	# Dawn, Dusk, or the jungle's creatures and Tharvok (Defs.NEUTRAL)
	var team := clampi(int(u["team"]), 0, Defs.NEUTRAL)
	var kind := int(u["kind"])
	var mine := team == int(battle.cur[Defs.me_row + Defs.U_TEAM])
	Ui.panel(root, r, Color(Defs.INK, 0.96), Color(Defs.TEAM[team], 0.8), 6, 2)
	var badge := Rect2(r.position.x + 14, r.position.y + 14, 80, 60)
	root.draw_rect(badge.grow(2), Color(0, 0, 0, 0.9))
	if kind == Defs.K_HERO:
		_hero_badge(badge, int(u["hero"]), team)
	elif kind == Defs.K_BOSS:
		root.draw_rect(badge, Color(0.03, 0.1, 0.12))
		Ui.glyph(root, "quake", badge.get_center(), 24.0, Defs.BOSS_C, Color(Defs.LIGHT, 0.5))
	else:
		root.draw_rect(badge, Defs.TEAM_DEEP[team].darkened(0.45))
		Ui.glyph(root, _emblem(kind, int(u["owner"])), badge.get_center(), 22.0, Defs.TEAM[team].lightened(0.25), Color(Defs.LIGHT, 0.5))
	root.draw_rect(badge, Color(Defs.TEAM[team], 0.9), false, 2.0)
	var x1 := badge.end.x + 14
	var w := r.end.x - 14 - x1
	var title := _unit_title(u, kind, team, mine)
	Ui.text(root, title[0], Vector2(x1, r.position.y + 32), 19, Defs.TEAM[team].lightened(0.3), Ui.bold())
	Ui.text(root, title[1], Vector2(x1, r.position.y + 52), 14, Defs.SOFT)
	var hp := float(u["hp"])
	var hr := Rect2(x1, r.position.y + 60, w, 16)
	root.draw_rect(hr.grow(1), Color(0, 0, 0, 0.9))
	var hp_col := Color8(46, 160, 92) if mine else Color8(206, 62, 58)
	if team == Defs.NEUTRAL:
		hp_col = Defs.TEAM[Defs.NEUTRAL].darkened(0.1)
	Ui.bar(root, hr, clampf(hp / maxf(float(u["max_hp"]), 1.0), 0.0, 1.0), hp_col)
	Ui.mid(root, "%d / %d" % [maxf(hp, 0.0), float(u["max_hp"])], hr.get_center().x, hr.end.y - 3, 13, Color.WHITE, Ui.bold(), 2)
	if float(u["max_mana"]) > 0.0:
		var mr := Rect2(x1, r.position.y + 80, w, 7)
		root.draw_rect(mr.grow(1), Color(0, 0, 0, 0.9))
		Ui.bar(root, mr, clampf(float(u["mana"]) / float(u["max_mana"]), 0.0, 1.0), Color8(52, 104, 200))
	var arm := float(u["armor"])
	var cells := [
		["DMG", "%d" % float(u["damage"])],
		["ARM", ("+%d" % roundi(arm)) if arm > 0.0 else "0"],
		["AS", "%d%%" % roundi(float(u["attack_speed"]) * 100.0)],
		["MS", ("%d" % float(u["speed"])) if float(u["speed"]) > 0.0 else "–"],
	]
	var cw := (r.size.x - 28) / 4.0
	for k in 4:
		var cx := r.position.x + 14 + k * cw
		Ui.text(root, cells[k][0], Vector2(cx, r.position.y + 106), 12, Color(Defs.SOFT, 0.85))
		Ui.text(root, cells[k][1], Vector2(cx, r.position.y + 128), 17, Defs.LIGHT, Ui.bold())
	# the effects on it as small icons with their sweeps, then what holds it in words
	if i != _inspect_unit:
		_inspect_unit = i
		_inspect_max.clear()
	var status: Dictionary = u.get("status", {})
	_track_status(status, _inspect_max)
	var ix := r.position.x + 14.0
	var shown := 0
	for row: Array in Icons.STATUS:
		var v := float(status.get(row[0], 0.0))
		if v <= 0.0 or hp <= 0.0 or shown >= 5:
			continue
		_status_icon(Rect2(ix, r.end.y - 31, 22, 22), row, v, _inspect_max, false)
		ix += 27.0
		shown += 1
	var state := _unit_state(u, kind, hp)
	if state[0] != "":
		var x0 := ix + 4.0 if shown > 0 else r.position.x + 12.0
		Ui.fit(root, state[0], (x0 + r.end.x - 12.0) * 0.5, r.end.y - 16, 14, state[1], r.end.x - 12.0 - x0)

## Name and subtitle for the inspect panel.
func _unit_title(u: Dictionary, kind: int, team: int, mine: bool) -> Array:
	var side: String = Defs.TEAM_NAME[team]
	match kind:
		Defs.K_HERO:
			var h := posmod(int(u["hero"]), Defs.HEROES.size())
			return [Defs.HEROES[h], "Level %d    •    %s" % [int(u["level"]), "Ally" if mine else "Enemy"]]
		Defs.K_TOWER:
			var tier_name: String = ["outer", "inner", "base"][clampi(int(u["tier"]), 0, 2)]
			return ["%s %s tower" % [side, tier_name], "Ally" if mine else "Enemy"]
		Defs.K_CORE:
			return ["%s core" % side, "Defend it" if mine else "Destroy it to win"]
		Defs.K_WARD:
			return ["%s Watchlight" % side, "%d s left" % ceili(float(u.get("ward_life", 0.0))) if mine else "Enemy ward    •    Attack it"]
		Defs.K_NEUTRAL:
			var camp: String = u.get("camp", "")
			return [u.get("name", "Wild creature"), "%s    •    %d gold" % [camp if camp != "" else "Jungle", int(u.get("bounty", 0))]]
		Defs.K_BOSS:
			return ["Tharvok", "The Undertide  •  %d g each" % int(u.get("bounty", 0))]
		Defs.K_COURIER:
			var whose := int(u.get("courier_of", -1))
			if whose == Defs.me:
				return ["Your courier", "Carries your stash    •    C sends it, Shift + C calls it home"]
			var hk := battle.bridge.hero_of(whose) if whose >= 0 else -1
			var owner_name: String = Defs.HEROES[hk] if hk >= 0 and hk < Defs.HEROES.size() else side
			return ["%s's courier" % owner_name, "Carries their stash" if mine else "Kill it for a bounty"]
	var owner := int(u["owner"])
	if owner >= 0 and owner < 10:
		var oh := posmod(int(battle.cur[owner * Defs.U_STRIDE + Defs.U_HERO]), Defs.HEROES.size())
		return ["Summon", "Raised by %s" % Defs.HEROES[oh]]
	return ["%s %s creep" % [side, "melee" if kind == Defs.K_MELEE else "ranged"], "Ally" if mine else "Enemy"]

## The emblem glyph for a non-hero unit.
static func _emblem(kind: int, owner: int) -> String:
	if owner >= 0:
		return "tree"
	match kind:
		Defs.K_TOWER:
			return "shield"
		Defs.K_CORE, Defs.K_COURIER:
			return "orb"
		Defs.K_RANGED:
			return "arrow"
		Defs.K_WARD:
			return "orb"
		Defs.K_NEUTRAL:
			return "thorns"
	return "fist"

## The inspect panel's bottom line: respawn, protection or the strongest effect on the
## unit, and its colour ("" when nothing holds it).
func _unit_state(u: Dictionary, kind: int, hp: float) -> Array:
	if hp <= 0.0:
		if kind == Defs.K_HERO:
			return ["Respawning in %d" % ceili(float(u["respawn"])), Defs.TEAM[1].lightened(0.3)]
		return ["Fallen", Defs.SOFT]
	if bool(u["invulnerable"]):
		return ["Protected    •    " + (TOWER_RULE if kind == Defs.K_TOWER else CORE_RULE), Defs.GOLD]
	var s: Dictionary = u["status"]
	var parts := PackedStringArray()
	var col := Defs.LIGHT
	for e in [["stun", "Stunned", Defs.STUN_C], ["taunt", "Taunted", Defs.TAUNT_C], ["hex", "Hexed", Defs.HEX_C],
			["silence", "Silenced", Defs.SILENCE_C], ["root", "Rooted", Defs.ROOT_C], ["grave", "Hallowed Grave", Defs.GRAVE_C],
			["slow", "Slowed", Defs.SLOW_C], ["dot", "Poisoned", Defs.POISON_C], ["mark", "Deathmarked", Defs.BLOOD_C],
			["shield", "Shielded", Color8(140, 200, 255)], ["haste", "Hasted", Defs.GOLD], ["invis", "Hidden", Defs.SILENCE_C],
			["rage", "God's Strength", Defs.BLOOD_C], ["channel", "Channelling", Defs.LIGHT]]:
		if float(s.get(e[0], 0.0)) > 0.0:
			if parts.is_empty():
				col = e[2]
			parts.append(e[1])
			if parts.size() == 3:
				break
	if parts.is_empty() and str(u.get("skill", "")) != "":
		return [str(u["skill"]), Defs.SOFT]
	return ["    •    ".join(parts), col]

func _console(st: Dictionary) -> void:
	var r := console_rect(_vp)
	var cw := r.size.x
	var x0 := r.position.x
	var y0 := r.position.y
	rects["console"] = r
	Ui.frame(root, r, Color(Defs.INK, 0.96))
	var hero: int = battle.hero
	# portrait
	var pr := Rect2(x0 + 14, y0 + 14, 150, 150)
	var bg_top := Defs.ACCENT[hero].darkened(0.55)
	root.draw_polygon(PackedVector2Array([pr.position, Vector2(pr.end.x, pr.position.y), pr.end, Vector2(pr.position.x, pr.end.y)]),
		PackedColorArray([bg_top, bg_top, Color(0.04, 0.06, 0.08), Color(0.04, 0.06, 0.08)]))
	if portrait:
		root.draw_texture_rect(portrait.get_texture(), pr, false)
	if float(st["hp"]) <= 0.0:
		root.draw_rect(pr, Color(0.1, 0.0, 0.0, 0.55))
		Ui.mid(root, "%d" % ceili(float(st["respawn"])), pr.get_center().x, pr.get_center().y + 18, 52, Defs.LIGHT, Ui.display(), 5)
	root.draw_rect(pr, Defs.GOLD_DEEP, false, 2.0)
	if float(st.get("ember", 0.0)) > 0.0:
		ember_mark(Vector2(pr.end.x - 16, pr.position.y + 16), 12.0)
	# level badge with an XP ring
	var bc := Vector2(pr.end.x - 6, pr.end.y - 6)
	var lvl := int(st["level"])
	var max_lvl := SimBridge.max_level()
	var at_cap := lvl >= max_lvl
	var xp_frac := 1.0 if at_cap else clampf(float(st["xp"]) / maxf(float(st["xp_needed"]), 1.0), 0.0, 1.0)
	root.draw_circle(bc, 22, Color(0.03, 0.04, 0.05))
	root.draw_arc(bc, 19, -PI * 0.5, -PI * 0.5 + TAU * xp_frac, 40, Defs.GOLD.lightened(0.15) if at_cap else Defs.GOLD, 4.0, true)
	root.draw_arc(bc, 22, 0, TAU, 40, Defs.GOLD if at_cap else Defs.GOLD_DEEP, 1.5, true)
	Ui.mid(root, str(lvl), bc.x, bc.y + 8, 22, Defs.GOLD if at_cap else Defs.LIGHT, Ui.display())
	# name, bars, stats
	var x1 := x0 + 190
	var title_x := x1 + Ui.width_of(Defs.HEROES[hero], 26, Ui.display()) + 12
	var tbtn := talent_btn_rect(_vp)
	Ui.text(root, Defs.HEROES[hero], Vector2(x1, y0 + 38), 26, Defs.GOLD, Ui.display(), HORIZONTAL_ALIGNMENT_LEFT, -1, 3)
	Ui.text(root, clipped(Defs.TITLES[hero], 15, tbtn.position.x - 6.0 - title_x), Vector2(title_x, y0 + 37), 15, Defs.SOFT)
	_talent_button(st, tbtn)
	var hr := Rect2(x1, y0 + 52, 310, 28)
	root.draw_rect(hr.grow(2), Color(0, 0, 0, 0.9))
	Ui.bar(root, hr, float(st["hp"]) / maxf(float(st["max_hp"]), 1.0), Color8(46, 160, 92))
	Ui.mid(root, "%d / %d" % [maxf(float(st["hp"]), 0.0), float(st["max_hp"])], hr.get_center().x, hr.end.y - 7, 18, Color.WHITE, Ui.bold(), 3)
	var mr := Rect2(x1, y0 + 86, 310, 22)
	root.draw_rect(mr.grow(2), Color(0, 0, 0, 0.9))
	Ui.bar(root, mr, float(st["mana"]) / maxf(float(st["max_mana"]), 1.0), Color8(52, 104, 200))
	Ui.mid(root, "%d / %d" % [float(st["mana"]), float(st["max_mana"])], mr.get_center().x, mr.end.y - 5, 15, Color.WHITE, Ui.bold(), 3)
	var xr := Rect2(x1, y0 + 115, 310, 6)
	Ui.bar(root, xr, xp_frac, Defs.GOLD)
	_stat_grid(st, x1, y0 + 142)
	_abilities(st)
	_items(st, x0 + cw - 222, y0 + 16)
	var m := root.get_local_mouse_position()
	if xr.grow_individual(0, 6, 0, 4).has_point(m) or m.distance_to(bc) < 24.0:
		var s := ("Level %d    •    MAX LEVEL    •    All talents unlocked" % lvl) if at_cap else ("Level %d    •    %d / %d XP" % [lvl, float(st["xp"]), float(st["xp_needed"])])
		var tr := Rect2(x1, y0 - 48, Ui.width_of(s, 16) + 32, 36)
		Ui.panel(root, tr, Defs.INK, Defs.GOLD, 4, 1)
		Ui.text(root, s, tr.position + Vector2(16, 24), 16, Defs.LIGHT)

## Talent Tree emblem button right beside the Q/W/E/R skill bar: shows picked tier branches
## and pulses gold with a "+N" badge whenever unspent talent points are available.
func _talent_button(st: Dictionary, r: Rect2) -> void:
	rects["talent_btn"] = r
	var pts := int(st.get("talent_points", 0))
	var picks: PackedInt32Array = st.get("talents", PackedInt32Array())
	var open := battle.talent_panel_open()
	var m := root.get_local_mouse_position()
	var hot := r.has_point(m)
	var pulse := 0.55 + 0.45 * sin(_t * 4.2)
	if pts > 0 or open:
		Icons.draw_glow(root, r, Color(Defs.GOLD, 0.45 * pulse if pts > 0 else 0.28), 1.2)
	var bg := Color(0.18, 0.14, 0.05, 0.96) if (open or pts > 0) else (Defs.SLATE_HI if hot else Defs.SLATE)
	var border := Defs.GOLD.lightened(0.2) if (pts > 0 or open) else (Defs.GOLD if hot else Color(Defs.GOLD_DEEP, 0.65))
	Ui.panel(root, r, bg, border, 5, 2 if (pts > 0 or open) else 1, false)
	# miniature 4-tier branching tree emblem
	var cx := r.get_center().x + 4.0
	var top_y := r.position.y + 7.0
	var bot_y := r.end.y - 7.0
	root.draw_line(Vector2(cx, top_y), Vector2(cx, bot_y), Color(Defs.GOLD, 0.85 if pts > 0 else 0.55), 1.8, true)
	for tier in 4:
		var ty := lerpf(bot_y - 2.0, top_y + 2.0, float(tier) / 3.0)
		var mask := picks[tier] if tier < picks.size() else 0
		var l_on := (mask & 1) != 0
		var r_on := (mask & 2) != 0
		root.draw_line(Vector2(cx, ty), Vector2(cx - 10.0, ty - 1.5), Defs.GOLD if l_on else Color(Defs.SOFT, 0.45), 2.0 if l_on else 1.2, true)
		root.draw_line(Vector2(cx, ty), Vector2(cx + 10.0, ty - 1.5), Defs.GOLD if r_on else Color(Defs.SOFT, 0.45), 2.0 if r_on else 1.2, true)
		root.draw_circle(Vector2(cx - 10.0, ty - 1.5), 2.4 if l_on else 1.6, Defs.GOLD.lightened(0.25) if l_on else Color(Defs.SOFT, 0.5))
		root.draw_circle(Vector2(cx + 10.0, ty - 1.5), 2.4 if r_on else 1.6, Defs.GOLD.lightened(0.25) if r_on else Color(Defs.SOFT, 0.5))
	# keycap badge
	var key := Rect2(r.position + Vector2(2, 2), Vector2(15, 14))
	root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.86))
	root.draw_rect(key, Color(Defs.GOLD, 0.5), false, 1.0)
	Ui.fit(root, Settings.label_for("talents"), key.get_center().x, key.end.y - 2.5, 10, Defs.LIGHT, key.size.x - 2, Ui.bold())
	# bold "+N" badge whenever talent points are waiting
	if pts > 0:
		var bounce := absf(sin(_t * 3.4)) * 3.5
		var bc := Vector2(r.end.x - 2.0, r.position.y + 1.0 - bounce)
		root.draw_circle(bc, 11.0, Color(0.1, 0.06, 0.01, 0.96))
		root.draw_circle(bc, 9.5, Defs.GOLD.lightened(0.15))
		Ui.mid(root, "+%d" % pts, bc.x, bc.y + 4.5, 13, Defs.INK, Ui.bold())
	if hot and not modal():
		var tip_s := "Talent Tree (%s)    •    %d point%s ready to spend!" % [Settings.label_for("talents"), pts, "" if pts == 1 else "s"] if pts > 0 \
			else "Talent Tree (%s)    •    Click to inspect talents (Lv 10 / 15 / 20 / 25)" % Settings.label_for("talents")
		_tooltip = _small_tip(tip_s, r)

## Interactive 4-row Left/Right Talent Tree popup directly above the Q/W/E/R skill bar.
func _talent_panel(st: Dictionary) -> void:
	var panel := talent_panel_rect(_vp)
	rects["talent_panel"] = panel
	Ui.frame(root, panel, Color(Defs.INK, 0.97))
	var hero_idx: int = battle.hero
	var tree: Array = battle.talent_tree()
	var picks: PackedInt32Array = st.get("talents", PackedInt32Array())
	var lvl := int(st.get("level", 1))
	var pts := int(st.get("talent_points", 0))
	var open_tier := battle._open_talent_tier()
	var m := root.get_local_mouse_position()
	# header
	Ui.text(root, "TALENT TREE", Vector2(panel.position.x + 18.0, panel.position.y + 28.0), 20, Defs.GOLD, Ui.display())
	var name_x := panel.position.x + 18.0 + Ui.width_of("TALENT TREE", 20, Ui.display()) + 14.0
	Ui.text(root, Defs.HEROES[clampi(hero_idx, 0, Defs.HEROES.size() - 1)], Vector2(name_x, panel.position.y + 27.0), 15, Defs.SOFT, Ui.bold())
	var max_lvl := SimBridge.max_level()
	var right_head := ("+%d point%s ready    •    Lv %d / %d" % [pts, "" if pts == 1 else "s", lvl, max_lvl]) if pts > 0 else ("Lv %d / %d" % [lvl, max_lvl])
	Ui.right(root, right_head, panel.end.x - 18.0, panel.position.y + 27.0, 14, Defs.GOLD if pts > 0 else Defs.SOFT, Ui.bold())
	root.draw_line(Vector2(panel.position.x + 14.0, panel.position.y + 38.0), Vector2(panel.end.x - 14.0, panel.position.y + 38.0), Color(Defs.GOLD, 0.3), 1.0)
	# 4 rows: tier 3 (Lv 25) down to tier 0 (Lv 10)
	var cx := panel.get_center().x
	var opt_w := 234.0
	var opt_h := 40.0
	var row_step := 48.0
	var start_y := panel.position.y + 48.0
	var pulse := 0.65 + 0.35 * sin(_t * 4.5)
	for row_idx in 4:
		var tier := 3 - row_idx
		if tier >= tree.size():
			continue
		var entry: Array = tree[tier]
		var req_lv := int(entry[2])
		var mask := picks[tier] if tier < picks.size() else 0
		var y := start_y + float(row_idx) * row_step
		# centre level medallion
		var mc := Vector2(cx, y + opt_h * 0.5)
		var unlocked := lvl >= req_lv
		root.draw_circle(mc, 17.5, Color(0.04, 0.06, 0.08, 0.96))
		root.draw_arc(mc, 17.5, 0.0, TAU, 24, Defs.GOLD if unlocked else Color(Defs.SOFT, 0.4), 2.0 if unlocked else 1.2, true)
		Ui.mid(root, str(req_lv), mc.x, mc.y + 6.0, 15, Defs.GOLD if unlocked else Defs.SOFT, Ui.bold())
		for side in 2:
			var r := Rect2(panel.position.x + 16.0, y, opt_w, opt_h) if side == 0 else Rect2(panel.end.x - 16.0 - opt_w, y, opt_w, opt_h)
			rects["talent_%d_%d" % [tier, side]] = r
			var bit := 1 if side == 0 else 2
			var picked := (mask & bit) != 0
			# (the sim's rule, Game::can_pick_talent: a point waiting, the tier open, no side taken)
			var can := pts > 0 and lvl >= req_lv and mask == 0
			var hot := r.has_point(m)
			var fill := Color(0.24, 0.18, 0.06, 0.96) if picked else (
				(Color(0.2, 0.16, 0.07, 0.95) if hot else Color(0.13, 0.12, 0.08, 0.94)) if can else Color(0.06, 0.09, 0.12, 0.88))
			var edge := Defs.GOLD.lightened(0.22) if picked else (Defs.GOLD if can else Color(Defs.SOFT, 0.25))
			Ui.panel(root, r, fill, edge, 5, 2 if (picked or can) else 1, false)
			if can and not hot:
				# a waiting pick breathes in an outline on top (a panel colour that changed
				# every frame would carve a new panel every frame)
				root.draw_rect(r.grow(1.5), Color(Defs.GOLD.lightened(0.2), 0.75 * pulse - 0.2), false, 1.5)
			var label := String(entry[side])
			if can and battle.talent_armed and tier == open_tier:
				label = "[%d] %s" % [side + 1, label]
			var txt_col := Defs.GOLD.lightened(0.25) if picked else (Color.WHITE if (can and hot) else (Defs.LIGHT if can else Color(Defs.SOFT, 0.58)))
			Ui.fit(root, label, r.get_center().x, r.get_center().y + 5.5, 14, txt_col, r.size.x - 16.0, Ui.bold() if (picked or can) else null)
			if picked:
				var dot_x := r.end.x - 10.0 if side == 0 else r.position.x + 10.0
				root.draw_circle(Vector2(dot_x, r.get_center().y), 3.5, Defs.GOLD.lightened(0.3))
	# footer note
	var foot := "Level %d: every talent is yours" % max_lvl if lvl >= max_lvl else (
		("Click a glowing talent to take it    •    Or %s, then 1 / 2" % Settings.label_for("talents")) if pts > 0
		else "Levels 27 to 30 add the side you passed over, one tier each")
	Ui.mid(root, foot, cx, panel.end.y - 11.0, 13, Defs.GOLD if lvl >= max_lvl else Defs.SOFT, Ui.bold() if lvl >= max_lvl else null)

## Compact clickable unit-group portrait/HP chips above the hero console when controllable
## summons are active (Bear, Familiars, Treants), plus Q special hint when commanding summons.
func _unit_group_chips(st: Dictionary) -> void:
	var mine: PackedInt32Array = st.get("controllables", PackedInt32Array())
	if mine.is_empty():
		return
	var con := console_rect(_vp)
	var x0 := con.position.x + 8.0
	var y0 := con.position.y - 52.0
	var m := root.get_local_mouse_position()
	var mode := battle.unit_mode
	# 1. Hero chip (F1)
	var r_hero := Rect2(x0, y0, 54.0, 42.0)
	rects["group_hero"] = r_hero
	var h_hot := r_hero.has_point(m)
	var h_on := mode == 0
	Ui.panel(root, r_hero, Defs.SLATE_HI if (h_on or h_hot) else Color(Defs.INK, 0.94),
		Defs.GOLD if h_on else (Color(Defs.GOLD, 0.7) if h_hot else Color(Defs.SOFT, 0.45)), 5, 2 if h_on else 1, false)
	var h_face := Rect2(r_hero.position + Vector2(4, 4), Vector2(46, 25))
	_hero_badge(h_face, battle.hero, int(st.get("team", 0)))
	var h_hp := clampf(float(st.get("hp", 0.0)) / maxf(float(st.get("max_hp", 1.0)), 1.0), 0.0, 1.0)
	Ui.bar(root, Rect2(r_hero.position.x + 4.0, r_hero.end.y - 9.0, r_hero.size.x - 8.0, 5.0), h_hp, Defs.HP_GREEN)
	Ui.text(root, Settings.label_for("select_hero"), r_hero.position + Vector2(5, 14), 11, Defs.LIGHT, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
	# 2. Summons chip (§ / `) with live HP bar(s)
	var r_sum := Rect2(r_hero.end.x + 4.0, y0, 66.0, 42.0)
	rects["group_summons"] = r_sum
	var s_hot := r_sum.has_point(m)
	var s_on := mode == 1
	Ui.panel(root, r_sum, Defs.SLATE_HI if (s_on or s_hot) else Color(Defs.INK, 0.94),
		Defs.GOLD if s_on else (Color(Defs.GOLD, 0.7) if s_hot else Color(Defs.SOFT, 0.45)), 5, 2 if s_on else 1, false)
	var has_bear := false
	var has_fam := false
	var cur := battle.cur
	var stride := Defs.U_STRIDE
	var hps: Array[float] = []
	for u in mine:
		var b := u * stride
		if b + Defs.U_CC < cur.size():
			var ucc := int(cur[b + Defs.U_CC])
			if ucc & Defs.CC_SUMMON_BEAR != 0:
				has_bear = true
			if ucc & Defs.CC_SUMMON_FAMILIAR != 0:
				has_fam = true
			hps.append(clampf(cur[b + Defs.U_HP] / maxf(cur[b + Defs.U_MHP], 1.0), 0.0, 1.0))
	var s_label := "Bear" if has_bear else ("Fam" if has_fam else "Units")
	if mine.size() > 1:
		s_label += " ×%d" % mine.size()
	Ui.text(root, Settings.label_for("select_other"), r_sum.position + Vector2(5, 14), 11, Defs.GOLD if s_on else Defs.LIGHT, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
	Ui.right(root, s_label, r_sum.end.x - 4.0, r_sum.position.y + 14.0, 11, Defs.LIGHT, Ui.bold())
	var bar_n := mini(hps.size(), 3)
	if bar_n > 0:
		var bw := (r_sum.size.x - 8.0 - float(bar_n - 1) * 3.0) / float(bar_n)
		for k in bar_n:
			var br := Rect2(r_sum.position.x + 4.0 + float(k) * (bw + 3.0), r_sum.end.y - 10.0, bw, 6.0)
			Ui.bar(root, br, hps[k], Defs.TEAM[Defs.me_team])
	# 3. All units chip (F2)
	var r_all := Rect2(r_sum.end.x + 4.0, y0, 48.0, 42.0)
	rects["group_all"] = r_all
	var a_hot := r_all.has_point(m)
	var a_on := mode == 2
	Ui.panel(root, r_all, Defs.SLATE_HI if (a_on or a_hot) else Color(Defs.INK, 0.94),
		Defs.GOLD if a_on else (Color(Defs.GOLD, 0.7) if a_hot else Color(Defs.SOFT, 0.45)), 5, 2 if a_on else 1, false)
	Ui.text(root, Settings.label_for("select_all"), r_all.position + Vector2(5, 14), 11, Defs.GOLD if a_on else Defs.LIGHT, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
	Ui.mid(root, "ALL", r_all.get_center().x, r_all.end.y - 9.0, 12, Defs.GOLD if a_on else Defs.LIGHT, Ui.bold())
	# 4. Stone Form (D): Vespera's Familiars slam down at once, with their cooldown
	if has_fam and battle.hero == 15:
		_stone_form_button(Rect2(r_all.end.x + 4.0, y0 - 14.0, 56.0, 56.0), m)
	# Active summon ability hint pill when unit_mode == 1
	if mode == 1:
		var hint_r := Rect2(x0, y0 - 28.0, r_all.end.x - x0, 23.0)
		var q_lab := Settings.label_for("skill_0")
		var hint := "%s or %s: Stone Form" % [q_lab, Settings.label_for("stone_form")] if has_fam else ("%s: Recall Bear" % q_lab if has_bear else "%s: Unit Ability" % q_lab)
		Ui.panel(root, hint_r, Color(Defs.INK, 0.95), Defs.GOLD, 4, 1, false)
		Ui.mid(root, hint, hint_r.get_center().x, hint_r.end.y - 6.0, 13, Defs.GOLD.lightened(0.15), Ui.bold())

const STONE_FORM_CD := 16.0  # micro.rs STONE_CD

## Vespera's Stone Form button on `r`: her familiar icon under the cooldown of whichever
## Familiar is ready first, gold-framed when one is, the hotkey on it.
func _stone_form_button(r: Rect2, m: Vector2) -> void:
	rects["stone_form_btn"] = r
	var cd := maxf(battle.stone_cd, 0.0)
	var ready := cd <= 0.0
	var hot := r.has_point(m)
	if hot:
		Icons.draw_glow(root, r, Color(Defs.GOLD, 0.35), 1.14)
	root.draw_rect(r.grow(1.0), Color(0, 0, 0, 0.92))
	Icons.draw_spell(root, r, 15, 3, false, Color.WHITE if ready else Color(0.75, 0.75, 0.8))
	if not ready:
		Icons.draw_sweep(root, r, clampf(cd / STONE_FORM_CD, 0.0, 1.0))
		Ui.mid(root, "%d" % ceili(cd), r.get_center().x, r.get_center().y + 8.0, 22, Color.WHITE, Ui.display(), 4)
	Icons.draw_frame(root, r, false, Color.WHITE if ready else Color(0.8, 0.8, 0.82))
	var key := Rect2(r.position + Vector2(3, 3), Vector2(18, 18))
	root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.84))
	root.draw_rect(key, Color(Defs.GOLD, 0.4), false, 1.0)
	Ui.fit(root, Settings.label_for("stone_form"), key.get_center().x, key.end.y - 4.5, 13, Defs.LIGHT, key.size.x - 2, Ui.bold())
	if hot:
		var tip := Rect2(r.end.x + 6.0, r.position.y + 6.0, 236.0, 44.0)
		Ui.panel(root, tip, Color(Defs.INK, 0.96), Defs.GOLD, 4, 1, false)
		Ui.text(root, "Stone Form", tip.position + Vector2(10, 18), 14, Defs.GOLD, Ui.bold())
		Ui.text(root, "Familiars slam down, stunning foes", tip.position + Vector2(10, 35), 12, Defs.LIGHT)

## Floating dragged item icon + hovered target slot highlight (red when stash move is out of base shop range).
func _draw_drag_overlay(st: Dictionary) -> void:
	if _drag_item < 0:
		return
	var dst := _slot_at(_drag_pos)
	if not dst.is_empty():
		var tz := int(dst[0])
		var ti := int(dst[1])
		var key := ("inv%d" % ti) if tz == 0 else (("bp%d" % ti) if tz == 1 else ("stash%d" % ti))
		var tr: Rect2 = rects.get(key, Rect2())
		if tr.has_area():
			var blocked := (_drag_from_zone == 2 or tz == 2) and (int(st.get("reach", 0)) & 1) == 0
			if blocked:
				root.draw_rect(tr, Color(0.65, 0.1, 0.1, 0.45))
				root.draw_rect(tr.grow(1.5), Color(0.95, 0.25, 0.25, 0.95), false, 2.5)
			else:
				root.draw_rect(tr, Color(Defs.GOLD, 0.22))
				root.draw_rect(tr.grow(1.5), Defs.GOLD.lightened(0.2), false, 2.5)
	var icon_r := Rect2(_drag_pos - Vector2(24.0, 24.0), Vector2(48.0, 48.0))
	root.draw_rect(Rect2(icon_r.position + Vector2(2.0, 3.0), icon_r.size).grow(3.0), Color(0, 0, 0, 0.55))
	root.draw_rect(icon_r.grow(2.0), Color(0, 0, 0, 0.92))
	Icons.draw_item(root, icon_r, _drag_item)
	root.draw_rect(icon_r.grow(1.0), Defs.GOLD.lightened(0.15), false, 2.2)

## The hero's numbers under the bars, two rows of four: damage, armour, attack speed and
## move speed; ability power, cooldown reduction, lifesteal and attack range.
func _stat_grid(st: Dictionary, x: float, y: float) -> void:
	var cells := stat_cells(st)
	for k in 8:
		var cx := x + (k % 4) * 80.0
		var cy := y + (k / 4) * 24.0
		Ui.text(root, cells[k][0], Vector2(cx, cy), 12, Color(Defs.SOFT, 0.8))
		Ui.text(root, cells[k][1], Vector2(cx + 33, cy), 15, cells[k][2], Ui.bold())

const BUFFED := Color8(130, 230, 120)

## The console's stat cells for hero_state() `st`: [label, text, colour]. DMG is what a
## basic attack deals now (green while a buff adds to it).
static func stat_cells(st: Dictionary) -> Array:
	var arm := float(st.get("armor", 0.0))
	var dmg := float(st["damage"])
	var up := dmg > float(st.get("damage_base", dmg)) + 0.5
	return [
		["DMG", "%d" % roundi(dmg), BUFFED if up else Defs.LIGHT],
		["ARM", ("+%d" % roundi(arm)) if arm > 0.0 else "0", Defs.LIGHT],
		["AS", "%d%%" % roundi(float(st.get("attack_speed", 1.0)) * 100.0), Defs.LIGHT],
		["MS", "%d" % float(st["speed"]), Defs.LIGHT],
		["AP", "%d" % float(st.get("ap", 0.0)), Defs.LIGHT],
		["CDR", "%d%%" % roundi(float(st.get("cdr", 0.0)) * 100.0), Defs.LIGHT],
		["LS", "%d%%" % roundi(float(st.get("lifesteal", 0.0)) * 100.0), Defs.LIGHT],
		["RNG", "%d" % float(st["range"]), Defs.LIGHT],
	]

## Seconds as tooltips show them: "3 s", "1.5 s", "1.75 s".
static func secs(v: float) -> String:
	if absf(v - roundf(v)) < 0.005:
		return "%d s" % roundi(v)
	if absf(v * 10.0 - roundf(v * 10.0)) < 0.05:
		return "%.1f s" % v
	return "%.2f s" % v

## One tooltip number in its measure ("flat", "s", "%", "dist"). A small flat number keeps
## its fraction, to two places at most (Whetted Edge's 0.7 attack damage a notch), so
## neither it nor the next rank's value rounds away.
static func tip_value(v: float, measure: String) -> String:
	match measure:
		"s":
			return secs(v)
		"%":
			return "%d%%" % roundi(v * 100.0)
	if absf(v) < 10.0 and absf(v - roundf(v)) >= 0.005:
		return ("%.2f" % v).rstrip("0").rstrip(".")
	return "%d" % roundi(v)

## An ability's tooltip from SimBridge.ability_numbers(): "head" (rank, mana, cooldown
## after cooldown reduction) and "rows", [label, now, next, scaling] each: range and area,
## then the ability's own numbers at the learned rank and the next one, with the hero's
## ability power and attack damage now. Every number comes from the sim.
static func ability_tip(n: Dictionary) -> Dictionary:
	var cdr := float(n["cdr"])
	var head := "Rank %d of %d    •    %d mana    •    %s cooldown" % [
		int(n["rank"]), int(n["max_rank"]), roundi(float(n["mana"])), secs(float(n["cooldown"]))]
	if cdr > 0.0:
		head += " (%s, −%d%%)" % [secs(float(n["cooldown_base"])), roundi(cdr * 100.0)]
	var rows: Array = []
	var aim := String(n["aim"])
	var radius := float(n["radius"])
	match aim:
		"point", "unit", "ally":
			rows.append(["Cast range", "%d" % roundi(float(n["range"])), "", ""])
		"line":
			rows.append(["Length", "%d" % roundi(float(n["range"])), "", "%d wide" % roundi(radius * 2.0)])
		"cone":
			rows.append(["Reach", "%d" % roundi(float(n["range"])), "", "60° cone"])
	if radius > 0.0 and (aim == "point" or aim == "self" or (aim == "dash" and radius > 60.0)):
		rows.append(["Area", "%d" % roundi(radius), "", "radius"])
	var lead := rows.size()
	for st in n["stats"]:
		var now := float(st[2])
		var nxt := float(st[3])
		var now_s := tip_value(now, st[1]) if now >= 0.0 else "–"
		var next_s := tip_value(nxt, st[1]) if nxt >= 0.0 else ""
		if next_s == now_s:
			next_s = ""
		var scale := PackedStringArray()
		if float(st[4]) > 0.0:
			scale.append("+%d%% AP" % roundi(float(st[4]) * 100.0))
		if float(st[5]) > 0.0:
			scale.append("+%d%% ATK" % roundi(float(st[5]) * 100.0))
		rows.append([String(st[0]), now_s, next_s, "  ".join(scale)])
		# while the Gloamwell's Favor lasts, a favored damage row is followed by the same
		# numbers with the Favor: base and boosted side by side, never blended
		var favor := float(n.get("favor", 0.0))
		if favor > 0.0 and st.size() > 6 and bool(st[6]) and now >= 0.0:
			var k := 1.0 + float(n.get("favor_damage", 0.0))
			var fav_now := tip_value(now * k, st[1])
			var fav_next := tip_value(nxt * k, st[1]) if nxt >= 0.0 else ""
			if fav_next == fav_now:
				fav_next = ""
			rows.append(["   with Favor", fav_now, fav_next, "+%d%%, %d s left" % [roundi(float(n["favor_damage"]) * 100.0), ceili(favor)]])
	return {"head": head, "rows": rows, "lead": lead}

## The effects on the player as a row of icons above the health bar (debuffs first): the
## painting of the ability behind it or its glyph, a sweep for the time gone, a
## green-gold (buff) or red (debuff) border and the seconds left (a shield: its strength);
## hovering one names it. Then the channel bar (the 2D client's src/hud/buttons.rs status_icons).
func _status_row(st: Dictionary) -> void:
	if float(st["hp"]) <= 0.0 or not st.has("status"):
		return
	var s: Dictionary = effects(st)
	var o := status_origin(_vp)
	var limit := minf(_prompt_left - 10.0, ability_rect(_vp, 3).end.x)
	var m := root.get_local_mouse_position()
	var x := o.x
	var hover: Array = []
	for buffs in [false, true]:
		for row: Array in Icons.STATUS:
			var v := float(s.get(row[0], 0.0))
			if v <= 0.0 or bool(row[2]) != buffs or x + STATUS_SIZE > limit:
				continue
			var r := Rect2(x, o.y, STATUS_SIZE, STATUS_SIZE)
			_status_icon(r, row, v, _status_max, true)
			if r.has_point(m):
				hover = [row, v, r]
			x += STATUS_STEP
	if not hover.is_empty():
		_tooltip = status_tooltip(hover[0], hover[1], s, hover[2], _vp)
	if s["channel"] > 0.0:
		var hero: int = battle.hero
		# slot 4 is a Lodestar Scroll being read (sim TP_SLOT), 0-3 the hero's spells
		var cs := int(s["channel_slot"])
		var sname: String = "Lodestar Scroll" if cs == 4 else String(battle.spells[clampi(cs, 0, 3)][0])
		var left := float(s["channel"])
		var cr := channel_rect(_vp)
		var col: Color = Battle.TP_COL if cs == 4 else Defs.ACCENT[hero % Defs.ACCENT.size()]
		Ui.panel(root, cr, Color(Defs.INK, 0.94), col, 4, 1, false)
		Ui.fit(root, "Channelling %s    •    %.1f s    •    S cancels" % [sname, left], cr.get_center().x, cr.position.y + 24, 16, Defs.LIGHT, cr.size.x - 24.0)
		var full := battle.tp_channel if cs == 4 else 3.05
		Ui.bar(root, Rect2(cr.position.x + 16, cr.end.y - 13, cr.size.x - 32, 6), clampf(left / full, 0.0, 1.0), col)

## One effect icon in r: `row` from Icons.STATUS, `v` left of it (seconds; a shield's
## strength), its sweep against the most `seen` holds for it, and with `caption` the
## seconds (or strength) in its corner.
func _status_icon(r: Rect2, row: Array, v: float, seen: Dictionary, caption: bool) -> void:
	var key: String = row[0]
	var edge: Color = Icons.BUFF_EDGE if row[2] else Icons.DEBUFF_EDGE
	root.draw_rect(r.grow(2.0), Color(0, 0, 0, 0.92))
	Icons.draw_status(root, r, key)
	var full := maxf(float(seen.get(key, v)), v)
	Icons.draw_sweep(root, r, clampf(1.0 - v / maxf(full, 0.01), 0.0, 1.0), Color(0, 0, 0, 0.6), true)
	root.draw_rect(r.grow(-0.75), edge, false, 1.5 if r.size.x < 30.0 else 2.0)
	root.draw_rect(r.grow(-2.5), Color(0, 0, 0, 0.45), false, 1.0)
	if caption and key != "banner" and not key.begins_with("aura_"):
		var t := "%d" % ceili(v)
		if key == "bloodmoon":
			t = "-20"
		elif key == "edge":
			t = "%d" % roundi(v)
		elif key == "shield":
			t = "%d" % roundi(v)
		elif v >= 60.0:
			t = "%dm" % ceili(v / 60.0)
		Ui.right(root, t, r.end.x - 2, r.end.y - 3, 13, Color.WHITE, Ui.bold(), 2)

## What an effect icon says on hover: its name, buff or debuff, and how long it has left
## (a shield: what it still absorbs; Craggy Exterior: the armour it gives).
static func status_tooltip(row: Array, v: float, status: Dictionary, at: Rect2, vp: Vector2) -> Tooltip:
	var layout := Tooltip.new()
	layout.set_icon("status", 40.0, 0, 0, row[0])
	layout.line(row[1], 20, row[3] if row[2] else Icons.DEBUFF_EDGE.lightened(0.25), Ui.display())
	var what := "Buff" if row[2] else "Debuff"
	match String(row[0]):
		"shield":
			what += "    •    absorbs %d" % roundi(v)
		"armor_t":
			what += "    •    +%d armour    •    %s left" % [roundi(float(status.get("armor", 0.0))), secs(snappedf(v, 0.1))]
		"slow":
			what += "    •    %d%% slower    •    %s left" % [roundi(float(status.get("slow_pct", 0.0)) * 100.0), secs(snappedf(v, 0.1))]
		"edge":
			what = "%d notches    •    +%d attack damage" % [roundi(v), roundi(float(status.get("edge_dmg", 0.0)))]
		"ember":
			what += "    •    fades in %d:%02d" % [int(v) / 60, int(v) % 60]
		"banner":
			what += "    •    armour and health regen while near an allied Highcrest Banner"
		"aura_vlad":
			what += "    •    from an allied Oathblood Offering within 900"
		"aura_cuirass":
			what += "    •    from an allied Sovereign Cuirass within 900"
		"aura_cuirass_debuff":
			what += "    •    from an enemy Sovereign Cuirass within 900"
		"aura_cloak":
			what += "    •    from an allied Emberveil Cloak within 900"
		"bloodmoon":
			what = "Enabled    •    +damage and lifesteal    •    drains 20 HP/s"
		"hex":
			what += "    •    no attacks, spells or items    •    %s left" % secs(snappedf(v, 0.1))
		_:
			what += "    •    %s left" % secs(snappedf(v, 0.1))
	layout.line(what, 15, Defs.SOFT)
	layout.end_header()
	var times := relic_times()
	match String(row[0]):
		"ember":
			layout.line("When you fall, you rise where you fell %s later" % secs(times[1]), 15, Defs.LIGHT)
		"pearl_t":
			layout.line("Healing to full health and mana; any blow breaks it", 15, Defs.LIGHT)
		# (the sim's numbers: items::ITEMS, Oathblood Offering, Sovereign Cuirass, Emberveil Cloak)
		"aura_vlad":
			layout.line("+18% attack damage, 15% lifesteal, +3 armour and +2 mana regen", 15, Defs.LIGHT)
		"aura_cuirass":
			layout.line("+25% attack speed and +5 armour", 15, Defs.LIGHT)
		"aura_cuirass_debuff":
			layout.line("-5 armour", 15, Defs.LIGHT)
		"aura_cloak":
			layout.line("+4 health regen and 15% spell resistance", 15, Defs.LIGHT)
	layout.place(Vector2(at.get_center().x, at.position.y - 12.0), vp)
	return layout

## The four ability buttons, the skill-point prompt and the hovered ability's tooltip.
func _abilities(st: Dictionary) -> void:
	var m := root.get_local_mouse_position()
	var hover := -1
	for i in 4:
		var r := ability_rect(_vp, i)
		rects["ability%d" % i] = r
		_ability_button(st, i, r)
		if r.has_point(m):
			hover = i
	_skill_prompt(st)
	if hover >= 0:
		_tooltip = spell_tooltip(battle.bridge.ability_numbers(hover), hover, _vp, battle.hero)

## One ability button on icon rect `base`: the painting, greyed until learned and cast in
## blue while short of mana, under the cooldown sweep and its seconds; the hotkey and a
## mana badge (bright blue when short) on it, the gold frame round it (ornate for the
## ultimate), rank pips and the name under it. Hovering lifts and lights it, pressing dips
## it; it flashes and rings when its cooldown ends, flashes red and shakes when a cast is
## refused, and a gold "+" bounces on its corner while a skill point can go into it.
func _ability_button(st: Dictionary, i: int, base: Rect2) -> void:
	var hero: int = battle.hero
	var spell: Array = battle.spells[i]
	var cd: float = (st["cd"] as PackedFloat32Array)[i]
	var rank: int = (st["ranks"] as PackedInt32Array)[i]
	var learnable: bool = (st["can_learn"] as PackedInt32Array)[i] != 0
	var totals: PackedFloat32Array = st.get("cd_total", PackedFloat32Array())
	var cost := float(spell[2])
	var learned := rank > 0
	var mana_ok := float(st["mana"]) >= cost
	var ready := learned and cd <= 0.0 and mana_ok
	var aiming := battle.aim_slot == i
	var press := maxf(_press_t[i], 1.0 if aiming else 0.0)
	var lift: float = _lift[i] * (1.0 - press)
	var fail: float = _fail_t[i]
	var r := base.grow(-base.size.x * 0.03 * press)
	r.position.y += 2.0 * press - 3.0 * lift
	if fail > 0.0:
		r.position.x += sin(fail * 40.0) * 3.0 * fail
	var c := r.get_center()
	if lift > 0.01 or aiming:
		Icons.draw_glow(root, r, Color(Defs.LIGHT if aiming else Defs.GOLD, 0.45 if aiming else 0.3 * lift), 1.14)
	root.draw_rect(r.grow(1.0), Color(0, 0, 0, 0.92))
	var mod := Color.WHITE
	if not learned:
		mod = Color(0.6, 0.6, 0.64)
	elif not mana_ok:
		mod = Color(0.56, 0.7, 1.0)
	Icons.draw_spell(root, r, hero, i, not learned or not mana_ok, mod)
	var cooling := learned and cd > 0.0
	if cooling:
		var total: float = totals[i] if i < totals.size() else float(spell[3])
		Icons.draw_sweep(root, r, clampf(cd / maxf(total, 0.1), 0.0, 1.0))
	elif not learned:
		root.draw_rect(r, Color(0, 0, 0, 0.32))
	var rt: float = _ready_t[i]
	if rt > 0.0:
		root.draw_rect(r, Color(1, 0.96, 0.82, 0.55 * rt * rt))
	if fail > 0.0:
		root.draw_rect(r, Color(FAIL_C, 0.5 * fail))
	var fm := Color.WHITE if ready else (Color(0.8, 0.8, 0.82) if learned else Color(0.56, 0.56, 0.6))
	if lift > 0.01 or aiming:
		fm = fm.lerp(Color(1.3, 1.24, 1.12), 1.0 if aiming else lift)
	Icons.draw_frame(root, r, i == 3, fm)
	# hotkey cap, top left
	var key := Rect2(r.position + Vector2(3, 3), Vector2(20, 20))
	root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.84))
	root.draw_rect(key, Color(Defs.GOLD, 0.4), false, 1.0)
	Ui.fit(root, Settings.label_for("skill_%d" % i), key.get_center().x, key.end.y - 5, 14, Defs.LIGHT, key.size.x - 2, Ui.bold())
	# mana cost badge, bottom right
	if cost > 0.0:
		var t := "%d" % roundi(cost)
		var w := Ui.width_of(t, 13, Ui.bold()) + 10.0
		var mb := Rect2(r.end.x - w - 3, r.end.y - 19, w, 16)
		var pulse := 0.0 if mana_ok else 0.5 + 0.5 * sin(_t * 6.0)
		root.draw_rect(mb, Color8(14, 32, 80, 232) if mana_ok else Color8(30, 78, 200, 245).lightened(0.15 * pulse))
		root.draw_rect(mb, Color(MANA_C, 0.5 if mana_ok else 1.0), false, 1.0)
		Ui.mid(root, t, mb.get_center().x, mb.end.y - 3.5, 13, Color8(168, 204, 255) if mana_ok else Color.WHITE, Ui.bold())
	if cooling:
		var s := ("%.1f" % cd) if cd < 1.0 else ("%d" % ceili(cd))
		Ui.mid(root, s, c.x, c.y + 11, 30, Color.WHITE, Ui.display(), 4)
	elif not learned:
		var need := SimBridge.rank_level(i, 0)
		var label := "Learn" if learnable else ("Lv %d" % need if int(st["level"]) < need else "")
		Ui.mid(root, label, c.x, c.y + 7, 17, Defs.GOLD if learnable else Defs.SOFT, Ui.bold(), 3)
	if rt > 0.0:
		Icons.draw_ring(root, r, Color(Defs.GOLD.lightened(0.25), rt), 1.0 + (1.0 - rt) * 0.4)
	if _flash[i] > 0.0:
		var f: float = _flash[i] / 0.6
		Icons.draw_ring(root, r, Color(Defs.GOLD, f), 1.0 + (1.0 - f) * 0.5)
	if fail > 0.0:
		Icons.draw_ring(root, r, Color(FAIL_C, fail), 1.05)
	_rank_pips(i, rank, base)
	var con := console_rect(_vp)
	Ui.fit(root, String(spell[0]), base.get_center().x, con.position.y + ABILITY_Y + ABILITY_SIZE + 37, 14, Defs.LIGHT if learned else Defs.SOFT, 96)
	if learnable:
		_learn_button(i, base)

## Ability `i`'s ranks under its button: a gold diamond per rank learned, a dark one per
## rank to come (inset on the ultimate, clear of its frame's corner studs).
func _rank_pips(i: int, rank: int, base: Rect2) -> void:
	var mx := SimBridge.max_rank(i)
	var inset := 12.0 if i == 3 else 6.0
	var step := (base.size.x - inset * 2.0) / maxf(mx, 1)
	var y := console_rect(_vp).position.y + ABILITY_Y + ABILITY_SIZE + 17.0
	var k := 4.5
	for j in mx:
		var p := Vector2(base.position.x + inset + (j + 0.5) * step, y)
		root.draw_colored_polygon(PackedVector2Array([p + Vector2(0, -k - 1.5), p + Vector2(k + 1.5, 0), p + Vector2(0, k + 1.5), p + Vector2(-k - 1.5, 0)]), Color(0, 0, 0, 0.9))
		var on := j < rank
		root.draw_colored_polygon(PackedVector2Array([p + Vector2(0, -k), p + Vector2(k, 0), p + Vector2(0, k), p + Vector2(-k, 0)]),
			Defs.GOLD if on else Color(0.07, 0.09, 0.12))
		if on:
			root.draw_colored_polygon(PackedVector2Array([p + Vector2(0, -k), p + Vector2(k, 0), p, p + Vector2(-k, 0)]), Defs.GOLD.lightened(0.35))
		else:
			root.draw_polyline(PackedVector2Array([p + Vector2(0, -k), p + Vector2(k, 0), p + Vector2(0, k), p + Vector2(-k, 0), p + Vector2(0, -k)]), Color(Defs.SOFT, 0.45), 1.0, true)

## The gold "+" on ability `i`'s top right corner while a skill point can go into it,
## bouncing gently; its click area (rects "learn<i>") stays put.
func _learn_button(i: int, base: Rect2) -> void:
	rects["learn%d" % i] = Rect2(base.end.x - 20, base.position.y - 16, 32, 32)
	var bounce := absf(sin(_t * 3.2 + i * 0.6)) * 5.0
	var c := Vector2(base.end.x - 4, base.position.y - bounce)
	var hot := (rects["learn%d" % i] as Rect2).has_point(root.get_local_mouse_position())
	root.draw_circle(c + Vector2(0, 2.5 + bounce * 0.4), 15.5, Color(0, 0, 0, 0.45))
	root.draw_circle(c, 15.5, Color(0.12, 0.08, 0.02))
	root.draw_circle(c, 14.0, Defs.GOLD_DEEP)
	root.draw_circle(c + Vector2(0, -0.8), 12.4, Defs.GOLD.lightened(0.18 if hot else 0.0))
	root.draw_circle(c + Vector2(-3.5, -5.0), 5.0, Color(1, 1, 1, 0.32))
	Ui.mid(root, "+", c.x, c.y + 9, 26, Defs.INK, Ui.bold())

## Unspent skill points: a strip over the abilities naming them, with the icons of the
## abilities a point can go into.
func _skill_prompt(st: Dictionary) -> void:
	_prompt_left = INF
	var points := int(st["points"])
	if points <= 0:
		return
	var learn: PackedInt32Array = st["can_learn"]
	var s := "%d skill point%s" % [points, "s" if points > 1 else ""]
	var hint := "Ctrl + key or click +"
	var n := 0
	for i in 4:
		if learn[i]:
			n += 1
	var sw := Ui.width_of(s, 17, Ui.bold())
	var w := sw + Ui.width_of(hint, 15) + n * 31.0 + 48.0
	var cx := (ability_rect(_vp, 0).position.x + ability_rect(_vp, 3).end.x) * 0.5
	var y := status_origin(_vp).y
	var pr := Rect2(cx - w * 0.5, y, w, STATUS_SIZE)
	_prompt_left = pr.position.x
	Ui.panel(root, pr, Color(Defs.INK, 0.95), Color(Defs.GOLD, 0.8), 4, 1)
	var x := pr.position.x + 14.0
	Ui.text(root, s, Vector2(x, pr.position.y + 23), 17, Defs.GOLD, Ui.bold())
	x += sw + 10.0
	for i in 4:
		if learn[i]:
			var ic := Rect2(x, pr.position.y + 5, 24, 24)
			root.draw_rect(ic.grow(1.5), Color(0, 0, 0, 0.9))
			Icons.draw_spell(root, ic, battle.hero, i)
			root.draw_rect(ic, Defs.GOLD, false, 1.0)
			x += 31.0
	Ui.text(root, hint, Vector2(x + 4.0, pr.position.y + 23), 15, Defs.SOFT)

## One layout for drawing and for the font/overlap probe. Runs use the same baseline
## coordinates as Ui.text. The content determines both dimensions of the frame. An icon
## (set_icon) sits at the top left with the header's lines beside it; end_header() goes
## on below it. Marks are small drawn glyphs beside numbers (mana, cooldown, range).
class Tooltip:
	const PAD := Vector2(18, 14)
	const ICON_GAP := 14.0
	var panel := Rect2()
	var runs: Array[Dictionary] = []
	var marks: Array[Dictionary] = []
	var y := 0.0
	## Where lines start: right of the icon in the header, else the left edge.
	var x0 := 0.0
	## The header icon, relative to the panel (zero size: none), what it shows ("spell":
	## hero icon_a's slot icon_b, "item": shop index icon_a, "status" and "relic":
	## icon_key) and the colour of its rim.
	var icon := Rect2()
	var icon_kind := ""
	var icon_a := 0
	var icon_b := 0
	var icon_key := ""
	var icon_edge := Defs.GOLD

	func set_icon(kind: String, size: float, a := 0, b := 0, key := "") -> void:
		icon = Rect2(PAD, Vector2(size, size))
		icon_kind = kind
		icon_a = a
		icon_b = b
		icon_key = key
		x0 = size + ICON_GAP
		panel.size = panel.size.max(icon.end + PAD)

	## Below the icon from here on, lines starting at the left edge again.
	func end_header() -> void:
		if icon.size.x > 0.0:
			y = maxf(y, icon.end.y - PAD.y + 8.0)
		x0 = 0.0

	func put(s: String, size: int, color: Color, font: Font, x := 0.0) -> void:
		var pos := PAD + Vector2(x0 + x, y + font.get_ascent(size))
		runs.append({"text": s, "pos": pos, "size": size, "color": color, "font": font})
		panel.size.x = maxf(panel.size.x, pos.x + Ui.width_of(s, size, font) + PAD.x)
		panel.size.y = maxf(panel.size.y, pos.y + font.get_descent(size) + PAD.y)

	func line(s: String, size: int, color: Color, font: Font = null) -> void:
		if font == null:
			font = Ui.body()
		put(s, size, color, font)
		y += font.get_height(size) + 3.0

	func wrap(s: String, size: int, width: float) -> void:
		var part := ""
		for word in s.split(" ", false):
			var candidate := word if part.is_empty() else part + " " + word
			if not part.is_empty() and Ui.width_of(candidate, size) > width:
				line(part, size, Defs.LIGHT)
				part = word
			else:
				part = candidate
		if not part.is_empty():
			line(part, size, Defs.LIGHT)

	## A glyph the height of a capital of `size` at x on the current line; its width.
	func mark(kind: String, x: float, size: int, color: Color) -> float:
		var f := Ui.bold()
		var h := roundf(f.get_ascent(size) * 0.9)
		var pos := PAD + Vector2(x0 + x, y + f.get_ascent(size) - h + 1.0)
		marks.append({"kind": kind, "rect": Rect2(pos, Vector2(h, h)), "color": color})
		panel.size.x = maxf(panel.size.x, pos.x + h + PAD.x)
		panel.size.y = maxf(panel.size.y, pos.y + h + PAD.y)
		return h

	## A glyph and its value at x on the current line; where the next one goes.
	func stat(x: float, kind: String, value: String, color: Color) -> float:
		var w := mark(kind, x, 16, color) + 6.0
		put(value, 16, color, Ui.bold(), x + w)
		return x + w + Ui.width_of(value, 16, Ui.bold()) + 22.0

	## A soft remark right after the last value on the line; where the next one goes.
	func note(x: float, s: String) -> float:
		put(s, 15, Defs.SOFT, Ui.body(), x - 16.0)
		return x - 16.0 + Ui.width_of(s, 15) + 22.0

	func place(bottom_center: Vector2, vp: Vector2) -> void:
		var origin := bottom_center - panel.size * Vector2(0.5, 1)
		var margin := Vector2(14, 14)
		panel.position = origin.round().clamp(margin, vp - panel.size - margin)

	func draw(canvas: CanvasItem) -> void:
		Ui.panel(canvas, panel, Defs.INK, Defs.GOLD)
		if icon.size.x > 0.0:
			var r := Rect2(panel.position + icon.position, icon.size)
			canvas.draw_rect(r.grow(2.0), Color(0, 0, 0, 0.9))
			match icon_kind:
				"spell":
					Icons.draw_spell(canvas, r, icon_a, icon_b)
				"item":
					Icons.draw_item(canvas, r, icon_a)
				"status":
					Icons.draw_status(canvas, r, icon_key)
				"relic":
					Icons.draw_relic(canvas, r, icon_key)
			canvas.draw_rect(r.grow(-0.75), icon_edge, false, 1.5)
		for mk in marks:
			var mr: Rect2 = mk.rect
			Hud.draw_mark(canvas, mk.kind, Rect2(panel.position + mr.position, mr.size), mk.color)
		for run in runs:
			Ui.text(canvas, run.text, panel.position + run.pos, run.size, run.color, run.font)

## A tooltip's small glyphs: a mana drop, a cooldown clock, a range target.
static func draw_mark(ci: CanvasItem, kind: String, r: Rect2, col: Color) -> void:
	var c := r.get_center()
	var s := r.size.x * 0.5
	var w := maxf(1.4, s * 0.2)
	match kind:
		"mana":
			ci.draw_circle(c + Vector2(0, s * 0.3), s * 0.6, col)
			ci.draw_colored_polygon(PackedVector2Array([c + Vector2(0, -s), c + Vector2(s * 0.54, s * 0.12), c + Vector2(-s * 0.54, s * 0.12)]), col)
			ci.draw_circle(c + Vector2(-s * 0.2, s * 0.2), s * 0.17, Color(1, 1, 1, 0.65))
		"cooldown":
			ci.draw_arc(c, s * 0.8, 0, TAU, 20, col, w, true)
			ci.draw_line(c, c + Vector2(0, -s * 0.52), col, w, true)
			ci.draw_line(c, c + Vector2(s * 0.4, s * 0.12), col, w, true)
		"range":
			ci.draw_arc(c, s * 0.8, 0, TAU, 20, col, w * 0.85, true)
			ci.draw_arc(c, s * 0.4, 0, TAU, 14, col, w * 0.85, true)
			ci.draw_circle(c, s * 0.13, col)

## Tooltip numbers coloured by what they are: damage, healing, shields, and the effect
## colours of stuns, roots, silences, slows and binds; scaling with ability power in
## violet, with attack damage in orange.
const DMG_C := Color8(255, 132, 92)
const HEAL_C := Color8(120, 226, 128)
const SHIELD_C := Color8(140, 200, 255)
const AP_C := Color8(178, 152, 255)
const ATK_C := Color8(255, 178, 98)
const MANA_C := Color8(110, 170, 255)
const FAIL_C := Color8(236, 70, 58)
const UNAFFORD_C := Color8(232, 92, 80)

static func stat_colour(label: String) -> Color:
	var l := label.to_lower()
	if l.contains("damage") or l.contains("burn") or l.contains("poison") or l.contains("thorns") or l.contains("strike"):
		return DMG_C
	if l.begins_with("heal") or l.contains("lifesteal"):
		return HEAL_C
	if l.begins_with("shield"):
		return SHIELD_C
	if l.contains("stun"):
		return Defs.STUN_C
	if l.begins_with("root"):
		return Defs.ROOT_C
	if l.begins_with("silence"):
		return Defs.SILENCE_C
	if l.contains("slow"):
		return Defs.SLOW_C
	if l == "bind":
		return Defs.BLOOD_C
	return Defs.LIGHT

## An ability's tooltip: its painted icon (`hero` >= 0) beside the name, rank and a row
## of mana, cooldown and reach; the description; then each number at this rank, the next
## rank's in green, and its scaling.
static func spell_tooltip(n: Dictionary, slot: int, vp: Vector2, hero := -1) -> Tooltip:
	var tip := ability_tip(n)
	var layout := Tooltip.new()
	if hero >= 0:
		layout.set_icon("spell", 64.0, hero, slot)
	layout.line(n.name, 24, Defs.GOLD, Ui.display())
	layout.line("Rank %d of %d%s" % [int(n["rank"]), int(n["max_rank"]), "    •    Ultimate" if slot == 3 else ""], 15, Defs.SOFT)
	var rows: Array = tip.rows
	var lead := int(tip["lead"])
	var x := layout.stat(0.0, "mana", "%d" % roundi(float(n["mana"])), MANA_C)
	x = layout.stat(x, "cooldown", secs(float(n["cooldown"])), Defs.LIGHT)
	if float(n["cdr"]) > 0.0:
		x = layout.note(x, "(%s, −%d%%)" % [secs(float(n["cooldown_base"])), roundi(float(n["cdr"]) * 100.0)])
	var listed: Array = []
	for j in lead:
		var row: Array = rows[j]
		if row[0] == "Area":
			listed.append(row)
			continue
		x = layout.stat(x, "range", row[1], Defs.LIGHT)
		if row[3] != "":
			x = layout.note(x, row[3])
	layout.y += Ui.bold().get_height(16) + 3.0
	layout.end_header()
	layout.wrap(n.desc, 19, minf(650, vp.x - 64))
	layout.y += 6
	listed.append_array(rows.slice(lead))
	for row in listed:
		var favored := String(row[0]).strip_edges() == "with Favor"
		layout.put(row[0], 15, Color(Battle.SHRINE_COL, 0.85) if favored else Defs.SOFT, Ui.body())
		layout.put(row[1], 16, Battle.SHRINE_COL if favored else stat_colour(row[0]), Ui.bold(), 190)
		if row[2] != "":
			layout.put("→ " + row[2], 16, BUFFED, Ui.body(), 280)
		var sx := 410.0
		for part in String(row[3]).split("  ", false):
			var col := AP_C if part.ends_with(" AP") else (ATK_C if part.ends_with(" ATK") else (Color(Battle.SHRINE_COL, 0.85) if favored else Color(Defs.GOLD, 0.85)))
			layout.put(part, 14, col, Ui.body(), sx)
			sx += Ui.width_of(part, 14) + 10.0
		layout.y += Ui.bold().get_height(16) + 3
	layout.y += 5
	var klab := Settings.label_for("skill_%d" % slot)
	var hint := ("Press %s to quick-cast" % klab) if Settings.get_quick_cast_skills() else ("Hold %s to aim, release to cast    •    Right-click cancels" % klab)
	if n.aim == "self":
		hint = "Press %s to cast" % klab
	elif n.aim == "passive":
		hint = "Passive    •    always on once learned"
	layout.line(hint, 14, Defs.SOFT)
	layout.place(console_rect(vp).position + Vector2(720, -48), vp)
	return layout

## An item's tooltip: its icon rimmed in its tier's colour beside the name and tier, then
## what it gives, its cooldown (active items), scroll key hint and what selling it pays.
static func item_tooltip(it: Array, k: int, can_sell: bool, vp: Vector2, slot := -1, tp_item := -1) -> Tooltip:
	var layout := Tooltip.new()
	var tier := Icons.item_tier(k)
	layout.set_icon("item", 48.0, k)
	layout.icon_edge = Icons.TIER_COLS[tier]
	layout.line(it[0], 20, Defs.GOLD, Ui.display())
	layout.line(Icons.TIER_NAMES[tier], 14, Icons.TIER_COLS[tier])
	layout.end_header()
	var body := String(it[1])
	var cooldown := body.rfind(" (") if body.ends_with(" cooldown)") else -1
	layout.wrap(body.left(cooldown) if cooldown >= 0 else body, 16, minf(400, vp.x - 64))
	if cooldown >= 0:
		layout.line(body.substr(cooldown + 2).trim_suffix(")"), 16, Defs.SOFT)
	if slot >= 0 and k == tp_item:
		layout.y += 4
		layout.line("Press %s (or %s) to aim" % [Settings.label_for("tp"), Settings.label_for("item_%d" % slot)], 14, Defs.SOFT)
	var sellable := SimBridge.sellable(k)
	if can_sell and sellable:
		layout.y += 4
		layout.line("Right-click to sell for %d g" % SimBridge.sell_value(k), 14, Defs.SOFT)
	elif not sellable:
		layout.y += 4
		layout.line("Cannot be sold", 14, Defs.SOFT)
	var console := console_rect(vp)
	layout.place(Vector2(console.end.x - 120, console.position.y - 90), vp)
	return layout

## Concise hover tooltip for an item icon on the Tab scoreboard or final report, using
## only the already-scouted shop index `k` (zero fog leak).
static func scoreboard_item_tooltip(it: Array, k: int, at: Rect2, vp: Vector2) -> Tooltip:
	var layout := Tooltip.new()
	var tier := Icons.item_tier(k)
	layout.set_icon("item", 38.0, k)
	layout.icon_edge = Icons.TIER_COLS[tier]
	layout.line(String(it[0]), 18, Defs.GOLD, Ui.display())
	var sub := Icons.TIER_NAMES[tier]
	if active_of(k) >= 0:
		sub += "    •    Active"
	layout.line(sub, 13, Icons.TIER_COLS[tier])
	var b := brief(k)
	if b != "":
		layout.end_header()
		layout.wrap(b, 14, minf(320.0, vp.x - 64.0))
	layout.place(Vector2(at.get_center().x, at.position.y - 8.0), vp)
	return layout

## Item counts (one per shop() entry) as the inventory's slots: one shop index per item
## held, except Watchlights, whose stack fills a single slot (hero_state "slots" has the
## real layout, every consumable stacking).
static func inventory_slots(counts: PackedInt32Array) -> Array:
	var slots: Array = []
	var ward := SimBridge.ward_item()
	for k in counts.size():
		for c in (mini(counts[k], 1) if k == ward else counts[k]):
			slots.append(k)
	return slots

## The inventory: 6 active slots (inv0..5), 3 muted backpack slots below (bp0..2),
## and the dedicated Lodestar Scroll slot (tp_slot) right beside the 6-slot grid.
const ITEM_SIZE := 50.0
const ITEM_STEP := 55.0
const BP_SIZE := Vector2(50.0, 40.0)
## Seconds an item moved out of the backpack away from a shop stays asleep (items::BACKPACK_CD).
const BACKPACK_WAKE := 6.0
## Seconds enemy hero damage locks a Blink Dagger (items::BLINK_LOCK).
const BLINK_LOCK := 3.0
static var _actives := PackedInt32Array()

## SimBridge.active_items(), fetched once.
static func actives() -> PackedInt32Array:
	if _actives.is_empty():
		_actives = SimBridge.active_items()
	return _actives

static func backpack_tooltip(it: Array, k: int, can_sell: bool, vp: Vector2) -> Tooltip:
	var layout := Tooltip.new()
	var tier := Icons.item_tier(k)
	layout.set_icon("item", 48.0, k)
	layout.icon_edge = Icons.TIER_COLS[tier].darkened(0.25)
	layout.line(it[0], 20, Defs.SOFT.lightened(0.2), Ui.display())
	layout.line("Backpack (Inactive)    •    %s" % Icons.TIER_NAMES[tier], 14, Defs.SOFT)
	layout.end_header()
	layout.wrap(String(it[1]), 15, minf(400, vp.x - 64))
	layout.y += 4
	layout.wrap(BACKPACK_HINT, 14, minf(400, vp.x - 64))
	if can_sell and SimBridge.sellable(k):
		layout.y += 4
		layout.line("Right-click to sell for %d g" % SimBridge.sell_value(k), 14, Defs.GOLD)
	var console := console_rect(vp)
	layout.place(Vector2(console.end.x - 120, console.position.y - 90), vp)
	return layout

func _items(st: Dictionary, x: float, y: float) -> void:
	var slots: PackedInt32Array = st.get("slots", PackedInt32Array())
	var bp: PackedInt32Array = st.get("backpack", PackedInt32Array())
	var m := root.get_local_mouse_position()
	var hover := -1
	var hover_slot := -1
	var hover_bp := -1
	var hover_bp_rect := Rect2()
	var gx := x - 2.0
	var gy := y - 4.0
	for s in 6:
		var base := Rect2(gx + (s % 3) * ITEM_STEP, gy + (s / 3) * ITEM_STEP, ITEM_SIZE, ITEM_SIZE)
		rects["inv%d" % s] = base
		var k: int = slots[s] if s < slots.size() else -1
		if k >= 0:
			_item_slot(st, s, k, base)
			if _drag_active and _drag_from_zone == 0 and _drag_from_idx == s:
				root.draw_rect(base, Color(0.02, 0.04, 0.06, 0.55))
			if base.has_point(m):
				hover = k
				hover_slot = s
		else:
			root.draw_rect(base.grow(2), Color(0, 0, 0, 0.9))
			Icons.draw_empty_slot(root, base)
			Icons.draw_bevel(root, base, Color(0.36, 0.4, 0.45))
			Ui.text(root, Settings.label_for("item_%d" % s), base.position + Vector2(4, 14), 12, Color(Defs.SOFT, 0.5), Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
	# 3-slot Backpack directly below the 6 active slots (muted/desaturated inactive styling)
	var bp_y := gy + 2.0 * ITEM_STEP + 4.0
	for s in 3:
		var br := Rect2(gx + s * ITEM_STEP, bp_y, BP_SIZE.x, BP_SIZE.y)
		rects["bp%d" % s] = br
		var bk: int = bp[s] if s < bp.size() else -1
		root.draw_rect(br.grow(1.5), Color(0, 0, 0, 0.88))
		if bk >= 0:
			Icons.draw_item(root, br, bk, true, Color(0.76, 0.78, 0.82, 0.88))
			root.draw_rect(br, Color(0.06, 0.08, 0.11, 0.36))
			root.draw_rect(br, Color(Defs.SOFT, 0.48), false, 1.2)
			if _drag_active and _drag_from_zone == 1 and _drag_from_idx == s:
				root.draw_rect(br, Color(0.02, 0.04, 0.06, 0.55))
			if s == _bp_sell_slot and bk == _bp_sell_item:
				root.draw_rect(br, Color(0.3, 0.02, 0.02, 0.45))
				root.draw_rect(br.grow(2), Color(Defs.TEAM[1], 0.65 + 0.35 * sin(_t * 9.0)), false, 3.0)
				Ui.mid(root, "Sell?", br.get_center().x, br.get_center().y + 6, 15, Color.WHITE, Ui.bold(), 3)
			if br.has_point(m):
				hover_bp = bk
				hover_bp_rect = br
		else:
			root.draw_rect(br, Color(0.04, 0.06, 0.08, 0.92))
			root.draw_rect(br, Color(Defs.SOFT, 0.25), false, 1.0)
			Ui.mid(root, "BP", br.get_center().x, br.get_center().y + 5.0, 11, Color(Defs.SOFT, 0.35), Ui.bold())
			if br.has_point(m):
				hover_bp_rect = br
	# Dedicated TP Scroll slot right beside the 6-slot grid
	var tp_r := Rect2(gx + 3.0 * ITEM_STEP + 2.0, gy + 26.0, 48.0, 48.0)
	rects["tp_slot"] = tp_r
	_draw_tp_slot(st, tp_r, m)
	# Gold & Shop button (keep exact geometry above the inventory)
	var g := Rect2(x - 2, y - 56, 212, 40)
	rects["bag"] = g
	var hot := g.has_point(m)
	Ui.panel(root, g, Defs.SLATE_HI if hot else Defs.INK, Defs.GOLD)
	root.draw_circle(g.position + Vector2(22, 20), 9, Defs.GOLD)
	root.draw_circle(g.position + Vector2(22, 20), 5, Defs.GOLD_DEEP)
	Ui.text(root, "%d" % int(st["gold"]), g.position + Vector2(38, 28), 22, Defs.GOLD, Ui.bold())
	Ui.right(root, ("Close  %s" if _shop else "Shop  %s") % Settings.label_for("shop"), g.end.x - 12, g.position.y + 27, 16, Defs.LIGHT)
	var up := 80.0 if _favor_chip(st, Rect2(g.position.x, g.position.y - 40, g.size.x, 32)) else 40.0
	_relic_chips(st, Rect2(g.position.x, g.position.y - up, g.size.x, 32))
	if hover >= 0:
		var can_sell := int(st.get("reach", 0)) != 0 and SimBridge.sellable(hover)
		_tooltip = item_tooltip(battle.shop_items[hover], hover, can_sell, _vp, hover_slot, battle.tp_item)
	elif hover_bp >= 0:
		var can_sell := int(st.get("reach", 0)) != 0 and SimBridge.sellable(hover_bp)
		_tooltip = backpack_tooltip(battle.shop_items[hover_bp], hover_bp, can_sell, _vp)
	elif hover_bp_rect.has_area():
		_tooltip = _small_tip(BACKPACK_HINT, hover_bp_rect)

func _draw_tp_slot(st: Dictionary, r: Rect2, m: Vector2) -> void:
	var tp_k := battle.tp_item
	var count := int(st.get("tp_scrolls", 0))
	var hot := r.has_point(m)
	var aiming := battle.aim_tp
	if hot or aiming:
		Icons.draw_glow(root, r, Color(Battle.TP_COL, 0.42 if aiming else 0.28), 1.18)
	root.draw_rect(r.grow(2.0), Color(0, 0, 0, 0.92))
	if tp_k >= 0:
		Icons.draw_item(root, r, tp_k, count <= 0, Color.WHITE if count > 0 else Color(0.55, 0.58, 0.64, 0.85))
	else:
		root.draw_rect(r, Color(0.06, 0.09, 0.14))
	var j := actives().find(tp_k) if tp_k >= 0 else -1
	var cd: PackedFloat32Array = st.get("item_cd", PackedFloat32Array())
	var tot: PackedFloat32Array = st.get("item_cd_total", PackedFloat32Array())
	var cooling := j >= 0 and j < cd.size() and j < tot.size() and cd[j] > 0.0
	if cooling:
		Icons.draw_sweep(root, r, clampf(cd[j] / maxf(tot[j], 0.1), 0.0, 1.0))
	var rim := Battle.TP_COL if (aiming or hot) else (Icons.tier_colour(tp_k) if (tp_k >= 0 and count > 0) else Color(0.38, 0.42, 0.48))
	Icons.draw_bevel(root, r, rim)
	var key := Rect2(r.position + Vector2(2, 2), Vector2(16, 16))
	root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.86))
	root.draw_rect(key, Color(Battle.TP_COL, 0.65), false, 1.0)
	Ui.fit(root, Settings.label_for("tp"), key.get_center().x, key.end.y - 3.5, 12, Defs.LIGHT, key.size.x - 2, Ui.bold())
	if cooling:
		Ui.mid(root, "%d" % ceili(cd[j]), r.get_center().x, r.get_center().y + 9, 24, Color.WHITE, Ui.display(), 4)
	Ui.right(root, "%d" % count, r.end.x - 3, r.end.y - 3, 14, Color.WHITE if count > 0 else Color(Defs.SOFT, 0.55), Ui.bold(), 3)
	if hot:
		var price := int(battle.shop_items[tp_k][2]) if tp_k >= 0 and tp_k < battle.shop_items.size() else 50
		_tooltip = _small_tip("Lodestar Scroll (%d)    •    Left-click or %s to teleport    •    Right-click to buy (%d g)" % [
			count, Settings.label_for("tp"), price], r)

## Inventory slot `s` holding item `k` on rect `base`: the icon in a bevel tinted by the
## item's tier, lifted on hover. A passive item catches a slow sheen now and then; an
## active one shows its key, its cooldown sweep and seconds, a flash when it is ready
## again and a red flash when a use is refused; a stack of Watchlights shows its key and
## how many, a Lodestar Scroll shows T (its own key; the slot's works too). A sale armed
## on it pulses red.
func _item_slot(st: Dictionary, s: int, k: int, base: Rect2) -> void:
	var j := actives().find(k)
	var bp_cd: PackedFloat32Array = st.get("backpack_cd", PackedFloat32Array())
	var waking := bp_cd[s] if s < bp_cd.size() else 0.0
	if j >= _item_press_t.size():
		_size_item_fx()
	var lift: float = _inv_lift[s]
	var press: float = _item_press_t[j] if j >= 0 else 0.0
	var fail: float = _item_fail_t[j] if j >= 0 else 0.0
	var r := base.grow(-base.size.x * 0.03 * press)
	r.position.y += 2.0 * press - 2.0 * lift * (1.0 - press)
	if fail > 0.0:
		r.position.x += sin(fail * 40.0) * 2.5 * fail
	if lift > 0.01:
		Icons.draw_glow(root, r, Color(Icons.tier_colour(k), 0.3 * lift), 1.16)
	root.draw_rect(r.grow(2), Color(0, 0, 0, 0.9))
	Icons.draw_item(root, r, k)
	if k == SimBridge.ward_item():
		Icons.draw_bevel(root, r, Icons.tier_colour(k).lightened(0.2 * lift))
		var key := Rect2(r.position + Vector2(2, 2), Vector2(17, 17))
		root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.84))
		root.draw_rect(key, Color(Defs.GOLD, 0.55), false, 1.0)
		Ui.fit(root, Settings.label_for("item_%d" % s), key.get_center().x, key.end.y - 4, 13, Defs.LIGHT, key.size.x - 2, Ui.bold())
		var counts: PackedInt32Array = st["items"]
		Ui.right(root, "%d" % counts[k], r.end.x - 5, r.end.y - 5, 17, Color.WHITE, Ui.bold(), 3)
	elif j < 0:
		# a slow sheen crossing the icon every few seconds, each slot in its own time
		var ph := fmod(_t * 0.42 + s * 0.37, 3.2)
		if ph < 1.0:
			Icons.draw_sheen(root, r, ph, 0.32)
	else:
		var cd: PackedFloat32Array = st.get("item_cd", PackedFloat32Array())
		var tot: PackedFloat32Array = st.get("item_cd_total", PackedFloat32Array())
		var cooling := j < cd.size() and j < tot.size() and cd[j] > 0.0
		if cooling:
			Icons.draw_sweep(root, r, clampf(cd[j] / maxf(tot[j], 0.1), 0.0, 1.0))
		# enemy hero damage locks a Blink Dagger: a red sweep and rim, and its seconds in
		# place of the cooldown's while the lock outlasts it
		var lock := float(st.get("blink_lock", 0.0)) if k == Battle.blink_item() else 0.0
		var show_lock := lock > 0.0 and waking <= 0.0 and (not cooling or lock >= cd[j])
		if lock > 0.0:
			Icons.draw_sweep(root, r, clampf(lock / BLINK_LOCK, 0.0, 1.0), Color(0.68, 0.07, 0.1, 0.74))
			root.draw_rect(r.grow(1.0), Color(0.95, 0.22, 0.24, 0.94), false, 2.0)
		var rt: float = _item_ready_t[j]
		if rt > 0.0:
			root.draw_rect(r, Color(1, 0.96, 0.82, 0.5 * rt * rt))
		if fail > 0.0:
			root.draw_rect(r, Color(FAIL_C, 0.5 * fail))
		Icons.draw_bevel(root, r, Icons.tier_colour(k).lightened(0.2 * lift))
		var key := Rect2(r.position + Vector2(2, 2), Vector2(17, 17))
		root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.84))
		root.draw_rect(key, Color(Icons.ACTIVE_C, 0.55), false, 1.0)
		Ui.fit(root, Settings.label_for("tp") if k == battle.tp_item else Settings.label_for("item_%d" % s), key.get_center().x, key.end.y - 4, 13, Defs.LIGHT, key.size.x - 2, Ui.bold())
		if show_lock:
			Ui.mid(root, "%d" % ceili(lock), r.get_center().x, r.get_center().y + 9, 24, Color(1.0, 0.78, 0.78), Ui.display(), 4)
		elif cooling and waking <= 0.0:
			Ui.mid(root, "%d" % ceili(cd[j]), r.get_center().x, r.get_center().y + 9, 24, Color.WHITE, Ui.display(), 4)
		if rt > 0.0:
			Icons.draw_ring(root, r, Color(Defs.GOLD.lightened(0.25), rt), 1.0 + (1.0 - rt) * 0.4)
		if fail > 0.0:
			Icons.draw_ring(root, r, Color(FAIL_C, fail), 1.05)
	if j < 0 and k != SimBridge.ward_item():
		Icons.draw_bevel(root, r, Icons.tier_colour(k).lightened(0.2 * lift))
		Ui.text(root, Settings.label_for("item_%d" % s), r.position + Vector2(4, 14), 12, Defs.LIGHT, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
	# just out of the backpack away from a shop: asleep (no bonuses, no use) for
	# BACKPACK_WAKE s, greyed under a sweep with the seconds left
	if waking > 0.0:
		root.draw_rect(r, Color(0.08, 0.1, 0.13, 0.42))
		Icons.draw_sweep(root, r, clampf(waking / BACKPACK_WAKE, 0.0, 1.0), Color(0.1, 0.12, 0.15, 0.76))
		Ui.mid(root, "%ds" % ceili(waking), r.get_center().x, r.get_center().y + 8, 19, Color(0.86, 0.9, 0.94), Ui.bold(), 3)
	if k == SimBridge.bloodmoon_item() and bool(st.get("bloodmoon", false)):
		root.draw_rect(r.grow(2), Color(Defs.BLOOD_C, 0.95), false, 2.5)
		var on := Rect2(r.end.x - 30, r.position.y + 3, 27, 16)
		root.draw_rect(on, Color(0.18, 0.02, 0.03, 0.94))
		Ui.mid(root, "ON", on.get_center().x, on.end.y - 3, 10, Defs.BLOOD_C.lightened(0.35), Ui.bold())
	# a stack's size: consumables stack in one slot (the Watchlight's shows above)
	var stack: PackedInt32Array = st["items"]
	if k != SimBridge.ward_item() and k < battle.shop_items.size() and int(battle.shop_items[k][3]) == 2 and stack[k] > 1:
		Ui.right(root, "%d" % stack[k], r.end.x - 4, r.end.y - 4, 15, Color.WHITE, Ui.bold(), 3)
	if s == _sell_slot and k == _sell_item:
		var pulse := 0.65 + 0.35 * sin(_t * 9.0)
		root.draw_rect(r, Color(0.3, 0.02, 0.02, 0.45))
		root.draw_rect(r.grow(2), Color(Defs.TEAM[1], pulse), false, 3.0)
		Ui.mid(root, "Sell?", r.get_center().x, r.get_center().y + 6, 15, Color.WHITE, Ui.bold(), 3)

## Tharvok's relics the hero carries, above the gold (and the Favor), each led by its
## icon in the relic tier: the Tide Ember with the time before it fades (its bar runs
## down), the Deep Pearls with their count and key (V, or a click, drinks one; greyed
## while it can't be drunk, the bar runs while one heals). Hovering one explains it.
func _relic_chips(st: Dictionary, r: Rect2) -> void:
	var ember := float(st.get("ember", 0.0))
	var pearls := int(st.get("pearls", 0))
	if ember <= 0.0 and pearls <= 0:
		return
	var both := ember > 0.0 and pearls > 0
	var w := (r.size.x - 6.0) * 0.5 if both else r.size.x
	var x := r.position.x
	var m := root.get_local_mouse_position()
	var times := relic_times()
	if ember > 0.0:
		var er := Rect2(x, r.position.y, w, r.size.y)
		rects["ember"] = er
		Ui.panel(root, er, Color(Defs.INK, 0.92), Defs.TIDE_C)
		_relic_icon(relic_icon_rect(er), "ember", false)
		var left := "%d:%02d" % [int(ember) / 60, int(ember) % 60]
		var label := "Ember" if both else "Tide Ember"
		# the name only where it clears the time (two chips side by side are narrow)
		if RELIC_TEXT_X + Ui.width_of(label, 15, Ui.bold()) + 6.0 + Ui.width_of(left, 14) + 8.0 <= er.size.x:
			Ui.text(root, label, er.position + Vector2(RELIC_TEXT_X, 21), 15, Defs.TIDE_C, Ui.bold())
		Ui.right(root, left, er.end.x - 8, er.position.y + 21, 14, Defs.LIGHT)
		var frac := clampf(ember / maxf(times[0], 1.0), 0.0, 1.0)
		root.draw_rect(Rect2(er.position + Vector2(32, er.size.y - 5), Vector2((er.size.x - 34) * frac, 3)), Color(Defs.TIDE_C, 0.85))
		if er.has_point(m):
			_tooltip = relic_tooltip("ember", st, _vp)
		x += w + 6.0
	if pearls > 0:
		var pr := Rect2(x, r.position.y, w, r.size.y)
		rects["pearl"] = pr
		var ready := bool(st.get("pearl_ready", true))
		var hot := pr.has_point(m)
		Ui.panel(root, pr, Defs.SLATE_HI if hot else Color(Defs.INK, 0.92), Defs.PEARL_C if ready else Defs.SOFT.darkened(0.3))
		var ic := relic_icon_rect(pr)
		_relic_icon(ic, "pearl", not ready)
		if pearls > 1:
			Ui.right(root, "%d" % pearls, ic.end.x + 1, ic.end.y, 12, Color.WHITE, Ui.bold(), 3)
		var key := Rect2(pr.end.x - 23, pr.position.y + 7, 17, 17)
		var label := "Pearl" if both else "Deep Pearl"
		if RELIC_TEXT_X + Ui.width_of(label, 15, Ui.bold()) + 6.0 <= key.position.x - pr.position.x:
			Ui.text(root, label, pr.position + Vector2(RELIC_TEXT_X, 21), 15, Defs.PEARL_C if ready else Defs.SOFT, Ui.bold())
		root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.84))
		root.draw_rect(key, Color(Icons.TIER_COLS[Icons.Tier.RELIC], 0.6), false, 1.0)
		Ui.fit(root, Settings.label_for("pearl"), key.get_center().x, key.end.y - 4, 13, Defs.LIGHT if ready else Defs.SOFT, key.size.x - 2, Ui.bold())
		var heal := float(st.get("pearl_heal", 0.0))
		if heal > 0.0:
			root.draw_rect(Rect2(pr.position + Vector2(32, pr.size.y - 5), Vector2((pr.size.x - 34) * clampf(heal / maxf(times[2], 0.1), 0.0, 1.0), 3)), Defs.HP_GREEN)
		if hot:
			_tooltip = relic_tooltip("pearl", st, _vp)

## A relic chip's text starts here, right of its icon.
const RELIC_TEXT_X := 36.0

## Where a relic chip's icon sits: square at its left, inset to leave its frame room.
static func relic_icon_rect(chip: Rect2) -> Rect2:
	var side := chip.size.y - 8.0
	return Rect2(chip.position + Vector2(5, 4), Vector2(side, side))

## A relic's icon on the HUD: black backing, the relic, a thin rim in the relic tier.
func _relic_icon(r: Rect2, name: String, grey: bool) -> void:
	root.draw_rect(r.grow(1.5), Color(0, 0, 0, 0.9))
	Icons.draw_relic(root, r, name, grey)
	root.draw_rect(r.grow(-0.5), Color(Icons.TIER_COLS[Icons.Tier.RELIC], 0.9), false, 1.0)

## What a relic chip says on hover: the relic's icon, name and tier, what it does (its
## times from the sim), then how long the Ember has left or how many Pearls are held.
static func relic_tooltip(name: String, st: Dictionary, vp: Vector2) -> Tooltip:
	var layout := Tooltip.new()
	var times := relic_times()
	layout.set_icon("relic", 48.0, 0, 0, name)
	layout.icon_edge = Icons.TIER_COLS[Icons.Tier.RELIC]
	var ember := name == "ember"
	layout.line("Tide Ember" if ember else "Deep Pearl", 20, Ui.relic_colour(name), Ui.display())
	layout.line("Relic of Tharvok", 14, Icons.TIER_COLS[Icons.Tier.RELIC])
	layout.end_header()
	var width := minf(400, vp.x - 64)
	if ember:
		layout.wrap("When you fall, you rise where you fell %s later." % secs(times[1]), 16, width)
		layout.wrap("Unused, it fades %d minutes after Tharvok falls." % roundi(times[0] / 60.0), 16, width)
		var left := float(st.get("ember", 0.0))
		layout.line("Fades in %d:%02d" % [int(left) / 60, int(left) % 60], 15, Defs.SOFT)
	else:
		layout.wrap("Drink to heal to full health and mana over %s. Any blow breaks the heal." % secs(times[2]), 16, width)
		var n := int(st.get("pearls", 0))
		var ready := bool(st.get("pearl_ready", true))
		layout.line(("%s or click to drink" % Settings.label_for("pearl") if ready else "Not while healing or items are disabled") + ("    •    %d held" % n if n > 1 else ""), 15, Defs.SOFT)
	var console := console_rect(vp)
	layout.place(Vector2(console.end.x - 120, console.position.y - 130), vp)
	return layout

## The Tide Ember's icon, `s` px from its centre to each edge, glowing: on the faces of
## the hero who holds it (console portrait, top bar, scoreboard).
func ember_mark(c: Vector2, s: float) -> void:
	var r := Rect2(c - Vector2(s, s), Vector2(s, s) * 2.0)
	Icons.draw_glow(root, r, Color(Defs.TIDE_C, 0.4), 1.15)
	root.draw_rect(r.grow(1.5), Color(0, 0, 0, 0.9))
	Icons.draw_relic(root, r, "ember")
	root.draw_rect(r.grow(-0.5), Color(Icons.TIER_COLS[Icons.Tier.RELIC], 0.9), false, 1.0)

## The Gloamwell's Favor, above the gold: ours (seconds left), else the enemy's (false
## when neither side holds it, and nothing is drawn).
func _favor_chip(st: Dictionary, r: Rect2) -> bool:
	var sh: Dictionary = battle.shrine
	var favor: PackedFloat32Array = sh.get("favor", PackedFloat32Array([0, 0]))
	var me := int(st.get("team", 0))
	var t := me if favor[me] > 0.0 else 1 - me
	if favor[t] <= 0.0:
		return false
	var col: Color = Battle.SHRINE_COL if t == me else Defs.TEAM[t].lightened(0.2)
	Ui.panel(root, r, Color(Defs.INK, 0.92), col)
	var left := clampf(favor[t] / maxf(float(sh.get("favor_time", 60.0)), 1.0), 0.0, 1.0)
	root.draw_rect(Rect2(r.position + Vector2(2, r.size.y - 5), Vector2((r.size.x - 4) * left, 3)), col)
	var label := "Gloamwell's Favor" if t == me else "%s holds the Favor" % Defs.TEAM_NAME[t]
	Ui.text(root, label, r.position + Vector2(12, 21), 15, col, Ui.bold())
	Ui.right(root, "%d s" % ceili(favor[t]), r.end.x - 10, r.position.y + 21, 15, Defs.LIGHT, Ui.bold())
	return true

## Where a toast, warning or alert sits: above the channel bar, or above the talent tree
## while it is open (it would hide the talents, just when a level-up toast shows).
func _message_rect(w: float, h: float) -> Rect2:
	var r := message_rect(_vp, w, h)
	if battle.talent_panel_open() and not modal():
		var top := talent_panel_rect(_vp).position.y - 12.0
		if r.end.y > top:
			r.position.y = top - h
	return r

func _messages(st: Dictionary) -> void:
	var cx := _vp.x * 0.5
	if _rally_ack_t > 0.0 and _rally_ack != "":
		var ra := clampf(_rally_ack_t * 2.5, 0.0, 1.0)
		var rw := maxf(Ui.width_of(_rally_ack, 15, Ui.bold()) + 44.0, 220.0)
		var base := _message_rect(rw, 42.0)
		var rr := Rect2(cx - rw * 0.5, base.position.y - 36.0, rw, 28.0)
		var border := Defs.CHAT_C[3] if _rally_retreat else (Defs.TEAM[Defs.me_team] if _rally_ack_n > 0 else Defs.SOFT)
		Ui.panel(root, rr, Color(Defs.INK, 0.92 * ra), Color(border, 0.85 * ra), 5, 1, false)
		Ui.mid(root, _rally_ack, cx, rr.end.y - 8, 15, Color(border.lightened(0.28), ra), Ui.bold())
	var w := _warning(st)
	if w != "":
		var r := _message_rect(520, 46)
		Ui.panel(root, r, Defs.INK, Defs.TEAM[1])
		Ui.mid(root, w, cx, r.end.y - 15, 20, Defs.LIGHT, Ui.bold())
		return
	if _alert_t > 0.0:
		var r := _message_rect(480, 42)
		Ui.panel(root, r, Defs.INK, _alert_c)
		Ui.mid(root, _alert, cx, r.end.y - 14, 19, Defs.LIGHT)
		return
	var msg := ""
	if _toast_t > 0.0:
		msg = _toast
	elif battle.bridge.time() < 12.0:
		msg = "Wait for your wave    •    Stay behind it    •    H to walk home"
	elif battle.aim_tp:
		if bool(battle.aim_plan.get("too_close", false)):
			msg = "Too close to teleport    •    Pick a farther tower or the fountain"
		else:
			msg = "Lodestar Scroll    •    Click an allied tower or fountain (field or minimap)    •    Right-click cancels"
	elif battle.aim_ward:
		if bool(battle.bridge.ward_info().get("disabled", false)):
			msg = "Watchlight can't be planted now    •    Items are disabled    •    Right-click cancels"
		else:
			msg = "Watchlight    •    Click the ground to plant    •    Right-click cancels"
	elif battle.aim_slot >= 0:
		var spell_name: String = battle.spells[battle.aim_slot][0]
		if mouse_over_ui():
			msg = "%s    •    Over UI: release cancels" % spell_name
		elif bool(battle.aim_plan.get("walk", false)):
			msg = "%s    •    Out of range: walks into range, then casts    •    Right-click to cancel" % spell_name
		else:
			msg = "%s    •    Release to cast    •    Right-click to cancel" % spell_name
	elif battle.attack_armed:
		msg = "Attack-move    •    Click a target or the ground"
	if msg != "":
		var tw := Ui.width_of(msg, 19) + 60
		var r := _message_rect(tw, 42)
		var a := clampf(_toast_t * 3.0, 0.0, 1.0) if _toast_t > 0.0 else 1.0
		Ui.panel(root, r, Color(Defs.INK, 0.92 * a), Color(Defs.SOFT, 0.6 * a))
		Ui.mid(root, msg, cx, r.end.y - 14, 19, Color(Defs.LIGHT, a))

func _banner() -> void:
	if _banners.is_empty():
		return
	var b: Array = _banners[0]
	var t: float = b[3]
	var a := smoothstep(0.0, 0.18, t) * (1.0 - smoothstep(2.3, 2.8, t))
	var s := 1.0 + 0.25 * (1.0 - smoothstep(0.0, 0.22, t))
	var cx := _vp.x * 0.5
	var y := 220.0
	var team_col: Color = Defs.TEAM[b[2]]
	var w := 720.0
	root.draw_rect(Rect2(cx - w * 0.5, y - 62, w, 98), Color(0, 0, 0, 0.35 * a))
	root.draw_line(Vector2(cx - w * 0.5, y + 36), Vector2(cx + w * 0.5, y + 36), Color(team_col, a), 2.0)
	root.draw_line(Vector2(cx - w * 0.5, y - 62), Vector2(cx + w * 0.5, y - 62), Color(team_col, a * 0.5), 1.0)
	# pop-in by transform at one font size: no new glyph sizes to rasterise mid-fight
	root.draw_set_transform(Vector2(cx, y), 0.0, Vector2(s, s))
	Ui.mid(root, String(b[0]).to_upper(), 0.0, 0.0, 56, Color(Defs.GOLD, a), Ui.display(), 6)
	root.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	Ui.mid(root, String(b[1]), cx, y + 28, 20, Color(team_col.lightened(0.3), a), Ui.bold(), 3)

# ------------------------------------------------------------------ radial chat wheel & team chat

const WHEEL_OUTER := 162.0
const WHEEL_INNER := 48.0
const WHEEL_DEADZONE := 26.0
const WHEEL_GAP := 0.032

## Clamp the radial wheel centre so all 6 wedges and labels remain fully on screen.
static func clamp_wheel_center(p: Vector2, vp: Vector2) -> Vector2:
	var pad := WHEEL_OUTER + 42.0
	return Vector2(clampf(p.x, pad, maxf(pad, vp.x - pad)), clampf(p.y, pad, maxf(pad, vp.y - pad)))

## Which of the 6 sectors (0..5, clockwise from top) canvas point `m` aims at, or -1 in centre.
static func wheel_sector_at(center: Vector2, m: Vector2) -> int:
	var d := m - center
	if d.length() < WHEEL_DEADZONE:
		return -1
	var step := TAU / 6.0
	var a := fposmod(atan2(d.y, d.x) + PI * 0.5 + step * 0.5, TAU)
	return clampi(int(floor(a / step)), 0, 5)

## Canvas point inside sector `sector` (0..5) at distance `radius` from `center`.
static func wheel_sector_center(center: Vector2, sector: int, radius := 108.0) -> Vector2:
	var a := -PI * 0.5 + float(clampi(sector, 0, 5)) * (TAU / 6.0)
	return center + Vector2(cos(a), sin(a)) * radius

## Team-only `[Allies] <Hero>: <Call>` chat lines above the minimap / inspect panel.
func _chat_log() -> void:
	if _chat_feed.is_empty():
		return
	var now := battle.bridge.time() if (battle != null and battle.bridge != null and battle.bridge.has_match()) else 0.0
	var base_y := inspect_rect(_vp).position.y - 12.0 if battle.selected >= 0 else map_rect(_vp).position.y - 16.0
	var x := 14.0
	var y := base_y
	var shown := 0
	for idx in range(_chat_feed.size() - 1, -1, -1):
		var row: Array = _chat_feed[idx]
		var age := now - float(row[0])
		if age > 8.0 or shown >= 4:
			continue
		var a := 1.0 - smoothstep(6.8, 8.0, age)
		var text := String(row[1])
		var col: Color = Defs.CHAT_C[clampi(int(row[2]), 0, Defs.CHAT_C.size() - 1)]
		var w := clampf(Ui.width_of(text, 15, Ui.bold()) + 28.0, 210.0, 390.0)
		var r := Rect2(x, y - 30.0, w, 28.0)
		Ui.panel(root, r, Color(Defs.INK, 0.90 * a), Color(col, 0.72 * a), 4, 1, false)
		root.draw_rect(Rect2(r.position.x + 1.0, r.position.y + 1.0, 4.0, r.size.y - 2.0), Color(col, a))
		Ui.text(root, text, Vector2(r.position.x + 12.0, r.end.y - 8.0), 15, Color(Defs.LIGHT, a), Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
		y -= 33.0
		shown += 1

## Painted 6-option radial chat wheel (`Y` hotkey).
func _chat_wheel() -> void:
	var c := battle.chat_wheel_center
	var hot := battle.chat_wheel_sector
	var offset := battle.chat_wheel_offset
	rects["chat_wheel"] = Rect2(c - Vector2.ONE * (WHEEL_OUTER + 18.0), Vector2.ONE * (WHEEL_OUTER + 18.0) * 2.0)
	# soft dark halo so the wheel reads clearly over bright terrain or spell VFX
	root.draw_circle(c, WHEEL_OUTER + 18.0, Color(0.02, 0.04, 0.06, 0.58))
	root.draw_arc(c, WHEEL_OUTER + 14.0, 0.0, TAU, 64, Color(Defs.GOLD, 0.25), 1.5, true)
	# header pill above the wheel (Tactical Y vs Team & Farm U)
	var header := ("TEAM & FARM (%s)" % Settings.label_for("chat_wheel_2")) if offset >= 6 else ("TACTICAL (%s)" % Settings.label_for("chat_wheel_1"))
	var hw := Ui.width_of(header, 13, Ui.bold()) + 28.0
	var hr := Rect2(c.x - hw * 0.5, maxf(8.0, c.y - WHEEL_OUTER - 42.0), hw, 24.0)
	Ui.panel(root, hr, Color(Defs.INK, 0.94), Color(Defs.GOLD, 0.72), 6, 1, false)
	Ui.mid(root, header, hr.get_center().x, hr.end.y - 6.5, 13, Defs.GOLD.lightened(0.15), Ui.bold())
	var step := TAU / 6.0
	for k in 6:
		var mid := -PI * 0.5 + float(k) * step
		var a0 := mid - step * 0.5 + WHEEL_GAP
		var a1 := mid + step * 0.5 - WHEEL_GAP
		var is_hot := k == hot
		var col: Color = Defs.CHAT_C[offset + k]
		var r_in := WHEEL_INNER + (2.0 if is_hot else 0.0)
		var r_out := WHEEL_OUTER + (10.0 if is_hot else 0.0)
		var fill := Color(col.darkened(0.42), 0.94) if is_hot else Color(Defs.INK, 0.90)
		var border := col.lightened(0.22) if is_hot else Color(Defs.GOLD, 0.45)
		_draw_wheel_wedge(c, r_in, r_out, a0, a1, fill, border, 2.8 if is_hot else 1.4)
		var mid_r := (r_in + r_out) * 0.5
		var pos := c + Vector2(cos(mid), sin(mid)) * mid_r
		_draw_wheel_icon(pos + Vector2(0, -11), offset + k, Color.WHITE if is_hot else col, 1.15 if is_hot else 0.95)
		Ui.mid(root, Defs.CHAT_SHORT[offset + k], pos.x, pos.y + 20.0, 15 if is_hot else 14,
			Color.WHITE if is_hot else Defs.LIGHT, Ui.bold(), 3)
	# centre medallion & directional pointer
	var hub_col: Color = Defs.CHAT_C[offset + hot] if hot >= 0 else Defs.GOLD
	root.draw_circle(c, WHEEL_INNER - 3.0, Color(Defs.INK, 0.97))
	root.draw_arc(c, WHEEL_INNER - 3.0, 0.0, TAU, 40, hub_col, 2.2, true)
	if hot >= 0:
		var aim_a := -PI * 0.5 + float(hot) * step
		var dir := Vector2(cos(aim_a), sin(aim_a))
		var perp := Vector2(-dir.y, dir.x)
		var tip := c + dir * (WHEEL_INNER + 6.0)
		var base_l := c + dir * (WHEEL_INNER - 7.0) + perp * 7.0
		var base_r := c + dir * (WHEEL_INNER - 7.0) - perp * 7.0
		root.draw_colored_polygon(PackedVector2Array([tip, base_l, base_r]), hub_col.lightened(0.15))
		Ui.mid(root, Defs.CHAT_SHORT[offset + hot], c.x, c.y + 5.0, 13, Color.WHITE, Ui.bold(), 2)
	else:
		Ui.mid(root, "CANCEL", c.x, c.y + 5.0, 12, Defs.SOFT, Ui.bold())

func _draw_wheel_wedge(c: Vector2, r_in: float, r_out: float, a0: float, a1: float, fill: Color, border: Color, bw: float) -> void:
	const SEGS := 14
	var pts := PackedVector2Array()
	for i in SEGS + 1:
		var a := lerpf(a0, a1, float(i) / float(SEGS))
		pts.append(c + Vector2(cos(a), sin(a)) * r_out)
	for i in range(SEGS, -1, -1):
		var a := lerpf(a0, a1, float(i) / float(SEGS))
		pts.append(c + Vector2(cos(a), sin(a)) * r_in)
	root.draw_colored_polygon(pts, fill)
	root.draw_arc(c, r_out, a0, a1, SEGS, border, bw, true)
	root.draw_arc(c, r_in, a0, a1, SEGS, Color(border, 0.7), 1.4, true)
	root.draw_line(c + Vector2(cos(a0), sin(a0)) * r_in, c + Vector2(cos(a0), sin(a0)) * r_out, Color(border, 0.75), 1.4, true)
	root.draw_line(c + Vector2(cos(a1), sin(a1)) * r_in, c + Vector2(cos(a1), sin(a1)) * r_out, Color(border, 0.75), 1.4, true)

func _draw_wheel_icon(at: Vector2, sector: int, col: Color, s := 1.0) -> void:
	var w := 2.4 * s
	match sector:
		0: # Push!: double forward chevrons + tower base
			for dy: float in [-6.0, 1.0]:
				var y := at.y + dy * s
				root.draw_polyline(PackedVector2Array([
					Vector2(at.x - 9.0 * s, y + 5.0 * s),
					Vector2(at.x, y - 4.0 * s),
					Vector2(at.x + 9.0 * s, y + 5.0 * s),
				]), col, w, true)
			root.draw_line(Vector2(at.x - 8.0 * s, at.y + 10.0 * s), Vector2(at.x + 8.0 * s, at.y + 10.0 * s), col, w, true)
		1: # Attack!: crossed blades
			root.draw_line(at + Vector2(-9, -9) * s, at + Vector2(9, 9) * s, col, w, true)
			root.draw_line(at + Vector2(9, -9) * s, at + Vector2(-9, 9) * s, col, w, true)
			root.draw_line(at + Vector2(-9, 3) * s, at + Vector2(-3, 9) * s, col, w, true)
			root.draw_line(at + Vector2(9, 3) * s, at + Vector2(3, 9) * s, col, w, true)
		2: # Take Tharvok!: horned river crest + eye diamond
			root.draw_polyline(PackedVector2Array([
				at + Vector2(-11, -8) * s, at + Vector2(-6, 1) * s, at + Vector2(0, -3) * s,
				at + Vector2(6, 1) * s, at + Vector2(11, -8) * s,
			]), col, w, true)
			root.draw_colored_polygon(PackedVector2Array([
				at + Vector2(0, 1) * s, at + Vector2(5, 6) * s, at + Vector2(0, 11) * s, at + Vector2(-5, 6) * s,
			]), col)
		3: # Get Back!: double retreat chevrons + stop bar
			for dy: float in [-5.0, 2.0]:
				var y := at.y + dy * s
				root.draw_polyline(PackedVector2Array([
					Vector2(at.x - 9.0 * s, y - 4.0 * s),
					Vector2(at.x, y + 5.0 * s),
					Vector2(at.x + 9.0 * s, y - 4.0 * s),
				]), col, w, true)
			root.draw_line(Vector2(at.x - 8.0 * s, at.y - 10.0 * s), Vector2(at.x + 8.0 * s, at.y - 10.0 * s), col, w, true)
		4: # Defend!: heraldic shield
			var sh := PackedVector2Array([
				at + Vector2(0, -10) * s, at + Vector2(9, -6) * s, at + Vector2(7, 4) * s,
				at + Vector2(0, 11) * s, at + Vector2(-7, 4) * s, at + Vector2(-9, -6) * s,
				at + Vector2(0, -10) * s,
			])
			root.draw_polyline(sh, col, w, true)
			root.draw_line(at + Vector2(0, -6) * s, at + Vector2(0, 7) * s, col, w * 0.8, true)
		5: # Group Up!: rally ring + 3 converging allies
			root.draw_arc(at, 4.5 * s, 0.0, TAU, 16, col, w, true)
			for a: float in [-PI * 0.5, PI / 6.0, 5.0 * PI / 6.0]:
				var p := at + Vector2(cos(a), sin(a)) * 11.0 * s
				root.draw_circle(p, 2.8 * s, col)
		6: # Split Up & Farm!: diverging left & right arrows around a coin core
			root.draw_circle(at, 3.0 * s, col)
			root.draw_line(at + Vector2(-4, 0) * s, at + Vector2(-11, -5) * s, col, w, true)
			root.draw_polyline(PackedVector2Array([at + Vector2(-11, 0) * s, at + Vector2(-11, -5) * s, at + Vector2(-6, -5) * s]), col, w, true)
			root.draw_line(at + Vector2(4, 0) * s, at + Vector2(11, -5) * s, col, w, true)
			root.draw_polyline(PackedVector2Array([at + Vector2(6, -5) * s, at + Vector2(11, -5) * s, at + Vector2(11, 0) * s]), col, w, true)
			root.draw_line(at + Vector2(0, 4) * s, at + Vector2(0, 11) * s, col, w, true)
		7: # Help Me!: urgent alert beacon diamond + exclamation mark
			var dia := PackedVector2Array([
				at + Vector2(0, -11) * s, at + Vector2(11, 0) * s, at + Vector2(0, 11) * s,
				at + Vector2(-11, 0) * s, at + Vector2(0, -11) * s,
			])
			root.draw_polyline(dia, col, w * 0.9, true)
			root.draw_line(at + Vector2(0, -5.5) * s, at + Vector2(0, 1.5) * s, col, w * 1.1, true)
			root.draw_circle(at + Vector2(0, 5.5) * s, 1.8 * s, col)
		8: # Good Job!: crisp 5-point star emblem
			var star := PackedVector2Array()
			for j in 10:
				var a := -PI * 0.5 + float(j) * PI / 5.0
				var rad := (11.0 if j % 2 == 0 else 4.8) * s
				star.append(at + Vector2(cos(a), sin(a)) * rad)
			root.draw_colored_polygon(star, col)
		9: # Missing!: a question mark (the hook runs from the left over the top and down to the stem)
			root.draw_arc(at + Vector2(0, -4.5) * s, 5.0 * s, PI, PI * 2.5, 18, col, w, true)
			root.draw_line(at + Vector2(0, 0.5) * s, at + Vector2(0, 4.0) * s, col, w, true)
			root.draw_circle(at + Vector2(0, 8.6) * s, 1.9 * s, col)
		10: # On My Way!: forward motion arrow into a waypoint ring
			root.draw_arc(at + Vector2(5, 0) * s, 5.5 * s, 0.0, TAU, 16, Color(col, 0.75), w * 0.85, true)
			root.draw_line(at + Vector2(-11, 0) * s, at + Vector2(3, 0) * s, col, w, true)
			root.draw_polyline(PackedVector2Array([at + Vector2(-2, -5) * s, at + Vector2(4, 0) * s, at + Vector2(-2, 5) * s]), col, w, true)
		11: # Need Wards!: stylized Watchlight eye silhouette + glowing pupil
			var top_lid := PackedVector2Array()
			var bot_lid := PackedVector2Array()
			for j in 9:
				var u := float(j) / 8.0 * 2.0 - 1.0
				var arch := (1.0 - u * u) * 6.5 * s
				top_lid.append(at + Vector2(u * 11.5 * s, -arch))
				bot_lid.append(at + Vector2(u * 11.5 * s, arch))
			root.draw_polyline(top_lid, col, w, true)
			root.draw_polyline(bot_lid, col, w, true)
			root.draw_circle(at, 3.4 * s, col)

## Copies of each item the player owns: bag, stash and courier cargo, totalled by the sim.
static func _have(st: Dictionary) -> PackedInt32Array:
	if st.has("owned"):
		return (st["owned"] as PackedInt32Array).duplicate()
	var have: PackedInt32Array = (st["items"] as PackedInt32Array).duplicate()
	var stash: PackedInt32Array = st.get("stash", PackedInt32Array())
	for k in mini(have.size(), stash.size()):
		have[k] += stash[k]
	return have

## Buying shop item `k` for a player in state `st` (hero_state), planned as the sim plans
## a purchase (economy.rs `plan_item`): owned parts are used first; any other part is bought
## in person at a shop in reach that sells it, or, if the base shop sells it, from anywhere
## into the stash. x: the first part that can't be bought from here, -1 if none (it can be
## `k` itself); y: 1 when something bought goes to the stash instead of the bag.
static func buy_plan(items: Array, k: int, st: Dictionary) -> Vector2i:
	return _plan_part(items, k, _have(st), int(st.get("reach", 0)), true)

static func _plan_part(items: Array, k: int, free: PackedInt32Array, reach: int, top: bool) -> Vector2i:
	if not top and k < free.size() and free[k] > 0:
		free[k] -= 1
		return Vector2i(-1, 0)
	var it: Array = items[k]
	var sold := int(it[6])
	if int(it[3]) != 1:
		if sold & reach == 0 and sold & 1 == 0:
			return Vector2i(k, 0)
		return Vector2i(-1, 1 if sold & reach == 0 else 0)
	var out := Vector2i(-1, 0)
	for part in (it[4] as PackedInt32Array):
		var r := _plan_part(items, part, free, reach, false)
		if r.x >= 0:
			return r
		out.y = maxi(out.y, r.y)
	return out

## The shops that sell an item the base shop doesn't (`sold`: 2 side, 4 hidden), for messages.
static func shop_places(sold: int) -> String:
	if sold & 6 == 6:
		return "side or hidden shops"
	return "hidden shops" if sold & 4 else "side shops"

## The shop (see shop_rects): title and shops in reach, the suggested items, the shelf
## tabs, the open shelf's tier rows and the picked item's details.
func _shop_panel(st: Dictionary) -> void:
	var lay := shop_rects(_vp, _shop_tab, _shop_pick)
	rects.merge(lay, true)
	var r: Rect2 = lay["shop_panel"]
	Ui.frame(root, r)
	Ui.text(root, "Armory", r.position + Vector2(24, 46), 34, Defs.GOLD, Ui.display())
	var reach := int(st.get("reach", 0))
	var where := "Away from shops    •    What you buy waits in your stash"
	if reach & 1:
		where = "At your fountain    •    Right-click or double-click an item to buy"
	elif reach & 4:
		where = "Hidden shop    •    Its rare parts here, the rest to your stash"
	elif reach & 2:
		where = "Side shop    •    Its wares here, the rest to your stash"
	Ui.right(root, where, r.end.x - 24, r.position.y + 42, 16, Defs.SOFT if reach != 0 else Color8(240, 190, 120))
	var m := root.get_local_mouse_position()
	var have := _have(st)
	_suggested(lay, have, m)
	for t in shelf_count():
		var tr: Rect2 = lay["shop_tab%d" % t]
		var on := t == _shop_tab
		var fill := Defs.GOLD_DEEP.darkened(0.3) if on else (Defs.SLATE_HI if tr.has_point(m) else Defs.SLATE)
		Ui.panel(root, tr, fill, Defs.GOLD if on else Color(Defs.GOLD, 0.45), 5, 2 if on else 1, false)
		# the shelf's first item as its emblem, then its name
		var items: Array = tab_items(t)
		var label := shelf_name(t)
		var w := 32.0 + Ui.width_of(label, 16, Ui.bold())
		var x := tr.get_center().x - w * 0.5
		if not items.is_empty():
			var ic := Rect2(x, tr.get_center().y - 13, 26, 26)
			root.draw_rect(ic.grow(1), Color(0, 0, 0, 0.9))
			Ui.item_icon(root, ic, items[0], not on)
		Ui.text(root, label, Vector2(x + 32, tr.get_center().y + 6), 16, Color.WHITE if on else Defs.LIGHT, Ui.bold())
	_grid(st, lay, have, m)
	_details(st, lay, have, m)

## The hero's suggested items in buying order: owned ones (or ones gone into an owned
## upgrade) dimmed with a green pip, the next one outlined in gold.
func _suggested(lay: Dictionary, have: PackedInt32Array, m: Vector2) -> void:
	var first: Rect2 = lay["shop_rec0"]
	Ui.text(root, "Suggested", Vector2(first.position.x - 126, first.position.y + 29), 17, Defs.GOLD, Ui.bold())
	var done := _build_done(have)
	var next := done.find(0)
	for j in _build.size():
		var k := _build[j]
		var c: Rect2 = lay["shop_rec%d" % j]
		root.draw_rect(c.grow(2), Color(0, 0, 0, 0.9))
		Ui.item_icon(root, c, k)
		if done[j] == 1:
			root.draw_rect(c, Color(0.02, 0.03, 0.05, 0.6))
			_pip(Vector2(c.end.x - 2, c.position.y + 2), true)
		if j == next:
			root.draw_rect(c.grow(3), Color(Defs.GOLD, 0.65 + 0.35 * sin(_t * 4.0)), false, 2.0)
		elif k == _shop_pick:
			root.draw_rect(c.grow(2), Defs.GOLD, false, 1.5)
		if c.has_point(m):
			root.draw_rect(c, Color(1, 1, 1, 0.12))
			_shop_tip(k, c)

## Which suggested items are done: owned, gone into an owned upgrade, or (the starting
## consumable and early parts) passed by a later suggestion already owned.
func _build_done(have: PackedInt32Array) -> PackedByteArray:
	var done := PackedByteArray()
	done.resize(_build.size())
	var later := false
	for j in range(_build.size() - 1, -1, -1):
		var k := _build[j]
		var d := have[k] > 0
		if not d:
			for u in have.size():
				if have[u] > 0 and goes_into(u, k):
					d = true
					break
		if j < _early and later:
			d = true
		done[j] = 1 if d else 0
		later = later or d
	return done

## The open shelf in tier rows (shelf_layout): lines from each item to what it builds
## into on this shelf (gold along the picked item's tree), a heading per row in its
## tier's colour, then the cells: the icon in its tier's rim, what it costs the player
## now (owned parts count), owned copies and a gold dot on the quick-buy goal and its
## parts. With an item of this shelf picked, the items outside its tree dim.
func _grid(st: Dictionary, lay: Dictionary, have: PackedInt32Array, m: Vector2) -> void:
	var gold := int(st["gold"])
	var goal := int(st.get("goal", -1))
	var shelf := shelf_layout(_vp, _shop_tab)
	var cells: Dictionary = shelf["cells"]
	var panel: Rect2 = lay["shop_panel"]
	var left := panel.position.x + 24
	var right := left + SHOP_COLS * SHOP_STEP.x - 6
	var pick := _shop_pick if cells.has(_shop_pick) else -1
	# the tree's lines, under the headings and the cells: from a part's foot to its
	# upgrade's head
	for u: int in cells:
		for p in (battle.shop_items[u][4] as PackedInt32Array):
			if not cells.has(p):
				continue
			var a: Rect2 = cells[p]
			var b: Rect2 = cells[u]
			var lit: bool = pick >= 0 and (u == pick or goes_into(pick, u) or p == pick or goes_into(p, pick))
			_tree_line(Vector2(a.get_center().x, a.end.y), Vector2(b.get_center().x, b.position.y),
				Color(Defs.GOLD, 0.9) if lit else Color(Icons.tier_colour(u), 0.22), 2.5 if lit else 1.5, lit)
	for row: Array in shelf["rows"]:
		var t: int = row[0]
		var y: float = row[1]
		var col: Color = Icons.TIER_COLS[t]
		var x := left
		if t == Icons.Tier.UPGRADE or t == Icons.Tier.FINAL:
			# a chevron: this row builds from the rows above it
			var c := Vector2(x + 6, y + 9)
			root.draw_colored_polygon(PackedVector2Array([c + Vector2(-6, -4), c + Vector2(6, -4), c + Vector2(0, 4)]), col)
			x += 18
		Ui.text(root, TIER_HEADS[t], Vector2(x, y + 15), 13, col, Ui.bold())
		var w := Ui.width_of(TIER_HEADS[t], 13, Ui.bold())
		root.draw_line(Vector2(x + w + 10, y + 10), Vector2(right, y + 10), Color(col, 0.22), 1.0)
	for k: int in cells:
		var c: Rect2 = cells[k]
		var hot := c.has_point(m)
		var price := battle.bridge.price(k)
		var afford := gold >= price
		_shop_row_back(c, k, hot, afford)
		var ic := Rect2(c.position.x + 9, c.position.y + 6, 60, 60)
		root.draw_rect(ic.grow(1.5), Color(0, 0, 0, 0.9))
		Ui.item_icon(root, ic, k)
		Icons.draw_bevel(root, ic, Icons.tier_colour(k))
		var sold := int(battle.shop_items[k][6])
		if sold & 1 == 0:
			# the base shop doesn't sell it (exclusive stock): only side or hidden shops do
			_corner(ic, HIDDEN_C if sold == 4 else SIDE_C)
		if goal >= 0 and (k == goal or goes_into(goal, k)):
			root.draw_circle(ic.position + Vector2(7, 7), 5.0, Color(0, 0, 0, 0.9))
			root.draw_circle(ic.position + Vector2(7, 7), 3.5, Defs.GOLD)
		if have[k] > 0:
			_pip(Vector2(ic.end.x - 2, ic.position.y + 2), true)
			if have[k] > 1:
				Ui.right(root, "%d" % have[k], ic.end.x - 4, ic.end.y - 4, 13, Color.WHITE, Ui.bold(), 2)
		Ui.mid(root, "%d" % price, c.get_center().x, c.end.y - 9, 16, Defs.GOLD if afford else Color(Defs.SOFT, 0.6), Ui.bold())
		# the Watchlight: how many the team's stock holds
		if k == SimBridge.ward_item():
			var stock := int(battle.bridge.ward_info()["stock"])
			Ui.text(root, "%d" % stock, ic.position + Vector2(4, 15), 14, Defs.GOLD if stock > 0 else MISSING_C, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
		if pick >= 0 and not hot and k != pick and not goes_into(pick, k) and not goes_into(k, pick):
			root.draw_rect(c, Color(0.02, 0.03, 0.05, 0.42))
		if hot and k != _shop_pick:
			_shop_tip(k, c)
	if float(shelf["end"]) < panel.end.y - 44.0:
		Ui.text(root, clipped("Basic parts → Upgrades → Finals    •    Click an item to see its tree", 13, right - left),
			Vector2(left, panel.end.y - 22), 13, Defs.SOFT)

## A tree line from a part's foot to its upgrade's head: a curve leaving and arriving
## upright, with an arrowhead into the upgrade when lit.
func _tree_line(from: Vector2, to: Vector2, col: Color, width: float, arrow: bool) -> void:
	var dy := Vector2(0, (to.y - from.y) * 0.5)
	var pts := PackedVector2Array()
	for i in 13:
		var t := i / 12.0
		var u := 1.0 - t
		pts.append(from * (u * u * u) + (from + dy) * (3.0 * u * u * t) + (to - dy) * (3.0 * u * t * t) + to * (t * t * t))
	root.draw_polyline(pts, col, width, true)
	if arrow:
		root.draw_colored_polygon(PackedVector2Array([to, to + Vector2(-5, -8), to + Vector2(5, -8)]), col)

## Corner marks: sold at the side shops too, or only at the hidden ones.
const SIDE_C := Color8(110, 214, 196)
const HIDDEN_C := Color8(196, 140, 255)

func _corner(r: Rect2, c: Color) -> void:
	var p := Vector2(r.position.x, r.end.y)
	root.draw_colored_polygon(PackedVector2Array([p, p + Vector2(0, -15), p + Vector2(15, 0)]), c)

## An owned (green dot) or missing (red ring) pip.
func _pip(at: Vector2, owned: bool) -> void:
	root.draw_circle(at, 5.5, Color(0, 0, 0, 0.9))
	if owned:
		root.draw_circle(at, 4.0, OWNED_C)
	else:
		root.draw_arc(at, 3.6, 0, TAU, 12, MISSING_C, 1.6, true)

const OWNED_C := Color8(96, 222, 120)
const MISSING_C := Color8(232, 84, 74)

## Hover card for shop item `k`, left of the shop panel level with `cell`: its name, tier,
## shelf and price, what it does and what it builds into.
func _shop_tip(k: int, cell: Rect2) -> void:
	var it: Array = battle.shop_items[k]
	var tip := Tooltip.new()
	tip.line(String(it[0]), 20, Defs.GOLD, Ui.display())
	tip.line(_kind_line(k), 14, Icons.tier_colour(k))
	tip.y += 4
	tip.wrap(String(it[1]), 15, 360)
	var into := builds_into(k)
	if not into.is_empty():
		var names := PackedStringArray()
		for u in into:
			names.append(String(battle.shop_items[u][0]))
		tip.y += 2
		tip.wrap("Builds into " + ", ".join(names), 14, 360)
	tip.y += 4
	tip.line("Right-click or double-click to buy    •    Click for its tree", 13, Defs.SOFT)
	if int(it[3]) == 1:
		tip.line("Tab + click: make it your quick-buy goal", 13, Defs.SOFT)
	var panel: Rect2 = rects.get("shop_panel", shop_panel_rect(_vp))
	var w := tip.panel.size.x
	tip.place(Vector2(panel.position.x - 14 - w * 0.5, maxf(cell.end.y, panel.position.y + tip.panel.size.y)), _vp)
	_tooltip = tip

## "Final    •    Boots    •    2200 g", "Consumable    •    50 g    •    Stacks", and where
## it is sold when the base shop doesn't sell it.
func _kind_line(k: int) -> String:
	var it: Array = battle.shop_items[k]
	var t := tier_of(k)
	var line := "%s    •    %s    •    %d g" % [Icons.TIER_NAMES[t], shelf_name(item_tab(k)), int(it[2])]
	if t == Icons.Tier.CONSUMABLE:
		line = "%s    •    %d g    •    Stacks" % [Icons.TIER_NAMES[t], int(it[2])]
	var sold := int(it[6])
	if sold & 1 == 0:
		line += "    •    Only at the %s" % shop_places(sold)
	return line

## `s` cut to fit `width` at `size` (bold with `bold`), ending in an ellipsis when cut;
## once per text, size and width.
static var _clips := {}

static func watchlight_refusal(reason: String, stock: int, carry: int) -> String:
	if reason == "no_space":
		return "No room in the inventory or the stash"
	if stock <= 0:
		return "None left in the team's stock"
	return "You own %d, the most you may    •    Its slot key plants one" % carry

static func clipped(s: String, size: int, width: float, bold := false) -> String:
	if width <= 8.0:
		return ""
	var key := "%d|%d|%s|%s" % [size, int(width), "b" if bold else "", s]
	if _clips.has(key):
		return _clips[key]
	var font: Font = Ui.bold() if bold else null
	var out := s
	if Ui.width_of(s, size, font) > width:
		# the longest start that fits with the ellipsis, found by halving (a few
		# measurements, not one per character: no hitch the first time a card shows)
		var lo := 0
		var hi := s.length() - 1
		while lo < hi:
			var mid := (lo + hi + 1) / 2
			if Ui.width_of(s.left(mid).strip_edges() + "…", size, font) <= width:
				lo = mid
			else:
				hi = mid - 1
		out = (s.left(lo).strip_edges() + "…") if lo > 0 else ""
	_clips[key] = out
	return out

## The picked item: its icon in its tier's rim, its name, tier, active, shelf and price,
## what it does, the recipe it is built from (owned parts green, missing red, then the
## recipe's gold), a card for each item it builds into, then where it stands for the
## player and the buy and quick-buy buttons.
func _details(st: Dictionary, lay: Dictionary, have: PackedInt32Array, m: Vector2) -> void:
	var d: Rect2 = lay["shop_details"]
	Ui.panel(root, d, Color(Defs.SLATE, 0.55), Color(Defs.GOLD, 0.35), 6, 1, false)
	var k := _shop_pick
	if k < 0 or k >= battle.shop_items.size():
		rects.erase("shop_buy")
		rects.erase("shop_goal")
		_shop_status = ""
		var lines := ["Click an item to see its upgrade tree", "Basic parts build into Upgrades, and Upgrades into Finals",
			"Right-click or double-click buys", "Tab + click sets the goal; auto-buy is on by default",
			"Away from shops, buys wait in the stash", "C sends your courier with your stash"]
		for j in lines.size():
			Ui.mid(root, lines[j], d.get_center().x, d.position.y + 48 + j * 30, 15 if j == 0 else 14, Defs.LIGHT if j == 0 else Defs.SOFT)
		return
	var it: Array = battle.shop_items[k]
	var dl := details_layout(d, k)
	var x := d.position.x + 14
	var y := d.position.y + 12
	var tier := tier_of(k)
	var tc: Color = Icons.TIER_COLS[tier]
	var ic := Rect2(x, y, 56, 56)
	root.draw_rect(ic.grow(2), Color(0, 0, 0, 0.9))
	Ui.item_icon(root, ic, k)
	Icons.draw_bevel(root, ic, tc)
	Ui.text(root, String(it[0]), Vector2(x + 72, y + 22), 20, Defs.LIGHT, Ui.bold())
	var tx := _tier_tag(Vector2(x + 72, y + 32), tier)
	tx = _use_tag(Vector2(tx + 6, y + 33), k, d.end.x - 14)
	var info := "%s    •    %d g%s" % [shelf_name(item_tab(k)), int(it[2]), " in all" if int(it[3]) == 1 else ""]
	if tier == Icons.Tier.CONSUMABLE:
		info = "%d g    •    Stacks in one slot" % int(it[2])
	Ui.text(root, clipped(info, 14, d.end.x - 14 - tx), Vector2(tx, y + 46), 14, Defs.SOFT)
	var lines: PackedStringArray = dl["desc"]
	for j in lines.size():
		Ui.text(root, lines[j], Vector2(x, d.position.y + DESC_TOP + 14 + j * DESC_STEP), DESC_SIZE, Defs.LIGHT)
	if float(dl["tree"]) >= 0.0:
		_recipe_tree(st, k, dl, have, m)
	if float(dl["into"]) >= 0.0:
		_builds_into(st, k, dl, have, m)
	elif tier == Icons.Tier.FINAL:
		Ui.text(root, "A final item: the top of its tree", Vector2(x, float(dl["end"]) + 14), 14, Color(tc, 0.85))
	elif tier == Icons.Tier.CONSUMABLE:
		Ui.text(root, "Used up as you use it    •    Stacks in one slot", Vector2(x, float(dl["end"]) + 14), 14, Defs.SOFT)
	# where it stands now, then the buttons
	var gold := int(st["gold"])
	var deal: Dictionary = battle.bridge.purchase_plan(k)
	var price := int(deal["price"])
	var reach := int(st.get("reach", 0))
	var sold := int(it[6])
	var plan := buy_plan(battle.shop_items, k, st)
	var status := ""
	var sc := Defs.SOFT
	var reason := String(deal["reason"])
	if not bool(deal["ok"]):
		sc = MISSING_C
		match reason:
			"waiting":
				status = "Paid    •    Waiting for the courier to bring the parts together"
			"no_space":
				status = "No room in the inventory or the stash"
			"owned":
				status = "You own one already"
			"stock":
				status = "None left in the team's stock"
			_:
				if sold == 4 and reach & 4 == 0:
					status = "Sold only at the hidden shops"
				elif plan.x == k:
					status = "Sold only at the %s" % shop_places(sold)
				elif plan.x >= 0:
					var part: Array = battle.shop_items[plan.x]
					status = "Needs %s (%s)" % [part[0], shop_places(int(part[6]))]
				else:
					status = "Not available here"
	elif price > gold:
		sc = MISSING_C
		status = "Need %d more gold" % (price - gold)
	elif bool(deal["pending"]):
		status = "Parts and recipe wait in the stash    •    C combines them on delivery"
	elif String(deal["destination"]) == "stash":
		status = "Goes to your stash    •    C sends the courier"
	elif String(deal["destination"]) == "mixed":
		status = "Bag and stash    •    C brings the stashed parts"
	elif String(deal["destination"]) == "backpack":
		# a full bag: carried, but without its effects or use until dragged into the bag
		status = "Lands in your backpack (inactive: drag it to slots 1–6)"
	else:
		sc = OWNED_C
		status = "Lands in your bag"
	# the Watchlight: the team's stock and the carry limit
	if k == SimBridge.ward_item():
		var info2: Dictionary = battle.bridge.ward_info()
		var stock := int(info2["stock"])
		var restock := float(info2["restock"])
		var line := "Team stock %d / %d" % [stock, int(info2["stock_max"])]
		if restock > 0.0:
			line += "    •    next in %d s" % ceili(restock)
		Ui.text(root, line, Vector2(x, d.end.y - 84), 14, Defs.SOFT if stock > 0 else MISSING_C)
		if price < 0:
			status = watchlight_refusal(reason, stock, int(info2["carry"]))
	if have[k] > 0:
		status = "Owned × %d    •    %s" % [have[k], status]
	_shop_status = status
	Ui.text(root, status, Vector2(x, d.end.y - 64), 14, sc)
	var b: Rect2 = lay["shop_buy"]
	var ok := price >= 0 and price <= gold
	_button(b, ("Buy    %d g" % price) if price >= 0 else "Can't buy here", "shop_buy", ok, 17)
	if not ok:
		root.draw_rect(b, Color(0.02, 0.03, 0.05, 0.35))
	if int(it[3]) == 1:
		var is_goal := int(st.get("goal", -1)) == k
		_button(lay["shop_goal"], "Quick-buy set" if is_goal else "Quick-buy", "shop_goal", is_goal, 15)
	else:
		rects.erase("shop_goal")

## A tier's tag ("FINAL" in its colour) with its top left at `at`; returns its right edge.
func _tier_tag(at: Vector2, tier: int) -> float:
	var col: Color = Icons.TIER_COLS[tier]
	var tag := String(Icons.TIER_NAMES[tier]).to_upper()
	var r := Rect2(at, Vector2(Ui.width_of(tag, 12, Ui.bold()) + 14.0, 19))
	Ui.panel(root, r, Color(col.darkened(0.72), 0.95), col, 3, 1, false)
	Ui.mid(root, tag, r.get_center().x, r.end.y - 5, 12, col, Ui.bold())
	return r.end.x

## Item `u`'s active (a blue tag) or else its passive (grey), its top left at `at`, when it
## fits before `max_x`; returns where text may go on after it.
func _use_tag(at: Vector2, u: int, max_x: float) -> float:
	var tag := active_name(u)
	var active := tag != ""
	if not active:
		tag = passive_name(u)
	if tag == "":
		return at.x
	var r := Rect2(at, Vector2(Ui.width_of(tag, 12, Ui.bold()) + 16.0, 17))
	if r.end.x > max_x:
		return at.x
	var col: Color = Icons.ACTIVE_C if active else PASSIVE_C
	Ui.panel(root, r, Color(col.darkened(0.7), 0.95) if active else Color(0, 0, 0, 0.35), col, 8, 1, false)
	Ui.mid(root, tag, r.get_center().x, r.end.y - 4.5, 12, col.lightened(0.35) if active else col, Ui.bold())
	return r.end.x + 6.0

const PASSIVE_C := Color8(172, 182, 194)

## The recipe tree of completed item `k` as the details pane shows it, for a player who
## owns `have` (inventory and stash) and has paid `paid` recipes: [parts, recipe paid],
## each part [item, owned, its own parts as [[item, owned], ...], its recipe paid].
## Parts count as the sim plans a purchase: owned copies first, left to right, a
## missing completed part's own parts before the next part.
static func recipe_marks(shop: Array, k: int, have: PackedInt32Array, paid: PackedInt32Array) -> Array:
	var free := have.duplicate()
	var parts: Array = []
	for p in (shop[k][4] as PackedInt32Array):
		var owned := free[p] > 0
		if owned:
			free[p] -= 1
		var sub: Array = []
		for q in (shop[p][4] as PackedInt32Array):
			var o2 := owned or free[q] > 0
			if not owned and free[q] > 0:
				free[q] -= 1
			sub.append([q, o2])
		parts.append([p, owned, sub, owned or (p < paid.size() and paid[p] > 0)])
	return [parts, k < paid.size() and paid[k] > 0]

## Recipe tree of upgrade `k` (recipe_marks) where the details layout `dl` puts it: its
## parts left to right ("shop_part<j>", owned green, missing red; a part with a recipe of
## its own shows its parts in a strip under it), then the recipe's gold (paid or not).
func _recipe_tree(st: Dictionary, k: int, dl: Dictionary, have: PackedInt32Array, m: Vector2) -> void:
	var marks := recipe_marks(battle.shop_items, k, have, st.get("recipes", PackedInt32Array()))
	var chips: Array = dl["parts"]
	var parts: Array = marks[0]
	if chips.is_empty():
		return
	var top: float = dl["tree"]
	Ui.text(root, "Built from", Vector2((chips[0] as Rect2).position.x, top + 15), 15, Defs.GOLD, Ui.bold())
	for j in mini(parts.size(), chips.size()):
		var part: Array = parts[j]
		var p: int = part[0]
		var c: Rect2 = chips[j]
		_recipe_chip(c, p, part[1])
		if c.has_point(m):
			root.draw_rect(c, Color(1, 1, 1, 0.12))
			_shop_tip(p, c)
		var sub: Array = part[2]
		if not sub.is_empty():
			# a part with a recipe of its own: its parts in a strip under it
			root.draw_rect(Rect2(c.position.x - 4, c.end.y + 6, sub.size() * 30 + 56, 32), Color(0, 0, 0, 0.35))
			root.draw_line(Vector2(c.get_center().x, c.end.y + 1), Vector2(c.get_center().x, c.end.y + 6), Color(Defs.GOLD, 0.6), 1.5)
			var sx := c.position.x
			for q: Array in sub:
				_recipe_chip(Rect2(sx, c.end.y + 10, 24, 24), q[0], q[1])
				sx += 30
			_recipe_gold(Rect2(sx, c.end.y + 10, 46, 24), int(battle.shop_items[p][5]), part[3], 13)
		Ui.mid(root, "+", c.end.x + 10, c.position.y + 27, 17, Defs.SOFT, Ui.bold())
	var last: Rect2 = chips[chips.size() - 1]
	_recipe_gold(Rect2(last.end.x + 20, last.position.y + 4, 64, 32), int(battle.shop_items[k][5]), marks[1], 14)

## The recipe's own gold in a tree: a tag, green-edged once paid.
func _recipe_gold(r: Rect2, gold: int, paid: bool, size: int) -> void:
	Ui.panel(root, r, Color(0.16, 0.12, 0.05, 0.95), OWNED_C if paid else Color(Defs.GOLD, 0.7), 4, 1, false)
	Ui.mid(root, "%d g" % gold, r.get_center().x, r.get_center().y + size * 0.36, size, Defs.GOLD, Ui.bold())
	_pip(Vector2(r.end.x - 1, r.position.y + 1), paid)

## What item `k` builds into, a card each where the details layout `dl` puts them
## ("shop_into<j>"; a click picks one, so clicking down the cards walks up the tree),
## joined to their heading by a gold trunk (see _into_card).
func _builds_into(st: Dictionary, k: int, dl: Dictionary, have: PackedInt32Array, m: Vector2) -> void:
	var into := builds_into(k)
	var cards: Array = dl["cards"]
	var head: float = dl["into"]
	var d: Rect2 = rects.get("shop_details", details_rect(_vp))
	var x := d.position.x + 14
	var n := into.size()
	Ui.text(root, "Builds into", Vector2(x, head + 16), 15, Defs.GOLD, Ui.bold())
	var count := "%d item%s" % [n, "" if n == 1 else "s"]
	if int(dl["more"]) > 0:
		count = "%d more on the shelves    •    %s" % [int(dl["more"]), count]
	Ui.right(root, count, d.end.x - 14, head + 16, 13, Defs.SOFT)
	if cards.is_empty():
		return
	var gold := int(st["gold"])
	var trunk := x + 5
	var last: Rect2 = cards[cards.size() - 1]
	root.draw_line(Vector2(trunk, head + 22), Vector2(trunk, last.get_center().y), Color(Defs.GOLD, 0.55), 2.0)
	var next: Array = dl["next"]
	for j in cards.size():
		var c: Rect2 = cards[j]
		var cy := c.get_center().y
		root.draw_line(Vector2(trunk, cy), Vector2(c.position.x - 6, cy), Color(Defs.GOLD, 0.55), 2.0)
		root.draw_colored_polygon(PackedVector2Array([Vector2(c.position.x - 1, cy), Vector2(c.position.x - 8, cy - 4),
			Vector2(c.position.x - 8, cy + 4)]), Color(Defs.GOLD, 0.85))
		_into_card(c, into[j], gold, have, next, m)

## One builds-into card in c for item `u`: its icon in its tier's rim, its name, its active
## (or passive) and what it gives in a line; on the right what it costs the player now
## (owned parts count) and the gold still missing (or "Can buy", "Owned"); left of that,
## after an arrow, chips ("shop_next<j>", from `next`) for what it builds into in turn.
func _into_card(c: Rect2, u: int, gold: int, have: PackedInt32Array, next: Array, m: Vector2) -> void:
	var it: Array = battle.shop_items[u]
	var hot := c.has_point(m)
	var tc := Icons.tier_colour(u)
	Ui.panel(root, c, Defs.SLATE_HI if hot else Color(Defs.SLATE, 0.92), Color(tc, 0.9 if hot else 0.55), 4, 1, false)
	var s := minf(c.size.y - 8.0, 48.0)
	var ic := Rect2(c.position.x + 5, c.get_center().y - s * 0.5, s, s)
	root.draw_rect(ic.grow(1.5), Color(0, 0, 0, 0.9))
	Ui.item_icon(root, ic, u)
	root.draw_rect(ic, Color(tc, 0.95), false, 1.5)
	var compact := c.size.y < 48.0
	var right := c.end.x - 8
	var now := battle.bridge.price(u)
	var status := "Need %d g" % (now - gold)
	var sc := MISSING_C
	if have[u] > 0:
		status = "Owned"
		sc = OWNED_C
	elif now <= gold:
		status = "Can buy"
		sc = OWNED_C
	var cy := c.get_center().y
	Ui.right(root, "%d g" % now, right, cy - 2 if compact else c.position.y + 21, 14 if compact else 15, Defs.GOLD, Ui.bold())
	Ui.right(root, status, right, cy + 13 if compact else c.position.y + 39, 12 if compact else 13, sc, Ui.bold())
	# what it builds into in turn
	var text_end := right - PRICE_COL
	var chip_hot := false
	for e: Array in next:
		var chip: Rect2 = e[0]
		if chip.position.y < c.position.y or chip.end.y > c.end.y:
			continue
		var w: int = e[1]
		text_end = minf(text_end, chip.position.x - 22.0)
		root.draw_rect(chip.grow(1), Color(0, 0, 0, 0.9))
		Ui.item_icon(root, chip, w)
		root.draw_rect(chip, Color(Icons.tier_colour(w), 0.95), false, 1.0)
		if chip.has_point(m):
			chip_hot = true
			root.draw_rect(chip, Color(1, 1, 1, 0.15))
			_shop_tip(w, chip)
	if text_end < right - PRICE_COL:
		var ax := text_end + 6.0
		root.draw_line(Vector2(ax, cy), Vector2(ax + 9, cy), Color(Defs.GOLD, 0.7), 1.5)
		root.draw_colored_polygon(PackedVector2Array([Vector2(ax + 14, cy), Vector2(ax + 8, cy - 4), Vector2(ax + 8, cy + 4)]), Color(Defs.GOLD, 0.85))
	var tx := ic.end.x + 10
	var title := clipped(String(it[0]), 15, text_end - tx, true)
	if compact:
		Ui.text(root, title, Vector2(tx, cy + 5), 15, Defs.LIGHT, Ui.bold())
		_use_tag(Vector2(tx + Ui.width_of(title, 15, Ui.bold()) + 8, cy - 9), u, text_end)
	else:
		Ui.text(root, title, Vector2(tx, c.position.y + 21), 15, Defs.LIGHT, Ui.bold())
		var bx := _use_tag(Vector2(tx, c.position.y + 27), u, text_end)
		Ui.text(root, clipped(brief(u), 13, text_end - bx), Vector2(bx, c.position.y + 40), 13, Defs.SOFT)
	if hot and not chip_hot:
		_shop_tip(u, c)

## Item background, edged in its tier's colour (faint when the player can't afford it):
## hover lightens it, the picked item (single left click) gets a gold outline, a warmer
## fill and a gold tab on its left edge.
func _shop_row_back(row: Rect2, k: int, hot: bool, afford: bool) -> void:
	var picked := k == _shop_pick
	var fill := Defs.SLATE_HI if hot else Defs.SLATE
	if picked:
		fill = Defs.SLATE_HI.lerp(Defs.GOLD_DEEP, 0.18)
	Ui.panel(root, row, fill, Color(Icons.tier_colour(k), 0.8 if afford else 0.3), 4, 1, false)
	if picked:
		root.draw_rect(row.grow(1.0), Defs.GOLD, false, 2.0)
		root.draw_rect(Rect2(row.position.x - 5, row.position.y + 10, 4, row.size.y - 20), Defs.GOLD)

## One recipe part: its icon, dimmed when missing, and a pip on the corner.
func _recipe_chip(r: Rect2, item: int, owned: bool) -> void:
	root.draw_rect(r.grow(1.5), Color(0, 0, 0, 0.9))
	Ui.item_icon(root, r, item)
	if not owned:
		root.draw_rect(r, Color(0.02, 0.03, 0.05, 0.55))
	root.draw_rect(r, Color(OWNED_C if owned else MISSING_C, 0.9), false, 1.5)
	_pip(Vector2(r.end.x + 1, r.position.y - 1), owned)

## Right of the console: the quick-buy slot (N buys the goal's next part), the stash
## (what the courier carries out) and the courier's state and buttons.
func _satchel(st: Dictionary) -> void:
	var lay := satchel_rects(_vp)
	rects.merge(lay, true)
	var r: Rect2 = lay["satchel"]
	Ui.frame(root, r, Color(Defs.INK, 0.96))
	var m := root.get_local_mouse_position()
	var q: Rect2 = lay["quick_buy"]
	var goal := int(st.get("goal", -1))
	var next := int(st.get("quick_next", -1))
	var qp := int(st.get("quick_price", -1))
	root.draw_rect(q.grow(2), Color(0, 0, 0, 0.9))
	if next >= 0:
		Ui.item_icon(root, q, next)
	else:
		root.draw_rect(q, Color(0.06, 0.09, 0.12))
	var qhot := q.has_point(m)
	root.draw_rect(q, Defs.GOLD if qhot else Color(Defs.GOLD_DEEP, 0.8), false, 1.5)
	Ui.text(root, Settings.label_for("quick_buy"), q.position + Vector2(4, 15), 13, Defs.LIGHT, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
	var tx := q.end.x + 12
	if goal >= 0 and next >= 0:
		Ui.text(root, String(battle.shop_items[goal][0]), Vector2(tx, q.position.y + 18), 15, Defs.GOLD, Ui.bold())
		var line := "Next: %s    •    %d g" % [battle.shop_items[next][0], qp] if qp >= 0 else "Next: %s    •    not sold here" % battle.shop_items[next][0]
		if qp < 0:
			var refusal: Dictionary = battle.bridge.purchase_plan(next)
			line = "Next: %s    •    %s" % [battle.shop_items[next][0], "no room" if String(refusal["reason"]) == "no_space" else "waiting for parts" if String(refusal["reason"]) == "waiting" else "unavailable here"]
		Ui.text(root, line, Vector2(tx, q.position.y + 40), 13, Defs.LIGHT if qp >= 0 and qp <= int(st["gold"]) else Defs.SOFT)
	elif goal >= 0 and int(st.get("quick_waiting", -1)) >= 0:
		Ui.text(root, String(battle.shop_items[goal][0]), Vector2(tx, q.position.y + 18), 15, Defs.GOLD, Ui.bold())
		Ui.text(root, "Paid    •    C brings the parts together", Vector2(tx, q.position.y + 40), 13, Defs.SOFT)
	else:
		Ui.text(root, "Quick-buy", Vector2(tx, q.position.y + 18), 15, Defs.LIGHT, Ui.bold())
		Ui.text(root, "Pick an upgrade in the shop, then Quick-buy", Vector2(tx, q.position.y + 40), 13, Defs.SOFT)
	if qhot and goal >= 0:
		_tooltip = _small_tip("Click, right-click or N buys the next part    •    Shift + right-click clears the goal", q)
	var auto: Rect2 = lay["quick_auto"]
	var auto_on := bool(st.get("auto_buy", true))
	var ahot := auto.has_point(m)
	Ui.panel(root, auto, Defs.SLATE_HI if ahot else Defs.SLATE, Defs.GOLD if auto_on else Color(Defs.SOFT, 0.5), 4, 1, false)
	Ui.mid(root, "AUTO", auto.get_center().x, auto.position.y + 17, 10, Defs.SOFT, Ui.bold())
	Ui.mid(root, "ON" if auto_on else "OFF", auto.get_center().x, auto.end.y - 10, 12, Defs.GOLD if auto_on else Defs.SOFT, Ui.bold())
	if ahot:
		_tooltip = _small_tip("Auto-buy %s    •    Click to turn it %s" % ["on" if auto_on else "off", "off" if auto_on else "on"], auto)
	# the stash
	Ui.text(root, "Stash", Vector2(r.position.x + 14, r.position.y + 95), 15, Defs.SOFT, Ui.bold())
	var counts: PackedInt32Array = st.get("stash", PackedInt32Array())
	var stash := ordered_stash(st)
	var has_stash := false
	for s in _stash_n:
		var c: Rect2 = lay["stash%d" % s]
		root.draw_rect(c.grow(1.5), Color(0, 0, 0, 0.9))
		var k: int = stash[s] if s < stash.size() else -1
		if k >= 0:
			has_stash = true
			Ui.item_icon(root, c, k)
			if k < counts.size() and counts[k] > 1 and tier_of(k) == 3:
				Ui.right(root, "%d" % counts[k], c.end.x - 3, c.end.y - 3, 13, Color.WHITE, Ui.bold(), 2)
			if _drag_active and _drag_from_zone == 2 and _drag_from_idx == s:
				root.draw_rect(c, Color(0.02, 0.04, 0.06, 0.55))
			if s == _stash_slot and k == _stash_item:
				root.draw_rect(c.grow(2), Color(Defs.TEAM[1], 0.65 + 0.35 * sin(_t * 9.0)), false, 3.0)
			if c.has_point(m):
				root.draw_rect(c, Color(1, 1, 1, 0.12))
				_tooltip = _small_tip("%s    •    Click or C: courier brings it    •    Drag at base shop    •    Right-click sells" % battle.shop_items[k][0], c)
		else:
			root.draw_rect(c, Color(0.06, 0.09, 0.12))
		root.draw_rect(c, Color(Defs.GOLD_DEEP, 0.6), false, 1.0)
	# the courier
	var cr := battle.courier_state
	var errand := String(cr.get("errand", "idle"))
	var status := "Courier at the fountain"
	var sc := Defs.SOFT
	match errand:
		"dead":
			status = "Courier slain    •    back in %d s" % ceili(float(cr.get("back_in", 0.0)))
			sc = MISSING_C
		"fetch":
			status = "Courier fetching your stash"
			sc = OWNED_C
		"deliver":
			status = "Courier bringing your items"
			sc = OWNED_C
		"return":
			status = "Courier heading home"
		_:
			if bool(cr.get("called", false)):
				status = "Courier setting out with your stash"
				sc = OWNED_C
	if bool(cr.get("refetch", false)):
		status += "    •    Refetch queued"
	Ui.text(root, status, Vector2(r.position.x + 14, r.end.y - 56), 13, sc)
	_button(lay["courier_go"], "Deliver    %s" % Settings.label_for("courier"), "courier_go", has_stash and errand != "dead", 15)
	_button(lay["courier_home"], "Home    Shift %s" % Settings.label_for("courier"), "courier_home", false, 15)

## A one-line hover card above rect `r`.
func _small_tip(s: String, r: Rect2) -> Tooltip:
	var tip := Tooltip.new()
	tip.line(s, 14, Defs.LIGHT)
	tip.place(Vector2(r.get_center().x, r.position.y - 8), _vp)
	return tip

func _death_recap(st: Dictionary) -> void:
	var sources := {}
	var order: Array = []
	var last := "Unknown"
	for h in _recap:
		var src := String(h[1])
		if not sources.has(src):
			sources[src] = 0.0
			order.append(src)
		sources[src] += float(h[2])
		last = src
	order.sort_custom(func(a, b): return sources[a] > sources[b])
	var rows := mini(order.size(), 4)
	var r := recap_rect(_vp, rows, _shop)
	var cx := r.get_center().x
	_block("recap", r)
	Ui.frame(root, r)
	Ui.mid(root, "Respawning in %d" % ceili(float(st["respawn"])), cx, r.position.y + 50, 32, Defs.GOLD, Ui.display())
	Ui.mid(root, "Final hit: %s    •    Last 8 seconds" % last.replace("minions", "creeps"), cx, r.position.y + 82, 17, Defs.LIGHT)
	var top := 1.0
	if rows > 0:
		top = maxf(sources[order[0]], 1.0)
	for k in rows:
		var y := r.position.y + 112 + k * 32
		Ui.text(root, String(order[k]).replace("minions", "creeps"), Vector2(r.position.x + 30, y + 4), 17, Defs.LIGHT)
		Ui.bar(root, Rect2(r.position.x + 230, y - 10, 230, 10), sources[order[k]] / top, Defs.TEAM[1])
		Ui.right(root, "%d" % sources[order[k]], r.end.x - 30, y + 4, 17, Defs.LIGHT, Ui.bold())
	var tip := "Use your escape, then H to walk home and heal."
	match last.replace("minions", "creeps"):
		"Tower", "Core":
			tip = "Let your creeps draw fire before you move in."
		"Fountain":
			tip = "Stay outside the red circle at the enemy base."
		"Melee creeps", "Ranged creeps":
			tip = "Wait for your wave before crossing the river."
	Ui.mid(root, tip, cx, r.end.y - 18, 16, Defs.SOFT)

func _scoreboard() -> void:
	var cx := _vp.x * 0.5
	var r := Rect2(cx - 520, 130, 1040, 640)
	_block("scoreboard", r)
	Ui.frame(root, r)
	Ui.mid(root, "Battle Report", cx, r.position.y + 56, 36, Defs.GOLD, Ui.display())
	_player_table(r, r.position.y + 100)

## The same ten players and columns on Tab and in the final report. The taller
## results panel leaves room for team headings instead of respawn timers.
func _player_table(r: Rect2, header_y: float, final := false) -> void:
	var cols := ["Hero", "Lv", "K", "D", "A", "LH", "DN", "Gold", "Damage", "Items"]
	var x0 := r.position.x
	var xs := [x0 + 40, x0 + 350, x0 + 405, x0 + 455, x0 + 505, x0 + 565, x0 + 620, x0 + 690, x0 + 780, x0 + 850]
	for j in cols.size():
		if j == 0 or j == 9:
			Ui.text(root, cols[j], Vector2(xs[j], header_y), 16, Defs.SOFT)
		else:
			Ui.mid(root, cols[j], xs[j], header_y, 16, Defs.SOFT)
	var m := root.get_local_mouse_position()
	var hover_item := -1
	var hover_rect := Rect2()
	for i in 10:
		var hs: Dictionary = battle.bridge.score_row(i)
		var team := int(hs["team"])
		var y := header_y + 40 + i * 46 + (18 if i >= 5 else 0)
		if final:
			y += 34 * (1 + i / 5)
			if i % 5 == 0:
				var band := Rect2(r.position.x + 20, y - 62, r.size.x - 40, 28)
				root.draw_rect(band, Color(Defs.TEAM[team], 0.15))
				Ui.text(root, Defs.TEAM_NAME[team], Vector2(xs[0], y - 42), 17, Defs.TEAM[team].lightened(0.2), Ui.bold())
		if i == Defs.me:
			root.draw_rect(Rect2(r.position.x + 20, y - 30, r.size.x - 40, 42), Color(Defs.GOLD, 0.08))
		var h := int(hs.get("hero", 0))
		var face := Rect2(xs[0], y - 25, 36, 36)
		_hero_badge(face, h, team)
		root.draw_rect(face, Defs.GOLD if i == Defs.me else Defs.TEAM[team], false, 1.5)
		var nm: String = Defs.HEROES[h % Defs.HEROES.size()] + ("   (you)" if i == Defs.me else "")
		Ui.text(root, nm, Vector2(xs[0] + 48, y), 20, Defs.TEAM[team].lightened(0.2), Ui.bold())
		if holds_ember(i):
			ember_mark(Vector2(xs[0] + 33, y - 22), 7.0)
		var vals := [hs["level"], hs["kills"], hs["deaths"], hs.get("assists", 0), hs["cs"], hs["denies"], hs.get("gold", "—"), int(hs["dealt"]) if hs.has("dealt") else "—"]
		for j in vals.size():
			Ui.mid(root, str(vals[j]), xs[j + 1], y, 19, Defs.GOLD if j == 6 else Defs.LIGHT)
		var slots: PackedInt32Array = hs.get("slots", PackedInt32Array())
		var ix := 0
		for k in slots:
			if k >= 0:
				var ir := Rect2(xs[9] + ix * 26, y - 20, 22, 22)
				Ui.item_icon(root, ir, k)
				var hot := ir.has_point(m)
				root.draw_rect(ir, Color.WHITE if hot else Color(Icons.tier_colour(k), 0.85), false, 1.5 if hot else 1.0)
				if active_of(k) >= 0:
					root.draw_rect(Rect2(ir.end.x - 5.5, ir.position.y + 0.5, 5.0, 5.0), Color(0, 0, 0, 0.85))
					root.draw_rect(Rect2(ir.end.x - 4.5, ir.position.y + 1.5, 3.0, 3.0), Icons.ACTIVE_C)
				if hot:
					hover_item = k
					hover_rect = ir
				ix += 1
		if not final and float(hs["respawn"]) > 0.0:
			Ui.right(root, "%ds" % ceili(float(hs["respawn"])), xs[1] - 26, y, 15, Defs.TEAM[1].lightened(0.3), Ui.bold())
	if hover_item >= 0 and hover_item < battle.shop_items.size():
		scoreboard_item_tooltip(battle.shop_items[hover_item], hover_item, hover_rect, _vp).draw(root)

func _modal() -> void:
	if settings_open():
		return
	var a := 1.0 if _end == 0 else clampf(_end_t * 1.5, 0.0, 1.0)
	root.draw_rect(Rect2(Vector2.ZERO, _vp), Color(0, 0, 0, 0.58 * a))
	var cx := _vp.x * 0.5
	if _end != 0:
		_results_backdrop(a)
		var report := Rect2(cx - 520, _vp.y * 0.5 - 424, 1040, 848)
		Ui.frame(root, report)
		var title := "Victory" if _end == 1 else "Defeat"
		Ui.mid(root, title, cx, report.position.y + 80, 62, Defs.GOLD if _end == 1 else Defs.TEAM[1].lightened(0.2), Ui.display(), 5)
		var sc := battle.bridge.score()
		Ui.mid(root, "%s    •    Dawn %d  –  %d Dusk" % [Defs.clock(battle.bridge.time()), sc[0], sc[1]], cx, report.position.y + 122, 24, Defs.LIGHT)
		_player_table(report, report.position.y + 166, true)
		if battle.net != null:
			# online: back to the session's lobby (the host may start another), or leave it
			_button(Rect2(cx - 460, report.end.y - 96, 440, 62), "Back to the Lobby", "btn_rematch", true)
			_button(Rect2(cx + 20, report.end.y - 96, 440, 62), "Return to Home Screen", "btn_home", false, 19)
			return
		_button(Rect2(cx - 460, report.end.y - 96, 290, 62), "Rematch", "btn_rematch", true)
		_button(Rect2(cx - 145, report.end.y - 96, 290, 62), "Choose Hero", "btn_menu", false)
		_button(Rect2(cx + 170, report.end.y - 96, 290, 62), "Return to Home Screen", "btn_home", false, 19)
		return
	var r := Rect2(cx - 430, 92, 860, 760)
	Ui.frame(root, r)
	var online_guest := battle.net != null and not battle.net.is_host()
	Ui.mid(root, "Menu" if online_guest else "Paused", cx, r.position.y + 88, 66, Defs.GOLD, Ui.display(), 5)
	if battle.net != null:
		Ui.mid(root, "The match goes on while this menu is open" if online_guest else "Paused for every player", cx, r.position.y + 116, 17, Defs.SOFT)
	var skills_k := "%s %s %s %s" % [Settings.label_for("skill_0"), Settings.label_for("skill_1"), Settings.label_for("skill_2"), Settings.label_for("skill_3")]
	var items_k := "%s – %s" % [Settings.label_for("item_0"), Settings.label_for("item_5")]
	var lines := [
		["Left-click", "Select & inspect unit   •   Confirm aimed spell / ward / TP"],
		["Right-click", "Move or attack under cursor   •   Cancel armed aim"],
		["%s then click  /  %s  /  %s" % [Settings.label_for("attack"), Settings.label_for("stop"), Settings.label_for("hold")], "Attack-move   /   Stop (cancels TP)   /   Hold"],
		[skills_k, "Hold to aim, release on field to cast   •   Ctrl + key learns"],
		["%s  /  Shop tile" % Settings.label_for("shop"), "Shop  •  Click: inspect  •  Right/2x: buy  •  Tab+click: goal"],
		["Quick-buy slot (%s)" % Settings.label_for("quick_buy"), "Click or right-click buys next  •  Goal auto-buys while AUTO on"],
		["%s  (Inventory)" % items_k, "Use item in slot   •   Watchlight: click   •   Scroll: like %s" % Settings.label_for("tp")],
		["Sell (Inv / Stash slot)", "Right-click inventory/stash slot at shop   •   Twice confirms"],
		["%s  /  Shift + %s" % [Settings.label_for("courier"), Settings.label_for("courier")], "Courier: deliver stash   /   Send home"],
		["%s  /  %s  /  %s  /  %s" % [Settings.label_for("home"), Settings.label_for("chat_wheel_1"), Settings.label_for("tp"), Settings.label_for("taunt")], "Walk home  /  Chat wheel  /  Teleport (Scroll)  /  Taunt"],
		["Tab  /  Alt", "Scoreboard / Range    •    Attacks uphill from below: 25% miss"],
		["Arrows, screen edge", "Pan camera   •   Middle-drag or Shift + left-drag"],
		["%s  /  Wheel" % Settings.label_for("select_hero"), "Centre on hero (hold to follow)   /   Zoom"],
		["Minimap  /  Alt+click", "Left: look, Right: move   /   Ping (Alt or Cmd + click)"],
		["M  /  F  /  Esc", "Audio   /   Fullscreen   /   Close or resume"],
	]
	# 24 px rows (baselines): 15 rows fit cleanly above the buttons
	for j in lines.size():
		var y := r.position.y + 132 + j * 24
		Ui.text(root, lines[j][0], Vector2(r.position.x + 48, y), 17, Defs.GOLD, Ui.bold())
		Ui.text(root, lines[j][1], Vector2(r.position.x + 286, y), 17, Defs.LIGHT)
	_button(Rect2(cx - 340, r.end.y - 196, 440, 60), "Resume", "btn_resume", true)
	_button(Rect2(cx + 120, r.end.y - 196, 220, 60), "Settings", "btn_settings", false, 20)
	if battle.net != null:
		# online there is no restart: leave (a bot takes your hero), or end it (the host)
		_button(Rect2(cx - 340, r.end.y - 118, 680, 56), "Leave the Match (a bot takes your hero)" if online_guest \
			else "End the Match for Everyone", "btn_home", false, 19)
		return
	_button(Rect2(cx - 340, r.end.y - 118, 210, 56), "Restart", "btn_rematch", false, 19)
	_button(Rect2(cx - 115, r.end.y - 118, 210, 56), "Choose Hero", "btn_menu", false, 19)
	_button(Rect2(cx + 110, r.end.y - 118, 230, 56), "Return to Home Screen", "btn_home", false, 17)

## Behind the final report, fading in with it: the painted vale (Battle requested it on a
## worker thread while loading; nothing waits if it isn't there), dimmed, and washed in
## the winning side's colour from that side's edge (Dawn holds the west, Dusk the east).
func _results_backdrop(a: float) -> void:
	var full := Rect2(Vector2.ZERO, _vp)
	var tex := Art.peek(Art.MENU)
	if tex:
		Art.cover(root, tex, full, 1.0, Vector2(0.5, 0.5), Color(0.42, 0.42, 0.46, a))
	var win := battle.bridge.winner()
	if win < 0:
		return
	var tint := Defs.TEAM[win]
	if win == 0:
		Art.band(root, full, 0, 0.0, _vp.x * 0.7, tint, 0.3 * a, 0.0)
	else:
		Art.band(root, full, 0, _vp.x * 0.3, _vp.x, tint, 0.0, 0.3 * a)
	Art.vignette(root, full, 0.7 * a)

func _button(r: Rect2, label: String, key: String, primary: bool, size := 22) -> void:
	rects[key] = r
	var hot := r.has_point(root.get_local_mouse_position())
	var fill := Defs.SLATE_HI if hot else Defs.SLATE
	if primary:
		fill = Defs.GOLD_DEEP.darkened(0.35) if not hot else Defs.GOLD_DEEP.darkened(0.1)
	Ui.panel(root, r, fill, Defs.GOLD if (primary or hot) else Color(Defs.GOLD, 0.55), 6, 2, false)
	Ui.mid(root, label, r.get_center().x, r.get_center().y + size * 0.36, size, Defs.LIGHT if not primary else Color.WHITE, Ui.bold())

## The buyback offer while dead: a button (or Y) once it's affordable and off cooldown.
func _economy(st: Dictionary) -> void:
	if float(st["hp"]) <= 0.0 and _end == 0:
		var cx := _vp.x * 0.5
		var cd := float(st["buyback_cd"])
		var cost := int(st["buyback_cost"])
		var ok := bool(st["can_buyback"])
		var msg := "Buy back now    •    Click    •    %d gold" % cost
		if cd > 0.0:
			msg = "Buyback ready in %ds" % ceili(cd)
		elif int(st["gold"]) < cost:
			msg = "Buyback costs %d gold    •    You have %d" % [cost, int(st["gold"])]
		var b := Rect2(cx - 250, _vp.y - 364, 500, 48)
		if st.get("ember_reviving", false):
			_block("ember_revive", b)
			Ui.panel(root, b, Defs.INK, Defs.GOLD, 6, 2)
			Ui.mid(root, "Tide Ember    •    Reviving here in %ds" % ceili(float(st["respawn"])), cx, b.end.y - 17, 19, Defs.GOLD, Ui.bold())
			return
		rects["buyback_btn"] = b
		var hot := ok and b.has_point(root.get_local_mouse_position())
		var fill := Defs.GOLD_DEEP.darkened(0.1 if hot else 0.35) if ok else Defs.INK
		Ui.panel(root, b, fill, Defs.GOLD if ok else Defs.SOFT, 6, 2)
		Ui.mid(root, msg, cx, b.end.y - 17, 19, Color.WHITE if ok else Defs.SOFT, Ui.bold())
