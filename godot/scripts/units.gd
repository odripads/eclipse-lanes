class_name UnitLayer
extends Node3D
## Keeps one UnitView per sim unit id, feeds them interpolated snapshots, picks units
## under the cursor.

var world: World
var views := {}            # id -> UnitView
var by_index: Array = []   # sim index -> UnitView (null when none)
var _gone := {}            # ids whose views finished dying
var _dead_ids: Array[int] = []
var hovered := -1
## The unit selected for the inspect panel (its ring turns gold), else -1.
var selected := -1
## Active player command group (Battle.unit_mode): 0 hero, 1 controllable summons, 2 all.
var unit_mode := 0
## SimBridge.cast_phases() this frame: the ten heroes' spell wind-ups (3 floats each).
var cast_phases := PackedFloat32Array()
## Parked creep views by "kind|team" (jungle creatures by "5|n<index>", the boss by
## "6|2"), reused for new spawns (see prewarm).
var _pool := {}
var _pool_low := {}
## Creep, creature or boss views built on the spot because their pool ran dry (the probe
## expects none: a fresh view mid-fight is a hitch).
var unpooled := 0
var unpooled_by := {}
## Creep views kept parked per kind and team; a frame tops a short pool up by one view.
const POOL_PREWARM := {Defs.K_MELEE: 30, Defs.K_RANGED: 20}
## Refill below this: one team's biggest wave lands at once (after 8:00, 4 melee in each
## of 3 lanes), so a pool holding fewer could run dry when the next one spawns.
const POOL_LOW := 12
## Jungle views parked per creature: every camp stacked once (two full sets) plus a few
## still dying: imps, lynxes, shamans, wardens, sprites, drakes; and the boss.
const NEUTRAL_PREWARM: Array[int] = [14, 18, 10, 6, 10, 10]
## Refill a creature's pool below one full set of it (sim CAMP_UNITS over CAMPS): on a
## minute mark every camp of a kind may fill at once.
const NEUTRAL_LOW: Array[int] = [6, 8, 4, 2, 4, 4]
## Spawning views stops for the frame once it has taken this long (µs); the rest of a
## wave gets its views over the next frame or two. Heroes are never held back.
const SPAWN_BUDGET_US := 1500

## Build parked creep views up front (match load), so waves never instantiate models.
func prewarm() -> void:
	for team in 2:
		for kind: int in POOL_PREWARM:
			for k in POOL_PREWARM[kind]:
				_park(_make_parked(kind, team))
	for n in NEUTRAL_PREWARM.size():
		for k in NEUTRAL_PREWARM[n]:
			_park(_make_parked(Defs.K_NEUTRAL, Defs.NEUTRAL, n))
	_park(_make_parked(Defs.K_BOSS, Defs.NEUTRAL))

## Sim radius(Kind) of a parked view's unit (the jungle's from sim::NEUTRALS).
const NEUTRAL_RADIUS: Array[float] = [17.0, 20.0, 18.0, 34.0, 16.0, 38.0]

func _make_parked(kind: int, team: int, hero := -1) -> UnitView:
	var row := PackedFloat32Array()
	row.resize(Defs.U_STRIDE)
	row[Defs.U_ID] = -1
	row[Defs.U_KIND] = kind
	row[Defs.U_HERO] = hero
	row[Defs.U_TEAM] = team
	row[Defs.U_OWNER] = -1
	row[Defs.U_HP] = 1.0
	row[Defs.U_MHP] = 1.0
	match kind:
		Defs.K_MELEE: row[Defs.U_RAD] = 18.0
		Defs.K_NEUTRAL: row[Defs.U_RAD] = NEUTRAL_RADIUS[clampi(hero, 0, 5)]
		Defs.K_BOSS: row[Defs.U_RAD] = 64.0
		_: row[Defs.U_RAD] = 16.0
	row[Defs.U_FY] = 1.0
	var v := UnitView.new()
	add_child(v)
	v.setup(world, -1, row, 0, false)
	return v

static func _key(kind: int, team: int, hero: int) -> String:
	if kind == Defs.K_NEUTRAL:
		return "%d|n%d" % [kind, hero]
	return "%d|%d" % [kind, team]

static func _pool_key(cur: PackedFloat32Array, b: int) -> String:
	var kind := int(cur[b + Defs.U_KIND])
	if kind != Defs.K_MELEE and kind != Defs.K_RANGED and kind != Defs.K_NEUTRAL and kind != Defs.K_BOSS:
		return ""
	if int(cur[b + Defs.U_FLAGS]) & Defs.F_SUMMON != 0:
		return ""
	return _key(kind, int(cur[b + Defs.U_TEAM]), int(cur[b + Defs.U_HERO]))

func _park(v: UnitView) -> void:
	v.park()
	var key := _key(v.kind, v.team, v.hero)
	if not _pool.has(key):
		_pool[key] = []
		var low := POOL_LOW
		if v.kind == Defs.K_NEUTRAL:
			low = NEUTRAL_LOW[clampi(v.hero, 0, NEUTRAL_LOW.size() - 1)]
		elif v.kind == Defs.K_BOSS:
			low = 1
		_pool_low[key] = low
	(_pool[key] as Array).append(v)

## A parked view for the unit at row `b`, or null (not a creep, or the pool ran dry).
func _take(cur: PackedFloat32Array, i: int, b: int) -> UnitView:
	var key := _pool_key(cur, b)
	if key == "" or not _pool.has(key) or (_pool[key] as Array).is_empty():
		return null
	var v: UnitView = (_pool[key] as Array).pop_back()
	v.reuse(i, cur, b)
	return v

## Keep every pool at its low mark (POOL_LOW, NEUTRAL_LOW, one boss), one new view per
## frame at most (and only in frames that spawned no views), for the pool that is
## shortest of its mark, so a lane pool can't starve the creatures' or the other way.
func _refill() -> void:
	var best := ""
	var best_short := 0.0
	for key: String in _pool:
		var low: int = _pool_low[key]
		var short := 1.0 - float((_pool[key] as Array).size()) / low
		if short > best_short:
			best = key
			best_short = short
	if best == "":
		return
	var parts := best.split("|")
	var kind := int(parts[0])
	var t0 := Perf.start()
	if kind == Defs.K_NEUTRAL:
		_park(_make_parked(kind, Defs.NEUTRAL, int(parts[1].substr(1))))
	else:
		_park(_make_parked(kind, int(parts[1])))
	Perf.add_since("units/spawn", t0)

func update(prev: PackedFloat32Array, cur: PackedFloat32Array, alpha: float, dt: float) -> void:
	var st := Defs.U_STRIDE
	var n := cur.size() / st
	by_index.resize(n)
	var spawn_us := 0
	for i in n:
		var b := i * st
		var id := int(cur[b + Defs.U_ID])
		var v: UnitView = views.get(id)
		if v == null:
			var urgent := i < 10 or (int(cur[b + Defs.U_CC]) & Defs.CC_CONTROLLABLE) != 0
			if cur[b + Defs.U_HP] <= 0.0 or _gone.has(id) or (not urgent and spawn_us >= SPAWN_BUDGET_US):
				by_index[i] = null
				continue
			var t0 := Perf.start()
			v = _take(cur, i, b)
			if v == null:
				var key := _pool_key(cur, b)
				if key != "":
					unpooled += 1
					unpooled_by[key] = int(unpooled_by.get(key, 0)) + 1
				v = UnitView.new()
				add_child(v)
				v.setup(world, i, cur, b, i == Defs.me)
			views[id] = v
			Perf.views += 1
			spawn_us += Perf.since(t0)
			Perf.add_since("units/spawn", t0)
		by_index[i] = v
		var cp := Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y])
		var pp := cp
		if prev.size() > b + Defs.U_Y and int(prev[b + Defs.U_ID]) == id:
			pp = Vector2(prev[b + Defs.U_X], prev[b + Defs.U_Y])
		if pp.distance_to(cp) > 250.0:
			pp = cp
		if i < 10:
			var k := i * 3
			v.windup = Vector3(cast_phases[k], cast_phases[k + 1], cast_phases[k + 2]) if cast_phases.size() >= k + 3 else Vector3(-1, 0, 0)
		v.drive(cur, b, pp.lerp(cp, alpha), pp.distance_to(cp) / Defs.TICK, dt)
		if v.kind == Defs.K_TOWER:
			v.fade_tower(by_index[Defs.me], get_viewport().get_camera_3d())
		v.set_hover(i == hovered, i == selected)
		var commanded := (i == Defs.me and unit_mode != 1) or (unit_mode != 0 \
			and (int(cur[b + Defs.U_CC]) & Defs.CC_CONTROLLABLE) != 0 and int(cur[b + Defs.U_OWNER]) == Defs.me)
		if commanded != v.commanded:
			v.set_commanded(commanded)
	_dead_ids.clear()
	for id in views:
		var v: UnitView = views[id]
		if v.index >= by_index.size() or by_index[v.index] != v:
			v.drive_orphan(dt)
		if v.done:
			_dead_ids.append(id)
	for id in _dead_ids:
		var v: UnitView = views[id]
		_gone[id] = true
		views.erase(id)
		if v.index < by_index.size() and by_index[v.index] == v:
			by_index[v.index] = null
		if _pool_key_of(v) != "":
			_park(v)
		else:
			v.queue_free()
	if spawn_us == 0:
		_refill()

func apply_quality(q: String) -> void:
	for id in views:
		var v: UnitView = views[id]
		if is_instance_valid(v):
			v.apply_quality(q)
	for key in _pool:
		for v: UnitView in _pool[key]:
			if is_instance_valid(v):
				v.apply_quality(q)

static func _pool_key_of(v: UnitView) -> String:
	var pooled := v.kind == Defs.K_MELEE or v.kind == Defs.K_RANGED or v.kind == Defs.K_NEUTRAL or v.kind == Defs.K_BOSS
	if not pooled or v.summon:
		return ""
	return _key(v.kind, v.team, v.hero)

func view(i: int) -> UnitView:
	if i < 0 or i >= by_index.size() or not is_instance_valid(by_index[i]):
		return null
	return by_index[i]

## Health bars the overlay drew last frame: sim index -> screen rect (overlay.gd calls
## note_bar for every visible creep, summon, structure and stacked hero frame), so a click
## on a drawn bar picks its unit.
var bar_rects := {}

func clear_bars() -> void:
	bar_rects.clear()

func note_bar(i: int, r: Rect2) -> void:
	bar_rects[i] = r

## A bar's clickable area: a thin bar grows to 11 px tall and 4 px wider.
static func bar_hit_rect(r: Rect2) -> Rect2:
	return r.grow_individual(2.0, maxf(0.0, (11.0 - r.size.y) * 0.5), 2.0, maxf(0.0, (11.0 - r.size.y) * 0.5))

## Index of the unit drawn under screen point `m`, else -1, for clicks, hover, selection
## and unit-target aims. Units hidden from the player (F_HIDDEN: invisible or fogged
## enemies) are never picked.
##
## Every unit the point touches is a candidate, lowest score wins:
##  - an explicit hit inside the visible drawn bar (`r.has_point(m)`): hero frames score in
##    [-0.50, -0.30] (drawn on top of creep bars and bodies), other bars in [-0.25, -0.05],
##    so clicking any visible HP strip beats overlapped bodies behind it;
##  - a hit in the vertical padding around a thin creep bar scores in [0.0, 0.5];
##  - its body capsule (feet to 90% height, radius ~0.28 height) scores in [0.0, 1.0]
##    monotonically with distance from its axis.
## Allies you can't attack rank behind (+0.6), so clicks in a crowd fall on enemies;
## allies you may deny (F_DENY) rank like enemies. With `prefer_foes` (right-click
## orders and the hover that shows what one would do) they rank behind every unit you
## may attack that the point touches, your own hero too: a right click that touches an
## enemy at all attacks it, never walks to the ally drawn over it.
func pick(cam: Camera3D, m: Vector2, cur: PackedFloat32Array, team: int, bars: Dictionary = bar_rects, prefer_foes := false) -> int:
	var n := mini(by_index.size(), cur.size() / Defs.U_STRIDE)
	var best := -1
	var best_d := 1e9
	for i in n:
		if not is_instance_valid(by_index[i]):
			continue
		var v: UnitView = by_index[i]
		var b := i * Defs.U_STRIDE
		var flags := int(cur[b + Defs.U_FLAGS])
		if not v.alive or flags & Defs.F_HIDDEN != 0:
			continue
		var score := 1e9
		if bars.has(i):
			var r: Rect2 = bars[i]
			var hit := bar_hit_rect(r)
			if hit.has_point(m):
				var c := r.get_center()
				var u := clampf(maxf(absf(m.x - c.x) / maxf(hit.size.x * 0.5, 1.0),
					absf(m.y - c.y) / maxf(hit.size.y * 0.5, 1.0)), 0.0, 1.0)
				if r.has_point(m):
					score = (-0.50 + 0.20 * u) if i < 10 else (-0.25 + 0.20 * u)
				else:
					score = 0.5 * u
		var feet := v.global_position
		var head := feet + Vector3(0, v.height * 0.9, 0)
		var inverse := cam.global_transform.affine_inverse()
		var local_feet := inverse * feet
		var local_head := inverse * head
		if -local_feet.z > cam.near and -local_head.z > cam.near:
			var a := cam.unproject_position(feet)
			var h := cam.unproject_position(head)
			var side := cam.unproject_position(feet + cam.global_basis.x)
			var px_per_m := a.distance_to(side)
			var finite := is_finite(a.x) and is_finite(a.y) and is_finite(h.x) and is_finite(h.y) \
				and is_finite(side.x) and is_finite(side.y) and is_finite(px_per_m) and px_per_m > 0.0
			var rad := maxf(v.height * 0.28, 0.45) * px_per_m
			if v.kind == Defs.K_TOWER or v.kind == Defs.K_CORE:
				rad = 1.4 * px_per_m
			var bounds := Rect2(a, Vector2.ZERO).expand(h).grow(rad)
			var viewport := cam.get_viewport().get_visible_rect()
			if finite and is_finite(rad) and bounds.intersects(viewport):
				var d := Geometry2D.get_closest_point_to_segment(m, a, h).distance_to(m)
				if d <= rad:
					score = minf(score, d / rad)
		if score > 1.0:
			continue
		if int(cur[b + Defs.U_TEAM]) == team and flags & Defs.F_DENY == 0:
			score += 1.6 if prefer_foes else 0.6
		if score < best_d:
			best_d = score
			best = i
	return best
