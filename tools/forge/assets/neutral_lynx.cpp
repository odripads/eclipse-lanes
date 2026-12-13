// neutral_lynx - Ridge Lynx. A long, lean mountain cat with high shoulder blades,
// painted tabby stripes, black ear tufts, a ringed tail and large rough paws.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int fur, cream, stripe, dark, nose, eye, claw, team;
};
constexpr float GY = 0.16f;

D fur(float d, v3 p, const Mats& m, uint32_t seed, bool stripes = true) {
    D r{d, m.fur};
    if (p.y < -0.095f) r.m = m.cream;
    float wave = sin(p.z * 22.f + fabs(p.x) * 31.f + 2.6f * sin(p.y * 9.f + seed) + 0.8f * sin(p.z * 8.f));
    if (stripes && p.y > -0.09f && wave > 0.72f && fbm(p * 9.f, 2, seed + 5u) > -0.28f) r.m = m.stripe;
    if (fbm(p * 32.f, 2, seed) > 0.46f && r.m == m.fur) r.m = m.cream;
    return r;
}

D body(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, 0.005f, -0.14f), {0.235f, 0.21f, 0.47f});
    d = smin(d, ellipsoid(p - v3(0, 0.025f, 0.12f), {0.25f, 0.20f, 0.26f}), 0.08f);
    v3 q = mirrorX(p);
    d = smin(d, ellipsoid(q - v3(0.15f, 0.065f, 0.12f), {0.105f, 0.125f, 0.19f}), 0.055f);
    return fur(d, p, m, 11u);
}
D abdomen(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.025f, 0), {0.19f, 0.175f, 0.38f});
    return fur(d, p, m, 17u);
}
D haunch(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0, -0.02f), {0.23f, 0.215f, 0.29f});
    d = smin(d, ellipsoid(q - v3(0.17f, -0.035f, -0.04f), {0.12f, 0.19f, 0.21f}), 0.055f);
    return fur(d, p, m, 23u);
}
D neck(v3 p, const Mats& m) {
    float d = rcone(p, {0, -0.07f, -0.10f}, {0, 0.035f, 0.16f}, 0.145f, 0.115f);
    D r = fur(d, p, m, 29u, false);
    if (p.y < -0.07f && p.z > 0.02f) r.m = m.cream;
    return r;
}
D head(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float skull = ellipsoid(p - v3(0, 0.025f, 0.025f), {0.143f, 0.118f, 0.155f});
    float cheeks = ellipsoid(q - v3(0.087f, -0.035f, 0.105f), {0.075f, 0.075f, 0.10f});
    float muzzle = ellipsoid(q - v3(0.048f, -0.055f, 0.20f), {0.067f, 0.045f, 0.083f});
    float d = smin(smin(skull, cheeks, 0.035f), muzzle, 0.025f);
    d = smin(d, capsule(q, {0.025f, 0.065f, 0.13f}, {0.11f, 0.055f, 0.095f}, 0.022f), 0.018f);
    D r = fur(d, p, m, 31u, false);
    if (p.y < -0.025f && p.z > 0.09f) r.m = m.cream;
    static const v2 ear[] = {{0.058f, 0.07f}, {0.158f, 0.075f}, {0.145f, 0.265f}, {0.092f, 0.19f}};
    float e2 = poly2(v2(q.x, q.y), ear, 4);
    float ed = extrude(e2 + 0.003f, q.z + 0.025f + q.x * 0.15f, 0.021f) - 0.003f;
    D er{ed, m.fur};
    if (e2 < -0.015f && q.z > -0.03f) er.m = m.cream;
    if (q.y > 0.20f) er.m = m.dark;
    r = U(r, er);
    r = U(r, rcone(q, {0.144f, 0.245f, -0.045f}, {0.162f, 0.335f, -0.065f}, 0.014f, 0.0015f), m.dark);
    r = Carve(r, ellipsoid(q - v3(0.083f, 0.035f, 0.148f), {0.031f, 0.019f, 0.025f}), m.dark);
    r = U(r, ellipsoid(q - v3(0.083f, 0.035f, 0.153f), {0.018f, 0.010f, 0.012f}), m.eye);
    r = U(r, ellipsoid(p - v3(0, -0.035f, 0.275f), {0.036f, 0.022f, 0.022f}), m.nose);
    r = Carve(r, capsule(q, {0.008f, -0.083f, 0.246f}, {0.07f, -0.075f, 0.225f}, 0.005f), m.dark);
    float tear = capsule(q, {0.092f, 0.015f, 0.156f}, {0.112f, -0.045f, 0.17f}, 0.006f);
    r = Paint(r, tear, m.stripe);
    return r;
}
D leg(v3 p, float L, float r, const Mats& m, uint32_t seed, bool hind) {
    float d = rcone3(p, {0, 0.02f, 0}, {0, -L * 0.38f, hind ? 0.045f : -0.01f}, {0, -L, 0}, r * 0.9f, r, r * 0.52f, 0.025f);
    if (hind) d = smin(d, ellipsoid(p - v3(0, -L * 0.24f, -0.015f), {r * 1.25f, L * 0.33f, r * 1.35f}), 0.04f);
    return fur(d, p, m, seed, false);
}
D paw(v3 p, const Mats& m) {
    float d = ellipsoid(p - v3(0, -0.09f, 0.045f), {0.077f, 0.07f, 0.105f});
    for (int i = 0; i < 3; i++) {
        float x = -0.047f + 0.047f * i;
        d = smin(d, ellipsoid(p - v3(x, -0.112f, 0.125f), {0.032f, 0.041f, 0.055f}), 0.018f);
    }
    d = std::max(d, -(p.y + GY));
    D r{d, m.cream};
    for (int i = 0; i < 3; i++) {
        float x = -0.047f + 0.047f * i;
        r = U(r, rcone(p, {x, -0.115f, 0.165f}, {x, -0.13f, 0.187f}, 0.0045f, 0.0008f), m.claw);
    }
    return r;
}
D tail(v3 p, float len, float r0, float r1, const Mats& m, int seg) {
    float d = rcone3(p, {0, 0, 0}, {0, 0.035f, -len * 0.5f}, {0, 0.02f, -len}, r0, (r0 + r1) * 0.52f, r1, 0.025f);
    D r{d, m.fur};
    float band = sin((-p.z + seg * 0.07f) * 42.f);
    if (band > 0.05f || seg == 2) r.m = m.stripe;
    return r;
}
D teamCharm(v3 p, const Mats& m) {
    float d = rbox(rot(p - v3(0, -0.125f, 0.095f), v3(12, 0, 0)), {0.018f, 0.032f, 0.005f}, 0.004f);
    return {d, m.team};
}
}

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 48;
    a.anchor = {96, 132};
    a.worldHeight = 61;
    a.lineDepth = 0.055f;
    a.modelHeight = 1.42f;
    a.triBudget = 4000;
    a.texSize = 1024;
    a.meshVoxel = 0.0035f;
    a.meshErr = 0.05f;
    a.aoRadius = 0.10f;
    a.teamColor = rgb(0xa28a64);

    Mats m;
    Material f = skin(rgb(0xa17648), rgb(0x694b30));
    f.vary = 0.34f;
    f.varyScale = 11;
    f.grain = 0.11f;
    f.grainScale = 150;
    f.spec = 0.06f;
    f.top = rgb(0xb28a53);
    f.topAmt = 0.14f;
    m.fur = a.mat(f);
    Material cr = skin(rgb(0xb29a72), rgb(0x7a684c));
    cr.grain = 0.09f;
    cr.grainScale = 160;
    cr.spec = 0.05f;
    m.cream = a.mat(cr);
    m.stripe = a.mat(skin(rgb(0x4b3526), rgb(0x30271f)));
    m.dark = a.mat(flat(rgb(0x171a17)));
    m.nose = a.mat(leather(rgb(0x4b2d27)));
    m.eye = a.mat(glow(rgb(0xc6d65a), 0.9f, 0.25f, true));
    m.claw = a.mat(skin(rgb(0xb9aa89), rgb(0x746b56)));
    Material tm = cloth(rgb(0xd0d0d0), rgb(0x929292));
    tm.team = true;
    m.team = a.mat(tm);

    a.bone("root", "", {0, 0, 0});
    a.bone("pelvis", "root", {0, 0.93f, -0.50f});
    a.bone("spine", "pelvis", {0, 0.015f, 0.45f});
    a.bone("chest", "spine", {0, 0.015f, 0.45f});
    a.bone("neck", "chest", {0, 0.12f, 0.30f});
    a.bone("head", "neck", {0, 0.04f, 0.18f});
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.bone("fl_up" + x, "chest", {s * 0.20f, -0.04f, 0.08f});
        a.bone("fl_lo" + x, "fl_up" + x, {0, -0.32f, 0});
        a.bone("fl_paw" + x, "fl_lo" + x, {0, -0.44f, 0});
        a.bone("hd_up" + x, "pelvis", {s * 0.21f, -0.02f, -0.04f});
        a.bone("hd_lo" + x, "hd_up" + x, {0, -0.33f, 0});
        a.bone("hd_paw" + x, "hd_lo" + x, {0, -0.42f, 0});
    }
    a.bone("tail0", "pelvis", {0, 0.05f, -0.20f});
    a.bone("tail1", "tail0", {0, 0.02f, -0.29f});
    a.bone("tail2", "tail1", {0, 0.02f, -0.27f});

    a.part("haunch", "pelvis", {-0.32f, -0.25f, -0.36f}, {0.32f, 0.25f, 0.31f}, [=](v3 p) { return haunch(p, m); }, 0, 0.06f);
    a.part("abdomen", "spine", {-0.23f, -0.23f, -0.41f}, {0.23f, 0.19f, 0.41f}, [=](v3 p) { return abdomen(p, m); }, 0, 0.06f);
    a.part("chest", "chest", {-0.36f, -0.31f, -0.68f}, {0.36f, 0.36f, 0.44f}, [=](v3 p) { return body(p, m); }, 0, 0.06f);
    a.part("neck", "neck", {-0.18f, -0.23f, -0.26f}, {0.18f, 0.19f, 0.31f}, [=](v3 p) { return neck(p, m); }, 0, 0.035f);
    a.part("head", "head", {-0.19f, -0.15f, -0.17f}, {0.19f, 0.36f, 0.32f}, [=](v3 p) { return head(p, m); }, 1);
    a.part("team_charm", "neck", {-0.03f, -0.18f, 0.07f}, {0.03f, -0.07f, 0.13f}, [=](v3 p) { return teamCharm(p, m); }, 2).team = true;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("fl_up" + x, "fl_up" + x, {-0.09f, -0.37f, -0.10f}, {0.09f, 0.10f, 0.10f}, [=](v3 p) { return leg(mir(p), 0.32f, 0.068f, m, s > 0 ? 41u : 43u, false); }, 0, 0.025f);
        a.part("fl_lo" + x, "fl_lo" + x, {-0.06f, -0.48f, -0.06f}, {0.06f, 0.07f, 0.07f}, [=](v3 p) { return leg(mir(p), 0.44f, 0.047f, m, s > 0 ? 47u : 49u, false); }, 0, 0.02f);
        a.part("fl_paw" + x, "fl_paw" + x, {-0.09f, -0.17f, -0.08f}, {0.09f, 0.02f, 0.20f}, [=](v3 p) { return paw(mir(p), m); }, 1);
        a.part("hd_up" + x, "hd_up" + x, {-0.16f, -0.42f, -0.18f}, {0.16f, 0.14f, 0.18f}, [=](v3 p) { return leg(mir(p), 0.33f, 0.092f, m, s > 0 ? 53u : 59u, true); }, 0, 0.03f);
        a.part("hd_lo" + x, "hd_lo" + x, {-0.06f, -0.46f, -0.07f}, {0.06f, 0.07f, 0.07f}, [=](v3 p) { return leg(mir(p), 0.42f, 0.044f, m, s > 0 ? 61u : 67u, false); }, 0, 0.02f);
        a.part("hd_paw" + x, "hd_paw" + x, {-0.09f, -0.17f, -0.08f}, {0.09f, 0.02f, 0.20f}, [=](v3 p) { return paw(mir(p), m); }, 1);
    }
    a.part("tail0", "tail0", {-0.13f, -0.13f, -0.38f}, {0.13f, 0.18f, 0.12f}, [=](v3 p) { return tail(p, 0.29f, 0.072f, 0.061f, m, 0); }, 1);
    a.part("tail1", "tail1", {-0.12f, -0.12f, -0.36f}, {0.12f, 0.17f, 0.12f}, [=](v3 p) { return tail(p, 0.27f, 0.061f, 0.047f, m, 1); }, 1);
    a.part("tail2", "tail2", {-0.07f, -0.07f, -0.30f}, {0.07f, 0.13f, 0.07f}, [=](v3 p) { return tail(p, 0.26f, 0.047f, 0.025f, m, 2); }, 1);

    auto legAt = [&](Pose& p, const std::string& prefix, int side, v3 target, float pitch, bool hind) {
        std::string x = side > 0 ? "_r" : "_l";
        ik(a, p, prefix + "_up" + x, prefix + "_lo" + x, prefix + "_paw" + x, target, hind ? 1 : -1, {1, 0, 0});
        orient(a, p, prefix + "_paw" + x, rotX(pitch));
    };
    auto stance = [&](float crouch, float breath, float phase) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0.015f * sin(phase * 2 * PI), -crouch, 0);
        s.r("pelvis", 2 + breath, 0, 1.5f * sin(phase * 2 * PI));
        s.r("spine", -1 - breath * 0.5f, 0, 0);
        s.r("chest", 2 + breath, 3 * sin(phase * 2 * PI), 0);
        s.r("neck", -3 - breath, -4 * sin(phase * 2 * PI), 0);
        s.r("head", -2 + breath * 2, 7 * sin(phase * 2 * PI), 0);
        for (int side : {1, -1}) {
            legAt(p, "fl", side, {side * 0.20f, GY, 0.50f + (side > 0 ? 0.07f : -0.03f)}, 0, false);
            legAt(p, "hd", side, {side * 0.21f, GY, -0.56f + (side < 0 ? 0.05f : -0.02f)}, 0, true);
        }
        s.r("tail0", -18 + 5 * breath, 12 * sin(phase * 2 * PI), 0);
        s.r("tail1", 12, 18 * sin(phase * 2 * PI - 0.7f), 0);
        s.r("tail2", 16, 22 * sin(phase * 2 * PI - 1.4f), 0);
        p.glow = 0.8f + 0.2f * breath;
        return p;
    };
    {
        Clip& c = a.clip("idle", 16, 10, true);
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = stance(0.035f + 0.008f * sin(t * 2 * PI), 0.5f + 0.5f * sin(t * 2 * PI), t);
            if (i == 3 || i == 4) {
                float u = (t - 0.375f) * 8.f;
                legAt(p, "fl", 1, {0.20f, GY + 0.09f * sin(u * PI), 0.60f + 0.08f * u}, -12, false);
            }
            c.keys.push_back({t, p});
        }
    }
    {
        Clip& c = a.clip("run", 14, 16, true);
        c.travel = {0, 0, 4.6f};
        auto gait = [&](Pose& p, const std::string& prefix, int side, float q, float baseZ, bool hind) {
            v3 at;
            float pitch = 0;
            if (q < 0.44f) {
                float u = q / 0.44f;
                at = {side * (hind ? 0.21f : 0.20f), GY + 0.025f * u * u * u, baseZ + mixf(0.34f, -0.34f, u)};
                pitch = mixf(-12, 24, u * u);
            } else {
                float u = (q - 0.44f) / 0.56f;
                at = {side * (hind ? 0.21f : 0.20f), GY + 0.04f + 0.25f * sin(u * PI), baseZ + mixf(-0.34f, 0.34f, smoothstep(0, 1, u))};
                pitch = mixf(28, -12, smoothstep(0.1f, 1, u));
            }
            at.y += 0.0015f * std::max(0.f, pitch) + 0.0008f * std::max(0.f, -pitch);
            legAt(p, prefix, side, at, pitch, hind);
        };
        for (int i = 0; i < 10; i++) {
            float t = i / 10.f;
            Pose p = a.pose();
            Sym s{a, p};
            float wave = sin(2 * PI * t);
            float bob = -0.025f + 0.065f * cos(4 * PI * (t - 0.22f));
            s.t("root", 0, bob, 0);
            s.r("pelvis", 5 * wave, 0, 0);
            s.r("spine", -8 * wave, 0, 0);
            s.r("chest", 5 * wave, 0, 0);
            s.r("neck", -4 - 3 * wave, 0, 0);
            s.r("head", 2 + 3 * wave, 0, 0);
            for (int side : {1, -1}) {
                gait(p, "fl", side, fmod(t + (side > 0 ? 0.f : 0.04f), 1.f), 0.50f, false);
                gait(p, "hd", side, fmod(t + 0.45f + (side > 0 ? 0.04f : 0.f), 1.f), -0.56f, true);
            }
            s.r("tail0", -28 + 12 * wave, 5 * wave, 0);
            s.r("tail1", 15 + 10 * wave, 8 * wave, 0);
            s.r("tail2", 18 + 12 * wave, 10 * wave, 0);
            c.keys.push_back({t, p});
        }
    }
    {
        Clip& c = a.clip("attack", 18, 18, false, 10);
        Pose p0 = stance(0.025f, 0, 0);
        Pose crouch = stance(0.15f, 0, 0);
        {
            Sym s{a, crouch};
            s.t("root", 0, -0.15f, -0.18f).r("chest", 12, 0, 0).r("neck", -12, 0, 0).r("head", -8, 0, 0);
            legAt(crouch, "fl", 1, {0.20f, GY, 0.34f}, 0, false);
            legAt(crouch, "fl", -1, {-0.20f, GY, 0.31f}, 0, false);
        }
        Pose launch = stance(-0.06f, 0, 0);
        {
            Sym s{a, launch};
            s.t("root", 0, 0.25f, 0.24f).r("pelvis", -14, 0, 0).r("spine", -16, 0, 0).r("chest", -12, 0, 0);
            legAt(launch, "fl", 1, {0.23f, 1.02f, 1.12f}, -48, false);
            legAt(launch, "fl", -1, {-0.22f, 0.76f, 0.98f}, -32, false);
            legAt(launch, "hd", 1, {0.21f, 0.48f, -0.64f}, 38, true);
            legAt(launch, "hd", -1, {-0.21f, 0.46f, -0.68f}, 38, true);
        }
        Pose rake = stance(0.02f, 0, 0);
        {
            Sym s{a, rake};
            s.t("root", 0, -0.03f, 0.30f).r("chest", 16, -8, 0).r("neck", -12, 0, 0).r("head", 8, 0, 0);
            legAt(rake, "fl", 1, {0.23f, GY + 0.075f, 1.10f}, 20, false);
            legAt(rake, "fl", -1, {-0.21f, 0.42f, 0.77f}, -20, false);
            legAt(rake, "hd", 1, {0.21f, GY, -0.40f}, 0, true);
            legAt(rake, "hd", -1, {-0.21f, GY, -0.46f}, 0, true);
            rake.glow = 1.5f;
        }
        Pose recover = stance(0.055f, 0, 0);
        Sym{a, recover}.t("root", 0, -0.055f, 0.12f);
        c.keys = {{0, p0}, {5.f / 17, crouch, 0.6f}, {7.f / 17, crouch, 1, 2.2f}, {9.f / 17, launch, 0.2f, 2.2f}, {10.f / 17, rake, 0}, {12.f / 17, rake, 0.5f}, {14.f / 17, recover, 0.5f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("cast", 14, 14, false, 7);
        Pose p0 = stance(0.025f, 0, 0);
        Pose gather = stance(0.11f, 0, 0);
        Sym{a, gather}.r("head", 12, 0, 0).r("tail0", -35, -25, 0);
        Pose yowl = stance(-0.03f, 1, 0);
        {
            Sym s{a, yowl};
            s.r("chest", -8, 0, 0).r("neck", 20, 0, 0).r("head", 30, 0, 0).r("tail0", -45, 35, 0).r("tail1", 25, 30, 0);
            legAt(yowl, "fl", 1, {0.20f, GY, 0.61f}, 0, false);
            yowl.glow = 2.f;
        }
        c.keys = {{0, p0}, {4.f / 13, gather, 0.7f, 1.6f}, {7.f / 13, yowl, 0}, {10.f / 13, yowl, 0.5f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("death", 16, 12, false);
        Pose p0 = stance(0.025f, 0, 0);
        Pose hit = stance(0.07f, 0, 0);
        Sym{a, hit}.r("chest", -5, 0, -10).r("head", -18, 0, -14).r("tail0", -25, -35, 0);
        Pose buckle = stance(0.25f, 0, 0);
        {
            Sym s{a, buckle};
            s.r("pelvis", 8, 0, 14).r("chest", 10, 0, 18).r("head", 0, 0, 20);
            legAt(buckle, "fl", 1, {0.26f, 0.20f, 0.32f}, 45, false);
            legAt(buckle, "fl", -1, {-0.21f, GY, 0.48f}, 0, false);
            legAt(buckle, "hd", 1, {0.27f, 0.20f, -0.40f}, 40, true);
            legAt(buckle, "hd", -1, {-0.21f, GY, -0.54f}, 0, true);
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", 0.12f, 0, 0).r("root", 0, 0, 78).r("pelvis", 0, 0, 5).r("spine", 3, 0, 0).r("chest", 5, 0, 0).r("head", 12, 20, 10);
            settle(a, down, {{"pelvis", 0.24f}, {"chest", 0.25f}, {"head", 0.16f}});
            s.both("fl_up", -18, 0, 8).both("fl_lo", 48).both("fl_paw", -18);
            s.both("hd_up", 22, 0, 8).both("hd_lo", -42).both("hd_paw", 16);
            orient(a, down, "tail0", rotY(-35));
            orient(a, down, "tail1", rotY(-15));
            orient(a, down, "tail2", rotY(15));
            settle(a, down, {{"pelvis", 0.23f}, {"chest", 0.24f}, {"fl_lo_r", 0.12f}, {"fl_lo_l", 0.12f},
                             {"hd_lo_r", 0.12f}, {"hd_lo_l", 0.12f}, {"fl_paw_r", 0.16f}, {"fl_paw_l", 0.16f},
                             {"hd_paw_r", 0.16f}, {"hd_paw_l", 0.16f}, {"tail2", 0.06f}});
            down.pos[a.boneIndex("root")].y -= 0.05f;
            down.glow = 0.1f;
        }
        Pose tip = kit::lerp(buckle, down, 0.52f);
        settle(a, tip, {{"fl_lo_r", 0.13f}, {"fl_lo_l", 0.13f}, {"hd_lo_r", 0.13f}, {"hd_lo_l", 0.13f},
                         {"fl_paw_r", 0.17f}, {"fl_paw_l", 0.17f}, {"hd_paw_r", 0.17f}, {"hd_paw_l", 0.17f}, {"tail2", 0.06f}});
        Pose settleP = down;
        Sym{a, settleP}.r("head", 16, 25, 14).r("tail2", 0, 55, 0);
        c.keys = {{0, p0}, {2.f / 15, hit, 0.4f}, {5.f / 15, buckle, 0.4f, 1.3f}, {7.f / 15, tip, 0.2f, 1.4f}, {9.f / 15, down, 0, 1.5f}, {11.f / 15, settleP, 0.5f}, {1, down, 1}};
    }
}
FORGE_ASSET("neutral_lynx", build);
