class_name Sfx
extends Node
## The client's sound: the ElevenLabs clips, cue mapping, distance falloff, rate limits,
## a one-at-a-time announcer queue, the player's hero voice, game-phase music with
## crossfades and ambience by area. src/sound.rs is the 2D client's port of the same rules.
## Sounds are placed in stereo by their screen-space offset from the camera focus.
##
## Clip names may carry a playback rate after "@" ("roots@0.7"): kits that share a clip
## get a deeper or brighter take of it. Effects with several takes (VARIANTS) play a random
## take each time, never the same one twice in a row. Spells that travel or land later play
## a soft launch on CAST and their heavy sound on SPELL_IMPACT. The announcer and the hero
## voice have their own players, so combat sounds never cut a line off, and two hero lines
## never overlap.
##
## Every stream is loaded up front (preload_all, behind the menu and the loading card);
## nothing loads from disk mid-match. Effects share a pool of POOL players, which caps the
## voices playing at once.
##
## The jungle: react() routes the sim's jungle cues (NEUTRAL_SKILL, BOSS_SLAIN, PICKUP,
## EMBER_SAVE, EMBER_REVIVE, EMBER_FADE, PEARL_USE, PEARL_BREAK) and the attacks and deaths
## of its creatures (K_NEUTRAL) and Tharvok (K_BOSS) to on_neutral_event, on_boss_event,
## on_ember_event and on_pearl_event; jungle_tick() reads SimBridge.jungle() each frame for
## the pit's ambience, the camps filling (on_camp_spawn) and Tharvok seen back in his pit.
## Wards, misses and item passives: react() routes PLANT, MISS (uphill or dodged), CRIT
## and BASH to on_ward_event, on_miss, on_crit and on_bash, and a ward's death (K_WARD) to
## on_ward_event; each item with a use has its clip (SimBridge.item_sound).

const DIR := "res://assets/game/sfx/"
const MUSIC_DIR := "res://assets/game/music/"
## Effect players (the cap on effects sounding at once).
const POOL := 28

## Cast sounds (Cue.CAST) by hero and slot. For spells in LANDING_SFX this is the launch,
## played softly (unless FULL_LAUNCH); the landing carries the weight.
const SPELL_SFX := [
	["bow_shot@0.8", "bow_shot", "dash@1.2", "arrow_rain"],
	["sword_hit_b", "shield", "magic_cast@0.7", "roar@0.7"],
	["frost", "heal", "frost@0.8", "magic_cast@0.8"],
	["dash@0.8", "shield", "quake", "stoneweight_build"],
	["blink", "shadow_strike@1.3", "poison", "nightbound_bind"],
	["fire_mote", "inferno@1.4", "fire_mote@0.8", "inferno"],
	["roots", "heal", "roots@0.7", "whirlwind@0.75"],
	["whirlwind", "roar", "roar@0.7", "sword_hit_b@0.7"],
	["magic_cast", "hex", "quake@1.3", "wraiths"],
	["cannon_shot", "cannon_shot@1.4", "fire_mote@0.7", "cannon_shot@0.7"],
	["magic_cast@1.2", "whirlwind@1.3", "roar@1.4", "blink@0.8"],
	["whirlwind@1.2", "heal@1.2", "sword_hit_a", "roar@0.9"],
	["frost@1.3", "shield@1.2", "magic_cast@1.3", "frost@0.8"],
	["magic_cast@1.5", "shield@1.4", "heal@1.2", "heal@0.8"],
	["roar@0.6", "heal@0.8", "roar@1.1", "roar@0.5"],
	["frost@0.7", "wraiths@1.3", "shield@0.8", "quake@1.4"],
]
## Landing sounds of travelling and delayed spells (Cue.SPELL_IMPACT), by "hero:slot".
## Tor's Landslide cracks when it pins; each Deathmark step strikes; Storm Hammer and
## Magic Missile bash as they stun; Light Strike Array bursts; a Duel won rings out.
const LANDING_SFX := {"1:2": "stun_bash", "2:3": "meteor", "3:0": "boulder", "3:3": "stoneweight_crack",
	"4:1": "sword_hit_b@1.3", "4:3": "shadow_strike", "5:0": "fire_explode", "5:2": "fire_explode@0.8",
	"8:0": "magic_hit", "9:1": "grenade", "9:3": "artillery", "10:0": "stun_bash@1.2",
	"11:3": "roar@0.8", "12:0": "magic_hit@1.3",
	"15:1": "shadow_strike@0.9"}
## Allies' spells the player's hero thanks them for when hurt nearby ("hero:slot"): Arcane
## Mend, Living Grove, Ward Chime, Hallowed Grave and Choir of Bells.
const SAVE_SPELLS := ["2:1", "6:1", "13:1", "13:2", "13:3"]
## Casts with a landing that still sound in full: the ground forming, the bind taking hold,
## the duel called.
const FULL_LAUNCH := ["3:3", "4:3", "11:3"]
## Basic attacks: the release (ranged heroes) and the hit, by hero.
const LAUNCH_SFX := ["bow_shot", "", "magic_cast", "", "", "fire_mote", "bow_shot", "", "magic_cast", "cannon_shot",
	"", "", "magic_cast@1.3", "magic_cast@1.5", "magic_cast@0.8", "magic_cast@0.9"]
const IMPACT_SFX := ["arrow_hit", "sword_hit_a", "magic_hit", "boulder", "sword_hit_b", "magic_hit", "arrow_hit", "sword_hit_a", "magic_hit@0.8", "arrow_hit@0.8",
	"claw_hit_a", "sword_hit_b@0.85", "magic_hit@1.3", "magic_hit@1.5", "claw_hit_b", "magic_hit@0.9"]
## Every other clip the match can play, for preload_all().
const OTHER_SFX := ["tower_shot", "sword_hit_a", "sword_hit_b", "claw_hit_a", "claw_hit_b", "arrow_hit",
	"magic_hit", "hero_death", "tower_fall", "creep_death_a", "creep_death_b", "coins", "deny", "level_up",
	"alarm", "horn", "buy", "error", "ui_click", "forest_ambience", "vo_welcome", "vo_you_fell",
	"vo_enemy_slain", "vo_first_blood", "vo_double", "vo_triple", "vo_quad", "vo_penta", "vo_streak3",
	"vo_streak4", "vo_streak5", "vo_streak6", "vo_streak7", "vo_streak8", "vo_streak9",
	"vo_streak_broken", "vo_tower_lost", "vo_tower_won", "vo_tower_attack", "vo_victory", "vo_defeat",
	"vo_battle", "vo_core_ours", "vo_core_theirs"]
## The second batch's announcer lines (assets/sfx/vo_<line>.ogg).
const ANNOUNCER := ["vo_boss_slain_dawn", "vo_boss_slain_dusk", "vo_ember_claimed", "vo_ember_revive",
	"vo_ember_fades", "vo_boss_respawn", "vo_gloamwell_rises", "vo_gloamwell_dawn", "vo_gloamwell_dusk",
	"vo_wilds_awaken", "vo_highground_siege", "vo_ally_fallen", "vo_denied", "vo_comeback",
	"vo_thirty_seconds", "vo_choose_hero"]
## Takes per effect of the second batch: assets/sfx/<name>_1..n.ogg.
const VARIANTS := {"bounty": 3, "camp_respawn": 2, "charm": 2, "crit": 3, "drake_attack": 3,
	"drake_death": 3, "ember_fade": 2, "ember_pickup": 2, "ember_revive": 2, "favor": 2,
	"gloamwell_claim": 2, "gloamwell_rise": 2, "imp_attack": 3, "imp_death": 3, "lantern": 2,
	"lynx_attack": 3, "lynx_death": 3, "miss": 3, "nightbound_bind": 2, "nightbound_break": 2,
	"pearl": 2, "ping": 2, "respawn": 2, "shaman_cast": 3, "shaman_death": 3, "sprite_attack": 3,
	"sprite_death": 3, "stoneweight_build": 2, "stoneweight_crack": 2, "stun_bash": 3,
	"tharvok_bite": 3, "tharvok_death": 3, "tharvok_shockwave": 2, "tharvok_slam": 3,
	"tower_hit": 3, "ui_hover": 2, "ui_shop_open": 2, "ward_destroy": 2, "ward_plant": 2,
	"warden_attack": 3, "warden_death": 3, "wayglass": 2}
## Single-take effects and ambience loops of the second batch (assets/sfx/<name>.ogg).
const SINGLES := ["match_countdown", "tharvok_roar", "river_amb", "highground_amb", "tharvok_pit_amb"]
## Ducking (round 4): incidental sounds (attacks, tower shots, creep deaths, creature
## attacks) drop to DUCK_GAIN for DUCK_TIME after a big event (a hero or structure falling,
## an ultimate going off or landing, a pin, a bind breaking, the Gloamwell claimed, Tharvok
## slain, a Tide Ember burning to save its holder), easing back over the last half.
const DUCK_GAIN := 0.45
const DUCK_TIME := 0.7
## Counterplay by ear (`counterplay`): a bind that ends with more than this left broke.
const BIND_SNAP := 0.2
## The Gloamwell claimed: ours its chime and the Favor swell, theirs a dark low hit.
const CLAIM_OURS := ["gloamwell_claim", "favor"]
const CLAIM_THEIRS := ["hex@0.6", "quake@1.5"]
## Landslide's count passing its first and second third, and the pin (a low layer under
## the stoneweight_crack the pin's SPELL_IMPACT plays); a Deathmark bind breaking early.
const PIN_STEP_SFX := ["", "boulder@0.55", "boulder@0.7"]
const PIN_SFX := "quake@1.35"
const BIND_BREAK_SFX := ["nightbound_break"]
## Jungle creatures by the sim's NEUTRALS order (the sound family of each), and those that
## shoot (their cry plays on the shot and a soft impact on the hit; the others' on the hit).
const CREATURES := ["imp", "lynx", "shaman", "warden", "sprite", "drake"]
const RANGED_CREATURES := ["shaman", "sprite", "drake"]
## A camp that fills with creatures in sight this close to the camera is heard filling.
const CAMP_HEAR_R := 1300.0

## The player's hero voice: assets/sfx/voice/<VOICES[hero]>/<line>.ogg, in Defs.HEROES order,
## filed under each hero's asset key (Defs.HERO_SLUGS), never its display name. Bramgar and
## Vespera have no recordings yet: they borrow Sylvarch's ("thorne") and Malvessa's ("morwen").
const VOICES: Array[String] = ["veyra", "mordren", "aethra", "grothak", "sable", "pyra",
	"thorne", "grimjaw", "morwen", "brannoc", "kessa", "haldor", "yselle", "wenna", "thorne", "morwen"]
## Heroes speaking with another hero's recorded voice until their own is made.
const BORROWED_VOICES := {14: "thorne", 15: "morwen"}
const VOICE_LINES := ["spawn1", "spawn2", "move1", "move2", "attack", "kill1", "kill2", "ult1", "ult2",
	"death", "respawn", "level", "notready", "nomana", "buy", "lowhp", "deny", "laugh", "thanks", "boss",
	"ember", "taunt", "firstblood", "win"]
## Lines only some heroes recorded: a line for casting Q, W and E (Shendra, Tresdar, Vitrael and
## Dazelle; R says "ult" for every hero). Loaded where they exist; the rest stay quiet.
const CAST_LINES := ["cast_q", "cast_w", "cast_e"]
## Hero line categories: [lines, cooldown s, priority, chance]. A line of priority 3 or more
## cuts off a lower one still speaking; anything else waits its turn (is dropped). Lines of
## priority 1 or less also keep quiet while the announcer speaks. Move and attack acks share
## a cooldown of 6-10 s.
const HERO_LINES := {
	"spawn": [["spawn1", "spawn2"], 0.0, 4, 1.0],
	"move": [["move1", "move2"], 8.0, 0, 0.5],
	"attack": [["attack"], 8.0, 0, 0.5],
	"kill": [["kill1", "kill2"], 4.0, 3, 1.0],
	"laugh": [["laugh", "taunt"], 4.0, 3, 1.0],
	"ult": [["ult1", "ult2"], 6.0, 3, 0.9],
	"cast_q": [["cast_q"], 6.0, 1, 0.75],
	"cast_w": [["cast_w"], 6.0, 1, 0.75],
	"cast_e": [["cast_e"], 6.0, 1, 0.75],
	"death": [["death"], 0.0, 4, 1.0],
	"respawn": [["respawn"], 0.0, 3, 1.0],
	"level": [["level"], 25.0, 2, 1.0],
	"notready": [["notready"], 4.0, 1, 1.0],
	"nomana": [["nomana"], 4.0, 1, 1.0],
	"buy": [["buy"], 10.0, 1, 0.8],
	"lowhp": [["lowhp"], 12.0, 2, 1.0],
	"deny": [["deny"], 12.0, 1, 0.5],
	"thanks": [["thanks"], 25.0, 2, 1.0],
	"boss": [["boss"], 0.0, 3, 1.0],
	"ember": [["ember"], 0.0, 3, 1.0],
	"taunt": [["taunt", "laugh"], 3.0, 2, 1.0],
	"firstblood": [["firstblood"], 0.0, 4, 1.0],
	"win": [["win"], 0.0, 4, 1.0],
}
const HERO_VOLUME := 0.8
## A kill brings a laugh or taunt instead of the kill line this often.
const KILL_LAUGH := 0.18

## Music: track -> [loop-out second (where its ending fades), length, level]. Loops cross-
## fade into their next pass at the loop-out point; stingers play once.
const MUSIC := {
	"menu_theme": [103.4, 118.6, 0.42], "hero_select": [85.9, 88.7, 0.42], "loading": [82.9, 89.5, 0.4],
	"laning": [148.6, 149.6, 0.18], "laning_2": [148.7, 150.0, 0.18], "jungle": [142.4, 150.0, 0.15],
	"battle_mid": [149.9, 150.0, 0.22], "battle_late": [119.4, 119.5, 0.24], "siege": [119.9, 120.0, 0.26],
	"boss": [87.7, 89.7, 0.26], "victory": [16.6, 19.0, 0.5], "defeat": [16.0, 19.4, 0.6],
}
const STINGERS := ["victory", "defeat"]
const XFADE := 2.5
## In-match music: a state holds at least DWELL seconds before a calmer one takes over, a
## calmer one must be wanted for CALM_HOLD seconds first, and no two changes come closer
## than MIN_SWITCH (a fight, the siege or the boss may cut in after that).
const DWELL := 18.0
const CALM_HOLD := 6.0
const MIN_SWITCH := 6.0
## States by priority, the seconds each must be wanted before it cuts in, and its track.
const MUSIC_PRIO := {"laning": 1, "mid": 1, "late": 1, "jungle": 2, "fight": 3, "siege": 4, "boss": 5}
const MUSIC_ENTER := {"laning": 0.0, "mid": 0.0, "late": 0.0, "jungle": 6.0, "fight": 0.0, "siege": 2.0, "boss": 1.0}
## Game clock (s) where the laning beds give way to the mid game, and the mid game to the late.
const MID_GAME := 600.0
const LATE_GAME := 1500.0
## Inside this far of a base centre is its high ground (the plateau within its inner towers).
const HIGH_GROUND_R := 950.0
## Fights and the boss count when this close to the camera focus.
const FIGHT_R := 1500.0
const BOSS_R := 1700.0

var muted := false
## Master, music and SFX/voice levels, 0..1 (Settings / --music-volume).
var master_volume := 1.0
var music_volume := 1.0
var sfx_volume := 1.0
var listener := Vector2(2400, 2400)
## Game clock of the match (Battle sets it every frame).
var clock := 0.0
## Defs.HEROES index of the player's hero (-1: none speaks).
var hero_voice := -1
var _clips := {}
var _last := {}
var _voice: Array = []
var _voice_until := 0.0
var _scene := "silent"
var _loops := {}             # ambience: name -> AudioStreamPlayer
var _amb_level := {}         # ambience: name -> current linear level
var _amb_want := {}          # ambience: name -> wanted linear level
var _pool: Array[AudioStreamPlayer] = []
var _next := 0
var _announcer: AudioStreamPlayer
var _flips := {}             # a/b variant families -> which one played last
var _rates := {}             # "clip@rate" -> [clip, rate]
var _takes := {}             # variant family -> [file names]
var _last_take := {}         # variant family -> index of the take played last
var _ann_cd := {}            # announcer line -> earliest next time
## Hero voice.
var _hero_player: AudioStreamPlayer
## What was said and played this session ("hero:<category>", "vo:<line>", "music:<state>"
## -> count), for the smoke run's audio summary.
var stats := {}
var _hero_busy_until := 0.0
var _hero_prio := -1
var _hero_cd := {}
var _hero_last := {}
var _hero_pending: Array = []   # [category, latest time] waiting for the announcer
var _hero_want: Array = []      # best [category, priority] of this react() batch
var _lowhp_armed := true
## Music.
var _mplayers: Array[AudioStreamPlayer] = []
var _tracks: Array = []      # live tracks, newest last: {p, name, fade, dir}
var _music_name := ""        # the newest track ("" none)
var _menu_track := "menu_theme"
var _in_match := false
var _mstate := ""
var _mstate_since := 0.0
var _want_state := ""
var _want_since := 0.0
var _music_eval_t := 0.0
## Match state the music and announcer read.
var _cur := PackedFloat32Array()
var _fight_heat := 0.0
var _fight_until := -1.0
var _boss_until := -1.0
var _boss_last := -100.0
var _boss_pit := Vector2.INF
var _boss_known_up := true     # what the player's team last knew of Tharvok (jungle())
var _camp_up := PackedByteArray()  # per camp: up as the player's team knew it last frame
var _wilds_awake := false
var _area_t := 0.0
var _in_jungle := false
var _siege := false
var _hg_since := -1.0
var _duck_until := 0.0
var _pin_step := PackedInt32Array()      # per hero: its pin count's third last frame
var _bind_left := PackedFloat32Array()   # per hero: bind seconds left last frame
var _row_seen := PackedByteArray()       # per hero: its counterplay row was known
var _kills := [0, 0]
var _brawl := [0, 0]
var _brawl_before := [0, 0]
var _brawl_end := -1.0
var _horn_max := -1.0
var _said30 := false
var _countdown_played := false
var _wave_seen := 0
var _bases := PackedFloat32Array()
## Per item with a use (SimBridge.active_items() order): its clip (SimBridge.item_sound).
var _item_sfx: Array[String] = []
## The sim's streak-broken cue, if this build has one (-1 otherwise).
var _cue_streak_broken: int = Defs.Cue.get("STREAK_BROKEN", -1)
## Cues and unit kinds other branches add (-1 until Defs names them).
var _cue_miss: int = Defs.Cue.get("MISS", -1)
var _cue_plant: int = Defs.Cue.get("PLANT", -1)
var _cue_crit: int = Defs.Cue.get("CRIT", -1)
var _k_ward := -1

func _ready() -> void:
	var consts: Dictionary = load("res://scripts/defs.gd").get_script_constant_map()
	_k_ward = int(consts.get("K_WARD", -1))
	for i in POOL:
		var p := AudioStreamPlayer.new()
		add_child(p)
		_pool.append(p)
	_announcer = AudioStreamPlayer.new()
	add_child(_announcer)
	_hero_player = AudioStreamPlayer.new()
	add_child(_hero_player)
	for i in 3:
		var m := AudioStreamPlayer.new()
		add_child(m)
		_mplayers.append(m)
	for fam in VARIANTS:
		var names: Array[String] = []
		for k in int(VARIANTS[fam]):
			names.append("%s_%d" % [fam, k + 1])
		_takes[fam] = names
	# three stereo buses (left / centre / right) give cheap positional panning
	for side in ["L", "R"]:
		if AudioServer.get_bus_index("Pan" + side) >= 0:
			continue
		var idx := AudioServer.bus_count
		AudioServer.add_bus(idx)
		AudioServer.set_bus_name(idx, "Pan" + side)
		AudioServer.set_bus_send(idx, "Master")
		var pan := AudioEffectPanner.new()
		pan.pan = -0.55 if side == "L" else 0.55
		AudioServer.add_bus_effect(idx, pan)

func _now() -> float:
	return Time.get_ticks_msec() / 1000.0

## The stream behind a clip name: an effect or announcer line in DIR (.wav, else .ogg),
## "music_<track>" in MUSIC_DIR, "voice/<hero>/<line>". Loaded once, then cached.
func _stream(name: String) -> AudioStream:
	if _clips.has(name):
		return _clips[name]
	var paths: Array[String] = []
	if name.begins_with("music_"):
		paths = [MUSIC_DIR + name.substr(6) + ".ogg"]
	else:
		paths = [DIR + name + ".wav", DIR + name + ".ogg"]
	var s: AudioStream = null
	for path in paths:
		if ResourceLoader.exists(path):
			s = load(path)
			break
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

## The clips of the items with a use, looked up once.
func _item_clips() -> Array[String]:
	if _item_sfx.is_empty():
		for k in SimBridge.active_items():
			_item_sfx.append(String(SimBridge.item_sound(k)))
	return _item_sfx

## One take of effect family `fam`: random, never the one played last. Plain clips pass through.
func _take(fam: String) -> String:
	var names: Array = _takes.get(fam, [])
	if names.is_empty():
		return fam
	var n := names.size()
	var k := randi() % n
	if n > 1 and k == int(_last_take.get(fam, -1)):
		k = (k + 1 + randi() % (n - 1)) % n
	_last_take[fam] = k
	return names[k]

## Every clip name (effects, takes, announcer, music) the client can play: preload_all()
## loads them and tools/probe.gd checks that each one resolves.
static func all_clips() -> Array[String]:
	var names: Array[String] = []
	var add := func(n: String) -> void:
		var at := n.find("@")
		var base := n if at < 0 else n.left(at)
		if base == "" or names.has(base):
			return
		if VARIANTS.has(base):
			for k in int(VARIANTS[base]):
				var take := "%s_%d" % [base, k + 1]
				if not names.has(take):
					names.append(take)
		else:
			names.append(base)
	for n in OTHER_SFX:
		add.call(n)
	for row in SPELL_SFX:
		for n in row:
			add.call(n)
	for n in LANDING_SFX.values():
		add.call(n)
	for n in LAUNCH_SFX:
		add.call(n)
	for n in IMPACT_SFX:
		add.call(n)
	for n in ANNOUNCER:
		add.call(n)
	for n in VARIANTS:
		add.call(n)
	for n in PIN_STEP_SFX + [PIN_SFX] + BIND_BREAK_SFX + CLAIM_OURS + CLAIM_THEIRS:
		add.call(n)
	for n in SINGLES:
		add.call(n)
	# each item with a use: its clip
	for k in SimBridge.active_items():
		add.call(String(SimBridge.item_sound(k)))
	for t in MUSIC:
		names.append("music_" + t)
	return names

## The clip name of hero `h`'s voice line `line`.
static func voice_clip(h: int, line: String) -> String:
	return "voice/%s/%s" % [VOICES[posmod(h, VOICES.size())], line]

## Load every clip a match can play now (behind the loading card), not on first use.
func preload_all() -> void:
	for n in all_clips():
		_stream(n)
	if hero_voice >= 0:
		preload_hero(hero_voice)

## Load hero `h`'s 24 voice lines (and its spell lines, if it has them) and make it the
## voice that speaks.
func preload_hero(h: int) -> void:
	hero_voice = posmod(h, VOICES.size())
	for line in VOICE_LINES + CAST_LINES:
		_stream(voice_clip(hero_voice, line))

## The speaking hero recorded `line` (loaded by preload_hero).
func hero_has(line: String) -> bool:
	return hero_voice >= 0 and _stream(voice_clip(hero_voice, line)) != null

## Load the music (at start-up, behind the menu's first frames).
func preload_music() -> void:
	for t in MUSIC:
		_stream("music_" + t)

## Alternates between true and false per `family`, every call (a/b clip variants).
func _flip(family: String) -> bool:
	var f: bool = not _flips.get(family, false)
	_flips[family] = f
	return f

## An effect player: a free one, else the one started longest ago (the voice cap).
func _effect_player() -> AudioStreamPlayer:
	var n := _pool.size()
	for k in n:
		var i := (_next + k) % n
		if not _pool[i].playing:
			_next = (i + 1) % n
			return _pool[i]
	var p := _pool[_next]
	_next = (_next + 1) % n
	return p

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
	volume *= sfx_volume
	if muted or volume < 0.02 or name == "":
		return
	var now := _now()
	if _last.has(name) and now - _last[name] < gap:
		return
	var clip: Array = _split(name)
	var s := _stream(_take(clip[0]))
	if s == null:
		return
	var p := _effect_player()
	p.stream = s
	p.volume_db = linear_to_db(minf(volume, 1.0))
	p.pitch_scale = clip[1]
	p.bus = "PanL" if pan < -0.35 else ("PanR" if pan > 0.35 else "Master")
	p.play()
	_last[name] = now

## An effect at sim point `pos` (distance falloff and panning from the camera focus).
func play_at(name: String, pos: Vector2, volume: float, gap := 0.08, incidental := false) -> void:
	play(name, volume * _near(pos), gap, _pan(pos), incidental)

func ui(name: String) -> void:
	var v := 0.55
	if name == "ui_click":
		v = 0.35
	elif name == "error":
		v = 0.3
	elif name == "ui_hover":
		v = 0.16
	elif name == "ping":
		v = 0.35
	play(name, v, 0.06 if name == "ui_hover" else 0.05)

## Queue an announcer line. Muted, it is dropped (not saved up for the unmute). A line of
## priority 0 (ally fallen, denied, comeback) is said only when the announcer is free.
func announce(line: String, prio := 1) -> void:
	if muted:
		return
	if prio <= 0 and (not _voice.is_empty() or _now() < _voice_until):
		return
	if not _voice.has(line) and _voice.size() < 3:
		_voice.append(line)

## Announce `line` at most once per `cooldown` seconds.
func _announce_cd(line: String, cooldown: float, prio := 1) -> void:
	var now := _now()
	if now < float(_ann_cd.get(line, 0.0)):
		return
	_ann_cd[line] = now + cooldown
	announce(line, prio)

func match_start() -> void:
	_wave_seen = 0
	_kills = [0, 0]
	_brawl_end = -1.0
	_horn_max = -1.0
	_said30 = false
	_countdown_played = false
	_fight_heat = 0.0
	_fight_until = -1.0
	_boss_until = -1.0
	_boss_known_up = true
	_camp_up = PackedByteArray()
	_wilds_awake = false
	_lowhp_armed = true
	_pin_step.fill(0)
	_bind_left.fill(0.0)
	_row_seen.fill(0)
	_duck_until = 0.0
	_hero_cd.clear()
	_ann_cd.clear()
	set_scene("battle")
	_quiet_announcer()
	announce("vo_welcome")
	_in_match = true
	_mstate = ""
	_set_music_state("laning", _now())
	# the hero speaks once the announcer's welcome is done
	if hero_voice >= 0:
		_hero_pending = ["spawn", _now() + 6.0]

## A new scene (menu, battle, the silence after a match) drops the lines still queued
## or playing from the one before.
func set_scene(scene: String) -> void:
	if scene != _scene:
		_quiet_announcer()
		_hero_pending = []
	_scene = scene
	if scene == "menu":
		_in_match = false
		_play_music(_menu_track)
	elif scene == "silent" and _in_match:
		# the match is over: the ending's stinger (end_music) or quiet
		_in_match = false
		_fade_all_music()
	_sync_loops()

## The front end appears (at start-up, and back from a match): the menu's music. Which
## track follows the screen shown (`menu_screen`).
func enter_menu() -> void:
	set_scene("menu")

## The front end's screen: "title" (its theme) or "select" (the hero select's theme, and
## the announcer asks for a hero).
func menu_screen(screen: String) -> void:
	if screen == "title":
		_voice.erase("vo_choose_hero")
		menu_music("menu_theme")
	else:
		menu_music("hero_select")
		if _scene == "menu":
			announce("vo_choose_hero")

## Stop every player this node started (before freeing it outside the tree's exit).
func stop_all() -> void:
	for p in _loops.values():
		(p as AudioStreamPlayer).stop()
	for t in _tracks:
		(t["p"] as AudioStreamPlayer).stop()
	_tracks.clear()
	for p in _pool:
		p.stop()
	_announcer.stop()
	_hero_player.stop()

## The menu's music: "menu_theme" on the title, "hero_select" once a hero is being picked
## (and on the way back from a match).
func menu_music(track: String) -> void:
	_menu_track = track
	if _scene == "menu":
		_play_music(track)

## The loading card before a match.
func loading_music() -> void:
	_in_match = false
	_menu_track = "hero_select"
	_play_music("loading")

func _quiet_announcer() -> void:
	_voice.clear()
	_voice_until = 0.0
	if _announcer:
		_announcer.stop()

func toggle_mute() -> void:
	muted = not muted
	if muted:
		_quiet_announcer()
		_hero_pending = []
		if _hero_player:
			_hero_player.stop()
		_hero_busy_until = 0.0
		for t in _tracks:
			(t["p"] as AudioStreamPlayer).stop()
		_tracks.clear()
	elif _music_name != "":
		var name := _music_name
		_music_name = ""
		_play_music("loading" if STINGERS.has(name) else name)
	_sync_loops()

func set_master_volume(v: float) -> void:
	master_volume = clampf(v, 0.0, 1.0)
	var idx := AudioServer.get_bus_index("Master")
	if idx >= 0:
		AudioServer.set_bus_volume_db(idx, linear_to_db(master_volume) if master_volume > 0.001 else -80.0)

func set_music_volume(v: float) -> void:
	music_volume = clampf(v, 0.0, 1.0)

func set_sfx_volume(v: float) -> void:
	sfx_volume = clampf(v, 0.0, 1.0)

func apply_settings() -> void:
	set_master_volume(Settings.get_master_volume())
	set_music_volume(Settings.get_music_volume())
	set_sfx_volume(Settings.get_sfx_volume())

# ------------------------------------------------------------------ ambience

## Ambience by scene: the forest bed under the whole match; river, high ground and the
## boss pit fade in by the camera's distance from them (_update_areas).
func _sync_loops() -> void:
	var want: Array = []
	if not muted and _scene == "battle":
		want = ["forest_ambience", "river_amb", "highground_amb", "tharvok_pit_amb"]
	for name in _loops.keys():
		if not want.has(name):
			var old := _loops[name] as AudioStreamPlayer
			old.stop()
			old.queue_free()
			_loops.erase(name)
			_amb_level.erase(name)
	for name in want:
		if _loops.has(name):
			continue
		var s := _stream(name)
		if s == null:
			continue
		if s is AudioStreamOggVorbis:
			(s as AudioStreamOggVorbis).loop = true
		elif s is AudioStreamWAV:
			var w := s as AudioStreamWAV
			if w.loop_mode == AudioStreamWAV.LOOP_DISABLED:
				w.loop_mode = AudioStreamWAV.LOOP_FORWARD
				w.loop_begin = 0
				w.loop_end = int(w.get_length() * w.mix_rate)
		var p := AudioStreamPlayer.new()
		p.stream = s
		add_child(p)
		_loops[name] = p
		_amb_level[name] = 0.0
		if name == "forest_ambience":
			_amb_want[name] = 0.16
	_update_areas()

## The ambience wanted where the camera looks (every quarter second).
func _update_areas() -> void:
	if _scene != "battle":
		return
	var d := SimBridge.map_dists(listener.x, listener.y)
	if d.size() < 4:
		return
	var lane := d[0]
	var river := d[1]
	var base := minf(d[2], d[3])
	var r := clampf(1.0 - (river - 160.0) / 640.0, 0.0, 1.0)
	var hg := clampf(1.0 - (base - HIGH_GROUND_R + 250.0) / 600.0, 0.0, 1.0)
	var pit := 0.0
	if _boss_pit != Vector2.INF:
		pit = clampf(1.0 - (listener.distance_to(_boss_pit) - 300.0) / 900.0, 0.0, 1.0)
	_amb_want["river_amb"] = 0.55 * r
	_amb_want["highground_amb"] = 0.5 * hg
	_amb_want["tharvok_pit_amb"] = 0.45 * pit * (1.0 if _boss_known_up else 0.35)
	_amb_want["forest_ambience"] = 0.16 * (1.0 - 0.6 * maxf(r, maxf(hg, pit)))
	_in_jungle = lane > 500.0 and river > 350.0 and base > 1300.0

func _fade_ambience(dt: float) -> void:
	for name in _loops:
		var p := _loops[name] as AudioStreamPlayer
		var want := float(_amb_want.get(name, 0.0))
		var lvl := move_toward(float(_amb_level.get(name, 0.0)), want, dt * 0.25)
		_amb_level[name] = lvl
		var out_lvl := lvl * sfx_volume
		if out_lvl <= 0.005:
			if p.playing:
				p.stop()
			continue
		p.volume_db = linear_to_db(out_lvl)
		if not p.playing:
			p.play()

## Tharvok's pit (its ambience plays near it; jungle_tick sets it from SimBridge.jungle()).
func set_boss_pit(pos: Vector2) -> void:
	_boss_pit = pos

## The jungle this frame (Battle passes SimBridge.jungle() and the unit snapshot): the pit's
## place and whether the player's team knows Tharvok stands in it, the wilds awakening at
## the camps' first fill, and a camp near the camera filling with creatures in sight.
## Tharvok's return is heard only once the team sees him back (the sim: nobody hears him rise).
func jungle_tick(j: Dictionary, cur: PackedFloat32Array) -> void:
	var pit = j.get("pit")
	if pit is Vector2:
		_boss_pit = pit
	var up := bool(j.get("boss_up", true))
	if up and not _boss_known_up and _in_match:
		on_boss_event("back", _boss_pit)
	_boss_known_up = up
	var camps: PackedFloat32Array = j.get("camps", PackedFloat32Array())
	var n := camps.size() / 5
	if _camp_up.size() != n:
		_camp_up = PackedByteArray()
		_camp_up.resize(n)
	for k in n:
		var on := camps[k * 5 + 4] > 0.5
		if on and _camp_up[k] == 0:
			var at := Vector2(camps[k * 5], camps[k * 5 + 1])
			if not _wilds_awake:
				_wilds_awake = true
				on_camp_spawn(Vector2.INF, true)
			# up in the team's knowledge is also assumed for camps out of sight: only a
			# fill seen (creatures standing at it) near the camera is heard
			if at.distance_to(listener) < CAMP_HEAR_R and _creature_seen_near(cur, at, 260.0):
				on_camp_spawn(at, false)
		_camp_up[k] = 1 if on else 0

## A living jungle creature the player's team sees stands within `r` of `p`.
func _creature_seen_near(cur: PackedFloat32Array, p: Vector2, r: float) -> bool:
	var st := Defs.U_STRIDE
	for i in range(10, cur.size() / st):
		var b := i * st
		if int(cur[b + Defs.U_KIND]) != Defs.K_NEUTRAL or cur[b + Defs.U_HP] <= 0.0:
			continue
		if int(cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
			continue
		if Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]).distance_to(p) < r:
			return true
	return false

## Which team's high ground sim point `p` is on (-1: neither). For now the plateau within
## each base's inner towers; the height-tier branch can answer from its tiers instead.
func high_ground_team(p: Vector2) -> int:
	if _bases.is_empty():
		_bases = SimBridge.bases()
	for t in 2:
		if p.distance_to(Vector2(_bases[t * 2], _bases[t * 2 + 1])) < HIGH_GROUND_R:
			return t
	return -1

# ------------------------------------------------------------------ music

func _play_music(name: String, restart := false) -> void:
	if name == "" or not MUSIC.has(name):
		return
	if name == _music_name and not restart and not _tracks.is_empty():
		return
	_music_name = name
	if muted:
		return
	var s := _stream("music_" + name)
	if s == null:
		return
	if s is AudioStreamOggVorbis:
		(s as AudioStreamOggVorbis).loop = false
	for t in _tracks:
		t["dir"] = -1.0
	var p: AudioStreamPlayer = null
	for m in _mplayers:
		var used := false
		for t in _tracks:
			if t["p"] == m:
				used = true
		if not used:
			p = m
			break
	if p == null:
		# three tracks fading at once: the oldest gives way
		var old: Dictionary = _tracks.pop_front()
		p = old["p"]
		p.stop()
	p.stream = s
	p.volume_db = -80.0
	p.play()
	_tracks.append({"p": p, "name": name, "fade": 0.0, "dir": 1.0, "t0": _now()})

func _fade_all_music() -> void:
	for t in _tracks:
		t["dir"] = -1.0
	_music_name = ""

## The ending: the victory or defeat stinger, then the loading theme under the results.
func end_music(win: bool) -> void:
	_in_match = false
	_menu_track = "hero_select"
	_play_music("victory" if win else "defeat")

func _fade_music(dt: float) -> void:
	var i := 0
	while i < _tracks.size():
		var t: Dictionary = _tracks[i]
		var p: AudioStreamPlayer = t["p"]
		var info: Array = MUSIC[t["name"]]
		t["fade"] = clampf(float(t["fade"]) + float(t["dir"]) * dt / XFADE, 0.0, 1.0)
		if float(t["dir"]) < 0.0 and float(t["fade"]) <= 0.0:
			p.stop()
			_tracks.remove_at(i)
			continue
		var lvl: float = float(info[2]) * float(t["fade"]) * music_volume
		p.volume_db = linear_to_db(maxf(lvl, 0.0001))
		i += 1
	if _tracks.is_empty():
		return
	var cur: Dictionary = _tracks[_tracks.size() - 1]
	if float(cur["dir"]) < 0.0:
		return
	var name: String = cur["name"]
	var p: AudioStreamPlayer = cur["p"]
	# (a player is given a moment to report that it plays before "stopped" counts)
	var ended := not p.playing and _now() - float(cur["t0"]) > 1.0
	if STINGERS.has(name):
		if ended:
			_tracks.pop_back()
			_music_name = ""
			_play_music("loading")
		return
	var info: Array = MUSIC[name]
	var out := minf(float(info[0]), float(info[1]) - XFADE)
	if ended or p.get_playback_position() >= out:
		# the next pass crossfades in where this one's ending starts
		_play_music(next_pass(name), true)

## The track that follows `name` when it runs out: the two laning beds alternate, the
## others loop.
static func next_pass(name: String) -> String:
	if name == "laning":
		return "laning_2"
	if name == "laning_2":
		return "laning"
	return name

## The in-match state wanted now: [state, priority].
func _music_wanted() -> Array:
	var now := _now()
	if now < _boss_until:
		return ["boss", 5]
	if _siege:
		return ["siege", 4]
	if now < _fight_until:
		return ["fight", 3]
	if _in_jungle:
		return ["jungle", 2]
	if clock >= LATE_GAME:
		return ["late", 1]
	if clock >= MID_GAME:
		return ["mid", 1]
	return ["laning", 1]

## The priority-plus-hysteresis step: given the state wanted at time `now`, switch to it or
## hold the current one. Returns true when the state changed.
func music_step(want: String, now: float) -> bool:
	if want == _mstate:
		_want_state = want
		_want_since = now
		return false
	if want != _want_state:
		_want_state = want
		_want_since = now
	var held := now - _want_since
	var dwell := now - _mstate_since
	var up := int(MUSIC_PRIO.get(want, 0)) > int(MUSIC_PRIO.get(_mstate, 0))
	var ok := false
	if up:
		ok = held >= float(MUSIC_ENTER.get(want, 0.0)) and dwell >= MIN_SWITCH
	else:
		ok = held >= CALM_HOLD and dwell >= DWELL
	if ok:
		_set_music_state(want, now)
	return ok

func _count(key: String) -> void:
	stats[key] = int(stats.get(key, 0)) + 1

func _set_music_state(state: String, now: float) -> void:
	_count("music:" + state)
	_mstate = state
	_mstate_since = now
	_want_state = state
	_want_since = now
	var track := ""
	match state:
		"laning":
			track = "laning" if _music_name != "laning_2" else "laning_2"
		"mid":
			track = "battle_mid"
		"late":
			track = "battle_late"
		"fight":
			track = "battle_late" if clock >= LATE_GAME else "battle_mid"
		"siege":
			track = "siege"
		"boss":
			track = "boss"
		"jungle":
			track = "jungle"
	_play_music(track)

## The in-match state now (for the probe and the HUD's debug line).
func music_state() -> String:
	return _mstate

func music_track() -> String:
	return _music_name

# ------------------------------------------------------------------ hero voice

## The player's hero says a line of category `cat` (HERO_LINES), if its cooldown, chance and
## the voice channel allow. Returns whether it speaks.
func hero_say(cat: String, sure := false) -> bool:
	if muted or hero_voice < 0 or not HERO_LINES.has(cat):
		return false
	var spec: Array = HERO_LINES[cat]
	var now := _now()
	if now < float(_hero_cd.get(cat, 0.0)):
		return false
	if not sure and randf() > float(spec[3]):
		return false
	var prio: int = spec[2]
	if now < _hero_busy_until and not (prio >= 3 and prio > _hero_prio):
		return false
	if prio <= 1 and (now < _voice_until or not _voice.is_empty()):
		return false
	var lines: Array = spec[0]
	var k := 0
	if lines.size() > 1:
		k = randi() % lines.size()
		if k == int(_hero_last.get(cat, -1)):
			k = (k + 1) % lines.size()
	_hero_last[cat] = k
	var s := _stream(voice_clip(hero_voice, lines[k]))
	if s == null:
		return false
	var hv := HERO_VOLUME * sfx_volume
	if hv <= 0.005:
		return false
	_hero_player.stream = s
	_hero_player.volume_db = linear_to_db(hv)
	_hero_player.play()
	_hero_busy_until = now + s.get_length() + 0.3
	_hero_prio = prio
	_count("hero:" + cat)
	if cat == "move" or cat == "attack":
		var cd := randf_range(6.0, 10.0)
		_hero_cd["move"] = now + cd
		_hero_cd["attack"] = now + cd
	else:
		_hero_cd[cat] = now + float(spec[1])
	return true

## The hero line wanted by this batch of cues: the highest priority wins (said in react()).
func _want_line(cat: String) -> void:
	var prio: int = HERO_LINES[cat][2]
	if _hero_want.is_empty() or prio > int(_hero_want[1]):
		_hero_want = [cat, prio]

## Orders: a move or attack acknowledgement (sometimes; a shared 6-10 s cooldown).
func hero_order(attack: bool) -> void:
	hero_say("attack" if attack else "move")

## A spell refused: "notready" (cooldown) or "nomana".
func hero_refused(reason: String) -> void:
	hero_say(reason, true)

## The taunt key: a taunt or a laugh.
func hero_taunt() -> void:
	hero_say("taunt", true)

## Whether the hero is speaking now.
func hero_speaking() -> bool:
	return _now() < _hero_busy_until

# ------------------------------------------------------------------ hooks for other branches

## Tharvok, the Undertide: kind "attack" (his bite landing), "bash" (a blow that stuns),
## "shockwave", "engaged" (struck), "death" (`team` = the team that slew him; public news)
## and "back" (the player's team sees him returned to his pit). `pos` is where it happened.
## While he fights within BOSS_R of the camera the boss music plays, and his roar opens a
## fight after a lull.
func on_boss_event(kind: String, pos: Vector2, team := -1) -> void:
	var now := _now()
	var near := pos != Vector2.INF and pos.distance_to(listener) < BOSS_R
	if near and kind in ["attack", "bash", "shockwave", "engaged"]:
		if now - _boss_last > 20.0:
			play_at("tharvok_roar", pos, 0.7, 2.0)
		_boss_last = now
		_boss_until = now + 10.0
	match kind:
		"attack":
			play_at("tharvok_bite", pos, 0.6, 0.15)
		"bash":
			play_at("tharvok_slam", pos, 0.75, 0.3)
			play_at("stun_bash", pos, 0.5, 0.3)
		"shockwave":
			play_at("tharvok_shockwave", pos, 0.75, 0.5)
		"death":
			play("tharvok_death", 0.75 * maxf(_near(pos), 0.4), 1.0, _pan(pos))
			_boss_until = -1.0
			if team == 0 or team == 1:
				announce("vo_boss_slain_dawn" if team == 0 else "vo_boss_slain_dusk")
				if team == _my_team():
					_want_line("boss")
		"back":
			announce("vo_boss_respawn")

## A creature's attack cry (the Hollow Shaman's is a lighter take of its mend).
static func creature_attack(creature: String) -> String:
	return "shaman_cast@1.2" if creature == "shaman" else creature + "_attack"

## A jungle creature (`creature` in CREATURES): kind "shot" (a ranged creature shoots),
## "hit" (an attack lands), "cast" (the Stone Warden's slam, the Hollow Shaman's mend) or
## "death".
func on_neutral_event(kind: String, creature: String, pos: Vector2) -> void:
	if not CREATURES.has(creature):
		return
	var ranged := RANGED_CREATURES.has(creature)
	match kind:
		"shot":
			if ranged:
				play_at(creature_attack(creature), pos, 0.3, 0.12, true)
		"hit":
			if ranged:
				play_at("magic_hit@1.2", pos, 0.14, 0.1, true)
			else:
				play_at(creature_attack(creature), pos, 0.32, 0.12, true)
		"cast":
			if creature == "shaman":
				play_at("shaman_cast", pos, 0.4, 0.3)
			elif creature == "warden":
				play_at("warden_attack@0.8", pos, 0.45, 0.3)
				play_at("stun_bash", pos, 0.35, 0.3)
		"death":
			play_at(creature + "_death", pos, 0.4, 0.12)

## The Tide Ember (Tharvok's drop): kind "pickup" (public news), "save" (it burns as its
## holder falls), "rise" (the holder stands again where it fell) or "fade" (a held Ember
## runs out unused). `unit` is the hero.
func on_ember_event(kind: String, unit: int, pos: Vector2) -> void:
	match kind:
		"pickup":
			play("ember_pickup", 0.6 * maxf(_near(pos), 0.5), 1.0, _pan(pos))
			announce("vo_ember_claimed")
			if unit == Defs.me:
				_want_line("ember")
		"save":
			play("ember_revive", 0.65 * maxf(_near(pos), 0.4), 1.0, _pan(pos))
			announce("vo_ember_revive")
		"rise":
			play("respawn", 0.5 * (1.0 if unit == Defs.me else _near(pos)), 1.0, _pan(pos))
			if unit == Defs.me:
				_want_line("respawn")
				_lowhp_armed = true
		"fade":
			play("ember_fade", 0.5 * maxf(_near(pos), 0.4), 1.0, _pan(pos))
			announce("vo_ember_fades")

## The Deep Pearl (Tharvok's drop from his second fall): kind "pickup", "drink" (its heal
## begins) or "break" (a blow breaks the heal). `unit` is the hero.
func on_pearl_event(kind: String, unit: int, pos: Vector2) -> void:
	var mine := 1.2 if unit == Defs.me else 1.0
	match kind:
		"pickup":
			play_at("pearl@1.25", pos, 0.4 * mine, 0.5)
		"drink":
			play_at("pearl", pos, 0.55 * mine, 0.3)
		"break":
			play_at("pearl@0.65", pos, 0.5 * mine, 0.3)
			play_at("ward_destroy@1.3", pos, 0.3 * mine, 0.3)

## Watchlight wards: kind "plant" or "destroy".
func on_ward_event(kind: String, pos: Vector2) -> void:
	play_at("ward_plant" if kind == "plant" else "ward_destroy", pos, 0.5, 0.2)

## A jungle camp filled (jungle_tick); `first` for the camps' first fill (the wilds awaken).
func on_camp_spawn(pos: Vector2, first: bool) -> void:
	if first:
		_announce_cd("vo_wilds_awaken", 60.0)
	elif pos != Vector2.INF:
		play_at("camp_respawn", pos, 0.35, 1.0)

## An attack missed: uphill, or dodged.
func on_miss(pos: Vector2) -> void:
	play_at("miss", pos, 0.4, 0.1)

## A critical strike landed.
func on_crit(pos: Vector2) -> void:
	play_at("crit", pos, 0.6, 0.1)

## An attack bashed (stunned) its target.
func on_bash(pos: Vector2) -> void:
	play_at("stun_bash", pos, 0.55, 0.15)

## A minimap ping.
func ping() -> void:
	ui("ping")

## A radial chat-wheel callout (Y: 0..5, U: 6..11).
func chat_wheel(call: int) -> void:
	const CLIPS := ["ping@1.12", "ping@1.22", "ping@0.78", "ping@0.86", "ping@0.96", "ping@1.04",
		"ping@1.08", "ping@1.28", "ping@1.18", "ping@0.82", "ping@1.0", "ping@0.92"]
	play(CLIPS[clampi(call, 0, CLIPS.size() - 1)], 0.42, 0.08)

# ------------------------------------------------------------------ match events

func _near(p: Vector2) -> float:
	var d := p.distance_to(listener)
	return clampf(1.0 - (d - 650.0) / 1100.0, 0.0, 1.0)

func _pan(p: Vector2) -> float:
	return clampf((p.x - listener.x) / 900.0, -1.0, 1.0)

func _my_team() -> int:
	return int(_cur[Defs.me_row + Defs.U_TEAM]) if _cur.size() > Defs.me_row + Defs.U_TEAM else 0

## The first wave's countdown: `left` seconds until the opening horn (Battle calls it
## every frame until the first wave). "Thirty seconds" is said only when the match began
## with more than that to go.
func pre_horn(left: float) -> void:
	if _horn_max < 0.0:
		_horn_max = left
	if _horn_max > 31.0 and left <= 30.0 and not _said30:
		_said30 = true
		announce("vo_thirty_seconds")

## Consume a frame's cues (SimBridge.take_cues layout). `cur` is the unit snapshot.
func react(c: PackedFloat32Array, cur: PackedFloat32Array) -> void:
	_cur = cur
	var st := Defs.U_STRIDE
	var units := cur.size() / st
	var my_team := int(cur[Defs.me_row + Defs.U_TEAM])
	var kind_of := func(i: int) -> int: return int(cur[i * st + Defs.U_KIND]) if i >= 0 and i < units else -1
	var hero_of := func(i: int) -> int: return int(cur[i * st + Defs.U_HERO]) % SPELL_SFX.size() if i >= 0 and i < units else 0
	var team_of := func(i: int) -> int: return int(cur[i * st + Defs.U_TEAM]) if i >= 0 and i < units else 0
	var creature_of := func(i: int) -> String: return CREATURES[posmod(int(cur[i * st + Defs.U_HERO]), CREATURES.size())] if i >= 0 and i < units else ""
	var me := Vector2(cur[Defs.me_row + Defs.U_X], cur[Defs.me_row + Defs.U_Y]) if units > Defs.me else listener
	var n := c.size() / Defs.C_STRIDE
	_hero_want = []
	# big events this frame duck the frame's incidental hits too
	for k in n:
		var b := k * Defs.C_STRIDE
		var t := int(c[b])
		var a := int(c[b + 4])
		var x := int(c[b + 5])
		var big: bool = t == Defs.Cue.SHRINE_CLAIM or t == Defs.Cue.TOWER_FALL \
			or t == Defs.Cue.BOSS_SLAIN or t == Defs.Cue.EMBER_SAVE or t == Defs.C_FORTIFY \
			or (t == Defs.Cue.DEATH and kind_of.call(a) in [Defs.K_HERO, Defs.K_TOWER, Defs.K_CORE] and c[b + Defs.C_NEWS] == 0.0) \
			or ((t == Defs.Cue.CAST or t == Defs.Cue.SPELL_IMPACT) and x == 3 and kind_of.call(a) == Defs.K_HERO)
		if big:
			duck()
			break
	for k in n:
		var b := k * Defs.C_STRIDE
		var t := int(c[b])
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
						play(name, 0.38 * v * (1.25 if a == Defs.me else 1.0), 0.05, pan, true)
					Defs.K_TOWER, Defs.K_CORE:
						play("tower_shot", 0.5 * v, 0.1, pan, true)
					Defs.K_RANGED:
						play("magic_cast" if team_of.call(a) == 0 else "bow_shot", 0.12 * v, 0.12, pan, true)
					Defs.K_NEUTRAL:
						# the Hollow Shaman, Shard Sprite and Elder Drake shoot
						on_neutral_event("shot", creature_of.call(a), pos)
			Defs.Cue.ATTACK_HIT:
				var boost := 1.3 if (a == Defs.me or x == Defs.me) else 1.0
				var sk: int = kind_of.call(a)
				var tk: int = kind_of.call(x)
				var on_structure := tk == Defs.K_TOWER or tk == Defs.K_CORE
				match sk:
					Defs.K_HERO:
						play(IMPACT_SFX[hero_of.call(a)], 0.42 * v * boost, 0.04, pan, true)
						if on_structure:
							play("tower_hit", 0.3 * v * boost, 0.15, pan, true)
						elif tk == Defs.K_HERO and team_of.call(x) != team_of.call(a) and pos.distance_to(listener) < FIGHT_R:
							_fight_heat += 1.0
					Defs.K_MELEE:
						if on_structure:
							play("tower_hit", 0.16 * v * boost, 0.2, pan, true)
						else:
							var team: int = team_of.call(a)
							var even := _flip("melee%d" % team)
							var name := ("sword_hit_a" if even else "sword_hit_b") if team == 0 else ("claw_hit_a" if even else "claw_hit_b")
							play(name, 0.13 * v * boost, 0.09, pan, true)
					Defs.K_TOWER, Defs.K_CORE:
						play("magic_hit", 0.35 * v * boost, 0.1, pan, true)
					Defs.K_NEUTRAL:
						on_neutral_event("hit", creature_of.call(a), pos)
					Defs.K_BOSS:
						on_boss_event("attack", pos)
					_:
						if on_structure:
							play("tower_hit", 0.16 * v * boost, 0.2, pan, true)
						else:
							play("arrow_hit", 0.1 * v * boost, 0.1, pan, true)
				if tk == Defs.K_BOSS:
					on_boss_event("engaged", pos)
			Defs.Cue.CAST:
				if kind_of.call(a) == Defs.K_HERO:
					var h: int = hero_of.call(a)
					var slot := clampi(x, 0, 3)
					var key := "%d:%d" % [h, slot]
					# a spell that lands later only launches here: softly
					var vol := 0.3 if LANDING_SFX.has(key) and not FULL_LAUNCH.has(key) else 0.55
					play(SPELL_SFX[h][slot], vol * v * (1.2 if a == Defs.me else 1.0), 0.05, pan)
					if a == Defs.me and slot == 3:
						_want_line("ult")
					elif a == Defs.me and hero_has(CAST_LINES[slot]):
						_want_line(CAST_LINES[slot])
					elif a != Defs.me and team_of.call(a) == my_team and SAVE_SPELLS.has(key) \
							and pos.distance_to(me) < 550.0 and cur[Defs.me_row + Defs.U_HP] > 0.0 \
							and cur[Defs.me_row + Defs.U_HP] < 0.85 * cur[Defs.me_row + Defs.U_MHP]:
						# an ally's heal or shield reaches the player's hurt hero
						_want_line("thanks")
					if pos.distance_to(listener) < FIGHT_R and _enemy_hero_near(cur, pos, team_of.call(a), 900.0):
						_fight_heat += 1.0
			Defs.Cue.SPELL_IMPACT:
				var key := "%d:%d" % [hero_of.call(a), x]
				if LANDING_SFX.has(key):
					play(LANDING_SFX[key], 0.6 * v, 0.05, pan)
			Defs.Cue.DEATH:
				var dk: int = kind_of.call(a)
				match dk:
					Defs.K_HERO:
						# news (fell in the fog): the announcer only, no sound from there
						if c[b + Defs.C_NEWS] == 0.0:
							play("hero_death", 0.6 * maxf(v, 0.35), 0.1, pan)
						var victim_team: int = team_of.call(a)
						_count_kill(1 - victim_team)
						if pos.distance_to(listener) < FIGHT_R:
							_fight_heat += 3.0
						if a == Defs.me:
							announce("vo_you_fell")
							_want_line("death")
							_lowhp_armed = true
						elif x == Defs.me:
							announce("vo_enemy_slain")
							_want_line("laugh" if randf() < KILL_LAUGH else "kill")
						elif victim_team == my_team:
							_announce_cd("vo_ally_fallen", 20.0, 0)
						elif x >= 0 and x < 10 and x != Defs.me and team_of.call(x) == my_team and cur[Defs.me_row + Defs.U_HP] > 0.0 \
								and pos.distance_to(me) < 900.0:
							# an ally finished the enemy hero beside the player
							_want_line("thanks")
					Defs.K_TOWER, Defs.K_CORE:
						play("tower_fall", 0.8 * maxf(v, 0.4), 0.3, pan)
					_:
						if dk == Defs.K_BOSS:
							pass  # his fall is heard from BOSS_SLAIN (public news)
						elif dk == Defs.K_NEUTRAL:
							on_neutral_event("death", creature_of.call(a), pos)
						elif dk >= 0 and dk == _k_ward:
							on_ward_event("destroy", pos)
						else:
							play("creep_death_a" if _flip("creep_death") else "creep_death_b", 0.14 * v, 0.15, pan, true)
			Defs.Cue.BOUNTY:
				if a == Defs.me:
					# hero-kill (and assist) gold rings out; last-hit gold clinks
					if x >= 100:
						play("bounty", 0.5, 0.3)
					else:
						play("coins", 0.45, 0.05)
			Defs.Cue.DENY:
				play("deny", 0.4 * v * (1.0 if a == Defs.me else 0.5), 0.1, pan)
				if a == Defs.me:
					_want_line("deny")
					if randf() < 0.25:
						_announce_cd("vo_denied", 90.0, 0)
			Defs.Cue.LEVEL_UP:
				if a == Defs.me:
					play("level_up", 0.5, 0.2)
					_want_line("level")
			Defs.Cue.RESPAWN:
				if a == Defs.me:
					play("respawn", 0.5, 1.0)
					_want_line("respawn")
					_lowhp_armed = true
			Defs.Cue.FIRST_BLOOD:
				announce("vo_first_blood")
				if a == Defs.me:
					_want_line("firstblood")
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
			Defs.C_FORTIFY:
				play("shield@0.8" if a == my_team else "shield@0.65", 0.72, 0.5)
				play("favor" if a == my_team else "lantern@0.8", 0.52, 0.5)
			Defs.Cue.ITEM_USE:
				# each item with a use has its own clip
				var clips := _item_clips()
				if x >= 0 and x < clips.size() and int(SimBridge.active_items()[x]) != SimBridge.bloodmoon_item():
					play(clips[x], 0.55 * v * (1.2 if a == Defs.me else 1.0), 0.05, pan)
			Defs.Cue.BLOOD_MOON:
				play("roar" if x == 1 else "charm", 0.55 * v * (1.2 if a == Defs.me else 1.0), 0.05, pan)
			Defs.Cue.MISS:
				on_miss(pos)
			Defs.Cue.CRIT:
				on_crit(pos)
			Defs.Cue.BASH:
				on_bash(pos)
			Defs.Cue.PLANT:
				on_ward_event("plant", pos)
			Defs.Cue.DELIVERED:
				if a == Defs.me:
					play("buy", 0.4, 0.2)
			Defs.Cue.TELEPORT_START:
				# a Lodestar Scroll read (pos is the landing): a low hum where it is aimed,
				# and the reader's own cast where the camera is when it is yours
				play("magic_cast@0.7", 0.45 * maxf(v, 0.5 if a == Defs.me else 0.0), 0.1, pan)
			Defs.Cue.TELEPORT:
				# the hero steps out at the landing
				play("blink@0.85", 0.5 * maxf(v, 0.6 if a == Defs.me else 0.0), 0.1, pan)
			Defs.Cue.TELEPORT_CANCEL:
				if a == Defs.me:
					play("blink@0.6", 0.25, 0.2)
			Defs.Cue.SHRINE_RISE:
				# public news, heard wherever the camera is
				play("gloamwell_rise", 0.45, 1.0)
				announce("vo_gloamwell_rises")
			Defs.Cue.SHRINE_CLAIM:
				# ours its chime and the Favor swell, theirs a dark low hit (public news)
				for clip in (CLAIM_OURS if x == my_team else CLAIM_THEIRS):
					play(clip, 0.5, 1.0)
				announce("vo_gloamwell_dawn" if x == 0 else "vo_gloamwell_dusk")
			Defs.Cue.NEUTRAL_SKILL:
				# 0 a Stone Warden's slam, 1 a Hollow Shaman's mend, 2 Tharvok's shockwave, 3 his bash
				match x:
					0:
						on_neutral_event("cast", "warden", pos)
					1:
						on_neutral_event("cast", "shaman", pos)
					2:
						on_boss_event("shockwave", pos)
					3:
						on_boss_event("bash", pos)
			Defs.Cue.BOSS_SLAIN:
				# a = the hero that landed the blow, b = the team that slew him
				on_boss_event("death", pos, x)
			Defs.Cue.PICKUP:
				# a = the hero, b = the item
				if x == Defs.DROP_EMBER:
					on_ember_event("pickup", a, pos)
				else:
					on_pearl_event("pickup", a, pos)
			Defs.Cue.EMBER_SAVE:
				on_ember_event("save", a, pos)
			Defs.Cue.EMBER_REVIVE:
				on_ember_event("rise", a, pos)
			Defs.Cue.EMBER_FADE:
				on_ember_event("fade", a, pos)
			Defs.Cue.PEARL_USE:
				on_pearl_event("drink", a, pos)
			Defs.Cue.PEARL_BREAK:
				on_pearl_event("break", a, pos)
			Defs.Cue.VICTORY:
				set_scene("silent")
				_voice.clear()
				var win := a == my_team
				announce("vo_victory" if win else "vo_defeat")
				end_music(win)
				if win and hero_voice >= 0:
					_hero_pending = ["win", _now() + 6.0]
			_:
				_other_cue(t, pos)
	_watch_player(cur)
	_watch_brawl()
	if not _hero_want.is_empty():
		hero_say(_hero_want[0])
		_hero_want = []

## Cues this build may not have yet (matched by name through Defs; see the header).
func _other_cue(t: int, pos: Vector2) -> void:
	if t < 0:
		return
	if t == _cue_streak_broken:
		announce("vo_streak_broken")
	elif t == _cue_miss:
		on_miss(pos)
	elif t == _cue_plant:
		on_ward_event("plant", pos)
	elif t == _cue_crit:
		on_crit(pos)

## An enemy hero of `team`'s foes stands alive and seen within `r` of `p`.
func _enemy_hero_near(cur: PackedFloat32Array, p: Vector2, team: int, r: float) -> bool:
	for i in mini(10, cur.size() / Defs.U_STRIDE):
		var b := i * Defs.U_STRIDE
		if int(cur[b + Defs.U_TEAM]) == team or cur[b + Defs.U_HP] <= 0.0:
			continue
		if int(cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
			continue
		if Vector2(cur[b + Defs.U_X], cur[b + Defs.U_Y]).distance_to(p) < r:
			return true
	return false

## The player's own health: "low health" once per dip below a quarter.
func _watch_player(cur: PackedFloat32Array) -> void:
	if cur.size() < Defs.me_row + Defs.U_STRIDE:
		return
	var hp := cur[Defs.me_row + Defs.U_HP]
	var mhp := maxf(cur[Defs.me_row + Defs.U_MHP], 1.0)
	if hp <= 0.0:
		return
	if hp > 0.4 * mhp:
		_lowhp_armed = true
	elif hp < 0.25 * mhp and _lowhp_armed:
		_lowhp_armed = false
		_want_line("lowhp")

## Landslide and Deathmark by ear (round 4), from `SimBridge.counterplay` (what Dawn may
## know, so a hidden hero makes no sound): a stone grind, deeper at each third of a hero's
## pin count, a low hit under the pin's crack, and Deathmark's break when a bind breaks
## early (the bound hero got away, or Mortessa fell). Call once a frame with the battle's
## `counter`.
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
		var v := maxf(_near(pos), 0.35 if i == Defs.me else 0.0)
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
				play(clip, 0.55 * v, 0.3, pan)
			duck()
		_bind_left[i] = bind
		_row_seen[i] = 1 if seen else 0

## Hero kills by team, for the comeback line.
func _count_kill(team: int) -> void:
	if team < 0 or team > 1:
		return
	if clock > _brawl_end:
		_brawl = [0, 0]
		_brawl_before = _kills.duplicate()
	_brawl[team] += 1
	_kills[team] += 1
	_brawl_end = clock + 15.0

## A fight is over (15 s without a hero kill): the side that was behind by three or more
## kills and took it 3+ to at most 1 makes a comeback.
func _watch_brawl() -> void:
	if _brawl_end < 0.0 or clock <= _brawl_end:
		return
	_brawl_end = -1.0
	for w in 2:
		if _brawl[w] >= 3 and _brawl[1 - w] <= 1 and _brawl_before[w] + 3 <= _brawl_before[1 - w]:
			_announce_cd("vo_comeback", 60.0, 0)

## Siege: either side has two heroes on the other's high ground (enemies counted only in
## sight). The player's own high ground under enemy feet brings the announcer's warning.
func _update_siege(now: float) -> void:
	var units := mini(10, _cur.size() / Defs.U_STRIDE)
	if units == 0:
		_siege = false
		return
	var my_team := _my_team()
	var in_enemy := [0, 0]
	var on_mine := 0
	for i in units:
		var b := i * Defs.U_STRIDE
		if _cur[b + Defs.U_HP] <= 0.0 or int(_cur[b + Defs.U_FLAGS]) & Defs.F_HIDDEN != 0:
			continue
		var team := int(_cur[b + Defs.U_TEAM])
		var hg := high_ground_team(Vector2(_cur[b + Defs.U_X], _cur[b + Defs.U_Y]))
		if hg >= 0 and hg != team:
			in_enemy[team] += 1
			if hg == my_team:
				on_mine += 1
	_siege = in_enemy[0] >= 2 or in_enemy[1] >= 2
	if on_mine > 0:
		if _hg_since < 0.0:
			_hg_since = now
		elif now - _hg_since > 1.5:
			_announce_cd("vo_highground_siege", 60.0)
	else:
		_hg_since = -1.0

func wave_started() -> void:
	# the opening horn: the match countdown's drums and horn, else the old horn
	if not _countdown_played and _stream("match_countdown") != null:
		_countdown_played = true
		play("match_countdown", 0.55, 1.0)
	else:
		play("horn", 0.5, 1.0)
	announce("vo_battle")

## The announcer: one line at a time on its own player, with a short breath between.
## Also fades the music and ambience and runs the in-match music state machine.
func _process(dt: float) -> void:
	var now := _now()
	_fade_music(dt)
	if _scene == "battle":
		_area_t -= dt
		if _area_t <= 0.0:
			_area_t = 0.25
			_update_areas()
		_fade_ambience(dt)
	if _in_match:
		_fight_heat = maxf(_fight_heat - dt * 0.5, 0.0)
		if _fight_heat >= 4.0:
			_fight_until = now + 8.0
		_music_eval_t -= dt
		if _music_eval_t <= 0.0:
			_music_eval_t = 0.5
			_update_siege(now)
			music_step(_music_wanted()[0], now)
	if not _hero_pending.is_empty() and not muted:
		var free := _voice.is_empty() and now >= _voice_until
		if free or now > float(_hero_pending[1]):
			var cat: String = _hero_pending[0]
			_hero_pending = []
			hero_say(cat, true)
	if muted or _voice.is_empty() or _announcer.playing or now < _voice_until:
		return
	var line: String = _voice.pop_front()
	var s := _stream(line)
	if s == null:
		return
	_announcer.stream = s
	_announcer.volume_db = linear_to_db(maxf(0.85 * sfx_volume, 0.0001))
	_announcer.play()
	_count("vo:" + line)
	_voice_until = now + s.get_length() + 0.15
