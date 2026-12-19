#pragma once
#include "kit.h"

namespace nature {

inline Material bark(v3 c, v3 dark) {
    Material m = kit::leather(c);
    m.albedo2 = dark;
    m.vary = 0.48f;
    m.varyScale = 4.5f;
    m.grain = 0.14f;
    m.grainScale = 52;
    m.edge = 0.3f;
    m.top = rgb(0x46502b);
    m.topAmt = 0.12f;
    return m;
}

inline Material foliage(v3 c, v3 dark, v3 light) {
    Material m = kit::cloth(c, dark);
    m.top = light;
    m.topAmt = 0.38f;
    m.topNoise = 5.f;
    m.vary = 0.46f;
    m.varyScale = 7;
    m.grain = 0.09f;
    m.grainScale = 85;
    m.wrap = 0.38f;
    m.spec = 0.1f;
    m.gloss = 12;
    return m;
}

inline Material teamCloth() {
    Material m = kit::cloth(rgb(0xd8d8d8), rgb(0x969696));
    m.team = true;
    return m;
}

inline float leaf2(v2 p, float len, float width) {
    float L = len, W = width;
    const v2 outline[] = {{0, 0}, {W * 0.58f, L * 0.16f}, {W, L * 0.46f}, {W * 0.7f, L * 0.74f},
                          {0, L}, {-W * 0.7f, L * 0.74f}, {-W, L * 0.46f}, {-W * 0.58f, L * 0.16f}};
    return poly2(p, outline, 8);
}

inline float leaf(v3 p, float len, float width, float thick = 0.012f) {
    float d2 = leaf2(v2(p.x, p.y), len, width) - 0.003f;
    float bend = 0.1f * len * std::sin(PI * sat(p.y / len));
    return extrude(d2, p.z - bend, thick) - 0.003f;
}

inline float leafAt(v3 p, v3 at, v3 angles, float len, float width, float thick = 0.012f) {
    return leaf(rot(p - at, angles), len, width, thick);
}

inline D veinedLeaf(v3 p, v3 at, v3 angles, float len, float width, int mat, int veinMat, float thick = 0.012f) {
    v3 q = rot(p - at, angles);
    D r{leaf(q, len, width, thick), mat};
    float z0 = thick + 0.004f + 0.1f * len * std::sin(PI * 0.18f);
    float z1 = thick + 0.004f + 0.1f * len * std::sin(PI * 0.78f);
    return U(r, rcone(q, {0, len * 0.18f, z0}, {0, len * 0.78f, z1}, 0.006f, 0.0035f), veinMat);
}

inline float branch(v3 p, v3 a, v3 b, float ra, float rb) {
    return rcone(p, a, b, ra, rb);
}

inline float antler(v3 p, int side) {
    float s = (float)side;
    auto P = [=](float x, float y, float z) { return v3(x * s, y, z); };
    float d = branch(p, P(0.065f, 0.15f, -0.015f), P(0.14f, 0.34f, -0.035f), 0.035f, 0.028f);
    d = smin(d, branch(p, P(0.14f, 0.34f, -0.035f), P(0.225f, 0.51f, -0.06f), 0.028f, 0.018f), 0.014f);
    d = smin(d, branch(p, P(0.225f, 0.51f, -0.06f), P(0.29f, 0.68f, -0.025f), 0.018f, 0.006f), 0.01f);
    d = std::min(d, branch(p, P(0.12f, 0.29f, -0.03f), P(0.07f, 0.46f, 0.055f), 0.021f, 0.005f));
    d = std::min(d, branch(p, P(0.18f, 0.43f, -0.05f), P(0.32f, 0.49f, 0.035f), 0.019f, 0.005f));
    d = std::min(d, branch(p, P(0.235f, 0.54f, -0.05f), P(0.19f, 0.69f, 0.035f), 0.015f, 0.0045f));
    d = std::min(d, branch(p, P(0.28f, 0.64f, -0.03f), P(0.39f, 0.76f, 0.015f), 0.012f, 0.004f));
    return d;
}

inline float facetedRock(v3 p, v3 r, uint32_t seed, int n = 18, float jitter = 0.1f) {
    float d = -1e9f;
    for (int i = 0; i < n; i++) {
        float y = 1.f - (i + 0.5f) * 2.f / n;
        float rr = std::sqrt(std::max(0.f, 1.f - y * y));
        float phi = i * 2.39996323f + hashf(hash32(seed)) * PI;
        v3 dir{std::cos(phi) * rr, y, std::sin(phi) * rr};
        float support = length(v3(r.x * dir.x, r.y * dir.y, r.z * dir.z));
        float plane = dot(p, dir) - support * (1.f - jitter * hashf(hash32(seed * 37u + i)));
        d = std::max(d, plane);
    }
    return smax(d, ellipsoid(p, r * 1.025f), 0.018f);
}

inline float oct(v2 p) {
    p = abs(p);
    return std::max(std::max(p.x, p.y), (p.x + p.y) * 0.70710678f);
}

inline float octPrism(v3 p, float r, float lo, float hi) {
    return std::max(oct(v2(p.x, p.z)) - r, std::max(lo - p.y, p.y - hi)) / 1.03f;
}

inline float ringZ(v3 p, v3 at, float R, float r) {
    return torus(rot(p - at, {90, 0, 0}), R, r);
}

inline float gearZ(v3 p, v3 at, float R, float thick, int teeth = 12) {
    v3 q = p - at;
    float a = std::atan2(q.y, q.x);
    float tooth = 0.88f + 0.12f * smoothstep(-0.15f, 0.35f, std::cos(a * teeth));
    float d2 = length(v2(q.x, q.y)) - R * tooth;
    float d = extrude(d2, q.z, thick) - 0.004f;
    d = std::max(d, -(length(v2(q.x, q.y)) - R * 0.25f));
    return d;
}

inline void wind(Asset& a, float trunkAmt = 0.65f, float crownAmt = 1.5f) {
    Clip& c = a.clip("idle", 16, 8, true);
    for (int i = 0; i < 8; i++) {
        float t = i / 8.f;
        Pose p = a.pose();
        kit::Sym s{a, p};
        float w = std::sin(2 * PI * t);
        s.r("trunk", trunkAmt * 0.55f * std::cos(2 * PI * t), 0, trunkAmt * w);
        if (a.boneIndex("crown") >= 0) {
            float w2 = std::sin(2 * PI * t - 0.85f);
            s.r("crown", crownAmt * 0.5f * std::cos(2 * PI * t - 0.85f), 0, crownAmt * w2);
        }
        c.keys.push_back({t, p});
    }
}

struct CoreMats {
    int stone, trim, dark, crystal, glow, team;
};

inline D coreBase(v3 p, const CoreMats& m, bool dusk) {
    p.x /= 2;
    p.z /= 2;
    float o = oct(v2(p.x, p.z));
    float d = std::max(o - 2.05f, p.y - 0.24f);
    d = std::min(d, std::max(o - 1.82f, p.y - 0.52f));
    d = std::min(d, std::max(o - 1.52f, p.y - 0.82f));
    d = std::min(d, std::max(o - 1.25f, p.y - 1.12f));
    d = std::max(d, -p.y);
    D r{d, m.stone};
    for (auto [y, rad] : {std::pair<float, float>{0.24f, 2.06f}, {0.52f, 1.83f}, {0.82f, 1.53f}, {1.08f, 1.27f}}) {
        r = U(r, std::max(o - rad, std::fabs(p.y - y) - 0.035f), m.trim);
    }
    int n = dusk ? 8 : 12;
    for (int i = 0; i < n; i++) {
        float a = i * 2 * PI / n;
        v3 dir{std::cos(a), 0, std::sin(a)};
        v3 q = p - dir * 1.58f;
        float pillar = rbox(q, {0.13f, 0.42f, 0.13f}, 0.025f);
        pillar = std::max(pillar, -p.y + 0.25f);
        r = U(r, pillar, m.stone);
        r = U(r, nature::facetedRock(p - dir * 1.58f - v3(0, 0.78f, 0), {0.19f, 0.13f, 0.19f}, 300 + i, 10, 0.06f), m.trim);
        v3 e = p - dir * 1.3f - v3(0, 0.93f, 0);
        float rune = (std::fabs(dot(e, v3(-dir.z, 0, dir.x))) / 0.07f + std::fabs(e.y) / 0.11f - 1) * 0.05f;
        rune = std::max(rune, std::fabs(dot(e, dir)) - 0.025f);
        r = U(r, rune, m.glow);
    }
    r.d = std::max(r.d, -p.y);
    return r;
}

inline D corePedestal(v3 p, const CoreMats& m, bool dusk) {
    p.x /= 2;
    p.z /= 2;
    float d = octPrism(p, 0.98f, -0.1f, 0.65f);
    d = std::min(d, octPrism(p, 0.76f, 0.55f, 1.35f));
    D r{d, m.stone};
    for (float y : {0.05f, 0.58f, 1.18f}) r = U(r, std::max(oct(v2(p.x, p.z)) - (y > 1 ? 0.86f : 1.02f), std::fabs(p.y - y) - 0.065f), m.trim);
    for (int i = 0; i < 4; i++) {
        float a = i * PI / 2 + PI / 4;
        v3 dir{std::cos(a), 0, std::sin(a)};
        v3 q = rot(p - dir * 0.76f - v3(0, 0.75f, 0), {0, -a / DEG, 0});
        float panel = rbox(q, {0.22f, 0.31f, 0.04f}, 0.015f);
        r = U(r, panel, m.dark);
        float rune = std::max(std::fabs(q.x) - 0.035f, std::fabs(q.y) - 0.21f);
        rune = std::max(rune, std::fabs(q.z - 0.045f) - 0.015f);
        r = U(r, rune, m.glow);
    }
    return r;
}

inline D coreColumns(v3 p, const CoreMats& m, bool dusk) {
    p.x /= 2;
    p.z /= 2;
    D r = NONE;
    int n = dusk ? 6 : 4;
    for (int i = 0; i < n; i++) {
        float a = i * 2 * PI / n + (dusk ? 0 : PI / 4);
        v3 dir{std::cos(a), 0, std::sin(a)};
        auto P = [&](float rr, float yy) { return dir * rr + v3(0, yy, 0); };
        float foot = octPrism(p - P(1.02f, 0.12f), 0.25f, -0.1f, 0.28f);
        r = U(r, foot, m.trim);
        if (dusk) {
            float d0 = rcone(p, P(1.02f, 0.18f), P(1.34f, 1.1f), 0.18f, 0.13f);
            float d1 = rcone(p, P(1.34f, 1.1f), P(1.13f, 2.2f), 0.13f, 0.07f);
            float d2 = rcone(p, P(1.13f, 2.2f), P(0.75f, 2.85f), 0.07f, 0.012f);
            r = U(r, smin(d0, d1, 0.04f), m.stone);
            r = U(r, d2, m.trim);
            r = U(r, rcone(p, P(1.24f, 0.85f), P(1.65f, 1.45f), 0.1f, 0.01f), m.trim);
        } else {
            float col = rcone(p, P(1.02f, 0.18f), P(1.02f, 1.85f), 0.16f, 0.13f);
            r = U(r, col, m.stone);
            for (float y : {0.35f, 1.45f, 1.8f}) r = U(r, torus(p - P(1.02f, y), 0.15f, 0.035f), m.trim);
            float arch0 = rcone(p, P(1.02f, 1.82f), P(1.15f, 2.35f), 0.14f, 0.11f);
            float arch1 = rcone(p, P(1.15f, 2.35f), P(0.72f, 2.95f), 0.11f, 0.025f);
            r = U(r, smin(arch0, arch1, 0.06f), m.stone);
            r = U(r, rcone(p, P(0.78f, 2.84f), P(0.58f, 3.18f), 0.055f, 0.008f), m.trim);
        }
    }
    return r;
}

inline D coreCrown(v3 p, const CoreMats& m, bool dusk) {
    p.x /= 2;
    p.z /= 2;
    float o = oct(v2(p.x, p.z));
    float ring = std::max(std::max(o - 1.18f, -(o - 0.88f)), std::fabs(p.y) - 0.13f);
    D r{ring, m.trim};
    int n = dusk ? 8 : 12;
    for (int i = 0; i < n; i++) {
        float a = i * 2 * PI / n;
        v3 dir{std::cos(a), 0, std::sin(a)};
        r = U(r, rcone(p, dir * 1.05f + v3(0, 0.05f, 0), dir * 1.35f + v3(0, dusk ? 0.65f : 0.35f, 0), 0.075f, 0.008f), dusk ? m.stone : m.trim);
    }
    return r;
}

inline D coreCrystal(v3 p, const CoreMats& m, bool dusk) {
    p.x /= 2;
    p.z /= 2;
    float d = crystal(p - v3(0, 0.35f, 0), dusk ? 0.61f : 0.67f, 1.75f, 0.95f, 0.75f);
    D r{d, m.crystal};
    r = Paint(r, std::max(0.25f - p.z, std::fabs(p.y - 1.15f) - 0.055f), m.glow);
    float inner = crystal(rot(p - v3(0, 1.15f, 0), {0, 30, 0}) + v3(0, 0.6f, 0), 0.28f, 0.85f, 0.5f, 0.35f);
    r = U(r, inner, m.glow);
    if (!dusk) {
        for (int i = 0; i < 8; i++) {
            float a = i * PI / 4;
            v3 dir{std::cos(a), 0, std::sin(a)};
            r = U(r, rcone(p, dir * 0.58f + v3(0, 1.15f, 0), dir * 0.96f + v3(0, 1.15f, 0), 0.07f, 0.008f), m.trim);
        }
    } else {
        for (int i = 0; i < 5; i++) {
            float a = i * 2 * PI / 5;
            v3 dir{std::cos(a), 0, std::sin(a)};
            r = U(r, rcone(p, dir * 0.45f + v3(0, 0.5f, 0), dir * 0.9f + v3(0, 0.15f, 0), 0.09f, 0.008f), m.dark);
        }
    }
    return r;
}

inline D coreOrbit(v3 p, const CoreMats& m, bool dusk) {
    p.x /= 2;
    p.z /= 2;
    D r = NONE;
    int n = dusk ? 5 : 6;
    for (int i = 0; i < n; i++) {
        float a = i * 2 * PI / n;
        v3 c{1.05f * std::cos(a), 0.18f * std::sin(a * 2), 1.05f * std::sin(a)};
        v3 q = rot(p - c, {25, a / DEG, 20});
        r = U(r, crystal(q + v3(0, 0.22f, 0), 0.095f, 0.28f, 0.17f, 0.12f), i % 2 ? m.crystal : m.glow);
    }
    return r;
}

inline D coreBanner(v3 p, const CoreMats& m) {
    float tail = -1.55f + 0.3f * std::fabs(p.x) / 0.36f;
    float d2 = std::max(std::fabs(p.x) - 0.36f, std::max(p.y, tail - p.y));
    float wave = 0.035f * std::sin(p.y * 3 + p.x * 4);
    return {extrude(d2 + 0.01f, p.z - wave, 0.018f) - 0.01f, m.team};
}

inline D coreBannerTrim(v3 p, const CoreMats& m, bool dusk) {
    float tail = -1.55f + 0.3f * std::fabs(p.x) / 0.36f;
    float d2 = std::max(std::fabs(p.x) - 0.36f, std::max(p.y, tail - p.y));
    float wave = 0.035f * std::sin(p.y * 3 + p.x * 4);
    float slab = extrude(d2 + 0.01f, p.z - wave, 0.022f) - 0.01f;
    D r{std::max(slab, -(d2 + 0.05f)), m.trim};
    v2 e{p.x, p.y + 0.65f};
    float sigil;
    if (dusk)
        sigil = (std::fabs(e.x) / 0.15f + std::fabs(e.y) / 0.23f - 1) * 0.09f;
    else {
        float a = std::atan2(e.y, e.x);
        sigil = length(e) - (0.1f + 0.11f * std::pow(std::fabs(std::cos(4 * a)), 6));
    }
    r = U(r, std::max(slab - 0.003f, std::max(sigil, -(p.z - wave))), m.glow);
    r = U(r, capsule(p, {-0.45f, 0.02f, 0}, {0.45f, 0.02f, 0}, 0.04f), m.trim);
    return r;
}

inline D coreStairs(v3 p, const CoreMats& m, bool dusk) {
    D r = NONE;
    for (int i = 0; i < 5; i++) {
        float h = 0.82f - i * 0.145f;
        float z = 3.85f + i * 0.35f;
        float step = rbox(p - v3(0, h * 0.5f, z), {1.05f + i * 0.07f, h * 0.5f, 0.24f}, 0.025f);
        r = U(r, step, m.stone);
        float lip = rbox(p - v3(0, h - 0.025f, z + 0.19f), {1.08f + i * 0.07f, 0.035f, 0.07f}, 0.012f);
        r = U(r, lip, m.trim);
    }
    for (int side : {-1, 1}) {
        v3 at{side * 1.35f, 0.65f, 3.9f};
        r = U(r, rbox(p - at, {0.22f, 0.65f, 0.3f}, 0.035f), m.stone);
        r = U(r, crystal(p - at - v3(0, 0.62f, 0), 0.16f, dusk ? 0.55f : 0.35f, 0.22f), m.trim);
    }
    r.d = std::max(r.d, -p.y);
    return r;
}

inline void buildCore(Asset& a, bool dusk) {
    a.cell = 384;
    a.ppm = 21;
    a.anchor = {dusk ? 236.f : 148.f, 292};
    a.dirs = 1;
    a.worldHeight = 360;
    a.lineDepth = 0.3f;
    a.modelHeight = 9;
    a.triBudget = 14000;
    a.meshVoxel = 0.0085f;
    a.aoRadius = 0.42f;
    a.texSize = 1536;
    a.teamColor = rgb(dusk ? 0xee4d56 : 0x21cdbe);

    CoreMats m;
    Material st = kit::stone(rgb(dusk ? 0x37333f : 0xb7ad99), rgb(dusk ? 0x1d1a25 : 0x7f7667));
    st.vary = 0.38f;
    st.top = rgb(dusk ? 0x4b3a50 : 0xc9bfa7);
    st.topAmt = 0.18f;
    m.stone = a.mat(st);
    m.trim = a.mat(dusk ? kit::metal(rgb(0x66505f), 26, 0.65f, 0.45f) : kit::metal(rgb(0xd0a34c), 32, 0.85f, 0.55f));
    m.dark = a.mat(kit::stone(rgb(dusk ? 0x17131d : 0x4d554f), rgb(dusk ? 0x0d0b12 : 0x303a35)));
    Material cr = kit::glow(rgb(dusk ? 0x7d2858 : 0x358f83), 0.72f, 0.45f, true);
    cr.albedo = rgb(dusk ? 0x641f48 : 0x357f78);
    m.crystal = a.mat(cr);
    m.glow = a.mat(kit::glow(rgb(dusk ? 0xc23a56 : 0xe5ad4e), 1.15f, 0.5f, true));
    m.team = a.mat(teamCloth());

    const float MID = 1.35f, CROWN = 4.25f;
    a.bone("root", "", {0, 0, 0});
    a.bone("mid", "root", {0, MID, 0});
    a.bone("crown", "mid", {0, CROWN - MID, 0});
    a.bone("crystal", "root", {0, 5.65f, 0});
    a.bone("orbit", "root", {0, 6.65f, 0});
    a.bone("banner_f", "mid", {0, 1.6f, 2.0f}, {-6, 0, 0});
    a.bone("banner_b", "mid", {0, 1.6f, -2.0f}, {-6, 180, 0});
    struct Deb { v3 rest, size, land, spin; };
    const Deb debris[] = {{{0.5f, 2.2f, 0.2f}, {0.3f, 0.22f, 0.26f}, {-2.2f, 0.2f, -1.1f}, {20, 35, 8}},
                          {{-0.4f, 2.6f, 0.3f}, {0.34f, 0.2f, 0.28f}, {2.1f, 0.19f, 0.8f}, {-10, 70, 15}},
                          {{0.2f, 3.1f, -0.4f}, {0.28f, 0.2f, 0.24f}, {0.7f, 0.18f, 2.25f}, {12, -40, -20}},
                          {{-0.3f, 3.5f, 0.25f}, {0.26f, 0.18f, 0.23f}, {-1.1f, 0.17f, 2.0f}, {-25, 15, 10}},
                          {{0.45f, 2.0f, -0.2f}, {0.3f, 0.21f, 0.25f}, {1.6f, 0.2f, -1.9f}, {5, 80, -12}},
                          {{-0.35f, 3.0f, -0.3f}, {0.24f, 0.18f, 0.22f}, {-2.4f, 0.17f, 1.2f}, {30, -60, 25}}};
    for (int i = 0; i < 6; i++) a.bone("deb" + std::to_string(i), "root", debris[i].rest);

    a.part("base", "root", {-4.5f, -0.05f, -4.5f}, {4.5f, 1.3f, 4.5f}, [=](v3 p) { return coreBase(p, m, dusk); }, 0);
    a.part("stairs", "root", {-1.8f, -0.05f, 3.35f}, {1.8f, 2.15f, 5.7f}, [=](v3 p) { return coreStairs(p, m, dusk); }, 1);
    a.part("pedestal", "mid", {-2.3f, -0.15f, -2.3f}, {2.3f, 1.5f, 2.3f}, [=](v3 p) { return corePedestal(p, m, dusk); }, 1);
    a.part("columns", "mid", {-3.7f, -0.15f, -3.7f}, {3.7f, 3.4f, 3.7f}, [=](v3 p) { return coreColumns(p, m, dusk); }, 1);
    a.part("crown", "crown", {-3.1f, -0.2f, -3.1f}, {3.1f, 0.9f, 3.1f}, [=](v3 p) { return coreCrown(p, m, dusk); }, 1);
    a.part("crystal", "crystal", {-2.64f, -0.6f, -2.64f}, {2.64f, 3.3f, 2.64f}, [=](v3 p) { return coreCrystal(p, m, dusk); }, 2).voxel = 0.006f;
    a.part("orbit", "orbit", {-2.7f, -0.55f, -2.7f}, {2.7f, 0.7f, 2.7f}, [=](v3 p) { return coreOrbit(p, m, dusk); }, 2).voxel = 0.006f;
    for (const char* bn : {"banner_f", "banner_b"}) {
        std::string b = bn;
        a.part(b, b, {-0.42f, -1.65f, -0.09f}, {0.42f, 0.07f, 0.09f}, [=](v3 p) { return coreBanner(p, m); }, 1).team = true;
        a.part(b + "_trim", b, {-0.49f, -1.65f, -0.1f}, {0.49f, 0.08f, 0.1f}, [=](v3 p) { return coreBannerTrim(p, m, dusk); }, 1);
    }
    for (int i = 0; i < 6; i++) {
        v3 sz = debris[i].size;
        Part& pt = a.part("debris" + std::to_string(i), "deb" + std::to_string(i), -sz - v3(0.05f), sz + v3(0.05f), [=](v3 p) {
            return D{facetedRock(p, sz, 500 + i, 12, 0.12f), m.stone};
        }, 1);
        pt.tag = "loose";
    }

    auto calm = [&](float t) {
        Pose p = a.pose();
        kit::Sym s{a, p};
        s.t("crystal", 0, 0.13f * std::sin(2 * PI * t), 0);
        s.r("crystal", 0, 60 * t, 0);
        s.r("orbit", 0, (dusk ? -72 : 60) * t, 0);
        s.t("orbit", 0, 0.09f * std::sin(2 * PI * t + 0.7f), 0);
        p.glow = 1 + 0.28f * std::sin(2 * PI * t);
        return p;
    };
    {
        Clip& c = a.clip("idle", 24, 12, true);
        for (int i = 0; i < 8; i++) c.keys.push_back({i / 8.f, calm(i / 8.f)});
    }
    {
        Clip& c = a.clip("attack", 16, 14, false, 8);
        Pose p0 = calm(0), draw = calm(0), surge = calm(0), recover = calm(0);
        kit::Sym{a, draw}.t("crystal", 0, -0.25f, 0).r("orbit", 0, -45, 0);
        draw.glow = 1.5f;
        kit::Sym{a, surge}.t("crystal", 0, 0.4f, 0).r("crystal", 0, 60, 0).r("orbit", 0, 180, 0);
        surge.glow = 3.f;
        kit::Sym{a, recover}.r("crystal", 0, 60, 0).r("orbit", 0, 360, 0);
        c.keys = {{0, p0}, {5.f / 15, draw, 0.6f}, {7.f / 15, draw, 1, 2.f}, {8.f / 15, surge, 0}, {11.f / 15, recover, 0.6f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("destroyed", 24, 12, false);
        Pose p0 = calm(0), charge = calm(0.2f), crack = calm(0), fall = a.pose(), rubble = a.pose();
        charge.glow = 3.2f;
        kit::Sym{a, charge}.t("crystal", 0, 0.65f, 0).r("orbit", 0, 120, 0);
        kit::Sym{a, crack}.r("mid", 0, 0, dusk ? -5 : 5).t("crystal", 0, -0.25f, 0).r("crystal", 12, 30, dusk ? -10 : 10);
        crack.glow = 2.2f;
        float sign = dusk ? -1.f : 1.f;
        kit::Sym{a, fall}.t("mid", sign * 0.65f, 0.75f, 0.2f).r("mid", 8, 0, sign * 30).t("crystal", sign * 1.2f, -3.4f, 0.6f).r("crystal", 20, 60, sign * 55).t("orbit", 0, -3.5f, 0).r("orbit", 0, 240, 0);
        kit::Sym{a, rubble}.t("mid", sign * 1.6f, 2.2f - MID, 0.45f).r("mid", 10, 0, sign * 35).r("crown", 0, 0, sign * 8).t("crystal", sign * 3.6f, 1.85f - 5.65f, 2.0f).r("crystal", 15, 40, sign * 79).t("orbit", sign * 2.2f, 0.8f - 6.65f, 0.6f).r("orbit", 0, 200, 0);
        for (int i = 0; i < 6; i++) {
            std::string b = "deb" + std::to_string(i);
            v3 land = debris[i].land - debris[i].rest;
            land.y += 0.32f;
            kit::Sym{a, fall}.t(b, land.x * 0.55f, land.y * 0.3f + 0.8f, land.z * 0.55f).r(b, debris[i].spin.x * 0.5f, debris[i].spin.y * 0.5f, debris[i].spin.z * 0.5f);
            kit::Sym{a, rubble}.t(b, land.x, land.y, land.z).r(b, debris[i].spin.x, debris[i].spin.y, debris[i].spin.z);
        }
        fall.glow = 0.8f;
        rubble.glow = 0.06f;
        c.keys = {{0, p0}, {3.f / 23, charge, 0.5f}, {5.f / 23, crack, 0.7f}, {8.f / 23, crack, 1, 1.8f}, {13.f / 23, fall, 0, 1.5f}, {17.f / 23, rubble, 0, 1.3f}, {1, rubble, 1}};
    }
}

enum class TreeKind { Oak, Birch, Dusk, Autumn };
struct TreeMats {
    int bark, mark, leaf, leaf2, leaf3;
};

inline v3 treeCentre(TreeKind kind, int i) {
    static const v3 oak[] = {{-0.9f, 3.0f, 0}, {0.85f, 3.1f, 0.2f}, {-0.5f, 3.8f, -0.3f}, {0.55f, 4.0f, 0.1f},
                             {0, 4.55f, 0}, {0, 3.3f, 0.75f}, {0, 3.45f, -0.75f}};
    static const v3 birch[] = {{-0.42f, 2.9f, 0}, {0.38f, 3.35f, 0.1f}, {-0.32f, 3.9f, -0.12f},
                               {0.3f, 4.4f, 0.08f}, {-0.12f, 4.9f, 0}, {0.05f, 5.25f, -0.05f}};
    static const v3 dusk[] = {{-0.95f, 2.55f, 0}, {0.8f, 3.0f, -0.2f}, {-0.55f, 3.55f, 0.25f}, {0.42f, 4.05f, 0}, {0.05f, 4.5f, -0.1f}};
    static const v3 autumn[] = {{-0.85f, 2.9f, 0.1f}, {0.9f, 3.05f, 0}, {-0.45f, 3.75f, 0.3f},
                                {0.55f, 3.95f, -0.2f}, {0, 4.5f, 0}, {0, 3.25f, -0.7f}};
    switch (kind) {
        case TreeKind::Oak: return oak[i];
        case TreeKind::Birch: return birch[i];
        case TreeKind::Dusk: return dusk[i];
        case TreeKind::Autumn: return autumn[i];
    }
    return {};
}

inline int treeClusters(TreeKind kind) {
    switch (kind) {
        case TreeKind::Oak: return 7;
        case TreeKind::Birch: return 6;
        case TreeKind::Dusk: return 5;
        case TreeKind::Autumn: return 6;
    }
    return 0;
}

inline D treeTrunk(v3 p, const TreeMats& m, TreeKind kind) {
    bool birch = kind == TreeKind::Birch;
    bool dusk = kind == TreeKind::Dusk;
    float h = birch ? 3.9f : (dusk ? 3.1f : 3.25f);
    float r = birch ? 0.16f : (dusk ? 0.25f : 0.29f);
    float d = rcone(p, {0, -0.04f, 0}, {dusk ? 0.18f : -0.04f, h * 0.45f, 0.03f}, r * 1.15f, r * 0.82f);
    d = smin(d, rcone(p, {dusk ? 0.18f : -0.04f, h * 0.4f, 0.03f}, {dusk ? -0.15f : 0.08f, h * 0.78f, -0.04f}, r * 0.84f, r * 0.53f), 0.06f);
    d = smin(d, rcone(p, {dusk ? -0.15f : 0.08f, h * 0.74f, -0.04f}, {dusk ? 0.1f : 0, h, 0}, r * 0.55f, r * 0.22f), 0.045f);
    D rD{d, m.bark};
    if (birch) {
        float a = std::atan2(p.z, p.x);
        float marks = std::sin(p.y * 23 + std::sin(a * 3) * 1.8) - 0.58f;
        marks = std::max(marks, -std::fabs(std::sin(a * 2.5f + p.y * 2)) + 0.35f);
        rD = Paint(rD, marks, m.mark);
    } else {
        float a = std::atan2(p.z, p.x);
        float ridge = std::fabs(std::sin(a * 7 + p.y * 1.3f)) - 0.12f;
        rD = Paint(rD, std::max(ridge, -0.25f), m.mark);
    }
    for (int i = 0; i < 6; i++) {
        float a = i * PI / 3 + 0.25f;
        v3 dir{std::cos(a), 0, std::sin(a)};
        float root = rcone(p, dir * 0.06f + v3(0, 0.32f, 0), dir * (r * 2.7f) + v3(0, 0.015f, 0), r * 0.38f, 0.025f);
        rD = SU(rD, root, m.bark, 0.055f);
    }
    rD.d = std::max(rD.d, -p.y);
    return rD;
}

inline D treeCrown(v3 p, const TreeMats& m, TreeKind kind) {
    p += v3(0, 2, 0);
    D r = NONE;
    int n = treeClusters(kind);
    for (int i = 0; i < n; i++) {
        v3 c = treeCentre(kind, i);
        v3 start{(i % 2 ? 0.05f : -0.04f), 1.75f + (i % 3) * 0.22f, 0};
        v3 mid = (start + c) * 0.5f + v3(kind == TreeKind::Dusk ? (i % 2 ? 0.25f : -0.25f) : 0, 0.1f, 0);
        r = SU(r, rcone(p, start, mid, kind == TreeKind::Birch ? 0.075f : 0.12f, 0.065f), m.bark, 0.04f);
        r = SU(r, rcone(p, mid, c - v3(0, 0.2f, 0), 0.065f, 0.025f), m.bark, 0.03f);
        if (kind == TreeKind::Dusk) {
            v3 tip = c + v3(i % 2 ? 0.35f : -0.35f, 0.45f, 0.1f);
            r = U(r, rcone(p, c - v3(0, 0.3f, 0), tip, 0.055f, 0.006f), m.mark);
        }
        float base = kind == TreeKind::Birch ? 0.52f : (kind == TreeKind::Dusk ? 0.54f : 0.76f);
        v3 radii = kind == TreeKind::Birch ? v3(base, base * 1.25f, base) : v3(base * 1.15f, base * 0.85f, base);
        int leafMat = i % 3 == 0 ? m.leaf2 : m.leaf;
        for (int j = 0; j < 3; j++) {
            float a = j * 2.4f + i;
            v3 off{radii.x * 0.35f * std::cos(a), radii.y * 0.25f * (j - 1), radii.z * 0.35f * std::sin(a)};
            float clump = ellipsoid(p - c - off, radii * (j == 0 ? 0.58f : 0.5f));
            r = SU(r, clump, j == 1 ? m.leaf3 : leafMat, 0.075f);
        }
        int leaves = kind == TreeKind::Dusk ? 8 : 14;
        for (int j = 0; j < leaves; j++) {
            float a = j * 2.39996f + i * 0.7f;
            float yy = -0.35f + 0.7f * ((j + 0.5f) / leaves);
            v3 dir{std::cos(a) * std::sqrt(1 - yy * yy), yy, std::sin(a) * std::sqrt(1 - yy * yy)};
            v3 at = c + v3(dir.x * radii.x, dir.y * radii.y, dir.z * radii.z) * 0.58f;
            float len = kind == TreeKind::Birch ? 0.34f : 0.44f;
            r = U(r, veinedLeaf(p, at, {35.f + yy * 45, -a / DEG, 0}, len, len * 0.32f, j % 3 == 0 ? m.leaf3 : leafMat, m.leaf2, 0.018f));
        }
    }
    return r;
}

inline void buildTree(Asset& a, TreeKind kind) {
    a.cell = 256;
    a.ppm = 34;
    a.anchor = {128, 194};
    a.dirs = 1;
    a.worldHeight = kind == TreeKind::Dusk ? 210 : 240;
    a.lineDepth = 0.22f;
    a.modelHeight = kind == TreeKind::Birch ? 5.8f : (kind == TreeKind::Dusk ? 4.9f : 5.4f);
    a.triBudget = 6200;
    a.meshVoxel = 0.0095f;
    a.texSize = 2048;
    a.aoRadius = 0.32f;

    TreeMats m;
    if (kind == TreeKind::Birch) {
        m.bark = a.mat(bark(rgb(0xc0bba4), rgb(0x817c6b)));
        m.mark = a.mat(bark(rgb(0x45463f), rgb(0x282c27)));
        m.leaf = a.mat(foliage(rgb(0x4c7043), rgb(0x29452f), rgb(0x91a061)));
    } else if (kind == TreeKind::Dusk) {
        m.bark = a.mat(bark(rgb(0x39323a), rgb(0x1d1b22)));
        m.mark = a.mat(bark(rgb(0x67505a), rgb(0x352b35)));
        m.leaf = a.mat(foliage(rgb(0x49344f), rgb(0x251f31), rgb(0x79516c)));
    } else if (kind == TreeKind::Autumn) {
        m.bark = a.mat(bark(rgb(0x67503a), rgb(0x382d23)));
        m.mark = a.mat(bark(rgb(0x3f3327), rgb(0x241f19)));
        m.leaf = a.mat(foliage(rgb(0xa46a2c), rgb(0x67401f), rgb(0xd69c45)));
    } else {
        m.bark = a.mat(bark(rgb(0x65503a), rgb(0x372d23)));
        m.mark = a.mat(bark(rgb(0x403429), rgb(0x27231c)));
        m.leaf = a.mat(foliage(rgb(0x3e6336), rgb(0x213d29), rgb(0x81934f)));
    }
    if (kind == TreeKind::Autumn) {
        m.leaf2 = a.mat(foliage(rgb(0xc18b36), rgb(0x805324), rgb(0xe0b55c)));
        m.leaf3 = a.mat(foliage(rgb(0x844127), rgb(0x4d2b21), rgb(0xb86b36)));
    } else if (kind == TreeKind::Dusk) {
        m.leaf2 = a.mat(foliage(rgb(0x68405c), rgb(0x352538), rgb(0x98637c)));
        m.leaf3 = a.mat(foliage(rgb(0x303c35), rgb(0x1b2824), rgb(0x556148)));
    } else {
        m.leaf2 = a.mat(foliage(rgb(0x617844), rgb(0x354c2e), rgb(0xa3a65e)));
        m.leaf3 = a.mat(foliage(rgb(0x2e5234), rgb(0x193324), rgb(0x668148)));
    }

    a.bone("root", "", {0, 0, 0});
    a.bone("trunk", "root", {0, 0, 0});
    a.bone("crown", "trunk", {0, 2, 0});
    a.part("trunk", "trunk", {-1.0f, -0.05f, -1.0f}, {1.0f, 4.1f, 1.0f}, [=](v3 p) { return treeTrunk(p, m, kind); }, 0);
    a.part("crown", "crown", {-2.75f, -0.4f, -2.4f}, {2.75f, 4.4f, 2.4f}, [=](v3 p) { return treeCrown(p, m, kind); }, 1);
    wind(a, kind == TreeKind::Dusk ? 0.9f : 0.55f, kind == TreeKind::Birch ? 1.8f : 1.35f);
}

inline void buildRock(Asset& a, int variant) {
    a.cell = 128;
    a.ppm = 58;
    a.anchor = {64, 94};
    a.dirs = 1;
    a.worldHeight = 42;
    a.lineDepth = 0.08f;
    a.modelHeight = variant == 0 ? 0.9f : 1.15f;
    a.triBudget = 2000;
    a.meshVoxel = 0.0065f;
    a.texSize = 1024;
    a.aoRadius = 0.14f;
    Material st = kit::stone(rgb(0x777b6b), rgb(0x464e43));
    st.top = rgb(0x627348);
    st.topAmt = 0.28f;
    st.topNoise = 5;
    st.edge = 0.12f;
    int stone = a.mat(st);
    int dark = a.mat(kit::stone(rgb(0x3b423b), rgb(0x242c27)));
    a.bone("root", "", {0, 0, 0});
    a.part("rock", "root", {-1.1f, -0.05f, -0.9f}, {1.1f, 1.35f, 0.9f}, [=](v3 p) {
        v3 r = variant == 0 ? v3(0.72f, 0.46f, 0.58f) : v3(0.55f, 0.68f, 0.48f);
        v3 c{0, r.y - 0.03f, 0};
        D d{facetedRock(p - c, r, variant ? 913 : 811, 24, 0.14f), stone};
        v3 r2 = variant == 0 ? v3(0.32f, 0.25f, 0.3f) : v3(0.3f, 0.36f, 0.27f);
        d = U(d, facetedRock(p - v3(0.58f, r2.y - 0.02f, 0.16f), r2, 941 + variant, 16, 0.12f), stone);
        v3 q = rot(p - c, {0, 0, variant ? -22.f : 28.f});
        float crack = rbox(q - v3(0.05f, 0.03f, r.z * 0.88f), {0.022f, r.y * 0.72f, 0.13f}, 0.005f);
        d = Carve(d, crack, dark);
        for (int i = 0; i < 3; i++) {
            v3 sz{0.11f + i * 0.025f, 0.07f + i * 0.015f, 0.1f + i * 0.02f};
            v3 at{-0.62f + i * 0.42f, sz.y - 0.01f, 0.5f + 0.06f * (i % 2)};
            d = U(d, facetedRock(p - at, sz, 970 + i + variant * 10, 10, 0.1f), stone);
        }
        d.d = std::max(d.d, -p.y);
        return d;
    }, 0);
    Clip& c = a.clip("idle", 1, 1, true);
    c.keys = {{0, a.pose()}};
}

}  // namespace nature
