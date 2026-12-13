extends SceneTree
## Bakes the HUD's shared chrome into PNGs both clients draw as single textured quads:
##
##   godot --headless --path godot -s tools/bake_ui.gd -- [out dir]
##
## The default out dir is ../assets/icons/ui. Every texture is lit from the top left.
##   sweep.png        cooldown mask: 256 frames of 64 px (16 x 16). Frame k covers the part
##                    of a square still recharging when k / 255 of the cooldown is left:
##                    the clock hand starts at 12 o'clock and turns clockwise, uncovering
##                    the icon behind it. White, coverage in alpha (anti-aliased).
##   bevel_gold.png   ability frame: a bevelled gold band with a dark rim, an inner shadow
##                    over the icon's top and left edges and a soft drop shadow. The icon
##                    fills the middle 192 px (BEVEL_ICON) of the 256 px texture.
##   ornate_gold.png  the ultimate's frame: a broader band with a stud set with a garnet
##                    on each corner and a crest on top. The icon fills the middle 184 px.
##   bevel.png        the bevel in neutral pale steel, tinted per use (item tiers).
##   glow.png         a soft-edged white square (hover glow, flashes): the button fills the
##                    middle 80 px of 128.
##   ring.png         a soft white square outline on the same 80 px box (ready pulse).
##   sheen.png        a diagonal white band, 192 x 64: a 64 px window slid across it sweeps
##                    a passive item's sheen.
##   slot_empty.png   an empty inventory slot: a recessed slate square with a faint star.
## Sizes and insets are mirrored in icons.gd and src/hud/icons.rs.

const SWEEP_CELL := 64
const SWEEP_FRAMES := 256
const LIGHT := Vector3(-0.55, -0.7, 0.75)

func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var out: String = args[0] if args.size() > 0 else ProjectSettings.globalize_path("res://").path_join("../assets/icons/ui").simplify_path()
	DirAccess.make_dir_recursive_absolute(out)
	var t := Time.get_ticks_msec()
	_save(_sweep(), out, "sweep.png")
	_save(_frame(192.0, 5.0, 1.2, 3.0, Vector3(0.93, 0.75, 0.42), false), out, "bevel_gold.png")
	_save(_frame(184.0, 7.0, 1.4, 3.0, Vector3(0.95, 0.77, 0.43), true), out, "ornate_gold.png")
	_save(_frame(192.0, 5.0, 1.2, 3.0, Vector3(0.86, 0.86, 0.84), false), out, "bevel.png")
	_save(_glow(false), out, "glow.png")
	_save(_glow(true), out, "ring.png")
	_save(_sheen(), out, "sheen.png")
	_save(_slot(), out, "slot_empty.png")
	print("BAKE done in %d ms, out %s" % [Time.get_ticks_msec() - t, out])
	quit()

func _save(img: Image, dir: String, name: String) -> void:
	var err := img.save_png(dir.path_join(name))
	print("BAKE %s %dx%d %s" % [name, img.get_width(), img.get_height(), "ok" if err == OK else "error %d" % err])

## Signed distance from p to a box of half-size b with corner radius r (negative inside).
static func sd_box(p: Vector2, b: float, r: float) -> float:
	var q := p.abs() - Vector2(b - r, b - r)
	return Vector2(maxf(q.x, 0.0), maxf(q.y, 0.0)).length() + minf(maxf(q.x, q.y), 0.0) - r

## Outward normal of that box at p.
static func box_normal(p: Vector2, b: float, r: float) -> Vector2:
	var q := p.abs() - Vector2(b - r, b - r)
	var s := Vector2(signf(p.x) if p.x != 0.0 else 1.0, signf(p.y) if p.y != 0.0 else 1.0)
	if q.x > 0.0 and q.y > 0.0:
		return (q.normalized()) * s
	return Vector2(s.x, 0.0) if q.x > q.y else Vector2(0.0, s.y)

static func _ss(a: float, b: float, x: float) -> float:
	var u := clampf((x - a) / (b - a), 0.0, 1.0)
	return u * u * (3.0 - 2.0 * u)

## Derivative of smoothstep(a, b, x).
static func _dss(a: float, b: float, x: float) -> float:
	var u := (x - a) / (b - a)
	if u <= 0.0 or u >= 1.0:
		return 0.0
	return 6.0 * u * (1.0 - u) / (b - a)

static func _shade(n: Vector3, base: Vector3, spec_k: float) -> Vector3:
	var l := LIGHT.normalized()
	var h := (l + Vector3(0, 0, 1)).normalized()
	var diff := maxf(n.dot(l), 0.0)
	var spec := pow(maxf(n.dot(h), 0.0), 26.0) * spec_k
	return base * (0.16 + 1.08 * diff) + Vector3(spec, spec, spec)

## Straight-alpha "over" of colour a (alpha aa) onto colour b (alpha ba).
static func _over(a: Vector3, aa: float, b: Vector3, ba: float) -> Color:
	var oa := aa + ba * (1.0 - aa)
	if oa <= 0.0001:
		return Color(0, 0, 0, 0)
	var rgb := (a * aa + b * ba * (1.0 - aa)) / oa
	return Color(clampf(rgb.x, 0, 1), clampf(rgb.y, 0, 1), clampf(rgb.z, 0, 1), clampf(oa, 0, 1))

func _sweep() -> Image:
	var img := Image.create_empty(SWEEP_CELL * 16, SWEEP_CELL * 16, false, Image.FORMAT_LA8)
	var data := PackedByteArray()
	data.resize(img.get_width() * img.get_height() * 2)
	var w := img.get_width()
	var c := SWEEP_CELL * 0.5
	for k in SWEEP_FRAMES:
		var left := float(k) / float(SWEEP_FRAMES - 1)
		var hand := (1.0 - left) * TAU
		var dir_a := Vector2(sin(hand), -cos(hand))
		var dir_b := Vector2(0, -1)
		var ox := (k % 16) * SWEEP_CELL
		var oy := (k / 16) * SWEEP_CELL
		for y in SWEEP_CELL:
			for x in SWEEP_CELL:
				var q := Vector2(x + 0.5 - c, y + 0.5 - c)
				var cov := 0.0
				if k == SWEEP_FRAMES - 1:
					cov = 1.0
				elif k > 0:
					var th := atan2(q.x, -q.y)
					if th < 0.0:
						th += TAU
					var inside := th >= hand
					var da := _ray_dist(q, dir_a)
					var db := _ray_dist(q, dir_b)
					var d := minf(da, db)
					cov = clampf(0.5 + d, 0.0, 1.0) if inside else clampf(0.5 - d, 0.0, 1.0)
				var i := ((oy + y) * w + ox + x) * 2
				data[i] = 255
				data[i + 1] = roundi(cov * 255.0)
	img.set_data(img.get_width(), img.get_height(), false, Image.FORMAT_LA8, data)
	return img

## Distance from q to the ray from the origin along unit vector d.
static func _ray_dist(q: Vector2, d: Vector2) -> float:
	var t := q.dot(d)
	if t <= 0.0:
		return q.length()
	return absf(q.x * d.y - q.y * d.x)

## A frame for an icon `icon` texture px wide in a 256 px texture, scaled so the icon is
## the button's size in canvas px (`icon` / BUTTON): band `band` and inward overlap
## `inset` in canvas px, outer corner radius `round`, metal colour `base`.
func _frame(icon: float, band_c: float, inset_c: float, round_c: float, base: Vector3, ornate: bool) -> Image:
	const N := 256
	var button := 92.0 if ornate else 84.0
	var s := icon / button
	var hb := icon * 0.5
	var band := band_c * s
	var inset := inset_c * s
	var r_out := round_c * s
	var thick := band + inset
	var img := Image.create_empty(N, N, false, Image.FORMAT_RGBA8)
	var corner := hb + band
	# studs sit on the band's corners, centred on its middle line, so they stay compact
	var stud_c := hb + band * 0.5
	var stud := 5.4 * s
	var crest_w := 9.0 * s
	var crest_h := 5.5 * s
	for y in N:
		for x in N:
			var q := Vector2(x + 0.5 - N * 0.5, y + 0.5 - N * 0.5)
			var d_out := sd_box(q, hb + band, r_out)
			var d_in := sd_box(q, hb - inset, 1.0 * s)
			var cov := clampf(0.5 - d_out, 0.0, 1.0) * clampf(0.5 + d_in, 0.0, 1.0)
			var n := box_normal(q, hb + band, r_out)
			var t := clampf(-d_out / thick, 0.0, 1.0)
			var dh := _dss(0.0, 0.42, t) - _dss(0.58, 1.0, t)
			var nn := Vector3(n.x * dh * 0.6, n.y * dh * 0.6, 1.0).normalized()
			var metal := _shade(nn, base, 0.55)
			# engraved groove along the middle of a broad band
			if ornate:
				var g := absf(t - 0.5)
				metal *= 0.72 + 0.28 * _ss(0.02, 0.09, g)
			var rim := (0.25 + 0.75 * _ss(0.0, 1.0 * s, -d_out)) * (0.3 + 0.7 * _ss(0.0, 0.8 * s, d_in))
			metal *= rim
			var outer_d := d_out
			if ornate:
				# corner studs: bevelled diamonds on the band's corners, each set with a garnet
				for sx: float in [-1.0, 1.0]:
					for sy: float in [-1.0, 1.0]:
						var lq := q - Vector2(sx, sy) * stud_c
						var dd := absf(lq.x) + absf(lq.y) - stud * 1.42
						outer_d = minf(outer_d, dd / 1.42)
						var dc := clampf(0.5 - dd / 1.42, 0.0, 1.0)
						if dc > 0.0:
							var fn := Vector3(signf(lq.x) * 0.55, signf(lq.y) * 0.55, 1.0).normalized()
							var col := _shade(fn, base, 0.7) * (0.3 + 0.7 * _ss(0.0, 1.2 * s, -dd / 1.42))
							var gem := lq.length() - stud * 0.48
							if gem < 0.8:
								var ga := clampf(0.5 - gem, 0.0, 1.0)
								var gn := Vector3(lq.x / (stud * 0.5), lq.y / (stud * 0.5), 1.0)
								gn = Vector3(gn.x * 0.6, gn.y * 0.6, 1.0).normalized()
								var garnet := _shade(gn, Vector3(0.62, 0.1, 0.14), 1.0)
								col = col.lerp(garnet, ga)
							metal = metal.lerp(col, dc) if cov > 0.0 else col
							cov = maxf(cov, dc)
				# a crest on top: a low bevelled point rising off the band (none below, where
				# the rank pips sit)
				for sy: float in [-1.0]:
					var h := (q.y - sy * corner) * sy   # height above the band's outer edge
					if h > -band:
						var dd := maxf((absf(q.x) / crest_w + h / crest_h - 1.0) * crest_h * 0.7, -h - band)
						outer_d = minf(outer_d, dd)
						var dc := clampf(0.5 - dd, 0.0, 1.0)
						if dc > 0.0:
							var fn := Vector3(signf(q.x) * 0.45, 0.5 * sy, 1.0).normalized()
							var col := _shade(fn, base, 0.7) * (0.35 + 0.65 * _ss(0.0, 1.0 * s, -dd))
							metal = metal.lerp(col, dc)
							cov = maxf(cov, dc)
			# drop shadow under the frame, and an inner shadow over the icon's top and left
			var sh_d := sd_box(q - Vector2(0, 2.0 * s), hb + band, r_out)
			if ornate:
				sh_d = minf(sh_d, outer_d + 0.5 * s)
			var shadow := 0.55 * pow(1.0 - _ss(-1.0 * s, 7.0 * s, sh_d), 1.6)
			if d_in < 0.0:
				var depth := -d_in
				var ni := box_normal(q, hb - inset, 1.0 * s)
				var lit := Vector2(-0.62, -0.78)
				var w := 0.35 + 0.65 * clampf(0.5 + 0.5 * ni.dot(lit) / 0.78, 0.0, 1.0)
				shadow = 0.58 * w * pow(1.0 - _ss(0.0, 6.0 * s, depth), 2.0)
			img.set_pixel(x, y, _over(metal, cov, Vector3.ZERO, shadow))
	return img

func _glow(ring: bool) -> Image:
	const N := 128
	var img := Image.create_empty(N, N, false, Image.FORMAT_RGBA8)
	for y in N:
		for x in N:
			var q := Vector2(x + 0.5 - N * 0.5, y + 0.5 - N * 0.5)
			var d := sd_box(q, 40.0, 5.0)
			var a := 0.0
			if ring:
				a = exp(-pow(d / 2.6, 2.0)) + 0.35 * exp(-pow(maxf(d, 0.0) / 9.0, 2.0)) * (1.0 if d > 0.0 else 0.0)
			else:
				a = 1.0 if d <= 0.0 else pow(1.0 - _ss(0.0, 23.0, d), 2.2)
			img.set_pixel(x, y, Color(1, 1, 1, clampf(a, 0.0, 1.0)))
	return img

func _sheen() -> Image:
	var img := Image.create_empty(192, 64, false, Image.FORMAT_RGBA8)
	for y in 64:
		for x in 192:
			var u := x + 0.5 - (96.0 - (y + 0.5 - 32.0) * 0.55)
			var a := 0.55 * exp(-pow(u / 7.0, 2.0)) + 0.18 * exp(-pow((u + 15.0) / 4.0, 2.0))
			img.set_pixel(x, y, Color(1, 1, 1, clampf(a, 0.0, 1.0)))
	return img

func _slot() -> Image:
	const N := 128
	var img := Image.create_empty(N, N, false, Image.FORMAT_RGBA8)
	var top := Vector3(0.06, 0.088, 0.11)
	var low := Vector3(0.03, 0.045, 0.06)
	var gold := Vector3(0.69, 0.52, 0.24)
	for y in N:
		for x in N:
			var q := Vector2(x + 0.5 - N * 0.5, y + 0.5 - N * 0.5)
			var col := top.lerp(low, (y + 0.5) / N)
			# fine diagonal grain and a little noise, like worn slate
			var grain := sin((x + y) * 0.9) * 0.006 + (fposmod(sin(x * 12.9898 + y * 78.233) * 43758.5453, 1.0) - 0.5) * 0.02
			col += Vector3(grain, grain, grain)
			# recessed: shaded along the top and left inside edges, a faint lip bottom right
			var d := -sd_box(q, 64.0, 3.0)
			var n := box_normal(q, 64.0, 3.0)
			var lit := Vector2(-0.62, -0.78)
			var facing := clampf(0.5 + 0.5 * n.dot(lit) / 0.78, 0.0, 1.0)
			col *= 1.0 - 0.6 * facing * (1.0 - _ss(0.0, 14.0, d))
			col += Vector3(0.05, 0.06, 0.06) * (1.0 - facing) * (1.0 - _ss(0.0, 3.0, d))
			# a faint eight-pointed star engraved in the middle
			var a := atan2(q.y, q.x)
			var r := q.length()
			var star := 21.0 * (0.62 + 0.38 * pow(absf(cos(a * 4.0)), 7.0))
			var line := 1.0 - _ss(0.6, 1.8, absf(r - star))
			var ring := 1.0 - _ss(0.5, 1.5, absf(r - 9.0))
			col = col.lerp(gold, 0.16 * maxf(line, ring * 0.8))
			img.set_pixel(x, y, Color(clampf(col.x, 0, 1), clampf(col.y, 0, 1), clampf(col.z, 0, 1), 1.0))
	return img
