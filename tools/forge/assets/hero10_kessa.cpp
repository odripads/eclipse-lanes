// Kessa, the Sky Talon: a lean hunter with storm-grey wings folded down her back, a beaked hood
// under a saffron crest, talon gauntlets and a fan of tail feathers.
#include "kit_roster.h"
using namespace kitr;

namespace {
struct Mats {
    int grey, greyDark, saffron, bone, copper, skin, leather, cloth, dark, glow, team;
};

D hips(v3 p, const Mats& m) {
    p.x /= 1.1f;
    D r{ellipsoid(p - v3(0, -0.02f, 0), {0.15f, 0.115f, 0.115f}), m.cloth};
    float belt = std::max(ellipsoid(p - v3(0, 0.03f, 0), {0.162f, 0.14f, 0.128f}), std::fabs(p.y - 0.03f) - 0.024f);
    r = U(r, belt, m.leather);
    r = U(r, rbox(p - v3(0, 0.03f, 0.127f), {0.03f, 0.026f, 0.012f}, 0.005f), m.copper);
    // feather tassets over the hips
    for (int i = -2; i <= 2; i++) {
        float ang = i * 0.5f;
        v3 at{0.15f * std::sin(ang), 0.01f, 0.115f * std::cos(ang)};
        v3 q = rot(p - at, {170.f, ang / DEG, 0});
        r = U(r, feather(q, 0.2f - std::abs(i) * 0.025f, 0.034f, 0.007f), (i & 1) ? m.greyDark : m.grey);
    }
    return r;
}

D torso(v3 p, const Mats& m) {
    p.x /= 1.12f;
    float d = ellipsoid(p - v3(0, 0.06f, 0), {0.15f, 0.17f, 0.105f});
    d = smin(d, ellipsoid(p - v3(0, 0.17f, -0.01f), {0.14f, 0.08f, 0.1f}), 0.03f);
    d = smin(d, ellipsoid(mirrorX(p) - v3(0.055f, 0.1f, 0.055f), {0.058f, 0.052f, 0.05f}), 0.03f);
    D r{d, m.leather};
    // rows of feather scales down the breast: saffron, bone, grey
    for (int row = 0; row < 3; row++) {
        for (int col = -2; col <= 2; col++) {
            float x = col * 0.048f + (row & 1) * 0.024f;
            if (std::fabs(x) > 0.11f) continue;
            float y = 0.22f - row * 0.065f;
            float z = 0.088f + 0.022f * (1 - std::fabs(x) / 0.11f) - row * 0.004f;
            v3 q = rot(p - v3(x, y, z), {172, 0, col * -5.f});
            r = U(r, feather(q, 0.09f, 0.025f, 0.006f), row == 0 ? m.saffron : (row == 1 ? m.bone : m.grey));
        }
    }
    r = U(r, torus(rot(p - v3(0, 0.24f, 0.095f), {90, 0, 0}), 0.022f, 0.007f), m.copper);
    return r;
}

D sash(v3 p, const Mats& m) {
    p.x /= 1.12f;
    v3 q = rot(p - v3(0, 0.06f, 0), {0, 0, 30});
    float d = std::max(std::fabs(q.x) - 0.032f, ellipsoid(p - v3(0, 0.06f, 0), {0.16f, 0.182f, 0.117f}));
    d = std::max(d, -ellipsoid(p - v3(0, 0.06f, 0), {0.146f, 0.168f, 0.103f}));
    return {d, m.team};
}

D head(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.07f, 0.012f), {0.082f, 0.102f, 0.088f});
    d = smin(d, ellipsoid(p - v3(0, 0.012f, 0.032f), {0.066f, 0.052f, 0.072f}), 0.022f);
    D r{d, m.skin};
    v3 q = mirrorX(p);
    r = Carve(r, ellipsoid(q - v3(0.032f, 0.074f, 0.092f), {0.017f, 0.0065f, 0.012f}), m.dark);
    r = U(r, ellipsoid(q - v3(0.032f, 0.074f, 0.088f), {0.007f, 0.004f, 0.006f}), m.glow);
    // the hood: a shell over the skull, open at the face, with a nape flap
    float hood = ellipsoid(p - v3(0, 0.085f, -0.008f), {0.104f, 0.126f, 0.112f});
    hood = smin(hood, ellipsoid(p - v3(0, -0.02f, -0.07f), {0.09f, 0.09f, 0.06f}), 0.03f);
    hood = std::max(hood, -ellipsoid(p - v3(0, 0.075f, 0.004f), {0.09f, 0.11f, 0.1f}));
    hood = std::max(hood, -rbox(p - v3(0, 0.02f, 0.12f), {0.07f, 0.085f, 0.09f}, 0.03f));
    r = U(r, hood, m.grey);
    // the beak visor over the brow
    float beak = rcone(p, {0, 0.155f, 0.075f}, {0, 0.115f, 0.175f}, 0.045f, 0.004f);
    beak = std::max(beak, -(p.y - 0.085f - 0.25f * (p.z - 0.07f)));
    beak = smax(beak, std::fabs(p.x) - 0.05f, 0.01f);
    r = U(r, beak, m.bone);
    // a saffron crest of upright feathers sweeping back off the crown
    for (int i = 0; i < 4; i++) {
        v3 c = rot(p - v3(0, 0.19f - i * 0.03f, 0.03f - i * 0.045f), {-62.f + i * 14.f, 0, 0});
        float f = feather(v3(c.z, c.y, c.x), 0.2f - i * 0.025f, 0.032f, 0.007f);
        r = U(r, f, i == 1 ? m.greyDark : m.saffron);
    }
    return r;
}

// Right wing (wing space: hangs along -Y behind the back); the left one mirrors x.
D wing(v3 p, const Mats& m) {
    float spar = rcone(p, {0, 0, 0}, {0.06f, -0.12f, -0.07f}, 0.034f, 0.024f);
    spar = smin(spar, rcone(p, {0.06f, -0.12f, -0.07f}, {0.05f, -0.42f, -0.1f}, 0.024f, 0.015f), 0.02f);
    D r{spar, m.greyDark};
    for (int i = 0; i < 7; i++) {
        float u = i / 6.f;
        v3 at = mix(v3(0.03f, -0.04f, -0.045f), v3(0.055f, -0.4f, -0.1f), u);
        float len = 0.34f + 0.38f * u;
        v3 q = rot(p - at, {186.f + u * 4.f, 0, -4.f - 12.f * u});
        D f{feather(q, len, 0.05f + 0.012f * u, 0.008f), (i % 2) ? m.grey : m.greyDark};
        if (q.y > len * 0.8f) f.m = m.saffron;
        r = U(r, f);
    }
    // small coverts over the shoulder of the wing
    for (int i = 0; i < 3; i++) {
        v3 q = rot(p - v3(0.02f + i * 0.02f, -0.01f - i * 0.05f, -0.04f), {188.f, 0, -6.f});
        r = U(r, feather(q, 0.16f, 0.035f, 0.007f), m.bone);
    }
    return r;
}

D tail(v3 p, const Mats& m) {
    D r = NONE;
    for (int i = -2; i <= 2; i++) {
        v3 q = rot(p, {196.f, 0, i * 10.f});
        int mat = i == 0 ? m.saffron : (std::abs(i) == 1 ? m.grey : m.greyDark);
        r = U(r, feather(q, 0.36f - std::abs(i) * 0.04f, 0.042f, 0.008f), mat);
    }
    return r;
}

D upperArm(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0.02f, 0}, {0, -0.26f, 0}, 0.058f, 0.044f), m.skin};
    float wrap = std::max(std::fabs(p.y + 0.12f) - 0.05f, length(v2(p.x, p.z)) - 0.056f);
    r = U(r, wrap, m.leather);
    // a feather pauldron
    for (int i = 0; i < 3; i++) {
        v3 q = rot(p - v3(0.03f, 0.04f, -0.03f + i * 0.03f), {172.f, 0, -40.f - i * 6.f});
        r = U(r, feather(q, 0.13f, 0.036f, 0.007f), i == 1 ? m.bone : m.grey);
    }
    return r;
}

D forearm(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.24f, 0}, 0.045f, 0.036f), m.skin};
    r = U(r, rcone(p, {0, -0.06f, 0}, {0, -0.235f, 0}, 0.055f, 0.048f), m.copper);
    for (float y : {-0.08f, -0.2f}) r = U(r, torus(p - v3(0, y, 0), 0.056f, 0.007f), m.leather);
    // a fin of feathers along the outside of the forearm, sweeping back to the elbow
    for (int i = 0; i < 3; i++) {
        v3 q = rot(p - v3(0.045f, -0.2f + i * 0.055f, -0.005f), {-8.f, 0, -24.f});
        r = U(r, feather(q, 0.12f, 0.022f, 0.006f), i == 1 ? m.saffron : m.grey);
    }
    return r;
}

// A gloved hand with three bone talons hooking forward.
D hand(v3 p, const Mats& m) {
    D r{ellipsoid(p - v3(0, -0.05f, 0.012f), {0.04f, 0.055f, 0.035f}), m.leather};
    for (int i = 0; i < 3; i++) {
        float x = -0.022f + i * 0.022f;
        v3 b = p - v3(x, -0.085f, 0.03f);
        float c = rcone(b, {0, 0, 0}, {0, -0.05f, 0.022f}, 0.011f, 0.0065f);
        c = smin(c, rcone(b, {0, -0.05f, 0.022f}, {0, -0.072f, 0.058f}, 0.0065f, 0.0015f), 0.006f);
        r = U(r, c, m.bone);
    }
    return r;
}

D thigh(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0.02f, 0}, {0, -0.4f, 0}, 0.072f, 0.054f), m.cloth};
    float wrap = std::max(std::fabs(p.y + 0.28f) - 0.09f, length(v2(p.x, p.z)) - 0.064f);
    r = U(r, wrap, m.leather);
    return r;
}

D shin(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.39f, 0}, 0.055f, 0.042f), m.leather};
    // feathered greave down the front
    for (int i = 0; i < 3; i++) {
        v3 q = rot(p - v3(0, -0.04f - i * 0.1f, 0.05f), {174.f, 0, 0});
        r = U(r, feather(q, 0.14f, 0.04f, 0.007f), i == 0 ? m.saffron : m.grey);
    }
    for (int i = 0; i < 3; i++) {
        float band = std::max(std::fabs(p.y + 0.12f + i * 0.09f) - 0.011f, length(v2(p.x, p.z)) - (0.058f - i * 0.004f));
        r = U(r, band, m.copper);
    }
    return r;
}

D boot(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.035f, 0.05f), {0.058f, 0.043f, 0.12f});
    d = smin(d, ellipsoid(p - v3(0, -0.02f, -0.025f), {0.055f, 0.06f, 0.06f}), 0.025f);
    d = std::max(d, -p.y - 0.072f);
    D r{d, m.leather};
    // a talon spur at the heel
    r = U(r, rcone(p, {0, -0.03f, -0.06f}, {0, -0.06f, -0.11f}, 0.012f, 0.003f), m.bone);
    return r;
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 49;
    a.anchor = {96, 137};
    a.worldHeight = 80;
    a.lineDepth = 0.055f;
    a.modelHeight = 2.0f;
    a.triBudget = 8400;
    a.meshVoxel = 0.0032f;
    a.texSize = 1024;
    a.aoRadius = 0.1f;

    Mats m;
    Material g = cloth(rgb(0x5d646e), rgb(0x3b4049));
    g.wrap = 0.35f;
    g.spec = 0.1f;
    m.grey = a.mat(g);
    m.greyDark = a.mat(cloth(rgb(0x41464f), rgb(0x272b31)));
    Material sf = cloth(rgb(0xcf9226), rgb(0x94621a));
    sf.spec = 0.12f;
    m.saffron = a.mat(sf);
    m.bone = a.mat(skin(rgb(0xd8cfb8), rgb(0x9a917b)));
    m.copper = a.mat(metal(rgb(0xa8633a), 32, 0.8f, 0.5f));
    m.skin = a.mat(skin(rgb(0xc08d6d), rgb(0x8a614b)));
    m.leather = a.mat(leather(rgb(0x3b3631)));
    m.cloth = a.mat(cloth(rgb(0x484d55), rgb(0x2c3036)));
    m.dark = a.mat(flat(rgb(0x141419)));
    m.glow = a.mat(glow(rgb(0xffbe55), 1.4f, 0.5f, true));
    Material tm = cloth(rgb(0xd8d8d8), rgb(0x969696));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.92f;
    b.spine = 0.13f;
    b.chest = 0.19f;
    b.neck = 0.2f;
    b.head = 0.075f;
    b.clavX = 0.085f;
    b.clavY = 0.16f;
    b.shoulder = 0.15f;
    b.upper = 0.27f;
    b.fore = 0.25f;
    b.thigh = 0.42f;
    b.shin = 0.41f;
    b.armOut = 10;
    humanoid(a, b);
    a.bone("wing_r", "chest", {0.07f, 0.16f, -0.1f});
    a.bone("wing_l", "chest", {-0.07f, 0.16f, -0.1f});
    int tl = a.bone("tail", "pelvis", {0, 0.0f, -0.12f});
    {
        Bone& bn = a.bones[tl];
        bn.dyn = true;
        bn.tip = {0, -0.32f, -0.12f};
        bn.stiff = 80;
        bn.damp = 8;
        bn.grav = 3;
        bn.drag = 1.5f;
        bn.maxAngle = 40;
    }

    a.part("hips", "pelvis", {-0.25f, -0.3f, -0.2f}, {0.25f, 0.12f, 0.22f}, [=](v3 p) { return hips(p, m); }, 0, 0.03f);
    a.part("torso", "chest", {-0.25f, -0.16f, -0.17f}, {0.25f, 0.32f, 0.2f}, [=](v3 p) { return torso(p, m); }, 0, 0.03f);
    a.part("sash", "chest", {-0.24f, -0.15f, -0.15f}, {0.24f, 0.28f, 0.16f}, [=](v3 p) { return sash(p, m); }, 1).team = true;
    a.part("head", "head", {-0.16f, -0.12f, -0.32f}, {0.16f, 0.46f, 0.25f}, [=](v3 p) { return head(p, m); }, 1).voxel = 0.003f;
    a.part("wing_r", "wing_r", {-0.12f, -0.98f, -0.34f}, {0.28f, 0.08f, 0.1f}, [=](v3 p) { return wing(p, m); }, 2).voxel = 0.0042f;
    a.part("wing_l", "wing_l", {-0.28f, -0.98f, -0.34f}, {0.12f, 0.08f, 0.1f}, [=](v3 p) { return wing(v3(-p.x, p.y, p.z), m); }, 2).voxel = 0.0042f;
    a.part("tail", "tail", {-0.2f, -0.45f, -0.32f}, {0.2f, 0.05f, 0.1f}, [=](v3 p) { return tail(p, m); }, 1).voxel = 0.0042f;
    for (int s : {-1, 1}) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [=](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("arm" + x, "arm" + x, {-0.16f, -0.32f, -0.16f}, {0.16f, 0.2f, 0.14f}, [=](v3 p) { return upperArm(mir(p), m); }, 0, 0.022f);
        a.part("fore" + x, "fore" + x, {-0.1f, -0.3f, -0.1f}, {0.14f, 0.08f, 0.1f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("hand" + x, "hand" + x, {-0.07f, -0.18f, -0.06f}, {0.07f, 0.04f, 0.13f}, [=](v3 p) { return hand(mir(p), m); }, 0, 0.012f);
        a.part("thigh" + x, "thigh" + x, {-0.11f, -0.46f, -0.11f}, {0.11f, 0.1f, 0.12f}, [=](v3 p) { return thigh(p, m); }, 0, 0.03f);
        a.part("shin" + x, "shin" + x, {-0.12f, -0.46f, -0.12f}, {0.12f, 0.1f, 0.14f}, [=](v3 p) { return shin(p, m); }, 1);
        a.part("boot" + x, "foot" + x, {-0.08f, -0.09f, -0.14f}, {0.08f, 0.06f, 0.19f}, [=](v3 p) { return boot(p, m); }, 1);
    }

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.06f - crouch, 0);
        s.r("pelvis", 8, -8, 0);
        s.r("spine", 8 + breath, 4, 0);
        s.r("chest", 6 - breath * 1.5f, 6, 0);
        s.r("head", -14 + breath, -8, 0);
        foot(a, p, 1, {0.2f, GY, -0.12f}, 14, 0, 10);
        foot(a, p, -1, {-0.18f, GY, 0.14f}, -10, 0, 10);
        s.rs("arm", 1, -26 - breath, 0, 22);
        s.rs("fore", 1, -45);
        s.rs("hand", 1, 15, 0, 0);
        s.rs("arm", -1, -36 + breath, 0, 26);
        s.rs("fore", -1, -55);
        s.rs("hand", -1, 15, 0, 0);
        s.both("wing", -3 - breath, 0, 3 + breath * 2);
        p.glow = 1 + breath * 0.3f;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.keys = {{0, stance(0, 0)}, {0.5f, stance(0.012f, 1)}};
    }
    runClip(a, 4.4f, 14, [&](Pose& p, float, float sw) {
        Sym s{a, p};
        s.rs("arm", 1, -8 + 30 * sw, 0, 14).rs("fore", 1, -50 + 8 * sw).rs("hand", 1, 15);
        s.rs("arm", -1, -8 - 30 * sw, 0, 14).rs("fore", -1, -50 - 8 * sw).rs("hand", -1, 15);
        s.both("wing", -10, 0, 2);
    });
    {
        // a raking swipe of the right talons
        Clip& c = a.clip("attack", 12, 18, false, 6);
        Pose p0 = stance(0, 0), wind = stance(0.02f, 0), strike = stance(0.05f, 0), follow = stance(0.03f, 0);
        Sym{a, wind}.r("chest", -4, 32, 0).r("head", -12, -24, 0).rs("arm", 1, 30, 0, 60).rs("fore", 1, -75).rs("arm", -1, -60, 0, 20).both("wing", 6, 0, 12);
        Sym{a, strike}.t("root", 0, -0.08f, 0.12f).r("spine", 14, -10, 0).r("chest", 12, -34, 0).r("head", -18, 22, 0).rs("arm", 1, -80, 0, -18).rs("fore", 1, -12).rs("hand", 1, -10).rs("arm", -1, -18, 0, 32).both("wing", -6, 0, 18);
        strike.glow = 2.f;
        Sym{a, follow}.r("chest", 8, -22, 0).rs("arm", 1, -58, 0, -30).rs("fore", 1, -35);
        c.keys = {{0, p0}, {3.f / 11, wind, 0.5f}, {6.f / 11, strike, 0, 0.7f}, {8.f / 11, follow, 0.6f}, {1, p0, 1}};
    }
    {
        // the wings flare wide on a shrieking cry
        Clip& c = a.clip("cast", 16, 16, false, 8);
        Pose p0 = stance(0, 0), gather = stance(0.05f, 0), cry = stance(-0.02f, 0), hold;
        Sym{a, gather}.r("spine", 14).r("chest", 12).r("head", 12).both("arm", -24, 0, 10).both("fore", -85).both("wing", 8, 0, 24);
        gather.glow = 1.5f;
        Sym{a, cry}.t("root", 0, 0.02f, -0.03f).r("spine", -10).r("chest", -16).r("head", -32).both("arm", 15, 0, 68).both("fore", -20).both("wing", -28, 0, 104);
        cry.glow = 3.2f;
        hold = cry;
        Sym{a, hold}.both("wing", -20, 0, 92);
        hold.glow = 2.2f;
        c.keys = {{0, p0}, {5.f / 15, gather, 0.5f}, {8.f / 15, cry, 0, 0.7f}, {11.f / 15, hold, 0.6f}, {1, p0, 0.8f}};
    }
    deathClip(a, stance(0, 0), [&](Pose& p) { Sym{a, p}.both("wing", 10, 0, 30); });
}
}  // namespace
FORGE_ASSET("hero10", build);
