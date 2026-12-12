// tower_dawn - Dawn guard tower. White stone spire on a stepped octagonal plinth, gold bands, a
// crown of four gold-tipped prongs cradling a floating teal crystal with three orbiting shards.
// Team accent: the two long banners hanging from the upper gold band.
//
// The shaft is cut into three pieces along matching jagged seams (invisible while standing) so the
// `destroyed` clip can topple it; six loose blocks wait inside the shaft and spill out as rubble.
#include "kit.h"
using namespace kit;

namespace {
struct Mats {
    int white, gold, crystal, slit, team, dark;
};

const float BASE_TOP = 1.1f, SHAFT_TOP = 4.6f;
const float SEAM1 = 1.9f, SEAM2 = 3.6f;  // where the shaft breaks

inline float oct(v2 q) {  // regular octagon, apothem 1 scale handled by caller
    q = v2(std::fabs(q.x), std::fabs(q.y));
    return std::max(std::max(q.x, q.y), (q.x + q.y) * 0.70710678f);
}
float shaftR(float y) { return mixf(0.95f, 0.7f, sat((y - BASE_TOP) / (SHAFT_TOP - BASE_TOP))); }
float seam(v3 p, float y0, uint32_t seed) {
    float a = std::atan2(p.z, p.x);
    float s = y0 + 0.16f * std::sin(a * 3.f + seed) + 0.1f * gnoise(v3(p.x * 3.f, 0.f, p.z * 3.f), seed) +
              0.05f * gnoise(v3(p.x * 9.f, 1.f, p.z * 9.f), seed + 1u);
    return (p.y - s) / 1.35f;  // >0 above the seam
}
// Whole shaft in model space (masonry courses, staggered joints, gold bands, arrow slits).
D shaft(v3 p, const Mats& m) {
    float R = shaftR(p.y);
    float d = std::max(oct(v2(p.x, p.z)) - R, std::max(BASE_TOP - 0.05f - p.y, p.y - SHAFT_TOP)) / 1.02f;
    D r{d, m.white};
    // masonry: course grooves and staggered vertical joints, 1.5 cm deep
    const float CH = 0.34f;
    float cy = (p.y - BASE_TOP) / CH;
    int course = (int)std::floor(cy);
    float hg = std::fabs(cy - std::floor(cy + 0.5f)) * CH;
    float a = std::atan2(p.z, p.x) / (2 * PI) * 16.f + (course & 1) * 0.5f;
    float vg = std::fabs(a - std::floor(a + 0.5f)) * (2 * PI / 16.f) * R;
    float groove = std::min(hg, vg) - 0.012f;
    r = Carve(r, std::max(groove, -(d + 0.016f)), m.white);
    // gold bands
    for (float by : {2.55f, 3.95f}) {
        float band = std::max(oct(v2(p.x, p.z)) - (shaftR(by) + 0.05f), std::fabs(p.y - by) - 0.07f);
        band = smax(band, -(oct(v2(p.x, p.z)) - shaftR(by) + 0.1f), 0.01f);
        r = U(r, band, m.gold);
    }
    // arrow slits on four faces, between the bands
    float fa = std::atan2(p.z, p.x);
    float k = std::floor(fa / (PI / 2.f) + 0.5f) * (PI / 2.f);
    v2 u{std::cos(k) * p.x + std::sin(k) * p.z, -std::sin(k) * p.x + std::cos(k) * p.z};  // u.x radial, u.y tangential
    float slit = std::max(std::fabs(u.y) - 0.035f, std::fabs(p.y - 3.25f) - 0.22f);
    slit = std::max(slit, -(u.x - shaftR(p.y) + 0.12f));
    r = Carve(r, slit, m.slit);
    return r;
}
D base(v3 p, const Mats& m) {
    v2 q{p.x, p.z};
    float o = oct(q);
    float d = std::max(o - 1.62f, p.y - 0.24f);
    d = std::min(d, std::max(o - 1.42f, p.y - 0.5f));
    d = std::min(d, std::max(o - (1.2f - 0.08f * smoothstep(0.5f, 1.1f, p.y)), p.y - BASE_TOP));
    d = std::max(d, -p.y - 0.3f);
    D r{d, m.white};
    // step edges: a thin groove under each lip
    r = Carve(r, std::max(std::fabs(p.y - 0.24f) - 0.012f, -(d + 0.015f)), m.white);
    // gold trim round the plinth top
    r = U(r, std::max(o - 1.15f, std::fabs(p.y - (BASE_TOP - 0.06f)) - 0.06f), m.gold);
    // buttresses on the diagonals
    for (int i = 0; i < 4; i++) {
        float ang = PI / 4.f + i * PI / 2.f;
        v3 c{std::cos(ang), 0, std::sin(ang)};
        v3 l = p - c * 1.05f;
        float bt = rbox(rot(l, v3(0, -ang / DEG, 0)), {0.22f, 0.55f, 0.16f}, 0.03f);
        bt = std::max(bt, dot(l, normalize(c + v3(0, 1.4f, 0))) - 0.18f);  // sloped top
        r = U(r, bt, m.white);
    }
    r.d = std::max(r.d, -p.y - 0.3f);
    // sun discs on the four main faces of the plinth
    for (int i = 0; i < 4; i++) {
        float ang = i * PI / 2.f;
        v3 c{std::cos(ang), 0, std::sin(ang)};
        v3 l = p - c * 1.13f - v3(0, 0.78f, 0);
        float disc = std::max(length(l - c * dot(l, c)) - 0.15f, std::fabs(dot(l, c)) - 0.035f);
        r = U(r, disc, m.gold);
    }
    return r;
}
D crown(v3 p, const Mats& m) {  // crown space: y=0 at the shaft top
    v2 q{p.x, p.z};
    float o = oct(q);
    float ring = std::max(o - (0.74f + 0.3f * smoothstep(0.f, 0.32f, p.y)), std::max(-p.y - 0.02f, p.y - 0.36f));
    ring = std::max(ring, -(o - 0.55f + std::max(0.f, p.y - 0.3f) * 2.f));  // shallow dish on top
    D r{ring, m.white};
    r = U(r, std::max(std::max(o - 1.06f, -(o - 0.9f)), std::fabs(p.y - 0.31f) - 0.045f), m.gold);  // rim band
    // four prongs curving up and in around the crystal
    for (int i = 0; i < 4; i++) {
        float ang = PI / 4.f + i * PI / 2.f;
        v3 dir{std::cos(ang), 0, std::sin(ang)};
        auto P = [&](float rr, float yy) { return dir * rr + v3(0, yy, 0); };
        v3 a0 = P(0.82f, 0.3f), a1 = P(0.98f, 0.9f), a2 = P(0.86f, 1.5f), a3 = P(0.55f, 2.0f);
        float s0 = rcone(p, a0, a1, 0.13f, 0.1f);
        float s1 = rcone(p, a1, a2, 0.1f, 0.075f);
        float s2 = rcone(p, a2, a3, 0.075f, 0.02f);
        r = U(r, smin(s0, s1, 0.04f), m.white);
        r = U(r, s2, m.gold);
        r = U(r, length(p - a1) - 0.115f, m.gold);  // knuckle
    }
    return r;
}
D crystalShape(v3 p, const Mats& m) { return {crystal(p - v3(0, 0.38f, 0), 0.3f, 0.75f, 0.42f, 0.38f), m.crystal}; }
D shards(v3 p, const Mats& m) {
    float d = 1e9f;
    for (int i = 0; i < 3; i++) {
        float ang = i * 2.f * PI / 3.f;
        v3 c{0.78f * std::cos(ang), 0.12f * (i - 1), 0.78f * std::sin(ang)};
        v3 q = rot(p - c, v3(25, ang / DEG, 0));
        d = std::min(d, crystal(q + v3(0, 0.18f, 0), 0.07f, 0.2f, 0.1f, 0.08f));
    }
    return {d, m.crystal};
}
// banner (bone space: hangs along -Y from the rod, faces +Z)
D banner(v3 p, const Mats& m) {
    float tail = -1.25f + 0.22f * std::fabs(p.x) / 0.27f;  // swallowtail
    float d2 = std::max(std::fabs(p.x) - 0.27f, std::max(p.y + 0.02f, tail - p.y));
    float wave = 0.025f * std::sin(p.y * 4.f + p.x * 3.f);
    return {extrude(d2 + 0.008f, p.z - wave, 0.012f) - 0.008f, m.team};
}
D bannerTrim(v3 p, const Mats& m) {
    float tail = -1.25f + 0.22f * std::fabs(p.x) / 0.27f;
    float d2 = std::max(std::fabs(p.x) - 0.27f, std::max(p.y + 0.02f, tail - p.y));
    float wave = 0.025f * std::sin(p.y * 4.f + p.x * 3.f);
    float slab = extrude(d2 + 0.008f, p.z - wave, 0.015f) - 0.008f;
    float hem = std::max(slab, -(d2 + 0.045f));
    // sun emblem
    v2 e{p.x, p.y + 0.5f};
    float ang = std::atan2(e.y, e.x);
    float sun = (length(e) - (0.08f + 0.06f * std::pow(std::fabs(std::cos(4.f * ang)), 5.f))) * 0.6f;
    sun = std::max(sun, -(length(e) - 0.045f));
    float em = std::max(std::max(slab - 0.002f, sun), -(p.z - wave));
    D r{std::min(hem, em), m.gold};
    // rod
    r = U(r, capsule(p, {-0.34f, 0.0f, 0.0f}, {0.34f, 0.0f, 0.0f}, 0.03f), m.gold);
    return r;
}
D block(v3 p, v3 size, const Mats& m) {
    float d = rbox(p, size, 0.03f);
    d = std::max(d, dot(p, normalize(v3(0.6f, 1.f, 0.3f))) - size.y * 0.8f);  // a broken corner
    return {d, m.white};
}

struct Deb {
    v3 rest, size, land, spin;
};
const Deb DEBRIS[] = {{{0.2f, 2.3f, 0.15f}, {0.22f, 0.15f, 0.18f}, {-1.75f, 0.13f, -0.85f}, {20, 35, 8}},
                      {{-0.25f, 2.6f, 0.1f}, {0.25f, 0.16f, 0.2f}, {1.65f, 0.14f, 0.55f}, {-10, 70, 15}},
                      {{0.1f, 2.95f, -0.25f}, {0.2f, 0.14f, 0.17f}, {0.5f, 0.12f, 1.85f}, {12, -40, -20}},
                      {{-0.15f, 3.25f, 0.2f}, {0.18f, 0.13f, 0.15f}, {-0.75f, 0.11f, 1.7f}, {-25, 15, 10}},
                      {{0.25f, 2.0f, -0.1f}, {0.24f, 0.15f, 0.2f}, {1.2f, 0.13f, -1.5f}, {5, 80, -12}},
                      {{-0.2f, 3.0f, -0.2f}, {0.16f, 0.12f, 0.16f}, {-2.1f, 0.1f, 0.95f}, {30, -60, 25}}};

void build(Asset& a) {
    a.cell = 320;
    a.ppm = 28;
    a.anchor = {112, 236};  // left of centre: the destroyed tower topples to the right
    a.dirs = 1;
    a.worldHeight = 290;
    a.lineDepth = 0.25f;
    a.modelHeight = 7.0f;
    a.triBudget = 11000;
    a.meshVoxel = 0.012f;
    a.aoRadius = 0.35f;
    a.texSize = 1024;
    a.teamColor = rgb(0x21cdbe);  // Dawn teal by default

    Mats m;
    Material wh = stone(rgb(0xcdc4b2), rgb(0x9c907c));  // pale limestone; brighter reads as paper in the engine
    wh.vary = 0.3f;
    wh.edge = 0.5f;
    wh.grain = 0.06f;
    m.white = a.mat(wh);
    m.gold = a.mat(metal(rgb(0xe3b24b), 30, 0.9f, 0.55f));
    Material cr = glow(rgb(0x35f0dc), 2.2f, 1.f, true);
    cr.albedo = rgb(0x5ff5e4);
    m.crystal = a.mat(cr);
    m.slit = a.mat(flat(rgb(0x182230)));
    Material tm = cloth(rgb(0xe2e2e2), rgb(0xa0a0a0));
    tm.team = true;
    m.team = a.mat(tm);
    m.dark = a.mat(flat(rgb(0x202020)));

    a.bone("root", "", {0, 0, 0});
    a.bone("shaft_mid", "root", {0, SEAM1, 0});
    a.bone("shaft_hi", "shaft_mid", {0, SEAM2 - SEAM1, 0});
    a.bone("crown", "shaft_hi", {0, SHAFT_TOP - SEAM2, 0});
    a.bone("crystal", "root", {0, SHAFT_TOP + 0.9f, 0});
    a.bone("orbit", "root", {0, SHAFT_TOP + 1.3f, 0});
    a.bone("banner_f", "shaft_hi", {0, 3.95f - SEAM2 + 0.06f, 0.79f}, {-5, 0, 0});
    a.bone("banner_b", "shaft_hi", {0, 3.95f - SEAM2 + 0.06f, -0.79f}, {-5, 180, 0});
    for (int i = 0; i < 6; i++) a.bone("deb" + std::to_string(i), "root", DEBRIS[i].rest);

    a.part("base", "root", {-1.7f, -0.32f, -1.7f}, {1.7f, 1.2f, 1.7f}, [=](v3 p) { return base(p, m); }, 0);
    a.part("shaft_lo", "root", {-1.1f, 1.0f, -1.1f}, {1.1f, SEAM1 + 0.4f, 1.1f}, [=](v3 p) {
        D d = shaft(p, m);
        d.d = std::max(d.d, seam(p, SEAM1, 3u));
        return d;
    });
    a.part("shaft_mid", "shaft_mid", {-1.1f, -0.4f, -1.1f}, {1.1f, SEAM2 - SEAM1 + 0.4f, 1.1f}, [=](v3 p) {
        v3 q = p + v3(0, SEAM1, 0);
        D d = shaft(q, m);
        d.d = std::max(d.d, std::max(-seam(q, SEAM1, 3u), seam(q, SEAM2, 9u)));
        return d;
    });
    a.part("shaft_hi", "shaft_hi", {-1.0f, -0.4f, -1.0f}, {1.0f, SHAFT_TOP - SEAM2 + 0.05f, 1.0f}, [=](v3 p) {
        v3 q = p + v3(0, SEAM2, 0);
        D d = shaft(q, m);
        d.d = std::max(d.d, -seam(q, SEAM2, 9u));
        return d;
    });
    a.part("crown", "crown", {-1.15f, -0.05f, -1.15f}, {1.15f, 2.1f, 1.15f}, [=](v3 p) { return crown(p, m); }, 1);
    a.part("crystal", "crystal", {-0.4f, -0.05f, -0.4f}, {0.4f, 1.62f, 0.4f}, [=](v3 p) { return crystalShape(p, m); }, 1)
        .voxel = 0.01f;
    a.part("shards", "orbit", {-1.0f, -0.45f, -1.0f}, {1.0f, 0.45f, 1.0f}, [=](v3 p) { return shards(p, m); }, 1).voxel = 0.008f;
    for (const char* bn : {"banner_f", "banner_b"}) {
        std::string b = bn;
        a.part(b, b, {-0.32f, -1.3f, -0.06f}, {0.32f, 0.04f, 0.06f}, [=](v3 p) { return banner(p, m); }, 1).team = true;
        a.part(b + "_trim", b, {-0.4f, -1.3f, -0.07f}, {0.4f, 0.05f, 0.07f}, [=](v3 p) { return bannerTrim(p, m); }, 1);
    }
    for (int i = 0; i < 6; i++) {
        v3 sz = DEBRIS[i].size;
        Part& pt = a.part("debris" + std::to_string(i), "deb" + std::to_string(i), -sz - v3(0.04f), sz + v3(0.04f),
                          [=](v3 p) { return block(p, sz, m); }, 1);
        pt.tag = "loose";
    }

    // ================================================================== animation
    auto calm = [&](float t) {  // t in [0,1): crystal bob and slow spin, shards orbit
        Pose p = a.pose();
        Sym s{a, p};
        s.t("crystal", 0, 0.07f * std::sin(2 * PI * t), 0);
        s.r("crystal", 0, 60.f * t, 0);  // hexagonal: 60 degrees loops seamlessly
        s.r("orbit", 0, -120.f * t, 0);  // three shards: 120 degrees loops seamlessly
        s.t("orbit", 0, 0.05f * std::sin(2 * PI * t + 1.f), 0);
        p.glow = 1.f + 0.35f * std::sin(2 * PI * t);
        return p;
    };
    {
        Clip& c = a.clip("idle", 24, 12, true);
        for (int i = 0; i < 8; i++) c.keys.push_back({i / 8.f, calm(i / 8.f)});
    }
    // attack: the crystal draws down, then surges up and flares as the bolt leaves (release)
    {
        Clip& c = a.clip("attack", 12, 15, false, 6);
        Pose p0 = calm(0);
        Pose draw = calm(0);
        Sym{a, draw}.t("crystal", 0, -0.18f, 0).r("crystal", 0, 20, 0).r("orbit", 0, -60, 0).t("orbit", 0, -0.1f, 0);
        draw.glow = 1.6f;
        Pose flare = calm(0);
        Sym{a, flare}.t("crystal", 0, 0.28f, 0).r("crystal", 0, 60, 0).r("orbit", 0, -240, 0).t("orbit", 0, 0.12f, 0);
        flare.glow = 3.f;
        Pose back = calm(0);
        Sym{a, back}.r("crystal", 0, 60, 0).r("orbit", 0, -360, 0);
        c.keys = {{0.f, p0}, {4.f / 11, draw, 0.6f}, {6.f / 11, flare, 0.f}, {8.f / 11, flare, 0.4f}, {1.f, back, 1.f}};
    }
    // destroyed: the shaft cracks, the upper tower topples off to the side and breaks, the crystal
    // falls dark and the loose blocks spill out; ends as rubble around the stump
    {
        Clip& c = a.clip("destroyed", 18, 12, false);
        Pose p0 = calm(0);
        Pose crack = calm(0);
        {
            Sym s{a, crack};
            s.r("shaft_mid", 0, 0, 4).r("shaft_hi", 0, 0, 3).t("crystal", 0, -0.2f, 0).r("crystal", 10, 30, 8);
            crack.glow = 2.2f;
        }
        Pose fall = a.pose();
        {
            Sym s{a, fall};
            s.t("shaft_mid", -0.5f, -0.35f, 0.15f).r("shaft_mid", 4, 0, 45);
            s.t("shaft_hi", 0, 0.15f, 0).r("shaft_hi", 12, 0, 6);
            s.t("crystal", 0.7f, -3.f, 0.5f).r("crystal", 0, 40, -50);
            s.t("orbit", 0, -2.5f, 0).r("orbit", 0, -200, 0);
            for (int i = 0; i < 6; i++) {
                std::string b = "deb" + std::to_string(i);
                v3 land = DEBRIS[i].land - DEBRIS[i].rest;
                s.t(b, land.x * 0.55f, land.y * 0.3f + 0.6f, land.z * 0.55f).r(b, DEBRIS[i].spin.x * 0.5f, DEBRIS[i].spin.y * 0.5f,
                                                                               DEBRIS[i].spin.z * 0.5f);
            }
            fall.glow = 0.8f;
        }
        Pose rubble = a.pose();
        {
            Sym s{a, rubble};
            s.t("shaft_mid", -1.15f, 0.8f - SEAM1, 0.3f).r("shaft_mid", 6, 0, 86);
            s.t("shaft_hi", 0, 0.35f, 0).r("shaft_hi", 24, 0, 2);
            s.r("crown", 0, 0, -6);
            s.t("crystal", 1.35f, 0.28f - (SHAFT_TOP + 0.9f), 1.05f).r("crystal", 0, 30, -76);
            s.t("orbit", 0, 1.2f - (SHAFT_TOP + 1.3f), 0);  // shards sink into the stump
            for (int i = 0; i < 6; i++) {
                std::string b = "deb" + std::to_string(i);
                v3 land = DEBRIS[i].land - DEBRIS[i].rest;
                s.t(b, land.x, land.y, land.z).r(b, DEBRIS[i].spin.x, DEBRIS[i].spin.y, DEBRIS[i].spin.z);
            }
            rubble.glow = 0.1f;
        }
        c.keys = {{0.f, p0}, {3.f / 17, crack, 0.5f}, {5.f / 17, crack, 1.f}, {9.f / 17, fall, 0.f, 1.6f},
                  {12.f / 17, rubble, 0.f, 1.4f}, {1.f, rubble, 1.f}};
    }
}
}  // namespace
FORGE_ASSET("tower_dawn", build);
