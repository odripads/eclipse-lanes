// Shared kit for Bramgar, his True Form and his Spirit Bear: layered fur made of overlapping tufts,
// hair locks, leaves, glowing claws, engraved bronze, and one bear head used by both bears.
//
// Fur is a shingle pattern on a (u, v) chart of the body: u counts tufts around it, v counts rows along
// the lie of the fur. Each tuft is a pointed tongue that rises toward its tip and overlaps the next row,
// so the surface breaks into real fur masses; strands inside a tuft only pick the paint (dark roots,
// light tips). Anything that should break the outline is a separate `lock`.
#pragma once
#include "kit_fighters.h"

namespace wild {
using namespace kitf;

// ------------------------------------------------------------------ materials
inline Material furMat(v3 c, v3 c2) {
    Material m = skin(c, c2);
    m.vary = 0.3f;
    m.varyScale = 4.f;
    m.grain = 0.08f;
    m.grainScale = 90;
    m.spec = 0.05f;
    m.gloss = 5;
    m.edge = 0.5f;
    m.wrap = 0.45f;
    return m;
}
inline Material hairMat(v3 c, v3 c2) {
    Material m = furMat(c, c2);
    m.gloss = 9;
    m.grain = 0.1f;
    m.edge = 0.55f;
    return m;
}
inline Material bronzeMat(v3 c = rgb(0xa27a3e), v3 patina = rgb(0x5f6a48)) {
    Material m = metal(c, 22, 0.7f, 0.95f);
    m.albedo2 = patina;
    m.vary = 0.5f;
    m.varyScale = 6.5f;
    m.grain = 0.08f;
    return m;
}
inline Material leafMat(v3 c, v3 c2, v3 top) {
    Material m = cloth(c, c2);
    m.top = top;
    m.topAmt = 0.4f;
    m.topNoise = 5.f;
    m.vary = 0.5f;
    m.varyScale = 8;
    m.grain = 0.1f;
    m.edge = 0.6f;
    m.gloss = 10;
    return m;
}
inline Material woodMat(v3 c, v3 c2) {
    Material m = leather(c);
    m.albedo2 = c2;
    m.vary = 0.55f;
    m.varyScale = 7;
    m.grain = 0.14f;
    m.edge = 0.7f;
    m.gloss = 8;
    return m;
}
inline Material teamMat(v3 c = rgb(0xdadada), v3 c2 = rgb(0x8e8e8e)) {
    Material m = cloth(c, c2);
    m.team = true;
    m.edge = 0.6f;
    m.grain = 0.08f;
    return m;
}

// ------------------------------------------------------------------ fur
struct Tuft {
    float h = 0;   // relief 0..~1
    float t = 0;   // 0 at the root, 1 at the tip
    float du = 0;  // offset from the tuft's centre line (columns)
    float e = 0;   // distance to the tuft's edge (columns)
    uint32_t id = 0;
};
// N > 0: u wraps after N columns.
inline Tuft tufts(float u, float v, int N, uint32_t seed, float len = 1.9f, float wide = 0.68f, float soft = 0.2f) {
    Tuft b;
    int r0 = (int)std::floor(v);
    for (int r = r0 - 2; r <= r0; r++) {
        float off = (r & 1) * 0.5f;
        int c0 = (int)std::floor(u - off + 0.5f);
        for (int c = c0 - 1; c <= c0 + 1; c++) {
            uint32_t id = hash3i(N > 0 ? ((c % N) + N) % N : c, r, 3, seed);
            float j1 = hashf(id), j2 = hashf(hash32(id ^ 0x51u)), j3 = hashf(hash32(id ^ 0xa7u));
            float t = (v - r - 0.35f * j3) / (len * (0.8f + 0.4f * j1));
            if (t <= 0 || t >= 1) continue;
            float uc = c + off + (j2 - 0.5f) * (0.2f + 0.6f * t);
            float w = wide * std::pow(1.f - t, 0.62f);
            float du = u - uc, e = w - std::fabs(du);
            if (e <= 0) continue;
            float q = du / w;
            float h = (0.28f + 0.72f * t) * (1.f - 0.4f * q * q) * smoothstep(0.f, soft, e) * (0.78f + 0.44f * j2);
            if (h > b.h) b = {h, t, du, e, id};
        }
    }
    return b;
}
// Five painted fur tones, roots to tips.
struct Tones {
    int t[5];
    int at(float k) const { return t[std::max(0, std::min(4, (int)std::floor(k * 5.f)))]; }
};
struct Fur {
    Tones c;
    float amp = 0.005f;   // relief (m): small on purpose; the tufts are paint, the big masses are locks
    uint32_t seed = 1;
    float lift = 0.f;     // shifts every tone (-: darker underside, +: sunlit back)
    float strands = 7.f;  // strands across a tuft
};
// Fur on a base distance d at chart position (u, v).
inline D furry(float d, float u, float v, int N, const Fur& f, float len = 1.9f, float wide = 0.68f) {
    if (std::fabs(d) > f.amp * 2.f + 0.04f) return {d - f.amp * 0.5f, f.c.t[2]};
    Tuft T = tufts(u, v, N, f.seed, len, wide, 0.3f);
    float s = hashf(hash32(T.id ^ (uint32_t)(int)std::floor(T.du * f.strands + 40.f) * 0x9e37u));
    float own = hashf(hash32(T.id ^ 0x77u));
    // only the last half of a tuft shows; it runs from the shadow of the tuft above to a lit tip
    float k = 0.2f + 0.62f * sat((T.t - 0.34f) / 0.52f) + 0.36f * (s - 0.5f) + 0.2f * (own - 0.5f) - 0.28f * smoothstep(0.1f, 0.f, T.e) + f.lift;
    if (T.h <= 0) k = 0.1f;
    return {d - f.amp * T.h, f.c.at(k)};
}
// Fur wrapped around an axis: `ang` in radians, n tufts around, `v` metres along the lie, `row` metres.
inline D furWrap(float d, float ang, float v, int n, float row, const Fur& f, float len = 1.9f) {
    return furry(d, (ang / (2 * PI) + 0.5f) * n, v / row, n, f, len);
}
// Limb (hanging along -Y): fur lies downward.
inline D furLimb(float d, v3 p, int n, float row, const Fur& f, float len = 1.9f) {
    return furWrap(d, std::atan2(p.x, p.z), -p.y + 8.f, n, row, f, len);
}

// Painted strands along a direction: -1..1.
inline float strand(v3 p, v3 dir, float freq = 75.f, uint32_t seed = 5) {
    v3 s = normalize(std::fabs(dir.y) < 0.9f ? cross(dir, v3(0, 1, 0)) : cross(dir, v3(1, 0, 0)));
    v3 t = cross(s, dir);
    return gnoise(v3(dot(p, s) * freq, dot(p, t) * freq, dot(p, dir) * freq * 0.09f), seed) * 1.6f;
}

// A flattened curved lock from a over m to b (a hair strand, a fur spike). r = half width at the root,
// n = the flat side's normal, s = how many times thinner than wide.
inline float lock(v3 p, v3 a, v3 m, v3 b, float r, v3 n, float s = 1.8f, float tip = 0.16f) {
    v3 c = (a + b) * 0.5f;
    float bound = length(p - c) - (length(b - a) * 0.5f + length(m - c) * 0.5f + r);
    if (bound > 0.05f) return bound;
    n = normalize(n);
    auto S = [&](v3 q) { return q + n * (dot(q, n) * (s - 1.f)); };
    float d = rcone3(S(p), S(a), S(m), S(b), r, r * 0.76f, r * tip, r * 0.3f);
    return d / s * 1.15f;
}
inline D lockD(v3 p, v3 a, v3 m, v3 b, float r, v3 n, const Tones& c, float s = 1.8f, uint32_t seed = 5, float lift = 0) {
    float d = lock(p, a, m, b, r, n, s);
    if (d > 0.03f) return {d, c.t[2]};
    v3 dir = normalize(b - a), side = normalize(cross(dir, n));
    float t = sat(dot(p - a, dir) / std::max(1e-4f, dot(b - a, dir)));
    v3 ctr = mix(mix(a, m, sat(t * 2)), b, sat(t * 2 - 1));
    float u = dot(p - ctr, side) / (r * (1.1f - 0.75f * t));   // -1..1 across
    float str = hashf(hash32((uint32_t)(int)std::floor(u * 4.f + 50.f) * 0x9e37u ^ seed));
    float k = 0.22f + 0.6f * t + 0.36f * (str - 0.5f) - 0.28f * smoothstep(0.65f, 1.1f, std::fabs(u)) + lift;
    return {d, c.at(k)};
}

// ------------------------------------------------------------------ leaves
// Leaf outlines in the XY plane: the stem at the origin, the tip at y = L.
inline float leafSimple2(v2 p, float L, float W) {
    const v2 o[] = {{0, 0}, {W * 0.62f, L * 0.16f}, {W, L * 0.42f}, {W * 0.66f, L * 0.74f}, {0, L},
                    {-W * 0.66f, L * 0.74f}, {-W, L * 0.42f}, {-W * 0.62f, L * 0.16f}};
    return poly2(p, o, 8);
}
// Autumn leaf: five pointed lobes.
inline float leafMaple2(v2 p, float L) {
    v2 q{std::fabs(p.x) / L, p.y / L};
    static const v2 o[] = {{-0.03f, 0.f}, {0.1f, 0.1f},   {0.36f, 0.04f}, {0.3f, 0.22f}, {0.56f, 0.42f}, {0.3f, 0.46f},
                           {0.33f, 0.66f}, {0.15f, 0.62f}, {0.0f, 1.f},   {-0.03f, 1.f}};
    return poly2(q, o, 10) * L;
}
struct Leaf {
    v3 at;        // stem
    v3 dir;       // where the tip points
    v3 up;        // outer face normal (roughly)
    float L = 0.12f, W = 0.045f;
    int mat = 0, vein = 0;
    bool maple = false;
    float th = 0.0065f;
    float curl = 0.14f;  // how far the tip lifts toward `up`
};
inline D leafD(v3 p, const Leaf& l) {
    if (length2(p - l.at) > (l.L + 0.06f) * (l.L + 0.06f)) return {length(p - l.at) - l.L, l.mat};
    v3 y = normalize(l.dir), z = normalize(l.up - y * dot(l.up, y)), x = cross(y, z);
    v3 q = p - l.at;
    q = {dot(q, x), dot(q, y), dot(q, z)};
    float t = sat(q.y / l.L);
    float zc = l.curl * l.L * (t * t - 0.15f) - 0.35f * std::fabs(q.x) * (l.maple ? 0.5f : 1.f);
    float d2 = (l.maple ? leafMaple2(v2(q.x, q.y), l.L) : leafSimple2(v2(q.x, q.y), l.L, l.W)) + 0.002f;
    float d = (extrude(d2, q.z - zc, l.th) - 0.002f) * 0.85f;
    bool vein = std::fabs(q.x) < 0.0032f;
    if (l.maple) vein = vein || (std::fabs(std::fabs(q.x) - (q.y - 0.16f * l.L) * 1.25f) < 0.004f && q.y > 0.16f * l.L);
    return {d, (vein && d2 < -0.006f) ? l.vein : l.mat};
}

// ------------------------------------------------------------------ claws, fangs, bronze
// A curved claw from a, bending through m to the point b.
inline float claw(v3 p, v3 a, v3 m, v3 b, float r) { return rcone3(p, a, m, b, r, r * 0.8f, r * 0.12f, r * 0.4f); }
inline D clawD(v3 p, v3 a, v3 m, v3 b, float r, int glowM, int deepM, int root) {
    float d = claw(p, a, m, b, r);
    float t = dot(p - a, b - a) / length2(b - a);
    return {d, t < 0.1f ? root : (t < 0.45f ? deepM : glowM)};
}
// Scrollwork: a spiral groove of the given pitch around c (2D field, |field| < w is the line).
inline float spiral2(v2 p, float pitch, float R, float phase = 0) {
    float r = length(p), a = std::atan2(p.y, p.x) + phase;
    float k = r / pitch - a / (2 * PI);
    float f = std::fabs(k - std::floor(k + 0.5f)) * pitch;
    return std::max(f, r - R);
}
// A plate lying on a body: `shell` = distance to that body, `d2` = the plate's 2D outline, top face at
// `off`. It is solid down to `deep` below the body's surface, so no hidden inner sheet is ever meshed.
inline D plateD(float shell, float d2, float off, float rim, int face, int rimM, float deep = 0.03f, float rise = 0.007f) {
    float edge = smoothstep(rim * 1.3f, rim * 0.75f, -d2);
    float d = smax(std::max(shell - off - rise * edge, -(shell + deep)), d2, 0.006f) * 0.9f;
    return {d, -d2 < rim ? rimM : face};
}

// ------------------------------------------------------------------ the bear's head
struct BearMats {
    Tones fur;
    Tones muz;
    int nose, mouth, tongue, tooth, glow, glowDeep, bronze, bronzeHi, engrave;
};
// The bare skull's shape, for plates lying on it. Head space: origin at the neck joint, facing +Z.
inline float bearSkull(v3 p) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.055f, 0.085f), {0.185f, 0.165f, 0.205f});
    d = smin(d, ellipsoid(p - v3(0, 0.125f, 0.15f), {0.125f, 0.085f, 0.13f}), 0.05f);      // forehead
    d = smin(d, ellipsoid(q - v3(0.12f, -0.015f, 0.095f), {0.095f, 0.115f, 0.135f}), 0.04f);  // cheeks
    d = smin(d, ellipsoid(q - v3(0.072f, 0.118f, 0.225f), {0.05f, 0.026f, 0.048f}), 0.03f);   // brow
    return d;
}
inline float bearMuzzle(v3 p) {
    v3 q = mirrorX(p);
    float d = rcone(v3(p.x, p.y * 1.06f, p.z), {0, 0.03f, 0.2f}, {0, 0.004f, 0.385f}, 0.108f, 0.07f);
    d = smin(d, ellipsoid(q - v3(0.042f, -0.03f, 0.375f), {0.045f, 0.043f, 0.075f}), 0.02f);
    return d;
}
// s = scale. `plate` adds the bronze skull-plate.
inline D bearHead(v3 p0, const BearMats& m, float s, bool plate, uint32_t seed) {
    v3 p = p0 / s, q = mirrorX(p);
    Fur f{m.fur, 0.003f, seed};
    float skull = bearSkull(p), muz = bearMuzzle(p);
    float d = smin(skull, muz, 0.05f);
    float ang = std::atan2(p.x, p.y - 0.02f);
    D r = furWrap(d, ang, -p.z * 0.95f + 0.25f * std::fabs(ang) * 0.12f + 4.f, 18, 0.05f, f);
    // short paler fur on the muzzle, with a darker bridge
    float mz = p.z - 0.262f - 0.02f * gnoise(p * 26.f, seed) - 0.1f * std::max(0.f, p.y - 0.02f);
    if (mz > 0) {
        float str = strand(p, v3(0, 0.2f, -1), 70.f, seed);
        r.d = d;
        r.m = m.muz.at(0.6f + 0.3f * str - 0.45f * smoothstep(0.02f, -0.06f, p.y) - 0.2f * smoothstep(0.05f, 0.f, mz));
        if (p.y > 0.055f && std::fabs(p.x) < 0.03f + 0.01f * str) r.m = m.fur.at(0.5f + 0.3f * str);
    }
    // ears: round, cupped, with tufted rims
    v3 e = rot(q - v3(0.142f, 0.195f, 0.02f), {-12, 24, -24});
    float ear = ellipsoid(e, {0.068f, 0.074f, 0.034f});
    D er{ear, m.fur.at(0.55f + 0.35f * strand(p, v3(0, 1, 0.1f), 60.f, seed + 3))};
    er = SSub(er, ellipsoid(e - v3(0, -0.004f, 0.034f), {0.044f, 0.05f, 0.026f}), 0.008f);
    if (e.z > 0.0f && length(v2(e.x / 0.046f, (e.y + 0.004f) / 0.052f)) < 1.f) er.m = m.muz.at(0.1f + 0.35f * strand(p, v3(0, 1, 0.1f), 60.f, seed + 4) + 5.f * std::max(0.f, length(v2(e.x, e.y)) - 0.02f));
    r = SU(r, er, 0.018f);
    // deep-set glowing eyes: an angry wedge under the brow, rimmed dark
    v3 ey = rot(q - v3(0.083f, 0.08f, 0.287f), {-8, 34, -18});
    float er2 = length(v2(ey.x / 0.043f, (ey.y + 0.002f) / 0.026f));
    if (er2 < 1.f && std::fabs(ey.z) < 0.05f) r.m = m.nose;
    float eye = ellipsoid(ey - v3(0, -0.001f, 0), {0.033f, 0.0165f, 0.015f});
    r = U(r, eye, m.glow);
    r = SU(r, rcone(q, {0.046f, 0.098f, 0.3f}, {0.122f, 0.124f, 0.25f}, 0.017f, 0.021f), m.fur.at(0.12f + 0.25f * strand(p, v3(0.8f, 0.2f, -0.5f), 60.f, seed)), 0.025f);
    // nose
    float nz = ellipsoid(p - v3(0, 0.032f, 0.442f), {0.046f, 0.032f, 0.03f});
    nz = smin(nz, ellipsoid(p - v3(0, 0.008f, 0.447f), {0.024f, 0.026f, 0.022f}), 0.012f);
    D n{nz, m.nose};
    n = Sub(n, ellipsoid(q - v3(0.023f, 0.026f, 0.468f), {0.012f, 0.0095f, 0.014f}));
    r = U(r, n);
    // the open underside of the upper jaw: palate, gums, fangs
    float cut = ellipsoid(p - v3(0, -0.1f, 0.3f), {0.072f, 0.05f, 0.15f});
    r = Carve(r, cut, m.mouth);
    r = U(r, claw(q, {0.044f, -0.045f, 0.395f}, {0.047f, -0.08f, 0.403f}, {0.044f, -0.118f, 0.394f}, 0.0145f), m.tooth);
    for (int i = 0; i < 4; i++) {
        float z = 0.35f - 0.034f * i;
        r = U(r, rcone(q, {0.056f, -0.047f, z}, {0.055f, -0.078f + 0.004f * i, z}, 0.0115f, 0.004f), m.tooth);
    }
    r = U(r, rcone(q, {0.015f, -0.04f, 0.418f}, {0.015f, -0.063f, 0.42f}, 0.0095f, 0.005f), m.tooth);
    // cheek ruff: long locks sweeping back and down
    struct L {
        v3 a, m, b;
        float r;
    };
    static const L locks[] = {
        {{0.13f, 0.04f, 0.14f}, {0.2f, 0.02f, 0.05f}, {0.235f, -0.02f, -0.07f}, 0.045f},
        {{0.145f, -0.03f, 0.15f}, {0.205f, -0.07f, 0.07f}, {0.225f, -0.14f, -0.03f}, 0.047f},
        {{0.12f, -0.07f, 0.17f}, {0.165f, -0.13f, 0.1f}, {0.17f, -0.215f, 0.03f}, 0.046f},
        {{0.06f, -0.08f, 0.14f}, {0.08f, -0.16f, 0.09f}, {0.085f, -0.25f, 0.01f}, 0.045f},
        {{0.15f, 0.09f, 0.04f}, {0.195f, 0.1f, -0.05f}, {0.21f, 0.085f, -0.15f}, 0.046f},
        {{0.08f, 0.17f, 0.03f}, {0.1f, 0.205f, -0.06f}, {0.105f, 0.2f, -0.17f}, 0.048f},
    };
    int li = 0;
    for (const L& l : locks) {
        v3 nrm = normalize(l.a - v3(0, 0.02f, l.a.z));
        r = SU(r, lockD(q, l.a, l.m, l.b, l.r, nrm, m.fur, 1.6f, seed + 11u * li++), 0.02f);
    }
    if (plate) {
        // bronze skull-plate: a spade over the forehead, wings over the brows, a spine to the crown
        static const v2 o[] = {{-0.02f, 0.305f}, {0.03f, 0.262f},  {0.04f, 0.2f},   {0.1f, 0.222f},  {0.15f, 0.16f},
                               {0.126f, 0.098f}, {0.08f, 0.07f},   {0.068f, -0.02f}, {0.0f, -0.105f}, {-0.02f, -0.105f}};
        float d2 = poly2(v2(q.x, q.z), o, 10);
        d2 = std::max(d2, 0.055f - p.y);
        float sh = smin(skull, muz, 0.05f);
        D pl = plateD(sh, d2, 0.02f, 0.012f, m.bronze, m.bronzeHi, 0.02f);
        float keel = smax(sh - 0.036f + 0.9f * q.x, d2 + 0.014f, 0.006f) * 0.75f;   // a ridge down the middle
        pl = U(pl, keel, m.bronzeHi);
        float sc = spiral2(v2(q.x - 0.094f, q.z - 0.152f), 0.021f, 0.036f, 1.2f);
        if (sc < 0.0036f && pl.m == m.bronze) pl.m = m.engrave;
        if (std::fabs(q.x * 0.8f + q.z - 0.06f) < 0.004f && q.x < 0.055f && pl.m == m.bronze) pl.m = m.engrave;
        r = U(r, pl);
    }
    r.d *= s;
    return r;
}
// Lower jaw. Jaw space: the hinge at the origin (head space (0, -0.06, 0.1) * s), closed at rest.
inline D bearJaw(v3 p0, const BearMats& m, float s, uint32_t seed) {
    v3 p = p0 / s, q = mirrorX(p);
    float d = rcone(p, {0, -0.022f, 0.03f}, {0, -0.022f, 0.245f}, 0.078f, 0.047f);
    d = smin(d, ellipsoid(p - v3(0, -0.052f, 0.24f), {0.042f, 0.034f, 0.05f}), 0.02f);
    D r{d, m.muz.at(0.35f + 0.3f * strand(p, v3(0, 0.2f, -1), 70.f, seed))};
    if (p.z < 0.15f + 0.03f * gnoise(p * 28.f, seed)) {
        Fur f{m.fur, 0.003f, seed};
        r = furWrap(d, std::atan2(p.x, -p.y), -p.z + 4.f, 10, 0.05f, f);
    }
    // the mouth's floor, gums and tongue
    float top = p.y - 0.004f + 0.012f * sat((p.z - 0.12f) / 0.1f);
    r = {smax(r.d, top, 0.008f), top > -0.008f ? m.mouth : r.m};
    float tg = ellipsoid(p - v3(0, 0.003f, 0.165f), {0.034f, 0.014f, 0.095f});
    r = U(r, tg, m.tongue);
    r = U(r, claw(q, {0.032f, -0.012f, 0.262f}, {0.035f, 0.02f, 0.272f}, {0.033f, 0.048f, 0.266f}, 0.0125f), m.tooth);
    for (int i = 0; i < 3; i++) {
        float z = 0.225f - 0.034f * i;
        r = U(r, rcone(q, {0.045f, -0.008f, z}, {0.044f, 0.018f, z}, 0.01f, 0.004f), m.tooth);
    }
    // chin beard
    r = SU(r, lockD(q, {0.018f, -0.06f, 0.2f}, {0.022f, -0.11f, 0.185f}, {0.012f, -0.165f, 0.15f}, 0.034f, {0, 0, 1}, m.fur, 1.5f, seed), 0.015f);
    r.d *= s;
    return r;
}
constexpr float JAW_Y = -0.05f, JAW_Z = 0.1f;

// One set of bear materials for both bears.
inline Tones tones(Asset& a, std::initializer_list<uint32_t> c, bool hair = false) {
    Tones t;
    int i = 0;
    for (uint32_t h : c) {
        v3 k = rgb(h);
        t.t[i++] = a.mat(hair ? hairMat(k, k * 0.82f) : furMat(k, k * 0.82f));
    }
    return t;
}
inline Tones leafTones(Asset& a, std::initializer_list<uint32_t> c, bool team = false) {
    Tones t;
    int i = 0;
    for (uint32_t h : c) {
        v3 k = rgb(h);
        Material m = leafMat(k, k * 0.8f, k * 1.12f);
        m.team = team;
        t.t[i++] = a.mat(m);
    }
    return t;
}
inline BearMats bearMats(Asset& a, Tones fur, Tones muz) {
    BearMats m;
    m.fur = fur;
    m.muz = muz;
    Material n = leather(rgb(0x2a2220));
    n.gloss = 50;
    n.spec = 0.6f;
    m.nose = a.mat(n);
    m.mouth = a.mat(skin(rgb(0x7a2f2b), rgb(0x4a1c1c)));
    m.tongue = a.mat(skin(rgb(0xb8635c), rgb(0x8e4642)));
    m.tooth = a.mat(skin(rgb(0xe0d4b4), rgb(0xb09a70)));
    m.glow = a.mat(glow(rgb(0x7dff4e), 2.4f, 0.8f, true));
    Material gd = glow(rgb(0x2fa838), 1.1f, 0.5f, true);
    m.glowDeep = a.mat(gd);
    m.bronze = a.mat(bronzeMat());
    m.bronzeHi = a.mat(metal(rgb(0xd0a558), 30, 0.85f, 0.9f));
    m.engrave = a.mat(flat(rgb(0x4a3a20)));
    return m;
}

// Model-space basis: Y along `up`, Z as close to `fwd` as possible.
inline m3 basisYZ(v3 up, v3 fwd) {
    v3 y = normalize(up), z = normalize(fwd - y * dot(fwd, y));
    return m3{cross(y, z), y, z};
}

// An antler: a curved main beam with tines. Local frame: rooted at the origin, rising along +Y, sweeping out
// along +X and back along -Z. `L` = beam length.
inline float antlerShape(v3 p, float L, float r) {
    p = p / L;
    r /= L;
    const v3 b[] = {{0, -0.04f, 0}, {0.2f, 0.16f, -0.12f}, {0.43f, 0.34f, -0.16f}, {0.6f, 0.6f, -0.1f}, {0.6f, 0.9f, 0.0f}};
    const float w[] = {1.f, 0.88f, 0.74f, 0.55f, 0.26f};
    float d = 1e9f;
    for (int i = 0; i < 4; i++) d = smin(d, rcone(p, b[i], b[i + 1], r * w[i], r * w[i + 1]), r * 0.4f);
    d = smin(d, rcone(p, b[1], {0.2f, 0.34f, 0.16f}, r * 0.66f, r * 0.24f), r * 0.5f);              // brow tine
    d = smin(d, rcone(p, b[2], {0.36f, 0.68f, -0.02f}, r * 0.64f, r * 0.24f), r * 0.5f);            // middle
    d = smin(d, rcone(p, {0.52f, 0.48f, -0.13f}, {0.84f, 0.62f, -0.12f}, r * 0.56f, r * 0.24f), r * 0.5f);   // outer
    d = smin(d, rcone(p, b[3], {0.8f, 0.86f, -0.16f}, r * 0.5f, r * 0.24f), r * 0.4f);
    d = smin(d, ellipsoid(p, v3(1.35f, 0.7f, 1.35f) * r), r * 0.3f);                                // burr
    return d * L;
}
inline D antlerD(v3 p, float L, float r, int bone, int tip) {
    float d = antlerShape(p, L, r);
    return {d, p.y > L * 0.56f || p.z > L * 0.06f ? tip : bone};
}

// Leaf shingles painted on a cloak: pointed leaves with a midrib, hanging down `v`. Five tones, or the
// orange ones for the odd autumn leaf. Returns the material; *rel gets a small relief.
struct LeafTones {
    Tones c;
    int autumn[2];
    float autumnShare = 0.14f;
};
inline int leafShingles(float u, float v, int N, uint32_t seed, const LeafTones& c, float* rel, float lift = 0) {
    Tuft T = tufts(u, v, N, seed, 1.85f, 0.74f, 0.16f);
    float r1 = hashf(hash32(T.id ^ 0x3du)), r2 = hashf(hash32(T.id ^ 0x91u));
    if (rel) *rel = T.h;
    if (T.h <= 0) return c.c.t[0];
    float k = 0.3f + 0.5f * sat((T.t - 0.34f) / 0.5f) + 0.4f * (r1 - 0.5f) - 0.4f * smoothstep(0.11f, 0.f, T.e) + lift;
    float side = std::fabs(T.du) - 0.12f * std::fabs(std::sin((T.t * 9.f - std::fabs(T.du) * 5.f) * PI));
    if (std::fabs(T.du) < 0.035f || (T.e > 0.1f && std::fabs(side) < 0.0f)) k += 0.22f;                 // midrib
    if (std::fabs(std::sin((T.t * 7.f - std::fabs(T.du) * 3.2f) * PI)) < 0.12f) k -= 0.13f;             // side veins
    if (r2 < c.autumnShare) return k > 0.42f ? c.autumn[1] : c.autumn[0];
    return c.c.at(k);
}

// A hanging sheet of big overlapping leaves (cloaks, loincloths). Hinge at the origin, hanging along -Y, the
// outer side toward out*Z. Half width hw0 at the top, hw1 at the hem; `wrap` bends its sides back around the body.
// Tiers are wedges that lift toward their pointed tips, so the sheet is one closed solid with a ragged outline.
struct Sheet {
    float hw0, hw1, len;
    int tiers, cols;
    float wrap = 0.5f, out = 1.f;
    uint32_t seed = 1;
    float lift = 0.f;     // tone shift
    float thick = 0.026f; // how far the tips stand off
    float wave = 0.012f;
};
inline D leafSheet(v3 p, const Sheet& S, const LeafTones& c) {
    float u = sat(-p.y / S.len), hw = mixf(S.hw0, S.hw1, u);
    float z = p.z * S.out + S.wrap * p.x * p.x - S.wave * std::sin(p.x / S.hw1 * 5.f + S.seed) * u;
    float rowH = S.len / S.tiers;
    float bound = std::max(std::max(std::fabs(p.x) - hw - 0.03f, std::max(p.y - 0.04f, -S.len * 1.1f - p.y)), std::fabs(z) - 0.06f);
    if (bound > 0.05f) return {bound * 0.8f, c.c.t[2]};
    D r = NONE;
    for (int i = 0; i < S.tiers; i++) {
        float s = p.x / hw * S.cols * 0.5f + 40.f + 0.5f * ((i + S.seed) & 1);
        int id = (int)std::floor(s);
        float cx = s - id - 0.5f, e = 1.f - 2.f * std::fabs(cx);
        uint32_t h = hash3i(id, i, 7, S.seed);
        float j = hashf(h), j2 = hashf(hash32(h ^ 0x51u)), j3 = hashf(hash32(h ^ 0xb3u));
        float base = -S.len + rowH * (i + 0.75f);
        float hem = base - rowH * (0.55f + 0.5f * j) * std::pow(e, 0.72f);
        float up = p.y - hem;
        float li = 0.004f + S.thick * (0.7f + 0.5f * j2) * sat(1.f - up / (rowH * 1.3f)) * (0.5f + 0.5f * e);
        float d2 = std::max(std::max(-up * 0.7f, p.y - std::min(0.03f, base + rowH * 1.3f)), std::fabs(p.x) - hw);
        float d = smax(std::max(z - li, -0.011f - z), d2, 0.005f) * 0.75f;
        float k = 0.32f + 0.42f * sat(1.f - up / (rowH * 1.3f)) + 0.36f * (j - 0.5f) - 0.34f * smoothstep(0.16f, 0.f, e) + S.lift;
        if (std::fabs(cx) < 0.035f) k += 0.24f;
        else if (std::fabs(std::sin((up / (rowH * 0.36f) - std::fabs(cx) * 4.f) * PI)) < 0.16f) k -= 0.14f;
        int m = j3 < c.autumnShare ? (k > 0.45f ? c.autumn[1] : c.autumn[0]) : c.c.at(k);
        r = U(r, D{d, m});
    }
    return r;
}

// Tiers of leaves wrapped around a body (mantles, kilts). `t` = distance to that body, `ang` = angle around it
// (0 where the leaves are lowest), `up` axis = y. Every tier is a wedge lifting toward its tips.
struct Tiers {
    int n = 4, cols = 13;
    float y0 = 1.2f, step = 0.1f;     // the lowest tier's base line, tier spacing
    float leaf = 0.09f, rise = 0.1f;  // leaf length past the base line; how much the sides ride higher
    float lift = 0.045f, base = 0.022f;
    float wrapTo = 2.1f;              // |ang| where the sheet ends (> pi: closed ring)
    uint32_t seed = 1;
    float tone = 0.f;
    float depth = 0.03f;              // how far it sinks into the body (solid)
};
inline D leafTiers(v3 p, float t, float ang, const Tiers& T, const LeafTones& c) {
    if (t > T.base + T.lift * 1.5f + 0.05f) return {t - T.base - T.lift * 1.4f, c.c.t[2]};
    float aa = std::fabs(ang);
    D r = NONE;
    for (int i = 0; i < T.n; i++) {
        float s = ang / (2 * PI) * T.cols + 40.f + 0.5f * (i & 1);
        int id = (int)std::floor(s);
        float cx = s - id - 0.5f, e = 1.f - 2.f * std::fabs(cx);
        uint32_t h = hash3i(T.wrapTo > PI ? id % T.cols : id, i, 11, T.seed);
        float j = hashf(h), j2 = hashf(hash32(h ^ 0x51u)), j3 = hashf(hash32(h ^ 0xb3u));
        float base = T.y0 + T.step * i + T.rise * smoothstep(0.6f, 2.f, aa) * (1.f - 0.15f * i);
        float hem = base - T.leaf * (0.75f + 0.5f * j) * std::pow(e, 0.75f);
        float up = p.y - hem, run = T.step * 1.6f;
        float li = T.base + T.lift * (1.f + 0.25f * j2) * sat(1.f - up / run) * (0.55f + 0.45f * e);
        float d2 = std::max(-up * 0.75f, p.y - base - run);
        if (T.wrapTo < PI) d2 = std::max(d2, (aa - T.wrapTo) * 0.2f);
        float d = smax(std::max(t - li, -T.depth - t), d2, 0.006f) * 0.75f;
        float k = 0.34f + 0.42f * sat(1.f - up / run) + 0.34f * (j - 0.5f) + 0.05f * i - 0.34f * smoothstep(0.16f, 0.f, e) + T.tone;
        if (std::fabs(cx) < 0.035f) k += 0.24f;
        else if (std::fabs(std::sin((up / (T.step * 0.36f) - std::fabs(cx) * 5.f) * PI)) < 0.16f) k -= 0.14f;
        r = U(r, D{d, j3 < c.autumnShare ? (k > 0.45f ? c.autumn[1] : c.autumn[0]) : c.c.at(k)});
    }
    return r;
}

// A bronze sun with a spiral: Bramgar's sign.
inline D medalD(v3 p, v3 at, v3 ang, float s, const BearMats& m) {
    v3 c = rot(p - at, ang) / s;
    float rad = length(v2(c.x, c.y)), an = std::atan2(c.y, c.x);
    D r{extrude(rad - 0.078f - 0.008f * std::cos(an * 8), c.z, 0.02f) - 0.006f, m.bronze};
    if (std::fabs(rad - 0.062f) < 0.009f) r.m = m.bronzeHi, r.d -= 0.005f;
    else if (rad < 0.054f && spiral2(v2(c.x, c.y), 0.021f, 0.05f) < 0.0036f) r.m = m.engrave;
    r = U(r, ellipsoid(c - v3(0, 0, 0.022f), {0.016f, 0.016f, 0.012f}), m.bronzeHi);
    r.d *= s;
    return r;
}

// Keeps a planted or swinging foot out of the ground between keys: `probes` are the sole's and claws'
// lowest points in foot space. If one sinks, the limb is solved again with the foot lifted by that much,
// keeping the foot's facing and the knee's side.
inline void groundLimb(const Asset& a, Pose& P, const std::string& upper, const std::string& lower, const std::string& foot, int bend,
                       std::initializer_list<v3> probes, float floorY = 0.002f) {
    Xf F = fk(a, P, a.boneIndex(foot));
    float low = 1e9f;
    for (v3 q : probes) low = std::min(low, F(q).y);
    if (low >= floorY) return;
    v3 hinge = fk(a, P, a.boneIndex(upper)).r.c0;
    ik(a, P, upper, lower, foot, F.t + v3(0, floorY - low, 0), bend, hinge);
    orient(a, P, foot, F.r);
}
}  // namespace wild
