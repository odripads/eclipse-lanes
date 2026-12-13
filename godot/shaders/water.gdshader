// Stylised river, high quality: refracts the screen behind the water (water.gdshaderinc).
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_back, specular_schlick_ggx, shadows_disabled;

#define REFRACT
#include "res://shaders/water.gdshaderinc"
