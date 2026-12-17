class_name NetTest
extends Node
## The online test (tools/nettest.sh): two headless processes, `--net-test host` and
## `--net-test join`, play one match through the whole client (Main, Battle, Net) over
## localhost or any address, with the link simulator on if asked. Each gives its hero
## scripted orders through the calls the controls use (Battle.order_at, learn, buy, ping,
## the courier, the chat wheel, a talent, Battle.issue for the rest, item drags and
## backpack sales included), so every order
## travels as a command and comes back at its tick. The host's Net checks every 30th
## tick's state hash against the client's. Once the client has matched the end tick's,
## the host prints NETTEST KILL; the script kills the client (kill -9: no goodbye) and
## the host checks that the match waits for it a moment, plays on and hands its hero to
## the bots, who move it: NETTEST OK.
##   --net-test host|join      --net-ip A (default 127.0.0.1)    --net-port P
##   --net-seconds S           sim seconds to play before the kill (default 180)
##   --sim-delay MS  --sim-jitter MS  --sim-loss F      the link simulator (Net)
## Both print a NETTEST HASH line every 30 sim seconds (the script compares them too)
## and a NETTEST STATUS line every 10 s.
##
## `--net-test host10` is the ten-player test's host (tools/nettest10.sh): it waits for a
## full lobby (a full client and eight light players, tools/netpeers.gd), plays the match
## while some of them freeze, crash, rejoin and quit, checks that everyone who should be
## in it is, hash for hash, then takes the session back to the lobby, plays a short
## rematch, and loses every other player at once.

## The host plays Bramgar on Dawn, the client Vespera on Dusk: both have summons, so
## unit orders travel too.
const HOST_HERO := 14
const JOIN_HERO := 15

var main: Node
var net: Net
var hosting := true
var end_tick := 5400
var rng := RandomNumberGenerator.new()
var orders := 0
## Item drags (between the six slots and the backpack) the sim carried out.
var drags := 0
var _next_order := 0
var _next_status := 0
var _stall_frames := 0
var _frames := 0
var _refusal := ""
var _done := false
## The ten-player test: which match this is, the time the host's clock spent standing
## still (ms: in all, and the longest single wait) and what it sent.
var ten := false
var match_no := 0
var still_ms := 0
var still_worst := 0
var sent_bytes := 0
var sent_peak := 0
var got_bytes := 0
var _still_from := -1
var _last_tick := -1
var _last_stat := 0
var _losing := false

func run(m: Node, a: Dictionary) -> void:
	main = m
	net = m.net
	hosting = String(a.get("net-test", "host")) != "join"
	ten = String(a.get("net-test", "host")) == "host10" or a.has("ten")
	var port := int(a.get("net-port", str(Net.PORT)))
	var seconds := maxf(30.0, float(a.get("net-seconds", "180")))
	end_tick = ceili(seconds * 30.0 / Net.HASH_EVERY) * Net.HASH_EVERY
	net.persist = false
	net.sim_delay_ms = float(a.get("sim-delay", "0"))
	net.sim_jitter_ms = float(a.get("sim-jitter", "0"))
	net.sim_loss = float(a.get("sim-loss", "0"))
	Engine.max_fps = 60
	rng.seed = 11 if hosting else 23
	net.hashed.connect(_on_hashed)
	net.ended.connect(_on_ended)
	net.refused.connect(_on_refused)
	print("NETTEST %s port=%d end_tick=%d link=%.0f+-%.0fms loss=%.3f build=%s platform=%s" % [
		"host" if hosting else "join", port, end_tick, net.sim_delay_ms, net.sim_jitter_ms,
		net.sim_loss, Net.short_build(Net.build_id()), SimBridge.platform()])
	net.match_starting.connect(func(_s: Dictionary) -> void: match_no = net.match_id)
	if hosting and ten:
		_host_ten(port, seconds)
	elif hosting:
		_host(port, seconds)
	else:
		_join(String(a.get("net-ip", "127.0.0.1")), port, seconds)

# ------------------------------------------------------------------ host

func _host(port: int, seconds: float) -> void:
	var err := net.host(port, "Host", false)
	if err != OK:
		_fail("can't host on port %d (error %d)" % [port, err])
		return
	net.pick(0, HOST_HERO)
	print("NETTEST LISTEN %d" % port)
	var joined: bool = await _until(_client_in_lobby, 180.0)
	if not joined:
		_fail("no client took Dusk in the lobby")
		return
	var why := net.start_match()
	if why != "":
		_fail("start: %s" % why)
		return
	var started: bool = await _until(_playing, 300.0)
	if not started:
		_fail("the match never started (phase %d, waiting for '%s')" % [net.phase, net.waiting_for])
		return
	print("NETTEST GO seat=%d delay=%d" % [net.my_seat, net.delay])
	var synced: bool = await _until(_reached_end, seconds * 2.0 + 300.0)
	if _done:
		return
	if not synced:
		_fail("the client never matched tick %d (matched to %d)" % [end_tick, net.hash_ticks])
		return
	var b: Battle = main.battle
	var seat := _client_seat()
	print("NETTEST SYNC checks=%d matched_to=%d tick=%d orders=%d delay=%d rtt=%d" % [
		net.hash_checks, net.hash_ticks, b.bridge.ticks(), orders, net.delay, net.ping_ms()])
	print("NETTEST KILL")
	# gone without a goodbye: the match waits for it a moment, then plays on, and ENet's
	# timeout brings the Leave that hands its hero to the bots
	var kill_tick := b.bridge.ticks()
	var waited := false
	var deadline := Time.get_ticks_msec() + 90000
	while seat < 0 or b.bridge.is_human(seat):
		if net.waiting_for != "":
			waited = true
		if Time.get_ticks_msec() > deadline:
			_fail("the client's hero (seat %d) never went to the bots" % seat)
			return
		await get_tree().process_frame
	var leave_tick := b.bridge.ticks()
	var start := _pos(b, seat)
	var moved := 0.0
	deadline = Time.get_ticks_msec() + 90000
	while moved < 60.0 or b.bridge.ticks() < leave_tick + 300:
		moved = maxf(moved, _pos(b, seat).distance_to(start))
		if Time.get_ticks_msec() > deadline or b.bridge.winner() >= 0:
			break
		await get_tree().process_frame
	if moved < 60.0:
		_fail("the bots don't move the client's hero (moved %.0f since tick %d)" % [moved, leave_tick])
		return
	if not waited:
		_fail("the match never waited for the client after it was killed")
		return
	print("NETTEST OK checks=%d matched_to=%d tick=%d kill_tick=%d leave_tick=%d moved=%.0f waited=%s orders=%d drags=%d delay=%d rtt=%d" % [
		net.hash_checks, net.hash_ticks, b.bridge.ticks(), kill_tick, leave_tick, moved, waited, orders,
		drags, net.delay, net.ping_ms()])
	_quit(0)

# ------------------------------------------------------------------ ten players

func _host_ten(port: int, seconds: float) -> void:
	var err := net.host(port, "Host", false)
	if err != OK:
		_fail("can't host on port %d (error %d)" % [port, err])
		return
	net.pick(0, HOST_HERO)
	print("NETTEST LISTEN %d" % port)
	var full: bool = await _until(_lobby_full, 240.0)
	if not full:
		_fail("the lobby never filled (%d players)" % net.roster().size())
		return
	# let the late picks land
	await get_tree().create_timer(3.0).timeout
	var heroes := {}
	var names := {}
	for p: Dictionary in net.roster():
		heroes[int(p["hero"])] = true
		names[String(p["name"])] = true
		print("NETTEN LOBBY peer=%d %s team=%d hero=%d" % [p["peer"], p["name"], p["team"], p["hero"]])
	if net.team_count(0) != 5 or net.team_count(1) != 5 or heroes.size() != 10:
		_fail("a bad lobby: %d against %d, %d heroes" % [net.team_count(0), net.team_count(1), heroes.size()])
		return
	if names.size() != 10:
		_fail("only %d different names for 10 players" % names.size())
		return
	var why := net.start_match()
	if why != "":
		_fail("start: %s" % why)
		return
	var started: bool = await _until(_playing, 300.0)
	if not started:
		_fail("the match never started (waiting for '%s')" % net.waiting_for)
		return
	print("NETTEST GO seat=%d delay=%d" % [net.my_seat, net.delay])
	var began := Time.get_ticks_msec()
	# the one who quits is the only player missing at the end
	var all_in: bool = await _until(_matched_to.bind(end_tick, 9), seconds * 2.0 + 300.0)
	if _done:
		return
	_report(Time.get_ticks_msec() - began)
	if not all_in:
		_fail("not everyone matched tick %d" % end_tick)
		return
	var b: Battle = main.battle
	var humans := 0
	for seat in 10:
		if b.bridge.is_human(seat):
			humans += 1
	if humans != 9:
		_fail("%d humans in the match, not 9" % humans)
		return
	# the rematch, straight from a running match: every player is pulled along
	main._on_online_leave("rematch")
	await get_tree().create_timer(2.0).timeout
	print("NETTEN REMATCH %d players" % net.roster().size())
	still_ms = 0
	still_worst = 0
	sent_bytes = 0
	sent_peak = 0
	got_bytes = 0
	_last_tick = -1
	_next_order = 0
	why = net.start_match()
	if why != "":
		_fail("rematch: %s" % why)
		return
	started = await _until(_playing, 300.0)
	if not started:
		_fail("the rematch never started (waiting for '%s')" % net.waiting_for)
		return
	began = Time.get_ticks_msec()
	all_in = await _until(_matched_to.bind(1200, 9), 200.0)
	if _done:
		return
	_report(Time.get_ticks_msec() - began)
	if not all_in:
		_fail("the rematch: not everyone matched tick 1200")
		return
	b = main.battle
	print("NETTEST KILL")
	var kill_ms := Time.get_ticks_msec()
	var alone: bool = await _until(func() -> bool:
		for seat in 10:
			if seat != net.my_seat and b.bridge.is_human(seat):
				return false
		return true, 90.0)
	if not alone:
		_fail("seats still held by players who are gone")
		return
	var left := b.bridge.ticks()
	var on: bool = await _until(func() -> bool: return b.bridge.ticks() >= left + 300, 60.0)
	if not on:
		_fail("the match didn't go on with the bots")
		return
	print("NETTEST OK all nine gone and replaced within %d ms, checks=%d" % [
		Time.get_ticks_msec() - kill_ms, net.hash_checks])
	_quit(0)

func _lobby_full() -> bool:
	return net.roster().size() == 10

## Is everyone still here in step with the host up to tick `t`, at least `n` players (the
## host among them)?
func _matched_to(t: int, n: int) -> bool:
	if _done or not net.desync.is_empty():
		return true
	var ok := 1
	for id: int in net.players:
		var p: Dictionary = net.players[id]
		if id != 1 and bool(p["connected"]) and int(p["hash_tick"]) >= t:
			ok += 1
	return ok >= n and main.battle.bridge.ticks() >= t

func _gauge(t: int) -> void:
	var now := Time.get_ticks_msec()
	if t != _last_tick:
		if _still_from >= 0 and _last_tick >= 0:
			# a tick takes 33 ms: what is over two of them is a wait
			var still := now - _still_from - 67
			if still > 0:
				still_ms += still
				still_worst = maxi(still_worst, still)
				if still > 400:
					print("NETTEN STOOD STILL %d ms at tick %d" % [still, t])
		_last_tick = t
		_still_from = now
	if now - _last_stat >= 1000 and net.enet != null and net.enet.host != null:
		_last_stat = now
		var out := int(net.enet.host.pop_statistic(ENetConnection.HOST_TOTAL_SENT_DATA))
		sent_bytes += out
		sent_peak = maxi(sent_peak, out)
		got_bytes += int(net.enet.host.pop_statistic(ENetConnection.HOST_TOTAL_RECEIVED_DATA))

func _report(wall_ms: int) -> void:
	var t: int = main.battle.bridge.ticks()
	print("NETTEN REPORT match=%d tick=%d wall=%.1fs sim=%.1fs stood_still=%.1fs worst=%dms upload=%.0fkbps peak=%.0fkbps download=%.0fkbps checks=%d delay=%d" % [
		match_no, t, wall_ms / 1000.0, t / 30.0, still_ms / 1000.0, still_worst, sent_bytes * 8.0 / maxf(1.0, wall_ms),
		sent_peak * 8.0 / 1000.0, got_bytes * 8.0 / maxf(1.0, wall_ms), net.hash_checks, net.delay])
	for id: int in net.players:
		var p: Dictionary = net.players[id]
		print("NETTEN PLAYER %d %s seat=%d connected=%s tick=%d matched_to=%d rtt=%.0f catching_up=%s" % [
			id, p["name"], p["seat"], p["connected"], p["tick"], p["hash_tick"], p["rtt"], p["catching_up"]])

func _client_in_lobby() -> bool:
	for id: int in net.players:
		var p: Dictionary = net.players[id]
		if id != 1 and bool(p["connected"]) and int(p["team"]) == 1 and int(p["hero"]) == JOIN_HERO:
			return true
	return false

func _client_seat() -> int:
	for id: int in net.players:
		if id != 1:
			return int(net.players[id]["seat"])
	return -1

func _reached_end() -> bool:
	return net.hash_ticks >= end_tick or not net.desync.is_empty() or _done

# ------------------------------------------------------------------ client

func _join(ip: String, port: int, seconds: float) -> void:
	# the host may still be starting up: keep trying for a while
	var deadline := Time.get_ticks_msec() + 180000
	while true:
		_refusal = ""
		if net.join(ip, port, "Guest") == OK:
			var answered: bool = await _until(_answered, 20.0)
			if answered and net.phase == Net.Phase.LOBBY:
				break
		if Time.get_ticks_msec() > deadline:
			_fail("couldn't join %s:%d (%s)" % [ip, port, _refusal])
			return
		net.close()
		await get_tree().create_timer(1.0).timeout
	print("NETTEST JOINED peer=%d" % net.my_peer)
	net.pick(1, 18 if ten else JOIN_HERO)
	var started: bool = await _until(_playing, 300.0)
	if not started:
		_fail("the match never started here")
		return
	print("NETTEST GO seat=%d delay=%d" % [net.my_seat, net.delay])
	if ten:
		_lose_line()
	# play on until the script kills this process; a safety stop in case it never does
	await get_tree().create_timer(seconds * 2.0 + 600.0).timeout
	_fail("never killed")

func _answered() -> bool:
	return net.phase == Net.Phase.LOBBY or net.role == Net.Role.NONE

# ------------------------------------------------------------------ both

func _process(_dt: float) -> void:
	var b: Battle = main.battle if main != null else null
	if _done or b == null or b.loading or net.phase != Net.Phase.PLAYING:
		return
	_frames += 1
	if net.wait_text() != "":
		_stall_frames += 1
	var t := b.bridge.ticks()
	if hosting and ten:
		_gauge(t)
	if t >= _next_order and b.bridge.winner() < 0 and net.desync.is_empty() and not net.catching_up:
		_next_order = t + rng.randi_range(12, 50)
		_order(b)
	var now := Time.get_ticks_msec()
	if now >= _next_status:
		_next_status = now + 10000
		print("NETTEST STATUS tick=%d closed=%d delay=%d rtt=%d checks=%d matched_to=%d stalled=%d/%d orders=%d drags=%d wait='%s'" % [
			t, net.closed, net.delay, net.ping_ms(), net.hash_checks, net.hash_ticks, _stall_frames, _frames,
			orders, drags, net.wait_text()])

## One scripted order, picked at random, through the controls' own calls.
func _order(b: Battle) -> void:
	orders += 1
	var me := b.me_pos()
	var foe_base := SimBridge.fountain(1 - Defs.me_team)
	var edge := Vector2(Defs.SIZE, Defs.SIZE) - Vector2(100, 100)
	var near := (me + Vector2(rng.randf_range(-700, 700), rng.randf_range(-700, 700))).clamp(Vector2(100, 100), edge)
	if b.bridge.skill_points(Defs.me) > 0 and rng.randf() < 0.7:
		for s: int in [3, 0, 1, 2]:
			if b.bridge.can_learn(s):
				b.learn(s)
				return
	match rng.randi_range(0, 15):
		0, 1, 2:
			b.order_at(me.lerp(foe_base, 0.25), true)
		3, 4:
			b.order_at(near, false)
		5:
			b.issue(SimBridge.CMD_CAST, [rng.randi_range(0, 3), near.x, near.y])
		6:
			b.buy(rng.randi_range(0, b.shop_items.size() - 1))
		7:
			b.ping(near)
		8:
			b.issue(SimBridge.CMD_STOP if rng.randf() < 0.5 else SimBridge.CMD_HOLD, [])
		9:
			b.courier(true)
		10:
			b.toggle_auto_buy()
		11:
			var mine := b.bridge.owned_controllables(Defs.me)
			for u: int in mine:
				b.issue(SimBridge.CMD_UNIT_GROUND, [u, near.x, near.y, true])
			if mine.is_empty():
				b.issue(SimBridge.CMD_USE_SLOT, [rng.randi_range(0, 5), near.x, near.y])
		12:
			b.fire_chat_wheel(rng.randi_range(0, Defs.CHAT_LABEL.size() - 1), near)
		13, 14:
			# drag a held item between the six slots and the backpack, or sell one from it
			var st := b.bridge.hero_state(Defs.me)
			var held: PackedInt32Array = st.get("slots", PackedInt32Array())
			var pack: PackedInt32Array = st.get("backpack", PackedInt32Array())
			var full := func(a: PackedInt32Array) -> Array:
				var at := []
				for k in a.size():
					if a[k] >= 0:
						at.append(k)
				return at
			var from_held: Array = full.call(held)
			var from_pack: Array = full.call(pack)
			var moved := func(r: Variant) -> void:
				if r == true:
					drags += 1
			if not from_pack.is_empty() and rng.randf() < 0.25:
				b.issue(SimBridge.CMD_SELL_BACKPACK, [pack[from_pack[rng.randi_range(0, from_pack.size() - 1)]]])
			elif not from_held.is_empty() and (from_pack.is_empty() or rng.randf() < 0.5):
				b.issue(SimBridge.CMD_MOVE_ITEM, [0, from_held[rng.randi_range(0, from_held.size() - 1)], 1,
					rng.randi_range(0, pack.size() - 1)], moved)
			elif not from_pack.is_empty():
				b.issue(SimBridge.CMD_MOVE_ITEM, [1, from_pack[rng.randi_range(0, from_pack.size() - 1)], 0,
					rng.randi_range(0, held.size() - 1)], moved)
		_:
			if int(b.stats.get("talent_points", 0)) > 0:
				b.pick_talent(rng.randi_range(0, 1))
			else:
				b.quick_buy()

func _playing() -> bool:
	var b: Battle = main.battle
	return b != null and not b.loading and net.phase == Net.Phase.PLAYING

static func _pos(b: Battle, seat: int) -> Vector2:
	var o := seat * Defs.U_STRIDE
	return Vector2(b.cur[o + Defs.U_X], b.cur[o + Defs.U_Y])

func _on_hashed(t: int, h: int) -> void:
	if t % 900 == 0 and ten:
		print("NETTEN HASH %d %d %d" % [match_no, t, h])
	elif t % 900 == 0:
		print("NETTEST HASH %d %d" % [t, h])

## The ten-player test's full client loses its line at a quarter of the match, and its
## player presses Rejoin: the same path, from the Disconnected screen to the hero.
func _lose_line() -> void:
	await _until(func() -> bool: return main.battle != null and main.battle.bridge.ticks() >= end_tick / 4, 3600.0)
	_losing = true
	print("NETTEN LINE LOST tick=%d" % main.battle.bridge.ticks())
	net._handle_drop(1)
	await get_tree().create_timer(3.0).timeout
	main._on_online_leave("rejoin")
	var back: bool = await _until(func() -> bool: return _playing() and not net.rejoining and not net.catching_up, 120.0)
	if not back:
		_fail("the rejoin never got back into the match (phase %d)" % net.phase)
		return
	_losing = false
	print("NETTEN LINE BACK tick=%d seat=%d human=%s" % [main.battle.bridge.ticks(), net.my_seat, main.battle.bridge.is_human(net.my_seat)])

func _on_ended(reason: String, rejoin: bool) -> void:
	if _losing and rejoin:
		print("NETTEN LINE ended: %s" % reason)
		return
	_fail("the session ended: %s" % reason)

func _on_refused(reason: String) -> void:
	_refusal = reason

## Wait (frame by frame) until `cond` holds: false when `secs` run out first.
func _until(cond: Callable, secs: float) -> bool:
	var stop := Time.get_ticks_msec() + int(secs * 1000.0)
	while not bool(cond.call()):
		if _done or Time.get_ticks_msec() > stop:
			return false
		await get_tree().process_frame
	return true

func _fail(reason: String) -> void:
	if _done:
		return
	print("NETTEST FAIL %s: %s" % ["host" if hosting else "join", reason])
	_quit(1)

func _quit(code: int) -> void:
	_done = true
	net.close()
	get_tree().quit(code)
