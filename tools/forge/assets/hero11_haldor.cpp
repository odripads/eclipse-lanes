// Haldor, the Tempered Glaive: an ash-haired duelist in an umber brigandine with one heavy steel
// pauldron, a scarf trailing behind, and a glaive longer than he is tall whose spine glows with
// ember notches.
#include "kit_roster.h"
using namespace kitr;

namespace {
struct Mats {
    int umber, umberDark, ash, steel, steelDark, skin, leather, hair, ember, dark, team;
};

D hips(v3 p, const Mats& m) {
    p.x /= 1.18f;
    D r{ellipsoid(p - v3(0, -0.025f, 0), {0.16f, 0.12f, 0.125f}), m.umberDark};
    float belt = std::max(ellipsoid(p - v3(0, 0.035f, 0), {0.172f, 0.15f, 0.138f}), std::fabs(p.y - 0.035f) - 0.028f);
    r = U(r, belt, m.leather);
    r = U(r, rbox(p - v3(0, 0.035f, 0.137f), {0.034f, 0.03f, 0.013f}, 0.006f), m.steel);
    // three steel tassets: front and the two sides
    for (int i = -1; i <= 1; i++) {
        float ang = i * 0.9f;
        v3 at{0.165f * std::sin(ang), 0.0f, 0.13f * std::cos(ang)};
        v3 q = rot(p - at, {-8.f, ang / DEG, 0});
        float plate = rbox(q - v3(0, -0.08f, 0.012f), {0.07f, 0.075f, 0.009f}, 0.006f);
        plate = std::max(plate, length(v2(q.x, q.y + 0.03f)) - 0.13f);
        r = U(r, plate, i == 0 ? m.steel : m.steelDark);
    }
    return r;
}

D torso(v3 p, const Mats& m) {
    p.x /= 1.2f;
    float d = ellipsoid(p - v3(0, 0.07f, 0), {0.17f, 0.19f, 0.12f});
    d = smin(d, ellipsoid(p - v3(0, 0.19f, -0.02f), {0.155f, 0.09f, 0.11f}), 0.035f);
    D r{d, m.umber};
    // brigandine rivets in staggered rows
    for (int row = 0; row < 5; row++) {
        for (int col = -3; col <= 3; col++) {
            float x = col * 0.042f + (row & 1) * 0.021f;
            float y = 0.0f + row * 0.05f;
            float ux = x / 0.17f, uy = (y - 0.07f) / 0.19f;
            float ez = 0.12f * std::sqrt(std::max(0.f, 1 - ux * ux - uy * uy));
            if (ez < 0.03f) continue;
            r = U(r, sphere(p - v3(x, y, ez + 0.002f), 0.008f), m.steel);
        }
    }
    // a steel gorget at the collar
    float gorget = std::max(std::fabs(ellipsoid(p - v3(0, 0.235f, -0.01f), {0.1f, 0.06f, 0.09f})) - 0.008f, -(p.y - 0.225f));
    r = U(r, gorget, m.steelDark);
    // a cross-strap over the chest
    v3 q = rot(p - v3(0, 0.07f, 0), {0, 0, -30});
    float strap = std::max(std::fabs(q.x) - 0.022f, std::fabs(ellipsoid(p - v3(0, 0.07f, 0), {0.177f, 0.197f, 0.127f})) - 0.005f);
    r = U(r, strap, m.leather);
    return r;
}

// The heavy pauldron on his left shoulder (pad space, right-handed; mirrored by the caller).
D pauldron(v3 p, const Mats& m) {
    D r = NONE;
    for (int i = 0; i < 3; i++) {
        v3 q = rot(p - v3(0.015f + i * 0.02f, 0.05f - i * 0.045f, 0), {0, 0, -16.f - i * 9.f});
        float plate = ellipsoid(q, {0.14f - i * 0.012f, 0.05f, 0.14f - i * 0.012f});
        plate = std::max(std::fabs(plate) - 0.007f, -q.y - 0.0f);
        r = U(r, plate, i == 0 ? m.steel : m.steelDark);
    }
    r = U(r, sphere(p - v3(0.03f, 0.105f, 0.0f), 0.018f), m.leather);
    return r;
}

D scarf(v3 p, const Mats& m) {
    // a wrap at the neck and two tails hanging down the back
    float wrap = std::fabs(length(v2(p.x / 1.1f, p.z - 0.11f)) - 0.085f) - 0.022f;
    wrap = std::max(wrap, std::fabs(p.y - 0.02f) - 0.04f);
    D r{wrap, m.team};
    for (int s : {-1, 1}) {
        v3 q = rot(p - v3(s * 0.035f, 0.0f, 0.03f), {12.f, 0, s * -6.f});
        float tail = rbox(q - v3(0, -0.24f, 0), {0.045f, 0.24f, 0.008f}, 0.006f);
        tail += 0.006f * std::sin(q.y * 30.f);
        r = U(r, tail, m.team);
    }
    return r;
}

D head(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.075f, 0.01f), {0.09f, 0.115f, 0.096f});
    d = smin(d, ellipsoid(p - v3(0, 0.005f, 0.035f), {0.078f, 0.06f, 0.08f}), 0.024f);
    d = smin(d, ellipsoid(p - v3(0, 0.06f, 0.105f), {0.02f, 0.04f, 0.03f}), 0.012f);
    D r{d, m.skin};
    v3 q = mirrorX(p);
    r = Carve(r, ellipsoid(q - v3(0.036f, 0.078f, 0.094f), {0.016f, 0.006f, 0.012f}), m.dark);
    r = U(r, rbox(q - v3(0.04f, 0.105f, 0.09f), {0.028f, 0.006f, 0.012f}, 0.004f), m.hair);
    // stubble along the jaw
    float jaw = std::max(ellipsoid(p - v3(0, 0.005f, 0.04f), {0.081f, 0.064f, 0.083f}), 0.03f - p.y);
    jaw = std::max(jaw, -(p.z - 0.02f));
    r = U(r, jaw, m.hair);
    // ash-grey hair swept back into a short tail
    float hair = ellipsoid(p - v3(0, 0.12f, -0.02f), {0.098f, 0.08f, 0.1f});
    hair = std::max(hair, p.z - 0.06f - 0.3f * (p.y - 0.12f));
    hair = smin(hair, rcone(p, {0, 0.1f, -0.09f}, {0, -0.02f, -0.16f}, 0.03f, 0.012f), 0.02f);
    r = U(r, hair, m.ash);
    // a plain steel circlet
    float circ = std::max(std::fabs(ellipsoid(p - v3(0, 0.13f, 0.0f), {0.1f, 0.05f, 0.104f})) - 0.006f, std::fabs(p.y - 0.13f) - 0.01f);
    r = U(r, circ, m.steel);
    return r;
}

D upperArm(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0.02f, 0}, {0, -0.28f, 0}, 0.068f, 0.052f), m.ash};
    float band = std::max(std::fabs(p.y + 0.2f) - 0.03f, length(v2(p.x, p.z)) - 0.06f);
    r = U(r, band, m.leather);
    return r;
}

D forearm(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.25f, 0}, 0.052f, 0.042f), m.ash};
    float bracer = rcone(p, {0, -0.06f, 0}, {0, -0.245f, 0}, 0.063f, 0.054f);
    r = U(r, bracer, m.leather);
    for (int i = 0; i < 3; i++) {
        v3 q = p - v3(0, -0.09f - i * 0.055f, 0);
        float plate = std::max(std::fabs(length(v2(q.x, q.z)) - 0.064f) - 0.006f, std::fabs(q.y) - 0.022f);
        plate = std::max(plate, -(q.z + 0.01f));
        r = U(r, plate, m.steel);
    }
    return r;
}

D fist(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.055f, 0.01f), {0.045f, 0.06f, 0.042f});
    d = smin(d, ellipsoid(p - v3(0, -0.095f, 0.02f), {0.042f, 0.032f, 0.04f}), 0.015f);
    return {d, m.leather};
}

D thigh(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0.02f, 0}, {0, -0.41f, 0}, 0.08f, 0.06f), m.umberDark};
    return r;
}

D shin(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.41f, 0}, 0.06f, 0.046f), m.umberDark};
    float greave = rcone(p, {0, -0.04f, 0.006f}, {0, -0.36f, 0}, 0.074f, 0.058f);
    greave = smax(greave, -(p.z + 0.02f), 0.012f);
    r = U(r, greave, m.steel);
    r = U(r, ellipsoid(p - v3(0, -0.01f, 0.05f), {0.052f, 0.05f, 0.035f}), m.steelDark);
    return r;
}

D boot(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.035f, 0.055f), {0.064f, 0.045f, 0.13f});
    d = smin(d, ellipsoid(p - v3(0, -0.02f, -0.025f), {0.06f, 0.065f, 0.065f}), 0.025f);
    d = std::max(d, -p.y - 0.072f);
    return {d, m.leather};
}

// The glaive (glaive space: the grip at the origin, the shaft along +Y, the edge facing +Z).
D glaive(v3 p, const Mats& m) {
    float shaft = capsule(p, {0, -0.68f, 0}, {0, 0.88f, 0}, 0.021f);
    D r{shaft, m.umberDark};
    // leather wraps at the grips
    for (float y0 : {-0.12f, 0.36f}) {
        float w = std::max(length(v2(p.x, p.z)) - 0.025f, std::fabs(p.y - y0) - 0.09f);
        r = U(r, w + 0.002f * std::sin((p.y - 0.4f * std::atan2(p.x, p.z)) * 140.f), m.leather);
    }
    // butt spike and collar
    r = U(r, rcone(p, {0, -0.66f, 0}, {0, -0.8f, 0}, 0.026f, 0.004f), m.steelDark);
    r = U(r, cyl(p - v3(0, 0.88f, 0), 0.032f, 0.035f), m.steel);
    // the blade: a long curved single edge, swelling toward the tip
    const v2 outline[] = {{-0.03f, 0.9f}, {0.055f, 0.93f}, {0.105f, 1.08f}, {0.115f, 1.24f}, {0.07f, 1.42f},
                          {-0.01f, 1.52f}, {-0.03f, 1.38f}, {-0.045f, 1.15f}};
    float b2 = poly2(v2(p.z, p.y), outline, 8);
    float blade = extrude(b2, p.x, 0.01f - 0.006f * sat((p.z + 0.03f) / 0.14f)) - 0.002f;
    r = U(r, blade, m.steel);
    // ember notches along the spine
    for (int i = 0; i < 4; i++) {
        float y = 1.0f + i * 0.09f;
        float notch = rbox(p - v3(0, y, -0.04f), {0.013f, 0.018f, 0.015f}, 0.004f);
        r = Carve(r, notch, m.ember);
    }
    return r;
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 40;
    a.anchor = {96, 126};
    a.worldHeight = 84;
    a.lineDepth = 0.055f;
    a.modelHeight = 2.08f;
    a.triBudget = 8400;
    a.meshVoxel = 0.0032f;
    a.texSize = 1024;
    a.aoRadius = 0.1f;

    Mats m;
    m.umber = a.mat(leather(rgb(0x6b4a30)));
    m.umberDark = a.mat(cloth(rgb(0x4a3526), rgb(0x2e2119)));
    m.steel = a.mat(metal(rgb(0x989ca2), 44, 0.85f, 0.6f));
    m.steelDark = a.mat(metal(rgb(0x6f747a), 34, 0.75f, 0.5f));
    m.skin = a.mat(skin(rgb(0xb98a69), rgb(0x83604a)));
    m.leather = a.mat(leather(rgb(0x3a2a1f)));
    Material hr = cloth(rgb(0xb7b4ae), rgb(0x7c7974));
    hr.spec = 0.14f;
    m.hair = a.mat(cloth(rgb(0x55524e), rgb(0x3a3835)));
    m.ash = a.mat(hr);
    m.ember = a.mat(glow(rgb(0xff8a2a), 1.7f, 0.8f, true));
    m.dark = a.mat(flat(rgb(0x151313)));
    Material tm = cloth(rgb(0xd8d8d8), rgb(0x969696));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.96f;
    b.spine = 0.14f;
    b.chest = 0.21f;
    b.neck = 0.22f;
    b.head = 0.08f;
    b.clavX = 0.1f;
    b.clavY = 0.18f;
    b.shoulder = 0.19f;
    b.upper = 0.29f;
    b.fore = 0.26f;
    b.thigh = 0.43f;
    b.shin = 0.43f;
    b.armOut = 9;
    humanoid(a, b);
    a.bone("pad_l", "clav_l", {-0.19f, 0, 0});
    // at rest the glaive lies forward, so the blade does not set the model height
    a.bone("glaive", "hand_r", {0.0f, -0.085f, 0.03f}, {90, 0, 0});
    int sc = a.bone("scarf", "neck", {0, 0.0f, -0.02f});
    {
        Bone& bn = a.bones[sc];
        bn.dyn = true;
        bn.tip = {0, -0.45f, -0.08f};
        bn.stiff = 60;
        bn.damp = 7;
        bn.grav = 3;
        bn.drag = 2.f;
        bn.maxAngle = 55;
    }

    a.part("hips", "pelvis", {-0.25f, -0.24f, -0.19f}, {0.25f, 0.11f, 0.22f}, [=](v3 p) { return hips(p, m); }, 0, 0.03f);
    a.part("torso", "chest", {-0.27f, -0.15f, -0.18f}, {0.27f, 0.3f, 0.2f}, [=](v3 p) { return torso(p, m); }, 0, 0.035f);
    a.part("pauldron", "pad_l", {-0.2f, -0.1f, -0.17f}, {0.2f, 0.15f, 0.17f}, [=](v3 p) { return pauldron(v3(-p.x, p.y, p.z), m); }, 1);
    a.part("scarf", "scarf", {-0.14f, -0.52f, -0.12f}, {0.14f, 0.08f, 0.22f}, [=](v3 p) { return scarf(p, m); }, 1).team = true;
    a.part("head", "head", {-0.15f, -0.12f, -0.2f}, {0.15f, 0.25f, 0.18f}, [=](v3 p) { return head(p, m); }, 1).voxel = 0.003f;
    for (int s : {-1, 1}) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [=](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("arm" + x, "arm" + x, {-0.1f, -0.33f, -0.1f}, {0.1f, 0.1f, 0.1f}, [=](v3 p) { return upperArm(mir(p), m); }, 0, 0.025f);
        a.part("fore" + x, "fore" + x, {-0.09f, -0.3f, -0.09f}, {0.09f, 0.06f, 0.09f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("hand" + x, "hand" + x, {-0.065f, -0.14f, -0.06f}, {0.065f, 0.03f, 0.08f}, [=](v3 p) { return fist(mir(p), m); }, 0, 0.012f);
        a.part("thigh" + x, "thigh" + x, {-0.12f, -0.47f, -0.12f}, {0.12f, 0.11f, 0.12f}, [=](v3 p) { return thigh(p, m); }, 0, 0.03f);
        a.part("shin" + x, "shin" + x, {-0.11f, -0.46f, -0.1f}, {0.11f, 0.1f, 0.12f}, [=](v3 p) { return shin(p, m); }, 1);
        a.part("boot" + x, "foot" + x, {-0.08f, -0.09f, -0.1f}, {0.08f, 0.06f, 0.2f}, [=](v3 p) { return boot(p, m); }, 1);
    }
    a.part("glaive", "glaive", {-0.04f, -0.84f, -0.07f}, {0.04f, 1.56f, 0.14f}, [=](v3 p) { return glaive(p, m); }, 2).voxel = 0.0032f;

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.04f - crouch, 0);
        s.r("pelvis", 3, -10, 0);
        s.r("spine", 4 + breath, 4, 0);
        s.r("chest", 2 - breath * 1.5f, 6, 0);
        s.r("head", -3 + breath, -10, 0);
        foot(a, p, 1, {0.2f, GY, -0.1f}, 14, 0, 8);
        foot(a, p, -1, {-0.18f, GY, 0.13f}, -10, 0, 8);
        s.rs("arm", 1, -16 - breath, 0, 12);
        s.rs("fore", 1, -52);
        s.rs("hand", 1, 0, 0, 0);
        s.rs("arm", -1, -8 + breath, 0, 12);
        s.rs("fore", -1, -18);
        aimY(a, p, "glaive", {0.1f, 1, 0.16f}, {0, 0, -1});
        p.glow = 1 + breath * 0.25f;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.keys = {{0, stance(0, 0)}, {0.5f, stance(0.012f, 1)}};
    }
    runClip(a, 4.2f, 10, [&](Pose& p, float, float sw) {
        Sym s{a, p};
        s.rs("arm", 1, -30 + 8 * sw, 0, 16).rs("fore", 1, -60);
        s.rs("arm", -1, -10 - 32 * sw, 0, 12).rs("fore", -1, -40);
        aimY(a, p, "glaive", {0.25f, 0.55f, -0.8f}, {1, 0, 0});
    });
    {
        // a wide sweep from right to left at waist height
        Clip& c = a.clip("attack", 13, 16, false, 6);
        Pose p0 = stance(0, 0), wind = stance(0.03f, 0), strike = stance(0.07f, 0), follow = stance(0.05f, 0);
        Sym{a, wind}.r("pelvis", 3, 14, 0).r("chest", -2, 36, 0).r("head", -6, -34, 0).rs("arm", 1, 10, 0, 62).rs("fore", 1, -55).rs("arm", -1, -40, 0, 20).rs("fore", -1, -50);
        aimY(a, wind, "glaive", {0.9f, 0.35f, -0.35f}, {0, 1, 0});
        wind.glow = 1.6f;
        Sym{a, strike}.t("root", 0, -0.08f, 0.1f).r("pelvis", 6, -16, 0).r("spine", 10, -10, 0).r("chest", 8, -30, 0).r("head", -10, 26, 0).rs("arm", 1, -82, 0, 10).rs("fore", 1, -10).rs("arm", -1, -30, 0, 50).rs("fore", -1, -30);
        aimY(a, strike, "glaive", {-0.25f, 0.1f, 1}, {0, 1, 0});
        strike.glow = 2.8f;
        Sym{a, follow}.r("pelvis", 5, -24, 0).r("chest", 6, -40, 0).r("head", -8, 30, 0).rs("arm", 1, -70, 0, -32).rs("fore", 1, -18).rs("arm", -1, -20, 0, 40);
        aimY(a, follow, "glaive", {-0.9f, 0.15f, 0.35f}, {0, 1, 0});
        follow.glow = 1.8f;
        c.keys = {{0, p0}, {3.5f / 12, wind, 0.5f, 1.3f}, {6.f / 12, strike, 0, 0.7f}, {8.5f / 12, follow, 0.6f}, {1, p0, 1}};
    }
    {
        // the glaive raised high as the embers flare
        Clip& c = a.clip("cast", 16, 16, false, 8);
        Pose p0 = stance(0, 0), lift = stance(0.03f, 0), high = stance(-0.02f, 0), hold;
        Sym{a, lift}.r("spine", 6).r("chest", 4, 10, 0).r("head", -8).rs("arm", 1, -70, 0, 30).rs("fore", 1, -70).rs("arm", -1, -30, 0, 30);
        aimY(a, lift, "glaive", {0.3f, 1, 0.1f}, {0, 0, -1});
        lift.glow = 1.8f;
        Sym{a, high}.t("root", 0, 0.01f, -0.02f).r("spine", -8).r("chest", -10).r("head", -22).rs("arm", 1, -165, 0, 12).rs("fore", 1, -12).rs("arm", -1, -40, 0, 55).rs("fore", -1, -20);
        aimY(a, high, "glaive", {0.05f, 1, 0.12f}, {0, 0, -1});
        high.glow = 3.6f;
        hold = high;
        hold.glow = 2.4f;
        c.keys = {{0, p0}, {5.f / 15, lift, 0.5f}, {8.f / 15, high, 0, 0.7f}, {11.f / 15, hold, 0.6f}, {1, p0, 0.8f}};
    }
    deathClip(a, stance(0, 0), [&](Pose& p) { aimY(a, p, "glaive", {1, -0.1f, 0.2f}, {0, 1, 0}); });
}
}  // namespace
FORGE_ASSET("hero11", build);
