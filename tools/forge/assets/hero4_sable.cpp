// hero4 - Mortessa, the Veiled Blade. A lithe killer in a long low lunge: a peaked hood raked back over a
// half mask and two violet eyes, swept leaf spaulders (the left one larger), a fitted plum cuirass of
// overlapping chevrons, split coat tails, and two crescent daggers as long as her legs. The daggers are
// carried flat, so both blades read from the match camera. Twin scarf tails stream behind her on chains
// of arc-curled links. Palette: violet, plum, silver. Team accent: the scarf.
#include <memory>
#include "kit_mkt.h"
using namespace mkt;

namespace {
struct Mats {
    int skin, eye, shade, hood, hoodDk, hoodHi, plum, plumDk, leather, strap, plate, plateHi, trim, rim, steel, fuller, edge, glow, team, teamDk;
};

// ------------------------------------------------------------------ head
D face(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, .105f, 0), {.098f, .118f, .108f});
    d = smin(d, ellipsoid(p - v3(0, .035f, .04f), {.07f, .07f, .072f}), .03f);
    d = smin(d, rcone(p, {0, .105f, .1f}, {0, .062f, .118f}, .012f, .013f), .014f);
    d = smax(d, -ellipsoid(rot(q - v3(.042f, .1f, .118f), {0, 0, 12}), {.034f, .016f, .022f}), .008f);
    D r{d, m.skin};
    r = Paint(r, ellipsoid(rot(q - v3(.046f, .104f, .09f), {0, 0, 14}), {.06f, .032f, .06f}), m.shade);
    v3 e = rot(q - v3(.046f, .102f, .097f), {0, 24, 20});
    r = U(r, std::max(ellipsoid(e, {.038f, .019f, .017f}), e.y - .006f), m.eye);
    // half mask: a keeled steel-edged veil from the bridge of the nose to under the chin
    float mk = smin(ellipsoid(p - v3(0, .03f, .046f), {.077f, .078f, .079f}), rcone(p, {0, .085f, .112f}, {0, -.005f, .112f}, .02f, .02f), .03f);
    float top = p.y - .083f + .25f * q.x;
    mk = std::max(mk, top);
    D v{mk, top > -.012f ? m.trim : std::fabs(q.x) < .005f ? m.hoodHi : m.plumDk};
    return U(r, v);
}

D hood(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    // Crown drawn back into a raked peak. A keel runs from the brow to the tip.
    float crown = ellipsoid(p - v3(0, .115f, -.018f), {.15f, .17f, .165f});
    crown = smax(crown, (p.y - .262f + .85f * q.x + .12f * std::fabs(p.z + .03f)) * .74f, .03f);
    float peak = smin(rcone(p, {0, .19f, -.06f}, {0, .262f, -.2f}, .095f, .05f), rcone(p, {0, .262f, -.2f}, {0, .262f, -.36f}, .05f, .006f), .03f);
    peak = smax(peak, (p.y - .302f + .9f * q.x) * .74f, .012f);
    float cheek = rcone(q, {.085f, .1f, .03f}, {.07f, -.09f, .06f}, .07f, .05f);
    float nape = ellipsoid(p - v3(0, -.03f, -.045f), {.135f, .13f, .125f});
    float o = smin(smin(crown, peak, .045f), smin(cheek, nape, .04f), .05f);
    float a = std::atan2(q.x, -p.z);
    float fold = std::sin(a * 6.5f + 5 * p.y) * smoothstep(.24f, .02f, p.y);
    o -= .005f * fold;
    // brow beak: the hem comes to a point above the eyes
    float beak = rcone(p, {0, .21f, .06f}, {0, .19f, .165f}, .06f, .008f);
    beak = smax(beak, -(p.y - .168f + .35f * q.x), .01f);
    o = smin(o, beak, .035f);
    float arch = std::max(q.x - .088f + .13f * std::max(p.y - .07f, 0.f), .82f * (p.y - .185f) + .57f * q.x);
    arch = std::max(arch, -.1f - p.y + .75f * q.x);
    float cut = std::max(arch, -.02f - p.z);
    D r{std::max(o, -cut), fold > .55f ? m.hoodHi : fold < -.55f ? m.hoodDk : m.hood};
    if (q.x < .008f && p.y > .16f) r.m = m.trim;
    if (arch < .03f && p.z > .02f) r.m = arch < .006f ? m.shade : m.trim;
    r = U(r, std::max(ellipsoid(p - v3(0, .08f, -.01f), {.122f, .15f, .128f}), p.z - .035f), m.shade);
    return r;
}

// ------------------------------------------------------------------ torso
D cuirass(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, .06f, -.006f), {.158f, .17f, .112f});
    d = smin(d, ellipsoid(rot(q - v3(.06f, .062f, .062f), {0, 0, -14}), {.066f, .068f, .06f}), .03f);
    d = smin(d, rcone(q, {.03f, .165f, -.012f}, {.175f, .165f, -.008f}, .07f, .06f), .04f);
    d = smin(d, rcone(p, {0, .12f, -.01f}, {0, .25f, .01f}, .085f, .062f), .03f);
    // three scalloped lames sweeping down to a point
    float v = p.y - .55f * q.x;
    float seam = std::min(std::fabs(v + .052f), std::fabs(v - .022f));
    float neckline = p.y - .105f - .62f * q.x;
    d -= .006f * smoothstep(.016f, .004f, seam) + .006f * smoothstep(.016f, .006f, std::fabs(neckline));
    int mat = v < -.052f ? m.leather : v < .022f ? m.plate : m.plum;
    if (seam < .009f) mat = m.trim;
    if (neckline > 0) mat = m.plumDk;
    if (std::fabs(neckline) < .01f && p.z > -.02f) mat = m.trim;
    if (p.z < -.02f) mat = std::fabs(p.x) < .016f ? m.trim : seam < .009f ? m.strap : m.plum;
    D r{d, mat};
    r = U(r, gem(p - v3(0, .1f, .125f), .026f, .042f, m.trim, m.glow));
    return r;
}
D stays(v3 p, const Mats& m) {
    v3 q{p.x, p.y, p.z * 1.28f};
    float t = sat((p.y + .06f) / .26f);
    float d = length(v2(q.x, q.z)) - (.118f + .03f * sq(2 * t - 1));
    d = smax(d, std::max(-p.y - .12f, p.y - .24f), .05f) * .8f;
    float v = p.y - .6f * std::fabs(p.x);
    float w = v * 13 - std::floor(v * 13);                                // overlapping chevron lames
    d -= .006f * (1 - w);
    return {d, std::fabs(p.x) < .011f && p.z > 0 ? m.trim : w > .86f ? m.strap : m.plum};
}
// Hooded capelet over the collarbones, its hem cut into long points.
D mantle(v3 p, const Mats& m) {
    float r = length(v2(p.x * .9f, p.z * 1.14f));
    float a = std::atan2(p.x, p.z);
    float c = std::cos(a + .2f);
    float hem = .1f - (c > 0 ? .13f : .19f) * c * c * std::fabs(c) + .012f * std::sin(a * 8 + 1);
    float u = sat((.29f - p.y) / .26f);
    float fold = std::cos(a * 8 + 1.2f * std::sin(p.y * 14));
    float prof = .098f + .17f * std::pow(u, .95f) + .012f * fold * u;
    float sh = std::fabs(r - prof + .012f) * .72f - .012f;
    float d = std::max(sh, std::max(p.y - .3f, (hem - p.y) * .7f));
    float core = std::max(r - prof + .02f, std::max(p.y - .29f, .15f - p.y)) * .72f;
    float up = p.y - hem;
    int mat = up < .012f ? m.trim : up < .04f ? m.hoodHi : fold < -.86f ? m.hoodDk : m.hood;
    return U(D{d, mat}, core, m.hoodDk);
}
// The scarf itself: two fat crossing coils and a knot behind the left shoulder.
D scarf(v3 p, const Mats& m) {
    v3 a = rot(p - v3(0, .0f, .006f), {12, 0, 9});
    v3 b = rot(p - v3(0, .042f, .008f), {18, 0, -8});
    auto coil = [](v3 q, float R, float r, float k) {
        float ang = std::atan2(q.x, q.z);
        float rad = length(v2(q.x, q.z * 1.1f)) - R;
        float tw = std::sin(ang * 5 + q.y * 60 + k) * .0045f;
        return (length(v2(rad, q.y * .8f)) - r - tw) * .85f;
    };
    float d = smin(coil(a, .108f, .04f, 0), coil(b, .092f, .034f, 2), .008f);
    float knot = ellipsoid(rot(p - v3(-.045f, .012f, -.125f), {0, 0, 25}), {.055f, .042f, .042f});
    d = smin(d, knot, .012f);
    float ang = std::atan2(p.x, p.z);
    return {d, std::sin(ang * 5 + a.y * 60) < -.72f ? m.teamDk : m.team};
}

// Scarf tail: global parameter T runs 0..1 over the whole chain, so neighbouring links share their
// cross-section at every joint.
constexpr int TAIL = 5;
constexpr float TL = .3f;
struct TailShape { float curl[TAIL]; float w, ph; };
const TailShape TAILS[2] = {{{22, -26, -14, 28, 14}, .105f, 0.f}, {{-14, 26, 18, -26, -14}, .088f, 1.7f}};
D tail(v3 p, int s, int i, const Mats& m) {
    const TailShape& S = TAILS[s];
    v3 q = uncurl(v3(p.x, -p.y, p.z), TL, S.curl[i]);
    float T = (i + q.y / TL) / TAIL;
    float w = S.w * (.42f + 1.05f * smoothstep(0, .55f, T) - .3f * smoothstep(.6f, 1.f, T));
    float side = .04f * std::sin(T * 7 + S.ph) * smoothstep(0, .4f, T);
    float tongue = smoothstep(TL - .004f, TL + .008f, q.y);    // slips under the start of the next link
    w -= .006f * tongue;
    float x = q.x - side, u = x / w;
    float pleat = std::sin(u * 4.4f + S.ph + T * 5.f);
    float z = q.z - pleat * (.016f + .014f * T) - .02f * u * u;
    float end = 1.f - .16f * (1 - std::fabs(u - .15f)) - .05f * std::sin(u * 9 + S.ph);   // swallowtail
    float edge = std::max(std::fabs(x) - w, (T - end) * TL * TAIL * .5f);
    float d = extrude(std::max(edge, std::max(-q.y - .016f, q.y - TL - .022f)), z, .0105f - .004f * tongue);
    int mat = edge > -.009f || T > end - .02f ? m.teamDk : m.team;
    return {d * .72f, mat};
}

D girdle(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = smin(ellipsoid(p - v3(0, -.03f, -.004f), {.158f, .125f, .118f}), ellipsoid(q - v3(.07f, -.055f, -.05f), {.085f, .09f, .08f}), .03f);
    D r{d, m.plumDk};
    auto belt = [&](float slope, float y0, float wd, float grow) {
        float y = p.y - y0 - slope * p.x;
        return D{std::max(ellipsoid(p - v3(0, 0, -.002f), {.163f + grow, .2f, .124f + grow}), std::fabs(y) - wd), std::fabs(y) > wd - .007f ? m.trim : m.strap};
    };
    r = U(r, belt(.1f, .035f, .026f, .004f));
    r = U(r, belt(-.42f, -.005f, .02f, .013f));
    r = U(r, gem(p - v3(0, .032f, .14f), .034f, .05f, m.trim, m.glow));
    // knife roll on the right hip
    for (int i = 0; i < 3; i++) {
        v3 k = into(p, {.135f + .012f * i, -.05f - .01f * i, .075f - .05f * i}, {.18f, -1, .1f}, {1, .1f, .5f - .5f * i});
        r = U(r, capsule(k, {0, -.045f, 0}, {0, .0f, 0}, .011f), m.trim);
        r = U(r, leafD(k, {.12f, .019f, 0, .4f, .011f, .3f, .9f}, m.leather, m.strap, m.trim, .004f));
    }
    return r;
}
// Coat tails: long leaf-shaped panels with pressed pleats and a silver hem. p hangs along -Y, face +Z.
D panel(v3 p, float len, float w, float curl, float ph, const Mats& m) {
    v3 q = uncurl(v3(p.x, -p.y, p.z), len, curl);
    float t = q.y / len, tc = sat(t);
    float x = q.x - .03f * std::sin(tc * 4 + ph) * tc;
    float hw = w * (.62f + .75f * tc) * (1 - .98f * smoothstep(.55f, 1.02f, t) * std::max(.0f, (t - .55f) / .45f));
    float u = x / std::max(hw, .02f);
    float pl = std::sin(u * 5.2f + ph);
    float z = q.z - pl * .014f * (.4f + tc) - .025f * u * u;
    float nick = std::max(std::fabs(x - hw * .35f) - .1f * (t - .72f) * len, (.72f - t) * len);
    float edge = std::max(std::max((std::fabs(x) - hw) * .8f, (q.y - len) * .5f), -nick);
    float d = extrude(std::max(edge, -q.y - .03f), z, .009f);
    return {d * .74f, edge > -.012f ? m.hoodHi : pl < -.8f ? m.plumDk : m.hoodDk};
}

// ------------------------------------------------------------------ shoulders (right side, +X outward)
D spaulder(v3 p, bool big, const Mats& m) {
    D r{ellipsoid(p - v3(.0f, -.01f, 0), {.092f, .082f, .092f}), m.plumDk};
    auto add = [&](v3 o, v3 dir, v3 n, Leaf L, int f) { r = U(r, leafD(into(p, o, dir, n), L, f, m.rim, m.plateHi, .008f)); };
    add({-.02f, -.005f, .0f}, {.6f, -.8f, .0f}, {.8f, .6f, 0}, {.22f, .1f, -32, .5f, .011f, .3f, .85f}, m.leather);
    add({-.045f, .028f, 0}, {.88f, -.46f, -.08f}, {.45f, .9f, 0}, {.25f, .11f, -22, .5f, .011f, .3f, .85f}, m.plate);
    add({-.08f, .05f, .0f}, {.9f, big ? -.42f : -.1f, -.36f}, {.35f, .9f, -.2f}, {big ? .4f : .31f, .115f, 12, .46f, .013f, .26f, .8f}, m.plate);
    if (big) {
        add({-.09f, .1f, -.055f}, {.66f, -.3f, -.74f}, {.3f, .9f, -.2f}, {.42f, .085f, 14, .5f, .013f, .3f, .8f}, m.plate);
        add({-.07f, .068f, .05f}, {.9f, -.45f, .3f}, {.4f, 1, .1f}, {.27f, .075f, 6, .5f, .012f, .3f, .8f}, m.plate);
    }
    return U(r, gem(into(p, {.025f, .088f, .045f}, {1, .2f, 0}, {0, .8f, .6f}), .02f, .03f, m.trim, m.glow));
}

// ------------------------------------------------------------------ limbs (right side; left mirrors x)
D sleeve(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0, 0}, {0, -.27f, 0}, .066f, .046f);
    d = smin(d, ellipsoid(p - v3(.016f, -.06f, .006f), {.058f, .082f, .062f}), .03f);          // deltoid
    d = smin(d, ellipsoid(p - v3(-.004f, -.165f, .018f), {.046f, .078f, .046f}), .025f);       // biceps
    float v = p.y + .3f * p.x;
    float w = std::sin((p.y + .75f * p.x + .4f * p.z) * 58);              // a wound sleeve: shallow diagonal lap lines
    d -= .0025f * smoothstep(-.9f, -.5f, w);
    D r{d, w < -.82f ? m.strap : m.plum};
    float band = std::max(std::fabs(v + .105f) - .011f, length(v2(p.x - .006f, p.z - .006f)) - .071f);
    return U(r, band, m.trim);
}
D bracer(v3 p, const Mats& m) {
    D r{rcone(p, {0, 0, 0}, {0, -.25f, 0}, .053f, .036f), m.plumDk};
    float u = sat(-p.y / .25f);
    // three overlapping leather lames, flared toward the elbow
    float v = -p.y - .035f - .22f * std::fabs(p.z);
    float lam = v / .062f, fr = lam - std::floor(lam);
    float rad = .063f - .02f * u + .009f * (1 - fr);
    float g = std::max(length(v2(p.x, p.z)) - rad, std::max(-v, v - .186f));
    r = U(r, g * .8f, v > .172f || v < .012f ? m.trim : fr < .2f ? m.plum : m.leather);
    // a forearm blade raked back past the elbow
    r = U(r, leafD(into(p, {.05f, -.21f, -.012f}, {.28f, .95f, -.2f}, {1, -.2f, -.2f}), {.31f, .046f, 18, .5f, .011f, .35f, .5f}, m.plate, m.trim, m.plateHi, .008f));
    return r;
}
// Glove closed round the dagger. g is the point in the dagger's frame (grip along Y, knuckles +Z).
D glove(v3 p, v3 g, const Mats& m) {
    D r{rcone(p, {0, .03f, 0}, {0, -.035f, 0}, .038f, .041f), m.strap};
    r = U(r, std::max(length(v2(p.x, p.z)) - .05f, std::fabs(p.y - .005f) - .012f) - .003f, m.trim);
    r = U(r, ellipsoid(g - v3(.012f, 0, -.026f), {.042f, .058f, .036f}), m.leather);
    for (int i = 0; i < 4; i++) {
        float y = (i - 1.5f) * .026f;
        v3 a{.036f, y, -.02f}, b{.026f, y * 1.02f, .034f}, c{-.026f, y, .03f}, e{-.034f, y, -.004f};
        float f = std::min({rcone(g, a, b, .0175f, .0175f), rcone(g, b, c, .0175f, .016f), rcone(g, c, e, .016f, .012f)});
        r = U(r, f, g.z > .026f && g.x > .0f ? m.trim : m.plum);
    }
    return U(r, std::min(rcone(g, {-.02f, .03f, -.03f}, {-.034f, .055f, .0f}, .02f, .017f), rcone(g, {-.034f, .055f, 0}, {-.012f, .062f, .028f}, .017f, .012f)), m.leather);
}

D thigh(v3 p, const Mats& m) {
    float d = rcone(p, {0, -.01f, -.004f}, {0, -.42f, 0}, .105f, .058f);
    d = smin(d, ellipsoid(p - v3(.008f, -.15f, .025f), {.082f, .16f, .08f}), .03f);
    float v = p.y - .5f * p.x;
    float w = std::sin(v * 60);
    (void)w;
    D r{d, m.plumDk};
    // strapped hip plates: two overlapping leaves
    r = U(r, leafD(into(p, {.072f, -.1f, .02f}, {.1f, -1, .0f}, {1, .1f, .3f}), {.23f, .07f, -10, .45f, .011f, .3f, .85f}, m.leather, m.trim, m.hoodHi, .009f));
    r = U(r, leafD(into(p, {.083f, -.02f, .01f}, {.16f, -1, .0f}, {1, .15f, .15f}), {.2f, .085f, -10, .45f, .012f, .3f, .9f}, m.plate, m.trim, m.plateHi, .009f));
    float st = std::max(std::fabs(p.y + .255f + .12f * p.x) - .014f, rcone(p, {0, -.01f, 0}, {0, -.42f, 0}, .112f, .068f));
    return U(r, st, m.trim);
}
D greave(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0, 0}, {0, -.395f, -.004f}, .06f, .036f);
    d = smin(d, ellipsoid(p - v3(.004f, -.125f, -.028f), {.052f, .125f, .058f}), .03f);
    D r{d, m.plumDk};
    // tall boot with a swept cuff
    float u = sat(-p.y / .42f);
    float cuff = p.y + .12f - .55f * std::max(p.z, 0.f) - .25f * std::fabs(p.x);
    float boot = std::max(rcone(p, {0, -.08f, -.008f}, {0, -.395f, 0}, .079f, .046f), cuff);
    r = U(r, boot, cuff > -.016f ? m.trim : std::fabs(std::sin((p.y - .3f * std::fabs(p.x)) * 34)) < .22f ? m.strap : m.leather);
    r = U(r, leafD(into(p, {0, -.3f, .05f}, {0, 1, .06f}, {0, 0, 1}), {.42f, .066f, 10, .55f, .013f, .55f, .5f}, m.plate, m.trim, m.plateHi, .009f));
    (void)u;
    return r;
}
D boot(v3 p, const Mats& m) {
    const float k = 1.16f;
    p = (p + v3(0, .074f, 0)) / k - v3(0, .074f, 0);
    float d = smin(ellipsoid(p - v3(0, -.028f, -.012f), {.05f, .056f, .062f}), rcone(p, {0, .02f, -.004f}, {0, -.03f, .05f}, .05f, .042f), .02f);
    d = smin(d, rcone(p, {0, -.04f, .05f}, {0, -.052f, .165f}, .046f, .022f), .025f);
    d = smax(d, -p.y - .072f, .008f);
    D r{d, p.y < -.056f ? m.strap : m.plumDk};
    float sole = std::max(std::max(std::fabs(p.x) - .05f + .12f * std::max(p.z - .04f, 0.f), std::fabs(p.y + .068f) - .009f), std::max(-p.z - .07f, p.z - .19f));
    (void)sole;
    r = U(r, leafD(into(p, {0, .0f, .035f}, {0, -.22f, 1}, {0, 1, .1f}), {.175f, .052f, -22, .6f, .012f, .3f, .8f}, m.plate, m.trim, m.plateHi, .008f));
    r = U(r, std::max(std::fabs(p.y - .02f + .4f * p.z) - .011f, length(v2(p.x, p.z + .004f)) - .055f), m.trim);
    r.d *= k;
    return r;
}

// ------------------------------------------------------------------ dagger: grip along Y, edge toward +Z
D dagger(v3 p, const Mats& m) {
    D r{cyl(p, .019f, .075f, .006f), std::sin(p.y * 190) > 0 ? m.strap : m.leather};
    r = U(r, octa((p + v3(0, .105f, 0)) * v3(1, .7f, 1), .04f), m.trim);
    r = U(r, gem(into(v3(std::fabs(p.x), p.y, p.z), {.016f, .085f, 0}, {0, 1, 0}, {1, 0, 0}), .02f, .03f, m.trim, m.glow));
    // crescent guard horns
    r = U(r, std::min(rcone(p, {0, .075f, 0}, {0, .085f, .075f}, .022f, .014f), rcone(p, {0, .085f, .075f}, {0, .13f, .115f}, .014f, .003f)), m.trim);
    r = U(r, std::min(rcone(p, {0, .075f, 0}, {0, .07f, -.05f}, .02f, .012f), rcone(p, {0, .07f, -.05f}, {0, .035f, -.09f}, .012f, .003f)), m.trim);
    // the blade is drawn in the arc frame of its own curve
    const float L = .66f;
    v3 a = uncurl(v3(p.x, p.y - .075f, p.z), L, 62);       // x = thickness, y = along, z = across (+ = inner side)
    float t = a.y / L, tc = sat(t);
    float z = -a.z;                                         // + = outer, cutting side
    float out = .046f + .034f * std::sin(std::min(tc * 1.7f, 1.f) * PI * .5f) - .078f * std::pow(sat((tc - .42f) / .58f), 1.7f);
    float in = -.036f - .012f * std::sin(tc * PI) + .036f * std::pow(sat((tc - .5f) / .5f), 1.4f);
    float e = std::max(z - out, in - z);
    // two barbs cut in the spine
    float nt = std::max(std::fabs(tc - .24f) * L - .02f - .5f * (in + .02f - z), z - in - .02f);
    e = std::max(e, -nt);
    e = std::max(e, std::max(-a.y, a.y - L));
    float th = std::min(.0125f, .0035f + .34f * std::max(-e, 0.f));
    float d = std::max(e * .8f, std::fabs(a.x) - th);
    float mid = z - mixf(.012f, .0f, tc);
    int mat = out - z < .02f ? m.edge : std::fabs(mid) < .011f && tc < .82f && tc > .05f ? (std::fabs(mid) < .0065f ? m.glow : m.fuller) : m.steel;
    return U(r, d, mat);
}

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 43;
    a.anchor = {96, 118};
    a.worldHeight = 80;
    a.lineDepth = .06f;
    a.modelHeight = 1.9f;
    a.triBudget = 13400;
    a.texSize = 1024;
    a.voxel = a.meshVoxel = .0042f;
    a.meshErr = .07f;
    a.aoRadius = .11f;

    Mats m;
    m.skin = a.mat(skin(rgb(0xe9bfae), rgb(0xc08f88)));
    m.eye = a.mat(glow(rgb(0xb860ff), 1.55f, .9f, false));
    m.shade = a.mat(flat(rgb(0x2a1b38)));
    m.hood = fabric(a, 0x8449ab, 0x67348c, 0xb57be0);
    m.hoodDk = fabric(a, 0x57307a, 0x472763, 0x744a9a);
    m.hoodHi = fabric(a, 0xa86fd0, 0x8a50b4, 0xd3a5f2);
    m.plum = fabric(a, 0x96507f, 0x773c69, 0xcf86b4);
    m.plumDk = fabric(a, 0x735c8e, 0x5c4874, 0x9a82ba);
    Material le = leather(rgb(0x6f4a76));
    le.top = rgb(0x9c78aa);
    le.topAmt = .45f;
    m.leather = a.mat(le);
    m.strap = a.mat(leather(rgb(0x5a4468)));
    m.plate = painted(a, 0x674694, 0x9273cc, .4f, .42f);
    m.plateHi = painted(a, 0x9a80c8, 0xd9c8ff, .4f, .5f);
    m.trim = painted(a, 0x9d97bd, 0xdcd8f4);
    m.rim = painted(a, 0x8279a8, 0xb9afdc);
    m.steel = painted(a, 0xaeb0cf, 0xe9ecff, .5f);
    m.fuller = painted(a, 0x5d5480, 0x8a7fb4);
    m.edge = painted(a, 0xe8e8fb, 0xffffff, .35f, .7f);
    m.glow = a.mat(glow(rgb(0xb45cff), 1.9f, .8f));
    m.team = teamCloth(a, 0xe6e6e6, 0xb4b4b4);
    m.teamDk = teamCloth(a, 0xa4a4a4, 0x8c8c8c);

    Body b;
    b.hip = .95f; b.spine = .12f; b.chest = .185f; b.neck = .235f; b.head = .07f;
    b.clavX = .07f; b.clavY = .165f; b.shoulder = .115f; b.upper = .27f; b.fore = .25f;
    b.hipX = .092f; b.hipY = -.045f; b.thigh = .42f; b.shin = .42f; b.armOut = 24;
    humanoid(a, b);
    Limbs limbs;
    limbs.tilt = 40;
    for (int s : {-1, 1}) {
        a.bone("pad" + sfx(s), "clav" + sfx(s), {s * .115f, .012f, 0});
        a.bone("dagger" + sfx(s), "hand" + sfx(s), {0, -.07f, 0}, {90 + limbs.tilt, 0, 0});
    }
    for (int s = 0; s < 2; s++)
        for (int i = 0; i < TAIL; i++) {
            std::string n = "tail" + std::to_string(s) + std::to_string(i);
            if (i == 0) a.bone(n, "chest", {s ? .03f : -.055f, .23f, s ? -.125f : -.15f}, {60, 0, 0});
            else {
                v3 e = curlEnd(TL, TAILS[s].curl[i - 1]);
                a.bone(n, "tail" + std::to_string(s) + std::to_string(i - 1), {0, -e.y, e.z}, {-TAILS[s].curl[i - 1], 0, 0});
            }
            Bone& q = a.B(n);
            v3 e = curlEnd(TL, TAILS[s].curl[i]);
            q.dyn = true;
            q.tip = {0, -e.y, e.z};
            q.stiff = 120; q.damp = 12; q.grav = 2; q.drag = 1.6f; q.maxAngle = 13;
        }
    struct Pn { const char* n; v3 at, r; float len, w, curl, ph; };
    static const Pn PANELS[] = {{"coat_bl", {-.085f, .0f, -.115f}, {24, 18, -12}, .56f, .098f, -26, .4f},
                                {"coat_br", {.085f, .0f, -.115f}, {24, -18, 12}, .62f, .098f, -26, 2.f},
                                {"coat_f", {0, -.02f, .125f}, {-10, 0, 0}, .36f, .07f, 14, 1.2f}};
    for (const Pn& q : PANELS) {
        a.bone(q.n, "pelvis", q.at, q.r);
        Bone& c = a.B(q.n);
        c.dyn = true; c.tip = {0, -q.len, 0}; c.stiff = 70; c.damp = 9; c.grav = 4; c.maxAngle = 24;
    }

    a.part("girdle", "pelvis", {-.24f, -.2f, -.17f}, {.24f, .14f, .19f}, [=](v3 p) { return girdle(p, m); });
    a.part("stays", "spine", {-.17f, -.14f, -.14f}, {.17f, .27f, .14f}, [=](v3 p) { return stays(p, m); });
    a.part("cuirass", "chest", {-.26f, -.14f, -.15f}, {.26f, .33f, .18f}, [=](v3 p) { return cuirass(p, m); });
    a.part("mantle", "chest", {-.32f, -.12f, -.28f}, {.32f, .32f, .28f}, [=](v3 p) { return mantle(p, m); }, 1);
    a.part("scarf", "neck", {-.19f, -.09f, -.2f}, {.19f, .12f, .19f}, [=](v3 p) { return scarf(p, m); }).team = true;
    a.part("face", "head", {-.13f, -.07f, -.13f}, {.13f, .24f, .16f}, [=](v3 p) { return face(p, m); });
    a.part("hood", "head", {-.2f, -.2f, -.4f}, {.2f, .34f, .2f}, [=](v3 p) { return hood(p, m); }, 1);
    for (int s : {-1, 1}) {
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        auto P = [&](const std::string& n, v3 lo, v3 hi, ShapeFn f) -> Part& {
            if (s < 0) { std::swap(lo.x, hi.x); lo.x *= -1; hi.x *= -1; }
            return a.part(n + sfx(s), n + sfx(s), lo, hi, [=](v3 p) { return f(mir(p)); });
        };
        P("pad", {-.14f, -.25f, -.4f}, {.38f, .26f, .24f}, [=](v3 p) { return spaulder(p, s < 0, m); });
        P("arm", {-.1f, -.34f, -.1f}, {.1f, .08f, .11f}, [=](v3 p) { return sleeve(p, m); });
        P("fore", {-.08f, -.3f, -.14f}, {.16f, .13f, .1f}, [=](v3 p) { return bracer(p, m); });
        m3 R = transpose(rotX(90 + limbs.tilt));
        P("hand", {-.07f, -.16f, -.1f}, {.08f, .08f, .1f}, [=](v3 p) { return glove(p, R * (p - v3(0, -.07f, 0)), m); });
        a.part("dagger" + sfx(s), "dagger" + sfx(s), {-.045f, -.16f, -.13f}, {.045f, .75f, .42f}, [=](v3 p) { return dagger(p, m); }).voxel = .0034f;
        P("thigh", {-.13f, -.5f, -.14f}, {.17f, .12f, .15f}, [=](v3 p) { return thigh(p, m); });
        P("shin", {-.1f, -.48f, -.11f}, {.1f, .13f, .17f}, [=](v3 p) { return greave(p, m); });
        P("foot", {-.1f, -.1f, -.11f}, {.1f, .1f, .27f}, [=](v3 p) { return boot(p, m); });
    }
    for (int s = 0; s < 2; s++)
        for (int i = 0; i < TAIL; i++) {
            std::string n = "tail" + std::to_string(s) + std::to_string(i);
            a.part(n, n, {-.22f, -TL - .07f, -.19f}, {.22f, .05f, .19f}, [=](v3 p) { return tail(p, s, i, m); }).team = true;
        }
    for (const Pn& q : PANELS)
        a.part(q.n, q.n, {-.21f, -q.len - .05f, -.25f}, {.21f, .05f, .25f}, [=](v3 p) { return panel(p, q.len, q.w, q.curl, q.ph, m); });

    a.rig = [&a, limbs](Pose& P) {
        solveLimbs(a, P, limbs);
        // spaulders ride with the arms; the scarf chains take their direction from the world
        for (int s : {-1, 1}) {
            v3 d = fk(a, P, a.boneIndex("chest")).inverse().dir(fk(a, P, a.boneIndex("arm" + sfx(s))).dir({0, -1, 0}));
            P.rot[a.boneIndex("pad" + sfx(s))] += v3(clampf(d.z * -26, -26, 22), 0, s * clampf((d.y + .75f) * 10, -4, 6));
        }
        for (const char* n : {"tail00", "tail10"}) orient(a, P, n, euler(P.rot[a.boneIndex(n)]));
    };

    // ================================================================== animation
    const float F = .074f;
    // tail directions are world eulers: 90 streams straight back
    auto tails = [&](Pose& p, v3 l, v3 r) { Sym{a, p}.r("tail00", l.x, l.y, l.z).r("tail10", r.x, r.y, r.z); };
    auto stance = [&](float sink, float br) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", -.03f, -.385f - sink, 0);
        s.r("pelvis", 14, 14, -5).r("spine", 15 + br, -8, -4).r("chest", 12 - 1.5f * br, -14, -6);
        s.r("neck", -12, 2, 4).r("head", -16 + br, 4, 5);
        footTo(a, p, -1, {-.2f, F, .3f}, -8, 0, 14);
        footTo(a, p, 1, {.47f, F, -.26f}, 48, 0, 4);
        float y = -sink - .012f * br;
        handTo(a, p, 1, {.5f, .64f + y, .3f}, {.12f, -.02f, 1}, {0, 1, -.15f}, {.3f, .9f, -.5f});
        handTo(a, p, -1, {-.5f, 1.02f + y, -.1f}, {-.75f, .18f, .6f}, {.1f, 1, .05f}, {-.3f, .8f, .3f});
        tails(p, {104, 24, 0}, {92, -16, 0});
        return p;
    };
    auto p_axis = [&](Pose& p, int s, v3 ax) { p.rot[a.boneIndex("thigh" + sfx(s))] = ax * 100.f; };
    Pose rest = stance(0, 0);
    {
        Clip& c = a.clip("idle", 16, 8, true);
        c.keys = {{0, rest}, {.5f, stance(.022f, 1)}};
        c.fx = [&a](float t, Pose& p) {
            for (int s = 0; s < 2; s++)
                for (int i = 0; i < TAIL; i++)
                    p.rot[a.boneIndex("tail" + std::to_string(s) + std::to_string(i))].x += (4 + i) * std::sin(2 * PI * (t - .13f * i + .3f * s));
        };
    }
    {
        Clip& c = a.clip("run", 12, 18, true);
        c.travel = {0, 0, 1.5f};
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f, sw = std::cos(2 * PI * t);
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0, -.2f + .03f * std::cos(4 * PI * (t - .28f)), .02f);
            s.r("pelvis", 20, -9 * sw, 3 * std::sin(2 * PI * t)).r("spine", 16, 5 * sw).r("chest", 14, 10 * sw);
            s.r("neck", -20, -5 * sw).r("head", -20, -5 * sw);
            for (int k : {1, -1}) {
                float q = std::fmod(t + (k > 0 ? 0 : .5f), 1.f) * 2;
                float u = q < 1 ? q : 1 - smoothstep(1, 2, q), lift = q < 1 ? 0 : std::sin(PI * (q - 1));
                float pitch = q < 1 ? -12 + 44 * u * u : mixf(58, -12, smoothstep(1, 1.9f, q));
                footTo(a, p, k, {k * .085f, F + .27f * lift + std::max(pitch, 0.f) * .0022f + std::max(-pitch, 0.f) * .0013f, .4f - .8f * u}, k * 4, pitch, 4);
                p.pos[a.boneIndex("foot" + sfx(k))].y = F + .27f * lift + soleLift(pitch, .24f, .085f, F);
            }
            for (int k : {1, -1})
                handTo(a, p, k, {k * .4f, .78f + .03f * k * sw, -.2f + .1f * k * sw}, {k * .62f, .1f, -.78f}, {0, 1, .2f}, {k * .6f, .8f, .1f});
            tails(p, {98 + 5 * sw, 9, 0}, {86 - 5 * sw, -11, 0});
            c.keys.push_back({t, p});
        }
        c.fx = [&a](float t, Pose& p) {
            for (int s = 0; s < 2; s++)
                for (int i = 0; i < TAIL; i++)
                    p.rot[a.boneIndex("tail" + std::to_string(s) + std::to_string(i))].x += (5 + 2 * i) * std::sin(2 * PI * (2 * t - .15f * i + .3f * s));
        };
    }
    {  // attack: a lunging forehand with the right blade, the left follows through across it
        Clip& c = a.clip("attack", 12, 20, false, 5);
        Pose coil = stance(.06f, 0), cut = stance(-.03f, 0), follow = stance(.0f, 0);
        Sym{a, coil}.t("root", .04f, -.43f, -.08f).r("pelvis", 10, 38, -4).r("spine", 14, 12).r("chest", 8, 18, -6).r("head", -14, -42, 4).r("neck", -10, -18);
        handTo(a, coil, 1, {.52f, 1.0f, -.28f}, {.6f, .2f, -.75f}, {0, 1, .1f}, {.3f, .9f, .2f});
        handTo(a, coil, -1, {-.25f, .86f, .4f}, {-.45f, 0, .9f}, {0, 1, -.1f}, {-.5f, .8f, 0});
        Sym{a, cut}.t("root", -.05f, -.34f, .2f).r("pelvis", 16, -16, -3).r("spine", 18, -14).r("chest", 12, -20, 4).r("head", -18, 26).r("neck", -12, 14);
        footTo(a, cut, -1, {-.2f, F, .52f}, -8, 0, 12);
        handTo(a, cut, 1, {.02f, .86f, .72f}, {-.35f, -.04f, .95f}, {0, 1, -.1f}, {.4f, .9f, 0});
        handTo(a, cut, -1, {-.52f, .98f, .0f}, {-.9f, .15f, .2f}, {0, 1, 0}, {-.3f, .9f, .2f});
        cut.glow = 2.6f;
        follow = cut;
        Sym{a, follow}.t("root", -.04f, -.37f, .18f).r("chest", 12, 10, -4).r("spine", 16, 4).r("pelvis", 16, 0).r("head", -18, -8).r("neck", -12, 0);
        handTo(a, follow, 1, {-.14f, .74f, .5f}, {-.95f, -.1f, .3f}, {0, 1, 0}, {.3f, .9f, .2f});
        handTo(a, follow, -1, {-.06f, 1.02f, .62f}, {.6f, -.02f, .8f}, {0, 1, -.1f}, {-.5f, .8f, 0});
        c.keys = {{0, rest}, {2.6f / 11, coil, .7f, 1.5f}, {5.f / 11, cut, .1f, .9f}, {7.2f / 11, follow, .6f}, {1, rest, 1}};
    }
    {  // cast: the blades cross before her eyes, then she springs upright and throws them wide
        Clip& c = a.clip("cast", 13, 20, false, 6);
        Pose x = stance(.07f, 0), open = rest;
        Sym{a, x}.r("pelvis", 12, 4, 0).r("spine", 22, 0).r("chest", 14, 0).r("head", -8, 0).r("neck", -4, 0);
        handTo(a, x, 1, {.1f, .98f, .5f}, {-.75f, .62f, .1f}, {.1f, .25f, 1}, {.4f, .9f, 0});
        handTo(a, x, -1, {-.1f, .96f, .46f}, {.75f, .62f, .1f}, {-.1f, .25f, 1}, {-.4f, .9f, 0});
        x.glow = 2.4f;
        Sym{a, open}.t("root", 0, -.16f, .04f).r("pelvis", 0, 0, 0).r("spine", -8, 0).r("chest", -14, 0).r("neck", -4, 0).r("head", -2, 0);
        footTo(a, open, -1, {-.2f, F, .22f}, -10, 0, 10);
        footTo(a, open, 1, {.28f, F, -.22f}, 34, 0, 6);
        handTo(a, open, 1, {.62f, 1.36f, .08f}, {.82f, .42f, .25f}, {-.35f, .8f, .4f}, {.1f, .9f, .3f});
        handTo(a, open, -1, {-.62f, 1.36f, .08f}, {-.82f, .42f, .25f}, {.35f, .8f, .4f}, {-.1f, .9f, .3f});
        tails(open, {122, 30, 0}, {118, -30, 0});
        open.glow = 3.2f;
        Pose hold = open;
        hold.glow = 1.8f;
        Sym{a, hold}.t("root", 0, -.18f, .04f);
        c.keys = {{0, rest}, {3.2f / 12, x, .7f, 1.7f}, {6.f / 12, open, .3f}, {8.5f / 12, hold, .7f}, {1, rest, 1}};
    }
    {  // death: struck, she folds over her knees and rolls on to her side
        Clip& c = a.clip("death", 14, 14, false);
        Pose hit = stance(-.08f, 0), knees = a.pose(), down = a.pose();
        Sym{a, hit}.t("root", .02f, -.28f, -.12f).r("pelvis", -2, 10).r("spine", -14, 4).r("chest", -18, 8, 6).r("head", -24, 10, 8);
        handTo(a, hit, 1, {.56f, 1.1f, .1f}, {.7f, .6f, .3f}, {0, .6f, .8f}, {.3f, .9f, 0});
        handTo(a, hit, -1, {-.56f, 1.14f, .04f}, {-.8f, .5f, .2f}, {0, .6f, .8f}, {-.3f, .9f, 0});
        Sym{a, knees}.t("root", 0, -.52f, .04f).r("pelvis", 14, 0, 4).r("spine", 24, 0, 4).r("chest", 20, 0, 4).r("neck", 10).r("head", 16, 0, 8);
        footTo(a, knees, 1, {.14f, .1f, -.36f}, 6, 62, 8);
        footTo(a, knees, -1, {-.14f, .1f, -.34f}, -6, 62, 8);
        handTo(a, knees, 1, {.36f, .22f, .3f}, {.5f, -.05f, .85f}, {0, 1, 0}, {.5f, .8f, -.3f});
        handTo(a, knees, -1, {-.36f, .24f, .26f}, {-.6f, -.05f, .75f}, {0, 1, 0}, {-.5f, .8f, -.3f});
        tails(knees, {96, 20, 0}, {84, -18, 0});
        Sym{a, down}.t("root", .0f, -.82f, .06f).r("pelvis", 84, 0, 0).r("spine", 4, 0, 6).r("chest", -2, 0, 8).r("neck", -10, 26).r("head", -4, 40, 6);
        footTo(a, down, 1, {.36f, .1f, -.56f}, 40, 158);
        footTo(a, down, -1, {-.12f, .1f, -.8f}, -8, 160);
        p_axis(down, 1, {0, 1, 0});
        p_axis(down, -1, {0, -1, 0});
        Sym{a, down}.r("coat_bl", -46, 0, 0).r("coat_br", -40, 0, 0);
        handTo(a, down, 1, {.52f, .07f, .72f}, {.35f, 0, .94f}, {0, 1, 0}, {.2f, 1, 0});
        handTo(a, down, -1, {-.5f, .07f, .42f}, {-.9f, 0, .35f}, {0, 1, 0}, {-.2f, 1, 0});
        tails(down, {92, 70, 0}, {92, -24, 0});
        down.glow = .15f;
        auto g = std::make_shared<Ground>(a, std::vector<std::string>{"hand", "foot", "fore", "dagger", "arm"});
        c.keys = {{0, rest}, {1.8f / 13, hit, .4f}, {5.f / 13, knees, .4f, 1.3f}, {8.5f / 13, down, .7f, 1.5f}, {1, down, 1}};
        // keep the trunk on the ground while the solved hands and feet hold their own targets
        c.fx = [&a, g](float t, Pose& p) {
            for (int s : {-1, 1}) {
                int f = a.boneIndex("foot" + sfx(s));
                p.pos[f].y = std::max(p.pos[f].y, ankleFloor(p.rot[f].x, .235f, .09f, .074f, .098f));
            }
            Pose q = p;
            a.rig(q);
            float low = g->lowest(a, q);
            p.pos[a.boneIndex("root")].y += (.004f - low) * smoothstep(.12f, .34f, t);
            // the scarf billows as she lands, so its springs settle on the ground from above
            float lift = 42 * smoothstep(.42f, .62f, t) * (1 - smoothstep(.66f, .95f, t));
            for (const char* n : {"tail00", "tail10"}) p.rot[a.boneIndex(n)].x += lift;
        };
    }
}
}  // namespace
FORGE_ASSET("hero4", build);
