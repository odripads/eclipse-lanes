// creep_dawn_ranged - Dawn acolyte. A young robed caster in cream and gold with a short team-coloured
// shoulder mantle and tabard, a gold circlet, a gilded sun-halo standing behind the head, and a ball of
// light cupped in the right palm that it hurls overhand. Palette: warm cream (kept below ~0xc8 so it
// does not bleach), gold, warm skin, golden light. Team accents: the mantle and the tabard.
// Authored at adult proportions (about 1.75 m) and scaled to modelHeight by the exporter.
#include "kit_casters.h"
using namespace kit;
using namespace casters;

namespace {
struct Mats {
    int cream, lining, gold, halo, team, skin, hair, eye, mouth, brow, light;
};

// ------------------------------------------------------------------ head (head space)
constexpr float HS = 1.15f;  // creeps read better with a big head
D headRaw(v3 p, const Mats& m) {
    D d = face(p, {m.skin, m.eye, m.mouth, m.brow}, 0.9f, 0.95f);
    // short cropped hair: a cap over the skull, cut straight across the brow
    float cap = ellipsoid(p - v3(0, 0.118f, -0.012f), {0.097f, 0.1f, 0.104f});
    float faceCut = std::max(0.03f - p.z, p.y - (0.135f + 0.18f * std::fabs(p.x)));
    cap = std::max(cap, -faceCut);
    cap += 0.0015f * std::sin(std::atan2(p.x, p.y - 0.05f) * 50.f);
    d = U(d, cap, m.hair);
    // gold circlet with a little sun disc on the brow
    float band = std::max(std::fabs(length(v2(p.x, (p.z + 0.004f) / 1.06f)) - 0.102f) - 0.005f, std::fabs(p.y - 0.14f) - 0.008f);
    d = U(d, band, m.gold);
    v3 s = rot(p - v3(0, 0.152f, 0.106f), v3(-12, 0, 0));
    d = U(d, extrude(length(v2(s.x, s.y)) - 0.019f, s.z, 0.005f) - 0.002f, m.halo);
    return d;
}
D head(v3 p, const Mats& m) {
    D d = headRaw(p / HS, m);
    d.d *= HS;
    return d;
}
// The sun-halo (halo bone space: a ring in the XY plane facing +Z, with alternating long and short rays).
D halo(v3 p, const Mats& m) {
    const float R = 0.16f;
    float ring = torus(v3(p.x, p.z, p.y), R, 0.011f);
    float ang = std::atan2(p.x, p.y);
    const float step = 2 * PI / 16;
    float k = std::round(ang / step);
    float la = ang - k * step;
    float rad = length(v2(p.x, p.y));
    float u = rad * std::cos(la), v = rad * std::sin(la);
    float L = ((int)k & 1) ? 0.035f : 0.065f;
    float w = 0.013f * (1.f - sat((u - R) / L));
    float ray = std::max(std::fabs(v) - w, std::max(R - u, u - (R + L)));
    ray = extrude(ray, p.z, 0.004f) - 0.002f;
    return {std::min(ring, ray), m.halo};
}

// ------------------------------------------------------------------ torso
D yoke(v3 p, const Mats& m) {  // pelvis space: hides the skirt panel tops; its top seam sits under the sash
    float r = 0.122f + 0.04f * smoothstep(0.08f, -0.12f, p.y);
    float e = length(v2(p.x, (p.z + 0.004f) / 0.86f)) - r;
    return {std::max(e, std::max(p.y - 0.088f, -0.2f - p.y)) * 0.9f, m.cream};
}
D sash(v3 p, const Mats& m) {  // pelvis space: a gold-edged cloth sash with a sun buckle
    float rho = length(v2(p.x, (p.z + 0.004f) / 0.86f));
    float d = std::max(rho - 0.133f, std::fabs(p.y - 0.085f) - 0.022f) * 0.9f;
    D r{d, m.lining};
    if (std::fabs(p.y - 0.085f) > 0.015f) r.m = m.gold;
    v3 b = p - v3(0, 0.085f, 0.118f);
    float disc = extrude(length(v2(b.x, b.y)) - 0.027f, b.z, 0.006f) - 0.002f;
    r = U(r, disc, m.halo);
    return r;
}
D abdomen(v3 p, const Mats& m) {  // spine space
    v3 q{p.x, p.y, (p.z - 0.006f) / 0.84f};
    float d = rcone(q, {0, -0.02f, 0}, {0, 0.18f, 0}, 0.118f, 0.124f) * 0.84f;
    D r{d, m.cream};
    if (std::fabs(p.x) < 0.011f && p.z > 0.05f) r.m = m.gold;  // gilded front seam
    return r;
}
D chestPart(v3 p, const Mats& m) {  // chest space
    float e = ellipsoid(p - v3(0, 0.06f, 0.0f), {0.14f, 0.18f, 0.105f});
    D d{e, m.cream};
    if (std::fabs(p.x) < 0.011f && p.z > 0.05f) d.m = m.gold;
    return d;
}
D neckPart(v3 p, const Mats& m) { return {rcone(p, {0, -0.05f, 0.0f}, {0, 0.1f, 0.01f}, 0.046f, 0.04f), m.skin}; }

// Shoulder mantle (chest space): one shell over the shoulders with four rounded lobes, cut into a centre
// piece on the chest and two side pieces on the pad bones that follow the arms. Team cloth; the gold
// hem is a separate part from the same field.
const v3 PAD_AT{0.16f, 0.18f, 0.f};  // pad bone origin in chest space (clav + shoulder)
float mantleShape(v3 p, float extra, float* hemDist) {
    v3 q = p - v3(0, 0.07f, -0.012f);
    float ang = std::atan2(p.x, p.z);
    float fold = 0.005f * std::sin(ang * 14.f) * smoothstep(0.18f, 0.02f, p.y);
    v3 r{0.235f, 0.19f, 0.165f};
    float o = ellipsoid(q, r) - fold;
    float i = ellipsoid(q, r - v3(0.012f)) - fold;
    float lobes = std::pow(std::fabs(std::cos(ang * 2.f)), 3.f);
    float hemY = 0.06f - 0.055f * lobes - 0.02f * std::pow(std::sin(ang), 2.f);
    float neck = 0.086f - length(v2(p.x, (p.z - 0.008f) * 1.05f));
    float d = std::max(std::max(o - extra, -(i + extra * 0.3f)), std::max(hemY - p.y, neck));
    if (hemDist) *hemDist = p.y - hemY;
    return d * 0.85f;
}
D mantle(v3 p, int piece, const Mats& m) {
    v3 c = piece == 0 ? p : p + v3(PAD_AT.x * piece, PAD_AT.y, PAD_AT.z);
    float d = mantleShape(c, piece == 0 ? 0.f : 0.0025f, nullptr);
    float cut = piece == 0 ? std::fabs(c.x) - 0.14f : 0.115f - c.x * piece;
    return {std::max(d, cut), m.team};
}
D mantleTrim(v3 p, int piece, const Mats& m) {
    v3 c = piece == 0 ? p : p + v3(PAD_AT.x * piece, PAD_AT.y, PAD_AT.z);
    float hd;
    float d = mantleShape(c, piece == 0 ? 0.0016f : 0.0041f, &hd);
    d = std::max(d, hd - 0.02f);
    float cut = piece == 0 ? std::fabs(c.x) - 0.14f : 0.115f - c.x * piece;
    D r{std::max(d, cut), m.gold};
    if (piece == 0) {
        // a sun clasp at the throat
        v3 b = rot(c - v3(0, 0.19f, 0.15f), v3(-30, 0, 0));
        r = U(r, extrude(length(v2(b.x, b.y)) - 0.03f, b.z, 0.007f) - 0.002f, m.halo);
    }
    return r;
}
// Tabard (tabard bone space, hangs -Y): a team strip ending in a point, with a gold sun on it.
D tabard(v3 p, const Mats& m) {
    const float L = 0.46f;
    float w = 0.072f - 0.012f * sat(-p.y / L);
    float d = rbox(p - v3(0, -L * 0.5f, 0), {w, L * 0.5f + 0.04f, 0.005f}, 0.002f);
    d = std::max(d, -p.y - L + std::fabs(p.x) * 0.9f);  // pointed end
    d = std::max(d, p.y);
    return {d, m.team};
}
D tabardSun(v3 p, const Mats& m) {
    v3 s = p - v3(0, -0.12f, 0.006f);
    float disc = length(v2(s.x, s.y)) - 0.028f;
    float a = std::atan2(s.x, s.y);
    float rays = length(v2(s.x, s.y)) - (0.034f + 0.014f * std::pow(std::fabs(std::cos(a * 4.f)), 6.f));
    float ring = std::max(rays, -(length(v2(s.x, s.y)) - 0.032f));
    float d = std::min(disc, ring);
    d = std::max(d, std::fabs(s.z) - 0.0025f);
    // a gold edge round the hem of the strip
    float L = 0.46f;
    float edge = std::max(std::fabs(-p.y - L + std::fabs(p.x) * 0.9f) - 0.008f, std::fabs(p.z - 0.004f) - 0.0025f);
    edge = std::max(edge, std::fabs(p.x) - 0.065f);
    return {std::min(d, edge), m.gold};
}

// ------------------------------------------------------------------ arms (right side)
D upperArm(v3 p, const Mats& m) { return {upperSleeve(p - v3(0, -0.03f, 0), 0.25f, 0.047f, 0.044f, 0.004f), m.cream}; }
D forearm(v3 p, const Mats& m) {
    bool in = false;
    float d = bellSleeve(p, 0.24f, 0.047f, 0.098f, 0.006f, 0.03f, &in, 0.02f);
    D r{d, in ? m.lining : m.cream};
    if (!in && p.y < -0.232f) r.m = m.gold;
    r = U(r, rcone(p, {0, -0.12f, 0}, {0, -0.25f, 0}, 0.033f, 0.028f), m.skin);
    return r;
}
// The ball of light (orb bone space).
D orb(v3 p, const Mats& m) {
    D r{sphere(p, 0.043f), m.light};
    // four small sparks round it
    for (int i = 0; i < 4; i++) {
        float a = i * PI * 0.5f + 0.4f;
        v3 c{0.062f * std::cos(a), 0.012f * (i & 1 ? 1.f : -1.f), 0.062f * std::sin(a)};
        r = U(r, octa(p - c, 0.011f), m.light);
    }
    return r;
}

// ------------------------------------------------------------------ legs
D shinPart(v3 p, const Mats& m) { return {rcone(p, {0, -0.2f, 0}, {0, -0.41f, 0}, 0.04f, 0.034f), m.lining}; }
D footPart(v3 p, const Mats& m) {
    D d{slipper(p, 1.f), m.cream};
    if (p.z > 0.15f || p.y > 0.035f) d.m = m.gold;
    return d;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 128;
    a.ppm = 40;
    a.anchor = {64, 96};
    a.worldHeight = 56;
    a.lineDepth = 0.06f;
    a.modelHeight = 1.48f;
    a.triBudget = 3700;
    a.meshVoxel = 0.0034f;
    a.aoRadius = 0.11f;
    a.texSize = 512;
    a.teamColor = rgb(0x21cdbe);  // Dawn teal by default

    Mats m;
    Material cr = robe(rgb(0xc8b796), rgb(0xa08c6a));
    cr.vary = 0.22f;  // holy robes are kept clean: little blotching
    cr.grain = 0.04f;
    cr.top = rgb(0xd2c4a4);
    cr.topAmt = 0.15f;
    m.cream = a.mat(cr);
    Material ln = robe(rgb(0xa8916a), rgb(0x86704e));
    ln.vary = 0.25f;
    m.lining = a.mat(ln);
    m.gold = a.mat(gold());
    Material hl = gold(rgb(0xd2a24a));
    hl.emit = rgb(0xffcf6a);
    hl.emitPower = 0.6f;
    m.halo = a.mat(hl);
    Material tm = robe(rgb(0xdedede), rgb(0xa4a4a4));
    tm.grain = 0.025f;
    tm.vary = 0.35f;
    tm.team = true;
    m.team = a.mat(tm);
    Material skm = skinTone(rgb(0xecb98e), rgb(0xd09470));
    skm.emit = rgb(0xffbe8c);
    skm.emitPower = 0.5f;
    m.skin = a.mat(skm);
    m.hair = a.mat(cloth(rgb(0x6a4628), rgb(0x4a2f1a)));
    m.eye = a.mat(flat(rgb(0x2a1a10)));
    m.mouth = a.mat(flat(rgb(0x6a3028)));
    m.brow = a.mat(cloth(rgb(0x4a3020)));
    m.light = a.mat(glow(rgb(0xffe8a8), 1.6f, 0.9f, true));

    Body b;
    b.hip = 0.92f;
    b.spine = 0.13f;
    b.chest = 0.19f;
    b.neck = 0.22f;
    b.head = 0.08f;
    b.clavX = 0.055f;
    b.clavY = 0.18f;
    b.shoulder = 0.105f;
    b.upper = 0.27f;
    b.fore = 0.25f;
    b.hipX = 0.08f;
    b.hipY = -0.05f;
    b.thigh = 0.41f;
    b.shin = 0.4f;
    b.armOut = 8;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.105f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.105f, 0, 0});
    a.bone("halo", "head", {0, 0.118f * HS, -0.135f * HS}, {-8, 0, 0});
    a.bone("orb", "hand_r", {-0.085f, -0.075f, 0.0f});
    {
        int t = a.bone("tabard", "pelvis", {0, 0.07f, 0.155f}, {-8, 0, 0});
        Bone& B = a.bones[t];
        B.dyn = true;
        B.tip = {0, -0.46f, 0};
        B.stiff = 55;
        B.damp = 6;
        B.grav = 6;
        B.drag = 1.6f;
        B.maxAngle = 40;
    }

    const float K = 0.03f;
    a.part("yoke", "pelvis", {-0.19f, -0.22f, -0.18f}, {0.19f, 0.11f, 0.18f}, [=](v3 p) { return yoke(p, m); }, 1);
    a.part("sash", "pelvis", {-0.16f, 0.05f, -0.15f}, {0.16f, 0.12f, 0.16f}, [=](v3 p) { return sash(p, m); }, 2);
    a.part("abdomen", "spine", {-0.14f, -0.15f, -0.12f}, {0.14f, 0.31f, 0.12f}, [=](v3 p) { return abdomen(p, m); }, 0, K);
    a.part("chest", "chest", {-0.16f, -0.13f, -0.12f}, {0.16f, 0.25f, 0.12f}, [=](v3 p) { return chestPart(p, m); }, 0, K);
    a.part("neck", "neck", {-0.07f, -0.1f, -0.07f}, {0.07f, 0.15f, 0.08f}, [=](v3 p) { return neckPart(p, m); }, 0, 0.02f);
    a.part("mantle", "chest", {-0.16f, -0.05f, -0.2f}, {0.16f, 0.28f, 0.19f}, [=](v3 p) { return mantle(p, 0, m); }, 1).team = true;
    a.part("mantle_trim", "chest", {-0.16f, -0.05f, -0.2f}, {0.16f, 0.28f, 0.2f}, [=](v3 p) { return mantleTrim(p, 0, m); }, 1);
    a.part("head", "head", {-0.13f, -0.04f, -0.14f}, {0.13f, 0.27f, 0.15f}, [=](v3 p) { return head(p, m); }, 0, 0.01f);
    a.part("halo", "halo", {-0.24f, -0.24f, -0.02f}, {0.24f, 0.24f, 0.02f}, [=](v3 p) { return halo(p, m); }, 3);
    a.part("orb", "orb", {-0.08f, -0.06f, -0.08f}, {0.08f, 0.06f, 0.08f}, [=](v3 p) { return orb(p, m); }, 3);
    a.part("tabard", "tabard", {-0.08f, -0.5f, -0.012f}, {0.08f, 0.02f, 0.012f}, [=](v3 p) { return tabard(p, m); }, 1).team = true;
    a.part("tabard_sun", "tabard", {-0.07f, -0.48f, -0.008f}, {0.07f, -0.06f, 0.012f}, [=](v3 p) { return tabardSun(p, m); }, 2);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        v3 plo = s > 0 ? v3(-0.06f, -0.25f, -0.2f) : v3(-0.12f, -0.25f, -0.2f);
        v3 phi = s > 0 ? v3(0.12f, 0.1f, 0.19f) : v3(0.06f, 0.1f, 0.19f);
        a.part("mantle" + x, "pad" + x, plo, phi, [=](v3 p) { return mantle(p, s, m); }, 1).team = true;
        a.part("mantle_trim" + x, "pad" + x, plo, phi, [=](v3 p) { return mantleTrim(p, s, m); }, 1);
        a.part("upperarm" + x, "arm" + x, {-0.08f, -0.33f, -0.08f}, {0.08f, 0.08f, 0.08f}, [=](v3 p) { return upperArm(mir(p), m); },
               0, 0.03f);
        a.part("forearm" + x, "fore" + x, {-0.12f, -0.31f, -0.13f}, {0.12f, 0.06f, 0.12f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        float curl = s > 0 ? 0.35f : 0.45f;
        a.part("hand" + x, "hand" + x, {-0.07f, -0.18f, -0.06f}, {0.07f, 0.02f, 0.1f},
               [=](v3 p) { return D{openHand(mir(p), curl, 7.f), m.skin}; }, 1);
        a.part("shin" + x, "shin" + x, {-0.06f, -0.45f, -0.06f}, {0.06f, -0.15f, 0.06f}, [=](v3 p) { return shinPart(p, m); }, 0, 0.02f);
        a.part("foot" + x, "foot" + x, {-0.06f, -0.1f, -0.08f}, {0.06f, 0.12f, 0.25f}, [=](v3 p) { return footPart(p, m); }, 0, 0.02f);
    }

    // robe skirt: six spring panels with a gold hem band
    Flare sk;
    sk.name = "skirt";
    sk.parent = "pelvis";
    sk.c = {0, -0.05f, -0.005f};
    sk.len = 0.85f;
    sk.r0 = 0.14f;
    sk.r1 = 0.29f;
    sk.depth = 0.86f;
    sk.flare = 1.15f;
    sk.folds = 16;
    sk.foldAmp = 0.013f;
    sk.half = 52;  // wide overlap: a clean robe must not open into strips when the legs push it
    sk.trim = 0.045f;
    sk.stiff = 130;
    sk.damp = 13;
    sk.drag = 1.1f;
    sk.maxAngle = 38;
    sk.outer = m.cream;
    sk.lining = m.lining;
    sk.hem = m.gold;
    std::vector<int> skirt = addFlare(a, sk);

    int arm_r = a.boneIndex("arm_r"), arm_l = a.boneIndex("arm_l");
    int pad_r = a.boneIndex("pad_r"), pad_l = a.boneIndex("pad_l");
    SkirtCollide push;
    push.legs(a);
    push.F = sk;
    push.bones = skirt;
    push.parent = a.boneIndex("pelvis");
    a.rig = [=](Pose& P) {
        for (auto [arm, pd] : {std::pair<int, int>{arm_r, pad_r}, {arm_l, pad_l}}) {
            v3 r = P.rot[arm];
            P.rot[pd] = {clampf(r.x * 0.4f, -60, 25), 0, clampf(r.z * 0.45f, -20, 45)};
        }
        push.apply(P);
    };

    // ================================================================== animation
    int orbB = a.boneIndex("orb"), haloB = a.boneIndex("halo");
    // the light bobs gently above the palm
    auto bobOrb = [=](Pose& P, float t, float amp) { P.pos[orbB].y += amp * std::sin(2 * PI * t); };
    auto hand = [&](Pose& p, int side, v3 at, v3 normal, v3 fingers, v3 hint = {1, 0, 0}) {
        std::string s = side > 0 ? "_r" : "_l";
        v3 h = side > 0 ? hint : v3(hint.x, -hint.y, -hint.z);
        ik(a, p, "arm" + s, "fore" + s, "hand" + s, at, -1, h);
        palm(a, p, side, normal, fingers);
    };
    // Standing: the light cupped in the right palm before the waist, the left hand raised in blessing.
    auto stance = [&](float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.02f, 0);
        s.r("pelvis", 2, -4, 0);
        s.r("spine", -1 + breath, 2, 0);
        s.r("chest", -2 + breath * 1.5f, 4, 0);
        s.r("neck", 4, 0, 0);
        s.r("head", 6 - breath, -4, 3);
        foot(a, p, 1, {0.1f, 0.088f, 0.04f}, 10, 0, 4);
        foot(a, p, -1, {-0.1f, 0.088f, -0.04f}, -10, 0, 4);
        hand(p, 1, {0.2f, 1.0f + breath * 0.008f, 0.26f}, {0.f, 1, 0.1f}, {-0.3f, 0, 1});
        hand(p, -1, {-0.1f, 1.18f + breath * 0.008f, 0.22f}, {0.7f, 0, 0.7f}, {0, 1, 0.1f});
        return p;
    };
    {
        Clip& c = a.clip("idle", 8, 8, true);
        c.keys = {{0.f, stance(0)}, {0.5f, stance(1)}};
        c.fx = [=](float t, Pose& P) { bobOrb(P, t, 0.012f); };
    }
    // run: brisk short strides under the robe, the light carried before it, the free arm swinging
    {
        Clip& c = a.clip("run", 10, 14, true);
        c.travel = {0, 0, 3.8f};
        Stride st;
        st.len = 0.19f;
        st.lift = 0.12f;
        st.ankle = 0.088f;
        st.width = 0.09f;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = std::cos(4 * PI * (t - 0.3f));
            s.t("root", 0, -0.04f + 0.03f * bob, 0);
            s.r("pelvis", 6, -8 * sw, 3 * std::sin(2 * PI * t));
            s.r("spine", 8 - 2 * bob, 3 * sw, 0);
            s.r("chest", 6 - 2 * bob, 10 * sw, 0);
            s.r("neck", 2, -6 * sw, 0);
            s.r("head", -2, -5 * sw, 0);
            robeLegs(a, p, t, st);
            hand(p, 1, {0.18f, 1.02f + 0.02f * bob, 0.3f - 0.04f * sw}, {0.f, 1, 0.2f}, {-0.3f, 0, 1});
            s.rs("arm", -1, -25 * sw, 0, 12);
            s.rs("fore", -1, -40 + 12 * sw);
            c.keys.push_back({t, p});
        }
        c.fx = [=](float t, Pose& P) { bobOrb(P, 2 * t, 0.01f); };
    }
    // attack: an overhand throw. It draws the light back behind its head, the off hand sighting the
    // target, then whips the arm over and flings it; the bolt leaves at the release (0.45 s, the sim's
    // attack point) and a new light gathers in the palm on the recovery.
    {
        Clip& c = a.clip("attack", 17, 20, false, 9);
        Pose p0 = stance(0);
        Pose wind = a.pose();
        {
            Sym s{a, wind};
            s.t("root", 0, -0.04f, -0.04f);
            s.r("pelvis", 0, 22, 0);
            s.r("spine", -4, 12, 0);
            s.r("chest", -10, 18, -4);
            s.r("neck", 0, -14, 0);
            s.r("head", 2, -18, 0);
            foot(a, wind, 1, {0.12f, 0.088f, -0.12f}, 26, 0, 6);
            foot(a, wind, -1, {-0.1f, 0.088f, 0.12f}, -6, 0, 6);
            hand(wind, 1, {0.3f, 1.66f, -0.26f}, {0.1f, 0.5f, 1.f}, {0, 1, -0.4f}, {1, 0, 0.6f});
            hand(wind, -1, {-0.16f, 1.38f, 0.42f}, {0.f, -0.5f, 1}, {-0.1f, 0.3f, 1});
            wind.glow = 1.6f;
        }
        Pose throwP = a.pose();
        {
            Sym s{a, throwP};
            s.t("root", 0, -0.06f, 0.06f);
            s.r("pelvis", 6, -16, 0);
            s.r("spine", 10, -10, 0);
            s.r("chest", 14, -16, 4);
            s.r("neck", 2, 8, 0);
            s.r("head", 0, 10, 0);
            foot(a, throwP, 1, {0.12f, 0.1f, -0.1f}, 20, 14, 5);
            foot(a, throwP, -1, {-0.1f, 0.088f, 0.12f}, -6, 0, 5);
            hand(throwP, 1, {0.14f, 1.32f, 0.6f}, {0.f, -0.2f, 1.f}, {0, 1, 0.3f});
            s.rs("arm", -1, 30, 0, 24);
            s.rs("fore", -1, -30);
            throwP.glow = 2.4f;
        }
        Pose follow = throwP;
        {
            Sym s{a, follow};
            s.t("root", 0, -0.07f, 0.07f);
            s.r("chest", 18, -20, 4);
            hand(follow, 1, {0.0f, 1.08f, 0.5f}, {-0.3f, -1.f, 0.4f}, {-0.3f, 0, 1});
            follow.glow = 1.3f;
        }
        c.keys = {{0.f, p0},
                  {5.f / 16, wind, 0.6f},
                  {7.f / 16, wind, 1.f, 2.6f},
                  {8.5f / 16, throwP, 0.f, 0.6f},
                  {10.5f / 16, follow, 0.8f},
                  {1.f, p0, 1.f}};
        // the thrown light is gone from the palm until a new one gathers (tucked up the sleeve)
        c.fx = [=](float t, Pose& P) {
            float gone = smoothstep(9.2f / 16, 9.6f / 16, t) * (1.f - smoothstep(14.f / 16, 15.5f / 16, t));
            P.pos[orbB] = P.pos[orbB] + v3(0.075f, 0.2f, 0.f) * gone;
        };
    }
    // cast: both hands raised overhead round the light, the halo flaring; then it brings them down and
    // drives the blessing (or the smite) forward at the release.
    {
        Clip& c = a.clip("cast", 14, 20, false, 8);
        Pose p0 = stance(0);
        Pose raise = a.pose();
        {
            Sym s{a, raise};
            s.t("root", 0, 0.0f, -0.02f);
            s.r("pelvis", -2, 0, 0);
            s.r("spine", -5, 0, 0);
            s.r("chest", -10, 0, 0);
            s.both("clav", 0, 0, 10);
            s.r("neck", -6, 0, 0);
            s.r("head", -16, 0, 0);
            foot(a, raise, 1, {0.11f, 0.1f, -0.02f}, 12, 10, 4);
            foot(a, raise, -1, {-0.11f, 0.1f, 0.02f}, -12, 10, 4);
            hand(raise, 1, {0.08f, 1.92f, 0.06f}, {-1, 0.1f, 0}, {0, 1, 0});
            hand(raise, -1, {-0.08f, 1.92f, 0.06f}, {1, 0.1f, 0}, {0, 1, 0});
            raise.glow = 2.6f;
        }
        Pose thrust = a.pose();
        {
            Sym s{a, thrust};
            s.t("root", 0, -0.045f, 0.05f);
            s.r("pelvis", 4, 0, 0);
            s.r("spine", 10, 0, 0);
            s.r("chest", 14, 0, 0);
            s.r("neck", 4, 0, 0);
            s.r("head", -6, 0, 0);
            foot(a, thrust, 1, {0.11f, 0.095f, -0.07f}, 12, 8, 4);
            foot(a, thrust, -1, {-0.1f, 0.088f, 0.08f}, -8, 0, 4);
            hand(thrust, 1, {0.08f, 1.3f, 0.54f}, {0, 0.1f, 1}, {-0.2f, 1, 0});
            hand(thrust, -1, {-0.08f, 1.3f, 0.54f}, {0, 0.1f, 1}, {0.2f, 1, 0});
            thrust.glow = 3.0f;
        }
        Pose hold = thrust;
        {
            Sym s{a, hold};
            s.t("root", 0, -0.05f, 0.055f);
            s.r("chest", 16, 0, 0);
            hold.glow = 1.8f;
        }
        c.keys = {{0.f, p0},
                  {4.5f / 13, raise, 0.6f},
                  {6.f / 13, raise, 1.f, 2.4f},
                  {7.5f / 13, thrust, 0.f, 0.6f},
                  {10.f / 13, hold, 1.f},
                  {1.f, p0, 0.8f}};
        // the halo lifts and the light swells over the head
        c.fx = [=](float t, Pose& P) {
            float up = smoothstep(0.1f, 0.4f, t) * (1.f - smoothstep(0.55f, 0.75f, t));
            P.pos[haloB].y += 0.05f * up;
            P.rot[haloB].z += 25.f * smoothstep(0.1f, 0.6f, t);
        };
    }
    // death: struck, it reels; the knees give, it falls flat on its back, arms flung out; the halo
    // drops beside its head and the light rolls from its hand.
    {
        Clip& c = a.clip("death", 12, 14, false);
        Pose p0 = stance(0);
        Pose hit = stance(0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.02f, -0.06f);
            s.r("spine", -10, 8, 0);
            s.r("chest", -14, 12, 0);
            s.r("head", -26, 10, 0);
            s.rs("arm", 1, -30, 0, 40);
            s.rs("fore", 1, -30);
            s.rs("arm", -1, -40, 0, 50);
            s.rs("fore", -1, -30);
            hit.glow = 1.2f;
        }
        Pose buckle = a.pose();
        {
            Sym s{a, buckle};
            s.t("root", 0, -0.15f, 0.0f);
            s.r("root", 0, -18, 0);
            s.r("pelvis", -4, 0, 4);
            s.r("spine", -8, -6, 0);
            s.r("chest", -12, -10, 6);
            s.r("neck", -6, 0, 0);
            s.r("head", -20, -8, 6);
            foot(a, buckle, 1, {0.12f, 0.088f, -0.04f}, 10, 0, 12);
            foot(a, buckle, -1, {-0.1f, 0.088f, 0.1f}, -20, 0, 12);
            s.rs("arm", 1, -60, 0, 60);
            s.rs("fore", 1, -20);
            s.rs("arm", -1, -70, 0, 70);
            s.rs("fore", -1, -20);
            buckle.glow = 0.8f;
        }
        Pose fall = a.pose();
        {
            Sym s{a, fall};
            s.t("root", 0.05f, 0.08f, 0.55f);
            s.r("root", -50, 10, 0);
            s.r("spine", -4, 0, 0);
            s.r("chest", -6, -6, 0);
            s.r("head", -16, 10, 0);
            s.rs("thigh", 1, -22, 0, 6);
            s.rs("shin", 1, 30);
            s.rs("thigh", -1, -30, 0, 4);
            s.rs("shin", -1, 40);
            s.rs("arm", 1, -100, 0, 55);
            s.rs("fore", 1, -20);
            s.rs("arm", -1, -110, 0, 55);
            s.rs("fore", -1, -20);
            fall.glow = 0.5f;
        }
        // flat on its back; the halo and the light are put on the ground relative to where it lies
        auto lying = [&](float lift, float pitch) {
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0.05f, lift, 0.86f);
            s.r("root", pitch, 18, 0);
            s.r("pelvis", 4, 0, 0);
            s.r("spine", -2, 0, 0);
            s.r("chest", -2, 0, 0);
            s.r("neck", -4, 0, 0);
            s.r("head", -8, 34, 0);
            s.rs("thigh", 1, -6, 0, 4);
            s.rs("shin", 1, 10);
            s.rs("thigh", -1, -16, 0, -2);
            s.rs("shin", -1, 28);
            s.rs("foot", 1, 40, 0, 10);
            s.rs("foot", -1, 34, 0, -8);
            s.rs("arm", 1, -8, 0, 58);
            s.rs("fore", 1, -20);
            s.rs("arm", -1, -8, 0, 64);
            s.rs("fore", -1, -25);
            const Xf R = fk(a, p, a.boneIndex("root"));
            v3 right = R.r * v3(1, 0, 0), up = R.r * v3(0, 1, 0);
            right.y = 0;
            up.y = 0;
            right = normalize(right);
            up = normalize(up);
            v3 hd = fk(a, p, a.boneIndex("head")).t;
            Xf hw;
            hw.r = rotY(std::atan2(up.x, up.z) / DEG) * rotX(-90);
            hw.t = hd - right * 0.28f + up * 0.02f;
            hw.t.y = 0.015f;
            place(a, p, "halo", hw);
            v3 hr = fk(a, p, a.boneIndex("hand_r")).t;
            Xf ow;
            ow.t = hr + right * 0.05f - up * 0.1f;
            ow.t.y = 0.045f;
            place(a, p, "orb", ow);
            p.glow = 0.3f;
            return p;
        };
        Pose down = lying(0.09f, -86);
        Pose settle = down;  // a small bounce: only the root moves
        settle.pos[a.boneIndex("root")].y += 0.025f;
        settle.rot[a.boneIndex("root")].x += 3;
        c.keys = {{0.f, p0},
                  {1.5f / 11, hit, 0.3f},
                  {4.f / 11, buckle, 0.4f},
                  {6.f / 11, fall, 0.2f, 1.6f},
                  {7.5f / 11, down, 0.f, 1.f},
                  {9.f / 11, settle, 0.5f},
                  {1.f, down, 1.f}};
    }
}
FORGE_ASSET("creep_dawn_ranged", build);
