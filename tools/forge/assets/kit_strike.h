// Shared construction and motion for the storm knight and elemental heroes.
#pragma once
#include <algorithm>

#include "kit_grave.h"

namespace strike {
using namespace kit;
using namespace grave;

inline void settings(Asset& a, float height, int ppm, float voxel=.0046f) {
    a.cell=192; a.anchor={96,121}; a.ppm=ppm; a.worldHeight=85;
    a.modelHeight=height; a.triBudget=13700; a.texSize=1024;
    a.meshErr=.092f; a.meshVoxel=a.voxel=voxel; a.aoRadius=.114f;
}

inline int alloy(Asset& a, int base, int top, float edge=.35f) {
    auto m=metal(rgb(base),31,.62f,edge);
    m.metal=.46f; m.top=rgb(top); m.topAmt=.58f;
    return a.mat(m);
}

inline void drape(Asset& a, const std::string& bone, const std::string& parent,
                  v3 anchor, v3 angle, v3 tip, float limit) {
    auto& b=a.bones[a.bone(bone,parent,anchor,angle)];
    b.dyn=true; b.tip=tip; b.maxAngle=limit; b.stiff=94; b.damp=11; b.grav=3;
}

// A folded lozenge setting, sitting on a surface normal to Z.
inline D jewel(v3 p, float w, float h, int rim, int gem) {
    float k=kite({p.x,p.y},w,h);
    float d=std::max(k,std::fabs(p.z)-.013f+.43f*k);
    return {d-.004f,k<-.014f && p.z>0 ? gem : rim};
}

// Curl all four fingers around a vertical grip. Thumb crosses the fingertips.
inline D grip(v3 p, float r, int palm, int finger, int thumb) {
    float s=r/.029f;
    p=p/s;
    D d{ellipsoid(p-v3(0,0,-.041f),{.067f,.083f,.043f}),palm};
    for(int i=0;i<4;i++) {
        float y=(i-1.5f)*.034f;
        d=U(d,hook(p,{.046f,y,-.048f},{.057f,y,.02f},{-.029f,y+.006f,.049f},.023f,.022f,.016f),finger);
    }
    d=U(d,hook(p,{-.032f,-.04f,-.033f},{-.061f,.01f,.015f},{-.019f,.06f,.039f},.034f,.028f,.017f),thumb);
    d.d*=s;
    return d;
}

// A tapered lock of hair, horsehair or flame swept along a cubic curve. It swells after the root and
// ends in a point. `t` runs root to tip, `off` is the offset from the spine (for painting strands).
struct Tress {
    float d, t;
    v3 off;
};
inline Tress tress(v3 p, v3 a, v3 b, v3 c, v3 e, float r, float root = .55f, float tip = .004f, int n = 10) {
    Tress best{1e9f, 0, {}};
    auto at = [&](float t) {
        float u = 1 - t;
        return a*(u*u*u) + b*(3*u*u*t) + c*(3*u*t*t) + e*(t*t*t);
    };
    auto rad = [&](float t) {
        return tip + r*mixf(root,1,smoothstep(0,.34f,t))*std::pow(1-t,.62f);
    };
    v3 q = a;
    for (int i = 1; i <= n; ++i) {
        float t0 = (i-1.f)/n, t1 = float(i)/n;
        v3 w = at(t1), ab = w-q, ap = p-q;
        float h = sat(dot(ap,ab)/dot(ab,ab));
        v3 off = ap-ab*h;
        float t = mixf(t0,t1,h);
        float d = length(off)-mixf(rad(t0),rad(t1),h);
        if (d < best.d) best = {d,t,off};
        q = w;
    }
    return best;
}

// ---------------------------------------------------------------- faces and hands
// A youthful, strong-featured head in the space of the head bone (about 0.23 m chin to crown before
// scaling). Lashes and brows are modelled, not painted, so that they stay crisp at 150 texels/m.
struct Look { int skin, lip, lash, brow, white, iris; float arch = 0; };   // arch lifts the inner brow
inline D visage(v3 p, const Look& m, float slant = .1f, float smile = .5f) {
    v3 q = mirrorX(p);
    float d = ellipsoid(p-v3(0,.118f,-.004f),{.1f,.112f,.112f});
    d = smin(d,ellipsoid(p-v3(0,.054f,.03f),{.077f,.076f,.078f}),.04f);
    d = smin(d,sphere(p-v3(0,-.004f,.074f),.026f),.04f);
    d = smin(d,sphere(q-v3(.047f,.052f,.072f),.028f),.03f);
    d = smin(d,rcone(q,{.012f,.112f,.106f},{.066f,.113f,.07f},.012f,.011f),.014f);
    v3 e = q-v3(.042f,.083f+slant*(q.x-.042f),.111f-.45f*(q.x-.042f));
    d = smax(d,-ellipsoid(e,{.031f,.018f,.017f}),.009f);
    d = smin(d,rcone(p,{0,.098f,.108f},{0,.058f,.131f},.0075f,.0115f),.013f);
    D r{d,m.skin};
    // cheeks and the tip of the nose catch a little colour from the lip paint
    float mouth = p.y-.021f-smile*2.6f*q.x*q.x;
    float lips = ellipsoid({p.x,mouth,p.z-.101f},{.027f,.0115f+.1f*q.x*(q.x<.012f),.015f});
    r = SU(r,lips+.003f*smoothstep(.004f,0,std::fabs(mouth)),m.lip,.004f);
    v3 b = e+v3(0,0,.0165f);
    float ball = ellipsoid(b,{.027f,.0175f,.012f});
    r = U(r,ball,length(v2(b.x+.002f,b.y*.8f))<.0115f ? m.iris : m.white);
    r = U(r,hook(q,{.014f,.092f-slant*.02f,.118f},{.044f,.104f+slant*.01f,.115f},{.08f,.101f+slant*.055f,.083f},.0045f,.0078f,.003f),m.lash);
    return U(r,hook(q,{.016f,.119f-slant*.06f+m.arch,.12f-m.arch*.3f},{.045f,.131f+slant*.02f+m.arch*.6f,.111f-m.arch*.2f},{.082f,.125f+slant*.08f,.083f},.008f,.0095f,.004f),m.brow);
}

// Open hand: fingers along -Y, palm facing +Z, thumb toward +X. `curl` cups the fingers.
inline D openPalm(v3 p, int flesh, float curl = .35f, float spread = 1.f, float s = 1.f) {
    p = p/s;
    float d = rcone(p,{0,.02f,0},{0,-.03f,0},.036f,.04f);
    d = smin(d,ellipsoid(p-v3(.002f,-.055f,-.004f),{.052f,.06f,.028f}),.02f);
    for (int i = 0; i < 4; ++i) {
        float u = i-1.5f;
        float len = i==0 || i==3 ? .054f : .064f;   // pinky..index across X
        v3 a{u*.024f,-.094f+.004f*std::fabs(u),0};
        float c = curl*(1+.14f*(i%2));
        v3 b = a+v3(u*.011f*spread,-std::cos(c),std::sin(c))*v3(1,len,len);
        v3 e = b+v3(u*.008f*spread,-std::cos(2.3f*c),std::sin(2.3f*c))*v3(1,len*.92f,len*.92f);
        d = smin(d,hook(p,a,b,e,.0165f,.0142f,.008f),.007f);
    }
    d = smin(d,hook(p,{.034f,-.03f,.006f},{.078f,-.064f,.028f},{.09f,-.112f,.046f},.023f,.0175f,.01f),.012f);
    return {d*s,flesh};
}
// Turn a hand by where its fingers point and which way the palm faces (model space).
inline void handTo(const Asset& a, Pose& p, const std::string& bone, v3 fingers, v3 palm) {
    v3 y = -normalize(fingers);
    v3 z = normalize(palm-y*dot(palm,y));
    orient(a,p,bone,m3{cross(y,z),y,z});
}
// Arms are keyed by the wrist: the "reach" bones hang off the chest, and after interpolation the two
// arm bones are solved to them with the elbow low and out. `lift` raises the elbow (0 low .. 1 level).
inline void reach(const Asset& a, Pose& p, int s, float lift = 0) {
    std::string x = suffix(s);
    v3 target = jointPos(a,p,"reach"+x);
    m3 chest = fk(a,p,a.boneIndex("chest")).r;
    ik(a,p,"arm"+x,"fore"+x,"hand"+x,target,-1,chest*v3(1,s*mixf(.62f,1.7f,lift),s*.34f));
}

// ---------------------------------------------------------------- ice and light
inline float flake2(v2 p, float R, float w) {
    float r = length(p), a = std::atan2(p.x,p.y);
    a = a-PI/3*std::round(a/(PI/3));
    v2 q{r*std::cos(a),std::fabs(r*std::sin(a))};
    float d = std::max(q.y-w,q.x-R);
    d = std::min(d,segment2(q,{R*.42f,0},{R*.62f,R*.23f})-w*.8f);
    return std::min(d,segment2(q,{R*.68f,0},{R*.85f,R*.17f})-w*.8f);
}
// A long splinter along +Y whose three pairs of faces alternate between three tones.
inline D splinter(v3 p, float r, float h, const int tone[3]) {
    float a = std::atan2(p.z,p.x)+PI/6;
    int k = (int)std::floor(a/(PI/3)+6.5f)%3;
    return {crystal(p,r,h*.3f,h*.7f,r*1.1f)*.9f,tone[k]};
}

// Ground the supporting foot through the stride, including interpolated keys. On a fall the knees or
// upper body take the weight instead. Contact points come from the sculpture itself: samples of the named parts' surfaces. Feet use a fine
// step; the trunk and the things that may land in a fall can be coarse.
struct Footing {
    int bone;
    std::vector<v3> pts;
};
inline void footing(const Asset& a, std::vector<Footing>& out, const std::vector<std::string>& parts, float step) {
    for (const Part& part : a.parts) {
        if (std::find(parts.begin(),parts.end(),part.name) == parts.end()) continue;
        Footing f{part.bone,{}};
        for (float x = part.lo.x; x < part.hi.x; x += step)
            for (float y = part.lo.y; y < part.hi.y; y += step)
                for (float z = part.lo.z; z < part.hi.z; z += step) {
                    v3 p{x,y,z};
                    if (std::fabs(part.fn(p).d) > step*.75f) continue;
                    for (int i = 0; i < 3; ++i) {
                        float d = part.fn(p).d, e = .002f;
                        v3 g{part.fn(p+v3(e,0,0)).d-d,part.fn(p+v3(0,e,0)).d-d,part.fn(p+v3(0,0,e)).d-d};
                        if (length(g) < 1e-6f) break;
                        p -= g*(d*e/length2(g));
                    }
                    if (std::fabs(part.fn(p).d) < .002f) f.pts.push_back(p);
                }
        out.push_back(std::move(f));
    }
}
inline void settle(const Asset& a, Pose& p, const std::vector<Footing>& contacts, float clear = 0) {
    float lowest = 10;
    for (const auto& f : contacts) {
        Xf w = fk(a,p,f.bone);
        v3 up = transpose(w.r)*v3(0,1,0);
        for (v3 q : f.pts) lowest = std::min(lowest,dot(up,q)+w.t.y);
    }
    p.pos[a.boneIndex("root")].y += clear-lowest;
}

inline void step(const Asset& a, Pose& p, float phase, float spread, float stride, float sole, float high = .24f) {
    for(int s:{-1,1}) {
        float t=std::fmod(phase+(s<0 ? .5f : 0.f),1.f)*2;
        float u=t<1 ? t : 1-smoothstep(1,2,t);
        float lift=t<1 ? 0 : std::sin(PI*(t-1));
        float pitch=t<1 ? -11+34*t*t : 23-34*(1-u)+26*lift;
        float y=sole+lift*high+std::max(-pitch*.0013f,pitch*.0033f);
        foot(a,p,s,{s*spread,y,stride*(1-2*u)},s*8,pitch,7);
    }
}
} // namespace strike
