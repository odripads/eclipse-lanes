extends "res://scripts/fx_spells.gd"
## Windra (wind, arrows, leaves), Svardan (steel and lightning), Rylith (six-fold ice),
## Tor (stone and magma), Mortessa (smoke and thin cuts), Embra (living flame).

const LEAF := Color(0.55, 0.86, 0.32)
const LEAF_DARK := Color(0.2, 0.42, 0.16)
const BREEZE := Color(0.78, 0.96, 0.82)
const STEEL := Color(0.86, 0.91, 1.0)
const ROYAL := Color(0.22, 0.42, 0.95)
const GILT := Color(1.0, 0.8, 0.4)
const ICE := Color(0.62, 0.86, 1.0)
const ICE_LIT := Color(0.66, 0.88, 1.0)   # solid ice: blue enough to stay cold in this warm sun
const ICE_DIM := Color(0.2, 0.42, 0.95)
const SNOW := Color(0.95, 0.99, 1.0)
const ROCK := Color(0.95, 0.86, 0.7)      # what is thrown up: greyer than the dirt it lands on
const STONE := Color(0.74, 0.6, 0.46)
const MAGMA := Color(1.0, 0.56, 0.16)
const DUST := Color(0.72, 0.6, 0.46)
const DUST_DARK := Color(0.36, 0.28, 0.21)
const VIOLET := Color(0.56, 0.32, 0.86)
const PLUM := Color(0.2, 0.11, 0.3)
const FIRE := Color(1.0, 0.42, 0.08)
const GOLDEN := Color(1.0, 0.82, 0.3)
const ASH := Color(0.36, 0.31, 0.3)
const SOOT := Color(0.1, 0.08, 0.08)

func cast(c: Cast) -> bool:
	match c.hero:
		0: return _windra(c)
		1: return _svardan(c)
		2: return _rylith(c)
		3: return _tor(c)
		4: return _mortessa(c)
		5: return _embra(c)
	return false

func zone(kind: int, c: Cast, _left: float, follow: Node3D) -> Variant:
	match [c.hero, kind]:
		[0, 23]: return _focus_volley(c)
		[3, 18]: return _landslide(c)
		[5, 10]: return _ignite(c, follow)
	return null

func missile(kind: int, hero: int, root: Node3D) -> bool:
	match [hero, kind]:
		[1, 7]:    # Storm Hammer: the maul end over end, lightning caught on it
			var spin := _spinner(root, 15.0)
			body(spin, "hammer", Vector3(0, -0.9, 0), Basis.from_scale(Vector3.ONE * 1.5))
			for k in 4:
				body(root, "bolt", Vector3(0, 0, 0.2), Basis.from_euler(Vector3(k * 1.3 - 2.0, k * 1.9, 0)).scaled(Vector3(1.6, 1.6, 1.5)), {look = Kit.LIGHT, tint = Color(0.35, 0.6, 1.0), tint2 = Color(0.85, 0.95, 1.0), glow = 0.8, r = v4(24)})
			return true
		[3, 18]:   # Avalanche: a rock face on the move, shedding chips
			var spin := _spinner(root, 8.0)
			body(spin, "rock", Vector3.ZERO, Basis.from_scale(Vector3.ONE * 2.0), {tint = ROCK})
			body(spin, "slab", Vector3(0.5, 0.5, 0.2), Basis.from_euler(Vector3(1, 0.4, 0.8)).scaled(Vector3.ONE * 1.0), {tint = ROCK})
			body(spin, "slab", Vector3(-0.5, -0.4, 0.4), Basis.from_euler(Vector3(0.2, 1.4, 2.0)).scaled(Vector3.ONE * 1.0), {tint = ROCK})
			for k in 3:
				body(root, "puff", Vector3((k - 1) * 0.5, -0.2, -0.9 - 0.5 * k), Basis.from_scale(Vector3.ONE * (1.3 - 0.2 * k)), {look = Kit.SMOKE, tint = DUST, tint2 = DUST_DARK})
			root.set_meta("lob", 0.6)
			return true
		[4, 0]:    # Stifling Dagger: one curved knife, a thread of violet behind it
			var spin := _spinner(root, 0.0, Vector3(0, 0, 18.0))
			body(spin, "dagger", Vector3(0, 0, -0.4), Basis.from_scale(Vector3.ONE * 1.5), {glow = 0.35})
			body(root, "comet", Vector3(0, 0, -0.3), Basis.from_scale(Vector3(0.5, 0.5, 2.6)), {look = Kit.RIBBON, tint = PLUM, tint2 = VIOLET})
			return true
		[5, 10]:   # Dragonfire: a drake's head of flame, fangs of fire streaming off it
			body(root, "rock", Vector3.ZERO, Basis.from_scale(Vector3.ONE * 1.3), {tint = Color(0.5, 0.1, 0.03), glow = 1.2})
			for k in 5:
				var a := TAU * k / 5.0
				var d := Vector3(cos(a) * 0.5, sin(a) * 0.5, -1.0)
				body(root, "flame", Vector3(cos(a) * 0.3, sin(a) * 0.3, 0.45), Basis(d.cross(Vector3.RIGHT).normalized(), d.normalized(), Vector3.RIGHT).scaled(Vector3(1.4, 2.6, 1.0)), {look = Kit.FLAME, tint = FIRE, tint2 = GOLDEN})
			return true
	return false

## A child of `root` that turns `x` rad/s about its own right, or as `spin` says.
static func _spinner(root: Node3D, x: float, spin := Vector3.ZERO) -> Node3D:
	var n := Node3D.new()
	n.set_meta("turns", Vector3(x, 0, 0) if spin == Vector3.ZERO else spin)
	root.add_child(n)
	return n

# ------------------------------------------------------------------ Windra

func _leaves(name: String, n: int, r: float, lo: float, hi: float) -> MultiMesh:
	return Kit.cluster("leaves:%s:%d:%d" % [name, n, key(r)], "leaf", func(l: Kit.Layout) -> void:
		for k in n:
			l.add(Kit.out(TAU * (k + l.f(-0.4, 0.4)) / n, r * l.f(0.55, 1.0), l.f(0.2, 1.6)), l.tumble(l.f(lo, hi)), l.f(0.0, 0.1), l.f(0.7, 1.1), l.shade(Color.WHITE, 0.25)))

func _windra(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 1]:    # Shackleshot: an arrow dragging a chain through the air
			var h := up(1.3)
			flown("arrow", c.a + h, c.b + h * 0.85, 0.12, 1.5)
			_chain(c.a + h, c.b + h * 0.8, 0.5, 0.12)
			return true
		[0, 8]:    # ... and the chain drawn taut to what the arrow nailed it to
			if c.len < 0.6:
				return false
			_chain(c.a + up(1.0), c.b + up(0.75), maxf(c.dur, 0.5), 0.0)
			kit.play(Kit.one("arrow"), c.b + up(0.65), 0.0, {move = Kit.FLOAT, p = v4(), basis = Kit.along((c.b - c.a).normalized() + Vector3(0, -0.9, 0), Vector3.ONE), size = 1.5, life = maxf(c.dur, 0.5), out = 0.2, air = true})
			return true
		[0, 7]:
			_splinters(c.b)
			return true
		[1, 2]:    # Powershot: one huge arrow, the wind wound round it, grass laid flat behind
			var mid := kit.down((c.a + c.b) * 0.5)
			var fly := maxf(c.dur, 0.2)
			kit.mark(Kit.GUST, mid, Vector2(c.r, c.len * 0.5), c.yaw, {tint = LEAF_DARK, tint2 = Color(0.93, 1.0, 0.88), life = 0.95, grow = fly, out = 0.45})
			flown("arrow", c.a + up(1.4), c.b + up(1.4), fly, 3.2, {glow = 0.3})
			var dir := (c.b - c.a).normalized()
			for k in 2:
				flown("helix", c.a + up(1.4) - dir * (2.5 + k * 3.0), c.b + up(1.4) - dir * (2.5 + k * 3.0), fly, Vector3(c.r * (1.0 + 0.2 * k), c.r, 5.0), {look = Kit.RIBBON, tint = BREEZE, tint2 = Color.WHITE, spin = 0.0})
			kit.play(along_line("gustleaf", "leaf", c.len, 0.62, fly, func(l: Kit.Layout, k: int, z: float, t: float) -> void:
				l.add(Vector3((1.0 if k % 2 == 0 else -1.0) * l.f(0.3, 1.0), l.f(0.3, 1.5), z), l.tumble(l.f(0.55, 0.95)), t, 1.0, l.shade(Color.WHITE, 0.25))),
				mid, c.yaw, {move = Kit.FLOAT, p = v4(0.9, 0.3, 0.0, 1.4), pop = 0.06, tint = LEAF, tint2 = LEAF_DARK, life = 1.0, out = 0.3, reach = c.len})
			shake(c.a, 0.12)
			return true
		[2, 3]:    # Windrun: she is wrapped in a rising coil of wind and leaves
			var v := who(c.a, 0)
			for k in 2:
				kit.play(Kit.one("whirl"), c.a, k * PI, {look = Kit.RIBBON, move = Kit.FLOAT, p = v4(0.7), size = Vector3(1.5 - 0.3 * k, 2.8, 1.5 - 0.3 * k), spin = 9.0, tint = Color(0.42, 0.8, 0.55), tint2 = Color(0.96, 1.0, 0.95), life = 0.9, pop = 0.15, follow = v})
			kit.play(_leaves("run", 14, 1.3, 0.55, 0.8), c.a, 0.0, {move = Kit.SWIRL, p = v4(8.0, 1.6, 1.5, 4.0), tint = LEAF, tint2 = LEAF_DARK, life = 0.9, out = 0.25, follow = v})
			kit.mark(Kit.WIND, c.a, Vector2(2.0, 2.0), 0.0, {tint = LEAF_DARK, tint2 = BREEZE, life = 0.8, follow = v})
			return true
		[3, 4]:    # Focus Volley opens: the air turns round her (the field is its zone)
			kit.play(Kit.one("whirl"), c.a, 0.0, {look = Kit.RIBBON, move = Kit.FLOAT, p = v4(0.6), size = Vector3(1.4, 2.6, 1.4), spin = 10.0, tint = LEAF, tint2 = Color.WHITE, life = 0.6, pop = 0.15})
			return true
	return false

## Links from `a` to `b`, alternately on edge, each appearing as the front passes.
func _chain(a: Vector3, b: Vector3, life: float, secs: float) -> void:
	var len := a.distance_to(b)
	var snapped := span(len)
	kit.play(_links(snapped, secs), (a + b) * 0.5, 0.0, {move = Kit.FLOAT, p = v4(), pop = 0.04, basis = Kit.along(b - a, Vector3(1, 1, len / snapped)), life = life, out = 0.15, air = true, glow = 0.15, reach = len})

func _links(len: float, secs: float) -> MultiMesh:
	return along_line("chain:%d" % roundi(secs * 100.0), "link", len, 0.52, secs, func(l: Kit.Layout, k: int, z: float, t: float) -> void:
		l.add(Vector3(0, 0, z), Basis(Vector3.BACK, (k % 2) * PI * 0.5 + 0.4).scaled(Vector3.ONE * 0.8), t))

func _bites(len: float) -> MultiMesh:
	return along_line("biteline", "ice", len, 0.55, 0.1, func(l: Kit.Layout, k: int, z: float, t: float) -> void:
		l.add(Vector3(l.f(-0.25, 0.25), 0, z), Kit.leaning(0.0, 0.5, Vector3.ONE * l.f(0.8, 1.2), k * 1.3), t))

func warm() -> void:
	for m in range(1, SPANS + 1):
		_links(m, 0.12)
		_links(m, 0.0)
		_bites(m)

func _splinters(at: Vector3) -> void:
	glow(at + up(1.0), 2.2, Color(1.0, 0.95, 0.7), 0.12)
	thrown("leaf", at + up(0.8), 7, 0.4, 0.5, 0.8, 4.0, 4.0, {tint = LEAF, tint2 = LEAF_DARK, life = 0.6})

func _focus_volley(c: Cast) -> Variant:
	var out: Array = []
	out.append(kit.mark(Kit.WIND, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(0.5, 0.78, 0.36), tint2 = Color(0.95, 1.0, 0.84), life = INF_LIFE, grow = 0.25, rim = Color(Color.WHITE, 0.0)}))
	var slant := Vector3(-2.6, 9.0, -1.6)   # from where each arrow comes, over its resting place
	for k in 2:
		var loop := 0.85 + 0.35 * k
		var mm := Kit.cluster("volley:%d:%d" % [k, key(c.r)], "arrow", func(l: Kit.Layout) -> void:
			for i in 18:
				var d := (-slant + Vector3(l.f(-0.8, 0.8), 0, l.f(-0.8, 0.8))).normalized()
				l.add(l.spot(c.r * 0.93) - d * 1.0, Kit.along(d, Vector3(1.9, 1.9, 1.55) * l.f(0.9, 1.1), l.f(0, 3)), l.f(0.0, loop)))
		out.append(kit.play(mm, c.b, 0.0, {move = Kit.FALL, p = v4(0.13, slant.x, slant.z, slant.y), loop = loop, life = INF_LIFE, out = 0.14, tint2 = Color(0.8, 0.85, 0.7), glow = 0.55, reach = c.r + 3.0}))
	out.append(kit.play(_leaves("volley", 18, c.r * 0.9, 0.6, 0.95), c.b, 0.0, {move = Kit.SWIRL, p = v4(1.8, 0.5, 0.9, 3.0), loop = 1.6, life = INF_LIFE, pop = 0.2, out = 0.3, tint = LEAF, tint2 = LEAF_DARK, reach = c.r + 2.0, fluff = true}))
	return out

# ------------------------------------------------------------------ Svardan

## Lightning from a centre: n forks along the ground and into the air, out to r.
func _forks(at: Vector3, n: int, r: float, life: float) -> void:
	var mm := Kit.cluster("forks:%d:%d" % [n, key(r)], "bolt", func(l: Kit.Layout) -> void:
		for k in n:
			var a := TAU * (k + l.f(-0.25, 0.25)) / n
			l.add(up(0.35), Basis(Vector3.UP, a) * Basis(Vector3.RIGHT, -l.f(0.0, 0.5)) * Basis.from_scale(Vector3(2.4, 2.4, r * l.f(0.75, 1.0))), l.f(0.0, 0.06)))
	kit.play(mm, at, randf() * TAU, {look = Kit.LIGHT, move = Kit.FLOAT, p = v4(), tint = Color(0.3, 0.55, 1.0), tint2 = Color(0.92, 0.97, 1.0), r = v4(30), glow = 0.8, life = life, out = 0.1, reach = r + 1.0})

func _svardan(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 1]:    # Great Cleave: one long crescent of steel, gouging the turf it passes
			var v := who(c.a, 1)
			var yaw := v.yaw if v != null else c.yaw
			kit.mark(Kit.CLEAVE, c.a, Vector2(c.r, c.r), yaw, {tint = Color(0.5, 0.42, 0.34), tint2 = STEEL, life = 0.66, grow = 0.26, out = 0.3})
			kit.play(Kit.one("sweep"), c.a + up(1.25), yaw + PI, {look = Kit.BLADE, move = Kit.FLOAT, p = v4(), size = Vector3(c.r, 2.0, c.r), tint = Color(0.35, 0.52, 0.9), tint2 = Color.WHITE, r = v4(0.18, 0.75), life = 0.36, air = true, out = 0.01, reach = 1.5})
			kit.play(Kit.one("sweep"), c.a + up(0.75), yaw + PI - 0.12, {look = Kit.BLADE, move = Kit.FLOAT, p = v4(), size = Vector3(c.r * 0.82, 1.4, c.r * 0.82), tint = Color(0.6, 0.45, 0.2), tint2 = GILT, r = v4(0.16, 0.6), life = 0.3, air = true, out = 0.01, reach = 1.5})
			var mm := Kit.cluster("cleavesod:%d" % key(c.r), "rock", func(l: Kit.Layout) -> void:
				for k in 18:
					var a := TAU * (0.06 + 0.88 * k / 18.0) + PI
					l.add(Kit.out(a, c.r * 0.86, 0.1), l.tumble(l.f(0.35, 0.7)), 0.13 * k / 18.0, l.f(0.6, 1.1)))
			kit.play(mm, c.a, yaw, {move = Kit.BURST, p = v4(0.35, 4.5, 20, 9), tint = Color(0.55, 0.44, 0.32), life = 0.7, out = 0.2, reach = c.r + 3.0})
			return true
		[1, 2]:    # Warcry: his arms on the ground, a ring of kite shields locking up round him
			var v := who(c.a, 1)
			kit.mark(Kit.ARMS, c.a, Vector2(2.7, 2.7), 0.0, {tint = ROYAL, tint2 = GILT, life = 1.0, grow = 0.14, follow = v})
			var mm := Kit.cluster("shieldring", "shield", func(l: Kit.Layout) -> void:
				for k in 7:
					var a := TAU * k / 7.0
					l.add(Kit.out(a, 1.75, 0.05), Kit.leaning(a, 0.14, Vector3(1.75, 1.9, 1.75)), 0.025 * k))
			kit.play(mm, c.a, 0.2, {move = Kit.ERUPT, p = v4(0.1, 2.0), life = 0.95, out = 0.22, glow = 0.15, spin = 0.0, follow = v})
			glow(c.a + up(1.6), 4.0, Color(0.5, 0.65, 1.0), 0.16)
			return true
		[2, 3]:    # Storm Hammer leaves his hand (the maul is the missile)
			glow(c.a + up(1.7), 2.6, Color(0.5, 0.7, 1.0), 0.14)
			return true
		[2, 7]:    # ... and lands: forked lightning to the true edge, the maul standing in it
			var r := maxf(c.r, 1.5)
			kit.mark(Kit.STORM, c.b, Vector2(r, r), randf() * TAU, {tint = Color(0.25, 0.45, 0.95), tint2 = Color(0.9, 0.97, 1.0), life = 1.1, grow = 0.07, out = 0.5})
			_forks(c.b, 9, r, 0.26)
			kit.play(Kit.one("hammer"), c.b + Vector3(1.6, 2.5, 0), 0.0, {move = Kit.FALL, p = v4(0.05, 1.5, 0, 3.0), basis = Basis(Vector3.BACK, PI - 0.6), size = 2.5, life = 0.75, out = 0.15, glow = 0.2, air = true})
			kit.play(Kit.one("bolt"), c.b + up(9.0), 0.0, {look = Kit.LIGHT, move = Kit.FLOAT, p = v4(), basis = Basis(Vector3.RIGHT, PI * 0.5), size = Vector3(7, 7, 9), tint = Color(0.35, 0.6, 1.0), tint2 = Color.WHITE, glow = 0.8, r = v4(30), life = 0.16, air = true})
			thrown("rock", c.b, 10, 0.6, 0.4, 0.8, 5.0, 6.0, {tint = Color(0.5, 0.46, 0.46), life = 0.7})
			glow(c.b + up(1.0), 5.0, Color(0.55, 0.75, 1.0), 0.16)
			shake(c.b, 0.22)
			return true
		[3, 4]:    # God's Strength: a giant's sword driven down into his arms
			var v := who(c.a, 1)
			kit.mark(Kit.ARMS, c.a, Vector2(3.2, 3.2), 0.0, {tint = Color(0.75, 0.14, 0.1), tint2 = GILT, life = 1.1, grow = 0.1, delay = 0.08})
			kit.play(Kit.one("sword"), c.a + Vector3(0, 0.1, -0.7), 0.0, {move = Kit.FALL, p = v4(0.1, 0, 0, 5.0), size = Vector3(4.8, 5.2, 4.8), basis = Basis(Vector3.RIGHT, -0.12), tint = Color(1.0, 0.86, 0.6), tint2 = Color(0.9, 0.4, 0.2), glow = 0.45, life = 0.75, out = 0.12, air = true, reach = 3.0})
			_forks(c.a, 7, 3.4, 0.4)
			motes(c.a, 16, 1.6, Color(1.0, 0.5, 0.25), 0.9, 3.0, {follow = v})
			shake(c.a, 0.25)
			return true
	return false

# ------------------------------------------------------------------ Rylith

func _rylith(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 1]:    # Crystal Nova: a snowflake, its six arms tearing up out of the ground
			kit.mark(Kit.SNOWFLAKE, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(0.5, 0.78, 1.0), tint2 = SNOW, life = 1.15, grow = 0.09, out = 0.45})
			var mm := Kit.cluster("nova:%d" % key(c.r), "ice", func(l: Kit.Layout) -> void:
				l.add(Vector3.ZERO, Basis.from_scale(Vector3(3.2, 2.5, 3.2)))
				for k in 6:
					var a := TAU * k / 6.0
					for i in 4:
						var d: float = [0.26, 0.48, 0.69, 0.87][i]
						var h: float = [1.9, 1.75, 1.45, 1.05][i]
						l.add(Kit.out(a, d * c.r), Kit.leaning(a, 0.35 + 0.17 * i, Vector3(2.4 - 0.25 * i, h, 2.4 - 0.25 * i), k * 1.1), 0.02 + 0.022 * i)
					for s: float in [-1.0, 1.0]:
						l.add(Kit.out(a, 0.6 * c.r) + Kit.out(a + s * 0.9, 0.2 * c.r), Kit.leaning(a + s * 0.9, 0.85, Vector3(1.5, 0.95, 1.5)), 0.06))
			kit.play(mm, c.b, 0.0, {p = v4(0.07, 1.2), tint = ICE_LIT, tint2 = ICE_DIM, life = 0.62, out = 0.2, glow = 0.3, reach = c.r + 1.5})
			thrown("ice", c.b, 12, 0.8, 0.3, 0.55, c.r * 1.6, 5.0, {tint = ICE_LIT, tint2 = ICE_DIM, life = 0.6, fluff = true})
			glow(c.b + up(1.0), c.r * 1.5, Color(0.6, 0.85, 1.0), 0.14)
			return true
		[1, 2]:    # Arcane Mend: an ice lotus opens over the whole of its reach
			kit.mark(Kit.LOTUS, c.a, Vector2(c.r, c.r), 0.0, {tint = Color(0.45, 0.85, 0.92), tint2 = Color(0.94, 1.0, 1.0), life = 1.15, grow = 0.42, out = 0.5})
			_lotus(c.a, 2.5, 1.0)
			var mm := Kit.cluster("mendpetals:%d" % key(c.r), "petal", func(l: Kit.Layout) -> void:
				for k in 18:
					var a := TAU * k / 18.0
					l.add(Kit.out(a, c.r * (0.55 if k % 2 == 0 else 0.8), 0.1), Kit.leaning(a, 0.5, Vector3(1.6, 1.5, 1.6)), 0.12 + 0.12 * (k % 2)))
			kit.play(mm, c.a, 0.0, {look = Kit.GLASS, p = v4(0.16, 0.8), tint = Color(0.6, 0.95, 1.0), tint2 = Color.WHITE, life = 0.95, out = 0.3, reach = c.r + 1.0})
			motes(c.a, 26, c.r * 0.8, SNOW, 1.0, 2.2)
			return true
		[1, 5]:    # ... and a small one under each ally it mends
			_lotus(c.a, 1.1, 0.8)
			motes(c.a, 8, 0.7, Color(0.6, 1.0, 0.85), 0.8, 2.6)
			return true
		[2, 3]:    # Frostbite: frost races along the ground to its victim
			var far := maxf(c.len - 1.0, 1.0)
			kit.play(_bites(span(far)), kit.down((c.a + c.b) * 0.5), c.yaw, {size = Vector3(1, 1, far / span(far)), p = v4(0.05, 1.0), tint = ICE_LIT, tint2 = ICE_DIM, life = 0.45, out = 0.15, reach = c.len, glow = 0.25})
			return true
		[2, 20]:   # ... and shuts a cage of it round them
			kit.mark(Kit.FROSTBITE, c.b, Vector2(2.2, 2.2), 0.0, {tint = Color(0.45, 0.72, 1.0), tint2 = SNOW, life = 1.3, grow = 0.1, delay = 0.08})
			var mm := Kit.cluster("bitecage", "ice", func(l: Kit.Layout) -> void:
				for k in 8:
					var a := TAU * k / 8.0
					l.add(Kit.out(a, 1.35), Kit.leaning(a, -0.42, Vector3(2.1, 2.7 + 0.5 * (k % 2), 2.1), k), 0.015 * k))
			kit.play(mm, c.b, 0.0, {p = v4(0.06, 2.0), tint = ICE_LIT, tint2 = ICE_DIM, life = 1.0, out = 0.2, delay = 0.08, glow = 0.28})
			return true
		[3, 4]:
			_comet_falls(c)
			return true
	return false

func _lotus(at: Vector3, r: float, life: float) -> void:
	var mm := Kit.cluster("lotus:%d" % key(r), "petal", func(l: Kit.Layout) -> void:
		for ring in 2:
			for k in 7:
				var a := TAU * (k + 0.5 * ring) / 7.0
				var s := r * (0.95 if ring == 0 else 0.72)
				l.add(Kit.out(a, r * (0.42 if ring == 0 else 0.2), 0.1), Kit.leaning(a, 0.95 if ring == 0 else 0.4, Vector3.ONE * s), 0.06 * (1 - ring)))
	kit.play(mm, at, 0.0, {look = Kit.GLASS, p = v4(0.14, 1.0), tint = Color(0.55, 0.88, 1.0), tint2 = Color.WHITE, life = life, out = 0.25})

## Glacial Comet: its shadow swells and frost closes in as a mountain of ice comes down.
func _comet_falls(c: Cast) -> void:
	kit.mark(Kit.ICESHADOW, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(0.4, 0.68, 0.98), tint2 = SNOW, rim = c.rim, life = c.dur, grow = c.dur, out = 0.02, sim = true})
	var sky := c.b + Vector3(-8, 23, -6)
	var d := {look = Kit.RIBBON, tint = Color(0.35, 0.6, 0.95), tint2 = SNOW, sim = true}
	flown("berg", sky, c.b + up(1.2), c.dur, 2.2, {sim = true, basis = Basis(Vector3(1, 0, 1).normalized(), 0.35), fly = [sky, c.b + up(1.2), c.dur, 1.5], tint = ICE_LIT, tint2 = ICE_DIM, spin = 1.5, glow = 0.3})
	d["fly"] = [sky, c.b + up(1.2), c.dur, 1.5]
	flown("comet", sky, c.b, c.dur, Vector3(3.4, 3.4, 11.0), d)

func comet_lands(c: Cast) -> void:
	kit.mark(Kit.CRATER, c.b, Vector2(c.r, c.r), randf() * TAU, {tint = Color(0.45, 0.68, 0.92), tint2 = SNOW, life = 1.3, grow = 0.07, out = 0.5, clear = 0.45})
	kit.play(Kit.one("berg"), c.b + up(0.6), 0.0, {move = Kit.FALL, p = v4(0.01, 0, 0, 0.5), size = 2.6, basis = Basis(Vector3(1, 0, 1).normalized(), 0.35), tint = ICE_LIT, tint2 = ICE_DIM, life = 0.42, out = 0.14, glow = 0.3})
	# what it threw up: a broken crown of crags, higher towards the middle
	var mm := Kit.cluster("crags:%d" % key(c.r), "ice", func(l: Kit.Layout) -> void:
		for k in 17:
			var a := TAU * (k + l.f(-0.3, 0.3)) / 17.0
			var far := 0.5 + 0.38 * l.f(0.0, 1.0)
			var h := lerpf(3.4, 1.5, (far - 0.5) / 0.4) * l.f(0.8, 1.15)
			l.add(Kit.out(a, far * c.r, -0.1), Kit.leaning(a, l.f(0.45, 0.95), Vector3(h * 1.35, h, h * 1.1), l.f(0, 6)), 0.05 * far))
	kit.play(mm, c.b, randf() * TAU, {p = v4(0.06, 2.2), tint = ICE_LIT, tint2 = ICE_DIM, life = 0.7, out = 0.25, glow = 0.22, reach = c.r + 2.0})
	thrown("berg", c.b, 13, 1.4, 0.3, 0.65, c.r * 1.5, 9.0, {tint = ICE_LIT, tint2 = ICE_DIM, glow = 0.25, life = 0.95})
	smoke(c.b, 11, c.r * 0.85, 2.4, SNOW, Color(0.5, 0.66, 0.85), 0.7, 1.0)
	glow(c.b + up(1.5), c.r * 1.8, Color(0.75, 0.92, 1.0), 0.16)
	shake(c.b, 0.5)

# ------------------------------------------------------------------ Tor

func _slabs(name: String, at: Vector3, o: Dictionary, fill: Callable) -> void:
	var d := {p = v4(0.07, 1.0), tint = ROCK, tint2 = Color(0.4, 0.36, 0.36), life = 0.7, out = 0.25}
	d.merge(o, true)
	kit.play(Kit.cluster(name, "slab", fill), at, 0.0, d)

func _tor(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 7]:    # Avalanche: the rock face breaks over its victim
			kit.mark(Kit.QUAKE, c.b, Vector2(1.9, 1.9), 0.0, {tint = STONE, tint2 = MAGMA, life = 0.9, grow = 0.06})
			thrown("rock", c.b, 14, 0.7, 0.5, 1.1, 6.0, 7.0, {tint = ROCK, life = 0.85})
			smoke(c.b, 6, 1.5, 1.7, DUST, DUST_DARK, 0.7)
			shake(c.b, 0.2)
			return true
		[1, 18]:   # Craggy Exterior: slabs snap up and lock over him, magma between them
			var v := who(c.a, 3)
			kit.mark(Kit.QUAKE, c.b, Vector2(2.3, 2.3), 0.0, {tint = STONE, tint2 = MAGMA, life = 0.9, grow = 0.08})
			_slabs("armour", c.b, {life = 0.85, follow = v, glow = 0.05}, func(l: Kit.Layout) -> void:
				for ring in 2:
					for k in 6:
						var a := TAU * (k + 0.5 * ring) / 6.0
						l.add(Kit.out(a, 1.45 - 0.3 * ring, 0.8 + 1.5 * ring), Kit.leaning(a, 1.25 - 0.45 * ring, Vector3(1.7, 1.5, 1.7), k), 0.05 * ring + 0.01 * k))
			motes(c.b, 12, 1.3, MAGMA, 0.7, 2.5)
			return true
		[2, 18]:   # Aftershock: ring after ring of paving tips up and away from his fists
			kit.mark(Kit.QUAKE, c.b, Vector2(c.r, c.r), 0.0, {tint = STONE, tint2 = MAGMA, life = 1.0, grow = 0.14, out = 0.4, clear = 0.48})
			_slabs("after:%d" % key(c.r), c.b, {life = 0.6, reach = c.r + 1.5}, func(l: Kit.Layout) -> void:
				for ring in 3:
					var n: int = [5, 9, 14][ring]
					for k in n:
						var a := TAU * (k + 0.3 * ring) / n
						var s: float = [1.7, 1.9, 2.1][ring]
						l.add(Kit.out(a, c.r * [0.26, 0.55, 0.86][ring], 0.3), Kit.leaning(a, -0.85 - 0.15 * ring, Vector3(s, s * 0.9, s), l.f(-0.3, 0.3)), 0.06 * ring, 1.0, l.shade(Color.WHITE)))
			smoke(c.b, 12, c.r * 0.95, 1.7, DUST, DUST_DARK, 0.65, 0.8, {delay = 0.1})
			shake(c.b, 0.3)
			return true
		[3, 18]:
			if c.r > 3.0:   # Landslide begins (the churning ground is its zone)
				thrown("rock", c.b, 16, 2.5, 0.6, 1.2, 6.0, 8.0, {tint = ROCK, life = 0.9})
				shake(c.b, 0.35)
			else:           # it has someone: stone teeth shut on them
				var mm := Kit.cluster("teeth", "tusk", func(l: Kit.Layout) -> void:
					for k in 7:
						var a := TAU * k / 7.0
						l.add(Kit.out(a, 1.6), Kit.leaning(a + PI, 0.2, Vector3(2.0, 2.3, 2.0)), 0.01 * k))
				kit.play(mm, c.b, 0.0, {p = v4(0.06, 2.0), tint = Color(0.66, 0.52, 0.4), tint2 = Color(0.34, 0.26, 0.2), life = 0.9, out = 0.2})
				shake(c.b, 0.15)
			return true
	return false

## Landslide: the ground itself slides and grinds, whole plates riding up over each other.
func _landslide(c: Cast) -> Variant:
	var out: Array = []
	out.append(kit.mark(Kit.CHURN, c.b, Vector2(c.r, c.r), 0.0, {tint = STONE, tint2 = MAGMA, life = INF_LIFE, grow = 0.25, seed = 2.0}))
	for s in 2:
		var mm := Kit.cluster("grind:%d:%d" % [s, key(c.r)], "slab", func(l: Kit.Layout) -> void:
			for k in 15:
				var p := l.spot(c.r * 0.84)
				l.add(p + up(0.15), Basis(Vector3.UP, l.f(0, TAU)) * Basis(Vector3.RIGHT, l.f(0.35, 1.0)) * Basis.from_scale(Vector3.ONE * l.f(1.6, 2.6)), l.f(0.0, 0.9), 1.0, l.shade(Color.WHITE, 0.2)))
		out.append(kit.play(mm, c.b, 0.0, {move = Kit.SWIRL, p = v4(0.5 if s == 0 else -0.5, 0.0, 1.06, 0.0), loop = 0.95, pop = 0.2, life = INF_LIFE, out = 0.25, tint = ROCK, tint2 = Color(0.4, 0.36, 0.36), reach = c.r + 1.0}))
	var rocks := Kit.cluster("jump:%d" % key(c.r), "rock", func(l: Kit.Layout) -> void:
		for k in 16:
			l.add(l.spot(c.r * 0.85), l.tumble(l.f(0.5, 1.0)), l.f(0.0, 0.8), l.f(0.7, 1.1)))
	out.append(kit.play(rocks, c.b, 0.0, {move = Kit.BURST, p = v4(0.1, 5.5, 18, 8), loop = 0.8, life = INF_LIFE, out = 0.15, tint = ROCK, reach = c.r + 2.0}))
	return out

# ------------------------------------------------------------------ Mortessa

func _mortessa(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 14], [3, 14]:   # she goes: violet smoke folding in on itself
			var mm := Kit.cluster("vanish", "puff", func(l: Kit.Layout) -> void:
				for k in 10:
					l.add(Kit.out(TAU * k / 10.0, l.f(0.45, 1.0), l.f(0.3, 2.4)), Basis.from_scale(Vector3.ONE * l.f(1.8, 2.5)), l.f(0.0, 0.1)))
			kit.play(mm, c.b, 0.0, {look = Kit.SMOKE, move = Kit.GATHER, p = v4(0.4, 1.2, 0.85, 1.0), pop = 0.06, tint = VIOLET.darkened(0.25), tint2 = PLUM.darkened(0.35), life = 0.45})
			return true
		[0, 21], [3, 21]:   # a smear of shadow to where she stands now, and the cuts
			kit.play(Kit.one("beam"), c.a + up(1.1), c.yaw, {look = Kit.RIBBON, move = Kit.FLOAT, p = v4(), basis = Kit.along(c.b - c.a, Vector3.ONE, 0.9), size = Vector3(1.3, 1.0, c.len), tint = PLUM, tint2 = VIOLET, r = v4(0.16, 0.7), life = 0.34, air = true, reach = c.len})
			if c.slot == 0:
				cross_cut(c.b + up(1.2), 1.9, VIOLET, Color(0.96, 0.9, 1.0), 0.05)
				kit.mark(Kit.CUT, c.b, Vector2(1.7, 1.7), c.yaw, {tint = VIOLET, tint2 = Color(0.95, 0.9, 1.0), r = v4(1), life = 0.6, grow = 0.08})
			return true
		[1, 2]:
			return true    # Stifling Dagger: the knife is the missile
		[1, 17]:   # it sticks in its victim, smoke leaking from the wound
			kit.play(Kit.one("dagger"), c.b + up(1.5), 0.0, {move = Kit.FALL, p = v4(0.03, 0, 0, 0.6), basis = Kit.along(Vector3(0.4, -1.0, 0.25), Vector3.ONE), size = 1.9, life = 0.6, out = 0.12, glow = 0.3, air = true})
			smoke(c.b + up(0.8), 5, 0.7, 1.1, VIOLET, PLUM, 0.6, 1.4)
			return true
		[2, 17]:   # Venom Edge: both knives crossed before her, dripping
			var v := who(c.b, 4)
			var mm := Kit.cluster("venomblades", "dagger", func(l: Kit.Layout) -> void:
				for s: float in [-1.0, 1.0]:
					l.add(Vector3(s * 0.85, -0.65, 0.05 * s), Basis(Vector3.BACK, s * 0.7) * Basis(Vector3.RIGHT, -PI * 0.5) * Basis.from_scale(Vector3(1.25, 2.0, 2.2)), 0.0))
			kit.play(mm, c.b + up(3.7), 0.0, {move = Kit.FLOAT, p = v4(0.15), basis = FACE, pop = 0.1, tint = Color(0.8, 1.0, 0.6), tint2 = Color(0.35, 0.6, 0.25), glow = 0.25, life = 0.8, out = 0.15, air = true})
			motes(c.b + up(2.2), 12, 1.0, Defs.POISON_C, 0.7, -3.5, {follow = v})
			return true
		[3, 15]:   # Deathmark: everything snaps to one point, then the cuts
			deathmark(c.b)
			return true
	return false

func deathmark(at: Vector3) -> void:
	var mm := Kit.cluster("implode", "dagger", func(l: Kit.Layout) -> void:
		for k in 10:
			var a := TAU * k / 10.0
			l.add(Kit.out(a, 3.2, 0.4 + 0.5 * (k % 3)), Kit.along(-Kit.out(a, 1.0) + up(0.15), Vector3.ONE * 1.5), 0.0))
	kit.play(mm, at, 0.0, {move = Kit.GATHER, p = v4(0.15, 1.1, 1.0, 1.0), tint = Color(0.95, 0.2, 0.28), tint2 = Color(0.45, 0.05, 0.12), glow = 0.4, life = 0.15, out = 0.01})
	cross_cut(at + up(1.2), 3.0, Color(0.75, 0.05, 0.12), Color(1.0, 0.85, 0.85), 0.13, 0.34)
	kit.mark(Kit.CUT, at, Vector2(2.7, 2.7), 0.0, {tint = Defs.BLOOD_C, tint2 = Color(1.0, 0.8, 0.8), r = v4(1), life = 0.9, grow = 0.07, delay = 0.13})
	thrown("drop", at + up(0.8), 10, 0.4, 0.5, 0.9, 5.0, 4.0, {tint = Defs.BLOOD_C, tint2 = Color(0.4, 0.02, 0.05), life = 0.6, delay = 0.13})
	shake(at, 0.14)

# ------------------------------------------------------------------ Embra

func _flames(name: String, at: Vector3, o: Dictionary, fill: Callable) -> Variant:
	var d := {look = Kit.FLAME, p = v4(0.09, 0.0), tint = FIRE, tint2 = GOLDEN, life = 0.55, out = 0.2}
	d.merge(o, true)
	return kit.play(Kit.cluster(name, "flame", fill), at, 0.0, d)

func _embers(at: Vector3, n: int, r0: float, speed: float, lift: float) -> void:
	thrown("rock", at, n, r0, 0.22, 0.45, speed, lift, {tint = Color(1.0, 0.45, 0.12), tint2 = Color(0.7, 0.1, 0.02), glow = 1.6, life = 0.8, fluff = true})

func _embra(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 10]:   # Dragonfire breaks like a splash: tongues flung out from the middle
			kit.mark(Kit.SPLASH, c.b, Vector2(c.r, c.r), randf() * TAU, {tint = FIRE, tint2 = GOLDEN, life = 1.8, grow = 0.08, out = 0.7})
			_flames("crown:%d" % key(c.r), c.b, {life = 0.5, reach = c.r + 2.0}, func(l: Kit.Layout) -> void:
				for k in 9:
					var a := TAU * k / 9.0
					for i in 2:
						var d := 0.28 + 0.4 * i
						l.add(Kit.out(a + 0.2 * i, d * c.r, 0.0), Kit.leaning(a + 0.2 * i, 0.55 + 0.45 * i, Vector3(2.0 - 0.3 * i, 3.4 - 0.7 * i, 1.0)), 0.035 * i))
			_embers(c.b, 12, 0.7, c.r * 1.5, 8.0)
			smoke(c.b, 6, c.r * 0.5, 2.0, ASH, SOOT, 0.8, 2.4, {delay = 0.22})
			glow(c.b + up(1.0), c.r * 1.4, Color(1.0, 0.6, 0.2), 0.12)
			shake(c.b, 0.25)
			return true
		[1, 10]:   # Ignite catches (what burns is its zone)
			_flames("catch:%d" % key(c.r), c.b, {life = 0.4, reach = c.r + 1.0}, func(l: Kit.Layout) -> void:
				for k in 20:
					l.add(Kit.out(TAU * k / 20.0, c.r * 0.9), Basis.from_scale(Vector3(1.3, 1.9, 1.0)), 0.012 * k))
			return true
		[2, 3]:    # Light Strike Array: she lifts her hand (the sun below is the warning)
			_flames("handfire", c.a + up(1.9), {life = 0.35, air = true}, func(l: Kit.Layout) -> void:
				for k in 3:
					l.add(Vector3((k - 1) * 0.25, 0, 0), Basis(Vector3.BACK, (1 - k) * 0.4) * Basis.from_scale(Vector3(0.9, 1.5, 1.0)), 0.03 * k))
			return true
		[2, 16]:
			kit.mark(Kit.SUNRAY, c.b, Vector2(c.r, c.r), 0.0, {tint = FIRE, tint2 = GOLDEN, rim = c.rim, life = c.dur, grow = c.dur, out = 0.02, sim = true})
			return true
		[2, 10]:   # ... and one pillar of fire stands up through it
			kit.mark(Kit.SUNRAY, c.b, Vector2(c.r, c.r), 0.0, {tint = FIRE, tint2 = GOLDEN, life = 0.7, grow = 0.01, out = 0.5})
			kit.play(Kit.one("column"), c.b, 0.0, {look = Kit.COLUMN, p = v4(0.09, 0.0), size = Vector3(c.r * 0.46, 11.0, c.r * 0.46), tint = FIRE, tint2 = GOLDEN, r = v4(3.0, 4.2), life = 0.5, out = 0.12, reach = c.r})
			_flames("pillarfoot:%d" % key(c.r), c.b, {life = 0.5}, func(l: Kit.Layout) -> void:
				for k in 12:
					var a := TAU * k / 12.0
					l.add(Kit.out(a, c.r * (0.55 if k % 2 == 0 else 0.82)), Kit.leaning(a, -0.25, Vector3(1.3, 2.3 if k % 2 == 0 else 1.5, 1.0)), 0.02))
			_embers(c.b, 10, 0.6, 3.5, 12.0)
			glow(c.b + up(2.0), c.r * 2.0, Color(1.0, 0.7, 0.25), 0.14)
			shake(c.b, 0.3)
			return true
		[3, 10]:   # Inferno: a wall of flame rolls out to the edge and leaves the ground black
			var secs := 0.42
			kit.mark(Kit.FIREWAVE, c.b, Vector2(c.r, c.r), 0.0, {tint = FIRE, tint2 = GOLDEN, life = 1.7, grow = secs, out = 0.6})
			for row in 2:
				var n := 46 - 14 * row
				_flames("wall:%d:%d" % [row, key(c.r)], c.b, {move = Kit.SHOOT, p = v4(secs, 0, 0, 0.1), life = 0.78 - 0.1 * row, out = 0.28, pop = 0.06, reach = c.r + 1.0}, func(l: Kit.Layout) -> void:
					for k in n:
						var a := TAU * (k + 0.5 * row) / n
						l.add(Kit.out(a, c.r * (0.965 - 0.12 * row)), Kit.leaning(a, 0.22, Vector3(2.5 - 0.5 * row, (3.6 - 1.2 * row) * l.f(0.8, 1.15), 1.0)), 0.0))
			_embers(c.b, 16, 1.5, c.r * 1.2, 7.0)
			glow(c.b + up(1.2), 7.0, Color(1.0, 0.6, 0.2), 0.16)
			shake(c.b, 0.4)
			return true
	return false

## Ignite: a low carpet of living flame drawn round a small whirl of fire at its heart.
func _ignite(c: Cast, _follow: Node3D) -> Variant:
	var out: Array = []
	out.append(kit.mark(Kit.CARPET, c.b, Vector2(c.r, c.r), 0.0, {tint = FIRE, tint2 = GOLDEN, life = INF_LIFE, grow = 0.3}))
	out.append(_flames("carpet:%d" % key(c.r), c.b, {move = Kit.SWIRL, p = v4(0.9, 0.0, 0.72, 0.0), loop = 0.9, life = INF_LIFE, pop = 0.2, out = 0.4, reach = c.r + 1.0}, func(l: Kit.Layout) -> void:
		for k in 34:
			var p := l.spot(c.r * 0.95)
			l.add(p, Basis.from_scale(Vector3(1.15, l.f(0.9, 1.5), 1.0)), l.f(0.0, 0.9), 1.0, Color.WHITE)))
	for k in 2:
		out.append(kit.play(Kit.one("whirl"), c.b, k * PI, {look = Kit.COLUMN, move = Kit.FLOAT, p = v4(), size = Vector3(1.5, 3.4, 1.5), spin = 6.0, tint = FIRE, tint2 = GOLDEN, r = v4(2.0, 2.4), life = INF_LIFE, pop = 0.3}))
	return out
