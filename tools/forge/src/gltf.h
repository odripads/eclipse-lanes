// forge: binary glTF 2.0 export (skinned mesh, baked textures, sampled animation clips).
#pragma once
#include <string>

#include "mesh.h"

// Writes <path> (.glb). Returns a JSON sidecar describing the clips (durations, loop, release).
std::string writeGlb(const std::string& path, const Asset& a, const ModelMesh& mm);
