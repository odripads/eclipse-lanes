// Shared kit for the second roster (Kessa, Haldor, Yselle, Wenna): a feather vane, a robe tube that
// hangs from a limb, a weighted humanoid run cycle and a fall-to-the-side death. Each hero file
// keeps its own stance, attack and cast.
#pragma once
#include "kit.h"

namespace kitr {
using namespace kit;

// Ankle height of a planted foot.
constexpr float GY = 0.075f;

// A feather (feather space: quill from the origin along +Y to the tip at y = len; the vane lies
// in XY, `w` its half width, `th` its thickness, curling back toward -Z near the tip).
inline float feather(v3 p, float len, float w, float th = 0.008f) {
    float y = sat(p.y / len);
    // the vane is widest a third of the way up and comes to a rounded point
    float half = w * std::sqrt(std::max(0.f, std::sin(PI * std::pow(y, 0.75f)))) + 0.002f;
    float z = p.z + 0.18f * len * y * y;
    float d2 = std::max(std::fabs(p.x) - half, std::max(-p.y, p.y - len));
    float vane = extrude(d2, z, th) - 0.002f;
    float quill = capsule(v3(p.x, p.y, z), {0, -0.01f, 0}, {0, len * 0.92f, 0}, th * 0.8f);
    return std::min(vane, quill);
}

// A tube of cloth around a limb that hangs along -Y from y0 to y1, radius r0 at the top and r1 at
// the hem (a sleeve, a robe or a trouser leg). Open at the hem: `th` is the cloth thickness.
inline float hangTube(v3 p, float y0, float y1, float r0, float r1, float th, float zOff = 0.f) {
    float u = sat((y0 - p.y) / std::max(1e-4f, y0 - y1));
    float r = mixf(r0, r1, u);
    float ring = std::fabs(length(v2(p.x, p.z - zOff)) - r) - th;
    return std::max(ring, std::max(p.y - y0, y1 - p.y));
}

// Point a carried thing's bone (its length along +Y) along `dir` in model space, its X as close to
// `side` as the direction allows.
inline void aimY(const Asset& a, Pose& p, const std::string& bone, v3 dir, v3 side) {
    v3 y = normalize(dir);
    v3 x = side - y * dot(side, y);
    if (length2(x) < 1e-8f) x = std::fabs(y.x) < 0.9f ? v3(1, 0, 0) : v3(0, 0, 1);
    x = normalize(x);
    orient(a, p, bone, m3{x, y, cross(x, y)});
}

// A weighted run cycle for a humanoid: the legs by IK, the trunk counter-rotating, `arms` sets the
// arms (and anything carried) per key with t in 0..1 and sw = cos(2 pi t).
inline void runClip(Asset& a, float travel, float lean, const std::function<void(Pose&, float, float)>& arms) {
    Clip& c = a.clip("run", 12, 15, true);
    c.travel = {0, 0, travel};
    for (int i = 0; i < 8; i++) {
        float t = i / 8.f, sw = std::cos(2 * PI * t);
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.04f + 0.035f * std::cos(4 * PI * (t - 0.3f)), 0);
        s.r("pelvis", 5 + lean * 0.3f, -7 * sw, 3 * std::sin(2 * PI * t));
        s.r("spine", 9 + lean * 0.4f, 3 * sw, 0);
        s.r("chest", 8 + lean * 0.3f, 8 * sw, 0);
        s.r("head", -9 - lean * 0.7f, -5 * sw, 0);
        auto leg = [&](int side, float q) {
            v3 ank;
            float pitch;
            if (q < 0.5f) {
                float u = q * 2;
                ank = {side * 0.12f, GY + 0.035f * u * u * u, mixf(0.27f, -0.28f, u)};
                pitch = mixf(-15, 28, u * u);
            } else {
                float u = (q - 0.5f) * 2;
                ank = {side * 0.12f, GY + 0.04f + 0.2f * std::sin(u * PI), mixf(-0.28f, 0.27f, smoothstep(0, 1, u))};
                pitch = mixf(35, -15, smoothstep(0.1f, 1, u));
            }
            ank.y += 0.002f * std::max(0.f, pitch) + 0.0015f * std::max(0.f, -pitch);
            foot(a, p, side, ank, side * 7, pitch, 7);
        };
        leg(1, t);
        leg(-1, std::fmod(t + 0.5f, 1.f));
        arms(p, t, sw);
        c.keys.push_back({t, p});
    }
}

// Struck, sinking to the knees, then down on the side. `stand` is the hero's idle pose; `limp`
// relaxes whatever the hero carries in the fall.
inline void deathClip(Asset& a, const Pose& stand, const std::function<void(Pose&)>& limp = nullptr) {
    Clip& c = a.clip("death", 14, 13, false);
    Pose hit = stand, kneel = a.pose(), down = a.pose(), settle;
    Sym{a, hit}.t("root", 0, -0.03f, -0.02f).r("spine", -10, 8, 5).r("chest", -15, 12, 8).r("head", -25, 0, 10).rs("arm", 1, -45, 0, 40).rs("arm", -1, -50, 0, 45);
    Sym{a, kneel}.t("root", 0.05f, -0.34f, 0.08f).r("pelvis", 15, 0, 5).r("spine", 25).r("chest", 25).r("head", -15, 0, 10).both("arm", -35, 0, 25).both("fore", -30);
    foot(a, kneel, 1, {0.18f, GY + 0.09f, -0.25f}, 10, 30, 8);
    foot(a, kneel, -1, {-0.18f, GY + 0.09f, -0.2f}, -8, 30, 8);
    Sym{a, down}.t("root", 0.46f, 0.53f, 0.12f).r("root", 8, 0, 88).r("spine", 12).r("chest", 10).r("head", 15, 25, 0).rs("arm", 1, -50, 0, 20).rs("fore", 1, -20).rs("arm", -1, -30, 0, -20).rs("thigh", 1, -45).rs("shin", 1, 55).rs("thigh", -1, -15).rs("shin", -1, 25);
    if (limp) {
        limp(kneel);
        limp(down);
    }
    settle = down;
    Sym{a, settle}.t("root", 0.46f, 0.51f, 0.12f).r("root", 8, 0, 91);
    c.keys = {{0, stand}, {2.f / 13, hit, 0.4f}, {5.f / 13, kneel, 0.4f, 1.4f}, {9.f / 13, down, 0, 1.5f}, {10.5f / 13, settle, 0.5f}, {1, down, 1}};
}

}  // namespace kitr
