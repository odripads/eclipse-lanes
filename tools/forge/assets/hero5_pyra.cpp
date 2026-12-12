// hero5 - Pyra, the Ember Witch. A witch in a huge wide-brimmed hat with a floppy, spring-driven tip;
// hair of living flame spills from under the brim; a charcoal corset over a crimson robe whose jagged
// hem burns with painted flames; bare arms with glowing ember tattoos; a charred staff whose claw head
// cages an ember, and a burning orb floating over her open left palm.
// Palette: crimson, burnt orange, charcoal, yellow-white flame core.
// Team accent: the hat band and the waist sash with its tails. The hat is on its own bone (it flies
// off in the death clip).
#include "kit_casters.h"
using namespace kit;
using namespace casters;

namespace {
struct Mats {
    int crimson, charcoal, orange, ember, core, flame, tip, hat, brass, team, skin, face, tattoo, eye, iris, mouth, wood, stocking;
};
constexpr float HS = 1.12f;  // head scale

// ------------------------------------------------------------------ flames
// A flame lock: a wavy tapered tongue from a to b, radius r at the root; t (0 root .. 1 tip) is returned.
float lock(v3 p, v3 a, v3 b, float r, float wave, float phase, float* t) {
    v3 ab = b - a;
    float L = length(ab);
    v3 d = ab / L;
    float h = sat(dot(p - a, d) / L);
    v3 side = normalize(cross(d, v3(0, 0, 1)) + v3(1e-4f, 0, 0));
    v3 c = a + ab * h + side * (wave * std::sin(h * 7.f + phase) * h);
    if (t) *t = h;
    float rr = r * (1.f - 0.92f * std::pow(h, 0.9f));
    return (length(p - c) - rr) * 0.8f;
}
int flameMat(float t, const Mats& m, v3 p = v3(0.f)) {
    t += 0.14f * fbm(p * 38.f, 2, 17u);
    return t < 0.28f ? m.core : t < 0.7f ? m.flame : m.tip;
}

// The painted fire on the robe: tongues rising from the jagged hem. Returns a level in [0, 1+] at
// (angle, height above the hem): < 0.2 white-hot, < 0.5 ember, < 1 burnt orange, else the cloth.
float fireLevel(float ang, float above) {
    const int N = 22;
    float best = 1e9f;
    float s = (ang + PI) / (2 * PI) * N;
    int k0 = (int)std::floor(s);
    for (int k = k0 - 1; k <= k0 + 1; k++) {
        int kk = ((k % N) + N) % N;
        uint32_t h = hash32(kk * 7919u + 3u);
        float H = 0.09f + 0.2f * hashf(h);
        float w = 0.55f + 0.35f * hashf(hash32(h ^ 5u));
        float lean = (hashf(hash32(h ^ 9u)) - 0.5f) * 1.4f;
        float c = k + 0.5f + lean * std::pow(sat(above / H), 1.5f) * 0.6f;
        float dx = std::fabs(s - c) / w;
        float lvl = above / (H * std::max(0.f, 1.f - dx * dx) + 1e-4f);
        best = std::min(best, lvl);
    }
    return best;
}

// ------------------------------------------------------------------ head (head space)
D headRaw(v3 p, const Mats& m) {
    D d = face(p, {m.face, m.eye, m.mouth, m.ember}, 0.9f, 0.95f);
    v3 q = mirrorX(p);
    // amber irises glinting in dark-lined eyes
    d = U(d, ellipsoid(q - v3(0.032f, 0.093f, 0.093f), {0.0072f, 0.0075f, 0.006f}), m.iris);
    // a skull cap of flame-hair under the hat
    float cap = ellipsoid(p - v3(0, 0.118f, -0.012f), {0.097f, 0.1f, 0.104f});
    float faceCut = std::max(0.03f - p.z, p.y - (0.13f + 0.2f * std::fabs(p.x)));
    cap = std::max(cap, -faceCut);
    D r = U(d, cap, m.flame);
    // locks framing the face and spilling out at the sides to the shoulders, tips flicking out like flames
    float t;
    struct L { v3 a, b; float r, w, ph; };
    const L ls[6] = {{{0.07f, 0.13f, 0.045f}, {0.118f, -0.01f, 0.06f}, 0.03f, 0.012f, 0.5f},
                     {{0.08f, 0.13f, -0.005f}, {0.175f, -0.07f, 0.0f}, 0.04f, 0.02f, 2.f},
                     {{0.07f, 0.13f, -0.06f}, {0.16f, -0.12f, -0.09f}, 0.045f, 0.022f, 3.4f},
                     {{0.09f, 0.1f, 0.02f}, {0.2f, 0.02f, 0.02f}, 0.026f, 0.01f, 1.2f},
                     {{0.03f, 0.165f, 0.08f}, {0.07f, 0.11f, 0.105f}, 0.022f, 0.006f, 1.f},
                     {{0.005f, 0.17f, 0.085f}, {-0.025f, 0.12f, 0.11f}, 0.018f, 0.005f, 4.f}};
    D H{1e9f, m.flame};
    for (const L& l : ls) {
        float dl = lock(q, l.a, l.b, l.r, l.w, l.ph, &t);
        if (dl < H.d) H = {dl, flameMat(t, m, p)};
    }
    r = U(r, H);
    return r;
}
D head(v3 p, const Mats& m) {
    D d = headRaw(p / HS, m);
    d.d *= HS;
    return d;
}
// The flame mane down her back (hair bone space: hangs -Y, +Z is away from the head).
D mane(v3 p, const Mats& m) {
    float t;
    D r{ellipsoid(p - v3(0, -0.035f, 0.0f), {0.12f, 0.08f, 0.06f}), m.flame};
    const int N = 7;
    for (int i = 0; i < N; i++) {
        float u = i / (N - 1.f) * 2.f - 1.f;  // -1 .. 1 across the back
        float len = 0.46f - 0.14f * u * u + 0.03f * std::sin(i * 2.3f);
        v3 a{u * 0.08f, -0.02f, 0.01f};
        v3 b{u * 0.19f, -len, -0.05f - 0.04f * (i & 1)};
        float l = lock(p, a, b, 0.05f - 0.01f * std::fabs(u), 0.028f, i * 1.7f, &t);
        // the tips flick back and out like flame tongues
        v3 tipA = b + v3(0, 0.07f, 0), tipB = b + v3(u * 0.05f, 0.03f, -0.07f);
        float tip = rcone(p, tipA, tipB, 0.012f, 0.003f);
        l = smin(l, tip, 0.02f);
        if (l < r.d) r = {std::min(r.d, l), flameMat(t * 0.85f + 0.15f, m, p)};
    }
    // thin wisps flicking off the mane
    for (int i = 0; i < 5; i++) {
        float u = i / 4.f * 2.f - 1.f;
        v3 a{u * 0.1f, -0.06f, -0.03f}, b{u * 0.27f, -0.28f - 0.06f * (i & 1), -0.13f};
        float l = lock(p, a, b, 0.022f, 0.02f, i * 2.9f + 1.f, &t);
        if (l < r.d) r = {l, flameMat(t * 0.7f + 0.3f, m, p)};
    }
    return r;
}

// ------------------------------------------------------------------ hat (hat bone space, brim at y = 0)
Hat hatDef() {
    Hat H;
    H.y = 0;
    H.R = 0.34f;
    H.th = 0.0085f;
    H.droop = 0.055f;
    H.wave = 0.035f;
    H.tilt = -9;
    H.crownR = 0.128f;
    H.crownH = 0.25f;
    H.crownR1 = 0.05f;
    H.bend = 0.085f;
    H.lip = 0.0075f;
    return H;
}
D hat(v3 p, const Mats& m) {
    Hat H = hatDef();
    bool under;
    float rim;
    float brim = hatBrim(p, H, &under, &rim);
    D d{brim, under ? m.crimson : m.hat};
    v3 q = hatSpace(p, H);
    if (!under) {
        // embers scattered on the brim, and a scorched rim
        float a = std::atan2(q.x, q.z), r = length(v2(q.x, q.z));
        int e = specks(a * 0.3f, r, 21u, 0.05f, 0.35f, 0.f, 0.0045f);
        if (e && r > 0.16f) d.m = m.ember;
        if (rim < 0.012f) d.m = m.charcoal;
    }
    float crown = hatCrown(p, H);
    D c{crown, m.hat};
    // a stitched patch on the crown's left side
    if (q.y > 0.09f && q.y < 0.16f && q.x < -0.02f && std::fabs(q.z + 0.01f) < 0.045f) {
        c.m = m.charcoal;
        float st = std::fabs(std::fmod(q.y * 60.f + 10.f, 1.f) - 0.5f);
        if ((std::fabs(q.z + 0.01f) > 0.038f || q.y < 0.097f || q.y > 0.153f) && st < 0.25f) c.m = m.orange;
    }
    d = U(d, c);
    // brass buckle with an ember gem on the band, at the front
    v3 b = q - v3(0, 0.03f, H.crownR + 0.006f);
    float buckle = std::max(rbox(b, {0.032f, 0.026f, 0.008f}, 0.004f), -rbox(b, {0.02f, 0.014f, 0.02f}, 0.003f));
    d = U(d, buckle, m.brass);
    d = U(d, ellipsoid(b - v3(0, 0, 0.002f), {0.011f, 0.011f, 0.008f}), m.ember);
    return d;
}
D hatBand(v3 p, const Mats& m) {
    Hat H = hatDef();
    v3 q = hatSpace(p, H);
    float crown = hatCrown(p, H) - 0.005f;
    return {std::max(crown, std::fabs(q.y - 0.03f) - 0.028f), m.team};
}
// Floppy tip (tip bone space: continues the crown along +Y, curls back and droops).
D hatTip(v3 p, const Mats& m) {
    float a = rcone(p, {0, -0.03f, 0}, {0, 0.08f, -0.012f}, 0.052f, 0.038f);
    a = smin(a, rcone(p, {0, 0.08f, -0.012f}, {0, 0.14f, -0.06f}, 0.038f, 0.024f), 0.02f);
    a = smin(a, rcone(p, {0, 0.14f, -0.06f}, {0, 0.155f, -0.13f}, 0.024f, 0.012f), 0.015f);
    a = smin(a, rcone(p, {0, 0.155f, -0.13f}, {0.01f, 0.12f, -0.18f}, 0.012f, 0.004f), 0.01f);
    D d{a, m.hat};
    // a little ember charm dangling from the tip
    d = U(d, sphere(p - v3(0.012f, 0.1f, -0.19f), 0.014f), m.ember);
    return d;
}

// ------------------------------------------------------------------ torso
D yoke(v3 p, const Mats& m) {  // pelvis space: short crimson over-wrap with a flame-cut edge
    float ang = std::atan2(p.x, p.z);
    float r = 0.128f + 0.08f * smoothstep(0.13f, -0.1f, p.y);
    float e = length(v2(p.x, (p.z + 0.005f) / 0.86f)) - r;
    float fs = ang * 10.f / (2 * PI) + 10.f;
    float frac = fs - std::floor(fs);
    float edge = -0.1f + 0.045f * std::pow(frac < 0.6f ? (0.6f - frac) / 0.6f : (frac - 0.6f) / 0.4f, 1.4f);
    float d = std::max(e, std::max(p.y - 0.13f, edge - p.y));
    D o{d * 0.85f, m.crimson};
    if (p.y - edge < 0.022f) o.m = m.orange;
    return o;
}
D sashBand(v3 p, const Mats& m) {
    float band = std::max(length(v2(p.x, (p.z + 0.005f) / 0.86f)) - 0.142f, std::fabs(p.y - 0.1f) - 0.03f);
    float knot = ellipsoid(p - v3(-0.125f, 0.095f, 0.06f), {0.04f, 0.035f, 0.035f});
    return {std::min(band * 0.85f, knot), m.team};
}
// sash tails (sash bone space, hang -Y)
D sashTails(v3 p, const Mats& m) {
    float d = 1e9f;
    for (int i = 0; i < 2; i++) {
        float x0 = i ? 0.018f : -0.012f, ang = i ? 9.f : -6.f, L = i ? 0.42f : 0.36f;
        v3 q = rot(p - v3(x0, 0, 0), v3(0, 0, ang));
        float fork = std::fabs(q.x) * 0.9f + q.y + L - 0.03f;  // a forked (V-cut) end
        float tl = std::max(rbox(q - v3(0, -L * 0.5f, 0), {0.026f, L * 0.5f, 0.006f}, 0.004f), -fork);
        d = std::min(d, tl);
    }
    return {d, m.team};
}
D abdomen(v3 p, const Mats& m) {
    float e = ellipsoid(p - v3(0, 0.08f, 0.01f), {0.126f, 0.14f, 0.104f});
    float sa = std::atan2(p.x, p.z) * 12.f / (2 * PI);
    e -= 0.0026f * smoothstep(0.14f, 0.f, std::fabs(sa - std::round(sa)));  // boning seams
    D d{e, m.charcoal};
    if (p.z > 0.04f && std::fabs(p.x) < 0.03f) {  // orange lacing
        float k = std::fabs(std::fmod(p.y * 40.f + 50.f + std::fabs(p.x) * 40.f, 1.f) - 0.5f);
        if (k < 0.16f) d.m = m.orange;
    }
    return d;
}
D bodice(v3 p, const Mats& m) {
    float e = ellipsoid(p - v3(0, 0.07f, 0.0f), {0.15f, 0.17f, 0.106f});
    v3 q = mirrorX(p);
    e = smin(e, rcone(q, {0.03f, 0.215f, -0.02f}, {0.165f, 0.185f, -0.01f}, 0.048f, 0.044f), 0.05f);  // shoulder line
    float ax = std::fabs(p.x);
    float neck = 0.08f + 0.028f * smoothstep(0.0f, 0.045f, ax) - 0.035f * smoothstep(0.075f, 0.15f, ax);
    D d{e, m.skin};
    float cor = ellipsoid(p - v3(0, 0.03f, 0.008f), {0.156f, 0.158f, 0.12f});
    float a = std::atan2(p.x, p.z);
    if (p.y < neck) {
        // raised boning seams down the corset
        float sa = a * 12.f / (2 * PI);
        cor -= 0.0026f * smoothstep(0.14f, 0.f, std::fabs(sa - std::round(sa))) * smoothstep(neck - 0.012f, neck - 0.03f, p.y);
        d.d = cor;
        d.m = m.charcoal;
        if (p.y > neck - 0.016f) d.m = m.crimson;  // crimson trim along the neckline
        if (p.z > 0.04f && ax < 0.03f && p.y < neck - 0.02f) {
            float k = std::fabs(std::fmod(p.y * 40.f + 50.f + ax * 40.f, 1.f) - 0.5f);
            if (k < 0.16f) d.m = m.orange;
        }
    }
    // a scalloped crimson ruffle along the top edge
    float fr = std::max(std::fabs(cor - 0.004f) - 0.0032f,
                        std::fabs(p.y - neck + 0.002f - 0.0045f * std::fabs(std::sin(a * 16.f))) - 0.0075f);
    d = U(d, fr, m.crimson);
    return d;
}
D neckPart(v3 p, const Mats& m) {
    D d{rcone(p, {0, -0.05f, 0.0f}, {0, 0.1f, 0.012f}, 0.047f, 0.041f), m.skin};
    // choker with an ember gem
    float ch = std::max(length(v2(p.x, p.z - 0.004f)) - 0.05f, std::fabs(p.y - 0.02f) - 0.011f);
    d = U(d, ch, m.charcoal);
    d = U(d, ellipsoid(p - v3(0, 0.005f, 0.05f), {0.014f, 0.018f, 0.01f}), m.ember);
    return d;
}

// ------------------------------------------------------------------ arms (right side)
bool tattoo(v3 p, float y0, float y1) {
    if (p.y > y0 || p.y < y1 || p.x < -0.01f) return false;
    float a = std::atan2(p.z, p.x);
    float f1 = std::sin(a * 2.f + p.y * 42.f), f2 = std::sin(-a * 2.f + p.y * 30.f + 1.3f);
    return std::fabs(f1) < 0.15f || (std::fabs(f2) < 0.12f && p.y < (y0 + y1) * 0.5f);
}
D upperArm(v3 p, const Mats& m) {
    float d = rcone(p, {0, -0.01f, 0}, {0, -0.27f, 0}, 0.046f, 0.04f);
    d = smin(d, ellipsoid(p - v3(0.006f, -0.05f, 0), {0.05f, 0.065f, 0.046f}), 0.03f);
    D r{d, m.skin};
    if (tattoo(p, -0.06f, -0.24f)) r.m = m.tattoo;
    // a charcoal arm band above the elbow
    float band = std::max(length(v2(p.x, p.z)) - 0.047f, std::fabs(p.y + 0.2f) - 0.012f);
    r = U(r, band, m.charcoal);
    return r;
}
D forearm(v3 p, const Mats& m, bool left) {
    float d = rcone(p, {0, 0, 0}, {0, -0.24f, 0}, 0.041f, 0.032f);
    D r{d, m.skin};
    if (tattoo(p, -0.03f, -0.15f)) r.m = m.tattoo;
    // leather cuff with brass studs
    float cuff = rcone(p, {0, -0.16f, 0}, {0, -0.245f, 0}, 0.041f, 0.039f);
    cuff = std::max(cuff, -(p.y + 0.155f));
    r = U(r, cuff, m.charcoal);
    float a = std::atan2(p.z, p.x);
    float sa = a - (PI / 3.f) * std::round(a / (PI / 3.f));
    float rr = length(v2(p.x, p.z));
    r = U(r, length(v3(rr - 0.042f, p.y + 0.2f, sa * 0.042f)) - 0.007f, m.brass);
    if (left)  // loose brass bangles above the cuff
        for (int i = 0; i < 3; i++) {
            float y = -0.128f + 0.022f * i, rad = 0.043f + 0.003f * i;
            r = U(r, length(v2(rr - rad, (p.y - y) * 1.3f)) - 0.0045f, i == 1 ? m.ember : m.brass);
        }
    return r;
}

// ------------------------------------------------------------------ legs
D shinPart(v3 p, const Mats& m) { return {rcone(p, {0, -0.2f, 0}, {0, -0.4f, 0}, 0.042f, 0.035f), m.stocking}; }
D boot(v3 p, const Mats& m) {
    D d{slipper(p, 1.6f), m.charcoal};
    if (p.y > 0.03f && p.y < 0.05f) d.m = m.crimson;
    d = U(d, rbox(p - v3(0, -0.035f, 0.09f), {0.034f, 0.012f, 0.012f}, 0.004f) + 0.0f, m.brass);
    for (int i = 0; i < 2; i++) {  // ankle straps
        float y = 0.0f + 0.03f * i;
        float st = std::max(length(v2(p.x, (p.z + 0.004f) * 0.95f)) - 0.05f, std::fabs(p.y - y) - 0.007f);
        d = U(d, st, m.charcoal);
    }
    return d;
}

// ------------------------------------------------------------------ staff (staff space: +Y up the shaft, fist at 0)
D staff(v3 p, const Mats& m) {
    float sh = shaft(p, -0.95f, 0.47f, 0.019f, 0.023f, 0.007f, 4.1f);
    D d{sh, m.wood};
    // glowing cracks in the charred wood
    Cell v = voronoi(v3(p.x * 30.f, p.y * 14.f, p.z * 30.f), 41u);
    float hot = smoothstep(-0.5f, 0.35f, p.y);  // the cracks glow up the shaft toward the head
    if (v.f2 - v.f1 < 0.055f * hot - 0.008f && sh > -0.004f) d.m = m.ember;
    d = U(d, wrap(p, -0.12f, 0.12f, 0.022f), m.charcoal);
    d = U(d, band(p, 0.44f, 0.03f, 0.012f), m.brass);
    // three claw prongs twisting up and curling in over the ember
    for (int i = 0; i < 3; i++) {
        float a0 = i * 2.094f;
        v3 prev{0, 0.43f, 0};
        float rp = 0.021f;
        for (int k = 1; k <= 5; k++) {
            float u = k / 5.f;
            float ang = a0 + u * 1.3f;
            float rad = 0.075f * std::sin(u * 2.7f) + 0.01f;
            v3 cur{rad * std::cos(ang), 0.43f + 0.3f * u, rad * std::sin(ang)};
            float rn = 0.021f * (1.f - 0.72f * u) + 0.004f;
            d = U(d, rcone(p, prev, cur, rp, rn), m.wood);
            prev = cur;
            rp = rn;
        }
    }
    // the caged ember
    float em = crystal(p - v3(0, 0.55f, 0), 0.04f, 0.075f, 0.05f, 0.04f);
    d = U(d, em, m.core);
    d = U(d, sphere(p - v3(0, 0.59f, 0), 0.052f) + 0.012f * fbm(p * 60.f, 2, 3u), m.flame);
    return d;
}

// ------------------------------------------------------------------ fire orb (orb bone space, centre at 0)
D orb(v3 p, const Mats& m) {
    float a = std::atan2(p.z, p.x);
    float up = sat((p.y + 0.01f) / 0.09f);
    float tongues = 0.035f * up * (0.55f + 0.45f * std::sin(a * 5.f + p.y * 30.f));
    float d = length(p - v3(0, 0.005f, 0)) - 0.058f - tongues + 0.006f * fbm(p * 40.f, 2, 11u);
    d = std::max(d, p.y - 0.12f);
    D r{d * 0.75f, p.y < -0.015f ? m.core : (p.y < 0.045f ? m.flame : m.tip)};
    return r;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 48;
    a.anchor = {96, 128};
    a.worldHeight = 82;
    a.lineDepth = 0.07f;
    a.modelHeight = 2.12f;
    a.triBudget = 8600;
    a.meshVoxel = 0.002f;
    a.aoRadius = 0.13f;
    a.texSize = 1024;
    a.teamColor = rgb(0x2f55b8);

    Mats m;
    m.crimson = a.mat(robe(rgb(0x8e1c22), rgb(0x561014)));
    Material ch = robe(rgb(0x2c2427), rgb(0x1a1416));
    ch.edge = 0.25f;
    m.charcoal = a.mat(ch);
    m.orange = a.mat(robe(rgb(0xb4501c), rgb(0x8a3412)));
    m.ember = a.mat(glow(rgb(0xff7a22), 1.5f, 0.7f, true));
    m.core = a.mat(glow(rgb(0xffe6a0), 2.1f, 1.0f, true));
    m.flame = a.mat(glow(rgb(0xff8a2a), 1.3f, 0.8f, true));
    m.tip = a.mat(glow(rgb(0xd8361c), 1.0f, 0.5f, true));
    Material ht = robe(rgb(0x2a1e2a), rgb(0x18101a));
    ht.top = rgb(0x4a3240);
    ht.topAmt = 0.3f;
    m.hat = a.mat(ht);
    m.brass = a.mat(gold(rgb(0xb8843a)));
    Material tm = robe(rgb(0xdedede), rgb(0xa4a4a4));
    tm.grain = 0.025f;
    tm.vary = 0.35f;
    tm.team = true;
    m.team = a.mat(tm);
    Material sk0 = skinTone(rgb(0xf6c8a6), rgb(0xe0a888));
    sk0.emit = rgb(0xff9a6a);
    sk0.emitPower = 0.35f;
    m.skin = a.mat(sk0);
    Material fc = skinTone(rgb(0xf4c6a2), rgb(0xe0a684));
    fc.emit = rgb(0xffb48a);  // lit warm from below by her own fire: keeps the face readable under the brim
    fc.emitPower = 0.65f;
    m.face = a.mat(fc);
    m.tattoo = a.mat(glow(rgb(0xff8a30), 0.9f, 0.4f, true));
    m.eye = a.mat(flat(rgb(0x2a1410)));
    m.iris = a.mat(glow(rgb(0xffb040), 1.4f, 0.4f, false));
    m.mouth = a.mat(flat(rgb(0x6a1a1e)));
    Material wd = leather(rgb(0x2e2420));
    wd.edge = 0.35f;
    m.wood = a.mat(wd);
    m.stocking = a.mat(cloth(rgb(0x231b1f)));

    Body b;
    b.hip = 0.96f;
    b.spine = 0.13f;
    b.chest = 0.2f;
    b.neck = 0.24f;
    b.head = 0.085f;
    b.clavX = 0.065f;
    b.clavY = 0.19f;
    b.shoulder = 0.115f;
    b.upper = 0.28f;
    b.fore = 0.25f;
    b.hipX = 0.09f;
    b.hipY = -0.05f;
    b.thigh = 0.415f;
    b.shin = 0.41f;
    b.armOut = 10;
    humanoid(a, b);
    Hat H = hatDef();
    a.bone("hat", "head", {0, 0.168f * HS, 0.004f});
    v3 tipAt = euler(v3(H.tilt, 0, 0)) * crownAxis(H.crownH, H);
    float tipPitch = H.tilt - std::atan2(2.f * H.bend, H.crownH) / DEG;
    int tip = a.bone("hat_tip", "hat", tipAt, {tipPitch, 0, 0});
    {
        Bone& t = a.bones[tip];
        t.dyn = true;
        t.tip = {0, 0.17f, -0.12f};
        t.stiff = 60;
        t.damp = 4;
        t.grav = 6;
        t.drag = 1.5f;
        t.maxAngle = 40;
    }
    int hair = a.bone("hair", "head", {0, 0.1f * HS, -0.085f * HS}, {22, 0, 0});
    {
        Bone& h = a.bones[hair];
        h.dyn = true;
        h.tip = {0, -0.45f, -0.06f};
        h.stiff = 55;
        h.damp = 5;
        h.grav = 5;
        h.drag = 1.6f;
        h.maxAngle = 45;
    }
    int sash = a.bone("sash", "pelvis", {-0.135f, 0.07f, 0.065f}, {0, -30, 0});
    {
        Bone& s = a.bones[sash];
        s.dyn = true;
        s.tip = {0, -0.4f, 0};
        s.stiff = 50;
        s.damp = 5;
        s.grav = 4;
        s.drag = 1.8f;
        s.maxAngle = 55;
    }
    a.bone("staff", "hand_r", {0, -FIST, 0}, {90, 0, 0});
    a.bone("orb", "hand_l", {0.105f, -0.065f, 0.01f});

    // ---- parts
    const float K = 0.035f;
    a.part("yoke", "pelvis", {-0.23f, -0.12f, -0.21f}, {0.23f, 0.15f, 0.2f}, [=](v3 p) { return yoke(p, m); }, 1);
    a.part("sash", "pelvis", {-0.18f, 0.05f, -0.15f}, {0.18f, 0.15f, 0.17f}, [=](v3 p) { return sashBand(p, m); }, 1).team = true;
    a.part("sash_tails", "sash", {-0.11f, -0.49f, -0.03f}, {0.12f, 0.03f, 0.03f}, [=](v3 p) { return sashTails(p, m); }, 1).team =
        true;
    a.part("abdomen", "spine", {-0.15f, -0.08f, -0.12f}, {0.15f, 0.24f, 0.14f}, [=](v3 p) { return abdomen(p, m); }, 0, K);
    a.part("bodice", "chest", {-0.23f, -0.14f, -0.13f}, {0.23f, 0.29f, 0.14f}, [=](v3 p) { return bodice(p, m); }, 0, K);
    a.part("neck", "neck", {-0.07f, -0.11f, -0.07f}, {0.07f, 0.16f, 0.08f}, [=](v3 p) { return neckPart(p, m); }, 0, 0.02f);
    a.part("head", "head", {-0.28f, -0.21f, -0.2f}, {0.28f, 0.27f, 0.17f}, [=](v3 p) { return head(p, m); }, 0, 0.01f);
    a.part("mane", "hair", {-0.28f, -0.56f, -0.25f}, {0.28f, 0.08f, 0.1f}, [=](v3 p) { return mane(p, m); }, 1);
    a.part("hat", "hat", {-0.38f, -0.11f, -0.38f}, {0.38f, 0.28f, 0.38f}, [=](v3 p) { return hat(p, m); }, 1);
    a.part("hat_band", "hat", {-0.15f, -0.03f, -0.15f}, {0.15f, 0.08f, 0.15f}, [=](v3 p) { return hatBand(p, m); }, 1).team = true;
    a.part("hat_tip", "hat_tip", {-0.07f, -0.1f, -0.23f}, {0.07f, 0.21f, 0.07f}, [=](v3 p) { return hatTip(p, m); }, 1);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("upperarm" + x, "arm" + x, {-0.08f, -0.33f, -0.08f}, {0.08f, 0.07f, 0.08f}, [=](v3 p) { return upperArm(mir(p), m); },
               0, 0.03f);
        a.part("forearm" + x, "fore" + x, {-0.07f, -0.3f, -0.07f}, {0.07f, 0.06f, 0.07f}, [=](v3 p) { return forearm(mir(p), m, s < 0); },
               0, 0.02f);
        if (s > 0)
            a.part("hand_r", "hand_r", {-0.05f, -0.13f, -0.06f}, {0.06f, 0.02f, 0.08f}, [=](v3 p) { return D{fist(p), m.skin}; },
                   1);
        else
            a.part("hand_l", "hand_l", {-0.07f, -0.18f, -0.06f}, {0.07f, 0.02f, 0.1f},
                   [=](v3 p) { return D{openHand(mir(p), 0.25f, 9.f), m.skin}; }, 1);
        a.part("shin" + x, "shin" + x, {-0.06f, -0.46f, -0.06f}, {0.06f, -0.15f, 0.06f}, [=](v3 p) { return shinPart(p, m); }, 0,
               0.02f);
        a.part("foot" + x, "foot" + x, {-0.06f, -0.1f, -0.08f}, {0.06f, 0.12f, 0.25f}, [=](v3 p) { return boot(p, m); }, 0,
               0.02f);
    }
    a.part("staff", "staff", {-0.1f, -0.98f, -0.1f}, {0.1f, 0.78f, 0.1f}, [=](v3 p) { return staff(p, m); }, 2).voxel = 0.003f;
    a.part("orb", "orb", {-0.1f, -0.08f, -0.1f}, {0.1f, 0.14f, 0.1f}, [=](v3 p) { return orb(p, m); }, 2).voxel = 0.003f;

    // robe skirt: six spring panels, a jagged flame-cut hem with painted fire licking up from it
    Flare sk;
    sk.name = "skirt";
    sk.parent = "pelvis";
    sk.c = {0, -0.05f, -0.005f};
    sk.len = 0.83f;
    sk.r0 = 0.165f;
    sk.r1 = 0.37f;
    sk.depth = 0.86f;
    sk.flare = 1.1f;
    sk.folds = 22;
    sk.half = 47;  // wide overlaps: the stamp in the cast must not open gaps between the panels
    sk.foldAmp = 0.019f;
    sk.stiff = 95;
    sk.damp = 10;
    sk.drag = 1.1f;
    sk.maxAngle = 40;
    sk.hemRise = [](float ang) {
        float s = (ang + PI) / (2 * PI) * 15.f;
        float k = std::floor(s), f = s - k;
        float A = 0.045f + 0.06f * hashf(hash32((uint32_t)k * 31u + 7u));
        return A * std::pow(f < 0.62f ? (0.62f - f) / 0.62f : (f - 0.62f) / 0.38f, 1.3f);
    };
    sk.outer = m.crimson;
    sk.lining = m.charcoal;
    sk.hem = m.crimson;
    sk.paint = [m](float ang, float above, float y, bool inner, int mm) {
        float f = fireLevel(ang, above);
        if (inner) return f < 0.35f ? m.ember : mm;
        return f < 0.2f ? m.core : f < 0.5f ? m.ember : f < 1.f ? m.orange : mm;
    };
    std::vector<int> skirt = addFlare(a, sk);

    // ---- rig: thighs and feet push the skirt
    SkirtCollide push;
    push.legs(a);
    push.F = sk;
    push.bones = skirt;
    push.parent = a.boneIndex("pelvis");
    a.rig = [=](Pose& P) { push.apply(P); };

    // ================================================================== animation
    int orbB = a.boneIndex("orb");
    auto orbBob = [&](Clip& c, float amp, float cycles) {
        c.fx = [=](float t, Pose& P) {
            P.pos[orbB].x += amp * std::sin(2 * PI * cycles * t);
            P.rot[orbB].x += 360.f * t * (cycles > 0 ? 1 : 0);
        };
    };
    // Hip-shot stance: weight on the right leg, staff leaning out at her right, the orb held up on her
    // left palm, head cocked.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0.02f, -0.02f - crouch, 0);
        s.r("pelvis", 0, 8, -5);
        s.r("spine", 2 + breath * 0.6f, -2, 3);
        s.r("chest", -2 - breath * 1.5f, -6, 3);
        s.r("neck", 0, 0, -2);
        s.r("head", 4 + breath, 10, -8);
        foot(a, p, 1, {0.1f, 0.088f, -0.02f}, 18, 0, 4);
        foot(a, p, -1, {-0.13f, 0.1f, 0.12f}, -14, 10, 10);
        fistAt(a, p, 1, {0.3f, 1.0f - crouch * 0.6f, 0.08f}, normalize(v3(0.18f, 1, 0.08f)), normalize(v3(1, 0.3f, -0.6f)));
        s.rs("arm", -1, -30 - breath * 2, 10, 18);
        s.rs("fore", -1, -70);
        palm(a, p, -1, {0.1f, 1, 0}, {0.3f, -0.15f, 1});
        return p;
    };
    // idle: the orb bobs and turns over her palm, the hat tip sways
    {
        Clip& c = a.clip("idle", 10, 8, true);
        c.keys = {{0.f, stance(0, 0)}, {0.5f, stance(0.012f, 1.f)}};
        orbBob(c, 0.014f, 1);
    }
    // run: light skipping run, the staff trailing low in her right hand, the orb hand pumping in front
    {
        Clip& c = a.clip("run", 12, 16, true);
        c.travel = {0, 0, 4.3f};
        Stride st;
        st.len = 0.25f;
        st.lift = 0.17f;
        st.ankle = 0.088f;
        st.width = 0.09f;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = std::cos(4 * PI * (t - 0.3f));  // up at the push-off, down on the contact
            s.t("root", 0, -0.04f + 0.05f * bob, 0);
            s.r("pelvis", 4, -8 * sw, 3 * std::sin(2 * PI * t));
            s.r("spine", 11 - 2 * bob, 3 * sw, 0);
            s.r("chest", 9 - 3 * bob, 10 * sw, 0);
            s.r("neck", -6, -6 * sw, 0);
            s.r("head", -8, -4 * sw, 0);
            robeLegs(a, p, t, st);
            for (int k : skirt) p.rot[k].x -= 2;
            // the staff carried at the slant, head forward and up, butt trailing behind
            v3 fp{0.27f, 0.93f + 0.035f * bob, 0.02f - 0.08f * sw};
            fistAt(a, p, 1, fp, normalize(v3(0.42f, 1.f, 0.6f - 0.08f * sw)), normalize(v3(1, 0.3f, -0.3f)));
            s.t("staff", 0, 0, 0.06f);
            s.rs("arm", -1, -35 + 25 * sw, 8, 16);
            s.rs("fore", -1, -75 + 12 * sw);
            palm(a, p, -1, {0.15f, 1, 0.1f}, {0.3f, 0.f, 1});
            c.keys.push_back({t, p});
        }
        orbBob(c, 0.02f, 1);
    }
    // attack: whips the staff back over her shoulder and lashes it forward; the fire mote leaves the
    // ember head at the moment it points at the target (release); follow-through low, then recovery.
    {
        Clip& c = a.clip("attack", 17, 20, false, 8);
        Pose p0 = stance(0, 0);
        Pose wind = a.pose();
        {
            Sym s{a, wind};
            s.t("root", 0, -0.04f, -0.06f);
            s.r("pelvis", 0, 30, 0);
            s.r("spine", -6, 12, 0);
            s.r("chest", -10, 20, -6);
            s.r("neck", 0, -16, 0);
            s.r("head", 2, -24, 0);
            foot(a, wind, 1, {0.13f, 0.088f, -0.12f}, 34, 0, 6);
            foot(a, wind, -1, {-0.1f, 0.1f, 0.12f}, -10, 10, 8);
            fistAt(a, wind, 1, {0.24f, 1.5f, -0.18f}, normalize(v3(0.1f, 0.35f, -1.f)), normalize(v3(1, -0.6f, 0.2f)));
            s.t("staff", 0, 0, 0.05f);
            s.rs("arm", -1, -70, 10, 12);
            s.rs("fore", -1, -40);
            palm(a, wind, -1, {0, 0.4f, 1}, {0.2f, 1, 0});
            wind.glow = 1.4f;
        }
        Pose strike = a.pose();
        {
            Sym s{a, strike};
            s.t("root", 0, -0.06f, 0.06f);
            s.r("pelvis", 6, -18, 0);
            s.r("spine", 12, -10, 0);
            s.r("chest", 14, -18, 4);
            s.r("neck", -8, 10, 0);
            s.r("head", -10, 16, 0);
            foot(a, strike, 1, {0.12f, 0.1f, -0.11f}, 22, 16, 8);
            foot(a, strike, -1, {-0.1f, 0.088f, 0.15f}, -6, 0, 8);
            fistAt(a, strike, 1, {0.16f, 1.25f, 0.42f}, normalize(v3(-0.05f, 0.35f, 1.f)), normalize(v3(1, 0.3f, -0.2f)));
            s.t("staff", 0, 0, 0.12f);
            s.rs("arm", -1, 30, 0, 30);
            s.rs("fore", -1, -30);
            palm(a, strike, -1, {0, 1, 0}, {-0.5f, 0, -1});
            strike.glow = 2.4f;
        }
        Pose follow = strike;
        {
            Sym s{a, follow};
            s.t("root", 0, -0.07f, 0.08f);
            s.r("chest", 18, -24, 4);
            fistAt(a, follow, 1, {0.12f, 1.0f, 0.46f}, normalize(v3(-0.12f, -0.25f, 1.f)), normalize(v3(1, 0.3f, -0.2f)));
            s.t("staff", 0, 0, 0.12f);
            follow.glow = 1.6f;
        }
        c.keys = {{0.f, p0},
                  {4.5f / 16, wind, 0.6f},
                  {6.5f / 16, wind, 1.f, 2.6f},
                  {8.f / 16, strike, 0.f, 0.6f},
                  {10.f / 16, follow, 0.8f},
                  {1.f, p0, 1.f}};
        orbBob(c, 0.01f, 1);
    }
    // cast: both arms sweep up, the orb rising over her head beside the staff (gather), then she
    // drives both hands forward and down at the target with a stamp (Fireball / Inferno, release).
    {
        Clip& c = a.clip("cast", 20, 20, false, 9);
        Pose p0 = stance(0, 0);
        Pose gather = a.pose();
        {
            Sym s{a, gather};
            s.t("root", 0, -0.01f, -0.02f);
            s.r("pelvis", -2, 6, 0);
            s.r("spine", -4, 4, 0);
            s.r("chest", -8, 6, 0);
            s.r("neck", -4, 0, 0);
            s.r("head", -8, -4, 0);
            s.both("clav", 0, 0, 12);
            foot(a, gather, 1, {0.11f, 0.11f, -0.06f}, 16, 15, 4);
            foot(a, gather, -1, {-0.11f, 0.11f, 0.06f}, -12, 15, 4);
            fistAt(a, gather, 1, {0.2f, 1.95f, 0.02f}, normalize(v3(0.15f, 1, -0.1f)), normalize(v3(1, 0.2f, 0.6f)));
            s.rs("arm", -1, -165, 0, 18);
            s.rs("fore", -1, -25);
            palm(a, gather, -1, {0, 1, 0.1f}, {0.6f, 0, -0.5f});
            gather.glow = 1.8f;
        }
        Pose thrust = a.pose();
        {
            Sym s{a, thrust};
            // the hips move little (a fast drop would blow the skirt open); the lunge is in the torso and arms
            s.t("root", 0, -0.05f, 0.04f);
            s.r("pelvis", 5, -6, 0);
            s.r("spine", 14, 0, 0);
            s.r("chest", 14, -6, 0);
            s.r("neck", -10, 0, 0);
            s.r("head", -12, 4, 0);
            foot(a, thrust, 1, {0.12f, 0.1f, -0.1f}, 16, 15, 8);
            foot(a, thrust, -1, {-0.11f, 0.088f, 0.15f}, -8, 0, 10);
            fistAt(a, thrust, 1, {0.2f, 1.1f, 0.55f}, normalize(v3(0.02f, 0.25f, 1.f)), normalize(v3(1, 0.3f, -0.3f)));
            s.t("staff", 0, 0, 0.1f);
            s.rs("arm", -1, -80, 0, 6);
            s.rs("fore", -1, -10);
            palm(a, thrust, -1, {0, 0.1f, 1}, {0.2f, 1, 0});
            thrust.glow = 2.6f;
        }
        Pose hold = thrust;
        {
            Sym s{a, hold};
            s.t("root", 0, -0.055f, 0.045f);
            s.r("chest", 16, -6, 0);
            hold.glow = 1.8f;
        }
        c.keys = {{0.f, p0},
                  {4.f / 19, gather, 0.6f},
                  {7.f / 19, gather, 1.f, 2.8f},
                  {9.f / 19, thrust, 0.f, 0.6f},
                  {13.f / 19, hold, 1.f},
                  {1.f, p0, 0.7f}};
        orbBob(c, 0.01f, 1);
    }
    // death: struck, she reels back as her hat is knocked off, her knees buckle with a half twist, and
    // she falls flat on her back, arms flung out; the hat tumbles through the air and lands brim-down
    // beside her head, the staff rolls out of her hand, the orb gutters out.
    {
        Clip& c = a.clip("death", 14, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.03f, -0.06f);
            s.r("spine", -12, 8, 0);
            s.r("chest", -16, 14, 0);
            s.r("head", -30, 10, 0);
            s.rs("arm", -1, -40, 0, 55);
            s.rs("fore", -1, -30);
            Xf hw = fk(a, hit, a.boneIndex("hat"));
            hw.t = hw.t + v3(0.04f, 0.14f, -0.12f);
            hw.r = rotX(-30) * hw.r;
            place(a, hit, "hat", hw);
            hit.glow = 1.2f;
        }
        Pose buckle = a.pose();
        {
            Sym s{a, buckle};
            s.t("root", 0, -0.2f, 0.0f);
            s.r("root", 0, -22, 0);
            s.r("pelvis", -6, 0, 4);
            s.r("spine", -10, -8, 0);
            s.r("chest", -14, -12, 6);
            s.r("neck", -6, 0, 0);
            s.r("head", -24, -10, 6);
            foot(a, buckle, 1, {0.12f, 0.088f, -0.04f}, 10, 0, 12);
            foot(a, buckle, -1, {-0.1f, 0.088f, 0.1f}, -20, 0, 12);
            fistAt(a, buckle, 1, {0.46f, 1.0f, -0.06f}, normalize(v3(0.3f, 1.f, -0.4f)), normalize(v3(1, 0.3f, -0.3f)));
            s.rs("arm", -1, -70, 0, 70);
            s.rs("fore", -1, -20);
            Xf hw;
            hw.r = rotY(40) * rotX(-70);
            hw.t = {-0.25f, 2.0f, -0.5f};
            place(a, buckle, "hat", hw);
            buckle.glow = 0.8f;
        }
        Pose fall = a.pose();
        {
            Sym s{a, fall};
            s.t("root", 0.15f, 0.08f, 0.5f);
            s.r("root", -50, 14, 0);
            s.r("spine", -4, 0, 0);
            s.r("chest", -6, -6, 0);
            s.r("head", -18, 10, 0);
            s.rs("thigh", 1, -22, 0, 6);
            s.rs("shin", 1, 30);
            s.rs("thigh", -1, -30, 0, 4);
            s.rs("shin", -1, 40);
            s.rs("foot", 1, 20);
            s.rs("foot", -1, 25);
            {
                const Xf R = fk(a, fall, a.boneIndex("root"));
                v3 sh = fk(a, fall, a.boneIndex("arm_r")).t;
                // the same body-relative grip as on the ground, so the staff falls rigidly with her
                fistAt(a, fall, 1, sh + R.r * v3(0.13f, -0.47f, 0.06f), normalize(R.r * v3(0.2f, 0.97f, 0.05f)),
                       R.r * v3(0, 0, 1));
            }
            s.rs("arm", -1, -110, 0, 55);
            s.rs("fore", -1, -20);
            Xf hw;
            hw.r = rotY(70) * rotX(-35);
            hw.t = {-1.0f, 0.75f, -0.45f};
            place(a, fall, "hat", hw);
            fall.glow = 0.5f;
        }
        // flat on her back: the pose is built, then the staff hand and the hat are put on the ground
        // relative to where the body ended up
        auto lying = [&](float lift, float pitch) {
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0.3f, lift, 0.75f);
            s.r("root", pitch, 25, 0);
            s.r("pelvis", 4, 0, 0);
            s.r("spine", -2, 0, 0);
            s.r("chest", -2, 0, 0);
            s.r("neck", -4, 0, 0);
            s.r("head", -8, 38, 0);
            s.r("hair", -105, 0, 0);  // the mane fans out on the ground above her head
            s.rs("thigh", 1, -6, 0, 4);
            s.rs("shin", 1, 10);
            s.rs("thigh", -1, -16, 0, -2);
            s.rs("shin", -1, 28);
            s.rs("foot", 1, 40, 0, 10);
            s.rs("foot", -1, 34, 0, -8);
            s.rs("arm", -1, -8, 0, 78);
            s.rs("fore", -1, -25);
            const Xf R = fk(a, p, a.boneIndex("root"));
            v3 right = R.r * v3(1, 0, 0), up = R.r * v3(0, 1, 0);
            right.y = 0;
            up.y = 0;
            right = normalize(right);
            up = normalize(up);
            v3 sh = fk(a, p, a.boneIndex("arm_r")).t;
            // the staff lies along her right side, the fist at her hip, so it stays within her length
            v3 at = sh + right * 0.13f - up * 0.47f;
            at.y = 0.06f;
            fistAt(a, p, 1, at, normalize(up * 0.97f + right * 0.2f + v3(0, 0.03f, 0)), v3(0, 1, 0));
            v3 hd = fk(a, p, a.boneIndex("head")).t;
            Xf hw;
            hw.r = rotY(-40) * rotX(7);
            hw.t = hd - right * 0.42f + up * 0.38f;
            hw.t.y = 0.065f;
            place(a, p, "hat", hw);
            p.glow = 0.25f;
            return p;
        };
        Pose down = lying(0.09f, -86);
        Pose settle = down;  // a small bounce: only the root moves, so the hand IK cannot flip between keys
        settle.pos[a.boneIndex("root")].y += 0.025f;
        settle.rot[a.boneIndex("root")].x += 3;
        c.keys = {{0.f, p0},
                  {1.5f / 13, hit, 0.3f},
                  {4.f / 13, buckle, 0.4f},
                  {6.5f / 13, fall, 0.2f, 1.6f},
                  {8.5f / 13, down, 0.f, 1.f},
                  {10.f / 13, settle, 0.5f},
                  {1.f, down, 1.f}};
        orbBob(c, 0.0f, 0);
    }
}
FORGE_ASSET("hero5", build);
