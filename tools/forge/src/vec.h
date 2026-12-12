// forge: small vector / rotation / noise library. Everything is float, header-only and
// deterministic (no global RNG state: all randomness is hash-based on coordinates).
#pragma once
#include <algorithm>
#include <cmath>
#include <cstdint>

constexpr float PI = 3.14159265358979f;
constexpr float DEG = PI / 180.f;

struct v2 {
    float x = 0, y = 0;
    constexpr v2() {}
    constexpr v2(float a, float b) : x(a), y(b) {}
};
inline v2 operator+(v2 a, v2 b) { return {a.x + b.x, a.y + b.y}; }
inline v2 operator-(v2 a, v2 b) { return {a.x - b.x, a.y - b.y}; }
inline v2 operator*(v2 a, float s) { return {a.x * s, a.y * s}; }
inline v2 operator*(float s, v2 a) { return {a.x * s, a.y * s}; }
inline float dot(v2 a, v2 b) { return a.x * b.x + a.y * b.y; }
inline float length(v2 a) { return std::sqrt(a.x * a.x + a.y * a.y); }
inline v2 abs(v2 a) { return {std::fabs(a.x), std::fabs(a.y)}; }
inline v2 max(v2 a, float s) { return {std::max(a.x, s), std::max(a.y, s)}; }

struct v3 {
    float x = 0, y = 0, z = 0;
    constexpr v3() {}
    constexpr v3(float a, float b, float c) : x(a), y(b), z(c) {}
    explicit constexpr v3(float a) : x(a), y(a), z(a) {}
    float& operator[](int i) { return (&x)[i]; }
    float operator[](int i) const { return (&x)[i]; }
    v3& operator+=(v3 o) { x += o.x; y += o.y; z += o.z; return *this; }
    v3& operator-=(v3 o) { x -= o.x; y -= o.y; z -= o.z; return *this; }
    v3& operator*=(float s) { x *= s; y *= s; z *= s; return *this; }
    v3& operator*=(v3 o) { x *= o.x; y *= o.y; z *= o.z; return *this; }
};
inline v3 operator+(v3 a, v3 b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
inline v3 operator-(v3 a, v3 b) { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
inline v3 operator-(v3 a) { return {-a.x, -a.y, -a.z}; }
inline v3 operator*(v3 a, v3 b) { return {a.x * b.x, a.y * b.y, a.z * b.z}; }
inline v3 operator*(v3 a, float s) { return {a.x * s, a.y * s, a.z * s}; }
inline v3 operator*(float s, v3 a) { return {a.x * s, a.y * s, a.z * s}; }
inline v3 operator/(v3 a, float s) { return a * (1.f / s); }
inline v3 operator/(v3 a, v3 b) { return {a.x / b.x, a.y / b.y, a.z / b.z}; }
inline float dot(v3 a, v3 b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
inline v3 cross(v3 a, v3 b) { return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x}; }
inline float length(v3 a) { return std::sqrt(dot(a, a)); }
inline float length2(v3 a) { return dot(a, a); }
inline v3 normalize(v3 a) {
    float l = length(a);
    return l > 1e-20f ? a / l : v3(0, 1, 0);
}
inline v3 abs(v3 a) { return {std::fabs(a.x), std::fabs(a.y), std::fabs(a.z)}; }
inline v3 vmax(v3 a, v3 b) { return {std::max(a.x, b.x), std::max(a.y, b.y), std::max(a.z, b.z)}; }
inline v3 vmin(v3 a, v3 b) { return {std::min(a.x, b.x), std::min(a.y, b.y), std::min(a.z, b.z)}; }
inline v3 max(v3 a, float s) { return {std::max(a.x, s), std::max(a.y, s), std::max(a.z, s)}; }
inline float maxc(v3 a) { return std::max(a.x, std::max(a.y, a.z)); }
inline float minc(v3 a) { return std::min(a.x, std::min(a.y, a.z)); }

inline float clampf(float x, float a, float b) { return x < a ? a : (x > b ? b : x); }
inline float sat(float x) { return clampf(x, 0.f, 1.f); }
inline v3 sat(v3 c) { return {sat(c.x), sat(c.y), sat(c.z)}; }
inline float mixf(float a, float b, float t) { return a + (b - a) * t; }
inline v3 mix(v3 a, v3 b, float t) { return a + (b - a) * t; }
inline float smoothstep(float a, float b, float x) {
    float t = sat((x - a) / (b - a));
    return t * t * (3.f - 2.f * t);
}
inline float luma(v3 c) { return 0.2126f * c.x + 0.7152f * c.y + 0.0722f * c.z; }
// sRGB-ish hex colour helper: rgb(0x8a9bb0)
inline v3 rgb(uint32_t hex) {
    return {((hex >> 16) & 255) / 255.f, ((hex >> 8) & 255) / 255.f, (hex & 255) / 255.f};
}
// Saturation tweak around luma.
inline v3 saturate_col(v3 c, float s) {
    float l = luma(c);
    return v3(l) + (c - v3(l)) * s;
}

// ------------------------------------------------------------------ rotation
// 3x3 matrix stored as columns: m * v = c0*v.x + c1*v.y + c2*v.z.
struct m3 {
    v3 c0{1, 0, 0}, c1{0, 1, 0}, c2{0, 0, 1};
    v3 operator*(v3 v) const { return c0 * v.x + c1 * v.y + c2 * v.z; }
    m3 operator*(const m3& o) const { return {(*this) * o.c0, (*this) * o.c1, (*this) * o.c2}; }
};
inline m3 transpose(const m3& m) {
    return {{m.c0.x, m.c1.x, m.c2.x}, {m.c0.y, m.c1.y, m.c2.y}, {m.c0.z, m.c1.z, m.c2.z}};
}
// Conventions (model space: +X = character's right, +Y up, +Z = facing direction):
//   rotX(+a): +Y tips toward +Z (spine leans forward, head nods down; a hanging limb swings BACK).
//   rotY(+a): +Z turns toward +X (turn to the character's right).
//   rotZ(+a): +Y tips toward -X (lean to the character's left; a hanging right arm lifts out sideways).
inline m3 rotX(float deg) {
    float c = std::cos(deg * DEG), s = std::sin(deg * DEG);
    return {{1, 0, 0}, {0, c, s}, {0, -s, c}};
}
inline m3 rotY(float deg) {
    float c = std::cos(deg * DEG), s = std::sin(deg * DEG);
    return {{c, 0, -s}, {0, 1, 0}, {s, 0, c}};
}
inline m3 rotZ(float deg) {
    float c = std::cos(deg * DEG), s = std::sin(deg * DEG);
    return {{c, s, 0}, {-s, c, 0}, {0, 0, 1}};
}
// Euler angles in degrees, applied as yaw * pitch * roll (roll first in local space).
inline m3 euler(v3 e) { return rotY(e.y) * rotX(e.x) * rotZ(e.z); }
// Rotation about an arbitrary unit axis (Rodrigues).
inline m3 axisAngle(v3 a, float rad) {
    float c = std::cos(rad), s = std::sin(rad), t = 1 - c;
    return {{t * a.x * a.x + c, t * a.x * a.y + s * a.z, t * a.x * a.z - s * a.y},
            {t * a.x * a.y - s * a.z, t * a.y * a.y + c, t * a.y * a.z + s * a.x},
            {t * a.x * a.z + s * a.y, t * a.y * a.z - s * a.x, t * a.z * a.z + c}};
}
// Shortest-arc rotation taking unit vector a onto unit vector b.
inline m3 arc(v3 a, v3 b) {
    v3 ax = cross(a, b);
    float s = length(ax), c = dot(a, b);
    if (s < 1e-6f) return m3{};
    return axisAngle(ax / s, std::atan2(s, c));
}

// Rigid transform p' = r p + t.
struct Xf {
    m3 r;
    v3 t;
    v3 operator()(v3 p) const { return r * p + t; }
    v3 dir(v3 d) const { return r * d; }
    Xf operator*(const Xf& o) const { return {r * o.r, r * o.t + t}; }
    Xf inverse() const {
        m3 rt = transpose(r);
        return {rt, -(rt * t)};
    }
};

// ------------------------------------------------------------------ hashing & noise
inline uint32_t hash32(uint32_t x) {
    x ^= x >> 16;
    x *= 0x7feb352dU;
    x ^= x >> 15;
    x *= 0x846ca68bU;
    x ^= x >> 16;
    return x;
}
inline uint32_t hash3i(int x, int y, int z, uint32_t seed) {
    uint32_t h = hash32((uint32_t)x * 0x8da6b343U ^ hash32((uint32_t)y * 0xd8163841U ^ hash32((uint32_t)z * 0xcb1ab31fU ^ seed)));
    return h;
}
inline float hashf(uint32_t h) { return (h >> 8) * (1.f / 16777216.f); }
inline float hash1(float x, uint32_t seed = 0) { return hashf(hash32((uint32_t)(int)std::floor(x) * 0x9e3779b9U ^ seed)); }

inline float quintic(float t) { return t * t * t * (t * (t * 6 - 15) + 10); }

// Gradient noise in [-1, 1] (Perlin-style, 12 gradient directions from the hash).
inline float gnoise(v3 p, uint32_t seed = 0) {
    float fx = std::floor(p.x), fy = std::floor(p.y), fz = std::floor(p.z);
    int ix = (int)fx, iy = (int)fy, iz = (int)fz;
    float x = p.x - fx, y = p.y - fy, z = p.z - fz;
    auto g = [&](int i, int j, int k, float dx, float dy, float dz) {
        uint32_t h = hash3i(ix + i, iy + j, iz + k, seed) % 12u;
        // edges of a cube
        static const float G[12][3] = {{1, 1, 0}, {-1, 1, 0}, {1, -1, 0}, {-1, -1, 0}, {1, 0, 1}, {-1, 0, 1},
                                       {1, 0, -1}, {-1, 0, -1}, {0, 1, 1}, {0, -1, 1}, {0, 1, -1}, {0, -1, -1}};
        return G[h][0] * dx + G[h][1] * dy + G[h][2] * dz;
    };
    float u = quintic(x), v = quintic(y), w = quintic(z);
    float n000 = g(0, 0, 0, x, y, z), n100 = g(1, 0, 0, x - 1, y, z);
    float n010 = g(0, 1, 0, x, y - 1, z), n110 = g(1, 1, 0, x - 1, y - 1, z);
    float n001 = g(0, 0, 1, x, y, z - 1), n101 = g(1, 0, 1, x - 1, y, z - 1);
    float n011 = g(0, 1, 1, x, y - 1, z - 1), n111 = g(1, 1, 1, x - 1, y - 1, z - 1);
    float a = mixf(mixf(n000, n100, u), mixf(n010, n110, u), v);
    float b = mixf(mixf(n001, n101, u), mixf(n011, n111, u), v);
    return mixf(a, b, w) * 0.9f;
}
inline float fbm(v3 p, int oct = 4, uint32_t seed = 0, float lac = 2.03f, float gain = 0.5f) {
    float s = 0, a = 1, n = 0;
    for (int i = 0; i < oct; i++) {
        s += a * gnoise(p, seed + i * 1013u);
        n += a;
        a *= gain;
        p = p * lac + v3(17.3f, 5.1f, 9.7f);
    }
    return s / n;
}
// Ridged noise (sharp crests), [0,1].
inline float ridged(v3 p, int oct = 4, uint32_t seed = 0) {
    float s = 0, a = 0.5f, n = 0;
    for (int i = 0; i < oct; i++) {
        float r = 1.f - std::fabs(gnoise(p, seed + i * 7919u));
        s += a * r * r;
        n += a;
        a *= 0.5f;
        p = p * 2.07f + v3(3.1f, 11.7f, 1.9f);
    }
    return s / n;
}
// Cellular noise: distances to the nearest and second nearest feature points, plus the cell id.
struct Cell {
    float f1, f2;
    uint32_t id;
    v3 c;  // nearest feature point
};
inline Cell voronoi(v3 p, uint32_t seed = 0, float jitter = 0.9f) {
    float fx = std::floor(p.x), fy = std::floor(p.y), fz = std::floor(p.z);
    int ix = (int)fx, iy = (int)fy, iz = (int)fz;
    Cell r{1e9f, 1e9f, 0, {}};
    for (int k = -1; k <= 1; k++)
        for (int j = -1; j <= 1; j++)
            for (int i = -1; i <= 1; i++) {
                uint32_t h = hash3i(ix + i, iy + j, iz + k, seed);
                v3 o = v3(fx + i, fy + j, fz + k) +
                       v3(0.5f) + (v3(hashf(h), hashf(hash32(h ^ 0x1234567u)), hashf(hash32(h ^ 0x89abcdeu))) - v3(0.5f)) * jitter;
                float d = length(p - o);
                if (d < r.f1) {
                    r.f2 = r.f1;
                    r.f1 = d;
                    r.id = h;
                    r.c = o;
                } else if (d < r.f2) {
                    r.f2 = d;
                }
            }
    return r;
}
