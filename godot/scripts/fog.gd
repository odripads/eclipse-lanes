class_name Fog
extends Node3D
## Fog of war: darkens the ground, trees and props the player's team can't see.
##
## The sim keeps each team's sight on a 64-unit grid (`SimBridge.vision_fog_la8()`, updated
## every 0.2 s of match time). This node reads it a few times a second into a small LA8
## texture and draws one full-screen pass that rebuilds each pixel's ground position from
## the depth buffer and darkens it by the fog there, blending from the previous grid to
## the new one so the fog's edge glides instead of stepping. Each pixel is fogged by its
## own height tier (`SimBridge.tier_map()`, a 16-unit grid baked once): high ground counts
## as seen only where the team's eyes on high ground or its wards see (the grid's
## luminance), and is fogged darker, so a plateau no one of the team stands on reads as
## a dark rampart from below with its fog edge on the cliff line, not on the 64-unit
## cells; ground below a cliff ignores the cells whose centre is up on the plateau, and the
## cliff wall itself (steep and below the plateau's top) takes the fog of the ground below,
## so from below the wall stands in the light under a dark top. Enemies in the fog are not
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
## Fog darkness on unseen high ground.
const STRENGTH_HIGH := 0.87
## Texels a side of the tier map the pass reads (the sim's 16-unit tier grid).
const TIER_RES := 300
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
	_mat.set_shader_parameter("strength_high", STRENGTH_HIGH)
	_mat.set_shader_parameter("top", MapGen.tier_heights()[2])
	_mat.set_shader_parameter("tiers", ImageTexture.create_from_image(
		Image.create_from_data(TIER_RES, TIER_RES, false, Image.FORMAT_L8, SimBridge.tier_map(TIER_RES))))
	_mat.set_shader_parameter("blend", 1.0)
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

## Every preset keeps the four taps a pixel reads per grid: they carry the height tiers
## (the fog's edge on the cliff line, high ground seen only by high eyes), which a single
## bilinear tap on Low would lose.
func apply_quality(_q: String) -> void:
	pass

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
uniform float map_size = 96.0;
uniform float cells = 75.0;
uniform float strength = 0.8;
uniform float strength_high = 0.87;
uniform sampler2D tiers : filter_linear, repeat_disable;   // 0 river, 0.5 mid, 1 high
uniform float top = 1.92;   // the high ground's height (m)
uniform vec3 tint : source_color = vec3(0.03, 0.05, 0.09);

void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
}

// The fog at `uv` for ground of high-ness `hi` (0 below the cliffs, 1 on high ground),
// from the four cells round it, weighted bilinearly (a soft edge a cell wide). Ground
// below takes little from cells centred up on a plateau (`up`: their fog says nothing of
// the ground below), high ground counts as seen only where high eyes see (luminance).
float fog(sampler2D t, vec2 uv, float hi, vec4 up) {
	vec2 g = uv * cells - 0.5;
	vec2 i0 = floor(g);
	vec2 f = g - i0;
	vec4 w = vec4((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);
	vec4 a;
	vec4 l;
	for (int k = 0; k < 4; k++) {
		vec2 c = (i0 + vec2(float(k & 1), float(k >> 1)) + 0.5) / cells;
		vec4 s = texture(t, c);
		a[k] = s.a;
		l[k] = s.r;
	}
	vec4 wl = w * mix(vec4(1.0), vec4(0.12), up);
	float low = dot(wl, a) / max(dot(wl, vec4(1.0)), 1e-4);
	float high = dot(w, max(a, 1.0 - l));
	return mix(low, high, hi);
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
	float high = smoothstep(0.72, 0.95, texture(tiers, uv).r);
	// a cliff wall (steep, below the plateau's top) is fogged as the ground below it:
	// the ramps' walkable slope keeps the tier map's high-ness
	vec3 n = normalize(cross(dFdx(world), dFdy(world)));
	high *= smoothstep(0.55, 0.8, abs(n.y)) + smoothstep(top - 0.35, top - 0.1, world.y);
	high = min(high, 1.0);
	// which of the four cells round this pixel are centred on high ground
	vec2 i0 = floor(uv * cells - 0.5);
	vec4 up;
	for (int k = 0; k < 4; k++) {
		up[k] = step(0.75, texture(tiers, (i0 + vec2(float(k & 1), float(k >> 1)) + 0.5) / cells).r);
	}
	// once the fade is done only the fresh grid is read
	float f = blend >= 0.999 ? fog(fog_new, uv, high, up)
		: mix(fog(fog_old, uv, high, up), fog(fog_new, uv, high, up), blend);
	ALBEDO = tint;
	ALPHA = f * mix(strength, strength_high, high);
}
"""
	return s
