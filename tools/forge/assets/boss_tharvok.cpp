// boss_tharvok - Tharvok, the Undertide. Colossal ancient river serpent-beast sitting coiled
// in its flooded stone pit: barnacled dark-teal scales, towering crest of jagged aquatic
// fins, clawed fin-arms, glowing sea-green eyes, and the bright sea-green Tide Ember
// blazing inside its armored chest cradle.
// Clips: idle, bite, slam, shockwave, roar, death.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int scale, plate, belly, barnacle, fin, ember, emberCore, dark, team;
};

// Barnacled abyssal dark-teal serpent hide: coarse diamond scale plates + ridged ventral scutes.
D leviathanSkin(float d, v3 p, const Mats& m, uint32_t seed, float bellyZ = 0.25f) {
    float s1 = std::sin(p.y * 14.f + p.x * 13.f + 0.6f * std::sin(p.z * 9.f));
    float s2 = std::sin(p.y * 14.f - p.x * 13.f + 0.6f * std::sin(p.z * 9.f));
    float scales = smoothstep(0.15f, 0.9f, s1 * s2);
    float dOut = d;
    bool isBelly = p.z > bellyZ && std::fabs(p.x) < 0.55f;
    if (isBelly) {
        float scute = std::sin(p.y * 16.f);
        dOut += 0.009f * smoothstep(0.35f, 0.92f, scute);
    } else {
        dOut -= 0.008f * scales;
    }
    D r{dOut, isBelly ? m.belly : m.scale};
    if (!isBelly && (p.z < -0.10f || fbm(p * 4.5f, 2, seed) > 0.30f)) r.m = m.plate;
    return r;
}

// One crusty sea-barnacle: stubby volcano cone with a carved dark crater mouth.
D addBarnacle(D r, v3 p, v3 at, v3 dir, float rad, float h, const Mats& m) {
    v3 n = normalize(dir);
    v3 top = at + n * h;
    float cone = rcone(p, at - n * 0.04f, top, rad, rad * 0.46f);
    D b{cone, m.barnacle};
    b = Carve(b, sphere(p - (top + n * (rad * 0.14f)), rad * 0.42f), m.dark);
    return U(r, b);
}

// Jagged curved aquatic fin spine (thick enough for clean surface nets at 13mm voxel).
float finRay(v3 p, v3 a, v3 mid, v3 tip, float r0, float r1 = 0.022f) {
    return rcone3(p, a, mid, tip, r0, r0 * 0.68f, r1, 0.02f);
}

// ------------------------------------------------------------------ coiled lower body (root space)
// Massive 280-degree river serpent coil resting flat on y = 0 (submerged base in the flooded pit).
D coilBase(v3 p, const Mats& m) {
    float best = 1e9f;
    float along = 0.f;
    const int N = 22;
    auto pt = [](float u) -> v3 {
        // Sweeps from beneath center-rear around left, front-left, front-right, to rear-right
        float ang = mixf(-0.82f * PI, 0.72f * PI, u);
        float R = mixf(1.38f, 1.05f, u * 0.55f) + 0.18f * std::sin(u * 2.f * PI);
        float y = mixf(0.32f, 0.58f, smoothstep(0.15f, 0.85f, u)) + 0.10f * std::sin(u * 3.f * PI);
        return {R * std::sin(ang), y, R * std::cos(ang) * 0.92f - 0.10f};
    };
    auto rad = [](float u) -> float {
        return mixf(0.34f, 0.62f, smoothstep(0.0f, 0.78f, u)) * mixf(1.0f, 0.85f, smoothstep(0.82f, 1.0f, u));
    };
    v3 prev = pt(0);
    float rp = rad(0);
    for (int i = 1; i <= N; i++) {
        float u = i / (float)N;
        v3 cur = pt(u);
        float rc = rad(u);
        float s = rcone(p, prev, cur, rp, rc);
        if (s < best) {
            best = s;
            along = u;
        }
        prev = cur;
        rp = rc;
    }
    // Inner muscular base mound linking the coil up into mid_coil
    float mound = ellipsoid(p - v3(0, 0.44f, -0.14f), {0.86f, 0.58f, 0.84f});
    float d = smin(best, mound, 0.24f);
    // Flat waterline cut at y = 0 so the submerged lower coils rest flush on the pit floor
    d = std::max(d, -p.y);
    D r = leviathanSkin(d, p, m, 11u, 10.f);
    // Dorsal jagged fin-spines sweeping along the outer ridge of the coil
    for (int i = 2; i <= 18; i += 2) {
        float u = i / (float)N;
        v3 c = pt(u);
        float rr = rad(u);
        v3 out = normalize(v3(c.x, 0.95f, c.z));
        v3 base = c + v3(0, rr * 0.72f, 0);
        v3 tip = base + out * (0.28f + 0.16f * std::sin(u * PI)) + v3(0, 0.22f, 0);
        r = U(r, rcone(p, base, tip, 0.068f, 0.020f), m.barnacle);
        // Fin web connecting consecutive dorsal spines
        if (i < 18) {
            v3 c2 = pt((i + 2) / (float)N);
            v3 b2 = c2 + v3(0, rad((i + 2) / (float)N) * 0.65f, 0);
            r = U(r, rcone(p, base + v3(0, 0.10f, 0), b2 + v3(0, 0.10f, 0), 0.045f, 0.045f), m.fin);
        }
    }
    // Crusty barnacle clusters encrusted across the outer coil arcs
    static const float bu[] = {0.14f, 0.28f, 0.44f, 0.58f, 0.74f, 0.86f};
    for (int i = 0; i < 6; i++) {
        v3 c = pt(bu[i]);
        float rr = rad(bu[i]);
        v3 out = normalize(v3(c.x, 0.55f, c.z));
        v3 s = c + out * (rr * 0.82f);
        r = addBarnacle(r, p, s, out, 0.125f, 0.105f, m);
        r = addBarnacle(r, p, s + v3(0.11f, -0.05f, 0.08f), normalize(out + v3(0.2f, 0.2f, 0.1f)), 0.085f, 0.075f, m);
    }
    (void)along;
    r.d = std::max(r.d, -p.y);
    return r;
}

// Weathered ancient sunken stone-bronze shackle band gripping the coil base (team-neutral trim).
D teamBand(v3 p, const Mats& m) {
    v3 q = p - v3(0.05f, 0.52f, -0.14f);
    float ring = std::max(std::fabs(q.y) - 0.085f,
                          std::fabs(length(v2(q.x, q.z)) - 0.82f) - 0.065f);
    // Four heavy weathered lugs around the sunken shackle ring
    for (int i = 0; i < 4; i++) {
        float ang = PI * 0.25f + i * PI * 0.5f;
        v3 at{0.84f * std::cos(ang), 0.0f, 0.84f * std::sin(ang)};
        ring = std::min(ring, rbox(rot(q - at, v3(0, -ang / DEG, 0)), {0.095f, 0.125f, 0.11f}, 0.025f));
    }
    ring = std::max(ring, -p.y);
    return {ring, m.team};
}

// ------------------------------------------------------------------ tail tip (tail_tip space)
// Barbed river-leviathan tail sweep arcing out from the left-rear coil.
D tailTip(v3 p, const Mats& m) {
    float body = rcone3(p, {0.10f, 0.04f, 0.10f}, {-0.38f, 0.10f, -0.28f}, {-0.96f, 0.26f, -0.18f},
                        0.32f, 0.20f, 0.055f, 0.06f);
    D r = leviathanSkin(body, p, m, 19u, 10.f);
    // Huge sweeping jagged caudal fin-blade (reads crisply from top-down!)
    static const v2 fPoly[] = {{-0.20f, 0.08f}, {-0.55f, 0.58f}, {-0.72f, 0.42f}, {-1.12f, 0.72f},
                               {-1.38f, 0.34f}, {-1.05f, 0.16f}, {-1.26f, -0.05f}, {-0.50f, -0.04f}};
    v3 fp = rot(p, v3(0, -24, 0));
    float f2 = poly2(v2(fp.x, fp.y), fPoly, 8);
    float fd = extrude(f2 + 0.012f, fp.z, 0.036f) - 0.012f;
    r = U(r, fd, m.fin);
    // Bone fin-rays ribbing the caudal fin
    r = U(r, finRay(fp, {-0.26f, 0.10f, 0}, {-0.44f, 0.34f, 0}, {-0.56f, 0.58f, 0}, 0.038f, 0.018f), m.barnacle);
    r = U(r, finRay(fp, {-0.46f, 0.12f, 0}, {-0.80f, 0.40f, 0}, {-1.12f, 0.72f, 0}, 0.038f, 0.018f), m.barnacle);
    r = U(r, finRay(fp, {-0.62f, 0.14f, 0}, {-1.02f, 0.26f, 0}, {-1.38f, 0.34f, 0}, 0.035f, 0.018f), m.barnacle);
    return r;
}

// ------------------------------------------------------------------ rising trunk (mid_coil space)
D midCoil(v3 p, const Mats& m) {
    float d = rcone3(p, {0, 0.08f, -0.04f}, {0, 0.52f, 0.06f}, {0, 1.08f, 0.14f},
                     0.64f, 0.66f, 0.62f, 0.08f);
    // Armored lateral flanks
    v3 q = mirrorX(p);
    d = smin(d, ellipsoid(q - v3(0.45f, 0.42f, -0.04f), {0.36f, 0.56f, 0.52f}), 0.12f);
    D r = leviathanSkin(d, p, m, 23u, 0.36f);
    // Dorsal serrated fin-sail running up the spine
    static const v2 sail[] = {{-0.48f, -0.05f}, {-1.08f, 0.22f}, {-0.88f, 0.44f},
                              {-1.18f, 0.72f}, {-0.92f, 0.90f}, {-0.52f, 1.05f}};
    float s2 = poly2(v2(p.z, p.y), sail, 6);
    r = U(r, extrude(s2 + 0.014f, p.x, 0.038f) - 0.014f, m.fin);
    for (int i = 0; i < 3; i++) {
        float y = 0.18f + 0.32f * i;
        r = U(r, finRay(p, {0, y, -0.52f}, {0, y + 0.08f, -0.84f}, {0, y + 0.18f, -1.16f - 0.05f * i}, 0.055f, 0.022f), m.barnacle);
    }
    // Barnacles on the rising flanks
    r = addBarnacle(r, p, {0.68f, 0.36f, 0.08f}, {0.9f, 0.25f, 0.3f}, 0.13f, 0.11f, m);
    r = addBarnacle(r, p, {-0.64f, 0.62f, -0.14f}, {-0.85f, 0.3f, -0.3f}, 0.12f, 0.10f, m);
    return r;
}

// ------------------------------------------------------------------ colossal chest & Tide Ember cradle
D chestPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    // Towering broad armored leviathan ribcage + massive barnacled shoulder pauldrons
    float core = ellipsoid(p - v3(0, 0.34f, 0.06f), {0.88f, 0.68f, 0.68f});
    float shoulders = ellipsoid(q - v3(0.68f, 0.56f, -0.02f), {0.48f, 0.42f, 0.54f});
    float hump = ellipsoid(p - v3(0, 0.78f, -0.26f), {0.66f, 0.44f, 0.52f});
    float d = smin(smin(core, shoulders, 0.16f), hump, 0.15f);
    D r = leviathanSkin(d, p, m, 31u, 0.45f);

    // ---- TIDE EMBER CHEST SOCKET (angled up-forward so top-down camera sees it blazing!)
    v3 c = p - v3(0, 0.36f, 0.56f);
    // Carve a deep glowing socket crater right into the upper chest
    float crater = ellipsoid(rot(c, v3(-22, 0, 0)), {0.34f, 0.34f, 0.26f});
    r = Carve(r, crater, m.ember);
    // Glowing sea-green Voronoi fissures radiating from the Tide Ember across the chest plates!
    Cell v = voronoi(v3(c.x * 3.4f, c.y * 3.4f, 0.4f), 91u);
    float crack = (v.f2 - v.f1) / 6.5f - 0.015f - 0.022f * smoothstep(0.18f, 0.72f, length(v2(c.x, c.y)));
    float region = length(v2(c.x * 0.85f, c.y)) - 0.74f;
    float cut = std::max(std::max(crack, region), std::max(-(d + 0.06f), -(p.z - 0.18f)));
    r = Carve(r, cut, m.ember);

    // Six heavy curved dark-teal / bone rib-claws framing & cradling the Tide Ember
    for (int side : {-1, 1}) {
        for (int i = 0; i < 3; i++) {
            float y = 0.10f + 0.25f * i;
            v3 a{side * 0.58f, y - 0.06f, 0.42f};
            v3 b{side * 0.38f, y + 0.02f, 0.64f};
            v3 tip{side * 0.26f, y + 0.08f, 0.70f};
            r = U(r, rcone3(p, a, b, tip, 0.075f, 0.056f, 0.026f, 0.02f), m.plate);
        }
    }

    // Towering jagged dorsal fin-crest rising behind the shoulders (signature top-down boss silhouette!)
    static const v2 backFin[] = {{-0.54f, 0.06f}, {-1.32f, 0.34f}, {-1.04f, 0.62f},
                                 {-1.52f, 1.06f}, {-1.10f, 1.18f}, {-1.28f, 1.48f},
                                 {-0.64f, 1.24f}, {-0.38f, 0.96f}};
    float bf2 = poly2(v2(p.z, p.y), backFin, 8);
    r = U(r, extrude(bf2 + 0.016f, p.x, 0.044f) - 0.016f, m.fin);
    r = U(r, finRay(p, {0, 0.22f, -0.56f}, {0, 0.34f, -0.96f}, {0, 0.36f, -1.36f}, 0.065f, 0.024f), m.barnacle);
    r = U(r, finRay(p, {0, 0.56f, -0.58f}, {0, 0.84f, -1.06f}, {0, 1.08f, -1.56f}, 0.072f, 0.024f), m.barnacle);
    r = U(r, finRay(p, {0, 0.86f, -0.48f}, {0, 1.20f, -0.92f}, {0, 1.50f, -1.32f}, 0.062f, 0.024f), m.barnacle);

    // Sweeping lateral jagged shoulder fin-crests flaring outward on both sides!
    v3 sf = rot(q - v3(0.84f, 0.78f, -0.10f), v3(-16, -24, -28));
    static const v2 sFin[] = {{0.0f, -0.18f}, {0.42f, 0.02f}, {0.30f, 0.24f}, {0.72f, 0.56f},
                              {0.34f, 0.58f}, {0.46f, 0.86f}, {-0.08f, 0.42f}};
    float sf2 = poly2(v2(sf.x, sf.y), sFin, 7);
    r = U(r, extrude(sf2 + 0.014f, sf.z, 0.036f) - 0.014f, m.fin);
    r = U(r, finRay(sf, {0.0f, 0.02f, 0}, {0.36f, 0.28f, 0}, {0.74f, 0.58f, 0}, 0.052f, 0.022f), m.barnacle);
    r = U(r, finRay(sf, {0.0f, 0.26f, 0}, {0.22f, 0.56f, 0}, {0.46f, 0.88f, 0}, 0.048f, 0.022f), m.barnacle);

    // Heavy barnacle crusts on the massive shoulders
    r = addBarnacle(r, q, {0.82f, 0.82f, 0.16f}, {0.45f, 0.85f, 0.25f}, 0.16f, 0.14f, m);
    r = addBarnacle(r, q, {0.98f, 0.62f, 0.24f}, {0.75f, 0.50f, 0.40f}, 0.12f, 0.11f, m);
    r = addBarnacle(r, q, {0.64f, 0.94f, -0.06f}, {0.30f, 0.92f, -0.15f}, 0.13f, 0.11f, m);
    return r;
}

// The glowing Tide Ember itself (faceted sea-green crystal heart nestled in the chest cradle).
D emberPart(v3 p, const Mats& m) {
    v3 q = rot(p, v3(68, 0, 0));  // tilted upward so top-down camera catches its bright glow!
    float cr = crystal(q + v3(0, 0.16f, 0), 0.23f, 0.20f, 0.24f, 0.20f);
    float orb = sphere(p, 0.24f);
    float d = smin(cr, orb, 0.05f);
    D r{d, m.ember};
    if (length(p - v3(0, 0.04f, 0.08f)) < 0.17f) r.m = m.emberCore;
    return r;
}

// ------------------------------------------------------------------ sinuous hooded serpent neck
D neckPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float core = rcone3(p, {0, -0.16f, -0.08f}, {0, 0.34f, 0.12f}, {0, 0.84f, 0.36f},
                        0.48f, 0.40f, 0.34f, 0.08f);
    D r = leviathanSkin(core, p, m, 41u, 0.18f);

    // Flaring jagged cobra-like aquatic hood-fins framing BOTH sides of the neck (reads huge from top-down!)
    v3 hp = rot(q - v3(0.28f, 0.36f, 0.06f), v3(18, -16, -8));
    static const v2 hood[] = {{0.0f, -0.34f}, {0.42f, -0.18f}, {0.34f, 0.02f}, {0.68f, 0.24f},
                              {0.44f, 0.36f}, {0.56f, 0.56f}, {0.0f, 0.44f}};
    float h2 = poly2(v2(hp.x, hp.y), hood, 7);
    r = U(r, extrude(h2 + 0.014f, hp.z, 0.036f) - 0.014f, m.fin);
    r = U(r, finRay(hp, {0, -0.14f, 0}, {0.22f, -0.16f, 0}, {0.44f, -0.18f, 0}, 0.042f, 0.020f), m.barnacle);
    r = U(r, finRay(hp, {0, 0.08f, 0}, {0.34f, 0.16f, 0}, {0.70f, 0.25f, 0}, 0.048f, 0.022f), m.barnacle);
    r = U(r, finRay(hp, {0, 0.30f, 0}, {0.28f, 0.44f, 0}, {0.58f, 0.58f, 0}, 0.044f, 0.020f), m.barnacle);

    // Glowing sea-green bioluminescent gill vents along the throat sides
    for (int i = 0; i < 3; i++) {
        float y = 0.04f + 0.24f * i;
        float z = 0.16f + 0.10f * i;
        r = Carve(r, capsule(q, {0.22f, y + 0.06f, z}, {0.35f, y - 0.06f, z - 0.08f}, 0.036f), m.ember);
    }

    // Tall dorsal neck fin-crest continuing up into the head crown
    static const v2 nFin[] = {{-0.32f, -0.08f}, {-0.96f, 0.16f}, {-0.76f, 0.38f},
                              {-1.08f, 0.68f}, {-0.62f, 0.86f}, {-0.20f, 0.84f}};
    float nf2 = poly2(v2(p.z, p.y), nFin, 6);
    r = U(r, extrude(nf2 + 0.014f, p.x, 0.040f) - 0.014f, m.fin);
    r = U(r, finRay(p, {0, 0.14f, -0.36f}, {0, 0.18f, -0.68f}, {0, 0.18f, -1.00f}, 0.052f, 0.022f), m.barnacle);
    r = U(r, finRay(p, {0, 0.48f, -0.28f}, {0, 0.62f, -0.68f}, {0, 0.70f, -1.10f}, 0.056f, 0.022f), m.barnacle);
    return r;
}

// ------------------------------------------------------------------ colossal leviathan head & jaw
D headPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    // Broad ancient armored sea-serpent cranium + heavy fanged snout
    float cranium = ellipsoid(p - v3(0, 0.22f, 0.02f), {0.44f, 0.34f, 0.46f});
    float snout = rcone3(p, {0, 0.16f, 0.16f}, {0, 0.12f, 0.56f}, {0, 0.07f, 0.94f},
                         0.36f, 0.28f, 0.17f, 0.06f);
    snout = std::max(snout, -(p.y + 0.06f));
    float brow = capsule(q, {0.14f, 0.42f, 0.14f}, {0.38f, 0.36f, 0.46f}, 0.105f);
    float cheek = ellipsoid(q - v3(0.36f, 0.06f, 0.04f), {0.18f, 0.19f, 0.28f});
    float d = smin(smin(cranium, snout, 0.10f), brow, 0.07f);
    d = smin(d, cheek, 0.08f);
    D r = leviathanSkin(d, p, m, 53u, 10.f);
    // Hollow glowing sea-green upper maw
    r = Carve(r, ellipsoid(p - v3(0, -0.09f, 0.48f), {0.23f, 0.14f, 0.44f}), m.ember);

    // Towering swept-back crown crest of jagged fins + massive barnacled brow horns (reaches y ~ 4.6m!)
    r = U(r, finRay(q, {0.24f, 0.42f, -0.02f}, {0.42f, 0.78f, -0.34f}, {0.56f, 1.18f, -0.78f}, 0.105f, 0.026f), m.barnacle);
    // Jagged fin-sail stretching between the twin brow horns and central crown crest
    static const v2 cFin[] = {{-0.12f, 0.34f}, {-0.62f, 0.72f}, {-0.46f, 0.88f},
                              {-0.88f, 1.24f}, {-0.28f, 1.12f}, {0.18f, 0.62f}};
    float cf2 = poly2(v2(p.z, p.y), cFin, 6);
    r = U(r, extrude(cf2 + 0.016f, p.x, 0.044f) - 0.016f, m.fin);
    r = U(r, finRay(p, {0, 0.44f, -0.06f}, {0, 0.86f, -0.44f}, {0, 1.28f, -0.90f}, 0.078f, 0.024f), m.barnacle);
    // Swept jagged cheek fins flaring sideways
    r = U(r, finRay(q, {0.38f, 0.10f, -0.04f}, {0.64f, 0.22f, -0.28f}, {0.86f, 0.36f, -0.58f}, 0.068f, 0.022f), m.barnacle);
    // Snout bridge horn + barnacle crust on forehead
    r = U(r, rcone(p, {0, 0.22f, 0.80f}, {0, 0.44f, 0.74f}, 0.068f, 0.020f), m.barnacle);
    r = addBarnacle(r, p, {0.18f, 0.44f, 0.32f}, {0.3f, 0.9f, 0.2f}, 0.10f, 0.085f, m);
    r = addBarnacle(r, p, {-0.14f, 0.34f, 0.56f}, {-0.25f, 0.85f, 0.4f}, 0.09f, 0.08f, m);

    // Piercing GLOWING SEA-GREEN EYES (large & recessed under heavy brow so they shine from top-down!)
    r = Carve(r, ellipsoid(q - v3(0.32f, 0.26f, 0.34f), {0.115f, 0.082f, 0.125f}), m.dark);
    r = U(r, ellipsoid(q - v3(0.33f, 0.26f, 0.36f), {0.078f, 0.056f, 0.085f}), m.emberCore);
    // Secondary smaller bioluminescent abyssal eye-spot behind main eye
    r = U(r, sphere(q - v3(0.37f, 0.21f, 0.18f), 0.042f), m.ember);

    // Wicked curved ivory sea-serpent upper fangs
    for (int i = 0; i < 4; i++) {
        float z = 0.34f + 0.17f * i;
        float x = mixf(0.28f, 0.14f, i / 3.f);
        float len = (i == 2) ? 0.19f : 0.135f;
        r = U(r, rcone(q, {x, -0.02f, z}, {x * 0.92f, -0.02f - len, z + 0.025f}, 0.044f, 0.015f), m.barnacle);
    }
    return r;
}

D jawPart(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float base = rcone3(p, {0, 0.02f, 0.04f}, {0, -0.08f, 0.42f}, {0, -0.05f, 0.82f},
                        0.30f, 0.24f, 0.14f, 0.045f);
    base = std::max(base, p.y - 0.06f);
    float chin = ellipsoid(p - v3(0, -0.14f, 0.46f), {0.24f, 0.15f, 0.36f});
    float d = smin(base, chin, 0.06f);
    D r = leviathanSkin(d, p, m, 61u, 10.f);
    // Glowing sea-green inner maw floor
    r = Carve(r, ellipsoid(p - v3(0, 0.07f, 0.40f), {0.19f, 0.09f, 0.38f}), m.ember);
    // Jagged chin-fin spurs & barnacle under chin
    r = U(r, finRay(q, {0.14f, -0.14f, 0.38f}, {0.24f, -0.28f, 0.28f}, {0.34f, -0.44f, 0.12f}, 0.048f, 0.018f), m.barnacle);
    r = U(r, rcone(p, {0, -0.16f, 0.68f}, {0, -0.34f, 0.56f}, 0.058f, 0.018f), m.barnacle);
    // Lower fangs
    for (int i = 0; i < 3; i++) {
        float z = 0.30f + 0.19f * i;
        float x = mixf(0.22f, 0.11f, i / 2.f);
        r = U(r, rcone(q, {x, 0.02f, z}, {x * 0.90f, 0.14f, z + 0.02f}, 0.036f, 0.014f), m.barnacle);
    }
    return r;
}

// ------------------------------------------------------------------ heavy finned clawed forelimbs (right side; left mirrors X)
D upperArmPart(v3 p, const Mats& m, uint32_t seed) {
    float d = rcone3(p, {0, 0.06f, 0}, {0.16f, -0.36f, 0.06f}, {0.16f, -0.78f, 0.14f},
                     0.30f, 0.28f, 0.22f, 0.06f);
    D r = leviathanSkin(d, p, m, seed, 10.f);
    // Sweeping outer jagged elbow fin + barnacle cluster
    r = U(r, finRay(p, {0.22f, -0.28f, -0.06f}, {0.48f, -0.22f, -0.24f}, {0.70f, -0.10f, -0.44f}, 0.058f, 0.022f), m.barnacle);
    r = U(r, finRay(p, {0.20f, -0.56f, -0.02f}, {0.44f, -0.58f, -0.20f}, {0.64f, -0.54f, -0.36f}, 0.052f, 0.020f), m.barnacle);
    r = addBarnacle(r, p, {0.24f, -0.14f, 0.16f}, {0.75f, 0.2f, 0.6f}, 0.11f, 0.095f, m);
    return r;
}

D forearmPart(v3 p, const Mats& m, uint32_t seed) {
    float d = rcone3(p, {0, 0.05f, 0}, {0.06f, -0.36f, 0.08f}, {0, -0.74f, 0.12f},
                     0.24f, 0.25f, 0.20f, 0.055f);
    D r = leviathanSkin(d, p, m, seed, 10.f);
    // Wide jagged pectoral forearm fin-blade sweeping backward/outward
    static const v2 fBlade[] = {{0.10f, -0.04f}, {0.62f, -0.14f}, {0.46f, -0.34f},
                                {0.68f, -0.54f}, {0.44f, -0.68f}, {0.12f, -0.68f}};
    v3 fp = rot(p, v3(0, -24, 0));
    float f2 = poly2(v2(fp.x, fp.y), fBlade, 6);
    r = U(r, extrude(f2 + 0.014f, fp.z, 0.036f) - 0.014f, m.fin);
    r = U(r, finRay(fp, {0.14f, -0.12f, 0}, {0.38f, -0.13f, 0}, {0.64f, -0.14f, 0}, 0.046f, 0.020f), m.barnacle);
    r = U(r, finRay(fp, {0.14f, -0.44f, 0}, {0.42f, -0.49f, 0}, {0.70f, -0.54f, 0}, 0.046f, 0.020f), m.barnacle);
    // Glowing bioluminescent streak along outer forearm
    r = Carve(r, capsule(p, {0.18f, -0.16f, 0.14f}, {0.14f, -0.58f, 0.20f}, 0.034f), m.ember);
    return r;
}

D clawPart(v3 p, const Mats& m, uint32_t seed) {
    // Huge 3-taloned webbed leviathan claw hand
    float palm = ellipsoid(p - v3(0, -0.14f, 0.08f), {0.26f, 0.18f, 0.24f});
    D r = leviathanSkin(palm, p, m, seed, 10.f);
    // Webbing membrane between digits
    static const v2 web[] = {{-0.28f, -0.18f}, {-0.34f, -0.46f}, {0.0f, -0.54f}, {0.34f, -0.46f}, {0.28f, -0.18f}};
    v3 wp = rot(p - v3(0, 0, 0.16f), v3(28, 0, 0));
    float w2 = poly2(v2(wp.x, wp.y), web, 5);
    r = U(r, extrude(w2 + 0.012f, wp.z, 0.030f) - 0.012f, m.fin);
    // Three colossal hooked bone talons
    static const float xs[3] = {-0.22f, 0.0f, 0.22f};
    static const float zs[3] = {0.20f, 0.28f, 0.20f};
    for (int i = 0; i < 3; i++) {
        v3 a{xs[i] * 0.7f, -0.16f, zs[i] * 0.6f};
        v3 b{xs[i] * 1.15f, -0.40f, zs[i] + 0.16f};
        v3 tip{xs[i] * 1.25f, -0.58f, zs[i] + 0.24f};
        r = U(r, rcone3(p, a, b, tip, 0.072f, 0.052f, 0.018f, 0.016f), m.barnacle);
    }
    return r;
}
}  // namespace

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 28;
    a.anchor = {96, 130};
    a.worldHeight = 156;
    a.lineDepth = 0.15f;
    a.modelHeight = 4.6f;
    a.triBudget = 10500;
    a.texSize = 1024;
    a.voxel = 0.014f;
    a.meshVoxel = 0.016f;
    a.meshErr = 0.07f;
    a.aoRadius = 0.28f;
    a.teamColor = rgb(0x6b8a84);  // weathered sunken river-slate neutral trim

    Mats m;
    // Barnacled dark-teal scales (balanced so both 3D glTF and 2D ray-marched sprites read rich dark-teal, not charcoal)
    Material sc = skin(rgb(0x29626b), rgb(0x163d45));
    sc.vary = 0.38f;
    sc.varyScale = 4.5f;
    sc.grain = 0.08f;
    sc.grainScale = 80.f;
    sc.spec = 0.22f;
    sc.gloss = 24.f;
    sc.edge = 0.44f;
    sc.top = rgb(0x438e86);
    sc.topAmt = 0.26f;
    m.scale = a.mat(sc);

    Material pl = skin(rgb(0x1b4650), rgb(0x102d35));
    pl.spec = 0.26f;
    pl.gloss = 30.f;
    pl.edge = 0.50f;
    pl.top = rgb(0x34726e);
    pl.topAmt = 0.22f;
    m.plate = a.mat(pl);

    Material bl = skin(rgb(0x44807c), rgb(0x2b5a5c));
    bl.spec = 0.16f;
    bl.gloss = 18.f;
    m.belly = a.mat(bl);

    Material bn = stone(rgb(0xccc7ac), rgb(0x888672));
    bn.spec = 0.16f;
    bn.gloss = 16.f;
    bn.edge = 0.54f;
    bn.grain = 0.10f;
    m.barnacle = a.mat(bn);

    Material fn = skin(rgb(0x2c8a7e), rgb(0x195656));
    fn.wrap = 0.45f;
    fn.edge = 0.54f;
    fn.spec = 0.20f;
    fn.gloss = 22.f;
    fn.top = rgb(0x5ad0b2);
    fn.topAmt = 0.38f;
    m.fin = a.mat(fn);

    m.ember = a.mat(glow(rgb(0x30ffb0), 2.25f, 1.0f, true));
    m.emberCore = a.mat(glow(rgb(0xa8ffe4), 2.95f, 1.0f, true));
    m.dark = a.mat(flat(rgb(0x0a1316)));

    Material tm = stone(rgb(0xcfcfcf), rgb(0x8e8e8e));
    tm.team = true;
    m.team = a.mat(tm);

    // ---- skeleton (14 bones: coiled pit serpent-beast with broad clawed fin-arms & Tide Ember)
    a.bone("root", "", {0, 0, 0});
    a.bone("tail_tip", "root", {-0.88f, 0.34f, -0.96f});
    a.bone("mid_coil", "root", {0, 0.72f, -0.14f});
    a.bone("chest", "mid_coil", {0, 0.96f, 0.14f});
    a.bone("ember", "chest", {0, 0.36f, 0.64f});
    a.bone("neck", "chest", {0, 0.86f, 0.10f});
    a.bone("head", "neck", {0, 0.78f, 0.36f});
    a.bone("jaw", "head", {0, -0.10f, 0.08f});
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.bone("arm" + x, "chest", {s * 0.90f, 0.50f, 0.08f});
        a.bone("fore" + x, "arm" + x, {s * 0.16f, -0.78f, 0.14f});
        a.bone("claw" + x, "fore" + x, {0, -0.74f, 0.12f});
    }

    // ---- parts (generous bounds so nothing pokes out or leaves open edges)
    a.part("coil_base", "root", {-2.15f, -0.05f, -2.15f}, {2.15f, 1.72f, 2.05f},
           [=](v3 p) { return coilBase(p, m); }, 0, 0.10f);
    a.part("team_band", "root", {-1.15f, -0.04f, -1.30f}, {1.25f, 0.78f, 1.05f},
           [=](v3 p) { return teamBand(p, m); }, 2).team = true;
    a.part("tail_tip", "tail_tip", {-1.62f, -0.36f, -0.88f}, {0.50f, 0.96f, 0.66f},
           [=](v3 p) { return tailTip(p, m); }, 1);
    a.part("mid_coil", "mid_coil", {-0.98f, -0.66f, -1.38f}, {0.98f, 1.78f, 0.92f},
           [=](v3 p) { return midCoil(p, m); }, 0, 0.10f);
    a.part("chest", "chest", {-1.95f, -0.48f, -1.78f}, {1.95f, 1.85f, 1.05f},
           [=](v3 p) { return chestPart(p, m); }, 0, 0.10f);
    a.part("ember", "ember", {-0.38f, -0.38f, -0.38f}, {0.38f, 0.38f, 0.38f},
           [=](v3 p) { return emberPart(p, m); }, 3);
    a.part("neck", "neck", {-1.22f, -0.74f, -1.32f}, {1.22f, 1.32f, 0.86f},
           [=](v3 p) { return neckPart(p, m); }, 0, 0.08f);
    a.part("head", "head", {-1.02f, -0.36f, -1.12f}, {1.02f, 1.46f, 1.22f},
           [=](v3 p) { return headPart(p, m); }, 1);
    a.part("jaw", "jaw", {-0.48f, -0.56f, -0.34f}, {0.48f, 0.26f, 0.98f},
           [=](v3 p) { return jawPart(p, m); }, 4);
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        a.part("arm" + x, "arm" + x, {-0.88f, -1.08f, -0.62f}, {0.88f, 0.42f, 0.52f},
               [=](v3 p) { return upperArmPart(mir(p), m, s > 0 ? 71u : 73u); }, 0, 0.06f);
        a.part("fore" + x, "fore" + x, {-0.86f, -0.98f, -0.50f}, {0.86f, 0.34f, 0.56f},
               [=](v3 p) { return forearmPart(mir(p), m, s > 0 ? 79u : 83u); }, 0, 0.05f);
        a.part("claw" + x, "claw" + x, {-0.46f, -0.74f, -0.28f}, {0.46f, 0.18f, 0.66f},
               [=](v3 p) { return clawPart(mir(p), m, s > 0 ? 89u : 97u); }, 1);
    }

    // ---- base menacing coiled stance (upright enough that chest Tide Ember + eyes shine from top-down!)
    auto stance = [&](float breath, float phase) {
        Pose p = a.pose();
        Sym s{a, p};
        float sw = std::sin(phase * 2.f * PI);
        float cw = std::cos(phase * 2.f * PI);
        s.r("mid_coil", 2 - 4 * breath, 5 * sw, 3 * sw);
        s.r("chest", 2 - 4 * breath, 6 * sw, -2 * sw);
        s.r("neck", -10 + 4 * breath, -8 * sw, 2 * sw);
        s.r("head", 4 + 3 * breath, 10 * sw, -3 * sw);
        s.r("jaw", 10 + 6 * breath, 0, 0);
        // Tide Ember gently breathes/thrums in its chest cradle
        s.t("ember", 0, 0.03f * breath, 0.05f * breath);
        s.r("ember", 0, 12 * sw, 0);
        // Heavy clawed fin-arms held poised and menacing out over the flooded pit
        s.rs("arm", 1, -18 - 4 * breath, -12, 28 + 4 * breath);
        s.rs("fore", 1, -48 + 4 * breath, 8, -12);
        s.rs("claw", 1, 18, 0, -10);
        s.rs("arm", -1, -22 - 4 * breath, -10, 30 + 4 * breath);
        s.rs("fore", -1, -44 + 4 * breath, 6, -12);
        s.rs("claw", -1, 16, 0, -10);
        // Caudal tail fin gently undulating above the water surface
        s.r("tail_tip", 4 * cw, 12 * sw, 4 * sw);
        p.glow = 0.85f + 0.65f * breath;
        return p;
    };

    // ---- 1. idle (14f @ 8fps, loop): slow serpentine sway, breathing chest glow
    {
        Clip& c = a.clip("idle", 14, 8, true);
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f;
            float br = 0.5f + 0.5f * std::sin(t * 2.f * PI);
            c.keys.push_back({t, stance(br, t)});
        }
    }

    // ---- 2. bite (12f @ 16fps, once, release 6): coils neck back with wide jaws, snaps forward biting down
    {
        Clip& c = a.clip("bite", 12, 16, false, 6);
        Pose p0 = stance(0.3f, 0);
        Pose coil = stance(0.9f, 0);
        {
            Sym s{a, coil};
            s.r("mid_coil", -12, -10, -4).r("chest", -14, -12, -4);
            s.r("neck", -24, 8, 0).r("head", 20, 10, 0).r("jaw", 56, 0, 0);
            s.both("arm", -30, -18, 38).both("fore", -58, 12, -16).both("claw", 20, 0, -12);
            s.r("tail_tip", 6, -16, 4);
            coil.glow = 1.6f;
        }
        Pose lunge = stance(0.8f, 0);
        {
            Sym s{a, lunge};
            s.r("mid_coil", 18, 8, 2).r("chest", 22, 10, 2);
            s.r("neck", 14, -6, 0).r("head", -14, -6, 0).r("jaw", 4, 0, 0);
            s.both("arm", -28, 10, 42).both("fore", -46, 6, -12).both("claw", 4, 0, -8);
            s.t("ember", 0, 0.02f, 0.07f);
            s.r("tail_tip", 10, 22, 6);
            lunge.glow = 2.1f;
        }
        Pose wrench = lunge;
        Sym{a, wrench}.r("head", -12, 14, 10).r("jaw", 12, 0, 0);
        wrench.glow = 1.7f;
        c.keys = {
            {0.f, p0},
            {3.5f / 11, coil, 0.7f, 2.6f},
            {6.f / 11, lunge, 0.f, 0.9f},
            {8.f / 11, wrench, 0.5f},
            {1.f, p0, 1.f},
        };
    }

    // ---- 3. slam (14f @ 14fps, once, release 8): rears towering high overhead, crashes down onto the pit floor!
    {
        Clip& c = a.clip("slam", 14, 14, false, 8);
        Pose p0 = stance(0.3f, 0);
        Pose rear = a.pose();
        {
            Sym s{a, rear};
            // Towers high up out of the pit, both colossal clawed fin-arms raised overhead
            s.r("mid_coil", -18, 0, 0).r("chest", -22, 0, 0);
            s.r("neck", -16, 0, 0).r("head", -18, 0, 0).r("jaw", 52, 0, 0);
            s.t("ember", 0, 0.06f, 0.08f);
            s.both("arm", -124, -14, 28).both("fore", -28, 8, -14).both("claw", 16, 0, -8);
            s.r("tail_tip", 12, -18, 6);
            rear.glow = 2.3f;
        }
        Pose crash = a.pose();
        {
            Sym s{a, crash};
            // Crashes torso, jaws, and both colossal claws straight down to smash the water surface (y >= 0!)
            s.r("mid_coil", 28, 0, 0).r("chest", 28, 0, 0);
            s.r("neck", 14, 0, 0).r("head", -24, 0, 0).r("jaw", 38, 0, 0);
            s.t("ember", 0, 0.02f, 0.10f);
            s.both("arm", -62, 16, 40).both("fore", -52, 0, -14).both("claw", -16, 0, -8);
            s.r("tail_tip", 18, 24, 8);
            crash.glow = 2.8f;
        }
        Pose rebound = crash;
        {
            Sym s{a, rebound};
            s.r("mid_coil", 20, 0, 0).r("chest", 22, 0, 0).r("head", -16, 0, 0).r("jaw", 22, 0, 0);
            s.both("arm", -50, 12, 36).both("fore", -46, 0, -14).both("claw", -6, 0, -8);
            rebound.glow = 2.0f;
        }
        c.keys = {
            {0.f, p0},
            {4.5f / 13, rear, 0.6f},
            {6.f / 13, rear, 1.f, 2.8f},
            {8.f / 13, crash, 0.f, 0.8f},
            {10.f / 13, rebound, 0.5f},
            {1.f, p0, 1.f},
        };
    }

    // ---- 4. shockwave (14f @ 14fps, once, release 7): coils tight charging energy, then bursts into a wide radial roar!
    {
        Clip& c = a.clip("shockwave", 14, 14, false, 7);
        Pose p0 = stance(0.3f, 0);
        Pose charge = a.pose();
        {
            Sym s{a, charge};
            // Hunches tightly inward over the Tide Ember gathering power
            s.r("mid_coil", 24, 0, 0).r("chest", 28, 0, 0);
            s.r("neck", 14, 0, 0).r("head", 24, 0, 0).r("jaw", 14, 0, 0);
            s.t("ember", 0, 0.0f, -0.02f);
            s.both("arm", -42, 24, 8).both("fore", -68, -14, -18).both("claw", 28, 0, 14);
            s.r("tail_tip", 4, -20, 4);
            charge.glow = 1.9f;
        }
        Pose pulse = a.pose();
        {
            Sym s{a, pulse};
            // Radial pulse burst: torso thrust proud, fin-arms flung wide out to both sides, Tide Ember blazing, jaws roaring skyward!
            s.r("mid_coil", -14, 0, 0).r("chest", -20, 0, 0);
            s.r("neck", -24, 0, 0).r("head", -30, 0, 0).r("jaw", 64, 0, 0);
            s.t("ember", 0, 0.08f, 0.16f);
            s.r("ember", 0, 45, 0);
            s.both("arm", 18, -36, 78).both("fore", -14, -16, 12).both("claw", -12, 0, 14);
            s.r("tail_tip", 14, 30, 8);
            pulse.glow = 3.5f;
        }
        Pose sustain = pulse;
        {
            Sym s{a, sustain};
            s.r("head", -26, 8, 6).r("jaw", 58, 0, 0);
            s.both("arm", 22, -40, 84).both("fore", -10, -18, 14);
            s.r("ember", 0, 90, 0);
            sustain.glow = 3.1f;
        }
        c.keys = {
            {0.f, p0},
            {4.f / 13, charge, 0.7f},
            {5.f / 13, charge, 1.f, 2.8f},
            {7.f / 13, pulse, 0.f},
            {9.5f / 13, sustain, 0.5f},
            {1.f, p0, 1.f},
        };
    }

    // ---- 5. roar (12f @ 12fps, once, release 5): menacing aggro threat display
    {
        Clip& c = a.clip("roar", 12, 12, false, 5);
        Pose p0 = stance(0.3f, 0);
        Pose gather = stance(0.7f, 0);
        {
            Sym s{a, gather};
            s.r("mid_coil", 16, 0, 0).r("chest", 16, 0, 0).r("neck", 8, 0, 0).r("head", 14, 0, 0).r("jaw", 18, 0, 0);
            s.both("arm", -26, 8, 22).both("fore", -58, 6, -12);
            gather.glow = 1.6f;
        }
        Pose roarA = a.pose();
        {
            Sym s{a, roarA};
            s.r("mid_coil", -14, -6, -3).r("chest", -18, -8, -3);
            s.r("neck", -20, 6, 0).r("head", -26, 8, -4).r("jaw", 62, 0, 0);
            s.t("ember", 0, 0.06f, 0.12f);
            s.both("arm", -18, -28, 62).both("fore", -36, -10, -4).both("claw", 12, 0, 8);
            s.r("tail_tip", 10, -24, 6);
            roarA.glow = 2.7f;
        }
        Pose roarB = roarA;
        {
            Sym s{a, roarB};
            s.r("mid_coil", -12, 6, 3).r("chest", -16, 8, 3);
            s.r("neck", -18, -8, 0).r("head", -24, -10, 5).r("jaw", 56, 0, 0);
            s.both("arm", -14, -32, 68).both("fore", -30, -12, -2);
            s.r("tail_tip", 12, 22, 6);
            roarB.glow = 2.5f;
        }
        c.keys = {
            {0.f, p0},
            {2.5f / 11, gather, 0.6f, 2.0f},
            {5.f / 11, roarA, 0.2f},
            {7.5f / 11, roarB, 0.3f},
            {9.f / 11, roarA, 0.4f},
            {1.f, p0, 1.f},
        };
    }

    // ---- 6. death (16f @ 12fps, once): violent thrash, collapses heavy into the flooded pit water (y >= 0!)
    {
        Clip& c = a.clip("death", 16, 12, false);
        Pose p0 = stance(0.3f, 0);
        Pose stagger = a.pose();
        {
            Sym s{a, stagger};
            s.r("mid_coil", -18, 14, -10).r("chest", -16, 16, -12);
            s.r("neck", -20, -14, -8).r("head", -26, 12, -14).r("jaw", 54, 0, 0);
            s.t("ember", 0, 0.05f, 0.08f);
            s.rs("arm", 1, -48, -22, 54).rs("fore", 1, -34, 0, -12).rs("claw", 1, 18, 0, 0);
            s.rs("arm", -1, -24, -14, 42).rs("fore", -1, -48, 0, -10).rs("claw", -1, 14, 0, 0);
            s.r("tail_tip", 14, 24, 10);
            stagger.glow = 1.9f;
        }
        Pose buckle = a.pose();
        {
            Sym s{a, buckle};
            s.r("mid_coil", 18, 12, 12).r("chest", 20, 10, 14);
            s.r("neck", 16, -10, 10).r("head", 10, -10, 12).r("jaw", 42, 0, 0);
            s.t("ember", 0, 0.0f, 0.04f);
            s.rs("arm", 1, -40, 6, 48).rs("fore", 1, -44, 0, -10).rs("claw", 1, 6, 0, 0);
            s.rs("arm", -1, -34, -8, 44).rs("fore", -1, -46, 0, -8).rs("claw", -1, 6, 0, 0);
            s.r("tail_tip", 6, -14, 4);
            buckle.glow = 0.85f;
        }
        Pose splash = a.pose();
        {
            Sym s{a, splash};
            // Upper trunk & head collapse heavily forward-left to rest flat ON the pit water surface (y >= 0!)
            s.r("mid_coil", 28, 14, 14);
            s.r("chest", 24, 10, 12);
            s.r("neck", 14, -18, 10);
            s.r("head", -26, -14, 18);
            s.r("jaw", 26, 0, 0);
            s.t("ember", 0, -0.02f, 0.02f);
            // Forelimbs splayed slackly on the water surface (angled so claws rest flat at y >= 0)
            s.rs("arm", 1, -84, -22, 60).rs("fore", 1, -34, 0, 12).rs("claw", 1, -28, 0, 12);
            s.rs("arm", -1, -90, -24, 70).rs("fore", -1, -42, 0, 16).rs("claw", -1, -32, 0, 14);
            s.r("tail_tip", 2, -10, 0);
            splash.glow = 0.25f;
        }
        Pose settled = splash;
        {
            Sym s{a, settled};
            s.r("mid_coil", 30, 16, 15).r("chest", 26, 12, 13);
            s.r("head", -24, -18, 22).r("jaw", 30, 0, 0);
            s.r("tail_tip", 0, -14, 0);
            settled.glow = 0.14f;
        }
        c.keys = {
            {0.f, p0},
            {2.5f / 15, stagger, 0.6f},
            {5.5f / 15, buckle, 0.4f, 1.2f},
            {9.5f / 15, splash, 0.7f},
            {12.f / 15, settled, 0.8f},
            {1.f, settled, 1.f},
        };
    }
}
FORGE_ASSET("boss_tharvok", build);
