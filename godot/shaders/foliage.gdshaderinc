// Shared body of the foliage shaders: vertex-coloured painted canopies with wind sway,
// leafy breakup and soft backlight. foliage.gdshader is the opaque variant every tree and
// shrub draws with; foliage_fade.gdshader defines CANOPY_FADE and adds the dithered
// see-through canopy, so only trees that are fading pay for the discard.

uniform sampler2D leaf_noise : filter_linear_mipmap, repeat_enable;
uniform float wind = 1.0;
uniform vec3 tint : source_color = vec3(1.0);
// Local heights where the sway starts and the leafy canopy shading begins (trees 1.2 / 2.0,
// shrubs near the ground).
uniform float sway_from = 1.2;
uniform float canopy_from = 2.0;
// Forged trees (Forest.bake) carry their own painted colour: they take less of the leafy
// noise and hue shift, and a backlight in their own leaf colour.
uniform float leafy = 1.0;
uniform float hue_amount = 1.0;
uniform float saturation = 1.0;
uniform float lane_quiet = 1.0;
uniform vec3 backlight_tint = vec3(0.25, 0.32, 0.1);

varying float hue;
varying float lane_edge;
#ifdef CANOPY_FADE
varying float fade;
#endif
varying vec3 lpos;

void vertex() {
	vec3 origin = MODEL_MATRIX[3].xyz;
	lane_edge = INSTANCE_CUSTOM.b * lane_quiet;
	float phase = dot(origin.xz, vec2(0.37, 0.23));
	float h = max(VERTEX.y - sway_from, 0.0);
	float sway = sin(TIME * 1.1 + phase) * 0.6 + sin(TIME * 2.3 + phase * 1.7) * 0.25;
	float k = h * h * 0.006 * wind;
	VERTEX.x += sway * k;
	VERTEX.z += sway * k * 0.6;
	// leaf flutter on the canopy
	VERTEX += NORMAL * sin(TIME * 4.0 + phase + VERTEX.y * 3.0) * 0.02 * step(canopy_from - 0.5, VERTEX.y);
	hue = INSTANCE_CUSTOM.r;
#ifdef CANOPY_FADE
	fade = INSTANCE_CUSTOM.g;
#endif
	lpos = VERTEX;
}

void fragment() {
	// Canopy puffs share their corners (smooth NORMAL, COLOR.a = 0): the faceted painted
	// look adds a quarter of each face's own normal, from screen-space derivatives.
	vec3 face = normalize(cross(dFdx(VERTEX), dFdy(VERTEX)));
	if (dot(face, VERTEX) > 0.0) {
		face = -face;
	}
	NORMAL = normalize(mix(NORMAL, normalize(normalize(NORMAL) * 0.75 + face * 0.25), 1.0 - COLOR.a));
	float canopy = step(canopy_from, lpos.y);
#ifdef CANOPY_FADE
	if (canopy > 0.5 && fade > 0.0) {
		vec2 p = floor(FRAGCOORD.xy);
		float dither = fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715))));
		if (dither < fade) {
			discard;
		}
	}
#endif
	vec3 c = COLOR.rgb;
	float leaf = texture(leaf_noise, lpos.xz * 0.35 + lpos.y * 0.21).r;
	c *= mix(1.0, 0.78 + 0.45 * leaf, canopy * leafy * (1.0 - 0.5 * lane_edge));
	// crowns darker toward their underside (soft occlusion in the mass of a grove)
	c *= mix(1.0, 0.82 + 0.18 * smoothstep(canopy_from, canopy_from + 2.5, lpos.y), canopy);
	// per-tree hue variety: autumn-gold or deeper green
	float shift = 2.0 * canopy * hue_amount;
	c = mix(c, c * vec3(1.25, 1.05, 0.6), clamp(hue - 0.75, 0.0, 1.0) * shift);
	c = mix(c, c * vec3(0.8, 0.95, 0.9), clamp(0.25 - hue, 0.0, 1.0) * shift);
	c = mix(vec3(dot(c, vec3(0.299, 0.587, 0.114))), c, saturation);
	// along the lanes the canopy steps back: less saturated, a shade darker and with less
	// leaf contrast, so units on the lane read first (darkened, never lifted toward grey)
	float grey = dot(c, vec3(0.299, 0.587, 0.114));
	c = mix(c, mix(c, vec3(grey), 0.3), lane_edge);
	c *= 1.0 - 0.08 * lane_edge;
	ALBEDO = c * tint;
	ROUGHNESS = 0.85;
	SPECULAR = 0.2;
	BACKLIGHT = backlight_tint * canopy;
}
