class_name JungleMarks
extends Node3D
## The jungle in the world (battle.gd adds it at start): a worn patch of ground and a few
## weathered stones at each neutral camp, a ring of boulders round Tharvok's pit with a
## dark pool in it, and the ground items the Undertide drops (the Tide Ember's flame, the
## Deep Pearl's sheen). The item markers are a pool of DROP_POOL built here, up front, and
## warm_up() shows each once behind the loading card, so nothing instantiates or compiles
## in the middle of a fight.

const DROP_POOL := 4
## The Ember's flame and the Pearl's sheen on the ground.
const EMBER_COL := Color(1.0, 0.62, 0.26)
const PEARL_COL := Color(0.8, 0.92, 1.0)

var world: World
var _drops: Array[Node3D] = []
var _t := 0.0

func setup(w: World, j: Dictionary) -> void:
	world = w
	name = "Jungle"
	var camps: PackedFloat32Array = j["camps"]
	var pit: Vector2 = j["pit"]
	_build_ground(camps, pit)
	_build_stones(camps, pit)
	for k in DROP_POOL:
		var d := _make_drop()
		add_child(d)
		_drops.append(d)

## Behind the loading card: every item marker in view, both looks lit.
func warm_up(at: Vector2) -> void:
	for k in _drops.size():
		var d := _drops[k]
		d.visible = true
		d.global_position = world.at(at.x + 60.0 * k, at.y, 0.9)
		(d.get_node("Ember") as Node3D).visible = true
		(d.get_node("Pearl") as Node3D).visible = true

## Place the item markers from SimBridge.jungle()["drops"] (id, item, x, y, seconds left;
## only items Dawn sees): bobbing, and blinking in their last half minute.
func update(dt: float, drops: PackedFloat32Array) -> void:
	_t += dt
	var n := mini(drops.size() / 5, _drops.size())
	for k in _drops.size():
		var d := _drops[k]
		if k >= n:
			d.visible = false
			continue
		var b := k * 5
		var ember := int(drops[b + 1]) == Defs.DROP_EMBER
		var left := drops[b + 4]
		d.visible = left > 30.0 or fmod(_t, 0.5) < 0.32
		var bob := 0.9 + 0.12 * sin(_t * 2.6 + k)
		d.global_position = world.at(drops[b + 2], drops[b + 3], bob)
		(d.get_node("Ember") as Node3D).visible = ember
		(d.get_node("Pearl") as Node3D).visible = not ember
		(d.get_node("Ember") as Node3D).rotation.y = _t * 1.4
		var glow := d.get_node("Glow") as MeshInstance3D
		var s := 1.0 + 0.12 * sin(_t * 5.0 + k)
		glow.scale = Vector3.ONE * s
		glow.material_override = Fx.glow_material(Color(EMBER_COL if ember else PEARL_COL, 0.85))

## Index of the seen ground item nearest sim point `p` within `reach`, as its id, or -1.
static func drop_at(drops: PackedFloat32Array, p: Vector2, reach: float) -> int:
	var best := -1
	var bd := reach
	for b in range(0, drops.size(), 5):
		var d := p.distance_to(Vector2(drops[b + 2], drops[b + 3]))
		if d < bd:
			bd = d
			best = int(drops[b])
	return best

# ------------------------------------------------------------------ building

## The worn ground: a soft ochre patch under each camp's spawn box, and the pit's pool.
func _build_ground(camps: PackedFloat32Array, pit: Vector2) -> void:
	var box := SimBridge.camp_box()
	for b in range(0, camps.size(), 5):
		var hard := int(camps[b + 2]) >= 3
		var dia := box * (2.9 if hard else 2.5) * Defs.S
		var patch := Fx.decal("blast", Vector2(dia, dia), Color(0.36, 0.27, 0.14, 0.34))
		add_child(patch)
		patch.global_position = world.at(camps[b], camps[b + 1], 0.5)
		patch.rotation.y = camps[b] * 0.01
	var leash := SimBridge.boss_leash()
	var pool := Fx.decal("blast", Vector2.ONE * leash * 1.1 * Defs.S, Color(0.02, 0.07, 0.09, 0.55))
	add_child(pool)
	pool.global_position = world.at(pit.x, pit.y, 0.5)
	var rim := Fx.decal("cracks", Vector2.ONE * leash * 1.5 * Defs.S, Color(Defs.BOSS_C.darkened(0.4), 0.38))
	add_child(rim)
	rim.global_position = world.at(pit.x, pit.y, 0.5)

## The stones' multimeshes, one per world chunk and rock shape (apply_quality sets their shadows).
var _stone_nodes: Array[MultiMeshInstance3D] = []

## Stones: three or four at each camp's edge (five for an elder camp), and a broken ring of
## boulders round the pit with gaps on the river's two ways in and its two banks down. Chunked
## on the world's grid so off-screen camps cull in both camera and shadow passes, using the
## map's rock material.
func _build_stones(camps: PackedFloat32Array, pit: Vector2) -> void:
	var a := Forest.bake("rock_a", World.ROCK_TRIS, 0)
	var b := Forest.bake("rock_b", World.ROCK_TRIS, 0)
	var forged := not a.is_empty() and not b.is_empty()
	var meshes: Array = [a[0], b[0]] if forged else [Flora.boulder(3), Flora.boulder(6)]
	var mat: Material = world._rock_mat(forged)
	var size_k := World.ROCK_SCALE if forged else 0.9
	var buckets := {}
	var add_stone := func(p: Vector2, size: float, turn: float, variant: int) -> void:
		var xf := _stone(p, size, turn)
		var key := world._chunk_of(xf.origin.x, xf.origin.z) * 2 + variant
		if not buckets.has(key):
			buckets[key] = []
		buckets[key].append(xf)
	var box := SimBridge.camp_box()
	for k in range(0, camps.size(), 5):
		var c := Vector2(camps[k], camps[k + 1])
		var hard := int(camps[k + 2]) >= 3
		var count := 5 if hard else 3 + int(camps[k + 2]) % 2
		for s in count:
			var h := _hash(k, s)
			var ang := TAU * (s + 0.35 * h) / count + c.x * 0.003
			var r := box * (1.05 + 0.25 * _hash(k, s + 7))
			var p := c + Vector2(cos(ang), sin(ang)) * r
			var size := (0.55 + 0.4 * _hash(k, s + 3)) * (1.25 if hard else 1.0) * size_k
			add_stone.call(p, size, h * TAU, s % 2)
	# the pit: a ring of boulders on its rim, open toward both ends of the river (the
	# diagonal) and at the gentle way down from each side's jungle (across it)
	var leash := SimBridge.boss_leash()
	for s in 22:
		var ang := TAU * s / 22.0
		var dir := Vector2(cos(ang), sin(ang))
		if absf(dir.dot(Vector2(1, 1).normalized())) > 0.9 or absf(dir.dot(Vector2(-1, 1).normalized())) > 0.88:
			continue
		var r := leash * (1.02 + 0.12 * _hash(91, s))
		var p := pit + Vector2(cos(ang), sin(ang)) * r
		var size := (1.1 + 0.8 * _hash(92, s)) * size_k
		add_stone.call(p, size, _hash(93, s) * TAU, s % 2)
	var cast := GeometryInstance3D.SHADOW_CASTING_SETTING_OFF if world.quality == "low" else GeometryInstance3D.SHADOW_CASTING_SETTING_ON
	for key in buckets:
		var list: Array = buckets[key]
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.mesh = meshes[key % 2]
		mm.instance_count = list.size()
		for i in list.size():
			mm.set_instance_transform(i, list[i])
		var inst := MultiMeshInstance3D.new()
		inst.multimesh = mm
		inst.material_override = mat
		inst.cast_shadow = cast
		add_child(inst)
		_stone_nodes.append(inst)

func apply_quality(q: String) -> void:
	var cast := GeometryInstance3D.SHADOW_CASTING_SETTING_OFF if q == "low" else GeometryInstance3D.SHADOW_CASTING_SETTING_ON
	for inst in _stone_nodes:
		if is_instance_valid(inst):
			inst.cast_shadow = cast

func _stone(p: Vector2, size: float, turn: float) -> Transform3D:
	var basis := Basis(Vector3.UP, turn).scaled(Vector3(size, size * 0.8, size))
	return Transform3D(basis, world.at(p.x, p.y, -0.15 * size))

## An item marker: a soft glow, a turning flame (Ember) or a pale orb (Pearl), and a
## faint ring on the ground.
func _make_drop() -> Node3D:
	var d := Node3D.new()
	var glow := MeshInstance3D.new()
	glow.name = "Glow"
	var q := QuadMesh.new()
	q.size = Vector2(1.8, 1.8)
	glow.mesh = q
	glow.material_override = Fx.glow_material(Color(EMBER_COL, 0.85))
	glow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	d.add_child(glow)
	var ember := MeshInstance3D.new()
	ember.name = "Ember"
	var pm := PrismMesh.new()
	pm.size = Vector3(0.42, 0.7, 0.42)
	ember.mesh = pm
	ember.material_override = Fx.emissive(EMBER_COL, 3.5)
	ember.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	d.add_child(ember)
	var pearl := MeshInstance3D.new()
	pearl.name = "Pearl"
	var sm := SphereMesh.new()
	sm.radius = 0.24
	sm.height = 0.48
	sm.radial_segments = 16
	sm.rings = 8
	pearl.mesh = sm
	pearl.material_override = Fx.emissive(PEARL_COL, 2.2)
	pearl.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	d.add_child(pearl)
	var ring := Fx.decal("ring", Vector2(2.2, 2.2), Color(1.0, 0.85, 0.6, 0.7))
	ring.position.y = -0.9
	d.add_child(ring)
	d.visible = false
	return d

static func _hash(a: int, b: int) -> float:
	var h := (a * 73856093) ^ (b * 19349663)
	h = (h ^ (h >> 13)) * 1274126177
	return float(absi(h ^ (h >> 16)) % 10007) / 10007.0
