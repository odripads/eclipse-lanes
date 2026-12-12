// hero1 - Mordren, the Iron Vanguard. Armoured knight: sugarloaf great helm with a gold crest and a
// plume, broad layered pauldrons, kite shield on the left arm, longsword in the right hand.
// Palette: steel grey, dark blue, gold trim. Team accent: tabard and plume.
#include "kit.h"
using namespace kit;

namespace {
struct Mats {
    int steel, dark, gold, blue, team, leather, slit, wood, blade;
};

// ------------------------------------------------------------------ helm (head space)
float helmShape(v3 p) {
    v3 q{p.x, p.y, (p.z - 0.008f) * 0.92f};
    static const v2 prof[] = {{0, -0.108f},     {0.119f, -0.108f}, {0.128f, -0.03f}, {0.133f, 0.065f},
                              {0.121f, 0.148f}, {0.088f, 0.212f},  {0.04f, 0.25f},   {0, 0.258f}};
    return poly2(lathe(q), prof, 8) - 0.004f;
}
D helm(v3 p, const Mats& m) {
    float h = helmShape(p);
    D d{h, m.steel};
    // gold rim band, a little proud
    d = U(d, std::max(h - 0.0035f, std::fabs(p.y + 0.09f) - 0.016f), m.gold);
    // gold cross: vertical strip down the face and a brow band
    float strip = std::max(h - 0.004f, std::max(std::fabs(p.x) - 0.017f, std::max(-p.z, p.y - 0.21f)));
    float brow = std::max(h - 0.004f, std::max(std::fabs(p.y - 0.078f) - 0.012f, -p.z + 0.02f));
    d = U(d, std::min(strip, brow), m.gold);
    // crest fin over the crown, front to back
    float fin = std::max(std::fabs(p.x) - 0.011f, std::max(h - 0.05f - 0.025f * smoothstep(0.05f, -0.1f, p.z), -h - 0.01f));
    fin = std::max(fin, 0.1f + 0.55f * p.z - p.y);
    d = U(d, fin - 0.002f, m.gold);
    // eye slit (wraps around the front) and breathing holes
    float ang = std::atan2(p.x, p.z);
    float r = std::sqrt(p.x * p.x + p.z * p.z);
    float slit = std::max(std::fabs(p.y - 0.045f) - 0.0105f, std::max(std::fabs(ang) - 1.0f, 0.1f - r));
    d = Carve(d, slit, m.slit);
    v3 q = mirrorX(p);
    float holes = 1e9f;
    for (int i = 0; i < 2; i++)
        for (int j = 0; j < 3; j++)
            holes = std::min(holes, length(v2(q.x - 0.042f - 0.022f * i, p.y + 0.0f + 0.022f * j - 0.0f - 0.03f)) - 0.006f);
    holes = std::max(holes, std::max(0.09f - r, -p.z));
    d = Carve(d, holes, m.slit);
    return d;
}

// ------------------------------------------------------------------ plume (plume space, hangs -Y)
D plume(v3 p, const Mats& m) {
    v3 q{p.x * 1.35f, p.y, p.z};
    float a = rcone(q, {0, 0.03f, 0}, {0, -0.12f, 0.012f}, 0.026f, 0.046f);
    float b = rcone(q, {0, -0.12f, 0.012f}, {0, -0.34f, -0.01f}, 0.046f, 0.012f);
    float d = smin(a, b, 0.04f) / 1.2f;
    d += 0.006f * (ridged(v3(p.x * 55, p.y * 4, p.z * 55), 2, 3u) - 0.55f);
    return {d, m.team};
}

// ------------------------------------------------------------------ torso pieces
D breastplate(v3 p, const Mats& m) {
    v3 q = p - v3(0, 0.055f, 0.015f);
    float e = ellipsoid(q, {0.205f, 0.19f, 0.15f});
    e = smax(e, -(p.z + 0.115f), 0.04f);
    e -= 0.006f * smoothstep(0.035f, 0.f, std::fabs(p.x)) * smoothstep(0.0f, 0.08f, p.z);
    // surcoat below a V neckline, sleeveless; a gold trim band on its edge
    float mask = std::max(p.y - (0.085f + 0.55f * std::fabs(p.x)),
                          std::fabs(p.x) - (0.165f + 0.35f * std::max(0.f, -p.y)));
    float lift = 0.007f * smoothstep(0.004f, -0.004f, mask);
    float trimD = std::fabs(mask + 0.009f);
    float trim = 0.003f * smoothstep(0.014f, 0.009f, trimD);
    D d{e - lift - trim, m.steel};
    if (mask < 0) d.m = m.blue;
    if (trimD < 0.0105f) d.m = m.gold;
    // chest emblem: gold lozenge
    if (p.z > 0.05f && std::fabs(p.x) / 0.04f + std::fabs(p.y + 0.01f) / 0.055f < 1.f) {
        d.d -= 0.003f;
        d.m = m.gold;
    }
    return d;
}
D abdomen(v3 p, const Mats& m) {
    float e = ellipsoid(p - v3(0, 0.03f, 0.01f), {0.165f, 0.13f, 0.13f});
    return {e, m.blue};
}
D hips(v3 p, const Mats& m) { return {ellipsoid(p - v3(0, -0.035f, 0), {0.163f, 0.12f, 0.125f}), m.dark}; }
D belt(v3 p, const Mats& m) {
    float band = std::max(ellipsoid(p - v3(0, 0.035f, 0.005f), {0.18f, 0.2f, 0.14f}), std::fabs(p.y - 0.035f) - 0.028f);
    D d{band - 0.003f, m.leather};
    float buckle = rbox(p - v3(0, 0.035f, 0.14f), {0.04f, 0.034f, 0.014f}, 0.006f);
    d = U(d, buckle, m.gold);
    d = Carve(d, rbox(p - v3(0, 0.035f, 0.152f), {0.022f, 0.016f, 0.01f}, 0.003f), m.leather);
    // side pouch
    d = U(d, rbox(p - v3(-0.15f, 0.0f, 0.06f), {0.03f, 0.045f, 0.035f}, 0.012f), m.leather);
    return d;
}
D gorget(v3 p, const Mats& m) {
    float g = ccone(p - v3(0, 0.0f, 0.005f), 0.045f, 0.128f, 0.086f) - 0.006f;
    g = std::min(g, torus(p - v3(0, -0.012f, 0.005f), 0.112f, 0.009f));
    D d{g, m.steel};
    if (p.y < -0.032f) d.m = m.gold;
    return d;
}
// Tabard flap hanging from the belt. side +1 = front, -1 = back. The cloth is a team part (tinted
// in-engine); the gold hem and the front emblem are a separate, slightly thicker non-team part.
struct FlapShape {
    float d2, slab;
};
FlapShape flapShape(v3 p, int side, float extra) {
    float hw = 0.112f + 0.025f * sat(-p.y / 0.5f);
    float bottom = -0.50f - 0.05f * (1.f - std::fabs(p.x) / 0.14f);
    float d2 = std::max(std::fabs(p.x) - hw, std::max(p.y - 0.02f, bottom - p.y));
    float zc = -side * 0.6f * p.x * p.x;
    return {d2, extrude(d2 + 0.006f, p.z - zc, 0.007f + extra) - 0.006f};
}
D flap(v3 p, int side, const Mats& m) { return {flapShape(p, side, 0).slab, m.team}; }
D flapTrim(v3 p, int side, const Mats& m) {
    FlapShape f = flapShape(p, side, 0.0016f);
    float hem = std::max(-(f.d2 + 0.024f), p.y + 0.04f);  // a band along the sides and bottom
    float d = std::max(f.slab - 0.0008f, hem);
    if (side > 0) {
        v2 e{p.x, p.y + 0.22f};
        float ang = std::atan2(e.y, e.x);
        float star = (length(e) - (0.032f + 0.03f * std::pow(std::fabs(std::cos(4.f * ang)), 6.f))) * 0.7f;
        float relief = std::max(f.slab - 0.0012f, std::max(star, -p.z));
        d = std::min(d, relief);
    }
    return {d, m.gold};
}

// ------------------------------------------------------------------ limbs (right side; left mirrors x)
D pauldron(v3 p, const Mats& m) {
    float tilt = 0.25f * (p.x - 0.03f);
    float dome = ellipsoid(p - v3(0.035f, 0.035f, 0.f), {0.158f, 0.12f, 0.165f});
    float cut0 = p.y + 0.035f - tilt;
    dome = smax(dome, -cut0, 0.01f);
    float ridge = std::max(std::fabs(p.x - 0.045f) - 0.009f, dome - 0.012f);
    ridge = std::max(ridge, -(cut0 - 0.03f));
    D d{dome, m.steel};
    if (cut0 < 0.022f) d.m = m.gold;
    d = U(d, ridge, m.steel);
    for (int i = 0; i < 2; i++) {
        float yc = -0.068f - 0.045f * i;
        v3 c(0.065f + 0.025f * i, -0.015f - 0.035f * i, 0.f);
        float l = ellipsoid(p - c, {0.145f - 0.012f * i, 0.1f, 0.155f - 0.01f * i});
        float cut = p.y - yc - tilt;
        l = std::max(l, std::fabs(cut) - 0.021f);
        l = smax(l, -(p.x - 0.01f - 0.03f * i), 0.01f);
        D li{l, cut < -0.008f ? m.gold : m.steel};
        d = U(d, li);
    }
    // rivets along the dome edge
    for (int i = -1; i <= 1; i++) {
        float a = i * 0.55f;
        v3 rp(0.035f + 0.15f * std::cos(a) * 0.98f, -0.02f + tilt * 0, 0.16f * std::sin(a));
        rp.y = -0.035f + 0.25f * (rp.x - 0.03f) + 0.03f;
        d = U(d, sphere(p - rp, 0.011f), m.gold);
    }
    return d;
}
D upperArm(v3 p, const Mats& m) {
    D d{rcone(p, {0, 0.02f, 0}, {0, -0.27f, 0}, 0.066f, 0.056f), m.dark};
    float rb = rcone(p, {0, -0.115f, 0}, {0, -0.25f, 0}, 0.072f, 0.064f);
    rb = smax(rb, p.y + 0.11f, 0.008f);
    d = U(d, rb, p.y > -0.128f ? m.gold : m.steel);
    return d;
}
D forearm(v3 p, const Mats& m) {
    D d{rcone(p, {0, 0, 0}, {0, -0.25f, 0}, 0.056f, 0.047f), m.dark};
    float couter = ellipsoid(p - v3(0, 0.0f, -0.032f), {0.064f, 0.068f, 0.056f});
    couter = std::min(couter, ellipsoid(p - v3(0.052f, 0.f, -0.012f), {0.018f, 0.062f, 0.052f}));
    d = U(d, couter, m.steel);
    float vb = rcone(p, {0, -0.065f, 0.002f}, {0, -0.235f, 0}, 0.064f, 0.055f);
    d = U(d, vb, p.y < -0.205f ? m.gold : m.steel);
    return d;
}
D gauntlet(v3 p, int side, const Mats& m) {
    // p is in hand space, x already mirrored for the left hand
    float cuff = ccone(p - v3(0, -0.005f, 0), 0.032f, 0.058f, 0.073f) - 0.004f;
    D d{cuff, p.y > 0.018f ? m.gold : m.steel};
    float fist = rbox(p - v3(0, -0.088f, 0.006f), {0.046f, 0.056f, 0.05f}, 0.024f);
    fist = smin(fist, capsule(p, {-0.034f, -0.118f, 0.046f}, {0.034f, -0.118f, 0.046f}, 0.016f), 0.01f);
    fist = smin(fist, capsule(p, {-0.042f, -0.062f, 0.03f}, {-0.036f, -0.096f, 0.058f}, 0.017f), 0.01f);
    d = U(d, fist, m.steel);
    return d;
}
D thighPart(v3 p, const Mats& m) { return {rcone(p, {0, 0, 0}, {0, -0.40f, 0}, 0.088f, 0.066f), m.dark}; }
D thighArmor(v3 p, const Mats& m) {
    float c = rcone(p, {0, -0.07f, 0.014f}, {0, -0.36f, 0.012f}, 0.093f, 0.074f);
    c = smax(c, -(p.z + 0.03f), 0.012f);
    D d{c, m.steel};
    // tasset: two curved lames over the upper outer thigh
    float r = std::sqrt(p.x * p.x + (p.z + 0.01f) * (p.z + 0.01f));
    float tas = std::max(std::fabs(r - 0.112f) - 0.0075f, std::fabs(p.y + 0.055f) - 0.08f);
    tas = std::max(tas, -(p.x + 0.04f + 0.0f));
    tas = std::max(tas, -(p.z + 0.06f));
    D t{tas, (p.y < -0.12f) ? m.gold : m.steel};
    t = Carve(t, std::max(std::fabs(p.y + 0.06f) - 0.003f, -(r - 0.114f)), m.dark);
    return U(d, t);
}
D shinPart(v3 p, const Mats& m) { return {rcone(p, {0, 0, 0}, {0, -0.40f, 0}, 0.062f, 0.048f), m.dark}; }
D shinArmor(v3 p, const Mats& m) {
    float knee = ellipsoid(p - v3(0, 0.0f, 0.046f), {0.07f, 0.074f, 0.052f});
    knee = std::min(knee, ellipsoid(p - v3(0.062f, 0.f, 0.012f), {0.017f, 0.056f, 0.05f}));
    D d{knee, m.steel};
    float gr = rcone(p, {0, -0.075f, 0.007f}, {0, -0.35f, 0.0f}, 0.071f, 0.057f);
    gr = std::min(gr, ccone(p - v3(0, -0.375f, 0.f), 0.03f, 0.068f, 0.056f) - 0.003f);
    d = U(d, gr, (p.y > -0.1f && p.y < -0.075f) ? m.gold : m.steel);
    return d;
}
D sabaton(v3 p, const Mats& m) {
    float heel = ellipsoid(p - v3(0, -0.045f, -0.015f), {0.058f, 0.055f, 0.075f});
    float toe = ellipsoid(p - v3(0, -0.062f, 0.115f), {0.05f, 0.036f, 0.105f});
    float d = smin(heel, toe, 0.045f);
    d = smax(d, -(p.y + 0.09f), 0.008f);
    D r{d, p.y < -0.078f ? m.leather : m.steel};
    for (int i = 0; i < 3; i++) {
        float z = 0.03f + 0.04f * i;
        float g = std::max(std::fabs(p.z - z) - 0.0028f, -(d + 0.004f));
        r = Carve(r, g, m.dark);
    }
    return r;
}

// ------------------------------------------------------------------ weapon & shield
D sword(v3 p, const Mats& m) {
    // local: blade along +Y, edges along X, flats facing Z
    D d{cyl(p - v3(0, -0.01f, 0), 0.0175f, 0.085f, 0.004f), m.leather};
    d = U(d, ellipsoid(p - v3(0, -0.12f, 0), {0.031f, 0.028f, 0.021f}), m.gold);
    v3 q = mirrorX(p);
    float guard = rcone(q, {0, 0.092f, 0}, {0.118f, 0.112f, 0}, 0.019f, 0.012f);
    guard = std::min(guard, sphere(q - v3(0.124f, 0.116f, 0), 0.019f));
    guard = std::min(guard, rbox(p - v3(0, 0.092f, 0), {0.034f, 0.027f, 0.025f}, 0.009f));
    d = U(d, guard, m.gold);
    float y = p.y - 0.11f, L = 0.9f;
    float u = sat(y / L);
    float w = 0.043f * (1.f - 0.2f * u);
    if (u > 0.8f) w *= std::max(0.f, (1.f - u) / 0.2f);
    w = std::max(w, 0.0005f);
    float t = 0.0075f * (w / 0.043f) + 0.0012f;
    float rh = (std::fabs(p.x) * t + std::fabs(p.z) * w - w * t) / std::sqrt(w * w + t * t);
    float blade = std::max(rh, std::max(-y, y - L));
    D b{blade, m.blade};
    if (std::fabs(p.x) < 0.008f && u < 0.72f) b.m = m.steel;  // fuller
    return U(d, b);
}
// Kite shield. Shield space: face +Z, top +Y; the strap point (forearm) sits above the centre.
D shield(v3 p, const Mats& m) {
    v3 s = p - v3(0, -0.07f, 0.04f);
    static const v2 kite[] = {{-0.255f, 0.31f}, {-0.13f, 0.355f}, {0, 0.365f},   {0.13f, 0.355f},
                              {0.255f, 0.31f},  {0.255f, 0.14f},  {0.215f, -0.06f}, {0.145f, -0.25f},
                              {0.07f, -0.40f},  {0, -0.49f},      {-0.07f, -0.40f}, {-0.145f, -0.25f},
                              {-0.215f, -0.06f}, {-0.255f, 0.14f}};
    float d2 = poly2(v2(s.x, s.y), kite, 14) - 0.012f;
    float zc = -s.x * s.x / (2.f * 0.55f) - s.y * s.y * 0.15f;
    float rim = smoothstep(-0.03f, -0.026f, d2);
    float th = 0.013f + 0.006f * rim;
    float d = extrude(d2, s.z - zc, th) - 0.004f;
    D r{d, m.blue};
    if (d2 > -0.032f) r.m = m.gold;
    // sunburst emblem
    v2 e{s.x, s.y - 0.07f};
    float ang = std::atan2(e.y, e.x);
    float star = length(e) - (0.05f + 0.07f * std::pow(std::fabs(std::cos(4.f * ang)), 7.f));
    if (star < 0 && d2 < -0.05f) {
        r.m = m.gold;
        r.d -= 0.004f * smoothstep(0.f, -0.006f, star);
    }
    // rivets in the rim
    if (s.z - zc < -th + 0.002f) r.m = m.wood;  // back face
    return r;
}
}  // namespace

// shield bone axes -> model axes for an upright shield facing +Z
const m3 SHIELD_UP{{0, 0, -1}, {-1, 0, 0}, {0, 1, 0}};

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 56;
    a.anchor = {96, 122};
    a.worldHeight = 80;
    a.lineDepth = 0.07f;
    a.modelHeight = 1.86f;  // helm top ~1.8 m, plume tip above

    Mats m;
    m.steel = a.mat(metal(rgb(0x9ba6b6), 34, 0.85f, 0.65f));
    Material dk = metal(rgb(0x5d6573), 14, 0.35f, 0.1f);
    dk.metal = 0.6f;
    dk.grain = 0.22f;
    dk.grainScale = 260;
    m.dark = a.mat(dk);
    m.gold = a.mat(metal(rgb(0xdcaa45), 26, 0.9f, 0.5f));
    m.blue = a.mat(cloth(rgb(0x24408f), rgb(0x18295e)));
    // team cloth is authored light grey: the engine multiplies it by the team colour
    Material tm = cloth(rgb(0xdedede), rgb(0x9a9a9a));
    tm.team = true;
    m.team = a.mat(tm);
    m.leather = a.mat(leather(rgb(0x5e3c22)));
    m.slit = a.mat(flat(rgb(0x07080c)));
    m.wood = a.mat(leather(rgb(0x6a4a2e)));
    Material bl = metal(rgb(0xc8d0dc), 60, 1.0f, 0.7f);
    m.blade = a.mat(bl);

    Body b;
    b.hip = 0.98f;
    b.chest = 0.21f;
    b.clavY = 0.19f;
    b.shoulder = 0.16f;
    b.upper = 0.29f;
    b.fore = 0.26f;
    b.hipX = 0.115f;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.16f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.16f, 0, 0});
    a.bone("sword", "hand_r", {0, -0.09f, 0.f}, {90, 0, 0});
    a.bone("shield", "fore_l", {-0.112f, -0.175f, 0});  // clear of the gauntlet
    int pl = a.bone("plume", "head", {0, 0.235f, -0.075f}, {62, 0, 0});
    int tf = a.bone("tab_f", "pelvis", {0, 0.0f, 0.13f});
    int tb = a.bone("tab_b", "pelvis", {0, 0.0f, -0.125f});
    for (int i : {pl, tf, tb}) {
        Bone& bn = a.bones[i];
        bn.dyn = true;
        bn.tip = {0, -0.4f, 0};
        bn.stiff = 70;
        bn.damp = 7;
        bn.grav = 4;
        bn.drag = 1.6f;
        bn.maxAngle = 55;
    }
    a.bones[pl].tip = {0, -0.3f, 0};
    a.bones[pl].stiff = 45;

    // ---- parts. group 0 = padded body (smooth joins), group 1 = armour (hard)
    const float K = 0.05f;
    a.part("hips", "pelvis", {-0.17f, -0.16f, -0.13f}, {0.17f, 0.09f, 0.13f}, [=](v3 p) { return hips(p, m); }, 0, K);
    a.part("abdomen", "spine", {-0.17f, -0.1f, -0.13f}, {0.17f, 0.17f, 0.15f}, [=](v3 p) { return abdomen(p, m); }, 0, K);
    a.part("breastplate", "chest", {-0.22f, -0.15f, -0.13f}, {0.22f, 0.26f, 0.18f},
           [=](v3 p) { return breastplate(p, m); }, 0, K);
    a.part("belt", "pelvis", {-0.2f, -0.05f, -0.15f}, {0.2f, 0.07f, 0.17f}, [=](v3 p) { return belt(p, m); }, 1);
    a.part("gorget", "neck", {-0.14f, -0.06f, -0.13f}, {0.14f, 0.06f, 0.14f}, [=](v3 p) { return gorget(p, m); }, 1);
    a.part("helm", "head", {-0.17f, -0.15f, -0.18f}, {0.17f, 0.37f, 0.19f}, [=](v3 p) { return helm(p, m); }, 1);
    Part& plumeP = a.part("plume", "plume", {-0.05f, -0.36f, -0.06f}, {0.05f, 0.07f, 0.07f}, [=](v3 p) { return plume(p, m); }, 1);
    plumeP.voxel = 0.004f;
    plumeP.team = true;
    for (int side : {1, -1}) {
        std::string tb = side > 0 ? "tab_f" : "tab_b", sx = side > 0 ? "_f" : "_b";
        a.part("tabard" + sx, tb, {-0.15f, -0.57f, -0.03f}, {0.15f, 0.04f, 0.03f}, [=](v3 p) { return flap(p, side, m); }, 1)
            .team = true;
        a.part("tabard_trim" + sx, tb, {-0.15f, -0.57f, -0.03f}, {0.15f, 0.04f, 0.03f},
               [=](v3 p) { return flapTrim(p, side, m); }, 1);
    }
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("pauldron" + x, "pad" + x, {s > 0 ? -0.14f : -0.22f, -0.15f, -0.19f}, {s > 0 ? 0.22f : 0.14f, 0.17f, 0.19f},
               [=](v3 p) { return pauldron(mir(p), m); }, 1);
        a.part("upperarm" + x, "arm" + x, {-0.11f, -0.33f, -0.11f}, {0.11f, 0.13f, 0.11f},
               [=](v3 p) { return upperArm(mir(p), m); }, 0, 0.03f);
        a.part("forearm" + x, "fore" + x, {-0.12f, -0.3f, -0.14f}, {0.12f, 0.12f, 0.11f},
               [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("gauntlet" + x, "hand" + x, {-0.09f, -0.16f, -0.08f}, {0.09f, 0.05f, 0.09f},
               [=](v3 p) { return gauntlet(mir(p), s, m); }, 1);
        a.part("thigh" + x, "thigh" + x, {-0.1f, -0.48f, -0.1f}, {0.1f, 0.1f, 0.1f}, [=](v3 p) { return thighPart(p, m); }, 0, K);
        a.part("cuisse" + x, "thigh" + x, {-0.13f, -0.45f, -0.13f}, {0.13f, 0.05f, 0.13f},
               [=](v3 p) { return thighArmor(mir(p), m); }, 1);
        a.part("shin" + x, "shin" + x, {-0.08f, -0.46f, -0.08f}, {0.08f, 0.07f, 0.08f}, [=](v3 p) { return shinPart(p, m); }, 0, K);
        a.part("greave" + x, "shin" + x, {-0.09f, -0.42f, -0.08f}, {0.09f, 0.09f, 0.11f},
               [=](v3 p) { return shinArmor(mir(p), m); }, 1);
        a.part("sabaton" + x, "foot" + x, {-0.07f, -0.1f, -0.1f}, {0.07f, 0.02f, 0.23f},
               [=](v3 p) { return sabaton(mir(p), m); }, 1);
    }
    a.part("sword", "sword", {-0.15f, -0.16f, -0.04f}, {0.15f, 1.02f, 0.04f}, [=](v3 p) { return sword(p, m); }, 2).voxel =
        0.003f;
    // shield bone frame: forearm space. Shield space q = (-p.y, p.z, -p.x): face points away from the arm.
    a.part("shield", "shield", {-0.13f, -0.34f, -0.65f}, {0.06f, 0.34f, 0.5f},
           [=](v3 p) { return shield(v3(-p.y, p.z, -p.x), m); }, 2)
        .voxel = 0.004f;

    // ---- rig constraints: pauldrons follow the arms halfway; tabard flaps clear the thighs
    int arm_r = a.boneIndex("arm_r"), arm_l = a.boneIndex("arm_l");
    int pad_r = a.boneIndex("pad_r"), pad_l = a.boneIndex("pad_l");
    int th_r = a.boneIndex("thigh_r"), th_l = a.boneIndex("thigh_l");
    a.rig = [=](Pose& P) {
        for (auto [arm, pad] : {std::pair<int, int>{arm_r, pad_r}, {arm_l, pad_l}}) {
            v3 r = P.rot[arm];
            P.rot[pad] = {clampf(r.x * 0.45f, -60, 25), 0, clampf(r.z * 0.5f, -25, 45) * (pad == pad_r ? 1.f : 1.f)};
        }
        float fwd = std::min(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[tf].x += std::min(0.f, fwd + 10.f) * 0.9f;
        float back = std::max(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[tb].x += std::max(0.f, back - 5.f) * 0.8f;
    };

    // ================================================================== animation
    auto shieldUp = [&](Pose& p, float yaw, float pitch = 0, float roll = 0) {
        orient(a, p, "shield", rotY(yaw) * rotX(pitch) * rotZ(roll) * SHIELD_UP);
    };
    // Combat stance: left foot forward, shield up, sword low and forward.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.04f - crouch, 0);
        s.r("pelvis", 0, 14, 0);
        s.r("spine", 3 + breath * 0.5f, 6, 0);
        s.r("chest", 3 - breath * 2.f, 8, 0);
        s.r("neck", -1, -12, 0);
        s.r("head", 2 + breath, -14, 0);
        s.rs("clav", 1, 0, 0, breath * 2.f);
        s.rs("clav", -1, 0, 0, breath * 2.f);
        foot(a, p, -1, {-0.19f, 0.09f, 0.17f}, 18, 0, 8);
        foot(a, p, 1, {0.17f, 0.09f, -0.17f}, 35, 0, 8);
        // shield arm: forearm across the front, shield raised
        s.rs("arm", -1, -38, 20, 30);
        s.rs("fore", -1, -82, -25, 0);
        s.rs("hand", -1, 0, 0, 0);
        shieldUp(p, -14);
        // sword arm: low, blade forward and down
        s.rs("arm", 1, -12 - breath, 0, 16);
        s.rs("fore", 1, -40);
        s.rs("hand", 1, 70, 0, -10);
        return p;
    };

    // idle: slow breath, weight settling
    {
        Clip& c = a.clip("idle", 8, 8, true);
        c.keys = {{0.f, stance(0, 0)}, {0.5f, stance(0.012f, 1.f)}};
    }
    // run: heavy jog, shield forward, sword trailing
    {
        Clip& c = a.clip("run", 12, 16, true);
        c.travel = {0, 0, 4.5f};
        auto legs = [&](Pose& p, float ph) {
            // ph in [0,1): 0 = right heel strike
            Sym s{a, p};
            auto leg = [&](int side, float q) {
                // q = phase of this leg (0 = contact)
                float x = side * 0.115f;
                v3 ank;
                float pitch;
                if (q < 0.5f) {  // stance: foot slides back under the body
                    float u = q / 0.5f;
                    ank = {x, 0.095f + 0.05f * std::pow(u, 3.f), mixf(0.3f, -0.32f, u)};
                    pitch = mixf(-18, 35, std::pow(u, 2.f));
                } else {  // swing: lift, tuck, reach forward
                    float u = (q - 0.5f) / 0.5f;
                    ank = {x, 0.14f + 0.26f * std::sin(u * PI) * (1.f - 0.25f * u), mixf(-0.32f, 0.3f, smoothstep(0.f, 1.f, u))};
                    pitch = mixf(45, -18, smoothstep(0.1f, 1.f, u));
                }
                // heel strike and toe-off roll the foot: lift the ankle so the sole stays on the ground
                ank.y += 0.0012f * std::max(0.f, -pitch - 6) + 0.0025f * std::max(0.f, pitch - 6);
                foot(a, p, side, ank, side * 6.f, pitch, 6);
            };
            leg(1, ph);
            leg(-1, std::fmod(ph + 0.5f, 1.f));
            s.r("pelvis", 0, -8 * std::cos(2 * PI * ph), 3 * std::sin(2 * PI * ph));
        };
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float bob = -0.035f + 0.04f * std::cos(4 * PI * (t - 0.32f));
            s.t("root", 0, bob, 0);
            s.r("spine", 7, 0, 0);
            s.r("chest", 12, 9 * std::cos(2 * PI * t), 0);
            s.r("neck", -6, -4 * std::cos(2 * PI * t), 0);
            s.r("head", -8, 0, 0);
            legs(p, t);
            float sw = std::cos(2 * PI * t);
            s.rs("arm", 1, 18 + 32 * sw, 0, 18);
            s.rs("fore", 1, -55 + 15 * sw);
            s.rs("hand", 1, 40, 0, -20);
            s.rs("arm", -1, -38 - 8 * sw, 15, 26);
            s.rs("fore", -1, -85, -20, 0);
            shieldUp(p, -10 + 9 * std::cos(2 * PI * t), 8);
            c.keys.push_back({t, p});
        }
    }
    // attack: wind up over the right shoulder, diagonal cut down to the left, follow through
    {
        Clip& c = a.clip("attack", 12, 18, false, 6);
        Pose p0 = stance(0, 0);
        Pose wind = stance(0.03f, 0);
        {
            Sym s{a, wind};
            s.r("pelvis", 0, 30, 0);
            s.r("spine", -2, 10, 0);
            s.r("chest", -6, 26, -4);
            s.r("head", 2, -40, 0);
            s.rs("arm", 1, -150, 25, 40);
            s.rs("fore", 1, -95);
            s.rs("hand", 1, 25, 0, 30);
            s.rs("arm", -1, -55, 10, 42);
            s.rs("fore", -1, -70, -10, 0);
            foot(a, wind, -1, {-0.2f, 0.09f, 0.17f}, 25, 0, 8);
            foot(a, wind, 1, {0.17f, 0.09f, -0.2f}, 40, 0, 8);
            shieldUp(wind, 10, 0, -10);
        }
        Pose strike = stance(0.09f, 0);
        {
            Sym s{a, strike};
            s.t("root", 0, -0.13f, 0.1f);
            s.r("pelvis", 6, -18, 0);
            s.r("spine", 12, -12, 0);
            s.r("chest", 14, -26, 6);
            s.r("head", -10, 20, 0);
            s.rs("arm", 1, -70, -30, -5);
            s.rs("fore", 1, -15);
            s.rs("hand", 1, 10, 0, 10);
            s.rs("arm", -1, -15, 0, 35);
            s.rs("fore", -1, -60, -20, 0);
            foot(a, strike, -1, {-0.22f, 0.09f, 0.3f}, 10, 0, 10);
            foot(a, strike, 1, {0.17f, 0.09f, -0.22f}, 40, 0, 8);
            shieldUp(strike, -45, 10, 0);
        }
        Pose follow = strike;
        {
            Sym s{a, follow};
            s.r("chest", 16, -40, 6);
            s.r("spine", 14, -20, 0);
            s.rs("arm", 1, -35, -50, -15);
            s.rs("fore", 1, -20);
            s.rs("hand", 1, 25, 0, 20);
            shieldUp(follow, -55, 10, 0);
        }
        c.keys = {{0.f, p0},
                  {3.f / 11, wind, 0.6f},
                  {4.5f / 11, wind, 1.f, 2.2f},
                  {6.f / 11, strike, 0.f, 0.8f},
                  {7.5f / 11, follow, 0.8f},
                  {1.f, p0, 1.f}};
    }
    // cast: raise the sword high, then drive it down into the ground (Earthsplitter)
    {
        Clip& c = a.clip("cast", 10, 16, false, 5);
        Pose p0 = stance(0, 0);
        Pose up = stance(-0.02f, 0);
        {
            Sym s{a, up};
            s.r("pelvis", 0, 4, 0);
            s.r("spine", -6, 0, 0);
            s.r("chest", -10, 0, 0);
            s.r("head", -18, -6, 0);
            s.rs("arm", 1, -165, 10, 10);
            s.rs("fore", 1, -15);
            s.rs("hand", 1, -70, 0, 0);
            s.rs("arm", -1, -20, 0, 55);
            s.rs("fore", -1, -50, -10, 0);
            shieldUp(up, -60, -10, 0);
            up.glow = 1.6f;
        }
        Pose slam = stance(0.2f, 0);
        {
            Sym s{a, slam};
            s.t("root", 0, -0.22f, 0.06f);  // the sword bites ~20 cm into the ground
            s.r("pelvis", 10, 4, 0);
            s.r("spine", 18, 0, 0);
            s.r("chest", 20, -4, 0);
            s.r("head", -20, 0, 0);
            s.rs("arm", 1, -78, 0, -8);
            s.rs("fore", 1, -10);
            s.rs("hand", 1, 105, 0, 0);
            s.rs("arm", -1, -10, 0, 50);
            s.rs("fore", -1, -60, -10, 0);
            foot(a, slam, -1, {-0.24f, 0.09f, 0.22f}, 18, 0, 14);
            foot(a, slam, 1, {0.22f, 0.09f, -0.24f}, 35, 0, 14);
            shieldUp(slam, -50, 15, 0);
        }
        c.keys = {{0.f, p0}, {3.f / 9, up, 0.5f}, {4.f / 9, up, 1.f, 2.5f}, {5.f / 9, slam, 0.f},
                  {7.f / 9, slam, 1.f}, {1.f, p0, 0.6f}};
    }
    // death: struck, knees buckle, topples onto his back while the feet slide forward (the body ends
    // up lying across the spot he stood on, so it stays inside the sprite cell)
    {
        Clip& c = a.clip("death", 10, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.02f, -0.05f);
            s.r("spine", -12, 10, 0);
            s.r("chest", -18, 16, 0);
            s.r("head", -28, 0, 0);
            s.rs("arm", 1, -50, 0, 45);
            s.rs("fore", 1, -20);
            s.rs("arm", -1, -25, 0, 45);
            s.rs("fore", -1, -50, -10, 0);
            shieldUp(hit, -40, -10, 0);
        }
        Pose buckle = a.pose();
        {
            Sym s{a, buckle};
            s.t("root", 0.04f, -0.16f, 0.12f);
            s.r("root", -18, 10, 0);
            s.r("pelvis", -10, 10, 0);
            s.r("spine", -8, 6, 0);
            s.r("chest", -10, 10, 0);
            s.r("head", -15, 15, 0);
            s.rs("arm", 1, -60, 0, 55);
            s.rs("fore", 1, -30);
            s.rs("hand", 1, 40, 0, 0);
            s.rs("arm", -1, -30, 0, 50);
            s.rs("fore", -1, -50, -10, 0);
            s.both("thigh", -45, 0, 6);
            s.both("shin", 70);
            s.both("foot", -10);
            shieldUp(buckle, -50, -30, 0);
        }
        Pose falling = buckle;
        {
            Sym s{a, falling};
            s.t("root", 0.22f, -0.02f, 0.45f);
            s.r("root", -62, 24, 0);
            s.r("spine", -6, 4, 0);
            s.r("chest", -6, 8, 0);
            s.rs("arm", 1, -80, 0, 70);
            s.rs("arm", -1, -40, 0, 60);
            s.both("thigh", -35, 0, 8);
            s.both("shin", 45);
            shieldUp(falling, -50, -60, 0);
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.5f, 0.2f, 0.72f);
            s.r("root", -90, 35, 0);
            s.r("spine", -3, 0, 3);
            s.r("chest", -3, 6, 0);
            s.r("head", -12, 28, 0);
            s.rs("arm", 1, -15, 0, 62);
            s.rs("fore", 1, -18);
            s.rs("hand", 1, 88, 0, 8);  // the sword lies flat on the ground, in line with the arm
            s.rs("arm", -1, -10, 0, 48);
            s.rs("fore", -1, -30, -10, 0);
            s.rs("thigh", 1, -42, 0, 10);
            s.rs("shin", 1, 75);
            s.rs("foot", 1, 20);
            s.rs("thigh", -1, -10, 0, 8);
            s.rs("shin", -1, 18);
            s.rs("foot", -1, 30);
            shieldUp(down, -30, -88, 0);
        }
        Pose bounce = down;
        Sym{a, bounce}.t("root", 0.5f, 0.25f, 0.72f).r("root", -83, 35, 0);
        c.keys = {{0.f, p0},          {1.f / 9, hit, 0.3f},  {3.f / 9, buckle, 0.2f}, {5.f / 9, falling, 0.f, 1.5f},
                  {6.5f / 9, down, 0.f}, {7.5f / 9, bounce, 0.5f}, {1.f, down, 1.f}};
    }
}
FORGE_ASSET("hero1", build);
