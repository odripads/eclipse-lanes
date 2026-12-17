// Mogrul. A broken sun between the two hooked edges of his axe.
#include "kit_quad.h"
namespace {
using namespace quad;
struct M {
    int skin, light, dark, red, rust, hot, hair, tooth, eye, mouth,
        iron, steel, glint, brass, belt, hide, pants, team;
};

D face(v3 p,const M& m) {
    v3 q=mirrorX(p);
    float d=loft(p,{{-.025f,.126f,.119f,.046f},{.09f,.176f,.18f,.023f},
                 {.205f,.163f,.18f},{.297f,.145f,.143f,-.031f},{.353f,.075f,.092f,-.038f}});
    d=smin(d,ellipsoid(q-v3(.117f,.104f,.131f),{.061f,.058f,.056f}),.031f);
    d=smin(d,rbox(p-v3(0,.067f,.171f),{.115f,.056f,.081f},.042f),.025f);
    d=smin(d,hook(q,{.139f,.127f,-.01f},{.214f,.16f,-.066f},{.291f,.218f,-.115f},.065f,.043f),.02f);
    float paint=fabs(q.x-.087f-.24f*(p.y-.18f));
    D r{d,paint<.034f && p.z>.092f?m.red:q.x>.168f?m.dark:m.skin};
    // Heavy undercut brow, ridge of the snout and inset nostrils.
    v3 e=rot(q-v3(.078f,.163f,.173f),{0,26,17});
    r=U(r,ellipsoid(e,{.068f,.04f,.038f}),m.mouth);
    r=U(r,ellipsoid(e-v3(0,.002f,.028f),{.043f,.018f,.016f}),m.eye);
    r=U(r,hook(q,{.015f,.19f,.203f},{.086f,.222f,.185f},{.16f,.238f,.11f},.035f,.046f,.021f),m.light);
    r=SU(r,rcone(p,{0,.194f,.184f},{0,.111f,.237f},.024f,.048f),m.light,.009f);
    r=U(r,ellipsoid(q-v3(.042f,.112f,.232f),{.038f,.026f,.035f}),m.skin);
    r=U(r,ellipsoid(q-v3(.045f,.104f,.263f),{.019f,.012f,.008f}),m.mouth);
    // The cut of the lip follows the line of the jaw.
    r=U(r,rbox(p-v3(0,.02f,.197f),{.133f,.041f,.061f},.033f),m.mouth);
    r=U(r,rbox(p-v3(0,-.023f,.161f),{.135f,.053f,.107f},.046f),m.dark);
    r=U(r,hook(q,{.102f,-.015f,.225f},{.144f,.055f,.278f},{.148f,.191f,.252f},.049f,.034f),m.tooth);
    r=U(r,rcone(q,{.06f,.002f,.252f},{.071f,.052f,.269f},.018f,.004f),m.tooth);
    return U(r,hook(q,{.036f,-.042f,.178f},{.026f,-.104f,.185f},{0,-.183f,.154f},.048f,.039f),m.hair);
}

D crest(v3 p,const M& m) {
    D d=NONE;
    for(int i=0;i<7;i++) {
        float t=i/6.f, z=.111f-.058f*i, y=.282f-.12f*t*t;
        float h=.382f-.24f*t*t;
        v3 q=p; q.x=fabs(q.x)-.012f;
        Tress l=tress(q,{0,y,z},{.022f,y+.174f,z+.062f},{.034f,y+h,z-.016f},{.012f,y+h-.065f,z-.206f},.078f);
        float streak=std::sin(134*l.off.x+79*l.off.z);
        int mat=l.t<.22f?m.hair:streak>.5f || l.t>.72f?m.hot:m.red;
        d=U(d,l.d+.004f*streak,mat);
    }
    return d;
}

D torso(v3 p,const M& m) {
    v3 q=mirrorX(p);
    float d=loft(p,{{-.4f,.247f,.183f},{-.25f,.295f,.202f},{-.12f,.333f,.23f},
        {.139f,.479f,.292f},{.278f,.495f,.257f,-.027f},{.423f,.259f,.193f,-.051f}});
    d=smin(d,ellipsoid(rot(q-v3(.198f,.127f,.191f),{0,0,9}),{.248f,.152f,.147f}),.048f);
    d=smin(d,rcone(p,{0,.285f,0},{0,.451f,.124f},.204f,.156f),.071f);
    float war=fabs(p.x+.134f+.77f*p.y);
    D r{d,war<.064f && p.z>.128f?m.red:war<.081f && p.z>.128f?m.rust:m.skin};
    float band=fabs(.7f*p.x-.71f*p.y-.035f);
    r=U(r,std::max(d-.023f,band-.061f)-.005f,band>.044f?m.hide:m.belt);
    return U(r,jewel(p-v3(.201f,.145f,.363f),.069f,.083f,m.brass,m.iron));
}

// Swept, riveted lames on a pitched deck, capped by a pair of worn tusks.
D shoulder(v3 p,const M& m,bool heavy) {
    float sc=heavy?1.09f:.92f;
    p=p/sc;
    if(!heavy) p.y-=.041f;
    D r=NONE;
    for(int i=0;i<3;i++) {
        float h=p.y+.48f*p.x+.96f*sq(p.z)+.087f*i-.029f;
        float x=p.x-.013f-.041f*i;
        float deck=ellipsoid({x,h-.011f,p.z},{.279f,.168f,.295f});
        float lip=h+.029f+.057f*std::cos(10*p.z);
        int c=lip<.034f?(i==0?m.brass:m.steel):lip<.052f?m.iron:i==0?m.iron:i==1?m.hide:m.belt;
        r=U(r,std::max(deck-.013f*smoothstep(.046f,.031f,lip),-lip)-.004f,c);
    }
    if(heavy) for(float z:{-.122f,.104f}) {
        v3 q=p-v3(.042f,.157f,z);
        r=U(r,cyl(q,.091f,.052f,.012f),m.iron);
        float h=z<0?.28f:.233f;
        r=U(r,hook(q,{0,0,0},{.069f,h*.58f,0},{.148f,h,-.018f},.074f,.049f),m.tooth);
    }
    return scaled(r,sc);
}

D harness(v3 p,const M& m) {
    float x=fabs(p.x);
    float d=loft(p,{{-.146f,.247f,.161f},{-.016f,.318f,.214f},{.155f,.309f,.23f},{.26f,.28f,.2f}});
    float l=fabs(p.y-.098f-.23f*x);
    D r{d-.02f*smoothstep(.106f,.089f,l),l>.105f?m.pants:l>.077f?m.hide:m.belt};
    r=U(r,jewel(p-v3(0,.105f,.248f),.14f,.105f,m.brass,m.iron));
    return U(r,hook(mirrorX(p),{.167f,.145f,.193f},{.178f,.044f,.225f},{.126f,-.053f,.239f},.043f,.029f),m.tooth);
}

D bicep(v3 p,const M& m) {
    float d=loft(p,{{-.461f,.098f,.103f},{-.351f,.122f,.139f},{-.228f,.165f,.175f,.016f},
            {-.102f,.177f,.17f},{.033f,.186f,.18f},{.117f,.122f,.117f}});
    float stripe=fabs(p.y+.224f-.41f*p.x);
    return {d,stripe<.044f || fabs(stripe-.076f)<.011f?m.red:m.skin};
}

D axe(v3 p,const M& m) {
    float y=p.y, x=fabs(p.x), z=fabs(p.z);
    float ring=fabs(y+.28f);
    D r{cyl(p-v3(0,.329f,0),.047f,.736f),y>.252f?m.hide:m.belt};
    r=U(r,cyl(p-v3(0,.221f,0),.065f,.034f,.008f),m.brass);
    r=U(r,cyl(p+v3(0,.307f,0),.074f,.085f,.009f),ring<.025f?m.brass:m.iron);
    r=U(r,crystal(p+v3(0,.411f,0),.067f,.048f,.055f,.124f),m.steel);
    // A swept beard and a hooked upper horn on each edge. Width of the
    // silver grind is measured radially so the tips come to a fine point.
    float v=y-.949f;
    float edge=length(v2(x+.106f,v))-.741f;
    float upper=length(v2(x-.074f,v-.54f))-.409f;
    float lower=length(v2(x-.035f,v+.396f))-.308f;
    float body=std::max({edge,-upper,-lower,-v-.48f,v-.407f,.033f-x});
    float thick=.087f-.071f*x;
    float bevel=z+.4f*edge-.007f;
    int c=edge>-.111f?m.glint:edge>-.132f?m.steel:body>-.029f?m.steel:m.iron;
    r=U(r,std::max({body,z-thick,bevel})-.004f,c);
    float notch=v+.047f-.25f*x;
    float fillet=fabs(notch)-(.067f-.154f*x);
    r=U(r,std::max({fillet,x-.433f,z-thick-.024f})-.004f,fillet>-.019f?m.brass:m.rust);
    r=U(r,hexPrism({p.x,v-.034f,p.z},.108f,.219f),fabs(v-.034f)>.151f?m.brass:m.steel);
    r=U(r,crystal(p-v3(0,1.186f,0),.087f,.032f,.21f),m.steel);
    return U(r,jewel({p.x,v-.031f,z-.124f},.113f,.176f,m.brass,m.red));
}

void sculpt(Asset& a,const M& m) {
    Body b;
    b.hip=1.02f; b.spine=.15f; b.chest=.2f; b.neck=.288f; b.head=.121f;
    b.clavY=.195f; b.shoulder=.424f; b.upper=.416f; b.fore=.397f;
    b.hipX=.183f; b.thigh=.458f; b.shin=.438f;
    humanoid(a,b);
    a.B("head").offset.z=.17f;
    a.part("chest","chest",{-.56f,-.45f,-.38f},{.56f,.658f,.47f},[=](v3 p){return torso(p,m);});
    a.part("belt","pelvis",{-.39f,-.18f,-.29f},{.39f,.31f,.35f},[=](v3 p){return harness(p,m);});
    a.part("face","head",{-.34f,-.217f,-.25f},{.34f,.389f,.358f},[=](v3 p){return face(p,m);});
    a.part("crest","head",{-.153f,.059f,-.556f},{.153f,.671f,.241f},[=](v3 p){return crest(p,m);});
    // The team's colours hang from the back yoke. A short panel clears the belt.
    a.part("colours","chest",{-.491f,-.633f,-.456f},{.491f,.444f,.136f},[=](v3 p){
        float u=.39f-p.y,x=fabs(p.x);
        float h=p.z+.33f-.75f*x*x+.018f*std::cos(p.x*33)+.055f*sq(u)-.68f*std::max(.201f-u,0.f);
        float end=.966f-.53f*x-.061f*fabs(std::sin(19*p.x));
        return D{std::max({fabs(h)-.032f,x-.422f+.079f*u+.9f*std::max(.133f-u,0.f),u-end,-u}),m.team};
    }).team=true;
    a.part("ruff","chest",{-.512f,.048f,-.46f},{.512f,.521f,.254f},[=](v3 p){
        v3 q=mirrorX(p);
        float a=std::atan2(q.x,-p.z);
        float edge=.188f+.059f*std::cos(13*a)-.12f*q.x;
        float r=ellipsoid(p-v3(0,.308f,-.07f),{.472f,.158f,.346f});
        D d{std::max({r,edge-p.y,p.z-.13f}),p.y<edge+.039f?m.hide:m.belt};
        return U(d,hook(q,{.156f,.392f,-.188f},{.211f,.354f,-.289f},{.312f,.226f,-.36f},.083f,.067f),m.hide);
    });
    a.part("insignia","chest",{-.191f,-.27f,-.437f},{.191f,.273f,-.183f},[=](v3 p){
        v3 q=mirrorX(p);
        float arc=hook(q,{.049f,.058f,-.325f},{.113f,.028f,-.354f},{.15f,.149f,-.321f},.042f,.029f);
        D d{arc,m.tooth};
        return U(d,jewel({p.x,p.y-.034f,-p.z-.368f},.071f,.143f,m.brass,m.red));
    });
    drape(a,"apron","pelvis",{0,.078f,.226f},{-14,0,0},{0,-.55f,0},19);
    a.part("apron","apron",{-.239f,-.649f,-.14f},{.239f,.09f,.106f},[=](v3 p){return pennant(p,.607f,.18f,m.hide,m.brass,m.belt);});
    legs(a,b,1.45f,{m.belt,m.pants,m.pants,m.iron,m.steel,m.brass});
    for(int s:{-1,1}) {
        auto x=suffix(s);
        a.bone("pad"+x,"clav"+x,{s*b.shoulder,0,0});
        side(a,"pad",s,{-.36f,-.55f,-.381f},{.518f,.5f,.381f},[=](v3 p){return shoulder(p,m,s<0);});
        side(a,"arm",s,{-.227f,-.495f,-.231f},{.227f,.163f,.231f},[=](v3 p){return bicep(p,m);});
        side(a,"fore",s,{-.195f,-.507f,-.198f},{.195f,.174f,.192f},[=](v3 p){
            return bracer(p,b.fore,.147f,m.dark,m.belt,m.iron,m.brass);
        });
        side(a,"hand",s,{-.182f,-.173f,-.18f},{.184f,.174f,.241f},[=](v3 p){
            D r=grip(p-v3(0,0,.062f),.05f,m.belt,m.light,m.skin);
            r=U(r,ellipsoid(p-v3(.02f,0,.091f),{.081f,.112f,.064f}),m.dark);
            return r;
        });
    }
    // A strip across the top of the weapon shoulder is readable from the front.
    a.part("knot","pad_r",{-.25f,-.17f,-.309f},{.291f,.33f,.309f},[=](v3 p){
        v3 q=p/.92f;
        float h=q.y+.48f*q.x+.96f*sq(q.z)-.081f;
        float seam=fabs(q.x-.038f+.28f*q.z);
        float shell=ellipsoid({q.x-.013f,h-.011f,q.z},{.279f,.168f,.295f});
        return D{std::max({seam-.081f,shell-.024f,.063f-h}),m.team};
    }).team=true;
    a.B("hand_r").rest={90,0,0}; a.bone("axe","hand_r",{0,0,.062f},{0,0,0});
    a.part("axe","axe",{-.675f,-.584f,-.228f},{.675f,1.48f,.228f},[=](v3 p){return axe(p,m);});
}

void animate(Asset& a) {
    ground(a,[&a](Pose& p){
        aim(a,p,"hand_r"); aim(a,p,"hand_l");
        for(int s:{-1,1}) {
            auto x=suffix(s);
            v3 r=p.rot[a.boneIndex("arm"+x)];
            p.rot[a.boneIndex("pad"+x)]={r.x*.22f,0,r.z*.34f};
        }
    });
    auto pose=[&](float t,bool run) {
        Pose p=a.pose(); Sym k{a,p};
        float u=std::sin(2*PI*t),v=std::cos(2*PI*t);
        if(run) {
            k.t("root",.039f*v,-.148f+.052f*std::cos(4*PI*t),0).r("pelvis",0,-11*v,4*u)
             .r("chest",23,19*v,4*u).r("head",-21,-9*v).r("arm_r",4+16*v,-4,39)
             .r("fore_r",-57+14*v).r("hand_r",67-9*v,22,-34).r("arm_l",-6-38*v,0,-29)
             .r("fore_l",-57-18*v).r("hand_l",18+28*v,-19,28).r("apron",-28+7*u);
            step(a,p,t,.24f,.357f,.113f);
        } else {
            k.t("root",.018f*u,-.129f+.017f*v,0).r("pelvis",0,12)
             .r("chest",13+2*u,4,-3).r("head",-13,-17+4*v,3)
             .r("arm_r",-6+4*u,1,38).r("fore_r",-67-4*v).r("hand_r",-12+3*u,6,-39)
             .r("arm_l",-19,-8,-31).r("fore_l",-59+4*u).r("hand_l",16,-13,26);
            foot(a,p,-1,{-.394f,.113f,.228f},-22,0,16);
            foot(a,p,1,{.364f,.113f,-.243f},39,0,14);
        }
        return p;
    };
    loops(a,16,8,14,pose);
    Pose rest=pose(0,false);
    Pose wind=rest, hit=rest, follow=rest;
    Sym{a,wind}.t("root",.096f,-.188f,-.08f).r("chest",-12,22,-12).r("head",6,-33)
        .r("arm_r",-96,15,57).r("fore_r",-64).r("hand_r",-34,31,-26)
        .r("arm_l",-58,0,-36).r("fore_l",-34);
    Sym{a,hit}.t("root",-.062f,-.235f,.146f).r("chest",31,-35,11).r("head",-27,24)
        .r("arm_r",-102,-9,11).r("fore_r",-17).r("hand_r",87,-15,-2)
        .r("arm_l",25,0,-53).r("fore_l",-36);
    follow=hit;
    Sym{a,follow}.r("chest",36,-45,12).r("arm_r",-92,-19,13).r("hand_r",102,-37,1);
    a.clip("attack",15,20,false,7).keys={{0,rest},{.291f,wind,.79f,1.9f},{.5f,hit},{.63f,follow,.81f},{1,rest,1}};
    Pose brace=rest,roar=rest;
    Sym{a,brace}.t("root",0,-.28f,0).r("chest",29,0).r("head",5).r("arm_l",-38,-7,-16)
        .r("fore_l",-109).r("hand_r",62,11,-24);
    Sym{a,roar}.t("root",0,-.067f,.016f).r("chest",-12,-18).r("head",-24,6)
        .r("arm_r",-37,0,80).r("fore_r",-62).r("hand_r",-7,0,-34)
        .r("arm_l",-50,0,-82).r("fore_l",-58).r("hand_l",-23,15,27);
    roar.glow=3;
    a.clip("cast",15,20,false,7).keys={{0,rest},{.31f,brace,.7f,1.48f},{.5f,roar,1},{.68f,roar},{1,rest,1}};
    Pose stagger=rest,fall=rest,down=a.pose();
    Sym{a,stagger}.r("chest",-24,2,-9).r("head",-21).r("hand_r",41,13,-34);
    Sym{a,fall}.r("chest",27,-18,8).both("thigh",-41,17,9).both("shin",121)
        .both("foot",13).r("hand_r",86,38,-37).r("apron",-54);
    Sym{a,down}.r("spine",51).r("chest",47,-4,7).r("head",-7,68)
        .both("thigh",-83,18,8).both("shin",163).both("foot",-7)
        .both("arm",0,0,71).both("fore",-19).r("hand_r",91,38,-12).r("hand_l",81,-41)
        .r("apron",-77);
    down.glow=.01f;
    a.clip("death",12,14,false).keys={{0,rest},{.18f,stagger,.63f},{.49f,fall,.4f,1.68f},{.82f,down,1},{1,down}};
}
void build(Asset& a) {
    settings(a,2.42f,31,.0064f); a.worldHeight=100; a.triBudget=13750; a.meshErr=.055f;
    M m{fabric(a,0x9eae55,0x73753e,0xcecf75),a.mat(skin(rgb(0xd1d275))),a.mat(skin(rgb(0x788645))),
        fabric(a,0xd83019,0xae2014,0xf2552d),fabric(a,0x952c19,0x792323,0xce5225),
        fabric(a,0xff4221,0xd81411,0xff742d),a.mat(cloth(rgb(0x92172b))),alloy(a,0xffe3a1,0xffffeb),
        a.mat(glow(rgb(0xff8b1c),2)),a.mat(flat(rgb(0x391626))),
        alloy(a,0x536482,0x94acc6),alloy(a,0x9aacc4,0xe2efff),alloy(a,0xcde1ff,0xffffff),
        alloy(a,0xe7953f,0xffe782),a.mat(leather(rgb(0x773d26))),a.mat(leather(rgb(0xb36534))),
        a.mat(cloth(rgb(0x4a3849))),banner(a)};
    sculpt(a,m); animate(a);
}
}
FORGE_ASSET("hero7",build);
