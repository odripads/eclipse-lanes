// hero4 - Sable, the Veiled Blade. Slender assassin in plum and charcoal wrapped leathers: a close plum
// hood, a cloth half mask over the nose and mouth so only her violet-lit eyes show, a long scarf wound
// round the neck whose two tails stream behind her on chained spring bones, and a curved dagger in each
// hand - forward grip in the right, reverse grip in the left - with violet light along the fullers.
// Palette: plum, charcoal, lavender-grey wraps, silver blades, violet glow. Team accent: the scarf and
// its tails.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int skin, eye, hair, hood, hoodIn, plum, wrap, coal, leather, mask, silver, edge, glow, team;
};

// ------------------------------------------------------------------ head (head space, face toward +Z)
D face(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float skull = ellipsoid(p - v3(0, 0.085f, -0.005f), {0.071f, 0.09f, 0.084f});
    float jaw = ellipsoid(p - v3(0, 0.035f, 0.033f), {0.053f, 0.049f, 0.056f});
    float chin = ellipsoid(p - v3(0, 0.013f, 0.062f), {0.02f, 0.02f, 0.02f});
    float cheek = ellipsoid(q - v3(0.035f, 0.063f, 0.056f), {0.025f, 0.02f, 0.022f});
    float nose = rcone(p, {0, 0.098f, 0.076f}, {0, 0.073f, 0.09f}, 0.008f, 0.01f);
    float d = smin(smin(skull, jaw, 0.03f), chin, 0.02f);
    d = smin(d, cheek, 0.015f);
    d = smin(d, nose, 0.012f);
    d = smax(d, -ellipsoid(q - v3(0.03f, 0.093f, 0.083f), {0.017f, 0.009f, 0.012f}), 0.008f);
    D r{d, m.skin};
    // dark paint round the eyes, swept back to the temples, and the violet-lit eyes inside it
    float eye = ellipsoid(q - v3(0.03f, 0.092f, 0.073f), {0.016f, 0.0058f, 0.02f});
    r = Paint(r, ellipsoid(q - v3(0.042f, 0.094f, 0.062f), {0.033f, 0.013f, 0.04f}), m.mask);
    r = Paint(r, eye, m.eye);
    r = Paint(r, std::max(std::fabs(p.y - 0.109f - 0.2f * (q.x - 0.03f)) - 0.0032f, std::fabs(q.x - 0.031f) - 0.017f), m.hair);
    // half mask: cloth drawn over the nose and mouth up to the bridge, gathered under the jaw
    float mk = smin(smin(jaw, chin, 0.02f), ellipsoid(p - v3(0, 0.068f, 0.045f), {0.06f, 0.04f, 0.048f}), 0.02f);
    mk = smin(mk, nose, 0.01f) - 0.006f;
    mk = std::max(mk, p.y - (0.085f - 0.32f * std::fabs(p.x)));
    mk = std::max(mk, -p.z - 0.01f);
    mk += 0.0012f * std::sin(p.y * 300.f + std::fabs(p.x) * 60.f);  // soft horizontal folds
    r = U(r, mk, m.mask);
    return r;
}
// A few silver-white strands escaping the hood over the brow
D hair(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.15f, 0.005f), {0.066f, 0.04f, 0.06f});
    d = smin(d, rcone(p, {-0.005f, 0.162f, 0.058f}, {-0.048f, 0.11f, 0.084f}, 0.014f, 0.005f), 0.012f);
    d = smin(d, rcone(p, {0.015f, 0.162f, 0.056f}, {0.046f, 0.13f, 0.08f}, 0.011f, 0.004f), 0.012f);
    d += 0.0018f * std::sin(p.x * 260.f + p.y * 40.f);
    return {d, m.hair};
}
D hood(v3 p, const Mats& m) {
    float sh = ellipsoid(p - v3(0, 0.095f, -0.012f), {0.096f, 0.114f, 0.106f});
    float tip = rcone3(p, {0, 0.13f, -0.06f}, {0, 0.15f, -0.14f}, {0, 0.1f, -0.19f}, 0.068f, 0.03f, 0.006f, 0.02f);
    float skirt = ellipsoid(p - v3(0, -0.01f, -0.03f), {0.094f, 0.08f, 0.094f});
    float o = smin(smin(sh, tip, 0.05f), skirt, 0.04f);
    float ang = std::atan2(p.x, -p.z);
    o += 0.003f * std::sin(ang * 7.f) * smoothstep(0.12f, 0.0f, p.y);
    float shell = std::max(o, -(o + 0.012f));
    float open = ellipsoid(p - v3(0, 0.074f, 0.11f), {0.061f, 0.086f, 0.12f});
    D r{std::max(shell, -open), m.hood};
    if (o + 0.006f > 0 && open < 0.012f) r.m = m.hoodIn;
    // rolled hem round the opening with a silver pin at the left temple
    r = U(r, std::max(std::max(std::fabs(open - 0.004f) - 0.005f, o - 0.004f), -(o + 0.013f)), m.hood);
    r = U(r, length(p - v3(-0.068f, 0.075f, 0.06f)) - 0.008f, m.silver);
    return r;
}

// ------------------------------------------------------------------ torso
D hips(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.035f, -0.006f), {0.124f, 0.1f, 0.093f});
    d = smin(d, ellipsoid(p - v3(0, -0.045f, -0.038f), {0.113f, 0.078f, 0.072f}), 0.03f);
    return {d, m.coal};
}
D waist(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.02f, 0.0f), {0.098f, 0.11f, 0.077f});
    D r{d, m.plum};
    // a wrapped leather cinch: overlapping diagonal bands
    float cin = std::max(ellipsoid(p - v3(0, 0.02f, 0.0f), {0.105f, 0.14f, 0.084f}), std::fabs(p.y + 0.005f) - 0.072f);
    D c = banded(D{cin, m.leather}, p.y + 0.35f * p.x, 0.032f, m.coal);
    return U(r, c);
}
D chest(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float ribs = ellipsoid(p - v3(0, 0.04f, -0.008f), {0.121f, 0.127f, 0.089f});
    float bust = ellipsoid(q - v3(0.047f, 0.03f, 0.05f), {0.046f, 0.043f, 0.041f});
    float trap = capsule(q, {0.035f, 0.16f, -0.012f}, {0.142f, 0.152f, -0.004f}, 0.04f);
    float d = smin(smin(ribs, bust, 0.03f), trap, 0.04f);
    D r{d, m.plum};
    // wrapped leather bodice over the ribs
    float bod = std::max(d - 0.005f, p.y - (0.0f + 0.035f * smoothstep(0.02f, 0.09f, q.x)));
    r = U(r, banded(D{bod, m.leather}, p.y - 0.3f * p.x, 0.03f, m.coal));
    // bandolier from the left shoulder to the right hip, three throwing knives on it
    float sx = p.x * 0.85f + p.y * 0.55f - 0.03f;
    float shellO = ellipsoid(p - v3(0, 0.04f, -0.008f), {0.134f, 0.146f, 0.104f});
    float strap = std::max(std::max(std::fabs(sx) - 0.015f, shellO), -ellipsoid(p - v3(0, 0.04f, -0.008f), {0.11f, 0.12f, 0.08f}));
    r = U(r, strap, m.coal);
    for (int i = 0; i < 3; i++) {
        float y = 0.0f + 0.04f * i;
        float x = (0.03f - 0.55f * y) / 0.85f;
        v3 k = p - v3(x, y, 0.098f + 0.012f * (i == 1));
        v3 ax = normalize(v3(-0.55f, 0.85f, 0));  // along the strap, pommels up toward the shoulder
        float t = dot(k, ax);
        v3 perp = k - ax * t;
        float handle = std::max(length(perp) - 0.0065f, std::fabs(t) - 0.022f);
        r = U(r, handle, m.coal);
        r = U(r, length(k - ax * 0.027f) - 0.008f, m.silver);
    }
    return r;
}
// Layered leather spaulder (pad space: the shoulder joint at the origin, +X outward)
D spaulder(v3 p, const Mats& m) {
    float o = ellipsoid(p - v3(0.005f, 0.005f, 0.0f), {0.078f, 0.068f, 0.076f});
    float hem = -0.035f + 0.25f * p.x;
    float d = std::max(std::max(o, -(o + 0.009f)), hem - p.y);
    d = std::max(d, -0.02f - p.x);
    D r{d, m.leather};
    // a second plate overlapping the first, a dark seam and a silver rim along the hem
    r.d += 0.002f * smoothstep(0.004f, 0.f, std::fabs(p.y - 0.25f * p.x - 0.0f));
    r = Paint(r, std::fabs(p.y - 0.25f * p.x) - 0.0022f, m.coal);
    r = U(r, std::max(std::fabs(p.y - hem) - 0.0055f, std::fabs(o + 0.0045f) - 0.0065f), m.silver);
    return r;
}
// Scarf wound round the neck and over the collarbones (neck space)
D scarf(v3 p, const Mats& m) {
    float d = torus(p - v3(0, -0.005f, 0.0f), 0.058f, 0.027f);
    d = smin(d, torus(rot(p - v3(0, 0.03f, 0.004f), v3(10, 0, 0)), 0.052f, 0.021f), 0.02f);
    d = smin(d, ellipsoid(p - v3(0, -0.025f, -0.015f), {0.1f, 0.045f, 0.084f}), 0.03f);
    float ang = std::atan2(p.x, p.z);
    d += 0.0028f * std::sin(ang * 6.f + p.y * 70.f);
    // the knot at the back of the neck where the tails leave
    d = smin(d, ellipsoid(p - v3(0.0f, -0.01f, -0.078f), {0.036f, 0.03f, 0.026f}), 0.015f);
    return {d, m.team};
}
// Scarf tail link (tail bone space: hinge at the origin, hanging -Y, the outer face toward -Z)
D scarfTail(v3 p, int link, const Mats& m) {
    Cloth c;
    c.w0 = link == 0 ? 0.036f : 0.044f;
    c.w1 = link == 0 ? 0.046f : 0.05f;
    c.len = link == 0 ? 0.3f : 0.29f;
    c.th = 0.0065f;
    c.fold = 0.008f;
    c.nf = 1.5f;
    c.wrap = 0.f;
    c.tear = link == 1 ? 0.018f : 0.f;
    c.seed = 1.7f * link + 0.3f;
    c.cut = link == 1 ? 0.03f : 0.f;
    ClothD cd = cloth(v3(p.x, p.y + 0.012f, -p.z), c);  // links overlap a little at the joint
    return {cd.slab, m.team};
}
D belt(v3 p, const Mats& m) {
    float tilt = p.y - 0.025f + 0.06f * p.x;  // slung low on the right hip
    float band = std::max(ellipsoid(p - v3(0, 0.03f, 0.0f), {0.137f, 0.2f, 0.105f}), std::fabs(tilt) - 0.016f);
    D d{band - 0.002f, m.leather};
    d = U(d, rbox(p - v3(0.0f, 0.025f, 0.105f), {0.019f, 0.016f, 0.007f}, 0.004f), m.silver);
    d = Carve(d, rbox(p - v3(0.0f, 0.025f, 0.113f), {0.01f, 0.008f, 0.005f}, 0.002f), m.leather);
    // two empty sheaths crossed at the small of the back
    for (int s = -1; s <= 1; s += 2) {
        v3 q = rot(p - v3(0, 0.02f, -0.118f), v3(0, 0, s * 24.f));
        d = U(d, rbox(q, {0.12f, 0.014f, 0.011f}, 0.008f), m.coal);
        d = U(d, rbox(q - v3(s * 0.112f, 0, 0), {0.01f, 0.017f, 0.014f}, 0.005f), m.silver);
    }
    // pouch on the left hip
    d = U(d, rbox(p - v3(-0.124f, -0.012f, 0.03f), {0.023f, 0.031f, 0.029f}, 0.011f), m.leather);
    return d;
}
// Plum waist flap (flap bone space: hinge at the belt, hanging -Y, outer face +Z; back flap mirrored)
D flap(v3 p, bool back, const Mats& m) {
    Cloth c;
    c.w0 = 0.07f;
    c.w1 = 0.082f;
    c.len = back ? 0.36f : 0.3f;
    c.th = 0.006f;
    c.fold = 0.01f;
    c.nf = 2.f;
    c.wrap = 0.9f;
    c.cut = -0.05f;
    c.seed = back ? 2.f : 0.5f;
    ClothD cd = cloth(v3(p.x, p.y, back ? -p.z : p.z), c);
    D r{cd.slab, m.plum};
    if (cd.d2 > -0.011f && cd.u > 0.05f) r.m = m.coal;  // dark trim round the edge
    return r;
}

// ------------------------------------------------------------------ limbs (right side; the left mirrors x)
D upperArm(v3 p, const Mats& m) {
    float d = armUpper(p, 0.27f, 0.045f, 0.75f);
    D r = banded(D{d, m.coal}, p.y + 0.4f * p.z, 0.026f, m.leather);
    return r;
}
D forearm(v3 p, const Mats& m) {
    float d = armFore(p, 0.25f, 0.042f, 0.75f);
    D r = banded(D{d, m.wrap}, p.y - 0.5f * p.x, 0.021f, m.coal);  // bandaged forearm
    // leather vambrace over the outside of the forearm, silver-edged
    float vb = std::max(armFore(p, 0.25f, 0.049f, 0.6f) - 0.002f, std::max(-p.y - 0.215f, p.y + 0.065f));
    vb = std::max(vb, 0.006f - p.x);
    D v{vb, m.leather};
    if (-p.y - 0.215f > -0.008f || p.y + 0.065f > -0.008f) v.m = m.silver;
    v = Paint(v, std::fabs(p.y + 0.14f) - 0.003f, m.coal);
    return U(r, v);
}
D glove(v3 p, const Mats& m) {
    D r{fist(p, 0.88f), m.coal};
    r = U(r, rcone(p, {0, 0.01f, 0}, {0, -0.033f, 0.003f}, 0.035f, 0.032f), m.leather);
    if (p.y < -0.06f && p.x > 0.012f) r.m = m.leather;  // knuckle guard
    return r;
}
D thighPart(v3 p, bool knife, const Mats& m) {
    float d = legThigh(p, 0.42f, 0.069f, 0.9f);
    D r{d, m.coal};
    // a strap round the thigh; on the right it carries a sheathed throwing knife
    float st = std::max(std::fabs(p.y + 0.15f) - 0.011f, legThigh(p, 0.42f, 0.073f, 0.9f) - 0.001f);
    r = U(r, st, m.leather);
    if (knife) {
        v3 k = p - v3(0.072f, -0.16f, 0.015f);
        r = U(r, rbox(k - v3(0, -0.02f, 0), {0.01f, 0.045f, 0.016f}, 0.006f), m.leather);
        r = U(r, capsule(k, {0, 0.025f, 0}, {0, 0.06f, 0}, 0.0065f), m.coal);
        r = U(r, length(k - v3(0, 0.068f, 0)) - 0.009f, m.silver);
    }
    return r;
}
D shinPart(v3 p, const Mats& m) {
    float d = legShin(p, 0.4f, 0.057f, 0.8f);
    D r{d, m.coal};
    // wraps from the boot to under the knee
    float wr = std::max(legShin(p, 0.4f, 0.062f, 0.6f) - 0.002f, std::max(p.y + 0.075f, -p.y - 0.36f));
    r = U(r, banded(D{wr, m.wrap}, p.y + 0.35f * p.x, 0.023f, m.coal));
    return r;
}
D bootFoot(v3 p, const Mats& m) {
    float heel = ellipsoid(p - v3(0, -0.035f, -0.01f), {0.04f, 0.05f, 0.055f});
    float toe = ellipsoid(p - v3(0, -0.05f, 0.095f), {0.034f, 0.028f, 0.085f});
    float d = smin(heel, toe, 0.04f);
    d = smax(d, -(p.y + 0.07f), 0.006f);
    D r{d, m.coal};
    if (p.y < -0.06f) r.m = m.leather;
    // a wrap over the instep
    r = Paint(r, std::fabs(p.z - 0.04f + 0.3f * p.y) - 0.012f, m.wrap);
    return r;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 58;
    a.anchor = {96, 124};
    a.worldHeight = 80;
    a.lineDepth = 0.06f;
    a.modelHeight = 1.74f;
    a.triBudget = 8400;
    a.texSize = 1024;
    a.voxel = 0.003f;
    a.meshVoxel = 0.003f;
    a.meshErr = 0.04f;
    a.aoRadius = 0.12f;

    Mats m;
    m.skin = a.mat(skin(rgb(0xe6c4b4), rgb(0xc69c8e)));
    m.eye = a.mat(glow(rgb(0xc77cff), 2.2f, 0.9f, false));
    Material hr = cloth(rgb(0xdcd8e6), rgb(0xa8a2b8));
    hr.spec = 0.3f;
    hr.gloss = 24;
    m.hair = a.mat(hr);
    Material hd = cloth(rgb(0x7c4a8c), rgb(0x553062));
    hd.vary = 0.4f;
    m.hood = a.mat(hd);
    m.hoodIn = a.mat(cloth(rgb(0x2c2032), rgb(0x1c1422)));
    m.plum = a.mat(cloth(rgb(0x6c4080), rgb(0x4a2a5a)));
    m.wrap = a.mat(cloth(rgb(0xa494ae), rgb(0x76687e)));
    m.coal = a.mat(cloth(rgb(0x4c4858), rgb(0x34303e)));
    m.leather = a.mat(leather(rgb(0x5e4466)));
    m.mask = a.mat(cloth(rgb(0x3a3644), rgb(0x28242e)));
    m.silver = a.mat(metal(rgb(0xc8ccd8), 50, 0.9f, 0.6f));
    m.edge = a.mat(metal(rgb(0xf2f4fa), 80, 1.f, 0.8f));
    m.glow = a.mat(glow(rgb(0xb468ff), 2.0f, 1.f, true));
    Material tm = cloth(rgb(0xdedede), rgb(0x9a9a9a));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.92f;
    b.spine = 0.12f;
    b.chest = 0.19f;
    b.neck = 0.21f;
    b.head = 0.07f;
    b.clavX = 0.062f;
    b.clavY = 0.16f;
    b.shoulder = 0.115f;
    b.upper = 0.27f;
    b.fore = 0.25f;
    b.hipX = 0.085f;
    b.hipY = -0.05f;
    b.thigh = 0.42f;
    b.shin = 0.4f;
    b.armOut = 10;
    humanoid(a, b);
    int pad = a.bone("pad_l", "clav_l", {-0.115f, 0.01f, 0});
    int dgR = a.bone("dagger_r", "hand_r", {0, -0.077f, 0.f}, {90, 0, 0});    // forward grip: blade out of the thumb side
    int dgL = a.bone("dagger_l", "hand_l", {0, -0.077f, 0.f}, {-90, 0, 0});  // reverse grip: blade out of the little finger
    int sa = a.bone("scarf_a", "chest", {-0.022f, 0.2f, -0.095f}, {18, 0, -6});
    int sa2 = a.bone("scarf_a2", "scarf_a", {0, -0.28f, 0});
    int sb = a.bone("scarf_b", "chest", {0.024f, 0.19f, -0.09f}, {14, 0, 9});
    int sb2 = a.bone("scarf_b2", "scarf_b", {0, -0.27f, 0});
    int lf = a.bone("loin_f", "pelvis", {0, -0.005f, 0.098f});
    int lb = a.bone("loin_b", "pelvis", {0, -0.005f, -0.1f});
    for (int i : {sa, sa2, sb, sb2, lf, lb}) {
        Bone& bn = a.bones[i];
        bn.dyn = true;
        bn.tip = {0, -0.28f, 0};
        bn.stiff = 32;
        bn.damp = 4;
        bn.grav = 5;
        bn.drag = 2.6f;
        bn.maxAngle = 80;
    }
    for (int i : {lf, lb}) {
        a.bones[i].tip = {0, -0.3f, 0};
        a.bones[i].stiff = 60;
        a.bones[i].damp = 6;
        a.bones[i].maxAngle = 60;
    }
    (void)dgR;
    (void)dgL;

    // ---- parts. group 0 = body, 1 = clothing and gear (hard), 2 = cloth over gear, 3 = blades
    const float K = 0.035f;
    a.part("hips", "pelvis", {-0.16f, -0.16f, -0.14f}, {0.16f, 0.08f, 0.12f}, [=](v3 p) { return hips(p, m); }, 0, K);
    a.part("waist", "spine", {-0.14f, -0.12f, -0.11f}, {0.14f, 0.18f, 0.12f}, [=](v3 p) { return waist(p, m); }, 0, K);
    a.part("chest", "chest", {-0.2f, -0.12f, -0.13f}, {0.2f, 0.22f, 0.14f}, [=](v3 p) { return chest(p, m); }, 0, K);
    a.part("neck", "neck", {-0.05f, -0.07f, -0.05f}, {0.05f, 0.11f, 0.06f},
           [=](v3 p) { return D{capsule(p, {0, -0.03f, 0}, {0, 0.07f, 0.01f}, 0.032f), m.skin}; }, 0, 0.02f);
    a.part("scarf", "neck", {-0.14f, -0.08f, -0.13f}, {0.14f, 0.07f, 0.1f}, [=](v3 p) { return scarf(p, m); }, 2).team = true;
    a.part("face", "head", {-0.09f, -0.03f, -0.1f}, {0.09f, 0.19f, 0.11f}, [=](v3 p) { return face(p, m); }, 0, 0.01f);
    a.part("hair", "head", {-0.09f, 0.08f, -0.07f}, {0.09f, 0.2f, 0.11f}, [=](v3 p) { return hair(p, m); }, 1);
    a.part("hood", "head", {-0.12f, -0.1f, -0.22f}, {0.12f, 0.23f, 0.14f}, [=](v3 p) { return hood(p, m); }, 2);
    a.part("spaulder", "pad_l", {-0.1f, -0.06f, -0.09f}, {0.11f, 0.09f, 0.09f}, [=](v3 p) { return spaulder(v3(-p.x, p.y, p.z), m); }, 1);
    a.part("belt", "pelvis", {-0.17f, -0.06f, -0.15f}, {0.17f, 0.08f, 0.13f}, [=](v3 p) { return belt(p, m); }, 1);
    a.part("flap_f", "loin_f", {-0.1f, -0.35f, -0.06f}, {0.1f, 0.02f, 0.05f}, [=](v3 p) { return flap(p, false, m); }, 2);
    a.part("flap_b", "loin_b", {-0.1f, -0.41f, -0.05f}, {0.1f, 0.02f, 0.06f}, [=](v3 p) { return flap(p, true, m); }, 2);
    const char* tails[] = {"scarf_a", "scarf_a2", "scarf_b", "scarf_b2"};
    for (int i = 0; i < 4; i++) {
        int link = i % 2;
        a.part(std::string("tail") + std::to_string(i), tails[i], {-0.065f, -0.33f, -0.03f}, {0.065f, 0.02f, 0.03f},
               [=](v3 p) { return scarfTail(p, link, m); }, 2)
            .team = true;
    }
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("upperarm" + x, "arm" + x, {-0.08f, -0.31f, -0.08f}, {0.09f, 0.08f, 0.08f}, [=](v3 p) { return upperArm(mir(p), m); },
               0, 0.03f);
        a.part("forearm" + x, "fore" + x, {-0.08f, -0.28f, -0.07f}, {0.08f, 0.04f, 0.08f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("hand" + x, "hand" + x, {-0.07f, -0.14f, -0.07f}, {0.07f, 0.05f, 0.08f}, [=](v3 p) { return glove(mir(p), m); }, 1);
        bool knife = s > 0;
        a.part("thigh" + x, "thigh" + x, {-0.11f, -0.48f, -0.1f}, {0.12f, 0.08f, 0.11f},
               [=](v3 p) { return thighPart(mir(p), knife, m); }, 0, K);
        a.part("shin" + x, "shin" + x, {-0.09f, -0.45f, -0.09f}, {0.09f, 0.06f, 0.09f}, [=](v3 p) { return shinPart(mir(p), m); }, 0,
               0.025f);
        a.part("boot" + x, "foot" + x, {-0.06f, -0.08f, -0.08f}, {0.06f, 0.03f, 0.2f}, [=](v3 p) { return bootFoot(mir(p), m); }, 1);
    }
    Dagger dg;
    dg.blade = 0.34f;
    dg.width = 0.046f;
    dg.curve = 1.1f;
    dg.grip = 0.1f;
    a.part("dagger_r", "dagger_r", {-0.03f, -0.14f, -0.08f}, {0.03f, 0.37f, 0.14f},
           [=](v3 p) { return daggerShape(p, dg, m.silver, m.edge, m.coal, m.silver, m.glow); }, 3)
        .voxel = 0.0022f;
    a.part("dagger_l", "dagger_l", {-0.03f, -0.14f, -0.14f}, {0.03f, 0.37f, 0.08f},
           [=](v3 p) { return daggerShape(v3(-p.x, p.y, -p.z), dg, m.silver, m.edge, m.coal, m.silver, m.glow); }, 3)
        .voxel = 0.0022f;

    // ---- rig: the spaulder follows the arm, the waist flaps clear the thighs
    int arm_l = a.boneIndex("arm_l"), th_r = a.boneIndex("thigh_r"), th_l = a.boneIndex("thigh_l");
    a.rig = [pad, arm_l, th_r, th_l, lf, lb](Pose& P) {
        v3 r = P.rot[arm_l];
        P.rot[pad] = {clampf(r.x * 0.4f, -50, 20), 0, clampf(r.z * 0.45f, -40, 20)};
        float fwd = std::min(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[lf].x += std::min(0.f, fwd + 10.f) * 0.9f;
        float back = std::max(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[lb].x += std::max(0.f, back - 5.f) * 0.8f;
    };

    // ================================================================== animation
    // Hand on a dagger: wrist at `at` (model space), the blade pointing along `blade`, its edge facing
    // `edge`. The right blade leaves the thumb side of the fist (hand +Z), the left one the little finger
    // side (hand -Z); both edges face the knuckles (hand -Y). A zero edge keeps the knuckles in line with
    // the forearm (a straight wrist): give one only for cuts, where the wrist turns the edge into the swing.
    auto grip = [&](Pose& p, int side, v3 at, v3 blade, v3 edge, v3 hint) {
        std::string s = side > 0 ? "_r" : "_l";
        ik(a, p, "arm" + s, "fore" + s, "hand" + s, at, -1, normalize(hint));
        if (length2(edge) < 1e-6f) edge = normalize(at - jointPos(a, p, "fore" + s));
        v3 z = normalize(side > 0 ? blade : -blade);
        v3 y = -normalize(edge - z * dot(edge, z));
        orient(a, p, "hand" + s, m3{cross(y, z), y, z});
    };
    const v3 AUTO{0.f};
    // Coiled stance: low, hips turned so the left foot leads, the right blade forward at chest height, the
    // left blade reversed along the forearm as a guard.
    auto stance = [&](float crouch, float breath, float look = 0) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.13f - crouch, 0.f);
        s.r("pelvis", 8, 24, 0);
        s.r("spine", 14 + breath * 0.5f, -8, 0);
        s.r("chest", 10 - breath * 1.5f, -10, 0);
        s.r("neck", -14, -4 + look * 0.5f, 0);
        s.r("head", -12 + breath, -4 + look, 0);
        foot(a, p, -1, {-0.09f, 0.07f, 0.21f}, 12, 0, 14);
        foot(a, p, 1, {0.15f, 0.07f, -0.16f}, 50, 0, 16);
        float y = -crouch - breath * 0.006f;
        // right: low and forward, the point angled up toward the enemy's ribs
        grip(p, 1, {0.15f, 0.93f + y, 0.3f}, v3(0.35f, 0.55f, 0.75f), AUTO, v3(0.6f, 0.2f, -0.8f));
        // left: raised before the chest, the reversed blade pointing down along the forearm's outside
        grip(p, -1, {-0.13f, 0.99f + y, 0.3f}, v3(-0.35f, -0.55f, -0.5f), AUTO, v3(-0.8f, 0.6f, 0));
        return p;
    };

    // idle: coiled breathing, eyes scanning, the scarf tails lifting in a breeze
    {
        Clip& c = a.clip("idle", 16, 8, true);
        c.travel = {-0.35f, 0, 0.3f};
        Pose p0 = stance(0, 0, 0), p1 = stance(0.012f, 1.f, 10), p2 = stance(0.004f, 0.4f, -8);
        c.keys = {{0.f, p0}, {0.4f, p1}, {0.75f, p2}};
        c.fx = [sa, sb, sa2, sb2](float t, Pose& p) {
            float g = std::sin(2 * PI * t) * 0.6f + std::sin(4 * PI * t + 1.f) * 0.4f;
            p.rot[sa] += v3(4 + 6 * g, 0, -3 * g);
            p.rot[sb] += v3(2 + 5 * g, 0, 4 * g);
            p.rot[sa2] += v3(8 * g, 0, -4 * g);
            p.rot[sb2] += v3(-6 * g, 0, 5 * g);
        };
    }
    // run: low and quick, leaning in, blades held close, the scarf streaming behind
    {
        Clip& c = a.clip("run", 12, 18, true);
        c.travel = {0, 0, 6.f};
        Gait g;
        g.hipX = 0.08f;
        g.ankle = 0.07f;
        g.stride = 0.36f;
        g.lift = 0.3f;
        g.yawOut = 4;
        g.kneeOut = 4;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = -0.07f + 0.05f * std::pow(0.5f + 0.5f * std::cos(4 * PI * (t - 0.28f)), 1.5f);
            s.t("root", 0, bob, 0.02f);
            s.r("pelvis", 6, -10 * sw, 3 * std::sin(2 * PI * t));
            s.r("spine", 16, 5 * sw, 0);
            s.r("chest", 12, 12 * sw, 0);
            s.r("neck", -14, -7 * sw, 0);
            s.r("head", -12, -5 * sw, 0);
            runLegs(a, p, t, g);
            s.rs("arm", 1, 20 + 45 * sw, 0, 14);
            s.rs("fore", 1, -80 + 20 * sw);
            s.rs("hand", 1, 10, 0, -10);
            s.rs("arm", -1, 20 - 45 * sw, 0, 14);
            s.rs("fore", -1, -80 - 20 * sw);
            s.rs("hand", -1, 10, 0, -10);
            c.keys.push_back({t, p});
        }
    }
    // attack: quick double slash. 0.55 s: coil left with the right blade drawn back past the shoulder, a
    // lunging forehand cut that lands at 0.25 s (frame 5), then the left blade's reverse-grip backhand.
    {
        Clip& c = a.clip("attack", 12, 20, false, 5);
        Pose p0 = stance(0, 0);
        Pose coil = stance(0.05f, 0);
        {
            Sym s{a, coil};
            s.r("pelvis", 10, 8, 0);
            s.r("spine", 16, -16, 0);
            s.r("chest", 12, -24, 4);
            s.r("neck", -14, 20, 0);
            s.r("head", -10, 18, 0);
            grip(coil, 1, {-0.16f, 1.26f, -0.02f}, v3(-0.6f, 0.5f, -0.6f), v3(0.4f, 0.2f, 1.f), v3(0.2f, 1.f, -0.4f));
            grip(coil, -1, {-0.24f, 0.8f, 0.0f}, v3(0.2f, 0.2f, -1.f), v3(-0.6f, 0, 0.5f), v3(-1, 0.6f, 0));
        }
        Pose cut = stance(0.02f, 0);
        {
            Sym s{a, cut};
            s.t("root", 0, -0.15f, 0.16f);
            s.r("pelvis", 10, 34, 0);
            s.r("spine", 18, 10, 0);
            s.r("chest", 12, 12, -4);
            s.r("neck", -16, -20, 0);
            s.r("head", -12, -18, 0);
            foot(a, cut, -1, {-0.12f, 0.07f, 0.4f}, 18, 0, 10);  // the lead foot steps in
            foot(a, cut, 1, {0.2f, 0.07f, -0.12f}, 60, 0, 12);
            grip(cut, 1, {0.08f, 1.04f, 0.62f}, v3(-0.15f, 0.05f, 1.f), v3(1.f, -0.15f, 0.f), v3(0, 1, -0.2f));
            grip(cut, -1, {-0.2f, 0.92f, 0.26f}, v3(0.2f, -0.1f, -1.f), v3(-1, 0, 0.2f), v3(-1, 0.6f, 0));
        }
        cut.glow = 1.8f;
        Pose mid = kit::lerp(coil, cut, 0.5f);
        grip(mid, 1, {-0.05f, 1.1f, 0.42f}, v3(-0.8f, 0.2f, 0.6f), v3(0.5f, -0.1f, 0.8f), v3(0, 1, -0.3f));
        Pose follow = cut;
        {
            Sym s{a, follow};
            s.r("pelvis", 10, 44, 0);
            s.r("chest", 12, 20, -6);
            grip(follow, 1, {0.42f, 0.92f, 0.3f}, v3(0.9f, -0.15f, -0.2f), v3(0.1f, -0.2f, -1.f), v3(0.3f, 1.f, 0.f));
            grip(follow, -1, {0.1f, 0.9f, 0.4f}, v3(0.6f, -0.1f, -0.8f), v3(0.8f, 0.f, 0.4f), v3(-0.3f, 1.f, 0.f));  // left fist cocked across
        }
        Pose back = cut;
        {
            Sym s{a, back};
            s.r("pelvis", 10, 18, 0);
            s.r("spine", 18, -6, 0);
            s.r("chest", 12, -16, 6);
            s.r("neck", -16, 6, 0);
            s.r("head", -12, 8, 0);
            grip(back, -1, {-0.36f, 1.0f, 0.42f}, v3(0.5f, -0.2f, -0.85f), v3(-1.f, 0.f, -0.2f), v3(0, 1, 0.2f));
            grip(back, 1, {0.3f, 0.86f, 0.18f}, v3(0.5f, 0.2f, 0.8f), v3(0.4f, -1.f, 0.f), v3(1, 0.3f, -0.6f));
        }
        back.glow = 1.5f;
        c.keys = {{0.f, p0},          {2.5f / 11, coil, 0.5f, 1.6f}, {4.f / 11, mid, 0.f},   {5.f / 11, cut, 0.f},
                  {6.f / 11, follow, 0.f}, {7.5f / 11, back, 0.3f},    {1.f, p0, 1.f}};
    }
    // cast: the blades cross before her eyes and flare, then she sweeps them apart and low (release at
    // 0.3 s, frame 6) - the mark / the step through shadow.
    {
        Clip& c = a.clip("cast", 13, 20, false, 6);
        Pose p0 = stance(0, 0);
        Pose cross = stance(0.06f, 0);
        {
            Sym s{a, cross};
            s.r("pelvis", 10, 10, 0);
            s.r("spine", 20, -4, 0);
            s.r("chest", 14, -6, 0);
            s.r("neck", -4, 0, 0);
            s.r("head", 6, 0, 0);
            grip(cross, 1, {-0.04f, 1.18f, 0.22f}, v3(-0.5f, 0.85f, 0.2f), v3(-0.3f, 0.1f, 1.f), v3(0.4f, 1.f, -0.3f));
            grip(cross, -1, {0.04f, 1.14f, 0.24f}, v3(0.5f, -0.85f, -0.2f), v3(0.3f, 0.1f, 1.f), v3(-0.4f, 1.f, -0.3f));
        }
        cross.glow = 2.4f;
        Pose sweep = stance(0.1f, 0);
        {
            Sym s{a, sweep};
            s.t("root", 0, -0.24f, 0.08f);
            s.r("pelvis", 14, 14, 0);
            s.r("spine", 24, -4, 0);
            s.r("chest", 12, -6, 0);
            s.r("neck", -18, 0, 0);
            s.r("head", -14, 0, 0);
            foot(a, sweep, -1, {-0.2f, 0.07f, 0.24f}, 10, 0, 16);
            foot(a, sweep, 1, {0.26f, 0.07f, -0.16f}, 50, 0, 16);
            grip(sweep, 1, {0.5f, 0.7f, 0.2f}, v3(0.9f, -0.35f, 0.1f), v3(0.1f, -0.2f, 1.f), v3(0.3f, 1.f, 0));
            grip(sweep, -1, {-0.46f, 0.68f, 0.24f}, v3(0.8f, 0.4f, 0.f), v3(-0.2f, -0.2f, 1.f), v3(-0.3f, 1.f, 0));
        }
        sweep.glow = 3.f;
        Pose hold = sweep;
        hold.glow = 1.6f;
        Sym{a, hold}.r("head", -10, 0, 0);
        c.keys = {{0.f, p0}, {3.f / 12, cross, 0.6f, 1.5f}, {4.5f / 12, cross, 0.8f, 2.5f}, {6.f / 12, sweep, 0.f},
                  {8.5f / 12, hold, 0.6f}, {1.f, p0, 1.f}};
    }
    // death: a blow to the chest, she staggers, drops to her knees and pitches forward, the scarf settling
    // over her back
    {
        Clip& c = a.clip("death", 12, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.08f, -0.08f);
            s.r("pelvis", 0, 20, 0);
            s.r("spine", -10, 6, 0);
            s.r("chest", -16, 10, 4);
            s.r("neck", -10, 0, 0);
            s.r("head", -22, 8, 0);
            grip(hit, 1, {0.36f, 1.1f, 0.06f}, v3(0.3f, 0.9f, 0.2f), v3(0, 0, 1), v3(0.3f, 1, 0));
            grip(hit, -1, {-0.38f, 1.05f, 0.08f}, v3(-0.2f, 0.2f, -1.f), v3(-1, 0, 0), v3(-0.3f, 1, 0));
        }
        Pose knees = a.pose();
        {
            Sym s{a, knees};
            s.t("root", 0.0f, -0.43f, 0.02f);
            s.r("pelvis", 12, 16, 0);
            s.r("spine", 16, 0, 0);
            s.r("chest", 14, 0, 6);
            s.r("neck", 12, 0, 0);
            s.r("head", 22, 0, 10);
            foot(a, knees, 1, {0.13f, 0.17f, -0.32f}, 15, 45, 4);
            foot(a, knees, -1, {-0.11f, 0.17f, -0.26f}, -10, 45, 4);
            grip(knees, 1, {0.2f, 0.42f, 0.16f}, v3(0.2f, -0.3f, 1.f), v3(0.3f, -1.f, 0), v3(1, 0.3f, 0));
            grip(knees, -1, {-0.2f, 0.4f, 0.14f}, v3(0, 0.3f, -1.f), v3(-1, 0, 0), v3(-1, 0.3f, 0));
        }
        Pose sink = kit::lerp(hit, knees, 0.45f);
        foot(a, sink, 1, {0.14f, 0.08f, -0.16f}, 12, 20, 4);
        foot(a, sink, -1, {-0.1f, 0.08f, -0.06f}, -8, 20, 4);
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.04f, 0.f, -0.56f);
            s.r("root", 84, 14, 0);
            s.r("scarf_a", -30, 0, 10);  // the scarf tails lie along her back instead of standing up
            s.r("scarf_b", -26, 0, -6);
            s.r("scarf_a2", -10, 0, 0);
            s.r("scarf_b2", -10, 0, 0);
            s.r("pelvis", -2, 0, 6);
            s.r("spine", 2, 0, 4);
            s.r("chest", 0, 0, -4);
            s.r("neck", -14, 36, 0);
            s.r("head", -8, 40, 12);
            s.rs("thigh", -1, 2, 0, 3);
            s.rs("shin", -1, 14);
            s.rs("foot", -1, 75);
            s.rs("thigh", 1, -6, 0, 12);
            s.rs("shin", 1, 26);
            s.rs("foot", 1, 70, 20, 0);
            kitf::settle(a, down, {{"pelvis", 0.12f}, {"chest", 0.14f}, {"neck", 0.11f}, {"shin_l", 0.07f}, {"shin_r", 0.07f}});
            m3 ch = kitf::axes(a, down, "chest");
            v3 fw = normalize(v3(ch.c1.x, 0, ch.c1.z)), sd = normalize(v3(ch.c0.x, 0, ch.c0.z));
            // one arm flung out ahead, the other limp at her side; both blades lie flat on the ground
            v3 tl = jointPos(a, down, "arm_l") + fw * 0.08f - sd * 0.4f;
            grip(down, -1, v3(tl.x, 0.06f, tl.z), fw * 0.2f - sd, fw + sd * 0.2f, v3(0, 1, 0));
            v3 tr = jointPos(a, down, "arm_r") - fw * 0.4f + sd * 0.12f;
            grip(down, 1, v3(tr.x, 0.06f, tr.z), sd - fw * 0.3f, -fw, v3(0, 1, 0));
        }
        Pose tip = kit::lerp(knees, down, 0.45f);
        kitf::settle(a, tip, {{"foot_r", 0.08f}, {"foot_l", 0.08f}, {"shin_r", 0.07f}, {"shin_l", 0.07f}, {"hand_r", 0.08f}, {"hand_l", 0.08f}});
        Pose settleP = down;
        Sym{a, settleP}.r("neck", -10, 40, 4).r("head", -6, 46, 16);
        c.keys = {{0.f, p0},     {1.f / 11, hit, 0.3f},   {2.5f / 11, sink, 0.f, 1.3f}, {4.f / 11, knees, 0.3f, 1.4f},
                  {5.5f / 11, tip, 0.f, 1.3f}, {7.f / 11, down, 0.7f}, {8.5f / 11, settleP, 0.5f}, {1.f, down, 1.f}};
    }
}
FORGE_ASSET("hero4", build);
