// forge: 8-bit image buffers, PNG output, a tiny bitmap font and contact-sheet helpers.
#pragma once
#include <cstdint>
#include <string>
#include <vector>

#include "vec.h"

struct Image8 {
    int w = 0, h = 0;
    std::vector<uint8_t> px;  // RGBA
    void resize(int W, int H) {
        w = W;
        h = H;
        px.assign((size_t)W * H * 4, 0);
    }
    uint8_t* at(int x, int y) { return &px[((size_t)y * w + x) * 4]; }
};

bool writePng(const std::string& path, const Image8& img);
std::vector<uint8_t> pngBytes(const uint8_t* rgba, int w, int h);
// Straight-alpha "over" composite of a float RGBA source (sRGB, straight alpha) onto an opaque image.
void blendOver(Image8& dst, int x0, int y0, const float* src, int sw, int sh, float scale = 1.f);
void fillRect(Image8& dst, int x, int y, int w, int h, v3 c, float a = 1.f);
void drawText(Image8& dst, int x, int y, const std::string& s, v3 c, int scale = 1);
void fillEllipse(Image8& dst, float cx, float cy, float rx, float ry, v3 c, float a);
// Procedural grass-like backdrop for contact sheets.
void grass(Image8& dst);
