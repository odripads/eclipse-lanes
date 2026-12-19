// Boulders: triplanar painted rock with moss on top faces.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_burley, specular_schlick_ggx;

uniform sampler2D rock_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec3 rock_dark : source_color = vec3(0.26, 0.24, 0.22);
uniform vec3 rock_light : source_color = vec3(0.7, 0.66, 0.58);
uniform vec3 moss : source_color = vec3(0.3, 0.42, 0.14);
// Forged rocks and props (Forest.bake) carry their own painted colour and moss: the
// triplanar texture only adds grain.
uniform float baked = 0.0;

varying vec3 wpos;
varying vec3 wn;

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	float s = 0.45;
	if (baked > 0.5) {
		// Forged rocks/props already carry baked colour and moss; a single skewed planar tap
		// gives rock grain without 3-tap triplanar bandwidth.
		vec3 t = texture(rock_tex, wpos.xz * s + vec2(wpos.y * 0.28, -wpos.y * 0.22)).rgb;
		float l = dot(t, vec3(0.299, 0.587, 0.114));
		ALBEDO = COLOR.rgb * (1.3 + 1.1 * l);
	} else {
		vec3 w = pow(abs(wn), vec3(4.0));
		w /= w.x + w.y + w.z;
		vec3 t = texture(rock_tex, wpos.zy * s).rgb * w.x + texture(rock_tex, wpos.xz * s).rgb * w.y + texture(rock_tex, wpos.xy * s).rgb * w.z;
		float l = dot(t, vec3(0.299, 0.587, 0.114));
		vec3 c = mix(rock_dark, rock_light, smoothstep(0.1, 0.7, l)) * COLOR.rgb * 1.5;
		float m = smoothstep(0.55, 0.85, wn.y + (l - 0.5) * 0.4);
		ALBEDO = mix(c, moss * (0.7 + 0.6 * l), m);
	}
	ROUGHNESS = 0.9;
}
