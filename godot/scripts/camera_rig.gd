class_name CameraRig
extends Node3D
## Classic RTS camera: fixed yaw, ~56° pitch, a narrow zoom band. Edge pan, arrow keys,
## middle-drag (or Shift + left drag), wheel zoom anchored at the cursor, F1 to centre
## on the hero (held, it follows the hero until let go), minimap jumps, and a small
## trauma-based shake.
##
## Framing, as in the classic lane-battle games: at the default zoom you see a full cast
## range (650+ sim units) all round the hero, clear of the HUD, at 16:9 and 16:10.
## Vertical FOV 50°, 33 m from the focus at zoom 1.0, pitch 53° (close) to 59° (far);
## the hero follows 200 units north of the focus, so the deeper south side (which
## perspective stretches) clears the bottom console. tools/probe.gd checks this.

const FOV := 50.0
const DIST := 33.0
const ZMIN := 0.8
const ZMAX := 1.25
## The follow focus sits this far south of the hero (sim units at zoom 1), and further
## south at minimum zoom so a target 650 south still clears the bottom console.
const FOLLOW_OFFSET := 200.0
const FOLLOW_OFFSET_CLOSE := 270.0
## Scenic ground the viewport may show beyond the playable square, in sim units.
const CAMERA_MARGIN := 120.0
const PAN_SPEED := 1350.0        # sim units per second at zoom 1
const EDGE := 10.0               # px from the window border that pans
## Topmost strip reserved for north edge-pan over the top bar (outside modals/drags).
const TOP_EDGE_OVERRIDE := 4.0
const EDGE_PAN_DEFAULT := true

var cam: Camera3D
var world: World
var focus := Vector2(1200, 3600) # sim units
var zoom := 1.0
var zoom_goal := 1.0
var follow := true
## F1 held (`hero_key`): the camera follows the hero until the key is let go.
var held := false
var locked := false              # input disabled (menus, shots)
var edge_pan := EDGE_PAN_DEFAULT
var pan_speed_scale := 1.0
var _focus_h := 0.0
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
	apply_settings()
	_focus_h = world.height(focus.x, focus.y)

func apply_settings() -> void:
	edge_pan = Settings.get_edge_pan()
	pan_speed_scale = Settings.get_pan_speed()

func shake(amount: float) -> void:
	_trauma = minf(_trauma + amount, 1.0)

## Only a nearby impact inside the current camera frustum can disturb the view.
func shake_at(at: Vector3, amount: float) -> void:
	var pos := Vector2(at.x, at.z) / Defs.S
	if focus.distance_squared_to(pos) < 1400.0 * 1400.0 and cam.is_position_in_frustum(at):
		shake(amount)

func pitch() -> float:
	return pitch_at(zoom)

## A touch steeper when zoomed out, flatter when close, as in classic RTS cameras.
static func pitch_at(z: float) -> float:
	return deg_to_rad(lerpf(53.0, 59.0, inverse_lerp(ZMIN, ZMAX, z)))

## The camera looking at `target` (metres) from the rig's distance and pitch at zoom `z`.
static func view_at(target: Vector3, z: float) -> Transform3D:
	var p := pitch_at(z)
	var pos := target + Vector3(0, sin(p), cos(p)) * DIST * z
	return Transform3D(Basis(), pos).looking_at(target, Vector3.UP)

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
		if edge_pan and focused and inside and border != Vector2.ZERO and not ui_blocks_edge:
			pan += border
		var dragging := Input.is_mouse_button_pressed(MOUSE_BUTTON_MIDDLE) or \
			(Input.is_key_pressed(KEY_SHIFT) and Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) and not ui_blocks_edge)
		if dragging and not held:
			if _drag_last.x >= 0.0 and _drag_last != m:
				var a := ground_at(_drag_last)
				var b := ground_at(m)
				focus += Vector2(a.x - b.x, a.z - b.z) / Defs.S
				follow = false
			_drag_last = m
		else:
			_drag_last = Vector2(-1, -1)
			if pan != Vector2.ZERO and not held:
				focus += pan.normalized() * PAN_SPEED * pan_speed_scale * zoom * dt
				follow = false
	var old := zoom
	zoom = lerpf(zoom, zoom_goal, 1.0 - exp(-12.0 * dt))
	if absf(old - zoom) > 0.0001 and not (follow or held) and not locked:
		# keep the ground point under the cursor in place while zooming
		var before := ground_at(m)
		_place()
		var after := ground_at(m)
		focus += Vector2(before.x - after.x, before.z - after.z) / Defs.S
	if (follow or held) and hero_alive:
		var want := _follow_point(hero)
		if want.distance_to(focus) > 1400.0:
			focus = want
		else:
			focus = focus.lerp(want, 1.0 - exp(-8.0 * dt))
	_clamp()
	_focus_h = lerpf(_focus_h, world.height(focus.x, focus.y), 1.0 - exp(-5.0 * dt))
	_trauma = maxf(_trauma - dt * 1.6, 0.0)
	_place()

## F1 pressed (`down`) or let go: a press centres on the hero at once, and while the key
## stays down the camera follows it (panning can't pull away); letting go leaves the
## camera where it is. Key repeats are ignored.
func hero_key(down: bool, hero: Vector2) -> void:
	if down and not held:
		focus = _follow_point(hero)
		_clamp()
		_focus_h = world.height(focus.x, focus.y)
		_place()
	held = down

func _notification(what: int) -> void:
	# a key let go while the window was in the background never reports its release
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT:
		held = false

func wheel(dir: float) -> void:
	zoom_goal = clampf(zoom_goal - dir * 0.06, ZMIN, ZMAX)

## The hero sits above screen centre so the bottom console never covers its south side.
func _follow_point(hero: Vector2) -> Vector2:
	return follow_point(hero, zoom)

static func follow_point(hero: Vector2, z: float) -> Vector2:
	var off := lerpf(FOLLOW_OFFSET_CLOSE, FOLLOW_OFFSET, clampf(inverse_lerp(ZMIN, 1.0, z), 0.0, 1.0)) if z < 1.0 else FOLLOW_OFFSET * z
	return hero + Vector2(0, off)

## Screen-corner rays intersected with the focus plane, as a rectangle relative to the
## focus in sim units. Unlike a fixed focus clamp this accounts for zoom and aspect ratio.
static func footprint(z: float, aspect: float) -> Rect2:
	var xf := view_at(Vector3.ZERO, z)
	var hy := tan(deg_to_rad(FOV) * 0.5)
	var hx := hy * aspect
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for ndc in [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]:
		var d := xf.basis * Vector3(ndc.x * hx, ndc.y * hy, -1.0)
		var t := xf.origin.y / maxf(-d.y, 0.0001)
		var g := xf.origin + d * t
		var p := Vector2(g.x, g.z) / Defs.S
		lo = lo.min(p)
		hi = hi.max(p)
	return Rect2(lo, hi - lo)

static func clamp_focus(p: Vector2, _z: float, _aspect: float) -> Vector2:
	return p.clamp(Vector2.ONE * -CAMERA_MARGIN, Vector2.ONE * (Defs.SIZE + CAMERA_MARGIN))

func _clamp() -> void:
	var size := get_viewport().get_visible_rect().size
	focus = clamp_focus(focus, zoom, size.x / maxf(size.y, 1.0))

func _place() -> void:
	var target := Vector3(focus.x * Defs.S, _focus_h, focus.y * Defs.S)
	var xf := view_at(target, zoom)
	if _trauma > 0.0:
		var s := _trauma * _trauma * 0.35
		var pos := xf.origin + Vector3(sin(_t * 47.0) * s, sin(_t * 61.0 + 1.3) * s * 0.6, cos(_t * 53.0) * s)
		xf = Transform3D(Basis(), pos).looking_at(target, Vector3.UP)
	cam.global_transform = xf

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
