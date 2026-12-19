// Ground marks of ice, stone, fire and storm (see fx_ground.gdshaderinc; FxKit.G_* numbers).
shader_type spatial;
#include "res://shaders/fx_ground.gdshaderinc"

vec4 snowflake(vec2 p, float r, float g, float fw) {
	vec4 m = vec4(0.0);
	vec3 s = spoke(p, 6.0);
	float x = s.x, y = abs(s.y);
	float reach = g * 1.02;
	// the frozen star: a hexagram with feathered edges
	float star = y - (1.0 - x) * 0.33;
	float n = vnoise(p * 9.0 + u_seed);
	float ice = smoothstep(0.03, -0.06, star + (n - 0.5) * 0.06) * step(r, reach);
	put(m, mix(u_tint.rgb * 0.62, u_tint.rgb, n), ice * 0.72, 0.0);
	float d = y - 0.035 * (1.15 - x);                          // the six arms
	for (int i = 0; i < 4; i++) {                            // and their barbs
		float o = 0.24 + 0.19 * float(i);
		float l = 0.30 - 0.055 * float(i);
		d = min(d, seg(vec2(x, y), vec2(o, 0.0), vec2(o + l * 0.6, l * 0.8)) - 0.018);
	}
	d = max(d, x - 0.985);
	put(m, u_tint2.rgb, fillin(d, fw) * step(r, reach), 0.15);
	d = abs(x - 0.2) - 0.016;                                  // the hexagon at its heart
	put(m, u_tint2.rgb, fillin(d, fw), 0.1);
	// hoarfrost teeth round the true edge
	float a = atan(p.x, p.y) / PI2 * 36.0;
	float tooth = abs(fract(a) - 0.5) * 2.0;
	float rim = smoothstep(0.87 + 0.115 * tooth - fw, 0.87 + 0.115 * tooth + fw, r) * smoothstep(1.0 + fw, 1.0 - fw, r);
	put(m, u_tint2.rgb, rim * 0.8 * step(r, reach + 0.05), 0.0);
	return m;
}

vec4 crater(vec2 p, float r, float g, float fw) {
	vec4 m = vec4(0.0);
	vec3 v = voro(p * 4.2 + u_seed, 1.0);
	vec3 big = voro(p * 2.1 + u_seed + 4.0, 2.0);
	float edge = 0.86 + 0.14 * big.z;
	float in_ = smoothstep(edge + 0.02, edge - 0.02, r) * step(r, g);
	vec3 slab = mix(u_tint.rgb * 0.75, u_tint2.rgb, v.z * 0.8 + 0.2 * smoothstep(0.0, 0.2, v.y));
	put(m, slab, in_ * 0.92, 0.0);
	put(m, vec3(0.05, 0.12, 0.22), in_ * (1.0 - smoothstep(0.015, 0.06, v.y)), 0.0);
	put(m, vec3(0.04, 0.08, 0.16), smoothstep(0.42, 0.28, r + (v.z - 0.5) * 0.12) * g, 0.0);
	// gouged rays
	float a = atan(p.x, p.y);
	float ray = smoothstep(0.75, 0.95, vnoise(vec2(a * 6.0, u_seed))) * smoothstep(0.3, 0.6, r) * in_;
	put(m, u_tint2.rgb, ray * 0.7, 0.0);
	return m;
}

vec4 storm(vec2 p, float r, float g, float fw) {
	vec4 m = vec4(0.0);
	float n = fbm(p * 5.0 + u_seed);
	put(m, vec3(0.07, 0.07, 0.1), smoothstep(0.62, 0.1, r + (n - 0.5) * 0.5) * 0.75, 0.0);
	float hot = 1.0 - smoothstep(0.15, 0.75, u_t / u_life);
	for (int k = 0; k < 2; k++) {
		vec3 s = spoke(rot(p, float(k) * 0.37), k == 0 ? 7.0 : 11.0);
		float h = hash21(vec2(s.z, u_seed + float(k)));
		float l = k == 0 ? 0.84 + 0.16 * h : 0.35 + 0.5 * h;
		float from = k == 0 ? 0.0 : 0.22;
		// a zigzag of straight runs: a fork, not a wave
		float z = s.x * 7.0 + h * 9.0;
		float jag = mix(hash21(vec2(floor(z), s.z)), hash21(vec2(floor(z) + 1.0, s.z)), fract(z)) - 0.5;
		float y = s.y - jag * 0.2 * smoothstep(0.02, 0.3, s.x);
		float w = 0.024 * (1.15 - s.x / l);
		float on = step(s.x, l * g) * step(from, s.x);
		put(m, mix(vec3(0.03, 0.03, 0.05), u_tint.rgb, hot), smoothstep(w * 4.2, w, abs(y)) * on * 0.85, 0.15 * hot);
		put(m, mix(u_tint.rgb, u_tint2.rgb, hot), band(y, w, fw) * on * (0.35 + 0.65 * hot), 0.4 * hot);
		// one branch off each
		vec2 q = rot(vec2(s.x - l * 0.45, y), 0.6 * sign(h - 0.5));
		put(m, mix(u_tint.rgb, u_tint2.rgb, hot), band(q.y, w * 0.8, fw) * step(0.0, q.x) * step(q.x, 0.24) * on * (0.35 + 0.65 * hot), 0.4 * hot);
	}
	return m;
}

vec4 quake(vec2 p, float r, float g, float fw) {
	// paving broken into rings of tilted slabs: bands of unequal stones, dark gaps
	vec4 m = vec4(0.0);
	float ring = r < 0.36 ? 0.0 : (r < 0.68 ? 1.0 : 2.0);
	float lo = ring < 0.5 ? 0.0 : (ring < 1.5 ? 0.36 : 0.68);
	float hi = ring < 0.5 ? 0.36 : (ring < 1.5 ? 0.68 : 1.0);
	float cnt = 5.0 + ring * 4.0;
	float a = atan(p.x, p.y) / PI2 * cnt + ring * 0.37 + (vnoise(p * 3.0 + u_seed) - 0.5) * 0.35;
	float id = floor(a);
	float h = hash21(vec2(id, ring + u_seed));
	float f = abs(fract(a) - 0.5) * 2.0;
	float wob = (vnoise(p * 7.0 + u_seed) - 0.5) * 0.06;
	float gap = min((1.0 - f) * r * 3.1416 / cnt, min(r - lo, hi - r) + wob) - 0.012 - 0.02 * h;
	float on = step(r, g) * smoothstep(1.0 + fw, 1.0 - fw, r + wob * 0.5);
	float light = 0.62 + 0.5 * h + 0.22 * (f - 0.5) + 0.3 * smoothstep(hi, lo, r);
	put(m, vec3(0.1, 0.075, 0.055), on * 0.92, 0.0);
	put(m, u_tint.rgb * light, on * smoothstep(0.0, 0.018, gap), 0.0);
	put(m, u_tint2.rgb, on * smoothstep(0.0, 0.015, gap) * smoothstep(0.05, 0.02, gap) * step(0.35, h) * 0.75, 0.0);
	return m;
}

vec4 churn(vec2 p, float r, float g, float fw) {
	vec4 m = vec4(0.0);
	// the whole sheet slides one way while its plates grind round each other
	vec2 q = rot(p, 0.6) * vec2(5.4, 2.0) + vec2(0.1, 0.42) * u_t;   // long plates, along the way it slides
	vec3 v = voro(q + u_seed, u_t * 1.9);
	float edge = 0.95 + (v.z - 0.5) * 0.1;
	float on = smoothstep(edge + fw, edge - fw, r) * step(r, g * 1.1);
	float pulse = 0.6 + 0.4 * sin(u_t * 5.0 + v.z * 9.0);
	put(m, mix(vec3(0.16, 0.09, 0.05), u_tint2.rgb, (1.0 - smoothstep(0.0, 0.07, v.y)) * pulse * 0.9), on * 0.95, 0.0);
	float slab = smoothstep(0.045, 0.075, v.y);
	float lit = 0.34 + 0.46 * v.z + 0.18 * smoothstep(0.3, 0.08, v.y) - 0.15 * vnoise(q * 5.0);
	put(m, u_tint.rgb * lit, on * slab, 0.0);
	return m;
}

vec4 splash(vec2 p, float r, float g, float fw) {
	// Dragonfire: a burst of char flung out in long tongues, its cracks still lit
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float h = vnoise(vec2(a * 2.6 + 9.0, u_seed));
	float t = pow(0.5 + 0.5 * cos(a * 9.0 + sin(a * 2.0 + u_seed) * 1.6), 1.7);
	float edge = 0.5 + 0.5 * t * (0.7 + 0.3 * h);
	float n = fbm(p * 6.0 + u_seed);
	float d = r - edge * g - (n - 0.5) * 0.1;
	float on = smoothstep(fw, -fw - 0.015, d);
	float cool = smoothstep(0.1, 0.8, u_t / u_life);
	put(m, mix(vec3(0.2, 0.06, 0.02), vec3(0.06, 0.045, 0.04), cool), on * 0.9, 0.0);
	vec3 v = voro(p * 5.0 + u_seed, 0.5);
	float vein = (1.0 - smoothstep(0.01, 0.075, v.y)) * on * smoothstep(1.0, 0.25, r);
	put(m, mix(u_tint2.rgb, u_tint.rgb, cool), vein * (1.0 - 0.75 * cool), 0.4);
	put(m, u_tint.rgb, smoothstep(0.07, 0.0, abs(d + 0.035)) * on * (1.0 - cool), 0.35);
	return m;
}

vec4 carpet(vec2 p, float r, float g, float fw) {
	// Ignite: living fire, drawn round and in by the vortex at its heart
	vec4 m = vec4(0.0);
	vec2 q = rot(p, 2.4 * (1.0 - r) - u_t * 1.3);
	float n = fbm(q * 4.2 + vec2(0.0, u_t * 0.6));
	float n2 = fbm(q * 8.5 - vec2(u_t * 0.9, 0.0) + 5.0);
	float f = n * 0.65 + n2 * 0.5 - smoothstep(0.72, 1.06, r) * 0.55;
	float on = smoothstep(1.02, 0.96, r + (n2 - 0.5) * 0.16) * smoothstep(0.0, 0.1, g - r + 0.1);
	put(m, vec3(0.07, 0.045, 0.035), on * 0.8, 0.0);
	put(m, u_tint.rgb * 0.6, on * smoothstep(0.42, 0.47, f), 0.0);
	put(m, u_tint.rgb, on * smoothstep(0.5, 0.54, f), 0.1);
	put(m, u_tint2.rgb, on * smoothstep(0.61, 0.65, f), 0.25);
	return m;
}

vec4 sunray(vec2 p, float r, float g, float fw) {
	// Light Strike Array: a burning sun drawn ray by ray; full when the pillar falls
	vec4 m = vec4(0.0);
	vec3 s = spoke(p, 12.0);
	float longer = mod(s.z, 2.0);
	float tip = longer > 0.5 ? 1.0 : 0.8;
	float root = 0.4;
	float w = 0.1 * (1.0 - (s.x - root) / (tip - root));
	float ray = max(abs(s.y) - w, root - s.x);
	float flick = 0.85 + 0.15 * sin(u_t * 40.0 + s.z * 2.0);
	put(m, vec3(0.09, 0.05, 0.03), smoothstep(1.0, 0.94, r) * 0.45, 0.0);
	put(m, u_tint.rgb * 0.55, fillin(ray, fw), 0.0);
	float lit = step(s.x, mix(root, 1.0, g));
	put(m, u_tint.rgb * flick, fillin(ray + 0.012, fw) * lit, 0.2);
	put(m, u_tint2.rgb, fillin(ray + 0.04, fw) * lit, 0.2);
	put(m, u_tint.rgb, band(r - 0.33, 0.035, fw), 0.2);
	put(m, u_tint2.rgb, smoothstep(0.29 * g + fw, 0.29 * g - fw, r), 0.15);
	// the edge itself: a ring of separate flame marks
	float a = fract(atan(p.x, p.y) / PI2 * 24.0);
	put(m, u_tint.rgb, band(r - 0.975, 0.025, fw) * step(abs(a - 0.5), 0.34), 0.15);
	return m;
}

vec4 firewave(vec2 p, float r, float g, float fw) {
	// Inferno: a front rolling out over ground it leaves black and streaked
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float n = vnoise(vec2(a * 14.0, r * 3.0 + u_seed));
	float n2 = fbm(p * 11.0 + u_seed);
	float front = g * 1.0;
	float on = smoothstep(front + fw, front - fw, r + (n2 - 0.5) * 0.03);
	float back = smoothstep(0.1, 0.35, r);
	float cool = clamp((front - r) * 2.2 + u_t * 0.35, 0.0, 1.0);
	put(m, mix(vec3(0.3, 0.09, 0.03), vec3(0.06, 0.05, 0.045), cool), on * back * (0.55 + 0.4 * n), 0.0);
	float glow = smoothstep(0.24, 0.0, front - r) * on * (1.0 - smoothstep(0.32, 0.6, u_t / u_life));
	put(m, u_tint.rgb, glow * 0.9, 0.2);
	put(m, u_tint2.rgb, smoothstep(0.1, 0.02, front - r) * on * step(g, 0.999), 0.3);
	float ember = smoothstep(0.82, 0.9, vnoise(p * 26.0 + u_seed)) * on * (1.0 - cool);
	put(m, u_tint2.rgb, ember, 0.4);
	return m;
}

vec4 lotus(vec2 p, float r, float g, float fw) {
	// Arcane Mend: an ice lotus opening, petal row by petal row
	vec4 m = vec4(0.0);
	for (int k = 2; k >= 0; k--) {
		float n = 6.0 + 3.0 * float(k);
		float reach = k == 0 ? 0.38 : (k == 1 ? 0.68 : 1.0);
		float open = smoothstep(0.0, 1.0, g * 2.2 - 0.6 * float(k));
		vec3 s = spoke(rot(p, float(k) * 0.26), n);
		float from = reach * 0.42;
		float d = leaf(vec2(s.x - from, s.y), max((reach - from) * open, 0.01), reach * 1.45 / n * open);
		float on = smoothstep(0.02, 0.12, open);
		put(m, u_tint.rgb * (0.8 + 0.2 * float(k)), fillin(d, fw) * 0.42 * on, 0.0);
		put(m, u_tint2.rgb, band(d + 0.006, 0.009, fw) * on, 0.2);
		put(m, u_tint2.rgb, band(s.y, 0.004, fw) * fillin(d, fw) * 0.7 * on, 0.2);
	}
	return m;
}

vec4 frostbite(vec2 p, float r, float g, float fw) {
	vec4 m = vec4(0.0);
	vec3 s = spoke(p, 9.0);
	float h = hash21(vec2(s.z, u_seed));
	float d = abs(s.y) - 0.2 * (1.0 - s.x / (0.6 + 0.4 * h));
	float n = vnoise(p * 8.0 + u_seed);
	put(m, mix(u_tint.rgb * 0.7, u_tint2.rgb, n), smoothstep(0.05, -0.02, d + (n - 0.5) * 0.08) * step(r, g) * 0.85, 0.0);
	put(m, vec3(1.0), band(s.y, 0.012, fw) * step(s.x, (0.55 + 0.4 * h) * g), 0.1);
	return m;
}

vec4 iceshadow(vec2 p, float r, float g, float fw) {
	// Glacial Comet's warning: its jagged shadow swelling to the full blast, ice closing in
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float jag = abs(fract(a / PI2 * 11.0 + 0.13 * sin(a * 3.0)) - 0.5) * 2.0;
	float shade = g * (0.82 + 0.18 * jag);
	put(m, vec3(0.03, 0.06, 0.12), smoothstep(shade + 0.03, shade - 0.03, r) * 0.72, 0.0);
	// shards of frost grow in from the rim towards the point of impact
	vec3 s = spoke(p, 14.0);
	float h = hash21(vec2(s.z, 3.0));
	float len = (0.16 + 0.5 * h) * (0.35 + 0.65 * g);
	float shard = abs(s.y) - 0.085 * (s.x - (1.0 - len)) / len;
	float on = step(1.0 - len, s.x) * step(r, 1.0);
	put(m, mix(u_tint.rgb, u_tint2.rgb, step(0.0, s.y)), fillin(shard, fw) * on * 0.95, 0.0);
	put(m, u_tint2.rgb, band(r - 0.985, 0.015, fw), 0.1);
	return m;
}

vec4 cleave(vec2 p, float r, float g, float fw) {
	// Great Cleave: one long crescent gouge, opening to the full reach
	vec4 m = vec4(0.0);
	float a = fract(atan(p.x, p.y) / PI2 + 0.5);
	float w = 0.05 + 0.34 * smoothstep(0.0, 0.5, a) * smoothstep(1.02, 0.7, a);
	float on = step(a, g) * step(0.02, a) * step(a, 0.97);
	float d = max(1.0 - w - r, r - 1.0);
	float grit = vnoise(vec2(a * 60.0, r * 22.0));
	put(m, vec3(0.13, 0.1, 0.08), fillin(d, fw) * on * 0.85, 0.0);
	put(m, u_tint.rgb * (0.55 + 0.6 * grit), fillin(d, fw) * on * smoothstep(1.0 - w, 1.0 - w * 0.2, r) * 0.9, 0.0);
	put(m, u_tint2.rgb, band(r - 0.982, 0.018, fw) * on * smoothstep(0.12, 0.2, w), 0.2);
	return m;
}

void fragment() {
	vec2 p = pp;
	float r = length(p);
	float fw = fwidth(p.x) + fwidth(p.y) + 0.0015;
	float g = u_grow > 0.0 ? clamp(u_t / u_grow, 0.0, 1.0) : 1.0;
	float e = u_look == 5 || u_look == 11 ? g : 1.0 - (1.0 - g) * (1.0 - g);
	vec4 m;
	switch (u_look) {
		case 0: m = snowflake(p, r, e, fw); break;
		case 1: m = crater(p, r, e, fw); break;
		case 2: m = storm(p, r, e, fw); break;
		case 3: m = quake(p, r, e, fw); break;
		case 4: m = churn(p, r, e, fw); break;
		case 5: m = sunray(p, r, e, fw); break;
		case 6: m = splash(p, r, e, fw); break;
		case 7: m = carpet(p, r, e, fw); break;
		case 8: m = firewave(p, r, e, fw); break;
		case 9: m = lotus(p, r, e, fw); break;
		case 10: m = frostbite(p, r, e, fw); break;
		case 11: m = iceshadow(p, r, e, fw); break;
		default: m = cleave(p, r, e, fw); break;
	}
	put(m, u_rim.rgb, band(r - 0.985, 0.014, fw) * u_rim.a, 0.1);
	float f = u_fade * clamp((u_life - u_t) / max(u_out, 0.001), 0.0, 1.0) * u_tint.a;
	f *= standing(p, r);
	ALBEDO = m.rgb * f * 1.28;   // the filmic curve greys a plain white
	ALPHA = m.a * f;
}
