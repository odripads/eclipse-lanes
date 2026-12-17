// See-through spell matter: flames, ghosts, glass, blade arcs, smoke, sound and light.
// Output is premultiplied: alpha 0 adds light, alpha 1 paints over, so one blend state (and
// one pipeline) serves them all. UV runs across (x) and along (y) each mesh.
shader_type spatial;
render_mode skip_vertex_transform, unshaded, cull_disabled, blend_premul_alpha, depth_draw_never, fog_disabled, shadows_disabled;
#include "res://shaders/fx_motion.gdshaderinc"
#include "res://shaders/fx_noise.gdshaderinc"

instance uniform vec4 u_r = vec4(0.0); // looks' own numbers

varying float age;
varying float rnd;
varying vec3 wn;
varying vec3 wp;

void vertex() {
	vec3 v = VERTEX;
	vec3 n = NORMAL;
	mat4 m = MODEL_MATRIX;
	if (u_look == 0 || u_look == 4 || u_look == 9) {  // flame (turns about the vertical), smoke and glow (face the eye)
		// the card is in xy: give it the camera's own right (and up)
		vec3 o = m[3].xyz;
		vec3 right = normalize(INV_VIEW_MATRIX[0].xyz);
		vec3 up = u_look == 0 ? normalize(m[1].xyz) : normalize(INV_VIEW_MATRIX[1].xyz);
		float sx = length(m[0].xyz), sy = length(m[1].xyz);
		right = normalize(right - up * dot(right, up));
		m[0] = vec4(right * sx, 0.0);
		m[1] = vec4(up * sy, 0.0);
		m[2] = vec4(normalize(cross(right, up)) * length(m[2].xyz), 0.0);
	}
	age = fx_move(v, n, m, INSTANCE_CUSTOM);
	rnd = INSTANCE_CUSTOM.y;
	wn = n;
	wp = v;
	vec4 view = VIEW_MATRIX * vec4(v, 1.0);
	VERTEX = view.xyz;
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
}

void fragment() {
	vec3 rgb = vec3(0.0);
	float a = 0.0;      // how much light gets through it: what is painted
	float add = 0.0;    // and how much of it is light on top
	vec2 uv = UV;
	float fres = 1.0 - abs(dot(normalize(NORMAL), VIEW));
	if (u_look == 0) {           // flame tongue: hard-edged painted bands
		float x = uv.x * 2.0 - 1.0;
		float y = uv.y;
		float t = u_t * 1.9 + rnd * 17.0;
		x += (vnoise(vec2(y * 2.6 - t * 1.6, rnd * 9.0)) - 0.5) * 0.9 * y;
		float body = 1.0 - abs(x) / max(0.04, 0.86 * pow(1.0 - y, 0.75) * smoothstep(-0.03, 0.26, y));
		float lick = vnoise(vec2(x * 2.6 + rnd * 5.0, y * 3.4 - t * 2.6));
		float f = body - lick * 0.75 * (0.35 + y) - smoothstep(0.55, 1.0, age) * 0.9;
		float o = smoothstep(0.0, 0.07, f);
		rgb = mix(u_tint.rgb * 0.55, u_tint.rgb, smoothstep(0.02, 0.22, f));
		rgb = mix(rgb, u_tint2.rgb, smoothstep(0.3, 0.42, f));
		rgb = mix(rgb, vec3(1.0, 0.97, 0.82), smoothstep(0.62, 0.74, f - y * 0.25));
		rgb *= 1.15;
		a = o * 0.96; add = 0.25;
	} else if (u_look == 1) {    // ghost: lit at its edges, its tail fading
		float n = vnoise(vec2(uv.x * 5.0, uv.y * 4.0 + u_t * 2.0) + rnd * 11.0);
		float k = COLOR.a * (0.55 + 0.45 * n);
		rgb = COLOR.rgb * mix(u_tint.rgb, u_tint2.rgb, pow(fres, 1.6));
		a = clamp(k * (0.5 + 0.6 * fres), 0.0, 1.0); add = 0.35;
	} else if (u_look == 2) {    // glass: tinted panes, bright leaded rims, a sliding glint
		float edge = 1.0 - COLOR.a;
		float g = smoothstep(0.86, 1.0, sin((wp.x + wp.y * 1.3 + wp.z) * 1.7 - u_t * 3.0 + rnd * 6.0));
		rgb = mix(COLOR.rgb * u_tint.rgb, u_tint2.rgb, edge) * (0.85 + 0.5 * max(wn.y, 0.0)) + vec3(1.0) * g * 0.45;
		a = clamp(0.58 + 0.42 * edge + 0.35 * fres + g * 0.3, 0.0, 1.0); add = 0.12;
	} else if (u_look == 3) {    // blade arc: x along the sweep, y inner to outer edge
		float head = u_r.x > 0.0 ? u_t / u_r.x : 1.0;
		float along = uv.x;
		float tail = clamp(1.0 - (head - along) / max(u_r.y, 0.01), 0.0, 1.0) * step(along, head);
		float streak = 0.55 + 0.45 * vnoise(vec2(along * 7.0, uv.y * 13.0 + rnd * 7.0));
		float prof = smoothstep(0.0, 0.55, uv.y) * (1.0 - smoothstep(0.97, 1.0, uv.y));
		float core = smoothstep(0.78, 0.9, uv.y) * (1.0 - smoothstep(0.97, 1.0, uv.y));
		rgb = mix(u_tint.rgb * streak, u_tint2.rgb * 1.2, core);
		a = tail * tail * max(prof * streak, core) * (1.0 - smoothstep(0.6, 1.0, u_t / u_life)); add = 0.35;
	} else if (u_look == 4) {    // smoke puff: a lit, lumpy ball that thins as it ages
		vec2 p = uv * 2.0 - 1.0;
		float r = length(p);
		float n = fbm(p * 1.25 + rnd * 23.0 + vec2(0.0, -u_t * 0.35));
		float f = 1.0 - r - (n - 0.35) * 0.6 - smoothstep(0.25, 1.0, age) * 0.75;
		float shade = clamp(0.55 + 0.5 * (p.y * 0.75 - p.x * 0.45) + (n - 0.5) * 0.9, 0.0, 1.0);
		rgb = mix(u_tint2.rgb, u_tint.rgb, smoothstep(0.3, 0.75, shade)) * COLOR.rgb;
		a = smoothstep(0.0, 0.26, f) * 0.94 * u_tint.a; add = 0.0;
	} else if (u_look == 5) {    // column of fire or light: y up the column
		float n = fbm(vec2(uv.x * 9.0 + sin(uv.y * 4.0) * 0.6, uv.y * u_r.x - u_t * u_r.y));
		float k = n + 0.45 * (1.0 - fres) - uv.y * 0.75 - smoothstep(0.35, 1.0, u_t / u_life) * 1.1;
		rgb = mix(u_tint.rgb, u_tint2.rgb, smoothstep(0.35, 0.62, k));
		rgb = mix(rgb, vec3(1.0, 0.94, 0.66), smoothstep(0.8, 0.95, k));
		a = smoothstep(0.1, 0.22, k) * 0.95 * smoothstep(0.0, 0.07, uv.y) * u_tint.a; add = 0.35;
	} else if (u_look == 6) {    // band of sound: ribs of pressure with broken ends
		float rib = 0.5 + 0.5 * cos(uv.y * 6.2832 * u_r.x - u_t * u_r.y);
		float gap = smoothstep(0.0, 0.1, uv.x) * smoothstep(1.0, 0.9, uv.x);
		rgb = mix(u_tint.rgb, u_tint2.rgb, smoothstep(0.55, 0.95, rib));
		a = (0.2 + 0.8 * smoothstep(0.25, 0.75, rib)) * gap * (1.0 - smoothstep(0.35, 1.0, u_t / u_life)) * COLOR.a; add = 0.4;
	} else if (u_look == 7) {    // ribbon of wind or light: streams along x, soft across y
		float s = u_r.x > 0.0 ? u_t / u_r.x : uv.x;
		float w = u_r.x > 0.0 ? smoothstep(u_r.y, 0.0, abs(uv.x - s * (1.0 + u_r.y))) : 1.0;
		float n = vnoise(vec2(uv.x * 6.0 - u_t * 3.0, uv.y * 5.0 + rnd * 9.0));
		float e = 1.0 - pow(abs(uv.y * 2.0 - 1.0), 3.0);
		rgb = mix(u_tint.rgb, u_tint2.rgb, smoothstep(0.35, 0.8, n));
		a = w * e * (0.45 + 0.55 * n) * COLOR.a * (1.0 - smoothstep(0.6, 1.0, u_t / u_life)); add = 0.3;
	} else if (u_look == 8) {    // light: plain glowing shape (sparks, runes, cores, bolts)
		rgb = COLOR.rgb * mix(u_tint.rgb, u_tint2.rgb, COLOR.a) * (1.0 + u_glow);
		a = u_tint.a * (u_r.x > 0.0 ? step(0.35, fract(sin(floor(u_t * u_r.x) + rnd * 40.0) * 43758.5)) * 0.6 + 0.4 : 1.0);
		add = 0.45;
	} else {                     // soft glow card (uv centred)
		float r = length(uv * 2.0 - 1.0);
		rgb = u_tint.rgb * (1.0 + u_glow);
		a = pow(clamp(1.0 - r, 0.0, 1.0), 1.7) * u_tint.a * (1.0 - u_t / max(u_life, 0.01) * u_r.x); add = 1.0;
	}
	a *= u_fade * (age < 0.0 ? 0.0 : 1.0);
	if (a < 0.004) { discard; }
	// the filmic curve greys a plain white: what should shine is pushed past it
	float gain = u_look == 2 || u_look == 3 || u_look == 7 || u_look == 8 ? 1.35 : 1.0;
	ALBEDO = rgb * a * gain;
	ALPHA = a * (1.0 - add);
}
