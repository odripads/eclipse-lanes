// creep_dusk_melee - Dusk ghoul brute. Hunched, pot-bellied corpse-grey brute with long arms, a crude
// notched cleaver in the right hand, bone spikes along the spine, a rusted spiked pauldron on the
// left shoulder and ember-red eyes. Palette: violet-grey skin, rust iron, bone, dark leather.
// Team accent: the ragged loincloth flaps and a rag tied round the left arm.
#include "kit.h"
using namespace kit;

namespace {
struct Mats {
    int skin, bone, iron, edge, leather, wood, eye, team, mouth;
};

D hips(v3 p, const Mats& m) { return {ellipsoid(p - v3(0, -0.02f, 0), {0.15f, 0.11f, 0.12f}), m.skin}; }
D belly(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.06f, 0.035f), {0.155f, 0.13f, 0.14f});
    D r{d, m.skin};
    // belt with a crude buckle
    float belt = std::max(std::fabs(p.y + 0.02f) - 0.025f, ellipsoid(p - v3(0, 0.02f, 0.035f), {0.17f, 0.2f, 0.155f}));
    r = U(r, belt, m.leather);
    r = U(r, rbox(p - v3(0.02f, -0.02f, 0.18f), {0.03f, 0.028f, 0.012f}, 0.006f), m.iron);
    return r;
}
D chest(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.1f, -0.01f), {0.21f, 0.15f, 0.16f});
    d = smin(d, ellipsoid(p - v3(0, 0.17f, -0.09f), {0.17f, 0.12f, 0.12f}), 0.05f);  // hump
    // pecs and ribs: shallow grooves on the flanks
    float ribs = std::fabs(std::fmod(p.y + 1.f, 0.045f) - 0.0225f) - 0.005f;
    ribs = std::max(ribs, std::max(0.12f - std::fabs(p.x), std::max(p.y - 0.12f, -p.y - 0.02f)));
    d = std::max(d, -std::max(ribs, -(d + 0.006f)));
    D r{d, m.skin};
    // bone spikes along the spine
    for (int i = 0; i < 4; i++) {
        float y = 0.02f + 0.065f * i;
        v3 a{0, y, -0.12f - 0.035f * i}, b{0, y + 0.05f + 0.012f * i, -0.21f - 0.04f * i};
        r = U(r, rcone(p, a, b, 0.022f, 0.003f), m.bone);
    }
    // leather strap across the chest (right shoulder to left hip)
    float sx = (p.x + p.y * 0.9f - 0.06f) * 0.74f;
    float strap = std::max(std::fabs(sx) - 0.018f, ellipsoid(p - v3(0, 0.1f, -0.01f), {0.225f, 0.165f, 0.175f}));
    r = U(r, strap, m.leather);
    return r;
}
D head(v3 p, const Mats& m) {
    float skull = ellipsoid(p - v3(0, 0.075f, 0.03f), {0.092f, 0.095f, 0.105f});
    float jaw = ellipsoid(p - v3(0, 0.0f, 0.085f), {0.1f, 0.05f, 0.08f});  // heavy underbite
    float brow = ellipsoid(p - v3(0, 0.105f, 0.11f), {0.088f, 0.028f, 0.04f});
    float d = smin(smin(skull, jaw, 0.03f), brow, 0.02f);
    // pointed ears swept back
    v3 q{std::fabs(p.x), p.y, p.z};
    d = smin(d, rcone(q, {0.07f, 0.08f, 0.0f}, {0.16f, 0.13f, -0.08f}, 0.026f, 0.004f), 0.015f);
    D r{d, m.skin};
    // mouth and tusks
    r = Carve(r, rbox(p - v3(0, 0.03f, 0.155f), {0.06f, 0.009f, 0.03f}, 0.004f), m.mouth);
    r = U(r, rcone(q, {0.045f, 0.02f, 0.14f}, {0.052f, 0.08f, 0.15f}, 0.013f, 0.002f), m.bone);
    // ember eyes in deep sockets
    r = Carve(r, ellipsoid(q - v3(0.04f, 0.082f, 0.13f), {0.025f, 0.016f, 0.03f}), m.eye);
    return r;
}
D upperArm(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0, 0}, {0, -0.29f, 0}, 0.062f, 0.048f);
    d = smin(d, ellipsoid(p - v3(0, -0.1f, 0.01f), {0.068f, 0.09f, 0.065f}), 0.03f);  // biceps
    return {d, m.skin};
}
D forearm(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0, 0}, {0, -0.29f, 0}, 0.05f, 0.058f);
    D r{d, m.skin};
    // bandage wraps at the wrist
    float wrap = std::max(std::fabs(p.y + 0.23f) - 0.045f, length(v2(p.x, p.z)) - 0.066f);
    wrap += 0.003f * std::sin(p.y * 260.f + p.x * 40.f);
    r = U(r, wrap, m.leather);
    return r;
}
D fistR(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.06f, 0.01f), {0.06f, 0.07f, 0.065f});
    return {d, m.skin};
}
D clawL(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.055f, 0.01f), {0.055f, 0.065f, 0.045f});
    D r{d, m.skin};
    for (int i = 0; i < 3; i++) {
        float x = -0.03f + 0.03f * i;
        v3 a{x, -0.1f, 0.02f}, b{x * 1.3f, -0.19f, 0.06f};
        r = U(r, rcone(p, a, b, 0.014f, 0.002f), m.bone);
    }
    return r;
}
D thigh(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0, 0}, {0, -0.32f, 0.01f}, 0.078f, 0.052f);
    return {d, m.skin};
}
D shin(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0.0f, 0}, {0, -0.32f, 0}, 0.052f, 0.04f);
    d = smin(d, ellipsoid(p - v3(0, -0.1f, -0.03f), {0.045f, 0.08f, 0.05f}), 0.02f);  // calf
    return {d, m.skin};
}
D footPart(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.035f, 0.05f), {0.06f, 0.04f, 0.11f});
    D r{d, m.skin};
    v3 q{std::fabs(p.x), p.y, p.z};
    for (int i = 0; i < 2; i++) {
        float x = 0.012f + 0.03f * i;
        r = U(r, rcone(q, {x, -0.045f, 0.13f}, {x * 1.2f, -0.06f, 0.19f}, 0.012f, 0.002f), m.bone);
    }
    return r;
}
// rusted spiked pauldron (pad space at the left shoulder; x mirrored to the right-hand convention)
D pauldron(v3 p, const Mats& m) {
    float dome = ellipsoid(p - v3(0.02f, 0.03f, 0), {0.105f, 0.08f, 0.1f});
    dome = std::max(dome, -(p.y + 0.01f - 0.3f * (p.x - 0.02f)));
    dome = std::max(dome, -ellipsoid(p - v3(0.0f, 0.0f, 0), {0.09f, 0.07f, 0.088f}));  // hollow
    D r{dome, m.iron};
    for (int i = 0; i < 3; i++) {
        float z = -0.05f + 0.05f * i;
        r = U(r, rcone(p, {0.04f, 0.08f, z}, {0.07f, 0.16f, z * 1.2f}, 0.018f, 0.002f), m.edge);
    }
    // rivets
    for (int i = 0; i < 4; i++) {
        float a = -1.2f + 0.8f * i;
        r = U(r, length(p - v3(0.07f + 0.04f * std::cos(a), -0.02f, 0.085f * std::sin(a))) - 0.009f, m.edge);
    }
    return r;
}
// ragged loincloth flap (team): torn zig-zag hem
D flap(v3 p, int side, const Mats& m) {
    float hw = 0.1f + 0.02f * sat(-p.y / 0.3f);
    float tear = 0.03f * std::fabs(std::sin(p.x * 70.f)) + 0.02f * std::sin(p.x * 23.f + side);
    float bottom = -0.3f + tear;
    float d2 = std::max(std::fabs(p.x) - hw, std::max(p.y - 0.02f, bottom - p.y));
    float zc = -side * 0.5f * p.x * p.x;
    float d = extrude(d2 + 0.004f, p.z - zc, 0.006f) - 0.004f;
    // a couple of holes
    d = std::max(d, -(length(v2(p.x - 0.04f * side, p.y + 0.2f)) - 0.014f));
    return {d, m.team};
}
D armRag(v3 p, const Mats& m) {  // rag knotted round the left upper arm (arm space)
    float band = std::max(std::fabs(p.y + 0.12f + 0.02f * p.x / 0.07f) - 0.028f, length(v2(p.x, p.z)) - 0.072f);
    band = std::max(band, -(length(v2(p.x, p.z)) - 0.04f));
    float tail = rbox(rot(p - v3(-0.05f, -0.16f, -0.05f), v3(10, 0, 25)), {0.012f, 0.05f, 0.004f}, 0.003f);
    return {std::min(band, tail), m.team};
}
// cleaver (bone space: handle along +Y from the fist, blade width along +Z, thickness along X)
D cleaver(v3 p, const Mats& m) {
    float handle = rcone(p, {0, -0.06f, 0}, {0, 0.13f, 0}, 0.017f, 0.015f);
    D r{handle, m.wood};
    float wrapD = std::max(handle - 0.004f, std::fabs(p.y - 0.03f) - 0.06f);
    r = U(r, wrapD + 0.001f * std::sin(p.y * 300.f), m.leather);
    // blade: a slab with a curved belly, a hanging hole and notches
    float y0 = 0.11f, y1 = 0.52f;
    float edgeZ = 0.15f + 0.03f * std::sin((p.y - y0) / (y1 - y0) * PI);
    float d2 = std::max(std::max(y0 - p.y, p.y - y1 + 0.02f * p.z / 0.15f), std::max(-0.03f - p.z, p.z - edgeZ));
    d2 = std::max(d2, -(length(v2(p.y - 0.45f, p.z - 0.01f)) - 0.016f));
    for (int i = 0; i < 3; i++) {
        float yy = 0.2f + 0.11f * i + 0.02f * (i == 1);
        d2 = std::max(d2, -(length(v2(p.y - yy, p.z - edgeZ - 0.005f)) - 0.012f - 0.004f * i));
    }
    float th = 0.007f * smoothstep(edgeZ + 0.005f, edgeZ - 0.04f, p.z) + 0.0015f;
    float blade = extrude(d2, p.x, th);
    r = U(r, blade, p.z > edgeZ - 0.025f ? m.edge : m.iron);
    // collar where the tang meets the blade
    r = U(r, rbox(p - v3(0, 0.115f, 0.0f), {0.016f, 0.012f, 0.035f}, 0.004f), m.iron);
    return r;
}

void build(Asset& a) {
    a.cell = 128;
    a.ppm = 52;
    a.anchor = {64, 90};
    a.worldHeight = 56;
    a.lineDepth = 0.06f;
    a.modelHeight = 1.4f;
    a.triBudget = 3200;
    a.meshVoxel = 0.005f;
    a.texSize = 512;
    a.aoRadius = 0.09f;
    a.teamColor = rgb(0xc8323a);  // Dusk red by default

    Mats m;
    Material sk = skin(rgb(0x7a7383), rgb(0x48404f));
    sk.vary = 0.5f;
    sk.top = rgb(0x8c8a80);  // dusty, sickly highlights on the hump and shoulders
    sk.topAmt = 0.25f;
    m.skin = a.mat(sk);
    Material bn = skin(rgb(0xdcd0b0), rgb(0xa89a78));
    bn.edge = 0.4f;
    m.bone = a.mat(bn);
    Material ir = metal(rgb(0x6a625e), 16, 0.4f, 0.35f);
    ir.albedo2 = rgb(0x7c4426);  // rust blotches
    ir.vary = 0.7f;
    ir.varyScale = 14;
    ir.metal = 0.6f;
    m.iron = a.mat(ir);
    m.edge = a.mat(metal(rgb(0xb3b6bc), 40, 0.9f, 0.6f));
    m.leather = a.mat(leather(rgb(0x4a3123)));
    m.wood = a.mat(leather(rgb(0x5c4128)));
    m.eye = a.mat(glow(rgb(0xff3d2e), 1.8f, 0.8f, false));
    Material tm = cloth(rgb(0xd6d6d6), rgb(0x8a8a8a));
    tm.team = true;
    m.team = a.mat(tm);
    m.mouth = a.mat(flat(rgb(0x1c0d10)));

    Body b;
    b.hip = 0.66f;
    b.spine = 0.12f;
    b.chest = 0.17f;
    b.neck = 0.2f;
    b.head = 0.05f;
    b.clavX = 0.07f;
    b.clavY = 0.15f;
    b.shoulder = 0.15f;
    b.upper = 0.3f;
    b.fore = 0.3f;
    b.hipX = 0.1f;
    b.hipY = -0.04f;
    b.thigh = 0.32f;
    b.shin = 0.32f;
    b.armOut = 12;
    humanoid(a, b);
    a.bone("cleaver", "hand_r", {0, -0.065f, 0.01f}, {90, 0, 0});
    a.bone("pad_l", "clav_l", {-0.15f, 0, 0});
    int tf = a.bone("tab_f", "pelvis", {0, -0.03f, 0.13f});
    int tb = a.bone("tab_b", "pelvis", {0, -0.03f, -0.12f});
    for (int i : {tf, tb}) {
        Bone& bn2 = a.bones[i];
        bn2.dyn = true;
        bn2.tip = {0, -0.28f, 0};
        bn2.stiff = 60;
        bn2.damp = 6;
        bn2.grav = 4;
        bn2.drag = 1.8f;
        bn2.maxAngle = 60;
    }

    const float K = 0.04f;
    a.part("hips", "pelvis", {-0.18f, -0.16f, -0.15f}, {0.18f, 0.12f, 0.15f}, [=](v3 p) { return hips(p, m); }, 0, K);
    a.part("belly", "spine", {-0.2f, -0.1f, -0.13f}, {0.2f, 0.22f, 0.2f}, [=](v3 p) { return belly(p, m); }, 0, K);
    a.part("chest", "chest", {-0.25f, -0.1f, -0.38f}, {0.25f, 0.34f, 0.19f}, [=](v3 p) { return chest(p, m); }, 0, K);
    a.part("head", "head", {-0.19f, -0.07f, -0.12f}, {0.19f, 0.2f, 0.2f}, [=](v3 p) { return head(p, m); }, 0, 0.03f);
    a.part("pauldron", "pad_l", {-0.14f, -0.1f, -0.14f}, {0.12f, 0.2f, 0.14f},
           [=](v3 p) { return pauldron(v3(-p.x, p.y, p.z), m); }, 1);
    a.part("armrag", "arm_l", {-0.1f, -0.24f, -0.1f}, {0.1f, -0.06f, 0.1f}, [=](v3 p) { return armRag(p, m); }, 1).team = true;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.part("upperarm" + x, "arm" + x, {-0.11f, -0.35f, -0.11f}, {0.11f, 0.1f, 0.11f}, [=](v3 p) { return upperArm(p, m); },
               0, 0.03f);
        a.part("forearm" + x, "fore" + x, {-0.1f, -0.36f, -0.1f}, {0.1f, 0.09f, 0.1f}, [=](v3 p) { return forearm(p, m); },
               0, 0.025f);
        if (s > 0)
            a.part("hand_r", "hand_r", {-0.08f, -0.15f, -0.08f}, {0.08f, 0.03f, 0.09f}, [=](v3 p) { return fistR(p, m); }, 0, 0.02f);
        else
            a.part("hand_l", "hand_l", {-0.08f, -0.22f, -0.07f}, {0.08f, 0.03f, 0.1f}, [=](v3 p) { return clawL(p, m); }, 0, 0.02f);
        a.part("thigh" + x, "thigh" + x, {-0.12f, -0.38f, -0.12f}, {0.12f, 0.1f, 0.12f}, [=](v3 p) { return thigh(p, m); }, 0, K);
        a.part("shin" + x, "shin" + x, {-0.08f, -0.36f, -0.09f}, {0.08f, 0.06f, 0.08f}, [=](v3 p) { return shin(p, m); }, 0, 0.03f);
        a.part("foot" + x, "foot" + x, {-0.08f, -0.09f, -0.06f}, {0.08f, 0.02f, 0.21f},
               [=](v3 p) { return footPart(v3(p.x * s, p.y, p.z), m); }, 0, 0.02f);
    }
    a.part("loin_f", "tab_f", {-0.14f, -0.36f, -0.03f}, {0.14f, 0.04f, 0.03f}, [=](v3 p) { return flap(p, 1, m); }, 1).team = true;
    a.part("loin_b", "tab_b", {-0.14f, -0.36f, -0.03f}, {0.14f, 0.04f, 0.03f}, [=](v3 p) { return flap(p, -1, m); }, 1).team = true;
    a.part("cleaver", "cleaver", {-0.03f, -0.08f, -0.05f}, {0.03f, 0.55f, 0.2f}, [=](v3 p) { return cleaver(p, m); }, 2).voxel =
        0.003f;

    int arm_l = a.boneIndex("arm_l"), pad_l = a.boneIndex("pad_l");
    int th_r = a.boneIndex("thigh_r"), th_l = a.boneIndex("thigh_l");
    a.rig = [=](Pose& P) {
        v3 r = P.rot[arm_l];
        P.rot[pad_l] = {clampf(r.x * 0.4f, -50, 20), 0, clampf(r.z * 0.45f, -40, 20)};
        float fwd = std::min(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[tf].x += std::min(0.f, fwd + 10.f) * 0.9f;
        float back = std::max(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[tb].x += std::max(0.f, back - 5.f) * 0.8f;
    };

    // ================================================================== animation
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.05f - crouch, 0);
        s.r("pelvis", 10, 6, 0);
        s.r("spine", 16 + breath, 0, 0);
        s.r("chest", 20 - breath * 3, 4, 0);
        s.r("neck", -34 + breath, 0, 0);
        s.r("head", -16, -8, 0);
        foot(a, p, 1, {0.14f, 0.06f, -0.07f}, 16, 0, 10);
        foot(a, p, -1, {-0.13f, 0.06f, 0.09f}, -8, 0, 10);
        s.rs("arm", 1, -22 - breath * 2, 0, 10);
        s.rs("fore", 1, -35);
        s.rs("hand", 1, 40, 70, 0);  // wrist turned out: the cleaver shows its broad side
        s.rs("arm", -1, -12 - breath * 2, 0, 14);
        s.rs("fore", -1, -25);
        s.rs("hand", -1, 10, 0, 0);
        return p;
    };
    {
        Clip& c = a.clip("idle", 8, 8, true);
        Pose p1 = stance(0.012f, 1.f);
        Sym{a, p1}.r("head", -12, 4, 6);  // twitchy head tilt
        c.keys = {{0.f, stance(0, 0)}, {0.5f, p1}};
    }
    // run: low loping gallop, cleaver arm pumping
    {
        Clip& c = a.clip("run", 10, 14, true);
        c.travel = {0, 0, 3.8f};
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            s.t("root", 0, -0.06f + 0.035f * std::cos(4 * PI * (t - 0.3f)), 0);
            s.r("pelvis", 12, -8 * sw, 3 * std::sin(2 * PI * t));
            s.r("spine", 20, 0, 0);
            s.r("chest", 22, 10 * sw, 0);
            s.r("neck", -40, -6 * sw, 0);
            s.r("head", -14, 0, 0);
            auto leg = [&](int side, float q) {
                float x = side * 0.11f;
                v3 ank;
                float pitch;
                if (q < 0.5f) {
                    float u = q / 0.5f;
                    ank = {x, 0.065f + 0.03f * u * u * u, mixf(0.24f, -0.24f, u)};
                    pitch = mixf(-15, 30, u * u);
                } else {
                    float u = (q - 0.5f) / 0.5f;
                    ank = {x, 0.09f + 0.18f * std::sin(u * PI), mixf(-0.24f, 0.24f, smoothstep(0.f, 1.f, u))};
                    pitch = mixf(40, -15, smoothstep(0.1f, 1.f, u));
                }
                // heel strike and toe-off roll the foot: lift the ankle so the sole stays on the ground
                ank.y += 0.004f * std::max(0.f, -pitch - 4) + 0.0025f * std::max(0.f, pitch - 6);
                foot(a, p, side, ank, side * 8.f, pitch, 8);
            };
            leg(1, t);
            leg(-1, std::fmod(t + 0.5f, 1.f));
            s.rs("arm", 1, -30 + 35 * sw, 0, 12);
            s.rs("fore", 1, -55 + 10 * sw);
            s.rs("hand", 1, 50, 60, 0);
            s.rs("arm", -1, -20 - 35 * sw, 0, 14);
            s.rs("fore", -1, -40 - 10 * sw);
            c.keys.push_back({t, p});
        }
    }
    // attack: cleaver raised high, chopped down hard
    {
        Clip& c = a.clip("attack", 10, 16, false, 5);
        Pose p0 = stance(0, 0);
        Pose up = stance(-0.02f, 0);
        {
            Sym s{a, up};
            s.r("spine", 6, 10, 0);
            s.r("chest", 2, 22, -6);
            s.r("neck", -24, -14, 0);
            s.rs("arm", 1, -165, 10, 20);
            s.rs("fore", 1, -75);
            s.rs("hand", 1, 10, 0, 0);
            s.rs("arm", -1, -40, 0, 30);
            s.rs("fore", -1, -50);
        }
        Pose chop = stance(0.08f, 0);
        {
            Sym s{a, chop};
            s.t("root", 0, -0.05f, 0.08f);
            s.r("spine", 26, -8, 0);
            s.r("chest", 30, -18, 4);
            s.r("neck", -50, 10, 0);
            s.rs("arm", 1, -60, -10, 0);
            s.rs("fore", 1, -10);
            s.rs("hand", 1, 32, 0, 0);
            s.rs("arm", -1, 0, 0, 30);
            s.rs("fore", -1, -30);
            foot(a, chop, -1, {-0.14f, 0.06f, 0.16f}, -8, 0, 12);
        }
        c.keys = {{0.f, p0}, {2.5f / 9, up, 0.6f}, {3.5f / 9, up, 1.f, 2.2f}, {5.f / 9, chop, 0.f},
                  {6.5f / 9, chop, 1.f}, {1.f, p0, 0.8f}};
    }
    // cast: a roar - rears up, chest out, arms flung wide
    {
        Clip& c = a.clip("cast", 10, 14, false, 5);
        Pose p0 = stance(0, 0);
        Pose roar = stance(-0.04f, 0);
        {
            Sym s{a, roar};
            s.r("pelvis", 0, 0, 0);
            s.r("spine", 0, 0, 0);
            s.r("chest", -10, 0, 0);
            s.r("neck", -12, 0, 0);
            s.r("head", -26, 0, 0);
            s.rs("arm", 1, -50, 0, 60);
            s.rs("fore", 1, -40);
            s.rs("arm", -1, -50, 0, 60);
            s.rs("fore", -1, -40);
        }
        c.keys = {{0.f, p0}, {3.f / 9, roar, 0.4f}, {5.f / 9, roar, 1.f}, {7.f / 9, roar, 1.f}, {1.f, p0, 0.6f}};
    }
    // death: knees give, slumps forward and rolls onto its side, the cleaver falls away
    {
        Clip& c = a.clip("death", 10, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, 0, -0.04f);
            s.r("chest", -6, -10, 6);
            s.r("neck", -10, 0, 0);
            s.r("head", -30, 10, 0);
            s.rs("arm", 1, -40, 0, 40);
            s.rs("arm", -1, -30, 0, 40);
        }
        Pose sag = a.pose();
        {
            Sym s{a, sag};
            s.t("root", 0.02f, -0.3f, 0.06f);
            s.r("pelvis", 20, 0, 6);
            s.r("spine", 20, 0, 0);
            s.r("chest", 20, 0, 0);
            s.r("neck", -10, 0, 0);
            foot(a, sag, 1, {0.12f, 0.12f, -0.12f}, 8, 30, 6);
            foot(a, sag, -1, {-0.12f, 0.12f, -0.08f}, -8, 30, 6);
            s.rs("arm", 1, -20, 0, 20);
            s.rs("arm", -1, -20, 0, 20);
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.45f, 0.3f, 0.0f);
            s.r("root", 15, 0, 88);  // topples onto its left side
            s.r("pelvis", 0, 0, 0);
            s.r("spine", 25, 0, 0);
            s.r("chest", 20, 0, 0);
            s.r("neck", -15, 0, 0);
            s.r("head", 10, 0, -15);
            s.rs("thigh", 1, -60, 0, 0);
            s.rs("shin", 1, 80);
            s.rs("thigh", -1, -30, 0, 0);
            s.rs("shin", -1, 50);
            s.rs("arm", 1, -70, 0, 10);
            s.rs("fore", 1, -20);
            s.rs("hand", 1, 80, 0, 0);
            s.rs("arm", -1, -80, 0, -25);
            s.rs("fore", -1, -40);
        }
        Pose settle = down;
        Sym{a, settle}.t("root", 0.45f, 0.32f, 0.0f).r("root", 15, 0, 84);
        c.keys = {{0.f, p0}, {1.f / 9, hit, 0.3f}, {3.5f / 9, sag, 0.3f, 1.3f}, {6.f / 9, down, 0.f, 1.6f},
                  {7.5f / 9, settle, 0.5f}, {1.f, down, 1.f}};
    }
}
}  // namespace
FORGE_ASSET("creep_dusk_melee", build);
