// hero14 - Bramgar, the Wildheart Druid: a powerful old man of the deep woods. Silver mane swept back,
// braided beard, fur collar under two bronze suns, bark-and-antler shoulders over a leaf mantle, a ragged
// leaf cloak, and a tall living staff whose hooked head curls around a seed of green light.
#include "kit_wild.h"
using namespace wild;

namespace {
constexpr float GY = 0.085f;    // ankle above the sole
constexpr float HS = 1.2f;      // head scale
constexpr float FIST = 1.42f;   // hand scale
constexpr float BUTT = 1.02f;   // staff below the grip
const v3 PELVIS{0, 0.98f, 0}, SPINE{0, 1.12f, 0}, CHEST{0, 1.34f, 0};

struct Mats {
    BearMats b;          // bronze, glows, teeth
    Tones hair, fur;
    LeafTones leaf, moss, team;
    int skin, skinLo, skinHi, lip, eye;
    int vest, vestHi, strap, strapDark, wrap, wrapDark, pants, pantsDark, boot;
    int wood, woodHi, woodLo, bone, boneTip, amber, green;
};
struct L {
    v3 a, m, b;
    float r;
    v3 n;
};
D locks(D r, v3 q, const L* ls, int n, const Tones& c, uint32_t seed, float k = 0.02f, float lift = 0, float s = 1.7f) {
    for (int i = 0; i < n; i++) r = SU(r, lockD(q, ls[i].a, ls[i].m, ls[i].b, ls[i].r, ls[i].n, c, s, seed + i, lift), k);
    return r;
}

// ------------------------------------------------------------------ trunk, in rest model space
float trunk(v3 p) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.96f, 0.0f), {0.19f, 0.16f, 0.155f});
    d = smin(d, ellipsoid(p - v3(0, 1.13f, 0.015f), {0.185f, 0.2f, 0.15f}), 0.06f);
    d = smin(d, ellipsoid(p - v3(0, 1.36f, 0.0f), {0.235f, 0.22f, 0.17f}), 0.06f);
    d = smin(d, ellipsoid(q - v3(0.1f, 1.41f, 0.085f), {0.125f, 0.1f, 0.1f}), 0.035f);
    d = smin(d, ellipsoid(q - v3(0.17f, 1.5f, -0.02f), {0.14f, 0.085f, 0.115f}), 0.06f);
    d = smin(d, ellipsoid(p - v3(0, 1.55f, -0.04f), {0.13f, 0.1f, 0.12f}), 0.05f);
    return d;
}
// Leather vest open over a mossy tunic.
D torso(v3 p, float y0, float y1, const Mats& m) {
    float d = trunk(p);
    float over = std::max(0.f, std::max(y0 - p.y, p.y - y1));
    d = std::max(d + 0.5f * over, over - 0.09f);
    float ang = std::atan2(p.x, p.z), aa = std::fabs(ang);
    float open = aa - 0.62f - 1.0f * sat((p.y - 1.25f) * 1.6f);
    float rel = 0;
    if (open < 0) return {d - 0.003f, leafShingles(ang / 0.3f + 20.f, -p.y / 0.07f + 40.f, 0, 5u, m.moss, &rel)};
    if (open < 0.07f) return {d - 0.011f * smoothstep(0.f, 0.03f, open), open < 0.05f ? m.vestHi : m.strapDark};
    float seam = std::fabs(std::fmod(aa + 0.02f, 0.55f) - 0.275f);
    return {d - 0.011f, seam < 0.016f ? m.strapDark : m.vest};
}
// Crossed straps, shared by chest and spine.
D straps(v3 p, const Mats& m, float y0, float y1) {
    float t = trunk(p);
    D r = NONE;
    if (t > 0.08f) return {t - 0.05f, m.strap};
    for (int s = -1; s <= 1; s += 2) {
        float f = 0.8f * p.x * s - 0.6f * (p.y - 1.27f);
        float h = s > 0 ? 0.03f : 0.036f;
        D b{smax(std::max(t - h, -0.02f - t), std::fabs(f) - 0.03f, 0.005f), std::fabs(f) > 0.0205f ? m.strapDark : m.strap};
        r = U(r, b);
    }
    r.d = std::max(r.d, std::max(y0 - p.y, p.y - y1));
    return r;
}
D chestPart(v3 l, const Mats& m) {
    v3 p = l + CHEST;
    D r = torso(p, 1.22f, 3.f, m);
    // neck skin
    if (p.y > 1.5f && length(v2(p.x, p.z + 0.01f)) < 0.12f) r.m = m.skinLo;
    r = U(r, straps(p, m, 1.2f, 1.52f));
    // square buckle where the straps cross
    v3 c = rot(p - v3(0, 1.275f, 0.2f), {-8, 0, 0});
    float bk = std::max(box(c, {0.044f, 0.04f, 0.012f}) - 0.005f, -box(c, {0.026f, 0.022f, 0.05f}));
    r = U(r, bk, m.b.bronzeHi);
    r = U(r, box(c, {0.007f, 0.034f, 0.013f}) - 0.003f, m.b.bronzeHi);
    return r;
}
D spinePart(v3 l, const Mats& m) {
    v3 p = l + SPINE;
    return U(torso(p, 1.02f, 1.27f, m), straps(p, m, 1.06f, 1.215f));
}
D pelvisPart(v3 l, const Mats& m) {
    v3 p = l + PELVIS;
    return torso(p, 0.f, 1.06f, m);
}
// Fur collar and the two suns that pin the cloak.
D collar(v3 l, const Mats& m) {
    v3 p = l + CHEST, q = mirrorX(p);
    static const L ls[] = {
        {{0.0f, 1.6f, -0.13f}, {0.0f, 1.6f, -0.2f}, {0.0f, 1.465f, -0.245f}, 0.046f, {0, 1, -1}},
        {{0.055f, 1.6f, -0.125f}, {0.075f, 1.605f, -0.19f}, {0.085f, 1.5f, -0.235f}, 0.046f, {0.3f, 1, -1}},
        {{0.095f, 1.6f, -0.09f}, {0.145f, 1.6f, -0.14f}, {0.165f, 1.475f, -0.19f}, 0.046f, {0.6f, 1, -0.7f}},
        {{0.12f, 1.595f, -0.05f}, {0.19f, 1.6f, -0.085f}, {0.24f, 1.51f, -0.115f}, 0.045f, {0.5f, 1, -0.3f}},
        {{0.13f, 1.59f, -0.01f}, {0.2f, 1.59f, -0.02f}, {0.262f, 1.495f, -0.03f}, 0.045f, {0.5f, 1, 0}},
        {{0.13f, 1.58f, 0.03f}, {0.195f, 1.58f, 0.055f}, {0.245f, 1.49f, 0.07f}, 0.044f, {0.5f, 1, 0.2f}},
        {{0.115f, 1.565f, 0.065f}, {0.165f, 1.55f, 0.12f}, {0.2f, 1.44f, 0.15f}, 0.044f, {0.6f, 0.5f, 1}},
        {{0.085f, 1.54f, 0.095f}, {0.115f, 1.51f, 0.16f}, {0.135f, 1.39f, 0.19f}, 0.042f, {0.3f, 0.4f, 1}},
    };
    // the roll the locks grow from
    v3 c = rot(p - v3(0, 1.575f, -0.02f), {16, 0, 0});
    float an = std::atan2(c.x, c.z);
    float ring = length(v2(length(v2(c.x, c.z * 0.98f)) - 0.125f, c.y)) - 0.048f;
    ring = std::max(ring, 0.35f - std::fabs(an));
    D r{ring, m.fur.at(0.45f + 0.35f * std::sin(an * 31.f))};
    r = locks(r, q, ls, 8, m.fur, 301u, 0.026f, -0.08f);
    r = U(r, medalD(q, {0.152f, 1.465f, 0.188f}, {-12, 26, 0}, 0.78f, m.b));
    return r;
}
D mantle(v3 l, const Mats& m) {
    v3 p = l + CHEST;
    float t = smin(trunk(p), ellipsoid(mirrorX(p) - v3(0.28f, 1.48f, -0.02f), {0.13f, 0.12f, 0.14f}), 0.05f);
    Tiers T;
    T.n = 4, T.cols = 15, T.y0 = 1.2f, T.step = 0.095f, T.leaf = 0.085f, T.rise = 0.12f, T.lift = 0.036f, T.base = 0.02f, T.wrapTo = 1.72f, T.seed = 3;
    D r = leafTiers(p, t, std::atan2(p.x, -(p.z - 0.02f)), T, m.team);
    r.d = std::max(r.d, p.y - 1.62f);
    return r;
}
// Leaves and autumn strays caught on the mantle (not tinted).
D strays(v3 l, const Mats& m) {
    v3 p = l + CHEST;
    D r = NONE;
    static const v3 at[] = {{0.15f, 1.46f, -0.2f}, {-0.1f, 1.38f, -0.235f}, {0.06f, 1.28f, -0.235f}, {-0.23f, 1.45f, -0.16f}};
    for (int i = 0; i < 4; i++) {
        v3 n = normalize(v3(at[i].x, 0.25f, at[i].z));
        Leaf k{at[i] + n * 0.02f, {0.7f * std::sin(i * 2.1f + 0.4f), -1, 0}, n, 0.115f, 0.04f, m.leaf.autumn[i & 1], m.leaf.autumn[1 - (i & 1)], true, 0.0075f, 0.12f};
        r = U(r, leafD(p, k));
    }
    return r;
}

// ------------------------------------------------------------------ belt, kilt, panels
D belt(v3 l, const Mats& m) {
    v3 p = l + PELVIS, q = mirrorX(p);
    float t = trunk(p), ang = std::atan2(p.x, p.z);
    float y = p.y - 1.065f + 0.012f * std::cos(ang);
    D r{smax(std::max(t - 0.034f, -0.03f - t), std::fabs(y) - 0.052f, 0.006f), std::fabs(y) > 0.038f ? m.strapDark : m.strap};
    if (std::fabs(std::fabs(std::fmod(ang + 6.4f, 0.4f) - 0.2f) - 0.1f - y * 1.2f) < 0.02f && std::fabs(y) < 0.026f) r.m = m.strapDark;
    // fur along the top edge, falling over it
    for (int i = 0; i < 6; i++) {
        float a = 0.28f + i * 0.52f;
        v3 n{std::sin(a), 0, std::cos(a)};
        v3 o = n * v3(0.195f, 0, 0.165f);
        r = SU(r, lockD(q, o + v3(0, 1.145f, 0), o * 1.22f + v3(0, 1.13f, 0), o * 1.24f + v3(0, 1.045f, 0), 0.052f, n, m.fur, 1.8f, 331u + i, -0.14f), 0.026f);
    }
    r = U(r, medalD(p, {0, 1.06f, 0.2f}, {0, 0, 0}, 0.92f, m.b));
    // hip pouch on the left, with a flap and a bronze toggle
    v3 c = rot(p - v3(-0.205f, 0.965f, 0.085f), {4, -58, 4});
    float bag = rbox(c, {0.062f, 0.07f, 0.04f}, 0.024f);
    r = U(r, bag, m.vest);
    float flap = smax(rbox(c - v3(0, 0.012f, 0.004f), {0.068f, 0.068f, 0.046f}, 0.024f), -(c.y + 0.012f + 0.03f * std::cos(c.x * 24.f)), 0.006f);
    r = U(r, flap, c.y < 0.006f - 0.03f * std::cos(c.x * 24.f) ? m.strapDark : m.strap);
    r = U(r, sphere(c - v3(0, -0.026f, 0.05f), 0.0135f), m.b.bronzeHi);
    // three claws strung on the right
    for (int i = 0; i < 3; i++) {
        v3 a = v3(0.15f + 0.03f * i, 1.01f - 0.006f * i, 0.17f - 0.032f * i);
        r = U(r, claw(p, a, a + v3(0.008f, -0.045f, 0.012f), a + v3(-0.006f, -0.095f, 0.0f), 0.0155f), m.b.tooth);
    }
    return r;
}
D kilt(v3 l, const Mats& m) {
    v3 p = l + PELVIS;
    v3 q{p.x, p.y, p.z / 0.88f};
    float t = rcone(q, {0, 1.06f, 0}, {0, 0.62f, 0}, 0.185f, 0.262f) * 0.88f;
    Tiers T;
    T.n = 3, T.cols = 11, T.y0 = 0.82f, T.step = 0.09f, T.leaf = 0.12f, T.rise = 0, T.lift = 0.032f, T.base = 0.002f, T.wrapTo = 9.f, T.seed = 8, T.depth = 1.f;
    return leafTiers(p, t, std::atan2(p.x, p.z), T, m.leaf);
}

// ------------------------------------------------------------------ head
float faceShape(v3 p) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, 0.118f, 0.0f), {0.078f, 0.1f, 0.098f});
    d = smin(d, ellipsoid(p - v3(0, 0.036f, 0.042f), {0.06f, 0.056f, 0.06f}), 0.03f);               // jaw
    d = smin(d, ellipsoid(q - v3(0.046f, 0.073f, 0.066f), {0.025f, 0.019f, 0.026f}), 0.016f);       // cheekbones
    d = smin(d, rcone(q, {0.012f, 0.121f, 0.094f}, {0.056f, 0.126f, 0.074f}, 0.0135f, 0.012f), 0.012f);  // brow
    d = smax(d, -ellipsoid(q - v3(0.034f, 0.099f, 0.106f), {0.021f, 0.0125f, 0.018f}), 0.01f);       // sockets
    d = smin(d, rcone3(p, {0, 0.113f, 0.095f}, {0, 0.088f, 0.113f}, {0, 0.066f, 0.129f}, 0.0115f, 0.0125f, 0.0165f), 0.009f);
    d = smin(d, ellipsoid(q - v3(0.0145f, 0.061f, 0.113f), {0.0125f, 0.0105f, 0.0135f}), 0.006f);
    return d;
}
D headPart(v3 p0, const Mats& m) {
    v3 p = p0 / HS, q = mirrorX(p);
    D r{faceShape(p), m.skin};
    // painted planes: lit brow, nose and cheeks; dark sockets and temples
    if (q.z > 0.02f) {
        if (length(v2((q.x - 0.034f) / 0.027f, (q.y - 0.1f) / 0.0165f)) < 1.f) r.m = m.skinLo;
        else if (q.y > 0.078f && q.y < 0.092f && q.x < 0.06f && q.x > 0.016f) r.m = m.skinLo;
        else if (length(v2((q.x - 0.047f) / 0.018f, (q.y - 0.07f) / 0.011f)) < 1.f || (q.x < 0.0065f && q.y < 0.112f && q.y > 0.064f)) r.m = m.skinHi;
        else if (std::fabs(q.y - 0.142f - 0.006f * std::cos(q.x * 60.f)) < 0.0035f && q.x < 0.04f) r.m = m.skinLo;
    }
    float eye = ellipsoid(q - v3(0.033f, 0.0995f, 0.0865f), {0.0125f, 0.0062f, 0.0105f});
    r = U(r, eye, m.eye);
    // ears
    v3 e = rot(q - v3(0.078f, 0.092f, -0.004f), {-8, 24, -6});
    D er{ellipsoid(e, {0.0105f, 0.032f, 0.021f}), m.skin};
    if (length(v2(e.y / 0.02f, (e.z - 0.003f) / 0.011f)) < 1.f) er.m = m.skinLo;
    r = SU(r, er, 0.006f);
    const Tones& h = m.hair;
    // brows: heavy and bristling
    r = SU(r, lockD(q, {0.008f, 0.119f, 0.106f}, {0.034f, 0.132f, 0.102f}, {0.07f, 0.139f, 0.07f}, 0.0105f, {0, 0.3f, 1}, h, 1.1f, 401u, 0.1f), 0.003f);
    // the hair's mass, swept off the forehead
    float cap = ellipsoid(p - v3(0, 0.122f, -0.022f), {0.09f, 0.105f, 0.102f});
    float line = p.z - 0.036f + 0.9f * std::max(0.f, 0.19f - p.y) - 0.25f * std::max(0.f, q.x - 0.03f);
    cap = smax(cap, line, 0.008f);
    cap = smax(cap, 0.015f - p.y, 0.01f);
    float st = hashf(hash32((uint32_t)(int)std::floor(std::atan2(p.x, p.y - 0.06f) * 12.f + 50.f) * 0x9e37u));
    r = SU(r, D{cap, h.at(0.1f + 0.4f * st)}, 0.004f);
    // separate locks combed back, their ends flicking free behind the head
    static const L hair[] = {
        {{0.0f, 0.215f, -0.045f}, {0.0f, 0.17f, -0.135f}, {0.0f, 0.02f, -0.165f}, 0.034f, {0, 0.3f, -1}},
        {{0.04f, 0.21f, -0.045f}, {0.052f, 0.155f, -0.125f}, {0.048f, 0.0f, -0.155f}, 0.032f, {0.3f, 0.3f, -1}},
        {{0.07f, 0.17f, -0.05f}, {0.09f, 0.11f, -0.105f}, {0.086f, -0.02f, -0.13f}, 0.03f, {0.8f, 0.2f, -1}},
        {{0.0f, 0.2f, 0.052f}, {0.004f, 0.243f, -0.02f}, {0.0f, 0.222f, -0.15f}, 0.023f, {0, 1, 0.2f}},
        {{0.032f, 0.197f, 0.05f}, {0.04f, 0.236f, -0.02f}, {0.045f, 0.2f, -0.165f}, 0.023f, {0.3f, 1, 0}},
        {{0.057f, 0.18f, 0.04f}, {0.074f, 0.212f, -0.03f}, {0.083f, 0.17f, -0.155f}, 0.024f, {0.7f, 1, 0}},
        {{0.073f, 0.157f, 0.026f}, {0.097f, 0.17f, -0.04f}, {0.112f, 0.115f, -0.15f}, 0.024f, {1, 0.6f, 0}},
        {{0.08f, 0.13f, 0.012f}, {0.107f, 0.122f, -0.045f}, {0.126f, 0.045f, -0.13f}, 0.023f, {1, 0.1f, 0}},
        {{0.082f, 0.1f, -0.02f}, {0.106f, 0.07f, -0.06f}, {0.118f, -0.035f, -0.1f}, 0.022f, {1, 0, 0}},
    };
    r = locks(r, q, hair, 9, h, 411u, 0.004f, 0.05f, 1.15f);
    // beard: sideburns, the jaw mass, then long locks; a drooping moustache over it
    float bd = ellipsoid(p - v3(0, -0.012f, 0.06f), {0.056f, 0.066f, 0.05f});
    bd = smin(bd, rcone(q, {0.073f, 0.085f, 0.016f}, {0.052f, 0.01f, 0.05f}, 0.0125f, 0.026f), 0.014f);
    bd = smax(bd, p.y - 0.05f - 1.1f * std::max(0.f, q.x - 0.043f), 0.006f);
    float bs = hashf(hash32((uint32_t)(int)std::floor(std::atan2(p.x, p.z) * 11.f + 50.f) * 0x6b43u));
    r = SU(r, D{bd, h.at(0.1f + 0.45f * bs)}, 0.003f);
    if (length(v2(p.x / 0.02f, (p.y - 0.031f) / 0.0055f)) < 1.f && p.z > 0.09f) r.m = m.lip;
    static const L beard[] = {
        {{0.0f, 0.012f, 0.112f}, {0.0f, -0.06f, 0.125f}, {0.0f, -0.16f, 0.1f}, 0.02f, {0, 0, 1}},
        {{0.026f, 0.012f, 0.106f}, {0.033f, -0.055f, 0.117f}, {0.03f, -0.175f, 0.098f}, 0.021f, {0.2f, 0, 1}},
        {{0.047f, 0.018f, 0.086f}, {0.06f, -0.045f, 0.094f}, {0.064f, -0.145f, 0.082f}, 0.021f, {0.6f, 0, 1}},
        {{0.063f, 0.034f, 0.058f}, {0.081f, -0.02f, 0.064f}, {0.092f, -0.105f, 0.054f}, 0.02f, {1, 0, 0.6f}},
        {{0.073f, 0.06f, 0.03f}, {0.091f, 0.015f, 0.03f}, {0.104f, -0.06f, 0.016f}, 0.018f, {1, 0, 0.2f}},
        {{0.003f, 0.05f, 0.1215f}, {0.034f, 0.043f, 0.121f}, {0.066f, -0.014f, 0.099f}, 0.0135f, {0.2f, 0.2f, 1}},   // moustache
    };
    r = locks(r, q, beard, 6, h, 431u, 0.003f, 0.08f, 1.15f);
    r.d *= HS;
    return r;
}
// A plait hanging along -Y, with a bronze ring and a tuft.
D braid(v3 p, float len, float r, const Mats& m, uint32_t seed) {
    float u = sat(-p.y / len), pitch = r * 1.75f;
    float body = 1e9f;
    int n = (int)(len / pitch);
    float k = 0;
    for (int i = 0; i <= n; i++) {
        float s = (i & 1) ? 1.f : -1.f, rr = r * (1.f - 0.28f * i / n);
        v3 q = rot(p - v3(s * rr * 0.42f, -pitch * i, 0), {0, 0, s * 32.f});
        float d = ellipsoid(q, {rr * 0.78f, rr * 1.25f, rr * 0.8f});
        if (d < body) body = d, k = 0.5f + 0.4f * q.y / rr + 0.2f * std::sin(q.x / rr * 8.f);
    }
    D o{body, m.hair.at(k)};
    v3 e = p + v3(0, len, 0);
    o = U(o, smax(length(v2(e.x, e.z)) - r * 0.92f, std::fabs(e.y) - r * 0.5f, 0.004f), m.b.bronzeHi);
    o = U(o, lockD(e, {0, -r * 0.3f, 0}, {0, -r * 1.8f, 0.004f}, {0, -r * 4.2f, -0.004f}, r * 0.95f, {0, 0, 1}, m.hair, 1.2f, seed, 0.1f));
    (void)u;
    return o;
}
// The long hair down the back, over the mantle.
D mane(v3 p, const Mats& m) {
    D r = NONE;
    static const L ls[] = {
        {{0.0f, 0.1f, 0.02f}, {0.005f, -0.12f, -0.045f}, {0.0f, -0.39f, -0.02f}, 0.038f, {0, 0, -1}},
        {{0.045f, 0.1f, 0.02f}, {0.06f, -0.1f, -0.035f}, {0.065f, -0.33f, -0.01f}, 0.037f, {0.2f, 0, -1}},
        {{-0.045f, 0.1f, 0.02f}, {-0.06f, -0.1f, -0.035f}, {-0.055f, -0.36f, -0.01f}, 0.037f, {-0.2f, 0, -1}},
        {{0.085f, 0.1f, 0.03f}, {0.115f, -0.08f, -0.005f}, {0.14f, -0.28f, -0.005f}, 0.036f, {0.5f, 0, -1}},
        {{-0.085f, 0.1f, 0.03f}, {-0.115f, -0.08f, -0.005f}, {-0.135f, -0.3f, -0.005f}, 0.036f, {-0.5f, 0, -1}},
        {{0.11f, 0.06f, 0.07f}, {0.15f, -0.06f, 0.05f}, {0.185f, -0.2f, 0.04f}, 0.031f, {1, 0, -0.4f}},
        {{-0.11f, 0.06f, 0.07f}, {-0.15f, -0.06f, 0.05f}, {-0.18f, -0.21f, 0.04f}, 0.031f, {-1, 0, -0.4f}},
    };
    return locks(r, p, ls, 7, m.hair, 451u, 0.004f, 0.04f, 1.2f);
}
D neckPart(v3 p, const Mats& m) {
    float d = rcone(p, {0, -0.1f, -0.02f}, {0, 0.12f, 0.015f}, 0.082f, 0.07f);
    return {d, m.skinLo};
}

// ------------------------------------------------------------------ shoulders, arms
// Pad space, right side. `big` = the antler side.
D pauldron(v3 p, const Mats& m, bool big) {
    const BearMats& b = m.b;
    D r = NONE;
    v3 c{-0.03f, -0.055f, 0.f};
    // fur spilling out below the plates
    static const L fur[] = {
        {{0.11f, 0.0f, 0.0f}, {0.155f, -0.07f, 0.0f}, {0.15f, -0.18f, 0.0f}, 0.06f, {1, 0, 0}},
        {{0.09f, 0.0f, 0.07f}, {0.125f, -0.07f, 0.09f}, {0.115f, -0.17f, 0.095f}, 0.055f, {1, 0, 0.8f}},
        {{0.09f, 0.0f, -0.07f}, {0.125f, -0.07f, -0.09f}, {0.115f, -0.17f, -0.095f}, 0.055f, {1, 0, -0.8f}},
        {{0.03f, 0.0f, 0.11f}, {0.045f, -0.06f, 0.14f}, {0.035f, -0.15f, 0.14f}, 0.05f, {0.2f, 0, 1}},
        {{0.03f, 0.0f, -0.11f}, {0.045f, -0.06f, -0.14f}, {0.035f, -0.15f, -0.14f}, 0.05f, {0.2f, 0, -1}},
    };
    r = locks(D{ellipsoid(p - c, {0.15f, 0.12f, 0.15f}), m.fur.t[1]}, p, fur, 5, m.fur, 501u, 0.026f, -0.12f);
    r.d = std::max(r.d, c.x - 0.03f - p.x);
    for (int i = 2; i >= 0; i--) {
        v3 q = rot(p - c, {0, 0, 10});
        float sh = ellipsoid(q, v3(0.2f, 0.187f, 0.212f) + v3(0.015f * (2 - i)));
        float arc = std::atan2(q.x, q.y) * 0.2f;
        static const v2 top[] = {{-0.125f, -0.04f}, {-0.15f, 0.045f}, {-0.115f, 0.1f}, {-0.05f, 0.1f}, {0, 0.155f},
                                 {0.05f, 0.1f},     {0.115f, 0.1f},   {0.15f, 0.045f}, {0.125f, -0.04f}};
        static const v2 low[] = {{-0.14f, 0.f}, {-0.155f, 0.062f}, {-0.06f, 0.078f}, {0, 0.118f}, {0.06f, 0.078f}, {0.155f, 0.062f}, {0.14f, 0.f}};
        float z = q.z / (1.f - 0.05f * i);
        float d2 = i == 0 ? poly2(v2(z, arc), top, 9) : poly2(v2(z, arc - 0.03f - 0.072f * i), low, 7);
        float gr = strand(v3(z, arc, 0), v3(0, 1, 0), 60.f, 7u + i);
        D pl = plateD(sh, d2, 0.012f, 0.013f, gr > 0.2f ? m.woodHi : (gr < -0.25f ? m.woodLo : m.wood), b.bronzeHi, 0.03f);
        if (i == 0) {
            v3 k{z, arc - 0.05f, sh - 0.012f};
            if (spiral2(v2(k.x, k.y), 0.017f, 0.036f, 1.1f) < 0.0034f && pl.m != b.bronzeHi) pl.m = b.bronzeHi;
        }
        r = U(r, pl);
    }
    // leaves growing over the top
    static const struct {
        v3 at, dir;
        int kind;
    } lf[] = {{{-0.05f, 0.13f, -0.13f}, {0.45f, 0.5f, -0.8f}, 0}, {{-0.05f, 0.15f, -0.06f}, {0.4f, 0.9f, -0.35f}, 1}, {{-0.05f, 0.15f, 0.04f}, {0.35f, 0.9f, 0.2f}, 0},
              {{-0.05f, 0.13f, 0.12f}, {0.4f, 0.5f, 0.8f}, 1},    {{0.1f, 0.06f, -0.14f}, {0.9f, 0.1f, -0.8f}, 2},    {{0.1f, 0.06f, 0.14f}, {0.9f, 0.0f, 0.7f}, 2}};
    for (int i = 0; i < 6; i++) {
        bool ml = lf[i].kind == 1;
        Leaf k{lf[i].at, lf[i].dir, {-0.5f, 1, 0}, ml ? 0.125f : 0.14f, 0.042f, ml ? m.leaf.autumn[1] : m.leaf.c.t[lf[i].kind == 2 ? 2 : 4], ml ? m.leaf.autumn[0] : m.leaf.c.t[1], ml, 0.0078f, 0.2f};
        r = U(r, leafD(p, k));
    }
    // antler tines
    v3 q = rot(p - v3(0.07f, 0.1f, -0.03f), {-6, 10, -16});
    r = U(r, antlerD(q, big ? 0.36f : 0.25f, big ? 0.027f : 0.022f, m.bone, m.boneTip));
    return r;
}
D upperArm(v3 p, const Mats& m) {
    float d = armUpper(p, 0.31f, 0.098f, 1.05f);
    D r{d, m.skin};
    if (p.z > 0.045f && p.y < -0.1f && p.y > -0.24f && std::fabs(p.x) < 0.03f) r.m = m.skinHi;
    // a leather arm ring with a knot pattern
    float y = p.y + 0.215f;
    float band = smax(d - 0.011f, std::fabs(y) - 0.02f, 0.004f);
    r = U(r, band, std::fabs(y) > 0.012f ? m.strapDark : m.b.bronzeHi);
    return r;
}
D foreArm(v3 p, const Mats& m) {
    float d = armFore(p, 0.29f, 0.088f, 0.8f);
    D r{d, m.skinLo};
    // leather wound round and round, edges lit
    float w = rcone(p, {0, -0.045f, 0.004f}, {0, -0.28f, 0.0f}, 0.08f, 0.056f);
    float ang = std::atan2(p.z, p.x);
    float ph = (p.y + ang / (2 * PI) * 0.048f) / 0.048f;
    float f = ph - std::floor(ph);
    D wr{smax(std::min(w, d) - 0.008f - 0.007f * f, std::max(p.y + 0.04f, -0.285f - p.y), 0.006f), f > 0.78f ? m.wrap : (f < 0.16f ? m.strapDark : m.wrapDark)};
    r = U(r, wr);
    // fur cuff at the elbow
    for (int i = 0; i < 6; i++) {
        float a = i * PI / 3 + 0.3f;
        v3 n{std::sin(a), 0, std::cos(a)};
        r = SU(r, lockD(p, n * 0.05f + v3(0, -0.01f, 0), n * 0.118f + v3(0, -0.035f, 0), n * 0.112f + v3(0, -0.125f, 0), 0.048f, n, m.fur, 1.6f, 521u + i, -0.14f), 0.024f);
    }
    return r;
}
D handR(v3 p, const Mats& m) {
    D r{fist(p, FIST), m.skin};
    if (p.x > 0.02f && p.y < -0.06f) r.m = m.skinHi;
    float w = smax(length(v2(p.x, p.z)) - 0.056f, std::fabs(p.y + 0.004f) - 0.026f, 0.006f);
    return U(r, w, m.strap);
}
D handL(v3 p, const Mats& m) {
    D r{handOpen(p, FIST), m.skin};
    float w = smax(length(v2(p.x, p.z)) - 0.056f, std::fabs(p.y + 0.004f) - 0.026f, 0.006f);
    return U(r, w, m.strap);
}
// Wild energy cupped in the left palm: a seed of light with two leaf-shaped tongues curling round it.
D wisp(v3 p, const Mats& m) {
    v3 c = p - v3(-0.085f, -0.115f, 0.01f);
    c = {c.y, -c.x, c.z};
    D r{rcone3(c, {0, -0.02f, 0}, {0.012f, 0.03f, 0.004f}, {-0.012f, 0.1f, 0}, 0.034f, 0.026f, 0.004f, 0.01f), m.b.glow};
    for (int i = 0; i < 3; i++) {
        v3 q = rotY(i * 120.f + 20.f) * c;
        r = U(r, rcone3(q, {0.03f, -0.035f, 0.02f}, {0.068f, 0.005f, 0}, {0.052f, 0.06f, -0.03f}, 0.012f, 0.0125f, 0.003f, 0.01f), m.b.glowDeep);
    }
    return r;
}

// ------------------------------------------------------------------ legs
D thigh(v3 p, const Mats& m) {
    D r{legThigh(p, 0.43f, 0.135f, 0.5f), m.pants};
    float f = strand(p, v3(0.15f, 1, 0), 34.f, 3);
    if (f > 0.35f) r.m = m.pantsDark;
    // a wound thigh strap
    float y = p.y + 0.24f + 0.22f * p.x;
    r = U(r, smax(r.d - 0.011f, std::fabs(y) - 0.02f, 0.004f), std::fabs(y) > 0.0125f ? m.strapDark : m.strap);
    r = U(r, smax(r.d - 0.009f, std::fabs(y + 0.052f) - 0.014f, 0.004f), m.wrapDark);
    return r;
}
D shin(v3 p, const Mats& m) {
    float leg = legShin(p, 0.42f, 0.106f, 0.6f);
    D r{leg, m.pantsDark};
    float bt = rcone3(p, {0, -0.1f, -0.004f}, {0, -0.2f, -0.016f}, {0, -0.42f, 0}, 0.1f, 0.098f, 0.074f, 0.02f);
    D b{smax(std::min(bt, leg) - 0.012f, p.y + 0.11f, 0.008f), m.boot};
    // cross-lacing in front, a wound strap
    float ang = std::atan2(p.x, p.z);
    float z1 = std::fabs(std::fmod(p.y + 2.f + ang * 0.055f, 0.1f) - 0.05f), z2 = std::fabs(std::fmod(p.y + 2.f - ang * 0.055f, 0.1f) - 0.05f);
    if (std::min(z1, z2) < 0.0095f) b.m = m.strapDark, b.d -= 0.004f;
    r = U(r, b);
    for (int i = 0; i < 10; i++) {
        float a = i * PI / 5 + 0.2f;
        v3 n{std::sin(a), 0, std::cos(a)};
        r = SU(r, lockD(p, n * 0.062f + v3(0, -0.07f, 0), n * 0.126f + v3(0, -0.105f, 0), n * 0.118f + v3(0, -0.18f - 0.045f * (i & 1), 0), 0.046f, n, m.fur, 1.5f, 561u + i, -0.2f), 0.04f);
    }
    return r;
}
D footPart(v3 p0, const Mats& m) {
    v3 p = v3(p0.x / 1.16f, p0.y, p0.z / 1.1f);
    float d = rcone(p, {0, -0.012f, 0.0f}, {0, -0.04f, 0.075f}, 0.07f, 0.062f);
    d = smin(d, ellipsoid(p - v3(0, -0.045f, 0.145f), {0.066f, 0.047f, 0.085f}), 0.03f);
    d = smin(d, ellipsoid(p - v3(0, -0.045f, -0.035f), {0.056f, 0.05f, 0.055f}), 0.02f);
    D r{d, m.boot};
    if (std::fabs(p.z - 0.085f - 0.3f * (p.y + 0.04f)) < 0.011f) r.m = m.strapDark;
    float sole = smax(d - 0.011f, p.y + GY - 0.026f, 0.005f);
    r = U(r, sole, m.strapDark);
    r.d = std::max(r.d, -(p.y + GY));
    return r;
}

// ------------------------------------------------------------------ the staff (grip at the origin, +Y up)
struct Node {
    v3 p;
    float r;
};
const Node STAFF[] = {{{0.0f, -BUTT, 0.f}, 0.024f},      {{0.018f, -0.72f, 0.008f}, 0.031f}, {{-0.012f, -0.4f, -0.006f}, 0.033f}, {{0.0f, -0.14f, 0.f}, 0.031f},
                      {{0.0f, 0.14f, 0.f}, 0.033f},      {{-0.014f, 0.36f, 0.004f}, 0.041f}, {{0.02f, 0.56f, 0.f}, 0.047f},       {{0.085f, 0.74f, 0.f}, 0.055f},
                      {{0.125f, 0.92f, 0.f}, 0.057f},    {{0.09f, 1.08f, 0.f}, 0.054f},     {{-0.02f, 1.17f, 0.f}, 0.049f},      {{-0.145f, 1.15f, 0.f}, 0.044f},
                      {{-0.225f, 1.04f, 0.f}, 0.038f},   {{-0.21f, 0.91f, 0.f}, 0.032f},     {{-0.11f, 0.85f, 0.f}, 0.026f},      {{-0.03f, 0.905f, 0.f}, 0.019f},
                      {{-0.035f, 0.975f, 0.f}, 0.012f}};
constexpr int SN = sizeof(STAFF) / sizeof(STAFF[0]);
const v3 SEED{-0.105f, 1.005f, 0.f};
// The nodes run through a spline so the hook curls without corners.
const std::vector<Node>& staffPath() {
    static const std::vector<Node> path = [] {
        std::vector<Node> o;
        for (int i = 0; i + 1 < SN; i++)
            for (int j = 0; j < (i < 5 ? 1 : 3); j++) {
                float t = j / (i < 5 ? 1.f : 3.f);
                v3 a = STAFF[std::max(0, i - 1)].p, b = STAFF[i].p, c = STAFF[i + 1].p, d = STAFF[std::min(SN - 1, i + 2)].p;
                v3 q = (b * 2.f + (c - a) * t + (a * 2.f - b * 5.f + c * 4.f - d) * (t * t) + (b * 3.f - a - c * 3.f + d) * (t * t * t)) * 0.5f;
                o.push_back({q, mixf(STAFF[i].r, STAFF[i + 1].r, t)});
            }
        o.push_back(STAFF[SN - 1]);
        return o;
    }();
    return path;
}
D staff(v3 p, const Mats& m, bool top) {
    const std::vector<Node>& path = staffPath();
    float d = 1e9f, at = 0;
    v3 best{0, 0, 0};
    int lo = top ? 4 : 0, hi = top ? (int)path.size() - 1 : 5;
    for (int i = lo; i < hi; i++) {
        const Node &a = path[i], &b = path[i + 1];
        float di = rcone(p, a.p, b.p, a.r, b.r);
        if (di < d) {
            v3 ab = b.p - a.p;
            float t = sat(dot(p - a.p, ab) / length2(ab));
            at = i < 5 ? i + t : 5 + (i - 5 + t) / 3.f, best = mix(a.p, b.p, t);
        }
        d = smin(d, di, 0.014f);
    }
    if (d > 0.1f) return {d * 0.9f, m.wood};
    // twisted grain: two ridges winding up the wood, knots
    v3 o = p - best;
    float tw = std::atan2(o.z, o.x * (at > 9.5f ? -1.f : 1.f));
    float ridge = std::sin(tw * 2.f + at * 4.2f);
    d -= 0.0065f * ridge;
    for (v3 k : {v3(0.05f, 0.5f, 0.03f), v3(0.15f, 0.83f, 0.035f), v3(-0.07f, 1.19f, 0.03f), v3(0.03f, -0.6f, 0.02f), v3(-0.03f, -0.33f, 0.015f)}) d = smin(d, sphere(p - k, 0.024f), 0.025f);
    float g = strand(v3(tw * 0.05f, at * 0.16f, 0), v3(0, 1, 0), 90.f, 5);
    D r{d * 0.9f, ridge > 0.55f ? m.woodHi : (ridge < -0.6f || g < -0.35f ? m.woodLo : m.wood)};
    // runes, front and back: amber diamonds climbing the neck, green ones on the shaft
    auto rune = [&](v3 c, float tilt, float s, int mat) {
        v2 u{p.x - c.x, p.y - c.y};
        float cs = std::cos(tilt), sn = std::sin(tilt);
        u = {u.x * cs - u.y * sn, u.x * sn + u.y * cs};
        float dm = std::fabs(u.x) * 1.5f + std::fabs(u.y);
        if ((dm < 0.04f * s && dm > 0.02f * s) || dm < 0.008f * s) r.m = mat;
    };
    if (std::fabs(o.z) > 0.012f) {
        if (top) {
            rune({-0.008f, 0.34f, 0}, 0, 1.15f, m.b.glow);
            rune({0.025f, 0.57f, 0}, 0.3f, 1.2f, m.amber);
            rune({0.083f, 0.73f, 0}, 0.3f, 1.3f, m.amber);
            rune({0.123f, 0.9f, 0}, 0.05f, 1.3f, m.amber);
            rune({0.083f, 1.075f, 0}, -0.6f, 1.2f, m.amber);
            rune({-0.04f, 1.165f, 0}, -1.5f, 1.1f, m.b.glow);
            rune({-0.19f, 1.09f, 0}, -2.4f, 1.0f, m.b.glow);
        } else {
            rune({-0.003f, -0.3f, 0}, 0, 1.0f, m.b.glow);
            rune({0.0f, -0.5f, 0}, 0, 1.0f, m.b.glow);
        }
    }
    if (!top) {
        // leather grip, wound, with two cords hanging off its lower end
        float f = (p.y + std::atan2(p.z, p.x) / (2 * PI) * 0.036f) / 0.036f;
        f -= std::floor(f);
        D w{smax(length(v2(p.x, p.z)) - 0.0405f - 0.005f * f, std::fabs(p.y) - 0.15f, 0.006f), f > 0.75f ? m.wrap : (f < 0.2f ? m.strapDark : m.wrapDark)};
        r = U(r, w);
        r = U(r, rcone3(p, {0.035f, -0.14f, 0.01f}, {0.066f, -0.2f, 0.02f}, {0.06f, -0.34f, 0.015f}, 0.011f, 0.01f, 0.0065f), m.wrap);
        r = U(r, rcone3(p, {-0.02f, -0.14f, 0.03f}, {-0.035f, -0.2f, 0.06f}, {-0.03f, -0.29f, 0.055f}, 0.011f, 0.01f, 0.0065f), m.wrapDark);
        return r;
    }
    // bronze collar where the head begins
    float cy = p.y - 0.175f;
    r = U(r, smax(length(v2(p.x + 0.002f, p.z)) - 0.049f, std::fabs(cy) - 0.018f, 0.005f), m.b.bronzeHi);
    // young leaves
    static const struct {
        v3 at, dir;
        float L;
    } lf[] = {{{0.16f, 0.86f, 0.f}, {1, 0.5f, 0.25f}, 0.15f},    {{0.165f, 0.95f, 0.f}, {1, 0.15f, -0.3f}, 0.13f}, {{0.1f, 1.12f, 0.01f}, {0.8f, 0.9f, 0.2f}, 0.15f},
              {{0.05f, 1.17f, 0.f}, {0.25f, 1, -0.3f}, 0.13f},   {{-0.17f, 1.18f, 0.f}, {-0.6f, 0.9f, 0.2f}, 0.14f}, {{-0.25f, 1.08f, 0.f}, {-1, 0.35f, -0.25f}, 0.14f},
              {{0.03f, 0.52f, 0.02f}, {0.9f, 0.45f, 0.4f}, 0.12f}, {{-0.03f, 0.43f, 0.f}, {-1, 0.5f, -0.2f}, 0.12f}, {{-0.23f, 0.95f, 0.f}, {-0.8f, -0.6f, 0.3f}, 0.12f}};
    for (int i = 0; i < 9; i++) {
        v3 up = normalize(cross(lf[i].dir, v3(0.2f, 0.3f, i & 1 ? 1.f : -1.f)));
        if (up.y < 0) up = -up;
        Leaf k{lf[i].at, lf[i].dir, up + v3(0, 0, 0.8f), lf[i].L * 1.15f, 0.045f, m.leaf.c.t[3 + (i & 1)], m.leaf.c.t[1], false, 0.0075f, 0.2f};
        r = U(r, leafD(p, k));
    }
    // the seed of light in the hook
    v3 s = p - SEED;
    r = U(r, ellipsoid(s, {0.042f, 0.052f, 0.042f}), m.b.glow);
    return r;
}

void build(Asset& a) {
    a.cell = 176;
    a.ppm = 35;
    a.anchor = {88, 135};
    a.worldHeight = 94;
    a.lineDepth = 0.07f;
    a.triBudget = 14000;
    a.texSize = 1024;
    a.meshVoxel = 0.0055f;
    a.meshErr = 0.09f;
    a.aoRadius = 0.075f;

    Mats m;
    m.fur = tones(a, {0x4e3d2a, 0x655139, 0x7c664a, 0x927a5a, 0xaa9272});
    m.b = bearMats(a, m.fur, m.fur);
    m.hair = tones(a, {0x565d63, 0x747c82, 0x939a9e, 0xa6abab, 0xbec1bf}, true);
    m.leaf.c = leafTones(a, {0x333f1d, 0x495a28, 0x617334, 0x7c8c42, 0x9aa956});
    m.leaf.autumn[0] = a.mat(leafMat(rgb(0x9c4a1c), rgb(0x6f3013), rgb(0xb8622a)));
    m.leaf.autumn[1] = a.mat(leafMat(rgb(0xcf7a2a), rgb(0xa0501c), rgb(0xe09a44)));
    m.leaf.autumnShare = 0.16f;
    m.moss = m.leaf;
    m.moss.c = leafTones(a, {0x3d4a20, 0x53642b, 0x6b7d36, 0x84964a, 0x9fae62});
    m.moss.autumnShare = 0.03f;
    m.team.c = leafTones(a, {0x6a6a6a, 0x9a9a9a, 0xbebebe, 0xdadada, 0xf0f0f0}, true);
    m.team.autumn[0] = m.team.c.t[1], m.team.autumn[1] = m.team.c.t[3];
    m.skin = a.mat(skin(rgb(0xd29a6c), rgb(0xb87c54)));
    m.skinLo = a.mat(skin(rgb(0xa0623f), rgb(0x8a5135)));
    m.skinHi = a.mat(skin(rgb(0xe8b68a), rgb(0xd49c70)));
    m.lip = a.mat(skin(rgb(0x7c4032)));
    m.eye = a.mat(glow(rgb(0x9dff62), 1.6f, 0.4f, true));
    m.vest = a.mat(leather(rgb(0x5d3c24)));
    m.vestHi = a.mat(leather(rgb(0x7f5731)));
    m.strap = a.mat(leather(rgb(0x8a5a34)));
    m.strapDark = a.mat(leather(rgb(0x4a2e1b)));
    m.wrap = a.mat(leather(rgb(0xa67c50)));
    m.wrapDark = a.mat(leather(rgb(0x74502f)));
    m.pants = a.mat(cloth(rgb(0x55553a), rgb(0x43432c)));
    m.pantsDark = a.mat(cloth(rgb(0x3e3e2a), rgb(0x313120)));
    m.boot = a.mat(leather(rgb(0x6a4327)));
    m.wood = a.mat(woodMat(rgb(0x7f5b38), rgb(0x644528)));
    m.woodHi = a.mat(woodMat(rgb(0xa67c4e), rgb(0x86623a)));
    m.woodLo = a.mat(woodMat(rgb(0x543a23), rgb(0x432d1b)));
    m.bone = a.mat(woodMat(rgb(0x9a8462), rgb(0x66523a)));
    m.boneTip = a.mat(woodMat(rgb(0xb3a07a), rgb(0x8a7855)));
    m.amber = a.mat(glow(rgb(0xffb13a), 2.1f, 0.6f, true));

    Body b;
    b.hip = PELVIS.y;
    b.spine = SPINE.y - PELVIS.y;
    b.chest = CHEST.y - SPINE.y;
    b.neck = 0.25f;
    b.head = 0.09f;
    b.clavX = 0.1f;
    b.clavY = 0.16f;
    b.shoulder = 0.185f;
    b.upper = 0.31f;
    b.fore = 0.29f;
    b.hipX = 0.125f;
    b.hipY = -0.045f;
    b.thigh = 0.43f;
    b.shin = 0.42f;
    b.armOut = 10;
    humanoid(a, b);
    a.B("neck").offset.z = 0.0f;
    a.B("head").offset.z = 0.035f;
    for (int s = -1; s <= 1; s += 2) a.bone(s > 0 ? "pad_r" : "pad_l", s > 0 ? "clav_r" : "clav_l", {s * 0.175f, 0.03f, 0});
    a.bone("staff", "hand_r", {0, -0.085f * FIST, 0}, {90, 0, 0});
    auto dyn = [&](const std::string& n, const std::string& par, v3 off, v3 rest, float len, float stiff, float maxA, float drag = 1.6f) {
        a.bone(n, par, off, rest);
        Bone& d = a.B(n);
        d.dyn = true;
        d.tip = {0, -len, 0};
        d.stiff = stiff;
        d.damp = 10;
        d.grav = 3;
        d.drag = drag;
        d.maxAngle = maxA;
    };
    dyn("cloak0", "chest", {0, -0.02f, -0.18f}, {10, 0, 0}, 0.4f, 85, 34);
    dyn("cloak1", "cloak0", {0, -0.325f, 0.004f}, {-3, 0, 0}, 0.4f, 60, 22);
    dyn("cloak2", "cloak1", {0, -0.4f, 0.004f}, {-3, 0, 0}, 0.4f, 50, 22);
    for (const char* n : {"cloak0", "cloak1", "cloak2"}) a.B(n).damp = 16;
    dyn("loin", "pelvis", {0, 0.04f, 0.185f}, {-4, 0, 0}, 0.5f, 90, 40);
    dyn("tass_r", "pelvis", {0.2f, 0.04f, 0.03f}, {0, 0, 8}, 0.4f, 110, 34);
    dyn("tass_l", "pelvis", {-0.2f, 0.04f, 0.03f}, {0, 0, -8}, 0.4f, 110, 34);
    dyn("mane", "head", {0, 0.04f, -0.15f}, {8, 0, 0}, 0.32f, 95, 30, 1.2f);
    dyn("beard", "head", {0, -0.115f, 0.135f}, {-4, 0, 0}, 0.2f, 120, 30, 0.8f);
    dyn("plait_r", "head", {0.094f, 0.055f, 0.06f}, {-4, 0, 6}, 0.3f, 100, 34, 0.8f);
    dyn("plait_l", "head", {-0.094f, 0.055f, 0.06f}, {-4, 0, -6}, 0.3f, 100, 34, 0.8f);

    const float V = 0.005f;
    auto box3 = [](v3 lo, v3 hi, v3 o) { return std::pair<v3, v3>{lo - o, hi - o}; };
    auto add = [&](const char* n, const char* bone, v3 lo, v3 hi, v3 o, ShapeFn f, int g, float vox) -> Part& {
        auto bb = box3(lo, hi, o);
        Part& P = a.part(n, bone, bb.first, bb.second, f, g);
        P.voxel = vox;
        return P;
    };
    add("hips", "pelvis", {-0.24f, 0.77f, -0.2f}, {0.24f, 1.18f, 0.22f}, PELVIS, [=](v3 p) { return pelvisPart(p, m); }, 0, V);
    add("belly", "spine", {-0.26f, 0.92f, -0.21f}, {0.26f, 1.38f, 0.24f}, SPINE, [=](v3 p) { return spinePart(p, m); }, 0, V);
    add("chest", "chest", {-0.36f, 1.11f, -0.24f}, {0.36f, 1.68f, 0.26f}, CHEST, [=](v3 p) { return chestPart(p, m); }, 0, V);
    add("collar", "chest", {-0.32f, 1.35f, -0.3f}, {0.32f, 1.68f, 0.27f}, CHEST, [=](v3 p) { return collar(p, m); }, 1, 0.0045f);
    add("mantle", "chest", {-0.5f, 1.08f, -0.34f}, {0.5f, 1.68f, 0.24f}, CHEST, [=](v3 p) { return mantle(p, m); }, 2, 0.006f).team = true;
    add("strays", "chest", {-0.36f, 1.12f, -0.36f}, {0.36f, 1.54f, -0.08f}, CHEST, [=](v3 p) { return strays(p, m); }, 3, 0.0045f);
    add("belt", "pelvis", {-0.31f, 0.86f, -0.24f}, {0.31f, 1.2f, 0.27f}, PELVIS, [=](v3 p) { return belt(p, m); }, 1, 0.0045f);
    add("kilt", "pelvis", {-0.34f, 0.64f, -0.31f}, {0.34f, 1.14f, 0.31f}, PELVIS, [=](v3 p) { return kilt(p, m); }, 2, 0.0075f);
    a.part("cloak0", "cloak0", {-0.36f, -0.5f, -0.09f}, {0.36f, 0.06f, 0.14f}, [=](v3 p) { return leafSheet(p, Sheet{0.2f, 0.29f, 0.42f, 3, 5, 0.9f, -1.f, 4u, 0.02f, 0.034f}, m.team); }, 1).team = true;
    a.part("cloak1", "cloak1", {-0.42f, -0.56f, -0.09f}, {0.42f, 0.06f, 0.16f}, [=](v3 p) { return leafSheet(p, Sheet{0.275f, 0.35f, 0.47f, 3, 6, 0.8f, -1.f, 7u, 0.0f, 0.03f}, m.leaf); }, 1).voxel = 0.0072f;
    a.part("cloak2", "cloak2", {-0.46f, -0.48f, -0.09f}, {0.46f, 0.06f, 0.18f}, [=](v3 p) { return leafSheet(p, Sheet{0.34f, 0.36f, 0.36f, 2, 6, 0.8f, -1.f, 9u, -0.05f, 0.03f, 0.02f}, m.leaf); }, 1).voxel = 0.0072f;
    a.part("loin", "loin", {-0.17f, -0.6f, -0.07f}, {0.17f, 0.05f, 0.07f}, [=](v3 p) { return leafSheet(p, Sheet{0.1f, 0.115f, 0.52f, 5, 2, 0.8f, 1.f, 3u, 0.04f}, m.leaf); }, 1).voxel = 0.0072f;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.part("tass" + x, "tass" + x, {-0.09f, -0.5f, -0.2f}, {0.09f, 0.05f, 0.2f},
               [=](v3 p) { return leafSheet(v3(-p.z * s, p.y, p.x * s), Sheet{0.12f, 0.15f, 0.42f, 4, 3, 1.1f, 1.f, s > 0 ? 6u : 10u}, m.leaf); }, 1).voxel = 0.0072f;
    }
    a.part("neck", "neck", {-0.11f, -0.2f, -0.12f}, {0.11f, 0.2f, 0.11f}, [=](v3 p) { return neckPart(p, m); });
    a.part("head", "head", v3(-0.16f, -0.18f, -0.2f) * HS, v3(0.16f, 0.27f, 0.17f) * HS, [=](v3 p) { return headPart(p, m); }, 1).voxel = 0.003f;
    a.part("mane", "mane", {-0.24f, -0.44f, -0.12f}, {0.24f, 0.17f, 0.13f}, [=](v3 p) { return mane(p, m); }, 1).voxel = 0.0045f;
    a.part("beard", "beard", {-0.05f, -0.32f, -0.05f}, {0.05f, 0.05f, 0.05f}, [=](v3 p) { return braid(p, 0.17f, 0.029f, m, 471u); }, 1).voxel = 0.004f;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.part("plait" + x, "plait" + x, {-0.045f, -0.42f, -0.045f}, {0.045f, 0.05f, 0.045f}, [=](v3 p) { return braid(v3(p.x * s, p.y, p.z), 0.28f, 0.0245f, m, 481u); }, 1).voxel = 0.004f;
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("pauldron" + x, "pad" + x, {s > 0 ? -0.16f : -0.46f, -0.24f, -0.34f}, {s > 0 ? 0.46f : 0.16f, 0.46f, 0.32f}, [=](v3 p) { return pauldron(mir(p), m, s < 0); }, 2).voxel = 0.0045f;
        a.part("upper" + x, "arm" + x, {-0.15f, -0.4f, -0.15f}, {0.17f, 0.14f, 0.15f}, [=](v3 p) { return upperArm(mir(p), m); }).voxel = V;
        a.part("fore" + x, "fore" + x, {-0.15f, -0.34f, -0.15f}, {0.15f, 0.1f, 0.15f}, [=](v3 p) { return foreArm(mir(p), m); }).voxel = 0.0045f;
        a.part("thigh" + x, "thigh" + x, {-0.16f, -0.53f, -0.16f}, {0.16f, 0.14f, 0.17f}, [=](v3 p) { return thigh(mir(p), m); }).voxel = 0.0065f;
        a.part("shin" + x, "shin" + x, {-0.16f, -0.5f, -0.16f}, {0.16f, 0.1f, 0.16f}, [=](v3 p) { return shin(mir(p), m); }).voxel = 0.0065f;
        a.part("foot" + x, "foot" + x, {-0.1f, -0.1f, -0.12f}, {0.1f, 0.09f, 0.26f}, [=](v3 p) { return footPart(mir(p), m); }, 1).voxel = 0.0065f;
    }
    a.part("hand_r", "hand_r", {-0.1f, -0.2f, -0.1f}, {0.1f, 0.06f, 0.1f}, [=](v3 p) { return handR(p, m); }).voxel = 0.004f;
    a.part("hand_l", "hand_l", {-0.1f, -0.26f, -0.1f}, {0.1f, 0.06f, 0.11f}, [=](v3 p) { return handL(v3(-p.x, p.y, p.z), m); }).voxel = 0.004f;
    a.part("wisp", "hand_l", {-0.02f, -0.24f, -0.12f}, {0.22f, 0.0f, 0.14f}, [=](v3 p) { return wisp(v3(-p.x, p.y, p.z), m); }, 1).voxel = 0.004f;
    a.part("staff", "staff", {-0.1f, -BUTT - 0.08f, -0.1f}, {0.13f, 0.45f, 0.11f}, [=](v3 p) { return staff(p, m, false); }, 1).voxel = 0.0045f;
    a.part("staff_head", "staff", {-0.44f, 0.1f, -0.16f}, {0.36f, 1.4f, 0.16f}, [=](v3 p) { return staff(p, m, true); }, 1).voxel = 0.0048f;

    // ---- rig: shoulder plates ride the arms; the cloak hangs whatever the back does; boots stay on the ground
    int ar = a.boneIndex("arm_r"), al = a.boneIndex("arm_l"), pr = a.boneIndex("pad_r"), pl = a.boneIndex("pad_l");
    int rt = a.boneIndex("root"), pe = a.boneIndex("pelvis"), sp = a.boneIndex("spine"), ch = a.boneIndex("chest"), ck = a.boneIndex("cloak0"), ne = a.boneIndex("neck"), hd = a.boneIndex("head");
    int mn = a.boneIndex("mane"), bd = a.boneIndex("beard"), qr = a.boneIndex("plait_r"), ql = a.boneIndex("plait_l");
    const Asset* A = &a;
    a.rig = [=](Pose& P) {
        for (auto [arm, pad, s] : {std::tuple<int, int, int>{ar, pr, 1}, {al, pl, -1}}) {
            v3 r = P.rot[arm];
            P.rot[pad] += v3(clampf(r.x * 0.22f, -26, 12), 0, s * clampf(r.z * s * 0.4f, -8, 36));
        }
        float lean = P.rot[pe].x * 0.5f + P.rot[sp].x + P.rot[ch].x;
        P.rot[ck].x -= clampf(lean * (lean < 0 ? 1.4f : 0.8f), -30, 60);
        float low = std::max(0.f, -P.pos[rt].y - 0.08f);   // on his knees the hem trails behind
        P.rot[ck + 1].x += low * 85.f;
        P.rot[ck + 2].x += low * 150.f;
        float nod = P.rot[ne].x + P.rot[hd].x;
        for (int h : {mn, bd, qr, ql}) P.rot[h].x -= clampf(nod * 0.7f + lean * 0.5f, -14, 40);
        for (const char* x : {"_r", "_l"}) {
            std::string e = x;
            groundLimb(*A, P, "thigh" + e, "shin" + e, "foot" + e, 1, {{0, -GY, -0.09f}, {0.06f, -GY, 0.22f}, {-0.06f, -GY, 0.22f}, {0, -GY + 0.02f, 0.26f}});
        }
    };

    // ================================================================== animation
    // Puts the staff's grip at `at` with orientation R (c1 = up the staff, c2 = where the knuckles point) and
    // solves the right arm behind it.
    auto grip = [&](Pose& P, v3 at, const m3& R, float elbow = 30.f) {
        m3 H = R * transpose(rotX(90));
        ik(a, P, "arm_r", "fore_r", "hand_r", at - H * v3(0, -0.085f * FIST, 0), -1, rotY(elbow) * v3(1, 0, 0));
        orient(a, P, "hand_r", H);
    };
    // The left hand on the staff, `y` along it.
    auto second = [&](Pose& P, v3 at, const m3& R, float y, float elbow = -30.f) {
        m3 H = R * transpose(rotX(90));
        ik(a, P, "arm_l", "fore_l", "hand_l", at + R.c1 * y - H * v3(0, -0.085f * FIST, 0), -1, rotY(elbow) * v3(1, 0, 0));
        orient(a, P, "hand_l", H);
    };
    auto arm = [&](Pose& p, int side, v3 u, float fore, v3 hand) {
        Sym{a, p}.rs("arm", side, u.x, u.y, u.z).rs("fore", side, -fore).rs("hand", side, hand.x, hand.y, hand.z);
    };
    // Stance: weight on the back leg, the staff planted at his side, wild light cupped in the left hand.
    auto stance = [&](float breath, float sway) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", -0.02f + 0.01f * sway, -0.045f - 0.005f * breath, -0.01f);
        s.r("pelvis", 2, -14, 2 + sway);
        s.r("spine", 4 - breath, 5, -1.5f - sway);
        s.r("chest", 5 - 2 * breath, 8, 0);
        s.r("neck", 4 + breath, -2, 0);
        s.r("head", 2 + breath, 4 + 4 * sway, 1.5f * sway);
        s.both("clav", 0, 0, 3 * breath);
        arm(p, -1, {-26 - 2 * breath, 0, 15}, 72 + 4 * breath, {6, 80, 10});
        foot(a, p, 1, {0.19f, GY, -0.13f}, 30, 0, 14);
        foot(a, p, -1, {-0.18f, GY, 0.13f}, -12, 0, 10);
        grip(p, {0.5f, BUTT + 0.028f, 0.2f}, rotY(16) * rotZ(-3), 40);
        return p;
    };
    {
        Clip& c = a.clip("idle", 20, 9, true);
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = stance(0.5f - 0.5f * std::cos(4 * PI * t), std::sin(2 * PI * t));
            p.glow = 1.f + 0.35f * std::sin(2 * PI * t);
            c.keys.push_back({t, p});
        }
    }
    // run: a strong forward stride, the staff carried at the slope, the cloak streaming
    {
        Clip& c = a.clip("run", 12, 15, true);
        c.travel = {0, 0, 3.6f};
        Gait g;
        g.hipX = 0.12f, g.ankle = GY, g.stride = 0.36f, g.lift = 0.26f;
        for (int i = 0; i < 12; i++) {
            float t = i / 12.f, sw = std::cos(2 * PI * t), sn = std::sin(2 * PI * t);
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0.015f * sn, -0.06f + 0.035f * std::cos(4 * PI * (t - 0.28f)), 0);
            s.r("pelvis", 8, -9 * sw, 3 * sn);
            s.r("spine", 8, 5 * sw, -1.5f * sn);
            s.r("chest", 8, 10 * sw, -2 * sn);
            s.r("neck", -8, -4 * sw, 0);
            s.r("head", -8, -3 * sw, 1.5f * sn);
            runLegs(a, p, t, g);
            arm(p, -1, {-4 + 42 * sw, 0, 14}, 62 - 18 * sw, {0, 20, 0});
            grip(p, {0.42f, 1.08f + 0.02f * std::cos(4 * PI * t), 0.14f - 0.11f * sw}, rotY(8) * rotX(50 + 5 * sw) * rotZ(-6), 36);
            c.keys.push_back({t, p});
        }
    }
    // attack: draws the staff back over the shoulder, then whips the hook forward and lets the bolt go
    {
        Clip& c = a.clip("attack", 18, 20, false, 8);
        Pose p0 = stance(0, 0), wind = a.pose(), hit = a.pose(), thru = a.pose();
        {
            Sym s{a, wind};
            s.t("root", 0.02f, -0.06f, -0.09f);
            s.r("pelvis", -2, 22, 0).r("spine", -3, 12, 3).r("chest", -6, 20, 3).r("neck", 2, -22, 0).r("head", 2, -24, 0);
            foot(a, wind, 1, {0.2f, GY, -0.2f}, 42, 0, 14);
            foot(a, wind, -1, {-0.15f, GY, 0.22f}, 0, 0, 8);
            arm(wind, -1, {-84, 0, 10}, 20, {0, 60, 0});
            grip(wind, {0.42f, 1.5f, -0.02f}, rotY(24) * rotX(-38) * rotZ(-10), 50);
            wind.glow = 2.f;
        }
        {
            Sym s{a, hit};
            s.t("root", -0.01f, -0.1f, 0.15f);
            s.r("pelvis", 8, -18, 0).r("spine", 8, -10, -2).r("chest", 10, -18, -4).r("neck", -10, 18, 0).r("head", -10, 20, 0);
            foot(a, hit, 1, {0.19f, GY + 0.03f, -0.2f}, 24, 20, 10);
            foot(a, hit, -1, {-0.16f, GY, 0.38f}, -4, 0, 8);
            arm(hit, -1, {30, 0, 30}, 40, {0, 20, 0});
            grip(hit, {0.1f, 1.36f, 0.98f}, rotY(-6) * rotX(56) * rotZ(4), 10);
            hit.glow = 3.f;
        }
        {
            Sym s{a, thru};
            s.t("root", -0.015f, -0.115f, 0.16f);
            s.r("pelvis", 10, -22, 0).r("spine", 10, -12, -2).r("chest", 12, -24, -4).r("neck", -12, 24, 0).r("head", -10, 26, 0);
            foot(a, thru, 1, {0.19f, GY + 0.03f, -0.2f}, 24, 20, 10);
            foot(a, thru, -1, {-0.16f, GY, 0.38f}, -4, 0, 8);
            arm(thru, -1, {34, 0, 32}, 44, {0, 20, 0});
            grip(thru, {-0.02f, 1.1f, 0.96f}, rotY(-14) * rotX(76) * rotZ(6), 10);
            thru.glow = 1.6f;
        }
        c.keys = {{0, p0}, {4.5f / 17, wind, 0.5f}, {6.f / 17, wind, 0.9f, 1.8f}, {8.f / 17, hit, 0}, {9.5f / 17, thru, 0.3f}, {11.f / 17, thru, 0.8f}, {1, p0, 1}};
    }
    // cast: both hands heave the staff to the sky, then drive its foot into the ground
    {
        Clip& c = a.clip("cast", 24, 18, false, 11);
        Pose p0 = stance(0, 0), low = a.pose(), slam = a.pose();
        {
            Sym s{a, low};
            s.t("root", 0, -0.11f, 0);
            s.r("pelvis", 8).r("spine", 8).r("chest", 10).r("neck", 2).r("head", 4);
            foot(a, low, 1, {0.2f, GY, -0.08f}, 22, 0, 14);
            foot(a, low, -1, {-0.2f, GY, 0.08f}, -18, 0, 14);
            m3 R = rotZ(-4) * rotX(6);
            grip(low, {0.16f, 1.1f, 0.38f}, R, 30), second(low, {0.16f, 1.1f, 0.38f}, R, -0.28f, -30);
        }
        auto high = [&](float k) {
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0, -0.005f + 0.008f * k, 0.0f);
            s.r("pelvis", -4).r("spine", -7 - k).r("chest", -10 - k).r("neck", -8).r("head", -12);
            s.both("clav", 0, 0, 14);
            foot(a, p, 1, {0.2f, GY + 0.02f, -0.08f}, 22, 8, 14);
            foot(a, p, -1, {-0.2f, GY + 0.02f, 0.08f}, -18, 8, 14);
            m3 R = rotZ(-3) * rotX(-4 + k);
            v3 at{0.09f, 1.86f + 0.02f * k, 0.3f};
            grip(p, at, R, 40), second(p, at, R, -0.2f, -40);
            p.glow = 2.2f + 0.6f * k;
            return p;
        };
        auto sl = [&](float k) {
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0, -0.17f + 0.01f * k, 0.02f);
            s.r("pelvis", 12).r("spine", 12 - k).r("chest", 14 - 2 * k).r("neck", -6).r("head", -4 + 2 * k);
            foot(a, p, 1, {0.24f, GY, -0.12f}, 30, 0, 18);
            foot(a, p, -1, {-0.23f, GY, 0.1f}, -24, 0, 18);
            m3 R = rotX(4);
            v3 at{0.22f, BUTT + 0.028f, 0.42f};
            grip(p, at, R, 46), second(p, at, R, 0.24f, -46);
            p.glow = 3.2f - 0.5f * k;
            return p;
        };
        slam = sl(0);
        c.keys = {{0, p0},           {3.5f / 23, low, 0.5f}, {7.f / 23, high(0), 0.4f}, {9.f / 23, high(1), 0.7f, 1.8f},
                  {11.f / 23, slam, 0.5f}, {13.f / 23, sl(1), 0.2f}, {16.f / 23, sl(0.4f), 0.7f}, {1, p0, 1}};
    }
    // death: struck, he sags down the staff to his knees, then topples forward under the cloak
    {
        Clip& c = a.clip("death", 20, 13, false);
        Pose p0 = stance(0, 0), hit = a.pose(), kneel = a.pose(), down = a.pose();
        {
            Sym s{a, hit};
            s.t("root", 0, -0.05f, -0.07f);
            s.r("pelvis", -4, 4, 0).r("spine", -8, 6, 4).r("chest", -12, 10, 5).r("neck", -10).r("head", -18, 6, -8);
            foot(a, hit, 1, {0.19f, GY, -0.18f}, 30, 0, 14);
            foot(a, hit, -1, {-0.18f, GY, 0.13f}, -12, 0, 10);
            arm(hit, -1, {-40, 0, 46}, 40, {0, 0, 0});
            grip(hit, {0.5f, BUTT + 0.08f, 0.2f}, rotY(16) * rotZ(-5), 40);
        }
        {
            Sym s{a, kneel};
            s.t("root", 0.03f, -0.385f, 0.02f);
            s.r("pelvis", 6, -4, 0).r("spine", 14, 0, -2).r("chest", 16, 0, -3).r("neck", 14).r("head", 16, 0, -6);
            foot(a, kneel, 1, {0.16f, 0.16f, -0.4f}, 6, 62, 6);
            foot(a, kneel, -1, {-0.16f, 0.16f, -0.36f}, -6, 62, 6);
            arm(kneel, -1, {-4, 0, 14}, 24, {0, 20, 0});
            grip(kneel, {0.4f, BUTT + 0.03f, 0.36f}, rotY(16) * rotZ(-6) * rotX(-3), 40);
            kneel.glow = 0.6f;
        }
        {
            Sym s{a, down};
            s.t("root", 0, 0.25f, -0.8f).r("root", 86, 0, 4);
            s.r("pelvis", 0).r("spine", -2, 0, 0).r("chest", -4, 6, 0).r("neck", -14, 14, 0).r("head", -12, 34, 10);
            s.rs("thigh", 1, 6, 0, 8).rs("thigh", -1, -10, 0, 12).rs("shin", 1, 8).rs("shin", -1, 30).both("foot", 52);
            arm(down, -1, {-128, 0, 40}, 50, {0, 60, 0});
            grip(down, {0.52f, 0.085f, 0.86f}, basisYZ({0.55f, 0, 0.83f}, {0, -1, 0}), 60);
            down.glow = 0.15f;
        }
        Pose sag = kit::lerp(hit, kneel, 0.55f);   // keeps the staff upright while he slides down it
        for (auto [side, z] : {std::pair<int, float>{1, -0.3f}, {-1, -0.1f}}) foot(a, sag, side, {side * 0.18f, GY + 0.04f, z}, side * 14.f, side > 0 ? 30.f : 0.f, 10);
        grip(sag, {0.46f, BUTT + 0.05f, 0.28f}, rotY(16) * rotZ(-6), 40);
        Pose fall = kit::lerp(kneel, down, 0.5f);
        {
            Sym{a, fall}.t("root", 0.02f, -0.12f, -0.42f);
            grip(fall, {0.46f, 0.56f, 0.72f}, rotY(30) * rotX(46), 50);
        }
        c.keys = {{0, p0}, {2.f / 19, hit, 0.4f}, {4.4f / 19, sag, 0}, {6.5f / 19, kneel, 0.4f}, {8.5f / 19, kneel, 0.7f, 1.7f}, {10.5f / 19, fall, 0, 1.f}, {12.5f / 19, down, 0.9f}, {1, down, 1}};
    }
}
}  // namespace
FORGE_ASSET("hero14", build);
