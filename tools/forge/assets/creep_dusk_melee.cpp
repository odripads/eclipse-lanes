// creep_dusk_melee - Dusk ghoul brute. A hunched, long-armed corpse: sinewy limbs over a gaunt ribcage,
// a trapezius hump ridged with bone spurs, a stitched gash across the belly and a torn left flank that
// shows the ribs. Olive-grey dead skin mottled with bruise purple and rot, dark veins, grime on the hands
// and shins, a patch of bare skull, ember eyes and a hinged jaw full of jagged teeth. It drags a huge
// notched cleaver crusted with old blood; a rusted spiked pauldron sits on the left shoulder.
// Palette: corpse olive-grey, bruise violet, rust, bone, dried blood, ember red.
// Team accent: the ragged loincloth flaps and the rag knotted round the left arm.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int skin, bruise, rot, vein, grime, stitch, wound, bone, iron, edge, blood, leather, wood, eye, socket, mouth, team;
};

// Dead skin: low-frequency bruise blotches, rot patches, veins running along the limb (the noise is
// stretched along Y, so its zero lines run lengthwise) and, where `grime` > 0, dirt.
D corpse(float d, v3 p, const Mats& m, uint32_t seed, float grime = 0.f) {
    D r{d, m.skin};
    if (fbm(p * 8.f, 3, seed) > 0.3f) r.m = m.bruise;
    if (fbm(p * 13.f + v3(3, 1, 2), 3, seed + 7u) > 0.36f) r.m = m.rot;
    if (std::fabs(fbm(p * v3(16.f, 5.f, 16.f), 2, seed + 13u)) < 0.026f) r.m = m.vein;
    if (grime > 0.f && fbm(p * 18.f, 2, seed + 21u) + grime > 0.55f) r.m = m.grime;
    return r;
}

// ------------------------------------------------------------------ head (head space, face toward +Z)
D head(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.072f, -0.008f), {0.072f, 0.072f, 0.088f});                 // long cranium
    d = smin(d, capsule(q, {0.0f, 0.088f, 0.07f}, {0.048f, 0.084f, 0.06f}, 0.019f), 0.016f);  // heavy brow
    d = smin(d, sphere(q - v3(0.05f, 0.046f, 0.056f), 0.021f), 0.014f);                       // cheekbones
    d = smin(d, ellipsoid(p - v3(0, 0.026f, 0.064f), {0.048f, 0.03f, 0.054f}), 0.02f);         // muzzle
    d = smax(d, -ellipsoid(q - v3(0.066f, 0.02f, 0.03f), {0.018f, 0.024f, 0.03f}), 0.012f);   // sunken cheeks
    d = smin(d, rcone(q, {0.064f, 0.074f, -0.01f}, {0.15f, 0.112f, -0.085f}, 0.021f, 0.003f), 0.012f);  // swept ears
    D r = corpse(d, p, m, 3u);
    // a patch of bare skull over the left crown, its edge rotten
    float bare = fbm(p * 22.f, 2, 5u) + 0.9f * smoothstep(0.03f, 0.1f, -p.x) * smoothstep(0.08f, 0.14f, p.y) - 0.75f;
    if (bare > 0.f) r.m = m.bone;
    else if (bare > -0.08f) r.m = m.rot;
    // rotted nose: two slits in a flat dark pit
    r = Carve(r, ellipsoid(p - v3(0, 0.046f, 0.112f), {0.018f, 0.012f, 0.014f}), m.socket);
    // eyes: deep sockets with an ember at the bottom of each
    r = Carve(r, ellipsoid(q - v3(0.032f, 0.07f, 0.084f), {0.021f, 0.014f, 0.02f}), m.socket);
    r = U(r, sphere(q - v3(0.031f, 0.068f, 0.075f), 0.0095f), m.eye);
    // the underside of the upper jaw shows when the mouth opens
    if (p.y < 0.006f && p.z > 0.02f) r.m = m.mouth;
    // jagged upper teeth along the front of the muzzle
    for (int i = 0; i < 5; i++) {
        float a = (i - 2) * 0.42f;
        v3 b{0.042f * std::sin(a), 0.006f, 0.064f + 0.044f * std::cos(a)};
        r = U(r, rcone(p, b + v3(0, 0.012f, 0), b - v3(0, 0.014f + 0.005f * (i % 2), 0), 0.0075f, 0.0015f), m.bone);
    }
    return r;
}
// Lower jaw (jaw space: the hinge at the origin, the chin toward +Z): an underbite with two tusks.
D jaw(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, -0.022f, 0.052f), {0.052f, 0.022f, 0.058f});
    d = smin(d, capsule(q, {0.045f, -0.006f, 0.0f}, {0.04f, -0.026f, 0.06f}, 0.014f), 0.012f);  // jaw angle
    D r = corpse(d, p, m, 9u);
    if (p.y > -0.006f && length(v2(p.x, p.z - 0.05f)) < 0.04f) r.m = m.mouth;  // the tongue bed
    r = U(r, rcone(q, {0.034f, -0.008f, 0.084f}, {0.038f, 0.034f, 0.094f}, 0.011f, 0.002f), m.bone);  // tusks
    for (int i = 0; i < 3; i++) {
        float a = (i - 1) * 0.4f;
        v3 b{0.026f * std::sin(a), -0.002f, 0.06f + 0.036f * std::cos(a)};
        r = U(r, rcone(p, b - v3(0, 0.01f, 0), b + v3(0, 0.012f, 0), 0.006f, 0.0015f), m.bone);
    }
    return r;
}
D neck(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = capsule(p, {0, -0.04f, -0.01f}, {0, 0.12f, 0.01f}, 0.046f);
    d = smin(d, capsule(q, {0.032f, 0.11f, 0.02f}, {0.045f, -0.03f, 0.05f}, 0.016f), 0.014f);  // neck cords
    return corpse(d, p, m, 11u);
}

// ------------------------------------------------------------------ torso
// Gaunt ribcage with a trapezius hump, flat pecs, ribs pressing through the flanks, bone spurs along the
// spine and a torn left flank that shows three ribs over a dark wound. The pauldron strap crosses it.
D chest(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float cage = ellipsoid(p - v3(0, 0.07f, 0.0f), {0.158f, 0.13f, 0.112f});
    float d = smin(cage, ellipsoid(p - v3(0, 0.15f, -0.06f), {0.16f, 0.08f, 0.1f}), 0.04f);  // hump
    d = smin(d, capsule(q, {0.13f, 0.15f, -0.03f}, {0.02f, 0.21f, -0.02f}, 0.05f), 0.04f);   // trapezius
    d = smin(d, ellipsoid(q - v3(0.062f, 0.09f, 0.072f), {0.064f, 0.044f, 0.04f}), 0.02f);   // flat pecs
    // ribs pressing through the skin below the pecs (not over the sternum)
    float rf = std::fmod(p.y - 0.28f * std::fabs(p.x) + 1.f, 0.032f) - 0.016f;
    float ribMask = smoothstep(0.03f, 0.06f, std::fabs(p.x)) * smoothstep(0.075f, 0.04f, p.y) * smoothstep(-0.04f, -0.01f, p.y);
    d = groove(d, rf, 0.006f, 0.0045f * ribMask);
    D r = corpse(d, p, m, 17u);
    // torn left flank: a ragged hole through the skin, wound-dark inside, three ribs across it
    v3 hc{-0.13f, 0.045f, 0.02f};
    float hole = ellipsoid(p - hc, {0.05f, 0.05f, 0.06f}) + 0.008f * fbm(p * 60.f, 2, 23u);
    r = Carve(r, hole, m.wound);
    if (r.m != m.wound && hole < 0.01f) r.m = m.rot;  // a rotten rim round the tear
    for (int i = 0; i < 3; i++) {
        float y = 0.015f + 0.03f * i;
        float rib = std::max(std::fabs(cage + 0.012f) - 0.0065f, std::fabs(p.y - y - 0.25f * (p.z - 0.02f)) - 0.0065f);
        r = U(r, std::max(rib, hole - 0.004f), m.bone);
    }
    // bone spurs along the spine
    for (int i = 0; i < 4; i++) {
        float y = 0.03f + 0.055f * i;
        v3 a{0, y, -0.105f - 0.012f * i}, b{0, y + 0.045f, -0.17f - 0.02f * i};
        r = U(r, rcone(p, a, b, 0.017f, 0.003f), m.bone);
    }
    // leather strap from the left shoulder to the right armpit (holds the pauldron)
    float sx = (-p.x + p.y * 0.85f - 0.09f) * 0.76f;
    float strap = std::max(std::fabs(sx) - 0.014f, ellipsoid(p - v3(0, 0.072f, 0.0f), {0.162f, 0.142f, 0.122f}));
    r = U(r, std::max(strap, -ellipsoid(p - v3(0, 0.072f, 0.0f), {0.14f, 0.12f, 0.1f})), m.leather);
    return r;
}
// Sunken belly with a stitched gash across it.
D waist(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.075f, 0.0f), {0.118f, 0.135f, 0.088f});  // spans the 18 cm spine segment
    float seam = p.y - 0.06f - 0.02f * std::sin(p.x * 26.f) - 0.12f * p.x;  // the gash runs across the front
    float front = smoothstep(0.02f, 0.05f, p.z);
    d = groove(d, seam, 0.006f, 0.004f * front);
    D r = corpse(d, p, m, 29u);
    if (front > 0.5f) {
        if (std::fabs(seam) < 0.018f) r.m = m.rot;
        if (std::fabs(seam) < 0.005f) r.m = m.wound;
        float st = std::fabs(std::fmod(p.x + 1.f, 0.018f) - 0.009f);
        if (st < 0.0024f && std::fabs(seam) < 0.013f) {
            r.m = m.stitch;
            r.d -= 0.0015f;
        }
    }
    return r;
}
D hips(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, -0.01f, 0.0f), {0.125f, 0.105f, 0.095f});
    d = smin(d, sphere(q - v3(0.105f, 0.0f, 0.04f), 0.026f), 0.02f);  // hip bones jutting
    D r = corpse(d, p, m, 31u);
    // a knotted rope belt holding the loincloth
    float rope = length(v2(length(v2(p.x / 1.04f, p.z)) - 0.112f, p.y - 0.005f)) - 0.011f;
    rope += 0.002f * std::sin(std::atan2(p.z, p.x) * 40.f + p.y * 200.f);
    r = U(r, rope, m.leather);
    r = U(r, sphere(p - v3(0.06f, -0.004f, 0.1f), 0.017f), m.leather);  // the knot
    return r;
}
// Rusted spiked pauldron (pad space at the left shoulder, x mirrored to the right-hand convention).
D pauldron(v3 p, const Mats& m) {
    float o = ellipsoid(p - v3(0.02f, 0.025f, 0), {0.1f, 0.07f, 0.095f});
    float dome = std::max(o, (-0.01f + 0.3f * (p.x - 0.02f)) - p.y);
    D r{dome, m.iron};
    r = Paint(r, std::fabs(o + 0.004f) - 0.003f, m.edge);  // worn rim
    for (int i = 0; i < 3; i++) {
        float z = -0.045f + 0.045f * i;
        r = U(r, rcone(p, {0.04f, 0.07f, z}, {0.075f, 0.15f, z * 1.25f}, 0.016f, 0.0025f), m.edge);
    }
    return r;
}
// Ragged loincloth flap (team, panel space: hinge at the belt, hanging -Y, outer face +Z).
D flap(v3 p, bool back, const Mats& m) {
    Cloth c;
    c.w0 = 0.085f;
    c.w1 = 0.1f;
    c.len = back ? 0.3f : 0.28f;
    c.th = 0.006f;
    c.fold = 0.012f;
    c.nf = 2.f;
    c.wrap = 1.2f;
    c.tear = 0.045f;
    c.seed = back ? 2.f : 0.f;
    ClothD cd = cloth(v3(p.x, p.y, back ? -p.z : p.z), c);
    float d = std::max(cd.slab, -(length(v2(p.x - (back ? -0.035f : 0.04f), p.y + 0.19f)) - 0.013f));  // a hole
    return {d, m.team};
}
// Rag knotted round the left upper arm (arm space), a torn tail hanging from the knot.
D armRag(v3 p, const Mats& m) {
    float rr = length(v2(p.x, p.z));
    float band = std::max(std::fabs(p.y + 0.12f + 0.15f * p.x) - 0.026f, std::fabs(rr - 0.056f) - 0.008f);
    float tail = rbox(rot(p - v3(0.05f, -0.17f, 0.0f), v3(0, 0, 12)), {0.004f, 0.05f, 0.012f}, 0.003f);
    return {std::min(band, tail), m.team};
}

// ------------------------------------------------------------------ limbs (right side; the left mirrors x)
D upperArm(v3 p, const Mats& m, uint32_t s) { return corpse(armUpper(p, 0.3f, 0.063f, 1.f), p, m, s); }
D forearm(v3 p, const Mats& m, uint32_t s, bool wrapped) {
    float d = armFore(p, 0.29f, 0.062f, 1.f);
    D r = corpse(d, p, m, s, 0.5f * smoothstep(-0.1f, -0.25f, p.y));
    if (wrapped) {  // a filthy bandage round the wrist of the cleaver arm
        D w = banded(D{std::max(armFore(p, 0.29f, 0.068f, 0.4f) - 0.002f, std::max(p.y + 0.15f, -p.y - 0.28f)), m.grime},
                     p.y + 0.2f * p.x, 0.014f, m.leather);
        r = U(r, w);
    }
    return r;
}
D fistPart(v3 p, const Mats& m) { return corpse(fist(p, 1.05f), p, m, 41u, 0.6f); }
D clawPart(v3 p, const Mats& m) {
    D r = corpse(handOpen(p, 1.12f), p, m, 43u, 0.6f);
    for (int i = 0; i < 4; i++) {  // a long bone claw on each finger
        float z = (-0.028f + 0.0185f * i) * 1.12f * 1.1f;
        float len = (0.07f - 0.008f * std::fabs(i - 1.5f)) * 1.12f;
        v3 a{-0.018f * 1.12f, -0.085f * 1.12f - len, z};
        r = U(r, rcone(p, a + v3(0.004f, 0.01f, 0), a + v3(-0.02f, -0.035f, 0.003f), 0.0065f, 0.0012f), m.bone);
    }
    return r;
}
D thighPart(v3 p, const Mats& m, uint32_t s) { return corpse(legThigh(p, 0.31f, 0.07f, 1.f), p, m, s); }
D shinPart(v3 p, const Mats& m, uint32_t s) {
    return corpse(legShin(p, 0.31f, 0.056f, 1.f), p, m, s, 0.7f * smoothstep(-0.12f, -0.28f, p.y));
}
// Bare clawed foot (foot space: ankle at the origin, toes toward +Z, the sole at y = -0.055).
D footPart(v3 p, const Mats& m, uint32_t s) {
    v3 q = mirrorX(p);
    float heel = ellipsoid(p - v3(0, -0.032f, -0.01f), {0.036f, 0.034f, 0.045f});
    float sole = ellipsoid(p - v3(0, -0.04f, 0.07f), {0.045f, 0.022f, 0.075f});
    float d = smin(heel, sole, 0.03f);
    for (int i = 0; i < 3; i++) {
        float x = -0.026f + 0.026f * i;
        d = smin(d, capsule(p, {x, -0.04f, 0.1f}, {x * 1.15f, -0.045f, 0.15f}, 0.012f), 0.01f);
    }
    d = std::max(d, -(p.y + 0.055f));
    D r = corpse(d, p, m, s, 0.7f);
    for (int i = 0; i < 2; i++) {
        float x = 0.0f + 0.026f * i;
        r = U(r, rcone(q, {x, -0.042f, 0.155f}, {x * 1.15f, -0.054f, 0.185f}, 0.008f, 0.0015f), m.bone);
    }
    return r;
}

// ------------------------------------------------------------------ cleaver (bone space: the grip centre
// at the origin, the handle along +Y, the edge toward +Z, the flats facing +-X)
D cleaver(v3 p, const Mats& m) {
    float handle = rcone(p, {0, -0.075f, 0}, {0, 0.12f, 0}, 0.017f, 0.015f);
    D r = banded(D{handle, m.wood}, p.y, 0.012f, m.leather);
    r = U(r, sphere(p - v3(0, -0.08f, 0), 0.02f), m.iron);  // pommel knob
    // the blade: a heavy slab with a bellied, notched edge, a hanging hole and a thick spine
    float y0 = 0.1f, y1 = 0.52f;
    float u = sat((p.y - y0) / (y1 - y0));
    float edgeZ = 0.16f + 0.03f * std::sin(u * PI);
    float d2 = std::max(std::max(y0 - p.y, p.y - y1 + 0.03f * p.z / 0.16f), std::max(-0.035f - p.z, p.z - edgeZ));
    d2 = std::max(d2, -(length(v2(p.y - 0.46f, p.z + 0.005f)) - 0.015f));
    for (int i = 0; i < 3; i++) {
        float yy = 0.2f + 0.105f * i + 0.02f * (i == 1);
        d2 = std::max(d2, -(length(v2(p.y - yy, p.z - edgeZ - 0.004f)) - 0.011f - 0.004f * i));
    }
    float th = 0.0085f * smoothstep(edgeZ + 0.005f, edgeZ - 0.05f, p.z) + 0.0022f;
    float blade = extrude(d2, p.x, th);
    int bm = p.z > edgeZ - 0.028f ? m.edge : m.iron;
    // old blood crusted along the edge and splashed up the flat
    if (p.z > edgeZ - 0.06f - 0.04f * fbm(p * 30.f, 2, 51u) && fbm(p * 24.f, 2, 53u) > -0.15f) bm = m.blood;
    r = U(r, blade, bm);
    r = U(r, rbox(p - v3(0, 0.105f, -0.005f), {0.015f, 0.012f, 0.036f}, 0.004f), m.iron);  // collar
    return r;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 160;
    a.ppm = 52;
    a.anchor = {80, 108};
    a.worldHeight = 56;
    a.lineDepth = 0.06f;
    a.modelHeight = 1.4f;
    a.triBudget = 3500;
    a.texSize = 1024;
    a.voxel = 0.003f;
    a.meshVoxel = 0.003f;
    a.meshErr = 0.06f;
    a.aoRadius = 0.09f;
    a.teamColor = rgb(0xc8323a);  // Dusk red by default

    Mats m;
    Material sk = skin(rgb(0x7c8264), rgb(0x5e5866));  // olive-grey, mottling toward bruise violet
    sk.vary = 0.55f;
    sk.varyScale = 7;
    sk.grain = 0.1f;
    sk.grainScale = 90;
    sk.top = rgb(0x8c8e78);  // dusty highlights on the hump and shoulders
    sk.topAmt = 0.12f;
    sk.spec = 0.1f;
    m.skin = a.mat(sk);
    Material br = skin(rgb(0x6a5470), rgb(0x4e3a56));
    br.vary = 0.5f;
    m.bruise = a.mat(br);
    Material rt = skin(rgb(0x4a5034), rgb(0x2e3022));
    rt.vary = 0.6f;
    rt.varyScale = 18;
    rt.spec = 0.2f;
    rt.gloss = 30;  // a wet sheen
    m.rot = a.mat(rt);
    m.vein = a.mat(skin(rgb(0x4b3656), rgb(0x3a2944)));
    Material gr = leather(rgb(0x4a4030));
    gr.vary = 0.5f;
    m.grime = a.mat(gr);
    m.stitch = a.mat(flat(rgb(0x1e1812)));
    Material wd0 = skin(rgb(0x5a1a1e), rgb(0x2a0a0e));
    wd0.spec = 0.35f;
    wd0.gloss = 40;
    m.wound = a.mat(wd0);
    Material bn = skin(rgb(0xd6cba8), rgb(0x9c8e6c));
    bn.edge = 0.35f;
    bn.vary = 0.45f;
    m.bone = a.mat(bn);
    Material ir = metal(rgb(0x6e6560), 16, 0.4f, 0.35f);
    ir.albedo2 = rgb(0x7c4426);  // rust blotches
    ir.vary = 0.7f;
    ir.varyScale = 14;
    ir.metal = 0.6f;
    m.iron = a.mat(ir);
    m.edge = a.mat(metal(rgb(0xaeb2b6), 40, 0.9f, 0.6f));
    Material bl = skin(rgb(0x5e1712), rgb(0x3a0c0a));
    bl.vary = 0.6f;
    bl.varyScale = 20;
    bl.spec = 0.25f;
    m.blood = a.mat(bl);
    m.leather = a.mat(leather(rgb(0x4a3123)));
    Material wdm = leather(rgb(0x5c4128));
    wdm.grain = 0.12f;
    m.wood = a.mat(wdm);
    m.eye = a.mat(glow(rgb(0xff3a4a), 2.f, 0.9f, true));
    m.socket = a.mat(flat(rgb(0x140a0c)));
    m.mouth = a.mat(flat(rgb(0x2a0c10)));
    Material tm = cloth(rgb(0xd6d6d6), rgb(0x8a8a8a));
    tm.team = true;
    tm.vary = 0.55f;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.64f;
    b.spine = 0.12f;
    b.chest = 0.18f;
    b.neck = 0.15f;
    b.head = 0.05f;
    b.clavX = 0.07f;
    b.clavY = 0.15f;
    b.shoulder = 0.13f;
    b.upper = 0.3f;
    b.fore = 0.29f;
    b.hipX = 0.1f;
    b.hipY = -0.04f;
    b.thigh = 0.31f;
    b.shin = 0.31f;
    b.armOut = 12;
    humanoid(a, b);
    int jawB = a.bone("jaw", "head", {0, 0.026f, 0.012f});
    a.bone("cleaver", "hand_r", {0, -0.089f, 0.f}, {90, 0, 0});
    int padL = a.bone("pad_l", "clav_l", {-0.13f, 0.01f, 0}, {-35, 0, 0});  // tilted back against the hunch
    int tf = a.bone("tab_f", "pelvis", {0, -0.01f, 0.1f});
    int tb = a.bone("tab_b", "pelvis", {0, -0.01f, -0.1f});
    for (int i : {tf, tb}) {
        Bone& bn2 = a.bones[i];
        bn2.dyn = true;
        bn2.tip = {0, -0.28f, 0};
        bn2.stiff = 55;
        bn2.damp = 5;
        bn2.grav = 4;
        bn2.drag = 1.8f;
        bn2.maxAngle = 60;
    }

    const float K = 0.035f;
    a.part("hips", "pelvis", {-0.16f, -0.14f, -0.13f}, {0.16f, 0.12f, 0.13f}, [=](v3 p) { return hips(p, m); }, 0, K);
    a.part("waist", "spine", {-0.14f, -0.08f, -0.11f}, {0.14f, 0.23f, 0.11f}, [=](v3 p) { return waist(p, m); }, 0, K);
    a.part("chest", "chest", {-0.2f, -0.1f, -0.25f}, {0.2f, 0.28f, 0.15f}, [=](v3 p) { return chest(p, m); }, 0, K);
    a.part("neck", "neck", {-0.07f, -0.1f, -0.07f}, {0.07f, 0.18f, 0.09f}, [=](v3 p) { return neck(p, m); }, 0, 0.025f);
    a.part("head", "head", {-0.17f, -0.02f, -0.11f}, {0.17f, 0.17f, 0.14f}, [=](v3 p) { return head(p, m); }, 0, 0.015f);
    a.part("jaw", "jaw", {-0.07f, -0.06f, -0.02f}, {0.07f, 0.05f, 0.13f}, [=](v3 p) { return jaw(p, m); }, 1);
    a.part("pauldron", "pad_l", {-0.13f, -0.08f, -0.12f}, {0.11f, 0.19f, 0.12f},
           [=](v3 p) { return pauldron(v3(-p.x, p.y, p.z), m); }, 1);
    a.part("armrag", "arm_l", {-0.08f, -0.24f, -0.08f}, {0.08f, -0.06f, 0.08f}, [=](v3 p) { return armRag(v3(-p.x, p.y, p.z), m); }, 2)
        .team = true;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        uint32_t sd = s > 0 ? 60u : 70u;
        a.part("upperarm" + x, "arm" + x, {-0.09f, -0.34f, -0.09f}, {0.1f, 0.08f, 0.09f}, [=](v3 p) { return upperArm(mir(p), m, sd); },
               0, 0.03f);
        a.part("forearm" + x, "fore" + x, {-0.1f, -0.32f, -0.1f}, {0.1f, 0.05f, 0.1f},
               [=](v3 p) { return forearm(mir(p), m, sd + 1, s > 0); }, 0, 0.02f);
        if (s > 0)
            a.part("hand_r", "hand_r", {-0.07f, -0.15f, -0.07f}, {0.07f, 0.03f, 0.08f}, [=](v3 p) { return fistPart(p, m); }, 0, 0.015f);
        else
            a.part("hand_l", "hand_l", {-0.08f, -0.25f, -0.07f}, {0.06f, 0.03f, 0.09f}, [=](v3 p) { return clawPart(mir(p), m); }, 0,
                   0.015f);
        a.part("thigh" + x, "thigh" + x, {-0.11f, -0.37f, -0.1f}, {0.11f, 0.07f, 0.11f}, [=](v3 p) { return thighPart(mir(p), m, sd + 2); },
               0, K);
        a.part("shin" + x, "shin" + x, {-0.08f, -0.35f, -0.08f}, {0.08f, 0.05f, 0.08f}, [=](v3 p) { return shinPart(mir(p), m, sd + 3); },
               0, 0.02f);
        a.part("foot" + x, "foot" + x, {-0.06f, -0.07f, -0.07f}, {0.06f, 0.02f, 0.2f}, [=](v3 p) { return footPart(mir(p), m, sd + 4); },
               0, 0.015f);
    }
    a.part("loin_f", "tab_f", {-0.13f, -0.32f, -0.06f}, {0.13f, 0.03f, 0.05f}, [=](v3 p) { return flap(p, false, m); }, 2).team = true;
    a.part("loin_b", "tab_b", {-0.13f, -0.34f, -0.05f}, {0.13f, 0.03f, 0.06f}, [=](v3 p) { return flap(p, true, m); }, 2).team = true;
    a.part("cleaver", "cleaver", {-0.035f, -0.11f, -0.06f}, {0.035f, 0.54f, 0.23f}, [=](v3 p) { return cleaver(p, m); }, 3);

    int arm_l = a.boneIndex("arm_l");
    int th_r = a.boneIndex("thigh_r"), th_l = a.boneIndex("thigh_l");
    a.rig = [=](Pose& P) {
        v3 r = P.rot[arm_l];
        P.rot[padL] = {clampf(r.x * 0.2f, -20, 15), 0, clampf(r.z * 0.35f, -30, 15)};
        float fwd = std::min(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[tf].x += std::min(0.f, fwd + 10.f) * 0.9f;
        float back = std::max(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[tb].x += std::max(0.f, back - 5.f) * 0.8f;
    };

    // ================================================================== animation
    // Cleaver hand: wrist at `at`, the handle along `haft`, the edge toward `edge` (AUTO: the forearm's
    // line, a straight wrist). `hinge` is the elbow's hinge axis.
    auto grip = [&](Pose& p, v3 at, v3 haft, v3 edge, v3 hinge) {
        ik(a, p, "arm_r", "fore_r", "hand_r", at, -1, normalize(hinge));
        if (length2(edge) < 1e-6f) edge = normalize(at - jointPos(a, p, "fore_r"));
        v3 z = normalize(haft);
        v3 y = -normalize(edge - z * dot(edge, z));
        orient(a, p, "hand_r", m3{cross(y, z), y, z});
    };
    auto claw = [&](Pose& p, v3 at, v3 hinge, float curl) {
        ik(a, p, "arm_l", "fore_l", "hand_l", at, -1, normalize(hinge));
        Sym{a, p}.rs("hand", -1, curl, 0, -8);
    };
    // Hunched guard: knees bent wide, the back bowed, the head thrust forward on a craned neck. The cleaver
    // hangs low and forward at the right side, flat side up; the claw dangles in front of the left knee.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.07f - crouch, 0);
        s.r("pelvis", 12, 8, 0);
        s.r("spine", 18 + breath, 0, 0);
        s.r("chest", 24 - breath * 4, 4, 0);
        s.r("neck", -30 + breath * 2, -2, 0);
        s.r("head", -22, -8, 0);
        s.r("jaw", 6 + breath * 4, 0, 0);
        foot(a, p, 1, {0.16f, 0.055f, -0.08f}, 18, 0, 12);
        foot(a, p, -1, {-0.15f, 0.055f, 0.11f}, -10, 0, 12);
        float y = -crouch;
        grip(p, {0.27f, 0.5f + y + breath * 0.012f, 0.2f}, v3(0.35f, -0.3f, 1.f), v3(1.f, -0.4f, 0.f), v3(1, 0, 0.3f));
        claw(p, {-0.26f, 0.46f + y + breath * 0.015f, 0.2f}, v3(1, 0, -0.3f), 20);
        return p;
    };

    // idle: heaving, twitchy. The breath lifts the hump, the head jerks to one side and snaps back, the
    // claw twitches and the cleaver hand shifts its grip.
    {
        Clip& c = a.clip("idle", 16, 10, true);
        Pose p0 = stance(0, 0);
        Pose in = stance(0.012f, 1.f);
        Pose jerk = in;
        Sym{a, jerk}.r("neck", -26, 14, 8).r("head", -30, 22, 18).r("jaw", 14, 0, 0);
        Pose jerk2 = jerk;
        Sym{a, jerk2}.r("head", -28, 18, 14);
        Pose out = stance(0.004f, 0.3f);
        claw(out, {-0.25f, 0.5f, 0.24f}, v3(1, 0, -0.3f), 45);  // the claw clenches
        Sym{a, out}.r("head", -20, -12, -4);
        c.keys = {{0.f, p0, 0.3f}, {0.25f, in, 0.5f}, {0.31f, jerk, 0.f}, {0.5f, jerk2, 1.f}, {0.56f, in, 0.3f}, {0.78f, out, 0.6f}};
    }
    // run: a low loping lurch, the claw reaching ahead, the cleaver arm pumping
    {
        Clip& c = a.clip("run", 12, 14, true);
        c.travel = {0, 0, 3.6f};
        Gait g;
        g.hipX = 0.11f;
        g.ankle = 0.055f;
        g.stride = 0.27f;
        g.lift = 0.2f;
        g.yawOut = 8;
        g.kneeOut = 10;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = -0.075f + 0.04f * std::pow(0.5f + 0.5f * std::cos(4 * PI * (t - 0.3f)), 1.5f);
            s.t("root", 0, bob, 0);
            s.r("pelvis", 14, -10 * sw, 4 * std::sin(2 * PI * t));
            s.r("spine", 20, 2 * sw, 0);
            s.r("chest", 24, 12 * sw, -3 * std::sin(2 * PI * t));
            s.r("neck", -38, -8 * sw, 0);
            s.r("head", -18, -4 * sw, 0);
            s.r("jaw", 14, 0, 0);
            runLegs(a, p, t, g);
            v3 o{0, bob, 0};
            grip(p, o + v3(0.28f, 0.6f + 0.06f * sw, 0.16f - 0.22f * sw), v3(0.3f, 0.1f - 0.3f * sw, 1.f), v3(1.f, -0.5f, 0.f),
                 v3(1, 0, 0.3f));
            claw(p, o + v3(-0.26f, 0.58f - 0.06f * sw, 0.14f + 0.26f * sw), v3(1, 0, -0.3f), 25 - 15 * sw);
            c.keys.push_back({t, p});
        }
    }
    // attack: an overhead chop, 0.75 s. Anticipation (f0-f6): the ghoul rears up and twists right, the
    // cleaver hauled up behind its head, the claw thrown forward for balance; a held beat at the top.
    // Release (f8): the whole body crashes down - knees, back and neck - as the cleaver slams diagonally
    // into the ground in front of its left foot; it bounces once and is dragged back.
    {
        Clip& c = a.clip("attack", 16, 20, false, 8);
        Pose p0 = stance(0, 0);
        const v3 topAt{0.3f, 1.16f, -0.08f}, topHaft{0.35f, -0.1f, -1.f}, topEdge{-0.3f, 1.f, 0.15f};
        const v3 hitAt{0.02f, 0.4f, 0.44f}, hitHaft{-0.3f, -0.5f, 1.f}, hitEdge{-0.55f, -1.f, -0.2f};
        Pose rear = stance(-0.04f, 0);
        {
            Sym s{a, rear};
            s.r("pelvis", 6, 22, 0);
            s.r("spine", 8, 8, 0);
            s.r("chest", 4, 18, -6);
            s.r("neck", -22, -18, 0);
            s.r("head", -16, -14, 0);
            s.r("jaw", 16, 0, 0);
            grip(rear, {0.32f, 1.02f, 0.0f}, v3(0.4f, 0.3f, -1.f), v3(-0.2f, 1.f, 0.4f), v3(0.3f, 0, 1));
            claw(rear, {-0.3f, 0.78f, 0.36f}, v3(1, 0, -0.5f), 10);
        }
        Pose top = rear;
        {
            Sym s{a, top};
            s.t("root", 0, -0.04f, -0.04f);
            s.r("pelvis", 4, 26, 0);
            s.r("spine", 6, 10, 0);
            s.r("chest", 0, 22, -8);
            s.r("neck", -18, -22, 0);
            s.r("head", -14, -16, 0);
            s.r("jaw", 26, 0, 0);
            grip(top, topAt, topHaft, topEdge, v3(0.3f, 0, 1));
            claw(top, {-0.3f, 0.82f, 0.4f}, v3(1, 0, -0.5f), 5);
        }
        Pose hit = stance(0.1f, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.17f, 0.1f);
            s.r("pelvis", 18, -12, 0);
            s.r("spine", 26, -8, 0);
            s.r("chest", 30, -18, 6);
            s.r("neck", -46, 12, 0);
            s.r("head", -18, 8, 0);
            s.r("jaw", 30, 0, 0);
            foot(a, hit, -1, {-0.15f, 0.055f, 0.24f}, -12, 0, 14);  // the stomp
            foot(a, hit, 1, {0.17f, 0.055f, -0.1f}, 20, 0, 14);
            grip(hit, hitAt, hitHaft, hitEdge, v3(1, 0, 0.2f));
            claw(hit, {-0.34f, 0.66f, -0.18f}, v3(1, 0, 0.3f), 30);
        }
        // the downswing: in-betweens re-solve the hand along an arc round the shoulder so the cleaver
        // sweeps through a wide diagonal instead of cutting a straight line through the body
        auto swing = [&](float u) {
            Pose p = kit::lerp(top, hit, u);
            v3 sh = jointPos(a, p, "arm_r");
            v3 d0 = topAt - jointPos(a, top, "arm_r"), d1 = hitAt - jointPos(a, hit, "arm_r");
            float r = mixf(length(d0), length(d1), u) + 0.08f * std::sin(u * PI);
            v3 dir = normalize(normalize(d0) * (1.f - u) + normalize(d1) * u);
            auto mx = [u](v3 x, v3 y) { return normalize(x * (1.f - u) + y * u); };
            grip(p, sh + dir * r, mx(normalize(topHaft), normalize(hitHaft)), mx(normalize(topEdge), normalize(hitEdge)),
                 mx(v3(0.3f, 0, 1), v3(1, 0, 0.2f)));
            // keep the planted right foot planted; the left foot lifts and stamps down with the blow
            foot(a, p, 1, {0.165f, 0.055f, -0.09f}, 19, 0, 13);
            foot(a, p, -1, {-0.15f, 0.055f + 0.07f * std::sin(u * PI), mixf(0.11f, 0.24f, u)}, -11, 0, 13);
            return p;
        };
        Pose bounce = hit;
        {
            Sym s{a, bounce};
            s.t("root", 0, -0.155f, 0.1f);
            s.r("chest", 26, -16, 5);
            s.r("neck", -42, 10, 0);
            grip(bounce, hitAt + v3(0.01f, 0.06f, -0.01f), hitHaft + v3(0, 0.15f, 0), hitEdge, v3(1, 0, 0.2f));
        }
        Pose drag = stance(0.05f, 0);
        grip(drag, {0.21f, 0.48f, 0.3f}, v3(0.15f, -0.22f, 1.f), v3(0.7f, -1.f, 0.f), v3(1, 0, 0.3f));
        c.keys = {{0.f, p0},
                  {3.f / 15, rear, 0.4f},
                  {5.5f / 15, top, 1.f},
                  {6.6f / 15, swing(0.2f)},
                  {7.3f / 15, swing(0.55f)},
                  {7.7f / 15, swing(0.85f)},
                  {8.f / 15, hit, 0.f},
                  {9.f / 15, bounce, 0.5f},
                  {10.f / 15, hit, 0.6f},
                  {12.5f / 15, drag, 0.4f},
                  {1.f, p0, 1.f}};
    }
    // cast: a roar. The ghoul gathers itself low, then rears up with its arms flung wide and throws the
    // roar forward (release, frame 7): the jaw drops, the eyes flare and a shudder runs through it.
    {
        Clip& c = a.clip("cast", 14, 16, false, 7);
        Pose p0 = stance(0, 0);
        Pose gather = stance(0.08f, 0);
        {
            Sym s{a, gather};
            s.r("spine", 24, 0, 0);
            s.r("chest", 34, 0, 0);
            s.r("neck", -30, 0, 0);
            s.r("head", -10, 0, 0);
            s.r("jaw", 0, 0, 0);
            grip(gather, {0.2f, 0.52f, 0.06f}, v3(0.3f, -0.4f, 1.f), v3(1.f, -0.4f, 0.f), v3(1, 0, 0.3f));
            claw(gather, {-0.18f, 0.6f, 0.18f}, v3(1, 0, -0.3f), 50);
        }
        Pose rear = stance(-0.05f, 0);
        {
            Sym s{a, rear};
            s.r("pelvis", 2, 0, 0);
            s.r("spine", 0, 0, 0);
            s.r("chest", -8, 0, 0);
            s.r("neck", -12, 0, 0);
            s.r("head", -30, 0, 0);
            s.r("jaw", 26, 0, 0);
            grip(rear, {0.5f, 1.0f, -0.08f}, v3(0.5f, 0.6f, -0.4f), v3(0.4f, 0.2f, 1.f), v3(0, 0.3f, 1));
            claw(rear, {-0.5f, 1.0f, -0.06f}, v3(0, 0.3f, 1), 0);
        }
        rear.glow = 1.8f;
        Pose roar = stance(0.0f, 0);
        {
            Sym s{a, roar};
            s.t("root", 0, -0.08f, 0.06f);
            s.r("pelvis", 8, 0, 0);
            s.r("spine", 10, 0, 0);
            s.r("chest", 12, 0, 0);
            s.r("neck", -30, 0, 0);
            s.r("head", -8, 0, 0);
            s.r("jaw", 40, 0, 0);
            grip(roar, {0.46f, 0.82f, 0.18f}, v3(0.6f, 0.3f, 0.6f), v3(0.3f, -1.f, 0.2f), v3(0, 0.3f, 1));
            claw(roar, {-0.46f, 0.84f, 0.2f}, v3(0, 0.3f, 1), -10);
        }
        roar.glow = 3.f;
        Pose hold = roar;
        Sym{a, hold}.r("head", -12, 0, 0).r("jaw", 34, 0, 0);
        hold.glow = 2.2f;
        c.keys = {{0.f, p0}, {3.f / 13, gather, 0.8f, 1.6f}, {5.f / 13, rear, 0.3f, 1.8f}, {7.f / 13, roar, 0.f},
                  {10.f / 13, hold, 0.4f}, {1.f, p0, 1.f}};
        int chestB = a.boneIndex("chest"), headB = a.boneIndex("head");
        c.fx = [chestB, headB, jawB](float t, Pose& p) {
            float k = smoothstep(0.5f, 0.56f, t) * (1.f - smoothstep(0.68f, 0.86f, t));
            float j = std::sin(t * 170.f);
            p.rot[chestB] += v3(2.f * j, 1.5f * std::sin(t * 131.f), 0) * k;
            p.rot[headB] += v3(4.f * std::sin(t * 183.f), 3.f * j, 2.f * std::sin(t * 97.f)) * k;
            p.rot[jawB].x += 6.f * std::sin(t * 140.f) * k;
        };
    }
    // death: struck, the head snaps back; the knees buckle and the ghoul pitches forward onto its face,
    // the cleaver arm flung out ahead with the blade flat on the ground
    {
        Clip& c = a.clip("death", 12, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.06f, -0.06f);
            s.r("spine", 4, 6, 0);
            s.r("chest", 2, 12, 6);
            s.r("neck", -30, 0, 0);
            s.r("head", -34, 14, 10);
            s.r("jaw", 34, 0, 0);
            grip(hit, {0.4f, 0.74f, -0.06f}, v3(0.6f, 0.3f, -0.6f), v3(0.2f, 1.f, 0.f), v3(0.2f, 0, 1));
            claw(hit, {-0.38f, 0.72f, -0.02f}, v3(0, 0.3f, 1), 0);
        }
        Pose knees = a.pose();
        {
            Sym s{a, knees};
            s.t("root", 0.0f, -0.32f, 0.05f);
            s.r("pelvis", 16, 10, 0);
            s.r("spine", 22, 0, 0);
            s.r("chest", 22, 0, 8);
            s.r("neck", -6, 0, 0);
            s.r("head", 10, 0, 12);
            s.r("jaw", 22, 0, 0);
            foot(a, knees, 1, {0.12f, 0.13f, -0.24f}, 15, 45, 4);
            foot(a, knees, -1, {-0.11f, 0.13f, -0.18f}, -10, 45, 4);
            kitf::settle(a, knees, {{"shin_l", 0.055f}, {"shin_r", 0.055f}});
            grip(knees, {0.26f, 0.3f, 0.18f}, v3(0.3f, 0.05f, 1.f), v3(1.f, -0.3f, 0.f), v3(1, 0, 0.3f));
            claw(knees, {-0.22f, 0.24f, 0.2f}, v3(1, 0, -0.3f), 20);
        }
        Pose sink = kit::lerp(hit, knees, 0.45f);
        foot(a, sink, 1, {0.14f, 0.1f, -0.14f}, 14, 20, 8);
        foot(a, sink, -1, {-0.13f, 0.1f, 0.0f}, -10, 20, 8);
        Pose down = a.pose();
        v3 hz;
        {
            Sym s{a, down};
            s.t("root", 0.02f, 0.f, -0.45f);
            s.r("root", 80, 10, 0);
            s.r("pelvis", -2, 0, 4);
            s.r("spine", 8, 0, 4);
            s.r("chest", 6, 0, 0);
            s.r("neck", -10, 30, 0);
            s.r("head", -6, 34, 14);
            s.r("jaw", 26, 0, 0);
            s.rs("thigh", -1, 2, 0, 6);
            s.rs("shin", -1, 16);
            s.rs("foot", -1, 72);
            s.rs("thigh", 1, -8, 0, 14);
            s.rs("shin", 1, 30);
            s.rs("foot", 1, 68, 20, 0);
            s.r("tab_b", -34, 0, 0);
            kitf::settle(a, down, {{"pelvis", 0.1f}, {"chest", 0.13f}, {"neck", 0.1f}, {"shin_l", 0.06f}, {"shin_r", 0.06f}});
            m3 ch = kitf::axes(a, down, "chest");
            v3 fw = normalize(v3(ch.c1.x, 0, ch.c1.z)), sd = normalize(v3(ch.c0.x, 0, ch.c0.z));
            // the cleaver arm flung out ahead, the blade lying flat; the claw beside the head
            v3 tr = jointPos(a, down, "arm_r") - fw * 0.2f + sd * 0.22f;
            hz = normalize(fw * 0.45f + sd);
            grip(down, v3(tr.x, 0.06f, tr.z), hz, cross(hz, v3(0, 1, 0)), v3(0, 1, 0));  // edge sideways: flat on the ground
            v3 tl = jointPos(a, down, "arm_l") + fw * 0.06f - sd * 0.18f;
            claw(down, v3(tl.x, 0.09f, tl.z), v3(0, 1, 0), 30);
        }
        Pose tip = kit::lerp(knees, down, 0.45f);
        kitf::settle(a, tip, {{"foot_r", 0.08f}, {"foot_l", 0.08f}, {"shin_r", 0.06f}, {"shin_l", 0.06f}, {"hand_r", 0.12f}, {"hand_l", 0.07f}});
        {  // mid-fall the cleaver is already turning flat, so it skims over the ground instead of through it
            v3 hp = jointPos(a, tip, "hand_r");
            grip(tip, v3(hp.x, std::max(hp.y, 0.16f), hp.z), hz, cross(hz, v3(0, 1, 0)) + v3(0, -0.4f, 0), v3(0, 1, 0));
        }
        Pose settleP = down;
        Sym{a, settleP}.r("neck", -8, 34, 4).r("head", -4, 38, 18).r("jaw", 32, 0, 0);
        c.keys = {{0.f, p0},     {1.f / 11, hit, 0.3f},   {2.5f / 11, sink, 0.f, 1.3f}, {4.f / 11, knees, 0.3f, 1.4f},
                  {5.5f / 11, tip, 0.f, 1.3f}, {7.f / 11, down, 0.7f}, {8.5f / 11, settleP, 0.5f}, {1.f, down, 1.f}};
    }
}
FORGE_ASSET("creep_dusk_melee", build);
