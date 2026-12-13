// Wenna, the Bellkeeper: a shepherd-priestess in cream and sky blue with a bronze-buttoned bodice,
// a warm gold braid and a capelet, carrying a tall crook whose hook hangs a swinging bell.
#include "kit_roster.h"
using namespace kitr;

namespace {
struct Mats {
    int cream, creamDark, sky, skyDark, bronze, gold, wood, skin, hair, leather, ring, dark, team;
};

D hips(v3 p, const Mats& m) {
    p.x /= 1.12f;
    D r{ellipsoid(p - v3(0, -0.02f, 0), {0.146f, 0.115f, 0.113f}), m.cream};
    float belt = std::max(ellipsoid(p - v3(0, 0.035f, 0), {0.156f, 0.14f, 0.123f}), std::fabs(p.y - 0.035f) - 0.022f);
    r = U(r, belt, m.sky);
    // two layered skirts: cream over a sky-blue underskirt, both to the knee
    r = U(r, hangTube(p, -0.1f, -0.4f, 0.17f, 0.25f, 0.007f), m.skyDark);
    r = U(r, hangTube(p, 0.03f, -0.32f, 0.152f, 0.27f, 0.007f), m.cream);
    r = U(r, std::max(std::fabs(length(v2(p.x, p.z)) - 0.268f) - 0.0105f, std::fabs(p.y + 0.31f) - 0.012f), m.sky);
    return r;
}

D torso(v3 p, const Mats& m) {
    p.x /= 1.12f;
    float d = ellipsoid(p - v3(0, 0.06f, 0), {0.142f, 0.168f, 0.1f});
    d = smin(d, ellipsoid(p - v3(0, 0.17f, -0.01f), {0.13f, 0.078f, 0.094f}), 0.03f);
    d = smin(d, ellipsoid(mirrorX(p) - v3(0.052f, 0.1f, 0.052f), {0.056f, 0.052f, 0.048f}), 0.03f);
    D r{d, m.cream};
    // a sky-blue bodice from the waist to under the bust, with bronze buttons
    float bodice = std::max(std::fabs(ellipsoid(p - v3(0, 0.05f, 0), {0.15f, 0.176f, 0.108f})) - 0.006f, std::max(p.y - 0.11f, -p.y - 0.12f));
    r = U(r, bodice, m.sky);
    for (int i = 0; i < 4; i++) r = U(r, sphere(p - v3(0, -0.08f + i * 0.055f, 0.112f - 0.004f * std::fabs(i - 1.5f)), 0.011f), m.bronze);
    return r;
}

// The capelet over the shoulders, open down the front.
D capelet(v3 p, const Mats& m) {
    p.x /= 1.12f;
    float shell = std::fabs(ellipsoid(p - v3(0, 0.16f, -0.005f), {0.178f, 0.15f, 0.13f})) - 0.007f;
    shell = std::max(shell, (0.06f - 0.25f * std::max(0.f, -p.z)) - p.y);
    shell = std::max(shell, -(std::fabs(p.x) - 0.035f + 0.4f * std::max(0.f, -p.z)));
    shell = std::max(shell, -(ellipsoid(p - v3(0, 0.29f, 0.01f), {0.07f, 0.06f, 0.07f})));
    return {shell, m.team};
}

D head(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.07f, 0.012f), {0.082f, 0.101f, 0.087f});
    d = smin(d, ellipsoid(p - v3(0, 0.012f, 0.032f), {0.066f, 0.052f, 0.072f}), 0.022f);
    D r{d, m.skin};
    v3 q = mirrorX(p);
    r = Carve(r, ellipsoid(q - v3(0.032f, 0.074f, 0.09f), {0.016f, 0.0065f, 0.012f}), m.dark);
    // warm gold hair under a sky-blue kerchief, a braid down the back
    float hair = ellipsoid(p - v3(0, 0.1f, -0.012f), {0.09f, 0.09f, 0.095f});
    hair = std::max(hair, p.z - 0.055f - 0.45f * (p.y - 0.1f));
    r = U(r, hair, m.hair);
    float kerchief = std::max(std::fabs(ellipsoid(p - v3(0, 0.105f, -0.015f), {0.097f, 0.097f, 0.1f})) - 0.006f, std::fabs(p.y - 0.15f - 0.25f * p.z) - 0.028f);
    r = U(r, kerchief, m.sky);
    for (int i = 0; i < 5; i++) {
        float y = 0.06f - i * 0.055f;
        float z = -0.115f - 0.012f * i;
        r = U(r, ellipsoid(p - v3(0.008f * ((i & 1) ? 1.f : -1.f), y, z), {0.026f - i * 0.002f, 0.034f, 0.024f - i * 0.002f}), m.hair);
    }
    r = U(r, torus(p - v3(0, -0.215f, -0.168f), 0.016f, 0.006f), m.sky);
    return r;
}

D upperArm(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0.02f, 0}, {0, -0.26f, 0}, 0.05f, 0.04f), m.skin};
    // a puffed sleeve to the elbow
    r = U(r, ellipsoid(p - v3(0, -0.07f, 0), {0.068f, 0.11f, 0.066f}), m.cream);
    r = U(r, std::max(std::fabs(length(v2(p.x, p.z)) - 0.052f) - 0.008f, std::fabs(p.y + 0.17f) - 0.012f), m.sky);
    return r;
}

D forearm(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.23f, 0}, 0.04f, 0.032f), m.skin};
    r = U(r, std::max(std::fabs(length(v2(p.x, p.z)) - 0.036f) - 0.008f, std::fabs(p.y + 0.2f) - 0.022f), m.sky);
    return r;
}

D hand(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.05f, 0.01f), {0.038f, 0.052f, 0.034f});
    d = smin(d, ellipsoid(p - v3(0, -0.085f, 0.02f), {0.036f, 0.028f, 0.034f}), 0.012f);
    return {d, m.skin};
}

D thigh(v3 p, const Mats& m) { return {rcone(p, {0, 0.02f, 0}, {0, -0.4f, 0}, 0.068f, 0.05f), m.skyDark}; }

D shin(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.38f, 0}, 0.05f, 0.04f), m.skyDark};
    float boot = rcone(p, {0, -0.2f, 0}, {0, -0.38f, 0}, 0.058f, 0.05f);
    r = U(r, boot, m.leather);
    r = U(r, std::max(std::fabs(length(v2(p.x, p.z)) - 0.06f) - 0.008f, std::fabs(p.y + 0.2f) - 0.012f), m.bronze);
    return r;
}

D boot(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.035f, 0.05f), {0.056f, 0.042f, 0.115f});
    d = smin(d, ellipsoid(p - v3(0, -0.02f, -0.025f), {0.054f, 0.058f, 0.058f}), 0.025f);
    d = std::max(d, -p.y - 0.072f);
    return {d, m.leather};
}

// The crook (crook space: the grip at the origin, the shaft along +Y, the hook curling toward +Z).
D crook(v3 p, const Mats& m) {
    float shaft = rcone(p, {0, -0.74f, 0}, {0, 0.95f, 0}, 0.019f, 0.022f);
    D r{shaft + 0.0015f * std::sin(p.y * 37.f), m.wood};
    // the hook: three quarters of a ring over the top, ending in a curl
    v3 h = p - v3(0, 0.95f, 0.1f);
    float ang = std::atan2(h.y, -h.z);  // 0 at the shaft side, PI/2 at the top
    float hook = length(v2(length(v2(h.y, h.z)) - 0.1f, h.x)) - 0.019f;
    hook = std::max(hook, -(ang + 0.2f));
    hook = std::max(hook, ang - 2.6f);
    r = U(r, hook, m.wood);
    r = U(r, sphere(h - v3(0, 0.1f * std::sin(2.6f), -0.1f * std::cos(2.6f)), 0.024f), m.bronze);
    // bronze fittings
    r = U(r, cyl(p - v3(0, 0.9f, 0), 0.027f, 0.03f), m.bronze);
    r = U(r, cyl(p - v3(0, -0.7f, 0), 0.025f, 0.035f), m.bronze);
    r = U(r, std::max(length(v2(p.x, p.z)) - 0.024f, std::fabs(p.y - 0.05f) - 0.08f) + 0.002f * std::sin(p.y * 160.f), m.leather);
    return r;
}

// The bell (bell space: hangs along -Y from its loop at the origin).
D bell(v3 p, const Mats& m) {
    v2 q = lathe(p);
    float y = -p.y;
    // the cup: a flared profile from the crown to the lip
    float rad = 0.03f + 0.045f * std::pow(sat((y - 0.02f) / 0.13f), 1.6f);
    float cup = std::max(std::fabs(q.x - rad) - 0.006f, std::max(0.02f - y, y - 0.15f));
    cup = std::min(cup, std::max(q.x - 0.03f, std::fabs(y - 0.02f) - 0.008f));
    D r{cup, m.gold};
    r = U(r, torus(rot(p, {0, 0, 90}), 0.014f, 0.004f), m.bronze);
    r = U(r, std::max(std::fabs(q.x - 0.075f) - 0.008f, std::fabs(y - 0.145f) - 0.008f), m.ring);
    r = U(r, sphere(p - v3(0, -0.13f, 0), 0.016f), m.bronze);
    return r;
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 46;
    a.anchor = {96, 134};
    a.worldHeight = 78;
    a.lineDepth = 0.055f;
    a.modelHeight = 1.95f;
    a.triBudget = 8000;
    a.meshVoxel = 0.0032f;
    a.texSize = 1024;
    a.aoRadius = 0.1f;

    Mats m;
    m.cream = a.mat(cloth(rgb(0xd7cbb0), rgb(0xa79a80)));
    m.creamDark = a.mat(cloth(rgb(0xb4a78c), rgb(0x857963)));
    m.sky = a.mat(cloth(rgb(0x6d9bc4), rgb(0x47698c)));
    m.skyDark = a.mat(cloth(rgb(0x4b6f94), rgb(0x2f4862)));
    m.bronze = a.mat(metal(rgb(0xa47437), 30, 0.8f, 0.5f));
    m.gold = a.mat(metal(rgb(0xc9a14a), 40, 0.9f, 0.55f));
    m.wood = a.mat(leather(rgb(0x6b4c32)));
    m.skin = a.mat(skin(rgb(0xc99a7a), rgb(0x92705a)));
    Material hr = cloth(rgb(0xc99a4a), rgb(0x8d6a30));
    hr.spec = 0.15f;
    m.hair = a.mat(hr);
    m.leather = a.mat(leather(rgb(0x5a4030)));
    m.ring = a.mat(glow(rgb(0xffd77a), 1.1f, 0.7f, true));
    m.dark = a.mat(flat(rgb(0x161418)));
    Material tm = cloth(rgb(0xd8d8d8), rgb(0x969696));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.9f;
    b.spine = 0.13f;
    b.chest = 0.19f;
    b.neck = 0.2f;
    b.head = 0.078f;
    b.clavX = 0.085f;
    b.clavY = 0.16f;
    b.shoulder = 0.15f;
    b.upper = 0.27f;
    b.fore = 0.24f;
    b.thigh = 0.41f;
    b.shin = 0.4f;
    b.armOut = 10;
    humanoid(a, b);
    // at rest the crook lies forward, so it does not set the model height
    a.bone("crook", "hand_r", {0.0f, -0.08f, 0.025f}, {90, 0, 0});
    int bl = a.bone("bell", "crook", {0, 0.95f + 0.1f * std::sin(2.6f), 0.1f - 0.1f * std::cos(2.6f)});
    {
        Bone& bn = a.bones[bl];
        bn.dyn = true;
        bn.tip = {0, -0.14f, 0};
        bn.stiff = 45;
        bn.damp = 4;
        bn.grav = 6;
        bn.drag = 1.f;
        bn.maxAngle = 60;
    }

    a.part("hips", "pelvis", {-0.32f, -0.42f, -0.29f}, {0.32f, 0.1f, 0.29f}, [=](v3 p) { return hips(p, m); }, 0, 0.03f).voxel = 0.004f;
    a.part("torso", "chest", {-0.24f, -0.15f, -0.16f}, {0.24f, 0.3f, 0.17f}, [=](v3 p) { return torso(p, m); }, 0, 0.03f);
    a.part("capelet", "chest", {-0.25f, 0.02f, -0.17f}, {0.25f, 0.33f, 0.17f}, [=](v3 p) { return capelet(p, m); }, 1).team = true;
    a.part("head", "head", {-0.13f, -0.27f, -0.2f}, {0.13f, 0.22f, 0.15f}, [=](v3 p) { return head(p, m); }, 1).voxel = 0.003f;
    for (int s : {-1, 1}) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [=](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("arm" + x, "arm" + x, {-0.09f, -0.3f, -0.09f}, {0.09f, 0.1f, 0.09f}, [=](v3 p) { return upperArm(mir(p), m); }, 0, 0.02f);
        a.part("fore" + x, "fore" + x, {-0.06f, -0.26f, -0.06f}, {0.06f, 0.05f, 0.06f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("hand" + x, "hand" + x, {-0.06f, -0.13f, -0.05f}, {0.06f, 0.03f, 0.07f}, [=](v3 p) { return hand(mir(p), m); }, 0, 0.01f);
        a.part("thigh" + x, "thigh" + x, {-0.1f, -0.46f, -0.1f}, {0.1f, 0.1f, 0.1f}, [=](v3 p) { return thigh(p, m); }, 0, 0.03f);
        a.part("shin" + x, "shin" + x, {-0.09f, -0.45f, -0.09f}, {0.09f, 0.08f, 0.09f}, [=](v3 p) { return shin(p, m); }, 1);
        a.part("boot" + x, "foot" + x, {-0.07f, -0.09f, -0.1f}, {0.07f, 0.06f, 0.18f}, [=](v3 p) { return boot(p, m); }, 1);
    }
    a.part("crook", "crook", {-0.05f, -0.79f, -0.05f}, {0.05f, 1.1f, 0.24f}, [=](v3 p) { return crook(p, m); }, 2).voxel = 0.003f;
    a.part("bell", "bell", {-0.09f, -0.17f, -0.09f}, {0.09f, 0.03f, 0.09f}, [=](v3 p) { return bell(p, m); }, 2).voxel = 0.003f;

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.025f - crouch, 0);
        s.r("pelvis", 2, -6, 0);
        s.r("spine", 3 + breath, 3, 0);
        s.r("chest", 1 - breath * 1.5f, 4, 0);
        s.r("head", -4 + breath, -6, 0);
        foot(a, p, 1, {0.15f, GY, -0.06f}, 10, 0, 5);
        foot(a, p, -1, {-0.14f, GY, 0.08f}, -8, 0, 5);
        s.rs("arm", 1, -14 - breath, 0, 14);
        s.rs("fore", 1, -62);
        s.rs("arm", -1, -8 + breath, 0, 14);
        s.rs("fore", -1, -24);
        aimY(a, p, "crook", {0.06f, 1, 0.1f}, {1, 0, 0});
        p.glow = 1 + breath * 0.3f;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.keys = {{0, stance(0, 0)}, {0.5f, stance(0.01f, 1)}};
    }
    runClip(a, 4.0f, 8, [&](Pose& p, float, float sw) {
        Sym s{a, p};
        s.rs("arm", 1, -24 + 8 * sw, 0, 14).rs("fore", 1, -62);
        s.rs("arm", -1, -6 - 26 * sw, 0, 12).rs("fore", -1, -40);
        aimY(a, p, "crook", {0.2f, 0.7f, -0.6f}, {1, 0, 0});
    });
    {
        // the crook swung down and forward, the bell flung ahead
        Clip& c = a.clip("attack", 12, 16, false, 6);
        Pose p0 = stance(0, 0), wind = stance(0.02f, 0), swing = stance(0.04f, 0), follow = stance(0.03f, 0);
        Sym{a, wind}.r("chest", -6, 16, 0).r("head", -4, -12, 0).rs("arm", 1, -120, 0, 25).rs("fore", 1, -40);
        aimY(a, wind, "crook", {0.15f, 0.85f, -0.5f}, {1, 0, 0});
        wind.glow = 1.6f;
        Sym{a, swing}.t("root", 0, -0.03f, 0.06f).r("spine", 8, -4, 0).r("chest", 8, -12, 0).r("head", -8, 8, 0).rs("arm", 1, -78, 0, 10).rs("fore", 1, -12);
        aimY(a, swing, "crook", {0.05f, 0.3f, 1}, {1, 0, 0});
        swing.glow = 3.f;
        Sym{a, follow}.r("chest", 4, -8, 0).rs("arm", 1, -60, 0, 10).rs("fore", 1, -25);
        aimY(a, follow, "crook", {0.05f, 0.15f, 1}, {1, 0, 0});
        c.keys = {{0, p0}, {3.f / 11, wind, 0.5f}, {6.f / 11, swing, 0, 0.7f}, {8.5f / 11, follow, 0.6f}, {1, p0, 1}};
    }
    {
        // the crook held high and shaken: the bell rings out
        Clip& c = a.clip("cast", 16, 16, false, 8);
        Pose p0 = stance(0, 0), lift = stance(0.02f, 0), high = stance(-0.03f, 0), shake;
        Sym{a, lift}.r("spine", 4).r("chest", 4).r("head", -6).rs("arm", 1, -100, 0, 20).rs("fore", 1, -60).rs("arm", -1, -30, 0, 30);
        aimY(a, lift, "crook", {0.1f, 1, 0.2f}, {1, 0, 0});
        lift.glow = 1.6f;
        Sym{a, high}.t("root", 0, 0.03f, 0).r("spine", -8).r("chest", -10).r("head", -24).rs("arm", 1, -165, 0, 10).rs("fore", 1, -10).rs("arm", -1, -50, 0, 50).rs("fore", -1, -30);
        aimY(a, high, "crook", {0.0f, 1, 0.25f}, {1, 0, 0});
        high.glow = 3.4f;
        shake = high;
        aimY(a, shake, "crook", {0.25f, 1, 0.1f}, {1, 0, 0});
        shake.glow = 2.6f;
        c.keys = {{0, p0}, {5.f / 15, lift, 0.5f}, {8.f / 15, high, 0, 0.7f}, {10.f / 15, shake, 0.3f}, {12.f / 15, high, 0.5f}, {1, p0, 0.8f}};
    }
    deathClip(a, stance(0, 0), [&](Pose& p) { aimY(a, p, "crook", {1, -0.1f, 0.3f}, {0, 1, 0}); });
}
}  // namespace
FORGE_ASSET("hero13", build);
