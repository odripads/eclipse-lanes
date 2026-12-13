class_name Flora
## Procedural scenery meshes in a chunky, hand-painted style: broadleaf trees, pines,
## poplars, boulders, grass tufts and flowers. Colours are baked into vertex colours
## (painted light from above, dark undersides); shaders add wind and texture.

class CanopyFade:
	extends Node

	const CELL_SIZE := 8.0
	const QUERY_RADIUS := 3.2
	const FADE_AMOUNT := 0.9

	var world: World
	var cells := {}
	var records: Array = []
	var active := {}
	var next := {}
	var last_us := 0
	var max_us := 0

	func setup(w: World, trees: Array) -> void:
		world = w
		process_priority = 10
		for node in trees:
			var mm := (node as MultiMeshInstance3D).multimesh
			var box := mm.mesh.get_aabb()
			for i in mm.instance_count:
				var xform := mm.get_instance_transform(i)
				var width := maxf(box.size.x, box.size.z) * 0.5
				var radius := width * maxf(xform.basis.x.length(), xform.basis.z.length()) + 0.35
				var centre := xform.origin + Vector3(0, (box.position.y + box.size.y * 0.65) * xform.basis.y.length(), 0)
				var id := records.size()
				records.append([mm, i, centre, radius])
				var key := _cell(centre)
				if not cells.has(key):
					cells[key] = PackedInt32Array()
				cells[key].append(id)

	func _cell(p: Vector3) -> Vector2i:
		return Vector2i(floori(p.x / CELL_SIZE), floori(p.z / CELL_SIZE))

	func _clear() -> void:
		for id in active:
			var r: Array = records[id]
			var mm: MultiMesh = r[0]
			var c := mm.get_instance_custom_data(r[1])
			c.g = 0.0
			mm.set_instance_custom_data(r[1], c)
		active.clear()

	func _process(dt: float) -> void:
		var started := Time.get_ticks_usec()
		var mark := Perf.start()
		next.clear()
		var battle = get_tree().current_scene.get("battle") if get_tree().current_scene else null
		if battle == null or battle.units == null or battle.rig == null:
			_clear()
			return
		var cam := battle.rig.cam as Camera3D
		var cam_xz := Vector2(cam.global_position.x, cam.global_position.z)
		var screen := get_viewport().get_visible_rect().grow(80.0)
		var views: Array = battle.units.by_index
		for view: UnitView in views:
			if not is_instance_valid(view) or not view.alive:
				continue
			var player: bool = view.is_player
			if not player and not view.is_visible_in_tree():
				continue
			var feet := (view as Node3D).global_position
			var unit := feet + Vector3.UP * minf(view.height * 0.55, 1.6)
			if not player:
				if cam.is_position_behind(unit) or not screen.has_point(cam.unproject_position(unit)):
					continue
			var unit_xz := Vector2(unit.x, unit.z)
			var ray := unit_xz - cam_xz
			var ray_len := maxf(ray.length_squared(), 0.001)
			var lo := _cell(unit - Vector3(QUERY_RADIUS, 0, QUERY_RADIUS))
			var hi := _cell(unit + Vector3(QUERY_RADIUS, 0, QUERY_RADIUS))
			for cx in range(lo.x, hi.x + 1):
				for cz in range(lo.y, hi.y + 1):
					var key := Vector2i(cx, cz)
					if not cells.has(key):
						continue
					var ids: PackedInt32Array = cells[key]
					for id in ids:
						var r: Array = records[id]
						var centre: Vector3 = r[2]
						var radius: float = r[3] + (0.8 if player else 0.25)
						var delta := Vector2(centre.x, centre.z) - unit_xz
						if delta.length_squared() > radius * radius:
							continue
						var t := clampf((Vector2(centre.x, centre.z) - cam_xz).dot(ray) / ray_len, 0.0, 1.0)
						var ray_y := lerpf(cam.global_position.y, unit.y, t)
						var between := t > 0.01 and t < 0.995 and absf(ray_y - centre.y) < radius + 1.2
						if player or between or delta.length_squared() < radius * radius * 0.7:
							next[id] = true
		for id in next:
			_write(id, move_toward(float(active.get(id, 0.0)), FADE_AMOUNT, dt * 7.0))
		for id in active.keys():
			if not next.has(id):
				_write(id, move_toward(float(active[id]), 0.0, dt * 7.0))
		last_us = Time.get_ticks_usec() - started
		max_us = maxi(max_us, last_us)
		Perf.add_since("canopy", mark)

	func _write(id: int, amount: float) -> void:
		var r: Array = records[id]
		var mm: MultiMesh = r[0]
		var c := mm.get_instance_custom_data(r[1])
		if is_equal_approx(c.g, amount):
			return
		c.g = amount
		mm.set_instance_custom_data(r[1], c)
		if amount > 0.001:
			active[id] = amount
		else:
			active.erase(id)

static func _ico(sub: int) -> Array:
	var t := (1.0 + sqrt(5.0)) / 2.0
	var v: Array[Vector3] = []
	for p in [Vector3(-1, t, 0), Vector3(1, t, 0), Vector3(-1, -t, 0), Vector3(1, -t, 0),
			Vector3(0, -1, t), Vector3(0, 1, t), Vector3(0, -1, -t), Vector3(0, 1, -t),
			Vector3(t, 0, -1), Vector3(t, 0, 1), Vector3(-t, 0, -1), Vector3(-t, 0, 1)]:
		v.append(p.normalized())
	var f: Array = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4],
		[11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9],
		[4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]]
	for _s in sub:
		var cache := {}
		var nf: Array = []
		for tri in f:
			var m: Array[int] = []
			for k in 3:
				var a: int = tri[k]
				var b: int = tri[(k + 1) % 3]
				var key := mini(a, b) * 10000 + maxi(a, b)
				if not cache.has(key):
					v.append(((v[a] + v[b]) * 0.5).normalized())
					cache[key] = v.size() - 1
				m.append(cache[key])
			nf.append([tri[0], m[0], m[2]])
			nf.append([tri[1], m[1], m[0]])
			nf.append([tri[2], m[2], m[1]])
			nf.append([m[0], m[1], m[2]])
		f = nf
	return [v, f]

static func _hash(i: int, salt: int) -> float:
	var n := (i * 374761393 + salt * 668265263) & 0x7fffffff
	n = ((n ^ (n >> 13)) * 1274126177) & 0x7fffffff
	return float(n & 0xffff) / 65535.0

## Tapered trunk with a flared root collar.
static func _trunk(st: SurfaceTool, h: float, r0: float, r1: float, sides: int, c0: Color, c1: Color, lean := Vector3.ZERO) -> void:
	var rings := 4
	for k in rings:
		var y0 := h * k / rings
		var y1 := h * (k + 1) / rings
		var t0 := float(k) / rings
		var t1 := float(k + 1) / rings
		var ra := lerpf(r0, r1, t0) * (1.0 + 0.5 * maxf(0.0, 0.3 - t0) * 3.0)
		var rb := lerpf(r0, r1, t1) * (1.0 + 0.5 * maxf(0.0, 0.3 - t1) * 3.0)
		for s in sides:
			var a0 := TAU * s / sides
			var a1 := TAU * (s + 1) / sides
			var p00 := Vector3(cos(a0) * ra, y0, sin(a0) * ra) + lean * t0 * t0
			var p01 := Vector3(cos(a1) * ra, y0, sin(a1) * ra) + lean * t0 * t0
			var p10 := Vector3(cos(a0) * rb, y1, sin(a0) * rb) + lean * t1 * t1
			var p11 := Vector3(cos(a1) * rb, y1, sin(a1) * rb) + lean * t1 * t1
			var n0 := Vector3(cos(a0), 0.15, sin(a0)).normalized()
			var n1 := Vector3(cos(a1), 0.15, sin(a1)).normalized()
			var ca := c0.lerp(c1, t0)
			var cb := c0.lerp(c1, t1)
			var out := (n0 + n1) * 0.5
			_tri(st, p00, p10, p11, n0, n0, n1, ca, cb, cb, out)
			_tri(st, p00, p11, p01, n0, n1, n1, ca, cb, ca, out)

## Emit a triangle front-facing toward `out` (Godot front faces wind clockwise).
static func _tri(st: SurfaceTool, a: Vector3, b: Vector3, c: Vector3, na: Vector3, nb: Vector3, nc: Vector3,
		ca: Color, cb: Color, cc: Color, out: Vector3) -> void:
	if (b - a).cross(c - a).dot(out) > 0.0:
		_v(st, a, na, ca); _v(st, c, nc, cc); _v(st, b, nb, cb)
	else:
		_v(st, a, na, ca); _v(st, b, nb, cb); _v(st, c, nc, cc)

static func _v(st: SurfaceTool, p: Vector3, n: Vector3, c: Color) -> void:
	st.set_color(c)
	st.set_normal(n)
	st.add_vertex(p)

## A lumpy canopy puff. Normals bend toward `center` for soft, blobby painted shading.
static func _puff(st: SurfaceTool, ico: Array, at: Vector3, r: Vector3, center: Vector3, top: float, bottom: float,
		dark: Color, mid: Color, light: Color, seed: int) -> void:
	var verts: Array = ico[0]
	var faces: Array = ico[1]
	var pts: Array[Vector3] = []
	for i in verts.size():
		var d: Vector3 = verts[i]
		var bump := 0.82 + 0.36 * _hash(i + seed * 131, seed)
		pts.append(at + Vector3(d.x * r.x, d.y * r.y, d.z * r.z) * bump)
	for tri in faces:
		var a: Vector3 = pts[tri[0]]
		var b: Vector3 = pts[tri[1]]
		var c: Vector3 = pts[tri[2]]
		var fn := (b - a).cross(c - a).normalized()
		for p: Vector3 in [a, c, b]:
			var sph := (p - center).normalized()
			var n := (sph * 0.75 + fn * 0.25).normalized()
			var hgt := clampf((p.y - bottom) / maxf(top - bottom, 0.01), 0.0, 1.0)
			var lit := clampf(0.55 * hgt + 0.45 * (sph.y * 0.5 + 0.5), 0.0, 1.0)
			var col := dark.lerp(mid, smoothstep(0.0, 0.55, lit)).lerp(light, smoothstep(0.55, 1.0, lit))
			_v(st, p, n, col)

static func broadleaf(seed: int) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var lean := Vector3(_hash(seed, 1) - 0.5, 0, _hash(seed, 2) - 0.5) * 0.5
	_trunk(st, 2.5, 0.32, 0.16, 7, Color(0.16, 0.11, 0.07), Color(0.36, 0.26, 0.17), lean)
	var ico := _ico(1)
	var center := Vector3(0, 3.55, 0) + lean
	var dark := Color(0.06, 0.16, 0.07)
	var mid := Color(0.2, 0.42, 0.12)
	var light := Color(0.52, 0.66, 0.2)
	var n := 6 + int(_hash(seed, 3) * 3)
	_puff(st, ico, center + Vector3(0, 0.35, 0), Vector3(1.25, 1.05, 1.25), center, 5.3, 2.3, dark, mid, light, seed)
	for k in n:
		var a := TAU * k / n + _hash(seed, k + 10) * 0.6
		var rr := 1.05 + 0.25 * _hash(seed, k + 20)
		var y := -0.25 + 0.75 * _hash(seed, k + 30)
		var at := center + Vector3(cos(a) * rr, y, sin(a) * rr)
		var s := 0.8 + 0.3 * _hash(seed, k + 40)
		_puff(st, ico, at, Vector3(s, s * 0.85, s), center, 5.3, 2.3, dark, mid, light, seed + k + 1)
	st.index()
	return st.commit()

static func pine(seed: int) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	_trunk(st, 1.6, 0.26, 0.14, 6, Color(0.14, 0.09, 0.06), Color(0.3, 0.2, 0.13))
	var dark := Color(0.03, 0.12, 0.1)
	var mid := Color(0.09, 0.27, 0.17)
	var light := Color(0.3, 0.46, 0.22)
	var tiers := 4
	var top := 6.4
	for k in tiers:
		var t := float(k) / tiers
		var y0 := 1.0 + t * 4.0
		var y1 := y0 + 2.3 - t * 0.6
		var r := 2.0 * (1.0 - t * 0.72)
		var sides := 11
		var droop := 0.35
		for s in sides:
			var a0 := TAU * s / sides + _hash(seed, k) * 0.5
			var a1 := TAU * (s + 1) / sides + _hash(seed, k) * 0.5
			var j0 := 0.85 + 0.3 * _hash(seed * 7 + k * 31 + s, 5)
			var j1 := 0.85 + 0.3 * _hash(seed * 7 + k * 31 + (s + 1) % sides, 5)
			var b0 := Vector3(cos(a0) * r * j0, y0 - droop * j0, sin(a0) * r * j0)
			var b1 := Vector3(cos(a1) * r * j1, y0 - droop * j1, sin(a1) * r * j1)
			var apex := Vector3(0, y1, 0)
			var ctr := Vector3(0, y0 + 0.2, 0)
			var nb0 := (Vector3(cos(a0), 0.9, sin(a0))).normalized()
			var nb1 := (Vector3(cos(a1), 0.9, sin(a1))).normalized()
			var ht := clampf(y1 / top, 0, 1)
			var cb := dark.lerp(mid, 0.25 + 0.4 * t)
			var ca := mid.lerp(light, 0.35 + 0.65 * ht)
			var outward := Vector3(cos((a0 + a1) * 0.5), 0.6, sin((a0 + a1) * 0.5))
			_tri(st, b0, apex, b1, nb0, Vector3.UP, nb1, cb, ca, cb, outward)
			# underside
			_tri(st, b0, b1, ctr, Vector3.DOWN, Vector3.DOWN, Vector3.DOWN, dark, dark, dark, Vector3.DOWN)
	st.index()
	return st.commit()

static func poplar(seed: int) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	_trunk(st, 2.2, 0.2, 0.1, 6, Color(0.55, 0.52, 0.45), Color(0.82, 0.8, 0.72))
	var ico := _ico(1)
	var dark := Color(0.12, 0.2, 0.06)
	var mid := Color(0.38, 0.5, 0.12)
	var light := Color(0.78, 0.74, 0.28)
	var center := Vector3(0, 4.2, 0)
	_puff(st, ico, Vector3(0, 3.3, 0), Vector3(1.0, 1.1, 1.0), center, 6.6, 2.2, dark, mid, light, seed)
	_puff(st, ico, Vector3(0.15, 4.5, 0.05), Vector3(0.85, 1.2, 0.85), center, 6.6, 2.2, dark, mid, light, seed + 3)
	_puff(st, ico, Vector3(-0.1, 5.7, 0), Vector3(0.55, 0.9, 0.55), center, 6.6, 2.2, dark, mid, light, seed + 5)
	st.index()
	return st.commit()

## A low leafy shrub about 1 m across; `berries` dots it with fruit.
static func bush(seed: int, berries := false) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var ico := _ico(1)
	var dark := Color(0.05, 0.14, 0.06)
	var mid := Color(0.16, 0.36, 0.1)
	var light := Color(0.46, 0.6, 0.18)
	var center := Vector3(0, 0.35, 0)
	var n := 4 + int(_hash(seed, 3) * 3)
	_puff(st, ico, Vector3(0, 0.42, 0), Vector3(0.55, 0.42, 0.55), center, 0.95, -0.05, dark, mid, light, seed)
	for k in n:
		var a := TAU * k / n + _hash(seed, k + 10) * 0.8
		var rr := 0.32 + 0.18 * _hash(seed, k + 20)
		var s := 0.3 + 0.16 * _hash(seed, k + 40)
		_puff(st, ico, Vector3(cos(a) * rr, 0.22 + 0.15 * _hash(seed, k + 30), sin(a) * rr), Vector3(s, s * 0.8, s),
			center, 0.95, -0.05, dark, mid, light, seed + k + 1)
	if berries:
		var fruit := Color(0.75, 0.12, 0.16) if seed % 2 == 0 else Color(0.35, 0.3, 0.85)
		for k in 9:
			var a := TAU * _hash(seed, k + 60)
			var y := 0.3 + 0.45 * _hash(seed, k + 70)
			var rr := 0.58 * sqrt(maxf(0.15, 1.0 - pow((y - 0.4) / 0.55, 2.0)))
			var c := Vector3(cos(a) * rr, y, sin(a) * rr)
			var o := c.normalized()
			for f in 4:
				var b0 := TAU * f / 4.0
				var b1 := TAU * (f + 1) / 4.0
				var p0 := c + Vector3(cos(b0), 0, sin(b0)) * 0.05
				var p1 := c + Vector3(cos(b1), 0, sin(b1)) * 0.05
				_tri(st, p0, c + Vector3(0, 0.05, 0) + o * 0.03, p1, o, Vector3.UP, o, fruit, fruit.lightened(0.4), fruit, o + Vector3.UP)
	st.index()
	return st.commit()

static func boulder(seed: int) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var ico := _ico(2)
	var verts: Array = ico[0]
	var pts: Array[Vector3] = []
	var sq := Vector3(1.0 + 0.4 * _hash(seed, 1), 0.62 + 0.3 * _hash(seed, 2), 0.9 + 0.3 * _hash(seed, 3))
	for i in verts.size():
		var d: Vector3 = verts[i]
		# chunky facets: quantised noise along a few planes
		var n := 0.0
		for k in 5:
			var pl := Vector3(_hash(seed + k, 11) - 0.5, _hash(seed + k, 12) - 0.5, _hash(seed + k, 13) - 0.5).normalized()
			n += absf(d.dot(pl)) * 0.12
		var p := d * (0.85 + n) * sq
		p.y = maxf(p.y, -0.15)
		pts.append(p)
	for tri in ico[1]:
		var a: Vector3 = pts[tri[0]]
		var b: Vector3 = pts[tri[1]]
		var c: Vector3 = pts[tri[2]]
		var fn := (b - a).cross(c - a).normalized()
		for p in [a, c, b]:
			var up := clampf(fn.y, 0.0, 1.0)
			var col := Color(0.42, 0.4, 0.36).lerp(Color(0.62, 0.6, 0.52), up)
			_v(st, p, fn, col)
	st.index()
	return st.commit()

## A tuft of bent blades (no textures, vertex colours from dark base to light tip).
static func grass_tuft(seed: int, blades: int = 7) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for k in blades:
		var a := TAU * _hash(seed, k)
		var off := Vector3(cos(a), 0, sin(a)) * 0.12 * _hash(seed, k + 50)
		var h := 0.28 + 0.3 * _hash(seed, k + 100)
		var w := 0.045 + 0.02 * _hash(seed, k + 150)
		var bend := Vector3(cos(a), 0, sin(a)) * h * 0.45
		var side := Vector3(-sin(a + 1.2), 0, cos(a + 1.2)) * w
		var base_c := Color(0.12, 0.22, 0.06)
		var tip_c := Color(0.5, 0.62, 0.2).lerp(Color(0.72, 0.68, 0.3), _hash(seed, k + 200) * 0.6)
		var p0 := off - side
		var p1 := off + side
		var mid0 := off + bend * 0.35 + Vector3(0, h * 0.55, 0) - side * 0.6
		var mid1 := off + bend * 0.35 + Vector3(0, h * 0.55, 0) + side * 0.6
		var tip := off + bend + Vector3(0, h, 0)
		var n := Vector3.UP
		var cm := base_c.lerp(tip_c, 0.55)
		_v(st, p0, n, base_c); _v(st, mid0, n, cm); _v(st, p1, n, base_c)
		_v(st, p1, n, base_c); _v(st, mid0, n, cm); _v(st, mid1, n, cm)
		_v(st, mid0, n, cm); _v(st, tip, n, tip_c); _v(st, mid1, n, cm)
	return st.commit()

static func flower(seed: int, petal: Color) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var stem := Color(0.2, 0.35, 0.1)
	for k in 3:
		var a := TAU * _hash(seed, k)
		var off := Vector3(cos(a), 0, sin(a)) * 0.1 * k
		var h := 0.25 + 0.12 * _hash(seed, k + 9)
		var s := Vector3(0.012, 0, 0.012)
		_v(st, off - s, Vector3.UP, stem); _v(st, off + Vector3(0, h, 0), Vector3.UP, stem); _v(st, off + s, Vector3.UP, stem)
		var c := off + Vector3(0, h, 0)
		for p in 5:
			var b := TAU * p / 5.0 + a
			var q0 := c + Vector3(cos(b - 0.45), 0.02, sin(b - 0.45)) * 0.07
			var q1 := c + Vector3(cos(b), 0.05, sin(b)) * 0.13
			var q2 := c + Vector3(cos(b + 0.45), 0.02, sin(b + 0.45)) * 0.07
			_v(st, c, Vector3.UP, petal.lightened(0.3)); _v(st, q1, Vector3.UP, petal); _v(st, q0, Vector3.UP, petal)
			_v(st, c, Vector3.UP, petal.lightened(0.3)); _v(st, q2, Vector3.UP, petal); _v(st, q1, Vector3.UP, petal)
	return st.commit()
