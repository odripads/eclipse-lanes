class_name Perf
## Per-frame activity counters for the hitch recorder (harness --hitch): what the client
## did in a frame (sim ticks, views spawned, models instantiated, cues, script time per
## section) so a long frame can be traced to its cause.
##
## Sections record wall time and main-thread CPU time. Under heavy machine load the OS can
## park the main thread mid-section: the wall time then balloons while the CPU time stays
## what the script really spent.

static var ticks := 0
static var views := 0
static var models := 0
static var cues := 0
static var usec := {}
static var cpu := {}

const MASK := 0x7fffffff   # marks wrap at 31 bits to fit a Vector2i; deltas stay right

## A mark (wall, thread CPU) to pass to add_since().
static func start() -> Vector2i:
	return Vector2i(Time.get_ticks_usec() & MASK, SimBridge.thread_cpu_usec() & MASK)

## Add the wall and CPU time since `t0` to `section`.
static func add_since(section: String, t0: Vector2i) -> void:
	var t := start()
	usec[section] = int(usec.get(section, 0)) + ((t.x - t0.x) & MASK)
	cpu[section] = int(cpu.get(section, 0)) + ((t.y - t0.y) & MASK)

## Wall microseconds since the mark `t0`.
static func since(t0: Vector2i) -> int:
	return ((Time.get_ticks_usec() & MASK) - t0.x) & MASK

## Whether this platform reports thread CPU time.
static func has_cpu() -> bool:
	return SimBridge.thread_cpu_usec() >= 0

## This frame's counters; resets them for the next frame.
static func take() -> Dictionary:
	var d := {"ticks": ticks, "views": views, "models": models, "cues": cues, "usec": usec, "cpu": cpu}
	ticks = 0
	views = 0
	models = 0
	cues = 0
	usec = {}
	cpu = {}
	return d
