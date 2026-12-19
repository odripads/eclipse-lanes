# Model review sheet: every hero and summon side by side, as the game dresses them.
#   godot --path godot -s tools/lineup.gd -- OUT.png [--names hero14,summon_bear] [--clip idle] [--at 0.4]
#                                          [--view game|close] [--cols 6] [--team 0|1] [--form bear|stone] [--outline 1]
# "bust" is the HUD portrait; --outline 1 adds the in-match team outline. "game" is the match camera's pitch and the size units really have on screen (x2); "close" is a
# three-quarter beauty view. Needs a window (run it off-screen with no_focus, see docs/art.md).
extends SceneTree

const DEFAULT := "hero0,hero1,hero2,hero3,hero4,hero5,hero6,hero7,hero8,hero9,hero10,hero11,hero12,hero13,hero14,hero15,summon_bear,summon_familiar"
var _frames := 0
var _out := ""
var _cells: Array = []
var _opt := {"names": DEFAULT, "clip": "idle", "at": "0.35", "view": "close", "cols": "6", "team": "0", "form": "", "outline": "0"}

func _initialize() -> void:
	var a := OS.get_cmdline_user_args()
	_out = a[0]
	var i := 1
	while i + 1 < a.size():
		_opt[a[i].trim_prefix("--")] = a[i + 1]
		i += 2

func _build() -> void:
	var names: PackedStringArray = String(_opt["names"]).split(",")
	var close: bool = _opt["view"] == "close"
	var px := Vector2i(420, 480) if close else Vector2i(300, 300)
	for n in names:
		if _opt["view"] == "bust":
			var p := Portrait.new()
			root.add_child(p)
			p.setup(Vector2i(300, 300), false)
			p.show_unit(n, int(_opt["team"]))
			_cells.append([n, p])
			continue
		var vp := SubViewport.new()
		vp.size = px
		vp.own_world_3d = true
		vp.msaa_3d = Viewport.MSAA_4X
		vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
		root.add_child(vp)
		var env := Environment.new()
		env.background_mode = Environment.BG_COLOR
		env.background_color = Color(0.3, 0.36, 0.24)
		env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
		env.ambient_light_color = Color(0.6, 0.66, 0.78)
		env.ambient_light_energy = 0.6
		env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
		var we := WorldEnvironment.new()
		we.environment = env
		vp.add_child(we)
		var sun := DirectionalLight3D.new()
		sun.light_color = Color(1.0, 0.93, 0.8)
		sun.light_energy = 1.3
		sun.rotation_degrees = Vector3(-50, -35, 0)
		sun.shadow_enabled = true
		vp.add_child(sun)
		var ground := MeshInstance3D.new()
		var pm := PlaneMesh.new()
		pm.size = Vector2(60, 60)
		var gm := StandardMaterial3D.new()
		gm.albedo_color = Color(0.27, 0.36, 0.17)
		gm.roughness = 1.0
		pm.material = gm
		ground.mesh = pm
		vp.add_child(ground)
		var m: Node3D = Models.instantiate(n)
		vp.add_child(m)
		var team := int(_opt["team"])
		var tint := Models.BEAR_FORM_TINT if _opt["form"] == "bear" else Color(0, 0, 0, 0)
		Models.dress(m, n, team, tint)
		m.rotation_degrees.y = 25.0
		if _opt["outline"] == "1":
			for mi: MeshInstance3D in m.find_children("*", "MeshInstance3D", true, false):
				var keep: Array = range(mi.get_surface_override_material_count()).map(mi.get_surface_override_material)
				mi.mesh = Models.outline_mesh(mi.mesh)
				for si in keep.size():
					mi.set_surface_override_material(si, keep[si])
				mi.material_overlay = UnitView.outline_material(team)
		var ap := m.find_child("AnimationPlayer", true, false) as AnimationPlayer
		if ap:
			var clip: String = Models.spec(n)["clips"].get(_opt["clip"], _opt["clip"])
			if not ap.has_animation(clip):
				clip = _opt["clip"]
			if ap.has_animation(clip):
				ap.play(clip)
				ap.seek(ap.get_animation(clip).length * float(_opt["at"]), true)
				ap.pause()
		var cam := Camera3D.new()
		vp.add_child(cam)
		cam.current = true
		if close:
			var box := Portrait._bounds(m)
			var h := maxf(maxf(box.size.y, box.size.x * 0.9), 1.0)
			var mid := Vector3(0, box.position.y + box.size.y * 0.5, 0)
			cam.fov = 26.0
			var d := h * 0.5 / tan(deg_to_rad(13.0)) * 1.16
			cam.look_at_from_position(mid + Vector3(0, sin(0.2), cos(0.2)) * d, mid)
		else:
			cam.fov = 13.0
			var el := deg_to_rad(52.0)
			cam.look_at_from_position(Vector3(0, 1.5, 0) + Vector3(0, sin(el), cos(el)) * 33.0, Vector3(0, 1.5, 0))
		_cells.append([n, vp])

func _process(_dt: float) -> bool:
	_frames += 1
	if _frames == 2:
		_build()
	if _frames < 14:
		return false
	var cols := mini(int(_opt["cols"]), _cells.size())
	var rows := ceili(float(_cells.size()) / cols)
	var px: Vector2i = (_cells[0][1] as SubViewport).size
	var sheet := Image.create(px.x * cols, px.y * rows, false, Image.FORMAT_RGB8)
	for k in _cells.size():
		var img: Image = (_cells[k][1] as SubViewport).get_texture().get_image()
		img.convert(Image.FORMAT_RGB8)
		sheet.blit_rect(img, Rect2i(Vector2i.ZERO, px), Vector2i((k % cols) * px.x, (k / cols) * px.y))
	sheet.save_png(_out)
	print("lineup saved ", _out, " ", sheet.get_size())
	return true
