// hero0 - Veyra, the Gale Marksman. Lean hooded ranger: a pointed moss-green hood (the silhouette) and a
// wind-swept cloak falling to the knees, a tan leather bodice and bracers, knee boots, a quiver on the
// back and a long recurve bow taller than her torso. The string follows her drawing hand and the arrow
// moves between quiver, hand and string (kit_fighters.h BowRig).
// Palette: moss green, tan leather, brass, pale skin, auburn braid. Team accent: the waist sash and its
// tails, and the arrow fletching.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int skin, lips, eye, hair, cloak, cloakIn, tunic, legs, leather, dark, brass, steel, wood, horn, string, team;
};

// ------------------------------------------------------------------ head (head space, face toward +Z)
D face(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float skull = ellipsoid(p - v3(0, 0.085f, -0.005f), {0.074f, 0.092f, 0.086f});
    float jaw = ellipsoid(p - v3(0, 0.035f, 0.035f), {0.056f, 0.05f, 0.058f});
    float chin = ellipsoid(p - v3(0, 0.012f, 0.066f), {0.022f, 0.02f, 0.02f});
    float cheek = ellipsoid(q - v3(0.036f, 0.062f, 0.058f), {0.026f, 0.02f, 0.022f});
    float d = smin(smin(skull, jaw, 0.03f), chin, 0.02f);
    d = smin(d, cheek, 0.015f);
    // nose
    d = smin(d, rcone(p, {0, 0.098f, 0.078f}, {0, 0.07f, 0.094f}, 0.009f, 0.011f), 0.012f);
    // eye sockets
    d = smax(d, -ellipsoid(q - v3(0.03f, 0.092f, 0.085f), {0.017f, 0.009f, 0.012f}), 0.008f);
    D r{d, m.skin};
    // eyes: dark almond slits with a bright catch-light
    r = Paint(r, ellipsoid(q - v3(0.03f, 0.091f, 0.075f), {0.015f, 0.0065f, 0.02f}), m.eye);
    // brows
    r = Paint(r, std::max(std::fabs(p.y - 0.106f - 0.15f * (q.x - 0.03f)) - 0.004f, std::fabs(q.x - 0.03f) - 0.017f), m.hair);
    // lips
    r = Paint(r, ellipsoid(p - v3(0, 0.044f, 0.083f), {0.016f, 0.0055f, 0.02f}), m.lips);
    return r;
}
D hair(v3 p, const Mats& m) {
    // fringe swept to the right across the forehead, locks falling past the cheeks
    float fr = rcone(p, {0.045f, 0.15f, 0.06f}, {-0.05f, 0.118f, 0.075f}, 0.022f, 0.016f);
    fr = smin(fr, ellipsoid(p - v3(0, 0.145f, 0.03f), {0.078f, 0.045f, 0.07f}), 0.02f);
    v3 q = mirrorX(p);
    float lock = rcone(q, {0.06f, 0.11f, 0.05f}, {0.062f, 0.02f, 0.05f}, 0.016f, 0.01f);
    float d = std::min(fr, lock);
    d += 0.0025f * std::sin(p.x * 220.f + p.y * 40.f);  // strands
    return {d, m.hair};
}
// Hood: a shell over the head with a deep face opening, a pointed tip pulled back and down, and a skirt
// that falls onto the cowl.
float hoodOuter(v3 p) {
    float sh = ellipsoid(p - v3(0, 0.1f, -0.012f), {0.104f, 0.122f, 0.116f});
    float tip = rcone3(p, {0, 0.13f, -0.06f}, {0, 0.19f, -0.17f}, {0, 0.17f, -0.27f}, 0.078f, 0.038f, 0.006f, 0.02f);
    float skirt = ellipsoid(p - v3(0, -0.01f, -0.035f), {0.1f, 0.085f, 0.1f});
    float d = smin(sh, tip, 0.06f);
    d = smin(d, skirt, 0.04f);
    return d;
}
D hood(v3 p, const Mats& m) {
    float o = hoodOuter(p);
    // folds radiating from the crown
    float ang = std::atan2(p.x, -p.z);
    o += 0.004f * std::sin(ang * 7.f) * smoothstep(0.12f, 0.0f, p.y);
    float shell = std::max(o, -(o + 0.013f));
    // face opening: an oval tunnel toward +Z
    float open = ellipsoid(p - v3(0, 0.07f, 0.11f), {0.068f, 0.098f, 0.13f});
    float d = std::max(shell, -open);
    D r{d, m.cloak};
    // the inside of the hood reads as deep shadow
    if (o + 0.006f > 0 && open < 0.012f) r.m = m.cloakIn;
    // a rolled hem around the opening
    float rim = std::max(std::fabs(open - 0.004f) - 0.006f, o - 0.004f);
    r = U(r, std::max(rim, -(o + 0.014f)), m.cloak);
    return r;
}

// ------------------------------------------------------------------ torso
D hips(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.035f, -0.006f), {0.132f, 0.105f, 0.098f});
    d = smin(d, ellipsoid(p - v3(0, -0.045f, -0.04f), {0.12f, 0.08f, 0.075f}), 0.03f);  // seat
    return {d, m.legs};
}
D waist(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.02f, 0.0f), {0.106f, 0.11f, 0.082f});
    D r{d, m.tunic};
    // laced leather bodice from the hips to under the bust
    float bod = ellipsoid(p - v3(0, 0.03f, 0.002f), {0.113f, 0.14f, 0.09f});
    bod = std::max(bod, std::fabs(p.y - 0.035f) - 0.095f);
    D b{bod, m.leather};
    // front lacing: a dark slot with cross ties and brass eyelets
    float slot = std::max(std::fabs(p.x) - 0.006f, -p.z + 0.05f);
    b = Carve(b, std::max(slot, -(bod + 0.004f)), m.dark);
    float laces = std::max(std::fabs(std::fabs(p.x) - 0.5f * std::fabs(std::fmod(p.y + 1.f, 0.03f) - 0.015f) * 2.f) - 0.003f,
                           std::max(std::fabs(p.x) - 0.014f, -p.z + 0.06f));
    b = U(b, std::max(laces, bod - 0.002f), m.dark);
    for (int i = 0; i < 6; i++) {
        float y = -0.04f + 0.03f * i;
        b = U(b, length(mirrorX(p) - v3(0.016f, y, 0.084f)) - 0.0055f, m.brass);
    }
    // stitched seams down the sides
    b = Paint(b, std::max(std::fabs(std::fabs(p.x) - 0.075f) - 0.0025f, -p.z), m.dark);
    return U(r, b);
}
D chest(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float ribs = ellipsoid(p - v3(0, 0.04f, -0.008f), {0.13f, 0.13f, 0.094f});
    float bust = ellipsoid(q - v3(0.05f, 0.03f, 0.052f), {0.05f, 0.047f, 0.045f});
    float trap = capsule(q, {0.035f, 0.165f, -0.012f}, {0.15f, 0.158f, -0.004f}, 0.043f);
    float d = smin(ribs, bust, 0.03f);
    d = smin(d, trap, 0.04f);
    D r{d, m.tunic};
    // leather bodice top edge
    float bod = std::max(d - 0.006f, p.y - (0.01f + 0.04f * smoothstep(0.02f, 0.09f, q.x) - 0.03f * smoothstep(0.03f, 0.0f, q.x)));
    r = U(r, bod, m.leather);
    // quiver strap: right shoulder over the chest to the left hip
    float sx = (p.x * 0.85f - p.y * 0.55f + 0.03f);
    float strap = std::max(std::fabs(sx) - 0.016f, ellipsoid(p - v3(0, 0.04f, -0.008f), {0.142f, 0.15f, 0.108f}));
    strap = std::max(strap, -ellipsoid(p - v3(0, 0.04f, -0.008f), {0.11f, 0.12f, 0.08f}));
    r = U(r, strap, m.dark);
    r = U(r, rbox(p - v3(-0.035f, 0.075f, 0.1f), {0.014f, 0.014f, 0.006f}, 0.004f), m.brass);  // strap buckle
    return r;
}
// Mantle: a short shoulder cape that the hood's skirt falls onto (chest space)
D mantle(v3 p, const Mats& m) {
    float o = ellipsoid(p - v3(0, 0.07f, -0.022f), {0.205f, 0.2f, 0.132f});
    // hem: a short capelet over the collarbones, falling low down the back (the cloak hangs from under it)
    float ang = std::atan2(p.x, p.z);
    float hem = 0.125f - 0.2f * smoothstep(0.9f, 2.5f, std::fabs(ang)) + 0.008f * std::sin(ang * 9.f);
    o = smax(o, hem - p.y, 0.01f);
    float fold = 0.003f * std::sin(ang * 11.f) * smoothstep(0.12f, 0.04f, p.y);
    return {o + fold, m.cloak};
}
D cowl(v3 p, const Mats& m) {
    // a thick roll of hood cloth gathered round the neck
    float d = torus(p - v3(0, 0.0f, 0.004f), 0.062f, 0.03f);
    d = smin(d, ellipsoid(p - v3(0, 0.02f, -0.02f), {0.085f, 0.05f, 0.075f}), 0.03f);
    d += 0.003f * std::sin(std::atan2(p.x, p.z) * 8.f);
    return {d, m.cloak};
}
D neck(v3 p, const Mats& m) { return {capsule(p, {0, -0.03f, 0}, {0, 0.07f, 0.01f}, 0.034f), m.skin}; }
D belt(v3 p, const Mats& m) {
    float band = std::max(ellipsoid(p - v3(0, 0.03f, 0.0f), {0.145f, 0.2f, 0.112f}), std::fabs(p.y - 0.03f) - 0.02f);
    D d{band - 0.002f, m.dark};
    d = U(d, rbox(p - v3(0.0f, 0.03f, 0.112f), {0.026f, 0.022f, 0.008f}, 0.004f), m.brass);
    d = Carve(d, rbox(p - v3(0.0f, 0.03f, 0.12f), {0.014f, 0.011f, 0.006f}, 0.002f), m.dark);
    // pouch on the right hip, knife on the left
    d = U(d, rbox(p - v3(0.125f, -0.01f, 0.04f), {0.026f, 0.036f, 0.032f}, 0.012f), m.leather);
    d = U(d, rbox(p - v3(0.15f, 0.012f, 0.04f), {0.008f, 0.01f, 0.03f}, 0.004f), m.brass);
    return d;
}
// Team sash knotted at the left hip over the belt
D sash(v3 p, const Mats& m) {
    float tilt = p.y - 0.06f - 0.09f * p.x;
    float band = std::max(ellipsoid(p - v3(0, 0.05f, 0.0f), {0.152f, 0.25f, 0.12f}), std::fabs(tilt) - 0.022f);
    band += 0.002f * std::sin(std::atan2(p.x, p.z) * 14.f);
    float knot = ellipsoid(p - v3(-0.128f, 0.068f, 0.05f), {0.03f, 0.03f, 0.028f});
    return {std::min(band, knot), m.team};
}
D sashTails(v3 p, const Mats& m) {
    Cloth c;
    c.w0 = 0.026f;
    c.w1 = 0.034f;
    c.len = 0.42f;
    c.th = 0.0055f;
    c.fold = 0.006f;
    c.nf = 1.5f;
    c.wrap = 0;
    c.cut = 0.035f;
    ClothD a = cloth(p - v3(-0.02f, 0, 0), c);
    c.len = 0.34f;
    c.seed = 2.f;
    ClothD b = cloth(rot(p - v3(0.025f, 0, -0.008f), v3(0, 0, -8)), c);
    return {std::min(a.slab, b.slab), m.team};
}
// Cloak panel (cloak bone space: the hinge across the upper back, hanging along -Y, outer face -Z)
D cloakPanel(v3 p, int which, const Mats& m) {
    Cloth c;
    c.w0 = which == 0 ? 0.12f : 0.1f;
    c.w1 = which == 0 ? 0.2f : 0.17f;
    c.len = which == 0 ? 0.76f : 0.7f;
    c.th = 0.0065f;
    c.fold = 0.026f;
    c.nf = 3.f;
    c.wrap = 0.6f;
    c.tear = 0.03f;
    c.seed = 1.3f * which + 0.4f;
    c.cut = which == 0 ? -0.04f : 0.03f;
    v3 q{p.x, p.y, -p.z};  // outer face toward -Z (away from the back)
    ClothD cd = cloth(q, c);
    D r{cd.slab, m.cloak};
    // the inner face is darker
    float zc = -c.wrap * p.x * p.x;
    if (q.z - zc < -0.002f) r.m = m.cloakIn;
    // a darker worn band along the hem
    if (cd.d2 > -0.025f && cd.u > 0.85f) r.m = m.cloakIn;
    return r;
}

const float QL = 0.46f;  // quiver length (kitf::quiverShape)

// ------------------------------------------------------------------ limbs (right side; the left mirrors x)
D upperArm(v3 p, const Mats& m) {
    float d = armUpper(p, 0.27f, 0.05f, 0.8f);
    D r{d, m.tunic};
    // sleeve cuff above the elbow, gathered
    float cuff = std::max(std::fabs(p.y + 0.2f) - 0.012f, d - 0.004f);
    r = U(r, cuff, m.tunic);
    r = Paint(r, std::fabs(p.y + 0.12f + 0.01f * std::sin(std::atan2(p.x, p.z) * 4.f)) - 0.0035f, m.cloakIn);  // seam
    return r;
}
D forearm(v3 p, const Mats& m) {
    float d = armFore(p, 0.25f, 0.046f, 0.8f);
    D r{d, m.skin};
    // leather bracer from the wrist two thirds up, laced on the inside, brass studs on the outside
    float br = std::max(armFore(p, 0.25f, 0.052f, 0.6f) - 0.002f, std::max(-p.y - 0.235f, p.y + 0.075f));
    D b{br, m.leather};
    b = Carve(b, std::max(std::fabs(p.x + 0.035f) - 0.004f, std::max(-p.y - 0.225f, p.y + 0.09f)), m.dark);
    for (int i = 0; i < 3; i++) b = U(b, length(p - v3(0.045f, -0.11f - 0.045f * i, 0.012f)) - 0.006f, m.brass);
    b = Paint(b, std::fabs(p.y + 0.085f) - 0.005f, m.dark);
    return U(r, b);
}
D glove(v3 p, const Mats& m, bool open) {
    float d = open ? handOpen(p, 0.9f) : fist(p, 0.9f);
    float cuff = rcone(p, {0, 0.01f, 0}, {0, -0.035f, 0.004f}, 0.038f, 0.034f);
    D r{d, m.dark};
    r = U(r, cuff, m.dark);
    // bare fingertips (fingerless gloves)
    if (p.y < -0.085f) r.m = m.skin;
    return r;
}
D thighPart(v3 p, const Mats& m) {
    float d = legThigh(p, 0.42f, 0.074f, 1.f);
    return {d, m.legs};
}
// Leather tasset over the outer thigh (thigh space)
D tasset(v3 p, const Mats& m) {
    float r = std::sqrt(p.x * p.x + (p.z + 0.005f) * (p.z + 0.005f));
    float a = std::atan2(p.z, p.x);
    float t = std::max(std::fabs(r - 0.092f) - 0.006f, std::fabs(a) - 0.95f);
    float bottom = -0.2f - 0.02f * std::cos(a * 2.f);
    t = std::max(t, std::max(p.y + 0.0f - 0.02f, bottom - p.y));
    D d{t, m.leather};
    if (p.y < bottom + 0.02f) d.m = m.dark;
    d = U(d, length(v3(p.x, p.y + 0.02f, p.z) - v3(0.099f * std::cos(0.f), 0, 0.f)) - 0.007f, m.brass);
    return d;
}
D shinPart(v3 p, const Mats& m) {
    float d = legShin(p, 0.4f, 0.062f, 0.8f);
    D r{d, m.legs};
    // knee boot: shaft from the ankle to under the knee with a folded cuff
    float boot = std::max(legShin(p, 0.4f, 0.07f, 0.5f) - 0.004f, p.y + 0.11f);
    D b{boot, m.dark};
    float fold = std::max(std::fabs(p.y + 0.12f) - 0.025f, legShin(p, 0.4f, 0.08f, 0.4f) - 0.004f);
    b = U(b, fold, m.leather);
    // straps with brass buckles
    for (int i = 0; i < 2; i++) {
        float y = -0.2f - 0.09f * i;
        float s = std::max(std::fabs(p.y - y) - 0.009f, legShin(p, 0.4f, 0.074f, 0.5f) - 0.001f);
        b = U(b, s, m.leather);
        b = U(b, rbox(mirrorX(p) * v3(1, 1, 1) - v3(0.04f, y, 0.0f) - v3(0, 0, 0.02f), {0.006f, 0.011f, 0.011f}, 0.003f), m.brass);
    }
    return U(r, b);
}
D bootFoot(v3 p, const Mats& m) {
    float heel = ellipsoid(p - v3(0, -0.035f, -0.01f), {0.043f, 0.05f, 0.058f});
    float toe = ellipsoid(p - v3(0, -0.05f, 0.09f), {0.038f, 0.032f, 0.08f});
    float d = smin(heel, toe, 0.04f);
    d = smax(d, -(p.y + 0.07f), 0.006f);
    D r{d, m.dark};
    if (p.y < -0.058f) r.m = m.leather;  // sole
    return r;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 58;
    a.anchor = {96, 124};
    a.worldHeight = 80;
    a.lineDepth = 0.06f;
    a.modelHeight = 1.76f;
    a.triBudget = 8600;
    a.texSize = 1024;
    a.voxel = 0.003f;  // part grids as fine as the mesh, so the extra triangles carry real shape
    a.meshVoxel = 0.003f;
    a.meshErr = 0.04f;
    a.aoRadius = 0.12f;

    Mats m;
    m.skin = a.mat(skin(rgb(0xe0b59c), rgb(0xc08c76)));
    m.lips = a.mat(skin(rgb(0xa85a52)));
    Material ey = flat(rgb(0x1d1612));
    m.eye = a.mat(ey);
    Material hr = cloth(rgb(0x8c3a1c), rgb(0x5e2410));
    hr.spec = 0.25f;
    hr.gloss = 22;
    hr.grain = 0.12f;
    hr.grainScale = 140;
    m.hair = a.mat(hr);
    Material ck = cloth(rgb(0x527a38), rgb(0x34532a));
    ck.vary = 0.45f;
    ck.top = rgb(0x5b6e3a);
    ck.topAmt = 0.18f;
    m.cloak = a.mat(ck);
    m.cloakIn = a.mat(cloth(rgb(0x2a3a1e), rgb(0x1c2914)));
    m.tunic = a.mat(cloth(rgb(0x45603a), rgb(0x2f4528)));
    m.legs = a.mat(cloth(rgb(0x5e4e38), rgb(0x433727)));
    m.leather = a.mat(leather(rgb(0xa8774a)));
    m.dark = a.mat(leather(rgb(0x553a26)));
    m.brass = a.mat(metal(rgb(0xb88b3e), 30, 0.85f, 0.5f));
    m.steel = a.mat(metal(rgb(0xb2bac4), 50, 0.9f, 0.6f));
    Material wd = leather(rgb(0x7a4628));
    wd.vary = 0.5f;
    wd.varyScale = 24;
    wd.grain = 0.1f;
    wd.edge = 0.4f;
    m.wood = a.mat(wd);
    m.horn = a.mat(skin(rgb(0xc4b28a), rgb(0x8c7a58)));
    Material st = cloth(rgb(0xcfc29c));
    st.vary = 0.1f;
    m.string = a.mat(st);
    Material tm = cloth(rgb(0xdedede), rgb(0x9a9a9a));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.93f;
    b.spine = 0.12f;
    b.chest = 0.19f;
    b.neck = 0.22f;
    b.head = 0.07f;
    b.clavX = 0.065f;
    b.clavY = 0.165f;
    b.shoulder = 0.12f;
    b.upper = 0.27f;
    b.fore = 0.25f;
    b.hipX = 0.09f;
    b.hipY = -0.05f;
    b.thigh = 0.42f;
    b.shin = 0.4f;
    b.armOut = 9;
    humanoid(a, b);
    a.bone("quiver", "chest", {-0.06f, -0.04f, -0.13f}, {-7, 0, -30});
    int ck_c = a.bone("cloak_c", "chest", {0, -0.05f, -0.12f});
    int ck_l = a.bone("cloak_l", "chest", {-0.12f, -0.03f, -0.085f}, {0, 42, 0});
    int ck_r = a.bone("cloak_r", "chest", {0.12f, -0.03f, -0.085f}, {0, -42, 0});
    int sash_t = a.bone("sash_t", "pelvis", {-0.135f, 0.05f, 0.05f}, {0, -70, 0});
    for (int i : {ck_c, ck_l, ck_r, sash_t}) {
        Bone& bn = a.bones[i];
        bn.dyn = true;
        bn.tip = {0, -0.6f, 0};
        bn.stiff = 55;
        bn.damp = 6;
        bn.grav = 4;
        bn.drag = 2.2f;
        bn.maxAngle = 65;
    }
    a.bones[sash_t].tip = {0, -0.35f, 0};
    a.bones[sash_t].stiff = 40;

    BowRig R;
    R.bow.half = 0.68f;
    R.arrow.len = 0.7f;
    addBowRig(a, R, "hand_l", "hand_r", "quiver", {0, -0.077f, 0});
    R.drawPt = {-0.01f, -0.09f, 0.f};
    R.inHand = Xf{rotX(-90) * rotZ(10), v3(-0.01f, -0.085f, 0.f)};
    R.stored = Xf{rotX(180), v3(0.0f, QL + 0.2f, 0.0f)};  // nock among the quiver's fletching, head inside

    // ---- parts. group 0 = body, 1 = clothing and gear (hard), 3 = bow rig
    const float K = 0.035f;
    a.part("hips", "pelvis", {-0.16f, -0.16f, -0.14f}, {0.16f, 0.08f, 0.12f}, [=](v3 p) { return hips(p, m); }, 0, K);
    a.part("waist", "spine", {-0.14f, -0.12f, -0.11f}, {0.14f, 0.18f, 0.12f}, [=](v3 p) { return waist(p, m); }, 0, K);
    a.part("chest", "chest", {-0.2f, -0.12f, -0.13f}, {0.2f, 0.22f, 0.13f}, [=](v3 p) { return chest(p, m); }, 0, K);
    a.part("neck", "neck", {-0.05f, -0.07f, -0.05f}, {0.05f, 0.11f, 0.06f}, [=](v3 p) { return neck(p, m); }, 0, 0.02f);
    a.part("mantle", "chest", {-0.24f, -0.14f, -0.18f}, {0.24f, 0.28f, 0.15f}, [=](v3 p) { return mantle(p, m); }, 1);
    a.part("cowl", "neck", {-0.11f, -0.06f, -0.11f}, {0.11f, 0.08f, 0.1f}, [=](v3 p) { return cowl(p, m); }, 1);
    a.part("face", "head", {-0.09f, -0.03f, -0.1f}, {0.09f, 0.19f, 0.11f}, [=](v3 p) { return face(p, m); }, 0, 0.01f).voxel = 0.003f;
    a.part("hair", "head", {-0.1f, -0.01f, -0.04f}, {0.1f, 0.21f, 0.12f}, [=](v3 p) { return hair(p, m); }, 1).voxel = 0.003f;
    a.part("hood", "head", {-0.13f, -0.11f, -0.3f}, {0.13f, 0.25f, 0.14f}, [=](v3 p) { return hood(p, m); }, 2).voxel = 0.003f;
    a.part("belt", "pelvis", {-0.17f, -0.06f, -0.13f}, {0.17f, 0.07f, 0.13f}, [=](v3 p) { return belt(p, m); }, 1);
    a.part("sash", "pelvis", {-0.17f, 0.0f, -0.14f}, {0.17f, 0.12f, 0.14f}, [=](v3 p) { return sash(p, m); }, 2).team = true;
    a.part("sash_tails", "sash_t", {-0.07f, -0.44f, -0.03f}, {0.07f, 0.02f, 0.03f}, [=](v3 p) { return sashTails(p, m); }, 2)
        .team = true;
    a.part("quiver", "quiver", {-0.07f, -0.05f, -0.07f}, {0.07f, QL + 0.02f, 0.07f}, [=](v3 p) { return quiverShape(p, QL, 0.042f, m.leather, m.dark, m.brass); }, 1);
    a.part("quiver_shafts", "quiver", {-0.06f, QL - 0.22f, -0.06f}, {0.06f, QL + 0.23f, 0.06f},
           [=](v3 p) { return D{quiverArrows(p, QL, R.arrow, false), m.wood}; }, 2)
        .voxel = 0.0025f;
    a.part("quiver_fletch", "quiver", {-0.08f, QL - 0.02f, -0.08f}, {0.08f, QL + 0.2f, 0.08f},
           [=](v3 p) { return D{quiverArrows(p, QL, R.arrow, true), m.team}; }, 2)
        .team = true;
    a.parts.back().voxel = 0.0025f;
    for (int w = 0; w < 3; w++) {
        const char* bn = w == 0 ? "cloak_c" : (w == 1 ? "cloak_l" : "cloak_r");
        a.part(std::string("cloak") + (w == 0 ? "_c" : (w == 1 ? "_l" : "_r")), bn, {-0.22f, -0.8f, -0.07f}, {0.22f, 0.02f, 0.07f},
               [=](v3 p) { return cloakPanel(p, w, m); }, 1);
    }
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("upperarm" + x, "arm" + x, {-0.08f, -0.31f, -0.08f}, {0.09f, 0.08f, 0.08f}, [=](v3 p) { return upperArm(mir(p), m); },
               0, 0.03f);
        a.part("forearm" + x, "fore" + x, {-0.08f, -0.28f, -0.07f}, {0.08f, 0.04f, 0.08f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        bool open = s > 0;
        a.part("hand" + x, "hand" + x, {-0.08f, -0.2f, -0.08f}, {0.08f, 0.06f, 0.09f}, [=](v3 p) { return glove(mir(p), m, open); }, 1)
            .voxel = 0.003f;
        a.part("thigh" + x, "thigh" + x, {-0.11f, -0.48f, -0.1f}, {0.11f, 0.08f, 0.11f}, [=](v3 p) { return thighPart(mir(p), m); }, 0,
               K);
        a.part("tasset" + x, "thigh" + x, {-0.11f, -0.24f, -0.11f}, {0.11f, 0.04f, 0.11f}, [=](v3 p) { return tasset(mir(p), m); }, 1);
        a.part("shin" + x, "shin" + x, {-0.09f, -0.45f, -0.09f}, {0.09f, 0.06f, 0.09f}, [=](v3 p) { return shinPart(mir(p), m); }, 0,
               0.025f);
        a.part("boot" + x, "foot" + x, {-0.06f, -0.08f, -0.08f}, {0.06f, 0.03f, 0.19f}, [=](v3 p) { return bootFoot(mir(p), m); }, 1);
    }
    addBowParts(a, R, m.wood, m.dark, m.brass, m.horn, m.string, m.wood, m.steel, m.team);

    // ---- rig: the bow string and arrow follow the hands
    a.rig = [&a, R](Pose& P) { solveBow(a, R, P); };

    // ================================================================== animation
    auto ctl = [&](Pose& p, float draw, float state, float vib = 0) { bowCtl(R, p, draw, state, vib); };
    auto handToNock = [&](Pose& p) { kitf::handToNock(a, R, p); };
    auto bowHand = [&](Pose& p, v3 at, v3 aim, float cant, v3 hint = v3(0, 1, 0), int bend = -1) {
        kitf::bowHand(a, p, at, aim, cant, hint, bend);
    };

    // Ready stance: weight on the back foot, bow held low across the body, arrow on the string.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.035f - crouch, 0);
        s.r("pelvis", 0, 22, 0);
        s.r("spine", 2 + breath * 0.5f, -4, 0);
        s.r("chest", 2 - breath * 1.5f, -6, 0);
        s.r("neck", -2, -8, 0);
        s.r("head", 4 + breath, -10, -3);
        s.rs("clav", 1, 0, 0, breath * 1.5f);
        s.rs("clav", -1, 0, 0, breath * 1.5f);
        foot(a, p, -1, {-0.13f, 0.07f, 0.13f}, 12, 0, 6);
        foot(a, p, 1, {0.16f, 0.07f, -0.12f}, 48, 0, 8);
        bowHand(p, {-0.17f, 0.86f - breath * 0.006f, 0.24f}, normalize(v3(0.35f, -0.5f, 1.f)), -28);
        handToNock(p);
        ctl(p, 0, 2);
        return p;
    };
    // Full draw toward aim (model space), body side-on. drawAmt 0..1 places the string hand between the bow
    // and the anchor at the jaw; lean tips the upper body back (anticipation) or forward.
    auto aimPose = [&](v3 aim, float drawAmt, float crouch, float lean, float bowUp = 0) {
        Pose p = a.pose();
        Sym s{a, p};
        aim = normalize(aim);
        float pitch = std::asin(clampf(aim.y, -1, 1)) / DEG;
        s.t("root", 0, -0.05f - crouch, 0);
        s.r("pelvis", 0, 58, 0);
        s.r("spine", -lean * 0.5f, 14, -pitch * 0.15f);
        s.r("chest", -lean * 0.5f, 18, -pitch * 0.35f);
        s.r("neck", -pitch * 0.2f, -42, 4);
        s.r("head", -pitch * 0.25f, -46, 10);
        foot(a, p, -1, {-0.07f, 0.07f, 0.19f}, 40, 0, 8);
        foot(a, p, 1, {0.14f, 0.07f, -0.14f}, 75, 0, 8);
        v3 sh = jointPos(a, p, "arm_l");
        v3 B = sh + aim * 0.47f + v3(0, -0.035f + bowUp, 0);
        bowHand(p, B, aim, -8, v3(0, 1, 0), -1);
        drawTo(a, R, p, aim, drawAmt, 0.66f, v3(0, 1, 0) + aim * 0.3f);  // elbow high and back
        return p;
    };

    // idle: slow breath, the cloak lifting in the wind
    {
        Clip& c = a.clip("idle", 16, 8, true);
        c.travel = {-0.9f, 0, 0.5f};  // a steady breeze from the left-front
        Pose p0 = stance(0, 0), p1 = stance(0.01f, 1.f);
        c.keys = {{0.f, p0}, {0.5f, p1}};
        c.fx = [ck_c, ck_l, ck_r](float t, Pose& p) {
            float g = std::sin(2 * PI * t) * 0.6f + std::sin(4 * PI * t + 1.f) * 0.4f;
            p.rot[ck_c] += v3(-10 - 8 * g, 6 * g, -8 - 5 * g);
            p.rot[ck_l] += v3(-6 - 6 * g, 0, -4 * g);
            p.rot[ck_r] += v3(-14 - 9 * g, 0, -12 - 6 * g);
        };
    }
    // run: light and fast, bow low in the left hand, the right arm pumping, cloak streaming
    {
        Clip& c = a.clip("run", 12, 18, true);
        c.travel = {0, 0, 5.f};
        Gait g;
        g.hipX = 0.085f;
        g.ankle = 0.07f;
        g.stride = 0.32f;
        g.lift = 0.27f;
        g.yawOut = 4;
        g.kneeOut = 4;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            // lowest just after each contact, highest in the flight phase
            float bob = -0.04f + 0.045f * std::pow(0.5f + 0.5f * std::cos(4 * PI * (t - 0.28f)), 1.5f);
            s.t("root", 0, bob, 0);
            s.r("pelvis", 0, -9 * sw, 3 * std::sin(2 * PI * t));
            s.r("spine", 10, 4 * sw, 0);
            s.r("chest", 8, 12 * sw, 0);
            s.r("neck", -6, -6 * sw, 0);
            s.r("head", -6, -4 * sw, 0);
            runLegs(a, p, t, g);
            s.rs("arm", 1, 25 + 40 * sw, 0, 10);
            s.rs("fore", 1, -70 + 20 * sw);
            s.rs("hand", 1, 10, 0, -10);
            // bow arm: forearm forward, the bow held diagonally low, pumping a little
            v3 sh = jointPos(a, p, "arm_l");
            bowHand(p, sh + v3(-0.04f, -0.42f + 0.03f * sw, 0.16f - 0.06f * sw), normalize(v3(0.25f, -0.65f, 1.f)), -55 + 6 * sw,
                    v3(1, 0, 0), -1);
            ctl(p, 0, 0);
            c.keys.push_back({t, p});
        }
    }
    // attack: draw and loose. 0.7 s: anticipation into a full draw by 0.25 s, release at 0.3 s (frame 6),
    // the hand snaps back, then reaches over the shoulder for the next arrow and nocks it.
    {
        Clip& c = a.clip("attack", 15, 20, false, 6);
        v3 aim{0, 0.02f, 1};
        Pose p0 = stance(0, 0);
        Pose raise = aimPose(aim, 0.35f, 0.01f, -4);
        Pose full = aimPose(aim, 1.f, 0.03f, 6);  // leaning back into the draw
        Pose loose = aimPose(aim, 0.f, 0.04f, -4);
        {
            // the drawing hand flies back past the jaw, fingers open; the bow arm kicks forward
            v3 sh = jointPos(a, loose, "arm_l");
            bowHand(loose, sh + aim * 0.5f + v3(0, -0.06f, 0), normalize(aim + v3(0, -0.12f, 0)), -14, v3(0, 1, 0), -1);
            v3 back = jointPos(a, full, "hand_r") - aim * 0.16f + v3(0.04f, 0.03f, 0);
            ik(a, loose, "arm_r", "fore_r", "hand_r", back, -1, normalize(v3(0, 1, 0) + aim * 0.3f));
            orient(a, loose, "hand_r", basisY(-aim + v3(0.3f, 0.3f, 0), v3(0, -1, 0)));
            ctl(loose, 0, 0, -0.03f);
        }
        Pose reach = loose;  // over the right shoulder to the quiver
        {
            Sym s{a, reach};
            s.r("chest", -4, 10, 0);
            Xf Q = fk(a, reach, a.boneIndex("quiver"));
            v3 mouth = Q(v3(0, QL + 0.18f, 0));
            ik(a, reach, "arm_r", "fore_r", "hand_r", mouth + v3(0.02f, 0.05f, 0.0f), -1, v3(-1, 0.3f, 0.3f));
            orient(a, reach, "hand_r", basisY(v3(0, -1, 0.2f), v3(1, 0, 0)));
            ctl(reach, 0, 1);
        }
        Pose back = p0;
        ctl(back, 0, 2);
        Pose vib1 = loose, vib2 = loose;
        ctl(vib1, 0, 0, 0.02f);
        ctl(vib2, 0, 0, -0.008f);
        c.keys = {{0.f, p0},
                  {2.f / 14, raise, 0.2f},
                  {4.5f / 14, full, 0.6f},
                  {5.5f / 14, full, 1.f, 3.f},  // hold, then snap
                  {6.f / 14, loose, 0.f, 0.6f},
                  {7.f / 14, vib1, 0.4f},
                  {8.f / 14, vib2, 0.6f},
                  {10.f / 14, reach, 0.5f},
                  {1.f, back, 1.f}};
        // the arrow leaves the string at the release; the next one is drawn from the quiver at the reach
        c.fx = [ctlB = R.ctl](float t, Pose& p) {
            float y = p.pos[ctlB].y;
            if (t < 6.f / 14) y = 2;
            else if (t < 9.5f / 14) y = 0;
            else if (t < 12.5f / 14) y = 1;
            else y = 2;
            p.pos[ctlB].y = y;
        };
    }
    // cast: Sky Barrage. Crouch, sweep the bow up to the sky, full draw leaning back, loose the volley at
    // frame 8, recoil, and come back to the ready stance.
    {
        Clip& c = a.clip("cast", 15, 18, false, 8);
        v3 sky = normalize(v3(0.f, 1.25f, 1.f));
        Pose p0 = stance(0, 0);
        Pose dip = stance(0.06f, 0);
        {
            Sym s{a, dip};
            s.r("spine", 10, 0, 0);
            s.r("chest", 8, -4, 0);
            s.r("head", 10, -10, 0);
        }
        Pose raise = aimPose(sky, 0.4f, 0.02f, -6);
        Pose full = aimPose(sky, 1.f, 0.0f, 14);
        full.glow = 1.6f;
        Pose loose = aimPose(sky, 0.f, 0.04f, 8);
        {
            v3 sh = jointPos(a, loose, "arm_l");
            bowHand(loose, sh + sky * 0.5f, normalize(sky + v3(0, 0.1f, 0.15f)), -10, v3(0, 1, 0), -1);
            v3 back = jointPos(a, full, "hand_r") - sky * 0.16f + v3(0.05f, 0.0f, 0);
            ik(a, loose, "arm_r", "fore_r", "hand_r", back, -1, v3(0, 1, 0));
            ctl(loose, 0, 0, -0.04f);
        }
        Pose hold = loose;
        ctl(hold, 0, 0, 0.015f);
        Pose back = p0;
        c.keys = {{0.f, p0},        {2.f / 14, dip, 0.5f},  {5.f / 14, raise, 0.2f}, {7.f / 14, full, 0.7f},
                  {7.6f / 14, full, 1.f, 3.f}, {8.f / 14, loose, 0.f}, {10.f / 14, hold, 0.6f}, {1.f, back, 1.f}};
        c.fx = [ctlB = R.ctl](float t, Pose& p) {
            p.pos[ctlB].y = t < 8.f / 14 ? 2.f : (t < 12.5f / 14 ? 0.f : 2.f);
        };
    }
    // death: an arrow-to-the-chest stagger, she drops to her knees and pitches forward onto her face
    {
        Clip& c = a.clip("death", 12, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.02f, -0.07f);
            s.r("spine", -12, 6, 0);
            s.r("chest", -18, 10, 4);
            s.r("neck", -10, 0, 0);
            s.r("head", -24, 8, 0);
            s.rs("arm", 1, -30, 0, 40);
            s.rs("fore", 1, -30);
            s.rs("hand", 1, 0, 0, 30);
            v3 at = jointPos(a, hit, "arm_l") + v3(-0.28f, -0.22f, 0.12f);
            bowHand(hit, at, normalize(v3(-0.2f, 0.3f, 1.f)), -40);  // the bow arm flies out with the impact
            ctl(hit, 0, 0);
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
            foot(a, knees, 1, {0.13f, 0.15f, -0.32f}, 15, 45, 4);  // kneeling on tucked toes
            foot(a, knees, -1, {-0.11f, 0.15f, -0.26f}, -10, 45, 4);
            s.rs("arm", 1, -6, 0, 12);
            s.rs("fore", 1, -24);
            v3 at = jointPos(a, knees, "arm_l") + v3(-0.1f, -0.45f, 0.18f);
            bowHand(knees, v3(at.x, std::max(at.y, 0.18f), at.z), normalize(v3(-0.2f, -0.55f, 1.f)), -70);  // bow tip trails to the ground
            ctl(knees, 0, 0);
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.04f, 0.f, -0.3f);
            s.r("root", 84, 14, 0);  // face down, the cloak settling flat over her back
            s.r("pelvis", -2, 0, 6);
            s.r("spine", 2, 0, 4);
            s.r("chest", 0, 0, -4);
            s.r("neck", -14, 36, 0);  // head turned, cheek to the ground
            s.r("head", -8, 40, 12);
            s.rs("thigh", -1, 2, 0, 3);
            s.rs("shin", -1, 14);
            s.rs("foot", -1, 75);
            s.rs("thigh", 1, -6, 0, 12);
            s.rs("shin", 1, 26);
            s.rs("foot", 1, 70, 20, 0);
            kitf::settle(a, down, {{"pelvis", 0.13f}, {"chest", 0.15f}, {"neck", 0.12f}, {"shin_l", 0.07f}, {"shin_r", 0.07f}});
            m3 ch = kitf::axes(a, down, "chest");
            v3 fw = normalize(v3(ch.c1.x, 0, ch.c1.z)), sd = normalize(v3(ch.c0.x, 0, ch.c0.z));
            // bow arm flung out ahead with the bow lying flat; the other arm limp along her side, palm up
            v3 tl = jointPos(a, down, "arm_l") + fw * 0.3f - sd * 0.26f;
            bowHand(down, v3(tl.x, 0.06f, tl.z), fw * 0.7f - sd, 88, v3(0, 1, 0), -1);
            v3 tr = jointPos(a, down, "arm_r") - fw * 0.42f + sd * 0.1f;
            ik(a, down, "arm_r", "fore_r", "hand_r", v3(tr.x, 0.05f, tr.z), -1, v3(0, 1, 0));
            orient(a, down, "hand_r", kitf::basisY(fw, v3(0, -1, 0)));
            ctl(down, 0, 0);
        }
        Pose settleP = down;
        Sym{a, settleP}.r("neck", 10, 0, 18).r("head", 16, 0, 22);
        // halfway down to the knees the feet are re-planted, so the joint blend doesn't sink them
        Pose sink = kit::lerp(hit, knees, 0.45f);
        foot(a, sink, 1, {0.12f, 0.08f, -0.16f}, 12, 20, 4);
        foot(a, sink, -1, {-0.1f, 0.08f, -0.1f}, -8, 20, 4);
        Pose tip = kit::lerp(knees, down, 0.45f);  // mid-topple: she pitches forward over her knees
        kitf::settle(a, tip, {{"foot_r", 0.08f}, {"foot_l", 0.08f}, {"shin_r", 0.07f}, {"shin_l", 0.07f}, {"hand_r", 0.08f}});
        {
            m3 ch = kitf::axes(a, tip, "chest");
            v3 fw = normalize(v3(ch.c1.x, 0, ch.c1.z)), sd = normalize(v3(ch.c0.x, 0, ch.c0.z));
            v3 tl = jointPos(a, tip, "arm_l") + fw * 0.3f - sd * 0.22f;
            bowHand(tip, v3(tl.x, std::max(tl.y, 0.3f), tl.z), fw * 0.7f - sd, 70, v3(0, 1, 0), -1);  // the bow swings out ahead
        }
        c.keys = {{0.f, p0}, {1.f / 11, hit, 0.3f}, {2.5f / 11, sink, 0.f, 1.3f}, {4.f / 11, knees, 0.3f, 1.4f}, {5.5f / 11, tip, 0.f, 1.3f}, {7.f / 11, down, 0.7f}, {8.5f / 11, settleP, 0.5f},
                  {1.f, down, 1.f}};
    }
}
FORGE_ASSET("hero0", build);
