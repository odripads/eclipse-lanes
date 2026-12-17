// Shared carving and rigging for Mogrul, Windra, Sylvarch and Malvessa.
#pragma once
#include "kit_strike.h"
#include "kit_mkt.h"

namespace quad {
using namespace strike;
using mkt::fabric;
using mkt::into;
using mkt::Leaf;
using mkt::leafD;
using std::fabs;

// Loft along the bone through offset elliptical sections. The flat ends are
// buried in neighbouring pieces. This lets a silhouette cross a rotating joint.
struct Ring { float y, w, depth, z=0, x=0; };
inline float loft(v3 p, std::initializer_list<Ring> profile) {
    auto b=profile.begin()+1;
    while(b+1!=profile.end() && p.y>b->y) ++b;
    const auto& a=b[-1];
    float t=sat((p.y-a.y)/(b->y-a.y));
    float w=mixf(a.w,b->w,t), d=mixf(a.depth,b->depth,t);
    v2 q{(p.x-mixf(a.x,b->x,t))/w,(p.z-mixf(a.z,b->z,t))/d};
    return std::max((length(q)-1)*std::min(w,d),
                    std::max(profile.begin()->y-p.y,p.y-profile.end()[-1].y));
}
inline D scaled(D r,float scale) { r.d*=scale; return r; }
inline float wave(float x) { return x-std::floor(x); }

// A folded, pointed cloth panel running downwards, face toward +Z.
inline D pennant(v3 p,float len,float w,int face,int braid,int shadow) {
    float u=sat(-p.y/len), x=fabs(p.x), v=x/w;
    float side=x-w*(.88f+.13f*std::sin(4*u)+.16f*u);
    float hem=-p.y-len+.117f*v;
    float h=p.z-.035f*u*u+.018f*std::cos(v*7+.4f*u)+.04f*v*v;
    float edge=std::max(side,hem*.75f);
    int c=edge>-.017f?braid:edge>-.026f || std::cos(7*v+.4f*u)>.76f?shadow:face;
    return {std::max({edge,p.y-.055f,fabs(h)-.015f}),c};
}

// Short layered boot with a flat sole, heel, raised instep and pointed toe.
inline D shoe(v3 p,int base,int seam,int toe,int rim) {
    float d=rcone(p,{0,.007f,-.015f},{0,-.031f,.07f},.072f,.064f);
    d=smin(d,rcone(p*v3(.85f,1,1),{0,-.035f,.056f},{0,-.054f,.194f},.059f,.034f),.024f);
    float lace=p.z-.33f*p.y+.48f*fabs(p.x);
    float sole=p.y+.078f;
    float cuff=fabs(p.y+.4f*p.z-.025f)-.012f;
    d-=.01f*smoothstep(.008f,0,cuff)+.009f*smoothstep(.14f,.15f,lace);
    return {smax(d,-sole,.009f),sole<.017f?seam:cuff<0?rim:lace>.15f?toe:lace>.128f?rim:base};
}

// Raised rib and swept cuff over the shin. Standard leg lengths .42 m.
struct Leathers { int hide, seam, cloth, plate, edge, trim; };
inline D gaiter(v3 p,const Leathers& m) {
    float cuff=p.y+.095f-.37f*p.z+.31f*fabs(p.x);
    float calf=loft(p,{{-.443f,.048f,.052f},{-.348f,.064f,.064f},{-.144f,.091f,.101f,-.022f},
                       {-.065f,.087f,.092f,-.01f},{.048f,.063f,.066f}});
    float lace=fabs(std::sin(28*(p.y-.33f*fabs(p.x))));
    D d{calf-.015f*smoothstep(.032f,0,fabs(cuff)),cuff>0?m.cloth:cuff>-.02f?m.trim:lace<.29f?m.seam:m.hide};
    return U(d,leafD(into(p,{0,-.364f,.062f},{0,1,.09f},{0,0,1}),
                     {.46f,.09f,0,.52f,.021f,.64f,.31f},m.plate,m.edge,m.trim,.014f));
}
inline D breeches(v3 p,const Leathers& m) {
    float core=loft(p,{{-.465f,.062f,.061f},{-.342f,.079f,.083f,.005f},{-.165f,.114f,.125f,.014f},
                       {-.043f,.129f,.131f},{.069f,.104f,.1f}});
    float seam=fabs(p.y+.29f-.25f*p.x);
    return {core-.009f*smoothstep(.027f,.019f,seam),seam<.019f?m.hide:m.cloth};
}
// Legs scaled separately across and along the bone to keep boot proportions.
inline void legs(Asset& a,const Body& b,float size,const Leathers& m) {
    for(int s:{-1,1}) {
        side(a,"thigh",s,{-.17f*size,-b.thigh-.11f,-.18f*size},{.17f*size,.12f,.18f*size},[=](v3 p) {
            return scaled(breeches(p/v3(size,b.thigh/.42f,size),m),size);
        });
        side(a,"shin",s,{-.16f*size,-b.shin-.11f,-.16f*size},{.16f*size,.14f,.17f*size},[=](v3 p) {
            return scaled(gaiter(p/v3(size,b.shin/.42f,size),m),size);
        });
        side(a,"foot",s,v3(-.12f,-.11f,-.12f)*size,v3(.12f,.119f,.271f)*size,[=](v3 p) {
            return scaled(shoe(p/size,m.hide,m.seam,m.plate,m.trim),size);
        });
    }
}

// Forearm plates grow towards the elbow. The skin underneath overlaps the
// inside of the elbow even at maximum flexion.
inline D bracer(v3 p,float len,float w,int under,int dark,int plate,int rim) {
    float u=-p.y/len;
    float radius=w*(1-.35f*sat(u)+.11f*std::sin(5*sat(u)));
    float v=u+.18f*p.z/w-.09f*fabs(p.x)/w;
    float t=wave(v*3.5f);
    float r=length(v2(p.x,p.z));
    D d{rcone(p,{0,0,0},{0,-len,0},w*.83f,w*.55f),under};
    float g=std::max({r-radius-.14f*w*(1-t),-v*len,(v-.87f)*len});
    return U(d,g-.004f,v<.075f || v>.80f?rim:t<.18f?dark:plate);
}

// Set the world rotation of an implement pivoted at the fist. A horizontal
// rest orientation keeps the bind-pose height independent of weapon length.
inline void aim(const Asset& a,Pose& p,const std::string& bone) {
    orient(a,p,bone,euler(p.rot[a.boneIndex(bone)]));
}
inline void loops(Asset& a,int frames,int fps,int runFps,const std::function<Pose(float,bool)>& pose) {
    for(bool run:{false,true}) {
        auto& c=a.clip(run?"run":"idle",run?12:frames,run?runFps:fps,true);
        if(run) c.travel={0,0,4.5f};
        for(int i=0;i<12;++i) c.keys.push_back({i/12.f,pose(i/12.f,run)});
    }
}
// Project the animated body's support onto the ground after all pose edits.
// Fine samples on soles and coarser samples elsewhere for a fall.
inline void ground(Asset& a,const std::function<void(Pose&)>& solve) {
    std::vector<Footing> f;
    footing(a,f,{"foot_l","foot_r"},.011f);
    mkt::Ground body(a,{"foot","lantern"},.019f);
    a.rig=[&a,f,body,solve](Pose& p) {
        solve(p);
        if(!f.empty()) settle(a,p,f);
        float d=body.lowest(a,p);
        if(d<0 || f.empty()) p.pos[a.boneIndex("root")].y-=d;
    };
}
} // namespace quad
