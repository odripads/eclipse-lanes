class_name Settings
## Persistent user settings: rebindable hotkeys, gameplay toggles, camera feel,
## audio volumes and display/graphics options. Auto-loads from user://settings.cfg
## on first access so every client screen (title, hero select, battle, HUD, camera,
## audio) reads one source of truth.

const CONFIG_PATH := "user://settings.cfg"
const QUALITIES := ["low", "balanced", "high"]

const DEFAULT_KEYS := {
	"skill_0": KEY_Q,
	"skill_1": KEY_W,
	"skill_2": KEY_E,
	"skill_3": KEY_R,
	"item_0": KEY_1,
	"item_1": KEY_2,
	"item_2": KEY_3,
	"item_3": KEY_4,
	"item_4": KEY_5,
	"item_5": KEY_6,
	"tp": KEY_T,
	"fortify": KEY_J,
	"talents": KEY_O,
	"chat_wheel_1": KEY_Y,
	"chat_wheel_2": KEY_U,
	"pearl": KEY_V,
	"taunt": KEY_L,
	"select_hero": KEY_F1,
	"select_other": KEY_SECTION,
	"select_all": KEY_F2,
	"attack": KEY_A,
	"stop": KEY_S,
	"hold": KEY_D,
	# shares D with Hold: it only answers while Vespera has Familiars (SHARED_KEYS)
	"stone_form": KEY_D,
	"home": KEY_H,
	"shop": KEY_B,
	"quick_buy": KEY_N,
	"courier": KEY_C,
}

const ACTION_TITLES := {
	"skill_0": "Ability 1 (Q)",
	"skill_1": "Ability 2 (W)",
	"skill_2": "Ability 3 (E)",
	"skill_3": "Ultimate (R)",
	"item_0": "Item Slot 1",
	"item_1": "Item Slot 2",
	"item_2": "Item Slot 3",
	"item_3": "Item Slot 4",
	"item_4": "Item Slot 5",
	"item_5": "Item Slot 6",
	"tp": "Teleport Scroll",
	"fortify": "Fortify",
	"talents": "Talents",
	"chat_wheel_1": "Chat Wheel 1",
	"chat_wheel_2": "Chat Wheel 2",
	"pearl": "Deep Pearl",
	"taunt": "Hero Taunt",
	"select_hero": "Select Hero",
	"select_other": "Select Other Units",
	"select_all": "Select All Units",
	"attack": "Attack-Move",
	"stop": "Stop",
	"hold": "Hold Position",
	"stone_form": "Vespera: Stone Form",
	"home": "Walk Home",
	"shop": "Armory / Shop",
	"quick_buy": "Quick-Buy Next",
	"courier": "Courier Deliver",
}

## Actions that may sit on one key together: Vespera's Stone Form takes the key only while
## she has Familiars, Hold has it the rest of the time.
const SHARED_KEYS := ["hold", "stone_form"]

static var _loaded := false
static var _keys := {}

static var quick_cast_skills := false
static var quick_cast_items := false
static var auto_buy_default := true
static var edge_pan := true
static var pan_speed := 1.0
static var master_volume := 1.0
static var music_volume := 1.0
static var sfx_volume := 1.0
static var fullscreen := true
static var quality := "balanced"
## Play Online: the name other players see, the last host address and port joined, and
## the seat token of the match last joined (to rejoin it after a restart).
static var online_name := "Player"
static var online_ip := ""
static var online_port := 24680
static var rejoin_address := ""
static var rejoin_token := ""

static func _ensure_loaded() -> void:
	if not _loaded:
		load_settings()

static func _apply_default_values() -> void:
	_keys = DEFAULT_KEYS.duplicate()
	quick_cast_skills = false
	quick_cast_items = false
	auto_buy_default = true
	edge_pan = true
	pan_speed = 1.0
	master_volume = 1.0
	music_volume = 1.0
	sfx_volume = 1.0
	fullscreen = true
	quality = "balanced"
	online_name = "Player"
	online_ip = ""
	online_port = 24680
	rejoin_address = ""
	rejoin_token = ""

static func load_settings(path := CONFIG_PATH) -> void:
	_apply_default_values()
	_loaded = true
	var cfg := ConfigFile.new()
	if cfg.load(path) != OK:
		return
	for action: String in DEFAULT_KEYS:
		var kc := int(cfg.get_value("keys", action, DEFAULT_KEYS[action]))
		if kc > 0:
			_keys[action] = kc
	quick_cast_skills = bool(cfg.get_value("gameplay", "quick_cast_skills", false))
	quick_cast_items = bool(cfg.get_value("gameplay", "quick_cast_items", false))
	auto_buy_default = bool(cfg.get_value("gameplay", "auto_buy_default", true))
	edge_pan = bool(cfg.get_value("gameplay", "edge_pan", true))
	pan_speed = clampf(float(cfg.get_value("gameplay", "pan_speed", 1.0)), 0.5, 2.0)
	master_volume = clampf(float(cfg.get_value("audio", "master_volume", 1.0)), 0.0, 1.0)
	music_volume = clampf(float(cfg.get_value("audio", "music_volume", 1.0)), 0.0, 1.0)
	sfx_volume = clampf(float(cfg.get_value("audio", "sfx_volume", 1.0)), 0.0, 1.0)
	fullscreen = bool(cfg.get_value("video", "fullscreen", true))
	var q := String(cfg.get_value("video", "quality", "balanced")).to_lower()
	quality = q if QUALITIES.has(q) else "balanced"
	online_name = String(cfg.get_value("online", "name", "Player")).strip_edges().left(20)
	if online_name == "":
		online_name = "Player"
	online_ip = String(cfg.get_value("online", "last_ip", "")).strip_edges()
	online_port = clampi(int(cfg.get_value("online", "port", 24680)), 1024, 65535)
	rejoin_address = String(cfg.get_value("online", "rejoin_address", ""))
	rejoin_token = String(cfg.get_value("online", "rejoin_token", ""))

static func save_settings(path := CONFIG_PATH) -> int:
	_ensure_loaded()
	var cfg := ConfigFile.new()
	for action: String in DEFAULT_KEYS:
		cfg.set_value("keys", action, int(_keys.get(action, DEFAULT_KEYS[action])))
	cfg.set_value("gameplay", "quick_cast_skills", quick_cast_skills)
	cfg.set_value("gameplay", "quick_cast_items", quick_cast_items)
	cfg.set_value("gameplay", "auto_buy_default", auto_buy_default)
	cfg.set_value("gameplay", "edge_pan", edge_pan)
	cfg.set_value("gameplay", "pan_speed", clampf(pan_speed, 0.5, 2.0))
	cfg.set_value("audio", "master_volume", clampf(master_volume, 0.0, 1.0))
	cfg.set_value("audio", "music_volume", clampf(music_volume, 0.0, 1.0))
	cfg.set_value("audio", "sfx_volume", clampf(sfx_volume, 0.0, 1.0))
	cfg.set_value("video", "fullscreen", fullscreen)
	cfg.set_value("video", "quality", quality if QUALITIES.has(quality) else "balanced")
	cfg.set_value("online", "name", online_name)
	cfg.set_value("online", "last_ip", online_ip)
	cfg.set_value("online", "port", online_port)
	cfg.set_value("online", "rejoin_address", rejoin_address)
	cfg.set_value("online", "rejoin_token", rejoin_token)
	return cfg.save(path)

static func reset_defaults(save := true, path := CONFIG_PATH) -> void:
	_apply_default_values()
	_loaded = true
	if save:
		save_settings(path)

static func key_for(action: String) -> int:
	_ensure_loaded()
	return int(_keys.get(action, DEFAULT_KEYS.get(action, KEY_NONE)))

## Rebind `action` to `keycode`. When `swap_conflict` is true and another action
## already holds `keycode`, swaps their keys cleanly and returns that other action's
## name (or "" if there was no conflict).
static func set_key(action: String, keycode: int, swap_conflict := true) -> String:
	_ensure_loaded()
	if not DEFAULT_KEYS.has(action) or keycode <= 0:
		return ""
	var prev := int(_keys.get(action, DEFAULT_KEYS[action]))
	var conflict := ""
	if swap_conflict and prev != keycode:
		for other: String in DEFAULT_KEYS:
			if other == action or int(_keys.get(other, DEFAULT_KEYS[other])) != keycode:
				continue
			if action in SHARED_KEYS and other in SHARED_KEYS:
				continue
			_keys[other] = prev
			if conflict == "":
				conflict = other
	_keys[action] = keycode
	return conflict

static func matches_key(action: String, keycode: int) -> bool:
	_ensure_loaded()
	if keycode <= 0:
		return false
	var bound := key_for(action)
	if keycode == bound:
		return true
	# Secondary fallback for select_other when still on its default (§ / `).
	if action == "select_other" and bound == KEY_SECTION and keycode == KEY_QUOTELEFT:
		return true
	return false

static func matches_event(action: String, ev: InputEvent) -> bool:
	if not (ev is InputEventKey):
		return false
	var k := ev as InputEventKey
	var kc := k.physical_keycode if k.physical_keycode != KEY_NONE else k.keycode
	return matches_key(action, kc)

static func label_for(action: String) -> String:
	return key_label(key_for(action))

static func action_title(action: String) -> String:
	return String(ACTION_TITLES.get(action, action.capitalize()))

static func key_label(keycode: int) -> String:
	match keycode:
		KEY_NONE: return "—"
		KEY_SPACE: return "Space"
		KEY_TAB: return "Tab"
		KEY_ESCAPE: return "Esc"
		KEY_ENTER, KEY_KP_ENTER: return "Enter"
		KEY_BACKSPACE: return "Bksp"
		KEY_SECTION: return "§"
		KEY_QUOTELEFT: return "`"
		KEY_MINUS: return "-"
		KEY_EQUAL: return "="
		KEY_BRACKETLEFT: return "["
		KEY_BRACKETRIGHT: return "]"
		KEY_BACKSLASH: return "\\"
		KEY_SEMICOLON: return ";"
		KEY_APOSTROPHE: return "'"
		KEY_COMMA: return ","
		KEY_PERIOD: return "."
		KEY_SLASH: return "/"
		KEY_UP: return "Up"
		KEY_DOWN: return "Down"
		KEY_LEFT: return "Left"
		KEY_RIGHT: return "Right"
		KEY_CAPSLOCK: return "Caps"
		KEY_SHIFT: return "Shift"
		KEY_CTRL: return "Ctrl"
		KEY_ALT: return "Alt"
		KEY_META: return "Cmd"
		KEY_DELETE: return "Del"
		KEY_INSERT: return "Ins"
		KEY_HOME: return "Home"
		KEY_END: return "End"
		KEY_PAGEUP: return "PgUp"
		KEY_PAGEDOWN: return "PgDn"
	if keycode >= KEY_A and keycode <= KEY_Z:
		return char(keycode)
	if keycode >= KEY_0 and keycode <= KEY_9:
		return char(keycode)
	if keycode >= KEY_F1 and keycode <= KEY_F12:
		return "F%d" % (keycode - KEY_F1 + 1)
	var s := OS.get_keycode_string(keycode)
	return s if s != "" else "?"

static func set_quality(q: String) -> void:
	_ensure_loaded()
	var low := q.to_lower()
	if QUALITIES.has(low):
		quality = low

static func set_pan_speed(v: float) -> void:
	_ensure_loaded()
	pan_speed = clampf(v, 0.5, 2.0)

static func set_master_volume(v: float) -> void:
	_ensure_loaded()
	master_volume = clampf(v, 0.0, 1.0)

static func set_music_volume(v: float) -> void:
	_ensure_loaded()
	music_volume = clampf(v, 0.0, 1.0)

static func set_sfx_volume(v: float) -> void:
	_ensure_loaded()
	sfx_volume = clampf(v, 0.0, 1.0)

static func get_quick_cast_skills() -> bool:
	_ensure_loaded()
	return quick_cast_skills

static func get_quick_cast_items() -> bool:
	_ensure_loaded()
	return quick_cast_items

static func get_auto_buy_default() -> bool:
	_ensure_loaded()
	return auto_buy_default

static func get_edge_pan() -> bool:
	_ensure_loaded()
	return edge_pan

static func get_pan_speed() -> float:
	_ensure_loaded()
	return pan_speed

static func get_master_volume() -> float:
	_ensure_loaded()
	return master_volume

static func get_music_volume() -> float:
	_ensure_loaded()
	return music_volume

static func get_sfx_volume() -> float:
	_ensure_loaded()
	return sfx_volume

static func get_fullscreen() -> bool:
	_ensure_loaded()
	return fullscreen

static func get_quality() -> String:
	_ensure_loaded()
	return quality
