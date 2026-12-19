// creep_dawn_melee - Dawn footman. A clean, sun-bright soldier: a polished brass kettle helm with a
// nasal and cheek guards, chain mail under a long team tabard, a round shield with a brass sun on the
// team field, and a spear held low over the shield's rim. Palette: brass, bright steel, tan leather.
// Team accent: the tabard (body and skirt panels) and the shield's field.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int skin, eye, mail, brass, steel, leather, dark, legs, wood, team;
};

// ------------------------------------------------------------------ head (head space, face toward +Z)
D head(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.075f, 0.0f), {0.066f, 0.08f, 0.078f});
    d = smin(d, ellipsoid(p - v3(0, 0.035f, 0.03f), {0.05f, 0.045f, 0.052f}), 0.03f);
    d = smin(d, rcone(p, {0, 0.088f, 0.07f}, {0, 0.064f, 0.084f}, 0.008f, 0.011f), 0.01f);
    d = smax(d, -ellipsoid(q - v3(0.027f, 0.083f, 0.075f), {0.016f, 0.008f, 0.012f}), 0.007f);
    D r{d, m.skin};
    r = Paint(r, ellipsoid(q - v3(0.027f, 0.082f, 0.067f), {0.012f, 0.006f, 0.016f}), m.eye);
    r = Paint(r, std::max(std::fabs(p.y - 0.032f) - 0.003f, std::max(std::fabs(p.x) - 0.016f, 0.06f - p.z)), m.dark);  // mouth
    return r;
}
// Brass kettle helm: a solid dome over the crown with a raised comb, a sloping brim at the brow, a short
// neck guard at the back and a nasal bar.
D helm(v3 p, const Mats& m) {
    v3 c = p - v3(0, 0.1f, -0.006f);
    float dome = ellipsoid(c, {0.074f, 0.072f, 0.084f});
    // the dome's lower edge: at the brow in front, lower over the nape
    float base = 0.096f + 0.35f * std::min(p.z, 0.f) * (p.z < 0 ? 1.f : 0.f);
    dome = std::max(dome, base - p.y);
    float r = length(v2(c.x, c.z * 0.92f));
    float yb = 0.1f - 0.16f * (r - 0.07f);
    float brim = std::max(std::fabs(p.y - yb) - 0.0055f, r - 0.122f);
    brim = std::max(brim, (0.06f + 0.35f * std::min(p.z, 0.f)) - p.y);  // keep the brim off the nape guard
    float d = smin(dome, brim, 0.008f);
    float comb = std::max(std::fabs(p.x) - 0.0065f, ellipsoid(c, {0.08f, 0.087f, 0.095f}));
    d = std::min(d, std::max(comb, base + 0.004f - p.y));
    D h{d, m.brass};
    // a steel band where the dome meets the brim
    h = Paint(h, std::fabs(p.y - base - 0.012f) - 0.006f, m.steel);
    h = U(h, rbox(p - v3(0, 0.079f, 0.083f), {0.0075f, 0.026f, 0.0055f}, 0.003f), m.steel);  // nasal
    return h;
}

// ------------------------------------------------------------------ torso
D hips(v3 p, const Mats& m) { return {ellipsoid(p - v3(0, -0.03f, -0.006f), {0.112f, 0.09f, 0.088f}), m.legs}; }
D waist(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.02f, 0.0f), {0.105f, 0.1f, 0.08f});
    return banded(D{d, m.mail}, p.y, 0.012f, m.dark);  // rows of mail
}
D chest(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.05f, -0.006f), {0.13f, 0.12f, 0.092f});
    d = smin(d, capsule(q, {0.03f, 0.13f, -0.01f}, {0.13f, 0.125f, -0.004f}, 0.042f), 0.04f);
    return banded(D{d, m.mail}, p.y, 0.012f, m.dark);
}
// Tabard over the torso (team): a sleeveless shell open at the sides under the arms
D tabardChest(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float o = ellipsoid(p - v3(0, 0.05f, -0.006f), {0.138f, 0.13f, 0.1f});
    o = smin(o, capsule(q, {0.03f, 0.135f, -0.01f}, {0.115f, 0.13f, -0.004f}, 0.048f), 0.04f);
    float shell = std::max(o, -(o + 0.009f));
    // open at the sides below the armpits
    shell = std::max(shell, -std::max(std::fabs(p.x) - 0.11f, p.y - 0.1f));
    shell = std::max(shell, std::fabs(p.z + 0.006f) * 0.f - 1.f);
    D r{shell, m.team};
    return r;
}
D tabardWaist(v3 p, const Mats& m) {
    float o = ellipsoid(p - v3(0, 0.02f, 0.0f), {0.113f, 0.12f, 0.088f});
    float shell = std::max(o, -(o + 0.009f));
    shell = std::max(shell, -std::max(std::fabs(p.x) - 0.09f, 0.f));
    return {shell, m.team};
}
// Tabard skirt panel (panel bone space: hinge at the belt, hanging -Y, outer face +Z; back mirrored)
D tabardSkirt(v3 p, bool back, const Mats& m) {
    Cloth c;
    c.w0 = 0.085f;
    c.w1 = 0.1f;
    c.len = back ? 0.34f : 0.32f;
    c.th = 0.006f;
    c.fold = 0.01f;
    c.nf = 2.f;
    c.wrap = 0.9f;
    c.cut = 0.f;
    c.seed = back ? 1.f : 0.f;
    ClothD cd = cloth(v3(p.x, p.y, back ? -p.z : p.z), c);
    return {cd.slab, m.team};
}
D belt(v3 p, const Mats& m) {
    float band = std::max(ellipsoid(p - v3(0, 0.03f, 0.0f), {0.128f, 0.2f, 0.104f}), std::fabs(p.y - 0.03f) - 0.017f);
    D d{band - 0.002f, m.leather};
    d = U(d, rbox(p - v3(0.0f, 0.03f, 0.104f), {0.02f, 0.017f, 0.006f}, 0.004f), m.brass);
    // a short sword hilt at the left hip
    d = U(d, rbox(rot(p - v3(-0.12f, 0.0f, 0.02f), v3(0, 0, 18)), {0.012f, 0.05f, 0.02f}, 0.006f), m.dark);
    d = U(d, length(p - v3(-0.11f, 0.06f, 0.025f)) - 0.012f, m.brass);
    return d;
}
// Small brass spaulders (pad space: the shoulder joint at the origin, +X outward)
D spaulder(v3 p, const Mats& m) {
    float o = ellipsoid(p - v3(0.01f, 0.006f, 0.0f), {0.07f, 0.06f, 0.07f});
    float d = std::max(o, (-0.03f + 0.3f * p.x) - p.y);
    d = std::max(d, -0.015f - p.x);
    D r{d, m.brass};
    r = Paint(r, std::fabs(p.y - 0.3f * p.x + 0.005f) - 0.003f, m.dark);
    return r;
}

// ------------------------------------------------------------------ limbs (right side; the left mirrors x)
D upperArm(v3 p, const Mats& m) { return banded(D{armUpper(p, 0.24f, 0.042f, 0.6f), m.mail}, p.y, 0.012f, m.dark); }
D forearm(v3 p, const Mats& m) {
    float d = armFore(p, 0.22f, 0.039f, 0.6f);
    D r{d, m.legs};
    float br = std::max(armFore(p, 0.22f, 0.045f, 0.5f) - 0.002f, std::max(-p.y - 0.2f, p.y + 0.07f));
    D b{br, m.leather};
    b = Paint(b, std::fabs(p.y + 0.135f) - 0.004f, m.brass);
    return U(r, b);
}
D glove(v3 p, const Mats& m) {
    D r{fist(p, 0.82f), m.leather};
    r = U(r, rcone(p, {0, 0.008f, 0}, {0, -0.03f, 0.002f}, 0.033f, 0.03f), m.dark);
    return r;
}
D thighPart(v3 p, const Mats& m) { return {legThigh(p, 0.33f, 0.062f, 0.7f), m.legs}; }
D shinPart(v3 p, const Mats& m) {
    float d = legShin(p, 0.32f, 0.052f, 0.7f);
    D r{d, m.legs};
    float boot = std::max(legShin(p, 0.32f, 0.058f, 0.5f) - 0.003f, p.y + 0.07f);
    D b{boot, m.leather};
    b = U(b, std::max(std::fabs(p.y + 0.08f) - 0.014f, legShin(p, 0.32f, 0.066f, 0.4f) - 0.003f), m.dark);  // turned cuff
    // brass knee cop
    b = U(b, std::max(ellipsoid(p - v3(0, -0.005f, 0.035f), {0.045f, 0.045f, 0.035f}), -(p.z - 0.02f)), m.brass);
    return U(r, b);
}
D bootFoot(v3 p, const Mats& m) {
    float heel = ellipsoid(p - v3(0, -0.03f, -0.008f), {0.038f, 0.042f, 0.05f});
    float toe = ellipsoid(p - v3(0, -0.042f, 0.075f), {0.034f, 0.026f, 0.07f});
    float d = smin(heel, toe, 0.035f);
    d = smax(d, -(p.y + 0.058f), 0.005f);
    D r{d, m.leather};
    if (p.y < -0.05f) r.m = m.dark;
    return r;
}

// ------------------------------------------------------------------ shield (shield bone space: the disc in the
// YZ plane, its face looking toward -X, away from the forearm)
const float SR = 0.22f;  // shield radius
// Height above the board's back plane (s) and the convex bulge of the face at radius r.
inline float shieldS(v3 p) { return -(p.x + 0.035f); }
inline float shieldBulge(float r) { return 0.02f * (1.f - (r * r) / (SR * SR)); }
D shieldField(v3 p, const Mats& m) {
    // the team field: a layer over the front of the board, inside the rim
    float r = length(v2(p.y, p.z));
    float h = shieldS(p) - shieldBulge(r);
    return {std::max(std::fabs(h - 0.017f) - 0.008f, r - SR + 0.014f), m.team};
}
D shieldBoard(v3 p, const Mats& m) {
    float r = length(v2(p.y, p.z));
    float s = shieldS(p);
    float h = s - shieldBulge(r);
    D d{std::max(std::fabs(h - 0.0055f) - 0.0055f, r - SR), m.wood};  // the field covers its front
    // brass rim standing proud of the field
    d = U(d, length(v2((r - SR + 0.006f) * 0.8f, h - 0.012f)) - 0.016f, m.brass);
    // the sun: eight tapering rays rooted in the board and standing 6 mm proud of the field, round a boss
    float ang = std::atan2(p.z, p.y);
    float fr = std::fabs(std::fmod(ang / (2.f * PI) * 8.f + 64.5f, 1.f) - 0.5f);  // 0 on a ray's axis
    float len = 0.155f - 0.03f * (std::fmod(ang / (2.f * PI) * 8.f + 64.5f, 2.f) < 1.f ? 0.f : 1.f);  // long and short rays
    float rayW = 0.14f + 0.28f * (1.f - r / len);
    float ray = std::max(fr - rayW, r - len) * r * 0.785f;
    ray = std::max(ray, std::fabs(h - 0.019f) - 0.012f);
    d = U(d, std::max(ray, 0.045f - r), m.brass);
    d = U(d, std::max(std::fabs(r - 0.058f) - 0.009f, std::fabs(h - 0.019f) - 0.012f), m.brass);  // ring
    d = U(d, std::max(length(v3(h - 0.004f, p.y, p.z)) - 0.048f, -h), m.steel);                     // boss
    // a leather arm strap on the back
    d = U(d, std::max(std::fabs(p.y) - 0.022f, std::max(std::fabs(s + 0.007f) - 0.009f, std::fabs(p.z) - 0.11f)), m.leather);
    return d;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 176;
    a.ppm = 52;
    a.anchor = {88, 122};
    a.worldHeight = 56;
    a.lineDepth = 0.06f;
    a.modelHeight = 1.4f;
    a.triBudget = 3600;
    a.texSize = 1024;
    a.voxel = 0.003f;
    a.meshVoxel = 0.003f;
    a.meshErr = 0.06f;
    a.aoRadius = 0.09f;
    a.teamColor = rgb(0x1fb8ad);  // Dawn teal by default

    Mats m;
    m.skin = a.mat(skin(rgb(0xecc4a4), rgb(0xc8967a)));
    m.eye = a.mat(flat(rgb(0x2a2018)));
    Material ml = metal(rgb(0xb4b8c0), 26, 0.7f, 0.45f);
    ml.vary = 0.2f;
    m.mail = a.mat(ml);
    m.brass = a.mat(metal(rgb(0xd8a84c), 44, 0.95f, 0.65f));
    m.steel = a.mat(metal(rgb(0xd4d8e0), 60, 1.f, 0.7f));
    m.leather = a.mat(leather(rgb(0x9a6a40)));
    m.dark = a.mat(leather(rgb(0x5c3e28)));
    m.legs = a.mat(cloth(rgb(0x8c7a62), rgb(0x6a5a46)));
    Material wd = leather(rgb(0x8a5a32));
    wd.vary = 0.4f;
    wd.grain = 0.12f;
    m.wood = a.mat(wd);
    Material tm = cloth(rgb(0xdedede), rgb(0xa0a0a0));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.72f;
    b.spine = 0.11f;
    b.chest = 0.16f;
    b.neck = 0.17f;
    b.head = 0.05f;
    b.clavX = 0.058f;
    b.clavY = 0.13f;
    b.shoulder = 0.105f;
    b.upper = 0.24f;
    b.fore = 0.22f;
    b.hipX = 0.08f;
    b.hipY = -0.04f;
    b.thigh = 0.33f;
    b.shin = 0.32f;
    b.armOut = 10;
    humanoid(a, b);
    int padR = a.bone("pad_r", "clav_r", {0.105f, 0.01f, 0});
    int padL = a.bone("pad_l", "clav_l", {-0.105f, 0.01f, 0});
    a.bone("spear", "hand_r", {0, -0.07f, 0.f}, {135, 0, 0});
    a.bone("shield", "fore_l", {-0.04f, -0.12f, 0.f});
    int tf = a.bone("tab_f", "pelvis", {0, 0.0f, 0.1f});
    int tb = a.bone("tab_b", "pelvis", {0, 0.0f, -0.1f});
    for (int i : {tf, tb}) {
        Bone& bn = a.bones[i];
        bn.dyn = true;
        bn.tip = {0, -0.3f, 0};
        bn.stiff = 60;
        bn.damp = 6;
        bn.grav = 4;
        bn.drag = 1.8f;
        bn.maxAngle = 60;
    }

    const float K = 0.03f;
    a.part("hips", "pelvis", {-0.14f, -0.14f, -0.12f}, {0.14f, 0.07f, 0.11f}, [=](v3 p) { return hips(p, m); }, 0, K);
    a.part("waist", "spine", {-0.13f, -0.1f, -0.1f}, {0.13f, 0.14f, 0.1f}, [=](v3 p) { return waist(p, m); }, 0, K);
    a.part("chest", "chest", {-0.18f, -0.09f, -0.12f}, {0.18f, 0.2f, 0.11f}, [=](v3 p) { return chest(p, m); }, 0, K);
    a.part("neck", "neck", {-0.05f, -0.05f, -0.05f}, {0.05f, 0.1f, 0.05f},
           [=](v3 p) { return D{capsule(p, {0, -0.02f, 0}, {0, 0.06f, 0.008f}, 0.03f), m.skin}; }, 0, 0.015f);
    a.part("head", "head", {-0.08f, -0.03f, -0.09f}, {0.08f, 0.17f, 0.1f}, [=](v3 p) { return head(p, m); }, 0, 0.01f);
    a.part("helm", "head", {-0.13f, 0.02f, -0.14f}, {0.13f, 0.2f, 0.13f}, [=](v3 p) { return helm(p, m); }, 0, 0.006f);
    a.part("tabard_c", "chest", {-0.17f, -0.1f, -0.13f}, {0.17f, 0.21f, 0.12f}, [=](v3 p) { return tabardChest(p, m); }, 2).team = true;
    a.part("tabard_w", "spine", {-0.14f, -0.12f, -0.11f}, {0.14f, 0.15f, 0.11f}, [=](v3 p) { return tabardWaist(p, m); }, 2).team = true;
    a.part("skirt_f", "tab_f", {-0.12f, -0.36f, -0.06f}, {0.12f, 0.02f, 0.05f}, [=](v3 p) { return tabardSkirt(p, false, m); }, 2).team =
        true;
    a.part("skirt_b", "tab_b", {-0.12f, -0.38f, -0.05f}, {0.12f, 0.02f, 0.06f}, [=](v3 p) { return tabardSkirt(p, true, m); }, 2).team =
        true;
    a.part("belt", "pelvis", {-0.17f, -0.06f, -0.13f}, {0.15f, 0.09f, 0.13f}, [=](v3 p) { return belt(p, m); }, 3);
    a.part("pad_r", "pad_r", {-0.04f, -0.07f, -0.08f}, {0.09f, 0.08f, 0.08f}, [=](v3 p) { return spaulder(p, m); }, 3);
    a.part("pad_l", "pad_l", {-0.09f, -0.07f, -0.08f}, {0.04f, 0.08f, 0.08f}, [=](v3 p) { return spaulder(v3(-p.x, p.y, p.z), m); }, 3);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("upperarm" + x, "arm" + x, {-0.07f, -0.28f, -0.07f}, {0.08f, 0.07f, 0.07f}, [=](v3 p) { return upperArm(mir(p), m); }, 0,
               0.025f);
        a.part("forearm" + x, "fore" + x, {-0.07f, -0.25f, -0.07f}, {0.07f, 0.04f, 0.07f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("hand" + x, "hand" + x, {-0.06f, -0.13f, -0.06f}, {0.06f, 0.04f, 0.07f}, [=](v3 p) { return glove(mir(p), m); }, 1);
        a.part("thigh" + x, "thigh" + x, {-0.1f, -0.38f, -0.09f}, {0.1f, 0.07f, 0.1f}, [=](v3 p) { return thighPart(mir(p), m); }, 0, K);
        a.part("shin" + x, "shin" + x, {-0.08f, -0.36f, -0.08f}, {0.08f, 0.06f, 0.09f}, [=](v3 p) { return shinPart(mir(p), m); }, 0,
               0.02f);
        a.part("boot" + x, "foot" + x, {-0.05f, -0.07f, -0.07f}, {0.05f, 0.03f, 0.16f}, [=](v3 p) { return bootFoot(mir(p), m); }, 1);
    }
    Spear sp;
    sp.len = 1.55f;
    sp.r = 0.014f;
    sp.blade = 0.24f;
    sp.width = 0.045f;
    const float G = 0.62f;  // grip height above the butt
    a.part("spear", "spear", {-0.06f, -G - 0.04f, -0.04f}, {0.06f, sp.len - G + 0.02f, 0.04f},
           [=](v3 p) { return spearShape(p + v3(0, G, 0), sp, m.wood, m.steel, m.steel, m.leather); }, 4);
    a.part("shield", "shield", {-0.17f, -SR - 0.02f, -SR - 0.02f}, {0.0f, SR + 0.02f, SR + 0.02f},
           [=](v3 p) { return shieldBoard(p, m); }, 4);
    a.part("shield_field", "shield", {-0.1f, -SR, -SR}, {-0.02f, SR, SR}, [=](v3 p) { return shieldField(p, m); }, 4).team = true;

    int arm_l = a.boneIndex("arm_l"), arm_r = a.boneIndex("arm_r");
    int th_r = a.boneIndex("thigh_r"), th_l = a.boneIndex("thigh_l");
    a.rig = [=](Pose& P) {
        v3 r = P.rot[arm_l];
        P.rot[padL] = {clampf(r.x * 0.4f, -50, 20), 0, clampf(r.z * 0.45f, -40, 20)};
        v3 rr = P.rot[arm_r];
        P.rot[padR] = {clampf(rr.x * 0.4f, -50, 20), 0, clampf(rr.z * 0.45f, -20, 40)};
        float fwd = std::min(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[tf].x += std::min(0.f, fwd + 10.f) * 0.9f;
        float back = std::max(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[tb].x += std::max(0.f, back - 5.f) * 0.8f;
    };

    // ================================================================== animation
    // Spear hand: wrist at `at`, the shaft along `dir`, the palm turned toward `palm`. The shaft crosses
    // the fist diagonally (the spear bone's rest {135, 0, 0} leans the point 45 degrees from the thumb
    // toward the fingers), as a spear really lies in the palm: a straight wrist then holds the shaft 45
    // degrees off the forearm, and a shaft run along the forearm (the thrust) needs a 45 degree wrist
    // turn, never the square bend where the hand's euler angles lock and the spear spins between keys.
    auto spear = [&](Pose& p, v3 at, v3 dir, v3 hint, v3 palm) {
        ik(a, p, "arm_r", "fore_r", "hand_r", at, -1, normalize(hint));
        v3 d = normalize(dir);
        v3 e = normalize(at - jointPos(a, p, "fore_r"));
        v3 pp = normalize(palm - d * dot(palm, d));
        v3 x = normalize(cross(d, e) - pp * 0.35f);  // the palm faces -x
        v3 w = cross(x, d);                          // square to the shaft, toward the forearm's line
        const float c = 0.7071f;
        orient(a, p, "hand_r", m3{x, -(d * c + w * c), d * c - w * c});
    };
    // Shield arm: wrist at `at`, the forearm rolled so the shield's face looks along `face`. The shield is
    // strapped across the forearm, so its face is always square to it: keep the forearm across the body
    // (elbow out to the left, wrist toward the midline) whenever the shield should face forward.
    auto shield = [&](Pose& p, v3 at, v3 face, v3 hint) {
        ik(a, p, "arm_l", "fore_l", "hand_l", at, -1, normalize(hint));
        v3 y = normalize(jointPos(a, p, "fore_l") - at);  // the forearm's +Y runs from the wrist to the elbow
        v3 x = -normalize(face - y * dot(face, y));
        m3 r{x, y, cross(x, y)};
        orient(a, p, "fore_l", r);
        orient(a, p, "hand_l", r);
    };
    const v3 ELB_L{-1, -0.35f, -0.25f};   // shield elbow: out to the left and a little down
    const v3 ELB_R{0.5f, -0.45f, -1.f};   // spear elbow: back and down, tucked by the ribs
    const v3 PALM_IN{-1, 0.15f, 0};        // the spear palm faces in, toward the body
    // Guard: left foot forward, the shield across the chest, the spear underarm at the right hip with its
    // point raised past the shield's rim.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.04f - crouch, 0);
        s.r("pelvis", 4, 16, 0);
        s.r("spine", 4 + breath * 0.5f, -6, 0);
        s.r("chest", 4 - breath * 1.5f, -8, 0);
        s.r("neck", -4, -2, 0);
        s.r("head", -2 + breath, -2, 0);
        foot(a, p, -1, {-0.09f, 0.058f, 0.14f}, 8, 0, 8);
        foot(a, p, 1, {0.13f, 0.058f, -0.11f}, 40, 0, 10);
        float y = -crouch - breath * 0.004f;
        shield(p, {0.03f, 0.88f + y, 0.24f}, normalize(v3(-0.12f, 0.06f, 1.f)), ELB_L);
        spear(p, {0.17f, 0.8f + y, 0.1f}, v3(-0.07f, 0.3f, 1.f), ELB_R, PALM_IN);
        return p;
    };

    // idle: steady breathing behind the shield, a glance to either side
    {
        Clip& c = a.clip("idle", 16, 10, true);
        Pose p0 = stance(0, 0), p1 = stance(0.01f, 1.f), p2 = stance(0.004f, 0.4f);
        Sym{a, p1}.r("head", -2, 12, 0).r("neck", -4, 6, 0);
        Sym{a, p2}.r("head", 0, -10, 0).r("neck", -4, -6, 0);
        c.keys = {{0.f, p0}, {0.35f, p1}, {0.7f, p2}};
    }
    // run: a quick march-jog, the shield carried across the chest, the spear sloped forward
    {
        Clip& c = a.clip("run", 12, 16, true);
        c.travel = {0, 0, 3.4f};
        Gait g;
        g.hipX = 0.08f;
        g.ankle = 0.058f;
        g.stride = 0.24f;
        g.lift = 0.2f;
        g.yawOut = 5;
        g.kneeOut = 5;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = -0.035f + 0.035f * std::pow(0.5f + 0.5f * std::cos(4 * PI * (t - 0.28f)), 1.5f);
            s.t("root", 0, bob, 0);
            s.r("pelvis", 4, -8 * sw, 2 * std::sin(2 * PI * t));
            s.r("spine", 8, 3 * sw, 0);
            s.r("chest", 6, 8 * sw, 0);
            s.r("neck", -6, -5 * sw, 0);
            s.r("head", -4, -3 * sw, 0);
            runLegs(a, p, t, g);
            v3 o{0, bob, 0};
            shield(p, o + v3(0.01f, 0.9f + 0.015f * sw, 0.22f + 0.02f * sw), normalize(v3(-0.1f, 0.1f, 1.f)), ELB_L);
            spear(p, o + v3(0.19f, 0.84f - 0.02f * sw, 0.04f - 0.06f * sw), v3(0.f, 0.6f, 1.f), ELB_R, PALM_IN);
            c.keys.push_back({t, p});
        }
    }
    // attack: spear thrust, 0.85 s. Anticipation (f0-f6): the weight rocks back, the hips open to the right,
    // the spear is drawn far back and the shield pushed forward to cover; a held coil. Release (f9): a
    // lunge off the back foot drives the point straight out at chest height; it holds a beat, then pulls back.
    {
        Clip& c = a.clip("attack", 18, 20, false, 9);
        Pose p0 = stance(0, 0);
        Pose draw = stance(0.05f, 0);
        {
            Sym s{a, draw};
            s.t("root", 0, -0.09f, -0.08f);
            s.r("pelvis", 2, 34, 0);
            s.r("spine", -2, 8, 0);
            s.r("chest", -4, 14, 0);
            s.r("neck", -2, -20, 0);
            s.r("head", -2, -18, 0);
            shield(draw, {0.02f, 0.94f, 0.3f}, normalize(v3(0.f, 0.08f, 1.f)), ELB_L);
            spear(draw, {0.25f, 0.92f, -0.28f}, v3(-0.12f, 0.1f, 1.f), v3(0.5f, -0.2f, -1.f), PALM_IN);
        }
        const v3 coilAt{0.26f, 0.93f, -0.33f}, coilDir{-0.12f, 0.08f, 1.f}, coilHint{0.5f, -0.2f, -1.f};
        const v3 thrAt{0.07f, 0.98f, 0.64f}, thrDir{-0.03f, 0.f, 1.f}, thrHint{0.6f, -0.6f, -0.3f};
        const v3 shCoil{0.02f, 0.94f, 0.3f}, shThr{-0.05f, 0.9f, 0.24f};
        const v3 faceCoil = normalize(v3(0.f, 0.08f, 1.f)), faceThr = normalize(v3(-0.45f, 0.05f, 1.f));
        Pose coil = draw;
        spear(coil, coilAt, coilDir, coilHint, PALM_IN);
        Pose thrust = stance(0.06f, 0);
        {
            Sym s{a, thrust};
            s.t("root", 0, -0.1f, 0.16f);
            s.r("pelvis", 6, -10, 0);
            s.r("spine", 4, -10, 0);
            s.r("chest", 4, -14, 0);
            s.r("neck", -8, 16, 0);
            s.r("head", -4, 14, 0);
            foot(a, thrust, -1, {-0.09f, 0.058f, 0.42f}, 8, 0, 8);  // the lunging step
            foot(a, thrust, 1, {0.13f, 0.096f, -0.12f}, 40, 25, 10);  // back heel lifts as it drives
            shield(thrust, shThr, faceThr, ELB_L);
            spear(thrust, thrAt, thrDir, thrHint, PALM_IN);
        }
        // The forearm swings from pointing back (coiled) to pointing forward (extended), so the wrist's
        // local rotation turns half over: interpolated keys alone would swing the spear through the
        // vertical. In-betweens re-solve the hand on the way so the shaft stays level as it drives out.
        auto lunge = [&](float u) {
            Pose p = kit::lerp(coil, thrust, u);
            auto mx = [u](v3 x, v3 y) { return x + (y - x) * u; };
            shield(p, mx(shCoil, shThr), normalize(mx(faceCoil, faceThr)), ELB_L);
            spear(p, mx(coilAt, thrAt), mx(coilDir, thrDir), normalize(mx(coilHint, thrHint)), PALM_IN);
            return p;
        };
        // the held extension: the body settles 3 cm back and down without re-solving the hand (re-solving a
        // wrist bent square to a level shaft lands on another euler branch and spins the spear)
        Pose hold = thrust;
        Sym{a, hold}.t("root", 0, -0.11f, 0.13f).r("chest", 6, -12, 0);
        c.keys = {{0.f, p0},
                  {4.f / 17, draw, 0.4f},
                  {6.5f / 17, coil, 1.f},
                  {7.4f / 17, lunge(0.12f)},
                  {8.f / 17, lunge(0.38f)},
                  {8.5f / 17, lunge(0.72f)},
                  {9.f / 17, thrust, 0.f},
                  {11.f / 17, hold, 0.7f},
                  {14.f / 17, p0, 0.5f},
                  {1.f, p0, 1.f}};
    }
    // cast: shield bash. The shield is drawn in tight and the body coils right, then the shoulder drives
    // the shield forward with a step (release, frame 7); the forearm stays across the body behind it.
    {
        Clip& c = a.clip("cast", 14, 16, false, 7);
        Pose p0 = stance(0, 0);
        Pose tuck = stance(0.05f, 0);
        {
            Sym s{a, tuck};
            s.t("root", 0, -0.09f, -0.06f);
            s.r("pelvis", 4, -14, 0);
            s.r("spine", 6, -10, 0);
            s.r("chest", 6, -14, 0);
            s.r("neck", -6, 18, 0);
            s.r("head", -4, 16, 0);
            shield(tuck, {0.06f, 0.92f, 0.13f}, normalize(v3(-0.5f, 0.1f, 1.f)), ELB_L);
            spear(tuck, {0.2f, 0.84f, -0.08f}, v3(-0.05f, 0.6f, 1.f), ELB_R, PALM_IN);
        }
        Pose bash = stance(0.05f, 0);
        {
            Sym s{a, bash};
            s.t("root", 0, -0.09f, 0.17f);
            s.r("pelvis", 6, 26, 0);
            s.r("spine", 8, 8, 0);
            s.r("chest", 6, 10, 0);
            s.r("neck", -8, -14, 0);
            s.r("head", -4, -12, 0);
            foot(a, bash, -1, {-0.1f, 0.058f, 0.4f}, 10, 0, 8);
            foot(a, bash, 1, {0.13f, 0.096f, -0.1f}, 40, 25, 10);
            shield(bash, {0.07f, 0.96f, 0.48f}, normalize(v3(0.1f, 0.06f, 1.f)), v3(-1, -0.2f, 0.6f));
            spear(bash, {0.22f, 0.84f, 0.02f}, v3(-0.05f, 0.5f, 1.f), ELB_R, PALM_IN);
        }
        c.keys = {{0.f, p0}, {4.f / 13, tuck, 0.6f, 2.f}, {7.f / 13, bash, 0.f}, {9.f / 13, bash, 0.8f}, {1.f, p0, 1.f}};
    }
    // death: struck, the footman reels back, drops to his knees and falls forward; the shield lands flat
    // beside him, the spear along his right side
    {
        Clip& c = a.clip("death", 12, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.05f, -0.07f);
            s.r("spine", -10, 6, 0);
            s.r("chest", -14, 10, 4);
            s.r("neck", -10, 0, 0);
            s.r("head", -20, 8, 0);
            shield(hit, {-0.12f, 0.86f, 0.16f}, normalize(v3(-1.f, 0.3f, 0.5f)), ELB_L);
            spear(hit, {0.28f, 0.92f, -0.04f}, v3(0.15f, 0.9f, 0.3f), v3(1, -0.2f, -0.3f), PALM_IN);
        }
        Pose knees = a.pose();
        {
            Sym s{a, knees};
            s.t("root", 0.0f, -0.34f, 0.02f);
            s.r("pelvis", 12, 14, 0);
            s.r("spine", 16, 0, 0);
            s.r("chest", 14, 0, 6);
            s.r("neck", 12, 0, 0);
            s.r("head", 20, 0, 10);
            foot(a, knees, 1, {0.1f, 0.12f, -0.25f}, 15, 45, 4);
            foot(a, knees, -1, {-0.09f, 0.12f, -0.2f}, -10, 45, 4);
            shield(knees, {-0.16f, 0.42f, 0.18f}, normalize(v3(-0.5f, 0.5f, 1.f)), ELB_L);
            kitf::settle(a, knees, {{"shin_l", 0.055f}, {"shin_r", 0.055f}});
            shield(knees, {-0.16f, 0.44f, 0.18f}, normalize(v3(-0.5f, 0.5f, 1.f)), ELB_L);
            spear(knees, {0.22f, 0.4f, 0.08f}, v3(0.2f, 0.25f, 1.f), v3(1, 0.f, -0.3f), PALM_IN);
        }
        Pose sink = kit::lerp(hit, knees, 0.45f);
        foot(a, sink, 1, {0.11f, 0.088f, -0.12f}, 12, 20, 4);
        foot(a, sink, -1, {-0.09f, 0.088f, -0.05f}, -8, 20, 4);
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.03f, 0.f, -0.42f);
            s.r("root", 82, 14, 0);
            s.r("pelvis", -2, 0, 6);
            s.r("spine", 2, 0, 4);
            s.r("neck", -12, 34, 0);
            s.r("head", -8, 36, 12);
            s.rs("thigh", -1, 2, 0, 3);
            s.rs("shin", -1, 14);
            s.rs("foot", -1, 75);
            s.rs("thigh", 1, -6, 0, 12);
            s.rs("shin", 1, 26);
            s.rs("foot", 1, 70, 20, 0);
            s.r("tab_b", -34, 0, 0);  // the back of the tabard lies over the thighs
            kitf::settle(a, down, {{"pelvis", 0.1f}, {"chest", 0.12f}, {"neck", 0.1f}, {"shin_l", 0.06f}, {"shin_r", 0.06f}});
            m3 ch = kitf::axes(a, down, "chest");
            v3 fw = normalize(v3(ch.c1.x, 0, ch.c1.z)), sd = normalize(v3(ch.c0.x, 0, ch.c0.z));
            v3 tl = jointPos(a, down, "arm_l") - sd * 0.28f + fw * 0.02f;
            shield(down, v3(tl.x, 0.07f, tl.z), v3(0, 1, 0), v3(0, 1, 0));
            v3 tr = jointPos(a, down, "thigh_r") + sd * 0.16f + fw * 0.08f;
            spear(down, v3(tr.x, 0.08f, tr.z), fw + sd * 0.08f, v3(0, 1, 0), v3(0, -1, 0));
        }
        Pose tip = kit::lerp(knees, down, 0.45f);
        kitf::settle(a, tip, {{"foot_r", 0.07f}, {"foot_l", 0.07f}, {"shin_r", 0.06f}, {"shin_l", 0.06f}, {"hand_r", 0.07f}, {"hand_l", 0.07f}});
        Pose settleP = down;
        Sym{a, settleP}.r("neck", -10, 38, 4).r("head", -6, 42, 16);
        c.keys = {{0.f, p0},     {1.f / 11, hit, 0.3f},   {2.5f / 11, sink, 0.f, 1.3f}, {4.f / 11, knees, 0.3f, 1.4f},
                  {5.5f / 11, tip, 0.f, 1.3f}, {7.f / 11, down, 0.7f}, {8.5f / 11, settleP, 0.5f}, {1.f, down, 1.f}};
    }
}
FORGE_ASSET("creep_dawn_melee", build);
