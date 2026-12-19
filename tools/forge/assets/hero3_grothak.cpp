// hero3 - Tor, the Living Mountain. A silverback built of boulders: no neck, the head slung low between
// shoulders like crags, a ridge of broken standing stones along the hump, and arms that reach the ground so
// that he walks on his knuckles. Every boulder is cut by a handful of flat planes, each painted its own step
// of granite. Moss lies on everything that faces the sky; an amber heart burns between the chest slabs.
// Palette: warm granite, moss, amber. Team accent: the ragged war mantle and the wrist wraps.
#include <memory>
#include "kit_mkt.h"
using namespace mkt;

namespace {
struct Mats {
    int st[3], dk[3], lt[3], joint, moss, mossDk, amber, crystal, amberDk, eye, dark, tooth, rope, team, teamHi, teamDk;
};
constexpr float F = .15f;      // ankle height
constexpr float HEART = .19f;   // how far the heart sits below the chest bone
constexpr float HS = 1.2f;      // the head is sculpted at 1 and worn at this size
constexpr float FIST = .353f;   // wrist height of a fist resting on its knuckles

// A boulder: an ellipsoid cut by n planes at jittered support distances.
struct Rock {
    v3 c;
    m3 R;       // world -> rock
    v3 r;
    int n;
    float k;
    v3 dir[18];
    float sup[18];
    int shade[18];
    Rock(v3 c, v3 r, uint32_t seed, v3 e = {}, int n = 14, float jit = .16f, float k = .012f) : c(c), R(transpose(euler(e))), r(r), n(n), k(k) {
        m3 J = rotY(hashf(hash32(seed)) * 360.f) * rotX(hashf(hash32(seed + 7u)) * 360.f);
        for (int i = 0; i < n; i++) {
            float y = 1.f - (i + .5f) * 2.f / n, q = std::sqrt(std::max(0.f, 1.f - y * y)), phi = i * 2.39996323f;
            dir[i] = J * v3(std::cos(phi) * q, y, std::sin(phi) * q);
            sup[i] = length(dir[i] * r) * (1.f - jit * hashf(hash32(seed * 31u + i)));
            shade[i] = (int)(hashf(hash32(seed * 17u + i * 5u)) * 2.99f);
        }
    }
    float dist(v3 p) const { int s; return eval(p, s); }
    float eval(v3 p, int& s) const {
        p = R * (p - c);
        float d = -1e9f, b = -1e9f;
        s = 0;
        for (int i = 0; i < n; i++) {
            float pl = dot(p, dir[i]) - sup[i];
            if (pl > b) { b = pl; s = shade[i]; }
            d = i ? smax(d, pl, k) : pl;
        }
        return smax(d, ellipsoid(p, r * 1.05f), k);
    }
    D operator()(v3 p, const int* m) const {
        int s;
        float d = eval(p, s);
        return {d, m[s]};
    }
};
using Rocks = std::vector<Rock>;
// Hard union, with a dark seam where two boulders meet.
D pile(v3 p, const Rocks& rs, const int* m, int seam) {
    D r{1e9f, m[0]};
    float second = 1e9f;
    for (const Rock& k : rs) {
        D q = k(p, m);
        if (q.d < r.d) { second = r.d; r = q; } else second = std::min(second, q.d);
    }
    if (second - r.d < .014f) r.m = seam;
    return r;
}
// Moss: a soft broken blanket over `base`, above a lobed line at height y0, with bare rock showing through.
D moss(v3 p, float base, float y0, float ph, const Mats& m, float th = .03f, float bare = .1f) {
    float w = .05f * std::sin(p.x * 13 + ph) + .045f * std::sin(p.z * 15 + 2 * ph + 1.5f * std::sin(p.x * 7));
    float n = fbm(p * 3.4f + v3(ph * 3.1f, 0, ph), 2, 5u), tuft = fbm(p * 9.f, 2, 9u);
    float line = std::min(p.y - y0 - w, (bare - n) * .24f);
    float d = smax(base - th * sat(line / .05f + .35f) - .016f * tuft, -line, .03f) * .8f;
    return {d, line < .03f || tuft < -.3f ? m.mossDk : m.moss};
}
// A broken standing stone growing from o along dir: five-sided, tapering, its top sheared off at a slant.
D spire(v3 p, v3 o, v3 dir, v3 nrm, float w, float h, float slant, const Mats& m) {
    v3 q = into(p, o, dir, nrm);
    float an = std::atan2(q.z * 1.45f, q.x), R = length(v2(q.x, q.z * 1.45f)), sec = 2 * PI / 5;
    int i = (int)std::lround(an / sec + .2f) + 5;
    float b = an + .2f * sec - sec * (i - 5);
    float t = sat(q.y / h);
    float d = R * std::cos(b) - w * (1.12f - .55f * t);
    float cut = (q.y - h + slant * q.x) / std::sqrt(1 + slant * slant);
    float chip = dot(q - v3(0, h * .62f, 0), normalize(v3(slant > 0 ? -1.f : 1.f, .42f, .5f))) - w * .52f;   // a flake lost from the far shoulder
    d = std::max(d * .72f, std::max(std::max(cut, chip), -q.y - .05f));
    return {d, cut > -.03f || chip > -.012f ? m.lt[0] : t < .3f ? m.st[i % 3] : m.lt[1 + i % 2]};
}

// Cut amber: a six-sided spike, widest a third of the way up, its facets painted light and dark by turns.
D shard(v3 p, float w, float h, const Mats& m) {
    float an = std::atan2(p.z, p.x), sec = PI / 3;
    int i = (int)std::floor(an / sec) + 6;
    float R = length(v2(p.x, p.z)) * std::cos(an - sec * (i - 6 + .5f)), t = p.y / h;
    float prof = t < .34f ? mixf(.62f, 1.f, t / .34f) : (1 - t) / .66f;
    return {std::max((R - w * prof) * .9f, -p.y - .05f), (i + (t < .34f)) % 2 ? m.crystal : m.amberDk};
}

// ------------------------------------------------------------------ trunk (chest space)
struct Trunk {
    Rocks ribs{{{0, .06f, .04f}, {.56f, .47f, .46f}, 13}, {{.24f, -.02f, .33f}, {.28f, .25f, .2f}, 15, {-8, 14, 8}}, {{-.24f, -.02f, .33f}, {.28f, .25f, .2f}, 16, {-8, -14, -8}},
               {{.2f, -.28f, .25f}, {.24f, .19f, .2f}, 25}, {{-.2f, -.28f, .25f}, {.24f, .19f, .2f}, 26}};
    Rocks hump{{{0, .36f, -.12f}, {.6f, .34f, .44f}, 14, {14, 0, 0}, 16}, {{.33f, .4f, .0f}, {.32f, .25f, .32f}, 17}, {{-.34f, .38f, -.02f}, {.32f, .26f, .33f}, 18}};
};
D torso(v3 p, const Trunk& T, const Mats& m) {
    D r = pile(p, T.ribs, m.st, m.dk[2]);
    D h = pile(p, T.hump, m.st, m.dk[2]);
    // fissures running out from the heart
    static const v2 V[][2] = {{{.0f, .0f}, {.13f, .1f}}, {{.13f, .1f}, {.2f, .08f}}, {{.2f, .08f}, {.33f, .17f}}, {{0, 0}, {-.14f, .07f}}, {{-.14f, .07f}, {-.2f, .15f}}, {{-.2f, .15f}, {-.36f, .14f}},
                              {{0, 0}, {.1f, -.12f}}, {{.1f, -.12f}, {.22f, -.15f}}, {{0, 0}, {-.08f, -.13f}}, {{-.08f, -.13f}, {-.2f, -.2f}}, {{0, 0}, {.02f, -.26f}}};
    float v = 1e9f;
    v2 c{p.x, p.y + HEART};
    for (auto& s : V) v = std::min(v, segment2(c, s[0], s[1]) - .024f + .035f * length(c));
    r = Carve(r, std::max(std::max(v, -(r.d + .035f)), .15f - p.z), m.amber);
    // the heart: a cut crystal in a socket
    v3 k = p - v3(0, -HEART, .455f);
    r = Carve(r, ellipsoid(k, {.155f, .17f, .13f}), m.dk[2]);
    r = U(r, shard(v3(k.x, k.y + .13f, k.z + .02f), .125f, .33f, m));
    r = U(r, shard(into(k, {.05f, -.1f, .0f}, {.5f, 1, .1f}, {0, 0, 1}), .06f, .2f, m));
    return U(r, h);
}
D ridge(v3 p, const Trunk& T, const Mats& m) {
    float base = 1e9f;
    for (const Rock& k : T.hump) base = std::min(base, k.dist(p));
    D r = moss(p, base, .4f + .1f * std::fabs(p.x) - .25f * std::min(p.z + .1f, 0.f) + .3f * std::max(p.z - .16f, 0.f), 1.f, m, .046f, .2f);
    r = U(r, spire(p, {.03f, .52f, -.14f}, {.06f, 1, -.34f}, {.25f, .3f, 1}, .2f, .62f, .9f, m));
    r = U(r, spire(p, {.32f, .48f, -.16f}, {.46f, 1, -.36f}, {-.2f, .3f, 1}, .16f, .44f, 1.1f, m));
    r = U(r, spire(p, {-.28f, .48f, -.14f}, {-.4f, 1, -.32f}, {.3f, .3f, 1}, .175f, .5f, -1.f, m));
    r = U(r, spire(p, {-.05f, .46f, -.38f}, {-.1f, 1, -.95f}, {0, .8f, 1}, .14f, .36f, .8f, m));
    // the amber that fills him breaks out in front of them
    for (auto& g : {std::pair<v3, v3>{{-.13f, .54f, .08f}, {-.3f, 1, .3f}}, {{.03f, .53f, .13f}, {.3f, 1, .75f}}, {{-.27f, .5f, .13f}, {-.8f, 1, .7f}}}) {
        float k = g.first.x == -.13f ? 1.1f : g.first.x > 0 ? .55f : .7f;
        r = U(r, shard(into(p, g.first, g.second, {0, 0, 1}), .105f * k, .46f * k, m));
    }
    return r;
}
// War mantle: a ragged hide-weight cloth slung behind the stones.
D mantle(v3 p, bool team, const Mats& m) {
    v3 q = p - v3(0, 0, -.04f);
    float an = std::atan2(q.x, -q.z);                             // 0 = straight back
    float rr = length(v2(q.x / .67f, q.z / .6f));
    float dn = std::max(.16f - p.y, 0.f);
    float prof = p.y > .16f ? std::sqrt(std::max(.05f, 1 - sq((p.y - .16f) / .66f))) : 1 + .26f * dn;
    float fold = std::sin(an * 9 + .8f * std::sin(p.y * 6));
    float s = (rr - prof - .04f * fold * sat(dn * 3 + .2f)) * .6f;
    float top = .44f + .05f * std::cos(an * 3);
    if (team) {
        float tri = std::fabs(std::fmod(an * 2.1f + 20.3f, 1.f) - .5f) * 2;
        float hem = -.5f + .2f * tri + .13f * an * an + .04f * std::sin(an * 11);
        float side = (std::fabs(an) - 1.5f) * .6f;
        float d = std::max(std::fabs(s) - .02f, std::max(std::max(hem - p.y, p.y - top) * .75f, side));
        float u = std::fabs(an) * .62f, pk = p.y + 1.15f * u;           // two nested peaks painted on the back
        bool sigil = (std::fabs(pk - .33f) < .04f && u < .4f) || (std::fabs(pk - .17f) < .04f && u < .27f);
        return {d * .9f, p.y - hem < .05f ? m.teamDk : sigil ? m.teamDk : m.team};
    }
    // braided rope along its collar, and two stone toggles
    float tw = .01f * std::sin(an * 46 + p.y * 60);
    float d = std::max(length(v2(s, p.y - top)) - .042f - tw, (std::fabs(an) - 1.62f) * .6f) * .8f;
    D r{d, tw > .004f ? m.lt[0] : m.rope};
    for (int k : {-1, 1}) r = U(r, octa((p - v3(k * .62f, .44f, -.02f)) * v3(1, .8f, 1), .13f), m.lt[1]);
    return r;
}

// ------------------------------------------------------------------ head
struct Head {
    Rock skull{{0, .13f, -.02f}, {.27f, .22f, .27f}, 21}, crest{{0, .29f, -.07f}, {.13f, .16f, .25f}, 33, {-14, 0, 0}}, muzzle{{0, -.042f, .24f}, {.175f, .098f, .165f}, 36, {}, 14, .1f};
    Rock brow{{.118f, .178f, .205f}, {.18f, .06f, .125f}, 35, {14, 14, 19}, 12, .1f}, jaw{{0, -.11f, .15f}, {.24f, .095f, .22f}, 22, {-6, 0, 0}, 14, .1f};
    Rock cheek{{.225f, .0f, .05f}, {.1f, .19f, .15f}, 38, {0, 0, 10}, 12};
};
D head(v3 p, const Head& H, const Mats& m) {
    v3 q = mirrorX(p);
    D r = H.skull(p, m.st);
    r = U(r, H.crest(p, m.lt));
    r = U(r, H.cheek(q, m.st));
    r = Carve(r, ellipsoid(rot(q - v3(.122f, .09f, .25f), {0, 0, -16}), {.092f, .056f, .09f}), m.dark);
    r = U(r, ellipsoid(rot(q - v3(.12f, .086f, .212f), {0, 14, -18}), {.062f, .034f, .04f}), m.eye);
    r = U(r, H.brow(q, m.st));
    r = U(r, H.muzzle(p, m.st));
    r = U(r, rbox(p - v3(0, -.1f, .16f), {.15f, .05f, .17f}, .04f), m.dark);                                    // palate
    r = Carve(r, ellipsoid(rot(q - v3(.056f, .0f, .385f), {0, 0, 30}), {.034f, .022f, .05f}), m.dark);         // nostrils
    for (float x : {.032f, .084f}) r = U(r, rbox(q - v3(x, -.13f, .325f), {.021f, .026f, .021f}, .007f), m.tooth);
    float b = std::min(H.skull.dist(p), H.crest.dist(p));
    return U(r, moss(p, b, .33f + .5f * p.z, 2.4f, m, .026f, .3f));
}
D jaw(v3 p, const Head& H, const Mats& m) {       // hinged at the cheeks
    v3 q = mirrorX(p);
    D r = H.jaw(p, m.lt);
    r = U(r, rbox(p - v3(0, -.05f, .15f), {.15f, .03f, .15f}, .02f), m.dark);
    return U(r, rcone(q, {.125f, -.08f, .31f}, {.15f, .09f, .375f}, .048f, .012f), m.tooth);                   // blunt tusks
}

// ------------------------------------------------------------------ limbs (right side, +X outward)
struct Limb {
    Rocks pad{{{.06f, .02f, 0}, {.36f, .34f, .37f}, 41, {}, 15}, {{.2f, .13f, -.02f}, {.27f, .2f, .3f}, 42, {0, 0, -24}}};
    Rocks upper{{{.02f, -.28f, .0f}, {.23f, .36f, .25f}, 44}, {{.05f, -.46f, .04f}, {.2f, .22f, .2f}, 45}};
    Rocks fore{{{.0f, -.3f, .02f}, {.27f, .4f, .28f}, 46, {}, 15}, {{.14f, -.19f, -.03f}, {.2f, .29f, .24f}, 47, {0, 0, 8}}, {{.0f, -.05f, -.14f}, {.18f, .17f, .16f}, 48}};
    Rocks fist{{{0, -.12f, -.01f}, {.26f, .2f, .23f}, 51}, {{-.2f, -.14f, .12f}, {.09f, .15f, .1f}, 56, {24, 0, 24}}};
    Rocks knuckle{{{-.15f, -.2f, .13f}, {.085f, .135f, .13f}, 61, {}, 12, .1f}, {{-.045f, -.205f, .155f}, {.085f, .14f, .13f}, 62, {}, 12, .1f},
                  {{.06f, -.205f, .15f}, {.085f, .14f, .13f}, 63, {}, 12, .1f}, {{.165f, -.195f, .12f}, {.085f, .13f, .125f}, 64, {}, 12, .1f}};
    Rocks thigh{{{.02f, -.13f, .03f}, {.25f, .29f, .27f}, 71}};
    Rocks shin{{{0, -.15f, 0}, {.185f, .24f, .2f}, 73}, {{0, .0f, .11f}, {.15f, .14f, .12f}, 74}};
    Rocks foot{{{0, -.02f, .02f}, {.2f, .15f, .24f}, 76}, {{-.12f, -.07f, .24f}, {.085f, .09f, .13f}, 77, {}, 12, .1f}, {{.01f, -.07f, .27f}, {.085f, .09f, .13f}, 78, {}, 12, .1f}, {{.14f, -.07f, .23f}, {.08f, .09f, .12f}, 79, {}, 12, .1f}};
};
D shoulder(v3 p, bool big, const Limb& L, const Mats& m) {
    D r = pile(p, L.pad, m.st, m.dk[2]);
    float b = std::min(L.pad[0].dist(p), L.pad[1].dist(p));
    if (big) r = U(r, moss(p, b, .12f, .3f, m, .046f, .24f));
    r = U(r, spire(p, {.24f, .2f, -.06f}, {.75f, 1, -.25f}, {-.6f, .5f, .4f}, big ? .15f : .12f, big ? .38f : .3f, .9f, m));
    if (big) r = U(r, spire(p, {.32f, .12f, .14f}, {1, .8f, .4f}, {-.6f, .8f, 0}, .1f, .25f, -.8f, m));
    return r;
}
// His clan's colours, knotted over the bare shoulder.
D drape(v3 p, const Limb& L, const Mats& m) {
    float b = smin(L.pad[0].dist(p), L.pad[1].dist(p), .06f), an = std::atan2(p.z, p.x - .08f);
    float tri = std::fabs(std::fmod(an * 1.75f + 20.2f, 1.f) - .5f) * 2, fold = std::sin(an * 8 + 5 * p.y);
    float hem = -.04f + .15f * tri + .05f * std::sin(an * 2 + 1);
    float d = smax(b - .038f - .01f * fold, (hem - p.y) * .8f, .012f) * .85f;
    return {d, p.y - hem < .045f ? m.teamDk : p.y - hem < .085f ? m.teamHi : m.team};
}
D upperArm(v3 p, const Limb& L, const Mats& m) {
    D r = pile(p, L.upper, m.dk, m.dk[2]);
    return U(r, sphere(p, .2f), m.joint);
}
D foreArm(v3 p, const Limb& L, const Mats& m) {
    D r = pile(p, L.fore, m.st, m.dk[2]);
    r = U(r, rcone(p, {0, 0, 0}, {0, -.62f, 0}, .17f, .16f), m.joint);
    static const v3 V[] = {{.1f, 0, .3f}, {.06f, -.1f, .3f}, {.12f, -.19f, .3f}, {.05f, -.27f, .3f}};
    float v = 1e9f;
    for (int i = 0; i < 3; i++) v = std::min(v, segment2({p.x, p.y}, {V[i].x, V[i].y}, {V[i + 1].x, V[i + 1].y}) - .019f);
    r = Carve(r, std::max(std::max(v, -(r.d + .03f)), -p.z), m.amber);
    return U(r, moss(p, L.fore[1].dist(p), -.1f + .3f * (.2f - p.x), 4.f, m, .026f));
}
D wrap(v3 p, bool team, const Mats& m) {
    float R = length(v2(p.x, p.z - .015f)), an = std::atan2(p.x, p.z);
    float y = p.y + .47f + .05f * std::cos(an + .8f), w = (y + .14f) / .094f, fr = w - std::floor(w);
    if (team) {
        float d = std::max(R - .282f - .014f * fr - .2f * (p.y + .47f), std::fabs(y) - .14f) * .85f;
        return {d, fr < .09f ? m.teamDk : m.teamHi};
    }
    float tw = std::sin(an * 22 + p.y * 70);
    float e = std::fabs(std::fabs(y) - .145f);
    return {(length(v2(R - .288f - .2f * (p.y + .47f), e)) - .026f - .005f * tw) * .85f, tw > .4f ? m.lt[0] : m.rope};
}
D fist(v3 p, const Limb& L, const Mats& m) {
    D r = pile(p, L.fist, m.st, m.dk[2]);
    return U(r, pile(p, L.knuckle, m.lt, m.dk[2]));
}
D leg(v3 p, const Rocks& R, float j, v3 to, const Mats& m) {
    D r = pile(p, R, m.dk, m.dk[2]);
    return U(r, rcone(p, {0, 0, 0}, to, j, j * .85f), m.joint);
}
D foot(v3 p, const Limb& L, const Mats& m) {
    D r = pile(p, L.foot, m.st, m.dk[2]);
    r.d = std::max(r.d, -p.y - F);
    return r;
}

void build(Asset& a) {
    a.cell = 200;
    a.ppm = 36;
    a.anchor = {100, 130};
    a.worldHeight = 100;
    a.lineDepth = .09f;
    a.modelHeight = 2.5f;
    a.triBudget = 13900;
    a.texSize = 1024;
    a.voxel = a.meshVoxel = .0085f;
    a.meshErr = .08f;
    a.aoRadius = .2f;

    Mats m;
    auto gran = [&](int c, int c2, int top, float amt) {
        Material s = stone(rgb(c), rgb(c2));
        s.vary = .35f; s.varyScale = 2.6f; s.grain = .05f; s.edge = .38f;
        s.top = rgb(top); s.topAmt = amt; s.topNoise = 2;
        return a.mat(s);
    };
    const int ST[3] = {0xae8a64, 0x9c7855, 0x8a694c}, DK[3] = {0x94745a, 0x846650, 0x705746}, LT[3] = {0xc9a67e, 0xb8946d, 0xa58260};
    for (int i = 0; i < 3; i++) {
        m.st[i] = gran(ST[i], DK[i], 0xe6c597, .5f);
        m.dk[i] = gran(DK[i], 0x52443c, 0xb3906a, .4f);
        m.lt[i] = gran(LT[i], ST[i], 0xf0d4a6, .5f);
    }
    m.joint = a.mat(stone(rgb(0x54463e), rgb(0x463a34)));
    auto green = [&](int c, int c2, int top) {
        Material s = cloth(rgb(c), rgb(c2));
        s.top = rgb(top); s.topAmt = .55f; s.topNoise = 5; s.edge = .3f; s.varyScale = 8;
        return a.mat(s);
    };
    m.moss = green(0x8f9e38, 0x74862f, 0xc8cb5c);
    m.mossDk = green(0x67752e, 0x546327, 0x93a044);
    m.amber = a.mat(glow(rgb(0xff8a16), 2.2f, .9f));
    m.crystal = a.mat(glow(rgb(0xffa126), .9f, .7f));
    m.amberDk = a.mat(glow(rgb(0xd8560a), .6f, .5f));
    m.eye = a.mat(glow(rgb(0xffb12e), 2.2f, 1.f, false));
    m.dark = a.mat(flat(rgb(0x2c221d)));
    Material tooth = stone(rgb(0xe6d8ba), rgb(0xc4b08a));
    m.tooth = a.mat(tooth);
    m.rope = fabric(a, 0xa98a58, 0x806640, 0xd2b47c);
    m.team = teamCloth(a, 0xe2e2e2, 0xb8b8b8);
    m.teamHi = teamCloth(a, 0xffffff, 0xe4e4e4);
    m.teamDk = teamCloth(a, 0xa2a2a2, 0x888888);

    Body b;
    b.upper = .66f; b.fore = .64f; b.hipX = .3f; b.hipY = -.06f; b.thigh = .34f; b.shin = .31f;
    b.clavX = .16f; b.clavY = .24f; b.shoulder = .4f; b.armOut = 12;
    humanoid(a, b);
    a.B("pelvis").offset = {0, .72f, -.42f};
    a.B("spine").offset = {0, .2f, .1f};
    a.B("chest").offset = {0, .3f, .18f};
    a.B("neck").offset = {0, .1f, .44f};
    a.B("head").offset = {0, .07f, .17f};
    a.bone("jaw", "head", v3(0, -.085f, .02f) * HS);
    for (int s : {-1, 1}) a.bone("pad" + sfx(s), "clav" + sfx(s), {s * .4f, 0, 0});

    auto T = std::make_shared<Trunk>();
    auto H = std::make_shared<Head>();
    auto L = std::make_shared<Limb>();
    auto hips = std::make_shared<Rocks>(Rocks{{{0, .02f, 0}, {.42f, .3f, .36f}, 11}, {{.2f, -.02f, -.14f}, {.25f, .24f, .24f}, 27}, {{-.2f, -.02f, -.14f}, {.25f, .24f, .24f}, 28}});
    auto belly = std::make_shared<Rocks>(Rocks{{{0, .04f, .06f}, {.45f, .37f, .38f}, 12}, {{0, -.04f, .27f}, {.28f, .24f, .19f}, 29}});
    a.part("hips", "pelvis", {-.5f, -.34f, -.46f}, {.5f, .38f, .42f}, [=](v3 p) { return pile(p, *hips, m.dk, m.dk[2]); });
    a.part("belly", "spine", {-.5f, -.38f, -.38f}, {.5f, .46f, .5f}, [=](v3 p) { return pile(p, *belly, m.dk, m.dk[2]); });
    a.part("torso", "chest", {-.72f, -.52f, -.62f}, {.72f, .74f, .62f}, [=](v3 p) { return torso(p, *T, m); });
    a.part("ridge", "chest", {-.76f, .24f, -.85f}, {.76f, 1.28f, .42f}, [=](v3 p) { return ridge(p, *T, m); }, 1);
    a.part("mantle", "chest", {-.86f, -.6f, -.84f}, {.86f, .54f, .12f}, [=](v3 p) { return mantle(p, true, m); }).team = true;
    a.part("collar", "chest", {-.8f, .28f, -.74f}, {.8f, .6f, .16f}, [=](v3 p) { return mantle(p, false, m); }, 2);
    a.part("head", "head", v3(-.38f, -.28f, -.38f) * HS, v3(.38f, .54f, .46f) * HS, [=](v3 p) { D d = head(p / HS, *H, m); d.d *= HS; return d; }).voxel = .007f;
    a.part("jaw", "jaw", v3(-.28f, -.25f, -.12f) * HS, v3(.28f, .14f, .44f) * HS, [=](v3 p) { D d = jaw(p / HS, *H, m); d.d *= HS; return d; }).voxel = .007f;
    for (int s : {-1, 1}) {
        auto mir = [s](v3 p) { return v3(p.x * s, p.y, p.z); };
        auto P = [&](const std::string& n, const std::string& bone, v3 lo, v3 hi, ShapeFn f, int g = 0) -> Part& {
            if (s < 0) { std::swap(lo.x, hi.x); lo.x *= -1; hi.x *= -1; }
            return a.part(n + sfx(s), bone + sfx(s), lo, hi, [=](v3 p) { return f(mir(p)); }, g);
        };
        P("pad", "pad", {-.34f, -.36f, -.42f}, {.66f, .58f, .42f}, [=](v3 p) { return shoulder(p, s < 0, *L, m); });
        if (s > 0) P("drape", "pad", {-.38f, -.24f, -.46f}, {.6f, .5f, .46f}, [=](v3 p) { return drape(p, *L, m); }).team = true;
        P("arm", "arm", {-.27f, -.72f, -.28f}, {.3f, .22f, .28f}, [=](v3 p) { return upperArm(p, *L, m); });
        P("fore", "fore", {-.31f, -.8f, -.33f}, {.4f, .2f, .34f}, [=](v3 p) { return foreArm(p, *L, m); });
        P("wrap", "fore", {-.36f, -.68f, -.34f}, {.36f, -.24f, .37f}, [=](v3 p) { return wrap(p, true, m); }).team = true;
        P("rope", "fore", {-.38f, -.72f, -.36f}, {.38f, -.22f, .4f}, [=](v3 p) { return wrap(p, false, m); }, 1);
        P("hand", "hand", {-.34f, -.37f, -.27f}, {.3f, .11f, .32f}, [=](v3 p) { return fist(p, *L, m); });
        P("thigh", "thigh", {-.27f, -.48f, -.28f}, {.31f, .22f, .34f}, [=](v3 p) { return leg(p, L->thigh, .17f, {0, -.34f, 0}, m); });
        P("shin", "shin", {-.22f, -.44f, -.23f}, {.22f, .19f, .26f}, [=](v3 p) { return leg(p, L->shin, .15f, {0, -.28f, 0}, m); });
        P("foot", "foot", {-.24f, -.18f, -.25f}, {.25f, .16f, .43f}, [=](v3 p) { return foot(p, *L, m); });
    }

    // hand.pos = wrist, hand.rot = the way the back of the fist faces (+Z), fore.rot from the knuckle direction,
    // arm.rot = the way the elbow points
    Limbs limbs;
    limbs.tilt = 0;
    a.rig = [&a, limbs](Pose& P) {
        for (int s : {-1, 1}) {
            int h = a.boneIndex("hand" + sfx(s)), u = a.boneIndex("arm" + sfx(s));
            v3 el = normalize(P.rot[u]);
            P.rot[u] = v3(0.f);
            v3 th = normalize(P.pos[h] - fk(a, P, u).t);
            P.rot[u] = normalize(cross(th, el)) * 100.f;
        }
        solveLimbs(a, P, limbs);
        for (int s : {-1, 1}) {
            v3 d = fk(a, P, a.boneIndex("chest")).inverse().dir(fk(a, P, a.boneIndex("arm" + sfx(s))).dir({0, -1, 0}));
            P.rot[a.boneIndex("pad" + sfx(s))] += v3(clampf(d.z * -30, -34, 20), 0, s * clampf((d.y + .8f) * 34, -4, 42));
        }
    };

    // ================================================================== animation
    auto reach = [&](Pose& p, int s, v3 at, v3 fwd, v3 knuckles, v3 elbow) {
        v3 B = normalize(fwd), S = normalize(knuckles - B * dot(knuckles, B));
        p.pos[a.boneIndex("hand" + sfx(s))] = at;
        p.rot[a.boneIndex("hand" + sfx(s))] = B * 100.f;
        p.rot[a.boneIndex("fore" + sfx(s))] = cross(B, S) * 100.f;
        p.rot[a.boneIndex("arm" + sfx(s))] = normalize(elbow) * 100.f;
    };
    auto plant = [&](Pose& p, int s, float x, float z, float yaw) {
        reach(p, s, {s * x, FIST, z}, {s * std::sin(yaw * DEG), 0, std::cos(yaw * DEG)}, {0, -1, 0}, {s * .75f, .1f, -.65f});
    };
    auto stance = [&](float sink, float br) {
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", .02f, -.02f - sink, 0);
        s.r("pelvis", 4, 4, 0).r("spine", 2 - br, 2, -1).r("chest", 2 - 2 * br, 3, -2);
        s.r("neck", 2, -4, 0).r("head", -12 + 2 * br, -8, 3).r("jaw", 5 + 3 * br);
        footTo(a, p, -1, {-.42f, F, -.2f}, -14, 0, 12);
        footTo(a, p, 1, {.42f, F, -.48f}, 22, 0, 12);
        plant(p, 1, .74f, .52f, 10);
        plant(p, -1, .82f, .26f, 16);
        p.glow = .85f + .4f * br;
        return p;
    };
    Pose rest = stance(0, 0);
    {
        Clip& c = a.clip("idle", 16, 8, true);
        c.keys = {{0, rest}, {.5f, stance(.035f, 1)}};
    }
    {  // run: a heavy rocking gallop, fists then feet
        Clip& c = a.clip("run", 12, 14, true);
        c.travel = {0, 0, 1.5f};
        for (int i = 0; i < 12; i++) {
            float t = i / 12.f, rock = std::cos(2 * PI * (t - .2f));       // +1 = weight on the fists
            Pose p = a.pose();
            Sym s{a, p};
            s.t("root", 0, .0f + .05f * std::cos(4 * PI * (t - .22f)), .05f * std::sin(2 * PI * t));
            s.r("pelvis", 6 + 9 * rock, 3 * std::sin(2 * PI * t), 2).r("spine", 2 + 5 * rock, 0, 0).r("chest", 2 + 3 * rock, -4 * std::sin(2 * PI * t), 0);
            s.r("neck", -4 - 6 * rock).r("head", -14 - 9 * rock, 0, 0).r("jaw", 8 - 6 * rock);
            for (int k : {1, -1}) {
                // a limb is down for 45% of the cycle and swings for the rest
                auto cyc = [&](float ph, float& u, float& lift) {
                    float q = std::fmod(t + ph + 2, 1.f);
                    if (q < .45f) { u = q / .45f; lift = 0; } else { float w = (q - .45f) / .55f; u = 1 - smoothstep(0, 1, w); lift = std::sin(PI * w); }
                };
                float u, l;
                cyc(k > 0 ? 0.f : -.1f, u, l);
                float tip = 40 * l * (u > .5f ? 1 : .35f);
                reach(p, k, {k * .64f, FIST + .34f * l, mixf(.82f, -.02f, u)}, {k * .15f, -std::sin(tip * DEG), std::cos(tip * DEG)}, {0, -std::cos(tip * DEG), -std::sin(tip * DEG)}, {k * .7f, .1f, -.7f});
                cyc(k > 0 ? .42f : .52f, u, l);
                float pitch = l > 0 ? mixf(8, 44, smoothstep(.2f, 1, u)) * std::min(1.f, l * 2.5f) : 20 * sq(sq(u));
                footTo(a, p, k, {k * .34f, 0, mixf(-.02f, -.74f, u)}, k * 12, pitch, 14);
                p.pos[a.boneIndex("foot" + sfx(k))].y = F + .2f * l + soleLift(pitch, .39f, .2f, F);
            }
            c.keys.push_back({t, p});
        }
    }
    {  // attack: he rears back with both fists over his head and hammers them into the ground
        Clip& c = a.clip("attack", 15, 16, false, 8);
        Pose up = stance(-.1f, 0), hit = stance(.1f, 0), rec = stance(.06f, 0);
        Sym{a, up}.t("root", 0, .1f, -.1f).r("pelvis", -26, 0, 0).r("spine", -12, 0, 0).r("chest", -14, 0, 0).r("neck", 14).r("head", 8, 0, 0).r("jaw", 16);
        for (int s : {-1, 1}) reach(up, s, {s * .36f, 2.42f, -.3f}, {0, .85f, -.5f}, {-s * .1f, .5f, .85f}, {s * .8f, .1f, .6f});
        up.glow = 2.6f;
        Sym{a, hit}.t("root", 0, -.1f, .16f).r("pelvis", 20, 0, 0).r("spine", 10, 0, 0).r("chest", 12, 0, 0).r("neck", -14).r("head", -26, 0, 0).r("jaw", 32);
        for (int s : {-1, 1}) reach(hit, s, {s * .33f, FIST, 1.06f}, {0, .12f, 1}, {0, -1, .1f}, {s * .9f, .25f, -.35f});
        hit.glow = 4.f;
        rec = hit;
        Sym{a, rec}.t("root", 0, -.06f, .1f).r("pelvis", 15, 0, 0).r("chest", 8, 0, 0).r("head", -20, -4, 0).r("jaw", 12);
        for (int s : {-1, 1}) reach(rec, s, {s * .4f, FIST, .98f}, {0, 0, 1}, {0, -1, 0}, {s * .9f, .25f, -.35f});
        rec.glow = 2.f;
        c.keys = {{0, rest}, {4.6f / 14, up, .6f, 2.2f}, {8.f / 14, hit, .1f}, {10.2f / 14, rec, .7f}, {1, rest, 1}};
        c.fx = [&a](float t, Pose& p) {            // fists travel on an arc and land outside the knees
            float w = std::sin(PI * sat(t / (4.6f / 14))) + std::sin(PI * sat((t - 4.6f / 14) / (3.4f / 14))) + .5f * std::sin(PI * sat((t - 10.2f / 14) / (3.8f / 14)));
            for (int s : {-1, 1}) {
                v3& h = p.pos[a.boneIndex("hand" + sfx(s))];
                h.x += s * .16f * w;
                h.z += .34f * w * (t < 8.f / 14);
                if (t > 10.2f / 14) h.y += .1f * w;
                h.y = std::max(h.y, FIST);
            }
        };
    }
    {  // cast: he stands, beats his chest twice, then roars with his arms flung wide and his heart ablaze
        Clip& c = a.clip("cast", 17, 18, false, 9);
        auto tall = [&](float lean) {
            Pose p = stance(-.1f, 0);
            Sym{a, p}.t("root", 0, .1f, -.02f).r("pelvis", -24 + lean, 0, 0).r("spine", -11, 0, 0).r("chest", -11, 0, 0).r("neck", 14).r("head", 14, 0, 0);
            return p;
        };
        auto beat = [&](int s, float gl) {
            Pose p = tall(2);
            Sym{a, p}.r("chest", -10, -s * 7, s * 3).r("head", 13, s * 5, 0);
            reach(p, s, {s * .34f, 1.62f, .64f}, {s * .5f, .8f, .3f}, {-s * .75f, .1f, -.5f}, {(float)s, -.15f, .1f});
            reach(p, -s, {-s * .78f, 1.72f, .72f}, {-s * .3f, .8f, .3f}, {-s * -.6f, .3f, .3f}, {(float)-s, -.1f, .0f});
            p.glow = gl;
            return p;
        };
        Pose roar = tall(-4), hold = tall(-2);
        Sym{a, roar}.t("root", 0, .12f, .06f).r("neck", 2).r("head", -16, 0, 0).r("jaw", 38);
        for (int s : {-1, 1}) reach(roar, s, {s * 1.5f, 1.86f, .12f}, {s * .25f, .9f, .3f}, {s * .9f, .2f, .25f}, {s * .2f, -1, -.3f});
        roar.glow = 4.5f;
        Sym{a, hold}.t("root", 0, .1f, .05f).r("neck", 2).r("head", -18, 0, 0).r("jaw", 34);
        for (int s : {-1, 1}) reach(hold, s, {s * 1.46f, 1.74f, .16f}, {s * .25f, .9f, .3f}, {s * .9f, .1f, .25f}, {s * .2f, -1, -.3f});
        hold.glow = 3.2f;
        c.keys = {{0, rest}, {3.6f / 16, beat(1, 1.8f), .3f}, {6.2f / 16, beat(-1, 2.8f), .3f}, {9.f / 16, roar, .2f}, {12.f / 16, hold, .7f}, {1, rest, 1}};
        c.fx = [&a](float t, Pose& p) {            // swing the arms out round the chest on the way up and down
            float w = std::sin(PI * sat(t / (3.6f / 16))), v = std::sin(PI * sat((t - .75f) * 4));
            for (int s : {-1, 1}) p.pos[a.boneIndex("hand" + sfx(s))] += v3(s * .22f * w, 0, .3f * w + .25f * v);
        };
    }
    {  // death: his heart gutters, his arms give way and the mountain comes down
        Clip& c = a.clip("death", 17, 13, false);
        Pose hit = stance(-.06f, 0), sag = stance(.1f, 0), down = a.pose();
        Sym{a, hit}.t("root", 0, .08f, -.12f).r("pelvis", -16, 6, 3).r("spine", -8, 4, 3).r("chest", -10, 6, 5).r("neck", -6).r("head", -20, 8, 8).r("jaw", 28);
        reach(hit, 1, {.95f, 1.0f, .75f}, {.3f, .5f, .8f}, {.5f, -.3f, .8f}, {.9f, .1f, -.5f});
        reach(hit, -1, {-1.02f, .7f, .55f}, {-.3f, .5f, .8f}, {-.5f, -.6f, .6f}, {-.9f, .1f, -.5f});
        hit.glow = 2.f;
        Sym{a, sag}.t("root", .03f, -.1f, .06f).r("pelvis", 14, 4, 4).r("spine", 8, 2, 4).r("chest", 10, 0, 6).r("neck", 8).r("head", 18, -6, 6);
        plant(sag, 1, .88f, .66f, 20);
        plant(sag, -1, .96f, .5f, 26);
        sag.glow = .8f;
        Sym{a, down}.t("root", .02f, -.5f, .12f).r("pelvis", 26, 6, 5).r("spine", 10, 4, 4).r("chest", 12, 0, 6).r("neck", -8, 8).r("head", -14, 16, 10).r("jaw", 10);
        footTo(a, down, 1, {.56f, F, -.66f}, 48, 34, 24);
        footTo(a, down, -1, {-.56f, F, -.6f}, -44, 34, 24);
        reach(down, 1, {1.12f, .27f, 1.0f}, {.1f, 1, .1f}, {.5f, 0, .86f}, {.8f, .5f, -.4f});
        reach(down, -1, {-1.3f, .27f, .56f}, {-.1f, 1, .1f}, {-.8f, 0, .6f}, {-.6f, .5f, -.6f});
        down.glow = .12f;
        auto g = std::make_shared<Ground>(a, std::vector<std::string>{"hand", "foot", "fore", "arm", "thigh", "shin"}, .04f);
        c.keys = {{0, rest}, {2.2f / 16, hit, .4f}, {6.f / 16, sag, .4f, 1.5f}, {9.6f / 16, down, .25f}, {1, down, 1}};
        c.fx = [&a, g](float t, Pose& p) {
            for (int s : {-1, 1}) {
                int f = a.boneIndex("foot" + sfx(s));
                p.pos[f].y = std::max(p.pos[f].y, ankleFloor(p.rot[f].x, .39f, .2f, F, .13f));
            }
            Pose q = p;
            a.rig(q);
            float low = g->lowest(a, q) - .03f * std::sin(PI * sat((t - .6f) / .16f)) * 1.6f;      // a small bounce
            p.pos[a.boneIndex("root")].y += (.0f - low) * smoothstep(.4f, .6f, t);
        };
    }
}
}  // namespace
FORGE_ASSET("hero3", build);
