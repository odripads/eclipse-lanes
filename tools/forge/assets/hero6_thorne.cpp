// Sylvarch, the Grove Warden: very wide branching birch antlers, a three-tier tree-crown leaf mantle,
// layered bark armour, substantial tapered limbs and a gnarled living staff.
#include "kit_nature.h"
#include "kit_fighters.h"
using namespace kit;

namespace {
struct Mats {
    int bark, barkLight, skin, leaf, leafLight, goldLeaf, bone, leather, cloth, glow, dark, team;
};
constexpr float GY = 0.075f;

D hips(v3 p, const Mats& m) {
    p.x /= 1.32f;
    float d = ellipsoid(p - v3(0, -0.025f, 0), {0.16f, 0.12f, 0.125f});
    D r{d, m.cloth};
    float belt = std::max(ellipsoid(p - v3(0, 0.035f, 0), {0.175f, 0.15f, 0.14f}), std::fabs(p.y - 0.035f) - 0.026f);
    r = U(r, belt, m.leather);
    r = U(r, rbox(p - v3(0, 0.035f, 0.137f), {0.038f, 0.031f, 0.014f}, 0.005f), m.barkLight);
    return r;
}

D torso(v3 p, const Mats& m) {
    p.x /= 1.36f;
    float d = ellipsoid(p - v3(0, 0.07f, 0), {0.185f, 0.19f, 0.125f});
    d = smin(d, ellipsoid(p - v3(0, 0.19f, -0.025f), {0.16f, 0.09f, 0.115f}), 0.035f);
    D r{d, m.cloth};
    for (int row = 0; row < 3; row++) {
        for (int col = -1; col <= 1; col++) {
            float x = col * 0.072f + (row & 1) * 0.025f;
            float y = 0.18f - row * 0.078f;
            v3 q = rot(p - v3(x, y, 0.105f), {78, 0, col * -7.f});
            float plate = nature::leaf(q, 0.115f, 0.047f, 0.012f);
            r = U(r, plate, (row + col + 3) % 3 == 0 ? m.barkLight : m.bark);
        }
    }
    for (int side : {-1, 1}) {
        v3 q = rot(p - v3(side * 0.145f, 0.08f, 0.02f), {0, 0, side * 18.f});
        r = U(r, rbox(q, {0.032f, 0.15f, 0.105f}, 0.014f), m.bark);
    }
    v3 c = p - v3(0, 0.095f, 0.145f);
    r = U(r, nature::leaf(rot(c, {90, 0, 0}), 0.065f, 0.024f, 0.006f), m.glow);
    return r;
}

D sash(v3 p, const Mats& m) {
    p.x /= 1.36f;
    v3 q = rot(p - v3(0, 0.06f, 0), {0, 0, -24});
    float d = std::max(std::fabs(q.x) - 0.035f, ellipsoid(p - v3(0, 0.07f, 0), {0.193f, 0.205f, 0.137f}));
    d = std::max(d, -ellipsoid(p - v3(0, 0.07f, 0), {0.18f, 0.19f, 0.123f}));
    return {d, m.team};
}

D head(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.075f, 0.01f), {0.103f, 0.125f, 0.098f});
    d = smin(d, ellipsoid(p - v3(0, 0.005f, 0.035f), {0.087f, 0.065f, 0.086f}), 0.025f);
    d = smin(d, ellipsoid(p - v3(0, 0.065f, 0.108f), {0.025f, 0.045f, 0.035f}), 0.015f);
    D r{d, m.skin};
    v3 q = mirrorX(p);
    r = U(r, rcone(q, {0.085f, 0.085f, 0}, {0.16f, 0.105f, -0.025f}, 0.029f, 0.004f), m.skin);
    r = U(r, rbox(q - v3(0.046f, 0.12f, 0.091f), {0.043f, 0.013f, 0.02f}, 0.007f), m.bark);
    r = U(r, ellipsoid(q - v3(0.044f, 0.085f, 0.096f), {0.019f, 0.011f, 0.012f}), m.glow);
    r = Carve(r, rbox(p - v3(0, 0.005f, 0.113f), {0.038f, 0.005f, 0.012f}, 0.003f), m.dark);
    for (int i = -1; i <= 1; i++) {
        v3 b = rot(p - v3(i * 0.037f, -0.015f, 0.155f), {168, 0, i * -9.f});
        float beard = nature::leaf(b, 0.19f - std::fabs(i) * 0.025f, 0.045f, 0.018f);
        r = U(r, beard, i == 0 ? m.barkLight : m.bark);
    }
    float hair = ellipsoid(p - v3(0, 0.13f, -0.035f), {0.112f, 0.085f, 0.09f});
    hair = std::max(hair, p.z - 0.045f);
    r = U(r, hair, m.bark);
    return r;
}

D antlers(v3 p, const Mats& m) {
    D r = NONE;
    for (int side : {-1, 1}) {
        auto P = [=](float x, float y, float z) { return v3(x * side, y, z); };
        v3 a = P(0.08f, 0.14f, -0.02f), b = P(0.2f, 0.32f, -0.04f), c = P(0.39f, 0.45f, -0.05f);
        v3 d = P(0.6f, 0.57f, -0.02f), e = P(0.75f, 0.73f, 0.02f), f = P(0.8f, 0.89f, 0.06f);
        float main = rcone(p, a, b, 0.046f, 0.038f);
        main = smin(main, rcone(p, b, c, 0.038f, 0.031f), 0.016f);
        main = smin(main, rcone(p, c, d, 0.031f, 0.023f), 0.014f);
        main = smin(main, rcone(p, d, e, 0.023f, 0.014f), 0.012f);
        main = smin(main, rcone(p, e, f, 0.014f, 0.0035f), 0.008f);
        float tines = kitf::rcone3(p, b, P(0.17f, 0.52f, 0.06f), P(0.15f, 0.7f, 0.1f), 0.026f, 0.017f, 0.003f, 0.008f);
        tines = std::min(tines, kitf::rcone3(p, c, P(0.39f, 0.67f, 0.1f), P(0.43f, 0.83f, 0.14f), 0.025f, 0.015f, 0.003f, 0.008f));
        tines = std::min(tines, kitf::rcone3(p, d, P(0.62f, 0.77f, -0.12f), P(0.66f, 0.96f, -0.1f), 0.021f, 0.012f, 0.0025f, 0.007f));
        tines = std::min(tines, kitf::rcone3(p, e, P(0.9f, 0.79f, 0.08f), P(0.99f, 0.91f, 0.12f), 0.016f, 0.009f, 0.002f, 0.006f));
        tines = std::min(tines, kitf::rcone3(p, c, P(0.32f, 0.57f, -0.22f), P(0.38f, 0.73f, -0.28f), 0.022f, 0.012f, 0.0025f, 0.007f));
        r = U(r, main, m.bone);
        r = U(r, tines, m.bone);
        r = U(r, nature::veinedLeaf(p, P(0.58f, 0.66f, 0.04f), {25.f, side * 25.f, side * -55.f}, 0.14f, 0.048f, m.leafLight, m.goldLeaf, 0.01f));
        r = U(r, nature::veinedLeaf(p, P(0.8f, 0.82f, 0.04f), {55.f, side * -20.f, side * 40.f}, 0.12f, 0.043f, m.leaf, m.goldLeaf, 0.01f));
    }
    return r;
}

D shoulder(v3 p, const Mats& m) {
    D r{ellipsoid(p - v3(0.025f, 0.035f, 0), {0.17f, 0.11f, 0.17f}), m.bark};
    for (int i = 0; i < 4; i++) {
        v3 q = rot(p - v3(0.02f + i * 0.018f, 0.06f - i * 0.035f, 0), {0.f, 0.f, -18.f - i * 7.f});
        float plate = rbox(q, {0.12f - i * 0.008f, 0.027f, 0.145f - i * 0.012f}, 0.012f);
        plate = smax(plate, (std::fabs(q.x) + std::fabs(q.z)) * 0.7071f - (0.15f - i * 0.008f), 0.008f);
        r = U(r, plate, i == 0 ? m.barkLight : m.bark);
    }
    for (int i = 0; i < 3; i++) {
        r = U(r, rcone(p, {0.03f + i * 0.045f, 0.095f, -0.04f}, {0.04f + i * 0.05f, 0.19f - i * 0.025f, -0.055f}, 0.024f, 0.004f), m.barkLight);
    }
    for (int i = 0; i < 5; i++) {
        float z = -0.11f + i * 0.055f;
        r = U(r, nature::veinedLeaf(p, {0.07f, 0.11f, z}, {35, 0, -55}, 0.19f, 0.065f, i % 2 ? m.leaf : m.leafLight, m.barkLight, 0.014f));
    }
    return r;
}

D mantle(v3 p, const Mats& m) {
    D r = NONE;
    for (int layer = 0; layer < 3; layer++) {
        int count = layer == 0 ? 14 : (layer == 1 ? 12 : 8);
        for (int i = 0; i < count; i++) {
            float ang = (i + layer * 0.5f) * 2 * PI / count;
            float rx = layer == 0 ? 0.34f : (layer == 1 ? 0.25f : 0.15f);
            float rz = layer == 0 ? 0.26f : (layer == 1 ? 0.19f : 0.12f);
            float height = 0.12f + layer * 0.1f + 0.065f * std::cos(ang - 0.5f) - 0.045f * std::max(0.f, std::sin(ang));
            v3 at{rx * std::cos(ang), height, rz * std::sin(ang)};
            float len = (layer == 0 ? 0.34f : (layer == 1 ? 0.34f : 0.27f)) + 0.035f * std::sin(i * 2.3f);
            float tilt = layer == 0 ? 55.f : (layer == 1 ? 43.f : 25.f);
            int mat = i % 11 == 0 ? m.goldLeaf : (i % 2 ? m.leaf : m.leafLight);
            r = U(r, nature::veinedLeaf(p, at, {tilt, 90.f - ang / DEG, 0}, len, layer == 0 ? 0.105f : 0.095f, mat, m.barkLight, 0.016f));
        }
    }
    return r;
}

D cloak(v3 p, const Mats& m) {
    D r = NONE;
    for (int row = 0; row < 5; row++) {
        int count = 4 + row;
        for (int i = 0; i < count; i++) {
            float x = (i - (count - 1) * 0.5f) * 0.061f;
            float y = -row * 0.105f;
            float z = -0.02f * row - 0.02f * std::fabs(x) / 0.15f;
            int mat = (row + i) % 6 == 0 ? m.goldLeaf : ((row + i) % 2 ? m.leaf : m.leafLight);
            r = U(r, nature::veinedLeaf(p, {x, y, z}, {168.f + row * 2.f, 0.f, x * -85.f}, 0.21f, 0.065f, mat, m.barkLight));
        }
    }
    return r;
}

D tail(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0, 0}, {0, -0.22f, -0.18f}, 0.045f, 0.065f);
    d = smin(d, rcone(p, {0, -0.22f, -0.18f}, {0, -0.45f, -0.21f}, 0.065f, 0.015f), 0.03f);
    D r{d, m.leaf};
    for (int i = 0; i < 9; i++) {
        float ang = i * 2.4f;
        v3 at{0.055f * std::cos(ang), -0.08f - i * 0.037f, -0.06f - i * 0.017f};
        r = U(r, nature::leafAt(p, at, {150, ang / DEG, 0}, 0.16f, 0.047f, 0.012f), i > 6 ? m.goldLeaf : m.leafLight);
    }
    return r;
}

D upperArm(v3 p, const Mats& m) {
    D r{kitf::armUpper(p, 0.28f, 0.09f, 1.05f), m.skin};
    float band = std::max(std::fabs(p.y + 0.09f) - 0.07f, kitf::armUpper(p, 0.28f, 0.099f, 0.8f) - 0.002f);
    r = U(r, band, m.bark);
    return r;
}

D forearm(v3 p, const Mats& m) {
    D r{kitf::armFore(p, 0.25f, 0.075f, 1.05f), m.skin};
    float bracer = rcone(p, {0, -0.035f, 0}, {0, -0.245f, 0}, 0.09f, 0.073f);
    bracer = smax(bracer, -(p.z + 0.045f), 0.015f);
    r = U(r, bracer, m.bark);
    for (int i = 0; i < 3; i++) {
        v3 q = rot(p - v3(0, -0.055f - i * 0.058f, 0.058f), {162, 0, 0});
        r = U(r, nature::veinedLeaf(q, {0, 0, 0}, {0, 0, 0}, 0.105f, 0.065f, i == 1 ? m.barkLight : m.bark, m.leafLight, 0.016f));
    }
    for (float y : {-0.055f, -0.22f}) r = U(r, torus(p - v3(0, y, 0), 0.065f, 0.011f), m.barkLight);
    r = U(r, nature::leafAt(p, {0.045f, -0.08f, 0.01f}, {150, 0, -35}, 0.12f, 0.045f, 0.012f), m.leafLight);
    return r;
}

D hand(v3 p, const Mats& m) {
    p = p / 1.25f;
    float d = ellipsoid(p - v3(0, -0.055f, 0.015f), {0.045f, 0.06f, 0.04f});
    for (int i = 0; i < 3; i++) {
        float x = -0.025f + i * 0.025f;
        d = smin(d, rcone(p, {x, -0.08f, 0.035f}, {x, -0.125f, 0.025f}, 0.012f, 0.009f), 0.008f);
    }
    return {d * 1.25f, m.skin};
}

D thigh(v3 p, const Mats& m) {
    D r{kitf::legThigh(p, 0.42f, 0.1f, 1.05f), m.cloth};
    v3 q = rot(p - v3(0, -0.12f, 0.06f), {165, 0, 0});
    r = U(r, nature::leaf(q, 0.23f, 0.07f, 0.016f), m.bark);
    return r;
}

D shin(v3 p, const Mats& m) {
    D r{kitf::legShin(p, 0.42f, 0.082f, 1.f), m.leather};
    float greave = rcone(p, {0, -0.035f, 0.005f}, {0, -0.38f, 0}, 0.096f, 0.072f);
    greave = smax(greave, -(p.z + 0.035f), 0.012f);
    r = U(r, greave, m.bark);
    v3 q = rot(p - v3(0, -0.075f, 0.065f), {165, 0, 0});
    r = U(r, nature::veinedLeaf(q, {0, 0, 0}, {0, 0, 0}, 0.25f, 0.065f, m.barkLight, m.leafLight, 0.016f));
    for (int i = 0; i < 4; i++) {
        float band = std::max(std::fabs(p.y + 0.08f + i * 0.075f) - 0.014f, length(v2(p.x, p.z)) - (0.078f - i * 0.004f));
        r = U(r, band, i == 2 ? m.leafLight : m.barkLight);
    }
    return r;
}

D boot(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.035f, 0.065f), {0.08f, 0.052f, 0.15f});
    d = smin(d, ellipsoid(p - v3(0, -0.02f, -0.025f), {0.075f, 0.07f, 0.075f}), 0.025f);
    d = std::max(d, -p.y - 0.072f);
    D r{d, m.leather};
    r = U(r, nature::leafAt(p, {0, 0.005f, 0.02f}, {82, 0, 0}, 0.13f, 0.05f, 0.01f), m.bark);
    return r;
}

D staff(v3 p, const Mats& m) {
    float d = rcone(p, {0.015f, -0.78f, 0}, {-0.012f, 0.62f, 0}, 0.034f, 0.042f);
    d = smin(d, rcone(p, {-0.012f, 0.35f, 0}, {-0.18f, 0.84f, 0.015f}, 0.045f, 0.016f), 0.025f);
    d = smin(d, rcone(p, {0, 0.4f, 0}, {0.18f, 0.84f, -0.025f}, 0.044f, 0.014f), 0.025f);
    D r{d, m.bark};
    for (int i = 0; i < 5; i++) {
        float y = -0.52f + i * 0.19f;
        float knot = std::max(length(v2(p.x, p.z)) - 0.036f, std::fabs(p.y - y) - 0.013f);
        r = U(r, knot, m.barkLight);
    }
    r = U(r, crystal(p - v3(0, 0.62f, 0.025f), 0.075f, 0.16f, 0.085f), m.glow);
    r = U(r, torus(p - v3(0, 0.66f, 0.025f), 0.08f, 0.009f), m.glow);
    for (int i = 0; i < 14; i++) {
        float ang = i * 2.4f;
        v3 at{0.115f * std::cos(ang), 0.62f + 0.035f * (i % 3), 0.115f * std::sin(ang)};
        r = U(r, nature::veinedLeaf(p, at, {30.f + (i % 3) * 25.f, -ang / DEG, 0.f}, 0.235f, 0.068f, i % 5 == 0 ? m.goldLeaf : m.leafLight, m.barkLight, 0.014f));
    }
    return r;
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 36;
    a.anchor = {96, 126};
    a.worldHeight = 82;
    a.lineDepth = 0.055f;
    a.modelHeight = 2.3f;
    a.triBudget = 13900;
    a.meshVoxel = 0.003f;
    a.texSize = 1024;
    a.aoRadius = 0.1f;

    Mats m;
    Material barkMat = nature::bark(rgb(0x8b6d49), rgb(0x584331));
    barkMat.top = rgb(0x819452);
    barkMat.topAmt = 0.28f;
    m.bark = a.mat(barkMat);
    m.barkLight = a.mat(nature::bark(rgb(0xc5b387), rgb(0x827457)));
    Material sk = skin(rgb(0xc59b78), rgb(0x8c6a52));
    sk.vary = 0.24f;
    m.skin = a.mat(sk);
    m.leaf = a.mat(nature::foliage(rgb(0x83ad55), rgb(0x567a3e), rgb(0xc0d68a)));
    m.leafLight = a.mat(nature::foliage(rgb(0xa5c56b), rgb(0x708e4d), rgb(0xd4dfa0)));
    m.goldLeaf = a.mat(nature::foliage(rgb(0xba9848), rgb(0x7c6432), rgb(0xdbc273)));
    m.bone = a.mat(skin(rgb(0xd8c99e), rgb(0x9b8660)));
    m.leather = a.mat(leather(rgb(0x66503a)));
    m.cloth = a.mat(cloth(rgb(0x5d7650), rgb(0x3d5337)));
    m.glow = a.mat(glow(rgb(0x91c95d), 1.55f, 0.65f, true));
    m.dark = a.mat(flat(rgb(0x151812)));
    m.team = a.mat(nature::teamCloth());

    Body b;
    b.hip = 0.94f;
    b.spine = 0.14f;
    b.chest = 0.22f;
    b.neck = 0.22f;
    b.head = 0.08f;
    b.clavX = 0.12f;
    b.clavY = 0.2f;
    b.shoulder = 0.24f;
    b.upper = 0.3f;
    b.fore = 0.27f;
    b.thigh = 0.42f;
    b.shin = 0.42f;
    b.armOut = 10;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.24f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.24f, 0, 0});
    a.bone("staff", "hand_r", {0.1f, -0.07f, 0.16f});
    int cl = a.bone("cloak", "chest", {0, 0.16f, -0.14f}, {12, 0, 0});
    int tl = a.bone("tail", "pelvis", {0, 0.02f, -0.12f}, {-15, 0, 0});
    for (int i : {cl, tl}) {
        Bone& bn = a.bones[i];
        bn.dyn = true;
        bn.tip = {0, -0.48f, -0.15f};
        bn.stiff = 75;
        bn.damp = 8;
        bn.grav = 3;
        bn.drag = 1.5f;
        bn.maxAngle = 45;
    }

    a.part("hips", "pelvis", {-0.28f, -0.18f, -0.2f}, {0.28f, 0.12f, 0.22f}, [=](v3 p) { return hips(p, m); }, 0, 0.035f);
    a.part("waist", "spine", {-0.24f, -0.25f, -0.18f}, {0.24f, 0.25f, 0.18f},
           [=](v3 p) { return D{ellipsoid(p, {0.2f, 0.24f, 0.14f}), m.cloth}; }, 0, 0.04f);
    a.part("torso", "chest", {-0.34f, -0.16f, -0.21f}, {0.34f, 0.35f, 0.25f}, [=](v3 p) { return torso(p, m); }, 0, 0.035f);
    a.part("sash", "chest", {-0.29f, -0.14f, -0.17f}, {0.29f, 0.3f, 0.18f}, [=](v3 p) { return sash(p, m); }, 1).team = true;
    a.part("head", "head", {-0.23f, -0.3f, -0.2f}, {0.23f, 0.3f, 0.3f}, [=](v3 p) { D r = head(p / 1.18f, m); r.d *= 1.18f; return r; }, 1);
    a.part("antlers", "head", {-1.08f, 0.08f, -0.45f}, {1.08f, 1.08f, 0.32f}, [=](v3 p) { return antlers(p, m); }, 2).voxel = 0.0036f;
    a.part("mantle", "chest", {-0.82f, -0.3f, -0.7f}, {0.82f, 0.72f, 0.7f}, [=](v3 p) { return mantle(p, m); }, 2).voxel = 0.004f;
    a.part("cloak", "cloak", {-0.31f, -0.82f, -0.28f}, {0.31f, 0.06f, 0.11f}, [=](v3 p) { return cloak(p, m); }, 1).voxel = 0.0045f;
    a.part("tail", "tail", {-0.2f, -0.61f, -0.39f}, {0.2f, 0.08f, 0.09f}, [=](v3 p) { return tail(p, m); }, 1).voxel = 0.0045f;
    for (int s : {-1, 1}) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [=](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("shoulder" + x, "pad" + x, {s > 0 ? -0.18f : -0.29f, -0.15f, -0.2f}, {s > 0 ? 0.25f : 0.18f, 0.31f, 0.2f}, [=](v3 p) { return shoulder(mir(p), m); }, 1);
        a.part("arm" + x, "arm" + x, {-0.12f, -0.33f, -0.12f}, {0.12f, 0.11f, 0.12f}, [=](v3 p) { return upperArm(p, m); }, 0, 0.025f);
        a.part("fore" + x, "fore" + x, {-0.13f, -0.32f, -0.11f}, {0.13f, 0.09f, 0.15f}, [=](v3 p) { return forearm(p, m); }, 1);
        a.part("hand" + x, "hand" + x, {-0.1f, -0.21f, -0.09f}, {0.1f, 0.06f, 0.11f}, [=](v3 p) { return hand(p, m); }, 0, 0.02f);
        a.part("thigh" + x, "thigh" + x, {-0.16f, -0.48f, -0.16f}, {0.16f, 0.12f, 0.21f}, [=](v3 p) { return thigh(p, m); }, 0, 0.03f);
        a.part("shin" + x, "shin" + x, {-0.14f, -0.47f, -0.13f}, {0.14f, 0.11f, 0.15f}, [=](v3 p) { return shin(p, m); }, 1);
        a.part("boot" + x, "foot" + x, {-0.11f, -0.1f, -0.13f}, {0.11f, 0.07f, 0.25f}, [=](v3 p) { return boot(p, m); }, 1);
    }
    a.part("staff", "staff", {-0.4f, -0.84f, -0.36f}, {0.4f, 0.99f, 0.36f}, [=](v3 p) { return staff(p, m); }, 2).voxel = 0.0036f;

    int armR = a.boneIndex("arm_r"), armL = a.boneIndex("arm_l");
    int padR = a.boneIndex("pad_r"), padL = a.boneIndex("pad_l");
    a.rig = [=](Pose& p) {
        for (auto [arm, pad] : {std::pair<int, int>{armR, padR}, {armL, padL}}) {
            v3 r = p.rot[arm];
            p.rot[pad] = {clampf(r.x * 0.35f, -45, 20), r.y * 0.2f, clampf(r.z * 0.4f, -20, 30)};
        }
    };

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", -0.03f, -0.06f - crouch, 0);
        s.r("pelvis", 3, -14, -3);
        s.r("spine", 6 + breath, 6, 4);
        s.r("chest", 4 - breath * 1.5f, -10, -5);
        s.r("head", -2 + breath, 10, 6);
        foot(a, p, 1, {0.24f, GY, -0.17f}, 16, 0, 10);
        foot(a, p, -1, {-0.23f, GY, 0.22f}, -12, 0, 10);
        s.rs("arm", 1, -8 - breath, 0, 12);
        s.rs("fore", 1, -18);
        s.rs("hand", 1, 8, 0, 0);
        s.rs("arm", -1, -45 + breath, -12, 35);
        s.rs("fore", -1, -50, -12, 0);
        s.rs("hand", -1, 18, 0, -12);
        p.glow = 1 + breath * 0.3f;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.keys = {{0, stance(0, 0)}, {0.5f, stance(0.012f, 1)}};
    }
    {
        Clip& c = a.clip("run", 12, 15, true);
        c.travel = {0, 0, 4.1f};
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f, sw = std::cos(2 * PI * t);
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0, -0.04f + 0.035f * std::cos(4 * PI * (t - 0.3f)), 0);
            s.r("pelvis", 5, -7 * sw, 3 * std::sin(2 * PI * t));
            s.r("spine", 9, 3 * sw, 0);
            s.r("chest", 8, 8 * sw, 0);
            s.r("head", -9, -5 * sw, 0);
            auto leg = [&](int side, float q) {
                v3 ank;
                float pitch;
                if (q < 0.5f) {
                    float u = q * 2;
                    ank = {side * 0.13f, GY + 0.035f * u * u * u, mixf(0.27f, -0.28f, u)};
                    pitch = mixf(-15, 28, u * u);
                } else {
                    float u = (q - 0.5f) * 2;
                    ank = {side * 0.13f, GY + 0.04f + 0.2f * std::sin(u * PI), mixf(-0.28f, 0.27f, smoothstep(0, 1, u))};
                    pitch = mixf(35, -15, smoothstep(0.1f, 1, u));
                }
                ank.y += 0.002f * std::max(0.f, pitch) + 0.0015f * std::max(0.f, -pitch);
                foot(a, p, side, ank, side * 7, pitch, 7);
            };
            leg(1, t);
            leg(-1, std::fmod(t + 0.5f, 1.f));
            s.rs("arm", 1, -18 + 18 * sw, 0, 10);
            s.rs("fore", 1, -32 + 8 * sw);
            s.rs("arm", -1, -25 - 32 * sw, 0, 18);
            s.rs("fore", -1, -55);
            c.keys.push_back({t, p});
        }
    }
    {
        Clip& c = a.clip("attack", 14, 18, false, 7);
        Pose p0 = stance(0, 0), draw = stance(0.025f, 0), shot = stance(0.055f, 0), follow = stance(0.02f, 0);
        Sym{a, draw}.r("chest", -14, 34, -7).r("head", -5, -28, 0).rs("arm", 1, 38, -24, 30).rs("fore", 1, -88).rs("arm", -1, -58, 0, 34).rs("fore", -1, -65);
        draw.glow = 1.8f;
        Sym{a, shot}.t("root", 0, -0.13f, 0.16f).r("spine", 18, -12, 0).r("chest", 16, -24, 5).r("head", -12, 20, 0).rs("arm", 1, -100, -10, 0).rs("fore", 1, -4).rs("hand", 1, -14).rs("arm", -1, -70, 0, 30).rs("fore", -1, -30);
        shot.glow = 3.2f;
        Sym{a, follow}.r("chest", 6, -20, 3).rs("arm", 1, -65, -15, 5).rs("fore", 1, -20).rs("arm", -1, -40, 0, 20);
        follow.glow = 1.4f;
        c.keys = {{0, p0}, {4.f / 13, draw, 0.5f}, {5.5f / 13, draw, 1, 2.5f}, {7.f / 13, shot, 0, 0.8f}, {9.f / 13, follow, 0.7f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("cast", 16, 16, false, 9);
        Pose p0 = stance(0, 0), rise = stance(-0.03f, 0), root = stance(0.18f, 0), hold = root;
        Sym{a, rise}.r("spine", -10).r("chest", -14).r("head", -20).both("arm", -145, 0, 30).both("fore", -35);
        rise.glow = 2.f;
        Sym{a, root}.t("root", 0, -0.31f, 0.12f).r("pelvis", 18).r("spine", 30).r("chest", 30).r("head", -38).rs("arm", 1, -72, 0, 8).rs("fore", 1, -12).rs("hand", 1, 20).rs("arm", -1, -62, 0, 20).rs("fore", -1, -18).rs("hand", -1, 30);
        foot(a, root, 1, {0.24f, GY, 0.24f}, 12, 0, 12);
        foot(a, root, -1, {-0.22f, GY + 0.1f, -0.26f}, -10, 35, 12);
        root.glow = 3.5f;
        auto plantStaff = [&](Pose& p) {
            orient(a, p, "staff", m3{});
            v3 local = fk(a, p, a.boneIndex("hand_r")).inverse()(v3{0.34f, 0.8f, 0.38f}) - a.bones[a.boneIndex("staff")].offset;
            Sym{a, p}.t("staff", local.x, local.y, local.z);
        };
        plantStaff(root);
        plantStaff(hold);
        hold.glow = 2.2f;
        c.keys = {{0, p0}, {4.f / 15, rise, 0.5f}, {6.5f / 15, rise, 1, 2.4f}, {9.f / 15, root, 0, 0.8f}, {12.f / 15, hold, 0.7f}, {1, p0, 0.8f}};
    }
    {
        Clip& c = a.clip("death", 14, 13, false);
        Pose p0 = stance(0, 0), hit = stance(0.02f, 0), kneel = a.pose(), down = a.pose(), settle;
        Sym{a, hit}.r("spine", -10, 8, 5).r("chest", -15, 12, 8).r("head", -25, 0, 10).rs("arm", 1, -45, 0, 40).rs("arm", -1, -50, 0, 45);
        Sym{a, kneel}.t("root", 0.05f, -0.34f, 0.08f).r("pelvis", 15, 0, 5).r("spine", 25).r("chest", 25).r("head", -15, 0, 10).both("arm", -35, 0, 25).both("fore", -30);
        foot(a, kneel, 1, {0.18f, GY + 0.09f, -0.25f}, 10, 30, 8);
        foot(a, kneel, -1, {-0.18f, GY + 0.09f, -0.2f}, -8, 30, 8);
        Sym{a, down}.t("root", 0.48f, 0.55f, 0.12f).r("root", 8, 0, 88).r("spine", 12).r("chest", 10).r("head", 15, 25, 0).rs("arm", 1, -50, 0, 20).rs("fore", 1, -20).rs("arm", -1, -30, 0, -20).rs("thigh", 1, -45).rs("shin", 1, 55).rs("thigh", -1, -15).rs("shin", -1, 25);
        settle = down;
        Sym{a, settle}.t("root", 0.48f, 0.53f, 0.12f).r("root", 8, 0, 91);
        c.keys = {{0, p0}, {2.f / 13, hit, 0.4f}, {5.f / 13, kneel, 0.4f, 1.4f}, {9.f / 13, down, 0, 1.5f}, {10.5f / 13, settle, 0.5f}, {1, down, 1}};
    }
}
}  // namespace
FORGE_ASSET("hero6", build);
