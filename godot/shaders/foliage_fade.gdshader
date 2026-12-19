// Trees fading over units: the opaque foliage shader plus a dithered, see-through canopy
// (INSTANCE_CUSTOM.g is the fade amount). Its discard turns off early depth testing, so
// only the few MultiMesh chunks holding a fading tree draw with it (Flora.CanopyFade).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert_wrap, specular_schlick_ggx;

#define CANOPY_FADE
#include "res://shaders/foliage.gdshaderinc"
