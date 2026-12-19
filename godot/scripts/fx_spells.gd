extends RefCounted
## What every hero's spell file shares: the cast it is given and a few ways to throw matter
## about. A spell file answers cast(), zone(), missile(); false or null means "not mine" and
## Fx draws its general look. The language each hero speaks is docs/art.md, "Spell effects".

const Kit := preload("res://scripts/fx_kit.gd")
const INF_LIFE := 1.0e6
## Faces a flat piece (drawn in xy) to the match camera.
const FACE := Basis(Vector3(1, 0, 0), Vector3(0, 0.5570, -0.8305), Vector3(0, 0.8305, 0.5570))

## A cast as the sim sent it, in metres.
class Cast:
	var kind := 0
	var hero := -1
	var slot := -1
	var team := 0
	var a := Vector3.ZERO    # from
	var b := Vector3.ZERO    # to
	var r := 1.0             # the radius that hurts
	var dur := 0.5
	var yaw := 0.0           # the way from a to b (a self cast: the way its hero faces)
	var rim := Color.WHITE   # a warning's edge: friend or foe
	var len := 0.0

var fx: Fx
var kit: Kit

func _init(f: Fx, k: Kit) -> void:
	fx = f
	kit = k

func cast(_c: Cast) -> bool:
	return false

## Loading: build the layouts whose casts are as long as the target is far (or turned as the
## caster faces), so no distance ever builds one mid-match.
func warm() -> void:
	pass

## The length in metres a layout for a cast `len` long is built at. Stretch it by len / span(len).
const SPANS := 22
static func span(len: float) -> float:
	return clampf(roundf(len), 1.0, SPANS)

## The pieces of a lasting area (Fx tells them to die when it ends), or null.
func zone(_kind: int, _c: Cast, _left: float, _follow: Node3D) -> Variant:
	return null

## The body of a travelling spell under `root`, or false.
func missile(_kind: int, _slot: int, _root: Node3D) -> bool:
	return false

# ------------------------------------------------------------------ shorthand

static func key(x: float) -> int:
	return roundi(x * 5.0)

static func v4(x := 0.0, y := 0.0, z := 0.0, w := 0.0) -> Vector4:
	return Vector4(x, y, z, w)

static func up(h: float) -> Vector3:
	return Vector3(0, h, 0)

func glow(at: Vector3, size: float, col: Color, life := 0.18) -> void:
	kit.play(Kit.one("puff"), at, 0.0, {look = Kit.GLOW, move = Kit.FLOAT, p = v4(), size = size, tint = col, glow = 0.6, life = life, r = v4(1), air = true, out = 0.01})

## Lumps of smoke or dust: n of them inside radius r, rising.
func smoke(at: Vector3, n: int, r: float, size: float, tint: Color, dark: Color, life := 0.8, rise := 1.2, o := {}) -> void:
	var mm := Kit.cluster("smoke:%d:%d:%d" % [n, key(r), key(size)], "puff", func(l: Kit.Layout) -> void:
		for k in n:
			var p := Kit.out(TAU * (k + l.f(-0.3, 0.3)) / n, r * l.f(0.45, 1.0), size * l.f(0.25, 0.55))
			l.add(p, Basis.from_scale(Vector3.ONE * size * l.f(0.7, 1.25)), l.f(0.0, 0.08)))
	var d := {look = Kit.SMOKE, move = Kit.FLOAT, p = v4(rise, 0.1, 0.7), pop = 0.14, tint = tint, tint2 = dark, life = life, out = 0.2, fluff = true, reach = r + size + 3.0}
	d.merge(o, true)
	kit.play(mm, at, 0.0, d)

## Small bright flecks drifting up.
func motes(at: Vector3, n: int, r: float, col: Color, life := 0.8, rise := 1.8, o := {}) -> void:
	var mm := Kit.cluster("motes:%d:%d" % [n, key(r)], "drop", func(l: Kit.Layout) -> void:
		for k in n:
			l.add(l.spot(r) + up(l.f(0.2, 1.4)), Basis.from_scale(Vector3(1, 0.8, 1) * l.f(0.35, 0.6)), l.f(0.0, life * 0.3)))
	var d := {look = Kit.LIGHT, move = Kit.FLOAT, p = v4(rise, 0.06, 0.2), pop = 0.08, tint = col, tint2 = col.lightened(0.4), life = life, out = 0.3, fluff = true, reach = r + 4.0}
	d.merge(o, true)
	kit.play(mm, at, 0.0, d)

## n pieces of `mesh` thrown out from a ring of radius r0: they tumble, land and lie.
func thrown(mesh: String, at: Vector3, n: int, r0: float, lo: float, hi: float, speed: float, lift: float, o := {}) -> void:
	var mm := Kit.cluster("thrown:%s:%d:%d:%d:%d" % [mesh, n, key(r0), key(lo * 5.0), key(hi * 5.0)], mesh, func(l: Kit.Layout) -> void:
		for k in n:
			var p := Kit.out(TAU * (k + l.f(-0.35, 0.35)) / n, r0, l.f(0.2, 0.7))
			l.add(p, l.tumble(l.f(lo, hi)), 0.0, l.f(0.55, 1.1), l.shade(Color.WHITE)))
	var d := {move = Kit.BURST, p = v4(speed / r0, lift, 20.0, 8.0), life = 0.9, out = 0.25, reach = r0 + speed + 2.0}
	d.merge(o, true)
	kit.play(mm, at, 0.0, d)

## One standing piece.
func stand(mesh: String, at: Vector3, yaw: float, size: Variant, o := {}) -> void:
	var d := {move = Kit.ERUPT, p = v4(0.08, 0.5), size = size, life = 0.8}
	d.merge(o, true)
	kit.play(Kit.one(mesh), at, yaw, d)

## One piece carried through the air from `from` to `to` in `secs`, nose first.
func flown(mesh: String, from: Vector3, to: Vector3, secs: float, size: Variant, o := {}) -> void:
	var d := {move = Kit.FLOAT, p = v4(), life = secs, out = 0.01, fly = [from, to, secs, 1.0], basis = Kit.along(to - from, Vector3.ONE), size = size}
	d.merge(o, true)
	kit.play(Kit.one(mesh), from, 0.0, d)

## Two thin cuts crossing in the air, facing the eye.
func cross_cut(at: Vector3, size: float, dark: Color, bright: Color, delay := 0.0, life := 0.3) -> void:
	var mm := Kit.cluster("crosscut", "slash", func(l: Kit.Layout) -> void:
		l.add(Vector3(0.42, -0.42, 0), Basis(Vector3.BACK, 0.78), 0.0)
		l.add(Vector3(-0.42, -0.42, 0.02), Basis(Vector3.BACK, -0.78), 0.05))
	kit.play(mm, at, 0.0, {look = Kit.BLADE, move = Kit.FLOAT, p = v4(), basis = FACE, size = size, tint = dark, tint2 = bright, life = life, r = v4(0.08, 1.3), air = true, delay = delay, out = 0.01})

## Pieces set along a line of `len` metres (from the effect's centre, +z ahead), `step` apart,
## each starting as the front passes it.
static func along_line(name: String, mesh: String, len: float, step: float, secs: float, place: Callable) -> MultiMesh:
	return Kit.cluster("%s:%d" % [name, key(len)], mesh, func(l: Kit.Layout) -> void:
		var n := maxi(roundi(len / step), 1)
		for k in n:
			var t := (k + 0.5) / n
			place.call(l, k, (t - 0.5) * len, t * secs))

## The drawn hero standing at `at` (so an effect can stay with it or use the way it faces).
func who(at: Vector3, hero := -1) -> UnitView:
	if fx.units == null:
		return null
	var best: UnitView = null
	var near := 2.5
	for i in 10:
		var v := fx.units.view(i)
		if v == null or not v.alive or (hero >= 0 and v.hero != hero):
			continue
		var d := Vector2(v.global_position.x - at.x, v.global_position.z - at.z).length()
		if d < near:
			near = d
			best = v
	return best

## A piece that keeps its face to the eye however its missile flies (Fx._animate turns it).
func facing(root: Node3D, mesh: String, size: float, o := {}) -> void:
	var n := Node3D.new()
	n.set_meta("face", FACE)
	root.add_child(n)
	body(n, mesh, Vector3.ZERO, Basis.from_scale(Vector3.ONE * size), o)

func shake(at: Vector3, amount: float) -> void:
	fx._shake(at, amount)

## A still piece for a missile's or a shot's body (plain nodes: their root carries them).
func body(root: Node3D, mesh: String, at: Vector3, b: Basis, o := {}) -> MultiMeshInstance3D:
	return kit.fixture(root, mesh, Transform3D(b, at), o)
