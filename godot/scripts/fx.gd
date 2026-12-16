class_name Fx
extends Node3D
## Combat readability and spell visuals: projectiles, impact sparks, spell recipes per
## hero and slot, level-up bursts, tower lock telegraph, click markers, indicators.

const S := Defs.S
const BLINK_WARP_COL := Color(0.45, 0.92, 1.0)
const BLINK_GOLD_COL := Color(1.0, 0.86, 0.42)

var world: World
var units: UnitLayer
var cam_rig: CameraRig

## Projectile views, reused every frame: node, look (index into LOOKS), the frame it was
## last drawn and the colour last painted on it.
const LOOKS := ["arrow", "bolt", "orb", "hex"]
var _proj_nodes: Array[Node3D] = []
var _proj_look := PackedInt32Array()
var _proj_stamp := PackedInt32Array()
var _proj_col := PackedColorArray()
var _proj_frame := 0
var _proj_total := {}      # src*1000+tgt -> Vector2(first seen distance, frame last seen)
var _pools := {}           # preset -> Array[GPUParticles3D]
var _live: Array = []      # [node, age, life, kind, data]
## Live effects that time a gameplay warning (a telegraph's rings, its falling strike): they
## age by `sim_dt`, so with the sim slowed (Practice runs it at 82%) they still end as the
## strike lands. Everything else ages in real time.
var _live_sim: Array = []
## Sim seconds this frame (Battle sets it every frame); below 0, the frame's own dt.
var sim_dt := -1.0
var _lock_beam: MeshInstance3D
var _lock_orb: MeshInstance3D
var _range_ring: Decal
var _tower_rings: Array[Decal] = []
var _aim_area: Decal
var _aim_range: Decal
var _aim_line: Decal
var _click: Decal
var _click_t := 9.0
var _aim_cone: Decal
var _aim_target: Decal
## Out of cast range: the path the hero walks before casting, and where it stops.
var _aim_walk: Decal
var _aim_stand: Decal
## Deathmark, one pair per binder in sight: the leash ring round her and the tether to
## the bound hero (`_draw_binds`).
var _leash_rings: Array[Decal] = []
var _tethers: Array[Decal] = []
var _zones := {}           # key -> {node, kind, seen}
var _missiles := {}        # key -> {node, first, seen}

static var _spark_tex: Texture2D
static var _streak_tex: Texture2D
static var _spark_mats := {}
static var _tex_cache := {}
## Shared, never-mutated resources, so effects built mid-match only create nodes:
## the particle fade ramp, spark quads, status-visual meshes, materials and motes.
static var _ramp_tex: GradientTexture1D
static var _quads := {}
static var _res := {}

# ------------------------------------------------------------------ static helpers

static func soft_dot() -> Texture2D:
	if _spark_tex == null:
		var n := 64
		var img := Image.create(n, n, true, Image.FORMAT_RGBA8)
		for y in n:
			for x in n:
				var d := Vector2(x + 0.5 - n * 0.5, y + 0.5 - n * 0.5).length() / (n * 0.5)
				var a := pow(clampf(1.0 - d, 0.0, 1.0), 1.6)
				img.set_pixel(x, y, Color(1, 1, 1, a))
		img.generate_mipmaps()
		_spark_tex = ImageTexture.create_from_image(img)
	return _spark_tex

## Stretched glowing diamond spark texture for velocity-aligned directional streaks.
static func streak_dot() -> Texture2D:
	if _streak_tex == null:
		var w := 32
		var h := 64
		var img := Image.create(w, h, true, Image.FORMAT_RGBA8)
		for y in h:
			var ny := absf((y + 0.5) / h * 2.0 - 1.0)
			for x in w:
				var nx := absf((x + 0.5) / w * 2.0 - 1.0)
				# Crisp diamond core tapering smoothly to needle tips along Y
				var width_at := maxf(1.0 - ny * 0.92, 0.06)
				var dx := clampf(nx / width_at, 0.0, 1.0)
				var a := pow(1.0 - dx, 1.8) * pow(1.0 - ny, 1.15)
				img.set_pixel(x, y, Color(1, 1, 1, clampf(a, 0.0, 1.0)))
		img.generate_mipmaps()
		_streak_tex = ImageTexture.create_from_image(img)
	return _streak_tex

static func glow_material(color := Color.WHITE, billboard := true) -> StandardMaterial3D:
	var key := "%s%s" % [color.to_html(), billboard]
	if _spark_mats.has(key):
		return _spark_mats[key]
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	m.depth_draw_mode = BaseMaterial3D.DEPTH_DRAW_DISABLED
	m.vertex_color_use_as_albedo = true
	m.albedo_texture = soft_dot()
	m.albedo_color = color
	if billboard:
		m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	_spark_mats[key] = m
	return m

static func streak_material(color := Color.WHITE) -> StandardMaterial3D:
	var key := "streak|%s" % color.to_html()
	if _spark_mats.has(key):
		return _spark_mats[key]
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	m.depth_draw_mode = BaseMaterial3D.DEPTH_DRAW_DISABLED
	m.vertex_color_use_as_albedo = true
	m.albedo_texture = streak_dot()
	m.albedo_color = color
	m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	_spark_mats[key] = m
	return m

## A glowing billboard quad (shared: callers must not modify it).
static func spark_mesh(size: float, color := Color.WHITE) -> QuadMesh:
	var key := "%.3f|%s" % [size, color.to_html()]
	var q: QuadMesh = _quads.get(key)
	if q == null:
		q = QuadMesh.new()
		q.size = Vector2(size, size)
		q.material = glow_material(color)
		_quads[key] = q
	return q

## A velocity-aligned stretched diamond spark quad (shared: callers must not modify it).
static func streak_mesh(w: float, h: float, color := Color.WHITE) -> QuadMesh:
	var key := "st|%.3f|%.3f|%s" % [w, h, color.to_html()]
	var q: QuadMesh = _quads.get(key)
	if q == null:
		q = QuadMesh.new()
		q.size = Vector2(w, h)
		q.material = streak_material(color)
		_quads[key] = q
	return q

## A cached resource built once by `make` (meshes and materials nobody mutates).
static func _shared(key: String, make: Callable) -> Resource:
	var r: Resource = _res.get(key)
	if r == null:
		r = make.call()
		_res[key] = r
	return r

## The particles' fade ramp: one texture for every emitter.
static func _ramp() -> GradientTexture1D:
	if _ramp_tex == null:
		var g := Gradient.new()
		g.set_color(0, Color(1, 1, 1, 1))
		g.add_point(0.6, Color(1, 1, 1, 0.8))
		g.set_color(g.get_point_count() - 1, Color(1, 1, 1, 0))
		_ramp_tex = GradientTexture1D.new()
		_ramp_tex.gradient = g
	return _ramp_tex

static func emissive(color: Color, energy := 3.0, alpha := 1.0) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = Color(color, alpha)
	m.emission_enabled = true
	m.emission = color
	m.emission_energy_multiplier = energy
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	if alpha < 1.0:
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	return m

static func disc_texture(kind: String) -> Texture2D:
	if _tex_cache.has(kind):
		return _tex_cache[kind]
	var n := 128
	var img := Image.create(n, n, true, Image.FORMAT_RGBA8)
	for y in n:
		for x in n:
			var d := Vector2(x + 0.5 - n * 0.5, y + 0.5 - n * 0.5) / (n * 0.5)
			var r := d.length()
			var a := 0.0
			match kind:
				"area":
					a = (1.0 - smoothstep(0.93, 1.0, r)) * (0.18 + 0.5 * smoothstep(0.82, 0.95, r))
				"ring":
					a = smoothstep(0.86, 0.92, r) * (1.0 - smoothstep(0.96, 1.0, r))
				"blast":
					a = (1.0 - smoothstep(0.6, 1.0, r)) * 0.9
				"cracks":
					var ang := atan2(d.y, d.x)
					var spokes := pow(absf(sin(ang * 7.0 + sin(r * 9.0) * 0.6)), 24.0)
					var rings := pow(absf(sin(r * 10.0 + ang * 0.5)), 40.0) * 0.6
					a = clampf(spokes + rings, 0.0, 1.0) * (1.0 - smoothstep(0.75, 1.0, r)) * smoothstep(0.08, 0.2, r)
				"cone":
					# 60 degree wedge from the centre toward +y (decal +Z), soft rim
					var ang := absf(atan2(d.x, d.y))
					var inside := 1.0 - smoothstep(PI / 6.0 - 0.04, PI / 6.0, ang)
					a = inside * (1.0 - smoothstep(0.93, 1.0, r)) * (0.2 + 0.55 * smoothstep(0.8, 0.95, r)) * float(d.y > 0.0)
				"fire":
					var ang2 := atan2(d.y, d.x)
					var tongues := 0.5 + 0.5 * sin(ang2 * 9.0 + sin(r * 14.0) * 1.5)
					a = (1.0 - smoothstep(0.7, 1.0, r - tongues * 0.12)) * (0.35 + 0.45 * smoothstep(0.4, 0.9, r))
				"line":
					var edge := absf(d.x)
					a = (1.0 - smoothstep(0.85, 1.0, edge)) * (0.25 + 0.5 * smoothstep(0.7, 0.9, edge))
				"shockwave":
					var outer_crest := smoothstep(0.8, 0.91, r) * (1.0 - smoothstep(0.95, 1.0, r))
					var inner_ripple := smoothstep(0.56, 0.65, r) * (1.0 - smoothstep(0.68, 0.76, r)) * 0.45
					a = clampf(outer_crest + inner_ripple, 0.0, 1.0)
				"shock_disc":
					var rim := smoothstep(0.62, 0.92, r) * (1.0 - smoothstep(0.94, 1.0, r))
					var wave := (0.5 + 0.5 * sin(r * 18.0)) * 0.22 * (1.0 - smoothstep(0.85, 1.0, r))
					a = clampf(rim * 0.85 + wave, 0.0, 1.0)
				"fill_disc":
					var body := (1.0 - smoothstep(0.92, 1.0, r)) * (0.28 + 0.34 * r * r)
					var lead := smoothstep(0.86, 0.93, r) * (1.0 - smoothstep(0.95, 1.0, r)) * 0.95
					a = clampf(maxf(body, lead), 0.0, 1.0)
				"rune_ring":
					var ang_r := atan2(d.y, d.x)
					var band := smoothstep(0.88, 0.92, r) * (1.0 - smoothstep(0.95, 0.99, r)) * 0.75
					var tick_mask := smoothstep(0.72, 0.95, cos(ang_r * 12.0))
					var ticks := smoothstep(0.76, 0.81, r) * (1.0 - smoothstep(0.96, 1.0, r)) * tick_mask
					a = clampf(maxf(band, ticks), 0.0, 1.0)
				"hex_dome":
					# Tileable hexagonal lattice for glowing fortify dome shields
					var uv := Vector2(float(x) / n, float(y) / n) * Vector2(4.0, 4.0)
					var p := Vector2(uv.x, uv.y * 1.1547)
					var q := Vector2(absf(fposmod(p.x, 1.0) - 0.5), absf(fposmod(p.y, 1.0) - 0.5))
					var hdist := maxf(q.x * 0.866025 + q.y * 0.5, q.y)
					var q2 := Vector2(absf(fposmod(p.x + 0.5, 1.0) - 0.5), absf(fposmod(p.y + 0.5, 1.0) - 0.5))
					var hdist2 := maxf(q2.x * 0.866025 + q2.y * 0.5, q2.y)
					var hd := minf(hdist, hdist2)
					a = smoothstep(0.39, 0.45, hd) * 0.9 + 0.08
			img.set_pixel(x, y, Color(1, 1, 1, a))
	img.generate_mipmaps()
	var t := ImageTexture.create_from_image(img)
	_tex_cache[kind] = t
	return t

static func decal(kind: String, size: Vector2, color: Color) -> Decal:
	var d := Decal.new()
	d.texture_albedo = disc_texture(kind)
	d.size = Vector3(size.x, 4.0, size.y)
	d.modulate = color
	d.cull_mask = World.DECAL_LAYER
	d.upper_fade = 0.2
	d.lower_fade = 0.2
	d.albedo_mix = 1.0
	return d

static func shield_bubble(h: float) -> Node3D:
	var m := MeshInstance3D.new()
	m.mesh = _shared("bubble_mesh", func() -> Resource:
		var s := SphereMesh.new()
		s.radius = 0.62
		s.height = 1.24
		return s)
	m.scale = Vector3.ONE * h
	m.material_override = _shared("bubble_mat", func() -> Resource:
		var mat := ShaderMaterial.new()
		mat.shader = load("res://shaders/bubble.gdshader")
		return mat)
	m.position.y = h * 0.5
	m.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return m

static func stun_stars(h: float) -> Node3D:
	var root := Node3D.new()
	root.position.y = h + 0.35
	for k in 3:
		var star := MeshInstance3D.new()
		star.mesh = spark_mesh(0.45, Color(1.0, 0.9, 0.4))
		var a := TAU * k / 3.0
		star.position = Vector3(cos(a) * 0.45, 0, sin(a) * 0.45)
		root.add_child(star)
	return root

static func haste_wisps(h: float) -> Node3D:
	var p := _particles(Color(0.7, 1.0, 0.75), 18, 0.7, 0.25)
	p.one_shot = false
	p.explosiveness = 0.0
	var pm := p.process_material as ParticleProcessMaterial
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	pm.emission_sphere_radius = 0.6
	pm.direction = Vector3(0, 1, 0)
	pm.initial_velocity_min = 0.5
	pm.initial_velocity_max = 1.5
	pm.gravity = Vector3.ZERO
	p.position.y = h * 0.4
	p.emitting = true
	return p

static func slow_frost(h: float) -> Node3D:
	var d := decal("ring", Vector2(2.2, 2.2), Color(0.7, 0.55, 1.0, 0.9))
	return d

## Looping status motes: particles drifting around a unit (local to it).
static func _motes(color: Color, amount: int, life: float, size: float, radius: float, up: float) -> GPUParticles3D:
	# status motes never change after they are made: share the process material
	var key := "motes|%s|%.2f|%.2f" % [color.to_html(), radius, up]
	var p := _emitter(amount, life, size, _shared(key, func() -> Resource:
		var pm := _process_material(color)
		pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
		pm.emission_sphere_radius = radius
		pm.direction = Vector3.UP
		pm.spread = 25.0
		pm.initial_velocity_min = up * 0.5
		pm.initial_velocity_max = up
		pm.gravity = Vector3.ZERO
		return pm))
	p.one_shot = false
	p.explosiveness = 0.0
	p.local_coords = true
	p.emitting = true
	return p

## Thorny vines coiled around the feet (rooted).
static func root_vines(h: float) -> Node3D:
	var root := Node3D.new()
	var ring := decal("ring", Vector2(1.9, 1.9), Color(Defs.ROOT_C, 0.95))
	root.add_child(ring)
	var mat := _shared("vine_mat", func() -> Resource:
		var m := StandardMaterial3D.new()
		m.albedo_color = Color(0.28, 0.45, 0.18)
		m.emission_enabled = true
		m.emission = Defs.ROOT_C
		m.emission_energy_multiplier = 0.35
		m.roughness = 0.9
		return m)
	for k in 7:
		var thorn := MeshInstance3D.new()
		var c: CylinderMesh = _shared("thorn%d" % (k % 3), func() -> Resource:
			var cm := CylinderMesh.new()
			cm.top_radius = 0.0
			cm.bottom_radius = 0.09
			cm.height = 0.55 + 0.25 * (k % 3)
			cm.radial_segments = 5
			return cm)
		thorn.mesh = c
		thorn.material_override = mat
		var a := TAU * k / 7.0
		thorn.position = Vector3(cos(a) * 0.62, c.height * 0.4, sin(a) * 0.62)
		thorn.rotation = Vector3(sin(a) * 0.5, 0, -cos(a) * 0.5)
		thorn.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		root.add_child(thorn)
	root.add_child(_motes(Defs.ROOT_C, 10, 0.9, 0.18, 0.5, 0.8))
	return root

## A violet seal turning above the head (silenced / hexed).
static func silence_sigil(h: float) -> Node3D:
	var root := Node3D.new()
	root.position.y = h + 0.5
	var torus := MeshInstance3D.new()
	torus.mesh = _shared("sigil_torus", func() -> Resource:
		var t := TorusMesh.new()
		t.inner_radius = 0.3
		t.outer_radius = 0.38
		t.rings = 6
		t.ring_segments = 16
		return t)
	torus.material_override = _shared("sigil_mat", func() -> Resource: return emissive(Defs.SILENCE_C, 3.0, 0.9))
	torus.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(torus)
	var bar := MeshInstance3D.new()
	bar.mesh = _shared("sigil_bar", func() -> Resource:
		var b := BoxMesh.new()
		b.size = Vector3(0.62, 0.05, 0.08)
		return b)
	bar.material_override = torus.material_override
	bar.rotation.y = PI * 0.25
	root.add_child(bar)
	root.add_child(_motes(Defs.SILENCE_C, 8, 0.8, 0.15, 0.35, 0.5))
	return root

## Gathering light while channelling: motes rising into the caster and a ground ring.
static func channel_glow(h: float, color: Color) -> Node3D:
	var root := Node3D.new()
	root.add_child(decal("ring", Vector2(2.4, 2.4), Color(color, 0.9)))
	var p := _motes(color.lightened(0.3), 24, 0.8, 0.2, 1.0, 2.2)
	p.position.y = 0.2
	root.add_child(p)
	return root

## A pulsing blood-red eye over a marked hero.
static func mark_sigil(h: float) -> Node3D:
	var root := Node3D.new()
	root.position.y = h + 0.7
	var eye := MeshInstance3D.new()
	eye.mesh = spark_mesh(1.1, Defs.BLOOD_C)
	root.add_child(eye)
	var pupil := MeshInstance3D.new()
	pupil.mesh = spark_mesh(0.45, Color(1.0, 0.85, 0.6))
	root.add_child(pupil)
	var ring := decal("ring", Vector2(2.0, 2.0), Color(Defs.BLOOD_C, 0.9))
	ring.position.y = -root.position.y
	root.add_child(ring)
	return root

## Taunted: a red "!" over the head (it must go and hit its taunter) and an angry ring.
static func taunt_sigil(h: float) -> Node3D:
	var root := Node3D.new()
	root.position.y = h + 0.75
	var mat: Material = _shared("taunt_mat", func() -> Resource: return emissive(Defs.TAUNT_C, 4.0, 0.95))
	var bar := MeshInstance3D.new()
	bar.mesh = _shared("taunt_bar", func() -> Resource:
		var b := BoxMesh.new()
		b.size = Vector3(0.14, 0.46, 0.14)
		return b)
	bar.material_override = mat
	bar.position.y = 0.18
	bar.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(bar)
	var dot := MeshInstance3D.new()
	dot.mesh = _shared("taunt_dot", func() -> Resource:
		var b := BoxMesh.new()
		b.size = Vector3(0.15, 0.15, 0.15)
		return b)
	dot.material_override = mat
	dot.position.y = -0.18
	dot.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(dot)
	var glow := MeshInstance3D.new()
	glow.mesh = spark_mesh(1.2, Defs.TAUNT_C)
	root.add_child(glow)
	var ring := decal("ring", Vector2(2.2, 2.2), Color(Defs.TAUNT_C, 0.95))
	ring.position.y = -root.position.y
	root.add_child(ring)
	return root

## Hexed: a green swirl of motes round a shrunken critter and a sickly ground ring.
static func hex_swirl(h: float) -> Node3D:
	var root := Node3D.new()
	root.add_child(decal("ring", Vector2(1.8, 1.8), Color(Defs.HEX_C, 0.9)))
	var p := _motes(Defs.HEX_C, 20, 0.9, 0.18, 0.7, 1.2)
	p.position.y = 0.3
	root.add_child(p)
	var leaf := MeshInstance3D.new()
	leaf.mesh = spark_mesh(0.8, Defs.HEX_C.lightened(0.2))
	leaf.position.y = h * 0.6 + 0.4
	root.add_child(leaf)
	return root

## Hallowed Grave: a golden halo above the head and light rising round the body (it
## cannot die while it lasts).
static func grave_halo(h: float) -> Node3D:
	var root := Node3D.new()
	var halo := MeshInstance3D.new()
	halo.mesh = _shared("grave_torus", func() -> Resource:
		var t := TorusMesh.new()
		t.inner_radius = 0.34
		t.outer_radius = 0.42
		t.rings = 6
		t.ring_segments = 20
		return t)
	halo.material_override = _shared("grave_mat", func() -> Resource: return emissive(Defs.GRAVE_C, 3.5, 0.9))
	halo.position.y = h + 0.55
	halo.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(halo)
	root.add_child(decal("ring", Vector2(2.4, 2.4), Color(Defs.GRAVE_C, 0.85)))
	var p := _motes(Defs.GRAVE_C, 22, 1.1, 0.16, 0.6, 2.0)
	p.position.y = 0.2
	root.add_child(p)
	return root

## Poison bubbles rising off a unit (damage over time).
static func poison_bubbles(h: float) -> Node3D:
	var p := _motes(Defs.POISON_C, 14, 1.0, 0.18, h * 0.3, 1.0)
	p.position.y = h * 0.45
	return p

## A red aura and embers (God's Strength, Battle Fervor frenzy).
static func rage_aura(h: float, strong: bool) -> Node3D:
	var root := Node3D.new()
	if strong:
		root.add_child(decal("area", Vector2(2.4, 2.4), Color(Defs.BLOOD_C, 0.7)))
	var p := _motes(Defs.BLOOD_C.lightened(0.2), 22 if strong else 12, 0.7, 0.22, h * 0.35, 1.6)
	p.position.y = h * 0.4
	root.add_child(p)
	return root

## Stone plates orbiting the waist (Craggy Exterior armour).
static func stone_skin(h: float) -> Node3D:
	var root := Node3D.new()
	root.position.y = h * 0.45
	var mat := _shared("stone_mat", func() -> Resource:
		var m := StandardMaterial3D.new()
		m.albedo_color = Defs.STONE_C.darkened(0.2)
		m.emission_enabled = true
		m.emission = Color(1.0, 0.7, 0.3)
		m.emission_energy_multiplier = 0.25
		m.roughness = 0.95
		return m)
	var bm := _shared("stone_box", func() -> Resource:
		var b := BoxMesh.new()
		b.size = Vector3(0.28, 0.2, 0.18)
		return b)
	for k in 5:
		var rock := MeshInstance3D.new()
		rock.mesh = bm
		rock.material_override = mat
		var a := TAU * k / 5.0
		rock.position = Vector3(cos(a) * 0.85, sin(k * 1.3) * 0.25, sin(a) * 0.85)
		rock.rotation = Vector3(k * 0.7, a, k * 0.4)
		root.add_child(rock)
	return root

## Rose glass shards drifting round a unit inside Refraction (it takes more damage).
static func frail_shards(h: float) -> Node3D:
	var root := Node3D.new()
	root.add_child(decal("ring", Vector2(1.8, 1.8), Color(Defs.GLASS_C, 0.85)))
	var p := _motes(Defs.GLASS_C.lightened(0.2), 12, 0.9, 0.16, h * 0.3, 0.6)
	p.position.y = h * 0.5
	root.add_child(p)
	return root

## Embers streaming off a hero whose attacks cleave.
static func cleave_embers(h: float) -> Node3D:
	var root := Node3D.new()
	root.add_child(decal("ring", Vector2(2.6, 2.6), Color(1.0, 0.55, 0.25, 0.8)))
	var p := _motes(Color(1.0, 0.62, 0.3), 18, 0.6, 0.2, h * 0.4, 1.4)
	p.position.y = h * 0.5
	root.add_child(p)
	return root

## Green drips off the weapons (Venom Edge).
static func venom_drip(h: float) -> Node3D:
	var p := _motes(Defs.POISON_C, 10, 0.6, 0.12, 0.45, -0.6)
	p.position.y = h * 0.5
	return p

## Reusable subtle slowly rotating ground aura halo helper under aura carriers
## (supports one or multiple aura colors simultaneously; call tick_aura(node, dt) each frame).
static func aura_rings(color_list: Array, radius_m := 2.4) -> Node3D:
	var root := Node3D.new()
	var n := maxi(color_list.size(), 1)
	for i in n:
		var col: Color = color_list[i] if i < color_list.size() else Defs.GOLD
		var scale_f := 1.0 + float(i) * 0.18
		var outer := decal("rune_ring", Vector2(radius_m * 2.0 * scale_f, radius_m * 2.0 * scale_f), Color(col, 0.44))
		outer.set_meta("aura_spin", 0.35 if i % 2 == 0 else -0.28)
		root.add_child(outer)
		if i == 0:
			var inner := decal("ring", Vector2(radius_m * 1.65, radius_m * 1.65), Color(col.lightened(0.2), 0.32))
			inner.set_meta("aura_spin", -0.2)
			root.add_child(inner)
	return root

static func tick_aura(node: Node3D, dt: float) -> void:
	if node == null or not node.visible:
		return
	for c in node.get_children():
		if c is Node3D and c.has_meta("aura_spin"):
			(c as Node3D).rotation.y += float(c.get_meta("aura_spin")) * dt

## Golden amber glowing hexagonal/runic dome shield helper for fortified towers, cores
## or creeps. All meshes and materials are cached in _res and prewarmed in warm_up().
static func fortify_dome(h: float, color := Color(1.0, 0.78, 0.25)) -> Node3D:
	var root := Node3D.new()
	var ckey := color.to_html()
	var shell := MeshInstance3D.new()
	shell.mesh = _shared("fortify_dome_mesh", func() -> Resource:
		var s := SphereMesh.new()
		s.radius = 0.72
		s.height = 1.44
		s.radial_segments = 24
		s.rings = 12
		return s)
	shell.scale = Vector3.ONE * h
	shell.position.y = h * 0.45
	shell.material_override = _shared("fortify_fresnel|" + ckey, func() -> Resource:
		var mat := ShaderMaterial.new()
		mat.shader = load("res://shaders/bubble.gdshader")
		mat.set_shader_parameter("tint", Color(color, 1.0))
		return mat)
	shell.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(shell)
	var hex := MeshInstance3D.new()
	hex.mesh = _shared("fortify_hex_mesh", func() -> Resource:
		var s := SphereMesh.new()
		s.radius = 0.74
		s.height = 1.48
		s.radial_segments = 20
		s.rings = 10
		return s)
	hex.scale = Vector3.ONE * h
	hex.position.y = h * 0.45
	hex.material_override = _shared("fortify_hex_mat|" + ckey, func() -> Resource:
		var m := StandardMaterial3D.new()
		m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
		m.depth_draw_mode = BaseMaterial3D.DEPTH_DRAW_DISABLED
		m.cull_mode = BaseMaterial3D.CULL_BACK
		m.albedo_texture = disc_texture("hex_dome")
		m.albedo_color = Color(color.lightened(0.15), 0.58)
		m.uv1_scale = Vector3(3.0, 2.0, 1.0)
		return m)
	hex.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	hex.set_meta("aura_spin", 0.35)
	root.add_child(hex)
	var base_ring := decal("rune_ring", Vector2(h * 1.65, h * 1.65), Color(color.lightened(0.15), 0.85))
	base_ring.set_meta("aura_spin", -0.45)
	root.add_child(base_ring)
	return root

## A one-shot spark burst of `color` (its process material is its own: callers may tune it).
static func _particles(color: Color, amount: int, life: float, size: float) -> GPUParticles3D:
	return _emitter(amount, life, size, _process_material(color))

static func _emitter(amount: int, life: float, size: float, pm: Material) -> GPUParticles3D:
	var p := GPUParticles3D.new()
	p.amount = amount
	p.lifetime = life
	p.one_shot = true
	p.explosiveness = 0.92
	p.local_coords = false
	p.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	p.visibility_aabb = AABB(Vector3(-8, -4, -8), Vector3(16, 14, 16))
	p.process_material = pm
	p.draw_pass_1 = spark_mesh(size)
	return p

static func _process_material(color: Color) -> ParticleProcessMaterial:
	var pm := ParticleProcessMaterial.new()
	pm.direction = Vector3.UP
	pm.spread = 180.0
	pm.initial_velocity_min = 2.0
	pm.initial_velocity_max = 5.0
	pm.gravity = Vector3(0, -6, 0)
	pm.damping_min = 1.0
	pm.damping_max = 3.0
	pm.scale_min = 0.6
	pm.scale_max = 1.2
	pm.color_ramp = _ramp()
	pm.color = color
	return pm

# ------------------------------------------------------------------ setup

func setup(w: World, u: UnitLayer) -> void:
	world = w
	units = u
	_lock_beam = MeshInstance3D.new()
	var cyl := CylinderMesh.new()
	cyl.top_radius = 0.05
	cyl.bottom_radius = 0.05
	cyl.height = 1.0
	cyl.radial_segments = 6
	_lock_beam.mesh = cyl
	_lock_beam.material_override = emissive(Defs.TEAM[1], 4.0, 0.85)
	_lock_beam.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_lock_beam.visible = false
	add_child(_lock_beam)
	_lock_orb = MeshInstance3D.new()
	_lock_orb.mesh = spark_mesh(0.9, Color(1.0, 0.6, 0.3))
	_lock_orb.visible = false
	add_child(_lock_orb)
	_range_ring = decal("ring", Vector2.ONE, Color(1, 1, 1, 0.6))
	_range_ring.visible = false
	add_child(_range_ring)
	_aim_area = decal("area", Vector2.ONE, Color(1, 1, 1, 0.8))
	_aim_range = decal("ring", Vector2.ONE, Color(1, 1, 1, 0.35))
	_aim_line = decal("line", Vector2.ONE, Color(1, 1, 1, 0.8))
	for d in [_aim_area, _aim_range, _aim_line]:
		d.visible = false
		add_child(d)
	_aim_cone = decal("cone", Vector2.ONE, Color(1, 1, 1, 0.8))
	_aim_target = decal("ring", Vector2(1.6, 1.6), Color(1, 1, 1, 0.9))
	_aim_walk = decal("line", Vector2.ONE, Color(1, 1, 1, 0.6))
	_aim_stand = decal("ring", Vector2(1.4, 1.4), Color(1, 1, 1, 0.8))
	for d in [_aim_cone, _aim_target, _aim_walk, _aim_stand]:
		d.visible = false
		add_child(d)
	_click = decal("ring", Vector2(1.2, 1.2), Defs.GOLD)
	_click.visible = false
	add_child(_click)
	for k in 2:
		var ring := decal("ring", Vector2.ONE, Color(Defs.BLOOD_C, 0.7))
		var tether := decal("line", Vector2.ONE, Color(Defs.BLOOD_C, 0.8))
		for d in [ring, tether]:
			d.visible = false
			add_child(d)
		_leash_rings.append(ring)
		_tethers.append(tether)
	# warm the particle pipeline so the first fight does not hitch
	for preset in ["hit", "hit_melee", "crit_streak", "embers", "level", "dust", "warp_streak"]:
		_pool(preset)

## Loading warm-up: fire every effect path once around sim point `at` (in front of the
## camera, behind the loading card) so its meshes, materials and particle pipelines are
## built and compiled before the match instead of in the first fight. Returns nodes the
## caller frees when the warm-up frames are done; spells clean themselves up.
func warm_up(at: Vector2) -> Array:
	var made: Array = []
	var to := at + Vector2(240, -120)
	for h in Defs.HEROES.size():
		for s in 4:
			spell(s + 1, h % 2, at, to, 200.0, 1.0, h, s)
	spell(5, 0, at, to, 0.0, 0.5, -1, -1)
	spell(6, 1, at, to, 40.0, 0.2, -1, -1)
	spell(6, 0, at, to, 120.0, 0.6, -1, -1)
	for k in range(7, 25):
		for h in [0, 5]:
			spell(k, h % 2, at, to, 220.0, 1.4, h, k % 4)
	# the reworked kits' own looks: Light Strike Array's ring of fire, a Storm Hammer
	# area stun, Malvessa's hex seal, the Duel arena, a Shardstrike
	spell(16, 0, at, to, 225.0, 0.5, 5, 2)
	spell(7, 0, to, to, 255.0, 0.5, 1, 2)
	spell(9, 0, to, to, 40.0, 0.6, 8, 1)
	spell(4, 0, at, to, 0.0, 3.0, 11, 3)
	spell(24, 0, to, to, 175.0, 0.5, 12, 0)
	for preset in ["hit", "hit_melee", "crit_streak", "embers", "level", "dust", "warp_streak"]:
		burst(preset, world.at(at.x, at.y, 1.0))
	# warm shockwaves, warp rings, core flash, crit sparks and level-up pillar
	_shockwave(world.at(at.x, at.y), 3.0, Defs.GOLD, 0.5, true)
	_core_flash(world.at(at.x, at.y, 1.2), Color.WHITE, 1.6, 0.2)
	warp_rings(world.at(at.x, at.y), world.at(to.x, to.y), Defs.TEAM[0])
	blink_warp(world.at(at.x, at.y), world.at(to.x, to.y))
	hit_spark(world.at(at.x, at.y, 1.0), true, Defs.GOLD, true)
	var lp_outer := MeshInstance3D.new()
	lp_outer.mesh = _shared("level_pillar_outer", func() -> Resource:
		var cyl := CylinderMesh.new()
		cyl.top_radius = 0.28
		cyl.bottom_radius = 0.82
		cyl.height = 3.8
		cyl.cap_top = false
		cyl.cap_bottom = false
		return cyl)
	lp_outer.material_override = emissive(Defs.GOLD, 2.0, 0.28)
	add_child(lp_outer)
	lp_outer.global_position = world.at(at.x, at.y, 1.9)
	made.append(lp_outer)
	var lp_core := MeshInstance3D.new()
	lp_core.mesh = _shared("level_pillar_core", func() -> Resource:
		var cyl := CylinderMesh.new()
		cyl.top_radius = 0.1
		cyl.bottom_radius = 0.34
		cyl.height = 4.6
		cyl.cap_top = false
		cyl.cap_bottom = false
		return cyl)
	lp_core.material_override = emissive(Color(1.0, 0.96, 0.8), 3.2, 0.42)
	add_child(lp_core)
	lp_core.global_position = world.at(at.x, at.y, 2.3)
	made.append(lp_core)
	for look in ["arrow", "bolt", "orb", "hex"]:
		var p := _make_proj(look)
		if p.get_parent() == null:
			add_child(p)
		p.global_position = world.at(at.x, at.y, 1.5)
		made.append(p)
	for spec: Array in [[18, 3, 0], [10, 5, 0], [10, 9, 1], [12, 4, 3], [12, 8, 0], [7, 1, 2], [0, 4, 1], [7, 10, 0]]:
		var m := _make_missile(spec[0], spec[1], spec[2])
		m.visible = true
		m.global_position = world.at(at.x, at.y, 1.6)
		made.append(m)
	for kind in [10, 11, 18, 19, 20, 22, 23, 24]:
		var z := PackedFloat32Array([at.x, at.y, to.x, to.y, 220.0, 0, kind, 2.0, -1, -1, 0, 6])
		made.append(_make_zone(z, 0))
	# Refraction: Vitrael's field (a chill-field zone drawn as rose glass)
	made.append(_make_zone(PackedFloat32Array([at.x, at.y, at.x, at.y, 275.0, 0, 20, 2.0, -1, -1, 0, 12]), 0))
	var h := 2.2
	for n: Node3D in [shield_bubble(h), stun_stars(h), haste_wisps(h), slow_frost(h), root_vines(h),
			silence_sigil(h), channel_glow(h, Defs.GOLD), mark_sigil(h), poison_bubbles(h),
			rage_aura(h, true), rage_aura(h, false), stone_skin(h), venom_drip(h), frail_shards(h),
			cleave_embers(h), taunt_sigil(h), hex_swirl(h), grave_halo(h),
			aura_rings([Color(0.92, 0.30, 0.32), Defs.GOLD, Color(0.38, 0.85, 0.92)]), fortify_dome(h)]:
		add_child(n)
		n.global_position = world.at(at.x, at.y)
		if n is GPUParticles3D:
			(n as GPUParticles3D).emitting = true
		made.append(n)
	return made

## Drop every transient effect (spells in flight, rings, flashes) and stop the particle
## pools: the end of the loading warm-up.
func clear_transient() -> void:
	for e in _live + _live_sim:
		if is_instance_valid(e[0]):
			(e[0] as Node).queue_free()
	_live.clear()
	_live_sim.clear()
	for preset in _pools:
		for p in _pools[preset]:
			(p as GPUParticles3D).emitting = false

# ------------------------------------------------------------------ per frame

func update(dt: float, proj: PackedFloat32Array, alpha: float, cur: PackedFloat32Array, bridge: SimBridge, show_range: bool, counter := PackedFloat32Array()) -> void:
	var t := Perf.start()
	_draw_projectiles(proj, alpha)
	Perf.add_since("fx/projectiles", t)
	t = Perf.start()
	_draw_zones(bridge.zones(), cur, alpha, dt)
	Perf.add_since("fx/zones", t)
	t = Perf.start()
	_draw_missiles(bridge.missiles(), alpha, dt)
	Perf.add_since("fx/missiles", t)
	t = Perf.start()
	_tick_live(dt)
	Perf.add_since("fx/live", t)
	_draw_lock(cur, bridge)
	_draw_ranges(cur, show_range)
	_draw_binds(counter)
	_click_t += dt
	if _click_t < 0.5:
		var k := _click_t / 0.5
		_click.visible = true
		var s := 0.6 + 1.2 * (1.0 - k)
		_click.size = Vector3(s, 4.0, s)
		_click.modulate.a = 1.0 - k
	else:
		_click.visible = false

func click_marker(at: Vector3, attack: bool) -> void:
	_click.position = at
	_click.modulate = Defs.TEAM[1] if attack else Color(0.6, 1.0, 0.6)
	_click_t = 0.0

func _make_proj(look: String) -> Node3D:
	var root := Node3D.new()
	root.set_meta("look", look)
	match look:
		"arrow":
			var shaft := MeshInstance3D.new()
			var box := BoxMesh.new()
			box.size = Vector3(0.05, 0.05, 0.9)
			shaft.mesh = box
			var mat := StandardMaterial3D.new()
			mat.albedo_color = Color(0.85, 0.75, 0.55)
			mat.emission_enabled = true
			mat.emission = Color(1.0, 0.95, 0.75)
			mat.emission_energy_multiplier = 0.6
			shaft.material_override = mat
			root.add_child(shaft)
			var trail := MeshInstance3D.new()
			var cap := CapsuleMesh.new()
			cap.radius = 0.06
			cap.height = 1.6
			cap.radial_segments = 6
			cap.rings = 2
			trail.mesh = cap
			trail.rotation.x = PI * 0.5
			trail.position.z = -0.7
			trail.material_override = emissive(Color(0.8, 1.0, 0.85), 1.5, 0.35)
			trail.name = "Trail"
			root.add_child(trail)
		"bolt", "orb", "hex":
			var core := MeshInstance3D.new()
			core.mesh = spark_mesh(0.9 if look == "bolt" else 0.6)
			core.name = "Core"
			root.add_child(core)
			var halo := MeshInstance3D.new()
			halo.mesh = spark_mesh(1.8 if look == "bolt" else 1.1)
			halo.name = "Halo"
			root.add_child(halo)
			var trail := MeshInstance3D.new()
			var cap := CapsuleMesh.new()
			cap.radius = 0.14 if look == "bolt" else 0.1
			cap.height = 2.2 if look == "bolt" else 1.4
			cap.radial_segments = 6
			cap.rings = 2
			trail.mesh = cap
			trail.rotation.x = PI * 0.5
			trail.position.z = -cap.height * 0.45
			trail.name = "Trail"
			root.add_child(trail)
			if look == "bolt":
				var l := OmniLight3D.new()
				l.omni_range = 5.0
				l.light_energy = 1.5
				l.name = "Light"
				l.visible = world != null and world.quality == "high"
				root.add_child(l)
	root.visible = false
	add_child(root)
	return root

## Shots of the jungle's ranged creatures: the Hollow Shaman's marsh light, the Shard
## Sprite's frost and the Elder Drake's fire (by sim::NEUTRALS index).
const WILD_SHOT := {2: Color(0.78, 0.95, 0.45), 4: Color(0.65, 0.88, 1.0), 5: Color(1.0, 0.52, 0.2)}

func _color_for(look: String, kind: int, hero: int, team: int) -> Color:
	if kind == Defs.K_NEUTRAL:
		return WILD_SHOT.get(hero, Color(0.95, 0.8, 0.5))
	match look:
		"bolt": return Defs.TEAM[team].lightened(0.25)
		"hex": return Color(0.75, 0.45, 1.0)
		"orb":
			if hero >= 0:
				return Defs.ACCENT[hero % Defs.ACCENT.size()].lightened(0.2)
	return Color(1, 0.95, 0.8)

func _draw_projectiles(proj: PackedFloat32Array, alpha: float) -> void:
	_proj_frame += 1
	var frame := _proj_frame
	var n := proj.size() / Defs.P_STRIDE
	for i in n:
		var b := i * Defs.P_STRIDE
		var kind := int(proj[b + 5])
		var hero := int(proj[b + 6])
		var team := int(proj[b + 4])
		var look := _proj_look_of(kind, hero, team)
		var pos := Vector2(proj[b], proj[b + 1])
		var tgt := Vector2(proj[b + 2], proj[b + 3])
		var speed := proj[b + 7]
		var to := tgt - pos
		var dist := to.length()
		var dir := to / maxf(dist, 0.001)
		# units draw between the previous and current tick; keep projectiles in step
		pos -= dir * speed * Defs.TICK * (1.0 - alpha)
		dist = pos.distance_to(tgt)
		var key := int(proj[b + 8]) * 1000 + int(proj[b + 9])
		var tot: Vector2 = _proj_total.get(key, Vector2(-1.0, -9.0))
		if tot.y < frame - 1:
			tot.x = maxf(dist, 1.0)  # a new shot (this pair was not in flight last frame)
		tot.y = frame
		_proj_total[key] = tot
		var total := tot.x
		var k := clampf(1.0 - dist / total, 0.0, 1.0)
		var src_v := units.view(int(proj[b + 8]))
		var tgt_v := units.view(int(proj[b + 9]))
		var h0 := 1.6
		if src_v and (kind == Defs.K_TOWER or kind == Defs.K_CORE):
			h0 = src_v.crystal_height()
		elif src_v:
			h0 = src_v.height * 0.62
		elif kind == Defs.K_TOWER or kind == Defs.K_CORE:
			h0 = 7.0
		var h1 := tgt_v.height * 0.55 if tgt_v else 1.2
		var arc := sin(k * PI) * minf(total * S * 0.08, 1.5) if look == 0 else 0.0
		var y := world.height(pos.x, pos.y) + lerpf(h0, h1, k) + arc
		var idx := -1
		for c in _proj_nodes.size():
			if _proj_look[c] == look and _proj_stamp[c] != frame:
				idx = c
				break
		if idx < 0:
			var t0 := Perf.start()
			_proj_nodes.append(_make_proj(LOOKS[look]))
			_proj_look.append(look)
			_proj_stamp.append(0)
			_proj_col.append(Color(-1, -1, -1))
			idx = _proj_nodes.size() - 1
			Perf.add_since("new:projectile", t0)
		_proj_stamp[idx] = frame
		var node := _proj_nodes[idx]
		node.visible = true
		var p3 := Vector3(pos.x * S, y, pos.y * S)
		var t3 := Vector3(tgt.x * S, world.height(tgt.x, tgt.y) + h1, tgt.y * S)
		var fwd := t3 - p3
		if fwd.length() > 0.01:
			node.look_at_from_position(p3, p3 - fwd.normalized(), Vector3.UP)
		else:
			node.position = p3
		var col := _color_for(LOOKS[look], kind, hero, team)
		if _proj_col[idx] != col:
			_proj_col[idx] = col
			_paint_proj(node, look, col)
	for c in _proj_nodes.size():
		if _proj_stamp[c] != frame and _proj_nodes[c].visible:
			_proj_nodes[c].visible = false
	if frame % 60 == 0:
		for key: int in _proj_total.keys():
			if (_proj_total[key] as Vector2).y < frame - 2:
				_proj_total.erase(key)

static func _proj_look_of(kind: int, hero: int, team: int) -> int:
	match kind:
		Defs.K_TOWER, Defs.K_CORE:
			return 1
		Defs.K_RANGED:
			return 0 if team == 0 else 3
		Defs.K_HERO:
			return 0 if hero == 0 or hero == 6 or hero == 9 else 2
		Defs.K_NEUTRAL:
			# the Shard Sprite throws a bolt, the Shaman and the Drake an orb
			return 1 if hero == 4 else 2
	return 2

## Colour a projectile view (only when its colour changes, not every frame).
func _paint_proj(node: Node3D, look: int, col: Color) -> void:
	var core := node.get_node_or_null("Core") as MeshInstance3D
	if core:
		core.material_override = glow_material(col.lightened(0.5))
	var halo := node.get_node_or_null("Halo") as MeshInstance3D
	if halo:
		halo.material_override = glow_material(Color(col, 0.6))
	var trail := node.get_node_or_null("Trail") as MeshInstance3D
	if trail and look != 0:
		if trail.material_override == null:
			trail.material_override = emissive(col, 2.5, 0.45)
		(trail.material_override as StandardMaterial3D).albedo_color = Color(col, 0.45)
		(trail.material_override as StandardMaterial3D).emission = col
	var l := node.get_node_or_null("Light") as OmniLight3D
	if l:
		l.light_color = col

# ------------------------------------------------------------------ bursts

func _pool(preset: String) -> GPUParticles3D:
	if not _pools.has(preset):
		_pools[preset] = []
	var list: Array = _pools[preset]
	for p in list:
		if not (p as GPUParticles3D).emitting:
			return p
	if list.size() >= 24:
		return list[0]
	var p := _make_preset(preset)
	add_child(p)
	list.append(p)
	return p

func _make_preset(preset: String) -> GPUParticles3D:
	var p: GPUParticles3D
	match preset:
		"hit":
			p = _particles(Color(1.0, 0.85, 0.55), 40, 0.34, 0.3)
			var pm := p.process_material as ParticleProcessMaterial
			pm.particle_flag_align_y = true
			pm.initial_velocity_min = 3.2
			pm.initial_velocity_max = 7.2
			pm.damping_min = 2.0
			pm.damping_max = 4.5
			p.draw_pass_1 = streak_mesh(0.14, 0.72)
		"hit_melee":
			p = _particles(Color(1.0, 0.95, 0.85), 48, 0.28, 0.28)
			var pm := p.process_material as ParticleProcessMaterial
			pm.particle_flag_align_y = true
			pm.initial_velocity_min = 4.2
			pm.initial_velocity_max = 9.5
			pm.damping_min = 2.5
			pm.damping_max = 5.0
			p.draw_pass_1 = streak_mesh(0.16, 0.92)
		"crit_streak":
			p = _particles(Color(1.0, 0.88, 0.45), 56, 0.4, 0.36)
			var pm := p.process_material as ParticleProcessMaterial
			pm.particle_flag_align_y = true
			pm.initial_velocity_min = 5.5
			pm.initial_velocity_max = 12.5
			pm.gravity = Vector3(0, -4.5, 0)
			pm.damping_min = 2.0
			pm.damping_max = 4.5
			p.draw_pass_1 = streak_mesh(0.22, 1.35)
		"embers":
			p = _particles(Color(1.0, 0.78, 0.4), 48, 1.15, 0.22)
			var pm := p.process_material as ParticleProcessMaterial
			pm.direction = Vector3.UP
			pm.spread = 48.0
			pm.initial_velocity_min = 0.8
			pm.initial_velocity_max = 2.6
			pm.gravity = Vector3(0, 0.55, 0)
			pm.damping_min = 0.6
			pm.damping_max = 1.4
			pm.scale_min = 0.45
			pm.scale_max = 1.05
			p.explosiveness = 0.72
		"warp_streak":
			p = _particles(Color(0.65, 0.92, 1.0), 36, 0.45, 0.28)
			var pm := p.process_material as ParticleProcessMaterial
			pm.particle_flag_align_y = true
			pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_RING
			pm.emission_ring_axis = Vector3.UP
			pm.emission_ring_radius = 1.0
			pm.emission_ring_inner_radius = 0.65
			pm.emission_ring_height = 0.25
			pm.direction = Vector3.UP
			pm.spread = 16.0
			pm.initial_velocity_min = 3.0
			pm.initial_velocity_max = 7.0
			pm.gravity = Vector3(0, 1.2, 0)
			p.draw_pass_1 = streak_mesh(0.14, 1.05)
		"level":
			p = _particles(Defs.GOLD.lightened(0.3), 68, 1.25, 0.32)
			var pm := p.process_material as ParticleProcessMaterial
			pm.particle_flag_align_y = true
			pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_RING
			pm.emission_ring_axis = Vector3.UP
			pm.emission_ring_radius = 1.25
			pm.emission_ring_inner_radius = 0.85
			pm.emission_ring_height = 0.15
			pm.direction = Vector3.UP
			pm.spread = 10.0
			pm.initial_velocity_min = 3.2
			pm.initial_velocity_max = 6.2
			pm.tangential_accel_min = 5.0
			pm.tangential_accel_max = 8.0
			pm.radial_accel_min = -1.4
			pm.radial_accel_max = -0.4
			pm.gravity = Vector3(0, -1.0, 0)
			p.draw_pass_1 = streak_mesh(0.14, 0.72)
		"dust":
			p = _particles(Color(0.75, 0.68, 0.55, 0.7), 40, 1.0, 0.9)
			var pm := p.process_material as ParticleProcessMaterial
			pm.initial_velocity_min = 1.0
			pm.initial_velocity_max = 3.5
			pm.gravity = Vector3(0, 0.4, 0)
			pm.direction = Vector3(0, 0.3, 0)
			pm.spread = 90.0
			p.draw_pass_1 = QuadMesh.new()
			(p.draw_pass_1 as QuadMesh).size = Vector2(1.1, 1.1)
			var mat := glow_material(Color(1, 1, 1, 1))
			var dm := mat.duplicate() as StandardMaterial3D
			dm.blend_mode = BaseMaterial3D.BLEND_MODE_MIX
			(p.draw_pass_1 as QuadMesh).material = dm
		_:
			p = _particles(Color.WHITE, 30, 0.7, 0.35)
	return p

func burst(preset: String, at: Vector3, color := Color(-1, 0, 0), amount := -1, radius := 0.0) -> void:
	var p := _pool(preset)
	var pm := p.process_material as ParticleProcessMaterial
	if not p.has_meta("color"):
		p.set_meta("color", pm.color)
		p.set_meta("shape", pm.emission_shape)
		p.set_meta("max", p.amount)
	pm.color = color if color.r >= 0.0 else p.get_meta("color")
	if radius > 0.0:
		pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
		pm.emission_sphere_radius = radius
	else:
		pm.emission_shape = p.get_meta("shape")
	# amount_ratio avoids reallocating the particle buffers
	var mx: int = p.get_meta("max")
	p.amount_ratio = clampf(float(amount) / mx, 0.05, 1.0) if amount > 0 else 1.0
	p.global_position = at
	p.restart()
	p.emitting = true

func hit_spark(at: Vector3, melee: bool, color := Color(-1, 0, 0), crit := false) -> void:
	var c := color if color.r >= 0.0 else (Color(1.0, 0.88, 0.45) if crit else Color(1.0, 0.92, 0.75))
	if crit:
		_core_flash(at, c.lightened(0.45), 1.45, 0.16)
		burst("crit_streak", at, c, 24)
		burst("embers", at, c.lightened(0.2), 10, 0.4)
		return
	_core_flash(at, c.lightened(0.4), 0.72 if melee else 0.58, 0.11)
	burst("hit_melee" if melee else "hit", at, color, 16 if melee else 12)

## Bright additive billboard pop at impact center (zero material allocation, uses cached spark_mesh).
func _core_flash(at: Vector3, color: Color, size := 1.2, life := 0.16) -> void:
	var m := MeshInstance3D.new()
	m.mesh = spark_mesh(1.0, color)
	m.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(m)
	m.global_position = at
	m.scale = Vector3.ONE * (size * 0.45)
	_live.append([m, 0.0, life, "core_flash", size])

## Expanding shockwave ground ring + shockwave distortion disc (+ 3D shockwave ring when heavy).
func _shockwave(at: Vector3, radius_m: float, color: Color, life := 0.5, heavy := false) -> void:
	_ring(at, radius_m * 1.15, Color(color.lightened(0.25), 0.95), life, "shockwave", true)
	var disc := decal("shock_disc", Vector2(radius_m * 2.0, radius_m * 2.0), Color(color, 0.58 if heavy else 0.42))
	add_child(disc)
	disc.global_position = at
	_live.append([disc, 0.0, life * 1.15, "shock_disc", radius_m * 2.2])
	if heavy:
		var t := MeshInstance3D.new()
		t.mesh = _shared("shock_torus", func() -> Resource:
			var tm := TorusMesh.new()
			tm.inner_radius = 0.84
			tm.outer_radius = 1.0
			tm.rings = 32
			tm.ring_segments = 6
			return tm)
		t.material_override = emissive(color.lightened(0.25), 3.0, 0.65)
		t.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(t)
		t.global_position = at + Vector3(0, 0.3, 0)
		t.scale = Vector3(0.3, 0.8, 0.3)
		_live.append([t, 0.0, life * 0.85, "shock_torus", [radius_m * 1.1, 0.65]])

## Multi-layered combat burst: bright core flash + directional velocity-aligned sparks + rising motes.
func _impact_burst(at: Vector3, color: Color, radius_m := 1.0, heavy := false, linger_col := Color(-1, 0, 0)) -> void:
	var lc := linger_col if linger_col.r >= 0.0 else color.lightened(0.25)
	_core_flash(at + Vector3(0, 0.8, 0), color.lightened(0.55), 1.9 if heavy else 1.2, 0.18 if heavy else 0.14)
	burst("crit_streak" if heavy else "hit_melee", at + Vector3(0, 0.7, 0), color, 34 if heavy else 20, radius_m * 0.45)
	burst("embers", at + Vector3(0, 0.4, 0), lc, 22 if heavy else 12, radius_m * 0.55)

## Blink / Step warp departure & arrival rings (subtle cyan/violet/team shimmer).
func warp_rings(from_pos: Vector3, to_pos: Vector3, color := Color(0.55, 0.9, 1.0)) -> void:
	var shimmer := color.lightened(0.2)
	if from_pos.distance_squared_to(to_pos) > 0.25:
		var dep := decal("ring", Vector2(2.8, 2.8), Color(shimmer, 0.85))
		add_child(dep)
		dep.global_position = from_pos
		_live.append([dep, 0.0, 0.35, "close_ring", 2.8])
		var dep_rune := decal("rune_ring", Vector2(2.6, 2.6), Color(color, 0.65))
		add_child(dep_rune)
		dep_rune.global_position = from_pos
		_live.append([dep_rune, 0.0, 0.38, "spin_decal", [2.6, 0.65]])
		_core_flash(from_pos + Vector3(0, 1.0, 0), shimmer, 1.1, 0.16)
		burst("warp_streak", from_pos + Vector3(0, 0.3, 0), shimmer, 18)
	_ring(to_pos, 1.9, Color(shimmer, 0.9), 0.42, "shockwave", true)
	var arr_rune := decal("rune_ring", Vector2(3.0, 3.0), Color(color, 0.75))
	add_child(arr_rune)
	arr_rune.global_position = to_pos
	_live.append([arr_rune, 0.0, 0.48, "spin_decal", [-2.2, 0.75]])
	_core_flash(to_pos + Vector3(0, 1.0, 0), shimmer.lightened(0.25), 1.35, 0.18)
	burst("warp_streak", to_pos + Vector3(0, 0.25, 0), shimmer, 22)

## Blink Dagger arcane cyan-gold departure & arrival warp rings.
func blink_warp(from_pos: Vector3, to_pos: Vector3) -> void:
	warp_rings(from_pos, to_pos, BLINK_WARP_COL)
	if from_pos.distance_squared_to(to_pos) > 0.25:
		_ring(from_pos, 1.3, Color(BLINK_GOLD_COL, 0.85), 0.32, "ring", true)
	_ring(to_pos, 1.5, Color(BLINK_GOLD_COL, 0.9), 0.38, "shockwave", true)
	_core_flash(to_pos + Vector3(0, 1.0, 0), BLINK_GOLD_COL, 1.15, 0.16)

func level_up(v: UnitView) -> void:
	# a hidden unit's view is not drawn: its level-up must not show either (fog of war)
	if not v.is_visible_in_tree():
		return
	var at := v.global_position
	burst("level", at + Vector3(0, 0.2, 0))
	burst("embers", at + Vector3(0, 0.3, 0), Defs.GOLD.lightened(0.25), 26, 0.8)
	_core_flash(at + Vector3(0, 1.4, 0), Color(1.0, 0.96, 0.78), 2.0, 0.28)
	var pillar := MeshInstance3D.new()
	pillar.mesh = _shared("level_pillar_outer", func() -> Resource:
		var cyl := CylinderMesh.new()
		cyl.top_radius = 0.28
		cyl.bottom_radius = 0.82
		cyl.height = 3.8
		cyl.cap_top = false
		cyl.cap_bottom = false
		return cyl)
	pillar.material_override = emissive(Defs.GOLD, 2.0, 0.28)
	pillar.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(pillar)
	pillar.global_position = at + Vector3(0, 1.9, 0)
	_live.append([pillar, 0.0, 0.72, "pillar", 0.28])
	var core := MeshInstance3D.new()
	core.mesh = _shared("level_pillar_core", func() -> Resource:
		var cyl := CylinderMesh.new()
		cyl.top_radius = 0.1
		cyl.bottom_radius = 0.34
		cyl.height = 4.6
		cyl.cap_top = false
		cyl.cap_bottom = false
		return cyl)
	core.material_override = emissive(Color(1.0, 0.96, 0.8), 3.2, 0.42)
	core.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(core)
	core.global_position = at + Vector3(0, 2.3, 0)
	_live.append([core, 0.0, 0.55, "pillar", 0.42])
	var ring := decal("shockwave", Vector2(1, 1), Defs.GOLD)
	add_child(ring)
	ring.global_position = at
	_live.append([ring, 0.0, 0.85, "grow_ring", 5.6])
	var rune := decal("rune_ring", Vector2(4.4, 4.4), Color(Defs.GOLD.lightened(0.2), 0.85))
	add_child(rune)
	rune.global_position = at
	_live.append([rune, 0.0, 0.95, "spin_decal", [2.4, 0.85]])

## Expanding ring / fading decal / flash helpers used by spell recipes.
func _ring(at: Vector3, radius_m: float, color: Color, life: float, kind := "ring", grow := true) -> void:
	var d := decal(kind, Vector2(radius_m * 2.0, radius_m * 2.0), color)
	add_child(d)
	d.global_position = at
	_live.append([d, 0.0, life, "grow_ring" if grow else "fade_decal", radius_m * 2.0])

func _flash(at: Vector3, color: Color, energy: float, rng: float, life: float) -> void:
	var q := world.quality if world else "medium"
	if q == "low":
		return
	if q != "high":
		for e in _live:
			if e[3] == "flash":
				return
		rng = minf(rng, 7.0)
	var l := OmniLight3D.new()
	l.light_color = color
	l.light_energy = energy
	l.omni_range = rng
	add_child(l)
	l.global_position = at
	_live.append([l, 0.0, life, "flash", energy])

func _streak(from: Vector3, to: Vector3, color: Color, life: float, width := 0.25) -> void:
	var m := MeshInstance3D.new()
	var cap: CapsuleMesh = _shared("streak_cap", func() -> Resource:
		var c := CapsuleMesh.new()
		c.radius = 0.1
		c.height = 1.0
		c.radial_segments = 8
		c.rings = 2
		return c)
	m.mesh = cap
	var length := maxf(from.distance_to(to), width * 2.0)
	var rw := width / 0.1
	m.scale = Vector3(rw, length, rw)
	m.material_override = emissive(color, 3.0, 0.6)
	m.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(m)
	var mid := (from + to) * 0.5
	m.global_position = mid
	var dir := (to - from).normalized()
	if dir.length() > 0.01:
		var up := Vector3.UP if absf(dir.y) < 0.95 else Vector3.RIGHT
		m.global_basis = (Basis.looking_at(dir, up) * Basis(Vector3.RIGHT, PI * 0.5)).scaled_local(Vector3(rw, length, rw))
	_live.append([m, 0.0, life, "fade_mesh", 0.6])

func _mover(from: Vector3, to: Vector3, color: Color, life: float, size: float) -> void:
	var m := MeshInstance3D.new()
	m.mesh = spark_mesh(size, color)
	add_child(m)
	m.global_position = from
	_live.append([m, 0.0, life, "move", [from, to]])

func _rain(at: Vector3, radius_m: float, color: Color, life: float, amount: int, from_h: float) -> void:
	var p := _particles(color, amount, 0.45, 0.35)
	p.one_shot = false
	p.explosiveness = 0.0
	var pm := p.process_material as ParticleProcessMaterial
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	pm.emission_box_extents = Vector3(radius_m * 0.75, 0.2, radius_m * 0.75)
	pm.direction = Vector3(0.15, -1, 0.1)
	pm.spread = 5.0
	pm.initial_velocity_min = 22.0
	pm.initial_velocity_max = 28.0
	pm.gravity = Vector3.ZERO
	pm.damping_min = 0.0
	pm.damping_max = 0.0
	var streak := QuadMesh.new()
	streak.size = Vector2(0.12, 1.4)
	streak.material = glow_material(Color.WHITE, false).duplicate()
	(streak.material as StandardMaterial3D).billboard_mode = BaseMaterial3D.BILLBOARD_FIXED_Y
	p.draw_pass_1 = streak
	add_child(p)
	p.global_position = at + Vector3(0, from_h, 0)
	p.emitting = true
	_live.append([p, 0.0, life + 0.5, "emitter", life])

func _tick_live(dt: float) -> void:
	_live = _tick_entries(_live, dt)
	if not _live_sim.is_empty():
		_live_sim = _tick_entries(_live_sim, sim_dt if sim_dt >= 0.0 else dt)

## Move the live effects added since index `from` onto the sim's clock (`_live_sim`).
func _to_sim_clock(from: int) -> void:
	for k in range(from, _live.size()):
		_live_sim.append(_live[k])
	_live.resize(from)

## Age each effect in `list` by `dt` and animate it; returns the ones still running.
func _tick_entries(list: Array, dt: float) -> Array:
	var keep: Array = []
	for e in list:
		var node: Node3D = e[0]
		e[1] += dt
		var t: float = e[1] / e[2]
		if t >= 1.0 or not is_instance_valid(node):
			if is_instance_valid(node):
				node.queue_free()
			continue
		match e[3]:
			"grow_ring":
				var s: float = e[4] * (0.35 + 0.65 * sqrt(t))
				(node as Decal).size = Vector3(s, 4.0, s)
				(node as Decal).modulate.a = 1.0 - t * t
			"fade_decal":
				(node as Decal).modulate.a = (1.0 - t) * minf(t * 8.0, 1.0)
			"flash":
				(node as OmniLight3D).light_energy = e[4] * (1.0 - t) * (1.0 - t)
			"fade_mesh":
				var mat := (node as MeshInstance3D).material_override as StandardMaterial3D
				mat.albedo_color.a = e[4] * (1.0 - t)
				node.scale = Vector3(1.0 - 0.5 * t, 1.0, 1.0 - 0.5 * t)
			"pillar":
				var mat := (node as MeshInstance3D).material_override as StandardMaterial3D
				var base_a: float = e[4] if e[4] is float else 0.25
				mat.albedo_color.a = base_a * (1.0 - t) * (1.0 - t)
				node.scale = Vector3(1.0 + t * 0.6, 1.0 + t * 0.45, 1.0 + t * 0.6)
			"core_flash":
				var sz: float = e[4]
				var k := sin(t * PI) * (1.15 - 0.5 * t)
				node.scale = Vector3.ONE * maxf(sz * k, 0.01)
			"shock_disc":
				var sd: float = e[4] * (0.25 + 0.75 * sqrt(t))
				(node as Decal).size = Vector3(sd, 4.0, sd)
				(node as Decal).modulate.a = 0.55 * (1.0 - t) * (1.0 - t)
			"shock_torus":
				var st_data: Array = e[4]
				var r_now: float = maxf(0.15, float(st_data[0]) * (0.2 + 0.8 * sqrt(t)))
				node.scale = Vector3(r_now, maxf(0.08, 1.0 - t * 0.85), r_now)
				var smat := (node as MeshInstance3D).material_override as StandardMaterial3D
				smat.albedo_color.a = float(st_data[1]) * (1.0 - t) * (1.0 - t)
			"fill_ring":
				var fd: Array = e[4]
				var diam: float = float(fd[0]) * lerpf(0.08, 1.0, t)
				(node as Decal).size = Vector3(diam, 4.0, diam)
				(node as Decal).modulate.a = float(fd[1]) * (0.22 + 0.78 * t)
			"spin_decal":
				var sp: Array = e[4]
				node.rotation.y += float(sp[0]) * dt
				(node as Decal).modulate.a = float(sp[1]) * (0.45 + 0.55 * sin(t * PI))
			"move":
				var ft: Array = e[4]
				node.global_position = (ft[0] as Vector3).lerp(ft[1], t)
			"emitter":
				if e[1] > e[4]:
					(node as GPUParticles3D).emitting = false
			"meteor":
				var ft: Array = e[4]
				node.global_position = (ft[0] as Vector3).lerp(ft[1], t * t)
			"close_ring":
				var s2: float = e[4] * (1.0 - t)
				(node as Decal).size = Vector3(s2, 4.0, s2)
				(node as Decal).modulate.a = 0.4 + 0.6 * t
			"fade_zone":
				for d in node.find_children("*", "Decal", true, false):
					(d as Decal).modulate.a *= 0.9
				for m in node.find_children("*", "MeshInstance3D", true, false):
					if m.has_meta("sink"):  # glass panes sink as their wall goes
						(m as Node3D).position.y -= dt * 3.0
				for l in node.find_children("*", "OmniLight3D", true, false):
					(l as OmniLight3D).light_energy *= 0.9
		keep.append(e)
	return keep

# ------------------------------------------------------------------ spells

## A newly spawned, visibility-approved sim effect: kind, team, from/to, radius, duration, hero, slot.
## `from_seen` masks a concealed caster's beam without hiding its public impact.
func spell(kind: int, team: int, from: Vector2, to: Vector2, radius: float, duration: float, hero: int, slot: int, from_seen := true) -> void:
	var origin := from if from_seen or kind != 19 else to
	var a := world.at(origin.x, origin.y)
	var b := world.at(to.x, to.y)
	var r := radius * S
	var col: Color = Defs.TEAM[team]
	if hero >= 0 and hero < Defs.SPELL_COLORS.size() and slot >= 0:
		col = Defs.SPELL_COLORS[hero][slot]
	elif hero >= 0:
		col = Defs.ACCENT[hero % Defs.ACCENT.size()]
	if kind >= 7:
		_spell_kind(kind, team, a, b, r, duration, col, hero, slot)
		return
	match kind:
		5:  # heal spark on an ally
			burst("level", a + Vector3(0, 0.3, 0), Color(0.5, 1.0, 0.55), 24)
			return
		6:  # death puff (radius = 2x unit radius) or a structure shot landing on the player
			if duration < 0.3:
				_flash(a + Vector3(0, 1.2, 0), Color(1.0, 0.35, 0.25), 4.0, 5.0, 0.25)
				burst("hit_melee", a + Vector3(0, 1.2, 0), Color(1.0, 0.5, 0.35), 20)
				_shake(a, 0.18)
			elif radius >= 90.0:
				for k in 3:
					burst("dust", a + Vector3(randf_range(-1, 1), 0.5 + k, randf_range(-1, 1)), Color(0.7, 0.62, 0.5, 0.8), 40, r * 0.6)
				_shockwave(a, maxf(r * 1.4, 3.6), Color(1.0, 0.72, 0.35), 0.75, true)
				_impact_burst(a, Color(1.0, 0.75, 0.4), maxf(r * 0.8, 1.6), true, Color(1.0, 0.58, 0.25))
				_flash(a + Vector3(0, 3, 0), Color(1.0, 0.7, 0.4), 6.0, 14.0, 0.8)
				if team != Defs.NEUTRAL: # boss death has its own shockwave
					_shake(a, 0.45)
			elif radius >= 50.0:
				burst("dust", a + Vector3(0, 0.4, 0), Color(0.7, 0.65, 0.55, 0.6), 18, 0.5)
				burst("level", a + Vector3(0, 0.3, 0), Color(col, 0.9).lightened(0.3), 30)
			else:
				burst("dust", a + Vector3(0, 0.3, 0), Color(0.65, 0.6, 0.5, 0.45), 8, 0.3)
			return
	if hero == -2:  # delayed landing (Glacial Comet impact)
		_ring(b, r, Color(1.0, 0.6, 0.25), 0.7, "blast", true)
		_shockwave(b, r * 1.15, Color(1.0, 0.78, 0.42), 0.75, true)
		_ring(b, r * 0.9, Color(0.4, 0.25, 0.15, 0.9), 3.0, "cracks", false)
		burst("dust", b + Vector3(0, 0.6, 0), Color(0.9, 0.6, 0.35, 0.8), 40, r * 0.5)
		_impact_burst(b, Color(1.0, 0.72, 0.35), r, true, Color(1.0, 0.5, 0.2))
		_flash(b + Vector3(0, 2, 0), Color(1.0, 0.6, 0.3), 10.0, r * 3.0, 0.7)
		_shake(b, 0.5)
		return
	var key := "%d:%d" % [hero, slot]
	match key:
		"0:0":  # Shackleshot: an arrow trailing a chain (the stun and the shackle follow)
			_mover(a + Vector3(0, 1.4, 0), b + Vector3(0, 1.1, 0), col, maxf(duration, 0.2), 0.8)
			_streak(a + Vector3(0, 1.35, 0), b + Vector3(0, 1.05, 0), Color(0.85, 0.85, 0.8), duration + 0.2, 0.05)
		"0:1":  # Powershot
			var a1 := a + Vector3(0, 1.4, 0)
			var b1 := b + Vector3(0, 1.4, 0)
			_mover(a1, b1, col, duration, 1.0)
			_streak(a1, b1, col, duration + 0.25, 0.12)
			_ring(a + (b - a) * 0.5, (b - a).length() * 0.5, Color(col, 0.0), 0.01)
		"0:2", "1:1":  # Windrun / Warcry
			_ring(a, 1.6, col, 0.5)
			burst("level", a + Vector3(0, 0.2, 0), col, 36)
		"1:2":  # Storm Hammer: a crackle at his hand; the hammer itself flies (missile)
			burst("hit", a + Vector3(0, 1.6, 0), Defs.STUN_C, 18, 0.3)
			_flash(a + Vector3(0, 1.6, 0), Color(0.6, 0.75, 1.0), 3.0, 5.0, 0.2)
		"2:2":  # Frostbite: a shard of ice streaks to the victim and freezes it
			_streak(a + Vector3(0, 1.2, 0), b + Vector3(0, 0.9, 0), Defs.FROST_C, 0.3, 0.1)
			_ring(b, 1.3, Defs.FROST_C, 0.5, "blast")
		"4:1":  # Stifling Dagger: a flick of the wrist (the dagger flies as a missile)
			burst("hit", a + Vector3(0, 1.2, 0), col, 10, 0.2)
		"5:2":  # Light Strike Array: sparks at her hand (the ring of fire is the telegraph)
			burst("hit", a + Vector3(0, 1.4, 0), Defs.FIRE_C, 16, 0.3)
		"7:2":  # Berserker's Call: a red shout ring rolling out and the ground shaking
			_ring(a, r, Defs.TAUNT_C, 0.55, "blast")
			_ring(a, r * 0.65, Color(1.0, 0.85, 0.7, 0.9), 0.4)
			burst("hit_melee", a + Vector3(0, 1.4, 0), Defs.TAUNT_C, 36, 0.8)
			_flash(a + Vector3(0, 1.8, 0), Defs.TAUNT_C, 5.0, r * 2.0, 0.4)
			_shake(a, 0.3)
		"7:3":  # Culling Blade: a heavy red cleave across the victim
			_streak(a + Vector3(0, 1.6, 0), b + Vector3(0, 0.6, 0), Defs.BLOOD_C, 0.3, 0.3)
			burst("hit_melee", b + Vector3(0, 1.0, 0), Defs.BLOOD_C, 44, 0.6)
			_flash(b + Vector3(0, 1.2, 0), Defs.BLOOD_C, 6.0, 7.0, 0.35)
			_shake(b, 0.3)
		"8:1":  # Hex: a green curse flies to the victim (the seal snaps at it)
			_streak(a + Vector3(0, 1.3, 0), b + Vector3(0, 1.0, 0), Defs.HEX_C, 0.3, 0.08)
		"8:2":  # Earth Spike: stone spikes burst up along the line, one after another
			_streak(a + Vector3(0, 0.25, 0), b + Vector3(0, 0.25, 0), Defs.STONE_C, 0.45, r)
			for k in 6:
				var q := a.lerp(b, (k + 0.5) / 6.0)
				burst("dust", q + Vector3(0, 0.4, 0), Color(0.72, 0.62, 0.48, 0.85), 12, r * 0.6)
				_ring(q, r * 1.2, Defs.STONE_C.lightened(0.2), 0.3 + 0.05 * k)
			_shake(a.lerp(b, 0.5), 0.2)
		"9:2":  # Shrapnel: a muzzle flash, then the field (its zone) peppers the ground
			burst("hit_melee", a + Vector3(0, 1.3, 0), Color(1.0, 0.8, 0.45), 18, 0.3)
			_ring(b, r, Color(1.0, 0.7, 0.35, 0.9), 0.5)
		"10:0":  # Magic Missile: a flare at her claws (the bolt is the missile)
			burst("hit", a + Vector3(0, 1.3, 0), col, 18, 0.3)
			_flash(a + Vector3(0, 1.4, 0), col, 3.0, 5.0, 0.2)
		"11:1":  # Press the Attack: a golden flare, the snares burning off
			_ring(a, 1.8, col, 0.5)
			burst("level", a + Vector3(0, 0.3, 0), Color(1.0, 0.85, 0.5), 40)
			_flash(a + Vector3(0, 1.5, 0), Color(1.0, 0.85, 0.5), 3.0, 6.0, 0.4)
		"13:2":  # Hallowed Grave: a beam of gold onto the ally (its halo is a status look)
			_streak(a + Vector3(0, 1.6, 0), b + Vector3(0, 1.2, 0), Defs.GRAVE_C, 0.4, 0.1)
			_ring(b, 1.6, Defs.GRAVE_C, 0.6)
			burst("level", b + Vector3(0, 0.3, 0), Defs.GRAVE_C, 40)
		"0:3":  # Focus Volley: the channel's arrow rain is drawn from its zone
			burst("level", a + Vector3(0, 0.3, 0), col, 30)
			_ring(b, r, col, 0.45)
		"1:0":  # Great Cleave
			_ring(a, r, col, 0.35)
			_ring(a, r * 0.8, Color(1, 1, 1, 0.8), 0.25)
			burst("hit_melee", a + Vector3(0, 1.0, 0), col, 30, r * 0.6)
		"1:3":  # God's Strength: a roar of red
			_ring(a, 2.6, Defs.BLOOD_C, 0.6)
			burst("level", a + Vector3(0, 0.3, 0), Defs.BLOOD_C, 50)
			_flash(a + Vector3(0, 1.5, 0), Defs.BLOOD_C, 5.0, 8.0, 0.5)
			_shake(a, 0.25)
		"2:0":  # Crystal Nova
			_mover(a + Vector3(0, 1.6, 0), b + Vector3(0, 0.6, 0), col, 0.15, 0.9)
			_ring(b, r, col, 0.45, "blast")
			_ring(b, r * 1.05, Color(0.85, 0.95, 1.0), 1.2, "area", false)
			burst("hit_melee", b + Vector3(0, 0.6, 0), col, 40, r * 0.6)
			_flash(b + Vector3(0, 1.5, 0), col, 4.0, r * 3.0, 0.4)
		"2:1":  # Arcane Mend
			_ring(a, r, Color(0.55, 1.0, 0.6), 0.6)
			burst("level", a + Vector3(0, 0.3, 0), Color(0.55, 1.0, 0.6), 50)
			_flash(a + Vector3(0, 2, 0), Color(0.6, 1.0, 0.6), 3.0, 8.0, 0.6)
		"2:3":  # Glacial Comet: warning circle, growing fill disc, rotating rune ticks & meteor
			_ring(b, r, Color(1.0, 0.55, 0.25, 0.85), duration, "area", false)
			var g_fill := decal("fill_disc", Vector2(0.4, 0.4), Color(1.0, 0.62, 0.28, 0.7))
			add_child(g_fill)
			g_fill.global_position = b
			_live.append([g_fill, 0.0, duration, "fill_ring", [r * 2.0, 0.7]])
			var g_rune := decal("rune_ring", Vector2(r * 2.08, r * 2.08), Color(1.0, 0.85, 0.45, 0.9))
			add_child(g_rune)
			g_rune.global_position = b
			_live.append([g_rune, 0.0, duration, "spin_decal", [1.6, 0.9]])
			var m := MeshInstance3D.new()
			m.mesh = _shared("meteor_mesh", func() -> Resource:
				var sph := SphereMesh.new()
				sph.radius = 0.8
				sph.height = 1.6
				return sph)
			m.material_override = _shared("meteor_mat", func() -> Resource: return emissive(Color(1.0, 0.55, 0.2), 6.0))
			add_child(m)
			var sky := b + Vector3(-8, 26, -6)
			m.global_position = sky
			_live.append([m, 0.0, duration, "meteor", [sky, b + Vector3(0, 0.5, 0)]])
			var tail := _particles(Color(1.0, 0.6, 0.25), 40, 0.5, 0.8)
			tail.one_shot = false
			tail.explosiveness = 0.0
			m.add_child(tail)
			tail.emitting = true
		"10:1":  # Wave of Terror: three saffron quills fly down the line
			var side := (b - a).normalized().cross(Vector3.UP) * 0.45
			for k in 3:
				var o := side * (k - 1)
				_mover(a + o + Vector3(0, 1.3, 0), b + o + Vector3(0, 1.1, 0), col, duration, 0.7)
				_streak(a + o + Vector3(0, 1.2, 0), b + o + Vector3(0, 1.0, 0), col, duration + 0.15, 0.06)
			burst("hit", b + Vector3(0, 1.0, 0), col, 18)
		"10:2":  # Shrike Cry: two rings of sound and a violet hush
			_ring(a, r, col, 0.45)
			_ring(a, r * 0.75, Color(Defs.SILENCE_C, 0.9), 0.35)
			burst("level", a + Vector3(0, 1.4, 0), Defs.SILENCE_C, 30, 0.6)
			_flash(a + Vector3(0, 1.8, 0), col, 3.0, r * 2.0, 0.3)
		"10:3":  # Nether Swap: two flashes of violet, one where each of them now stands
			warp_rings(a, b, col)
			_streak(a + Vector3(0, 1.0, 0), b + Vector3(0, 1.0, 0), Color(col, 0.8), 0.3, 0.12)
			_flash(a.lerp(b, 0.5) + Vector3(0, 1.5, 0), col, 4.0, a.distance_to(b) * 0.6 + 3.0, 0.35)
		"11:3":  # Duel: a gold arena ring round the two duellists for the duel's length
			var mid := a.lerp(b, 0.5)
			var rr := a.distance_to(b) * 0.5 + 1.8
			_ring(mid, rr, Color(Defs.GOLD, 0.95), maxf(duration, 0.5), "area", false)
			_ring(mid, rr, Color(1.0, 0.85, 0.5), 0.5, "blast")
			burst("hit_melee", mid + Vector3(0, 1.2, 0), Defs.GOLD, 30, 0.6)
			_flash(mid + Vector3(0, 1.8, 0), Defs.GOLD, 4.0, rr * 2.0, 0.4)
		"13:0":  # Peal: a ringing golden wave rolls down the line
			_streak(a + Vector3(0, 0.9, 0), b + Vector3(0, 0.9, 0), col, duration + 0.1, 0.35)
			for k in 3:
				_ring(a.lerp(b, 0.25 + 0.3 * k), 1.6, col, 0.3 + 0.08 * k)
			_mover(a + Vector3(0, 1.2, 0), b + Vector3(0, 1.0, 0), col, duration, 1.4)
			_flash(a + Vector3(0, 2.0, 0), col, 3.0, 6.0, 0.3)
		"13:1":  # Ward Chime: a note flies to the ally
			_streak(a + Vector3(0, 1.6, 0), b + Vector3(0, 1.2, 0), col, 0.35, 0.06)
			_ring(b, 1.4, col, 0.5)
		"13:3":  # Choir of Bells: a great golden peal around her
			_ring(a, r, col, 0.7)
			_ring(a, r * 0.6, Color(1, 1, 1, 0.8), 0.5)
			burst("level", a + Vector3(0, 0.3, 0), col, 60, 1.0)
			_flash(a + Vector3(0, 2.5, 0), col, 5.0, r * 1.5, 0.7)
		"14:0":  # Summon Spirit Bear: a burst of leaves where the bear rises (recall: smoke)
			_ring(b, maxf(r, 1.6), Defs.ROOT_C, 0.6)
			burst("level", b + Vector3(0, 0.3, 0), Color(0.55, 0.85, 0.4), 36, 0.8)
		"14:1":  # Spirit Link: a green tether flares from Bramgar to his bear
			_streak(a + Vector3(0, 1.4, 0), b + Vector3(0, 1.4, 0), col, maxf(duration, 0.5), 0.1)
			_ring(a, 1.5, col, 0.5)
			_ring(b, 1.8, col, 0.5)
			burst("level", a + Vector3(0, 0.3, 0), col, 24)
		"14:2":  # Savage Roar: a brown shockwave of sound rolling out
			_ring(a, r, Color(0.8, 0.55, 0.3), 0.55, "blast")
			_ring(a, r * 0.6, Color(1.0, 0.9, 0.7, 0.85), 0.4)
			_shockwave(a, r, Color(0.85, 0.6, 0.35), 0.5, true)
			burst("dust", a + Vector3(0, 0.5, 0), Color(0.7, 0.58, 0.42, 0.8), 30, r * 0.4)
			_shake(a, 0.25)
		"14:3":  # True Form: a bestial roar, earth and leaves heaving up around him
			_ring(a, r, Color(0.7, 0.5, 0.28), 0.7, "blast")
			_shockwave(a, r * 1.1, Color(0.6, 0.85, 0.35), 0.6, true)
			burst("level", a + Vector3(0, 0.3, 0), Color(0.6, 0.85, 0.4), 50, 1.0)
			burst("dust", a + Vector3(0, 0.5, 0), Color(0.6, 0.5, 0.35, 0.8), 30, r * 0.5)
			_flash(a + Vector3(0, 2.0, 0), Color(0.75, 0.6, 0.35), 5.0, r * 2.0, 0.5)
			_shake(a, 0.3)
		"15:0":  # Grave Chill: a frost streak to the victim, stolen warmth flowing back
			_streak(a + Vector3(0, 1.3, 0), b + Vector3(0, 1.0, 0), Defs.FROST_C, 0.35, 0.08)
			_ring(b, 1.4, Defs.FROST_C, 0.5, "blast")
		"15:1":  # Soul Assumption: the gathered souls flare at her hands (the bolt flies)
			burst("hit", a + Vector3(0, 1.4, 0), Defs.SOUL_C, 24, 0.4)
			_flash(a + Vector3(0, 1.5, 0), Defs.SOUL_C, 4.0, 6.0, 0.25)
		"15:2":  # Gravekeeper's Cloak: stone feathers settle (passive; shown if ever sent)
			_ring(a, 1.4, Defs.STONE_C, 0.4)
		"15:3":  # Summon Familiars: a ring of grave-dust and teal sparks
			_ring(a, maxf(r, 2.0), Defs.SOUL_C, 0.7)
			burst("dust", a + Vector3(0, 0.6, 0), Color(0.4, 0.48, 0.5, 0.8), 30, 0.8)
			burst("level", a + Vector3(0, 0.3, 0), Defs.SOUL_C, 40, 0.8)
		_:
			# other heroes' generic bursts (Battle Fervor and other buffs)
			if radius > 90.0:
				_ring(b, r, col, maxf(duration, 0.4))
				burst("hit", b + Vector3(0, 0.6, 0), col, 30, r * 0.5)
			else:
				burst("level", a + Vector3(0, 0.2, 0), col, 30)

## Looks of the Fx kinds 7-24 (contract.rs), at a (from) and b (to), r in metres.
func _spell_kind(kind: int, team: int, a: Vector3, b: Vector3, r: float, duration: float, col: Color, hero: int, slot: int) -> void:
	var up := Vector3(0, 1.0, 0)
	match kind:
		7:  # stun impact: stars, directional sparks and shockwave ring (area stun rings its reach)
			_impact_burst(b, Defs.STUN_C, maxf(r, 1.2), r > 2.0, Color(1.0, 0.94, 0.55))
			_shockwave(b, maxf(r, 1.5), Defs.STUN_C, 0.45, r > 2.0)
			if r > 2.0:
				_ring(b, r, Defs.STUN_C, 0.45, "blast")
				_ring(b, r * 1.05, Color(0.7, 0.8, 1.0, 0.9), 0.5)
			_flash(b + up, Defs.STUN_C, 3.0, 5.0, 0.3)
			_shake(b, 0.12)
		8:  # root: vines racing from the caster and bursting up at the target
			if a.distance_to(b) > 0.5:
				_streak(a + Vector3(0, 0.25, 0), b + Vector3(0, 0.25, 0), Defs.ROOT_C, 0.45, 0.12)
			burst("hit", b + Vector3(0, 0.4, 0), Defs.ROOT_C, 26, 0.5)
			burst("embers", b + Vector3(0, 0.3, 0), Defs.ROOT_C.lightened(0.25), 14, 0.5)
			_ring(b, 1.1, Defs.ROOT_C, 0.5)
		9:  # silence or hex: a seal snaps shut (green for Malvessa's hex)
			if hero == 8:
				_ring(b, 1.6, Defs.HEX_C, 0.55, "blast")
				burst("level", b + Vector3(0, 0.3, 0), Defs.HEX_C, 36)
			_ring(b, 1.4, Defs.SILENCE_C, 0.5)
			_ring(b, 0.9, Color(1, 1, 1, 0.8), 0.3)
			burst("level", b + Vector3(0, 0.3, 0), Defs.SILENCE_C, 30)
			burst("embers", b + Vector3(0, 0.4, 0), Defs.SILENCE_C.lightened(0.25), 14, 0.5)
			_flash(b + up * 1.5, Defs.SILENCE_C, 3.0, 5.0, 0.4)
		10:  # fire explosion (radius r)
			_ring(b, r, Defs.FIRE_C, 0.45, "blast")
			_shockwave(b, r * 1.08, Defs.EMBER_C, 0.58, true)
			_ring(b, r * 0.8, Color(0.12, 0.07, 0.04, 0.85), 3.0, "cracks", false)
			_impact_burst(b, Defs.FIRE_C, r, true, Defs.EMBER_C)
			burst("dust", b + Vector3(0, 0.5, 0), Color(0.35, 0.28, 0.24, 0.8), 20, r * 0.5)
			_flash(b + up * 1.5, Defs.FIRE_C, 7.0, r * 3.0 + 3.0, 0.5)
			_shake(b, 0.1 + 0.1 * minf(r / 4.0, 2.0))
		11:  # nature bloom: a green wave and rising leaves
			_ring(b, r, Color(0.5, 1.0, 0.55), 0.7)
			_ring(b, r * 0.6, Color(1, 1, 0.8, 0.7), 0.5)
			burst("level", b + Vector3(0, 0.3, 0), Color(0.55, 1.0, 0.5), 50, r * 0.5)
			burst("embers", b + Vector3(0, 0.4, 0), Color(0.7, 1.0, 0.6), 22, r * 0.6)
			_flash(b + up * 2.0, Color(0.6, 1.0, 0.55), 3.0, r * 2.0 + 3.0, 0.6)
		12:  # summon: a column of green-gold light
			_ring(b, 1.6, Color(0.7, 1.0, 0.5), 0.8)
			burst("level", b + Vector3(0, 0.3, 0), Color(0.75, 1.0, 0.45), 60)
			burst("dust", b + Vector3(0, 0.3, 0), Color(0.55, 0.5, 0.35, 0.7), 18, 0.8)
			_flash(b + up * 2.0, Color(0.7, 1.0, 0.5), 5.0, 8.0, 0.8)
		13:  # cone blast from a toward b, 60 degrees wide, length r
			var d := decal("cone", Vector2(r * 2.0, r * 2.0), Color(col, 0.9))
			add_child(d)
			d.global_position = a
			var dir := (b - a)
			d.global_rotation = Vector3(0, atan2(dir.x, dir.z), 0)
			_live.append([d, 0.0, 0.45, "fade_decal", 0])
			for k in 5:
				var ang := (k - 2) * 0.22
				var end := a + dir.normalized().rotated(Vector3.UP, ang) * r
				_streak(a + up, end + up * 0.6, Color(1.0, 0.85, 0.5), 0.22, 0.07)
			burst("hit_melee", a + dir.normalized() * r * 0.5 + up, Color(1.0, 0.8, 0.45), 40, r * 0.3)
			burst("dust", a + Vector3(0, 0.6, 0), Color(0.5, 0.45, 0.4, 0.8), 14, 0.5)
			_flash(a + up * 1.2, Color(1.0, 0.75, 0.4), 4.0, 6.0, 0.2)
			_shake(a, 0.15)
		14:  # smoke puff: vanish / reappear
			for k in 2:
				burst("dust", b + Vector3(0, 0.4 + k * 0.6, 0), Color(Defs.SMOKE_C, 0.9), 30, 0.7)
			warp_rings(b, b, Defs.SILENCE_C)
		15:  # Deathmark strike: Mortessa binds a hero, or steps behind it and cuts
			_ring(b, 1.6, Defs.BLOOD_C, 0.4, "blast")
			_shockwave(b, 2.2, Defs.BLOOD_C, 0.45, true)
			_impact_burst(b, Defs.BLOOD_C, 1.2, true, Color(1.0, 0.45, 0.45))
			_flash(b + up * 1.5, Defs.BLOOD_C, 5.0, 6.0, 0.3)
			_shake(b, 0.12)
		16:  # telegraph: a strike lands at b when the effect ends (duration = delay)
			# its rings, radial fill disc, rotating rune ticks and falling strike run on `_live_sim`
			var n0 := _live.size()
			var tele_col := Color(Defs.FIRE_C, 0.85) if (hero == 5 and team != Defs.NEUTRAL) else Color(1.0, 0.48, 0.22, 0.82)
			_ring(b, r, tele_col, duration, "area", false)
			var fill := decal("fill_disc", Vector2(0.4, 0.4), Color(tele_col.lightened(0.15), 0.72))
			add_child(fill)
			fill.global_position = b
			_live.append([fill, 0.0, duration, "fill_ring", [r * 2.0, 0.72]])
			var rune := decal("rune_ring", Vector2(r * 2.08, r * 2.08), Color(1.0, 0.86, 0.46, 0.92))
			add_child(rune)
			rune.global_position = b
			_live.append([rune, 0.0, duration, "spin_decal", [1.75, 0.92]])
			var shrink := decal("ring", Vector2(r * 2.0, r * 2.0), Color(1.0, 0.82, 0.44))
			add_child(shrink)
			shrink.global_position = b
			_live.append([shrink, 0.0, duration, "close_ring", r * 2.0])
			if hero == 5 and team != Defs.NEUTRAL:  # Light Strike Array: a ring of fire
				_ring(b, r, Color(Defs.FIRE_C, 0.9), duration, "ring", true)
			elif duration > 0.55 and team != Defs.NEUTRAL:
				_falling(b, duration, hero, slot)
			_to_sim_clock(n0)
		17:  # poison splash
			_impact_burst(b, Defs.POISON_C, 0.8, false, Defs.POISON_C.lightened(0.2))
			_ring(b, 1.0, Defs.POISON_C, 0.4)
		18:  # earth shockwave (radius r)
			_ring(b, r, Color(0.42, 0.3, 0.2, 0.95), 2.4, "cracks", false)
			_shockwave(b, r * 1.06, Defs.STONE_C.lightened(0.25), 0.55, true)
			_impact_burst(b, Defs.STONE_C.lightened(0.2), r, true, Color(0.95, 0.8, 0.55))
			for k in 2:
				burst("dust", b + Vector3(0, 0.4, 0), Color(0.72, 0.62, 0.48, 0.85), 40, r * 0.5)
			_flash(b + up, Color(1.0, 0.75, 0.45), 3.0, r * 2.0 + 2.0, 0.35)
			_shake(b, 0.12 + 0.08 * minf(r / 3.0, 2.0))
		19:  # soul streak (drain bolt, wraith strike)
			_streak(a + up * 1.4, b + up * 1.1, Defs.SOUL_C, 0.3, 0.1)
			_impact_burst(b, Defs.SOUL_C, 0.8, false, Defs.SOUL_C.lightened(0.25))
		20:  # frost burst (radius r)
			_ring(b, r, Defs.FROST_C, 0.45, "blast")
			_shockwave(b, r * 1.08, Defs.FROST_C.lightened(0.2), 0.55, true)
			_impact_burst(b, Defs.FROST_C, r, true, Color(0.85, 0.96, 1.0))
			_flash(b + up * 1.5, Defs.FROST_C, 4.0, r * 2.5 + 2.0, 0.4)
		21:  # dash / leap / blink trail
			_streak(a + Vector3(0, 0.7, 0), b + Vector3(0, 0.7, 0), col, 0.35, 0.2)
			warp_rings(a, b, col)
			burst("dust", a + Vector3(0, 0.3, 0), Color(0.75, 0.68, 0.55, 0.7), 14, 0.4)
			if hero == 9:  # rocket boots: a puff of soot and flame
				burst("hit_melee", a + Vector3(0, 0.4, 0), Defs.FIRE_C, 24, 0.3)
		22:  # whirling blades (one-shot)
			_ring(b, r, Color(1, 0.95, 0.85), 0.3)
		23:  # arrow rain (one-shot)
			_rain(b, r, col, maxf(duration, 0.5), 80, 12.0)
		24:  # glass: a wall rising along a->b, or shards bursting at b (radius r)
			if a.distance_to(b) > 0.5:
				_streak(a + Vector3(0, 0.3, 0), b + Vector3(0, 0.3, 0), Defs.GLASS_C, 0.45, 0.25)
				for k in 5:
					burst("hit", a.lerp(b, (k + 0.5) / 5.0) + Vector3(0, 0.8, 0), Defs.GLASS_C, 12, 0.4)
				_flash(a.lerp(b, 0.5) + up * 1.5, Defs.GLASS_C, 3.0, a.distance_to(b) * 0.6 + 2.0, 0.35)
			else:
				_ring(b, r, Defs.GLASS_C, 0.45, "blast")
				_ring(b, r * 1.05, Color(1, 0.95, 0.98, 0.9), 0.5)
				burst("hit_melee", b + Vector3(0, 0.6, 0), Defs.GLASS_C, 44, r * 0.6)
				burst("hit", b + Vector3(0, 1.2, 0), Color(1.0, 0.92, 0.75), 20, r * 0.4)
				_flash(b + up * 1.5, Defs.GLASS_C, 4.0, r * 2.5 + 2.0, 0.4)
				_shake(b, 0.08)
		_:
			burst("hit", b + up, col, 20)

## Something falling from the sky onto b over `life` seconds (a boulder, a shell).
func _falling(b: Vector3, life: float, hero: int, slot: int) -> void:
	# mesh and material are built once and shared (rebuilding the boulder on every
	# cast cost ~3 ms); nothing mutates them
	var m := MeshInstance3D.new()
	if hero == 3:
		m.mesh = _shared("falling_boulder_mesh", func() -> Resource: return Flora.boulder(3))
		m.material_override = _shared("falling_boulder_mat", func() -> Resource:
			var mat := StandardMaterial3D.new()
			mat.albedo_color = Defs.STONE_C.darkened(0.3)
			mat.emission_enabled = true
			mat.emission = Color(1.0, 0.5, 0.2)
			mat.emission_energy_multiplier = 0.6
			return mat)
		m.scale = Vector3.ONE * 1.6
	else:
		m.mesh = _shared("falling_shell_mesh", func() -> Resource:
			var sph := SphereMesh.new()
			sph.radius = 0.35
			sph.height = 0.7
			return sph)
		m.material_override = _shared("falling_shell_mat", func() -> Resource: return emissive(Color(1.0, 0.65, 0.3), 3.0))
	add_child(m)
	var sky := b + Vector3(-6, 24, -4)
	m.global_position = sky
	_live.append([m, 0.0, life, "meteor", [sky, b + Vector3(0, 0.4, 0)]])
	var tail := _particles(Color(1.0, 0.6, 0.25), 30, 0.5, 0.6)
	tail.one_shot = false
	tail.explosiveness = 0.0
	m.add_child(tail)
	tail.emitting = true

# ------------------------------------------------------------------ lasting areas

func _zone_key(z: PackedFloat32Array, b: int) -> String:
	var follow := int(z[b + 9])
	if follow >= 0:
		return "%d:%d:f%d" % [int(z[b + 8]), int(z[b + 6]), follow]
	return "%d:%d:%d:%d:%d:%d" % [int(z[b + 8]), int(z[b + 6]), roundi(z[b]), roundi(z[b + 1]), roundi(z[b + 2]), roundi(z[b + 3])]

## Burning ground, groves, chill fields, whirlwinds, wraith swarms and arrow rain, kept in
## step with SimBridge.zones() (followed zones track their unit's view).
func _draw_zones(z: PackedFloat32Array, cur: PackedFloat32Array, alpha: float, dt: float) -> void:
	var st := Defs.Z_STRIDE
	for k in _zones:
		_zones[k]["seen"] = false
	for i in z.size() / st:
		var b := i * st
		var key := _zone_key(z, b)
		var kind := int(z[b + 6])
		if not _zones.has(key):
			var t0 := Perf.start()
			_zones[key] = {"node": _make_zone(z, b), "kind": kind, "seen": true, "t": 0.0}
			Perf.add_since("new:zone%d" % kind, t0)
		var e: Dictionary = _zones[key]
		e["seen"] = true
		e["t"] += dt
		var node: Node3D = e["node"]
		var follow := int(z[b + 9])
		if follow >= 0 and units.view(follow) != null:
			node.global_position = units.view(follow).global_position
		var left := z[b + 7]
		node.set_meta("left", left)
		match kind:
			18, 23:  # Landslide & Focus Volley rotating outer rune ticks
				var rr := node.get_node_or_null("RuneRing") as Node3D
				if rr:
					rr.rotation.y += dt * 1.35
			22:  # whirlwind blades spin
				node.rotation.y += dt * 14.0
			19:  # wraiths orbit
				node.rotation.y += dt * 2.2
	for key in _zones.keys():
		var e: Dictionary = _zones[key]
		if e["seen"]:
			continue
		var node: Node3D = e["node"]
		for c in node.find_children("*", "GPUParticles3D", true, false):
			(c as GPUParticles3D).emitting = false
		_live.append([node, 0.0, 0.8, "fade_zone", 0])
		_zones.erase(key)

func _make_zone(z: PackedFloat32Array, b: int) -> Node3D:
	var kind := int(z[b + 6])
	var from := Vector2(z[b], z[b + 1])
	var to := Vector2(z[b + 2], z[b + 3])
	var r := z[b + 4] * S
	var root := Node3D.new()
	add_child(root)
	var capsule := from.distance_to(to) > 1.0
	var centre := from.lerp(to, 0.5)
	root.global_position = world.at(centre.x, centre.y)
	var length := from.distance_to(to) * S
	var yaw := atan2(to.x - from.x, to.y - from.y)
	var area := Vector2(r * 2.0, r * 2.0 + (length if capsule else 0.0))
	match kind:
		10:  # burning ground
			var d := decal("fire", area, Color(1.0, 0.45, 0.15, 0.95))
			d.rotation.y = yaw
			root.add_child(d)
			var p := _zone_particles(Defs.FIRE_C, 40, 0.8, 0.5, Vector3(r * 0.7, 0.1, r * 0.7 + length * 0.5), 2.2)
			p.rotation.y = yaw
			root.add_child(p)
			var smoke := _zone_particles(Color(0.25, 0.2, 0.18, 0.5), 10, 1.6, 1.2, Vector3(r * 0.6, 0.2, r * 0.6 + length * 0.5), 1.2)
			smoke.position.y = 1.0
			smoke.rotation.y = yaw
			root.add_child(smoke)
			if world == null or world.quality != "low":
				var l := OmniLight3D.new()
				l.light_color = Defs.FIRE_C
				l.light_energy = 2.0
				var lr := r * 2.0 + length * 0.5 + 2.0
				l.omni_range = lr if (world != null and world.quality == "high") else minf(lr, 7.0)
				l.position.y = 1.2
				root.add_child(l)
		11:  # healing grove around the warden
			root.add_child(decal("area", area, Color(0.45, 1.0, 0.5, 0.55)))
			root.add_child(decal("ring", area, Color(0.6, 1.0, 0.55, 0.9)))
			var p := _zone_particles(Color(0.6, 1.0, 0.5), 30, 1.4, 0.3, Vector3(r * 0.7, 0.1, r * 0.7), 1.2)
			root.add_child(p)
		18:  # Landslide: cracked, heavy ground with rotating rune ring and grit sinking into it
			root.add_child(decal("cracks", area, Color(0.42, 0.3, 0.2, 0.95)))
			var lrune := decal("rune_ring", area * 1.04, Color(Defs.STONE_C.lightened(0.25), 0.92))
			lrune.name = "RuneRing"
			root.add_child(lrune)
			var grit := _zone_particles(Color(Defs.STONE_C, 0.75), 28, 1.0, 0.3, Vector3(r * 0.7, 1.2, r * 0.7), 0.3)
			(grit.process_material as ParticleProcessMaterial).direction = Vector3.DOWN
			grit.position.y = 1.4
			root.add_child(grit)
		19:  # wraith swarm: pale spirits circling the hexer
			root.add_child(decal("ring", area, Color(Defs.SOUL_C, 0.6)))
			for k in 5:
				var w := MeshInstance3D.new()
				w.mesh = spark_mesh(0.9, Defs.SOUL_C)
				var ang := TAU * k / 5.0
				w.position = Vector3(cos(ang) * 1.8, 1.6 + 0.3 * sin(k * 2.0), sin(ang) * 1.8)
				root.add_child(w)
				var trail := _zone_particles(Defs.SOUL_C, 8, 0.5, 0.25, Vector3(0.05, 0.05, 0.05), 0.2)
				trail.local_coords = false
				w.add_child(trail)
		20:  # chill field (Vitrael's Refraction: a rose prism field with rising glints)
			if int(z[b + 11]) == 12:
				root.add_child(decal("area", area, Color(Defs.GLASS_C, 0.6)))
				root.add_child(decal("ring", area, Color(Defs.GLASS_C.lightened(0.3), 0.9)))
				root.add_child(_zone_particles(Color(1.0, 0.85, 0.95), 26, 1.4, 0.2, Vector3(r * 0.7, 0.1, r * 0.7), 1.0))
			else:
				root.add_child(decal("area", area, Color(0.75, 0.9, 1.0, 0.8)))
				var p := _zone_particles(Color(0.9, 0.97, 1.0), 30, 1.6, 0.18, Vector3(r * 0.7, 1.5, r * 0.7), 0.4)
				(p.process_material as ParticleProcessMaterial).direction = Vector3.DOWN
				p.position.y = 1.5
				root.add_child(p)
		22:  # whirlwind: steel arcs spinning around the berserker
			root.add_child(decal("ring", area, Color(1.0, 0.9, 0.8, 0.7)))
			var arc_box: BoxMesh = _shared("whirlwind_arc", func() -> Resource:
				var box := BoxMesh.new()
				box.size = Vector3(0.12, 0.05, 1.0)
				return box)
			var arc_mat: Material = _shared("whirlwind_mat", func() -> Resource: return emissive(Color(1.0, 0.95, 0.85), 2.5, 0.75))
			for k in 3:
				var arc := MeshInstance3D.new()
				arc.mesh = arc_box
				arc.scale.z = r * 0.9
				arc.material_override = arc_mat
				var ang := TAU * k / 3.0
				arc.position = Vector3(cos(ang) * r * 0.55, 1.0, sin(ang) * r * 0.55)
				arc.rotation.y = -ang
				arc.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
				root.add_child(arc)
			var dust := _zone_particles(Color(0.7, 0.62, 0.5, 0.6), 16, 0.6, 0.6, Vector3(r * 0.5, 0.1, r * 0.5), 1.0)
			root.add_child(dust)
		23:  # arrow rain (Focus Volley) with rotating outer rune border
			root.add_child(decal("area", area, Color(Defs.SPELL_COLORS[0][3], 0.65)))
			var vrune := decal("rune_ring", area * 1.04, Color(Defs.SPELL_COLORS[0][3].lightened(0.2), 0.9))
			vrune.name = "RuneRing"
			root.add_child(vrune)
			var p := _particles(Color(1.0, 0.95, 0.8), 140, 0.45, 0.35)
			p.one_shot = false
			p.explosiveness = 0.0
			var pm := p.process_material as ParticleProcessMaterial
			pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
			pm.emission_box_extents = Vector3(r * 0.75, 0.2, r * 0.75)
			pm.direction = Vector3(0.15, -1, 0.1)
			pm.spread = 5.0
			pm.initial_velocity_min = 22.0
			pm.initial_velocity_max = 28.0
			pm.gravity = Vector3.ZERO
			pm.damping_min = 0.0
			pm.damping_max = 0.0
			p.draw_pass_1 = _shared("arrow_rain_streak", func() -> Resource:
				var streak := QuadMesh.new()
				streak.size = Vector2(0.12, 1.4)
				var mat := glow_material(Color.WHITE, false).duplicate() as StandardMaterial3D
				mat.billboard_mode = BaseMaterial3D.BILLBOARD_FIXED_Y
				streak.material = mat
				return streak)
			p.position.y = 12.0
			p.emitting = true
			root.add_child(p)
		24:  # glass wall: a rose pane from -> to, leaded along the top (shared mesh and
			# materials, scaled per wall, so raising one compiles and allocates nothing new)
			var long := maxf(length, 0.3)
			var pane := MeshInstance3D.new()
			pane.mesh = _shared("glass_box", func() -> Resource: return BoxMesh.new())
			pane.material_override = _shared("glass_pane_mat", func() -> Resource:
				var m := StandardMaterial3D.new()
				m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
				m.albedo_color = Color(Defs.GLASS_C, 0.38)
				m.emission_enabled = true
				m.emission = Defs.GLASS_C
				m.emission_energy_multiplier = 0.7
				m.roughness = 0.1
				return m)
			pane.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			pane.scale = Vector3(0.3, 2.4, long)
			pane.position.y = 1.2
			pane.rotation.y = yaw
			pane.set_meta("sink", true)
			root.add_child(pane)
			var lead := MeshInstance3D.new()
			lead.mesh = pane.mesh
			lead.material_override = _shared("glass_lead_mat", func() -> Resource: return emissive(Color(1.0, 0.86, 0.62), 2.0))
			lead.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			lead.scale = Vector3(0.36, 0.08, long)
			lead.position.y = 2.4
			lead.rotation.y = yaw
			lead.set_meta("sink", true)
			root.add_child(lead)
			var glints := _zone_particles(Color(1.0, 0.85, 0.95), 8, 0.9, 0.15, Vector3(0.1, 1.0, long * 0.5), 0.4)
			glints.position.y = 1.2
			glints.rotation.y = yaw
			root.add_child(glints)
		_:
			root.add_child(decal("area", area, Color(1, 1, 1, 0.5)))
	return root

func _zone_particles(color: Color, amount: int, life: float, size: float, box: Vector3, up: float) -> GPUParticles3D:
	var p := _particles(color, amount, life, size)
	p.one_shot = false
	p.explosiveness = 0.0
	p.local_coords = true
	var pm := p.process_material as ParticleProcessMaterial
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	pm.emission_box_extents = box
	pm.direction = Vector3.UP
	pm.spread = 15.0
	pm.initial_velocity_min = up * 0.5
	pm.initial_velocity_max = up
	pm.gravity = Vector3.ZERO
	p.emitting = true
	return p

# ------------------------------------------------------------------ travelling spells

## Boulders, fireballs, grenades and soul bolts from SimBridge.missiles(), drawn a fraction
## of a tick behind so they move in step with the interpolated units.
func _draw_missiles(m: PackedFloat32Array, alpha: float, dt: float) -> void:
	var st := Defs.M_STRIDE
	for k in _missiles:
		_missiles[k]["seen"] = false
	for i in m.size() / st:
		var b := i * st
		var key := "%d:%d:%d" % [int(m[b + 9]), int(m[b + 7]), int(m[b + 5])]
		var pos := Vector2(m[b], m[b + 1])
		var to := Vector2(m[b + 2], m[b + 3])
		var dir := (to - pos).normalized()
		var draw := pos - dir * m[b + 8] * Defs.TICK * (1.0 - alpha)
		if not _missiles.has(key):
			var t0 := Perf.start()
			_missiles[key] = {"node": _make_missile(int(m[b + 5]), int(m[b + 6]), int(m[b + 7])), "first": pos.distance_to(to) + 1.0, "seen": true}
			Perf.add_since("new:missile%d" % int(m[b + 5]), t0)
		var e: Dictionary = _missiles[key]
		e["seen"] = true
		var node: Node3D = e["node"]
		var left := draw.distance_to(to)
		var k := clampf(1.0 - left / float(e["first"]), 0.0, 1.0)
		var lob: float = node.get_meta("lob", 0.0)
		var h := 1.4 + lob * 4.0 * k * (1.0 - k) * minf(float(e["first"]) * S * 0.25, 4.0)
		node.global_position = world.at(draw.x, draw.y) + Vector3(0, h, 0)
		if dir != Vector2.ZERO:
			node.rotation.y = atan2(dir.x, dir.y)
		node.rotate_object_local(Vector3.RIGHT, dt * float(node.get_meta("spin", 0.0)))
		node.visible = true
	for key in _missiles.keys():
		if not _missiles[key]["seen"]:
			var node: Node3D = _missiles[key]["node"]
			for c in node.find_children("*", "GPUParticles3D", true, false):
				(c as GPUParticles3D).emitting = false
			_live.append([node, 0.0, 0.5, "fade_zone", 0])
			_missiles.erase(key)

func _make_missile(kind: int, hero: int, slot: int) -> Node3D:
	var root := Node3D.new()
	root.visible = false
	add_child(root)
	var col: Color = Defs.SPELL_COLORS[clampi(hero, 0, Defs.SPELL_COLORS.size() - 1)][clampi(slot, 0, 3)]
	match kind:
		18:  # boulder: a spinning rock lobbed in an arc
			var rock := MeshInstance3D.new()
			rock.mesh = _shared("boulder_mesh", func() -> Resource: return Flora.boulder(2))
			rock.material_override = _shared("boulder_mat", func() -> Resource:
				var mat := StandardMaterial3D.new()
				mat.albedo_color = Defs.STONE_C.darkened(0.2)
				mat.roughness = 0.95
				return mat)
			rock.scale = Vector3.ONE * 0.9
			root.add_child(rock)
			root.set_meta("lob", 1.0)
			root.set_meta("spin", 9.0)
			var dust := _particles(Color(0.6, 0.55, 0.45, 0.6), 16, 0.5, 0.4)
			dust.one_shot = false
			dust.explosiveness = 0.0
			root.add_child(dust)
			dust.emitting = true
		10:
			if hero == 9:  # clockwork grenade: a brass ball lobbed high
				var ball := MeshInstance3D.new()
				ball.mesh = _shared("grenade_mesh", func() -> Resource:
					var sph := SphereMesh.new()
					sph.radius = 0.22
					sph.height = 0.44
					return sph)
				ball.material_override = _shared("grenade_mat", func() -> Resource:
					var brass := StandardMaterial3D.new()
					brass.albedo_color = Color(0.8, 0.6, 0.3)
					brass.metallic = 0.8
					brass.roughness = 0.35
					brass.emission_enabled = true
					brass.emission = Color(1.0, 0.5, 0.2)
					brass.emission_energy_multiplier = 0.6
					return brass)
				root.add_child(ball)
				root.set_meta("lob", 1.3)
				root.set_meta("spin", 12.0)
			else:  # fireball
				var core := MeshInstance3D.new()
				core.mesh = spark_mesh(1.2, Color(1.0, 0.85, 0.5))
				root.add_child(core)
				var halo := MeshInstance3D.new()
				halo.mesh = spark_mesh(2.2, Defs.FIRE_C)
				root.add_child(halo)
				if world == null or world.quality != "low":
					var l := OmniLight3D.new()
					l.light_color = Defs.FIRE_C
					l.light_energy = 2.5
					l.omni_range = 6.0
					root.add_child(l)
			var trail := _particles(Defs.FIRE_C, 40, 0.45, 0.5)
			trail.one_shot = false
			trail.explosiveness = 0.0
			root.add_child(trail)
			trail.emitting = true
		7 when hero == 1:  # Storm Hammer: a spinning steel hammer crackling with blue
			var head := MeshInstance3D.new()
			head.mesh = _shared("hammer_head", func() -> Resource:
				var bx := BoxMesh.new()
				bx.size = Vector3(0.55, 0.32, 0.32)
				return bx)
			head.material_override = _shared("hammer_mat", func() -> Resource:
				var m := StandardMaterial3D.new()
				m.albedo_color = Color(0.72, 0.76, 0.85)
				m.metallic = 0.85
				m.roughness = 0.3
				m.emission_enabled = true
				m.emission = Color(0.45, 0.6, 1.0)
				m.emission_energy_multiplier = 1.4
				return m)
			root.add_child(head)
			var haft := MeshInstance3D.new()
			haft.mesh = _shared("hammer_haft", func() -> Resource:
				var bx := BoxMesh.new()
				bx.size = Vector3(0.1, 0.1, 0.7)
				return bx)
			haft.material_override = head.material_override
			haft.position.z = 0.4
			root.add_child(haft)
			var glow := MeshInstance3D.new()
			glow.mesh = spark_mesh(1.6, Color(0.55, 0.7, 1.0))
			root.add_child(glow)
			root.set_meta("spin", 14.0)
			var sparks := _particles(Color(0.6, 0.75, 1.0), 30, 0.35, 0.3)
			sparks.one_shot = false
			sparks.explosiveness = 0.0
			root.add_child(sparks)
			sparks.emitting = true
		0 when hero == 4:  # Stifling Dagger: a thin silver blade spinning end over end
			var blade := MeshInstance3D.new()
			blade.mesh = _shared("dagger_mesh", func() -> Resource:
				var bx := BoxMesh.new()
				bx.size = Vector3(0.08, 0.04, 0.6)
				return bx)
			blade.material_override = _shared("dagger_mat", func() -> Resource: return emissive(Color(0.85, 0.8, 1.0), 2.5))
			root.add_child(blade)
			root.set_meta("spin", 20.0)
			var wisp := _particles(col, 16, 0.3, 0.15)
			wisp.one_shot = false
			wisp.explosiveness = 0.0
			root.add_child(wisp)
			wisp.emitting = true
		_:  # soul bolt, Magic Missile and anything else: a glowing wisp with a trail
			var core := MeshInstance3D.new()
			core.mesh = spark_mesh(0.9, col.lightened(0.4))
			root.add_child(core)
			var halo := MeshInstance3D.new()
			halo.mesh = spark_mesh(1.7, col)
			root.add_child(halo)
			var trail := _particles(col, 30, 0.4, 0.35)
			trail.one_shot = false
			trail.explosiveness = 0.0
			root.add_child(trail)
			trail.emitting = true
	return root

func apply_quality(q: String) -> void:
	var high := q == "high"
	for c in get_children():
		if c is Node3D and c.get_meta("look", "") == "bolt":
			var l := c.get_node_or_null("Light") as OmniLight3D
			if l:
				l.visible = high

func _shake(at: Vector3, amount: float) -> void:
	if cam_rig:
		cam_rig.shake_at(at, amount)

# ------------------------------------------------------------------ telegraphs

func _draw_lock(cur: PackedFloat32Array, bridge: SimBridge) -> void:
	var lock := bridge.structure_lock()
	var me := units.view(Defs.me)
	var tower := units.view(lock)
	if lock < 0 or me == null or tower == null or not me.alive:
		_lock_beam.visible = false
		_lock_orb.visible = false
		return
	var from := tower.global_position + Vector3(0, tower.crystal_height(), 0)
	var to := me.chest()
	var mid := (from + to) * 0.5
	var len := from.distance_to(to)
	_lock_beam.visible = true
	_lock_beam.global_position = mid
	var dir := (to - from).normalized()
	_lock_beam.global_basis = Basis.looking_at(dir, Vector3.UP if absf(dir.y) < 0.95 else Vector3.RIGHT) * Basis(Vector3.RIGHT, PI * 0.5)
	_lock_beam.scale = Vector3(1, len, 1)
	var cd := bridge.attack_cooldown(lock)
	_lock_orb.visible = true
	_lock_orb.global_position = from.lerp(to, clampf(1.0 - cd / 0.65, 0.0, 1.0))
	var pulse := 0.6 + 0.4 * sin(Time.get_ticks_msec() * 0.02)
	((_lock_beam.material_override) as StandardMaterial3D).albedo_color.a = 0.5 + 0.4 * pulse

func _draw_ranges(cur: PackedFloat32Array, show_range: bool) -> void:
	var me := units.view(Defs.me)
	var b := Defs.me_row
	if me and me.alive and show_range:
		var r := (cur[b + Defs.U_RANGE] + cur[b + Defs.U_RAD]) * S * 2.0
		_range_ring.visible = true
		_range_ring.global_position = me.global_position
		_range_ring.size = Vector3(r, 4.0, r)
		_range_ring.modulate = Color(Defs.LIGHT, 0.75)
	else:
		_range_ring.visible = false
	# enemy tower ranges when the player is close (as in the 2D client)
	var k := 0
	if me and me.alive:
		var mp := Vector2(cur[Defs.me_row + Defs.U_X], cur[Defs.me_row + Defs.U_Y])
		for i in range(10, mini(30, cur.size() / Defs.U_STRIDE)):
			var o := i * Defs.U_STRIDE
			if int(cur[o + Defs.U_TEAM]) != 1 - Defs.me_team or cur[o + Defs.U_HP] <= 0.0:
				continue
			var tp := Vector2(cur[o + Defs.U_X], cur[o + Defs.U_Y])
			var rng := cur[o + Defs.U_RANGE] + cur[o + Defs.U_RAD] * 0.5 + cur[Defs.me_row + Defs.U_RAD]
			if tp.distance_to(mp) > rng + 450.0:
				continue
			if k >= _tower_rings.size():
				var d := decal("ring", Vector2.ONE, Defs.TEAM[1])
				add_child(d)
				_tower_rings.append(d)
			var d: Decal = _tower_rings[k]
			d.visible = true
			d.global_position = world.at(tp.x, tp.y)
			d.size = Vector3(rng * S * 2.0, 6.0, rng * S * 2.0)
			var locked := units.view(i) != null and cur.size() > 0 and i == _last_lock
			d.modulate = Color(Defs.TEAM[1], 1.0 if locked else 0.55)
			k += 1
	for j in range(k, _tower_rings.size()):
		_tower_rings[j].visible = false

## Deathmark while both heroes are in sight (`SimBridge.counterplay`): a ring of the
## leash round Mortessa and a tether to the bound hero, brightening as the hero nears the
## edge, where she steps behind them. A Mortessa we can't see gives no row a binder, so
## nothing here shows where she is.
func _draw_binds(counter: PackedFloat32Array) -> void:
	var k := 0
	var st := SimBridge.COUNTER_STRIDE
	var leash := SimBridge.bind_leash()
	for i in mini(10, counter.size() / st):
		var o := i * st
		var s := int(counter[o + 3])
		if counter[o + 1] <= 0.0 or s < 0 or k >= _leash_rings.size():
			continue
		var sv := units.view(s)
		var bv := units.view(i)
		if sv == null or bv == null or not sv.visible or not bv.visible:
			continue
		var tight := clampf(counter[o + 4] / leash, 0.0, 1.0)
		var ring: Decal = _leash_rings[k]
		ring.visible = true
		ring.global_position = sv.global_position
		ring.size = Vector3(leash * S * 2.0, 6.0, leash * S * 2.0)
		ring.modulate = Color(Defs.BLOOD_C, 0.35 + 0.5 * tight * tight)
		var a := Vector2(sv.global_position.x, sv.global_position.z) / S
		var b := Vector2(bv.global_position.x, bv.global_position.z) / S
		var tether: Decal = _tethers[k]
		tether.visible = false
		_path(tether, a, b, 0.35 + 0.35 * tight,
			Color(Defs.BLOOD_C.lightened(0.25 * tight), 0.45 + 0.45 * tight))
		k += 1
	for j in range(k, _leash_rings.size()):
		_leash_rings[j].visible = false
		_tethers[j].visible = false

## How many leash rings show (the probe checks a hidden Mortessa shows none).
func binds_shown() -> int:
	var k := 0
	for d in _leash_rings:
		if d.visible:
			k += 1
	return k

var _last_lock := -1
func set_lock(i: int) -> void:
	_last_lock = i

## Vitrael's glass wall (sim.rs GLASS_WALL, GLASS_THICK): its length across the cast and
## its half-thickness, in sim units.
const GLASS_WALL := 600.0
const GLASS_THICK := 20.0

## Spell aim preview, drawn from SimBridge.aim_plan (the plan the cast itself follows,
## see Battle.aim_at): the cast range (or dash reach) round the hero, the area where the
## spell really lands, the unit a unit-target spell takes, and, out of range, the walk:
## a pale path to the spot where the hero stops to cast, with the range ring pulsing.
## `hero_at` is the hero's drawn (interpolated) position; an empty plan hides it all.
## `wall_len` > 0 draws a point spell as a wall that long (Vitrael's glass wall).
func aim(plan: Dictionary, color: Color, hero_at := Vector3.INF, wall_len := 0.0) -> void:
	for d in [_aim_area, _aim_line, _aim_range, _aim_cone, _aim_target, _aim_walk, _aim_stand]:
		d.visible = false
	if plan.is_empty():
		return
	var kind: String = plan["aim"]
	var from: Vector2 = plan["from"]
	var dest: Vector2 = plan["dest"]
	var radius: float = plan["radius"]
	var ring: float = plan["range"]
	var walk: bool = plan["walk"]
	var hp := hero_at if hero_at != Vector3.INF else world.at(from.x, from.y)
	var hero2 := Defs.sim_of(hp)
	var pulse := 0.5 + 0.5 * sin(Time.get_ticks_msec() * 0.01)
	if ring > 0.0 and kind != "line" and kind != "cone":
		_aim_range.visible = true
		_aim_range.global_position = hp
		_aim_range.size = Vector3(ring * S * 2.0, 8.0, ring * S * 2.0)
		# out of range the ring pulses pale: the hero will walk before it casts
		_aim_range.modulate = Color(Defs.LIGHT, 0.4 + 0.4 * pulse) if walk else Color(color, 0.45)
	match kind:
		"self":
			_aim_area.visible = true
			_aim_area.global_position = hp
			var r := maxf(radius, 70.0)
			_aim_area.size = Vector3(r * S * 2.0, 6.0, r * S * 2.0)
			_aim_area.modulate = Color(color, 0.85)
		"point", "dash":
			if wall_len > 0.0:
				# the wall as the sim raises it (sim.rs, Vitrael's slot 1): centred where it
				# lands, across the line from where she casts to the point aimed at
				var src: Vector2 = plan["stand"] if walk else from
				var along: Vector2 = (plan["at"] as Vector2) - src
				if along.length() < 0.001:
					along = dest - from
				var across := along.normalized().orthogonal() * (0.5 * wall_len)
				_path(_aim_line, dest - across, dest + across, GLASS_THICK * 2.0 * S, Color(color, 0.9))
			else:
				_aim_area.visible = true
				_aim_area.global_position = world.at(dest.x, dest.y)
				var rr := maxf(radius, 60.0)
				_aim_area.size = Vector3(rr * S * 2.0, 6.0, rr * S * 2.0)
				_aim_area.modulate = Color(color, 0.9)
			if kind == "dash":
				# the dash's own path, hero to landing (clamped to its reach)
				_path(_aim_walk, hero2, dest, 0.7, Color(color, 0.55))
		"unit", "ally":
			var tv := units.view(int(plan["target"]))
			if tv != null:
				_aim_target.visible = true
				_aim_target.global_position = tv.global_position
				var grow := 1.0 + 0.12 * sin(Time.get_ticks_msec() * 0.012)
				_aim_target.size = Vector3(2.4 * grow, 6.0, 2.4 * grow)
				_aim_target.modulate = Color(color.lightened(0.3), 1.0)
			else:
				var at: Vector2 = plan["at"]
				_aim_area.visible = true
				_aim_area.global_position = world.at(at.x, at.y)
				_aim_area.size = Vector3(1.4, 6.0, 1.4)
				_aim_area.modulate = Color(0.8, 0.8, 0.8, 0.6)
		"cone":
			var dir2 := (dest - from).normalized()
			if dir2 == Vector2.ZERO:
				dir2 = Vector2.UP
			_aim_cone.visible = true
			_aim_cone.global_position = hp
			_aim_cone.size = Vector3(ring * S * 2.0, 8.0, ring * S * 2.0)
			_aim_cone.global_rotation = Vector3(0, atan2(dir2.x, dir2.y), 0)
			_aim_cone.modulate = Color(color, 0.9)
		"line":
			var dir := (dest - from).normalized()
			if dir == Vector2.ZERO:
				dir = Vector2.UP
			var mid := hero2 + dir * ring * 0.5
			_aim_line.visible = true
			_aim_line.global_position = world.at(mid.x, mid.y)
			_aim_line.size = Vector3(radius * S * 2.0, 8.0, ring * S)
			_aim_line.global_rotation = Vector3(0, atan2(dir.x, dir.y), 0)
			_aim_line.modulate = Color(color, 0.9)
	if walk:
		var stand: Vector2 = plan["stand"]
		var first: Vector2 = plan.get("first", stand)
		_path(_aim_walk, hero2, first, 0.45, Color(Defs.LIGHT, 0.45 + 0.25 * pulse))
		_aim_stand.visible = true
		_aim_stand.global_position = world.at(stand.x, stand.y)
		_aim_stand.modulate = Color(Defs.LIGHT, 0.9)

## Lay line decal `d` flat from sim point `a` to `b`, `width_m` metres wide.
func _path(d: Decal, a: Vector2, b: Vector2, width_m: float, col: Color) -> void:
	var v := b - a
	if v.length() < 4.0:
		return
	var mid := (a + b) * 0.5
	d.visible = true
	d.global_position = world.at(mid.x, mid.y)
	d.size = Vector3(width_m, 8.0, v.length() * S)
	d.global_rotation = Vector3(0, atan2(v.x, v.y), 0)
	d.modulate = col
