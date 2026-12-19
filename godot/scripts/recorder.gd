class_name Recorder
## One-click whole-screen recording with live game audio (ffmpeg AVFoundation hardware H.264
## + Godot AudioEffectCapture on the Master bus, muxed to AAC on stop):
## the title menu's Record row and F9 in a match toggle it; quitting stops it. ffmpeg stops
## cleanly on SIGTERM (screencapture -v can't be stopped early without losing the video). Videos land in
## /Volumes/SSDODRI25/ECLIPSE GAME ALL/eclipse-recordings when that drive is mounted, else ~/Movies/Eclipse.
## Godot.app (the desktop launcher opens the game through it) needs macOS Screen Recording permission; without it no
## file appears, and blocked() says so.

const FFMPEG := "/opt/homebrew/bin/ffmpeg"
const FFPROBE := "/opt/homebrew/bin/ffprobe"
const AUDIO_BUS := "Master"
const CAPTURE_BUFFER_SEC := 2.0

static var _pid := -1
static var _path := ""
static var _video_path := ""
static var _audio_path := ""
static var _started := 0.0
static var _video_first_at := -1.0
static var _mix_rate := 48000
static var _audio_frames := 0
static var _capture: AudioEffectCapture = null
static var _capture_bus := -1
static var _audio_file: FileAccess = null

static func available() -> bool:
	return OS.get_name() == "macOS" and DisplayServer.get_name() != "headless" and FileAccess.file_exists(FFMPEG)

static func active() -> bool:
	return _pid > 0

static func path() -> String:
	return _path

static func audio_frames_captured() -> int:
	return _audio_frames

static func has_audio_capture() -> bool:
	if _capture == null or _capture_bus < 0:
		return false
	return _find_capture_index(_capture_bus, _capture) >= 0

## Seconds since recording started (0 when not recording).
static func elapsed() -> float:
	return Time.get_ticks_msec() / 1000.0 - _started if active() else 0.0

## True once recording has run a few seconds with no growing file: ffmpeg quit (most often
## missing Screen Recording permission for the app that launched the game).
static func blocked() -> bool:
	if not active() or elapsed() < 4.0:
		return false
	var target := _video_path if _video_path != "" else _path
	return not OS.is_process_running(_pid) or not FileAccess.file_exists(target)

static func folder() -> String:
	if DirAccess.dir_exists_absolute("/Volumes/SSDODRI25"):
		return "/Volumes/SSDODRI25/ECLIPSE GAME ALL/eclipse-recordings"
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

static func _find_capture_index(bus: int, cap: AudioEffectCapture) -> int:
	if bus < 0 or cap == null:
		return -1
	for i in AudioServer.get_bus_effect_count(bus):
		if AudioServer.get_bus_effect(bus, i) == cap:
			return i
	return -1

## Attach an AudioEffectCapture to the Master bus so live game audio streams with zero mic bleed.
static func attach_audio_capture() -> bool:
	var bus := AudioServer.get_bus_index(AUDIO_BUS)
	if bus < 0:
		return false
	if _capture != null and _capture_bus == bus and _find_capture_index(bus, _capture) >= 0:
		_capture.clear_buffer()
		return true
	var cap := AudioEffectCapture.new()
	cap.buffer_length = CAPTURE_BUFFER_SEC
	var idx := AudioServer.get_bus_effect_count(bus)
	AudioServer.add_bus_effect(bus, cap, idx)
	AudioServer.set_bus_effect_enabled(bus, idx, true)
	cap.clear_buffer()
	_capture = cap
	_capture_bus = bus
	var rate := int(round(AudioServer.get_mix_rate()))
	_mix_rate = rate if rate >= 8000 else 48000
	return true

## Remove the Recorder's AudioEffectCapture from the Master bus without disturbing other effects.
static func detach_audio_capture() -> void:
	if _capture != null and _capture_bus >= 0:
		var idx := _find_capture_index(_capture_bus, _capture)
		if idx >= 0:
			AudioServer.remove_bus_effect(_capture_bus, idx)
	_capture = null
	_capture_bus = -1

## Stream stereo f32le PCM frames (`PackedVector2Array`) to `file`; returns frames written.
static func write_pcm_frames(file: FileAccess, frames: PackedVector2Array) -> int:
	if file == null or frames.is_empty():
		return 0
	var bytes := frames.to_byte_array()
	if bytes.size() == frames.size() * 8:
		file.store_buffer(bytes)
	else:
		for v in frames:
			file.store_float(v.x)
			file.store_float(v.y)
	return frames.size()

## Drain any captured stereo PCM frames from the Master bus into the open temp `.f32` file.
## Call every frame while the app runs (`main.gd::_process`).
static func poll() -> void:
	if not active():
		return
	if _video_first_at < 0.0 and _video_path != "" and FileAccess.file_exists(_video_path):
		var vf := FileAccess.open(_video_path, FileAccess.READ)
		if vf != null:
			var sz := vf.get_length()
			vf.close()
			if sz > 0:
				_video_first_at = Time.get_ticks_msec() / 1000.0
	if _capture != null and _audio_file != null:
		var avail := _capture.get_frames_available()
		if avail > 0:
			var frames := _capture.get_buffer(avail)
			_audio_frames += write_pcm_frames(_audio_file, frames)

static func start() -> void:
	if active() or not available():
		return
	var dir := folder()
	DirAccess.make_dir_recursive_absolute(dir)
	var stamp := Time.get_datetime_string_from_system().replace(":", "-").replace("T", "_")
	_path = dir.path_join("eclipse_%s.mp4" % stamp)
	_video_path = dir.path_join(".eclipse_%s.video.mp4" % stamp)
	_audio_path = dir.path_join(".eclipse_%s.audio.f32" % stamp)
	_audio_frames = 0
	_video_first_at = -1.0
	if attach_audio_capture():
		_audio_file = FileAccess.open(_audio_path, FileAccess.WRITE)
		if _audio_file == null:
			detach_audio_capture()
	# fragmented MP4: the file stays playable even if the game exits mid-recording;
	# -pixel_format uyvy422 avoids avfoundation's unsupported-yuv420p input warning.
	_pid = OS.create_process(FFMPEG, ["-nostdin", "-hide_banner", "-loglevel", "error",
		"-f", "avfoundation", "-pixel_format", "uyvy422", "-capture_cursor", "1", "-capture_mouse_clicks", "1",
		"-framerate", "30", "-i", "Capture screen 0:none",
		"-c:v", "h264_videotoolbox", "-b:v", "8M", "-pix_fmt", "yuv420p",
		"-movflags", "+frag_keyframe+empty_moov", _video_path])
	if _pid <= 0:
		if _audio_file != null:
			_audio_file.close()
			_audio_file = null
		detach_audio_capture()
		if FileAccess.file_exists(_audio_path):
			DirAccess.remove_absolute(_audio_path)
		_path = ""
		_video_path = ""
		_audio_path = ""
		return
	_started = Time.get_ticks_msec() / 1000.0

static func probe_duration(media_path: String) -> float:
	if not FileAccess.file_exists(FFPROBE) or not FileAccess.file_exists(media_path):
		return -1.0
	var out := []
	var rc := OS.execute(FFPROBE, ["-v", "error", "-show_entries", "format=duration",
		"-of", "default=noprint_wrappers=1:nokey=1", media_path], out, false)
	if rc != 0 or out.is_empty():
		return -1.0
	var txt := String(out[0]).strip_edges()
	return txt.to_float() if txt.is_valid_float() else -1.0

static func compute_audio_trim(audio_frames: int, mix_rate: int, video_dur: float, startup_offset: float) -> float:
	var audio_dur := float(audio_frames) / float(maxi(mix_rate, 1))
	if audio_dur <= 0.15:
		return 0.0
	if video_dur > 0.0 and audio_dur > video_dur + 0.04:
		return clampf(audio_dur - video_dur, 0.0, maxf(0.0, audio_dur - 0.1))
	if startup_offset > 0.04 and startup_offset < audio_dur - 0.1:
		return clampf(startup_offset, 0.0, 2.0)
	return 0.0

static func build_mux_args(video_path: String, audio_path: String, out_path: String, mix_rate: int, trim_sec: float = 0.0) -> PackedStringArray:
	var args := PackedStringArray(["-y", "-nostdin", "-hide_banner", "-loglevel", "error", "-i", video_path])
	if trim_sec > 0.005:
		args.append("-ss")
		args.append("%.3f" % trim_sec)
	args.append_array(PackedStringArray([
		"-f", "f32le", "-ar", str(maxi(mix_rate, 8000)), "-ac", "2", "-i", audio_path,
		"-map", "0:v:0", "-map", "1:a:0",
		"-c:v", "copy", "-c:a", "aac", "-b:a", "192k",
		"-movflags", "+faststart", "-shortest", out_path,
	]))
	return args

static func _file_size(p: String) -> int:
	if p == "" or not FileAccess.file_exists(p):
		return 0
	var f := FileAccess.open(p, FileAccess.READ)
	if f == null:
		return 0
	var sz := f.get_length()
	f.close()
	return sz

## Mux `video_path` and stereo `f32le` `audio_path` into `out_path`. Returns true on success.
static func mux_video_and_audio(video_path: String, audio_path: String, out_path: String, mix_rate: int, trim_sec: float = 0.0) -> bool:
	if not FileAccess.file_exists(FFMPEG):
		return false
	if _file_size(video_path) <= 0 or _file_size(audio_path) <= 0:
		return false
	var out := []
	var rc := OS.execute(FFMPEG, build_mux_args(video_path, audio_path, out_path, mix_rate, trim_sec), out, true)
	return rc == 0 and _file_size(out_path) > 0

static func stop() -> void:
	if not active():
		detach_audio_capture()
		if _audio_file != null:
			_audio_file.close()
			_audio_file = null
		return
	poll()
	if _audio_file != null:
		_audio_file.flush()
		_audio_file.close()
		_audio_file = null
	detach_audio_capture()
	var pid := _pid
	var final_path := _path
	var vpath := _video_path
	var apath := _audio_path
	var aframes := _audio_frames
	var rate := _mix_rate
	var started := _started
	var vfirst := _video_first_at
	_pid = -1
	_path = ""
	_video_path = ""
	_audio_path = ""
	_started = 0.0
	_video_first_at = -1.0
	_audio_frames = 0
	if OS.is_process_running(pid):
		OS.execute("/bin/kill", ["-TERM", str(pid)])
		# SIGTERM lets ffmpeg finish the file; one stuck waiting on the permission prompt
		# ignores it, so it gets SIGKILL after 2 s rather than lingering after the game
		for i in 40:
			if not OS.is_process_running(pid):
				break
			OS.delay_msec(50)
		if OS.is_process_running(pid):
			OS.execute("/bin/kill", ["-KILL", str(pid)])
	if _file_size(vpath) > 0:
		var muxed := false
		if aframes > 0 and _file_size(apath) > 0:
			var vdur := probe_duration(vpath)
			var startup := (vfirst - started) if (vfirst >= started and started > 0.0) else 0.0
			var trim := compute_audio_trim(aframes, rate, vdur, startup)
			muxed = mux_video_and_audio(vpath, apath, final_path, rate, trim)
		if muxed:
			DirAccess.remove_absolute(vpath)
		else:
			# Graceful fallback: preserve video-only recording when zero audio frames or mux failed.
			DirAccess.rename_absolute(vpath, final_path)
	elif vpath != "" and FileAccess.file_exists(vpath):
		DirAccess.remove_absolute(vpath)
	if apath != "" and FileAccess.file_exists(apath):
		DirAccess.remove_absolute(apath)
