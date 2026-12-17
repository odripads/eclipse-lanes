// hero9 - Kardun, the Thunder Engineer. As wide as he is tall: a barrel of a gunner in an orange leather
// jerkin, goggles under a brass-ridged cap, and a pale beard singed at the tips. He hauls a bombard longer
// than he is tall (belled brass muzzle, revolving drum of copper shells) and carries its furnace on his
// back, with two raked smoke stacks. Both hands are solved on to the gun's grips in every frame.
// Palette: brass, leather orange, soot. Team accent: the enamelled pauldrons and the bedroll.
#include <memory>
#include "kit_mkt.h"
using namespace mkt;

namespace {
struct Mats {
    int skin, skinDk, beard, beardDk, singe, hide, hideDk, strap, cloth, capHide, capDk, linen, linenDk, glove, gloveDk, brass, brassDk, copper, copperDk, iron, ironHi, dark, glow, lens, spark, team, teamDk;
};
constexpr float F = .085f;     // ankle height
constexpr float HK = 1.42f;    // fist scale
constexpr float GRIP = .07f * HK;
const v3 GUN0{.41f, .47f, .25f};      // where the bombard hangs at rest

inline float tube(float r, float z, float R, float z0, float hw, float e = .006f) {  // rounded disc about an axis
    v2 d{r - R + e, std::fabs(z - z0) - hw + e};
    return std::min(std::max(d.x, d.y), 0.f) + length(max(d, 0.f)) - e;
}

// ------------------------------------------------------------------ trunk
D hips(v3 p, const Mats& m) {
    D r{ellipsoid(p - v3(0, -.01f, 0), {.27f, .17f, .215f}), m.cloth};
    // flared leather skirt: ten broad tassets, every other one lying over its neighbours
    float an = std::atan2(p.x, p.z), sec = 2 * PI / 10, x = std::fabs(an / sec - std::round(an / sec)) * 2;
    float lap = std::fabs(std::fmod(std::round(an / sec) + 20, 2.f)) < .5f ? .016f : 0;
    float rad = .262f + .42f * (.06f - p.y) + lap, hem = -.175f + .05f * x * x;
    float sk = std::max((std::fabs(length(v2(p.x, p.z * 1.16f)) - rad) - .014f) * .8f, std::max(hem - p.y, p.y - .08f));
    r = U(r, sk, p.y - hem < .02f ? m.brassDk : x > .86f ? m.hideDk : m.hide);
    float belt = std::max(ellipsoid(p - v3(0, .05f, 0), {.315f, .3f, .265f}), std::fabs(p.y - .055f) - .036f);
    r = U(r, belt, std::fabs(p.y - .055f) > .027f ? m.brassDk : m.strap);
    v3 b = p - v3(0, .055f, .262f);
    r = U(r, rbox(b, {.07f, .052f, .022f}, .012f), m.brass);
    r = U(r, rbox(b - v3(0, 0, .016f), {.042f, .027f, .014f}, .006f), m.strap);
    // pouches on the hips
    for (float a0 : {-1.15f, 2.2f, -2.2f}) {
        v3 q = rotY(-a0 / DEG) * p - v3(0, -.01f, .285f);
        r = U(r, rbox(q, {.062f, .062f, .042f}, .02f), m.hide);
        r = U(r, std::max(rbox(q - v3(0, .02f, .004f), {.067f, .05f, .048f}, .02f), -(q.y - .0f + .35f * std::fabs(q.x) * -1)), m.hideDk);
        r = U(r, sphere(q - v3(0, .002f, .05f), .014f), m.brass);
    }
    return r;
}
D torso(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, -.06f, .025f), {.318f, .28f, .272f});
    d = smin(d, rcone(q, {.06f, .12f, -.01f}, {.27f, .12f, -.01f}, .135f, .115f), .08f);
    d = smin(d, ellipsoid(p - v3(0, .19f, .01f), {.15f, .09f, .13f}), .05f);
    float an = std::atan2(p.x, p.z);
    float seam = std::min(std::fabs(std::fabs(an) - .62f), std::fabs(std::fabs(an) - 1.75f));
    d += .006f * smoothstep(.05f, .0f, seam);
    D r{d, seam < .03f ? m.hideDk : m.hide};
    if (p.y < -.2f) r.m = m.hideDk;
    // harness: two broad straps from the boiler over the shoulders
    float sx = std::fabs(q.x - .155f - .1f * sat(-p.y * 2)) - .034f;
    float st = std::max(std::max(d - .016f, sx), -p.y - .22f);
    r = U(r, st, sx > -.009f ? m.brassDk : m.strap);
    r = U(r, rbox(rot(q - v3(.16f, .075f, .205f), {-28, 12, 0}), {.048f, .032f, .016f}, .009f), m.brass);
    return r;
}

D face(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, .115f, .01f), {.15f, .155f, .155f});
    d = smin(d, ellipsoid(q - v3(.075f, .06f, .13f), {.055f, .042f, .05f}), .03f);          // cheeks
    d = smin(d, ellipsoid(p - v3(0, .072f, .2f), {.05f, .046f, .066f}), .018f);               // a fat nose
    d = smin(d, ellipsoid(q - v3(.036f, .058f, .19f), {.026f, .024f, .03f}), .01f);
    D r{d, p.z > .232f && p.y < .1f ? m.skinDk : m.skin};
    return r;
}
D cap(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p - v3(0, .135f, -.002f), {.178f, .165f, .178f});
    float brow = p.y - .165f + .55f * std::max(-p.z + .05f, 0.f) + .16f * std::max(p.z - .1f, 0.f);
    d = smax(d, -brow, .012f);
    float flap = smax(ellipsoid(q - v3(.135f, .075f, -.015f), {.05f, .12f, .095f}), -p.y - .03f, .02f);
    d = smin(d, flap, .02f);
    D r{d, m.capHide};
    if (brow < .022f && q.x < .16f) r.m = m.capDk;
    // riveted ridge from brow to nape and a cross band
    float ridge = std::max(ellipsoid(p - v3(0, .135f, -.002f), {.2f, .196f, .2f}), q.x - .027f);
    ridge = std::max(ridge, -brow - .01f);
    r = U(r, ridge, q.x > .019f ? m.brassDk : m.brass);
    float band = std::max(ellipsoid(p - v3(0, .135f, -.002f), {.188f, .176f, .188f}), std::fabs(p.z + .03f) - .016f);
    r = U(r, std::max(band, -brow), m.brassDk);
    v3 e = q - v3(.185f, .085f, -.015f);
    float er = length(v2(e.y, e.z));
    r = U(r, tube(er, e.x, .058f, 0, .02f, .01f), er < .034f ? m.copper : m.brass);
    r = U(r, sphere(e - v3(.018f, 0, 0), .02f), m.brass);
    // goggles
    float gs = std::max(ellipsoid(p - v3(0, .135f, -.002f), {.186f, .2f, .186f}), std::fabs(p.y - .135f) - .018f);
    r = U(r, std::max(gs, -p.z - .1f), m.strap);
    v3 g = rot(q - v3(.066f, .132f, .16f), {-4, 16, 0});
    float gr = length(v2(g.x, g.y));
    r = U(r, tube(gr, g.z, .064f, 0, .034f, .008f), m.brass);
    r = U(r, tube(gr, g.z, .056f, .012f, .03f, .006f), m.brassDk);
    r = U(r, ellipsoid(g - v3(0, 0, .03f), {.046f, .046f, .022f}), length(v2(g.x + .016f, g.y - .018f)) < .014f ? m.spark : g.y + .4f * g.x < -.012f ? m.glow : m.lens);
    r = U(r, rbox(p - v3(0, .132f, .182f), {.02f, .014f, .014f}, .006f), m.brassDk);
    return r;
}
// Beard: five heavy locks fanned over the belly, grooved like carved wood, the tips singed.
D beard(v3 p, const Mats& m) {
    v3 q = mirrorX(p);
    D r{1e9f, m.beard};
    auto lock = [&](v3 a, v3 b, v3 c, float ra, float rb, float ph) {
        float t = sat(dot(p.x < 0 ? q - a : q - a, c - a) / dot(c - a, c - a));
        float tw = std::sin((q.x * 1.6f + ph) * 62 + 5 * std::sin(t * 3 + ph * 20)) * .006f * (1 - .6f * t);
        float d = smin(rcone(q, a, b, ra, rb), rcone(q, b, c, rb, .012f), .03f) + tw;
        r = SU(r, D{d * .85f, t > .84f ? m.singe : tw > .0025f ? m.beardDk : m.beard}, .012f);
    };
    lock({0, -.01f, .13f}, {0, -.2f, .31f}, {0, -.44f, .37f}, .1f, .078f, .0f);
    lock({.07f, .01f, .12f}, {.125f, -.16f, .275f}, {.15f, -.36f, .33f}, .08f, .062f, .35f);
    lock({.125f, .03f, .07f}, {.21f, -.09f, .19f}, {.29f, -.25f, .21f}, .068f, .054f, .7f);
    // moustache: two horns sweeping out and up
    float mu = smin(rcone(q, {.02f, .03f, .205f}, {.12f, -.006f, .2f}, .038f, .042f), rcone(q, {.12f, -.006f, .2f}, {.23f, .03f, .15f}, .042f, .026f), .015f);
    mu = smin(mu, rcone(q, {.23f, .03f, .15f}, {.285f, .115f, .13f}, .026f, .005f), .012f);
    float g = std::sin((q.y - .25f * q.x) * 260) * .003f;
    r = U(r, (mu + g) * .9f, q.x > .25f ? m.singe : g > .0018f ? m.beardDk : m.beard);
    // a brass ring on the centre braid
    v3 c = into(p, {0, -.31f, .338f}, {0, -.24f, .06f}, {0, 0, 1});
    r = U(r, tube(length(v2(c.x, c.z)), c.y, .072f, 0, .024f, .008f), m.brass);
    return r;
}

// ------------------------------------------------------------------ boiler
D boiler(v3 p, const Mats& m) {
    v3 b = p - v3(0, .06f, -.17f);
    float R = length(v2(b.x, b.z)), an = std::atan2(b.x, -b.z);   // an = 0 at the back
    float prof = .205f + .012f * std::cos(b.y * 6);
    float d = smax(R - prof, std::fabs(b.y + .01f) - .25f, .03f);
    d = smin(d, ellipsoid(b - v3(0, .22f, 0), {.19f, .115f, .19f}), .02f);
    float pl = std::fabs(std::sin(an * 3 + .6f));
    D r{d + .004f * smoothstep(.12f, .0f, pl), pl < .08f ? m.copperDk : m.copper};
    for (float y : {-.22f, .03f, .215f}) {
        float band = tube(R, b.y, prof + .018f, y, .026f, .008f);
        v3 rv = polarY(b, 18);
        band = std::min(band, ellipsoid(rv - v3(prof + .02f, y, 0), {.01f, .012f, .012f}));
        r = U(r, band, m.brass);
    }
    r = U(r, tube(R, b.y, .06f, .335f, .03f, .01f), m.brass);       // safety valve
    r = U(r, sphere(b - v3(0, .375f, 0), .036f), m.copper);
    // furnace door: an arched brass frame round a glowing grate
    v3 g = b - v3(0, -.085f, -.2f);
    auto arch = [&](float w, float h) { return std::max(std::max(std::fabs(g.x) - w, -g.y - h), length(v2(g.x, std::max(g.y - .02f, 0.f))) - w); };
    r = U(r, extrude(arch(.112f, .085f), g.z + .01f, .04f) - .004f, m.brassDk);
    r = Carve(r, extrude(arch(.08f, .058f), g.z + .05f, .035f), m.glow);
    for (int i = -1; i <= 1; i++) r = U(r, capsule(g, {i * .042f, -.07f, -.038f}, {i * .042f, .1f, -.038f}, .0095f), m.iron);
    // pressure gauge high on the left, steam pipes on both flanks
    v3 gg = rot(b - v3(-.135f, .14f, -.15f), {28, 42, 0});
    float gr = length(v2(gg.x, gg.y));
    r = U(r, tube(gr, gg.z, .062f, 0, .03f, .008f), gr < .046f ? m.beard : m.brass);
    r = U(r, capsule(gg, {-.0f, -.012f, -.032f}, {.022f, .022f, -.032f}, .006f), m.dark);
    for (int s : {-1, 1}) {
        v3 q{b.x * s, b.y, b.z};
        float pipe = std::min({rcone(q, {.12f, .27f, .04f}, {.24f, .235f, .0f}, .024f, .024f), rcone(q, {.24f, .235f, 0}, {.262f, .12f, -.01f}, .024f, .024f),
                               rcone(q, {.262f, .12f, -.01f}, {.262f, -.13f, -.01f}, .024f, .024f), rcone(q, {.262f, -.13f, -.01f}, {.17f, -.2f, 0}, .024f, .024f)});
        r = U(r, pipe, m.brassDk);
        for (float y : {.1f, -.12f}) r = U(r, tube(length(v2(q.x - .262f, q.z + .01f)), q.y, .037f, y, .015f, .006f), m.brass);
        // raked stack with a crown of teeth
        v3 c = into(q, {.095f, .2f, -.03f}, {.2f, 1, -.14f}, {0, 0, -1});
        float cr = length(v2(c.x, c.z)), ca = std::atan2(c.x, c.z);
        float H = s > 0 ? .62f : .5f;
        float sr = .058f - .006f * sat(c.y / H);
        float st = std::max(cr - sr, std::max(-c.y, c.y - H));
        r = U(r, st, m.iron);
        for (float y : {.09f, H * .55f}) r = U(r, tube(cr, c.y, sr + .014f, y, .018f, .006f), m.brass);
        float u = sat((c.y - H + .1f) / .16f);
        float crown = std::max(cr - (.056f + .048f * u * u), std::max(H - .1f - c.y, c.y - H - .05f - .014f * std::cos(ca * 6)));
        crown = std::max(crown * .85f, -std::max(cr - (.04f + .046f * u * u), H - .04f - c.y));
        r = U(r, crown, cr < .04f + .046f * u * u + .006f ? m.dark : c.y > H + .025f ? m.brass : m.ironHi);
        r = U(r, tube(cr, c.y, .046f, H - .03f, .02f, .004f), m.glow);
    }
    return r;
}
D bedroll(v3 p, bool team, const Mats& m) {
    v3 q = p - v3(0, -.265f, -.2f);
    float R = length(v2(q.y, q.z)), an = std::atan2(q.y, q.z);
    if (team) {
        float d = std::max(R - .088f - .004f * std::sin(an * 3 + q.x * 14), std::fabs(q.x) - .285f);
        float sp = std::fabs(std::sin((R * 70 - an) * .5f));
        return {d, std::fabs(q.x) > .278f && sp < .35f ? m.teamDk : m.team};
    }
    float x = std::fabs(std::fabs(q.x) - .15f);
    D r{std::max(std::max(R - .1f, .06f - R), x - .022f), x > .015f ? m.brassDk : m.strap};
    return U(r, std::max(R - .05f, std::fabs(q.x) - .27f), m.strap);
}

// ------------------------------------------------------------------ shoulders and limbs (right side, +X outward)
D padShell(v3 p, float k, bool team, const Mats& m) {
    v3 q = p / k - v3(.035f, -.01f, 0);
    float cut = q.y + .03f + .42f * q.x;
    float e = ellipsoid(q, {.185f, .172f, .195f});
    if (team) {                                         // enamel, with two engraved grooves
        float gv = std::min(std::fabs(cut - .075f), std::fabs(cut - .125f));
        return {std::max(std::max(e + .007f * smoothstep(.012f, .002f, gv), -e - .034f), -cut) * k * .95f, gv < .0065f ? m.teamDk : m.team};
    }
    float rim = std::max(std::max(e - .013f, -e - .036f), std::max(cut - .03f, -cut - .018f));
    D r{rim, m.brass};
    v3 rv = polarY(v3(q.x, 0, q.z), 12);
    r = U(r, ellipsoid(v3(rv.x - .178f, cut - .006f, rv.z), {.014f, .012f, .012f}), m.ironHi);
    float keel = std::max(std::max(e - .02f, -e - .03f), std::max(std::fabs(q.z) - .026f, -cut));
    r = U(r, keel, std::fabs(q.z) > .016f ? m.brassDk : m.brass);
    // a cog on the crown of the shoulder
    v3 g = into(q, {.09f, .152f, 0}, {.5f, .86f, 0}, {0, 0, 1});
    float gr = length(v2(g.x, g.z)), tooth = .072f + .016f * clampf(3 * std::cos(std::atan2(g.x, g.z) * 8), -1, 1);
    r = U(r, std::max(gr - tooth, std::fabs(g.y - .012f) - .02f) * .85f, m.brass);
    r = U(r, ellipsoid(g - v3(0, .03f, 0), {.04f, .03f, .04f}), m.copper);
    // a leather lame below the rim
    v3 l = q - v3(-.01f, -.045f, 0);
    float le = ellipsoid(l, {.17f, .165f, .175f}), lc = l.y + .05f + .5f * l.x;
    r = U(r, std::max(std::max(le, -le - .028f), std::max(lc - .06f, -lc - .02f)), lc < -.002f ? m.brassDk : m.hide);
    r.d *= k;
    return r;
}
D upperArm(v3 p, const Mats& m) {
    float d = smin(rcone(p, {0, 0, 0}, {0, -.3f, 0}, .105f, .078f), ellipsoid(p - v3(.01f, -.15f, .015f), {.098f, .12f, .1f}), .03f);
    float fold = std::sin((p.y + .4f * p.x) * 48);
    D r{d - .005f * fold, fold < -.7f ? m.linenDk : m.linen};
    return U(r, std::max(d - .012f, std::fabs(p.y + .2f + .2f * p.x) - .022f), std::fabs(p.y + .2f + .2f * p.x) > .014f ? m.brassDk : m.strap);
}
D forearm(v3 p, const Mats& m) {
    float d = smin(rcone(p, {0, 0, 0}, {0, -.29f, 0}, .084f, .062f), ellipsoid(p - v3(0, -.09f, .0f), {.098f, .11f, .1f}), .03f);
    D r{d, m.skin};
    r = U(r, std::max(rcone(p, {0, 0, 0}, {0, -.3f, 0}, .102f, .08f), std::fabs(p.y + .02f) - .026f) - .004f, m.linen);       // rolled cuff
    // flared gauntlet
    float u = sat((-p.y - .115f) / .2f);
    float g = std::max(length(v2(p.x, p.z)) - (.118f - .038f * std::sqrt(u)), std::max(p.y + .115f, -p.y - .33f));
    r = U(r, g * .9f, u < .13f ? m.brass : std::fabs(u - .52f) < .07f ? m.brassDk : m.glove);
    return r;
}
// Fist closed on a bar; g = point in the bar's frame (bar along Y, knuckles +Z).
D fist(v3 p0, v3 g0, const Mats& m) {
    v3 p = p0 / HK, g = g0 / HK;
    D r{rcone(p, {0, .03f, 0}, {0, -.035f, 0}, .044f, .046f), m.gloveDk};
    r = U(r, ellipsoid(g - v3(.012f, 0, -.026f), {.044f, .06f, .038f}), m.glove);
    r = U(r, rbox(g - v3(.034f, 0, .002f), {.02f, .05f, .03f}, .012f), m.brass);             // knuckle plate
    for (int i = 0; i < 4; i++) {
        float y = (i - 1.5f) * .027f;
        v3 a{.036f, y, -.02f}, b{.026f, y * 1.02f, .034f}, c{-.026f, y, .03f}, e{-.034f, y, -.004f};
        float f = std::min({rcone(g, a, b, .0185f, .0185f), rcone(g, b, c, .0185f, .017f), rcone(g, c, e, .017f, .013f)});
        r = U(r, f, i % 2 ? m.glove : m.gloveDk);
    }
    r = U(r, std::min(rcone(g, {-.02f, .03f, -.03f}, {-.034f, .055f, .0f}, .022f, .019f), rcone(g, {-.034f, .055f, 0}, {-.012f, .064f, .028f}, .019f, .014f)), m.glove);
    r.d *= HK;
    return r;
}
D thigh(v3 p, const Mats& m) {
    float d = rcone(p, {0, 0, 0}, {0, -.19f, 0}, .145f, .118f);
    float f = std::sin((p.y + .3f * p.z) * 50);
    return {d - .004f * f, m.cloth};
}
D shin(v3 p, const Mats& m) {
    D r{std::max(rcone(p, {0, 0, 0}, {0, -.19f, 0}, .112f, .09f), -p.y - .23f), m.cloth};
    float cuff = p.y + .035f - .25f * std::max(p.z, 0.f);
    r = U(r, std::max(std::max(rcone(p, {0, -.02f, 0}, {0, -.2f, 0}, .128f, .104f), cuff), -p.y - .22f), cuff > -.026f ? m.brassDk : m.hideDk);
    // knee cap: a riveted brass dish
    v3 k = p - v3(0, .012f, .085f);
    float e = ellipsoid(k, {.085f, .09f, .06f});
    r = U(r, e, length(v2(k.x, k.y)) < .03f ? m.copper : length(v2(k.x, k.y)) > .06f ? m.brassDk : m.brass);
    return r;
}
D boot(v3 p, const Mats& m) {
    float d = smin(ellipsoid(p - v3(0, -.01f, -.02f), {.1f, .09f, .11f}), ellipsoid(p - v3(0, -.03f, .11f), {.108f, .078f, .12f}), .04f);
    d = smax(d, -p.y - F + .004f, .01f);
    D r{d, m.hideDk};
    float out = smin(length(v2(p.x, p.z + .02f)) - .112f, length(v2(p.x, p.z - .115f)) - .118f, .04f);
    r = U(r, std::max(out, std::max(p.y + F - .032f, -p.y - F)), m.iron);
    float cap = std::max(ellipsoid(p - v3(0, -.03f, .115f), {.118f, .09f, .128f}), std::max(.125f - p.z, -p.y - F + .01f));
    r = U(r, cap, p.z < .142f ? m.brassDk : m.brass);
    r = U(r, std::max(smin(ellipsoid(p - v3(0, -.01f, -.02f), {.112f, .1f, .122f}), ellipsoid(p - v3(0, -.03f, .11f), {.118f, .09f, .13f}), .04f), std::max(std::fabs(p.z - .055f + .5f * p.y) - .022f, -p.y - F + .02f)), m.strap);
    r = U(r, rbox(p - v3(.0f, .05f, .075f), {.03f, .016f, .026f}, .008f), m.brass);
    return r;
}

// ------------------------------------------------------------------ the bombard: bore along +Z, origin at the drum
const v3 GRIP_R{0, .07f, -.53f}, BAR_R{0, .97f, .24f};
const v3 GRIP_L{-.27f, .13f, .37f}, BAR_L{0, 0, -1};
D cannon(v3 p, const Mats& m) {
    float R = length(v2(p.x, p.y)), z = p.z, an = std::atan2(p.y, p.x);
    auto disc = [&](float r, float z0, float hw, float e = .008f) { return tube(R, z, r, z0, hw, e); };
    auto facet = [&](int n) { float s = 2 * PI / n, b = an - s * std::round(an / s); return R * std::cos(b); };
    // faceted barrel
    float bar = std::max(facet(8) - mixf(.15f, .12f, sat((z - .2f) / .6f)), std::max(.1f - z, z - .85f)) * .95f;
    D r{bar, std::fabs(facet(8) - R) > .0075f ? m.ironHi : m.iron};
    for (float z0 : {.26f, .5f, .72f}) {
        r = U(r, disc(z0 < .3f ? .185f : .162f, z0, .03f), m.brass);
        r = U(r, disc(z0 < .3f ? .172f : .15f, z0, .046f), m.brassDk);
    }
    // belled muzzle with a scalloped crown
    float u = sat((z - .74f) / .28f);
    float bell = .135f + .125f * u * u;
    float end = 1.0f + .022f * std::cos(an * 8);
    float mz = std::max((R - bell) * .78f, std::max(.74f - z, z - end));
    float lip = std::max((R - bell - .012f) * .78f, std::max(end - .045f - z, z - end));
    r = U(r, mz, std::fabs(std::sin(an * 4)) < .16f ? m.brassDk : m.brass);
    r = U(r, lip, m.ironHi);
    float bore = .088f + .115f * u * u;
    r = Carve(r, std::max((R - bore) * .8f, .55f - z), m.dark);
    r = U(r, disc(.094f, .6f, .03f), m.glow);
    // breech with fire slots, then a domed cap
    r = U(r, std::max(R - .165f, std::fabs(z + .27f) - .12f), m.iron);
    float s8 = PI / 4, b8 = an - s8 * std::round(an / s8);
    v3 sl{R * std::sin(b8), R * std::cos(b8) - .165f, z + .27f};
    r = Carve(r, rbox(sl, {.022f, .022f, .062f}, .01f), m.glow);
    r = U(r, disc(.182f, -.375f, .022f), m.brass);
    r = U(r, std::max(ellipsoid(p - v3(0, 0, -.38f), {.16f, .16f, .085f}), z + .38f), m.brassDk);
    r = U(r, disc(.05f, -.46f, .025f), m.brass);
    // rear grip: a D handle
    v3 a{0, .14f, -.41f}, b{0, .18f, -.505f}, c{0, -.055f, -.56f}, e{0, -.11f, -.41f};
    r = U(r, std::min({rcone(p, a, b, .026f, .024f), rcone(p, c, e, .024f, .026f)}), m.brassDk);
    r = U(r, rcone(p, b, c, .027f, .027f), m.strap);
    // side grip: a bar on two brackets
    r = U(r, std::min(rcone(p, {-.1f, .05f, .24f}, {-.27f, .13f, .24f}, .03f, .024f), rcone(p, {-.1f, .05f, .5f}, {-.27f, .13f, .5f}, .03f, .024f)), m.brassDk);
    r = U(r, rcone(p, {-.27f, .13f, .23f}, {-.27f, .13f, .51f}, .026f, .026f), m.strap);
    // sight rail and hammer on top
    r = U(r, rbox(p - v3(0, .158f, .5f), {.018f, .028f, .2f}, .006f), m.ironHi);
    r = U(r, rcone(p, {0, .17f, .68f}, {0, .225f, .7f}, .02f, .008f), m.brass);
    r = U(r, rcone(p, {0, .15f, -.2f}, {0, .25f, -.3f}, .032f, .02f), m.brass);
    return r;
}

D drum(v3 p, const Mats& m) {
    float R = length(v2(p.x, p.y)), z = p.z, an = std::atan2(p.y, p.x);
    auto disc = [&](float r, float z0, float hw, float e = .008f) { return tube(R, z, r, z0, hw, e); };
    // revolving drum: six copper shells between brass plates
    float s6 = PI / 3, a6 = an - PI / 2, b6 = a6 - s6 * std::round(a6 / s6);
    v2 c6{R * std::cos(b6) - .14f, R * std::sin(b6)};
    float shell = std::max(length(c6) - .082f, std::fabs(z) - .15f);
    D r{disc(.15f, 0, .15f), m.iron};
    r = U(r, shell, std::fabs(z - .06f) < .016f || std::fabs(z + .08f) < .012f ? m.brass : m.copper);
    for (float z0 : {-.155f, .155f}) r = U(r, disc(.238f, z0, .02f), m.brass);
    return r;
}

void build(Asset& a) {
    a.cell = 200;
    a.ppm = 51;
    a.anchor = {100, 128};
    a.worldHeight = 68;
    a.lineDepth = .06f;
    a.modelHeight = 1.62f;
    a.triBudget = 13400;
    a.texSize = 1024;
    a.voxel = a.meshVoxel = .0046f;
    a.meshErr = .07f;
    a.aoRadius = .12f;

    Mats m;
    m.skin = a.mat(skin(rgb(0xdc9a70), rgb(0xbb754f)));
    m.skinDk = a.mat(skin(rgb(0xcc7455), rgb(0xb05c44)));
    m.beard = fabric(a, 0xe4d6bb, 0xcdb994, 0xfff6e2);
    m.beardDk = fabric(a, 0xb39c7c, 0x9a8266, 0xcdb795);
    m.singe = fabric(a, 0x6b5448, 0x5a463c, 0x86695a);
    auto lea = [&](int c, int t) { Material l = leather(rgb(c)); l.top = rgb(t); l.topAmt = .5f; l.topNoise = 3; return a.mat(l); };
    m.hide = lea(0xcc6f22, 0xf6a848);
    m.hideDk = lea(0x8f4c1e, 0xbb7233);
    m.strap = lea(0x55423a, 0x7c6458);
    m.cloth = fabric(a, 0x6c5c53, 0x574941, 0x8c7a6e);
    m.capHide = lea(0xe08a36, 0xffc674);
    m.capDk = lea(0xa55c26, 0xcf8744);
    m.linen = fabric(a, 0xcdbfa6, 0xb3a286, 0xefe4cc);
    m.linenDk = fabric(a, 0x97866c, 0x84745c, 0xb3a286);
    m.glove = lea(0x66554d, 0x958277);
    m.gloveDk = lea(0x4e413b, 0x74645b);
    m.brass = painted(a, 0xc08a30, 0xf6d47e, .42f, .6f);
    m.brassDk = painted(a, 0x8d5f28, 0xc08d45, .42f, .5f);
    m.copper = painted(a, 0xb0492c, 0xee8f66, .42f, .55f);
    m.copperDk = painted(a, 0x7a3020, 0xa85a40, .42f);
    m.iron = painted(a, 0x57524f, 0x8d8680, .42f, .5f);
    m.ironHi = painted(a, 0x7d7771, 0xbdb6aa, .42f, .6f);
    m.dark = a.mat(flat(rgb(0x2b211c)));
    m.glow = a.mat(glow(rgb(0xff8c1e), 2.1f, .9f));
    m.lens = a.mat(glow(rgb(0xffb638), 1.1f, .5f, false));
    m.spark = a.mat(glow(rgb(0xfff3c4), 1.3f, .3f, false));
    Material t = metal(rgb(0xdcdcdc), 30, .55f, .4f);
    t.metal = .25f; t.team = true; t.vary = .12f;
    m.team = a.mat(t);
    m.teamDk = teamCloth(a, 0xa0a0a0, 0x8a8a8a);

    Body b;
    b.hip = .44f; b.spine = .1f; b.chest = .16f; b.neck = .2f; b.head = .04f;
    b.clavX = .1f; b.clavY = .13f; b.shoulder = .235f; b.upper = .3f; b.fore = .29f;
    b.hipX = .15f; b.hipY = -.03f; b.thigh = .19f; b.shin = .19f; b.armOut = 20;
    humanoid(a, b);
    a.bone("pack", "chest", {0, 0, -.19f});
    a.bone("beard", "head", {0, 0, 0});
    for (int s : {-1, 1}) a.bone("pad" + sfx(s), "clav" + sfx(s), {s * .235f, .02f, 0});
    a.bone("cannon", "root", GUN0, {-5, -9, 0});
    a.bone("drum", "cannon", {0, 0, 0});
    { Bone& q = a.B("beard"); q.dyn = true; q.tip = {0, -.36f, .28f}; q.stiff = 150; q.damp = 13; q.grav = 1; q.maxAngle = 9; }

    a.part("hips", "pelvis", {-.48f, -.26f, -.46f}, {.48f, .17f, .46f}, [=](v3 p) { return hips(p, m); });
    a.part("torso", "chest", {-.42f, -.36f, -.28f}, {.42f, .3f, .34f}, [=](v3 p) { return torso(p, m); });
    a.part("face", "head", {-.17f, -.06f, -.17f}, {.17f, .28f, .29f}, [=](v3 p) { return face(p, m); });
    a.part("cap", "head", {-.24f, -.07f, -.22f}, {.24f, .35f, .24f}, [=](v3 p) { return cap(p, m); }, 1);
    a.part("beard", "beard", {-.34f, -.48f, -.02f}, {.34f, .16f, .46f}, [=](v3 p) { return beard(p, m); });
    a.part("boiler", "pack", {-.36f, -.24f, -.45f}, {.36f, .96f, .08f}, [=](v3 p) { return boiler(p, m); });
    a.part("bedroll", "pack", {-.31f, -.38f, -.32f}, {.31f, -.15f, -.08f}, [=](v3 p) { return bedroll(p, true, m); }, 1).team = true;
    a.part("bedstrap", "pack", {-.31f, -.39f, -.33f}, {.31f, -.14f, -.07f}, [=](v3 p) { return bedroll(p, false, m); }, 2);
    for (int s : {-1, 1}) {
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        auto P = [&](const std::string& n, const std::string& bone, v3 lo, v3 hi, ShapeFn f, int g = 0) -> Part& {
            if (s < 0) { std::swap(lo.x, hi.x); lo.x *= -1; hi.x *= -1; }
            return a.part(n + sfx(s), bone + sfx(s), lo, hi, [=](v3 p) { return f(mir(p)); }, g);
        };
        float k = s < 0 ? 1.1f : .94f;
        P("pad", "pad", {-.2f, -.16f, -.24f}, {.28f, .22f, .24f}, [=](v3 p) { return padShell(p, k, true, m); }).team = true;
        P("padrim", "pad", {-.24f, -.28f, -.26f}, {.3f, .26f, .26f}, [=](v3 p) { return padShell(p, k, false, m); }, 1);
        P("arm", "arm", {-.13f, -.4f, -.13f}, {.13f, .12f, .14f}, [=](v3 p) { return upperArm(p, m); });
        P("fore", "fore", {-.14f, -.37f, -.14f}, {.14f, .11f, .14f}, [=](v3 p) { return forearm(p, m); });
        m3 Rg = transpose(rotX(90));
        P("hand", "hand", {-.12f, -.22f, -.16f}, {.12f, .12f, .16f}, [=](v3 p) { return fist(p, Rg * (p - v3(0, -GRIP, 0)), m); });
        P("thigh", "thigh", {-.17f, -.33f, -.17f}, {.17f, .17f, .17f}, [=](v3 p) { return thigh(p, m); });
        P("shin", "shin", {-.15f, -.32f, -.15f}, {.15f, .13f, .17f}, [=](v3 p) { return shin(p, m); });
        P("foot", "foot", {-.15f, -.1f, -.16f}, {.15f, .12f, .27f}, [=](v3 p) { return boot(p, m); });
    }
    a.part("cannon", "cannon", {-.34f, -.3f, -.62f}, {.3f, .3f, 1.06f}, [=](v3 p) { return cannon(p, m); });

    a.part("drum", "drum", {-.26f, -.26f, -.19f}, {.26f, .26f, .19f}, [=](v3 p) { return drum(p, m); });

    // Control channels: hand targets as in mkt::handTo, but arm.rot holds the way the elbow should point and
    // fore.pos.x how firmly the hand holds its grip on the bombard (1 = follows the gun exactly).
    Limbs limbs;
    limbs.tilt = 0;
    a.rig = [&a, limbs](Pose& P) {
        Xf gun = fk(a, P, a.boneIndex("cannon"));
        for (int s : {-1, 1}) {
            int h = a.boneIndex("hand" + sfx(s)), f = a.boneIndex("fore" + sfx(s)), u = a.boneIndex("arm" + sfx(s));
            float w = sat(P.pos[f].x);
            P.pos[f] = v3(0.f);
            v3 B = gun.dir(normalize(s > 0 ? BAR_R : BAR_L));
            v3 want = s > 0 ? gun.dir({0, -.25f, 1}) : gun.dir({.85f, -.5f, 0});
            v3 S = normalize(want - B * dot(want, B)), N = cross(B, S);
            v3 at = gun(s > 0 ? GRIP_R : GRIP_L) - S * GRIP;
            P.pos[h] = mix(P.pos[h], at, w);
            P.rot[h] = mix(P.rot[h], B * 100.f, w);
            P.rot[f] = mix(P.rot[f], N * 100.f, w);
            v3 el = normalize(P.rot[u]);
            P.rot[u] = v3(0.f);
            v3 th = normalize(P.pos[h] - fk(a, P, u).t);
            P.rot[u] = normalize(cross(th, el)) * 100.f;
        }
        solveLimbs(a, P, limbs);
        for (int s : {-1, 1}) {
            v3 d = fk(a, P, a.boneIndex("chest")).inverse().dir(fk(a, P, a.boneIndex("arm" + sfx(s))).dir({0, -1, 0}));
            P.rot[a.boneIndex("pad" + sfx(s))] += v3(clampf(d.z * -22, -22, 18), 0, s * clampf((d.y + .7f) * 26, -6, 20));
        }
    };

    // ================================================================== animation
    auto gun = [&](Pose& p, v3 at, float pitch, float yaw, float roll = 0) { Sym{a, p}.t("cannon", at.x - GUN0.x, at.y - GUN0.y, at.z - GUN0.z).r("cannon", pitch + 5, yaw + 9, roll); };
    auto hold = [&](Pose& p, int s, v3 elbow) {
        p.pos[a.boneIndex("fore" + sfx(s))].x = 1;
        p.rot[a.boneIndex("arm" + sfx(s))] = normalize(elbow) * 100.f;
        p.pos[a.boneIndex("hand" + sfx(s))] = v3(0.f);
    };
    auto reach = [&](Pose& p, int s, v3 at, v3 bar, v3 knuckles, v3 elbow) {
        v3 B = normalize(bar), S = normalize(knuckles - B * dot(knuckles, B));
        p.pos[a.boneIndex("fore" + sfx(s))].x = 0;
        p.pos[a.boneIndex("hand" + sfx(s))] = at;
        p.rot[a.boneIndex("hand" + sfx(s))] = B * 100.f;
        p.rot[a.boneIndex("fore" + sfx(s))] = cross(B, S) * 100.f;
        p.rot[a.boneIndex("arm" + sfx(s))] = normalize(elbow) * 100.f;
    };
    const v3 ER{.75f, .1f, -.6f}, EL{-.6f, -.5f, .25f};
    auto stance = [&](float sink, float br) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", -.03f, -.025f - sink, 0);
        s.r("pelvis", -2, 12, 0).r("spine", -2 + br, 8, 2).r("chest", 4 - 1.5f * br, 14, 3);
        s.r("neck", 2, -14, 0).r("head", 2 + br, -16, -4);
        footTo(a, p, -1, {-.24f, F, .17f}, -6, 0, 10);
        footTo(a, p, 1, {.25f, F, -.1f}, 38, 0, 6);
        gun(p, {.41f, .47f - .012f * br, .25f}, -5 + .8f * br, -9);
        hold(p, 1, ER);
        hold(p, -1, EL);
        p.glow = .9f + .25f * br;
        return p;
    };
    Pose rest = stance(0, 0);
    {
        Clip& c = a.clip("idle", 16, 8, true);
        c.keys = {{0, rest}, {.5f, stance(.014f, 1)}};
        c.fx = [&a](float t, Pose& p) { p.rot[a.boneIndex("pack")].z += .7f * std::sin(8 * PI * t); };
    }
    {
        Clip& c = a.clip("run", 12, 16, true);
        c.travel = {0, 0, 1.2f};
        for (int i = 0; i < 8; i++) {
            float t = i / 8.f, sw = std::cos(2 * PI * t), sd = std::sin(2 * PI * t), bob = std::cos(4 * PI * (t - .28f));
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", .03f * sd, -.02f + .028f * bob, 0);
            s.r("pelvis", 10, -8 * sw + 8, 7 * sd).r("spine", 8, 5 * sw + 6, -3 * sd).r("chest", 8, 5 * sw + 10, -5 * sd);
            s.r("neck", -10, -10, 0).r("head", -10, -12, 3 * sd);
            s.r("pack", -3 * bob, 0, 3 * sd);
            for (int k : {1, -1}) {
                float q = std::fmod(t + (k > 0 ? 0 : .5f), 1.f) * 2;
                float u = q < 1 ? q : 1 - smoothstep(1, 2, q), lift = q < 1 ? 0 : std::sin(PI * (q - 1));
                float pitch = q < 1 ? -14 + 40 * u * u : mixf(46, -14, smoothstep(1, 1.9f, q));
                footTo(a, p, k, {k * .17f, 0, .2f - .4f * u}, k * 10, pitch, 8);
                p.pos[a.boneIndex("foot" + sfx(k))].y = F + .13f * lift + soleLift(pitch, .232f, .13f, F);
            }
            gun(p, {.4f + .02f * sd, .49f + .022f * std::cos(4 * PI * (t - .36f)), .24f - .02f * sw}, -9 + 3 * bob, -10 + 3 * sw, 5 * sd);
            hold(p, 1, ER);
            hold(p, -1, EL);
            c.keys.push_back({t, p});
        }
    }
    {  // attack: he sets his weight, shoves the gun out, and the recoil drives him back on his heels
        Clip& c = a.clip("attack", 16, 20, false, 8);
        Pose rest0 = rest, load = stance(.03f, 0), fire = stance(.02f, 0), kick = stance(.05f, 0), settle = stance(.03f, 0);
        Sym{a, load}.t("root", -.02f, -.06f, -.06f).r("pelvis", -6, 16, 0).r("spine", -4, 10, 3).r("chest", 2, 18, 5).r("head", 6, -20, -6);
        gun(load, {.43f, .42f, .06f}, 4, -14, -10);
        Sym{a, rest0}.r("drum", 0, 0, -60);
        load.glow = 2.2f;
        Sym{a, fire}.t("root", -.02f, -.04f, .07f).r("pelvis", 6, 10, 0).r("spine", 6, 6, 0).r("chest", 10, 8, 0).r("head", -8, -12, 0);
        gun(fire, {.4f, .5f, .42f}, -3, -7);
        fire.glow = 4.f;
        Sym{a, kick}.t("root", .01f, -.07f, -.17f).r("pelvis", -13, 14, 0).r("spine", -11, 10, 4).r("chest", -11, 20, 7).r("head", 14, -22, -4).r("pack", 8, 0, 0).r("drum", 0, 0, 0);
        gun(kick, {.45f, .6f, .02f}, -36, -12, 8);
        kick.glow = 3.f;
        Sym{a, settle}.t("root", -.01f, -.05f, -.03f).r("chest", 4, 16, 3).r("pack", -3, 0, 0);
        gun(settle, {.42f, .46f, .2f}, -3, -9);
        c.keys = {{0, rest0}, {4.5f / 15, load, .7f, 1.6f}, {8.f / 15, fire, .0f, .6f}, {9.6f / 15, kick, .4f}, {12.3f / 15, settle, .6f}, {1, rest, 1}};
    }
    {  // cast: he up-ends the bombard like a mortar and hammers his fist skyward
        Clip& c = a.clip("cast", 17, 18, false, 8);
        Pose heft = stance(.05f, 0), slam = stance(.07f, 0), after = stance(.05f, 0);
        Sym{a, heft}.t("root", -.02f, -.02f, -.03f).r("pelvis", -6, 10, 0).r("spine", -4, 6, 4).r("chest", -4, 8, 6).r("head", -2, -12, -4);
        gun(heft, {.42f, .8f, .32f}, -52, -8);
        reach(heft, -1, {-.52f, .95f, .22f}, {.3f, .9f, .3f}, {-.3f, .3f, 1}, {-.8f, -.5f, -.3f});
        heft.glow = 2.f;
        Sym{a, slam}.t("root", -.05f, -.075f, .02f).r("pelvis", 8, 10, -2).r("spine", 4, 4, -4).r("chest", -2, 2, -8).r("neck", -8, -8).r("head", -14, -10, 4).r("pack", -5, 0, 0);
        gun(slam, {.42f, .672f, .3f}, -80, -6);
        reach(slam, -1, {-.5f, 1.36f, .16f}, {1, .1f, .1f}, {-.1f, 1, .1f}, {-.9f, -.2f, .1f});
        slam.glow = 4.f;
        after = slam;
        Sym{a, after}.t("root", -.04f, -.055f, .01f).r("head", -18, -10, 4).r("pack", 2, 0, 0);
        reach(after, -1, {-.52f, 1.3f, .18f}, {1, .1f, .1f}, {-.1f, 1, .1f}, {-.9f, -.2f, .1f});
        after.glow = 2.4f;
        for (Pose* q : {&heft, &slam, &after}) hold(*q, 1, {.9f, .1f, -.3f});
        c.keys = {{0, rest}, {4.5f / 16, heft, .5f, 1.6f}, {8.f / 16, slam, .2f}, {11.f / 16, after, .7f}, {1, rest, 1}};
    }
    {  // death: staggered, the gun drops from his hands, he sinks to his knees and topples on his face
        Clip& c = a.clip("death", 16, 14, false);
        Pose hit = stance(.02f, 0), knees = a.pose(), down = a.pose();
        Sym{a, hit}.t("root", -.04f, -.03f, -.1f).r("pelvis", -10, 14).r("spine", -8, 8, 5).r("chest", -10, 10, 8).r("head", -12, -8, 8);
        gun(hit, {.5f, .47f, .28f}, -4, -2, -15);
        reach(hit, 1, {.62f, .72f, .1f}, {0, .6f, .8f}, {.7f, -.3f, .5f}, {.6f, .4f, -.6f});
        reach(hit, -1, {-.62f, .9f, .22f}, {0, .7f, .7f}, {-.7f, .2f, .5f}, {-.6f, -.4f, -.5f});
        Sym{a, knees}.t("root", -.04f, -.16f, .04f).r("pelvis", 8, 4).r("spine", 14, 4, 3).r("chest", 14, 4, 4).r("neck", 8).r("head", 14, 0, 6);
        footTo(a, knees, 1, {.2f, .12f, -.2f}, 12, 64, 8);
        footTo(a, knees, -1, {-.22f, .12f, -.16f}, -10, 64, 8);
        gun(knees, {.62f, .262f, .34f}, -1.2f, 14, -40);
        reach(knees, 1, {.48f, .3f, .22f}, {-.3f, .3f, .9f}, {.4f, -1, .2f}, {.8f, .2f, -.5f});
        reach(knees, -1, {-.5f, .34f, .24f}, {.3f, .3f, .9f}, {-.4f, -1, .2f}, {-.8f, .2f, -.5f});
        Sym{a, down}.t("root", -.05f, -.1f, .0f).r("pelvis", 78, 6, 0).r("spine", 6, 0, 3).r("chest", 4, 0, 4).r("neck", -14, 10).r("head", -10, 24, 4).r("pack", 0, 0, 5);
        footTo(a, down, 1, {.24f, .12f, -.42f}, 24, 100, 8);
        footTo(a, down, -1, {-.24f, .12f, -.44f}, -14, 100, 8);
        gun(down, {.68f, .262f, .34f}, -1.2f, 22, -62);
        reach(down, 1, {.5f, .13f, .62f}, {-.9f, .0f, .4f}, {.4f, -.1f, .9f}, {.9f, .4f, -.3f});
        reach(down, -1, {-.56f, .13f, .46f}, {.9f, 0, .5f}, {-.5f, -.1f, .8f}, {-.9f, .4f, -.3f});
        down.glow = .15f;
        auto g = std::make_shared<Ground>(a, std::vector<std::string>{"hand", "foot", "fore", "arm", "cannon"});
        c.keys = {{0, rest}, {2.f / 15, hit, .4f, 1.3f}, {6.f / 15, knees, .4f, 1.4f}, {9.5f / 15, down, .6f}, {1, down, 1}};
        c.fx = [&a, g](float t, Pose& p) {
            for (int s : {-1, 1}) {
                int f = a.boneIndex("foot" + sfx(s));
                p.pos[f].y = std::max(p.pos[f].y, ankleFloor(p.rot[f].x, .235f, .13f, F, .1f));
            }
            Pose q = p;
            a.rig(q);
            float low = g->lowest(a, q);
            float k = smoothstep(.16f, .4f, t);
            p.pos[a.boneIndex("root")].y += (.004f - low) * k;
            // once dropped, the bombard lies in model space whatever the trunk does
            p.pos[a.boneIndex("cannon")].y -= p.pos[a.boneIndex("root")].y * smoothstep(.1f, .34f, t);
        };
    }
}
}  // namespace
FORGE_ASSET("hero9", build);
