// Brannoc, the Thunder Engineer: a broad dwarf with braided ginger beard, brass cannon and gear backpack.
#include "kit_nature.h"
using namespace kit;

namespace {
struct Mats {
    int skin, beard, beardLight, brass, copper, steel, leather, dark, glass, team, glow, wood;
};
constexpr float GY = 0.065f;

D hips(v3 p, const Mats& m) {
    D r{ellipsoid(p - v3(0, -0.02f, 0), {0.22f, 0.13f, 0.15f}), m.leather};
    float belt = std::max(ellipsoid(p - v3(0, 0.035f, 0), {0.235f, 0.15f, 0.165f}), std::fabs(p.y - 0.035f) - 0.035f);
    r = U(r, belt, m.dark);
    r = U(r, rbox(p - v3(0, 0.035f, 0.165f), {0.052f, 0.041f, 0.018f}, 0.008f), m.brass);
    r = Carve(r, rbox(p - v3(0, 0.035f, 0.181f), {0.028f, 0.02f, 0.009f}, 0.004f), m.dark);
    return r;
}

D torso(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.055f, 0.015f), {0.255f, 0.17f, 0.175f});
    d = smin(d, ellipsoid(p - v3(0, 0.17f, 0), {0.23f, 0.095f, 0.15f}), 0.035f);
    D r{d, m.leather};
    for (int side : {-1, 1}) {
        v3 q = rot(p - v3(side * 0.105f, 0.12f, 0.145f), {8, side * 12.f, side * -8.f});
        float plate = rbox(q, {0.1f, 0.105f, 0.025f}, 0.022f);
        plate = smax(plate, (std::fabs(q.x) + std::fabs(q.y)) * 0.7071f - 0.13f, 0.01f);
        r = U(r, plate, side > 0 ? m.brass : m.copper);
        for (int i = 0; i < 3; i++) r = U(r, sphere(q - v3(-0.055f + i * 0.055f, 0.075f, 0.024f), 0.009f), m.steel);
    }
    r = U(r, nature::gearZ(p, {0, 0.095f, 0.185f}, 0.047f, 0.012f, 10), m.brass);
    return r;
}

D scarf(v3 p, const Mats& m) {
    float d = std::max(ellipsoid(p - v3(0, 0.205f, 0), {0.19f, 0.07f, 0.145f}), std::fabs(p.y - 0.205f) - 0.025f);
    d = std::min(d, extrude(std::max(std::fabs(p.x) - 0.047f, std::max(p.y - 0.17f, -p.y - 0.06f)), p.z - 0.17f, 0.012f));
    return {d, m.team};
}

D head(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.065f, 0.015f), {0.13f, 0.115f, 0.115f});
    d = smin(d, ellipsoid(p - v3(0, 0.015f, 0.055f), {0.115f, 0.065f, 0.1f}), 0.025f);
    d = smin(d, ellipsoid(p - v3(0, 0.055f, 0.125f), {0.034f, 0.038f, 0.042f}), 0.015f);
    D r{d, m.skin};
    v3 q = mirrorX(p);
    r = U(r, ellipsoid(q - v3(0.13f, 0.055f, 0), {0.035f, 0.047f, 0.022f}), m.skin);
    r = U(r, ellipsoid(q - v3(0.052f, 0.08f, 0.112f), {0.018f, 0.012f, 0.012f}), m.dark);
    r = U(r, rbox(q - v3(0.052f, 0.11f, 0.105f), {0.047f, 0.014f, 0.018f}, 0.007f), m.beard);
    float cap = ellipsoid(p - v3(0, 0.145f, -0.015f), {0.14f, 0.075f, 0.12f});
    cap = std::max(cap, -p.y + 0.11f);
    r = U(r, cap, m.leather);
    r = U(r, nature::ringZ(p, {0, 0.13f, 0.102f}, 0.127f, 0.012f), m.brass);
    for (int side : {-1, 1}) {
        v3 c{side * 0.061f, 0.155f, 0.107f};
        r = U(r, nature::ringZ(p, c, 0.047f, 0.011f), m.brass);
        r = U(r, ellipsoid(p - c - v3(0, 0, 0.004f), {0.038f, 0.038f, 0.012f}), m.glass);
        for (int i = 0; i < 6; i++) {
            float a = i * PI / 3;
            r = U(r, sphere(p - c - v3(0.047f * std::cos(a), 0.047f * std::sin(a), 0.005f), 0.0055f), m.steel);
        }
    }
    r = U(r, capsule(p, {-0.018f, 0.155f, 0.107f}, {0.018f, 0.155f, 0.107f}, 0.009f), m.brass);
    return r;
}

D beard(v3 p, const Mats& m) {
    float main = rcone(p, {0, 0.035f, 0.17f}, {0, -0.28f, 0.18f}, 0.115f, 0.035f);
    main = smax(main, -(p.z - 0.035f), 0.02f);
    D r{main, m.beard};
    v3 q = mirrorX(p);
    r = SU(r, rcone(q, {0.025f, 0.025f, 0.16f}, {0.12f, -0.045f, 0.155f}, 0.035f, 0.018f), m.beardLight, 0.018f);
    for (int strand = -1; strand <= 1; strand++) {
        int n = strand == 0 ? 10 : 8;
        for (int i = 0; i < n; i++) {
            float t = i / (float)(n - 1);
            float x = strand * 0.063f + std::sin(i * PI * 0.85f + strand) * 0.014f * (1.f - t);
            float y = -0.025f - t * (strand == 0 ? 0.39f : 0.31f);
            float z = 0.205f + 0.015f * std::cos(i * PI * 0.85f);
            v3 rad{(0.036f - 0.016f * t), (0.035f - 0.013f * t), (0.034f - 0.012f * t)};
            r = U(r, ellipsoid(p - v3(x, y, z), rad), (i + strand + 3) % 2 ? m.beard : m.beardLight);
        }
        float end = strand == 0 ? -0.38f : -0.30f;
        float ring = std::max(std::fabs(p.y - end) - 0.019f, length(v2(p.x - strand * 0.063f, p.z - 0.20f)) - 0.027f);
        r = U(r, ring, m.brass);
        r = U(r, nature::gearZ(p, {strand * 0.063f, end, 0.228f}, 0.022f, 0.007f, 8), m.copper);
    }
    return r;
}

D pauldron(v3 p, const Mats& m, bool mechanical) {
    float d = ellipsoid(p - v3(0.025f, 0.035f, 0), {0.13f, 0.09f, 0.135f});
    d = std::max(d, -(p.y + 0.005f));
    D r{d, mechanical ? m.brass : m.copper};
    for (int i = 0; i < 2; i++) {
        v3 q = p - v3(0.035f + i * 0.02f, -0.025f - i * 0.04f, 0);
        float lame = std::max(ellipsoid(q, {0.125f, 0.07f, 0.13f}), std::fabs(q.y) - 0.018f);
        r = U(r, lame, mechanical ? m.copper : m.leather);
    }
    r = U(r, nature::gearZ(p, {0.035f, 0.035f, 0.125f}, 0.063f, 0.014f, 12), mechanical ? m.steel : m.brass);
    for (int i = 0; i < 7; i++) {
        float ang = -1.1f + i * 2.2f / 6;
        r = U(r, sphere(p - v3(0.03f + 0.115f * std::cos(ang), 0.005f, 0.12f * std::sin(ang)), 0.009f), m.steel);
    }
    return r;
}

D upperArm(v3 p, const Mats& m, bool mechanical) {
    D r{rcone(p, {0, 0.02f, 0}, {0, -0.24f, 0}, 0.075f, 0.06f), mechanical ? m.brass : m.skin};
    if (mechanical) {
        r = U(r, nature::gearZ(p, {0, -0.20f, 0.06f}, 0.055f, 0.015f, 10), m.copper);
        r = U(r, capsule(p, {0.055f, -0.03f, 0.035f}, {0.055f, -0.21f, 0.035f}, 0.014f), m.steel);
        for (int i = 0; i < 3; i++) {
            float band = std::max(std::fabs(p.y + 0.05f + i * 0.07f) - 0.013f, length(v2(p.x, p.z)) - 0.078f);
            r = U(r, band, m.copper);
        }
    }
    return r;
}

D forearm(v3 p, const Mats& m, bool mechanical) {
    D r{rcone(p, {0, 0, 0}, {0, -0.21f, 0}, 0.06f, 0.052f), mechanical ? m.brass : m.skin};
    float cuff = std::max(std::fabs(p.y + 0.17f) - 0.045f, length(v2(p.x, p.z)) - 0.07f);
    r = U(r, cuff, mechanical ? m.copper : m.leather);
    if (mechanical) {
        r = U(r, capsule(p, {-0.045f, -0.025f, 0.055f}, {-0.045f, -0.18f, 0.055f}, 0.013f), m.steel);
        for (int i = 0; i < 4; i++) {
            float a = i * PI / 2;
            r = U(r, sphere(p - v3(0.068f * std::cos(a), -0.17f, 0.068f * std::sin(a)), 0.009f), m.steel);
        }
    }
    return r;
}

D hand(v3 p, const Mats& m, bool mechanical) {
    float d = rbox(p - v3(0, -0.05f, 0.015f), {0.055f, 0.06f, 0.047f}, 0.025f);
    for (int i = 0; i < 4; i++) {
        float x = -0.036f + i * 0.024f;
        d = smin(d, rcone(p, {x, -0.07f, 0.045f}, {x, -0.115f, 0.035f}, 0.013f, 0.01f), 0.007f);
    }
    D r{d, mechanical ? m.brass : m.skin};
    if (mechanical)
        for (int i = 0; i < 4; i++) r = U(r, sphere(p - v3(-0.036f + i * 0.024f, -0.075f, 0.052f), 0.014f), m.copper);
    return r;
}

D thigh(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0.02f, 0}, {0, -0.27f, 0}, 0.095f, 0.075f), m.leather};
    r = U(r, rbox(p - v3(0, -0.12f, 0.065f), {0.075f, 0.1f, 0.025f}, 0.018f), m.copper);
    return r;
}

D shin(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.26f, 0}, 0.072f, 0.06f), m.leather};
    r = U(r, ellipsoid(p - v3(0, -0.02f, 0.055f), {0.075f, 0.065f, 0.035f}), m.brass);
    r = U(r, std::max(std::fabs(p.y + 0.19f) - 0.035f, length(v2(p.x, p.z)) - 0.074f), m.dark);
    return r;
}

D boot(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.03f, 0.07f), {0.085f, 0.045f, 0.14f});
    d = smin(d, ellipsoid(p - v3(0, -0.01f, -0.025f), {0.075f, 0.07f, 0.07f}), 0.02f);
    d = std::max(d, -p.y - 0.065f);
    D r{d, m.dark};
    r = U(r, rbox(p - v3(0, -0.025f, 0.115f), {0.083f, 0.035f, 0.065f}, 0.022f), m.leather);
    r = U(r, capsule(p, {-0.07f, 0.005f, 0.065f}, {0.07f, 0.005f, 0.065f}, 0.012f), m.brass);
    return r;
}

D backpack(v3 p, const Mats& m) {
    float box = rbox(p - v3(0, 0.06f, -0.19f), {0.19f, 0.19f, 0.105f}, 0.035f);
    D r{box, m.dark};
    r = U(r, cyl(p - v3(0, 0.08f, -0.25f), 0.115f, 0.17f, 0.018f), m.copper);
    for (float y : {-0.06f, 0.2f}) r = U(r, torus(p - v3(0, y, -0.25f), 0.116f, 0.014f), m.brass);
    r = U(r, nature::gearZ(p, {-0.105f, 0.11f, -0.315f}, 0.085f, 0.019f, 14), m.brass);
    r = U(r, nature::gearZ(p, {0.085f, 0.02f, -0.32f}, 0.065f, 0.018f, 11), m.steel);
    r = U(r, nature::gearZ(p, {0.09f, 0.155f, -0.323f}, 0.044f, 0.016f, 9), m.copper);
    for (int side : {-1, 1}) {
        float x = side * 0.13f;
        r = U(r, rcone(p, {x, 0.17f, -0.2f}, {x, 0.43f, -0.2f}, 0.032f, 0.025f), m.copper);
        r = U(r, torus(p - v3(x, 0.39f, -0.2f), 0.033f, 0.009f), m.brass);
        r = U(r, cyl(p - v3(x, 0.44f, -0.2f), 0.04f, 0.018f, 0.005f), m.dark);
    }
    r = U(r, capsule(p, {-0.17f, -0.06f, -0.2f}, {-0.25f, 0.16f, -0.15f}, 0.025f), m.brass);
    r = U(r, capsule(p, {-0.25f, 0.16f, -0.15f}, {-0.22f, 0.28f, -0.1f}, 0.025f), m.brass);
    r = U(r, nature::ringZ(p, {0, 0.11f, -0.372f}, 0.052f, 0.009f), m.brass);
    r = U(r, ellipsoid(p - v3(0, 0.11f, -0.37f), {0.043f, 0.043f, 0.012f}), m.glass);
    r = U(r, capsule(p, {0, 0.11f, -0.385f}, {0.023f, 0.135f, -0.385f}, 0.004f), m.dark);
    return r;
}

D cannon(v3 p, const Mats& m) {
    D r{rbox(p - v3(0, -0.075f, -0.2f), {0.065f, 0.065f, 0.25f}, 0.025f), m.wood};
    r = U(r, rbox(p - v3(0, -0.13f, -0.02f), {0.035f, 0.09f, 0.045f}, 0.016f), m.dark);
    float barrel = rcone(p, {0, 0, -0.18f}, {0, 0, 0.52f}, 0.09f, 0.135f);
    barrel = smin(barrel, rcone(p, {0, 0, 0.42f}, {0, 0, 0.65f}, 0.135f, 0.185f), 0.025f);
    r = U(r, barrel, m.brass);
    for (float z : {-0.13f, 0.12f, 0.39f, 0.58f}) {
        float rad = z > 0.5f ? 0.177f : (z > 0.3f ? 0.145f : 0.115f);
        r = U(r, nature::ringZ(p, {0, 0, z}, rad, 0.016f), z > 0.5f ? m.copper : m.steel);
    }
    float bore = cyl2(p, {0, 0, 0.46f}, {0, 0, 0.72f}, 0.125f);
    r = Carve(r, bore, m.dark);
    r = U(r, nature::ringZ(p, {0, 0, 0.655f}, 0.154f, 0.032f), m.copper);
    for (int i = 0; i < 10; i++) {
        float a = i * 2 * PI / 10;
        v3 d{0.153f * std::cos(a), 0.153f * std::sin(a), 0};
        r = U(r, capsule(p, d + v3(0, 0, 0.44f), d * 1.12f + v3(0, 0, 0.59f), 0.009f), m.steel);
        r = U(r, sphere(p - d * 1.13f - v3(0, 0, 0.625f), 0.012f), m.brass);
    }
    r = U(r, nature::gearZ(p, {0, 0.09f, -0.05f}, 0.055f, 0.025f, 12), m.copper);
    r = U(r, capsule(p, {0, 0.09f, -0.16f}, {0, 0.16f, -0.16f}, 0.015f), m.steel);
    return r;
}

D flash(v3 p, const Mats& m) {
    float a = std::atan2(p.y, p.x);
    float r = length(v2(p.x, p.y));
    float star = r - (0.055f + 0.12f * std::pow(std::fabs(std::cos(2 * a)), 5.f));
    float d = extrude(star, p.z, 0.025f) - 0.006f;
    return {d, m.glow};
}

D grenade(v3 p, const Mats& m) {
    D r{ellipsoid(p, {0.065f, 0.075f, 0.065f}), m.dark};
    for (float y : {-0.035f, 0.035f}) r = U(r, torus(p - v3(0, y, 0), 0.063f, 0.009f), m.brass);
    r = U(r, nature::gearZ(p, {0, 0, 0.062f}, 0.035f, 0.008f, 10), m.copper);
    r = U(r, cyl(p - v3(0, 0.083f, 0), 0.022f, 0.025f, 0.004f), m.brass);
    r = U(r, capsule(p, {0, 0.1f, 0}, {0.035f, 0.14f, 0}, 0.008f), m.glow);
    return r;
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 58;
    a.anchor = {96, 123};
    a.worldHeight = 62;
    a.lineDepth = 0.05f;
    a.modelHeight = 1.46f;
    a.triBudget = 8800;
    a.meshVoxel = 0.003f;
    a.texSize = 1024;
    a.aoRadius = 0.085f;

    Mats m;
    m.skin = a.mat(skin(rgb(0xc18e67), rgb(0x8b5f46)));
    m.beard = a.mat(nature::bark(rgb(0xa85324), rgb(0x653019)));
    Material bl = nature::bark(rgb(0xd07a32), rgb(0x8c421e));
    bl.topAmt = 0;
    m.beardLight = a.mat(bl);
    m.brass = a.mat(metal(rgb(0xb58a42), 32, 0.82f, 0.55f));
    m.copper = a.mat(metal(rgb(0x9b5635), 26, 0.75f, 0.48f));
    m.steel = a.mat(metal(rgb(0x76818a), 38, 0.85f, 0.55f));
    m.leather = a.mat(leather(rgb(0x503421)));
    m.dark = a.mat(flat(rgb(0x211e1b)));
    Material gl = metal(rgb(0x44636b), 65, 0.9f, 0.25f);
    gl.metal = 0.45f;
    m.glass = a.mat(gl);
    m.team = a.mat(nature::teamCloth());
    m.glow = a.mat(glow(rgb(0xffb23e), 2.8f, 1.1f, true));
    m.wood = a.mat(nature::bark(rgb(0x674228), rgb(0x35251b)));

    Body b;
    b.hip = 0.65f;
    b.spine = 0.12f;
    b.chest = 0.18f;
    b.neck = 0.14f;
    b.head = 0.06f;
    b.clavX = 0.09f;
    b.clavY = 0.15f;
    b.shoulder = 0.21f;
    b.upper = 0.24f;
    b.fore = 0.21f;
    b.hipX = 0.14f;
    b.hipY = -0.04f;
    b.thigh = 0.28f;
    b.shin = 0.27f;
    b.armOut = 13;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.21f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.21f, 0, 0});
    a.bone("cannon", "root", {0.23f, 0.82f, 0.17f});
    a.bone("flash", "cannon", {0, 0, 0.47f});
    a.bone("grenade", "root", {0, 0.93f, -0.2f});
    a.bone("pack", "chest", {0, 0, 0});

    a.part("hips", "pelvis", {-0.27f, -0.18f, -0.2f}, {0.27f, 0.11f, 0.22f}, [=](v3 p) { return hips(p, m); }, 0, 0.04f);
    a.part("torso", "chest", {-0.28f, -0.12f, -0.18f}, {0.28f, 0.29f, 0.22f}, [=](v3 p) { return torso(p, m); }, 0, 0.04f);
    a.part("scarf", "chest", {-0.22f, -0.08f, -0.17f}, {0.22f, 0.26f, 0.2f}, [=](v3 p) { return scarf(p, m); }, 1).team = true;
    a.part("head", "head", {-0.23f, -0.12f, -0.2f}, {0.23f, 0.28f, 0.24f}, [=](v3 p) { return head(p, m); }, 1).voxel = 0.0035f;
    a.part("beard", "head", {-0.28f, -0.54f, -0.07f}, {0.28f, 0.16f, 0.36f}, [=](v3 p) { return beard(p, m); }, 2).voxel = 0.0035f;
    a.part("backpack", "pack", {-0.33f, -0.17f, -0.41f}, {0.26f, 0.49f, -0.06f}, [=](v3 p) { return backpack(p, m); }, 2).voxel = 0.0038f;
    for (int s : {-1, 1}) {
        std::string x = s > 0 ? "_r" : "_l";
        bool mech = s > 0;
        auto mir = [=](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("pauldron" + x, "pad" + x, {s > 0 ? -0.13f : -0.19f, -0.13f, -0.16f}, {s > 0 ? 0.19f : 0.13f, 0.15f, 0.17f}, [=](v3 p) { return pauldron(mir(p), m, mech); }, 1);
        a.part("arm" + x, "arm" + x, {-0.12f, -0.3f, -0.12f}, {0.12f, 0.1f, 0.13f}, [=](v3 p) { return upperArm(p, m, mech); }, mech ? 1 : 0, 0.025f);
        a.part("fore" + x, "fore" + x, {-0.1f, -0.26f, -0.09f}, {0.1f, 0.07f, 0.11f}, [=](v3 p) { return forearm(p, m, mech); }, 1);
        a.part("hand" + x, "hand" + x, {-0.08f, -0.14f, -0.06f}, {0.08f, 0.04f, 0.08f}, [=](v3 p) { return hand(p, m, mech); }, 1);
        a.part("thigh" + x, "thigh" + x, {-0.16f, -0.36f, -0.15f}, {0.16f, 0.13f, 0.18f}, [=](v3 p) { return thigh(p, m); }, 0, 0.03f);
        a.part("shin" + x, "shin" + x, {-0.14f, -0.34f, -0.13f}, {0.14f, 0.11f, 0.16f}, [=](v3 p) { return shin(p, m); }, 1);
        a.part("boot" + x, "foot" + x, {-0.11f, -0.08f, -0.12f}, {0.11f, 0.08f, 0.23f}, [=](v3 p) { return boot(p, m); }, 1);
    }
    a.part("cannon", "cannon", {-0.37f, -0.38f, -0.62f}, {0.37f, 0.35f, 0.87f}, [=](v3 p) { return cannon(p, m); }, 2).voxel = 0.0032f;
    Part& fl = a.part("flash", "flash", {-0.19f, -0.19f, -0.04f}, {0.19f, 0.19f, 0.04f}, [=](v3 p) { return flash(p, m); }, 2);
    fl.voxel = 0.003f;
    fl.tag = "loose";
    Part& gr = a.part("grenade", "grenade", {-0.09f, -0.09f, -0.08f}, {0.09f, 0.17f, 0.09f}, [=](v3 p) { return grenade(p, m); }, 2);
    gr.voxel = 0.003f;
    gr.tag = "grenade";

    int armR = a.boneIndex("arm_r"), armL = a.boneIndex("arm_l");
    int padR = a.boneIndex("pad_r"), padL = a.boneIndex("pad_l");
    a.rig = [=](Pose& p) {
        for (auto [arm, pad] : {std::pair<int, int>{armR, padR}, {armL, padL}}) {
            v3 r = p.rot[arm];
            p.rot[pad] = {clampf(r.x * 0.3f, -40, 18), r.y * 0.2f, clampf(r.z * 0.35f, -18, 25)};
        }
    };

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.025f - crouch, 0);
        s.r("pelvis", 3, -5, 0);
        s.r("spine", 5 + breath, 2, 0);
        s.r("chest", 4 - breath, 3, 0);
        s.r("head", -5 + breath, -4, 0);
        foot(a, p, 1, {0.19f, GY, -0.07f}, 12, 0, 8);
        foot(a, p, -1, {-0.19f, GY, 0.08f}, -10, 0, 8);
        s.rs("arm", 1, -48 - breath, -8, 5);
        s.rs("fore", 1, -48, 12, 0);
        s.rs("hand", 1, 15, 0, 0);
        s.rs("arm", -1, -58, 20, 20);
        s.rs("fore", -1, -72, -15, 0);
        s.rs("hand", -1, 20, 0, 0);
        s.t("cannon", 0, breath * 0.008f, 0);
        p.glow = 0.7f;
        return p;
    };
    auto hideGrenade = [&](Clip& c) { c.hide.push_back("grenade"); };
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.keys = {{0, stance(0, 0)}, {0.5f, stance(0.012f, 1)}};
        hideGrenade(c);
    }
    {
        Clip& c = a.clip("run", 12, 14, true);
        c.travel = {0, 0, 3.4f};
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f, sw = std::cos(2 * PI * t);
            Pose p = stance(0, 0);
            Sym s{a, p};
            s.t("root", 0, -0.045f + 0.045f * std::cos(4 * PI * (t - 0.28f)), 0);
            s.r("pelvis", 6, -8 * sw, 5 * std::sin(2 * PI * t));
            s.r("spine", 10, 3 * sw, 0);
            s.r("chest", 10, 7 * sw, -4 * std::sin(2 * PI * t));
            s.r("head", -10, -4 * sw, 0);
            auto leg = [&](int side, float q) {
                v3 ank;
                float pitch;
                if (q < 0.5f) {
                    float u = q * 2;
                    ank = {side * 0.16f, GY + 0.03f * u * u * u, mixf(0.21f, -0.22f, u)};
                    pitch = mixf(-14, 26, u * u);
                } else {
                    float u = (q - 0.5f) * 2;
                    ank = {side * 0.16f, GY + 0.04f + 0.16f * std::sin(u * PI), mixf(-0.22f, 0.21f, smoothstep(0, 1, u))};
                    pitch = mixf(32, -14, smoothstep(0.1f, 1, u));
                }
                ank.y += 0.0025f * std::max(0.f, pitch) + 0.0015f * std::max(0.f, -pitch);
                foot(a, p, side, ank, side * 8, pitch, 8);
            };
            leg(1, t);
            leg(-1, std::fmod(t + 0.5f, 1.f));
            s.t("cannon", 0, 0.025f * std::cos(4 * PI * t), -0.025f * sw).r("cannon", 4 * sw, 0, 0);
            c.keys.push_back({t, p});
        }
        hideGrenade(c);
    }
    {
        Clip& c = a.clip("attack", 16, 18, false, 8);
        Pose p0 = stance(0, 0), draw = stance(0.02f, 0), fire = stance(0.06f, 0), recover = stance(0.03f, 0);
        Sym{a, draw}.r("chest", -4, 10, 0).r("head", -8, -8, 0).t("cannon", 0, -0.035f, -0.08f).r("cannon", -8, 0, 0).rs("arm", 1, -42).rs("fore", 1, -55);
        draw.glow = 1.4f;
        Sym{a, fire}.t("root", 0, -0.08f, -0.1f).r("pelvis", 8).r("spine", 12).r("chest", 8, -8, 0).r("head", -12).t("cannon", 0, 0.055f, -0.19f).r("cannon", -13, 0, 0).t("flash", 0, 0, 0.29f).rs("arm", 1, -60).rs("fore", 1, -35).rs("arm", -1, -48).rs("fore", -1, -82);
        fire.glow = 4.f;
        Sym{a, recover}.t("cannon", 0, 0.025f, -0.1f).r("cannon", -5, 0, 0).rs("arm", 1, -52).rs("fore", 1, -42);
        recover.glow = 1.1f;
        c.keys = {{0, p0}, {4.f / 15, draw, 0.5f}, {6.5f / 15, draw, 1, 2.8f}, {8.f / 15, fire, 0, 0.65f}, {10.f / 15, recover, 0.7f}, {1, p0, 0.9f}};
        hideGrenade(c);
    }
    {
        Clip& c = a.clip("cast", 16, 16, false, 8);
        Pose p0 = stance(0, 0), wind = stance(0.02f, 0), lob = stance(0.04f, 0), follow = stance(0.02f, 0), fly = stance(0, 0), end = stance(0, 0);
        Sym{a, wind}.r("chest", -8, -18, -5).r("head", -12, 15, 0).rs("arm", -1, 35, -20, 45).rs("fore", -1, -85).t("grenade", -0.34f, 0.03f, 0.32f);
        wind.glow = 1.6f;
        Sym{a, lob}.r("spine", 12, 10, 0).r("chest", 10, 18, 5).rs("arm", -1, -145, 10, 10).rs("fore", -1, -20).t("grenade", -0.2f, 0.5f, 0.48f).r("grenade", 40, 60, 0);
        lob.glow = 2.8f;
        Sym{a, follow}.rs("arm", -1, -105, 0, 15).rs("fore", -1, -30).t("grenade", -0.05f, 0.85f, 0.85f).r("grenade", 120, 160, 30);
        Sym{a, fly}.t("grenade", 0.1f, 0.8f, 1.25f).r("grenade", 220, 260, 60);
        Sym{a, end}.t("grenade", 0.2f, 0.5f, 1.6f).r("grenade", 320, 360, 90);
        c.keys = {{0, p0}, {4.f / 15, wind, 0.5f}, {6.f / 15, wind, 1, 2.f}, {8.f / 15, lob, 0, 0.8f}, {10.f / 15, follow, 0.5f}, {12.f / 15, fly, 0.4f}, {1, end, 0.8f}};
    }
    {
        Clip& c = a.clip("death", 14, 13, false);
        Pose p0 = stance(0, 0), hit = stance(0.02f, 0), kneel = a.pose(), down = a.pose(), settle;
        Sym{a, hit}.r("spine", -12, 8, 5).r("chest", -15, 12, 7).r("head", -25, 0, 8).t("cannon", 0.05f, -0.08f, -0.1f).r("cannon", 20, 0, 15);
        Sym{a, kneel}.t("root", 0, -0.24f, 0.08f).r("pelvis", 15).r("spine", 25).r("chest", 25).r("head", -10).both("arm", -25, 0, 25).t("cannon", 0.12f, -0.55f, 0.15f).r("cannon", 35, 0, 25);
        foot(a, kneel, 1, {0.19f, GY + 0.08f, -0.18f}, 10, 25, 8);
        foot(a, kneel, -1, {-0.19f, GY + 0.08f, -0.15f}, -8, 25, 8);
        Sym{a, down}.t("root", 0.05f, 0.38f, -0.4f).r("root", 86, 0, 8).r("spine", 5).r("chest", 8).r("head", 15, 25, 0).both("arm", -150, 0, 20).both("fore", -20).t("cannon", 0.38f, -0.5f, 0.45f).r("cannon", 0, 25, 82);
        settle = down;
        Sym{a, settle}.t("root", 0.05f, 0.36f, -0.4f).r("root", 89, 0, 8);
        auto landCannon = [&](Pose& p, v3 target) {
            orient(a, p, "cannon", rotY(25) * rotZ(82));
            v3 local = fk(a, p, a.boneIndex("root")).inverse()(target);
            Sym{a, p}.t("cannon", local.x - 0.23f, local.y - 0.82f, local.z - 0.17f);
        };
        landCannon(hit, {0.3f, 0.55f, 0.3f});
        landCannon(kneel, {0.38f, 0.21f, 0.36f});
        landCannon(down, {0.55f, 0.21f, 0.55f});
        landCannon(settle, {0.55f, 0.21f, 0.55f});
        Pose fall = kit::lerp(kneel, down, 0.5f);
        landCannon(fall, {0.48f, 0.21f, 0.46f});
        c.keys = {{0, p0}, {2.f / 13, hit, 0.4f}, {5.f / 13, kneel, 0.4f, 1.4f}, {7.f / 13, fall, 0.2f, 1.2f}, {9.f / 13, down, 0, 1.5f}, {10.5f / 13, settle, 0.5f}, {1, down, 1}};
        hideGrenade(c);
    }
}
}  // namespace
FORGE_ASSET("hero9", build);
