class_name Hud
extends CanvasLayer
## In-match interface, drawn immediate-mode at the 1920x1080 base canvas (wider/taller
## windows extend it): bottom console with a live 3D portrait, HP/MP/XP, four abilities
## with cooldown sweeps, rank pips and learn badges, six item slots and gold; minimap;
## top bar with score and clock; kill feed, announcer banners, toasts, danger warnings,
## death recap, shop, scoreboard (Tab), pause and victory/defeat screens.

const SLOT_NAMES := ["Q", "W", "E", "R"]
## The protection rules as the sim runs them (Game::invulnerable in src/sim.rs): an inner
## tower is protected while the outer tower of its lane stands; the core while every inner
## tower stands, so it opens once both towers of any one lane are down.
const TOWER_RULE := "Destroy the outer tower of this lane first"
const CORE_RULE := "Destroy both towers of any one lane first"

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
var _pings: Array = []        # [sim pos, age]
var _alert := ""
var _alert_t := 0.0
var _flash := [0.0, 0.0, 0.0, 0.0]
var _shop := false
var _pause := false
var _end := 0                 # 0 playing, 1 victory, 2 defeat
var _end_t := 0.0
var _recap: Array = []
var _drag_map := false
## Shop item the last single left click picked (-1 none): the details pane shows it;
## a right-click or a double-click on an item buys.
var _shop_pick := -1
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

func setup(b: Battle) -> void:
	battle = b
	layer = 5
	root = Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root.draw.connect(_draw_all)
	add_child(root)
	portrait = Portrait.new()
	add_child(portrait)
	portrait.setup(Vector2i(300, 300), false)
	portrait.show_unit(Models.name_for(Defs.K_HERO, b.hero, 0), 0)
	minimap_tex = b.world.minimap
	init_shop(b.hero)

## The shop's fixed data for hero `hero`: its suggested items, the stash's size and the
## shops away from the bases (setup calls it; probes without a world call it directly).
func init_shop(hero: int) -> void:
	_build = SimBridge.builds(hero)
	_early = SimBridge.build_early()
	_stash_n = SimBridge.stash_slots()
	_sites = SimBridge.shop_sites()
	_shop_data()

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
	[14, "body", 0], [13, "bold", 2], [12, "body", 0], [30, "display", 3], [34, "display", 0],
	[20, "display", 0], [20, "bold", 0], [16, "bold", 0], [16, "body", 0], [15, "body", 0],
	[14, "bold", 0], [13, "body", 0], [13, "bold", 0]]

func _warm_fonts() -> void:
	var abc := "ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789 •·%+-/:!?'()"
	for w in WARM_FONTS:
		var f: Font = Ui.display() if w[1] == "display" else (Ui.bold() if w[1] == "bold" else null)
		Ui.text(root, abc, Vector2(0, -40), w[0], Color(1, 1, 1, 0.02), f, HORIZONTAL_ALIGNMENT_LEFT, -1, w[2])

func alert(s: String, at: Vector2) -> void:
	_alert = s
	_alert_t = 3.0
	_pings.append([at, 0.0])

func flash_slot(i: int) -> void:
	if i >= 0 and i < 4:
		_flash[i] = 0.6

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

func modal() -> bool:
	return _pause or _end != 0

func mouse_over_ui() -> bool:
	if modal():
		return true
	var m := root.get_local_mouse_position()
	for k in rects:
		if (rects[k] as Rect2).has_point(m):
			return true
	return false

func blocks_edge_pan() -> bool:
	if modal() or _shop:
		return true
	var m := root.get_local_mouse_position()
	return rects.has("minimap") and (rects["minimap"] as Rect2).grow(16).has_point(m)

# ------------------------------------------------------------------ input

func _input(e: InputEvent) -> void:
	if battle == null or not battle.input_enabled:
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
			"btn_rematch":
				battle.leave.emit(true)
			"btn_menu":
				battle.leave.emit(false)
		if hit.begins_with("btn") and battle.audio:
			battle.audio.ui("ui_click")
		return
	if hit == "":
		return
	get_viewport().set_input_as_handled()
	var left := mb.button_index == MOUSE_BUTTON_LEFT
	if hit.begins_with("shop_row") or hit.begins_with("shop_rec") or hit.begins_with("shop_part") \
			or hit.begins_with("shop_into"):
		# buying is deliberate: right-click or double-click an item; a single left
		# click only picks it (the details pane shows its recipe). Headings, gaps and
		# the frame never buy.
		var i := shop_item_at(hit)
		if i < 0:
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
			_shop_tab = clampi(int(hit.substr(8)), 0, 2)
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
		if left:
			battle.quick_buy()
		elif mb.button_index == MOUSE_BUTTON_RIGHT:
			battle.clear_goal()
		return
	if hit == "courier_go" or hit == "courier_home":
		if left:
			battle.courier(hit == "courier_go")
		return
	if hit.begins_with("stash"):
		if mb.button_index == MOUSE_BUTTON_RIGHT:
			_stash_click(int(hit.substr(5)))
		elif left:
			battle.courier(true)
		return
	if hit == "minimap":
		var p := _map_point(m)
		if left and not battle.attack_armed:
			_drag_map = true
			battle.minimap_click(p, MOUSE_BUTTON_LEFT)
		else:
			battle.minimap_click(p, MOUSE_BUTTON_RIGHT)
		return
	if hit.begins_with("inv"):
		if mb.button_index == MOUSE_BUTTON_RIGHT:
			_sell_click(int(hit.substr(3)))
		elif left and _shop:
			# with the shop open, a click on a held item shows its recipe
			var slots: PackedInt32Array = battle.stats.get("slots", PackedInt32Array())
			var s := int(hit.substr(3))
			if s < slots.size() and slots[s] >= 0:
				pick_item(slots[s])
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
	elif hit == "bag":
		battle.toggle_shop()
	elif hit == "pause_btn":
		battle.set_paused(true)
	elif hit == "follow_btn":
		battle.rig.follow = true
	elif hit == "buyback_btn":
		battle.try_buyback()

## The shop item a shop hit name stands for: a grid cell ("shop_row<k>"), a suggested
## item ("shop_rec<j>"), a part in the picked item's recipe ("shop_part<j>") or what the
## picked item builds into ("shop_into<j>"); -1 for none.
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
	var stash := stash_slots(battle.stats.get("stash", PackedInt32Array()))
	if s >= stash.size():
		return
	var item: int = stash[s]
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

## Left click on a top-bar portrait inspects that hero (your own clears the inspect
## panel); a double click also moves the camera to it.
func _top_hero_click(i: int, double: bool) -> void:
	var b := i * Defs.U_STRIDE
	if b >= battle.cur.size():
		return
	var hidden := int(battle.cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0
	if i == 0 or hidden:
		battle.select(-1)
	else:
		battle.select(i)
	if double and not hidden and battle.cur[b + Defs.U_HP] > 0.0:
		if i == 0:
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

static func console_rect(vp: Vector2) -> Rect2:
	var cw := 1140.0
	var ch := 178.0
	return Rect2(maxf(vp.x * 0.5 - cw * 0.5, 340.0), vp.y - ch - 8.0, cw, ch)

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
## in reach, the hero's suggested items ("shop_rec0".."shop_rec7", SimBridge.builds),
## three tabs ("shop_tab0".."shop_tab2": Basics, Upgrades, Consumables), the open tab's
## items as a grid ("shop_row<k>", k a shop() index) and, right of the grid, the picked
## item's details ("shop_details"): its recipe tree with owned and missing parts, what
## it builds into ("shop_into0".."), "shop_buy" and, for an upgrade, "shop_goal" (make
## it the quick-buy goal). A right-click or a double-click on any item buys it; a single
## left click picks it.
const SHOP_W := 1000.0
const SHOP_H := 492.0
const SHOP_COLS := 7
const SHOP_CELL := Vector2(78, 94)
const SHOP_STEP := Vector2(84, 100)
const TAB_NAMES := ["Basics", "Upgrades", "Consumables"]
const REC_STEP := 52.0

static func shop_panel_rect(vp: Vector2) -> Rect2:
	return Rect2(vp.x - 16 - SHOP_W, 84, SHOP_W, SHOP_H)

## The picked item's details, right of the grid.
static func details_rect(vp: Vector2) -> Rect2:
	var r := shop_panel_rect(vp)
	var x := r.position.x + 24 + SHOP_COLS * SHOP_STEP.x + 8
	return Rect2(x, r.position.y + 116, r.end.x - 20 - x, r.size.y - 116 - 18)

## Every clickable piece of the shop with tab `tab` open (see shop_panel_rect).
static func shop_rects(vp: Vector2, tab := 0) -> Dictionary:
	var r := shop_panel_rect(vp)
	var out := {"shop_panel": r}
	var x0 := r.position.x
	var y0 := r.position.y
	var early := SimBridge.build_early()
	for j in 8:
		out["shop_rec%d" % j] = Rect2(x0 + 150 + j * REC_STEP + (12 if j >= early else 0), y0 + 62, 44, 44)
	for t in 3:
		out["shop_tab%d" % t] = Rect2(x0 + 24 + t * 196, y0 + 124, 188, 38)
	var items: Array = tab_items(tab)
	for n in items.size():
		out["shop_row%d" % items[n]] = Rect2(x0 + 24 + (n % SHOP_COLS) * SHOP_STEP.x,
			y0 + 174 + (n / SHOP_COLS) * SHOP_STEP.y, SHOP_CELL.x, SHOP_CELL.y)
	var d := details_rect(vp)
	out["shop_details"] = d
	out["shop_buy"] = Rect2(d.position.x + 14, d.end.y - 52, 196, 40)
	out["shop_goal"] = Rect2(d.position.x + 220, d.end.y - 52, d.size.x - 234, 40)
	return out

## The satchel, right of the console: the quick-buy slot ("quick_buy"), the stash
## ("stash0".."stash5") and the courier's buttons ("courier_go", "courier_home").
static func satchel_rect(vp: Vector2) -> Rect2:
	var con := console_rect(vp)
	var x := con.end.x + 12
	return Rect2(x, con.position.y, minf(vp.x - 14 - x, 400.0), con.size.y)

static func satchel_rects(vp: Vector2) -> Dictionary:
	var r := satchel_rect(vp)
	var out := {"satchel": r, "quick_buy": Rect2(r.position.x + 12, r.position.y + 12, 46, 46)}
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

## The "Space  Follow hero" button shows: the camera roams, the hero lives, and neither
## the shop nor an end screen covers the top of the screen, and no core is falling (the
## ending holds the camera on it).
func follow_button_shown() -> bool:
	return battle != null and battle.rig != null and not battle.rig.follow and battle.me_alive() \
		and not _shop and _end == 0 and battle.finale_t < 0.0

static var _tabs: Array = []          # shop indices per tab, cheapest first (hidden-shop basics last)
static var _inside: Array = []        # per shop index: PackedByteArray, 1 for every item in its tree
static var _into: Array = []          # per shop index: the completed items it is a direct part of
static var _active_of := PackedInt32Array()   # per shop index: its active_items() index, -1 none

## SimBridge.shop() worked into the tables the shop draws from, once.
static func _shop_data() -> void:
	if not _tabs.is_empty():
		return
	var shop := SimBridge.shop()
	var n := shop.size()
	var tabs: Array = [[], [], []]
	_into = []
	_active_of.resize(n)
	for k in n:
		var it: Array = shop[k]
		tabs[clampi(int(it[3]), 0, 2)].append(k)
		_into.append(PackedInt32Array())
		_active_of[k] = int(it[7])
	for u in n:
		for p in (shop[u][4] as PackedInt32Array):
			var into: PackedInt32Array = _into[p]
			into.append(u)
			_into[p] = into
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
	var key := func(k: int) -> int:
		return (100000 if int(shop[k][6]) == 4 else 0) + int(shop[k][2]) * 64 + k
	for t in 3:
		tabs[t].sort_custom(func(a: int, b: int) -> bool: return key.call(a) < key.call(b))
	_tabs = tabs

## Shop indices on tab `t` (0 Basics, 1 Upgrades, 2 Consumables), in grid order.
static func tab_items(t: int) -> Array:
	_shop_data()
	return _tabs[clampi(t, 0, 2)]

## The tab item `k` sits on.
static func item_tab(k: int) -> int:
	_shop_data()
	for t in 3:
		if (_tabs[t] as Array).has(k):
			return t
	return 0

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
		if (_tabs[2] as Array).has(k):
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
	if not _banners.is_empty():
		_banners[0][3] += dt
		if _banners[0][3] > 2.8:
			_banners.pop_front()
	for p in _pings:
		p[1] += dt
	_pings = _pings.filter(func(p): return p[1] < 3.0)
	root.queue_redraw()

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
	Perf.add_since("hud/minimap", t)
	t = Perf.start()
	_inspect()
	Perf.add_since("hud/inspect", t)
	t = Perf.start()
	_console(st)
	_satchel(st)
	Perf.add_since("hud/console", t)
	t = Perf.start()
	_status_chips(st)
	_messages(st)
	Perf.add_since("hud/messages", t)
	if _shop:
		_shop_panel(st)
	_economy(st)
	# Keep a hovered slot's description above toasts, status chips and the shop.
	if _tooltip != null:
		_tooltip.draw(root)
	if float(st["hp"]) <= 0.0 and _end == 0:
		_death_recap(st)
	_banner()
	if battle.scoreboard and not modal():
		_scoreboard()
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
	if me.distance_to(SimBridge.fountain(1)) <= SimBridge.fountain_radius():
		return "Enemy fountain    •    Leave the red zone"
	if battle.last_lock >= 0:
		var k := int(battle.cur[battle.last_lock * Defs.U_STRIDE + Defs.U_KIND])
		return ("Tower" if k == Defs.K_TOWER else "Core") + " targeting you    •    Retreat"
	if float(st["hp"]) / maxf(float(st["max_hp"]), 1.0) < 0.3:
		return "Low health    •    H to walk home"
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
	# left: personal tally
	var st: Dictionary = battle.stats
	var l := Rect2(14, 12, 330, 44)
	Ui.panel(root, l, Defs.INK, Color(Defs.SOFT, 0.4))
	Ui.fit(root, "%d / %d / %d    •    %d / %d LH / DN    •    Tab" % [st["kills"], st["deaths"], st.get("assists", 0), st["cs"], st["denies"]], l.get_center().x, l.position.y + 29, 18, Defs.LIGHT, 312)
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
		_button(Rect2(cx - 130, 80, 260, 40), "Space    Follow hero", "follow_btn", false, 17)

## Five portraits a side flanking the clock: each hero's face over a health strip; dead
## heroes darken under their respawn timer, the player's slot is framed in gold and the
## inspected hero's in white.
func _top_heroes() -> void:
	var cur := battle.cur
	var stride := Defs.U_STRIDE
	var mine := int(cur[Defs.U_TEAM])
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
		if i == 0:
			edge = Defs.GOLD
		elif i == battle.selected:
			edge = Color.WHITE
		root.draw_rect(r, edge, false, 2.0)

## A hero's face in `r`: its rendered head (Portrait.head) over the hero's accent colour,
## or the name's initial until a head exists (headless runs never render one).
func _hero_badge(r: Rect2, h: int, team: int) -> void:
	h = posmod(h, 10)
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

## A kill-feed line as runs of [text, colour, bold, width]: "Veyra (Dawn) slew Grimjaw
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

func _minimap() -> void:
	var r := _map_rect()
	rects["minimap"] = r
	Ui.frame(root, r.grow(8))
	if minimap_tex:
		root.draw_texture_rect(minimap_tex, r, false)
	else:
		root.draw_rect(r, Color(0.12, 0.2, 0.12))
	Fog.minimap(root, r)  # fog of war over the map (fog.gd)
	# fountains
	for t in 2:
		var f := _to_map(SimBridge.fountain(t))
		root.draw_circle(f, SimBridge.fountain_radius() / Defs.SIZE * r.size.x, Color(Defs.TEAM[t], 0.18))
	_mm_shrine()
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
			var p := _to_map(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]))
			var s := 6.0 if kind == Defs.K_TOWER else 9.0
			root.draw_rect(Rect2(p - Vector2(s, s), Vector2(s, s) * 2.0), Color(0, 0, 0, 0.85))
			root.draw_rect(Rect2(p - Vector2(s - 1.5, s - 1.5), Vector2(s - 1.5, s - 1.5) * 2.0), Defs.TEAM[int(cur[b + Defs.U_TEAM])].darkened(0.15))
		elif kind == Defs.K_MELEE or kind == Defs.K_RANGED:
			_mm_creeps.append(i)
		elif kind == Defs.K_HERO:
			_mm_heroes.append(i)
		elif kind == Defs.K_COURIER:
			# a courier: a small diamond in its team's colour
			var p := _to_map(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]))
			var d := PackedVector2Array([p + Vector2(0, -6), p + Vector2(5, 0), p + Vector2(0, 6), p + Vector2(-5, 0)])
			root.draw_colored_polygon(d, Color(0, 0, 0, 0.9))
			var e := PackedVector2Array([p + Vector2(0, -4.5), p + Vector2(3.5, 0), p + Vector2(0, 4.5), p + Vector2(-3.5, 0)])
			root.draw_colored_polygon(e, Defs.TEAM[int(cur[b + Defs.U_TEAM])].lightened(0.25))
	for i in _mm_creeps:
		var b := i * st
		var p := _to_map(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]))
		root.draw_rect(Rect2(p - Vector2(2, 2), Vector2(4, 4)), Defs.TEAM[int(cur[b + Defs.U_TEAM])])
	for i in _mm_heroes:
		var b := i * st
		var p := _to_map(Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]))
		var rad := 7.5 if i != 0 else 8.5
		root.draw_circle(p, rad + 1.5, Color(0, 0, 0, 0.9))
		root.draw_circle(p, rad, Defs.TEAM[int(cur[b + Defs.U_TEAM])])
		root.draw_circle(p, rad * 0.5, Defs.ACCENT[int(cur[b + Defs.U_HERO]) % 10])
		if i == 0:
			root.draw_arc(p, rad + 2.5, 0, TAU, 24, Defs.GOLD, 2.0, true)
	for pg in _pings:
		var p := _to_map(pg[0])
		var t: float = pg[1]
		for k in 2:
			var tt := fmod(t + k * 0.5, 1.0)
			root.draw_arc(p, 6.0 + tt * 26.0, 0, TAU, 32, Color(Defs.TEAM[1], 1.0 - tt), 2.5, true)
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
			root.draw_arc(p, s + 5.0 + 3.0 * t, -PI * 0.5, -PI * 0.5 + TAU * clampf(c / need, 0.0, 1.0), 20, Defs.TEAM[t], 2.5, true)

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
	var team := int(u["team"]) & 1
	var kind := int(u["kind"])
	var mine := team == int(battle.cur[Defs.U_TEAM])
	Ui.panel(root, r, Color(Defs.INK, 0.96), Color(Defs.TEAM[team], 0.8), 6, 2)
	var badge := Rect2(r.position.x + 14, r.position.y + 14, 80, 60)
	root.draw_rect(badge.grow(2), Color(0, 0, 0, 0.9))
	if kind == Defs.K_HERO:
		_hero_badge(badge, int(u["hero"]), team)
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
	Ui.bar(root, hr, clampf(hp / maxf(float(u["max_hp"]), 1.0), 0.0, 1.0), Color8(46, 160, 92) if mine else Color8(206, 62, 58))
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
	var state := _unit_state(u, kind, hp)
	if state[0] != "":
		Ui.fit(root, state[0], r.get_center().x, r.end.y - 16, 14, state[1], r.size.x - 24)

## Name and subtitle for the inspect panel.
func _unit_title(u: Dictionary, kind: int, team: int, mine: bool) -> Array:
	var side: String = Defs.TEAM_NAME[team]
	match kind:
		Defs.K_HERO:
			var h := posmod(int(u["hero"]), 10)
			return [Defs.HEROES[h], "Level %d    •    %s" % [int(u["level"]), "Ally" if mine else "Enemy"]]
		Defs.K_TOWER:
			return ["%s %s tower" % [side, "outer" if int(u["tier"]) == 0 else "inner"], "Ally" if mine else "Enemy"]
		Defs.K_CORE:
			return ["%s core" % side, "Defend it" if mine else "Destroy it to win"]
		Defs.K_COURIER:
			return ["%s courier" % side, "Carries your stash    •    C" if mine else "Kill it for a bounty"]
	var owner := int(u["owner"])
	if owner >= 0 and owner < 10:
		var oh := posmod(int(battle.cur[owner * Defs.U_STRIDE + Defs.U_HERO]), 10)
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
	for e in [["stun", "Stunned", Defs.STUN_C], ["silence", "Silenced", Defs.SILENCE_C], ["root", "Rooted", Defs.ROOT_C],
			["slow", "Slowed", Defs.SLOW_C], ["dot", "Poisoned", Defs.POISON_C], ["mark", "Bound", Defs.BLOOD_C],
			["shield", "Shielded", Color8(140, 200, 255)], ["haste", "Hasted", Defs.GOLD], ["invis", "Hidden", Defs.SILENCE_C],
			["rage", "Red Tempest", Defs.BLOOD_C], ["channel", "Channelling", Defs.LIGHT]]:
		if float(s.get(e[0], 0.0)) > 0.0:
			if parts.is_empty():
				col = e[2]
			parts.append(e[1])
			if parts.size() == 3:
				break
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
	# level badge with an XP ring
	var bc := Vector2(pr.end.x - 6, pr.end.y - 6)
	var xp_frac := clampf(float(st["xp"]) / maxf(float(st["xp_needed"]), 1.0), 0.0, 1.0)
	root.draw_circle(bc, 22, Color(0.03, 0.04, 0.05))
	root.draw_arc(bc, 19, -PI * 0.5, -PI * 0.5 + TAU * xp_frac, 40, Defs.GOLD, 4.0, true)
	root.draw_arc(bc, 22, 0, TAU, 40, Defs.GOLD_DEEP, 1.5, true)
	Ui.mid(root, str(st["level"]), bc.x, bc.y + 8, 22, Defs.LIGHT, Ui.display())
	# name, bars, stats
	var x1 := x0 + 190
	Ui.text(root, Defs.HEROES[hero], Vector2(x1, y0 + 38), 26, Defs.GOLD, Ui.display(), HORIZONTAL_ALIGNMENT_LEFT, -1, 3)
	Ui.text(root, Defs.TITLES[hero], Vector2(x1 + Ui.width_of(Defs.HEROES[hero], 26, Ui.display()) + 12, y0 + 37), 15, Defs.SOFT)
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
	_abilities(st, x0 + 530, y0 + 22)
	_items(st, x0 + cw - 222, y0 + 16)
	var m := root.get_local_mouse_position()
	if xr.grow_individual(0, 6, 0, 4).has_point(m) or m.distance_to(bc) < 24.0:
		var s := "Level %d    •    %d / %d XP" % [st["level"], float(st["xp"]), float(st["xp_needed"])]
		var tr := Rect2(x1, y0 - 48, Ui.width_of(s, 16) + 32, 36)
		Ui.panel(root, tr, Defs.INK, Defs.GOLD, 4, 1)
		Ui.text(root, s, tr.position + Vector2(16, 24), 16, Defs.LIGHT)

## The hero's numbers under the bars, two rows of four: damage, armour, attack speed and
## move speed; ability power, cooldown reduction, lifesteal and attack range.
func _stat_grid(st: Dictionary, x: float, y: float) -> void:
	var cells := stat_cells(st)
	for k in 8:
		var cx := x + (k % 4) * 84.0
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

## One tooltip number in its measure ("flat", "s", "%", "dist").
static func tip_value(v: float, measure: String) -> String:
	match measure:
		"s":
			return secs(v)
		"%":
			return "%d%%" % roundi(v * 100.0)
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
		"point", "unit":
			rows.append(["Cast range", "%d" % roundi(float(n["range"])), "", ""])
		"line":
			rows.append(["Length", "%d" % roundi(float(n["range"])), "", "%d wide" % roundi(radius * 2.0)])
		"cone":
			rows.append(["Reach", "%d" % roundi(float(n["range"])), "", "60° cone"])
	if radius > 0.0 and (aim == "point" or aim == "self" or (aim == "dash" and radius > 60.0)):
		rows.append(["Area", "%d" % roundi(radius), "", "radius"])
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
	return {"head": head, "rows": rows}

## The player's active effects as chips above the console, and the channel bar (the 2D
## client's hud.rs status_chips).
func _status_chips(st: Dictionary) -> void:
	if float(st["hp"]) <= 0.0 or not st.has("status"):
		return
	var s: Dictionary = st["status"]
	var chips: Array = []
	var add := func(on: bool, text: String, c: Color) -> void:
		if on:
			chips.append([text, c])
	add.call(s["stun"] > 0.0, "Stunned %.1f" % s["stun"], Defs.STUN_C)
	add.call(s["silence"] > 0.0, "Silenced %.1f" % s["silence"], Defs.SILENCE_C)
	add.call(s["root"] > 0.0, "Rooted %.1f" % s["root"], Defs.ROOT_C)
	add.call(s["slow"] > 0.0, "Slowed %d%%" % roundi(s["slow_pct"] * 100.0), Defs.SLOW_C)
	add.call(s["dot"] > 0.0, "Poisoned %.1f" % s["dot"], Defs.POISON_C)
	add.call(s["mark"] > 0.0, "Bound %.1f" % s["mark"], Defs.BLOOD_C)
	add.call(s["shield"] > 0.0, "Shield %d" % roundi(s["shield"]), Color8(140, 200, 255))
	add.call(s["haste"] > 0.0, "Haste %.1f" % s["haste"], Defs.GOLD)
	add.call(s["armor_t"] > 0.0, "Armour +%d" % roundi(s["armor"]), Defs.STONE_C)
	add.call(s["invis"] > 0.0, "Hidden %.1f" % s["invis"], Defs.SILENCE_C)
	add.call(s["venom"] > 0.0, "Venom %.1f" % s["venom"], Defs.POISON_C)
	add.call(s["frenzy"] > 0.0, "Frenzy %.1f" % s["frenzy"], Defs.BLOOD_C)
	add.call(s["rage"] > 0.0, "Red Tempest %.1f" % s["rage"], Defs.BLOOD_C)
	add.call(s["spin"] > 0.0, "Whirlwind %.1f" % s["spin"], Defs.LIGHT)
	var con: Rect2 = rects.get("console", Rect2(340, _vp.y - 186, 1140, 178))
	for k in mini(chips.size(), 8):
		var r := Rect2(con.position.x + 190 + (k % 4) * 118, con.position.y - 36 - (k / 4) * 32, 112, 27)
		var c: Color = chips[k][1]
		Ui.panel(root, r, Color(Defs.INK, 0.94), Color(c, 0.8), 4, 1, false)
		Ui.fit(root, chips[k][0], r.get_center().x, r.end.y - 8, 15, c, 104)
	if s["channel"] > 0.0:
		var hero: int = battle.hero
		var sname: String = battle.spells[clampi(int(s["channel_slot"]), 0, 3)][0]
		var cr := Rect2(_vp.x * 0.5 - 150, con.position.y - 120, 300, 44)
		Ui.panel(root, cr, Color(Defs.INK, 0.94), Defs.ACCENT[hero % 10], 4, 1, false)
		Ui.mid(root, "Channelling %s" % sname, cr.get_center().x, cr.position.y + 22, 17, Defs.LIGHT, Ui.bold())
		Ui.bar(root, Rect2(cr.position.x + 16, cr.end.y - 13, cr.size.x - 32, 6), clampf(s["channel"] / 3.05, 0.0, 1.0), Defs.ACCENT[hero % 10])

func _abilities(st: Dictionary, x: float, y: float) -> void:
	var hero: int = battle.hero
	var cd: PackedFloat32Array = st["cd"]
	var ranks: PackedInt32Array = st["ranks"]
	var learn: PackedInt32Array = st["can_learn"]
	var points := int(st["points"])
	var totals: PackedFloat32Array = st.get("cd_total", PackedFloat32Array())
	var m := root.get_local_mouse_position()
	var hover := -1
	for i in 4:
		var r := Rect2(x + i * 98, y, 84, 84)
		rects["ability%d" % i] = r
		var spell: Array = battle.spells[i]
		var rank := ranks[i]
		var mana_ok := float(st["mana"]) >= float(spell[2])
		var ready := rank > 0 and cd[i] <= 0.0 and mana_ok
		root.draw_rect(r.grow(3), Color(0, 0, 0, 0.9))
		Ui.spell_icon(root, r, hero, i, rank > 0)
		if rank > 0 and cd[i] > 0.0:
			var total: float = totals[i] if i < totals.size() else float(spell[3])
			Ui.sweep(root, r, clampf(cd[i] / maxf(total, 0.1), 0.0, 1.0))
			Ui.mid(root, ("%.1f" if cd[i] < 10.0 else "%d") % cd[i], r.get_center().x, r.get_center().y + 12, 30, Color.WHITE, Ui.display(), 4)
		elif rank > 0 and not mana_ok:
			root.draw_rect(r, Color(0.1, 0.2, 0.6, 0.45))
		elif rank == 0:
			root.draw_rect(r, Color(0, 0, 0, 0.45))
			var need := SimBridge.rank_level(i, 0)
			var label := "Learn" if learn[i] else ("Lv %d" % need if int(st["level"]) < need else "")
			Ui.mid(root, label, r.get_center().x, r.get_center().y + 7, 17, Defs.GOLD if learn[i] else Defs.SOFT, Ui.bold(), 3)
		var border := Defs.GOLD if ready else Color(Defs.SOFT, 0.5)
		if battle.aim_slot == i:
			border = Color.WHITE
		root.draw_rect(r, border, false, 2.0)
		if _flash[i] > 0.0:
			root.draw_rect(r.grow(_flash[i] * 10.0), Color(Defs.GOLD, _flash[i]), false, 3.0)
		# hotkey tab and mana cost
		root.draw_rect(Rect2(r.position, Vector2(22, 22)), Color(0, 0, 0, 0.75))
		Ui.mid(root, SLOT_NAMES[i], r.position.x + 11, r.position.y + 17, 15, Defs.LIGHT, Ui.bold())
		if float(spell[2]) > 0.0:
			Ui.right(root, "%d" % float(spell[2]), r.end.x - 4, r.end.y - 5, 14, Color8(140, 190, 255), Ui.bold(), 3)
		# rank pips
		var mx := SimBridge.max_rank(i)
		for k in mx:
			var pw := 84.0 / mx - 4.0
			var pr := Rect2(r.position.x + k * (pw + 4.0) + 2.0, r.end.y + 6, pw, 6)
			root.draw_rect(pr, Defs.ACCENT[hero] if k < rank else Color(0.03, 0.05, 0.07))
			if k >= rank:
				root.draw_rect(pr, Color(Defs.SOFT, 0.5), false, 1.0)
		Ui.fit(root, String(spell[0]), r.get_center().x, r.end.y + 32, 14, Defs.LIGHT if rank > 0 else Defs.SOFT, 96)
		if learn[i]:
			var b := Rect2(r.end.x - 20, r.position.y - 16, 32, 32)
			rects["learn%d" % i] = b
			var pulse := 0.75 + 0.25 * sin(_t * 5.0)
			root.draw_circle(b.get_center(), 15, Color(0, 0, 0, 0.8))
			root.draw_circle(b.get_center(), 13, Color(Defs.GOLD, pulse))
			Ui.mid(root, "+", b.get_center().x, b.get_center().y + 9, 26, Defs.INK, Ui.bold())
		if r.has_point(m):
			hover = i
	if points > 0:
		var s := "%d skill point%s    •    Ctrl + Q W E R or click +" % [points, "s" if points > 1 else ""]
		var w := Ui.width_of(s, 16) + 40
		var pr := Rect2(x + 190 - w * 0.5, y - 62, w, 30)
		Ui.panel(root, pr, Defs.INK, Color(Defs.GOLD, 0.6), 4, 1)
		Ui.mid(root, s, pr.get_center().x, pr.end.y - 9, 16, Defs.GOLD)
	if hover >= 0:
		_tooltip = spell_tooltip(battle.bridge.ability_numbers(hover), hover, _vp)

## One layout for drawing and for the font/overlap probe. Runs use the same baseline
## coordinates as Ui.text. The content determines both dimensions of the frame.
class Tooltip:
	const PAD := Vector2(18, 14)
	var panel := Rect2()
	var runs: Array[Dictionary] = []
	var y := 0.0

	func put(s: String, size: int, color: Color, font: Font, x := 0.0) -> void:
		var pos := PAD + Vector2(x, y + font.get_ascent(size))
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

	func place(bottom_center: Vector2, vp: Vector2) -> void:
		var origin := bottom_center - panel.size * Vector2(0.5, 1)
		var margin := Vector2(14, 14)
		panel.position = origin.round().clamp(margin, vp - panel.size - margin)

	func draw(canvas: CanvasItem) -> void:
		Ui.panel(canvas, panel, Defs.INK, Defs.GOLD)
		for run in runs:
			Ui.text(canvas, run.text, panel.position + run.pos, run.size, run.color, run.font)

static func spell_tooltip(n: Dictionary, slot: int, vp: Vector2) -> Tooltip:
	var tip := ability_tip(n)
	var layout := Tooltip.new()
	layout.line(n.name, 24, Defs.GOLD, Ui.display())
	layout.line(tip.head, 16, Defs.SOFT)
	layout.y += 5
	layout.wrap(n.desc, 19, minf(650, vp.x - 64))
	layout.y += 6
	for row in tip.rows:
		layout.put(row[0], 15, Defs.SOFT, Ui.body())
		layout.put(row[1], 16, Defs.LIGHT, Ui.bold(), 190)
		if row[2] != "":
			layout.put("→ " + row[2], 16, BUFFED, Ui.body(), 280)
		if row[3] != "":
			layout.put(row[3], 14, Color(Defs.GOLD, 0.85), Ui.body(), 410)
		layout.y += Ui.bold().get_height(16) + 3
	layout.y += 5
	var hint := "Hold %s to aim, release to cast    •    Right-click cancels" % SLOT_NAMES[slot]
	if n.aim == "self":
		hint = "Press %s to cast" % SLOT_NAMES[slot]
	layout.line(hint, 14, Defs.SOFT)
	layout.place(console_rect(vp).position + Vector2(720, -48), vp)
	return layout

static func item_tooltip(it: Array, k: int, can_sell: bool, vp: Vector2) -> Tooltip:
	var layout := Tooltip.new()
	layout.line(it[0], 20, Defs.GOLD, Ui.display())
	var body := String(it[1])
	var cooldown := body.rfind(" (") if body.ends_with(" cooldown)") else -1
	layout.wrap(body.left(cooldown) if cooldown >= 0 else body, 16, minf(400, vp.x - 64))
	if cooldown >= 0:
		layout.line(body.substr(cooldown + 2).trim_suffix(")"), 16, Defs.SOFT)
	if can_sell:
		layout.y += 4
		layout.line("Right-click to sell for %d g" % SimBridge.sell_value(k), 14, Defs.SOFT)
	var console := console_rect(vp)
	layout.place(Vector2(console.end.x - 120, console.position.y - 90), vp)
	return layout

## The inventory, slots 1 to 6 (SimBridge hero_state "slots"): each item keeps the slot it
## landed in; keys 1-6 use it, a right-click sells it at a shop.
func _items(st: Dictionary, x: float, y: float) -> void:
	var slots: PackedInt32Array = st.get("slots", PackedInt32Array())
	var counts: PackedInt32Array = st["items"]
	var m := root.get_local_mouse_position()
	var hover := -1
	for s in 6:
		var r := Rect2(x + (s % 3) * 70, y + (s / 3) * 70, 62, 62)
		root.draw_rect(r.grow(2), Color(0, 0, 0, 0.9))
		var k: int = slots[s] if s < slots.size() else -1
		if k >= 0:
			rects["inv%d" % s] = r
			Ui.item_icon(root, r, k)
			_active_overlay(st, r, k)
			if counts[k] > 1:
				Ui.right(root, "%d" % counts[k], r.end.x - 4, r.end.y - 5, 13, Color.WHITE, Ui.bold(), 2)
			if r.has_point(m):
				hover = k
		else:
			root.draw_rect(r, Color(0.06, 0.09, 0.12))
		root.draw_rect(r, Color(Defs.GOLD_DEEP, 0.7), false, 1.5)
		Ui.text(root, "%d" % (s + 1), r.position + Vector2(4, 15), 13, Defs.LIGHT if k >= 0 else Color(Defs.SOFT, 0.5), Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
		if s == _sell_slot and k >= 0 and k == _sell_item:
			var pulse := 0.65 + 0.35 * sin(_t * 9.0)
			root.draw_rect(r, Color(0.3, 0.02, 0.02, 0.45))
			root.draw_rect(r.grow(2), Color(Defs.TEAM[1], pulse), false, 3.0)
			Ui.mid(root, "Sell?", r.get_center().x, r.get_center().y + 6, 15, Color.WHITE, Ui.bold(), 3)
	var g := Rect2(x - 2, y - 56, 212, 40)
	rects["bag"] = g
	var hot := g.has_point(m)
	Ui.panel(root, g, Defs.SLATE_HI if hot else Defs.INK, Defs.GOLD)
	root.draw_circle(g.position + Vector2(22, 20), 9, Defs.GOLD)
	root.draw_circle(g.position + Vector2(22, 20), 5, Defs.GOLD_DEEP)
	Ui.text(root, "%d" % int(st["gold"]), g.position + Vector2(38, 28), 22, Defs.GOLD, Ui.bold())
	Ui.right(root, "Close  B" if _shop else "Shop  B", g.end.x - 12, g.position.y + 27, 16, Defs.LIGHT)
	_favor_chip(st, Rect2(g.position.x, g.position.y - 40, g.size.x, 32))
	if hover >= 0:
		_tooltip = item_tooltip(battle.shop_items[hover], hover, int(st.get("reach", 0)) != 0, _vp)

## An item with a use in the inventory: its cooldown sweep and the seconds left.
func _active_overlay(st: Dictionary, r: Rect2, k: int) -> void:
	var j := active_of(k)
	if j < 0:
		return
	var cd: PackedFloat32Array = st.get("item_cd", PackedFloat32Array())
	var tot: PackedFloat32Array = st.get("item_cd_total", PackedFloat32Array())
	if j < cd.size() and j < tot.size() and cd[j] > 0.0:
		Ui.sweep(root, r, clampf(cd[j] / maxf(tot[j], 0.1), 0.0, 1.0))
		Ui.mid(root, "%d" % ceili(cd[j]), r.get_center().x, r.get_center().y + 11, 30, Color.WHITE, Ui.display(), 3)

## The Gloamwell's Favor, above the gold: ours (seconds left), else the enemy's.
func _favor_chip(st: Dictionary, r: Rect2) -> void:
	var sh: Dictionary = battle.shrine
	var favor: PackedFloat32Array = sh.get("favor", PackedFloat32Array([0, 0]))
	var me := int(st.get("team", 0))
	var t := me if favor[me] > 0.0 else 1 - me
	if favor[t] <= 0.0:
		return
	var col: Color = Battle.SHRINE_COL if t == me else Defs.TEAM[t].lightened(0.2)
	Ui.panel(root, r, Color(Defs.INK, 0.92), col)
	var left := clampf(favor[t] / maxf(float(sh.get("favor_time", 60.0)), 1.0), 0.0, 1.0)
	root.draw_rect(Rect2(r.position + Vector2(2, r.size.y - 5), Vector2((r.size.x - 4) * left, 3)), col)
	var label := "Gloamwell's Favor" if t == me else "%s holds the Favor" % Defs.TEAM_NAME[t]
	Ui.text(root, label, r.position + Vector2(12, 21), 15, col, Ui.bold())
	Ui.right(root, "%d s" % ceili(favor[t]), r.end.x - 10, r.position.y + 21, 15, Defs.LIGHT, Ui.bold())

func _messages(st: Dictionary) -> void:
	var cx := _vp.x * 0.5
	var w := _warning(st)
	if w != "":
		var r := Rect2(cx - 260, _vp.y - 300, 520, 46)
		Ui.panel(root, r, Defs.INK, Defs.TEAM[1])
		Ui.mid(root, w, cx, r.end.y - 15, 20, Defs.LIGHT, Ui.bold())
		return
	if _alert_t > 0.0:
		var r := Rect2(cx - 240, _vp.y - 300, 480, 42)
		Ui.panel(root, r, Defs.INK, Defs.TEAM[1])
		Ui.mid(root, _alert, cx, r.end.y - 14, 19, Defs.LIGHT)
		return
	var msg := ""
	if _toast_t > 0.0:
		msg = _toast
	elif battle.bridge.time() < 12.0:
		msg = "Wait for your wave    •    Stay behind it    •    H to walk home"
	elif battle.aim_slot >= 0:
		var spell_name: String = battle.spells[battle.aim_slot][0]
		if bool(battle.aim_plan.get("walk", false)):
			msg = "%s    •    Out of range: walks into range, then casts    •    Right-click to cancel" % spell_name
		else:
			msg = "%s    •    Release to cast    •    Right-click to cancel" % spell_name
	elif battle.attack_armed:
		msg = "Attack-move    •    Click a target or the ground"
	if msg != "":
		var tw := Ui.width_of(msg, 19) + 60
		var r := Rect2(cx - tw * 0.5, _vp.y - 300, tw, 42)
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

## Copies of each item the player owns: the inventory and the stash.
func _have(st: Dictionary) -> PackedInt32Array:
	var have: PackedInt32Array = (st["items"] as PackedInt32Array).duplicate()
	var stash: PackedInt32Array = st.get("stash", PackedInt32Array())
	for k in mini(have.size(), stash.size()):
		have[k] += stash[k]
	return have

## The shop (see shop_rects): title and shops in reach, the suggested items, the tabs,
## the open tab's grid and the picked item's details.
func _shop_panel(st: Dictionary) -> void:
	var lay := shop_rects(_vp, _shop_tab)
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
	for t in 3:
		var tr: Rect2 = lay["shop_tab%d" % t]
		var on := t == _shop_tab
		var fill := Defs.GOLD_DEEP.darkened(0.3) if on else (Defs.SLATE_HI if tr.has_point(m) else Defs.SLATE)
		Ui.panel(root, tr, fill, Defs.GOLD if on else Color(Defs.GOLD, 0.45), 5, 2 if on else 1, false)
		Ui.mid(root, TAB_NAMES[t], tr.get_center().x, tr.end.y - 12, 17, Color.WHITE if on else Defs.LIGHT, Ui.bold())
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

## The open tab's items: icon, what each costs the player now (owned parts count),
## owned copies, and marks for items of the quick-buy goal and those sold away from base.
func _grid(st: Dictionary, lay: Dictionary, have: PackedInt32Array, m: Vector2) -> void:
	var gold := int(st["gold"])
	var goal := int(st.get("goal", -1))
	for k in tab_items(_shop_tab):
		var c: Rect2 = lay["shop_row%d" % k]
		var hot := c.has_point(m)
		var price := battle.bridge.price(k)
		var afford := gold >= price
		_shop_row_back(c, k, hot, afford)
		var ic := Rect2(c.position.x + 9, c.position.y + 6, 60, 60)
		root.draw_rect(ic.grow(1.5), Color(0, 0, 0, 0.9))
		Ui.item_icon(root, ic, k)
		var sold := int(battle.shop_items[k][6])
		if sold == 4:
			_corner(ic, HIDDEN_C)
		elif sold & 2:
			_corner(ic, SIDE_C)
		if goal >= 0 and (k == goal or goes_into(goal, k)):
			root.draw_circle(ic.position + Vector2(7, 7), 5.0, Color(0, 0, 0, 0.9))
			root.draw_circle(ic.position + Vector2(7, 7), 3.5, Defs.GOLD)
		if have[k] > 0:
			_pip(Vector2(ic.end.x - 2, ic.position.y + 2), true)
			if have[k] > 1:
				Ui.right(root, "%d" % have[k], ic.end.x - 4, ic.end.y - 4, 13, Color.WHITE, Ui.bold(), 2)
		Ui.mid(root, "%d" % price, c.get_center().x, c.end.y - 9, 16, Defs.GOLD if afford else Color(Defs.SOFT, 0.6), Ui.bold())
		if hot and k != _shop_pick:
			_shop_tip(k, c)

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

## Hover card for shop item `k`, left of the shop panel level with `cell`.
func _shop_tip(k: int, cell: Rect2) -> void:
	var it: Array = battle.shop_items[k]
	var tip := Tooltip.new()
	tip.line(String(it[0]), 20, Defs.GOLD, Ui.display())
	tip.line(_kind_line(k), 14, Defs.SOFT)
	tip.y += 4
	tip.wrap(String(it[1]), 15, 360)
	tip.y += 4
	tip.line("Right-click or double-click to buy    •    Click for its recipe", 13, Defs.SOFT)
	var panel: Rect2 = rects.get("shop_panel", shop_panel_rect(_vp))
	var w := tip.panel.size.x
	tip.place(Vector2(panel.position.x - 14 - w * 0.5, maxf(cell.end.y, panel.position.y + tip.panel.size.y)), _vp)
	_tooltip = tip

## "Basic    •    Base and side shops", "Upgrade    •    2 450 g in all", ...
func _kind_line(k: int) -> String:
	var it: Array = battle.shop_items[k]
	var sold := int(it[6])
	var where := "Hidden shops only" if sold == 4 else ("Base and side shops" if sold & 2 else "Base shop")
	match int(it[3]):
		1:
			return "Upgrade    •    %d g in all" % int(it[2])
		2:
			return "Consumable    •    %s    •    Stacks" % where
	return "Basic    •    %s" % where

## Description lines for the details pane, wrapped once per item and size.
var _wraps := {}

func _wrapped(s: String, size: int, width: float) -> PackedStringArray:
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

## The picked item: name, kind and where it is sold, what it does, its recipe tree
## (owned parts green, missing red, then the recipe's gold) or what it builds into, and
## the buy and quick-buy buttons.
func _details(st: Dictionary, lay: Dictionary, have: PackedInt32Array, m: Vector2) -> void:
	var d: Rect2 = lay["shop_details"]
	Ui.panel(root, d, Color(Defs.SLATE, 0.55), Color(Defs.GOLD, 0.35), 6, 1, false)
	var k := _shop_pick
	if k < 0 or k >= battle.shop_items.size():
		rects.erase("shop_buy")
		rects.erase("shop_goal")
		var lines := ["Click an item to see its recipe", "Right-click or double-click buys it",
			"T buys your quick-buy goal's next part", "Away from shops, buys wait in the stash",
			"C sends the courier with your stash"]
		for j in lines.size():
			Ui.mid(root, lines[j], d.get_center().x, d.position.y + 48 + j * 30, 15 if j == 0 else 14, Defs.LIGHT if j == 0 else Defs.SOFT)
		_legend(Vector2(d.position.x + 18, d.end.y - 30))
		return
	var it: Array = battle.shop_items[k]
	var x := d.position.x + 14
	var y := d.position.y + 12
	var ic := Rect2(x, y, 56, 56)
	root.draw_rect(ic.grow(2), Color(0, 0, 0, 0.9))
	Ui.item_icon(root, ic, k)
	Ui.text(root, String(it[0]), Vector2(x + 68, y + 24), 20, Defs.LIGHT, Ui.bold())
	Ui.text(root, _kind_line(k), Vector2(x + 68, y + 46), 14, Defs.SOFT)
	var ty := y + 86
	var lines := _wrapped(String(it[1]), 15, d.size.x - 28)
	for j in mini(lines.size(), 5):
		Ui.text(root, lines[j], Vector2(x, ty + j * 18), 15, Defs.LIGHT)
	ty += mini(lines.size(), 5) * 18 + 4
	if int(it[3]) == 1:
		_recipe_tree(st, k, Vector2(x, ty), have, m)
	else:
		_builds_into(k, Vector2(x, ty), m)
	# where it stands now, then the buttons
	var gold := int(st["gold"])
	var price := battle.bridge.price_now(k)
	var reach := int(st.get("reach", 0))
	var sold := int(it[6])
	var status := ""
	var sc := Defs.SOFT
	if price < 0:
		sc = MISSING_C
		if sold == 4 and reach & 4 == 0:
			status = "Sold only at the hidden shops"
		elif int(it[7]) >= 0 and have[k] > 0 and int(it[3]) != 2:
			status = "You own one already"
		else:
			status = "No room in the inventory or the stash"
	elif price > gold:
		sc = MISSING_C
		status = "Need %d more gold" % (price - gold)
	elif reach == 0 or (int(it[3]) != 1 and sold & reach == 0):
		status = "Goes to your stash    •    C sends the courier"
	else:
		sc = OWNED_C
		status = "Lands in your bag"
	if have[k] > 0:
		status = "Owned × %d    •    %s" % [have[k], status]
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

## Recipe tree of completed item `k` (recipe_marks): its parts left to right
## ("shop_part<j>", owned green, missing red; a completed part shows its own parts in a
## strip under it), then the recipe gold (paid or not).
func _recipe_tree(st: Dictionary, k: int, at: Vector2, have: PackedInt32Array, m: Vector2) -> void:
	var marks := recipe_marks(battle.shop_items, k, have, st.get("recipes", PackedInt32Array()))
	Ui.text(root, "Recipe", at + Vector2(0, 14), 15, Defs.GOLD, Ui.bold())
	var x := at.x
	var y := at.y + 22
	var parts: Array = marks[0]
	for j in parts.size():
		var part: Array = parts[j]
		var p: int = part[0]
		var c := Rect2(x, y, 40, 40)
		rects["shop_part%d" % j] = c
		_recipe_chip(c, p, part[1])
		if c.has_point(m):
			root.draw_rect(c, Color(1, 1, 1, 0.12))
			_shop_tip(p, c)
		var sub: Array = part[2]
		if not sub.is_empty():
			# a completed part: its own recipe in a strip under it
			root.draw_rect(Rect2(x - 4, y + 46, sub.size() * 30 + 56, 32), Color(0, 0, 0, 0.35))
			root.draw_line(Vector2(x + 20, y + 41), Vector2(x + 20, y + 46), Color(Defs.GOLD, 0.6), 1.5)
			var sx := x
			for q: Array in sub:
				_recipe_chip(Rect2(sx, y + 50, 24, 24), q[0], q[1])
				sx += 30
			_recipe_gold(Rect2(sx, y + 50, 46, 24), int(battle.shop_items[p][5]), part[3], 13)
		x += 40
		Ui.mid(root, "+", x + 10, y + 27, 17, Defs.SOFT, Ui.bold())
		x += 20
	_recipe_gold(Rect2(x, y + 4, 64, 32), int(battle.shop_items[k][5]), marks[1], 14)
	var into: PackedInt32Array = _into[k]
	if not into.is_empty():
		var names := PackedStringArray()
		for u in into:
			names.append(String(battle.shop_items[u][0]))
		Ui.text(root, "Builds into " + ", ".join(names), Vector2(at.x, y + 102), 13, Defs.SOFT)

## The recipe's own gold in a tree: a tag, green-edged once paid.
func _recipe_gold(r: Rect2, gold: int, paid: bool, size: int) -> void:
	Ui.panel(root, r, Color(0.16, 0.12, 0.05, 0.95), OWNED_C if paid else Color(Defs.GOLD, 0.7), 4, 1, false)
	Ui.mid(root, "%d g" % gold, r.get_center().x, r.get_center().y + size * 0.36, size, Defs.GOLD, Ui.bold())
	_pip(Vector2(r.end.x - 1, r.position.y + 1), paid)

## What basic item `k` builds into ("shop_into<j>": a click picks one).
func _builds_into(k: int, at: Vector2, m: Vector2) -> void:
	var into: PackedInt32Array = _into[k]
	if into.is_empty():
		if int(battle.shop_items[k][3]) == 2:
			Ui.text(root, "Used up as you use it    •    Stacks in one slot", at + Vector2(0, 14), 14, Defs.SOFT)
		return
	Ui.text(root, "Builds into", at + Vector2(0, 14), 15, Defs.GOLD, Ui.bold())
	for j in mini(into.size(), 7):
		var c := Rect2(at.x + j * 46, at.y + 22, 40, 40)
		rects["shop_into%d" % j] = c
		root.draw_rect(c.grow(1.5), Color(0, 0, 0, 0.9))
		Ui.item_icon(root, c, into[j])
		if c.has_point(m):
			root.draw_rect(c, Color(1, 1, 1, 0.12))
			_shop_tip(into[j], c)

## Corner marks and pips, explained under the empty details pane.
func _legend(at: Vector2) -> void:
	_corner(Rect2(at + Vector2(0, -16), Vector2(16, 16)), SIDE_C)
	Ui.text(root, "Side shops too", at + Vector2(22, -2), 13, Defs.SOFT)
	_corner(Rect2(at + Vector2(118, -16), Vector2(16, 16)), HIDDEN_C)
	Ui.text(root, "Hidden shops", at + Vector2(140, -2), 13, Defs.SOFT)
	_pip(at + Vector2(252, -8), true)
	Ui.text(root, "Owned", at + Vector2(262, -2), 13, Defs.SOFT)

## Item background: hover lightens it, the picked item (single left click) gets a gold
## outline, a warmer fill and a gold tab on its left edge.
func _shop_row_back(row: Rect2, k: int, hot: bool, afford: bool) -> void:
	var picked := k == _shop_pick
	var fill := Defs.SLATE_HI if hot else Defs.SLATE
	if picked:
		fill = Defs.SLATE_HI.lerp(Defs.GOLD_DEEP, 0.18)
	Ui.panel(root, row, fill, Color(Defs.GOLD, 0.7 if afford else 0.25), 4, 1, false)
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

## Right of the console: the quick-buy slot (T buys the goal's next part), the stash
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
	Ui.text(root, "T", q.position + Vector2(4, 15), 13, Defs.LIGHT, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 2)
	var tx := q.end.x + 12
	if goal >= 0 and next >= 0:
		Ui.text(root, String(battle.shop_items[goal][0]), Vector2(tx, q.position.y + 18), 15, Defs.GOLD, Ui.bold())
		var line := "Next: %s    •    %d g" % [battle.shop_items[next][0], qp] if qp >= 0 else "Next: %s    •    not sold here" % battle.shop_items[next][0]
		Ui.text(root, line, Vector2(tx, q.position.y + 40), 13, Defs.LIGHT if qp >= 0 and qp <= int(st["gold"]) else Defs.SOFT)
	else:
		Ui.text(root, "Quick-buy", Vector2(tx, q.position.y + 18), 15, Defs.LIGHT, Ui.bold())
		Ui.text(root, "Pick an upgrade in the shop, then Quick-buy", Vector2(tx, q.position.y + 40), 13, Defs.SOFT)
	if qhot and goal >= 0:
		_tooltip = _small_tip("Click or T buys the next part    •    Right-click clears the goal", q)
	# the stash
	Ui.text(root, "Stash", Vector2(r.position.x + 14, r.position.y + 95), 15, Defs.SOFT, Ui.bold())
	var counts: PackedInt32Array = st.get("stash", PackedInt32Array())
	var stash := stash_slots(counts)
	for s in _stash_n:
		var c: Rect2 = lay["stash%d" % s]
		root.draw_rect(c.grow(1.5), Color(0, 0, 0, 0.9))
		if s < stash.size():
			var k: int = stash[s]
			Ui.item_icon(root, c, k)
			if counts[k] > 1 and (_tabs[2] as Array).has(k):
				Ui.right(root, "%d" % counts[k], c.end.x - 3, c.end.y - 3, 13, Color.WHITE, Ui.bold(), 2)
			if s == _stash_slot and k == _stash_item:
				root.draw_rect(c.grow(2), Color(Defs.TEAM[1], 0.65 + 0.35 * sin(_t * 9.0)), false, 3.0)
			if c.has_point(m):
				root.draw_rect(c, Color(1, 1, 1, 0.12))
				_tooltip = _small_tip("%s    •    Click or C: courier brings it    •    Right-click at your fountain sells" % battle.shop_items[k][0], c)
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
		"deliver":
			var who := int(cr.get("for", -1))
			status = "Courier bringing your items" if who == 0 else "Courier busy for %s" % Defs.HEROES[battle.bridge.hero_of(who) % 10]
			sc = OWNED_C if who == 0 else Defs.SOFT
		"return":
			status = "Courier heading home"
	if errand != "dead" and (cr.get("queue", PackedInt32Array()) as PackedInt32Array).has(0):
		status += "    •    you're queued"
	Ui.text(root, status, Vector2(r.position.x + 14, r.end.y - 56), 13, sc)
	_button(lay["courier_go"], "Deliver    C", "courier_go", not stash.is_empty() and errand != "dead", 15)
	_button(lay["courier_home"], "Home    Shift C", "courier_home", false, 15)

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
	for i in 10:
		var hs: Dictionary = battle.bridge.hero_state(i)
		var team := int(hs["team"])
		var y := header_y + 40 + i * 46 + (18 if i >= 5 else 0)
		if final:
			y += 34 * (1 + i / 5)
			if i % 5 == 0:
				var band := Rect2(r.position.x + 20, y - 62, r.size.x - 40, 28)
				root.draw_rect(band, Color(Defs.TEAM[team], 0.15))
				Ui.text(root, Defs.TEAM_NAME[team], Vector2(xs[0], y - 42), 17, Defs.TEAM[team].lightened(0.2), Ui.bold())
		if i == 0:
			root.draw_rect(Rect2(r.position.x + 20, y - 30, r.size.x - 40, 42), Color(Defs.GOLD, 0.08))
		var h := int(hs.get("hero", 0))
		var face := Rect2(xs[0], y - 25, 36, 36)
		_hero_badge(face, h, team)
		root.draw_rect(face, Defs.GOLD if i == 0 else Defs.TEAM[team], false, 1.5)
		var nm: String = Defs.HEROES[h % 10] + ("   (you)" if i == 0 else "")
		Ui.text(root, nm, Vector2(xs[0] + 48, y), 20, Defs.TEAM[team].lightened(0.2), Ui.bold())
		var vals := [hs["level"], hs["kills"], hs["deaths"], hs.get("assists", 0), hs["cs"], hs["denies"], hs["gold"], int(float(hs["dealt"]))]
		for j in vals.size():
			Ui.mid(root, str(vals[j]), xs[j + 1], y, 19, Defs.GOLD if j == 6 else Defs.LIGHT)
		var slots: PackedInt32Array = hs.get("slots", PackedInt32Array())
		var ix := 0
		for k in slots:
			if k >= 0:
				Ui.item_icon(root, Rect2(xs[9] + ix * 26, y - 20, 22, 22), k)
				ix += 1
		if not final and float(hs["hp"]) <= 0.0:
			Ui.right(root, "%ds" % ceili(float(hs["respawn"])), xs[1] - 26, y, 15, Defs.TEAM[1].lightened(0.3), Ui.bold())

func _modal() -> void:
	var a := 1.0 if _end == 0 else clampf(_end_t * 1.5, 0.0, 1.0)
	root.draw_rect(Rect2(Vector2.ZERO, _vp), Color(0, 0, 0, 0.58 * a))
	var cx := _vp.x * 0.5
	if _end != 0:
		var report := Rect2(cx - 520, _vp.y * 0.5 - 424, 1040, 848)
		Ui.frame(root, report)
		var title := "Victory" if _end == 1 else "Defeat"
		Ui.mid(root, title, cx, report.position.y + 80, 62, Defs.GOLD if _end == 1 else Defs.TEAM[1].lightened(0.2), Ui.display(), 5)
		var sc := battle.bridge.score()
		Ui.mid(root, "%s    •    Dawn %d  –  %d Dusk" % [Defs.clock(battle.bridge.time()), sc[0], sc[1]], cx, report.position.y + 122, 24, Defs.LIGHT)
		_player_table(report, report.position.y + 166, true)
		_button(Rect2(cx - 300, report.end.y - 96, 280, 62), "Rematch", "btn_rematch", true)
		_button(Rect2(cx + 20, report.end.y - 96, 280, 62), "Choose hero", "btn_menu", false)
		return
	var r := Rect2(cx - 400, 110, 800, 720)
	Ui.frame(root, r)
	Ui.mid(root, "Paused", cx, r.position.y + 100, 68, Defs.GOLD, Ui.display(), 5)
	var lines := [
		["Left-click", "Select and inspect a unit   •   Casts an aimed spell"],
		["Right-click", "Move, or attack the unit under the cursor"],
		["A  then click   /   S   /   D", "Attack-move   /   Stop   /   Hold"],
		["Q W E R", "Hold to aim, release to cast   •   Ctrl + key to learn"],
		["B  /  T   /   H", "Shop  /  Quick-buy   /   Walk home"],
		["1 – 6", "Use the item in that slot"],
		["C  /  Shift + C", "Courier: bring your stash  /  send it home"],
		["Right-click an item", "Sell it at a shop   •   Twice to confirm"],
		["Y", "Buy back while dead   •   Or click the banner"],
		["Tab   /   Alt", "Scores   /   Show attack range"],
		["Arrows, screen edge", "Pan camera   •   Middle-drag or Shift + drag"],
		["Space   /   Wheel", "Follow hero   /   Zoom"],
		["Minimap", "Click to look, right-click to move"],
		["M  /  F  /  Esc", "Audio  /  Fullscreen  /  Resume"],
	]
	for j in lines.size():
		var y := r.position.y + 160 + j * 30
		Ui.text(root, lines[j][0], Vector2(r.position.x + 60, y), 19, Defs.GOLD, Ui.bold())
		Ui.text(root, lines[j][1], Vector2(r.position.x + 330, y), 19, Defs.LIGHT)
	_button(Rect2(cx - 300, r.end.y - 196, 600, 62), "Resume", "btn_resume", true)
	_button(Rect2(cx - 300, r.end.y - 116, 290, 58), "Restart", "btn_rematch", false)
	_button(Rect2(cx + 10, r.end.y - 116, 290, 58), "Choose hero", "btn_menu", false)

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
		var msg := "Buy back now    •    Click or Y    •    %d gold" % cost
		if cd > 0.0:
			msg = "Buyback ready in %ds" % ceili(cd)
		elif int(st["gold"]) < cost:
			msg = "Buyback costs %d gold    •    You have %d" % [cost, int(st["gold"])]
		var b := Rect2(cx - 250, _vp.y - 364, 500, 48)
		rects["buyback_btn"] = b
		var hot := ok and b.has_point(root.get_local_mouse_position())
		var fill := Defs.GOLD_DEEP.darkened(0.1 if hot else 0.35) if ok else Defs.INK
		Ui.panel(root, b, fill, Defs.GOLD if ok else Defs.SOFT, 6, 2)
		Ui.mid(root, msg, cx, b.end.y - 17, 19, Color.WHITE if ok else Defs.SOFT, Ui.bold())
