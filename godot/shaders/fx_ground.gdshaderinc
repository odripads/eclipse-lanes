// Ground marks: a grid mesh draped over the battlefield's real heights (ground_h), painted
// by one of a family's patterns (u_look) in the unit space p: the strike's true radius is
// |p| = 1, and +y is the way the caster faces. Premultiplied like fx_spirit.
render_mode skip_vertex_transform, unshaded, cull_disabled, blend_premul_alpha, depth_draw_never, fog_disabled, shadows_disabled;
#include "res://shaders/fx_noise.gdshaderinc"
uniform sampler2D ground_h : filter_linear, repeat_disable, hint_default_black;
uniform float h_k = 0.01;   // world metres to ground_h: xz * h_k + h_b
uniform float h_b = 0.0;

instance uniform int u_look = 0;
instance uniform float u_t = 0.0;
instance uniform float u_life = 1.0;
instance uniform float u_grow = 0.0;   // seconds it takes to spread to its full radius
instance uniform float u_out = 0.3;    // seconds it takes to fade
instance uniform float u_fade = 1.0;
instance uniform float u_seed = 0.0;
instance uniform vec2 u_half = vec2(1.0); // half size of the mark (m)
instance uniform vec4 u_tint : source_color = vec4(1.0);
instance uniform vec4 u_tint2 : source_color = vec4(1.0);
instance uniform vec4 u_rim : source_color = vec4(0.0); // a warning's edge: friend or foe
instance uniform vec4 u_r = vec4(0.0);
instance uniform float u_clear = 0.0;  // by this many seconds the middle has crumbled away (0: it stays)

varying vec2 pp;

void vertex() {
	pp = VERTEX.xz;
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	w.y = textureLod(ground_h, w.xz * h_k + h_b, 0.0).r + 0.05;
	vec4 v = VIEW_MATRIX * vec4(w, 1.0);
	vec4 c = PROJECTION_MATRIX * v;
	// win the depth test against the ground it lies on, not against what stands on it
	vec4 near = PROJECTION_MATRIX * (v + vec4(0.0, 0.0, 0.3, 0.0));
	c.z = near.z / near.w * c.w;
	POSITION = c;
	VERTEX = v.xyz;
	NORMAL = vec3(0.0, 1.0, 0.0);
}

const float PI2 = 6.28318530718;
vec2 rot(vec2 p, float a) { float c = cos(a), s = sin(a); return vec2(c * p.x - s * p.y, s * p.x + c * p.y); }
float band(float d, float w, float fw) { return 1.0 - smoothstep(w - fw, w + fw, abs(d)); }
float fillin(float d, float fw) { return 1.0 - smoothstep(-fw, fw, d); }
// polar repeat: x out along the spoke, y across it, z the spoke's number
vec3 spoke(vec2 p, float n) {
	float a = atan(p.x, p.y) / PI2 * n;
	float id = floor(a + 0.5);
	vec2 q = rot(p, id / n * PI2);
	return vec3(q.y, q.x, mod(id + n, n));
}
float seg(vec2 p, vec2 a, vec2 b) { vec2 q = p - a, d = b - a; return length(q - d * clamp(dot(q, d) / dot(d, d), 0.0, 1.0)); }
// F1, distance to the nearest cell border, the cell's own random number
vec3 voro(vec2 x, float move) {
	vec2 n = floor(x), f = fract(x);
	vec2 mg = vec2(0.0), mr = vec2(0.0);
	float md = 8.0, id = 0.0;
	for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
		vec2 g = vec2(float(i), float(j));
		vec2 o = hash22(n + g);
		float h = o.x;
		o = 0.5 + 0.42 * sin(move + PI2 * o);
		vec2 r = g + o - f;
		float d = dot(r, r);
		if (d < md) { md = d; mr = r; mg = g; id = h; }
	}
	float e = 8.0;
	for (int j = -2; j <= 2; j++) for (int i = -2; i <= 2; i++) {
		vec2 g = mg + vec2(float(i), float(j));
		vec2 o = 0.5 + 0.42 * sin(move + PI2 * hash22(n + g));
		vec2 r = g + o - f;
		if (dot(mr - r, mr - r) > 0.00001) { e = min(e, dot(0.5 * (mr + r), normalize(r - mr))); }
	}
	return vec3(sqrt(md), e, id);
}
// paint over (add = 0) or light up (add = 1) the mark so far
void put(inout vec4 m, vec3 c, float a, float add) {
	a = clamp(a, 0.0, 1.0);
	m.rgb = m.rgb * (1.0 - a * (1.0 - add)) + c * a;
	m.a += a * (1.0 - add) * (1.0 - m.a);
}
// what is left of the mark at p once its middle crumbles: units there stay readable, the
// outer edge stays to the end
float standing(vec2 p, float r) {
	if (u_clear <= 0.0) { return 1.0; }
	float k = clamp((u_t / u_clear - 0.4) / 0.6, 0.0, 1.0);
	float ragged = (voro(p * 4.5 + u_seed, 1.0).z - 0.5) * 0.3;
	return smoothstep(-0.02, 0.02, r + ragged * smoothstep(0.0, 0.2, k) - k * 0.95 + 0.06 * (1.0 - k));
}
// a leaf or petal lying along +x from the origin, length l, half width w (< 0 inside)
float leaf(vec2 q, float l, float w) {
	float k = q.x / l;
	return abs(q.y) - w * sin(3.14159 * clamp(k, 0.0, 1.0)) * (1.15 - 0.4 * k) + (k < 0.0 || k > 1.0 ? 1.0 : 0.0);
}
