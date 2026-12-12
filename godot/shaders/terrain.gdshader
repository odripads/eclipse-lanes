// Battlefield ground: photo detail textures re-coloured through painted palettes and
// blended by the MapGen splat maps (lane dirt, river sand, cliff rock, base stone).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_burley, specular_schlick_ggx;

uniform sampler2D splat : filter_linear, repeat_disable;   // r dirt, g sand, b rock, a plaza
uniform sampler2D aux : filter_linear, repeat_disable;     // r forest shade, g meadow, b wet
uniform sampler2D macro_noise : filter_linear_mipmap, repeat_enable;
uniform sampler2D grass_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D grass_nrm : hint_normal, filter_linear_mipmap, repeat_enable;
uniform sampler2D dirt_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D dirt_nrm : hint_normal, filter_linear_mipmap, repeat_enable;
uniform sampler2D cliff_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D cliff_nrm : hint_normal, filter_linear_mipmap, repeat_enable;
uniform sampler2D plaza_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D plaza_nrm : hint_normal, filter_linear_mipmap, repeat_enable;
uniform sampler2D pebble_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D pebble_nrm : hint_normal, filter_linear_mipmap, repeat_enable;

uniform vec3 grass_dark : source_color = vec3(0.13, 0.25, 0.07);
uniform vec3 grass_mid : source_color = vec3(0.30, 0.47, 0.13);
uniform vec3 grass_light : source_color = vec3(0.56, 0.64, 0.22);
uniform vec3 meadow_tint : source_color = vec3(0.62, 0.62, 0.25);
uniform vec3 litter : source_color = vec3(0.24, 0.2, 0.09);
uniform vec3 dirt_dark : source_color = vec3(0.36, 0.25, 0.14);
uniform vec3 dirt_light : source_color = vec3(0.78, 0.62, 0.40);
uniform vec3 sand_tint : source_color = vec3(0.74, 0.66, 0.48);
uniform vec3 rock_dark : source_color = vec3(0.24, 0.21, 0.19);
uniform vec3 rock_light : source_color = vec3(0.66, 0.6, 0.5);
uniform vec3 plaza_tint : source_color = vec3(0.86, 0.82, 0.72);
uniform float water_level = -0.34;

varying vec3 wpos;
varying vec3 wnrm;

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

float luma(vec3 c) { return dot(c, vec3(0.299, 0.587, 0.114)); }

// two rotated scales of the same texture hide the tiling grid
vec3 detail(sampler2D t, vec2 p, float scale) {
	vec3 a = texture(t, p * scale).rgb;
	vec2 q = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8)) * p * scale * 0.37 + vec2(0.31, 0.17);
	vec3 b = texture(t, q).rgb;
	return mix(a, b, 0.35);
}

vec3 tri_detail(sampler2D t, vec3 p, vec3 n, float scale) {
	vec3 w = pow(abs(n), vec3(4.0));
	w /= (w.x + w.y + w.z);
	return texture(t, p.zy * scale).rgb * w.x + texture(t, p.xz * scale).rgb * w.y + texture(t, p.xy * scale).rgb * w.z;
}

// sharpen blend weights by a height-ish signal so edges look painted, not smeared
float hblend(float w, float h, float sharp) {
	return clamp((w - 0.5 + (h - 0.5) * 0.6) * sharp + 0.5, 0.0, 1.0);
}

void fragment() {
	vec2 p = wpos.xz;
	vec4 sp = texture(splat, UV);
	vec4 ax = texture(aux, UV);
	float macro = texture(macro_noise, p * 0.012).r;
	float macro2 = texture(macro_noise, p * 0.05 + vec2(0.3, 0.7)).r;

	// --- grass: luminance of the photo texture through a painted ramp
	float gl = luma(detail(grass_tex, p, 0.22));
	gl = smoothstep(0.08, 0.6, gl * (0.75 + 0.5 * macro2));
	vec3 grass = mix(grass_dark, grass_mid, smoothstep(0.0, 0.5, gl));
	grass = mix(grass, grass_light, smoothstep(0.5, 1.0, gl));
	grass = mix(grass, meadow_tint * (0.7 + 0.5 * gl), smoothstep(0.55, 0.95, ax.g) * 0.45);
	grass *= 0.85 + 0.3 * macro;
	// forest floor: shaded, leaf litter
	float shade = ax.r;
	grass = mix(grass, mix(litter, grass_dark, 0.4) * (0.7 + 0.6 * gl), smoothstep(0.15, 0.8, shade) * 0.7);

	// --- lane dirt
	vec3 dt = detail(dirt_tex, p, 0.2);
	float dl = luma(dt);
	vec3 dirt = mix(dirt_dark, dirt_light, smoothstep(0.15, 0.75, dl));
	dirt *= 0.9 + 0.2 * macro2;

	// --- river banks and bed
	vec3 pb = detail(pebble_tex, p, 0.35);
	float under = smoothstep(water_level + 0.08, water_level - 0.25, wpos.y);
	vec3 sand = mix(sand_tint * (0.75 + 0.45 * dl), pb * vec3(0.95, 0.92, 0.85) * 1.1, under);

	// --- cliff rock (triplanar)
	vec3 rk = tri_detail(cliff_tex, wpos, wnrm, 0.18);
	float rl = luma(rk);
	vec3 rock = mix(rock_dark, rock_light, smoothstep(0.1, 0.7, rl));
	rock = mix(rock, grass_dark * 1.3, smoothstep(0.75, 0.95, wnrm.y) * 0.5);

	// --- base stone
	vec3 pz = texture(plaza_tex, p * 0.28).rgb;
	vec3 plaza = pz * plaza_tint * 1.15;

	// --- blend
	float h_noise = macro2;
	vec3 col = grass;
	float wd = hblend(sp.r, 1.0 - dl * 0.6 + h_noise * 0.3, 3.0);
	col = mix(col, dirt, wd);
	float ws = hblend(sp.g, h_noise, 2.5);
	col = mix(col, sand, ws);
	float wpz = hblend(sp.a, luma(pz), 4.0);
	col = mix(col, plaza, wpz);
	float wr = hblend(sp.b, rl, 3.0);
	col = mix(col, rock, wr);

	// wet darkening at the shoreline
	float wet = smoothstep(water_level + 0.35, water_level, wpos.y) * ax.b;
	col *= 1.0 - 0.35 * wet;

	ALBEDO = col;
	ROUGHNESS = mix(0.92, 0.55, wet + wpz * 0.2);
	SPECULAR = 0.25;

	vec3 ng = texture(grass_nrm, p * 0.22).rgb;
	vec3 nd = texture(dirt_nrm, p * 0.2).rgb;
	vec3 np = texture(plaza_nrm, p * 0.28).rgb;
	vec3 nb = texture(pebble_nrm, p * 0.35).rgb;
	vec3 n = mix(ng, nd, wd);
	n = mix(n, nb, ws * under);
	n = mix(n, np, wpz);
	n = mix(n, vec3(0.5, 0.5, 1.0), wr * 0.6);
	NORMAL_MAP = n;
	NORMAL_MAP_DEPTH = 0.8;
}
