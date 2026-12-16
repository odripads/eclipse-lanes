class_name Defs
## Shared constants: world scale, snapshot layout from SimBridge, palette, hero roster.

## Metres per sim unit (map 4800 units = 96 m).
const S := 0.02
const SIZE := 4800.0
const TICK := 1.0 / 30.0

## The hero slot this client plays: 0 offline, an online player's own seat. Every
## "is this unit me" test reads it, and `me_row` is that hero's row in a unit snapshot
## (`me * U_STRIDE`). `me_team` is its team (0 Dawn, 1 Dusk). Battle.start sets all three.
static var me := 0
static var me_row := 0
static var me_team := 0

static func set_me(seat: int) -> void:
	me = clampi(seat, 0, 9)
	me_row = me * U_STRIDE
	me_team = 0 if me < 5 else 1

# --- unit snapshot layout (SimBridge.units(), UNIT_STRIDE floats per unit) ---
const U_STRIDE := 33
const U_ID := 0
const U_TEAM := 1
const U_KIND := 2
const U_HERO := 3
const U_X := 4
const U_Y := 5
const U_FX := 6
const U_FY := 7
const U_HP := 8
const U_MHP := 9
const U_MP := 10
const U_MMP := 11
const U_LVL := 12
const U_PHASE := 13
const U_REL := 14
const U_WIND := 15
const U_BACK := 16
const U_FLAGS := 17
const U_RANGE := 18
const U_RAD := 19
const U_RESP := 20
const U_TGT := 21
const U_SHIELD := 22
const U_SPEED := 23
const U_TIER := 24
const U_LANE := 25
const U_GOLD := 26
const U_XP := 27
## Summons: owner unit index; couriers: the hero whose stash they carry; else -1.
const U_OWNER := 28
## Channel seconds left and its slot (-1 when not channelling).
const U_CHAN := 29
const U_CHSLOT := 30
## Stun (or knockback) seconds left.
const U_STUNT := 31
## Crowd-control and summon flags (the main flags word is full): CC_TAUNT, CC_HEX, CC_GRAVE,
## CC_FORTIFIED, CC_CONTROLLABLE, CC_BEAR_FORM, CC_SUMMON_BEAR, CC_SUMMON_FAMILIAR, CC_STONE_FORM.
const U_CC := 32

const K_HERO := 0
const K_MELEE := 1
const K_RANGED := 2
const K_TOWER := 3
const K_CORE := 4
## A jungle creature (U_HERO holds its SimBridge.neutral_names() index) and the river boss.
const K_NEUTRAL := 5
const K_BOSS := 6
## A hero's own courier (Kind::Courier): ferries its stash items out to it.
const K_COURIER := 7
## The jungle's side in U_TEAM.
const NEUTRAL := 2
## Jungle creatures in U_HERO order (sim::NEUTRALS), their forge model names, and the boss.
const NEUTRAL_NAMES: Array[String] = ["Mire Imp", "Ridge Lynx", "Hollow Shaman", "Stone Warden",
	"Shard Sprite", "Elder Drake"]
const NEUTRAL_MODELS: Array[String] = ["neutral_imp", "neutral_lynx", "neutral_shaman",
	"neutral_warden", "neutral_sprite", "neutral_drake"]
const BOSS_NAME := "Tharvok, the Undertide"
const BOSS_MODEL := "boss_tharvok"
## Ground items (sim::DROP_NAMES).
const DROP_EMBER := 0
const DROP_PEARL := 1
const DROP_NAMES: Array[String] = ["Tide Ember", "Deep Pearl"]
## A planted Watchlight (ward): enemies see it only up close (F_HIDDEN otherwise).
const K_WARD := 8

const F_INVULN := 1
const F_STUN := 2
const F_SHIELD := 4
const F_HASTE := 8
const F_SLOW := 16
const F_DENY := 32
const F_ALIVE := 64
const F_ROOT := 128
const F_SILENCE := 256
const F_CHANNEL := 512
## Invisible (to its enemies).
const F_INVIS := 1024
## Invisible to the player's team: do not draw it at all.
const F_HIDDEN := 2048
const F_SUMMON := 4096
const F_RAGE := 8192
const F_SPIN := 16384
const F_MARK := 32768
const F_DOT := 65536
const F_ARMOR := 131072
const F_VENOM := 262144
const F_FRENZY := 524288
const F_KNOCK := 1048576
## In the air, out of reach (no hero spell lifts a hero now; the sim keeps the state).
const F_ALOFT := 2097152
## Inside Vitrael's Refraction: takes more damage.
const F_FRAIL := 4194304
## Attacks cleave (an item's cleave).
const F_CLEAVE := 8388608

# --- crowd-control flags (U_CC) ---
## Taunted: Berserker's Call or a Duel forces it to attack the taunter.
const CC_TAUNT := 1
## Hexed: a harmless critter, no attacks, spells or items.
const CC_HEX := 2
## Under Hallowed Grave: cannot die.
const CC_GRAVE := 4
const CC_FORTIFIED := 8
## A controllable summon (Spirit Bear, Familiar, Treant): the player may order it.
const CC_CONTROLLABLE := 16
## Bramgar in True Form: bigger, bear-tinted, melee.
const CC_BEAR_FORM := 32
## This summon is a Spirit Bear / a Familiar.
const CC_SUMMON_BEAR := 64
const CC_SUMMON_FAMILIAR := 128
## A Familiar in Stone Form: invulnerable, regenerating, grounded.
const CC_STONE_FORM := 256
## Aura buffs/debuffs and aura carrier flags (bridge.rs::cc_flags).
const CC_AURA_VLAD_BUFF := 512
const CC_AURA_CUIRASS_BUFF := 1024
const CC_AURA_CUIRASS_DEBUFF := 2048
const CC_AURA_CLOAK_BUFF := 4096
const CC_CARRY_VLAD := 8192
const CC_CARRY_CUIRASS := 16384
const CC_CARRY_CLOAK := 32768
const CC_BLINK_LOCK := 65536
const C_FORTIFY := 51

# --- projectiles (PROJ_STRIDE) ---
const P_STRIDE := 10
# --- effects (FX_STRIDE): kind, team, fx, fy, tx, ty, radius, life, duration, hero, slot, src, origin visible
const E_STRIDE := 13
# --- cues (CUE_STRIDE): type, time, x, y, a, b, id(a), news
#     Only cues the player's team saw happen arrive (fog of war). news = 1 marks an
#     enemy hero's death in the fog: announce it, but show and play nothing at x, y.
const C_STRIDE := 8
const C_NEWS := 7
enum Cue { ATTACK_START, ATTACK_RELEASE, ATTACK_HIT, CAST, DEATH, BOUNTY, DENY, LEVEL_UP,
	FIRST_BLOOD, MULTI_KILL, STREAK, TOWER_FALL, TOWER_UNDER_ATTACK, VICTORY, LEARN, RESPAWN,
	SPELL_IMPACT, CAST_START, STREAK_BROKEN, ITEM_USE, SHRINE_RISE, SHRINE_CLAIM,
	# a blow that missed, uphill or dodged (a = src, b = tgt)
	MISS,
	# the jungle: a creature's skill (a = src, b = 0 slam, 1 mend, 2 shockwave, 3 bash),
	# Tharvok slain (a = killer, b = team), a ground item taken (a = hero, b = item), the
	# Tide Ember saving its holder (a = hero, b = killer), the rise, an unused Ember
	# fading, a Deep Pearl drunk and a Pearl broken by a blow (a = hero)
	NEUTRAL_SKILL = 30, BOSS_SLAIN, PICKUP, EMBER_SAVE, EMBER_REVIVE, EMBER_FADE, PEARL_USE,
	PEARL_BREAK,
	# item passives and the courier: a critical strike and a bash (a = src, b = tgt), a
	# delivery (a = hero); and a Watchlight planted (a = src)
	CRIT = 40, BASH, DELIVERED, PLANT,
	# the Lodestar Scroll (a = hero, x/y = the landing): a teleport begun, landed, broken
	TELEPORT_START, TELEPORT, TELEPORT_CANCEL,
	# a ping by the player's team (a = hero, b = kind: 0 fight, 1 push, 2 defend, 3 gather)
	PING, TARGET_LOST, BLOOD_MOON,
	# a radial chat-wheel directive (a = hero, b = ChatCall index 0..11), and Fortify (a = team)
	CHAT_WHEEL, FORTIFY = 51 }
# --- travelling spells (MISSILE_STRIDE): x, y, to x, to y, team, kind, hero, slot, speed, src
const M_STRIDE := 10
# --- lasting areas (ZONE_STRIDE): x, y, to x, to y, radius, team, kind, left, src, follow,
#     channelled, hero
const Z_STRIDE := 12
# --- damage over time (DOT_STRIDE): target, kind, left, src
const D_STRIDE := 4

## Fx kinds (contract.rs): one-shot looks, and the looks of zones / missiles / dots.
enum FxKind { STREAK, Q, W, E, R, HEAL, DEATH, STUN, ROOT, SILENCE, FIRE, BLOOM, SUMMON,
	CONE, SMOKE, MARK, TELEGRAPH, POISON, QUAKE, SOUL, FROST, DASH, BLADES, ARROWS }

# --- status colours (the 2D client's hud.rs) ---
const STUN_C := Color8(255, 222, 96)
const ROOT_C := Color8(122, 204, 92)
const SILENCE_C := Color8(194, 126, 255)
const SLOW_C := Color8(150, 186, 255)
const POISON_C := Color8(150, 232, 96)
const FIRE_C := Color8(255, 132, 48)
const EMBER_C := Color8(255, 214, 120)
const BLOOD_C := Color8(236, 58, 58)
const STONE_C := Color8(178, 142, 104)
const FROST_C := Color8(176, 228, 255)
const SOUL_C := Color8(112, 236, 204)
const SMOKE_C := Color8(96, 84, 120)
const GLASS_C := Color8(255, 168, 210)

# --- palette (matches the 2D client's ui.rs) ---
const GOLD := Color8(235, 195, 124)
const GOLD_DEEP := Color8(176, 132, 62)
const INK := Color8(10, 20, 29, 247)
const SLATE := Color8(22, 33, 44)
const SLATE_HI := Color8(36, 52, 66)
const LIGHT := Color8(248, 242, 218)
const SOFT := Color8(162, 188, 195)
## Dawn, Dusk, and the jungle's neutral creatures (warm ochre).
const TEAM: Array[Color] = [Color8(76, 231, 196), Color8(255, 101, 99), Color8(222, 172, 92)]
const TEAM_DEEP: Array[Color] = [Color8(28, 150, 140), Color8(190, 50, 56), Color8(140, 98, 40)]
const TEAM_NAME: Array[String] = ["Dawn", "Dusk", "Jungle"]
## A ping's colour by its call (Cue.PING's b: fight, push, defend, gather; the 2D
## client's hud::ping_colour), and what a bot's ping says it calls for.
const PING_C: Array[Color] = [Color8(255, 118, 84), Color8(235, 195, 124), Color8(120, 196, 255),
	Color8(170, 236, 220)]
const PING_SAY: Array[String] = ["calls a fight", "calls a push", "calls a defence", "calls the team"]
const PING_LABEL: Array[String] = ["Attack", "Push", "Defend", "Gather"]
## Radial chat-wheel directives (`Y` 0..5, `U` 6..11, in sim::ChatCall order).
const CHAT_LABEL: Array[String] = ["Push!", "Attack!", "Take Tharvok!", "Get Back!", "Defend!", "Group Up!",
	"Split Up & Farm!", "Help Me!", "Good Job!", "Missing!", "On My Way!", "Need Wards!"]
const CHAT_SHORT: Array[String] = ["Push", "Attack", "Tharvok", "Get Back", "Defend", "Group Up",
	"Split Farm", "Help Me", "Good Job", "Missing", "On My Way", "Need Wards"]
const CHAT_C: Array[Color] = [Color8(235, 195, 124), Color8(255, 118, 84), Color8(96, 196, 200),
	Color8(244, 152, 94), Color8(120, 196, 255), Color8(170, 236, 220), Color8(170, 220, 130),
	Color8(255, 118, 84), Color8(235, 195, 124), Color8(244, 152, 94), Color8(120, 196, 255),
	Color8(170, 236, 220)]
const CHAT_ACK: Array[String] = ["Pushing!", "Attacking!", "On Tharvok!", "Falling back!", "Defending!", "On my way!",
	"Farming!", "Helping!", "Good Job!", "Careful!", "On my way!", "Warding!"]
## Taunted (Berserker's Call, Duel), hexed and under Hallowed Grave.
const TAUNT_C := Color8(255, 84, 52)
const HEX_C := Color8(150, 222, 110)
const GRAVE_C := Color8(250, 226, 120)
## Tharvok's river teal, the Tide Ember's flame and the Deep Pearl's sheen.
const BOSS_C := Color8(96, 196, 200)
const TIDE_C := Color8(255, 176, 92)
const PEARL_C := Color8(200, 230, 255)
const HP_GREEN := Color8(66, 200, 92)
const MANA_BLUE := Color8(70, 128, 230)

# --- roster (docs/heroes.md); every kit is in the sim and every hero is playable ---
const HEROES: Array[String] = ["Windra", "Svardan", "Rylith", "Tor", "Mortessa",
	"Embra", "Sylvarch", "Mogrul", "Malvessa", "Kardun", "Shendra", "Tresdar", "Vitrael", "Dazelle",
	"Bramgar", "Vespera"]
## Stable asset keys (contract::HERO_SLUGS): models, portraits, icon sheets, splashes and
## voices are filed under these, never under the display names above.
const HERO_SLUGS: Array[String] = ["veyra", "mordren", "aethra", "grothak", "sable", "pyra",
	"thorne", "grimjaw", "morwen", "brannoc", "kessa", "haldor", "yselle", "wenna", "bramgar", "vespera"]
const TITLES: Array[String] = ["the Gale Ranger", "the Stormblade Knight", "the Frostheart Maiden",
	"the Living Avalanche", "the Shadowstrike Assassin", "the Ashen Pyromancer",
	"the Verdant Prophet", "the Crimson Berserker", "the Hexbound Witch", "the Siege Marksman",
	"the Vengeful Shrike", "the Dueling Commander", "the Prism Disruptor", "the Grave Priestess",
	"the Wildheart Druid", "the Gargoyle Binder"]
const ROLES: Array[String] = ["Ranged · Carry", "Melee · Initiator", "Ranged · Support",
	"Melee · Initiator", "Melee · Assassin", "Ranged · Nuker", "Ranged · Support",
	"Melee · Initiator", "Ranged · Disabler", "Ranged · Artillery", "Melee · Ganker",
	"Melee · Carry", "Ranged · Controller", "Ranged · Support",
	"Ranged · Micro Carry", "Ranged · Micro Nuker"]

## The asset key for hero `h` (HERO_SLUGS), clamped into the roster.
static func slug(h: int) -> String:
	return HERO_SLUGS[clampi(h, 0, HERO_SLUGS.size() - 1)]

const ACCENT: Array[Color] = [Color8(150, 214, 120), Color8(235, 195, 124), Color8(150, 170, 255),
	Color8(214, 160, 92), Color8(190, 130, 230), Color8(255, 140, 70), Color8(170, 220, 110),
	Color8(230, 90, 70), Color8(140, 230, 150), Color8(240, 190, 90), Color8(100, 220, 230),
	Color8(196, 208, 224), Color8(255, 136, 186), Color8(120, 196, 255),
	Color8(160, 196, 96), Color8(96, 200, 196)]

## Spell colour per hero and slot (VFX and HUD icons).
const SPELL_COLORS := [
	[Color8(180, 255, 150), Color8(150, 255, 210), Color8(200, 255, 170), Color8(255, 230, 140)],
	[Color8(255, 210, 130), Color8(130, 200, 255), Color8(255, 170, 90), Color8(255, 150, 70)],
	[Color8(140, 220, 255), Color8(150, 255, 160), Color8(200, 160, 255), Color8(255, 170, 90)],
	[Color8(200, 160, 110), Color8(255, 190, 90), Color8(214, 176, 120), Color8(230, 150, 80)],
	[Color8(194, 126, 255), Color8(160, 140, 210), Color8(150, 232, 96), Color8(236, 58, 58)],
	[Color8(255, 132, 48), Color8(255, 170, 60), Color8(255, 214, 120), Color8(255, 96, 40)],
	[Color8(122, 204, 92), Color8(150, 255, 160), Color8(190, 220, 110), Color8(140, 230, 100)],
	[Color8(255, 205, 170), Color8(236, 58, 58), Color8(255, 170, 90), Color8(255, 80, 60)],
	[Color8(112, 236, 204), Color8(194, 126, 255), Color8(176, 228, 255), Color8(140, 255, 200)],
	[Color8(255, 200, 110), Color8(255, 170, 60), Color8(255, 150, 80), Color8(255, 120, 60)],
	[Color8(255, 204, 96), Color8(240, 150, 90), Color8(170, 230, 255), Color8(110, 222, 240)],
	[Color8(255, 176, 96), Color8(210, 220, 235), Color8(255, 150, 70), Color8(255, 120, 60)],
	[Color8(255, 150, 200), Color8(210, 235, 255), Color8(230, 170, 255), Color8(255, 190, 220)],
	[Color8(255, 214, 130), Color8(150, 210, 255), Color8(255, 236, 180), Color8(255, 220, 140)],
	[Color8(176, 214, 110), Color8(150, 255, 170), Color8(230, 180, 90), Color8(196, 150, 90)],
	[Color8(150, 230, 236), Color8(120, 220, 210), Color8(170, 190, 200), Color8(110, 200, 190)],
]

## Icon glyph per hero and slot (Ui.spell_icon).
const SPELL_GLYPHS := [
	["arrow", "wind", "chain", "rain"],
	["crescent", "shield", "stun", "fist"],
	["lance", "heal", "frost", "meteor"],
	["boulder", "shield", "quake", "meteor"],
	["blink", "lance", "drop", "eye"],
	["orb", "flame", "ring", "ring"],
	["vine", "heal", "tree", "thorns"],
	["whirl", "flame", "fist", "skull"],
	["skull", "eye", "thorns", "wraiths"],
	["cone", "orb", "rain", "meteor"],
	["stun", "feather", "silence", "blink"],
	["crescent", "haste", "crescent", "chain"],
	["lance", "wall", "prism", "ring"],
	["cone", "shield", "skull", "bell"],
	["fist", "chain", "quake", "haste"],
	["frost", "orb", "shield", "wraiths"],
]

static func w(x: float, y: float, h: float = 0.0) -> Vector3:
	return Vector3(x * S, h, y * S)

static func sim_of(p: Vector3) -> Vector2:
	return Vector2(p.x / S, p.z / S)

static func clock(t: float) -> String:
	var s := int(t)
	return "%02d:%02d" % [s / 60, s % 60]
