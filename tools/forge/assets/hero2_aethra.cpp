// hero2 - Aethra, the Star Arcanist. Tall, elegant sorceress: a high fan collar framing her head, a
// starry midnight cape to the ground, a deep violet robe with gold hems and buckles, silver hair in a
// long ponytail under a gold star diadem, and a tall staff topped with a silver crescent cradling a
// floating star crystal (white-cyan glow). Palette: deep violet, midnight blue, gold, white-cyan.
// Team accent: the capelet over her shoulders.
#include "kit_casters.h"
using namespace kit;
using namespace casters;

namespace {
struct Mats {
    int violet, lining, midnight, gold, team, skin, hair, eye, mouth, brow, wood, silver, crystal, speck, hose;
};

// ------------------------------------------------------------------ painted motifs
// A sparse star field in (arc length, height) metres: 1 = small speck, 2 = gold four-point star.
int starField(float s, float y, uint32_t seed) {
    const float C = 0.075f;
    float cx = std::floor(s / C), cy = std::floor(y / C);
    for (int j = -1; j <= 1; j++)
        for (int i = -1; i <= 1; i++) {
            uint32_t h = hash3i((int)cx + i, (int)cy + j, 0, seed);
            float px = (cx + i + 0.15f + 0.7f * hashf(h)) * C, py = (cy + j + 0.15f + 0.7f * hashf(hash32(h ^ 77u))) * C;
            float k = hashf(hash32(h ^ 991u));
            v2 d{s - px, y - py};
            if (k < 0.11f) {  // big four-point star
                float ang = std::atan2(d.y, d.x);
                float r = 0.007f + 0.02f * std::pow(std::fabs(std::cos(2.f * ang)), 8.f);
                if (length(d) < r) return 2;
            } else if (k < 0.75f && length(d) < 0.0055f + 0.003f * (k > 0.6f)) {
                return 1;
            }
        }
    return 0;
}
// Four-point star outline in 2D (positive outside): arms of length `big` on the axes, `small` between.
float star2(v2 p, float big, float small) {
    float a = std::atan2(p.y, p.x);
    float r = small + (big - small) * std::pow(std::fabs(std::cos(2.f * a)), 6.f);
    return (length(p) - r) * 0.6f;
}

// ------------------------------------------------------------------ head (head space)
constexpr float HS = 1.12f;  // head scale: heroes read better with slightly large heads
D headRaw(v3 p, const Mats& m) {
    D d = face(p, {m.skin, m.eye, m.mouth, m.brow}, 0.92f, 1.0f);
    // hair: a cap over the skull, swept back off the face, with locks framing the cheeks
    float cap = ellipsoid(p - v3(0, 0.116f, -0.01f), {0.099f, 0.104f, 0.106f});
    float face = std::max(0.026f - p.z, p.y - (0.128f + 0.22f * std::fabs(p.x)));
    cap = std::max(cap, -face);
    v3 q = mirrorX(p);
    float lock = rcone(q, {0.074f, 0.12f, 0.02f}, {0.084f, 0.02f, 0.03f}, 0.022f, 0.012f);
    lock = std::min(lock, rcone(q, {0.06f, 0.13f, -0.04f}, {0.075f, 0.0f, -0.05f}, 0.03f, 0.014f));
    float hair = smin(cap, lock, 0.02f);
    // strands: shallow grooves combed back
    hair += 0.0016f * std::sin(std::atan2(p.x, p.y - 0.05f) * 60.f);
    d = U(d, hair, m.hair);
    // diadem: a gold band over the brow and a standing star with a cyan gem
    float bandD = std::max(std::fabs(length(v2(p.x / 1.0f, (p.z + 0.004f) / 1.06f)) - 0.103f) - 0.0055f, std::fabs(p.y - 0.142f) - 0.0085f);
    bandD = std::max(bandD, -p.z - 0.03f);
    d = U(d, bandD, m.gold);
    v3 s = p - v3(0, 0.165f, 0.104f);
    s = rot(s, v3(-14, 0, 0));
    float crest = extrude(star2(v2(s.x, s.y), 0.058f, 0.018f), s.z, 0.006f) - 0.002f;
    d = U(d, crest, m.gold);
    d = U(d, ellipsoid(s - v3(0, 0, 0.006f), {0.014f, 0.017f, 0.01f}), m.crystal);
    return d;
}
D head(v3 p, const Mats& m) {
    D d = headRaw(p / HS, m);
    d.d *= HS;
    return d;
}
// ponytail (hair bone space: hangs -Y from the crown)
D ponytail(v3 p, const Mats& m) {
    float a = rcone(p, {0, 0.0f, 0}, {0, -0.16f, -0.012f}, 0.036f, 0.044f);
    float b = rcone(p, {0, -0.16f, -0.012f}, {0, -0.42f, 0.01f}, 0.044f, 0.008f);
    float d = smin(a, b, 0.05f);
    d += 0.0035f * (std::sin(std::atan2(p.x, p.z) * 9.f + p.y * 14.f) * 0.5f + 0.5f);
    D r{d * 0.9f, m.hair};
    // gold star clasp at the root
    r = U(r, torus(p - v3(0, -0.02f, 0), 0.04f, 0.009f), m.gold);
    r = U(r, extrude(star2(v2(p.x, p.y + 0.02f), 0.04f, 0.012f), p.z + 0.046f, 0.005f) - 0.002f, m.gold);
    return r;
}

// ------------------------------------------------------------------ torso
D yoke(v3 p, const Mats& m) {  // pelvis space: over-skirt wrap that hides the panel tops
    float y = p.y;
    float r = 0.135f + 0.075f * smoothstep(0.13f, -0.1f, y);
    float e = length(v2(p.x, (p.z + 0.005f) / 0.86f)) - r;
    float d = std::max(e, std::max(y - 0.14f, -0.105f - y + 0.012f * std::sin(std::atan2(p.x, p.z) * 6.f)));
    D o{d * 0.85f, m.violet};
    if (y < -0.075f + 0.012f * std::sin(std::atan2(p.x, p.z) * 6.f)) o.m = m.gold;
    // belt at the waist with a crescent buckle
    float belt = std::max(length(v2(p.x, (p.z + 0.005f) / 0.86f)) - 0.148f, std::fabs(y - 0.105f) - 0.022f);
    o = U(o, belt * 0.85f, m.midnight);
    v3 b = p - v3(0, 0.105f, 0.13f);
    float buckle = extrude(std::max(length(v2(b.x, b.y)) - 0.034f, -(length(v2(b.x - 0.012f, b.y + 0.004f)) - 0.028f)), b.z, 0.006f) - 0.002f;
    o = U(o, buckle, m.gold);
    return o;
}
D abdomen(v3 p, const Mats& m) {
    D d{ellipsoid(p - v3(0, 0.08f, 0.012f), {0.138f, 0.14f, 0.112f}), m.violet};
    // gold-edged front seam
    if (std::fabs(p.x) < 0.012f && p.z > 0.05f) d.m = m.gold;
    return d;
}
D bodice(v3 p, const Mats& m) {
    float e = ellipsoid(p - v3(0, 0.06f, 0.008f), {0.168f, 0.2f, 0.128f});
    D d{e, m.violet};
    // V neckline showing the midnight under-dress, gold edged
    float v = p.y - (0.07f + 1.3f * std::fabs(p.x));
    if (p.z > 0 && v > 0) d.m = m.midnight;
    if (p.z > 0 && std::fabs(v) < 0.012f) d.m = m.gold;
    return d;
}
D neckPart(v3 p, const Mats& m) {
    return {rcone(p, {0, -0.05f, 0.0f}, {0, 0.1f, 0.01f}, 0.05f, 0.043f), m.skin};
}
// High fan collar standing behind the head (chest space).
D collar(v3 p, const Mats& m) {
    v3 q = p - v3(0, 0.19f, -0.005f);
    float u = sat(q.y / 0.25f);
    float R = 0.125f + 0.09f * u * u;
    float rho = length(v2(q.x, q.z * 1.08f));
    float ang = std::atan2(q.x, -q.z);  // 0 = straight back
    float shell = std::fabs(rho - R) - 0.007f;
    float sides = (std::fabs(ang) - 1.95f) * rho;
    // tall points either side of the head, a notch at the back for the ponytail, small scallops
    float top = 0.07f + 0.17f * std::pow(std::fabs(std::sin(ang * 1.4f)), 1.5f) + 0.012f * std::cos(ang * 9.f);
    float d = std::max(std::max(shell, sides), std::max(q.y - top, -q.y));
    D r{d * 0.85f, rho > R ? m.midnight : m.violet};
    if (top - q.y < 0.016f || std::fabs(ang) > 1.95f - 0.12f) r.m = m.gold;
    else if (rho > R) {
        int s = starField(ang * R, q.y, 5u);
        if (s == 1) r.m = m.speck;
        if (s == 2) r.m = m.gold;
    }
    return r;
}
// Shoulder mantle (chest space): one shell over the shoulders with pointed lobes and radial folds.
// It is cut into a centre piece on the chest and two side pieces on the pad bones (which follow the
// arms), evaluated from the same field so they meet at rest. Team cloth; the gold trim is separate.
const v3 PAD_AT{0.2f, 0.2f, 0.f};  // pad bone origin in chest space (clav + shoulder)
float mantleShape(v3 p, float extra, float* hemDist) {
    v3 q = p - v3(0, 0.075f, -0.012f);
    float ang = std::atan2(p.x, p.z);
    float fold = 0.0055f * std::sin(ang * 16.f) * smoothstep(0.2f, 0.02f, p.y);
    v3 r{0.29f, 0.222f, 0.19f};
    float o = ellipsoid(q, r) - fold;
    float i = ellipsoid(q, r - v3(0.013f)) - fold;
    float lobes = std::pow(std::fabs(std::cos(ang * 4.f)), 4.f);
    float hemY = 0.045f - 0.055f * lobes - 0.035f * std::pow(std::sin(ang), 2.f);
    float neck = 0.094f - length(v2(p.x, (p.z - 0.008f) * 1.05f));
    float d = std::max(std::max(o - extra, -(i + extra * 0.3f)), std::max(hemY - p.y, neck));
    if (hemDist) *hemDist = p.y - hemY;
    return d * 0.85f;
}
// piece: 0 = centre, +1 / -1 = right / left side (side pieces take p in pad space)
D mantle(v3 p, int piece, const Mats& m) {
    v3 c = piece == 0 ? p : p + v3(PAD_AT.x * piece, PAD_AT.y, PAD_AT.z);
    float d = mantleShape(c, piece == 0 ? 0.f : 0.0025f, nullptr);
    float cut = piece == 0 ? std::fabs(c.x) - 0.16f : 0.135f - c.x * piece;
    return {std::max(d, cut), m.team};
}
D mantleTrim(v3 p, int piece, const Mats& m) {
    v3 c = piece == 0 ? p : p + v3(PAD_AT.x * piece, PAD_AT.y, PAD_AT.z);
    float hd;
    float d = mantleShape(c, piece == 0 ? 0.0016f : 0.0041f, &hd);
    d = std::max(d, hd - 0.018f);
    float cut = piece == 0 ? std::fabs(c.x) - 0.16f : 0.135f - c.x * piece;
    d = std::max(d, cut);
    D r{d, m.gold};
    if (piece == 0) {
        // crescent brooch at the throat
        v3 b = rot(c - v3(0, 0.205f, 0.168f), v3(-30, 0, 0));
        float cres = extrude(std::max(length(v2(b.x, b.y)) - 0.042f, -(length(v2(b.x, b.y - 0.018f)) - 0.035f)), b.z, 0.007f) - 0.002f;
        r = U(r, cres, m.gold);
        r = U(r, sphere(b - v3(0, -0.012f, 0.007f), 0.015f), m.crystal);
    } else {
        // a gold star stud on the shoulder
        v3 s = c - v3(0.205f * piece, 0.255f, 0.0f);
        r = U(r, extrude(star2(v2(s.x, s.z), 0.045f, 0.013f), s.y, 0.005f) - 0.002f, m.gold);
    }
    return r;
}

// ------------------------------------------------------------------ arms
D upperArm(v3 p, const Mats& m) { return {upperSleeve(p - v3(0, -0.035f, 0), 0.255f, 0.05f, 0.047f, 0.004f), m.violet}; }
D forearm(v3 p, const Mats& m) {
    bool in = false;
    float d = bellSleeve(p, 0.26f, 0.05f, 0.105f, 0.006f, 0.035f, &in, 0.02f);
    D r{d, in ? m.lining : m.violet};
    if (!in && p.y < -0.255f) r.m = m.gold;
    // the forearm inside the sleeve, for when the opening faces the camera
    r = U(r, rcone(p, {0, -0.12f, 0}, {0, -0.26f, 0}, 0.036f, 0.03f), m.skin);
    return r;
}

// ------------------------------------------------------------------ legs
D shinPart(v3 p, const Mats& m) { return {rcone(p, {0, -0.2f, 0}, {0, -0.43f, 0}, 0.044f, 0.037f), m.hose}; }
D footPart(v3 p, const Mats& m) {
    D d{slipper(p, 1.f), m.midnight};
    if (p.z > 0.15f || p.y > 0.035f) d.m = m.gold;
    return d;
}

// ------------------------------------------------------------------ staff (staff space: +Y up the shaft, fist at 0)
constexpr float CRES_Y = 1.07f;
D staff(v3 p, const Mats& m) {
    D d{shaft(p, -1.1f, 0.93f, 0.017f, 0.021f, 0.003f, 1.3f), m.wood};
    d = U(d, wrap(p, -0.13f, 0.13f, 0.0205f), m.midnight);
    for (float y : {0.6f, -0.35f}) d = U(d, band(p, y, 0.026f, 0.008f), m.gold);
    d = U(d, ccone(p - v3(0, -1.085f, 0), 0.02f, 0.016f, 0.025f) - 0.003f, m.gold);  // ferrule
    // collar under the crescent
    d = U(d, ccone(p - v3(0, 0.92f, 0), 0.03f, 0.022f, 0.034f) - 0.003f, m.gold);
    d = U(d, sphere(p - v3(0, 0.955f, 0), 0.03f), m.gold);
    // the crescent: horns sweeping up round the floating star
    v2 c{p.x, p.y - CRES_Y};
    float outer = length(c) - 0.155f;
    float inner = length(v2(c.x, c.y - 0.05f)) - 0.128f;
    float cres = std::max(outer, -inner);
    float th = 0.011f + 0.008f * sat(-c.y / 0.15f);
    float cr = extrude(cres, p.z, th) - 0.004f;
    D cd{cr, m.silver};
    if (cres > -0.012f) cd.m = m.gold;  // gilded edge
    d = U(d, cd);
    // glowing beads on the horn tips
    v3 q = mirrorX(p);
    d = U(d, sphere(q - v3(0.118f, CRES_Y + 0.104f, 0), 0.015f), m.crystal);
    return d;
}
// The star crystal floating in the crescent (star bone space).
D starCrystal(v3 p, const Mats& m) {
    float core = crystal(p - v3(0, -0.062f, 0), 0.026f, 0.06f, 0.034f, 0.032f);
    v3 q = rot(p, v3(0, 45, 0));
    float spikes = std::min(octa(v3(q.x / 2.6f, q.y, q.z), 0.016f) * 1.0f, octa(v3(q.x, q.y, q.z / 2.6f), 0.016f));
    return {std::min(core, spikes), m.crystal};
}
}  // namespace

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 48;
    a.anchor = {96, 128};
    a.worldHeight = 82;
    a.lineDepth = 0.07f;
    a.modelHeight = 1.97f;
    a.triBudget = 8600;
    a.meshVoxel = 0.0022f;
    a.aoRadius = 0.13f;
    a.texSize = 1024;
    a.teamColor = rgb(0x2f55b8);

    Mats m;
    m.violet = a.mat(robe(rgb(0x4b2d78), rgb(0x2c1a4e)));
    m.lining = a.mat(robe(rgb(0x20285a), rgb(0x141a3c)));
    Material mid = robe(rgb(0x1f2a5c), rgb(0x111840));
    mid.top = rgb(0x3a4a8a);
    mid.topAmt = 0.25f;
    m.midnight = a.mat(mid);
    m.gold = a.mat(gold());
    Material tm = robe(rgb(0xdedede), rgb(0xa4a4a4));
    tm.grain = 0.025f;
    tm.vary = 0.35f;
    tm.team = true;
    m.team = a.mat(tm);
    m.skin = a.mat(skinTone(rgb(0xe2b99c), rgb(0xc4927a)));
    Material hr = cloth(rgb(0xb4b2cc), rgb(0x8b87aa));
    hr.spec = 0.3f;
    hr.gloss = 30;
    hr.edge = 0.3f;
    m.hair = a.mat(hr);
    m.eye = a.mat(glow(rgb(0x9fefff), 1.2f, 0.5f, false));
    m.mouth = a.mat(flat(rgb(0x5a2a30)));
    m.brow = a.mat(cloth(rgb(0x8d88a8)));
    m.wood = a.mat(leather(rgb(0x3b2a3e)));
    m.silver = a.mat(metal(rgb(0xc4cbe0), 50, 1.0f, 0.7f));
    m.crystal = a.mat(glow(rgb(0xa8f2ff), 1.9f, 1.0f, true));
    m.speck = a.mat(glow(rgb(0xe8f8ff), 1.3f, 0.3f, false));
    m.hose = a.mat(cloth(rgb(0x2a2046)));

    Body b;
    b.hip = 1.0f;
    b.spine = 0.13f;
    b.chest = 0.21f;
    b.neck = 0.25f;
    b.head = 0.085f;
    b.clavX = 0.07f;
    b.clavY = 0.2f;
    b.shoulder = 0.13f;
    b.upper = 0.29f;
    b.fore = 0.26f;
    b.hipX = 0.095f;
    b.hipY = -0.05f;
    b.thigh = 0.43f;
    b.shin = 0.43f;
    b.armOut = 9;
    humanoid(a, b);
    a.bone("pad_r", "clav_r", {0.13f, 0, 0});
    a.bone("pad_l", "clav_l", {-0.13f, 0, 0});
    a.bone("staff", "hand_r", {0, -FIST, 0}, {90, 0, 0});
    a.bone("star", "staff", {0, CRES_Y + 0.045f, 0});
    int hair = a.bone("hair", "head", {0, 0.19f * HS, -0.075f * HS}, {46, 0, 0});
    {
        Bone& h = a.bones[hair];
        h.dyn = true;
        h.tip = {0, -0.4f, 0};
        h.stiff = 50;
        h.damp = 6;
        h.grav = 5;
        h.drag = 1.4f;
        h.maxAngle = 50;
    }

    // ---- parts
    const float K = 0.04f;
    a.part("yoke", "pelvis", {-0.23f, -0.13f, -0.21f}, {0.23f, 0.16f, 0.2f}, [=](v3 p) { return yoke(p, m); }, 1);
    a.part("abdomen", "spine", {-0.16f, -0.08f, -0.13f}, {0.16f, 0.24f, 0.15f}, [=](v3 p) { return abdomen(p, m); }, 0, K);
    a.part("bodice", "chest", {-0.19f, -0.16f, -0.14f}, {0.19f, 0.27f, 0.16f}, [=](v3 p) { return bodice(p, m); }, 0, K);
    a.part("neck", "neck", {-0.07f, -0.11f, -0.07f}, {0.07f, 0.16f, 0.08f}, [=](v3 p) { return neckPart(p, m); }, 0, 0.02f);
    a.part("collar", "chest", {-0.24f, 0.17f, -0.25f}, {0.24f, 0.44f, 0.12f}, [=](v3 p) { return collar(p, m); }, 2);
    a.part("mantle", "chest", {-0.18f, -0.03f, -0.21f}, {0.18f, 0.3f, 0.2f}, [=](v3 p) { return mantle(p, 0, m); }, 1).team = true;
    a.part("mantle_trim", "chest", {-0.18f, -0.03f, -0.21f}, {0.18f, 0.3f, 0.23f}, [=](v3 p) { return mantleTrim(p, 0, m); }, 1);
    a.part("head", "head", {-0.135f, -0.04f, -0.15f}, {0.135f, 0.29f, 0.16f}, [=](v3 p) { return head(p, m); }, 0, 0.01f);
    a.part("ponytail", "hair", {-0.07f, -0.46f, -0.08f}, {0.07f, 0.05f, 0.07f}, [=](v3 p) { return ponytail(p, m); }, 1);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        v3 plo = s > 0 ? v3(-0.08f, -0.25f, -0.21f) : v3(-0.11f, -0.25f, -0.21f);
        v3 phi = s > 0 ? v3(0.11f, 0.09f, 0.21f) : v3(0.08f, 0.09f, 0.21f);
        a.part("mantle" + x, "pad" + x, plo, phi, [=](v3 p) { return mantle(p, s, m); }, 1).team = true;
        a.part("mantle_trim" + x, "pad" + x, plo, phi, [=](v3 p) { return mantleTrim(p, s, m); }, 1);
        a.part("upperarm" + x, "arm" + x, {-0.09f, -0.36f, -0.09f}, {0.09f, 0.1f, 0.09f}, [=](v3 p) { return upperArm(mir(p), m); },
               0, 0.03f);
        a.part("forearm" + x, "fore" + x, {-0.13f, -0.33f, -0.15f}, {0.13f, 0.06f, 0.13f}, [=](v3 p) { return forearm(mir(p), m); },
               1);
        if (s > 0)
            a.part("hand_r", "hand_r", {-0.05f, -0.13f, -0.06f}, {0.06f, 0.02f, 0.08f},
                   [=](v3 p) { return D{fist(p), m.skin}; }, 1);
        else
            a.part("hand_l", "hand_l", {-0.07f, -0.18f, -0.06f}, {0.07f, 0.02f, 0.1f},
                   [=](v3 p) { return D{openHand(mir(p), 0.45f, 7.f), m.skin}; }, 1);
        a.part("shin" + x, "shin" + x, {-0.06f, -0.48f, -0.06f}, {0.06f, -0.15f, 0.06f}, [=](v3 p) { return shinPart(p, m); }, 0,
               0.02f);
        a.part("foot" + x, "foot" + x, {-0.06f, -0.1f, -0.08f}, {0.06f, 0.12f, 0.25f}, [=](v3 p) { return footPart(p, m); }, 0,
               0.02f);
    }
    a.part("staff", "staff", {-0.19f, -1.12f, -0.04f}, {0.19f, 1.28f, 0.04f}, [=](v3 p) { return staff(p, m); }, 2).voxel = 0.003f;
    a.part("star", "star", {-0.07f, -0.12f, -0.07f}, {0.07f, 0.06f, 0.07f}, [=](v3 p) { return starCrystal(p, m); }, 2).voxel =
        0.003f;

    // robe skirt: six spring panels from the hips to the ankles, gold hem with a second fine line
    Flare sk;
    sk.name = "skirt";
    sk.parent = "pelvis";
    sk.c = {0, -0.05f, -0.005f};
    sk.len = 0.86f;
    sk.r0 = 0.172f;
    sk.r1 = 0.355f;
    sk.depth = 0.86f;
    sk.flare = 1.15f;
    sk.folds = 18;
    sk.foldAmp = 0.015f;
    sk.trim = 0.055f;
    sk.hemRise = [](float ang) { return 0.035f * (0.5f + 0.5f * std::cos(ang)); };
    sk.stiff = 80;
    sk.damp = 7;
    sk.drag = 1.0f;
    sk.maxAngle = 40;
    sk.outer = m.violet;
    sk.lining = m.lining;
    sk.hem = m.gold;
    sk.paint = [m](float ang, float above, float y, bool inner, int mm) {
        if (inner) return mm;
        float u = sat(-y / 0.86f);
        float open = 0.12f + 0.3f * u;  // the violet over-robe parts at the front
        float e = std::fabs(ang) - open;
        if (mm != m.gold && e < 0.035f && e > -0.0f) return m.gold;
        if (mm != m.gold && e < 0) {
            int st = starField(ang * 0.3f, y, 3u);
            return st == 1 ? m.speck : st == 2 ? m.gold : m.midnight;
        }
        if (above > 0.085f && above < 0.097f) return m.gold;
        if (!inner && above < 0.055f && above > 0.012f) {  // little stars in the hem band
            float s = ang * 0.33f;
            float cell = s - 0.06f * std::round(s / 0.06f);
            if (star2(v2(cell, above - 0.033f), 0.017f, 0.005f) < 0) return m.midnight;
        }
        return mm;
    };
    std::vector<int> skirt = addFlare(a, sk);

    // starry cape: three spring panels from the shoulders to the ground
    Flare cp;
    cp.name = "cape";
    cp.parent = "chest";
    cp.c = {0, 0.175f, -0.03f};
    cp.len = 1.4f;
    cp.r0 = 0.15f;
    cp.r1 = 0.46f;
    cp.depth = 0.78f;
    cp.flare = 0.9f;
    cp.folds = 11;
    cp.foldAmp = 0.022f;
    cp.at = {132, 180, 228};
    cp.half = 31;
    cp.trim = 0.035f;
    cp.outer = m.midnight;
    cp.lining = m.violet;
    cp.hem = m.gold;
    cp.stiff = 45;
    cp.damp = 5;
    cp.drag = 2.2f;
    cp.maxAngle = 60;
    cp.paint = [m](float ang, float above, float y, bool inner, int mm) {
        if (inner || mm != m.midnight) return mm;
        float R = 0.15f + 0.31f * sat(-y / 1.4f);
        int s = starField(ang * R, y, 11u);
        return s == 1 ? m.speck : s == 2 ? m.gold : mm;
    };
    std::vector<int> cape = addFlare(a, cp);

    // ---- rig: shoulder pads follow the arms halfway; thighs push the skirt; the cape clears the legs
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
            P.rot[pd] = {clampf(r.x * 0.4f, -55, 25), 0, clampf(r.z * 0.45f, -20, 40)};
        }
        push.apply(P);
    };

    // ================================================================== animation
    auto spinStar = [&](Clip& c, float turns, float bob) {
        int st = a.boneIndex("star");
        c.fx = [=](float t, Pose& P) {
            P.rot[st].y += 360.f * turns * t;
            P.pos[st].y += bob * std::sin(2 * PI * t);
        };
    };
    // Standing: tall and still, staff planted at her right side, left hand relaxed.
    auto stance = [&](float crouch, float breath) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.015f - crouch, 0);
        s.r("pelvis", 0, -6, 2);
        s.r("spine", 1 + breath * 0.6f, 2, -1);
        s.r("chest", -3 - breath * 1.5f, 4, -1);
        s.r("neck", 2, 2, 0);
        s.r("head", 3 + breath * 0.8f, 6, 2);
        s.rs("clav", 1, 0, 0, breath * 1.5f);
        s.rs("clav", -1, 0, 0, breath * 1.5f);
        foot(a, p, 1, {0.12f, 0.088f, 0.03f}, 14, 0, 4);
        foot(a, p, -1, {-0.09f, 0.088f, 0.07f}, -8, 0, 4);
        fistAt(a, p, 1, {0.31f, 1.1f - crouch * 0.6f, 0.17f}, normalize(v3(0.06f, 1, 0.02f)), normalize(v3(1, 0.3f, -0.6f)));
        s.rs("arm", -1, 4 - breath, 4, 8);
        s.rs("fore", -1, -22);
        s.rs("hand", -1, 8, -15, 6);
        return p;
    };
    // idle: slow breath, the star turns in its crescent
    {
        Clip& c = a.clip("idle", 10, 8, true);
        c.keys = {{0.f, stance(0, 0)}, {0.5f, stance(0.012f, 1.f)}};
        spinStar(c, 1, 0.012f);
    }
    // run: gliding stride, staff carried forward like a lance, left arm swinging, cape streaming
    {
        Clip& c = a.clip("run", 12, 16, true);
        c.travel = {0, 0, 4.2f};
        Stride st;
        st.len = 0.25f;
        st.lift = 0.16f;
        st.ankle = 0.088f;
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            Pose p = a.pose();
            Sym s{a, p};
            float sw = std::cos(2 * PI * t);
            float bob = -0.04f + 0.035f * std::cos(4 * PI * (t - 0.3f));
            s.t("root", 0, bob, 0);
            s.r("pelvis", 4, -7 * sw, 2 * std::sin(2 * PI * t));
            s.r("spine", 8, 3 * sw, 0);
            s.r("chest", 6, 8 * sw, 0);
            s.r("neck", -4, -5 * sw, 0);
            s.r("head", -6, -3 * sw, 0);
            robeLegs(a, p, t, st);
            // the skirt rides forward of the knees while running
            for (int k : skirt) p.rot[k].x -= 3;
            for (int k : cape) p.rot[k].x += 14;
            v3 fistP{0.25f, 1.02f + 0.02f * std::cos(4 * PI * (t - 0.3f)), 0.2f + 0.04f * sw};
            fistAt(a, p, 1, fistP, normalize(v3(0.08f, 0.5f, 1.f)), normalize(v3(1, 0.2f, -0.3f)));
            s.t("staff", 0, 0, 0.28f);
            s.rs("arm", -1, 25 * sw - 8, 0, 14);
            s.rs("fore", -1, -38 + 14 * sw);
            s.rs("hand", -1, 10, -20, 0);
            c.keys.push_back({t, p});
        }
        spinStar(c, 1, 0.01f);
    }
    // attack: draws the staff back over her shoulder, then thrusts it at the target; the bolt leaves
    // the crescent at full extension (release), the staff overshoots and settles.
    {
        Clip& c = a.clip("attack", 17, 20, false, 9);
        Pose p0 = stance(0, 0);
        Pose wind = a.pose();
        {
            Sym s{a, wind};
            s.t("root", 0, -0.05f, -0.05f);
            s.r("pelvis", 0, 22, 0);
            s.r("spine", -4, 10, 0);
            s.r("chest", -8, 18, -4);
            s.r("neck", 0, -14, 0);
            s.r("head", 4, -22, 0);
            foot(a, wind, 1, {0.14f, 0.088f, -0.1f}, 30, 0, 6);
            foot(a, wind, -1, {-0.1f, 0.088f, 0.14f}, -4, 0, 6);
            fistAt(a, wind, 1, {0.33f, 1.38f, -0.16f}, normalize(v3(-0.1f, 0.62f, 1.f)), normalize(v3(1, -0.5f, 0.2f)));
            s.t("staff", 0, 0, 0.1f);
            s.rs("arm", -1, -62, 0, 22);
            s.rs("fore", -1, -18);
            s.rs("hand", -1, -10, -30, 10);
            wind.glow = 1.4f;
        }
        Pose strike = a.pose();
        {
            Sym s{a, strike};
            s.t("root", 0, -0.08f, 0.12f);
            s.r("pelvis", 6, -16, 0);
            s.r("spine", 10, -10, 0);
            s.r("chest", 12, -16, 3);
            s.r("neck", -8, 10, 0);
            s.r("head", -10, 14, 0);
            foot(a, strike, 1, {0.13f, 0.135f, -0.2f}, 20, 25, 8);
            foot(a, strike, -1, {-0.11f, 0.088f, 0.3f}, -6, 0, 8);
            fistAt(a, strike, 1, {0.2f, 1.22f, 0.46f}, normalize(v3(-0.06f, 0.2f, 1.f)), normalize(v3(1, 0.3f, -0.2f)));
            s.t("staff", 0, 0, 0.14f);
            s.rs("arm", -1, 38, 0, 24);
            s.rs("fore", -1, -12);
            s.rs("hand", -1, 10, -10, 0);
            strike.glow = 2.2f;
        }
        Pose follow = strike;
        {
            Sym s{a, follow};
            s.t("root", 0, -0.09f, 0.14f);
            s.r("chest", 14, -22, 3);
            fistAt(a, follow, 1, {0.17f, 1.17f, 0.46f}, normalize(v3(-0.08f, 0.08f, 1.f)), normalize(v3(1, 0.3f, -0.2f)));
            s.t("staff", 0, 0, 0.1f);
            follow.glow = 1.6f;
        }
        c.keys = {{0.f, p0},
                  {5.f / 16, wind, 0.6f},
                  {7.f / 16, wind, 1.f, 2.4f},
                  {9.f / 16, strike, 0.f, 0.7f},
                  {11.f / 16, follow, 0.8f},
                  {1.f, p0, 1.f}};
        spinStar(c, 1.5f, 0.0f);
    }
    // cast: gathers the staff low in both hands, then raises it high overhead with her whole body
    // arched (Cinder Comet / Frost Lance); release at the top, a held beat, then she settles.
    {
        Clip& c = a.clip("cast", 21, 20, false, 11);
        Pose p0 = stance(0, 0);
        Pose gather = a.pose();
        {
            Sym s{a, gather};
            s.t("root", 0, -0.1f, 0.02f);
            s.r("pelvis", 6, -4, 0);
            s.r("spine", 12, 0, 0);
            s.r("chest", 14, 2, 0);
            s.r("neck", 6, 0, 0);
            s.r("head", 14, 0, 0);
            foot(a, gather, 1, {0.15f, 0.088f, -0.04f}, 18, 0, 12);
            foot(a, gather, -1, {-0.13f, 0.088f, 0.12f}, -12, 0, 12);
            v3 dir = normalize(v3(1, 0.12f, 0.15f));
            fistAt(a, gather, 1, {0.18f, 0.9f, 0.3f}, dir, normalize(v3(1, 0.5f, -0.4f)));
            s.t("staff", 0, 0, -0.05f);
            fistAt(a, gather, -1, staffPoint(a, gather, "staff", -0.36f), dir, normalize(v3(1, 0.5f, -0.4f)));
            gather.glow = 1.3f;
        }
        Pose high = a.pose();
        {
            Sym s{a, high};
            s.t("root", 0, 0.02f, -0.02f);
            s.r("pelvis", -4, 0, 0);
            s.r("spine", -8, 0, 0);
            s.r("chest", -14, 0, 0);
            s.r("neck", -10, 0, 0);
            s.r("head", -22, 0, 0);
            s.both("clav", 0, 0, 10);
            foot(a, high, 1, {0.13f, 0.12f, -0.06f}, 14, 18, 4);
            foot(a, high, -1, {-0.11f, 0.105f, 0.08f}, -10, 12, 4);
            v3 dir = normalize(v3(0.08f, 1, 0.12f));
            fistAt(a, high, 1, {0.1f, 1.98f, 0.12f}, dir, normalize(v3(1, 0.2f, 0.6f)));
            s.t("staff", 0, 0, -0.2f);
            fistAt(a, high, -1, staffPoint(a, high, "staff", -0.27f), dir, normalize(v3(1, -0.2f, 0.6f)));
            high.glow = 2.6f;
        }
        Pose held = high;
        {
            Sym s{a, held};
            s.t("root", 0, 0.0f, -0.02f);
            s.r("chest", -10, 0, 0);
            s.r("head", -16, 0, 0);
            held.glow = 2.0f;
        }
        c.keys = {{0.f, p0},
                  {5.f / 20, gather, 0.7f},
                  {8.f / 20, gather, 1.f, 2.6f},
                  {11.f / 20, high, 0.f, 0.6f},
                  {15.f / 20, held, 1.f},
                  {1.f, p0, 0.7f}};
        spinStar(c, 3, 0.0f);
    }
    // death: struck, she reels back, her knees give and she pitches forward onto her face; the starry
    // cape settles over her back and the staff clatters down ahead of her.
    {
        Clip& c = a.clip("death", 14, 14, false);
        Pose p0 = stance(0, 0);
        Pose hit = stance(0, 0);
        {
            Sym s{a, hit};
            s.t("root", 0, -0.03f, -0.07f);
            s.r("spine", -10, -6, 0);
            s.r("chest", -18, -10, 0);
            s.r("head", -28, 0, 0);
            s.rs("arm", -1, -35, 0, 50);
            s.rs("fore", -1, -40);
            hit.glow = 1.5f;
        }
        Pose buckle = a.pose();
        {
            Sym s{a, buckle};
            s.t("root", 0, -0.22f, 0.04f);
            s.r("pelvis", 8, 4, 0);
            s.r("spine", 18, 0, 0);
            s.r("chest", 16, 4, 0);
            s.r("neck", 10, 0, 0);
            s.r("head", 22, 0, 0);
            foot(a, buckle, 1, {0.12f, 0.088f, 0.0f}, 14, 0, 10);
            foot(a, buckle, -1, {-0.1f, 0.088f, 0.08f}, -8, 0, 10);
            fistAt(a, buckle, 1, {0.3f, 0.72f, 0.36f}, normalize(v3(0.25f, 0.7f, 0.7f)), normalize(v3(1, 0.3f, -0.4f)));
            s.t("staff", 0, 0, 0.18f);
            s.rs("arm", -1, -30, 0, 14);
            s.rs("fore", -1, -20);
            buckle.glow = 0.9f;
        }
        Pose fall = a.pose();
        {
            Sym s{a, fall};
            s.t("root", 0, -0.08f, -0.3f);
            s.r("root", 48, 12, 0);
            s.r("spine", 10, 0, 0);
            s.r("chest", 8, 0, 0);
            s.r("neck", -12, 0, 0);
            s.r("head", -16, 10, 0);
            foot(a, fall, 1, {0.12f, 0.088f, -0.06f}, 14, 30, 10);
            foot(a, fall, -1, {-0.1f, 0.088f, -0.04f}, -8, 30, 10);
            {
                // fist by the right hip, the staff held out flat to her right: from there it only turns
                // back to lie along her side, never sweeping toward the camera or into the floor
                const Xf R = fk(a, fall, a.boneIndex("root"));
                v3 hip = fk(a, fall, a.boneIndex("pelvis")).t;
                fistAt(a, fall, 1, hip + R.r * v3(0.26f, 0.02f, 0.02f), normalize(v3(0.9f, 0.25f, -0.35f)),
                       R.r * v3(0, 0, -1));
            }
            s.rs("arm", -1, -90, 0, 30);
            s.rs("fore", -1, -30);
            fall.glow = 0.6f;
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("root", -0.27f, 0.115f, -0.9f);
            s.r("root", 84, 22, 0);
            s.r("spine", 2, 0, 0);
            s.r("chest", 0, 4, 0);
            s.r("neck", 10, 0, 0);
            s.r("head", 12, 38, 0);
            s.rs("thigh", 1, -8, 0, 3);
            s.rs("shin", 1, 25);
            s.rs("foot", 1, 50);
            s.rs("thigh", -1, 2, 0, 3);
            s.rs("shin", -1, 10);
            s.rs("foot", -1, 45);
            s.rs("arm", -1, 6, 0, 50);  // flung out flat on the ground (flexion would push it into the floor)
            s.rs("fore", -1, -10);
            // the staff lies along her right side, so it stays within her length on the ground
            fistAt(a, down, 1, {0.36f, 0.07f, 0.0f}, rotY(22) * normalize(v3(0.06f, 0.03f, -1.f)), normalize(v3(0, 1, 0)));
            down.glow = 0.3f;
        }
        Pose settle = down;
        Sym{a, settle}.t("root", -0.27f, 0.14f, -0.9f).r("root", 81, 22, 0);
        c.keys = {{0.f, p0},
                  {1.5f / 13, hit, 0.3f},
                  {4.5f / 13, buckle, 0.3f, 1.3f},
                  {7.f / 13, fall, 0.f, 1.7f},
                  {9.f / 13, down, 0.f},
                  {10.5f / 13, settle, 0.5f},
                  {1.f, down, 1.f}};
        spinStar(c, 0.5f, 0.0f);
    }
}
FORGE_ASSET("hero2", build);
