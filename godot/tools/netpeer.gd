extends Node
## One light player of the ten-player online test (tools/netpeers.gd): a Net session and
## a SimBridge stepped the way Battle._frame steps them, with nothing drawn.

const TICK := 1.0 / 30.0

var index := 0
var port := 0
var end_tick := 5400
var line := [0.0, 0.0, 0.0, ""]

var net: Net
var bridge: SimBridge
var rng := RandomNumberGenerator.new()
var acc := 0.0
var orders := 0
var answers := 0
## Ticks this player's own orders took from the click to the sim: summed, and the worst.
var late_sum := 0
var late_worst := 0
## Frames with nothing to step (the player sees a freeze), of all frames played.
var stalled := 0
var frames := 0
## What the player would see as a freeze: gaps between steps past 100 ms, how many, their
## sum and the longest (ms).
var gaps := 0
var gap_sum := 0
var gap_worst := 0
var _stepped_at := 0
## Frozen until then (ms): the whole player, its line included.
var frozen_until := 0
var rejoins := 0
var gone := false
var fault_done := false
var match_no := 0
var _dead := false
var _blinked := false
var _back_at := 0
var _next_order := 0
var _next_slow := 750
var _loaded_at := 0
var _loading := false
var _retry_at := 0
var _token := ""

func label() -> String:
	return "P%d%s" % [index + 1, "" if line[3] == "" else "-" + String(line[3])]

func _ready() -> void:
	rng.seed = 100 + index
	_new_net()
	_join()

func _new_net() -> void:
	net = Net.new()
	net.persist = false
	net.sim_delay_ms = line[0]
	net.sim_jitter_ms = line[1]
	net.sim_loss = line[2]
	net.match_starting.connect(_start)
	net.hashed.connect(_on_hashed)
	net.ended.connect(func(r: String, again: bool) -> void:
		say("ENDED %s (rejoin %s)" % [r, again])
		bridge = null
		if again and not gone:
			_token = net.token if net.token != "" else _token
			_back_at = Time.get_ticks_msec() + 2000)
	net.refused.connect(func(r: String) -> void:
		say("REFUSED %s" % r)
		_retry_at = Time.get_ticks_msec() + 1000)
	net.welcome.connect(_welcome)
	add_child(net)

func say(text: String) -> void:
	print("NETPEER %s %s" % [label(), text])

func _join() -> void:
	_retry_at = 0
	# half the lobby types the same name, or none at all
	var n := "Player" if index % 2 == 0 else "Guest number %d, long" % index
	net.sim_delay_ms = line[0]
	var err := net.join("127.0.0.1", port, n, _token)
	if err != OK:
		_retry_at = Time.get_ticks_msec() + 1000

func _welcome() -> void:
	_token = net.token
	say("WELCOME peer=%d" % net.my_peer)
	if net.phase == Net.Phase.LOBBY:
		# everyone wants the same hero at once; the host sorts it out
		net.pick(index % 2, 3)
		net.pick(index % 2, 3 + index)

func _start(s: Dictionary) -> void:
	match_no = net.match_id
	_stepped_at = 0
	bridge = SimBridge.new()
	bridge.set_match_roster(s["lineup"], int(s["mask"]), false, int(s["seed"]))
	var lv: PackedInt32Array = s["difficulty"]
	for team in 2:
		bridge.set_difficulty(team, lv[team])
	bridge.set_view_seat(int(s["seat"]))
	acc = 0.0
	_next_order = 0
	if line[3] == "quit" and not _blinked:
		# its line breaks while everyone loads: back two seconds later, still loading
		_blinked = true
		say("BROKE while loading")
		net.close()
		bridge = null
		_back_at = Time.get_ticks_msec() + 2000
		return
	_loading = true
	_loaded_at = Time.get_ticks_msec() + rng.randi_range(300, 6000)
	if line[3] == "heavy" and not s["rejoin"]:
		# a computer so busy loading that its line answers nothing for 12 s
		frozen_until = Time.get_ticks_msec() + 12000
		net.process_mode = Node.PROCESS_MODE_DISABLED
	say("START match=%d seat=%d rejoin=%s turns=%d closed=%d" % [match_no, int(s["seat"]), s["rejoin"], net.turns.size(), net.closed])

func _process(dt: float) -> void:
	var now := Time.get_ticks_msec()
	if gone:
		return
	if _dead:
		if now >= _back_at:
			_dead = false
			# a new session comes back with the token; the old one stays as it fell, so
			# the host still holds its line until that times out
			_new_net()
			rejoins += 1
			_back_at = 0
			_join()
			say("REJOINING")
		return
	if _back_at > 0 and now >= _back_at:
		_back_at = 0
		rejoins += 1
		_join()
	if _retry_at > 0 and now >= _retry_at:
		_join()
	if frozen_until > 0:
		if now < frozen_until:
			return
		frozen_until = 0
		net.process_mode = Node.PROCESS_MODE_INHERIT
	if bridge == null:
		return
	if _loading:
		if now >= _loaded_at:
			_loading = false
			net.local_loaded()
		return
	if net.phase != Net.Phase.PLAYING:
		return
	_play(minf(dt, 0.1))
	if match_no == 1:
		_fault()

func _play(dt: float) -> void:
	if bridge.winner() >= 0:
		return
	if net.catching_up:
		net.catch_up(bridge, 6.0)
		_stepped_at = 0
		acc = 0.0
		return
	acc += dt * net.pace()
	frames += 1
	var steps := 0
	while acc >= TICK and bridge.winner() < 0:
		if not net.ready_for(bridge.ticks() + 1):
			acc = minf(acc, TICK * 2.0)
			if steps == 0:
				stalled += 1
			break
		net.apply_turn(bridge)
		bridge.tick()
		net.ticked(bridge)
		acc -= TICK
		steps += 1
		var now := Time.get_ticks_msec()
		if _stepped_at > 0 and now - _stepped_at > 100:
			gaps += 1
			gap_sum += now - _stepped_at
			gap_worst = maxi(gap_worst, now - _stepped_at)
		_stepped_at = now
		if steps >= 4:
			acc = 0.0
			break
	bridge.take_cues()
	bridge.take_spawned()
	var t := bridge.ticks()
	if t >= _next_order:
		_next_order = t + rng.randi_range(8, 30)
		_order(t)

func _order(t: int) -> void:
	orders += 1
	var me := net.my_seat
	var u := bridge.units()
	var at := Vector2(u[me * Defs.U_STRIDE + Defs.U_X], u[me * Defs.U_STRIDE + Defs.U_Y])
	var near := at + Vector2(rng.randf_range(-600, 600), rng.randf_range(-600, 600))
	near = near.clamp(Vector2(100, 100), Vector2(Defs.SIZE - 100.0, Defs.SIZE - 100.0))
	var foe := SimBridge.fountain(1 if me < 5 else 0)
	var kind := SimBridge.CMD_GROUND
	var args := []
	match rng.randi_range(0, 13):
		0:
			kind = SimBridge.CMD_LEARN
			args = [rng.randi_range(0, 3)]
		1, 2:
			kind = SimBridge.CMD_BUY
			args = [rng.randi_range(0, SimBridge.shop().size() - 1)]
		3, 4:
			kind = SimBridge.CMD_CAST
			args = [rng.randi_range(0, 3), near.x, near.y]
		5:
			kind = SimBridge.CMD_PING
			args = [near.x, near.y]
		6:
			kind = SimBridge.CMD_CHAT
			args = [rng.randi_range(0, 3), near.x, near.y]
		7:
			kind = SimBridge.CMD_DELIVER
		8:
			kind = SimBridge.CMD_FORTIFY
		9:
			kind = SimBridge.CMD_USE_SLOT
			args = [rng.randi_range(0, 5), near.x, near.y]
		_:
			var to := at.lerp(foe, 0.3)
			args = [to.x, to.y, true]
	net.send_order(SimBridge.command_bytes(kind, args), func(_r: Variant) -> void:
		answers += 1
		var took := bridge.ticks() - t
		late_sum += took
		late_worst = maxi(late_worst, took))

func _fault() -> void:
	var t := bridge.ticks()
	match String(line[3]):
		"slow":
			if t >= _next_slow:
				_next_slow = t + 750
				frozen_until = Time.get_ticks_msec() + 1500
				net.process_mode = Node.PROCESS_MODE_DISABLED
		"crash":
			if not fault_done and t >= end_tick / 3:
				_die(12000)
		"wave":
			if not fault_done and t >= end_tick / 2:
				_die(6000)
		"drift":
			# a fault in this player's sim alone: a setting nobody else saw change
			if not fault_done and t >= end_tick * 4 / 5:
				fault_done = true
				say("DRIFT tick=%d" % t)
				var on := bool(bridge.hero_state(net.my_seat)["auto_buy"])
				bridge.exec_command(net.my_seat, SimBridge.command_bytes(SimBridge.CMD_AUTO_BUY, [not on]))
		"quit":
			if not fault_done and t >= end_tick * 2 / 3:
				fault_done = true
				gone = true
				say("QUIT tick=%d" % t)
				net.leave()
				bridge = null

## Silence: nothing sent or read any more, the line left for ENet to time out.
func _die(away_ms: int) -> void:
	fault_done = true
	_dead = true
	say("SILENT tick=%d" % bridge.ticks())
	bridge = null
	net.process_mode = Node.PROCESS_MODE_DISABLED
	_back_at = Time.get_ticks_msec() + away_ms

func _on_hashed(t: int, h: int) -> void:
	if t % 900 == 0:
		print("NETPEER HASH %d %d %d" % [match_no, t, h])

func status() -> String:
	return "NETPEER STATUS %s match=%d phase=%d seat=%d tick=%d closed=%d delay=%d rtt=%d orders=%d/%d click=%.1f/%d stalled=%d/%d freezes=%d/%.1fs/%dms rejoins=%d%s" % [
		label(), match_no, net.phase, net.my_seat, bridge.ticks() if bridge else -1, net.closed, net.delay, net.ping_ms(),
		answers, orders, float(late_sum) / maxf(1.0, answers), late_worst, stalled, frames, gaps, gap_sum / 1000.0, gap_worst, rejoins,
		" GONE" if gone else (" DEAD" if _dead else (" CATCHING UP" if net.catching_up else ""))]
