// Trees and shrubs, opaque: no discard, so the GPU keeps early depth testing (and hidden
// surface removal on tile-based GPUs) for the whole forest. Trees that fade over units
// switch to foliage_fade.gdshader while they fade (Flora.CanopyFade).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert_wrap, specular_schlick_ggx;

#include "res://shaders/foliage.gdshaderinc"
