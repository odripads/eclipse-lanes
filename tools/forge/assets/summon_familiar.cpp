// The stone gargoyle answers Vespera's call. Each wing folds at the root,
// elbow and carpus. Long, raised stone digits hold up a scalloped web.
#include "kit_grave.h"

namespace {
using namespace kit;
using namespace grave;

struct Stone {
    int shale, plain, chalk, basalt, dark, fang, eye, rune, stain, web, vein, team;
};

int rock(Asset& a, int base, int light) {
    Material m = stone(rgb(base),rgb(light));
    m.top=rgb(light);
    m.topAmt=.52f;
    m.edge=.28f;
    m.grain=.075f;
    return a.mat(m);
}

// Angular inlay cut into the deltoid and forearm.
D seal(D d, v2 p, const Stone& m) {
    float mark = std::fabs(kite(p,.055f,.079f));
    mark = std::min(mark,segment2(p,{.027f,.038f},{.083f,.07f}));
    mark = std::min(mark,segment2(p,{-.027f,-.038f},{-.083f,-.07f}));
    if(mark<.024f) d.m=m.stain;
    if(mark<.0115f) d.m=m.rune;
    d.d+=std::max(.0f,.011f-mark)*.53f;
    return d;
}

D gargoyle(v3 p, const Stone& m) {
    v3 q=mirrorX(p);
    float skull=ellipsoid(p-v3(0,.026f,-.02f),{.158f,.154f,.156f});
    float cheek=rcone(q,{.079f,-.028f,.074f},{.183f,.013f,.003f},.067f,.021f);
    D d{smin(skull,cheek,.022f),m.plain};
    float horn=hook(q,{.097f,.084f,-.038f},{.185f,.194f,-.075f},{.18f,.342f,.018f},.074f,.049f,.007f);
    d=SU(d,horn,p.y>.214f ? m.chalk : m.shale,.025f);
    float ear=hook(q,{.125f,.02f,0},{.239f,.064f,-.04f},{.336f,.149f,-.084f},.057f,.06f);
    d=SU(d,ear,m.shale,.016f);
    d=Carve(d,ellipsoid(rot(q-v3(.241f,.068f,.001f),{0,34,25}),{.085f,.033f,.032f}),m.stain);
    // V-shaped brow over luminous slits. The muzzle and jaw surround a deep dark snarl.
    float brow=hook(q,{.016f,.054f,.125f},{.109f,.103f,.102f},{.158f,.147f,.054f},.039f,.042f,.009f);
    d=SU(d,brow,m.chalk,.016f);
    v3 e=rot(q-v3(.067f,.025f,.13f),{0,22,24});
    d=Carve(d,ellipsoid(e,{.066f,.043f,.038f}),m.dark);
    d=U(d,ellipsoid(e,{.043f,.018f,.025f}),m.eye);
    float nose=hook(p,{0,.06f,.127f},{0,-.016f,.181f},{0,-.043f,.192f},.034f,.046f,.032f);
    d=U(d,nose,m.shale);
    float lip=ellipsoid(q-v3(.043f,-.048f,.143f),{.056f,.042f,.06f});
    d=SU(d,lip,m.plain,.011f);
    d=Carve(d,sphere(q-v3(.034f,-.034f,.203f),.016f),m.dark);
    float chin=rcone(p,{0,-.135f,.107f},{0,-.193f,.093f},.071f,.034f);
    float jaw=hook(q,{.098f,-.04f,.048f},{.085f,-.125f,.075f},{.017f,-.153f,.149f},.05f,.038f,.037f);
    d=SU(d,std::min(jaw,chin),m.shale,.016f);
    float mouth=ellipsoid(p-v3(0,-.106f,.135f),{.089f,.059f,.061f});
    d=U(d,mouth,m.dark);
    float fang=rcone(q,{.058f,-.059f,.184f},{.052f,-.151f,.202f},.024f,.006f);
    float tusk=rcone(q,{.082f,-.14f,.15f},{.109f,-.046f,.181f},.024f,.005f);
    d=U(d,std::min(fang,tusk),m.fang);
    return U(d,rcone(q,{.021f,-.148f,.17f},{.025f,-.112f,.205f},.016f,.004f),m.fang);
}

D torso(v3 p, const Stone& m) {
    v3 q=mirrorX(p);
    float chest=ellipsoid(p-v3(0,.061f,-.016f),{.247f,.212f,.182f});
    float hump=rcone(p,{0,-.052f,-.045f},{0,.107f,.039f},.164f,.177f);
    float traps=rcone(q,{.209f,.087f,0},{.045f,.196f,.111f},.118f,.132f);
    float neck=rcone(p,{0,.128f,.036f},{0,.185f,.25f},.145f,.117f);
    float muscle=smin(smin(chest,hump,.044f),smin(traps,neck,.043f),.043f);
    D d{muscle,m.plain};
    float pec=ellipsoid(rot(q-v3(.123f,.07f,.117f),{0,4,16}),{.129f,.094f,.087f});
    d=SU(d,pec,m.chalk,.023f);
    for(int i=0; i<2; ++i) {
        float rib=ellipsoid(rot(q-v3(.082f,-.051f-i*.067f,.105f-i*.018f),{0,0,20}),{.091f,.052f,.07f});
        d=SU(d,rib,m.plain,.017f);
    }
    float line=std::fabs(p.y+.085f-.55f*q.x);
    if(p.z>.132f && line<.012f) d.m=m.shale;
    return d;
}

D shoulder(v3 p, const Stone& m) {
    float muscle=rcone(p,{0,0,0},{0,-.274f,0},.119f,.077f);
    float delt=ellipsoid(p-v3(.025f,.002f,0),{.14f,.138f,.135f});
    float bicep=ellipsoid(p-v3(-.003f,-.15f,.034f),{.098f,.132f,.074f});
    D d{smin(smin(muscle,delt,.031f),bicep,.023f),m.plain};
    float spur=hook(p,{.062f,.071f,-.041f},{.114f,.119f,-.063f},{.147f,.191f,-.089f},.064f,.039f);
    d=SU(d,spur,m.chalk,.015f);
    v3 a=rot(p-v3(.024f,0,0),{-31,33,-29});
    if(a.z>.06f) d=seal(d,{a.x,a.y},m);
    return d;
}

D forearm(v3 p, const Stone& m) {
    float bone=rcone(p,{0,0,0},{0,-.22f,0},.083f,.059f);
    float extensor=ellipsoid(rot(p-v3(.015f,-.076f,0),{0,0,-9}),{.09f,.145f,.096f});
    D d{smin(bone,extensor,.017f),m.shale};
    d=SU(d,rcone(p,{.05f,-.064f,-.02f},{.126f,.084f,-.102f},.063f,.005f),m.plain,.009f);
    v3 q=rot(p-v3(.01f,-.09f,0),{0,36,0});
    if(q.z>0) d=seal(d,{q.x,q.y},m);
    return d;
}

D talons(v3 p, const Stone& m) {
    D d{ellipsoid(p-v3(0,-.055f,0),{.093f,.099f,.061f}),m.plain};
    for(int i=-1; i<=1; ++i) {
        v3 a{i*.048f,-.09f,.014f};
        v3 k{i*.075f,-.178f+.016f*std::abs(i),.065f};
        v3 tip{i*.056f,-.22f+.015f*std::abs(i),.149f};
        d=SU(d,rcone(p,a,k,.036f,.023f),m.plain,.013f);
        d=U(d,rcone(p,k,tip,.027f,.005f),m.basalt);
    }
    return U(d,hook(p,{-.055f,-.016f,.01f},{-.109f,-.058f,.083f},{-.07f,-.105f,.158f},.036f,.028f),m.shale);
}

D foot(v3 p, const Stone& m) {
    D d{rcone(p,{0,0,-.028f},{0,-.019f,.071f},.079f,.074f),m.shale};
    for(int i=-1; i<=1; ++i) {
        v3 k{i*.06f,-.031f,.133f-.026f*std::abs(i)};
        v3 tip{i*.093f,-.087f,k.z+.083f};
        d=SU(d,rcone(p,{.043f*i,-.017f,.043f},k,.038f,.034f),m.plain,.011f);
        d=U(d,rcone(p,k,tip,.036f,.005f),m.basalt);
    }
    return Inter(d,-p.y-.074f);
}

// The two inner panels overlap under the leading edge as the wing closes.
// The outer panel fans from the carpus, with four vaulted bays between digits.
D sail(v3 p, int section, const Stone& m) {
    float x=p.x;
    float span=section==0 ? .258f : .301f;
    float rise=section==0 ? .16f : .19f;
    float t=sat(x/span);
    float h=rise*t;
    float sag=.097f*std::sin(PI*t);
    float bottom=section==0 ? -.254f-.105f*t : -.515f+.019f*t;
    float y=p.y-h;
    float z=p.z+.043f*std::sin(PI*t);
    float edge=std::max({-x-.055f,x-span-.053f,p.y-h,bottom+sag-p.y});
    D d{extrude(edge,z,.021f)*.72f,p.y<bottom+sag+.037f ? m.vein : m.web};
    float rail=rcone(p,{0,0,0},{span,rise,0},.058f,.05f);
    d=SU(d,rail,m.plain,.017f);
    float rib=rcone(p,{0,0,0},{-.018f,bottom,0},.039f,.014f);
    d=U(d,rib,m.vein);
    if(section==0) d=U(d,hook(p,{span,rise,0},{span-.03f,rise+.088f,0},{span-.117f,rise+.13f,0},.036f,.023f),m.chalk);
    if(y>-.011f && d.m==m.plain) d.m=m.chalk;
    return d;
}

D fan(v3 p, const Stone& m) {
    float x=p.x;
    float u=sat(x/.836f);
    float top=.075f*std::sin(PI*u) - .33f*u*u;
    float scallop=.168f*std::fabs(std::sin(4*PI*u));
    float low=-.711f+.381f*u*u + scallop*(1-.53f*u*u);
    float edge=std::max({-x-.065f,x-.836f,p.y-top,low-p.y});
    float z=p.z+.075f*std::sin(PI*u)*sat(-p.y/.4f);
    float web=extrude(edge,z,.021f);
    D d{web,p.y<low+.034f ? m.vein : m.web};
    float ridges = std::fabs(std::sin(17*std::atan2(x,.007f-p.y)+p.y*1.8f));
    if (ridges<.24f && p.y<-.14f) d.m = m.vein;
    float lead=length(v2(p.y-top,p.z))-.049f+.039f*u;
    d=U(d,std::max(lead,std::fabs(x-.417f)-.427f),p.y>top ? m.chalk : m.plain);
    for(int i=0; i<4; ++i) {
        float f=i*.25f;
        v3 end{.836f*f,-.732f+.381f*f*f,-.075f*std::sin(PI*f)};
        v3 mid=end*.51f+v3(.031f*f,.048f*f,-.018f*f);
        float digit=hook(p,{0,0,0},mid,end,.04f,.03f,.013f);
        d=U(d,digit,p.z>-.023f ? m.plain : m.vein);
    }
    float spur=hook(p,{0,0,0},{.014f,.095f,-.011f},{.098f,.18f,-.003f},.075f,.037f);
    float joint=rcone(p,{.46f,-.039f,-.003f},{.57f,.027f,.037f},.043f,.006f);
    d=SU(d,joint,m.shale,.017f);
    return SU(d,spur,m.chalk,.021f);
}

void sculpt(Asset& a,const Stone& m) {
    Body b;
    b.hip=.62f; b.spine=.105f; b.chest=.133f; b.neck=.157f; b.head=.046f;
    b.clavY=.106f; b.shoulder=.17f; b.armOut=0; b.upper=.27f; b.fore=.227f;
    b.hipX=.105f; b.hipY=-.015f; b.thigh=.263f; b.shin=.27f;
    humanoid(a,b);
    a.B("neck").offset.z=.14f;
    a.B("head").offset.z=.124f;

    a.part("flank","pelvis",{-.22f,-.18f,-.19f},{.22f,.225f,.19f},[=](v3 p){
        return D{ellipsoid(p-v3(0,.028f,0),{.178f,.169f,.14f}),m.shale};
    });
    a.part("loin","spine",{-.21f,-.2f,-.18f},{.21f,.28f,.18f},[=](v3 p){
        return D{rcone(p,{0,-.044f,0},{0,.093f,0},.14f,.155f),m.shale};
    });
    a.part("vault","chest",{-.38f,-.25f,-.3f},{.38f,.37f,.4f},[=](v3 p){return torso(p,m);});
    a.part("harness","chest",{-.325f,-.245f,-.26f},{.325f,.38f,.28f},[=](v3 p){
        v3 q=mirrorX(p);
        float v=p.y-.84f*q.x;
        float band=std::max(ellipsoid(p-v3(0,.072f,0),{.306f,.271f,.249f}),std::fabs(v+.08f)-.067f);
        float mantle=ellipsoid(p-v3(0,.106f,-.041f),{.248f,.221f,.206f});
        mantle=std::max(mantle,std::fabs(.66f*(p.y-.134f)-.71f*(p.z+.018f))-.116f);
        return D{std::min(band,mantle),m.team};
    }).team=true;
    a.part("snarl","head",{-.36f,-.25f,-.214f},{.36f,.373f,.239f},[=](v3 p){return gargoyle(p,m);});

    for(int s : {-1,1}) {
        std::string x=suffix(s);
        side(a,"arm",s,{-.17f,-.38f,-.169f},{.19f,.226f,.164f},[=](v3 p){return shoulder(p,m);});
        side(a,"fore",s,{-.128f,-.31f,-.144f},{.153f,.14f,.13f},[=](v3 p){return forearm(p,m);});
        side(a,"hand",s,{-.155f,-.246f,-.085f},{.137f,.074f,.19f},[=](v3 p){return talons(p,m);});
        side(a,"thigh",s,{-.136f,-.353f,-.142f},{.173f,.137f,.14f},[=](v3 p){
            float quad=ellipsoid(rot(p-v3(.032f,-.086f,.006f),{0,0,-10}),{.112f,.181f,.121f});
            return D{smin(quad,rcone(p,{0,0,0},{0,-.263f,.011f},.114f,.073f),.031f),m.plain};
        });
        side(a,"shin",s,{-.114f,-.345f,-.177f},{.116f,.103f,.12f},[=](v3 p){
            float calf=hook(p,{0,0,0},{0,-.125f,-.035f},{0,-.27f,0},.078f,.069f,.054f);
            float barb=rcone(p,{.022f,-.094f,-.061f},{.071f,-.028f,-.142f},.051f,.006f);
            return D{smin(calf,barb,.012f),m.shale};
        });
        side(a,"foot",s,{-.145f,-.125f,-.142f},{.145f,.107f,.24f},[=](v3 p){return foot(p,m);});
        a.bone("wing"+x,"chest",{s*.149f,.156f,-.111f},{32,0,0});
        a.bone("elbow"+x,"wing"+x,{s*.258f,.16f,0});
        a.bone("tip"+x,"elbow"+x,{s*.301f,.19f,0});
        side(a,"wing",s,{-.109f,-.43f,-.121f},{.362f,.319f,.108f},[=](v3 p){return sail(p,0,m);});
        side(a,"elbow",s,{-.109f,-.58f,-.121f},{.392f,.28f,.108f},[=](v3 p){return sail(p,1,m);});
        side(a,"tip",s,{-.111f,-.787f,-.166f},{.911f,.214f,.124f},[=](v3 p){return fan(p,m);});
    }
    a.bone("tail","pelvis",{0,.009f,-.093f});
    a.bone("whip","tail",{0,0,-.275f});
    a.bone("barb","whip",{0,0,-.274f});
    a.part("tail","tail",v3(-.11f,-.11f,-.357f),v3(.11f),[=](v3 p){
        return D{rcone(p,{0,0,0},{0,0,-.275f},.079f,.046f),m.shale};
    });
    a.part("whip","whip",v3(-.08f,-.08f,-.356f),v3(.078f),[=](v3 p){
        p.y+=.023f*std::sin(PI*sat(-p.z/.274f));
        p.x+=.017f*std::sin(PI*sat(-p.z/.274f));
        return D{rcone(p,{0,0,0},{0,0,-.274f},.049f,.033f),m.shale};
    });
    a.part("barb","barb",v3(-.144f,-.095f,-.395f),v3(.14f),[=](v3 p){
        p.y+=.021f*std::sin(PI*sat(-p.z/.203f));
        D d{rcone(p,{0,0,0},{0,0,-.203f},.036f,.022f),m.shale};
        v3 q=mirrorX(p);
        float spear=hook(q,{.113f,.021f,-.149f},{.045f,0,-.218f},{0,.051f,-.365f},.004f,.047f);
        return U(d,spear,m.basalt);
    });
    // Chips are inside the thorax until the fall. Release them on impact.
    for(int i=0; i<5; ++i) {
        std::string name="chip"+std::to_string(i);
        a.bone(name,"chest",{0,.06f,0});
        a.part(name,name,v3(-.115f),v3(.115f),[=](v3 p){
            v3 q=rot(p,{0,73.f*i,0});
            float edge=octa({q.x+.35f*q.z,1.4f*q.y,.79f*q.z},.067f-.005f*i);
            return D{std::max(edge,.59f*q.x-.8f*q.z-.029f),i%2 ? m.plain : m.shale};
        }).tag="loose";
    }
}

void animate(Asset& a) {
    // Store wing elevation, sweep and stroke as model-space controls. This
    // keeps lift independent of the trunk pitching into forward flight.
    a.rig=[&a](Pose& p){
        for(int s : {-1,1}) {
            std::string name="wing"+suffix(s);
            v3 r=p.rot[a.boneIndex(name)];
            orient(a,p,name,rotY(r.y)*rotZ(r.z)*rotX(r.x));
        }
    };
    auto fly=[&](float t, bool run) {
        Pose p=a.pose();
        Sym b{a,p};
        float u=2*PI*t, c=std::cos(u), f=std::sin(u);
        float lean=run ? 39+3*c : 11+4*c;
        b.t("root",0,(run ? .431f : .538f)-.062f*f,.04f*c);
        b.r("pelvis",lean,3*f,3*c).r("chest",run ? 15 : 5,-4*f,0);
        b.r("head",-lean-20,-7*c,-4*f);
        for(int s : {-1,1}) {
            b.rs("arm",s,run ? -5+9*s : -14+16*s+3*f,-8,35+6*s+5*c);
            b.rs("fore",s,run ? -41 : -34+9*s+5*c,6,-13);
            b.rs("hand",s,run ? -10 : 27+3*f,-7,0);
            b.rs("thigh",s,run ? -12 : -39+11*s+5*c,15,17);
            b.rs("shin",s,run ? 31 : 69+6*s,0,-14);
            b.rs("foot",s,run ? 19 : 13,-4,0);
        }
        b.both("wing",run ? 88+7*c : -11+5*c,run ? 12-6*c : 5-8*c,4+27*f);
        b.both("elbow",0,4,-6+5*std::sin(u-.41f));
        b.both("tip",0,3,-9+8*std::sin(u-.9f));
        b.r("tail",-lean-53,-39+13*f,0).r("whip",2,-32+14*c,0).r("barb",29,-17+18*f,0);
        return p;
    };
    for(int run : {0,1}) {
        Clip& c=a.clip(run ? "run" : "idle",run ? 10 : 14,run ? 19 : 16,true);
        for(int i=0;i<10;++i) c.keys.push_back({i*.1f,fly(i*.1f,run)});
    }

    Pose rest=fly(0,false);
    Pose statue=a.pose();
    Sym{a,statue}.t("root",0,-.297f,-.084f).r("pelvis",12).r("chest",21)
        .r("head",-46).both("arm",-32,0,19).both("fore",-61,-4,-7).both("hand",57,0,0)
        .both("wing",10,-52,36).both("elbow",0,-26,-45).both("tip",0,-27,-51)
        .r("tail",-40,15,0).r("whip",11,34,0).r("barb",31,39,0);
    // The bevel on the sole settles 1.245 mm below its cut plane after simplification.
    auto plant=[&a](Pose& p){
        for(int s : {-1,1}) kit::foot(a,p,s,{.197f*s,.075245f,.018f},s*18,0,32);
    };
    plant(statue);
    statue.glow=.2f;
    {
        auto& c=a.clip("attack",15,18,false,7);
        Pose rear=fly(.22f,false), rake=fly(.73f,true), swing=rake;
        Sym{a,rear}.t("root",0,.644f,-.137f).r("chest",-3,-32,7).r("head",-4,28,0)
            .r("arm_r",-31,16,89).r("fore_r",-38,0,27).r("hand_r",-5,12,15);
        Sym{a,rake}.t("root",0,.189f,.274f).r("chest",17,15,7).r("head",-57,-9,-8)
            .both("wing",86,25,11);
        ik(a,rake,"arm_r","fore_r","hand_r",jointPos(a,rake,"arm_r")+v3(.122f,-.182f,.439f),-1,{1,.4f,0});
        orient(a,rake,"hand_r",rotY(4)*rotX(-82)*rotY(151));
        Sym{a,swing}.t("root",0,.217f,.21f).r("chest",17,22,4).r("head",-54,-13,-6)
            .both("wing",80,18,-11);
        ik(a,swing,"arm_r","fore_r","hand_r",jointPos(a,swing,"arm_r")+v3(-.126f,-.372f,.284f),-1,{1,.3f,0});
        orient(a,swing,"hand_r",rotY(-36)*rotX(-34)*rotY(152));
        c.keys={{0,rest},{.28f,rear,.77f,1.5f},{.5f,rake},{.63f,swing,.55f},{1,rest,.93f}};
    }
    {
        auto& c=a.clip("cast",15,16,false,8);
        Pose lift=fly(.29f,false), dive=statue, rebound=statue;
        Sym{a,lift}.t("root",0,.713f,-.091f).r("pelvis",-3).both("arm",-52,0,42);
        Sym{a,dive}.t("root",0,.432f,-.12f).r("pelvis",38).r("head",-18)
            .both("wing",81,62,33).both("elbow",0,6,-21).both("tip",0,22,-24);
        Sym{a,rebound}.r("chest",8).r("head",-27).both("wing",20,-41,43);
        c.keys={{0,rest},{.29f,lift,.75f},{.43f,dive,.17f,1.26f},{8.f/14,statue,.95f},
                {.71f,rebound,.48f},{1,statue,1}};
        c.fx=[plant](float t,Pose& p){
            if(t>=8.f/14) plant(p);
        };
    }
    {
        auto& c=a.clip("death",17,14,false);
        Pose stagger=fly(.2f,false), spin=fly(.7f,true), impact=a.pose();
        Sym{a,stagger}.r("chest",-18,-17,19).r("head",-4,12,0).r("wing_r",42,33,-19)
            .t("root",0,.56f,-.03f);
        Sym{a,spin}.t("root",0,.48f,0).r("pelvis",58,25,64).r("head",-13)
            .both("wing",61,36,26).both("tip",0,0,-39);
        Sym{a,impact}.t("root",0,-.363f,0).r("pelvis",86,11,1).r("chest",-46,0,0)
            .r("head",11,32,10).both("arm",-4,0,59).both("fore",16,0,-19)
            .both("hand",51,0,4).both("thigh",-4,0,17).both("shin",5).both("foot",6)
            .both("wing",81,16,-22).both("elbow",0,5,1).both("tip",0,0,-5)
            .r("tail",-112,15,0).r("whip",1,41,0).r("barb",8,39,0);
        Pose shatter=impact, down=impact;
        for(int i=0; i<5; ++i) {
            std::string name="chip"+std::to_string(i);
            Xf local=fk(a,impact,a.boneIndex("chest")).inverse();
            float x=(i%2 ? -1 : 1)*(.38f+.117f*i), z=.41f+.35f*std::sin(5.f*i);
            shatter.pos[a.boneIndex(name)]=local({x*.81f,.335f+.12f*std::cos(5.f*i),z})-a.B(name).offset;
            const float restY[] = {.042f,.0392f,.0362f,.0334f,.0311f};
            down.pos[a.boneIndex(name)]=local({x,restY[i],z+.13f})-a.B(name).offset;
            Sym{a,shatter}.r(name,98+11*i,84,42);
            Sym{a,down}.r(name,180,i*73,0);
        }
        down.glow=.05f;
        c.keys={{0,rest},{.21f,stagger,.62f},{.42f,spin,.3f,1.3f},{.63f,impact,1},
                {.78f,shatter,.4f},{.94f,down,1},{1,down,1}};
    }
    a.clip("stone",2,2,true).keys={{0,statue}};
}
} // namespace

static void build(Asset& a) {
    using namespace kit;
    a.cell=192; a.ppm=44; a.anchor={96,121}; a.worldHeight=70;
    a.texSize=1024; a.modelHeight=1.47f; a.triBudget=6870;
    a.meshVoxel=.0055f; a.meshErr=.076f; a.voxel=.005f; a.aoRadius=.114f;
    Stone m{
        rock(a,0x718198,0x9fafbd),rock(a,0x919cad,0xb0bfce),rock(a,0x9da9b5,0xbec6cb),
        rock(a,0x38435a,0x768299),a.mat(flat(rgb(0x100d23))),rock(a,0xefe1c8,0xfff2da),
        a.mat(glow(rgb(0x27faff),1.9f)),a.mat(glow(rgb(0x994dfe),1.7f)),rock(a,0x472b67,0x59336f),
        rock(a,0x736984,0x817e9c),rock(a,0x49516a,0x6b7283),grave::banner(a)
    };
    a.mats[m.dark].gloss=1;
    sculpt(a,m);
    animate(a);
}
FORGE_ASSET("summon_familiar",build);
