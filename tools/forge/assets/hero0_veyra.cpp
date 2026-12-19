// Windra, warden of the passes. Her gilded bow and both streamers trace the same S curve.
#include "kit_quad.h"
#include "kit_fighters.h"

namespace {
using namespace quad;
using kitf::BowRig;
struct M {
    Look face;
    int copper, flame, auburn, green, lime, pine, cream, gold, hide, strap, pants, team, emerald;
};

D head(v3 p,const M& m) {
    p=p/1.24f;
    D d=visage(p,m.face,.14f,.4f);
    v3 q=mirrorX(p);
    d=U(d,hook(q,{.079f,.077f,-.012f},{.127f,.105f,-.024f},{.187f,.149f,-.071f},.029f,.021f),m.face.skin);
    float scalp=ellipsoid(p-v3(0,.13f,-.038f),{.133f,.141f,.143f});
    d=U(d,std::max(scalp,p.z-.055f-.52f*(p.y-.12f)),m.auburn);
    // A crown of swept locks. Shade along the curve, so the highlights
    // flow into the point instead of ringing each bend of the lock.
    auto lock=[&](v3 l,v3 a,v3 b,v3 c,v3 e,float w,int f) {
        Tress t=tress(l,a,b,c,e,w,.68f,.002f,14);
        float h=t.off.x+.13f*t.off.z;
        d=U(d,t.d,fabs(h-.17f*w)<w*.19f*(1-t.t*t.t)?m.flame:f);
    };
    lock(p,{.055f,.21f,.023f},{-.053f,.254f,.121f},{-.069f,.147f,.15f},{-.146f,.104f,.063f},.068f,m.copper);
    lock(p,{.039f,.22f,.032f},{.091f,.224f,.09f},{.113f,.136f,.096f},{.146f,.092f,.013f},.051f,m.copper);
    lock(q,{.094f,.168f,.042f},{.136f,.076f,.097f},{.067f,.017f,.141f},{.154f,-.068f,.126f},.043f,m.copper);
    lock(q,{.083f,.146f,-.046f},{.165f,.044f,-.152f},{.124f,-.082f,.054f},{.196f,-.119f,.131f},.065f,m.auburn);
    v3 back=p;
    back.x-=.091f*smoothstep(.165f,-.066f,p.y)-.026f*std::sin(18*p.y);
    v3 sweep=mirrorX(back);
    lock(sweep,{.026f,.224f,.018f},{.139f,.247f,-.021f},{.123f,.132f,-.176f},{.129f,-.003f,-.114f},.061f,m.copper);
    lock(sweep,{.008f,.221f,-.017f},{.082f,.285f,-.101f},{.12f,.126f,-.211f},{.018f,-.029f,-.184f},.062f,m.copper);
    lock(back,{.005f,.225f,.011f},{-.049f,.316f,-.164f},{.003f,.07f,-.24f},{-.036f,-.084f,-.198f},.072f,m.copper);
    // Laurel hairpins.
    d=U(d,leafD(into(q,{.119f,.141f,.051f},{.39f,.55f,-1},{1,.45f,.1f}),
                {.229f,.047f,19,.44f,.014f,.38f,.44f},m.green,m.gold,m.lime));
    return scaled(d,1.24f);
}

D jacket(v3 p,const M& m) {
    float x=fabs(p.x);
    float r=loft(p,{{-.326f,.15f,.124f},{-.179f,.12f,.105f},{-.067f,.136f,.111f},
                    {.109f,.174f,.134f},{.202f,.205f,.11f},{.241f,.083f,.076f}});
    r=smin(r,ellipsoid(mirrorX(p)-v3(.064f,.074f,.087f),{.084f,.091f,.073f}),.023f);
    float v=p.y-.65f*x, row=wave((v+.044f)*13);
    float band=fabs(.76f*p.x+.65f*p.y-.019f);
    int c=v<-.095f?m.hide:x<.046f+.39f*p.y?m.cream:m.green;
    if(v<-.095f) { r-=.008f*row*smoothstep(1,.82f,row)*smoothstep(-.095f,-.109f,v); if(row>.82f) c=m.strap; }
    D d{r,c};
    d=U(d,std::max(r-.016f,band-.028f),band>.018f?m.gold:m.strap);
    d=SU(d,rcone(p,{0,.187f,0},{0,.335f,.011f},.077f,.06f),m.face.skin,.018f);
    // Turned-down hood with a peaked front and a raised second roll.
    float y=p.y-.29f*x+.075f*p.z;
    float cape=ellipsoid(p-v3(0,.181f,-.014f),{.344f,.116f,.199f});
    float hem=p.y+.31f*x+.11f*p.z-.121f;
    d=U(d,std::max(cape,-hem)-.007f,hem<.021f?m.gold:y<.043f?m.pine:m.green);
    v3 q=p-v3(0,.236f+.17f*x,-.024f);
    float fold=ellipsoid(q,{.198f,.056f,.164f});
    d=U(d,fold-.006f,q.y<-.019f?m.pine:q.y<.005f?m.green:m.lime);
    d=U(d,rcone(p,{0,.219f,.08f},{0,.177f,.151f},.057f,.045f),m.green);
    return U(d,jewel(p-v3(0,.173f,.178f),.047f,.069f,m.gold,m.emerald));
}

D skirts(v3 p,const M& m) {
    float x=fabs(p.x);
    float edge=-p.y-.155f+.44f*x;
    float r=loft(p,{{-.19f,.231f,.175f},{-.065f,.209f,.161f},{.061f,.177f,.139f},{.167f,.148f,.129f}});
    float belt=fabs(p.y-.081f-.23f*p.x);
    D d{std::max(r-.009f*std::cos(53*p.x),edge),edge>-.022f?m.cream:m.pine};
    d=U(d,std::max(r-.025f,belt-.05f),belt>.032f?m.gold:m.strap);
    return U(d,jewel(p-v3(.039f,.092f,.165f),.055f,.057f,m.gold,m.green));
}

D sleeve(v3 p,const M& m) {
    float u=p.y+.31f*p.z-.26f*p.x;
    float r=loft(p,{{-.342f,.048f,.054f},{-.254f,.058f,.063f},{-.17f,.078f,.084f,.013f},
                     {-.084f,.069f,.074f},{.021f,.089f,.091f},{.066f,.058f,.06f}});
    float f=std::cos(u*91);
    D d{r+.005f*f,u<-.192f?m.hide:m.cream};
    for(int i=0;i<2;i++) {
        v3 q=into(p,{.014f,.048f-.042f*i,0},{.64f,-1,-.1f},{1,.6f,0});
        d=U(d,leafD(q,{.231f,.112f,-21,.47f,.017f,.39f,.75f},i?m.pine:m.green,m.gold,m.lime));
    }
    return d;
}

// Broad pleats, an off-centre split and two independent spring pivots.
// The streamers run down local -Y. Their twists open the faces to the camera.
D streamer(v3 p,bool top,const M& m) {
    p=rotY(top?45:47)*p;
    float len=top?1.36f:1.21f;
    float u=-p.y/len, t=sat(u), phase=t*6.8f+(top?0:1.8f);
    float w=.086f+.124f*smoothstep(0,.54f,t)-.036f*t*t;
    float x=p.x-.068f*std::sin(t*5);
    float v=x/w;
    float roll=.106f*std::sin(phase)*t+.048f*v*std::cos(phase);
    float z=p.z-roll-.021f*std::cos(5.6f*v+4*t)-.028f*v*v;
    float hem=u-1+.17f*(1-fabs(v-.32f))+.05f*std::sin(v*5);
    float edge=std::max(fabs(x)-w,.55f*hem);
    int c=top?m.team:edge>-.018f?m.gold:edge>-.033f || t>.85f?m.cream:m.green;
    return {std::max({edge,p.y-.062f,fabs(z)-.014f})*.76f,c};
}

// Recurved limb with an inset green channel and two horn tips. The string
// solver uses the same endpoint, independent of the cant of the bow.
D limb(v3 p,kitf::Bow b,const M& m) {
    float y=fabs(p.y), u=sat(y/b.half);
    float curve=-.358f*smoothstep(.28f,.804f,u)+.148f*smoothstep(.804f,1,u);
    float z=p.z-curve;
    float flare=std::sin(PI*smoothstep(.16f,.62f,u));
    float w=.042f-.023f*u+.026f*flare;
    float f=fabs(p.x)+.29f*fabs(z);
    float side=std::max(f-w,fabs(z)-w*1.14f);
    float band=fabs(u-.362f);
    int c=u>.805f?m.cream:u>.761f || u<.17f?m.gold:m.hide;
    if(band<.18f) c=band>.161f || f>w-.014f?m.gold:m.green;
    D d{std::max({side,y-b.half-.017f,.103f-y})-.004f,c};
    d=U(d,cyl(p,.03f,.159f,.005f),m.strap);
    v3 q{p.x,y,p.z};
    d=U(d,hook(q,{0,.169f,.015f},{0,.361f,.099f},{0,.546f,.11f},.058f,.051f),fabs(p.x)<.023f?m.gold:m.cream);
    d=U(d,jewel({p.x,y-.302f,p.z-.133f},.049f,.094f,m.gold,m.emerald));
    return U(d,hook(q,{0,.91f,-.334f},{0,1.063f,-.214f},{0,1.192f,-.136f},.039f,.032f),m.gold);
}

void sculpt(Asset& a,const M& m,BowRig& r) {
    Body b;
    b.hip=.985f; b.thigh=.441f; b.shin=.422f; b.clavY=.168f;
    b.upper=.302f; b.fore=.28f; b.neck=.235f; b.head=.079f;
    humanoid(a,b);
    a.B("head").offset.z=.048f;
    a.part("face","head",{-.353f,-.204f,-.347f},{.353f,.438f,.272f},[=](v3 p){return head(p,m);}).voxel=.003f;
    a.part("jacket","chest",{-.387f,-.389f,-.311f},{.387f,.441f,.251f},[=](v3 p){return jacket(p,m);});
    a.part("skirts","pelvis",{-.28f,-.212f,-.221f},{.28f,.21f,.23f},[=](v3 p){return skirts(p,m);});
    legs(a,b,.946f,{m.hide,m.strap,m.pants,m.pine,m.gold,m.strap});
    for(int s:{-1,1}) {
        auto x=suffix(s);
        side(a,"arm",s,{-.14f,-.369f,-.163f},{.239f,.155f,.161f},[=](v3 p){return sleeve(p,m);});
        side(a,"fore",s,{-.108f,-.369f,-.11f},{.112f,.107f,.112f},[=](v3 p){
            return bracer(p,b.fore,.076f,m.hide,m.strap,m.hide,m.gold);
        });
        drape(a,"flap"+x,"pelvis",{s*.143f,.044f,0},{-19,s*31.f,s*13.f},{0,-.363f,0},24);
        side(a,"flap",s,{-.18f,-.52f,-.15f},{.18f,.1f,.13f},[=](v3 p){return pennant(p,.462f,.132f,m.green,m.gold,m.pine);});
        bool top=s>0;
        drape(a,"silk"+x,"chest",{.028f*s,.228f,-.132f},{0,0,0},{0,top?-1.34f:-1.16f,0},11);
        a.part("silk"+x,"silk"+x,{-.361f,-1.499f,-.381f},{.36f,.107f,.381f},[=](v3 p){
            return streamer(p,top,m);
        }).team=top;
    }
    a.part("bow_glove","hand_l",{-.122f,-.204f,-.106f},{.123f,.069f,.115f},[=](v3 p){
        return grip(rotX(-90)*(p-v3(0,-.062f,0)),.031f,m.strap,m.hide,m.strap);
    });
    a.part("draw_glove","hand_r",{-.115f,-.24f,-.081f},{.13f,.086f,.178f},[=](v3 p){
        return openPalm(p,m.hide,.71f,.53f,.87f);
    });
    a.bone("quiver","chest",{-.112f,-.198f,-.144f},{-9,0,-37});
    a.part("sheaf","quiver",{-.138f,-.089f,-.133f},{.137f,.864f,.145f},[=](v3 p){
        D d=kitf::quiverShape(p,.517f,.081f,m.hide,m.gold,m.strap);
        for(int i=-1;i<2;i++) {
            v3 q=p-v3(.044f*i,.702f-.057f*i,.021f*(i==0));
            d=U(d,cyl(q+v3(0,.136f,0),.013f,.162f),m.cream);
            d=U(d,rcone(q,{0,-.143f,0},{0,0,0},.013f,.034f),i?m.flame:m.cream);
        }
        return d;
    });
    r.bow.half=1.08f; r.bow.depth=.55f; r.bow.recurve=.34f;
    r.bow.sr=.007f; r.arrow.len=.833f; r.arrow.r=.012f;
    kitf::addBowRig(a,r,"hand_l","hand_r","quiver",{0,-.062f,0});
    r.drawPt={0,-.101f,.016f};
    r.stored={rotX(180),{0,.735f,0}};
    a.part("yew","bow",{-.132f,-1.25f,-.507f},{.132f,1.25f,.229f},[=](v3 p){return limb(p,r.bow,m);});
    for(const char* n:{"string_ua","string_ub","string_la","string_lb"})
        a.part(n,n,{-.022f,-.723f,-.022f},{.022f,.033f,.022f},[=](v3 p){
            return D{kitf::stringSeg(p,.684f,r.bow.sr),m.cream};
        }).voxel=.0028f;
    a.part("arrow","arrow",{-.071f,-.04f,-.07f},{.071f,.91f,.07f},[=](v3 p){
        D d{cyl(p-v3(0,.392f,0),.011f,.398f),m.cream};
        d=U(d,crystal(p-v3(0,.758f,0),.033f,.016f,.084f),m.emerald);
        return U(d,rcone(p,{0,.039f,0},{0,.151f,0},.029f,.011f),m.flame);
    });
}

void animate(Asset& a,BowRig r) {
    // Wrist target, aim and draw are interpolated first. The nock and
    // drawing fingers are then solved in the moving bow's own frame.
    ground(a,[&a,r](Pose& p){
        int j=a.boneIndex("hand_l");
        v3 at=p.pos[j], ang=p.rot[j], ctl=p.pos[r.ctl];
        p.pos[j]={};
        v3 dir=rotY(ang.y)*rotX(ang.x)*v3(0,0,1);
        kitf::bowHand(a,p,at,dir,ang.z,{1,-.46f,.38f});
        kitf::drawTo(a,r,p,dir,sat(ctl.x),.722f,{.21f,-1,.27f});
        // Draw hand follows through past the jaw as the shot leaves, then
        // returns smoothly to the next nock. Keep the spare in the quiver.
        float release=smoothstep(.015f,.85f,fabs(ctl.y));
        if(release>0) {
            // IK throughout recovery prevents an elbow flipping through the chest.
            v3 start=jointPos(a,p,"hand_r");
            v3 shoulder=jointPos(a,p,"arm_r");
            v3 end=ctl.y<0 ? shoulder+v3(.27f,-.34f,-.11f) : shoulder+v3(.03f,.136f,.091f);
            ik(a,p,"arm_r","fore_r","hand_r",mix(start,end,release),-1,{.21f,-1,.27f});
            orient(a,p,"hand_r",kitf::basisY(-dir,{0,-1,0}));
        }
        if(fabs(ctl.y)>.038f) kitf::bowCtl(r,p,0,0);
        else kitf::bowCtl(r,p,1,2);
        kitf::solveBow(a,r,p);
        aim(a,p,"silk_r"); aim(a,p,"silk_l");
    });
    auto hold=[&](Pose& p,v3 at,v3 angle,float draw,float loose=0) {
        int j=a.boneIndex("hand_l");
        p.pos[j]=at; p.rot[j]=angle; p.pos[r.ctl]={draw,loose,0};
    };
    auto pose=[&](float t,bool run) {
        Pose p=a.pose(); Sym k{a,p};
        float u=std::sin(2*PI*t),v=std::cos(2*PI*t);
        if(run) {
            k.t("root",.026f*v,-.115f+.032f*std::cos(4*PI*t),0).r("pelvis",0,-9*v,2*u)
             .r("chest",22,14*v).r("head",-19,-7*v)
             .r("silk_r",84+4*u,-24+4*v,13).r("silk_l",67-5*v,-5+6*u,-6);
            step(a,p,t,.124f,.332f,.074f);
            hold(p,{-.462f,1.09f+.047f*v,.35f+.06f*u},{14,-38,57+5*u},0,-.52f);
        } else {
            k.t("root",.012f*u,-.082f+.01f*v,0).r("pelvis",0,24,3)
             .r("chest",6+u,3,-7).r("head",-9,-29+3*u,1)
             .r("silk_r",86+5*u,-49+4*v,22).r("silk_l",56+4*v,-49+5*u,14);
            foot(a,p,-1,{-.201f,.074f,.231f},-8,0,6);
            foot(a,p,1,{.201f,.074f,-.192f},45,0,5);
            hold(p,{-.486f,1.271f+.02f*u,.57f},{4,-57,12+3*u},.37f);
        }
        return p;
    };
    loops(a,16,8,18,pose);
    Pose rest=pose(0,false),pull=rest,loose=rest;
    Sym{a,pull}.t("root",0,-.118f,0).r("pelvis",0,46).r("chest",2,33,-4).r("head",-4,-76,6)
        .r("silk_r",88,-61,18).r("silk_l",69,-22,2);
    hold(pull,{-.178f,1.489f,.738f},{-3,1,17},1);
    loose=pull;
    Sym{a,loose}.r("chest",8,21,-6).r("head",-6,-63,2);
    hold(loose,{-.167f,1.464f,.735f},{1,0,25},0,1);
    a.clip("attack",15,20,false,6).keys={{0,rest},{.34f,pull,.96f},{6.f/14,pull},{.52f,loose,.67f},{.71f,loose},{1,rest,1}};
    Pose coil=rest,rise=pull;
    Sym{a,coil}.t("root",0,-.247f,0).r("chest",21,-4,6).r("head",-5,-12);
    hold(coil,{-.361f,.916f,.422f},{21,-29,71},.15f);
    Sym{a,rise}.t("root",0,-.029f,0).r("chest",-21,17,-6).r("head",-19,-57)
        .r("silk_r",69,-77,29).r("silk_l",51,-44,21);
    hold(rise,{-.219f,1.938f,.391f},{-52,-8,19},1);
    Pose burst=rise;
    hold(burst,{-.251f,1.946f,.363f},{-54,-7,29},0,.71f);
    a.clip("cast",15,18,false,8).keys={{0,rest},{.27f,coil,.62f,1.34f},{8.f/14,rise,.96f},{.68f,burst},{1,rest,1}};
    Pose hurt=rest,knee=rest,down=a.pose();
    Sym{a,hurt}.r("chest",-24,14,6).r("head",-12,-30);
    Sym{a,knee}.r("chest",21,-5).both("thigh",-43,19,9).both("shin",125)
        .r("silk_r",57,-25).r("silk_l",40,-7);
    hold(knee,{-.41f,.774f,.376f},{8,-17,78},0,-1);
    Sym{a,down}.r("chest",62,19,0).r("spine",32).r("head",-6,-38)
        .both("thigh",-79,22,7).both("shin",163).both("foot",6)
        .r("silk_r",93,-36).r("silk_l",82,-6);
    hold(down,{-.459f,.864f,.766f},{12,-58,89},0,-.65f);
    a.clip("death",12,14,false).keys={{0,rest},{.18f,hurt,.64f},{.52f,knee,.71f,1.45f},{.81f,down,1},{1,down}};
}
void build(Asset& a) {
    settings(a,1.82f,36,.0045f); a.worldHeight=80; a.meshErr=.06f; a.aoRadius=.074f;
    Material complexion=skin(rgb(0xffdeae));
    complexion.emit=rgb(0xffc89b); complexion.emitPower=.49f;
    M m{{a.mat(complexion),a.mat(skin(rgb(0xbe4854))),a.mat(flat(rgb(0x35192a))),
        a.mat(cloth(rgb(0x983925))),a.mat(flat(rgb(0xfff2d5))),a.mat(flat(rgb(0x07837e)))},
        fabric(a,0xc5421c,0x942814,0xf77527),fabric(a,0xf76b22,0xca4016,0xffb245),a.mat(cloth(rgb(0x9f361d))),
        fabric(a,0x5eb838,0x268443,0xa4df42),fabric(a,0xa4cf39,0x66af39,0xd8fd56),fabric(a,0x167753,0x234f49,0x48b461),
        fabric(a,0xffe7b2,0xdec489,0xfff7dc),alloy(a,0xf6ac37,0xffed93),a.mat(leather(rgb(0xa75929))),
        a.mat(leather(rgb(0x653732))),a.mat(cloth(rgb(0x503a46))),banner(a),a.mat(glow(rgb(0x7bffd9),1.19f))};
    BowRig r;
    sculpt(a,m,r); animate(a,r);
}
}
FORGE_ASSET("hero0",build);
