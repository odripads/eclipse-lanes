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
## Shadow-only proxies that cast for detailed meshes (forge pines).
var shadow_proxies: Array = []
var canopy_fade: Flora.CanopyFade
## Shrine pieces that float and turn: [node, base height, phase].
var _floaters: Array = []
var _clock := 0.0

func build() -> void:
	mg = MapGen.new()
	mg.build(320, 1024)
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

## First intersection of a ray with the terrain (iterative, no physics).
func ray_ground(from: Vector3, dir: Vector3) -> Vector3:
	if absf(dir.y) < 1e-4:
		return from
	var t := (0.0 - from.y) / dir.y
	var p := from + dir * t
	for i in 6:
		var h := mg.height(p.x / S, p.z / S)
		t = (h - from.y) / dir.y
		p = from + dir * t
	return p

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
				mm.set_instance_custom_data(k, Color(Flora._hash(ids[k], 77), 0, 0, 0))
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

func _build_env() -> void:
	env = WorldEnvironment.new()
	var e := Environment.new()
	var sky := Sky.new()
	var psm := ProceduralSkyMaterial.new()
	psm.sky_top_color = Color(0.25, 0.45, 0.78)
	psm.sky_horizon_color = Color(0.72, 0.8, 0.86)
	psm.ground_horizon_color = Color(0.55, 0.6, 0.55)
	psm.ground_bottom_color = Color(0.18, 0.22, 0.16)
	psm.sun_angle_max = 20.0
	sky.sky_material = psm
	e.background_mode = Environment.BG_SKY
	e.sky = sky
	e.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	e.ambient_light_sky_contribution = 0.75
	e.ambient_light_color = Color(0.55, 0.6, 0.7)
	e.ambient_light_energy = 0.85
	e.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	e.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	e.tonemap_exposure = 1.0
	e.tonemap_white = 5.0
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
	e.fog_light_color = Color(0.72, 0.78, 0.84)
	e.fog_light_energy = 0.8
	e.fog_density = 0.0035
	e.fog_sky_affect = 0.0
	e.fog_aerial_perspective = 0.25
	e.adjustment_enabled = true
	e.adjustment_brightness = 1.02
	e.adjustment_contrast = 1.08
	e.adjustment_saturation = 1.12
	env.environment = e
	add_child(env)

	sun = DirectionalLight3D.new()
	sun.light_color = Color(1.0, 0.92, 0.78)
	sun.light_energy = 1.35
	sun.shadow_enabled = true
	sun.shadow_bias = 0.04
	sun.shadow_normal_bias = 1.2
	sun.shadow_blur = 1.8
	sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS
	sun.directional_shadow_split_1 = 0.4
	sun.directional_shadow_max_distance = 62.0
	sun.directional_shadow_blend_splits = true
	sun.light_angular_distance = 0.0  # PCSS is too costly on integrated GPUs; blur instead
	add_child(sun)
	sun.basis = Basis.looking_at(Vector3(0.42, -0.78, 0.46).normalized(), Vector3.UP)

# ------------------------------------------------------------------ terrain & water

## The ground grid is cut into this many pieces a side (the same vertices and triangles as
## one mesh, borders shared) so the camera and each shadow cascade draw only what they reach:
## one mesh meant all 205k triangles three times a frame.
const TERRAIN_CHUNKS := 8

func _build_terrain() -> void:
	var verts := mg.vertices()
	var nrms := mg.normals()
	var uvs := mg.uvs()
	var side := int(round(sqrt(float(verts.size()))))  # vertices per grid row
	var cells := side - 1
	terrain = Node3D.new()
	terrain.name = "Terrain"
	add_child(terrain)
	var meshes: Array[ArrayMesh] = []
	for cj in TERRAIN_CHUNKS:
		var j0 := cj * cells / TERRAIN_CHUNKS
		var j1 := (cj + 1) * cells / TERRAIN_CHUNKS
		for ci in TERRAIN_CHUNKS:
			var i0 := ci * cells / TERRAIN_CHUNKS
			var i1 := (ci + 1) * cells / TERRAIN_CHUNKS
			var v := PackedVector3Array()
			var nn := PackedVector3Array()
			var uu := PackedVector2Array()
			for j in range(j0, j1 + 1):
				var a := j * side + i0
				v.append_array(verts.slice(a, a + i1 - i0 + 1))
				nn.append_array(nrms.slice(a, a + i1 - i0 + 1))
				uu.append_array(uvs.slice(a, a + i1 - i0 + 1))
			var arrays := []
			arrays.resize(Mesh.ARRAY_MAX)
			arrays[Mesh.ARRAY_VERTEX] = v
			arrays[Mesh.ARRAY_NORMAL] = nn
			arrays[Mesh.ARRAY_TEX_UV] = uu
			arrays[Mesh.ARRAY_INDEX] = _grid_indices(i1 - i0, j1 - j0)
			var mesh := ArrayMesh.new()
			mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
			meshes.append(mesh)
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
	terrain_mat = mat
	for mesh in meshes:
		var chunk := MeshInstance3D.new()
		chunk.mesh = mesh
		chunk.material_override = mat
		chunk.layers = 1 | DECAL_LAYER
		chunk.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
		terrain.add_child(chunk)
		terrain_chunks.append(chunk)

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
	var plane := PlaneMesh.new()
	plane.size = Vector2(size_m, size_m)
	water = MeshInstance3D.new()
	water.mesh = plane
	water.position = Vector3(origin_m + size_m * 0.5, MapGen.water_level(), origin_m + size_m * 0.5)
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/water.gdshader")
	mat.set_shader_parameter("ripple_a", _noise_texture(256, 0.03, 3, 7, true))
	mat.set_shader_parameter("ripple_b", _noise_texture(256, 0.05, 2, 11, true))
	mat.set_shader_parameter("foam_noise", _noise_texture(256, 0.04, 3, 13))
	var clear := mat.duplicate() as ShaderMaterial
	clear.shader = load("res://shaders/water_clear.gdshader")
	water_mats = [clear, mat]
	water.material_override = mat
	water.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(water)

# ------------------------------------------------------------------ flora

## Forge tree model (assets/models/tree_pine.glb) if present: its mesh in rest pose, with
## its own baked material. It is detailed (2.4k triangles), so only the pines the 2D layout
## places use it; forest filler and the rim forest keep the light procedural pine.
func _forge_mesh(name: String) -> Mesh:
	if not Models.is_forge(name):
		return null
	var scene: PackedScene = load(Models.FORGE_DIR + name + ".glb")
	if scene == null:
		return null
	var n := scene.instantiate()
	var found: Array = n.find_children("*", "MeshInstance3D", true, false)
	var mesh: Mesh = (found[0] as MeshInstance3D).mesh if not found.is_empty() else null
	n.free()
	if mesh == null:
		return null
	# the baked forge textures are darker than the painted procedural foliage: lift them so
	# both read as one forest under the battlefield's sun
	mesh = mesh.duplicate()
	for s in mesh.get_surface_count():
		var m := mesh.surface_get_material(s) as StandardMaterial3D
		if m:
			m = m.duplicate()
			m.albedo_color = Color(1.55, 1.6, 1.4)
			m.backlight_enabled = true
			m.backlight = Color(0.25, 0.32, 0.1)
			mesh.surface_set_material(s, m)
	return mesh

func _build_trees() -> void:
	var meshes := [Flora.broadleaf(1), Flora.broadleaf(7), Flora.pine(3), Flora.pine(9), Flora.poplar(5)]
	var forge_pine := _forge_mesh("tree_pine")
	if forge_pine:
		meshes.append(forge_pine)
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/foliage.gdshader")
	var fade_shader: Shader = load("res://shaders/foliage_fade.gdshader")
	var noise := _noise_texture(128, 0.09, 2, 21)
	mat.set_shader_parameter("leaf_noise", noise)
	mat.set_shader_parameter("tint", Color(0.78, 0.86, 0.74))
	var variant_materials := {}
	if forge_pine:
		var forge_mat := ShaderMaterial.new()
		forge_mat.shader = mat.shader
		forge_mat.set_shader_parameter("leaf_noise", noise)
		forge_mat.set_shader_parameter("textured", true)
		var source := forge_pine.surface_get_material(0) as StandardMaterial3D
		if source:
			forge_mat.set_shader_parameter("leaf_albedo", source.albedo_texture)
			forge_mat.set_shader_parameter("tint", source.albedo_color)
		variant_materials[5] = forge_mat
	var data := mg.scatter("trees")
	_open_tree_sightlines(data)
	var variant := func(v: float, i: int) -> int:
		if int(v) == 3:
			return 5 if forge_pine else 2 + (i % 2)
		if int(v) == 1:
			return 2 + (i % 2)
		if int(v) == 2:
			return 4
		return i % 2
	var xform := func(d: PackedFloat32Array, b: int) -> Transform3D:
		var s := d[b + 3] * TREE_SCALE
		var tall := 0.9 + 0.25 * Flora._hash(b, 5)
		var basis := Basis(Vector3.UP, d[b + 4]).scaled(Vector3(s, s * tall, s))
		return Transform3D(basis, Vector3(d[b], d[b + 1] - 0.15, d[b + 2]))
	var trees := _multimesh(data, meshes, mat, true, variant, xform, true, 0.0, [], {5: meshes[2]}, variant_materials)
	tree_nodes = trees
	# each tree material's twin with the dithered see-through canopy, for trees that fade
	var fade_of := {}
	for m: ShaderMaterial in [mat] + variant_materials.values():
		var twin := m.duplicate() as ShaderMaterial
		twin.shader = fade_shader
		fade_of[m] = twin
	canopy_fade = Flora.CanopyFade.new()
	add_child(canopy_fade)
	canopy_fade.setup(self, trees, fade_of)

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

func _build_rocks() -> void:
	var meshes := [Flora.boulder(1), Flora.boulder(4), Flora.boulder(8)]
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/rock.gdshader")
	mat.set_shader_parameter("rock_tex", _tex("res://assets/textures/cliff_albedo.jpg"))
	var data := mg.scatter("rocks")
	rock_nodes = _multimesh(data, meshes, mat, true,
		func(v: float, _i: int) -> int: return int(v) % 3,
		_std_xform)

func _build_shrubs() -> void:
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/foliage.gdshader")
	mat.set_shader_parameter("leaf_noise", _noise_texture(128, 0.09, 2, 21))
	mat.set_shader_parameter("tint", Color(0.82, 0.9, 0.76))
	mat.set_shader_parameter("sway_from", 0.1)
	mat.set_shader_parameter("canopy_from", 0.12)
	shrub_nodes = _multimesh(mg.scatter("shrubs"), [Flora.bush(2), Flora.bush(5), Flora.bush(8, true), Flora.bush(11, true)], mat, true,
		func(v: float, _i: int) -> int: return int(v * 4.0) % 4,
		_std_xform, true, 70.0)

func _build_grass() -> void:
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/grass.gdshader")
	grass_nodes = _multimesh(mg.scatter("grass"), [Flora.grass_tuft(1, 9), Flora.grass_tuft(2, 6)], mat, false,
		func(v: float, _i: int) -> int: return int(v) % 2,
		_std_xform, false, 55.0)
	var petals := [Color(0.95, 0.93, 0.85), Color(0.98, 0.8, 0.25), Color(0.7, 0.5, 0.95), Color(0.95, 0.45, 0.4)]
	var flowers := []
	for k in 4:
		flowers.append(Flora.flower(k + 3, petals[k]))
	grass_nodes += _multimesh(mg.scatter("flowers"), flowers, mat, false,
		func(v: float, _i: int) -> int: return int(v) % 4,
		_std_xform, false, 55.0)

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
	glow.emission_energy_multiplier = 1.4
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
		var piece: Node3D = made[1]
		_floaters.append([piece, piece.position.y, i * 1.3])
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
