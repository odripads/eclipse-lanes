class_name Overlay
extends CanvasLayer
## Screen-space unit bars (projected from 3D each frame), hero levels and names, gold and
## deny popups. Drawn under the HUD so the console always stays on top.

var battle: Battle
var canvas: Control
var popups: Array = []       # [text, world pos, color, age, scale]
var trail := {}              # unit id -> trailing hp fraction (damage chunk)
var trail_hold := {}         # unit id -> seconds the chunk waits before draining
var flashes := {}            # sim index -> flash time left

func setup(b: Battle) -> void:
	battle = b
	layer = 1
	canvas = Control.new()
	canvas.set_anchors_preset(Control.PRESET_FULL_RECT)
	canvas.mouse_filter = Control.MOUSE_FILTER_IGNORE
	canvas.draw.connect(_draw_all)
	add_child(canvas)

func popup(text: String, at: Vector3, color: Color, scale := 1.0) -> void:
	popups.append([text, at, color, 0.0, scale])

func flash_bar(i: int) -> void:
	flashes[i] = 0.15

func _process(dt: float) -> void:
	for p in popups:
		p[3] += dt
	popups = popups.filter(func(p): return p[3] < 1.3)
	for k in flashes.keys():
		flashes[k] -= dt
		if flashes[k] <= 0.0:
			flashes.erase(k)
	canvas.queue_redraw()

var cpu_ms := 0.0

func _draw_all() -> void:
	var t0 := Time.get_ticks_usec()
	_draw_bars()
	cpu_ms = lerpf(cpu_ms, (Time.get_ticks_usec() - t0) / 1000.0, 0.05)
	Perf.add("bars", Time.get_ticks_usec() - t0)

func _draw_bars() -> void:
	if battle == null or battle.cur.is_empty():
		return
	var cam := battle.rig.cam
	var cur := battle.cur
	var me_team := int(cur[Defs.U_TEAM])
	var dt := get_process_delta_time()
	var vp := canvas.get_viewport_rect().size
	var st := Defs.U_STRIDE
	var n := cur.size() / st
	# creeps first, heroes last so hero bars sit on top
	for pass_heroes in [false, true]:
		for i in n:
			var v: UnitView = battle.units.view(i)
			if v == null or not v.alive:
				continue
			var b := i * st
			if int(cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
				continue
			var kind := int(cur[b + Defs.U_KIND])
			if (kind == Defs.K_HERO) != pass_heroes:
				continue
			var anchor := v.head()
			if cam.is_position_behind(anchor):
				continue
			var p := cam.unproject_position(anchor)
			if p.x < -100 or p.y < -60 or p.x > vp.x + 100 or p.y > vp.y + 60:
				continue
			_unit_bar(i, b, v, p, kind, me_team, dt)
	# popups
	for pp in popups:
		var t: float = pp[3]
		var at: Vector3 = pp[1]
		if cam.is_position_behind(at):
			continue
		var p := cam.unproject_position(at) + Vector2(0, -60.0 * t)
		var a := 1.0 - smoothstep(0.75, 1.3, t)
		var s: float = pp[4] * (1.0 + 0.35 * (1.0 - smoothstep(0.0, 0.15, t)))
		var col: Color = pp[2]
		Ui.mid(canvas, pp[0], p.x, p.y, int(26 * s), Color(col, a), Ui.display(), 5)

func _unit_bar(i: int, b: int, v: UnitView, p: Vector2, kind: int, me_team: int, dt: float) -> void:
	var cur := battle.cur
	var team := int(cur[b + Defs.U_TEAM])
	var hp := cur[b + Defs.U_HP]
	var mhp := maxf(cur[b + Defs.U_MHP], 1.0)
	var frac := hp / mhp
	var id := int(cur[b + Defs.U_ID])
	var w := 46.0
	var h := 6.0
	match kind:
		Defs.K_HERO:
			w = 112.0
			h = 11.0
		Defs.K_TOWER:
			w = 128.0
			h = 9.0
		Defs.K_CORE:
			w = 170.0
			h = 11.0
	# zoom-aware: bars shrink a little when the camera pulls back
	var z := clampf(1.15 - (battle.rig.zoom - 1.0) * 0.6, 0.85, 1.25)
	w *= z
	var ally := team == me_team
	var col := Defs.HP_GREEN if ally else Color8(214, 58, 52)
	if i == 0:
		col = Color8(120, 220, 80)
	var r := Rect2(p.x - w * 0.5, p.y - h, w, h)
	# damage trail: the lost chunk lingers briefly, then drains
	var tr: float = trail.get(id, frac)
	if frac >= tr:
		tr = frac
		trail_hold[id] = 0.0
	else:
		trail_hold[id] = trail_hold.get(id, 0.0) + dt
		if trail_hold[id] > 0.35:
			tr = maxf(frac, tr - dt * 0.9)
	trail[id] = tr
	var outline := Color(0, 0, 0, 0.9)
	var deniable := ally and i != 0 and (int(cur[b + Defs.U_FLAGS]) & Defs.F_DENY) != 0
	canvas.draw_rect(r.grow(1.5), outline)
	if deniable:
		canvas.draw_rect(r.grow(2.5), Color(1, 1, 1, 0.75), false, 1.0)
	Ui.bar(canvas, r, frac, col, tr)
	# shield overlay
	var shield := cur[b + Defs.U_SHIELD]
	if shield > 0.0:
		var sf := clampf(shield / mhp, 0.0, 1.0 - frac)
		canvas.draw_rect(Rect2(r.position + Vector2(w * frac, 0), Vector2(w * sf, h)), Color(0.75, 0.9, 1.0, 0.85))
	if flashes.has(i):
		canvas.draw_rect(r, Color(1, 1, 1, flashes[i] / 0.15 * 0.5))
	if kind == Defs.K_HERO or kind == Defs.K_TOWER or kind == Defs.K_CORE:
		# health ticks every 200 hp help read trades
		var step := 200.0 if kind == Defs.K_HERO else 500.0
		var k := step
		while k < mhp:
			var x := r.position.x + w * k / mhp
			canvas.draw_line(Vector2(x, r.position.y + 1), Vector2(x, r.end.y - (h * 0.4 if int(k) % 1000 != 0 else 0.0)), Color(0, 0, 0, 0.55), 1.0)
			k += step
	if kind == Defs.K_HERO:
		var mr := Rect2(r.position.x, r.end.y + 2.0, w, 4.0)
		canvas.draw_rect(mr.grow(1.0), outline)
		Ui.bar(canvas, mr, cur[b + Defs.U_MP] / maxf(cur[b + Defs.U_MMP], 1.0), Defs.MANA_BLUE)
		# level badge
		var lv := int(cur[b + Defs.U_LVL])
		var badge := Rect2(r.position.x - 24.0, r.position.y - 3.0, 21.0, 21.0)
		Ui.panel(canvas, badge, Defs.INK, Defs.TEAM[team], 3, 1, false)
		Ui.mid(canvas, str(lv), badge.get_center().x, badge.end.y - 5.0, 14, Defs.LIGHT, Ui.bold())
		# name, coloured by team; the player's in gold
		var hero_i := int(cur[b + Defs.U_HERO]) % 10
		var name_col := Defs.GOLD if i == 0 else Defs.TEAM[team].lightened(0.25)
		Ui.mid(canvas, Defs.HEROES[hero_i], p.x, r.position.y - 5.0, 15, name_col, Ui.bold(), 3)
		var flags := int(cur[b + Defs.U_FLAGS])
		var tag := ""
		var tag_col := Defs.LIGHT
		if flags & Defs.F_STUN:
			tag = "STUNNED"
			tag_col = Defs.STUN_C
		elif flags & Defs.F_SILENCE:
			tag = "SILENCED"
			tag_col = Defs.SILENCE_C
		elif flags & Defs.F_ROOT:
			tag = "ROOTED"
			tag_col = Defs.ROOT_C
		elif flags & Defs.F_MARK:
			tag = "MARKED"
			tag_col = Defs.BLOOD_C
		elif flags & Defs.F_INVIS:
			tag = "HIDDEN"
			tag_col = Defs.SILENCE_C.lightened(0.2)
		if tag != "":
			Ui.mid(canvas, tag, p.x, r.position.y - 23.0, 12, tag_col, Ui.bold(), 3)
		# channel: a draining bar under the mana bar
		var chan := cur[b + Defs.U_CHAN]
		if chan > 0.0:
			var cr := Rect2(r.position.x + w * 0.1, mr.end.y + 4.0, w * 0.8, 5.0)
			canvas.draw_rect(cr.grow(1.0), outline)
			Ui.bar(canvas, cr, clampf(chan / 3.05, 0.0, 1.0), Defs.GOLD)
	elif kind == Defs.K_TOWER or kind == Defs.K_CORE:
		if int(cur[b + Defs.U_FLAGS]) & Defs.F_INVULN:
			Ui.mid(canvas, "PROTECTED", p.x, r.position.y - 5.0, 12, Defs.SOFT, Ui.bold(), 3)
