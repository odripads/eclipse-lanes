class_name Defs
## Shared constants: world scale, snapshot layout from SimBridge, palette, hero roster.

## Metres per sim unit (map 4800 units = 96 m).
const S := 0.02
const SIZE := 4800.0
const TICK := 1.0 / 30.0

# --- unit snapshot layout (SimBridge.units(), UNIT_STRIDE floats per unit) ---
const U_STRIDE := 28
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

const K_HERO := 0
const K_MELEE := 1
const K_RANGED := 2
const K_TOWER := 3
const K_CORE := 4

const F_INVULN := 1
const F_STUN := 2
const F_SHIELD := 4
const F_HASTE := 8
const F_SLOW := 16
const F_DENY := 32
const F_ALIVE := 64

# --- projectiles (PROJ_STRIDE) ---
const P_STRIDE := 10
# --- effects (FX_STRIDE): kind, team, fx, fy, tx, ty, radius, life, duration, hero, slot, src
const E_STRIDE := 12
# --- cues (CUE_STRIDE): type, time, x, y, a, b, id(a), 0
const C_STRIDE := 8
enum Cue { ATTACK_START, ATTACK_RELEASE, ATTACK_HIT, CAST, DEATH, BOUNTY, DENY, LEVEL_UP,
	FIRST_BLOOD, MULTI_KILL, STREAK, TOWER_FALL, TOWER_UNDER_ATTACK, VICTORY, LEARN, RESPAWN }

# --- palette (matches the 2D client's ui.rs) ---
const GOLD := Color8(235, 195, 124)
const GOLD_DEEP := Color8(176, 132, 62)
const INK := Color8(10, 20, 29, 247)
const SLATE := Color8(22, 33, 44)
const SLATE_HI := Color8(36, 52, 66)
const LIGHT := Color8(248, 242, 218)
const SOFT := Color8(162, 188, 195)
const TEAM: Array[Color] = [Color8(76, 231, 196), Color8(255, 101, 99)]
const TEAM_DEEP: Array[Color] = [Color8(28, 150, 140), Color8(190, 50, 56)]
const TEAM_NAME: Array[String] = ["Dawn", "Dusk"]
const HP_GREEN := Color8(66, 200, 92)
const MANA_BLUE := Color8(70, 128, 230)

# --- roster (docs/heroes.md). Kits for 0-2 exist in the sim; the rest are previewed. ---
const HEROES: Array[String] = ["Veyra", "Mordren", "Aethra", "Grothak", "Sable",
	"Pyra", "Thorne", "Grimjaw", "Morwen", "Brannoc"]
const TITLES: Array[String] = ["the Gale Marksman", "the Iron Vanguard", "the Star Arcanist",
	"the Living Mountain", "the Veiled Blade", "the Ember Witch", "the Grove Warden",
	"the Red Berserker", "the Grave Hexer", "the Thunder Engineer"]
const ROLES: Array[String] = ["Ranged · Carry", "Melee · Tank", "Ranged · Caster",
	"Melee · Initiator", "Melee · Assassin", "Ranged · Nuker", "Ranged · Support",
	"Melee · Carry", "Ranged · Disabler", "Ranged · Artillery"]
const ACCENT: Array[Color] = [Color8(150, 214, 120), Color8(235, 195, 124), Color8(150, 170, 255),
	Color8(214, 160, 92), Color8(190, 130, 230), Color8(255, 140, 70), Color8(170, 220, 110),
	Color8(230, 90, 70), Color8(140, 230, 150), Color8(240, 190, 90)]

## Ability targeting shapes for indicators (mirrors Game::cast_by in src/sim.rs).
## shape: "line" (length, width), "point" (reach, radius), "self" (radius), "dash" (reach, radius)
const SPELL_SHAPES := [
	[{"shape": "line", "reach": 900.0, "radius": 60.0}, {"shape": "self", "radius": 70.0},
		{"shape": "dash", "reach": [300.0, 350.0, 400.0, 450.0], "radius": 40.0},
		{"shape": "point", "reach": 1000.0, "radius": 300.0}],
	[{"shape": "self", "radius": 270.0}, {"shape": "self", "radius": 70.0},
		{"shape": "dash", "reach": [450.0, 450.0, 450.0, 450.0], "radius": 170.0},
		{"shape": "self", "radius": 380.0}],
	[{"shape": "point", "reach": 800.0, "radius": 150.0}, {"shape": "self", "radius": 500.0},
		{"shape": "dash", "reach": [400.0, 450.0, 500.0, 550.0], "radius": 40.0},
		{"shape": "point", "reach": 900.0, "radius": 320.0}],
]

## Spell colour per hero and slot (VFX and HUD icons).
const SPELL_COLORS := [
	[Color8(180, 255, 150), Color8(150, 255, 210), Color8(200, 255, 170), Color8(255, 230, 140)],
	[Color8(255, 210, 130), Color8(130, 200, 255), Color8(255, 170, 90), Color8(255, 150, 70)],
	[Color8(140, 220, 255), Color8(150, 255, 160), Color8(200, 160, 255), Color8(255, 170, 90)],
]

static func w(x: float, y: float, h: float = 0.0) -> Vector3:
	return Vector3(x * S, h, y * S)

static func sim_of(p: Vector3) -> Vector2:
	return Vector2(p.x / S, p.z / S)

static func clock(t: float) -> String:
	var s := int(t)
	return "%02d:%02d" % [s / 60, s % 60]
