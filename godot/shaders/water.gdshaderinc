// Shared body of the river shaders: depth-tinted, with flowing ripples, shore foam and sun
// glints. water.gdshader (high quality) defines REFRACT and refracts the screen behind the
// water; water_clear.gdshader (balanced) blends with alpha instead, letting the pebble bed
// show through shallow water, and doesn't sample the screen, so the renderer skips the
// screen copy.
uniform sampler2D depth_tex : hint_depth_texture, filter_linear;
#ifdef REFRACT
uniform sampler2D screen_tex : hint_screen_texture, filter_linear;
#endif
uniform sampler2D ripple_a : hint_normal, filter_linear_mipmap, repeat_enable;
uniform sampler2D ripple_b : hint_normal, filter_linear_mipmap, repeat_enable;
uniform sampler2D foam_noise : filter_linear_mipmap, repeat_enable;
uniform vec3 shallow : source_color = vec3(0.32, 0.78, 0.74);
uniform vec3 deep : source_color = vec3(0.04, 0.28, 0.36);
uniform vec3 foam_color : source_color = vec3(0.92, 0.98, 0.95);
uniform vec2 flow = vec2(0.045, 0.045);
uniform float clarity = 0.55;

varying vec3 wpos;

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 p = wpos.xz;
	vec3 na = texture(ripple_a, p * 0.09 + TIME * flow).rgb;
	vec3 nb = texture(ripple_b, p * 0.15 - TIME * flow * vec2(0.6, 1.1)).rgb;
	vec3 nrm = normalize(mix(na, nb, 0.5) * 2.0 - 1.0);
	NORMAL_MAP = mix(na, nb, 0.5);
	NORMAL_MAP_DEPTH = 0.55;

	float raw = texture(depth_tex, SCREEN_UV).r;
	vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, raw, 1.0);
	float scene_d = -v.z / v.w;
	float surf_d = -VERTEX.z;
	float thick = max(scene_d - surf_d, 0.0);

#ifdef REFRACT
	vec3 refr = vec3(0.0);
	{
		vec2 off = nrm.xy * 0.025 * clamp(thick * 3.0, 0.0, 1.0);
		float raw2 = texture(depth_tex, SCREEN_UV + off).r;
		vec4 v2 = INV_PROJECTION_MATRIX * vec4((SCREEN_UV + off) * 2.0 - 1.0, raw2, 1.0);
		if (-v2.z / v2.w < surf_d) {
			off = vec2(0.0);
		}
		refr = textureLod(screen_tex, SCREEN_UV + off, 0.0).rgb;
	}
#endif

	float t = 1.0 - exp(-thick * 2.2);
	vec3 body = mix(shallow, deep, smoothstep(0.0, 1.0, t));
	float transmit = clarity * (1.0 - t * 0.85);

	float fn = texture(foam_noise, p * 0.35 + TIME * flow * 2.0).r;
	float fn2 = texture(foam_noise, p * 0.9 - TIME * flow).r;
	float shore = 1.0 - smoothstep(0.0, 0.22, thick);
	float foam = smoothstep(0.45, 0.7, fn * shore + shore * 0.5) * shore;
	foam += smoothstep(0.78, 0.92, fn2) * 0.12 * (1.0 - t);
	foam = clamp(foam, 0.0, 1.0);

	ROUGHNESS = mix(0.05, 0.6, foam);
	METALLIC = 0.0;
	SPECULAR = 0.65;
#ifdef REFRACT
	ALBEDO = mix(body * (1.0 - transmit), foam_color, foam);
	EMISSION = refr * body * 1.6 * transmit * (1.0 - foam);
	// opaque body (the see-through part is the refracted emission); soft waterline
	ALPHA = smoothstep(0.0, 0.05, thick);
#else
	ALBEDO = mix(body, foam_color, foam);
	ALPHA = smoothstep(0.0, 0.05, thick) * mix(1.0 - transmit * 0.85, 1.0, foam);
#endif
}
