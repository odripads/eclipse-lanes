shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_back, shadows_disabled;
// Shield bubble: fresnel rim with drifting hex shimmer.
uniform vec4 tint : source_color = vec4(0.55, 0.85, 1.0, 1.0);

void fragment() {
	float fres = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 2.6);
	vec3 p = (INV_VIEW_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float band = 0.5 + 0.5 * sin(p.y * 9.0 - TIME * 3.0 + sin(p.x * 6.0 + p.z * 5.0));
	float a = fres * 0.9 + band * 0.08;
	ALBEDO = tint.rgb * a * 1.6;
	ALPHA = a;
}
