// forge: SDF -> game mesh. Per-bone chunks extracted with surface nets, simplified with quadric
// edge collapse, normals from the SDF gradient, box-projected UV charts and a painted texture bake.
#pragma once
#include <cstdint>
#include <vector>

#include "model.h"

struct Chunk {
    int bone = 0;
    bool team = false;
    std::vector<int> parts;
    // final mesh, bone-local (rest) space
    std::vector<v3> pos, nrm;
    std::vector<v2> uv;
    std::vector<uint32_t> tri;
};

struct BakedTex {
    int size = 0;
    std::vector<uint8_t> albedo;    // RGBA8, sRGB
    std::vector<uint8_t> mr;        // RGBA8: G = roughness, B = metallic (glTF convention)
    std::vector<uint8_t> emissive;  // RGBA8, sRGB
    bool hasEmissive = false;
};

struct ModelMesh {
    std::vector<Chunk> chunks;
    BakedTex tex;
    std::vector<Xf> rest;  // model-space rest transform per bone
    int triangles() const {
        int n = 0;
        for (auto& c : chunks) n += (int)c.tri.size() / 3;
        return n;
    }
};

ModelMesh buildMesh(const Asset& a, int threads);
// Rest-pose (bind) model transforms.
std::vector<Xf> restPose(const Asset& a);
