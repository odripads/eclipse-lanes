class_name Recorder
## One-click whole-screen recording (macOS screencapture through tools/record.sh): the title
## menu's Record row and F9 in a match toggle it; quitting stops it. Videos land in
## /Volumes/SSDODRI25/eclipse-recordings when that drive is mounted, else ~/Movies/Eclipse.
## The app that launched the game needs macOS Screen Recording permission; without it no
## file appears, and blocked() says so.

static var _pid_file := ""
static var _path := ""
static var _started := 0.0

static func available() -> bool:
	return OS.get_name() == "macOS" and DisplayServer.get_name() != "headless"

static func active() -> bool:
	return _path != ""

static func path() -> String:
	return _path

## Seconds since recording started (0 when not recording).
static func elapsed() -> float:
	return Time.get_ticks_msec() / 1000.0 - _started if active() else 0.0

## True once recording has run a few seconds with no file: permission is missing.
static func blocked() -> bool:
	return active() and elapsed() > 4.0 and not FileAccess.file_exists(_path)

static func folder() -> String:
	if DirAccess.dir_exists_absolute("/Volumes/SSDODRI25"):
		return "/Volumes/SSDODRI25/eclipse-recordings"
	return OS.get_environment("HOME").path_join("Movies/Eclipse")

static func toggle() -> void:
	if active():
		stop()
	else:
		start()

static func start() -> void:
	if active() or not available():
		return
	var dir := folder()
	DirAccess.make_dir_recursive_absolute(dir)
	var stamp := Time.get_datetime_string_from_system().replace(":", "-").replace("T", "_")
	_path = dir.path_join("eclipse_%s.mov" % stamp)
	_pid_file = OS.get_cache_dir().path_join("eclipse_record_%d.pid" % OS.get_process_id())
	var script := ProjectSettings.globalize_path("res://tools/record.sh")
	OS.create_process("/bin/sh", [script, _path, _pid_file])
	_started = Time.get_ticks_msec() / 1000.0

static func stop() -> void:
	if not active():
		return
	# the helper writes screencapture's pid a moment after it starts
	for i in 20:
		if FileAccess.file_exists(_pid_file):
			break
		OS.delay_msec(50)
	var pid := FileAccess.get_file_as_string(_pid_file).strip_edges()
	if pid.is_valid_int():
		OS.execute("/bin/kill", ["-INT", pid])
	_path = ""
	_pid_file = ""
	_started = 0.0
