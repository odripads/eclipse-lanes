// Trees: vertex-coloured painted canopies with wind sway, leafy breakup and soft backlight.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert_wrap, specular_schlick_ggx;

uniform sampler2D leaf_noise : filter_linear_mipmap, repeat_enable;
uniform float wind = 1.0;
uniform vec3 tint : source_color = vec3(1.0);
// Local heights where the sway starts and the leafy canopy shading begins (trees 1.2 / 2.0,
// shrubs near the ground).
uniform float sway_from = 1.2;
uniform float canopy_from = 2.0;

varying float hue;
varying vec3 lpos;

void vertex() {
	vec3 origin = MODEL_MATRIX[3].xyz;
	float phase = dot(origin.xz, vec2(0.37, 0.23));
	float h = max(VERTEX.y - sway_from, 0.0);
	float sway = sin(TIME * 1.1 + phase) * 0.6 + sin(TIME * 2.3 + phase * 1.7) * 0.25;
	float k = h * h * 0.006 * wind;
	VERTEX.x += sway * k;
	VERTEX.z += sway * k * 0.6;
	// leaf flutter on the canopy
	VERTEX += NORMAL * sin(TIME * 4.0 + phase + VERTEX.y * 3.0) * 0.02 * step(canopy_from - 0.5, VERTEX.y);
	hue = INSTANCE_CUSTOM.r;
	lpos = VERTEX;
}

void fragment() {
	vec3 c = COLOR.rgb;
	float leaf = texture(leaf_noise, lpos.xz * 0.35 + lpos.y * 0.21).r;
	float canopy = step(canopy_from, lpos.y);
	c *= mix(1.0, 0.78 + 0.45 * leaf, canopy);
	// per-tree hue variety: autumn-gold or deeper green
	c = mix(c, c * vec3(1.25, 1.05, 0.6), clamp(hue - 0.75, 0.0, 1.0) * 2.0 * canopy);
	c = mix(c, c * vec3(0.8, 0.95, 0.9), clamp(0.25 - hue, 0.0, 1.0) * 2.0 * canopy);
	ALBEDO = c * tint;
	ROUGHNESS = 0.85;
	SPECULAR = 0.2;
	BACKLIGHT = vec3(0.25, 0.32, 0.1) * canopy;
}
