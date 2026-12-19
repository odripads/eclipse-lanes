// neutral_shaman - Hollow Shaman. A bent, masked swamp caster in layered rust rags,
// wearing bone beads and carrying a gnarled gourd staff with three trailing feathers.
#include "kit_casters.h"
#include "kit_fighters.h"
using namespace kit;
using namespace casters;

namespace {
struct Mats {
    int skin, cloth, lining, moss, mask, paint, bone, wood, gourd, glow, dark, team;
};
constexpr float GY = 0.088f;

D skinPart(float d, v3 p, const Mats& m, uint32_t seed) {
    D r{d, m.skin};
    if (fbm(p * 19.f, 2, seed) > 0.30f) r.m = m.lining;
    return r;
}
D torso(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.055f, 0), {0.135f, 0.15f, 0.09f});
    d = smin(d, ellipsoid(p - v3(0, 0.16f, -0.055f), {0.15f, 0.085f, 0.09f}), 0.045f);
    d = smin(d, capsule(q, {0.02f, 0.19f, -0.025f}, {0.13f, 0.13f, -0.02f}, 0.037f), 0.025f);
    float ribs = sin((p.y + fabs(p.x) * 0.32f) * 128.f);
    d += 0.003f * smoothstep(0.35f, 0.9f, ribs) * smoothstep(0.025f, 0.07f, fabs(p.x));
    D r = skinPart(d, p, m, 11u);
    for (int i = 0; i < 7; i++) {
        float u = i / 6.f;
        float x = mixf(-0.105f, 0.105f, u);
        float y = 0.15f - 0.12f * sin(u * PI);
        float z = 0.086f + 0.015f * sin(u * PI);
        r = U(r, ellipsoid(p - v3(x, y, z), {0.012f, 0.018f, 0.010f}), m.bone);
    }
    return r;
}
D waist(v3 p, const Mats& m) {
    return skinPart(ellipsoid(p - v3(0, 0.06f, 0), {0.105f, 0.13f, 0.075f}), p, m, 17u);
}
D mantle(v3 p, const Mats& m) {
    v3 q = p - v3(0, 0.095f, -0.02f);
    float shell = fabs(ellipsoid(q, {0.19f, 0.115f, 0.125f})) - 0.008f;
    float hem = -0.025f + 0.022f * sin(atan2(p.x, p.z) * 7.f) + 0.012f * sin(atan2(p.x, p.z) * 13.f);
    float d = std::max(shell, std::max(hem - p.y, p.y - 0.21f));
    d = std::max(d, -(length(v2(p.x, p.z - 0.01f)) - 0.06f));
    D r{d, m.cloth};
    if (p.z < -0.035f || p.y < 0.015f) r.m = m.moss;
    return r;
}
D hood(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.045f, -0.025f), {0.125f, 0.155f, 0.115f});
    d = std::max(d, -(ellipsoid(p - v3(0, 0.035f, 0.07f), {0.09f, 0.125f, 0.085f})));
    return {d, m.lining};
}
D mask(v3 p, const Mats& m) {
    static const v2 outline[] = {{0, 0.235f}, {0.088f, 0.19f}, {0.112f, 0.075f}, {0.078f, -0.085f},
                                 {0, -0.18f}, {-0.078f, -0.085f}, {-0.112f, 0.075f}, {-0.088f, 0.19f}};
    float d2 = poly2(v2(p.x, p.y), outline, 8);
    float zc = 0.095f - 0.9f * p.x * p.x + 0.06f * p.y;
    float d = extrude(d2 + 0.004f, p.z - zc, 0.019f) - 0.004f;
    D r{d, m.mask};
    if (d2 > -0.014f) r.m = m.bone;
    v3 q = mirrorX(p);
    r = Carve(r, ellipsoid(q - v3(0.047f, 0.066f, zc + 0.012f), {0.026f, 0.015f, 0.035f}), m.dark);
    r = Carve(r, rbox(p - v3(0, -0.09f, 0.115f), {0.009f, 0.035f, 0.025f}, 0.004f), m.dark);
    float nose = kitf::rcone3(p, {0, 0.09f, 0.105f}, {0, 0.015f, 0.158f}, {0, -0.065f, 0.13f}, 0.021f, 0.025f, 0.009f);
    r = U(r, nose, m.paint);
    for (int side : {-1, 1}) {
        float stripe = capsule(p, {side * 0.072f, 0.155f, 0.096f}, {side * 0.055f, -0.035f, 0.115f}, 0.005f);
        r = Paint(r, stripe, m.paint);
        r = U(r, rcone(p, {side * 0.055f, 0.205f, 0.045f}, {side * 0.10f, 0.29f, 0.005f}, 0.018f, 0.002f), m.bone);
    }
    for (int i = 0; i < 3; i++) r = U(r, sphere(p - v3(0, 0.14f - i * 0.035f, 0.13f), 0.006f), m.glow);
    return r;
}
D sleeve(v3 p, const Mats& m) {
    bool inner = false;
    float d = bellSleeve(p, 0.25f, 0.047f, 0.09f, 0.006f, 0.025f, &inner, 0.018f);
    D r{d, inner ? m.lining : m.cloth};
    if (!inner && p.y < -0.24f) r.m = m.moss;
    r = U(r, rcone(p, {0, -0.12f, 0}, {0, -0.25f, 0}, 0.029f, 0.024f), m.skin);
    return r;
}
D teamBand(v3 p, const Mats& m) {
    float rr = length(v2(p.x, p.z));
    float band = std::max(fabs(p.y + 0.12f + p.x * 0.25f) - 0.018f, fabs(rr - 0.043f) - 0.006f);
    float tail = rbox(rot(p - v3(0.035f, -0.17f, 0), v3(0, 0, -15)), {0.004f, 0.045f, 0.012f}, 0.002f);
    return {std::min(band, tail), m.team};
}
D staff(v3 p, const Mats& m) {
    D r{shaft(p, -0.60f, 0.66f, 0.017f, 0.023f, 0.008f, 2.1f), m.wood};
    r = U(r, wrap(p, -0.12f, 0.12f, 0.022f), m.lining);
    for (float y : {-0.55f, 0.48f, 0.62f}) r = U(r, band(p, y, 0.029f, 0.009f), m.bone);
    float lower = ellipsoid(p - v3(0, 0.735f, 0), {0.09f, 0.115f, 0.082f});
    float upper = ellipsoid(p - v3(0, 0.875f, -0.005f), {0.052f, 0.065f, 0.05f});
    float g = smin(lower, upper, 0.025f);
    D gr{g, m.gourd};
    float groove = fabs(sin(atan2(p.z, p.x) * 7.f + p.y * 3.f));
    gr.d += 0.0025f * smoothstep(0.25f, 0.8f, groove);
    if (p.y > 0.91f) gr.m = m.wood;
    r = U(r, gr);
    for (int i = 0; i < 3; i++) {
        float ang = -0.65f + i * 0.65f;
        v3 at{0.07f * sin(ang), 0.74f + 0.025f * (i == 1), 0.074f * cos(ang)};
        r = Carve(r, ellipsoid(p - at, {0.014f, 0.021f, 0.016f}), m.glow);
    }
    r = U(r, rcone(p, {-0.075f, 0.62f, 0}, {-0.12f, 0.84f, -0.015f}, 0.015f, 0.005f), m.wood);
    r = U(r, rcone(p, {0.075f, 0.62f, 0}, {0.12f, 0.84f, -0.015f}, 0.015f, 0.005f), m.wood);
    return r;
}
D feather(v3 p, const Mats& m, int variant) {
    float u = sat(-p.y / 0.27f);
    float w = 0.032f * sin(u * PI) * (1.f + 0.15f * sin(u * 29.f + variant));
    float d2 = std::max(fabs(p.x + 0.018f * sin(u * 2.4f)) - w, std::max(p.y, -0.27f - p.y));
    float d = extrude(d2 + 0.002f, p.z - 0.012f * sin(u * 4.f), 0.004f) - 0.002f;
    D r{d, variant == 1 ? m.paint : m.bone};
    if (p.x > 0.005f) r.m = m.cloth;
    r = U(r, capsule(p, {0, 0.015f, 0.005f}, {-0.018f * sin(2.4f), -0.275f, 0.005f}, 0.003f), m.wood);
    return r;
}
D footPart(v3 p, const Mats& m) {
    D r{slipper(p, 0.3f), m.lining};
    if (p.y > 0.02f) r.m = m.cloth;
    return r;
}
}

static void build(Asset& a) {
    a.cell = 192;
    a.cols = 19;
    a.ppm = 51.6923f;
    a.anchor = {96, 129.2308f};
    a.worldHeight = 65;
    a.lineDepth = 0.05f;
    a.modelHeight = 1.5f;
    a.triBudget = 4000;
    a.texSize = 1024;
    a.meshVoxel = 0.0037f;
    a.meshErr = 0.05f;
    a.aoRadius = 0.09f;
    a.teamColor = rgb(0xa88b62);

    Mats m;
    m.skin = a.mat(skinTone(rgb(0x776449), rgb(0x4c4433)));
    m.cloth = a.mat(robe(rgb(0x593826), rgb(0x30291f)));
    m.lining = a.mat(robe(rgb(0x37372b), rgb(0x242a22)));
    Material moss = robe(rgb(0x4c5b32), rgb(0x303d28));
    moss.top = rgb(0x788049);
    moss.topAmt = 0.16f;
    m.moss = a.mat(moss);
    Material mk = stone(rgb(0xc0a576), rgb(0x84704e));
    mk.vary = 0.28f;
    mk.grain = 0.05f;
    m.mask = a.mat(mk);
    m.paint = a.mat(leather(rgb(0x67402a)));
    m.bone = a.mat(skin(rgb(0xc8b58b), rgb(0x887859)));
    m.wood = a.mat(leather(rgb(0x493621)));
    Material gd = skin(rgb(0xa16b32), rgb(0x624824));
    gd.vary = 0.38f;
    gd.spec = 0.1f;
    m.gourd = a.mat(gd);
    m.glow = a.mat(glow(rgb(0xf2b94e), 1.8f, 0.65f, true));
    m.dark = a.mat(flat(rgb(0x151810)));
    Material tm = cloth(rgb(0xd2d2d2), rgb(0x929292));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.808f;
    b.spine = 0.14f;
    b.chest = 0.18f;
    b.neck = 0.14f;
    b.head = 0.06f;
    b.clavX = 0.06f;
    b.clavY = 0.16f;
    b.shoulder = 0.13f;
    b.upper = 0.26f;
    b.fore = 0.25f;
    b.hipX = 0.09f;
    b.hipY = -0.04f;
    b.thigh = 0.34f;
    b.shin = 0.34f;
    b.armOut = 13;
    humanoid(a, b);
    a.bone("staff", "hand_r", {0, -FIST, 0}, {90, 0, 0});
    a.bone("spirit", "hand_l", {0, -0.09f, 0.04f});
    for (int i = 0; i < 3; i++) {
        std::string bn = "feather" + std::to_string(i);
        int fb = a.bone(bn, "staff", {(i - 1) * 0.065f, 0.64f - 0.02f * (i == 1), -0.025f}, {8.f + i * 5.f, 0, (i - 1) * 12.f});
        Bone& B = a.bones[fb];
        B.dyn = true;
        B.tip = {0, -0.27f, 0};
        B.stiff = 65;
        B.damp = 6;
        B.grav = 3;
        B.drag = 1.8f;
        B.maxAngle = 55;
    }

    a.part("waist", "spine", {-0.13f, -0.08f, -0.10f}, {0.13f, 0.21f, 0.11f}, [=](v3 p) { return waist(p, m); }, 0, 0.035f);
    a.part("torso", "chest", {-0.19f, -0.11f, -0.17f}, {0.19f, 0.28f, 0.14f}, [=](v3 p) { return torso(p, m); }, 0, 0.035f);
    a.part("mantle", "chest", {-0.22f, -0.06f, -0.18f}, {0.22f, 0.23f, 0.16f}, [=](v3 p) { return mantle(p, m); }, 2);
    a.part("hood", "head", {-0.15f, -0.13f, -0.17f}, {0.15f, 0.23f, 0.15f}, [=](v3 p) { return hood(p, m); }, 1);
    a.part("mask", "head", {-0.17f, -0.23f, 0.0f}, {0.17f, 0.35f, 0.23f}, [=](v3 p) { return mask(p, m); }, 2).voxel = 0.0022f;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("upper" + x, "arm" + x, {-0.065f, -0.30f, -0.065f}, {0.065f, 0.07f, 0.065f}, [=](v3 p) {
            float d = rcone(p, {0, 0.02f, 0}, {0, -0.26f, 0}, 0.043f, 0.027f);
            d = smin(d, ellipsoid(p - v3(0, -0.09f, 0.015f), {0.044f, 0.09f, 0.041f}), 0.018f);
            return skinPart(d, p, m, s > 0 ? 23u : 29u);
        }, 0, 0.02f);
        a.part("sleeve" + x, "fore" + x, {-0.11f, -0.31f, -0.12f}, {0.11f, 0.08f, 0.10f}, [=](v3 p) { return sleeve(mir(p), m); }, 1);
        a.part("hand" + x, "hand" + x, {-0.05f, -0.15f, -0.06f}, {0.05f, 0.025f, 0.075f}, [=](v3 p) {
            return D{s > 0 ? fist(p, 0.85f) : openHand(p, 0.45f, 8, 0.85f), m.skin};
        }, 1);
        a.part("shin" + x, "shin" + x, {-0.055f, -0.38f, -0.055f}, {0.055f, 0.05f, 0.06f}, [=](v3 p) {
            return D{rcone(p, {0, -0.12f, 0}, {0, -0.34f, 0}, 0.037f, 0.03f), m.skin};
        }, 0, 0.02f);
        a.part("foot" + x, "foot" + x, {-0.08f, -0.12f, -0.10f}, {0.08f, 0.14f, 0.26f}, [=](v3 p) { return footPart(mir(p), m); }, 1);
    }
    a.part("arm_team", "arm_l", {-0.065f, -0.23f, -0.065f}, {0.065f, -0.07f, 0.065f}, [=](v3 p) { return teamBand(v3(-p.x, p.y, p.z), m); }, 2).team = true;
    a.part("staff", "staff", {-0.15f, -0.64f, -0.12f}, {0.15f, 0.96f, 0.12f}, [=](v3 p) { return staff(p, m); }, 3).voxel = 0.0025f;
    a.part("spirit", "spirit", {-0.04f, -0.04f, -0.04f}, {0.04f, 0.06f, 0.04f}, [=](v3 p) {
        return D{crystal(p + v3(0, 0.025f, 0), 0.026f, 0.045f, 0.025f), m.glow};
    }, 4).tag = "magic";
    for (int i = 0; i < 3; i++) {
        std::string bn = "feather" + std::to_string(i);
        a.part(bn, bn, {-0.07f, -0.30f, -0.04f}, {0.07f, 0.03f, 0.05f}, [=](v3 p) { return feather(p, m, i); }, 2).voxel = 0.002f;
    }
    Flare F;
    F.name = "rag";
    F.parent = "pelvis";
    F.c = {0, 0.02f, 0};
    F.len = 0.58f;
    F.r0 = 0.13f;
    F.r1 = 0.28f;
    F.depth = 0.82f;
    F.flare = 1.1f;
    F.folds = 14;
    F.foldAmp = 0.014f;
    F.outer = m.cloth;
    F.lining = m.lining;
    F.hem = m.moss;
    F.trim = 0.06f;
    F.hemRise = [](float ang) { return 0.048f * sin(ang * 7.f) + 0.026f * sin(ang * 13.f + 0.7f); };
    F.stiff = 70;
    F.damp = 7;
    F.voxel = 0.004f;
    std::vector<int> panels = addFlare(a, F);
    for (size_t i = 0; i < panels.size(); i++) {
        Part& P = a.parts[a.parts.size() - panels.size() + i];
        P.lo -= v3(0.02f, 0.09f, 0.02f);
        P.hi += v3(0.02f, 0.09f, 0.02f);
    }
    SkirtCollide collide;
    collide.F = F;
    collide.parent = a.boneIndex("pelvis");
    collide.bones = panels;
    collide.legs(a, -0.18f);
    collide.margin = 0.012f;
    a.rig = [collide](Pose& p) { collide.apply(p); };

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.045f - crouch, 0);
        s.r("pelvis", 8, 6, 0);
        s.r("spine", 15 + breath, 0, 0);
        s.r("chest", 22 - breath * 3, 4, 0);
        s.r("neck", -29 + breath * 2, -3, 0);
        s.r("head", -10 + breath, -6, 0);
        foot(a, p, 1, {0.12f, GY, -0.07f}, 13, 0, 8);
        foot(a, p, -1, {-0.12f, GY, 0.09f}, -10, 0, 8);
        fistAt(a, p, 1, {0.27f, 0.69f - crouch + breath * 0.008f, 0.16f}, {0.08f, 1, 0.08f}, {1, 0, 0.2f});
        palm(a, p, -1, {0.1f, -0.7f, 0.6f}, {0, -1, 0.2f});
        ik(a, p, "arm_l", "fore_l", "hand_l", {-0.22f, 0.63f - crouch, 0.18f}, -1, {1, 0, -0.2f});
        p.glow = 0.9f + 0.35f * breath;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 9, true);
        c.hide = {"magic"};
        c.fx = [&a](float, Pose& p) { place(a, p, "spirit", Xf{m3{}, v3(0, 0.65f, 0)}); };
        Pose p0 = stance(0, 0);
        Pose in = stance(0.012f, 1);
        Pose listen = in;
        Sym{a, listen}.r("head", -15, 15, 9).r("neck", -26, 8, 0);
        c.keys = {{0, p0, 0.4f}, {0.35f, in, 0.5f}, {0.52f, listen, 0.3f}, {0.72f, listen, 0.6f}, {0.88f, p0, 0.5f}};
    }
    {
        Clip& c = a.clip("run", 12, 14, true);
        c.hide = {"magic"};
        c.fx = [&a](float, Pose& p) { place(a, p, "spirit", Xf{m3{}, v3(0, 0.65f, 0)}); };
        c.travel = {0, 0, 2.8f};
        Stride S;
        S.len = 0.20f;
        S.lift = 0.15f;
        S.ankle = GY;
        S.width = 0.09f;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = cos(2 * PI * t);
            float bob = -0.065f + 0.035f * cos(4 * PI * (t - 0.3f));
            s.t("root", 0, bob, 0);
            s.r("pelvis", 12, -8 * sw, 3 * sin(2 * PI * t));
            s.r("spine", 20, 3 * sw, 0);
            s.r("chest", 24, 9 * sw, -3 * sin(2 * PI * t));
            s.r("neck", -34, -6 * sw, 0);
            s.r("head", -12, -3 * sw, 0);
            robeLegs(a, p, t, S);
            fistAt(a, p, 1, {0.28f, 0.75f + bob + 0.035f * sw, 0.16f - 0.10f * sw}, {0.15f, 1, 0.12f}, {1, 0, 0.2f});
            ik(a, p, "arm_l", "fore_l", "hand_l", {-0.23f, 0.67f + bob - 0.04f * sw, 0.16f + 0.18f * sw}, -1, {1, 0, -0.2f});
            palm(a, p, -1, {0, -0.5f, 0.8f}, {0, -1, 0.3f});
            c.keys.push_back({t, p});
        }
    }
    {
        Clip& c = a.clip("attack", 14, 18, false, 7);
        Pose p0 = stance(0, 0);
        Pose draw = stance(0.04f, 0);
        {
            Sym s{a, draw};
            s.r("chest", 10, -12, 0).r("neck", -22, 0, 0).r("head", -18, 0, 0);
            ik(a, draw, "arm_l", "fore_l", "hand_l", {-0.065f, 1.03f, 0.17f}, -1, {1, 0, -0.5f});
            palm(a, draw, -1, {0, 0.2f, 1}, {0, 0.6f, -0.3f});
            draw.glow = 1.8f;
        }
        Pose spit = stance(0.025f, 0);
        {
            Sym s{a, spit};
            s.t("root", 0, -0.075f, 0.07f).r("chest", 29, 8, 0).r("neck", -38, 0, 0).r("head", -4, 0, 0);
            ik(a, spit, "arm_l", "fore_l", "hand_l", {-0.12f, 0.99f, 0.48f}, -1, {1, 0, 0});
            palm(a, spit, -1, {0, 0, 1}, {0, 0.2f, 1});
            spit.pos[a.boneIndex("spirit")] = {0, -0.02f, 0.42f};
            spit.glow = 3.f;
        }
        Pose follow = spit;
        Sym{a, follow}.r("head", 4, 0, 0).r("chest", 24, 10, 0);
        follow.pos[a.boneIndex("spirit")] = {0, 0, 0.55f};
        follow.glow = 1.4f;
        Pose end = stance(0, 0);
        end.pos[a.boneIndex("spirit")] = {0, 0, 0.55f};
        c.keys = {{0, p0}, {4.f / 13, draw, 0.5f}, {5.5f / 13, draw, 1, 2.6f}, {7.f / 13, spit, 0}, {9.f / 13, follow, 0.5f}, {1, end, 1}};
    }
    {
        Clip& c = a.clip("cast", 16, 15, false, 8);
        Pose p0 = stance(0, 0);
        Pose gather = stance(0.065f, 0);
        {
            Sym s{a, gather};
            s.r("chest", 28, 0, 0).r("head", -15, 0, 0);
            ik(a, gather, "arm_l", "fore_l", "hand_l", {-0.13f, 0.67f, 0.27f}, -1, {1, 0, -0.3f});
            palm(a, gather, -1, {0, 1, 0.2f}, {0, 0.1f, 1});
            fistAt(a, gather, 1, {0.29f, 0.79f, 0.17f}, {0.08f, 1, 0.06f}, {1, 0, 0.2f});
            gather.glow = 1.5f;
        }
        Pose heal = stance(-0.025f, 1);
        {
            Sym s{a, heal};
            s.r("chest", -4, 0, 0).r("neck", -18, 0, 0).r("head", -20, 0, 0);
            fistAt(a, heal, 1, {0.31f, 0.91f, 0.17f}, {0.03f, 1, 0.02f}, {1, 0, 0.2f});
            ik(a, heal, "arm_l", "fore_l", "hand_l", {-0.25f, 1.08f, 0.28f}, -1, {0, 0.3f, 1});
            palm(a, heal, -1, {0, 1, 0.1f}, {0, 0.2f, 1});
            heal.pos[a.boneIndex("spirit")] = {0, 0.22f, 0.03f};
            heal.glow = 3.2f;
        }
        Pose release = heal;
        Sym{a, release}.r("head", -8, 0, 0);
        release.pos[a.boneIndex("spirit")] = {0, 0.38f, 0.03f};
        release.glow = 1.8f;
        Pose end = stance(0, 0);
        end.pos[a.boneIndex("spirit")] = {0, 0.38f, 0.03f};
        c.keys = {{0, p0}, {4.f / 15, gather, 0.7f, 1.5f}, {7.f / 15, heal, 0.3f, 1.8f}, {8.f / 15, release, 0}, {11.f / 15, heal, 0.4f}, {1, end, 1}};
    }
    {
        Clip& c = a.clip("death", 16, 13, false);
        c.hide = {"magic"};
        c.fx = [&a](float, Pose& p) { place(a, p, "spirit", Xf{m3{}, v3(0, 0.65f, 0)}); };
        Pose p0 = stance(0, 0);
        Pose hit = stance(0.02f, 0);
        Sym{a, hit}.r("chest", -8, 12, 8).r("head", -28, 15, 10);
        Pose kneel = a.pose();
        {
            Sym s{a, kneel};
            s.t("root", 0, -0.36f, 0.06f).r("pelvis", 16, 5, 0).r("spine", 24, 0, 0).r("chest", 28, 0, 7).r("head", 5, 0, 12);
            foot(a, kneel, 1, {0.12f, 0.16f, -0.22f}, 12, 40, 7);
            foot(a, kneel, -1, {-0.12f, 0.16f, -0.16f}, -10, 40, 7);
            kitf::settle(a, kneel, {{"shin_r", 0.06f}, {"shin_l", 0.06f}});
            fistAt(a, kneel, 1, {0.27f, 0.20f, 0.23f}, {0.3f, 0.1f, 1}, {1, 0, 0});
            ik(a, kneel, "arm_l", "fore_l", "hand_l", {-0.21f, 0.23f, 0.23f}, -1, {1, 0, 0});
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.04f, 0, -0.38f).r("root", 82, 8, 0).r("spine", 8, 0, 4).r("chest", 8, 0, 0).r("head", -5, 25, 15);
            s.both("thigh", 0, 0, 8).both("shin", 22).both("foot", 65);
            kitf::settle(a, down, {{"pelvis", 0.10f}, {"chest", 0.12f}, {"neck", 0.09f}, {"head", 0.13f}, {"shin_r", 0.06f}, {"shin_l", 0.06f}});
            for (size_t i = 0; i < F.at.size(); i++) orient(a, down, "rag" + std::to_string(i), rotY(F.at[i]) * rotX(82));
            fistAt(a, down, 1, {0.43f, 0.13f, 0.25f}, {1, 0.02f, 0.35f}, {0, 1, 0});
            ik(a, down, "arm_l", "fore_l", "hand_l", {-0.31f, 0.10f, 0.20f}, -1, {0, 1, 0});
            palm(a, down, -1, {0, 1, 0}, {0, 0, 1});
            down.glow = 0.1f;
        }
        Pose tip = kit::lerp(kneel, down, 0.5f);
        kitf::settle(a, tip, {{"hand_r", 0.12f}, {"hand_l", 0.10f}, {"shin_r", 0.07f}, {"shin_l", 0.07f}});
        for (size_t i = 0; i < F.at.size(); i++) orient(a, tip, "rag" + std::to_string(i), rotY(F.at[i]) * rotX(70));
        c.keys = {{0, p0}, {2.f / 15, hit, 0.4f}, {5.f / 15, kneel, 0.4f, 1.3f}, {7.5f / 15, tip, 0.2f, 1.4f}, {10.f / 15, down, 0, 1.4f}, {12.f / 15, down, 0.6f}, {1, down, 1}};
    }
}
FORGE_ASSET("neutral_shaman", build);
