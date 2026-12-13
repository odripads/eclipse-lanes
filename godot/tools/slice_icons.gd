extends SceneTree
## Slices painted ability sheets into the per-hero icon sheets both clients read.
##
##   godot --headless --path godot -s tools/slice_icons.gd -- <sheets dir> [out dir]
##
## A source sheet is `<hero>.png` (any square size, 1024 px so far): four paintings in a
## 2x2 grid, Q top-left, W top-right, E bottom-left, R bottom-right, split by thin black
## gutters. For each sheet the tool finds the gutters (rows and columns that are almost
## all near-black: the centre cross and any outer border), trims them and a 2 px fringe
## off each cell, centre-crops each cell to a square, downscales it to 128 px with a
## Lanczos filter, and packs the four back in the same order into
## `<out>/<hero>.png` (256 x 256, RGB). The default out dir is ../assets/icons/spells
## (shared: the 2D client embeds it, godot/build.sh copies it into the Godot project).
##
## It also writes `<out>/fingerprints.json`: per hero and slot, a 4x4 grid of the source
## cell's mean colours. The probe checks every packed cell against it, so a hero's icon
## for a slot is the painting from that slot's quadrant of the source sheet.

const CELL := 128
## A pixel is gutter-dark when no channel exceeds this.
const DARK := 26
## A row or column is gutter when at least this share of it is dark.
const GUTTER_SHARE := 0.9
const FRINGE := 2

func _init() -> void:
	var args := OS.get_cmdline_user_args()
	if args.is_empty():
		push_error("usage: godot --headless --path godot -s tools/slice_icons.gd -- <sheets dir> [out dir]")
		quit(2)
		return
	var src: String = args[0]
	var out: String = args[1] if args.size() > 1 else ProjectSettings.globalize_path("res://").path_join("../assets/icons/spells").simplify_path()
	DirAccess.make_dir_recursive_absolute(out)
	var prints := {}
	var fp_path := out.path_join("fingerprints.json")
	if FileAccess.file_exists(fp_path):
		var old = JSON.parse_string(FileAccess.get_file_as_string(fp_path))
		if old is Dictionary:
			prints = old
	var names := PackedStringArray()
	for f in DirAccess.get_files_at(src):
		if f.get_extension().to_lower() == "png" and not f.begins_with("."):
			names.append(f)
	names.sort()
	var bad := 0
	for f in names:
		var hero := f.get_basename().to_lower()
		var img := Image.load_from_file(src.path_join(f))
		if img == null or img.is_empty():
			print("SLICE %s: unreadable" % hero)
			bad += 1
			continue
		img.convert(Image.FORMAT_RGB8)
		var cells := _cells(img, hero)
		if cells.is_empty():
			bad += 1
			continue
		var sheet := Image.create_empty(CELL * 2, CELL * 2, false, Image.FORMAT_RGB8)
		var fp: Array = []
		for slot in 4:
			var r: Rect2i = cells[slot]
			var cell := img.get_region(r)
			fp.append(fingerprint(cell))
			cell.resize(CELL, CELL, Image.INTERPOLATE_LANCZOS)
			sheet.blit_rect(cell, Rect2i(0, 0, CELL, CELL), Vector2i((slot % 2) * CELL, (slot / 2) * CELL))
		var err := sheet.save_png(out.path_join(hero + ".png"))
		if err != OK:
			print("SLICE %s: could not write (%d)" % [hero, err])
			bad += 1
			continue
		prints[hero] = fp
		print("SLICE %s: cells %s" % [hero, ", ".join(cells.map(func(c: Rect2i) -> String: return "%d,%d %dx%d" % [c.position.x, c.position.y, c.size.x, c.size.y]))])
	var keys := prints.keys()
	keys.sort()
	var ordered := {}
	for k in keys:
		ordered[k] = prints[k]
	var file := FileAccess.open(fp_path, FileAccess.WRITE)
	file.store_string(JSON.stringify(ordered, "\t") + "\n")
	file.close()
	print("SLICE done: %d sheets, %d failed, out %s" % [names.size() - bad, bad, out])
	quit(1 if bad > 0 else 0)

## The four cells of a sheet (Q, W, E, R) as square source rects, or [] when its gutters
## can't be found.
func _cells(img: Image, hero: String) -> Array:
	var w := img.get_width()
	var h := img.get_height()
	var data := img.get_data()
	var rows := PackedFloat32Array()
	var cols := PackedFloat32Array()
	rows.resize(h)
	cols.resize(w)
	for y in h:
		var dark := 0
		var i := y * w * 3
		for x in w:
			if data[i] <= DARK and data[i + 1] <= DARK and data[i + 2] <= DARK:
				dark += 1
				cols[x] += 1.0
			i += 3
		rows[y] = float(dark) / w
	for x in w:
		cols[x] /= h
	var hy := _centre_run(rows)
	var vx := _centre_run(cols)
	if hy.x < 0 or vx.x < 0:
		print("SLICE %s: no centre gutter found (rows %s, columns %s)" % [hero, hy, vx])
		return []
	var top := _edge_run(rows, false)
	var bottom := _edge_run(rows, true)
	var left := _edge_run(cols, false)
	var right := _edge_run(cols, true)
	var xs := [[left, vx.x], [vx.y + 1, w - right]]
	var ys := [[top, hy.x], [hy.y + 1, h - bottom]]
	var out: Array = []
	for slot in 4:
		var x0: int = xs[slot % 2][0] + FRINGE
		var x1: int = xs[slot % 2][1] - FRINGE
		var y0: int = ys[slot / 2][0] + FRINGE
		var y1: int = ys[slot / 2][1] - FRINGE
		var side := mini(x1 - x0, y1 - y0)
		if side < CELL:
			print("SLICE %s: cell %d too small (%dx%d)" % [hero, slot, x1 - x0, y1 - y0])
			return []
		out.append(Rect2i(x0 + (x1 - x0 - side) / 2, y0 + (y1 - y0 - side) / 2, side, side))
	return out

## The gutter run nearest the middle of a profile, as (first, last) index; (-1, -1) when
## no line within the middle fifth is gutter.
static func _centre_run(p: PackedFloat32Array) -> Vector2i:
	var n := p.size()
	var best := Vector2i(-1, -1)
	var best_d := n
	var k := int(n * 0.4)
	while k < int(n * 0.6):
		if p[k] >= GUTTER_SHARE:
			var a := k
			while k < n and p[k] >= GUTTER_SHARE:
				k += 1
			var d := absi((a + k - 1) / 2 - n / 2)
			if d < best_d:
				best_d = d
				best = Vector2i(a, k - 1)
		k += 1
	return best

## How many lines from one end of a profile are gutter (an outer border), at most 6%.
static func _edge_run(p: PackedFloat32Array, from_end: bool) -> int:
	var n := p.size()
	var k := 0
	while k < int(n * 0.06) and p[n - 1 - k if from_end else k] >= GUTTER_SHARE:
		k += 1
	return k

## A 4x4 grid of a cell's mean colours, as 16 "rrggbb" strings, row by row.
static func fingerprint(cell: Image) -> PackedStringArray:
	var out := PackedStringArray()
	var side := cell.get_width()
	var data := cell.get_data()
	var step := side / 4.0
	for gy in 4:
		for gx in 4:
			var sum := Vector3.ZERO
			var count := 0
			for y in range(int(gy * step), int((gy + 1) * step)):
				var i := (y * side + int(gx * step)) * 3
				for x in range(int(gx * step), int((gx + 1) * step)):
					sum += Vector3(data[i], data[i + 1], data[i + 2])
					count += 1
					i += 3
			var m := sum / maxf(count, 1)
			out.append("%02x%02x%02x" % [roundi(m.x), roundi(m.y), roundi(m.z)])
	return out
