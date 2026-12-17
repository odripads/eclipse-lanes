// summon_bear - Bramgar's Spirit Bear: a great brown bear on four legs. Shoulder hump, low heavy head,
// layered fur, bronze skull-plate and shoulder lames over a team-coloured saddle cloth, and claws and
// eyes lit with wild green light. Own quadruped skeleton; all four paws are planted by IK.
#include "kit_wild.h"
using namespace wild;

namespace {
constexpr float GY = 0.135f;   // paw joint above the sole
constexpr float HS = 1.16f;    // head scale
struct Mats {
    BearMats b;
    int strap, team, teamDark, trim;
};

// ------------------------------------------------------------------ the trunk, in rest model space
// One continuous body; pelvis, spine and chest each take a slab of it, so the rest pose has no seams.
const v3 PELVIS{0, 0.84f, -0.50f}, SPINE{0, 0.86f, -0.10f}, CHEST{0, 0.90f, 0.30f}, PEN{0, 1.06f, 0.02f};

float trunk(v3 p) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.86f, 0.27f), {0.325f, 0.365f, 0.42f});
    d = smin(d, ellipsoid(p - v3(0, 1.115f, 0.22f), {0.2f, 0.235f, 0.30f}), 0.11f);     // hump
    d = smin(d, ellipsoid(p - v3(0, 0.80f, -0.16f), {0.325f, 0.325f, 0.43f}), 0.10f);    // belly
    d = smin(d, ellipsoid(p - v3(0, 0.865f, -0.50f), {0.305f, 0.315f, 0.36f}), 0.10f);   // rump
    d = smin(d, ellipsoid(q - v3(0.225f, 0.83f, 0.36f), {0.155f, 0.27f, 0.215f}), 0.07f);   // shoulders
    d = smin(d, ellipsoid(q - v3(0.205f, 0.76f, -0.54f), {0.155f, 0.27f, 0.245f}), 0.07f);  // haunches
    return d;
}
// z0..z1: the slab a bone owns. Past its ends the surface dives under the neighbour.
D trunkFur(v3 p, float z0, float z1, const Mats& m, float lip) {
    float d = trunk(p);
    float ang = std::atan2(p.x, p.y - 0.82f);
    float over = std::max(0.f, std::max(z0 - p.z, p.z - z1));
    d = std::max(d + 0.5f * over, over - 0.13f);  // capped, so the hidden end is closed
    if (lip > 0) d -= lip * smoothstep(0.16f, 0.03f, p.z - z0);
    Fur f{m.b.fur, 0.0035f, 21u, 0.22f * smoothstep(0.55f, 1.2f, p.y) - 0.1f};
    return furWrap(d, ang, -p.z * 0.92f + 0.2f * std::fabs(ang) + 6.f, 19, 0.112f, f);
}
D pelvisPart(v3 l, const Mats& m) {
    v3 p = l + PELVIS, q = mirrorX(p);
    D r = trunkFur(p, -2.f, -0.30f, m, 0);
    const BearMats& b = m.b;
    // fur skirts hanging off the haunches
    r = SU(r, lockD(q, {0.2f, 0.84f, -0.80f}, {0.215f, 0.73f, -0.885f}, {0.2f, 0.585f, -0.905f}, 0.075f, {0, 0.2f, -1}, b.fur, 1.8f, 31), 0.035f);
    r = SU(r, lockD(q, {0.13f, 0.74f, -0.80f}, {0.14f, 0.62f, -0.86f}, {0.12f, 0.47f, -0.85f}, 0.07f, {0, 0.2f, -1}, b.fur, 1.8f, 33), 0.035f);
    r = SU(r, lockD(q, {0.31f, 0.76f, -0.60f}, {0.345f, 0.64f, -0.68f}, {0.32f, 0.50f, -0.73f}, 0.075f, {1, 0.1f, -0.2f}, b.fur, 1.8f, 35), 0.035f);
    r = SU(r, lockD(q, {0.2f, 1.04f, -0.56f}, {0.23f, 0.99f, -0.71f}, {0.21f, 0.87f, -0.85f}, 0.075f, {0.7f, 1, -0.3f}, b.fur, 1.8f, 37), 0.035f);
    return r;
}
D spinePart(v3 l, const Mats& m) {
    v3 p = l + SPINE, q = mirrorX(p);
    D r = trunkFur(p, -0.36f, 0.12f, m, 0);
    const BearMats& b = m.b;
    // belly fringe
    for (int i = 0; i < 3; i++) {
        float z = 0.08f - 0.16f * i;
        r = SU(r, lockD(q, {0.12f, 0.53f, z}, {0.125f, 0.455f, z - 0.05f}, {0.1f, 0.385f, z - 0.14f}, 0.07f, {1, 0, 0.3f}, b.fur, 1.8f, 41 + i), 0.035f);
        r = SU(r, lockD(q, {0.28f, 0.64f, z - 0.05f}, {0.305f, 0.55f, z - 0.1f}, {0.27f, 0.45f, z - 0.18f}, 0.07f, {1, -0.3f, 0}, b.fur, 1.8f, 47 + i), 0.035f);
    }
    return r;
}
D chestPart(v3 l, const Mats& m) {
    v3 p = l + CHEST, q = mirrorX(p);
    D r = trunkFur(p, -0.01f, 2.f, m, 0.004f);
    const BearMats& b = m.b;
    struct L {
        v3 a, m, b;
        float r;
        v3 n;
    };
    static const L ls[] = {
        {{0.1f, 0.62f, 0.55f}, {0.11f, 0.5f, 0.6f}, {0.08f, 0.37f, 0.55f}, 0.08f, {0, 0, 1}},       // breast
        {{0.2f, 0.7f, 0.5f}, {0.23f, 0.57f, 0.55f}, {0.2f, 0.44f, 0.5f}, 0.075f, {0.4f, 0, 1}},
        {{0.06f, 0.78f, 0.62f}, {0.07f, 0.66f, 0.69f}, {0.05f, 0.52f, 0.67f}, 0.08f, {0, 0.2f, 1}},
        {{0.11f, 0.53f, 0.3f}, {0.12f, 0.45f, 0.25f}, {0.1f, 0.38f, 0.16f}, 0.07f, {1, 0, 0.3f}},
        {{0.28f, 0.66f, 0.12f}, {0.315f, 0.55f, 0.06f}, {0.28f, 0.45f, -0.02f}, 0.075f, {1, -0.2f, 0}},  // elbow
    };
    int i = 0;
    for (const L& k : ls) r = SU(r, lockD(q, k.a, k.m, k.b, k.r, k.n, b.fur, 1.8f, 61u + i++), 0.035f);
    return r;
}
// Harness: leather girth with bronze studs, and a breast strap carrying a bronze sun.
D harness(v3 l, const Mats& m) {
    v3 p = l + CHEST;
    float t = trunk(p);
    auto strap = [&](float f, float w) { return smax(std::max(t - 0.034f, -0.02f - t), std::fabs(f) - w, 0.006f); };
    D r{strap(p.z - 0.0f, 0.035f), m.strap};
    float ang = std::atan2(p.x, p.y - 0.82f);
    // breast strap: a V from the shoulders to the sternum
    float v = (p.y - 0.72f) - std::fabs(p.x) * 0.9f;
    if (p.z > 0.35f) r = U(r, smax(strap(v, 0.032f), 0.4f - p.z, 0.004f), m.strap);
    for (int i = 0; i < 12; i++) {
        float a = (i + 0.5f) * 2 * PI / 12;
        if (a < 1.1f || a > 2 * PI - 1.1f) continue;  // those would poke through the cloth
        float da = std::atan2(std::sin(ang - a), std::cos(ang - a));
        v3 k{da * 0.36f, p.z, t - 0.044f};
        r = U(r, ellipsoid(k, {0.016f, 0.016f, 0.011f}), m.b.bronzeHi);
    }
    v3 c = rot(p - v3(0, 0.73f, 0.705f), {-14, 0, 0});
    float rad = length(v2(c.x, c.y)), an = std::atan2(c.y, c.x);
    float disc = extrude(rad - 0.072f - 0.012f * std::pow(std::fabs(std::cos(an * 4)), 3.f), c.z, 0.014f) - 0.006f;
    D s{disc, m.b.bronze};
    if (std::fabs(rad - 0.056f) < 0.008f) s.m = m.b.bronzeHi, s.d -= 0.005f;
    s = U(s, ellipsoid(c - v3(0, 0, 0.014f), {0.034f, 0.034f, 0.018f}), m.b.bronzeHi);
    return U(r, s);
}
// Saddle cloth over the hump (chest) and a pennant down the back (spine). `trimOnly`: the gold hem.
float clothOutline(v3 p, bool back) {
    float arc = std::fabs(std::atan2(p.x, p.y - 0.82f)) * 0.4f;
    if (!back) {
        float hem = 0.5f - 0.75f * std::fabs(p.z - 0.19f);
        return std::max((arc - hem) * 0.85f, std::max(p.z - 0.385f + arc * 0.16f, 0.03f - p.z + arc * 0.1f));
    }
    float w = 0.33f - 0.66f * std::max(0.f, 0.02f - p.z);
    return std::max((arc - w) * 0.86f, p.z - 0.12f);
}
// Woven pattern: an inner border line and a knot of leaves, in a darker grey that still takes the tint.
int clothPaint(float u, float z, float d2, const Mats& m) {
    if (std::fabs(d2 + 0.052f) < 0.0065f) return m.teamDark;
    float k = std::fabs(std::sin(u * 26.f)) * 0.045f, w = std::fmod(z + 4.f, 0.13f) - 0.065f;
    if (d2 < -0.07f && std::fabs(std::fabs(w) - k) < 0.006f) return m.teamDark;
    return m.team;
}
D saddle(v3 p, bool back, bool trim, const Mats& m) {
    float t = trunk(p);
    float ang = std::atan2(p.x, p.y - 0.82f);
    float fold = 0.008f * std::cos(ang * 13.f + 2.f * std::sin(p.z * 9.f)) * smoothstep(0.1f, 0.5f, std::fabs(ang));
    float off = (back ? 0.043f : 0.052f) + fold;
    float d2 = clothOutline(p, back);
    if (!trim) return {smax(std::max(t - off - 0.01f, 0.012f - t), d2, 0.006f) * 0.85f, clothPaint(ang * 0.4f, p.z, d2, m)};
    float band = std::max(d2 - 0.004f, -d2 - 0.026f);
    if (back) band = std::max(band, p.z - 0.02f);  // its front edge lies under the saddle
    D r{smax(std::max(t - off - 0.018f, -0.02f - t), band, 0.004f) * 0.85f, m.trim};
    if (!back) {
        // a paw sign worked in gold on top of the hump, read from above
        v2 u{ang * 0.36f, p.z - 0.2f};
        float g = length(v2(u.x, (u.y + 0.03f) * 1.25f)) - 0.056f;
        for (int i = 0; i < 4; i++) {
            float a = (-0.95f + 0.633f * i);
            g = std::min(g, length(u - v2(0.1f * std::sin(a), 0.1f * std::cos(a) - 0.03f)) - 0.026f);
        }
        r = U(r, smax(std::max(t - off - 0.028f, -0.02f - t), g, 0.006f) * 0.85f, m.trim);
    }
    return r;
}

// ------------------------------------------------------------------ neck
D neckPart(v3 p, const Mats& m) {
    const BearMats& b = m.b;
    float d = rcone(p, {0, -0.06f, -0.16f}, {0, 0.015f, 0.2f}, 0.265f, 0.2f);
    float ang = std::atan2(p.x, p.y + 0.03f);
    Fur f{b.fur, 0.0035f, 71u};
    D r = furWrap(d, ang, -p.z * 0.95f + 0.16f * std::fabs(ang) + 4.f, 15, 0.1f, f);
    v3 q = mirrorX(p);
    struct L {
        v3 a, m, b;
        float r;
        v3 n;
    };
    static const L ls[] = {
        {{0.0f, 0.2f, 0.1f}, {0.0f, 0.275f, -0.02f}, {0.0f, 0.3f, -0.2f}, 0.08f, {0, 1, 0.3f}},  // nape crest
        {{0.1f, 0.17f, 0.12f}, {0.14f, 0.23f, 0.0f}, {0.16f, 0.23f, -0.17f}, 0.075f, {0.5f, 1, 0}},
        {{0.18f, 0.05f, 0.14f}, {0.26f, 0.05f, 0.02f}, {0.31f, 0.0f, -0.12f}, 0.08f, {1, 0.4f, 0}},
        {{0.18f, -0.08f, 0.14f}, {0.25f, -0.15f, 0.05f}, {0.27f, -0.25f, -0.06f}, 0.08f, {1, -0.2f, 0.3f}},
        {{0.1f, -0.16f, 0.12f}, {0.13f, -0.26f, 0.07f}, {0.12f, -0.37f, -0.01f}, 0.08f, {0.3f, -0.2f, 1}},
        {{0.0f, -0.17f, 0.14f}, {0.0f, -0.28f, 0.11f}, {0.0f, -0.41f, 0.04f}, 0.08f, {0, -0.2f, 1}},
    };
    int i = 0;
    for (const L& k : ls) r = SU(r, lockD(q, k.a, k.m, k.b, k.r, k.n, b.fur, 1.8f, 81u + i++), 0.035f);
    return r;
}

// ------------------------------------------------------------------ shoulder lames (pad space, right side)
D pauldron(v3 p, const Mats& m) {
    const BearMats& b = m.b;
    D r = NONE;
    v3 c{-0.105f, -0.16f, 0.f};
    for (int i = 2; i >= 0; i--) {
        v3 q = p - c;
        float ex = 0.012f * (2 - i);
        float sh = ellipsoid(q, v3(0.255f, 0.35f, 0.265f) + v3(ex));
        float arc = std::atan2(q.x, q.y) * 0.285f;
        static const v2 top[] = {{-0.16f, -0.035f}, {-0.215f, 0.07f}, {-0.19f, 0.17f}, {-0.085f, 0.2f}, {0, 0.262f},
                                 {0.085f, 0.2f},    {0.19f, 0.17f},   {0.215f, 0.07f}, {0.16f, -0.035f}};
        static const v2 low[] = {{-0.19f, 0.f},   {-0.2f, 0.09f}, {-0.09f, 0.115f}, {0, 0.165f},
                                 {0.09f, 0.115f}, {0.2f, 0.09f},  {0.19f, 0.f}};
        float z = p.z / (1.f - 0.07f * i);
        float d2 = i == 0 ? poly2(v2(z, arc), top, 9) : poly2(v2(z, arc - 0.085f - 0.095f * i), low, 7);
        D pl = plateD(sh, d2, 0.012f, 0.017f, b.bronze, b.bronzeHi, 0.03f);
        if (i == 0) {
            float sc = std::min(spiral2(v2(std::fabs(z) - 0.088f, arc - 0.1f), 0.026f, 0.055f, 0.6f), std::fabs(std::fabs(z) * 0.55f + 0.2f - arc));
            if (sc < 0.0042f && pl.m == b.bronze) {
                pl.m = b.engrave;
            }
            // a boss with a green ember
            v3 k{z, arc - 0.1f, sh - 0.012f};
            pl = U(pl, rbox(rot(v3(k.x, k.y, k.z), {0, 0, 45}), {0.034f, 0.034f, 0.016f}, 0.007f), b.bronzeHi);
            pl = U(pl, ellipsoid(k - v3(0, 0, 0.014f), {0.019f, 0.024f, 0.013f}), b.glow);
        } else {
            for (int s = -1; s <= 1; s += 2) {
                v3 k{z - s * 0.15f, arc - 0.135f - 0.095f * i, sh - 0.012f};
                pl = U(pl, sphere(k, 0.0145f), b.bronzeHi);
            }
        }
        r = U(r, pl);
    }
    return r;
}

// ------------------------------------------------------------------ legs
D foreUpper(v3 p, const Mats& m) {
    float d = rcone3(p, {-0.01f, 0.03f, 0}, {0.012f, -0.17f, 0.005f}, {0, -0.38f, 0}, 0.165f, 0.142f, 0.112f, 0.04f);
    Fur f{m.b.fur, 0.0035f, 101u};
    D r = furLimb(d, p, 9, 0.095f, f);
    r = SU(r, lockD(p, {0.0f, -0.27f, -0.08f}, {0.01f, -0.38f, -0.15f}, {0, -0.52f, -0.16f}, 0.072f, {0.4f, 0, -1}, m.b.fur, 1.7f, 103), 0.03f);
    r = SU(r, lockD(p, {0.08f, -0.2f, -0.05f}, {0.12f, -0.31f, -0.08f}, {0.1f, -0.44f, -0.09f}, 0.07f, {1, 0, -0.4f}, m.b.fur, 1.7f, 105), 0.03f);
    return r;
}
D foreLower(v3 p, const Mats& m) {
    float d = rcone3(p, {0, 0.0f, 0}, {0.006f, -0.14f, 0.0f}, {0, -0.39f, 0.015f}, 0.12f, 0.116f, 0.097f, 0.03f);
    Fur f{m.b.fur, 0.0035f, 111u};
    D r = furLimb(d, p, 8, 0.085f, f);
    r = SU(r, lockD(p, {0.0f, -0.15f, -0.07f}, {0, -0.26f, -0.125f}, {0, -0.37f, -0.12f}, 0.06f, {0, 0, -1}, m.b.fur, 1.7f, 113), 0.03f);
    // bronze cuff
    float cuff = rcone(p, {0, -0.2f, 0.0f}, {0, -0.33f, 0.012f}, 0.135f, 0.122f);
    float z = p.y + 0.265f + 0.03f * std::cos(std::atan2(p.x, p.z));
    D c{smax(cuff - 0.012f, std::fabs(z) - 0.06f, 0.005f), m.b.bronze};
    if (std::fabs(std::fabs(z) - 0.05f) < 0.011f) c.m = m.b.bronzeHi, c.d -= 0.005f;
    else if (std::fabs(std::fabs(std::fmod(std::atan2(p.x, p.z) * 0.13f + 4.f, 0.07f) - 0.035f) - 0.018f - z * 0.3f) < 0.0035f) c.m = m.b.engrave;
    return U(r, c);
}
D hindUpper(v3 p, const Mats& m) {
    float d = rcone3(p, {-0.015f, 0.02f, -0.02f}, {0.02f, -0.15f, 0.015f}, {0, -0.37f, 0.02f}, 0.19f, 0.175f, 0.115f, 0.05f);
    Fur f{m.b.fur, 0.0035f, 121u};
    D r = furLimb(d, p, 10, 0.1f, f);
    r = SU(r, lockD(p, {0.04f, -0.16f, -0.13f}, {0.06f, -0.29f, -0.17f}, {0.03f, -0.43f, -0.15f}, 0.075f, {0.4f, 0, -1}, m.b.fur, 1.7f, 123), 0.03f);
    return r;
}
D hindLower(v3 p, const Mats& m) {
    float d = rcone3(p, {0, 0.f, 0}, {0.004f, -0.13f, -0.012f}, {0, -0.36f, 0}, 0.12f, 0.11f, 0.09f, 0.03f);
    Fur f{m.b.fur, 0.0035f, 131u};
    D r = furLimb(d, p, 8, 0.085f, f);
    r = SU(r, lockD(p, {0.0f, -0.1f, -0.07f}, {0, -0.22f, -0.12f}, {0, -0.34f, -0.1f}, 0.06f, {0, 0, -1}, m.b.fur, 1.7f, 133), 0.03f);
    return r;
}
D paw(v3 p, const Mats& m, bool hind) {
    const BearMats& b = m.b;
    float L = hind ? 1.f : 1.06f;
    float d = ellipsoid(p - v3(0, -0.05f, 0.055f), {0.124f, 0.088f, 0.165f});
    d = smin(d, sphere(p - v3(0, 0.0f, 0.0f), 0.1f), 0.04f);
    float toes = 1e9f;
    for (int i = 0; i < 5; i++) {
        float x = (-0.1f + 0.05f * i) * L, z = 0.185f - 0.028f * (i - 2) * (i - 2) * 0.5f;
        toes = std::min(toes, ellipsoid(p - v3(x, -0.078f, z), {0.031f, 0.05f, 0.06f}));
    }
    d = smin(d, toes, 0.014f);
    Fur f{b.fur, 0.0035f, 141u};
    D r = furry(d, (p.x / 0.052f) + 20.f, (p.z - p.y * 0.8f) / 0.062f + 20.f, 0, f);
    r.d = std::max(r.d, -(p.y + GY));
    if (p.y < -0.118f) r.m = b.nose;
    for (int i = 0; i < 5; i++) {
        float x = (-0.1f + 0.05f * i) * L, z = 0.215f - 0.014f * (i - 2) * (i - 2);
        float len = hind ? 0.7f : 1.f;
        r = U(r, clawD(p, {x, -0.066f, z}, {x * 1.05f, -0.05f, z + 0.085f * len}, {x * 1.14f, -0.122f, z + 0.155f * len}, 0.0185f, b.glow, b.glowDeep, b.nose));
    }
    return r;
}
D tail(v3 p, const Mats& m) {
    const BearMats& b = m.b;
    D r{ellipsoid(p - v3(0, -0.02f, -0.04f), {0.085f, 0.085f, 0.08f}), b.fur.t[2]};
    r = SU(r, lockD(p, {0, 0.05f, -0.03f}, {0, 0.02f, -0.12f}, {0, -0.17f, -0.17f}, 0.075f, {0, 0.6f, -1}, b.fur, 1.4f, 151, 0.12f), 0.04f);
    r = SU(r, lockD(mirrorX(p), {0.05f, 0.03f, -0.02f}, {0.085f, -0.03f, -0.07f}, {0.065f, -0.2f, -0.1f}, 0.055f, {1, 0.4f, -1}, b.fur, 1.5f, 153, 0.08f), 0.04f);
    return r;
}

void build(Asset& a) {
    a.cell = 168;
    a.ppm = 41;
    a.anchor = {84, 110};
    a.worldHeight = 66;
    a.lineDepth = 0.07f;
    a.triBudget = 9000;
    a.texSize = 1024;
    a.meshVoxel = 0.006f;
    a.meshErr = 0.1f;
    a.aoRadius = 0.085f;

    Mats m;
    m.b = bearMats(a, tones(a, {0x3d281a, 0x573923, 0x6f4a2d, 0x86603c, 0xa47c50}), tones(a, {0x5a4330, 0x7d6044, 0x9b7a57, 0xb29069, 0xc8a97f}));
    m.strap = a.mat(leather(rgb(0x5a3822)));
    m.team = a.mat(teamMat());
    m.trim = a.mat(metal(rgb(0xc99c4c), 26, 0.7f, 0.7f));
    m.teamDark = a.mat(teamMat(rgb(0x9c9c9c), rgb(0x757575)));

    a.bone("root", "", {0, 0, 0});
    a.bone("pelvis", "root", PELVIS);
    a.bone("spine", "pelvis", SPINE - PELVIS);
    a.bone("chest", "spine", CHEST - SPINE);
    a.bone("pennant", "spine", {0, 0.2f, 0.12f});
    a.bone("neck", "chest", {0, 0.085f, 0.36f});
    a.bone("head", "neck", {0, -0.0035f, 0.22f});
    a.bone("jaw", "head", {0, JAW_Y * HS, JAW_Z * HS});
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.bone("pad" + x, "chest", {s * 0.235f, 0.13f, 0.10f});
        a.bone("fl_up" + x, "chest", {s * 0.23f, -0.07f, 0.10f});
        a.bone("fl_lo" + x, "fl_up" + x, {0, -0.38f, 0});
        a.bone("fl_paw" + x, "fl_lo" + x, {0, -0.38f, 0});
        a.bone("hd_up" + x, "pelvis", {s * 0.205f, -0.05f, -0.04f});
        a.bone("hd_lo" + x, "hd_up" + x, {0, -0.37f, 0});
        a.bone("hd_paw" + x, "hd_lo" + x, {0, -0.35f, 0});
    }
    a.bone("tail", "pelvis", {0, 0.1f, -0.33f});

    const float V = 0.0055f;
    a.part("rump", "pelvis", v3(-0.46f, 0.36f, -1.0f) - PELVIS, v3(0.46f, 1.3f, -0.1f) - PELVIS, [=](v3 p) { return pelvisPart(p, m); }).voxel = V;
    a.part("belly", "spine", v3(-0.5f, 0.32f, -0.62f) - SPINE, v3(0.5f, 1.36f, 0.4f) - SPINE, [=](v3 p) { return spinePart(p, m); }).voxel = V;
    a.part("chest", "chest", v3(-0.48f, 0.33f, -0.26f) - CHEST, v3(0.48f, 1.46f, 0.82f) - CHEST, [=](v3 p) { return chestPart(p, m); }).voxel = V;
    a.part("harness", "chest", v3(-0.46f, 0.4f, -0.08f) - CHEST, v3(0.46f, 1.46f, 0.8f) - CHEST, [=](v3 p) { return harness(p, m); }, 1).voxel = V;
    a.part("saddle", "chest", v3(-0.48f, 0.5f, -0.06f) - CHEST, v3(0.48f, 1.48f, 0.48f) - CHEST, [=](v3 p) { return saddle(p + CHEST, false, false, m); }, 2).team = true;
    a.part("saddle_trim", "chest", v3(-0.48f, 0.5f, -0.06f) - CHEST, v3(0.48f, 1.48f, 0.48f) - CHEST, [=](v3 p) { return saddle(p + CHEST, false, true, m); }, 2);
    a.part("pennant", "pennant", v3(-0.46f, 0.6f, -0.62f) - PEN, v3(0.46f, 1.4f, 0.16f) - PEN, [=](v3 p) { return saddle(p + PEN, true, false, m); }, 2).team = true;
    a.part("pennant_trim", "pennant", v3(-0.46f, 0.6f, -0.62f) - PEN, v3(0.46f, 1.4f, 0.16f) - PEN, [=](v3 p) { return saddle(p + PEN, true, true, m); }, 2);
    a.part("neck", "neck", {-0.4f, -0.46f, -0.46f}, {0.4f, 0.36f, 0.44f}, [=](v3 p) { return neckPart(p, m); }).voxel = V;
    a.part("head", "head", v3(-0.3f, -0.3f, -0.22f) * HS, v3(0.3f, 0.34f, 0.5f) * HS, [=](v3 p) { return bearHead(p, m.b, HS, true, 7u); }, 1).voxel = 0.0042f;
    a.part("jaw", "jaw", v3(-0.12f, -0.2f, -0.08f) * HS, v3(0.12f, 0.07f, 0.32f) * HS, [=](v3 p) { return bearJaw(p, m.b, HS, 9u); }, 1).voxel = 0.004f;
    a.part("tail", "tail", {-0.17f, -0.25f, -0.23f}, {0.17f, 0.15f, 0.08f}, [=](v3 p) { return tail(p, m); }, 1);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("pauldron" + x, "pad" + x, {s > 0 ? -0.2f : -0.24f, -0.42f, -0.28f}, {s > 0 ? 0.24f : 0.2f, 0.4f, 0.28f},
               [=](v3 p) { return pauldron(mir(p), m); }, 2).voxel = 0.0045f;
        a.part("fl_up" + x, "fl_up" + x, {-0.22f, -0.58f, -0.24f}, {0.22f, 0.24f, 0.22f}, [=](v3 p) { return foreUpper(mir(p), m); }).voxel = V;
        a.part("fl_lo" + x, "fl_lo" + x, {-0.18f, -0.51f, -0.19f}, {0.18f, 0.16f, 0.18f}, [=](v3 p) { return foreLower(mir(p), m); }).voxel = V;
        a.part("fl_paw" + x, "fl_paw" + x, {-0.16f, -0.15f, -0.14f}, {0.16f, 0.13f, 0.4f}, [=](v3 p) { return paw(mir(p), m, false); }, 1).voxel = 0.0045f;
        a.part("hd_up" + x, "hd_up" + x, {-0.25f, -0.51f, -0.26f}, {0.25f, 0.25f, 0.24f}, [=](v3 p) { return hindUpper(mir(p), m); }).voxel = V;
        a.part("hd_lo" + x, "hd_lo" + x, {-0.17f, -0.48f, -0.18f}, {0.17f, 0.16f, 0.16f}, [=](v3 p) { return hindLower(mir(p), m); }).voxel = V;
        a.part("hd_paw" + x, "hd_paw" + x, {-0.16f, -0.15f, -0.14f}, {0.16f, 0.13f, 0.36f}, [=](v3 p) { return paw(mir(p), m, true); }, 1).voxel = 0.0045f;
    }

    // ---- rig: the shoulder lames ride the legs a little
    int fr = a.boneIndex("fl_up_r"), fl = a.boneIndex("fl_up_l"), pr = a.boneIndex("pad_r"), pl = a.boneIndex("pad_l");
    int sp = a.boneIndex("spine"), pen = a.boneIndex("pennant");
    const Asset* A = &a;
    a.rig = [=](Pose& P) {
        P.rot[pen] = P.rot[sp] * -0.75f;  // the pennant's tail follows the rump, not the back
        for (auto [up, pad] : {std::pair<int, int>{fr, pr}, {fl, pl}}) {
            v3 r = P.rot[up];
            P.rot[pad] += v3(clampf(r.x * 0.16f, -14, 10), 0, clampf(r.z * 0.2f, -8, 8));
        }
        for (const char* x : {"_r", "_l"}) {
            std::string e = x;
            groundLimb(*A, P, "fl_up" + e, "fl_lo" + e, "fl_paw" + e, -1, {{0, -GY, -0.1f}, {0.11f, -0.135f, 0.34f}, {-0.11f, -0.135f, 0.34f}, {0.1f, -0.08f, 0}, {-0.1f, -0.08f, 0}});
            groundLimb(*A, P, "hd_up" + e, "hd_lo" + e, "hd_paw" + e, 1, {{0, -GY, -0.1f}, {0.11f, -0.135f, 0.29f}, {-0.11f, -0.135f, 0.29f}, {0.1f, -0.08f, 0}, {-0.1f, -0.08f, 0}});
        }
    };

    // ================================================================== animation
    const float FX = 0.235f, HX = 0.215f, FZ = 0.42f, HZ = -0.56f;
    auto legAt = [&](Pose& p, const std::string& pre, int side, v3 at, float pitch, float yaw = 0) {
        std::string x = side > 0 ? "_r" : "_l";
        ik(a, p, pre + "_up" + x, pre + "_lo" + x, pre + "_paw" + x, at, pre == "hd" ? 1 : -1, rotY(yaw) * v3(1, 0, 0));
        orient(a, p, pre + "_paw" + x, rotY(yaw) * rotX(pitch));
    };
    // A planted paw rolled by `pitch`: keeps the toes (pitch > 0) or heel on the ground.
    auto plantY = [](float pitch) { return GY + (pitch > 0 ? 0.0032f * pitch : -0.0012f * pitch); };
    auto feet = [&](Pose& p) {
        legAt(p, "fl", 1, {FX, GY, FZ + 0.07f}, 0, 5);
        legAt(p, "fl", -1, {-FX, GY, FZ - 0.05f}, 0, -5);
        legAt(p, "hd", 1, {HX, GY, HZ - 0.06f}, 0, 8);
        legAt(p, "hd", -1, {-HX, GY, HZ + 0.1f}, 0, -8);
    };
    auto stance = [&](float breath, float sway) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0.012f * sway, -0.03f + 0.008f * breath, 0);
        s.r("pelvis", 1, 0, 1.2f * sway);
        s.r("spine", -1.5f * breath, 0, 0);
        s.r("chest", 2 + breath, -1.5f * sway, -1.f * sway);
        s.r("neck", 9 - 2 * breath, 5 * sway, 0);
        s.r("head", 3 + 2.f * breath, 8 * sway, 3 * sway);
        s.r("jaw", 5 + 3 * breath);
        s.r("tail", 0, 8 * sway, 0);
        feet(p);
        return p;
    };
    // ---- idle: deep breaths, the head swaying, weight rolling from paw to paw
    {
        Clip& c = a.clip("idle", 24, 10, true);
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            c.keys.push_back({t, stance(0.5f - 0.5f * std::cos(4 * PI * t), std::sin(2 * PI * t))});
        }
    }
    // ---- run: a rolling lope. Hind pair drives, the back flexes, the fore pair reaches and catches.
    {
        Clip& c = a.clip("run", 14, 18, true);
        c.travel = {0, 0, 5.f};
        const int N = 14;
        for (int i = 0; i < N; i++) {
            float t = i / (float)N, w = 2 * PI * t;
            Pose p = a.pose();
            Sym s{a, p};
            float flex = std::sin(w);            // +1: gathered, back arched; -1: stretched out
            s.t("root", 0, -0.02f + 0.055f * std::cos(w - 2.4f), 0.05f * std::sin(w + 0.5f));
            s.r("pelvis", 2 + 10 * std::sin(w + 0.5f), 0, 3.5f * std::cos(w));
            s.r("spine", 3 + 8 * flex, 3 * std::cos(w), -2 * std::cos(w));
            s.r("chest", -4 - 9 * std::sin(w - 0.4f), 0, -3.5f * std::cos(w));
            s.r("neck", 4 + 7 * std::sin(w - 1.0f), 0, 0);
            s.r("head", -3 + 6 * std::sin(w - 1.5f), 0, 3 * std::cos(w));
            s.r("jaw", 14 + 5 * flex);
            s.r("tail", -15 + 15 * flex, 0, 0);
            auto leg = [&](const std::string& pre, int side, float q, float cx, float cz, float reach, float back, float lift) {
                q -= std::floor(q);
                const float duty = 0.42f;
                v3 at;
                float pitch;
                if (q < duty) {
                    float u = q / duty;
                    pitch = mixf(-10, 34, u * u * u);
                    at = {side * cx, plantY(pitch), cz + mixf(reach, -back, u)};
                } else {
                    float u = (q - duty) / (1 - duty);
                    pitch = u < 0.45f ? mixf(34, 62, std::sin(u / 0.45f * PI * 0.5f)) : mixf(62, -10, smoothstep(0.45f, 1.f, u));
                    at = {side * cx, plantY(std::min(pitch, 40.f)) + lift * std::sin(u * PI), cz + mixf(-back, reach, smoothstep(0, 1, u))};
                }
                legAt(p, pre, side, at, pitch, side * 4.f);
            };
            leg("fl", 1, t + 0.02f, FX - 0.03f, FZ + 0.04f, 0.36f, 0.4f, 0.22f);
            leg("fl", -1, t - 0.11f, FX - 0.03f, FZ + 0.04f, 0.36f, 0.4f, 0.22f);
            leg("hd", 1, t + 0.5f, HX, HZ + 0.06f, 0.4f, 0.36f, 0.2f);
            leg("hd", -1, t + 0.40f, HX, HZ + 0.06f, 0.4f, 0.36f, 0.2f);
            c.keys.push_back({t, p});
        }
    }
    // Rearing: the trunk swings up around the planted hind paws.
    auto rear = [&](float up, float fwd, float y) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, y, fwd);
        s.r("pelvis", -up * 0.72f, 0, 0);
        s.r("spine", -up * 0.16f, 0, 0);
        s.r("chest", -up * 0.12f, 0, 0);
        s.r("neck", up * 0.45f, 0, 0);
        s.r("head", up * 0.3f, 0, 0);
        legAt(p, "hd", 1, {HX + 0.06f, GY, HZ - 0.02f}, 0, 14);
        legAt(p, "hd", -1, {-HX - 0.06f, GY, HZ + 0.12f}, 0, -14);
        s.r("tail", 10, 0, 0);
        return p;
    };
    auto chestPt = [&](Pose& p, v3 l) { return fk(a, p, a.boneIndex("chest"))(l); };
    // ---- attack: gathers, rears onto its haunches, and a paw comes round in a raking swipe
    {
        Clip& c = a.clip("attack", 20, 20, false, 9);
        Pose p0 = stance(0, 0);
        Pose load = a.pose();
        {
            Sym s{a, load};
            s.t("root", 0, -0.1f, -0.14f).r("pelvis", -4).r("spine", 4).r("chest", 10).r("neck", -4, -8, 0).r("head", -4, -8, 0).r("jaw", 12);
            feet(load);
        }
        Pose up = rear(48, -0.08f, -0.02f);
        {
            Sym s{a, up};
            PoseEd{a, up}.radd("chest", 0, 16, 6);
            s.r("neck", 22, 10, 0).r("head", 14, 8, -8).r("jaw", 30);
            legAt(up, "fl", 1, chestPt(up, {0.62f, 0.12f, 0.42f}), -70, 20);
            legAt(up, "fl", -1, chestPt(up, {-0.22f, -0.5f, 0.42f}), 40);
            up.glow = 1.5f;
        }
        Pose hit = rear(14, 0.16f, -0.08f);
        {
            Sym s{a, hit};
            PoseEd{a, hit}.radd("chest", 8, -20, -8);
            s.r("neck", 6, 6, 0).r("head", -2, 10, 6).r("jaw", 38);
            legAt(hit, "fl", 1, {0.02f, 0.62f, 1.12f}, 12, -38);
            legAt(hit, "fl", -1, {-0.27f, GY + 0.02f, 0.62f}, 0, -8);
            hit.glow = 2.2f;
        }
        Pose through = rear(3, 0.16f, -0.13f);
        {
            Sym s{a, through};
            PoseEd{a, through}.radd("chest", 10, -16, -5);
            s.r("neck", 2, 12, 0).r("head", -6, 10, 4).r("jaw", 18);
            legAt(through, "fl", 1, {-0.08f, GY + 0.1f, 0.86f}, 10, -30);
            legAt(through, "fl", -1, {-0.27f, GY, 0.6f}, 0, -8);
        }
        c.keys = {{0, p0},           {3.f / 19, load, 0.6f},   {6.f / 19, up, 0.3f}, {7.f / 19, up, 0.8f, 1.6f},
                  {9.f / 19, hit, 0}, {11.f / 19, through, 0.5f}, {13.f / 19, through, 0.7f}, {1, p0, 1}};
    }
    // ---- cast: stands tall and roars, forepaws spread, then drops back onto all fours
    {
        Clip& c = a.clip("cast", 26, 18, false, 10);
        Pose p0 = stance(0, 0);
        Pose load = a.pose();
        Sym{a, load}.t("root", 0, -0.11f, -0.12f).r("pelvis", -3).r("chest", 12).r("neck", 16).r("head", 18).r("jaw", 2);
        feet(load);
        auto tall = [&](float k) {
            Pose p = rear(78, -0.12f, 0.04f);
            Sym s{a, p};
            s.r("neck", 33 - 6 * k, 5 * k, 0).r("head", 30 - 8 * k, -4 * k, 4 * k).r("jaw", 40 + 6 * k);
            for (int side : {1, -1}) legAt(p, "fl", side, chestPt(p, {side * (0.56f + 0.03f * k), -0.14f + 0.06f * k, 0.5f}), -62 - 8 * k, side * 24.f);
            p.glow = 2.6f;
            return p;
        };
        Pose drop = a.pose();
        Sym{a, drop}.t("root", 0, -0.1f, 0.06f).r("pelvis", 3).r("chest", 10).r("neck", -6).r("head", -4).r("jaw", 14);
        feet(drop);
        c.keys = {{0, p0},           {4.f / 25, load, 0.7f, 1.4f}, {9.f / 25, tall(0), 0.3f}, {11.f / 25, tall(1), 0.2f}, {14.f / 25, tall(-0.6f), 0.2f},
                  {16.f / 25, tall(0.5f), 0.6f, 1.7f}, {20.f / 25, drop, 0.4f}, {1, p0, 1}};
    }
    // ---- death: staggers, the forelegs fold, and it rolls over onto its side
    {
        Clip& c = a.clip("death", 22, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = a.pose();
        {
            Sym s{a, hit};
            s.t("root", 0.02f, -0.05f, -0.06f).r("pelvis", -3, 0, 3).r("chest", -6, 6, -5).r("neck", -16, 10, 0).r("head", -14, 8, -10).r("jaw", 34);
            feet(hit);
            hit.glow = 1.2f;
        }
        Pose kneel = a.pose();
        {
            Sym s{a, kneel};
            s.t("root", 0.04f, -0.12f, 0.02f).r("pelvis", 9, 0, -6).r("spine", 5, 0, -4).r("chest", 3, 0, -6).r("neck", 2, 0, 0).r("head", -4, 0, -10).r("jaw", 14);
            legAt(kneel, "fl", 1, {FX + 0.1f, GY + 0.01f, FZ + 0.06f}, 4, 14);
            legAt(kneel, "fl", -1, {-FX - 0.06f, GY + 0.01f, FZ + 0.18f}, 4, -14);
            legAt(kneel, "hd", 1, {HX + 0.04f, GY, HZ + 0.1f}, 0, 14);
            legAt(kneel, "hd", -1, {-HX - 0.02f, GY, HZ + 0.16f}, 0, -14);
            kneel.glow = 0.7f;
        }
        auto lying = [&](float roll, float limp) {
            Pose p = a.pose();
            Sym s{a, p};
            s.r("root", 0, 0, -roll);
            s.r("pelvis", 0, 0, 0).r("spine", 4, -3, 0).r("chest", 4, -4, 0);
            s.r("neck", 10, 10 * limp, 0).r("head", 8, 12 * limp, -4 * limp).r("jaw", 16);
            s.r("fl_up_r", -34).r("fl_lo_r", -32).r("fl_paw_r", 30);
            s.r("fl_up_l", -8, 0, 9).r("fl_lo_l", -46).r("fl_paw_l", 34);
            s.r("hd_up_r", -30).r("hd_lo_r", 44).r("hd_paw_r", 12);
            s.r("hd_up_l", -8, 0, 8).r("hd_lo_l", 34).r("hd_paw_l", 20);
            p.glow = 0.1f;
            return p;
        };
        // lying on the right side: the trunk's half width above the ground
        Pose tip = lying(46, 0.2f), down = lying(84, 1.f), rest = lying(82, 1.1f);
        Sym{a, tip}.t("root", -0.5f, 0.24f, 0);
        Sym{a, down}.t("root", -0.72f, 0.345f, 0);
        Sym{a, rest}.t("root", -0.72f, 0.325f, 0);
        c.keys = {{0, p0},           {2.5f / 21, hit, 0.4f}, {7.f / 21, kneel, 0.5f, 1.6f}, {10.f / 21, tip, 0, 1.2f},
                  {13.f / 21, down, 0.1f}, {15.f / 21, rest, 0.6f}, {1, rest, 1}};
    }
}
}  // namespace
FORGE_ASSET("summon_bear", build);
