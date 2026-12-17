// hero14_form - Bramgar's True Form: a huge war-bear standing upright, hunched under a mantle of living
// leaves, antlers rising behind the ears, bronze skull-plate, pauldrons and bracers from the druid's own
// gear, long arms ending in claws of green light. Shares its fur, head and bronze with the Spirit Bear.
#include "kit_wild.h"
using namespace wild;

namespace {
constexpr float GY = 0.15f;    // ankle above the sole
constexpr float HS = 1.2f;     // head scale
constexpr float FS = 1.12f;    // foot scale
struct Mats {
    BearMats b;
    int strap, strapDark, bone, boneTip;
    LeafTones leaf, team;
    int vein;
};
const v3 PELVIS{0, 0.98f, 0}, SPINE{0, 1.22f, 0}, CHEST{0, 1.56f, 0};

// ------------------------------------------------------------------ the trunk, in rest model space
float trunk(v3 p) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.97f, -0.01f), {0.31f, 0.25f, 0.265f});
    d = smin(d, ellipsoid(p - v3(0, 1.2f, 0.045f), {0.355f, 0.36f, 0.325f}), 0.1f);     // belly
    d = smin(d, ellipsoid(p - v3(0, 1.6f, 0.0f), {0.45f, 0.36f, 0.345f}), 0.1f);        // ribcage
    d = smin(d, ellipsoid(p - v3(0, 1.82f, -0.13f), {0.35f, 0.22f, 0.27f}), 0.1f);      // hump
    d = smin(d, ellipsoid(q - v3(0.19f, 1.62f, 0.2f), {0.2f, 0.18f, 0.16f}), 0.06f);    // breast
    d = smin(d, ellipsoid(q - v3(0.4f, 1.72f, -0.01f), {0.18f, 0.19f, 0.2f}), 0.08f);   // shoulder roots
    return d;
}
D trunkFur(v3 p, float y0, float y1, const Mats& m) {
    float d = trunk(p);
    float over = std::max(0.f, std::max(y0 - p.y, p.y - y1));
    d = std::max(d + 0.5f * over, over - 0.13f);
    float ang = std::atan2(p.x, p.z);
    // a paler belly and breast, dark flanks
    float front = smoothstep(0.75f, 0.2f, std::fabs(ang)) * smoothstep(0.95f, 1.3f, p.y);
    Fur f{m.b.fur, 0.0035f, 23u, 0.16f * front + 0.14f * smoothstep(1.5f, 1.95f, p.y) - 0.06f};
    return furWrap(d, ang, -p.y + 0.06f * std::fabs(ang) + 6.f, 15, 0.15f, f);
}
struct L {
    v3 a, m, b;
    float r;
    v3 n;
};
D locks(D r, v3 q, const L* ls, int n, const Mats& m, uint32_t seed, float k = 0.035f, float lift = 0) {
    for (int i = 0; i < n; i++) r = SU(r, lockD(q, ls[i].a, ls[i].m, ls[i].b, ls[i].r, ls[i].n, m.b.fur, 1.8f, seed + i, lift), k);
    return r;
}
D pelvisPart(v3 l, const Mats& m) {
    v3 p = l + PELVIS;
    return trunkFur(p, -2.f, 1.08f, m);
}
D spinePart(v3 l, const Mats& m) {
    v3 p = l + SPINE, q = mirrorX(p);
    D r = trunkFur(p, 1.02f, 1.4f, m);
    static const L ls[] = {
        {{0.33f, 1.32f, -0.02f}, {0.385f, 1.2f, -0.03f}, {0.36f, 1.06f, -0.03f}, 0.085f, {1, 0, 0}},
    };
    return locks(r, q, ls, 1, m, 41);
}
D chestPart(v3 l, const Mats& m) {
    v3 p = l + CHEST, q = mirrorX(p);
    D r = trunkFur(p, 1.34f, 3.f, m);
    static const L ls[] = {
        {{0.07f, 1.86f, 0.2f}, {0.1f, 1.74f, 0.35f}, {0.05f, 1.56f, 0.385f}, 0.11f, {0, 0.2f, 1}},   // breast ruff
        {{0.2f, 1.78f, 0.22f}, {0.25f, 1.64f, 0.33f}, {0.16f, 1.45f, 0.365f}, 0.105f, {0.3f, 0, 1}},
        {{0.34f, 1.7f, 0.16f}, {0.4f, 1.54f, 0.21f}, {0.33f, 1.37f, 0.21f}, 0.1f, {1, 0, 0.8f}},
    };
    r = locks(r, q, ls, 3, m, 61, 0.025f, 0.06f);
    // a ragged hem of long fur over the join with the belly
    static const L hem[] = {
        {{0.0f, 1.45f, 0.34f}, {0.0f, 1.31f, 0.405f}, {0.0f, 1.13f, 0.385f}, 0.085f, {0, 0, 1}},
        {{0.13f, 1.45f, 0.31f}, {0.15f, 1.31f, 0.375f}, {0.13f, 1.15f, 0.36f}, 0.085f, {0.2f, 0, 1}},
        {{0.25f, 1.45f, 0.23f}, {0.28f, 1.31f, 0.29f}, {0.25f, 1.14f, 0.28f}, 0.085f, {0.7f, 0, 1}},
        {{0.34f, 1.44f, 0.1f}, {0.385f, 1.3f, 0.12f}, {0.35f, 1.14f, 0.12f}, 0.085f, {1, 0, 0.2f}},
    };
    return locks(r, q, hem, 4, m, 67, 0.02f, -0.02f);
}
// Crossed straps with the druid's two bronze suns, and a war belt.
D medal(v3 p, v3 at, v3 ang, float s, const Mats& m) {
    v3 c = rot(p - at, ang) / s;
    float rad = length(v2(c.x, c.y)), an = std::atan2(c.y, c.x);
    D r{extrude(rad - 0.078f - 0.008f * std::cos(an * 8), c.z, 0.02f) - 0.006f, m.b.bronze};
    if (std::fabs(rad - 0.062f) < 0.009f) r.m = m.b.bronzeHi, r.d -= 0.005f;
    else if (rad < 0.054f && spiral2(v2(c.x, c.y), 0.021f, 0.05f) < 0.0036f) r.m = m.b.engrave;
    r = U(r, ellipsoid(c - v3(0, 0, 0.022f), {0.016f, 0.016f, 0.012f}), m.b.bronzeHi);
    r.d *= s;
    return r;
}
D harness(v3 l, const Mats& m) {
    v3 p = l + CHEST;
    float t = trunk(p);
    auto strap = [&](float f, float w) { return smax(std::max(t - 0.034f, -0.02f - t), std::fabs(f) - w, 0.006f); };
    D r = NONE;
    for (int s = -1; s <= 1; s += 2) {
        float f = (p.x * s) * 0.76f - (p.y - 1.56f) * 0.65f;
        float edge = std::fabs(f);
        D b{strap(f, 0.042f), edge > 0.03f ? m.strapDark : m.strap};
        r = U(r, b);
    }
    r.d = std::max(r.d, 1.4f - p.y);
    r = U(r, medal(p, {0, 1.56f, 0.415f}, {-6, 0, 0}, 1.15f, m));
    return r;
}
D belt(v3 l, const Mats& m) {
    v3 p = l + PELVIS;
    float t = trunk(p), ang = std::atan2(p.x, p.z);
    float y = p.y - 1.07f + 0.02f * std::cos(ang);
    D r{smax(std::max(t - 0.045f, -0.03f - t), std::fabs(y) - 0.062f, 0.008f), std::fabs(y) > 0.045f ? m.strapDark : m.strap};
    // bronze plates riding the belt
    for (int i = -2; i <= 2; i++) {
        if (i == 0) continue;
        float u = (ang - i * 0.62f) * 0.33f;
        float d2 = std::max(std::fabs(u) * 0.9f + std::fabs(y) * 0.5f - 0.066f, std::fabs(y) - 0.066f);
        r = U(r, plateD(t, d2, 0.055f, 0.013f, m.b.bronze, m.b.bronzeHi));
    }
    r = U(r, medal(p, {0, 1.05f, 0.355f}, {4, 0, 0}, 1.1f, m));
    return r;
}
// The leaf mantle over the hump and shoulders (team), its collar of real leaves and autumn strays.
float mantleBody(v3 p) {
    v3 q = mirrorX(p);
    float d = trunk(p);
    d = smin(d, ellipsoid(q - v3(0.47f, 1.74f, -0.02f), {0.2f, 0.19f, 0.22f}), 0.08f);
    return d;
}
// Five tiers; each is a wedge that lifts off the body toward its ragged hem and overlaps the tier below.
D mantle(v3 l, const Mats& m) {
    v3 p = l + CHEST;
    float t = mantleBody(p);
    float ang = std::atan2(p.x, -(p.z - 0.02f));   // 0 behind
    float aa = std::fabs(ang);
    D r = NONE;
    if (t > 0.16f) return {t - 0.1f, m.team.c.t[2]};
    const int T = 5;
    for (int i = 0; i < T; i++) {
        const int N = i == T - 1 ? 11 : 15;
        float s = ang / (2 * PI) * N + 40.f + 0.5f * (i & 1);
        int id = (int)std::floor(s);
        float c = s - id - 0.5f, e = 1.f - 2.f * std::fabs(c);            // e: 1 on a leaf's midrib, 0 between leaves
        float j = hashf(hash32(id * 31u + i * 977u)), j2 = hashf(hash32(id * 57u + i * 131u));
        float base = 1.27f + 0.125f * i + 0.11f * smoothstep(0.6f, 2.f, aa) * (1.f - 0.15f * i);
        float hem = base - 0.1f * (0.75f + 0.5f * j) * std::pow(e, 0.75f);
        float up = p.y - hem;                                             // metres above the leaf's own tip line
        float lift = 0.028f + (0.05f + 0.012f * j2) * sat(1.f - up / 0.2f) * (0.55f + 0.45f * e);
        float top = base + 0.2f;
        float front = (aa - 2.2f + 0.35f * sat(1.75f - p.y)) * 0.35f;
        float d = smax(std::max(t - lift, -0.03f - t), std::max(std::max(-up * 0.75f, p.y - top), front), 0.006f) * 0.75f;
        float k = 0.34f + 0.42f * sat(1.f - up / 0.2f) + 0.34f * (j - 0.5f) + 0.05f * i - 0.34f * smoothstep(0.16f, 0.f, e);
        if (std::fabs(c) < 0.03f) k += 0.24f;
        else if (std::fabs(std::sin((up / 0.045f - std::fabs(c) * 5.f) * PI)) < 0.16f) k -= 0.14f;
        r = U(r, D{d, m.team.c.at(k)});
    }
    return r;
}
D collar(v3 l, const Mats& m) {
    v3 p = l + CHEST;
    D r = NONE;
    // a ring of big leaves lying on the mantle, fanning out from the neck
    for (int i = 0; i < 11; i++) {
        float a = (-2.0f + 0.4f * i);   // 0 behind
        v3 dir{std::sin(a), 0, -std::cos(a)};
        float h = hashf(hash32(i * 77u + 5u));
        v3 at = v3(0, 1.955f, -0.03f) + dir * 0.2f;
        bool ml = i % 3 == 1;
        Leaf k{at, dir * 0.94f + v3(0, -0.2f - 0.12f * h, 0), {0, 1, 0}, 0.24f + 0.05f * h, 0.072f, ml ? m.leaf.autumn[1] : m.leaf.c.t[2 + (i & 1)],
               ml ? m.leaf.autumn[0] : m.leaf.c.t[1], ml, 0.0085f, 0.1f};
        r = U(r, leafD(p, k));
    }
    // autumn leaves caught in the mantle
    static const v3 st[] = {{0.2f, 1.72f, -0.385f}, {-0.16f, 1.58f, -0.415f}, {0.05f, 1.48f, -0.41f}, {-0.36f, 1.7f, -0.27f}, {0.38f, 1.56f, -0.26f}};
    for (int i = 0; i < 5; i++) {
        v3 n = normalize(v3(st[i].x, 0.2f, st[i].z));
        Leaf k{st[i] + n * 0.02f, {0.5f * std::sin(i * 2.1f), -1, 0}, n, 0.15f, 0.05f, m.leaf.autumn[i & 1], m.leaf.autumn[1 - (i & 1)], true, 0.009f, 0.1f};
        r = U(r, leafD(p, k));
    }
    return r;
}
D cape(v3 p, const Mats& m, int seg) {
    Sheet S = seg ? Sheet{0.37f, 0.36f, 0.4f, 3, 5, 0.5f, -1.f, 5u} : Sheet{0.2f, 0.4f, 0.46f, 3, 5, 0.5f, -1.f, 4u, 0.05f};
    S.thick = 0.036f;
    return leafSheet(p, S, m.leaf);
}

// ------------------------------------------------------------------ neck, pads
D neckPart(v3 p, const Mats& m) {
    float d = rcone(p, {0, -0.14f, -0.1f}, {0, 0.09f, 0.14f}, 0.26f, 0.2f);
    float ang = std::atan2(p.x, p.z);
    Fur f{m.b.fur, 0.0035f, 71u, 0.05f};
    D r = furWrap(d, ang, -p.y * 0.8f - p.z * 0.4f + 5.f, 14, 0.1f, f);
    v3 q = mirrorX(p);
    static const L ls[] = {
        {{0.0f, 0.18f, 0.0f}, {0.0f, 0.2f, -0.14f}, {0.0f, 0.11f, -0.3f}, 0.085f, {0, 1, -0.3f}},
        {{0.1f, 0.15f, 0.02f}, {0.15f, 0.16f, -0.11f}, {0.18f, 0.07f, -0.25f}, 0.08f, {0.5f, 1, 0}},
        {{0.17f, 0.04f, 0.08f}, {0.26f, 0.0f, 0.0f}, {0.32f, -0.1f, -0.06f}, 0.085f, {1, 0.5f, 0}},
        {{0.16f, -0.05f, 0.14f}, {0.22f, -0.15f, 0.13f}, {0.23f, -0.28f, 0.1f}, 0.085f, {1, 0, 0.6f}},
        {{0.08f, -0.06f, 0.2f}, {0.1f, -0.18f, 0.22f}, {0.09f, -0.32f, 0.19f}, 0.085f, {0.2f, 0, 1}},
    };
    return locks(r, q, ls, 5, m, 81);
}
D antlers(v3 p, const Mats& m) {
    v3 q = mirrorX(p) - v3(0.085f, 0.2f, -0.02f);
    return antlerD(rot(q, {-10, 0, -16}), 0.6f, 0.046f, m.bone, m.boneTip);
}
// Pauldron (pad space, right side): three bronze lames, leaves growing from under them.
D pauldron(v3 p, const Mats& m) {
    const BearMats& b = m.b;
    D r = NONE;
    v3 c{-0.04f, -0.06f, 0.f};
    for (int i = 2; i >= 0; i--) {
        v3 q = rot(p - c, {0, 0, 8});
        float sh = ellipsoid(q, v3(0.275f, 0.262f, 0.29f) + v3(0.014f * (2 - i)));
        float arc = std::atan2(q.x, q.y) * 0.245f;
        static const v2 top[] = {{-0.15f, -0.06f}, {-0.205f, 0.05f}, {-0.18f, 0.15f}, {-0.08f, 0.175f}, {0, 0.23f},
                                 {0.08f, 0.175f},  {0.18f, 0.15f},   {0.205f, 0.05f}, {0.15f, -0.06f}};
        static const v2 low[] = {{-0.18f, 0.f}, {-0.195f, 0.085f}, {-0.09f, 0.11f}, {0, 0.155f}, {0.09f, 0.11f}, {0.195f, 0.085f}, {0.18f, 0.f}};
        float z = q.z / (1.f - 0.06f * i);
        float d2 = i == 0 ? poly2(v2(z, arc), top, 9) : poly2(v2(z, arc - 0.055f - 0.09f * i), low, 7);
        D pl = plateD(sh, d2, 0.012f, 0.018f, b.bronze, b.bronzeHi, 0.03f);
        if (i == 0) {
            float sc = std::min(spiral2(v2(std::fabs(z) - 0.085f, arc - 0.07f), 0.026f, 0.052f, 0.6f), std::fabs(std::fabs(z) * 0.55f + 0.17f - arc));
            if (sc < 0.0044f && pl.m == b.bronze) pl.m = b.engrave;
            v3 k{z, arc - 0.075f, sh - 0.012f};
            pl = U(pl, rbox(rot(k, {0, 0, 45}), {0.036f, 0.036f, 0.018f}, 0.008f), b.bronzeHi);
            pl = U(pl, ellipsoid(k - v3(0, 0, 0.016f), {0.02f, 0.026f, 0.014f}), b.glow);
        }
        r = U(r, pl);
    }
    static const struct {
        v3 at, dir;
        bool ml;
    } lf[] = {{{0.05f, 0.14f, -0.15f}, {0.7f, 0.1f, -0.7f}, false}, {{0.02f, 0.18f, -0.06f}, {0.6f, 0.75f, -0.35f}, true},
              {{0.02f, 0.18f, 0.06f}, {0.65f, 0.7f, 0.3f}, false},  {{0.05f, 0.14f, 0.15f}, {0.6f, 0.2f, 0.8f}, true}};
    for (int i = 0; i < 4; i++) {
        Leaf k{lf[i].at, lf[i].dir, {-0.4f, 1, 0}, 0.2f, 0.06f, lf[i].ml ? m.leaf.autumn[1] : m.leaf.c.t[3], lf[i].ml ? m.leaf.autumn[0] : m.leaf.c.t[1], lf[i].ml, 0.0085f, 0.15f};
        r = U(r, leafD(p, k));
    }
    return r;
}

// ------------------------------------------------------------------ limbs
D upperArm(v3 p, const Mats& m) {
    float d = rcone3(p, {-0.03f, 0.02f, 0}, {0.015f, -0.18f, 0.01f}, {0, -0.46f, 0}, 0.2f, 0.178f, 0.134f, 0.04f);
    Fur f{m.b.fur, 0.0035f, 101u, 0.02f};
    D r = furLimb(d, p, 8, 0.14f, f);
    static const L ls[] = {{{0.0f, -0.3f, -0.1f}, {0.02f, -0.43f, -0.185f}, {0.02f, -0.62f, -0.19f}, 0.095f, {0, 0, -1}},
                           {{0.09f, -0.2f, -0.04f}, {0.165f, -0.34f, -0.06f}, {0.15f, -0.52f, -0.07f}, 0.09f, {1, 0, 0}},
                           {{0.07f, -0.22f, 0.08f}, {0.13f, -0.35f, 0.1f}, {0.1f, -0.5f, 0.1f}, 0.08f, {1, 0, 1}}};
    return locks(r, p, ls, 3, m, 103, 0.025f);
}
D foreArm(v3 p, const Mats& m) {
    const BearMats& b = m.b;
    float d = rcone3(p, {0, 0.f, 0}, {0.006f, -0.15f, 0.0f}, {0, -0.46f, 0}, 0.142f, 0.152f, 0.112f, 0.03f);
    Fur f{b.fur, 0.0035f, 111u, 0.f};
    D r = furLimb(d, p, 7, 0.125f, f);
    static const L ls[] = {{{0.03f, -0.16f, -0.09f}, {0.04f, -0.3f, -0.17f}, {0.02f, -0.48f, -0.17f}, 0.08f, {0, 0, -1}},
                           {{-0.07f, -0.1f, -0.07f}, {-0.1f, -0.23f, -0.13f}, {-0.08f, -0.38f, -0.14f}, 0.075f, {-0.5f, 0, -1}}};
    r = locks(r, p, ls, 2, m, 113, 0.025f);
    // bronze bracer: a long plate over the back of the forearm, rimmed, a rune lit in it
    float sh = rcone(p, {0, -0.1f, 0}, {0, -0.42f, 0}, 0.158f, 0.13f);
    float u = std::atan2(p.x, p.z) * 0.14f, y = p.y + 0.26f;
    static const v2 o[] = {{0, 0.17f}, {0.075f, 0.13f}, {0.15f, 0.15f}, {0.17f, 0.02f}, {0.14f, -0.11f}, {0.06f, -0.12f},
                           {0, -0.165f}, {-0.06f, -0.12f}, {-0.14f, -0.11f}, {-0.17f, 0.02f}, {-0.15f, 0.15f}, {-0.075f, 0.13f}};
    float d2 = poly2(v2(u, y), o, 12);
    D pl = plateD(sh, d2, 0.014f, 0.018f, b.bronze, b.bronzeHi, 0.03f);
    float rune = std::min(box2(v2(u, y), {0.0055f, 0.075f}), std::min(std::max(std::fabs(std::fabs(u) * 0.8f + y - 0.045f) - 0.0055f, std::fabs(u) - 0.045f),
                                                                     std::max(std::fabs(std::fabs(u) * 0.8f + y + 0.02f) - 0.0055f, std::fabs(u) - 0.045f)));
    if (rune < 0 && pl.m == b.bronze) pl.m = b.glow;
    r = U(r, pl);
    for (float yy : {0.12f, -0.1f}) r = U(r, smax(sh - 0.008f, std::fabs(y - yy) - 0.022f, 0.005f), m.strap);
    return r;
}
// A clawed hand. Hand space: fingers along -Y, the palm faces -Z.
D hand(v3 p, const Mats& m) {
    const BearMats& b = m.b;
    float d = ellipsoid(p - v3(0, -0.1f, 0.0f), {0.135f, 0.14f, 0.082f});
    d = smin(d, sphere(p, 0.11f), 0.04f);
    float fin = 1e9f;
    for (int i = 0; i < 4; i++) {
        float x = -0.099f + 0.066f * i, dy = 0.012f * (i == 0 || i == 3);
        fin = std::min(fin, rcone(p, {x * 0.9f, -0.15f, 0.005f}, {x * 1.12f, -0.265f + dy, 0.006f}, 0.047f, 0.037f));
    }
    d = smin(d, fin, 0.018f);
    d = smin(d, rcone(p, {-0.09f, -0.05f, -0.02f}, {-0.165f, -0.14f, -0.045f}, 0.05f, 0.037f), 0.02f);  // thumb
    Fur f{b.fur, 0.0025f, 141u, -0.04f};
    D r = furry(d, p.x / 0.055f + 20.f, -p.y / 0.07f + 20.f, 0, f);
    if (p.z < -0.045f && p.y < -0.03f && length(v2(p.x, p.y + 0.11f)) < 0.1f) r.m = b.nose;   // pads
    for (int i = 0; i < 4; i++) {
        float x = (-0.099f + 0.066f * i) * 1.12f, dy = 0.012f * (i == 0 || i == 3);
        r = U(r, clawD(p, {x, -0.27f + dy, 0.016f}, {x * 1.14f, -0.385f + dy, 0.026f}, {x * 1.2f, -0.51f + dy * 2, -0.055f}, 0.029f, b.glow, b.glowDeep, b.nose));
    }
    r = U(r, clawD(p, {-0.17f, -0.145f, -0.042f}, {-0.22f, -0.22f, -0.05f}, {-0.23f, -0.3f, -0.1f}, 0.025f, b.glow, b.glowDeep, b.nose));
    return r;
}
D thigh(v3 p, const Mats& m) {
    float d = rcone3(p, {-0.02f, 0.02f, 0}, {0.015f, -0.16f, 0.02f}, {0, -0.42f, 0.01f}, 0.205f, 0.19f, 0.13f, 0.05f);
    Fur f{m.b.fur, 0.0035f, 121u, -0.04f};
    D r = furLimb(d, p, 8, 0.15f, f);
    static const L ls[] = {{{0.05f, -0.2f, 0.12f}, {0.07f, -0.34f, 0.185f}, {0.05f, -0.5f, 0.17f}, 0.09f, {0.3f, 0, 1}},
                           {{0.12f, -0.12f, 0.04f}, {0.195f, -0.27f, 0.05f}, {0.175f, -0.46f, 0.04f}, 0.095f, {1, 0, 0}},
                           {{0.1f, -0.16f, -0.1f}, {0.15f, -0.31f, -0.14f}, {0.12f, -0.5f, -0.14f}, 0.09f, {0.7f, 0, -1}},
                           {{-0.03f, -0.18f, -0.13f}, {-0.03f, -0.33f, -0.19f}, {-0.03f, -0.5f, -0.18f}, 0.09f, {0, 0, -1}}};
    return locks(r, p, ls, 4, m, 123, 0.025f);
}
D shin(v3 p, const Mats& m) {
    float d = rcone3(p, {0, 0.f, 0}, {0.004f, -0.13f, -0.015f}, {0, -0.38f, 0}, 0.135f, 0.13f, 0.105f, 0.03f);
    Fur f{m.b.fur, 0.0035f, 131u, -0.06f};
    D r = furLimb(d, p, 7, 0.125f, f);
    static const L ls[] = {{{0.03f, -0.1f, -0.08f}, {0.04f, -0.23f, -0.155f}, {0.02f, -0.4f, -0.15f}, 0.08f, {0, 0, -1}},
                           {{0.08f, -0.12f, 0.0f}, {0.14f, -0.24f, 0.01f}, {0.13f, -0.4f, 0.01f}, 0.08f, {1, 0, 0}},
                           {{0.02f, -0.13f, 0.07f}, {0.02f, -0.25f, 0.135f}, {0.01f, -0.39f, 0.14f}, 0.08f, {0, 0, 1}}};
    return locks(r, p, ls, 3, m, 133, 0.025f);
}
D footPart(v3 p0, const Mats& m) {
    const BearMats& b = m.b;
    v3 p = p0 / FS;
    float d = ellipsoid(p - v3(0, -0.05f, 0.06f), {0.128f, 0.088f, 0.185f});
    d = smin(d, sphere(p, 0.102f), 0.04f);
    float toes = 1e9f;
    for (int i = 0; i < 5; i++) {
        float x = -0.1f + 0.05f * i, z = 0.205f - 0.014f * (i - 2) * (i - 2);
        toes = std::min(toes, ellipsoid(p - v3(x, -0.078f, z), {0.031f, 0.05f, 0.06f}));
    }
    d = smin(d, toes, 0.014f);
    Fur f{b.fur, 0.0025f, 151u, -0.04f};
    D r = furry(d, p.x / 0.055f + 20.f, (p.z - p.y * 0.8f) / 0.07f + 20.f, 0, f);
    r.d = std::max(r.d, -(p.y + GY / FS));
    if (p.y < -0.118f) r.m = b.nose;
    for (int i = 0; i < 5; i++) {
        float x = -0.1f + 0.05f * i, z = 0.235f - 0.014f * (i - 2) * (i - 2);
        r = U(r, clawD(p, {x, -0.07f, z}, {x * 1.05f, -0.06f, z + 0.055f}, {x * 1.12f, -0.122f, z + 0.1f}, 0.0185f, b.glow, b.glowDeep, b.nose));
    }
    r.d *= FS;
    return r;
}

void build(Asset& a) {
    a.cell = 176;
    a.ppm = 34;
    a.anchor = {88, 128};
    a.worldHeight = 104;
    a.lineDepth = 0.08f;
    a.triBudget = 13500;
    a.texSize = 1024;
    a.meshVoxel = 0.006f;
    a.meshErr = 0.09f;
    a.aoRadius = 0.09f;

    Mats m;
    m.b = bearMats(a, tones(a, {0x3e2a1b, 0x533a25, 0x694a2e, 0x7e5c3a, 0x987349}), tones(a, {0x5a4330, 0x7d6044, 0x9b7a57, 0xb29069, 0xc8a97f}));
    m.strap = a.mat(leather(rgb(0x6a4326)));
    m.strapDark = a.mat(leather(rgb(0x3f2818)));
    m.bone = a.mat(woodMat(rgb(0x9a8462), rgb(0x66523a)));
    m.boneTip = a.mat(woodMat(rgb(0xbba880), rgb(0x8f7c58)));
    m.leaf.c = leafTones(a, {0x2c3a1c, 0x44562a, 0x5c7034, 0x778a42, 0x98a658});
    m.leaf.autumn[0] = a.mat(leafMat(rgb(0x9c4a1c), rgb(0x6f3013), rgb(0xb8622a)));
    m.leaf.autumn[1] = a.mat(leafMat(rgb(0xcf7a2a), rgb(0xa0501c), rgb(0xe09a44)));
    m.team.c = leafTones(a, {0x6a6a6a, 0x9a9a9a, 0xbebebe, 0xdadada, 0xf0f0f0}, true);
    m.team.autumn[0] = m.team.c.t[1];
    m.team.autumn[1] = m.team.c.t[3];
    m.vein = m.leaf.c.t[4];

    Body b;
    b.hip = PELVIS.y;
    b.spine = SPINE.y - PELVIS.y;
    b.chest = CHEST.y - SPINE.y;
    b.neck = 0.36f;
    b.head = 0.07f;
    b.clavX = 0.2f;
    b.clavY = 0.18f;
    b.shoulder = 0.29f;
    b.upper = 0.46f;
    b.fore = 0.46f;
    b.hipX = 0.205f;
    b.hipY = -0.03f;
    b.thigh = 0.42f;
    b.shin = 0.38f;
    b.armOut = 12;
    humanoid(a, b);
    a.B("neck").offset.z = 0.1f;
    a.B("head").offset.z = 0.13f;
    a.bone("jaw", "head", {0, JAW_Y * HS, JAW_Z * HS});
    for (int s = -1; s <= 1; s += 2) a.bone(s > 0 ? "pad_r" : "pad_l", s > 0 ? "clav_r" : "clav_l", {s * 0.29f, 0.03f, 0});
    auto dyn = [&](const std::string& n, const std::string& par, v3 off, v3 rest, float len, float stiff, float maxA) {
        a.bone(n, par, off, rest);
        Bone& d = a.B(n);
        d.dyn = true;
        d.tip = {0, -len, 0};
        d.stiff = stiff;
        d.damp = 10;
        d.grav = 3;
        d.drag = 1.6f;
        d.maxAngle = maxA;
    };
    dyn("cape0", "chest", {0, -0.22f, -0.315f}, {16, 0, 0}, 0.4f, 80, 34);
    dyn("cape1", "cape0", {0, -0.38f, 0.0f}, {-4, 0, 0}, 0.38f, 60, 40);
    dyn("loin", "pelvis", {0, 0.03f, 0.325f}, {-3, 0, 0}, 0.45f, 90, 40);
    dyn("tass_r", "pelvis", {0.31f, 0.04f, 0.06f}, {0, 0, 10}, 0.34f, 110, 34);
    dyn("tass_l", "pelvis", {-0.31f, 0.04f, 0.06f}, {0, 0, -10}, 0.34f, 110, 34);

    const float V = 0.0055f;
    a.part("hips", "pelvis", v3(-0.42f, 0.66f, -0.36f) - PELVIS, v3(0.42f, 1.26f, 0.4f) - PELVIS, [=](v3 p) { return pelvisPart(p, m); }).voxel = V;
    a.part("belt", "pelvis", v3(-0.46f, 0.94f, -0.4f) - PELVIS, v3(0.46f, 1.2f, 0.45f) - PELVIS, [=](v3 p) { return belt(p, m); }, 1).voxel = V;
    a.part("belly", "spine", v3(-0.5f, 0.86f, -0.4f) - SPINE, v3(0.5f, 1.6f, 0.47f) - SPINE, [=](v3 p) { return spinePart(p, m); }).voxel = V;
    a.part("chest", "chest", v3(-0.66f, 1.08f, -0.46f) - CHEST, v3(0.66f, 2.1f, 0.52f) - CHEST, [=](v3 p) { return chestPart(p, m); }).voxel = V;
    a.part("harness", "chest", v3(-0.6f, 1.3f, -0.46f) - CHEST, v3(0.6f, 2.1f, 0.5f) - CHEST, [=](v3 p) { return harness(p, m); }, 1).voxel = V;
    a.part("mantle", "chest", v3(-0.8f, 1.1f, -0.56f) - CHEST, v3(0.8f, 2.16f, 0.46f) - CHEST, [=](v3 p) { return mantle(p, m); }, 2).team = true;
    a.part("collar", "chest", v3(-0.58f, 1.3f, -0.62f) - CHEST, v3(0.58f, 2.12f, 0.4f) - CHEST, [=](v3 p) { return collar(p, m); }, 3).voxel = 0.0045f;
    a.part("cape0", "cape0", {-0.44f, -0.52f, -0.08f}, {0.44f, 0.06f, 0.14f}, [=](v3 p) { return cape(p, m, 0); }, 1);
    a.part("cape1", "cape1", {-0.43f, -0.48f, -0.08f}, {0.43f, 0.06f, 0.14f}, [=](v3 p) { return cape(p, m, 1); }, 1);
    a.part("loin", "loin", {-0.18f, -0.58f, -0.08f}, {0.18f, 0.06f, 0.07f}, [=](v3 p) { return leafSheet(p, Sheet{0.14f, 0.12f, 0.5f, 4, 2, 0.7f, 1.f, 3u}, m.leaf); }, 1);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.part("tass" + x, "tass" + x, {-0.08f, -0.42f, -0.22f}, {0.08f, 0.05f, 0.22f},
               [=](v3 p) { return leafSheet(v3(-p.z * s, p.y, p.x * s), Sheet{0.17f, 0.17f, 0.34f, 3, 3, 0.9f, 1.f, s > 0 ? 6u : 9u}, m.leaf); }, 1);
    }
    a.part("neck", "neck", {-0.42f, -0.4f, -0.4f}, {0.42f, 0.32f, 0.4f}, [=](v3 p) { return neckPart(p, m); }).voxel = V;
    a.part("head", "head", v3(-0.3f, -0.3f, -0.22f) * HS, v3(0.3f, 0.34f, 0.5f) * HS, [=](v3 p) { return bearHead(p, m.b, HS, true, 7u); }, 1).voxel = 0.0042f;
    a.part("antlers", "head", {-0.92f, 0.04f, -0.32f}, {0.92f, 0.8f, 0.26f}, [=](v3 p) { return antlers(p, m); }, 2).voxel = 0.0045f;
    a.part("jaw", "jaw", v3(-0.12f, -0.2f, -0.08f) * HS, v3(0.12f, 0.07f, 0.32f) * HS, [=](v3 p) { return bearJaw(p, m.b, HS, 9u); }, 1).voxel = 0.004f;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("pauldron" + x, "pad" + x, {s > 0 ? -0.24f : -0.34f, -0.34f, -0.36f}, {s > 0 ? 0.34f : 0.24f, 0.4f, 0.36f}, [=](v3 p) { return pauldron(mir(p), m); }, 2).voxel = 0.0048f;
        a.part("upper" + x, "arm" + x, {-0.28f, -0.7f, -0.29f}, {0.28f, 0.25f, 0.25f}, [=](v3 p) { return upperArm(mir(p), m); }).voxel = V;
        a.part("fore" + x, "fore" + x, {-0.22f, -0.6f, -0.26f}, {0.22f, 0.18f, 0.22f}, [=](v3 p) { return foreArm(mir(p), m); }).voxel = 0.005f;
        a.part("hand" + x, "hand" + x, {-0.27f, -0.55f, -0.16f}, {0.27f, 0.13f, 0.14f}, [=](v3 p) { return hand(mir(p), m); }, 1).voxel = 0.0045f;
        a.part("thigh" + x, "thigh" + x, {-0.3f, -0.62f, -0.28f}, {0.3f, 0.25f, 0.28f}, [=](v3 p) { return thigh(mir(p), m); }).voxel = V;
        a.part("shin" + x, "shin" + x, {-0.2f, -0.52f, -0.24f}, {0.2f, 0.17f, 0.2f}, [=](v3 p) { return shin(mir(p), m); }).voxel = V;
        a.part("foot" + x, "foot" + x, {-0.2f, -0.16f, -0.16f}, {0.2f, 0.14f, 0.42f}, [=](v3 p) { return footPart(mir(p), m); }, 1).voxel = 0.0048f;
    }

    // ---- rig: pads ride the arms, paws never sink
    int ar = a.boneIndex("arm_r"), al = a.boneIndex("arm_l"), pr = a.boneIndex("pad_r"), pl = a.boneIndex("pad_l");
    int pe = a.boneIndex("pelvis"), sp = a.boneIndex("spine"), ch = a.boneIndex("chest"), cp = a.boneIndex("cape0");
    const Asset* A = &a;
    a.rig = [=](Pose& P) {
        for (auto [arm, pad, s] : {std::tuple<int, int, int>{ar, pr, 1}, {al, pl, -1}}) {
            v3 r = P.rot[arm];
            P.rot[pad] += v3(clampf(r.x * 0.3f, -34, 14), 0, s * clampf(r.z * s * 0.5f, -10, 42));
        }
        float lean = P.rot[pe].x * 0.4f + P.rot[sp].x + P.rot[ch].x;
        P.rot[cp].x -= clampf(lean * (lean < 0 ? 1.7f : 0.85f), -44, 60);
        for (const char* x : {"_r", "_l"}) {
            std::string e = x;
            groundLimb(*A, P, "thigh" + e, "shin" + e, "foot" + e, 1, {{0, -GY, -0.11f}, {0.12f, -0.15f, 0.34f}, {-0.12f, -0.15f, 0.34f}});
            groundLimb(*A, P, "arm" + e, "fore" + e, "hand" + e, -1, {{0, -0.51f, -0.055f}, {0.12f, -0.49f, -0.055f}, {-0.12f, -0.49f, -0.055f}, {0, -0.1f, -0.085f}, {0.24f, -0.3f, -0.1f}, {-0.24f, -0.3f, -0.1f}});
        }
    };

    // ================================================================== animation
    // Stance: knees bent, the trunk pitched forward under the mantle, the head thrust out, claws ready.
    auto arms = [&](Pose& p, int side, v3 arm, float fore, v3 hand) {
        Sym s{a, p};
        s.rs("arm", side, arm.x, arm.y, arm.z).rs("fore", side, -fore).rs("hand", side, hand.x, hand.y, hand.z);
    };
    auto stance = [&](float breath, float sway) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0.015f * sway, -0.075f - 0.008f * breath, -0.03f);
        s.r("pelvis", 8, -10, 1.5f * sway);
        s.r("spine", 12 - breath, 4, -sway);
        s.r("chest", 16 - 2.5f * breath, 8 + 1.5f * sway, 0);
        s.r("neck", -10 + breath, -2, 0);
        s.r("head", -8 + 2 * breath, -6 + 4 * sway, 2 * sway);
        s.r("jaw", 8 + 4 * breath);
        s.both("clav", 0, 0, 3 * breath);
        arms(p, 1, {-8 - 2 * breath, 0, 17 + 2 * breath}, 46 + 3 * breath, {14, 0, 0});
        arms(p, -1, {-22 - 2 * breath, 0, 15 + 2 * breath}, 52 + 3 * breath, {14, 0, 0});
        foot(a, p, 1, {0.29f, GY, -0.16f}, 24, 0, 12);
        foot(a, p, -1, {-0.27f, GY, 0.15f}, -8, 0, 10);
        return p;
    };
    {
        Clip& c = a.clip("idle", 20, 9, true);
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            c.keys.push_back({t, stance(0.5f - 0.5f * std::cos(4 * PI * t), std::sin(2 * PI * t))});
        }
    }
    // run: a driving, leaning charge, claws tearing at the air
    {
        Clip& c = a.clip("run", 12, 15, true);
        c.travel = {0, 0, 4.2f};
        for (int i = 0; i < 12; i++) {
            float t = i / 12.f, sw = std::cos(2 * PI * t), sn = std::sin(2 * PI * t);
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0.03f * sn, -0.09f + 0.06f * std::cos(4 * PI * (t - 0.28f)), 0);
            s.r("pelvis", 14, -11 * sw, 5 * sn);
            s.r("spine", 16, 6 * sw, -2 * sn);
            s.r("chest", 18, 15 * sw, -4 * sn);
            s.r("neck", -18, -6 * sw, 0);
            s.r("head", -20, -4 * sw, 3 * sn);
            s.r("jaw", 20);
            auto leg = [&](int side, float q) {
                q -= std::floor(q);
                v3 an;
                float pitch;
                if (q < 0.48f) {
                    float u = q / 0.48f;
                    an = {side * 0.21f, GY, mixf(0.38f, -0.44f, u)};
                    pitch = mixf(-12, 30, u * u);
                } else {
                    float u = (q - 0.48f) / 0.52f;
                    an = {side * 0.21f, GY + 0.05f + 0.3f * std::sin(u * PI) * (1.f - 0.2f * u), mixf(-0.44f, 0.38f, smoothstep(0, 1, u))};
                    pitch = mixf(44, -12, smoothstep(0.1f, 1, u));
                }
                foot(a, p, side, an, side * 9.f, pitch, 9);
            };
            leg(1, t);
            leg(-1, t + 0.5f);
            for (int side : {1, -1}) {
                float as = -side * sw;
                arms(p, side, {-34 + 44 * as, 0, 20.f}, 66 - 20 * as, {10 - 14 * as, 0, 0});
            }
            c.keys.push_back({t, p});
        }
    }
    // attack: coils back with the right claw high, then rakes it down across the body, shoulder first
    {
        Clip& c = a.clip("attack", 18, 20, false, 8);
        Pose p0 = stance(0, 0), wind = stance(0, 0), hit = stance(0, 0), thru = stance(0, 0);
        {
            Sym s{a, wind};
            s.t("root", 0.03f, -0.06f, -0.12f);
            s.r("pelvis", 2, 16, 0).r("spine", 0, 14, 4).r("chest", -4, 26, 6).r("neck", 2, -20, 0).r("head", 0, -24, 0).r("jaw", 26);
            arms(wind, 1, {-128, 10, 46}, 64, {-30, 0, 0});
            arms(wind, -1, {-52, 0, 16}, 60, {20, 0, 0});
            foot(a, wind, 1, {0.31f, GY, -0.24f}, 34, 0, 14);
            foot(a, wind, -1, {-0.25f, GY, 0.2f}, -2, 0, 8);
            wind.glow = 1.6f;
        }
        {
            Sym s{a, hit};
            s.t("root", -0.03f, -0.13f, 0.2f);
            s.r("pelvis", 12, -12, 0).r("spine", 14, -10, -4).r("chest", 16, -22, -8).r("neck", -18, 20, 0).r("head", -16, 18, 0).r("jaw", 40);
            arms(hit, 1, {-122, 0, 2}, 16, {24, 0, 0});
            arms(hit, -1, {26, 0, 34}, 46, {16, 0, 0});
            foot(a, hit, 1, {0.3f, GY, -0.18f}, 30, 14, 12);
            foot(a, hit, -1, {-0.28f, GY, 0.42f}, -4, 0, 10);
            hit.glow = 2.4f;
        }
        {
            Sym s{a, thru};
            s.t("root", -0.04f, -0.16f, 0.2f);
            s.r("pelvis", 16, -18, 0).r("spine", 22, -14, -4).r("chest", 22, -30, -8).r("neck", -26, 26, 0).r("head", -20, 22, 0).r("jaw", 22);
            arms(thru, 1, {-76, 0, -34}, 22, {26, 0, 0});
            arms(thru, -1, {30, 0, 34}, 50, {16, 0, 0});
            foot(a, thru, 1, {0.3f, GY, -0.18f}, 30, 14, 12);
            foot(a, thru, -1, {-0.28f, GY, 0.42f}, -4, 0, 10);
        }
        c.keys = {{0, p0}, {4.5f / 17, wind, 0.5f}, {6.f / 17, wind, 0.9f, 1.8f}, {8.f / 17, hit, 0}, {9.5f / 17, thru, 0.3f}, {11.5f / 17, thru, 0.8f}, {1, p0, 1}};
    }
    // cast: the roar. Curls in, then throws the chest open, arms wide, jaws to the sky's edge
    {
        Clip& c = a.clip("cast", 24, 18, false, 8);
        Pose p0 = stance(0, 0), curl = stance(0, 0);
        {
            Sym s{a, curl};
            s.t("root", 0, -0.16f, -0.05f);
            s.r("pelvis", 14).r("spine", 20).r("chest", 22).r("neck", 4).r("head", 2).r("jaw", 2);
            for (int side : {1, -1}) arms(curl, side, {-58, 0, -14}, 84, {20, 0, 0});
            foot(a, curl, 1, {0.31f, GY, -0.08f}, 22, 0, 14);
            foot(a, curl, -1, {-0.31f, GY, 0.1f}, -18, 0, 14);
        }
        auto roar = [&](float k) {
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0, -0.07f + 0.01f * k, -0.02f);
            s.r("pelvis", -2, 0, 0).r("spine", -8 - 1.5f * k, 0, 0).r("chest", -14 - 2 * k, 4 * k, 0).r("neck", 2, -2 * k, 0).r("head", -10 + 3 * k, -5 * k, 4 * k).r("jaw", 42 + 5 * k);
            s.both("clav", 0, 0, 10);
            for (int side : {1, -1}) arms(p, side, {-6, side > 0 ? 0.f : 0.f, 62 + 4 * k}, 58 - 4 * k, {-26, 0, 0});
            foot(a, p, 1, {0.36f, GY, -0.08f}, 24, 0, 16);
            foot(a, p, -1, {-0.36f, GY, 0.1f}, -20, 0, 16);
            p.glow = 2.6f;
            return p;
        };
        c.keys = {{0, p0},          {4.5f / 23, curl, 0.6f, 1.5f}, {7.5f / 23, roar(0), 0.2f}, {9.5f / 23, roar(1), 0.2f}, {11.5f / 23, roar(-0.6f), 0.2f},
                  {13.5f / 23, roar(0.8f), 0.2f}, {16.f / 23, roar(0), 0.8f}, {1, p0, 1}};
    }
    // death: reels, drops to its knees, and goes down on its face under the mantle
    {
        Clip& c = a.clip("death", 20, 13, false);
        Pose p0 = stance(0, 0), hit = stance(0, 0), kneel = a.pose(), down = a.pose();
        {
            Sym s{a, hit};
            s.t("root", 0, -0.05f, -0.12f);
            s.r("pelvis", -4, 6, 0).r("spine", -6, 6, 4).r("chest", -10, 10, 5).r("neck", -8, 0, 0).r("head", -16, 8, -8).r("jaw", 40);
            arms(hit, 1, {-40, 0, 44}, 50, {10, 0, 0});
            arms(hit, -1, {-14, 0, 40}, 40, {10, 0, 0});
            hit.glow = 1.2f;
        }
        {
            Sym s{a, kneel};
            s.t("root", 0, -0.4f, 0.02f);
            s.r("pelvis", 8).r("spine", 22, 0, 4).r("chest", 24, 0, 4).r("neck", 4).r("head", 8, 0, -6).r("jaw", 14);
            foot(a, kneel, 1, {0.26f, GY + 0.06f, -0.36f}, 8, 40, 6);
            foot(a, kneel, -1, {-0.26f, GY + 0.06f, -0.32f}, -8, 40, 6);
            for (int side : {1, -1}) {
                std::string x = side > 0 ? "_r" : "_l";
                ik(a, kneel, "arm" + x, "fore" + x, "hand" + x, {side * 0.62f, 0.12f, 0.42f + side * 0.08f}, -1, rotY(side * 25.f) * v3(1, 0, 0));
                orient(a, kneel, "hand" + x, rotY(side * 14.f) * rotX(-88));
            }
            kneel.glow = 0.6f;
        }
        {
            Sym s{a, down};
            s.t("root", 0, 0.41f, -0.95f).r("root", 84, 0, 3);
            s.r("pelvis", 2).r("spine", 2, 0, 0).r("chest", 0, 4, 0).r("neck", -34, 8, 0).r("head", -32, 20, 12).r("jaw", 12);
            s.rs("thigh", 1, 8, 0, 10).rs("thigh", -1, -6, 0, 12).rs("shin", 1, 14).rs("shin", -1, 26).both("foot", 46);
            arms(down, 1, {-150, 0, 34}, 34, {4, 0, 0});
            arms(down, -1, {-118, 0, 46}, 52, {4, 0, 0});
            down.glow = 0.1f;
        }
        Pose rest = down;
        Sym{a, rest}.t("root", 0, 0.362f, -0.95f);
        Pose fall = kit::lerp(kneel, down, 0.5f);
        c.keys = {{0, p0}, {2.f / 19, hit, 0.4f}, {6.5f / 19, kneel, 0.4f, 1.3f}, {8.5f / 19, kneel, 0.7f, 1.7f}, {10.5f / 19, fall, 0, 1.f}, {12.f / 19, down, 0.2f}, {15.f / 19, rest, 0.8f}, {1, rest, 1}};
    }
}
}  // namespace
FORGE_ASSET("hero14_form", build);
