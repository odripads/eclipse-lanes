// Battlefield ground: photo detail textures re-coloured through painted palettes and
// blended by the MapGen splat maps (lane dirt, river sand, cliff rock, base stone).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_burley, specular_schlick_ggx;

uniform sampler2D splat : filter_linear, repeat_disable;   // r dirt, g sand, b rock, a plaza
uniform sampler2D aux : filter_linear, repeat_disable;     // r forest shade, g meadow, b wet, a river's deepest line
uniform sampler2D macro_noise : filter_linear_mipmap, repeat_enable;
uniform sampler2D grass_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D grass_nrm : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D dirt_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D dirt_nrm : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D cliff_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D cliff_nrm : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D plaza_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D plaza_nrm : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D pebble_tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D pebble_nrm : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;

// Earthy, slightly desaturated palette: olive grass, grey-brown worn paths, so the team
// colours and spell light on top of it carry the saturation.
uniform vec3 grass_dark : source_color = vec3(0.12, 0.18, 0.08);
uniform vec3 grass_mid : source_color = vec3(0.28, 0.37, 0.16);
uniform vec3 grass_light : source_color = vec3(0.5, 0.52, 0.28);
uniform vec3 meadow_tint : source_color = vec3(0.55, 0.52, 0.3);
uniform vec3 litter : source_color = vec3(0.2, 0.17, 0.1);
uniform vec3 dirt_dark : source_color = vec3(0.44, 0.33, 0.21);
uniform vec3 dirt_light : source_color = vec3(0.74, 0.6, 0.42);
uniform vec3 sand_tint : source_color = vec3(0.68, 0.61, 0.47);
uniform vec3 rock_dark : source_color = vec3(0.24, 0.22, 0.21);
uniform vec3 rock_light : source_color = vec3(0.62, 0.58, 0.52);
uniform vec3 plaza_tint : source_color = vec3(0.84, 0.8, 0.72);
// How much of the photo textures' fine grain survives (1 = all): painted ground reads as
// broad patches of light and shade, not noise.
uniform float grain = 0.5;
uniform float water_level = -0.34;
uniform float use_normals = 1.0;
// the height tiers' cliffs over the playable square (MapGen.cliff_bytes): r face, g the
// shadowed ground at a cliff's foot, b the lip along its top, a high ground
uniform sampler2D cliff_map : filter_linear, repeat_disable;
uniform float map_m = 96.0;
uniform float tier_low = -0.8;
uniform float tier_high = 1.92;
// the sunlit rim along the top of every cliff: pale, dry grass over stone, so each tier's
// edge reads as a bright line above the dark face and the shaded ground at its foot
uniform vec3 lip_light : source_color = vec3(0.62, 0.6, 0.4);
// high ground: warmer and brighter than the lanes and jungle below it
uniform vec3 high_tint = vec3(1.16, 1.11, 0.9);

varying vec3 wpos;
varying vec3 wnrm;

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

float luma(vec3 c) { return dot(c, vec3(0.299, 0.587, 0.114)); }

// sharpen blend weights by a height-ish signal so edges look painted, not smeared
float hblend(float w, float h, float sharp) {
	return clamp((w - 0.5 + (h - 0.5) * 0.6) * sharp + 0.5, 0.0, 1.0);
}

// Layers are only sampled where their splat weight is non-zero. Sampling inside a branch
// needs explicit gradients (textureGrad), taken once from the world position here.
void fragment() {
	vec2 p = wpos.xz;
	vec2 dx = dFdx(p);
	vec2 dy = dFdy(p);
	vec4 sp = texture(splat, UV);
	vec4 ax = texture(aux, UV);
	vec2 cuv = p / map_m;
	vec4 cm = texture(cliff_map, cuv);
	cm *= step(0.0, cuv.x) * step(0.0, cuv.y) * step(cuv.x, 1.0) * step(cuv.y, 1.0);
	float macro = texture(macro_noise, p * 0.012).r;
	float macro2 = texture(macro_noise, p * 0.05 + vec2(0.3, 0.7)).r;

	// --- grass (everywhere): luminance of the photo texture through a painted ramp, its
	// grain damped toward broad patches from the macro noise
	vec2 ug = p * 0.22;
	float gl = luma(texture(grass_tex, ug).rgb);
	gl = smoothstep(0.08, 0.6, gl * (0.7 + 0.6 * macro2));
	float patches = smoothstep(0.25, 0.75, macro2 * 0.55 + macro * 0.45);
	gl = mix(patches, gl, grain);
	vec3 col = mix(grass_dark, grass_mid, smoothstep(0.0, 0.5, gl));
	col = mix(col, grass_light, smoothstep(0.5, 1.0, gl));
	col = mix(col, meadow_tint * (0.75 + 0.4 * gl), smoothstep(0.55, 0.95, ax.g) * 0.4);
	// broad light and shade across the map (~80 m)
	col *= 0.8 + 0.4 * macro;
	// forest floor: deep shade and leaf litter, the dark mass that frames the lanes
	col = mix(col, mix(litter, grass_dark, 0.4) * (0.6 + 0.4 * gl), smoothstep(0.15, 0.8, ax.r) * 0.8);
	vec3 n = use_normals > 0.5 ? texture(grass_nrm, ug).rgb : vec3(0.5, 0.5, 1.0);
	// high ground: warmer and brighter than the lanes below it
	col *= mix(vec3(1.0), high_tint, cm.a);
	// the lip of a cliff: a bright, dry rim (ramps have none: their way up stays plain)
	col = mix(col, lip_light * (0.9 + 0.25 * gl) * (0.92 + 0.16 * macro2), cm.b * 0.72);

	float wd = 0.0;
	float ws = 0.0;
	float wpz = 0.0;
	float wr = 0.0;
	float under = smoothstep(water_level + 0.08, water_level - 0.25, wpos.y);

	// --- lane dirt
	if (sp.r > 0.02) {
		vec2 ud = p * 0.2;
		vec3 dt = textureGrad(dirt_tex, ud, dx * 0.2, dy * 0.2).rgb;
		float dl = luma(dt);
		float dramp = mix(0.35 + 0.4 * macro2, smoothstep(0.15, 0.75, dl), grain);
		vec3 dirt = mix(dirt_dark, dirt_light, dramp) * (0.92 + 0.16 * macro);
		wd = hblend(sp.r, 1.0 - dl * 0.6 + macro2 * 0.3, 3.0);
		col = mix(col, dirt, wd);
		if (use_normals > 0.5) {
			n = mix(n, textureGrad(dirt_nrm, ud, dx * 0.2, dy * 0.2).rgb, wd);
		}
	}
	// --- river banks and bed
	if (sp.g > 0.02) {
		vec2 ub = p * 0.35;
		vec3 pb = textureGrad(pebble_tex, ub, dx * 0.35, dy * 0.35).rgb;
		vec3 sand = mix(sand_tint * (0.75 + 0.45 * luma(pb)), pb * vec3(0.95, 0.92, 0.85) * 1.1, under);
		ws = hblend(sp.g, macro2, 2.5);
		col = mix(col, sand, ws);
		if (use_normals > 0.5) {
			n = mix(n, vec3(0.5, 0.5, 1.0), ws * (1.0 - under));
		}
	}
	// --- base stone
	if (sp.a > 0.02) {
		vec2 uz = p * 0.28;
		vec3 pz = textureGrad(plaza_tex, uz, dx * 0.28, dy * 0.28).rgb;
		wpz = hblend(sp.a, luma(pz), 4.0);
		col = mix(col, pz * plaza_tint * 1.15, wpz);
		if (use_normals > 0.5) {
			n = mix(n, textureGrad(plaza_nrm, uz, dx * 0.28, dy * 0.28).rgb, wpz);
		}
	}
	// --- cliff rock: biplanar (top and the dominant side), not full triplanar
	// the tier cliffs come from the finer cliff map; the hills from the splat's slope rock
	float rockw = max(sp.b, smoothstep(0.55, 0.9, cm.r));
	if (rockw > 0.02) {
		vec3 an = abs(wnrm);
		vec2 side = an.x > an.z ? wpos.zy : wpos.xy;
		vec2 sdx = an.x > an.z ? dFdx(wpos.zy) : dFdx(wpos.xy);
		vec2 sdy = an.x > an.z ? dFdy(wpos.zy) : dFdy(wpos.xy);
		float wy = pow(an.y, 4.0);
		float wsd = pow(max(an.x, an.z), 4.0);
		vec3 rk = (textureGrad(cliff_tex, p * 0.18, dx * 0.18, dy * 0.18).rgb * wy
			+ textureGrad(cliff_tex, side * 0.18, sdx * 0.18, sdy * 0.18).rgb * wsd) / (wy + wsd);
		float rl = luma(rk);
		vec3 rock = mix(rock_dark, rock_light, smoothstep(0.1, 0.7, rl));
		// strata: thin layers of lighter and darker stone, now and then a warm ochre bed
		float bed = wpos.y * 15.0 + macro * 2.4 + rl * 1.5;
		rock *= 0.84 + 0.26 * smoothstep(-0.35, 0.35, sin(bed));
		rock = mix(rock, rock * vec3(1.16, 1.0, 0.78), smoothstep(0.55, 0.95, sin(wpos.y * 4.1 + macro2 * 3.0)) * 0.55);
		// a tier cliff darkens toward its foot (damp, in the shade of the plateau)
		float up = wpos.y >= 0.0 ? wpos.y / tier_high : (wpos.y - tier_low) / -tier_low;
		rock *= mix(1.0, mix(0.52, 1.06, smoothstep(0.0, 0.85, up)), cm.r);
		rock = mix(rock, grass_dark * 1.3, smoothstep(0.75, 0.95, wnrm.y) * 0.5);
		wr = hblend(rockw, rl, 3.0);
		col = mix(col, rock, wr);
		n = mix(n, vec3(0.5, 0.5, 1.0), wr * 0.6);
	}

	// the ground at a cliff's foot lies in its shade
	col *= 1.0 - 0.42 * cm.g * (1.0 - wr);
	// wet darkening at the shoreline, darkest in a seam right at the waterline
	float wet = smoothstep(water_level + 0.35, water_level, wpos.y) * ax.b;
	float seam = smoothstep(water_level + 0.09, water_level + 0.015, wpos.y) * (1.0 - under) * ax.b;
	col *= (1.0 - 0.32 * wet) * (1.0 - 0.18 * seam);
	// the banks' faces a shade darker than the flats above and below them
	col *= 1.0 - 0.16 * smoothstep(0.985, 0.88, wnrm.y) * ax.b * (1.0 - wr);
	// the bed under the water: darker and cooler with depth, darkest along the deepest line
	float depth = clamp((water_level - wpos.y) / 0.46, 0.0, 1.0) * ax.b;
	col *= mix(vec3(1.0), vec3(0.62, 0.78, 0.8), depth) * (1.0 - 0.3 * depth * ax.a);

	ALBEDO = col;
	ROUGHNESS = mix(0.92, 0.55, wet + wpz * 0.2);
	SPECULAR = 0.25;
	NORMAL_MAP = n;
	NORMAL_MAP_DEPTH = 0.8 * use_normals;
}
