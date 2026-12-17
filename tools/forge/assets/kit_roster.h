// Shared forms and animation for Shendra, Tresdar, Vitrael and Dazelle.
#pragma once
#include "kit.h"

namespace kitr {
using namespace kit;
constexpr float GY = .075f;

inline void setup(Asset& a, float h, float ppm, float anchor, int world) {
    a.cell = 192;
    a.ppm = ppm;
    a.anchor = {96,anchor};
    a.worldHeight = world;
    a.lineDepth = .07f;
    a.modelHeight = h;
    a.triBudget = 13980;
    a.meshVoxel = .0046f;
    a.meshErr = .026f;
    a.texSize = 1024;
    a.aoRadius = .083f;
}

inline int dye(Asset& a) {
    Material t = cloth(rgb(0xeeeeee),rgb(0xb3b3b3));
    t.team = true;
    t.edge = .15f;
    return a.mat(t);
}

inline int enamel(Asset& a, int color, int light, float metalness = .38f) {
    Material m = metal(rgb(color),24,.5f,.32f);
    m.metal = metalness;
    m.top = rgb(light);
    m.topAmt = .46f;
    return a.mat(m);
}

// Tapered waist around the spine bone. Both ends bury the pivots inside
// solid material. Smooth unions cannot bridge separate rigid skin chunks.
inline void trunk(Asset& a, const Body& b, int fabric, int edging, int flesh, float w = .153f) {
    a.part("waist", "spine", {-.26f,-.17f,-.21f}, {.26f,.38f,.21f}, [=](v3 p) {
        v3 q{p.x,p.y,p.z*1.25f};
        float u = sat(p.y/b.chest);
        float rad = w*(1 + .14f*u*u);
        float d = length(v2(q.x,q.z))-rad;
        d = smax(d,std::max(-p.y-.102f,p.y-b.chest-.105f),.068f);
        float v = p.y-.32f*std::fabs(p.x);
        return D{d*.8f,(std::fabs(v-.018f)<.009f || std::fabs(v-.108f)<.008f) ? edging : fabric};
    });
    a.part("throat","neck",{-.12f,-.14f,-.13f},{.12f,.2f,.13f},[=](v3 p) {
        return D{rcone(p,{0,-.03f,0},{0,b.head+.012f,.012f},.092f,.069f),flesh};
    });
}

// Mirrored limbs are drawn in right-side coordinates. Keep asymmetric
// bounds tight on wide wings and weapons.
inline Part& pairPart(Asset& a, int side, std::string base, v3 lo, v3 hi, ShapeFn fn, std::string name = "") {
    std::string suffix = side > 0 ? "_r" : "_l";
    if (side < 0) { std::swap(lo.x,hi.x); lo.x *= -1; hi.x *= -1; }
    return a.part((name.empty()?base:name)+suffix,base+suffix,lo,hi,[=](v3 p){
        p.x *= side;
        return fn(p);
    });
}

struct Face { int flesh, brow, lip, eye; };
// A projecting chin and nose, cut planes at the temples, a separate upper
// lid and a coloured inset in the shadow of the brow.
inline D portrait(v3 p, Face f, float slant) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p-v3(0,.087f,.012f),{.119f,.137f,.125f});
    d = smin(d,ellipsoid(p-v3(0,.016f,.058f),{.089f,.085f,.084f}),.025f);
    d = smax(d,q.x-.084f-.56f*p.y,.017f);
    d = smin(d,ellipsoid(q-v3(.053f,.039f,.092f),{.049f,.04f,.034f}),.014f);
    d = smin(d,rcone(p,{0,.086f,.129f},{0,.031f,.151f},.013f,.017f),.009f);
    float x = q.x-.049f;
    float y = p.y-.071f-x*slant;
    d = smax(d,-ellipsoid({x,y,p.z-.142f+.4f*x},{.042f,.027f,.026f}),.005f);
    D r{d,f.flesh};
    if (p.z>.074f) {
        float lid = std::fabs(y)+.36f*std::fabs(x)-.016f;
        if (lid<.004f || (std::fabs(y-.032f+8*x*x)<.007f && std::fabs(x)<.039f)) r.m=f.brow;
        if (lid<-.004f && std::fabs(x)<.022f) r.m=f.eye;
        if (std::fabs(p.y+.007f-4*q.x*q.x)+.28f*q.x<.0115f) r.m=f.lip;
    }
    return r;
}

inline D bootForm(v3 p, int hide, int toe, int trim) {
    float heel = ellipsoid(p-v3(0,.012f,-.016f),{.089f,.114f,.107f});
    float shoe = ellipsoid(p-v3(0,-.008f,.079f),{.102f,.083f,.159f});
    float d = smax(smin(heel,shoe,.038f),-p.y-GY,.012f);
    float t=p.z-.123f-.18f*p.y;
    return {d,p.y < -.047f ? hide : std::fabs(t)<.014f ? trim : t>0 ? toe : hide};
}

// Right-handed staff grip. The shaft passes vertically through the palm
// at z=.055 in hand space. Mirror in X for a left-handed grip.
inline D grasp(v3 p, int flesh, int ring) {
    D r{ellipsoid(p-v3(0,0,.024f),{.068f,.078f,.065f}),flesh};
    for (int i=-1; i<=1; ++i) {
        v3 q=p-v3(0,i*.041f,.083f);
        q.y*=1.31f;
        r=U(r,rcone(q,{.041f,0,0},{-.039f,0,.011f},.034f,.027f),i==0?ring:flesh);
    }
    return U(r,rcone(p,{-.04f,.044f,.021f},{-.059f,-.004f,.08f},.032f,.024f),flesh);
}

// Outstretched palm, with the index and little finger raised.
inline D bless(v3 p, int flesh, int gold) {
    D r{ellipsoid(p-v3(0,-.047f,.012f),{.069f,.098f,.046f}),flesh};
    for (int i=0; i<4; ++i) {
        float x=(i-1.5f)*.029f;
        float lift=i==0||i==3?.067f:.045f;
        r=SU(r,rcone(p,{x,-.09f,.016f},{x*1.68f,-.209f+.57f*std::fabs(x),lift},.022f,.013f),flesh,.008f);
    }
    r=SU(r,rcone(p,{-.041f,-.048f,.02f},{-.094f,-.114f,.059f},.031f,.015f),flesh,.016f);
    return U(r,torus(p-v3(0,-.001f,0),.061f,.012f),gold);
}

// Point a carried thing's bone (its length along +Y) along `dir` in model space, its X as close to
// `side` as the direction allows.
inline void aimY(const Asset& a, Pose& p, const std::string& bone, v3 dir, v3 side) {
    v3 y = normalize(dir);
    v3 x = side - y * dot(side, y);
    if (length2(x) < 1e-8f) x = std::fabs(y.x) < 0.9f ? v3(1, 0, 0) : v3(0, 0, 1);
    x = normalize(x);
    orient(a, p, bone, m3{x, y, cross(x, y)});
}

// A weighted run cycle for a humanoid: the legs by IK, the trunk counter-rotating, `arms` sets the
// arms (and anything carried) per key with t in 0..1 and sw = cos(2 pi t).
inline void runClip(Asset& a, float travel, float lean, const std::function<void(Pose&, float, float)>& arms) {
    Clip& c = a.clip("run", 12, 15, true);
    c.travel = {0, 0, travel};
    for (int i = 0; i < 8; i++) {
        float t = i / 8.f, sw = std::cos(2 * PI * t);
        Pose p = a.pose();
        Sym s{a, p};
        s.t("root", 0, -0.04f + 0.035f * std::cos(4 * PI * (t - 0.3f)), 0);
        s.r("pelvis", 5 + lean * 0.3f, -7 * sw, 3 * std::sin(2 * PI * t));
        s.r("spine", 9 + lean * 0.4f, 3 * sw, 0);
        s.r("chest", 8 + lean * 0.3f, 8 * sw, 0);
        s.r("head", -9 - lean * 0.7f, -5 * sw, 0);
        auto leg = [&](int side, float q) {
            v3 ank;
            float pitch;
            if (q < 0.5f) {
                float u = q * 2;
                ank = {side * 0.12f, GY + 0.035f * u * u * u, mixf(0.27f, -0.28f, u)};
                pitch = mixf(-15, 28, u * u);
            } else {
                float u = (q - 0.5f) * 2;
                ank = {side * 0.12f, GY + 0.04f + 0.2f * std::sin(u * PI), mixf(-0.28f, 0.27f, smoothstep(0, 1, u))};
                pitch = mixf(35, -15, smoothstep(0.1f, 1, u));
            }
            ank.y += 0.002f * std::max(0.f, pitch) + 0.0015f * std::max(0.f, -pitch);
            foot(a, p, side, ank, side * 7, pitch, 7);
        };
        leg(1, t);
        leg(-1, std::fmod(t + 0.5f, 1.f));
        arms(p, t, sw);
        c.keys.push_back({t, p});
    }
}

// Keep the fall grounded even when a large accessory lands first. Cache an
// interior layer of support points per joint, then project it onto the
// vertical axis in each sampled pose. The margin covers grid quantisation.
inline void land(Asset& a, Clip& clip, float start = 0.f) {
    std::vector<std::vector<v3>> shell(a.bones.size());
    for (const Part& part : a.parts) {
        for (float x=part.lo.x; x<part.hi.x; x+=.014f)
            for (float y=part.lo.y; y<part.hi.y; y+=.014f)
                for (float z=part.lo.z; z<part.hi.z; z+=.014f) {
                    const v3 p{x,y,z};
                    float d=part.fn(p).d;
                    if (d<=0 && d>-.015f) shell[part.bone].push_back(p);
                }
    }
    clip.fx = [&,shell=std::move(shell),start](float t,Pose& p) {
        float low=1e5f;
        for (size_t i=0;i<shell.size();++i) {
            if (shell[i].empty()) continue;
            Xf w=fk(a,p,(int)i);
            v3 up=transpose(w.r)*v3(0,1,0);
            for (v3 q:shell[i]) low=std::min(low,dot(up,q)+w.t.y);
        }
        p.pos[a.boneIndex("root")].y+=(.004f-low)*smoothstep(start,start+.06f,t);
    };
}

// Struck, sinking to the knees, then down on the side. `stand` is the hero's idle pose; `limp`
// relaxes whatever the hero carries in the fall.
inline void deathClip(Asset& a, const Pose& stand, const std::function<void(Pose&)>& limp = nullptr) {
    Clip& c = a.clip("death", 14, 13, false);
    Pose hit = stand, kneel = a.pose(), down = a.pose(), settle;
    Sym{a, hit}.t("root", 0, -0.03f, -0.02f).r("spine", -10, 8, 5).r("chest", -15, 12, 8).r("head", -25, 0, 10).rs("arm", 1, -45, 0, 40).rs("arm", -1, -50, 0, 45);
    Sym{a, kneel}.t("root", 0.05f, -0.34f, 0.08f).r("pelvis", 15, 0, 5).r("spine", 25).r("chest", 25).r("head", -15, 0, 10).both("arm", -35, 0, 25).both("fore", -30);
    foot(a, kneel, 1, {0.18f, GY + 0.09f, -0.25f}, 10, 30, 8);
    foot(a, kneel, -1, {-0.18f, GY + 0.09f, -0.2f}, -8, 30, 8);
    Sym{a, down}.t("root", 0.46f, 0.53f, 0.12f).r("root", 8, 0, 88).r("spine", 12).r("chest", 10).r("head", 15, 25, 0).rs("arm", 1, -50, 0, 20).rs("fore", 1, -20).rs("arm", -1, -30, 0, -20).rs("thigh", 1, -45).rs("shin", 1, 55).rs("thigh", -1, -15).rs("shin", -1, 25);
    if (limp) {
        limp(kneel);
        limp(down);
    }
    settle = down;
    Sym{a, settle}.t("root", 0.46f, 0.51f, 0.12f).r("root", 8, 0, 91);
    c.keys = {{0, stand}, {2.f / 13, hit, 0.4f}, {5.f / 13, kneel, 0.4f, 1.4f}, {9.f / 13, down, 0, 1.5f}, {10.5f / 13, settle, 0.5f}, {1, down, 1}};
    land(a,c);
}

}  // namespace kitr
