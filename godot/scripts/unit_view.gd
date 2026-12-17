class_name UnitView
extends Node3D
## One sim unit on screen: model + animation state, ring decals, status visuals.
## Driven every frame by UnitLayer with interpolated snapshot rows.

const S := Defs.S

var id := -1
var index := -1
var kind := 0
var hero := -1
var team := 0
var reg_name := ""
var spec := {}
var world: World
var model: Node3D
var anim: AnimationPlayer
var ring: Decal
var hover_ring: Decal
var select_ring: Decal
var height := 2.0
var bar_lift := 2.6

var alive := true
var dying := 0.0          # seconds since death began (structures: since collapse)
var done := false         # creep finished dying: layer frees it
var yaw := 0.0
var state := ""
var cast_until := -1.0
var cast_clip_t := 0.0
## Jungle creatures and Tharvok: a skill's follow-through (`skill`) plays until this time,
## over the attack swing it may land in the middle of (a bash, a shockwave).
var skill_until := -1.0
## Tharvok: his target last frame (a chase given up makes him roar).
var _last_target := -1
## Heroes: the spell wind-up from SimBridge.cast_phases(), set by UnitLayer each frame:
## x the slot (-1 when not winding up), y seconds into the cast point, z its length.
var windup := Vector3(-1, 0, 0)
var _cast_fresh := false
var last_phase := -1.0
var hover := false
var is_player := false
var commanded := false
var _sim_rad := 24.0
var flags := 0
## Crowd-control and summon flags (Defs.U_CC): Defs.CC_TAUNT, CC_HEX, CC_GRAVE, CC_BEAR_FORM ...
var cc := 0
## The form the model is dressed for: 0 its own look, 1 True Form (bear-tinted), 2 Stone Form.
var _form := 0
## The body not being worn: a hero with a second forge model (True Form) keeps both, built
## while the match loads, and swaps them (`_swap_body`). {} for everyone else.
var _other_body := {}
var hp_frac := 1.0
var ground := Vector3.ZERO
var status: Dictionary = {}
var _aura_cache := {}
var _aura_mask := 0
var _aura_node: Node3D
var _fortify_dome: Node3D
## A tower, core or lane creep: wears the Fortify dome (fixed per view, set in setup).
var _fortify_ok := false
var rubble: Node3D
var crystal: MeshInstance3D
var crystal_mat: StandardMaterial3D
var forge := false
var summon := false
var _time := 0.0
var _translucent := -1.0
var _tower_meshes: Array[Node] = []
var _rage_k := 1.0
var _hex_squash := 1.0
var _spin := 0.0
var is_flying := false
var _base_speed := 0.0
var _prev_yaw := 0.0
var _bank := 0.0
var _lunge := 0.0
var _lunge_fired := false
var _hit_t := 0.0
var _flashing := false
var _flinch_t := 0.0
var _flinch_dir := Vector2.ZERO
var _last_hp := -1.0
## Seconds into an aloft glide (0 on the ground).
var _aloft := 0.0
## How long an aloft glide lasts and how high the arc peaks, in metres (sim SKYFALL_TIME).
const ALOFT_TIME := 1.0
const ALOFT_PEAK := 7.0
## Sim seconds this frame (Battle sets it before the views update; below 0, a view's own
## dt): the glide keeps the sim's time, which Practice slows to 82%, so she lands on cue.
static var sim_dt := -1.0

static var _ring_tex: Texture2D
static var _hero_ring_tex: Texture2D
static var _hero_glow_tex: Texture2D
static var _sel_tex: Texture2D
static var _hover_tex: Texture2D
static var _outline_mats: Array[ShaderMaterial] = []
static var _hit_flash_mat: ShaderMaterial

static func ring_texture() -> Texture2D:
	if _ring_tex == null:
		_ring_tex = _make_ring(128, 0.78, 0.94, 0.22)
	return _ring_tex

## Heroes stand on a bolder ring than creeps: a wider band and a fuller disc.
static func hero_ring_texture() -> Texture2D:
	if _hero_ring_tex == null:
		_hero_ring_tex = _make_ring(128, 0.7, 0.95, 0.3)
	return _hero_ring_tex

## The hero ring's glow: the band alone, premultiplied (decal emission adds its RGB and
## ignores alpha, so a white texture would light the decal's whole square).
static func hero_ring_glow_texture() -> Texture2D:
	if _hero_glow_tex == null:
		_hero_glow_tex = _make_ring(128, 0.7, 0.95, 0.0, false, true)
	return _hero_glow_tex

## The hero silhouette pass for `team` (outline.gdshader), shared by every hero view.
static func outline_material(team: int) -> ShaderMaterial:
	if _outline_mats.is_empty():
		var sh: Shader = load("res://shaders/outline.gdshader")
		for t in 2:
			var m := ShaderMaterial.new()
			m.shader = sh
			m.set_shader_parameter("color", Defs.TEAM[t].darkened(0.38))
			_outline_mats.append(m)
	return _outline_mats[team]

## Shared Fresnel rim/emission hit-flash overlay (prewarmed behind the loading card so
## taking damage never allocates a material or compiles a pipeline mid-match).
static func hit_flash_material() -> ShaderMaterial:
	if _hit_flash_mat == null:
		var m := ShaderMaterial.new()
		m.shader = load("res://shaders/bubble.gdshader")
		m.set_shader_parameter("tint", Color(1.0, 0.92, 0.78, 1.0))
		_hit_flash_mat = m
	return _hit_flash_mat

static func select_texture() -> Texture2D:
	if _sel_tex == null:
		_sel_tex = _make_ring(128, 0.84, 0.98, 0.0, true)
	return _sel_tex

static func hover_texture() -> Texture2D:
	if _hover_tex == null:
		_hover_tex = _make_ring(128, 0.7, 0.96, 0.1, true)
	return _hover_tex

## Soft ring (inner..outer radius as fractions), optional faint fill and dashed segments;
## `premultiplied` puts the coverage in RGB too (for decal emission).
static func _make_ring(n: int, inner: float, outer: float, fill: float, dashed := false, premultiplied := false) -> Texture2D:
	var img := Image.create(n, n, true, Image.FORMAT_RGBA8)
	for y in n:
		for x in n:
			var d := Vector2(x + 0.5 - n * 0.5, y + 0.5 - n * 0.5) / (n * 0.5)
			var r := d.length()
			var a := smoothstep(inner - 0.06, inner, r) * (1.0 - smoothstep(outer - 0.04, outer, r))
			if dashed:
				var ang := atan2(d.y, d.x)
				a *= 0.35 + 0.65 * smoothstep(-0.2, 0.2, sin(ang * 8.0))
			a = maxf(a, fill * (1.0 - smoothstep(inner - 0.1, inner, r)) * (0.4 + 0.6 * r))
			img.set_pixel(x, y, Color(a, a, a, a) if premultiplied else Color(1, 1, 1, a))
	img.generate_mipmaps()
	return ImageTexture.create_from_image(img)

static func make_decal(tex: Texture2D, diameter: float, color: Color) -> Decal:
	var d := Decal.new()
	d.texture_albedo = tex
	d.size = Vector3(diameter, 3.0, diameter)
	d.modulate = color
	d.cull_mask = World.DECAL_LAYER
	d.upper_fade = 0.3
	d.lower_fade = 0.3
	d.albedo_mix = 1.0
	return d

func setup(w: World, i: int, row: PackedFloat32Array, base: int, player: bool) -> void:
	world = w
	index = i
	id = int(row[base + Defs.U_ID])
	kind = int(row[base + Defs.U_KIND])
	hero = int(row[base + Defs.U_HERO])
	team = int(row[base + Defs.U_TEAM])
	is_player = player
	# summons are drawn as what they are (a Spirit Bear, a Familiar) or else as their
	# owner's creature (Sylvarch's treant)
	if int(row[base + Defs.U_FLAGS]) & Defs.F_SUMMON != 0:
		summon = true
		var owner := int(row[base + Defs.U_OWNER])
		var oh := int(row[owner * Defs.U_STRIDE + Defs.U_HERO]) if owner >= 0 and owner * Defs.U_STRIDE < row.size() else -1
		reg_name = Models.summon_name_for(int(row[base + Defs.U_CC]), oh)
	else:
		reg_name = Models.name_for(kind, hero, team)
	spec = Models.spec(reg_name)
	forge = spec["forge"]
	is_flying = reg_name == "summon_familiar"
	_base_speed = maxf(row[base + Defs.U_SPEED], 0.0)
	_last_hp = row[base + Defs.U_HP]
	model = Models.instantiate(reg_name)
	add_child(model)
	Models.dress(model, reg_name, team)
	if kind == Defs.K_HERO:
		_apply_hero_rim()
		_set_outline(world.quality != "low")
		_build_other_body()
	elif kind == Defs.K_MELEE or kind == Defs.K_RANGED or kind == Defs.K_NEUTRAL:
		_set_model_shadows(world.quality != "low")
	# heights from the dressed model's real bounds (bars, projectiles and popups anchor here)
	var box := Portrait._bounds(model)
	var top := box.end.y if box.size.y > 0.3 else 2.0
	height = top
	match kind:
		Defs.K_HERO:
			bar_lift = top + 0.45
		Defs.K_MELEE, Defs.K_RANGED, Defs.K_NEUTRAL:
			bar_lift = top + 0.2
		Defs.K_BOSS:
			bar_lift = top + 0.4
		# structures: just above the model (round 2: the bars used to float 2 m up into
		# the trees and behind the top bar)
		Defs.K_TOWER:
			bar_lift = top + 0.35
			_tower_meshes = model.find_children("*", "GeometryInstance3D", true, false)
		Defs.K_CORE:
			bar_lift = top + 0.45
		_:
			bar_lift = top + 0.25
	anim = model.find_child("AnimationPlayer", true, false) as AnimationPlayer
	if anim:
		for loop in ["idle", "run"]:
			var clip: String = spec["clips"][loop]
			if anim.has_animation(clip):
				anim.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
		_play("idle", 0.0)
	var r := sim_radius(row, base)
	_sim_rad = r
	if kind == Defs.K_HERO:
		ring = make_decal(hero_ring_texture(), r * S * 2.0 * 2.2, Defs.TEAM[team] * Color(1, 1, 1, 0.95))
		# a little self-light, so the ring still reads under tree shade and in the fog's dusk
		ring.texture_emission = hero_ring_glow_texture()
		ring.emission_energy = 0.55
		# flat ground only: not stretched up river banks and slopes
		ring.normal_fade = 0.55
		add_child(ring)
	elif kind == Defs.K_MELEE or kind == Defs.K_RANGED or kind == Defs.K_NEUTRAL:
		ring = make_decal(ring_texture(), r * S * 2.0 * 2.0, Defs.TEAM[team] * Color(1, 1, 1, 0.45))
		add_child(ring)
	elif kind == Defs.K_COURIER:
		# a smaller, fainter ring: five couriers wait side by side at each fountain
		ring = make_decal(ring_texture(), r * S * 2.0 * 1.3, Defs.TEAM[team] * Color(1, 1, 1, 0.35))
		add_child(ring)
	elif kind == Defs.K_WARD:
		ring = make_decal(ring_texture(), r * S * 2.0 * 3.0, Defs.TEAM[team] * Color(1.2, 1.2, 1.2, 0.7))
		add_child(ring)
	elif kind == Defs.K_BOSS:
		ring = make_decal(ring_texture(), r * S * 2.0 * 1.7, Defs.BOSS_C * Color(1, 1, 1, 0.5))
		add_child(ring)
	if player:
		commanded = true
		select_ring = make_decal(select_texture(), r * S * 2.0 * 2.7, Defs.GOLD * Color(1.3, 1.2, 1, 0.95))
		add_child(select_ring)
	var hover_scale := 3.4 if kind == Defs.K_TOWER or kind == Defs.K_CORE else 2.85
	hover_ring = make_decal(hover_texture(), r * S * 2.0 * hover_scale,
		Defs.TEAM[team].lightened(0.4) * Color(1.5, 1.5, 1.5, 1.0))
	hover_ring.visible = false
	add_child(hover_ring)
	if kind == Defs.K_TOWER or kind == Defs.K_CORE:
		_structure_extras()
	# the Fortify dome, built hidden here (creep views are pooled while loading) so a
	# team's Fortify never builds dozens of them in one frame
	_fortify_ok = _fortify_eligible()
	if _fortify_ok and _fortify_dome == null:
		_make_fortify_dome()
	var x := row[base + Defs.U_X]
	var y := row[base + Defs.U_Y]
	position = world.at(x, y)
	yaw = atan2(row[base + Defs.U_FX], row[base + Defs.U_FY])
	if kind == Defs.K_TOWER or kind == Defs.K_CORE:
		yaw = PI * 0.25 if team == 0 else -PI * 0.75
	_prev_yaw = yaw
	model.rotation.y = yaw

## Strengthen the dressed material's Fresnel rim and lift it a little off the ground. The
## sculpted heroes wear their team colour and have the outline, so no team haze over the
## paint, and their painted glow (eyes, runes, crystals) keeps its full strength.
## Models.dress caches by hero and team, so this stays shared and the guard makes restarts idempotent.
func _apply_hero_rim() -> void:
	for mi in model.find_children("*", "MeshInstance3D", true, false):
		var mesh := mi as MeshInstance3D
		for si in mesh.get_surface_override_material_count():
			var mat := mesh.get_surface_override_material(si) as StandardMaterial3D
			if mat == null or mat.get_meta("hero_separated", false):
				continue
			mat.set_meta("hero_separated", true)
			mat.rim_enabled = true
			mat.rim = 0.6
			mat.rim_tint = 0.6
			mat.albedo_color = Color(mat.albedo_color.r * 1.14, mat.albedo_color.g * 1.14, mat.albedo_color.b * 1.14)
			if mat.emission_enabled and mat.emission_texture != null:
				mat.emission_energy_multiplier = maxf(mat.emission_energy_multiplier, 1.0)
			else:
				mat.emission_enabled = true
				mat.emission = Defs.TEAM[team].darkened(0.35)
				mat.emission_energy_multiplier = 0.14

## The team-coloured silhouette on every mesh of a hero's model (per instance: the
## portraits draw the same shared materials without it). Off while the hero lies dead.
func _set_outline(on: bool) -> void:
	var m: Material = outline_material(team) if on else null
	for mi in model.find_children("*", "MeshInstance3D", true, false):
		var mesh := mi as MeshInstance3D
		if on and mesh.mesh and not mesh.mesh.has_meta("outline_ready"):
			# the hull needs the smoothed-normal copy (Models.outline_mesh); keep the
			# dressed surface materials across the swap
			var keep: Array[Material] = []
			for si in mesh.get_surface_override_material_count():
				keep.append(mesh.get_surface_override_material(si))
			mesh.mesh = Models.outline_mesh(mesh.mesh)
			for si in mini(keep.size(), mesh.get_surface_override_material_count()):
				mesh.set_surface_override_material(si, keep[si])
		mesh.material_overlay = m

## Height of the floating focus crystal above a tower or core (projectiles start here).
func crystal_height() -> float:
	if forge:
		return height * 0.9
	return height + (0.9 if kind == Defs.K_TOWER else 1.4)

static func sim_radius(row: PackedFloat32Array, base: int) -> float:
	return row[base + Defs.U_RAD]

func _structure_extras() -> void:
	var high := world != null and world.quality == "high"
	if forge:
		# forge structures model their own crystal and animate their attack: add the light
		var fl := OmniLight3D.new()
		fl.light_color = Defs.TEAM[team]
		fl.light_energy = 1.0
		fl.omni_range = 6.0
		fl.position.y = crystal_height()
		fl.name = "CrystalLight"
		fl.visible = high
		add_child(fl)
		if kind == Defs.K_CORE and team == 1:
			var base_light := OmniLight3D.new()
			base_light.name = "BaseLight"
			base_light.light_color = Defs.TEAM[team].lightened(0.12)
			base_light.light_energy = 2.0
			base_light.omni_range = 7.5
			base_light.position.y = 1.2
			base_light.visible = world == null or world.quality != "low"
			add_child(base_light)
		return
	# a glowing focus crystal that charges with the attack and flares at release
	crystal = MeshInstance3D.new()
	var m := SphereMesh.new()
	# a faceted gem: four radial segments and two rings make an octahedron
	m.radius = 0.34 if kind == Defs.K_TOWER else 0.5
	m.height = m.radius * 3.0
	m.radial_segments = 4
	m.rings = 2
	crystal.mesh = m
	crystal_mat = StandardMaterial3D.new()
	crystal_mat.albedo_color = Defs.TEAM_DEEP[team]
	crystal_mat.emission_enabled = true
	crystal_mat.emission = Defs.TEAM[team]
	crystal_mat.emission_energy_multiplier = 0.8
	crystal.material_override = crystal_mat
	crystal.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	crystal.position.y = crystal_height()
	add_child(crystal)
	var light := OmniLight3D.new()
	light.light_color = Defs.TEAM[team]
	light.light_energy = 1.2
	light.omni_range = 6.0
	light.position = crystal.position
	light.name = "CrystalLight"
	light.visible = high
	add_child(light)

func _set_model_shadows(on: bool) -> void:
	var mode := GeometryInstance3D.SHADOW_CASTING_SETTING_ON if on else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	for mi in model.find_children("*", "GeometryInstance3D", true, false):
		(mi as GeometryInstance3D).cast_shadow = mode

func apply_quality(q: String) -> void:
	if kind == Defs.K_HERO:
		_set_outline(alive and q != "low")
	elif kind == Defs.K_MELEE or kind == Defs.K_RANGED or kind == Defs.K_NEUTRAL:
		_set_model_shadows(q != "low")
	elif kind == Defs.K_TOWER or kind == Defs.K_CORE:
		if has_node("CrystalLight"):
			get_node("CrystalLight").visible = alive and q == "high"
		if has_node("BaseLight"):
			get_node("BaseLight").visible = alive and q != "low"

func _clip(state_name: String) -> String:
	return spec["clips"].get(state_name, "")

func _play(state_name: String, blend: float, speed := 1.0) -> void:
	state = state_name
	if anim == null:
		return
	var clip := _clip(state_name)
	if clip == "" or not anim.has_animation(clip):
		return
	anim.speed_scale = speed
	anim.play(clip, blend)

## Seconds into the clip where the attack (or cast) lands.
func _release_time(which: String) -> float:
	var clip := _clip(which)
	var r: float = spec["release"].get(which, -1.0)
	if r < 0.0 and anim and anim.has_animation(clip):
		r = anim.get_animation(clip).length * 0.4
	return maxf(r, 0.05)

## Cue CAST_START: a wind-up begins. The cast clip restarts from its first frame and is
## then driven by `windup` (see _drive_windup), like attacks follow their swing phase.
func cast_begin() -> void:
	if not alive:
		return
	cast_until = -1.0
	_cast_fresh = true

## Cue CAST: the spell goes off. The clip plays its follow-through from the release frame
## (an instant cast, with no wind-up, starts just before it).
func cast_release() -> void:
	_cast_fresh = false
	if not alive or anim == null:
		return
	var clip := _clip("cast")
	if not anim.has_animation(clip):
		return
	var rel := _release_time("cast")
	var len := anim.get_animation(clip).length
	if state != "cast" or not anim.is_playing():
		_play("cast", 0.04, 1.3)
		anim.seek(maxf(rel - 0.12, 0.0), true)
	anim.speed_scale = 1.3
	cast_clip_t = maxf(anim.current_animation_position, rel - 0.12)
	cast_until = _time + maxf(len - cast_clip_t, 0.1) / 1.3 * 0.85

## Kept for callers of the old API: an instant cast.
func cast_now() -> void:
	cast_release()

## Slam and shockwave start on the warning. Instant skills skip to their impact.
func skill(which: String, telegraphed := false) -> void:
	if not alive or anim == null:
		return
	if not anim.has_animation(_clip(which)):
		which = "cast"
	var clip := _clip(which)
	if not anim.has_animation(clip):
		return
	var rel := _release_time(which)
	var len := anim.get_animation(clip).length
	var speed := 1.0 if telegraphed else 1.2
	_play(which, 0.04, speed)
	anim.seek(0.0 if telegraphed else clampf(rel - 0.12, 0.0, len), true)
	skill_until = _time + maxf(len - anim.current_animation_position, 0.1) / speed * 0.9

## Wind-up `t` seconds into a `point`-second cast point: the clip's start..release frames
## span the cast point, so the release frame lands as the spell goes off. A cancelled
## cast simply stops being driven and drive() blends to idle or run.
func _drive_windup(t: float, point: float) -> void:
	var clip := _clip("cast")
	if anim == null or not anim.has_animation(clip):
		if state != "idle":
			_play("idle", 0.14)
		return
	var rel := minf(_release_time("cast"), anim.get_animation(clip).length * 0.9)
	var want := clampf(t / maxf(point, 0.01), 0.0, 1.0) * rel
	anim.speed_scale = clampf(rel / maxf(point, 0.05), 0.3, 4.0)
	if state != "cast" or _cast_fresh or not anim.is_playing():
		_cast_fresh = false
		state = "cast"
		anim.play(clip, 0.04)
		anim.seek(want, true)
	elif absf(anim.current_animation_position - want) > 0.06:
		anim.seek(want, true)

## Forward lunge + settle on attack release (called on ATTACK_RELEASE or phase crossing).
func on_attack_release() -> void:
	if not alive or kind == Defs.K_TOWER or kind == Defs.K_CORE or _lunge_fired:
		return
	_lunge_fired = true
	_lunge = 0.22

## Crisp directional hit-flash rim/emission pulse (0.12s) + subtle flinch tilt on damage.
func on_hit(from_pos := Vector3.INF) -> void:
	if not alive or kind == Defs.K_TOWER or kind == Defs.K_CORE:
		return
	_hit_t = 0.12
	_flinch_t = 0.14
	if from_pos != Vector3.INF:
		var away := Vector2(global_position.x - from_pos.x, global_position.z - from_pos.z)
		if away.length_squared() > 0.001:
			_flinch_dir = away.normalized().rotated(-yaw)
		else:
			_flinch_dir = Vector2(0.0, -1.0)
	else:
		_flinch_dir = Vector2(0.0, -1.0)
	_set_hit_flash(true)

func _set_hit_flash(on: bool) -> void:
	if _flashing == on:
		return
	_flashing = on
	if model == null:
		return
	var overlay: Material = hit_flash_material() if on else (
		outline_material(team) if (kind == Defs.K_HERO and alive and world != null and world.quality != "low") else null)
	for mi in model.find_children("*", "MeshInstance3D", true, false):
		(mi as MeshInstance3D).material_overlay = overlay

func _reset_juice() -> void:
	_lunge = 0.0
	_lunge_fired = false
	_hit_t = 0.0
	_flinch_t = 0.0
	_bank = 0.0
	_hex_squash = 1.0
	_set_hit_flash(false)
	if model:
		model.position.x = 0.0
		model.position.z = 0.0
		model.rotation.x = 0.0
		model.rotation.z = 0.0

## Reusable hover & wing-flapping procedural motion helper (ready for Vespera's Familiars
## or any flying unit).
func hover_bob(dt: float) -> void:
	if model == null:
		return
	if forge:
		# the forge Familiar beats its own wings: only drift it a little
		if flags & Defs.F_ALOFT == 0:
			model.position.y = 0.25 + sin(_time * 1.9 + float(id)) * 0.12
		return
	if flags & Defs.F_ALOFT == 0:
		model.position.y = 0.45 + sin(_time * 4.2 + float(id)) * 0.14
	var flap := sin(_time * 10.5 + float(id))
	model.rotation.x += flap * 0.06
	model.rotation.z += cos(_time * 5.2 + float(id)) * 0.05
	var base_sc := (spec["scale"] as Vector3) * (1.0 if spec["structure"] else Models.CHARACTER_SCALE)
	model.scale = Vector3(base_sc.x * _rage_k * (1.0 + 0.05 * flap), base_sc.y * _rage_k * _hex_squash, base_sc.z * _rage_k)

## Per-frame update from interpolated sim state.
func drive(cur: PackedFloat32Array, b: int, pos: Vector2, speed: float, dt: float) -> void:
	_time += dt
	flags = int(cur[b + Defs.U_FLAGS])
	cc = int(cur[b + Defs.U_CC])
	var hp := cur[b + Defs.U_HP]
	hp_frac = clampf(hp / maxf(cur[b + Defs.U_MHP], 1.0), 0.0, 1.0)
	var now_alive := hp > 0.0
	if now_alive and not alive:
		_revive(pos)
	elif not now_alive and alive:
		_die()
	elif now_alive and _last_hp > 0.0 and hp < _last_hp - 1.0 and _hit_t <= 0.0:
		on_hit()
	_last_hp = hp
	alive = now_alive
	if kind == Defs.K_TOWER or kind == Defs.K_CORE:
		_drive_structure(cur, b, dt)
		return
	if not alive:
		_drive_dead(dt)
		return
	# position: follow the terrain, wade a little in the river
	var h := world.height(pos.x, pos.y)
	position = Vector3(pos.x * S, h, pos.y * S)
	ground = position
	# facing + smooth turn-rate banking
	var fx := cur[b + Defs.U_FX]
	var fy := cur[b + Defs.U_FY]
	var target_yaw := atan2(fx, fy)
	_prev_yaw = yaw
	yaw = lerp_angle(yaw, target_yaw, 1.0 - exp(-14.0 * dt))
	model.rotation.y = yaw
	var want_bank := 0.0
	if speed > 25.0 and dt > 0.0001:
		var dyaw := angle_difference(_prev_yaw, yaw) / dt
		want_bank = clampf(-dyaw * 0.028, -0.15, 0.15)
	_bank = lerpf(_bank, want_bank, 1.0 - exp(-(10.0 if speed > 25.0 else 12.0) * dt))
	if absf(_bank) < 0.0008 and want_bank == 0.0:
		_bank = 0.0
	if kind == Defs.K_COURIER:
		# the wisp bobs as it floats along
		model.position.y = sin(_time * 2.4 + float(id)) * 0.08
	# animation
	var phase := cur[b + Defs.U_PHASE]
	if phase < 0.0:
		_lunge_fired = false
	if _base_speed <= 10.0 and cur[b + Defs.U_SPEED] > 10.0 and (flags & (Defs.F_HASTE | Defs.F_SLOW)) == 0:
		_base_speed = cur[b + Defs.U_SPEED]
	if kind == Defs.K_BOSS:
		# a chase given up: he roars and wades home
		var target := int(cur[b + Defs.U_TGT])
		if _last_target >= 0 and target < 0 and phase < 0.0:
			skill("roar")
		_last_target = target
	if is_flying and cc & Defs.CC_STONE_FORM != 0 and anim and anim.has_animation(_clip("stone")):
		# Stone Form: dive (the cast clip), then crouch in stone until it ends
		if state != "cast" and state != "stone":
			_play("cast", 0.06)
		elif state == "cast" and not anim.is_playing():
			_play("stone", 0.1)
	elif _time < skill_until:
		pass
	elif phase >= 0.0:
		_drive_attack(cur, b, phase)
	elif windup.x >= 0.0 and windup.z > 0.0:
		_drive_windup(windup.y, windup.z)
	elif _time < cast_until:
		pass
	elif speed > 25.0:
		var base_spd := _base_speed if _base_speed > 10.0 else 300.0
		var cur_spd := cur[b + Defs.U_SPEED] if cur[b + Defs.U_SPEED] > 10.0 else speed
		var rate := clampf(cur_spd / base_spd, 0.65, 1.85)
		if state != "run":
			_play("run", 0.14, rate)
		elif anim:
			anim.speed_scale = rate
	else:
		if state != "idle":
			_play("idle", 0.14)
	last_phase = phase
	_status_visuals(dt)
	_apply_procedural_juice(dt)

func _drive_attack(cur: PackedFloat32Array, b: int, phase: float) -> void:
	if anim == null:
		return
	var clip := _clip("attack")
	if not anim.has_animation(clip):
		return
	var len := anim.get_animation(clip).length
	var rel_clip := minf(_release_time("attack"), len * 0.9)
	var rel := clampf(cur[b + Defs.U_REL], 0.05, 0.95)
	var wind := maxf(cur[b + Defs.U_WIND], 0.05)
	var back := maxf(cur[b + Defs.U_BACK], 0.05)
	# piecewise map: sim phase -> clip time, release lands on the release frame
	var t: float
	var spd: float
	if phase < rel:
		t = phase / rel * rel_clip
		spd = rel_clip / wind
	else:
		t = rel_clip + (phase - rel) / (1.0 - rel) * (len - rel_clip)
		spd = (len - rel_clip) / back
	var restart := state != "attack" or phase + 0.05 < last_phase
	if restart:
		_lunge_fired = false
	if not _lunge_fired and last_phase >= 0.0 and last_phase < rel and phase >= rel:
		on_attack_release()
	anim.speed_scale = clampf(spd, 0.3, 4.0)
	if restart:
		state = "attack"
		anim.play(clip, 0.04)
		anim.seek(t, true)
	elif absf(anim.current_animation_position - t) > 0.05:
		anim.seek(t, true)

## Layer procedural physical juice (attack lunge, hit-flash & flinch tilt, corner banking,
## stun dizzy sway, taunt battle pulse, hover_bob) cleanly on `model`.
func _apply_procedural_juice(dt: float) -> void:
	if _hit_t > 0.0:
		_hit_t = maxf(_hit_t - dt, 0.0)
		if _hit_t <= 0.0:
			_set_hit_flash(false)
	var ox := 0.0
	var oz := 0.0
	var rx := 0.0
	var rz := _bank
	if _lunge > 0.0:
		_lunge = maxf(_lunge - dt, 0.0)
		var u := 1.0 - _lunge / 0.22
		var amt := sin(u * PI * 1.45) * exp(-u * 2.2)
		var fwd_dist := amt * 0.22
		ox += sin(yaw) * fwd_dist
		oz += cos(yaw) * fwd_dist
		rx += amt * 0.11
	if _flinch_t > 0.0:
		_flinch_t = maxf(_flinch_t - dt, 0.0)
		var fk := sin((1.0 - _flinch_t / 0.14) * PI) * 0.13
		rx += _flinch_dir.y * fk
		rz -= _flinch_dir.x * fk
	if flags & Defs.F_STUN != 0:
		rz += sin(_time * 7.2) * 0.09
		rx += cos(_time * 7.2) * 0.06
	elif cc & Defs.CC_TAUNT != 0:
		rx += 0.08 + 0.05 * sin(_time * 12.0)
	# Preserve treant (no-skeleton summon) walk sway and swing lean
	if anim == null and summon:
		var moving := state == "run"
		rz += sin(_time * 7.0) * (0.07 if moving else 0.02)
		rx += 0.25 * maxf(0.0, sin(last_phase * PI)) if last_phase >= 0.0 else 0.0
	model.position.x = ox
	model.position.z = oz
	model.rotation.x = rx
	model.rotation.z = rz
	if is_flying:
		if cc & Defs.CC_STONE_FORM != 0:
			# Stone Form: the Familiar drops and sits on the ground, still
			model.position.y = lerpf(model.position.y, 0.0, 1.0 - exp(-14.0 * dt))
		else:
			hover_bob(dt)

func _die() -> void:
	dying = 0.0
	if _fortify_dome:
		_fortify_dome.visible = false
	if _aura_node:
		_aura_node.visible = false
	if kind == Defs.K_TOWER or kind == Defs.K_CORE:
		return
	_reset_juice()
	_play("death", 0.08)
	if kind == Defs.K_HERO:
		_set_outline(false)
	if ring:
		ring.visible = false
	if hover_ring:
		hover_ring.visible = false
	if select_ring:
		select_ring.visible = false
	for k in status:
		(status[k] as Node3D).visible = false
	_status_active = false

func _revive(pos: Vector2) -> void:
	dying = 0.0
	done = false
	visible = true
	_aloft = 0.0
	_reset_juice()
	if anim:
		anim.active = true
	model.position.y = 0.0
	position = world.at(pos.x, pos.y)
	if kind == Defs.K_HERO:
		_set_outline(world.quality != "low")
	if ring:
		ring.visible = true
	if hover_ring:
		hover_ring.visible = hover or picked
	if select_ring:
		select_ring.visible = commanded
	if _aura_node:
		_aura_node.visible = _aura_mask != 0
	_play("idle", 0.0)
	skill_until = -1.0
	if kind == Defs.K_BOSS:
		_last_target = -1
		skill("roar")  # Tharvok rises from his pit

## Pooling (creeps): park a view that finished dying instead of freeing it ...
func park() -> void:
	visible = false
	process_mode = Node.PROCESS_MODE_DISABLED
	id = -1
	index = -1
	commanded = false
	if select_ring:
		select_ring.visible = false
	if _fortify_dome:
		_fortify_dome.visible = false
	if _aura_node:
		_aura_node.visible = false
	_reset_juice()
	set_hover(false)
	if anim:
		anim.stop()
	for k in status:
		var n: Node3D = status[k]
		n.visible = false
		if n is GPUParticles3D:
			(n as GPUParticles3D).emitting = false
	_status_active = false

## ... and bring it back as a new unit of the same model and team: no instantiation, no
## new materials, so a creep wave costs no more than moving views around.
func reuse(i: int, row: PackedFloat32Array, base: int) -> void:
	index = i
	id = int(row[base + Defs.U_ID])
	process_mode = Node.PROCESS_MODE_INHERIT
	alive = true
	dying = 0.0
	done = false
	state = ""
	cast_until = -1.0
	skill_until = -1.0
	_last_target = -1
	last_phase = -1.0
	flags = 0
	cc = 0
	hp_frac = 1.0
	_time = 0.0
	_spin = 0.0
	_rage_k = 1.0
	_base_speed = maxf(row[base + Defs.U_SPEED], 0.0)
	_last_hp = row[base + Defs.U_HP]
	_reset_juice()
	_set_translucent(0.0)
	model.position = Vector3.ZERO
	model.scale = (spec["scale"] as Vector3) * Models.CHARACTER_SCALE
	position = world.at(row[base + Defs.U_X], row[base + Defs.U_Y])
	ground = position
	yaw = atan2(row[base + Defs.U_FX], row[base + Defs.U_FY])
	_prev_yaw = yaw
	model.rotation = Vector3(0, yaw, 0)
	if ring:
		ring.visible = true
	visible = true
	if anim:
		anim.active = true
	_play("idle", 0.0)

## Keep animating a creep whose sim slot was reused by a new spawn.
func drive_orphan(dt: float) -> void:
	_time += dt
	if alive:
		alive = false
		_die()
	_drive_dead(dt)

func _drive_dead(dt: float) -> void:
	dying += dt
	if kind == Defs.K_COURIER:
		# the courier's lantern gutters and sinks; it comes back by its fountain
		model.position.y = -minf(dying * 0.9, 1.6)
		if dying > 1.8:
			visible = false
		return
	if kind == Defs.K_HERO:
		# heroes lie still, then fade into the ground until they respawn
		if dying > 3.0:
			model.position.y = -minf((dying - 3.0) * 0.5, 2.5)
		if dying > 8.0:
			visible = false
		return
	if dying > 2.2:
		model.position.y = -(dying - 2.2) * 0.9
	if dying > 4.0:
		done = true

func _drive_structure(cur: PackedFloat32Array, b: int, dt: float) -> void:
	_update_fortify(dt)
	if forge:
		_drive_forge_structure(cur, b, dt)
		return
	if not alive:
		dying += dt
		if rubble == null:
			rubble = Models.instantiate("rubble")
			add_child(rubble)
			rubble.rotation.y = yaw
			if crystal:
				crystal.visible = false
				get_node("CrystalLight").visible = false
		# the tower sinks into its rubble
		model.position.y = -minf(dying * 3.0, height * 1.2)
		if dying > 3.0:
			model.visible = false
		return
	if crystal:
		var phase := cur[b + Defs.U_PHASE]
		var rel := cur[b + Defs.U_REL]
		var glow := 0.8
		if phase >= 0.0:
			glow = 0.8 + 2.4 * smoothstep(0.0, rel, phase) if phase < rel else 3.2 * (1.0 - (phase - rel) / (1.0 - rel)) + 0.8
		crystal_mat.emission_energy_multiplier = lerpf(crystal_mat.emission_energy_multiplier, glow, 1.0 - exp(-20.0 * dt))
		crystal.position.y = crystal_height() + sin(_time * 1.7 + id) * 0.12
		crystal.rotation.y += dt * 0.8

## Forge towers and cores: attack clip synced to the sim swing, `destroyed` when they fall.
func _drive_forge_structure(cur: PackedFloat32Array, b: int, dt: float) -> void:
	if not alive:
		if dying == 0.0:
			if anim and anim.has_animation(_clip("destroyed")):
				_play("destroyed", 0.1)
			if has_node("CrystalLight"):
				get_node("CrystalLight").visible = false
			if has_node("BaseLight"):
				get_node("BaseLight").visible = false
		dying += dt
		return
	var phase := cur[b + Defs.U_PHASE]
	if phase >= 0.0 and anim and anim.has_animation(_clip("attack")):
		_drive_attack(cur, b, phase)
	elif state != "idle":
		_play("idle", 0.2)
	last_phase = phase

## Status looks beyond the basic four (created on first use): root, silence, channel,
## death mark, poison, rage, frenzy, stone skin, venom, refraction, cleave; invisibility,
## spin, rage size, the hex shrink and the aloft glide.
## Status looks, most urgent first. At most `STATUS_MAX` show at once, so a hero under
## many effects keeps a readable silhouette instead of a pile of overlapping glows
## (the frame's tag pill and strips still say everything).
const STATUS_PRIORITY := ["stun", "taunt", "hex", "grave", "root", "silence", "mark", "frail", "channel", "slow",
	"poison", "venom", "rage", "frenzy", "cleave", "armor", "shield", "haste"]
const STATUS_MAX := 3
## A hexed unit's size: a small, harmless critter.
const HEX_SCALE := 0.55
## Every flag `_status_wanted` reads: with none set and no look showing, the looks are skipped.
const STATUS_FLAGS_MASK := Defs.F_STUN | Defs.F_ROOT | Defs.F_SILENCE | Defs.F_MARK | Defs.F_CHANNEL \
	| Defs.F_SLOW | Defs.F_DOT | Defs.F_VENOM | Defs.F_RAGE | Defs.F_FRENZY | Defs.F_ARMOR \
	| Defs.F_SHIELD | Defs.F_HASTE | Defs.F_FRAIL | Defs.F_CLEAVE
var _status_active := false

func _status_wanted(key: String) -> bool:
	match key:
		"stun": return flags & Defs.F_STUN != 0
		"taunt": return cc & Defs.CC_TAUNT != 0
		"hex": return cc & Defs.CC_HEX != 0
		"grave": return cc & Defs.CC_GRAVE != 0
		"root": return flags & Defs.F_ROOT != 0
		# a hex silences too: its own look says so
		"silence": return flags & Defs.F_SILENCE != 0 and cc & Defs.CC_HEX == 0
		"mark": return flags & Defs.F_MARK != 0
		"channel": return flags & Defs.F_CHANNEL != 0
		"slow": return flags & Defs.F_SLOW != 0
		"poison": return flags & Defs.F_DOT != 0 and flags & Defs.F_ROOT == 0
		"venom": return flags & Defs.F_VENOM != 0
		"rage": return flags & Defs.F_RAGE != 0
		"frenzy": return flags & Defs.F_FRENZY != 0 and flags & Defs.F_RAGE == 0
		"armor": return flags & Defs.F_ARMOR != 0
		"shield": return flags & Defs.F_SHIELD != 0
		"haste": return flags & Defs.F_HASTE != 0
		"frail": return flags & Defs.F_FRAIL != 0
		"cleave": return flags & Defs.F_CLEAVE != 0
	return false

## How many status looks are showing now (the probe checks the cap).
func status_shown() -> int:
	var k := 0
	for key in status:
		if (status[key] as Node3D).visible:
			k += 1
	return k

func _status_more(dt: float) -> void:
	if (flags & STATUS_FLAGS_MASK) != 0 or cc != 0 or _status_active:
		var shown := 0
		for key in STATUS_PRIORITY:
			var on := shown < STATUS_MAX and _status_wanted(key)
			if on:
				shown += 1
			_status(key, on)
		_status_active = shown > 0
		if _status_active:
			if status.has("armor") and status["armor"].visible:
				status["armor"].rotation.y += dt * 1.6
			if status.has("silence") and status["silence"].visible:
				status["silence"].rotation.y -= dt * 2.0
			if status.has("mark") and status["mark"].visible:
				var pulse := 1.0 + 0.18 * sin(_time * 9.0)
				status["mark"].scale = Vector3(pulse, pulse, pulse)
			if status.has("taunt") and status["taunt"].visible:
				var throb := 1.0 + 0.22 * absf(sin(_time * 7.0))
				status["taunt"].scale = Vector3(throb, throb, throb)
			if status.has("hex") and status["hex"].visible:
				status["hex"].rotation.y += dt * 2.6
			if status.has("grave") and status["grave"].visible:
				status["grave"].rotation.y -= dt * 0.8
	# aloft: a unit rises on an arc while it glides (out of reach in the sim), then
	# drops onto the landing
	if flags & Defs.F_ALOFT != 0:
		_aloft += sim_dt if sim_dt >= 0.0 else dt
		model.position.y = sin(clampf(_aloft / ALOFT_TIME, 0.0, 1.0) * PI) * ALOFT_PEAK
	elif _aloft > 0.0:
		_aloft = 0.0
		model.position.y = 0.0
	# invisible: hidden from the player's enemies entirely, a shimmer for allies
	var vis := flags & Defs.F_HIDDEN == 0
	if visible != vis:
		visible = vis
		if anim:
			anim.active = vis
	_set_translucent(0.6 if flags & Defs.F_INVIS != 0 else 0.0)
	# God's Strength: the knight swells; a hex shrinks & squashes (0.68x vertical) the victim
	var want_rage := 1.18 if flags & Defs.F_RAGE != 0 else 1.0
	# True Form: Bramgar swells into a bear-sized brute
	if cc & Defs.CC_BEAR_FORM != 0 and _other_body.is_empty():
		want_rage = maxf(want_rage, 1.35)
	_update_form()
	var want_squash := 0.68 if cc & Defs.CC_HEX != 0 else 1.0
	if cc & Defs.CC_HEX != 0:
		want_rage = HEX_SCALE
	if not is_equal_approx(_rage_k, want_rage) or not is_equal_approx(_hex_squash, want_squash):
		_rage_k = lerpf(_rage_k, want_rage, 1.0 - exp(-6.0 * dt))
		_hex_squash = lerpf(_hex_squash, want_squash, 1.0 - exp(-9.0 * dt))
		if absf(_rage_k - want_rage) < 0.0005:
			_rage_k = want_rage
		if absf(_hex_squash - want_squash) < 0.0005:
			_hex_squash = want_squash
		var base_sc := (spec["scale"] as Vector3) * (1.0 if spec["structure"] else Models.CHARACTER_SCALE)
		model.scale = Vector3(base_sc.x * _rage_k, base_sc.y * _rage_k * _hex_squash, base_sc.z * _rage_k)
	# Counter Helix: spin the whole model
	if flags & Defs.F_SPIN != 0:
		_spin += dt * 16.0
		model.rotation.y = yaw + _spin
	elif _spin != 0.0:
		_spin = 0.0
		model.rotation.y = yaw

## True Form's own model, dressed, rimmed and outlined like the hero's, hidden until needed.
func _build_other_body() -> void:
	var fname := Models.form_name(reg_name)
	if fname == "":
		return
	var mine := model
	var fspec := Models.spec(fname)
	model = Models.instantiate(fname)
	add_child(model)
	Models.dress(model, fname, team)
	_apply_hero_rim()
	_set_outline(world.quality != "low")
	var fanim := model.find_child("AnimationPlayer", true, false) as AnimationPlayer
	if fanim:
		for loop in ["idle", "run"]:
			var clip: String = fspec["clips"][loop]
			if fanim.has_animation(clip):
				fanim.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
		fanim.active = false
	var top := Portrait._bounds(model).end.y
	model.visible = false
	_other_body = {"model": model, "anim": fanim, "spec": fspec, "height": top, "bar_lift": top + 0.45}
	model = mine

## Put on the other body where this one stands: same place, facing and moment.
func _swap_body() -> void:
	_set_hit_flash(false)
	_hit_t = 0.0
	var old := {"model": model, "anim": anim, "spec": spec, "height": height, "bar_lift": bar_lift}
	var veil := _translucent
	_set_translucent(0.0)
	model.visible = false
	if anim:
		anim.active = false
	var next: Node3D = _other_body["model"]
	next.position = model.position
	next.rotation = model.rotation
	model = next
	anim = _other_body["anim"]
	spec = _other_body["spec"]
	height = _other_body["height"]
	bar_lift = _other_body["bar_lift"]
	_other_body = old
	model.scale = (spec["scale"] as Vector3) * Models.CHARACTER_SCALE * _rage_k
	model.visible = true
	if anim:
		anim.active = true
	_set_outline(alive and world.quality != "low")
	_set_translucent(veil)
	cast_until = -1.0
	skill_until = -1.0
	_play("idle", 0.0)

## Re-dress the model when a form starts or ends: True Form tints a hero bear-brown, Stone
## Form turns a Familiar's skin to pale stone.
func _update_form() -> void:
	var want := 0
	if cc & Defs.CC_BEAR_FORM != 0 and kind == Defs.K_HERO:
		want = 1
	elif cc & Defs.CC_STONE_FORM != 0 and is_flying:
		want = 2
	if want == _form or model == null:
		return
	_form = want
	if not _other_body.is_empty():
		_swap_body()
	elif is_flying and forge:
		Models.dress(model, reg_name, team, Models.STONE_FORM_TINT if want == 2 else Color(0, 0, 0, 0))
	elif is_flying:
		var mat := Models.familiar_material(want == 2)
		for mi in model.find_children("*", "MeshInstance3D", true, false):
			if mi.has_meta("gargoyle_skin"):
				(mi as MeshInstance3D).material_override = mat
	else:
		Models.dress(model, reg_name, team, Models.BEAR_FORM_TINT if want == 1 else Color(0, 0, 0, 0))

## Status looks (created on first use, capped by priority in `_status_more`).
func _status_visuals(dt: float) -> void:
	_status_more(dt)
	# (gated here: these run every frame for every view)
	if kind == Defs.K_HERO:
		_update_aura(dt)
	if _fortify_ok:
		_update_fortify(dt)
	if _status_active and status.has("stun") and status["stun"].visible:
		status["stun"].rotation.y += dt * 4.0
	if select_ring and select_ring.visible:
		select_ring.rotation.y += dt * 0.6
	if hover_ring and hover_ring.visible:
		hover_ring.rotation.y -= dt * 0.9

## Rotating subtle ground aura halo under heroes carrying Oathblood, Sovereign Cuirass or Emberveil Cloak.
const AURA_CARRY_MASK := Defs.CC_CARRY_VLAD | Defs.CC_CARRY_CUIRASS | Defs.CC_CARRY_CLOAK

func _update_aura(dt: float) -> void:
	if kind != Defs.K_HERO:
		return
	var mask := (cc & AURA_CARRY_MASK) if alive else 0
	if mask != _aura_mask:
		if _aura_node != null:
			_aura_node.visible = false
		_aura_mask = mask
		if mask == 0:
			_aura_node = null
		else:
			if not _aura_cache.has(mask):
				var cols: Array = []
				if mask & Defs.CC_CARRY_VLAD != 0:
					cols.append(Color(0.92, 0.30, 0.32))
				if mask & Defs.CC_CARRY_CUIRASS != 0:
					cols.append(Defs.GOLD)
				if mask & Defs.CC_CARRY_CLOAK != 0:
					cols.append(Color(0.38, 0.85, 0.92))
				var node := Fx.aura_rings(cols, maxf(_sim_rad * S * 3.1, 2.2))
				add_child(node)
				_aura_cache[mask] = node
			_aura_node = _aura_cache[mask] as Node3D
			_aura_node.visible = true
	if _aura_node != null and _aura_node.visible:
		Fx.tick_aura(_aura_node, dt)

## Towers, cores and lane creeps (not summons) wear a golden dome while Fortified.
func _fortify_eligible() -> bool:
	return kind == Defs.K_TOWER or kind == Defs.K_CORE or ((kind == Defs.K_MELEE or kind == Defs.K_RANGED) and not summon)

func _make_fortify_dome() -> void:
	var h := height * 0.95 if (kind == Defs.K_TOWER or kind == Defs.K_CORE) else maxf(height * 1.15, 1.8)
	_fortify_dome = Fx.fortify_dome(h)
	_fortify_dome.visible = false
	add_child(_fortify_dome)

## The golden dome shows while the sim flags the unit CC_FORTIFIED (Fortify, 5 s).
func _update_fortify(dt: float) -> void:
	if not _fortify_ok:
		return
	if alive and (cc & Defs.CC_FORTIFIED) != 0:
		if _fortify_dome == null:
			_make_fortify_dome()
		if not _fortify_dome.visible:
			_fortify_dome.visible = true
		Fx.tick_aura(_fortify_dome, dt)
	elif _fortify_dome != null and _fortify_dome.visible:
		_fortify_dome.visible = false

## Show the dashed gold selection ring on every unit currently commanded by the player
## (hero 0 and/or owned controllable summons depending on Battle.unit_mode).
func set_commanded(on: bool) -> void:
	# (only a change does anything: death, revival and parking keep the ring in step)
	if on == commanded:
		return
	if on and select_ring == null:
		select_ring = make_decal(select_texture(), _sim_rad * S * 2.0 * 2.7, Defs.GOLD * Color(1.3, 1.2, 1, 0.95))
		add_child(select_ring)
	commanded = on
	if select_ring != null:
		select_ring.visible = alive and commanded

## Show or hide one status look, building it the first time it shows.
func _status(key: String, on: bool) -> void:
	if on and not status.has(key):
		var t0 := Perf.start()
		var n := _make_status(key)
		add_child(n)
		status[key] = n
		Perf.add_since("units/status:" + key, t0)
	if status.has(key):
		var n: Node3D = status[key]
		if n.visible != on:
			n.visible = on
			if n is GPUParticles3D:
				(n as GPUParticles3D).emitting = on

func _make_status(key: String) -> Node3D:
	match key:
		"shield": return Fx.shield_bubble(height)
		"stun": return Fx.stun_stars(height)
		"haste": return Fx.haste_wisps(height)
		"slow": return Fx.slow_frost(height)
		"root": return Fx.root_vines(height)
		"silence": return Fx.silence_sigil(height)
		"channel":
			var col: Color = Defs.SPELL_COLORS[clampi(hero, 0, Defs.SPELL_COLORS.size() - 1)][3] if hero >= 0 else Defs.GOLD
			return Fx.channel_glow(height, col)
		"mark": return Fx.mark_sigil(height)
		"taunt": return Fx.taunt_sigil(height)
		"hex": return Fx.hex_swirl(height)
		"grave": return Fx.grave_halo(height)
		"poison": return Fx.poison_bubbles(height)
		"rage": return Fx.rage_aura(height, true)
		"frenzy": return Fx.rage_aura(height, false)
		"armor": return Fx.stone_skin(height)
		"frail": return Fx.frail_shards(height)
		"cleave": return Fx.cleave_embers(height)
	return Fx.venom_drip(height)

## Does the line from the local hero's chest to the camera cross this tower?
static func tower_occludes(foot: Vector3, h: float, chest_at: Vector3, eye: Vector3) -> bool:
	var ray := eye - chest_at
	var flat := Vector2(ray.x, ray.z)
	var delta := Vector2(foot.x - chest_at.x, foot.z - chest_at.z)
	var t := delta.dot(flat) / maxf(flat.length_squared(), 0.001)
	return t > 0.0 and t < 1.0 and chest_at.y + t * ray.y < foot.y + h \
		and (delta - flat * t).length_squared() < 1.6 * 1.6

func fade_tower(player: UnitView, cam: Camera3D) -> void:
	var cover := alive and player != null and player.alive and cam != null \
		and tower_occludes(global_position, height, player.chest(), cam.global_position)
	var alpha := 0.65 if cover else 0.0
	if alpha != _translucent:
		_translucent = alpha
		for mesh in _tower_meshes:
			(mesh as GeometryInstance3D).transparency = alpha

## Per-instance transparency on every mesh (materials stay shared).
func _set_translucent(t: float) -> void:
	if is_equal_approx(t, _translucent):
		return
	_translucent = t
	for mi in model.find_children("*", "GeometryInstance3D", true, false):
		(mi as GeometryInstance3D).transparency = t

var picked := false

## Hover adds a large bright dashed ground ring and the overlay brightens the unit's bar;
## the inspect panel's selection uses the same ring in gold.
func set_hover(on: bool, sel := false) -> void:
	if on == hover and sel == picked:
		return
	hover = on
	picked = sel
	if ring:
		if sel:
			ring.modulate = Defs.GOLD * Color(1.35, 1.25, 1.0, 1.0)
		elif on:
			ring.modulate = Defs.TEAM[team] * Color(1.4, 1.4, 1.4, 1.0)
		else:
			ring.modulate = Defs.TEAM[team] * Color(1, 1, 1, 0.95 if kind == Defs.K_HERO else 0.45)
	if hover_ring:
		hover_ring.visible = alive and (on or sel)
		hover_ring.modulate = (Defs.GOLD if sel else Defs.TEAM[team].lightened(0.4)) * Color(1.5, 1.5, 1.5, 1.0)

## Screen anchor for bars and popups.
func head() -> Vector3:
	return global_position + Vector3(0, bar_lift + model.position.y, 0)

func chest() -> Vector3:
	return global_position + Vector3(0, height * 0.55, 0)
