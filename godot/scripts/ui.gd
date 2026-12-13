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

## Item colours, in SimBridge.shop() order: six base items, then six upgrades.
const ITEM_COLS := [Color8(255, 140, 80), Color8(140, 180, 220), Color8(170, 150, 255), Color8(170, 220, 120),
	Color8(230, 80, 90), Color8(120, 200, 255),
	Color8(255, 168, 96), Color8(168, 184, 200), Color8(196, 140, 255), Color8(130, 228, 176),
	Color8(240, 72, 108), Color8(126, 196, 255),
	# active items (12-14): Clearwater Charm, Wayglass Shard, Hearthward Lantern
	Color8(110, 220, 230), Color8(200, 170, 255), Color8(255, 196, 110)]

## Procedural item glyphs, in SimBridge.shop() order. Upgrades (6-11) get a richer glyph,
## a glow behind it and a gold trim, so they read as the bigger buy at any size.
static func item_icon(ci: CanvasItem, r: Rect2, item: int) -> void:
	var col: Color = ITEM_COLS[clampi(item, 0, ITEM_COLS.size() - 1)]
	var top := col.darkened(0.6)
	var bot := col.darkened(0.85)
	ci.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]),
		PackedColorArray([top, top, bot, bot]))
	var c := r.get_center()
	var s := r.size.x * 0.5
	var g := col.lightened(0.3)
	if item >= 12:
		_active_icon(ci, r, item, col)
		return
	if item >= 6:
		_upgrade_icon(ci, r, item, col)
		return
	match item:
		0:  # blade
			ci.draw_line(c + Vector2(-s * 0.5, s * 0.5), c + Vector2(s * 0.55, -s * 0.55), g, 5.0, true)
			ci.draw_line(c + Vector2(-s * 0.55, s * 0.2), c + Vector2(-s * 0.2, s * 0.55), g, 4.0, true)
		1:  # plate
			ci.draw_colored_polygon(PackedVector2Array([c + Vector2(-s * 0.5, -s * 0.55), c + Vector2(s * 0.5, -s * 0.55), c + Vector2(s * 0.45, s * 0.1), c + Vector2(0, s * 0.62), c + Vector2(-s * 0.45, s * 0.1)]), g)
		2:  # prism
			ci.draw_colored_polygon(PackedVector2Array([c + Vector2(0, -s * 0.65), c + Vector2(s * 0.5, 0), c + Vector2(0, s * 0.65), c + Vector2(-s * 0.5, 0)]), g)
			ci.draw_line(c + Vector2(0, -s * 0.65), c + Vector2(0, s * 0.65), col.darkened(0.3), 2.0)
		3:  # boots
			ci.draw_colored_polygon(PackedVector2Array([c + Vector2(-s * 0.3, -s * 0.6), c + Vector2(s * 0.1, -s * 0.6), c + Vector2(s * 0.1, s * 0.15), c + Vector2(s * 0.6, s * 0.3), c + Vector2(s * 0.6, s * 0.55), c + Vector2(-s * 0.3, s * 0.55)]), g)
		4:  # fang
			ci.draw_colored_polygon(PackedVector2Array([c + Vector2(-s * 0.4, -s * 0.5), c + Vector2(s * 0.4, -s * 0.5), c + Vector2(0, s * 0.65)]), g)
		5:  # orb
			ci.draw_circle(c, s * 0.5, g)
			ci.draw_circle(c + Vector2(-s * 0.15, -s * 0.15), s * 0.16, Color(1, 1, 1, 0.7))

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

## Upgrade glyphs (shop 6-11) with their gold trim.
static func _upgrade_icon(ci: CanvasItem, r: Rect2, item: int, col: Color) -> void:
	var c := r.get_center()
	var s := r.size.x * 0.5
	var P := func(x: float, y: float) -> Vector2: return c + Vector2(x, y) * s
	var g := col.lightened(0.35)
	var dark := col.darkened(0.45)
	var hi := Color(1, 1, 1, 0.75)
	var lw := maxf(1.0, s * 0.09)
	ci.draw_circle(c, s * 0.7, Color(col, 0.16))
	ci.draw_circle(c, s * 0.46, Color(col, 0.14))
	match item:
		6:  # Brightiron Cleaver: a broad axe head on a hafted grip
			ci.draw_line(P.call(-0.6, 0.62), P.call(0.22, -0.3), Color8(150, 104, 64), lw * 1.3, true)
			var head := PackedVector2Array([P.call(-0.02, -0.5), P.call(0.36, -0.7), P.call(0.66, -0.3),
				P.call(0.58, 0.12), P.call(0.3, -0.02)])
			ci.draw_colored_polygon(head, g)
			head.append(head[0])
			ci.draw_polyline(head, dark, maxf(1.0, lw * 0.6), true)
			ci.draw_line(P.call(0.4, -0.6), P.call(0.6, -0.12), hi, maxf(1.0, lw * 0.5), true)
			ci.draw_circle(P.call(-0.6, 0.62), s * 0.08, Defs.GOLD)
		7:  # Cairnstone Mantle: layered stone pauldrons with a rune
			var cape := PackedVector2Array([P.call(-0.62, -0.05), P.call(-0.36, -0.5), P.call(0.36, -0.5),
				P.call(0.62, -0.05), P.call(0.46, 0.62), P.call(-0.46, 0.62)])
			ci.draw_colored_polygon(cape, g.darkened(0.15))
			for k in 3:
				var y := -0.22 + k * 0.26
				ci.draw_line(P.call(-0.5 + k * 0.03, y), P.call(0.5 - k * 0.03, y), dark, maxf(1.0, lw * 0.6), true)
			ci.draw_circle(P.call(0, 0.12), s * 0.17, Color(0.1, 0.12, 0.16, 0.85))
			ci.draw_arc(P.call(0, 0.12), s * 0.17, 0, TAU, 16, Defs.GOLD, maxf(1.0, lw * 0.55), true)
			ci.draw_line(P.call(0, 0.01), P.call(0, 0.23), Defs.GOLD, maxf(1.0, lw * 0.5), true)
		8:  # Duskglass Diadem: a crown with a violet gem
			var band := PackedVector2Array([P.call(-0.6, 0.38), P.call(-0.6, -0.28), P.call(-0.3, 0.02),
				P.call(0, -0.5), P.call(0.3, 0.02), P.call(0.6, -0.28), P.call(0.6, 0.38)])
			ci.draw_colored_polygon(band, Defs.GOLD.darkened(0.1))
			band.append(band[0])
			ci.draw_polyline(band, Defs.GOLD_DEEP.darkened(0.3), maxf(1.0, lw * 0.5), true)
			var gem := PackedVector2Array([P.call(0, -0.06), P.call(0.16, 0.14), P.call(0, 0.34), P.call(-0.16, 0.14)])
			ci.draw_colored_polygon(gem, g)
			ci.draw_circle(P.call(-0.04, 0.08), s * 0.05, hi)
			for x in [-0.6, 0.0, 0.6]:
				ci.draw_circle(P.call(x, -0.28 if x != 0.0 else -0.5), s * 0.07, g)
		9:  # Galeborne Greaves: a winged boot
			var boot := PackedVector2Array([P.call(-0.22, -0.6), P.call(0.16, -0.6), P.call(0.16, 0.12),
				P.call(0.62, 0.28), P.call(0.62, 0.55), P.call(-0.22, 0.55)])
			ci.draw_colored_polygon(boot, g)
			ci.draw_line(P.call(-0.22, 0.3), P.call(0.62, 0.3), dark, maxf(1.0, lw * 0.5), true)
			for k in 3:
				var y := -0.42 + k * 0.2
				ci.draw_line(P.call(-0.26, y), P.call(-0.7 + k * 0.08, y - 0.16), Color(1, 1, 1, 0.85 - k * 0.15), lw, true)
		10:  # Gloamfang Saber: a curved blade with a fang guard and a blood drop
			var blade := PackedVector2Array()
			for k in 9:
				var t := float(k) / 8.0
				blade.append(P.call(-0.5 + t * 1.05, 0.42 - t * 1.0 + sin(t * PI) * -0.18))
			ci.draw_polyline(blade, g, lw * 1.5, true)
			ci.draw_polyline(blade, hi, maxf(1.0, lw * 0.4), true)
			ci.draw_line(P.call(-0.66, 0.24), P.call(-0.3, 0.6), Defs.GOLD, lw, true)
			ci.draw_line(P.call(-0.5, 0.42), P.call(-0.68, 0.62), Color8(120, 80, 60), lw * 1.2, true)
			ci.draw_colored_polygon(PackedVector2Array([P.call(0.38, 0.06), P.call(0.5, 0.3), P.call(0.38, 0.4), P.call(0.26, 0.3)]), Defs.BLOOD_C)
		11:  # Starwell Orb: an orb ringed by an orbit, with a four-point star
			ci.draw_circle(c, s * 0.42, g.darkened(0.2))
			ci.draw_circle(P.call(-0.12, -0.12), s * 0.14, Color(1, 1, 1, 0.55))
			ci.draw_arc(c, s * 0.6, PI * 0.95, PI * 2.05, 24, Defs.GOLD, maxf(1.0, lw * 0.6), true)
			var st := PackedVector2Array([P.call(0.42, -0.62), P.call(0.5, -0.42), P.call(0.7, -0.34),
				P.call(0.5, -0.26), P.call(0.42, -0.06), P.call(0.34, -0.26), P.call(0.14, -0.34), P.call(0.34, -0.42)])
			ci.draw_colored_polygon(st, Color(1, 0.97, 0.85))
	# gold trim: outer gold line, deep inner line, studs at the corners
	var t := maxf(1.0, s * 0.07)
	ci.draw_rect(r.grow(-t * 0.5), Defs.GOLD, false, t)
	if s > 16.0:
		ci.draw_rect(r.grow(-t * 2.2), Color(Defs.GOLD_DEEP, 0.8), false, 1.0)
	var k := maxf(1.5, s * 0.1)
	for p in [r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]:
		var q: Vector2 = p + (c - p).normalized() * k * 0.9
		ci.draw_colored_polygon(PackedVector2Array([q + Vector2(0, -k), q + Vector2(k, 0), q + Vector2(0, k), q + Vector2(-k, 0)]), Defs.GOLD)
