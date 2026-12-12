// Grass tufts and flowers: wind sway, fade toward the ground colour at the base.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_disabled, diffuse_lambert_wrap, specular_disabled, shadows_disabled;

uniform float wind = 1.0;
uniform vec3 tint : source_color = vec3(1.0);

void vertex() {
	vec3 origin = MODEL_MATRIX[3].xyz;
	float phase = dot(origin.xz, vec2(0.71, 0.43));
	float h = max(VERTEX.y, 0.0);
	float sway = sin(TIME * 1.7 + phase) * 0.7 + sin(TIME * 3.1 + phase * 2.3) * 0.3;
	VERTEX.x += sway * h * h * 0.35 * wind;
	VERTEX.z += sway * h * h * 0.2 * wind;
	NORMAL = vec3(0.0, 1.0, 0.0);
}

void fragment() {
	ALBEDO = COLOR.rgb * tint;
	ROUGHNESS = 0.9;
	BACKLIGHT = vec3(0.2, 0.25, 0.08);
}
