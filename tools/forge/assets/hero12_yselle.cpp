// Yselle, the Glasswright: a slender caster in a long ivory robe with a lead-grey stole, pale gold
// hair pinned high, and behind her head a great disc of leaded stained glass in rose and gold.
// A rose shard floats over her left palm.
#include "kit_roster.h"
using namespace kitr;

namespace {
struct Mats {
    int ivory, ivoryDark, gold, lead, rose, goldGlass, skin, hair, legging, dark, team;
};

D hips(v3 p, const Mats& m) {
    p.x /= 1.1f;
    D r{ellipsoid(p - v3(0, -0.02f, 0), {0.142f, 0.112f, 0.11f}), m.ivory};
    float belt = std::max(ellipsoid(p - v3(0, 0.035f, 0), {0.153f, 0.14f, 0.12f}), std::fabs(p.y - 0.035f) - 0.019f);
    r = U(r, belt, m.gold);
    // the skirt, belled from the waist to mid-thigh
    r = U(r, hangTube(p, 0.03f, -0.24f, 0.148f, 0.205f, 0.007f), m.ivory);
    r = U(r, std::max(std::fabs(length(v2(p.x, p.z)) - 0.205f) - 0.01f, std::fabs(p.y + 0.233f) - 0.01f), m.gold);
    // a lead-grey panel down the front
    float panel = std::max(std::fabs(p.x) - 0.045f, std::fabs(length(v2(p.x, p.z)) - mixf(0.152f, 0.21f, sat(-p.y / 0.24f))) - 0.009f);
    panel = std::max(panel, std::max(-p.z, std::max(p.y - 0.01f, -p.y - 0.24f)));
    r = U(r, panel, m.lead);
    return r;
}

D torso(v3 p, const Mats& m) {
    p.x /= 1.1f;
    float d = ellipsoid(p - v3(0, 0.06f, 0), {0.138f, 0.168f, 0.098f});
    d = smin(d, ellipsoid(p - v3(0, 0.17f, -0.01f), {0.128f, 0.078f, 0.093f}), 0.03f);
    d = smin(d, ellipsoid(mirrorX(p) - v3(0.05f, 0.1f, 0.05f), {0.054f, 0.05f, 0.047f}), 0.03f);
    D r{d, m.ivory};
    float yoke = std::max(std::fabs(ellipsoid(p - v3(0, 0.07f, 0), {0.145f, 0.176f, 0.105f})) - 0.004f, std::fabs(p.y - 0.215f) - 0.012f);
    r = U(r, yoke, m.gold);
    r = U(r, crystal(rot(p - v3(0, 0.15f, 0.096f), {90, 0, 0}), 0.022f, 0.016f, 0.012f), m.rose);
    return r;
}

// The stole: two bands over the shoulders, down the front and the back.
D stole(v3 p, const Mats& m) {
    p.x /= 1.1f;
    float shell = std::fabs(ellipsoid(p - v3(0, 0.06f, 0), {0.15f, 0.184f, 0.11f})) - 0.0055f;
    float bands = std::fabs(std::fabs(p.x) - 0.072f) - 0.028f;
    float d = std::max(shell, bands);
    d = std::max(d, -p.y - 0.13f);
    return {d, m.team};
}

D head(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.07f, 0.012f), {0.08f, 0.1f, 0.086f});
    d = smin(d, ellipsoid(p - v3(0, 0.012f, 0.03f), {0.064f, 0.05f, 0.07f}), 0.022f);
    D r{d, m.skin};
    v3 q = mirrorX(p);
    r = Carve(r, ellipsoid(q - v3(0.031f, 0.074f, 0.09f), {0.016f, 0.0065f, 0.012f}), m.dark);
    // pale gold hair in a crown and a high bun with a lead pin
    float hair = ellipsoid(p - v3(0, 0.1f, -0.01f), {0.088f, 0.09f, 0.094f});
    hair = std::max(hair, p.z - 0.05f - 0.45f * (p.y - 0.1f));
    hair = smin(hair, ellipsoid(p - v3(0, 0.205f, -0.05f), {0.055f, 0.05f, 0.055f}), 0.02f);
    r = U(r, hair, m.hair);
    r = U(r, capsule(p, {-0.08f, 0.215f, -0.06f}, {0.08f, 0.225f, -0.045f}, 0.006f), m.lead);
    return r;
}

// The stained-glass disc (halo space: the disc in XY, facing +Z).
D halo(v3 p, const Mats& m) {
    float r = length(v2(p.x, p.y));
    float ang = std::atan2(p.y, p.x);
    float ring = length(v2(r - 0.3f, p.z)) - 0.018f;
    float inner = length(v2(r - 0.13f, p.z)) - 0.012f;
    float hub = length(v3(p.x, p.y, p.z * 1.6f)) - 0.034f;
    const float sector = 2 * PI / 8;
    float a2 = ang - sector * std::round(ang / sector);
    float spoke = std::max(std::fabs(r * std::sin(a2)) - 0.008f, std::max(std::fabs(p.z) - 0.01f, r - 0.3f));
    D d{std::min(std::min(ring, inner), std::min(hub, spoke)), m.lead};
    // the panes between the leading, and gold beads around the rim
    float pane = std::max(std::fabs(p.z) - 0.006f, r - 0.3f);
    int k = (int)std::floor((ang + PI) / sector);
    int mat = r > 0.13f ? ((k & 1) ? m.rose : m.goldGlass) : m.goldGlass;
    d = U(d, pane, mat);
    float bead = length(v3(r * std::sin(a2 * 2.f) * 0.5f, r - 0.318f, p.z)) - 0.01f;
    d = U(d, std::max(bead, -(r - 0.31f)), m.gold);
    return d;
}

D upperArm(v3 p, const Mats& m) { return {rcone(p, {0, 0.02f, 0}, {0, -0.26f, 0}, 0.054f, 0.044f), m.ivory}; }

D forearm(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.23f, 0}, 0.04f, 0.031f), m.skin};
    r = U(r, hangTube(p, 0.01f, -0.19f, 0.05f, 0.1f, 0.006f), m.ivory);
    r = U(r, std::max(std::fabs(length(v2(p.x, p.z)) - 0.1f) - 0.009f, std::fabs(p.y + 0.185f) - 0.01f), m.gold);
    return r;
}

D hand(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.045f, 0.006f), {0.034f, 0.047f, 0.02f});
    for (int i = 0; i < 4; i++) {
        float x = -0.022f + i * 0.0145f;
        d = smin(d, capsule(p, {x, -0.07f, 0.008f}, {x * 1.1f, -0.115f + std::fabs(i - 1.5f) * 0.008f, 0.02f}, 0.0075f), 0.006f);
    }
    d = smin(d, capsule(p, {0.026f, -0.03f, 0.015f}, {0.04f, -0.065f, 0.035f}, 0.008f), 0.008f);
    return {d, m.skin};
}

// The rose shard floating over her left palm (hand space).
D shard(v3 p, const Mats& m) { return {crystal(rot(p - v3(0, -0.17f, 0.07f), {20, 0, 15}), 0.026f, 0.06f, 0.035f, 0.025f), m.rose}; }

D thigh(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0.02f, 0}, {0, -0.4f, 0}, 0.068f, 0.05f), m.legging};
    r = U(r, hangTube(p, -0.02f, -0.44f, 0.105f, 0.128f, 0.007f), m.ivory);
    return r;
}

D shin(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -0.39f, 0}, 0.05f, 0.04f), m.legging};
    r = U(r, hangTube(p, 0.04f, -0.36f, 0.13f, 0.16f, 0.007f), m.ivory);
    r = U(r, std::max(std::fabs(length(v2(p.x, p.z)) - 0.159f) - 0.01f, std::fabs(p.y + 0.352f) - 0.011f), m.gold);
    return r;
}

D slipper(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.04f, 0.045f), {0.052f, 0.035f, 0.11f});
    d = smin(d, ellipsoid(p - v3(0, -0.02f, -0.02f), {0.05f, 0.05f, 0.055f}), 0.02f);
    d = std::max(d, -p.y - 0.072f);
    return {d, m.lead};
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 48;
    a.anchor = {96, 140};
    a.worldHeight = 80;
    a.lineDepth = 0.055f;
    a.modelHeight = 2.05f;
    a.triBudget = 8000;
    a.meshVoxel = 0.0032f;
    a.texSize = 1024;
    a.aoRadius = 0.1f;

    Mats m;
    m.ivory = a.mat(cloth(rgb(0xd6cdb9), rgb(0xa89e8a)));
    m.ivoryDark = a.mat(cloth(rgb(0xb5ab96), rgb(0x857c6b)));
    m.gold = a.mat(metal(rgb(0xd2bb76), 36, 0.85f, 0.5f));
    m.lead = a.mat(metal(rgb(0x55585e), 18, 0.35f, 0.3f));
    m.rose = a.mat(glow(rgb(0xe07e98), 1.0f, 0.55f, true));
    m.goldGlass = a.mat(glow(rgb(0xecd08a), 0.85f, 0.45f, true));
    m.skin = a.mat(skin(rgb(0xd8ab8d), rgb(0x9f7a64)));
    Material hr = cloth(rgb(0xd9c287), rgb(0x9f8a58));
    hr.spec = 0.16f;
    m.hair = a.mat(hr);
    m.legging = a.mat(cloth(rgb(0x4f525a), rgb(0x34363c)));
    m.dark = a.mat(flat(rgb(0x161418)));
    Material tm = cloth(rgb(0xd8d8d8), rgb(0x969696));
    tm.team = true;
    m.team = a.mat(tm);

    Body b;
    b.hip = 0.92f;
    b.spine = 0.13f;
    b.chest = 0.19f;
    b.neck = 0.2f;
    b.head = 0.075f;
    b.clavX = 0.08f;
    b.clavY = 0.16f;
    b.shoulder = 0.14f;
    b.upper = 0.27f;
    b.fore = 0.24f;
    b.thigh = 0.42f;
    b.shin = 0.41f;
    b.armOut = 10;
    humanoid(a, b);
    a.bone("halo", "chest", {0, 0.37f, -0.16f}, {-8, 0, 0});

    a.part("hips", "pelvis", {-0.25f, -0.27f, -0.25f}, {0.25f, 0.1f, 0.25f}, [=](v3 p) { return hips(p, m); }, 0, 0.03f);
    a.part("torso", "chest", {-0.24f, -0.15f, -0.16f}, {0.24f, 0.3f, 0.17f}, [=](v3 p) { return torso(p, m); }, 0, 0.03f);
    a.part("stole", "chest", {-0.23f, -0.15f, -0.15f}, {0.23f, 0.3f, 0.16f}, [=](v3 p) { return stole(p, m); }, 1).team = true;
    a.part("head", "head", {-0.13f, -0.1f, -0.16f}, {0.13f, 0.3f, 0.16f}, [=](v3 p) { return head(p, m); }, 1).voxel = 0.003f;
    a.part("halo", "halo", {-0.35f, -0.35f, -0.05f}, {0.35f, 0.35f, 0.05f}, [=](v3 p) { return halo(p, m); }, 2).voxel = 0.0034f;
    for (int s : {-1, 1}) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [=](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("arm" + x, "arm" + x, {-0.09f, -0.31f, -0.09f}, {0.09f, 0.1f, 0.09f}, [=](v3 p) { return upperArm(mir(p), m); }, 0, 0.022f);
        a.part("fore" + x, "fore" + x, {-0.13f, -0.26f, -0.13f}, {0.13f, 0.06f, 0.13f}, [=](v3 p) { return forearm(mir(p), m); }, 1);
        a.part("hand" + x, "hand" + x, {-0.06f, -0.14f, -0.04f}, {0.07f, 0.03f, 0.06f}, [=](v3 p) { return hand(mir(p), m); }, 0, 0.01f);
        a.part("thigh" + x, "thigh" + x, {-0.15f, -0.47f, -0.15f}, {0.15f, 0.1f, 0.15f}, [=](v3 p) { return thigh(p, m); }, 0, 0.03f);
        a.part("shin" + x, "shin" + x, {-0.18f, -0.45f, -0.18f}, {0.18f, 0.08f, 0.18f}, [=](v3 p) { return shin(p, m); }, 1);
        a.part("boot" + x, "foot" + x, {-0.07f, -0.09f, -0.09f}, {0.07f, 0.05f, 0.17f}, [=](v3 p) { return slipper(p, m); }, 1);
    }
    a.part("shard", "hand_l", {-0.07f, -0.26f, 0.0f}, {0.07f, -0.08f, 0.14f}, [=](v3 p) { return shard(p, m); }, 2).voxel = 0.003f;

    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.02f - crouch, 0);
        s.r("pelvis", 1, -4, 0);
        s.r("spine", 2 + breath, 2, 0);
        s.r("chest", 1 - breath * 1.5f, 3, 0);
        s.r("head", -4 + breath, -5, 0);
        foot(a, p, 1, {0.13f, GY, -0.04f}, 8, 0, 4);
        foot(a, p, -1, {-0.13f, GY, 0.06f}, -6, 0, 4);
        s.rs("arm", 1, -10 - breath, 0, 22);
        s.rs("fore", 1, -30);
        s.rs("hand", 1, -10, 0, 0);
        s.rs("arm", -1, -16 + breath, 0, 24);
        s.rs("fore", -1, -62);
        s.rs("hand", -1, -28, 0, 0);
        s.t("halo", 0, 0.012f * breath, 0);
        p.glow = 1 + breath * 0.4f;
        return p;
    };
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.keys = {{0, stance(0, 0)}, {0.5f, stance(0.01f, 1)}};
    }
    runClip(a, 4.0f, 6, [&](Pose& p, float, float sw) {
        Sym s{a, p};
        s.rs("arm", 1, 8 + 18 * sw, 0, 18).rs("fore", 1, -35).rs("hand", 1, -10);
        s.rs("arm", -1, 8 - 18 * sw, 0, 18).rs("fore", -1, -45).rs("hand", -1, -25);
    });
    {
        // a shard flicked from the right hand
        Clip& c = a.clip("attack", 12, 16, false, 6);
        Pose p0 = stance(0, 0), draw = stance(0.01f, 0), flick = stance(0.02f, 0), follow = stance(0.01f, 0);
        Sym{a, draw}.r("chest", -4, 24, 0).r("head", -4, -18, 0).rs("arm", 1, 20, 0, 40).rs("fore", 1, -95).rs("hand", 1, -30);
        draw.glow = 1.8f;
        Sym{a, flick}.t("root", 0, -0.02f, 0.05f).r("spine", 6, -6, 0).r("chest", 6, -20, 0).r("head", -6, 12, 0).rs("arm", 1, -85, 0, 8).rs("fore", 1, -5).rs("hand", 1, 10);
        flick.glow = 3.f;
        Sym{a, follow}.r("chest", 3, -12, 0).rs("arm", 1, -60, 0, 12).rs("fore", 1, -20);
        c.keys = {{0, p0}, {3.f / 11, draw, 0.5f}, {6.f / 11, flick, 0, 0.7f}, {8.5f / 11, follow, 0.6f}, {1, p0, 1}};
    }
    {
        // both hands rise and the glass blazes
        Clip& c = a.clip("cast", 16, 16, false, 8);
        Pose p0 = stance(0, 0), gather = stance(0.03f, 0), raise = stance(-0.03f, 0), hold;
        Sym{a, gather}.r("spine", 6).r("chest", 6).r("head", 8).both("arm", -40, 0, 10).both("fore", -100).both("hand", -20);
        gather.glow = 1.8f;
        Sym{a, raise}.t("root", 0, 0.03f, 0).r("spine", -8).r("chest", -10).r("head", -24).both("arm", -150, 0, 30).both("fore", -15).both("hand", 10).t("halo", 0, 0.04f, 0);
        raise.glow = 3.6f;
        hold = raise;
        hold.glow = 2.6f;
        c.keys = {{0, p0}, {5.f / 15, gather, 0.5f}, {8.f / 15, raise, 0, 0.7f}, {11.f / 15, hold, 0.6f}, {1, p0, 0.8f}};
    }
    deathClip(a, stance(0, 0));
}
}  // namespace
FORGE_ASSET("hero12", build);
