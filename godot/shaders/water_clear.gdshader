// Stylised river, balanced quality: alpha-blended over the river bed, no screen copy
// (water.gdshaderinc).
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_back, specular_schlick_ggx, shadows_disabled;

#include "res://shaders/water.gdshaderinc"
