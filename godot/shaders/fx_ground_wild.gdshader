// Ground marks of growth, wind, beasts and the grave (see fx_ground.gdshaderinc; FxKit.W_*).
shader_type spatial;
#include "res://shaders/fx_ground.gdshaderinc"

vec4 vines(vec2 p, float r, float g, float fw) {
	// Living Grove: vines wind out from him and flower where they end, on the true edge
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float lr = log(max(r, 0.02));
	put(m, u_tint.rgb * 0.35, smoothstep(1.0, 0.9, r) * smoothstep(0.1, 0.5, r) * 0.22 * g, 0.0);
	for (int k = 0; k < 2; k++) {
		float dir = k == 0 ? 1.0 : -1.0;
		float n = k == 0 ? 5.0 : 3.0;
		float t = (a * dir + lr * 1.9 + u_seed) / PI2 * n;
		float y = (fract(t + 0.5) - 0.5) * PI2 * r / n * 0.47;
		float on = step(r, g * 0.97) * step(0.1, r);
		float w = 0.016 + 0.012 * (1.0 - r);
		put(m, u_tint.rgb * 0.5, band(y, w + 0.008, fw) * on, 0.0);
		put(m, u_tint.rgb, band(y - 0.004, w * 0.6, fw) * on, 0.0);
		// leaves in pairs along each vine, bigger outward
		float s = lr * 5.2;
		float ls = fract(s) - 0.5;
		float size = 0.062 * (0.35 + 0.65 * r);
		vec2 q = rot(vec2(ls * r * 0.19 + 0.04, abs(y) - w * 0.5), -0.9);
		float lf = leaf(q, size * 1.75, size * 0.42) + (r < 0.3 ? 1.0 : 0.0);
		put(m, u_tint.rgb * 0.35, fillin(lf - 0.006, fw) * on, 0.0);
		put(m, mix(u_tint.rgb * 0.85, u_tint2.rgb, step(0.0, q.y)), fillin(lf, fw) * on, 0.0);
	}
	// the flowers on the rim
	vec3 f = spoke(p, 12.0);
	vec2 c = vec2(f.x - 0.925, f.y);
	float fa = atan(c.y, c.x);
	float open = smoothstep(0.75, 1.0, g);
	float pet = length(c) - 0.072 * (0.55 + 0.45 * abs(cos(fa * 2.5))) * open;
	put(m, vec3(0.2, 0.3, 0.12), fillin(pet - 0.014, fw) * open, 0.0);
	put(m, vec3(1.0, 0.93, 0.8), fillin(pet, fw) * open, 0.0);
	put(m, vec3(1.0, 0.7, 0.2), fillin(length(c) - 0.02, fw) * open, 0.0);
	return m;
}

vec4 thicket(vec2 p, float r, float g, float fw) {
	// Overgrowth: a floor of overlapping leaves, briar running through it
	vec4 m = vec4(0.0);
	float edge = 1.0 - 0.12 * vnoise(vec2(atan(p.x, p.y) * 7.0, 2.0));
	float on = step(r, g) * smoothstep(edge + fw, edge - fw, r);
	put(m, vec3(0.05, 0.08, 0.03), on * 0.82, 0.0);
	for (int k = 0; k < 3; k++) {   // three layers of leaves, the last the brightest
		vec2 q = rot(p, 0.7 + float(k) * 1.9) * 5.2 + float(k) * 3.7;
		vec2 id = floor(q);
		float h = hash21(id + float(k) * 13.0);
		vec2 c = rot(fract(q) - 0.5, h * PI2);
		float d = leaf(c + vec2(0.46, 0.0), 0.92, 0.25);
		float there = on * step(0.3, h);
		put(m, vec3(0.03, 0.05, 0.02), fillin(d - 0.05, fw * 5.2) * there * 0.8, 0.0);
		put(m, u_tint.rgb * (0.3 + 0.2 * float(k) + 0.2 * step(0.0, c.y)), fillin(d, fw * 5.2) * there, 0.0);
		put(m, u_tint.rgb * 0.18, band(c.y, 0.02, fw * 5.2) * fillin(d, fw * 5.2) * there, 0.0);
	}
	return m;
}

vec4 roots(vec2 p, float r, float g, float fw) {
	// True Form: the ground heaved up by thick roots, turf split between them
	vec4 m = vec4(0.0);
	vec3 v = voro(p * 3.0 + u_seed, 2.0);
	float on = step(r, g * (0.88 + 0.12 * v.z)) * step(r, 0.99);
	put(m, vec3(0.16, 0.11, 0.07), on * 0.85, 0.0);
	put(m, u_tint2.rgb * (0.25 + 0.4 * v.z), on * smoothstep(0.04, 0.07, v.y) * step(0.45, v.z), 0.0);
	for (int k = 0; k < 2; k++) {
		vec3 s = spoke(rot(p, 0.45 * float(k)), 6.0);
		float h = hash21(vec2(s.z + 7.0 * float(k), u_seed));
		float y = s.y + 0.09 * sin(s.x * 8.0 + h * 6.0) * s.x;
		float l = (0.72 + 0.28 * h) * g;
		float w = 0.075 * (1.0 - s.x / max(l, 0.01));
		put(m, vec3(0.08, 0.05, 0.03), fillin(abs(y) - w - 0.018, fw) * step(s.x, l), 0.0);
		put(m, u_tint.rgb * (0.8 + 0.5 * step(0.0, y)), fillin(abs(y) - w, fw) * step(s.x, l), 0.0);
	}
	return m;
}

float paw(vec2 p) {   // a bear's print: the pad, five toes, five claws; < 0 inside
	float d = length(vec2(p.x, (p.y + 0.22) * 1.25 + abs(p.x) * 0.18)) - 0.36;
	for (int i = -2; i <= 2; i++) {
		float x = float(i);
		vec2 c = vec2(x * 0.2, 0.36 - 0.055 * x * x);
		vec2 q = rot(p - c, x * 0.2);
		d = min(d, length(q * vec2(1.25, 1.0)) - 0.12);
		d = min(d, max(abs(q.x) - 0.04 * (1.0 - (q.y - 0.16) / 0.2), abs(q.y - 0.26) - 0.1));
	}
	return d;
}

vec4 pawprint(vec2 p, float r, float g, float fw) {
	vec4 m = vec4(0.0);
	float d = paw(p * 1.15 / max(g, 0.05));
	put(m, vec3(0.09, 0.06, 0.04), smoothstep(0.1, 0.0, d) * 0.55, 0.0);
	put(m, vec3(0.1, 0.07, 0.045), fillin(d, fw * 2.0) * 0.9, 0.0);
	put(m, u_tint.rgb, band(d, 0.028, fw * 2.0), 0.15);
	return m;
}

vec4 roar(vec2 p, float r, float g, float fw) {
	// Savage Roar: five claws raked out to the true edge, and the breath between them in
	// torn waves
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float tear = vnoise(vec2(a * 5.0, u_seed)) * 0.16 + abs(fract(a / PI2 * 26.0) - 0.5) * 0.09;
	for (int k = 0; k < 3; k++) {
		float at = g * 1.12 - 0.27 * float(k);
		float w = 0.075 - 0.012 * float(k);
		float d = abs(r + tear - at) - w * (0.55 + 0.45 * sin(a * 3.0 + float(k)));
		put(m, mix(u_tint.rgb, u_tint2.rgb, 0.35 * float(2 - k)), fillin(d, fw * 1.5) * step(r, 1.0) * step(0.16, r) * 0.8, 0.0);
	}
	float s = 0.0;
	for (int i = 0; i < 5; i++) {
		vec2 q = rot(p, (float(i) - 2.0) * 0.5 + (i == 0 ? -0.06 : 0.0));
		q.x += 0.12 * q.y * q.y * (float(i) - 2.0) * 0.4;
		float w = 0.06 * sin(3.14159 * clamp((q.y - 0.2) / 0.79, 0.0, 1.0));
		s = max(s, fillin(abs(q.x) - w, fw) * step(0.2, q.y) * step(q.y, 0.2 + 0.8 * g));
	}
	put(m, vec3(0.07, 0.045, 0.03), s * 0.95, 0.0);
	return m;
}

vec4 wind(vec2 p, float r, float g, float fw) {
	// Focus Volley: grass laid over in a whorl by the wind that carries the arrows
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float lr = log(max(r, 0.03));
	put(m, u_tint.rgb * 0.5, smoothstep(1.0, 0.86, r) * 0.2, 0.0);
	for (int k = 0; k < 2; k++) {
		float n = 7.0 + 4.0 * float(k);
		float t = (a + lr * 1.5 + u_t * (0.9 + 0.25 * float(k))) / PI2 * n + 0.31 * float(k);
		float id = mod(floor(t), n);
		float y = (fract(t) - 0.5) * PI2 * r / n;
		float run = fract(lr * 0.9 - u_t * 0.55 + hash21(vec2(id, float(k))) );
		float w = 0.016 * sin(3.14159 * run) * (0.4 + r);
		float on = smoothstep(1.0, 0.97, r) * step(0.12, r) * step(r, g);
		put(m, mix(u_tint.rgb, u_tint2.rgb, float(k) * 0.5), fillin(abs(y) - w, fw) * on * 0.6, 0.0);
	}
	// its edge: short slanted tufts, not a line
	float f = fract(a / PI2 * 44.0 + r * 4.0);
	put(m, u_tint2.rgb, step(0.94, r) * step(r, 1.0) * smoothstep(0.34, 0.26, abs(f - 0.5)), 0.0);
	return m;
}

vec4 gust(vec2 p, float r, float g, float fw) {
	// Powershot (along +y): grass parted in chevrons behind the arrow
	vec4 m = vec4(0.0);
	float y = p.y * 0.5 + 0.5;
	float ax = abs(p.x);
	float on = step(y, g * 1.02);
	float ratio = u_half.y / u_half.x;
	float t = fract(y * ratio * 0.42 + ax * 0.75);
	float blade = smoothstep(0.42, 0.36, abs(t - 0.5)) * smoothstep(1.0, 0.7, ax) * smoothstep(0.1, 0.2, ax);
	put(m, u_tint.rgb * 0.75, blade * on * 0.65, 0.0);
	put(m, u_tint2.rgb, fillin(abs(p.x) - 0.11 * (1.2 - 0.6 * y), fwidth(p.x)) * on * 0.9, 0.2);
	put(m, u_tint2.rgb, fillin(abs(ax - 0.95) - 0.045, fwidth(p.x)) * on * step(0.3, fract(y * ratio * 0.6)) * 0.8, 0.1);
	return m;
}

vec4 gashes(vec2 p, float r, float g, float fw) {
	// three talons dragged along +y
	vec4 m = vec4(0.0);
	float y = p.y * 0.5 + 0.5;
	float fx = fwidth(p.x);
	for (int i = 0; i < 3; i++) {
		float c = (float(i) - 1.0) * 0.62 + 0.1 * sin(y * 7.0 + float(i));
		float l = i == 1 ? 1.0 : 0.94;
		float k = clamp(y / l, 0.0, 1.0);
		float w = 0.2 * pow(sin(3.14159 * pow(k, 0.75)), 0.7) * (0.85 + 0.3 * vnoise(vec2(y * 30.0, float(i))));
		float on = step(y, min(l, g * 1.05));
		float d = abs(p.x - c);
		put(m, u_tint.rgb * 0.8, fillin(d - w - 0.07, fx) * on * 0.8, 0.0);
		put(m, vec3(0.05, 0.04, 0.06), fillin(d - w, fx) * on, 0.0);
		put(m, u_tint2.rgb, fillin(abs(p.x - c + w * 0.75) - 0.035, fx) * on * step(0.05, w) * 0.9, 0.1);
	}
	return m;
}

vec4 rift(vec2 p, float r, float g, float fw) {
	// Earth Spike: the ground torn open along +y, grave-light in the tear
	vec4 m = vec4(0.0);
	float y = p.y * 0.5 + 0.5;
	float ratio = u_half.y / u_half.x;
	float fx = fwidth(p.x);
	float z = y * ratio * 1.1;
	float jag = mix(hash21(vec2(floor(z), 1.0)), hash21(vec2(floor(z) + 1.0, 1.0)), fract(z)) - 0.5;
	float d = abs(p.x - jag * 0.9);
	float w = 0.3 * smoothstep(0.0, 0.06, y) * smoothstep(1.0, 0.9, y);
	float on = step(y, g);
	float n = vnoise(vec2(p.x * 3.0, z * 4.0));
	put(m, vec3(0.2, 0.16, 0.12), smoothstep(0.95, 0.5, d + n * 0.4) * on * 0.75, 0.0);
	put(m, u_tint.rgb, fillin(d - w - 0.1, fx) * on, 0.2);
	put(m, vec3(0.02, 0.05, 0.05), fillin(d - w, fx) * on, 0.0);
	// side cracks
	float c = fract(z * 0.5) - 0.5;
	float s = abs(c * 2.0 / 1.1 - (abs(p.x) - 0.3) * 0.5);
	put(m, vec3(0.04, 0.05, 0.05), fillin(s - 0.06 * (1.0 - abs(p.x)), fx) * on * step(abs(p.x), 1.0), 0.0);
	return m;
}

vec4 hexeye(vec2 p, float r, float g, float fw) {
	// Hex: a seven-point seal with a crooked eye in it
	vec4 m = vec4(0.0);
	vec2 q = rot(p, u_t * 0.7);
	put(m, vec3(0.04, 0.08, 0.06), smoothstep(1.0, 0.96, r) * 0.7 * g, 0.0);
	float star = 8.0;
	for (int i = 0; i < 7; i++) {
		float a0 = float(i) / 7.0 * PI2, a1 = float(i + 3) / 7.0 * PI2;
		star = min(star, seg(q, vec2(sin(a0), cos(a0)) * 0.86, vec2(sin(a1), cos(a1)) * 0.86));
	}
	put(m, u_tint.rgb, fillin(star - 0.022, fw) * step(0.36, r) * step(r, g), 0.15);
	put(m, u_tint.rgb, band(r - 0.94, 0.03, fw) * step(r, g * 1.1), 0.15);
	vec2 e = rot(p, 0.42);
	float open = 0.2 * smoothstep(0.3, 0.8, g) * (0.85 + 0.15 * sin(u_t * 9.0));
	float lid = abs(e.y) - open * (1.0 - pow(abs(e.x) / 0.36, 2.0));
	put(m, u_tint2.rgb, fillin(lid, fw) * step(abs(e.x), 0.36), 0.1);
	put(m, u_tint.rgb * 0.5, fillin(length(e) - 0.15, fw) * fillin(lid, fw), 0.0);
	put(m, vec3(0.02), fillin(abs(e.x - 0.02) - 0.035 * (1.0 - abs(e.y) * 4.0), fw) * fillin(lid, fw), 0.0);
	return m;
}

vec4 mist(vec2 p, float r, float g, float fw) {
	// Wraith Swarm: grave-mist drawn round in torn streamers, an open middle
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float t = a / PI2 * 4.0 + r * 1.5 - u_t * 0.35;
	float n = fbm(vec2(a * 2.2 - u_t * 0.9, r * 5.0));
	float s = abs(fract(t) - 0.5) * 2.0;
	float f = s * 0.75 + n * 0.6;
	float on = smoothstep(0.28, 0.6, r) * smoothstep(1.0, 0.965, r + (n - 0.5) * 0.05) * step(r, g);
	put(m, u_tint.rgb * 0.45, on * smoothstep(0.55, 0.95, f) * 0.6, 0.0);
	put(m, u_tint.rgb, on * smoothstep(0.92, 1.0, f) * 0.75, 0.15);
	// the bound: bone slivers standing round it
	float c = fract(a / PI2 * 40.0);
	float h = hash21(vec2(floor(a / PI2 * 40.0), 5.0));
	put(m, u_tint2.rgb, step(0.93 + 0.04 * h, r) * step(r, 1.0) * step(abs(c - 0.5), 0.2) * g, 0.0);
	return m;
}

float gargoyle(vec2 p) {   // wings spread, horned head, claws; < 0 inside
	p.x = abs(p.x);
	float d = length(p * vec2(1.5, 0.9) - vec2(0.0, 0.02)) - 0.2;
	d = min(d, length(p - vec2(0.0, 0.3)) - 0.12);
	d = min(d, seg(p, vec2(0.07, 0.36), vec2(0.16, 0.52)) - 0.03);
	// the wing: a fan of three scallops under a long arm
	float arm = p.y - (0.32 + 0.32 * sin(p.x * 2.6));
	float w = p.x / 0.92;
	float low = -0.12 + 0.2 * w - 0.16 * abs(sin(p.x * 9.6));
	float wing = max(max(arm, low - p.y), max(p.x - 0.92, 0.08 - p.x));
	d = min(d, wing);
	d = min(d, seg(p, vec2(0.08, -0.15), vec2(0.17, -0.42)) - 0.05);
	d = min(d, abs(p.x) + max(-0.2 - p.y, 0.0) * 0.0 + step(-0.18, p.y) + step(p.y, -0.62) - 0.035);
	return d;
}

vec4 slab(vec2 p, float r, float g, float fw) {
	// Stone Form: grave paving cracked under the shape of the thing that fell on it.
	// u_r.x = 1 is its warning: the winged shadow swelling on the stones
	vec4 m = vec4(0.0);
	vec2 q = p * vec2(3.4, 5.1);
	q.x += 0.5 * mod(floor(q.y), 2.0);
	vec2 id = floor(q);
	vec2 c = (id + 0.5 - vec2(0.5 * mod(id.y, 2.0), 0.0)) / vec2(3.4, 5.1);
	float h = hash21(id + u_seed);
	vec2 f = abs(fract(q) - 0.5);
	float gap = min((0.5 - f.x) / 3.4, (0.5 - f.y) / 5.1);
	float on = step(length(c), 1.0) * smoothstep(1.0 + fw, 1.0 - fw, r);
	if (u_r.x > 0.5) {
		put(m, u_tint.rgb * 0.8, on * smoothstep(0.018, 0.008, gap) * 0.75, 0.0);
		float d = gargoyle(p / max(g, 0.06));
		put(m, vec3(0.03, 0.025, 0.06), smoothstep(0.03, -0.02, d) * 0.88, 0.0);
		put(m, u_tint2.rgb, band(d, 0.022, fw * 1.6), 0.15);
		put(m, u_tint2.rgb, band(r - 0.98, 0.018, fw) * step(0.22, fract(atan(p.x, p.y) / PI2 * 4.0 + 0.11)), 0.1);
		return m;
	}
	vec3 v = voro(p * 3.0 + u_seed, 1.0);
	float crack = smoothstep(0.03, 0.012, v.y) * smoothstep(1.05, 0.2, r);
	put(m, vec3(0.09, 0.09, 0.12), on, 0.0);
	put(m, u_tint.rgb * (0.6 + 0.55 * h) * (0.9 + 0.2 * vnoise(p * 20.0)), on * smoothstep(0.008, 0.02, gap), 0.0);
	put(m, vec3(0.05, 0.05, 0.08), on * crack, 0.0);
	float d = gargoyle(p * 1.12);
	put(m, vec3(0.07, 0.06, 0.12), smoothstep(0.01, -0.015, d) * 0.92, 0.0);
	put(m, u_tint2.rgb, band(d, 0.02, fw) * (1.0 - smoothstep(0.3, 0.8, u_t / u_life)), 0.35);
	return m;
}

vec4 grave(vec2 p, float r, float g, float fw) {
	// a coffin-shaped plot of turned earth
	vec4 m = vec4(0.0);
	float w = p.y > 0.25 ? mix(0.62, 0.4, (p.y - 0.25) / 0.7) : mix(0.36, 0.62, (p.y + 0.95) / 1.2);
	float d = max(abs(p.x) - w, abs(p.y) - 0.95);
	float n = fbm(p * 6.0 + u_seed);
	put(m, vec3(0.13, 0.12, 0.14) * (0.7 + 0.8 * n), fillin(d + (n - 0.5) * 0.06, fw) * g, 0.0);
	put(m, u_tint.rgb, band(d + 0.04, 0.035, fw) * g, 0.15);
	float c = band(p.x + 0.12 * sin(p.y * 9.0), 0.03, fw) * step(abs(p.y), 0.8 * g);
	put(m, u_tint2.rgb, c, 0.4);
	return m;
}

vec4 leafring(vec2 p, float r, float g, float fw) {
	// broad leaves lying open round a spot (Sprout, Nature's Call)
	vec4 m = vec4(0.0);
	for (int k = 1; k >= 0; k--) {
		vec3 s = spoke(rot(p, float(k) * 0.4), 8.0);
		float l = (k == 1 ? 0.98 : 0.7) * g;
		float d = leaf(vec2(s.x - 0.1, s.y), max(l - 0.1, 0.02), 0.2 * l);
		put(m, u_tint.rgb * 0.35, fillin(d - 0.03, fw), 0.0);
		put(m, mix(u_tint.rgb, u_tint2.rgb, k == 0 ? 0.7 : step(0.0, s.y) * 0.4), fillin(d, fw), 0.0);
		put(m, u_tint.rgb * 0.45, band(s.y, 0.012, fw) * fillin(d, fw), 0.0);
	}
	return m;
}

void fragment() {
	vec2 p = pp;
	float r = length(p);
	float fw = fwidth(p.x) + fwidth(p.y) + 0.0015;
	float g = u_grow > 0.0 ? clamp(u_t / u_grow, 0.0, 1.0) : 1.0;
	float e = u_look == 12 && u_r.x > 0.5 ? g : 1.0 - (1.0 - g) * (1.0 - g);
	vec4 m;
	switch (u_look) {
		case 0: m = vines(p, r, e, fw); break;
		case 1: m = thicket(p, r, e, fw); break;
		case 2: m = roots(p, r, e, fw); break;
		case 3: m = pawprint(p, r, e, fw); break;
		case 4: m = roar(p, r, e, fw); break;
		case 5: m = wind(p, r, e, fw); break;
		case 6: m = gust(p, r, e, fw); break;
		case 7: m = gashes(p, r, e, fw); break;
		case 8: m = rift(p, r, e, fw); break;
		case 9: m = hexeye(p, r, e, fw); break;
		case 10: m = mist(p, r, e, fw); break;
		case 11: m = leafring(p, r, e, fw); break;
		case 12: m = slab(p, r, e, fw); break;
		default: m = grave(p, r, e, fw); break;
	}
	put(m, u_rim.rgb, band(r - 0.985, 0.014, fw) * u_rim.a, 0.1);
	float f = u_fade * clamp((u_life - u_t) / max(u_out, 0.001), 0.0, 1.0) * u_tint.a;
	f *= standing(p, r);
	ALBEDO = m.rgb * f * 1.28;   // the filmic curve greys a plain white
	ALPHA = m.a * f;
}
