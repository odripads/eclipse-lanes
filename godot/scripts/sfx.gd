class_name Sfx
extends Node
## Port of src/sound.rs: the same ElevenLabs clips, cue mapping, distance falloff, rate
## limits, one-at-a-time announcer queue and looped scene layers. Sounds are placed in
## stereo by their screen-space offset from the camera focus.
##
## Clip names may carry a playback rate after "@" ("roots@0.7"): kits that share a clip
## get a deeper or brighter take of it. Spells that travel or land later play a soft
## launch on CAST and their heavy sound on SPELL_IMPACT. The announcer has its own
## player, so combat sounds never cut a line off.

const DIR := "res://assets/game/sfx/"

## Cast sounds (Cue.CAST) by hero and slot. For spells in LANDING_SFX this is the launch,
## played softly; the landing carries the weight.
const SPELL_SFX := [
	["bow_shot", "dash@1.2", "dash", "arrow_rain"],
	["sword_hit_b", "shield", "dash", "quake"],
	["frost", "heal", "blink", "magic_cast@0.8"],
	["dash@0.8", "shield", "quake", "quake@0.8"],
	["shadow_strike", "blink", "poison", "blink@0.8"],
	["fire_mote", "inferno@1.4", "dash", "inferno"],
	["roots", "heal", "roots@0.7", "whirlwind@0.75"],
	["whirlwind", "roar", "quake@1.2", "roar@0.8"],
	["magic_cast", "hex", "frost", "wraiths"],
	["cannon_shot", "cannon_shot@1.4", "fire_mote@0.7", "cannon_shot@0.7"],
	["bow_shot@1.3", "dash@1.1", "roar@1.4", "dash@0.7"],
	["whirlwind@1.2", "dash@1.3", "sword_hit_a", "roar@0.9"],
	["frost@1.3", "shield@1.2", "magic_cast@1.3", "frost@0.8"],
	["magic_cast@1.5", "shield@1.4", "heal@1.2", "heal@0.8"],
]
## Landing sounds of travelling and delayed spells (Cue.SPELL_IMPACT), by "hero:slot".
const LANDING_SFX := {"2:3": "meteor", "3:0": "boulder", "3:3": "tower_fall@1.15", "4:3": "shadow_strike",
	"5:0": "fire_explode", "8:0": "magic_hit", "9:1": "grenade", "9:3": "artillery",
	"10:3": "quake@1.2", "12:0": "magic_hit@1.3"}
## Basic attacks: the release (ranged heroes) and the hit, by hero.
const LAUNCH_SFX := ["bow_shot", "", "magic_cast", "", "", "fire_mote", "bow_shot", "", "magic_cast", "cannon_shot",
	"", "", "magic_cast@1.3", "magic_cast@1.5"]
const IMPACT_SFX := ["arrow_hit", "sword_hit_a", "magic_hit", "boulder", "sword_hit_b", "magic_hit", "arrow_hit", "sword_hit_a", "magic_hit@0.8", "arrow_hit@0.8",
	"claw_hit_a", "sword_hit_b@0.85", "magic_hit@1.3", "magic_hit@1.5"]
## Per-hero voice lines, res://assets/game/vo/<hero>_<line>.ogg with the hero's name in lower
## case (build.sh copies assets/vo/*.ogg there), e.g. kessa_spawn1.ogg ... kessa_win.ogg;
## docs/heroes.md lists the set. A line plays when its file exists: Kessa, Haldor, Yselle and
## Wenna are recorded, the other heroes stay silent until theirs are. Only the player's hero
## speaks: at the start, on respawn, on each cast, on a kill, on death and on a win.
const HERO_VO := ["spawn1", "spawn2", "respawn", "cast_q", "cast_w", "cast_e", "cast_r",
	"kill1", "kill2", "death", "win"]
const VO_DIR := "res://assets/game/vo/"
## Every other clip the match can play, for preload_all().
const OTHER_SFX := ["tower_shot", "sword_hit_a", "sword_hit_b", "claw_hit_a", "claw_hit_b", "arrow_hit",
	"magic_hit", "hero_death", "tower_fall", "creep_death_a", "creep_death_b", "coins", "deny", "level_up",
	"alarm", "horn", "buy", "error", "ui_click", "vo_welcome", "vo_you_fell", "vo_enemy_slain",
	"vo_first_blood", "vo_double", "vo_triple", "vo_quad", "vo_penta", "vo_streak3", "vo_streak4",
	"vo_streak5", "vo_streak6", "vo_streak7", "vo_streak8", "vo_streak9", "vo_streak_broken",
	"vo_tower_lost", "vo_tower_won", "vo_tower_attack", "vo_victory", "vo_defeat", "vo_battle",
	"vo_core_ours", "vo_core_theirs",
	"music_battle", "forest_ambience"]
## The jungle's own clips, each with the existing clip it falls back to until it exists
## (see _or): Tharvok's bash, shockwave and fall, the Tide Ember taken, burning and
## raising its holder, the Deep Pearl drunk and broken, and the announcer's lines.
const JUNGLE_SFX := {
	"boss_bash": "claw_hit_a@0.6", "boss_shockwave": "quake@0.7", "boss_death": "roar@0.6",
	"ember_pickup": "level_up@0.8", "ember_burn": "inferno@0.8", "ember_revive": "level_up@0.7",
	"pearl_drink": "heal@0.9", "pearl_break": "deny@0.8",
}
const JUNGLE_VO := ["vo_tharvok_slain", "vo_ember_burns", "vo_ember_taken"]
## Ducking: incidental sounds (attacks, tower shots, creep deaths) drop to DUCK_GAIN for
## DUCK_TIME after a big event (a hero or structure falling, an ultimate going off or
## landing, a pin, a bind breaking, the Gloamwell claimed), easing back over the last half.
const DUCK_GAIN := 0.45
const DUCK_TIME := 0.7
## Counterplay by ear (`counterplay`): a bind that ends with more than this left broke.
const BIND_SNAP := 0.2
## The Gloamwell claimed: ours a bright rising chime, theirs a dark low hit.
const CLAIM_OURS := ["level_up@0.8", "shield@0.7"]
const CLAIM_THEIRS := ["hex@0.6", "quake@1.5"]
## Stoneweight's count passing its first and second third, and the pin; Nightbound breaking.
const PIN_STEP_SFX := ["", "boulder@0.55", "boulder@0.7"]
const PIN_SFX := "quake@1.35"
const BIND_BREAK_SFX := ["blink@0.6", "hex@1.55"]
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
var _announcer: AudioStreamPlayer
var _hero_voice: AudioStreamPlayer
var _hero_vo := {}           # HERO_VO line -> stream, for the player's hero: only lines on disk
var _hero_pending := ""      # a hero line waiting for the announcer to finish
var _flips := {}             # a/b variant families -> which one played last
var _rates := {}             # "clip@rate" -> [clip, rate]
var _duck_until := 0.0
var _pin_step := PackedInt32Array()
var _bind_left := PackedFloat32Array()
var _row_seen := PackedByteArray()
## The sim's streak-broken cue, if this build has one (-1 otherwise).
var _cue_streak_broken: int = Defs.Cue.get("STREAK_BROKEN", -1)

func _ready() -> void:
	for i in 28:
		var p := AudioStreamPlayer.new()
		add_child(p)
		_pool.append(p)
	_announcer = AudioStreamPlayer.new()
	add_child(_announcer)
	_hero_voice = AudioStreamPlayer.new()
	add_child(_hero_voice)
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

## "clip@rate" -> [clip, rate]; a bare name plays at rate 1.
func _split(name: String) -> Array:
	var r: Array = _rates.get(name, [])
	if r.is_empty():
		var at := name.find("@")
		r = [name, 1.0] if at < 0 else [name.left(at), name.substr(at + 1).to_float()]
		_rates[name] = r
	return r

## Load every clip a match can play now (behind the loading card), not on first use,
## with the recorded voice lines of `hero` (the player's).
func preload_all(hero := -1) -> void:
	_hero_vo.clear()
	_hero_pending = ""
	if hero >= 0 and hero < Defs.HEROES.size():
		var stem: String = VO_DIR + Defs.HEROES[hero].to_lower() + "_"
		for line in HERO_VO:
			if ResourceLoader.exists(stem + line + ".ogg"):
				_hero_vo[line] = load(stem + line + ".ogg")
	var names: Array = OTHER_SFX.duplicate()
	for row in SPELL_SFX:
		names.append_array(row)
	names.append_array(LANDING_SFX.values())
	names.append_array(LAUNCH_SFX)
	names.append_array(IMPACT_SFX)
	names.append_array(JUNGLE_SFX.keys())
	names.append_array(JUNGLE_SFX.values())
	names.append_array(JUNGLE_VO)
	for n in names:
		if n != "":
			_stream(_split(n)[0])

## A jungle clip by name, or the existing clip it stands in for while it doesn't exist.
func _or(name: String) -> String:
	return name if _stream(name) != null else String(JUNGLE_SFX.get(name, name))

## Alternates between true and false per `family`, every call (a/b clip variants).
func _flip(family: String) -> bool:
	var f: bool = not _flips.get(family, false)
	_flips[family] = f
	return f

## Duck incidental sounds for DUCK_TIME from now.
func duck() -> void:
	_duck_until = _now() + DUCK_TIME

## The gain incidental sounds get now: DUCK_GAIN just after a big event, back to 1 by
## the end of DUCK_TIME.
func duck_gain() -> float:
	var left := _duck_until - _now()
	if left <= 0.0:
		return 1.0
	return lerpf(1.0, DUCK_GAIN, clampf(left / (DUCK_TIME * 0.5), 0.0, 1.0))

## Play `name` at linear `volume` unless it played within `gap` seconds; `pan` -1..1.
## An `incidental` sound is ducked under big events (`duck`).
func play(name: String, volume: float, gap: float, pan := 0.0, incidental := false) -> void:
	if incidental:
		volume *= duck_gain()
	if muted or volume < 0.02 or name == "":
		return
	var now := _now()
	if _last.has(name) and now - _last[name] < gap:
		return
	var clip: Array = _split(name)
	var s := _stream(clip[0])
	if s == null:
		return
	var p := _pool[_next]
	_next = (_next + 1) % _pool.size()
	p.stream = s
	p.volume_db = linear_to_db(minf(volume, 1.0))
	p.pitch_scale = clip[1]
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

## The player's hero says `line` (HERO_VO) once the announcer is quiet; lines with no
## recording, and lines while muted, are dropped.
func hero_line(line: String) -> void:
	if not muted and _hero_vo.has(line):
		_hero_pending = line

## Queue an announcer line. Muted, it is dropped (not saved up for the unmute).
func announce(line: String) -> void:
	if muted:
		return
	if not _voice.has(line) and _voice.size() < 3:
		_voice.append(line)

func match_start() -> void:
	_wave_seen = 0
	set_scene("battle")
	_quiet_announcer()
	announce("vo_welcome")
	hero_line("spawn1" if _flip("vo_spawn") else "spawn2")

## A new scene (menu, battle, the silence after a match) drops the lines still queued
## or playing from the one before.
func set_scene(scene: String) -> void:
	if scene != _scene:
		_quiet_announcer()
	_scene = scene
	_sync_loops()

func _quiet_announcer() -> void:
	_voice.clear()
	_voice_until = 0.0
	_hero_pending = ""
	if _announcer:
		_announcer.stop()
	if _hero_voice:
		_hero_voice.stop()

func toggle_mute() -> void:
	muted = not muted
	if muted:
		_quiet_announcer()
	_sync_loops()

func _sync_loops() -> void:
	var want: Array = [] if muted else SCENES.get(_scene, [])
	var names := want.map(func(l): return l[0])
	for name in _loops.keys():
		if not names.has(name):
			var old := _loops[name] as AudioStreamPlayer
			old.stop()
			old.queue_free()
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
	var hero_of := func(i: int) -> int: return int(cur[i * st + Defs.U_HERO]) % SPELL_SFX.size() if i >= 0 and i < units else 0
	var team_of := func(i: int) -> int: return int(cur[i * st + Defs.U_TEAM]) if i >= 0 and i < units else 0
	var n := c.size() / Defs.C_STRIDE
	# big events this frame duck the frame's incidental hits too
	for k in n:
		var b := k * Defs.C_STRIDE
		var t := int(c[b])
		var a := int(c[b + 4])
		var x := int(c[b + 5])
		var big: bool = t == Defs.Cue.SHRINE_CLAIM or t == Defs.Cue.TOWER_FALL \
			or t == Defs.Cue.BOSS_SLAIN or t == Defs.Cue.EMBER_SAVE \
			or (t == Defs.Cue.DEATH and kind_of.call(a) in [Defs.K_HERO, Defs.K_TOWER, Defs.K_CORE] and c[b + Defs.C_NEWS] == 0.0) \
			or ((t == Defs.Cue.CAST or t == Defs.Cue.SPELL_IMPACT) and x == 3 and kind_of.call(a) == Defs.K_HERO)
		if big:
			duck()
			break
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
						play(name, 0.38 * v * (1.25 if a == 0 else 1.0), 0.05, pan, true)
					Defs.K_TOWER, Defs.K_CORE:
						play("tower_shot", 0.5 * v, 0.1, pan, true)
					Defs.K_RANGED:
						play("magic_cast" if team_of.call(a) == 0 else "bow_shot", 0.12 * v, 0.12, pan, true)
					Defs.K_NEUTRAL:
						# the Hollow Shaman, Shard Sprite and Elder Drake shoot
						var nk := int(cur[a * st + Defs.U_HERO])
						if nk == 5:
							play("fire_mote@0.8", 0.16 * v, 0.12, pan, true)
						elif nk == 2 or nk == 4:
							play("magic_cast@0.9", 0.12 * v, 0.12, pan, true)
			Defs.Cue.ATTACK_HIT:
				var boost := 1.3 if (a == 0 or x == 0) else 1.0
				match kind_of.call(a):
					Defs.K_HERO:
						play(IMPACT_SFX[hero_of.call(a)], 0.42 * v * boost, 0.04, pan, true)
					Defs.K_MELEE:
						var team: int = team_of.call(a)
						var even := _flip("melee%d" % team)
						var name := ("sword_hit_a" if even else "sword_hit_b") if team == 0 else ("claw_hit_a" if even else "claw_hit_b")
						play(name, 0.13 * v * boost, 0.09, pan, true)
					Defs.K_TOWER, Defs.K_CORE:
						play("magic_hit", 0.35 * v * boost, 0.1, pan, true)
					Defs.K_NEUTRAL:
						var nk := int(cur[a * st + Defs.U_HERO])
						if nk == 0 or nk == 1 or nk == 3:
							var even := _flip("wild")
							var claw := "claw_hit_a" if even else "claw_hit_b"
							play(claw + ("@0.8" if nk == 3 else ""), 0.14 * v * boost, 0.09, pan, true)
						else:
							play("magic_hit@1.2", 0.12 * v * boost, 0.1, pan, true)
					Defs.K_BOSS:
						play(_or("boss_bash"), 0.42 * v * boost, 0.1, pan, true)
					_:
						play("arrow_hit", 0.1 * v * boost, 0.1, pan, true)
			Defs.Cue.CAST:
				if kind_of.call(a) == Defs.K_HERO:
					var h: int = hero_of.call(a)
					var slot := clampi(x, 0, 3)
					# a spell that lands later only launches here: softly
					var vol := 0.3 if LANDING_SFX.has("%d:%d" % [h, slot]) else 0.55
					play(SPELL_SFX[h][slot], vol * v * (1.2 if a == 0 else 1.0), 0.05, pan)
					if a == 0:
						hero_line(["cast_q", "cast_w", "cast_e", "cast_r"][slot])
			Defs.Cue.SPELL_IMPACT:
				var key := "%d:%d" % [hero_of.call(a), x]
				if LANDING_SFX.has(key):
					play(LANDING_SFX[key], 0.6 * v, 0.05, pan)
			Defs.Cue.DEATH:
				match kind_of.call(a):
					Defs.K_HERO:
						# news (fell in the fog): the announcer only, no sound from there
						if c[b + Defs.C_NEWS] == 0.0:
							play("hero_death", 0.6 * maxf(v, 0.35), 0.1, pan)
						if a == 0:
							announce("vo_you_fell")
							hero_line("death")
						elif x == 0:
							announce("vo_enemy_slain")
							hero_line("kill1" if _flip("vo_kill") else "kill2")
					Defs.K_TOWER, Defs.K_CORE:
						play("tower_fall", 0.8 * maxf(v, 0.4), 0.3, pan)
					_:
						play("creep_death_a" if _flip("creep_death") else "creep_death_b", 0.14 * v, 0.15, pan, true)
			Defs.Cue.BOUNTY:
				if a == 0:
					play("coins", 0.45, 0.05)
			Defs.Cue.DENY:
				play("deny", 0.4 * v * (1.0 if a == 0 else 0.5), 0.1, pan)
			Defs.Cue.LEVEL_UP:
				if a == 0:
					play("level_up", 0.5, 0.2)
			Defs.Cue.RESPAWN:
				if a == 0:
					hero_line("respawn")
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
			Defs.Cue.ITEM_USE:
				# Clearwater Charm, Wayglass Shard, Hearthward Lantern
				var item_sfx: String = ["heal", "blink", "shield"][clampi(x, 0, 2)]
				play(item_sfx, 0.5 * v * (1.2 if a == 0 else 1.0), 0.05, pan)
			Defs.Cue.PLANT:
				play("shield@1.35", 0.3 * v * (1.3 if a == 0 else 1.0), 0.05, pan)
			Defs.Cue.SHRINE_RISE:
				# public news, heard wherever the camera is
				play("quake", 0.3, 1.0)
			Defs.Cue.SHRINE_CLAIM:
				for clip in (CLAIM_OURS if x == my_team else CLAIM_THEIRS):
					play(clip, 0.5, 1.0)
			Defs.Cue.NEUTRAL_SKILL:
				# 0 a Stone Warden's slam, 1 a Shaman's mend, 2 Tharvok's shockwave, 3 his bash
				match x:
					0:
						play("quake@1.2", 0.35 * v, 0.3, pan)
					1:
						play("heal@1.2", 0.22 * v, 0.3, pan)
					2:
						play(_or("boss_shockwave"), 0.65 * v, 0.5, pan)
					3:
						play("quake@1.4", 0.4 * v, 0.3, pan)
			Defs.Cue.BOSS_SLAIN:
				# public news: heard wherever the camera is
				play(_or("boss_death"), 0.7 * maxf(v, 0.45), 1.0, pan)
				announce("vo_tharvok_slain")
			Defs.Cue.PICKUP:
				if x == Defs.DROP_EMBER:
					play(_or("ember_pickup"), 0.5 * v, 0.5, pan)
					if team_of.call(a) == my_team:
						announce("vo_ember_taken")
				else:
					play("heal@1.3", 0.4 * v, 0.5, pan)
			Defs.Cue.EMBER_SAVE:
				play(_or("ember_burn"), 0.6 * maxf(v, 0.35), 0.5, pan)
				announce("vo_ember_burns")
			Defs.Cue.EMBER_REVIVE:
				play(_or("ember_revive"), 0.6 * maxf(v, 0.35), 0.5, pan)
			Defs.Cue.EMBER_FADE:
				if a == 0:
					play("hex@0.8", 0.4, 0.5)
			Defs.Cue.PEARL_USE:
				play(_or("pearl_drink"), 0.5 * v * (1.2 if a == 0 else 1.0), 0.3, pan)
			Defs.Cue.PEARL_BREAK:
				play(_or("pearl_break"), 0.5 * v * (1.2 if a == 0 else 1.0), 0.3, pan)
			Defs.Cue.VICTORY:
				set_scene("silent")
				_voice.clear()
				announce("vo_victory" if a == my_team else "vo_defeat")
				if a == my_team:
					hero_line("win")
			_:
				if t == _cue_streak_broken:
					announce("vo_streak_broken")

## Stoneweight and Nightbound by ear, from `SimBridge.counterplay` (what Dawn may know,
## so a hidden hero makes no sound): a stone grind, deeper at each third of a hero's pin
## count, a sharp crack when it pins, and a snap when a bind breaks early (the bound
## hero got away, or Sable fell). Call once a frame with the battle's `counter`.
func counterplay(counter: PackedFloat32Array, cur: PackedFloat32Array) -> void:
	var st := SimBridge.COUNTER_STRIDE
	var n := mini(10, counter.size() / st)
	if _pin_step.size() < n:
		_pin_step.resize(n)
		_bind_left.resize(n)
		_row_seen.resize(n)
	var third := SimBridge.pin_time() / 3.0
	for i in n:
		var o := i * st
		var b := i * Defs.U_STRIDE
		var seen := counter[o + 5] > 0.0
		var pos := Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]) if cur.size() > b + Defs.U_Y else listener
		var v := maxf(_near(pos), 0.35 if i == 0 else 0.0)
		var pan := _pan(pos)
		var step := mini(int(counter[o] / third), 2) if seen else 0
		var was := _pin_step[i]
		if step > was:
			play(PIN_STEP_SFX[step], 0.4 * v, 0.2, pan)
		elif was == 2 and step == 0 and seen and cur.size() > b + Defs.U_FLAGS \
				and int(cur[b + Defs.U_FLAGS]) & Defs.F_STUN != 0:
			play(PIN_SFX, 0.55 * v, 0.3, pan)
			duck()
		_pin_step[i] = step
		var bind := counter[o + 1] if seen else 0.0
		if seen and _row_seen[i] == 1 and _bind_left[i] > BIND_SNAP and bind <= 0.0:
			for clip in BIND_BREAK_SFX:
				play(clip, 0.45 * v, 0.3, pan)
			duck()
		_bind_left[i] = bind
		_row_seen[i] = 1 if seen else 0

func wave_started() -> void:
	play("horn", 0.5, 1.0)
	announce("vo_battle")

## The announcer: one line at a time on its own player, with a short breath between.
func _process(_dt: float) -> void:
	# the hero's own line goes after the announcer's queue, and neither talks over the other
	if _hero_pending != "" and _voice.is_empty() and not _announcer.playing and not _hero_voice.playing:
		_hero_voice.stream = _hero_vo.get(_hero_pending)
		_hero_voice.volume_db = linear_to_db(0.8)
		_hero_voice.play()
		_hero_pending = ""
	var now := _now()
	if muted or _voice.is_empty() or _announcer.playing or _hero_voice.playing or now < _voice_until:
		return
	var line: String = _voice.pop_front()
	var s := _stream(line)
	if s == null:
		return
	_announcer.stream = s
	_announcer.volume_db = linear_to_db(0.85)
	_announcer.play()
	_voice_until = now + s.get_length() + 0.15
