// forge: orthographic SDF ray-march renderer for one sprite cell.
#pragma once
#include <vector>

#include "model.h"

struct Rgba {
    int w = 0, h = 0;
    std::vector<float> px;  // straight alpha, sRGB 0..1, 4 floats per pixel
    void resize(int W, int H) {
        w = W;
        h = H;
        px.assign((size_t)W * H * 4, 0.f);
    }
    float* at(int x, int y) { return &px[((size_t)y * w + x) * 4]; }
    const float* at(int x, int y) const { return &px[((size_t)y * w + x) * 4]; }
};

struct RenderStats {
    long long samples = 0, hits = 0, steps = 0;
};

// Camera geometry shared by the renderer and the tools that place sprites.
struct View {
    float elevation;  // degrees
    v3 R, U, F;       // camera right / up / forward (into the screen) in world space
    explicit View(float el);
    float facing(int dir, int dirs) const;  // model yaw in degrees for an atlas direction
};

// Render one cell. `zoom` scales cell, anchor and ppm (for close-up previews).
void renderCell(const Asset& a, const FramePose& fp, int dir, const Clip& clip, Rgba& out, float zoom = 1.f,
                RenderStats* stats = nullptr);
