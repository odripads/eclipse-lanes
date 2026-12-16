class_name NetHud
extends CanvasLayer
## An online match's own overlay (net.gd), over the HUD: the ping readout beside the
## pause button, the "Waiting for ..." banner, short notices (a player left, came back),
## the catch-up screen of a rejoin or a long stall, and the end of the session (the host
## left, the connection dropped, out of sync) with its buttons.

## Ping colours: good under 90 ms, fair under 160, poor beyond.
const GOOD := Color8(130, 226, 140)
const FAIR := Color8(240, 205, 110)
const POOR := Color8(255, 120, 110)

var battle: Battle
var net: Net
var root: Control
## Notices on screen: [text, seconds left].
var _notices: Array = []
## The session's end ("" while it lasts) and whether "Rejoin" is offered.
var ended := ""
var can_rejoin := false
var _rects := {}
var _catch_from := -1

static func make(b: Battle) -> NetHud:
	var h := NetHud.new()
	h.battle = b
	h.net = b.net
	return h

func _ready() -> void:
	layer = 6
	root = Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root.draw.connect(_draw_ui)
	add_child(root)
	if net != null:
		net.notice.connect(add_notice)
		net.ended.connect(_on_ended)

func add_notice(text: String) -> void:
	_notices.append([text, 5.0])
	while _notices.size() > 3:
		_notices.pop_front()

func _on_ended(reason: String, rejoin: bool) -> void:
	ended = reason
	can_rejoin = rejoin
	if battle != null:
		battle.input_enabled = false
		battle.disarm()
		if battle.shop_open:
			battle.toggle_shop()
	root.queue_redraw()

func _process(dt: float) -> void:
	for n: Array in _notices:
		n[1] = float(n[1]) - dt
	_notices = _notices.filter(func(n: Array) -> bool: return float(n[1]) > 0.0)
	if net != null and net.catching_up:
		if _catch_from < 0:
			_catch_from = net.local_tick
	else:
		_catch_from = -1
	root.queue_redraw()

func _input(e: InputEvent) -> void:
	if ended == "":
		return
	get_viewport().set_input_as_handled()
	if not (e is InputEventMouseButton) or not (e as InputEventMouseButton).pressed:
		return
	var m := root.get_local_mouse_position()
	for k: String in _rects:
		if (_rects[k] as Rect2).has_point(m):
			if battle.audio:
				battle.audio.ui("ui_click")
			battle.leave.emit(k)
			return

func _draw_ui() -> void:
	var vp := root.get_viewport_rect().size
	_rects.clear()
	if battle == null or battle.loading:
		return
	var cx := vp.x * 0.5
	if ended != "":
		_draw_ended(vp)
		return
	if net == null:
		return
	# the ping, left of the HUD's pause button
	var ms := net.ping_ms()
	var col := GOOD if ms < 90 else (FAIR if ms < 160 else POOR)
	var pr := Rect2(vp.x - 136 - 8 - 150, 12, 150, 44)
	Ui.panel(root, pr, Defs.INK, Color(Defs.SOFT, 0.4), 6, 1, false)
	root.draw_circle(pr.position + Vector2(22, 22), 6.0, col)
	Ui.text(root, "Ping %d ms" % ms if net.role == Net.Role.CLIENT or ms > 0 else "Host", pr.position + Vector2(38, 29), 18, Defs.LIGHT, Ui.bold())
	if net.catching_up:
		root.draw_rect(Rect2(Vector2.ZERO, vp), Color(0, 0, 0, 0.62))
		var r := Rect2(cx - 330, vp.y * 0.5 - 80, 660, 160)
		Ui.frame(root, r)
		Ui.mid(root, "Catching up with the match", cx, r.position.y + 70, 34, Defs.GOLD, Ui.display(), 3)
		var f := net.catch_up_progress(maxi(_catch_from, 0))
		Ui.bar(root, Rect2(r.position.x + 60, r.position.y + 100, r.size.x - 120, 14), f, Defs.GOLD)
		Ui.mid(root, "%d%%    •    %s" % [roundi(f * 100.0), Defs.clock(net.local_tick / 30.0)], cx, r.position.y + 140, 17, Defs.SOFT)
		return
	# the HUD's pause menu or results take the middle of the screen: the banner and the
	# notices wait (the ping readout sits clear of them)
	if battle.hud != null and battle.hud.modal():
		return
	var y := 132.0
	var wait := net.wait_text()
	if wait != "":
		var w := Ui.width_of(wait, 22, Ui.bold()) + 80.0
		var br := Rect2(cx - w * 0.5, y, w, 50)
		Ui.panel(root, br, Color(Defs.INK, 0.94), Defs.GOLD, 6, 2)
		var dots := ".".repeat(1 + int(Time.get_ticks_msec() / 400) % 3)
		Ui.mid(root, wait + dots, cx, br.position.y + 33, 22, Defs.LIGHT, Ui.bold())
		y += 60.0
	for n: Array in _notices:
		var a := clampf(float(n[1]), 0.0, 1.0)
		var w := Ui.width_of(String(n[0]), 18) + 48.0
		var nr := Rect2(cx - w * 0.5, y, w, 36)
		Ui.panel(root, nr, Color(Defs.INK, 0.88 * a), Color(Defs.SOFT, 0.45 * a), 6, 1, false)
		Ui.mid(root, String(n[0]), cx, nr.position.y + 24, 18, Color(Defs.LIGHT, a))
		y += 42.0

## `s` broken into lines no wider than `w` at `size` px.
static func wrap_text(s: String, size: int, w: float) -> PackedStringArray:
	var out := PackedStringArray()
	var line := ""
	for word in s.split(" ", false):
		var next := word if line == "" else line + " " + word
		if line != "" and Ui.width_of(next, size) > w:
			out.append(line)
			line = word
		else:
			line = next
	if line != "":
		out.append(line)
	return out

## The session is over: why, and the way out (home, or a rejoin after a dropped line).
func _draw_ended(vp: Vector2) -> void:
	var cx := vp.x * 0.5
	root.draw_rect(Rect2(Vector2.ZERO, vp), Color(0, 0, 0, 0.66))
	var r := Rect2(cx - 440, vp.y * 0.5 - 170, 880, 340)
	Ui.frame(root, r)
	var title := "Out of Sync" if ended.begins_with("Out of sync") else ("Host Left" if ended.contains("host left") or ended.contains("host closed") else "Disconnected")
	Ui.mid(root, title, cx, r.position.y + 86, 54, Defs.GOLD, Ui.display(), 4)
	var lines := wrap_text(ended, 22, r.size.x - 120.0)
	var ty := r.position.y + 140.0
	for line: String in lines:
		Ui.mid(root, line, cx, ty, 22, Defs.LIGHT)
		ty += 30.0
	var m := root.get_local_mouse_position()
	var buttons := [["home", "Return to Home Screen"]]
	if can_rejoin:
		buttons = [["rejoin", "Rejoin the Match"], ["home", "Return to Home Screen"]]
	var bw := 330.0
	var gap := 30.0
	var x := cx - (bw * buttons.size() + gap * (buttons.size() - 1)) * 0.5
	for b: Array in buttons:
		var br := Rect2(x, r.end.y - 96, bw, 62)
		_rects[b[0]] = br
		var hot := br.has_point(m)
		Ui.panel(root, br, Defs.GOLD_DEEP.darkened(0.1 if hot else 0.35), Defs.GOLD, 6, 2)
		Ui.mid(root, String(b[1]), br.get_center().x, br.get_center().y + 8, 22, Color.WHITE, Ui.bold())
		x += bw + gap
