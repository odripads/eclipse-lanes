class_name Menu
extends Node3D
## The front end, drawn over the painted key art (art.gd):
##  - title: the vale at eclipse, full-bleed with a slow Ken Burns drift, a vignette and
##    the buttons (play, play online, settings, graphics, sound, display, record, quit)
##    on its dark left third; Play Online opens the lobby (lobby.gd) over the dimmed vale;
##  - hero select: the chosen hero's splash full-bleed, crossfading when the pick
##    changes, with name, title, role and kit in its open left side, every hero on a
##    card (rendered from each hero's 3D model at start-up, so the in-game look is
##    there too), the practice toggle, the enemy bots' level (B cycles it), Enter to
##    start. The painted hero is the only large figure: a live 3D model layered over
##    the painting looked like a second, smaller copy of the same hero. A hero without
##    a splash (none yet in assets/art) shows its card portrait over the dimmed vale
##    instead.
## The art covers the whole screen, so the 3D world is not rendered while the menu
## shows. The splashes load on worker threads and are freed when a match starts.

signal play(hero: int, practice: bool)
## Play Online: Main opens the online lobby (lobby.gd) over the title's art.
signal online
## Every card render is done (or skipped when headless).
signal cards_ready

enum Screen { TITLE, SELECT, ONLINE }

## One-line pitch per hero (the 2D client's select screen, src/ui.rs PITCH).
const PITCH: Array[String] = ["Kite foes from a distance", "Lead the charge",
	"Control the battlefield", "Stun the line and start the fight", "Vanish, strike, mark for death",
	"Burn the clumped enemy", "Root, heal and guard the grove", "Grow deadlier as the fight drags on",
	"Drain, silence and haunt", "Shell them from across the map", "Drop from the sky onto a lone foe",
	"Whet the glaive and carry the late game", "Wall off the field and cage the fight",
	"Shield, lift and save your allies", "Split the fight with your Spirit Bear",
	"Bind stone familiars and harvest souls"]
const TITLE_KEYS := ["play", "online", "settings", "quality", "sound", "screen", "record", "quit"]
## Seconds a new splash takes to fade in over the last one.
const FADE := 0.35
## Splash crop when the window isn't 16:9: keep the hero (right of centre) and faces.
const SPLASH_FOCUS := Vector2(0.75, 0.3)
const DARK := Color(0.012, 0.02, 0.035)

var world: World
var audio: Sfx
var layer: CanvasLayer
var root: Control
var settings_ui: SettingsUi
var screen := Screen.TITLE
var hero := 0
var practice := true
## How sharply the enemy bots play: 0 easy, 1 normal, 2 hard (SimBridge.set_difficulty).
var difficulty := 1
var cards_done := false
## Every text drawn straight onto the art this frame: [box, colour, size, outline, text]
## (the probe checks each box's contrast against the painting and scrims under it).
var said: Array = []
var _t := 0.0
var _rects := {}
var _hover := ""
var _cards: Array[Texture2D] = []
var _focus := 0
var _art_in := 0.0
var _parallax := Vector2.ZERO
## Hero select backdrop: the splash shown, the one fading in over it and its fade (0..1).
var _shown := ""
var _incoming := ""
var _fade := 1.0
## Heroes with no splash painted (checked once in setup): hero select falls back to their
## card portrait.
var _no_splash := {}

func setup(w: World, a: Sfx) -> void:
	world = w
	audio = a
	layer = CanvasLayer.new()
	layer.layer = 10
	add_child(layer)
	root = Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	root.draw.connect(_draw_ui)
	layer.add_child(root)
	settings_ui = SettingsUi.new()
	add_child(settings_ui)
	settings_ui.setup({"world": world, "audio": audio, "app": get_parent()})
	Art.request(Art.MENU)
	Art.request(Art.LOADING)
	for h in Defs.HEROES.size():
		if not ResourceLoader.exists(Art.path(Art.splash(h))):
			_no_splash[h] = true
	_request_splashes()
	_cards.resize(Defs.HEROES.size())
	_render_cards()
	_select(0)
	_show(Screen.TITLE)
	_set_3d(false)
	if audio:
		audio.preload_music()
		audio.enter_menu()

## Card art: a head-and-shoulders render of each hero's model (forge or placeholder),
## so every card matches. Cards show a monogram until their render is ready.
func _render_cards() -> void:
	if DisplayServer.get_name() == "headless":
		cards_done = true
		return
	var p := Portrait.new()
	add_child(p)
	p.setup(Vector2i(280, 252), false)
	for i in Defs.HEROES.size():
		p.show_unit(Models.name_for(Defs.K_HERO, i, 0), 0)
		for k in 3:
			await RenderingServer.frame_post_draw
		var img := p.get_texture().get_image()
		if img:
			_cards[i] = ImageTexture.create_from_image(img)
	p.queue_free()
	cards_done = true
	cards_ready.emit()

## On (back from a match: hero select) or off (a match starts: the splashes are freed and
## the 3D world renders again, behind the loading screen).
func activate(on: bool) -> void:
	visible = on
	layer.visible = on
	set_process(on)
	set_process_input(on)
	_set_3d(not on)
	if on:
		# the menu scene first: showing the hero select starts its music and line
		if audio:
			audio.enter_menu()
		_request_splashes()
		_select(hero)
		_show(Screen.SELECT)
		Cursors.use("point")
	else:
		if settings_ui and settings_ui.is_open():
			settings_ui.close()
		_shown = ""
		_incoming = ""
		_fade = 1.0
		for h in Defs.HEROES.size():
			Art.release(Art.splash(h))

func _exit_tree() -> void:
	_set_3d(true)

func _set_3d(on: bool) -> void:
	if is_inside_tree():
		get_viewport().disable_3d = not on

func _request_splashes() -> void:
	for h in Defs.HEROES.size():
		if not _no_splash.has(h):
			Art.request(Art.splash(h))

func show_title() -> void:
	_show(Screen.TITLE)

func show_select() -> void:
	_show(Screen.SELECT)

## The vale, dimmed, behind the online lobby (which takes the input).
func show_online() -> void:
	_show(Screen.ONLINE)

func _show(s: Screen) -> void:
	screen = s
	if root:
		root.queue_redraw()
	# the title has its theme; the hero select its own, and the announcer asks for a hero
	if audio:
		audio.menu_screen("select" if s == Screen.SELECT else "title")

func _select(h: int) -> void:
	hero = h

## The splash wanted on screen (the selected hero's; "" for a hero without one).
func _want() -> String:
	return "" if _no_splash.has(hero) else Art.splash(hero)

## True once the selected hero's splash is fully on screen.
func splash_settled() -> bool:
	return _shown == _want() and _incoming == ""

func _process(dt: float) -> void:
	_t += dt
	if Art.peek(Art.MENU) != null:
		_art_in = minf(_art_in + dt / 0.8, 1.0)
	var vp := root.get_viewport_rect().size
	var m := root.get_local_mouse_position()
	var aim := (m / vp - Vector2(0.5, 0.5)).clamp(Vector2(-0.5, -0.5), Vector2(0.5, 0.5)) * -0.3
	_parallax = _parallax.lerp(aim, 1.0 - exp(-1.5 * dt))
	_step_fade(dt)
	root.queue_redraw()
	if settings_ui and settings_ui.is_open():
		return
	# a soft tick when the pointer moves onto a card or a button
	var over := ""
	for key in _rects:
		if (_rects[key] as Rect2).has_point(m):
			over = key
			break
	if over != _hover:
		_hover = over
		if over != "" and audio:
			audio.ui("ui_hover")

## Crossfade: a newly picked splash fades in over the one shown once it has loaded. A
## pick during a fade keeps whichever of the two is more visible underneath.
func _step_fade(dt: float) -> void:
	var want := _want()
	if want == "":
		# no painting: the vale and the card portrait (see _draw_select), never the
		# last hero's splash
		_shown = ""
		_incoming = ""
		_fade = 1.0
		return
	if want != _shown and want != _incoming and Art.peek(want) != null:
		if _incoming != "" and _fade >= 0.5:
			_shown = _incoming
		_incoming = want
		_fade = 0.0 if _shown != "" else 1.0
	if _incoming != "":
		_fade = minf(_fade + dt / FADE, 1.0)
		if _fade >= 1.0:
			_shown = _incoming
			_incoming = ""

# ------------------------------------------------------------------ input

func _input(e: InputEvent) -> void:
	if not visible or (settings_ui and settings_ui.is_open()) or screen == Screen.ONLINE:
		return
	if screen == Screen.TITLE:
		_title_input(e)
	else:
		_select_input(e)

func _title_input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and not e.echo:
		var key := (e as InputEventKey).physical_keycode
		if key == KEY_UP:
			_focus = posmod(_focus - 1, TITLE_KEYS.size())
		elif key == KEY_DOWN or key == KEY_TAB:
			_focus = posmod(_focus + 1, TITLE_KEYS.size())
		elif key == KEY_ENTER or key == KEY_KP_ENTER or key == KEY_SPACE:
			_title_press(TITLE_KEYS[_focus])
		elif (key >= KEY_1 and key <= KEY_9) or key == KEY_0:
			# a hero's number goes straight to hero select with that hero (Shift + 1-6:
			# the heroes past the tenth)
			var h := 9 if key == KEY_0 else key - KEY_1
			if (e as InputEventKey).shift_pressed and key != KEY_0:
				h += 10
			if h < Defs.HEROES.size():
				_select(h)
				_click_sound()
				show_select()
	elif e is InputEventMouseMotion:
		var m := root.get_local_mouse_position()
		for i in TITLE_KEYS.size():
			if (_rects.get(TITLE_KEYS[i], Rect2()) as Rect2).has_point(m):
				_focus = i
	elif e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_LEFT:
		var m := root.get_local_mouse_position()
		for k in TITLE_KEYS:
			if (_rects.get(k, Rect2()) as Rect2).has_point(m):
				_title_press(k)
				break

func _title_press(k: String) -> void:
	match k:
		"play":
			_click_sound()
			show_select()
		"online":
			_click_sound()
			online.emit()
		"settings":
			if settings_ui:
				settings_ui.open(0)
		"quality":
			if world:
				var next_q := "high" if world.quality == "balanced" else "balanced"
				world.set_quality(next_q)
				Settings.set_quality(next_q)
				Settings.save_settings()
			_click_sound()
		"sound":
			if audio:
				audio.toggle_mute()
			_click_sound()
		"screen":
			var p := get_parent()
			if p and p.has_method("toggle_fullscreen"):
				p.toggle_fullscreen()
				Settings.fullscreen = p.is_fullscreen()
				Settings.save_settings()
			else:
				var full := DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN
				DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED if full else DisplayServer.WINDOW_MODE_FULLSCREEN)
				Settings.fullscreen = not full
				Settings.save_settings()
			_click_sound()
		"record":
			Recorder.toggle()
			_click_sound()
		"quit":
			get_tree().quit()

func _select_input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and not e.echo:
		var key := (e as InputEventKey).physical_keycode
		if key >= KEY_1 and key <= KEY_9:
			# Shift + 1-6 picks the heroes past the tenth
			_pick(key - KEY_1 + (10 if (e as InputEventKey).shift_pressed else 0))
		elif key == KEY_0:
			_pick(9)
		elif key == KEY_LEFT:
			_pick(posmod(hero - 1, Defs.HEROES.size()))
		elif key == KEY_RIGHT:
			_pick(posmod(hero + 1, Defs.HEROES.size()))
		elif key == KEY_P:
			practice = not practice
		elif key == KEY_B:
			difficulty = (difficulty + 1) % 3
		elif key == KEY_ENTER or key == KEY_KP_ENTER or key == KEY_SPACE:
			_start()
		elif key == KEY_ESCAPE or key == KEY_BACKSPACE:
			# back to the title (Esc there quits, in main.gd)
			get_viewport().set_input_as_handled()
			_click_sound()
			show_title()
	elif e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_LEFT:
		var m := root.get_local_mouse_position()
		for k in _rects:
			if (_rects[k] as Rect2).has_point(m):
				if k.begins_with("card"):
					_pick(int(k.substr(4)))
				elif k == "practice":
					practice = not practice
					_click_sound()
				elif k == "bots":
					difficulty = (difficulty + 1) % 3
					_click_sound()
				elif k == "start":
					_start()
				elif k == "back":
					_click_sound()
					show_title()
				break

func _click_sound() -> void:
	if audio:
		audio.ui("ui_click")

func _pick(h: int) -> void:
	if h < 0 or h >= Defs.HEROES.size():
		return
	_select(h)
	_click_sound()

func _playable() -> bool:
	return hero < SimBridge.playable_heroes()

func _start() -> void:
	if not _playable():
		if audio:
			audio.ui("error")
		return
	_click_sound()
	play.emit(hero, practice)

# ------------------------------------------------------------------ layout

## The scrims under the title's text: [axis, from, to, colour, alpha at from, alpha at to].
static func title_scrims(vp: Vector2) -> Array:
	return [
		[0, vp.x * 0.16, vp.x * 0.52, DARK, 0.74, 0.0],
		[1, vp.y - 150.0, vp.y, DARK, 0.0, 0.7],
	]

## The scrims under hero select's text: the open left side, the card row, the header.
static func select_scrims(vp: Vector2) -> Array:
	return [
		[0, vp.x * 0.22, vp.x * 0.6, DARK, 0.84, 0.0],
		[1, vp.y - 420.0, vp.y - 150.0, DARK, 0.0, 0.9],
		[1, 0.0, 150.0, DARK, 0.55, 0.0],
	]

## Title buttons, top to bottom (TITLE_KEYS order).
static func title_buttons(vp: Vector2) -> Array[Rect2]:
	var out: Array[Rect2] = []
	var sc := minf(1.0, vp.y / 860.0)
	var y := clampf(vp.y * 0.36, 250.0, 440.0)
	for i in TITLE_KEYS.size():
		var h := (68.0 if i == 0 else 52.0) * sc
		out.append(Rect2(120, y, 440, h))
		y += h + (18.0 if i == 0 else 10.0) * sc
	return out

# ------------------------------------------------------------------ drawing

func _draw_ui() -> void:
	var vp := root.get_viewport_rect().size
	_rects.clear()
	said.clear()
	root.draw_rect(Rect2(Vector2.ZERO, vp), DARK)
	if screen == Screen.TITLE:
		_draw_title(vp)
	elif screen == Screen.ONLINE:
		_draw_online(vp)
	else:
		_draw_select(vp)

func _backdrop(tex: Texture2D, vp: Vector2, focus: Vector2, mod := Color.WHITE) -> void:
	var d := Art.drift(_t)
	Art.cover(root, tex, Rect2(Vector2.ZERO, vp), d[0], focus, mod)

func _draw_title(vp: Vector2) -> void:
	var full := Rect2(Vector2.ZERO, vp)
	var tex := Art.peek(Art.MENU)
	if tex:
		var d := Art.drift(_t)
		_backdrop(tex, vp, (d[1] as Vector2) + _parallax, Color(1, 1, 1, _art_in))
	Art.vignette(root, full, 0.6)
	for s in title_scrims(vp):
		Art.band(root, full, s[0], s[1], s[2], s[3], s[4], s[5])
	var x := 120.0
	var top := title_buttons(vp)[0].position.y
	Art.say(root, said, "ECLIPSE", Vector2(x - 6, top - 128), 124, Defs.LIGHT, Ui.display(), 6)
	Art.say(root, said, "T H E    S U N D E R E D    V A L E", Vector2(x, top - 72), 22, Defs.GOLD, Ui.bold(), 3)
	root.draw_line(Vector2(x, top - 46), Vector2(x + 440, top - 46), Color(Defs.GOLD, 0.45), 1.5)
	var rs := title_buttons(vp)
	for i in TITLE_KEYS.size():
		var k: String = TITLE_KEYS[i]
		var r := rs[i]
		_rects[k] = r
		var hot := i == _focus
		if i == 0:
			Ui.panel(root, r, Defs.GOLD_DEEP.darkened(0.12 if hot else 0.4), Defs.GOLD, 6, 2)
			Ui.mid(root, "Play", r.get_center().x, r.get_center().y + 12, 32, Color.WHITE, Ui.display(), 3)
		else:
			Ui.panel(root, r, Color(Defs.SLATE_HI if hot else Defs.INK, 0.9), Defs.GOLD if hot else Color(Defs.GOLD, 0.45), 6, 2)
			var lab := _title_label(k)
			Ui.text(root, lab[0], Vector2(r.position.x + 28, r.get_center().y + 8), 22, Defs.LIGHT, Ui.bold())
			if lab[1] != "":
				Ui.right(root, lab[1], r.end.x - 28, r.get_center().y + 8, 20, Defs.GOLD, Ui.bold())
		if hot:
			var c := Vector2(r.position.x - 22, r.get_center().y)
			root.draw_colored_polygon(PackedVector2Array([c + Vector2(0, -8), c + Vector2(8, 0), c + Vector2(0, 8), c + Vector2(-8, 0)]), Defs.GOLD)
	Art.say(root, said, "Enter  play     •     Up / Down  choose     •     1 – 0  pick a hero     •     F9  record     •     Esc  quit",
		Vector2(x, vp.y - 44), 18, Defs.SOFT, null, 2)

## Behind the online lobby: the vale, drifting, dimmed so the lobby's panels read.
func _draw_online(vp: Vector2) -> void:
	var full := Rect2(Vector2.ZERO, vp)
	var tex := Art.peek(Art.MENU)
	if tex:
		var d := Art.drift(_t)
		_backdrop(tex, vp, (d[1] as Vector2) + _parallax, Color(0.55, 0.55, 0.6, _art_in))
	Art.vignette(root, full, 0.7)

func _is_fullscreen() -> bool:
	var p := get_parent()
	if p and p.has_method("is_fullscreen"):
		return p.is_fullscreen()
	var m := DisplayServer.window_get_mode()
	return m == DisplayServer.WINDOW_MODE_FULLSCREEN or m == DisplayServer.WINDOW_MODE_EXCLUSIVE_FULLSCREEN

func _title_label(k: String) -> Array:
	match k:
		"settings":
			return ["Settings", "Hotkeys & Options"]
		"quality":
			return ["Graphics", (world.quality if world else "balanced").capitalize()]
		"sound":
			return ["Sound", "Off" if audio and audio.muted else "On"]
		"screen":
			return ["Display", "Fullscreen" if _is_fullscreen() else "Windowed"]
		"record":
			if Recorder.blocked():
				return ["Record Screen", "Blocked (permission)"]
			return ["Record Screen", "● Recording  (F9 stops)" if Recorder.active() else "Off"]
		"quit":
			return ["Quit", ""]
		"online":
			return ["Play Online", "Host or join a friend"]
	return ["Play", ""]

func _draw_select(vp: Vector2) -> void:
	var full := Rect2(Vector2.ZERO, vp)
	var shown: Texture2D = Art.peek(_shown) if _shown != "" else null
	if shown:
		_backdrop(shown, vp, SPLASH_FOCUS)
	else:
		# before the first splash has loaded, or a hero without one: the vale, dimmed
		var menu_tex := Art.peek(Art.MENU)
		if menu_tex:
			_backdrop(menu_tex, vp, Vector2(0.5, 0.5), Color(0.45, 0.45, 0.5))
	if _incoming != "":
		var inc := Art.peek(_incoming)
		if inc:
			_backdrop(inc, vp, SPLASH_FOCUS, Color(1, 1, 1, smoothstep(0.0, 1.0, _fade)))
	if _no_splash.has(hero) and _cards[hero]:
		# no painting yet: the card portrait stands where the painted hero would
		var ts := _cards[hero].get_size()
		var ph := vp.y * 0.45
		var pr := Rect2(vp.x * 0.7 - ph * ts.x / ts.y * 0.5, vp.y * 0.16, ph * ts.x / ts.y, ph)
		root.draw_circle(pr.get_center(), ph * 0.6, Color(Defs.ACCENT[hero], 0.1))
		root.draw_texture_rect(_cards[hero], pr, false)
	Art.vignette(root, full, 0.5)
	for s in select_scrims(vp):
		Art.band(root, full, s[0], s[1], s[2], s[3], s[4], s[5])
	var m := root.get_local_mouse_position()
	var acc := Defs.ACCENT[hero]
	# header: back to the title
	var back := Rect2(56, 34, 150, 50)
	_rects["back"] = back
	Ui.panel(root, back, Color(Defs.SLATE_HI if back.has_point(m) else Defs.INK, 0.88), Color(Defs.GOLD, 0.7), 6, 2)
	Ui.mid(root, "‹   Back", back.get_center().x, back.get_center().y + 7, 19, Defs.LIGHT, Ui.bold())
	Art.say(root, said, "C H O O S E    Y O U R    H E R O", Vector2(236, 67), 19, Defs.GOLD, Ui.bold(), 2)
	# the hero: name, title, role and pitch, then the kit
	var x := 110.0
	var col_end := 830.0
	Art.say(root, said, Defs.HEROES[hero].to_upper(), Vector2(x - 4, 214), 78, Defs.GOLD, Ui.display(), 5)
	Art.say(root, said, Defs.TITLES[hero], Vector2(x, 260), 27, Defs.LIGHT, null, 3)
	var role := Defs.ROLES[hero].to_upper()
	Art.say(root, said, role, Vector2(x, 302), 18, acc.lightened(0.15), Ui.bold(), 2)
	var rw := Ui.width_of(role, 18, Ui.bold())
	Art.say(root, said, "—   " + PITCH[hero], Vector2(x + rw + 18, 302), 19, Defs.LIGHT, null, 2)
	root.draw_line(Vector2(x, 326), Vector2(col_end, 326), Color(Defs.GOLD, 0.4), 1.0)
	if _playable():
		var spells: Array = SimBridge.spells(hero)
		for i in 4:
			var y := 350.0 + i * 94.0
			var ic := Rect2(x, y, 60, 60)
			# the painted icon in its gold frame (ornate on the ultimate), the hotkey on a dark cap;
			# the frame reaches 12 px past the icon at most, clear of the name 18 px to its right
			root.draw_rect(ic.grow(1), Color(0, 0, 0, 0.9))
			Icons.draw_spell(root, ic, hero, i)
			Icons.draw_frame(root, ic, i == 3)
			var key := Rect2(ic.position + Vector2(2, 2), Vector2(17, 17))
			root.draw_rect(key, Color(0.02, 0.03, 0.04, 0.84))
			Ui.fit(root, Settings.label_for("skill_%d" % i), key.get_center().x, key.end.y - 3.5, 13, Defs.LIGHT, key.size.x - 2, Ui.bold())
			var tx := ic.end.x + 18.0
			var spell := String(spells[i][0])
			Art.say(root, said, spell, Vector2(tx, y + 23), 23, Defs.LIGHT, Ui.bold(), 2)
			# mana and cooldown beside the name, where the scrim is darkest
			var cost := "%d mana  •  %.0fs" % [float(spells[i][2]), float(spells[i][3])]
			var cx := tx + Ui.width_of(spell, 23, Ui.bold()) + 22.0
			Art.say(root, said, cost, Vector2(cx, y + 22), 17, Color8(170, 208, 255), null, 2)
			Art.say_wrap(root, said, String(spells[i][1]), Vector2(tx, y + 50), col_end - tx, 19, Color8(200, 214, 218), 2)
	else:
		Art.say(root, said, "This hero's kit is still being forged in the simulation.", Vector2(x, 380), 20, Defs.SOFT, null, 2)
	# practice, the enemy bots' level, start
	var row_y := vp.y - 338.0
	var pq := Rect2(x, row_y, 282, 72)
	_rects["practice"] = pq
	Ui.panel(root, pq, Color(Defs.SLATE_HI if pq.has_point(m) else Defs.INK, 0.92), Color(Defs.GOLD, 0.6), 6, 2)
	var box := Rect2(pq.position + Vector2(22, 24), Vector2(24, 24))
	root.draw_rect(box, Defs.GOLD, false, 2.0)
	if practice:
		root.draw_rect(box.grow(-5), Defs.GOLD)
	Ui.text(root, "Practice pace", pq.position + Vector2(62, 34), 21, Defs.LIGHT, Ui.bold())
	Ui.text(root, "Slower, gentler bots  •  P", pq.position + Vector2(62, 57), 16, Defs.SOFT)
	var bq := Rect2(pq.end.x + 14, row_y, 150, 72)
	_rects["bots"] = bq
	Ui.panel(root, bq, Color(Defs.SLATE_HI if bq.has_point(m) else Defs.INK, 0.92), Color(Defs.GOLD, 0.6), 6, 2)
	Ui.mid(root, String(SimBridge.difficulty_names()[difficulty]), bq.get_center().x, bq.position.y + 35, 21, Defs.LIGHT, Ui.bold())
	Ui.mid(root, "Enemy bots  •  B", bq.get_center().x, bq.position.y + 57, 16, Defs.SOFT)
	var sr := Rect2(bq.end.x + 14, row_y, col_end - bq.end.x - 14, 72)
	_rects["start"] = sr
	var ok := _playable()
	var hot := sr.has_point(m) and ok
	Ui.panel(root, sr, (Defs.GOLD_DEEP.darkened(0.1) if hot else Defs.GOLD_DEEP.darkened(0.35)) if ok else Defs.SLATE, Defs.GOLD if ok else Color(Defs.SOFT, 0.4), 6, 2)
	Ui.mid(root, "Enter the Vale" if ok else "Not yet playable", sr.get_center().x, sr.get_center().y + 10, 29, Color.WHITE if ok else Defs.SOFT, Ui.display(), 2)
	_draw_cards(vp, m)
	Art.say(root, said, "1 – 0, Shift 1 – 6 or arrows to choose    •    Enter to start    •    Esc back    •    M mute    •    F fullscreen",
		Vector2(vp.x * 0.5 - 500, vp.y - 13), 17, Defs.SOFT, null, 2)

func _draw_cards(vp: Vector2, m: Vector2) -> void:
	# narrowed so the whole roster fits one row
	var n := Defs.HEROES.size()
	var gap := 10.0
	var cw := minf(150.0, (vp.x - 80.0 - gap * (n - 1)) / n)
	var total := cw * n + gap * (n - 1)
	var x0 := vp.x * 0.5 - total * 0.5
	var y0 := vp.y - 232
	for i in n:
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
		var art := Rect2(r.position + Vector2(10, 10), Vector2(cw - 20, minf(118.0, (cw - 20) * 0.9)))
		if _cards[i]:
			root.draw_texture_rect(_cards[i], art, false, Color(1, 1, 1, 1.0 if playable else 0.4))
		else:
			# heraldic monogram until the card's render is ready
			root.draw_circle(art.get_center(), 46, Color(acc, 0.22))
			root.draw_arc(art.get_center(), 46, 0, TAU, 48, Color(acc, 0.8), 2.0, true)
			Ui.mid(root, Defs.HEROES[i].substr(0, 1), art.get_center().x, art.get_center().y + 22, 60, Color(acc.lightened(0.3), 0.85), Ui.display())
		Ui.fit(root, Defs.HEROES[i], r.get_center().x, r.position.y + 156, 22, Defs.LIGHT if playable else Defs.SOFT, cw - 12, Ui.display())
		Ui.fit(root, Defs.ROLES[i], r.get_center().x, r.position.y + 179, 15, Color(acc, 0.95) if playable else Color(Defs.SOFT, 0.6), cw - 12)
		root.draw_rect(r, Defs.GOLD if sel else (Color(Defs.GOLD, 0.6) if over else Color(Defs.GOLD_DEEP, 0.5)), false, 3.0 if sel else 1.5)
		if not playable:
			var tag := Rect2(r.position + Vector2(cw - 62, 8), Vector2(54, 20))
			root.draw_rect(tag, Color(0, 0, 0, 0.7))
			Ui.mid(root, "SOON", tag.get_center().x, tag.end.y - 5, 12, Defs.SOFT, Ui.bold())
		var key := str((i + 1) % 10) if i < 10 else "↑%d" % (i - 9)
		Ui.text(root, key, r.position + Vector2(8, 22), 15, Color(Defs.LIGHT, 0.75), Ui.bold(), HORIZONTAL_ALIGNMENT_LEFT, -1, 3)
