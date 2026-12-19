class_name Ui
## Immediate-mode drawing kit for the HUD and menus: fonts (Cinzel display, Manrope body),
## carved panels in dark slate and bevelled bronze, bars, text with outlines, procedural icons.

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

## Bronze metalwork for the framed panels: body, lit edge and shadowed edge.
const BRONZE := Color8(150, 112, 62)
const BRONZE_HI := Color8(228, 190, 122)
const BRONZE_LO := Color8(58, 40, 22)

static var _frame_border := BRONZE.lerp(BRONZE_HI, 0.22)
## The panels' and frames' carving, built once per rect and colour: the HUD redraws every
## frame, so the metalwork is cached and sent as one triangle batch, not dozens of calls.
static var _panel_metal := {}
static var _frame_metal := {}

## Triangles gathered for one batched draw, in paint order (later shapes cover earlier
## ones). Lines are thin quads; anti-aliased ones get a 1 px feather on each side, baked
## here once instead of being rebuilt by the canvas on every draw.
class Batch:
	var idx := PackedInt32Array()
	var pts := PackedVector2Array()
	var cols := PackedColorArray()

	## A filled polygon.
	func poly(p: PackedVector2Array, c: Color) -> void:
		var base := pts.size()
		for i in Geometry2D.triangulate_polygon(p):
			idx.append(base + i)
		pts.append_array(p)
		for i in p.size():
			cols.append(c)

	## One quad with a colour per corner (a, b, c, d in order round it).
	func quad(a: Vector2, b: Vector2, c: Vector2, d: Vector2, ca: Color, cb: Color, cc: Color, cd: Color) -> void:
		var base := pts.size()
		idx.append_array(PackedInt32Array([base, base + 1, base + 2, base, base + 2, base + 3]))
		pts.append_array(PackedVector2Array([a, b, c, d]))
		cols.append_array(PackedColorArray([ca, cb, cc, cd]))

	## A straight line `w` wide with square ends (like draw_line), optionally feathered.
	func line(a: Vector2, b: Vector2, c: Color, w := 1.0, aa := false) -> void:
		var n := (b - a).orthogonal().normalized()
		var h := n * (w * 0.5)
		quad(a + h, b + h, b - h, a - h, c, c, c, c)
		if aa:
			var clear := Color(c, 0.0)
			quad(a + h + n, b + h + n, b + h, a + h, clear, clear, c, c)
			quad(a - h, b - h, b - h - n, a - h - n, c, c, clear, clear)

	## A closed outline through `p`.
	func loop(p: PackedVector2Array, c: Color, aa := false) -> void:
		for i in p.size():
			line(p[i], p[(i + 1) % p.size()], c, 1.0, aa)

	## The 1 px outline of `r` (like draw_rect unfilled).
	func outline(r: Rect2, c: Color) -> void:
		loop(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]), c)

	func draw(ci: CanvasItem) -> void:
		if not idx.is_empty():
			RenderingServer.canvas_item_add_triangle_array(ci.get_canvas_item(), idx, pts, cols)

## Framed panel: dark fill, bevelled border in the given colour (gold by default), soft drop
## shadow. The border is carved rather than flat: a dark hairline outside it, a lit lip
## along its top and left, a shadowed one along its bottom and right, and the fill shades
## from a faint sheen at the top to a little darker at the foot. Corners are cut nearly
## square (half the asked radius), like dressed stone.
static func panel(ci: CanvasItem, r: Rect2, fill := INK, border := GOLD, radius := 6, width := 2, shadow := true) -> void:
	radius = radius / 2
	var metal := _metal(border)
	var key := hash(fill) ^ (hash(border) * 31) ^ (radius << 4) ^ (width << 12) ^ (int(shadow) << 20)
	var sb: StyleBoxFlat = _boxes.get(key)
	if sb == null or sb.bg_color != fill or sb.border_color != metal or sb.border_width_top != width \
			or sb.corner_radius_top_left != radius or (sb.shadow_size > 0) != shadow:
		sb = StyleBoxFlat.new()
		sb.bg_color = fill
		sb.border_color = metal
		sb.set_border_width_all(width)
		sb.set_corner_radius_all(radius)
		sb.anti_aliasing = true
		if shadow:
			sb.shadow_color = Color(0, 0, 0, 0.5)
			sb.shadow_size = 10
			sb.shadow_offset = Vector2(0, 4)
		# (bounded like the carvings: a colour that fades, a toast's, makes a style a frame)
		if _boxes.size() > 256:
			_boxes.clear()
		_boxes[key] = sb
	ci.draw_style_box(sb, r)
	if r.size.x < 8.0 or r.size.y < 8.0:
		return
	var mk := hash(r) ^ (hash(fill) * 31) ^ (hash(border) * 131) ^ (radius << 4) ^ (width << 12)
	var entry = _panel_metal.get(mk)
	var carve: Batch
	if entry != null and entry[1] == r and entry[2] == fill and entry[3] == border and entry[4] == radius and entry[5] == width:
		carve = entry[0]
	else:
		carve = _carve_panel(r, fill, border, radius, width)
		if _panel_metal.size() > 512:
			_panel_metal.clear()
		_panel_metal[mk] = [carve, r, fill, border, radius, width]
	carve.draw(ci)

## A panel's carving: the fill's sheen-to-shade, the outer hairline and the bevel.
static func _carve_panel(r: Rect2, fill: Color, border: Color, radius: int, width: int) -> Batch:
	var out := Batch.new()
	var a := border.a
	var inner := r.grow(-width)
	# fill: a faint sheen at the top falling to a little shade at the foot
	if width > 0 and inner.size.y > 12.0:
		var top := Color(1, 0.94, 0.82, 0.045 * fill.a)
		var foot := Color(0, 0, 0, 0.14 * fill.a)
		out.quad(inner.position, Vector2(inner.end.x, inner.position.y), inner.end,
			Vector2(inner.position.x, inner.end.y), top, top, foot, foot)
	# outer hairline: lifts the panel off the busy 3D view
	out.outline(r.grow(0.5), Color(0, 0, 0, 0.55 * a))
	if width <= 0:
		return out
	# bevel: lit lip top and left, shadowed lip bottom and right, just inside the border
	var lit := Color(border.lightened(0.35), 0.42 * a)
	var dark := Color(0, 0, 0, 0.42 * a)
	var x0 := inner.position.x + 0.5
	var y0 := inner.position.y + 0.5
	var x1 := inner.end.x - 0.5
	var y1 := inner.end.y - 0.5
	var c := float(radius)
	out.line(Vector2(x0 + c, y0), Vector2(x1 - c, y0), lit)
	out.line(Vector2(x0, y0 + c), Vector2(x0, y1 - c), Color(lit, lit.a * 0.6))
	out.line(Vector2(x0 + c, y1), Vector2(x1 - c, y1), dark)
	out.line(Vector2(x1, y0 + c), Vector2(x1, y1 - c), dark)
	return out

## Gold borders are drawn as warm bronze (the lit lip supplies the bright edge); any
## other border colour (team, warning, accent) is kept.
static func _metal(border: Color) -> Color:
	if is_equal_approx(border.r, GOLD.r) and is_equal_approx(border.g, GOLD.g) and is_equal_approx(border.b, GOLD.b):
		return Color(BRONZE.lerp(GOLD, 0.35), border.a)
	return border

## Ornate console frame: a bevelled bronze border, a carved channel inside it, bronze
## corner brackets with a stud at each corner and a small crest at the top of wide frames.
static func frame(ci: CanvasItem, r: Rect2, fill := INK) -> void:
	panel(ci, r, fill, _frame_border, 6, 3)
	var mk := hash(r) ^ (hash(fill) * 31)
	var entry = _frame_metal.get(mk)
	var metal: Batch
	if entry != null and entry[1] == r and entry[2] == fill:
		metal = entry[0]
	else:
		metal = _carve_frame(r, fill)
		if _frame_metal.size() > 64:
			_frame_metal.clear()
		_frame_metal[mk] = [metal, r, fill]
	metal.draw(ci)

## A frame's metalwork, in paint order: the carved channel, then per corner a bronze
## plate, its edges and a stud; a crest on the top edge of wide frames.
static func _carve_frame(r: Rect2, fill: Color) -> Batch:
	var out := Batch.new()
	# the carved channel: a dark groove with a lit lip under it
	var inner := r.grow(-7)
	out.outline(inner, Color(0, 0, 0, 0.4 * fill.a))
	out.outline(inner.grow(-1), Color(BRONZE_HI, 0.14))
	# corner brackets: an L of bronze plate along both edges (`d` points inward), lit on
	# its outer edges, with a diamond stud on the corner
	var arm := clampf(minf(r.size.x, r.size.y) * 0.16, 12.0, 28.0)
	var t := 5.0
	for corner in [[r.position, Vector2(1, 1)], [Vector2(r.end.x, r.position.y), Vector2(-1, 1)],
			[r.end, Vector2(-1, -1)], [Vector2(r.position.x, r.end.y), Vector2(1, -1)]]:
		var d: Vector2 = corner[1]
		var p: Vector2 = corner[0] - d * 2.0  # a little proud of the edge, like a fitted cap
		var plate := PackedVector2Array([p, p + Vector2(arm, 0) * d, p + Vector2(arm - t, t) * d,
			p + Vector2(t, t) * d, p + Vector2(t, arm - t) * d, p + Vector2(0, arm) * d])
		out.poly(plate, BRONZE)
		out.loop(plate, BRONZE_LO, true)
		out.line(p + Vector2(1, 1) * d, p + Vector2(arm - 1, 1) * d, Color(BRONZE_HI, 0.85))
		out.line(p + Vector2(1, 1) * d, p + Vector2(1, arm - 1) * d, Color(BRONZE_HI, 0.6))
		var q := p + Vector2(3.0, 3.0) * d
		var stud := _diamond(q, 5.5)
		out.poly(stud, BRONZE_HI)
		out.loop(stud, BRONZE_LO, true)
		out.poly(_disc(q + Vector2(-1.0, -1.0), 1.2), Color(1, 0.97, 0.88, 0.8))
	# a small crest on the top edge of wide frames: a diamond flanked by two short bars
	if r.size.x > 240.0:
		var c := Vector2(r.get_center().x, r.position.y + 1.0)
		for side in [-1.0, 1.0]:
			out.line(c + Vector2(side * 9.0, 0), c + Vector2(side * 30.0, 0), BRONZE_LO, 4.0)
			out.line(c + Vector2(side * 9.0, -0.5), c + Vector2(side * 30.0, -0.5), Color(BRONZE_HI, 0.75), 1.5)
		var gem := _diamond(c, 7.0)
		out.poly(gem, BRONZE)
		out.loop(gem, BRONZE_LO, true)
		out.poly(PackedVector2Array([c + Vector2(0, -4.5), c + Vector2(4.5, 0), c + Vector2(-4.5, 0)]), Color(BRONZE_HI, 0.9))
	return out

static func _diamond(c: Vector2, k: float) -> PackedVector2Array:
	return PackedVector2Array([c + Vector2(0, -k), c + Vector2(k, 0), c + Vector2(0, k), c + Vector2(-k, 0)])

static func _disc(c: Vector2, rad: float) -> PackedVector2Array:
	var out := PackedVector2Array()
	for i in 8:
		out.append(c + Vector2.from_angle(TAU * i / 8.0) * rad)
	return out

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
static func sweep(ci: CanvasItem, r: Rect2, remaining: float, color := Color(0, 0, 0, 0.62), mirror := false) -> void:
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
	# the dark part runs from the hand clockwise to 12 o'clock (Icons.draw_sweep's mask);
	# mirrored, from 12 o'clock clockwise to the hand
	var a0 := -PI * 0.5 + (0.0 if mirror else TAU * (1.0 - remaining))
	for k in STEPS + 1:
		var a := a0 + TAU * remaining * float(k) / STEPS
		var p := c + Vector2(cos(a), sin(a)) * rad
		_fan_pts[k + 1] = Vector2(clampf(p.x, r.position.x, r.end.x), clampf(p.y, r.position.y, r.end.y))
	RenderingServer.canvas_item_add_triangle_array(ci.get_canvas_item(), _fan_idx, _fan_pts, PackedColorArray([color]))

## Ability `slot` of `hero` in r: its painting, else its glyph (Icons.draw_spell); greyed
## when not `ready`.
static func spell_icon(ci: CanvasItem, r: Rect2, hero: int, slot: int, ready: bool) -> void:
	Icons.draw_spell(ci, r, hero, slot, not ready)

## A glyph icon's backdrop: the spell colour as a gradient with a soft glow behind.
static func spell_back(ci: CanvasItem, r: Rect2, hero: int, slot: int, ready: bool) -> void:
	hero = clampi(hero, 0, Defs.SPELL_COLORS.size() - 1)
	var col: Color = Defs.SPELL_COLORS[hero][slot]
	var dim := 1.0 if ready else 0.45
	var top := col.darkened(0.55) * Color(dim, dim, dim)
	var bot := col.darkened(0.85)
	var pts := PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)])
	ci.draw_polygon(pts, PackedColorArray([top, top.lightened(0.1), bot, bot]))
	var c := r.get_center()
	var s := r.size.x * 0.5
	ci.draw_circle(c, s * 0.62, Color(col, 0.10 * dim))
	ci.draw_circle(c, s * 0.4, Color(col, 0.08 * dim))

## A procedural spell glyph inside r (glyph from Defs.SPELL_GLYPHS).
static func spell_art(ci: CanvasItem, r: Rect2, hero: int, slot: int, ready: bool) -> void:
	hero = clampi(hero, 0, Defs.SPELL_COLORS.size() - 1)
	var col: Color = Defs.SPELL_COLORS[hero][slot]
	var dim := 1.0 if ready else 0.45
	var g := Color(col.lightened(0.35), 0.95 * dim)
	var soft := Color(g, 0.45 * dim)
	glyph(ci, Defs.SPELL_GLYPHS[hero][slot], r.get_center(), r.size.x * 0.5, g, soft)

## A status icon's backdrop: a dark gradient, olive for a buff, oxblood for a debuff.
static func status_back(ci: CanvasItem, r: Rect2, buff: bool) -> void:
	var top := Color8(52, 62, 34) if buff else Color8(74, 26, 24)
	var bot := Color8(12, 16, 9) if buff else Color8(20, 7, 7)
	ci.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]),
		PackedColorArray([top, top.lightened(0.08), bot, bot]))

## A status effect's glyph (Icons.STATUS) in its colour.
static func status_art(ci: CanvasItem, r: Rect2, kind: String, col: Color) -> void:
	var c := r.get_center()
	var s := r.size.x * 0.5
	ci.draw_circle(c, s * 0.66, Color(col, 0.14))
	glyph(ci, kind, c, s * 0.94, Color(col.lightened(0.3), 0.98), Color(col, 0.55))

## A four-pointed star of radius k at q.
static func _star(ci: CanvasItem, q: Vector2, k: float, col: Color) -> void:
	var pts := PackedVector2Array()
	for j in 8:
		pts.append(q + Vector2.from_angle(-PI * 0.5 + j * PI / 4.0) * (k if j % 2 == 0 else k * 0.36))
	ci.draw_colored_polygon(pts, col)

## A chain link: a stadium of half-length `len` and radius `rr` along unit vector d.
static func _link(ci: CanvasItem, q: Vector2, d: Vector2, len: float, rr: float, col: Color, w: float) -> void:
	var n := d.orthogonal()
	var a := q - d * len
	var b := q + d * len
	ci.draw_line(a + n * rr, b + n * rr, col, w, true)
	ci.draw_line(a - n * rr, b - n * rr, col, w, true)
	ci.draw_arc(b, rr, d.angle() - PI * 0.5, d.angle() + PI * 0.5, 10, col, w, true)
	ci.draw_arc(a, rr, d.angle() + PI * 0.5, d.angle() + PI * 1.5, 10, col, w, true)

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
			# Overgrowth: a ring of hooked thorns bursting outwards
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
		"feather":
			# Wave of Terror: one quill slanting up with a leaf-shaped vane
			var fa: Vector2 = P.call(-0.42, 0.42)
			var fb: Vector2 = P.call(0.55, -0.55)
			var fn := (fb - fa).normalized().orthogonal()
			var vane := PackedVector2Array()
			for k in 9:
				var t := k / 8.0
				vane.append(fa.lerp(fb, t) + fn * s * 0.26 * sin(PI * t) * (1.0 - 0.3 * t))
			for k in range(7, 0, -1):
				var t := k / 8.0
				vane.append(fa.lerp(fb, t) - fn * s * 0.2 * sin(PI * t))
			ci.draw_colored_polygon(vane, soft)
			ci.draw_line(P.call(-0.62, 0.62), fb, g, 3.0, true)
			for k in 3:
				var q := fa.lerp(fb, 0.3 + k * 0.2)
				ci.draw_line(q, q + fn * s * 0.2 - (fb - fa).normalized() * s * 0.08, g, 2.0, true)
		"wall":
			# Glass Wall: three leaded panes standing on a line
			for k in 3:
				var pane := Rect2(P.call(-0.62 + k * 0.42, -0.5), Vector2(0.38, 0.95) * s)
				ci.draw_rect(pane, soft)
				ci.draw_rect(pane, g, false, 2.0)
			ci.draw_line(P.call(-0.7, 0.47), P.call(0.7, 0.47), g, 3.0, true)
		"prism":
			# Refraction: one beam in, three out of a prism
			var tri := PackedVector2Array([P.call(-0.05, -0.5), P.call(0.38, 0.35), P.call(-0.48, 0.35)])
			ci.draw_line(P.call(-0.75, -0.05), P.call(-0.25, -0.02), g, 3.0, true)
			for k in 3:
				ci.draw_line(P.call(0.12, 0.0), P.call(0.72, -0.25 + k * 0.27), g if k == 1 else soft, 2.5, true)
			ci.draw_colored_polygon(tri, soft)
			tri.append(tri[0])
			ci.draw_polyline(tri, g, 2.5, true)
		"bell":
			# Choir of Bells: a bell with its clapper and two rings of sound
			var bell := PackedVector2Array([P.call(-0.1, -0.5), P.call(0.1, -0.5), P.call(0.24, -0.32), P.call(0.28, 0.08),
				P.call(0.46, 0.3), P.call(-0.46, 0.3), P.call(-0.28, 0.08), P.call(-0.24, -0.32)])
			ci.draw_colored_polygon(bell, soft)
			bell.append(bell[0])
			ci.draw_polyline(bell, g, 2.5, true)
			ci.draw_circle(P.call(0, 0.42), s * 0.1, g)
			ci.draw_arc(P.call(0, -0.05), s * 0.68, -PI * 0.28, PI * 0.12, 10, g, 2.5, true)
			ci.draw_arc(P.call(0, -0.05), s * 0.68, PI * 0.88, PI * 1.28, 10, g, 2.5, true)
		"stun":
			# three stars wheeling over a dazed brow
			ci.draw_arc(P.call(0, 0.62), s * 0.55, PI * 1.12, PI * 1.88, 20, soft, 3.0, true)
			ci.draw_arc(P.call(0, -0.02), s * 0.56, 0, TAU, 32, Color(soft, soft.a * 0.6), 2.0, true)
			for k in 3:
				var a := -PI * 0.5 + (k - 1) * 1.05
				_star(ci, c + Vector2(cos(a) * 0.56, sin(a) * 0.36 - 0.02) * s, s * (0.24 if k == 1 else 0.19), g)
		"silence":
			# a horn of sound struck through
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.58, -0.17), P.call(-0.32, -0.17), P.call(0.0, -0.46),
				P.call(0.0, 0.46), P.call(-0.32, 0.17), P.call(-0.58, 0.17)]), g)
			ci.draw_arc(P.call(0.04, 0), s * 0.3, -0.9, 0.9, 12, soft, 2.5, true)
			ci.draw_arc(P.call(0.04, 0), s * 0.52, -0.8, 0.8, 12, soft, 2.5, true)
			ci.draw_line(P.call(-0.62, 0.62), P.call(0.62, -0.62), Color(0.04, 0.03, 0.05, g.a), s * 0.24, true)
			ci.draw_line(P.call(-0.62, 0.62), P.call(0.62, -0.62), g, s * 0.12, true)
		"slow":
			# an hourglass, its sand run low
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.36, -0.54), P.call(0.36, -0.54), P.call(0.05, 0.0), P.call(-0.05, 0.0)]), soft)
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.05, 0.0), P.call(0.05, 0.0), P.call(0.36, 0.54), P.call(-0.36, 0.54)]), soft)
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.26, 0.54), P.call(0.0, 0.2), P.call(0.26, 0.54)]), g)
			ci.draw_polyline(PackedVector2Array([P.call(-0.36, -0.54), P.call(0.05, 0.0), P.call(-0.36, 0.54)]), g, 2.0, true)
			ci.draw_polyline(PackedVector2Array([P.call(0.36, -0.54), P.call(-0.05, 0.0), P.call(0.36, 0.54)]), g, 2.0, true)
			ci.draw_line(P.call(-0.46, -0.6), P.call(0.46, -0.6), g, 3.5, true)
			ci.draw_line(P.call(-0.46, 0.6), P.call(0.46, 0.6), g, 3.5, true)
		"chain":
			# two links locked together
			var d := Vector2(1, -1).normalized()
			_link(ci, P.call(-0.24, 0.24), d, s * 0.16, s * 0.2, g, 3.5)
			_link(ci, P.call(0.24, -0.24), d, s * 0.16, s * 0.2, g, 3.5)
			_link(ci, P.call(0, 0), d.orthogonal(), s * 0.1, s * 0.08, soft, 3.0)
		"haste":
			# a wing of three swept feathers
			for k in 3:
				var y := -0.42 + k * 0.3
				ci.draw_colored_polygon(PackedVector2Array([P.call(-0.46, y + 0.16), P.call(0.6 - k * 0.2, y - 0.2),
					P.call(0.4 - k * 0.2, y + 0.1), P.call(-0.42, y + 0.32)]), g if k == 0 else soft)
			ci.draw_line(P.call(-0.56, 0.55), P.call(-0.44, -0.3), g, 3.5, true)
		"plate":
			# a breastplate
			var sh := PackedVector2Array([P.call(-0.52, -0.5), P.call(-0.16, -0.58), P.call(0, -0.42), P.call(0.16, -0.58),
				P.call(0.52, -0.5), P.call(0.44, 0.1), P.call(0.26, 0.56), P.call(-0.26, 0.56), P.call(-0.44, 0.1)])
			ci.draw_colored_polygon(sh, soft)
			sh.append(sh[0])
			ci.draw_polyline(sh, g, 2.5, true)
			ci.draw_line(P.call(0, -0.42), P.call(0, 0.5), g, 2.0, true)
			ci.draw_arc(P.call(0, -0.02), s * 0.3, PI * 0.15, PI * 0.85, 12, g, 2.0, true)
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
	Color8(250, 236, 220), Color8(150, 120, 220), Color8(255, 200, 90),
	# the Watchlight (39), the Lodestar Scroll (40)
	Color8(250, 226, 150), Color8(156, 204, 255)]

## Upgrades get a gold frame: the first six's upgrades, the actives and 25-35.
static func is_upgrade_icon(idx: int) -> bool:
	return (idx >= 6 and idx <= 14) or (idx >= 25 and idx <= 35) or idx >= 41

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

## Item `item` in r: its painted icon, else its baked or drawn illustration
## (Icons.draw_item); greyed when `grey`.
static func item_icon(ci: CanvasItem, r: Rect2, item: int, grey := false) -> void:
	Icons.draw_item(ci, r, item, grey)

static func item_colour(item: int) -> Color:
	return ITEM_COLS[maxi(item, 0) % ITEM_COLS.size()]

## Backdrop gradients per item tier (Icons.Tier): steel, jade, amber, orchid, teal.
const TIER_BACKS := [[Color8(50, 58, 68), Color8(11, 15, 20)], [Color8(30, 70, 50), Color8(7, 20, 15)],
	[Color8(92, 66, 30), Color8(22, 14, 7)], [Color8(76, 44, 92), Color8(18, 10, 24)],
	[Color8(24, 70, 74), Color8(6, 18, 20)]]

## An item icon's backdrop: its tier's gradient, warmed by the item's own colour, with a
## soft glow behind the illustration.
static func item_back(ci: CanvasItem, r: Rect2, item: int) -> void:
	var col := item_colour(item)
	var pal: Array = TIER_BACKS[Icons.item_tier(item)]
	var top: Color = (pal[0] as Color).lerp(col.darkened(0.55), 0.3)
	var bot: Color = pal[1]
	ci.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]),
		PackedColorArray([top.lightened(0.07), top, bot, bot.darkened(0.2)]))
	var c := r.get_center()
	var s := r.size.x * 0.5
	for k in 3:
		ci.draw_circle(c, s * (0.92 - k * 0.22), Color(col, 0.05 + k * 0.03))

## An item's illustration. Upgrades reuse their components' silhouettes with richer
## materials; an item without its own art (one the sim adds later) shows a cut gem.
static func item_art(ci: CanvasItem, r: Rect2, item: int) -> void:
	var idx := maxi(item, 0)
	var col := item_colour(idx)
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
	elif idx <= 40:
		_consumable_icon(ci, P, c, s, idx, col)
	else:
		_final_icon(ci, P, c, s, idx, col)
	if is_upgrade_icon(idx):
		_item_gold_frame(ci, r)
	else:
		_item_gem(ci, P, col)

## An item's rim: gold metalwork round finals, a thin rim in its tier's colour round the
## rest.
static func item_trim(ci: CanvasItem, r: Rect2, item: int) -> void:
	var tier := Icons.item_tier(item)
	if tier == Icons.Tier.FINAL:
		_item_gold_frame(ci, r, Icons.TIER_COLS[tier])
		return
	var w := maxf(1.0, r.size.x / 48.0)
	ci.draw_rect(r.grow(-w * 0.5), Color(Icons.TIER_COLS[tier], 0.6), false, w)
	ci.draw_rect(r.grow(-w - 0.5), Color(0, 0, 0, 0.35), false, 1.0)

## A cut gem, lit from the top left.
static func _item_gem(ci: CanvasItem, P: Callable, col: Color) -> void:
	var rim := Color(0.03, 0.03, 0.05, 0.95)
	_shape(ci, PackedVector2Array([P.call(-0.56, -0.16), P.call(-0.28, -0.52), P.call(0.28, -0.52), P.call(0.56, -0.16),
		P.call(0, 0.62)]), col.darkened(0.25), rim, 1.6)
	_shape(ci, PackedVector2Array([P.call(-0.56, -0.16), P.call(-0.28, -0.52), P.call(-0.1, -0.16)]), col.lightened(0.5), Color(0, 0, 0, 0), 0.0)
	_shape(ci, PackedVector2Array([P.call(-0.1, -0.16), P.call(-0.28, -0.52), P.call(0.28, -0.52), P.call(0.1, -0.16)]), col.lightened(0.28), Color(0, 0, 0, 0), 0.0)
	_shape(ci, PackedVector2Array([P.call(-0.56, -0.16), P.call(-0.1, -0.16), P.call(0, 0.62)]), col.lightened(0.12), Color(0, 0, 0, 0), 0.0)
	_shape(ci, PackedVector2Array([P.call(0.1, -0.16), P.call(0.56, -0.16), P.call(0, 0.62)]), col.darkened(0.45), Color(0, 0, 0, 0), 0.0)
	ci.draw_line(P.call(-0.56, -0.16), P.call(0.56, -0.16), Color(1, 1, 1, 0.35), 1.2, true)
	ci.draw_circle(P.call(-0.3, -0.34), maxf(1.2, P.call(0.06, 0).distance_to(P.call(0, 0))), Color(1, 1, 1, 0.8))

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
		15:  # Watchlight: a staff crowned with a watching eye
			ci.draw_line(P.call(0, 0.62), P.call(0, -0.1), col.darkened(0.35), lw * 1.6, true)
			ci.draw_line(P.call(-0.22, -0.08), P.call(0.22, -0.08), col.darkened(0.2), lw, true)
			ci.draw_colored_polygon(PackedVector2Array([P.call(-0.42, -0.42), P.call(0, -0.66), P.call(0.42, -0.42), P.call(0, -0.18)]), g)
			ci.draw_circle(P.call(0, -0.42), s * 0.13, col.darkened(0.6))
			ci.draw_circle(P.call(-0.04, -0.46), s * 0.04, Color(1, 1, 1, 0.9))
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
		40:  # Lodestar Scroll: a rolled scroll sealed with a pale star
			_shape(ci, PackedVector2Array([P.call(-0.5, -0.3), P.call(0.5, -0.3), P.call(0.5, 0.3), P.call(-0.5, 0.3)]),
				Color8(226, 212, 180), dark, 1.4)
			for side in [-1.0, 1.0]:
				ci.draw_circle(P.call(0.5 * side, 0.0), s * 0.17, Color8(186, 164, 124))
				ci.draw_arc(P.call(0.5 * side, 0.0), s * 0.17, 0.0, TAU, 12, dark, lw, true)
			var star := PackedVector2Array()
			for k in 10:
				star.append(c + Vector2.from_angle(-PI * 0.5 + k * PI / 5.0) * s * (0.3 if k % 2 == 0 else 0.13))
			ci.draw_colored_polygon(star, col)
		39:  # Watchlight: a lantern on a stake, one green eye inside
			ci.draw_line(P.call(0, 0.0), P.call(0, 0.78), Color8(120, 84, 52), lw * 2.4, true)
			_shape(ci, PackedVector2Array([P.call(-0.34, -0.62), P.call(0.34, -0.62), P.call(0.3, 0.06), P.call(-0.3, 0.06)]),
				Color8(46, 58, 50), dark, 1.4)
			ci.draw_circle(P.call(0, -0.28), s * 0.2, Color8(150, 240, 130))
			ci.draw_circle(P.call(0, -0.28), s * 0.08, Color(0.02, 0.06, 0.03))
		_:  # Sunflare Powder
			_shape(ci, PackedVector2Array([P.call(-0.2, -0.45), P.call(0.2, -0.45), P.call(0.55, 0.2), P.call(0.35, 0.62),
				P.call(-0.35, 0.62), P.call(-0.55, 0.2)]), Color8(170, 120, 80), dark, 1.4)
			ci.draw_line(P.call(-0.25, -0.35), P.call(0.25, -0.35), Defs.GOLD, lw * 1.5, true)
			for k in 5:
				var d := Vector2.from_angle(-PI * 0.5 + (k - 2) * 0.45)
				ci.draw_circle(P.call(0, -0.55) + d * s * 0.3, s * 0.06, col.lightened(0.3))

## The finals added with the boots branches and the new actives (shop 41-49), drawn
## from the shared motifs: three boots, a rift shard, a banner, a staff, a sickle, a wand
## and a thorned cuirass.
static func _final_icon(ci: CanvasItem, P: Callable, c: Vector2, s: float, idx: int, col: Color) -> void:
	var dark := Color(0.025, 0.035, 0.05, 0.9)
	var lw := maxf(1.0, s * 0.06)
	match idx:
		41:  # Rushgale Striders: boots trailing fire
			_item_boot(ci, P, Color8(236, 110, 60), true)
			for k in 3:
				ci.draw_line(P.call(-0.5, -0.4 + k * 0.3), P.call(-0.85, -0.48 + k * 0.3), Color8(255, 190, 90), lw * 1.4, true)
		42:  # Wellspring Sabatons: boots with a water crystal
			_item_boot(ci, P, Color8(70, 170, 170), true)
			ci.draw_circle(P.call(-0.1, -0.3), s * 0.16, Color8(140, 230, 255))
		43:  # Rampart Greaves: boots with a tower shield on the shin
			_item_boot(ci, P, Color8(150, 170, 196), true)
			var Q := func(x: float, y: float) -> Vector2: return P.call(-0.1 + x * 0.34, -0.25 + y * 0.34)
			_item_shield(ci, Q, Color8(120, 140, 170), true)
		44:  # Skyrift Shard: a tall cyan shard splitting the air
			_shape(ci, PackedVector2Array([P.call(0, -0.8), P.call(0.28, -0.1), P.call(0.08, 0.8), P.call(-0.24, 0.1)]),
				Color8(120, 230, 255), dark, 1.4)
			ci.draw_line(P.call(-0.6, 0.5), P.call(0.6, -0.5), Color(1, 1, 1, 0.75), lw, true)
		45:  # Highcrest Banner: a royal-blue banner with a gold crest
			ci.draw_line(P.call(-0.5, -0.8), P.call(-0.5, 0.8), Color8(150, 110, 60), lw * 2.0, true)
			_shape(ci, PackedVector2Array([P.call(-0.46, -0.72), P.call(0.6, -0.66), P.call(0.48, -0.1), P.call(0.6, 0.38),
				P.call(-0.46, 0.3)]), Color8(50, 80, 170), dark, 1.4)
			ci.draw_circle(P.call(0.06, -0.2), s * 0.16, Defs.GOLD)
		46:  # Wyrdwood Staff: a gnarled staff with a green hex sigil
			ci.draw_line(P.call(-0.5, 0.8), P.call(0.3, -0.4), Color8(110, 80, 50), lw * 2.6, true)
			ci.draw_circle(P.call(0.36, -0.48), s * 0.24, Color8(130, 220, 110, 200))
			ci.draw_arc(P.call(0.36, -0.48), s * 0.32, 0.0, TAU, 16, Color8(190, 120, 255), lw, true)
		47:  # Ravenous Sickle: a black sickle with a red inner edge
			ci.draw_arc(P.call(0.1, -0.1), s * 0.58, PI * 0.9, PI * 2.1, 20, Color8(40, 36, 44), lw * 3.0, true)
			ci.draw_arc(P.call(0.1, -0.1), s * 0.48, PI * 1.0, PI * 2.0, 20, Defs.BLOOD_C, lw * 1.2, true)
			ci.draw_line(P.call(-0.46, 0.0), P.call(-0.62, 0.8), Color8(120, 84, 52), lw * 2.0, true)
		48:  # Arcflare Wand: a silver wand forking violet lightning
			ci.draw_line(P.call(-0.6, 0.7), P.call(0.2, -0.2), Color8(210, 214, 226), lw * 2.0, true)
			var bolt := PackedVector2Array([P.call(0.2, -0.2), P.call(0.5, -0.36), P.call(0.36, -0.5), P.call(0.72, -0.78)])
			ci.draw_polyline(bolt, Color8(200, 150, 255), lw * 1.4, true)
		_:  # Briarhide Cuirass: a breastplate bound in thorned vines
			_item_shield(ci, P, Color8(110, 130, 110))
			for k in 3:
				ci.draw_line(P.call(-0.5, -0.4 + k * 0.32), P.call(0.5, -0.24 + k * 0.32), Color8(60, 130, 60), lw * 1.3, true)

static func _item_gold_frame(ci: CanvasItem, r: Rect2, col := Defs.GOLD) -> void:
	var c := r.get_center()
	var s := r.size.x * 0.5
	var t := maxf(1.0, s * 0.07)
	ci.draw_rect(r.grow(-t * 0.5), col, false, t)
	if s > 16.0:
		ci.draw_rect(r.grow(-t * 2.2), Color(col.darkened(0.3), 0.8), false, 1.0)
	var k := maxf(1.5, s * 0.1)
	for p in [r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]:
		var q: Vector2 = p + (c - p).normalized() * k * 0.9
		ci.draw_colored_polygon(PackedVector2Array([q + Vector2(0, -k), q + Vector2(k, 0), q + Vector2(0, k), q + Vector2(-k, 0)]), col)

# ------------------------------------------------------------------ Tharvok's relics

static func relic_colour(name: String) -> Color:
	return Defs.TIDE_C if name == "ember" else Defs.PEARL_C

## A relic's backdrop (Icons.RELICS): the Undertide's deep river teal, warmed by the
## relic's own colour, with its glow behind the illustration.
static func relic_back(ci: CanvasItem, r: Rect2, name: String) -> void:
	var col := relic_colour(name)
	var top := Color8(22, 72, 82).lerp(col.darkened(0.5), 0.22)
	var bot := Color8(4, 15, 20)
	ci.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]),
		PackedColorArray([top.lightened(0.08), top, bot, bot.darkened(0.2)]))
	var c := r.get_center()
	var s := r.size.x * 0.5
	for k in 3:
		ci.draw_circle(c, s * (0.92 - k * 0.22), Color(col, 0.05 + k * 0.035))

## A relic's illustration: the Tide Ember, a flame burning on a curling wave; the Deep
## Pearl, lustrous in an open shell.
static func relic_art(ci: CanvasItem, r: Rect2, name: String) -> void:
	var c := r.get_center()
	var s := r.size.x * 0.5
	var P := func(x: float, y: float) -> Vector2: return c + Vector2(x, y) * s
	if name == "ember":
		_relic_ember(ci, P, s)
	else:
		_relic_pearl(ci, P, s)

## The relic tier's metalwork rim, in the river teal.
static func relic_trim(ci: CanvasItem, r: Rect2) -> void:
	_item_gold_frame(ci, r, Icons.TIER_COLS[Icons.Tier.RELIC])

static func _relic_ember(ci: CanvasItem, P: Callable, s: float) -> void:
	var rim := Color(0.02, 0.05, 0.06, 0.95)
	# the tide: a dark teal wave curling under the flame, foam along its crest
	var deep := Color8(26, 110, 122)
	var foam := Color8(150, 232, 230)
	_shape(ci, PackedVector2Array([P.call(-0.78, 0.72), P.call(-0.76, 0.42), P.call(-0.58, 0.2), P.call(-0.32, 0.12),
		P.call(-0.12, 0.22), P.call(-0.28, 0.28), P.call(-0.36, 0.4), P.call(-0.16, 0.48), P.call(0.16, 0.4),
		P.call(0.44, 0.3), P.call(0.66, 0.36), P.call(0.8, 0.5), P.call(0.78, 0.72)]), deep, rim, 1.4)
	_shape(ci, PackedVector2Array([P.call(-0.7, 0.66), P.call(-0.66, 0.46), P.call(-0.5, 0.3), P.call(-0.4, 0.42),
		P.call(-0.2, 0.56), P.call(0.2, 0.48), P.call(0.6, 0.44), P.call(0.72, 0.66)]), deep.darkened(0.35), Color(0, 0, 0, 0), 0.0)
	var w := maxf(1.2, s * 0.06)
	ci.draw_polyline(PackedVector2Array([P.call(-0.74, 0.44), P.call(-0.58, 0.24), P.call(-0.32, 0.16), P.call(-0.16, 0.22)]), foam, w, true)
	ci.draw_polyline(PackedVector2Array([P.call(-0.12, 0.46), P.call(0.16, 0.38), P.call(0.44, 0.28), P.call(0.68, 0.36)]), Color(foam, 0.75), w * 0.8, true)
	# the ember: a flame rising from the crest, orange round a white-gold heart
	ci.draw_circle(P.call(0, -0.08), s * 0.52, Color(Defs.TIDE_C, 0.16))
	_shape(ci, PackedVector2Array([P.call(0.02, -0.8), P.call(0.2, -0.48), P.call(0.36, -0.22), P.call(0.38, 0.04),
		P.call(0.24, 0.24), P.call(0.02, 0.3), P.call(-0.22, 0.24), P.call(-0.36, 0.04), P.call(-0.32, -0.2),
		P.call(-0.2, -0.3), P.call(-0.18, -0.52), P.call(-0.04, -0.42)]), Color8(232, 104, 36), Color(0.22, 0.06, 0.02, 0.9), 1.3)
	_shape(ci, PackedVector2Array([P.call(0.04, -0.52), P.call(0.22, -0.18), P.call(0.24, 0.04), P.call(0.12, 0.2),
		P.call(-0.1, 0.2), P.call(-0.22, 0.04), P.call(-0.18, -0.16), P.call(-0.06, -0.26)]), Defs.TIDE_C.lightened(0.1), Color(0, 0, 0, 0), 0.0)
	_shape(ci, PackedVector2Array([P.call(0.02, -0.24), P.call(0.12, -0.04), P.call(0.08, 0.13), P.call(-0.06, 0.13),
		P.call(-0.12, -0.04)]), Color8(255, 244, 200), Color(0, 0, 0, 0), 0.0)
	for q in [Vector3(0.44, -0.5, 0.05), Vector3(-0.42, -0.6, 0.04), Vector3(0.3, -0.76, 0.035)]:
		ci.draw_circle(P.call(q.x, q.y), maxf(1.0, s * q.z), Color8(255, 214, 140))

static func _relic_pearl(ci: CanvasItem, P: Callable, s: float) -> void:
	var rim := Color(0.02, 0.05, 0.07, 0.95)
	var shell := Color8(40, 100, 116)
	var ridge := Color8(98, 178, 190)
	var w := maxf(1.0, s * 0.045)
	# the shell's lid, open behind the pearl
	var lid := PackedVector2Array()
	for k in 13:
		var a := PI + PI * k / 12.0
		lid.append(P.call(cos(a) * 0.7, -0.02 + sin(a) * 0.5))
	_shape(ci, lid, shell.darkened(0.3), rim, 1.3)
	for k in 5:
		var a := PI + PI * (k + 1) / 6.0
		ci.draw_line(P.call(0, -0.02), P.call(cos(a) * 0.62, -0.02 + sin(a) * 0.44), Color(ridge, 0.4), w, true)
	# the pearl, lit from the top left, a nacre sheen round its lower edge
	var c: Vector2 = P.call(0, 0.02)
	ci.draw_circle(c, s * 0.38, Color(0.03, 0.05, 0.08, 0.9))
	ci.draw_circle(c, s * 0.35, Defs.PEARL_C.darkened(0.3))
	ci.draw_circle(c + Vector2(-0.05, -0.06) * s, s * 0.28, Defs.PEARL_C.darkened(0.06))
	ci.draw_circle(c + Vector2(-0.1, -0.11) * s, s * 0.17, Defs.PEARL_C.lightened(0.45))
	ci.draw_arc(c, s * 0.29, 0.2, 1.9, 16, Color(1.0, 0.8, 0.92, 0.55), maxf(1.0, s * 0.05), true)
	ci.draw_circle(c + Vector2(-0.14, -0.15) * s, maxf(1.0, s * 0.07), Color(1, 1, 1, 0.95))
	# the shell's lower half in front of it
	var base := PackedVector2Array()
	for k in 13:
		var a := PI * k / 12.0
		base.append(P.call(cos(a) * 0.76, 0.26 + sin(a) * 0.46))
	_shape(ci, base, shell, rim, 1.3)
	for k in 6:
		var a := PI * (k + 0.5) / 6.0
		ci.draw_line(P.call(cos(a) * 0.14, 0.3 + sin(a) * 0.08), P.call(cos(a) * 0.66, 0.26 + sin(a) * 0.38), Color(ridge, 0.6), w, true)
	ci.draw_line(P.call(-0.74, 0.26), P.call(0.74, 0.26), ridge.lightened(0.25), maxf(1.2, s * 0.06), true)
	_star(ci, P.call(0.42, -0.44), s * 0.16, Color(1, 0.98, 0.9, 0.95))

# ------------------------------------------------------------------ jungle emblems

## A minimap jungle emblem's backdrop (Icons.draw_emblem): umber for a camp, deep
## river teal for Tharvok.
static func emblem_back(kind: int) -> Color:
	return Color8(10, 40, 46) if kind == Icons.BOSS_EMBLEM else Color8(48, 33, 18)

## A jungle emblem's creature on a disc of radius s at c: a Mire Imp (small camp), a
## Ridge Lynx (medium), the Stone Warden's crystal-crowned face (large), an Elder Drake
## (elder), Tharvok (his pit). `dim` and `a` tone it down where it is drawn directly.
static func emblem_art(ci: CanvasItem, c: Vector2, s: float, kind: int, dim := false, a := 1.0) -> void:
	var P := func(x: float, y: float) -> Vector2: return c + Vector2(x, y) * s
	var rim := Color(0.04, 0.03, 0.02, 0.9 * a)
	var T := func(col: Color) -> Color: return Color(col.darkened(0.45) if dim else col, col.a * a)
	var w := maxf(1.0, s * 0.05)
	match kind:
		0:  # Mire Imp: a round head, wide pointed ears
			var skin := Color8(226, 184, 116)
			for side in [-1.0, 1.0]:
				_shape(ci, PackedVector2Array([P.call(side * 0.26, -0.2), P.call(side * 0.84, -0.46), P.call(side * 0.36, 0.08)]), T.call(skin.darkened(0.12)), rim, w)
			ci.draw_circle(P.call(0, 0.06), s * 0.42, rim)
			ci.draw_circle(P.call(0, 0.06), s * 0.38, T.call(skin))
			ci.draw_circle(P.call(-0.06, -0.04), s * 0.22, T.call(skin.lightened(0.18)))
			for side in [-1.0, 1.0]:
				ci.draw_circle(P.call(side * 0.15, 0.0), s * 0.085, T.call(Color8(255, 236, 120)))
				ci.draw_circle(P.call(side * 0.15, 0.0), s * 0.04, rim)
			ci.draw_arc(P.call(0, 0.12), s * 0.16, 0.5, PI - 0.5, 8, rim, w, true)
		1:  # Ridge Lynx: a broad face, tufted ears, a ruff at the cheeks
			var fur := Color8(214, 168, 104)
			for side in [-1.0, 1.0]:
				_shape(ci, PackedVector2Array([P.call(side * 0.44, -0.12), P.call(side * 0.38, -0.78), P.call(side * 0.1, -0.32)]), T.call(fur.darkened(0.1)), rim, w)
				ci.draw_line(P.call(side * 0.38, -0.76), P.call(side * 0.36, -0.94), T.call(Color8(60, 40, 24)), w * 1.4, true)
				_shape(ci, PackedVector2Array([P.call(side * 0.44, -0.02), P.call(side * 0.7, 0.22), P.call(side * 0.38, 0.28)]), T.call(fur.lightened(0.25)), rim, w)
			_shape(ci, PackedVector2Array([P.call(-0.46, -0.1), P.call(-0.3, -0.32), P.call(0.3, -0.32), P.call(0.46, -0.1),
				P.call(0.4, 0.22), P.call(0.16, 0.46), P.call(0, 0.52), P.call(-0.16, 0.46), P.call(-0.4, 0.22)]), T.call(fur), rim, w)
			_shape(ci, PackedVector2Array([P.call(-0.2, 0.14), P.call(0.2, 0.14), P.call(0.14, 0.42), P.call(0, 0.48), P.call(-0.14, 0.42)]), T.call(fur.lightened(0.35)), Color(0, 0, 0, 0), 0.0)
			for side in [-1.0, 1.0]:
				_shape(ci, PackedVector2Array([P.call(side * 0.06, -0.06), P.call(side * 0.18, -0.14), P.call(side * 0.3, -0.06), P.call(side * 0.18, 0.0)]), T.call(Color8(214, 236, 120)), rim, w * 0.7)
			_shape(ci, PackedVector2Array([P.call(-0.07, 0.16), P.call(0.07, 0.16), P.call(0, 0.24)]), T.call(Color8(70, 40, 34)), Color(0, 0, 0, 0), 0.0)
		2:  # Stone Warden: a blocky stone face, crystal shards for a crown, glowing eyes
			var stone := Color8(168, 158, 138)
			var crystal := Color8(150, 226, 255)
			for q in [Vector3(-0.3, -0.8, 0.12), Vector3(0.0, -0.94, 0.14), Vector3(0.3, -0.78, 0.12)]:
				_shape(ci, PackedVector2Array([P.call(q.x - q.z, -0.44), P.call(q.x, q.y), P.call(q.x + q.z, -0.44)]), T.call(crystal), rim, w)
			_shape(ci, PackedVector2Array([P.call(-0.46, -0.5), P.call(0.46, -0.5), P.call(0.58, -0.08), P.call(0.48, 0.46),
				P.call(0.2, 0.64), P.call(-0.2, 0.64), P.call(-0.48, 0.46), P.call(-0.58, -0.08)]), T.call(stone), rim, w * 1.2)
			_shape(ci, PackedVector2Array([P.call(-0.46, -0.5), P.call(0.0, -0.5), P.call(-0.1, 0.0), P.call(-0.52, 0.2), P.call(-0.58, -0.08)]), T.call(stone.lightened(0.16)), Color(0, 0, 0, 0), 0.0)
			ci.draw_line(P.call(-0.46, -0.14), P.call(0.46, -0.14), rim, w * 2.2, true)
			for side in [-1.0, 1.0]:
				_shape(ci, PackedVector2Array([P.call(side * 0.08, 0.0), P.call(side * 0.22, -0.06), P.call(side * 0.36, 0.0), P.call(side * 0.22, 0.06)]), T.call(crystal.lightened(0.2)), Color(0, 0, 0, 0), 0.0)
			ci.draw_line(P.call(-0.22, 0.34), P.call(0.22, 0.34), rim, w * 1.6, true)
			ci.draw_polyline(PackedVector2Array([P.call(0.12, -0.5), P.call(0.04, -0.3), P.call(0.16, -0.2)]), rim, w, true)
		3:  # Elder Drake: a long horned head, frills, eyes like coals
			var hide := Color8(184, 96, 62)
			var horn := Color8(240, 214, 160)
			for side in [-1.0, 1.0]:
				_shape(ci, PackedVector2Array([P.call(side * 0.28, -0.34), P.call(side * 0.74, -0.84), P.call(side * 0.5, -0.28)]), T.call(horn), rim, w)
				_shape(ci, PackedVector2Array([P.call(side * 0.44, -0.12), P.call(side * 0.82, -0.04), P.call(side * 0.42, 0.08)]), T.call(hide.darkened(0.25)), rim, w)
				_shape(ci, PackedVector2Array([P.call(side * 0.4, 0.1), P.call(side * 0.7, 0.24), P.call(side * 0.32, 0.26)]), T.call(hide.darkened(0.25)), rim, w)
			_shape(ci, PackedVector2Array([P.call(-0.36, -0.38), P.call(0.36, -0.38), P.call(0.48, -0.1), P.call(0.32, 0.22),
				P.call(0.2, 0.64), P.call(-0.2, 0.64), P.call(-0.32, 0.22), P.call(-0.48, -0.1)]), T.call(hide), rim, w * 1.2)
			_shape(ci, PackedVector2Array([P.call(-0.12, -0.38), P.call(0.12, -0.38), P.call(0.06, 0.5), P.call(-0.06, 0.5)]), T.call(hide.lightened(0.18)), Color(0, 0, 0, 0), 0.0)
			for side in [-1.0, 1.0]:
				_shape(ci, PackedVector2Array([P.call(side * 0.1, -0.16), P.call(side * 0.34, -0.2), P.call(side * 0.28, -0.06)]), T.call(Color8(255, 170, 60)), rim, w * 0.7)
				ci.draw_circle(P.call(side * 0.08, 0.54), maxf(0.8, s * 0.04), rim)
		_:  # Tharvok: a broad river head, great curled horns, fins, tusks, pale eyes
			var hide := Defs.BOSS_C.darkened(0.12)
			var bone := Color8(236, 228, 204)
			for side in [-1.0, 1.0]:
				_shape(ci, PackedVector2Array([P.call(side * 0.4, -0.2), P.call(side * 0.7, -0.3), P.call(side * 0.88, -0.5), P.call(side * 0.84, -0.86),
					P.call(side * 0.72, -0.56), P.call(side * 0.58, -0.44), P.call(side * 0.28, -0.42)]), T.call(bone), rim, w)
				_shape(ci, PackedVector2Array([P.call(side * 0.48, -0.08), P.call(side * 0.86, 0.06), P.call(side * 0.5, 0.2)]), T.call(hide.darkened(0.3)), rim, w)
			_shape(ci, PackedVector2Array([P.call(-0.5, -0.2), P.call(-0.36, -0.44), P.call(0.36, -0.44), P.call(0.5, -0.2),
				P.call(0.48, 0.2), P.call(0.3, 0.5), P.call(-0.3, 0.5), P.call(-0.48, 0.2)]), T.call(hide), rim, w * 1.2)
			_shape(ci, PackedVector2Array([P.call(-0.36, -0.44), P.call(0.0, -0.44), P.call(-0.14, 0.0), P.call(-0.46, 0.12), P.call(-0.5, -0.2)]), T.call(hide.lightened(0.2)), Color(0, 0, 0, 0), 0.0)
			for side in [-1.0, 1.0]:
				ci.draw_line(P.call(side * 0.06, -0.2), P.call(side * 0.34, -0.1), rim, w * 1.6, true)
				ci.draw_circle(P.call(side * 0.2, -0.06), s * 0.075, T.call(Color8(214, 255, 250)))
				_shape(ci, PackedVector2Array([P.call(side * 0.14, 0.32), P.call(side * 0.24, 0.66), P.call(side * 0.06, 0.4)]), T.call(bone), rim, w * 0.7)
