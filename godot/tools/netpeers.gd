extends SceneTree
## Light players for the ten-player online test (tools/nettest10.sh): several headless
## players in one process, each a real session (Net) and its own copy of the sim
## (SimBridge) with no world, views or sound. Each joins the host over ENet on its own
## line (delay, jitter and loss), takes a side and a hero, plays scripted orders and
## answers every check the host makes of a full client. Some misbehave on schedule:
##
##   slow     freezes for 1.5 s every 25 s (a weak PC, or a bad Wi-Fi moment)
##   crash    goes silent (no goodbye) at a third of the match, rejoins 12 s later
##   wave     three of them go silent together at half of it and rejoin together
##   heavy    answers nothing for 12 s while it loads (a slow computer)
##   quit     loses its line while the match loads and comes back; leaves for good at
##            two thirds of it
##   drift    its own sim goes wrong at four fifths: the host drops it alone, it rejoins
##
##   godot --headless --path godot -s tools/netpeers.gd -- --peers 8 --net-port P
##         --net-seconds S [--no-link]
##
## Prints one NETPEER line per event, NETPEER HASH lines (every 30 sim seconds, as
## NETTEST HASH) and a NETPEER STATUS table every 10 s. It runs until it is killed.

const Peer := preload("res://tools/netpeer.gd")

## Each light player's line: one-way delay, jitter (ms), loss, and what goes wrong.
const LINES := [
	[8.0, 3.0, 0.0, "drift"],
	[15.0, 5.0, 0.002, "wave"],
	[20.0, 8.0, 0.005, "wave"],
	[25.0, 10.0, 0.01, "slow"],
	[30.0, 10.0, 0.01, "crash"],
	[35.0, 15.0, 0.01, "wave"],
	[45.0, 20.0, 0.015, "quit"],
	[90.0, 35.0, 0.03, "heavy"],
]

var peers: Array[Node] = []
var _next_status := 0

func _initialize() -> void:
	Engine.max_fps = 60
	var a := {}
	var raw := OS.get_cmdline_user_args()
	for i in raw.size():
		if raw[i].begins_with("--"):
			a[raw[i].trim_prefix("--")] = raw[i + 1] if i + 1 < raw.size() and not raw[i + 1].begins_with("--") else ""
	for k in mini(int(a.get("peers", "8")), LINES.size()):
		var p := Peer.new()
		p.index = k
		p.port = int(a.get("net-port", "24690"))
		p.end_tick = int(float(a.get("net-seconds", "180")) * 30.0)
		p.line = LINES[k] if not a.has("no-link") else [0.0, 0.0, 0.0, LINES[k][3]]
		root.add_child(p)
		peers.append(p)

func _process(_dt: float) -> bool:
	var now := Time.get_ticks_msec()
	if now >= _next_status:
		_next_status = now + 10000
		for p in peers:
			print(p.status())
	return false
