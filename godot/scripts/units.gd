class_name UnitLayer
extends Node3D
## Keeps one UnitView per sim unit id, feeds them interpolated snapshots, picks units
## under the cursor.

var world: World
var views := {}            # id -> UnitView
var by_index: Array = []   # sim index -> UnitView (null when none)
var _gone := {}            # ids whose views finished dying
var hovered := -1

func update(prev: PackedFloat32Array, cur: PackedFloat32Array, alpha: float, dt: float) -> void:
	var st := Defs.U_STRIDE
	var n := cur.size() / st
	by_index.resize(n)
	for i in n:
		var b := i * st
		var id := int(cur[b + Defs.U_ID])
		var v: UnitView = views.get(id)
		if v == null:
			if cur[b + Defs.U_HP] <= 0.0 or _gone.has(id):
				by_index[i] = null
				continue
			v = UnitView.new()
			add_child(v)
			v.setup(world, i, cur, b, i == 0)
			views[id] = v
		by_index[i] = v
		var cp := Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y])
		var pp := cp
		if prev.size() > b + Defs.U_Y and int(prev[b + Defs.U_ID]) == id:
			pp = Vector2(prev[b + Defs.U_X], prev[b + Defs.U_Y])
		if pp.distance_to(cp) > 250.0:
			pp = cp
		v.drive(cur, b, pp.lerp(cp, alpha), pp.distance_to(cp) / Defs.TICK, dt)
		v.set_hover(i == hovered)
	for id in views.keys():
		var v: UnitView = views[id]
		if v.index >= by_index.size() or by_index[v.index] != v:
			v.drive_orphan(dt)
		if v.done:
			_gone[id] = true
			views.erase(id)
			if v.index < by_index.size() and by_index[v.index] == v:
				by_index[v.index] = null
			v.queue_free()

func view(i: int) -> UnitView:
	if i < 0 or i >= by_index.size() or not is_instance_valid(by_index[i]):
		return null
	return by_index[i]

## Index of the unit drawn under screen point `m` (enemies of `team` first), else -1.
func pick(cam: Camera3D, m: Vector2, cur: PackedFloat32Array, team: int) -> int:
	var best := -1
	var best_d := 1e9
	for i in by_index.size():
		if not is_instance_valid(by_index[i]):
			continue
		var v: UnitView = by_index[i]
		if not v.alive:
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
