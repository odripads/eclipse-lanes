// Solid spell matter (ice, stone, leaves, steel, bone): vertex-painted low-poly pieces, lit
// like the units, opaque, moved by fx_motion. One shader and one vertex layout for them all,
// so nothing new compiles when a spell is first cast.
shader_type spatial;
render_mode skip_vertex_transform, cull_disabled, diffuse_lambert_wrap, specular_schlick_ggx;
#include "res://shaders/fx_motion.gdshaderinc"

varying vec3 wn;

void vertex() {
	vec3 v = VERTEX;
	vec3 n = NORMAL;
	fx_move(v, n, MODEL_MATRIX, INSTANCE_CUSTOM);
	wn = n;
	VERTEX = (VIEW_MATRIX * vec4(v, 1.0)).xyz;
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
}

void fragment() {
	vec3 n = normalize(wn) * (FRONT_FACING ? 1.0 : -1.0);
	// the painted top light the units have: crowns light, undersides cool and dark
	vec3 c = COLOR.rgb * mix(u_tint2.rgb, u_tint.rgb, smoothstep(-0.2, 0.8, n.y * 0.6 + 0.4));
	float rim = pow(1.0 - abs(dot(NORMAL, VIEW)), 3.0);
	ALBEDO = c;
	ROUGHNESS = 0.62;
	SPECULAR = 0.35;
	// COLOR.a < 1 marks the parts that glow
	EMISSION = c * (u_glow + (1.0 - COLOR.a) * 3.0) + u_tint.rgb * rim * 0.12;
}
