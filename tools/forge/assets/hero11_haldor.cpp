// Tresdar, standard of the Red Legion. Bronze cheek guards and a transverse
// horsehair crest frame the veteran's face. Both wrists follow the polearm.
#include "kit_roster.h"
using namespace kitr;

namespace {
struct Mats {
    int ivory, bronze, gold, red, wine, hide, umber, steel, salt, iron, team, fire;
    Face face;
};

D helm(v3 p,const Mats& m) {
    v3 q=mirrorX(p);
    D r=portrait(p*v3(.88f,1,.91f),m.face,.33f);
    // Split salt-and-pepper beard and a heavy swept moustache.
    float beard=ellipsoid(p-v3(0,-.025f,.06f),{.122f,.096f,.106f});
    beard=std::max(beard,p.y+.031f-.64f*q.x);
    beard=smin(beard,rcone(q,{.086f,.065f,.069f},{.062f,-.067f,.086f},.039f,.051f),.018f);
    r=U(r,beard,p.y<-.065f?m.salt:m.iron);
    r=U(r,rcone(q,{.015f,.007f,.149f},{.081f,-.042f,.127f},.022f,.017f),m.salt);
    v3 b=p-v3(0,.097f,-.018f);
    float helmet=ellipsoid(b,{.169f,.162f,.179f});
    if(p.z<0 && std::fabs(p.x)<.025f) helmet-=.005f;
    float line=p.y-.114f-.36f*q.x;
    helmet=std::max(helmet,std::min(line*-1.f,p.z-.026f));
    r=U(r,helmet,line<.033f && p.z>.02f?m.gold:(p.z<-.04f && q.x<.029f)?m.bronze:m.ivory);
    v3 h{q.x,p.y,p.z+2.28f*q.x*q.x};
    static const v2 guard[]={{.099f,.069f},{.142f,.149f},{.174f,.088f},{.154f,-.073f},{.09f,-.111f},{.106f,-.014f}};
    float d=poly2({h.x,h.y},guard,6);
    r=U(r,extrude(d,h.z-.133f,.036f)-.006f,d>-.015f?m.gold:m.bronze);
    r=U(r,ellipsoid(q-v3(.151f,.099f,.043f),{.047f,.063f,.049f}),m.gold);
    r=U(r,rcone(q,{.01f,.134f,.162f},{.148f,.173f,.061f},.028f,.018f),m.bronze);
    r=U(r,octa((p-v3(0,.16f,.165f))*v3(1.52f,.95f,2),.068f),m.gold);
    // Quarter-circle comb, raked back at the tips with a gilt socket.
    float a=std::atan2(q.x,p.y-.047f);
    float rad=length(v2(p.x,p.y-.047f));
    float z=p.z+.034f+.16f*(rad-.21f);
    float comb=std::max(std::fabs(rad-.225f)-.024f,a-1.02f);
    r=U(r,extrude(comb,z,.054f)-.007f,rad>.23f?m.gold:m.bronze);
    float fan=std::max(rad-.426f+.009f*std::cos(a*39),.236f-rad);
    fan=std::max(fan,(a-1.027f)*.33f);
    fan=extrude(fan,z,.058f+.052f*(rad-.26f)+.007f*std::cos(a*39))-.006f;
    return U(r,fan,rad<.285f || std::cos(a*39)<-.68f?m.wine:m.red);
}

D cuirass(v3 p,const Mats& m) {
    v3 q=mirrorX(p);
    float d=rcone({p.x*.72f,p.y,p.z},{0,-.034f,0},{0,.132f,0},.157f,.191f);
    d=smin(d,ellipsoid(q-v3(.136f,.11f,.075f),{.176f,.142f,.136f}),.033f);
    d=smin(d,ellipsoid(p-v3(0,.176f,0),{.369f,.114f,.158f}),.029f);
    float v=p.y-.56f*q.x;
    int mat=v<-.143f?m.umber:v<-.108f?m.bronze:v<-.088f?m.gold:m.ivory;
    if(p.z>0 && std::fabs(v-.011f)<.018f) mat=m.gold;
    if(p.z>0 && std::fabs(v+.026f)<.018f) mat=m.bronze;
    D r{d,mat};
    r=U(r,ellipsoid(p-v3(0,.24f,0),{.292f,.093f,.225f}),m.red);
    r=U(r,ellipsoid(p-v3(.183f,.221f,.149f),{.079f,.074f,.062f}),m.bronze);
    return U(r,octa((p-v3(.183f,.221f,.213f))*v3(1,1,1.55f),.051f),m.fire);
}

D kilt(v3 p,const Mats& m) {
    v3 q{p.x,p.y,p.z*1.2f};
    float t=sat((.07f-p.y)/.346f);
    float a=std::atan2(p.x,p.z);
    float r=length(v2(q.x,q.z));
    float f=std::cos(14*a);
    float hem=p.y+.255f+.024f*f*smoothstep(.06f,.19f,r);
    float d=std::max(r-.214f-.148f*t-.014f*f*t,std::max(.005f-hem,p.y-.126f));
    D out{.81f*d,f<-.73f?m.wine:hem<.043f?m.gold:std::cos(7*a)>0?m.umber:m.bronze};
    out=U(out,cyl(q-v3(0,.063f,0),.236f,.061f,.009f),std::fabs(p.y-.063f)>.043f?m.gold:m.hide);
    v3 k=p-v3(0,0,.211f-.29f*p.y-.83f*p.x*p.x);
    float end=k.y+.407f-.82f*std::fabs(k.x);
    float edge=std::min(.117f-std::fabs(k.x),end);
    out=U(out,extrude(std::max(-edge,k.y-.059f),k.z,.019f)-.005f,edge<.021f?m.gold:m.red);
    out=U(out,cyl(rot(p-v3(0,.057f,.231f),{90,0,0}),.09f,.025f,.009f),m.gold);
    return U(out,octa((p-v3(0,.057f,.261f))*v3(1,1,1.75f),.067f),m.bronze);
}

// The shield-like pauldron has a concentric boss, a scalloped bronze
// rim and a sunburst in ivory. Its pivot stays on the clavicle.
D pauldron(v3 p,const Mats& m) {
    v3 q=rot(p-v3(.038f,.026f,0),{22,0,-43});
    float r=length(v2(q.x,q.z));
    float a=std::atan2(q.z,q.x);
    float h=q.y-.14f+1.72f*r*r;
    float dome=std::max(r-.253f,std::max(h-.033f,-q.y-.053f));
    D out{dome-.012f,r>.209f?m.gold:r>.181f?m.bronze:r<.115f+.05f*std::cos(8*a)?m.gold:m.ivory};
    out=U(out,torus(q-v3(0,.107f,0),.207f,.017f),m.gold);
    out=U(out,ellipsoid(q-v3(0,.176f,0),{.094f,.059f,.094f}),m.bronze);
    out=U(out,hexPrism(q-v3(0,.227f,0),.044f,.014f),m.gold);
    return U(out,ellipsoid(q-v3(0,-.062f,0),{.228f,.089f,.231f}),m.bronze);
}

D fist(v3 p,const Mats& m) {
    D r{ellipsoid(p-v3(0,0,.043f),{.096f,.109f,.093f}),m.hide};
    for(int i=-1;i<=1;++i) {
        v3 q=p-v3(0,.055f*i,.102f);
        q.y*=1.34f;
        r=U(r,rcone(q,{.049f,0,0},{-.043f,0,.015f},.045f,.04f),i==0?m.bronze:m.umber);
    }
    return U(r,rcone(p,{-.057f,.058f,.03f},{-.078f,-.01f,.105f},.045f,.034f),m.umber);
}

D glaive(v3 p,const Mats& m) {
    p=rotY(32)*p;
    float y=p.y;
    D r{cyl(p-v3(0,.015f,0),.035f,.896f),m.umber};
    if(std::fabs(y)<.456f)r.m=std::cos(56*y)>.61f?m.bronze:m.hide;
    for(float h:{-.797f,-.491f,.49f,.715f,.82f}) {
        r=U(r,ccone(p-v3(0,h,0),.039f,.048f,.061f)-.004f,m.gold);
    }
    r=U(r,crystal(rot(p-v3(0,-.851f,0),{180,0,0}),.057f,.036f,.128f),m.bronze);
    // Forged hooked blade with a wide polished cutting bevel, flame
    // fuller, and rear spur continuous with the socket.
    static const v2 outline[]={{.037f,.79f},{-.099f,.839f},{-.154f,.971f},{-.212f,1.24f},
        {-.199f,1.387f},{-.159f,1.518f},{-.019f,1.703f},{-.021f,1.525f},
        {.022f,1.346f},{.096f,1.193f},{.158f,1.171f},{.092f,1.087f},{.097f,.993f},{.161f,.936f},{.083f,.93f}};
    float d=poly2({p.x*.802f,p.y},outline,15);
    float thick=.018f+.033f*sat(-d/.108f);
    int mat=p.x>.064f?m.gold:d>-.052f?m.ivory:d>-.068f?m.steel:m.iron;
    if(std::fabs(p.x+.067f+.043f*std::sin((p.y-1)*6))<.013f && y<1.454f)mat=m.fire;
    r=U(r,extrude(d,p.z,thick)-.004f,mat);
    r=U(r,rcone(p,{0,.78f,0},{-.046f,.979f,0},.069f,.034f),m.bronze);
    return U(r,octa((p-v3(0,.947f,0))*v3(1,.67f,1),.093f),m.gold);
}

D banner(v3 p,const Mats& m,bool lining) {
    float t=sat((.77f-p.y)/.909f);
    float x=p.x-.221f-.115f*t*t;
    float z=p.z+.26f*t*t+.041f*std::sin(21*x+4*t)*smoothstep(0,.25f,t);
    if(!lining) {
        D r{capsule(p,{0,-.21f,0},{0,.827f,0},.028f),m.umber};
        r=U(r,capsule(p,{-.103f,.766f,0},{.403f,.766f,0},.023f),m.gold);
        r=U(r,crystal(p-v3(0,.809f,0),.053f,.062f,.103f),m.gold);
        r=U(r,sphere(p-v3(.407f,.765f,0),.041f),m.bronze);
        float diamond=std::fabs(x)+.63f*std::fabs(p.y-.442f);
        float rune=std::min(std::fabs(diamond-.122f)-.014f,diamond-.058f);
        float edge=std::min(.199f-std::fabs(x),p.y+.137f-.242f*(1-sat(std::fabs(x)*5)));
        float border=std::max(std::fabs(edge-.012f)-.012f,p.y-.766f);
        return U(r,extrude(std::min(rune,border),z,.034f)-.002f,diamond<.067f?m.ivory:m.gold);
    }
    float cut=-.137f+.242f*(1-sat(std::fabs(x)*5));
    return {extrude(std::max(std::fabs(x)-.199f,std::max(cut-p.y,p.y-.771f)),z,.022f)-.005f,m.team};
}

void build(Asset& a) {
    setup(a,2.31f,39,115,84);
    Mats m;
    m.ivory=enamel(a,0xffecc5,0xfffef2,.22f);
    m.bronze=enamel(a,0xba6531,0xffc468,.55f);
    m.gold=enamel(a,0xfab75a,0xffec99,.56f);
    Material scarlet=cloth(rgb(0xe12126),rgb(0x9d1028));
    scarlet.top=rgb(0xff5838); scarlet.topAmt=.37f; scarlet.edge=.26f;
    m.red=a.mat(scarlet);
    m.wine=a.mat(cloth(rgb(0x962133),rgb(0x630e22)));
    m.hide=a.mat(leather(rgb(0x502f32)));
    m.umber=a.mat(leather(rgb(0x874527)));
    m.steel=enamel(a,0xadc4d5,0xe6f6ff,.65f);
    m.salt=a.mat(cloth(rgb(0xb9a99e)));
    m.iron=enamel(a,0x4d4852,0x9a9195);
    m.team=dye(a);
    m.fire=a.mat(glow(rgb(0xff8124),1.2f,.28f));
    m.face={a.mat(skin(rgb(0xc67e53),rgb(0x994629))),a.mat(flat(rgb(0x321926))),
            a.mat(flat(rgb(0x53202b))),m.fire};

    Body b;
    b.hip=.953f; b.spine=.134f; b.chest=.189f; b.neck=.241f; b.head=.115f;
    b.clavX=.11f; b.clavY=.181f; b.shoulder=.214f; b.upper=.354f; b.fore=.327f;
    b.hipX=.144f; b.thigh=.441f; b.shin=.44f;
    humanoid(a,b);
    a.bone("pad_l","clav_l",{-.214f,0,0});
    a.bone("glaive","chest",{0,-.08f,.45f},{0,0,-90});
    a.bone("standard","chest",{-.142f,.026f,-.161f},{-16,0,10});
    trunk(a,b,m.umber,m.gold,m.face.flesh,.194f);
    a.part("pteruges","pelvis",{-.436f,-.46f,-.398f},{.436f,.16f,.422f},[=](v3 p){return kilt(p,m);});
    a.part("cuirass","chest",{-.42f,-.24f,-.26f},{.42f,.363f,.268f},[=](v3 p){return cuirass(p,m);});
    a.part("helmet","head",{-.418f,-.17f,-.241f},{.418f,.53f,.242f},[=](v3 p){return helm(p,m);}).voxel=.0037f;
    a.part("sun","pad_l",{-.382f,-.38f,-.33f},{.27f,.37f,.33f},[=](v3 p){return pauldron({-p.x,p.y,p.z},m);});
    a.part("polearm","glaive",{-.315f,-1.08f,-.26f},{.242f,1.764f,.223f},[=](v3 p){return glaive(p,m);});
    a.part("finial","standard",{-.65f,-.287f,-.398f},{.18f,1.022f,.108f},[=](v3 p){return banner({-p.x,p.y,p.z},m,false);});
    a.part("pennon","standard",{-.62f,-.226f,-.399f},{.1f,.877f,.132f},[=](v3 p){return banner({-p.x,p.y,p.z},m,true);}).team=true;
    a.part("mantle","chest",{.045f,-.021f,-.345f},{.593f,.447f,.282f},[=](v3 p) {
        v3 q=rot(p-v3(.316f,.195f,-.031f),{0,0,-21});
        float fold=.013f*std::sin(35*p.x+10*p.z);
        float cap=ellipsoid(q,{.223f,.174f,.244f});
        return D{std::max(cap-fold,.123f-p.y-.23f*p.z+.046f*std::cos(p.x*31)),m.team};
    }).team=true;
    for(int s:{-1,1}) {
        pairPart(a,s,"arm",{-.215f,-.5f,-.202f},{.238f,.207f,.203f},[=](v3 p){
            float d=rcone(p,{0,0,0},{0,-b.upper,0},.127f,.085f);
            d=smin(d,ellipsoid(p-v3(.013f,-.166f,.019f),{.125f,.158f,.134f}),.048f);
            D r{d,m.face.flesh};
            r=U(r,cyl(p-v3(0,-.219f,0),.132f,.053f,.014f),p.y>-.19f?m.gold:m.hide);
            return U(r,ellipsoid(p-v3(.005f,.012f,0),{.164f,.142f,.172f}),p.y<-.031f?m.gold:p.y<.023f?m.bronze:m.red);
        });
        pairPart(a,s,"fore",{-.18f,-.445f,-.18f},{.18f,.152f,.18f},[=](v3 p){
            D r{rcone(p,{0,0,0},{0,-b.fore,0},.104f,.077f),m.hide};
            v3 q=p-v3(0,-.162f,0);
            q.y-=.23f*p.x;
            float band=std::fabs(q.y);
            r=U(r,ccone(q,.119f,.089f,.138f)-.011f,band>.095f?m.gold:band<.028f?m.ivory:m.bronze);
            return U(r,ellipsoid(p-v3(.072f,-.064f,-.006f),{.081f,.103f,.087f}),m.ivory);
        });
        pairPart(a,s,"hand",{-.149f,-.155f,-.104f},{.149f,.155f,.198f},[=](v3 p){return fist(p,m);});
        pairPart(a,s,"thigh",{-.188f,-.579f,-.19f},{.19f,.166f,.194f},[=](v3 p){
            float d=rcone(p,{0,-.016f,0},{0,-b.thigh,0},.146f,.099f);
            d=smin(d,ellipsoid(p-v3(.008f,-.178f,.022f),{.141f,.191f,.142f}),.018f);
            return D{d,p.y<-.288f?m.face.flesh:p.y>-.224f?m.wine:m.hide};
        });
        pairPart(a,s,"shin",{-.179f,-.56f,-.194f},{.18f,.197f,.236f},[=](v3 p){
            float d=rcone(p,{0,0,0},{0,-b.shin,0},.109f,.077f);
            d=smin(d,ellipsoid(p-v3(0,-.137f,-.031f),{.113f,.166f,.119f}),.027f);
            D r{d,m.hide};
            v3 q=p-v3(0,-.213f,.02f);
            float v=q.y-.55f*std::fabs(q.x);
            r=U(r,ccone(q,.161f,.09f,.137f)-.007f,v<-.144f||v>.077f?m.gold:std::fabs(p.x)<.021f?m.umber:m.bronze);
            return U(r,ellipsoid(p-v3(0,-.006f,.099f),{.132f,.164f,.105f}),p.y<-.064f || std::fabs(p.x)>.09f?m.gold:m.ivory);
        });
        pairPart(a,s,"foot",{-.144f,-.118f,-.2f},{.152f,.164f,.35f},[=](v3 p){
            return bootForm(p*v3(.782f,1,.862f),m.hide,m.umber,m.gold);
        });
    }

    // The shaft is animated in chest space. Solve *after* interpolation,
    // with the elbows out and down, to keep both grips through the arc.
    auto grip=[&a](Pose& p) {
        Xf w=fk(a,p,a.boneIndex("glaive"));
        m3 chest=fk(a,p,a.boneIndex("chest")).r;
        for(int s:{-1,1}) {
            std::string x=s>0?"_r":"_l";
            v3 target=w({0,s*.326f,-.071f});
            ik(a,p,"arm"+x,"fore"+x,"hand"+x,target,-1,chest*v3(1,s*.58f,s*.31f));
            orient(a,p,"hand"+x,w.r);
        }
    };
    a.rig=grip;
    auto stand=[&](float sink,float breath) {
        Pose p=a.pose();
        Sym s{a,p};
        s.t("root",0,-.033f-sink,0).r("pelvis",2,-5).r("spine",4+breath,0,4).r("chest",2-2*breath,11,-3);
        s.r("head",-11+breath,-11,-4).r("glaive",9,12,24+breath*2).r("standard",-22+breath*3,-11,15);
        foot(a,p,1,{.249f,GY,.177f},11,0,5);
        foot(a,p,-1,{-.257f,GY,-.174f},-15,0,7);
        return p;
    };
    Pose rest=stand(0,0);
    a.clip("idle",12,8,true).keys={{0,rest},{.5f,stand(.015f,1)}};
    runClip(a,4.2f,3,[&](Pose& p,float t,float sw){
        Sym{a,p}.r("head",-21,-6*sw).r("glaive",-5,12*sw,24+sw*6).t("glaive",0,.028f,.012f)
                .r("standard",-25+4*std::sin(t*4*PI),8*sw,5+8*sw);
    });
    // The long sabatons roll onto their toes during push-off.
    land(a,a.clips.back());
    Pose wind=stand(.051f,0),cut=stand(.097f,0),trail=stand(.061f,0);
    Sym{a,wind}.r("chest",-7,44).r("head",1,-26).r("glaive",-21,18,12).t("glaive",0,.089f,-.048f);
    Sym{a,cut}.r("chest",8,-39).r("head",-12,34).r("glaive",-8,-28,9).t("glaive",0,.127f,-.022f);
    Sym{a,trail}.r("chest",6,-74).r("head",-10,44).r("glaive",-11,-31,-13).t("glaive",0,.018f,-.041f);
    a.clip("attack",13,16,false,6).keys={{0,rest},{3.5f/12,wind,.48f,1.36f},{.5f,cut,0,.75f},{8.5f/12,trail,.69f},{1,rest,1}};
    Pose coil=stand(.087f,0),lift=stand(-.035f,0),hold;
    Sym{a,coil}.r("chest",14,7).r("head",4,-3).r("glaive",6,6,4).t("glaive",0,-.054f,-.059f);
    Sym{a,lift}.r("chest",-11,9).r("head",-18,9).r("glaive",-5,3,19).t("glaive",0,.539f,.019f).r("standard",-12,-16,-1);
    hold=lift;
    Sym{a,hold}.r("glaive",6,3,16).t("glaive",0,.51f,.032f);
    a.clip("cast",16,16,false,8).keys={{0,rest},{5.f/15,coil,.48f,1.4f},{8.f/15,lift,0,.7f},{11.f/15,hold,.58f},{1,rest,1}};
    Pose hit=stand(.04f,0),kneel=a.pose(),down=a.pose();
    Sym{a,hit}.r("chest",-13,-13).r("head",-26).r("glaive",6,9,14);
    Sym{a,kneel}.t("root",0,-.39f,0).r("pelvis",13).r("spine",14).r("chest",10).r("head",17)
        .r("glaive",2,3,7).both("thigh",1,8,4).both("shin",72);
    Sym{a,down}.t("root",0,0,-.72f).r("pelvis",78).r("spine",4).r("chest",8).r("head",7,-49)
        .both("thigh",-7,6,4).both("shin",39).both("foot",-25).r("glaive",0,0,0)
        .t("glaive",0,-.069f,-.185f).r("standard",4,0,0);
    a.clip("death",14,13,false).keys={{0,rest},{2.f/13,hit,.54f},{5.f/13,kneel,.36f,1.4f},{10.f/13,down,.77f},{1,down,1}};
    land(a,a.clips.back());
    auto& death=a.clips.back();
    auto floor=death.fx;
    death.fx=[=](float t,Pose& p) { grip(p); floor(t,p); };
}
} // namespace
FORGE_ASSET("hero11",build);
