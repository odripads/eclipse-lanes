// neutral_imp - Mire Imp. A wiry swamp scavenger with huge leaf ears, a hooked nose,
// mossy rags and a notched bone shiv. Warm olive skin, umber cloth and amber eyes.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int skin, belly, wart, moss, rag, team, bone, eye, dark, leather, tooth;
};
constexpr float GY = 0.052f;

D impSkin(float d, v3 p, const Mats& m, uint32_t seed) {
    D r{d, m.skin};
    if (fbm(p * 18.f, 3, seed) > 0.28f) r.m = m.belly;
    if (fbm(p * 36.f + v3(2, 5, 1), 2, seed + 9u) > 0.43f) r.m = m.wart;
    return r;
}

D head(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float skull = ellipsoid(p - v3(0, 0.075f, -0.012f), {0.102f, 0.108f, 0.091f});
    float cheeks = ellipsoid(q - v3(0.057f, 0.035f, 0.049f), {0.045f, 0.052f, 0.051f});
    float brow = capsule(q, {0.005f, 0.105f, 0.069f}, {0.071f, 0.102f, 0.052f}, 0.022f);
    float d = smin(smin(skull, cheeks, 0.022f), brow, 0.015f);
    d = smin(d, ellipsoid(p - v3(0, 0.006f, 0.041f), {0.063f, 0.037f, 0.063f}), 0.02f);
    d = smin(d, rcone3(p, {0, 0.082f, 0.065f}, {0, 0.045f, 0.135f}, {0, 0.008f, 0.151f}, 0.031f, 0.026f, 0.009f), 0.012f);
    D r = impSkin(d, p, m, 31u);
    static const v2 ear[] = {{0.076f, 0.105f}, {0.139f, 0.092f}, {0.285f, 0.205f},
                             {0.247f, 0.063f}, {0.135f, 0.018f}};
    float e2 = poly2(v2(q.x, q.y), ear, 5);
    float ez = -0.018f - 0.18f * q.x + 0.09f * sin(q.y * 24.f);
    float ed = extrude(e2 + 0.004f, q.z - ez, 0.014f) - 0.004f;
    D er{ed, m.skin};
    if (e2 < -0.016f && q.z > ez) er.m = m.belly;
    float earVein = capsule(q, {0.105f, 0.085f, ez + 0.015f}, {0.245f, 0.145f, ez + 0.015f}, 0.0045f);
    er = U(er, earVein, m.wart);
    r = U(r, er);
    r = Carve(r, ellipsoid(q - v3(0.043f, 0.087f, 0.082f), {0.025f, 0.016f, 0.024f}), m.dark);
    r = U(r, sphere(q - v3(0.043f, 0.086f, 0.077f), 0.0105f), m.eye);
    r = Carve(r, sphere(q - v3(0.012f, 0.025f, 0.148f), 0.006f), m.dark);
    r = Carve(r, rbox(p - v3(0, -0.006f, 0.089f), {0.041f, 0.005f, 0.035f}, 0.003f), m.dark);
    for (int s : {-1, 1}) {
        r = U(r, rcone(p, {s * 0.035f, 0.005f, 0.105f}, {s * 0.038f, 0.034f, 0.112f}, 0.009f, 0.0015f), m.tooth);
    }
    for (int i = 0; i < 3; i++) {
        float x = -0.035f + 0.035f * i;
        r = U(r, rcone(p, {x, 0.166f, -0.025f}, {x * 1.5f, 0.225f + 0.015f * (i == 1), -0.055f}, 0.014f, 0.003f), m.moss);
    }
    return r;
}

D torso(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.055f, 0), {0.105f, 0.105f, 0.073f});
    d = smin(d, ellipsoid(p - v3(0, 0.12f, -0.045f), {0.115f, 0.065f, 0.075f}), 0.035f);
    d = smin(d, capsule(q, {0.018f, 0.145f, -0.015f}, {0.105f, 0.11f, -0.012f}, 0.032f), 0.025f);
    float ribs = sin((p.y + 0.28f * fabs(p.x)) * 155.f);
    d += 0.0025f * smoothstep(0.25f, 0.85f, ribs) * smoothstep(0.025f, 0.06f, fabs(p.x)) * smoothstep(0.09f, 0.02f, p.y);
    return impSkin(d, p, m, 43u);
}
D waist(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.035f, 0.008f), {0.077f, 0.095f, 0.061f});
    return impSkin(d, p, m, 47u);
}
D hips(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.015f, 0), {0.094f, 0.075f, 0.07f});
    D r = impSkin(d, p, m, 53u);
    float rope = length(v2(length(v2(p.x, p.z * 1.08f)) - 0.087f, p.y - 0.015f)) - 0.009f;
    r = U(r, rope, m.leather);
    r = U(r, sphere(p - v3(0.055f, 0.008f, 0.065f), 0.016f), m.leather);
    return r;
}
D upperArm(v3 p, const Mats& m, uint32_t seed) { return impSkin(armUpper(p, 0.23f, 0.039f, 1.2f), p, m, seed); }
D forearm(v3 p, const Mats& m, uint32_t seed) { return impSkin(armFore(p, 0.225f, 0.037f, 1.25f), p, m, seed); }
D claw(v3 p, const Mats& m, uint32_t seed) {
    D r = impSkin(handOpen(p, 0.57f), p, m, seed);
    for (int i = 0; i < 4; i++) {
        float z = (-0.028f + 0.0185f * i) * 0.57f;
        float y = (-0.085f - (0.07f - 0.008f * fabs(i - 1.5f))) * 0.57f;
        r = U(r, rcone(p, {-0.01f, y + 0.008f, z}, {-0.025f, y - 0.016f, z}, 0.004f, 0.0008f), m.tooth);
    }
    return r;
}
D thigh(v3 p, const Mats& m, uint32_t seed) { return impSkin(legThigh(p, 0.24f, 0.047f, 1.1f), p, m, seed); }
D shin(v3 p, const Mats& m, uint32_t seed) { return impSkin(legShin(p, 0.24f, 0.036f, 1.15f), p, m, seed); }
D footPart(v3 p, const Mats& m, uint32_t seed) {
    float d = ellipsoid(p - v3(0, -0.029f, 0.018f), {0.037f, 0.03f, 0.052f});
    d = smin(d, ellipsoid(p - v3(0, -0.037f, 0.087f), {0.045f, 0.017f, 0.065f}), 0.018f);
    d = std::max(d, -(p.y + GY));
    D r = impSkin(d, p, m, seed);
    for (int i = 0; i < 3; i++) {
        float x = -0.026f + 0.026f * i;
        r = U(r, rcone(p, {x, -0.035f, 0.132f}, {x * 1.2f, -0.044f, 0.166f}, 0.006f, 0.001f), m.tooth);
    }
    return r;
}
D shawl(v3 p, const Mats& m) {
    v3 q = p - v3(0, 0.09f, -0.018f);
    float shell = fabs(ellipsoid(q, {0.128f, 0.082f, 0.088f})) - 0.006f;
    float hem = -0.005f + 0.012f * sin(p.x * 61.f + p.z * 37.f) + 0.008f * sin(p.x * 93.f);
    float d = std::max(shell, std::max(hem - p.y, p.y - 0.17f));
    d = std::max(d, -(std::max(p.z - 0.025f, 0.072f - fabs(p.x))));
    D r{d, m.rag};
    if (p.z < 0.015f) r.m = m.moss;
    return r;
}
D pouch(v3 p, const Mats& m) {
    float d = rbox(p - v3(-0.09f, -0.035f, 0.035f), {0.032f, 0.045f, 0.025f}, 0.012f);
    D r{d, m.leather};
    r = U(r, rbox(p - v3(-0.09f, -0.005f, 0.057f), {0.034f, 0.018f, 0.006f}, 0.004f), m.rag);
    r = U(r, sphere(p - v3(-0.09f, -0.012f, 0.064f), 0.005f), m.bone);
    return r;
}
D ragPanel(v3 p, bool back, const Mats& m) {
    Cloth c;
    c.w0 = 0.067f;
    c.w1 = 0.09f;
    c.len = back ? 0.22f : 0.19f;
    c.th = 0.005f;
    c.fold = 0.009f;
    c.nf = 2.f;
    c.wrap = 1.5f;
    c.tear = 0.035f;
    c.seed = back ? 2.f : 0.f;
    ClothD cd = cloth(v3(p.x, p.y, back ? -p.z : p.z), c);
    D r{cd.slab, m.rag};
    if (cd.u > 0.35f && fbm(p * 35.f, 2, back ? 8u : 4u) > 0.05f) r.m = m.moss;
    return r;
}
D teamBand(v3 p, const Mats& m) {
    float rr = length(v2(p.x, p.z));
    float band = std::max(fabs(p.y + 0.105f + p.x * 0.3f) - 0.019f, fabs(rr - 0.041f) - 0.006f);
    float tail = rbox(rot(p - v3(0.035f, -0.15f, 0), v3(0, 0, -16)), {0.004f, 0.038f, 0.013f}, 0.002f);
    return {std::min(band, tail), m.team};
}
D shiv(v3 p, const Mats& m) {
    D r{cyl(p - v3(0, -0.005f, 0), 0.012f, 0.055f, 0.003f), m.leather};
    r = U(r, sphere(p - v3(0, -0.068f, 0), 0.016f), m.bone);
    float y = p.y - 0.045f;
    float u = sat(y / 0.30f);
    float w = (0.031f + 0.009f * sin(u * PI)) * (1.f - 0.78f * smoothstep(0.7f, 1.f, u));
    w = std::max(w, 0.0007f);
    float th = 0.0065f * (1.f - 0.55f * u);
    float curvedZ = p.z + 0.018f * sin(u * 3.8f) * (p.z > 0 ? 1.f : 0.35f);
    float blade = std::max((fabs(p.x) * th + fabs(curvedZ) * w - w * th) / sqrt(w * w + th * th), std::max(-y, y - 0.30f));
    blade = std::max(blade, -(length(v2(p.y - 0.19f, curvedZ - w)) - 0.011f));
    blade = std::max(blade, -(length(v2(p.y - 0.255f, curvedZ - w + 0.006f)) - 0.007f));
    D b{blade, m.bone};
    if (fabs(p.x) < 0.004f && u < 0.75f) b.m = m.tooth;
    r = U(r, b);
    r = U(r, rcone(p, {-0.035f, 0.04f, 0}, {0.035f, 0.04f, 0}, 0.009f, 0.009f), m.bone);
    return r;
}
}

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 60;
    a.anchor = {96, 128};
    a.worldHeight = 47;
    a.lineDepth = 0.035f;
    a.modelHeight = 1.0f;
    a.triBudget = 4000;
    a.texSize = 1024;
    a.meshVoxel = 0.0025f;
    a.meshErr = 0.05f;
    a.aoRadius = 0.065f;
    a.teamColor = rgb(0xb69a62);

    Mats m;
    Material sk = skin(rgb(0x59683c), rgb(0x35452c));
    sk.vary = 0.42f;
    sk.varyScale = 12;
    sk.top = rgb(0x7d884d);
    sk.topAmt = 0.08f;
    sk.spec = 0.07f;
    m.skin = a.mat(sk);
    m.belly = a.mat(skin(rgb(0x807044), rgb(0x514d31)));
    m.wart = a.mat(skin(rgb(0x3b512d), rgb(0x253820)));
    Material ms = cloth(rgb(0x36522c), rgb(0x203523));
    ms.top = rgb(0x67833d);
    ms.topAmt = 0.24f;
    m.moss = a.mat(ms);
    m.rag = a.mat(cloth(rgb(0x51402d), rgb(0x2d2c22)));
    Material tm = cloth(rgb(0xd2d2d2), rgb(0x929292));
    tm.team = true;
    m.team = a.mat(tm);
    Material bn = skin(rgb(0xb9a273), rgb(0x76603f));
    bn.edge = 0.2f;
    bn.spec = 0.08f;
    m.bone = a.mat(bn);
    m.tooth = a.mat(flat(rgb(0xcaba94)));
    m.eye = a.mat(glow(rgb(0xf29a28), 1.4f, 0.45f, true));
    m.dark = a.mat(flat(rgb(0x171c12)));
    m.leather = a.mat(leather(rgb(0x513822)));

    Body b;
    b.hip = 0.552f;
    b.spine = 0.10f;
    b.chest = 0.14f;
    b.neck = 0.11f;
    b.head = 0.05f;
    b.clavX = 0.05f;
    b.clavY = 0.12f;
    b.shoulder = 0.105f;
    b.upper = 0.23f;
    b.fore = 0.225f;
    b.hipX = 0.075f;
    b.hipY = -0.02f;
    b.thigh = 0.24f;
    b.shin = 0.24f;
    b.armOut = 15;
    humanoid(a, b);
    a.bone("shiv", "hand_r", {0, -0.052f, 0}, {90, 0, 0});
    int tf = a.bone("rag_f", "pelvis", {0, 0.015f, 0.07f});
    int tb = a.bone("rag_b", "pelvis", {0, 0.015f, -0.07f});
    for (int i : {tf, tb}) {
        Bone& bn = a.bones[i];
        bn.dyn = true;
        bn.tip = {0, -0.21f, 0};
        bn.stiff = 75;
        bn.damp = 7;
        bn.grav = 4;
        bn.drag = 1.5f;
        bn.maxAngle = 60;
    }

    a.part("hips", "pelvis", {-0.12f, -0.1f, -0.1f}, {0.12f, 0.08f, 0.1f}, [=](v3 p) { return hips(p, m); }, 0, 0.025f);
    a.part("waist", "spine", {-0.1f, -0.06f, -0.08f}, {0.1f, 0.14f, 0.09f}, [=](v3 p) { return waist(p, m); }, 0, 0.025f);
    a.part("torso", "chest", {-0.15f, -0.06f, -0.14f}, {0.15f, 0.21f, 0.1f}, [=](v3 p) { return torso(p, m); }, 0, 0.025f);
    a.part("shawl", "chest", {-0.15f, -0.025f, -0.13f}, {0.15f, 0.19f, 0.11f}, [=](v3 p) { return shawl(p, m); }, 2);
    a.part("pouch", "pelvis", {-0.14f, -0.09f, -0.01f}, {-0.04f, 0.03f, 0.08f}, [=](v3 p) { return pouch(p, m); }, 2);
    a.part("neck", "neck", {-0.08f, -0.09f, -0.08f}, {0.08f, 0.17f, 0.11f}, [=](v3 p) {
        return impSkin(rcone(p, {0, -0.05f, 0}, {0, 0.075f, 0.012f}, 0.036f, 0.04f), p, m, 59u);
    }, 0, 0.02f);
    a.part("head", "head", {-0.33f, -0.08f, -0.17f}, {0.33f, 0.29f, 0.21f}, [=](v3 p) { return head(p, m); }, 1);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        uint32_t sd = s > 0 ? 70u : 90u;
        a.part("arm" + x, "arm" + x, {-0.065f, -0.27f, -0.065f}, {0.065f, 0.06f, 0.065f}, [=](v3 p) { return upperArm(mir(p), m, sd); }, 0, 0.018f);
        a.part("fore" + x, "fore" + x, {-0.065f, -0.26f, -0.065f}, {0.065f, 0.05f, 0.065f}, [=](v3 p) { return forearm(mir(p), m, sd + 1); }, 0, 0.016f);
        a.part("hand" + x, "hand" + x, {-0.055f, -0.12f, -0.05f}, {0.045f, 0.025f, 0.055f}, [=](v3 p) { return claw(mir(p), m, sd + 2); }, 1);
        a.part("thigh" + x, "thigh" + x, {-0.07f, -0.28f, -0.07f}, {0.07f, 0.055f, 0.075f}, [=](v3 p) { return thigh(mir(p), m, sd + 3); }, 0, 0.02f);
        a.part("shin" + x, "shin" + x, {-0.055f, -0.27f, -0.06f}, {0.055f, 0.045f, 0.06f}, [=](v3 p) { return shin(mir(p), m, sd + 4); }, 0, 0.016f);
        a.part("foot" + x, "foot" + x, {-0.055f, -0.06f, -0.05f}, {0.055f, 0.02f, 0.18f}, [=](v3 p) { return footPart(mir(p), m, sd + 5); }, 1);
    }
    a.part("arm_team", "arm_l", {-0.065f, -0.21f, -0.06f}, {0.065f, -0.06f, 0.06f}, [=](v3 p) { return teamBand(v3(-p.x, p.y, p.z), m); }, 2).team = true;
    a.part("rag_f", "rag_f", {-0.11f, -0.24f, -0.04f}, {0.11f, 0.025f, 0.04f}, [=](v3 p) { return ragPanel(p, false, m); }, 2);
    a.part("rag_b", "rag_b", {-0.11f, -0.25f, -0.04f}, {0.11f, 0.025f, 0.04f}, [=](v3 p) { return ragPanel(p, true, m); }, 2);
    a.part("shiv", "shiv", {-0.045f, -0.09f, -0.045f}, {0.045f, 0.36f, 0.05f}, [=](v3 p) { return shiv(p, m); }, 3).voxel = 0.0018f;

    auto grip = [&](Pose& p, v3 at, v3 haft, v3 edge, v3 hinge) {
        ik(a, p, "arm_r", "fore_r", "hand_r", at, -1, normalize(hinge));
        if (length2(edge) < 1e-6f) edge = normalize(at - jointPos(a, p, "fore_r"));
        v3 z = normalize(haft);
        v3 y = -normalize(edge - z * dot(edge, z));
        orient(a, p, "hand_r", m3{cross(y, z), y, z});
    };
    auto clawAt = [&](Pose& p, v3 at, float curl = 15) {
        ik(a, p, "arm_l", "fore_l", "hand_l", at, -1, normalize(v3(1, 0, -0.25f)));
        Sym{a, p}.rs("hand", -1, curl, 0, -8);
    };
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.04f - crouch, 0);
        s.r("pelvis", 10, 7, 0);
        s.r("spine", 17 + breath, 0, 0);
        s.r("chest", 21 - breath * 3, 4, 0);
        s.r("neck", -28 + breath * 2, -3, 0);
        s.r("head", -13 + breath, -7, 0);
        foot(a, p, 1, {0.115f, GY, -0.07f}, 16, 0, 10);
        foot(a, p, -1, {-0.115f, GY, 0.09f}, -12, 0, 10);
        grip(p, {0.205f, 0.43f - crouch + breath * 0.006f, 0.17f}, {0.25f, -0.28f, 1}, {1, -0.4f, 0}, {1, 0, 0.2f});
        clawAt(p, {-0.205f, 0.40f - crouch, 0.18f}, 22);
        p.glow = 1.f + 0.25f * breath;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 10, true);
        Pose p0 = stance(0, 0);
        Pose in = stance(0.008f, 1);
        Pose look = in;
        Sym{a, look}.r("head", -18, 19, 9).r("neck", -25, 9, 4);
        Pose twitch = stance(0.002f, 0.3f);
        clawAt(twitch, {-0.20f, 0.43f, 0.22f}, 48);
        c.keys = {{0, p0, 0.3f}, {0.32f, in, 0.5f}, {0.42f, look, 0.2f}, {0.62f, look, 0.7f}, {0.72f, twitch, 0.3f}, {0.88f, p0, 0.5f}};
    }
    {
        Clip& c = a.clip("run", 12, 16, true);
        c.travel = {0, 0, 3.2f};
        Gait g;
        g.hipX = 0.085f;
        g.ankle = GY;
        g.stride = 0.21f;
        g.lift = 0.17f;
        g.yawOut = 10;
        g.kneeOut = 10;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = cos(2 * PI * t);
            float bob = -0.065f + 0.035f * cos(4 * PI * (t - 0.3f));
            s.t("root", 0, bob, 0);
            s.r("pelvis", 13, -10 * sw, 4 * sin(2 * PI * t));
            s.r("spine", 22, 3 * sw, 0);
            s.r("chest", 24, 12 * sw, -3 * sin(2 * PI * t));
            s.r("neck", -35, -8 * sw, 0);
            s.r("head", -17, -4 * sw, 0);
            runLegs(a, p, t, g);
            grip(p, {0.22f, 0.52f + bob + 0.05f * sw, 0.15f - 0.18f * sw}, {0.2f, 0.1f, 1}, {1, -0.4f, 0}, {1, 0, 0.2f});
            clawAt(p, {-0.21f, 0.50f + bob - 0.04f * sw, 0.15f + 0.21f * sw}, 28 - 12 * sw);
            c.keys.push_back({t, p});
        }
    }
    {
        Clip& c = a.clip("attack", 12, 22, false, 6);
        Pose p0 = stance(0, 0);
        Pose draw = stance(0.035f, 0);
        {
            Sym s{a, draw};
            s.r("pelvis", 7, 24, 0).r("chest", 10, 25, -5).r("head", -10, -25, 0);
            grip(draw, {0.24f, 0.61f, -0.12f}, {0.15f, 0.1f, -1}, {0, 1, 0.2f}, {0.2f, 0, 1});
            clawAt(draw, {-0.23f, 0.50f, 0.27f}, 5);
        }
        Pose stab = stance(0.055f, 0);
        {
            Sym s{a, stab};
            s.t("root", 0, -0.10f, 0.08f).r("pelvis", 16, -15, 0).r("spine", 25, -8, 0).r("chest", 28, -18, 5).r("head", -22, 12, 0);
            foot(a, stab, -1, {-0.12f, GY, 0.20f}, -10, 0, 12);
            foot(a, stab, 1, {0.12f, GY, -0.13f}, 18, 0, 12);
            grip(stab, {0.09f, 0.48f, 0.43f}, {0, -0.12f, 1}, {1, 0, 0}, {1, 0, 0});
            clawAt(stab, {-0.24f, 0.46f, -0.02f}, 38);
        }
        Pose follow = stab;
        grip(follow, {0.06f, 0.46f, 0.48f}, {-0.1f, -0.2f, 1}, {1, 0, 0}, {1, 0, 0});
        c.keys = {{0, p0}, {3.f / 11, draw, 0.5f}, {4.5f / 11, draw, 1, 2.8f}, {6.f / 11, stab, 0, 0.8f}, {7.f / 11, follow, 0.5f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("cast", 12, 16, false, 7);
        Pose p0 = stance(0, 0);
        Pose gather = stance(0.07f, 0);
        grip(gather, {0.18f, 0.42f, 0.04f}, {0.2f, -0.5f, 1}, {1, 0, 0}, {1, 0, 0.2f});
        clawAt(gather, {-0.16f, 0.43f, 0.16f}, 55);
        Pose snarl = stance(-0.025f, 0);
        {
            Sym s{a, snarl};
            s.r("chest", -5, 0, 0).r("neck", -20, 0, 0).r("head", -5, 0, 0);
            grip(snarl, {0.36f, 0.67f, 0.12f}, {0.6f, 0.25f, 1}, {0, 1, 0}, {0, 0.3f, 1});
            clawAt(snarl, {-0.36f, 0.65f, 0.18f}, -10);
            snarl.glow = 2.5f;
        }
        c.keys = {{0, p0}, {4.f / 11, gather, 0.7f, 1.7f}, {7.f / 11, snarl, 0}, {9.f / 11, snarl, 0.5f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("death", 14, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0.02f, 0);
        {
            Sym s{a, hit};
            s.r("chest", -8, 14, 8).r("head", -30, 18, 12);
            grip(hit, {0.29f, 0.55f, -0.05f}, {0.5f, 0.2f, -1}, {0, 1, 0}, {0, 0, 1});
            clawAt(hit, {-0.30f, 0.52f, 0.02f}, 0);
        }
        Pose knees = a.pose();
        {
            Sym s{a, knees};
            s.t("root", 0, -0.27f, 0.04f).r("pelvis", 18, 8, 0).r("spine", 24, 0, 0).r("chest", 25, 0, 7).r("head", 5, 0, 12);
            foot(a, knees, 1, {0.10f, 0.12f, -0.17f}, 15, 42, 8);
            foot(a, knees, -1, {-0.10f, 0.12f, -0.12f}, -10, 42, 8);
            settle(a, knees, {{"shin_r", 0.045f}, {"shin_l", 0.045f}});
            grip(knees, {0.22f, 0.20f, 0.20f}, {0.2f, 0, 1}, {1, 0, 0}, {1, 0, 0});
            clawAt(knees, {-0.19f, 0.20f, 0.20f}, 25);
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.03f, 0, -0.28f).r("root", 82, 8, 0).r("spine", 8, 0, 3).r("chest", 8, 0, 0).r("head", -5, 25, 15);
            s.rs("thigh", 1, -5, 0, 10).rs("shin", 1, 25).rs("foot", 1, 65);
            s.rs("thigh", -1, 4, 0, 8).rs("shin", -1, 15).rs("foot", -1, 68);
            settle(a, down, {{"pelvis", 0.075f}, {"chest", 0.085f}, {"neck", 0.07f}, {"shin_r", 0.045f}, {"shin_l", 0.045f}});
            v3 hr = jointPos(a, down, "arm_r") + v3(0.12f, 0, 0.1f);
            grip(down, {hr.x, 0.055f, hr.z}, {0.5f, 0, 1}, {0, 1, 0}, {0, 1, 0});
            v3 hl = jointPos(a, down, "arm_l") - v3(0.10f, 0, 0);
            clawAt(down, {hl.x, 0.065f, hl.z}, 35);
            down.glow = 0.15f;
        }
        Pose bounce = down;
        Sym{a, bounce}.t("root", 0.03f, 0.035f, -0.28f).r("root", 78, 8, 0);
        c.keys = {{0, p0}, {2.f / 13, hit, 0.4f}, {5.f / 13, knees, 0.3f, 1.4f}, {8.f / 13, down, 0, 1.4f}, {9.5f / 13, bounce, 0.5f}, {11.f / 13, down, 0.6f}, {1, down, 1}};
    }
}
FORGE_ASSET("neutral_imp", build);
