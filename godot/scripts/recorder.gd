class_name Recorder
## One-click whole-screen recording (ffmpeg's AVFoundation screen capture, hardware H.264):
## the title menu's Record row and F9 in a match toggle it; quitting stops it. ffmpeg stops
## cleanly on SIGTERM (screencapture -v can't be stopped early without losing the video). Videos land in
## /Volumes/SSDODRI25/eclipse-recordings when that drive is mounted, else ~/Movies/Eclipse.
## Godot.app (the desktop launcher opens the game through it) needs macOS Screen Recording permission; without it no
## file appears, and blocked() says so.

const FFMPEG := "/opt/homebrew/bin/ffmpeg"

static var _pid := -1
static var _path := ""
static var _started := 0.0

static func available() -> bool:
	return OS.get_name() == "macOS" and DisplayServer.get_name() != "headless" and FileAccess.file_exists(FFMPEG)

static func active() -> bool:
	return _pid > 0

static func path() -> String:
	return _path

## Seconds since recording started (0 when not recording).
static func elapsed() -> float:
	return Time.get_ticks_msec() / 1000.0 - _started if active() else 0.0

## True once recording has run a few seconds with no growing file: ffmpeg quit (most often
## missing Screen Recording permission for the app that launched the game).
static func blocked() -> bool:
	if not active() or elapsed() < 4.0:
		return false
	return not OS.is_process_running(_pid) or not FileAccess.file_exists(_path)

static func folder() -> String:
	if DirAccess.dir_exists_absolute("/Volumes/SSDODRI25"):
		return "/Volumes/SSDODRI25/eclipse-recordings"
	return OS.get_environment("HOME").path_join("Movies/Eclipse")

static func toggle() -> void:
	# a blocked attempt is cleared first, so the next press really starts again
	if blocked():
		stop()
		return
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
	_path = dir.path_join("eclipse_%s.mp4" % stamp)
	# fragmented MP4: the file is playable even if the game dies mid-recording
	_pid = OS.create_process(FFMPEG, ["-nostdin", "-hide_banner", "-loglevel", "error",
		"-f", "avfoundation", "-capture_cursor", "1", "-capture_mouse_clicks", "1",
		"-framerate", "30", "-i", "Capture screen 0:none",
		"-c:v", "h264_videotoolbox", "-b:v", "8M", "-pix_fmt", "yuv420p",
		"-movflags", "+frag_keyframe+empty_moov", _path])
	_started = Time.get_ticks_msec() / 1000.0

static func stop() -> void:
	if not active():
		return
	if OS.is_process_running(_pid):
		OS.execute("/bin/kill", ["-TERM", str(_pid)])
		# SIGTERM lets ffmpeg finish the file; one stuck waiting on the permission prompt
		# ignores it, so it gets SIGKILL after 2 s rather than lingering after the game
		for i in 40:
			if not OS.is_process_running(_pid):
				break
			OS.delay_msec(50)
		if OS.is_process_running(_pid):
			OS.execute("/bin/kill", ["-KILL", str(_pid)])
	_pid = -1
	_path = ""
	_started = 0.0
