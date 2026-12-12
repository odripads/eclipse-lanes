class_name Perf
## Per-frame activity counters for the hitch recorder (harness --hitch): what the client
## did in a frame (sim ticks, views spawned, models instantiated, cues, script time per
## section) so a long frame can be traced to its cause.

static var ticks := 0
static var views := 0
static var models := 0
static var cues := 0
static var usec := {}

static func add(section: String, us: int) -> void:
	usec[section] = int(usec.get(section, 0)) + us

## This frame's counters; resets them for the next frame.
static func take() -> Dictionary:
	var d := {"ticks": ticks, "views": views, "models": models, "cues": cues, "usec": usec}
	ticks = 0
	views = 0
	models = 0
	cues = 0
	usec = {}
	return d
