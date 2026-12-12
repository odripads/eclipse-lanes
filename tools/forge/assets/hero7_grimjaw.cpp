// hero7 - Grimjaw, the Red Berserker. A hunched, slab-muscled brute well over two metres: grey-green
// skin streaked with red war paint and pale scars, a blood-red mohawk, a tusked underbite on its own jaw
// bone (it roars), a heavy fur mantle over the shoulders and a necklace of fangs. A giant single-bladed
// axe in the right hand and a smaller one in the left (the docs give him an axe in each hand; the right
// one is oversized so the silhouette reads as "giant axe").
// Palette: grey-green skin, rust red, dark fur brown, iron. Team accent: the kilt flaps and the rag
// knotted round the left arm.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int skin, paint, scar, fur, furDark, hair, tusk, iron, edge, wood, leather, legs, eye, mouth, team;
};

// ------------------------------------------------------------------ head (head space, face toward +Z)
float muzzle(v3 p) { return ellipsoid(p - v3(0, 0.075f, 0.09f), {0.078f, 0.052f, 0.062f}); }
D head(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float cran = ellipsoid(p - v3(0, 0.125f, -0.005f), {0.098f, 0.108f, 0.112f});
    float brow = ellipsoid(p - v3(0, 0.152f, 0.098f), {0.096f, 0.03f, 0.042f});
    float cheek = ellipsoid(q - v3(0.062f, 0.1f, 0.08f), {0.04f, 0.03f, 0.036f});
    float d = smin(cran, brow, 0.03f);
    d = smin(d, cheek, 0.025f);
    d = smin(d, muzzle(p), 0.03f);
    // broad flat nose with flared nostrils
    d = smin(d, ellipsoid(p - v3(0, 0.106f, 0.148f), {0.032f, 0.026f, 0.024f}), 0.015f);
    d = smax(d, -ellipsoid(q - v3(0.014f, 0.094f, 0.168f), {0.008f, 0.006f, 0.01f}), 0.004f);
    // small pointed ears swept back
    d = smin(d, rcone(q, {0.088f, 0.12f, 0.0f}, {0.135f, 0.16f, -0.05f}, 0.026f, 0.004f), 0.012f);
    // deep sockets under the brow
    d = smax(d, -ellipsoid(q - v3(0.04f, 0.127f, 0.122f), {0.024f, 0.013f, 0.02f}), 0.006f);
    D r{d, m.skin};
    // war paint: a red band across the eyes and two stripes down each cheek
    r = Paint(r, std::max(std::fabs(p.y - 0.128f) - 0.022f, 0.03f - p.z), m.paint);
    for (int i = 0; i < 2; i++) r = Paint(r, std::max(std::fabs(q.x - 0.05f - 0.018f * i) - 0.0055f, std::max(p.y - 0.11f, 0.06f - p.y)), m.paint);
    // glowing eyes
    r = Paint(r, ellipsoid(q - v3(0.04f, 0.126f, 0.116f), {0.014f, 0.0065f, 0.014f}), m.eye);
    // a scar across the brow
    r = Paint(r, std::max(std::fabs(p.y - 0.165f + 0.5f * (p.x - 0.03f)) - 0.003f, std::fabs(p.x - 0.03f) - 0.035f), m.scar);
    // the inside of the mouth (shows when the jaw drops) and upper fangs
    r = Paint(r, std::max(muzzle(p) + 0.01f, p.y - 0.05f), m.mouth);
    r = U(r, rcone(q, {0.03f, 0.05f, 0.13f}, {0.032f, 0.026f, 0.136f}, 0.007f, 0.002f), m.tusk);
    return r;
}
// Jaw (jaw space: the hinge under the ears, face toward +Z): a heavy underbite with two upturned tusks
D jaw(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, -0.025f, 0.065f), {0.084f, 0.045f, 0.078f});
    d = smin(d, ellipsoid(p - v3(0, -0.035f, 0.122f), {0.045f, 0.036f, 0.032f}), 0.02f);
    d = std::max(d, p.y - 0.005f);
    D r{d, m.skin};
    if (p.y > -0.004f) r.m = m.mouth;
    // red chin stripes
    for (int i = -1; i <= 1; i++) r = Paint(r, std::max(std::fabs(p.x - 0.022f * i) - 0.006f, 0.1f - p.z), m.paint);
    // tusks: from the jaw's front corners, curving up and out past the upper lip
    r = U(r, rcone3(q, {0.05f, -0.01f, 0.11f}, {0.062f, 0.04f, 0.125f}, {0.07f, 0.085f, 0.11f}, 0.017f, 0.011f, 0.003f, 0.008f), m.tusk);
    for (int i = 0; i < 3; i++) r = U(r, rcone(q, {0.012f + 0.012f * i, -0.005f, 0.14f - 0.008f * i}, {0.013f + 0.012f * i, 0.012f, 0.14f - 0.008f * i}, 0.005f, 0.002f), m.tusk);
    return r;
}
// Mohawk: a ragged crest from the brow over the crown, rising toward the back
D mohawk(v3 p, const Mats& m) {
    v3 c = p - v3(0, 0.125f, -0.005f);
    float outer = ellipsoid(c, {0.12f, 0.2f, 0.16f});
    float ang = std::atan2(c.z, c.y);  // 0 at the crown, + toward the face
    outer += 0.02f * std::fabs(std::sin(ang * 9.f)) - 0.025f * smoothstep(0.2f, 1.1f, ang);  // spiky tufts, low at the brow
    float d = std::max(outer, std::fabs(p.x) - 0.024f + 0.01f * smoothstep(0.03f, 0.f, -outer));
    d = std::max(d, -(ellipsoid(c, {0.08f, 0.09f, 0.1f})));
    d = std::max(d, -1.25f - ang);  // ends at the nape
    d = std::max(d, ang - 1.15f);   // starts at the brow
    d += 0.0025f * std::sin(p.z * 220.f + p.y * 60.f);  // strands
    return {d, m.hair};
}

// ------------------------------------------------------------------ torso
D hips(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.04f, -0.01f), {0.19f, 0.13f, 0.145f});
    return {d, m.legs};
}
D belly(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.07f, 0.035f), {0.172f, 0.15f, 0.135f});
    d = smin(d, ellipsoid(p - v3(0, 0.13f, -0.05f), {0.17f, 0.15f, 0.1f}), 0.05f);  // lower back
    // abdominal grooves
    d = groove(d, p.x, 0.008f, 0.006f * smoothstep(0.05f, 0.1f, p.z));
    d = groove(d, std::fabs(std::fmod(p.y + 1.f, 0.055f) - 0.0275f) - 0.0275f, 0.006f, 0.004f * smoothstep(0.08f, 0.13f, p.z));
    D r{d, m.skin};
    // red war paint: a broad slash across the gut
    r = Paint(r, std::max(std::fabs(p.y - 0.06f - 0.4f * p.x) - 0.018f, 0.05f - p.z), m.paint);
    return r;
}
D chest(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float ribs = ellipsoid(p - v3(0, 0.1f, -0.01f), {0.23f, 0.17f, 0.158f});
    float pec = ellipsoid(q - v3(0.092f, 0.13f, 0.085f), {0.1f, 0.072f, 0.07f});
    float trap = capsule(q, {0.04f, 0.25f, -0.045f}, {0.2f, 0.22f, -0.03f}, 0.072f);
    float hump = ellipsoid(p - v3(0, 0.17f, -0.1f), {0.21f, 0.14f, 0.12f});
    float lat = ellipsoid(q - v3(0.17f, 0.08f, -0.04f), {0.07f, 0.12f, 0.1f});
    float d = smin(ribs, pec, 0.04f);
    d = smin(d, trap, 0.06f);
    d = smin(d, hump, 0.06f);
    d = smin(d, lat, 0.04f);
    d = groove(d, p.x, 0.012f, 0.008f);                                         // sternum
    d = groove(d, pec + 0.004f, 0.006f, 0.004f * smoothstep(0.0f, 0.06f, p.y)); // under the pecs
    D r{d, m.skin};
    // three red claw stripes across the left pec, pale scars across the right
    for (int i = 0; i < 3; i++)
        r = Paint(r, std::max(std::fabs(p.y - 0.09f + 0.9f * (p.x + 0.09f) - 0.03f * i) - 0.0085f, std::max(std::fabs(p.x + 0.1f) - 0.07f, 0.03f - p.z)), m.paint);
    for (int i = 0; i < 2; i++)
        r = Paint(r, std::max(std::fabs(p.y - 0.14f - 0.6f * (p.x - 0.1f) + 0.04f * i) - 0.0035f, std::max(std::fabs(p.x - 0.1f) - 0.05f, 0.03f - p.z)), m.scar);
    // necklace of fangs on a cord
    float cordR = 0.0f;
    {
        v3 c = p - v3(0, 0.27f, 0.02f);
        float ring = length(v2(length(v2(c.x * 0.8f, c.z)) - 0.15f, c.y + 0.12f * (c.x * c.x / 0.03f))) - 0.006f;
        cordR = std::max(ring, -(c.z + 0.02f));
    }
    r = U(r, cordR, m.leather);
    for (int i = -2; i <= 2; i++) {
        float x = 0.045f * i;
        float y = 0.27f - 0.12f * (x * x * 0.64f / 0.03f) * 0.f - 0.12f * (x * x / 0.03f);
        float z = 0.02f + std::sqrt(std::max(0.f, 0.15f * 0.15f - x * x * 0.64f));
        r = U(r, rcone(p, {x, y, z + 0.004f}, {x * 1.05f, y - 0.05f + 0.01f * std::abs(i), z + 0.012f}, 0.011f, 0.002f), m.tusk);
    }
    return r;
}
// Fur mantle over the shoulders and upper back (chest space)
D mantle(v3 p, const Mats& m) {
    v3 c = p - v3(0, 0.2f, -0.035f);
    float o = ellipsoid(c, {0.33f, 0.17f, 0.215f});
    o = smin(o, ellipsoid(p - v3(0, 0.1f, -0.11f), {0.28f, 0.22f, 0.15f}), 0.06f);  // drape over the back
    float ang = std::atan2(p.x, p.z);
    float hem = 0.24f - 0.33f * smoothstep(0.6f, 2.4f, std::fabs(ang)) + 0.025f * std::fabs(std::sin(ang * 11.f));
    float tuft = 0.014f * fbm(p * 34.f, 3, 7u);
    float shell = std::max(o + tuft, -(o + 0.035f));
    shell = std::max(shell, (hem - p.y) / 2.f);
    shell = std::max(shell, -ellipsoid(p - v3(0, 0.3f, -0.0f), {0.11f, 0.12f, 0.11f}));  // neck hole
    D r{shell / 1.2f, m.fur};
    if (p.y < hem + 0.03f) r.m = m.furDark;  // darker, matted fringe
    // a leather strap with an iron ring holding it closed at the front
    r = U(r, torus(rot(p - v3(-0.06f, 0.21f, 0.15f), v3(80, 0, 0)), 0.026f, 0.007f), m.iron);
    return r;
}
D neck(v3 p, const Mats& m) {
    float d = capsule(p, {0, -0.04f, 0}, {0, 0.1f, 0.025f}, 0.072f);
    return {d, m.skin};
}
D belt(v3 p, const Mats& m) {
    float band = std::max(ellipsoid(p - v3(0, 0.03f, 0.0f), {0.205f, 0.3f, 0.168f}), std::fabs(p.y - 0.03f) - 0.036f);
    D d{band - 0.003f, m.leather};
    d = banded(d, p.x * 0.f + std::atan2(p.x, p.z) * 0.2f, 0.06f, m.legs);  // stitched panels
    // a round iron plate with a notched rim at the front
    v3 b = p - v3(0, 0.03f, 0.169f);
    float disc = std::max(length(v2(b.x, b.y)) - 0.05f, std::fabs(b.z) - 0.008f);
    disc = std::max(disc, -(length(v2(b.x, b.y)) - 0.032f + 0.0f) + 0.0f - 0.0f * b.z);
    D pl{disc, m.iron};
    pl = U(pl, std::max(length(v2(b.x, b.y)) - 0.03f, std::fabs(b.z) - 0.012f), m.iron);
    for (int i = 0; i < 6; i++) {
        float a = i * PI / 3.f;
        pl = Carve(pl, length(v2(b.x - 0.05f * std::cos(a), b.y - 0.05f * std::sin(a))) - 0.008f, m.iron);
    }
    return U(d, pl);
}
// Team kilt flap (flap bone space: hinge at the belt, hanging -Y, outer face +Z)
D kilt(v3 p, bool back, const Mats& m) {
    Cloth c;
    c.w0 = 0.12f;
    c.w1 = 0.15f;
    c.len = back ? 0.46f : 0.42f;
    c.th = 0.008f;
    c.fold = 0.016f;
    c.nf = 3.f;
    c.wrap = 0.7f;
    c.tear = 0.04f;
    c.seed = back ? 3.f : 1.f;
    ClothD cd = cloth(v3(p.x, p.y, back ? -p.z : p.z), c);
    return {cd.slab, m.team};
}
// Leather strips hanging over the outer thigh (thigh space)
D tasset(v3 p, const Mats& m) {
    float r = std::sqrt(p.x * p.x + (p.z + 0.005f) * (p.z + 0.005f));
    float a = std::atan2(p.z, p.x);
    float t = std::max(std::fabs(r - 0.15f) - 0.008f, std::fabs(a) - 1.0f);
    float bottom = -0.26f - 0.03f * std::fabs(std::sin(a * 6.f));
    t = std::max(t, std::max(p.y - 0.03f, bottom - p.y));
    D d{t, m.leather};
    d = Paint(d, std::fabs(std::fabs(std::fmod(a + 10.f, 0.5f) - 0.25f) - 0.25f) - 0.006f, m.legs);  // stitched into strips
    d = U(d, length(v3(p.x, p.y + 0.0f, p.z) - v3(0.158f, 0.0f, 0.f)) - 0.012f, m.iron);
    return d;
}

// ------------------------------------------------------------------ limbs (right side; the left mirrors x)
D upperArm(v3 p, bool ring, const Mats& m) {
    float d = armUpper(p, 0.36f, 0.08f, 1.5f);
    D r{d, m.skin};
    // red bands round the biceps
    for (int i = 0; i < 2; i++) r = Paint(r, std::fabs(p.y + 0.2f + 0.035f * i) - 0.009f, m.paint);
    if (ring) r = U(r, std::max(std::fabs(p.y + 0.1f) - 0.016f, armUpper(p, 0.36f, 0.086f, 1.5f) - 0.002f), m.iron);
    return r;
}
// Team rag knotted round the left upper arm (arm space, mirrored to the right-hand convention)
D armRag(v3 p, const Mats& m) {
    float band = std::max(std::fabs(p.y + 0.11f + 0.15f * p.x) - 0.03f, armUpper(p, 0.36f, 0.091f, 1.5f) - 0.002f);
    band = std::max(band, -(armUpper(p, 0.36f, 0.08f, 1.5f) + 0.004f));
    band += 0.002f * std::sin(std::atan2(p.x, p.z) * 9.f);
    float tail = rbox(rot(p - v3(0.085f, -0.15f, -0.03f), v3(10, 0, 30)), {0.008f, 0.06f, 0.022f}, 0.005f);
    return {std::min(band, tail), m.team};
}
D forearm(v3 p, const Mats& m) {
    float d = armFore(p, 0.34f, 0.07f, 1.3f);
    D r{d, m.skin};
    // leather bracer from the wrist halfway up, iron studs
    float br = std::max(armFore(p, 0.34f, 0.077f, 1.0f) - 0.002f, std::max(-p.y - 0.33f, p.y + 0.15f));
    D b = banded(D{br, m.leather}, p.y, 0.045f, m.legs);
    for (int i = 0; i < 3; i++) b = U(b, length(p - v3(0.075f, -0.2f - 0.05f * i, 0.0f)) - 0.009f, m.iron);
    return U(r, b);
}
D hand(v3 p, const Mats& m) {
    float d = fist(p, 1.25f);
    D r{d, m.skin};
    // knuckle wraps
    float w = std::max(fist(p, 1.25f) - 0.003f, std::max(-p.y - 0.09f, p.y + 0.035f));
    r = U(r, banded(D{w, m.leather}, p.y + 0.3f * p.z, 0.02f, m.legs));
    return r;
}
D thighPart(v3 p, const Mats& m) {
    float d = legThigh(p, 0.46f, 0.122f, 1.3f);
    return {d, m.legs};
}
D shinPart(v3 p, const Mats& m) {
    float d = legShin(p, 0.44f, 0.094f, 1.2f);
    D r{d, m.legs};
    // fur wrapped round the shin above the boot, bound with a cord
    float fw = std::max(legShin(p, 0.44f, 0.11f, 0.8f) + 0.01f * fbm(p * 40.f, 2, 3u), std::max(p.y + 0.18f, -p.y - 0.36f));
    D f{fw / 1.15f, m.fur};
    f = Paint(f, std::fabs(p.y + 0.27f + 0.2f * p.x) - 0.007f, m.leather);
    return U(r, f);
}
D bootFoot(v3 p, const Mats& m) {
    float heel = ellipsoid(p - v3(0, -0.04f, -0.01f), {0.062f, 0.06f, 0.075f});
    float toe = ellipsoid(p - v3(0, -0.055f, 0.11f), {0.058f, 0.042f, 0.1f});
    float d = smin(heel, toe, 0.05f);
    d = smax(d, -(p.y + 0.09f), 0.008f);
    D r{d, m.leather};
    if (p.y < -0.075f) r.m = m.legs;
    // iron toe cap
    r = U(r, std::max(ellipsoid(p - v3(0, -0.055f, 0.13f), {0.062f, 0.046f, 0.085f}) - 0.002f, 0.12f - p.z), m.iron);
    return r;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 42;
    a.anchor = {96, 128};
    a.worldHeight = 100;
    a.lineDepth = 0.07f;
    a.modelHeight = 2.15f;
    a.triBudget = 8800;
    a.texSize = 1024;
    a.voxel = 0.0036f;
    a.meshVoxel = 0.0036f;
    a.meshErr = 0.06f;
    a.aoRadius = 0.14f;

    Mats m;
    Material sk = skin(rgb(0x8c9e7c), rgb(0x5e7054));
    sk.vary = 0.4f;
    sk.top = rgb(0x9aa888);
    sk.topAmt = 0.15f;
    m.skin = a.mat(sk);
    m.paint = a.mat(skin(rgb(0xb8301f), rgb(0x8a1e14)));
    m.scar = a.mat(skin(rgb(0xc2b49a)));
    Material fr = cloth(rgb(0x7a5638), rgb(0x4a3020));
    fr.vary = 0.6f;
    fr.grain = 0.2f;
    fr.grainScale = 90;
    m.fur = a.mat(fr);
    m.furDark = a.mat(cloth(rgb(0x4e3624), rgb(0x30201a)));
    Material hr = cloth(rgb(0xc0331c), rgb(0x7a1c10));
    hr.grain = 0.15f;
    hr.grainScale = 120;
    m.hair = a.mat(hr);
    Material tk = skin(rgb(0xe8dcb8), rgb(0xb0a07a));
    tk.edge = 0.3f;
    m.tusk = a.mat(tk);
    Material ir = metal(rgb(0x787470), 18, 0.45f, 0.4f);
    ir.albedo2 = rgb(0x7c4426);
    ir.vary = 0.5f;
    ir.varyScale = 16;
    m.iron = a.mat(ir);
    m.edge = a.mat(metal(rgb(0xd0d4da), 60, 1.f, 0.7f));
    Material wd = leather(rgb(0x7a4a2a));
    wd.vary = 0.5f;
    wd.grain = 0.12f;
    m.wood = a.mat(wd);
    m.leather = a.mat(leather(rgb(0x6a4630)));
    m.legs = a.mat(leather(rgb(0x4a3428)));
    m.eye = a.mat(glow(rgb(0xff6a2a), 2.2f, 0.9f, true));
    m.mouth = a.mat(flat(rgb(0x2a0e0c)));
    Material tm = cloth(rgb(0xdedede), rgb(0x9a9a9a));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 1.06f;
    b.spine = 0.15f;
    b.chest = 0.24f;
    b.neck = 0.25f;
    b.head = 0.06f;
    b.clavX = 0.09f;
    b.clavY = 0.2f;
    b.shoulder = 0.2f;
    b.upper = 0.36f;
    b.fore = 0.34f;
    b.hipX = 0.13f;
    b.hipY = -0.06f;
    b.thigh = 0.46f;
    b.shin = 0.44f;
    b.armOut = 14;
    humanoid(a, b);
    int jawB = a.bone("jaw", "head", {0, 0.05f, 0.03f});
    a.bone("axe_r", "hand_r", {0, -0.106f, 0.f}, {90, 0, 0});
    a.bone("axe_l", "hand_l", {0, -0.106f, 0.f}, {90, 0, 0});
    int lf = a.bone("kilt_f", "pelvis", {0, -0.02f, 0.15f});
    int lb = a.bone("kilt_b", "pelvis", {0, -0.02f, -0.14f});
    for (int i : {lf, lb}) {
        Bone& bn = a.bones[i];
        bn.dyn = true;
        bn.tip = {0, -0.42f, 0};
        bn.stiff = 50;
        bn.damp = 6;
        bn.grav = 5;
        bn.drag = 1.8f;
        bn.maxAngle = 60;
    }

    // ---- parts. group 0 = body, 1 = clothing and gear (hard), 2 = fur and cloth, 3 = axes
    const float K = 0.045f;
    a.part("hips", "pelvis", {-0.23f, -0.2f, -0.19f}, {0.23f, 0.11f, 0.17f}, [=](v3 p) { return hips(p, m); }, 0, K);
    a.part("belly", "spine", {-0.21f, -0.1f, -0.19f}, {0.21f, 0.3f, 0.19f}, [=](v3 p) { return belly(p, m); }, 0, K);
    a.part("chest", "chest", {-0.31f, -0.1f, -0.25f}, {0.31f, 0.36f, 0.19f}, [=](v3 p) { return chest(p, m); }, 0, K);
    a.part("neck", "neck", {-0.1f, -0.12f, -0.09f}, {0.1f, 0.18f, 0.12f}, [=](v3 p) { return neck(p, m); }, 0, 0.04f);
    a.part("head", "head", {-0.15f, -0.0f, -0.13f}, {0.15f, 0.26f, 0.19f}, [=](v3 p) { return head(p, m); }, 0, 0.02f);
    a.part("jaw", "jaw", {-0.1f, -0.08f, -0.02f}, {0.1f, 0.1f, 0.17f}, [=](v3 p) { return jaw(p, m); }, 1).voxel = 0.003f;
    a.part("mohawk", "head", {-0.04f, 0.05f, -0.19f}, {0.04f, 0.35f, 0.17f}, [=](v3 p) { return mohawk(p, m); }, 1);
    a.part("mantle", "chest", {-0.38f, -0.16f, -0.3f}, {0.38f, 0.42f, 0.22f}, [=](v3 p) { return mantle(p, m); }, 2);
    a.part("belt", "pelvis", {-0.24f, -0.03f, -0.2f}, {0.24f, 0.09f, 0.21f}, [=](v3 p) { return belt(p, m); }, 1);
    a.part("kilt_f", "kilt_f", {-0.17f, -0.48f, -0.06f}, {0.17f, 0.02f, 0.06f}, [=](v3 p) { return kilt(p, false, m); }, 2).team = true;
    a.part("kilt_b", "kilt_b", {-0.17f, -0.52f, -0.06f}, {0.17f, 0.02f, 0.06f}, [=](v3 p) { return kilt(p, true, m); }, 2).team = true;
    a.part("armrag", "arm_l", {-0.12f, -0.26f, -0.12f}, {0.12f, -0.02f, 0.12f}, [=](v3 p) { return armRag(v3(-p.x, p.y, p.z), m); }, 1)
        .team = true;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        bool ring = s > 0;
        a.part("upperarm" + x, "arm" + x, {-0.13f, -0.42f, -0.13f}, {0.14f, 0.11f, 0.13f},
               [=](v3 p) { return upperArm(mir(p), ring, m); }, 0, 0.04f);
        a.part("forearm" + x, "fore" + x, {-0.11f, -0.38f, -0.11f}, {0.11f, 0.05f, 0.11f}, [=](v3 p) { return forearm(mir(p), m); },
               0, 0.03f);
        a.part("hand" + x, "hand" + x, {-0.08f, -0.17f, -0.08f}, {0.08f, 0.04f, 0.1f}, [=](v3 p) { return hand(mir(p), m); }, 1);
        a.part("thigh" + x, "thigh" + x, {-0.17f, -0.53f, -0.16f}, {0.17f, 0.11f, 0.17f}, [=](v3 p) { return thighPart(mir(p), m); }, 0,
               K);
        a.part("tasset" + x, "thigh" + x, {-0.18f, -0.33f, -0.18f}, {0.18f, 0.05f, 0.18f}, [=](v3 p) { return tasset(mir(p), m); }, 1);
        a.part("shin" + x, "shin" + x, {-0.14f, -0.49f, -0.14f}, {0.14f, 0.08f, 0.14f}, [=](v3 p) { return shinPart(mir(p), m); }, 0,
               0.03f);
        a.part("boot" + x, "foot" + x, {-0.08f, -0.1f, -0.1f}, {0.08f, 0.04f, 0.23f}, [=](v3 p) { return bootFoot(mir(p), m); }, 1);
    }
    Axe big;
    big.hl = 0.98f;
    big.hr = 0.027f;
    big.bw = 0.4f;
    big.bh = 0.52f;
    big.th = 0.034f;
    Axe small;
    small.hl = 0.66f;
    small.hr = 0.021f;
    small.bw = 0.25f;
    small.bh = 0.31f;
    small.th = 0.025f;
    const float GR = 0.14f, GL = 0.11f;  // grip height above each butt
    a.part("axe_r", "axe_r", {-0.06f, -GR - 0.06f, -0.22f}, {0.06f, big.hl - GR + 0.18f, 0.5f},
           [=](v3 p) { return axeShape(p + v3(0, GR, 0), big, m.wood, m.iron, m.edge, m.leather); }, 3);
    a.part("axe_l", "axe_l", {-0.05f, -GL - 0.05f, -0.17f}, {0.05f, small.hl - GL + 0.13f, 0.33f},
           [=](v3 p) { return axeShape(p + v3(0, GL, 0), small, m.wood, m.iron, m.edge, m.leather); }, 3);

    // ---- rig: the kilt flaps clear the thighs
    int th_r = a.boneIndex("thigh_r"), th_l = a.boneIndex("thigh_l");
    a.rig = [th_r, th_l, lf, lb](Pose& P) {
        float fwd = std::min(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[lf].x += std::min(0.f, fwd + 10.f) * 0.9f;
        float back = std::max(P.rot[th_r].x, P.rot[th_l].x);
        P.rot[lb].x += std::max(0.f, back - 5.f) * 0.8f;
    };

    // ================================================================== animation
    // Hand on an axe haft: wrist at `at`, the haft pointing along `haft` (model space) out of the thumb
    // side, the blade's edge facing `edge` (zero: in line with the forearm, a straight wrist).
    auto grip = [&](Pose& p, int side, v3 at, v3 haft, v3 edge, v3 hint) {
        std::string s = side > 0 ? "_r" : "_l";
        ik(a, p, "arm" + s, "fore" + s, "hand" + s, at, -1, normalize(hint));
        if (length2(edge) < 1e-6f) edge = normalize(at - jointPos(a, p, "fore" + s));
        v3 z = normalize(haft);
        v3 y = -normalize(edge - z * dot(edge, z));
        orient(a, p, "hand" + s, m3{cross(y, z), y, z});
    };
    const v3 AUTO{0.f};
    // Hunched stance: head jutting, knees bent wide, the giant axe hanging forward from the right hand
    // with its head low, the small axe ready in the left.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.1f - crouch, 0);
        s.r("pelvis", 10, 8, 0);
        s.r("spine", 14 + breath, 0, 0);
        s.r("chest", 14 - breath * 2.5f, 4, 0);
        s.r("neck", -26 + breath, 0, 0);
        s.r("head", -14, -6, 0);
        s.rs("clav", 1, 0, 0, breath * 2.f);
        s.rs("clav", -1, 0, 0, breath * 2.f);
        foot(a, p, 1, {0.22f, 0.09f, -0.1f}, 20, 0, 14);
        foot(a, p, -1, {-0.21f, 0.09f, 0.14f}, -8, 0, 14);
        float y = -crouch - breath * 0.01f;
        grip(p, 1, {0.44f, 1.0f + y, 0.2f}, v3(0.15f, -0.45f, 1.f), v3(1.f, -0.2f, 0.f), v3(1, 0.2f, -0.6f));
        grip(p, -1, {-0.42f, 1.02f + y, 0.22f}, v3(-0.15f, -0.15f, 1.f), v3(-1.f, -0.3f, 0.f), v3(-1, 0.2f, -0.6f));
        return p;
    };

    // idle: heavy breathing, shoulders heaving, a snort and a roll of the neck
    {
        Clip& c = a.clip("idle", 16, 8, true);
        Pose p0 = stance(0, 0), p1 = stance(0.015f, 1.f), p2 = stance(0.006f, 0.6f);
        Sym{a, p1}.r("head", -18, 4, 6);
        Sym{a, p2}.r("neck", -22, -8, -4).r("head", -10, -10, -4);
        c.keys = {{0.f, p0}, {0.35f, p1}, {0.7f, p2}};
        c.fx = [jawB](float t, Pose& p) { p.rot[jawB].x += 4.f * std::max(0.f, std::sin(2 * PI * t)); };  // breathing through the teeth
    }
    // run: a heavy, lumbering charge - big drop on each step, weight rolling side to side, axes swinging
    {
        Clip& c = a.clip("run", 12, 14, true);
        c.travel = {0, 0, 3.6f};
        Gait g;
        g.hipX = 0.15f;
        g.ankle = 0.09f;
        g.stride = 0.36f;
        g.lift = 0.22f;
        g.yawOut = 10;
        g.kneeOut = 12;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float sd = std::sin(2 * PI * t);
            // lowest right after each contact: the weight lands hard
            float bob = -0.13f + 0.07f * std::pow(0.5f + 0.5f * std::cos(4 * PI * (t - 0.3f)), 2.f);
            s.t("root", 0.03f * sd, bob, 0.f);
            s.r("pelvis", 12, -12 * sw, 7 * sd);
            s.r("spine", 18, 4 * sw, -4 * sd);
            s.r("chest", 16, 14 * sw, -3 * sd);
            s.r("neck", -30, -8 * sw, 2 * sd);
            s.r("head", -14, -6 * sw, 0);
            runLegs(a, p, t, g);
            // arms swing opposite the legs, the blades kept flat so their broad sides show
            v3 o{0.03f * sd, bob, 0.f};
            grip(p, 1, o + v3(0.46f, 1.06f + 0.06f * sw, 0.04f - 0.3f * sw), v3(0.15f, -0.35f - 0.3f * sw, 1.f), v3(1, -0.2f, 0),
                 v3(1, 0.2f, -0.6f));
            grip(p, -1, o + v3(-0.44f, 1.06f - 0.06f * sw, 0.04f + 0.3f * sw), v3(-0.15f, -0.35f + 0.3f * sw, 1.f), v3(-1, -0.2f, 0),
                 v3(-1, 0.2f, -0.6f));
            c.keys.push_back({t, p});
        }
        c.fx = [jawB](float t, Pose& p) { p.rot[jawB].x += 6.f; };
    }
    // attack: overhead chop. 0.7 s: the giant axe hauled up behind his head, a hang at the top, then the
    // whole body crashes down with it - impact at 0.35 s (frame 7), recoil, recover.
    {
        Clip& c = a.clip("attack", 15, 20, false, 7);
        Pose p0 = stance(0, 0);
        Pose up = stance(-0.03f, 0);
        {
            Sym s{a, up};
            s.r("pelvis", 6, 18, 0);
            s.r("spine", 0, 10, 0);
            s.r("chest", -12, 16, -6);
            s.r("neck", -14, -16, 0);
            s.r("head", -14, -10, 0);
            s.r("jaw", 14, 0, 0);
            grip(up, 1, {0.22f, 2.0f, -0.12f}, v3(-0.05f, 0.35f, -1.f), v3(0, 1, 0.1f), v3(1, 0.f, 0.3f));
            grip(up, -1, {-0.38f, 1.35f, 0.42f}, v3(-0.2f, 0.5f, 1.f), AUTO, v3(-1, 0.3f, 0));
        }
        Pose top = up;
        {
            Sym s{a, top};
            s.r("chest", -16, 18, -6);
            grip(top, 1, {0.2f, 2.06f, -0.2f}, v3(-0.05f, 0.1f, -1.f), v3(0, 1, -0.2f), v3(1, 0.f, 0.3f));
        }
        Pose chop = stance(0.12f, 0);
        {
            Sym s{a, chop};
            s.t("root", 0, -0.26f, 0.16f);
            s.r("pelvis", 18, -6, 0);
            s.r("spine", 24, -6, 0);
            s.r("chest", 28, -10, 4);
            s.r("neck", -40, 8, 0);
            s.r("head", -16, 6, 0);
            s.r("jaw", 26, 0, 0);
            foot(a, chop, -1, {-0.22f, 0.09f, 0.4f}, -8, 0, 14);  // stamps forward into the blow
            foot(a, chop, 1, {0.24f, 0.09f, -0.14f}, 24, 0, 14);
            grip(chop, 1, {0.14f, 1.0f, 0.74f}, v3(-0.05f, -0.68f, 0.72f), v3(0, -0.8f, 0.6f), v3(1, 0.2f, -0.4f));
            grip(chop, -1, {-0.5f, 1.0f, 0.06f}, v3(-0.3f, 0.2f, 1.f), AUTO, v3(-1, 0.2f, -0.6f));
        }
        Pose recoil = chop;
        {
            Sym s{a, recoil};
            s.t("root", 0, -0.22f, 0.14f);
            s.r("chest", 22, -8, 4);
            grip(recoil, 1, {0.15f, 1.06f, 0.7f}, v3(-0.05f, -0.55f, 0.85f), v3(0, -0.6f, 0.8f), v3(1, 0.2f, -0.4f));
        }
        c.keys = {{0.f, p0},          {3.f / 14, up, 0.4f},        {5.f / 14, top, 1.f, 2.6f}, {7.f / 14, chop, 0.f},
                  {8.5f / 14, recoil, 0.5f}, {10.5f / 14, recoil, 0.8f}, {1.f, p0, 1.f}};
    }
    // cast: rage. Hunches and gathers, then rears up and roars with the axes flung wide (release at
    // 0.35 s, frame 7); the roar shakes through him before he settles.
    {
        Clip& c = a.clip("cast", 15, 20, false, 7);
        Pose p0 = stance(0, 0);
        Pose gather = stance(0.12f, 0);
        {
            Sym s{a, gather};
            s.r("spine", 24, 0, 0);
            s.r("chest", 22, 0, 0);
            s.r("neck", -10, 0, 0);
            s.r("head", 16, 0, 0);
            grip(gather, 1, {0.18f, 0.9f, 0.36f}, v3(-0.6f, 0.4f, 0.6f), AUTO, v3(1, 0.2f, -0.4f));
            grip(gather, -1, {-0.18f, 0.92f, 0.38f}, v3(0.6f, 0.45f, 0.6f), AUTO, v3(-1, 0.2f, -0.4f));
        }
        Pose roar = stance(-0.06f, 0);
        {
            Sym s{a, roar};
            s.r("pelvis", 0, 0, 0);
            s.r("spine", -4, 0, 0);
            s.r("chest", -18, 0, 0);
            s.r("neck", -16, 0, 0);
            s.r("head", -26, 0, 0);
            s.r("jaw", 36, 0, 0);
            grip(roar, 1, {0.82f, 1.72f, 0.12f}, v3(0.5f, 0.85f, 0.2f), AUTO, v3(0.2f, 0.2f, -1));
            grip(roar, -1, {-0.82f, 1.72f, 0.12f}, v3(-0.5f, 0.85f, 0.2f), AUTO, v3(-0.2f, 0.2f, -1));
        }
        roar.glow = 2.6f;
        Pose hold = roar;
        Sym{a, hold}.r("head", -22, 0, 0).r("jaw", 30, 0, 0);
        hold.glow = 2.f;
        c.keys = {{0.f, p0}, {3.5f / 14, gather, 0.7f, 2.f}, {7.f / 14, roar, 0.2f}, {11.f / 14, hold, 0.4f}, {1.f, p0, 1.f}};
        int chestB = a.boneIndex("chest"), headB = a.boneIndex("head");
        c.fx = [chestB, headB, jawB](float t, Pose& p) {
            // the roar shudders through the chest and head, dying away
            float k = smoothstep(0.42f, 0.5f, t) * (1.f - smoothstep(0.6f, 0.82f, t));
            float j = std::sin(t * 160.f);
            p.rot[chestB] += v3(1.5f * j, 1.2f * std::sin(t * 131.f), 0) * k;
            p.rot[headB] += v3(3.f * std::sin(t * 173.f), 2.5f * j, 0) * k;
            p.rot[jawB].x += 5.f * std::sin(t * 120.f) * k;
        };
    }
    // death: the knees buckle, he drops onto them and topples forward onto his face, the axes falling flat
    {
        Clip& c = a.clip("death", 12, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.08f, -0.1f);
            s.r("spine", -8, 6, 0);
            s.r("chest", -14, 10, 4);
            s.r("neck", -10, 0, 0);
            s.r("head", -24, 8, 0);
            s.r("jaw", 30, 0, 0);
            grip(hit, 1, {0.62f, 1.4f, -0.05f}, v3(0.4f, 0.5f, 0.6f), AUTO, v3(0.3f, 1, 0));
            grip(hit, -1, {-0.6f, 1.36f, 0.0f}, v3(-0.4f, 0.4f, 0.7f), AUTO, v3(-0.3f, 1, 0));
        }
        Pose knees = a.pose();
        {
            Sym s{a, knees};
            s.t("root", 0.0f, -0.5f, 0.0f);
            s.r("pelvis", 12, 10, 0);
            s.r("spine", 18, 0, 0);
            s.r("chest", 16, 0, 6);
            s.r("neck", 0, 0, 0);
            s.r("head", 18, 0, 10);
            s.r("jaw", 20, 0, 0);
            foot(a, knees, 1, {0.18f, 0.19f, -0.4f}, 15, 45, 6);
            foot(a, knees, -1, {-0.16f, 0.19f, -0.32f}, -10, 45, 6);
            grip(knees, 1, {0.44f, 0.55f, 0.24f}, v3(0.3f, 0.1f, 1.f), v3(1, 0, 0), v3(1, 0.3f, 0));
            grip(knees, -1, {-0.42f, 0.55f, 0.22f}, v3(-0.3f, 0.1f, 1.f), v3(-1, 0, 0), v3(-1, 0.3f, 0));
        }
        Pose sink = kit::lerp(hit, knees, 0.45f);
        foot(a, sink, 1, {0.2f, 0.1f, -0.2f}, 14, 20, 6);
        foot(a, sink, -1, {-0.18f, 0.1f, -0.1f}, -8, 20, 6);
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.04f, 0.f, -0.85f);
            s.r("root", 82, 10, 0);
            s.r("pelvis", -2, 0, 6);
            s.r("spine", 2, 0, 4);
            s.r("chest", 0, 0, -4);
            s.r("neck", -14, 34, 0);
            s.r("head", -8, 38, 12);
            s.r("jaw", 18, 0, 0);
            s.rs("thigh", -1, 2, 0, 4);
            s.rs("shin", -1, 16);
            s.rs("foot", -1, 70);
            s.rs("thigh", 1, -8, 0, 14);
            s.rs("shin", 1, 28);
            s.rs("foot", 1, 66, 20, 0);
            kitf::settle(a, down, {{"pelvis", 0.17f}, {"chest", 0.2f}, {"neck", 0.15f}, {"shin_l", 0.09f}, {"shin_r", 0.09f}});
            m3 ch = kitf::axes(a, down, "chest");
            v3 fw = normalize(v3(ch.c1.x, 0, ch.c1.z)), sd = normalize(v3(ch.c0.x, 0, ch.c0.z));
            // arms slack at his sides, the axes lying flat on the ground along him
            v3 tr = jointPos(a, down, "arm_r") + sd * 0.26f - fw * 0.3f;
            grip(down, 1, v3(tr.x, 0.08f, tr.z), fw + sd * 0.25f, sd, v3(0, 1, 0));
            v3 tl = jointPos(a, down, "arm_l") - sd * 0.24f - fw * 0.36f;
            grip(down, -1, v3(tl.x, 0.08f, tl.z), fw - sd * 0.2f, -sd, v3(0, 1, 0));
        }
        Pose tip = kit::lerp(knees, down, 0.45f);
        kitf::settle(a, tip, {{"foot_r", 0.1f}, {"foot_l", 0.1f}, {"shin_r", 0.09f}, {"shin_l", 0.09f}, {"hand_r", 0.1f}, {"hand_l", 0.1f}});
        Pose settleP = down;
        Sym{a, settleP}.r("neck", -10, 38, 4).r("head", -6, 44, 16);
        c.keys = {{0.f, p0},     {1.f / 11, hit, 0.3f},   {2.5f / 11, sink, 0.f, 1.3f}, {4.f / 11, knees, 0.3f, 1.5f},
                  {5.5f / 11, tip, 0.f, 1.4f}, {7.f / 11, down, 0.7f}, {8.5f / 11, settleP, 0.5f}, {1.f, down, 1.f}};
    }
}
FORGE_ASSET("hero7", build);
