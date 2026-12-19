class_name Overlay
extends CanvasLayer
## Screen-space unit bars (projected from 3D each frame), gold and deny popups. Drawn under
## the HUD so the console always stays on top.
##
## Readability in fights: creep bars are small and thin; structures next; hero bars last,
## each in a dark frame with its level and name. Hero frames never overlap: when heroes
## stand together their frames stack upward into a column, each tied to its hero by a
## thin leader, so five heroes in one spot still read as five bars.
##
## Frame budget: no per-frame arrays or dictionaries beyond a few reused buffers, and text
## only at fixed sizes (popups animate by transform), so no glyphs rasterise mid-match.

const CREEP_W := 30.0
const CREEP_H := 3.0
const HERO_W := 104.0
const HERO_H := 32.0
const NAME_SIZE := 12
const LEVEL_SIZE := 13
const POPUP_SIZE := 26

var battle: Battle
var canvas: Control
## Popups: parallel arrays (text, world pos, colour, age, scale), oldest first.
var _pop_text: PackedStringArray = []
var _pop_at: PackedVector3Array = []
var _pop_col: PackedColorArray = []
var _pop_age: PackedFloat32Array = []
var _pop_scale: PackedFloat32Array = []
## Damage trail per sim index: unit id it belongs to, trailing hp fraction, hold seconds.
var _trail_id := PackedInt32Array()
var _trail := PackedFloat32Array()
var _trail_hold := PackedFloat32Array()
## Bar flash per sim index (seconds left).
var _flash := PackedFloat32Array()
## Hero frames this frame: sim index, anchor, status tag (index into TAGS or -1), whether
## it channels, the frame rect and the box it takes in the stack (frame, tag pill above,
## channel line below). Reused buffers.
var _hero_i := PackedInt32Array()
var _hero_anchor := PackedVector2Array()
var _hero_tag := PackedInt32Array()
var _hero_chan := PackedByteArray()
var _hero_rect: Array[Rect2] = []
var _hero_box: Array[Rect2] = []
var _boss_box := Rect2()
## Creep bars are placed nearest-first and staggered upward when their screen boxes meet.
var _creep_i := PackedInt32Array()
var _creep_anchor := PackedVector2Array()
var _creep_box: Array[Rect2] = []
var _creep_order := PackedInt32Array()
## Structures and Tharvok placed this frame (parallel to their bar rects).
var _struct_i := PackedInt32Array()
var _struct_anchor := PackedVector2Array()
var _struct_rect: Array[Rect2] = []
## The HUD's follow-hero button shows this frame (bars keep below it).
var _follow_shown := false
## Reused polygon buffers for hostile hex frames (zero per-bar allocations).
var _hex_fill := PackedVector2Array()
var _hex_line := PackedVector2Array()

## Disable and mark tags, most important first; drawn in a pill on the frame's top edge.
const TAGS := ["STUNNED", "SILENCED", "ROOTED", "MARKED", "HIDDEN", "TAUNTED", "HEXED"]
const TAG_H := 12.0
const CHAN_H := 5.0
## Hostile frames and bars end in points this wide (friends keep square ends), so a
## foe reads apart by shape as well as colour.
const CAP := 6.0

func setup(b: Battle) -> void:
	battle = b
	layer = 1
	canvas = Control.new()
	canvas.set_anchors_preset(Control.PRESET_FULL_RECT)
	canvas.mouse_filter = Control.MOUSE_FILTER_IGNORE
	canvas.draw.connect(_draw_all)
	add_child(canvas)
	_hero_rect.resize(10)
	_hero_box.resize(10)
	_creep_box.resize(160)
	_hex_fill.resize(6)
	_hex_line.resize(7)

func popup(text: String, at: Vector3, color: Color, scale := 1.0) -> void:
	if _pop_text.size() >= 24:
		_drop_popup(0)
	_pop_text.append(text)
	_pop_at.append(at)
	_pop_col.append(color)
	_pop_age.append(0.0)
	_pop_scale.append(scale)

func _drop_popup(k: int) -> void:
	_pop_text.remove_at(k)
	_pop_at.remove_at(k)
	_pop_col.remove_at(k)
	_pop_age.remove_at(k)
	_pop_scale.remove_at(k)

func flash_bar(i: int) -> void:
	if i >= _flash.size():
		_flash.resize(i + 1)
	_flash[i] = 0.15

func _process(dt: float) -> void:
	# Names, health bars, status pills and popups fade together as the core falls.
	if battle.finale_t >= 0.0:
		canvas.modulate.a = 1.0 - smoothstep(0.0, 0.65, battle.finale_t)
		if canvas.modulate.a <= 0.0:
			battle.units.clear_bars()
			set_process(false)
			return
	for k in _pop_age.size():
		_pop_age[k] += dt
	while not _pop_age.is_empty() and _pop_age[0] >= 1.3:
		_drop_popup(0)
	for k in _flash.size():
		if _flash[k] > 0.0:
			_flash[k] -= dt
	canvas.queue_redraw()

var cpu_ms := 0.0

func _draw_all() -> void:
	var t0 := Perf.start()
	_draw_bars()
	Perf.add_since("bars", t0)
	cpu_ms = lerpf(cpu_ms, Perf.since(t0) / 1000.0, 0.05)

## Bar scale for the camera zoom: a little smaller when the camera pulls back.
func _zoom_k() -> float:
	return clampf(1.0 - (battle.rig.zoom - 1.0) * 0.6, 0.85, 1.12)

func _draw_bars() -> void:
	if battle == null or battle.cur.is_empty():
		return
	var cam := battle.rig.cam
	var cur := battle.cur
	var me_team := int(cur[Defs.me_row + Defs.U_TEAM])
	var dt := get_process_delta_time()
	var vp := canvas.get_viewport_rect().size
	var st := Defs.U_STRIDE
	var n := cur.size() / st
	if _trail.size() < n:
		_trail_id.resize(n)
		_trail.resize(n)
		_trail_hold.resize(n)
	if _flash.size() < n:
		_flash.resize(n)
	var z := _zoom_k()
	layout_bars(cam, vp, z)
	for k in _creep_i.size():
		var i := _creep_i[k]
		var p := _creep_box[k].get_center() + Vector2(0, _creep_box[k].size.y * 0.5)
		var anchor := _creep_anchor[k]
		if anchor.y - p.y > 4.0:
			var team := int(cur[i * st + Defs.U_TEAM])
			canvas.draw_line(Vector2(anchor.x, _creep_box[k].end.y + 1.0), anchor - Vector2(0, 2.0),
				Color(Defs.TEAM[team], 0.55), 1.0)
		_small_bar(i, i * st, p, int(cur[i * st + Defs.U_KIND]), me_team, dt, z)
	for k in _struct_i.size():
		var i := _struct_i[k]
		var b := i * st
		_small_bar(i, b, _struct_anchor[k], int(cur[b + Defs.U_KIND]), me_team, dt, z)
	# leaders first, so no line crosses another hero's frame
	for k in _hero_i.size():
		var p := _hero_anchor[k]
		var box: Rect2 = _hero_box[k]
		if box.end.y < p.y - 6.0 and not _boss_box.intersects(Rect2(p.x - 1.0, box.end.y, 2.0, p.y - box.end.y)):
			var edge := Defs.GOLD if _hero_i[k] == Defs.me else Defs.TEAM[int(cur[_hero_i[k] * st + Defs.U_TEAM])]
			canvas.draw_line(Vector2(p.x, box.end.y), Vector2(p.x, p.y - 2.0), Color(edge, 0.7), 1.0)
			canvas.draw_circle(p - Vector2(0, 2), 2.0, Color(edge, 0.9))
	for k in _hero_i.size():
		_hero_bar(_hero_i[k], _hero_rect[k], _hero_tag[k], me_team, dt)
	_shrine_meter(cam, vp)
	_draw_popups(cam)

## Compute final staggered creep, structure and stacked hero bar rects for this frame and
## register every visible bar with `battle.units` so hovering or clicking any drawn HP bar
## (including raised hero frames) targets that unit reliably.
func layout_bars(cam: Camera3D, vp: Vector2, z: float) -> void:
	if battle == null or battle.cur.is_empty():
		return
	var cur := battle.cur
	var me_team := int(cur[Defs.me_row + Defs.U_TEAM])
	var st := Defs.U_STRIDE
	var n := cur.size() / st
	_follow_shown = battle.hud != null and battle.hud.follow_button_shown()
	_boss_box = Rect2()
	_hero_i.clear()
	_hero_anchor.clear()
	_hero_tag.clear()
	_hero_chan.clear()
	_creep_i.clear()
	_creep_anchor.clear()
	_struct_i.clear()
	_struct_anchor.clear()
	_struct_rect.clear()
	battle.units.clear_bars()
	for i in range(10, n):
		var b := i * st
		var kind := int(cur[b + Defs.U_KIND])
		var p := _anchor(i, b, cam, vp)
		if p.x <= -1e8:
			continue
		if kind == Defs.K_TOWER or kind == Defs.K_CORE or kind == Defs.K_BOSS:
			_struct_i.append(i)
			_struct_anchor.append(p)
			var sr := _small_bar_rect(p, kind, int(cur[b + Defs.U_FLAGS]), z)
			_struct_rect.append(sr)
			battle.units.note_bar(i, sr)
			if kind == Defs.K_BOSS:
				_boss_box = sr.grow_individual(CAP, NAME_SIZE + 9.0, CAP, 2.0)
		else:
			_creep_i.append(i)
			_creep_anchor.append(p)
	_layout_creeps(z, vp)
	for k in _creep_i.size():
		battle.units.note_bar(_creep_i[k], _creep_box[k])
	for i in mini(10, n):
		var p := _anchor(i, i * st, cam, vp)
		if p.x > -1e8:
			var b := i * st
			_hero_i.append(i)
			_hero_anchor.append(p)
			_hero_tag.append(_tag_of(int(cur[b + Defs.U_FLAGS]), int(cur[b + Defs.U_CC])))
			var nstrips := (1 if cur[b + Defs.U_CHAN] > 0.0 else 0) + (1 if cur[b + Defs.U_SHIELD] > 0.0 else 0) + (1 if pin_frac(i) > 0.0 else 0)
			_hero_chan.append(nstrips)
	_layout_heroes(z, vp)
	for k in _hero_i.size():
		var i := _hero_i[k]
		var ally := int(cur[i * st + Defs.U_TEAM]) == me_team
		var hr: Rect2 = _hero_rect[k]
		battle.units.note_bar(i, hr if ally else hr.grow_individual(CAP * 0.5, 0.0, CAP * 0.5, 0.0))

## The Gloamwell while it stands, over its pillar: a ring that fills as a side's claim
## builds (ours, and the enemy's while we see the ring), what is happening ("Claiming 1.8
## of 3 s", "Contested", how to claim it) and what it gives.
func _shrine_meter(cam: Camera3D, vp: Vector2) -> void:
	var sh: Dictionary = battle.shrine
	if sh.is_empty() or not bool(sh.get("active", false)) or battle.world == null:
		return
	var top := battle.world.at(float(sh["x"]), float(sh["y"]), 6.6)
	if cam.is_position_behind(top):
		return
	var p := cam.unproject_position(top)
	if p.x < -80 or p.x > vp.x + 80 or p.y < Hud.TOP_SAFE + 30.0 or p.y > vp.y - 200.0:
		return
	var need := maxf(float(sh["claim_time"]), 0.1)
	var rad := 17.0
	canvas.draw_circle(p, rad + 4.0, Color(0.02, 0.03, 0.045, 0.85))
	canvas.draw_arc(p, rad, 0, TAU, 32, Color(Battle.SHRINE_COL, 0.35), 3.0, true)
	for t in 2:
		var c := float(sh["claim"]) if t == 0 else float(sh["enemy_claim"])
		if c > 0.0:
			var r := rad - 4.0 * t
			canvas.draw_arc(p, r, -PI * 0.5, -PI * 0.5 + TAU * clampf(c / need, 0.0, 1.0), 32, Defs.TEAM[Defs.me_team if t == 0 else 1 - Defs.me_team].lightened(0.2), 3.5, true)
	var lines := shrine_text(sh)
	Ui.mid(canvas, lines[0], p.x, p.y + rad + 20.0, NAME_SIZE + 2, Battle.SHRINE_COL if not bool(sh.get("contested", false)) else Defs.GOLD, Ui.bold(), 3)
	Ui.mid(canvas, lines[1], p.x, p.y + rad + 36.0, NAME_SIZE, Defs.LIGHT, Ui.bold(), 3)

## The Gloamwell's two world lines from SimBridge.shrine(): what is happening, and the
## reward ("+15% spell damage  •  +20 speed  •  60 s").
static func shrine_text(sh: Dictionary) -> PackedStringArray:
	var need := float(sh.get("claim_time", 3.0))
	var mine := float(sh.get("claim", 0.0))
	var theirs := float(sh.get("enemy_claim", -1.0))
	var state := "Gloamwell  •  stand inside %d s, no enemy hero near" % roundi(need)
	if bool(sh.get("contested", false)):
		state = "Contested  •  claim frozen"
	elif mine > 0.0 and mine >= theirs:
		state = Defs.TEAM_NAME[Defs.me_team] + " claiming  %.1f of %d s" % [minf(mine, need), roundi(need)]
	elif theirs > 0.0:
		state = Defs.TEAM_NAME[1 - Defs.me_team] + " claiming  %.1f of %d s" % [minf(theirs, need), roundi(need)]
	var reward := "Favor: +%d%% spell damage  •  +%d speed  •  %d s" % [
		roundi(float(sh.get("favor_damage", 0.15)) * 100.0), roundi(float(sh.get("favor_speed", 20.0))),
		roundi(float(sh.get("favor_time", 60.0)))]
	return PackedStringArray([state, reward])

## Screen point above unit `i`'s head, or x = -1e9 when it has no bar this frame. Bars
## never reach into the top HUD (score, clock, hero portraits) or the follow button: a
## bar that would is pushed down to the safe line, and a unit standing under the top HUD
## itself gets no bar.
func _anchor(i: int, b: int, cam: Camera3D, vp: Vector2) -> Vector2:
	var v: UnitView = battle.units.view(i)
	if v == null or not v.alive or int(battle.cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
		return Vector2(-1e9, 0)
	var head := v.head()
	if cam.is_position_behind(head):
		return Vector2(-1e9, 0)
	var p := cam.unproject_position(head)
	if p.x < -120 or p.y < -60 or p.x > vp.x + 120 or p.y > vp.y + 80:
		return Vector2(-1e9, 0)
	var lift := _bar_extent(int(battle.cur[b + Defs.U_KIND]))
	var top := Hud.bar_safe_top(vp, p.x, _follow_shown)
	if p.y - lift < top:
		var feet := cam.unproject_position(v.global_position)
		if feet.y < top + 8.0:
			return Vector2(-1e9, 0)
		p.y = minf(top + lift, feet.y)
	return p

## How far a unit's bar (with its label or tag pill) reaches above its anchor, in px.
static func _bar_extent(kind: int) -> float:
	match kind:
		Defs.K_HERO:
			return HERO_H + TAG_H + 4.0
		Defs.K_TOWER, Defs.K_CORE, Defs.K_BOSS:
			return 26.0
	return CREEP_H + 2.0

## Trailing damage chunk for unit `i`: the lost part lingers briefly, then drains.
func _trail_of(i: int, id: int, frac: float, dt: float) -> float:
	if _trail_id[i] != id:
		_trail_id[i] = id
		_trail[i] = frac
		_trail_hold[i] = 0.0
	var tr := _trail[i]
	if frac >= tr:
		tr = frac
		_trail_hold[i] = 0.0
	else:
		_trail_hold[i] += dt
		if _trail_hold[i] > 0.35:
			tr = maxf(frac, tr - dt * 0.9)
	_trail[i] = tr
	return tr

func _hp_colour(i: int, ally: bool) -> Color:
	if i == Defs.me:
		return Color8(120, 220, 80)
	return Defs.HP_GREEN if ally else Color8(214, 58, 52)

## Place creep bars nearest-first. A bar that touches an already placed one steps upward,
## with a short leader back to its unit, so a packed wave remains individually readable.
func _layout_creeps(z: float, vp: Vector2) -> void:
	var count := _creep_i.size()
	if _creep_box.size() < count:
		_creep_box.resize(count)
	_creep_order.resize(count)
	for k in count:
		_creep_order[k] = k
	for a in count:
		for c in range(a + 1, count):
			if _creep_anchor[_creep_order[c]].y > _creep_anchor[_creep_order[a]].y:
				var t := _creep_order[a]
				_creep_order[a] = _creep_order[c]
				_creep_order[c] = t
	for a in count:
		var k := _creep_order[a]
		var i := _creep_i[k]
		var flags := int(battle.cur[i * Defs.U_STRIDE + Defs.U_FLAGS])
		var summon := flags & Defs.F_SUMMON != 0
		var w := (42.0 if summon else CREEP_W) * z
		var h := 4.0 if summon else CREEP_H
		var p := _creep_anchor[k]
		var box := Rect2(roundf(clampf(p.x - w * 0.5, 3.0, vp.x - w - 3.0)), roundf(p.y - h), roundf(w), h)
		var moved := true
		var guard := 0
		while moved and guard < 8:
			moved = false
			guard += 1
			for c in a:
				var other: Rect2 = _creep_box[_creep_order[c]]
				if box.grow(1.5).intersects(other):
					box.position.y = other.position.y - h - 3.0
					moved = true
		box.position.y = maxf(box.position.y, Hud.bar_safe_top(vp, p.x, _follow_shown))
		_creep_box[k] = box

static func _small_bar_rect(p: Vector2, kind: int, flags: int, z: float) -> Rect2:
	var w := CREEP_W * z
	var h := CREEP_H
	if kind == Defs.K_TOWER:
		w = 112.0 * z
		h = 8.0
	elif kind == Defs.K_CORE:
		w = 150.0 * z
		h = 10.0
	elif kind == Defs.K_BOSS:
		w = 150.0 * z
		h = 9.0
	elif flags & Defs.F_SUMMON != 0:
		w = 42.0 * z
		h = 4.0
	return Rect2(roundf(p.x - w * 0.5), roundf(p.y - h), roundf(w), h)

## Creeps, summons, towers and cores: a plain outlined bar.
func _small_bar(i: int, b: int, p: Vector2, kind: int, me_team: int, dt: float, z: float) -> void:
	var cur := battle.cur
	var team := int(cur[b + Defs.U_TEAM])
	var mhp := maxf(cur[b + Defs.U_MHP], 1.0)
	var frac := clampf(cur[b + Defs.U_HP] / mhp, 0.0, 1.0)
	var flags := int(cur[b + Defs.U_FLAGS])
	var ally := team == me_team
	var r := _small_bar_rect(p, kind, flags, z)
	battle.units.note_bar(i, r)
	var tr := _trail_of(i, int(cur[b + Defs.U_ID]), frac, dt)
	var view: UnitView = battle.units.view(i)
	var hovered := view != null and view.hover
	var edge := Defs.GOLD if i == Defs.me else Defs.TEAM[team].lightened(0.55)
	if ally:
		canvas.draw_rect(r.grow(2.0 if hovered else 1.0), Color(0, 0, 0, 0.9))
		if hovered:
			canvas.draw_rect(r.grow(2.0), edge, false, 2.0)
	else:
		var cap := minf(CAP, r.size.y + 1.0)
		_frame(r.grow(2.0 if hovered else 1.0), cap, Color(0, 0, 0, 0.9), Color(edge, 0.95) if hovered else Color(0, 0, 0, 0), 2.0)
	if ally and flags & Defs.F_DENY != 0:
		canvas.draw_rect(r.grow(2.0), Color(1, 1, 1, 0.8), false, 1.0)
	# the jungle's creatures and Tharvok in its own warm ochre, neither ally nor foe
	var col := Defs.TEAM[Defs.NEUTRAL].darkened(0.1) if team == Defs.NEUTRAL else _hp_colour(i, ally)
	Ui.bar(canvas, r, frac, col.lightened(0.3 if hovered else 0.0), tr)
	if _flash[i] > 0.0:
		canvas.draw_rect(r, Color(1, 1, 1, _flash[i] / 0.15 * 0.5))
	if kind == Defs.K_BOSS:
		_boss_box = r.grow_individual(CAP, NAME_SIZE + 9.0, CAP, 2.0)
		_ticks(r, mhp, 1000.0)
		Ui.mid(canvas, "Tharvok", p.x, r.position.y - 5.0, NAME_SIZE, Defs.BOSS_C.lightened(0.3), Ui.bold(), 3)
	if kind == Defs.K_TOWER or kind == Defs.K_CORE:
		_ticks(r, mhp, 500.0)
		if flags & Defs.F_INVULN:
			Ui.mid(canvas, "PROTECTED", p.x, r.position.y - 5.0, NAME_SIZE, Defs.SOFT, Ui.bold(), 3)

## Health ticks every `step` hp help read trades (every 5th is full height).
func _ticks(r: Rect2, mhp: float, step: float) -> void:
	var k := step
	var c := Color(0, 0, 0, 0.55)
	var m := 1
	while k < mhp:
		var x := roundf(r.position.x + r.size.x * k / mhp) + 0.5
		var short := m % 5 != 0
		canvas.draw_line(Vector2(x, r.position.y), Vector2(x, r.end.y - (r.size.y * 0.45 if short else 0.0)), c, 1.0)
		k += step
		m += 1

## Hero frame rects for this frame: each starts centred above its hero; any whose box
## (frame, tag pill, channel line) would overlap one already placed (nearest the camera
## first) moves up above it.
func _layout_heroes(z: float, vp: Vector2) -> void:
	var count := _hero_i.size()
	var w := roundf(HERO_W * z)
	var h := HERO_H
	var me_team := int(battle.cur[Defs.me_row + Defs.U_TEAM])
	# nearest the camera (lowest on screen) first: they keep their natural spot
	var order := PackedInt32Array()
	order.resize(count)
	for k in count:
		order[k] = k
	for a in count:
		for c in range(a + 1, count):
			if _hero_anchor[order[c]].y > _hero_anchor[order[a]].y:
				var t := order[a]
				order[a] = order[c]
				order[c] = t
	for a in count:
		var k := order[a]
		var p := _hero_anchor[k]
		var top := TAG_H if _hero_tag[k] >= 0 else 0.0
		var bottom := CHAN_H * _hero_chan[k]
		var bh := top + h + bottom
		var cap := 0.0 if int(battle.cur[_hero_i[k] * Defs.U_STRIDE + Defs.U_TEAM]) == me_team else CAP
		var bw := w + 2.0 * cap
		var box := Rect2(roundf(clampf(p.x - bw * 0.5, 4.0, vp.x - bw - 4.0)), roundf(p.y - 2.0 - bh), bw, bh)
		var moved := true
		var guard := 0
		while moved and guard < 12:
			moved = false
			guard += 1
			if _boss_box.has_area() and box.grow(1.0).intersects(_boss_box):
				box.position.y = _boss_box.position.y - bh - 3.0
				moved = true
			for c in a:
				var o: Rect2 = _hero_box[order[c]]
				if box.grow(1.0).intersects(o):
					box.position.y = o.position.y - bh - 3.0
					moved = true
		_hero_box[k] = box
		_hero_rect[k] = Rect2(box.position.x + cap, box.position.y + top, w, h)

## The frame's status pill (index into TAGS): the hardest disable first. A hex also
## silences, so HEXED outranks SILENCED.
static func _tag_of(flags: int, cc: int = 0) -> int:
	if flags & Defs.F_STUN:
		return 0
	if cc & Defs.CC_TAUNT:
		return 5
	if cc & Defs.CC_HEX:
		return 6
	if flags & Defs.F_SILENCE:
		return 1
	if flags & Defs.F_ROOT:
		return 2
	if flags & Defs.F_MARK:
		return 3
	if flags & Defs.F_INVIS:
		return 4
	return -1

static func _tag_colour(t: int) -> Color:
	match t:
		0: return Defs.STUN_C
		1: return Defs.SILENCE_C
		2: return Defs.ROOT_C
		3: return Defs.BLOOD_C
		5: return Defs.TAUNT_C
		6: return Defs.HEX_C
	return Defs.SILENCE_C.lightened(0.2)

func _hero_bar(i: int, r: Rect2, tag: int, me_team: int, dt: float) -> void:
	var cur := battle.cur
	var b := i * Defs.U_STRIDE
	var team := int(cur[b + Defs.U_TEAM])
	var mhp := maxf(cur[b + Defs.U_MHP], 1.0)
	var frac := clampf(cur[b + Defs.U_HP] / mhp, 0.0, 1.0)
	var ally := team == me_team
	var edge := Defs.GOLD if i == Defs.me else Defs.TEAM[team]
	var view: UnitView = battle.units.view(i)
	var hovered := view != null and view.hover
	if hovered:
		edge = edge.lightened(0.55)
	# frame: dark fill, team (or gold) border, pointed ends on a foe; hover doubles the
	# bright border
	if ally:
		canvas.draw_rect(r, Color(0.02, 0.03, 0.045, 0.9))
		canvas.draw_rect(r.grow(1.0 if hovered else 0.0), Color(edge, 0.95), false, 2.0 if hovered else 1.0)
	else:
		_frame(r.grow(1.0 if hovered else 0.0), CAP, Color(0.02, 0.03, 0.045, 0.9), Color(edge, 0.95), 2.0 if hovered else 1.0)
	# level box on the left
	var lv := Rect2(r.position + Vector2(2, 2), Vector2(20, r.size.y - 4))
	canvas.draw_rect(lv, Defs.TEAM_DEEP[team].darkened(0.35))
	Ui.mid(canvas, str(int(cur[b + Defs.U_LVL])), lv.get_center().x, lv.get_center().y + 5.0, LEVEL_SIZE, Defs.LIGHT, Ui.bold())
	# name on the top row, bars below it
	var x1 := lv.end.x + 3.0
	var inner_w := r.end.x - 3.0 - x1
	var hero_i := int(cur[b + Defs.U_HERO]) % Defs.HEROES.size()
	var name_col := Defs.GOLD if i == Defs.me else Defs.TEAM[team].lightened(0.35)
	Ui.text(canvas, Defs.HEROES[hero_i], Vector2(x1, r.position.y + 12.0), NAME_SIZE, name_col, Ui.bold())
	var hr := Rect2(x1, r.position.y + 15.0, inner_w, 9.0)
	var tr := _trail_of(i, int(cur[b + Defs.U_ID]), frac, dt)
	Ui.bar(canvas, hr, frac, _hp_colour(i, ally), tr)
	_ticks(hr, mhp, 200.0)
	if _flash[i] > 0.0:
		canvas.draw_rect(hr, Color(1, 1, 1, _flash[i] / 0.15 * 0.5))
	var mr := Rect2(x1, hr.end.y + 2.0, inner_w, 3.0)
	Ui.bar(canvas, mr, cur[b + Defs.U_MP] / maxf(cur[b + Defs.U_MMP], 1.0), Defs.MANA_BLUE)
	# a disable or mark: a pill on the frame's top edge, right-aligned
	if tag >= 0:
		var col := _tag_colour(tag)
		var text: String = TAGS[tag]
		var tw := Ui.width_of(text, NAME_SIZE - 2, Ui.bold())
		# Deathmark: one pip per step behind the bound hero Mortessa has left
		var pips := bind_steps(i) if tag == 3 else 0
		var pw := 7.0 * pips + (3.0 if pips > 0 else 0.0)
		var pill := Rect2(r.end.x - tw - pw - 10.0, r.position.y - TAG_H, tw + pw + 10.0, TAG_H + 1.0)
		canvas.draw_rect(pill, Color(0.02, 0.03, 0.045, 0.92))
		canvas.draw_rect(pill, Color(col, 0.9), false, 1.0)
		Ui.text(canvas, text, Vector2(pill.position.x + 5.0, pill.end.y - 3.0), NAME_SIZE - 2, col, Ui.bold())
		for q in pips:
			canvas.draw_circle(Vector2(pill.position.x + 5.0 + tw + 6.0 + 7.0 * q, pill.get_center().y), 2.5, col)
	# strips under the frame, one each: the channel draining (gold), the shield (its
	# share of max health, so it shows at full health too) and the Landslide count
	# filling towards the pin (stone, flashing in its last third)
	if cur[b + Defs.U_CHAN] > 0.0 or cur[b + Defs.U_SHIELD] > 0.0 or pin_frac(i) > 0.0:
		var y := r.end.y + 1.0
		for strip in hero_strips(i):
			var cr := Rect2(r.position.x + 2.0, y, r.size.x - 4.0, 3.0)
			canvas.draw_rect(cr.grow(1.0), Color(0, 0, 0, 0.85))
			match strip:
				"channel":
					Ui.bar(canvas, cr, clampf(cur[b + Defs.U_CHAN] / 3.05, 0.0, 1.0), Defs.GOLD)
				"shield":
					var sw := maxf(6.0, cr.size.x * clampf(cur[b + Defs.U_SHIELD] / mhp, 0.0, 1.0))
					canvas.draw_rect(Rect2(cr.position, Vector2(sw, cr.size.y)), SHIELD_C)
				"pin":
					var pf := pin_frac(i)
					var flash := pf > 0.66 and int(Time.get_ticks_msec() / 120) % 2 == 0
					Ui.bar(canvas, cr, pf, Defs.STONE_C.lightened(0.35 if flash else 0.0))
			y += CHAN_H

const SHIELD_C := Color(0.75, 0.9, 1.0, 0.95)

## The strips hero `i`'s frame shows under it this frame, top down.
func hero_strips(i: int) -> PackedStringArray:
	var out := PackedStringArray()
	var b := i * Defs.U_STRIDE
	if battle == null or battle.cur.size() <= b + Defs.U_STRIDE - 1:
		return out
	if battle.cur[b + Defs.U_CHAN] > 0.0:
		out.append("channel")
	if battle.cur[b + Defs.U_SHIELD] > 0.0:
		out.append("shield")
	if pin_frac(i) > 0.0:
		out.append("pin")
	return out

## Hero `i`'s Landslide count as a share of the pin time (0 outside heavy ground).
func pin_frac(i: int) -> float:
	var o := i * SimBridge.COUNTER_STRIDE
	if battle == null or i >= 10 or battle.counter.size() < o + SimBridge.COUNTER_STRIDE:
		return 0.0
	return clampf(battle.counter[o] / SimBridge.pin_time(), 0.0, 1.0)

## Steps behind hero `i` its binder has left (0 when not bound).
func bind_steps(i: int) -> int:
	var o := i * SimBridge.COUNTER_STRIDE
	if battle == null or i >= 10 or battle.counter.size() < o + SimBridge.COUNTER_STRIDE:
		return 0
	return int(battle.counter[o + 2]) if battle.counter[o + 1] > 0.0 else 0

## A hostile frame: rect `r` with pointed ends `cap` wide (a flat hexagon), filled, and
## outlined when `edge` is not transparent.
func _frame(r: Rect2, cap: float, fill: Color, edge: Color, width: float) -> void:
	var m := r.position.y + r.size.y * 0.5
	_hex_fill[0] = r.position
	_hex_fill[1] = Vector2(r.end.x, r.position.y)
	_hex_fill[2] = Vector2(r.end.x + cap, m)
	_hex_fill[3] = r.end
	_hex_fill[4] = Vector2(r.position.x, r.end.y)
	_hex_fill[5] = Vector2(r.position.x - cap, m)
	canvas.draw_colored_polygon(_hex_fill, fill)
	if edge.a > 0.0:
		for k in 6:
			_hex_line[k] = _hex_fill[k]
		_hex_line[6] = _hex_fill[0]
		canvas.draw_polyline(_hex_line, edge, width)

## Gold and deny popups rise and fade; the pop-in scales by transform at one font size.
func _draw_popups(cam: Camera3D) -> void:
	var font := Ui.display()
	for k in _pop_text.size():
		var at := _pop_at[k]
		if cam.is_position_behind(at):
			continue
		var t := _pop_age[k]
		var p := cam.unproject_position(at) + Vector2(0, -60.0 * t)
		var a := 1.0 - smoothstep(0.75, 1.3, t)
		var s := _pop_scale[k] * (1.0 + 0.35 * (1.0 - smoothstep(0.0, 0.15, t)))
		canvas.draw_set_transform(p, 0.0, Vector2(s, s))
		Ui.mid(canvas, _pop_text[k], 0.0, 0.0, POPUP_SIZE, Color(_pop_col[k], a), font, 5)
	canvas.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
