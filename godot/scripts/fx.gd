class_name Fx
extends Node3D
## Combat readability and spell visuals: projectiles, impact sparks, spell recipes per
## hero and slot, level-up bursts, tower lock telegraph, click markers, indicators.

const S := Defs.S

var world: World
var units: UnitLayer
var cam_rig: Node

var _proj_nodes: Array[Node3D] = []
var _proj_total := {}      # src*1000+tgt -> first seen distance (sim units)
var _pools := {}           # preset -> Array[GPUParticles3D]
var _live: Array = []      # [node, age, life, kind, data]
var _lock_beam: MeshInstance3D
var _lock_orb: MeshInstance3D
var _range_ring: Decal
var _tower_rings: Array[Decal] = []
var _aim_area: Decal
var _aim_range: Decal
var _aim_line: Decal
var _click: Decal
var _click_t := 9.0

static var _spark_tex: Texture2D
static var _spark_mats := {}
static var _tex_cache := {}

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

static func spark_mesh(size: float, color := Color.WHITE) -> QuadMesh:
	var q := QuadMesh.new()
	q.size = Vector2(size, size)
	q.material = glow_material(color)
	return q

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
				"line":
					var edge := absf(d.x)
					a = (1.0 - smoothstep(0.85, 1.0, edge)) * (0.25 + 0.5 * smoothstep(0.7, 0.9, edge))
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
	var s := SphereMesh.new()
	s.radius = h * 0.62
	s.height = h * 1.24
	m.mesh = s
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/bubble.gdshader")
	m.material_override = mat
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

static func _particles(color: Color, amount: int, life: float, size: float) -> GPUParticles3D:
	var p := GPUParticles3D.new()
	p.amount = amount
	p.lifetime = life
	p.one_shot = true
	p.explosiveness = 0.92
	p.local_coords = false
	p.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	p.visibility_aabb = AABB(Vector3(-8, -4, -8), Vector3(16, 14, 16))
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
	var g := Gradient.new()
	g.set_color(0, Color(1, 1, 1, 1))
	g.add_point(0.6, Color(1, 1, 1, 0.8))
	g.set_color(g.get_point_count() - 1, Color(1, 1, 1, 0))
	var ramp := GradientTexture1D.new()
	ramp.gradient = g
	pm.color_ramp = ramp
	pm.color = color
	p.process_material = pm
	p.draw_pass_1 = spark_mesh(size)
	return p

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
	_click = decal("ring", Vector2(1.2, 1.2), Defs.GOLD)
	_click.visible = false
	add_child(_click)
	# warm the particle pipeline so the first fight does not hitch
	for preset in ["hit", "hit_melee", "level", "dust"]:
		_pool(preset)

# ------------------------------------------------------------------ per frame

func update(dt: float, proj: PackedFloat32Array, alpha: float, cur: PackedFloat32Array, bridge: SimBridge, show_range: bool) -> void:
	_draw_projectiles(proj, alpha)
	_tick_live(dt)
	_draw_lock(cur, bridge)
	_draw_ranges(cur, show_range)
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

func _proj_look(kind: int, hero: int, team: int) -> String:
	match kind:
		Defs.K_TOWER, Defs.K_CORE: return "bolt"
		Defs.K_RANGED: return "arrow" if team == 0 else "hex"
		Defs.K_HERO:
			if hero == 0 or hero == 6 or hero == 9:
				return "arrow"
			return "orb"
	return "orb"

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
				root.add_child(l)
	root.visible = false
	add_child(root)
	return root

func _color_for(look: String, kind: int, hero: int, team: int) -> Color:
	match look:
		"bolt": return Defs.TEAM[team].lightened(0.25)
		"hex": return Color(0.75, 0.45, 1.0)
		"orb":
			if hero >= 0:
				return Defs.ACCENT[hero % 10].lightened(0.2)
	return Color(1, 0.95, 0.8)

func _draw_projectiles(proj: PackedFloat32Array, alpha: float) -> void:
	var n := proj.size() / Defs.P_STRIDE
	var used := {}
	var seen := {}
	for i in n:
		var b := i * Defs.P_STRIDE
		var kind := int(proj[b + 5])
		var hero := int(proj[b + 6])
		var team := int(proj[b + 4])
		var look := _proj_look(kind, hero, team)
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
		seen[key] = true
		if not _proj_total.has(key):
			_proj_total[key] = maxf(dist, 1.0)
		var total: float = _proj_total[key]
		var k := clampf(1.0 - pos.distance_to(tgt) / total, 0.0, 1.0)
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
		var arc := sin(k * PI) * minf(total * S * 0.08, 1.5) if look == "arrow" else 0.0
		var ground := world.height(pos.x, pos.y)
		var y := ground + lerpf(h0, h1, k) + arc
		var node: Node3D = null
		for c in _proj_nodes:
			if not used.has(c) and c.get_meta("look") == look:
				node = c
				break
		if node == null:
			node = _make_proj(look)
			_proj_nodes.append(node)
		used[node] = true
		node.visible = true
		var p3 := Vector3(pos.x * S, y, pos.y * S)
		var t3 := Vector3(tgt.x * S, world.height(tgt.x, tgt.y) + h1, tgt.y * S)
		var fwd := (t3 - p3)
		if fwd.length() > 0.01:
			node.look_at_from_position(p3, p3 - fwd.normalized(), Vector3.UP)
		else:
			node.position = p3
		var col := _color_for(look, kind, hero, team)
		for nm in ["Core", "Halo", "Trail"]:
			var mi := node.get_node_or_null(nm) as MeshInstance3D
			if mi:
				if nm == "Trail" and look != "arrow":
					mi.material_override = emissive(col, 2.5, 0.45) if mi.material_override == null else mi.material_override
					(mi.material_override as StandardMaterial3D).albedo_color = Color(col, 0.45)
					(mi.material_override as StandardMaterial3D).emission = col
				elif nm != "Trail":
					mi.material_override = glow_material(col.lightened(0.5) if nm == "Core" else Color(col, 0.6))
		var l := node.get_node_or_null("Light") as OmniLight3D
		if l:
			l.light_color = col
	for c in _proj_nodes:
		if not used.has(c):
			c.visible = false
	for key in _proj_total.keys():
		if not seen.has(key):
			_proj_total.erase(key)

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
			p = _particles(Color(1.0, 0.85, 0.55), 40, 0.35, 0.3)
		"hit_melee":
			p = _particles(Color(1.0, 0.95, 0.85), 48, 0.3, 0.28)
			(p.process_material as ParticleProcessMaterial).initial_velocity_max = 7.0
		"level":
			p = _particles(Defs.GOLD.lightened(0.3), 64, 1.2, 0.35)
			var pm := p.process_material as ParticleProcessMaterial
			pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_RING
			pm.emission_ring_axis = Vector3.UP
			pm.emission_ring_radius = 1.2
			pm.emission_ring_inner_radius = 0.9
			pm.emission_ring_height = 0.1
			pm.direction = Vector3.UP
			pm.spread = 8.0
			pm.initial_velocity_min = 3.0
			pm.initial_velocity_max = 6.0
			pm.gravity = Vector3(0, -1.5, 0)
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

func hit_spark(at: Vector3, melee: bool, color := Color(-1, 0, 0)) -> void:
	burst("hit_melee" if melee else "hit", at, color, 14 if melee else 10)

func level_up(v: UnitView) -> void:
	burst("level", v.global_position + Vector3(0, 0.2, 0))
	var pillar := MeshInstance3D.new()
	var cyl := CylinderMesh.new()
	cyl.top_radius = 0.25
	cyl.bottom_radius = 0.75
	cyl.height = 3.2
	cyl.cap_top = false
	cyl.cap_bottom = false
	pillar.mesh = cyl
	pillar.material_override = emissive(Defs.GOLD, 1.6, 0.25)
	pillar.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(pillar)
	pillar.global_position = v.global_position + Vector3(0, 1.6, 0)
	_live.append([pillar, 0.0, 0.6, "pillar", null])
	var ring := decal("ring", Vector2(1, 1), Defs.GOLD)
	add_child(ring)
	ring.global_position = v.global_position
	_live.append([ring, 0.0, 0.8, "grow_ring", 5.0])

## Expanding ring / fading decal / flash helpers used by spell recipes.
func _ring(at: Vector3, radius_m: float, color: Color, life: float, kind := "ring", grow := true) -> void:
	var d := decal(kind, Vector2(radius_m * 2.0, radius_m * 2.0), color)
	add_child(d)
	d.global_position = at
	_live.append([d, 0.0, life, "grow_ring" if grow else "fade_decal", radius_m * 2.0])

func _flash(at: Vector3, color: Color, energy: float, rng: float, life: float) -> void:
	var l := OmniLight3D.new()
	l.light_color = color
	l.light_energy = energy
	l.omni_range = rng
	add_child(l)
	l.global_position = at
	_live.append([l, 0.0, life, "flash", energy])

func _streak(from: Vector3, to: Vector3, color: Color, life: float, width := 0.25) -> void:
	var m := MeshInstance3D.new()
	var cap := CapsuleMesh.new()
	cap.radius = width
	cap.height = maxf(from.distance_to(to), width * 2.0)
	cap.radial_segments = 8
	cap.rings = 2
	m.mesh = cap
	m.material_override = emissive(color, 3.0, 0.6)
	m.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(m)
	var mid := (from + to) * 0.5
	m.global_position = mid
	var dir := (to - from).normalized()
	if dir.length() > 0.01:
		var up := Vector3.UP if absf(dir.y) < 0.95 else Vector3.RIGHT
		m.global_basis = Basis.looking_at(dir, up) * Basis(Vector3.RIGHT, PI * 0.5)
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
	var keep: Array = []
	for e in _live:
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
				mat.albedo_color.a = 0.25 * (1.0 - t) * (1.0 - t)
				node.scale = Vector3(1.0 + t * 0.6, 1.0 + t * 0.4, 1.0 + t * 0.6)
			"move":
				var ft: Array = e[4]
				node.global_position = (ft[0] as Vector3).lerp(ft[1], t)
			"emitter":
				if e[1] > e[4]:
					(node as GPUParticles3D).emitting = false
			"meteor":
				var ft: Array = e[4]
				node.global_position = (ft[0] as Vector3).lerp(ft[1], t * t)
		keep.append(e)
	_live = keep

# ------------------------------------------------------------------ spells

## A newly spawned sim effect: kind, team, from/to (sim), radius, duration, hero, slot.
func spell(kind: int, team: int, from: Vector2, to: Vector2, radius: float, duration: float, hero: int, slot: int) -> void:
	var a := world.at(from.x, from.y)
	var b := world.at(to.x, to.y)
	var r := radius * S
	var col: Color = Defs.TEAM[team]
	if hero >= 0 and hero < Defs.SPELL_COLORS.size() and slot >= 0:
		col = Defs.SPELL_COLORS[hero][slot]
	elif hero >= 0:
		col = Defs.ACCENT[hero % 10]
	match kind:
		5:  # heal spark on an ally
			burst("level", a + Vector3(0, 0.3, 0), Color(0.5, 1.0, 0.55), 24)
			return
		6:  # death puff (radius = 2x unit radius) or a structure shot landing on the player
			if duration < 0.3:
				_flash(a + Vector3(0, 1.2, 0), Color(1.0, 0.35, 0.25), 4.0, 5.0, 0.25)
				burst("hit_melee", a + Vector3(0, 1.2, 0), Color(1.0, 0.5, 0.35), 20)
				_shake(0.18)
			elif radius >= 90.0:
				for k in 3:
					burst("dust", a + Vector3(randf_range(-1, 1), 0.5 + k, randf_range(-1, 1)), Color(0.7, 0.62, 0.5, 0.8), 40, r * 0.6)
				_flash(a + Vector3(0, 3, 0), Color(1.0, 0.7, 0.4), 6.0, 14.0, 0.8)
				_shake(0.45)
			elif radius >= 50.0:
				burst("dust", a + Vector3(0, 0.4, 0), Color(0.7, 0.65, 0.55, 0.6), 18, 0.5)
				burst("level", a + Vector3(0, 0.3, 0), Color(col, 0.9).lightened(0.3), 30)
			else:
				burst("dust", a + Vector3(0, 0.3, 0), Color(0.65, 0.6, 0.5, 0.45), 8, 0.3)
			return
	if hero == -2:  # delayed landing (Starfall impact)
		_ring(b, r, Color(1.0, 0.6, 0.25), 0.7, "blast", true)
		_ring(b, r * 1.1, Color(1.0, 0.85, 0.5), 0.8)
		_ring(b, r * 0.9, Color(0.4, 0.25, 0.15, 0.9), 3.0, "cracks", false)
		burst("dust", b + Vector3(0, 0.6, 0), Color(0.9, 0.6, 0.35, 0.8), 40, r * 0.5)
		burst("level", b + Vector3(0, 0.3, 0), Color(1.0, 0.7, 0.3), 60)
		_flash(b + Vector3(0, 2, 0), Color(1.0, 0.6, 0.3), 10.0, r * 3.0, 0.7)
		_shake(0.5)
		return
	var key := "%d:%d" % [hero, slot]
	match key:
		"0:0":  # Piercing Arrow
			var a1 := a + Vector3(0, 1.4, 0)
			var b1 := b + Vector3(0, 1.4, 0)
			_mover(a1, b1, col, duration, 1.0)
			_streak(a1, b1, col, duration + 0.25, 0.12)
			_ring(a + (b - a) * 0.5, (b - a).length() * 0.5, Color(col, 0.0), 0.01)
		"0:1", "1:1":  # Gale Step / Bulwark
			_ring(a, 1.6, col, 0.5)
			burst("level", a + Vector3(0, 0.2, 0), col, 36)
		"0:2", "2:2":  # Vault / Blink
			burst("hit", a + Vector3(0, 1.0, 0), col, 20)
			burst("hit", b + Vector3(0, 1.0, 0), col, 26)
			_streak(a + Vector3(0, 0.6, 0), b + Vector3(0, 0.6, 0), col, 0.35, 0.18)
			if hero == 0:
				burst("dust", a + Vector3(0, 0.3, 0), Color(0.75, 0.68, 0.55, 0.6), 12, 0.4)
		"1:2":  # Charge
			_streak(a + Vector3(0, 0.8, 0), b + Vector3(0, 0.8, 0), col, 0.35, 0.3)
			_ring(b, r, col, 0.45)
			burst("dust", b + Vector3(0, 0.3, 0), Color(0.75, 0.68, 0.55, 0.8), 30, r * 0.4)
			_shake(0.2)
		"0:3":  # Sky Barrage
			_ring(b, r, Color(col, 0.8), duration + 0.3, "area", false)
			_rain(b, r, col, duration, 120, 12.0)
			burst("dust", b + Vector3(0, 0.3, 0), Color(0.75, 0.68, 0.55, 0.6), 30, r * 0.5)
		"1:0":  # Crescent Cleave
			_ring(a, r, col, 0.35)
			_ring(a, r * 0.8, Color(1, 1, 1, 0.8), 0.25)
			burst("hit_melee", a + Vector3(0, 1.0, 0), col, 30, r * 0.6)
		"1:3":  # Earthsplitter
			_ring(a, r, Color(0.45, 0.3, 0.2, 0.95), 2.6, "cracks", false)
			_ring(a, r, col, 0.6)
			_ring(a, r * 0.6, Color(1.0, 0.8, 0.5), 0.45)
			for k in 3:
				burst("dust", a + Vector3(0, 0.4, 0), Color(0.72, 0.62, 0.48, 0.8), 40, r * 0.5)
			_flash(a + Vector3(0, 1.5, 0), Color(1.0, 0.7, 0.4), 5.0, r * 2.5, 0.5)
			_shake(0.55)
		"2:0":  # Frost Lance
			_mover(a + Vector3(0, 1.6, 0), b + Vector3(0, 0.6, 0), col, 0.15, 0.9)
			_ring(b, r, col, 0.45, "blast")
			_ring(b, r * 1.05, Color(0.85, 0.95, 1.0), 1.2, "area", false)
			burst("hit_melee", b + Vector3(0, 0.6, 0), col, 40, r * 0.6)
			_flash(b + Vector3(0, 1.5, 0), col, 4.0, r * 3.0, 0.4)
		"2:1":  # Mending Light
			_ring(a, r, Color(0.55, 1.0, 0.6), 0.6)
			burst("level", a + Vector3(0, 0.3, 0), Color(0.55, 1.0, 0.6), 50)
			_flash(a + Vector3(0, 2, 0), Color(0.6, 1.0, 0.6), 3.0, 8.0, 0.6)
		"2:3":  # Starfall: warning circle and a meteor dropping onto it
			_ring(b, r, Color(1.0, 0.55, 0.25, 0.9), duration, "area", false)
			_ring(b, r, Color(1.0, 0.8, 0.4), duration, "ring", true)
			var m := MeshInstance3D.new()
			var sph := SphereMesh.new()
			sph.radius = 0.8
			sph.height = 1.6
			m.mesh = sph
			m.material_override = emissive(Color(1.0, 0.55, 0.2), 6.0)
			add_child(m)
			var sky := b + Vector3(-8, 26, -6)
			m.global_position = sky
			_live.append([m, 0.0, duration, "meteor", [sky, b + Vector3(0, 0.5, 0)]])
			var tail := _particles(Color(1.0, 0.6, 0.25), 40, 0.5, 0.8)
			tail.one_shot = false
			tail.explosiveness = 0.0
			m.add_child(tail)
			tail.emitting = true
		_:
			# kits not in the sim yet: generic shape by slot
			if radius > 90.0:
				_ring(b, r, col, maxf(duration, 0.4))
				burst("hit", b + Vector3(0, 0.6, 0), col, 30, r * 0.5)
			else:
				burst("level", a + Vector3(0, 0.2, 0), col, 30)

func _shake(amount: float) -> void:
	if cam_rig and cam_rig.has_method("shake"):
		cam_rig.shake(amount)

# ------------------------------------------------------------------ telegraphs

func _draw_lock(cur: PackedFloat32Array, bridge: SimBridge) -> void:
	var lock := bridge.structure_lock()
	var me := units.view(0)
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
	var me := units.view(0)
	var b := 0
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
		var mp := Vector2(cur[Defs.U_X], cur[Defs.U_Y])
		for i in range(10, mini(24, cur.size() / Defs.U_STRIDE)):
			var o := i * Defs.U_STRIDE
			if int(cur[o + Defs.U_TEAM]) != 1 or cur[o + Defs.U_HP] <= 0.0:
				continue
			var tp := Vector2(cur[o + Defs.U_X], cur[o + Defs.U_Y])
			var rng := cur[o + Defs.U_RANGE] + cur[o + Defs.U_RAD] * 0.5 + cur[Defs.U_RAD]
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

var _last_lock := -1
func set_lock(i: int) -> void:
	_last_lock = i

## Spell aim preview: shape from Defs.SPELL_SHAPES at the cursor.
func aim(hero_pos: Vector2, cursor: Vector2, shape: Dictionary, rank: int, color: Color) -> void:
	_aim_area.visible = false
	_aim_line.visible = false
	_aim_range.visible = false
	if shape.is_empty():
		return
	var kind: String = shape["shape"]
	var radius: float = shape["radius"]
	var reach_v = shape.get("reach", 0.0)
	var reach: float = reach_v[clampi(rank - 1, 0, 3)] if reach_v is Array else float(reach_v)
	var hp := world.at(hero_pos.x, hero_pos.y)
	match kind:
		"self":
			_aim_area.visible = true
			_aim_area.global_position = hp
			_aim_area.size = Vector3(radius * S * 2.0, 6.0, radius * S * 2.0)
			_aim_area.modulate = Color(color, 0.85)
		"point", "dash":
			var d := cursor - hero_pos
			var p := hero_pos + d.limit_length(reach)
			_aim_range.visible = true
			_aim_range.global_position = hp
			_aim_range.size = Vector3(reach * S * 2.0, 8.0, reach * S * 2.0)
			_aim_range.modulate = Color(color, 0.45)
			_aim_area.visible = true
			_aim_area.global_position = world.at(p.x, p.y)
			var rr := maxf(radius, 60.0)
			_aim_area.size = Vector3(rr * S * 2.0, 6.0, rr * S * 2.0)
			_aim_area.modulate = Color(color, 0.9)
		"line":
			var dir := (cursor - hero_pos).normalized()
			if dir == Vector2.ZERO:
				dir = Vector2.UP
			var mid := hero_pos + dir * reach * 0.5
			_aim_line.visible = true
			_aim_line.global_position = world.at(mid.x, mid.y)
			_aim_line.size = Vector3(radius * S * 2.0, 8.0, reach * S)
			_aim_line.global_rotation = Vector3(0, atan2(dir.x, dir.y), 0)
			_aim_line.modulate = Color(color, 0.9)
