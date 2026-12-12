// hero3 - Grothak, the Living Mountain. Hulking stone golem, twice as wide as a man and hunched:
// faceted granite boulders for a body, huge fists, mossy shoulder boulders with amber crystals,
// glowing amber cracks and a heart-stone in the chest, ember eyes under a heavy brow.
// Palette: granite grey-brown, moss green, amber glow. Team accent: rune bracers on both forearms.
#include "kit.h"
using namespace kit;

namespace {
// ankle height that puts the soles of the rock feet on y = 0 (checked by the forge's ground report)
constexpr float GY = 0.19f;
struct Mats {
    int stone, moss, limb, glow, crystal, team, dark;
};

// A faceted boulder: an ellipsoid with radii r, cut by n planes at jittered support distances
// (chunky hand-carved facets), edges softened by k. Deterministic per seed.
float rock(v3 p, v3 r, uint32_t seed, float jit = 0.16f, float k = 0.02f, int n = 16) {
    m3 R = rotY(hashf(hash32(seed)) * 360.f) * rotX(hashf(hash32(seed + 7u)) * 360.f);
    float d = 0;
    for (int i = 0; i < n; i++) {
        float y = 1.f - (i + 0.5f) * 2.f / n;
        float rr = std::sqrt(std::max(0.f, 1.f - y * y));
        float phi = i * 2.39996323f;
        v3 dir = R * v3(std::cos(phi) * rr, y, std::sin(phi) * rr);
        float sup = length(v3(r.x * dir.x, r.y * dir.y, r.z * dir.z));
        float pl = dot(p, dir) - sup * (1.f - jit * hashf(hash32(seed * 31u + i)));
        d = i ? smax(d, pl, k) : pl;
    }
    return smax(d, ellipsoid(p, r * 1.06f), k);
}

// ------------------------------------------------------------------ torso (chest space)
D torso(v3 p, const Mats& m) {
    float d = rock(p - v3(0, 0.2f, 0.02f), {0.6f, 0.38f, 0.42f}, 13);
    d = smin(d, rock(p - v3(0, 0.42f, -0.14f), {0.52f, 0.28f, 0.34f}, 14), 0.06f);  // back hump
    d = smin(d, rock(p - v3(0.21f, 0.2f, 0.19f), {0.24f, 0.21f, 0.17f}, 15), 0.04f);
    d = smin(d, rock(p - v3(-0.21f, 0.2f, 0.19f), {0.24f, 0.21f, 0.17f}, 16), 0.04f);
    D r{d, m.stone};
    // amber cracks spreading from the heart-stone, only on the front, 3.5 cm deep
    v3 c = p - v3(0, 0.2f, 0.3f);
    Cell v = voronoi(v3(p.x * 6.f, p.y * 6.f, 0.3f), 77u);
    float crack = (v.f2 - v.f1) / 12.f - 0.006f - 0.012f * smoothstep(0.08f, 0.34f, length(v2(c.x, c.y)));
    float region = length(v2(c.x * 0.9f, c.y)) - 0.34f;
    float cut = std::max(std::max(crack, region), std::max(-(d + 0.035f), -(p.z - 0.05f)));
    r = Carve(r, cut, m.glow);
    // heart-stone, half buried
    r = U(r, crystal(rot(c - v3(0, 0, 0.02f), v3(90, 0, 0)), 0.055f, 0.03f, 0.05f), m.glow);
    return r;
}
D belly(v3 p, const Mats& m) {
    return {rock(p - v3(0, 0.12f, 0.05f), {0.4f, 0.26f, 0.31f}, 12), m.stone};
}
D hips(v3 p, const Mats& m) {
    return {rock(p - v3(0, -0.03f, 0.f), {0.37f, 0.23f, 0.28f}, 11), m.limb};
}

// ------------------------------------------------------------------ head (head space)
D head(v3 p, const Mats& m) {
    float skull = rock(p - v3(0, 0.12f, 0.06f), {0.21f, 0.17f, 0.21f}, 21, 0.12f);
    float jaw = rock(p - v3(0, 0.02f, 0.14f), {0.19f, 0.1f, 0.15f}, 22, 0.12f);
    float brow = rock(p - v3(0, 0.19f, 0.19f), {0.21f, 0.065f, 0.1f}, 23, 0.1f);
    float d = smin(smin(skull, jaw, 0.03f), brow, 0.03f);
    D r{d, m.stone};
    // deep eye sockets glowing from inside
    v3 q{std::fabs(p.x) - 0.08f, p.y - 0.125f, p.z - 0.25f};
    r = Carve(r, ellipsoid(q, {0.042f, 0.028f, 0.05f}), m.glow);
    // mouth slit
    r = Carve(r, rbox(p - v3(0, 0.035f, 0.27f), {0.07f, 0.008f, 0.04f}, 0.004f), m.dark);
    return r;
}

// ------------------------------------------------------------------ shoulders (pad space: shoulder joint)
D shoulder(v3 p, const Mats& m) {  // right side; left mirrors x
    D r{rock(p - v3(-0.01f, 0.16f, -0.03f), {0.4f, 0.33f, 0.37f}, 31, 0.18f), m.moss};
    // crystal cluster growing out of the top-back
    struct Cr {
        v3 at, tilt;
        float r, h;
    };
    const Cr cs[] = {{{-0.02f, 0.36f, -0.12f}, {-22, 0, -10}, 0.065f, 0.2f},
                     {{0.12f, 0.33f, -0.16f}, {-35, 0, -40}, 0.05f, 0.14f},
                     {{-0.14f, 0.32f, -0.19f}, {-42, 0, 28}, 0.045f, 0.12f},
                     {{0.06f, 0.33f, 0.04f}, {18, 0, -32}, 0.035f, 0.09f},
                     {{-0.06f, 0.31f, -0.26f}, {-60, 0, 8}, 0.03f, 0.08f}};
    for (const Cr& c : cs) {
        v3 q = transpose(euler(c.tilt)) * (p - c.at);
        r = U(r, crystal(q + v3(0, 0.06f, 0), c.r, c.h + 0.06f, c.r * 1.4f), m.crystal);  // rooted in the rock
    }
    return r;
}

// ------------------------------------------------------------------ limbs (hang along -Y)
D upperArm(v3 p, const Mats& m) { return {rock(p - v3(0, -0.25f, 0), {0.2f, 0.31f, 0.2f}, 41), m.limb}; }
D forearm(v3 p, const Mats& m) {
    float d = smin(rock(p - v3(0, -0.13f, 0), {0.2f, 0.21f, 0.2f}, 42), rock(p - v3(0, -0.4f, 0.01f), {0.26f, 0.22f, 0.26f}, 43),
                   0.05f);
    return {d, m.limb};
}
// team bracer: an octagonal stone band with carved runes
D bracer(v3 p, const Mats& m) {
    v3 q = p - v3(0, -0.33f, 0.005f);
    float a = std::atan2(q.z, q.x);
    float sec = std::floor(a / (PI / 4.f) + 0.5f) * (PI / 4.f);
    float rad = q.x * std::cos(sec) + q.z * std::sin(sec);
    float band = std::max(std::fabs(q.y) - 0.075f, rad - 0.262f);
    band = std::max(band, -(rad - 0.17f));  // hollow (the forearm fills it)
    D r{band - 0.006f, m.team};
    // runes: one notch shape per facet
    float la = a - sec;
    v2 u{la * 0.262f, q.y};
    v2 w = u - v2(0.012f, -0.012f);
    const float ca = 0.766f, sa = 0.643f;  // 40 degrees
    float rune = std::min(box2(u - v2(0, 0.02f), {0.008f, 0.035f}), box2(v2(ca * w.x + sa * w.y, -sa * w.x + ca * w.y), {0.006f, 0.022f}));
    r = Carve(r, std::max(rune, -(rad - 0.255f)), m.dark);
    return r;
}
D fist(v3 p, const Mats& m) {
    float d = rock(p - v3(0, -0.2f, 0.03f), {0.29f, 0.26f, 0.28f}, 51);
    for (int i = 0; i < 4; i++) {
        float x = -0.17f + 0.113f * i;
        d = smin(d, rock(p - v3(x, -0.37f, 0.11f), {0.085f, 0.085f, 0.095f}, 52u + i, 0.12f), 0.02f);
    }
    d = smin(d, rock(p - v3(-0.23f, -0.2f, 0.13f), {0.09f, 0.13f, 0.09f}, 57, 0.12f), 0.02f);  // thumb
    return {d, m.limb};
}
D thigh(v3 p, const Mats& m) { return {rock(p - v3(0, -0.2f, 0), {0.26f, 0.3f, 0.25f}, 61), m.limb}; }
D shin(v3 p, const Mats& m) {
    float d = rock(p - v3(0, -0.22f, 0.01f), {0.22f, 0.27f, 0.22f}, 71);
    d = smin(d, rock(p - v3(0, -0.02f, 0.1f), {0.14f, 0.12f, 0.11f}, 72), 0.03f);  // knee cap
    return {d, m.limb};
}
D footPart(v3 p, const Mats& m) {
    float d = rock(p - v3(0, -0.07f, 0.07f), {0.21f, 0.11f, 0.28f}, 81);
    for (int i = 0; i < 3; i++)
        d = smin(d, rock(p - v3(-0.11f + 0.11f * i, -0.11f, 0.3f), {0.065f, 0.06f, 0.08f}, 82u + i, 0.1f), 0.02f);
    return {d, m.limb};
}

void build(Asset& a) {
    a.cell = 192;  // 64 frames x 5 dirs: the largest cell that fits a 4096 atlas
    a.ppm = 37;
    a.anchor = {96, 128};
    a.worldHeight = 112;
    a.lineDepth = 0.1f;
    a.modelHeight = 2.6f;
    a.triBudget = 8000;
    a.meshVoxel = 0.008f;
    a.aoRadius = 0.16f;

    Mats m;
    Material st = stone(rgb(0x857a6c), rgb(0x4d443b));  // darker than it looks right: engine sun lights it up
    st.vary = 0.55f;
    st.top = rgb(0x3a4a22);  // olive, not lime
    st.topAmt = 0.3f;
    st.topNoise = 4.5f;
    m.stone = a.mat(st);
    Material ms = st;  // moss blankets the tops of the shoulder boulders
    ms.topAmt = 0.66f;
    ms.topNoise = 7.f;
    m.moss = a.mat(ms);
    Material lb = st;
    lb.topAmt = 0.12f;
    m.limb = a.mat(lb);
    m.glow = a.mat(glow(rgb(0xffa23a), 1.7f, 0.9f, true));
    Material cr = glow(rgb(0xffb347), 0.9f, 0.6f, true);
    cr.albedo = rgb(0xffc165);
    m.crystal = a.mat(cr);
    Material tm = stone(rgb(0xdcdcdc), rgb(0xa8a8a8));
    tm.team = true;
    tm.vary = 0.3f;
    m.team = a.mat(tm);
    m.dark = a.mat(flat(rgb(0x1a1612)));

    Body b;
    b.hip = 1.0f;
    b.spine = 0.26f;
    b.chest = 0.36f;
    b.neck = 0.36f;
    b.head = 0.04f;
    b.clavX = 0.22f;
    b.clavY = 0.34f;
    b.shoulder = 0.44f;
    b.upper = 0.6f;
    b.fore = 0.62f;
    b.hipX = 0.26f;
    b.hipY = -0.06f;
    b.thigh = 0.42f;
    b.shin = 0.42f;
    b.armOut = 14;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.44f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.44f, 0, 0});

    // ---- parts: torso masses blend (group 0); limbs are separate rocks (group 1, hard joins)
    a.part("hips", "pelvis", {-0.45f, -0.3f, -0.36f}, {0.45f, 0.22f, 0.36f}, [=](v3 p) { return hips(p, m); }, 0, 0.06f);
    a.part("belly", "spine", {-0.48f, -0.18f, -0.32f}, {0.48f, 0.42f, 0.42f}, [=](v3 p) { return belly(p, m); }, 0, 0.06f);
    a.part("torso", "chest", {-0.7f, -0.24f, -0.54f}, {0.7f, 0.76f, 0.5f}, [=](v3 p) { return torso(p, m); }, 0, 0.06f);
    a.part("head", "head", {-0.25f, -0.1f, -0.2f}, {0.25f, 0.34f, 0.34f}, [=](v3 p) { return head(p, m); }, 1);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("shoulder" + x, "pad" + x, {-0.48f, -0.24f, -0.48f}, {0.48f, 0.62f, 0.45f},
               [=](v3 p) { return shoulder(mir(p), m); }, 1);
        a.part("upperarm" + x, "arm" + x, {-0.25f, -0.62f, -0.25f}, {0.25f, 0.12f, 0.25f},
               [=](v3 p) { return upperArm(p, m); }, 1);
        a.part("forearm" + x, "fore" + x, {-0.32f, -0.68f, -0.32f}, {0.32f, 0.12f, 0.32f},
               [=](v3 p) { return forearm(p, m); }, 1);
        a.part("bracer" + x, "fore" + x, {-0.3f, -0.43f, -0.3f}, {0.3f, -0.23f, 0.3f}, [=](v3 p) { return bracer(mir(p), m); }, 1)
            .team = true;
        a.part("fist" + x, "hand" + x, {-0.4f, -0.52f, -0.32f}, {0.38f, 0.12f, 0.36f}, [=](v3 p) { return fist(mir(p), m); }, 1);
        a.part("thigh" + x, "thigh" + x, {-0.32f, -0.56f, -0.32f}, {0.32f, 0.16f, 0.32f}, [=](v3 p) { return thigh(p, m); }, 1);
        a.part("shin" + x, "shin" + x, {-0.28f, -0.54f, -0.28f}, {0.28f, 0.14f, 0.3f}, [=](v3 p) { return shin(p, m); }, 1);
        a.part("foot" + x, "foot" + x, {-0.28f, -0.22f, -0.26f}, {0.28f, 0.06f, 0.42f}, [=](v3 p) { return footPart(mir(p), m); }, 1);
    }

    // ---- rig: shoulder boulders ride the arms part of the way
    int arm_r = a.boneIndex("arm_r"), arm_l = a.boneIndex("arm_l");
    int pad_r = a.boneIndex("pad_r"), pad_l = a.boneIndex("pad_l");
    a.rig = [=](Pose& P) {
        for (auto [arm, pad] : {std::pair<int, int>{arm_r, pad_r}, {arm_l, pad_l}}) {
            v3 r = P.rot[arm];
            P.rot[pad] += v3(clampf(r.x * 0.4f, -55, 20), r.y * 0.3f, clampf(r.z * 0.45f, -20, 40));
        }
    };

    // ================================================================== animation
    // Hunched stance: chest pitched forward, head thrust out under the shoulder boulders, knees bent,
    // fists hanging low in front.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -crouch, 0);
        s.r("pelvis", 4, 0, 0);
        s.r("spine", 10 + breath, 0, 0);
        s.r("chest", 20 - breath * 2.5f, 0, 0);
        s.r("neck", -30 + breath, 0, 0);
        s.r("head", -10, 0, 0);
        s.rs("clav", 1, 0, 0, breath * 2.5f);
        s.rs("clav", -1, 0, 0, breath * 2.5f);
        foot(a, p, 1, {0.34f, GY, -0.1f}, 14, 0, 10);
        foot(a, p, -1, {-0.34f, GY, 0.1f}, -10, 0, 10);
        for (int side : {1, -1}) {
            s.rs("arm", side, -6 - breath * 2, 0, 2);
            s.rs("fore", side, -18 - breath * 3);
            s.rs("hand", side, 10, 0, 0);
        }
        p.glow = 1.f + 0.35f * breath;
        return p;
    };

    // idle: slow heavy breathing, the chest glow swells with it
    {
        Clip& c = a.clip("idle", 12, 8, true);
        c.keys = {{0.f, stance(0, 0)}, {0.5f, stance(0.025f, 1.f)}};
    }
    // run: lumbering gait, big body roll, fists swinging
    {
        Clip& c = a.clip("run", 12, 13, true);
        c.travel = {0, 0, 3.4f};
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = -0.06f + 0.06f * std::cos(4 * PI * (t - 0.3f));
            s.t("root", 0, bob, 0);
            s.r("pelvis", 6, -7 * sw, 4 * std::sin(2 * PI * t));
            s.r("spine", 16, 4 * sw, 0);
            s.r("chest", 18, 10 * sw, -5 * std::sin(2 * PI * t));
            s.r("neck", -30, -6 * sw, 0);
            s.r("head", -8, 0, 0);
            auto leg = [&](int side, float q) {
                float x = side * 0.3f;
                v3 ank;
                float pitch;
                if (q < 0.5f) {
                    float u = q / 0.5f;
                    ank = {x, GY + 0.04f * std::pow(u, 3.f), mixf(0.36f, -0.36f, u)};
                    pitch = mixf(-12, 25, u * u);
                } else {
                    float u = (q - 0.5f) / 0.5f;
                    ank = {x, GY + 0.04f + 0.26f * std::sin(u * PI) * (1.f - 0.2f * u), mixf(-0.36f, 0.36f, smoothstep(0.f, 1.f, u))};
                    pitch = mixf(30, -12, smoothstep(0.1f, 1.f, u));
                }
                // a pitched foot rolls onto its toe (or heel): lift the ankle so the rock sole stays on the ground
                ank.y += 0.0024f * std::max(0.f, pitch) + 0.001f * std::max(0.f, -pitch);
                foot(a, p, side, ank, side * 10.f, pitch, 10);
            };
            leg(1, t);
            leg(-1, std::fmod(t + 0.5f, 1.f));
            for (int side : {1, -1}) {
                float as = -side * sw;  // arms swing against the legs
                s.rs("arm", side, -22 + 30 * as, 0, 10);
                s.rs("fore", side, -40 + 12 * as);
                s.rs("hand", side, 10, 0, 0);
            }
            c.keys.push_back({t, p});
        }
    }
    // attack: both fists raised high together, then a two-fisted overhead slam into the ground
    {
        Clip& c = a.clip("attack", 14, 15, false, 8);
        Pose p0 = stance(0, 0);
        Pose wind = stance(-0.02f, 0);
        {
            Sym s{a, wind};
            s.t("root", 0, 0.02f, -0.08f);
            s.r("pelvis", -4, 0, 0);
            s.r("spine", -6, 0, 0);
            s.r("chest", -14, 0, 0);
            s.r("neck", -10, 0, 0);
            s.r("head", -14, 0, 0);
            for (int side : {1, -1}) {
                s.rs("arm", side, -160, 0, -16);
                s.rs("fore", side, -55);
                s.rs("hand", side, 25, 0, -10);
            }
        }
        Pose slam = stance(0.26f, 0);
        {
            Sym s{a, slam};
            s.t("root", 0, -0.14f, 0.16f);
            s.r("pelvis", 14, 0, 0);
            s.r("spine", 26, 0, 0);
            s.r("chest", 30, 0, 0);
            s.r("neck", -48, 0, 0);
            s.r("head", -14, 0, 0);
            for (int side : {1, -1}) {
                s.rs("arm", side, -50, 0, -14);
                s.rs("fore", side, -12);
                s.rs("hand", side, 30, 0, -6);
            }
            foot(a, slam, 1, {0.36f, GY, -0.12f}, 16, 0, 14);
            foot(a, slam, -1, {-0.36f, GY, 0.12f}, -12, 0, 14);
            slam.glow = 1.6f;
        }
        Pose settle = slam;
        Sym{a, settle}.t("root", 0, -0.12f, 0.14f).r("chest", 26, 0, 0);
        c.keys = {{0.f, p0},           {4.f / 13, wind, 0.5f},  {6.f / 13, wind, 1.f, 2.4f}, {8.f / 13, slam, 0.f, 1.f},
                  {10.f / 13, settle, 0.6f}, {1.f, p0, 1.f}};
    }
    // cast (Tremor): rear up on the left leg, arms spread, then stomp and pound the ground
    {
        Clip& c = a.clip("cast", 12, 15, false, 7);
        Pose p0 = stance(0, 0);
        Pose lift = stance(-0.04f, 0);
        {
            Sym s{a, lift};
            s.t("root", -0.1f, 0.06f, 0);
            s.r("pelvis", -2, 0, 8);
            s.r("spine", 2, 0, 4);
            s.r("chest", -8, 0, 4);
            s.r("neck", -18, 0, 0);
            foot(a, lift, 1, {0.34f, 0.62f, 0.12f}, 14, -10, 12);
            foot(a, lift, -1, {-0.3f, GY, 0.04f}, -10, 0, 8);
            for (int side : {1, -1}) {
                s.rs("arm", side, -70, 0, 52);
                s.rs("fore", side, -55);
                s.rs("hand", side, 10, 0, 0);
            }
            lift.glow = 1.4f;
        }
        Pose stomp = stance(0.22f, 0);
        {
            Sym s{a, stomp};
            s.t("root", 0.02f, -0.24f, 0.06f);
            s.r("pelvis", 12, 0, -2);
            s.r("spine", 22, 0, 0);
            s.r("chest", 24, 0, 0);
            s.r("neck", -44, 0, 0);
            foot(a, stomp, 1, {0.36f, GY, 0.16f}, 14, 0, 14);
            foot(a, stomp, -1, {-0.34f, GY, -0.04f}, -10, 0, 14);
            for (int side : {1, -1}) {
                s.rs("arm", side, -40, 0, 34);
                s.rs("fore", side, -18);
                s.rs("hand", side, 20, 0, 0);
            }
            stomp.glow = 2.f;
        }
        c.keys = {{0.f, p0}, {4.f / 11, lift, 0.6f}, {5.5f / 11, lift, 1.f, 2.f}, {7.f / 11, stomp, 0.f},
                  {9.f / 11, stomp, 1.f}, {1.f, p0, 0.8f}};
    }
    // death: staggers, drops to its knees, topples face down and breaks apart, the glow dying
    {
        Clip& c = a.clip("death", 14, 12, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, 0.0f, -0.08f);
            s.r("spine", 0, 8, 0);
            s.r("chest", -6, 12, 4);
            s.r("neck", -18, 0, 0);
            s.r("head", -20, 10, 0);
            s.rs("arm", 1, -40, 0, 40);
            s.rs("arm", -1, -20, 0, 30);
            hit.glow = 1.3f;
        }
        // the knees buckle first (feet still planted), so the legs never swing through the ground on the way down
        Pose buckle = stance(0.3f, 0);
        {
            Sym s{a, buckle};
            s.r("spine", 6, 6, 0);
            s.r("chest", 2, 8, 3);
            s.r("neck", -20, 0, 0);
            s.r("head", -6, 6, 0);
            s.rs("arm", 1, -36, 0, 30);
            s.rs("arm", -1, -26, 0, 24);
            buckle.glow = 1.f;
        }
        Pose kneel = a.pose();
        {
            Sym s{a, kneel};
            s.t("root", 0, -0.42f, 0.1f);
            s.r("pelvis", 10, 0, 0);
            s.r("spine", 20, 0, 0);
            s.r("chest", 26, 0, 0);
            s.r("neck", -18, 0, 0);
            s.r("head", 10, 0, 0);
            // knees on the ground, shins trailing behind (solved, so the in-betweens stay above ground)
            foot(a, kneel, 1, {0.3f, GY + 0.12f, -0.3f}, 8, 35, 6);
            foot(a, kneel, -1, {-0.3f, GY + 0.12f, -0.26f}, -8, 35, 6);
            for (int side : {1, -1}) {
                s.rs("arm", side, -50, 0, 26);  // fists planted on the ground to hold the body up
                s.rs("fore", side, -32);
                s.rs("hand", side, 30);
            }
            kneel.glow = 0.7f;
        }
        Pose down = kneel;
        {
            Sym s{a, down};
            s.t("root", 0, 0.3f, -0.55f);
            s.r("root", 84, 0, 0);
            s.r("pelvis", 0, 0, 0);
            s.r("spine", 4, 0, 0);
            s.r("chest", 4, 0, 6);
            s.r("neck", 30, 0, 0);
            s.r("head", 10, 60, 0);
            s.both("thigh", 0, 0, 6);
            s.both("shin", 20);
            s.both("foot", 10);
            for (int side : {1, -1}) {
                s.rs("arm", side, -192, 0, 22);  // arms flung forward past the head, resting on the ground
                s.rs("fore", side, -25);
                s.rs("hand", side, 20);
            }
            down.glow = 0.3f;
        }
        Pose rubble = down;
        {
            Sym s{a, rubble};
            s.t("root", 0, 0.42f, -0.55f);
            s.r("root", 90, 0, 0);
            // the body breaks: head rolls off, shoulder boulders and fists slump outward
            s.t("head", 0.16f, 0.06f, -0.04f);
            s.r("head", 20, 75, 25);
            s.t("pad_r", 0.1f, -0.06f, 0.05f);
            s.t("pad_l", -0.12f, -0.05f, 0.02f);
            s.rs("arm", 1, -186, 0, 32);
            s.rs("arm", -1, -196, 0, 16);
            s.t("hand_r", 0.04f, -0.03f, 0.05f);
            s.t("hand_l", -0.03f, -0.04f, 0.0f);
            s.r("chest", 6, 0, 10);
            rubble.glow = 0.f;
        }
        c.keys = {{0.f, p0},          {1.5f / 13, hit, 0.3f}, {3.f / 13, buckle, 0.5f}, {4.5f / 13, kneel, 0.4f, 1.3f}, {6.f / 13, kneel, 0.6f},
                  {8.5f / 13, down, 0.f, 1.8f}, {10.f / 13, rubble, 0.5f}, {1.f, rubble, 1.f}};
    }
}
}  // namespace
FORGE_ASSET("hero3", build);
