#include "raster.h"

#include <cstring>

namespace {
inline float toLin(float c) { return std::pow(std::max(c, 0.f), 2.2f); }
inline float toSrgb(float c) { return std::pow(sat(c), 1.f / 2.2f); }
v3 sample(const std::vector<uint8_t>& img, int S, v2 uv) {
    float x = uv.x * S - 0.5f, y = uv.y * S - 0.5f;
    int x0 = (int)std::floor(x), y0 = (int)std::floor(y);
    float tx = x - x0, ty = y - y0;
    auto at = [&](int xx, int yy) {
        xx = std::max(0, std::min(S - 1, xx));
        yy = std::max(0, std::min(S - 1, yy));
        const uint8_t* p = &img[((size_t)yy * S + xx) * 4];
        return v3(p[0], p[1], p[2]) / 255.f;
    };
    return mix(mix(at(x0, y0), at(x0 + 1, y0), tx), mix(at(x0, y0 + 1), at(x0 + 1, y0 + 1), tx), ty);
}
}  // namespace

void rasterCell(const Asset& a, const ModelMesh& mm, const FramePose& fp, int dir, Rgba& out, float zoom) {
    const int SS = 3;
    const int cell = (int)std::lround(a.cell * zoom);
    const int W = cell * SS;
    const float ppm = a.ppm * zoom * SS;
    const float ax = a.anchor.x * zoom * SS, ay = a.anchor.y * zoom * SS;
    View view(a.elevation);
    m3 camM = transpose(m3{view.R, view.U, view.F});
    m3 toCam = camM * rotY(view.facing(dir, a.dirs));
    // a plain engine-style rig: warm sun from the upper left, sky ambient
    const v3 L = normalize(v3(-0.5f, 0.62f, -0.6f));
    const v3 sun = v3(1.0f, 0.95f, 0.85f) * 1.25f;
    const v3 upCam = camM * v3(0, 1, 0);

    std::vector<float> zb((size_t)W * W, 1e9f);
    std::vector<float> col((size_t)W * W * 3, 0.f);
    std::vector<uint8_t> cov((size_t)W * W, 0);
    const BakedTex& T = mm.tex;
    for (const Chunk& c : mm.chunks) {
        const Xf& B = fp.bones[c.bone];
        std::vector<v3> sp(c.pos.size()), sn(c.pos.size());
        std::vector<float> wy(c.pos.size());
        for (size_t i = 0; i < c.pos.size(); i++) {
            wy[i] = B(c.pos[i]).y;
            v3 p = toCam * B(c.pos[i]);
            sp[i] = v3(ax + p.x * ppm, ay - p.y * ppm, p.z);
            sn[i] = toCam * (B.r * c.nrm[i]);
        }
        v3 tint = c.team ? a.teamColor : v3(1.f);
        for (size_t t = 0; t < c.tri.size(); t += 3) {
            uint32_t i0 = c.tri[t], i1 = c.tri[t + 1], i2 = c.tri[t + 2];
            v3 A = sp[i0], Bv = sp[i1], C = sp[i2];
            float area = (Bv.x - A.x) * (C.y - A.y) - (C.x - A.x) * (Bv.y - A.y);
            if (std::fabs(area) < 1e-8f) continue;
            int x0 = std::max(0, (int)std::floor(std::min(A.x, std::min(Bv.x, C.x))));
            int x1 = std::min(W - 1, (int)std::ceil(std::max(A.x, std::max(Bv.x, C.x))));
            int y0 = std::max(0, (int)std::floor(std::min(A.y, std::min(Bv.y, C.y))));
            int y1 = std::min(W - 1, (int)std::ceil(std::max(A.y, std::max(Bv.y, C.y))));
            for (int y = y0; y <= y1; y++)
                for (int x = x0; x <= x1; x++) {
                    float px = x + 0.5f, py = y + 0.5f;
                    float w0 = ((Bv.x - px) * (C.y - py) - (C.x - px) * (Bv.y - py)) / area;
                    float w1 = ((C.x - px) * (A.y - py) - (A.x - px) * (C.y - py)) / area;
                    float w2 = 1.f - w0 - w1;
                    if (w0 < 0 || w1 < 0 || w2 < 0) continue;
                    float z = A.z * w0 + Bv.z * w1 + C.z * w2;
                    size_t pi = (size_t)y * W + x;
                    if (z >= zb[pi]) continue;
                    if (a.groundClip && wy[i0] * w0 + wy[i1] * w1 + wy[i2] * w2 < -0.01f) continue;  // under the ground
                    zb[pi] = z;
                    v2 uv = c.uv[i0] * w0 + c.uv[i1] * w1 + c.uv[i2] * w2;
                    v3 n = normalize(sn[i0] * w0 + sn[i1] * w1 + sn[i2] * w2);
                    if (n.z > 0) n = -n;  // seen from behind (thin parts): light the side facing us
                    v3 alb = sample(T.albedo, T.size, uv) * tint;
                    v3 mr = sample(T.mr, T.size, uv);
                    v3 albL(toLin(alb.x), toLin(alb.y), toLin(alb.z));
                    float ndl = std::max(0.f, dot(n, L));
                    v3 amb = mix(v3(0.30f, 0.28f, 0.24f), v3(0.50f, 0.56f, 0.66f), 0.5f + 0.5f * dot(n, upCam));
                    v3 c3 = albL * (sun * ndl + amb);
                    float metal = mr.z, rough = mr.y;
                    v3 H = normalize(L + v3(0, 0, -1));
                    float gl = 2.f / std::max(rough * rough, 0.02f);
                    float spv = std::pow(std::max(0.f, dot(n, H)), gl) * (0.04f + 0.6f * metal) * (gl + 2) / 8.f * ndl;
                    c3 += sun * spv;
                    if (T.hasEmissive) {
                        v3 e = sample(T.emissive, T.size, uv);
                        c3 += v3(toLin(e.x), toLin(e.y), toLin(e.z)) * 1.4f;
                    }
                    col[pi * 3] = c3.x;
                    col[pi * 3 + 1] = c3.y;
                    col[pi * 3 + 2] = c3.z;
                    cov[pi] = 1;
                }
        }
    }
    out.resize(cell, cell);
    for (int y = 0; y < cell; y++)
        for (int x = 0; x < cell; x++) {
            float acc[3] = {0, 0, 0}, al = 0;
            for (int sy = 0; sy < SS; sy++)
                for (int sx = 0; sx < SS; sx++) {
                    size_t i = (size_t)(y * SS + sy) * W + x * SS + sx;
                    if (!cov[i]) continue;
                    al += 1;
                    for (int k = 0; k < 3; k++) acc[k] += col[i * 3 + k];
                }
            float* d = out.at(x, y);
            if (al > 0) {
                for (int k = 0; k < 3; k++) d[k] = toSrgb(acc[k] / al);
                d[3] = al / (SS * SS);
            }
        }
}
