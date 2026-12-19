class_name Cursors
## Procedural mouse cursors: gilded pointer, red attack pointer, spell reticle, and a
## grey pointer over ground the hero can't stand on (trees, cliff faces, the map's rim).

static var _tex := {}
static var _current := ""

static func use(kind: String) -> void:
	if kind == _current:
		return
	_current = kind
	if DisplayServer.get_name() == "headless":
		return
	if not _tex.has(kind):
		_tex[kind] = _make(kind)
	var hot := Vector2(3, 3) if kind != "aim" else Vector2(24, 24)
	Input.set_custom_mouse_cursor(_tex[kind], Input.CURSOR_ARROW, hot)

static func _make(kind: String) -> Texture2D:
	var n := 48
	var img := Image.create(n, n, false, Image.FORMAT_RGBA8)
	var ss := 4
	if kind == "aim":
		var gold := Defs.GOLD.lightened(0.2)
		for y in n:
			for x in n:
				var cov_ring := 0.0
				var cov_dark := 0.0
				for sy in ss:
					for sx in ss:
						var p := Vector2(x + (sx + 0.5) / ss, y + (sy + 0.5) / ss) - Vector2(24, 24)
						var d := p.length()
						var tick := (absf(p.x) < 1.2 or absf(p.y) < 1.2) and d > 9.0 and d < 21.0
						if (d > 14.5 and d < 17.0) or tick:
							cov_ring += 1.0
						elif (d > 13.0 and d < 18.5) or ((absf(p.x) < 2.6 or absf(p.y) < 2.6) and d > 7.5 and d < 22.5):
							cov_dark += 1.0
				var t := float(ss * ss)
				var c := gold * Color(1, 1, 1, cov_ring / t)
				var dk := Color(0, 0, 0, 0.8 * cov_dark / t)
				img.set_pixel(x, y, c.blend(dk) if c.a < 0.01 else Color(c.r, c.g, c.b, maxf(c.a, dk.a)))
		return ImageTexture.create_from_image(img)
	var fill := Defs.GOLD if kind == "point" else (Color8(150, 146, 138) if kind == "blocked" else Color8(240, 80, 70))
	var hi := fill.lightened(0.45)
	var poly := PackedVector2Array([Vector2(3, 3), Vector2(3, 33), Vector2(11, 26), Vector2(17, 39), Vector2(23, 36), Vector2(17, 24), Vector2(28, 24)])
	var inner := PackedVector2Array()
	var centre := Vector2(12, 20)
	for p in poly:
		inner.append(centre + (p - centre) * 0.72)
	for y in n:
		for x in n:
			var c_out := 0.0
			var c_in := 0.0
			var c_hi := 0.0
			for sy in ss:
				for sx in ss:
					var p := Vector2(x + (sx + 0.5) / ss, y + (sy + 0.5) / ss)
					if Geometry2D.is_point_in_polygon(p, poly):
						c_out += 1.0
						if Geometry2D.is_point_in_polygon(p, inner):
							c_in += 1.0
							if p.x - 3.0 < (p.y - 3.0) * 0.35 + 3.0:
								c_hi += 1.0
			var t := float(ss * ss)
			if c_out <= 0.0:
				img.set_pixel(x, y, Color(0, 0, 0, 0))
				continue
			var col := Color(0.06, 0.05, 0.03).lerp(fill, c_in / maxf(c_out, 1.0))
			col = col.lerp(hi, c_hi / maxf(c_out, 1.0) * 0.6)
			col.a = c_out / t
			img.set_pixel(x, y, col)
	# soft shadow under the pointer
	var out := Image.create(n, n, false, Image.FORMAT_RGBA8)
	for y in n:
		for x in n:
			var s := Color(0, 0, 0, 0)
			if x >= 2 and y >= 2:
				s = Color(0, 0, 0, img.get_pixel(x - 2, y - 2).a * 0.35)
			var c := img.get_pixel(x, y)
			out.set_pixel(x, y, s.blend(c))
	return ImageTexture.create_from_image(out)
