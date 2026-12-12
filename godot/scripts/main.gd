extends Node

func _ready() -> void:
	var b := SimBridge.new()
	b.new_match(0, false, 1234)
	b.set_autopilot(true)
	var t0 := Time.get_ticks_msec()
	var n := 0
	while b.winner() < 0 and b.time() < 1800.0:
		b.tick()
		b.take_cues()
		b.take_spawned()
		n += 1
	print("winner=", b.winner(), " time=", b.time(), " ticks=", n, " ms=", Time.get_ticks_msec() - t0, " score=", b.score())
	var mg := MapGen.new()
	t0 = Time.get_ticks_msec()
	mg.build(320, 1024)
	print("mapgen ms=", Time.get_ticks_msec() - t0, " trees=", mg.scatter("trees").size() / 6, " rocks=", mg.scatter("rocks").size() / 6, " grass=", mg.scatter("grass").size() / 6, " flowers=", mg.scatter("flowers").size() / 6)
	get_tree().quit()
