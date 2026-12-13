class_name Flora
## Procedural scenery meshes in a chunky, hand-painted style: broadleaf trees, pines,
## poplars, boulders, grass tufts and flowers. Colours are baked into vertex colours
## (painted light from above, dark undersides); shaders add wind and texture.

## Trees whose canopy hides a unit fade to a see-through dither.
##
## Each unit is a vertical span (shins to chest) seen along the ray to the camera; each
## canopy is a vertical cylinder. A tree fades when the ray ribbon passes through its
## canopy, which, under the ~56° camera, catches canopies up to several metres south of
## the unit (toward the camera), not only the ones over it. Trees sit in a 2 m grid and
## each unit walks only the cells along its ray. The player's hero also fades every
## canopy close round it.
##
## The dither needs a `discard`, which costs every draw that carries it its early depth
## test, so trees draw with the opaque foliage material and only a MultiMesh chunk that
## holds a fading tree switches to the fading twin, and back once its trees are solid.
class CanopyFade:
	extends Node

	const CELL := 2.0
	const FADE_AMOUNT := 0.9
	## Air round a unit's body for the ray test; the player's hero gets more, and also
	## fades every canopy within this much of it.
	const MARGIN := 0.3
	const PLAYER_MARGIN := 0.8
	## Units are seen from their shins to their chest.
	const LOW := 0.3

	var world: World
	## Per tree: canopy centre, footprint radius, half height; its chunk and instance.
	var cx := PackedFloat32Array()
	var cy := PackedFloat32Array()
	var cz := PackedFloat32Array()
	var cr := PackedFloat32Array()
	var ch := PackedFloat32Array()
	var chunk_of := PackedInt32Array()
	var inst := PackedInt32Array()
	## Grid of trees (compressed rows): cell k holds cell_ids[cell_start[k] .. cell_start[k + 1]).
	var gx0 := 0.0
	var gz0 := 0.0
	var gw := 0
	var gd := 0
	var cell_start := PackedInt32Array()
	var cell_ids := PackedInt32Array()
	## Largest canopy radius, and tallest canopy top above its tree's ground (metres).
	var max_r := 0.0
	var max_top := 0.0
	## [node, opaque material, fading material, trees fading in it]
	var chunks: Array = []
	var active := {}
	var next := {}
	var _fade_out := PackedInt32Array()
	var _battle: Node = null
	var warming := false
	var last_us := 0
	var max_us := 0

	## `fade_of` maps each tree material to its fading twin (foliage_fade.gdshader).
	func setup(w: World, trees: Array, fade_of: Dictionary) -> void:
		world = w
		process_priority = 10
		for node in trees:
			var mmi := node as MultiMeshInstance3D
			var chunk := chunks.size()
			chunks.append([mmi, mmi.material_override, fade_of.get(mmi.material_override, mmi.material_override), 0])
			var mm := mmi.multimesh
			var xforms: Array = mmi.get_meta("xforms")
			var box := mm.mesh.get_aabb()
			# a forged tree's mesh knows its crown (Forest.bake); a procedural canopy (with a
			# little trunk) spans the upper 80% of the tree
			var width: float = mm.mesh.get_meta("canopy_radius", maxf(box.size.x, box.size.z) * 0.5)
			var lo: float = mm.mesh.get_meta("canopy_from", box.position.y + box.size.y * 0.2)
			var hi := box.end.y
			for i in mm.instance_count:
				var xform: Transform3D = xforms[i]
				var sy := xform.basis.y.length()
				var radius := width * maxf(xform.basis.x.length(), xform.basis.z.length()) + 0.35
				cx.append(xform.origin.x)
				cy.append(xform.origin.y + (lo + hi) * 0.5 * sy)
				cz.append(xform.origin.z)
				cr.append(radius)
				ch.append((hi - lo) * 0.5 * sy)
				chunk_of.append(chunk)
				inst.append(i)
				max_r = maxf(max_r, radius)
				max_top = maxf(max_top, hi * sy)
		var n := cx.size()
		if n == 0:
			return
		var x1 := -INF
		var z1 := -INF
		gx0 = INF
		gz0 = INF
		for id in n:
			gx0 = minf(gx0, cx[id])
			gz0 = minf(gz0, cz[id])
			x1 = maxf(x1, cx[id])
			z1 = maxf(z1, cz[id])
		gw = int((x1 - gx0) / CELL) + 1
		gd = int((z1 - gz0) / CELL) + 1
		var counts := PackedInt32Array()
		counts.resize(gw * gd + 1)
		var cell := PackedInt32Array()
		cell.resize(n)
		for id in n:
			var k := int((cz[id] - gz0) / CELL) * gw + int((cx[id] - gx0) / CELL)
			cell[id] = k
			counts[k + 1] += 1
		for k in gw * gd:
			counts[k + 1] += counts[k]
		cell_start = counts.duplicate()
		cell_ids.resize(n)
		for id in n:
			cell_ids[counts[cell[id]]] = id
			counts[cell[id]] += 1

	## Every chunk on its fading material (true) or back to opaque (false): the match's
	## loading phase draws the fading twins once so their pipelines are ready before play.
	func warm(on: bool) -> void:
		for c: Array in chunks:
			(c[0] as MultiMeshInstance3D).material_override = c[2] if on or c[3] > 0 else c[1]

	## A tree started (+1) or stopped (-1) fading: swap its chunk's material when the
	## chunk's count of fading trees leaves or reaches zero.
	func _count(id: int, delta: int) -> void:
		var c: Array = chunks[chunk_of[id]]
		var was: int = c[3]
		c[3] = was + delta
		if was == 0 and delta > 0:
			(c[0] as MultiMeshInstance3D).material_override = c[2]
		elif c[3] == 0:
			(c[0] as MultiMeshInstance3D).material_override = c[1]

	func _clear() -> void:
		if warming:
			warming = false
			warm(false)
		for id in active:
			_put(id, 0.0)
			_count(id, -1)
		active.clear()

	func _put(id: int, amount: float) -> void:
		var mm := (chunks[chunk_of[id]][0] as MultiMeshInstance3D).multimesh
		var c := mm.get_instance_custom_data(inst[id])
		c.g = amount
		mm.set_instance_custom_data(inst[id], c)

	## Add to `out` (id -> true) every tree whose canopy hides the unit standing at `feet`,
	## seen from its shins up to `chest`, from the camera at `eye`. `player` widens the
	## margin and also takes every canopy close round the unit.
	func covering(feet: Vector3, chest: float, eye: Vector3, player: bool, out: Dictionary) -> void:
		if cell_ids.is_empty():
			return
		var margin := PLAYER_MARGIN if player else MARGIN
		var uy := feet.y + LOW
		var rise := chest - LOW            # height of the unit's span above its shins
		var dx := eye.x - feet.x
		var dy := eye.y - uy
		var dz := eye.z - feet.z
		var flat := dx * dx + dz * dz
		if dy <= 0.1 or flat < 0.0001:
			return
		# past this point along the ray even the shins' ray clears the tallest canopy
		var t_end := minf(1.0, (feet.y + max_top + 1.0 - uy) / dy)
		var ex := feet.x + dx * t_end
		var ez := feet.z + dz * t_end
		var pad := max_r + margin
		var ax := clampi(int((minf(feet.x, ex) - pad - gx0) / CELL), 0, gw - 1)
		var bx := clampi(int((maxf(feet.x, ex) + pad - gx0) / CELL), 0, gw - 1)
		var az := clampi(int((minf(feet.z, ez) - pad - gz0) / CELL), 0, gd - 1)
		var bz := clampi(int((maxf(feet.z, ez) + pad - gz0) / CELL), 0, gd - 1)
		for gz in range(az, bz + 1):
			var row := gz * gw
			for k in range(row + ax, row + bx + 1):
				for j in range(cell_start[k], cell_start[k + 1]):
					var id := cell_ids[j]
					var px := cx[id] - feet.x
					var pz := cz[id] - feet.z
					var r := cr[id] + margin
					if player and px * px + pz * pz < r * r:
						out[id] = true
						continue
					# stretch of the ray (in t) that is inside the canopy's footprint
					var tc := (px * dx + pz * dz) / flat
					var qx := px - dx * tc
					var qz := pz - dz * tc
					var off := r * r - qx * qx - qz * qz
					if off <= 0.0:
						continue
					var half := sqrt(off / flat)
					var t0 := maxf(tc - half, 0.0)
					var t1 := minf(tc + half, 1.0)
					if t0 > t1:
						continue
					# the ribbon (shins to chest) rises with t: it meets the canopy if its
					# lowest point there is under the canopy top and its highest above the bottom
					if uy + dy * t0 <= cy[id] + ch[id] and uy + dy * t1 + rise >= cy[id] - ch[id]:
						out[id] = true

	func _process(dt: float) -> void:
		var started := Time.get_ticks_usec()
		var mark := Perf.start()
		next.clear()
		if not is_instance_valid(_battle):
			_battle = get_tree().current_scene.get("battle") if get_tree().current_scene else null
		var battle = _battle
		if battle == null or battle.units == null or battle.rig == null:
			_clear()
			return
		# the match's loading phase draws everything once: draw the forest on its fading
		# materials then, so a canopy fade never compiles a pipeline mid-match
		var loading: bool = battle.get("loading") == true
		if loading != warming:
			warming = loading
			warm(loading)
		if loading:
			return
		var cam := battle.rig.cam as Camera3D
		var eye := cam.global_position
		var screen := get_viewport().get_visible_rect().grow(80.0)
		var views: Array = battle.units.by_index
		for view: UnitView in views:
			if not is_instance_valid(view) or not view.alive:
				continue
			var player: bool = view.is_player
			if not player and not view.is_visible_in_tree():
				continue
			var feet := (view as Node3D).global_position
			var chest := minf(view.height * 0.55, 1.6)
			var at := feet + Vector3.UP * chest
			if cam.is_position_behind(at) or not screen.has_point(cam.unproject_position(at)):
				continue
			covering(feet, chest, eye, player, next)
		for id in next:
			_write(id, move_toward(float(active.get(id, 0.0)), FADE_AMOUNT, dt * 7.0))
		_fade_out.clear()
		for id in active:
			if not next.has(id):
				_fade_out.append(id)
		for id in _fade_out:
			_write(id, move_toward(float(active[id]), 0.0, dt * 7.0))
		last_us = Time.get_ticks_usec() - started
		max_us = maxi(max_us, last_us)
		Perf.add_since("canopy", mark)

	func _write(id: int, amount: float) -> void:
		var was := float(active.get(id, 0.0))
		if is_equal_approx(was, amount):
			return
		_put(id, amount if amount > 0.001 else 0.0)
		if amount > 0.001:
			if not active.has(id):
				_count(id, 1)
			active[id] = amount
		elif active.has(id):
			active.erase(id)
			_count(id, -1)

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

## Lumpy canopy puffs. Normals bend toward `center` for soft, blobby painted shading.
## Faces share their corners (the normal and colour at a corner depend on its position
## only): COLOR.a = 0 marks them, and the foliage shader adds back a quarter of each face's
## own normal for the faceted painted look, so a puff costs a third of the vertices.
## Faces lying wholly inside another puff of the same canopy are left out: nothing outside
## the canopy can see them, nor do they change its shadow. `specs` holds [at, r, seed] per puff.
## Harness ablation only: build canopies with their buried faces, to measure what leaving them out saves.
static var keep_buried := false

static func _puffs(st: SurfaceTool, ico: Array, specs: Array, center: Vector3, top: float, bottom: float,
		dark: Color, mid: Color, light: Color) -> void:
	var shells: Array = []
	for sp: Array in specs:
		shells.append(_shell(ico, sp[0], sp[1], sp[2]))
	for i in shells.size():
		var pts: Array[Vector3] = shells[i][2]
		for tri in ico[1]:
			var a: Vector3 = pts[tri[0]]
			var b: Vector3 = pts[tri[1]]
			var c: Vector3 = pts[tri[2]]
			if not keep_buried and _buried([a, b, c], shells, i):
				continue
			for p: Vector3 in [a, c, b]:
				var sph := (p - center).normalized()
				var hgt := clampf((p.y - bottom) / maxf(top - bottom, 0.01), 0.0, 1.0)
				var lit := clampf(0.55 * hgt + 0.45 * (sph.y * 0.5 + 0.5), 0.0, 1.0)
				var col := dark.lerp(mid, smoothstep(0.0, 0.55, lit)).lerp(light, smoothstep(0.55, 1.0, lit))
				col.a = 0.0
				_v(st, p, sph, col)

## A puff's shell: [at, r, corner positions, inner radius]. The inner radius (in the puff's
## unit-sphere space, scaled by r) is the nearest any face plane comes to the centre, so the
## ball inside it touches no face and lies wholly within the closed, star-shaped puff.
static func _shell(ico: Array, at: Vector3, r: Vector3, seed: int) -> Array:
	var verts: Array = ico[0]
	var unit: Array[Vector3] = []
	var pts: Array[Vector3] = []
	for i in verts.size():
		var d: Vector3 = verts[i]
		var bump := 0.82 + 0.36 * _hash(i + seed * 131, seed)
		unit.append(d * bump)
		pts.append(at + Vector3(d.x * r.x, d.y * r.y, d.z * r.z) * bump)
	var inner := INF
	for tri in ico[1]:
		var a: Vector3 = unit[tri[0]]
		var n := (unit[tri[1]] - a).cross(unit[tri[2]] - a).normalized()
		inner = minf(inner, absf(n.dot(a)))
	return [at, r, pts, inner * 0.98]

## Whether a face (its corners) lies inside the inner ball of some shell other than `own`:
## the ball is convex, so holding all three corners means holding the whole face.
static func _buried(corners: Array, shells: Array, own: int) -> bool:
	for j in shells.size():
		if j == own:
			continue
		var at: Vector3 = shells[j][0]
		var r: Vector3 = shells[j][1]
		var inner: float = shells[j][3]
		var inside := true
		for p: Vector3 in corners:
			if ((p - at) / r).length() >= inner:
				inside = false
				break
		if inside:
			return true
	return false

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
	var specs := [[center + Vector3(0, 0.35, 0), Vector3(1.25, 1.05, 1.25), seed]]
	for k in n:
		var a := TAU * k / n + _hash(seed, k + 10) * 0.6
		var rr := 1.05 + 0.25 * _hash(seed, k + 20)
		var y := -0.25 + 0.75 * _hash(seed, k + 30)
		var at := center + Vector3(cos(a) * rr, y, sin(a) * rr)
		var s := 0.8 + 0.3 * _hash(seed, k + 40)
		specs.append([at, Vector3(s, s * 0.85, s), seed + k + 1])
	_puffs(st, ico, specs, center, 5.3, 2.3, dark, mid, light)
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
	_puffs(st, ico, [[Vector3(0, 3.3, 0), Vector3(1.0, 1.1, 1.0), seed],
		[Vector3(0.15, 4.5, 0.05), Vector3(0.85, 1.2, 0.85), seed + 3],
		[Vector3(-0.1, 5.7, 0), Vector3(0.55, 0.9, 0.55), seed + 5]], center, 6.6, 2.2, dark, mid, light)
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
	var specs := [[Vector3(0, 0.42, 0), Vector3(0.55, 0.42, 0.55), seed]]
	for k in n:
		var a := TAU * k / n + _hash(seed, k + 10) * 0.8
		var rr := 0.32 + 0.18 * _hash(seed, k + 20)
		var s := 0.3 + 0.16 * _hash(seed, k + 40)
		specs.append([Vector3(cos(a) * rr, 0.22 + 0.15 * _hash(seed, k + 30), sin(a) * rr), Vector3(s, s * 0.8, s), seed + k + 1])
	_puffs(st, ico, specs, center, 0.95, -0.05, dark, mid, light)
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
