// Shared motion of every spell mesh (fx_matter, fx_spirit). One node draws a whole cluster
// (a MultiMesh); this moves each piece on the GPU from its resting pose, so a cast costs the
// CPU a handful of uniforms and nothing is ever rebuilt.
// INSTANCE_CUSTOM: x delay (s), y random 0..1, z speed or scale of its own, w spare.
uniform sampler2D ground_h : filter_linear, repeat_disable, hint_default_black;
uniform float h_k = 0.01;   // world metres to ground_h: xz * h_k + h_b
uniform float h_b = 0.0;

instance uniform int u_motion = 0;
instance uniform float u_t = 0.0;
instance uniform float u_life = 1.0;
instance uniform float u_loop = 0.0;
instance uniform vec4 u_p = vec4(0.0);
instance uniform vec4 u_q = vec4(0.2, 1.0, 0.0, 0.0); // out time, follow the ground, pop-in time, spin of the piece
instance uniform vec3 u_c = vec3(0.0);                 // the effect's centre (world)
instance uniform float u_fade = 1.0;
instance uniform vec4 u_tint : source_color = vec4(1.0);
instance uniform vec4 u_tint2 : source_color = vec4(1.0);
instance uniform float u_glow = 0.0;
instance uniform int u_look = 0;

float h_at(vec2 xz) { return textureLod(ground_h, xz * h_k + h_b, 0.0).r; }

mat3 about(vec3 a, float t) {
	float c = cos(t), s = sin(t), k = 1.0 - c;
	return mat3(vec3(a.x * a.x * k + c, a.x * a.y * k + a.z * s, a.x * a.z * k - a.y * s),
		vec3(a.x * a.y * k - a.z * s, a.y * a.y * k + c, a.y * a.z * k + a.x * s),
		vec3(a.x * a.z * k + a.y * s, a.y * a.z * k - a.x * s, a.z * a.z * k + c));
}
float over(float k) { k -= 1.0; return 1.0 + 2.9 * k * k * k + 1.9 * k * k; }

// v: the vertex in the piece's own space; out: world position and normal; returns the
// piece's own age in 0..1 (or -1 while it has not begun)
float fx_move(inout vec3 v, inout vec3 n, mat4 m, vec4 cus) {
	vec3 o = m[3].xyz;
	mat3 b = mat3(m);
	vec3 d = o - u_c;
	float lt = u_t - cus.x;
	float life = u_life;
	float left = u_life - u_t;
	if (u_loop > 0.0) {
		life = u_loop;
		lt = lt < 0.0 ? -1.0 : mod(lt, u_loop);
		left = u_loop - lt;
	}
	float s = lt < 0.0 ? 0.0 : 1.0;
	lt = max(lt, 0.0);
	if (u_q.z > 0.0) { s *= over(clamp(lt / u_q.z, 0.0, 1.0)); }
	float gone = 1.0 - clamp(left / max(u_q.x, 0.001), 0.0, 1.0);
	float shrink = 1.0 - gone * gone;
	vec3 at = o;
	vec3 w = b * v;
	vec3 wn = b * n;
	vec3 axis = normalize(vec3(cus.y - 0.5, 0.35, fract(cus.y * 7.3) - 0.5));
	if (u_motion == 0) {          // erupt: shoots up out of the ground, sinks back at the end
		float k = clamp(lt / max(u_p.x, 0.001), 0.0, 1.0);
		float r = over(k);
		w = b * (v * vec3(mix(0.35, 1.0, r), max(r, 0.0), mix(0.35, 1.0, r)));
		w -= normalize(b[1]) * gone * gone * u_p.y;
		shrink = 1.0;
		if (gone >= 1.0) { s = 0.0; }
	} else if (u_motion == 1) {   // burst: thrown out from the centre, tumbles, lands and lies
		float sp = cus.z;
		vec3 vel = vec3(d.x * u_p.x, u_p.y * (0.55 + 0.9 * cus.y), d.z * u_p.x) * sp;
		vec2 far = o.xz + vel.xz * lt;
		float fall = (u_q.y > 0.5 ? h_at(far) : u_c.y) - o.y + 0.08;
		float tl = u_p.z > 0.0 ? (vel.y + sqrt(max(vel.y * vel.y - 2.0 * u_p.z * fall, 0.0))) / u_p.z : 1e3;
		float q = min(lt, tl);
		at = o + vel * q - vec3(0.0, 0.5 * u_p.z * q * q, 0.0);
		mat3 r = about(axis, u_p.w * (0.5 + cus.y) * q);
		w = r * w; wn = r * wn;
	} else if (u_motion == 2) {   // fall: drops along a slant to its pose and sticks there
		float k = clamp(lt / max(u_p.x, 0.001), 0.0, 1.0);
		at = o + vec3(u_p.y, u_p.w, u_p.z) * (1.0 - k);
		if (k >= 1.0) {
			float q = lt - u_p.x;
			w = about(normalize(vec3(1.0, 0.0, cus.y - 0.5)), 0.22 * exp(-9.0 * q) * sin(46.0 * q)) * w;
		}
	} else if (u_motion == 3) {   // swirl: round the centre, rising, drawing in or out
		float a = u_p.x * lt * (0.75 + 0.5 * cus.y);
		float k = clamp(lt / life, 0.0, 1.0);
		mat3 r = about(vec3(0.0, 1.0, 0.0), a);
		at = u_c + r * vec3(d.x * mix(1.0, u_p.z, k), d.y, d.z * mix(1.0, u_p.z, k));
		at.y += u_p.y * lt * (0.6 + 0.8 * cus.y);
		w = r * w; wn = r * wn;
		if (u_p.w != 0.0) { mat3 t = about(axis, u_p.w * lt); w = t * w; wn = t * wn; }
	} else if (u_motion == 4) {   // gather: pulled in to the centre
		float k = clamp(lt / max(u_p.x, 0.001), 0.0, 1.0);
		at = mix(o, u_c + vec3(0.0, u_p.y, 0.0), k * k * u_p.z);
		shrink *= 1.0 - smoothstep(0.75, 1.0, k) * step(0.5, u_p.w);
	} else if (u_motion == 5) {   // shoot: from the centre out to its pose
		float k = clamp(lt / max(u_p.x, 0.001), 0.0, 1.0);
		float e = 1.0 - (1.0 - k) * (1.0 - k);
		at = mix(u_c + vec3(0.0, d.y, 0.0) + vec3(d.x, 0.0, d.z) * u_p.w, o, e);
		at.y += u_p.z * 4.0 * e * (1.0 - e);
	} else if (u_motion == 6) {   // float: drifts up or down, swaying like a leaf
		at.y += u_p.x * lt * (0.6 + 0.8 * cus.y);
		float ph = cus.y * 31.0 + lt * 3.1;
		at.xz += vec2(sin(ph), cos(ph * 0.8)) * u_p.y + normalize(d.xz + vec2(0.001)) * u_p.z * lt;
		if (u_p.w != 0.0) { mat3 t = about(axis, sin(ph) * u_p.w); w = t * w; wn = t * wn; }
	} else if (u_motion == 7) {   // hang: swings about its own top (bells, chimes)
		mat3 r = about(normalize(b[0]), u_p.x * sin(u_p.y * lt + cus.y * 2.0) * (u_p.z > 0.0 ? exp(-lt * u_p.z) : 1.0));
		w = r * w; wn = r * wn;
	}
	if (u_q.w != 0.0) { mat3 r = about(normalize(b[1]), u_q.w * u_t); w = r * w; wn = r * wn; }
	if (u_q.y > 0.5 && u_motion != 1) { at.y += h_at(at.xz) - u_c.y; }
	v = at + w * s * shrink * u_fade;
	n = normalize(wn);
	return s <= 0.0 ? -1.0 : clamp(lt / life, 0.0, 1.0);
}
