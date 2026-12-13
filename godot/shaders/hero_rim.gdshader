shader_type spatial;
render_mode unshaded, blend_mix, depth_draw_never, cull_front, shadows_disabled;

uniform vec4 rim_color : source_color = vec4(0.3, 0.9, 0.8, 0.7);
uniform float width = 0.035;

void vertex() {
	VERTEX += NORMAL * width;
}

void fragment() {
	float rim = pow(1.0 - abs(dot(normalize(NORMAL), normalize(VIEW))), 1.5);
	ALBEDO = rim_color.rgb;
	ALPHA = rim_color.a * (0.45 + 0.55 * rim);
}
