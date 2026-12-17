class_name Models
## Model registry: which mesh, scale, clips and attack-release times each unit uses.
##
## Forge contract (tools/forge/README.md, godot/README.md): when `assets/models/<name>.glb`
## exists (build.sh copies it to res://assets/game/models/) it replaces the placeholder:
## metres, +Y up, facing +Z, feet at the origin; clips idle / run / attack / cast / death
## (towers idle / attack / destroyed); materials `body` and `team` (team is authored grey and
## multiplied by the team colour here); a sidecar `<name>.json` lists the clips with their
## `release` seconds. So a forge model swaps in by dropping its two files in place.
const FORGE_DIR := "res://assets/game/models/"
## Team tints for forge `team` materials (the forge README and render.gd use these).
const FORGE_TEAM: Array[Color] = [Color(0.12, 0.72, 0.68), Color(0.85, 0.16, 0.14), Color(0.78, 0.52, 0.2)]
## Towers and cores: stone multiplier on the painted body (Dawn warm sandstone, Dusk dark
## violet stone) and the crystals' tint (team hue, deeper; Dusk's leans crimson-violet).
const STRUCTURE_STONE: Array[Color] = [Color(1.22, 1.04, 0.8), Color(0.78, 0.7, 0.92)]
const STRUCTURE_CRYSTAL: Array[Color] = [Color(0.1, 0.6, 0.56), Color(0.74, 0.14, 0.26)]

## Jungle creatures and the river boss until the forge delivers their own models
## (`assets/models/neutral_*.glb`, `boss_tharvok.glb`): a Dusk creep's body (the hunched
## ghoul or the bone archer, never Dawn's soldiers), scaled and reshaped ("shape": squat
## beasts, tall sprites, broad wardens), its paint washed in the creature's colour
## ("tint", lifted by "glow" so the dark paint still shows it) and its team parts in
## "team" (ochre for the jungle, deep teal for the boss).
const WILD_LOOKS := {
	"neutral_imp": {"base": "creep_dusk_melee", "scale": 0.72, "shape": Vector3(1.1, 0.85, 1.1), "glow": 0.12,
		"tint": Color(0.95, 1.1, 0.6), "team": Color(0.62, 0.44, 0.2)},
	"neutral_lynx": {"base": "creep_dusk_melee", "scale": 0.95, "shape": Vector3(1.15, 0.8, 1.25), "glow": 0.15,
		"tint": Color(1.4, 0.95, 0.5), "team": Color(0.85, 0.55, 0.2)},
	"neutral_shaman": {"base": "creep_dusk_ranged", "scale": 0.92, "shape": Vector3(0.95, 1.05, 0.95), "glow": 0.18,
		"tint": Color(0.85, 1.3, 0.7), "team": Color(0.55, 0.62, 0.22)},
	"neutral_warden": {"base": "creep_dusk_melee", "scale": 1.5, "shape": Vector3(1.3, 1.0, 1.3), "glow": 0.12,
		"tint": Color(1.55, 1.4, 1.15), "team": Color(0.55, 0.5, 0.42)},
	"neutral_sprite": {"base": "creep_dusk_ranged", "scale": 0.8, "shape": Vector3(0.8, 1.15, 0.8), "glow": 0.3,
		"tint": Color(1.15, 0.8, 1.6), "team": Color(0.6, 0.4, 0.9)},
	"neutral_drake": {"base": "creep_dusk_ranged", "scale": 1.55, "shape": Vector3(1.2, 0.9, 1.35), "glow": 0.25,
		"tint": Color(1.5, 0.75, 0.45), "team": Color(0.85, 0.32, 0.12)},
	"boss_tharvok": {"base": "creep_dusk_melee", "scale": 3.2, "shape": Vector3(1.25, 1.0, 1.25), "glow": 0.2,
		"tint": Color(0.75, 1.3, 1.35), "team": Color(0.08, 0.42, 0.46)},
}
const P := "res://assets/models/placeholder/"
const HEX := "res://assets/models/placeholder/hex/"

# KayKit placeholders (CC0): name -> spec. Clip names are the KayKit ones.
# "show": only these weapon/prop meshes stay visible (body meshes always do).
# "team": meshes whose material is tinted with the team colour.
const PLACEHOLDERS := {
	"hero0": {"file": "rogue_hooded.glb", "scale": 1.18, "props": ["2H_Crossbow"], "team": ["Rogue_Cape"],
		"attack": "2H_Ranged_Shoot", "attack_release": 0.38, "cast": "Spellcast_Shoot", "cast_release": 0.36,
		"tint": Color(0.85, 1.0, 0.8)},
	"hero1": {"file": "knight.glb", "scale": 1.2, "props": ["1H_Sword", "Round_Shield", "Knight_Helmet"], "team": ["Knight_Cape"],
		"attack": "1H_Melee_Attack_Chop", "attack_release": 0.48, "cast": "1H_Melee_Attack_Slice_Diagonal", "cast_release": 0.42},
	"hero2": {"file": "mage.glb", "scale": 1.12, "props": ["2H_Staff", "Mage_Hat"], "team": ["Mage_Cape"],
		"attack": "Spellcast_Shoot", "attack_release": 0.36, "cast": "Spellcast_Raise", "cast_release": 0.7,
		"tint": Color(0.85, 0.85, 1.1)},
	"hero3": {"file": "barbarian.glb", "scale": 1.42, "props": [], "team": ["Barbarian_Cape"],
		"attack": "Unarmed_Melee_Attack_Punch_A", "attack_release": 0.55, "cast": "Spellcast_Raise", "cast_release": 0.7,
		"tint": Color(0.75, 0.75, 0.72)},
	"hero4": {"file": "rogue.glb", "scale": 1.12, "props": ["Knife", "Knife_Offhand"], "team": ["Rogue_Cape"],
		"attack": "Dualwield_Melee_Attack_Chop", "attack_release": 0.42, "cast": "Spellcast_Shoot", "cast_release": 0.36,
		"tint": Color(0.9, 0.75, 1.0)},
	"hero5": {"file": "mage.glb", "scale": 1.1, "props": ["1H_Wand", "Mage_Hat"], "team": ["Mage_Cape"],
		"attack": "Spellcast_Shoot", "attack_release": 0.36, "cast": "Spellcast_Raise", "cast_release": 0.7,
		"tint": Color(1.15, 0.7, 0.55)},
	"hero6": {"file": "mage.glb", "scale": 1.14, "props": ["2H_Staff"], "team": ["Mage_Cape"],
		"attack": "Spellcast_Shoot", "attack_release": 0.36, "cast": "Spellcast_Raise", "cast_release": 0.7,
		"tint": Color(0.75, 1.05, 0.65)},
	"hero7": {"file": "barbarian.glb", "scale": 1.25, "props": ["1H_Axe", "1H_Axe_Offhand", "Barbarian_Hat"], "team": ["Barbarian_Cape"],
		"attack": "Dualwield_Melee_Attack_Chop", "attack_release": 0.42, "cast": "Spellcast_Raise", "cast_release": 0.7,
		"tint": Color(0.85, 1.0, 0.85)},
	"hero8": {"file": "skeleton_mage.glb", "scale": 1.2, "props": ["Skeleton_Mage_Hat"], "team": [],
		"attack": "Spellcast_Shoot", "attack_release": 0.36, "cast": "Spellcast_Raise", "cast_release": 0.7,
		"tint": Color(0.8, 1.0, 0.85)},
	"hero9": {"file": "rogue.glb", "scale": Vector3(1.25, 0.98, 1.25), "props": ["2H_Crossbow"], "team": ["Rogue_Cape"],
		"attack": "2H_Ranged_Shoot", "attack_release": 0.38, "cast": "Spellcast_Shoot", "cast_release": 0.36,
		"tint": Color(1.1, 0.95, 0.75)},
	# Bramgar, the Wildheart Druid, and Vespera, the Gargoyle Binder: placeholders until the
	# forge delivers hero14.glb / hero15.glb (which then replace these automatically)
	"hero14": {"file": "barbarian.glb", "scale": 1.3, "props": ["Barbarian_Hat"], "team": ["Barbarian_Cape"],
		"attack": "Spellcast_Shoot", "attack_release": 0.36, "cast": "Spellcast_Raise", "cast_release": 0.7,
		"tint": Color(0.82, 0.98, 0.62)},
	"hero15": {"file": "skeleton_mage.glb", "scale": 1.16, "props": ["Skeleton_Mage_Hat"], "team": [],
		"attack": "Spellcast_Shoot", "attack_release": 0.36, "cast": "Spellcast_Raise", "cast_release": 0.7,
		"tint": Color(0.55, 0.86, 0.92)},
	"creep_dawn_melee": {"file": "knight.glb", "scale": 0.86, "props": ["1H_Sword", "Badge_Shield", "Knight_Helmet"], "team": ["Knight_Cape"],
		"attack": "1H_Melee_Attack_Chop", "attack_release": 0.48, "tint": Color(1.05, 1.05, 1.0)},
	"creep_dawn_ranged": {"file": "rogue.glb", "scale": 0.84, "props": ["1H_Crossbow"], "team": ["Rogue_Cape"],
		"attack": "1H_Ranged_Shoot", "attack_release": 0.36},
	"creep_dusk_melee": {"file": "skeleton_warrior.glb", "scale": 0.92, "props": ["Skeleton_Warrior_Helmet"], "team": ["Skeleton_Warrior_Cloak"],
		"attack": "1H_Melee_Attack_Chop", "attack_release": 0.48, "death": "Death_C_Skeletons"},
	"creep_dusk_ranged": {"file": "skeleton_mage.glb", "scale": 0.9, "props": ["Skeleton_Mage_Hat"], "team": [],
		"attack": "Spellcast_Shoot", "attack_release": 0.36, "death": "Death_C_Skeletons"},
	"tower_dawn": {"file": "hex/building_tower_A_green.gltf", "scale": 3.1, "structure": true},
	"tower_dusk": {"file": "hex/building_tower_A_red.gltf", "scale": 3.1, "structure": true},
	"core_dawn": {"file": "hex/building_castle_green.gltf", "scale": 2.5, "structure": true},
	"core_dusk": {"file": "hex/building_castle_red.gltf", "scale": 2.5, "structure": true},
	"rubble": {"file": "hex/building_destroyed.gltf", "scale": 2.6, "structure": true},
	# Sylvarch's Nature's Call: forge auto-loads the rigged model; sticks are only a missing-file fallback.
	"summon_treant": {"file": "summon_treant.glb", "procedural": "treant", "scale": 1.0},
	# Bramgar's Spirit Bear: a hulking, broad-shouldered brute in bark-brown, well over a
	# treant's height, fighting with its paws
	"summon_bear": {"file": "barbarian.glb", "scale": Vector3(1.85, 1.5, 2.0), "props": [], "team": ["Barbarian_Cape"],
		"attack": "Unarmed_Melee_Attack_Punch_A", "attack_release": 0.55, "cast": "Unarmed_Melee_Attack_Punch_A",
		"cast_release": 0.55, "tint": Color(0.62, 0.47, 0.3)},
	# Vespera's Familiars: small dark stone gargoyles built in code (`_familiar`), always aloft
	"summon_familiar": {"file": "", "procedural": "familiar", "scale": 1.0},
	# the Watchlight: built in code (`_ward`), a lantern of the team's colour on a staff
	"ward_dawn": {"file": "", "procedural": "ward", "scale": 1.0},
	"ward_dusk": {"file": "", "procedural": "ward", "scale": 1.0},
	# the couriers (one per hero): a floating lantern wisp with a satchel (no forge model
	# yet), kept small so five waiting side by side at a fountain don't crowd the base
	"courier_dawn": {"file": "", "procedural": "courier", "scale": 0.56, "team": ["CourierRing"]},
	"courier_dusk": {"file": "", "procedural": "courier", "scale": 0.56, "team": ["CourierRing"]},
}

const DEFAULT_CLIPS := {"idle": "Idle", "run": "Running_A", "death": "Death_A", "victory": "Cheer"}

## Characters are drawn 25% larger than their placeholder scale so they read at RTS
## camera distance (classic RTS heroes are much bigger than their collision circle).
const CHARACTER_SCALE := 1.25
## Forge characters are authored at true size and slimmer than the chunky placeholders, so
## they get a bigger boost to read at RTS camera distance, capped so the tall ones (Tor
## 2.6 m) don't tower over the lane: total scale min(boost, cap / height). Windra (1.76 m)
## stands 3.3 m, a forge creep (1.4 m) 2.2 m: heroes clearly outsize creeps at the
## default camera distance (33 m).
const FORGE_HERO_BOOST := 1.85
const FORGE_HERO_CAP := 3.9
## A hero's other body (`hero14_form`, True Form) towers over the rest of the roster.
const FORGE_FORM_CAP := 4.7
const FORGE_CREEP_BOOST := 1.6
const FORGE_CREEP_CAP := 2.3
## Jungle creatures keep their authored sizes to each other under a looser cap: an imp
## (1 m) stands 1.6 m, an Elder Drake (1.78 m) 2.85 m, above the lane creeps but under
## the heroes. The boss is never capped: Tharvok's 4.6 m model stands 7.4 m, about twice
## a hero, as a river boss should.
const FORGE_NEUTRAL_CAP := 2.85
const FORGE_BOSS_BOOST := 1.6
## Summons that are characters of their own: the Spirit Bear (1.35 m at the hump) stands
## about 2.5 m: long and heavy, its back at a hero's chest; a Familiar's body is smaller but its wings span wide.
const FORGE_SUMMON_SCALE := {"summon_bear": 1.75, "summon_familiar": 1.6}
## Tharvok's own clips for the unit view's states: he bites on his attacks, the
## shockwave and slam (his bash) play on their NEUTRAL_SKILL cues, he roars when he
## rises and when he gives up a chase, and he wades about his pit in his idle (he has no
## run).
const BOSS_CLIPS := {"run": "idle", "attack": "bite", "cast": "shockwave", "shockwave": "shockwave",
	"slam": "slam", "roar": "roar", "victory": "roar"}

static var _cache := {}

## Registry name for a unit snapshot row.
static func name_for(kind: int, hero: int, team: int) -> String:
	var side := "dawn" if team == 0 else "dusk"
	match kind:
		Defs.K_NEUTRAL: return Defs.NEUTRAL_MODELS[clampi(hero, 0, Defs.NEUTRAL_MODELS.size() - 1)]
		Defs.K_BOSS: return Defs.BOSS_MODEL
		Defs.K_HERO: return "hero%d" % hero
		Defs.K_MELEE: return "creep_%s_melee" % side
		Defs.K_RANGED: return "creep_%s_ranged" % side
		Defs.K_TOWER: return "tower_%s" % side
		Defs.K_WARD: return "ward_%s" % side
		Defs.K_COURIER: return "courier_%s" % side
		_: return "core_%s" % side

## Registry name for a summoned unit, by its owner's hero id.
static func summon_name(owner_hero: int) -> String:
	if owner_hero == 6:
		return "summon_treant"
	if owner_hero == 14:
		return "summon_bear"
	if owner_hero == 15:
		return "summon_familiar"
	return "creep_dawn_melee"

## Registry name for a summon by what it is: `what` is its U_CC word (Defs.CC_SUMMON_BEAR,
## CC_SUMMON_FAMILIAR) or SimBridge.unit_info's "summon_kind" ("bear", "familiar",
## "treant"); anything else falls back on the owner's creature (`summon_name`).
static func summon_name_for(what: Variant, owner_hero := -1) -> String:
	if what is String or what is StringName:
		match String(what):
			"bear": return "summon_bear"
			"familiar": return "summon_familiar"
			"treant": return "summon_treant"
	elif what is int or what is float:
		var cc := int(what)
		if cc & Defs.CC_SUMMON_BEAR != 0:
			return "summon_bear"
		if cc & Defs.CC_SUMMON_FAMILIAR != 0:
			return "summon_familiar"
	return summon_name(owner_hero)

## Tints of Bramgar's True Form (a mossy bear-brown) and a Familiar's Stone Form.
const BEAR_FORM_TINT := Color(0.78, 0.6, 0.38)
const STONE_FORM_TINT := Color(0.62, 0.62, 0.6)

## Resolved spec: {scene, scale: Vector3, clips: {idle, run, attack, cast, death, victory},
## release: {attack, cast} (seconds into the clip), props, team, tint, structure, forge}.
static func spec(name: String) -> Dictionary:
	if _cache.has(name):
		return _cache[name]
	var s := {}
	var forge := FORGE_DIR + name + ".glb"
	if not ResourceLoader.exists(forge) and WILD_LOOKS.has(name):
		# borrow a lane creep's body until the forge model lands
		var look: Dictionary = WILD_LOOKS[name]
		s = spec(look["base"]).duplicate(true)
		var shape: Vector3 = look.get("shape", Vector3.ONE)
		s["scale"] = (s["scale"] as Vector3) * float(look["scale"]) * shape
		s["tint"] = look["tint"]
		s["wild_team"] = look["team"]
		s["wild_glow"] = float(look.get("glow", 0.0))
		if s.has("height"):
			s["height"] = float(s["height"]) * float(look["scale"]) * shape.y
		_cache[name] = s
		return s
	if ResourceLoader.exists(forge):
		var side := sidecar(name)
		var clip_release := {}
		var clip_names := {}
		for c in side.get("clips", []):
			clip_names[c.get("name", "")] = true
			if c.get("release") != null:
				clip_release[c["name"]] = float(c["release"])
		var structure := name.begins_with("tower") or name.begins_with("core")
		var boss := name.begins_with("boss_")
		var wild := name.begins_with("neutral_")
		var k := 1.0
		if not structure:
			var h := maxf(float(side.get("height", 2.0)), 0.5)
			var hero := name.begins_with("hero")
			if boss:
				k = FORGE_BOSS_BOOST
			elif FORGE_SUMMON_SCALE.has(name):
				k = FORGE_SUMMON_SCALE[name]
			elif name.ends_with("_form"):
				k = minf(FORGE_HERO_BOOST, FORGE_FORM_CAP / h)
			else:
				var cap := FORGE_HERO_CAP if hero else (FORGE_NEUTRAL_CAP if wild else FORGE_CREEP_CAP)
				k = minf(FORGE_HERO_BOOST if hero else FORGE_CREEP_BOOST, cap / h)
			k /= CHARACTER_SCALE  # callers multiply characters by CHARACTER_SCALE
		var clips := {"idle": "idle", "run": "run", "attack": "attack", "cast": "cast" if clip_names.has("cast") or clip_names.is_empty() else "attack",
			"death": "death", "victory": "idle", "destroyed": "destroyed"}
		if clip_names.has("stone"):
			clips["stone"] = "stone"  # a Familiar crouched in Stone Form
		if boss:
			clips.merge(BOSS_CLIPS, true)
		# release frames by state (attack, cast, and the boss's slam, shockwave and roar)
		var release := {"attack": -1.0, "cast": -1.0}
		for state_name in clips:
			if clip_release.has(clips[state_name]):
				release[state_name] = clip_release[clips[state_name]]
		s = {"scene": forge, "scale": Vector3.ONE * k, "forge": true,
			"clips": clips, "release": release, "height": float(side.get("height", 0.0)),
			"props": [], "team": ["team"], "tint": Color.WHITE, "structure": structure}
		var td = side.get("team_default")
		if (wild or boss) and td is Array and td.size() >= 3:
			# the creature's own team paint (the jungle's ochre, Tharvok's river teal)
			s["wild_team"] = Color(float(td[0]), float(td[1]), float(td[2]))
	else:
		var p: Dictionary = PLACEHOLDERS.get(name, PLACEHOLDERS["creep_dawn_melee"])
		var sc = p.get("scale", 1.0)
		var clips := DEFAULT_CLIPS.duplicate()
		clips["attack"] = p.get("attack", "1H_Melee_Attack_Chop")
		clips["cast"] = p.get("cast", clips["attack"])
		if p.has("death"):
			clips["death"] = p["death"]
		s = {"scene": P + p.get("file", ""), "procedural": p.get("procedural", ""),
			"scale": sc if sc is Vector3 else Vector3.ONE * float(sc),
			"forge": false, "clips": clips,
			"release": {"attack": p.get("attack_release", 0.4), "cast": p.get("cast_release", 0.4)},
			"props": p.get("props", []), "team": p.get("team", []), "tint": p.get("tint", Color.WHITE),
			"structure": p.get("structure", false)}
	_cache[name] = s
	return s

## The forge sidecar `<name>.json` ({} when absent).
static func sidecar(name: String) -> Dictionary:
	var path := FORGE_DIR + name + ".json"
	if not FileAccess.file_exists(path):
		return {}
	var parsed = JSON.parse_string(FileAccess.get_file_as_string(path))
	return parsed if parsed is Dictionary else {}

## True when a forge model replaces the placeholder for `name`.
static func is_forge(name: String) -> bool:
	return ResourceLoader.exists(FORGE_DIR + name + ".glb")

## The registry name of `name`'s other body (True Form's war-bear), "" when the forge has none.
static func form_name(name: String) -> String:
	var f := name + "_form"
	return f if is_forge(f) else ""

static var _scenes := {}

static func instantiate(name: String) -> Node3D:
	var s := spec(name)
	if s.get("procedural", "") == "treant" and not s["forge"]:
		return _treant()
	if s.get("procedural", "") == "familiar" and not s["forge"]:
		return _familiar()
	if s.get("procedural", "") == "ward":
		return _ward(1 if name.ends_with("dusk") else 0)
	if s.get("procedural", "") == "courier":
		# as a reused view sets it (unit_view.gd), so a courier keeps its size after dying
		var c := _courier()
		c.scale = (s["scale"] as Vector3) * CHARACTER_SCALE
		return c
	var path: String = s["scene"]
	if path.is_empty():
		return Node3D.new()
	if not _scenes.has(path):
		_scenes[path] = load(path)
	var packed: PackedScene = _scenes[path]
	Perf.models += 1
	var n: Node3D = packed.instantiate()
	n.scale = s["scale"] * (1.0 if s["structure"] else CHARACTER_SCALE)
	return n

## A treant: a broadleaf tree with a bark body, two branch arms and glowing eyes.
static func _treant() -> Node3D:
	var root := Node3D.new()
	var body := MeshInstance3D.new()
	body.mesh = Flora.broadleaf(23)
	var bark := StandardMaterial3D.new()
	bark.vertex_color_use_as_albedo = true
	bark.albedo_color = Color(0.9, 1.0, 0.85)
	bark.roughness = 0.9
	body.material_override = bark
	var k := 2.9 / maxf(body.mesh.get_aabb().end.y, 0.1)
	body.scale = Vector3(k * 1.15, k, k * 1.15)
	root.add_child(body)
	var glow := StandardMaterial3D.new()
	glow.albedo_color = Color(0.7, 1.0, 0.5)
	glow.emission_enabled = true
	glow.emission = Color(0.6, 1.0, 0.45)
	glow.emission_energy_multiplier = 3.0
	for side in [-1.0, 1.0]:
		var eye := MeshInstance3D.new()
		var sph := SphereMesh.new()
		sph.radius = 0.07
		sph.height = 0.14
		eye.mesh = sph
		eye.material_override = glow
		eye.position = Vector3(side * 0.16, 1.55, 0.3)
		root.add_child(eye)
		var arm := MeshInstance3D.new()
		var cyl := CylinderMesh.new()
		cyl.top_radius = 0.05
		cyl.bottom_radius = 0.12
		cyl.height = 1.1
		arm.mesh = cyl
		var wood := StandardMaterial3D.new()
		wood.albedo_color = Color(0.35, 0.25, 0.16)
		wood.roughness = 0.95
		arm.material_override = wood
		arm.position = Vector3(side * 0.45, 1.15, 0.1)
		arm.rotation = Vector3(0.5, 0, side * 0.9)
		root.add_child(arm)
	return root

static var _familiar_mats := {}

## A Familiar's stone skin (`stone`: the pale grey of Stone Form) and its eye glow,
## shared by every Familiar.
static func familiar_material(stone: bool) -> StandardMaterial3D:
	var key := "stone" if stone else "skin"
	if not _familiar_mats.has(key):
		var m := StandardMaterial3D.new()
		m.albedo_color = Color(0.58, 0.58, 0.56) if stone else Color(0.18, 0.24, 0.27)
		m.roughness = 1.0 if stone else 0.75
		m.metallic = 0.0 if stone else 0.2
		m.rim_enabled = true
		m.rim = 0.35
		_familiar_mats[key] = m
	return _familiar_mats[key]

## A Familiar, about 1.3 m: a hunched stone gargoyle (body, head, horns), two bat wings
## and teal glowing eyes. Meshes tagged "gargoyle_skin" take the Stone Form material.
static func _familiar() -> Node3D:
	var root := Node3D.new()
	var skin := familiar_material(false)
	if not _familiar_mats.has("eye"):
		var e := StandardMaterial3D.new()
		e.albedo_color = Color(0.5, 1.0, 0.95)
		e.emission_enabled = true
		e.emission = Color(0.35, 1.0, 0.9)
		e.emission_energy_multiplier = 3.0
		_familiar_mats["eye"] = e
	var add := func(mesh: Mesh, at: Vector3, rot: Vector3, mat: Material, skin_part: bool) -> MeshInstance3D:
		var mi := MeshInstance3D.new()
		mi.mesh = mesh
		mi.material_override = mat
		mi.position = at
		mi.rotation = rot
		if skin_part:
			mi.set_meta("gargoyle_skin", true)
		root.add_child(mi)
		return mi
	var body := CapsuleMesh.new()
	body.radius = 0.26
	body.height = 0.8
	add.call(body, Vector3(0, 1.0, 0), Vector3(0.45, 0, 0), skin, true)
	var head := SphereMesh.new()
	head.radius = 0.2
	head.height = 0.36
	add.call(head, Vector3(0, 1.42, 0.22), Vector3.ZERO, skin, true)
	for side in [-1.0, 1.0]:
		var horn := CylinderMesh.new()
		horn.top_radius = 0.0
		horn.bottom_radius = 0.05
		horn.height = 0.24
		add.call(horn, Vector3(side * 0.11, 1.62, 0.16), Vector3(-0.4, 0, side * -0.35), skin, true)
		var wing := BoxMesh.new()
		wing.size = Vector3(0.78, 0.04, 0.46)
		add.call(wing, Vector3(side * 0.55, 1.18, -0.08), Vector3(0, 0, side * 0.45), skin, true)
		var eye := SphereMesh.new()
		eye.radius = 0.04
		eye.height = 0.08
		add.call(eye, Vector3(side * 0.08, 1.46, 0.39), Vector3.ZERO, _familiar_mats["eye"], false)
		var claw := CylinderMesh.new()
		claw.top_radius = 0.03
		claw.bottom_radius = 0.07
		claw.height = 0.36
		add.call(claw, Vector3(side * 0.14, 0.62, 0.08), Vector3(0.3, 0, 0), skin, true)
	return root

static var _ward_mats := {}

## A Watchlight, about 1.6 m tall: a dark staff on a stone foot, an iron crossbar and a
## crystal of the team's colour that glows (emissive, no light: wards are many and cheap).
## Meshes and materials are shared by every ward of a team.
static func _ward(team: int) -> Node3D:
	if not _ward_mats.has(team):
		var wood := StandardMaterial3D.new()
		wood.albedo_color = Color(0.24, 0.17, 0.11)
		wood.roughness = 0.92
		var stone := StandardMaterial3D.new()
		stone.albedo_color = Color(0.42, 0.4, 0.37)
		stone.roughness = 1.0
		var iron := StandardMaterial3D.new()
		iron.albedo_color = Color(0.2, 0.2, 0.22)
		iron.metallic = 0.5
		iron.roughness = 0.5
		var glow := StandardMaterial3D.new()
		var tc: Color = Defs.TEAM[team]
		glow.albedo_color = tc.lightened(0.25)
		glow.emission_enabled = true
		glow.emission = tc.lightened(0.1)
		glow.emission_energy_multiplier = 2.6
		glow.rim_enabled = true
		glow.rim = 0.8
		var halo := StandardMaterial3D.new()
		halo.albedo_color = Color(tc.lightened(0.3), 0.22)
		halo.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		halo.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		halo.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
		halo.cull_mode = BaseMaterial3D.CULL_DISABLED
		var foot := CylinderMesh.new()
		foot.top_radius = 0.16
		foot.bottom_radius = 0.24
		foot.height = 0.16
		foot.radial_segments = 7
		var staff := CylinderMesh.new()
		staff.top_radius = 0.035
		staff.bottom_radius = 0.05
		staff.height = 1.3
		staff.radial_segments = 6
		var bar := BoxMesh.new()
		bar.size = Vector3(0.34, 0.04, 0.04)
		# two four-sided cones tip to tip: an octahedral crystal
		var gem := CylinderMesh.new()
		gem.top_radius = 0.0
		gem.bottom_radius = 0.13
		gem.height = 0.24
		gem.radial_segments = 4
		gem.rings = 1
		var orb := SphereMesh.new()
		orb.radius = 0.24
		orb.height = 0.48
		orb.radial_segments = 10
		orb.rings = 5
		_ward_mats[team] = {"wood": wood, "stone": stone, "iron": iron, "glow": glow, "halo": halo,
			"foot": foot, "staff": staff, "bar": bar, "gem": gem, "orb": orb}
	var m: Dictionary = _ward_mats[team]
	var root := Node3D.new()
	var parts := [["foot", "stone", Vector3(0, 0.08, 0), Vector3.ZERO],
		["staff", "wood", Vector3(0, 0.8, 0), Vector3.ZERO],
		["bar", "iron", Vector3(0, 1.38, 0), Vector3.ZERO],
		["gem", "glow", Vector3(0, 1.6, 0), Vector3.ZERO],
		["gem", "glow", Vector3(0, 1.36, 0), Vector3(PI, 0, 0)],
		["orb", "halo", Vector3(0, 1.48, 0), Vector3.ZERO]]
	for p: Array in parts:
		var mi := MeshInstance3D.new()
		mi.mesh = m[p[0]]
		mi.material_override = m[p[1]]
		mi.position = p[2]
		mi.rotation = p[3]
		if p[1] == "halo":
			mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		root.add_child(mi)
	return root

static var _outline_meshes := {}

## A copy of a skinned hero mesh whose tangents carry smoothed normals (every normal at a
## corner's position averaged), for the hero outline (outline.gdshader): the hull pushes
## out along them, so faceted forge models grow a closed shell instead of splitting at
## their hard edges. Tangents are skinned with the mesh, so the shell follows the pose.
## (The forge characters have no normal maps, so their shading never reads the tangents.)
## Built once per source mesh while the match loads; the portraits keep the source.
static func outline_mesh(src: Mesh) -> Mesh:
	if _outline_meshes.has(src):
		return _outline_meshes[src]
	var am := src as ArrayMesh
	if am == null or am.get_blend_shape_count() > 0:
		src.set_meta("outline_ready", true)
		_outline_meshes[src] = src
		return src
	var t0 := Time.get_ticks_usec()
	var out := ArrayMesh.new()
	var raw_surfs = am.get("_surfaces")
	for si in am.get_surface_count():
		var arr := am.surface_get_arrays(si)
		var v: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
		var n: PackedVector3Array = arr[Mesh.ARRAY_NORMAL]
		var keys: Array[Vector3i] = []
		keys.resize(v.size())
		var acc := {}
		for i in v.size():
			var k := Vector3i((v[i] * 2000.0).round())
			keys[i] = k
			acc[k] = acc.get(k, Vector3.ZERO) + n[i]
		var tan := PackedFloat32Array()
		tan.resize(v.size() * 4)
		for i in v.size():
			var d: Vector3 = acc[keys[i]]
			d = d.normalized() if d.length_squared() > 1e-8 else n[i]
			tan[i * 4] = d.x
			tan[i * 4 + 1] = d.y
			tan[i * 4 + 2] = d.z
			tan[i * 4 + 3] = 1.0
		arr[Mesh.ARRAY_TANGENT] = tan
		var lods := {}
		if raw_surfs is Array and si < raw_surfs.size() and raw_surfs[si] is Dictionary:
			lods = _decode_lods(raw_surfs[si])
		var flags := am.surface_get_format(si) & Mesh.ARRAY_FLAG_USE_8_BONE_WEIGHTS
		out.add_surface_from_arrays(am.surface_get_primitive_type(si), arr, [], lods, flags)
		out.surface_set_material(si, am.surface_get_material(si))
		out.surface_set_name(si, am.surface_get_name(si))
	if am.shadow_mesh != null:
		out.shadow_mesh = am.shadow_mesh
	out.set_meta("outline_ready", true)
	_outline_meshes[src] = out
	print("outline mesh %s: %d us" % [src.resource_name, Time.get_ticks_usec() - t0])
	return out

static var _courier_mats: Array = []

## A courier: a lantern wisp floating at chest height, a team-coloured ring around
## it (dress() tints "CourierRing") and a satchel slung under it. Its three
## materials are shared by both couriers and made once.
static func _courier() -> Node3D:
	if _courier_mats.is_empty():
		var glow := StandardMaterial3D.new()
		glow.albedo_color = Color(1.0, 0.86, 0.55)
		glow.emission_enabled = true
		glow.emission = Color(1.0, 0.78, 0.4)
		glow.emission_energy_multiplier = 2.4
		var ring := StandardMaterial3D.new()
		ring.albedo_color = Color(0.85, 0.85, 0.85)
		ring.metallic = 0.6
		ring.roughness = 0.35
		var bag := StandardMaterial3D.new()
		bag.albedo_color = Color(0.42, 0.28, 0.17)
		bag.roughness = 0.9
		_courier_mats = [glow, ring, bag]
	var root := Node3D.new()
	var wisp := MeshInstance3D.new()
	var sph := SphereMesh.new()
	sph.radius = 0.32
	sph.height = 0.64
	wisp.mesh = sph
	wisp.material_override = _courier_mats[0]
	wisp.position.y = 1.35
	wisp.name = "CourierWisp"
	root.add_child(wisp)
	var ring := MeshInstance3D.new()
	var tor := TorusMesh.new()
	tor.inner_radius = 0.42
	tor.outer_radius = 0.52
	ring.mesh = tor
	# a surface material, not an override: dress() swaps in the team-tinted copy
	ring.set_surface_override_material(0, _courier_mats[1])
	ring.position.y = 1.35
	ring.rotation.x = 0.35
	ring.name = "CourierRing"
	root.add_child(ring)
	var bag := MeshInstance3D.new()
	var box := BoxMesh.new()
	box.size = Vector3(0.38, 0.3, 0.26)
	bag.mesh = box
	bag.material_override = _courier_mats[2]
	bag.position = Vector3(0, 0.88, -0.08)
	bag.name = "CourierBag"
	root.add_child(bag)
	return root

## Decode serialized LOD index buffers from an imported ArrayMesh surface dictionary so
## `outline_mesh` preserves the GLB's generated mesh LODs (keeping hero tris and outline
## pass cost in check at RTS camera distance).
static func _decode_lods(surf: Dictionary) -> Dictionary:
	var out := {}
	var raw = surf.get("lods", [])
	if not (raw is Array) or raw.is_empty():
		return out
	var vc := int(surf.get("vertex_count", 0))
	var u16 := vc <= 65536
	var stride := 2 if u16 else 4
	for k in range(0, raw.size() - 1, 2):
		var bytes: PackedByteArray = raw[k + 1]
		var count := bytes.size() / stride
		if count <= 0:
			continue
		var idx := PackedInt32Array()
		idx.resize(count)
		if u16:
			for j in count:
				idx[j] = bytes.decode_u16(j * 2)
		else:
			for j in count:
				idx[j] = bytes.decode_u32(j * 4)
		out[float(raw[k])] = idx
	return out

## Meshes inside a character that are weapons/props (hidden unless listed in "props").
const PROP_NAMES := ["1H_Crossbow", "2H_Crossbow", "Knife", "Knife_Offhand", "Throwable",
	"1H_Axe", "1H_Axe_Offhand", "2H_Axe", "Mug", "Barbarian_Round_Shield", "Barbarian_Hat",
	"Spellbook", "Spellbook_open", "1H_Wand", "2H_Staff", "Mage_Hat", "1H_Sword", "1H_Sword_Offhand",
	"2H_Sword", "Badge_Shield", "Rectangle_Shield", "Round_Shield", "Spike_Shield", "Knight_Helmet",
	"Skeleton_Mage_Hat", "Skeleton_Warrior_Helmet", "Skeleton_Rogue_Hood"]

## Dressed materials shared by every instance of the same unit, team and source material,
## so a creep wave adds no new materials (unit views never mutate them per instance).
static var _dressed := {}

## Apply prop visibility, tint and team colour to an instanced model. A mesh is team-coloured
## when its node name (placeholders: the spec's "team" list; forge: "team") or, for forge
## models, its material's name contains that marker.
static func dress(root: Node3D, name: String, team: int, tint_override := Color(0, 0, 0, 0)) -> void:
	var s := spec(name)
	var props: Array = s["props"]
	var team_parts: Array = s["team"]
	# a form's tint (True Form, Stone Form) replaces the spec's while it lasts
	var tinted := tint_override.a > 0.0
	var tint: Color = tint_override if tinted else s["tint"]
	for mi in root.find_children("*", "MeshInstance3D", true, false):
		var m := mi as MeshInstance3D
		var nm := String(m.name)
		if not s["forge"] and nm in PROP_NAMES and not nm in props:
			m.visible = false
			continue
		var mesh_team := false
		for t in team_parts:
			if nm.to_lower().contains(String(t).to_lower()):
				mesh_team = true
		for si in m.get_surface_override_material_count():
			# dress from the source material, never an earlier dressing (a form's tint
			# comes and goes on the same instance)
			var src_key := "dress_src_%d" % si
			var base: Material = m.get_meta(src_key) if m.has_meta(src_key) else m.get_active_material(si)
			if base == null:
				continue
			if not m.has_meta(src_key):
				m.set_meta(src_key, base)
			var is_team: bool = mesh_team or (s["forge"] and base.resource_name.to_lower().contains("team"))
			var key := "%s|%d|%d|%d" % [name, team, base.get_instance_id(), int(is_team)]
			if tinted:
				key += "|" + tint.to_html()
			if not _dressed.has(key) and s["forge"]:
				# forge textures carry their own painted look: only tint the team parts
				var fm := base.duplicate() as Material
				if fm is BaseMaterial3D:
					var bm := fm as BaseMaterial3D
					if is_team:
						bm.albedo_color = s.get("wild_team", FORGE_TEAM[team])
					if s["structure"]:
						# faction architecture: Dawn builds in warm sandstone and gold, Dusk in
						# dark violet stone; the crystals keep the team hue but glow calmly, so
						# a tower reads as a landmark, never brighter than the heroes under it
						bm.albedo_color = STRUCTURE_CRYSTAL[team] if is_team else STRUCTURE_STONE[team]
						if bm.emission_enabled:
							# the painted glow (crystals, runes) lives in both materials' emission maps
							bm.emission_energy_multiplier = 0.55
					if name == "core_dusk":
						bm.albedo_color = STRUCTURE_CRYSTAL[team].lightened(0.1) if is_team else Color(1.0, 0.9, 1.1)
						bm.rim_enabled = true
						bm.rim = 0.6
						bm.rim_tint = 0.5
						bm.metallic = minf(bm.metallic, 0.3)
						if is_team:
							bm.emission_enabled = true
							bm.emission = STRUCTURE_CRYSTAL[team].lightened(0.1)
							bm.emission_energy_multiplier = 0.65
					if not s["structure"]:
						# the forge paints for its own sprite lighting: lift characters a
						# little and rim them so they separate from the ground from above
						if not is_team:
							bm.albedo_color = Color(1.18, 1.18, 1.18) * tint
							if float(s.get("wild_glow", 0.0)) > 0.0:
								# a borrowed creep body: the creature's hue, lifted a little,
								# so its dark paint still reads as that creature from above
								var hue := tint / maxf(maxf(tint.r, tint.g), tint.b)
								bm.emission_enabled = true
								bm.emission = Color(hue.r, hue.g, hue.b)
								bm.emission_energy_multiplier = float(s["wild_glow"])
						# glTF metallicFactor 1 x the painted metal mask reads near-black
						# with only the sky to reflect: keep a sheen, not a mirror
						bm.metallic = minf(bm.metallic, 0.35)
						bm.rim_enabled = true
						bm.rim = 0.45
						bm.rim_tint = 0.35
				_dressed[key] = fm
			if not _dressed.has(key):
				var mat := base.duplicate() as Material
				if mat is BaseMaterial3D:
					var bm := mat as BaseMaterial3D
					var c := bm.albedo_color * tint
					if is_team:
						c = c * (s["wild_team"] as Color if s.has("wild_team") else Defs.TEAM[team].lerp(Color.WHITE, 0.15)) * 1.25
					bm.albedo_color = c
					bm.roughness = 0.8
					bm.metallic_specular = 0.25
				_dressed[key] = mat
			m.set_surface_override_material(si, _dressed[key])
