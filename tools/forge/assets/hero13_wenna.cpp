// Dazelle, the Bellkeeper. The skirt echoes the shape of the tolling bell.
// Twin braids sit outside the mantle, under a high gilt-edged mitre.
#include "kit_roster.h"
using namespace kitr;

namespace {
struct Mats {
    int blue, night, cornflower, gold, bronze, honey, wax, linen, hair, braid, hide, fire, team;
    int iris;
    Face face;
};

// Cast bell in suspension space. The turned skirt is hollow below the
// shoulder and reveals a clapper with a small point of candlelight.
D bell(v3 p,const Mats& m,bool big) {
    float y=-p.y;
    float u=sat((y-.123f)/.196f);
    float radius=.078f+.048f*u*u+.021f*u*u*u*u;
    float r=length(v2(p.x,p.z));
    float cup=std::max(r-radius,std::max(.103f-y,y-.317f));
    if(big)cup=std::max(cup,std::min(radius-r-.021f,y-.144f));
    cup=smin(cup,ellipsoid(p-v3(0,-.111f,0),{.078f,.048f,.078f}),.012f);
    D out{cup,r<radius-.013f?m.bronze:m.gold};
    if(y>.149f && y<.235f && std::cos(8*std::atan2(p.x,p.z))>.49f && std::fabs(y-.193f)<.043f-.088f*std::fabs(std::sin(8*std::atan2(p.x,p.z))))
        out.m=m.honey;
    out=U(out,torus(p-v3(0,-.118f,0),.078f,.009f),m.honey);
    out=U(out,torus(p-v3(0,-.301f,0),.138f,.014f),m.honey);
    out=U(out,torus(rot(p-v3(0,-.031f,0),{90,0,0}),.041f,.015f),m.gold);
    out=U(out,capsule(p,{0,-.116f,0},{0,-.331f,0},.015f),m.bronze);
    return U(out,sphere(p-v3(0,-.344f,0),.037f),big?m.fire:m.honey);
}

D habit(v3 p,const Mats& m) {
    float t=sat((.122f-p.y)/1.059f);
    v2 q{p.x,(p.z+.062f*t*t)*1.14f};
    float a=std::atan2(q.x,q.y),r=length(q);
    float flutes=std::cos(12*a+.36f*t);
    float edge=smoothstep(.07f,.33f,r);
    float radius=.184f+.197f*t+.205f*t*t*t+.038f*flutes*t;
    float hem=p.y+.934f-.021f*edge*(1-flutes);
    float d=std::max(r-radius,std::max(-hem,p.y-.121f));
    int color=flutes<-.48f?m.night:m.blue;
    if (hem<.035f || std::fabs(hem-.094f)<.011f)color=m.gold;
    if (hem>.101f && hem<.192f && std::fabs(std::sin(6*a))+.5f*std::fabs(hem-.14f)/.05f<.48f)color=m.honey;
    D out{d*.69f,color};
    // Cream apron with an asymmetric overskirt and gold embroidered border.
    float opening=std::fabs(a+.19f*t)-.548f-.216f*t;
    float scallop=p.y+.55f-.092f*std::cos(4*a+.7f)*edge;
    float apron=p.y+.783f-.096f*std::fabs(std::sin(3*a))*edge;
    float cloth=opening<0?apron:scallop;
    float lap=r-radius-.031f-.032f*t;
    float panel=std::max(lap,std::max(-cloth,p.y-.105f));
    int c=opening<0?m.wax:m.cornflower;
    if(cloth<.032f || std::fabs(opening)<.046f)c=m.gold;
    if(cloth>.04f&&cloth<.073f)c=m.night;
    out=U(out,panel*.68f,c);
    out=U(out,cyl({p.x,p.y-.062f,p.z*1.19f},.254f,.067f,.012f),std::fabs(p.y-.062f)>.046f?m.gold:m.hide);
    out=U(out,cyl(rot(p-v3(0,.061f,.216f),{90,0,0}),.063f,.025f,.009f),m.gold);
    out=U(out,octa((p-v3(0,.061f,.237f))*v3(1,1,1.65f),.045f),m.blue);
    // Five small bells hang on the belt in a shallow curve.
    for(int i=-2;i<=2;++i) {
        float ang=i*.47f;
        v3 base{.254f*std::sin(ang),.014f+.016f*std::abs(i),.232f*std::cos(ang)};
        float scale=.426f-.05f*std::abs(i);
        v3 b=rot(p-base,{-19,ang/DEG,0});
        D chime=bell(b/scale,m,false);
        out=U(out,chime.d*scale,chime.m);
    }
    return out;
}

D torso(v3 p,const Mats& m) {
    v3 q=mirrorX(p);
    float d=ellipsoid(p-v3(0,.049f,0),{.238f,.246f,.175f});
    d=smin(d,ellipsoid(q-v3(.089f,.075f,.098f),{.133f,.137f,.107f}),.034f);
    d=smin(d,ellipsoid(p-v3(0,.159f,0),{.313f,.125f,.145f}),.03f);
    float v=p.y-.74f*q.x;
    D r{d,v<-.147f?m.blue:std::fabs(v+.135f)<.016f?m.gold:m.wax};
    r=U(r,ellipsoid(p-v3(0,.225f,.018f),{.249f,.082f,.213f}),m.linen);
    r=U(r,ellipsoid(p-v3(0,.153f,.211f),{.067f,.069f,.042f}),m.gold);
    return U(r,octa((p-v3(0,.152f,.251f))*v3(1,1,1.72f),.042f),m.blue);
}

D cape(v3 p,const Mats& m) {
    float a=std::atan2(p.x,p.z);
    float lobes=.014f*std::cos(10*a);
    float d=ellipsoid(p-v3(0,.098f,-.014f),{.494f,.247f,.246f});
    d=std::max(d-lobes,std::max(.038f+.21f*p.z+lobes-p.y,.34f*p.z-std::fabs(p.x)));
    return {d,m.team};
}

D mitre(v3 p,const Mats& m) {
    D out=portrait(p*v3(.952f,1,.943f),m.face,.106f);
    if(out.m==m.face.eye && std::fabs(std::fabs(p.x)-.048f)<.0095f)out.m=m.iris;
    v3 q=mirrorX(p);
    float cap=ellipsoid(p-v3(0,.081f,-.041f),{.158f,.166f,.151f});
    cap=smin(cap,rcone(q,{.116f,.107f,.015f},{.132f,-.014f,-.013f},.054f,.053f),.02f);
    out=U(out,cap,m.hair);
    out=U(out,rcone(q,{.014f,.177f,.103f},{.134f,.071f,.077f},.037f,.021f),m.braid);
    out=U(out,rcone(q,{.118f,.052f,.018f},{.163f,-.073f,.151f},.046f,.041f),m.hair);
    for(int i=0;i<6;i++) {
        float t=i*.2f;
        v3 at{.163f+std::sin(t*PI)*.043f,-.064f-i*.049f,.145f+.096f*t};
        v3 j=rot(q-at,{0,0,i%2?38.f:-38.f});
        out=U(out,ellipsoid(j,{.039f-.009f*t,.058f,.035f}),i%2?m.hair:m.braid);
    }
    out=U(out,ellipsoid(q-v3(.16f,-.318f,.241f),{.037f,.031f,.035f}),m.honey);
    out=U(out,rcone(q,{.161f,-.323f,.241f},{.143f,-.415f,.228f},.025f,.01f),m.hair);
    // Twin peaks with a central votive flame and brass rim.
    float u=sat((p.y-.144f)/.436f);
    float z=p.z+.059f*u;
    float x=q.x*(1+.11f*std::cos(PI*u));
    float width=.174f+.019f*std::sin(PI*u);
    float radial=length(v2(x,z*1.13f));
    float top=.573f-1.119f*q.x-.38f*std::fabs(z);
    float h=std::min(top-p.y,p.y-.143f-.235f*q.x);
    float hat=std::max(radial-width,-h);
    int color=(h<.038f || q.x<.021f)?m.gold:q.x<.115f?m.blue:m.wax;
    out=U(out,hat-.005f,color);
    v3 j=q-v3(0,.335f,.142f-.27f*(p.y-.335f)-1.77f*q.x*q.x);
    float flame=std::fabs(j.x)+.46f*std::fabs(j.y)-.069f;
    out=U(out,extrude(flame,j.z,.024f)-.006f,flame>-.018f?m.gold:m.honey);
    out=U(out,octa((p-v3(0,.331f,.171f))*v3(1.3f,.66f,1.3f),.052f),m.blue);
    return U(out,octa((p-v3(0,.577f,-.055f))*v3(1,.71f,1),.048f),m.honey);
}

// Convex fold behind the mitre. The back panels swing clear of the hem.
D veil(v3 p,const Mats& m) {
    float t=sat(-p.y/1.382f);
    float x=p.x-.123f*t*t;
    float w=.133f+.224f*t;
    float z=p.z+.409f*t+.052f*std::sin(PI*t)+.032f*std::cos(34*x-3*t);
    float end=p.y+1.364f-.349f*std::fabs(x)-.045f*std::cos(19*x);
    float edge=std::min(w-std::fabs(x),end);
    float d=extrude(std::max(-edge,p.y-.065f),z,.034f)-.006f;
    return {d,edge<.026f?m.gold:edge<.075f?m.blue:m.wax};
}

D crook(v3 p,const Mats& m) {
    D out{cyl(p-v3(0,-.048f,0),.034f,.929f),std::fabs(p.y)<.148f?m.hide:m.braid};
    for(float y:{-.914f,-.177f,.169f,.719f,.843f})
        out=U(out,cyl(p-v3(0,y,0),.052f,.035f,.009f),m.gold);
    out=U(out,crystal(rot(p-v3(0,-.949f,0),{180,0,0}),.037f,.033f,.066f),m.honey);
    v3 q=p-v3(.183f,.863f,0);
    float theta=std::atan2(q.y,-q.x);
    float ring=length(v2(length(v2(q.x,q.y))-.183f,q.z))-.04f;
    ring=std::max(ring,std::max(-q.y-.011f,q.x>.07f?-.052f-q.y:-1.f));
    out=U(out,ring,theta<.31f||theta>2.48f?m.gold:m.braid);
    out=U(out,sphere(p-v3(.366f,.851f,0),.054f),m.gold);
    return U(out,octa((p-v3(.183f,1.044f,0))*v3(1,.774f,1),.068f),m.gold);
}

void build(Asset& a) {
    setup(a,2.24f,42,122,78);
    Mats m;
    m.blue=enamel(a,0x344c95,0x7697db,.12f);
    m.night=a.mat(cloth(rgb(0x262949),rgb(0x2f3057)));
    m.cornflower=a.mat(cloth(rgb(0x5871ad),rgb(0x283766)));
    m.gold=enamel(a,0xe19438,0xffdb74,.54f);
    m.honey=enamel(a,0xffc45b,0xfff6bc,.43f);
    m.bronze=enamel(a,0x98502a,0xdc863e,.56f);
    m.wax=a.mat(cloth(rgb(0xffedc3),rgb(0xe6b690)));
    m.linen=a.mat(cloth(rgb(0xfff7df),rgb(0xe2c8a3)));
    m.hair=a.mat(leather(rgb(0x784132)));
    m.braid=a.mat(leather(rgb(0x9b542f)));
    m.hide=a.mat(leather(rgb(0x553139)));
    m.fire=a.mat(glow(rgb(0xffc041),1.56f,.61f));
    m.team=dye(a);
    m.face={a.mat(skin(rgb(0xf3ad83),rgb(0xb96852))),a.mat(flat(rgb(0x411f2a))),a.mat(flat(rgb(0x922e41))),a.mat(glow(rgb(0xffeca4),.55f,.08f,false))};

    m.iris=a.mat(flat(rgb(0x442e36)));
    Body b;
    b.hip=.934f; b.spine=.108f; b.chest=.166f; b.neck=.235f; b.head=.107f;
    b.clavX=.088f; b.clavY=.164f; b.shoulder=.176f; b.upper=.289f; b.fore=.276f;
    humanoid(a,b);
    a.bone("veil","head",{0,.18f,-.112f});
    a.bone("crook","hand_r",{0,0,.055f},{90,0,0});
    a.bone("toll","crook",{.366f,.843f,0});
    a.bone("candle","hand_l",{0,-.088f,.021f});
    trunk(a,b,m.blue,m.gold,m.face.flesh,.183f);
    a.part("robe","pelvis",{-.736f,-1.01f,-.751f},{.736f,.187f,.648f},[=](v3 p){return habit(p,m);}).voxel=.006f;
    a.part("tunic","chest",{-.373f,-.242f,-.212f},{.373f,.382f,.318f},[=](v3 p){return torso(p,m);});
    a.part("mantle","chest",{-.563f,-.138f,-.32f},{.563f,.391f,.299f},[=](v3 p){return cape(p,m);}).team=true;
    a.part("mitre","head",{-.301f,-.46f,-.311f},{.301f,.693f,.327f},[=](v3 p){return mitre(p,m);}).voxel=.0035f;
    a.part("veil","veil",{-.461f,-1.47f,-.57f},{.586f,.14f,.14f},[=](v3 p){return veil(p,m);}).voxel=.0057f;
    a.part("crook","crook",{-.122f,-1.12f,-.113f},{.496f,1.185f,.112f},[=](v3 p){return crook(p,m);});
    a.part("bell","toll",{-.246f,-.532f,-.247f},{.246f,.081f,.247f},[=](v3 p){
        D d=bell(p/1.247f,m,true);
        d.d*=1.247f;
        return d;
    });
    a.part("votive","candle",{-.129f,-.104f,-.125f},{.139f,.358f,.127f},[=](v3 p) {
        D r{ccone(p-v3(0,.039f,0),.028f,.061f,.095f)-.004f,m.gold};
        r=U(r,cyl(p-v3(0,.095f,0),.044f,.062f,.005f),m.wax);
        v3 q=p-v3(.034f*std::sin((p.y-.202f)*26.f),0,0);
        return U(r,rcone(q,{0,.199f,0},{0,.31f,0},.053f,.005f),m.fire);
    });
    for(int s:{-1,1}) {
        pairPart(a,s,"arm",{-.191f,-.401f,-.203f},{.214f,.179f,.193f},[=](v3 p){
            D r{rcone(p,{0,0,0},{0,-b.upper,0},.128f,.082f),m.wax};
            v3 q=rot(p-v3(.013f,-.045f,0),{0,0,-13});
            return U(r,ellipsoid(q,{.144f,.149f,.138f}),q.y<-.093f?m.gold:m.blue);
        });
        pairPart(a,s,"fore",{-.232f,-.38f,-.26f},{.226f,.14f,.227f},[=](v3 p){
            float t=sat(-p.y/.198f);
            v3 q=p-v3(0,0,-.031f*t);
            float f=std::cos(8*std::atan2(p.x,q.z));
            float r=length(v2(p.x,q.z))-.088f-.087f*t-.014f*f*t;
            float hem=p.y+.187f-.208f*p.z;
            D out{std::max(r,std::max(-hem,p.y-.056f)),hem<.026f?m.gold:hem<.063f?m.blue:f<-.5f?m.wax:m.linen};
            return U(out,rcone(p,{0,0,0},{0,-b.fore,0},.089f,.058f),m.face.flesh);
        });
        pairPart(a,s,"hand",{-.15f,-.263f,-.12f},{.144f,.14f,.173f},[=](v3 p){
            return s>0?grasp(p,m.face.flesh,m.gold):bless(p,m.face.flesh,m.honey);
        });
    }
    // Crook keys are absolute pitch/yaw/roll. Transfer those to the
    // wrist after interpolation, keeping the bell on its suspension pin.
    auto grip=[&a](Pose& p) {
        v3 e=p.rot[a.boneIndex("crook")];
        orient(a,p,"hand_r",euler(e));
        Sym{a,p}.r("crook",-90);
        aimY(a,p,"candle",{0,1,0},{1,0,0});
    };
    a.rig=grip;
    auto stance=[&](float breath) {
        Pose p=a.pose();
        Sym s{a,p};
        s.r("pelvis",0,-3).r("spine",3-breath,-6,3).r("chest",1+2*breath,6,-4)
            .r("head",-10+breath,1,-3).r("veil",12+breath*4,0,2);
        s.rs("arm",1,-26+2*breath,25,30).rs("fore",1,-59-6*breath)
            .r("crook",6,19,-6).r("toll",-3-5*breath,-6,2+9*breath);
        s.rs("arm",-1,-14,9,24).rs("fore",-1,-66+7*breath,0,9).rs("hand",-1,-21,12,-17);
        p.glow=1+.21f*breath;
        return p;
    };
    Pose rest=stance(0);
    a.clip("idle",12,8,true).keys={{0,rest},{.5f,stance(1)}};
    auto& run=a.clip("run",12,15,true);
    for(int i=0;i<8;i++){
        float t=i/8.f,sw=std::cos(2*PI*t),wave=std::sin(4*PI*t);
        Pose p=stance(.5f);
        Sym{a,p}.r("pelvis",5,-7*sw,3*sw).r("spine",7+wave*3,2*sw).r("chest",2,12*sw)
            .r("head",-16,-6*sw).r("veil",32+wave*7,7*sw,8+5*sw)
            .r("crook",-25+sw*6,-16,-11).r("toll",16+20*sw,0,8*wave)
            .rs("arm",1,-29+9*sw,11,18).rs("arm",-1,-25-21*sw,7,19);
        run.keys.push_back({t,p});
    }
    land(a,run,-.08f);
    Pose wind=stance(0),strike=stance(0),follow=stance(0);
    Sym{a,wind}.r("chest",-4,24).r("head",-8,-8).rs("arm",1,-68,3,28).rs("fore",1,-54)
        .r("crook",-33,-18,-12).r("toll",22,0,11).r("veil",9,8,-4);
    Sym{a,strike}.r("chest",11,-15).r("head",-11,15).rs("arm",1,-91,11,14).rs("fore",1,-11)
        .r("crook",68,0,-6).r("toll",-105,0,-7).r("veil",14,-16,4);
    Sym{a,follow}.r("chest",6,-7).rs("arm",1,-72,7,11).rs("fore",1,-18)
        .r("crook",62,6,-3).r("toll",-48,0,6);
    a.clip("attack",12,16,false,6).keys={{0,rest},{3.f/11,wind,.48f,1.38f},{6.f/11,strike,0,.68f},{8.5f/11,follow,.6f},{1,rest,1}};
    Pose gather=stance(1),raise=stance(0),ring;
    Sym{a,gather}.r("spine",9).r("chest",6).r("head",6).r("crook",18,10,9).r("toll",-9,-1,-17)
        .rs("arm",-1,-27,-12,11).rs("fore",-1,-99);
    Sym{a,raise}.r("spine",-6).r("chest",-8).r("head",-14).rs("arm",1,-112,8,29).rs("fore",1,-23)
        .rs("arm",-1,-65,2,44).rs("fore",-1,-49).r("crook",3,7,-22).r("toll",-18,0,51);
    ring=raise;
    Sym{a,ring}.r("crook",6,0,4).r("toll",17,0,-36);
    a.clip("cast",16,16,false,8).keys={{0,rest},{5.f/15,gather,.48f,1.4f},{8.f/15,raise,0,.71f},{10.f/15,ring,.25f},{12.f/15,raise,.52f},{1,rest,1}};
    Pose hit=stance(1),fold=stance(0),down=a.pose();
    Sym{a,hit}.r("spine",-9).r("head",-23).r("crook",-12,0,-12);
    Sym{a,fold}.r("spine",18).r("chest",19).r("head",20).r("crook",43,15,-19).r("toll",-54);
    Sym{a,down}.r("pelvis",87).r("spine",14).r("chest",2).r("head",4,30).r("veil",2,-27,3)
        .both("arm",-2,0,42).both("fore",-13).r("crook",87,13,2).r("toll",-14,0,-5);
    auto& death=a.clip("death",14,13,false);
    death.keys={{0,rest},{2.f/13,hit,.47f},{5.f/13,fold,.52f,1.4f},{10.f/13,down,.73f},{1,down,1}};
    land(a,death);
    auto floor=death.fx;
    death.fx=[&a,grip,floor](float t,Pose& p) {
        Pose solved=p;
        grip(solved);
        floor(t,solved);
        p.pos[a.boneIndex("root")]=solved.pos[a.boneIndex("root")];
    };
}
} // namespace
FORGE_ASSET("hero13",build);
