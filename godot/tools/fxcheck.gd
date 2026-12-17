extends "res://tools/fxsheet.gd"
## Spell effect checks: draws and pieces per cast, pipelines compiled while casting (no hero
## models in the way), everything back in its pool at the end, units dying under an effect,
## a restart and the quit itself.
##   sh tools/offscreen.sh --fixed-fps 30 -s tools/fxcheck.gd -- none [--quality low]

func _sheet() -> void:
	var bad := 0
	var most := 0
	fx.clear_transient()
	for k in 30:
		_idle(0.1)
		await process_frame
	var c0 := _compiled()
	var p0 := _pipes()
	_frame(here, 16.0)
	var had := Fx._res.keys()
	for pass_ in 2:
		for h in 16:
			for s in [0, 1, 2, 3, 9]:
				var sc := _script(h, s)
				if sc.is_empty():
					continue
				clock = -DT
				var draws := 0
				var bits := 0
				for f in 75:
					clock += DT
					_step(sc, h, s, 0)
					var b := 0
					for p: Fx.Kit.Piece in fx._kit._live:
						if p.node is MultiMeshInstance3D:
							b += (p.node as MultiMeshInstance3D).multimesh.instance_count
					draws = maxi(draws, fx._kit.count())
					bits = maxi(bits, b)
					if pass_ == 0 or f % 5 == 0:
						await process_frame
				for k in 25:   # its own pieces only
					_idle(0.1)
				if pass_ == 0:
					most = maxi(most, draws)
					if draws > 12 or bits > 200:
						bad += 1
						print("  over budget %d:%d %s draws %d pieces %d" % [h, s, NAMES[h][mini(s, 3)], draws, bits])
					if _pipes() != p0:
						print("  compiled in %d:%d %s -> %s" % [h, s, p0, _pipes()])
						p0 = _pipes()
		for k in 60:
			_idle(0.1)
			await process_frame
		print("pass %d: live pieces %d, zones %d, missiles %d, live nodes %d, fx nodes %d, orphans %d" % [pass_, fx._kit.count(), fx._zones.size(),
			fx._missiles.size(), fx._live.size() + fx._live_sim.size(), _count(fx), int(Performance.get_monitor(Performance.OBJECT_ORPHAN_NODE_COUNT))])
	for far in range(60, 1000, 47):
		for hs: Array in [[0, 0, 1], [0, 0, 8], [2, 2, 3], [6, 0, 8], [10, 3, 4], [4, 0, 21], [13, 1, 2], [14, 1, 2]]:
			fx.spell(hs[2], 0, here, here + Vector2.from_angle(far) * far, 40, 0.4, hs[0], hs[1])
		for hs: Array in [[13, 0, 1, 700, 70]]:
			fx.spell(hs[2], 0, here, here + Vector2.from_angle(far) * hs[3], hs[4], 0.35, hs[0], hs[1])
		for k in 30:
			_idle(0.1)
		await process_frame
	print("built after warm-up: ", Fx._res.keys().filter(func(k) -> bool: return not had.has(k)))
	print("most draws %d, casts over budget %d, pipelines compiled %d" % [most, bad, _compiled() - c0])
	# a unit an effect follows is freed under it; a lasting area is cut off; then a restart
	var v := Node3D.new()
	root.add_child(v)
	var C := (fx._book[2] as Object).get_script() as GDScript
	fx._kit.play(Fx.Kit.one("ice"), Vector3.ZERO, 0.0, {follow = v, life = 1.0})
	fx._kit.mark(Fx.Kit.QUAKE, Vector3.ZERO, Vector2(2, 2), 0.0, {follow = v, life = 1.0})
	_idle(DT)
	v.free()
	for k in 40:
		_idle(DT)
		await process_frame
	print("followed unit freed: live pieces ", fx._kit.count())
	clock = -DT
	for f in 12:   # leave a swarm, a grove and a missile running, restart, then quit under them
		clock += DT
		for hs: Array in [[8, 3], [6, 1], [9, 1], [12, 3]]:
			_step(_script(hs[0], hs[1]), hs[0], hs[1], 0)
		await process_frame
	fx.clear_transient()
	print("restart: live pieces ", fx._kit.count())
	clock = -DT
	for f in 12:
		clock += DT
		_step(_script(3, 3), 3, 3, 0)
		_step(_script(14, 3), 14, 3, 0)
		await process_frame
	fx.queue_free()   # the battle goes with effects in the air, caches cleared as main.gd does
	units.queue_free()
	await process_frame
	await process_frame
	Fx._res.clear()
	print("fxcheck done")

func _count(n: Node) -> int:
	var k := 1
	for c in n.get_children():
		k += _count(c)
	return k
