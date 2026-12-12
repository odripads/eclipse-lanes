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
	var key := "%s|%s|%d|%d|%s" % [fill.to_html(), border.to_html(), radius, width, shadow]
	var sb: StyleBoxFlat = _boxes.get(key)
	if sb == null:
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

## Fit text into `max_w` by shrinking the font size, centred on x.
static func fit(ci: CanvasItem, s: String, x: float, y: float, size: int, color: Color, max_w: float, font: Font = null) -> void:
	var sz := size
	while sz > 10 and width_of(s, sz, font) > max_w:
		sz -= 1
	mid(ci, s, x, y, sz, color, font)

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
static func sweep(ci: CanvasItem, r: Rect2, remaining: float, color := Color(0, 0, 0, 0.62)) -> void:
	if remaining <= 0.0:
		return
	var c := r.get_center()
	var rad := r.size.length() * 0.5
	var steps := 40
	var a0 := -PI * 0.5
	var prev := Vector2.ZERO
	var cols := PackedColorArray([color, color, color])
	for k in steps + 1:
		var a := a0 + TAU * remaining * float(k) / steps
		var p := c + Vector2(cos(a), sin(a)) * rad
		p.x = clampf(p.x, r.position.x, r.end.x)
		p.y = clampf(p.y, r.position.y, r.end.y)
		if k > 0:
			# fan triangles drawn directly: no triangulation, no degenerate-polygon errors
			ci.draw_primitive(PackedVector2Array([c, prev, p]), cols, PackedVector2Array())
		prev = p

## Procedural spell glyph inside rect r (shape from Defs.SPELL_SHAPES).
static func spell_icon(ci: CanvasItem, r: Rect2, hero: int, slot: int, ready: bool) -> void:
	var col: Color = Defs.SPELL_COLORS[hero][slot] if hero < Defs.SPELL_COLORS.size() else Defs.ACCENT[hero % 10]
	var dim := 1.0 if ready else 0.45
	# gradient background
	var top := col.darkened(0.55) * Color(dim, dim, dim)
	var bot := col.darkened(0.85)
	var pts := PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)])
	ci.draw_polygon(pts, PackedColorArray([top, top.lightened(0.1), bot, bot]))
	var c := r.get_center()
	var s := r.size.x * 0.5
	var g := Color(col.lightened(0.35), 0.95 * dim)
	var shape: String = "self"
	if hero < Defs.SPELL_SHAPES.size():
		shape = Defs.SPELL_SHAPES[hero][slot]["shape"]
	match shape:
		"line":
			ci.draw_line(c + Vector2(-s * 0.6, s * 0.6), c + Vector2(s * 0.55, -s * 0.55), g, 4.0, true)
			ci.draw_colored_polygon(PackedVector2Array([c + Vector2(s * 0.62, -s * 0.62), c + Vector2(s * 0.18, -s * 0.5), c + Vector2(s * 0.5, -s * 0.18)]), g)
			for k in 3:
				var o := Vector2(-s * 0.6 + k * 0.12 * s, s * 0.6 - k * 0.12 * s)
				ci.draw_line(c + o, c + o + Vector2(-s * 0.18, 0), g, 2.0, true)
		"self":
			ci.draw_arc(c, s * 0.55, 0, TAU, 32, g, 3.0, true)
			ci.draw_arc(c, s * 0.3, 0, TAU, 24, Color(g, 0.6), 2.0, true)
			for k in 8:
				var a := TAU * k / 8.0
				ci.draw_line(c + Vector2(cos(a), sin(a)) * s * 0.62, c + Vector2(cos(a), sin(a)) * s * 0.82, g, 2.0, true)
		"dash":
			for k in 3:
				var x0 := -s * 0.55 + k * s * 0.38
				ci.draw_polyline(PackedVector2Array([c + Vector2(x0, -s * 0.42), c + Vector2(x0 + s * 0.3, 0), c + Vector2(x0, s * 0.42)]), Color(g, 0.45 + 0.27 * k), 4.0, true)
		"point":
			ci.draw_circle(c + Vector2(0, s * 0.18), s * 0.3, Color(g, 0.35))
			ci.draw_arc(c + Vector2(0, s * 0.18), s * 0.45, 0, TAU, 32, g, 2.5, true)
			for k in 3:
				var x := (k - 1) * s * 0.35
				ci.draw_line(c + Vector2(x - s * 0.15, -s * 0.7), c + Vector2(x * 0.4, s * 0.05), g, 3.0, true)

## Procedural item glyphs, in SimBridge.shop() order.
static func item_icon(ci: CanvasItem, r: Rect2, item: int) -> void:
	var cols := [Color8(255, 140, 80), Color8(140, 180, 220), Color8(170, 150, 255), Color8(170, 220, 120), Color8(230, 80, 90), Color8(120, 200, 255)]
	var col: Color = cols[item % 6]
	var top := col.darkened(0.6)
	var bot := col.darkened(0.85)
	ci.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]),
		PackedColorArray([top, top, bot, bot]))
	var c := r.get_center()
	var s := r.size.x * 0.5
	var g := col.lightened(0.3)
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
