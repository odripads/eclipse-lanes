class_name Lobby
extends CanvasLayer
## Play Online, over the dimmed title art (Menu's ONLINE screen). First a name and a
## choice: host or join.
##  - Host: the addresses a friend can join at (a Tailscale address first, labelled to
##    share), the router's answer to the UPnP request (the public address, or why the
##    internet can't reach this machine and Tailscale is the way), the players on each
##    side with their heroes, platforms and pings, this player's side and hero, the enemy
##    bots' level and Start.
##  - Join: the host's address (the last one is remembered) and port, then the same room
##    without Start. A different build is turned away on joining, both versions named.
## Main builds the match when the host starts it (Net.match_starting) and comes back here
## after it.

signal back

enum Page { CHOICE, JOIN, ROOM }

var net: Net
var audio: Sfx
var page := Page.CHOICE
var root: Control
var _theme: Theme
var _body: VBoxContainer
var _status: Label
var name_edit: LineEdit
var ip_edit: LineEdit
var port_edit: LineEdit
## The room's live parts (refreshed in place, so an open list isn't closed under the mouse).
var _room_head: Label
var _addresses: VBoxContainer
var _upnp_label: Label
var _sides: Array[VBoxContainer] = []
var _team_buttons: Array[Button] = []
var _hero_pick: OptionButton
var _bots_pick: OptionButton
var _start: Button
var _waiting_label: Label
var _refresh_t := 0.0
## Start was pressed while some players are still in the last match: the next press starts
## all the same.
var _start_anyway := false

func setup(n: Net, a: Sfx, start_page := Page.CHOICE) -> void:
	net = n
	audio = a
	layer = 20
	_theme = make_theme()
	root = Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.theme = _theme
	add_child(root)
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.add_child(center)
	var panel := PanelContainer.new()
	panel.custom_minimum_size = Vector2(1180, 0)
	center.add_child(panel)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 14)
	panel.add_child(col)
	var title := _label("PLAY ONLINE", 46, Defs.GOLD, Ui.display())
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	col.add_child(title)
	_body = VBoxContainer.new()
	_body.add_theme_constant_override("separation", 14)
	col.add_child(_body)
	_status = _label("", 19, Color8(255, 170, 150))
	_status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_status.custom_minimum_size = Vector2(1100, 0)
	col.add_child(_status)
	var foot := _label("Build %s  •  %s" % [Net.short_build(Net.build_id()), SimBridge.platform()], 15, Color(Defs.SOFT, 0.7))
	foot.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	col.add_child(foot)
	net.lobby_changed.connect(_refresh_room)
	net.welcome.connect(_on_welcome)
	net.refused.connect(_on_refused)
	net.ended.connect(_on_ended)
	net.upnp_done.connect(_refresh_room)
	show_page(start_page)

## A line under the page (a refusal, why a session ended, a reconnect under way).
func set_status(text: String) -> void:
	_status.text = text

func _process(dt: float) -> void:
	_refresh_t -= dt
	if page == Page.ROOM and _refresh_t <= 0.0:
		_refresh_t = 1.0
		_refresh_room()

func _input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and not e.echo and (e as InputEventKey).physical_keycode == KEY_ESCAPE:
		get_viewport().set_input_as_handled()
		_go_back()

func _go_back() -> void:
	_click()
	match page:
		Page.CHOICE:
			back.emit()
		Page.JOIN:
			net.close()
			show_page(Page.CHOICE)
		Page.ROOM:
			net.leave()
			show_page(Page.CHOICE)

# ------------------------------------------------------------------ pages

func show_page(p: Page) -> void:
	page = p
	for c in _body.get_children():
		c.queue_free()
	_sides.clear()
	_team_buttons.clear()
	_hero_pick = null
	_bots_pick = null
	_start = null
	_start_anyway = false
	match p:
		Page.CHOICE:
			_build_choice()
		Page.JOIN:
			_build_join()
		Page.ROOM:
			_build_room()
			_refresh_room()

func _build_choice() -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 16)
	row.add_child(_label("Your name", 22, Defs.GOLD, Ui.bold()))
	name_edit = LineEdit.new()
	name_edit.text = Settings.online_name
	name_edit.max_length = 20
	name_edit.custom_minimum_size = Vector2(420, 52)
	name_edit.text_changed.connect(func(t: String) -> void: Settings.online_name = Net._clean_name(t))
	row.add_child(name_edit)
	_body.add_child(row)
	var buttons := HBoxContainer.new()
	buttons.add_theme_constant_override("separation", 20)
	buttons.add_child(_button("Host a Match", _host, Vector2(360, 66), true))
	buttons.add_child(_button("Join a Match", _open_join, Vector2(360, 66), true))
	_body.add_child(buttons)
	var help := _label("Playing with friends over the internet (up to 10 players)? Everyone installs Tailscale (free), and the host shares their machine with each friend; then the host's Tailscale address (100.x.y.z) works from anywhere, even behind your internet provider's shared address. The Play Online guide (docs/online.md) walks through it.", 18, Defs.SOFT)
	help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	help.custom_minimum_size = Vector2(1100, 0)
	_body.add_child(help)
	_body.add_child(_button("‹  Back", _go_back, Vector2(200, 50)))
	_status.text = ""

func _build_join() -> void:
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 16)
	grid.add_theme_constant_override("v_separation", 12)
	grid.add_child(_label("Host address", 22, Defs.GOLD, Ui.bold()))
	ip_edit = LineEdit.new()
	ip_edit.placeholder_text = "e.g. 100.101.102.103 (the host's Tailscale address)"
	ip_edit.text = Settings.online_ip
	ip_edit.custom_minimum_size = Vector2(620, 52)
	ip_edit.text_submitted.connect(func(_t: String) -> void: _join())
	grid.add_child(ip_edit)
	grid.add_child(_label("Port", 22, Defs.GOLD, Ui.bold()))
	port_edit = LineEdit.new()
	port_edit.text = str(Settings.online_port)
	port_edit.custom_minimum_size = Vector2(160, 52)
	port_edit.text_submitted.connect(func(_t: String) -> void: _join())
	grid.add_child(port_edit)
	_body.add_child(grid)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 20)
	row.add_child(_button("Connect", _join, Vector2(300, 62), true))
	row.add_child(_button("‹  Back", _go_back, Vector2(200, 62)))
	_body.add_child(row)
	_status.text = ""
	ip_edit.grab_focus.call_deferred()

func _build_room() -> void:
	_room_head = _label("", 22, Defs.LIGHT, Ui.bold())
	_body.add_child(_room_head)
	_addresses = VBoxContainer.new()
	_addresses.add_theme_constant_override("separation", 4)
	_body.add_child(_addresses)
	_upnp_label = _label("", 17, Defs.SOFT)
	_upnp_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_upnp_label.custom_minimum_size = Vector2(1100, 0)
	_body.add_child(_upnp_label)
	var sides := HBoxContainer.new()
	sides.add_theme_constant_override("separation", 24)
	for team in 2:
		var box := VBoxContainer.new()
		box.custom_minimum_size = Vector2(540, 200)
		box.add_theme_constant_override("separation", 6)
		sides.add_child(box)
		_sides.append(box)
	_body.add_child(sides)
	var pick := HBoxContainer.new()
	pick.add_theme_constant_override("separation", 14)
	pick.add_child(_label("Your side", 20, Defs.GOLD, Ui.bold()))
	var group := ButtonGroup.new()
	for team in 2:
		var b := _button(Defs.TEAM_NAME[team], _pick_team.bind(team), Vector2(140, 50))
		b.toggle_mode = true
		b.button_group = group
		b.add_theme_color_override("font_pressed_color", Defs.TEAM[team].lightened(0.2))
		pick.add_child(b)
		_team_buttons.append(b)
	pick.add_child(_label("   Hero", 20, Defs.GOLD, Ui.bold()))
	_hero_pick = OptionButton.new()
	_hero_pick.custom_minimum_size = Vector2(260, 50)
	for h in SimBridge.playable_heroes():
		_hero_pick.add_item(Defs.HEROES[h], h)
	_hero_pick.item_selected.connect(_pick_hero)
	pick.add_child(_hero_pick)
	if net.is_host():
		pick.add_child(_label("   Enemy bots", 20, Defs.GOLD, Ui.bold()))
		_bots_pick = OptionButton.new()
		_bots_pick.custom_minimum_size = Vector2(170, 50)
		var names := SimBridge.difficulty_names()
		for k in names.size():
			_bots_pick.add_item(String(names[k]), k)
		_bots_pick.select(clampi(net.difficulty, 0, names.size() - 1))
		_bots_pick.item_selected.connect(_pick_bots)
		pick.add_child(_bots_pick)
	_body.add_child(pick)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 20)
	if net.is_host():
		_start = _button("Start the Match", _start_match, Vector2(380, 66), true)
		row.add_child(_start)
	else:
		_waiting_label = _label("Waiting for the host to start the match...", 20, Defs.SOFT)
		row.add_child(_waiting_label)
	row.add_child(_button("Leave", _go_back, Vector2(200, 66)))
	_body.add_child(row)

## The room's live parts: who is in it, their picks and pings, the addresses, UPnP.
func _refresh_room() -> void:
	if page != Page.ROOM or _room_head == null or not is_instance_valid(_room_head):
		return
	if net.is_host():
		_room_head.text = "Hosting on port %d    •    friends join with one of these addresses:" % net.port
	else:
		_room_head.text = "In %s's lobby at %s:%d    •    ping %d ms" % [_host_name(), net.host_address, net.port, net.ping_ms()]
	for c in _addresses.get_children():
		c.queue_free()
	if net.is_host():
		var list := Net.local_addresses()
		if net.public_ip != "" and net.upnp_state == "ok":
			list.push_front([net.public_ip, "Internet (router port opened by UPnP)"])
		for a: Array in list:
			var good := String(a[1]).begins_with("Tailscale")
			_addresses.add_child(_label("      %s        %s" % [a[0], a[1]], 21, Defs.GOLD if good else Defs.LIGHT, Ui.bold() if good else null))
		if list.is_empty():
			_addresses.add_child(_label("      No network address: connect to Wi-Fi or start Tailscale", 20, Color8(255, 170, 150)))
		_upnp_label.text = net.upnp_text
	else:
		_upnp_label.text = ""
	var rows := net.roster()
	for team in 2:
		var box := _sides[team]
		for c in box.get_children():
			c.queue_free()
		var head := _label("%s    %d / %d" % [Defs.TEAM_NAME[team].to_upper(), _count(rows, team), Net.TEAM_SIZE], 24, Defs.TEAM[team], Ui.display())
		box.add_child(head)
		for p: Dictionary in rows:
			if int(p["team"]) != team:
				continue
			var who := "%s%s" % [p["name"], "  (you)" if bool(p["me"]) else ""]
			var ping := "host" if int(p["peer"]) == 1 else "%d ms" % int(p["ping"])
			var note := ""
			if bool(p["away"]):
				note = "in the results"
			elif int(p["wants"]) >= 0:
				note = "wants to swap"
			box.add_child(_player_row([who, Defs.HEROES[int(p["hero"])], note if note != "" else String(p["platform"]), ping],
				bool(p["me"]), note != ""))
		if _count(rows, team) < Net.TEAM_SIZE:
			box.add_child(_label("Bots fill the other seats", 15, Color(Defs.SOFT, 0.6)))
	var me := _me(rows)
	if not me.is_empty():
		for team in 2:
			_team_buttons[team].set_pressed_no_signal(team == int(me["team"]))
		for k in _hero_pick.item_count:
			var h := _hero_pick.get_item_id(k)
			_hero_pick.set_item_disabled(k, h != int(me["hero"]) and _taken(rows, h))
			if h == int(me["hero"]):
				_hero_pick.select(k)
	if _bots_pick != null:
		_bots_pick.select(clampi(net.difficulty, 0, _bots_pick.item_count - 1))

## One player's line in fixed columns (a long name is cut, never the line pushed wide).
func _player_row(cells: Array, me: bool, noted: bool) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	var widths := [212, 104, 138, 62]
	for k in cells.size():
		var l := _label(String(cells[k]), 18, Defs.GOLD if noted and k == 2 else (Defs.LIGHT if me else Defs.SOFT), Ui.bold() if me else null)
		l.custom_minimum_size = Vector2(widths[k], 0)
		l.clip_text = true
		l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		if k == 3:
			l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		row.add_child(l)
	return row

func _host_name() -> String:
	for p: Dictionary in net.roster():
		if int(p["peer"]) == 1:
			return String(p["name"])
	return "the host"

static func _count(rows: Array, team: int) -> int:
	var n := 0
	for p: Dictionary in rows:
		if int(p["team"]) == team:
			n += 1
	return n

static func _me(rows: Array) -> Dictionary:
	for p: Dictionary in rows:
		if bool(p["me"]):
			return p
	return {}

static func _taken(rows: Array, h: int) -> bool:
	for p: Dictionary in rows:
		if int(p["hero"]) == h and not bool(p["me"]):
			return true
	return false

func _my_team() -> int:
	var me := _me(net.roster())
	return int(me.get("team", 0))

# ------------------------------------------------------------------ actions

func _host() -> void:
	_click()
	Settings.online_name = Net._clean_name(name_edit.text if name_edit else Settings.online_name)
	Settings.save_settings()
	var err := net.host(Settings.online_port, Settings.online_name)
	if err != OK:
		_status.text = "Couldn't open port %d (error %d): is another Eclipse already hosting on this machine?" % [Settings.online_port, err]
		return
	show_page(Page.ROOM)

func _join() -> void:
	_click()
	var address := ip_edit.text.strip_edges()
	var p := int(port_edit.text) if port_edit.text.strip_edges().is_valid_int() else Net.PORT
	if address == "":
		_status.text = "Type the host's address: their Tailscale address (100.x.y.z), or their local address on the same Wi-Fi"
		return
	if p < 1024 or p > 65535:
		_status.text = "The port is a number from 1024 to 65535 (Eclipse uses %d)" % Net.PORT
		return
	Settings.online_ip = address
	Settings.online_port = p
	Settings.save_settings()
	var err := net.join(address, p, Settings.online_name, Net.saved_token(address, p))
	_status.text = "Connecting to %s:%d..." % [address, p] if err == OK else "Couldn't start connecting (error %d)" % err

func _on_welcome() -> void:
	_status.text = ""
	show_page(Page.ROOM)

func _on_refused(reason: String) -> void:
	if page == Page.ROOM:
		show_page(Page.JOIN)
	_status.text = reason

func _on_ended(reason: String, _rejoin: bool) -> void:
	if page == Page.ROOM:
		show_page(Page.CHOICE if net.role == Net.Role.NONE else page)
		_status.text = reason

func _open_join() -> void:
	_click()
	Settings.online_name = Net._clean_name(name_edit.text if name_edit else Settings.online_name)
	show_page(Page.JOIN)

func _pick_hero(idx: int) -> void:
	_click()
	net.pick(_my_team(), _hero_pick.get_item_id(idx))

func _pick_bots(idx: int) -> void:
	_click()
	net.set_difficulty(idx)

func _pick_team(team: int) -> void:
	_click()
	var me := _me(net.roster())
	net.pick(team, int(me.get("hero", 0)))
	if team != int(me.get("team", 0)) and _count(net.roster(), team) >= Net.TEAM_SIZE:
		_status.text = "%s is full: you swap as soon as someone there picks %s too" % [Defs.TEAM_NAME[team], Defs.TEAM_NAME[1 - team]]
	else:
		_status.text = ""

func _start_match() -> void:
	_click()
	var away := net.away_names()
	if not away.is_empty() and not _start_anyway:
		_start_anyway = true
		_status.text = "%s: still looking at the last match's results. Press Start again to go without waiting." % Net.few(away)
		return
	var why := net.start_match()
	if why != "":
		_status.text = why

func _click() -> void:
	if audio:
		audio.ui("ui_click")

# ------------------------------------------------------------------ look

func _label(text: String, size: int, color: Color, font: Font = null) -> Label:
	var l := Label.new()
	l.text = text
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", color)
	if font != null:
		l.add_theme_font_override("font", font)
	return l

func _button(text: String, on_press: Callable, size: Vector2, main := false) -> Button:
	var b := Button.new()
	b.text = text
	b.custom_minimum_size = size
	b.pressed.connect(on_press)
	if main:
		b.add_theme_stylebox_override("normal", _box(Defs.GOLD_DEEP.darkened(0.3), Defs.GOLD, 2))
		b.add_theme_stylebox_override("hover", _box(Defs.GOLD_DEEP.darkened(0.08), Defs.GOLD, 2))
		b.add_theme_font_override("font", Ui.display())
		b.add_theme_font_size_override("font_size", 27)
	return b

static func _box(fill: Color, border: Color, width: int, radius := 6, margin := 14.0) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = fill
	sb.border_color = border
	sb.set_border_width_all(width)
	sb.set_corner_radius_all(radius)
	sb.content_margin_left = margin
	sb.content_margin_right = margin
	sb.content_margin_top = margin * 0.5
	sb.content_margin_bottom = margin * 0.5
	return sb

## The lobby's look: the HUD's ink panels with gold edges, its fonts.
static func make_theme() -> Theme:
	var t := Theme.new()
	t.default_font = Ui.body()
	t.default_font_size = 20
	var panel := _box(Color(Defs.INK, 0.95), Defs.GOLD, 2, 8, 36.0)
	panel.content_margin_top = 28
	panel.content_margin_bottom = 24
	t.set_stylebox("panel", "PanelContainer", panel)
	for kind in ["Button", "OptionButton"]:
		t.set_stylebox("normal", kind, _box(Defs.SLATE, Color(Defs.GOLD, 0.5), 2))
		t.set_stylebox("hover", kind, _box(Defs.SLATE_HI, Defs.GOLD, 2))
		t.set_stylebox("pressed", kind, _box(Defs.GOLD_DEEP.darkened(0.45), Defs.GOLD, 2))
		t.set_stylebox("hover_pressed", kind, _box(Defs.GOLD_DEEP.darkened(0.3), Defs.GOLD, 2))
		t.set_stylebox("disabled", kind, _box(Color(Defs.SLATE, 0.6), Color(Defs.SOFT, 0.3), 1))
		t.set_stylebox("focus", kind, _box(Color(0, 0, 0, 0), Color(Defs.GOLD, 0.8), 2))
		t.set_font("font", kind, Ui.bold())
		t.set_font_size("font_size", kind, 21)
		t.set_color("font_color", kind, Defs.LIGHT)
		t.set_color("font_hover_color", kind, Color.WHITE)
		t.set_color("font_pressed_color", kind, Defs.GOLD)
		t.set_color("font_hover_pressed_color", kind, Defs.GOLD)
		t.set_color("font_disabled_color", kind, Color(Defs.SOFT, 0.5))
	t.set_stylebox("normal", "LineEdit", _box(Color(0.02, 0.04, 0.06, 0.96), Color(Defs.SOFT, 0.45), 2))
	t.set_stylebox("focus", "LineEdit", _box(Color(0, 0, 0, 0), Defs.GOLD, 2))
	t.set_color("font_color", "LineEdit", Defs.LIGHT)
	t.set_color("font_placeholder_color", "LineEdit", Color(Defs.SOFT, 0.6))
	t.set_color("caret_color", "LineEdit", Defs.GOLD)
	t.set_font_size("font_size", "LineEdit", 22)
	t.set_color("font_color", "Label", Defs.LIGHT)
	t.set_stylebox("panel", "PopupMenu", _box(Defs.INK, Defs.GOLD, 2, 6, 8.0))
	t.set_stylebox("hover", "PopupMenu", _box(Defs.SLATE_HI, Color(0, 0, 0, 0), 0, 4, 8.0))
	t.set_color("font_color", "PopupMenu", Defs.LIGHT)
	t.set_color("font_hover_color", "PopupMenu", Color.WHITE)
	t.set_color("font_disabled_color", "PopupMenu", Color(Defs.SOFT, 0.45))
	t.set_font_size("font_size", "PopupMenu", 20)
	return t
