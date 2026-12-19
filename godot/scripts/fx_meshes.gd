extends RefCounted
## The low-poly matter spells are made of: leaves, feathers, ice, stone, bone, bells, glass.
## Every piece is built once in code, vertex-painted, flat-shaded, in one vertex layout
## (position, normal, colour, uv) so they all share fx_matter's and fx_spirit's pipelines.
## COLOR.a: 1 is plain matter; under 1 it glows (matter) or is the leaded edge (glass).

var v := PackedVector3Array()
var n := PackedVector3Array()
var c := PackedColorArray()
var u := PackedVector2Array()

static func _blank() -> Variant:
	return (load("res://scripts/fx_meshes.gd") as GDScript).new()

static func make(kind: String) -> ArrayMesh:
	var b: Variant = _blank()
	b.call("_" + kind)
	return b.commit()

func commit() -> ArrayMesh:
	var a := []
	a.resize(Mesh.ARRAY_MAX)
	a[Mesh.ARRAY_VERTEX] = v
	a[Mesh.ARRAY_NORMAL] = n
	a[Mesh.ARRAY_COLOR] = c
	a[Mesh.ARRAY_TEX_UV] = u
	var m := ArrayMesh.new()
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a)
	# pieces are thrown about on the GPU: never cull them by their resting box
	m.custom_aabb = AABB(Vector3(-4, -4, -4), Vector3(8, 8, 8))
	return m

# ------------------------------------------------------------------ building blocks

func tri(p: Vector3, q: Vector3, r: Vector3, a: Color, b := Color(-1, 0, 0), d := Color(-1, 0, 0),
		ua := Vector2.ZERO, ub := Vector2.ZERO, ud := Vector2.ZERO) -> void:
	var nn := (r - p).cross(q - p).normalized()
	v.append_array([p, q, r])
	n.append_array([nn, nn, nn])
	c.append_array([a, b if b.r >= 0.0 else a, d if d.r >= 0.0 else a])
	u.append_array([ua, ub, ud])

## p q r s round its rim; `a` colours p and s, `b` q and r.
func quad(p: Vector3, q: Vector3, r: Vector3, s: Vector3, a: Color, b := Color(-1, 0, 0),
		uvs := [Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 1)]) -> void:
	var bb := b if b.r >= 0.0 else a
	tri(p, q, r, a, bb, bb, uvs[0], uvs[1], uvs[2])
	tri(p, r, s, a, bb, a, uvs[0], uvs[2], uvs[3])

func box(at: Vector3, size: Vector3, col: Color, top := Color(-1, 0, 0)) -> void:
	var h := size * 0.5
	var p: Array[Vector3] = []
	for k in 8:
		p.append(at + Vector3(h.x if k & 1 else -h.x, h.y if k & 2 else -h.y, h.z if k & 4 else -h.z))
	quad(p[0], p[1], p[5], p[4], col.darkened(0.3))
	quad(p[2], p[3], p[7], p[6], top if top.r >= 0.0 else col.lightened(0.12))
	quad(p[0], p[1], p[3], p[2], col)
	quad(p[4], p[5], p[7], p[6], col)
	quad(p[0], p[4], p[6], p[2], col.darkened(0.1))
	quad(p[1], p[5], p[7], p[3], col.darkened(0.1))

## A tube or cone from a to b.
func rod(a: Vector3, b: Vector3, ra: float, rb: float, ca: Color, cb := Color(-1, 0, 0), sides := 5) -> void:
	var d := (b - a).normalized()
	var x := d.cross(Vector3.UP if absf(d.y) < 0.9 else Vector3.RIGHT).normalized()
	var y := d.cross(x)
	for k in sides:
		var t0 := TAU * k / sides
		var t1 := TAU * (k + 1) / sides
		var e0 := x * cos(t0) + y * sin(t0)
		var e1 := x * cos(t1) + y * sin(t1)
		quad(a + e0 * ra, b + e0 * rb, b + e1 * rb, a + e1 * ra, ca, cb)

func tube(path: Array, radii: Array, ca: Color, cb: Color, sides := 5) -> void:
	for k in path.size() - 1:
		var t := float(k) / (path.size() - 1)
		var t2 := float(k + 1) / (path.size() - 1)
		rod(path[k], path[k + 1], radii[k], radii[k + 1], ca.lerp(cb, t), ca.lerp(cb, t2), sides)

func ball(at: Vector3, r: Vector3, col: Color, seg := 7, rings := 5) -> void:
	for j in rings:
		var a0 := PI * j / rings
		var a1 := PI * (j + 1) / rings
		for k in seg:
			var b0 := TAU * k / seg
			var b1 := TAU * (k + 1) / seg
			var f := func(a: float, b: float) -> Vector3:
				return at + Vector3(sin(a) * cos(b), cos(a), sin(a) * sin(b)) * r
			quad(f.call(a0, b0), f.call(a1, b0), f.call(a1, b1), f.call(a0, b1), col)

## Spin a profile (radius, y) round the y axis, one colour per band.
func lathe(profile: Array, cols: Array, sides := 12) -> void:
	for j in profile.size() - 1:
		var p: Vector2 = profile[j]
		var q: Vector2 = profile[j + 1]
		for k in sides:
			var a := TAU * k / sides
			var b := TAU * (k + 1) / sides
			quad(Vector3(cos(a) * p.x, p.y, sin(a) * p.x), Vector3(cos(a) * q.x, q.y, sin(a) * q.x),
				Vector3(cos(b) * q.x, q.y, sin(b) * q.x), Vector3(cos(b) * p.x, p.y, sin(b) * p.x), cols[j])

## A flat outline (xy) given thickness `t` along z; a fan from its centre, so star-shaped only.
func plate(pts: Array, t: float, col: Color, edge: Color, mid := Vector2.INF) -> void:
	if mid == Vector2.INF:
		mid = Vector2.ZERO
		for p: Vector2 in pts:
			mid += p
		mid /= pts.size()
	for k in pts.size():
		var p: Vector2 = pts[k]
		var q: Vector2 = pts[(k + 1) % pts.size()]
		tri(Vector3(mid.x, mid.y, t), Vector3(p.x, p.y, t), Vector3(q.x, q.y, t), col.lightened(0.1), col, col)
		tri(Vector3(mid.x, mid.y, -t), Vector3(p.x, p.y, -t), Vector3(q.x, q.y, -t), col.darkened(0.1), col.darkened(0.15), col.darkened(0.15))
		quad(Vector3(p.x, p.y, t), Vector3(q.x, q.y, t), Vector3(q.x, q.y, -t), Vector3(p.x, p.y, -t), edge)

## Turn everything built so far.
func turn(b: Basis) -> void:
	for k in v.size():
		v[k] = b * v[k]
		n[k] = b * n[k]

static func _h(i: int, s := 0) -> float:
	var x := sin(float(i) * 127.1 + float(s) * 311.7) * 43758.5453
	return x - floorf(x)

# ------------------------------------------------------------------ ice, stone, storm

func _ice() -> void:      # a hexagonal crystal, 1 m tall
	var deep := Color(0.16, 0.46, 0.98)
	var pale := Color(0.72, 0.94, 1.0)
	var k6 := 6
	for k in k6:
		var a := TAU * k / k6
		var b := TAU * (k + 1) / k6
		var r0 := 0.15
		var r1 := 0.2
		var p0 := Vector3(cos(a) * r0, 0, sin(a) * r0)
		var q0 := Vector3(cos(b) * r0, 0, sin(b) * r0)
		var p1 := Vector3(cos(a) * r1, 0.55 + 0.1 * _h(k), sin(a) * r1)
		var q1 := Vector3(cos(b) * r1, 0.55 + 0.1 * _h((k + 1) % k6), sin(b) * r1)
		var s := 0.78 + 0.22 * float(k % 2)
		quad(p0, p1, q1, q0, deep * Color(s, s, s, 1.0), deep.lerp(pale, 0.6) * Color(s, s, s, 1.0))
		tri(p1, Vector3(0.03, 1.0, 0.02), q1, deep.lerp(pale, 0.75), Color(1, 1, 1), deep.lerp(pale, 0.5 + 0.4 * (k % 2)))

func _slab() -> void:     # a broken plate of rock, 1 m across, thick
	var pts: Array = []
	for k in 7:
		var a := TAU * (k + 0.5 * _h(k, 3)) / 7.0
		var r := 0.42 + 0.14 * _h(k, 5)
		pts.append(Vector2(cos(a) * r, sin(a) * r * 0.85))
	plate(pts, 0.13, Color(0.78, 0.7, 0.6), Color(0.42, 0.34, 0.28))
	turn(Basis(Vector3.RIGHT, -PI * 0.5))

func _rock() -> void:
	var t := (1.0 + sqrt(5.0)) * 0.5
	var p := [Vector3(-1, t, 0), Vector3(1, t, 0), Vector3(-1, -t, 0), Vector3(1, -t, 0), Vector3(0, -1, t), Vector3(0, 1, t),
		Vector3(0, -1, -t), Vector3(0, 1, -t), Vector3(t, 0, -1), Vector3(t, 0, 1), Vector3(-t, 0, -1), Vector3(-t, 0, 1)]
	for k in 12:
		p[k] = (p[k] as Vector3).normalized() * (0.36 + 0.2 * _h(k, 9)) * Vector3(1.1, 0.85, 1.0)
	var f := [0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8,
		3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1]
	for k in 20:
		var g := 0.62 + 0.3 * _h(k, 4)
		tri(p[f[k * 3]], p[f[k * 3 + 1]], p[f[k * 3 + 2]], Color(g, g * 0.92, g * 0.82))

func _berg() -> void:     # Glacial Comet: a torn-off mountain of ice, 2 m, its point down
	for k in 11:
		var s: Variant = _blank()
		s._ice()
		var a := TAU * k / 10.0
		var up := Vector3(cos(a) * 0.75, 0.55 + 0.5 * _h(k, 8), sin(a) * 0.75).normalized() if k < 10 else Vector3(0.1, 1, 0)
		var l := 0.9 + 0.7 * _h(k, 2) if k < 10 else 1.7
		var b := Basis.looking_at(up, Vector3.RIGHT if absf(up.y) > 0.95 else Vector3.UP) * Basis(Vector3.RIGHT, -PI * 0.5)
		s.turn(b.scaled_local(Vector3(2.6, l, 2.6)))
		v.append_array(s.v); n.append_array(s.n); c.append_array(s.c); u.append_array(s.u)
	ball(Vector3(0, -0.15, 0), Vector3(0.62, 0.7, 0.62), Color(0.36, 0.56, 0.8), 6, 4)

func _bolt() -> void:     # lightning: a zigzag blade 1 m along +z
	var p := Vector3.ZERO
	for k in 7:
		var q := Vector3((_h(k, 6) - 0.5) * 0.34, (_h(k, 7) - 0.5) * 0.2, (k + 1) / 7.0)
		if k == 6:
			q = Vector3(0, 0, 1)
		var w := 0.045 * (1.1 - k / 7.0)
		for d: Vector3 in [Vector3(w, 0, 0), Vector3(0, w, 0)]:
			quad(p - d, p + d, q + d * 0.8, q - d * 0.8, Color(1, 1, 1, 0.4))
		if k == 2 or k == 4:
			var e := q + Vector3(0.22 * (1 if k == 2 else -1), 0.03, 0.17)
			quad(q - Vector3(w, 0, 0) * 0.6, q + Vector3(w, 0, 0) * 0.6, e, e, Color(1, 1, 1, 0.2))
		p = q

# ------------------------------------------------------------------ growing things

func _leaf() -> void:     # 1 m along +z, folded on its midrib, tip drooping
	var w := [0.02, 0.2, 0.27, 0.2, 0.0]
	for k in 4:
		var z0 := k / 4.0
		var z1 := (k + 1) / 4.0
		var y0 := 0.16 * sin(z0 * PI) - 0.1 * z0 * z0
		var y1 := 0.16 * sin(z1 * PI) - 0.1 * z1 * z1
		for s: float in [-1.0, 1.0]:
			var col := Color(0.92, 1.0, 0.85) if s > 0 else Color(0.68, 0.8, 0.6)
			quad(Vector3(0, y0 - 0.05, z0), Vector3(s * w[k], y0 + 0.05, z0), Vector3(s * w[k + 1], y1 + 0.05, z1), Vector3(0, y1 - 0.05, z1), col.darkened(0.25), col)

func _autumn() -> void:   # a five-lobed leaf, 1 m across
	var pts: Array = []
	for k in 10:
		var a := PI * 0.5 + TAU * k / 10.0
		var r: float = [0.58, 0.24, 0.5, 0.2, 0.4, 0.12, 0.4, 0.2, 0.5, 0.24][k]
		pts.append(Vector2(cos(a) * r, sin(a) * r))
	for k in 10:
		var p: Vector2 = pts[k]
		var q: Vector2 = pts[(k + 1) % 10]
		var s := 0.8 + 0.2 * (k % 2)
		tri(Vector3(0, -0.06, 0), Vector3(p.x, 0.12 * p.length(), p.y), Vector3(q.x, 0.12 * q.length(), q.y), Color(s * 0.7, s * 0.62, s * 0.55), Color(s, s, s), Color(s, s, s))
	rod(Vector3.ZERO, Vector3(0, 0, -0.42), 0.02, 0.015, Color(0.5, 0.35, 0.2), Color(-1, 0, 0), 3)

func _petal() -> void:    # 1 m tall, broad, curling outward (+z) at its tip
	var w := [0.12, 0.3, 0.36, 0.24, 0.0]
	var z := [0.0, -0.06, -0.03, 0.12, 0.38]
	for k in 4:
		for s: float in [-1.0, 1.0]:
			var y0 := k / 4.0
			var y1 := (k + 1) / 4.0
			var col := Color(1, 1, 1) if s > 0 else Color(0.84, 0.84, 0.86)
			quad(Vector3(0, y0, z[k]), Vector3(s * w[k], y0, z[k] - 0.09), Vector3(s * w[k + 1], y1, z[k + 1] - 0.09), Vector3(0, y1, z[k + 1]), col.darkened(0.3 - 0.07 * k), col.darkened(0.12))

func _flower() -> void:   # open, facing up, 1 m across
	for k in 5:
		var a := TAU * k / 5.0
		var d := Vector3(cos(a), 0, sin(a))
		var s := Vector3(-sin(a), 0, cos(a))
		var m := d * 0.3 + Vector3(0, 0.16, 0)
		tri(Vector3.ZERO, m + s * 0.2, d * 0.52 + Vector3(0, 0.1, 0), Color(0.9, 0.75, 0.7), Color(1, 1, 1), Color(1, 1, 1))
		tri(Vector3.ZERO, d * 0.52 + Vector3(0, 0.1, 0), m - s * 0.2, Color(0.9, 0.75, 0.7), Color(1, 1, 1), Color(0.88, 0.88, 0.9))
	ball(Vector3(0, 0.08, 0), Vector3(0.12, 0.1, 0.12), Color(1.0, 0.72, 0.2), 6, 4)

func _cane() -> void:     # a briar arching from the ground to fall 1 m along +z: thorns, and leaves on it
	var path: Array = []
	var rad: Array = []
	for k in 8:
		var t := k / 7.0
		path.append(Vector3(0.12 * sin(t * 5.0), sin(t * PI * 0.94) * 0.72, t))
		rad.append(0.1 * (1.05 - 0.75 * t))
	tube(path, rad, Color(0.3, 0.2, 0.13), Color(0.46, 0.4, 0.24), 5)
	for k in range(1, 7):
		var p: Vector3 = path[k]
		var s := 1.0 if k % 2 == 0 else -1.0
		rod(p, p + Vector3(s * 0.2, 0.16, -0.08), 0.055, 0.0, Color(0.6, 0.4, 0.26), Color(1.0, 0.92, 0.72), 4)
		var o := Vector3(-s * 0.34, 0.08, 0.2)   # a broad leaf on the other side, folded on its rib
		var w := Vector3(0.06, 0.0, 0.1 * s)
		var g := Color(0.1, 0.24, 0.05) if k % 3 else Color(0.2, 0.4, 0.08)
		var m := p + o * 0.5 + Vector3(0, 0.05, 0)
		tri(p, m + w, p + o, g * 0.8, g * 1.3, g * 1.15)
		tri(p, p + o, m - w, g * 0.55, g * 0.9, g * 0.75)

func _tendril() -> void:  # a vine rising 1 m and curling over at its end
	var path: Array = []
	var rad: Array = []
	for k in 13:
		var t := k / 12.0
		if t < 0.6:
			path.append(Vector3(0.08 * sin(t * 9.0), t * 1.35, 0.1 * t))
		else:
			var a := (t - 0.6) / 0.4 * TAU * 0.95
			var r := 0.17 * (1.0 - 0.6 * (t - 0.6) / 0.4)
			path.append(Vector3(0.06 * (t - 0.6), 0.81 + sin(a) * r, 0.06 + 0.17 - cos(a) * r))
		rad.append(0.055 * (1.1 - 0.85 * t))
	tube(path, rad, Color(0.5, 0.42, 0.25), Color(0.62, 0.9, 0.4), 5)
	for k: int in [3, 5, 7]:
		var p: Vector3 = path[k]
		var s := 1.0 if k != 5 else -1.0
		tri(p, p + Vector3(s * 0.2, 0.14, 0.04), p + Vector3(s * 0.26, 0.0, 0.0), Color(0.7, 0.95, 0.45), Color(0.85, 1, 0.6), Color(0.55, 0.8, 0.35))

func _root() -> void:     # a thick root bursting out of the ground and diving back, 1 m along +z
	var path: Array = []
	var rad: Array = []
	for k in 7:
		var t := k / 6.0
		path.append(Vector3(0.1 * sin(t * 7.0), 0.34 * sin(t * PI) + 0.1 * sin(t * 11.0), t))
		rad.append(0.12 * (1.1 - 0.8 * t))
	tube(path, rad, Color(0.5, 0.36, 0.23), Color(0.72, 0.56, 0.36), 6)
	rod(path[2], path[2] + Vector3(0.28, 0.12, 0.16), 0.06, 0.0, Color(0.6, 0.45, 0.28), Color(0.78, 0.62, 0.4), 4)
	rod(path[4], path[4] + Vector3(-0.24, 0.08, 0.14), 0.05, 0.0, Color(0.6, 0.45, 0.28), Color(0.78, 0.62, 0.4), 4)

# ------------------------------------------------------------------ beasts and the dead

func _feather() -> void:  # 1 m along +z, its vane notched, quill bare
	var w := [0.05, 0.15, 0.18, 0.15, 0.1, 0.0]
	var z := [-0.28, -0.12, 0.08, 0.3, 0.5, 0.66]
	for k in 5:
		for s: float in [-1.0, 1.0]:
			var cut := 0.0 if k != 2 or s < 0.0 else 0.09
			var col := Color(1, 1, 1) if s > 0 else Color(0.78, 0.8, 0.85)
			quad(Vector3(0, 0.02, z[k]), Vector3(s * (w[k] - cut), 0.05, z[k] - 0.05), Vector3(s * w[k + 1], 0.05, z[k + 1] - 0.05), Vector3(0, 0.02, z[k + 1]), col.darkened(0.2), col)
	rod(Vector3(0, 0.02, -0.5), Vector3(0, 0.03, 0.5), 0.018, 0.01, Color(0.96, 0.9, 0.78), Color(-1, 0, 0), 3)

func _tusk() -> void:     # a bone spike, 1 m tall, hooked
	var path: Array = []
	var rad: Array = []
	for k in 7:
		var t := k / 6.0
		path.append(Vector3(0, t, 0.28 * t * t - 0.05))
		rad.append(0.15 * pow(1.0 - t, 0.7) + 0.004)
	tube(path, rad, Color(0.6, 0.52, 0.42), Color(1.0, 0.97, 0.88), 6)
	ball(Vector3(0, 0.04, -0.04), Vector3(0.2, 0.1, 0.2), Color(0.5, 0.44, 0.36), 6, 4)

func _skull_at(s: float, col: Color) -> void:
	ball(Vector3(0, 0.16, -0.04) * s, Vector3(0.3, 0.29, 0.34) * s, col, 8, 6)
	box(Vector3(0, -0.12, 0.13) * s, Vector3(0.3, 0.16, 0.26) * s, col.darkened(0.08))
	for x: float in [-1.0, 1.0]:
		ball(Vector3(x * 0.135, 0.09, 0.25) * s, Vector3(0.125, 0.135, 0.09) * s, Color(0.05, 0.08, 0.08), 5, 4)
		ball(Vector3(x * 0.135, 0.08, 0.33) * s, Vector3(0.05, 0.05, 0.04) * s, Color(0.6, 1.0, 0.8, 0.0), 4, 3)
	tri(Vector3(-0.05, -0.02, 0.32) * s, Vector3(0, 0.07, 0.31) * s, Vector3(0.05, -0.02, 0.32) * s, Color(0.05, 0.08, 0.08))
	for k in 4:
		box(Vector3(-0.09 + 0.06 * k, -0.2, 0.25) * s, Vector3(0.04, 0.08, 0.03) * s, Color(0.95, 0.92, 0.8))

func _skull() -> void:
	_skull_at(1.0, Color(0.93, 0.9, 0.78))

func _firetail() -> void: # ghost fire torn back off a skull: ragged tongues along -z
	for k in 7:
		var a := TAU * k / 7.0
		var d := Vector3(cos(a), sin(a) * 0.9, 0)
		var side := Vector3(-sin(a), cos(a), 0)
		var l := 1.0 + 0.8 * _h(k, 1)
		for j in 4:
			var at := func(t: float) -> Vector3:
				return d * 0.3 * (1.0 - 0.45 * t) + side * 0.16 * sin(t * 5.0 + k * 2.0) + Vector3(0, 0.16 * t, 0.12 - l * t)
			var t0 := j / 4.0
			var t1 := (j + 1) / 4.0
			var w0 := 0.2 * (1.0 - t0 * t0)
			var w1 := 0.2 * (1.0 - t1 * t1)
			quad(at.call(t0) - side * w0, at.call(t1) - side * w1, at.call(t1) + side * w1, at.call(t0) + side * w0,
				Color(1, 1, 1, 0.95 - 0.6 * t0), Color(1, 1, 1, 0.95 - 0.6 * t1), [Vector2(0, t0), Vector2(0, t1), Vector2(1, t1), Vector2(1, t0)])

func _wisp() -> void:     # a soul: a bright drop drawing a long curled tail after it, flying +z
	var pale := Color(1, 1, 1, 1.0)
	ball(Vector3(0, 0, 0.05), Vector3(0.2, 0.2, 0.26), pale, 8, 6)
	for s: float in [-1.0, 1.0]:   # two hollow eyes
		ball(Vector3(s * 0.08, 0.1, 0.22), Vector3(0.045, 0.07, 0.04), Color(0.05, 0.12, 0.2, 1), 5, 4)
	for q in 2:                    # the tail, and a thinner one wound round it
		var path: Array = []
		var rad: Array = []
		for k in 12:
			var t := k / 11.0
			var r := (0.1 + 0.2 * t) * (1.0 if q == 0 else -1.2)
			path.append(Vector3(sin(t * 6.5) * r, 0.1 * t + cos(t * 6.5) * r * 0.6 - r * 0.6, -0.05 - (1.75 if q == 0 else 1.25) * t))
			rad.append((0.17 if q == 0 else 0.07) * pow(1.0 - t, 0.8) + 0.004)
		tube(path, rad, Color(1, 1, 1, 0.95), Color(1, 1, 1, 0.25), 6)

func _grave() -> void:    # a round-headed headstone, 1 m tall, facing +z
	var pts: Array = [Vector2(0.34, 0.0), Vector2(0.34, 0.62)]
	for k in 6:
		var a := PI * (k + 1) / 7.0
		pts.append(Vector2(cos(a) * 0.34, 0.62 + sin(a) * 0.36))
	pts.append_array([Vector2(-0.34, 0.62), Vector2(-0.34, 0.0)])
	plate(pts, 0.1, Color(0.7, 0.72, 0.78), Color(0.45, 0.46, 0.54), Vector2(0, 0.45))
	var glow := Color(0.55, 0.95, 1.0, 0.1)
	box(Vector3(0, 0.6, 0.11), Vector3(0.06, 0.42, 0.02), glow)
	box(Vector3(0, 0.68, 0.11), Vector3(0.26, 0.06, 0.02), glow)
	box(Vector3(0, 0.03, 0.02), Vector3(0.86, 0.12, 0.36), Color(0.5, 0.5, 0.56))

func _bear() -> void:     # a roaring bear's head, about 1.2 m, facing +z
	var fur := Color(0.6, 0.42, 0.26)
	var pale := Color(0.9, 0.74, 0.52)
	var tooth := Color(1, 0.98, 0.9)
	var none := Color(-1, 0, 0)
	for k in 15:                                            # a ragged ruff, so no edge is straight
		var a := TAU * (k + 0.5) / 15.0
		var d := Vector3(cos(a), sin(a), 0)
		var l := 0.74 + 0.1 * _h(k, 2) if d.y < 0.35 else 0.56
		rod(d * 0.34 + Vector3(0, 0.02, -0.1), d * l + Vector3(0, 0.0, -0.24), 0.17, 0.0, fur.darkened(0.25), fur.darkened(0.05 + 0.2 * (k % 2)), 4)
	ball(Vector3(0, 0.12, -0.05), Vector3(0.48, 0.42, 0.4), fur, 11, 8)
	for x: float in [-1.0, 1.0]:
		ball(Vector3(x * 0.38, 0.5, -0.08), Vector3(0.18, 0.18, 0.09), fur.darkened(0.2), 8, 6)            # round ears
		ball(Vector3(x * 0.38, 0.49, 0.0), Vector3(0.11, 0.11, 0.05), pale.darkened(0.15), 7, 5)
		ball(Vector3(x * 0.27, -0.06, 0.2), Vector3(0.18, 0.2, 0.18), fur.lightened(0.1), 7, 6)            # cheeks
		ball(Vector3(x * 0.19, 0.22, 0.31), Vector3(0.075, 0.05, 0.05), Color(0.85, 1.0, 0.5, 0.0), 6, 4)  # eyes
		rod(Vector3(x * 0.34, 0.38, 0.22), Vector3(x * 0.07, 0.24, 0.38), 0.07, 0.05, fur.darkened(0.5), none, 5)   # scowl
		ball(Vector3(x * 0.1, 0.0, 0.46), Vector3(0.15, 0.11, 0.17), pale, 7, 5)                           # lips drawn up
		rod(Vector3(x * 0.15, -0.05, 0.5), Vector3(x * 0.14, -0.27, 0.52), 0.05, 0.0, tooth, none, 5)
		rod(Vector3(x * 0.12, -0.44, 0.42), Vector3(x * 0.12, -0.25, 0.46), 0.045, 0.0, tooth, none, 5)
	ball(Vector3(0, 0.1, 0.4), Vector3(0.13, 0.1, 0.24), pale.darkened(0.08), 7, 5)                         # bridge
	ball(Vector3(0, 0.1, 0.63), Vector3(0.1, 0.07, 0.06), Color(0.1, 0.08, 0.09), 7, 5)                     # nose
	ball(Vector3(0, -0.22, 0.26), Vector3(0.23, 0.24, 0.2), Color(0.16, 0.03, 0.04), 8, 6)                  # the throat
	ball(Vector3(0, -0.36, 0.38), Vector3(0.1, 0.05, 0.14), Color(0.85, 0.3, 0.3), 6, 4)
	ball(Vector3(0, -0.5, 0.26), Vector3(0.22, 0.1, 0.24), pale.darkened(0.15), 8, 5)                       # the jaw, dropped

func _clod() -> void:     # a piece of turf torn up: grass on top, dark earth and root ends under it
	var top: Array = []
	for k in 8:
		var a := TAU * (k + 0.5 * _h(k, 3)) / 8.0
		top.append(Vector3(cos(a), 0, sin(a)) * (0.42 + 0.14 * _h(k, 5)) + Vector3(0, 0.12 + 0.06 * _h(k, 6), 0))
	for k in 8:
		var p: Vector3 = top[k]
		var q: Vector3 = top[(k + 1) % 8]
		var e := 0.8 + 0.3 * _h(k, 7)
		tri(Vector3(0, 0.24, 0), q, p, Color(0.2, 0.34, 0.09) * Color(e, e, e, 1))
		var pl := Vector3(p.x * 0.72, -0.16 - 0.14 * _h(k, 8), p.z * 0.72)
		var ql := Vector3(q.x * 0.72, -0.16 - 0.14 * _h((k + 1) % 8, 8), q.z * 0.72)
		quad(p, q, ql, pl, Color(0.25, 0.15, 0.08) * Color(e, e, e, 1), Color(0.25, 0.15, 0.08) * Color(e, e, e, 1))
		tri(pl, ql, Vector3(0, -0.42, 0), Color(0.13, 0.08, 0.045))
		if k % 2 == 0:   # grass over the lip
			tri(p * 0.9, p * 0.9 + Vector3(0.08, 0, 0.05), p * 1.1 + Vector3(0, 0.26, 0), Color(0.18, 0.32, 0.08), Color(0.18, 0.32, 0.08), Color(0.42, 0.62, 0.18))
	rod(Vector3(0.1, -0.25, 0), Vector3(0.3, -0.62, 0.1), 0.05, 0.0, Color(0.62, 0.46, 0.3), Color(-1, 0, 0), 4)

func _hawk() -> void:     # a shrike stooping along +z, wings swept back, 2 m span
	var w := Color(1, 1, 1, 0.95)
	for s: float in [-1.0, 1.0]:
		var sh := Vector3(s * 0.08, 0.02, 0.18)
		var wr := Vector3(s * 0.48, 0.12, 0.3)
		quad(sh, wr, wr + Vector3(0, 0, -0.34), sh + Vector3(0, 0, -0.42), w, w)
		for k in 5:   # flight feathers
			var t := k / 4.0
			var tip := Vector3(s * lerpf(1.12, 0.6, t), 0.02, lerpf(-0.28, -0.78, t))
			var b0 := wr + Vector3(0, 0, -0.34 * t * 0.9)
			tri(b0, tip, b0 + Vector3(-s * 0.06, 0, -0.16), w, Color(1, 1, 1, 0.6), Color(0.85, 0.85, 0.9, 0.9))
	ball(Vector3(0, 0, 0.0), Vector3(0.11, 0.1, 0.44), w, 6, 5)
	ball(Vector3(0, 0.05, 0.46), Vector3(0.1, 0.1, 0.13), w, 6, 4)
	rod(Vector3(0, 0.04, 0.55), Vector3(0, -0.02, 0.74), 0.06, 0.0, Color(1.0, 0.8, 0.35, 1), Color(-1, 0, 0), 4)
	for k in 3:
		tri(Vector3(0, 0, -0.36), Vector3((k - 1) * 0.2 - 0.07, 0, -0.92), Vector3((k - 1) * 0.2 + 0.07, 0, -0.92), w, Color(1, 1, 1, 0.5), Color(1, 1, 1, 0.5))

func _claw() -> void:     # one talon's cut hanging in the air: a crescent in xy, 1 m
	var pts: Array = []
	for k in 9:
		var a := lerpf(-1.15, 1.15, k / 8.0)
		pts.append(Vector2(cos(a) * 0.62 - 0.4, sin(a) * 0.62))
	for k in 8:
		var t0 := k / 8.0
		var t1 := (k + 1) / 8.0
		var i0 := (pts[k] as Vector2) - Vector2(0.17 * sin(t0 * PI), 0)
		var i1 := (pts[k + 1] as Vector2) - Vector2(0.17 * sin(t1 * PI), 0)
		quad(Vector3(pts[k].x, pts[k].y, 0), Vector3(i0.x, i0.y, 0), Vector3(i1.x, i1.y, 0), Vector3(pts[k + 1].x, pts[k + 1].y, 0),
			Color(1, 1, 1, 0.0), Color(1, 1, 1, 0.9), [Vector2(t0, 1), Vector2(t0, 0), Vector2(t1, 0), Vector2(t1, 1)])

# ------------------------------------------------------------------ war and craft

func _arrow() -> void:    # 1.7 m along +z, point forward
	rod(Vector3(0, 0, -0.8), Vector3(0, 0, 0.6), 0.05, 0.05, Color(1.0, 0.86, 0.6), Color(-1, 0, 0), 4)
	for k in 4:
		var a := TAU * k / 4.0
		var b := TAU * (k + 1) / 4.0
		tri(Vector3(cos(a) * 0.17, sin(a) * 0.17, 0.46), Vector3(0, 0, 0.96), Vector3(cos(b) * 0.17, sin(b) * 0.17, 0.46), Color(0.95, 0.98, 1.0))
	for k in 3:
		var d := Vector3(cos(TAU * k / 3.0 + 0.5), sin(TAU * k / 3.0 + 0.5), 0)
		quad(d * 0.03 + Vector3(0, 0, -0.36), d * 0.27 + Vector3(0, 0, -0.56), d * 0.27 + Vector3(0, 0, -0.9), d * 0.03 + Vector3(0, 0, -0.78),
			Color(0.5, 0.85, 0.4), Color(0.85, 1.0, 0.7))

func _spear() -> void:    # 2.4 m along +z
	rod(Vector3(0, 0, -1.2), Vector3(0, 0, 0.75), 0.045, 0.04, Color(0.5, 0.3, 0.18), Color(0.62, 0.4, 0.24), 5)
	rod(Vector3(0, 0, 0.66), Vector3(0, 0, 0.82), 0.09, 0.06, Color(0.95, 0.75, 0.35), Color(-1, 0, 0), 6)
	for s: float in [-1.0, 1.0]:
		for y: float in [-1.0, 1.0]:
			quad(Vector3(0, 0, 0.78), Vector3(s * 0.15, 0, 0.94), Vector3(0, 0, 1.35), Vector3(0, y * 0.05, 0.96), Color(0.8, 0.82, 0.88), Color(1, 1, 1))
	for k in 3:
		var a := TAU * k / 3.0
		tri(Vector3(0, 0, 0.7), Vector3(cos(a) * 0.14, sin(a) * 0.14 - 0.05, 0.46), Vector3(cos(a + 1.2) * 0.14, sin(a + 1.2) * 0.14 - 0.05, 0.44), Color(0.85, 0.14, 0.1))

func _banner() -> void:   # a war banner planted at the origin, 3 m, its cloth facing +z
	rod(Vector3(0, -0.3, 0), Vector3(0, 3.0, 0), 0.06, 0.05, Color(0.45, 0.28, 0.16), Color(0.55, 0.36, 0.2), 5)
	rod(Vector3(0, 3.0, 0), Vector3(0, 3.4, 0), 0.12, 0.0, Color(1.0, 0.82, 0.4), Color(-1, 0, 0), 4)
	rod(Vector3(-0.55, 2.85, 0.05), Vector3(0.55, 2.85, 0.05), 0.045, 0.045, Color(0.95, 0.75, 0.35), Color(-1, 0, 0), 4)
	var red := Color(0.82, 0.13, 0.1)
	for k in 4:
		var y0 := 2.82 - 0.42 * k
		var y1 := y0 - 0.42
		var z0 := 0.08 + 0.09 * sin(k * 1.4)
		var z1 := 0.08 + 0.09 * sin((k + 1) * 1.4)
		for s: float in [-1.0, 1.0]:
			var lo0 := y0
			var lo1 := y1 - (0.0 if k < 3 else 0.3)
			quad(Vector3(0, lo0, z0), Vector3(s * 0.34, lo0, z0), Vector3(s * 0.34, lo1, z1), Vector3(0, y1, z1), red if s > 0 else red.darkened(0.18))
			quad(Vector3(s * 0.34, lo0, z0), Vector3(s * 0.48, lo0, z0), Vector3(s * 0.48, lo1, z1), Vector3(s * 0.34, lo1, z1), Color(1.0, 0.94, 0.78))
	plate([Vector2(0, 2.5), Vector2(0.17, 2.25), Vector2(0, 2.0), Vector2(-0.17, 2.25)], 0.19, Color(1.0, 0.85, 0.45), Color(0.9, 0.65, 0.25))

func _standard() -> void: # a gilt sun disc on a tall staff
	rod(Vector3(0, -0.3, 0), Vector3(0, 2.6, 0), 0.06, 0.05, Color(0.45, 0.28, 0.16), Color(0.55, 0.36, 0.2), 5)
	var pts: Array = []
	for k in 16:
		var a := TAU * k / 16.0
		var r := 0.48 if k % 2 == 0 else 0.3
		pts.append(Vector2(cos(a) * r, 2.85 + sin(a) * r))
	plate(pts, 0.06, Color(1.0, 0.84, 0.42), Color(0.85, 0.6, 0.22), Vector2(0, 2.85))
	for s: float in [-1.0, 1.0]:
		quad(Vector3(s * 0.05, 2.3, 0.06), Vector3(s * 0.26, 2.3, 0.06), Vector3(s * 0.3, 1.5, 0.12), Vector3(s * 0.1, 1.35, 0.12), Color(1.0, 0.95, 0.82), Color(0.85, 0.16, 0.12))

func _axe() -> void:      # a double-bitted axe, 1 m tall, its edges along x
	rod(Vector3(0, -0.15, 0), Vector3(0, 0.95, 0), 0.04, 0.035, Color(0.4, 0.24, 0.14), Color(0.5, 0.32, 0.2), 5)
	rod(Vector3(0, 0.95, 0), Vector3(0, 1.12, 0), 0.05, 0.0, Color(0.8, 0.82, 0.88), Color(-1, 0, 0), 4)
	var iron := Color(0.56, 0.58, 0.64)
	var edge := Color(1.0, 0.95, 0.92)
	for s: float in [-1.0, 1.0]:
		for z: float in [-1.0, 1.0]:
			var pts := [Vector3(s * 0.04, 0.84, z * 0.05), Vector3(s * 0.26, 0.98, z * 0.03), Vector3(s * 0.26, 0.44, z * 0.03), Vector3(s * 0.04, 0.62, z * 0.05)]
			quad(pts[0], pts[1], pts[2], pts[3], iron.darkened(0.25), iron)
			var rim := [Vector3(s * 0.34, 1.12, 0), Vector3(s * 0.49, 0.88, 0), Vector3(s * 0.5, 0.62, 0), Vector3(s * 0.36, 0.32, 0)]
			tri(pts[1], rim[0], rim[1], iron, edge, edge)
			quad(pts[1], rim[1], rim[2], pts[2], iron, edge)
			tri(pts[2], rim[2], rim[3], iron, edge, edge)
	box(Vector3(0, 0.72, 0), Vector3(0.12, 0.3, 0.13), Color(0.5, 0.12, 0.1))

func _hammer() -> void:   # a knight's maul, 1.3 m, head at the top
	rod(Vector3(0, 0, 0), Vector3(0, 1.0, 0), 0.05, 0.05, Color(0.34, 0.24, 0.2), Color(0.42, 0.3, 0.24), 6)
	box(Vector3(0, 1.08, 0), Vector3(0.62, 0.36, 0.36), Color(0.72, 0.76, 0.85), Color(0.9, 0.94, 1.0))
	for s: float in [-1.0, 1.0]:
		box(Vector3(s * 0.36, 1.08, 0), Vector3(0.14, 0.46, 0.46), Color(0.82, 0.86, 0.95), Color(1, 1, 1))
		box(Vector3(s * 0.22, 1.08, 0), Vector3(0.06, 0.4, 0.4), Color(0.45, 0.7, 1.0, 0.2))
	ball(Vector3(0, -0.04, 0), Vector3(0.09, 0.09, 0.09), Color(0.95, 0.76, 0.35), 6, 4)

func _sword() -> void:    # a broad blade point down, 1 m from tip (origin) to pommel
	for z: float in [-1.0, 1.0]:
		for s: float in [-1.0, 1.0]:
			quad(Vector3(0, 0.14, z * 0.03), Vector3(s * 0.08, 0.16, 0), Vector3(s * 0.095, 0.68, 0), Vector3(0, 0.68, z * 0.03), Color(0.7, 0.75, 0.86), Color(1, 1, 1))
			tri(Vector3(0, 0, 0), Vector3(s * 0.08, 0.16, 0), Vector3(0, 0.14, z * 0.03), Color(1, 1, 1))
	box(Vector3(0, 0.7, 0), Vector3(0.36, 0.06, 0.09), Color(0.95, 0.76, 0.35))
	rod(Vector3(0, 0.7, 0), Vector3(0, 0.94, 0), 0.03, 0.03, Color(0.2, 0.28, 0.6), Color(-1, 0, 0), 5)
	ball(Vector3(0, 0.97, 0), Vector3(0.05, 0.05, 0.05), Color(0.95, 0.76, 0.35), 6, 4)

func _dagger() -> void:   # a curved knife along +z, 1 m
	var p := [Vector3(0, 0, 0), Vector3(0.05, 0, 0.25), Vector3(0.04, 0, 0.5), Vector3(-0.1, 0, 0.78)]
	var w := [0.07, 0.085, 0.07, 0.0]
	for k in 3:
		for z: float in [-1.0, 1.0]:
			for s: float in [-1.0, 1.0]:
				quad(p[k] + Vector3(0, z * 0.025, 0), p[k] + Vector3(s * w[k], 0, 0), p[k + 1] + Vector3(s * w[k + 1], 0, 0), p[k + 1] + Vector3(0, z * 0.025 * (1 if k < 2 else 0), 0),
					Color(0.72, 0.7, 0.85), Color(1, 1, 1))
	box(Vector3(0, 0, -0.01), Vector3(0.24, 0.05, 0.05), Color(0.55, 0.36, 0.75))
	rod(Vector3.ZERO, Vector3(0.02, 0, -0.24), 0.035, 0.03, Color(0.24, 0.16, 0.32), Color(-1, 0, 0), 5)

func _shield() -> void:   # a kite shield, 1 m tall, facing +z
	var pts: Array = [Vector2(-0.34, 0.95), Vector2(0, 1.02), Vector2(0.34, 0.95), Vector2(0.33, 0.5), Vector2(0.18, 0.18), Vector2(0, 0), Vector2(-0.18, 0.18), Vector2(-0.33, 0.5)]
	plate(pts, 0.04, Color(0.26, 0.42, 0.86), Color(0.95, 0.78, 0.4), Vector2(0, 0.6))
	box(Vector3(0, 0.55, 0.06), Vector3(0.1, 0.86, 0.05), Color(0.98, 0.84, 0.48))
	box(Vector3(0, 0.66, 0.06), Vector3(0.6, 0.1, 0.05), Color(0.98, 0.84, 0.48))

func _tooth() -> void:    # an iron wedge along +z, 1 m, hooked barb at its root
	for k in 4:
		var a := TAU * k / 4.0
		var b := TAU * (k + 1) / 4.0
		var s := 0.65 + 0.35 * (k % 2)
		tri(Vector3(cos(a) * 0.2, sin(a) * 0.14, 0), Vector3(0, 0, 1.0), Vector3(cos(b) * 0.2, sin(b) * 0.14, 0), Color(0.5, 0.12, 0.1) * Color(s, s, s, 1), Color(1.0, 0.75, 0.65), Color(0.5, 0.12, 0.1) * Color(s, s, s, 1))
	for s: float in [-1.0, 1.0]:
		tri(Vector3(s * 0.16, 0, 0.1), Vector3(s * 0.42, 0.02, -0.28), Vector3(s * 0.04, 0, -0.04), Color(0.75, 0.2, 0.15), Color(1, 0.6, 0.5), Color(0.5, 0.1, 0.1))

func _link() -> void:     # a chain link, 1 m along +z
	var pts: Array = []
	for k in 11:
		var a := TAU * k / 10.0
		pts.append(Vector3(cos(a) * 0.24, 0, sin(a) * 0.26 + signf(sin(a)) * 0.2 * (1.0 if absf(sin(a)) > 0.01 else 0.0)))
	var r: Array = []
	r.resize(11)
	r.fill(0.085)
	tube(pts, r, Color(0.8, 0.82, 0.88), Color(0.66, 0.68, 0.76), 5)

func _gear() -> void:     # a brass cog, 1 m across, lying in xy
	var pts: Array = []
	for k in 32:
		var a := TAU * (k + 0.5) / 32.0
		var r := 0.5 if k % 4 < 2 else 0.37
		pts.append(Vector2(cos(a) * r, sin(a) * r))
	plate(pts, 0.08, Color(0.95, 0.72, 0.36), Color(0.6, 0.4, 0.18))
	for s: float in [-1.0, 1.0]:
		for k in 8:
			var a := TAU * k / 8.0
			var b := TAU * (k + 1) / 8.0
			tri(Vector3(0, 0, s * 0.09), Vector3(cos(a), sin(a), 0) * 0.17 + Vector3(0, 0, s * 0.09), Vector3(cos(b), sin(b), 0) * 0.17 + Vector3(0, 0, s * 0.09), Color(0.2, 0.13, 0.08))

func _shell() -> void:    # an artillery shell, 1 m, nose along +z
	var prof := [Vector2(0.0, -0.5), Vector2(0.19, -0.5), Vector2(0.21, -0.38), Vector2(0.21, -0.3), Vector2(0.21, 0.1), Vector2(0.16, 0.3), Vector2(0.08, 0.44), Vector2(0.0, 0.5)]
	lathe(prof, [Color(0.4, 0.26, 0.14), Color(0.95, 0.72, 0.34), Color(0.7, 0.32, 0.16), Color(0.96, 0.74, 0.36), Color(0.85, 0.6, 0.28), Color(0.75, 0.78, 0.82), Color(0.9, 0.92, 0.95)], 9)
	turn(Basis(Vector3.RIGHT, PI * 0.5))

func _casing() -> void:   # a spent brass case, 1 m along +z
	lathe([Vector2(0.0, -0.5), Vector2(0.2, -0.5), Vector2(0.2, -0.42), Vector2(0.16, -0.42), Vector2(0.16, 0.5), Vector2(0.11, 0.5), Vector2(0.11, 0.2)],
		[Color(0.75, 0.5, 0.22), Color(0.98, 0.78, 0.4), Color(0.6, 0.4, 0.18), Color(1.0, 0.8, 0.42), Color(0.7, 0.48, 0.2), Color(0.2, 0.13, 0.08)], 7)
	turn(Basis(Vector3.RIGHT, PI * 0.5))

# ------------------------------------------------------------------ glass and bells

func _sliver() -> void:   # a broken triangle of stained glass, 1 m, leaded on its edges
	var p := [Vector3(-0.3, -0.35, 0), Vector3(0.34, -0.18, 0), Vector3(-0.02, 0.6, 0)]
	var m: Vector3 = (p[0] + p[1] + p[2]) / 3.0
	for k in 3:
		var a: Vector3 = p[k]
		var b: Vector3 = p[(k + 1) % 3]
		var ai := a.lerp(m, 0.2)
		var bi := b.lerp(m, 0.2)
		var s := 0.82 + 0.18 * k
		tri(ai, bi, m + Vector3(0, 0, 0.05), Color(s, s, s))
		quad(a, b, bi, ai, Color(1, 1, 1, 0.0))

func _lancet() -> void:   # a pointed window light, 1 m tall, 0.5 wide, its panes leaded
	var out := [Vector2(-0.25, 0), Vector2(0.25, 0), Vector2(0.25, 0.6), Vector2(0.16, 0.82), Vector2(0, 1.0), Vector2(-0.16, 0.82), Vector2(-0.25, 0.6)]
	var mid := Vector2(0, 0.48)
	var hues := [Color(1.0, 0.3, 0.52), Color(0.25, 0.5, 1.0), Color(1.0, 0.7, 0.2), Color(1.0, 0.36, 0.6), Color(0.3, 0.85, 0.82), Color(0.62, 0.4, 1.0), Color(1.0, 0.75, 0.3)]
	for k in out.size():
		var a: Vector2 = out[k]
		var b: Vector2 = out[(k + 1) % out.size()]
		var ai := a.lerp(mid, 0.13)
		var bi := b.lerp(mid, 0.13)
		quad(Vector3(a.x, a.y, 0), Vector3(b.x, b.y, 0), Vector3(bi.x, bi.y, 0), Vector3(ai.x, ai.y, 0), Color(1, 1, 1, 0.0))
		# each pane, a lead strip between it and the next
		var a2 := ai.lerp(bi, 0.06)
		var b2 := ai.lerp(bi, 0.94)
		var m2 := mid.lerp((a2 + b2) * 0.5, 0.1)
		tri(Vector3(a2.x, a2.y, 0), Vector3(b2.x, b2.y, 0), Vector3(m2.x, m2.y, 0.0), hues[k])
		var side := (ai - mid).orthogonal().normalized() * 0.012
		quad(Vector3(ai.x - side.x, ai.y - side.y, 0.004), Vector3(ai.x + side.x, ai.y + side.y, 0.004), Vector3(mid.x + side.x, mid.y + side.y, 0.004), Vector3(mid.x - side.x, mid.y - side.y, 0.004), Color(0.06, 0.04, 0.08))
	for k in 6:
		var a := TAU * k / 6.0
		var b := TAU * (k + 1) / 6.0
		tri(Vector3(mid.x, mid.y, 0.02), Vector3(mid.x + cos(a) * 0.1, mid.y + sin(a) * 0.1, 0.02), Vector3(mid.x + cos(b) * 0.1, mid.y + sin(b) * 0.1, 0.02), Color(1.0, 0.75, 0.3))

func _prism() -> void:    # a three-sided crystal standing on its point, 1 m
	var top := Vector3(0, 1.0, 0)
	var bot := Vector3(0, 0, 0)
	var cols := [Color(1, 0.75, 0.88), Color(1, 1, 1), Color(0.75, 0.85, 1.0)]
	for k in 3:
		var a := TAU * k / 3.0
		var b := TAU * (k + 1) / 3.0
		var p := Vector3(cos(a) * 0.26, 0.62, sin(a) * 0.26)
		var q := Vector3(cos(b) * 0.26, 0.62, sin(b) * 0.26)
		tri(p, top, q, cols[k].lightened(0.2))
		tri(p, bot, q, cols[k])
		for e: Array in [[p, top], [p, bot], [p, q]]:
			rod(e[0], e[1], 0.014, 0.014, Color(1, 1, 1, 0.0), Color(-1, 0, 0), 3)

func _bell() -> void:     # hung from the origin, mouth 1 m below
	lathe([Vector2(0.06, 0.02), Vector2(0.2, -0.08), Vector2(0.28, -0.22), Vector2(0.31, -0.5), Vector2(0.36, -0.72), Vector2(0.44, -0.86), Vector2(0.52, -0.98), Vector2(0.46, -1.0), Vector2(0.36, -0.84), Vector2(0.28, -0.5)],
		[Color(0.95, 0.76, 0.42), Color(0.85, 0.62, 0.3), Color(1.0, 0.82, 0.48), Color(0.82, 0.58, 0.28), Color(1.0, 0.84, 0.5), Color(0.9, 0.66, 0.34), Color(1.0, 0.9, 0.6), Color(0.45, 0.28, 0.14), Color(0.3, 0.18, 0.1)], 14)
	rod(Vector3(0, -0.3, 0), Vector3(0, -0.94, 0), 0.02, 0.03, Color(0.35, 0.24, 0.14), Color(-1, 0, 0), 4)
	ball(Vector3(0, -1.0, 0), Vector3(0.1, 0.12, 0.1), Color(0.5, 0.34, 0.18), 6, 4)
	box(Vector3(0, 0.06, 0), Vector3(0.1, 0.16, 0.22), Color(0.7, 0.5, 0.24))

func _note() -> void:     # a quaver standing 1 m tall in xy
	var head: Array = []
	for k in 8:
		var a := TAU * k / 8.0
		var p := Vector2(cos(a) * 0.24, sin(a) * 0.16).rotated(0.4)
		head.append(p + Vector2(-0.12, 0.14))
	plate(head, 0.07, Color(1.0, 0.93, 0.7), Color(0.9, 0.7, 0.35))
	box(Vector3(0.1, 0.58, 0), Vector3(0.06, 0.86, 0.1), Color(1.0, 0.9, 0.62))
	plate([Vector2(0.12, 1.0), Vector2(0.4, 0.7), Vector2(0.36, 0.44), Vector2(0.28, 0.66), Vector2(0.12, 0.78)], 0.05, Color(1.0, 0.93, 0.7), Color(0.9, 0.7, 0.35))

func _candle() -> void:   # 1 m with its flame
	lathe([Vector2(0.2, 0.0), Vector2(0.15, 0.06), Vector2(0.11, 0.1), Vector2(0.11, 0.62), Vector2(0.0, 0.66)], [Color(0.9, 0.66, 0.3), Color(0.8, 0.55, 0.25), Color(0.98, 0.94, 0.84), Color(1, 0.98, 0.9)], 7)
	var f := Color(1.0, 0.78, 0.3, 0.0)
	lathe([Vector2(0.0, 0.64), Vector2(0.075, 0.74), Vector2(0.05, 0.86), Vector2(0.0, 1.02)], [f, Color(1, 0.9, 0.55, 0.0), Color(1, 0.96, 0.75, 0.0)], 6)

func _drop() -> void:     # a falling drop, or a mote: a long diamond, 1 m
	for k in 4:
		var a := TAU * k / 4.0
		var b := TAU * (k + 1) / 4.0
		var p := Vector3(cos(a) * 0.13, 0.34, sin(a) * 0.13)
		var q := Vector3(cos(b) * 0.13, 0.34, sin(b) * 0.13)
		tri(p, Vector3(0, 1, 0), q, Color(1, 1, 1, 0.5))
		tri(p, Vector3.ZERO, q, Color(0.8, 0.8, 0.8, 0.5))

# ------------------------------------------------------------------ cards and bands (fx_spirit)

func _flame() -> void:    # an upright card, 1 x 1, standing on the ground
	quad(Vector3(-0.5, 0, 0), Vector3(0.5, 0, 0), Vector3(0.5, 1, 0), Vector3(-0.5, 1, 0), Color.WHITE)

func _puff() -> void:
	quad(Vector3(-0.5, -0.5, 0), Vector3(0.5, -0.5, 0), Vector3(0.5, 0.5, 0), Vector3(-0.5, 0.5, 0), Color.WHITE)

func _strip(n_seg: int, f: Callable, g: Callable, alpha := Callable()) -> void:
	for k in n_seg:
		var t0 := float(k) / n_seg
		var t1 := float(k + 1) / n_seg
		var a0 := Color(1, 1, 1, alpha.call(t0) if alpha.is_valid() else 1.0)
		var a1 := Color(1, 1, 1, alpha.call(t1) if alpha.is_valid() else 1.0)
		quad(f.call(t0), f.call(t1), g.call(t1), g.call(t0), a0, a1, [Vector2(t0, 0), Vector2(t1, 0), Vector2(t1, 1), Vector2(t0, 1)])

func _sweep() -> void:    # a full turn of blade, radius 1, lying flat and slightly dished
	_strip(56, func(t: float) -> Vector3: return Vector3(sin(t * TAU) * 0.58, 0.1, cos(t * TAU) * 0.58),
		func(t: float) -> Vector3: return Vector3(sin(t * TAU), 0.0, cos(t * TAU)))

func _slash() -> void:    # a 150 degree cut, standing in xy, radius 1
	_strip(22, func(t: float) -> Vector3:
			var a := lerpf(-1.3, 1.3, t)
			return Vector3(sin(a), cos(a), 0) * lerpf(0.98, 0.62, sin(t * PI)),
		func(t: float) -> Vector3:
			var a := lerpf(-1.3, 1.3, t)
			return Vector3(sin(a), cos(a), 0))

func _arcwall() -> void:  # an upright wall of sound: 70 degrees at radius 1, 1 tall, facing +z
	_strip(14, func(t: float) -> Vector3: return Vector3(sin((t - 0.5) * 1.22) * 0.94, 0.0, cos((t - 0.5) * 1.22) * 0.94),
		func(t: float) -> Vector3: return Vector3(sin((t - 0.5) * 1.22), 1.0, cos((t - 0.5) * 1.22)))

func _helix() -> void:    # a ribbon wound round +z, length 1, radius 1 at its widest
	_strip(40, func(t: float) -> Vector3: return Vector3(cos(t * 14.0) * (0.35 + 0.65 * t), sin(t * 14.0) * (0.35 + 0.65 * t), t),
		func(t: float) -> Vector3: return Vector3(cos(t * 14.0) * (0.35 + 0.65 * t), sin(t * 14.0) * (0.35 + 0.65 * t), t + 0.07),
		func(t: float) -> float: return sin(clampf(t, 0.0, 1.0) * PI))

func _whirl() -> void:    # a ribbon climbing round the y axis, 1 tall, radius 1 to 0.5
	_strip(40, func(t: float) -> Vector3: return Vector3(cos(t * 11.0), 0, sin(t * 11.0)) * (1.0 - 0.45 * t) + Vector3(0, t, 0),
		func(t: float) -> Vector3: return Vector3(cos(t * 11.0), 0, sin(t * 11.0)) * (1.04 - 0.45 * t) + Vector3(0, t + 0.2, 0),
		func(t: float) -> float: return sin(clampf(t, 0.0, 1.0) * PI))

func _column() -> void:   # an open pillar, radius 1 (wider at its foot), 1 tall
	_strip(20, func(t: float) -> Vector3: return Vector3(sin(t * TAU), 0, cos(t * TAU)) * 1.0,
		func(t: float) -> Vector3: return Vector3(sin(t * TAU) * 0.72, 1.0, cos(t * TAU) * 0.72))

func _beam() -> void:     # a flat band 1 m along +z, 1 m wide
	_strip(8, func(t: float) -> Vector3: return Vector3(-0.5, 0, t), func(t: float) -> Vector3: return Vector3(0.5, 0, t))

func _comet() -> void:    # a tail streaming back along -z from a blunt head: flame, wind or soul
	for q in 3:
		var a := PI * q / 3.0
		var d := Vector3(cos(a), sin(a), 0)
		for j in 4:   # drawn out thin, and gone by its end
			var t0 := j / 4.0
			var t1 := (j + 1) / 4.0
			var w0 := 0.5 * (1.0 - 0.8 * t0)
			var w1 := 0.5 * (1.0 - 0.8 * t1)
			quad(d * -w0 + Vector3(0, 0, -t0), d * -w1 + Vector3(0, 0, -t1), d * w1 + Vector3(0, 0, -t1), d * w0 + Vector3(0, 0, -t0),
				Color(1, 1, 1, 1.0 - t0 * t0), Color(1, 1, 1, 1.0 - t1 * t1), [Vector2(t0, 0), Vector2(t1, 0), Vector2(t1, 1), Vector2(t0, 1)])
