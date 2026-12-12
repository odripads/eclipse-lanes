class_name Sfx
extends Node
## Port of src/sound.rs: the same ElevenLabs clips, cue mapping, distance falloff, rate
## limits, one-at-a-time announcer queue and looped scene layers. Sounds are placed in
## stereo by their screen-space offset from the camera focus.

const DIR := "res://assets/game/sfx/"

const SPELL_SFX := [
	["bow_shot", "dash", "dash", "arrow_rain"],
	["sword_hit_b", "shield", "dash", "quake"],
	["frost", "heal", "blink", "meteor"],
	["boulder", "shield", "quake", "quake"],
	["shadow_strike", "blink", "poison", "hex"],
	["fire_explode", "inferno", "dash", "inferno"],
	["roots", "heal", "roots", "roots"],
	["whirlwind", "roar", "quake", "roar"],
	["magic_cast", "hex", "frost", "wraiths"],
	["cannon_shot", "grenade", "dash", "artillery"],
]
## Landing sounds of travelling and delayed spells (Cue.SPELL_IMPACT), by "hero:slot".
const LANDING_SFX := {"2:3": "meteor", "3:0": "boulder", "3:3": "quake", "4:3": "shadow_strike",
	"5:0": "fire_explode", "8:0": "magic_hit", "9:1": "grenade", "9:3": "artillery"}
const LAUNCH_SFX := ["bow_shot", "", "magic_cast", "", "", "fire_mote", "bow_shot", "", "magic_cast", "cannon_shot"]
const IMPACT_SFX := ["arrow_hit", "sword_hit_a", "magic_hit", "boulder", "sword_hit_b", "magic_hit", "arrow_hit", "sword_hit_a", "magic_hit", "magic_hit"]
const SCENES := {
	"silent": [],
	"menu": [["music_menu", 0.42]],
	"battle": [["music_battle", 0.12], ["forest_ambience", 0.16]],
}

var muted := false
var listener := Vector2(2400, 2400)
var _clips := {}
var _last := {}
var _voice: Array = []
var _voice_until := 0.0
var _scene := "silent"
var _loops := {}             # name -> AudioStreamPlayer
var _pool: Array[AudioStreamPlayer] = []
var _next := 0
var _wave_seen := 0
var _bus_pan := {}

func _ready() -> void:
	for i in 28:
		var p := AudioStreamPlayer.new()
		add_child(p)
		_pool.append(p)
	# three stereo buses (left / centre / right) give cheap positional panning
	for side in ["L", "R"]:
		var idx := AudioServer.bus_count
		AudioServer.add_bus(idx)
		AudioServer.set_bus_name(idx, "Pan" + side)
		AudioServer.set_bus_send(idx, "Master")
		var pan := AudioEffectPanner.new()
		pan.pan = -0.55 if side == "L" else 0.55
		AudioServer.add_bus_effect(idx, pan)

func _now() -> float:
	return Time.get_ticks_msec() / 1000.0

func _stream(name: String) -> AudioStream:
	if _clips.has(name):
		return _clips[name]
	var path := DIR + name + ".wav"
	if name.begins_with("music_"):
		path = "res://assets/game/music/" + name.substr(6) + ".ogg"
	var s: AudioStream = null
	if ResourceLoader.exists(path):
		s = load(path)
	_clips[name] = s
	return s

## Play `name` at linear `volume` unless it played within `gap` seconds; `pan` -1..1.
func play(name: String, volume: float, gap: float, pan := 0.0) -> void:
	if muted or volume < 0.02 or name == "":
		return
	var now := _now()
	if _last.has(name) and now - _last[name] < gap:
		return
	var s := _stream(name)
	if s == null:
		return
	var p := _pool[_next]
	_next = (_next + 1) % _pool.size()
	p.stream = s
	p.volume_db = linear_to_db(minf(volume, 1.0))
	p.bus = "PanL" if pan < -0.35 else ("PanR" if pan > 0.35 else "Master")
	p.play()
	_last[name] = now

func ui(name: String) -> void:
	var v := 0.55
	if name == "ui_click":
		v = 0.35
	elif name == "error":
		v = 0.3
	play(name, v, 0.05)

func announce(line: String) -> void:
	if not _voice.has(line) and _voice.size() < 3:
		_voice.append(line)

func match_start() -> void:
	_wave_seen = 0
	_voice.clear()
	_voice_until = 0.0
	announce("vo_welcome")
	set_scene("battle")

func set_scene(scene: String) -> void:
	_scene = scene
	_sync_loops()

func toggle_mute() -> void:
	muted = not muted
	if muted:
		_voice.clear()
	_sync_loops()

func _sync_loops() -> void:
	var want: Array = [] if muted else SCENES.get(_scene, [])
	var names := want.map(func(l): return l[0])
	for name in _loops.keys():
		if not names.has(name):
			(_loops[name] as AudioStreamPlayer).queue_free()
			_loops.erase(name)
	for l in want:
		if _loops.has(l[0]):
			continue
		var s := _stream(l[0])
		if s == null:
			continue
		if s is AudioStreamOggVorbis:
			(s as AudioStreamOggVorbis).loop = true
		var p := AudioStreamPlayer.new()
		p.stream = s
		p.volume_db = linear_to_db(l[1])
		add_child(p)
		if not (s is AudioStreamOggVorbis):
			p.finished.connect(p.play)
		p.play()
		_loops[l[0]] = p

func _near(p: Vector2) -> float:
	var d := p.distance_to(listener)
	return clampf(1.0 - (d - 650.0) / 1100.0, 0.0, 1.0)

func _pan(p: Vector2) -> float:
	return clampf((p.x - listener.x) / 900.0, -1.0, 1.0)

## Consume a frame's cues (SimBridge.take_cues layout). `cur` is the unit snapshot.
func react(c: PackedFloat32Array, cur: PackedFloat32Array) -> void:
	var st := Defs.U_STRIDE
	var units := cur.size() / st
	var my_team := int(cur[Defs.U_TEAM])
	var kind_of := func(i: int) -> int: return int(cur[i * st + Defs.U_KIND]) if i >= 0 and i < units else -1
	var hero_of := func(i: int) -> int: return int(cur[i * st + Defs.U_HERO]) % 10 if i >= 0 and i < units else 0
	var team_of := func(i: int) -> int: return int(cur[i * st + Defs.U_TEAM]) if i >= 0 and i < units else 0
	var n := c.size() / Defs.C_STRIDE
	for k in n:
		var b := k * Defs.C_STRIDE
		var t := int(c[b])
		var time := c[b + 1]
		var pos := Vector2(c[b + 2], c[b + 3])
		var a := int(c[b + 4])
		var x := int(c[b + 5])
		var v := _near(pos)
		var pan := _pan(pos)
		match t:
			Defs.Cue.ATTACK_RELEASE:
				match kind_of.call(a):
					Defs.K_HERO:
						var name: String = LAUNCH_SFX[hero_of.call(a)]
						play(name, 0.38 * v * (1.25 if a == 0 else 1.0), 0.05, pan)
					Defs.K_TOWER, Defs.K_CORE:
						play("tower_shot", 0.5 * v, 0.1, pan)
					Defs.K_RANGED:
						play("magic_cast" if team_of.call(a) == 0 else "bow_shot", 0.12 * v, 0.12, pan)
			Defs.Cue.ATTACK_HIT:
				var boost := 1.3 if (a == 0 or x == 0) else 1.0
				match kind_of.call(a):
					Defs.K_HERO:
						play(IMPACT_SFX[hero_of.call(a)], 0.42 * v * boost, 0.04, pan)
					Defs.K_MELEE:
						var even := int(time) % 2 == 0
						var name := ("sword_hit_a" if even else "sword_hit_b") if team_of.call(a) == 0 else ("claw_hit_a" if even else "claw_hit_b")
						play(name, 0.13 * v * boost, 0.09, pan)
					Defs.K_TOWER, Defs.K_CORE:
						play("magic_hit", 0.35 * v * boost, 0.1, pan)
					_:
						play("arrow_hit", 0.1 * v * boost, 0.1, pan)
			Defs.Cue.CAST:
				if kind_of.call(a) == Defs.K_HERO:
					play(SPELL_SFX[hero_of.call(a)][mini(x, 3)], 0.55 * v * (1.2 if a == 0 else 1.0), 0.05, pan)
			Defs.Cue.SPELL_IMPACT:
				var key := "%d:%d" % [hero_of.call(a), x]
				if LANDING_SFX.has(key):
					play(LANDING_SFX[key], 0.6 * v, 0.05, pan)
			Defs.Cue.DEATH:
				match kind_of.call(a):
					Defs.K_HERO:
						play("hero_death", 0.6 * maxf(v, 0.35), 0.1, pan)
						if a == 0:
							announce("vo_you_fell")
						elif x == 0:
							announce("vo_enemy_slain")
					Defs.K_TOWER, Defs.K_CORE:
						play("tower_fall", 0.8 * maxf(v, 0.4), 0.3, pan)
					_:
						play("creep_death_a" if int(time) % 2 == 0 else "creep_death_b", 0.14 * v, 0.15, pan)
			Defs.Cue.BOUNTY:
				if a == 0:
					play("coins", 0.45, 0.05)
			Defs.Cue.DENY:
				play("deny", 0.4 * v * (1.0 if a == 0 else 0.5), 0.1, pan)
			Defs.Cue.LEVEL_UP:
				if a == 0:
					play("level_up", 0.5, 0.2)
			Defs.Cue.FIRST_BLOOD:
				announce("vo_first_blood")
			Defs.Cue.MULTI_KILL:
				announce(["", "", "vo_double", "vo_triple", "vo_quad", "vo_penta"][clampi(x, 2, 5)])
			Defs.Cue.STREAK:
				if x >= 3:
					announce("vo_streak%d" % mini(x, 9))
			Defs.Cue.TOWER_FALL:
				announce("vo_tower_lost" if a == my_team else "vo_tower_won")
			Defs.Cue.TOWER_UNDER_ATTACK:
				if a == my_team:
					play("alarm", 0.35, 5.0)
					announce("vo_tower_attack")
			Defs.Cue.VICTORY:
				set_scene("silent")
				_voice.clear()
				announce("vo_victory" if a == my_team else "vo_defeat")

func wave_started() -> void:
	play("horn", 0.5, 1.0)
	announce("vo_battle")

func _process(_dt: float) -> void:
	var now := _now()
	if now < _voice_until or muted or _voice.is_empty():
		return
	var line: String = _voice.pop_front()
	var s := _stream(line)
	var len := s.get_length() if s else 1.0
	_voice_until = now + len + 0.15
	play(line, 0.85, 0.0)
