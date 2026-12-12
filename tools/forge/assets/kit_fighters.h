// Shared kit for the lean fighters & creeps (Veyra, Sable, Grimjaw, the Dawn footman, the Dusk bone
// archer and the Dusk ghoul): sinewy limb anatomy, cloth panels with folds, a recurve bow whose string
// follows the drawing hand, an arrow that moves between quiver, hand and string, blades and grips, and
// a weighted run cycle.
//
// Limb conventions (bone space): the limb hangs along -Y from its joint at the origin, +Z is the front
// (anterior) and +X is lateral for a right limb. Callers mirror x for the left side.
#pragma once
#include "kit.h"

namespace kitf {
using namespace kit;

// ------------------------------------------------------------------ small SDF helpers
// Round cone through three points (a belly that peaks at m).
inline float rcone3(v3 p, v3 a, v3 m, v3 b, float ra, float rm, float rb, float k = 0.01f) {
    return smin(rcone(p, a, m, ra, rm), rcone(p, m, b, rm, rb), k);
}
// Groove carved along a 2D field: depth `dep` where |field| < w (for seams, stitches, muscle splits).
inline float groove(float d, float field, float w, float dep) { return d + dep * smoothstep(w, 0.f, std::fabs(field)); }
// Wrapped bands (bandages, cord, leather grip) around the Y axis between y0 and y1 at radius r.
inline float wraps(v3 p, float y0, float y1, float r, float pitch, float th) {
    float band = std::max(length(v2(p.x, p.z)) - r, std::max(y0 - p.y, p.y - y1));
    float ang = std::atan2(p.z, p.x);
    float ridge = 0.5f + 0.5f * std::sin((p.y + ang / (2 * PI) * pitch) / pitch * 2 * PI);
    return band - th * ridge;
}

// ------------------------------------------------------------------ anatomy
// Upper arm: deltoid cap, biceps, triceps and an elbow point over a tapering shaft. r = radius at the
// shoulder, def = how separated the muscle bellies read (1 = lean and sinewy, 0.5 = soft).
inline float armUpper(v3 p, float L, float r, float def = 1.f) {
    float k = 0.016f / std::max(def, 0.3f) * 0.6f;
    float shaft = rcone(p, {0, 0.0f, 0}, {0, -L, 0}, r * 0.74f, r * 0.58f);
    float delt = rcone(p, {r * 0.22f, r * 0.08f, 0.f}, {r * 0.32f, -L * 0.44f, r * 0.1f}, r * 1.08f, r * 0.34f);
    float bic = rcone3(p, {0, -L * 0.26f, r * 0.2f}, {0, -L * 0.56f, r * 0.36f}, {0, -L * 0.86f, r * 0.22f}, r * 0.5f,
                       r * 0.66f, r * 0.4f);
    float tri = rcone3(p, {0, -L * 0.1f, -r * 0.26f}, {r * 0.05f, -L * 0.42f, -r * 0.36f}, {0, -L * 0.8f, -r * 0.26f},
                       r * 0.6f, r * 0.64f, r * 0.45f);
    float d = smin(shaft, delt, k * 1.4f);
    d = smin(d, bic, k);
    d = smin(d, tri, k);
    d = smin(d, sphere(p - v3(0, -L * 0.98f, -r * 0.34f), r * 0.4f), k);  // elbow point
    return d;
}
// Forearm: the extensor mass bulges below the elbow on the outside, flexors on the inside, both tapering
// into a flat wrist.
inline float armFore(v3 p, float L, float r, float def = 1.f) {
    float k = 0.014f / std::max(def, 0.3f) * 0.7f;
    float u = sat(-p.y / L);
    v3 q{p.x, p.y, p.z * mixf(1.f, 1.3f, u)};
    float shaft = rcone(q, {0, 0, 0}, {0, -L, 0}, r * 0.76f, r * 0.52f) / 1.3f;
    float ext = rcone3(p, {r * 0.3f, -L * 0.02f, 0.f}, {r * 0.36f, -L * 0.2f, r * 0.12f}, {r * 0.12f, -L * 0.7f, r * 0.1f},
                       r * 0.62f, r * 0.72f, r * 0.36f);
    float flex = rcone3(p, {-r * 0.24f, -L * 0.04f, r * 0.08f}, {-r * 0.26f, -L * 0.24f, r * 0.2f},
                        {-r * 0.08f, -L * 0.7f, r * 0.12f}, r * 0.58f, r * 0.62f, r * 0.36f);
    float d = smin(shaft, ext, k);
    d = smin(d, flex, k);
    return d;
}
// Thigh: quadriceps (with the teardrop above the inner knee), hamstrings, adductors, a kneecap.
inline float legThigh(v3 p, float L, float r, float def = 1.f) {
    float k = 0.018f / std::max(def, 0.3f) * 0.7f;
    float shaft = rcone(p, {0, 0, 0}, {0, -L, 0.01f}, r * 0.86f, r * 0.56f);
    float quad = rcone3(p, {r * 0.05f, -L * 0.08f, r * 0.26f}, {0, -L * 0.45f, r * 0.4f}, {0, -L * 0.82f, r * 0.34f},
                        r * 0.66f, r * 0.7f, r * 0.44f);
    float vlat = rcone3(p, {r * 0.36f, -L * 0.15f, 0.f}, {r * 0.44f, -L * 0.45f, r * 0.08f}, {r * 0.28f, -L * 0.8f, r * 0.14f},
                        r * 0.6f, r * 0.62f, r * 0.4f);
    float vmed = ellipsoid(p - v3(-r * 0.3f, -L * 0.78f, r * 0.24f), {r * 0.44f, L * 0.14f, r * 0.44f});
    float ham = rcone3(p, {0, -L * 0.08f, -r * 0.28f}, {0, -L * 0.45f, -r * 0.36f}, {0, -L * 0.86f, -r * 0.26f}, r * 0.66f,
                       r * 0.66f, r * 0.42f);
    float d = smin(shaft, quad, k);
    d = smin(d, vlat, k);
    d = smin(d, vmed, k);
    d = smin(d, ham, k * 1.4f);
    d = smin(d, ellipsoid(p - v3(0, -L * 0.98f, r * 0.46f), {r * 0.36f, r * 0.4f, r * 0.3f}), k * 0.8f);  // kneecap
    return d;
}
// Shin: twin-bellied calf high at the back, the tibia ridge down the front, ankle knobs.
inline float legShin(v3 p, float L, float r, float def = 1.f) {
    float k = 0.016f / std::max(def, 0.3f) * 0.7f;
    float shaft = rcone(p, {0, 0, 0.008f}, {0, -L, 0}, r * 0.7f, r * 0.42f);
    float calfO = rcone3(p, {r * 0.16f, -L * 0.06f, -r * 0.22f}, {r * 0.2f, -L * 0.28f, -r * 0.4f},
                         {r * 0.02f, -L * 0.62f, -r * 0.18f}, r * 0.5f, r * 0.58f, r * 0.34f);
    float calfI = rcone3(p, {-r * 0.16f, -L * 0.06f, -r * 0.2f}, {-r * 0.22f, -L * 0.32f, -r * 0.36f},
                         {-r * 0.02f, -L * 0.6f, -r * 0.16f}, r * 0.5f, r * 0.6f, r * 0.34f);
    float tib = rcone(p, {0, -L * 0.04f, r * 0.4f}, {0, -L * 0.86f, r * 0.26f}, r * 0.26f, r * 0.17f);
    float d = smin(shaft, calfO, k);
    d = smin(d, calfI, k);
    d = smin(d, tib, k * 1.5f);
    v3 q{std::fabs(p.x), p.y, p.z};
    d = smin(d, sphere(q - v3(r * 0.38f, -L * 0.97f, 0.f), r * 0.22f), k * 0.6f);
    return d;
}
// A gripping fist (hand space: wrist at the origin, fingers along -Y). The grip axis runs along Z
// through (0, -g, 0) with g = 0.085 s; s scales the hand (1 = an adult human hand).
inline float fist(v3 p, float s) {
    p = p / s;
    float palm = rbox(p - v3(0.0f, -0.052f, 0.002f), {0.024f, 0.044f, 0.042f}, 0.016f);
    // four curled fingers wrap the grip: rings round the Z axis, cut open where the handle passes
    float fing = 1e9f;
    for (int i = 0; i < 4; i++) {
        float z = -0.027f + 0.018f * i;
        v3 q = p - v3(0, -0.085f, z);
        float ring = length(v2(length(v2(q.x, q.y)) - 0.021f, q.z)) - 0.0105f + 0.0008f * i;
        ring = std::max(ring, -(q.x + 0.006f));  // open on the thumb side (-X)
        fing = std::min(fing, ring);
    }
    float d = smin(palm, fing, 0.008f);
    // thumb wraps over the front of the fingers
    d = smin(d, capsule(p, {-0.022f, -0.05f, 0.03f}, {-0.02f, -0.095f, 0.042f}, 0.011f), 0.008f);
    return d * s;
}
// A relaxed open hand (hand space as above), fingers slightly curled toward the palm (-X).
inline float handOpen(v3 p, float s) {
    p = p / s;
    float palm = rbox(p - v3(0.0f, -0.05f, 0.f), {0.015f, 0.046f, 0.042f}, 0.012f);
    float fing = 1e9f;
    for (int i = 0; i < 4; i++) {
        float z = -0.028f + 0.0185f * i;
        float len = 0.07f - 0.008f * std::fabs(i - 1.5f);
        fing = std::min(fing, rcone(p, {0, -0.085f, z}, {-0.018f, -0.085f - len, z * 1.1f}, 0.0095f, 0.007f));
    }
    float d = smin(palm, fing, 0.01f);
    d = smin(d, capsule(p, {-0.012f, -0.035f, 0.035f}, {-0.03f, -0.08f, 0.052f}, 0.01f), 0.01f);
    return d * s;
}

// A long bone from a to b: a slender shaft flaring into knobbly ends (two condyles at each end, side by
// side across `side`). r = shaft radius.
inline float longBone(v3 p, v3 a, v3 b, float r, v3 side = v3(1, 0, 0), float knob = 1.7f) {
    v3 ax = normalize(b - a);
    v3 sd = normalize(side - ax * dot(side, ax));
    float d = rcone3(p, a + ax * r, (a + b) * 0.5f, b - ax * r, r * 1.25f, r * 0.85f, r * 1.25f, r);
    for (int e = 0; e < 2; e++) {
        v3 c = e ? b - ax * r * 0.6f : a + ax * r * 0.6f;
        float k = std::min(sphere(p - c - sd * r * 0.75f, r * knob * 0.62f), sphere(p - c + sd * r * 0.75f, r * knob * 0.62f));
        d = smin(d, k, r * 0.9f);
    }
    return d;
}
// A bony fist gripping along Z through (0, -g, 0), g = 0.075 s (hand space, fingers along -Y): carpals,
// knuckles and four curled finger bones, a thumb across the front.
inline float boneFist(v3 p, float s) {
    p = p / s;
    float d = rbox(p - v3(0, -0.03f, 0.f), {0.016f, 0.028f, 0.032f}, 0.012f);  // carpals and palm
    for (int i = 0; i < 4; i++) {
        float z = -0.026f + 0.0175f * i;
        v3 q = p - v3(0, -0.075f, z);
        float ring = length(v2(length(v2(q.x, q.y)) - 0.019f, q.z)) - 0.0065f;
        ring = std::max(ring, -(q.x + 0.004f));
        d = smin(d, ring, 0.006f);
        d = smin(d, sphere(p - v3(0.004f, -0.058f, z), 0.0095f), 0.006f);  // knuckle
    }
    d = smin(d, capsule(p, {-0.016f, -0.04f, 0.03f}, {-0.016f, -0.085f, 0.038f}, 0.0075f), 0.006f);
    return d * s;
}
// A bony hand with hooked fingers (the drawing hand).
inline float boneHook(v3 p, float s) {
    p = p / s;
    float d = rbox(p - v3(0, -0.03f, 0.f), {0.014f, 0.028f, 0.03f}, 0.011f);
    for (int i = 0; i < 4; i++) {
        float z = -0.024f + 0.016f * i;
        float a1 = capsule(p, {0, -0.055f, z}, {-0.006f, -0.085f, z}, 0.0065f);
        float a2 = capsule(p, {-0.006f, -0.085f, z}, {-0.024f, -0.1f, z}, 0.0058f);
        d = smin(d, std::min(a1, a2), 0.005f);
    }
    d = smin(d, capsule(p, {-0.012f, -0.035f, 0.03f}, {-0.026f, -0.07f, 0.034f}, 0.0068f), 0.006f);
    return d * s;
}

// Wrapped bands (bandages, leather straps): a shallow groove and a dark line between bands laid along
// the scalar field f (e.g. p.y + 0.3 * p.x for diagonal wraps), `pitch` metres apart.
inline D banded(D r, float f, float pitch, int line) {
    float b = std::fabs(std::fmod(f + 64.f * pitch, pitch) - 0.5f * pitch);
    float e = 0.5f * pitch - b;  // 0 at the band edges
    r.d += 0.0016f * smoothstep(0.004f, 0.f, e);
    return Paint(r, e - 0.0016f, line);
}

// ------------------------------------------------------------------ cloth
// A hanging cloth panel. Panel space: the hinge line runs along X at y = 0, the panel hangs along -Y and
// its outer face looks toward +Z. Folds are vertical ripples that deepen toward the hem; wrap curls the
// panel around a body behind it (-Z); tear raggs the hem.
struct Cloth {
    float w0 = 0.15f, w1 = 0.18f;  // half widths at the hinge and at the hem
    float len = 0.6f;
    float th = 0.006f;             // half thickness
    float fold = 0.012f;           // fold depth at the hem
    float nf = 3.f;                // folds across the panel
    float wrap = 0.5f;             // curl around -Z (1/m)
    float tear = 0.f;              // hem raggedness (m)
    float seed = 0.f;
    float cut = 0.f;               // V-cut depth at the hem centre (negative: pointed)
};
struct ClothD {
    float d2;    // 2D outline distance (negative inside the outline)
    float slab;  // 3D distance
    float u;     // 0 at the hinge, 1 at the hem
};
inline ClothD cloth(v3 p, const Cloth& c) {
    float u = sat(-p.y / c.len);
    float hw = mixf(c.w0, c.w1, u);
    float ax = std::fabs(p.x) / std::max(hw, 1e-3f);
    float tear = c.tear * (0.55f * std::fabs(std::sin(p.x * 57.f + c.seed)) + 0.45f * (0.5f + 0.5f * std::sin(p.x * 23.f + 2.f * c.seed)));
    float bottom = -c.len + tear + c.cut * (1.f - sat(ax));
    float d2 = std::max(std::fabs(p.x) - hw, std::max(p.y, bottom - p.y));
    float zc = -c.wrap * p.x * p.x + c.fold * (0.25f + 0.75f * u) * std::sin(p.x / std::max(hw, 1e-3f) * c.nf * PI * 0.5f + c.seed);
    float slab = extrude(d2 + 0.004f, p.z - zc, c.th) - 0.004f;
    return {d2, slab / 1.25f, u};
}

// ------------------------------------------------------------------ bow, string, arrow
// Bow space: +Y along the bow (upper limb), +Z the shooting direction, the string on the -Z side.
// The grip sits at the origin. Parent the bow bone to the bow hand with rest {90, 0, 0}: bow +Y then
// runs along the hand's grip axis (+Z) and the arrow flies along the hand's -Y (the arm's line).
struct Bow {
    float half = 0.7f;      // grip centre to limb tip along Y
    float depth = 0.23f;    // how far the limbs sweep back toward the string
    float recurve = 0.06f;  // forward flick of the tips
    float w = 0.034f;       // limb width at the riser (X)
    float t = 0.017f;       // limb thickness at the riser
    float grip = 0.1f;      // half length of the riser grip
    float sr = 0.0055f;     // string radius
    // derived
    float zAt(float s) const {  // limb centreline z at s = |y| / half
        float sw = s * s;
        return -depth * sw + recurve * std::pow(smoothstep(0.72f, 1.f, s), 2.f);
    }
    v3 tip(int up) const { return {0, up * half, zAt(1.f)}; }
    v3 nockRest() const { return {0, 0.012f, zAt(1.f)}; }
    v3 arrowRest() const { return {0.f, 0.045f, 0.012f}; }  // just above the bow hand, on the shelf
    float stringHalf() const { return half; }
};
// The bow stave: riser with a wrapped grip and brass fittings, curved limbs, tip nocks.
// mats: wood, grip (leather), fit (brass), nock (horn).
inline D bowShape(v3 p, const Bow& b, int wood, int grip, int fit, int nock) {
    float ay = std::fabs(p.y);
    // limb as a swept ellipse: distance in the YZ plane to the centreline, flattened across X
    const int N = 10;
    float best = 1e9f;
    for (int i = 0; i < N; i++) {
        float s0 = (float)i / N, s1 = (float)(i + 1) / N;
        v3 a{0, s0 * b.half, b.zAt(s0)}, c{0, s1 * b.half, b.zAt(s1)};
        float ra = mixf(b.t, b.t * 0.5f, s0), rc = mixf(b.t, b.t * 0.5f, s1);
        float wa = mixf(b.w, b.w * 0.42f, s0), wc = mixf(b.w, b.w * 0.42f, s1);
        float asp = 0.5f * (wa / ra + wc / rc);
        v3 q{p.x / asp, ay, p.z};
        best = std::min(best, rcone(q, a, c, ra, rc));
    }
    D r{best, wood};
    // riser: thicker block around the grip, flaring into the limbs
    float riser = rbox(p - v3(0, 0, 0.004f), {b.w * 0.5f, b.grip + 0.07f, b.t * 1.25f}, 0.012f);
    riser = smax(riser, std::fabs(p.y) - b.grip - 0.12f, 0.03f);
    r = SU(r, riser, wood, 0.03f);
    // leather grip wrap
    float gw = std::max(rbox(p - v3(0, 0, 0.004f), {b.w * 0.5f + 0.004f, b.grip, b.t * 1.25f + 0.004f}, 0.014f),
                        -(std::fabs(std::fmod(p.y + 10.f, 0.022f) - 0.011f) - 0.0085f) - 0.0015f);
    r = U(r, gw, grip);
    // brass collars at both ends of the grip and at the tips
    for (int up = -1; up <= 1; up += 2) {
        v3 c{0, up * (b.grip + 0.008f), 0.004f};
        r = U(r, rbox(p - c, {b.w * 0.5f + 0.006f, 0.008f, b.t * 1.25f + 0.006f}, 0.004f), fit);
        v3 tp = b.tip(up);
        r = U(r, ellipsoid(p - tp - v3(0, -up * 0.01f, 0.004f), {b.w * 0.32f, 0.03f, b.t * 0.85f}), nock);
    }
    return r;
}
// One rigid string segment (segment space: from the origin along -Y, length len).
inline float stringSeg(v3 p, float len, float r) { return capsule(p, {0, 0, 0}, {0, -len, 0}, r); }
// Arrow (arrow space: nock at the origin, the shaft runs along +Y to the head at y = len).
// Fletching is a separate team part (arrowFletch).
struct Arrow {
    float len = 0.74f, r = 0.0058f;
};
inline D arrowShape(v3 p, const Arrow& ar, int shaft, int head, int nockM) {
    D d{capsule(p, {0, 0.01f, 0}, {0, ar.len - 0.05f, 0}, ar.r), shaft};
    // nock
    d = U(d, capsule(p, {0, 0.f, 0}, {0, 0.02f, 0}, ar.r * 1.3f), nockM);
    // broadhead: a flat diamond, edges in X, flats facing Z
    float y = p.y - (ar.len - 0.07f);
    float L = 0.075f;
    float u = sat(y / L);
    float w = 0.022f * std::sin(std::min(u, 1.f) * PI * 0.85f + 0.12f) * (1.f - u * 0.15f);
    w = std::max(w, 0.0008f);
    float t = 0.0045f;
    float rh = (std::fabs(p.x) * t + std::fabs(p.z) * w - w * t) / std::sqrt(w * w + t * t);
    float bl = std::max(rh, std::max(-y, y - L));
    d = U(d, bl, head);
    d = U(d, capsule(p, {0, ar.len - 0.085f, 0}, {0, ar.len - 0.06f, 0}, ar.r * 1.5f), head);  // socket
    return d;
}
inline float arrowFletch(v3 p, const Arrow& ar) {
    // three vanes, 120 degrees apart, swept back from y = 0.03 to 0.13
    float best = 1e9f;
    float r = std::sqrt(p.x * p.x + p.z * p.z);
    float a = std::atan2(p.z, p.x);
    for (int i = 0; i < 3; i++) {
        float ang = a - (PI / 2.f + i * 2.f * PI / 3.f);
        ang = std::atan2(std::sin(ang), std::cos(ang));
        float side = r * std::sin(ang);  // distance off the vane plane
        float out = r * std::cos(ang);   // distance out along the vane
        float y = p.y;
        float hgt = 0.026f * sat((y - 0.03f) / 0.03f) * sat((0.13f - y) / 0.05f) + 0.002f;
        float v = std::max(std::max(std::fabs(side) - 0.0042f, out - ar.r - hgt), std::max(0.03f - y, y - 0.13f));
        v = std::max(v, -out);
        best = std::min(best, v);
    }
    (void)ar;
    return best;
}

// Quiver (quiver space: axis +Y from the bottom at the origin to the mouth at y = len). mats: body, band, rings.
inline D quiverShape(v3 p, float len, float r, int body, int band, int ring) {
    float tube = cyl(p - v3(0, len * 0.5f, 0), r, len * 0.5f, r * 0.24f);
    tube = std::min(tube, ellipsoid(p - v3(0, 0.02f, 0), {r * 1.05f, 0.065f, r * 1.05f}));
    tube = std::max(tube, -cyl(p - v3(0, len, 0), r * 0.76f, 0.04f));
    D d{tube, body};
    for (float y : {0.1f, len - 0.03f}) {
        float rg = std::max(std::fabs(p.y - y) - 0.01f, length(v2(p.x, p.z)) - r - 0.005f);
        d = U(d, rg, y > len * 0.6f ? band : ring);
    }
    d = Paint(d, std::fabs(p.y - len * 0.52f) - 0.006f, band);  // tooled line
    return d;
}
// The arrows standing in a quiver: shafts and nocks (fletch = false) or the fletching (fletch = true).
inline float quiverArrows(v3 p, float len, const Arrow& ar, bool fletch) {
    float best = 1e9f;
    const v3 at[] = {{0.014f, 0, 0.01f}, {-0.016f, 0, 0.012f}, {0.0f, 0, -0.018f}, {0.019f, 0, -0.013f}, {-0.018f, 0, -0.01f}};
    const float rise[] = {0.17f, 0.13f, 0.15f, 0.11f, 0.12f};
    for (int i = 0; i < 5; i++) {
        v3 q = p - v3(at[i].x, len + rise[i], at[i].z);  // arrow space: nock up, head down inside the quiver
        q = rot(v3(q.x, -q.y, -q.z), v3(0, 40.f * i, 0));
        float d = fletch ? arrowFletch(q, ar)
                         : std::min(capsule(q, {0, 0.0f, 0}, {0, 0.3f, 0}, ar.r), capsule(q, {0, 0.f, 0}, {0, 0.02f, 0}, ar.r * 1.3f));
        best = std::min(best, d);
    }
    return best;
}

// Bones and control channels for a drawn bow. Build with addBowRig() and call solve() at the end of the
// asset's rig hook. Clips drive it through the control bone's translation channels (reset afterwards):
//   pos.x = draw (0 = string at rest, 1 = string at the drawing fingers),
//   pos.y = arrow state (< 0.5: stored in the quiver, < 1.5: held in the drawing hand, else nocked),
//   pos.z = string vibration (metres along the bow's Z, used just after the release).
struct BowRig {
    Bow bow;
    Arrow arrow;
    int ctl = -1, bowB = -1, sua = -1, sub = -1, sla = -1, slb = -1, arrowB = -1, hand = -1, quiver = -1;
    v3 drawPt{0.f, -0.075f, 0.f};  // drawing-hand point hooking the string (hand space)
    Xf inHand;                     // arrow pose held in the drawing hand (hand space)
    Xf stored;                     // arrow pose in the quiver (quiver space); hidden among the quiver's arrows
};
// Adds the bones: bow (child of bowHand), four string segments, the arrow (child of root) and the control
// bone. drawHand holds the string; quiverBone holds the stored arrow.
inline void addBowRig(Asset& a, BowRig& R, const std::string& bowHand, const std::string& drawHand, const std::string& quiverBone,
                      v3 gripOffset) {
    R.ctl = a.bone("bowctl", "root", {0, 0, 0});
    R.bowB = a.bone("bow", bowHand, gripOffset, {90, 0, 0});
    R.sua = a.bone("string_ua", "bow", R.bow.tip(1));
    R.sla = a.bone("string_la", "bow", R.bow.tip(-1));
    R.sub = a.bone("string_ub", "bow", R.bow.nockRest());
    R.slb = a.bone("string_lb", "bow", R.bow.nockRest());
    R.arrowB = a.bone("arrow", "root", {0, 0, 0});
    R.hand = a.boneIndex(drawHand);
    R.quiver = quiverBone.empty() ? -1 : a.boneIndex(quiverBone);
}
// Model-space basis with Y along dir and X as close as possible to `side`.
inline m3 basisY(v3 dir, v3 side) {
    v3 y = normalize(dir);
    v3 x = side - y * dot(side, y);
    if (length2(x) < 1e-8f) x = std::fabs(y.x) < 0.9f ? v3(1, 0, 0) : v3(0, 0, 1);
    x = normalize(x);
    return m3{x, y, cross(x, y)};
}
inline void placeBone(const Asset& a, Pose& P, int b, const Xf& world) {
    const Bone& B = a.bones[b];
    Xf parentW = B.parent >= 0 ? fk(a, P, B.parent) : Xf{};
    P.rot[b] = toEuler(transpose(parentW.r) * world.r) - B.rest;
    P.pos[b] = parentW.inverse()(world.t) - B.offset;
}
inline void solveBow(const Asset& a, const BowRig& R, Pose& P) {
    v3 c = P.pos[R.ctl];
    P.pos[R.ctl] = v3(0.f);
    float draw = sat(c.x), state = c.y, vib = c.z;
    Xf W = fk(a, P, R.bowB);
    Xf H = fk(a, P, R.hand);
    v3 rest = W(R.bow.nockRest());
    v3 nock = mix(rest, H(R.drawPt), draw) + W.dir(v3(0, 0, vib));
    v3 side = W.dir(v3(1, 0, 0));
    // string: two segments per half, one from each end, so their union always spans tip -> nock
    for (int up = -1; up <= 1; up += 2) {
        v3 tip = W(R.bow.tip(up));
        int fromTip = up > 0 ? R.sua : R.sla, fromNock = up > 0 ? R.sub : R.slb;
        placeBone(a, P, fromTip, Xf{basisY(tip - nock, side), tip});      // -Y points at the nock
        placeBone(a, P, fromNock, Xf{basisY(nock - tip, side), nock});    // -Y points at the tip
    }
    // arrow
    Xf A;
    if (state > 1.5f) {
        v3 restPt = W(R.bow.arrowRest());
        A = Xf{basisY(restPt - nock, side), nock};
    } else if (state > 0.5f) {
        A = H * R.inHand;
    } else if (R.quiver >= 0) {
        A = fk(a, P, R.quiver) * R.stored;
    } else {
        A = W * Xf{m3{}, v3(0, 0, 0)};
    }
    placeBone(a, P, R.arrowB, A);
}
// Pose helpers for a bow held in the left hand and drawn with the right (humanoid skeleton).
inline void bowCtl(const BowRig& R, Pose& p, float draw, float state, float vib = 0) { p.pos[R.ctl] = {draw, state, vib}; }
// Shift the root up or down so every listed joint sits at least its clearance above the ground, and the
// tightest one exactly on it: for bodies lying on the ground, where hand-set root heights always drift.
inline void settle(const Asset& a, Pose& p, std::initializer_list<std::pair<const char*, float>> joints) {
    float lift = -1e9f;
    for (auto& j : joints) lift = std::max(lift, j.second - jointPos(a, p, j.first).y);
    p.pos[a.boneIndex("root")].y += lift;
}
// Body axes of a bone in model space: X lateral, Y along the body, Z its front.
inline m3 axes(const Asset& a, const Pose& p, const char* b) { return fk(a, p, a.boneIndex(b)).r; }
// Left wrist at `at` (model space), the bow pointing along `aim` with its top canted by `cant` degrees.
inline void bowHand(const Asset& a, Pose& p, v3 at, v3 aim, float cant, v3 hint = v3(0, 1, 0), int bend = -1) {
    ik(a, p, "arm_l", "fore_l", "hand_l", at, bend, hint);
    aim = normalize(aim);
    v3 up = normalize(v3(0, 1, 0) - aim * dot(v3(0, 1, 0), aim));
    m3 Rb = axisAngle(aim, cant * DEG) * m3{cross(up, aim), up, aim};  // bow frame: X, Y up, Z aim
    orient(a, p, "hand_l", m3{Rb.c0, -Rb.c2, Rb.c1});                    // bow Y = hand Z, bow Z = hand -Y
}
// Right hand's string point on the bow's rest nock, fingers along the arrow.
inline void handToNock(const Asset& a, const BowRig& R, Pose& p, v3 hint = v3(0, -1, 0.3f)) {
    Xf W = fk(a, p, R.bowB);
    v3 target = W(R.bow.nockRest());
    m3 Hr = basisY(-normalize(W(R.bow.arrowRest()) - target), v3(0, -1, 0));
    for (int it = 0; it < 3; it++) {
        ik(a, p, "arm_r", "fore_r", "hand_r", target - Hr * R.drawPt, -1, hint);
        orient(a, p, "hand_r", Hr);
    }
}
// Right hand drawing the string toward an anchor `drawLen` behind the arrow rest along `aim`; drawAmt 0..1.
inline void drawTo(const Asset& a, const BowRig& R, Pose& p, v3 aim, float drawAmt, float drawLen, v3 hint) {
    aim = normalize(aim);
    Xf W = fk(a, p, R.bowB);
    v3 anchor = W(R.bow.arrowRest()) - aim * drawLen;
    v3 nock = mix(W(R.bow.nockRest()), anchor, drawAmt);
    m3 Hr = basisY(-aim, v3(0, -1, 0));
    for (int it = 0; it < 3; it++) {
        ik(a, p, "arm_r", "fore_r", "hand_r", nock - Hr * R.drawPt, -1, normalize(hint));
        orient(a, p, "hand_r", Hr);
    }
    bowCtl(R, p, drawAmt, 2);
}

// Parts for the bow rig. mats: wood, grip, fit, nock, string, shaft, head, team (fletching).
inline void addBowParts(Asset& a, const BowRig& R, int wood, int grip, int fit, int nock, int str, int shaft, int head, int team,
                        float voxel = 0.003f) {
    Bow b = R.bow;
    Arrow ar = R.arrow;
    a.part("bow", "bow", {-0.05f, -b.half - 0.05f, -b.depth - 0.05f}, {0.05f, b.half + 0.05f, 0.06f},
           [=](v3 p) { return bowShape(p, b, wood, grip, fit, nock); }, 3)
        .voxel = voxel;
    float L = b.stringHalf();
    for (const char* n : {"string_ua", "string_ub", "string_la", "string_lb"})
        a.part(n, n, {-0.012f, -L - 0.012f, -0.012f}, {0.012f, 0.012f, 0.012f},
               [=](v3 p) { return D{stringSeg(p, L, b.sr), str}; }, 3)
            .voxel = 0.0025f;
    a.part("arrow", "arrow", {-0.03f, -0.012f, -0.03f}, {0.03f, ar.len + 0.02f, 0.03f},
           [=](v3 p) { return arrowShape(p, ar, shaft, head, nock); }, 3)
        .voxel = 0.0025f;
    a.part("arrow_fletch", "arrow", {-0.04f, 0.02f, -0.04f}, {0.04f, 0.14f, 0.04f},
           [=](v3 p) { return D{arrowFletch(p, ar), team}; }, 3)
        .voxel = 0.0025f;
    a.parts.back().team = true;
}

// ------------------------------------------------------------------ blades and grips
// A curved dagger (blade space: the grip along -Y from the guard at the origin, the blade along +Y,
// edge on +Z, curving toward +Z near the tip). mats: blade, edge (bright), grip, fit.
struct Dagger {
    float blade = 0.34f, width = 0.042f, curve = 0.9f, grip = 0.11f;
};
inline D daggerShape(v3 p, const Dagger& g, int blade, int edge, int gripM, int fit, int glowM = -1) {
    // grip with a pommel
    D d{wraps(p, -g.grip, -0.008f, 0.0135f, 0.012f, 0.0025f), gripM};
    d = U(d, sphere(p - v3(0, -g.grip - 0.012f, 0), 0.019f), fit);
    // guard: a flat crescent
    v3 q = p - v3(0, 0.004f, 0);
    float guard = rbox(q, {0.016f, 0.01f, 0.05f}, 0.006f);
    guard = smin(guard, sphere(q - v3(0, 0.006f, -0.05f), 0.013f), 0.01f);
    guard = smin(guard, sphere(q - v3(0, 0.012f, 0.052f), 0.011f), 0.01f);
    d = U(d, guard, fit);
    // blade: bend the space so the blade curves toward +Z
    float y = p.y - 0.012f;
    float u = sat(y / g.blade);
    float bend = g.curve * 0.5f * u * u * g.blade;  // z offset of the spine
    float zc = p.z - bend;
    float w = g.width * (1.f - 0.35f * u) * std::sqrt(std::max(0.f, 1.f - std::pow(u, 6.f)));
    w = std::max(w, 0.0008f);
    // cross-section: a lens, thick at the spine (-Z) and thin at the edge (+Z)
    float zz = zc + 0.35f * w;  // spine side
    float t = 0.0055f * (1.f - 0.6f * u) + 0.0012f;
    float lens = (std::fabs(p.x) * w + std::fabs(zz) * t - w * t) / std::sqrt(w * w + t * t);
    float bl = std::max(lens, std::max(-y, y - g.blade)) / 1.2f;
    D b{bl, zz > w * 0.35f ? edge : blade};
    if (glowM >= 0 && std::fabs(zz + 0.2f * w) < 0.2f * w && u > 0.08f && u < 0.85f) b.m = glowM;  // fuller groove glows
    return U(d, b);
}
// A single-bitted war axe (axe space: the haft along +Y from the butt at y = 0 to the head at y = hl,
// the edge facing +Z). mats: wood, iron, edge, wrap.
struct Axe {
    float hl = 0.95f;    // haft length
    float hr = 0.02f;    // haft radius
    float bw = 0.26f;    // blade reach from the haft
    float bh = 0.3f;     // blade height at the edge
    float th = 0.022f;   // blade thickness at the eye
};
inline D axeShape(v3 p, const Axe& x, int wood, int iron, int edge, int wrap) {
    D d{rcone(p, {0, 0.f, 0}, {0, x.hl, 0}, x.hr * 1.05f, x.hr * 0.9f), wood};
    // leather wrap low on the haft and an iron butt cap
    d = U(d, wraps(p, 0.04f, 0.3f, x.hr + 0.003f, 0.02f, 0.003f), wrap);
    d = U(d, rcone(p, {0, -0.02f, 0}, {0, 0.035f, 0}, x.hr * 1.5f, x.hr * 1.2f), iron);
    // head: eye socket block, a bearded blade sweeping down, a short back spike
    float hy = x.hl - 0.12f;
    v3 q = p - v3(0, hy, 0);
    float eye = rbox(q, {x.th * 1.1f, 0.075f, 0.04f}, 0.01f);
    // blade outline in the YZ plane
    v2 pts[] = {{-0.06f, 0.03f}, {-0.09f, x.bw * 0.55f}, {-x.bh * 0.62f, x.bw + 0.01f}, {-x.bh * 0.45f, x.bw + 0.03f},
                {x.bh * 0.42f, x.bw + 0.02f}, {x.bh * 0.5f, x.bw - 0.02f}, {0.07f, x.bw * 0.45f}, {0.05f, 0.03f}};
    v2 yz{q.y, q.z};
    float out = poly2(yz, pts, 8);
    // thickness tapers to the edge
    float zf = sat((q.z - 0.03f) / x.bw);
    float th = mixf(x.th, 0.0035f, std::pow(zf, 0.7f));
    float blade = extrude(out + 0.006f, q.x, th) - 0.006f;
    float body = smin(eye, blade, 0.02f);
    D h{body, iron};
    if (out > -0.03f && q.z > x.bw * 0.6f) h.m = edge;  // bright honed edge
    // back spike
    h = U(h, rcone(q, {0, 0.01f, -0.03f}, {0, -0.01f, -0.14f}, 0.026f, 0.004f), iron);
    // top spike
    h = U(h, rcone(q, {0, 0.07f, 0}, {0, 0.15f, 0}, 0.018f, 0.003f), iron);
    return U(d, h);
}
// A spear (spear space: the butt at y = 0, the shaft along +Y, the leaf blade at the top; flats face Z).
struct Spear {
    float len = 2.0f, r = 0.016f, blade = 0.26f, width = 0.05f;
};
inline D spearShape(v3 p, const Spear& s, int wood, int iron, int edge, int wrap) {
    float top = s.len - s.blade;
    D d{rcone(p, {0, 0.f, 0}, {0, top, 0}, s.r * 1.05f, s.r * 0.9f), wood};
    d = U(d, wraps(p, top * 0.45f, top * 0.45f + 0.24f, s.r + 0.0025f, 0.018f, 0.0025f), wrap);
    d = U(d, rcone(p, {0, -0.02f, 0}, {0, 0.05f, 0}, s.r * 1.4f, s.r * 1.15f), iron);  // butt spike cap
    d = U(d, rcone(p, {0, top - 0.06f, 0}, {0, top + 0.03f, 0}, s.r * 1.2f, s.r * 1.5f), iron);  // socket
    float y = p.y - top;
    float u = sat(y / s.blade);
    float w = s.width * std::sin(std::min(1.f, u * 1.15f + 0.05f) * PI) * (1.f - 0.3f * u);
    w = std::max(w, 0.0008f);
    float t = 0.0065f * (1.f - 0.5f * u) + 0.0012f;
    float rh = (std::fabs(p.x) * t + std::fabs(p.z) * w - w * t) / std::sqrt(w * w + t * t);
    rh = std::min(rh, std::max(length(v2(p.x, p.z)) - t * 1.3f, std::max(-y, y - s.blade * 0.85f)));  // midrib
    float bl = std::max(rh, std::max(-y, y - s.blade));
    D b{bl, std::fabs(p.x) > w * 0.6f ? edge : iron};
    return U(d, b);
}

// ------------------------------------------------------------------ run cycle
struct Gait {
    float hipX = 0.11f;     // foot track half width
    float ankle = 0.08f;    // ankle height with the sole flat on the ground
    float stride = 0.3f;    // foot travel either side of the hip during stance
    float lift = 0.26f;     // peak ankle lift in the swing
    float yawOut = 6.f, kneeOut = 6.f;
    float heelPitch = -18.f, toePitch = 40.f;  // foot pitch at heel strike and toe-off
    float heelLift = 0.0012f, toeLift = 0.0025f;  // ankle lift per degree of pitch (keeps the sole on the ground)
};
// Plants or swings both legs for run phase ph in [0, 1): ph 0 = right heel strike.
inline void runLegs(const Asset& a, Pose& p, float ph, const Gait& g) {
    auto leg = [&](int side, float q) {
        float x = side * g.hipX;
        v3 ank;
        float pitch;
        if (q < 0.5f) {  // stance: foot slides back under the body
            float u = q / 0.5f;
            ank = {x, g.ankle + 0.4f * g.lift * 0.12f * std::pow(u, 3.f), mixf(g.stride, -g.stride, u)};
            pitch = mixf(g.heelPitch, g.toePitch * 0.8f, std::pow(u, 2.f));
        } else {  // swing: lift, tuck, reach forward
            float u = (q - 0.5f) / 0.5f;
            ank = {x, g.ankle + 0.05f + g.lift * std::sin(u * PI) * (1.f - 0.25f * u),
                   mixf(-g.stride, g.stride, smoothstep(0.f, 1.f, u))};
            pitch = mixf(g.toePitch, g.heelPitch, smoothstep(0.1f, 1.f, u));
        }
        ank.y += g.heelLift * std::max(0.f, -pitch - 6) + g.toeLift * std::max(0.f, pitch - 6);
        foot(a, p, side, ank, side * g.yawOut, pitch, g.kneeOut);
    };
    leg(1, ph);
    leg(-1, std::fmod(ph + 0.5f, 1.f));
}

}  // namespace kitf
