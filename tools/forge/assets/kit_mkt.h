// Construction helpers shared by Mortessa, Kardun and Tor: pointed armour leaves, arc-curled cloth, and
// limbs that are solved by IK *after* key interpolation, so planted feet and gripped weapons stay put in
// every in-between frame.
#pragma once
#include "kit.h"

namespace mkt {
using namespace kit;

inline float sq(float v) { return v * v; }
inline std::string sfx(int s) { return s > 0 ? "_r" : "_l"; }

// ------------------------------------------------------------------ materials
// Painted (hand-lit) metal: half metallic, so it keeps its value under any light, with a light top.
inline int painted(Asset& a, int base, int top, float metalness = .42f, float edge = .45f, float topAmt = .5f) {
    Material m = metal(rgb(base), 32, .6f, edge);
    m.metal = metalness;
    m.top = rgb(top);
    m.topAmt = topAmt;
    m.topNoise = 3;
    return a.mat(m);
}
inline int fabric(Asset& a, int base, int shade, int top, float topAmt = .4f) {
    Material m = cloth(rgb(base), rgb(shade));
    m.top = rgb(top);
    m.topAmt = topAmt;
    m.topNoise = 3;
    m.edge = .22f;
    return a.mat(m);
}
inline int teamCloth(Asset& a, int grey, int shade) {
    Material m = cloth(rgb(grey), rgb(shade));
    m.team = true;
    m.edge = .2f;
    return a.mat(m);
}

// ------------------------------------------------------------------ frames
// Local coordinates of p in a frame at `o` whose +Y runs along `dir` and whose +Z is close to `normal`.
inline v3 into(v3 p, v3 o, v3 dir, v3 normal) {
    v3 y = normalize(dir);
    v3 z = normalize(normal - y * dot(normal, y));
    v3 q = p - o;
    return {dot(q, cross(y, z)), dot(q, y), dot(q, z)};
}
// A strip that starts along +Y and curls toward +Z by `deg` over `len`: returns {x, arc length, height}.
inline v3 uncurl(v3 p, float len, float deg) {
    if (std::fabs(deg) < .5f) return p;
    float R = len / (std::fabs(deg) * DEG), g = deg > 0 ? 1.f : -1.f;
    float vy = p.y, vz = R - p.z * g;
    float phi = std::atan2(vy, vz);
    return {p.x, phi * R, (R - std::sqrt(vy * vy + vz * vz)) * g};
}
inline v3 curlEnd(float len, float deg) {  // where uncurl()'s strip ends
    if (std::fabs(deg) < .5f) return {0, len, 0};
    float th = std::fabs(deg) * DEG, R = len / th, g = deg > 0 ? 1.f : -1.f;
    return {0, R * std::sin(th), g * R * (1 - std::cos(th))};
}

// ------------------------------------------------------------------ leaf plate
// A pointed, keeled armour leaf growing along +Y with its face toward +Z. `belly` is where it is widest.
struct Leaf {
    float len = .3f, w = .08f, curl = 0, keel = .3f, th = .009f, belly = .35f, base = .7f;
};
struct LeafD {
    float d, edge, u, x, n;  // edge = distance inside the outline
};
inline LeafD leaf(v3 p, const Leaf& L) {
    v3 q = uncurl(p, L.len, L.curl);
    float u = q.y / L.len, x = std::fabs(q.x);
    float uc = sat(u), hw, slope;
    if (uc < L.belly) {
        float t = uc / L.belly;
        hw = L.w * mixf(L.base, 1, t * (2 - t));
        slope = .3f;
    } else {
        float t = (uc - L.belly) / (1 - L.belly);
        hw = L.w * (1 - t * t * .55f - t * .45f);
        slope = L.w * 1.5f / (L.len * (1 - L.belly));
    }
    float out = std::max((x - hw) / std::sqrt(1 + slope * slope), std::max(-q.y, (q.y - L.len) * .7f));
    float n = (q.z + L.keel * x) / std::sqrt(1 + L.keel * L.keel);
    float taper = L.th * mixf(1.f, .55f, uc);
    return {std::max(out, std::fabs(n) - taper) * .92f, -out, u, q.x, n};
}
inline D leafD(v3 p, const Leaf& L, int face, int rim, int keel, float rimW = .012f) {
    LeafD l = leaf(p, L);
    int m = l.edge < rimW ? rim : std::fabs(l.x) < rimW * .55f ? keel : face;
    return {l.d, m};
}

// Cut gem: an elongated octahedron in a raised bezel, facing +Z.
inline D gem(v3 p, float w, float h, int rim, int stone) {
    float k = (std::fabs(p.x) / w + std::fabs(p.y) / h - 1) * w * h / std::sqrt(w * w + h * h);
    float b = std::max(k, std::fabs(p.z) - .012f + .4f * std::max(k + .015f, 0.f));
    D r{b - .003f, rim};
    return U(r, octa(v3(p.x, p.y * w / h, p.z - .01f), w * .66f), stone);
}

// ------------------------------------------------------------------ post-interpolation limbs
// Controls travel in the channels that IK overwrites, so no helper bones are exported:
//   hand.pos = wrist target        hand.rot = weapon direction (x100)
//   fore.rot = weapon face normal  arm.rot  = hinge hint (elbow axis)
//   foot.pos = ankle target        foot.rot = world euler      thigh.rot = knee axis
struct Limbs {
    float tilt = 35;             // degrees the weapon leans from square toward the knuckles
    int edge[2] = {1, 1};        // [left, right]: which way round the hand turns in the blade's plane
    bool arms = true;
};
inline void handTo(const Asset& a, Pose& p, int s, v3 at, v3 dir, v3 face, v3 hinge) {
    std::string x = sfx(s);
    p.pos[a.boneIndex("hand" + x)] = at;
    p.rot[a.boneIndex("hand" + x)] = normalize(dir) * 100.f;
    p.rot[a.boneIndex("fore" + x)] = normalize(face) * 100.f;
    p.rot[a.boneIndex("arm" + x)] = normalize(hinge) * 100.f;
}
inline void footTo(const Asset& a, Pose& p, int s, v3 ankle, float yaw = 0, float pitch = 0, float kneeOut = 0, float roll = 0) {
    std::string x = sfx(s);
    p.pos[a.boneIndex("foot" + x)] = ankle;
    p.rot[a.boneIndex("foot" + x)] = {pitch, yaw, roll};
    p.rot[a.boneIndex("thigh" + x)] = rotY(yaw + s * kneeOut) * v3(100, 0, 0);
}
// How far a pitched foot must rise so that its toe (or heel) just touches the ground.
inline float soleLift(float pitch, float toe, float heel, float sole) {
    float c = std::cos(pitch * DEG), n = std::sin(std::fabs(pitch) * DEG);
    return std::max(0.f, (pitch > 0 ? toe : heel) * n + sole * c - sole);
}
// Ankle height that rests a foot of any pitch on the ground (instep is the height of its upper side).
inline float ankleFloor(float pitch, float toe, float heel, float sole, float instep) {
    float c = std::cos(pitch * DEG), n = std::sin(pitch * DEG);
    return (n > 0 ? toe * n : -heel * n) + (c > 0 ? sole * c : -instep * c);
}
inline void solveLimbs(const Asset& a, Pose& p, const Limbs& L) {
    const v3 O{0.f};
    for (int s : {-1, 1}) {
        std::string x = sfx(s);
        int f = a.boneIndex("foot" + x), t = a.boneIndex("thigh" + x);
        v3 ankle = p.pos[f], fe = p.rot[f], knee = normalize(p.rot[t]);
        p.pos[f] = O;
        ik(a, p, "thigh" + x, "shin" + x, "foot" + x, ankle, +1, knee);
        orient(a, p, "foot" + x, euler(fe));
        if (!L.arms) continue;
        int h = a.boneIndex("hand" + x), e = a.boneIndex("fore" + x), u = a.boneIndex("arm" + x);
        v3 at = p.pos[h], B = normalize(p.rot[h]), N = p.rot[e], hinge = normalize(p.rot[u]);
        p.pos[h] = O;
        ik(a, p, "arm" + x, "fore" + x, "hand" + x, at, -1, hinge);
        N = normalize(N - B * dot(N, B));
        v3 S = cross(N, B) * (float)L.edge[s > 0];
        float c = std::cos(L.tilt * DEG), n = std::sin(L.tilt * DEG);
        v3 down = B * n + S * c;                      // the way the knuckles point (hand -Y)
        v3 z = normalize(B - down * dot(B, down));    // thumb side of the fist (hand +Z)
        v3 y = -down;
        orient(a, p, "hand" + x, m3{cross(y, z), y, z});
    }
}

// Interior support points of the trunk; `lowest` projects them on the vertical axis of a pose. Bones whose
// name starts with one of `skip` (those that IK places, and what they carry) do not count.
struct Ground {
    std::vector<std::vector<v3>> pts;
    Ground(const Asset& a, const std::vector<std::string>& skip, float step = .02f) : pts(a.bones.size()) {
        for (const Part& q : a.parts) {
            const Bone& b = a.bones[q.bone];
            bool no = b.dyn || !q.tag.empty();
            for (const auto& s : skip) no |= b.name.rfind(s, 0) == 0;
            if (no) continue;
            for (float x = q.lo.x; x < q.hi.x; x += step)
                for (float y = q.lo.y; y < q.hi.y; y += step)
                    for (float z = q.lo.z; z < q.hi.z; z += step) {
                        float d = q.fn({x, y, z}).d;
                        if (d <= 0 && d > -step) pts[q.bone].push_back({x, y, z});
                    }
        }
    }
    float lowest(const Asset& a, const Pose& p) const {
        float low = 1e5f;
        for (size_t i = 0; i < pts.size(); i++) {
            if (pts[i].empty()) continue;
            Xf w = fk(a, p, (int)i);
            v3 up = transpose(w.r) * v3(0, 1, 0);
            for (v3 q : pts[i]) low = std::min(low, dot(up, q) + w.t.y);
        }
        return low;
    }
};
}  // namespace mkt
