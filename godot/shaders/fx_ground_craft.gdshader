// Ground marks made by hands: steel, powder, glass, bells, arenas (fx_ground.gdshaderinc; FxKit.C_*).
shader_type spatial;
#include "res://shaders/fx_ground.gdshaderinc"

vec4 helix(vec2 p, float r, float g, float fw) {
	// Counter Helix: three long curved cuts wheeling round him
	vec4 m = vec4(0.0);
	vec2 q = rot(p, -u_t * u_r.x);
	float a = atan(q.x, q.y);
	for (int k = 0; k < 3; k++) {
		float t = fract((a + float(k) * PI2 / 3.0) / PI2 + 1.0);
		// a blade's trail: widest and outermost at its head, dying away behind
		float tail = smoothstep(0.0, 0.3, t) * step(t, 0.31);
		float mid = 0.97 - 0.5 * pow(1.0 - t / 0.31, 1.6) * step(t, 0.31);
		float w = 0.15 * tail;
		float d = max(mid - w - r, r - mid);
		put(m, u_tint.rgb * 0.5, fillin(d, fw) * step(0.02, tail) * 0.85, 0.0);
		put(m, u_tint.rgb, fillin(max(mid - w * 0.55 - r, r - mid), fw) * step(0.02, tail), 0.1);
		put(m, u_tint2.rgb, fillin(max(mid - w * 0.14 - r, r - mid), fw) * step(0.05, tail), 0.25);
	}
	float c = fract(atan(p.x, p.y) / PI2 * 30.0 - u_t * 2.0);
	put(m, u_tint.rgb, band(r - 0.985, 0.015, fw) * step(c, 0.5), 0.1);
	return m;
}

vec4 jaws(vec2 p, float r, float g, float fw) {
	// Berserker's Call: iron teeth closing in from the true edge
	vec4 m = vec4(0.0);
	for (int k = 0; k < 2; k++) {
		float n = 16.0;
		vec3 s = spoke(rot(p, float(k) * PI2 / n * 0.5), n);
		float len = (k == 0 ? 0.62 : 0.38) * (0.25 + 0.75 * g);
		float w = 0.17 * (s.x - (1.0 - len)) / len;
		float d = abs(s.y) - w;
		float on = step(1.0 - len, s.x) * step(r, 1.0);
		put(m, vec3(0.1, 0.02, 0.02), fillin(d - 0.02, fw) * on * 0.9, 0.0);
		put(m, mix(u_tint.rgb * 0.55, u_tint.rgb, step(0.0, s.y)), fillin(d, fw) * on, 0.0);
		put(m, u_tint2.rgb, fillin(abs(d + 0.012) - 0.011, fw) * on, 0.15);
	}
	return m;
}

vec4 cut(vec2 p, float r, float g, float fw) {
	// one split along +y (Culling Blade); u_r.x = 1 crosses it with another (Mortessa)
	vec4 m = vec4(0.0);
	for (int k = 0; k < (u_r.x > 0.5 ? 2 : 1); k++) {
		vec2 q = u_r.x > 0.5 ? rot(p, k == 0 ? 0.72 : -0.72) : p;
		float y = q.y * 0.5 + 0.5;
		float bow = u_r.x > 0.5 ? 0.12 * (k == 0 ? 1.0 : -1.0) * (1.0 - q.y * q.y) : 0.04 * sin(q.y * 12.0);
		float w = (u_r.x > 0.5 ? 0.05 : 0.11) * (1.0 - q.y * q.y);
		float d = abs(q.x - bow) - w;
		float on = step(y, g) * step(abs(q.y), 1.0);
		put(m, u_tint.rgb, fillin(d - 0.04, fw) * on, 0.1);
		put(m, vec3(0.04, 0.02, 0.03), fillin(d, fw) * on, 0.0);
		put(m, u_tint2.rgb, fillin(abs(d) - 0.012, fw) * on, 0.2);
	}
	return m;
}

vec4 powder(vec2 p, float r, float g, float fw) {
	// Scatter Shot: a 60 degree fan of shot furrows and powder burn, pocked at its far edge
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y) / 0.5236;         // -1..1 across the cone
	float in_ = smoothstep(1.0, 0.985, abs(a)) * step(0.0, p.y);
	float n = vnoise(vec2(a * 9.0, r * 4.0));
	float edge = 1.0 - 0.06 * vnoise(vec2(a * 14.0, 3.0));
	float on = in_ * step(r, edge) * step(r, g);
	put(m, vec3(0.09, 0.075, 0.065), on * smoothstep(1.0, 0.0, r) * (0.55 + 0.5 * n), 0.0);
	float lane = a * 6.5;
	float h = hash21(vec2(floor(lane), 2.0));
	float f = abs(fract(lane) - 0.5) * 2.0;
	float run = step(0.12 + 0.3 * h, r) * step(r, 0.72 + 0.26 * h);
	put(m, vec3(0.06, 0.05, 0.045), on * run * smoothstep(0.42, 0.3, f), 0.0);
	float hot = 1.0 - smoothstep(0.05, 0.45, u_t / u_life);
	put(m, mix(u_tint.rgb * 0.8, u_tint2.rgb, hot), on * run * smoothstep(0.2, 0.1, f) * (0.3 + 0.7 * hot), 0.3 * hot);
	vec2 c = vec2((fract(lane) - 0.5) * 0.16 * r, r - (0.72 + 0.26 * h));
	put(m, vec3(0.05, 0.04, 0.04), in_ * step(r, g) * fillin(length(c) - 0.035, fw), 0.0);
	put(m, u_tint.rgb, in_ * smoothstep(0.96, 0.985, abs(a)) * step(r, g) * step(0.25, fract(r * 9.0)) * 0.8, 0.0);
	return m;
}

vec4 cog(vec2 p, float r, float g, float fw) {
	// Clockwork Grenade: the toothed wheel of its clock, the hand sweeping to zero
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float f = abs(fract(a / PI2 * 14.0) - 0.5) * 2.0;
	float edge = mix(0.86, 1.0, smoothstep(0.42, 0.5, f));
	float k = fract(a / PI2 + 1.0);
	put(m, vec3(0.12, 0.08, 0.05), fillin(r - edge, fw) * 0.45, 0.0);
	put(m, u_tint.rgb * 0.9, fillin(abs(r - edge + 0.05) - 0.05, fw), 0.0);
	put(m, u_tint.rgb * 1.1, step(k, g) * fillin(r - 0.7, fw) * step(0.16, r) * 0.7, 0.0);
	put(m, u_tint2.rgb, band(r - 0.74, 0.018, fw), 0.1);
	float tick = abs(fract(a / PI2 * 12.0 + 0.5) - 0.5) * PI2 / 12.0 * r;
	put(m, u_tint2.rgb, fillin(tick - 0.02, fw) * step(0.56, r) * step(r, 0.68), 0.1);
	vec2 q = rot(p, g * PI2);
	put(m, vec3(0.1, 0.05, 0.02), fillin(max(abs(q.x) - 0.055, abs(q.y - 0.33) - 0.36), fw), 0.0);
	put(m, u_tint2.rgb, fillin(max(abs(q.x) - 0.03 * (1.2 - q.y), abs(q.y - 0.33) - 0.33), fw), 0.2);
	put(m, u_tint.rgb, fillin(r - 0.12, fw), 0.0);
	return m;
}

vec4 crosshair(vec2 p, float r, float g, float fw) {
	// Big Bertha: a gunner's sight: ranging marks, and brackets walking in to the hit
	vec4 m = vec4(0.0);
	float ax = min(abs(p.x), abs(p.y));
	float al = max(abs(p.x), abs(p.y));
	float blink = 0.75 + 0.25 * step(0.5, fract(u_t * (3.0 + 7.0 * g)));
	put(m, vec3(0.12, 0.03, 0.02), smoothstep(1.0, 0.98, r) * 0.25, 0.0);
	// hatching fills the blast out to its true edge as the shell comes down
	float hatch = step(0.5, fract((p.x + p.y) * 7.0));
	put(m, u_tint.rgb * 0.85, smoothstep(g + fw, g - fw, r) * hatch * 0.55, 0.0);
	put(m, u_tint.rgb, band(r - 0.97, 0.03, fw) * step(0.1, fract(atan(p.x, p.y) / PI2 * 4.0 + 0.05)) * blink, 0.15);
	float tick = step(abs(fract(al * 8.0) - 0.5), 0.13) * step(ax, 0.07);
	put(m, u_tint2.rgb, max(fillin(ax - 0.013, fw), tick) * step(0.12, al) * step(al, 0.94), 0.1);
	float b = mix(0.98, 0.2, g);       // the brackets
	vec2 q = abs(rot(p, 0.0));
	float box = max(q.x, q.y) - b * 0.707;
	float corner = step(b * 0.707 * 0.45, min(q.x, q.y));
	put(m, u_tint2.rgb, fillin(abs(box) - 0.024, fw) * corner, 0.2);
	put(m, u_tint.rgb, fillin(r - 0.045, fw) * blink, 0.3);
	return m;
}

vec4 pocks(vec2 p, float r, float g, float fw) {
	// Shrapnel: the ground stitched with fresh holes, staked out by short dashes
	vec4 m = vec4(0.0);
	put(m, vec3(0.2, 0.16, 0.12), smoothstep(1.0, 0.8, r) * 0.28, 0.0);
	for (int k = 0; k < 2; k++) {
		vec2 q = p * (k == 0 ? 3.8 : 5.4) + float(k) * 3.7;
		vec2 id = floor(q);
		vec2 h = hash22(id + 11.0 * float(k));
		float t = fract(u_t * 0.55 + h.x);
		float turn = floor(u_t * 0.55 + h.x);
		vec2 c = fract(q) - 0.5 - (hash22(id + turn * 3.1) - 0.5) * 0.34;
		float d = length(c);
		float s = 0.1 + 0.07 * h.y;
		float in_ = step(length((id + 0.5 - float(k) * 3.7) / (k == 0 ? 3.8 : 5.4)), 0.94) * smoothstep(1.0, 0.8, t) * step(0.3, h.x);
		float star = abs(sin(atan(c.x, c.y) * 4.0 + h.y * 6.0));
		put(m, vec3(0.42, 0.33, 0.24), in_ * smoothstep(s * (1.5 + star), s * (1.1 + star * 0.8), d) * 0.75, 0.0);
		put(m, vec3(0.05, 0.04, 0.035), in_ * smoothstep(s + 0.03, s - 0.03, d), 0.0);
		put(m, u_tint2.rgb, in_ * smoothstep(0.16, 0.0, t) * smoothstep(s * 2.2, 0.0, d), 0.6);
	}
	float c = fract(atan(p.x, p.y) / PI2 * 20.0);
	put(m, u_tint.rgb, step(0.9, r) * step(r, 1.0) * step(abs(c - 0.5), 0.1), 0.0);
	put(m, u_tint.rgb, band(r - 0.985, 0.015, fw) * step(abs(c - 0.5), 0.28), 0.0);
	return m;
}

vec4 cry(vec2 p, float r, float g, float fw) {
	// Shrike Cry: broken arcs of sound, heaviest the way she faces (+y)
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	float front = 0.5 + 0.5 * cos(a);
	for (int k = 0; k < 4; k++) {
		float at = 1.0 - 0.21 * float(k);
		float on = step(at, g * 1.02 + 0.02);
		float n = 7.0 + float(k) * -1.0;
		float gap = abs(fract(a / PI2 * n + 0.29 * float(k)) - 0.5) * 2.0;
		float w = (0.026 + 0.032 * front * front) * (1.0 - 0.12 * float(k));
		float d = max(at - w * 2.0 - r, r - at) ;
		put(m, mix(u_tint.rgb, u_tint2.rgb, front), fillin(d, fw) * on * smoothstep(0.9, 0.84, gap) * (0.4 + 0.6 * front), 0.1);
		put(m, vec3(0.16, 0.12, 0.2), fillin(abs(r - at + w * 2.2) - 0.012, fw) * on * smoothstep(0.9, 0.84, gap), 0.0);
	}
	return m;
}

vec4 spears(vec2 p, float r, float g, float fw) {
	// Overwhelming Odds: a wedge of gilt rays, one under every spear of the volley
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y) / 0.5236;
	float in_ = smoothstep(1.0, 0.985, abs(a)) * step(0.0, p.y);
	float lane = (a * 0.5 + 0.5) * 7.0;
	float f = abs(fract(lane) - 0.5) * 2.0;
	float on = in_ * smoothstep(1.0, 0.99, r) * step(r, g);
	put(m, u_tint.rgb * (mod(floor(lane), 2.0) < 0.5 ? 0.42 : 0.8), on * smoothstep(0.1, 0.3, r) * 0.8, 0.0);
	put(m, u_tint2.rgb, on * smoothstep(0.86, 0.93, f) * 0.9, 0.0);
	float tip = 1.0 - 0.14 * f;
	put(m, u_tint2.rgb, on * smoothstep(tip - 0.035, tip - 0.02, r), 0.1);
	return m;
}

vec4 arena(vec2 p, float r, float g, float fw) {
	// Duel: raked sand inside a key-patterned curb
	vec4 m = vec4(0.0);
	float n = fbm(p * 8.0 + u_seed);
	float rake = 0.5 + 0.5 * sin(r * 60.0 + (n - 0.5) * 3.0);
	float s = smoothstep(g + 0.02, g - 0.02, r);
	put(m, u_tint.rgb * (0.78 + 0.22 * n + 0.12 * rake), s * smoothstep(0.86, 0.84, r) * 0.82, 0.0);
	float a = atan(p.x, p.y) / PI2 * 28.0;
	float b = (r - 0.85) / 0.15;
	float f = fract(a);
	float key = 0.0;
	if (b > 0.0 && b < 1.0) {        // a meander: two steps up, two across
		float up = step(b, 0.25) + step(0.75, b);
		key = f < 0.5 ? step(0.62, b) + step(f, 0.14) * step(0.2, b) + step(0.36, f) * step(0.2, b)
			: step(b, 0.34) * step(0.0, up + 1.0);
		key = clamp(key, 0.0, 1.0);
	}
	float in_ = step(0.85, r) * smoothstep(1.0 + fw, 1.0 - fw, r) * s;
	put(m, vec3(0.34, 0.06, 0.05), in_, 0.0);
	put(m, u_tint2.rgb, in_ * key, 0.0);
	// the crossed blades at its middle
	for (int k = 0; k < 2; k++) {
		vec2 q = rot(p, k == 0 ? 0.8 : -0.8);
		float d = abs(q.x) - 0.028 * step(-0.42, q.y) * smoothstep(0.52, 0.4, q.y);
		d = min(d, max(abs(q.y + 0.27) - 0.02, abs(q.x) - 0.1));
		put(m, vec3(0.4, 0.22, 0.12), fillin(d, fw) * step(abs(q.y), 0.5) * s * 0.75, 0.0);
	}
	return m;
}

vec3 pane(float h, vec3 a, vec3 b) {   // stained glass: the two house colours, gold and blue
	return h < 0.34 ? a : (h < 0.6 ? b : (h < 0.8 ? vec3(1.0, 0.72, 0.2) : vec3(0.16, 0.42, 0.95)));
}

vec4 rosewindow(vec2 p, float r, float g, float fw) {
	// Shardstrike: a leaded rose window, its panes lighting from the heart to the rim
	vec4 m = vec4(0.0);
	vec3 s = spoke(p, 12.0);
	vec3 c = vec3(0.16, 0.11, 0.14);
	float lead = 8.0;
	float id = 0.0, lit;
	float d0 = abs(r - 0.2);
	vec3 half_ = spoke(rot(p, PI2 / 24.0), 12.0);
	float petal = leaf(vec2(s.x - 0.2, s.y), 0.5, 0.115);
	float rond = length(vec2(half_.x - 0.82, half_.y)) - 0.1;
	if (r < 0.2) { id = 1.0; }
	else if (petal < 0.0) { id = 2.0 + s.z; }
	else if (rond < 0.0) { id = 20.0 + half_.z; }
	else { id = r < 0.62 ? 40.0 + half_.z : 60.0 + s.z; }
	lead = min(min(d0, abs(petal)), min(abs(rond), abs(r - 0.955)));
	lit = smoothstep(0.0, 0.12, g * 1.15 - r * 0.95 - 0.08 * hash21(vec2(id, 3.0)));
	vec3 col = pane(hash21(vec2(id, u_seed)), u_tint.rgb, u_tint2.rgb);
	float on = smoothstep(1.0 + fw, 1.0 - fw, r);
	put(m, mix(col * 0.28, col * (0.85 + 0.3 * vnoise(p * 12.0)), lit), on * mix(0.45, 0.88, lit), 0.1 * lit);
	put(m, vec3(0.06, 0.04, 0.07), smoothstep(0.019 + fw, 0.019 - fw, lead) * on, 0.0);
	put(m, vec3(0.93, 0.8, 0.5), band(r - 0.977, 0.022, fw), 0.0);
	return m;
}

vec4 prism(vec2 p, float r, float g, float fw) {
	// Refraction: light split over a floor of triangles, colours sliding across it
	vec4 m = vec4(0.0);
	vec2 q = p * 4.5;
	vec2 sk = vec2(q.x - q.y * 0.57735, q.y * 1.1547);
	vec2 id = floor(sk);
	vec2 f = fract(sk);
	float up = step(1.0, f.x + f.y);
	vec2 cs = id + mix(vec2(0.333), vec2(0.667), up);
	vec2 c = vec2(cs.x + cs.y * 0.5, cs.y * 0.8660) / 4.5;
	float e = min(min(up > 0.5 ? 1.0 - f.x : f.x, up > 0.5 ? 1.0 - f.y : f.y), abs(1.0 - f.x - f.y));
	float on = step(length(c), min(0.95, g * 1.1)) * smoothstep(1.0 + fw, 1.0 - fw, r);
	float w = fract(dot(c, vec2(0.8, 0.6)) * 0.9 - u_t * 0.28 + 0.12 * hash21(id + up * 7.0));
	vec3 col = w < 0.2 ? u_tint.rgb : (w < 0.4 ? vec3(0.98, 0.86, 0.5) : (w < 0.6 ? vec3(0.5, 0.9, 0.85) : u_tint2.rgb));
	float bright = step(w, 0.6);
	put(m, col * (0.65 + 0.35 * hash21(id + up * 3.0)), on * (0.16 + 0.5 * bright), 0.1);
	put(m, vec3(1.0, 0.97, 1.0), on * smoothstep(0.05 + fw * 4.5, 0.05 - fw * 4.5, e) * 0.75, 0.1);
	put(m, u_tint.rgb, band(r - 0.985, 0.013, fw) * g, 0.1);
	return m;
}

vec4 cage(vec2 p, float r, float g, float fw) {
	// Kinetic Field: a twelve-sided frame, its struts pressing inward
	vec4 m = vec4(0.0);
	// its corners lie along +x every 30 degrees, like the sim's walls
	vec3 s = spoke(rot(p, PI2 / 24.0), 12.0);
	float poly = s.x / cos(PI2 / 24.0);
	float edge = poly * cos(PI2 / 24.0);
	put(m, u_tint.rgb * 0.5, step(edge, 0.966) * smoothstep(0.4, 0.95, edge) * 0.35 * g, 0.0);
	put(m, u_tint2.rgb, band(edge - 0.8, 0.014, fw) * g, 0.1);
	put(m, u_tint2.rgb, band(edge - 0.74, 0.007, fw) * g, 0.1);
	vec3 k = spoke(p, 12.0);
	float l = mix(0.95, 0.5 - 0.16 * mod(k.z, 2.0), g);
	float w = 0.05 * (k.x - l) / 0.45;
	put(m, u_tint.rgb, fillin(abs(k.y) - w, fw) * step(l, k.x) * step(edge, 0.8), 0.15);
	vec2 q = vec2(s.x - 0.885, s.y);
	float d = abs(q.x) * 1.3 + abs(q.y) * 0.75 - 0.075;
	put(m, mix(u_tint.rgb, u_tint2.rgb, step(0.0, q.x)), fillin(d, fw) * g, 0.1);
	return m;
}

vec4 filigree(vec2 p, float r, float g, float fw) {
	// Choir of Bells, Hallowed Grave: engraved bands, the toll rolling outward through them
	vec4 m = vec4(0.0);
	float a = atan(p.x, p.y);
	for (int k = 0; k < 3; k++) {
		float at = 0.3 + 0.3 * float(k);
		float n = 12.0 + 12.0 * float(k);
		float on = smoothstep(0.0, 0.06, g - at + 0.04);
		float hot = smoothstep(0.22, 0.0, abs(g * 1.15 - at)) * 0.6;
		float f = abs(fract(a / PI2 * n) - 0.5) * 2.0;
		float x = (r - at) / 0.085;
		float lace = abs(x + 0.75 - 1.1 * sqrt(max(1.0 - f * f, 0.0)));     // scallops
		float line = min(abs(x - 0.75), abs(x + 0.95));
		float dots = length(vec2((f - 1.0) * PI2 / n * r * 0.5 / 0.085, x - 0.15)) - 0.2;
		float in_ = step(abs(x), 1.1) * on;
		put(m, u_tint.rgb * 0.5, in_ * step(abs(x), 0.95) * 0.35, 0.0);
		put(m, mix(u_tint.rgb, u_tint2.rgb, hot), in_ * (1.0 - smoothstep(0.1, 0.1 + fw / 0.07, min(line, lace))), 0.1 + hot * 0.4);
		put(m, u_tint2.rgb, in_ * fillin(dots, fw / 0.07), 0.1 + hot * 0.4);
	}
	// small crosses between the bands
	vec3 s = spoke(p, 12.0);
	vec2 q = abs(vec2(s.x - (mod(s.z, 2.0) < 0.5 ? 0.45 : 0.75), s.y));
	float c = max(min(q.x, q.y) - 0.009, max(q.x, q.y) - 0.04);
	put(m, u_tint2.rgb, fillin(c, fw) * smoothstep(0.0, 0.1, g - s.x), 0.15);
	return m;
}

vec4 stave(vec2 p, float r, float g, float fw) {
	// Peal (along +y): five lines of a stave rippling out, its notes riding them
	vec4 m = vec4(0.0);
	float y = p.y * 0.5 + 0.5;
	float ratio = u_half.y / u_half.x;
	float z = y * ratio;
	float fx = fwidth(p.x) * 1.2;
	float on = step(y, g) * smoothstep(0.0, 0.05, y);
	float bend = 0.2 * sin(z * 1.5 - u_t * 7.0);
	float front = smoothstep(0.35, 0.0, g - y);
	put(m, u_tint.rgb * 0.35, on * smoothstep(1.0, 0.9, abs(p.x)) * 0.35, 0.0);
	for (int i = 0; i < 5; i++) {
		float c = (float(i) - 2.0) * 0.33 + bend;
		put(m, mix(u_tint.rgb, u_tint2.rgb, front), band(p.x - c, 0.035, fx) * on * step(abs(p.x), 1.0), 0.1 + 0.2 * front);
	}
	float n = z * 0.62;
	float h = hash21(vec2(floor(n), 8.0));
	vec2 q = vec2(p.x - (floor(h * 4.0) - 1.5) * 0.33 - bend, (fract(n) - 0.5) / 0.62);
	float head = length(rot(q, 0.5) * vec2(1.0, 1.5)) - 0.2;
	float stem = max(abs(q.y - 0.17) - 0.04, abs(q.x - 0.4) - 0.45);
	put(m, u_tint2.rgb, fillin(min(head, stem), fx * 1.5) * on, 0.1);
	return m;
}

vec4 arms(vec2 p, float r, float g, float fw) {
	// Svardan's arms: a square-cut field, quartered
	vec4 m = vec4(0.0);
	vec2 q = rot(p, 0.7854);
	float sq = max(abs(q.x), abs(q.y));
	float half_ = 0.69 * g;
	put(m, u_tint.rgb * (q.x * q.y > 0.0 ? 0.85 : 0.35), fillin(sq - half_, fw) * 0.8, 0.0);
	float cr = min(abs(q.x), abs(q.y)) - 0.05 - 0.07 * smoothstep(0.3, 0.65, sq);
	put(m, u_tint2.rgb, fillin(cr, fw) * fillin(sq - half_ * 0.86, fw), 0.1);
	put(m, u_tint2.rgb, band(sq - half_, 0.035, fw), 0.1);
	return m;
}

vec4 laurel(vec2 p, float r, float g, float fw) {
	// Press the Attack: a laurel closing round his feet
	vec4 m = vec4(0.0);
	float side = sign(p.x + 0.0001);
	vec2 q = vec2(abs(p.x), p.y);
	float a = atan(q.x, -q.y) / 3.14159;         // 0 at his back, 1 ahead
	put(m, u_tint.rgb * 0.6, band(r - 0.76, 0.018, fw) * step(a, 0.9 * g), 0.0);
	float t = a * 11.0;
	float f = fract(t) - 0.5;
	for (int k = 0; k < 2; k++) {
		vec2 l = vec2(f * 0.22, (r - 0.76) * (k == 0 ? 1.0 : -1.0));
		l = rot(l, -0.7);
		float d = leaf(vec2(l.y + 0.0, l.x), 0.24, 0.06);
		put(m, mix(u_tint.rgb, u_tint2.rgb, float(k)), fillin(d, fw) * step(a, 0.9 * g) * step(0.05, a), 0.0);
	}
	return m;
}

vec4 blast(vec2 p, float r, float g, float fw) {
	// Kardun's charges: a black hole in the turf and the earth it threw, in straight spokes
	vec4 m = vec4(0.0);
	if (u_r.x > 0.5) {   // the Clockwork Grenade burns its own wheel into the ground
		float a = atan(p.x, p.y) / PI2 * 14.0;
		float tooth = smoothstep(0.2, 0.28, abs(fract(a) - 0.5));
		float rim = mix(0.98, 0.83, tooth) * (0.4 + 0.6 * g);
		float cool = smoothstep(0.08, 0.55, u_t / u_life);
		vec3 k = spoke(p, 5.0);
		float hole = max(max(0.3 - k.x, k.x - 0.6), abs(k.y) - 0.42 * k.x);
		float d = max(r - rim, -hole);
		put(m, vec3(0.08, 0.065, 0.055) * (0.8 + 0.6 * vnoise(p * 14.0)), fillin(d, fw) * 0.92, 0.0);
		put(m, mix(u_tint2.rgb, u_tint.rgb * 0.7, cool), fillin(abs(d + 0.02) - 0.016, fw), 0.2 * (1.0 - cool));
		put(m, mix(u_tint2.rgb, u_tint.rgb * 0.6, cool), band(r - 0.17, 0.02, fw), 0.2 * (1.0 - cool));
		return m;
	}
	vec3 s = spoke(p, 22.0);
	float h = hash21(vec2(s.z, floor(u_seed * 7.0)));
	float l = (0.62 + 0.38 * h) * g;
	float w = 0.028 + 0.05 * h * s.x;
	float n = vnoise(p * 14.0);
	put(m, vec3(0.1, 0.085, 0.075), smoothstep(0.62, 0.3, r + (n - 0.5) * 0.2) * 0.9 * g, 0.0);
	put(m, vec3(0.13, 0.1, 0.08), fillin(abs(s.y) - w - 0.02, fw) * step(s.x, l), 0.0);
	put(m, u_tint2.rgb * (0.6 + 0.5 * n), fillin(abs(s.y) - w * 0.55, fw) * step(s.x, l - 0.02) * step(0.34, s.x), 0.0);
	float hot = 1.0 - smoothstep(0.08, 0.5, u_t / u_life);
	float core = r - 0.2 - 0.06 * n;
	put(m, vec3(0.02), fillin(core - 0.06, fw), 0.0);
	put(m, u_tint.rgb, fillin(abs(core - 0.05) - 0.035, fw) * (0.35 + 0.65 * hot), 0.3 * hot);
	// clods lying along the true edge
	vec2 c = vec2(s.x - 0.94, s.y);
	put(m, vec3(0.12, 0.09, 0.07), fillin(length(c) - 0.035 - 0.025 * h, fw) * step(0.94, g), 0.0);
	return m;
}

void fragment() {
	vec2 p = pp;
	float r = length(p);
	float fw = fwidth(p.x) + fwidth(p.y) + 0.0015;
	float g = u_grow > 0.0 ? clamp(u_t / u_grow, 0.0, 1.0) : 1.0;
	// a warning's clock runs true; everything else eases out
	float e = u_look == 4 || u_look == 5 || u_look == 10 ? g : 1.0 - (1.0 - g) * (1.0 - g);
	vec4 m;
	switch (u_look) {
		case 0: m = helix(p, r, e, fw); break;
		case 1: m = jaws(p, r, e, fw); break;
		case 2: m = cut(p, r, e, fw); break;
		case 3: m = powder(p, r, e, fw); break;
		case 4: m = cog(p, r, e, fw); break;
		case 5: m = crosshair(p, r, e, fw); break;
		case 6: m = pocks(p, r, e, fw); break;
		case 7: m = cry(p, r, e, fw); break;
		case 8: m = spears(p, r, e, fw); break;
		case 9: m = arena(p, r, e, fw); break;
		case 10: m = rosewindow(p, r, e, fw); break;
		case 11: m = prism(p, r, e, fw); break;
		case 12: m = cage(p, r, e, fw); break;
		case 13: m = filigree(p, r, e, fw); break;
		case 14: m = stave(p, r, e, fw); break;
		case 15: m = arms(p, r, e, fw); break;
		case 16: m = laurel(p, r, e, fw); break;
		default: m = blast(p, r, e, fw); break;
	}
	put(m, u_rim.rgb, band(r - 0.985, 0.014, fw) * u_rim.a, 0.1);
	float f = u_fade * clamp((u_life - u_t) / max(u_out, 0.001), 0.0, 1.0) * u_tint.a;
	f *= standing(p, r);
	ALBEDO = m.rgb * f * 1.28;   // the filmic curve greys a plain white
	ALPHA = m.a * f;
}
