// Shared kit for the robed casters (hero2 Aethra, hero5 Pyra, hero8 Morwen, creep_dawn_ranged):
//   - Flare: a conical cloth shell (robe skirt, cape, mantle) split into overlapping panels, each on a
//     spring bone, plus a rig helper that lets the thighs push the skirt panels out;
//   - sleeves, hands (fist, relaxed, bony), a staff shaft, a brimmed hat, a cowl, a face, slippers;
//   - pose helpers: grip a shaft with either hand by IK, the robed run cycle.
// Conventions are the forge's: +X = the character's right, +Y up, +Z forward; limbs hang along -Y.
#pragma once
#include <cstdio>
#include <cstdlib>
#include <functional>
#include <string>
#include <vector>

#include "kit.h"

namespace casters {
using namespace kit;

// ------------------------------------------------------------------ materials
// Robe cloth: soft wrap, low spec, strong low-frequency variation so big panels do not read as plastic.
inline Material robe(v3 c, v3 c2 = v3(-1.f)) {
    Material m = cloth(c, c2);
    m.vary = 0.5f;
    m.varyScale = 4.5f;
    m.grain = 0.07f;
    m.grainScale = 110;
    m.edge = 0.12f;
    return m;
}
inline Material gold(v3 c = rgb(0xc8963c)) { return metal(c, 26, 0.9f, 0.5f); }
inline Material skinTone(v3 c, v3 c2 = v3(-1.f)) {
    Material m = skin(c, c2);
    m.vary = 0.25f;
    m.varyScale = 9;
    return m;
}

// ------------------------------------------------------------------ flare: spring-panel cloth
// A conical cloth shell around a vertical axis, hanging from `parent`. Each panel covers the angles
// at[i] +- half (degrees; 0 = front, +90 = the character's right, 180 = back), overlaps its neighbours,
// and swings on its own spring bone pivoting at the top edge. Odd panels sit `layer` further out so
// the overlaps never z-fight; the overlap reads as a seam between cloth panels.
struct Flare {
    std::string name = "skirt";  // bone and part prefix (name0, name1, ...)
    std::string parent = "pelvis";
    v3 c{0, 0, 0};           // axis point at the top of the panels (parent space)
    float len = 0.9f;        // top to hem
    float r0 = 0.17f, r1 = 0.34f;  // x radius at the top and at the hem
    float depth = 0.88f;     // z radius / x radius
    float flare = 1.2f;      // radius profile exponent (>1 bell, <1 A-line)
    float th = 0.0075f;      // half thickness of the cloth
    int folds = 16;          // vertical folds per full turn
    float foldAmp = 0.012f;  // fold depth at the hem (fades out toward the top)
    float foldPhase = 0;
    std::vector<float> at = {0, 60, 120, 180, 240, 300};
    float half = 40;         // half width of a panel (degrees)
    float layer = 0.006f;    // odd panels sit this much further out
    float trim = 0;          // height of the hem band (material `hem`)
    std::function<float(float ang)> hemRise;  // the hem is raised by this (m) at angle ang (rad)
    // material override: angle (rad), height above the hem (m), inner face?, default material
    std::function<int(float ang, float above, float y, bool inner, int m)> paint;
    int outer = 0, lining = 0, hem = 0;
    bool team = false;
    float stiff = 60, damp = 6, grav = 4, drag = 1.6f, maxAngle = 50;
    float voxel = 0;
};

inline float wrapPi(float a) {
    while (a > PI) a -= 2 * PI;
    while (a < -PI) a += 2 * PI;
    return a;
}

// The panel field, evaluated in the parent's space.
inline D flareField(v3 q, const Flare& F, int i) {
    float ac = F.at[i] * DEG;
    v3 c = q - F.c;
    v2 e{c.x, c.z / F.depth};
    float rho = length(e);
    float ang = std::atan2(e.x, e.y);
    float us = sat(-c.y / F.len);
    float R = F.r0 + (F.r1 - F.r0) * std::pow(us, F.flare) + (i & 1) * F.layer;
    R += F.foldAmp * std::pow(us, 1.3f) * std::sin(F.folds * ang + F.foldPhase);
    float shell = std::fabs(rho - R) - F.th;
    float side = (std::fabs(wrapPi(ang - ac)) - F.half * DEG) * std::max(rho, 0.05f);
    float hemY = -F.len + (F.hemRise ? F.hemRise(ang) : 0.f);
    float d = std::max(std::max(shell, side), std::max(hemY - c.y, c.y));
    bool inner = rho < R;
    int m = inner ? F.lining : F.outer;
    float above = c.y - hemY;
    if (F.trim > 0 && above < F.trim && !inner) m = F.hem;
    if (F.paint) m = F.paint(ang, above, c.y, inner, m);
    return {d * 0.8f, m};
}

// Adds the panel bones and parts; returns the bone indices.
inline std::vector<int> addFlare(Asset& a, const Flare& F) {
    std::vector<int> out;
    for (size_t i = 0; i < F.at.size(); i++) {
        float ac = F.at[i] * DEG;
        v3 piv = F.c + v3(F.r0 * std::sin(ac), 0, F.r0 * F.depth * std::cos(ac));
        std::string bn = F.name + std::to_string(i);
        int b = a.bone(bn, F.parent, piv, {0, F.at[i], 0});
        m3 R = rotY(F.at[i]), Rt = transpose(R);
        {
            Bone& B = a.bones[b];
            v3 hem = F.c + v3(F.r1 * std::sin(ac), -F.len, F.r1 * F.depth * std::cos(ac));
            B.dyn = true;
            B.tip = Rt * (hem - piv);
            B.stiff = F.stiff;
            B.damp = F.damp;
            B.grav = F.grav;
            B.drag = F.drag;
            B.maxAngle = F.maxAngle;
        }
        v3 lo(1e9f), hi(-1e9f);
        for (int iu = 0; iu <= 10; iu++)
            for (int ia = 0; ia <= 10; ia++)
                for (int s = -1; s <= 1; s += 2) {
                    float u = iu / 10.f, an = ac + (ia / 5.f - 1.f) * F.half * DEG;
                    float r = F.r0 + (F.r1 - F.r0) * std::pow(u, F.flare) + F.layer + s * (F.foldAmp + F.th + 0.012f);
                    v3 q = F.c + v3(r * std::sin(an), -F.len * u, r * F.depth * std::cos(an));
                    v3 l = Rt * (q - piv);
                    lo = vmin(lo, l);
                    hi = vmax(hi, l);
                }
        lo -= v3(0.02f);
        hi += v3(0.02f);
        int idx = (int)i;
        Part& P = a.part(bn, bn, lo, hi, [F, idx, R, piv](v3 p) { return flareField(R * p + piv, F, idx); }, 1);
        P.team = F.team;
        if (F.voxel > 0) P.voxel = F.voxel;
        out.push_back(b);
    }
    return out;
}

// Skirt collision rig: knees, shins and feet push the skirt panels out exactly as far as they need to
// clear them (plus a margin), and each panel shares part of its push with its neighbours so the seams
// stay closed. Panels that nothing touches hang as keyed. Call apply() from the asset's rig hook.
struct SkirtCollide {
    struct Pt {
        int bone;
        v3 off;
        float r;
    };
    const Asset* a = nullptr;
    Flare F;
    std::vector<int> bones;
    int parent = -1;
    std::vector<Pt> pts;
    float margin = 0.01f;
    float share = 0.55f;
    float maxPush = 32.f;
    // probes for a robed humanoid whose thighs and knees are hidden (not modelled): the lower shin,
    // ankle, heel and toe on both legs. shinTop: where the modelled shin starts (shin space, < 0).
    void legs(const Asset& A, float shinTop = -0.2f) {
        a = &A;
        for (const char* s : {"_r", "_l"}) {
            pts.push_back({A.boneIndex(std::string("shin") + s), {0, shinTop, 0.0f}, 0.045f});
            pts.push_back({A.boneIndex(std::string("shin") + s), {0, shinTop * 0.5f - 0.17f, 0.0f}, 0.042f});
            pts.push_back({A.boneIndex(std::string("foot") + s), {0, -0.02f, 0}, 0.048f});
            pts.push_back({A.boneIndex(std::string("foot") + s), {0, -0.06f, -0.05f}, 0.045f});
            pts.push_back({A.boneIndex(std::string("foot") + s), {0, -0.05f, 0.17f}, 0.04f});
        }
    }
    void apply(Pose& P) const {
        Xf inv = fk(*a, P, parent).inverse();
        std::vector<v3> q(pts.size());
        for (size_t k = 0; k < pts.size(); k++) q[k] = inv(fk(*a, P, pts[k].bone)(pts[k].off));
        size_t n = bones.size();
        std::vector<float> need(n, 0.f);
        for (size_t i = 0; i < n; i++) {
            float ac = F.at[i] * DEG;
            for (size_t k = 0; k < pts.size(); k++) {
                v3 c = q[k] - F.c;
                float dy = -c.y;
                if (dy < 0.06f) continue;
                float ang = std::atan2(c.x, c.z / F.depth);
                if (std::fabs(wrapPi(ang - ac)) > (F.half + 12.f) * DEG) continue;
                float u = sat(dy / F.len);
                float R = F.r0 + (F.r1 - F.r0) * std::pow(u, F.flare) - F.th - F.foldAmp;
                float rho = length(v2(c.x, c.z / F.depth)) + pts[k].r + margin;
                if (rho > R) need[i] = std::max(need[i], std::atan2(rho - R, dy) / DEG);
            }
        }
        for (size_t i = 0; i < n; i++) {
            float m = need[i];
            m = std::max(m, share * need[(i + 1) % n]);
            m = std::max(m, share * need[(i + n - 1) % n]);
            P.rot[bones[i]].x -= std::min(m, maxPush);
        }
    }
};

// ------------------------------------------------------------------ sleeves (arm / forearm space, right side)
// Fitted upper sleeve with a soft puff at the shoulder.
inline float upperSleeve(v3 p, float len, float r0, float r1, float puff = 0.012f) {
    float d = rcone(p, {0, 0.02f, 0}, {0, -len, 0}, r0, r1);
    return smin(d, ellipsoid(p - v3(0.006f, -0.03f, 0), {r0 + puff, 0.07f, r0 + puff * 0.8f}), 0.03f);
}
// Bell sleeve: flares from the elbow to an open cuff `over` beyond the wrist; hollow inside.
// Returns the distance; `inner` is set when the point is on the inside surface.
inline float bellSleeve(v3 p, float len, float r0, float r1, float th, float over, bool* inner = nullptr,
                        float droop = 0.f) {
    // droop: the cuff opening sags toward -Z (the underside of a raised forearm hangs open)
    float y1 = -len - over;
    float t = sat(-p.y / (-y1));
    v3 q = p + v3(0, 0, droop * t * t);
    float r = mixf(r0, r1, t * t * 0.85f + t * 0.15f);
    float rho = length(v2(q.x, q.z));
    float outer = std::max(rho - r, std::max(p.y - 0.03f, y1 - p.y));
    float in = std::max(rho - (r - 2 * th), y1 - 0.02f - p.y);
    in = std::max(in, p.y + 0.05f - 0.3f * t);  // closed toward the elbow
    float d = std::max(outer, -in);
    if (inner) *inner = rho < r - th;
    return d;
}

// ------------------------------------------------------------------ hands (hand space, right side)
// The hand bone sits at the wrist, fingers down -Y, back of the hand +X, thumb +Z.
// fist(): closed round a shaft running along Z through (0, -FIST, 0).
constexpr float FIST = 0.078f;
inline float fist(v3 p, float s = 1.f) {
    p = p / s;
    float palm = rbox(p - v3(0.004f, -0.048f, 0.0f), {0.024f, 0.04f, 0.041f}, 0.016f);
    float roll = capsule(p, {-0.004f, -0.088f, -0.03f}, {-0.004f, -0.088f, 0.03f}, 0.021f);
    float d = smin(palm, roll, 0.012f);
    for (int i = 0; i < 4; i++) d = smin(d, sphere(p - v3(0.015f, -0.083f, -0.028f + 0.0187f * i), 0.0155f), 0.006f);
    // grooves between the fingers
    float gz = p.z + 0.0187f;
    gz = gz - 0.0187f * clampf(std::round(gz / 0.0187f), -1.f, 1.f);
    float groove = std::max(std::fabs(gz) - 0.0024f, std::max(p.y + 0.07f, -(d + 0.004f)));
    d = std::max(d, -groove);
    float thumb = capsule(p, {-0.012f, -0.03f, 0.034f}, {-0.018f, -0.072f, 0.05f}, 0.0125f);
    d = smin(d, thumb, 0.01f);
    return d * s;
}
// Relaxed open hand; curl 0 = flat, 1 = loosely cupped. spread in degrees.
inline float openHand(v3 p, float curl = 0.4f, float spread = 6.f, float s = 1.f, float fr = 0.0105f) {
    p = p / s;
    float palm = rbox(p - v3(0.0f, -0.046f, 0.002f), {0.017f, 0.04f, 0.04f}, 0.013f);
    float d = palm;
    const float L[4] = {0.074f, 0.082f, 0.077f, 0.062f};
    for (int i = 0; i < 4; i++) {
        float z = -0.027f + 0.018f * i;
        float sp = (i - 1.5f) * spread * DEG;
        float a1 = curl * 0.75f, a2 = curl * 1.6f;
        v3 b{0, -0.08f, z};
        v3 d1{-std::sin(a1), -std::cos(a1), std::sin(sp)};
        v3 m = b + normalize(d1) * (L[i] * 0.5f);
        v3 d2{-std::sin(a2), -std::cos(a2), std::sin(sp) * 1.4f};
        v3 e = m + normalize(d2) * (L[i] * 0.5f);
        d = smin(d, std::min(capsule(p, b, m, fr), capsule(p, m, e, fr * 0.9f)), 0.008f);
    }
    float thumb = capsule(p, {-0.01f, -0.028f, 0.036f}, {-0.024f, -0.062f, 0.066f}, 0.012f);
    d = smin(d, thumb, 0.01f);
    return d * s;
}
// Skeletal hand: thin bony fingers with knuckle joints, hooked like claws.
inline float boneHand(v3 p, float curl = 0.6f, float s = 1.f) {
    p = p / s;
    float palm = rbox(p - v3(0.0f, -0.042f, 0.0f), {0.012f, 0.038f, 0.036f}, 0.01f);
    float d = palm;
    const float L[4] = {0.09f, 0.1f, 0.095f, 0.078f};
    for (int i = 0; i < 4; i++) {
        float z = -0.026f + 0.0175f * i;
        float sp = (i - 1.5f) * 9 * DEG;
        float a1 = curl * 0.6f, a2 = curl * 1.5f, a3 = curl * 2.3f;
        v3 b{0, -0.078f, z};
        v3 m1 = b + normalize(v3(-std::sin(a1), -std::cos(a1), std::sin(sp))) * (L[i] * 0.42f);
        v3 m2 = m1 + normalize(v3(-std::sin(a2), -std::cos(a2), std::sin(sp))) * (L[i] * 0.33f);
        v3 e = m2 + normalize(v3(-std::sin(a3), -std::cos(a3), std::sin(sp))) * (L[i] * 0.25f);
        float f = std::min(std::min(capsule(p, b, m1, 0.0072f), capsule(p, m1, m2, 0.0064f)), rcone(p, m2, e, 0.0058f, 0.002f));
        f = std::min(f, std::min(sphere(p - b, 0.0105f), sphere(p - m1, 0.0088f)));
        d = smin(d, f, 0.004f);
    }
    float thumb = std::min(capsule(p, {-0.008f, -0.026f, 0.032f}, {-0.02f, -0.06f, 0.06f}, 0.0075f),
                           rcone(p, {-0.02f, -0.06f, 0.06f}, {-0.036f, -0.088f, 0.07f}, 0.0068f, 0.0025f));
    d = smin(d, thumb, 0.004f);
    return d * s;
}

// ------------------------------------------------------------------ staff
// A slightly gnarled shaft along +Y from y0 to y1 (radius r0 at y0, r1 at y1).
inline float shaft(v3 p, float y0, float y1, float r0, float r1, float gnarl = 0.004f, float seed = 0) {
    float y = clampf(p.y, y0, y1);
    float ox = gnarl * (std::sin(y * 7.3f + seed) + 0.5f * std::sin(y * 17.1f + seed * 2.f));
    float oz = gnarl * (std::sin(y * 5.9f + seed * 3.f) + 0.5f * std::sin(y * 13.7f + seed));
    float r = mixf(r0, r1, (y - y0) / (y1 - y0));
    r += 0.15f * gnarl * std::sin(y * 41.f + seed);
    float d2 = length(v2(p.x - ox, p.z - oz)) - r;
    v2 w{d2, std::max(y0 - p.y, p.y - y1)};
    return (std::min(std::max(w.x, w.y), 0.f) + length(max(w, 0.f))) * 0.9f;
}
// A metal ring band round the shaft at height y.
inline float band(v3 p, float y, float r, float h) {
    return std::max(length(v2(p.x, p.z)) - r, std::fabs(p.y - y) - h) - 0.002f;
}
// Leather wrap spiralling round the shaft between y0 and y1.
inline float wrap(v3 p, float y0, float y1, float r, float pitch = 0.022f) {
    float a = std::atan2(p.z, p.x);
    float ph = p.y / pitch - a / (2 * PI);
    float ridge = std::fabs(ph - std::floor(ph) - 0.5f) * pitch;
    float d = length(v2(p.x, p.z)) - r - 0.0035f * smoothstep(0.008f, 0.0f, ridge);
    return std::max(d, std::max(y0 - p.y, p.y - y1));
}

// ------------------------------------------------------------------ headgear (head space)
// The head bone sits at the top of the neck; the skull centre is about (0, 0.1, 0.02).
struct Hat {
    float y = 0.17f;       // brim height at the crown
    float R = 0.34f;       // brim radius
    float th = 0.009f;     // brim half thickness
    float droop = 0.05f;   // brim sags this much at the rim
    float wave = 0.025f;   // front/back up, sides down
    float tilt = -6.f;     // whole hat tipped back (degrees about X)
    float crownR = 0.13f;  // crown radius at the brim
    float crownH = 0.27f;  // crown height (to where the tip bone takes over)
    float crownR1 = 0.05f;  // crown radius at the top
    float bend = 0.1f;     // crown leans back by this at the top
    float lip = 0.004f;    // extra thickness of the rolled rim
};
inline v3 hatSpace(v3 p, const Hat& H) { return rot(p - v3(0, H.y, 0.0f), v3(H.tilt, 0, 0)); }
inline float hatBrim(v3 p, const Hat& H, bool* under = nullptr, float* rim = nullptr) {
    v3 q = hatSpace(p, H);
    float r = length(v2(q.x, q.z)), a = std::atan2(q.x, q.z);
    float t = r / H.R;
    float yc = -H.droop * t * t + H.wave * t * t * std::cos(2 * a) * 0.5f + 0.012f * t * t * std::sin(3 * a + 1.f);
    float lip = H.lip * smoothstep(0.9f, 1.f, t);  // rolled edge
    float d = std::max(std::fabs(q.y - yc) - H.th - lip, r - H.R);
    if (under) *under = q.y < yc;
    if (rim) *rim = H.R - r;
    return d * 0.85f;
}
inline v3 crownAxis(float h, const Hat& H) {
    float u = h / H.crownH;
    return {0, h, -H.bend * u * u};
}
inline float hatCrown(v3 p, const Hat& H) {
    v3 q = hatSpace(p, H);
    float h = clampf(q.y, 0.f, H.crownH);
    v3 c = crownAxis(h, H);
    float u = h / H.crownH;
    float r = mixf(H.crownR, H.crownR1, std::pow(u, 0.8f));
    // a couple of dents and creases
    float a = std::atan2(q.x, q.z - c.z);
    r += 0.006f * std::sin(a * 3.f + u * 5.f) * u;
    float d2 = length(v2(q.x - c.x, q.z - c.z)) - r;
    return std::max(d2, std::max(-q.y - 0.01f, q.y - H.crownH - 0.02f)) * 0.85f;
}

// Cowl: a deep hood round the head with a pointed back, open at the front, hollow (inner = true).
struct Cowl {
    v3 c{0, 0.1f, -0.005f};
    v3 r{0.15f, 0.168f, 0.165f};
    float th = 0.016f;
    v3 peak{0, 0.21f, -0.21f};  // point of the hood
    float openW = 0.085f, openH = 0.115f, openY = 0.075f, openZ = 0.05f;
    float bottom = -0.03f;
};
inline float cowl(v3 p, const Cowl& C, bool* inner = nullptr) {
    float o = ellipsoid(p - C.c, C.r);
    o = smin(o, rcone(p, C.c + v3(0, 0.03f, -0.05f), C.peak, 0.1f, 0.012f), 0.06f);
    float in = ellipsoid(p - C.c - v3(0, -0.006f, 0.018f), C.r - v3(C.th));
    float open = length(v2(p.x / C.openW, (p.y - C.openY) / C.openH)) - 1.f;
    open = std::max(open * 0.08f, C.openZ - p.z);
    float d = std::max(o, -std::min(in, open));
    d = std::max(d, C.bottom - p.y);
    if (inner) *inner = in < 0.004f || (open < 0.004f && in < 0.03f);
    return d;
}

// A stylised face (head space). eye: material for the eyes; brow etc. stay skin.
struct FaceMats {
    int skin, eye, mouth, brow;
};
inline D face(v3 p, const FaceMats& M, float jaw = 1.f, float nose = 1.f) {
    float skull = ellipsoid(p - v3(0, 0.105f, 0.0f), {0.088f, 0.1f, 0.098f});
    float chin = ellipsoid(p - v3(0, 0.035f, 0.045f), {0.06f * jaw, 0.055f, 0.06f});
    float d = smin(skull, chin, 0.04f);
    v3 q = mirrorX(p);
    // cheekbones, brow ridge, nose
    d = smin(d, ellipsoid(q - v3(0.042f, 0.075f, 0.07f), {0.028f, 0.02f, 0.022f}), 0.02f);
    d = smin(d, ellipsoid(p - v3(0, 0.112f, 0.085f), {0.062f, 0.014f, 0.02f}), 0.015f);
    d = smin(d, rcone(p, {0, 0.098f, 0.094f}, {0, 0.066f, 0.108f * nose}, 0.009f, 0.011f), 0.012f);
    // ears
    d = smin(d, ellipsoid(q - v3(0.088f, 0.09f, -0.005f), {0.012f, 0.026f, 0.018f}), 0.01f);
    D r{d, M.skin};
    // eye sockets with the eyes set in them
    float sock = ellipsoid(q - v3(0.032f, 0.093f, 0.086f), {0.019f, 0.011f, 0.014f});
    r = Carve(r, sock, M.eye);
    // mouth line
    r = Carve(r, rbox(p - v3(0, 0.046f, 0.098f), {0.017f, 0.0028f, 0.012f}, 0.002f), M.mouth);
    // brows
    float brow = rbox(rot(q - v3(0.033f, 0.11f, 0.093f), v3(0, 0, -12)), {0.019f, 0.0045f, 0.01f}, 0.003f);
    r = U(r, brow, M.brow);
    return r;
}

// Soft slipper / boot (foot space: ankle at the origin, toes +Z).
inline float slipper(v3 p, float toeCurl = 0.f) {
    float heel = ellipsoid(p - v3(0, -0.045f, -0.01f), {0.045f, 0.045f, 0.06f});
    float toe = ellipsoid(p - v3(0, -0.058f, 0.1f), {0.042f, 0.03f, 0.09f});
    float d = smin(heel, toe, 0.04f);
    if (toeCurl > 0) d = smin(d, rcone(p, {0, -0.05f, 0.17f}, {0, -0.02f + toeCurl * 0.02f, 0.215f}, 0.018f, 0.006f), 0.02f);
    d = smin(d, rcone(p, {0, 0.06f, -0.005f}, {0, -0.03f, 0.0f}, 0.045f, 0.05f), 0.02f);  // ankle cuff
    return smax(d, -(p.y + 0.088f), 0.006f);
}

// ------------------------------------------------------------------ painted motifs
// Sparse speckle field in a 2D (u, v) metres chart: 0 = none, 1 = small speck, 2 = big four-point star.
// cell: spacing; dense: fraction of cells with a speck; big: fraction with a star.
inline int specks(float u, float v, uint32_t seed, float cell = 0.075f, float dense = 0.64f, float big = 0.11f,
                  float r = 0.0055f) {
    float cx = std::floor(u / cell), cy = std::floor(v / cell);
    for (int j = -1; j <= 1; j++)
        for (int i = -1; i <= 1; i++) {
            uint32_t h = hash3i((int)cx + i, (int)cy + j, 0, seed);
            float px = (cx + i + 0.15f + 0.7f * hashf(h)) * cell, py = (cy + j + 0.15f + 0.7f * hashf(hash32(h ^ 77u))) * cell;
            float k = hashf(hash32(h ^ 991u));
            v2 d{u - px, v - py};
            if (k < big) {
                float ang = std::atan2(d.y, d.x);
                float rr = r * 1.3f + r * 3.6f * std::pow(std::fabs(std::cos(2.f * ang)), 8.f);
                if (length(d) < rr) return 2;
            } else if (k < big + dense && length(d) < r + r * 0.55f * (k > big + dense * 0.8f)) {
                return 1;
            }
        }
    return 0;
}

// ------------------------------------------------------------------ pose helpers
// Give a bone a model-space transform (used to throw a hat or a weapon free of the hand).
inline void place(const Asset& a, Pose& p, const std::string& bone, const Xf& target) {
    int ib = a.boneIndex(bone);
    const Bone& B = a.bones[ib];
    Xf pw = B.parent >= 0 ? fk(a, p, B.parent) : Xf{};
    p.rot[ib] = toEuler(transpose(pw.r) * target.r) - B.rest;
    p.pos[ib] = transpose(pw.r) * (target.t - pw.t) - B.offset;
}
// Turn a hand so its palm faces `normal` with the fingers along `fingers` (model space). Side +1 is
// the right hand (palm = local -X), -1 the left (mirrored geometry: palm = local +X).
inline void palm(const Asset& a, Pose& p, int side, v3 normal, v3 fingers) {
    v3 n = normalize(normal);
    v3 f = normalize(fingers - n * dot(fingers, n));
    v3 x = side > 0 ? -n : n;
    v3 y = -f;
    orient(a, p, side > 0 ? "hand_r" : "hand_l", m3{x, y, cross(x, y)});
}
// Orient a hand so it grips a shaft running along `dir` (model space): hand-local +Z along the shaft,
// the fingers (-Y) continuing the forearm as closely as possible. A staff bone that is a child of the
// hand with rest (90, 0, 0) then lies along the shaft too.
inline void grip(const Asset& a, Pose& p, const std::string& hand, v3 dir, float roll = 0.f) {
    int ih = a.boneIndex(hand);
    Xf fw = fk(a, p, a.bones[ih].parent);
    v3 fdir = fw.r * v3(0, -1, 0);
    v3 z = normalize(dir);
    v3 y = -(fdir - z * dot(fdir, z));
    if (length(y) < 1e-3f) y = cross(z, v3(1, 0, 0));
    y = normalize(y);
    if (roll != 0) y = axisAngle(z, roll * DEG) * y;
    v3 x = cross(y, z);
    orient(a, p, hand, m3{x, y, z});
}
// Put a fist centre at `at` (model space) gripping a shaft along `dir`, solving the arm by IK.
// `hint` is the elbow hinge axis (model space); give the right side's and it is mirrored for the left.
inline void fistAt(const Asset& a, Pose& p, int side, v3 at, v3 dir, v3 hint = {1, 0, 0}, float roll = 0.f) {
    std::string s = side > 0 ? "_r" : "_l";
    v3 h = side > 0 ? hint : v3(hint.x, -hint.y, -hint.z);
    v3 wrist = at;
    for (int it = 0; it < 4; it++) {
        ik(a, p, "arm" + s, "fore" + s, "hand" + s, wrist, -1, h);
        grip(a, p, "hand" + s, dir, roll);
        Xf hw = fk(a, p, a.boneIndex("hand" + s));
        wrist = wrist + (at - hw(v3(0, -FIST, 0)));
    }
}
// Model-space point on a staff bone's axis (staff-local y).
inline v3 staffPoint(const Asset& a, const Pose& p, const std::string& staff, float y) {
    return fk(a, p, a.boneIndex(staff))(v3(0, y, 0));
}
inline v3 staffDir(const Asset& a, const Pose& p, const std::string& staff) {
    return fk(a, p, a.boneIndex(staff)).r * v3(0, 1, 0);
}

// Robed run: short stride, feet kick up behind under the skirt. ph in [0,1): 0 = right foot plants.
struct Stride {
    float len = 0.24f;     // half stride (z)
    float lift = 0.17f;    // swing height
    float ankle = 0.075f;  // ankle height when planted
    float width = 0.1f;
    float yaw = 6.f, kneeOut = 6.f;
};
inline void robeLegs(const Asset& a, Pose& p, float ph, const Stride& S) {
    auto leg = [&](int side, float q) {
        float x = side * S.width;
        v3 ank;
        float pitch;
        if (q < 0.5f) {
            float u = q / 0.5f;
            ank = {x, S.ankle + 0.04f * std::pow(u, 3.f), mixf(S.len, -S.len, u)};
            pitch = mixf(-14, 32, u * u);
        } else {
            float u = (q - 0.5f) / 0.5f;
            ank = {x, S.ankle + 0.05f + S.lift * std::sin(u * PI) * (1.f - 0.3f * u), mixf(-S.len, S.len, smoothstep(0.f, 1.f, u))};
            pitch = mixf(48, -14, smoothstep(0.1f, 1.f, u));
        }
        ank.y += 0.0012f * std::max(0.f, -pitch - 6) + 0.0025f * std::max(0.f, pitch - 6);
        foot(a, p, side, ank, side * S.yaw, pitch, S.kneeOut);
    };
    leg(1, ph);
    leg(-1, std::fmod(ph + 0.5f, 1.f));
}

}  // namespace casters
