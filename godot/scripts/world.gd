class_name World
extends Node3D
## The battlefield: terrain, river, forests, scenery, bases, sky, sun and post-processing.
## Built once at start-up from MapGen (Rust) and reused by the menu and every match.

const S := Defs.S
## Visual layer that decals (rings, AoE indicators) project onto: terrain only.
const DECAL_LAYER := 2
const CHUNKS := 8
## Trees are authored about 6 m across; the battlefield reads best (lanes and units stay in
## view under the 57° camera, as in classic RTS maps) at under half of that.
const TREE_SCALE := 0.46
const LANE_TREE_CLEARANCE := 175.0
const CROSSING_TREE_CLEARANCE := 245.0
const NEAR_LANE_CANOPY := 0.84

var mg: MapGen
## The ground: TERRAIN_CHUNKS x TERRAIN_CHUNKS meshes under one node, all drawn with terrain_mat.
var terrain: Node3D
var terrain_chunks: Array[MeshInstance3D] = []
var terrain_mat: ShaderMaterial
var water: MeshInstance3D
## The river's materials: [balanced (alpha-blended, no screen copy), high (refracting)].
var water_mats: Array = []
var sun: DirectionalLight3D
var env: WorldEnvironment
var origin_m: float
var size_m: float
var _noise_tex: ImageTexture
## Top-down render of the playable map (made once by render_minimap).
var minimap: Texture2D
## Scenery MultiMesh chunks by kind (perf ablation and LOD tuning read these).
var tree_nodes: Array = []
var shrub_nodes: Array = []
var rock_nodes: Array = []
var grass_nodes: Array = []
var prop_nodes: Array = []
## Shadow-only proxies that cast for detailed meshes (forge pines).
var shadow_proxies: Array = []
var canopy_fade: Flora.CanopyFade
## Shrine pieces that float and turn: [node, base height, phase].
var _floaters: Array = []
## Decorative landmark OmniLights toggled off on Medium/Low presets.
var _decor_lights: Array[OmniLight3D] = []
var _clock := 0.0

func build() -> void:
	var t0 := Time.get_ticks_msec()
	mg = MapGen.new()
	# 640 cells a side: the playable square at 9.4 sim units a cell (cliff faces and ramps
	# keep their shape), the skirt beyond it coarse (MapGen's warped grid)
	mg.build(TERRAIN_RES, 1024)
	origin_m = MapGen.extent_origin() * S
	size_m = MapGen.extent_size() * S
	_noise_tex = _noise_texture(256, 0.02, 3, 1)
	_build_env()
	_build_terrain()
	_build_water()
	_build_trees()
	_build_rocks()
	_build_shrubs()
	_build_grass()
	_build_bases()
	_build_landmarks()
	print("WORLD %d ms (forged scenery baked in %d ms)" % [Time.get_ticks_msec() - t0, Forest.bake_ms])

## Render the battlefield straight down with an orthographic camera into a texture for the
## minimap (no fog, no units: call before any match spawns them).
func render_minimap(px := 600) -> void:
	if DisplayServer.get_name() == "headless":
		return
	var vp := SubViewport.new()
	vp.size = Vector2i(px, px)
	vp.msaa_3d = Viewport.MSAA_4X
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(vp)
	var cam := Camera3D.new()
	cam.projection = Camera3D.PROJECTION_ORTHOGONAL
	cam.size = Defs.SIZE * S
	cam.near = 1.0
	cam.far = 500.0
	var e := env.environment.duplicate() as Environment
	e.fog_enabled = false
	e.ssao_enabled = false
	e.ssil_enabled = false
	e.glow_enabled = false
	e.adjustment_saturation = 1.15
	e.tonemap_exposure = e.tonemap_exposure * 1.1
	cam.environment = e
	vp.add_child(cam)
	var c := Defs.SIZE * S * 0.5
	cam.global_transform = Transform3D(Basis.looking_at(Vector3.DOWN, Vector3(0, 0, -1)), Vector3(c, 200.0, c))
	cam.current = true
	for i in 3:
		await RenderingServer.frame_post_draw
	var img := vp.get_texture().get_image()
	if img:
		minimap = ImageTexture.create_from_image(img)
	vp.queue_free()

## Graphics presets. "balanced" holds 60 fps at 1080p on an M2 MacBook Air in fights with
## headroom to spare (3D at 80% resolution, upscaled by MetalFX on Metal or FSR elsewhere;
## the HUD stays native), so a busy frame does not miss vsync; "high" renders 3D at full
## resolution and adds MSAA, SSAO, sharper shadows and refracting water.
var quality := "balanced"

func set_quality(q: String) -> void:
	quality = q
	var high := q == "high"
	var vp := get_viewport()
	vp.msaa_3d = Viewport.MSAA_2X if high else Viewport.MSAA_DISABLED
	vp.screen_space_aa = Viewport.SCREEN_SPACE_AA_DISABLED if high else Viewport.SCREEN_SPACE_AA_FXAA
	var metal := RenderingServer.get_current_rendering_driver_name() == "metal"
	vp.scaling_3d_mode = Viewport.SCALING_3D_MODE_BILINEAR if high else (
		Viewport.SCALING_3D_MODE_METALFX_SPATIAL if metal else Viewport.SCALING_3D_MODE_FSR)
	vp.scaling_3d_scale = 1.0 if high else 0.75
	env.environment.ssao_enabled = high
	RenderingServer.directional_shadow_atlas_set_size(4096 if high else 2048, true)
	RenderingServer.directional_soft_shadow_filter_set_quality(
		RenderingServer.SHADOW_QUALITY_SOFT_MEDIUM if high else RenderingServer.SHADOW_QUALITY_SOFT_LOW)
	sun.directional_shadow_mode = DirectionalLight3D.SHADOW_ORTHOGONAL
	sun.directional_shadow_max_distance = 62.0 if high else 52.0
	sun.directional_shadow_fade_start = 0.9 if high else 0.92
	sun.directional_shadow_blend_splits = false
	var prop_shadow := GeometryInstance3D.SHADOW_CASTING_SETTING_ON if high else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	for n in prop_nodes:
		(n as GeometryInstance3D).cast_shadow = prop_shadow
	for l in _decor_lights:
		if is_instance_valid(l):
			l.visible = high
	# the soft glow looks the same upscaled linearly, for 0.2 ms less than bicubic
	RenderingServer.environment_glow_set_use_bicubic_upscale(high)
	# refracting water samples the screen, which costs a screen copy every frame
	water.material_override = water_mats[1] if high else water_mats[0]

## Ground height (m) under sim point (x, y).
func height(x: float, y: float) -> float:
	return mg.height(x, y)

## World position of sim point (x, y), `lift` metres above the ground.
func at(x: float, y: float, lift := 0.0) -> Vector3:
	return Vector3(x * S, mg.height(x, y) + lift, y * S)

## Terrain elevation bounds (metres) for front-to-back ground raycasting.
const RAY_H_MAX := 6.5
const RAY_H_PLAY := 2.8
const RAY_H_MIN := -1.5

## First intersection of a ray with the terrain (front-to-back search through the height
## band with binary refinement of the first crossing, so clicking a cliff lip hits the
## visible upper face rather than projecting through to a lower terrace behind it).
func ray_ground(from: Vector3, dir: Vector3) -> Vector3:
	if dir.y >= -1e-4:
		if absf(dir.y) < 1e-4:
			return from
		return from + dir * maxf((0.0 - from.y) / dir.y, 0.0)
	var t_rim := maxf(0.0, (RAY_H_MAX - from.y) / dir.y)
	var t_play := maxf(0.0, (RAY_H_PLAY - from.y) / dir.y)
	var t_lo := t_rim
	var p_rim := from + dir * t_rim
	var p_play := from + dir * t_play
	var lo_m := 220.0 * S
	var hi_m := (Defs.SIZE - 220.0) * S
	if p_rim.x > lo_m and p_rim.x < hi_m and p_rim.z > lo_m and p_rim.z < hi_m \
			and p_play.x > lo_m and p_play.x < hi_m and p_play.z > lo_m and p_play.z < hi_m:
		t_lo = t_play
	var t_hi := maxf(t_lo + 0.01, (RAY_H_MIN - from.y) / dir.y)
	var horiz := Vector2(dir.x, dir.z).length()
	var span := t_hi - t_lo
	var steps := clampi(ceili(span * maxf(horiz, 0.25) / 0.04), 32, 240)
	var dt := span / float(steps)
	var prev_t := t_lo
	var prev_p := from + dir * prev_t
	if prev_p.y <= mg.height(prev_p.x / S, prev_p.z / S):
		return prev_p
	for i in range(1, steps + 1):
		var cur_t := t_lo + dt * float(i)
		var cur_p := from + dir * cur_t
		if cur_p.y <= mg.height(cur_p.x / S, cur_p.z / S):
			var a := prev_t
			var b := cur_t
			for _j in 10:
				var mid := (a + b) * 0.5
				var mp := from + dir * mid
				if mp.y <= mg.height(mp.x / S, mp.z / S):
					b = mid
				else:
					a = mid
			return from + dir * ((a + b) * 0.5)
		prev_t = cur_t
	var fallback := from + dir * t_hi
	var fh := mg.height(fallback.x / S, fallback.z / S)
	return from + dir * maxf((fh - from.y) / dir.y, 0.0)

# ------------------------------------------------------------------ helpers

func _noise_texture(size: int, freq: float, octaves: int, seed: int, normal := false) -> ImageTexture:
	var n := FastNoiseLite.new()
	n.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	n.frequency = freq
	n.fractal_octaves = octaves
	n.seed = seed
	var img := n.get_seamless_image(size, size)
	if normal:
		img.convert(Image.FORMAT_RGBA8)
		img.bump_map_to_normal_map(6.0)
	img.generate_mipmaps()
	return ImageTexture.create_from_image(img)

func _tex(path: String) -> Texture2D:
	return load(path)

func _lane_params(mat: ShaderMaterial) -> void:
	mat.set_shader_parameter("lane_quiet", 1.0)

func _chunk_of(x: float, z: float) -> int:
	var cx := clampi(int((x - origin_m) / size_m * CHUNKS), 0, CHUNKS - 1)
	var cz := clampi(int((z - origin_m) / size_m * CHUNKS), 0, CHUNKS - 1)
	return cz * CHUNKS + cx

## Spread instances (x, y, z, scale, rot, variant per 6 floats) over a chunk grid of
## MultiMeshInstance3D nodes so cameras and shadow cascades cull most of them.
## `mat` overrides every mesh's material except the meshes listed in `own_material`, which
## keep their surface materials (forge models). Meshes with an entry in `shadow_proxy`
## cast no shadow themselves; the proxy mesh (light, similar silhouette) casts it instead.
func _multimesh(data: PackedFloat32Array, meshes: Array, mat: Material, shadows: bool,
		variant_of: Callable, xform_of: Callable, custom := false, vis_end := 0.0, own_material := [],
		shadow_proxy := {}, variant_materials := {}) -> Array:
	var buckets := {}
	var made: Array = []
	var n := data.size() / 6
	for i in n:
		var b := i * 6
		var v: int = variant_of.call(data[b + 5], i)
		var key := _chunk_of(data[b], data[b + 2]) * 16 + v
		if not buckets.has(key):
			buckets[key] = PackedInt32Array()
		buckets[key].append(i)
	for key in buckets:
		var ids: PackedInt32Array = buckets[key]
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.use_custom_data = custom
		mm.mesh = meshes[key % 16]
		mm.instance_count = ids.size()
		# kept on the node: the canopy fade and shadow proxies read them (a headless
		# renderer can't read instance transforms back)
		var xforms: Array[Transform3D] = []
		for k in ids.size():
			var b: int = ids[k] * 6
			var xf: Transform3D = xform_of.call(data, b)
			xforms.append(xf)
			mm.set_instance_transform(k, xf)
			if custom:
				var lane_d := MapGen.lane_distance(data[b] / S, data[b + 2] / S)
				var quiet := 1.0 - smoothstep(150.0, 360.0, lane_d)
				mm.set_instance_custom_data(k, Color(Flora._hash(ids[k], 77), 0, quiet, 0))
		var mmi := MultiMeshInstance3D.new()
		mmi.multimesh = mm
		mmi.set_meta("xforms", xforms)
		if not own_material.has(key % 16):
			mmi.material_override = variant_materials.get(key % 16, mat)

		mmi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if shadows else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		if vis_end > 0.0:
			mmi.visibility_range_end = vis_end
			mmi.visibility_range_end_margin = 6.0
			mmi.visibility_range_fade_mode = GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF
		add_child(mmi)
		if shadows and shadow_proxy.has(key % 16):
			mmi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			var proxy := MultiMeshInstance3D.new()
			var pm := MultiMesh.new()
			pm.transform_format = MultiMesh.TRANSFORM_3D
			pm.mesh = shadow_proxy[key % 16]
			pm.instance_count = mm.instance_count
			for k in mm.instance_count:
				pm.set_instance_transform(k, xforms[k])
			proxy.multimesh = pm
			proxy.material_override = mat
			proxy.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY
			add_child(proxy)
			shadow_proxies.append(proxy)
		made.append(mmi)
	return made

func _std_xform(d: PackedFloat32Array, b: int) -> Transform3D:
	var s := d[b + 3]
	var basis := Basis(Vector3.UP, d[b + 4]).scaled(Vector3(s, s, s))
	return Transform3D(basis, Vector3(d[b], d[b + 1], d[b + 2]))

# ------------------------------------------------------------------ environment

## Light: a low, warm key sun and a cool sky fill, so forms model in broad warm and cool
## masses (shadows read blue-grey, lit ground amber) instead of one flat, even green. The
## grade stays near neutral: the earthy ground and foliage are desaturated in their own
## materials, so team colours, faces and spell light keep their full saturation.
func _build_env() -> void:
	env = WorldEnvironment.new()
	var e := Environment.new()
	var sky := Sky.new()
	var psm := ProceduralSkyMaterial.new()
	psm.sky_top_color = Color(0.2, 0.34, 0.62)
	psm.sky_horizon_color = Color(0.6, 0.67, 0.78)
	psm.ground_horizon_color = Color(0.44, 0.45, 0.43)
	psm.ground_bottom_color = Color(0.14, 0.15, 0.14)
	psm.sun_angle_max = 20.0
	sky.sky_material = psm
	e.background_mode = Environment.BG_SKY
	e.sky = sky
	e.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	e.ambient_light_sky_contribution = 0.6
	e.ambient_light_color = Color(0.5, 0.56, 0.7)
	e.ambient_light_energy = 0.72
	e.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	e.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	e.tonemap_exposure = 1.0
	e.tonemap_white = 5.5
	e.ssao_enabled = true
	e.ssao_radius = 1.4
	e.ssao_intensity = 1.8
	e.ssao_power = 1.4
	e.ssao_detail = 0.6
	e.ssao_light_affect = 0.15
	e.glow_enabled = true
	e.glow_intensity = 0.55
	e.glow_strength = 0.9
	e.glow_bloom = 0.04
	e.glow_hdr_threshold = 1.15
	e.glow_blend_mode = Environment.GLOW_BLEND_MODE_SOFTLIGHT
	e.set_glow_level(0, 0.0)
	e.set_glow_level(1, 1.0)
	e.set_glow_level(2, 0.8)
	e.set_glow_level(3, 0.5)
	e.set_glow_level(4, 0.2)
	e.fog_enabled = true
	e.fog_mode = Environment.FOG_MODE_EXPONENTIAL
	e.fog_light_color = Color(0.66, 0.68, 0.74)
	e.fog_light_energy = 0.8
	e.fog_density = 0.0035
	e.fog_sky_affect = 0.0
	e.fog_aerial_perspective = 0.25
	e.adjustment_enabled = true
	e.adjustment_brightness = 1.02
	e.adjustment_contrast = 1.06
	e.adjustment_saturation = 1.0
	env.environment = e
	add_child(env)

	sun = DirectionalLight3D.new()
	sun.light_color = Color(1.0, 0.84, 0.64)
	sun.light_energy = 1.8
	sun.shadow_enabled = true
	sun.shadow_bias = 0.04
	sun.shadow_normal_bias = 1.2
	sun.shadow_blur = 1.8
	sun.directional_shadow_mode = DirectionalLight3D.SHADOW_ORTHOGONAL
	sun.directional_shadow_split_1 = 0.4
	sun.directional_shadow_max_distance = 52.0
	sun.directional_shadow_fade_start = 0.92
	sun.directional_shadow_blend_splits = false
	sun.light_angular_distance = 0.0  # PCSS is too costly on integrated GPUs; blur instead
	add_child(sun)
	# about 38 degrees above the horizon (was 51): longer shadows group into broad shade
	sun.basis = Basis.looking_at(Vector3(0.53, -0.62, 0.58).normalized(), Vector3.UP)

# ------------------------------------------------------------------ terrain & water

## The ground grid is cut into this many pieces a side (the same vertices and triangles as
## one mesh, borders shared) so the camera and each shadow cascade draw only what they reach:
## one mesh meant all 205k triangles three times a frame.
const TERRAIN_CHUNKS := 8
## Terrain grid cells a side (MapGen.build); a multiple of TERRAIN_CHUNKS.
const TERRAIN_RES := 640

func _build_terrain() -> void:
	var verts := mg.vertices()
	var nrms := mg.normals()
	var uvs := mg.uvs()
	var side := int(round(sqrt(float(verts.size()))))  # vertices per grid row
	var cells := side - 1
	terrain = Node3D.new()
	terrain.name = "Terrain"
	add_child(terrain)
	# full-resolution chunks of one size share one index buffer
	var index_cache := {}
	var stats: Array[Dictionary] = []
	stats.resize(TERRAIN_CHUNKS * TERRAIN_CHUNKS)
	for cj in TERRAIN_CHUNKS:
		var j0 := cj * cells / TERRAIN_CHUNKS
		var j1 := (cj + 1) * cells / TERRAIN_CHUNKS
		for ci in TERRAIN_CHUNKS:
			var i0 := ci * cells / TERRAIN_CHUNKS
			var i1 := (ci + 1) * cells / TERRAIN_CHUNKS
			stats[cj * TERRAIN_CHUNKS + ci] = _terrain_chunk_stats(verts, nrms, side, i0, i1, j0, j1)
	var meshes: Array[ArrayMesh] = []
	var steep_flags: Array[bool] = []
	for cj in TERRAIN_CHUNKS:
		var j0 := cj * cells / TERRAIN_CHUNKS
		var j1 := (cj + 1) * cells / TERRAIN_CHUNKS
		for ci in TERRAIN_CHUNKS:
			var i0 := ci * cells / TERRAIN_CHUNKS
			var i1 := (ci + 1) * cells / TERRAIN_CHUNKS
			var st: Dictionary = stats[cj * TERRAIN_CHUNKS + ci]
			var coarse: bool = st["coarse"]
			var sn: bool = coarse and cj > 0 and not bool(stats[(cj - 1) * TERRAIN_CHUNKS + ci]["coarse"])
			var ss: bool = coarse and cj + 1 < TERRAIN_CHUNKS and not bool(stats[(cj + 1) * TERRAIN_CHUNKS + ci]["coarse"])
			var sw: bool = coarse and ci > 0 and not bool(stats[cj * TERRAIN_CHUNKS + (ci - 1)]["coarse"])
			var se: bool = coarse and ci + 1 < TERRAIN_CHUNKS and not bool(stats[cj * TERRAIN_CHUNKS + (ci + 1)]["coarse"])
			meshes.append(_build_terrain_chunk(verts, nrms, uvs, side, i0, i1, j0, j1, coarse, sn, ss, sw, se, index_cache))
			steep_flags.append(bool(st["steep"]))
	var n := mg.splat_size()
	var splat := ImageTexture.create_from_image(Image.create_from_data(n, n, false, Image.FORMAT_RGBA8, mg.splat_bytes()))
	var aux := ImageTexture.create_from_image(Image.create_from_data(n, n, false, Image.FORMAT_RGBA8, mg.aux_bytes()))
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/terrain.gdshader")
	mat.set_shader_parameter("splat", splat)
	mat.set_shader_parameter("aux", aux)
	mat.set_shader_parameter("macro_noise", _noise_tex)
	for k: String in ["grass", "dirt", "cliff", "plaza", "pebble"]:
		var file := "pebbles" if k == "pebble" else k
		mat.set_shader_parameter(k + "_tex", _tex("res://assets/textures/%s_albedo.jpg" % file))
		mat.set_shader_parameter(k + "_nrm", _tex("res://assets/textures/%s_normal.jpg" % file))
	mat.set_shader_parameter("water_level", MapGen.water_level())
	var cn := mg.cliff_size()
	mat.set_shader_parameter("cliff_map", ImageTexture.create_from_image(
		Image.create_from_data(cn, cn, false, Image.FORMAT_RGBA8, mg.cliff_bytes())))
	mat.set_shader_parameter("map_m", Defs.SIZE * S)
	var th := MapGen.tier_heights()
	mat.set_shader_parameter("tier_low", th[0])
	mat.set_shader_parameter("tier_high", th[2])
	terrain_mat = mat
	for k in meshes.size():
		var chunk := MeshInstance3D.new()
		chunk.mesh = meshes[k]
		chunk.material_override = mat
		chunk.layers = 1 | DECAL_LAYER
		chunk.set_meta("casts_shadow", steep_flags[k])
		chunk.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if steep_flags[k] else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		terrain.add_child(chunk)
		terrain_chunks.append(chunk)

## Per-chunk elevation and bounds summary from MapGen's arrays: keeps flat lanes and the
## outer rim light while sloped banks, hills and cliffs keep full density and cast shadows.
func _terrain_chunk_stats(verts: PackedVector3Array, nrms: PackedVector3Array, side: int,
		i0: int, i1: int, j0: int, j1: int) -> Dictionary:
	var min_x := INF
	var max_x := -INF
	var min_z := INF
	var max_z := -INF
	var min_y := INF
	var max_y := -INF
	var min_ny := 1.0
	for j in range(j0, j1 + 1):
		var row := j * side
		for i in range(i0, i1 + 1):
			var p := verts[row + i]
			min_x = minf(min_x, p.x)
			max_x = maxf(max_x, p.x)
			min_z = minf(min_z, p.z)
			max_z = maxf(max_z, p.z)
			min_y = minf(min_y, p.y)
			max_y = maxf(max_y, p.y)
			min_ny = minf(min_ny, nrms[row + i].y)
	var playable := Defs.SIZE * S
	var outside := max_x < -4.0 or min_x > playable + 4.0 or max_z < -4.0 or min_z > playable + 4.0
	var flat := (max_y - min_y) < 0.14 and min_ny > 0.992
	var steep := (max_y - min_y) >= 0.35 or min_ny <= 0.975
	return {"coarse": outside or flat, "steep": steep}

## Build one terrain chunk at full resolution, or at half resolution (step 2) with stitched
## border fans wherever a coarse chunk meets a full-resolution neighbour (no T-junctions).
func _build_terrain_chunk(verts: PackedVector3Array, nrms: PackedVector3Array, uvs: PackedVector2Array,
		side: int, i0: int, i1: int, j0: int, j1: int, coarse: bool,
		stitch_n: bool, stitch_s: bool, stitch_w: bool, stitch_e: bool, index_cache: Dictionary) -> ArrayMesh:
	var w := i1 - i0
	var h := j1 - j0
	var v := PackedVector3Array()
	var nn := PackedVector3Array()
	var uu := PackedVector2Array()
	var idx: PackedInt32Array
	if not coarse or (w & 1) != 0 or (h & 1) != 0:
		for j in range(j0, j1 + 1):
			var a := j * side + i0
			v.append_array(verts.slice(a, a + w + 1))
			nn.append_array(nrms.slice(a, a + w + 1))
			uu.append_array(uvs.slice(a, a + w + 1))
		var key := Vector2i(w, h)
		if not index_cache.has(key):
			index_cache[key] = _grid_indices(w, h)
		idx = index_cache[key]
	else:
		var stride := w + 1
		var slot := PackedInt32Array()
		slot.resize(stride * (h + 1))
		slot.fill(-1)
		idx = PackedInt32Array()
		var at_grid := func(li: int, lj: int) -> int:
			var key := lj * stride + li
			var id := slot[key]
			if id < 0:
				id = v.size()
				slot[key] = id
				var g := (j0 + lj) * side + (i0 + li)
				v.append(verts[g])
				nn.append(nrms[g])
				uu.append(uvs[g])
			return id
		for lj in range(0, h, 2):
			for li in range(0, w, 2):
				var a: int = at_grid.call(li, lj)
				var b: int = at_grid.call(li + 2, lj)
				var c: int = at_grid.call(li, lj + 2)
				var d: int = at_grid.call(li + 2, lj + 2)
				var sn := stitch_n and lj == 0
				var ss := stitch_s and lj + 2 == h
				var sw := stitch_w and li == 0
				var se := stitch_e and li + 2 == w
				if not (sn or ss or sw or se):
					idx.append_array([a, b, d, a, d, c])
				else:
					var m: int = at_grid.call(li + 1, lj + 1)
					if sn:
						var nm: int = at_grid.call(li + 1, lj)
						idx.append_array([m, a, nm, m, nm, b])
					else:
						idx.append_array([m, a, b])
					if se:
						var em: int = at_grid.call(li + 2, lj + 1)
						idx.append_array([m, b, em, m, em, d])
					else:
						idx.append_array([m, b, d])
					if ss:
						var sm: int = at_grid.call(li + 1, lj + 2)
						idx.append_array([m, d, sm, m, sm, c])
					else:
						idx.append_array([m, d, c])
					if sw:
						var wm: int = at_grid.call(li, lj + 1)
						idx.append_array([m, c, wm, m, wm, a])
					else:
						idx.append_array([m, c, a])
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = v
	arrays[Mesh.ARRAY_NORMAL] = nn
	arrays[Mesh.ARRAY_TEX_UV] = uu
	arrays[Mesh.ARRAY_INDEX] = idx
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh

## Draw every terrain chunk with `m` (terrain_mat is the shipped one).
func set_terrain_material(m: Material) -> void:
	for c in terrain_chunks:
		c.material_override = m

## Triangles of a w x h cell grid with (w + 1) vertices a row, split as MapGen splits them
## (a-b-d, a-d-c: clockwise front faces for Godot).
static func _grid_indices(w: int, h: int) -> PackedInt32Array:
	var idx := PackedInt32Array()
	idx.resize(w * h * 6)
	var k := 0
	for j in h:
		for i in w:
			var a := j * (w + 1) + i
			var c := a + w + 1
			idx[k] = a
			idx[k + 1] = a + 1
			idx[k + 2] = c + 1
			idx[k + 3] = a
			idx[k + 4] = c + 1
			idx[k + 5] = c
			k += 6
	return idx

func _build_water() -> void:
	var wl := MapGen.water_level()
	water = MeshInstance3D.new()
	water.mesh = _build_water_mesh(wl)
	water.position = Vector3(0.0, wl, 0.0)
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/water.gdshader")
	mat.set_shader_parameter("ripple_a", _noise_texture(256, 0.03, 3, 7, true))
	mat.set_shader_parameter("ripple_b", _noise_texture(256, 0.05, 2, 11, true))
	mat.set_shader_parameter("foam_noise", _noise_texture(256, 0.04, 3, 13))
	mat.set_shader_parameter("aux", terrain_mat.get_shader_parameter("aux"))
	mat.set_shader_parameter("aux_origin", Vector2(origin_m, origin_m))
	mat.set_shader_parameter("aux_size", size_m)
	var clear := mat.duplicate() as ShaderMaterial
	clear.shader = load("res://shaders/water_clear.gdshader")
	water_mats = [clear, mat]
	water.material_override = mat
	water.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(water)

## Build a river-corridor water mesh covering only coarse terrain cells whose ground dips
## near or below `water_level`, so off-river views frustum-cull water and skip overdraw.
func _build_water_mesh(wl: float) -> Mesh:
	var verts := mg.vertices()
	var side := int(round(sqrt(float(verts.size()))))
	var cells := side - 1
	var step := 4
	var gw := cells / step
	var stride := gw + 1
	var slot := PackedInt32Array()
	slot.resize(stride * stride)
	slot.fill(-1)
	var v := PackedVector3Array()
	var nn := PackedVector3Array()
	var tan := PackedFloat32Array()
	var uu := PackedVector2Array()
	var idx := PackedInt32Array()
	var thresh := wl + 0.35
	var add_vert := func(ci: int, cj: int) -> int:
		var k := cj * stride + ci
		var id := slot[k]
		if id < 0:
			id = v.size()
			slot[k] = id
			var p := verts[(cj * step) * side + (ci * step)]
			v.append(Vector3(p.x, 0.0, p.z))
			nn.append(Vector3.UP)
			tan.append_array([1.0, 0.0, 0.0, 1.0])
			uu.append(Vector2((p.x - origin_m) / size_m, (p.z - origin_m) / size_m))
		return id
	for cj in gw:
		var j0 := cj * step
		var j1 := j0 + step
		for ci in gw:
			var i0 := ci * step
			var i1 := i0 + step
			var wet := false
			for jj in range(j0, j1 + 1, 2):
				var row := jj * side
				for ii in range(i0, i1 + 1, 2):
					if verts[row + ii].y < thresh:
						wet = true
						break
				if wet:
					break
			if not wet:
				continue
			var a: int = add_vert.call(ci, cj)
			var b: int = add_vert.call(ci + 1, cj)
			var c: int = add_vert.call(ci, cj + 1)
			var d: int = add_vert.call(ci + 1, cj + 1)
			idx.append_array([a, b, d, a, d, c])
	if idx.is_empty():
		var fallback := PlaneMesh.new()
		fallback.size = Vector2(size_m, size_m)
		fallback.center_offset = Vector3(origin_m + size_m * 0.5, 0.0, origin_m + size_m * 0.5)
		return fallback
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = v
	arrays[Mesh.ARRAY_NORMAL] = nn
	arrays[Mesh.ARRAY_TANGENT] = tan
	arrays[Mesh.ARRAY_TEX_UV] = uu
	arrays[Mesh.ARRAY_INDEX] = idx
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh

# ------------------------------------------------------------------ flora

## The forest's species, by MultiMesh key: forged trees (assets/models, baked light by
## Forest.bake) with the procedural tree each falls back to if its model is missing.
## The Dawn half of the map grows oak with birch groves and autumn stands; the Dusk half
## its violet dusk trees and pine; the two mix across the river.
##   scale: metres per authored metre at instance scale 1 (canopies about as wide as the
##     procedural trees', so groves stay closed); squash: height against width;
##   lift: linear brightness on the baked colours (the forge's foliage is painted dark for
##     its own renderer); backlight: light through the leaves, in their colour.
const OAK := 0
const BIRCH := 1
const AUTUMN := 2
const DUSK := 3
const PINE := 4
##   saturation: the art pass keeps the forest a deep, slightly muted mass (the pines
##     darkest, so their repeating cones stop drawing the eye) that frames the lanes.
const SPECIES := [
	{"name": "tree_oak", "scale": 0.62, "squash": 0.86, "lift": 3.05, "saturation": 1.05, "backlight": Vector3(0.18, 0.24, 0.07)},
	{"name": "tree_birch", "scale": 0.6, "squash": 0.84, "lift": 2.95, "saturation": 1.0, "backlight": Vector3(0.2, 0.25, 0.09)},
	{"name": "tree_autumn", "scale": 0.62, "squash": 0.86, "lift": 2.05, "saturation": 1.1, "backlight": Vector3(0.32, 0.19, 0.05)},
	{"name": "tree_dusk", "scale": 0.66, "squash": 0.9, "lift": 3.75, "saturation": 1.05, "backlight": Vector3(0.2, 0.09, 0.22)},
	{"name": "tree_pine", "scale": 0.52, "squash": 0.92, "lift": 2.5, "saturation": 0.95, "backlight": Vector3(0.09, 0.14, 0.07)},
]
## Triangles a forged tree is baked to, and its shadow proxy (snapped to the simplifier's
## chain: trees come out at about 370 and 95 tris — at ~65 px screen height, indistinguishable
## from 740 tris while halving forest geometry and shadow-proxy cost).
const TREE_TRIS := 380
const TREE_SHADOW_TRIS := 100

## Grove noise (species clusters), sampled in sim units.
var _groves: FastNoiseLite

func _build_trees() -> void:
	var leaf := _noise_texture(128, 0.09, 2, 21)
	var shader: Shader = load("res://shaders/foliage.gdshader")
	var fade_shader: Shader = load("res://shaders/foliage_fade.gdshader")
	var fallback := [Flora.broadleaf(1), Flora.poplar(5), Flora.broadleaf(7), Flora.pine(3), Flora.pine(9)]
	var meshes := []
	var rim_meshes := []
	var mats := {}
	var proxies := {}
	var looks := []   # per key: [scale, squash]
	var proc_mat := ShaderMaterial.new()
	proc_mat.shader = shader
	proc_mat.set_shader_parameter("leaf_noise", leaf)
	proc_mat.set_shader_parameter("tint", Color(0.78, 0.86, 0.74))
	_lane_params(proc_mat)
	for key in SPECIES.size():
		var sp: Dictionary = SPECIES[key]
		var baked := Forest.bake(sp["name"], TREE_TRIS, TREE_SHADOW_TRIS)
		if baked.is_empty():
			meshes.append(fallback[key])
			rim_meshes.append(fallback[key])
			mats[key] = proc_mat
			looks.append([TREE_SCALE, 1.0])
			continue
		meshes.append(baked[0])
		rim_meshes.append(baked[1])
		proxies[key] = baked[1]
		var m := ShaderMaterial.new()
		m.shader = shader
		m.set_shader_parameter("leaf_noise", leaf)
		var lift: float = sp["lift"]
		m.set_shader_parameter("tint", Color(lift, lift, lift).linear_to_srgb())
		m.set_shader_parameter("leafy", 0.3)
		m.set_shader_parameter("saturation", sp["saturation"])
		m.set_shader_parameter("hue_amount", 0.25)
		m.set_shader_parameter("backlight_tint", sp["backlight"])
		m.set_shader_parameter("canopy_from", (baked[0] as Mesh).get_meta("canopy_from", 2.0))
		_lane_params(m)
		mats[key] = m
		looks.append([sp["scale"], sp["squash"]])
	_groves = FastNoiseLite.new()
	_groves.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	_groves.frequency = 0.0014
	_groves.fractal_octaves = 2
	_groves.seed = 5
	var data := mg.scatter("trees")
	_open_tree_sightlines(data)
	var species := PackedInt32Array()
	species.resize(data.size() / 6)
	for i in species.size():
		species[i] = _species(data, i * 6)
	var variant := func(_v: float, i: int) -> int: return species[i]
	var xform := func(d: PackedFloat32Array, b: int) -> Transform3D:
		var look: Array = looks[species[b / 6]]
		var s: float = d[b + 3] * look[0]
		var tall: float = look[1] * (0.9 + 0.2 * Flora._hash(b, 5))
		var wide := 0.93 + 0.14 * Flora._hash(b, 6)
		var basis := Basis(Vector3.UP, d[b + 4]).scaled(Vector3(s * wide, s * tall, s * wide))
		return Transform3D(basis, Vector3(d[b], d[b + 1] - 0.15, d[b + 2]))
	var trees := _multimesh(data, meshes, proc_mat, true, variant, xform, true, 0.0, [], proxies, mats)
	tree_nodes = trees
	# each tree material's twin with the dithered see-through canopy, for trees that fade
	var fade_of := {}
	for m: ShaderMaterial in mats.values():
		if fade_of.has(m):
			continue
		var twin := m.duplicate() as ShaderMaterial
		twin.shader = fade_shader
		fade_of[m] = twin
	canopy_fade = Flora.CanopyFade.new()
	add_child(canopy_fade)
	canopy_fade.setup(self, trees, fade_of)
	var rim_data := mg.scatter("rim_trees")
	if not rim_data.is_empty():
		var rim_species := PackedInt32Array()
		rim_species.resize(rim_data.size() / 6)
		for i in rim_species.size():
			rim_species[i] = _species(rim_data, i * 6)
		var rim_variant := func(_v: float, i: int) -> int: return rim_species[i]
		var rim_xform := func(d: PackedFloat32Array, b: int) -> Transform3D:
			var look: Array = looks[rim_species[b / 6]]
			var s: float = d[b + 3] * look[0]
			var tall: float = look[1] * (0.9 + 0.2 * Flora._hash(b, 5))
			var wide := 0.93 + 0.14 * Flora._hash(b, 6)
			var basis := Basis(Vector3.UP, d[b + 4]).scaled(Vector3(s * wide, s * tall, s * wide))
			return Transform3D(basis, Vector3(d[b], d[b + 1] - 0.15, d[b + 2]))
		var rim := _multimesh(rim_data, rim_meshes, proc_mat, false, rim_variant, rim_xform, true, 0.0, [], {}, mats)
		tree_nodes.append_array(rim)

## The species of tree `b` (offset in the scatter data), from where it stands: its side of
## the river (blended across it), grove noise for clusters of one kind, and the 2D layout's
## own kind as a nudge (its pines stay conifers, its alders become birches).
func _species(d: PackedFloat32Array, b: int) -> int:
	var p := Vector2(d[b], d[b + 2]) / S
	var kind := int(d[b + 5])
	var cell := int(floorf(p.x)) * 73856093 ^ int(floorf(p.y)) * 19349663
	var h := Flora._hash(cell, 17)
	var h2 := Flora._hash(cell, 29)
	var across := (p.y - p.x) * 0.7071  # Dawn side > 0
	var g1 := _groves.get_noise_2d(p.x, p.y)
	var g2 := _groves.get_noise_2d(p.x + 9000.0, p.y - 4000.0)
	var dawn := smoothstep(-380.0, 380.0, across + g1 * 260.0)
	if h < dawn:
		var birch := 0.04 + 0.62 * smoothstep(0.2, 0.5, g2) + (0.3 if kind == 2 else 0.0)
		var autumn := 0.7 * smoothstep(0.38, 0.62, -g1)
		if kind == 3:
			return PINE if h2 < 0.6 else OAK
		if h2 < birch:
			return BIRCH
		if Flora._hash(cell, 41) < autumn:
			return AUTUMN
		return OAK
	var pine := 0.3 + 0.55 * smoothstep(-0.25, 0.35, g2) + (0.15 if kind == 3 or kind == 1 else 0.0)
	return PINE if h2 < pine else DUSK

func _open_tree_sightlines(data: PackedFloat32Array) -> void:
	var crossings := MapGen.bridges()
	for b in range(0, data.size(), 6):
		var p := Vector2(data[b], data[b + 2]) / S
		var lane_d := MapGen.lane_distance(p.x, p.y)
		var crossing_d := INF
		for c in range(0, crossings.size(), 2):
			crossing_d = minf(crossing_d, p.distance_to(Vector2(crossings[c], crossings[c + 1])))
		if lane_d >= 260.0 and crossing_d >= 280.0:
			continue
		if lane_d < LANE_TREE_CLEARANCE:
			var e := 3.0
			var away := Vector2(
				MapGen.lane_distance(p.x + e, p.y) - MapGen.lane_distance(p.x - e, p.y),
				MapGen.lane_distance(p.x, p.y + e) - MapGen.lane_distance(p.x, p.y - e))
			if away.length_squared() > 0.001:
				p += away.normalized() * (LANE_TREE_CLEARANCE - lane_d)
		if crossing_d < CROSSING_TREE_CLEARANCE:
			for c in range(0, crossings.size(), 2):
				var centre := Vector2(crossings[c], crossings[c + 1])
				var away := p - centre
				var d := away.length()
				if d < CROSSING_TREE_CLEARANCE and d > 0.01:
					p += away / d * (CROSSING_TREE_CLEARANCE - d)
		data[b] = p.x * S
		data[b + 1] = mg.ground(p.x, p.y)
		data[b + 2] = p.y * S
		var near := maxf(1.0 - smoothstep(150.0, 260.0, lane_d),
			1.0 - smoothstep(200.0, 280.0, crossing_d))
		data[b + 3] *= lerpf(1.0, NEAR_LANE_CANOPY, near)

## Forged dressing (Forest.bake): rocks for the 2D layout's rocks and the cliff and bank
## boulders, the bush for its shrubs, and all four (bush, stump, two rocks) for the props
## MapGen strews along grove edges. Each falls back to the procedural one if missing.
const BUSH_TRIS := 180
const ROCK_TRIS := 120
const STUMP_TRIS := 110
## Metres per authored metre: the forged rocks are smaller than the procedural boulders.
const ROCK_SCALE := 1.3
const BUSH_SCALE := 0.85
const STUMP_SCALE := 0.62

## Rock material: triplanar painted rock; `baked` takes the forged rocks' own colours.
func _rock_mat(baked: bool) -> ShaderMaterial:
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/rock.gdshader")
	mat.set_shader_parameter("rock_tex", _tex("res://assets/textures/cliff_albedo.jpg"))
	mat.set_shader_parameter("baked", 1.0 if baked else 0.0)
	return mat

## Vertex-coloured foliage material for the forged bush and stump (`leafy`: leaf breakup).
func _prop_mat(leafy: float, lift: float, canopy_from: float) -> ShaderMaterial:
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/foliage.gdshader")
	mat.set_shader_parameter("leaf_noise", _noise_texture(128, 0.09, 2, 21))
	mat.set_shader_parameter("tint", Color(lift, lift, lift).linear_to_srgb())
	mat.set_shader_parameter("leafy", leafy)
	mat.set_shader_parameter("hue_amount", 0.3)
	mat.set_shader_parameter("sway_from", 0.1)
	mat.set_shader_parameter("canopy_from", canopy_from)
	_lane_params(mat)
	return mat

func _build_rocks() -> void:
	var a := Forest.bake("rock_a", ROCK_TRIS, 0)
	var b := Forest.bake("rock_b", ROCK_TRIS, 0)
	var data := mg.scatter("rocks")
	if a.is_empty() or b.is_empty():
		rock_nodes = _multimesh(data, [Flora.boulder(1), Flora.boulder(4), Flora.boulder(8)], _rock_mat(false), true,
			func(v: float, _i: int) -> int: return int(v) % 3,
			_std_xform)
		return
	# two forged rocks; the third variant is rock_a again, turned on its side
	var xform := func(d: PackedFloat32Array, k: int) -> Transform3D:
		var s := d[k + 3] * ROCK_SCALE
		var basis := Basis(Vector3.UP, d[k + 4])
		if int(d[k + 5]) % 3 == 2:
			basis = basis * Basis(Vector3.RIGHT, 0.35)
		basis = basis.scaled(Vector3(s, s * (0.85 + 0.3 * Flora._hash(k, 8)), s))
		return Transform3D(basis, Vector3(d[k], d[k + 1], d[k + 2]))
	rock_nodes = _multimesh(data, [a[0], b[0], a[0]], _rock_mat(true), true,
		func(v: float, _i: int) -> int: return int(v) % 3, xform)

func _build_shrubs() -> void:
	var bush := Forest.bake("bush", BUSH_TRIS, 0)
	if bush.is_empty():
		var mat := ShaderMaterial.new()
		mat.shader = load("res://shaders/foliage.gdshader")
		mat.set_shader_parameter("leaf_noise", _noise_texture(128, 0.09, 2, 21))
		mat.set_shader_parameter("tint", Color(0.82, 0.9, 0.76))
		mat.set_shader_parameter("sway_from", 0.1)
		mat.set_shader_parameter("canopy_from", 0.12)
		_lane_params(mat)
		shrub_nodes = _multimesh(mg.scatter("shrubs"), [Flora.bush(2), Flora.bush(5), Flora.bush(8, true), Flora.bush(11, true)], mat, true,
			func(v: float, _i: int) -> int: return int(v * 4.0) % 4,
			_std_xform, true, 70.0)
		return
	shrub_nodes = _multimesh(mg.scatter("shrubs"), [bush[0]], _prop_mat(0.35, 2.1, 0.12), true,
		func(_v: float, _i: int) -> int: return 0,
		func(d: PackedFloat32Array, k: int) -> Transform3D: return _scaled_xform(d, k, BUSH_SCALE),
		true, 70.0)
	_build_props(bush[0])

## The grove-edge props (MapGen "props": 0 bush, 1 stump, 2 and 3 small rocks). Bushes and
## stumps are drawn as the shrubs are, rocks as the rocks are (same shaders, instance data
## and visibility range), so the props need no pipeline of their own.
func _build_props(bush: Mesh) -> void:
	var stump := Forest.bake("stump", STUMP_TRIS, 0)
	var a := Forest.bake("rock_a", ROCK_TRIS, 0)
	var b := Forest.bake("rock_b", ROCK_TRIS, 0)
	if stump.is_empty() or a.is_empty() or b.is_empty():
		return
	var data := mg.scatter("props")
	var green := PackedFloat32Array()
	var stone := PackedFloat32Array()
	for k in range(0, data.size(), 6):
		(green if int(data[k + 5]) % 4 < 2 else stone).append_array(data.slice(k, k + 6))
	var mats := {0: _prop_mat(0.35, 2.1, 0.12), 1: _prop_mat(0.0, 2.0, 9.0)}
	prop_nodes = _multimesh(green, [bush, stump[0]], mats[0], false,
		func(v: float, _i: int) -> int: return int(v) % 2,
		func(d: PackedFloat32Array, k: int) -> Transform3D:
			return _scaled_xform(d, k, BUSH_SCALE if int(d[k + 5]) % 2 == 0 else STUMP_SCALE),
		true, 70.0, [], {}, mats)
	prop_nodes += _multimesh(stone, [a[0], b[0]], _rock_mat(true), false,
		func(v: float, _i: int) -> int: return int(v) % 2,
		func(d: PackedFloat32Array, k: int) -> Transform3D: return _scaled_xform(d, k, ROCK_SCALE))

func _scaled_xform(d: PackedFloat32Array, b: int, k: float) -> Transform3D:
	var s := d[b + 3] * k
	var basis := Basis(Vector3.UP, d[b + 4]).scaled(Vector3(s, s * (0.88 + 0.24 * Flora._hash(b, 9)), s))
	return Transform3D(basis, Vector3(d[b], d[b + 1], d[b + 2]))

func _build_grass() -> void:
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/grass.gdshader")
	# tufts and flowers a touch muted and olive, of a piece with the ground under them
	mat.set_shader_parameter("tint", Color(0.82, 0.82, 0.7))
	grass_nodes = _multimesh(mg.scatter("grass"), [Flora.grass_tuft(1, 6), Flora.grass_tuft(2, 4)], mat, false,
		func(v: float, _i: int) -> int: return int(v) % 2,
		_std_xform, false, 50.0)
	var petals := [Color(0.95, 0.93, 0.85), Color(0.98, 0.8, 0.25), Color(0.7, 0.5, 0.95), Color(0.95, 0.45, 0.4)]
	var flowers := []
	for k in 4:
		flowers.append(Flora.flower(k + 3, petals[k]))
	grass_nodes += _multimesh(mg.scatter("flowers"), flowers, mat, false,
		func(v: float, _i: int) -> int: return int(v) % 4,
		_std_xform, false, 50.0)

# ------------------------------------------------------------------ bases

func _build_bases() -> void:
	for team in 2:
		var f: Vector2 = SimBridge.fountain(team)
		_fountain(f, team)

func _fountain(f: Vector2, team: int) -> void:
	var root := Node3D.new()
	root.position = at(f.x, f.y)
	add_child(root)
	var stone := StandardMaterial3D.new()
	stone.albedo_texture = _tex("res://assets/textures/plaza_albedo.jpg")
	stone.uv1_triplanar = true
	stone.uv1_scale = Vector3(0.6, 0.6, 0.6)
	stone.albedo_color = Color(0.95, 0.92, 0.85)
	stone.roughness = 0.85
	var rim := CylinderMesh.new()
	rim.top_radius = 1.65
	rim.bottom_radius = 1.8
	rim.height = 0.7
	rim.radial_segments = 32
	var rim_i := MeshInstance3D.new()
	rim_i.mesh = rim
	rim_i.material_override = stone
	rim_i.position.y = 0.2
	root.add_child(rim_i)
	var glow := StandardMaterial3D.new()
	glow.albedo_color = Defs.TEAM[team].darkened(0.3)
	glow.emission_enabled = true
	glow.emission = Defs.TEAM[team]
	glow.emission_energy_multiplier = 0.95
	glow.roughness = 0.1
	var pool := CylinderMesh.new()
	pool.top_radius = 1.45
	pool.bottom_radius = 1.45
	pool.height = 0.1
	pool.radial_segments = 32
	var pool_i := MeshInstance3D.new()
	pool_i.mesh = pool
	pool_i.material_override = glow
	pool_i.position.y = 0.5
	root.add_child(pool_i)
	# central spire
	var spire := CylinderMesh.new()
	spire.top_radius = 0.25
	spire.bottom_radius = 0.7
	spire.height = 2.6
	spire.radial_segments = 8
	var spire_i := MeshInstance3D.new()
	spire_i.mesh = spire
	spire_i.material_override = stone
	spire_i.position.y = 1.6
	root.add_child(spire_i)
	var orb := SphereMesh.new()
	orb.radius = 0.45
	orb.height = 0.9
	var orb_i := MeshInstance3D.new()
	orb_i.mesh = orb
	orb_i.material_override = glow
	orb_i.position.y = 3.2
	root.add_child(orb_i)
	var light := OmniLight3D.new()
	light.light_color = Defs.TEAM[team]
	light.light_energy = 2.2
	light.omni_range = 9.0
	light.position.y = 3.2
	root.add_child(light)
	var p := GPUParticles3D.new()
	p.amount = 40
	p.lifetime = 2.5
	p.position.y = 0.6
	var pm := ParticleProcessMaterial.new()
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_RING
	pm.emission_ring_radius = 2.4
	pm.emission_ring_inner_radius = 0.5
	pm.emission_ring_height = 0.1
	pm.emission_ring_axis = Vector3.UP
	pm.direction = Vector3.UP
	pm.spread = 10.0
	pm.initial_velocity_min = 0.6
	pm.initial_velocity_max = 1.4
	pm.gravity = Vector3(0, 0.2, 0)
	pm.scale_min = 0.5
	pm.scale_max = 1.0
	var fade := Gradient.new()
	fade.set_color(0, Color(1, 1, 1, 1))
	fade.set_color(1, Color(1, 1, 1, 0))
	var ramp := GradientTexture1D.new()
	ramp.gradient = fade
	pm.color_ramp = ramp
	pm.color = Defs.TEAM[team].lightened(0.3)
	p.process_material = pm
	p.draw_pass_1 = Fx.spark_mesh(0.12)
	root.add_child(p)

# ------------------------------------------------------------------ landmarks

## Bridges, lane shrines and fountain wards from the shared 2D layout (see Landmarks).
func _build_landmarks() -> void:
	var dims := MapGen.bridge_dims()
	var b := MapGen.bridges()
	for i in b.size() / 2:
		add_child(Landmarks.bridge(Vector2(b[i * 2], b[i * 2 + 1]), i, dims))
	var lm := MapGen.landmarks()
	for i in lm.size() / 4:
		var p := Vector2(lm[i * 4], lm[i * 4 + 1])
		var made := Landmarks.shrine(int(lm[i * 4 + 2]), int(lm[i * 4 + 3]), mg.ground(p.x, p.y))
		var node: Node3D = made[0]
		node.position.x = p.x * S
		node.position.z = p.y * S
		node.rotation.y = Flora._hash(i, 5) * TAU
		add_child(node)
		for l in node.find_children("*", "OmniLight3D", true, false):
			_decor_lights.append(l as OmniLight3D)
		var piece: Node3D = made[1]
		_floaters.append([piece, piece.position.y, i * 1.3])
	# the side and hidden shops: a stall facing the map's centre at each site, moored
	# on a raft where the site is on the river
	var sites := SimBridge.shop_sites()
	var water := MapGen.water_level()
	for j in sites.size() / 3:
		var p := Vector2(sites[j * 3 + 1], sites[j * 3 + 2])
		var ground := mg.height(p.x, p.y)
		var afloat := ground < water + 0.05
		var stall := Landmarks.shop_stall(sites[j * 3] > 1.5, afloat)
		stall.position = Vector3(p.x * S, water if afloat else ground, p.y * S)
		var to_mid := (Vector2(Defs.SIZE, Defs.SIZE) * 0.5 - p)
		stall.rotation.y = atan2(to_mid.x, to_mid.y)
		add_child(stall)
	var burn: float = SimBridge.fountain_burn_radius() * S
	for team in 2:
		var f: Vector2 = SimBridge.fountain(team)
		var core := Vector2(SimBridge.bases()[team * 2], SimBridge.bases()[team * 2 + 1])
		var ward := Landmarks.ward(burn, Color(Defs.TEAM[team].lightened(0.25), 0.8), (core - f) * S, 4.4)
		ward.position = at(f.x, f.y)
		add_child(ward)

func _process(dt: float) -> void:
	_clock += dt
	for f: Array in _floaters:
		var n: Node3D = f[0]
		n.position.y = f[1] + sin(_clock * 1.7 + f[2]) * 0.09
		n.rotation.y += dt * 0.8
