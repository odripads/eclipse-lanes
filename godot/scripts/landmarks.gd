class_name Landmarks
## Map landmarks from the shared 2D layout (src/terrain.rs through MapGen): the three river
## bridges, the six lane shrines and the fountain wards. Procedural meshes, built once.
##
## Bridges span the river along the sim's (1, -1) diagonal: half-length BRIDGE_HALF_LEN and
## half-width BRIDGE_HALF_W (sim units), deck at DECK m plus an arch of 0.15 m (timber) or
## 0.35 m (the stone mid bridge), exactly the walkable heights MapGen.height() returns.

const S := Defs.S
## Lane accents of the 2D shrines: top violet, mid gold, bottom jade.
const LANE_ACCENT: Array[Color] = [Color8(170, 133, 204), Color8(211, 177, 93), Color8(100, 183, 145)]

# ------------------------------------------------------------------ mesh helpers

## A convex hexahedron: corners 0-3 the bottom ring, 4-7 the top ring above them.
static func _hexa(st: SurfaceTool, c: Array, col: Color) -> void:
	var mid := Vector3.ZERO
	for p: Vector3 in c:
		mid += p
	mid /= 8.0
	var faces := [[0, 1, 2, 3], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]]
	for f: Array in faces:
		var a: Vector3 = c[f[0]]
		var b: Vector3 = c[f[1]]
		var cc: Vector3 = c[f[2]]
		var d: Vector3 = c[f[3]]
		var out := (a + b + cc + d) * 0.25 - mid
		var n := (b - a).cross(d - a).normalized()
		if n.dot(out) < 0.0:
			n = -n
		var k := col
		if n.y > 0.6:
			k = col.lightened(0.07)
		elif n.y < -0.6:
			k = col.darkened(0.45)
		Flora._tri(st, a, b, cc, n, n, n, k, k, k, out)
		Flora._tri(st, a, cc, d, n, n, n, k, k, k, out)

## An axis-aligned (in `basis`) box around `c` with half extents `h`.
static func _box(st: SurfaceTool, c: Vector3, h: Vector3, col: Color, basis := Basis.IDENTITY) -> void:
	var pts := []
	for sy in [-1.0, 1.0]:
		for q: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]:
			pts.append(c + basis * Vector3(q.x * h.x, sy * h.y, q.y * h.z))
	_hexa(st, pts, col)

## A square beam of half-thickness `r` from `a` to `b`.
static func _beam(st: SurfaceTool, a: Vector3, b: Vector3, r: float, col: Color) -> void:
	var d := (b - a).normalized()
	var up := Vector3.UP if absf(d.y) < 0.9 else Vector3.RIGHT
	var s1 := d.cross(up).normalized() * r
	var s2 := d.cross(s1).normalized() * r
	var pts := []
	for e: Vector3 in [a, b]:
		pts.append_array([e - s1 - s2, e + s1 - s2, e + s1 + s2, e - s1 + s2])
	_hexa(st, pts, col)

## A tapered prism (cylinder or cone with `sides` facets) from y0 to y1 around `c`.
static func _prism(st: SurfaceTool, c: Vector3, r0: float, r1: float, y0: float, y1: float, sides: int, col: Color, cap := true) -> void:
	for s in sides:
		var a0 := TAU * s / sides
		var a1 := TAU * (s + 1) / sides
		var p00 := c + Vector3(cos(a0) * r0, y0, sin(a0) * r0)
		var p01 := c + Vector3(cos(a1) * r0, y0, sin(a1) * r0)
		var p10 := c + Vector3(cos(a0) * r1, y1, sin(a0) * r1)
		var p11 := c + Vector3(cos(a1) * r1, y1, sin(a1) * r1)
		var out := Vector3(cos((a0 + a1) * 0.5), 0.0, sin((a0 + a1) * 0.5))
		var n := (out + Vector3(0, (r0 - r1) / maxf(y1 - y0, 0.01), 0)).normalized()
		var k := col.lerp(col.lightened(0.1), 0.5 + 0.5 * out.dot(Vector3(-0.5, 0, -0.8)))
		Flora._tri(st, p00, p10, p11, n, n, n, k, k, k, out)
		Flora._tri(st, p00, p11, p01, n, n, n, k, k, k, out)
		if cap and r1 > 0.0:
			var top := c + Vector3(0, y1, 0)
			Flora._tri(st, p10, top, p11, Vector3.UP, Vector3.UP, Vector3.UP, col.lightened(0.08), col.lightened(0.08), col.lightened(0.08), Vector3.UP)

## An octahedral crystal, `h` tall and `r` wide.
static func _crystal(st: SurfaceTool, c: Vector3, r: float, h: float, col: Color) -> void:
	var top := c + Vector3(0, h * 0.5, 0)
	var bot := c - Vector3(0, h * 0.5, 0)
	for s in 6:
		var a0 := TAU * s / 6.0
		var a1 := TAU * (s + 1) / 6.0
		var p0 := c + Vector3(cos(a0) * r, 0, sin(a0) * r)
		var p1 := c + Vector3(cos(a1) * r, 0, sin(a1) * r)
		var out := Vector3(cos((a0 + a1) * 0.5), 0, sin((a0 + a1) * 0.5))
		var nu := (p1 - p0).cross(top - p0).normalized()
		if nu.dot(out) < 0.0:
			nu = -nu
		var nd := (p1 - p0).cross(bot - p0).normalized()
		if nd.dot(out) < 0.0:
			nd = -nd
		Flora._tri(st, p0, top, p1, nu, nu, nu, col.lightened(0.25), col.lightened(0.5), col.lightened(0.25), out + Vector3.UP * 0.3)
		Flora._tri(st, p0, p1, bot, nd, nd, nd, col, col, col.darkened(0.3), out - Vector3.UP * 0.3)

static func _mesh(parts: Array) -> ArrayMesh:
	var mesh := ArrayMesh.new()
	for p: Array in parts:
		var st: SurfaceTool = p[0]
		st.index()
		st.commit(mesh)
		mesh.surface_set_material(mesh.get_surface_count() - 1, p[1])
	return mesh

static func _st() -> SurfaceTool:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	return st

static func stone_material() -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.vertex_color_use_as_albedo = true
	m.albedo_texture = load("res://assets/textures/rocky_albedo.jpg")
	m.normal_enabled = true
	m.normal_texture = load("res://assets/textures/rocky_normal.jpg")
	m.normal_scale = 0.6
	m.uv1_triplanar = true
	m.uv1_scale = Vector3(0.9, 0.9, 0.9)
	m.albedo_color = Color(1.25, 1.22, 1.15)
	m.roughness = 0.9
	return m

static func wood_material() -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.vertex_color_use_as_albedo = true
	m.roughness = 0.85
	return m

static func glow_material(c: Color, energy := 2.5) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = c
	m.emission_enabled = true
	m.emission = c
	m.emission_energy_multiplier = energy
	m.roughness = 0.2
	return m

# ------------------------------------------------------------------ bridges

## Bridge `index` (0 top, 1 mid stone, 2 bottom) centred on sim point `c`.
static func bridge(c: Vector2, index: int, dims: PackedFloat32Array) -> Node3D:
	var stone_bridge := index == 1
	var L := dims[0] * S
	var W := dims[1] * S
	var deck0 := dims[2]
	var arch := dims[4] if stone_bridge else dims[3]
	var deck := func(t: float) -> float:
		var k := clampf(t / L, -1.0, 1.0)
		return deck0 + arch * (1.0 - k * k)
	var stone := _st()
	var wood := _st()
	var glow := _st()
	var lantern := Color(1.0, 0.78, 0.42)
	# abutments: stone blocks sunk into both banks
	for e in [-1.0, 1.0]:
		var t0: float = e * (L - 0.15)
		var t1: float = e * (L + 0.55)
		var y0 := -1.0
		var y1 := deck0 - 0.03
		var w := W + 0.28
		var pts := [Vector3(t0, y0, -w), Vector3(t1, y0, -w), Vector3(t1, y0, w), Vector3(t0, y0, w),
			Vector3(t0, y1, -w), Vector3(t1, y1 - 0.08, -w), Vector3(t1, y1 - 0.08, w), Vector3(t0, y1, w)]
		_hexa(stone, pts, Color8(112, 110, 92))
	if stone_bridge:
		# arched body: from the arch curve (or the piers) up under the slabs
		var m := 18
		var span := L * 0.78
		for i in m:
			var ta := lerpf(-L, L, float(i) / m)
			var tb := lerpf(-L, L, float(i + 1) / m)
			var bot := func(t: float) -> float:
				if absf(t) >= span:
					return -1.0
				var k := t / span
				return lerpf(-1.0, -0.02, sqrt(1.0 - k * k))
			var w := W + 0.06
			var da: float = deck.call(ta) - 0.28
			var db: float = deck.call(tb) - 0.28
			var ba: float = bot.call(ta)
			var bb: float = bot.call(tb)
			var col := Color8(86, 90, 78).lerp(Color8(120, 116, 94), Flora._hash(i, 61))
			_hexa(stone, [Vector3(ta, ba, -w), Vector3(tb, bb, -w), Vector3(tb, bb, w), Vector3(ta, ba, w),
				Vector3(ta, da, -w), Vector3(tb, db, -w), Vector3(tb, db, w), Vector3(ta, da, w)], col)
		# deck slabs with hairline joints
		var n := 12
		for i in n:
			var ta := lerpf(-L - 0.2, L + 0.2, float(i) / n) + 0.012
			var tb := lerpf(-L - 0.2, L + 0.2, float(i + 1) / n) - 0.012
			var col := Color8(124, 123, 101).lerp(Color8(170, 160, 124), Flora._hash(i, 71))
			var da: float = deck.call(ta)
			var db: float = deck.call(tb)
			_hexa(stone, [Vector3(ta, da - 0.3, -W), Vector3(tb, db - 0.3, -W), Vector3(tb, db - 0.3, W), Vector3(ta, da - 0.3, W),
				Vector3(ta, da, -W), Vector3(tb, db, -W), Vector3(tb, db, W), Vector3(ta, da, W)], col)
		# parapets with cap stones
		for side in [-1.0, 1.0]:
			var z0: float = side * W
			var z1: float = side * (W + 0.17)
			var k := 10
			for i in k:
				var ta := lerpf(-L, L, float(i) / k)
				var tb := lerpf(-L, L, float(i + 1) / k)
				var da: float = deck.call(ta)
				var db: float = deck.call(tb)
				var col := Color8(104, 104, 88).lerp(Color8(140, 134, 108), Flora._hash(i + int(side) * 7, 81))
				_hexa(stone, [Vector3(ta, da - 0.25, z0), Vector3(tb, db - 0.25, z0), Vector3(tb, db - 0.25, z1), Vector3(ta, da - 0.25, z1),
					Vector3(ta, da + 0.4, z0), Vector3(tb, db + 0.4, z0), Vector3(tb, db + 0.4, z1), Vector3(ta, da + 0.4, z1)], col)
				var zc0: float = side * (W - 0.03)
				var zc1: float = side * (W + 0.2)
				_hexa(stone, [Vector3(ta, da + 0.4, zc0), Vector3(tb, db + 0.4, zc0), Vector3(tb, db + 0.4, zc1), Vector3(ta, da + 0.4, zc1),
					Vector3(ta, da + 0.47, zc0), Vector3(tb, db + 0.47, zc0), Vector3(tb, db + 0.47, zc1), Vector3(ta, da + 0.47, zc1)], Color8(160, 152, 120))
			# end pillars with lanterns
			for e in [-1.0, 1.0]:
				var p := Vector3(e * (L + 0.05), deck0, side * (W + 0.085))
				_box(stone, p + Vector3(0, 0.5, 0), Vector3(0.17, 0.6, 0.17), Color8(118, 114, 94))
				_box(stone, p + Vector3(0, 1.14, 0), Vector3(0.21, 0.05, 0.21), Color8(166, 156, 122))
				_box(glow, p + Vector3(0, 1.3, 0), Vector3(0.08, 0.11, 0.08), lantern)
				_prism(stone, p, 0.2, 0.0, 1.41, 1.6, 4, Color8(96, 92, 78), false)
	else:
		# trestles: post pairs down into the river bed, braced
		var dark := Color8(66, 50, 33)
		for tc in [-0.55 * L, 0.0, 0.55 * L]:
			var top: float = deck.call(tc) - 0.1
			for side in [-1.0, 1.0]:
				_beam(wood, Vector3(tc, -1.1, side * (W - 0.12)), Vector3(tc, top, side * (W - 0.12)), 0.08, dark)
			_beam(wood, Vector3(tc, -0.9, -(W - 0.12)), Vector3(tc, top - 0.15, W - 0.12), 0.045, dark)
			_beam(wood, Vector3(tc, -0.9, W - 0.12), Vector3(tc, top - 0.15, -(W - 0.12)), 0.045, dark)
			_box(wood, Vector3(tc, top - 0.05, 0), Vector3(0.09, 0.06, W + 0.05), dark)
		# stringers under the planks
		for z in [-(W - 0.2), 0.0, W - 0.2]:
			var k := 8
			for i in k:
				var ta := lerpf(-L - 0.2, L + 0.2, float(i) / k)
				var tb := lerpf(-L - 0.2, L + 0.2, float(i + 1) / k)
				_beam(wood, Vector3(ta, deck.call(ta) - 0.14, z), Vector3(tb, deck.call(tb) - 0.14, z), 0.07, Color8(78, 58, 38))
		# planks across the deck
		var count := int((2.0 * L + 0.5) / 0.19)
		for i in count:
			var tc := lerpf(-L - 0.25, L + 0.25, (i + 0.5) / count)
			var col := Color8(91, 70, 46).lerp(Color8(146, 116, 74), Flora._hash(i, 91))
			var yaw := (Flora._hash(i, 93) - 0.5) * 0.06
			var y: float = deck.call(tc) - 0.035 + (Flora._hash(i, 95) - 0.5) * 0.02
			var half := W + 0.06 + (Flora._hash(i, 97) - 0.5) * 0.1
			_box(wood, Vector3(tc, y, 0), Vector3(0.082, 0.035, half), col, Basis(Vector3.UP, yaw))
		# railings: posts, top and middle rails
		var posts := 7
		for side in [-1.0, 1.0]:
			var z: float = side * (W + 0.03)
			var prev := Vector3.ZERO
			for i in posts:
				var t := lerpf(-L - 0.1, L + 0.1, float(i) / (posts - 1))
				var d: float = deck.call(t)
				_beam(wood, Vector3(t, d - 0.2, z), Vector3(t, d + 0.78, z), 0.055, Color8(84, 63, 41))
				var cur := Vector3(t, d + 0.72, z)
				if i > 0:
					_beam(wood, prev, cur, 0.04, Color8(122, 95, 60))
					_beam(wood, prev - Vector3(0, 0.34, 0), cur - Vector3(0, 0.34, 0), 0.028, Color8(104, 80, 52))
				prev = cur
			# lantern posts at the ends
			for e in [-1.0, 1.0]:
				var p := Vector3(e * (L + 0.18), deck0, side * (W + 0.1))
				_beam(wood, p - Vector3(0, 0.3, 0), p + Vector3(0, 1.35, 0), 0.07, Color8(70, 52, 34))
				_beam(wood, p + Vector3(0, 1.28, 0), p + Vector3(0, 1.28, -side * 0.28), 0.03, Color8(70, 52, 34))
				_box(glow, p + Vector3(0, 1.12, -side * 0.28), Vector3(0.06, 0.09, 0.06), lantern)
	var parts := [[stone, stone_material()]]
	if not stone_bridge:
		parts.append([wood, wood_material()])
	parts.append([glow, glow_material(lantern, 3.0)])
	var mi := MeshInstance3D.new()
	mi.mesh = _mesh(parts)
	mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
	var root := Node3D.new()
	var along := Vector3(1, 0, -1).normalized()
	var side3 := Vector3(1, 0, 1).normalized()
	root.transform = Transform3D(Basis(along, Vector3.UP, side3), Vector3(c.x * S, 0.0, c.y * S))
	root.add_child(mi)
	return root

# ------------------------------------------------------------------ lane shrines

## The shrine of `lane` at ground height `y`; returns [root, floating piece] so the world
## can bob and spin the piece.
static func shrine(lane: int, node: int, y: float) -> Array:
	var accent := LANE_ACCENT[lane % 3]
	var stone := _st()
	var glow := _st()
	var seed := lane * 17 + node
	# two-tier dais with a ring of set stones
	_prism(stone, Vector3.ZERO, 1.75, 1.65, -0.4, 0.12, 20, Color8(78, 88, 76))
	_prism(stone, Vector3.ZERO, 1.42, 1.34, 0.1, 0.27, 20, Color8(132, 130, 104))
	for i in 12:
		var a := TAU * i / 12.0
		_box(stone, Vector3(cos(a) * 1.6, 0.16, sin(a) * 1.6), Vector3(0.1, 0.06, 0.1), Color8(158, 148, 112), Basis(Vector3.UP, a + PI / 4))
	var float_at := 1.55
	match lane % 3:
		0:
			# a gate of two banded pillars and a lintel; a violet crystal hangs between them
			for s in [-1.0, 1.0]:
				var x: float = s * 0.72
				_box(stone, Vector3(x, 1.42, 0), Vector3(0.22, 1.15, 0.22), Color8(98, 102, 92))
				for band in [0.75, 1.3, 1.85]:
					_box(glow, Vector3(x, band, -0.225), Vector3(0.05, 0.05, 0.012), accent)
					_box(glow, Vector3(x, band, 0.225), Vector3(0.05, 0.05, 0.012), accent)
				_box(stone, Vector3(x, 2.6, 0), Vector3(0.28, 0.06, 0.28), Color8(159, 148, 117))
			_box(stone, Vector3(0, 2.78, 0), Vector3(1.12, 0.14, 0.3), Color8(118, 116, 100))
			_prism(stone, Vector3(-0.78, 2.92, 0), 0.26, 0.0, 0.0, 0.32, 4, Color8(151, 142, 116), false)
			_prism(stone, Vector3(0.78, 2.92, 0), 0.26, 0.0, 0.0, 0.26, 4, Color8(96, 100, 92), false)
			float_at = 1.55
		1:
			# a ring of gold-studded posts and two horn spires around a floating orb
			for i in 8:
				var a := TAU * i / 8.0 + PI / 8
				var p := Vector3(cos(a) * 1.22, 0.27, sin(a) * 1.22)
				_prism(stone, p, 0.13, 0.08, 0.0, 0.5, 5, Color8(157, 145, 105))
				_box(glow, p + Vector3(0, 0.56, 0), Vector3(0.05, 0.05, 0.05), accent, Basis(Vector3.UP, a))
			for s in [-1.0, 1.0]:
				var prev := Vector3(s * 0.55, 0.27, 0)
				for k in 6:
					var t := float(k + 1) / 6.0
					var cur := Vector3(s * (0.55 + 0.42 * sin(t * 1.6)), 0.27 + t * 2.1, -0.15 * t)
					_beam(stone, prev, cur, 0.13 * (1.0 - t * 0.75), Color8(102, 94, 70).lerp(Color8(197, 169, 96), t))
					prev = cur
			float_at = 1.45
		_:
			# a circle of leaning standing stones with jade runes
			for i in 5:
				var a := TAU * i / 5.0 + 0.3
				var hgt := 1.25 + 0.65 * Flora._hash(seed, i)
				var p := Vector3(cos(a) * 1.18, 0.2, sin(a) * 1.18)
				var lean := Basis(Vector3(-sin(a), 0, cos(a)), -0.08 - 0.06 * Flora._hash(seed, i + 9)) * Basis(Vector3.UP, a)
				_box(stone, p + lean * Vector3(0, hgt * 0.5, 0), Vector3(0.18, hgt * 0.5, 0.28), Color8(92, 100, 90).lerp(Color8(130, 132, 112), Flora._hash(seed, i + 3)), lean)
				var rune := p + lean * Vector3(-0.185, hgt * 0.62, 0)
				_box(glow, rune, Vector3(0.012, 0.12, 0.05), accent, lean)
			float_at = 1.3
	var parts := [[stone, stone_material()], [glow, glow_material(accent, 2.2)]]
	var root := Node3D.new()
	root.position.y = y
	var mi := MeshInstance3D.new()
	mi.mesh = _mesh(parts)
	root.add_child(mi)
	# the floating piece: crystal (top), orb (mid), rune ring (bottom)
	var piece := Node3D.new()
	piece.position.y = float_at
	root.add_child(piece)
	var gst := _st()
	match lane % 3:
		0:
			_crystal(gst, Vector3.ZERO, 0.24, 0.78, accent)
		1:
			var orb := MeshInstance3D.new()
			var sm := SphereMesh.new()
			sm.radius = 0.26
			sm.height = 0.52
			sm.radial_segments = 16
			sm.rings = 8
			orb.mesh = sm
			orb.material_override = glow_material(accent, 3.2)
			piece.add_child(orb)
			_crystal(gst, Vector3.ZERO, 0.04, 0.9, accent.lightened(0.2))
		_:
			var ring := MeshInstance3D.new()
			var tm := TorusMesh.new()
			tm.inner_radius = 0.36
			tm.outer_radius = 0.44
			tm.rings = 24
			tm.ring_segments = 6
			ring.mesh = tm
			ring.rotation.x = PI * 0.5
			ring.material_override = glow_material(accent, 2.6)
			piece.add_child(ring)
			_crystal(gst, Vector3.ZERO, 0.14, 0.36, accent)
	var gm := MeshInstance3D.new()
	gm.mesh = _mesh([[gst, glow_material(accent, 3.0)]])
	gm.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	piece.add_child(gm)
	var light := OmniLight3D.new()
	light.light_color = accent
	light.light_energy = 1.6
	light.omni_range = 5.5
	light.position.y = float_at
	root.add_child(light)
	return [root, piece]

# ------------------------------------------------------------------ fountain ward

static var _ward_tex := {}

## One strip of a stall's canvas roof from `a` to `b`, each (z, y), `x0` to `x1` wide.
static func _slab(st: SurfaceTool, x0: float, x1: float, a: Vector2, b: Vector2, col: Color) -> void:
	var t := 0.05
	_hexa(st, [Vector3(x0, a.y, a.x), Vector3(x1, a.y, a.x), Vector3(x1, b.y, b.x), Vector3(x0, b.y, b.x),
		Vector3(x0, a.y + t, a.x), Vector3(x1, a.y + t, a.x), Vector3(x1, b.y + t, b.x), Vector3(x0, b.y + t, b.x)], col)

## A shop stall away from the bases (SimBridge.shop_sites): four posts, a counter with
## a few wares, a striped canvas roof (teal for a side shop, violet for a hidden one) and a
## glowing lantern. `afloat` (a site on the river) moors it on a raft: a plank deck
## at the water line on four barrel floats, with a mooring post. Built once per site
## when the world loads.
static func shop_stall(hidden: bool, afloat := false) -> Node3D:
	var awning := Color8(170, 120, 230) if hidden else Color8(80, 180, 160)
	var wood := Color8(110, 78, 52)
	var st := _st()
	var foot := 0.02 if afloat else -0.2
	for q: Vector2 in [Vector2(-1.3, -0.9), Vector2(1.3, -0.9), Vector2(1.3, 0.9), Vector2(-1.3, 0.9)]:
		_beam(st, Vector3(q.x, foot, q.y), Vector3(q.x, 2.46 if q.y < 0.0 else 2.4, q.y), 0.07, wood)
	if afloat:
		_box(st, Vector3(0, -0.04, 0.12), Vector3(1.7, 0.07, 1.3), wood.darkened(0.12))
		for q: Vector2 in [Vector2(-1.45, -1.0), Vector2(1.45, -1.0), Vector2(1.45, 1.22), Vector2(-1.45, 1.22)]:
			_prism(st, Vector3(q.x, 0, q.y), 0.26, 0.26, -0.42, -0.1, 10, Color8(84, 60, 42))
		_beam(st, Vector3(1.85, -0.6, 1.55), Vector3(1.85, 0.55, 1.55), 0.06, wood.darkened(0.2))
	_box(st, Vector3(0, 0.45, 0.9), Vector3(1.35, 0.6, 0.25), wood.lightened(0.1))
	_box(st, Vector3(0, 1.08, 0.9), Vector3(1.45, 0.04, 0.32), wood.darkened(0.2))
	_box(st, Vector3(-0.7, 1.27, 0.85), Vector3(0.18, 0.15, 0.15), Color8(200, 160, 90))
	_box(st, Vector3(-0.25, 1.22, 0.9), Vector3(0.12, 0.1, 0.12), Color8(150, 110, 70))
	_crystal(st, Vector3(0.6, 1.34, 0.85), 0.12, 0.4, awning.lightened(0.3))
	# a ridged canvas roof in seven stripes, each with a hanging flap at the front. Vertex
	# colours are linear here, so the dyes are far darker than they look on the map
	var cloth := _st()
	var dye := Color(0.13, 0.045, 0.24) if hidden else Color(0.02, 0.17, 0.15)
	var linen := Color(0.42, 0.32, 0.19)
	for i in 7:
		var x0 := -1.6 + i * 3.2 / 7.0
		var x1 := x0 + 3.2 / 7.0
		var c := dye if i % 2 == 0 else linen
		_slab(cloth, x0, x1, Vector2(-1.3, 2.36), Vector2(0.05, 2.9), c)
		_slab(cloth, x0, x1, Vector2(0.05, 2.9), Vector2(1.42, 2.16), c)
		_box(cloth, Vector3((x0 + x1) * 0.5, 2.06 if i % 2 == 0 else 2.1, 1.42), Vector3(1.5 / 7.0, 0.14 if i % 2 == 0 else 0.1, 0.02), c.darkened(0.12))
	_beam(st, Vector3(-1.72, 2.95, 0.05), Vector3(1.72, 2.95, 0.05), 0.06, wood.darkened(0.15))
	var mesh := MeshInstance3D.new()
	mesh.mesh = _mesh([[st, wood_material()], [cloth, wood_material()]])
	var node := Node3D.new()
	node.name = "HiddenShop" if hidden else "SideShop"
	node.add_child(mesh)
	var lamp := MeshInstance3D.new()
	var bulb := SphereMesh.new()
	bulb.radius = 0.14
	bulb.height = 0.28
	bulb.radial_segments = 10
	bulb.rings = 5
	lamp.mesh = bulb
	lamp.material_override = glow_material(Color(1.0, 0.85, 0.5) if not hidden else Color(0.85, 0.7, 1.0), 2.2)
	lamp.position = Vector3(1.25, 1.78, 1.08)
	node.add_child(lamp)
	return node

## Decal textures of the fountain burn ring (albedo, and emission black where transparent):
## a bright rim, a dashed inner line and rune ticks. `cut` (centre and radius as fractions
## of the ring's radius) clears a disc: the core's plinth, which the ring passes behind.
static func ward_textures(cut := Vector3.ZERO) -> Array:
	if _ward_tex.has(cut):
		return _ward_tex[cut]
	var n := 384
	var img := Image.create(n, n, true, Image.FORMAT_RGBA8)
	var glow := Image.create(n, n, true, Image.FORMAT_RGBA8)
	for y in n:
		for x in n:
			var d := Vector2(x + 0.5 - n * 0.5, y + 0.5 - n * 0.5) / (n * 0.5)
			var r := d.length()
			var ang := atan2(d.y, d.x)
			var a := smoothstep(0.955, 0.968, r) * (1.0 - smoothstep(0.982, 0.995, r))
			var dash := float(fmod(ang / TAU * 72.0 + 100.0, 1.0) < 0.55)
			a = maxf(a, smoothstep(0.918, 0.926, r) * (1.0 - smoothstep(0.934, 0.942, r)) * dash * 0.75)
			# a rune diamond every 15 degrees, between the lines
			var seg := fmod(ang / TAU * 24.0 + 100.0, 1.0) - 0.5
			var dd := absf(seg) * 2.6 + absf(r - 0.948) * 60.0
			a = maxf(a, (1.0 - smoothstep(0.55, 0.7, dd)) * 0.9)
			# a faint wash inside the rim
			a = maxf(a, smoothstep(0.7, 0.955, r) * float(r < 0.955) * 0.12)
			if cut.z > 0.0:
				a *= smoothstep(cut.z, cut.z + 0.06, d.distance_to(Vector2(cut.x, cut.y)))
			img.set_pixel(x, y, Color(1, 1, 1, a))
			glow.set_pixel(x, y, Color(a, a, a, a))
	img.generate_mipmaps()
	glow.generate_mipmaps()
	_ward_tex[cut] = [ImageTexture.create_from_image(img), ImageTexture.create_from_image(glow)]
	return _ward_tex[cut]

## The fountain's burn ring (radius in metres) as a glowing decal in the team colour. The
## ring is left out over the disc at `cut_at` (metres from the ring's centre, x and z)
## with radius `cut_r`, where the core stands.
static func ward(radius: float, color: Color, cut_at := Vector2.ZERO, cut_r := 0.0) -> Decal:
	var d := Decal.new()
	var tex := ward_textures(Vector3(cut_at.x / radius, cut_at.y / radius, cut_r / radius))
	d.texture_albedo = tex[0]
	d.texture_emission = tex[1]
	d.emission_energy = 1.2
	d.size = Vector3(radius * 2.0, 6.0, radius * 2.0)
	d.modulate = color
	d.cull_mask = World.DECAL_LAYER
	d.upper_fade = 0.15
	d.lower_fade = 0.15
	d.albedo_mix = 0.85
	return d
