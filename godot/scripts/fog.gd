class_name Fog
extends Node3D
## Fog of war: darkens the ground, trees and props the player's team can't see.
##
## The sim keeps each team's sight on a 64-unit grid (`SimBridge.vision_fog_la8()`, updated
## every 0.2 s of match time). This node reads it a few times a second into a small LA8
## texture and draws one full-screen pass that rebuilds each pixel's ground position from
## the depth buffer and darkens it by the fog there, blending from the previous grid to
## the new one so the fog's edge glides instead of stepping. Enemies in the fog are not
## drawn at all (F_HIDDEN); the HUD's minimap shades the same texture (`minimap()`).
##
## Cost: one quad and a few texture taps per pixel on the GPU, and on the CPU a 11 KB
## copy and a texture update five times a second (no per-cell script work). The pass is
## added while the match loads, so its pipeline compiles behind the loading card.

## Sim seconds between grid reads (the sim's own sight period).
const PERIOD := 0.2
## Fog darkness (alpha) on the 3D view and on the minimap. The 3D pass blends in linear
## light before the filmic tonemapper, so 0.8 reads as about half brightness on screen.
const STRENGTH := 0.8
const MINIMAP_ALPHA := 0.68

static var current: Fog

var battle: Battle
var _n := 75
var _img: Image
var _bytes: PackedByteArray
var _old: ImageTexture
var _new: ImageTexture
var _mat: ShaderMaterial
var _read_at := -1.0
var _blend := 1.0

## The fog for `b`'s match (add it as a child of the battle).
static func make(b: Battle) -> Fog:
	var f := Fog.new()
	f.battle = b
	f.name = "Fog"
	return f

func _ready() -> void:
	current = self
	_n = SimBridge.vision_size()
	_bytes = battle.bridge.vision_fog_la8()
	_img = Image.create_from_data(_n, _n, false, Image.FORMAT_LA8, _bytes)
	_old = ImageTexture.create_from_image(_img)
	_new = ImageTexture.create_from_image(_img)
	_read_at = battle.bridge.time()
	_mat = ShaderMaterial.new()
	_mat.shader = _shader()
	_mat.render_priority = Material.RENDER_PRIORITY_MAX
	_mat.set_shader_parameter("fog_old", _old)
	_mat.set_shader_parameter("fog_new", _new)
	_mat.set_shader_parameter("map_size", Defs.SIZE * Defs.S)
	_mat.set_shader_parameter("cells", float(_n))
	_mat.set_shader_parameter("strength", STRENGTH)
	_mat.set_shader_parameter("blend", 1.0)
	_mat.set_shader_parameter("soft_edge", 0.0 if battle.world.quality == "low" else 1.0)
	var quad := QuadMesh.new()
	quad.size = Vector2(2, 2)
	var mi := MeshInstance3D.new()
	mi.mesh = quad
	mi.material_override = _mat
	mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	mi.extra_cull_margin = 16384.0
	mi.custom_aabb = AABB(Vector3(-1e4, -1e4, -1e4), Vector3(2e4, 2e4, 2e4))
	add_child(mi)

func _exit_tree() -> void:
	if current == self:
		current = null

func _process(dt: float) -> void:
	if battle == null or not battle.bridge.has_match():
		return
	var t0 := Perf.start()
	var t := battle.bridge.time()
	if t - _read_at >= PERIOD or t < _read_at:
		_read_at = t
		var fresh := battle.bridge.vision_fog_la8()
		if fresh != _bytes:
			# the grid just shown becomes the old one; the fresh grid fades in over a period
			_old.update(_img)
			_bytes = fresh
			_img.set_data(_n, _n, false, Image.FORMAT_LA8, _bytes)
			_new.update(_img)
			_blend = 0.0
			_mat.set_shader_parameter("blend", 0.0)
	if _blend < 1.0:
		_blend = minf(1.0, _blend + dt / PERIOD)
		_mat.set_shader_parameter("blend", _blend)
	Perf.add_since("fog", t0)

## Snap the fog mask to the sim's sight grid now (used after scripted time jumps).
func sync() -> void:
	if battle == null or not battle.bridge.has_match():
		return
	_read_at = battle.bridge.time()
	_bytes = battle.bridge.vision_fog_la8()
	_img.set_data(_n, _n, false, Image.FORMAT_LA8, _bytes)
	_old.update(_img)
	_new.update(_img)
	_blend = 1.0
	_mat.set_shader_parameter("blend", 1.0)

func apply_quality(q: String) -> void:
	if _mat:
		_mat.set_shader_parameter("soft_edge", 0.0 if q == "low" else 1.0)

## Shade the minimap rectangle `r` of canvas item `ci` with the fog (one call from the
## HUD's minimap draw, after the map image and before the unit dots).
static func minimap(ci: CanvasItem, r: Rect2) -> void:
	if current != null and is_instance_valid(current) and current._new != null:
		ci.draw_texture_rect(current._new, r, false, Color(1, 1, 1, MINIMAP_ALPHA))

static func _shader() -> Shader:
	var s := Shader.new()
	s.code = """
shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, depth_test_disabled, blend_mix, fog_disabled, shadows_disabled;

uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
uniform sampler2D fog_old : filter_linear, repeat_disable;
uniform sampler2D fog_new : filter_linear, repeat_disable;
uniform float blend = 1.0;
uniform float soft_edge = 1.0;
uniform float map_size = 96.0;
uniform float cells = 75.0;
uniform float strength = 0.8;
uniform vec3 tint : source_color = vec3(0.03, 0.05, 0.09);

void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
}

// four taps half a cell apart: a soft edge a cell wide (or 1 bilinear tap on Low)
float fog(sampler2D t, vec2 uv) {
	if (soft_edge < 0.5) {
		return texture(t, uv).a;
	}
	float h = 0.5 / cells;
	return 0.25 * (texture(t, uv + vec2(h, h)).a + texture(t, uv + vec2(-h, h)).a
		+ texture(t, uv + vec2(h, -h)).a + texture(t, uv + vec2(-h, -h)).a);
}

void fragment() {
	float depth = texture(depth_tex, SCREEN_UV).r;
	// reverse-Z: 0 is the far plane, so the sky is never fogged
	if (depth <= 0.0) { discard; }
	vec4 view = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, depth, 1.0);
	view.xyz /= view.w;
	vec3 world = (INV_VIEW_MATRIX * vec4(view.xyz, 1.0)).xyz;
	// past the playable square the rim hills take the edge cells' fog
	vec2 uv = clamp(world.xz / map_size, vec2(0.0), vec2(1.0));
	float f = blend >= 0.999 ? fog(fog_new, uv) : mix(fog(fog_old, uv), fog(fog_new, uv), blend);
	ALBEDO = tint;
	ALPHA = f * strength;
}
"""
	return s
