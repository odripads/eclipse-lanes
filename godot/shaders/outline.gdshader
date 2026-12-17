// Hero silhouette: a thin team-coloured hull behind each hero (inverted hull: back faces
// pushed out along the normals), so heroes read apart from creeps, terrain and each other
// in a packed fight. Drawn as each hero mesh's material_overlay: one extra unshaded pass
// over ten skinned meshes, no screen reads, no discard.
shader_type spatial;
render_mode unshaded, cull_front, depth_draw_opaque, shadows_disabled, fog_disabled, world_vertex_coords;

uniform vec3 color : source_color = vec3(0.19, 0.56, 0.48);
// metres in the world (about a pixel at 1080p at the default camera)
uniform float width = 0.05;
// metres the hull sits behind the body, in depth only: it shows around the hero, never as
// lines between the hero's own plates, leaves and limbs
uniform float behind = 1.7;

void vertex() {
	// TANGENT carries the smoothed normal (Models.outline_mesh), skinned and in world space
	vec3 d = dot(TANGENT, TANGENT) > 1e-4 ? normalize(TANGENT) : normalize(NORMAL);
	VERTEX += d * width;
	vec4 v = VIEW_MATRIX * vec4(VERTEX, 1.0);
	vec4 near = PROJECTION_MATRIX * v;
	vec4 far = PROJECTION_MATRIX * vec4(v.xyz + normalize(v.xyz) * behind, 1.0);
	POSITION = vec4(near.xy, far.z / far.w * near.w, near.w);
}

void fragment() {
	ALBEDO = color;
}
