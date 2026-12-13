// neutral_drake - Elder River Drake. A heavy, low-slung wingless quadruped drake with
// slate blue-green armored scales, a serrated bone horn ridge from brow to tail,
// heavy clawed splayed limbs, and a glowing orange-gold throat that flares as it spits
// a gout of flame and steam.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int scale, ridge, belly, bone, throat, flame, eye, dark, team;
};
constexpr float GY = 0.14f;

// Layered river-drake hide: overlapping diamond scale relief, darker dorsal ridges,
// lighter ribbed belly scutes underneath.
D drakeSkin(float d, v3 p, const Mats& m, uint32_t seed, float bellyY = -0.10f, bool dorsal = true) {
    float s1 = std::sin(p.z * 36.f + p.x * 32.f + 0.6f * std::sin(p.y * 18.f));
    float s2 = std::sin(p.z * 36.f - p.x * 32.f + 0.6f * std::sin(p.y * 18.f));
    float scales = smoothstep(0.15f, 0.9f, s1 * s2);
    float dOut = d;
    if (p.y > bellyY) {
        dOut -= 0.0035f * scales;
    } else {
        float scute = std::sin(p.z * 32.f);
        dOut += 0.003f * smoothstep(0.35f, 0.92f, scute);
    }
    D r{dOut, m.scale};
    if (p.y < bellyY) {
        r.m = m.belly;
    } else if (dorsal && (p.y > 0.12f || (std::fabs(p.x) < 0.09f && p.y > 0.04f))) {
        if (fbm(p * 11.f, 2, seed) > -0.14f) r.m = m.ridge;
    }
    if (r.m == m.scale && fbm(p * 18.f, 2, seed + 13u) > 0.34f) r.m = m.ridge;
    return r;
}

// Swept-back curved dorsal bone horn along the spine.
float spineHorn(v3 p, v3 base, float h, float back, float r0, float r1 = 0.007f) {
    v3 mid = base + v3(0, h * 0.54f, -back * 0.35f);
    v3 tip = base + v3(0, h, -back);
    return rcone3(p, base, mid, tip, r0, r0 * 0.64f, r1, 0.009f);
}

D chestPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    // Heavy, broad muscular low-slung ribcage and hunched drake shoulders
    float d = ellipsoid(p - v3(0, 0.02f, -0.05f), {0.385f, 0.285f, 0.46f});
    d = smin(d, ellipsoid(p - v3(0, 0.07f, 0.18f), {0.35f, 0.26f, 0.28f}), 0.095f);
    // Powerful shoulder crests and keel sternum
    d = smin(d, ellipsoid(q - v3(0.27f, 0.07f, 0.13f), {0.165f, 0.175f, 0.24f}), 0.075f);
    d = smin(d, ellipsoid(p - v3(0, -0.19f, 0.16f), {0.20f, 0.105f, 0.26f}), 0.065f);
    D r = drakeSkin(d, p, m, 11u, -0.14f, true);
    // Dorsal ridge sockets & four bold curved bone shoulder spines
    static const float zs[4] = {-0.31f, -0.13f, 0.06f, 0.24f};
    static const float hs[4] = {0.23f, 0.29f, 0.28f, 0.22f};
    for (int i = 0; i < 4; i++) {
        v3 b{0, 0.22f + 0.035f * (i == 1 || i == 2), zs[i]};
        r = SU(r, ellipsoid(p - b, {0.065f, 0.042f, 0.068f}), m.ridge, 0.022f);
        r = U(r, spineHorn(p, b + v3(0, 0.01f, 0), hs[i], hs[i] * 0.56f, 0.042f, 0.008f), m.bone);
    }
    // Armored bone shoulder spurs flaring out along the flanks
    for (int i = 0; i < 3; i++) {
        float z = -0.14f + 0.18f * i;
        r = U(r, rcone(q, {0.35f, 0.10f, z}, {0.44f, 0.15f, z - 0.08f}, 0.034f, 0.009f), m.bone);
    }
    // Glowing heat-cracks creeping down from the throat onto the upper sternum
    float glowSeam = ellipsoid(p - v3(0, -0.16f, 0.36f), {0.13f, 0.075f, 0.11f});
    r = Paint(r, glowSeam, m.throat);
    return r;
}

D teamCollar(v3 p, const Mats& m) {
    // Weathered neutral bronze/leather harness plates framing the base of the drake's neck
    v3 q = mirrorX(p);
    float band = std::max(std::fabs(p.z - 0.34f + p.y * 0.30f) - 0.036f,
                          std::fabs(length(v2(p.x * 0.86f, (p.y - 0.04f) * 1.02f)) - 0.275f) - 0.020f);
    float clasp = rbox(q - v3(0.28f, 0.09f, 0.30f), {0.040f, 0.058f, 0.046f}, 0.012f);
    return {std::min(band, clasp), m.team};
}

D abdomenPart(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.01f, 0.0f), {0.31f, 0.24f, 0.44f});
    D r = drakeSkin(d, p, m, 17u, -0.12f, true);
    static const float zs[3] = {-0.21f, 0.0f, 0.21f};
    static const float hs[3] = {0.19f, 0.21f, 0.22f};
    for (int i = 0; i < 3; i++) {
        v3 b{0, 0.20f, zs[i]};
        r = SU(r, ellipsoid(p - b, {0.052f, 0.034f, 0.058f}), m.ridge, 0.02f);
        r = U(r, spineHorn(p, b + v3(0, 0.008f, 0), hs[i], hs[i] * 0.55f, 0.035f, 0.008f), m.bone);
    }
    return r;
}

D haunchPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.0f, -0.02f), {0.335f, 0.245f, 0.36f});
    d = smin(d, ellipsoid(q - v3(0.25f, -0.02f, -0.03f), {0.165f, 0.19f, 0.24f}), 0.065f);
    D r = drakeSkin(d, p, m, 23u, -0.13f, true);
    for (int i = 0; i < 2; i++) {
        v3 b{0, 0.21f - 0.02f * i, 0.10f - 0.20f * i};
        r = SU(r, ellipsoid(p - b, {0.048f, 0.032f, 0.054f}), m.ridge, 0.02f);
        r = U(r, spineHorn(p, b + v3(0, 0.008f, 0), 0.18f - 0.02f * i, 0.10f, 0.032f, 0.008f), m.bone);
    }
    return r;
}

D neckPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    // Thick, arched serpentine drake neck sloping up and forward
    float core = rcone3(p, {0, -0.12f, -0.14f}, {0, 0.06f, 0.08f}, {0, 0.22f, 0.28f}, 0.235f, 0.19f, 0.16f, 0.04f);
    // Swollen glowing throat pouch (gular sac) hanging beneath and visible from the sides
    float sac = ellipsoid(rot(p - v3(0, -0.08f, 0.15f), v3(-26, 0, 0)), {0.19f, 0.155f, 0.225f});
    float d = smin(core, sac, 0.05f);
    D r = drakeSkin(d, p, m, 29u, -0.05f, true);

    // Orange-gold glowing throat plates and lateral gill vents
    v3 sp = rot(p - v3(0, -0.08f, 0.15f), v3(-26, 0, 0));
    float glowMask = ellipsoid(sp - v3(0, -0.025f, 0.02f), {0.175f, 0.135f, 0.195f});
    float ribs = std::sin(sp.z * 46.f);
    if (glowMask < 0.0f && sp.y < 0.055f) {
        r.m = (ribs > -0.15f) ? m.throat : m.flame;
        r.d -= 0.0045f * smoothstep(0.0f, 0.8f, ribs);
    }
    // Side thermal gills so the orange-gold throat flare reads strongly from side & 3/4 views
    for (int i = 0; i < 3; i++) {
        float t = i / 2.f;
        v3 a{0.135f, -0.02f + 0.11f * t, 0.02f + 0.11f * t};
        v3 b{0.180f, -0.10f + 0.10f * t, 0.06f + 0.11f * t};
        float gill = capsule(q, a, b, 0.020f);
        r = Carve(r, gill, m.flame);
    }
    // Three dorsal nape spines along the back of the neck
    for (int i = 0; i < 3; i++) {
        float t = i / 2.f;
        v3 base{0, mixf(0.10f, 0.28f, t), mixf(-0.08f, 0.14f, t)};
        r = U(r, spineHorn(p, base, 0.19f - 0.02f * i, 0.11f, 0.032f, 0.007f), m.bone);
    }
    return r;
}

D headPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    // Heavy horned drake skull + broad armored snout
    float cranium = ellipsoid(p - v3(0, 0.07f, 0.01f), {0.185f, 0.14f, 0.195f});
    float snout = rcone3(p, {0, 0.05f, 0.07f}, {0, 0.04f, 0.25f}, {0, 0.02f, 0.42f}, 0.155f, 0.12f, 0.076f, 0.024f);
    snout = std::max(snout, -(p.y + 0.034f));
    float brow = capsule(q, {0.06f, 0.145f, 0.05f}, {0.165f, 0.135f, 0.19f}, 0.042f);
    float cheek = ellipsoid(q - v3(0.155f, 0.005f, 0.02f), {0.075f, 0.082f, 0.125f});
    float d = smin(smin(cranium, snout, 0.045f), brow, 0.028f);
    d = smin(d, cheek, 0.035f);
    float mouthCavity = ellipsoid(p - v3(0, -0.045f, 0.22f), {0.095f, 0.06f, 0.19f});
    D r = drakeSkin(d, p, m, 31u, -0.06f, true);
    r = Carve(r, mouthCavity, m.throat);

    // Swept-back twin brow horns (signature drake silhouette from every angle)
    float horn = rcone3(q, {0.105f, 0.16f, -0.01f}, {0.175f, 0.26f, -0.16f}, {0.22f, 0.37f, -0.35f}, 0.048f, 0.032f, 0.008f, 0.016f);
    r = U(r, horn, m.bone);
    // Cheek horns, crown crest spike, and nasal horn
    r = U(r, rcone(q, {0.16f, 0.01f, -0.03f}, {0.255f, 0.06f, -0.20f}, 0.032f, 0.007f), m.bone);
    r = U(r, spineHorn(p, {0, 0.18f, -0.05f}, 0.175f, 0.12f, 0.030f, 0.007f), m.bone);
    r = U(r, rcone(p, {0, 0.082f, 0.36f}, {0, 0.15f, 0.33f}, 0.026f, 0.006f), m.bone);

    // Deep-set glowing amber-gold eyes beneath the brow
    r = Carve(r, ellipsoid(q - v3(0.130f, 0.098f, 0.145f), {0.044f, 0.030f, 0.044f}), m.dark);
    r = U(r, ellipsoid(q - v3(0.135f, 0.096f, 0.150f), {0.026f, 0.019f, 0.028f}), m.eye);

    // Steaming nostrils
    r = Carve(r, ellipsoid(q - v3(0.044f, 0.062f, 0.405f), {0.017f, 0.016f, 0.021f}), m.dark);

    // Upper fangs
    for (int i = 0; i < 4; i++) {
        float z = 0.15f + 0.074f * i;
        float x = mixf(0.115f, 0.060f, i / 3.f);
        float len = (i == 2) ? 0.060f : 0.044f;
        r = U(r, rcone(q, {x, -0.015f, z}, {x * 0.94f, -0.015f - len, z + 0.010f}, 0.016f, 0.0035f), m.bone);
    }
    return r;
}

D jawPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float base = rcone3(p, {0, 0.005f, 0.02f}, {0, -0.028f, 0.18f}, {0, -0.018f, 0.34f}, 0.12f, 0.095f, 0.056f, 0.018f);
    base = std::max(base, p.y - 0.022f);
    float chin = ellipsoid(p - v3(0, -0.052f, 0.19f), {0.098f, 0.058f, 0.155f});
    float d = smin(base, chin, 0.024f);
    D r = drakeSkin(d, p, m, 37u, -0.01f, false);
    float inner = ellipsoid(p - v3(0, 0.030f, 0.16f), {0.078f, 0.036f, 0.155f});
    r = Carve(r, inner, m.flame);
    float chinGlow = ellipsoid(p - v3(0, -0.078f, 0.13f), {0.078f, 0.042f, 0.12f});
    r = Paint(r, chinGlow, m.throat);
    r = U(r, rcone(p, {0, -0.058f, 0.28f}, {0, -0.105f, 0.22f}, 0.025f, 0.006f), m.bone);
    for (int i = 0; i < 3; i++) {
        float z = 0.13f + 0.080f * i;
        float x = mixf(0.086f, 0.046f, i / 2.f);
        r = U(r, rcone(q, {x, 0.005f, z}, {x * 0.92f, 0.050f, z + 0.006f}, 0.013f, 0.003f), m.bone);
    }
    return r;
}

// Short fiery gout of flame/steam tucked completely inside the skull/throat cavity at rest,
// then surging forward past the wide-open jaws at attack & cast release.
D breathPart(v3 p, const Mats& m) {
    float core = ellipsoid(p - v3(0, 0.0f, 0.04f), {0.062f, 0.044f, 0.105f});
    float plume = rcone3(p, {0, 0, -0.02f}, {0, 0.008f, 0.11f}, {0, 0.015f, 0.26f}, 0.052f, 0.068f, 0.018f, 0.02f);
    float d = smin(core, plume, 0.025f);
    // Billowing flame-tongue ripples
    d += 0.007f * std::sin(p.z * 42.f + p.x * 34.f) * std::cos(p.y * 38.f);
    D r{d, m.throat};
    if (p.z < 0.14f && length(v2(p.x, p.y)) < 0.048f) r.m = m.flame;
    return r;
}

D legUpper(v3 p, float L, float r, const Mats& m, uint32_t seed, bool hind) {
    float d = rcone3(p, {0, 0.03f, 0}, {0.04f, -L * 0.42f, hind ? -0.03f : 0.02f}, {0, -L, 0},
                     r * 1.08f, r * 1.12f, r * 0.72f, 0.032f);
    if (hind) d = smin(d, ellipsoid(p - v3(0.035f, -L * 0.25f, -0.02f), {r * 1.30f, L * 0.40f, r * 1.42f}), 0.05f);
    D out = drakeSkin(d, p, m, seed, -1.f, false);
    out = U(out, rcone(p, {r * 0.65f, -L * 0.72f, -0.02f}, {r * 1.25f, -L * 0.64f, -0.09f}, 0.029f, 0.007f), m.bone);
    return out;
}

D legLower(v3 p, float L, float r, const Mats& m, uint32_t seed) {
    float d = rcone3(p, {0, 0.02f, 0}, {0.02f, -L * 0.45f, 0.02f}, {0, -L, 0},
                     r * 0.98f, r * 0.94f, r * 0.70f, 0.026f);
    D out = drakeSkin(d, p, m, seed, -1.f, false);
    out = U(out, rcone(p, {r * 0.55f, -L * 0.26f, -0.01f}, {r * 0.98f, -L * 0.16f, -0.06f}, 0.022f, 0.007f), m.bone);
    return out;
}

D drakeFoot(v3 p, const Mats& m, uint32_t seed) {
    float d = ellipsoid(p - v3(0, -0.075f, 0.045f), {0.118f, 0.075f, 0.135f});
    static const float tx[3] = {-0.086f, 0.0f, 0.086f};
    static const float tz[3] = {0.155f, 0.188f, 0.155f};
    for (int i = 0; i < 3; i++) {
        d = smin(d, capsule(p, {tx[i] * 0.45f, -0.095f, 0.04f}, {tx[i], -0.105f, tz[i]}, 0.040f), 0.024f);
    }
    d = std::max(d, -(p.y + GY));
    D r = drakeSkin(d, p, m, seed, -0.11f, false);
    for (int i = 0; i < 3; i++) {
        float c = rcone(p, {tx[i], -0.100f, tz[i] + 0.015f}, {tx[i] * 1.15f, -0.128f, tz[i] + 0.095f}, 0.020f, 0.005f);
        c = std::max(c, -(p.y + GY));
        r = U(r, c, m.bone);
    }
    return r;
}

D tailSeg(v3 p, float len, float r0, float r1, const Mats& m, int seg) {
    float d = rcone3(p, {0, 0.01f, 0.04f}, {0, -0.02f, -len * 0.5f}, {0, -0.03f, -len},
                     r0, (r0 + r1) * 0.53f, r1, 0.030f);
    D r = drakeSkin(d, p, m, 71u + seg * 7u, -r0 * 0.45f, true);
    int nSpines = (seg == 2) ? 3 : 2;
    for (int i = 0; i < nSpines; i++) {
        float u = (i + 0.42f) / nSpines;
        float rad = mixf(r0, r1, u);
        float sh = mixf(0.155f, 0.085f, (seg * 0.34f + u * 0.30f));
        v3 b{0, rad * 0.72f - 0.02f * u, -u * len};
        r = U(r, spineHorn(p, b, sh, sh * 0.62f, std::max(0.016f, rad * 0.24f), 0.006f), m.bone);
    }
    if (seg == 2) {
        static const v2 fin[] = {{-0.06f, 0.01f}, {-0.24f, 0.11f}, {-0.42f, 0.085f}, {-0.50f, -0.01f},
                                 {-0.40f, -0.075f}, {-0.14f, -0.04f}};
        float f2 = poly2(v2(p.z, p.y), fin, 6);
        float fd = extrude(f2 + 0.005f, p.x, 0.015f) - 0.005f;
        r = U(r, fd, m.ridge);
    }
    return r;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 41;
    a.anchor = {96, 122};
    a.worldHeight = 86;
    a.lineDepth = 0.065f;
    a.modelHeight = 1.78f;
    a.triBudget = 5600;
    a.texSize = 1024;
    a.meshVoxel = 0.0056f;
    a.meshErr = 0.055f;
    a.aoRadius = 0.13f;
    a.teamColor = rgb(0x9e8b66);  // warm weathered bronze neutral trim

    Mats m;
    // Slate blue-green river-drake scales (balanced midtone so both 3D glTF and 2D sprites read richly)
    Material sc = skin(rgb(0x4c7a86), rgb(0x2e4e59));
    sc.vary = 0.34f;
    sc.varyScale = 9.f;
    sc.grain = 0.08f;
    sc.grainScale = 120.f;
    sc.spec = 0.20f;
    sc.gloss = 22.f;
    sc.edge = 0.38f;
    sc.top = rgb(0x6398a0);
    sc.topAmt = 0.25f;
    m.scale = a.mat(sc);

    Material rg = skin(rgb(0x2e4e5a), rgb(0x1f3640));
    rg.spec = 0.24f;
    rg.gloss = 26.f;
    rg.edge = 0.44f;
    rg.top = rgb(0x497682);
    rg.topAmt = 0.22f;
    m.ridge = a.mat(rg);

    Material bl = skin(rgb(0x749692), rgb(0x527272));
    bl.spec = 0.14f;
    bl.gloss = 16.f;
    bl.grain = 0.07f;
    m.belly = a.mat(bl);

    Material bn = stone(rgb(0xcbc0a0), rgb(0x8a7d60));
    bn.spec = 0.18f;
    bn.gloss = 20.f;
    bn.edge = 0.48f;
    bn.grain = 0.06f;
    m.bone = a.mat(bn);

    m.throat = a.mat(glow(rgb(0xff8c1a), 1.75f, 0.85f, true));
    m.flame = a.mat(glow(rgb(0xffd03c), 2.45f, 1.0f, true));
    m.eye = a.mat(glow(rgb(0xffbc2e), 1.6f, 0.45f, true));
    m.dark = a.mat(flat(rgb(0x141819)));

    Material tm = leather(rgb(0xd0d0d0));
    tm.albedo2 = rgb(0x909090);
    tm.team = true;
    m.team = a.mat(tm);

    // ---- skeleton
    a.bone("root", "", {0, 0, 0});
    a.bone("pelvis", "root", {0, 0.78f, -0.48f});
    a.bone("spine", "pelvis", {0, 0.04f, 0.46f});
    a.bone("chest", "spine", {0, 0.12f, 0.46f});
    a.bone("neck", "chest", {0, 0.16f, 0.36f});
    a.bone("head", "neck", {0, 0.24f, 0.30f});
    a.bone("jaw", "head", {0, -0.055f, 0.04f});
    a.bone("breath", "head", {0, -0.005f, 0.04f});
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.bone("fl_up" + x, "chest", {s * 0.35f, -0.06f, 0.14f});
        a.bone("fl_lo" + x, "fl_up" + x, {0, -0.37f, 0});
        a.bone("fl_paw" + x, "fl_lo" + x, {0, -0.42f, 0});
        a.bone("hd_up" + x, "pelvis", {s * 0.33f, -0.04f, -0.04f});
        a.bone("hd_lo" + x, "hd_up" + x, {0, -0.35f, 0});
        a.bone("hd_paw" + x, "hd_lo" + x, {0, -0.37f, 0});
    }
    a.bone("tail0", "pelvis", {0, 0.01f, -0.26f});
    a.bone("tail1", "tail0", {0, -0.04f, -0.40f});
    a.bone("tail2", "tail1", {0, -0.04f, -0.38f});

    // ---- parts (generous bounds so nothing pokes out or leaves open edges)
    a.part("haunch", "pelvis", {-0.45f, -0.30f, -0.44f}, {0.45f, 0.46f, 0.40f},
           [=](v3 p) { return haunchPart(p, m); }, 0, 0.07f);
    a.part("abdomen", "spine", {-0.36f, -0.29f, -0.50f}, {0.36f, 0.48f, 0.50f},
           [=](v3 p) { return abdomenPart(p, m); }, 0, 0.07f);
    a.part("chest", "chest", {-0.50f, -0.35f, -0.58f}, {0.50f, 0.62f, 0.52f},
           [=](v3 p) { return chestPart(p, m); }, 0, 0.07f);
    a.part("team_collar", "chest", {-0.38f, -0.30f, 0.14f}, {0.38f, 0.38f, 0.50f},
           [=](v3 p) { return teamCollar(p, m); }, 2).team = true;
    a.part("neck", "neck", {-0.30f, -0.38f, -0.44f}, {0.30f, 0.56f, 0.52f},
           [=](v3 p) { return neckPart(p, m); }, 0, 0.045f);
    a.part("head", "head", {-0.32f, -0.18f, -0.44f}, {0.32f, 0.46f, 0.52f},
           [=](v3 p) { return headPart(p, m); }, 1);
    a.part("jaw", "jaw", {-0.18f, -0.16f, -0.12f}, {0.18f, 0.10f, 0.42f},
           [=](v3 p) { return jawPart(p, m); }, 3);
    a.part("breath", "breath", {-0.12f, -0.10f, -0.12f}, {0.12f, 0.10f, 0.32f},
           [=](v3 p) { return breathPart(p, m); }, 4).tag = "loose";

    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("fl_up" + x, "fl_up" + x, {-0.21f, -0.48f, -0.20f}, {0.21f, 0.18f, 0.18f},
               [=](v3 p) { return legUpper(mir(p), 0.37f, 0.108f, m, s > 0 ? 41u : 43u, false); }, 0, 0.032f);
        a.part("fl_lo" + x, "fl_lo" + x, {-0.17f, -0.50f, -0.16f}, {0.17f, 0.14f, 0.15f},
               [=](v3 p) { return legLower(mir(p), 0.42f, 0.086f, m, s > 0 ? 47u : 49u); }, 0, 0.026f);
        a.part("fl_paw" + x, "fl_paw" + x, {-0.18f, -0.18f, -0.14f}, {0.18f, 0.05f, 0.34f},
               [=](v3 p) { return drakeFoot(mir(p), m, s > 0 ? 53u : 55u); }, 1);
        a.part("hd_up" + x, "hd_up" + x, {-0.24f, -0.46f, -0.23f}, {0.24f, 0.20f, 0.22f},
               [=](v3 p) { return legUpper(mir(p), 0.35f, 0.125f, m, s > 0 ? 59u : 61u, true); }, 0, 0.036f);
        a.part("hd_lo" + x, "hd_lo" + x, {-0.16f, -0.45f, -0.15f}, {0.16f, 0.13f, 0.14f},
               [=](v3 p) { return legLower(mir(p), 0.37f, 0.082f, m, s > 0 ? 63u : 67u); }, 0, 0.026f);
        a.part("hd_paw" + x, "hd_paw" + x, {-0.18f, -0.18f, -0.14f}, {0.18f, 0.05f, 0.34f},
               [=](v3 p) { return drakeFoot(mir(p), m, s > 0 ? 71u : 73u); }, 1);
    }
    a.part("tail0", "tail0", {-0.26f, -0.26f, -0.58f}, {0.26f, 0.38f, 0.26f},
           [=](v3 p) { return tailSeg(p, 0.40f, 0.168f, 0.128f, m, 0); }, 0, 0.04f);
    a.part("tail1", "tail1", {-0.20f, -0.22f, -0.56f}, {0.20f, 0.32f, 0.20f},
           [=](v3 p) { return tailSeg(p, 0.38f, 0.128f, 0.088f, m, 1); }, 0, 0.032f);
    a.part("tail2", "tail2", {-0.15f, -0.18f, -0.58f}, {0.15f, 0.24f, 0.15f},
           [=](v3 p) { return tailSeg(p, 0.42f, 0.088f, 0.036f, m, 2); }, 1);

    // ---- IK & stance helpers
    auto legAt = [&](Pose& p, const std::string& prefix, int side, v3 target, float yaw, float pitch, bool hind) {
        std::string x = side > 0 ? "_r" : "_l";
        v3 hint = rotY(yaw + (hind ? -side * 22.f : side * 24.f)) * v3(1, 0, 0);
        ik(a, p, prefix + "_up" + x, prefix + "_lo" + x, prefix + "_paw" + x, target, hind ? 1 : -1, hint);
        orient(a, p, prefix + "_paw" + x, rotY(yaw) * rotX(pitch));
    };

    auto plantAll = [&](Pose& p, float flZOff = 0, float hdZOff = 0) {
        for (int side : {1, -1}) {
            legAt(p, "fl", side, {side * 0.46f, GY, 0.54f + flZOff + (side > 0 ? 0.06f : -0.04f)}, side * 14.f, 0, false);
            legAt(p, "hd", side, {side * 0.44f, GY, -0.54f + hdZOff + (side < 0 ? 0.06f : -0.04f)}, side * 16.f, 0, true);
        }
    };

    auto stance = [&](float crouch, float breath, float phase) {
        Pose p = a.pose();
        Sym s{a, p};
        float sw = std::sin(phase * 2.f * PI);
        s.t("root", 0.02f * sw, -crouch, 0);
        s.r("pelvis", 3 + breath * 1.5f, -2 * sw, 1.5f * sw);
        s.r("spine", -2 - breath, 3 * sw, 0);
        s.r("chest", 2 + breath * 1.5f, 3 * sw, 0);
        s.r("neck", -4 - breath * 2.5f, -4 * sw, 0);
        s.r("head", 5 + breath * 2.f, 7 * sw, 0);
        s.r("jaw", 4 + 3 * breath, 0, 0);
        s.t("breath", 0, 0.03f, -0.06f);  // tucked invisibly inside skull cavity
        plantAll(p);
        // Heavy low-slung reptilian S-curve tail skimming low above the ground (no upward curl!)
        s.r("tail0", -24 + 2 * breath, 22 + 12 * sw, 0);
        s.r("tail1", 8, -32 + 16 * std::sin(phase * 2.f * PI - 0.8f), 0);
        s.r("tail2", 6, 20 + 18 * std::sin(phase * 2.f * PI - 1.6f), 0);
        p.glow = 0.85f + 0.30f * breath;
        return p;
    };

    // ---- idle (16f @ 10fps, loop)
    {
        Clip& c = a.clip("idle", 16, 10, true);
        c.hide = {"loose"};
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            float br = 0.5f + 0.5f * std::sin(t * 2.f * PI);
            c.keys.push_back({t, stance(0.055f + 0.015f * br, br, t)});
        }
    }

    // ---- run (14f @ 15fps, loop): heavy low-slung reptilian trot with lateral spine sway
    {
        Clip& c = a.clip("run", 14, 15, true);
        c.hide = {"loose"};
        c.travel = {0, 0, 3.8f};
        auto gait = [&](Pose& p, const std::string& prefix, int side, float q, float baseZ, bool hind) {
            v3 at;
            float pitch = 0;
            float xOut = side * (hind ? 0.44f : 0.46f);
            if (q < 0.52f) {
                float u = q / 0.52f;
                at = {xOut, GY + 0.020f * u * u, baseZ + mixf(0.28f, -0.28f, u)};
                pitch = mixf(-6.f, 18.f, u * u);
            } else {
                float u = (q - 0.52f) / 0.48f;
                at = {xOut, GY + 0.04f + 0.19f * std::sin(u * PI),
                      baseZ + mixf(-0.28f, 0.28f, smoothstep(0.f, 1.f, u))};
                pitch = mixf(20.f, -6.f, smoothstep(0.1f, 1.f, u));
            }
            at.y += 0.0022f * std::max(0.f, pitch) + 0.0012f * std::max(0.f, -pitch);
            legAt(p, prefix, side, at, side * (hind ? 16.f : 14.f), pitch, hind);
        };
        for (int i = 0; i < 10; i++) {
            float t = i / 10.f;
            Pose p = a.pose();
            Sym s{a, p};
            float w = std::sin(2.f * PI * t);
            float c2 = std::cos(4.f * PI * t);
            s.t("root", 0.03f * w, -0.055f + 0.032f * c2, 0);
            s.r("pelvis", 4, 10 * w, 3 * w);
            s.r("spine", -2, -14 * w, 0);
            s.r("chest", 4, 12 * w, -3 * w);
            s.r("neck", -6, -8 * w, 0);
            s.r("head", 4, 4 * w, 0);
            s.r("jaw", 8 + 4 * c2, 0, 0);
            s.t("breath", 0, 0.03f, -0.06f);
            gait(p, "fl", 1, std::fmod(t, 1.f), 0.54f, false);
            gait(p, "hd", -1, std::fmod(t + 0.06f, 1.f), -0.54f, true);
            gait(p, "fl", -1, std::fmod(t + 0.50f, 1.f), 0.54f, false);
            gait(p, "hd", 1, std::fmod(t + 0.56f, 1.f), -0.54f, true);
            s.r("tail0", -22, -20 * w, 0);
            s.r("tail1", 8, -26 * std::sin(2.f * PI * t - 0.7f), 0);
            s.r("tail2", 6, -30 * std::sin(2.f * PI * t - 1.4f), 0);
            p.glow = 0.95f;
            c.keys.push_back({t, p});
        }
    }

    // ---- attack (16f @ 18fps, once, release 9): coils back charging glowing throat, lunges & spits flame gout
    {
        Clip& c = a.clip("attack", 16, 18, false, 9);
        Pose p0 = stance(0.055f, 0.2f, 0);
        Pose draw = stance(0.11f, 1.0f, 0);
        {
            Sym s{a, draw};
            s.t("root", 0, -0.10f, -0.16f);
            s.r("pelvis", -8, 0, 0).r("spine", -6, 0, 0).r("chest", -14, 0, 0);
            s.r("neck", -24, 0, 0).r("head", 20, 0, 0).r("jaw", 20, 0, 0);
            s.t("breath", 0, 0.03f, -0.05f);
            plantAll(draw, -0.02f, -0.04f);
            s.r("tail0", -20, 22, 0).r("tail1", 8, -28, 0).r("tail2", 6, 22, 0);
            draw.glow = 2.2f;
        }
        Pose spit = stance(0.03f, 1.0f, 0);
        {
            Sym s{a, spit};
            s.t("root", 0, -0.04f, 0.12f);
            s.r("pelvis", 4, 0, 0).r("spine", 4, 0, 0).r("chest", 4, 0, 0);
            s.r("neck", -4, 0, 0).r("head", -18, 0, 0).r("jaw", 60, 0, 0);
            s.t("breath", 0, -0.04f, 0.44f);  // bold gout of flame erupts from open jaws
            plantAll(spit, 0.04f, 0.02f);
            s.r("tail0", -20, -24, 0).r("tail1", 8, 22, 0).r("tail2", 6, -20, 0);
            spit.glow = 3.2f;
        }
        Pose follow = spit;
        {
            Sym s{a, follow};
            s.r("head", -12, 4, 0).r("jaw", 48, 0, 0);
            s.t("breath", 0, -0.04f, 0.50f);
            follow.glow = 2.7f;
        }
        Pose recoil = stance(0.07f, 0.5f, 0);
        {
            Sym s{a, recoil};
            s.r("neck", -4, 0, 0).r("head", 4, 0, 0).r("jaw", 16, 0, 0);
            s.t("breath", 0, 0.03f, -0.06f);
            plantAll(recoil);
            recoil.glow = 1.4f;
        }
        c.keys = {
            {0.f, p0},
            {4.f / 15, draw, 0.6f},
            {6.f / 15, draw, 1.f, 2.5f},
            {9.f / 15, spit, 0.f, 0.9f},
            {10.5f / 15, follow, 0.4f},
            {13.f / 15, recoil, 0.5f},
            {1.f, p0, 1.f},
        };
    }

    // ---- cast (14f @ 14fps, once, release 7): crouches, rears forequarters & bellows skyward with blazing throat
    {
        Clip& c = a.clip("cast", 14, 14, false, 7);
        Pose p0 = stance(0.055f, 0.2f, 0);
        Pose crouch = stance(0.14f, 0.8f, 0);
        {
            Sym s{a, crouch};
            s.r("chest", 10, 0, 0).r("neck", 10, 0, 0).r("head", 12, 0, 0).r("jaw", 16, 0, 0);
            s.t("breath", 0, 0.03f, -0.06f);
            plantAll(crouch);  // re-plant feet after rotating chest so paws stay strictly on y=0
            crouch.glow = 1.9f;
        }
        Pose bellow = stance(0.0f, 1.0f, 0);
        {
            Sym s{a, bellow};
            s.t("root", 0, 0.04f, -0.06f);
            s.r("pelvis", -10, 0, 0).r("spine", -12, 0, 0).r("chest", -18, 0, 0);
            s.r("neck", -20, 0, 0).r("head", -26, 0, 0).r("jaw", 58, 0, 0);
            s.t("breath", 0, -0.03f, 0.36f);
            legAt(bellow, "fl", 1, {0.48f, GY + 0.14f, 0.54f}, 22.f, 24.f, false);
            legAt(bellow, "fl", -1, {-0.48f, GY + 0.14f, 0.54f}, -22.f, 24.f, false);
            legAt(bellow, "hd", 1, {0.44f, GY, -0.54f}, 16.f, 0, true);
            legAt(bellow, "hd", -1, {-0.44f, GY, -0.54f}, -16.f, 0, true);
            s.r("tail0", -16, 18, 0).r("tail1", 6, -24, 0).r("tail2", 6, 20, 0);
            bellow.glow = 3.1f;
        }
        Pose hold = bellow;
        Sym{a, hold}.r("head", -22, -6, 0).r("jaw", 52, 0, 0).t("breath", 0, -0.03f, 0.40f);
        hold.glow = 2.8f;
        c.keys = {
            {0.f, p0},
            {4.f / 13, crouch, 0.7f, 1.8f},
            {7.f / 13, bellow, 0.2f},
            {9.5f / 13, hold, 0.5f},
            {1.f, p0, 1.f},
        };
    }

    // ---- death (16f @ 12fps, once): staggers, forelegs buckle, topples heavily onto its flank resting on y=0
    {
        Clip& c = a.clip("death", 16, 12, false);
        c.hide = {"loose"};
        Pose p0 = stance(0.055f, 0.2f, 0);
        Pose hit = stance(0.08f, 0.4f, 0);
        {
            Sym s{a, hit};
            s.r("chest", -10, 10, -10).r("neck", -16, -12, -8).r("head", -20, 14, -12).r("jaw", 36, 0, 0);
            s.t("breath", 0, 0.03f, -0.06f);
            plantAll(hit);
            hit.glow = 1.4f;
        }
        Pose buckle = stance(0.16f, 0.1f, 0);
        {
            Sym s{a, buckle};
            s.r("pelvis", 4, 0, 12).r("chest", 6, -4, 14).r("neck", 10, 6, 12).r("head", 8, 10, 14).r("jaw", 28, 0, 0);
            s.t("breath", 0, 0.03f, -0.06f);
            legAt(buckle, "fl", 1, {0.48f, GY + 0.06f, 0.44f}, 20.f, 0.f, false);
            legAt(buckle, "fl", -1, {-0.46f, GY + 0.02f, 0.48f}, -16.f, 0.f, false);
            legAt(buckle, "hd", 1, {0.46f, GY + 0.06f, -0.46f}, 18.f, 0.f, true);
            legAt(buckle, "hd", -1, {-0.44f, GY + 0.02f, -0.54f}, -16.f, 0.f, true);
            buckle.glow = 0.7f;
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            // Toppled heavily onto its left flank (root rolled 78 deg), resting cleanly on y=0
            s.t("root", 0.14f, 0, 0);
            s.r("root", 0, 0, 78);
            s.r("pelvis", 0, 0, 4).r("spine", 3, -6, 2).r("chest", 4, -8, 2);
            s.r("neck", 6, -10, -4).r("head", 4, -10, -6).r("jaw", 24, 0, 0);
            s.t("breath", 0, 0.03f, -0.06f);
            // Folded legs resting horizontally along the ground (left underside legs angled slightly up so claws lie flat)
            s.rs("fl_up", 1, -34, 10, -14).rs("fl_lo", 1, 56, 0, 0).rs("fl_paw", 1, -24, 0, 14);
            s.rs("fl_up", -1, -32, -12, -24).rs("fl_lo", -1, 52, 0, 0).rs("fl_paw", -1, -20, 0, -18);
            s.rs("hd_up", 1, 28, -10, -12).rs("hd_lo", 1, -46, 0, 0).rs("hd_paw", 1, 22, 0, 14);
            s.rs("hd_up", -1, 26, 10, -24).rs("hd_lo", -1, -44, 0, 0).rs("hd_paw", -1, 20, 0, -18);
            // Tail curled slackly along the floor
            orient(a, down, "tail0", rotY(-26) * rotX(-6));
            orient(a, down, "tail1", rotY(-10) * rotX(-2));
            orient(a, down, "tail2", rotY(14));
            settle(a, down, {
                {"pelvis", 0.36f}, {"spine", 0.33f}, {"chest", 0.44f}, {"neck", 0.28f}, {"head", 0.36f},
                {"fl_lo_r", 0.18f}, {"fl_lo_l", 0.20f}, {"fl_paw_r", 0.24f}, {"fl_paw_l", 0.26f},
                {"hd_lo_r", 0.18f}, {"hd_lo_l", 0.20f}, {"hd_paw_r", 0.24f}, {"hd_paw_l", 0.26f},
                {"tail0", 0.19f}, {"tail1", 0.15f}, {"tail2", 0.12f},
            });
            down.glow = 0.12f;
        }
        Pose tip = kit::lerp(buckle, down, 0.55f);
        settle(a, tip, {
            {"pelvis", 0.35f}, {"chest", 0.42f}, {"head", 0.34f},
            {"fl_lo_r", 0.18f}, {"fl_lo_l", 0.20f}, {"fl_paw_r", 0.24f}, {"fl_paw_l", 0.26f},
            {"hd_lo_r", 0.18f}, {"hd_lo_l", 0.20f}, {"hd_paw_r", 0.24f}, {"hd_paw_l", 0.26f},
            {"tail2", 0.12f},
        });
        Pose slump = down;
        Sym{a, slump}.r("head", 6, -12, -4).r("jaw", 28, 0, 0);
        orient(a, slump, "tail2", rotY(22));
        settle(a, slump, {
            {"pelvis", 0.36f}, {"spine", 0.33f}, {"chest", 0.44f}, {"neck", 0.28f}, {"head", 0.36f},
            {"fl_lo_r", 0.18f}, {"fl_lo_l", 0.20f}, {"fl_paw_r", 0.24f}, {"fl_paw_l", 0.26f},
            {"hd_lo_r", 0.18f}, {"hd_lo_l", 0.20f}, {"hd_paw_r", 0.24f}, {"hd_paw_l", 0.26f},
            {"tail0", 0.19f}, {"tail1", 0.15f}, {"tail2", 0.12f},
        });
        slump.glow = 0.08f;

        c.keys = {
            {0.f, p0},
            {2.f / 15, hit, 0.8f},
            {5.f / 15, buckle, 0.6f, 1.1f},
            {7.5f / 15, tip, 0.3f, 1.0f},
            {10.f / 15, down, 0.8f},
            {12.5f / 15, slump, 0.8f},
            {1.f, slump, 1.f},
        };
    }
}
FORGE_ASSET("neutral_drake", build);
