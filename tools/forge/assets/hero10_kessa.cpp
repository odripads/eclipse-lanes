// Shendra, the Sky Talon. A white falcon skull, saffron crest, and a
// fan of swept flight feathers above each of her copper hunting claws.
#include "kit_roster.h"
using namespace kitr;

namespace {
struct Mats {
    int storm, slate, sky, cloud, sun, flame, brass, copper, hair, hide, team;
    Face face;
};

D head(v3 p, const Mats& m) {
    D r = portrait(p,m.face,.37f);
    v3 q=mirrorX(p);
    if (p.z>.076f && q.x>.046f && std::fabs(p.y-.044f+1.3f*(q.x-.055f))<.012f) r.m=m.cloud;
    float hair=ellipsoid(p-v3(0,.099f,-.041f),{.159f,.168f,.145f});
    hair=smin(hair,rcone(q,{.104f,.117f,-.001f},{.141f,-.072f,-.046f},.057f,.032f),.018f);
    r=U(r,hair,m.hair);
    // Bone visor: long outside brows meet at the curved bill.
    v3 h{q.x,q.y,p.z+2.9f*q.x*q.x};
    static const v2 mask[]={{0,.09f},{.141f,.161f},{.117f,.292f},{.05f,.206f},{0,.163f}};
    float brow=extrude(poly2({h.x,h.y},mask,5),h.z-.129f+.33f*(h.y-.12f),.035f)-.006f;
    r=U(r,brow,(h.y<.106f+.47f*h.x) ? m.brass : m.cloud);
    float bill=rcone(p,{0,.147f,.135f},{0,.095f,.192f},.044f,.026f);
    bill=smin(bill,rcone(p,{0,.095f,.192f},{0,.051f,.207f},.024f,.004f),.007f);
    r=U(r,bill,p.y<.064f ? m.brass : m.cloud);
    r=U(r,rcone(q,{.091f,.134f,.081f},{.189f,.202f,-.08f},.035f,.008f),m.cloud);
    // The plume bends towards the quarry and parts into five flame tips.
    for(int i=0;i<3;++i){
        float x=i*.044f, t=sat((p.y-.16f)/.26f);
        v3 b{(q.x-x*(.54f+1.15f*t))*1.24f,p.y,p.z-.104f*t*t+.049f*i};
        float f=rcone(b,{0,.178f,.04f},{0,.305f-.019f*i,.033f},.045f,.061f-.008f*i);
        f=smin(f,rcone(b,{0,.305f-.019f*i,.033f},{0,.497f-.035f*i,.039f},.061f-.008f*i,.004f),.015f);
        r=U(r,.69f*f,(i==1 || t<.18f)?m.flame:t>.83f?m.brass:m.sun);
    }
    r=U(r,rcone(q,{.107f,.066f,-.06f},{.164f,-.152f,-.13f},.052f,.018f),m.hair);
    r=U(r,ellipsoid(q-v3(.143f,-.068f,-.1f),{.039f,.019f,.04f}),m.brass);
    return r;
}

// A convex vane in the wing plane. A dark margin, shaft and angled
// subterminal bar read across the entire fan at match distance.
D vane(v3 p, v3 root, v3 end, float width, int mat, const Mats& m, bool barred) {
    v3 d=end-root, q=p-root;
    float u=sat(dot(q,d)/length2(d));
    float l=length(d);
    float x=(q.x*d.y-q.y*d.x)/l;
    float z=q.z-d.z*u-.036f*u*(1-u);
    float w=.024f+width*(1-.55f*u*u)-.077f*u*u*u;
    float rad=std::max(std::fabs(x)-w,std::fabs(dot(q,d)/l-.5f*l)-.5f*l);
    float depth=.015f+.022f*(1-u)-.11f*std::fabs(x);
    float k=u+.096f*std::fabs(x)/width;
    if(barred && k>.83f) mat=k>.925f?m.cloud:m.sun;
    else if(std::fabs(x)>.83f*w) mat=m.slate;
    else if(std::fabs(x)<.007f && u<.82f) mat=m.sky;
    return {extrude(rad,z,depth)-.004f,mat};
}

D wing(v3 p, const Mats& m) {
    float spar=rcone(p,{0,0,0},{.4f,.39f,-.04f},.101f,.096f);
    spar=smin(spar,rcone(p,{.4f,.39f,-.04f},{.71f,.5f,-.064f},.081f,.024f),.06f);
    D r{spar,m.sky};
    r=U(r,rcone(p,{.015f,.089f,-.02f},{.422f,.524f,-.046f},.057f,.05f),m.cloud);
    r=U(r,rcone(p,{.422f,.524f,-.046f},{.79f,.701f,-.036f},.054f,.003f),m.sun);
    static const v3 tips[]={{1.124f,.75f,-.14f},{1.135f,.506f,-.13f},{1.124f,.282f,-.115f},
        {1.032f,.042f,-.096f},{.893f,-.158f,-.081f},{.706f,-.325f,-.07f},
        {.504f,-.396f,-.057f},{.308f,-.412f,-.033f}};
    for(int i=0;i<8;++i) {
        float t=i/7.f;
        v3 base{.423f-.319f*t,.407f-.372f*t,-.069f+.064f*t};
        r=U(r,vane(p,base,tips[i],.119f,i%2?m.storm:m.slate,m,true));
        v3 cover=mix(base,tips[i],.625f)+v3(-.018f,.04f,.058f);
        r=U(r,vane(p,base+v3(0,0,.034f),cover,.106f,i%2?m.sky:m.storm,m,false));
    }
    return r;
}

D mantle(v3 p,const Mats& m) {
    D r=NONE;
    for(int i=0;i<5;++i) {
        v3 b{.014f+i*.087f,.028f+.093f*i,.012f-.01f*i};
        v3 j=p;
        j.z=(std::fabs(p.z+.081f*p.x)-.065f)*1.65f;
        b.z=0;
        float rise=-.12f+.069f*i;
        v3 mid=b+v3(.132f,rise*.67f,.028f);
        float f=rcone(j,b,mid,.069f,.091f);
        f=smin(f,rcone(j,mid,b+v3(.366f,rise,.024f),.091f,.008f),.028f);
        r=U(r,f*.62f,m.team);
    }
    return {r.d,m.team};
}

D body(v3 p,const Mats& m) {
    v3 q=mirrorX(p);
    float d=ellipsoid(p-v3(0,.063f,.007f),{.217f,.221f,.155f});
    d=smin(d,ellipsoid(p-v3(0,.17f,0),{.298f,.108f,.137f}),.04f);
    d=smin(d,ellipsoid(q-v3(.076f,.087f,.096f),{.118f,.105f,.095f}),.028f);
    float v=p.y-.52f*q.x;
    D r{d,v<-.061f?m.hide:v<-.033f?m.brass:v<.032f?m.cloud:m.storm};
    // Golden cowl folding over a white-feathered gorget.
    v3 c{p.x*.78f,p.y-.225f-.248f*p.x+.072f*std::fabs(p.z),p.z};
    float shawl=ellipsoid(c,{.183f,.084f,.192f});
    r=U(r,shawl,c.y<-.025f?m.flame:m.sun);
    r=U(r,ellipsoid(p-v3(0,.098f,.188f),{.054f,.062f,.026f}),m.brass);
    return U(r,octa((p-v3(0,.098f,.215f))*v3(1.3f,.85f,1.7f),.038f),m.face.eye);
}

D hips(v3 p,const Mats& m) {
    float t=sat((.087f-p.y)/.31f);
    float r=length(v2(p.x,p.z*1.21f));
    float a=std::atan2(p.x,p.z);
    float fold=std::cos(12*a);
    float d=std::max(r-.169f-.111f*t-.013f*fold*t*smoothstep(.08f,.21f,r),std::max(p.y-.127f,-.164f-.039f*fold*smoothstep(.07f,.21f,r)+.022f*std::cos(a)*smoothstep(0,.21f,r)-p.y));
    D out{.75f*d,fold<-.32f?m.slate:std::cos(6*a)>.66f?m.sky:m.storm};
    out=U(out,cyl({p.x,p.y-.076f,p.z*1.19f},.2f,.046f,.009f),p.y>.1f?m.copper:m.hide);
    out=U(out,octa((p-v3(0,.071f,.182f))*v3(1,.87f,1.6f),.069f),m.brass);
    v3 k=p-v3(0,0,.19f-.32f*p.y-1.08f*p.x*p.x);
    float tip=-.32f+1.2f*std::fabs(k.x);
    float sash=extrude(std::max(std::fabs(k.x)-.083f,std::max(tip-k.y,k.y-.07f)),k.z,.022f);
    return U(out,sash-.006f,k.y-tip<.042f?m.flame:m.sun);
}

D arm(v3 p,const Mats& m) {
    float d=rcone(p,{0,0,0},{0,-.29f,0},.098f,.066f);
    d=smin(d,ellipsoid(p-v3(.002f,-.145f,.008f),{.084f,.122f,.09f}),.019f);
    D r{d,std::fabs(p.y+.186f+.21f*p.x)<.027f?m.cloud:m.face.flesh};
    r=U(r,ellipsoid(p-v3(.014f,.018f,0),{.148f,.109f,.149f}),m.slate);
    for(int i=-1;i<=1;++i) {
        v3 q=p-v3(0,0,i*.078f);
        q.y*=1.45f;
        r=U(r,rcone(q,{.02f,.095f,0},{.274f-.04f*std::abs(i),.056f,i*.033f},.083f,.007f),i?m.cloud:m.sun);
    }
    return r;
}

D gauntlet(v3 p,const Mats& m) {
    D r{rcone(p,{0,0,0},{0,-.282f,0},.078f,.068f),m.hide};
    for(int i=0;i<3;++i) {
        v3 q=p-v3(0,-.077f-.078f*i,0);
        q.y-=.24f*p.x;
        r=U(r,ccone(q,.059f,.084f-.006f*i,.121f-.009f*i)-.005f,q.y>.032f?m.brass:m.copper);
    }
    return r;
}

D talons(v3 p,const Mats& m) {
    p.z*=-1;
    D r{ellipsoid(p-v3(0,-.078f,.014f),{.121f,.115f,.084f}),m.hide};
    r=U(r,ellipsoid(p-v3(0,-.087f,-.032f),{.126f,.096f,.063f}),m.copper);
    for(int i=-1;i<=1;++i) {
        float x=i*.079f;
        v3 b{x,-.139f,0},k{x*1.23f,-.223f,.018f},tip{x*1.44f,-.407f+.045f*std::abs(i),.182f};
        r=U(r,rcone(p,b,k,.046f,.036f),p.y<-.199f?m.brass:m.copper);
        float c=rcone(p,k,mix(k,tip,.54f)-v3(0,.029f,.021f),.033f,.022f);
        c=smin(c,rcone(p,mix(k,tip,.54f)-v3(0,.029f,.021f),tip,.022f,.004f),.014f);
        r=U(r,c,m.cloud);
    }
    r=U(r,rcone(p,{-.061f,-.047f,.045f},{-.137f,-.132f,.116f},.045f,.031f),m.brass);
    return U(r,rcone(p,{-.137f,-.132f,.116f},{-.111f,-.2f,.158f},.03f,.005f),m.cloud);
}

void build(Asset& a) {
    setup(a,2.12f,45,123,80);
    Mats m;
    m.storm=enamel(a,0x516895,0xb0d6ff,.16f);
    m.slate=a.mat(cloth(rgb(0x303952),rgb(0x273153)));
    m.sky=enamel(a,0x93b6d2,0xe4f5ff,.2f);
    m.cloud=enamel(a,0xfff3d8,0xffffff,.16f);
    m.sun=enamel(a,0xffbd1b,0xffe168,.08f);
    m.flame=a.mat(cloth(rgb(0xd7640c)));
    m.brass=enamel(a,0xf9ae4f,0xffea92,.59f);
    m.copper=enamel(a,0xb35734,0xffab60,.58f);
    m.hair=a.mat(cloth(rgb(0x493044)));
    m.hide=a.mat(leather(rgb(0x543649)));
    m.team=dye(a);
    m.face={a.mat(skin(rgb(0xdc875b),rgb(0xba553c))),a.mat(flat(rgb(0x221627))),
            a.mat(flat(rgb(0x882936))),a.mat(glow(rgb(0xffc252),1.28f,.37f))};
    Body b;
    b.hip=.91f; b.spine=.121f; b.chest=.174f; b.neck=.222f; b.head=.094f;
    b.clavX=.089f; b.clavY=.166f; b.shoulder=.176f; b.upper=.29f; b.fore=.28f;
    b.hipX=.117f; b.thigh=.424f; b.shin=.42f;
    humanoid(a,b);
    a.bone("wing_r","chest",{.108f,.168f,-.104f});
    a.bone("wing_l","chest",{-.108f,.168f,-.104f});
    a.bone("train","pelvis",{0,.065f,-.129f});
    a.part("tail","train",{-.37f,-.59f,-.49f},{.37f,.09f,.12f},[=](v3 p){
        D r=NONE;
        for(int i=-2;i<=2;i++) {
            float x=i*.14f;
            float k=.069f*std::abs(i);
            v3 q{p.x,p.y,p.z-.61f*p.y+.18f*p.y*p.y};
            D f=vane(q,{x*.32f,0,0},{x,-.513f+k,-.027f},.081f,i==0?m.sun:i%2?m.sky:m.storm,m,true);
            r=U(r,f);
        }
        return r;
    });
    trunk(a,b,m.slate,m.copper,m.face.flesh);
    a.part("kilt","pelvis",{-.34f,-.37f,-.28f},{.34f,.16f,.37f},[=](v3 p){return hips(p,m);});
    a.part("gorget","chest",{-.34f,-.19f,-.23f},{.34f,.38f,.265f},[=](v3 p){return body(p,m);});
    a.part("falcon","head",{-.24f,-.22f,-.25f},{.24f,.56f,.29f},[=](v3 p){return head(p,m);}).voxel=.0032f;
    for(int s : {-1,1}) {
        pairPart(a,s,"wing",{-.14f,-.49f,-.23f},{1.22f,.82f,.16f},[=](v3 p){return wing(p,m);}).voxel=.006f;
        pairPart(a,s,"wing",{-.17f,-.2f,-.26f},{.86f,.82f,.19f},[=](v3 p){return mantle(p,m);},"coverts").team=true;
        pairPart(a,s,"arm",{-.17f,-.39f,-.19f},{.32f,.17f,.19f},[=](v3 p){return arm(p,m);});
        pairPart(a,s,"fore",{-.16f,-.38f,-.16f},{.16f,.12f,.16f},[=](v3 p){return gauntlet(p,m);});
        pairPart(a,s,"hand",{-.2f,-.44f,-.22f},{.18f,.07f,.14f},[=](v3 p){return talons(p,m);});
        pairPart(a,s,"thigh",{-.17f,-.54f,-.17f},{.17f,.16f,.19f},[=](v3 p){
            float d=rcone(p,{0,-.043f,0},{0,-b.thigh,0},.121f,.079f);
            d=smin(d,ellipsoid(p-v3(0,-.19f,.024f),{.113f,.194f,.112f}),.024f);
            return D{d,p.y<-.271f+.12f*p.x?m.sky:m.slate};
        });
        pairPart(a,s,"shin",{-.15f,-.53f,-.17f},{.15f,.16f,.2f},[=](v3 p){
            float d=rcone(p,{0,0,0},{0,-b.shin,0},.087f,.062f);
            d=smin(d,ellipsoid(p-v3(0,-.138f,-.026f),{.094f,.154f,.096f}),.026f);
            D r{d,p.y>-.139f?m.cloud:m.hide};
            r=U(r,ccone(p-v3(0,-.237f,0),.137f,.069f,.106f),p.y>-.14f?m.copper:m.storm);
            return U(r,rcone(p,{0,.009f,.066f},{0,-.242f,.096f},.082f,.014f),p.y<-.042f?m.brass:m.sky);
        });
        pairPart(a,s,"foot",{-.14f,-.11f,-.16f},{.14f,.15f,.28f},[=](v3 p){return bootForm(p,m.hide,m.storm,m.brass);});
    }

    auto stance=[&](float crouch,float breath) {
        Pose p=a.pose();
        Sym s{a,p};
        s.t("root",0,-.066f-crouch,0).r("pelvis",6,-14,3).r("spine",9+breath,2).r("chest",4-2*breath,4,-4);
        s.r("head",-21+breath,10,3);
        foot(a,p,1,{.23f,GY,-.166f},17,0,14);
        foot(a,p,-1,{-.208f,GY,.206f},-9,0,13);
        s.rs("arm",1,4-breath,8,23).rs("fore",1,-49).rs("hand",1,-36,17,-6);
        s.rs("arm",-1,-37+breath,-4,26).rs("fore",-1,-51).rs("hand",-1,-44,15,-27);
        s.r("train",10+breath*6,7+breath*4,8);
        s.both("wing",-22,21+breath*4,-13+breath*4);
        return p;
    };
    Pose rest=stance(0,0);
    a.clip("idle",12,8,true).keys={{0,rest},{.5f,stance(.016f,1)}};
    runClip(a,4.4f,6,[&](Pose& p,float t,float sw) {
        Sym s{a,p};
        for(int side : {-1,1})
            s.rs("arm",side,-10+35*sw*side,0,22).rs("fore",side,-56+13*sw*side).rs("hand",side,-16,0,-12);
        s.r("train",24+sw*6,sw*8,sw*7);
        s.both("wing",-21,54+6*sw,-10+10*std::sin(4*PI*t)).r("head",-29,-4*sw);
    });
    Pose wind=stance(.041f,0),strike=stance(.072f,0),follow=stance(.035f,0);
    Sym{a,wind}.r("chest",-4,38).r("head",-9,-22).rs("arm",1,8,18,55).rs("fore",1,-92).both("wing",-8,58,-15);
    Sym{a,strike}.r("spine",12,-5).r("chest",10,-22).r("head",-26,21).rs("arm",1,-104,31,14).rs("fore",1,-13)
        .rs("hand",1,-11).rs("arm",-1,22,0,32).both("wing",-31,-4,5);
    Sym{a,follow}.r("chest",7,-33).rs("arm",1,-81,4,-24).rs("fore",1,-31).both("wing",-9,18,-19);
    a.clip("attack",12,18,false,6).keys={{0,rest},{3.f/11,wind,.55f,1.4f},{6.f/11,strike,0,.8f},{8.f/11,follow,.6f},{1,rest,1}};
    Pose coil=stance(.095f,0),cry=stance(-.029f,0),hold;
    Sym{a,coil}.r("spine",16).r("chest",11).r("head",4).both("arm",-24,0,11).both("fore",-85).both("wing",-13,62,-29);
    Sym{a,cry}.r("spine",-5).r("chest",-8).r("head",-23).both("arm",1,0,55).both("fore",-28).both("wing",-17,-12,12);
    hold=cry;
    Sym{a,hold}.both("wing",-6,3,5).r("head",-15);
    a.clip("cast",16,16,false,8).keys={{0,rest},{5.f/15,coil,.55f,1.5f},{8.f/15,cry,0,.65f},{11.f/15,hold,.5f},{1,rest,1}};
    deathClip(a,rest,[&](Pose& p){Sym{a,p}.both("wing",-34,65,-5);});
}
} // namespace
FORGE_ASSET("hero10",build);
