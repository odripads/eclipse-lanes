class_name Portrait
extends SubViewport
## A live, animated 3D portrait: the unit's own model idling in a tiny private world with
## a warm key light and a team-coloured rim. "bust" frames head and shoulders for the
## console; "full" frames the whole body for hero select.

var model: Node3D
var anim: AnimationPlayer
var cam: Camera3D
var rim: OmniLight3D
var full := false
var spin := 0.0
var _name := ""
## Render throttle (Hz): <0 renders every frame, 0 renders only on unit/anim changes,
## >0 triggers UPDATE_ONCE at that rate so the HUD bust doesn't re-render at 90+ fps.
var _rate := -1.0
var _accum := 0.0

## Still head-and-shoulders renders of the match's heroes for the HUD (top bar, inspect
## panel), keyed hero * 2 + team. Battle fills it while a match loads; main clears it.
static var heads := {}

static func head(h: int, team: int) -> Texture2D:
	return heads.get(h * 2 + team) as Texture2D

func setup(px: Vector2i, full_body: bool) -> void:
	size = px
	full = full_body
	own_world_3d = true
	transparent_bg = true
	msaa_3d = Viewport.MSAA_4X if full_body else Viewport.MSAA_2X
	render_target_update_mode = SubViewport.UPDATE_ALWAYS
	var env := Environment.new()
	env.background_mode = Environment.BG_CLEAR_COLOR
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.55, 0.6, 0.7)
	env.ambient_light_energy = 0.55
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.tonemap_exposure = 1.05
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)
	var key := DirectionalLight3D.new()
	key.light_color = Color(1.0, 0.9, 0.78)
	key.light_energy = 1.35
	key.rotation_degrees = Vector3(-28, -35, 0)
	add_child(key)
	var fill := DirectionalLight3D.new()
	fill.light_color = Color(0.6, 0.7, 1.0)
	fill.light_energy = 0.35
	fill.rotation_degrees = Vector3(-10, 140, 0)
	add_child(fill)
	rim = OmniLight3D.new()
	rim.light_energy = 3.0
	rim.omni_range = 8.0
	add_child(rim)
	cam = Camera3D.new()
	cam.fov = 26.0 if full else 22.0
	cam.current = true
	add_child(cam)

func show_unit(name: String, team: int) -> void:
	if name == _name and model:
		return
	_name = name
	if model:
		model.queue_free()
	model = Models.instantiate(name)
	add_child(model)
	Models.dress(model, name, team)
	var spec := Models.spec(name)
	anim = model.find_child("AnimationPlayer", true, false) as AnimationPlayer
	if anim:
		var clip: String = spec["clips"].get("idle", "")
		if anim.has_animation(clip):
			anim.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
			anim.play(clip)
	rim.light_color = Defs.TEAM[team]
	_frame()
	if _rate >= 0.0:
		render_target_update_mode = SubViewport.UPDATE_ONCE

func set_rate(hz: float) -> void:
	_rate = hz
	_accum = 0.0
	if hz < 0.0:
		render_target_update_mode = SubViewport.UPDATE_ALWAYS
	else:
		render_target_update_mode = SubViewport.UPDATE_ONCE

func play(state: String) -> void:
	if anim == null:
		return
	var clip: String = Models.spec(_name)["clips"].get(state, "")
	if anim.has_animation(clip):
		anim.play(clip, 0.15)
		anim.queue(Models.spec(_name)["clips"].get("idle", ""))
		if _rate >= 0.0:
			render_target_update_mode = SubViewport.UPDATE_ONCE

func _frame() -> void:
	var box := _bounds(model)
	var h := maxf(box.size.y, 0.5)
	var top := box.position.y + h
	if full:
		var look := Vector3(0, box.position.y + h * 0.5, 0)
		var d := h * 0.5 / tan(deg_to_rad(cam.fov * 0.5)) * 1.25
		cam.position = look + Vector3(0, h * 0.12, d)
		cam.look_at(look, Vector3.UP)
	elif _head_at() != Vector3.INF:
		# head and shoulders round the head bone, whatever horns, plumes, chimneys or boulders
		# rise over it; a crest counts, up to about a head's height more
		var at := _head_at()
		var unit := maxf(at.y, h * 0.78)
		var lo := at.y - unit * 0.17
		var hi := clampf(top, at.y + unit * 0.14, at.y + unit * 0.36)
		var look := Vector3(at.x, (lo + hi) * 0.5, at.z)
		var d := (hi - lo) * 0.5 / tan(deg_to_rad(cam.fov * 0.5)) * 1.08
		cam.position = look + Vector3(d * 0.28, d * 0.1, d)
		cam.look_at(look, Vector3.UP)
	else:
		var look := Vector3(0, top - h * 0.2, 0)
		var d := h * 0.24 / tan(deg_to_rad(cam.fov * 0.5)) * 1.1
		cam.position = look + Vector3(d * 0.28, h * 0.04, d)
		cam.look_at(look, Vector3.UP)
	rim.position = Vector3(-1.2, top, -1.6)

## Where the model's head bone is in its idle pose (model space of this world), or INF.
func _head_at() -> Vector3:
	for s in model.find_children("*", "Skeleton3D", true, false):
		var sk := s as Skeleton3D
		var b := sk.find_bone("head")
		if b >= 0:
			if anim and anim.is_playing():
				anim.seek(0.0, true)
			return sk.global_transform * sk.get_bone_global_pose(b).origin
	return Vector3.INF

static func _bounds(n: Node) -> AABB:
	var out := AABB()
	var first := true
	for mi in n.find_children("*", "MeshInstance3D", true, false):
		var m := mi as MeshInstance3D
		if not m.is_visible_in_tree() or m.mesh == null:
			continue
		var bb := m.global_transform * m.get_aabb()
		if first:
			out = bb
			first = false
		else:
			out = out.merge(bb)
	return out

func _process(dt: float) -> void:
	if model and full:
		spin += dt * 0.35
		model.rotation.y = sin(spin) * 0.5
	elif _rate > 0.0:
		_accum += dt
		var step := 1.0 / _rate
		if _accum >= step:
			_accum = fmod(_accum, step)
			render_target_update_mode = SubViewport.UPDATE_ONCE
