extends Node3D
## The spell effects' workshop, owned by Fx. These come out of it:
##   mark()   a ground mark draped on the battlefield (shaders/fx_ground_*), true to its radius
##   play()   a cluster of matter (FxMeshes) moved on the GPU (shaders/fx_motion)
##   die()    ends one early (the pieces of a lasting area loop until then)
## Every piece is a pooled node with shared meshes, layouts and materials: a cast sets
## uniforms, it never builds a mesh, a material or a pipeline. The layouts (which leaf sits
## where) are MultiMeshes cached by name, made once in warm_up. Shared resources live in
## Fx._res, so they go when Fx clears its caches at quit.

const Meshes := preload("res://scripts/fx_meshes.gd")

# how the shaders move a piece (fx_motion.gdshaderinc)
const ERUPT := 0
const BURST := 1
const FALL := 2
const SWIRL := 3
const GATHER := 4
const SHOOT := 5
const FLOAT := 6
const HANG := 7

# what it is drawn with
const MATTER := 0
const SPIRIT := 1
const ELEMENT := 2
const WILD := 3
const CRAFT := 4
const SHADERS := ["fx_matter", "fx_spirit", "fx_ground_element", "fx_ground_wild", "fx_ground_craft"]

# fx_spirit's looks
const FLAME := 0
const GHOST := 1
const GLASS := 2
const BLADE := 3
const SMOKE := 4
const COLUMN := 5
const SOUND := 6
const RIBBON := 7
const LIGHT := 8
const GLOW := 9

# ground marks: [shader, pattern]
const SNOWFLAKE := [ELEMENT, 0]
const CRATER := [ELEMENT, 1]
const STORM := [ELEMENT, 2]
const QUAKE := [ELEMENT, 3]
const CHURN := [ELEMENT, 4]
const SUNRAY := [ELEMENT, 5]
const SPLASH := [ELEMENT, 6]
const CARPET := [ELEMENT, 7]
const FIREWAVE := [ELEMENT, 8]
const LOTUS := [ELEMENT, 9]
const FROSTBITE := [ELEMENT, 10]
const ICESHADOW := [ELEMENT, 11]
const CLEAVE := [ELEMENT, 12]
const VINES := [WILD, 0]
const THICKET := [WILD, 1]
const ROOTS := [WILD, 2]
const PAWPRINT := [WILD, 3]
const ROAR := [WILD, 4]
const WIND := [WILD, 5]
const GUST := [WILD, 6]
const GASHES := [WILD, 7]
const RIFT := [WILD, 8]
const HEXEYE := [WILD, 9]
const MIST := [WILD, 10]
const LEAFRING := [WILD, 11]
const SLAB := [WILD, 12]
const GRAVE := [WILD, 13]
const HELIX := [CRAFT, 0]
const JAWS := [CRAFT, 1]
const CUT := [CRAFT, 2]
const POWDER := [CRAFT, 3]
const COG := [CRAFT, 4]
const CROSSHAIR := [CRAFT, 5]
const POCKS := [CRAFT, 6]
const CRY := [CRAFT, 7]
const SPEARS := [CRAFT, 8]
const ARENA := [CRAFT, 9]
const ROSEWINDOW := [CRAFT, 10]
const PRISM := [CRAFT, 11]
const CAGE := [CRAFT, 12]
const FILIGREE := [CRAFT, 13]
const STAVE := [CRAFT, 14]
const ARMS := [CRAFT, 15]
const LAUREL := [CRAFT, 16]
const BLAST := [CRAFT, 17]

## One running piece.
class Piece:
	var node: GeometryInstance3D
	var mat := 0
	var t := 0.0
	var life := 1.0
	var sim := false        # ages on the sim's clock (a warning)
	var follow: Node3D      # stays on this unit
	var off := Vector3.ZERO
	var ground := false     # its height is the ground's
	var fly: Array = []     # [from, to, seconds, power]: carried by the CPU
	var fade := 1.0
	var dying := 0.0        # seconds it takes to go, once told to
	var turn := 0.0
	var tag := ""          # so a later call can find it (`tagged`)

## The layout of a cluster while it is being built (see `cluster`).
class Layout:
	var buf := PackedFloat32Array()
	var rng := RandomNumberGenerator.new()
	var n := 0

	## A piece at `at` (m, from the effect's centre), its axes and size in `b`; it starts after
	## `delay` s; `speed` is its own share of the motion; `tint` multiplies its paint.
	func add(at: Vector3, b := Basis.IDENTITY, delay := 0.0, speed := 1.0, tint := Color.WHITE, rnd := -1.0) -> void:
		buf.append_array([b.x.x, b.y.x, b.z.x, at.x, b.x.y, b.y.y, b.z.y, at.y, b.x.z, b.y.z, b.z.z, at.z,
			tint.r, tint.g, tint.b, tint.a, delay, rng.randf() if rnd < 0.0 else rnd, speed, 0.0])
		n += 1

	func f(lo: float, hi: float) -> float:
		return rng.randf_range(lo, hi)

	## A spot inside radius r, evenly spread.
	func spot(r: float) -> Vector3:
		var a := rng.randf() * TAU
		var d := sqrt(rng.randf()) * r
		return Vector3(sin(a) * d, 0, cos(a) * d)

	## Any attitude at all, uniformly scaled.
	func tumble(size: float) -> Basis:
		return Basis.from_euler(Vector3(rng.randf() * TAU, rng.randf() * TAU, rng.randf() * TAU)).scaled(Vector3.ONE * size)

	func shade(c: Color, by := 0.15) -> Color:
		var k := rng.randf_range(1.0 - by, 1.0 + by)
		return Color(c.r * k, c.g * k, c.b * k, c.a)

## Yaw a (0 = +z, the way an effect faces), leaning `lean` radians outward from upright, then
## scaled: a spike round a circle.
static func leaning(a: float, lean: float, size: Vector3, twist := 0.0) -> Basis:
	return Basis(Vector3.UP, a) * Basis(Vector3.RIGHT, lean) * Basis(Vector3.UP, twist) * Basis.from_scale(size)

## A piece whose +z points along `d`.
static func along(d: Vector3, size: Vector3, roll := 0.0) -> Basis:
	var z := d.normalized()
	var up := Vector3.UP if absf(z.y) < 0.95 else Vector3.RIGHT
	var x := up.cross(z).normalized()
	return Basis(x, z.cross(x), z) * Basis(Vector3.BACK, roll) * Basis.from_scale(size)

static func out(a: float, r: float, y := 0.0) -> Vector3:
	return Vector3(sin(a) * r, y, cos(a) * r)

var low := false           # quality "low": the garnish (o.fluff) is not drawn
var _free: Array = [[], [], [], [], []]
var _live: Array[Piece] = []
var _water := -1e3
var _world: World

# ------------------------------------------------------------------ shared resources

static func mesh(kind: String) -> ArrayMesh:
	var key := "fx:m:" + kind
	var m: ArrayMesh = Fx._res.get(key)
	if m == null:
		m = Meshes.make(kind)
		Fx._res[key] = m
	return m

static func material(mat: int) -> ShaderMaterial:
	var key := "fx:mat:%d" % mat
	var m: ShaderMaterial = Fx._res.get(key)
	if m == null:
		m = ShaderMaterial.new()
		m.shader = load("res://shaders/%s.gdshader" % SHADERS[mat])
		# over the water; the marks under everything else that is see-through
		m.render_priority = 0 if mat == MATTER else (2 if mat == SPIRIT else 1)
		Fx._res[key] = m
	return m

## The named layout: `kind`'s mesh, placed by `fill` (called once, the first time).
static func cluster(name: String, kind: String, fill: Callable) -> MultiMesh:
	var key := "fx:c:" + name
	var mm: MultiMesh = Fx._res.get(key)
	if mm == null:
		var t0 := Perf.start()
		var l := Layout.new()
		l.rng.seed = hash(name)
		fill.call(l)
		mm = MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.use_colors = true
		mm.use_custom_data = true
		mm.mesh = mesh(kind)
		mm.instance_count = l.n
		mm.buffer = l.buf
		Fx._res[key] = mm
		Perf.add_since("new:cluster", t0)
	return mm

## One piece alone, as it was modelled.
static func one(kind: String) -> MultiMesh:
	return cluster("one:" + kind, kind, func(l: Layout) -> void: l.add(Vector3.ZERO, Basis.IDENTITY, 0.0, 1.0, Color.WHITE, 0.5))

## A flat unit grid (-1..1) for the marks: fine enough to lie on the terrain.
static func grid(n: int) -> ArrayMesh:
	var key := "fx:grid:%d" % n
	var m: ArrayMesh = Fx._res.get(key)
	if m == null:
		var v := PackedVector3Array()
		for j in n + 1:
			for i in n + 1:
				v.append(Vector3(i * 2.0 / n - 1.0, 0, j * 2.0 / n - 1.0))
		var a := []
		a.resize(Mesh.ARRAY_MAX)
		a[Mesh.ARRAY_VERTEX] = v
		a[Mesh.ARRAY_INDEX] = World._grid_indices(n, n)
		m = ArrayMesh.new()
		m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a)
		m.custom_aabb = AABB(Vector3(-1, -8, -1), Vector3(2, 16, 2))
		Fx._res[key] = m
	return m

## The battlefield's heights as a texture, so marks and flying pieces lie on it without the
## CPU placing them (river water counts as ground).
func setup(w: World) -> void:
	_world = w
	_water = MapGen.water_level() + 0.03
	var tex: ImageTexture = Fx._res.get("fx:ground")
	var v := w.mg.vertices()
	var side := int(round(sqrt(float(v.size()))))
	if tex == null:
		var h := PackedFloat32Array()
		h.resize(v.size())
		for i in v.size():
			h[i] = maxf(v[i].y, _water)
		var img := Image.create_from_data(side, side, false, Image.FORMAT_RF, h.to_byte_array())
		img.convert(Image.FORMAT_RH)
		tex = ImageTexture.create_from_image(img)
		Fx._res["fx:ground"] = tex
	var k := (side - 1.0) / (w.size_m * side)
	for m in 5:
		var sm := material(m)
		sm.set_shader_parameter("ground_h", tex)
		sm.set_shader_parameter("h_k", k)
		sm.set_shader_parameter("h_b", 0.5 / side - w.origin_m * k)

## `p` set down on the ground (or the river).
func down(p: Vector3) -> Vector3:
	return Vector3(p.x, maxf(_world.height(p.x / Defs.S, p.z / Defs.S), _water), p.z)

# ------------------------------------------------------------------ pieces

func _take(mat: int) -> GeometryInstance3D:
	var pool: Array = _free[mat]
	if not pool.is_empty():
		return pool.pop_back()
	var n: GeometryInstance3D = MultiMeshInstance3D.new() if mat <= SPIRIT else MeshInstance3D.new()
	n.material_override = material(mat)
	n.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	n.gi_mode = GeometryInstance3D.GI_MODE_DISABLED
	n.visible = false
	add_child(n)
	return n

func _start(p: Piece, o: Dictionary) -> Piece:
	p.t = -float(o.get("delay", 0.0))
	p.life = o.get("life", 0.8)
	p.sim = o.get("sim", false)
	p.follow = o.get("follow")
	p.fly = o.get("fly", [])
	p.turn = o.get("turn", 0.0)
	p.node.set_instance_shader_parameter(&"u_fade", 1.0)
	p.node.set_instance_shader_parameter(&"u_t", p.t)
	p.node.set_instance_shader_parameter(&"u_life", p.life)
	p.node.visible = p.t >= 0.0
	_live.append(p)
	return p

## Lay ground mark `pat` at `at`, `half` its half size (m: x across, y along the facing `yaw`).
## o: tint, tint2, rim (a warning's edge), life, grow (s to full size), out (s to fade), r
## (the pattern's own numbers), clear (s until its middle has crumbled away), delay, sim,
## follow, seed.
func mark(pat: Array, at: Vector3, half: Vector2, yaw: float, o: Dictionary) -> Piece:
	var p := Piece.new()
	p.mat = pat[0]
	p.ground = true
	var n := _take(p.mat) as MeshInstance3D
	p.node = n
	n.mesh = grid(96 if maxf(half.x, half.y) > 5.0 else 40)
	n.global_transform = Transform3D(Basis(Vector3.UP, yaw) * Basis.from_scale(Vector3(half.x, 1.0, half.y)), at)
	n.set_instance_shader_parameter(&"u_look", pat[1])
	n.set_instance_shader_parameter(&"u_half", half)
	n.set_instance_shader_parameter(&"u_tint", o.get("tint", Color.WHITE))
	n.set_instance_shader_parameter(&"u_tint2", o.get("tint2", Color.WHITE))
	n.set_instance_shader_parameter(&"u_rim", o.get("rim", Color(0, 0, 0, 0)))
	n.set_instance_shader_parameter(&"u_grow", o.get("grow", 0.12))
	n.set_instance_shader_parameter(&"u_out", o.get("out", 0.4))
	n.set_instance_shader_parameter(&"u_r", o.get("r", Vector4.ZERO))
	n.set_instance_shader_parameter(&"u_clear", o.get("clear", 0.0))
	n.set_instance_shader_parameter(&"u_seed", o.get("seed", 1.0 + randf() * 7.0))
	return _start(p, o)

## Set cluster `mm` going at `at` facing `yaw`, as matter or (o.look >= 0) as spirit.
## o: move (a motion) and p (its numbers), life, out (s to go), loop (s per round, for zones),
## pop (s to swell in), spin (rad/s about its own up), size, tint, tint2, glow, r (the look's
## numbers), basis (instead of yaw), air (do not follow the ground), reach (m, for culling),
## fly [from, to, s, power], follow, turn (rad/s), delay, sim, fluff (not drawn on low).
func play(mm: MultiMesh, at: Vector3, yaw: float, o: Dictionary) -> Piece:
	if low and o.get("fluff", false):
		return null
	var look: int = o.get("look", -1)
	var p := Piece.new()
	p.mat = MATTER if look < 0 else SPIRIT
	var air: bool = o.get("air", false) or o.has("fly")
	p.ground = not air
	if not air:
		at.y = maxf(at.y, _water)
	var n := _take(p.mat) as MultiMeshInstance3D
	p.node = n
	n.multimesh = mm
	var size: Variant = o.get("size", 1.0)
	var b: Basis = o.get("basis", Basis(Vector3.UP, yaw))
	n.global_transform = Transform3D(b.scaled_local(size if size is Vector3 else Vector3.ONE * float(size)), at)
	var reach: float = o.get("reach", 8.0)
	n.custom_aabb = AABB(Vector3(-reach, -4, -reach), Vector3(reach * 2.0, 16, reach * 2.0))
	n.set_instance_shader_parameter(&"u_look", maxi(look, 0))
	n.set_instance_shader_parameter(&"u_motion", o.get("move", ERUPT))
	n.set_instance_shader_parameter(&"u_p", o.get("p", Vector4(0.08, 0.6, 0, 0)))
	n.set_instance_shader_parameter(&"u_q", Vector4(o.get("out", 0.2), 0.0 if air else 1.0, o.get("pop", 0.0), o.get("spin", 0.0)))
	n.set_instance_shader_parameter(&"u_loop", o.get("loop", 0.0))
	n.set_instance_shader_parameter(&"u_c", o.get("c", at))
	var tint: Color = o.get("tint", Color.WHITE)
	n.set_instance_shader_parameter(&"u_tint", tint)
	n.set_instance_shader_parameter(&"u_tint2", o.get("tint2", tint if look >= 0 else Color(tint.r * 0.55, tint.g * 0.55, tint.b * 0.68)))
	n.set_instance_shader_parameter(&"u_glow", o.get("glow", 0.0))
	if p.mat == SPIRIT:
		n.set_instance_shader_parameter(&"u_r", o.get("r", Vector4.ZERO))
	_start(p, o)
	if not p.fly.is_empty():
		_carry(p)
	return p

## A piece that never moves by itself, hung under `root` (a missile, a basic shot). Not
## pooled and not ticked: whoever owns it calls `pulse` for the looks that flicker.
func fixture(root: Node3D, kind: String, xf: Transform3D, o: Dictionary) -> MultiMeshInstance3D:
	var look: int = o.get("look", -1)
	var n := MultiMeshInstance3D.new()
	n.multimesh = one(kind)
	n.material_override = material(MATTER if look < 0 else SPIRIT)
	n.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	n.custom_aabb = AABB(Vector3(-4, -4, -4), Vector3(8, 8, 8))
	var tint: Color = o.get("tint", Color.WHITE)
	n.set_instance_shader_parameter(&"u_look", maxi(look, 0))
	n.set_instance_shader_parameter(&"u_motion", FLOAT)
	n.set_instance_shader_parameter(&"u_p", Vector4.ZERO)
	n.set_instance_shader_parameter(&"u_q", Vector4(0.01, 0, 0, 0))
	n.set_instance_shader_parameter(&"u_life", 1.0e6)
	n.set_instance_shader_parameter(&"u_tint", tint)
	n.set_instance_shader_parameter(&"u_tint2", o.get("tint2", tint if look >= 0 else Color(tint.r * 0.55, tint.g * 0.55, tint.b * 0.68)))
	n.set_instance_shader_parameter(&"u_glow", o.get("glow", 0.0))
	if look >= 0:
		n.set_instance_shader_parameter(&"u_r", o.get("r", Vector4.ZERO))
	root.add_child(n)
	n.transform = xf
	return n

static func pulse(root: Node, t: float) -> void:
	for c in root.get_children():
		if c is MultiMeshInstance3D:
			(c as GeometryInstance3D).set_instance_shader_parameter(&"u_t", t)
		elif c.get_child_count() > 0:
			pulse(c, t)

## Tell a piece (a zone's) to go within `secs`.
func die(p: Piece, secs := 0.35) -> void:
	if p != null and p.dying == 0.0:
		p.dying = secs

func _carry(p: Piece) -> void:
	var k := clampf(p.t / maxf(p.fly[2], 0.001), 0.0, 1.0)
	p.node.global_position = (p.fly[0] as Vector3).lerp(p.fly[1], pow(k, p.fly[3] if p.fly.size() > 3 else 1.0))
	p.node.set_instance_shader_parameter(&"u_c", p.node.global_position)

func _drop(p: Piece) -> void:
	p.node.visible = false
	_free[p.mat].append(p.node)

func tick(dt: float, sim_dt: float) -> void:
	var keep: Array[Piece] = []
	for p in _live:
		var d := sim_dt if p.sim else dt
		var born := p.t < 0.0
		p.t += d
		if p.t < 0.0:
			keep.append(p)
			continue
		if p.t >= p.life or (p.dying > 0.0 and p.fade <= 0.0):
			_drop(p)
			continue
		var n := p.node
		if born:
			n.visible = true
		n.set_instance_shader_parameter(&"u_t", p.t)
		if p.dying > 0.0:
			p.fade -= dt / p.dying
			n.set_instance_shader_parameter(&"u_fade", clampf(p.fade, 0.0, 1.0))
		if p.follow != null and is_instance_valid(p.follow):
			var at := p.follow.global_position + p.off
			if p.ground:
				at.y = maxf(at.y, _water)
			n.global_position = at
			if p.mat <= SPIRIT:
				n.set_instance_shader_parameter(&"u_c", at)
		elif not p.fly.is_empty():
			_carry(p)
		if p.turn != 0.0:
			n.rotate_y(p.turn * dt)
		keep.append(p)
	_live = keep

func tagged(tag: String) -> Array[Piece]:
	var found: Array[Piece] = []
	for p in _live:
		if p.tag == tag:
			found.append(p)
	return found

## Warm-up: pieces that wait for their moment are drawn now, so nothing is left to compile.
func show_all() -> void:
	for p in _live:
		p.t = maxf(p.t, 0.0)
		p.life = maxf(p.life, 1.0)
		p.node.visible = true

func count() -> int:
	return _live.size()

func clear() -> void:
	for p in _live:
		_drop(p)
	_live.clear()
