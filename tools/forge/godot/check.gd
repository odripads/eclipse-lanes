# Loads every .glb given after `--` with Godot's own glTF importer, instantiates the scene and prints
# what the game will see: bones, animations (length, loop, release), materials, triangles, height.
# Exit code 1 if anything required is missing.
extends SceneTree

const UNIT_CLIPS := ["idle", "run", "attack", "cast", "death"]
const TOWER_CLIPS := ["idle", "attack", "destroyed"]

func _find(n: Node, cls: String) -> Array:
	var out := []
	if n.is_class(cls):
		out.append(n)
	for c in n.get_children():
		out.append_array(_find(c, cls))
	return out

func _xf(n: Node) -> Transform3D:
	var t := Transform3D()
	while n is Node3D:
		t = (n as Node3D).transform * t
		n = n.get_parent()
	return t

func _check(path: String) -> bool:
	var doc := GLTFDocument.new()
	var state := GLTFState.new()
	var err := doc.append_from_file(path, state)
	if err != OK:
		print("FAIL %s: append_from_file error %d" % [path, err])
		return false
	var root: Node = doc.generate_scene(state)
	if root == null:
		print("FAIL %s: generate_scene returned null" % path)
		return false
	var ok := true
	var name := path.get_file().get_basename()
	print("== %s" % path)
	var skels := _find(root, "Skeleton3D")
	if skels.is_empty():
		print("  FAIL no Skeleton3D")
		ok = false
	else:
		var sk: Skeleton3D = skels[0]
		var bones := []
		for i in sk.get_bone_count():
			bones.append(sk.get_bone_name(i))
		print("  bones (%d): %s" % [bones.size(), ", ".join(bones)])
	var tris := 0
	var mats := []
	var aabb := AABB()
	var first := true
	for mi in _find(root, "MeshInstance3D"):
		var m: Mesh = mi.mesh
		for s in m.get_surface_count():
			var arr := m.surface_get_arrays(s)
			tris += arr[Mesh.ARRAY_INDEX].size() / 3
			var mat := m.surface_get_material(s)
			mats.append(mat.resource_name if mat else "<none>")
		var bb: AABB = _xf(mi) * m.get_aabb()
		aabb = bb if first else aabb.merge(bb)
		first = false
		if mi.skin == null:
			print("  FAIL mesh '%s' has no skin" % mi.name)
			ok = false
	print("  triangles: %d   materials: %s" % [tris, ", ".join(mats)])
	print("  bind-pose size: %.2f x %.2f x %.2f m (height %.2f m, feet at y=%.2f)" % [aabb.size.x, aabb.size.y, aabb.size.z, aabb.end.y, aabb.position.y])
	if not mats.has("team"):
		print("  WARN no 'team' material")
	var players := _find(root, "AnimationPlayer")
	var want := TOWER_CLIPS if name.begins_with("tower") or name.begins_with("core") else UNIT_CLIPS
	if name.begins_with("tree") or name.begins_with("rock") or name.begins_with("stump") or name.begins_with("bush"):
		want = ["idle"]
	var have := []
	var extras := {}
	var js: Dictionary = state.json
	for a in js.get("animations", []):
		if a.has("extras"):
			extras[a.get("name", "")] = a["extras"]
	if players.is_empty():
		print("  FAIL no AnimationPlayer")
		ok = false
	else:
		var ap: AnimationPlayer = players[0]
		for an in ap.get_animation_list():
			var anim: Animation = ap.get_animation(an)
			have.append(String(an))
			var ex = extras.get(String(an), {})
			print("  anim %-8s %.3fs  tracks %3d  loop %s  release %s" % [an, anim.length, anim.get_track_count(), ex.get("loop", "?"), ex.get("release", "-")])
	for w in want:
		if not have.has(w):
			print("  FAIL missing animation '%s'" % w)
			ok = false
	if want.has("attack") and not extras.get("attack", {}).has("release"):
		print("  FAIL attack has no release in extras")
		ok = false
	root.queue_free()
	print("  %s" % ("OK" if ok else "FAILED"))
	return ok

func _initialize() -> void:
	var all_ok := true
	for p in OS.get_cmdline_user_args():
		if not _check(p):
			all_ok = false
	quit(0 if all_ok else 1)
