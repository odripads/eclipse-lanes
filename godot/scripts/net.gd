class_name Net
extends Node
## Online play (Play Online): deterministic lockstep over ENet, relayed through the host.
##
## Every peer runs the whole Rust sim. A player's order travels as a command (seat, seq,
## kind and arguments: SimBridge.command_bytes) to the host, which closes one turn per
## tick: the orders that came in, in arrival order, for tick `now + delay`. Every peer
## applies turn N just before it steps tick N (Battle._frame) and never steps past the last
## tick the host has closed, so every peer steps the same orders at the same ticks. Every
## 30 ticks each client sends the host its SimBridge.state_hash; the host compares it
## with its own and stops the match loudly on a mismatch (a desync is a bug, never patched
## over).
##
## The delay follows the links: half the round trip plus twice its jitter, 2 to 6 ticks
## (67-200 ms), of the worst line, or with four clients and more of the worst but the
## slowest quarter (those see the match a moment later instead of slowing everyone's
## clicks). Clients keep a steady distance behind the host's clock, wide enough for their
## own line's jitter (`pace`). The host waits for a peer that falls behind, under a
## "Waiting for" banner, but only as long as that peer's patience lasts: it runs down
## while others wait and comes back slowly, so one bad line can't stop the rest again and
## again. A player who drops is handed to the bots by a Leave command in the next turn and
## may rejoin the running match: the host sends the turn log (packed, in pieces, so the
## other lines keep their turns), the client fast-forwards to the present and a Join
## command gives the seat back. With three players and more, one whose state alone differs
## from the host's is dropped the same way, and can rejoin from the log.
##
## Transport: one ENetMultiplayerPeer, reliable and ordered for everything but pings,
## progress reports and the waiting banner (unreliable). Turns and orders also go out a
## second time, unreliably, the last few turns in each packet: a lost packet is then made
## good by the next instead of a resend a round trip later. What a client says about a
## match carries the match's number, so a straggler's words from the last one never count
## in the next. The link simulator (--sim-delay,
## --sim-jitter, --sim-loss) holds every send back: reliable messages stay in order and a
## "lost" one comes a resend later, holding up the rest; a "lost" unreliable one is dropped.

signal lobby_changed
## Joining: the host let us in (`welcome`) or turned us away (`refused`, with the reason).
signal welcome
signal refused(reason: String)
## A match is starting (or being rejoined): Main builds the Battle from `setup`.
signal match_starting(setup: Dictionary)
## The session is over for this peer: `reason` to show, and whether rejoining may work.
signal ended(reason: String, can_rejoin: bool)
## A line for the match's banner (a player left, came back, the bots took over...).
signal notice(text: String)
## The router's answer to the UPnP request (see `upnp_text`).
signal upnp_done
## Every 30th tick this peer stepped, with its state hash (the net test prints them).
signal hashed(tick: int, hash: int)

const PORT := 24680
## Bumped when the messages change: peers of different builds never talk anyway (build_id).
const PROTOCOL := 2
const TICK_MS := 1000.0 / 30.0
const HASH_EVERY := 30
const MIN_DELAY := 2
const MAX_DELAY := 6
const TEAM_SIZE := 5
## A client further behind than this many ticks fast-forwards (after a long stall, a slow
## load or a rejoin) instead of hurrying.
const CATCH_UP := 60
## Players in a session, and the host's connection slots: a few over, so a player whose
## old line hasn't timed out yet gets in on a new one, and a tenth guest hears why not.
const MAX_PLAYERS := 10
const SLOTS := 16
## Longest the host holds the match for one lagging peer (ms) before playing on without it
## (it fast-forwards to the present once it is back): with one or two clients, and with
## more. What it used comes back at PATIENCE_BACK ms a ms.
const PATIENCE_MS := [5000.0, 2500.0]
const PATIENCE_BACK := 0.01
## How soon (ms) a silent line is given up: ENet's timeout (limit, min, max), in play and
## while either end loads (a slow computer answers nothing for many seconds then).
const TIMEOUT_MS := [32, 5000, 10000]
const LOADING_TIMEOUT_MS := [64, 30000, 45000]
## Turns each unreliable copy covers.
const ECHO_TICKS := 5
## The turn log of a rejoin: bytes a second for all who rejoin together, and a piece.
const LOG_RATE := 250000.0
const LOG_PIECE := 8000
## A client's orders: this many at once, and this many a second.
const ORDER_BURST := 200.0
const ORDER_RATE := 60.0

enum Role { NONE, HOST, CLIENT }
enum Phase { IDLE, CONNECTING, LOBBY, LOADING, PLAYING, ENDED }

enum {
	M_HELLO = 1, M_WELCOME, M_REFUSE, M_LOBBY, M_PICK, M_START, M_LOADED, M_GO, M_CMD,
	M_TURNS, M_PROG, M_HASH, M_DESYNC, M_PING, M_PONG, M_NOTICE, M_PAUSE, M_WAIT,
	M_REJOIN, M_CAUGHT_UP, M_BYE, M_ECHO, M_LOG, M_BACK, M_NO,
}

var role := Role.NONE
var phase := Phase.IDLE
var enet: ENetMultiplayerPeer
var my_name := "Player"
var port := PORT
## The address joined (a client's), for rejoining.
var host_address := ""
## Everyone in the session by peer id (1 is the host): name, team, hero, seat, platform,
## ping (ms), token, connected, loaded, tick (latest reported), and the host's books on
## them (`_player`).
var players := {}
var my_peer := 0
var my_seat := 0
## The enemy bots' level for the next match (the host's pick; Menu's scale).
var difficulty := 1
## The match being played: seed, lineup, human mask, seats, names, difficulty (START).
var setup := {}

## Lockstep. Turns closed and not yet applied here (tick -> bytes), the last tick closed,
## the input delay in ticks, the ticks this peer has stepped.
var turns := {}
var closed := 0
var delay := MIN_DELAY
var local_tick := 0
## A client behind by more than CATCH_UP ticks fast-forwards (Battle asks `catching_up`).
var catching_up := false
## Host: the orders for the next turn ([seat, seq, bytes]) and every non-empty turn so far.
var _pending: Array = []
var _log: Array[PackedByteArray] = []
var _fresh: Array[PackedByteArray] = []
## Host: the last non-empty turns ([tick, bytes]), for the unreliable copies.
var _recent: Array = []
## The number of the match being played (the host counts them).
var match_id := 0
## A client taking its seat back: from the host's answer until it has caught up. Orders
## wait for it (the seat is the bots' until then).
var rejoining := false
## A rejoin's turn log as it comes in: the pieces so far, their whole size, the size
## unpacked, the seat and the last turn it holds.
var _replay := PackedByteArray()
var _replay_info := PackedInt64Array()
var _log_budget := 0.0
## How far this client runs behind the newest turn, smoothed (ticks).
var _slack := -1.0
## This peer's orders in flight (seq -> the Callable that takes the sim's answer).
var _seq := 0
var _waiting := {}
## Host: its own hashes (tick -> hash) and the clients' that came before its own.
var _my_hashes := {}
var _early_hashes := {}
var hash_checks := 0
var hash_ticks := 0
## Filled when a desync is found: tick, seat, name.
var desync := {}
## The host's name while it has the match paused ("" when running).
var paused_by := ""
## The players the match waits for ("" when nobody), and since when this peer has stalled.
var waiting_for := ""
var _stalled_ms := -1
var _wait_heard_ms := -1000000
## Round trip to the host (a client's) or the worst client's (the host's), and its jitter.
var rtt_ms := 0.0
var jitter_ms := 0.0
var _want_lower := 0
## Who and what to tell the player when the session ends.
var _bye := false
## Host: peers turned away, whose line drops a moment after the refusal went out, and
## every peer with a line up.
var _refused := {}
var _live := {}

## Whether the session may write the settings file (the net test's two processes don't).
var persist := true
## Link simulator (net test, or to try a bad connection): one-way delay and jitter (ms)
## and a loss rate (0..1) on everything this peer sends.
var sim_delay_ms := 0.0
var sim_jitter_ms := 0.0
var sim_loss := 0.0
var _sim_queue: Array = []
## When the last reliable message to each peer is due out (peer -> ms): every line keeps
## its own order, and a "lost" message holds up only the peer it was for.
var _sim_last := {}

## UPnP (hosting): the mapping's state for the lobby: "", "trying", "ok", "failed", "cgnat".
var upnp_state := ""
var upnp_text := ""
var public_ip := ""
var _upnp: UPNP
var _upnp_thread: Thread
var _upnp_port := 0

var _clock := 0.0
var _next_ping := 0.0
var _next_lobby := 0.0
var _next_wait := 0.0
var _next_prog := 0.0
var _loading_since := 0

func _ready() -> void:
	process_priority = -10

func is_host() -> bool:
	return role == Role.HOST

func is_online() -> bool:
	return role != Role.NONE

func in_match() -> bool:
	return phase == Phase.LOADING or phase == Phase.PLAYING

static func build_id() -> String:
	return SimBridge.build_id()

## A short, readable form of the build for refusals ("3f2a91c0").
static func short_build(id: String, proto := PROTOCOL) -> String:
	return "%s.%d" % [id.left(8), proto]

# ------------------------------------------------------------------ sessions

## Start hosting on `p`: the lobby opens with this peer on Dawn. UPnP is tried on a worker
## thread unless `upnp` is false (headless runs and tests skip it).
func host(p: int, player_name: String, upnp := true) -> Error:
	close()
	_bye = false
	port = p
	my_name = _clean_name(player_name)
	enet = ENetMultiplayerPeer.new()
	var err := enet.create_server(port, SLOTS)
	if err != OK:
		enet = null
		return err
	_connect_enet()
	role = Role.HOST
	phase = Phase.LOBBY
	my_peer = 1
	players = {1: _player(my_name, 0, _free_hero(0), OS.get_name(), "")}
	if upnp and DisplayServer.get_name() != "headless":
		_start_upnp()
	lobby_changed.emit()
	return OK

## Join the host at `address` (an IP or a name) on `p`. `token` rejoins a seat this peer
## held in the match under way.
func join(address: String, p: int, player_name: String, token := "") -> Error:
	close()
	_bye = false
	port = p
	host_address = address.strip_edges()
	my_name = _clean_name(player_name)
	enet = ENetMultiplayerPeer.new()
	var err := enet.create_client(host_address, port)
	if err != OK:
		enet = null
		return err
	_connect_enet()
	role = Role.CLIENT
	phase = Phase.CONNECTING
	_rejoin_token = token
	_connect_started = Time.get_ticks_msec()
	return OK

var _rejoin_token := ""
var _connect_started := 0
## The seat token the host gave this peer (to rejoin with after a drop).
var token := ""

## Try to get the seat back after the connection to the host dropped mid-match.
func rejoin() -> Error:
	return join(host_address, port, my_name, token)

## Leave the session: the host tells everyone first (they see "Host left").
func leave() -> void:
	if enet != null and role == Role.HOST:
		_bye = true
		_send_now(0, [M_BYE])
	close()

## Drop the connection and every session state (no message is sent).
func close() -> void:
	if enet != null:
		if enet.get_connection_status() != MultiplayerPeer.CONNECTION_DISCONNECTED and enet.host != null:
			enet.host.flush()
		enet.close()
	enet = null
	_stop_upnp()
	role = Role.NONE
	phase = Phase.IDLE
	players = {}
	setup = {}
	my_peer = 0
	_live = {}
	_refused = {}
	_reset_match()

func _reset_match() -> void:
	turns = {}
	closed = 0
	delay = maxi(delay, MIN_DELAY)
	local_tick = 0
	catching_up = false
	_pending = []
	_log = []
	_fresh = []
	_recent = []
	_seq = 0
	_slack = -1.0
	rejoining = false
	_replay = PackedByteArray()
	_replay_info = PackedInt64Array()
	_waiting = {}
	_my_hashes = {}
	_early_hashes = {}
	hash_checks = 0
	hash_ticks = 0
	desync = {}
	paused_by = ""
	waiting_for = ""
	_stalled_ms = -1
	_sim_queue = []
	_sim_last = {}

func _connect_enet() -> void:
	enet.peer_connected.connect(_on_peer_connected)
	enet.peer_disconnected.connect(_on_peer_disconnected)

## A player's record. The host's books: `patience` (ms of waiting left for them) as of
## `seen`, `moved` when they last got further, `seq` the last order taken, `quota` orders they may still send, `hash_tick` how
## far their state is known to match, `bad` the first tick it didn't, `wants` the side
## they'd swap to, `away` still in the last match's results, `replay` the rest of the log
## they rejoin with.
func _player(n: String, team: int, h: int, platform: String, tok: String) -> Dictionary:
	return {"name": n, "team": team, "hero": h, "seat": -1, "platform": platform, "ping": 0,
		"token": tok, "connected": true, "wants": -1, "away": false, "rtt": 0.0, "jitter": 0.0,
		"loaded": false, "tick": 0, "hash_tick": 0, "bad": 0, "bad_at": 0, "catching_up": false,
		"rejoining": false, "replay": PackedByteArray(), "seq": 0, "quota": ORDER_BURST,
		"patience": PATIENCE_MS[0], "seen": 0, "moved": 0}

## Put `p`'s match books back to a fresh start.
func _fresh_books(p: Dictionary) -> void:
	var clean := _player("", 0, 0, "", "")
	for k in ["loaded", "tick", "hash_tick", "bad", "catching_up", "rejoining", "replay", "seq", "quota", "patience"]:
		p[k] = clean[k]
	p["seen"] = Time.get_ticks_msec()
	p["moved"] = p["seen"]

## `n`, or "n 2", "n 3" ... when someone here has it already.
func _own_name(n: String) -> String:
	var taken := {}
	for id in players:
		taken[String(players[id]["name"]).to_lower()] = true
	var out := n
	var k := 2
	while taken.has(out.to_lower()):
		out = "%s %d" % [n.left(17), k]
		k += 1
	return out

static func _clean_name(n: String) -> String:
	var s := n.strip_edges().replace("\n", " ").left(20)
	return s if s != "" else "Player"

# ------------------------------------------------------------------ lobby (host)

## Humans on `team`.
func team_count(team: int) -> int:
	var n := 0
	for id in players:
		if int(players[id]["team"]) == team and bool(players[id]["connected"]):
			n += 1
	return n

## The first playable hero nobody in the lobby has picked (any team: heroes are unique).
func _free_hero(_team: int) -> int:
	for h in SimBridge.playable_heroes():
		if not _hero_taken(h, -1):
			return h
	return 0

func _hero_taken(h: int, except_peer: int) -> bool:
	for id in players:
		if id != except_peer and int(players[id]["hero"]) == h and bool(players[id]["connected"]):
			return true
	return false

## This peer's team and hero in the lobby (the host's apply now; a client's go to the host).
func pick(team: int, h: int) -> void:
	if phase != Phase.LOBBY:
		return
	if role == Role.HOST:
		_apply_pick(1, team, h)
	elif role == Role.CLIENT:
		_send(1, [M_PICK, team, h])

func _apply_pick(id: int, team: int, h: int) -> void:
	if not players.has(id) or phase != Phase.LOBBY:
		return
	var p: Dictionary = players[id]
	team = clampi(team, 0, 1)
	if h < 0 or h >= SimBridge.playable_heroes() or _hero_taken(h, id):
		h = int(p["hero"])
	if team == int(p["team"]):
		if h == int(p["hero"]):
			p["wants"] = -1
	elif team_count(team) < TEAM_SIZE:
		p["team"] = team
		p["wants"] = -1
	else:
		# a full side: two players who both want across change places
		p["wants"] = team
		for other in players:
			var q: Dictionary = players[other]
			if bool(q["connected"]) and int(q["team"]) == team and int(q["wants"]) == int(p["team"]):
				q["team"] = int(p["team"])
				p["team"] = team
				q["wants"] = -1
				p["wants"] = -1
				break
	p["hero"] = h
	_broadcast_lobby()

## The enemy bots' level for the next match (host).
func set_difficulty(level: int) -> void:
	difficulty = clampi(level, 0, 2)
	if role == Role.HOST:
		_broadcast_lobby()

func _broadcast_lobby() -> void:
	if role != Role.HOST:
		return
	_send(0, [M_LOBBY, _lobby_rows(), difficulty, int(phase)])
	lobby_changed.emit()

## The lobby as everyone sees it: [peer, name, team, hero, platform, ping, connected,
## wants, away].
func _lobby_rows() -> Array:
	var rows := []
	for id in players:
		var p: Dictionary = players[id]
		rows.append([id, p["name"], p["team"], p["hero"], p["platform"], p["ping"], p["connected"],
			p["wants"], p["away"]])
	return rows

## The lobby's players for the UI: dictionaries with peer, name, team, hero, platform, ping.
func roster() -> Array:
	var out := []
	for id in players:
		var p: Dictionary = players[id]
		if bool(p["connected"]):
			out.append({"peer": id, "name": p["name"], "team": p["team"], "hero": p["hero"],
				"platform": p["platform"], "ping": p["ping"], "me": id == my_peer,
				"wants": p["wants"], "away": p["away"]})
	return out

## The players still in the last match's results (starting now pulls them out of it).
func away_names() -> PackedStringArray:
	var out := PackedStringArray()
	for id in players:
		if bool(players[id]["connected"]) and bool(players[id]["away"]):
			out.append(String(players[id]["name"]))
	return out

## `names` for a line of text: the first two, then how many more.
static func few(names: PackedStringArray) -> String:
	if names.size() <= 3:
		return ", ".join(names)
	return "%s, %s and %d more" % [names[0], names[1], names.size() - 2]

## Start the match (host): seats by team in join order, the bots' heroes dealt from a
## fresh seed, the same setup for everyone. "" when it starts, else why it can't.
func start_match() -> String:
	if role != Role.HOST or phase != Phase.LOBBY:
		return "Not hosting a lobby"
	var next := [0, 5]
	var fixed := PackedInt32Array()
	fixed.resize(10)
	fixed.fill(-1)
	var mask := 0
	var names := PackedStringArray()
	names.resize(10)
	var seats := {}
	# (a Dictionary keeps its order: the host, then everyone as they joined)
	var ids := players.keys()
	for id in ids:
		var p: Dictionary = players[id]
		if not bool(p["connected"]):
			continue
		var team := int(p["team"])
		if next[team] >= team * 5 + TEAM_SIZE:
			return "%s has no free seat on %s" % [p["name"], Defs.TEAM_NAME[team]]
		var seat: int = next[team]
		next[team] += 1
		p["seat"] = seat
		p["wants"] = -1
		p["away"] = id != 1
		_fresh_books(p)
		fixed[seat] = int(p["hero"])
		mask |= 1 << seat
		names[seat] = String(p["name"])
		seats[id] = seat
	var seed := randi() & 0x3FFFFFFF
	var lineup := SimBridge.deal_lineup(seed, fixed)
	# the bots of a side with humans on it play at the normal level, as offline allies do;
	# a side of bots alone plays at the host's level (both, when humans are on both sides)
	var humans := [team_count(0) > 0, team_count(1) > 0]
	var levels := PackedInt32Array([difficulty, difficulty])
	if humans[0] != humans[1]:
		levels[0 if humans[0] else 1] = 1
	match_id = match_id % 1000000 + 1
	setup = {"id": match_id, "seed": seed, "lineup": lineup, "mask": mask, "names": names, "seats": seats,
		"difficulty": levels, "delay": delay, "build": build_id()}
	_reset_match()
	phase = Phase.LOADING
	_loading_since = Time.get_ticks_msec()
	my_seat = int(seats[1])
	for id in ids:
		if id != 1 and bool(players[id]["connected"]):
			_peer_timeout(id, LOADING_TIMEOUT_MS)
			_send(id, [M_START, setup, int(seats[id])])
	_start_local(setup, my_seat, false)
	return ""

func _start_local(s: Dictionary, seat: int, rejoin: bool) -> void:
	var out := s.duplicate()
	out["seat"] = seat
	out["rejoin"] = rejoin
	my_seat = seat
	match_starting.emit(out)

## This peer's Battle has loaded (Battle.loaded): the host starts the clock once every
## player has; a rejoining client starts catching up.
func local_loaded() -> void:
	if role == Role.HOST:
		if players.has(1):
			players[1]["loaded"] = true
		_check_go()
	elif role == Role.CLIENT:
		_send(1, [M_LOADED, match_id])
		if phase == Phase.PLAYING:
			catching_up = true

func _check_go() -> void:
	if role != Role.HOST or phase != Phase.LOADING:
		return
	var slow := PackedStringArray()
	for id in players:
		var p: Dictionary = players[id]
		if bool(p["connected"]) and int(p["seat"]) >= 0 and not bool(p["loaded"]):
			slow.append(String(p["name"]))
	# a peer still loading after three minutes joins late, catching up when it is in
	if not slow.is_empty() and Time.get_ticks_msec() - _loading_since < 180000:
		waiting_for = few(slow)
		return
	waiting_for = ""
	phase = Phase.PLAYING
	for id in players:
		if id != 1 and bool(players[id]["connected"]) and bool(players[id]["loaded"]) and not bool(players[id]["rejoining"]):
			_peer_timeout(id)
		players[id]["seen"] = Time.get_ticks_msec()
		players[id]["moved"] = players[id]["seen"]
	_send(0, [M_GO, delay])

# ------------------------------------------------------------------ lockstep

## Send this player's order (Battle.issue): it applies when its turn does, here and on
## every peer, and `done` then gets the sim's answer.
func send_order(bytes: PackedByteArray, done: Callable) -> void:
	if rejoining:
		return  # the bots hold the seat until this peer has caught up
	_seq = _seq % 65535 + 1
	if done.is_valid():
		_waiting[_seq] = done
	if role == Role.HOST:
		_pending.append([my_seat, _seq, bytes])
	elif role == Role.CLIENT:
		# twice: the host takes the first to come, in order
		_send(1, [M_CMD, match_id, _seq, bytes])
		_send(1, [M_CMD, match_id, _seq, bytes], false)

## May this peer step tick `t` now? The host first closes the turns up to `t - 1 + delay`
## (unless paused, or a peer lags too far behind); anyone may step a closed tick.
func ready_for(t: int) -> bool:
	if phase != Phase.PLAYING or not desync.is_empty() or catching_up:
		return false
	if role == Role.HOST:
		if paused_by != "":
			return false
		if not _laggards(t - 1).is_empty():
			return false
		_close_through(t - 1 + delay)
	var ok := t <= closed
	if ok:
		_stalled_ms = -1
	elif _stalled_ms < 0:
		_stalled_ms = Time.get_ticks_msec()
	return ok

## How fast a client steps (1 = real time). It keeps as far behind the newest turn as the
## host's delay leaves it, and no less than its own line's jitter asks for: too far back
## (after a stall) it runs up to half again as fast; too close, up to a tenth slower until
## the next late packet finds turns still in hand.
func pace() -> float:
	if role != Role.CLIENT or phase != Phase.PLAYING:
		return 1.0
	var behind := float(closed - local_tick)
	_slack = behind if _slack < 0.0 else lerpf(_slack, behind, 0.05)
	var want := maxf(delay - rtt_ms * 0.5 / TICK_MS, 1.0 + 2.0 * jitter_ms / TICK_MS)
	var extra := _slack - clampf(want, 1.5, 8.0)
	if extra > 1.0:
		return 1.0 + minf(0.5, 0.08 * extra)
	return 1.0 + maxf(-0.1, 0.06 * (extra + 0.5)) if extra < -0.5 else 1.0

## Apply turn `ticks() + 1` (if it holds orders) just before the Battle steps it; this
## player's own orders' answers go to their callbacks.
func apply_turn(bridge: SimBridge) -> void:
	var t := bridge.ticks() + 1
	if not turns.has(t):
		return
	var rows := bridge.apply_turn(turns[t])
	turns.erase(t)
	_answer(rows)

## Hand this player's answers in `rows` (SimBridge.apply_turn) to their callbacks.
func _answer(rows: Array) -> void:
	for row: Array in rows:
		if int(row[0]) != my_seat or int(row[1]) == 0:
			continue
		var cb: Callable = _waiting.get(int(row[1]), Callable())
		_waiting.erase(int(row[1]))
		if cb.is_valid():
			cb.call(row[2])

## The Battle stepped a tick: every 30th, the state's hash goes to the host (or into the
## host's own book), and a client reports how far it is.
func ticked(bridge: SimBridge) -> void:
	local_tick = bridge.ticks()
	if local_tick % HASH_EVERY == 0:
		var h := bridge.state_hash()
		hashed.emit(local_tick, h)
		if role == Role.HOST:
			_my_hashes[local_tick] = h
			_check_early(local_tick)
			_my_hashes.erase(local_tick - HASH_EVERY * 600)
		else:
			_send(1, [M_HASH, match_id, local_tick, h])

## A client far behind (a long stall, a slow load, a rejoin): step `budget_ms` worth of
## ticks without presentation. True once it is back within reach of the present.
func catch_up(bridge: SimBridge, budget_ms: float) -> bool:
	var t0 := Time.get_ticks_usec()
	while bridge.winner() < 0 and bridge.ticks() < closed - delay:
		if Time.get_ticks_usec() - t0 > budget_ms * 1000.0:
			return false
		var t := bridge.ticks() + 1
		if turns.has(t):
			_answer(bridge.apply_turn(turns[t]))
			turns.erase(t)
		bridge.fast_forward(1)
		ticked(bridge)
	catching_up = false
	rejoining = false
	_slack = -1.0
	_peer_timeout(1)
	_send(1, [M_CAUGHT_UP, match_id, bridge.ticks()])
	return true

## How much of the way a catch-up has come (0..1), for the overlay.
func catch_up_progress(from_tick: int) -> float:
	var span := maxf(1.0, float(closed - from_tick))
	return clampf(float(local_tick - from_tick) / span, 0.0, 1.0)

func _close_through(target: int) -> void:
	if closed >= target:
		return
	while closed < target:
		closed += 1
		if closed == target and not _pending.is_empty():
			var bytes := SimBridge.turn_encode(closed, _pending)
			turns[closed] = bytes
			_log.append(bytes)
			_fresh.append(bytes)
			_recent.append([closed, bytes])
			_pending = []
	_send(0, [M_TURNS, closed, _fresh, delay])
	_fresh = []
	# the last few turns again, unreliably: whoever lost a packet has them from the next
	var from := maxi(0, closed - ECHO_TICKS)
	while not _recent.is_empty() and int(_recent[0][0]) <= from:
		_recent.pop_front()
	_send(0, [M_ECHO, match_id, from, closed, _recent.map(func(e: Array) -> PackedByteArray: return e[1]), delay], false)

## Clients the host must wait for before stepping past `host_tick`: connected, playing
## along (not catching up), further behind than the link explains, and with some patience
## left.
func _laggards(host_tick: int) -> PackedStringArray:
	var out := PackedStringArray()
	var now := Time.get_ticks_msec()
	var clients := 0
	for id in players:
		clients += int(id != 1 and bool(players[id]["connected"]))
	var most: float = PATIENCE_MS[0 if clients <= 2 else 1]
	for id in players:
		var p: Dictionary = players[id]
		if id == 1 or not bool(p["connected"]) or int(p["seat"]) < 0:
			continue
		var passed := clampf(now - int(p["seen"]), 0.0, 500.0)
		p["seen"] = now
		if bool(p["catching_up"]) or bool(p["rejoining"]):
			continue
		var lead := delay + ceili(float(p["rtt"]) / TICK_MS) + 6
		if host_tick - int(p["tick"]) <= lead:
			p["patience"] = minf(most, float(p["patience"]) + passed * PATIENCE_BACK)
			continue
		p["patience"] = minf(most, float(p["patience"])) - passed
		if float(p["patience"]) <= 0.0:
			# gone quiet, or too slow too often: play on; it fast-forwards to the present
			# when it can
			p["patience"] = 0.0
			p["catching_up"] = true
			# whoever else has been silent all this while has had their wait too
			for other in players:
				var q: Dictionary = players[other]
				if other != 1 and now - int(q["moved"]) > 1000:
					q["catching_up"] = true
			continue
		out.append(String(p["name"]))
	if not out.is_empty() and _stalled_ms < 0:
		_stalled_ms = now
	waiting_for = few(out) if not out.is_empty() and now - _stalled_ms > 400 else ""
	return out

func _check_early(t: int) -> void:
	if not _early_hashes.has(t):
		return
	for id in _early_hashes[t]:
		_compare(id, t, int(_early_hashes[t][id]))
	_early_hashes.erase(t)

func _compare(id: int, t: int, h: int) -> void:
	if not _my_hashes.has(t):
		if t > local_tick:
			if not _early_hashes.has(t):
				_early_hashes[t] = {}
			_early_hashes[t][id] = h
		return
	var mine := int(_my_hashes[t])
	if mine == h:
		hash_checks += 1
		hash_ticks = maxi(hash_ticks, t)
		if players.has(id):
			players[id]["hash_tick"] = maxi(int(players[id]["hash_tick"]), t)
		return
	if not players.has(id) or int(players[id]["bad"]) > 0:
		return
	players[id]["bad"] = t
	players[id]["bad_at"] = Time.get_ticks_msec()
	print("NETDIFFER tick=%d seat=%d name=%s host=%x peer=%x" % [t, int(players[id]["seat"]), players[id]["name"], mine, h])
	_judge()

## Host: some client's state differs from the host's. If another client's agrees with it
## at that tick or later, the odd ones out are dropped (the bots take over; they can rejoin
## and replay the match). If nobody's does, the match can't go on.
func _judge() -> void:
	var bad := []
	var open := 0
	var first := 0
	var since := 0
	for id in players:
		var p: Dictionary = players[id]
		if id != 1 and bool(p["connected"]) and int(p["bad"]) > 0:
			bad.append(id)
			if first == 0 or int(p["bad"]) < first:
				first = int(p["bad"])
				since = int(p["bad_at"])
	if bad.is_empty() or not desync.is_empty():
		return
	var known := 0  # how far anyone else's state is known to match the host's
	for id in players:
		var p: Dictionary = players[id]
		if id == 1 or not bool(p["connected"]) or int(p["bad"]) > 0 or bool(p["rejoining"]):
			continue
		open += 1
		known = maxi(known, int(p["hash_tick"]))
	if known >= first:
		for b in bad:
			if int(players[b]["bad"]) <= known:
				_evict(b)
		return
	if open == 0 or Time.get_ticks_msec() - since > 3000:
		var p: Dictionary = players[bad[0]]
		print("NETDESYNC tick=%d seat=%d name=%s" % [first, int(p["seat"]), p["name"]])
		_send(0, [M_DESYNC, first, int(p["seat"]), p["name"], false])
		_on_desync(first, int(p["seat"]), String(p["name"]))

## Host: drop a client that fell out of step with everyone else.
func _evict(id: int) -> void:
	var p: Dictionary = players[id]
	print("NETEVICT tick=%d seat=%d name=%s" % [int(p["bad"]), int(p["seat"]), p["name"]])
	_send_now(id, [M_DESYNC, int(p["bad"]), int(p["seat"]), p["name"], true])
	_handle_drop(id)
	_refused[id] = true
	get_tree().create_timer(0.4).timeout.connect(_drop_refused.bind(id))

func _on_desync(t: int, seat: int, who: String) -> void:
	if not desync.is_empty():
		return
	if role == Role.CLIENT:
		print("NETDESYNC tick=%d seat=%d name=%s (reported by the host)" % [t, seat, who])
	desync = {"tick": t, "seat": seat, "name": who}
	# The host names the peer that differs; that peer itself is out of sync with the host.
	var other := "the host" if role == Role.CLIENT and seat == my_seat else who
	ended.emit("Out of sync at %s with %s: the match can't go on. This is a bug (please report it)." % [
		Defs.clock(t / 30.0), other], false)

## Pause or resume the match for everyone (the host's Esc).
func set_paused(on: bool) -> void:
	if role != Role.HOST:
		return
	paused_by = my_name if on else ""
	_send(0, [M_PAUSE, on, my_name])

## What the match is waiting on, for the banner ("" when nothing).
func wait_text() -> String:
	if phase == Phase.LOADING:
		return "Waiting for %s to load" % waiting_for if waiting_for != "" else "Waiting for the other players to load"
	if phase != Phase.PLAYING or not desync.is_empty():
		return ""
	if paused_by != "":
		return "Paused by %s" % paused_by
	if role == Role.HOST:
		return "Waiting for %s" % waiting_for if waiting_for != "" else ""
	if _stalled_ms >= 0 and Time.get_ticks_msec() - _stalled_ms > 300:
		if waiting_for != "" and Time.get_ticks_msec() - _wait_heard_ms < 1500:
			return "Waiting for %s" % waiting_for
		return "Waiting for the host"
	return ""

## The ping readout: round trip to the host (a client's) or the worst client's (the host's).
func ping_ms() -> int:
	return roundi(rtt_ms)

# ------------------------------------------------------------------ frame

func _process(dt: float) -> void:
	_clock += dt
	_release_sim_queue()
	if enet == null:
		return
	if enet.get_connection_status() == MultiplayerPeer.CONNECTION_DISCONNECTED:
		if role == Role.CLIENT and phase == Phase.CONNECTING:
			_fail("Couldn't reach %s on port %d" % [host_address, port])
		return
	enet.poll()
	if enet == null:
		return
	while enet != null and enet.get_available_packet_count() > 0:
		var from := enet.get_packet_peer()
		var bytes := enet.get_packet()
		var msg: Variant = bytes_to_var(bytes)
		if msg is Array and (msg as Array).size() > 0 and typeof(msg[0]) == TYPE_INT:
			_receive(from, msg)
	if enet == null:
		return
	if role == Role.CLIENT and phase == Phase.CONNECTING and Time.get_ticks_msec() - _connect_started > 12000:
		_fail("No answer from %s on port %d" % [host_address, port])
		return
	if _clock >= _next_ping:
		_next_ping = _clock + 0.5
		_send(0 if role == Role.HOST else 1, [M_PING, Time.get_ticks_msec()], false)
	if role == Role.HOST:
		if _clock >= _next_lobby:
			_next_lobby = _clock + 1.0
			for id in players:
				players[id]["quota"] = minf(ORDER_BURST, float(players[id]["quota"]) + ORDER_RATE)
			_adapt_delay()
			if phase == Phase.LOBBY:
				_broadcast_lobby()
			elif phase == Phase.PLAYING:
				_judge()
		_send_logs(dt)
		if phase == Phase.LOADING:
			_check_go()
		if phase == Phase.PLAYING and waiting_for != "" and _clock >= _next_wait:
			_next_wait = _clock + 0.5
			_send(0, [M_WAIT, waiting_for], false)
	elif phase == Phase.PLAYING and _clock >= _next_prog:
		_next_prog = _clock + 0.05
		_send(1, [M_PROG, match_id, local_tick], false)
		if not catching_up and closed - local_tick > CATCH_UP:
			catching_up = true

## The host's delay: half a client's round trip plus twice its jitter and a frame's
## margin, in ticks, for the worst client (of four and more, the worst after the slowest
## quarter); up at once, down only after three seconds of wanting less.
func _adapt_delay() -> void:
	var needs: Array[float] = []
	var worst_rtt := 0.0
	for id in players:
		var p: Dictionary = players[id]
		if id == 1 or not bool(p["connected"]) or bool(p["rejoining"]):
			continue
		needs.append(float(p["rtt"]) * 0.5 + 2.0 * float(p["jitter"]))
		worst_rtt = maxf(worst_rtt, float(p["rtt"]))
	rtt_ms = worst_rtt
	needs.sort()
	var worst := needs[needs.size() - 1 - needs.size() / 4] if not needs.is_empty() else 0.0
	var want := clampi(ceili((worst + 12.0) / TICK_MS), MIN_DELAY, MAX_DELAY)
	if want > delay:
		delay = want
		_want_lower = 0
	elif want < delay:
		_want_lower += 1
		if _want_lower >= 3:
			delay -= 1
			_want_lower = 0
	else:
		_want_lower = 0

## Host: the next pieces of the turn logs to whoever is rejoining, at LOG_RATE in all.
func _send_logs(dt: float) -> void:
	_log_budget = minf(_log_budget + dt * LOG_RATE, LOG_PIECE * 4.0)
	for id in players:
		var p: Dictionary = players[id]
		var rest: PackedByteArray = p["replay"]
		if rest.is_empty() or not bool(p["connected"]) or _log_budget < LOG_PIECE:
			continue
		_send(id, [M_LOG, match_id, rest.slice(0, LOG_PIECE)])
		p["replay"] = rest.slice(LOG_PIECE)
		_log_budget -= LOG_PIECE

func _fail(reason: String) -> void:
	var was := phase
	close()
	if was == Phase.CONNECTING:
		refused.emit(reason)
	else:
		ended.emit(reason, false)

# ------------------------------------------------------------------ messages

func _receive(from: int, m: Array) -> void:
	match int(m[0]):
		M_PING:
			if m.size() > 1:
				_send(from, [M_PONG, m[1]], false)
		M_PONG:
			if m.size() > 1:
				_pong(from, Time.get_ticks_msec() - int(m[1]))
		_:
			if role == Role.HOST:
				_host_receive(from, m)
			else:
				_client_receive(m)

func _pong(from: int, sample: float) -> void:
	# while a match loads the frames are long and answers come late: not the line's doing
	if role == Role.HOST:
		if not players.has(from):
			return
		var p: Dictionary = players[from]
		if bool(p["rejoining"]) or phase == Phase.LOADING and (not bool(p["loaded"]) or not bool(players[1]["loaded"])):
			return
		var r := float(p["rtt"])
		p["jitter"] = lerpf(float(p["jitter"]), absf(sample - r), 0.2) if r > 0.0 else 0.0
		p["rtt"] = lerpf(r, sample, 0.25) if r > 0.0 else sample
		p["ping"] = roundi(float(p["rtt"]))
	else:
		if phase == Phase.LOADING or rejoining:
			return
		jitter_ms = lerpf(jitter_ms, absf(sample - rtt_ms), 0.2) if rtt_ms > 0.0 else 0.0
		rtt_ms = lerpf(rtt_ms, sample, 0.25) if rtt_ms > 0.0 else sample

## The whole number at `k` of a message (-1 when there is none).
static func _num(m: Array, k: int) -> int:
	return int(m[k]) if k < m.size() and (typeof(m[k]) == TYPE_INT or typeof(m[k]) == TYPE_FLOAT) else -1

func _host_receive(from: int, m: Array) -> void:
	if int(m[0]) == M_HELLO:
		_hello(from, m)
		return
	if not players.has(from) or not bool(players[from]["connected"]):
		return
	var p: Dictionary = players[from]
	if int(m[0]) == M_PICK:
		_apply_pick(from, _num(m, 1), _num(m, 2))
		return
	# the rest is about a match: this one, not the last
	if _num(m, 1) != match_id:
		return
	if int(m[0]) == M_BACK:
		p["away"] = false
		return
	if not in_match() or int(p["seat"]) < 0:
		return
	match int(m[0]):
		M_LOADED:
			p["loaded"] = true
			if phase == Phase.PLAYING and not bool(p["rejoining"]):
				_peer_timeout(from)
			_check_go()
		M_CMD:
			_take_order(from, p, m)
		M_PROG:
			var t := _num(m, 2)
			if t > closed:
				return
			if t > int(p["tick"]):
				p["tick"] = t
				p["moved"] = Time.get_ticks_msec()
			if bool(p["catching_up"]) and not bool(p["rejoining"]) and int(p["tick"]) >= local_tick - delay - 2:
				p["catching_up"] = false
		M_HASH:
			var t := _num(m, 2)
			if t > 0 and t <= closed and t % HASH_EVERY == 0 and m.size() > 3:
				_compare(from, t, _num(m, 3))
		M_CAUGHT_UP:
			p["catching_up"] = false
			p["tick"] = maxi(int(p["tick"]), mini(_num(m, 2), closed))
			if bool(p["rejoining"]):
				p["rejoining"] = false
				_peer_timeout(from)
				# the seat is theirs again from the next turn
				_pending.append([int(p["seat"]), 0, SimBridge.command_bytes(SimBridge.CMD_JOIN, [])])
				_tell_all("%s is back and plays %s again" % [p["name"], Defs.HEROES[int(p["hero"])]])

## A client's order [M_CMD, match, seq, bytes]. Each comes twice (send_order): the next in
## line is taken, whichever copy brings it.
func _take_order(from: int, p: Dictionary, m: Array) -> void:
	var seq := _num(m, 2)
	if bool(p["rejoining"]) or m.size() < 4 or seq != int(p["seq"]) % 65535 + 1:
		return
	p["seq"] = seq
	if float(p["quota"]) < 1.0:
		_send(from, [M_NO, seq])
		return
	p["quota"] = float(p["quota"]) - 1.0
	var kind := SimBridge.command_kind(m[3]) if m[3] is PackedByteArray else -1
	# a client gives its own hero's orders: never a seat change
	if kind < 0 or kind == SimBridge.CMD_LEAVE or kind == SimBridge.CMD_JOIN:
		return
	_pending.append([int(p["seat"]), seq, m[3]])

func _hello(from: int, m: Array) -> void:
	if m.size() < 6:
		_refuse(from, "That isn't an Eclipse client")
		return
	var proto := int(m[1])
	var build := String(m[2])
	if proto != PROTOCOL or build != build_id():
		_refuse(from, "Different versions of Eclipse: yours is %s, the host's is %s. Everyone needs the same build (ask the host for the latest one)." % [
			short_build(build, proto), short_build(build_id())])
		return
	var n := _clean_name(String(m[3]))
	var platform := String(m[4]).left(24)
	var tok := String(m[5])
	if in_match():
		# a player who dropped out of this match takes their seat back (an old line the
		# host hasn't noticed is down yet is dropped first)
		for id in players.keys():
			var q: Dictionary = players[id]
			if tok != "" and String(q["token"]) == tok and id != from:
				if bool(q["connected"]):
					_handle_drop(id)
					if enet != null:
						_live.erase(id)  # (dropped by force, it sends no signal)
						enet.disconnect_peer(id, true)
				players.erase(id)
				# (their patience and the count of their orders go on from where they were)
				var left := float(q["patience"])
				var seq := int(q["seq"])
				_fresh_books(q)
				q["patience"] = left
				q["seq"] = seq
				q["connected"] = true
				players[from] = q
				_peer_timeout(from, LOADING_TIMEOUT_MS)
				_send(from, [M_WELCOME, from, tok])
				var s := setup.duplicate()
				s["seats"] = {}
				if phase == Phase.LOADING:
					# nothing played yet: they load with everyone else, the seat never given up
					_pending = _pending.filter(func(e: Array) -> bool: return int(e[0]) != int(q["seat"]))
					q["seq"] = 0
					_send(from, [M_START, s, int(q["seat"])])
					_tell_all("%s is reconnecting" % q["name"])
					return
				q["catching_up"] = true
				q["rejoining"] = true
				var raw := var_to_bytes(Array(_log, TYPE_NIL, &"", null))
				var packed := raw.compress(FileAccess.COMPRESSION_ZSTD)
				q["replay"] = packed
				_send(from, [M_REJOIN, s, int(q["seat"]), packed.size(), raw.size(), closed, delay, seq])
				_tell_all("%s is reconnecting" % q["name"])
				return
		_refuse(from, "A match is under way: join when it is over")
		return
	if players.size() >= MAX_PLAYERS:
		_refuse(from, "The lobby is full (%d players)" % MAX_PLAYERS)
		return
	var team := 0 if team_count(0) <= team_count(1) else 1
	if team_count(team) >= TEAM_SIZE:
		team = 1 - team
	var new_token := "%08x%08x" % [randi(), randi()]
	players[from] = _player(_own_name(n), team, _free_hero(team), platform, new_token)
	_peer_timeout(from)
	_send(from, [M_WELCOME, from, new_token])
	_broadcast_lobby()

func _refuse(id: int, reason: String) -> void:
	_send_now(id, [M_REFUSE, reason])
	# let the refusal go out before the line drops (unless the peer hangs up first)
	_refused[id] = true
	get_tree().create_timer(0.4).timeout.connect(_drop_refused.bind(id))

func _drop_refused(id: int) -> void:
	if _refused.has(id) and enet != null \
			and enet.get_connection_status() != MultiplayerPeer.CONNECTION_DISCONNECTED:
		enet.disconnect_peer(id)
	_refused.erase(id)

func _client_receive(m: Array) -> void:
	match int(m[0]):
		M_WELCOME:
			my_peer = int(m[1])
			token = String(m[2])
			if phase == Phase.CONNECTING:
				phase = Phase.LOBBY
			welcome.emit()
		M_REFUSE:
			var reason := String(m[1]) if m.size() > 1 else "The host turned you away"
			close()
			refused.emit(reason)
		M_LOBBY:
			players = {}
			for row: Array in m[1]:
				var p := _player(String(row[1]), int(row[2]), int(row[3]), String(row[4]), "")
				p["ping"] = int(row[5])
				p["connected"] = bool(row[6])
				p["wants"] = int(row[7])
				p["away"] = bool(row[8])
				players[int(row[0])] = p
			difficulty = int(m[2])
			# back in the lobby after a match (a peer still playing its ending stays in it)
			if int(m[3]) == Phase.LOBBY and phase == Phase.LOADING:
				phase = Phase.LOBBY
				_reset_match()
				_peer_timeout(1)
				_send(1, [M_BACK, match_id])
			lobby_changed.emit()
		M_START:
			_reset_match()
			setup = m[1]
			match_id = int(setup["id"])
			delay = int(setup.get("delay", MIN_DELAY))
			phase = Phase.LOADING
			_peer_timeout(1, LOADING_TIMEOUT_MS)
			_remember_seat()
			_start_local(setup, int(m[2]), false)
		M_REJOIN:
			_reset_match()
			setup = m[1]
			match_id = int(setup["id"])
			rejoining = true
			# turns closed from here on come as usual; the log brings the ones before
			_replay_info = PackedInt64Array([int(m[2]), int(m[3]), int(m[4])])
			closed = int(m[5])
			delay = int(m[6])
			_seq = int(m[7])
			phase = Phase.LOADING
			_peer_timeout(1, LOADING_TIMEOUT_MS)
		M_LOG:
			if not rejoining or _num(m, 1) != match_id or _replay_info.is_empty():
				return
			_replay.append_array(m[2])
			if _replay.size() >= _replay_info[1]:
				_replay_done()
		M_GO:
			delay = int(m[1])
			if phase == Phase.LOADING and not rejoining:
				phase = Phase.PLAYING
				_peer_timeout(1)
		M_TURNS:
			if not in_match():
				return
			_take_turns(int(m[1]), m[2], int(m[3]))
		M_ECHO:
			# only when nothing is missing between the last turn here and its first
			if in_match() and int(m[1]) == match_id and int(m[2]) <= closed and int(m[3]) > closed:
				_take_turns(int(m[3]), m[4], int(m[5]))
		M_DESYNC:
			if not in_match():
				return
			if bool(m[4]):
				print("NETEVICT tick=%d (this player, reported by the host)" % int(m[1]))
				close()
				ended.emit("Your game fell out of step with the others at %s. A bot plays your hero: rejoin to replay the match and take it back." % Defs.clock(int(m[1]) / 30.0), true)
				return
			_on_desync(int(m[1]), int(m[2]), String(m[3]))
		M_NO:
			# an order the host turned down (far too many at once): no answer will come
			var cb: Callable = _waiting.get(int(m[1]), Callable())
			_waiting.erase(int(m[1]))
			if cb.is_valid():
				cb.call(null)
		M_NOTICE:
			notice.emit(String(m[1]))
		M_PAUSE:
			paused_by = String(m[2]) if bool(m[1]) else ""
		M_WAIT:
			waiting_for = String(m[1])
			_wait_heard_ms = Time.get_ticks_msec()
		M_BYE:
			_bye = true
			var was_match := in_match()
			close()
			ended.emit("The host left the match" if was_match else "The host closed the lobby", false)

## Turns up to `last` from the host (`list` holds those with orders): keep the new ones.
func _take_turns(last: int, list: Array, d: int) -> void:
	for bytes: PackedByteArray in list:
		var t := SimBridge.turn_tick(bytes)
		if t > closed:
			turns[t] = bytes
	closed = maxi(closed, last)
	delay = d

## The whole turn log of a rejoin is here: build the match and replay it.
func _replay_done() -> void:
	var seat := int(_replay_info[0])
	var list: Variant = bytes_to_var(_replay.decompress(_replay_info[2], FileAccess.COMPRESSION_ZSTD))
	_replay = PackedByteArray()
	_replay_info = PackedInt64Array()
	if not list is Array:
		close()
		ended.emit("The match's record didn't arrive whole", true)
		return
	for bytes: PackedByteArray in list:
		turns[SimBridge.turn_tick(bytes)] = bytes
	phase = Phase.PLAYING
	_start_local(setup, seat, true)

## ENet's events come in the middle of its poll: act on them once it is over.
func _on_peer_connected(id: int) -> void:
	_live[id] = true
	_handle_connect.call_deferred(id)

func _handle_connect(id: int) -> void:
	if role == Role.CLIENT and id == 1 and enet != null:
		_peer_timeout(1)
		_send(1, [M_HELLO, PROTOCOL, build_id(), my_name, OS.get_name(), _rejoin_token])

func _peer_timeout(id: int, limits := TIMEOUT_MS) -> void:
	if enet == null or not _live.has(id):
		return
	var pp := enet.get_peer(id)
	if pp != null:
		pp.set_timeout(limits[0], limits[1], limits[2])

func _on_peer_disconnected(id: int) -> void:
	_live.erase(id)
	_handle_drop.call_deferred(id)

func _handle_drop(id: int) -> void:
	_refused.erase(id)
	if role == Role.CLIENT:
		if id == 1 and not _bye and enet != null:
			var was := phase
			close()
			if was == Phase.CONNECTING:
				refused.emit("The host closed the connection")
			else:
				ended.emit("Lost the connection to the host", was == Phase.PLAYING or was == Phase.LOADING)
		return
	if role != Role.HOST or not players.has(id):
		return
	var p: Dictionary = players[id]
	if not in_match():
		players.erase(id)
		_broadcast_lobby()
		return
	if not bool(p["connected"]):
		return
	p["connected"] = false
	p["catching_up"] = false
	p["rejoining"] = false
	p["replay"] = PackedByteArray()
	p["bad"] = 0
	if int(p["seat"]) >= 0:
		# the bots play the seat from the next turn; the player may still come back
		_pending.append([int(p["seat"]), 0, SimBridge.command_bytes(SimBridge.CMD_LEAVE, [])])
		_tell_all("%s left: a bot plays %s now" % [p["name"], Defs.HEROES[int(p["hero"])]])
	_check_go()

func _tell_all(text: String) -> void:
	_send(0, [M_NOTICE, text])
	notice.emit(text)

## Keep this player's seat token (and where the match is) in the settings, so a restart
## after a crash can still rejoin it.
func _remember_seat() -> void:
	if persist:
		Settings.rejoin_address = "%s:%d" % [host_address, port]
		Settings.rejoin_token = token
		Settings.save_settings()

## The seat token saved for a match at `address`:`p` ("" when none).
static func saved_token(address: String, p: int) -> String:
	return Settings.rejoin_token if Settings.rejoin_address == "%s:%d" % [address.strip_edges(), p] else ""

## Back to the lobby after a match (the host keeps the session open; the players who
## stayed are in it).
func back_to_lobby() -> void:
	if role == Role.HOST:
		for id in players.keys():
			if not bool(players[id]["connected"]):
				players.erase(id)
			else:
				_fresh_books(players[id])
				_peer_timeout(id)
		phase = Phase.LOBBY
		_reset_match()
		_broadcast_lobby()
	elif role == Role.CLIENT:
		phase = Phase.LOBBY
		_reset_match()
		_send(1, [M_BACK, match_id])
		lobby_changed.emit()

# ------------------------------------------------------------------ sending

## Send `msg` to peer `to` (0: everyone), through the link simulator when it is on.
func _send(to: int, msg: Array, reliable := true) -> void:
	if enet == null:
		return
	var bytes := var_to_bytes(msg)
	if sim_delay_ms <= 0.0 and sim_jitter_ms <= 0.0 and sim_loss <= 0.0:
		_put(to, bytes, reliable)
		return
	if to == 0:
		for id in players:
			if id != my_peer and bool(players[id]["connected"]):
				_simulate(id, bytes, reliable)
	else:
		_simulate(to, bytes, reliable)

## The link simulator: hold `bytes` back as the line to peer `to` would.
func _simulate(to: int, bytes: PackedByteArray, reliable: bool) -> void:
	var now := float(Time.get_ticks_msec())
	var d := maxf(0.0, sim_delay_ms + randf_range(-sim_jitter_ms, sim_jitter_ms))
	if not reliable:
		if randf() >= sim_loss:
			_sim_queue.append([now + d, to, bytes, false])
		return
	if randf() < sim_loss:
		# ENet resends it: a retransmission timeout later, and all after it wait (in order)
		d += maxf(150.0, 2.0 * maxf(rtt_ms, 2.0 * sim_delay_ms))
	var at := maxf(now + d, float(_sim_last.get(to, 0.0)))
	_sim_last[to] = at
	_sim_queue.append([at, to, bytes, true])

func _release_sim_queue() -> void:
	if _sim_queue.is_empty():
		return
	var now := float(Time.get_ticks_msec())
	var keep := []
	for e: Array in _sim_queue:
		if float(e[0]) <= now and enet != null:
			_put(int(e[1]), e[2], bool(e[3]))
		else:
			keep.append(e)
	_sim_queue = keep

## Send now, past the link simulator (goodbyes and refusals before the line drops).
func _send_now(to: int, msg: Array) -> void:
	if enet != null:
		_put(to, var_to_bytes(msg), true)
		if enet.host != null:
			enet.host.flush()

func _put(to: int, bytes: PackedByteArray, reliable: bool) -> void:
	if enet == null or enet.get_connection_status() == MultiplayerPeer.CONNECTION_DISCONNECTED:
		return
	if role == Role.CLIENT and enet.get_connection_status() != MultiplayerPeer.CONNECTION_CONNECTED:
		return
	if to > 0 and not _live.has(to):
		return
	enet.transfer_channel = 0
	enet.transfer_mode = MultiplayerPeer.TRANSFER_MODE_RELIABLE if reliable else MultiplayerPeer.TRANSFER_MODE_UNRELIABLE
	enet.set_target_peer(to)
	enet.put_packet(bytes)

# ------------------------------------------------------------------ addresses

## This machine's IPv4 addresses a friend could join, labelled: [address, label].
## A Tailscale address (100.64.0.0/10) comes first: it works across the internet, even
## behind the carrier-grade NAT Indonesian home lines use.
static func local_addresses() -> Array:
	var tail := []
	var lan := []
	var other := []
	for a: String in IP.get_local_addresses():
		if a.contains(":") or a.begins_with("127.") or a.begins_with("169.254."):
			continue
		var q := a.split(".")
		if q.size() != 4:
			continue
		var o0 := int(q[0])
		var o1 := int(q[1])
		if o0 == 100 and o1 >= 64 and o1 <= 127:
			tail.append([a, "Tailscale (share this with your friend)"])
		elif o0 == 10 or (o0 == 172 and o1 >= 16 and o1 <= 31) or (o0 == 192 and o1 == 168):
			lan.append([a, "Local network (same Wi-Fi only)"])
		else:
			other.append([a, "Public"])
	return tail + other + lan

## `ip` is an address nobody outside the provider's network can reach: private or
## carrier-grade NAT (100.64.0.0/10).
static func unreachable(ip: String) -> bool:
	var q := ip.split(".")
	if q.size() != 4:
		return true
	var o0 := int(q[0])
	var o1 := int(q[1])
	return o0 == 10 or o0 == 127 or (o0 == 172 and o1 >= 16 and o1 <= 31) or (o0 == 192 and o1 == 168) \
		or (o0 == 100 and o1 >= 64 and o1 <= 127) or o0 == 0

# ------------------------------------------------------------------ UPnP

## Ask the router (on a worker thread) to forward the port to this machine.
func _start_upnp() -> void:
	_stop_upnp()
	upnp_state = "trying"
	upnp_text = "Asking your router to open port %d (UPnP)..." % port
	_upnp_port = port
	_upnp_thread = Thread.new()
	_upnp_thread.start(_upnp_work.bind(port))

func _upnp_work(p: int) -> void:
	var u := UPNP.new()
	var err := u.discover(2000, 2, "InternetGatewayDevice")
	var gw := u.get_gateway() if err == UPNP.UPNP_RESULT_SUCCESS else null
	if gw == null or not gw.is_valid_gateway():
		_upnp_finished.call_deferred(null, "", "No UPnP router answered")
		return
	var r := u.add_port_mapping(p, p, "Eclipse", "UDP", 0)
	var ext := u.query_external_address()
	if r != UPNP.UPNP_RESULT_SUCCESS:
		_upnp_finished.call_deferred(null, ext, "The router refused to open the port")
		return
	_upnp_finished.call_deferred(u, ext, "")

func _upnp_finished(u: UPNP, ext: String, error: String) -> void:
	if _upnp_thread != null:
		_upnp_thread.wait_to_finish()
		_upnp_thread = null
	if role != Role.HOST:
		if u != null:
			u.delete_port_mapping(_upnp_port, "UDP")
		return
	_upnp = u
	public_ip = ext
	if ext != "" and unreachable(ext):
		upnp_state = "cgnat"
		upnp_text = "Your internet provider shares one public address between homes (CGNAT): friends outside can't reach you directly. Use Tailscale (Play Online guide)."
	elif u != null:
		upnp_state = "ok"
		upnp_text = "Port %d is open: friends can join at %s (or use Tailscale)" % [port, ext]
	else:
		upnp_state = "failed"
		upnp_text = "%s: use Tailscale to play over the internet (Play Online guide)." % error
	upnp_done.emit()

func _stop_upnp() -> void:
	if _upnp_thread != null:
		_upnp_thread.wait_to_finish()
		_upnp_thread = null
	if _upnp != null:
		_upnp.delete_port_mapping(_upnp_port, "UDP")
		_upnp = null
	upnp_state = ""
	upnp_text = ""
	public_ip = ""

func _exit_tree() -> void:
	leave()
