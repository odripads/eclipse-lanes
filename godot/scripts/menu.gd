class_name Menu
extends Node3D
## Title and hero select over the live battlefield: a slow aerial drift across the
## vale, the selected hero idling full-body in a lit 3D portrait, all ten heroes
## on cards (art rendered from each hero's own 3D model at start-up), practice toggle,
## enemy bot difficulty (B cycles it), Enter to start.

signal play(hero: int, practice: bool)
## All ten card renders are done (or skipped when headless).
signal cards_ready

var world: World
var audio: Sfx
var cam: Camera3D
var layer: CanvasLayer
var root: Control
var portrait: Portrait
var hero := 0
var practice := true
## How sharply the enemy bots play: 0 easy, 1 normal, 2 hard (SimBridge.set_difficulty).
var difficulty := 1
var cards_done := false
var _t := 0.0
var _rects := {}
var _hover := ""
var _cards: Array[Texture2D] = []

func setup(w: World, a: Sfx) -> void:
	world = w
	audio = a
	cam = Camera3D.new()
	cam.fov = 42.0
	add_child(cam)
	cam.current = true
	layer = CanvasLayer.new()
	layer.layer = 10
	add_child(layer)
	root = Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root.draw.connect(_draw_ui)
	layer.add_child(root)
	portrait = Portrait.new()
	add_child(portrait)
	portrait.setup(Vector2i(560, 760), true)
	_cards.resize(10)
	_render_cards()
	_select(0)
	if audio:
		audio.set_scene("menu")

## Card art: a head-and-shoulders render of each hero's model (forge or placeholder),
## so all ten cards match. Cards show a monogram until their render is ready.
func _render_cards() -> void:
	if DisplayServer.get_name() == "headless":
		cards_done = true
		return
	var p := Portrait.new()
	add_child(p)
	p.setup(Vector2i(280, 252), false)
	for i in 10:
		p.show_unit(Models.name_for(Defs.K_HERO, i, 0), 0)
		for k in 3:
			await RenderingServer.frame_post_draw
		var img := p.get_texture().get_image()
		if img:
			_cards[i] = ImageTexture.create_from_image(img)
	p.queue_free()
	cards_done = true
	cards_ready.emit()

func activate(on: bool) -> void:
	visible = on
	layer.visible = on
	set_process(on)
	set_process_input(on)
	portrait.render_target_update_mode = SubViewport.UPDATE_ALWAYS if on else SubViewport.UPDATE_DISABLED
	if on:
		cam.current = true
		Cursors.use("point")
		if audio:
			audio.set_scene("menu")

func _select(h: int) -> void:
	hero = h
	portrait.show_unit(Models.name_for(Defs.K_HERO, h, 0), 0)

func _process(dt: float) -> void:
	_t += dt
	# slow drift from the Dawn plateau over the river towards the middle of the map
	var k := fmod(_t * 0.012, 1.0)
	var path := [Vector2(1100, 3500), Vector2(1900, 2900), Vector2(2500, 2350), Vector2(3000, 1850), Vector2(1600, 1700), Vector2(1100, 3500)]
	var seg := k * (path.size() - 1)
	var i := int(seg)
	var f := seg - i
	var p: Vector2 = path[i].lerp(path[i + 1], smoothstep(0.0, 1.0, f))
	var focus := world.at(p.x, p.y)
	cam.global_position = focus + Vector3(-9, 22, 26)
	cam.look_at(focus + Vector3(0, 2, 0), Vector3.UP)
	root.queue_redraw()

func _input(e: InputEvent) -> void:
	if not visible:
		return
	if e is InputEventKey and e.pressed and not e.echo:
		var key := (e as InputEventKey).physical_keycode
		if key >= KEY_1 and key <= KEY_9:
			_pick(key - KEY_1)
		elif key == KEY_0:
			_pick(9)
		elif key == KEY_LEFT:
			_pick(posmod(hero - 1, 10))
		elif key == KEY_RIGHT:
			_pick(posmod(hero + 1, 10))
		elif key == KEY_P:
			practice = not practice
		elif key == KEY_B:
			difficulty = (difficulty + 1) % 3
		elif key == KEY_ENTER or key == KEY_KP_ENTER or key == KEY_SPACE:
			_start()
	elif e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_LEFT:
		var m := root.get_local_mouse_position()
		for k in _rects:
			if (_rects[k] as Rect2).has_point(m):
				if k.begins_with("card"):
					_pick(int(k.substr(4)))
				elif k == "practice":
					practice = not practice
					if audio:
						audio.ui("ui_click")
				elif k == "bots":
					difficulty = (difficulty + 1) % 3
					if audio:
						audio.ui("ui_click")
				elif k == "start":
					_start()
				break

func _pick(h: int) -> void:
	if h < 0 or h > 9:
		return
	_select(h)
	if audio:
		audio.ui("ui_click")

func _playable() -> bool:
	return hero < SimBridge.playable_heroes()

func _start() -> void:
	if not _playable():
		if audio:
			audio.ui("error")
		return
	if audio:
		audio.ui("ui_click")
	play.emit(hero, practice)

func _draw_ui() -> void:
	var vp := root.get_viewport_rect().size
	_rects.clear()
	var m := root.get_local_mouse_position()
	# readable vignette over the moving battlefield
	root.draw_rect(Rect2(Vector2.ZERO, vp), Color(0.02, 0.04, 0.06, 0.38))
	var top := Color(0.02, 0.03, 0.05, 0.85)
	var clear := Color(0.02, 0.03, 0.05, 0.0)
	root.draw_polygon(PackedVector2Array([Vector2(0, 0), Vector2(vp.x, 0), Vector2(vp.x, 320), Vector2(0, 320)]), PackedColorArray([top, top, clear, clear]))
	root.draw_polygon(PackedVector2Array([Vector2(0, vp.y - 420), Vector2(vp.x, vp.y - 420), Vector2(vp.x, vp.y), Vector2(0, vp.y)]), PackedColorArray([clear, clear, top, top]))
	var cx := vp.x * 0.5
	Ui.mid(root, "ECLIPSE", cx, 128, 104, Defs.LIGHT, Ui.display(), 6)
	Ui.mid(root, "T H E    S U N D E R E D    V A L E", cx, 176, 20, Defs.GOLD, Ui.bold(), 3)
	Ui.mid(root, "Choose your hero", cx, 224, 24, Defs.LIGHT, null, 3)
	# selected hero: full-body portrait on the left, kit on the right
	var pr := Rect2(cx - 660, 250, 420, 570)
	var glow := Defs.ACCENT[hero]
	root.draw_circle(pr.get_center() + Vector2(0, 160), 170, Color(glow, 0.12))
	root.draw_texture_rect(portrait.get_texture(), pr, false)
	var info := Rect2(cx - 200, 262, 860, 470)
	Ui.frame(root, info, Color(Defs.INK, 0.9))
	Ui.text(root, Defs.HEROES[hero], info.position + Vector2(36, 66), 54, Defs.GOLD, Ui.display(), HORIZONTAL_ALIGNMENT_LEFT, -1, 4)
	Ui.text(root, Defs.TITLES[hero], info.position + Vector2(38, 104), 22, Defs.LIGHT)
	Ui.right(root, Defs.ROLES[hero].to_upper(), info.end.x - 36, info.position.y + 60, 16, glow, Ui.bold())
	root.draw_line(info.position + Vector2(36, 126), Vector2(info.end.x - 36, info.position.y + 126), Color(Defs.GOLD, 0.35), 1.0)
	if _playable():
		var spells: Array = SimBridge.spells(hero)
		for i in 4:
			var y := info.position.y + 150 + i * 72
			var ic := Rect2(info.position.x + 36, y, 56, 56)
			Ui.spell_icon(root, ic, hero, i, true)
			root.draw_rect(ic, Defs.GOLD_DEEP, false, 1.5)
			Ui.text(root, ["Q", "W", "E", "R"][i], ic.position + Vector2(4, 16), 13, Defs.LIGHT, Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 3)
			Ui.text(root, String(spells[i][0]), Vector2(ic.end.x + 18, y + 22), 22, Defs.LIGHT, Ui.bold())
			Ui.text(root, String(spells[i][1]), Vector2(ic.end.x + 18, y + 48), 17, Defs.SOFT)
			Ui.right(root, "%d mana  •  %.0fs" % [float(spells[i][2]), float(spells[i][3])], info.end.x - 36, y + 22, 15, Color8(140, 190, 255))
	else:
		Ui.text(root, "Previewed hero", info.position + Vector2(36, 180), 26, Defs.LIGHT, Ui.display())
		Ui.text(root, "This hero's kit is still being forged in the simulation.", info.position + Vector2(36, 222), 19, Defs.SOFT)
		Ui.text(root, "Pick another hero to play today.", info.position + Vector2(36, 252), 19, Defs.SOFT)
	# start + practice
	var sr := Rect2(info.end.x - 380, info.end.y + 24, 380, 70)
	_rects["start"] = sr
	var ok := _playable()
	var hot := sr.has_point(m) and ok
	Ui.panel(root, sr, (Defs.GOLD_DEEP.darkened(0.1) if hot else Defs.GOLD_DEEP.darkened(0.35)) if ok else Defs.SLATE, Defs.GOLD if ok else Color(Defs.SOFT, 0.4), 6, 2)
	Ui.mid(root, "Enter the Vale" if ok else "Not yet playable", sr.get_center().x, sr.get_center().y + 10, 28, Color.WHITE if ok else Defs.SOFT, Ui.display())
	var pq := Rect2(info.position.x, info.end.y + 24, 300, 70)
	_rects["practice"] = pq
	Ui.panel(root, pq, Defs.SLATE_HI if pq.has_point(m) else Defs.INK, Color(Defs.GOLD, 0.6), 6, 2)
	var box := Rect2(pq.position + Vector2(22, 23), Vector2(24, 24))
	root.draw_rect(box, Defs.GOLD, false, 2.0)
	if practice:
		root.draw_rect(box.grow(-5), Defs.GOLD)
	Ui.text(root, "Practice pace", pq.position + Vector2(62, 34), 20, Defs.LIGHT, Ui.bold())
	Ui.text(root, "Slower, gentler bots  •  P", pq.position + Vector2(62, 56), 14, Defs.SOFT)
	# enemy bot difficulty, between practice and start
	var bq := Rect2(pq.end.x + 12, pq.position.y, sr.position.x - pq.end.x - 24, 70)
	_rects["bots"] = bq
	Ui.panel(root, bq, Defs.SLATE_HI if bq.has_point(m) else Defs.INK, Color(Defs.GOLD, 0.6), 6, 2)
	Ui.mid(root, String(SimBridge.difficulty_names()[difficulty]), bq.get_center().x, bq.position.y + 34, 20, Defs.LIGHT, Ui.bold())
	Ui.mid(root, "Enemy bots  •  B", bq.get_center().x, bq.position.y + 56, 14, Defs.SOFT)
	# hero cards
	var cw := 150.0
	var gap := 12.0
	var total := cw * 10 + gap * 9
	var x0 := cx - total * 0.5
	var y0 := vp.y - 230
	for i in 10:
		var r := Rect2(x0 + i * (cw + gap), y0, cw, 190)
		_rects["card%d" % i] = r
		var sel := i == hero
		var playable := i < SimBridge.playable_heroes()
		var over := r.has_point(m)
		var lift := -10.0 if sel else (-4.0 if over else 0.0)
		r.position.y += lift
		var acc := Defs.ACCENT[i]
		var bg_top := acc.darkened(0.55 if playable else 0.75)
		var bg_bot := Color(0.03, 0.05, 0.07)
		root.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]), PackedColorArray([bg_top, bg_top, bg_bot, bg_bot]))
		var art := Rect2(r.position + Vector2(10, 10), Vector2(cw - 20, 118))
		if _cards[i]:
			root.draw_texture_rect(_cards[i], art, false, Color(1, 1, 1, 1.0 if playable else 0.4))
		else:
			# heraldic monogram for heroes without card art yet
			root.draw_circle(art.get_center(), 46, Color(acc, 0.22))
			root.draw_arc(art.get_center(), 46, 0, TAU, 48, Color(acc, 0.8), 2.0, true)
			Ui.mid(root, Defs.HEROES[i].substr(0, 1), art.get_center().x, art.get_center().y + 22, 60, Color(acc.lightened(0.3), 0.85), Ui.display())
		Ui.fit(root, Defs.HEROES[i], r.get_center().x, r.position.y + 156, 22, Defs.LIGHT if playable else Defs.SOFT, cw - 12, Ui.display())
		Ui.fit(root, Defs.ROLES[i], r.get_center().x, r.position.y + 178, 13, Color(acc, 0.9) if playable else Color(Defs.SOFT, 0.6), cw - 12)
		root.draw_rect(r, Defs.GOLD if sel else (Color(Defs.GOLD, 0.6) if over else Color(Defs.GOLD_DEEP, 0.5)), false, 3.0 if sel else 1.5)
		if not playable:
			var tag := Rect2(r.position + Vector2(cw - 62, 8), Vector2(54, 20))
			root.draw_rect(tag, Color(0, 0, 0, 0.7))
			Ui.mid(root, "SOON", tag.get_center().x, tag.end.y - 5, 12, Defs.SOFT, Ui.bold())
		Ui.text(root, str((i + 1) % 10), r.position + Vector2(8, 22), 14, Color(Defs.LIGHT, 0.7), Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 3)
	Ui.mid(root, "1 – 0 or arrows to choose    •    Enter to start    •    M mute    •    F fullscreen", cx, vp.y - 14, 15, Color(Defs.SOFT, 0.8))
