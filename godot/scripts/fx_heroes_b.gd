extends "res://scripts/fx_spells.gd"
## Sylvarch (growth), Mogrul (iron and blood), Malvessa (bone, skulls, ghost fire),
## Kardun (brass, powder, black smoke), Shendra (feathers, talons, sound).

const GREEN := Color(0.5, 0.8, 0.3)
const GREEN_DARK := Color(0.2, 0.36, 0.14)
const BLOSSOM := Color(1.0, 0.86, 0.72)
const BARK := Color(0.72, 0.55, 0.36)
const IRON := Color(0.78, 0.76, 0.8)
const STEEL_LIT := Color(0.94, 0.97, 1.0)
const STEEL_DIM := Color(0.36, 0.37, 0.46)
const BLOOD := Color(0.86, 0.14, 0.1)
const BONE := Color(0.96, 0.92, 0.8)
const FIRE_GREEN := Color(0.16, 0.8, 0.34)
const HEX := Color(0.2, 0.84, 0.36)
const BRASS := Color(1.0, 0.8, 0.46)
const TRACER := Color(1.0, 0.86, 0.42)
const POWDER := Color(0.46, 0.42, 0.4)
const SOOT := Color(0.09, 0.08, 0.09)
const STEAM := Color(0.92, 0.92, 0.9)
const SAFFRON := Color(1.0, 0.74, 0.28)
const STORM_GREY := Color(0.62, 0.7, 0.86)
const DUSK := Color(0.36, 0.3, 0.52)

func cast(c: Cast) -> bool:
	match c.hero:
		6: return _sylvarch(c)
		7: return _mogrul(c)
		8: return _malvessa(c)
		9: return _kardun(c)
		10: return _shendra(c)
	return false

func zone(kind: int, c: Cast, _left: float, follow: Node3D) -> Variant:
	match [c.hero, kind]:
		[6, 11]: return _living_grove(c, follow)
		[7, 22]: return _counter_helix(c, follow)
		[8, 19]: return _wraith_swarm(c, follow)
		[9, 23]: return _shrapnel(c)
	return null

func missile(kind: int, hero: int, root: Node3D) -> bool:
	match [hero, kind]:
		[8, 19]:   # Soul Drain: a howling skull, its jaw full of ghost fire
			facing(root, "skull", 2.2, {tint = BONE, glow = 0.25})
			body(root, "comet", Vector3(0, 0, 0.2), Basis.from_scale(Vector3(1.9, 1.9, 3.4)), {look = Kit.RIBBON, tint = Color(0.1, 0.55, 0.22), tint2 = Color(0.8, 1.0, 0.7)})
			return true
		[9, 10]:   # Clockwork Grenade: a cage of cogs round a lit fuse
			var spin := Node3D.new()
			spin.set_meta("turns", Vector3(9.0, 3.0, 0))
			root.add_child(spin)
			for k in 3:
				body(spin, "gear", Vector3.ZERO, Basis.from_euler(Vector3(0, k * PI / 3.0, k * 0.5)).scaled(Vector3(1.3, 1.3, 1.6)), {tint = BRASS})
			body(root, "puff", Vector3.ZERO, Basis.from_scale(Vector3.ONE * 1.6), {look = Kit.GLOW, tint = Color(1.0, 0.55, 0.2)})
			for k in 2:
				body(root, "puff", Vector3(0, 0.1, -0.7 - 0.6 * k), Basis.from_scale(Vector3.ONE * (0.8 - 0.15 * k)), {look = Kit.SMOKE, tint = STEAM, tint2 = POWDER})
			root.set_meta("lob", 1.3)
			return true
		[10, 7]:   # Magic Missile: a fist of three saffron feathers
			for k in 3:
				body(root, "feather", Vector3((k - 1) * 0.28, 0.1 * absf(k - 1), -0.25 * absf(k - 1)), Basis(Vector3.UP, (1 - k) * -0.22).scaled(Vector3(1.9, 1.5, 1.7)), {tint = SAFFRON, tint2 = Color(0.8, 0.4, 0.15), glow = 0.5})
			body(root, "comet", Vector3(0, 0, 0.3), Basis.from_scale(Vector3(0.8, 0.8, 2.8)), {look = Kit.RIBBON, tint = DUSK, tint2 = Color(1.0, 0.9, 0.6)})
			return true
	return false

# ------------------------------------------------------------------ Sylvarch

func _petal_rain(at: Vector3, n: int, r: float, o := {}) -> Variant:
	var mm := Kit.cluster("petalfall:%d:%d" % [n, key(r)], "petal", func(l: Kit.Layout) -> void:
		for k in n:
			l.add(l.spot(r) + up(l.f(0.5, 2.6)), l.tumble(l.f(0.35, 0.6)), l.f(0.0, 1.4), 1.0, l.shade(Color.WHITE)))
	var d := {move = Kit.FLOAT, p = v4(0.5, 0.25, 0.3, 1.6), tint = BLOSSOM, tint2 = Color(0.85, 0.5, 0.45), pop = 0.15, life = 1.0, out = 0.3, reach = r + 2.0, fluff = true}
	d.merge(o, true)
	return kit.play(mm, at, 0.0, d)

func _racing(len: float) -> MultiMesh:
	return along_line("rootrace", "root", len, 1.5, 0.14, func(l: Kit.Layout, k: int, z: float, t: float) -> void:
		l.add(Vector3(0.25 * (1.0 if k % 2 == 0 else -1.0), -0.1, z - 0.85), Basis(Vector3.UP, 0.18 * (1.0 if k % 2 == 0 else -1.0)).scaled(Vector3(1.7, 1.7, 1.8)), t))

func warm() -> void:
	for m in range(1, SPANS + 1):
		_racing(m)

func _sylvarch(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 8]:    # Sprout: roots dive and leap along the ground, then leaves shut on it
			if c.len > 1.0:
				kit.play(_racing(span(c.len)), kit.down((c.a + c.b) * 0.5), c.yaw, {size = Vector3(1, 1, c.len / span(c.len)), p = v4(0.07, 0.8), tint = BARK, life = 0.65, out = 0.2, reach = c.len})
			_bud(c.b, 1.0, 0.12)
			return true
		[1, 11]:   # Living Grove: blossom thrown up as it takes root (the grove is its zone)
			_petal_rain(c.a, 24, c.r * 0.8)
			return true
		[2, 12]:   # Nature's Call: saplings shoulder up out of a ring of leaves
			kit.mark(Kit.LEAFRING, c.b, Vector2(2.1, 2.1), randf() * TAU, {tint = GREEN, tint2 = Color(0.85, 0.95, 0.5), life = 1.1, grow = 0.2, out = 0.35})
			var mm := Kit.cluster("saplings", "tendril", func(l: Kit.Layout) -> void:
				for k in 5:
					var a := TAU * k / 5.0
					l.add(Kit.out(a, 1.0), Kit.leaning(a, 0.15, Vector3(2.6, 2.4 + 0.5 * (k % 2), 2.6), k), 0.04 * k))
			kit.play(mm, c.b, 0.0, {p = v4(0.2, 2.2), tint = Color(0.85, 1.0, 0.7), tint2 = GREEN_DARK, life = 1.0, out = 0.3})
			thrown("leaf", c.b, 12, 0.7, 0.6, 0.9, 3.0, 6.0, {tint = GREEN, tint2 = GREEN_DARK, life = 0.9})
			return true
		[3, 11]:   # Overgrowth: bramble heaves up over everything, outward from him
			# the floor is dark, so the briar stands out on it; its middle goes first, and units show
			kit.mark(Kit.THICKET, c.a, Vector2(c.r, c.r), 0.0, {tint = Color(0.32, 0.55, 0.2), tint2 = Color(0.85, 0.95, 0.55), life = 1.15, grow = 0.3, out = 0.35, clear = 0.62})
			for ring in 2:
				var inner := ring == 0
				var fits := func(p: Vector3) -> bool: return (p.length() < c.r * 0.6) == inner
				var name := "%d:%d" % [ring, key(c.r)]
				var life := 0.46 if inner else 0.95
				var canes := Kit.cluster("thicket:" + name, "cane", func(l: Kit.Layout) -> void:
					for k in 26:
						var p := Kit.out(TAU * k * 0.382, c.r * sqrt((k + 0.8) / 26.0) * 0.92)
						if fits.call(p):
							l.add(p, Basis(Vector3.UP, l.f(0, TAU)).scaled(Vector3(3.6, 3.4, 3.8) * l.f(0.8, 1.15)), 0.26 * p.length() / c.r, 1.0, l.shade(Color.WHITE)))
				kit.play(canes, c.a, 0.0, {p = v4(0.1, 2.0), tint = Color.WHITE, tint2 = Color(0.4, 0.42, 0.3), life = life, out = 0.18, reach = c.r + 3.0})
				# rosettes of broad leaves the briar grows out of, and bare thorns as tall as a man
				var bush := Kit.cluster("thicketleaf:" + name, "leaf", func(l: Kit.Layout) -> void:
					for k in 17:
						var p := Kit.out(TAU * (k * 0.382 + 0.2), c.r * sqrt((k + 0.5) / 17.0) * 0.9)
						if not fits.call(p):
							continue
						for q in 4:
							var a := TAU * (q + l.f(-0.2, 0.2)) / 4.0 + k
							l.add(p + Kit.out(a, 0.2), Basis(Vector3.UP, a) * Basis(Vector3.RIGHT, -l.f(0.5, 0.95)) * Basis.from_scale(Vector3(3.0, 2.4, 2.5) * l.f(0.8, 1.1)), 0.26 * p.length() / c.r + 0.02 * q, 1.0, l.shade(Color.WHITE, 0.22)))
				kit.play(bush, c.a, 0.0, {p = v4(0.12, 1.5), tint = GREEN, tint2 = GREEN_DARK, life = life, out = 0.18, reach = c.r + 3.0})
				var thorns := Kit.cluster("thicketthorn:" + name, "tusk", func(l: Kit.Layout) -> void:
					for k in 16:
						var p := Kit.out(TAU * (k * 0.382 + 0.55), c.r * sqrt((k + 1.0) / 16.0) * 0.9)
						if fits.call(p):
							l.add(p, Kit.leaning(l.f(0, TAU), l.f(0.1, 0.4), Vector3(1.5, l.f(2.0, 3.0), 1.5)), 0.05 + 0.26 * p.length() / c.r))
				kit.play(thorns, c.a, 0.0, {p = v4(0.07, 3.0), tint = Color(0.72, 0.46, 0.34), tint2 = Color(0.3, 0.2, 0.16), life = life, out = 0.18, reach = c.r + 3.0})
			shake(c.a, 0.2)
			return true
		[3, 8]:    # ... and binds everyone in it
			var mm := Kit.cluster("briarknot", "cane", func(l: Kit.Layout) -> void:
				for k in 5:
					var a := TAU * k / 5.0
					l.add(Kit.out(a, 1.5), Basis(Vector3.UP, a + PI + 0.35).scaled(Vector3(2.2, 2.4, 2.9)), 0.03 * k))
			kit.play(mm, c.b, 0.0, {p = v4(0.1, 2.0), tint = Color(1.0, 0.98, 0.8), life = 1.2, out = 0.3})
			return true
	return false

## Big leaves standing round a spot and folding shut on it.
func _bud(at: Vector3, size: float, delay: float) -> void:
	kit.mark(Kit.LEAFRING, at, Vector2(2.2, 2.2) * size, randf() * TAU, {tint = GREEN, tint2 = Color(0.8, 0.95, 0.45), life = 1.3, grow = 0.14, out = 0.35, delay = delay})
	var mm := Kit.cluster("bud", "leaf", func(l: Kit.Layout) -> void:
		for k in 8:
			var a := TAU * k / 8.0
			# a leaf lies along +z: stand it up and lean it in over the middle
			l.add(Kit.out(a, 1.25), Basis(Vector3.UP, a) * Basis(Vector3.RIGHT, -PI * 0.5 - 0.38) * Basis.from_scale(Vector3(3.0, 2.6, 2.7 + 0.4 * (k % 2))), 0.015 * k, 1.0, l.shade(Color.WHITE)))
	kit.play(mm, at, 0.0, {move = Kit.FLOAT, p = v4(), pop = 0.14, tint = GREEN, tint2 = GREEN_DARK, life = 1.0, out = 0.25, size = size, delay = delay})

## Living Grove: vines wind out over the ground and flower on its edge; it walks with him.
func _living_grove(c: Cast, follow: Node3D) -> Variant:
	var out: Array = []
	out.append(kit.mark(Kit.VINES, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(GREEN, 0.82), tint2 = Color(0.86, 0.96, 0.5), life = INF_LIFE, grow = 0.8, follow = follow}))
	var ring := Kit.cluster("grovering:%d" % key(c.r), "tendril", func(l: Kit.Layout) -> void:
		for k in 12:
			var a := TAU * (k + 0.5) / 12.0
			l.add(Kit.out(a, c.r * 0.93), Kit.leaning(a, 0.1, Vector3(2.4, l.f(1.9, 2.6), 2.4), l.f(0, 6)), 0.55 + 0.02 * k))
	out.append(kit.play(ring, c.b, 0.0, {p = v4(0.35, 1.0), tint = Color(0.85, 1.0, 0.7), tint2 = GREEN_DARK, life = INF_LIFE, follow = follow, reach = c.r + 1.0}))
	var buds := Kit.cluster("groveflowers:%d" % key(c.r), "flower", func(l: Kit.Layout) -> void:
		for k in 12:
			l.add(Kit.out(TAU * k / 12.0, c.r * 0.925, 0.25), Basis(Vector3.UP, l.f(0, 6)) * Basis(Vector3.RIGHT, 0.35) * Basis.from_scale(Vector3.ONE * 1.7), 0.7 + 0.02 * k)
		for k in 7:
			l.add(Kit.out(TAU * k / 7.0, c.r * 0.5, 0.15), Basis(Vector3.UP, l.f(0, 6)) * Basis(Vector3.RIGHT, 0.3) * Basis.from_scale(Vector3.ONE * 1.3), 0.45 + 0.02 * k))
	out.append(kit.play(buds, c.b, 0.0, {move = Kit.FLOAT, p = v4(), pop = 0.25, tint = BLOSSOM, tint2 = Color(0.8, 0.55, 0.5), life = INF_LIFE, follow = follow, reach = c.r + 1.0}))
	out.append(_petal_rain(c.b, 20, c.r * 0.85, {loop = 2.4, life = INF_LIFE, follow = follow}))
	return out

# ------------------------------------------------------------------ Mogrul

func _mogrul(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[1, 2]:    # Battle Fervor: he beats his axes together over his head
			var v := who(c.a, 7)
			for s: float in [-1.0, 1.0]:
				kit.play(Kit.one("axe"), c.a + up(3.3), 0.0, {move = Kit.FALL, p = v4(0.1, s * 1.6, 0, 0.4), basis = FACE * Basis(Vector3.BACK, s * 0.75), size = 1.8, tint = STEEL_LIT, tint2 = STEEL_DIM, life = 0.6, out = 0.15, air = true, follow = null})
			thrown("bolt", c.a + up(4.1), 9, 0.3, 0.5, 0.9, 6.0, 3.0, {look = Kit.LIGHT, tint = Color(1.0, 0.45, 0.15), tint2 = Color(1.0, 0.95, 0.75), life = 0.3, delay = 0.1, air = true})
			motes(c.a, 14, 1.1, BLOOD, 0.8, 3.0, {follow = v})
			return true
		[2, 3]:    # Berserker's Call: iron teeth snap inward from the true edge
			kit.mark(Kit.JAWS, c.a, Vector2(c.r, c.r), 0.0, {tint = BLOOD, tint2 = Color(1.0, 0.82, 0.7), life = 0.95, grow = 0.16, out = 0.4})
			var mm := Kit.cluster("jaws:%d" % key(c.r), "tooth", func(l: Kit.Layout) -> void:
				for k in 16:
					var a := TAU * k / 16.0
					var s := 2.5 if k % 2 == 0 else 1.7
					l.add(Kit.out(a, c.r * 0.97, 0.45), Kit.along(-Kit.out(a, 1.0) + up(0.12), Vector3(s, s, s)), 0.0))
			kit.play(mm, c.a, 0.0, {move = Kit.GATHER, p = v4(0.2, 0.5, 0.42, 0.0), tint = Color(1.0, 0.9, 0.86), tint2 = Color(0.45, 0.16, 0.14), life = 0.5, out = 0.16, glow = 0.1, reach = c.r + 1.0})
			shake(c.a, 0.3)
			return true
		[3, 4]:    # Culling Blade: one huge axe, straight down
			# flat to the eye: it swings over the top from the left, its bit on the victim
			var size := 4.6
			var haft := FACE * Vector3(sin(2.0), cos(2.0), 0)
			var grip := c.b + up(1.2) + FACE * Vector3(0, 1.35, 0) - haft * 0.72 * size
			kit.play(Kit.one("axe"), grip, 0.0, {move = Kit.FALL, p = v4(0.07, -1.2, 0.0, 4.0), basis = FACE * Basis(Vector3.BACK, -2.0), size = size, tint = STEEL_LIT, tint2 = STEEL_DIM, life = 0.46, out = 0.03, glow = 0.15, air = true, reach = 1.5})
			kit.play(Kit.one("slash"), grip, 0.0, {look = Kit.BLADE, move = Kit.FLOAT, p = v4(), basis = FACE * Basis(Vector3.BACK, -0.72), size = size * 1.04, tint = Color(0.8, 0.1, 0.06), tint2 = Color(1.0, 0.92, 0.86), r = v4(0.08, 1.0), life = 0.28, out = 0.01, air = true, reach = 1.5})
			kit.mark(Kit.CUT, c.b, Vector2(2.4, 3.2), c.yaw, {tint = BLOOD, tint2 = Color(1.0, 0.75, 0.6), life = 1.1, grow = 0.06, out = 0.4, delay = 0.06})
			thrown("drop", c.b + up(0.7), 14, 0.5, 0.7, 1.2, 6.0, 8.0, {tint = BLOOD, tint2 = Color(0.4, 0.02, 0.02), life = 0.7, delay = 0.07})
			shake(c.b, 0.35)
			return true
		[3, 15]:
			return true   # the same blow, sent twice
	return false

## Counter Helix: his axes wheel round him, their edges drawing the true reach.
func _counter_helix(c: Cast, follow: Node3D) -> Variant:
	var out: Array = []
	var w := 10.0
	out.append(kit.mark(Kit.HELIX, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(0.85, 0.2, 0.14), tint2 = Color(1.0, 0.92, 0.85), r = v4(w), life = INF_LIFE, grow = 0.08, follow = follow}))
	var mm := Kit.cluster("helixaxes:%d" % key(c.r), "axe", func(l: Kit.Layout) -> void:
		for k in 3:
			var a := TAU * k / 3.0
			# haft to the middle, bits flat to the ground and leading
			var y := Kit.out(a, 1.0)
			var b := Basis(Vector3.UP.cross(y), y, Vector3.UP * -1.0)
			l.add(Kit.out(a, c.r * 0.34, 1.15), b * Basis.from_scale(Vector3.ONE * c.r * 0.62), 0.0, 1.0, Color.WHITE, 0.5))
	out.append(kit.play(mm, c.b, 0.0, {move = Kit.SWIRL, p = v4(w, 0, 1, 0), pop = 0.1, tint = STEEL_LIT, tint2 = STEEL_DIM, glow = 0.15, life = INF_LIFE, follow = follow, reach = c.r}))
	var arcs := Kit.cluster("helixarcs", "sweep", func(l: Kit.Layout) -> void:
		for k in 3:
			l.add(up(1.05 + 0.12 * k), Basis(Vector3.UP, TAU * k / 3.0 + 0.1), 0.0, 1.0, Color.WHITE, 0.5))
	out.append(kit.play(arcs, c.b, 0.0, {look = Kit.BLADE, move = Kit.SWIRL, p = v4(w, 0, 1, 0), size = Vector3(c.r * 0.98, 1.0, c.r * 0.98), tint = Color(0.8, 0.12, 0.08), tint2 = Color(1.0, 0.94, 0.88), r = v4(0.0, 0.3), life = INF_LIFE, follow = follow, reach = 1.5}))
	return out

# ------------------------------------------------------------------ Malvessa

func _skulls(name: String, at: Vector3, n: int, r: float, size: float, o: Dictionary) -> void:
	var mm := Kit.cluster("skulls:%s" % name, "skull", func(l: Kit.Layout) -> void:
		for k in n:
			var a := TAU * k / n
			l.add(Kit.out(a, r, 0.5), (FACE * Basis(Vector3.UP, l.f(-0.4, 0.4))).scaled(Vector3.ONE * size), 0.05 * k))
	var d := {move = Kit.FLOAT, p = v4(2.4, 0.08), pop = 0.1, tint = BONE, tint2 = Color(0.4, 0.5, 0.42), glow = 0.1, life = 0.8, out = 0.25}
	d.merge(o, true)
	kit.play(mm, at, 0.0, d)

func _malvessa(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[1, 2]:    # Hex: a thread of green across to the victim
			flown("comet", c.a + up(1.6), c.b + up(1.1), 0.14, Vector3(1.0, 1.0, 2.6), {look = Kit.RIBBON, tint = Color(0.1, 0.55, 0.22), tint2 = Color(0.8, 1.0, 0.7)})
			return true
		[1, 9]:    # ... the crooked eye opens under it, skulls laughing out of the smoke
			kit.mark(Kit.HEXEYE, c.b, Vector2(3.4, 3.4), -0.5, {tint = HEX, tint2 = Color(0.86, 1.0, 0.7), life = 1.1, grow = 0.2, out = 0.35})
			smoke(c.b, 7, 1.2, 1.4, HEX, Color(0.06, 0.28, 0.14), 0.5, 2.0)
			_skulls("hex", c.b, 4, 1.9, 1.35, {})
			return true
		[2, 3]:    # Earth Spike: the ground tears and tusks stab up, one pair after another
			var mid := kit.down((c.a + c.b) * 0.5)
			kit.mark(Kit.RIFT, mid, Vector2(c.r, c.len * 0.5), c.yaw, {tint = HEX, tint2 = BONE, life = 1.05, grow = 0.3, out = 0.4})
			var mm := along_line("tusks:%d" % key(c.r), "tusk", c.len, 0.8, 0.28, func(l: Kit.Layout, k: int, z: float, t: float) -> void:
				var s := 1.0 if k % 2 == 0 else -1.0
				var h := l.f(2.3, 3.1)
				l.add(Vector3(s * l.f(0.15, 0.55) * c.r, -0.1, z), Basis(Vector3.BACK, -s * 0.25) * Basis(Vector3.RIGHT, 0.1) * Basis.from_scale(Vector3(h * 0.85, h, h)), t)
				l.add(Vector3(-s * c.r * 0.72, -0.1, z + 0.3), Basis(Vector3.BACK, s * 0.5) * Basis.from_scale(Vector3(1.2, 1.4, 1.2)), t + 0.03))
			kit.play(mm, mid, c.yaw, {p = v4(0.06, 3.0), tint = BONE, tint2 = Color(0.45, 0.4, 0.38), life = 0.72, out = 0.2, reach = c.len})
			shake(mid, 0.22)
			return true
	return false

## Soul Drain: the skull bites (Fx sees its missile end), and what it took flies home.
func soul_drain(at: Vector3, home: Vector3) -> void:
	_skulls("bite", at + up(0.8), 3, 0.5, 1.3, {life = 0.35})
	souls(at, home)

## Skulls alight with green ghost fire, laid out by `fill`: the bone, and the fire torn back off it.
func _burning(name: String, at: Vector3, yaw: float, fill: Callable, o: Dictionary) -> Array:
	var bone := {tint = BONE, tint2 = Color(0.36, 0.56, 0.46), glow = 0.12}
	bone.merge(o, true)
	var fire := {look = Kit.GHOST, tint = FIRE_GREEN, tint2 = Color(0.86, 1.0, 0.7)}
	fire.merge(o, true)
	return [kit.play(Kit.cluster(name + ":bone", "skull", fill), at, yaw, bone), kit.play(Kit.cluster(name + ":fire", "firetail", fill), at, yaw, fire)]

## What she took, pulled out of `at` and into `home`.
func souls(at: Vector3, home: Vector3) -> void:
	_burning("takings", at, atan2(home.x - at.x, home.z - at.z), func(l: Kit.Layout) -> void:
		for k in 5:
			l.add(Kit.out(TAU * k / 5.0, 0.8 + 0.1 * (k % 3), 0.7 + 0.35 * k), Basis.from_scale(Vector3.ONE * (0.85 + 0.1 * (k % 3))), 0.05 * k, 1.0, Color.WHITE, 0.5),
		{move = Kit.GATHER, p = v4(0.5, 1.4, 1.0, 1.0), c = home, pop = 0.08, life = 0.8, air = true, reach = at.distance_to(home) + 2.0})

## One skull of the swarm goes for a victim.
func wraith_strike(a: Vector3, b: Vector3) -> void:
	flown("skull", a + up(1.8), b + up(1.2), 0.28, 2.2, {tint = BONE, glow = 0.2})
	flown("firetail", a + up(1.8), b + up(1.2), 0.28, 2.4, {look = Kit.GHOST, tint = FIRE_GREEN, tint2 = Color(0.86, 1.0, 0.7)})
	_skulls("strike", b + up(0.8), 3, 0.6, 0.9, {life = 0.45, delay = 0.22})

## Wraith Swarm: burning skulls wheel round her through grave-mist.
func _wraith_swarm(c: Cast, follow: Node3D) -> Variant:
	var out: Array = []
	out.append(kit.mark(Kit.MIST, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(0.16, 0.66, 0.36), tint2 = BONE, life = INF_LIFE, grow = 0.6, follow = follow}))
	for ring in 2:
		out.append_array(_burning("swarm:%d:%d" % [ring, key(c.r)], c.b, 0.0, func(l: Kit.Layout) -> void:
			var n := 4 + 3 * ring
			for k in n:
				var a := TAU * k / n
				# each looks where it flies, its brow tipped up to the eye
				l.add(Kit.out(a, c.r * (0.42 + 0.36 * ring), 1.5 + 0.6 * (k % 3)), Basis(Vector3.UP, a + PI * 0.5 - 0.1) * Basis(Vector3.RIGHT, -0.5) * Basis.from_scale(Vector3.ONE * (2.5 - 0.2 * ring)), 0.04 * k, 1.0, Color.WHITE, 0.5 + 0.12 * (k % 2)),
			{move = Kit.SWIRL, p = v4(1.7 - 0.5 * ring, 0.0, 1.0, 0.0), pop = 0.4, life = INF_LIFE, follow = follow, reach = c.r + 1.0}))
	return out

# ------------------------------------------------------------------ Kardun

func _casings(at: Vector3, yaw: float, n := 6) -> void:
	var mm := Kit.cluster("casings:%d" % n, "casing", func(l: Kit.Layout) -> void:
		for k in n:
			l.add(Vector3(0.5, 1.4, -0.15 * k), l.tumble(l.f(0.55, 0.75)), 0.03 * k, l.f(0.7, 1.2)))
	kit.play(mm, at, yaw, {move = Kit.BURST, p = v4(5.0, 5.0, 20, 14), tint = BRASS, tint2 = Color(0.5, 0.32, 0.18), life = 1.3, out = 0.3})

## Black smoke standing on a stalk, its belly lit by the fire under it.
func _mushroom(at: Vector3, r: float) -> void:
	var stem := Kit.cluster("mushstem:%d" % key(r), "puff", func(l: Kit.Layout) -> void:
		for k in 6:
			l.add(Vector3(l.f(-0.3, 0.3), 0.5 + 0.6 * k, l.f(-0.3, 0.3)), Basis.from_scale(Vector3.ONE * r * 0.34), 0.02 * k))
	var cap := Kit.cluster("mushcap:%d" % key(r), "puff", func(l: Kit.Layout) -> void:
		for k in 11:
			var a := TAU * k / 11.0
			l.add(Kit.out(a, r * 0.42, r * 0.8 + 0.3 * (k % 2)), Basis.from_scale(Vector3.ONE * r * 0.5), 0.05)
		l.add(up(r * 1.02), Basis.from_scale(Vector3.ONE * r * 0.75), 0.04))
	kit.play(stem, at, 0.0, {look = Kit.SMOKE, move = Kit.FLOAT, p = v4(1.6, 0.05), pop = 0.1, tint = Color(1.0, 0.5, 0.18), tint2 = Color(0.2, 0.1, 0.07), life = 0.7, reach = r * 2.0})
	kit.play(cap, at, 0.0, {look = Kit.SMOKE, move = Kit.FLOAT, p = v4(2.2, 0.05, 0.9), pop = 0.16, tint = Color(0.42, 0.38, 0.37), tint2 = SOOT, life = 0.8, reach = r * 2.0})

func _kardun(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 13]:   # Scatter Shot: a fan of tracer, powder burn, brass on the ground
			kit.mark(Kit.POWDER, c.a, Vector2(c.r, c.r), c.yaw, {tint = Color(0.85, 0.66, 0.42), tint2 = TRACER, life = 1.2, grow = 0.08, out = 0.45})
			var mm := Kit.cluster("tracers:%d" % key(c.r), "drop", func(l: Kit.Layout) -> void:
				for k in 13:
					var a := lerpf(-0.48, 0.48, k / 12.0)
					var d := Kit.out(a, 1.0)
					l.add(Kit.out(a, c.r * l.f(0.72, 0.97), 1.0), Kit.along(d, Vector3.ONE) * Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(Vector3(1.0, c.r * 0.42, 1.0)), 0.015 * (k % 4)))
			kit.play(mm, c.a, c.yaw, {look = Kit.LIGHT, move = Kit.SHOOT, p = v4(0.1, 0, 0, 0.1), tint = TRACER, tint2 = Color(1.0, 1.0, 0.9), life = 0.2, out = 0.05, reach = c.r + 1.0})
			_muzzle(c.a, c.yaw, 1.5)
			_casings(c.a, c.yaw, 7)
			shake(c.a, 0.18)
			return true
		[1, 16]:   # Clockwork Grenade's warning: its own clock, the hand sweeping to zero
			kit.mark(Kit.COG, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(0.95, 0.62, 0.26), tint2 = Color(1.0, 0.94, 0.75), rim = c.rim, life = c.dur, grow = c.dur, out = 0.02, sim = true})
			return true
		[1, 10]:   # ... strikes: cogs and springs everywhere, a ring of steam
			kit.mark(Kit.BLAST, c.b, Vector2(c.r, c.r), randf() * TAU, {tint = Color(0.95, 0.6, 0.25), tint2 = BRASS, r = v4(1), life = 1.2, grow = 0.06, out = 0.5})
			thrown("gear", c.b, 11, 0.8, 0.9, 1.6, c.r * 1.3, 9.0, {tint = BRASS, tint2 = Color(0.5, 0.3, 0.14), life = 1.0, glow = 0.1})
			var mm := Kit.cluster("steam:%d" % key(c.r), "puff", func(l: Kit.Layout) -> void:
				for k in 13:
					l.add(Kit.out(TAU * k / 13.0, c.r * 0.78, 0.5), Basis.from_scale(Vector3.ONE * 1.7), 0.0))
			kit.play(mm, c.b, 0.0, {look = Kit.SMOKE, move = Kit.SHOOT, p = v4(0.2, 0, 0, 0.2), pop = 0.08, tint = STEAM, tint2 = Color(0.6, 0.55, 0.5), life = 0.5, reach = c.r + 1.0})
			_starburst(c.b + up(0.8), c.r * 0.75)
			shake(c.b, 0.25)
			return true
		[2, 3]:    # Shrapnel: three shots straight up (they come down as its zone)
			_muzzle(c.a, c.yaw, 1.2)
			_casings(c.a, c.yaw, 5)
			return true
		[3, 16]:   # Big Bertha's warning: the gunner's sight; the shell drops out of the sun
			kit.mark(Kit.CROSSHAIR, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(1.0, 0.3, 0.16), tint2 = Color(1.0, 0.92, 0.7), rim = c.rim, life = c.dur, grow = c.dur, out = 0.02, sim = true})
			var fall := minf(0.55, c.dur * 0.5)
			var sky := c.b + Vector3(-7, 24, -5)
			flown("shell", sky, c.b + up(0.8), fall, 3.6, {tint = BRASS, sim = true, delay = c.dur - fall, fly = [sky, c.b + up(0.8), fall, 1.25], spin = 0.0})
			flown("comet", sky, c.b, fall, Vector3(1.6, 1.6, 8.0), {look = Kit.RIBBON, tint = POWDER, tint2 = Color(1.0, 0.8, 0.5), sim = true, delay = c.dur - fall, fly = [sky, c.b + up(0.8), fall, 1.25]})
			return true
		[3, 10]:   # ... and goes up in one black mushroom
			kit.mark(Kit.BLAST, c.b, Vector2(c.r, c.r), randf() * TAU, {tint = Color(1.0, 0.42, 0.12), tint2 = Color(0.62, 0.5, 0.38), life = 1.9, grow = 0.07, out = 0.7})
			_starburst(c.b + up(1.0), c.r * 0.95)
			_mushroom(c.b, c.r)
			thrown("rock", c.b, 16, 1.0, 0.5, 1.0, c.r * 1.6, 11.0, {tint = Color(0.5, 0.4, 0.3), life = 1.0})
			glow(c.b + up(1.5), c.r * 2.0, Color(1.0, 0.75, 0.35), 0.14)
			shake(c.b, 0.5)
			return true
	return false

## A flat star of fire for two frames: the crack of a charge going off.
func _starburst(at: Vector3, r: float) -> void:
	var mm := Kit.cluster("starburst", "drop", func(l: Kit.Layout) -> void:
		for k in 11:
			var a := TAU * k / 11.0
			l.add(Vector3.ZERO, Kit.along(Kit.out(a, 1.0, l.f(0.1, 0.7)), Vector3.ONE) * Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(Vector3(2.0, l.f(0.7, 1.15), 2.0))))
	kit.play(mm, at, randf() * TAU, {look = Kit.LIGHT, move = Kit.FLOAT, p = v4(), size = r, tint = Color(1.0, 0.4, 0.08), tint2 = Color(1.0, 0.82, 0.42), life = 0.11, out = 0.06, air = true, reach = 2.0})

func _muzzle(at: Vector3, yaw: float, size: float) -> void:
	var tip := at + Vector3(sin(yaw), 0, cos(yaw)) * 1.6 + up(1.4)
	var mm := Kit.cluster("muzzle", "flame", func(l: Kit.Layout) -> void:
		for k in 5:
			var d := Kit.out((k - 2) * 0.35, 1.0, 0.1)
			l.add(Vector3.ZERO, Kit.along(d, Vector3.ONE) * Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(Vector3(1.1, 2.2 - 0.4 * absf(k - 2), 1.0))))
	kit.play(mm, tip, yaw, {look = Kit.FLAME, move = Kit.FLOAT, p = v4(), size = size, tint = Color(1.0, 0.5, 0.14), tint2 = TRACER, life = 0.12, out = 0.05, air = true})
	smoke(tip, 6, 0.9, 1.5, POWDER, Color(0.2, 0.18, 0.18), 0.7, 0.7, {delay = 0.06, air = true})

## Shrapnel: steep streaks of tracer, each kicking up a clod where it goes in.
func _shrapnel(c: Cast) -> Variant:
	var out: Array = []
	out.append(kit.mark(Kit.POCKS, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(0.96, 0.72, 0.36), tint2 = TRACER, life = INF_LIFE, grow = 0.1}))
	var slant := Vector3(1.8, 8.0, 1.2)
	for k in 2:
		var loop := 0.42 + 0.14 * k
		var mm := Kit.cluster("shrapnel:%d:%d" % [k, key(c.r)], "drop", func(l: Kit.Layout) -> void:
			for i in 14:
				l.add(l.spot(c.r * 0.92), Kit.along(slant, Vector3.ONE) * Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(Vector3(0.75, 3.0, 0.75)), l.f(0.0, loop)))
		out.append(kit.play(mm, c.b, 0.0, {look = Kit.LIGHT, move = Kit.FALL, p = v4(0.13, slant.x, slant.z, slant.y), loop = loop, life = INF_LIFE, out = loop - 0.15, tint = Color(1.0, 0.7, 0.3), tint2 = Color(1.0, 0.98, 0.8), reach = c.r + 3.0}))
	var dirt := Kit.cluster("clods:%d" % key(c.r), "rock", func(l: Kit.Layout) -> void:
		for i in 22:
			l.add(l.spot(c.r * 0.9), l.tumble(l.f(0.3, 0.6)), l.f(0.0, 0.5), l.f(0.7, 1.2)))
	out.append(kit.play(dirt, c.b, 0.0, {move = Kit.BURST, p = v4(0.15, 5.0, 22, 10), loop = 0.5, life = INF_LIFE, out = 0.12, tint = Color(0.6, 0.48, 0.34), reach = c.r + 2.0}))
	return out

# ------------------------------------------------------------------ Shendra

func _feathers(name: String, at: Vector3, n: int, r: float, o := {}) -> void:
	var mm := Kit.cluster("feathers:%s:%d:%d" % [name, n, key(r)], "feather", func(l: Kit.Layout) -> void:
		for k in n:
			l.add(Kit.out(TAU * (k + l.f(-0.3, 0.3)) / n, r * l.f(0.6, 1.0), l.f(0.4, 2.0)), l.tumble(l.f(0.9, 1.4)), l.f(0.0, 0.08), 1.0, SAFFRON if k % 3 == 0 else Color.WHITE))
	var d := {move = Kit.FLOAT, p = v4(0.5, 0.3, 1.2, 1.4), pop = 0.08, tint = Color(0.86, 0.9, 1.0), tint2 = STORM_GREY * Color(0.6, 0.6, 0.7), life = 0.9, out = 0.3}
	d.merge(o, true)
	kit.play(mm, at, 0.0, d)

## Three talon cuts hanging in the air.
func _talons(at: Vector3, size: float, yaw: float) -> void:
	var mm := Kit.cluster("talons", "claw", func(l: Kit.Layout) -> void:
		for k in 3:
			l.add(Vector3((k - 1) * 0.42, 0.1 * (1 - absf(k - 1)), 0.02 * k), Basis.from_scale(Vector3(1.0, 1.35 - 0.2 * absf(k - 1), 1.0)), 0.025 * k))
	kit.play(mm, at, yaw, {look = Kit.LIGHT, move = Kit.FLOAT, p = v4(), pop = 0.05, basis = FACE * Basis(Vector3.BACK, 0.5), size = size, tint = Color(1.0, 0.98, 0.9), tint2 = SAFFRON, life = 0.3, out = 0.16, air = true})

func _shendra(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 1]:
			_feathers("cast", c.a, 5, 0.7, {life = 0.5})
			return true
		[0, 7]:    # Magic Missile strikes: three talons rake down its victim
			_talons(c.b + up(1.3), 2.6, 0.0)
			kit.mark(Kit.GASHES, c.b, Vector2(1.5, 2.3), 0.35, {tint = DUSK, tint2 = SAFFRON, life = 0.95, grow = 0.08})
			_feathers("hit", c.b, 9, 0.9, {p = v4(0.6, 0.3, 2.4, 1.4)})
			shake(c.b, 0.12)
			return true
		[1, 2]:    # Wave of Terror: a great shrike stoops down the line, its talons dragging
			var mid := kit.down((c.a + c.b) * 0.5)
			var secs := maxf(c.dur, 0.25)
			kit.mark(Kit.GASHES, mid, Vector2(c.r, c.len * 0.5), c.yaw, {tint = DUSK, tint2 = SAFFRON, life = 1.0, grow = secs, out = 0.4})
			flown("hawk", c.a + up(1.5), c.b + up(1.5), secs, Vector3(3.5, 3.5, 3.7), {tint = Color(0.62, 0.68, 1.0), tint2 = Color(0.3, 0.3, 0.62), glow = 0.3, life = secs + 0.02})
			var mm := along_line("wavefeathers", "feather", c.len, 0.6, secs, func(l: Kit.Layout, k: int, z: float, t: float) -> void:
				l.add(Vector3(l.f(-1.0, 1.0), l.f(0.6, 2.0), z), l.tumble(l.f(1.0, 1.4)), t, 1.0, SAFFRON if k % 3 == 0 else Color.WHITE))
			kit.play(mm, mid, c.yaw, {move = Kit.FLOAT, p = v4(-0.5, 0.35, 0.0, 1.5), pop = 0.06, tint = Color(0.86, 0.9, 1.0), tint2 = Color(0.38, 0.42, 0.6), life = 0.95, out = 0.3, reach = c.len})
			return true
		[2, 3]:    # Shrike Cry: torn arcs of sound, heaviest the way she faces
			var v := who(c.a, 10)
			var yaw := v.yaw if v != null else c.yaw
			kit.mark(Kit.CRY, c.a, Vector2(c.r, c.r), yaw, {tint = Color(0.6, 0.48, 0.9), tint2 = Color(1.0, 0.9, 0.65), life = 0.8, grow = 0.16, out = 0.35})
			for k in 3:
				var mm := Kit.cluster("cry:%d" % k, "arcwall", func(l: Kit.Layout) -> void:
					for i in k + 1:
						var a := (i - k * 0.5) * 0.95
						l.add(up(0.2), Basis(Vector3.UP, a) * Basis.from_scale(Vector3(1, 1.0 - 0.1 * absf(a), 1))))
				var reach := c.r * (0.45 + 0.225 * k)
				kit.play(mm, c.a, yaw, {look = Kit.SOUND, move = Kit.FLOAT, p = v4(), pop = 0.1 + 0.05 * k, size = Vector3(reach, 2.6 - 0.3 * k, reach), tint = Color(0.5, 0.4, 0.85), tint2 = Color(1.0, 0.95, 0.8), r = v4(2.0, 26.0), life = 0.42 + 0.05 * k, out = 0.01, reach = c.r, delay = 0.02 * k})
			_feathers("cry", c.a, 14, 1.4, {p = v4(0.8, 0.2, 7.0, 1.6), life = 0.7})
			shake(c.a, 0.14)
			return true
		[2, 9]:    # ... and whoever it caught chokes on feathers
			_feathers("choke", c.b, 7, 0.6, {p = v4(1.4, 0.2, 0.2, 1.4), life = 0.7})
			return true
		[3, 4]:    # Nether Swap: two streams of feathers cross, one each way
			for s in 2:
				var from := c.a if s == 0 else c.b
				var to := c.b if s == 0 else c.a
				var mm := Kit.cluster("swap", "feather", func(l: Kit.Layout) -> void:
					for k in 16:
						l.add(Vector3(l.f(-0.7, 0.7), l.f(0.3, 2.6), l.f(-0.7, 0.7)), Basis(Vector3.BACK, l.f(0, TAU)).scaled(Vector3.ONE * l.f(1.2, 1.7)), 0.014 * k))
				kit.play(mm, from, atan2(to.x - from.x, to.z - from.z), {move = Kit.GATHER, p = v4(0.34, 1.3, 1.0, 0.0), c = to, pop = 0.04, tint = Color(0.6, 0.95, 1.0) if s == 0 else Color(1.0, 0.84, 0.5), tint2 = DUSK, glow = 0.3, life = 0.62, out = 0.1, air = true, reach = c.len + 2.0})
				kit.mark(Kit.CRY, from, Vector2(1.8, 1.8), atan2(to.x - from.x, to.z - from.z), {tint = DUSK, tint2 = Color(0.6, 0.95, 1.0), life = 0.6, grow = 0.15})
			return true
		[3, 21]:
			return true   # the way back of the same swap
	return false
