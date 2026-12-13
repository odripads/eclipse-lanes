// Shared body of the river shaders: depth-tinted (darkest along the river's winding deepest
// line), with flowing ripples, lapping shore foam and sun glints. water.gdshader (high quality) defines REFRACT and refracts the screen behind the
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
// MapGen's aux map (alpha: nearness to the river's deepest line), over the terrain square
uniform sampler2D aux : filter_linear, repeat_disable;
uniform vec2 aux_origin = vec2(0.0);
uniform float aux_size = 1.0;
// Muted, earthy river: green-grey shallows into deep slate teal, so the water frames the
// lanes instead of outshining the units. Foam stays a thin, broken line at the banks.
uniform vec3 shallow : source_color = vec3(0.32, 0.53, 0.5);
uniform vec3 middle : source_color = vec3(0.12, 0.34, 0.37);
uniform vec3 deep : source_color = vec3(0.04, 0.15, 0.2);
uniform vec3 foam_color : source_color = vec3(0.74, 0.78, 0.74);
uniform vec2 flow = vec2(0.036, 0.036);
uniform float clarity = 0.45;
// Strength of the lapping lines and drifting flecks (the bank line itself always shows).
uniform float lapping = 0.35;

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

	// colour depth: the water's real depth, deepened along the deepest line (scaled, so the
	// thin water at banks, stones and wading legs stays thin and bright)
	float line = texture(aux, (wpos.xz - aux_origin) / aux_size).a;
	float t = 1.0 - exp(-thick * (2.0 + 2.6 * line));
	vec3 body = mix(shallow, middle, smoothstep(0.0, 0.55, t));
	body = mix(body, deep, smoothstep(0.5, 1.0, t));
	float transmit = clarity * (1.0 - t * 0.85);

	float fn = texture(foam_noise, p * 0.35 + TIME * flow * 2.0).r;
	float fn2 = texture(foam_noise, p * 0.9 - TIME * flow).r;
	// a soft line where the water meets banks, stones and legs, broken by the noise
	float foam = (1.0 - smoothstep(0.015, 0.04 + 0.04 * fn, thick)) * smoothstep(0.25, 0.6, fn + 0.2);
	// and two lines lapping out from it and fading, half a cycle apart, in broken pieces
	for (int k = 0; k < 2; k++) {
		float ph = fract(TIME * 0.21 + float(k) * 0.5 + fn * 0.3);
		float ring = 0.05 + 0.2 * ph;
		float lap = 1.0 - smoothstep(0.012, 0.03, abs(thick - ring));
		foam = max(foam, lap * (1.0 - ph) * smoothstep(0.3, 0.55, fn2 + 0.25 * (1.0 - ph)) * lapping);
	}
	foam += smoothstep(0.82, 0.95, fn2) * 0.12 * lapping * (1.0 - t);
	foam = clamp(foam, 0.0, 0.85);

	// a little rougher than glass: sun glints spread into a soft sheen
	ROUGHNESS = mix(0.14, 0.6, foam);
	METALLIC = 0.0;
	SPECULAR = 0.5;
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
