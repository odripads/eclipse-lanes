extends SceneTree
## Slices painted item sheets into the per-item icons both clients read.
##
##   godot --headless --path godot -s tools/slice_items.gd -- <sheet.png> <slug,slug,...> [out dir]
##   godot --headless --path godot -s tools/slice_items.gd -- --contact <icons dir> <out.png> [columns]
##
## A sheet is any square-ish image of nine paintings in a 3x3 grid, read left to right,
## top to bottom, split by black gutters (docs/item_icon_prompts.md). The slugs name the
## nine cells in that order (`Icons.slug` of the item's name: "swift_boots"); a "-"
## skips a cell. For each sheet the tool finds the two gutter runs across and down
## (rows and columns that are almost all near-black, nearest a third and two thirds in)
## and any outer border, falling back to even thirds when a gutter can't be found; trims
## a fringe off each cell, centre-crops it to a square, downscales it to 128 px with a
## Lanczos filter and writes `<out>/<slug>.png` (RGB). The default out dir is
## ../assets/icons/items (shared: the 2D client embeds it, godot/build.sh copies it into
## the Godot project).
##
## `--contact` lays every icon in a directory out on one sheet in name order, 10 to a
## row (or `columns`) at 96 px, to check the set by eye.

const CELL := 128
## A pixel is gutter-dark when no channel exceeds this.
const DARK := 30
## A row or column is gutter when at least this share of it is dark.
const GUTTER_SHARE := 0.88
const FRINGE := 4

func _init() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() >= 3 and args[0] == "--contact":
		quit(_contact(args[1], args[2], int(args[3]) if args.size() > 3 else 10))
		return
	if args.size() < 2:
		push_error("usage: godot --headless --path godot -s tools/slice_items.gd -- <sheet.png> <slug,...x9> [out dir]")
		quit(2)
		return
	var src: String = args[0]
	var slugs := args[1].split(",")
	var out: String = args[2] if args.size() > 2 else ProjectSettings.globalize_path("res://").path_join("../assets/icons/items").simplify_path()
	if slugs.size() != 9:
		print("SLICE %s: %d names, want 9" % [src.get_file(), slugs.size()])
		quit(2)
		return
	DirAccess.make_dir_recursive_absolute(out)
	var img := Image.load_from_file(src)
	if img == null or img.is_empty():
		print("SLICE %s: unreadable" % src.get_file())
		quit(1)
		return
	# the model letterboxes a wide image with transparent margins: lay the sheet on
	# black first, so margins read as gutter
	img.convert(Image.FORMAT_RGBA8)
	var flat := Image.create_empty(img.get_width(), img.get_height(), false, Image.FORMAT_RGBA8)
	flat.fill(Color.BLACK)
	flat.blend_rect(img, Rect2i(Vector2i.ZERO, img.get_size()), Vector2i.ZERO)
	img = flat
	img.convert(Image.FORMAT_RGB8)
	var cells := _cells(img)
	var made := 0
	for n in 9:
		var slug := slugs[n].strip_edges()
		if slug == "-" or slug.is_empty():
			continue
		var cell := img.get_region(cells[n])
		cell.resize(CELL, CELL, Image.INTERPOLATE_LANCZOS)
		var err := cell.save_png(out.path_join(slug + ".png"))
		if err != OK:
			print("SLICE %s: could not write %s (%d)" % [src.get_file(), slug, err])
			quit(1)
			return
		made += 1
	print("SLICE %s: %d icons, cells %s" % [src.get_file(), made, ", ".join(cells.map(func(c: Rect2i) -> String: return "%d,%d %d" % [c.position.x, c.position.y, c.size.x]))])
	quit(0)

## The nine cells of a sheet as square source rects, left to right, top to bottom.
func _cells(img: Image) -> Array:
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
	var xs := _bounds(cols)
	var ys := _bounds(rows)
	var out: Array = []
	for n in 9:
		var x0: int = xs[n % 3].x + FRINGE
		var x1: int = xs[n % 3].y - FRINGE
		var y0: int = ys[n / 3].x + FRINGE
		var y1: int = ys[n / 3].y - FRINGE
		var side := mini(x1 - x0, y1 - y0)
		out.append(Rect2i(x0 + (x1 - x0 - side) / 2, y0 + (y1 - y0 - side) / 2, side, side))
	return out

## The three cells' spans along a profile, as (first, end) pairs: inside the outer
## border runs (a wide image letterboxes its grid), split at the two inner gutters
## nearest a third and two thirds of the way across (even thirds where one isn't found).
static func _bounds(p: PackedFloat32Array) -> Array:
	var n := p.size()
	var lo := _edge_run(p, false)
	var hi := n - _edge_run(p, true)
	var span := hi - lo
	var a := _run_near(p, lo + span / 3, span / 8)
	var b := _run_near(p, lo + 2 * span / 3, span / 8)
	if a.x < 0:
		a = Vector2i(lo + span / 3 - 2, lo + span / 3 + 2)
	if b.x < 0:
		b = Vector2i(lo + 2 * span / 3 - 2, lo + 2 * span / 3 + 2)
	return [Vector2i(lo, a.x), Vector2i(a.y + 1, b.x), Vector2i(b.y + 1, hi)]

## The gutter run nearest line `at`, within `reach` either side, as (first, last)
## index; (-1, -1) when there is none.
static func _run_near(p: PackedFloat32Array, at: int, reach: int) -> Vector2i:
	var n := p.size()
	var best := Vector2i(-1, -1)
	var best_d := n
	var k := maxi(at - reach, 0)
	var stop := mini(at + reach, n)
	while k < stop:
		if p[k] >= GUTTER_SHARE:
			var a := k
			while k < n and p[k] >= GUTTER_SHARE:
				k += 1
			var d := absi((a + k - 1) / 2 - at)
			if d < best_d:
				best_d = d
				best = Vector2i(a, k - 1)
		k += 1
	return best

## How many lines from one end of a profile are gutter (an outer border or the
## letterbox round the grid), at most a quarter of it.
static func _edge_run(p: PackedFloat32Array, from_end: bool) -> int:
	var n := p.size()
	var k := 0
	while k < int(n * 0.25) and p[n - 1 - k if from_end else k] >= GUTTER_SHARE:
		k += 1
	return k

## Every PNG in `dir` on one sheet, `cols` to a row at 96 px, in name order.
func _contact(dir: String, out: String, cols: int) -> int:
	var names := PackedStringArray()
	for f in DirAccess.get_files_at(dir):
		if f.get_extension().to_lower() == "png" and not f.begins_with("."):
			names.append(f)
	names.sort()
	if names.is_empty():
		print("CONTACT %s: no icons" % dir)
		return 1
	const S := 96
	const PAD := 6
	cols = maxi(cols, 1)
	var rows := (names.size() + cols - 1) / cols
	var sheet := Image.create_empty(cols * (S + PAD) + PAD, rows * (S + PAD) + PAD, false, Image.FORMAT_RGB8)
	sheet.fill(Color(0.1, 0.1, 0.12))
	for n in names.size():
		var img := Image.load_from_file(dir.path_join(names[n]))
		if img == null or img.is_empty():
			continue
		img.convert(Image.FORMAT_RGB8)
		img.resize(S, S, Image.INTERPOLATE_LANCZOS)
		sheet.blit_rect(img, Rect2i(0, 0, S, S), Vector2i(PAD + (n % cols) * (S + PAD), PAD + (n / cols) * (S + PAD)))
	var err := sheet.save_png(out)
	print("CONTACT %s: %d icons -> %s (%s)" % [dir, names.size(), out, ", ".join(names)])
	return 0 if err == OK else 1
