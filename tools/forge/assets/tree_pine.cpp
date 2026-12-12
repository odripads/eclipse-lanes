// tree_pine - a tall pine: five drooping, ragged foliage tiers stacked on a tapering trunk with flared
// roots. Sun-catching tips on the upper faces, dark hollow undersides. Static prop: the single
// `idle` clip is a gentle wind sway (the upper tree lags the trunk).
#include "kit.h"
using namespace kit;

namespace {
struct Mats {
    int needles, bark, root;
};

// One foliage tier in tier space (y = 0 at its apex): a cone whose rim is a star of drooping points,
// with a concave underside, so the stack reads as layered skirts with dark hollows beneath.
float tier(v3 p, float R, float H, uint32_t seed) {
    float rad = length(v2(p.x, p.z));
    float a = std::atan2(p.z, p.x) + seed * 0.7f;
    float star = 0.8f + 0.2f * std::pow(std::fabs(std::cos(a * 4.5f)), 2.f) +
                 0.06f * gnoise(v3(std::cos(a) * 1.7f, std::sin(a) * 1.7f, (float)seed), seed);
    float rimR = R * star;
    float edge = H * (0.72f + 0.28f * star);  // the points droop lowest
    float side = (rad - rimR * sat(-p.y / edge)) * edge / std::sqrt(edge * edge + rimR * rimR);
    // underside: always well below the cone (thickness >= 0.2 H everywhere: a thin shell would let
    // the clump noise punch holes through it)
    float u = sat(rad / rimR);
    float yUnder = -edge * (0.7f + 0.5f * u * u);
    float under = (yUnder - p.y) * 0.55f;
    float d = std::max(std::max(side, under), (rad - rimR) * 0.9f);
    d = std::max(d, p.y);                                   // nothing above the apex
    d += 0.022f * fbm(p * 4.f + v3((float)seed), 2, seed);  // needle clumps
    return d;
}
D foliage(v3 p, int i, const Mats& m) {
    const float R[] = {1.75f, 1.5f, 1.22f, 0.92f, 0.6f};
    const float H[] = {1.25f, 1.15f, 1.05f, 0.95f, 0.95f};
    return {tier(p, R[i], H[i], 11u + i * 7u) / 1.1f, m.needles};
}
D trunk(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0, 0}, {0, 4.9f, 0}, 0.22f, 0.04f);
    // bark ridges
    float a = std::atan2(p.z, p.x);
    d += 0.012f * std::sin(a * 9.f + p.y * 2.f) + 0.01f * gnoise(p * 8.f, 5u);
    D r{d, m.bark};
    // flared roots
    for (int i = 0; i < 5; i++) {
        float ang = i * 2.f * PI / 5.f + 0.4f;
        v3 dir{std::cos(ang), 0, std::sin(ang)};
        float rt = rcone(p, v3(0, 0.45f, 0) + dir * 0.05f, dir * 0.62f + v3(0, -0.05f, 0), 0.13f, 0.03f);
        r = SU(r, rt, m.root, 0.12f);
    }
    r.d = std::max(r.d, -p.y - 0.15f);
    return r;
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 27;
    a.anchor = {96, 160};
    a.dirs = 1;
    a.worldHeight = 230;
    a.lineDepth = 0.3f;
    a.modelHeight = 5.6f;
    a.triBudget = 2400;
    a.meshVoxel = 0.022f;
    a.texSize = 512;
    a.aoRadius = 0.45f;

    Mats m;
    Material nd = cloth(rgb(0x2e5a2a), rgb(0x173822));
    nd.top = rgb(0x6c9a3c);  // sunlit needle tips
    nd.topAmt = 0.55f;
    nd.topNoise = 2.5f;
    nd.vary = 0.5f;
    nd.varyScale = 2.f;
    nd.grain = 0.12f;
    nd.grainScale = 40;
    nd.wrap = 0.5f;
    m.needles = a.mat(nd);
    Material bk = leather(rgb(0x5b3d27));
    bk.grain = 0.15f;
    bk.grainScale = 30;
    bk.edge = 0.3f;
    m.bark = a.mat(bk);
    m.root = a.mat(leather(rgb(0x4e3522)));

    a.bone("root", "", {0, 0, 0});
    a.bone("trunk", "root", {0, 0, 0});
    a.bone("crown", "trunk", {0, 2.4f, 0});
    a.part("trunk", "trunk", {-0.8f, -0.2f, -0.8f}, {0.8f, 5.0f, 0.8f}, [=](v3 p) { return trunk(p, m); }, 1);
    // All five tiers in ONE part, blended inside its function: every sample is then exact. (As separate
    // parts, the smooth blend would mix the parts' outside-the-box fallback distances near their box
    // tops and grow phantom sheets.)
    a.part("foliage", "crown", {-2.15f, -2.25f, -2.15f}, {2.15f, 2.9f, 2.15f}, [=](v3 p) {
        const float Y[] = {2.0f, 2.85f, 3.65f, 4.4f, 5.15f};
        D r{1e9f, m.needles};
        for (int i = 0; i < 5; i++) {
            D t = foliage(p - v3(0, Y[i] - 2.4f, 0), i, m);
            r.d = i ? smin(r.d, t.d, 0.3f) : t.d;  // blended: fills the shallow air wedges between tiers
        }
        return r;
    });

    // idle: wind sway; the crown lags the trunk a little
    {
        Clip& c = a.clip("idle", 16, 8, true);
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float w = std::sin(2 * PI * t), w2 = std::sin(2 * PI * t - 0.9f);
            s.r("trunk", 0.6f * std::cos(2 * PI * t), 0, 1.1f * w);
            s.r("crown", 0.8f * std::cos(2 * PI * t - 0.9f), 0, 1.6f * w2);
            c.keys.push_back({t, p});
        }
    }
}
}  // namespace
FORGE_ASSET("tree_pine", build);
