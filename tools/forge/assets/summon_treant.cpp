// Thorne's Grove Sentinel: an ancient walking trunk with root legs and a flowering crown.
#include "kit_nature.h"
using namespace kit;

namespace {
constexpr float GY = 0.16f;
struct Mats {
    int bark, light, dark, leaf, leaf2, gold, blossom, glow, team;
};

D grain(D r, v3 p, const Mats& m) {
    float a = std::atan2(p.z, p.x);
    float ridge = std::fabs(std::sin(a * 7 + p.y * 2.2f + std::sin(p.y * 5) * 0.25f)) - 0.11f;
    return Paint(r, ridge, m.dark);
}

D flower(v3 p, v3 at, const Mats& m) {
    v3 q = p - at;
    D r = NONE;
    for (int i = 0; i < 5; i++) {
        float a = i * 2 * PI / 5;
        v3 c{std::cos(a) * 0.042f, std::sin(a) * 0.042f, 0};
        r = U(r, ellipsoid(rot(q - c, {0, 0, a / DEG}), {0.047f, 0.025f, 0.016f}), m.blossom);
    }
    return U(r, ellipsoid(q - v3(0, 0, 0.012f), {0.025f, 0.025f, 0.018f}), m.gold);
}

D hips(v3 p, const Mats& m) {
    float d = ellipsoid(p, {0.32f, 0.22f, 0.25f});
    for (int side : {-1, 1})
        d = smin(d, rcone(p, {side * 0.12f, 0.02f, 0}, {side * 0.27f, -0.23f, 0.04f}, 0.15f, 0.1f), 0.05f);
    return grain({d, m.bark}, p, m);
}

D belly(v3 p, const Mats& m) {
    v3 q = p;
    q.x /= 1.12f;
    float d = ccone(q, 0.24f, 0.27f, 0.33f);
    d = smin(d, ellipsoid(p - v3(0, 0.02f, 0.03f), {0.34f, 0.26f, 0.27f}), 0.06f);
    return grain({d, m.bark}, p, m);
}

D chest(v3 p, const Mats& m) {
    v3 q = p;
    q.x /= 1.15f;
    float d = ccone(q - v3(0, 0.015f, 0), 0.245f, 0.29f, 0.34f);
    d = smin(d, ellipsoid(p - v3(0, 0.12f, -0.04f), {0.46f, 0.28f, 0.28f}), 0.07f);
    D r = grain({d, m.bark}, p, m);
    for (int side : {-1, 1}) {
        r = SU(r, rcone(p, {side * 0.25f, -0.18f, 0.15f}, {side * 0.34f, 0.24f, 0.08f}, 0.05f, 0.022f), m.light, 0.025f);
    }
    r = U(r, ellipsoid(p - v3(-0.17f, 0.02f, 0.265f), {0.1f, 0.13f, 0.045f}), m.light);
    r = U(r, nature::ringZ(p, {-0.17f, 0.02f, 0.307f}, 0.056f, 0.009f), m.dark);
    r = U(r, ellipsoid(p - v3(-0.17f, 0.02f, 0.31f), {0.025f, 0.034f, 0.012f}), m.dark);
    for (int i = -1; i <= 1; i++) {
        float x = i * 0.105f + 0.035f;
        r = U(r, rcone(p, {x, -0.15f, 0.245f}, {x + 0.025f, 0.19f, 0.265f}, 0.016f, 0.008f), m.light);
    }
    return r;
}

D head(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.1f, 0.015f), {0.25f, 0.28f, 0.21f});
    d = smin(d, ellipsoid(p - v3(0, -0.055f, 0.09f), {0.21f, 0.12f, 0.18f}), 0.04f);
    D r = grain({d, m.bark}, p, m);
    v3 q = mirrorX(p);
    r = Carve(r, ellipsoid(q - v3(0.09f, 0.105f, 0.205f), {0.06f, 0.04f, 0.055f}), m.dark);
    r = U(r, ellipsoid(q - v3(0.09f, 0.105f, 0.23f), {0.038f, 0.024f, 0.024f}), m.glow);
    r = U(r, rbox(rot(q - v3(0.09f, 0.165f, 0.195f), {0, 0, -12}), {0.105f, 0.035f, 0.05f}, 0.012f), m.light);
    r = U(r, rcone(p, {0, 0.12f, 0.19f}, {0, -0.015f, 0.255f}, 0.048f, 0.025f), m.light);
    r = Carve(r, rbox(p - v3(0, -0.07f, 0.245f), {0.09f, 0.014f, 0.035f}, 0.005f), m.dark);
    return r;
}

D crown(v3 p, const Mats& m) {
    D r = NONE;
    const v3 tips[] = {{-0.38f, 0.2f, -0.04f}, {0.36f, 0.25f, -0.08f}, {0.02f, 0.38f, -0.12f},
                       {-0.18f, 0.16f, 0.22f}, {0.22f, 0.15f, 0.2f}};
    for (v3 tip : tips)
        r = SU(r, rcone(p, {0, -0.1f, -0.03f}, tip, 0.075f, 0.018f), m.bark, 0.035f);
    r = U(r, rcone(p, {-0.22f, 0.08f, -0.05f}, {-0.43f, 0.47f, -0.09f}, 0.04f, 0.007f), m.light);
    r = U(r, rcone(p, {-0.34f, 0.31f, -0.08f}, {-0.53f, 0.38f, 0.01f}, 0.022f, 0.005f), m.light);
    r = U(r, rcone(p, {0.18f, 0.11f, -0.08f}, {0.42f, 0.4f, -0.13f}, 0.032f, 0.006f), m.bark);
    for (int i = 0; i < 24; i++) {
        float a = i * 2.39996f;
        int band = i % 3;
        float rad = 0.15f + band * 0.1f;
        v3 at{rad * std::cos(a), 0.02f + band * 0.105f, rad * 0.8f * std::sin(a) - 0.04f};
        int mat = i % 7 == 0 ? m.gold : (i % 2 ? m.leaf : m.leaf2);
        r = U(r, nature::veinedLeaf(p, at, {30.f + band * 22.f, -a / DEG, 0}, 0.29f, 0.09f, mat, m.light, 0.014f));
    }
    r = U(r, flower(p, {-0.24f, 0.27f, 0.39f}, m));
    r = U(r, flower(p, {0.19f, 0.3f, 0.38f}, m));
    r = U(r, flower(p, {0.02f, 0.43f, 0.2f}, m));
    return r;
}

D shoulder(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.035f, 0), {0.25f, 0.17f, 0.23f});
    d = smin(d, rcone(p, {-0.1f, 0.02f, 0}, {0.18f, 0.13f, -0.03f}, 0.13f, 0.07f), 0.04f);
    return grain({d, m.bark}, p, m);
}

float moss(v3 p) {
    float d = ellipsoid(p - v3(-0.02f, 0.12f, -0.01f), {0.18f, 0.035f, 0.17f});
    for (int i = 0; i < 5; i++) {
        float z = -0.14f + i * 0.07f;
        d = std::min(d, nature::leafAt(p, {-0.04f, 0.13f, z}, {35, 0, -58}, 0.22f, 0.065f, 0.012f));
    }
    return d;
}

D upperArm(v3 p, const Mats& m) {
    float d = rcone(p, {0, -0.025f, 0}, {0.055f, -0.2f, 0.015f}, 0.14f, 0.12f);
    d = smin(d, rcone(p, {0.055f, -0.2f, 0.015f}, {-0.025f, -0.375f, 0.055f}, 0.12f, 0.105f), 0.035f);
    d = smin(d, ellipsoid(p - v3(0.07f, -0.19f, 0.025f), {0.13f, 0.14f, 0.12f}), 0.035f);
    d = std::min(d, rcone(p, {-0.06f, -0.1f, -0.02f}, {-0.2f, -0.04f, -0.08f}, 0.055f, 0.009f));
    D r = grain({d, m.bark}, p, m);
    r = U(r, rcone(p, {0.02f, -0.07f, 0.125f}, {0.03f, -0.32f, 0.14f}, 0.018f, 0.01f), m.light);
    return r;
}

D forearm(v3 p, const Mats& m) {
    float d = rcone(p, {0, -0.02f, 0}, {0.055f, -0.2f, 0.015f}, 0.12f, 0.15f);
    d = smin(d, rcone(p, {0.055f, -0.2f, 0.015f}, {-0.025f, -0.355f, 0.06f}, 0.15f, 0.17f), 0.04f);
    d = smin(d, ellipsoid(p - v3(0, -0.28f, 0.04f), {0.19f, 0.17f, 0.17f}), 0.04f);
    d = std::min(d, rcone(p, {0.1f, -0.16f, -0.02f}, {0.25f, -0.1f, -0.07f}, 0.065f, 0.012f));
    d = std::min(d, rcone(p, {-0.1f, -0.28f, 0}, {-0.23f, -0.35f, -0.04f}, 0.05f, 0.008f));
    D r = grain({d, m.bark}, p, m);
    r = U(r, rcone(p, {-0.055f, -0.07f, 0.115f}, {-0.075f, -0.34f, 0.18f}, 0.02f, 0.012f), m.light);
    return r;
}

D fist(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.12f, 0.035f), {0.22f, 0.18f, 0.2f});
    for (int i = 0; i < 4; i++) {
        float x = -0.135f + i * 0.09f;
        d = smin(d, ellipsoid(p - v3(x, -0.25f, 0.105f), {0.07f, 0.085f, 0.085f}), 0.025f);
    }
    d = smin(d, ellipsoid(p - v3(-0.19f, -0.11f, 0.12f), {0.085f, 0.12f, 0.09f}), 0.025f);
    D r = grain({d, m.bark}, p, m);
    for (int i = 0; i < 4; i++) {
        float x = -0.135f + i * 0.09f;
        r = U(r, ellipsoid(p - v3(x, -0.25f, 0.183f), {0.046f, 0.052f, 0.018f}), m.light);
    }
    r = U(r, nature::ringZ(p, {0.025f, -0.105f, 0.229f}, 0.064f, 0.01f), m.light);
    r = U(r, ellipsoid(p - v3(0.025f, -0.105f, 0.233f), {0.027f, 0.034f, 0.012f}), m.dark);
    return r;
}

D thigh(v3 p, const Mats& m) {
    float d = rcone(p, {0, -0.015f, 0}, {0.035f, -0.27f, 0.025f}, 0.145f, 0.105f);
    d = smin(d, ellipsoid(p - v3(0, -0.22f, 0.055f), {0.15f, 0.13f, 0.14f}), 0.035f);
    return grain({d, m.bark}, p, m);
}

D shin(v3 p, const Mats& m) {
    float d = rcone(p, {0, -0.01f, 0}, {0.025f, -0.265f, -0.015f}, 0.12f, 0.13f);
    d = std::min(d, rcone(p, {0.06f, -0.12f, 0}, {0.16f, -0.29f, -0.06f}, 0.055f, 0.018f));
    return grain({d, m.bark}, p, m);
}

D footPart(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.075f, 0.045f), {0.17f, 0.085f, 0.19f});
    for (int i = -1; i <= 1; i++) {
        v3 tip{i * 0.14f, -0.125f, 0.3f - (i == 0 ? 0.f : 0.035f)};
        d = smin(d, rcone(p, {i * 0.07f, -0.07f, 0.08f}, tip, 0.075f, 0.022f), 0.025f);
    }
    d = std::min(d, rcone(p, {0, -0.07f, -0.06f}, {0, -0.13f, -0.22f}, 0.08f, 0.018f));
    d = std::max(d, -p.y - GY);
    return {d, m.bark};
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 42;
    a.anchor = {96, 128};
    a.worldHeight = 84;
    a.lineDepth = 0.08f;
    a.modelHeight = 2.2f;
    a.triBudget = 4300;
    a.meshVoxel = 0.0055f;
    a.texSize = 1024;
    a.aoRadius = 0.14f;

    Mats m;
    Material bm = nature::bark(rgb(0x72563a), rgb(0x413126));
    bm.top = rgb(0x637b3c);
    bm.topAmt = 0.25f;
    m.bark = a.mat(bm);
    m.light = a.mat(nature::bark(rgb(0x937349), rgb(0x51402e)));
    m.dark = a.mat(nature::bark(rgb(0x3c2e22), rgb(0x241d17)));
    m.leaf = a.mat(nature::foliage(rgb(0x527744), rgb(0x2e4d30), rgb(0x9cab62)));
    m.leaf2 = a.mat(nature::foliage(rgb(0x758b4b), rgb(0x455c33), rgb(0xbcc279)));
    m.gold = a.mat(nature::foliage(rgb(0xa38136), rgb(0x655125), rgb(0xd1ae58)));
    m.blossom = a.mat(nature::foliage(rgb(0xd9b56c), rgb(0x9a6d38), rgb(0xf2d99b)));
    m.glow = a.mat(glow(rgb(0xa9d66f), 2.1f, 0.75f, true));
    Material tm = nature::foliage(rgb(0xd8d8d8), rgb(0x969696), rgb(0xeeeeee));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.82f;
    b.spine = 0.18f;
    b.chest = 0.28f;
    b.neck = 0.26f;
    b.head = 0.08f;
    b.clavX = 0.12f;
    b.clavY = 0.22f;
    b.shoulder = 0.3f;
    b.upper = 0.43f;
    b.fore = 0.42f;
    b.hipX = 0.2f;
    b.hipY = -0.04f;
    b.thigh = 0.31f;
    b.shin = 0.31f;
    b.armOut = 12;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.3f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.3f, 0, 0});
    a.bone("crown", "head", {0, 0.24f, -0.06f});
    const v3 debRest[] = {{-0.18f, 0.1f, 0.02f}, {0.16f, 0.14f, 0}, {0, -0.08f, 0.12f},
                          {-0.1f, 0.25f, -0.08f}, {0.22f, -0.05f, -0.04f}, {0, 0.05f, -0.14f}};
    const v3 debSize[] = {{0.07f, 0.11f, 0.055f}, {0.09f, 0.065f, 0.06f}, {0.075f, 0.09f, 0.05f},
                          {0.06f, 0.1f, 0.055f}, {0.08f, 0.075f, 0.06f}, {0.1f, 0.055f, 0.075f}};
    for (int i = 0; i < 6; i++) a.bone("deb" + std::to_string(i), "chest", debRest[i]);

    a.part("hips", "pelvis", {-0.45f, -0.38f, -0.32f}, {0.45f, 0.28f, 0.32f}, [=](v3 p) { return hips(p, m); }, 0, 0.05f);
    a.part("belly", "spine", {-0.43f, -0.28f, -0.34f}, {0.43f, 0.34f, 0.34f}, [=](v3 p) { return belly(p, m); }, 0, 0.05f);
    a.part("chest", "chest", {-0.56f, -0.3f, -0.38f}, {0.56f, 0.46f, 0.36f}, [=](v3 p) { return chest(p, m); }, 0, 0.05f);
    a.part("head", "head", {-0.32f, -0.2f, -0.25f}, {0.32f, 0.42f, 0.34f}, [=](v3 p) { return head(p, m); }, 1);
    a.part("crown", "crown", {-0.65f, -0.2f, -0.52f}, {0.65f, 0.57f, 0.52f}, [=](v3 p) { return crown(p, m); }, 1).voxel = 0.0045f;
    for (int side : {-1, 1}) {
        std::string x = side > 0 ? "_r" : "_l";
        auto mir = [=](v3 p) { return v3(p.x * side, p.y, p.z); };
        a.part("shoulder" + x, "pad" + x, {-0.3f, -0.18f, -0.28f}, {0.3f, 0.25f, 0.28f}, [=](v3 p) { return shoulder(mir(p), m); }, 1);
        a.part("moss" + x, "pad" + x, {-0.31f, 0.06f, -0.29f}, {0.31f, 0.38f, 0.29f}, [=](v3 p) { return D{moss(mir(p)), m.team}; }, 1).team = true;
        a.part("arm" + x, "arm" + x, {-0.27f, -0.51f, -0.23f}, {0.27f, 0.16f, 0.24f}, [=](v3 p) { return upperArm(mir(p), m); }, 1);
        a.part("fore" + x, "fore" + x, {-0.31f, -0.56f, -0.25f}, {0.32f, 0.15f, 0.29f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("fist" + x, "hand" + x, {-0.32f, -0.37f, -0.24f}, {0.3f, 0.09f, 0.32f}, [=](v3 p) { return fist(mir(p), m); }, 1);
        a.part("thigh" + x, "thigh" + x, {-0.22f, -0.41f, -0.2f}, {0.22f, 0.15f, 0.23f}, [=](v3 p) { return thigh(mir(p), m); }, 1);
        a.part("shin" + x, "shin" + x, {-0.23f, -0.42f, -0.22f}, {0.23f, 0.15f, 0.2f}, [=](v3 p) { return shin(mir(p), m); }, 1);
        a.part("foot" + x, "foot" + x, {-0.25f, -0.18f, -0.27f}, {0.25f, 0.05f, 0.36f}, [=](v3 p) { return footPart(mir(p), m); }, 1);
    }
    for (int i = 0; i < 6; i++) {
        std::string b = "deb" + std::to_string(i);
        v3 size = debSize[i];
        float bound = length(size) + 0.03f;
        Part& pt = a.part(b, b, -v3(bound), v3(bound), [=](v3 p) {
            float d = rbox(rot(p, {i * 13.f, i * 29.f, i * 17.f}), size, 0.012f);
            return D{d, i == 5 ? m.leaf2 : m.bark};
        }, 1);
        pt.tag = "loose";
    }

    int armR = a.boneIndex("arm_r"), armL = a.boneIndex("arm_l");
    int padR = a.boneIndex("pad_r"), padL = a.boneIndex("pad_l");
    a.rig = [=](Pose& p) {
        for (auto [arm, pad] : {std::pair<int, int>{armR, padR}, {armL, padL}}) {
            v3 r = p.rot[arm];
            p.rot[pad] = {clampf(r.x * 0.3f, -45, 20), r.y * 0.2f, clampf(r.z * 0.35f, -20, 30)};
        }
    };

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -crouch, 0);
        s.r("pelvis", 4, 0, 0);
        s.r("spine", 8 + breath, 0, 0);
        s.r("chest", 12 - breath * 2, 0, 0);
        s.r("neck", -14 + breath, 0, 0);
        s.r("head", -4, 0, 0);
        s.r("crown", breath * 2, 0, -breath * 2);
        foot(a, p, 1, {0.24f, GY, -0.09f}, 12, 0, 10);
        foot(a, p, -1, {-0.24f, GY, 0.09f}, -10, 0, 10);
        s.both("arm", -10 - breath * 2, 0, 6);
        s.both("fore", -22 - breath * 2);
        s.both("hand", 12);
        p.glow = 1 + breath * 0.35f;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.hide = {"loose"};
        c.keys = {{0, stance(0, 0)}, {0.5f, stance(0.018f, 1)}};
    }
    {
        Clip& c = a.clip("run", 12, 14, true);
        c.hide = {"loose"};
        c.travel = {0, 0, 3.5f};
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            float sw = std::cos(2 * PI * t);
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0, -0.045f + 0.05f * std::cos(4 * PI * (t - 0.3f)), 0);
            s.r("pelvis", 6, -6 * sw, 4 * std::sin(2 * PI * t));
            s.r("spine", 14, 3 * sw, 0);
            s.r("chest", 16, 8 * sw, -4 * std::sin(2 * PI * t));
            s.r("neck", -22, -4 * sw, 0);
            s.r("head", -6, 0, 0);
            s.r("crown", -8, 0, 5 * std::sin(2 * PI * t));
            auto leg = [&](int side, float q) {
                v3 ank;
                float pitch;
                if (q < 0.5f) {
                    float u = q * 2;
                    ank = {side * 0.24f, GY + 0.035f * u * u * u, mixf(0.3f, -0.3f, u)};
                    pitch = mixf(-12, 25, u * u);
                } else {
                    float u = (q - 0.5f) * 2;
                    ank = {side * 0.24f, GY + 0.04f + 0.2f * std::sin(u * PI), mixf(-0.3f, 0.3f, smoothstep(0, 1, u))};
                    pitch = mixf(30, -12, smoothstep(0.1f, 1, u));
                }
                ank.y += 0.0022f * std::max(0.f, pitch) + 0.001f * std::max(0.f, -pitch);
                foot(a, p, side, ank, side * 10, pitch, 10);
            };
            leg(1, t);
            leg(-1, std::fmod(t + 0.5f, 1.f));
            for (int side : {1, -1}) {
                float as = -side * sw;
                s.rs("arm", side, -18 + 30 * as, 0, 9);
                s.rs("fore", side, -32 + 12 * as);
                s.rs("hand", side, 12);
            }
            c.keys.push_back({t, p});
        }
    }
    {
        Clip& c = a.clip("attack", 16, 16, false, 8);
        c.hide = {"loose"};
        Pose p0 = stance(0, 0), wind = stance(-0.025f, 0), slam = stance(0.24f, 0), settle;
        Sym{a, wind}.t("root", 0, 0.025f, -0.08f).r("pelvis", -4).r("spine", -8).r("chest", -18).r("neck", -10).r("head", -14).both("arm", -158, 0, -14).both("fore", -48).both("hand", 24);
        wind.glow = 1.7f;
        Sym{a, slam}.t("root", 0, -0.13f, 0.16f).r("pelvis", 14).r("spine", 27).r("chest", 31).r("neck", -48).r("head", -14).both("arm", -48, 0, -12).both("fore", -12).both("hand", 30);
        foot(a, slam, 1, {0.27f, GY, -0.12f}, 14, 0, 12);
        foot(a, slam, -1, {-0.27f, GY, 0.14f}, -12, 0, 12);
        slam.glow = 2.2f;
        settle = slam;
        Sym{a, settle}.t("root", 0, -0.11f, 0.14f).r("chest", 27);
        c.keys = {{0, p0}, {4.f / 15, wind, 0.5f}, {6.5f / 15, wind, 1, 2.6f}, {8.f / 15, slam, 0, 0.9f}, {11.f / 15, settle, 0.6f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("cast", 14, 14, false, 7);
        c.hide = {"loose"};
        Pose p0 = stance(0, 0), rise = stance(-0.03f, 0), stomp = stance(0.2f, 0);
        Sym{a, rise}.r("spine", -8).r("chest", -14).r("head", -18).both("arm", -78, 0, 48).both("fore", -48);
        rise.glow = 2.2f;
        Sym{a, stomp}.t("root", 0, -0.2f, 0.08f).r("pelvis", 12).r("spine", 24).r("chest", 26).r("neck", -42).both("arm", -38, 0, 30).both("fore", -15).both("hand", 22);
        foot(a, stomp, 1, {0.29f, GY, 0.14f}, 14, 0, 12);
        foot(a, stomp, -1, {-0.27f, GY, -0.08f}, -10, 0, 12);
        stomp.glow = 3;
        c.keys = {{0, p0}, {3.5f / 13, rise, 0.6f}, {5.5f / 13, rise, 1, 2.2f}, {7.f / 13, stomp, 0}, {10.f / 13, stomp, 0.7f}, {1, p0, 0.8f}};
    }
    {
        Clip& c = a.clip("death", 16, 12, false);
        Pose p0 = stance(0, 0), hit = stance(0, 0), buckle = stance(0.25f, 0), down = a.pose(), settle;
        Sym{a, hit}.r("spine", -8, 8, 0).r("chest", -12, 12, 6).r("head", -22, 0, 10).both("arm", -45, 0, 35);
        hit.glow = 1.4f;
        Sym{a, buckle}.r("spine", 14, 5, 0).r("chest", 20, 8, 4).r("head", -8, 0, 8).both("arm", -35, 0, 28).both("fore", -30);
        buckle.glow = 0.7f;
        Sym{a, down}.t("root", 0.12f, -0.35f, -0.1f).r("pelvis", 86, 0, 8).r("spine", 4).r("chest", 8).r("head", 20, 30, 0).both("arm", -150, 0, 28).both("fore", -24).both("hand", 20);
        foot(a, down, 1, {0.28f, GY, -0.22f}, 12, 0, 10);
        foot(a, down, -1, {-0.28f, GY, -0.18f}, -10, 0, 10);
        auto place = [&](Pose& p, const std::string& b, v3 world) {
            int bi = a.boneIndex(b);
            Bone& bn = a.bones[bi];
            p.pos[bi] = fk(a, p, bn.parent).inverse()(world) - bn.offset;
        };
        auto liftHand = [&](Pose& p, const std::string& b) {
            int bi = a.boneIndex(b);
            p.pos[bi] = {};
            place(p, b, jointPos(a, p, b) + v3(0, 0.16f, 0));
        };
        liftHand(down, "hand_l");
        liftHand(down, "hand_r");
        orient(a, down, "crown", rotY(25) * rotX(-8));
        place(down, "crown", {0.02f, 0.3f, 1.3f});
        const v3 land[] = {{-0.42f, 0.19f, 0.62f}, {0.38f, 0.18f, 0.85f}, {-0.16f, 0.19f, 1.05f},
                           {0.35f, 0.2f, 1.35f}, {-0.38f, 0.19f, 1.45f}, {0.08f, 0.17f, 0.45f}};
        for (int i = 0; i < 6; i++) {
            std::string b = "deb" + std::to_string(i);
            place(down, b, land[i] + v3(0, (i % 2) * 0.09f, -0.06f));
            Sym{a, down}.r(b, 20 + i * 17, i * 31, 12 - i * 7);
        }
        down.glow = 0.15f;
        settle = down;
        Sym{a, settle}.t("root", 0.12f, -0.38f, -0.1f).r("pelvis", 89, 0, 8);
        foot(a, settle, 1, {0.28f, GY, -0.22f}, 12, 0, 10);
        foot(a, settle, -1, {-0.28f, GY, -0.18f}, -10, 0, 10);
        liftHand(settle, "hand_l");
        liftHand(settle, "hand_r");
        orient(a, settle, "crown", rotY(32) * rotX(-8));
        place(settle, "crown", {0.12f, 0.25f, 1.38f});
        for (int i = 0; i < 6; i++) {
            std::string b = "deb" + std::to_string(i);
            place(settle, b, land[i]);
            Sym{a, settle}.r(b, 35 + i * 19, i * 37, 8 - i * 9);
        }
        settle.glow = 0;
        c.keys = {{0, p0}, {2.f / 15, hit, 0.4f}, {5.f / 15, buckle, 0.5f, 1.3f}, {9.f / 15, down, 0, 1.8f}, {11.f / 15, settle, 0.5f}, {1, settle, 1}};
    }
}
}
FORGE_ASSET("summon_treant", build);
