extends "res://scripts/fx_spells.gd"
## Tresdar (spears, banners, gold dust), Vitrael (leaded stained glass), Dazelle (bells,
## staves, candlelight), Bramgar (bear, roots, autumn leaves), Vespera (graves, stone, souls).

const GILT := Color(1.0, 0.82, 0.42)
const SCARLET := Color(0.84, 0.16, 0.12)
const CLOTH_DIM := Color(0.75, 0.62, 0.55)
const SAND := Color(0.94, 0.8, 0.55)
const ROSE := Color(1.0, 0.32, 0.56)
const PEARL := Color(0.62, 0.5, 1.0)
const PANES := Color(1.0, 0.94, 0.96)
const LEADING := Color(1.0, 0.82, 0.45)
const CANDLE := Color(1.0, 0.84, 0.45)
const CREAM := Color(1.0, 0.97, 0.85)
const BELL := Color(1.0, 0.88, 0.6)
const BELL_DIM := Color(0.62, 0.42, 0.3)
const MIDNIGHT := Color(0.32, 0.4, 0.85)
const AUTUMN := Color(1.0, 0.56, 0.2)
const MOSS := Color(0.55, 0.72, 0.3)
const BARK := Color(0.74, 0.56, 0.38)
const CLAW_GREEN := Color(0.55, 1.0, 0.45)
const SLATE := Color(0.68, 0.7, 0.82)
const SLATE_DARK := Color(0.28, 0.27, 0.4)
const SOUL := Color(0.4, 0.85, 0.95)
const SOUL_PALE := Color(0.92, 0.97, 1.0)

func cast(c: Cast) -> bool:
	match c.hero:
		11: return _tresdar(c)
		12: return _vitrael(c)
		13: return _dazelle(c)
		14: return _bramgar(c)
		15: return _vespera(c)
	return false

func zone(kind: int, c: Cast, left: float, _follow: Node3D) -> Variant:
	match [c.hero, kind]:
		[12, 24]: return _glass_wall(c, left)
		[12, 20]: return _refraction(c)
	return null

func missile(kind: int, hero: int, root: Node3D) -> bool:
	match [hero, kind]:
		[15, 19]:   # Soul Assumption: a knot of souls winding round each other
			var spin := Node3D.new()
			spin.set_meta("turns", Vector3(0, 0, 7.0))
			root.add_child(spin)
			for k in 4:
				var a := TAU * k / 4.0
				body(spin, "wisp", Vector3(cos(a) * 0.5, sin(a) * 0.5, -0.2 * k), Basis(Vector3.BACK, a).scaled(Vector3.ONE * 1.5), {look = Kit.GHOST, tint = SOUL, tint2 = SOUL_PALE})
			body(root, "puff", Vector3.ZERO, Basis.from_scale(Vector3.ONE * 2.0), {look = Kit.GLOW, tint = SOUL * Color(0.6, 0.6, 0.6)})
			return true
	return false

# ------------------------------------------------------------------ Tresdar

func _gold_dust(at: Vector3, n: int, r: float, o := {}) -> void:
	motes(at, n, r, GILT, 0.9, 1.2, o)

func _tresdar(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 13]:   # Overwhelming Odds: a volley of spears planted in a fan
			kit.mark(Kit.SPEARS, c.a, Vector2(c.r, c.r), c.yaw, {tint = SCARLET, tint2 = GILT, life = 1.0, grow = 0.1, out = 0.4})
			var mm := Kit.cluster("spearfan:%d" % key(c.r), "spear", func(l: Kit.Layout) -> void:
				for k in 7:
					var a := (k - 3) / 3.0 * 0.45
					var d := (Kit.out(a, 1.0) + up(-0.75)).normalized()
					l.add(Kit.out(a, c.r * (0.84 if k % 2 == 0 else 0.62), 0.9), Kit.along(d, Vector3(2.1, 2.1, 1.6)), 0.014 * absf(k - 3)))
			kit.play(mm, c.a, c.yaw, {move = Kit.SHOOT, p = v4(0.11, 0, 0.35, 0.12), tint2 = Color(0.7, 0.62, 0.58), glow = 0.35, life = 0.75, out = 0.2, reach = c.r + 1.0})
			_gold_dust(c.a + Vector3(sin(c.yaw), 0, cos(c.yaw)) * c.r * 0.6, 18, c.r * 0.45)
			shake(c.a, 0.15)
			return true
		[1, 2]:    # Press the Attack: his chains burst, a banner goes up behind him
			var v := who(c.a, 11)
			kit.mark(Kit.LAUREL, c.a, Vector2(2.5, 2.5), c.yaw, {tint = Color(0.85, 0.62, 0.2), tint2 = CREAM, life = 1.1, grow = 0.2, follow = v})
			thrown("link", c.a + up(1.0), 10, 0.7, 0.7, 0.95, 5.0, 6.0, {tint = Color(0.95, 0.9, 0.85), life = 0.8})
			stand("banner", c.a + Vector3(-0.9, 0, -1.1), 0.0, 1.25, {life = 1.0, out = 0.25, p = v4(0.12, 3.0), tint2 = CLOTH_DIM, glow = 0.2})
			_gold_dust(c.a, 14, 1.2, {follow = v})
			return true
		[3, 4]:    # Duel: sand, a curb, and banners planted round the two of them till it ends
			var mid := kit.down((c.a + c.b) * 0.5)
			var rr := snappedf(c.len * 0.5 + 2.2, 0.2)
			var life := maxf(c.dur, 0.6)
			kit.mark(Kit.ARENA, mid, Vector2(rr, rr), 0.0, {tint = SAND, tint2 = GILT, life = life, grow = 0.2, out = 0.3})
			for s in 2:
				var mm := Kit.cluster("duel:%d:%d" % [s, key(rr)], "banner" if s == 0 else "standard", func(l: Kit.Layout) -> void:
					for k in 5:
						var a := TAU * (k + 0.5 * s + 0.25) / 5.0
						l.add(Kit.out(a, rr * 0.95), Basis(Vector3.UP, 0.0).scaled(Vector3.ONE * (1.05 if s == 0 else 0.95)), 0.03 * (2 * k + s)))
				kit.play(mm, mid, 0.0, {move = Kit.FALL, p = v4(0.09, 0, 0, 5.0), tint2 = CLOTH_DIM, glow = 0.2, life = life, out = 0.2, reach = rr + 2.0})
			_gold_dust(mid, 20, rr * 0.9)
			shake(mid, 0.15)
			return true
	return false

## The duel is won (the sim sends its flash as an untagged landing): a laurel and gold.
func duel_won(at: Vector3) -> void:
	kit.mark(Kit.LAUREL, at, Vector2(2.8, 2.8), 0.0, {tint = Color(0.9, 0.68, 0.24), tint2 = CREAM, life = 1.3, grow = 0.25})
	stand("standard", at + Vector3(0, 0, -1.2), 0.0, 1.4, {life = 1.1, p = v4(0.12, 3.0), tint2 = CLOTH_DIM, glow = 0.2})
	_gold_dust(at, 24, 1.5)

# ------------------------------------------------------------------ Vitrael

func _vitrael(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 16]:   # Shardstrike's warning: a rose window lights pane by pane, heart to rim
			kit.mark(Kit.ROSEWINDOW, c.b, Vector2(c.r, c.r), 0.0, {tint = ROSE, tint2 = PEARL, rim = c.rim, life = c.dur, grow = c.dur, out = 0.02, sim = true, seed = 3.0})
			return true
		[0, 24]:   # ... and bursts: its lights stand up and fly to pieces
			kit.mark(Kit.ROSEWINDOW, c.b, Vector2(c.r, c.r), 0.0, {tint = ROSE, tint2 = PEARL, life = 0.6, grow = 0.001, out = 0.45, seed = 3.0})
			var mm := Kit.cluster("window:%d" % key(c.r), "lancet", func(l: Kit.Layout) -> void:
				for k in 8:
					var a := TAU * k / 8.0
					l.add(Kit.out(a, c.r * 0.5), Kit.leaning(a, 0.22, Vector3(3.2, 2.9, 3.0)), 0.01 * k))
			kit.play(mm, c.b, 0.0, {look = Kit.GLASS, p = v4(0.06, 0.0), tint = PANES, tint2 = LEADING, life = 0.3, out = 0.12, reach = c.r})
			_shards(c.b, 26, c.r * 0.5, c.r * 1.5, 8.0, 0.1)
			glow(c.b + up(1.0), c.r * 1.5, Color(1.0, 0.7, 0.85), 0.12)
			shake(c.b, 0.12)
			return true
		[1, 24], [3, 24]:
			if c.slot == 3:
				kit.mark(Kit.CAGE, c.b, Vector2(c.r, c.r), 0.0, {tint = ROSE, tint2 = LEADING, life = maxf(c.dur, 0.6), grow = 0.3, out = 0.3}).tag = "cage"
				_shards(c.b, 12, 1.0, 4.0, 4.0, 0.0)
			elif c.len > 1.0:   # Glass Wall: slivers jump where it breaks the ground
				var mm := along_line("wallchips", "sliver", c.len, 0.9, 0.0, func(l: Kit.Layout, _k: int, z: float, _t: float) -> void:
					l.add(Vector3(l.f(-0.3, 0.3), 0.3, z), l.tumble(l.f(0.7, 1.1)), l.f(0, 0.06), l.f(0.6, 1.1)))
				kit.play(mm, kit.down((c.a + c.b) * 0.5), c.yaw, {look = Kit.GLASS, move = Kit.BURST, p = v4(0.6, 5.0, 18, 8), tint = ROSE.lightened(0.3), tint2 = LEADING, life = 0.6, out = 0.2, reach = c.len})
			return true
		[2, 24]:   # Refraction: a flash of slivers (the field is its zone)
			_shards(c.b, 14, 1.2, 5.0, 6.0, 0.0)
			return true
	return false

## Triangles of stained glass thrown out, spinning.
func _shards(at: Vector3, n: int, r0: float, speed: float, lift: float, delay: float) -> void:
	thrown("sliver", at + up(0.6), n, r0, 0.9, 1.6, speed, lift, {look = Kit.GLASS, tint = ROSE.lightened(0.25), tint2 = LEADING, life = 0.85, delay = delay})

## The twelve short walls of a Kinetic Field in one draw, owned by the first of them to come;
## null when its cast was not seen (each wall then stands by itself).
func _cage(c: Cast, len: float, left: float) -> Variant:
	for p in kit.tagged("cagering"):
		if p.node.global_position.distance_to(c.b) < 9.0 and p.dying == 0.0:
			return []
	for p in kit.tagged("cage"):
		var to := c.b - p.node.global_position
		to.y = 0.0
		if to.length() > 9.0 or p.t > 1.0:
			continue
		p.life = maxf(p.life, p.t + left)
		p.node.set_instance_shader_parameter(&"u_life", p.life)
		var n := maxi(roundi(len / 1.55), 1)
		var wide := len / n
		var mm := Kit.cluster("cage:%d:%d" % [key(to.length()), key(len)], "lancet", func(l: Kit.Layout) -> void:
			for q in 12:
				var a := TAU * q / 12.0
				for k in n:
					l.add(Kit.out(a, to.length(), -0.05) + Kit.out(a + PI * 0.5, (k + 0.5) * wide - len * 0.5), Basis(Vector3.UP, a) * Basis.from_scale(Vector3(wide * 2.0, 3.3, 2.5)), 0.03 * absf(k - (n - 1) * 0.5), 1.0, l.shade(Color.WHITE)))
		var ring := kit.play(mm, p.node.global_position, atan2(to.x, to.z), {look = Kit.GLASS, p = v4(0.14, 3.0), tint = PANES, tint2 = LEADING, life = INF_LIFE, out = 0.3, reach = to.length() + 2.0})
		ring.tag = "cagering"
		return [ring]
	return null

## A row of pointed leaded lights.
func _glass_wall(c: Cast, left: float) -> Variant:
	var len := maxf(c.len, 0.5)
	if len < 5.0:
		var cage: Variant = _cage(c, len, left)
		if cage != null:
			return cage
	var n := maxi(roundi(len / 1.55), 1)
	var wide := len / n
	var tall := 3.3 if len < 5.0 else 3.8
	var mm := Kit.cluster("lancets:%d:%d" % [key(len), n], "lancet", func(l: Kit.Layout) -> void:
		for k in n:
			var h := tall * (1.0 if n < 4 else 1.0 + 0.16 * (k % 2))
			l.add(Vector3(0, -0.05, (k + 0.5) * wide - len * 0.5), Basis(Vector3.UP, PI * 0.5) * Basis.from_scale(Vector3(wide * 2.0, h, 2.5)), 0.03 * absf(k - (n - 1) * 0.5), 1.0, l.shade(Color.WHITE)))
	return [kit.play(mm, c.b, c.yaw, {look = Kit.GLASS, p = v4(0.14, 3.0), tint = PANES, tint2 = LEADING, life = INF_LIFE, out = 0.3, reach = len})]

## Refraction: a floor of triangles, colour sliding over it, prisms turning in the air.
func _refraction(c: Cast) -> Variant:
	var out: Array = []
	out.append(kit.mark(Kit.PRISM, c.b, Vector2(c.r, c.r), 0.0, {tint = Color(ROSE, 0.85), tint2 = Color(0.62, 0.6, 1.0), life = INF_LIFE, grow = 0.3}))
	var mm := Kit.cluster("prisms:%d" % key(c.r), "prism", func(l: Kit.Layout) -> void:
		for k in 9:
			var a := TAU * k / 9.0
			var s := 2.4 if k % 3 == 0 else 1.6
			l.add(Kit.out(a, c.r * (0.82 if k % 3 == 0 else 0.5), 0.6), Basis(Vector3.BACK, l.f(-0.15, 0.15)).scaled(Vector3(s, s * 1.25, s)), 0.03 * k, 1.0, Color.WHITE, 0.5))
	out.append(kit.play(mm, c.b, 0.0, {look = Kit.GLASS, move = Kit.SWIRL, p = v4(0.45, 0, 1, 0), pop = 0.25, spin = 1.6, tint = Color(1.0, 0.75, 0.88), tint2 = Color(1.0, 0.98, 0.95), life = INF_LIFE, reach = c.r + 1.0}))
	return out

# ------------------------------------------------------------------ Dazelle

## A bell hung in the air at `at`, tolling.
func _toll(at: Vector3, size: float, o := {}) -> void:
	var d := {move = Kit.HANG, p = v4(0.55, 11.0, 1.2), size = size, pop = 0.12, tint = BELL, tint2 = BELL_DIM, glow = 0.35, life = 0.9, out = 0.25, air = true}
	d.merge(o, true)
	kit.play(Kit.one("bell"), at, 0.6, d)

func _dazelle(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 1]:    # Peal: a bell swings over her and its music runs down the line
			var mid := kit.down((c.a + c.b) * 0.5)
			var secs := maxf(c.dur, 0.25)
			kit.mark(Kit.STAVE, mid, Vector2(c.r, c.len * 0.5), c.yaw, {tint = Color(0.95, 0.72, 0.3), tint2 = CREAM, life = 1.05, grow = secs, out = 0.4})
			_toll(c.a + up(5.2), 2.2)
			# notes stand facing the eye, so the line is laid out turned by the cast's yaw first
			kit.play(_peal_notes(c.len, secs, c.yaw), mid, 0.0, {move = Kit.FLOAT, p = v4(1.4, 0.12), pop = 0.1, tint = CREAM, tint2 = Color(0.7, 0.48, 0.2), glow = 0.35, life = 0.9, out = 0.3, reach = c.len})
			var waves := Kit.cluster("pealwaves", "arcwall", func(l: Kit.Layout) -> void:
				for k in 3:
					l.add(Vector3(0, 0.1, -1.7 - 1.3 * k), Basis.from_scale(Vector3(1.7 - 0.25 * k, 1.9 - 0.3 * k, 1.7 - 0.2 * k))))
			kit.play(waves, c.a, c.yaw, {look = Kit.SOUND, move = Kit.FLOAT, p = v4(), tint = Color(0.9, 0.6, 0.2), tint2 = CREAM, r = v4(1.5, 20.0), life = secs * 1.5, out = 0.01, fly = [c.a, c.b, secs, 1.0], reach = 6.0})
			return true
		[1, 2]:    # Ward Chime: a ring of little bells hung round the ally
			flown("note", c.a + up(2.0), c.b + up(1.6), 0.16, 1.4, {basis = FACE, tint = CREAM, glow = 0.5})
			var mm := Kit.cluster("chimes", "bell", func(l: Kit.Layout) -> void:
				for k in 6:
					var a := TAU * k / 6.0
					l.add(Kit.out(a, 1.5, 3.0 + 0.25 * (k % 2)), Basis(Vector3.UP, a).scaled(Vector3.ONE * 0.85), 0.04 * k))
			kit.play(mm, c.b, 0.0, {move = Kit.HANG, p = v4(0.5, 13.0, 0.8), pop = 0.1, tint = Color(0.78, 0.9, 1.0), tint2 = MIDNIGHT, glow = 0.2, life = 1.0, out = 0.25, follow = who(c.b), delay = 0.1})
			kit.mark(Kit.FILIGREE, c.b, Vector2(2.0, 2.0), 0.0, {tint = MIDNIGHT, tint2 = SOUL_PALE, life = 0.9, grow = 0.3, delay = 0.1, follow = who(c.b)})
			return true
		[1, 5], [3, 5]:
			return true
		[2, 3]:    # Hallowed Grave: candles stand round the ally for as long as death can't have them
			var v := who(c.b)
			var mm := Kit.cluster("candles", "candle", func(l: Kit.Layout) -> void:
				for k in 8:
					l.add(Kit.out(TAU * k / 8.0, 1.65), Basis.from_scale(Vector3(1.5, 1.25 + 0.35 * (k % 2), 1.5)), 0.025 * k))
			kit.play(mm, c.b, 0.0, {p = v4(0.12, 1.5), glow = 0.15, life = maxf(c.dur, 0.8), out = 0.3, follow = v})
			kit.mark(Kit.FILIGREE, c.b, Vector2(2.2, 2.2), 0.0, {tint = CANDLE, tint2 = CREAM, life = 1.2, grow = 0.3, out = 0.4, follow = v})
			kit.play(Kit.one("column"), c.b, 0.0, {look = Kit.COLUMN, p = v4(0.1, 0.0), size = Vector3(1.0, 7.0, 1.0), tint = Color(0.95, 0.6, 0.18, 0.75), tint2 = Color(1.0, 0.82, 0.42), r = v4(1.5, 1.2), life = 0.42, out = 0.1, follow = v})
			return true
		[3, 4]:    # Choir of Bells: a great ghostly bell over her, a ring of them answering
			choir(c)
			return true
	return false

## `mm`'s pieces placed as if the cluster were turned by `yaw`, but each keeping its own
## attitude (notes that must face the eye).
func _peal_notes(len: float, secs: float, yaw: float) -> MultiMesh:
	return _turned(along_line("pealnotes", "note", len, 1.7, secs, func(l: Kit.Layout, k: int, z: float, t: float) -> void:
		l.add(Vector3((1.0 if k % 2 == 0 else -1.0) * 0.45, 0.5 + 0.35 * (k % 3), z), FACE.scaled(Vector3.ONE * 1.6), t)), "pealnotes", yaw)

## Peal always runs its full 700 units.
func warm() -> void:
	for q in range(-12, 13):
		_peal_notes(700.0 * Defs.S, 0.35, q * PI / 12.0)

func _turned(mm: MultiMesh, name: String, yaw: float) -> MultiMesh:
	var q := roundi(yaw / (PI / 12.0))
	return Kit.cluster("%s:%d:%d" % [name, mm.instance_count, q], "note", func(l: Kit.Layout) -> void:
		for k in mm.instance_count:
			var t := mm.get_instance_transform(k)
			l.add(Basis(Vector3.UP, q * PI / 12.0) * t.origin, t.basis, mm.get_instance_custom_data(k).r))

func choir(c: Cast) -> void:
	kit.mark(Kit.FILIGREE, c.a, Vector2(c.r, c.r), 0.0, {tint = Color(0.92, 0.68, 0.28), tint2 = CREAM, life = 1.3, grow = 0.45, out = 0.5})
	_toll(c.a + up(8.6), 4.6, {look = Kit.GHOST, tint = Color(1.0, 0.72, 0.28), tint2 = CREAM, life = 1.1, reach = 3.0})
	var mm := Kit.cluster("choir:%d" % key(c.r), "bell", func(l: Kit.Layout) -> void:
		for k in 12:
			var a := TAU * k / 12.0
			l.add(Kit.out(a, c.r * (0.5 if k % 2 == 0 else 0.82), 3.4), Basis(Vector3.UP, a).scaled(Vector3.ONE * 1.9), 0.12 if k % 2 == 0 else 0.24))
	kit.play(mm, c.a, 0.0, {move = Kit.HANG, p = v4(0.6, 11.0, 1.0), pop = 0.12, tint = BELL, tint2 = BELL_DIM, glow = 0.35, life = 1.05, out = 0.3, reach = c.r + 1.0})
	# and one over each ally it mends
	if fx.units != null:
		for i in 10:
			var v := fx.units.view(i)
			if v != null and v.alive and v.visible and v.team == c.team and v.global_position.distance_to(c.a) < c.r and v.global_position.distance_to(c.a) > 1.5:
				_toll(v.global_position + up(v.height + 1.9), 0.9, {delay = 0.2})
	shake(c.a, 0.15)

# ------------------------------------------------------------------ Bramgar

func _autumn(name: String, at: Vector3, n: int, r: float, o := {}) -> void:
	var mm := Kit.cluster("autumn:%s:%d:%d" % [name, n, key(r)], "autumn", func(l: Kit.Layout) -> void:
		var hues := [Color(1.0, 0.56, 0.2), Color(0.95, 0.75, 0.25), Color(0.75, 0.3, 0.14), Color(0.62, 0.7, 0.28)]
		for k in n:
			l.add(Kit.out(TAU * (k + l.f(-0.4, 0.4)) / n, r * l.f(0.5, 1.0), l.f(0.3, 2.0)), l.tumble(l.f(0.6, 1.0)), l.f(0.0, 0.08), l.f(0.7, 1.1), hues[k % 4]))
	var d := {move = Kit.FLOAT, p = v4(0.4, 0.3, 1.0, 1.5), pop = 0.08, life = 0.95, out = 0.3, reach = r + 8.0}
	d.merge(o, true)
	kit.play(mm, at, 0.0, d)

func _root_ring(at: Vector3, n: int, r: float, size: float, life: float) -> void:
	var mm := Kit.cluster("rootring:%d:%d" % [n, key(r)], "root", func(l: Kit.Layout) -> void:
		for k in n:
			var a := TAU * (k + l.f(-0.2, 0.2)) / n
			l.add(Kit.out(a, r * 0.22, -0.08), Basis(Vector3.UP, a).scaled(Vector3(size, size * l.f(0.9, 1.5), r * l.f(0.62, 0.78))), 0.012 * k))
	kit.play(mm, at, 0.0, {p = v4(0.1, 1.4), tint = Color(0.62, 0.46, 0.3), tint2 = Color(0.3, 0.22, 0.17), life = life, out = 0.28, reach = r + 1.0})

## A roar: a bear's head the size of a cart rears up over him, jaws wide, and five claws rake
## out to the edge with the leaves his breath tears loose.
func roar(at: Vector3, yaw: float, r: float) -> void:
	kit.mark(Kit.ROAR, at, Vector2(r, r), yaw, {tint = Color(0.85, 0.55, 0.28), tint2 = Color(1.0, 0.9, 0.7), life = 0.95, grow = 0.18, out = 0.4})
	# its face is turned to the eye whichever way he stands, leaning a little the way he roars
	var b := Basis(Vector3.UP, clampf(sin(yaw) * 0.5, -0.5, 0.5)) * FACE
	kit.play(Kit.one("bear"), at, yaw, {move = Kit.FLOAT, p = v4(), pop = 0.1, size = 3.9, basis = b, tint = Color(1.0, 0.94, 0.84), tint2 = Color(0.5, 0.4, 0.38), glow = 0.12, life = 0.5, out = 0.14, fly = [at + up(2.2), at + up(4.6), 0.16, 0.6], reach = 2.0})
	_autumn("roar", at, 30, 2.0, {p = v4(0.6, 0.2, r * 1.5, 1.6), size = 1.5, life = 0.7, out = 0.3})
	shake(at, 0.28)

func _bramgar(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 12]:   # Summon Spirit Bear: a huge paw print, and roots and leaves thrown off it
			kit.mark(Kit.PAWPRINT, c.b, Vector2(2.7, 2.7), PI, {tint = CLAW_GREEN, tint2 = MOSS, life = 1.4, grow = 0.1, out = 0.5})
			_root_ring(c.b, 7, 2.4, 1.6, 0.9)
			_autumn("bear", c.b, 18, 1.3, {p = v4(2.2, 0.2, 1.6, 1.5)})
			return true
		[0, 14]:   # the bear goes in a swirl of leaves
			_autumn("gone", c.b, 16, 1.2, {move = Kit.SWIRL, p = v4(6.0, 2.0, 0.4, 3.0), life = 0.7})
			return true
		[1, 2]:    # Spirit Link: two green cords wind round each other from him to the bear
			var len := maxf(c.len, 0.5)
			for k in 2:
				kit.play(Kit.one("helix"), c.a + up(1.5), 0.0, {look = Kit.RIBBON, move = Kit.FLOAT, p = v4(), basis = Kit.along(c.b - c.a, Vector3.ONE) * Basis(Vector3.BACK, k * PI), size = Vector3(0.75, 0.75, len), tint = Color(0.25, 0.6, 0.2), tint2 = Color(0.88, 1.0, 0.7), spin = 0.0, life = maxf(c.dur, 0.7), pop = 0.1, air = true, reach = 3.0})
			kit.mark(Kit.PAWPRINT, c.b, Vector2(2.0, 2.0), PI, {tint = CLAW_GREEN, tint2 = MOSS, life = 1.0, grow = 0.12})
			_autumn("linka", c.a, 8, 1.0)
			return true
		[2, 3]:
			var v := who(c.a, 14)
			roar(c.a, v.yaw if v != null else c.yaw, c.r)
			return true
		[2, 9]:
			_autumn("cowed", c.b, 7, 0.6, {life = 0.6})
			return true
		[3, 4]:    # True Form: the turf heaves up all round him on roots, leaves whirling out of it
			kit.mark(Kit.ROOTS, c.a, Vector2(c.r, c.r), 0.0, {tint = Color(0.4, 0.27, 0.16), tint2 = Color(0.36, 0.46, 0.18), life = 1.3, grow = 0.16, out = 0.45, clear = 0.6})
			var turf := Kit.cluster("heave:%d" % key(c.r), "clod", func(l: Kit.Layout) -> void:
				for ring in 2:
					var n := 7 + 4 * ring
					for k in n:
						var a := TAU * (k + 0.5 * ring + l.f(-0.15, 0.15)) / n
						l.add(Kit.out(a, c.r * (0.42 + 0.38 * ring), 0.45 - 0.2 * ring), Kit.leaning(a, 0.75 - 0.25 * ring, Vector3.ONE * l.f(1.7, 2.3) * (1.0 - 0.2 * ring), l.f(0, 6)), 0.07 * ring, 1.0, l.shade(Color.WHITE)))
			kit.play(turf, c.a, 0.0, {p = v4(0.12, 1.6), tint2 = Color(0.5, 0.42, 0.36), life = 0.85, out = 0.28, reach = c.r + 1.5})
			_root_ring(c.a, 8, c.r * 1.05, 3.4, 0.95)
			thrown("clod", c.a, 10, 1.0, 0.45, 0.8, 5.0, 9.0, {life = 0.85})
			_autumn("form", c.a, 34, 2.0, {move = Kit.SWIRL, p = v4(6.5, 3.4, 1.0, 3.0), size = 1.5, glow = 0.15, life = 1.0})
			shake(c.a, 0.3)
			return true
		[3, 12]:
			return true
	return false

# ------------------------------------------------------------------ Vespera

## Souls wind up out of a spot.
func _rising(at: Vector3, n: int, r: float, size: float, o := {}) -> void:
	var mm := Kit.cluster("rising:%d:%d" % [n, key(r)], "wisp", func(l: Kit.Layout) -> void:
		for k in n:
			var a := TAU * k / n
			l.add(Kit.out(a, r, 0.3 + 0.3 * (k % 3)), Basis(Vector3.UP, a + PI * 0.5) * Basis(Vector3.RIGHT, -0.95) * Basis.from_scale(Vector3.ONE * size * 1.5), 0.04 * k))
	var d := {look = Kit.GHOST, move = Kit.SWIRL, p = v4(4.0, 3.2, 0.5, 0.0), pop = 0.1, tint = SOUL, tint2 = SOUL_PALE, life = 0.8, out = 0.25, reach = r + 2.0}
	d.merge(o, true)
	kit.play(mm, at, 0.0, d)

func _vespera(c: Cast) -> bool:
	match [c.slot, c.kind]:
		[0, 20]:   # Grave Chill: a headstone stands up behind its victim
			kit.mark(Kit.GRAVE, c.b, Vector2(1.7, 2.6), 0.0, {tint = SOUL, tint2 = SOUL_PALE, life = 1.2, grow = 0.12, out = 0.4})
			stand("grave", c.b + Vector3(0, 0, -1.9), 0.0, Vector3(2.5, 2.9, 2.5), {p = v4(0.1, 3.0), life = 1.0, out = 0.25, tint = SLATE.lightened(0.15), tint2 = SLATE_DARK})
			return true
		[0, 19]:   # ... and the warmth it had streams back to her
			souls(c.a, c.b, SOUL)
			return true
		[1, 19]:   # Soul Assumption lands: the souls let go and wind upward
			_rising(c.b, 7, 1.2, 1.15)
			glow(c.b + up(1.1), 3.0, Color(0.5, 0.85, 1.0), 0.14)
			shake(c.b, 0.08)
			return true
		[3, 12]:   # Summon Familiars: a husk of stone shuts, splits open, and souls wind out of it
			kit.mark(Kit.QUAKE, c.b, Vector2(1.9, 1.9), 0.0, {tint = SLATE, tint2 = SOUL, life = 1.1, grow = 0.1, out = 0.4})
			var husk := Kit.cluster("husk", "slab", func(l: Kit.Layout) -> void:
				for ring in 2:
					for k in 5:
						var a := TAU * (k + 0.5 * ring) / 5.0
						l.add(Kit.out(a, 1.0 - 0.45 * ring, 0.7 + 1.05 * ring), Kit.leaning(a, 1.25 - 0.55 * ring, Vector3(1.7, 1.6, 1.6), k), 0.02 * ring, 1.0, l.shade(Color.WHITE)))
			kit.play(husk, c.b, 0.0, {p = v4(0.06, 0.1), tint = SLATE, tint2 = SLATE_DARK, life = 0.24, out = 0.01})
			kit.play(husk, c.b, 0.0, {move = Kit.BURST, p = v4(3.6, 5.5, 20.0, 5.0), tint = SLATE, tint2 = SLATE_DARK, life = 0.8, out = 0.25, delay = 0.22})
			glow(c.b + up(1.2), 4.0, Color(0.4, 0.8, 0.95), 0.4)
			_rising(c.b, 5, 0.7, 1.0, {delay = 0.2, life = 0.9})
			return true
		[3, 18]:   # Stone Form: the gargoyle hits the paving
			stone_slam(c)
			return true
		[3, 7]:
			return true
	return false

func souls(at: Vector3, home: Vector3, col: Color) -> void:
	var mm := Kit.cluster("chillsouls", "wisp", func(l: Kit.Layout) -> void:
		for k in 6:
			l.add(Kit.out(TAU * k / 6.0, l.f(0.3, 1.2), l.f(0.5, 2.2)), Basis.from_scale(Vector3.ONE * l.f(1.1, 1.5)), 0.06 * k))
	kit.play(mm, at, atan2(home.x - at.x, home.z - at.z), {look = Kit.GHOST, move = Kit.GATHER, p = v4(0.5, 1.4, 1.0, 1.0), c = home, pop = 0.08, tint = col, tint2 = SOUL_PALE, life = 0.9, air = true, reach = at.distance_to(home) + 2.0})

## Stone Form's warning: a winged shadow swelling on the stones.
func stone_warning(c: Cast) -> void:
	kit.mark(Kit.SLAB, c.b, Vector2(c.r, c.r), 0.0, {tint = SLATE, tint2 = Color(0.75, 0.6, 1.0), rim = c.rim, life = c.dur, grow = c.dur, out = 0.02, r = v4(1), sim = true, seed = 2.0})

func stone_slam(c: Cast) -> void:
	kit.mark(Kit.SLAB, c.b, Vector2(c.r, c.r), 0.0, {tint = SLATE, tint2 = Color(0.75, 0.6, 1.0), life = 1.15, grow = 0.02, out = 0.45, clear = 0.45, seed = 2.0})
	var mm := Kit.cluster("pavers:%d" % key(c.r), "slab", func(l: Kit.Layout) -> void:
		for k in 15:
			var a := TAU * (k + l.f(-0.2, 0.2)) / 15.0
			l.add(Kit.out(a, c.r * l.f(0.6, 0.92), 0.15), Kit.leaning(a, -0.75, Vector3(1.5, 1.6, 1.2), l.f(-0.4, 0.4)), 0.02, 1.0, l.shade(Color.WHITE)))
	kit.play(mm, c.b, 0.0, {p = v4(0.06, 1.0), tint = SLATE, tint2 = SLATE_DARK, life = 0.6, out = 0.22, reach = c.r + 1.0})
	thrown("slab", c.b, 12, 1.2, 0.5, 0.9, c.r * 1.3, 8.0, {tint = SLATE, tint2 = SLATE_DARK, life = 0.8})
	_rising(c.b, 6, c.r * 0.45, 1.2)
	shake(c.b, 0.3)
