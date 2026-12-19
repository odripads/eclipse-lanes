class_name SettingsUi
extends CanvasLayer
## Reusable dark-slate & gold-framed Settings modal shared by the Title Screen
## and in-game HUD/Pause Menu. Supports live hotkey capture with conflict swap,
## gameplay toggles, camera feel sliders, and audio/video controls.

signal closed
signal changed(key: String)

const TABS := ["Controls & Hotkeys", "Gameplay", "Audio & Video"]

const LEFT_GROUPS := [
	["Skills", ["skill_0", "skill_1", "skill_2", "skill_3"]],
	["Items", ["item_0", "item_1", "item_2", "item_3", "item_4", "item_5"]],
	["Unit Micro", ["select_hero", "select_other", "select_all", "stone_form"]],
]

const RIGHT_GROUPS := [
	["Actions & Shop", ["attack", "stop", "hold", "home", "shop", "quick_buy", "courier"]],
	["Abilities & Team", ["tp", "fortify", "talents", "chat_wheel_1", "chat_wheel_2", "pearl", "taunt"]],
]

var root: Control
var world: World
var audio: Sfx
var battle: Node
var app: Node

var tab := 0
var rects := {}
var _open := false
var _capturing := ""
var _drag_slider := ""
var _toast := ""
var _toast_t := 0.0
var _vp := Vector2(1920, 1080)

func _init() -> void:
	layer = 40
	visible = false

func setup(ctx: Dictionary = {}) -> void:
	world = ctx.get("world", world)
	audio = ctx.get("audio", audio)
	battle = ctx.get("battle", battle)
	app = ctx.get("app", app)
	if root == null:
		root = Control.new()
		root.set_anchors_preset(Control.PRESET_FULL_RECT)
		root.mouse_filter = Control.MOUSE_FILTER_IGNORE
		root.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
		root.draw.connect(_draw_ui)
		add_child(root)
	set_process(false)
	set_process_input(false)

func is_open() -> bool:
	return _open

func open(initial_tab := -1) -> void:
	Settings._ensure_loaded()
	if initial_tab >= 0 and initial_tab < TABS.size():
		tab = initial_tab
	_open = true
	_capturing = ""
	_drag_slider = ""
	visible = true
	set_process(true)
	set_process_input(true)
	if root:
		root.queue_redraw()
	if audio:
		audio.ui("ui_click")

func close() -> void:
	if not _open:
		return
	_open = false
	_capturing = ""
	_drag_slider = ""
	visible = false
	set_process(false)
	set_process_input(false)
	Settings.save_settings()
	closed.emit()

func toast(msg: String) -> void:
	_toast = msg
	_toast_t = 3.2
	if root:
		root.queue_redraw()

func _process(dt: float) -> void:
	if not _open:
		return
	if _toast_t > 0.0:
		_toast_t = maxf(_toast_t - dt, 0.0)
	if root:
		root.queue_redraw()

# ------------------------------------------------------------------ live apply

func _apply_live(key: String) -> void:
	if audio:
		audio.apply_settings()
	if world and (key == "quality" or key == "reset"):
		world.set_quality(Settings.get_quality())
	if battle:
		if battle.has_method("apply_settings"):
			battle.apply_settings()
		elif battle.has_method("apply_quality") and (key == "quality" or key == "reset"):
			battle.apply_quality(Settings.get_quality())
	if app and (key == "fullscreen" or key == "reset"):
		if app.has_method("set_fullscreen") and app.has_method("is_fullscreen"):
			if app.is_fullscreen() != Settings.get_fullscreen():
				app.set_fullscreen(Settings.get_fullscreen())
	Settings.save_settings()
	changed.emit(key)

# ------------------------------------------------------------------ input

func _input(e: InputEvent) -> void:
	if not _open:
		return
	if e is InputEventKey:
		var k := e as InputEventKey
		get_viewport().set_input_as_handled()
		if not k.pressed or k.echo:
			return
		var kc := k.physical_keycode if k.physical_keycode != KEY_NONE else k.keycode
		if _capturing != "":
			if kc == KEY_ESCAPE:
				_capturing = ""
				toast("Key capture cancelled")
				return
			if kc == KEY_SHIFT or kc == KEY_CTRL or kc == KEY_ALT or kc == KEY_META:
				return
			var target := _capturing
			_capturing = ""
			var swapped := Settings.set_key(target, kc, true)
			_apply_live("key:" + target)
			if swapped != "":
				toast("Bound %s to %s  •  Swapped with %s" % [Settings.action_title(target), Settings.key_label(kc), Settings.action_title(swapped)])
			else:
				toast("Bound %s to %s" % [Settings.action_title(target), Settings.key_label(kc)])
			if audio:
				audio.ui("ui_click")
			return
		if kc == KEY_ESCAPE:
			if audio:
				audio.ui("ui_click")
			close()
		return
	if e is InputEventMouseMotion:
		if _drag_slider != "":
			get_viewport().set_input_as_handled()
			var lm := (root.make_input_local(e) as InputEventMouseMotion).position if root else (e as InputEventMouseMotion).position
			_set_slider_from_x(_drag_slider, lm.x)
		return
	if e is InputEventMouseButton:
		var mb := e as InputEventMouseButton
		get_viewport().set_input_as_handled()
		if not mb.pressed:
			if mb.button_index == MOUSE_BUTTON_LEFT:
				_drag_slider = ""
			return
		if mb.button_index != MOUSE_BUTTON_LEFT:
			if mb.button_index == MOUSE_BUTTON_RIGHT and _capturing != "":
				_capturing = ""
				toast("Key capture cancelled")
			return
		var m := (root.make_input_local(mb) as InputEventMouseButton).position if root else mb.position
		_handle_click(m)

func _handle_click(m: Vector2) -> void:
	if _capturing != "":
		_capturing = ""
		toast("Key capture cancelled")
		return
	for i in TABS.size():
		if (rects.get("tab%d" % i, Rect2()) as Rect2).has_point(m):
			tab = i
			if audio:
				audio.ui("ui_click")
			return
	if (rects.get("btn_close", Rect2()) as Rect2).has_point(m) or (rects.get("btn_x", Rect2()) as Rect2).has_point(m):
		if audio:
			audio.ui("ui_click")
		close()
		return
	if (rects.get("btn_reset", Rect2()) as Rect2).has_point(m):
		Settings.reset_defaults(true)
		_apply_live("reset")
		toast("Settings reset to defaults")
		if audio:
			audio.ui("ui_click")
		return
	if tab == 0:
		for key: String in rects:
			if key.begins_with("key:") and (rects[key] as Rect2).has_point(m):
				_capturing = key.substr(4)
				if audio:
					audio.ui("ui_click")
				return
	elif tab == 1:
		for toggle_key: String in ["quick_cast_skills", "quick_cast_items", "auto_buy_default", "edge_pan"]:
			if (rects.get("tog:" + toggle_key, Rect2()) as Rect2).has_point(m):
				match toggle_key:
					"quick_cast_skills": Settings.quick_cast_skills = not Settings.quick_cast_skills
					"quick_cast_items": Settings.quick_cast_items = not Settings.quick_cast_items
					"auto_buy_default": Settings.auto_buy_default = not Settings.auto_buy_default
					"edge_pan": Settings.edge_pan = not Settings.edge_pan
				_apply_live(toggle_key)
				if audio:
					audio.ui("ui_click")
				return
		if (rects.get("sld:pan_speed", Rect2()) as Rect2).has_point(m):
			_drag_slider = "pan_speed"
			_set_slider_from_x("pan_speed", m.x)
			if audio:
				audio.ui("ui_click")
			return
	elif tab == 2:
		for sld: String in ["master_volume", "music_volume", "sfx_volume"]:
			if (rects.get("sld:" + sld, Rect2()) as Rect2).has_point(m):
				_drag_slider = sld
				_set_slider_from_x(sld, m.x)
				if audio:
					audio.ui("ui_click")
				return
		if (rects.get("tog:fullscreen", Rect2()) as Rect2).has_point(m):
			Settings.fullscreen = not Settings.fullscreen
			_apply_live("fullscreen")
			if audio:
				audio.ui("ui_click")
			return
		for q: String in Settings.QUALITIES:
			if (rects.get("qual:" + q, Rect2()) as Rect2).has_point(m):
				Settings.set_quality(q)
				_apply_live("quality")
				if audio:
					audio.ui("ui_click")
				return
	# Clicking outside the modal frame closes it cleanly.
	var frame: Rect2 = rects.get("frame", Rect2())
	if frame.size.x > 0.0 and not frame.has_point(m):
		if audio:
			audio.ui("ui_click")
		close()

func _set_slider_from_x(key: String, mx: float) -> void:
	var track: Rect2 = rects.get("sld_track:" + key, rects.get("sld:" + key, Rect2()))
	if track.size.x <= 1.0:
		return
	var frac := clampf((mx - track.position.x) / track.size.x, 0.0, 1.0)
	match key:
		"pan_speed":
			Settings.set_pan_speed(snappedf(lerpf(0.5, 2.0, frac), 0.05))
		"master_volume":
			Settings.set_master_volume(snappedf(frac, 0.01))
		"music_volume":
			Settings.set_music_volume(snappedf(frac, 0.01))
		"sfx_volume":
			Settings.set_sfx_volume(snappedf(frac, 0.01))
	_apply_live(key)

# ------------------------------------------------------------------ drawing

func _panel_rect() -> Rect2:
	var w := minf(1080.0, _vp.x - 80.0)
	var h := minf(840.0, _vp.y - 80.0)
	return Rect2((_vp.x - w) * 0.5, (_vp.y - h) * 0.5, w, h)

func _draw_ui() -> void:
	if not _open or root == null:
		return
	_vp = root.get_viewport_rect().size
	if _vp.x <= 0.0 or _vp.y <= 0.0:
		_vp = Vector2(1920, 1080)
	rects.clear()
	var m := root.get_local_mouse_position()
	root.draw_rect(Rect2(Vector2.ZERO, _vp), Color(0.0, 0.01, 0.02, 0.72))
	var r := _panel_rect()
	rects["frame"] = r
	Ui.frame(root, r, Color(Defs.INK, 0.98))
	var cx := r.get_center().x
	Ui.mid(root, "Settings", cx, r.position.y + 58, 46, Defs.GOLD, Ui.display(), 4)
	# Top-right close X
	var xr := Rect2(r.end.x - 54, r.position.y + 18, 36, 36)
	rects["btn_x"] = xr
	Ui.panel(root, xr, Defs.SLATE_HI if xr.has_point(m) else Defs.SLATE, Defs.GOLD if xr.has_point(m) else Color(Defs.GOLD, 0.45), 4, 1, false)
	Ui.mid(root, "×", xr.get_center().x, xr.get_center().y + 8, 24, Defs.LIGHT, Ui.bold())
	# Tabs
	var tab_y := r.position.y + 78
	var tab_w := (r.size.x - 96.0 - 16.0 * (TABS.size() - 1)) / float(TABS.size())
	for i in TABS.size():
		var tr := Rect2(r.position.x + 48 + i * (tab_w + 16.0), tab_y, tab_w, 44)
		rects["tab%d" % i] = tr
		var sel := i == tab
		var hot := tr.has_point(m)
		var fill := Defs.GOLD_DEEP.darkened(0.32 if not hot else 0.15) if sel else (Defs.SLATE_HI if hot else Defs.SLATE)
		Ui.panel(root, tr, fill, Defs.GOLD if (sel or hot) else Color(Defs.GOLD, 0.4), 5, 2 if sel else 1, false)
		Ui.mid(root, TABS[i], tr.get_center().x, tr.get_center().y + 7, 19, Color.WHITE if sel else Defs.LIGHT, Ui.bold())
	var body := Rect2(r.position.x + 44, tab_y + 58, r.size.x - 88, r.size.y - 232)
	root.draw_line(Vector2(r.position.x + 36, tab_y + 52), Vector2(r.end.x - 36, tab_y + 52), Color(Defs.GOLD, 0.3), 1.0)
	match tab:
		0: _draw_controls(body, m)
		1: _draw_gameplay(body, m)
		2: _draw_audio_video(body, m)
	# Toast banner
	if _toast_t > 0.0 and _toast != "":
		var a := minf(_toast_t * 2.0, 1.0)
		var tb := Rect2(cx - 320, r.end.y - 122, 640, 34)
		Ui.panel(root, tb, Color(Defs.SLATE_HI, 0.94 * a), Color(Defs.GOLD, 0.85 * a), 4, 1, false)
		Ui.fit(root, _toast, tb.get_center().x, tb.get_center().y + 6, 16, Color(Defs.GOLD, a), tb.size.x - 24, Ui.bold())
	# Footer buttons
	var fy := r.end.y - 78
	_draw_btn(Rect2(r.position.x + 48, fy, 230, 52), "Reset Defaults", "btn_reset", false, m, 18)
	_draw_btn(Rect2(r.end.x - 278, fy, 230, 52), "Close", "btn_close", true, m, 20)

func _draw_controls(body: Rect2, m: Vector2) -> void:
	var col_w := (body.size.x - 36.0) * 0.5
	_draw_key_col(LEFT_GROUPS, Rect2(body.position.x, body.position.y, col_w, body.size.y), m)
	_draw_key_col(RIGHT_GROUPS, Rect2(body.position.x + col_w + 36.0, body.position.y, col_w, body.size.y), m)
	var hint := "Press any key to bind    •    Esc cancels" if _capturing != "" else "Click any key cap to rebind    •    Conflicts swap automatically"
	Ui.mid(root, hint, body.get_center().x, body.end.y + 18, 15, Defs.GOLD if _capturing != "" else Defs.SOFT, Ui.bold() if _capturing != "" else null)

func _draw_key_col(groups: Array, col: Rect2, m: Vector2) -> void:
	var y := col.position.y
	for g in groups:
		var title: String = g[0]
		var actions: Array = g[1]
		Ui.text(root, title.to_upper(), Vector2(col.position.x + 4, y + 16), 14, Defs.GOLD, Ui.bold())
		root.draw_line(Vector2(col.position.x, y + 22), Vector2(col.end.x, y + 22), Color(Defs.GOLD, 0.3), 1.0)
		y += 28.0
		for action: String in actions:
			var row := Rect2(col.position.x, y, col.size.x, 32)
			var btn := Rect2(row.end.x - 126, row.position.y + 2, 124, 28)
			rects["key:" + action] = btn
			var cap := _capturing == action
			var hot := btn.has_point(m)
			if row.has_point(m) or cap:
				root.draw_rect(row, Color(Defs.SLATE_HI, 0.35 if not cap else 0.55))
			Ui.text(root, Settings.action_title(action), Vector2(row.position.x + 8, row.position.y + 22), 16, Defs.LIGHT)
			var fill := Defs.GOLD_DEEP.darkened(0.15) if cap else (Defs.SLATE_HI if hot else Defs.SLATE)
			Ui.panel(root, btn, fill, Defs.GOLD if (cap or hot) else Color(Defs.GOLD, 0.45), 4, 2 if cap else 1, false)
			var txt := "Press key..." if cap else Settings.label_for(action)
			Ui.fit(root, txt, btn.get_center().x, btn.get_center().y + 6, 15 if not cap else 13, Color.WHITE if cap else Defs.GOLD, btn.size.x - 10, Ui.bold())
			y += 34.0
		y += 8.0

func _draw_gameplay(body: Rect2, m: Vector2) -> void:
	var y := body.position.y + 12
	var w := minf(body.size.x, 820.0)
	var x := body.get_center().x - w * 0.5
	y = _draw_toggle_row(Rect2(x, y, w, 64), "Quick-cast Skills", "Cast abilities immediately at the cursor on key press", "quick_cast_skills", Settings.get_quick_cast_skills(), m)
	y = _draw_toggle_row(Rect2(x, y, w, 64), "Quick-cast Items", "Plant Watchlights & cast Teleports immediately at cursor", "quick_cast_items", Settings.get_quick_cast_items(), m)
	y = _draw_toggle_row(Rect2(x, y, w, 64), "Auto-Buy Default", "Automatically buy quick-buy components when gold allows", "auto_buy_default", Settings.get_auto_buy_default(), m)
	y = _draw_toggle_row(Rect2(x, y, w, 64), "Screen Edge Pan", "Pan camera when pointer touches viewport borders", "edge_pan", Settings.get_edge_pan(), m)
	y += 10
	var ps := Settings.get_pan_speed()
	_draw_slider_row(Rect2(x, y, w, 74), "Camera Pan Speed", "Edge & arrow camera pan multiplier", "pan_speed", (ps - 0.5) / 1.5, "%.2fx" % ps, m)

func _draw_audio_video(body: Rect2, m: Vector2) -> void:
	var y := body.position.y + 8
	var w := minf(body.size.x, 820.0)
	var x := body.get_center().x - w * 0.5
	var mv := Settings.get_master_volume()
	var mus := Settings.get_music_volume()
	var sfx := Settings.get_sfx_volume()
	y = _draw_slider_row(Rect2(x, y, w, 70), "Master Volume", "Overall output level for music, effects and voice", "master_volume", mv, "%d%%" % roundi(mv * 100.0), m)
	y = _draw_slider_row(Rect2(x, y, w, 70), "Music Volume", "Menu and adaptive match soundtrack level", "music_volume", mus, "%d%%" % roundi(mus * 100.0), m)
	y = _draw_slider_row(Rect2(x, y, w, 70), "SFX & Voice Volume", "Combat impacts, announcer, hero lines and ambience", "sfx_volume", sfx, "%d%%" % roundi(sfx * 100.0), m)
	y += 8
	y = _draw_toggle_row(Rect2(x, y, w, 64), "Display Mode", "Switch between Fullscreen and Windowed display", "fullscreen", Settings.get_fullscreen(), m, "Fullscreen", "Windowed")
	# Graphics Quality selector
	var qr := Rect2(x, y, w, 72)
	Ui.panel(root, qr, Color(Defs.SLATE, 0.72), Color(Defs.GOLD, 0.25), 6, 1, false)
	Ui.text(root, "Graphics Quality", qr.position + Vector2(20, 29), 20, Defs.LIGHT, Ui.bold())
	Ui.text(root, "Controls 3D resolution scale, shadows, AA and hero outlines", qr.position + Vector2(20, 52), 14, Defs.SOFT)
	var cur_q := Settings.get_quality()
	var bw := 104.0
	var bx := qr.end.x - 20.0 - bw * 3.0 - 16.0
	for i in Settings.QUALITIES.size():
		var q: String = Settings.QUALITIES[i]
		var br := Rect2(bx + i * (bw + 8.0), qr.position.y + 16, bw, 40)
		rects["qual:" + q] = br
		var sel := cur_q == q
		var hot := br.has_point(m)
		var fill := Defs.GOLD_DEEP.darkened(0.25 if not hot else 0.1) if sel else (Defs.SLATE_HI if hot else Defs.INK)
		Ui.panel(root, br, fill, Defs.GOLD if (sel or hot) else Color(Defs.GOLD, 0.4), 4, 2 if sel else 1, false)
		Ui.mid(root, q.capitalize(), br.get_center().x, br.get_center().y + 6, 16, Color.WHITE if sel else Defs.LIGHT, Ui.bold())

func _draw_toggle_row(r: Rect2, title: String, sub: String, key: String, on: bool, m: Vector2, on_txt := "On", off_txt := "Off") -> float:
	Ui.panel(root, r, Color(Defs.SLATE, 0.72), Color(Defs.GOLD, 0.25), 6, 1, false)
	Ui.text(root, title, r.position + Vector2(20, 28), 20, Defs.LIGHT, Ui.bold())
	Ui.text(root, sub, r.position + Vector2(20, 50), 14, Defs.SOFT)
	var pill := Rect2(r.end.x - 160, r.position.y + 14, 140, 36)
	rects["tog:" + key] = pill
	var hot := pill.has_point(m)
	var fill := Defs.GOLD_DEEP.darkened(0.25 if not hot else 0.1) if on else (Defs.SLATE_HI if hot else Defs.INK)
	Ui.panel(root, pill, fill, Defs.GOLD if (on or hot) else Color(Defs.SOFT, 0.5), 5, 2 if on else 1, false)
	Ui.mid(root, on_txt if on else off_txt, pill.get_center().x, pill.get_center().y + 6, 17, Color.WHITE if on else Defs.SOFT, Ui.bold())
	return r.end.y + 12.0

func _draw_slider_row(r: Rect2, title: String, sub: String, key: String, frac: float, val_txt: String, m: Vector2) -> float:
	Ui.panel(root, r, Color(Defs.SLATE, 0.72), Color(Defs.GOLD, 0.25), 6, 1, false)
	Ui.text(root, title, r.position + Vector2(20, 28), 20, Defs.LIGHT, Ui.bold())
	Ui.text(root, sub, r.position + Vector2(20, 51), 14, Defs.SOFT)
	var hit := Rect2(r.end.x - 320, r.position.y + 12, 236, r.size.y - 24)
	var track := Rect2(hit.position.x + 8, r.get_center().y - 5, hit.size.x - 16, 10)
	rects["sld:" + key] = hit
	rects["sld_track:" + key] = track
	root.draw_rect(track, Color(0.04, 0.06, 0.09, 0.95))
	root.draw_rect(Rect2(track.position, Vector2(track.size.x * clampf(frac, 0.0, 1.0), track.size.y)), Defs.GOLD)
	root.draw_rect(track, Color(Defs.GOLD, 0.5), false, 1.0)
	var kx := track.position.x + track.size.x * clampf(frac, 0.0, 1.0)
	var hot := hit.has_point(m) or _drag_slider == key
	root.draw_circle(Vector2(kx, track.get_center().y), 9.5 if hot else 8.0, Defs.LIGHT if hot else Defs.GOLD)
	root.draw_arc(Vector2(kx, track.get_center().y), 9.5 if hot else 8.0, 0, TAU, 20, Defs.INK, 2.0, true)
	Ui.right(root, val_txt, r.end.x - 18, r.get_center().y + 7, 18, Defs.GOLD, Ui.bold())
	return r.end.y + 12.0

func _draw_btn(r: Rect2, label: String, key: String, primary: bool, m: Vector2, size := 20) -> void:
	rects[key] = r
	var hot := r.has_point(m)
	var fill := Defs.SLATE_HI if hot else Defs.SLATE
	if primary:
		fill = Defs.GOLD_DEEP.darkened(0.32 if not hot else 0.1)
	Ui.panel(root, r, fill, Defs.GOLD if (primary or hot) else Color(Defs.GOLD, 0.55), 6, 2, false)
	Ui.mid(root, label, r.get_center().x, r.get_center().y + size * 0.36, size, Color.WHITE if primary else Defs.LIGHT, Ui.bold())
