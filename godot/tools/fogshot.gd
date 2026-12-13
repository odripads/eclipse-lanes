extends SceneTree
## Fog-of-war screenshots: a seeded autopilot match, snapped at a few moments with the
## camera on the player's hero and on the edge of Dawn's sight. Windowed only:
##   godot --path godot -s tools/fogshot.gd -- --dir OUT [--seed 7] [--hero 8]
## or one still of a spot: ... -- --dir OUT --at X,Y [--zoom Z] [--name NAME]

var dir := ""

func _initialize() -> void:
	_run.call_deferred()

func _run() -> void:
	var args := {}
	var a := OS.get_cmdline_user_args()
	for i in a.size():
		if a[i].begins_with("--") and i + 1 < a.size():
			args[a[i].substr(2)] = a[i + 1]
	dir = String(args.get("dir", "user://fogshot"))
	DirAccess.make_dir_recursive_absolute(dir)
	var w := root
	w.content_scale_mode = Window.CONTENT_SCALE_MODE_VIEWPORT
	w.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_KEEP
	w.content_scale_size = Vector2i(1920, 1080)
	var world := World.new()
	root.add_child(world)
	world.build()
	world.set_quality("balanced")
	var audio := Sfx.new()
	root.add_child(audio)
	audio.toggle_mute()
	await world.render_minimap()
	var b := Battle.new()
	root.add_child(b)
	b.start(world, audio, int(args.get("hero", "8")), false, int(args.get("seed", "7")))
	b.bridge.set_autopilot(true)
	b.input_enabled = false
	if b.loading:
		await b.loaded
	if args.has("at"):
		# --at X,Y [--zoom Z]: one still of that spot (sim units) a few seconds in
		var xy := String(args["at"]).split(",")
		for k in 30 * 3:
			b.bridge.tick()
		b.cur = b.bridge.units()
		b.prev = b.cur
		b.rig.follow = false
		var z := float(args.get("zoom", "0.8"))
		b.rig.zoom = z
		b.rig.zoom_goal = z
		b.rig.jump(Vector2(float(xy[0]), float(xy[1])))
		await _wait(1.5)
		await _snap(String(args.get("name", "spot")))
		quit()
		return
	for t in [150.0, 420.0]:
		while b.bridge.time() < t and b.bridge.winner() < 0:
			b.bridge.tick()
		b.bridge.take_cues()
		b.bridge.take_spawned()
		b.cur = b.bridge.units()
		b.prev = b.cur
		b.acc = 0.0
		b.rig.follow = false
		var me := b.me_pos()
		for k in 2:
			b.rig.zoom = 1.3
			b.rig.zoom_goal = 1.3
			b.rig.jump(me if k == 0 else me.lerp(Vector2(4000, 800), 0.35))
			await _wait(1.2)
			await _snap("fog_%d_%s" % [int(t), "hero" if k == 0 else "edge"])
	# cost: the fog's script time per frame, and the GPU frame time with the pass on and off
	var vp := root.get_viewport_rid()
	RenderingServer.viewport_set_measure_render_time(vp, true)
	var fog: Fog = Fog.current
	var mesh: Node3D = fog.get_child(0)
	for on in [true, false, true, false]:
		mesh.visible = on
		await _wait(0.5)
		Perf.take()
		var cpu := 0
		var gpu := 0.0
		var frames := 0
		var t := Time.get_ticks_msec()
		while Time.get_ticks_msec() - t < 3000:
			await process_frame
			var d := Perf.take()
			cpu += int(d["usec"].get("fog", 0))
			gpu += RenderingServer.viewport_get_measured_render_time_gpu(vp)
			frames += 1
		print("FOGCOST pass=%s frames=%d script=%.3f ms/frame gpu=%.3f ms/frame" % [on, frames, cpu / 1000.0 / frames, gpu / frames])
	quit()

func _wait(s: float) -> void:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < s * 1000.0:
		await process_frame

func _snap(name: String) -> void:
	await RenderingServer.frame_post_draw
	var img := root.get_texture().get_image()
	img.save_png(dir.path_join(name + ".png"))
	print("shot ", name)
