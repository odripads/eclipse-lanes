class_name Art
## The painted key art (../assets/art, copied into assets/game/art by build.sh): the menu
## backdrop, the loading screen and a splash per hero, 1280x720 JPEGs imported
## lossless (never VRAM-compressed). Each one loads once, on ResourceLoader's worker
## threads, and stays cached until released: the menu releases the splashes when a
## match starts. Nothing here touches the disk on the match's hot path.
##
## Also the drawing helpers the art screens share: a cover-fit draw with a slow drift,
## gradient scrims that keep text legible over the paintings, and a soft vignette.

const DIR := "res://assets/game/art/"
const MENU := "menu"
const LOADING := "loading"

static var _tex := {}       # name -> Texture2D, loaded
static var _pending := {}   # name -> path, requested and still loading
static var _vignette: GradientTexture2D

static func path(name: String) -> String:
	return DIR + name + ".jpg"

## The splash of hero `h` (Defs.HEROES order), filed under its asset key
## (Defs.HERO_SLUGS: "veyra", "mordren", ...), never its display name.
static func splash(h: int) -> String:
	return Defs.HERO_SLUGS[posmod(h, Defs.HERO_SLUGS.size())]

## Every piece: menu, loading, then each hero's splash.
static func names() -> PackedStringArray:
	var out := PackedStringArray([MENU, LOADING])
	for h in Defs.HEROES.size():
		out.append(splash(h))
	return out

## Start loading `name` on a worker thread. Does nothing once it is loaded or loading.
static func request(name: String) -> void:
	if _tex.has(name) or _pending.has(name):
		return
	var p := path(name)
	if not ResourceLoader.exists(p):
		push_warning("Art: %s is missing (run godot/build.sh)" % p)
		return
	if ResourceLoader.load_threaded_request(p, "Texture2D") == OK:
		_pending[name] = p

## The texture once it has loaded, else null. Never waits.
static func peek(name: String) -> Texture2D:
	var t: Texture2D = _tex.get(name)
	if t != null or not _pending.has(name):
		return t
	if ResourceLoader.load_threaded_get_status(_pending[name]) == ResourceLoader.THREAD_LOAD_IN_PROGRESS:
		return null
	return _finish(name)

## The texture, waiting for its load if it is still running. For screens that show
## before a match runs (the loading screen); requested early, it is usually there.
static func take(name: String) -> Texture2D:
	request(name)
	if _pending.has(name):
		return _finish(name)
	return _tex.get(name)

static func _finish(name: String) -> Texture2D:
	var t := ResourceLoader.load_threaded_get(_pending[name]) as Texture2D
	_pending.erase(name)
	if t != null:
		_tex[name] = t
	return t

## Drop `name`: its texture is freed once nothing else holds it. A load still running
## is collected first, so no finished load lingers inside ResourceLoader.
static func release(name: String) -> void:
	if _pending.has(name):
		ResourceLoader.load_threaded_get(_pending[name])
		_pending.erase(name)
	_tex.erase(name)

## Names loaded or loading (the probe checks that no splash outlives the menu).
static func held() -> PackedStringArray:
	var out := PackedStringArray()
	for n in _tex.keys():
		out.append(n)
	for n in _pending.keys():
		out.append(n)
	return out

## Exit: collect running loads and drop every texture while the renderer still exists.
static func clear() -> void:
	for n in _pending.keys():
		ResourceLoader.load_threaded_get(_pending[n])
	_pending.clear()
	_tex.clear()
	_vignette = null

# ------------------------------------------------------------------ drawing

## The part of a `tex_size` texture that covers `r` (cropping what overflows), zoomed by
## `zoom` >= 1 and placed by `focus`: (0, 0) keeps the top left, (1, 1) the bottom right.
static func cover_region(tex_size: Vector2, r: Rect2, zoom := 1.0, focus := Vector2(0.5, 0.5)) -> Rect2:
	var k := maxf(r.size.x / tex_size.x, r.size.y / tex_size.y) * maxf(zoom, 1.0)
	var src := r.size / k
	return Rect2((tex_size - src) * focus.clamp(Vector2.ZERO, Vector2.ONE), src)

## Draw `tex` covering `r`, cropped to fit (see cover_region).
static func cover(ci: CanvasItem, tex: Texture2D, r: Rect2, zoom := 1.0, focus := Vector2(0.5, 0.5),
		modulate := Color.WHITE) -> void:
	ci.draw_texture_rect_region(tex, r, cover_region(tex.get_size(), r, zoom, focus), modulate)

## A slow Ken Burns drift for the backdrops at `t` seconds: the zoom eases from 1.01 to
## 1.03 over 30 s and back over the next 30 (2%, slow enough to feel rather than see),
## and the crop pans a little with it. Returns [zoom, focus] for `cover`.
static func drift(t: float) -> Array:
	var phase := 0.5 - 0.5 * cos(TAU * t / 60.0)
	return [1.01 + 0.02 * phase, Vector2(0.35 + 0.3 * phase, 0.5)]

## A gradient band (a scrim) behind text: `col` at alpha `a0` at `from` easing (smoothstep)
## to `a1` at `to`, held at `a0` before `from` and `a1` after `to`. `axis` 0 runs across
## the screen (x), 1 down it (y). `r` is the screen.
static func band(ci: CanvasItem, r: Rect2, axis: int, from: float, to: float, col: Color, a0: float, a1: float) -> void:
	const STEPS := 10
	var lo := minf(from, to)
	var hi := maxf(from, to)
	var a_lo := a0 if from <= to else a1
	var a_hi := a1 if from <= to else a0
	var edge0 := r.position.x if axis == 0 else r.position.y
	var edge1 := r.end.x if axis == 0 else r.end.y
	if a_lo > 0.0 and lo > edge0:
		_strip(ci, r, axis, edge0, lo, Color(col, a_lo), Color(col, a_lo))
	if a_hi > 0.0 and hi < edge1:
		_strip(ci, r, axis, hi, edge1, Color(col, a_hi), Color(col, a_hi))
	for k in STEPS:
		var u0 := float(k) / STEPS
		var u1 := float(k + 1) / STEPS
		_strip(ci, r, axis, lerpf(lo, hi, u0), lerpf(lo, hi, u1),
			Color(col, lerpf(a_lo, a_hi, smoothstep(0.0, 1.0, u0))),
			Color(col, lerpf(a_lo, a_hi, smoothstep(0.0, 1.0, u1))))

## Alpha of `band` at coordinate `v` along its axis (for the probe's contrast check).
static func band_alpha(v: float, from: float, to: float, a0: float, a1: float) -> float:
	if is_equal_approx(from, to):
		return a0 if v < from else a1
	return lerpf(a0, a1, smoothstep(0.0, 1.0, clampf((v - from) / (to - from), 0.0, 1.0)))

static func _strip(ci: CanvasItem, r: Rect2, axis: int, p0: float, p1: float, c0: Color, c1: Color) -> void:
	if p1 <= p0:
		return
	var pts: PackedVector2Array
	if axis == 0:
		pts = PackedVector2Array([Vector2(p0, r.position.y), Vector2(p1, r.position.y), Vector2(p1, r.end.y), Vector2(p0, r.end.y)])
	else:
		pts = PackedVector2Array([Vector2(r.position.x, p0), Vector2(r.end.x, p0), Vector2(r.end.x, p1), Vector2(r.position.x, p1)])
	var cols := PackedColorArray([c0, c1, c1, c0]) if axis == 0 else PackedColorArray([c0, c0, c1, c1])
	ci.draw_polygon(pts, cols)

## Text straight on the art: drawn with Ui.text, and its box, colour, size, outline and
## string noted in `rec`, so the probe can check its contrast against the painting under it.
static func say(ci: CanvasItem, rec: Array, s: String, pos: Vector2, size: int, color: Color,
		font: Font = null, outline := 0) -> void:
	if font == null:
		font = Ui.body()
	Ui.text(ci, s, pos, size, color, font, HORIZONTAL_ALIGNMENT_LEFT, -1, outline)
	var w := font.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	rec.append([Rect2(pos.x, pos.y - font.get_ascent(size), w, font.get_height(size)), color, size, outline, s])

## `say` wrapped at word breaks into lines no wider than `width` (at most `lines`).
static func say_wrap(ci: CanvasItem, rec: Array, s: String, pos: Vector2, width: float, size: int,
		color: Color, lines := 2, font: Font = null) -> void:
	if font == null:
		font = Ui.body()
	var line := ""
	var y := pos.y
	var n := 0
	for word in s.split(" "):
		var next := word if line == "" else line + " " + word
		if line != "" and font.get_string_size(next, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x > width and n < lines - 1:
			say(ci, rec, line, Vector2(pos.x, y), size, color, font, 2)
			y += font.get_height(size)
			n += 1
			line = word
		else:
			line = next
	if line != "":
		say(ci, rec, line, Vector2(pos.x, y), size, color, font, 2)

## Darken the corners of `r`: an elliptical vignette, `strength` its alpha at the corners.
static func vignette(ci: CanvasItem, r: Rect2, strength := 0.55) -> void:
	if _vignette == null:
		var g := Gradient.new()
		g.offsets = PackedFloat32Array([0.0, 0.55, 1.0])
		g.colors = PackedColorArray([Color(0, 0, 0, 0), Color(0, 0, 0, 0), Color(0, 0, 0, 1)])
		_vignette = GradientTexture2D.new()
		_vignette.gradient = g
		_vignette.fill = GradientTexture2D.FILL_RADIAL
		_vignette.fill_from = Vector2(0.5, 0.5)
		_vignette.fill_to = Vector2(1.0, 1.0)
		_vignette.width = 256
		_vignette.height = 256
	ci.draw_texture_rect(_vignette, r, false, Color(1, 1, 1, strength))
