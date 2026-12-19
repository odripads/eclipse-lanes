// forge: signed distance primitives and CSG operators.
// A part's shape function returns D{distance, material}; the material of a union is the
// material of the nearer operand, so material boundaries follow the geometry exactly.
#pragma once
#include <vector>

#include "vec.h"

struct D {
    float d;
    int m;
};
constexpr D NONE{1e9f, 0};

// ---------------------------------------------------------------- operators
inline float smin(float a, float b, float k) {
    if (k <= 0) return std::min(a, b);
    float h = std::max(k - std::fabs(a - b), 0.f) / k;
    return std::min(a, b) - h * h * k * 0.25f;
}
inline float smax(float a, float b, float k) { return -smin(-a, -b, k); }
inline D U(D a, D b) { return a.d < b.d ? a : b; }
inline D U(D a, float d, int m) { return d < a.d ? D{d, m} : a; }
// Smooth union; material switches where the two fields are equal.
inline D SU(D a, D b, float k) { return {smin(a.d, b.d, k), a.d < b.d ? a.m : b.m}; }
inline D SU(D a, float d, int m, float k) { return SU(a, D{d, m}, k); }
// Subtract a carving field (keeps a's material, the cut surface too).
inline D Sub(D a, float cut) { return {std::max(a.d, -cut), a.m}; }
inline D SSub(D a, float cut, float k) { return {smax(a.d, -cut, k), a.m}; }
// Carve and paint the cut surface with material m (e.g. a dark visor slit, a glowing crack).
inline D Carve(D a, float cut, int m) {
    float d = std::max(a.d, -cut);
    return {d, (-cut > a.d) ? m : a.m};
}
inline D Inter(D a, float b) { return {std::max(a.d, b), a.m}; }
// Paint: change the material where `mask` < 0 without touching geometry.
inline D Paint(D a, float mask, int m) { return mask < 0 ? D{a.d, m} : a; }

// ---------------------------------------------------------------- 3D primitives
inline float sphere(v3 p, float r) { return length(p) - r; }
inline float box(v3 p, v3 b) {
    v3 q = abs(p) - b;
    return length(max(q, 0.f)) + std::min(maxc(q), 0.f);
}
// Rounded box: b = half extents including the rounding radius r.
inline float rbox(v3 p, v3 b, float r) { return box(p, b - v3(r)) - r; }
inline float capsule(v3 p, v3 a, v3 b, float r) {
    v3 pa = p - a, ba = b - a;
    float h = sat(dot(pa, ba) / dot(ba, ba));
    return length(pa - ba * h) - r;
}
// Tapered capsule between points a (radius ra) and b (radius rb). (Quilez' round cone.)
inline float rcone(v3 p, v3 a, v3 b, float ra, float rb) {
    v3 ba = b - a;
    float l2 = dot(ba, ba), rr = ra - rb, a2 = l2 - rr * rr, il2 = 1.f / l2;
    v3 pa = p - a;
    float y = dot(pa, ba), z = y - l2;
    v3 xv = pa * l2 - ba * y;
    float x2 = dot(xv, xv), y2 = y * y * l2, z2 = z * z * l2;
    float k = (rr > 0 ? 1.f : -1.f) * rr * rr * x2;
    if ((z > 0 ? 1.f : -1.f) * a2 * z2 > k) return std::sqrt(x2 + z2) * il2 - rb;
    if ((y > 0 ? 1.f : -1.f) * a2 * y2 < k) return std::sqrt(x2 + y2) * il2 - ra;
    return (std::sqrt(x2 * a2 * il2) + y * rr) * il2 - ra;
}
// Ellipsoid (bound-corrected approximation).
inline float ellipsoid(v3 p, v3 r) {
    float k0 = length(p / r);
    float k1 = length(p / (r * r));
    return k0 < 1e-6f ? -minc(r) : k0 * (k0 - 1.f) / k1;
}
// Torus around the Y axis.
inline float torus(v3 p, float R, float r) {
    v2 q{std::sqrt(p.x * p.x + p.z * p.z) - R, p.y};
    return length(q) - r;
}
// Vertical capped cylinder, radius r, half height h, edge rounding e.
inline float cyl(v3 p, float r, float h, float e = 0) {
    v2 d = v2(std::sqrt(p.x * p.x + p.z * p.z), std::fabs(p.y)) - v2(r - e, h - e);
    return std::min(std::max(d.x, d.y), 0.f) + length(max(d, 0.f)) - e;
}
// Cylinder between two points.
inline float cyl2(v3 p, v3 a, v3 b, float r) {
    v3 ba = b - a, pa = p - a;
    float baba = dot(ba, ba), paba = dot(pa, ba);
    float x = length(pa * baba - ba * paba) - r * baba;
    float y = std::fabs(paba - baba * 0.5f) - baba * 0.5f;
    float x2 = x * x, y2 = y * y * baba;
    float d = (std::max(x, y) < 0) ? -std::min(x2, y2) : (((x > 0) ? x2 : 0) + ((y > 0) ? y2 : 0));
    return (d > 0 ? 1.f : -1.f) * std::sqrt(std::fabs(d)) / baba;
}
// Vertical capped cone from y=-h (radius r1) to y=+h (radius r2).
inline float ccone(v3 p, float h, float r1, float r2) {
    v2 q{std::sqrt(p.x * p.x + p.z * p.z), p.y};
    v2 k1{r2, h}, k2{r2 - r1, 2 * h};
    v2 ca{q.x - std::min(q.x, (q.y < 0) ? r1 : r2), std::fabs(q.y) - h};
    v2 cb = q - k1 + k2 * sat(dot(k1 - q, k2) / dot(k2, k2));
    float s = (cb.x < 0 && ca.y < 0) ? -1.f : 1.f;
    return s * std::sqrt(std::min(dot(ca, ca), dot(cb, cb)));
}
// Octahedron-ish bound (fast).
inline float octa(v3 p, float s) {
    p = abs(p);
    return (p.x + p.y + p.z - s) * 0.57735027f;
}
// Hexagonal prism along Y: h.x = inradius, h.y = half length.
inline float hexPrism(v3 p, float r, float hl) {
    const v3 k{-0.8660254f, 0.5f, 0.57735f};
    v3 q = abs(v3(p.x, p.z, p.y));
    float dd = 2.f * std::min(k.x * q.x + k.y * q.y, 0.f);
    q.x -= dd * k.x;
    q.y -= dd * k.y;
    v2 d{length(v2(q.x - clampf(q.x, -k.z * r, k.z * r), q.y - r)) * (q.y - r > 0 ? 1.f : -1.f), q.z - hl};
    return std::min(std::max(d.x, d.y), 0.f) + length(max(d, 0.f));
}
// A cut crystal along +Y: hexagonal column of inradius r from y=0 up to y=h, capped by a
// pyramid point of height tip, and a shorter point at the bottom.
inline float crystal(v3 p, float r, float h, float tip, float btip = -1) {
    if (btip < 0) btip = tip * 0.5f;
    float col = hexPrism(p - v3(0, h * 0.5f, 0), r, h * 0.5f + tip + btip);
    // pyramid caps as planes through the hexagon faces
    float a = std::atan2(p.z, p.x);
    // hexPrism faces point at 30 + 60k degrees in the XZ plane
    float sector = std::floor((a - PI / 6.f) / (PI / 3.f) + 0.5f) * (PI / 3.f) + PI / 6.f;
    float radial = p.x * std::cos(sector) + p.z * std::sin(sector);
    float top = (radial * tip + (p.y - h - tip) * r) / std::sqrt(tip * tip + r * r);
    float bot = (radial * btip + (-p.y - btip) * r) / std::sqrt(btip * btip + r * r);
    return std::max(col, std::max(top, bot));
}
inline float plane(v3 p, v3 n, float off) { return dot(p, n) - off; }

// ---------------------------------------------------------------- 2D (for lathe / extrude)
inline float circle2(v2 p, float r) { return length(p) - r; }
inline float box2(v2 p, v2 b) {
    v2 d = abs(p) - b;
    return length(max(d, 0.f)) + std::min(std::max(d.x, d.y), 0.f);
}
inline float segment2(v2 p, v2 a, v2 b) {
    v2 pa = p - a, ba = b - a;
    float h = sat(dot(pa, ba) / dot(ba, ba));
    return length(pa - ba * h);
}
// Signed distance to a closed polygon (vertices in order).
inline float poly2(v2 p, const v2* v, int n) {
    float d = dot(p - v[0], p - v[0]);
    float s = 1.f;
    for (int i = 0, j = n - 1; i < n; j = i, i++) {
        v2 e = v[j] - v[i], w = p - v[i];
        v2 b = w - e * sat(dot(w, e) / dot(e, e));
        d = std::min(d, dot(b, b));
        bool c1 = p.y >= v[i].y, c2 = p.y < v[j].y, c3 = e.x * w.y > e.y * w.x;
        if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) s = -s;
    }
    return s * std::sqrt(d);
}
inline float poly2(v2 p, const std::vector<v2>& v) { return poly2(p, v.data(), (int)v.size()); }
// Lathe coordinates: (radius from the Y axis, height).
inline v2 lathe(v3 p) { return {std::sqrt(p.x * p.x + p.z * p.z), p.y}; }
// Extrude a 2D field (computed in the XY plane) by half-depth h along Z.
inline float extrude(float d2, float pz, float h) {
    v2 w{d2, std::fabs(pz) - h};
    return std::min(std::max(w.x, w.y), 0.f) + length(max(w, 0.f));
}

// ---------------------------------------------------------------- domain helpers
inline v3 mirrorX(v3 p) { return {std::fabs(p.x), p.y, p.z}; }
// Repeat around the Y axis n times; returns the local point in the first sector (centred on +X).
inline v3 polarY(v3 p, int n, float phase = 0) {
    float a = std::atan2(p.z, p.x) + phase;
    float sec = 2.f * PI / n;
    float k = std::floor(a / sec + 0.5f);
    float b = a - k * sec;
    float r = std::sqrt(p.x * p.x + p.z * p.z);
    return {r * std::cos(b), p.y, r * std::sin(b)};
}
inline int polarIndex(v3 p, int n, float phase = 0) {
    float a = std::atan2(p.z, p.x) + phase;
    float sec = 2.f * PI / n;
    int k = (int)std::floor(a / sec + 0.5f);
    return ((k % n) + n) % n;
}
// Limited repetition along an axis: copies at c*i for i in [-n, n] (component-wise on one axis).
inline float repeatLim(float x, float c, float n) { return x - c * clampf(std::round(x / c), -n, n); }
inline float repeatRange(float x, float c, float lo, float hi) { return x - c * clampf(std::round(x / c), lo, hi); }
// Bend around Z by k radians per unit of x (useful for curved blades, horns).
inline v3 bendZ(v3 p, float k) {
    float c = std::cos(k * p.x), s = std::sin(k * p.x);
    return {c * p.x - s * p.y, s * p.x + c * p.y, p.z};
}
inline v3 twistY(v3 p, float k) {
    float c = std::cos(k * p.y), s = std::sin(k * p.y);
    return {c * p.x - s * p.z, p.y, s * p.x + c * p.z};
}
// Rotate a point into a frame (for placing a primitive at angle): inverse rotation of euler(e).
inline v3 rot(v3 p, v3 e) { return transpose(euler(e)) * p; }
