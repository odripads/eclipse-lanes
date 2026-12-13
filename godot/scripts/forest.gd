class_name Forest
## Forged scenery for the battlefield's MultiMeshes: the forge's trees, bush, rocks and stump
## (assets/models), each turned once at start-up into a light mesh the forest can draw
## thousands of times, plus a lighter shadow proxy.
##
## A forged tree is ~6k triangles with a 2048² baked texture whose UV atlas has 500-1100
## charts, so it can't be decimated while it keeps its UVs (the seams lock the simplifier).
## At the default camera a tree is only ~65 px tall on the 0.75-scale render, about the
## detail of a few hundred vertex colours. So the bake welds the mesh by position, paints each
## corner with the texture's colour round it (area-weighted, AO and leaf paint included),
## and decimates the welded mesh to a budget. The result draws with the vertex-coloured
## foliage and rock shaders the rest of the battlefield uses.

## [mesh, shadow mesh] per baked name and budgets.
static var _cache := {}
## Time spent baking so far (start-up cost of the forged scenery).
static var bake_ms := 0

## Light mesh for forge model `name` with about `tris` triangles (vertex colours from its
## texture), and a shadow proxy of about `shadow_tris` (null for 0); empty if the model is
## missing. The budgets snap to the simplifier's chain (about 1/2, 1/4, ... of the model).
## Trees also get the canopy's extent as metadata on the mesh, for the canopy fade:
## "canopy_from" (local height where the crown starts) and "canopy_radius" (the farthest
## any crown vertex reaches from the trunk's axis).
static func bake(name: String, tris: int, shadow_tris: int) -> Array:
	var key := "%s/%d/%d" % [name, tris, shadow_tris]
	if _cache.has(key):
		return _cache[key]
	var out := []
	if Models.is_forge(name):
		var t0 := Time.get_ticks_msec()
		out = _bake(name, tris, shadow_tris)
		bake_ms += Time.get_ticks_msec() - t0
	_cache[key] = out
	return out

static func _bake(name: String, tris: int, shadow_tris: int) -> Array:
	var scene: PackedScene = load(Models.FORGE_DIR + name + ".glb")
	if scene == null:
		return []
	var n := scene.instantiate()
	var found: Array = n.find_children("*", "MeshInstance3D", true, false)
	var mesh: Mesh = (found[0] as MeshInstance3D).mesh if not found.is_empty() else null
	n.free()
	if mesh == null:
		return []
	var arr := mesh.surface_get_arrays(0)
	var v: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
	var nrm: PackedVector3Array = arr[Mesh.ARRAY_NORMAL]
	var uv: PackedVector2Array = arr[Mesh.ARRAY_TEX_UV]
	var idx: PackedInt32Array = arr[Mesh.ARRAY_INDEX]
	var img := _albedo(mesh)
	# weld by position (1 mm)
	var remap := PackedInt32Array()
	remap.resize(v.size())
	var slot := {}
	var wv := PackedVector3Array()
	var wn := PackedVector3Array()
	for i in v.size():
		var k := Vector3i((v[i] * 1000.0).round())
		var j: int = slot.get(k, -1)
		if j < 0:
			j = wv.size()
			slot[k] = j
			wv.append(v[i])
			wn.append(Vector3.ZERO)
		remap[i] = j
		wn[j] += nrm[i]
	# corner colours: the texture at each face's corners and centre, weighted by face area
	var acc := PackedVector4Array()
	acc.resize(wv.size())
	var widx := PackedInt32Array()
	for t in range(0, idx.size(), 3):
		var a := idx[t]
		var b := idx[t + 1]
		var c := idx[t + 2]
		var ra := remap[a]
		var rb := remap[b]
		var rc := remap[c]
		if ra == rb or rb == rc or ra == rc:
			continue
		widx.append_array([ra, rb, rc])
		if img == null:
			continue
		var area := (v[b] - v[a]).cross(v[c] - v[a]).length() + 1e-6
		var mid := _sample(img, (uv[a] + uv[b] + uv[c]) / 3.0)
		for corner: int in [a, b, c]:
			var col := _sample(img, uv[corner]).lerp(mid, 0.5)
			acc[remap[corner]] += Vector4(col.r, col.g, col.b, 1.0) * area
	# one smoothing pass: each corner takes half its neighbours' mean, so the colour keeps the
	# crown's shading and AO but not the speckle of single leaves (noise once decimated)
	var nsum := PackedVector4Array()
	nsum.resize(wv.size())
	for t in range(0, widx.size(), 3):
		for e in 3:
			var a := widx[t + e]
			var b := widx[t + (e + 1) % 3]
			var ca := acc[a]
			var cb := acc[b]
			if ca.w > 0.0 and cb.w > 0.0:
				nsum[a] += Vector4(cb.x / cb.w, cb.y / cb.w, cb.z / cb.w, 1.0)
				nsum[b] += Vector4(ca.x / ca.w, ca.y / ca.w, ca.z / ca.w, 1.0)
	for j in wv.size():
		var own := acc[j]
		var ring := nsum[j]
		if own.w > 0.0 and ring.w > 0.0:
			acc[j] = (own / own.w + ring / ring.w) * 0.5
	var wc := PackedColorArray()
	wc.resize(wv.size())
	for j in wv.size():
		var s := acc[j]
		# the texture is sRGB; the shaders take vertex colours as linear albedo
		wc[j] = Color(s.x / s.w, s.y / s.w, s.z / s.w, 1.0).srgb_to_linear() if s.w > 0.0 else Color(0.2, 0.2, 0.2, 1.0)
		wn[j] = wn[j].normalized()
	# the crown: whatever stands clear of the trunk above the roots (a bush is all crown)
	var tree := name.begins_with("tree")
	var from := INF
	var reach := 0.0
	if tree:
		for p in wv:
			if p.y > 0.9 and Vector2(p.x, p.z).length() > 0.42:
				from = minf(from, p.y)
		for p in wv:
			if p.y >= from:
				reach = maxf(reach, Vector2(p.x, p.z).length())
	elif name == "bush":
		from = 0.0
	if from < INF:
		_round_crown(wv, wn, wc, from)
	var body := _decimated(wv, wn, wc, widx, tris)
	var shadow := _decimated(wv, wn, wc, widx, shadow_tris) if shadow_tris > 0 else null
	if tree:
		body.set_meta("canopy_from", from)
		body.set_meta("canopy_radius", reach)
	return [body, shadow]

## Foliage normals: a crown's leaves face every way, so once decimated each kept corner's
## own normal is noise (a mottled, mostly shaded crown). Corners above `from` lean their
## normal out from the crown's ellipsoid instead, so the crown lights as one painted mass
## (sunlit top, shaded underside), and take a little of the faceted look (COLOR.a below 1:
## the foliage shader mixes in each face's own normal).
static func _round_crown(v: PackedVector3Array, n: PackedVector3Array, c: PackedColorArray, from: float) -> void:
	var lo := Vector3(INF, INF, INF)
	var hi := -lo
	for p in v:
		if p.y >= from:
			lo = lo.min(p)
			hi = hi.max(p)
	if lo.x == INF:
		return
	var mid := (lo + hi) * 0.5
	var half := ((hi - lo) * 0.5).max(Vector3(0.05, 0.05, 0.05))
	mid.y -= half.y * 0.25  # light the crown as a dome: its normals tip up
	for j in v.size():
		var p := v[j]
		var w := smoothstep(from - 0.3, from + 0.3, p.y)
		if w <= 0.0:
			continue
		var out := ((p - mid) / (half * half)).normalized()
		n[j] = n[j].lerp(out, 0.7 * w).normalized()
		c[j].a = lerpf(1.0, 0.5, w)

## The model's albedo texture as a small RGB image (each texel the mean of a block of the
## original), or null when there is none (headless runs keep the geometry and go grey).
static func _albedo(mesh: Mesh) -> Image:
	var m := mesh.surface_get_material(0) as StandardMaterial3D
	if m == null or m.albedo_texture == null:
		return null
	var img := m.albedo_texture.get_image()
	if img == null or img.is_empty():
		return null
	if img.is_compressed():
		img.decompress()
	img.clear_mipmaps()
	img.convert(Image.FORMAT_RGB8)
	img.resize(256, 256, Image.INTERPOLATE_TRILINEAR)
	return img

static func _sample(img: Image, p: Vector2) -> Color:
	var s := img.get_size()
	return img.get_pixel(clampi(int(p.x * s.x), 0, s.x - 1), clampi(int(p.y * s.y), 0, s.y - 1))

## The welded mesh decimated to about `tris` triangles, compacted to the vertices it keeps.
static func _decimated(v: PackedVector3Array, nrm: PackedVector3Array, col: PackedColorArray,
		idx: PackedInt32Array, tris: int) -> ArrayMesh:
	var im := ImporterMesh.new()
	var src := []
	src.resize(Mesh.ARRAY_MAX)
	src[Mesh.ARRAY_VERTEX] = v
	src[Mesh.ARRAY_NORMAL] = nrm
	src[Mesh.ARRAY_COLOR] = col
	src[Mesh.ARRAY_INDEX] = idx
	im.add_surface(Mesh.PRIMITIVE_TRIANGLES, src)
	im.generate_lods(180.0, 180.0, [])
	var arr := im.get_surface_arrays(0)
	var best: PackedInt32Array = arr[Mesh.ARRAY_INDEX]
	for k in im.get_surface_lod_count(0):
		var lod := im.get_surface_lod_indices(0, k)
		if absi(lod.size() / 3 - tris) < absi(best.size() / 3 - tris):
			best = lod
	return _compact(arr, best)

static func _compact(arr: Array, idx: PackedInt32Array) -> ArrayMesh:
	var v: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
	var nrm: PackedVector3Array = arr[Mesh.ARRAY_NORMAL]
	var col: PackedColorArray = arr[Mesh.ARRAY_COLOR]
	var keep := PackedInt32Array()
	keep.resize(v.size())
	keep.fill(-1)
	var ov := PackedVector3Array()
	var on := PackedVector3Array()
	var oc := PackedColorArray()
	var oi := PackedInt32Array()
	oi.resize(idx.size())
	for k in idx.size():
		var i := idx[k]
		if keep[i] < 0:
			keep[i] = ov.size()
			ov.append(v[i])
			on.append(nrm[i])
			oc.append(col[i])
		oi[k] = keep[i]
	var out := []
	out.resize(Mesh.ARRAY_MAX)
	out[Mesh.ARRAY_VERTEX] = ov
	out[Mesh.ARRAY_NORMAL] = on
	out[Mesh.ARRAY_COLOR] = oc
	out[Mesh.ARRAY_INDEX] = oi
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, out)
	return mesh
