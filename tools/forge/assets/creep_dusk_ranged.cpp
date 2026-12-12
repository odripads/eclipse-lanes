// creep_dusk_ranged - Dusk bone archer. A hunched skeleton with a ragged hood and shoulder rags, a cracked
// skull whose jaw chatters, violet eyes, rag-wrapped shins, a rusted pauldron, a quiver and a short recurve
// bow (the kit_fighters.h bow rig shared with Veyra: the string follows the bony fingers, the arrow moves
// between quiver, hand and string). A caged lantern with a violet flame swings from the left hip.
// Palette: weathered bone, rust, dark leather, violet glow. Team accent: the hood, the shoulder rags,
// the loin rags and the fletching.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int bone, crack, socket, eye, team, leather, rag, iron, wood, horn, string, flame;
};

// ------------------------------------------------------------------ skull (head space) and jaw
D skull(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float cr = ellipsoid(p - v3(0, 0.088f, -0.012f), {0.066f, 0.07f, 0.078f});
    float face = ellipsoid(p - v3(0, 0.05f, 0.038f), {0.05f, 0.048f, 0.046f});
    float brow = capsule(q, {0.0f, 0.083f, 0.07f}, {0.042f, 0.08f, 0.058f}, 0.014f);
    float cheek = capsule(q, {0.035f, 0.05f, 0.055f}, {0.058f, 0.05f, 0.012f}, 0.01f);  // zygomatic arch
    float d = smin(cr, face, 0.03f);
    d = smin(d, brow, 0.012f);
    d = smin(d, cheek, 0.01f);
    // temple hollows
    d = smax(d, -ellipsoid(q - v3(0.07f, 0.065f, 0.02f), {0.018f, 0.025f, 0.03f}), 0.012f);
    D r{d, m.bone};
    // eye sockets: deep, dark, a violet ember at the bottom of each
    float sock = ellipsoid(q - v3(0.025f, 0.062f, 0.068f), {0.02f, 0.019f, 0.03f});
    r = Carve(r, sock, m.socket);
    r = U(r, sphere(q - v3(0.025f, 0.06f, 0.05f), 0.0105f), m.eye);
    // nasal cavity: an inverted heart
    float nose = std::max(std::fabs(p.x) * 1.6f + (p.y - 0.03f) * 0.7f - 0.012f, std::max(0.022f - p.y, p.y - 0.05f));
    r = Carve(r, std::max(nose, 0.06f - p.z), m.socket);
    // upper teeth
    float teeth = std::max(ellipsoid(p - v3(0, 0.018f, 0.04f), {0.04f, 0.016f, 0.044f}), -(p.z - 0.035f));
    float gaps = std::fabs(std::fmod(std::atan2(p.x, p.z) * 9.f + 100.5f, 1.f) - 0.5f) - 0.4f;
    r = U(r, teeth, m.bone);
    if (std::fabs(p.y - 0.015f) < 0.012f && p.z > 0.03f && gaps > 0) r.m = m.crack;
    // a crack running over the crown
    float crack = std::fabs(p.x - 0.018f - 0.012f * std::sin(p.z * 60.f)) - 0.0028f;
    r = Paint(r, std::max(crack, std::max(0.1f - p.y, -p.z - 0.04f)), m.crack);
    return r;
}
D jaw(v3 p, const Mats& m) {
    // mandible: a U of bone round the front, rising to the hinge behind the cheek (jaw space)
    float u = std::max(std::fabs(length(v2(p.x * 1.1f, p.z - 0.0f)) - 0.034f) - 0.009f, std::fabs(p.y + 0.012f) - 0.011f);
    u = std::max(u, -(p.z + 0.01f));
    v3 q = mirrorX(p);
    float ramus = capsule(q, {0.036f, -0.012f, 0.0f}, {0.038f, 0.012f, -0.022f}, 0.009f);
    float d = std::min(u, ramus);
    D r{d, m.bone};
    float teeth = std::max(std::fabs(length(v2(p.x * 1.1f, p.z)) - 0.034f) - 0.007f, std::fabs(p.y - 0.004f) - 0.007f);
    teeth = std::max(teeth, -(p.z - 0.0f));
    r = U(r, teeth, m.bone);
    return r;
}
// Ragged hood (head space): a torn shell round the skull, open at the face, pointed at the back
D hood(v3 p, const Mats& m) {
    float o = ellipsoid(p - v3(0, 0.085f, -0.03f), {0.088f, 0.095f, 0.098f});
    o = smin(o, rcone(p, {0, 0.11f, -0.07f}, {0, 0.09f, -0.2f}, 0.06f, 0.008f), 0.04f);
    o = smin(o, ellipsoid(p - v3(0, -0.01f, -0.05f), {0.085f, 0.08f, 0.08f}), 0.04f);
    float ang = std::atan2(p.x, -p.z);
    o += 0.003f * std::sin(ang * 5.f);
    float shell = std::max(o, -(o + 0.017f));
    float open = ellipsoid(p - v3(0, 0.07f, 0.1f), {0.064f, 0.08f, 0.11f});
    // torn lower edge
    float tear = -0.06f + 0.025f * std::fabs(std::sin(ang * 5.f)) + 0.015f * std::sin(ang * 13.f);
    float d = std::max(shell, -open);
    d = std::max(d, (tear - p.y) / 3.5f);
    D r{d, m.team};
    return r;
}

// ------------------------------------------------------------------ torso bones
float vertebra(v3 p, float r) {
    float body = cyl(p, r, r * 0.55f, r * 0.3f);
    float spin = capsule(p, {0, 0, -r * 0.6f}, {0, -r * 0.5f, -r * 2.2f}, r * 0.38f);
    float trans = capsule(p, {-r * 1.7f, 0, -r * 0.5f}, {r * 1.7f, 0, -r * 0.5f}, r * 0.32f);
    return smin(smin(body, spin, r * 0.3f), trans, r * 0.3f);
}
float column(v3 p, float y0, float y1, int n, float r, float z) {
    float d = 1e9f;
    for (int i = 0; i < n; i++) {
        float y = mixf(y0, y1, (i + 0.5f) / n);
        d = std::min(d, vertebra(p - v3(0, y, z), r));
    }
    return d;
}
D pelvisBones(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    // iliac wings: curved plates flaring up and out
    float wing = std::fabs(ellipsoid(q - v3(0.05f, 0.03f, -0.015f), {0.065f, 0.055f, 0.05f})) - 0.008f;
    wing = std::max(wing, std::max(-(q.x - 0.035f), -(p.y + 0.01f)));
    wing = std::max(wing, p.z - 0.035f);
    float sac = rcone(p, {0, 0.05f, -0.045f}, {0, -0.05f, -0.035f}, 0.03f, 0.012f);
    float pub = torus(rot(p - v3(0, -0.04f, 0.02f), v3(80, 0, 0)), 0.045f, 0.012f);
    float sock = sphere(q - v3(0.075f, -0.035f, 0.f), 0.026f);
    float d = std::min(std::min(wing, sac), std::min(pub, sock));
    return {d, m.bone};
}
D lumbar(v3 p, const Mats& m) { return {column(p, -0.1f, 0.15f, 4, 0.02f, -0.025f), m.bone}; }
D ribcage(v3 p, const Mats& m) {
    float d = column(p, -0.08f, 0.17f, 6, 0.017f, -0.07f);
    v3 q = mirrorX(p);
    for (int i = 0; i < 6; i++) {
        float y = 0.15f - 0.042f * i;
        float rx = 0.07f + 0.035f * std::sin((i + 1) / 7.f * PI) , rz = 0.06f + 0.018f * std::sin((i + 1) / 7.f * PI);
        v3 c = p - v3(0, y, -0.015f);
        c.y += 0.32f * (c.z + 0.06f);  // ribs slope down toward the front
        float e = (length(v2(c.x / rx, c.z / rz)) - 1.f) * std::min(rx, rz);
        float ring = length(v2(e, c.y)) - 0.0085f;
        // open behind the spine and, for the lower ribs, at the front
        ring = std::max(ring, -(std::fabs(c.x) - 0.012f) * (c.z < 0 ? 1.f : 0.f) - (c.z < 0 ? 0.f : 1.f));
        if (i >= 3) ring = std::max(ring, -(std::fabs(c.x) - 0.02f - 0.01f * i) * (c.z > 0 ? 1.f : 0.f) - (c.z > 0 ? 0.f : 1.f));
        d = std::min(d, ring);
    }
    // sternum
    d = smin(d, rbox(rot(p - v3(0, 0.1f, 0.05f), v3(-14, 0, 0)), {0.013f, 0.055f, 0.007f}, 0.006f), 0.01f);
    // clavicles and shoulder blades
    d = std::min(d, capsule(q, {0.016f, 0.155f, 0.045f}, {0.13f, 0.14f, -0.01f}, 0.0085f));
    float scap = std::max(std::fabs(ellipsoid(q - v3(0.07f, 0.1f, -0.06f), {0.045f, 0.055f, 0.03f})) - 0.005f, q.z + 0.065f);
    d = std::min(d, scap);
    D r{d, m.bone};
    return r;
}
D neckBones(v3 p, const Mats& m) { return {column(p, -0.03f, 0.14f, 4, 0.014f, -0.005f), m.bone}; }
// quiver strap and belt
D strap(v3 p, const Mats& m) {
    float sx = (p.x * 0.8f - p.y * 0.6f + 0.02f);
    float band = std::max(std::fabs(sx) - 0.013f, std::fabs(ellipsoid(p - v3(0, 0.05f, -0.015f), {0.11f, 0.17f, 0.088f})) - 0.005f);
    return {band, m.leather};
}
D belt(v3 p, const Mats& m) {
    float band = std::max(std::fabs(ellipsoid(p - v3(0, 0.03f, -0.01f), {0.12f, 0.2f, 0.09f})) - 0.006f, std::fabs(p.y - 0.03f) - 0.016f);
    D d{band, m.leather};
    d = U(d, rbox(p - v3(0, 0.03f, 0.08f), {0.02f, 0.018f, 0.007f}, 0.004f), m.iron);
    d = U(d, torus(rot(p - v3(-0.118f, 0.015f, 0.03f), v3(0, 0, 90)), 0.012f, 0.0035f), m.iron);  // lantern ring
    return d;
}
// Ragged shoulder mantle (chest space, team)
D mantle(v3 p, const Mats& m) {
    float o = ellipsoid(p - v3(0, 0.1f, -0.025f), {0.16f, 0.12f, 0.115f});
    float ang = std::atan2(p.x, p.z);
    float hem = 0.12f - 0.06f * smoothstep(0.8f, 2.6f, std::fabs(ang)) + 0.03f * std::fabs(std::sin(ang * 7.f)) -
                0.02f * std::sin(ang * 17.f + 1.f);
    o += 0.003f * std::sin(ang * 7.f);
    float shell = std::max(o, -(o + 0.017f));
    shell = std::max(shell, (hem - p.y) / 4.f);  // the wavy hem is steep: scale it back to a distance
    return {shell, m.team};
}
D loinRag(v3 p, int side, const Mats& m) {
    Cloth c;
    c.w0 = 0.07f;
    c.w1 = 0.085f;
    c.len = 0.26f;
    c.th = 0.0055f;
    c.fold = 0.01f;
    c.nf = 2.f;
    c.wrap = 1.2f * side;
    c.tear = 0.06f;
    c.seed = side * 1.7f;
    ClothD cd = cloth(p, c);
    D r{cd.slab, m.team};
    // a few holes
    r.d = std::max(r.d, -(length(v2(p.x - 0.03f * side, p.y + 0.15f)) - 0.012f));
    return r;
}

// ------------------------------------------------------------------ limbs (right side; left mirrors x)
D humerus(v3 p, const Mats& m) {
    float d = longBone(p, {0, -0.01f, 0}, {0, -0.235f, 0}, 0.0145f, {1, 0, 0});
    d = smin(d, sphere(p - v3(-0.004f, -0.006f, 0), 0.025f), 0.01f);
    return {d, m.bone};
}
D foreBones(v3 p, const Mats& m, bool bracer) {
    float rad = longBone(p, {0.008f, -0.01f, 0.006f}, {0.012f, -0.215f, 0.004f}, 0.0095f, {0, 0, 1}, 1.5f);
    float uln = longBone(p, {-0.006f, -0.005f, -0.01f}, {-0.012f, -0.215f, -0.004f}, 0.0095f, {0, 0, 1}, 1.5f);
    float d = std::min(rad, uln);
    d = smin(d, sphere(p - v3(0, 0.002f, -0.018f), 0.016f), 0.008f);  // olecranon
    D r{d, m.bone};
    if (bracer) {
        float br = std::max(length(v2(p.x * 1.15f, p.z)) - 0.033f, std::max(-p.y - 0.2f, p.y + 0.08f));
        br += 0.002f * std::sin(p.y * 200.f);
        D b{br, m.leather};
        b = Paint(b, std::fabs(std::fabs(p.y + 0.14f) - 0.04f) - 0.004f, m.iron);
        r = U(r, b);
    }
    return r;
}
D femur(v3 p, const Mats& m) {
    float d = longBone(p, {0, -0.01f, 0}, {0, -0.32f, 0.008f}, 0.0175f, {1, 0, 0});
    d = smin(d, sphere(p - v3(-0.012f, 0.004f, 0), 0.026f), 0.01f);  // femoral head
    d = smin(d, sphere(p - v3(0.02f, -0.025f, 0), 0.018f), 0.01f);   // trochanter
    d = std::min(d, ellipsoid(p - v3(0, -0.33f, 0.03f), {0.018f, 0.022f, 0.012f}));  // kneecap
    return {d, m.bone};
}
D shinBones(v3 p, const Mats& m) {
    float tib = longBone(p, {0, -0.01f, 0.006f}, {0, -0.3f, 0.0f}, 0.0145f, {1, 0, 0});
    float fib = longBone(p, {0.02f, -0.02f, -0.008f}, {0.018f, -0.29f, -0.004f}, 0.0075f, {0, 0, 1}, 1.4f);
    D r{std::min(tib, fib), m.bone};
    // dark rag wrappings from the ankle up the shin
    float wr = wraps(p - v3(0.008f, 0, 0), -0.29f, -0.14f, 0.032f, 0.026f, 0.005f);
    r = U(r, wr, m.rag);
    return r;
}
D footBones(v3 p, const Mats& m) {
    float heel = ellipsoid(p - v3(0, -0.028f, -0.022f), {0.022f, 0.024f, 0.032f});
    float arch = rcone(p, {0, -0.02f, 0.0f}, {0, -0.04f, 0.06f}, 0.022f, 0.018f);
    float d = smin(heel, arch, 0.012f);
    for (int i = 0; i < 4; i++) {
        float x = -0.02f + 0.0135f * i;
        d = smin(d, capsule(p, {x * 0.8f, -0.042f, 0.06f}, {x, -0.046f, 0.105f}, 0.0065f), 0.005f);
    }
    d = smax(d, -(p.y + 0.052f), 0.004f);
    return {d, m.bone};
}
D pauldron(v3 p, const Mats& m) {  // rusted iron cap on the left shoulder (pad space, x mirrored to the right)
    float dome = ellipsoid(p - v3(0.01f, 0.02f, 0), {0.062f, 0.05f, 0.062f});
    dome = std::max(std::fabs(dome) - 0.006f, -(p.y + 0.005f - 0.35f * p.x));
    D r{dome, m.iron};
    for (int i = 0; i < 3; i++) {
        float a = -0.9f + 0.9f * i;
        r = U(r, length(p - v3(0.01f + 0.05f * std::cos(a), 0.01f + 0.35f * 0.05f * std::cos(a), 0.056f * std::sin(a))) - 0.0065f,
              m.iron);
    }
    return r;
}
// Lantern (lantern space: hangs along -Y from the belt ring at the origin)
D lantern(v3 p, const Mats& m) {
    float chain = capsule(p, {0, 0, 0}, {0, -0.045f, 0}, 0.004f);
    v3 c = p - v3(0, -0.1f, 0);
    float cap = ccone(c - v3(0, 0.045f, 0), 0.016f, 0.036f, 0.016f);
    float base = cyl(c - v3(0, -0.048f, 0), 0.034f, 0.008f, 0.003f);
    float bars = 1e9f;
    for (int i = 0; i < 4; i++) {
        float a = i * PI / 2 + PI / 4;
        bars = std::min(bars, capsule(c, {0.03f * std::cos(a), -0.045f, 0.03f * std::sin(a)}, {0.028f * std::cos(a), 0.035f, 0.028f * std::sin(a)}, 0.0045f));
    }
    float ring = torus(c - v3(0, 0.07f, 0), 0.01f, 0.003f);
    D r{std::min(std::min(chain, cap), std::min(std::min(base, bars), ring)), m.iron};
    // the flame: a teardrop of violet light
    float fl = rcone(c, {0, -0.03f, 0}, {0, 0.025f, 0}, 0.019f, 0.004f);
    r = U(r, fl, m.flame);
    return r;
}
const float QL = 0.38f;
}  // namespace

static void build(Asset& a) {
    a.cell = 128;
    a.ppm = 52;
    a.anchor = {64, 92};
    a.worldHeight = 56;
    a.lineDepth = 0.05f;
    a.modelHeight = 1.4f;
    a.triBudget = 3250;
    a.texSize = 1024;
    a.voxel = 0.0028f;
    a.meshVoxel = 0.0028f;
    a.meshErr = 0.05f;
    a.aoRadius = 0.08f;
    a.teamColor = rgb(0xc8323a);

    Mats m;
    Material bn = skin(rgb(0xae9f7e), rgb(0x76684c));
    bn.vary = 0.55f;
    bn.varyScale = 9;
    bn.grain = 0.1f;
    bn.grainScale = 110;
    bn.edge = 0.35f;
    bn.top = rgb(0x8c8470);
    bn.topAmt = 0.2f;
    bn.spec = 0.08f;
    m.bone = a.mat(bn);
    m.crack = a.mat(flat(rgb(0x3e3224)));
    m.socket = a.mat(flat(rgb(0x120a12)));
    m.eye = a.mat(glow(rgb(0xc65cff), 2.2f, 1.f, true));
    Material tm = cloth(rgb(0xd0d0d0), rgb(0x7c7c7c));
    tm.team = true;
    tm.vary = 0.55f;
    m.team = a.mat(tm);
    m.leather = a.mat(leather(rgb(0x4d3726)));
    Material rg = cloth(rgb(0x3d3530), rgb(0x241e1a));
    rg.vary = 0.5f;
    m.rag = a.mat(rg);
    Material ir = metal(rgb(0x6e6560), 16, 0.4f, 0.35f);
    ir.albedo2 = rgb(0x7c4426);
    ir.vary = 0.7f;
    ir.varyScale = 14;
    ir.metal = 0.6f;
    m.iron = a.mat(ir);
    Material wd = leather(rgb(0x553222));
    wd.vary = 0.5f;
    wd.varyScale = 24;
    m.wood = a.mat(wd);
    m.horn = a.mat(skin(rgb(0x9e9070)));
    m.string = a.mat(cloth(rgb(0x968a70)));
    m.flame = a.mat(glow(rgb(0xd070ff), 2.4f, 1.2f, true));

    Body b;
    b.hip = 0.7f;
    b.spine = 0.11f;
    b.chest = 0.16f;
    b.neck = 0.18f;
    b.head = 0.05f;
    b.clavX = 0.055f;
    b.clavY = 0.13f;
    b.shoulder = 0.1f;
    b.upper = 0.24f;
    b.fore = 0.22f;
    b.hipX = 0.075f;
    b.hipY = -0.035f;
    b.thigh = 0.33f;
    b.shin = 0.31f;
    b.armOut = 10;
    humanoid(a, b);
    int jawB = a.bone("jaw", "head", {0, 0.03f, 0.018f});
    a.bone("pad_l", "clav_l", {-0.1f, 0.0f, 0});
    a.bone("quiver", "chest", {-0.05f, -0.03f, -0.1f}, {-8, 0, -30});
    int lt = a.bone("lantern", "pelvis", {-0.118f, 0.015f, 0.03f});
    int lf = a.bone("loin_f", "pelvis", {0, -0.0f, 0.07f});
    int lb = a.bone("loin_b", "pelvis", {0, 0.0f, -0.07f});
    for (int i : {lt, lf, lb}) {
        Bone& bb = a.bones[i];
        bb.dyn = true;
        bb.tip = {0, -0.25f, 0};
        bb.stiff = 60;
        bb.damp = 5;
        bb.grav = 4;
        bb.drag = 1.8f;
        bb.maxAngle = 60;
    }
    a.bones[lt].tip = {0, -0.13f, 0};
    a.bones[lt].stiff = 35;
    a.bones[lt].damp = 3;

    BowRig R;
    R.bow.half = 0.52f;
    R.bow.depth = 0.19f;
    R.bow.w = 0.03f;
    R.bow.t = 0.016f;
    R.bow.grip = 0.08f;
    R.arrow.len = 0.6f;
    addBowRig(a, R, "hand_l", "hand_r", "quiver", {0, -0.068f, 0});
    R.drawPt = {-0.018f, -0.095f, 0.f};
    R.inHand = Xf{rotX(-90) * rotZ(10), v3(-0.015f, -0.09f, 0.f)};
    R.stored = Xf{rotX(180), v3(0.0f, QL + 0.18f, 0.0f)};

    // ---- parts: group 0 bones, 1 gear and cloth, 2 small details, 3 the bow rig
    a.part("pelvis", "pelvis", {-0.14f, -0.1f, -0.1f}, {0.14f, 0.1f, 0.09f}, [=](v3 p) { return pelvisBones(p, m); }, 0, 0.01f);
    a.part("belt", "pelvis", {-0.14f, -0.01f, -0.11f}, {0.14f, 0.06f, 0.11f}, [=](v3 p) { return belt(p, m); }, 1);
    a.part("lumbar", "spine", {-0.06f, -0.13f, -0.08f}, {0.06f, 0.18f, 0.04f}, [=](v3 p) { return lumbar(p, m); }, 0, 0.008f);
    a.part("ribcage", "chest", {-0.17f, -0.12f, -0.12f}, {0.17f, 0.22f, 0.09f}, [=](v3 p) { return ribcage(p, m); }, 0, 0.008f);
    a.part("strap", "chest", {-0.13f, -0.14f, -0.12f}, {0.13f, 0.24f, 0.11f}, [=](v3 p) { return strap(p, m); }, 1);
    a.part("mantle", "chest", {-0.18f, -0.04f, -0.16f}, {0.18f, 0.24f, 0.12f}, [=](v3 p) { return mantle(p, m); }, 2);
    a.parts.back().team = true;
    a.parts.back().voxel = 0.004f;
    a.part("neck", "neck", {-0.05f, -0.06f, -0.06f}, {0.05f, 0.17f, 0.04f}, [=](v3 p) { return neckBones(p, m); }, 0, 0.008f);
    a.part("skull", "head", {-0.09f, -0.01f, -0.1f}, {0.09f, 0.17f, 0.1f}, [=](v3 p) { return skull(p, m); }, 0).voxel = 0.0022f;
    a.part("jaw", "jaw", {-0.06f, -0.035f, -0.04f}, {0.06f, 0.03f, 0.05f}, [=](v3 p) { return jaw(p, m); }, 0).voxel = 0.0022f;
    a.part("hood", "head", {-0.11f, -0.08f, -0.22f}, {0.11f, 0.2f, 0.12f}, [=](v3 p) { return hood(p, m); }, 1);
    a.parts.back().team = true;
    a.parts.back().voxel = 0.004f;
    a.part("pauldron", "pad_l", {-0.09f, -0.06f, -0.08f}, {0.09f, 0.08f, 0.08f}, [=](v3 p) { return pauldron(v3(-p.x, p.y, p.z), m); },
           1);
    a.part("lantern", "lantern", {-0.05f, -0.17f, -0.05f}, {0.05f, 0.01f, 0.05f}, [=](v3 p) { return lantern(p, m); }, 1).voxel =
        0.002f;
    a.part("loin_f", "loin_f", {-0.12f, -0.3f, -0.05f}, {0.12f, 0.02f, 0.05f}, [=](v3 p) { return loinRag(p, 1, m); }, 1).team = true;
    a.part("loin_b", "loin_b", {-0.12f, -0.3f, -0.05f}, {0.12f, 0.02f, 0.05f}, [=](v3 p) { return loinRag(v3(-p.x, p.y, -p.z), 1, m); },
           1)
        .team = true;
    a.part("quiver", "quiver", {-0.06f, -0.06f, -0.06f}, {0.06f, QL + 0.02f, 0.06f},
           [=](v3 p) { return quiverShape(p, QL, 0.036f, m.leather, m.rag, m.iron); }, 1);
    a.part("quiver_shafts", "quiver", {-0.06f, QL - 0.22f, -0.06f}, {0.06f, QL + 0.21f, 0.06f},
           [=](v3 p) { return D{quiverArrows(p, QL, R.arrow, false), m.wood}; }, 2)
        .voxel = 0.0022f;
    a.part("quiver_fletch", "quiver", {-0.08f, QL - 0.02f, -0.08f}, {0.08f, QL + 0.2f, 0.08f},
           [=](v3 p) { return D{quiverArrows(p, QL, R.arrow, true), m.team}; }, 2)
        .team = true;
    a.parts.back().voxel = 0.0022f;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("humerus" + x, "arm" + x, {-0.05f, -0.27f, -0.05f}, {0.05f, 0.04f, 0.05f}, [=](v3 p) { return humerus(mir(p), m); }, 0,
               0.008f);
        bool br = s < 0;
        a.part("forearm" + x, "fore" + x, {-0.05f, -0.25f, -0.05f}, {0.05f, 0.03f, 0.05f},
               [=](v3 p) { return foreBones(mir(p), m, br); }, 1);
        if (s < 0)
            a.part("hand_l", "hand_l", {-0.05f, -0.13f, -0.06f}, {0.05f, 0.02f, 0.06f},
                   [=](v3 p) { return D{boneFist(mir(p), 0.9f), m.bone}; }, 1)
                .voxel = 0.002f;
        else
            a.part("hand_r", "hand_r", {-0.05f, -0.13f, -0.06f}, {0.05f, 0.02f, 0.06f},
                   [=](v3 p) { return D{boneHook(mir(p), 0.9f), m.bone}; }, 1)
                .voxel = 0.002f;
        a.part("femur" + x, "thigh" + x, {-0.06f, -0.37f, -0.05f}, {0.06f, 0.04f, 0.06f}, [=](v3 p) { return femur(mir(p), m); }, 0,
               0.008f);
        a.part("shin" + x, "shin" + x, {-0.05f, -0.33f, -0.05f}, {0.05f, 0.03f, 0.05f}, [=](v3 p) { return shinBones(mir(p), m); }, 1);
        a.part("foot" + x, "foot" + x, {-0.04f, -0.06f, -0.06f}, {0.04f, 0.01f, 0.12f}, [=](v3 p) { return footBones(mir(p), m); }, 0,
               0.006f);
    }
    addBowParts(a, R, m.wood, m.leather, m.iron, m.horn, m.string, m.wood, m.iron, m.team, 0.0022f);

    int pad_l = a.boneIndex("pad_l"), arm_l = a.boneIndex("arm_l");
    int th_r = a.boneIndex("thigh_r"), th_l = a.boneIndex("thigh_l");
    a.rig = [&a, R, pad_l, arm_l, th_r, th_l, lf, lb](Pose& P) {
        v3 r = P.rot[arm_l];
        P.rot[pad_l] = {clampf(r.x * 0.4f, -50, 20), 0, clampf(r.z * 0.45f, -40, 20)};
        float fwd = std::min(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[lf].x += std::min(0.f, fwd + 10.f) * 0.9f;
        float back = std::max(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[lb].x += std::max(0.f, back - 5.f) * 0.8f;
        solveBow(a, R, P);
    };

    // ================================================================== animation
    // Hunched stance: skull thrust forward, knees bent, bow low in the left hand with an arrow nocked.
    auto stance = [&](float crouch, float breath, float twitch = 0) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.04f - crouch, 0);
        s.r("pelvis", 6, 18, 0);
        s.r("spine", 12 + breath, -4, 0);
        s.r("chest", 14 - breath * 2.f, -6, 0);
        s.r("neck", -20 + breath, -6 + twitch * 0.4f, 0);
        s.r("head", -10, -8 + twitch, twitch * 0.3f);
        s.r("jaw", 4 + breath * 6.f, 0, 0);
        foot(a, p, -1, {-0.1f, 0.052f, 0.1f}, 8, 0, 8);
        foot(a, p, 1, {0.12f, 0.052f, -0.1f}, 42, 0, 10);
        kitf::bowHand(a, p, {-0.15f, 0.66f, 0.18f}, normalize(v3(0.3f, -0.45f, 1.f)), -30);
        kitf::handToNock(a, R, p);
        bowCtl(R, p, 0, 2);
        return p;
    };
    auto aimPose = [&](v3 aim, float drawAmt, float crouch, float lean) {
        Pose p = a.pose();
        Sym s{a, p};
        aim = normalize(aim);
        float pitch = std::asin(clampf(aim.y, -1, 1)) / DEG;
        s.t("root", 0, -0.05f - crouch, 0);
        s.r("pelvis", 4, 55, 0);
        s.r("spine", 6 - lean * 0.5f, 14, -pitch * 0.15f);
        s.r("chest", 6 - lean * 0.5f, 18, -pitch * 0.35f);
        s.r("neck", -10 - pitch * 0.2f, -42, 4);
        s.r("head", -pitch * 0.25f, -42, 10);
        s.r("jaw", 10, 0, 0);
        foot(a, p, -1, {-0.06f, 0.052f, 0.15f}, 40, 0, 8);
        foot(a, p, 1, {0.12f, 0.052f, -0.11f}, 75, 0, 10);
        v3 sh = jointPos(a, p, "arm_l");
        kitf::bowHand(a, p, sh + aim * 0.4f + v3(0, -0.03f, 0), aim, -10);
        drawTo(a, R, p, aim, drawAmt, 0.55f, v3(0, 1, 0) + aim * 0.3f);
        return p;
    };

    // idle: sways, the jaw chatters, the skull twitches now and then
    {
        Clip& c = a.clip("idle", 16, 10, true);
        Pose p0 = stance(0, 0), p1 = stance(0.012f, 1.f);
        Pose tw = stance(0.006f, 0.5f, 22);  // a sudden twitch of the skull
        c.keys = {{0.f, p0}, {0.4f, p1}, {0.55f, p1, 1.f}, {0.6f, tw, 0.f, 0.4f}, {0.72f, tw, 1.f}, {0.82f, p1, 0.5f}};
        c.fx = [jawB](float t, Pose& p) {
            float ch = std::sin(t * 2 * PI * 6.f);  // chatter
            p.rot[jawB].x += 7.f * std::max(0.f, ch) * (0.5f + 0.5f * std::sin(t * 2 * PI));
        };
    }
    // run: a quick hunched skitter, bow low, the free arm swinging loose
    {
        Clip& c = a.clip("run", 12, 16, true);
        c.travel = {0, 0, 3.6f};
        Gait g;
        g.hipX = 0.075f;
        g.ankle = 0.052f;
        g.stride = 0.22f;
        g.lift = 0.17f;
        g.yawOut = 8;
        g.kneeOut = 10;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = -0.06f + 0.035f * std::pow(0.5f + 0.5f * std::cos(4 * PI * (t - 0.28f)), 1.5f);
            s.t("root", 0, bob, 0);
            s.r("pelvis", 10, -10 * sw, 4 * std::sin(2 * PI * t));
            s.r("spine", 18, 4 * sw, 0);
            s.r("chest", 16, 12 * sw, 0);
            s.r("neck", -30, -8 * sw, 0);
            s.r("head", -12, -6 * sw, 4 * sw);
            s.r("jaw", 14 + 8 * std::sin(4 * PI * t), 0, 0);
            runLegs(a, p, t, g);
            s.rs("arm", 1, 20 + 45 * sw, 0, 14);
            s.rs("fore", 1, -50 + 25 * sw);
            s.rs("hand", 1, 10, 0, -10);
            v3 sh = jointPos(a, p, "arm_l");
            kitf::bowHand(a, p, sh + v3(-0.03f, -0.36f + 0.03f * sw, 0.12f - 0.05f * sw), normalize(v3(0.25f, -0.6f, 1.f)), -55 + 8 * sw,
                          v3(1, 0, 0), -1);
            bowCtl(R, p, 0, 0);
            c.keys.push_back({t, p});
        }
    }
    // attack: 0.85 s. Rises and draws by 0.35 s, holds, looses at 0.45 s (frame 9), snaps back, pulls the
    // next arrow from the quiver and nocks it.
    {
        Clip& c = a.clip("attack", 18, 20, false, 9);
        v3 aim{0, 0.03f, 1};
        Pose p0 = stance(0, 0);
        Pose dip = stance(0.03f, 0);
        Sym{a, dip}.r("chest", 22, -8, 0).r("head", -2, -14, 0);
        Pose raise = aimPose(aim, 0.3f, 0.0f, -6);
        Pose full = aimPose(aim, 1.f, 0.02f, 8);
        Pose loose = aimPose(aim, 0.f, 0.035f, -6);
        {
            v3 sh = jointPos(a, loose, "arm_l");
            kitf::bowHand(a, loose, sh + aim * 0.42f + v3(0, -0.06f, 0), normalize(aim + v3(0, -0.14f, 0)), -16);
            v3 back = jointPos(a, full, "hand_r") - aim * 0.13f + v3(0.03f, 0.03f, 0);
            ik(a, loose, "arm_r", "fore_r", "hand_r", back, -1, normalize(v3(0, 1, 0) + aim * 0.3f));
            bowCtl(R, loose, 0, 0, -0.025f);
        }
        Pose vib1 = loose, vib2 = loose;
        bowCtl(R, vib1, 0, 0, 0.016f);
        bowCtl(R, vib2, 0, 0, -0.006f);
        Pose reach = loose;
        {
            Sym{a, reach}.r("chest", 0, 10, 0);
            Xf Q = fk(a, reach, a.boneIndex("quiver"));
            ik(a, reach, "arm_r", "fore_r", "hand_r", Q(v3(0, QL + 0.16f, 0)) + v3(0.02f, 0.04f, 0), -1, v3(-1, 0.3f, 0.3f));
            orient(a, reach, "hand_r", basisY(v3(0, -1, 0.2f), v3(1, 0, 0)));
            bowCtl(R, reach, 0, 1);
        }
        c.keys = {{0.f, p0},
                  {2.f / 17, dip, 0.6f},
                  {5.f / 17, raise, 0.2f},
                  {7.5f / 17, full, 0.6f},
                  {8.5f / 17, full, 1.f, 3.f},
                  {9.f / 17, loose, 0.f, 0.6f},
                  {10.f / 17, vib1, 0.4f},
                  {11.f / 17, vib2, 0.6f},
                  {13.f / 17, reach, 0.5f},
                  {1.f, p0, 1.f}};
        c.fx = [ctlB = R.ctl](float t, Pose& p) {
            p.pos[ctlB].y = t < 9.f / 17 ? 2.f : (t < 12.5f / 17 ? 0.f : (t < 15.5f / 17 ? 1.f : 2.f));
        };
    }
    // cast: a high lobbed shot, the skull thrown back and the jaw agape
    {
        Clip& c = a.clip("cast", 14, 16, false, 7);
        v3 sky = normalize(v3(0, 1.f, 1.f));
        Pose p0 = stance(0, 0);
        Pose full = aimPose(sky, 1.f, 0.02f, 16);
        Sym{a, full}.r("jaw", 28, 0, 0);
        full.glow = 1.8f;
        Pose loose = aimPose(sky, 0.f, 0.04f, 6);
        bowCtl(R, loose, 0, 0, -0.03f);
        Pose hold = loose;
        bowCtl(R, hold, 0, 0, 0.012f);
        c.keys = {{0.f, p0}, {4.f / 13, full, 0.5f}, {6.5f / 13, full, 1.f, 3.f}, {7.f / 13, loose, 0.f},
                  {9.f / 13, hold, 0.6f}, {1.f, p0, 1.f}};
        c.fx = [ctlB = R.ctl](float t, Pose& p) { p.pos[ctlB].y = t < 7.f / 13 ? 2.f : (t < 12.f / 13 ? 0.f : 2.f); };
    }
    // death: the bones lose their binding - legs fold, the ribcage drops, the skull tumbles off
    {
        Clip& c = a.clip("death", 12, 14, false);
        Pose p0 = stance(0, 0);
        Pose jolt = stance(0, 0);
        {
            Sym s{a, jolt};
            s.t("root", 0, 0.0f, -0.04f);
            s.r("chest", -12, 14, 6);
            s.r("neck", -20, 10, 0);
            s.r("head", -20, 20, 0);
            s.r("jaw", 30, 0, 0);
            s.rs("arm", 1, -40, 0, 50);
            bowCtl(R, jolt, 0, 0);
        }
        Pose fold = a.pose();
        {
            Sym s{a, fold};
            s.t("root", 0.0f, -0.4f, 0.0f);
            s.r("pelvis", 20, 10, 8);
            s.r("spine", 30, 0, 10);
            s.r("chest", 30, 10, 0);
            s.r("neck", 20, 0, 0);
            s.r("head", 10, 30, 20);
            s.r("jaw", 24, 0, 0);
            foot(a, fold, 1, {0.2f, 0.056f, -0.04f}, 45, 0, 40);
            foot(a, fold, -1, {-0.18f, 0.056f, 0.08f}, -35, 0, 40);
            s.rs("arm", 1, -20, 0, 60);
            s.rs("fore", 1, -60);
            v3 at = jointPos(a, fold, "arm_l") + v3(-0.2f, -0.2f, 0.12f);
            kitf::bowHand(a, fold, v3(at.x, std::max(at.y, 0.25f), at.z), normalize(v3(-0.4f, -0.3f, 1.f)), 60, v3(0, 1, 0), -1);
            bowCtl(R, fold, 0, 0);
        }
        Pose heap = a.pose();
        {
            Sym s{a, heap};
            s.t("root", 0.02f, -0.6f, 0.04f);  // the pelvis drops onto the ground
            s.r("root", 0, 20, 0);
            s.r("pelvis", 15, 0, 8);
            s.r("spine", 30, 0, 14);
            s.r("chest", 22, 18, 10);
            s.r("neck", 30, 0, 0);
            s.t("head", 0.1f, -0.13f, 0.12f);  // the skull comes loose and rolls away in its hood
            s.r("head", 40, 60, 80);
            s.r("jaw", 30, 0, 15);
            foot(a, heap, 1, {0.24f, 0.056f, -0.02f}, 50, 0, 70);  // feet stay where they buckled, knees splay
            foot(a, heap, -1, {-0.22f, 0.056f, 0.1f}, -40, 0, 70);
            v3 at = jointPos(a, heap, "arm_l") + v3(-0.25f, 0, 0.12f);
            kitf::bowHand(a, heap, v3(at.x, 0.05f, at.z), normalize(v3(-0.4f, 0, 1.f)), 88, v3(0, 1, 0), -1);
            v3 rt = jointPos(a, heap, "arm_r") + v3(0.28f, 0, 0.1f);
            ik(a, heap, "arm_r", "fore_r", "hand_r", v3(rt.x, 0.07f, rt.z), -1, v3(0, 1, 0));
            s.r("loin_f", -70, 0, 0);  // the front rag folds over the thighs instead of hanging into the ground
            s.r("loin_b", 40, 0, 0);
            s.r("lantern", 0, 0, -35);  // the lantern tips over onto its side
            bowCtl(R, heap, 0, 0);
        }
        // halfway down the slump the feet are re-planted, so the joint blend doesn't drive them into the ground
        Pose slump = kit::lerp(fold, heap, 0.5f);
        foot(a, slump, 1, {0.22f, 0.056f, -0.03f}, 48, 0, 55);
        foot(a, slump, -1, {-0.2f, 0.056f, 0.09f}, -38, 0, 55);
        Pose settle = heap;
        Sym{a, settle}.t("head", 0.13f, -0.16f, 0.15f).r("head", 50, 80, 95);
        c.keys = {{0.f, p0}, {1.f / 11, jolt, 0.3f}, {4.f / 11, fold, 0.2f, 1.3f}, {5.25f / 11, slump, 0.f, 1.3f}, {6.5f / 11, heap, 0.f}, {8.f / 11, settle, 0.6f},
                  {1.f, settle, 1.f}};
    }
}
FORGE_ASSET("creep_dusk_ranged", build);
