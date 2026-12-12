// forge: software rasteriser for the exported mesh (skinned + textured), used for the 3D contact
// sheets so they show exactly what the .glb contains, lit roughly like a game engine would.
#pragma once
#include "mesh.h"
#include "render.h"

void rasterCell(const Asset& a, const ModelMesh& mm, const FramePose& fp, int dir, Rgba& out, float zoom = 1.f);
