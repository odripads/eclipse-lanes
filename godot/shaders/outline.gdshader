// Hero silhouette: a thin team-coloured hull behind each hero (inverted hull: back faces
// pushed out along the normals), so heroes read apart from creeps, terrain and each other
// in a packed fight. Drawn as each hero mesh's material_overlay: one extra unshaded pass
// over ten skinned meshes, no screen reads, no discard.
shader_type spatial;
render_mode unshaded, cull_front, depth_draw_opaque, shadows_disabled, fog_disabled, world_vertex_coords;

uniform vec3 color : source_color = vec3(0.19, 0.56, 0.48);
// metres in the world (about a pixel at 1080p at the default camera)
uniform float width = 0.05;

void vertex() {
	// TANGENT carries the smoothed normal (Models.outline_mesh), skinned and in world space
	vec3 d = dot(TANGENT, TANGENT) > 1e-4 ? normalize(TANGENT) : normalize(NORMAL);
	VERTEX += d * width;
}

void fragment() {
	ALBEDO = color;
}
