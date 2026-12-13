class_name UnitLayer
extends Node3D
## Keeps one UnitView per sim unit id, feeds them interpolated snapshots, picks units
## under the cursor.

var world: World
var views := {}            # id -> UnitView
var by_index: Array = []   # sim index -> UnitView (null when none)
var _gone := {}            # ids whose views finished dying
var hovered := -1
## The unit selected for the inspect panel (its ring turns gold), else -1.
var selected := -1
## SimBridge.cast_phases() this frame: the ten heroes' spell wind-ups (3 floats each).
var cast_phases := PackedFloat32Array()
## Parked creep views by "kind|team", reused for new spawns (see prewarm).
var _pool := {}
## Creep views kept parked per kind and team; a frame tops a short pool up by one view.
const POOL_PREWARM := {Defs.K_MELEE: 30, Defs.K_RANGED: 20}
const POOL_LOW := 8
## Spawning views stops for the frame once it has taken this long (µs); the rest of a
## wave gets its views over the next frame or two. Heroes are never held back.
const SPAWN_BUDGET_US := 1500

## Build parked creep views up front (match load), so waves never instantiate models.
func prewarm() -> void:
	for team in 2:
		for kind: int in POOL_PREWARM:
			for k in POOL_PREWARM[kind]:
				_park(_make_parked(kind, team))

func _make_parked(kind: int, team: int) -> UnitView:
	var row := PackedFloat32Array()
	row.resize(Defs.U_STRIDE)
	row[Defs.U_ID] = -1
	row[Defs.U_KIND] = kind
	row[Defs.U_HERO] = -1
	row[Defs.U_TEAM] = team
	row[Defs.U_OWNER] = -1
	row[Defs.U_HP] = 1.0
	row[Defs.U_MHP] = 1.0
	row[Defs.U_RAD] = 18.0 if kind == Defs.K_MELEE else 16.0  # sim radius(Kind)
	row[Defs.U_FY] = 1.0
	var v := UnitView.new()
	add_child(v)
	v.setup(world, -1, row, 0, false)
	return v

static func _pool_key(cur: PackedFloat32Array, b: int) -> String:
	var kind := int(cur[b + Defs.U_KIND])
	if kind != Defs.K_MELEE and kind != Defs.K_RANGED:
		return ""
	if int(cur[b + Defs.U_FLAGS]) & Defs.F_SUMMON != 0:
		return ""
	return "%d|%d" % [kind, int(cur[b + Defs.U_TEAM])]

func _park(v: UnitView) -> void:
	v.park()
	var key := "%d|%d" % [v.kind, v.team]
	if not _pool.has(key):
		_pool[key] = []
	(_pool[key] as Array).append(v)

## A parked view for the unit at row `b`, or null (not a creep, or the pool ran dry).
func _take(cur: PackedFloat32Array, i: int, b: int) -> UnitView:
	var key := _pool_key(cur, b)
	if key == "" or not _pool.has(key) or (_pool[key] as Array).is_empty():
		return null
	var v: UnitView = (_pool[key] as Array).pop_back()
	v.reuse(i, cur, b)
	return v

## Keep every pool above POOL_LOW, one new view per frame at most (and only in frames
## that spawned no views).
func _refill() -> void:
	for key: String in _pool:
		if (_pool[key] as Array).size() < POOL_LOW:
			var parts := key.split("|")
			var t0 := Perf.start()
			_park(_make_parked(int(parts[0]), int(parts[1])))
			Perf.add_since("units/spawn", t0)
			return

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
			if cur[b + Defs.U_HP] <= 0.0 or _gone.has(id) or (i >= 10 and spawn_us >= SPAWN_BUDGET_US):
				by_index[i] = null
				continue
			var t0 := Perf.start()
			v = _take(cur, i, b)
			if v == null:
				v = UnitView.new()
				add_child(v)
				v.setup(world, i, cur, b, i == 0)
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
		v.set_hover(i == hovered, i == selected)
	for id in views.keys():
		var v: UnitView = views[id]
		if v.index >= by_index.size() or by_index[v.index] != v:
			v.drive_orphan(dt)
		if v.done:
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

static func _pool_key_of(v: UnitView) -> String:
	if (v.kind != Defs.K_MELEE and v.kind != Defs.K_RANGED) or v.summon:
		return ""
	return "%d|%d" % [v.kind, v.team]

func view(i: int) -> UnitView:
	if i < 0 or i >= by_index.size() or not is_instance_valid(by_index[i]):
		return null
	return by_index[i]

## Index of the unit drawn under screen point `m` (enemies of `team` first), else -1.
## Units hidden from the player (F_HIDDEN: invisible enemies) are never picked, so they
## can't be hovered, clicked, targeted or aimed at.
func pick(cam: Camera3D, m: Vector2, cur: PackedFloat32Array, team: int) -> int:
	var best := -1
	var best_d := 1e9
	var n := mini(by_index.size(), cur.size() / Defs.U_STRIDE)
	for i in n:
		if not is_instance_valid(by_index[i]):
			continue
		var v: UnitView = by_index[i]
		if not v.alive or int(cur[i * Defs.U_STRIDE + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
			continue
		var feet := v.global_position
		if cam.is_position_behind(feet):
			continue
		var a := cam.unproject_position(feet)
		var h := cam.unproject_position(feet + Vector3(0, v.height * 0.9, 0))
		var px_per_m := a.distance_to(cam.unproject_position(feet + cam.global_basis.x))
		var r := maxf(v.height * 0.28, 0.45) * px_per_m
		if v.kind == Defs.K_TOWER or v.kind == Defs.K_CORE:
			r = 1.4 * px_per_m
		var d := Geometry2D.get_closest_point_to_segment(m, a, h).distance_to(m)
		if d > r:
			continue
		var score := d / r + (0.0 if int(cur[i * Defs.U_STRIDE + Defs.U_TEAM]) != team else 0.6)
		if score < best_d:
			best_d = score
			best = i
	return best
