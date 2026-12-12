class_name CameraRig
extends Node3D
## Classic RTS camera: fixed yaw, ~57° pitch, a narrow zoom band. Edge pan, arrow keys,
## middle-drag (or Shift + left drag), wheel zoom anchored at the cursor, Space to
## re-centre and follow the hero, minimap jumps, and a small trauma-based shake.
##
## Framing: vertical FOV 40°, 26 m from the focus at zoom 1.0, so about 33 m of ground
## (1650 sim units) spans the screen width at the focus: a 550 range is ~1/3 of it.

const FOV := 40.0
const DIST := 26.0
const ZMIN := 0.8
const ZMAX := 1.3
const PAN_SPEED := 1350.0        # sim units per second at zoom 1
const EDGE := 10.0               # px from the window border that pans

var cam: Camera3D
var world: World
var focus := Vector2(1200, 3600) # sim units
var zoom := 1.0
var zoom_goal := 1.0
var follow := true
var locked := false              # input disabled (menus, shots)
var _focus_h := 0.0
var _edge_t := 0.0
var _drag_last := Vector2(-1, -1)
var _trauma := 0.0
var _t := 0.0

func setup(w: World) -> void:
	world = w
	cam = Camera3D.new()
	cam.fov = FOV
	cam.near = 0.5
	cam.far = 220.0
	cam.current = true
	add_child(cam)
	_focus_h = world.height(focus.x, focus.y)

func shake(amount: float) -> void:
	_trauma = minf(_trauma + amount, 1.0)

func pitch() -> float:
	# a touch steeper when zoomed out, flatter when close, as in classic RTS cameras
	return deg_to_rad(lerpf(54.0, 60.0, inverse_lerp(ZMIN, ZMAX, zoom)))

## Ground point (metres) under a viewport position.
func ground_at(screen: Vector2) -> Vector3:
	var o := cam.project_ray_origin(screen)
	var d := cam.project_ray_normal(screen)
	return world.ray_ground(o, d)

func sim_at(screen: Vector2) -> Vector2:
	var g := ground_at(screen)
	return Vector2(g.x / Defs.S, g.z / Defs.S)

func jump(p: Vector2, stop_follow := true) -> void:
	focus = p
	if stop_follow:
		follow = false
	_clamp()
	_focus_h = world.height(focus.x, focus.y)
	_place()

## Per frame. `hero` is the player's sim position, `hero_alive` gates follow.
func update(dt: float, hero: Vector2, hero_alive: bool, ui_blocks_edge: bool) -> void:
	_t += dt
	var vp := get_viewport()
	var size := vp.get_visible_rect().size
	var m := vp.get_mouse_position()
	if not locked:
		var pan := Vector2.ZERO
		if Input.is_key_pressed(KEY_LEFT): pan.x -= 1
		if Input.is_key_pressed(KEY_RIGHT): pan.x += 1
		if Input.is_key_pressed(KEY_UP): pan.y -= 1
		if Input.is_key_pressed(KEY_DOWN): pan.y += 1
		var inside := m.x >= 0 and m.y >= 0 and m.x <= size.x and m.y <= size.y
		var border := Vector2(
			-1.0 if m.x < EDGE else (1.0 if m.x > size.x - EDGE else 0.0),
			-1.0 if m.y < EDGE else (1.0 if m.y > size.y - EDGE else 0.0))
		var focused := DisplayServer.window_is_focused()
		if focused and inside and border != Vector2.ZERO and not ui_blocks_edge:
			_edge_t += dt
			if _edge_t > 0.12:
				pan += border
		else:
			_edge_t = 0.0
		var dragging := Input.is_mouse_button_pressed(MOUSE_BUTTON_MIDDLE) or \
			(Input.is_key_pressed(KEY_SHIFT) and Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) and not ui_blocks_edge)
		if dragging:
			if _drag_last.x >= 0.0 and _drag_last != m:
				var a := ground_at(_drag_last)
				var b := ground_at(m)
				focus += Vector2(a.x - b.x, a.z - b.z) / Defs.S
				follow = false
			_drag_last = m
		else:
			_drag_last = Vector2(-1, -1)
			if pan != Vector2.ZERO:
				focus += pan.normalized() * PAN_SPEED * zoom * dt
				follow = false
		if Input.is_key_pressed(KEY_SPACE):
			if not follow:
				focus = _follow_point(hero)
			follow = true
	var old := zoom
	zoom = lerpf(zoom, zoom_goal, 1.0 - exp(-12.0 * dt))
	if absf(old - zoom) > 0.0001 and not follow and not locked:
		# keep the ground point under the cursor in place while zooming
		var before := ground_at(m)
		_place()
		var after := ground_at(m)
		focus += Vector2(before.x - after.x, before.z - after.z) / Defs.S
	if follow and hero_alive:
		var want := _follow_point(hero)
		if want.distance_to(focus) > 1400.0:
			focus = want
		else:
			focus = focus.lerp(want, 1.0 - exp(-8.0 * dt))
	_clamp()
	_focus_h = lerpf(_focus_h, world.height(focus.x, focus.y), 1.0 - exp(-5.0 * dt))
	_trauma = maxf(_trauma - dt * 1.6, 0.0)
	_place()

func wheel(dir: float) -> void:
	zoom_goal = clampf(zoom_goal - dir * 0.06, ZMIN, ZMAX)

## The hero sits a little above screen centre so the bottom console never covers it.
func _follow_point(hero: Vector2) -> Vector2:
	return hero + Vector2(0, 110.0 * zoom)

func _clamp() -> void:
	focus.x = clampf(focus.x, 420.0, Defs.SIZE - 420.0)
	focus.y = clampf(focus.y, 260.0, Defs.SIZE + 120.0)

func _place() -> void:
	var p := pitch()
	var target := Vector3(focus.x * Defs.S, _focus_h, focus.y * Defs.S)
	var d := DIST * zoom
	var pos := target + Vector3(0, sin(p), cos(p)) * d
	if _trauma > 0.0:
		var s := _trauma * _trauma * 0.35
		pos += Vector3(sin(_t * 47.0) * s, sin(_t * 61.0 + 1.3) * s * 0.6, cos(_t * 53.0) * s)
	cam.global_transform = Transform3D(Basis(), pos).looking_at(target, Vector3.UP)

## Ground footprint of the screen corners, in sim units (minimap frame).
func frustum_quad() -> PackedVector2Array:
	var size := get_viewport().get_visible_rect().size
	var out := PackedVector2Array()
	for c in [Vector2(0, 0), Vector2(size.x, 0), Vector2(size.x, size.y), Vector2(0, size.y)]:
		var o := cam.project_ray_origin(c)
		var d := cam.project_ray_normal(c)
		# intersect with the plane at the focus height (cheap and stable for the frame)
		var t := (o.y - _focus_h) / maxf(-d.y, 0.05)
		var g := o + d * t
		out.append(Vector2(g.x / Defs.S, g.z / Defs.S))
	return out
