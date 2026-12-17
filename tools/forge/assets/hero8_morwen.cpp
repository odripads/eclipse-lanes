// hero8 - Malvessa, the Grave Hexer. A crooked, deeply hunched necromancer under a tall bent cowl,
// with layered mossed teal robes, a rib collar, large skeletal hands, a horned skull staff and three
// floating skull lanterns trailing ghost fire.
// Palette: sickly teal, bone and lifted moss. Team accents: the rolled face hem and rune-marked stole.
#include "kit_casters.h"
using namespace kit;
using namespace casters;

namespace {
struct Mats {
    int robe, rot, lining, voidm, bone, ghost, ghostDim, wood, iron, team, rope, rag;
};

// ------------------------------------------------------------------ skulls (skull space: cranium
// centre at the origin, face +Z, top +Y; s = scale)
D skull(v3 p, const Mats& m, float s, bool horns) {
    p = p / s;
    v3 q = mirrorX(p);
    float cr = ellipsoid(p - v3(0, 0.012f, -0.01f), {0.062f, 0.06f, 0.072f});
    float face = ellipsoid(p - v3(0, -0.028f, 0.035f), {0.047f, 0.042f, 0.042f});
    float d = smin(cr, face, 0.02f);
    d = smin(d, ellipsoid(q - v3(0.038f, -0.02f, 0.045f), {0.017f, 0.012f, 0.017f}), 0.01f);  // cheekbones
    d = smin(d, ellipsoid(p - v3(0, 0.012f, 0.055f), {0.05f, 0.016f, 0.02f}), 0.012f);         // brow ridge
    d = smax(d, -ellipsoid(q - v3(0.078f, -0.012f, 0.025f), {0.02f, 0.03f, 0.032f}), 0.01f);  // temples
    // upper teeth: a short curved row under the maxilla
    float teeth = std::max(ellipsoid(p - v3(0, -0.064f, 0.034f), {0.031f, 0.011f, 0.033f}), 0.006f - p.z);
    d = smin(d, teeth, 0.004f);
    float jaw = ellipsoid(p - v3(0, -0.083f, 0.032f), {0.037f, 0.015f, 0.034f});
    jaw = smin(jaw, rcone(q, {0.041f, -0.035f, 0.022f}, {0.034f, -0.08f, 0.032f}, 0.009f, 0.008f), 0.006f);
    d = smin(d, jaw, 0.005f);
    D r{d, m.bone};
    if (teeth < 0.002f && p.y < -0.058f) {
        float a = std::atan2(p.x, p.z - 0.0f);
        float k = std::fabs(std::fmod(a * 9.f + 50.5f, 1.f) - 0.5f);
        if (k < 0.12f) r.m = m.voidm;
    }
    // eye sockets burning green, a dark nose hole
    r = Carve(r, ellipsoid(q - v3(0.025f, -0.006f, 0.062f), {0.018f, 0.016f, 0.02f}), m.ghost);
    r = Carve(r, rcone(p, {0, -0.03f, 0.08f}, {0, -0.046f, 0.078f}, 0.005f, 0.01f), m.voidm);
    // a crack across the cranium
    if (std::fabs(p.x * 0.8f + std::sin(p.z * 60.f) * 0.006f - 0.02f) < 0.0022f && p.y > 0.03f) r.m = m.voidm;
    if (horns) {
        // ram horns: from the temples they sweep up, back, down and curl forward
        for (int sd = -1; sd <= 1; sd += 2) {
            v3 prev{sd * 0.05f, 0.035f, 0.0f};
            float rp = 0.019f;
            const int N = 9;
            for (int k = 1; k <= N; k++) {
                float u = k / (float)N;
                float phi = u * 1.65f * PI;
                float rho = 0.055f * (1.f - 0.45f * u);
                v3 cur{sd * (0.05f + 0.05f * u), 0.035f + rho * std::sin(phi), -0.05f + rho * std::cos(phi)};
                float rn = 0.019f * (1.f - 0.78f * u) + 0.0025f;
                float h = rcone(p, prev, cur, rp, rn);
                h -= 0.0012f * std::sin(u * 60.f);  // ridges
                r = U(r, h, m.bone);
                prev = cur;
                rp = rn;
            }
        }
    }
    r.d *= s;
    return r;
}
// A small ghost skull wrapped in green flame that streams out behind it (orbit bone space: face +Z).
D ghostSkull(v3 p, const Mats& m) {
    D r = skull(p, m, 0.85f, false);
    // a smooth teardrop of ghost fire from the back of the cranium, tapering to a point behind
    float w = rcone(p, {0, 0.012f, -0.035f}, {0, 0.045f, -0.3f}, 0.052f, 0.004f);
    w = smin(w, ellipsoid(p - v3(0, 0.02f, -0.03f), {0.058f, 0.06f, 0.05f}), 0.03f);
    w = std::max(w, -0.01f - p.z - 0.02f * (p.y > 0.04f) + 0.f * p.y);
    r = U(r, w, m.ghostDim);
    return r;
}
// The hex in her raised claw: a ghost-fire orb with a wisp coiling round it (hand_l space, palm +X).
D hexWisp(v3 p, const Mats& m) {
    v3 c{0.06f, -0.075f, 0.005f};
    v3 q = p - c;
    D r{length(q) - 0.022f, m.ghost};
    float d = 1e9f;
    v3 prev = c + v3(0.0f, 0.035f, 0.0f);
    for (int k = 1; k <= 8; k++) {
        float u = k / 8.f, a = u * 2.2f * PI;
        v3 cur = c + v3(0.034f * std::sin(a) * (1.f - 0.3f * u), 0.035f - 0.075f * u, 0.034f * std::cos(a) * (1.f - 0.3f * u));
        d = std::min(d, rcone(p, prev, cur, 0.007f * (1.f - 0.6f * u) + 0.002f, 0.007f * (1.f - 0.6f * u)));
        prev = cur;
    }
    return U(r, d, m.ghostDim);
}

// ------------------------------------------------------------------ cowl (head space)
D hood(v3 p, const Mats& m) {
    Cowl C;
    C.c = {0, 0.1f, -0.012f};
    C.r = {0.152f, 0.172f, 0.172f};
    C.th = 0.024f;
    C.peak = {0.07f, 0.33f, -0.32f};
    C.openW = 0.09f;
    C.openH = 0.122f;
    C.openY = 0.08f;
    C.openZ = 0.05f;
    C.bottom = -0.07f;
    float d = cowl(p, C);
    // inside vs outside of the shell: whichever ellipsoid surface is nearer (the kit's own flag leaks
    // onto the outside where the shell thins at the brow)
    float o = ellipsoid(p - C.c, C.r);
    float in = ellipsoid(p - C.c - v3(0, -0.006f, 0.018f), C.r - v3(C.th));
    bool inner = in < -o;
    // the tall point bends sideways, then hooks back over itself
    v3 bend = C.peak + v3(0.09f, -0.065f, -0.085f);
    float tip = rcone(p, C.peak, bend, 0.019f, 0.012f);
    tip = smin(tip, rcone(p, bend, bend + v3(0.025f, -0.07f, -0.055f), 0.012f, 0.003f), 0.015f);
    d = smin(d, tip, 0.025f);
    // a ragged lip round the face opening
    float a = std::atan2(p.x, p.y - C.openY);
    d -= 0.004f * std::max(0.f, std::sin(a * 7.f)) * smoothstep(0.03f, 0.0f, std::fabs(p.z - 0.15f));
    D r{d, inner ? m.voidm : m.robe};
    // nothing inside but darkness and two eyes
    r = U(r, ellipsoid(p - v3(0, 0.085f, -0.012f), {0.108f, 0.13f, 0.122f}), m.voidm);
    v3 q = mirrorX(p);
    r = U(r, ellipsoid(q - v3(0.033f, 0.086f, 0.108f), {0.014f, 0.0075f, 0.006f}), m.ghost);
    return r;
}

// The team-coloured rolled hem round the face opening (head space): a tube along the line where the
// opening cuts the hood's outer shell, from one cheek over the brow to the other.
float hoodRim(v3 p) {
    const v3 c{0, 0.1f, -0.012f}, r{0.152f, 0.172f, 0.172f};  // the hood's outer ellipsoid
    float d = 1e9f;
    v3 prev{};
    const int N = 18;
    for (int k = 0; k <= N; k++) {
        float th = (-112.f + 224.f * k / N) * DEG;
        float x = 0.096f * std::sin(th), y = 0.08f + 0.128f * std::cos(th);
        float e = 1.f - (x / r.x) * (x / r.x) - ((y - c.y) / r.y) * ((y - c.y) / r.y);
        v3 cur{x, y, c.z + r.z * std::sqrt(std::max(e, 0.f)) + 0.001f};
        if (k > 0) d = std::min(d, capsule(p, prev, cur, 0.0125f + 0.0025f * std::sin(k * 2.1f)));
        prev = cur;
    }
    return d;
}

// ------------------------------------------------------------------ capelet (chest space)
// One shell over the shoulders with a torn hem, cut into a centre piece on the chest and two side
// pieces on pad bones that follow the arms (the same split as Aethra's mantle).
const v3 PAD_AT{0.215f, 0.21f, 0.f};
float tatter(float ang, int n, uint32_t seed, float lo, float hi) {  // 0..1 tongue profile * length
    float s = (ang + PI) / (2 * PI) * n;
    float k = std::floor(s), f = s - k;
    uint32_t h = hash32((uint32_t)(int)k * 131u + seed);
    float L = lo + (hi - lo) * hashf(h);
    float off = (hashf(hash32(h ^ 7u)) - 0.5f) * 0.4f;
    return L * (1.f - std::pow(std::fabs(2.f * (f - 0.5f - off * 0.5f)), 0.75f));
}
float capeletShape(v3 p, float extra, float* hemDist) {
    v3 q = p - v3(0.035f, 0.075f, -0.055f);
    float ang = std::atan2(p.x, p.z);
    float fold = 0.008f * std::sin(ang * 11.f + 0.5f) * smoothstep(0.22f, 0.0f, p.y);
    v3 r{0.31f, 0.28f, 0.235f};
    float o = ellipsoid(q, r) - fold;
    float i = ellipsoid(q, r - v3(0.016f)) - fold;
    float hemY = 0.015f - 0.06f * std::pow(std::sin(ang), 2.f) + 0.045f * std::sin(ang + 0.4f) - tatter(ang, 18, 5u, 0.025f, 0.1f);
    float neck = 0.088f - length(v2(p.x, (p.z - 0.004f) * 1.05f));
    float d = std::max(std::max(o - extra, -(i + extra * 0.3f)), std::max(hemY - p.y, neck));
    if (hemDist) *hemDist = p.y - hemY;
    return d * 0.85f;
}
D capelet(v3 p, int piece, const Mats& m) {
    v3 c = piece == 0 ? p : p + v3(PAD_AT.x * piece, PAD_AT.y, PAD_AT.z);
    float hd;
    float d = capeletShape(c, piece == 0 ? 0.f : 0.0025f, &hd);
    float cut = piece == 0 ? std::fabs(c.x) - 0.15f : 0.125f - c.x * piece;
    D r{std::max(d, cut), m.robe};
    if (hd < 0.03f + 0.02f * fbm(c * 30.f, 2, 9u)) r.m = m.rot;  // mouldering edge
    return r;
}

// ------------------------------------------------------------------ bone collar (chest space)
v3 ringPt(float a) { return {0.118f * std::sin(a), 0.215f, 0.102f * std::cos(a) - 0.02f}; }
D boneCollar(v3 p, const Mats& m) {
    float d = 1e9f;
    // a ring of vertebrae round the back and sides of the neck
    for (int i = 0; i < 13; i++) {
        float a = (52.f + i * 21.3f) * DEG;
        v3 c = ringPt(a);
        v3 t{std::cos(a), 0, -std::sin(a)};  // along the ring
        v3 lp = p - c;
        float along = dot(lp, t);
        v3 perp = lp - t * along;
        float v = std::max(length(perp) - 0.017f, std::fabs(along) - 0.008f);
        v = smin(v, ellipsoid(lp - v3(0, 0.014f, 0), {0.007f, 0.012f, 0.007f}), 0.005f);  // spinous bump
        d = std::min(d, v);
    }
    // ribs rising and clawing inward behind the hood: longest at the back
    for (int i = 0; i < 8; i++) {
        float deg = (i < 4 ? 1.f : -1.f) * (66.f + (i % 4) * 32.f);
        float a = deg * DEG;
        float back = std::fabs(std::cos(a * 0.5f));  // 0 at the front .. 1 at the back
        float L = 0.85f + 0.55f * (std::fabs(deg) / 162.f);
        (void)back;
        v3 out{std::sin(a), 0, std::cos(a)};
        v3 up{0, 1, 0};
        v3 b0 = ringPt(a);
        v3 b1 = b0 + out * (0.05f * L) + up * (0.06f * L);
        v3 b2 = b1 + out * (0.022f * L) + up * (0.075f * L);
        v3 b3 = b2 - out * (0.038f * L) + up * (0.055f * L);
        float rb = std::min(std::min(rcone(p, b0, b1, 0.015f, 0.0125f), rcone(p, b1, b2, 0.0125f, 0.0095f)),
                            rcone(p, b2, b3, 0.0095f, 0.003f));
        rb = smin(rb, sphere(p - b1, 0.0145f), 0.006f);  // knuckled joints
        rb = smin(rb, sphere(p - b2, 0.0115f), 0.005f);
        d = std::min(d, rb);
    }
    D r{d, m.bone};
    return r;
}

// ------------------------------------------------------------------ torso
// The torso is one tapering robe column from the belt to the shoulders, in two bone-space pieces that
// blend (group 0) so it bends smoothly, with a few long vertical folds.
float robeFolds(v3 p, float amp) {
    float a = std::atan2(p.x, p.z);
    return amp * (0.6f * std::sin(a * 7.f + 0.5f) + 0.4f * std::sin(a * 11.f + 2.f));
}
D yoke(v3 p, const Mats& m) {  // pelvis space: hides the skirt panel tops; its top seam sits under the belt
    float r = 0.128f + 0.045f * smoothstep(0.08f, -0.12f, p.y);
    float e = length(v2(p.x, (p.z + 0.004f) / 0.86f)) - r - robeFolds(p, 0.004f);
    return {std::max(e, std::max(p.y - 0.088f, -0.2f - p.y)) * 0.9f, m.robe};
}
D belt(v3 p, const Mats& m) {  // pelvis space: a twisted rope belt, knotted, with a finger-bone charm
    float bt = length(v2(length(v2(p.x, (p.z + 0.004f) / 0.86f)) - 0.14f, p.y - 0.085f)) - 0.011f;
    D d{bt, m.rope};
    float tw = std::sin(std::atan2(p.x, p.z) * 46.f + p.y * 300.f);
    if (tw > 0.55f) d.m = m.rag;
    d = U(d, ellipsoid(p - v3(-0.1f, 0.08f, 0.1f), {0.026f, 0.022f, 0.02f}), m.rope);
    d = U(d, rcone(p, {-0.1f, 0.07f, 0.11f}, {-0.115f, -0.12f, 0.13f}, 0.008f, 0.007f), m.rope);
    d = U(d, rcone(p, {-0.09f, 0.07f, 0.115f}, {-0.075f, -0.07f, 0.135f}, 0.008f, 0.007f), m.rope);
    for (int i = 0; i < 3; i++) {
        v3 b{-0.118f + 0.012f * i, -0.135f - 0.006f * i, 0.13f + 0.004f * i};
        d = U(d, capsule(p, b, b + v3(0.004f * (i - 1), -0.03f - 0.006f * i, 0.004f), 0.0045f), m.bone);
    }
    return d;
}
D abdomen(v3 p, const Mats& m) {  // spine space
    v3 q{p.x, p.y, (p.z - 0.006f) / 0.82f};
    float d = rcone(q, {0, -0.02f, 0}, {0, 0.2f, 0}, 0.122f, 0.128f) * 0.82f - robeFolds(p, 0.003f);
    D r{d, m.robe};
    if (std::fabs(p.x + 0.35f * (p.y - 0.1f)) < 0.012f && p.z > 0.04f) r.m = m.lining;  // the wrap's edge
    return r;
}
D chestPart(v3 p, const Mats& m) {  // chest space
    float e = ellipsoid(p - v3(0, 0.06f, -0.008f), {0.165f, 0.2f, 0.12f});
    e = smin(e, ellipsoid(p - v3(0.045f, 0.17f, -0.135f), {0.18f, 0.17f, 0.15f}), 0.05f);
    e = smin(e, ellipsoid(p - v3(-0.09f, 0.23f, -0.15f), {0.12f, 0.13f, 0.12f}), 0.04f);
    D d{e, m.robe};
    if (std::fabs(p.x + 0.35f * (p.y - 0.1f)) < 0.012f && p.z > 0.04f) d.m = m.lining;
    return d;
}

// ------------------------------------------------------------------ stole (stole bone space, hangs -Y)
D stole(v3 p, const Mats& m, uint32_t seed) {
    const float L = 0.6f;
    float end = -L + tatter(p.x * 40.f, 5, seed, 0.f, 0.07f) * 0.f;
    float tear = -L + 0.05f * (1.f - std::pow(std::fabs(std::sin(p.x * 60.f + seed)), 0.6f));
    float d = rbox(p - v3(0, -L * 0.5f, 0), {0.033f, L * 0.5f, 0.0045f}, 0.002f);
    d = std::max(d, tear - p.y + end * 0.f);
    return {d, m.team};
}
// raised glowing runes on the stole (non-team so they keep their colour)
D stoleRunes(v3 p, const Mats& m, uint32_t seed) {
    float d = 1e9f;
    for (int i = 0; i < 4; i++) {
        float y = -0.1f - 0.12f * i;
        v2 g{p.x, p.y - y};
        uint32_t h = hash32(seed * 17u + i);
        int kind = (int)(hashf(h) * 3.f);
        float s;
        if (kind == 0) s = std::fabs(length(g) - 0.017f) - 0.003f;                                          // ring
        else if (kind == 1) s = std::min(std::max(std::fabs(g.x) - 0.003f, std::fabs(g.y) - 0.022f),       // cross
                                         std::max(std::fabs(g.y - 0.006f) - 0.003f, std::fabs(g.x) - 0.015f));
        else s = std::max(std::fabs(g.x * 0.87f + std::fabs(g.y) * 0.5f) - 0.014f, std::fabs(g.y) - 0.02f) - 0.f;  // chevron
        if (kind == 2) s = std::fabs(s + 0.004f) - 0.003f;
        d = std::min(d, s);
    }
    float slab = std::fabs(p.z - 0.0055f) - 0.0018f;
    return {std::max(d, slab), m.ghostDim};
}

// ------------------------------------------------------------------ arms (right side)
float raggedSleeve(v3 p, float len, float r0, float r1, float th, float over, bool* inner, float droop, uint32_t seed) {
    float y1b = -len - over;
    float t = sat(-p.y / (-y1b));
    v3 q = p + v3(0, 0, droop * t * t);
    float r = mixf(r0, r1, t * t * 0.85f + t * 0.15f);
    float rho = length(v2(q.x, q.z));
    float ang = std::atan2(q.x, q.z);
    float y1 = y1b - tatter(ang, 9, seed, 0.02f, 0.085f);
    float outer = std::max(rho - r, std::max(p.y - 0.03f, y1 - p.y));
    float in = std::max(rho - (r - 2 * th), y1b - 0.2f - p.y);
    in = std::max(in, p.y + 0.05f - 0.3f * t);
    if (inner) *inner = rho < r - th;
    return std::max(outer, -in);
}
D upperArm(v3 p, const Mats& m) {
    float d = upperSleeve(p - v3(0, -0.02f, 0), 0.29f, 0.075f, 0.062f, 0.012f);
    D r{d, m.robe};
    float band = std::max(std::fabs(p.y + 0.13f) - 0.022f, d - 0.006f);
    r = U(r, band, m.rot);
    return r;
}
D forearm(v3 p, const Mats& m, uint32_t seed) {
    bool inner;
    float s = raggedSleeve(p, 0.2f, 0.065f, 0.12f, 0.008f, 0.025f, &inner, 0.045f, seed);
    D r{s, inner ? m.lining : m.robe};
    float yb = -0.22f;
    if (!inner && p.y < yb + 0.06f) r.m = m.rot;
    float bones = std::min(capsule(p, {0.014f, -0.08f, 0.004f}, {0.012f, -0.255f, -0.004f}, 0.012f),
                           capsule(p, {-0.013f, -0.08f, -0.004f}, {-0.012f, -0.255f, 0.006f}, 0.0105f));
    r = U(r, bones, m.bone);
    return r;
}
// A skeletal fist closed round a shaft along Z through (0, -FIST, 0) (hand space, right side).
float boneFist(v3 p) {
    float d = ellipsoid(p - v3(0.004f, -0.014f, 0.0f), {0.016f, 0.014f, 0.025f});  // carpals
    const v2 C{0, -FIST};
    const float R = 0.031f;
    const float A[4] = {32.f, -38.f, -112.f, -168.f};
    for (int i = 0; i < 4; i++) {
        float z = -0.024f + 0.016f * i;
        v3 j[4];
        for (int k = 0; k < 4; k++) {
            float a = A[k] * DEG;
            float rr = R + (k == 0 ? -0.002f : 0.f) - (k == 3 ? 0.004f : 0.f);
            j[k] = {C.x + rr * std::cos(a), C.y + rr * std::sin(a), z};
        }
        d = std::min(d, capsule(p, {0.006f, -0.016f, z * 0.6f}, j[0], 0.0058f));
        d = std::min(d, capsule(p, j[0], j[1], 0.0064f));
        d = std::min(d, capsule(p, j[1], j[2], 0.0057f));
        d = std::min(d, rcone(p, j[2], j[3], 0.005f, 0.0025f));
        for (int k = 0; k < 3; k++) d = std::min(d, sphere(p - j[k], 0.0078f - 0.0008f * k));
    }
    // thumb across the front of the grip
    float th = std::min(capsule(p, {-0.008f, -0.024f, 0.028f}, {-0.026f, -0.052f, 0.04f}, 0.0064f),
                        rcone(p, {-0.026f, -0.052f, 0.04f}, {-0.03f, -0.074f, 0.022f}, 0.0058f, 0.003f));
    return std::min(d, th);
}

// ------------------------------------------------------------------ legs
D shinPart(v3 p, const Mats& m) {
    D d{rcone(p, {0, -0.16f, 0}, {0, -0.42f, 0}, 0.056f, 0.044f), m.rag};
    if (std::fabs(std::fmod(p.y * 30.f + 20.f + p.x * 8.f, 1.f) - 0.5f) < 0.08f) d.m = m.rope;  // wrappings
    return d;
}
D footPart(v3 p, const Mats& m) {
    D d{slipper(p, 0.f), m.rag};
    if (std::fabs(std::fmod(p.z * 26.f + 20.f + p.y * 10.f, 1.f) - 0.5f) < 0.1f) d.m = m.rope;
    return d;
}

// ------------------------------------------------------------------ staff (staff space: +Y up, fist at 0)
D staff(v3 p, const Mats& m) {
    float sh = shaft(p, -1.2f, 0.47f, 0.025f, 0.032f, 0.012f, 7.3f);
    // knots and a split near the top
    sh = smin(sh, ellipsoid(p - v3(0.008f, -0.45f, 0.004f), {0.03f, 0.04f, 0.03f}), 0.02f);
    sh = smin(sh, ellipsoid(p - v3(-0.006f, 0.22f, 0.0f), {0.028f, 0.035f, 0.028f}), 0.02f);
    D d{sh, m.wood};
    // rag wrapped round the grip, and a strip of it hanging
    d = U(d, wrap(p, -0.12f, 0.14f, 0.025f), m.rag);
    d = U(d, rbox(rot(p - v3(0.028f, -0.2f, 0.0f), v3(0, 0, 8)), {0.004f, 0.11f, 0.016f}, 0.002f), m.rag);
    d = U(d, band(p, 0.36f, 0.027f, 0.012f), m.iron);
    // three claw roots gripping the skull
    for (int i = 0; i < 3; i++) {
        float a = i * 2.094f + 0.5f;
        v3 b{0.015f * std::cos(a), 0.42f, 0.015f * std::sin(a)};
        v3 c{0.05f * std::cos(a), 0.52f, 0.05f * std::sin(a)};
        v3 e{0.03f * std::cos(a), 0.6f, 0.03f * std::sin(a)};
        d = U(d, std::min(rcone(p, b, c, 0.012f, 0.008f), rcone(p, c, e, 0.008f, 0.003f)), m.wood);
    }
    // the horned skull, face forward along the staff's -Z (toward the target when thrust)
    v3 sp = p - v3(0, 0.575f, 0);
    D sk = skull(v3(sp.x, sp.y, sp.z), m, 1.22f, true);
    d = U(d, sk);
    // a green flame licking up from the cranium
    float t = sat((sp.y - 0.04f) / 0.16f);
    v3 fc{0.01f * std::sin(t * 8.f), 0.04f + 0.16f * t, -0.01f - 0.02f * t};
    float fl = length(sp - fc) - 0.035f * (1.f - t) * (1.f - t) - 0.002f;
    fl = std::max(fl, std::max(0.03f - sp.y, sp.y - 0.21f));
    d = U(d, fl * 0.8f, t < 0.4f ? m.ghost : m.ghostDim);
    return d;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 42;
    a.anchor = {96, 128};
    a.worldHeight = 82;
    a.lineDepth = 0.07f;
    a.modelHeight = 2.05f;
    a.triBudget = 13800;
    a.meshVoxel = 0.0025f;
    a.aoRadius = 0.13f;
    a.texSize = 1024;

    Mats m;
    Material rb = robe(rgb(0x49665e), rgb(0x30453f));
    rb.edge = 0.28f;
    rb.top = rgb(0x75877a);
    rb.topAmt = 0.16f;
    m.robe = a.mat(rb);
    m.rot = a.mat(robe(rgb(0x6a7650), rgb(0x465437)));
    m.lining = a.mat(robe(rgb(0x3e5c58), rgb(0x2d4340)));
    m.voidm = a.mat(flat(rgb(0x17221f)));
    Material bn = stone(rgb(0xd8cdaa), rgb(0xa69c7c));
    bn.edge = 0.35f;
    bn.grain = 0.06f;
    m.bone = a.mat(bn);
    m.ghost = a.mat(glow(rgb(0x8fffc0), 1.7f, 0.9f, true));
    m.ghostDim = a.mat(glow(rgb(0x50d6a0), 1.0f, 0.6f, true));
    Material wd = leather(rgb(0x5c4b39));
    wd.edge = 0.35f;
    m.wood = a.mat(wd);
    m.iron = a.mat(metal(rgb(0x7c8378)));
    Material tm = robe(rgb(0xdedede), rgb(0xa4a4a4));
    tm.grain = 0.03f;
    tm.vary = 0.35f;
    tm.team = true;
    m.team = a.mat(tm);
    m.rope = a.mat(cloth(rgb(0x8a7754)));
    m.rag = a.mat(cloth(rgb(0x5c5748)));

    Body b;
    b.hip = 1.0f;
    b.spine = 0.14f;
    b.chest = 0.21f;
    b.neck = 0.24f;
    b.head = 0.085f;
    b.clavX = 0.075f;
    b.clavY = 0.21f;
    b.shoulder = 0.14f;
    b.upper = 0.3f;
    b.fore = 0.27f;
    b.hipX = 0.085f;
    b.hipY = -0.05f;
    b.thigh = 0.44f;
    b.shin = 0.43f;
    b.armOut = 8;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.14f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.14f, 0, 0});
    a.bone("staff", "hand_r", {0, -FIST, 0}, {90, 0, 0});
    for (int s = -1; s <= 1; s += 2) {
        int st = a.bone(s > 0 ? "stole_r" : "stole_l", "chest", {s * 0.052f, 0.2f, 0.15f}, {-4, 0, 0});
        Bone& B = a.bones[st];
        B.dyn = true;
        B.tip = {0, -0.6f, 0};
        B.stiff = 40;
        B.damp = 4;
        B.grav = 8;
        B.drag = 1.8f;
        B.maxAngle = 50;
    }
    for (int i = 0; i < 3; i++) a.bone("skull" + std::to_string(i), "root", {0, 1.35f, 0});

    // ---- parts
    const float K = 0.035f;
    a.part("yoke", "pelvis", {-0.2f, -0.24f, -0.19f}, {0.2f, 0.12f, 0.2f}, [=](v3 p) { return yoke(p, m); }, 1);
    a.part("belt", "pelvis", {-0.18f, -0.19f, -0.16f}, {0.18f, 0.12f, 0.17f}, [=](v3 p) { return belt(p, m); }, 1);
    a.part("abdomen", "spine", {-0.15f, -0.16f, -0.13f}, {0.15f, 0.34f, 0.13f}, [=](v3 p) { return abdomen(p, m); }, 0, K);
    a.part("chest", "chest", {-0.29f, -0.16f, -0.33f}, {0.29f, 0.42f, 0.18f}, [=](v3 p) { return chestPart(p, m); }, 0, K);
    a.part("capelet", "chest", {-0.22f, -0.2f, -0.34f}, {0.22f, 0.4f, 0.26f}, [=](v3 p) { return capelet(p, 0, m); }, 1);
    a.part("collar", "chest", {-0.3f, 0.14f, -0.38f}, {0.3f, 0.69f, 0.2f}, [=](v3 p) { D r = boneCollar(p / 1.12f, m); r.d *= 1.12f; return r; }, 2);
    a.part("hood", "head", {-0.27f, -0.15f, -0.63f}, {0.27f, 0.53f, 0.26f}, [=](v3 p) { D r = hood(p / 1.16f, m); r.d *= 1.16f; return r; }, 0, 0.01f);
    a.part("hoodrim", "head", {-0.16f, -0.03f, -0.02f}, {0.16f, 0.3f, 0.24f}, [=](v3 p) { D r{hoodRim(p / 1.16f), m.team}; r.d *= 1.16f; return r; }, 4).team = true;
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        v3 plo = s > 0 ? v3(-0.13f, -0.36f, -0.34f) : v3(-0.19f, -0.36f, -0.34f);
        v3 phi = s > 0 ? v3(0.19f, 0.18f, 0.28f) : v3(0.13f, 0.18f, 0.28f);
        a.part("capelet" + x, "pad" + x, plo, phi, [=](v3 p) { return capelet(p, s, m); }, 1);
        a.part("upperarm" + x, "arm" + x, {-0.15f, -0.38f, -0.15f}, {0.15f, 0.15f, 0.15f}, [=](v3 p) { return upperArm(mir(p), m); },
               0, 0.035f);
        uint32_t seed = s > 0 ? 3u : 8u;
        a.part("forearm" + x, "fore" + x, {-0.17f, -0.38f, -0.18f}, {0.17f, 0.08f, 0.14f},
               [=](v3 p) { return forearm(mir(p), m, seed); }, 1);
        if (s > 0)
            a.part("hand_r", "hand_r", {-0.08f, -0.17f, -0.08f}, {0.08f, 0.03f, 0.09f}, [=](v3 p) { return D{boneFist(p / 1.25f) * 1.25f, m.bone}; },
                   2);
        else
        {
            a.part("hand_l", "hand_l", {-0.1f, -0.25f, -0.09f}, {0.08f, 0.03f, 0.13f},
                   [=](v3 p) { return D{boneHand(mir(p), 0.55f, 1.3f), m.bone}; }, 2);
            a.part("hex", "hand_l", {0.0f, -0.14f, -0.06f}, {0.12f, -0.01f, 0.07f}, [=](v3 p) { return hexWisp(p, m); }, 3);
        }
        a.part("shin" + x, "shin" + x, {-0.1f, -0.47f, -0.1f}, {0.1f, -0.07f, 0.1f}, [=](v3 p) { return shinPart(p, m); }, 0,
               0.02f);
        a.part("foot" + x, "foot" + x, {-0.06f, -0.1f, -0.08f}, {0.06f, 0.1f, 0.22f}, [=](v3 p) { return footPart(p, m); }, 0,
               0.02f);
        uint32_t ss = s > 0 ? 4u : 9u;
        a.part("stole" + x, "stole" + x, {-0.045f, -0.68f, -0.015f}, {0.045f, 0.02f, 0.015f}, [=](v3 p) { return stole(p, m, ss); }, 1)
            .team = true;
        a.part("runes" + x, "stole" + x, {-0.04f, -0.5f, -0.01f}, {0.04f, -0.06f, 0.015f}, [=](v3 p) { return stoleRunes(p, m, ss); }, 1);
    }
    a.part("staff", "staff", {-0.22f, -1.24f, -0.23f}, {0.22f, 0.94f, 0.2f}, [=](v3 p) { return staff(p, m); }, 2).voxel = 0.0024f;
    for (int i = 0; i < 3; i++) {
        std::string n = "skull" + std::to_string(i);
        a.part(n, n, {-0.17f, -0.2f, -0.57f}, {0.17f, 0.22f, 0.18f}, [=](v3 p) { D r = ghostSkull(p / 1.48f, m); r.d *= 1.48f; return r; }, 2);
    }

    // robe skirt: six spring panels, torn hem, mould creeping up from the ground, moth holes
    Flare sk;
    sk.name = "skirt";
    sk.parent = "pelvis";
    sk.c = {0, -0.05f, -0.005f};
    sk.len = 0.93f;
    sk.r0 = 0.15f;
    sk.r1 = 0.33f;
    sk.depth = 0.86f;
    sk.flare = 1.1f;
    sk.folds = 20;
    sk.foldAmp = 0.026f;
    sk.half = 46;
    sk.stiff = 90;
    sk.damp = 10;
    sk.drag = 1.1f;
    sk.maxAngle = 65;  // lets the side panels drape to the ground when she lies face down
    sk.hemRise = [](float ang) { return tatter(ang, 22, 17u, 0.025f, 0.2f) + 0.03f; };
    sk.outer = m.robe;
    sk.lining = m.lining;
    sk.hem = m.rot;
    sk.paint = [m](float ang, float above, float y, bool inner, int mm) {
        if (inner) return mm;
        float g = 0.22f + 0.08f * std::sin(ang * 5.f + 1.f) + 0.05f * std::sin(ang * 13.f);
        if (above < g) return m.rot;
        float R = 0.15f + 0.18f * sat(-y / 0.93f);
        if (y < -0.3f && specks(ang * R, y, 33u, 0.12f, 0.16f, 0.f, 0.011f)) return m.voidm;  // moth holes
        return mm;
    };
    std::vector<int> skirt = addFlare(a, sk);

    // ---- rig: the capelet's side pieces follow the arms partway; the legs push the skirt
    int arm_r = a.boneIndex("arm_r"), arm_l = a.boneIndex("arm_l");
    int pad_r = a.boneIndex("pad_r"), pad_l = a.boneIndex("pad_l");
    SkirtCollide push;
    push.legs(a);
    push.F = sk;
    push.bones = skirt;
    push.parent = a.boneIndex("pelvis");
    a.rig = [=](Pose& P) {
        for (auto [arm, pd] : {std::pair<int, int>{arm_r, pad_r}, {arm_l, pad_l}}) {
            v3 r = P.rot[arm];
            P.rot[pd] = {clampf(r.x * 0.45f, -60, 25), 0, clampf(r.z * 0.5f, -20, 45)};
        }
        push.apply(P);
    };

    // ================================================================== animation
    // The ghost skulls circle her (fx). Positions depend only on the angle, so a loop that turns a
    // multiple of a third is seamless (the three skulls are identical).
    int sk0 = a.boneIndex("skull0");
    auto orbit = [=](Pose& P, float t, float turns, float R, float h, float bob) {
        for (int i = 0; i < 3; i++) {
            float an = 2 * PI * (i / 3.f + turns * t);
            P.pos[sk0 + i] = {R * std::sin(an), h - 1.35f + bob * std::sin(3 * an), R * std::cos(an)};
            P.rot[sk0 + i] = {8.f * std::sin(3 * an + 1.f), an / DEG + 90.f, 10.f};
        }
    };
    // Stooped stance: leaning on the staff planted at her right, the left claw raised before her.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", -0.045f, -0.07f - crouch, 0);
        s.r("pelvis", 10, -12, -4);
        s.r("spine", 24 + breath, 8, 7);
        s.r("chest", 30 + breath * 1.5f, 10, -8);
        s.r("neck", 20, 0, 4);
        s.r("head", -30 - breath, -10, 7);
        foot(a, p, 1, {0.17f, 0.09f, -0.02f}, 14, 0, 8);
        foot(a, p, -1, {-0.16f, 0.09f, -0.12f}, -16, 0, 8);
        fistAt(a, p, 1, {0.4f, 1.18f - crouch * 0.5f, 0.34f}, normalize(v3(0.12f, 1, 0.14f)), normalize(v3(1, 0.3f, -0.5f)));
        s.t("staff", 0, 0, 0.02f + crouch * 0.5f);
        s.rs("arm", -1, -84 - breath * 3, 0, 14);
        s.rs("fore", -1, -58 + breath * 4);
        palm(a, p, -1, {0.25f, 0.1f, 1}, {0.f, 1.f, 0.25f});
        return p;
    };
    // idle: slow breathing, the skulls drift round her
    {
        Clip& c = a.clip("idle", 10, 8, true);
        c.keys = {{0.f, stance(0, 0)}, {0.5f, stance(0.012f, 1.f)}};
        c.fx = [=](float t, Pose& P) { orbit(P, t, 1.f / 3, 0.62f, 1.47f, 0.06f); };
    }
    // run: a stooped, scurrying glide; the staff carried low, skull first, like a lantern
    {
        Clip& c = a.clip("run", 12, 16, true);
        c.travel = {0, 0, 4.0f};
        Stride st;
        st.len = 0.22f;
        st.lift = 0.14f;
        st.ankle = 0.088f;
        st.width = 0.09f;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = std::cos(4 * PI * (t - 0.3f));
            s.t("root", 0, -0.06f + 0.035f * bob, 0);
            s.r("pelvis", 8, -7 * sw, 3 * std::sin(2 * PI * t));
            s.r("spine", 20 - 2 * bob, 3 * sw, 0);
            s.r("chest", 20 - 2 * bob, 9 * sw, 0);
            s.r("neck", 10, -6 * sw, 0);
            s.r("head", -34, -4 * sw, 0);
            robeLegs(a, p, t, st);
            v3 fp{0.28f, 0.98f + 0.03f * bob, 0.12f - 0.08f * sw};
            fistAt(a, p, 1, fp, normalize(v3(0.12f, 0.45f, 1.f)), normalize(v3(1, 0.3f, -0.3f)));
            s.t("staff", 0, 0, 0.3f);
            s.rs("arm", -1, -30 + 25 * sw, 8, 14);
            s.rs("fore", -1, -70 + 10 * sw);
            palm(a, p, -1, {0.2f, -1, 0.2f}, {0.f, 0.2f, 1});
            c.keys.push_back({t, p});
        }
        c.fx = [=](float t, Pose& P) { orbit(P, t, 2.f / 3, 0.6f, 1.4f, 0.05f); };
    }
    // attack: swings the staff up and back over her shoulder, then jabs the horned skull down at the
    // target; the soul bolt leaves its jaws at the release (0.45 s, the sim's attack point)
    {
        Clip& c = a.clip("attack", 17, 20, false, 9);
        Pose p0 = stance(0, 0);
        Pose wind = a.pose();
        {
            Sym s{a, wind};
            s.t("root", 0, -0.04f, -0.04f);
            s.r("pelvis", 4, 20, 0);
            s.r("spine", 8, 10, 0);
            s.r("chest", 6, 16, -4);
            s.r("neck", 12, -14, 0);
            s.r("head", -22, -16, 0);
            foot(a, wind, 1, {0.13f, 0.088f, -0.08f}, 24, 0, 6);
            foot(a, wind, -1, {-0.1f, 0.088f, 0.1f}, -10, 0, 6);
            fistAt(a, wind, 1, {0.3f, 1.42f, -0.12f}, normalize(v3(0.05f, 1.f, -0.55f)), normalize(v3(1, -0.3f, 0.3f)));
            s.t("staff", 0, 0, 0.05f);
            s.rs("arm", -1, -95, 0, 10);
            s.rs("fore", -1, -30);
            palm(a, wind, -1, {0.1f, 0, 1}, {0, 1, 0.2f});
            wind.glow = 1.4f;
        }
        Pose strike = a.pose();
        {
            Sym s{a, strike};
            s.t("root", 0, -0.06f, 0.06f);
            s.r("pelvis", 8, -14, 0);
            s.r("spine", 18, -8, 0);
            s.r("chest", 22, -14, 4);
            s.r("neck", 10, 8, 0);
            s.r("head", -26, 12, 0);
            foot(a, strike, 1, {0.12f, 0.1f, -0.1f}, 20, 14, 6);
            foot(a, strike, -1, {-0.1f, 0.088f, 0.15f}, -8, 0, 6);
            fistAt(a, strike, 1, {0.21f, 1.2f, 0.4f}, normalize(v3(-0.04f, 0.62f, 1.f)), normalize(v3(1, 0.3f, -0.2f)));
            s.t("staff", 0, 0, 0.14f);
            s.rs("arm", -1, 20, 0, 30);
            s.rs("fore", -1, -25);
            palm(a, strike, -1, {0.3f, -1, 0}, {0, 0.2f, -1});
            strike.glow = 2.6f;
        }
        Pose follow = strike;
        {
            Sym s{a, follow};
            s.t("root", 0, -0.065f, 0.07f);
            s.r("chest", 25, -16, 4);
            fistAt(a, follow, 1, {0.19f, 1.13f, 0.44f}, normalize(v3(-0.05f, 0.5f, 1.f)), normalize(v3(1, 0.3f, -0.2f)));
            s.t("staff", 0, 0, 0.14f);
            follow.glow = 1.6f;
        }
        c.keys = {{0.f, p0},
                  {4.5f / 16, wind, 0.6f},
                  {7.f / 16, wind, 1.f, 2.6f},
                  {8.5f / 16, strike, 0.f, 0.6f},
                  {10.5f / 16, follow, 0.8f},
                  {1.f, p0, 1.f}};
        c.fx = [=](float t, Pose& P) { orbit(P, t, 0.25f, 0.62f, 1.46f, 0.05f); };
    }
    // cast: she rises out of her stoop to her full height, staff and claw raised high while the skulls
    // climb and whirl; then she slams the staff down before her and thrusts the claw at the target
    // (Hex / Wraith Swarm) at the release, sinking back into her crouch.
    {
        Clip& c = a.clip("cast", 21, 20, false, 11);
        Pose p0 = stance(0, 0);
        Pose rise = a.pose();
        {
            Sym s{a, rise};
            s.t("root", 0, 0.0f, -0.03f);
            s.r("pelvis", -2, 4, 0);
            s.r("spine", -4, 2, 0);
            s.r("chest", -10, 4, 0);
            s.both("clav", 0, 0, 10);
            s.r("neck", -4, 0, 0);
            s.r("head", -14, 0, 0);
            foot(a, rise, 1, {0.12f, 0.1f, -0.02f}, 14, 10, 4);
            foot(a, rise, -1, {-0.11f, 0.1f, 0.02f}, -12, 10, 4);
            fistAt(a, rise, 1, {0.36f, 2.0f, -0.02f}, normalize(v3(0.1f, 1, 0.05f)), normalize(v3(1, 0.2f, 0.5f)));
            s.rs("arm", -1, -150, 0, 32);
            s.rs("fore", -1, -20);
            palm(a, rise, -1, {0.3f, 0.6f, 0.5f}, {-0.3f, 1, 0});
            rise.glow = 2.0f;
        }
        Pose slam = a.pose();
        {
            Sym s{a, slam};
            s.t("root", 0, -0.06f, 0.04f);
            s.r("pelvis", 8, -4, 0);
            s.r("spine", 20, -2, 0);
            s.r("chest", 22, -6, 0);
            s.r("neck", 12, 4, 0);
            s.r("head", -34, 6, 0);
            foot(a, slam, 1, {0.13f, 0.1f, -0.1f}, 16, 12, 6);
            foot(a, slam, -1, {-0.11f, 0.088f, 0.14f}, -8, 0, 6);
            // staff planted upright ahead of her, butt on the ground
            fistAt(a, slam, 1, {0.26f, 1.02f, 0.46f}, normalize(v3(0.06f, 1, -0.12f)), normalize(v3(1, 0.3f, -0.4f)));
            s.t("staff", 0, 0, 0.17f);
            s.rs("arm", -1, -88, 0, 8);
            s.rs("fore", -1, -6);
            palm(a, slam, -1, {0, 0.1f, 1}, {0.15f, 1, 0});
            slam.glow = 2.8f;
        }
        Pose hold = slam;
        {
            Sym s{a, hold};
            s.t("root", 0, -0.065f, 0.045f);
            s.r("chest", 24, -6, 0);
            hold.glow = 1.8f;
        }
        c.keys = {{0.f, p0},
                  {5.f / 20, rise, 0.6f},
                  {8.5f / 20, rise, 1.f, 2.6f},
                  {10.5f / 20, slam, 0.f, 0.6f},
                  {15.f / 20, hold, 1.f},
                  {1.f, p0, 0.7f}};
        c.fx = [=](float t, Pose& P) {
            float up = smoothstep(0.05f, 0.4f, t) * (1.f - smoothstep(0.55f, 0.95f, t));
            float burst = std::exp(-std::pow((t - 0.55f) / 0.08f, 2.f));  // flung outward at the release
            orbit(P, t, 1.f, 0.62f + 0.14f * up + 0.32f * burst, 1.47f + 0.45f * up, 0.05f);
        };
    }
    // death: struck, she reels; her knees give and she sinks into her robes, then pitches forward onto
    // her face, the staff flung out ahead of her; the skulls lose their flight and drop, the eyes go out.
    {
        Clip& c = a.clip("death", 14, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.02f, -0.06f);
            s.r("spine", 0, 6, 0);
            s.r("chest", -8, 10, 0);
            s.r("head", -40, 10, 0);
            s.rs("arm", -1, -30, 0, 50);
            s.rs("fore", -1, -30);
            hit.glow = 1.3f;
        }
        Pose sag = a.pose();
        {
            Sym s{a, sag};
            s.t("root", 0, -0.22f, 0.04f);
            s.r("pelvis", 8, 6, 0);
            s.r("spine", 28, 4, 0);
            s.r("chest", 28, 4, -4);
            s.r("neck", 18, 0, 0);
            s.r("head", 4, 0, -10);
            foot(a, sag, 1, {0.12f, 0.088f, -0.06f}, 6, 0, 10);
            foot(a, sag, -1, {-0.12f, 0.088f, -0.02f}, -10, 0, 10);
            fistAt(a, sag, 1, {0.4f, 0.72f, 0.3f}, normalize(v3(0.45f, 1, 0.3f)), normalize(v3(1, 0.3f, -0.4f)));
            s.t("staff", 0, 0, 0.42f);
            s.rs("arm", -1, 4, 0, 14);
            s.rs("fore", -1, -20);
            sag.glow = 0.9f;
        }
        // face down: the body pose is built, then the staff hand goes on the ground ahead of her,
        // relative to where the body ended up
        auto lying = [&](Pose& p, float lift, float pitch) {
            Sym s{a, p};
            s.t("root", -0.12f, lift, -0.95f);
            s.r("root", pitch, -12, 0);
            s.r("pelvis", -4, 0, 0);
            s.r("spine", 4, 0, 4);
            s.r("chest", 4, 0, 4);
            s.r("neck", -8, 0, 0);
            s.r("head", -16, 55, 0);
            s.rs("thigh", 1, -4, 0, 6);
            s.rs("shin", 1, 26);
            s.rs("thigh", -1, -10, 0, 2);
            s.rs("shin", -1, 34);
            s.rs("foot", 1, 40);
            s.rs("foot", -1, 34);
            s.rs("arm", -1, -40, 0, 30);
            s.rs("fore", -1, -30);
        };
        Pose down = a.pose();
        lying(down, 0.1f, 86);
        v3 gripAt, gripDir, clawAt;
        {
            const Xf R = fk(a, down, a.boneIndex("root"));
            v3 fwd = R.r * v3(0, 1, 0), right = R.r * v3(1, 0, 0);
            fwd.y = 0;
            right.y = 0;
            fwd = normalize(fwd);
            right = normalize(right);
            // the staff lies along her right side, the skull just beyond her head
            v3 sh = fk(a, down, a.boneIndex("arm_r")).t;
            v3 at = sh + fwd * 0.25f + right * 0.22f;
            at.y = 0.06f;
            v3 dir = normalize(fwd - right * 0.12f + v3(0, 0.03f, 0));
            fistAt(a, down, 1, at, dir, v3(0, 1, 0));
            // the left claw splayed on the ground by her head
            v3 shl = fk(a, down, a.boneIndex("arm_l")).t;
            v3 cl = shl + fwd * 0.12f - right * 0.24f;
            cl.y = 0.1f;
            ik(a, down, "arm_l", "fore_l", "hand_l", cl, -1, v3(0, 1, 0));
            palm(a, down, -1, {0, -1, 0}, fwd - right * 0.3f);
            // the grips relative to the body, reused in the topple so they fall rigidly with her
            gripAt = transpose(R.r) * (at - sh);
            gripDir = transpose(R.r) * dir;
            clawAt = transpose(R.r) * (cl - shl);
            down.glow = 0.15f;
        }
        Pose topple = a.pose();
        {
            lying(topple, 0.02f, 48);
            Sym s{a, topple};
            s.r("pelvis", 14, 0, 0);
            s.rs("thigh", 1, -40, 0, 6);
            s.rs("shin", 1, 60);
            s.rs("thigh", -1, -46, 0, 2);
            s.rs("shin", -1, 70);
            s.r("head", -30, 30, 0);
            const Xf R = fk(a, topple, a.boneIndex("root"));
            v3 sh = fk(a, topple, a.boneIndex("arm_r")).t;
            fistAt(a, topple, 1, sh + R.r * gripAt, normalize(R.r * gripDir), v3(0, 1, 0));
            v3 shl = fk(a, topple, a.boneIndex("arm_l")).t;
            ik(a, topple, "arm_l", "fore_l", "hand_l", shl + R.r * clawAt, -1, v3(0, 1, 0));
            topple.glow = 0.5f;
        }
        Pose settle = down;  // a small bounce: only the root moves, so the hand IK cannot flip between keys
        settle.pos[a.boneIndex("root")].y += 0.025f;
        settle.rot[a.boneIndex("root")].x -= 3;
        c.keys = {{0.f, p0},
                  {1.5f / 13, hit, 0.3f},
                  {4.5f / 13, sag, 0.3f, 1.2f},
                  {7.f / 13, topple, 0.1f, 1.6f},
                  {8.5f / 13, down, 0.f, 1.f},
                  {10.f / 13, settle, 0.5f},
                  {1.f, down, 1.f}};
        // the skulls: still circling, they slow, then drop and roll to rest on the ground around her
        const v3 rest[3] = {{0.78f, 0.1f, 0.05f}, {-0.7f, 0.1f, -0.35f}, {-0.56f, 0.1f, 1.0f}};
        c.fx = [=, &a](float t, Pose& P) {
            for (int i = 0; i < 3; i++) {
                float spin = 0.25f * (1.f - std::pow(1.f - std::min(t / 0.5f, 1.f), 2.f));
                float an = 2 * PI * (i / 3.f + spin);
                v3 orb{0.56f * std::sin(an), 1.44f, 0.56f * std::cos(an)};
                float fall = smoothstep(0.18f + 0.05f * i, 0.6f + 0.05f * i, t);
                Xf w;
                w.t = orb + (rest[i] - orb) * fall;
                w.t.y = mixf(1.44f, rest[i].y, fall * fall) + 0.08f * std::sin(PI * sat((fall - 0.8f) / 0.2f));
                w.r = euler(v3(mixf(0.f, 15.f, fall), an / DEG + 90.f + 60.f * fall, mixf(10.f, 80.f - 60.f * i, fall)));
                place(a, P, "skull" + std::to_string(i), w);
            }
        };
    }
}
FORGE_ASSET("hero8", build);
