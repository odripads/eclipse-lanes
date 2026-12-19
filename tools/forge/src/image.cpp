#include "image.h"

#include <cstring>

#define STB_IMAGE_WRITE_IMPLEMENTATION
#define STBIW_WINDOWS_UTF8
#include "../third_party/stb_image_write.h"

bool writePng(const std::string& path, const Image8& img) {
    stbi_write_png_compression_level = 9;
    // fully opaque images (contact sheets) are written as RGB: a quarter fewer bytes to compress and commit
    bool opaque = true;
    for (size_t i = 3; i < img.px.size() && opaque; i += 4) opaque = img.px[i] == 255;
    if (!opaque) return stbi_write_png(path.c_str(), img.w, img.h, 4, img.px.data(), img.w * 4) != 0;
    std::vector<uint8_t> rgb((size_t)img.w * img.h * 3);
    for (size_t i = 0, n = (size_t)img.w * img.h; i < n; i++) memcpy(&rgb[i * 3], &img.px[i * 4], 3);
    return stbi_write_png(path.c_str(), img.w, img.h, 3, rgb.data(), img.w * 3) != 0;
}

std::vector<uint8_t> pngBytes(const uint8_t* rgba, int w, int h) {
    stbi_write_png_compression_level = 9;
    int len = 0;
    unsigned char* p = stbi_write_png_to_mem(rgba, w * 4, w, h, 4, &len);
    std::vector<uint8_t> out(p, p + len);
    STBIW_FREE(p);
    return out;
}

void blendOver(Image8& dst, int x0, int y0, const float* src, int sw, int sh, float scale) {
    int S = std::max(1, (int)scale);
    for (int y = 0; y < sh * S; y++)
        for (int x = 0; x < sw * S; x++) {
            int dx = x0 + x, dy = y0 + y;
            if (dx < 0 || dy < 0 || dx >= dst.w || dy >= dst.h) continue;
            const float* s = src + ((size_t)(y / S) * sw + (x / S)) * 4;
            float a = s[3];
            if (a <= 0) continue;
            uint8_t* d = dst.at(dx, dy);
            for (int c = 0; c < 3; c++) {
                float v = s[c] * a + (d[c] / 255.f) * (1 - a);
                d[c] = (uint8_t)std::lround(sat(v) * 255.f);
            }
            d[3] = 255;
        }
}

void fillRect(Image8& dst, int x, int y, int w, int h, v3 c, float a) {
    for (int j = std::max(0, y); j < std::min(dst.h, y + h); j++)
        for (int i = std::max(0, x); i < std::min(dst.w, x + w); i++) {
            uint8_t* d = dst.at(i, j);
            for (int k = 0; k < 3; k++) d[k] = (uint8_t)std::lround(sat(c[k] * a + d[k] / 255.f * (1 - a)) * 255.f);
            d[3] = 255;
        }
}

void fillEllipse(Image8& dst, float cx, float cy, float rx, float ry, v3 c, float a) {
    for (int j = (int)(cy - ry - 2); j <= (int)(cy + ry + 2); j++)
        for (int i = (int)(cx - rx - 2); i <= (int)(cx + rx + 2); i++) {
            if (i < 0 || j < 0 || i >= dst.w || j >= dst.h) continue;
            float dx = (i + 0.5f - cx) / rx, dy = (j + 0.5f - cy) / ry;
            float r = std::sqrt(dx * dx + dy * dy);
            float cov = sat((1.f - r) * std::min(rx, ry));
            if (cov <= 0) continue;
            float aa = a * cov;
            uint8_t* d = dst.at(i, j);
            for (int k = 0; k < 3; k++) d[k] = (uint8_t)std::lround(sat(c[k] * aa + d[k] / 255.f * (1 - aa)) * 255.f);
        }
}

namespace {
struct Glyph {
    char ch;
    const char* rows[7];
};
const Glyph FONT[] = {
    {'A', {".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"}},
    {'B', {"####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."}},
    {'C', {".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."}},
    {'D', {"####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."}},
    {'E', {"#####", "#....", "#....", "####.", "#....", "#....", "#####"}},
    {'F', {"#####", "#....", "#....", "####.", "#....", "#....", "#...."}},
    {'G', {".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".####"}},
    {'H', {"#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"}},
    {'I', {".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."}},
    {'J', {"..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##.."}},
    {'K', {"#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"}},
    {'L', {"#....", "#....", "#....", "#....", "#....", "#....", "#####"}},
    {'M', {"#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"}},
    {'N', {"#...#", "#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#"}},
    {'O', {".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."}},
    {'P', {"####.", "#...#", "#...#", "####.", "#....", "#....", "#...."}},
    {'Q', {".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#"}},
    {'R', {"####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"}},
    {'S', {".####", "#....", "#....", ".###.", "....#", "....#", "####."}},
    {'T', {"#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."}},
    {'U', {"#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."}},
    {'V', {"#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."}},
    {'W', {"#...#", "#...#", "#...#", "#.#.#", "#.#.#", "#.#.#", ".#.#."}},
    {'X', {"#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#"}},
    {'Y', {"#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."}},
    {'Z', {"#####", "....#", "...#.", "..#..", ".#...", "#....", "#####"}},
    {'0', {".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."}},
    {'1', {"..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."}},
    {'2', {".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"}},
    {'3', {"####.", "....#", "....#", ".###.", "....#", "....#", "####."}},
    {'4', {"...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."}},
    {'5', {"#####", "#....", "####.", "....#", "....#", "#...#", ".###."}},
    {'6', {"..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###."}},
    {'7', {"#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."}},
    {'8', {".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."}},
    {'9', {".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##.."}},
    {'-', {".....", ".....", ".....", ".###.", ".....", ".....", "....."}},
    {'.', {".....", ".....", ".....", ".....", ".....", ".##..", ".##.."}},
    {':', {".....", ".##..", ".##..", ".....", ".##..", ".##..", "....."}},
    {'/', {"....#", "....#", "...#.", "..#..", ".#...", "#....", "#...."}},
    {'*', {".....", "..#..", "#.#.#", ".###.", "#.#.#", "..#..", "....."}},
    {'_', {".....", ".....", ".....", ".....", ".....", ".....", "#####"}},
    {'(', {"...#.", "..#..", ".#...", ".#...", ".#...", "..#..", "...#."}},
    {')', {".#...", "..#..", "...#.", "...#.", "...#.", "..#..", ".#..."}},
};
}  // namespace

void drawText(Image8& dst, int x, int y, const std::string& s, v3 c, int scale) {
    int cx = x;
    for (char ch : s) {
        char u = (ch >= 'a' && ch <= 'z') ? (char)(ch - 32) : ch;
        const Glyph* g = nullptr;
        for (const auto& f : FONT)
            if (f.ch == u) g = &f;
        if (g)
            for (int r = 0; r < 7; r++)
                for (int k = 0; k < 5; k++)
                    if (g->rows[r][k] == '#') fillRect(dst, cx + k * scale, y + r * scale, scale, scale, c);
        cx += 6 * scale;
    }
}

void grass(Image8& dst) {
    for (int y = 0; y < dst.h; y++)
        for (int x = 0; x < dst.w; x++) {
            // low-frequency only: per-pixel blade noise made the sheets ~4x larger as PNG for no review value
            v3 p(x * 0.012f, y * 0.012f, 0.5f);
            float n = fbm(p, 3, 5u);
            v3 c = mix(rgb(0x55703a), rgb(0x67853f), sat(0.5f + n));
            uint8_t* d = dst.at(x, y);
            d[0] = (uint8_t)(sat(c.x) * 255);
            d[1] = (uint8_t)(sat(c.y) * 255);
            d[2] = (uint8_t)(sat(c.z) * 255);
            d[3] = 255;
        }
}
