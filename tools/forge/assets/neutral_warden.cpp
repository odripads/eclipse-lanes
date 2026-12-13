// neutral_warden - Stone Warden. A tall monolith-and-root golem with branch antlers,
// mossy shoulder slabs, an amber heart and root-wrapped fists. Original neutral guardian.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int stone, limb, root, moss, glow, dark, team;
};
constexpr float GY = 0.19f;

void placeBone(const Asset& a, Pose& p, const std::string& bone, const Xf& target) {
    int ib = a.boneIndex(bone);
    const Bone& B = a.bones[ib];
    Xf pw = B.parent >= 0 ? fk(a, p, B.parent) : Xf{};
    p.rot[ib] = toEuler(transpose(pw.r) * target.r) - B.rest;
    p.pos[ib] = transpose(pw.r) * (target.t - pw.t) - B.offset;
}

float rock(v3 p, v3 r, uint32_t seed, float jit = 0.15f, float k = 0.018f, int n = 15) {
    m3 R = rotY(hashf(hash32(seed)) * 360.f) * rotX(hashf(hash32(seed + 7u)) * 360.f);
    float d = 0;
    for (int i = 0; i < n; i++) {
        float y = 1.f - (i + 0.5f) * 2.f / n;
        float rr = sqrt(std::max(0.f, 1.f - y * y));
        float phi = i * 2.39996323f;
        v3 dir = R * v3(cos(phi) * rr, y, sin(phi) * rr);
        float sup = length(v3(r.x * dir.x, r.y * dir.y, r.z * dir.z));
        float pl = dot(p, dir) - sup * (1.f - jit * hashf(hash32(seed * 31u + i)));
        d = i ? smax(d, pl, k) : pl;
    }
    return smax(d, ellipsoid(p, r * 1.05f), k);
}
D stonePart(float d, v3 p, const Mats& m, bool mossy = false) {
    D r{d, m.stone};
    if (mossy && p.y > 0.08f && fbm(p * 7.f, 3, 81u) > -0.12f) r.m = m.moss;
    return r;
}
D torso(v3 p, const Mats& m) {
    float d = rock(p - v3(0, 0.22f, 0.015f), {0.48f, 0.43f, 0.34f}, 101);
    d = smin(d, rock(p - v3(0, 0.42f, -0.14f), {0.38f, 0.28f, 0.25f}, 102), 0.045f);
    D r{d, m.stone};
    v3 q = mirrorX(p);
    for (int i = 0; i < 4; i++) {
        float y = -0.02f + i * 0.14f;
        float root = rcone3(q, {0.035f, y + 0.04f, 0.30f}, {0.26f, y + 0.02f, 0.29f}, {0.43f, y + 0.10f, 0.08f},
                            0.027f, 0.035f, 0.022f, 0.012f);
        r = U(r, root, m.root);
    }
    v3 c = p - v3(0, 0.23f, 0.30f);
    Cell v = voronoi(v3(p.x * 7.f, p.y * 7.f, 0.2f), 91u);
    float crack = (v.f2 - v.f1) / 14.f - 0.005f - 0.008f * smoothstep(0.05f, 0.28f, length(v2(c.x, c.y)));
    float region = length(v2(c.x, c.y)) - 0.29f;
    r = Carve(r, std::max(std::max(crack, region), std::max(-(d + 0.03f), -(p.z - 0.10f))), m.glow);
    r = U(r, crystal(rot(c - v3(0, 0, 0.015f), v3(90, 0, 0)), 0.06f, 0.025f, 0.045f), m.glow);
    return r;
}
D belly(v3 p, const Mats& m) {
    float d = rock(p - v3(0, 0.12f, 0.04f), {0.34f, 0.27f, 0.28f}, 109);
    D r{d, m.limb};
    r = U(r, rcone3(p, {-0.26f, 0.16f, 0.20f}, {0, 0.08f, 0.31f}, {0.26f, 0.16f, 0.20f}, 0.026f, 0.04f, 0.026f), m.root);
    return r;
}
D head(v3 p, const Mats& m) {
    float skull = rock(p - v3(0, 0.12f, 0.035f), {0.19f, 0.18f, 0.18f}, 117, 0.12f);
    float jaw = rock(p - v3(0, 0.015f, 0.12f), {0.17f, 0.09f, 0.14f}, 118, 0.10f);
    float d = smin(skull, jaw, 0.025f);
    D r{d, m.stone};
    v3 q = mirrorX(p);
    r = Carve(r, ellipsoid(q - v3(0.071f, 0.13f, 0.195f), {0.037f, 0.024f, 0.045f}), m.glow);
    r = U(r, rcone3(q, {0.03f, 0.205f, 0.15f}, {0.12f, 0.23f, 0.14f}, {0.20f, 0.19f, 0.05f}, 0.035f, 0.045f, 0.025f), m.root);
    r = Carve(r, rbox(p - v3(0, 0.025f, 0.235f), {0.065f, 0.008f, 0.025f}, 0.003f), m.dark);
    for (int side : {-1, 1}) {
        v3 a{side * 0.12f, 0.22f, -0.06f}, b{side * 0.22f, 0.39f, -0.10f}, c{side * 0.29f, 0.50f, -0.07f};
        r = U(r, rcone3(p, a, b, c, 0.035f, 0.025f, 0.008f, 0.008f), m.root);
        r = U(r, rcone(p, b, b + v3(side * 0.09f, 0.03f, -0.06f), 0.018f, 0.003f), m.root);
    }
    return r;
}
D shoulder(v3 p, const Mats& m) {
    D r{rock(p - v3(0, 0.14f, -0.025f), {0.36f, 0.27f, 0.34f}, 131, 0.23f, 0.012f, 11), m.stone};
    if (p.y > 0.07f) r.m = m.moss;
    r = U(r, rcone3(p, {-0.22f, 0.20f, -0.10f}, {0, 0.37f, -0.15f}, {0.25f, 0.23f, -0.08f}, 0.035f, 0.045f, 0.025f), m.root);
    for (int i = 0; i < 3; i++) {
        float x = -0.15f + i * 0.15f;
        r = U(r, rcone(p, {x, 0.32f, -0.15f}, {x * 1.35f, 0.49f + 0.04f * (i == 1), -0.20f}, 0.022f, 0.004f), m.root);
    }
    return r;
}
D upperArm(v3 p, const Mats& m) {
    D r{rock(p - v3(0, -0.24f, 0), {0.18f, 0.30f, 0.18f}, 141), m.limb};
    r = U(r, rcone3(p, {0.12f, -0.02f, 0.08f}, {0.19f, -0.25f, 0.10f}, {0.10f, -0.50f, 0.04f}, 0.026f, 0.035f, 0.022f), m.root);
    return r;
}
D forearm(v3 p, const Mats& m) {
    float d = smin(rock(p - v3(0, -0.13f, 0), {0.18f, 0.21f, 0.18f}, 143),
                   rock(p - v3(0, -0.39f, 0.015f), {0.235f, 0.22f, 0.23f}, 144), 0.045f);
    D r{d, m.limb};
    for (int i = 0; i < 3; i++) {
        float y = -0.14f - 0.12f * i;
        r = U(r, torus(p - v3(0, y, 0), 0.19f + i * 0.015f, 0.018f), m.root);
    }
    return r;
}
D bracer(v3 p, const Mats& m) {
    v3 q = p - v3(0, -0.32f, 0);
    float ang = atan2(q.z, q.x);
    float sec = floor(ang / (PI / 4.f) + 0.5f) * (PI / 4.f);
    float rad = q.x * cos(sec) + q.z * sin(sec);
    float band = std::max(fabs(q.y) - 0.032f, rad - 0.242f);
    band = std::max(band, -(rad - 0.19f));
    D r{band - 0.005f, m.team};
    v2 u{(ang - sec) * 0.242f, q.y};
    float rune = std::min(box2(u, {0.006f, 0.026f}), box2(u - v2(0.012f, -0.01f), {0.018f, 0.005f}));
    r = Carve(r, std::max(rune, -(rad - 0.236f)), m.dark);
    return r;
}
D fist(v3 p, const Mats& m) {
    float d = rock(p - v3(0, -0.18f, 0.03f), {0.27f, 0.24f, 0.26f}, 151);
    for (int i = 0; i < 4; i++) {
        float x = -0.155f + 0.103f * i;
        d = smin(d, rock(p - v3(x, -0.34f, 0.10f), {0.078f, 0.08f, 0.09f}, 152u + i, 0.10f), 0.018f);
    }
    D r{d, m.limb};
    r = U(r, rcone3(p, {-0.20f, -0.02f, -0.08f}, {-0.27f, -0.20f, 0.02f}, {-0.20f, -0.37f, 0.14f}, 0.026f, 0.033f, 0.018f), m.root);
    return r;
}
D thigh(v3 p, const Mats& m) { return {rock(p - v3(0, -0.20f, 0), {0.24f, 0.29f, 0.23f}, 161), m.limb}; }
D shin(v3 p, const Mats& m) {
    float d = smin(rock(p - v3(0, -0.21f, 0), {0.21f, 0.26f, 0.21f}, 163),
                   rock(p - v3(0, -0.02f, 0.09f), {0.14f, 0.12f, 0.11f}, 164), 0.025f);
    D r{d, m.limb};
    r = U(r, rcone3(p, {0.12f, 0.02f, -0.04f}, {0.20f, -0.20f, -0.08f}, {0.12f, -0.43f, -0.02f}, 0.025f, 0.032f, 0.018f), m.root);
    return r;
}
D foot(v3 p, const Mats& m) {
    float d = rock(p - v3(0, -0.07f, 0.07f), {0.21f, 0.11f, 0.27f}, 171);
    D r{d, m.limb};
    for (int i = 0; i < 3; i++) {
        float x = -0.11f + 0.11f * i;
        r = U(r, rcone3(p, {x * 0.6f, -0.04f, 0.12f}, {x, -0.10f, 0.27f}, {x * 1.15f, -0.12f, 0.38f}, 0.04f, 0.035f, 0.012f), m.root);
    }
    return r;
}
D debris(v3 p, v3 size, const Mats& m) { return {rock(p, size, 181u, 0.22f, 0.012f, 10), m.stone}; }
}

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 36;
    a.anchor = {96, 126};
    a.worldHeight = 108;
    a.lineDepth = 0.09f;
    a.modelHeight = 2.6f;
    a.triBudget = 8000;
    a.texSize = 1024;
    a.meshVoxel = 0.007f;
    a.meshErr = 0.07f;
    a.aoRadius = 0.15f;
    a.teamColor = rgb(0xa58b5e);

    Mats m;
    Material st = stone(rgb(0x716a58), rgb(0x454238));
    st.vary = 0.48f;
    st.top = rgb(0x4b552c);
    st.topAmt = 0.20f;
    st.topNoise = 5;
    m.stone = a.mat(st);
    Material lb = stone(rgb(0x625c4e), rgb(0x3d3a31));
    lb.top = rgb(0x46502c);
    lb.topAmt = 0.10f;
    m.limb = a.mat(lb);
    Material rt = leather(rgb(0x4c3523));
    rt.grain = 0.16f;
    rt.grainScale = 55;
    rt.vary = 0.45f;
    m.root = a.mat(rt);
    Material ms = cloth(rgb(0x304726), rgb(0x21331e));
    ms.top = rgb(0x566f34);
    ms.topAmt = 0.34f;
    ms.topNoise = 8;
    m.moss = a.mat(ms);
    m.glow = a.mat(glow(rgb(0xd98b2e), 1.25f, 0.6f, true));
    m.dark = a.mat(flat(rgb(0x191711)));
    Material tm = stone(rgb(0xd2d2d2), rgb(0x999999));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 1.09f;
    b.spine = 0.26f;
    b.chest = 0.36f;
    b.neck = 0.36f;
    b.head = 0.04f;
    b.clavX = 0.20f;
    b.clavY = 0.34f;
    b.shoulder = 0.40f;
    b.upper = 0.60f;
    b.fore = 0.62f;
    b.hipX = 0.26f;
    b.hipY = -0.06f;
    b.thigh = 0.42f;
    b.shin = 0.42f;
    b.armOut = 14;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.40f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.40f, 0, 0});
    const v3 debAt[] = {{0.10f, 0.24f, 0.02f}, {-0.11f, 0.28f, -0.02f}, {0.14f, 0.16f, -0.04f},
                        {-0.13f, 0.14f, 0.02f}, {0.04f, 0.34f, -0.05f}, {-0.05f, 0.10f, 0.04f}};
    for (int i = 0; i < 6; i++) a.bone("deb" + std::to_string(i), "chest", debAt[i]);

    a.part("hips", "pelvis", {-0.43f, -0.29f, -0.34f}, {0.43f, 0.23f, 0.34f}, [=](v3 p) {
        return D{rock(p - v3(0, -0.03f, 0), {0.35f, 0.23f, 0.27f}, 99), m.limb};
    }, 0, 0.055f);
    a.part("belly", "spine", {-0.43f, -0.18f, -0.34f}, {0.43f, 0.43f, 0.40f}, [=](v3 p) { return belly(p, m); }, 0, 0.055f);
    a.part("torso", "chest", {-0.61f, -0.25f, -0.46f}, {0.61f, 0.74f, 0.43f}, [=](v3 p) { return torso(p, m); }, 0, 0.055f);
    a.part("head", "head", {-0.36f, -0.11f, -0.25f}, {0.36f, 0.56f, 0.29f}, [=](v3 p) { return head(p, m); }, 1);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("shoulder" + x, "pad" + x, {-0.45f, -0.22f, -0.43f}, {0.45f, 0.59f, 0.42f}, [=](v3 p) { return shoulder(mir(p), m); }, 1);
        a.part("upper" + x, "arm" + x, {-0.26f, -0.61f, -0.25f}, {0.26f, 0.13f, 0.25f}, [=](v3 p) { return upperArm(mir(p), m); }, 1);
        a.part("fore" + x, "fore" + x, {-0.30f, -0.67f, -0.30f}, {0.30f, 0.13f, 0.30f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("bracer" + x, "fore" + x, {-0.28f, -0.40f, -0.28f}, {0.28f, -0.24f, 0.28f}, [=](v3 p) { return bracer(mir(p), m); }, 2).team = true;
        a.part("fist" + x, "hand" + x, {-0.37f, -0.49f, -0.31f}, {0.35f, 0.13f, 0.35f}, [=](v3 p) { return fist(mir(p), m); }, 1);
        a.part("thigh" + x, "thigh" + x, {-0.31f, -0.55f, -0.30f}, {0.31f, 0.15f, 0.30f}, [=](v3 p) { return thigh(mir(p), m); }, 1);
        a.part("shin" + x, "shin" + x, {-0.29f, -0.53f, -0.28f}, {0.29f, 0.15f, 0.29f}, [=](v3 p) { return shin(mir(p), m); }, 1);
        a.part("foot" + x, "foot" + x, {-0.30f, -0.23f, -0.27f}, {0.30f, 0.08f, 0.45f}, [=](v3 p) { return foot(mir(p), m); }, 1);
    }
    for (int i = 0; i < 6; i++) {
        v3 sz{0.10f + 0.02f * (i & 1), 0.09f + 0.015f * (i % 3), 0.10f + 0.01f * (i & 1)};
        std::string bn = "deb" + std::to_string(i);
        a.part(bn, bn, -sz - v3(0.03f), sz + v3(0.03f), [=](v3 p) { return debris(p, sz, m); }, 2).tag = "loose";
    }

    int arm_r = a.boneIndex("arm_r"), arm_l = a.boneIndex("arm_l");
    int pad_r = a.boneIndex("pad_r"), pad_l = a.boneIndex("pad_l");
    a.rig = [=](Pose& P) {
        for (auto [arm, pad] : {std::pair<int, int>{arm_r, pad_r}, {arm_l, pad_l}}) {
            v3 r = P.rot[arm];
            P.rot[pad] += v3(clampf(r.x * 0.35f, -50, 20), r.y * 0.25f, clampf(r.z * 0.4f, -20, 35));
        }
    };

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -crouch, 0);
        s.r("pelvis", 3, 0, 0);
        s.r("spine", 7 + breath, 0, 0);
        s.r("chest", 13 - breath * 2.5f, 0, 0);
        s.r("neck", -20 + breath, 0, 0);
        s.r("head", -7, 0, 0);
        foot(a, p, 1, {0.34f, GY, -0.10f}, 14, 0, 10);
        foot(a, p, -1, {-0.34f, GY, 0.10f}, -10, 0, 10);
        for (int side : {1, -1}) {
            s.rs("arm", side, -5 - breath * 2, 0, 3);
            s.rs("fore", side, -18 - breath * 3);
            s.rs("hand", side, 10, 0, 0);
        }
        p.glow = 1.f + 0.35f * breath;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.hide = {"loose"};
        c.keys = {{0, stance(0, 0)}, {0.5f, stance(0.025f, 1)}};
    }
    {
        Clip& c = a.clip("run", 14, 12, true);
        c.hide = {"loose"};
        c.travel = {0, 0, 3.0f};
        for (int i = 0; i < 10; i++) {
            float t = i / 10.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = cos(2 * PI * t);
            float bob = -0.055f + 0.06f * cos(4 * PI * (t - 0.3f));
            s.t("root", 0, bob, 0);
            s.r("pelvis", 5, -7 * sw, 4 * sin(2 * PI * t));
            s.r("spine", 12, 4 * sw, 0);
            s.r("chest", 15, 10 * sw, -5 * sin(2 * PI * t));
            s.r("neck", -23, -6 * sw, 0);
            s.r("head", -7, 0, 0);
            auto leg = [&](int side, float q) {
                v3 ank;
                float pitch;
                if (q < 0.55f) {
                    float u = q / 0.55f;
                    ank = {side * 0.30f, GY + 0.035f * u * u * u, mixf(0.34f, -0.34f, u)};
                    pitch = mixf(-12, 24, u * u);
                } else {
                    float u = (q - 0.55f) / 0.45f;
                    ank = {side * 0.30f, GY + 0.04f + 0.24f * sin(u * PI), mixf(-0.34f, 0.34f, smoothstep(0, 1, u))};
                    pitch = mixf(28, -12, smoothstep(0.1f, 1, u));
                }
                ank.y += 0.0024f * std::max(0.f, pitch) + 0.001f * std::max(0.f, -pitch);
                foot(a, p, side, ank, side * 10.f, pitch, 10);
            };
            leg(1, t);
            leg(-1, fmod(t + 0.5f, 1.f));
            for (int side : {1, -1}) {
                float as = -side * sw;
                s.rs("arm", side, -18 + 27 * as, 0, 10);
                s.rs("fore", side, -38 + 12 * as);
                s.rs("hand", side, 10, 0, 0);
            }
            c.keys.push_back({t, p});
        }
    }
    {
        Clip& c = a.clip("attack", 16, 15, false, 8);
        c.hide = {"loose"};
        Pose p0 = stance(0, 0);
        Pose wind = stance(-0.04f, 0);
        {
            Sym s{a, wind};
            s.t("root", 0, 0.04f, -0.10f).r("pelvis", -5, 0, 0).r("spine", -8, 0, 0).r("chest", -16, 0, 0).r("head", -16, 0, 0);
            for (int side : {1, -1}) {
                s.rs("arm", side, -162, 0, -18);
                s.rs("fore", side, -58);
                s.rs("hand", side, 25, 0, -10);
            }
            wind.glow = 1.5f;
        }
        Pose slam = stance(0.26f, 0);
        {
            Sym s{a, slam};
            s.t("root", 0, -0.15f, 0.17f).r("pelvis", 15, 0, 0).r("spine", 27, 0, 0).r("chest", 31, 0, 0).r("neck", -44, 0, 0);
            for (int side : {1, -1}) {
                s.rs("arm", side, -50, 0, -14);
                s.rs("fore", side, -12);
                s.rs("hand", side, 30, 0, -6);
            }
            foot(a, slam, 1, {0.36f, GY, -0.12f}, 16, 0, 14);
            foot(a, slam, -1, {-0.36f, GY, 0.12f}, -12, 0, 14);
            slam.glow = 2.4f;
        }
        Pose settleP = slam;
        Sym{a, settleP}.t("root", 0, -0.13f, 0.15f).r("chest", 27, 0, 0);
        c.keys = {{0, p0}, {4.f / 15, wind, 0.5f}, {6.f / 15, wind, 1, 2.5f}, {8.f / 15, slam, 0}, {11.f / 15, settleP, 0.5f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("cast", 16, 14, false, 8);
        c.hide = {"loose"};
        Pose p0 = stance(0, 0);
        Pose rear = stance(-0.06f, 0);
        {
            Sym s{a, rear};
            s.t("root", -0.10f, 0.06f, -0.04f).r("pelvis", -4, 0, 8).r("chest", -12, 0, 5).r("head", -18, 0, 0);
            foot(a, rear, 1, {0.34f, 0.68f, 0.14f}, 14, -12, 12);
            foot(a, rear, -1, {-0.30f, GY, 0.02f}, -10, 0, 8);
            for (int side : {1, -1}) {
                s.rs("arm", side, -85, 0, 48);
                s.rs("fore", side, -50);
            }
            rear.glow = 2.f;
        }
        Pose stomp = stance(0.25f, 0);
        {
            Sym s{a, stomp};
            s.t("root", 0.02f, -0.25f, 0.08f).r("pelvis", 13, 0, -2).r("spine", 23, 0, 0).r("chest", 25, 0, 0).r("neck", -43, 0, 0);
            foot(a, stomp, 1, {0.36f, GY, 0.16f}, 14, 0, 14);
            foot(a, stomp, -1, {-0.34f, GY, -0.04f}, -10, 0, 14);
            for (int side : {1, -1}) {
                s.rs("arm", side, -38, 0, 34);
                s.rs("fore", side, -18);
                s.rs("hand", side, 20, 0, 0);
            }
            stomp.glow = 3.f;
        }
        Pose recover = stance(0.08f, 0);
        {
            Sym s{a, recover};
            s.t("root", 0.01f, -0.08f, 0.02f).r("pelvis", 6, 0, 0).r("spine", 12, 0, 0).r("chest", 16, 0, 0).r("neck", -28, 0, 0);
            foot(a, recover, 1, {0.35f, GY + 0.09f, 0.03f}, 14, -4, 10);
            foot(a, recover, -1, {-0.34f, GY, 0.04f}, -10, 0, 10);
            for (int side : {1, -1}) {
                s.rs("arm", side, -18, 0, 16);
                s.rs("fore", side, -22);
                s.rs("hand", side, 12, 0, 0);
            }
            recover.glow = 1.4f;
        }
        c.keys = {{0, p0}, {5.f / 15, rear, 0.6f}, {6.5f / 15, rear, 1, 2.0f}, {8.f / 15, stomp, 0.35f},
                  {10.5f / 15, stomp, 0.65f}, {13.f / 15, recover, 0.5f}, {1, p0, 0.8f}};
    }
    {
        Clip& c = a.clip("death", 20, 11, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0.02f, 0);
        {
            Sym s{a, hit};
            s.r("chest", -8, 12, 4).r("head", -22, 10, 0).rs("arm", 1, -40, 0, 40).rs("arm", -1, -20, 0, 30);
            hit.glow = 2.f;
        }
        // knees buckle with feet still planted so the legs never sweep underground before kneeling
        Pose buckle = stance(0.30f, 0);
        {
            Sym s{a, buckle};
            s.r("spine", 6, 6, 0).r("chest", 4, 8, 3).r("neck", -20, 0, 0).r("head", -6, 6, 0);
            s.rs("arm", 1, -36, 0, 30).rs("arm", -1, -26, 0, 24);
            buckle.glow = 1.4f;
        }
        Pose kneel = a.pose();
        {
            Sym s{a, kneel};
            s.t("root", 0, -0.42f, 0.04f).r("pelvis", 10, 0, 0).r("spine", 20, 0, 0).r("chest", 25, 0, 6).r("head", 8, 6, 0);
            foot(a, kneel, 1, {0.30f, GY + 0.14f, -0.30f}, 8, 35, 6);
            foot(a, kneel, -1, {-0.30f, GY + 0.14f, -0.26f}, -8, 35, 6);
            for (int side : {1, -1}) {
                s.rs("arm", side, -50, 0, 26);
                s.rs("fore", side, -32);
                s.rs("hand", side, 30);
            }
            kneel.glow = 0.9f;
        }
        Pose down = kneel;
        {
            Sym s{a, down};
            // root.z = -1.18 compensates for b.hip (1.09) rotated 86 deg forward so the fallen golem stays centered over its shadow
            s.t("root", 0, 0.38f, -1.18f).r("root", 86, 0, 0).r("pelvis", 0, 0, 0).r("spine", 4, 0, 0).r("chest", 4, 0, 6).r("neck", 14, 0, 0);
            s.both("thigh", 20, 0, 12).both("shin", 34).both("foot", 14);
            // heavy stone arms splay beside the shoulders with elbows bent forward into a compact rubble mound
            s.rs("arm", 1, -104, 14, 46).rs("fore", 1, -66, 0, -18).rs("hand", 1, 14);
            s.rs("arm", -1, -114, 10, 38).rs("fore", -1, -58, 0, -14).rs("hand", -1, 14);
            s.t("head", 0.14f, 0.04f, -0.04f).r("head", 14, 68, 20);
            s.t("pad_r", 0.10f, -0.05f, 0.04f).t("pad_l", -0.10f, -0.05f, 0.02f);
            settle(a, down, {{"chest", 0.36f}, {"head", 0.30f}, {"hand_r", 0.36f}, {"hand_l", 0.36f},
                             {"fore_r", 0.28f}, {"fore_l", 0.28f}, {"foot_r", 0.24f}, {"foot_l", 0.24f}});
            const v3 land[] = {{-0.64f, 0.14f, 0.48f}, {0.62f, 0.14f, 0.36f}, {0.78f, 0.14f, -0.40f},
                               {-0.76f, 0.14f, -0.34f}, {0.22f, 0.14f, 0.78f}, {-0.22f, 0.14f, -0.76f}};
            for (int i = 0; i < 6; i++) {
                placeBone(a, down, "deb" + std::to_string(i), Xf{euler(v3(i * 31.f, i * 47.f, i * 19.f)), land[i]});
            }
            down.glow = 0.15f;
        }
        Pose rubble = down;
        {
            Sym s{a, rubble};
            s.r("chest", 6, 0, 9);
            s.rs("arm", 1, -100, 14, 50).rs("arm", -1, -116, 10, 36);
            settle(a, rubble, {{"chest", 0.36f}, {"head", 0.30f}, {"hand_r", 0.36f}, {"hand_l", 0.36f},
                               {"fore_r", 0.28f}, {"fore_l", 0.28f}, {"foot_r", 0.24f}, {"foot_l", 0.24f}});
            const v3 land[] = {{-0.66f, 0.14f, 0.50f}, {0.64f, 0.14f, 0.38f}, {0.80f, 0.14f, -0.42f},
                               {-0.78f, 0.14f, -0.36f}, {0.24f, 0.14f, 0.80f}, {-0.24f, 0.14f, -0.78f}};
            for (int i = 0; i < 6; i++) {
                placeBone(a, rubble, "deb" + std::to_string(i), Xf{euler(v3(i * 35.f, i * 51.f, i * 21.f)), land[i]});
            }
            rubble.glow = 0.05f;
        }
        Pose tip = kit::lerp(kneel, down, 0.52f);
        settle(a, tip, {{"hand_r", 0.36f}, {"hand_l", 0.36f}, {"shin_r", 0.24f}, {"shin_l", 0.24f}, {"foot_r", 0.34f}, {"foot_l", 0.34f}});
        const v3 landTip[] = {{-0.42f, 0.44f, 0.28f}, {0.40f, 0.48f, 0.20f}, {0.48f, 0.40f, -0.22f},
                              {-0.46f, 0.42f, -0.18f}, {0.14f, 0.52f, 0.44f}, {-0.14f, 0.36f, -0.42f}};
        for (int i = 0; i < 6; i++) {
            placeBone(a, tip, "deb" + std::to_string(i), Xf{euler(v3(i * 16.f, i * 24.f, i * 10.f)), landTip[i]});
        }
        c.keys = {{0, p0}, {2.5f / 19, hit, 0.4f}, {5.f / 19, buckle, 0.5f}, {7.5f / 19, kneel, 0.4f, 1.1f},
                  {9.5f / 19, kneel, 0.6f}, {12.5f / 19, tip, 0.4f, 1.0f}, {15.5f / 19, down, 0.85f}, {17.5f / 19, rubble, 0.85f}, {1, rubble, 1}};
    }
}
FORGE_ASSET("neutral_warden", build);
