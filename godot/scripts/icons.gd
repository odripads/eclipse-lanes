class_name Icons
## Every icon texture the HUD and menus draw, made once before play, so an icon on
## screen is one textured quad and no texture is created mid-match:
##   - painted ability sheets, icons/spells/<hero>.png: 256 px, four 128 px cells, Q
##     top-left, W top-right, E bottom-left, R bottom-right (tools/slice_icons.gd), plus a
##     greyed copy for unlearned and out-of-mana abilities. A hero without a sheet keeps
##     its procedural glyphs (Ui.glyph), so new heroes need no code here.
##   - painted item icons, icons/items/<item name>.png (optional; see slug()), or
##     set_item_texture() at run time: either replaces the procedural illustration.
##   - the baked HUD chrome, icons/ui/*.png (tools/bake_ui.gd): frames, sweep mask, glows.
##   - an atlas of the procedural icons (items, Tharvok's relics, glyphs, status effects,
##     the minimap's camp and pit emblems) rendered once in a SubViewport while a match
##     loads (start_bake, finish_bake), with a soft drop shadow and top-left light.
##     Headless runs, which render nothing, draw them directly.
## godot/build.sh copies ../assets/icons to res://assets/game/icons with a .gdignore, so
## Godot doesn't import the PNGs: they load as images, with mipmaps for small sizes.

const DIR := "res://assets/game/icons/"
const CELL := 128
## Ability frames (bake_ui.gd): the icon fills the middle 192 px of bevel*.png and 184 px
## of ornate_gold.png (256 px textures), so a frame round icon rect r covers r grown by
## these fractions of its width.
const BEVEL_PAD := 32.0 / 192.0
const ORNATE_PAD := 36.0 / 184.0
## glow.png and ring.png: the button fills the middle 80 px of 128.
const GLOW_PAD := 24.0 / 80.0
## sweep.png: 256 frames of 64 px, 16 to a row; frame k = k / 255 of the cooldown left.
const SWEEP_FRAMES := 256
const SWEEP_CELL := 64.0
## The procedural icon atlas: 96 px cells, 10 to a row.
const ATLAS_CELL := 96
const ATLAS_COLS := 10

## Item tiers, by an item's place in its upgrade tree (SimBridge.shop_tree, the sim's
## items::tier): basic parts grey, upgrades (which build on into something) green,
## finals gold, consumables orchid; and Tharvok's relics, which no shop sells, in the
## Undertide's river teal. Every item icon is rimmed in its tier's colour.
enum Tier { BASIC, UPGRADE, FINAL, CONSUMABLE, RELIC }
const TIER_COLS: Array[Color] = [Color8(160, 170, 182), Color8(104, 206, 130), Color8(240, 196, 110),
	Color8(214, 150, 232), Color8(92, 214, 222)]
const TIER_NAMES: Array[String] = ["Basic", "Upgrade", "Final", "Consumable", "Relic"]
## An item with an active: its hotkey box in the inventory and its tag in the shop.
const ACTIVE_C := Color8(104, 180, 255)
## Tharvok's relics in the sim's DROP_NAMES order (Defs.DROP_EMBER, Defs.DROP_PEARL).
const RELICS: Array[String] = ["ember", "pearl"]
## The minimap's jungle emblems: one per camp kind (small, medium, large, elder), then
## Tharvok's for his pit.
const CAMP_EMBLEMS := 4
const BOSS_EMBLEM := 4

## Status effects as icons: [key in Hud.effects() (hero_state()["status"] and the
## relics), label, buff, colour, glyph, painted source "hero:slot", "relic:name",
## "item:<icon name>" or ""]. A status one ability alone applies shows that ability's
## painting, a relic's the relic, an item active's the item; buffs get a green-gold
## border, debuffs a red one.
const STATUS := [
	["stun", "Stunned", false, Defs.STUN_C, "stun", ""],
	["silence", "Silenced", false, Defs.SILENCE_C, "silence", ""],
	["root", "Rooted", false, Defs.ROOT_C, "vine", ""],
	["slow", "Slowed", false, Defs.SLOW_C, "slow", ""],
	["dot", "Poisoned", false, Defs.POISON_C, "drop", ""],
	["mark", "Deathmarked", false, Defs.BLOOD_C, "chain", "sable:3"],
	["shield", "Shielded", true, Color8(140, 200, 255), "shield", ""],
	["haste", "Hasted", true, Defs.GOLD, "haste", ""],
	["armor_t", "Craggy Exterior", true, Defs.STONE_C, "plate", "grothak:1"],
	["invis", "Hidden", true, Defs.SILENCE_C, "eye", ""],
	["venom", "Venom Edge", true, Defs.POISON_C, "drop", "sable:2"],
	["frenzy", "Battle Fervor", true, Defs.BLOOD_C, "flame", "grimjaw:1"],
	["rage", "God's Strength", true, Defs.BLOOD_C, "fist", "mordren:3"],
	["spin", "Counter Helix", true, Defs.LIGHT, "whirl", "grimjaw:0"],
	["frail", "Refracted", false, Defs.GLASS_C, "prism", "yselle:2"],
	["cleave", "Cleave", true, Color8(255, 158, 77), "crescent", ""],
	["edge", "Whetted Edge", true, Color8(255, 196, 120), "crescent", "haldor:2"],
	["ember", "Tide Ember", true, Defs.TIDE_C, "flame", "relic:ember"],
	["pearl_t", "Deep Pearl", true, Defs.PEARL_C, "drop", "relic:pearl"],
	["bloodmoon", "Blood Moon: draining 20 HP/s", true, Defs.BLOOD_C, "flame", "item:bloodmoon_fang"],
	["block_t", "Stoneshell", true, Defs.STONE_C, "shield", "item:cairnstone_mantle"],
	["mirror", "Twinlight Mirror", true, Defs.SOUL_C, "prism", "item:twinlight_mirror"],
	["hex", "Hexed", false, Color8(150, 222, 110), "eye", "morwen:1"],
	["taunt", "Taunted", false, Defs.BLOOD_C, "fist", ""],
	["grave", "Hallowed Grave", true, Color8(250, 226, 120), "skull", "wenna:2"],
	["ravage", "Frenzy", true, Defs.BLOOD_C, "fist", "item:ravenous_sickle"],
	["briar", "Briar Ward", true, Color8(120, 176, 86), "vine", "item:briarhide_cuirass"],
	["banner", "Highcrest Aura", true, Defs.GOLD, "shield", "item:highcrest_banner"],
	["aura_vlad", "Oathblood Aura", true, Color8(226, 94, 94), "flame", "item:oathblood_offering"],
	["aura_cuirass", "Sovereign Aura", true, Defs.GOLD, "shield", "item:sovereign_cuirass"],
	["aura_cuirass_debuff", "Sovereign Shatter", false, Color8(230, 140, 82), "shield", "item:sovereign_cuirass"],
	["aura_cloak", "Emberveil Aura", true, Color8(120, 210, 230), "shield", "item:emberveil_cloak"],
]
const BUFF_EDGE := Color8(196, 214, 110)
const DEBUFF_EDGE := Color8(226, 64, 58)

static var _loaded := false
static var _spells := {}      # hero asset key (Defs.HERO_SLUGS) -> [texture, grey texture]
static var _items := {}       # shop index -> [texture, grey texture]
static var _ui := {}          # chrome name -> texture
static var _tiers := PackedInt32Array()
static var _slugs := {}       # item icon name -> shop index
static var _atlas: Texture2D
static var _atlas_grey: Texture2D
static var _cells := {}       # "item:k", "relic:name", "camp:k", "glyph:h:s", "status:key" -> atlas cell
static var _bake_vp: SubViewport
static var _bake_keys: Array = []

# ------------------------------------------------------------------ loading

## Load every painted sheet, item icon and chrome texture (once; main and Battle._load
## call it before anything draws, so it never runs mid-match).
static func load_all() -> void:
	if _loaded:
		return
	_loaded = true
	# sheets are filed by asset key (Defs.HERO_SLUGS), never by display name
	for n in Defs.HERO_SLUGS:
		var img := _image(DIR + "spells/%s.png" % n)
		if img and img.get_width() >= CELL * 2 and img.get_height() >= CELL * 2:
			_spells[n] = _pair(img)
	var shop := SimBridge.shop()
	for k in shop.size():
		var img := _image(DIR + "items/%s.png" % slug(String(shop[k][0])))
		if img:
			_items[k] = _pair(img)
	for n in ["bevel_gold", "ornate_gold", "bevel", "glow", "ring", "sheen", "slot_empty", "sweep"]:
		var img := _image(DIR + "ui/%s.png" % n)
		if img:
			_ui[n] = _texture(img)

## An item name as its icon's file name: "Ember Blade" -> "ember_blade".
static func slug(item_name: String) -> String:
	var out := ""
	for ch in item_name.to_lower().replace(" ", "_"):
		if (ch >= "a" and ch <= "z") or (ch >= "0" and ch <= "9") or ch == "_":
			out += ch
	return out

static func _image(path: String) -> Image:
	if not FileAccess.file_exists(path):
		return null
	var img := Image.load_from_file(path)
	if img == null or img.is_empty():
		return null
	return img

static func _texture(img: Image) -> ImageTexture:
	if not img.has_mipmaps():
		img.generate_mipmaps()
	return ImageTexture.create_from_image(img)

## A texture and its greyed copy (unlearned, out of mana).
static func _pair(img: Image) -> Array:
	img.convert(Image.FORMAT_RGBA8)
	var grey := img.duplicate() as Image
	grey.adjust_bcs(0.86, 0.92, 0.12)
	return [_texture(img), _texture(grey)]

static func painted_heroes() -> PackedStringArray:
	load_all()
	return PackedStringArray(_spells.keys())

## The painted sheet of hero `hero` (index into Defs.HEROES), or null.
static func spell_sheet(hero: int, grey := false) -> Texture2D:
	load_all()
	if hero < 0 or hero >= Defs.HEROES.size():
		return null
	var p: Array = _spells.get(Defs.HERO_SLUGS[hero], [])
	return null if p.is_empty() else p[1 if grey else 0]

## Where ability `slot` sits in a painted sheet (inset a texel so mipmaps don't pull in
## the neighbouring painting).
static func spell_region(slot: int) -> Rect2:
	slot = clampi(slot, 0, 3)
	return Rect2((slot % 2) * CELL + 1, (slot / 2) * CELL + 1, CELL - 2, CELL - 2)

## A painted icon for item `k` (shop index): from icons/items/ or set_item_texture().
static func item_texture(k: int, grey := false) -> Texture2D:
	load_all()
	var p: Array = _items.get(k, [])
	return null if p.is_empty() else p[1 if grey else 0]

## Give item `k` a painted icon (a texture made before play; null clears it).
static func set_item_texture(k: int, tex: Texture2D) -> void:
	load_all()
	if tex == null:
		_items.erase(k)
	else:
		_items[k] = [tex, tex]

static func ui(name: String) -> Texture2D:
	load_all()
	return _ui.get(name) as Texture2D

## Item `k`'s tier (Tier), from its place in the upgrade tree (SimBridge.shop_tree).
static func item_tier(k: int) -> int:
	if _tiers.is_empty():
		var tree := SimBridge.shop_tree()
		_tiers.resize(tree.size())
		for i in tree.size():
			_tiers[i] = clampi(int(tree[i][1]), Tier.BASIC, Tier.CONSUMABLE)
	return _tiers[k] if k >= 0 and k < _tiers.size() else Tier.BASIC

## The shop index of the item whose icon is named `slug` (see slug()), -1 for none.
static func item_by_slug(name: String) -> int:
	if _slugs.is_empty():
		var shop := SimBridge.shop()
		for k in shop.size():
			_slugs[slug(String(shop[k][0]))] = k
	return int(_slugs.get(name, -1))

static func tier_colour(k: int) -> Color:
	return TIER_COLS[item_tier(k)]

static func status_row(key: String) -> Array:
	for s in STATUS:
		if s[0] == key:
			return s
	return []

# ------------------------------------------------------------------ drawing

## Ability `slot` of `hero` in r: its painting, else its baked glyph, else drawn glyph.
static func draw_spell(ci: CanvasItem, r: Rect2, hero: int, slot: int, grey := false, mod := Color.WHITE) -> void:
	var tex := spell_sheet(hero, grey)
	if tex:
		ci.draw_texture_rect_region(tex, r, spell_region(slot), mod)
		return
	if _draw_cell(ci, r, "glyph:%d:%d" % [hero, slot], grey, mod):
		return
	Ui.spell_back(ci, r, hero, slot, not grey)
	Ui.spell_art(ci, r, hero, slot, not grey)

## Item `k` in r: its painted icon, else its baked illustration, else drawn.
static func draw_item(ci: CanvasItem, r: Rect2, k: int, grey := false, mod := Color.WHITE) -> void:
	var tex := item_texture(k, grey)
	if tex:
		ci.draw_texture_rect(tex, r, false, mod)
		return
	if _draw_cell(ci, r, "item:%d" % k, grey, mod):
		return
	Ui.item_back(ci, r, k)
	Ui.item_art(ci, r, k)
	Ui.item_trim(ci, r, k)
	if grey:
		ci.draw_rect(r, Color(0.05, 0.07, 0.1, 0.5))

## Status effect `key` (STATUS) in r: the painting of the ability behind it when one
## ability alone applies it, else its glyph.
static func draw_status(ci: CanvasItem, r: Rect2, key: String) -> void:
	var s := status_row(key)
	if s.is_empty():
		return
	var src: String = s[5]
	if src.begins_with("relic:"):
		draw_relic(ci, r, src.get_slice(":", 1))
		return
	if src.begins_with("item:"):
		var k := item_by_slug(src.get_slice(":", 1))
		if k >= 0:
			draw_item(ci, r, k)
			return
	if src != "":
		var hero := Defs.HEROES.find(src.get_slice(":", 0).capitalize())
		var tex := spell_sheet(hero)
		if tex:
			ci.draw_texture_rect_region(tex, r, spell_region(int(src.get_slice(":", 1))))
			return
	if _draw_cell(ci, r, "status:" + key, false, Color.WHITE):
		return
	Ui.status_back(ci, r, s[2])
	Ui.status_art(ci, r, s[4], s[3])

## Tharvok's relic `name` (RELICS) in r, as an item of the relic tier: its baked
## illustration, else drawn; greyed when `grey` (a Pearl that isn't ready).
static func draw_relic(ci: CanvasItem, r: Rect2, name: String, grey := false, mod := Color.WHITE) -> void:
	if _draw_cell(ci, r, "relic:" + name, grey, mod):
		return
	Ui.relic_back(ci, r, name)
	Ui.relic_art(ci, r, name)
	Ui.relic_trim(ci, r)
	if grey:
		ci.draw_rect(r, Color(0.05, 0.07, 0.1, 0.5))

## A jungle emblem on the minimap: camp kind `kind` (0-3) or BOSS_EMBLEM, a disc of
## radius `rad` at c ringed in `ring`; `dim` greys and fades it (a camp Dawn knows is
## empty, Tharvok down). The baked art fills the disc (a textured fan, like the heroes'
## faces), drawn directly where there is no atlas.
static func draw_emblem(ci: CanvasItem, c: Vector2, rad: float, kind: int, ring: Color, dim := false, alpha := 1.0) -> void:
	var a := alpha * (0.6 if dim else 1.0)
	ci.draw_circle(c + Vector2(0, 1.5), rad + 2.5, Color(0, 0, 0, 0.45 * a))
	ci.draw_circle(c, rad + 2.0, Color(0, 0, 0, 0.92 * a))
	ci.draw_circle(c, rad + 0.6, Color(ring.darkened(0.35) if dim else ring, a))
	var inner := rad - 1.0
	var tex := _atlas_grey if dim else _atlas
	var key := "camp:%d" % kind
	if tex != null and _cells.has(key):
		var k: int = _cells[key]
		var o := Vector2((k % ATLAS_COLS) * ATLAS_CELL, (k / ATLAS_COLS) * ATLAS_CELL) + Vector2.ONE * (ATLAS_CELL * 0.5)
		var half := ATLAS_CELL * 0.5 - 2.0
		_fan.resize(_FAN_N)
		_fan_uv.resize(_FAN_N)
		for i in _FAN_N:
			var d := Vector2.from_angle(TAU * i / _FAN_N)
			_fan[i] = c + d * inner
			_fan_uv[i] = (o + d * half) / tex.get_size()
		ci.draw_polygon(_fan, PackedColorArray([Color(1, 1, 1, a)]), _fan_uv, tex)
		return
	ci.draw_circle(c, inner, Color(Ui.emblem_back(kind), a))
	Ui.emblem_art(ci, c, inner, kind, dim, a)

const _FAN_N := 20
static var _fan := PackedVector2Array()
static var _fan_uv := PackedVector2Array()

static func _draw_cell(ci: CanvasItem, r: Rect2, key: String, grey: bool, mod: Color) -> bool:
	var tex := _atlas_grey if grey else _atlas
	if tex == null or not _cells.has(key):
		return false
	var k: int = _cells[key]
	var src := Rect2((k % ATLAS_COLS) * ATLAS_CELL + 1, (k / ATLAS_COLS) * ATLAS_CELL + 1, ATLAS_CELL - 2, ATLAS_CELL - 2)
	ci.draw_texture_rect_region(tex, r, src, mod)
	return true

## The cooldown sweep over r with `left` of it still to go: the dark part shrinks as the
## clock hand turns clockwise from 12 o'clock (sweep.png; Ui.sweep without it).
## `mirror` turns it the other way, so the dark part grows clockwise from 12 o'clock as
## `left` rises: a buff's elapsed time.
static func draw_sweep(ci: CanvasItem, r: Rect2, left: float, color := Color(0, 0, 0, 0.62), mirror := false) -> void:
	if left <= 0.0:
		return
	var tex := ui("sweep")
	if tex == null:
		Ui.sweep(ci, r, left, color, mirror)
		return
	var k := clampi(roundi(clampf(left, 0.0, 1.0) * (SWEEP_FRAMES - 1)), 1, SWEEP_FRAMES - 1)
	# a negative width flips the quad in place (the renderer keeps the rect's position)
	var dst := Rect2(r.position.x, r.position.y, -r.size.x, r.size.y) if mirror else r
	ci.draw_texture_rect_region(tex, dst, Rect2((k % 16) * SWEEP_CELL, (k / 16) * SWEEP_CELL, SWEEP_CELL, SWEEP_CELL), color)

## The gold ability frame round icon rect r (the ornate one for an ultimate), tinted by
## `mod`; a plain gold border without the texture.
static func draw_frame(ci: CanvasItem, r: Rect2, ornate: bool, mod := Color.WHITE) -> void:
	var tex := ui("ornate_gold" if ornate else "bevel_gold")
	if tex == null:
		ci.draw_rect(r, Color(Defs.GOLD * mod, mod.a), false, 2.0)
		return
	ci.draw_texture_rect(tex, r.grow(r.size.x * (ORNATE_PAD if ornate else BEVEL_PAD)), false, mod)

## The neutral bevelled frame round r, tinted (item tiers).
static func draw_bevel(ci: CanvasItem, r: Rect2, tint: Color) -> void:
	var tex := ui("bevel")
	if tex == null:
		ci.draw_rect(r, tint, false, 2.0)
		return
	ci.draw_texture_rect(tex, r.grow(r.size.x * BEVEL_PAD), false, tint)

## A soft glow filling r and spreading past it (hover, flashes); `grow` scales it up.
static func draw_glow(ci: CanvasItem, r: Rect2, color: Color, grow := 1.0) -> void:
	_draw_soft(ci, "glow", r, color, grow)

## A soft outline on r's edge; `grow` scales it up (the ready pulse).
static func draw_ring(ci: CanvasItem, r: Rect2, color: Color, grow := 1.0) -> void:
	_draw_soft(ci, "ring", r, color, grow)

static func _draw_soft(ci: CanvasItem, name: String, r: Rect2, color: Color, grow: float) -> void:
	var tex := ui(name)
	var c := r.get_center()
	var half := r.size * 0.5 * grow
	if tex == null:
		ci.draw_rect(Rect2(c - half, half * 2.0), color, name == "glow", 2.0)
		return
	var box := Rect2(c - half, half * 2.0)
	ci.draw_texture_rect(tex, box.grow(box.size.x * GLOW_PAD), false, color)

## A diagonal sheen crossing r: `phase` 0..1 slides it from the left edge to the right.
static func draw_sheen(ci: CanvasItem, r: Rect2, phase: float, alpha := 0.5) -> void:
	var tex := ui("sheen")
	if tex == null or phase <= 0.0 or phase >= 1.0:
		return
	ci.draw_texture_rect_region(tex, r, Rect2(128.0 * (1.0 - phase), 0, 64, 64), Color(1, 1, 1, alpha))

## An empty inventory slot: recessed slate with a faint engraved star.
static func draw_empty_slot(ci: CanvasItem, r: Rect2) -> void:
	var tex := ui("slot_empty")
	if tex == null:
		ci.draw_rect(r, Color(0.06, 0.09, 0.12))
		return
	ci.draw_texture_rect(tex, r, false)

# ------------------------------------------------------------------ the procedural atlas

## Start rendering every procedural icon into one atlas (a SubViewport drawn once): item
## illustrations, glyphs of heroes without a painted sheet and status icons, each over
## three soft black copies of itself (its drop shadow) and lit from the top left by a
## gradient clipped to the art. finish_bake() keeps the result; call it a few frames on.
static func start_bake(parent: Node) -> void:
	load_all()
	if DisplayServer.get_name() == "headless" or _atlas != null or _bake_vp != null:
		return
	_bake_keys.clear()
	for k in SimBridge.shop().size():
		# a painted item draws its painting: only the rest need a procedural cell
		if item_texture(k) == null:
			_bake_keys.append(["item", k])
	for n in RELICS:
		_bake_keys.append(["relic", n])
	for k in CAMP_EMBLEMS + 1:
		_bake_keys.append(["camp", k])
	for h in mini(Defs.SPELL_GLYPHS.size(), Defs.HEROES.size()):
		if spell_sheet(h) == null:
			for s in 4:
				_bake_keys.append(["glyph", h, s])
	for s in STATUS:
		_bake_keys.append(["status", s[0]])
	var rows := ceili(_bake_keys.size() / float(ATLAS_COLS))
	var vp := SubViewport.new()
	vp.size = Vector2i(ATLAS_COLS * ATLAS_CELL, rows * ATLAS_CELL)
	vp.disable_3d = true
	vp.transparent_bg = false
	vp.msaa_2d = Viewport.MSAA_4X
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	var back := Control.new()
	back.draw.connect(func() -> void: _bake_layer(back, "back"))
	vp.add_child(back)
	for o in [Vector2(2.0, 3.0), Vector2(3.5, 4.5), Vector2(2.5, 5.5)]:
		var sh := Control.new()
		sh.position = o * ATLAS_CELL / 96.0
		sh.modulate = Color(0, 0, 0, 0.17)
		sh.draw.connect(func() -> void: _bake_layer(sh, "art"))
		vp.add_child(sh)
	var art := Control.new()
	art.clip_children = CanvasItem.CLIP_CHILDREN_AND_DRAW
	art.draw.connect(func() -> void: _bake_layer(art, "art"))
	vp.add_child(art)
	var light := Control.new()
	light.draw.connect(func() -> void: _bake_layer(light, "light"))
	art.add_child(light)
	var trim := Control.new()
	trim.draw.connect(func() -> void: _bake_layer(trim, "trim"))
	vp.add_child(trim)
	parent.add_child(vp)
	_bake_vp = vp

## Keep the atlas start_bake() rendered (and a greyed copy), and free its viewport.
static func finish_bake() -> void:
	if _bake_vp == null:
		return
	var img := _bake_vp.get_texture().get_image()
	_bake_vp.queue_free()
	_bake_vp = null
	if img == null or img.is_empty():
		return
	img.convert(Image.FORMAT_RGBA8)
	var grey := img.duplicate() as Image
	grey.adjust_bcs(0.82, 0.9, 0.1)
	_cells.clear()
	for k in _bake_keys.size():
		var key: Array = _bake_keys[k]
		_cells[":".join(key.map(func(v) -> String: return str(v)))] = k
	_atlas = _texture(img)
	_atlas_grey = _texture(grey)

static func baked() -> bool:
	return _atlas != null

static func _bake_layer(ci: CanvasItem, layer: String) -> void:
	for k in _bake_keys.size():
		var key: Array = _bake_keys[k]
		var r := Rect2((k % ATLAS_COLS) * ATLAS_CELL, (k / ATLAS_COLS) * ATLAS_CELL, ATLAS_CELL, ATLAS_CELL)
		match layer:
			"back":
				match key[0]:
					"item": Ui.item_back(ci, r, key[1])
					"relic": Ui.relic_back(ci, r, key[1])
					"camp": ci.draw_rect(r, Ui.emblem_back(key[1]))
					"glyph": Ui.spell_back(ci, r, key[1], key[2], true)
					"status": Ui.status_back(ci, r, bool(status_row(key[1])[2]))
			"art":
				match key[0]:
					"item": Ui.item_art(ci, r, key[1])
					"relic": Ui.relic_art(ci, r, key[1])
					"camp": Ui.emblem_art(ci, r.get_center(), ATLAS_CELL * 0.5, key[1])
					"glyph": Ui.spell_art(ci, r, key[1], key[2], true)
					"status":
						var s := status_row(key[1])
						Ui.status_art(ci, r, s[4], s[3])
			"light":
				var hi := Color(1, 0.97, 0.88, 0.26)
				var mid := Color(1, 1, 1, 0.0)
				var lo := Color(0, 0, 0, 0.34)
				ci.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]),
					PackedColorArray([hi, mid, lo, mid]))
			"trim":
				if key[0] == "item":
					Ui.item_trim(ci, r, key[1])
				elif key[0] == "relic":
					Ui.relic_trim(ci, r)
