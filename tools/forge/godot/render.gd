# Renders a contact sheet of a .glb with Godot's own importer and renderer (needs a display):
#   godot --path tools/forge/godot --script render.gd -- <model.glb> <out.png> [cols]
# Rows are the clips, columns evenly spaced times through each clip; rows alternate the Dawn (teal)
# and Dusk (red) team tint on the "team" material, the way the game will apply it.
extends SceneTree

const DAWN := Color(0.12, 0.72, 0.68)
const DUSK := Color(0.85, 0.16, 0.14)
var frames := 0
var out_path := ""
var vp: SubViewport

func _find(n: Node, cls: String) -> Array:
	var out := []
	if n.is_class(cls):
		out.append(n)
	for c in n.get_children():
		out.append_array(_find(c, cls))
	return out

func _load(path: String) -> Node3D:
	var doc := GLTFDocument.new()
	var state := GLTFState.new()
	if doc.append_from_file(path, state) != OK:
		return null
	return doc.generate_scene(state)

func _build() -> void:
	var args := OS.get_cmdline_user_args()
	var path: String = args[0]
	out_path = args[1]
	var ncols: int = int(args[2]) if args.size() > 2 else 5
	var probe := _load(path)
	var ap: AnimationPlayer = _find(probe, "AnimationPlayer")[0]
	var clips := []
	for want in ["idle", "run", "attack", "cast", "death", "destroyed"]:
		if ap.has_animation(want):
			clips.append(want)
	var aabb: AABB = (_find(probe, "MeshInstance3D")[0] as MeshInstance3D).get_aabb()
	probe.free()
	var size: float = max(aabb.size.y, max(aabb.size.x, aabb.size.z))
	var dx := size * 1.5
	var dz := size * 1.7
	var world := Node3D.new()
	vp = SubViewport.new()
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	vp.own_world_3d = true
	get_root().add_child(vp)
	vp.add_child(world)
	for r in clips.size():
		for c in ncols:
			var inst := _load(path)
			world.add_child(inst)
			inst.position = Vector3((c - (ncols - 1) * 0.5) * dx, 0, (r - (clips.size() - 1) * 0.5) * dz)
			inst.rotation_degrees.y = -28.0
			var p: AnimationPlayer = _find(inst, "AnimationPlayer")[0]
			var anim: Animation = p.get_animation(clips[r])
			var t: float = anim.length * c / float(max(1, ncols - 1))
			p.play(clips[r])
			p.seek(t, true)
			p.pause()
			for mi in _find(inst, "MeshInstance3D"):
				var m: Mesh = mi.mesh
				for s in m.get_surface_count():
					var mat := m.surface_get_material(s)
					if mat and mat.resource_name == "team":
						var tm: StandardMaterial3D = mat.duplicate()
						tm.albedo_color = DAWN if r % 2 == 0 else DUSK
						mi.set_surface_override_material(s, tm)
	var ground := MeshInstance3D.new()
	var pm := PlaneMesh.new()
	pm.size = Vector2(200, 200)
	var gmat := StandardMaterial3D.new()
	gmat.albedo_color = Color(0.25, 0.36, 0.17)
	pm.material = gmat
	ground.mesh = pm
	world.add_child(ground)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50, -35, 0)
	sun.light_energy = 1.1
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = 200
	world.add_child(sun)
	var env := WorldEnvironment.new()
	var e := Environment.new()
	e.background_mode = Environment.BG_COLOR
	e.background_color = Color(0.2, 0.26, 0.18)
	e.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	e.ambient_light_color = Color(0.62, 0.66, 0.75)
	e.ambient_light_energy = 0.55
	e.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.environment = e
	world.add_child(env)
	var cam := Camera3D.new()
	cam.projection = Camera3D.PROJECTION_ORTHOGONAL
	var el := deg_to_rad(42.0)
	var rows_h: float = clips.size() * dz * sin(el) + size * 1.3
	var cols_w: float = ncols * dx
	var W := 1500
	var H := int(W * rows_h / cols_w)
	vp.size = Vector2i(W, H)
	vp.msaa_3d = Viewport.MSAA_4X
	cam.size = rows_h
	world.add_child(cam)
	cam.look_at_from_position(Vector3(0, size * 0.45, 0) + Vector3(0, sin(el), cos(el)) * 60.0, Vector3(0, size * 0.45, 0))
	cam.far = 200.0
	cam.current = true

func _process(_delta: float) -> bool:
	frames += 1
	if frames == 1:
		_build()
	if frames == 8:
		var img := vp.get_texture().get_image()
		img.save_png(out_path)
		print("saved ", out_path, " ", img.get_size())
		return true
	return false
