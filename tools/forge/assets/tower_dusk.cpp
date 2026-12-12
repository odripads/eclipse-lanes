// Dusk guard tower: basalt masonry, thorn buttresses and a floating violet-red crystal.
#include "kit_nature.h"
using namespace kit;

namespace {
struct Mats {
    int stone, edge, iron, crystal, slit, team, glow;
};
constexpr float BASE_TOP = 1.05f, SHAFT_TOP = 4.55f, SEAM1 = 1.85f, SEAM2 = 3.55f;

float shaftR(float y) { return mixf(0.94f, 0.64f, sat((y - BASE_TOP) / (SHAFT_TOP - BASE_TOP))); }
float seam(v3 p, float y0, uint32_t seed) {
    float a = std::atan2(p.z, p.x);
    float s = y0 + 0.15f * std::sin(a * 3 + seed) + 0.07f * std::sin(a * 7 + seed * 0.3f);
    return (p.y - s) / 1.3f;
}

D base(v3 p, const Mats& m) {
    float o = nature::oct(v2(p.x, p.z));
    float d = std::max(o - 1.65f, p.y - 0.22f);
    d = std::min(d, std::max(o - 1.43f, p.y - 0.48f));
    d = std::min(d, std::max(o - (1.18f - 0.09f * smoothstep(0.48f, 1.05f, p.y)), p.y - BASE_TOP));
    d = std::max(d, -p.y);
    D r{d, m.stone};
    for (float y : {0.22f, 0.48f}) r = U(r, std::max(o - (y < 0.3f ? 1.66f : 1.44f), std::fabs(p.y - y) - 0.025f), m.edge);
    r = U(r, std::max(o - 1.16f, std::fabs(p.y - 0.98f) - 0.055f), m.iron);
    for (int i = 0; i < 8; i++) {
        float a = i * PI / 4 + PI / 8;
        v3 dir{std::cos(a), 0, std::sin(a)};
        v3 q = p - dir * 1.05f;
        float bt = rcone(q, {0, 0.12f, 0}, {0, 1.25f, 0}, 0.22f, 0.1f);
        r = U(r, bt, m.stone);
        r = U(r, rcone(q, {0, 0.92f, 0}, dir * 0.27f + v3(0, 1.63f, 0), 0.12f, 0.012f), m.edge);
        v3 rune = p - dir * 1.25f - v3(0, 0.65f, 0);
        float mark = std::max(std::fabs(dot(rune, v3(-dir.z, 0, dir.x))) - 0.035f, std::fabs(rune.y) - 0.11f);
        mark = std::max(mark, std::fabs(dot(rune, dir)) - 0.025f);
        r = U(r, mark, m.glow);
    }
    r.d = std::max(r.d, -p.y);
    return r;
}

D shaft(v3 p, const Mats& m) {
    float R = shaftR(p.y);
    float d = nature::octPrism(p, R, BASE_TOP - 0.04f, SHAFT_TOP);
    D r{d, m.stone};
    const float CH = 0.31f;
    float cy = (p.y - BASE_TOP) / CH;
    int course = (int)std::floor(cy);
    float hg = std::fabs(cy - std::floor(cy + 0.5f)) * CH;
    float a = std::atan2(p.z, p.x) / (2 * PI) * 16 + (course & 1) * 0.5f;
    float vg = std::fabs(a - std::floor(a + 0.5f)) * (2 * PI / 16) * R;
    float groove = std::min(hg, vg) - 0.014f;
    r = Carve(r, std::max(groove, -(d + 0.018f)), m.slit);
    for (float y : {2.45f, 3.86f}) {
        float band = std::max(nature::oct(v2(p.x, p.z)) - (shaftR(y) + 0.055f), std::fabs(p.y - y) - 0.06f);
        r = U(r, band, m.iron);
        for (int i = 0; i < 8; i++) {
            float ang = i * PI / 4;
            v3 dir{std::cos(ang), 0, std::sin(ang)};
            r = U(r, sphere(p - dir * (shaftR(y) + 0.07f) - v3(0, y, 0), 0.027f), m.edge);
        }
    }
    for (int level = 0; level < 3; level++) {
        float y = 1.45f + level * 1.05f;
        for (int i = 0; i < 4; i++) {
            float ang = i * PI / 2 + level * 0.35f;
            v3 dir{std::cos(ang), 0, std::sin(ang)};
            v3 a0 = dir * (shaftR(y) - 0.03f) + v3(0, y, 0);
            v3 a1 = dir * (shaftR(y) + 0.35f) + v3(0, y + 0.5f, 0);
            r = U(r, rcone(p, a0, a1, 0.13f, 0.015f), m.edge);
        }
    }
    float fa = std::atan2(p.z, p.x);
    float k = std::floor(fa / (PI / 2) + 0.5f) * (PI / 2);
    v2 u{std::cos(k) * p.x + std::sin(k) * p.z, -std::sin(k) * p.x + std::cos(k) * p.z};
    float slit = std::max(std::fabs(u.y) - 0.045f, std::fabs(p.y - 3.14f) - 0.24f);
    slit = std::max(slit, -(u.x - shaftR(p.y) + 0.12f));
    r = Carve(r, slit, m.glow);
    return r;
}

D crown(v3 p, const Mats& m) {
    float o = nature::oct(v2(p.x, p.z));
    float dish = std::max(o - (0.72f + 0.25f * smoothstep(0, 0.35f, p.y)), std::max(-p.y, p.y - 0.38f));
    dish = std::max(dish, -(o - 0.52f + std::max(0.f, p.y - 0.28f) * 2));
    D r{dish, m.stone};
    r = U(r, std::max(std::max(o - 1.0f, -(o - 0.84f)), std::fabs(p.y - 0.31f) - 0.05f), m.iron);
    for (int i = 0; i < 6; i++) {
        float a = i * PI / 3;
        v3 dir{std::cos(a), 0, std::sin(a)};
        auto P = [&](float rr, float yy) { return dir * rr + v3(0, yy, 0); };
        float d0 = rcone(p, P(0.76f, 0.25f), P(1.02f, 0.82f), 0.15f, 0.11f);
        float d1 = rcone(p, P(1.02f, 0.82f), P(0.9f, 1.42f), 0.11f, 0.065f);
        float d2 = rcone(p, P(0.9f, 1.42f), P(0.47f, 1.95f), 0.065f, 0.008f);
        r = U(r, smin(d0, d1, 0.035f), m.stone);
        r = U(r, d2, m.edge);
        r = U(r, nature::facetedRock(p - P(1.02f, 0.82f), {0.14f, 0.14f, 0.14f}, 71 + i, 10, 0.06f), m.iron);
    }
    return r;
}

D crystalShape(v3 p, const Mats& m) {
    float d = crystal(p - v3(0, 0.3f, 0), 0.29f, 0.78f, 0.48f, 0.4f);
    D r{d, m.crystal};
    r = U(r, crystal(rot(p - v3(0, 0.72f, 0), {0, 30, 0}) + v3(0, 0.48f, 0), 0.13f, 0.5f, 0.35f), m.glow);
    return r;
}

D shards(v3 p, const Mats& m) {
    float d = 1e9f;
    for (int i = 0; i < 4; i++) {
        float a = i * PI / 2;
        v3 c{0.76f * std::cos(a), 0.1f * (i % 2), 0.76f * std::sin(a)};
        v3 q = rot(p - c, {25, a / DEG, 15});
        d = std::min(d, crystal(q + v3(0, 0.16f, 0), 0.065f, 0.19f, 0.12f, 0.09f));
    }
    return {d, m.crystal};
}

D banner(v3 p, const Mats& m) {
    float tail = -1.22f + 0.19f * std::fabs(p.x) / 0.28f + 0.05f * std::sin(p.x * 35);
    float d2 = std::max(std::fabs(p.x) - 0.28f, std::max(p.y + 0.02f, tail - p.y));
    float wave = 0.025f * std::sin(p.y * 4 + p.x * 3);
    return {extrude(d2 + 0.007f, p.z - wave, 0.013f) - 0.007f, m.team};
}

D bannerTrim(v3 p, const Mats& m) {
    float tail = -1.22f + 0.19f * std::fabs(p.x) / 0.28f + 0.05f * std::sin(p.x * 35);
    float d2 = std::max(std::fabs(p.x) - 0.28f, std::max(p.y + 0.02f, tail - p.y));
    float wave = 0.025f * std::sin(p.y * 4 + p.x * 3);
    float slab = extrude(d2 + 0.007f, p.z - wave, 0.016f) - 0.007f;
    float hem = std::max(slab, -(d2 + 0.038f));
    v2 e{p.x, p.y + 0.48f};
    float diamond = (std::fabs(e.x) / 0.11f + std::fabs(e.y) / 0.17f - 1) * 0.07f;
    float eye = std::max(slab - 0.002f, std::max(diamond, -(p.z - wave)));
    D r{std::min(hem, eye), m.edge};
    r = U(r, capsule(p, {-0.35f, 0, 0}, {0.35f, 0, 0}, 0.032f), m.iron);
    return r;
}

struct Deb { v3 rest, size, land, spin; };
const Deb DEBRIS[] = {{{0.2f, 2.2f, 0.1f}, {0.24f, 0.17f, 0.2f}, {-1.7f, 0.16f, -0.8f}, {20, 35, 8}},
                      {{-0.2f, 2.6f, 0.15f}, {0.26f, 0.16f, 0.22f}, {1.7f, 0.15f, 0.6f}, {-10, 70, 15}},
                      {{0.1f, 2.95f, -0.2f}, {0.21f, 0.14f, 0.18f}, {0.5f, 0.13f, 1.85f}, {12, -40, -20}},
                      {{-0.15f, 3.2f, 0.2f}, {0.2f, 0.14f, 0.17f}, {-0.8f, 0.13f, 1.7f}, {-25, 15, 10}},
                      {{0.25f, 2.0f, -0.1f}, {0.25f, 0.15f, 0.2f}, {1.2f, 0.14f, -1.5f}, {5, 80, -12}},
                      {{-0.2f, 3.0f, -0.2f}, {0.18f, 0.13f, 0.17f}, {-2.0f, 0.12f, 0.95f}, {30, -60, 25}}};

void build(Asset& a) {
    a.cell = 320;
    a.ppm = 28;
    a.anchor = {196, 236};
    a.dirs = 1;
    a.worldHeight = 290;
    a.lineDepth = 0.24f;
    a.modelHeight = 7;
    a.triBudget = 13200;
    a.meshVoxel = 0.008f;
    a.aoRadius = 0.32f;
    a.texSize = 1536;
    a.teamColor = rgb(0xee4d56);

    Mats m;
    Material st = stone(rgb(0x3d3a46), rgb(0x211f29));
    st.vary = 0.45f;
    st.top = rgb(0x514153);
    st.topAmt = 0.18f;
    m.stone = a.mat(st);
    m.edge = a.mat(stone(rgb(0x685663), rgb(0x3c323e)));
    m.iron = a.mat(metal(rgb(0x54434f), 24, 0.65f, 0.45f));
    Material cr = glow(rgb(0x8f2f5d), 0.82f, 0.45f, true);
    cr.albedo = rgb(0x7d2c52);
    m.crystal = a.mat(cr);
    m.glow = a.mat(glow(rgb(0xc43c58), 1.35f, 0.55f, true));
    m.slit = a.mat(flat(rgb(0x15121c)));
    m.team = a.mat(nature::teamCloth());

    a.bone("root", "", {0, 0, 0});
    a.bone("shaft_mid", "root", {0, SEAM1, 0});
    a.bone("shaft_hi", "shaft_mid", {0, SEAM2 - SEAM1, 0});
    a.bone("crown", "shaft_hi", {0, SHAFT_TOP - SEAM2, 0});
    a.bone("crystal", "root", {0, SHAFT_TOP + 0.85f, 0});
    a.bone("orbit", "root", {0, SHAFT_TOP + 1.25f, 0});
    a.bone("banner_f", "shaft_hi", {0, 3.86f - SEAM2 + 0.06f, 0.79f}, {-5, 0, 0});
    a.bone("banner_b", "shaft_hi", {0, 3.86f - SEAM2 + 0.06f, -0.79f}, {-5, 180, 0});
    for (int i = 0; i < 6; i++) a.bone("deb" + std::to_string(i), "root", DEBRIS[i].rest);

    a.part("base", "root", {-1.96f, -0.05f, -1.96f}, {1.96f, 1.96f, 1.96f}, [=](v3 p) { return base(p, m); }, 0);
    a.part("shaft_lo", "root", {-1.35f, 0.95f, -1.35f}, {1.35f, SEAM1 + 0.4f, 1.35f}, [=](v3 p) {
        D d = shaft(p, m); d.d = std::max(d.d, seam(p, SEAM1, 3)); return d;
    });
    a.part("shaft_mid", "shaft_mid", {-1.35f, -0.4f, -1.35f}, {1.35f, SEAM2 - SEAM1 + 0.4f, 1.35f}, [=](v3 p) {
        v3 q = p + v3(0, SEAM1, 0); D d = shaft(q, m);
        d.d = std::max(d.d, std::max(-seam(q, SEAM1, 3), seam(q, SEAM2, 9))); return d;
    });
    a.part("shaft_hi", "shaft_hi", {-1.3f, -0.4f, -1.3f}, {1.3f, SHAFT_TOP - SEAM2 + 0.06f, 1.3f}, [=](v3 p) {
        v3 q = p + v3(0, SEAM2, 0); D d = shaft(q, m); d.d = std::max(d.d, -seam(q, SEAM2, 9)); return d;
    });
    a.part("crown", "crown", {-1.2f, -0.06f, -1.2f}, {1.2f, 2.08f, 1.2f}, [=](v3 p) { return crown(p, m); }, 1);
    a.part("crystal", "crystal", {-0.48f, -0.1f, -0.48f}, {0.48f, 1.65f, 0.48f}, [=](v3 p) { return crystalShape(p, m); }, 1).voxel = 0.007f;
    a.part("shards", "orbit", {-1.0f, -0.45f, -1.0f}, {1.0f, 0.5f, 1.0f}, [=](v3 p) { return shards(p, m); }, 1).voxel = 0.007f;
    for (const char* bn : {"banner_f", "banner_b"}) {
        std::string b = bn;
        a.part(b, b, {-0.34f, -1.35f, -0.07f}, {0.34f, 0.05f, 0.07f}, [=](v3 p) { return banner(p, m); }, 1).team = true;
        a.part(b + "_trim", b, {-0.4f, -1.35f, -0.08f}, {0.4f, 0.05f, 0.08f}, [=](v3 p) { return bannerTrim(p, m); }, 1);
    }
    for (int i = 0; i < 6; i++) {
        v3 sz = DEBRIS[i].size;
        Part& pt = a.part("debris" + std::to_string(i), "deb" + std::to_string(i), -sz - v3(0.05f), sz + v3(0.05f), [=](v3 p) {
            return D{nature::facetedRock(p, sz, 100 + i, 12, 0.12f), m.stone};
        }, 1);
        pt.tag = "loose";
    }

    auto calm = [&](float t) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("crystal", 0, 0.075f * std::sin(2 * PI * t), 0);
        s.r("crystal", 0, 60 * t, 0);
        s.r("orbit", 0, -90 * t, 0);
        s.t("orbit", 0, 0.05f * std::sin(2 * PI * t + 1), 0);
        p.glow = 1 + 0.35f * std::sin(2 * PI * t);
        return p;
    };
    {
        Clip& c = a.clip("idle", 24, 12, true);
        for (int i = 0; i < 8; i++) c.keys.push_back({i / 8.f, calm(i / 8.f)});
    }
    {
        Clip& c = a.clip("attack", 12, 15, false, 6);
        Pose p0 = calm(0), draw = calm(0), flare = calm(0), back = calm(0);
        Sym{a, draw}.t("crystal", 0, -0.2f, 0).r("crystal", 0, 20, 0).r("orbit", 0, -45, 0);
        draw.glow = 1.8f;
        Sym{a, flare}.t("crystal", 0, 0.3f, 0).r("crystal", 0, 60, 0).r("orbit", 0, -180, 0).t("orbit", 0, 0.14f, 0);
        flare.glow = 3.4f;
        Sym{a, back}.r("crystal", 0, 60, 0).r("orbit", 0, -360, 0);
        c.keys = {{0, p0}, {4.f / 11, draw, 0.6f}, {6.f / 11, flare, 0}, {8.f / 11, flare, 0.4f}, {1, back, 1}};
    }
    {
        Clip& c = a.clip("destroyed", 18, 12, false);
        Pose p0 = calm(0), crack = calm(0), fall = a.pose(), rubble = a.pose();
        Sym{a, crack}.r("shaft_mid", 0, 0, -4).r("shaft_hi", 0, 0, -3).t("crystal", 0, -0.15f, 0).r("crystal", 10, 30, -8);
        crack.glow = 2.5f;
        Sym{a, fall}.t("shaft_mid", 0.5f, -0.3f, 0.15f).r("shaft_mid", 4, 0, -45).t("shaft_hi", 0, 0.15f, 0).r("shaft_hi", 12, 0, -6).t("crystal", -0.7f, -3.0f, 0.5f).r("crystal", 0, 40, 50).t("orbit", 0, -2.5f, 0).r("orbit", 0, -200, 0);
        Sym{a, rubble}.t("shaft_mid", 1.15f, 1.32f - SEAM1, 0.3f).r("shaft_mid", 6, 0, -86).t("shaft_hi", 0, 0.35f, 0).r("shaft_hi", 24, 0, -2).r("crown", 0, 0, 6).t("crystal", -1.35f, 0.3f - (SHAFT_TOP + 0.85f), 1.05f).r("crystal", 0, 30, 76).t("orbit", 0, 1.15f - (SHAFT_TOP + 1.25f), 0);
        for (int i = 0; i < 6; i++) {
            std::string b = "deb" + std::to_string(i);
            v3 land = DEBRIS[i].land - DEBRIS[i].rest;
            land.y += 0.3f;
            Sym{a, fall}.t(b, land.x * 0.55f, land.y * 0.3f + 0.6f, land.z * 0.55f).r(b, DEBRIS[i].spin.x * 0.5f, DEBRIS[i].spin.y * 0.5f, DEBRIS[i].spin.z * 0.5f);
            Sym{a, rubble}.t(b, land.x, land.y, land.z).r(b, DEBRIS[i].spin.x, DEBRIS[i].spin.y, DEBRIS[i].spin.z);
        }
        fall.glow = 0.9f;
        rubble.glow = 0.08f;
        c.keys = {{0, p0}, {3.f / 17, crack, 0.5f}, {5.f / 17, crack, 1}, {9.f / 17, fall, 0, 1.6f}, {12.f / 17, rubble, 0, 1.4f}, {1, rubble, 1}};
    }
}
}  // namespace
FORGE_ASSET("tower_dusk", build);
