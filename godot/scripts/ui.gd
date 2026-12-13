class_name Ui
## Immediate-mode drawing kit for the HUD and menus: fonts (Cinzel display, Manrope body),
## framed panels in dark slate and warm gold, bars, text with outlines, procedural icons.

const INK := Defs.INK
const GOLD := Defs.GOLD
const LIGHT := Defs.LIGHT
const SOFT := Defs.SOFT

static var _display: Font
static var _body: Font
static var _bold: Font
static var _boxes := {}
static var _fan_idx := PackedInt32Array()   # cooldown sweep: fan indices and points, reused
static var _fan_pts := PackedVector2Array()

static func _load_font(path: String) -> Font:
	if ResourceLoader.exists(path):
		var f = load(path)
		if f is Font:
			return f
	return ThemeDB.fallback_font

static func display() -> Font:
	if _display == null:
		var base := _load_font("res://assets/game/fonts/cinzel.ttf")
		var v := FontVariation.new()
		v.base_font = base
		v.variation_embolden = 0.35
		v.spacing_glyph = 1
		_display = v
	return _display

static func body() -> Font:
	if _body == null:
		_body = _load_font("res://assets/game/fonts/manrope.ttf")
	return _body

static func bold() -> Font:
	if _bold == null:
		var v := FontVariation.new()
		v.base_font = body()
		v.variation_embolden = 0.7
		_bold = v
	return _bold

## Framed panel: dark fill, thin gold (or given) border, soft drop shadow, inner highlight.
static func panel(ci: CanvasItem, r: Rect2, fill := INK, border := GOLD, radius := 6, width := 2, shadow := true) -> void:
	var key := hash(fill) ^ (hash(border) * 31) ^ (radius << 4) ^ (width << 12) ^ (int(shadow) << 20)
	var sb: StyleBoxFlat = _boxes.get(key)
	if sb == null or sb.bg_color != fill or sb.border_color != border or sb.border_width_top != width \
			or sb.corner_radius_top_left != radius or (sb.shadow_size > 0) != shadow:
		sb = StyleBoxFlat.new()
		sb.bg_color = fill
		sb.border_color = border
		sb.set_border_width_all(width)
		sb.set_corner_radius_all(radius)
		sb.anti_aliasing = true
		if shadow:
			sb.shadow_color = Color(0, 0, 0, 0.45)
			sb.shadow_size = 10
			sb.shadow_offset = Vector2(0, 3)
		_boxes[key] = sb
	ci.draw_style_box(sb, r)
	# inner top highlight, like bevelled metal trim
	if width > 0 and r.size.y > 20:
		ci.draw_line(r.position + Vector2(radius + 2, width + 1), Vector2(r.end.x - radius - 2, r.position.y + width + 1),
			Color(border, border.a * 0.35), 1.0)

## Ornate console frame: double gold line with corner studs.
static func frame(ci: CanvasItem, r: Rect2, fill := INK) -> void:
	panel(ci, r, fill, Defs.GOLD_DEEP, 8, 2)
	var inner := r.grow(-5)
	ci.draw_rect(inner, Color(GOLD, 0.28), false, 1.0)
	for c in [r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]:
		ci.draw_circle(c, 5.0, Defs.GOLD_DEEP)
		ci.draw_circle(c, 3.0, GOLD)

static func text(ci: CanvasItem, s: String, pos: Vector2, size: int, color := LIGHT, font: Font = null,
		align := HORIZONTAL_ALIGNMENT_LEFT, width := -1.0, outline := 0) -> void:
	if font == null:
		font = body()
	if outline > 0:
		ci.draw_string_outline(font, pos, s, align, width, size, outline, Color(0, 0, 0, color.a * 0.85))
	ci.draw_string(font, pos, s, align, width, size, color)

## Text centred on x at baseline y.
static func mid(ci: CanvasItem, s: String, x: float, y: float, size: int, color := LIGHT, font: Font = null, outline := 0) -> void:
	if font == null:
		font = body()
	var w := font.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	text(ci, s, Vector2(x - w * 0.5, y), size, color, font, HORIZONTAL_ALIGNMENT_LEFT, -1, outline)

static func right(ci: CanvasItem, s: String, x: float, y: float, size: int, color := LIGHT, font: Font = null, outline := 0) -> void:
	if font == null:
		font = body()
	var w := font.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	text(ci, s, Vector2(x - w, y), size, color, font, HORIZONTAL_ALIGNMENT_LEFT, -1, outline)

static func width_of(s: String, size: int, font: Font = null) -> float:
	if font == null:
		font = body()
	return font.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x

## Fit text into `max_w`, centred on x: drawn at `size` and scaled down (never below the
## look of size 10), so no new glyph size is rasterised mid-match.
static func fit(ci: CanvasItem, s: String, x: float, y: float, size: int, color: Color, max_w: float, font: Font = null) -> void:
	var w := width_of(s, size, font)
	if w <= max_w:
		mid(ci, s, x, y, size, color, font)
		return
	var k := maxf(max_w / w, 10.0 / size)
	ci.draw_set_transform(Vector2(x, y), 0.0, Vector2(k, k))
	mid(ci, s, 0.0, 0.0, size, color, font)
	ci.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)

## Glossy bar with a darker back, a top sheen and an optional trailing chunk.
static func bar(ci: CanvasItem, r: Rect2, frac: float, color: Color, trail := -1.0, back := Color(0.04, 0.06, 0.08, 0.92)) -> void:
	ci.draw_rect(r, back)
	frac = clampf(frac, 0.0, 1.0)
	if trail > frac:
		ci.draw_rect(Rect2(r.position + Vector2(r.size.x * frac, 0), Vector2(r.size.x * (minf(trail, 1.0) - frac), r.size.y)), Color(1, 0.95, 0.8, 0.85))
	var f := Rect2(r.position, Vector2(r.size.x * frac, r.size.y))
	ci.draw_rect(f, color)
	ci.draw_rect(Rect2(f.position, Vector2(f.size.x, maxf(r.size.y * 0.38, 1.0))), Color(1, 1, 1, 0.16))
	ci.draw_rect(Rect2(f.position + Vector2(0, r.size.y * 0.72), Vector2(f.size.x, r.size.y * 0.28)), Color(0, 0, 0, 0.18))

## Radial cooldown sweep over a square (dark wedge for the remaining fraction).
## Drawn as one indexed triangle fan (no triangulation, so clamped points that coincide
## at the corners raise no degenerate-polygon errors).
static func sweep(ci: CanvasItem, r: Rect2, remaining: float, color := Color(0, 0, 0, 0.62)) -> void:
	if remaining <= 0.0:
		return
	const STEPS := 40
	if _fan_idx.is_empty():
		for k in STEPS:
			_fan_idx.append(0)
			_fan_idx.append(k + 1)
			_fan_idx.append(k + 2)
		_fan_pts.resize(STEPS + 2)
	var c := r.get_center()
	var rad := r.size.length() * 0.5
	_fan_pts[0] = c
	for k in STEPS + 1:
		var a := -PI * 0.5 + TAU * remaining * float(k) / STEPS
		var p := c + Vector2(cos(a), sin(a)) * rad
		_fan_pts[k + 1] = Vector2(clampf(p.x, r.position.x, r.end.x), clampf(p.y, r.position.y, r.end.y))
	RenderingServer.canvas_item_add_triangle_array(ci.get_canvas_item(), _fan_idx, _fan_pts, PackedColorArray([color]))

## Procedural spell glyph inside rect r (glyph from Defs.SPELL_GLYPHS).
static func spell_icon(ci: CanvasItem, r: Rect2, hero: int, slot: int, ready: bool) -> void:
	hero = clampi(hero, 0, Defs.SPELL_COLORS.size() - 1)
	var col: Color = Defs.SPELL_COLORS[hero][slot]
	var dim := 1.0 if ready else 0.45
	# gradient background with a soft radial glow behind the glyph
	var top := col.darkened(0.55) * Color(dim, dim, dim)
	var bot := col.darkened(0.85)
	var pts := PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)])
	ci.draw_polygon(pts, PackedColorArray([top, top.lightened(0.1), bot, bot]))
	var c := r.get_center()
	var s := r.size.x * 0.5
	ci.draw_circle(c, s * 0.62, Color(col, 0.10 * dim))
	var g := Color(col.lightened(0.35), 0.95 * dim)
	var soft := Color(g, 0.45 * dim)
	glyph(ci, Defs.SPELL_GLYPHS[hero][slot], c, s, g, soft)

## One spell glyph centred on c, half-size s.
static func glyph(ci: CanvasItem, kind: String, c: Vector2, s: float, g: Color, soft: Color) -> void:
	var P := func(x: float, y: float) -> Vector2: return c + Vector2(x, y) * s
	match kind:
		"arrow":
			ci.draw_line(P.call(-0.6, 0.6), P.call(0.55, -0.55), g, 4.0, true)
			ci.draw_colored_polygon(PackedVector2Array([P.call(0.62, -0.62), P.call(0.18, -0.5), P.call(0.5, -0.18)]), g)
			for k in 3:
				var o := -0.6 + k * 0.12
				ci.draw_line(P.call(o, -o), P.call(o - 0.18, -o), g, 2.0, true)
		"wind":
			for k in 3:
				var y := -0.35 + k * 0.35
				ci.draw_arc(P.call(-0.1 + k * 0.08, y), s * (0.42 - k * 0.06), PI * 0.9, PI * 2.1, 16, g if k == 1 else soft, 3.0, true)
		"chevrons":
			for k in 3:
				var x0 := -0.55 + k * 0.38
				ci.draw_polyline(PackedVector2Array([P.call(x0, -0.42), P.call(x0 + 0.3, 0), P.call(x0, 0.42)]), Color(g, 0.45 + 0.27 * k), 4.0, true)
		"rain", "meteor":
			ci.draw_circle(P.call(0, 0.3), s * 0.28, soft)
			ci.draw_arc(P.call(0, 0.3), s * 0.42, 0, TAU, 32, g, 2.5, true)
			if kind == "meteor":
				ci.draw_circle(P.call(0.3, -0.42), s * 0.18, g)
				ci.draw_line(P.call(0.3, -0.42), P.call(-0.15, 0.1), soft, 5.0, true)
			else:
				for k in 3:
					var x := (k - 1) * 0.35
					ci.draw_line(P.call(x - 0.15, -0.7), P.call(x * 0.4, 0.05), g, 3.0, true)
		"crescent", "whirl":
			ci.draw_arc(c, s * 0.55, -PI * 0.15, PI * 1.05, 24, g, 5.0, true)
			ci.draw_arc(c, s * 0.36, -PI * 0.1, PI * 0.9, 20, soft, 3.0, true)
			if kind == "whirl":
				ci.draw_arc(c, s * 0.55, PI * 1.2, PI * 1.9, 12, g, 5.0, true)
				ci.draw_circle(c, s * 0.12, g)
		"shield":
			var sh := PackedVector2Array([P.call(-0.45, -0.55), P.call(0.45, -0.55), P.call(0.42, 0.05), P.call(0, 0.62), P.call(-0.42, 0.05)])
			ci.draw_colored_polygon(sh, soft)
			sh.append(sh[0])
			ci.draw_polyline(sh, g, 3.0, true)
			ci.draw_line(P.call(0, -0.45), P.call(0, 0.45), g, 2.0, true)
		"charge":
			ci.draw_line(P.call(-0.6, 0.35), P.call(0.25, 0.35), soft, 5.0, true)
			ci.draw_colored_polygon(PackedVector2Array([P.call(0.05, 0.05), P.call(0.6, 0.35), P.call(0.05, 0.65)]), g)
			for k in 3:
				var a := -PI * 0.5 + (k - 1) * 0.6
				ci.draw_line(P.call(0.2, -0.2) + Vector2(cos(a), sin(a)) * s * 0.18, P.call(0.2, -0.2) + Vector2(cos(a), sin(a)) * s * 0.42, g, 2.5, true)
		"quake", "ring":
			ci.draw_arc(P.call(0, 0.15), s * 0.6, 0, TAU, 32, soft, 3.0, true)
			ci.draw_arc(P.call(0, 0.15), s * 0.32, 0, TAU, 24, g, 3.0, true)
			if kind == "quake":
				ci.draw_polyline(PackedVector2Array([P.call(-0.6, 0.0), P.call(-0.25, 0.2), P.call(0.0, -0.1), P.call(0.3, 0.25), P.call(0.6, -0.05)]), g, 3.0, true)
			else:
				for k in 6:
					var a := TAU * k / 6.0
					var q: Vector2 = P.call(0, 0.15) + Vector2(cos(a), sin(a) * 0.8) * s * 0.6
					ci.draw_colored_polygon(PackedVector2Array([q + Vector2(-0.1, 0) * s, q + Vector2(0.1, 0) * s, q + Vector2(0, -0.3) * s]), g)
		"lance", "frost":
			for k in 6:
				var a := TAU * k / 6.0 + PI / 6.0
				ci.draw_line(c, c + Vector2(cos(a), sin(a)) * s * 0.62, g, 3.0, true)
				ci.draw_line(c + Vector2(cos(a), sin(a)) * s * 0.38, c + Vector2(cos(a + 0.5), sin(a + 0.5)) * s * 0.5, soft, 2.0, true)
			ci.draw_circle(c, s * 0.14, g)
		"heal":
			ci.draw_rect(Rect2(P.call(-0.14, -0.55), Vector2(0.28, 1.1) * s), g)
			ci.draw_rect(Rect2(P.call(-0.55, -0.14), Vector2(1.1, 0.28) * s), g)
			ci.draw_arc(c, s * 0.68, 0, TAU, 32, soft, 2.0, true)
		"blink":
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.45, -0.1), P.call(-0.25, -0.45), P.call(-0.05, -0.1), P.call(-0.25, 0.25)]), soft)
			ci.draw_colored_polygon(PackedVector2Array([P.call(0.05, 0.1), P.call(0.3, -0.3), P.call(0.55, 0.1), P.call(0.3, 0.5)]), g)
			for k in 4:
				ci.draw_circle(P.call(-0.2 + k * 0.12, 0.25 - k * 0.12), s * 0.04, soft)
		"boulder", "orb":
			ci.draw_circle(c, s * 0.42, soft)
			ci.draw_circle(c, s * 0.3, g)
			ci.draw_circle(P.call(-0.1, -0.12), s * 0.1, Color(1, 1, 1, 0.6 * g.a))
			if kind == "orb":
				for k in 3:
					ci.draw_line(P.call(-0.3 - k * 0.12, 0.3 + k * 0.1), P.call(-0.65 - k * 0.1, 0.55 + k * 0.08), soft, 3.0, true)
		"smoke":
			for k in 4:
				ci.draw_circle(P.call(-0.3 + k * 0.2, 0.15 - sin(k * 1.7) * 0.2), s * (0.25 - k * 0.02), soft)
			ci.draw_arc(c, s * 0.5, PI * 0.2, PI * 1.6, 20, g, 2.5, true)
		"drop":
			ci.draw_colored_polygon(PackedVector2Array([P.call(0, -0.6), P.call(0.32, 0.05), P.call(0.25, 0.35), P.call(0, 0.48), P.call(-0.25, 0.35), P.call(-0.32, 0.05)]), g)
			ci.draw_circle(P.call(-0.08, 0.15), s * 0.08, Color(1, 1, 1, 0.5 * g.a))
		"eye":
			var eye := PackedVector2Array()
			for k in 17:
				var t := float(k) / 16.0 * TAU
				eye.append(c + Vector2(cos(t) * 0.62, sin(t) * 0.3 * (1.0 if t < PI else 1.0)) * s)
			ci.draw_polyline(eye, g, 3.0, true)
			ci.draw_circle(c, s * 0.2, g)
			ci.draw_circle(c, s * 0.08, Color(0, 0, 0, 0.8))
		"flame":
			ci.draw_colored_polygon(PackedVector2Array([P.call(0, -0.65), P.call(0.25, -0.2), P.call(0.42, 0.2), P.call(0.25, 0.55), P.call(-0.25, 0.55), P.call(-0.42, 0.2), P.call(-0.15, -0.05)]), soft)
			ci.draw_colored_polygon(PackedVector2Array([P.call(0.02, -0.3), P.call(0.2, 0.15), P.call(0.12, 0.45), P.call(-0.12, 0.45), P.call(-0.2, 0.15)]), g)
		"vine":
			var pts := PackedVector2Array()
			for k in 25:
				var t := float(k) / 24.0
				pts.append(P.call(-0.6 + t * 1.2, sin(t * TAU * 1.5) * 0.3))
			ci.draw_polyline(pts, g, 4.0, true)
			for k in 3:
				var q: Vector2 = P.call(-0.35 + k * 0.35, -0.3 if k % 2 == 0 else 0.3)
				ci.draw_colored_polygon(PackedVector2Array([q, q + Vector2(0.18, -0.1) * s, q + Vector2(0.08, 0.12) * s]), soft)
		"tree":
			ci.draw_rect(Rect2(P.call(-0.08, 0.05), Vector2(0.16, 0.55) * s), g)
			ci.draw_circle(P.call(0, -0.18), s * 0.38, soft)
			ci.draw_circle(P.call(-0.18, -0.05), s * 0.22, g)
			ci.draw_circle(P.call(0.2, -0.28), s * 0.2, g)
		"fist":
			ci.draw_rect(Rect2(P.call(-0.38, -0.3), Vector2(0.76, 0.55) * s), g)
			for k in 4:
				ci.draw_line(P.call(-0.38 + k * 0.19, -0.3), P.call(-0.38 + k * 0.19, 0.0), Color(0, 0, 0, 0.5), 2.0)
			ci.draw_rect(Rect2(P.call(-0.25, 0.25), Vector2(0.5, 0.35) * s), soft)
		"skull":
			ci.draw_circle(P.call(0, -0.1), s * 0.42, g)
			ci.draw_rect(Rect2(P.call(-0.22, 0.2), Vector2(0.44, 0.3) * s), g)
			ci.draw_circle(P.call(-0.16, -0.1), s * 0.11, Color(0, 0, 0, 0.75))
			ci.draw_circle(P.call(0.16, -0.1), s * 0.11, Color(0, 0, 0, 0.75))
			ci.draw_arc(c, s * 0.68, 0, TAU, 32, soft, 2.0, true)
		"thorns":
			# Wrath of the Grove: a ring of hooked thorns bursting outwards
			ci.draw_arc(c, s * 0.3, 0, TAU, 24, g, 3.0, true)
			for k in 8:
				var d := Vector2.from_angle(TAU * k / 8.0 + PI / 8.0)
				var base: Vector2 = c + d * s * 0.3
				var tip: Vector2 = c + d.rotated(0.38) * s * 0.7
				var n := d.orthogonal() * s * 0.09
				ci.draw_colored_polygon(PackedVector2Array([base + n, base - n, tip]), g if k % 2 == 0 else soft)
			ci.draw_circle(c, s * 0.13, soft)
		"wraiths":
			# Wraith Swarm: three hooded spirits trailing wisps round a centre
			ci.draw_arc(c, s * 0.52, 0, TAU, 32, soft, 2.0, true)
			for k in 3:
				var d := Vector2.from_angle(TAU * k / 3.0 - PI * 0.5)
				var head: Vector2 = c + d * s * 0.36
				var tail: Vector2 = head - d.orthogonal() * s * 0.5 - d * s * 0.08
				ci.draw_colored_polygon(PackedVector2Array([head + d * s * 0.15, head - d * s * 0.15, tail]), soft)
				ci.draw_circle(head, s * 0.15, g)
				var eye := d.orthogonal() * s * 0.05
				ci.draw_circle(head + eye - d * s * 0.02, s * 0.035, Color(0, 0, 0, 0.8))
				ci.draw_circle(head - eye - d * s * 0.02, s * 0.035, Color(0, 0, 0, 0.8))
		"cone":
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.55, 0.05), P.call(0.55, -0.55), P.call(0.55, 0.65)]), soft)
			for k in 3:
				ci.draw_circle(P.call(0.2 + k * 0.12, -0.2 + k * 0.25), s * 0.07, g)
			ci.draw_circle(P.call(-0.55, 0.05), s * 0.12, g)
		_:
			ci.draw_arc(c, s * 0.55, 0, TAU, 32, g, 3.0, true)

## Item colours, in SimBridge.shop() order.
const ITEM_COLS := [Color8(255, 140, 80), Color8(140, 180, 220), Color8(170, 150, 255), Color8(170, 220, 120),
	Color8(230, 80, 90), Color8(120, 200, 255),
	Color8(255, 168, 96), Color8(168, 184, 200), Color8(196, 140, 255), Color8(130, 228, 176),
	Color8(240, 72, 108), Color8(126, 196, 255),
	# upgrades with a use (12-14): Clearwater Charm, Wayglass Shard, Hearthward Lantern
	Color8(110, 220, 230), Color8(200, 170, 255), Color8(255, 196, 110),
	# components (15-24): belt, sash, torc, vest, sprig, bead, gloves; the hidden shops'
	# silk, core and heartstone
	Color8(214, 160, 104), Color8(150, 226, 200), Color8(150, 170, 255), Color8(150, 120, 96),
	Color8(126, 214, 110), Color8(176, 206, 255), Color8(222, 120, 150), Color8(178, 124, 230),
	Color8(255, 150, 60), Color8(236, 110, 200),
	# upgrades (25-35): Hasteweave Boots, Sunstride Sabatons, Dawnchime Censer, Hushfall
	# Scepter, Frostveil Halo, Twinlight Mirror, Bloodmoon Fang, Dawnsplitter, Stonefall Maul,
	# Wraithsilk Cloak, Horizon Glaive
	Color8(236, 120, 150), Color8(255, 206, 110), Color8(250, 220, 150), Color8(170, 130, 255),
	Color8(150, 220, 255), Color8(220, 230, 255), Color8(220, 50, 70), Color8(255, 190, 90),
	Color8(170, 160, 150), Color8(160, 130, 220), Color8(255, 170, 110),
	# consumables (36-38): Dawnmilk Flask, Duskberry Tea, Sunflare Powder
	Color8(250, 236, 220), Color8(150, 120, 220), Color8(255, 200, 90)]

## Upgrades get a gold frame: the first six's upgrades, the actives and 25-35.
static func is_upgrade_icon(idx: int) -> bool:
	return (idx >= 6 and idx <= 14) or (idx >= 25 and idx <= 35)

static func _shape(ci: CanvasItem, pts: PackedVector2Array, fill: Color, edge := Color(0.025, 0.035, 0.05, 0.9), width := 1.2) -> void:
	ci.draw_colored_polygon(pts, fill)
	if width > 0.0:
		pts.append(pts[0])
		ci.draw_polyline(pts, edge, width, true)

static func _item_sword(ci: CanvasItem, P: Callable, col: Color, gold := false, heavy := false) -> void:
	var blade := PackedVector2Array()
	if heavy:
		blade = PackedVector2Array([P.call(-0.46, 0.18), P.call(0.18, -0.62), P.call(0.58, -0.78),
			P.call(0.7, -0.54), P.call(0.28, 0.12), P.call(-0.08, 0.5)])
	else:
		blade = PackedVector2Array([P.call(-0.4, 0.26), P.call(0.44, -0.54), P.call(0.68, -0.72),
			P.call(0.56, -0.36), P.call(-0.12, 0.52)])
	_shape(ci, blade, col.lightened(0.25), Defs.GOLD_DEEP if gold else Color(0.08, 0.07, 0.08), 1.4)
	_shape(ci, PackedVector2Array([P.call(-0.4, 0.26) if not heavy else P.call(-0.46, 0.18),
		P.call(0.58, -0.68), P.call(0.28, -0.2), P.call(-0.12, 0.52)]), col.lightened(0.52), Color(0, 0, 0, 0), 0.0)
	ci.draw_line(P.call(-0.22, 0.38), P.call(0.54, -0.56), col.darkened(0.35), 1.2, true)
	var guard := Defs.GOLD if gold else Color8(222, 184, 125)
	ci.draw_line(P.call(-0.6, 0.18), P.call(-0.06, 0.64), Color(0.03, 0.025, 0.025), 5.0, true)
	ci.draw_line(P.call(-0.6, 0.18), P.call(-0.06, 0.64), guard, 3.0, true)
	ci.draw_line(P.call(-0.32, 0.46), P.call(-0.66, 0.76), Color8(74, 45, 35), 5.0, true)
	ci.draw_line(P.call(-0.42, 0.56), P.call(-0.56, 0.68), guard.darkened(0.2), 1.5, true)
	ci.draw_circle(P.call(-0.68, 0.78), 2.5, guard)
	if heavy:
		ci.draw_circle(P.call(0.12, -0.35), 2.0, Defs.GOLD)
		ci.draw_circle(P.call(0.3, -0.48), 1.6, Defs.GOLD)

static func _item_shield(ci: CanvasItem, P: Callable, col: Color, gold := false) -> void:
	var edge := Defs.GOLD if gold else col.lightened(0.45)
	_shape(ci, PackedVector2Array([P.call(-0.58, -0.58), P.call(0.58, -0.58), P.call(0.5, 0.14),
		P.call(0, 0.7), P.call(-0.5, 0.14)]), col.darkened(0.35), Color(0.02, 0.03, 0.05), 2.0)
	_shape(ci, PackedVector2Array([P.call(-0.45, -0.46), P.call(0, -0.46), P.call(0, 0.52),
		P.call(-0.38, 0.08)]), col.lightened(0.22), edge, 1.2)
	_shape(ci, PackedVector2Array([P.call(0, -0.46), P.call(0.45, -0.46), P.call(0.38, 0.08),
		P.call(0, 0.52)]), col, edge, 1.2)
	ci.draw_line(P.call(0, -0.42), P.call(0, 0.5), edge, 1.4, true)
	for x in [-0.34, 0.34]:
		ci.draw_circle(P.call(x, -0.32), 1.8, edge)

static func _item_prism(ci: CanvasItem, P: Callable, col: Color) -> void:
	ci.draw_line(P.call(-0.82, -0.18), P.call(-0.25, 0.02), Color(1, 0.95, 0.8, 0.8), 2.0, true)
	for k in 3:
		ci.draw_line(P.call(0.18, 0.12), P.call(0.8, -0.24 + k * 0.22),
			[Color8(255, 130, 150), Color8(190, 160, 255), Color8(110, 210, 255)][k], 1.6, true)
	_shape(ci, PackedVector2Array([P.call(-0.42, -0.5), P.call(0.34, 0.38), P.call(-0.56, 0.28)]), col.darkened(0.25), col.lightened(0.5), 1.3)
	_shape(ci, PackedVector2Array([P.call(-0.42, -0.5), P.call(-0.08, 0.08), P.call(-0.56, 0.28)]), col.lightened(0.45), Color(0, 0, 0, 0), 0.0)
	_shape(ci, PackedVector2Array([P.call(-0.42, -0.5), P.call(0.34, 0.38), P.call(-0.08, 0.08)]), col.lightened(0.15), Color(0, 0, 0, 0), 0.0)
	ci.draw_line(P.call(-0.42, -0.5), P.call(-0.08, 0.08), Color(1, 1, 1, 0.65), 1.2, true)

static func _item_boot(ci: CanvasItem, P: Callable, col: Color, gold := false) -> void:
	_shape(ci, PackedVector2Array([P.call(-0.34, -0.66), P.call(0.16, -0.66), P.call(0.16, 0.08),
		P.call(0.66, 0.3), P.call(0.68, 0.54), P.call(-0.34, 0.54)]), col.darkened(0.15), Color(0.025, 0.035, 0.03), 2.0)
	_shape(ci, PackedVector2Array([P.call(-0.24, -0.54), P.call(0.05, -0.54), P.call(0.05, 0.14),
		P.call(0.52, 0.36), P.call(0.1, 0.32), P.call(-0.24, 0.18)]), col.lightened(0.3), Color(0, 0, 0, 0), 0.0)
	var trim := Defs.GOLD if gold else col.lightened(0.5)
	ci.draw_line(P.call(-0.36, -0.62), P.call(0.18, -0.62), trim, 3.0, true)
	ci.draw_line(P.call(-0.38, 0.48), P.call(0.7, 0.48), Color(0.05, 0.055, 0.045), 4.0, true)
	ci.draw_line(P.call(-0.32, 0.42), P.call(0.62, 0.42), trim.darkened(0.15), 1.5, true)
	for k in 3:
		ci.draw_line(P.call(-0.26, -0.34 + k * 0.18), P.call(0.12, -0.26 + k * 0.16), trim, 1.4, true)
	ci.draw_line(P.call(-0.68, 0.06), P.call(-0.46, 0.06), Color(col, 0.7), 1.5, true)
	ci.draw_line(P.call(-0.74, 0.24), P.call(-0.46, 0.24), Color(col, 0.45), 1.5, true)

static func _item_fang(ci: CanvasItem, P: Callable, col: Color) -> void:
	_shape(ci, PackedVector2Array([P.call(-0.38, -0.52), P.call(0.34, -0.44), P.call(0.24, -0.02),
		P.call(0.02, 0.64), P.call(-0.08, 0.76), P.call(-0.14, 0.2), P.call(-0.34, -0.1)]), Color8(241, 222, 190), Color8(86, 42, 46), 1.5)
	_shape(ci, PackedVector2Array([P.call(0.12, -0.4), P.call(0.34, -0.44), P.call(0.24, -0.02),
		P.call(0.02, 0.64), P.call(0.06, 0.06)]), Color8(184, 153, 139), Color(0, 0, 0, 0), 0.0)
	for k in 3:
		ci.draw_line(P.call(-0.38, -0.42 + k * 0.12), P.call(0.26, -0.34 + k * 0.1), col, 2.4, true)
	_shape(ci, PackedVector2Array([P.call(0.48, 0.12), P.call(0.62, 0.38), P.call(0.48, 0.56), P.call(0.34, 0.38)]), col.lightened(0.2), Color(0, 0, 0, 0), 0.0)

static func _item_orb(ci: CanvasItem, c: Vector2, s: float, col: Color, gold := false, satellites := false) -> void:
	ci.draw_circle(c, s * 0.53, Color(0.025, 0.04, 0.09, 0.95))
	ci.draw_circle(c, s * 0.46, col.darkened(0.2))
	ci.draw_circle(c + Vector2(-0.1, -0.12) * s, s * 0.3, col.lightened(0.35))
	ci.draw_arc(c, s * 0.65, -0.2, PI * 1.45, 32, Defs.GOLD if gold else col.lightened(0.4), 1.5, true)
	ci.draw_circle(c + Vector2(-0.17, -0.2) * s, s * 0.1, Color(1, 1, 1, 0.75))
	var q := c + Vector2(0.36, -0.42) * s
	var star := PackedVector2Array()
	for k in 8:
		var d := Vector2.from_angle(-PI * 0.5 + k * PI / 4.0)
		star.append(q + d * s * (0.2 if k % 2 == 0 else 0.055))
	ci.draw_colored_polygon(star, Color(1, 0.98, 0.8))
	if satellites:
		ci.draw_circle(c + Vector2(-0.62, 0.28) * s, s * 0.1, col.lightened(0.45))
		ci.draw_circle(c + Vector2(0.58, 0.34) * s, s * 0.08, Defs.GOLD)

## Illustrated item families. Upgrades reuse the component silhouettes with richer materials.
static func item_icon(ci: CanvasItem, r: Rect2, item: int) -> void:
	var idx := maxi(item, 0)
	var col: Color = ITEM_COLS[idx % ITEM_COLS.size()]
	var top := col.darkened(0.62)
	var bot := col.darkened(0.88)
	ci.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]),
		PackedColorArray([top, top.lightened(0.06), bot, bot]))
	var c := r.get_center()
	var s := r.size.x * 0.5
	var P := func(x: float, y: float) -> Vector2: return c + Vector2(x, y) * s
	ci.draw_circle(c, s * 0.72, Color(col, 0.18 if is_upgrade_icon(idx) else 0.1))
	if idx < 6:
		match idx:
			0: _item_sword(ci, P, col)
			1: _item_shield(ci, P, col)
			2: _item_prism(ci, P, col)
			3: _item_boot(ci, P, col)
			4: _item_fang(ci, P, col)
			5: _item_orb(ci, c, s, col)
	elif idx < 12:
		_upgrade_icon(ci, r, idx, col)
	elif idx < 15:
		_active_icon(ci, r, idx, col)
	elif idx < 25:
		_part_icon(ci, P, c, s, idx, col)
	elif idx < 36:
		_late_icon(ci, P, c, s, idx, col)
	else:
		_consumable_icon(ci, P, c, s, idx, col)
	if is_upgrade_icon(idx):
		_item_gold_frame(ci, r)
	else:
		ci.draw_rect(r.grow(-1.0), Color(col.lightened(0.4), 0.22), false, 1.0)

## Placeholder glyphs for the active items (shop 12-14), ringed so they read as
## usable: a droplet charm, a shard with a step arrow, a lantern.
static func _active_icon(ci: CanvasItem, r: Rect2, item: int, col: Color) -> void:
	var c := r.get_center()
	var s := r.size.x * 0.5
	var P := func(x: float, y: float) -> Vector2: return c + Vector2(x, y) * s
	var g := col.lightened(0.3)
	var lw := maxf(1.0, s * 0.08)
	ci.draw_arc(c, s * 0.78, 0.0, TAU, 32, Color(col, 0.55), lw, true)
	match item:
		12:  # Clearwater Charm: a droplet
			ci.draw_circle(P.call(0, 0.15), s * 0.36, g)
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.31, 0.0), P.call(0, -0.6), P.call(0.31, 0.0)]), g)
			ci.draw_circle(P.call(-0.12, 0.05), s * 0.1, Color(1, 1, 1, 0.75))
		13:  # Wayglass Shard: a tall shard and a step arrow
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.3, 0.55), P.call(-0.12, -0.55), P.call(0.06, 0.55)]), g)
			ci.draw_line(P.call(0.12, 0.0), P.call(0.55, 0.0), Color(1, 1, 1, 0.85), lw, true)
			ci.draw_colored_polygon(PackedVector2Array([P.call(0.4, -0.15), P.call(0.6, 0.0), P.call(0.4, 0.15)]), Color(1, 1, 1, 0.85))
		_:  # Hearthward Lantern: a lantern with its flame
			ci.draw_rect(Rect2(P.call(-0.3, -0.35), Vector2(0.6, 0.8) * s), g)
			ci.draw_rect(Rect2(P.call(-0.18, -0.22), Vector2(0.36, 0.54) * s), col.darkened(0.5))
			ci.draw_circle(P.call(0, 0.08), s * 0.13, Color(1, 0.95, 0.7))
			ci.draw_line(P.call(-0.2, -0.5), P.call(0.2, -0.5), g, lw, true)

## Upgrades keep their components' motifs, adding gold metalwork and the second ingredient.
static func _upgrade_icon(ci: CanvasItem, r: Rect2, item: int, col: Color) -> void:
	var c := r.get_center()
	var s := r.size.x * 0.5
	var P := func(x: float, y: float) -> Vector2: return c + Vector2(x, y) * s
	match item:
		6:  # Brightiron Cleaver: the Ember Blade broadened, with two golden forge rivets
			_item_sword(ci, P, col, true, true)
		7:  # Cairnstone Mantle: the Bastion shield built into layered pauldrons
			_shape(ci, PackedVector2Array([P.call(-0.76, -0.3), P.call(-0.36, -0.58), P.call(0.36, -0.58),
				P.call(0.76, -0.3), P.call(0.58, 0.58), P.call(-0.58, 0.58)]), col.darkened(0.45), Defs.GOLD_DEEP, 1.5)
			for side in [-1.0, 1.0]:
				_shape(ci, PackedVector2Array([P.call(side * 0.18, -0.46), P.call(side * 0.68, -0.3),
					P.call(side * 0.58, 0.02), P.call(side * 0.22, -0.06)]), col.lightened(0.18), Defs.GOLD_DEEP, 1.2)
			var Q := func(x: float, y: float) -> Vector2: return P.call(x * 0.72, y * 0.72 + 0.12)
			_item_shield(ci, Q, col, true)
		8:  # Duskglass Diadem: a prism crown with an Astral Orb at its peak
			_shape(ci, PackedVector2Array([P.call(-0.7, 0.42), P.call(-0.64, -0.3), P.call(-0.3, 0.0),
				P.call(0, -0.48), P.call(0.3, 0.0), P.call(0.64, -0.3), P.call(0.7, 0.42)]), Defs.GOLD.darkened(0.12), Defs.GOLD_DEEP.darkened(0.25), 1.5)
			ci.draw_line(P.call(-0.68, 0.3), P.call(0.68, 0.3), Defs.GOLD.lightened(0.35), 2.0, true)
			var Q := func(x: float, y: float) -> Vector2: return P.call(x * 0.62, y * 0.62 + 0.12)
			_item_prism(ci, Q, col)
			_item_orb(ci, P.call(0, -0.5), s * 0.28, Color8(120, 200, 255), true)
		9:  # Galeborne Greaves: Swift Boots with Bastion plating and wind feathers
			var Q := func(x: float, y: float) -> Vector2: return P.call(x * 0.9 + 0.08, y * 0.9)
			_item_boot(ci, Q, col, true)
			for k in 3:
				_shape(ci, PackedVector2Array([P.call(-0.3, -0.38 + k * 0.2), P.call(-0.78, -0.58 + k * 0.18),
					P.call(-0.52, -0.22 + k * 0.2)]), Color(0.82, 0.95, 0.9, 0.9), Defs.GOLD_DEEP, 0.8)
			_shape(ci, PackedVector2Array([P.call(0.02, -0.48), P.call(0.3, -0.48), P.call(0.26, -0.18),
				P.call(0.14, -0.06), P.call(0.02, -0.18)]), Color8(140, 180, 220), Defs.GOLD, 1.0)
		10:  # Gloamfang Saber: an Ember steel crescent with the Thirst Fang as its guard
			_shape(ci, PackedVector2Array([P.call(-0.58, 0.36), P.call(-0.2, 0.08), P.call(0.1, -0.3),
				P.call(0.38, -0.68), P.call(0.68, -0.78), P.call(0.5, -0.4), P.call(0.26, -0.02),
				P.call(-0.04, 0.34), P.call(-0.38, 0.58)]), col.lightened(0.3), Defs.GOLD_DEEP, 1.5)
			ci.draw_line(P.call(-0.38, 0.4), P.call(0.48, -0.56), Color(1, 0.85, 0.8, 0.7), 1.4, true)
			ci.draw_line(P.call(-0.58, 0.26), P.call(-0.18, 0.62), Defs.GOLD, 3.0, true)
			ci.draw_line(P.call(-0.42, 0.48), P.call(-0.7, 0.72), Color8(74, 45, 35), 5.0, true)
			var Q := func(x: float, y: float) -> Vector2: return P.call(-0.3 + x * 0.34, 0.12 + y * 0.34)
			_item_fang(ci, Q, col)
			_shape(ci, PackedVector2Array([P.call(0.42, 0.2), P.call(0.56, 0.46), P.call(0.42, 0.64), P.call(0.28, 0.46)]), Defs.BLOOD_C, Color(0, 0, 0, 0), 0.0)
		11:  # Starwell Orb: two Astral Orbs bound into a golden celestial instrument
			_item_orb(ci, c, s, col, true, true)
			ci.draw_arc(c, s * 0.72, PI * 0.65, PI * 1.8, 32, Defs.GOLD.lightened(0.2), 1.4, true)

## Components 15-24: a belt, a feathered sash, a torc, a vest, a sprig, a bead, gloves,
## and the hidden shops' silk, sun core and heartstone.
static func _part_icon(ci: CanvasItem, P: Callable, c: Vector2, s: float, idx: int, col: Color) -> void:
	var dark := Color(0.025, 0.035, 0.05, 0.9)
	var lw := maxf(1.0, s * 0.06)
	match idx:
		15:  # Cairn Belt: a leather band with a square buckle
			_shape(ci, PackedVector2Array([P.call(-0.8, -0.2), P.call(0.8, -0.32), P.call(0.8, 0.12), P.call(-0.8, 0.24)]), col.darkened(0.2), dark, 1.4)
			ci.draw_rect(Rect2(P.call(-0.2, -0.38), Vector2(0.42, 0.6) * s), Color8(222, 190, 120), false, lw * 1.6)
			ci.draw_line(P.call(0.0, -0.08), P.call(0.32, -0.12), Color8(222, 190, 120), lw, true)
		16:  # Galefeather Sash: a long feather
			_shape(ci, PackedVector2Array([P.call(-0.6, 0.7), P.call(-0.2, -0.1), P.call(0.35, -0.7), P.call(0.5, -0.5), P.call(0.1, 0.1)]), col, dark, 1.2)
			ci.draw_line(P.call(-0.6, 0.7), P.call(0.42, -0.6), col.lightened(0.5), lw, true)
			for k in 4:
				ci.draw_line(P.call(-0.25 + k * 0.17, 0.0 - k * 0.2), P.call(-0.05 + k * 0.17, 0.12 - k * 0.2), col.darkened(0.3), lw, true)
		17:  # Starlit Torc: an open neck ring with a star at each end
			ci.draw_arc(c, s * 0.52, PI * 0.65, PI * 2.35, 32, col.lightened(0.2), lw * 2.4, true)
			for e in [PI * 0.65, PI * 2.35]:
				var q := c + Vector2.from_angle(e) * s * 0.52
				ci.draw_circle(q, s * 0.12, Color(1, 0.97, 0.8))
		18:  # Duskhide Vest: a sleeveless jerkin
			_shape(ci, PackedVector2Array([P.call(-0.5, -0.62), P.call(-0.16, -0.5), P.call(0.0, -0.2), P.call(0.16, -0.5),
				P.call(0.5, -0.62), P.call(0.6, 0.62), P.call(-0.6, 0.62)]), col, dark, 1.4)
			ci.draw_line(P.call(0, -0.2), P.call(0, 0.6), col.darkened(0.4), lw, true)
			for k in 3:
				ci.draw_circle(P.call(0.1, -0.05 + k * 0.22), s * 0.05, Color8(222, 190, 120))
		19:  # Dewleaf Sprig: a leaf with a drop of dew
			_shape(ci, PackedVector2Array([P.call(-0.55, 0.6), P.call(-0.4, -0.1), P.call(0.1, -0.6), P.call(0.55, -0.65),
				P.call(0.4, -0.1), P.call(-0.1, 0.4)]), col, dark, 1.2)
			ci.draw_line(P.call(-0.55, 0.6), P.call(0.45, -0.55), col.darkened(0.35), lw, true)
			ci.draw_circle(P.call(0.35, 0.35), s * 0.16, Color8(170, 220, 255))
			ci.draw_circle(P.call(0.3, 0.3), s * 0.05, Color(1, 1, 1, 0.8))
		20:  # Moondew Bead: a pale bead under a crescent
			ci.draw_circle(P.call(0, 0.15), s * 0.36, col.darkened(0.15))
			ci.draw_circle(P.call(-0.1, 0.05), s * 0.12, Color(1, 1, 1, 0.7))
			ci.draw_arc(P.call(0, -0.45), s * 0.22, PI * 0.1, PI * 0.9, 12, Color(1, 0.97, 0.85), lw * 1.6, true)
		21:  # Quickthorn Gloves: a glove with thorns on the knuckles
			_shape(ci, PackedVector2Array([P.call(-0.4, 0.65), P.call(-0.45, -0.1), P.call(-0.3, -0.55), P.call(0.35, -0.55),
				P.call(0.5, -0.1), P.call(0.35, 0.65)]), col.darkened(0.2), dark, 1.4)
			for k in 4:
				var x := -0.28 + k * 0.19
				ci.draw_colored_polygon(PackedVector2Array([P.call(x - 0.06, -0.55), P.call(x, -0.78), P.call(x + 0.06, -0.55)]), col.lightened(0.4))
			ci.draw_line(P.call(-0.42, 0.42), P.call(0.38, 0.42), Color8(222, 190, 120), lw * 1.5, true)
		22:  # Penumbra Silk: a fold of shadowy cloth
			_shape(ci, PackedVector2Array([P.call(-0.7, -0.4), P.call(-0.2, -0.6), P.call(0.3, -0.35), P.call(0.7, -0.55),
				P.call(0.6, 0.45), P.call(0.1, 0.65), P.call(-0.35, 0.4), P.call(-0.65, 0.55)]), col.darkened(0.35), col.lightened(0.3), 1.2)
			ci.draw_line(P.call(-0.45, -0.3), P.call(-0.2, 0.45), Color(col.lightened(0.5), 0.6), lw, true)
			ci.draw_line(P.call(0.15, -0.25), P.call(0.35, 0.5), Color(col.lightened(0.5), 0.6), lw, true)
		23:  # Sunforged Core: a glowing sun disc
			for k in 8:
				var d := Vector2.from_angle(k * PI / 4.0)
				ci.draw_line(c + d * s * 0.42, c + d * s * 0.72, col.lightened(0.3), lw * 1.6, true)
			ci.draw_circle(c, s * 0.42, col)
			ci.draw_circle(c, s * 0.26, Color(1, 0.95, 0.7))
		_:  # Eventide Heartstone: a heart-cut gem
			_shape(ci, PackedVector2Array([P.call(0, 0.62), P.call(-0.6, -0.05), P.call(-0.45, -0.5), P.call(-0.12, -0.52),
				P.call(0, -0.3), P.call(0.12, -0.52), P.call(0.45, -0.5), P.call(0.6, -0.05)]), col, dark, 1.4)
			_shape(ci, PackedVector2Array([P.call(0, 0.62), P.call(-0.3, -0.05), P.call(0, -0.3)]), col.lightened(0.35), Color(0, 0, 0, 0), 0.0)
			ci.draw_circle(P.call(-0.3, -0.3), s * 0.07, Color(1, 1, 1, 0.8))

## Upgrades 25-35, gold-trimmed: boots, a censer, a scepter, a halo, a mirror, a fang
## under a red moon, a great sun blade, a maul, a cloak and a glaive.
static func _late_icon(ci: CanvasItem, P: Callable, c: Vector2, s: float, idx: int, col: Color) -> void:
	var dark := Color(0.025, 0.035, 0.05, 0.9)
	var lw := maxf(1.0, s * 0.06)
	match idx:
		25:  # Hasteweave Boots: boots trailing thorny speed lines
			_item_boot(ci, P, col, true)
			for k in 3:
				ci.draw_colored_polygon(PackedVector2Array([P.call(0.3 + k * 0.14, -0.6), P.call(0.37 + k * 0.14, -0.82), P.call(0.44 + k * 0.14, -0.6)]), Defs.GOLD)
		26:  # Sunstride Sabatons: boots under a small sun
			var Q := func(x: float, y: float) -> Vector2: return P.call(x * 0.9 - 0.05, y * 0.9 + 0.08)
			_item_boot(ci, Q, col, true)
			ci.draw_circle(P.call(0.52, -0.55), s * 0.18, Color(1, 0.88, 0.45))
			for k in 6:
				var d := Vector2.from_angle(k * PI / 3.0)
				ci.draw_line(P.call(0.52, -0.55) + d * s * 0.22, P.call(0.52, -0.55) + d * s * 0.32, Color(1, 0.88, 0.45), lw, true)
		27:  # Dawnchime Censer: a hanging bowl with rising smoke
			ci.draw_line(P.call(-0.3, -0.75), P.call(-0.3, -0.1), Defs.GOLD, lw, true)
			ci.draw_line(P.call(0.3, -0.75), P.call(0.3, -0.1), Defs.GOLD, lw, true)
			_shape(ci, PackedVector2Array([P.call(-0.55, -0.1), P.call(0.55, -0.1), P.call(0.35, 0.45), P.call(-0.35, 0.45)]), col.darkened(0.25), Defs.GOLD_DEEP, 1.4)
			ci.draw_line(P.call(-0.2, 0.6), P.call(0.2, 0.6), Defs.GOLD, lw * 1.5, true)
			ci.draw_arc(P.call(0.0, -0.35), s * 0.15, PI, TAU, 10, Color(1, 1, 1, 0.55), lw, true)
		28:  # Hushfall Scepter: a rod crowned by a hooded orb
			ci.draw_line(P.call(-0.45, 0.72), P.call(0.2, -0.2), Defs.GOLD.darkened(0.1), lw * 2.2, true)
			_item_orb(ci, P.call(0.3, -0.35), s * 0.36, col, true)
			ci.draw_arc(P.call(0.3, -0.35), s * 0.3, PI * 1.05, PI * 1.95, 12, Color(0.05, 0.03, 0.1, 0.9), lw * 2.0, true)
		29:  # Frostveil Halo: a ring of ice spikes
			ci.draw_arc(c, s * 0.46, 0, TAU, 32, col, lw * 2.2, true)
			for k in 8:
				var d := Vector2.from_angle(k * PI / 4.0 + PI / 8.0)
				ci.draw_colored_polygon(PackedVector2Array([c + d.rotated(-0.18) * s * 0.5, c + d * s * 0.8, c + d.rotated(0.18) * s * 0.5]), col.lightened(0.35))
		30:  # Twinlight Mirror: a hand mirror throwing two beams
			ci.draw_line(P.call(-0.1, 0.25), P.call(-0.45, 0.75), Defs.GOLD.darkened(0.1), lw * 2.2, true)
			ci.draw_circle(P.call(0.05, -0.15), s * 0.42, Defs.GOLD_DEEP)
			ci.draw_circle(P.call(0.05, -0.15), s * 0.34, col.darkened(0.15))
			ci.draw_line(P.call(-0.1, -0.35), P.call(0.15, -0.05), Color(1, 1, 1, 0.75), lw, true)
			ci.draw_line(P.call(0.4, -0.3), P.call(0.8, -0.55), Color(1, 0.95, 0.75, 0.85), lw, true)
			ci.draw_line(P.call(0.42, -0.05), P.call(0.82, 0.05), Color(0.75, 0.85, 1, 0.85), lw, true)
		31:  # Bloodmoon Fang: the fang under a red moon
			ci.draw_circle(P.call(0.38, -0.42), s * 0.28, col)
			ci.draw_circle(P.call(0.46, -0.5), s * 0.2, col.darkened(0.55))
			var Q := func(x: float, y: float) -> Vector2: return P.call(x * 0.8 - 0.1, y * 0.8 + 0.12)
			_item_fang(ci, Q, col)
		32:  # Dawnsplitter: a great blade with a rising sun on its guard
			_item_sword(ci, P, col, true, true)
			ci.draw_circle(P.call(-0.32, 0.4), s * 0.16, Color(1, 0.85, 0.4))
		33:  # Stonefall Maul: a two-handed stone hammer
			ci.draw_line(P.call(-0.55, 0.72), P.call(0.25, -0.25), Color8(120, 82, 58), lw * 2.6, true)
			_shape(ci, PackedVector2Array([P.call(-0.15, -0.65), P.call(0.6, -0.15), P.call(0.35, 0.2), P.call(-0.42, -0.3)]), col, dark, 1.6)
			ci.draw_line(P.call(-0.05, -0.42), P.call(0.45, -0.08), Defs.GOLD, lw, true)
		34:  # Wraithsilk Cloak: a hooded cloak fading at the hem
			_shape(ci, PackedVector2Array([P.call(0, -0.72), P.call(0.35, -0.5), P.call(0.6, 0.65), P.call(0.2, 0.5),
				P.call(0, 0.7), P.call(-0.2, 0.5), P.call(-0.6, 0.65), P.call(-0.35, -0.5)]), col.darkened(0.3), Defs.GOLD_DEEP, 1.2)
			ci.draw_circle(P.call(0, -0.38), s * 0.16, Color(0.02, 0.02, 0.05))
			ci.draw_circle(P.call(-0.05, -0.4), s * 0.04, col.lightened(0.6))
			ci.draw_circle(P.call(0.07, -0.4), s * 0.04, col.lightened(0.6))
		_:  # Horizon Glaive: a long shaft with a curved blade
			ci.draw_line(P.call(-0.65, 0.75), P.call(0.25, -0.3), Color8(120, 82, 58), lw * 2.0, true)
			_shape(ci, PackedVector2Array([P.call(0.15, -0.2), P.call(0.25, -0.75), P.call(0.7, -0.6), P.call(0.45, -0.35), P.call(0.3, -0.05)]), col.lightened(0.25), Defs.GOLD_DEEP, 1.4)
			ci.draw_line(P.call(-0.2, 0.22), P.call(0.0, 0.38), Defs.GOLD, lw * 1.6, true)

## Consumables 36-38: a flask, a cup of tea, a pouch of glittering powder.
static func _consumable_icon(ci: CanvasItem, P: Callable, c: Vector2, s: float, idx: int, col: Color) -> void:
	var dark := Color(0.025, 0.035, 0.05, 0.9)
	var lw := maxf(1.0, s * 0.06)
	match idx:
		36:  # Dawnmilk Flask
			_shape(ci, PackedVector2Array([P.call(-0.14, -0.7), P.call(0.14, -0.7), P.call(0.14, -0.3), P.call(0.5, 0.1),
				P.call(0.5, 0.62), P.call(-0.5, 0.62), P.call(-0.5, 0.1), P.call(-0.14, -0.3)]), Color(0.75, 0.85, 0.95, 0.5), dark, 1.4)
			_shape(ci, PackedVector2Array([P.call(-0.46, 0.15), P.call(0.46, 0.15), P.call(0.46, 0.58), P.call(-0.46, 0.58)]), col, Color(0, 0, 0, 0), 0.0)
			ci.draw_rect(Rect2(P.call(-0.18, -0.82), Vector2(0.36, 0.16) * s), Color8(150, 100, 70))
		37:  # Duskberry Tea
			_shape(ci, PackedVector2Array([P.call(-0.5, -0.15), P.call(0.4, -0.15), P.call(0.3, 0.55), P.call(-0.4, 0.55)]), Color8(236, 228, 214), dark, 1.4)
			ci.draw_arc(P.call(0.45, 0.15), s * 0.18, -PI * 0.5, PI * 0.5, 10, Color8(236, 228, 214), lw * 1.6, true)
			ci.draw_line(P.call(-0.45, -0.05), P.call(0.36, -0.05), col, lw * 2.0, true)
			for k in 2:
				ci.draw_arc(P.call(-0.15 + k * 0.3, -0.45), s * 0.12, PI * 0.5, PI * 1.5, 8, Color(1, 1, 1, 0.5), lw, true)
		_:  # Sunflare Powder
			_shape(ci, PackedVector2Array([P.call(-0.2, -0.45), P.call(0.2, -0.45), P.call(0.55, 0.2), P.call(0.35, 0.62),
				P.call(-0.35, 0.62), P.call(-0.55, 0.2)]), Color8(170, 120, 80), dark, 1.4)
			ci.draw_line(P.call(-0.25, -0.35), P.call(0.25, -0.35), Defs.GOLD, lw * 1.5, true)
			for k in 5:
				var d := Vector2.from_angle(-PI * 0.5 + (k - 2) * 0.45)
				ci.draw_circle(P.call(0, -0.55) + d * s * 0.3, s * 0.06, col.lightened(0.3))

static func _item_gold_frame(ci: CanvasItem, r: Rect2) -> void:
	var c := r.get_center()
	var s := r.size.x * 0.5
	var t := maxf(1.0, s * 0.07)
	ci.draw_rect(r.grow(-t * 0.5), Defs.GOLD, false, t)
	if s > 16.0:
		ci.draw_rect(r.grow(-t * 2.2), Color(Defs.GOLD_DEEP, 0.8), false, 1.0)
	var k := maxf(1.5, s * 0.1)
	for p in [r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]:
		var q: Vector2 = p + (c - p).normalized() * k * 0.9
		ci.draw_colored_polygon(PackedVector2Array([q + Vector2(0, -k), q + Vector2(k, 0), q + Vector2(0, k), q + Vector2(-k, 0)]), Defs.GOLD)
