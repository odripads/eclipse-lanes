// Sylvarch, king of the first leaves. Pale birch forks repeat in the crown,
// the breastplate and the two living shoots clasping the seed of his staff.
#include "kit_quad.h"

namespace {
using namespace quad;
struct M {
    Look face;
    int wood, rind, birch, shade, ink, bronze, edge, linen, forest, leaf, bud, light, team;
};

// Strong cheek planes, a straight nose and a short, pointed walnut beard.
D king(v3 p,const M& m) {
    v3 q=mirrorX(p);
    D d=visage(p/v3(1.42f,1.58f,1.45f),m.face,.08f,-.4f);
    d=scaled(d,1.4f);
    d=SU(d,rcone(q,{.081f,.089f,.095f},{.069f,.013f,.079f},.038f,.039f),m.face.skin,.019f);
    d=SU(d,rcone(p,{0,.166f,.149f},{0,.083f,.183f},.015f,.02f),m.face.skin,.012f);
    d=U(d,hook(q,{.096f,.12f,0},{.182f,.14f,-.019f},{.28f,.226f,-.089f},.046f,.033f),m.face.skin);
    d=U(d,hook(q,{.129f,.143f,.022f},{.181f,.149f,.009f},{.23f,.188f,-.048f},.015f,.012f),m.face.lip);
    d=U(d,hook(q,{.107f,.1f,.038f},{.082f,-.006f,.084f},{0,-.04f,.112f},.024f,.033f,.043f),m.ink);
    d=U(d,hook(q,{.008f,.063f,.151f},{.049f,.051f,.15f},{.081f,.007f,.113f},.011f,.016f),m.ink);
    d=U(d,hook(q,{.03f,-.014f,.123f},{.017f,-.049f,.129f},{0,-.109f,.148f},.029f,.027f),m.ink);
    float hair=ellipsoid(p-v3(0,.182f,-.068f),{.189f,.202f,.171f});
    d=U(d,std::max(hair,p.z-.062f-.71f*(p.y-.21f)),m.ink);
    for(int i=0;i<3;i++) {
        float x=.066f*i;
        v3 a{x,.301f-.025f*i,-.015f};
        Tress t=tress(q,a,{x+.05f,.417f,-.159f},{x+.06f,.079f,-.319f+.054f*i},
                      {x+.047f,-.206f+.023f*i,-.341f+.139f*i},.098f);
        d=U(d,t.d,t.off.x>.029f?m.wood:m.ink);
    }
    // Diadem, clear of the brows.
    float band=p.y-.231f-.31f*q.x;
    float rim=ellipsoid(p-v3(0,.235f,-.004f),{.188f,.155f,.161f});
    d=U(d,std::max(rim,fabs(band)-.028f),band<-.006f?m.bronze:m.edge);
    return U(d,jewel(p-v3(0,.261f,.163f),.053f,.089f,m.bronze,m.light));
}

D hart(v3 p,const M& m) {
    v3 q=mirrorX(p);
    v3 a{.119f,.235f,-.043f}, b{.281f,.362f,-.064f}, c{.539f,.393f,-.132f};
    v3 e{.785f,.493f,-.149f}, f{.934f,.671f,-.064f};
    float r=hook(q,a,b,c,.079f,.061f,.052f);
    r=smin(r,hook(q,c,e,f,.052f,.037f,.026f),.024f);
    r=smin(r,rcone(q,f,{.977f,.838f,.056f},.026f,.003f),.022f);
    r=smin(r,hook(q,b,{.24f,.541f,.019f},{.328f,.717f,.095f},.048f,.034f),.04f);
    r=smin(r,hook(q,c,{.474f,.579f,-.07f},{.543f,.849f,.039f},.048f,.035f),.044f);
    r=smin(r,hook(q,{.49f,.628f,-.045f},{.624f,.726f,-.008f},{.661f,.835f,.054f},.031f,.02f),.025f);
    r=smin(r,hook(q,e,{.744f,.643f,-.247f},{.8f,.82f,-.288f},.043f,.029f),.037f);
    r=smin(r,hook(q,f,{1.047f,.718f,-.094f},{1.169f,.86f,-.039f},.034f,.023f),.021f);
    float h=q.y+.23f*q.x;
    int tone=h<.385f?m.wood:h<.459f?m.bronze:h<.482f?m.edge:h<.55f?m.rind:h<.62f?m.shade:m.birch;
    return {r-.009f*smoothstep(.041f,.028f,fabs(h-.442f)),tone};
}

// Keeled leaves. A single vein forks toward the edges, with less contrast on
// the leaves below the canopy. The front row slopes down to frame the neck.
D blade(v3 p,Leaf shape,int green,int lip,int line) {
    auto l=mkt::leaf(p,shape);
    float v=fabs(l.x);
    float rib=wave(3.4f*l.u-1.3f*v/shape.w);
    int mat=l.edge<.011f?lip:v<.008f || (rib<.048f && l.u>.23f && l.u<.83f)?line:green;
    return {l.d,mat};
}

void canopy(Asset& a,const M& m) {
    auto pair=[&](v3 at,v3 dir,v3 normal,float len,float w,float tilt,int face,int lip,int vein) {
        v3 mid=at+normalize(dir)*(.5f*len);
        v3 extent=abs(normalize(dir))*(len*.5f)+v3(w+.087f);
        v3 hi=mid+extent;
        a.part("leaves","chest",{-hi.x,mid.y-extent.y,mid.z-extent.z},hi,[=](v3 p) {
            return blade(into(mirrorX(p),at,dir,normal),{len,w,tilt,.44f,.024f,.44f,.44f},face,lip,vein);
        },2).voxel=.0055f;
    };
    pair({.189f,.208f,-.068f},{.86f,-.24f,-.76f},{.4f,1,-.4f},.521f,.156f,-28,m.forest,m.leaf,m.bud);
    pair({.158f,.235f,.012f},{1,-.28f,.11f},{.38f,1,.75f},.566f,.179f,-39,m.forest,m.leaf,m.bud);
    pair({.12f,.214f,.077f},{.74f,-.37f,.35f},{.25f,.68f,1},.457f,.146f,-37,m.leaf,m.bud,m.edge);
    pair({.077f,.236f,-.095f},{.25f,.16f,-1},{.2f,1,-.21f},.457f,.161f,-27,m.leaf,m.bud,m.edge);
    pair({.138f,.238f,-.058f},{.98f,.47f,-.47f},{.1f,1,.17f},.599f,.193f,-23,m.bud,m.bud,m.leaf);
    pair({.12f,.254f,.043f},{1,.46f,.24f},{.1f,1,.77f},.598f,.181f,-30,m.leaf,m.bud,m.edge);
}

D cuirass(v3 p,const M& m) {
    float x=fabs(p.x);
    float core=loft(p,{{-.387f,.193f,.147f},{-.217f,.16f,.133f},{-.103f,.184f,.139f},
                       {.116f,.289f,.193f},{.194f,.309f,.15f},{.258f,.148f,.117f}});
    float v=p.y-.84f*x;
    float t=wave((v+.032f)*9);
    D d{core-.008f*std::cos(PI*2*t),v>.029f?m.forest:v<-.238f?m.wood:t<.12f?m.rind:t>.9f?m.shade:m.birch};
    d=SU(d,rcone(p,{0,.205f,0},{0,.461f,.091f},.125f,.102f),m.face.skin,.026f);
    d=U(d,std::max(core-.031f,fabs(v-.033f)-.042f),v<.011f?m.edge:m.bronze);
    d=U(d,ellipsoid(p-v3(0,.078f,.176f),{.071f,.076f,.043f}),m.bronze);
    d=U(d,jewel(p-v3(0,.056f,.226f),.082f,.124f,m.bronze,m.light));
    return U(d,leafD(into(mirrorX(p),{.045f,.087f,.205f},{1,.6f,-.29f},{0,.55f,1}),
        {.243f,.079f,12,.47f,.027f,.55f,.37f},m.forest,m.edge,m.bud));
}

D waist(v3 p,const M& m) {
    float x=fabs(p.x);
    float r=loft(p,{{-.259f,.291f,.191f},{-.166f,.266f,.168f},{-.03f,.243f,.18f},{.152f,.177f,.151f}});
    float line=p.y+.207f-.22f*x+.037f*std::cos(33*x);
    float belt=fabs(p.y-.059f-.26f*x);
    D d{std::max(r-.013f*std::cos(36*x),-line),line<.028f?m.leaf:m.forest};
    d=U(d,std::max(r-.032f,belt-.065f),belt>.044f?m.bronze:m.wood);
    return U(d,jewel(p-v3(0,.059f,.206f),.098f,.078f,m.edge,m.bronze));
}

D staff(v3 p,const M& m) {
    // Winding grain and a raised strand travel continuously around the shaft.
    float y=p.y, u=smoothstep(.13f,.72f,fabs(y));
    v3 q=rotY(y*724)*(p-v3(.049f*u*std::sin(y*8),0,.029f*u*std::cos(y*9)));
    float g=length(v2(q.x,q.z))-.035f-.016f*u;
    float knot=length(v2(q.x-.046f,q.z))-.016f;
    float cuff=std::min(fabs(fabs(y)-.16f),fabs(y+.903f));
    float stem=smin(g,std::max(knot,.19f-fabs(y)),.009f);
    D d{std::max(stem,std::max(y-.699f,-y-.959f))-.012f*smoothstep(.039f,.024f,cuff),
        cuff<.033f?m.bronze:fabs(y)<.16f?m.ink:knot<g?m.rind:m.wood};
    d=U(d,rcone(p,{-.043f,-.923f,-.014f},{.01f,-1.054f,-.015f},.064f,.018f),m.bronze);
    v3 l=mirrorX(p);
    d=U(d,hook(l,{0,.54f,0},{.153f,.78f,-.034f},{.123f,1.027f,.045f},.065f,.047f),m.rind);
    d=U(d,hook(l,{0,.574f,0},{.084f,.71f,.077f},{.093f,.851f,.109f},.057f,.029f),m.bronze);
    d=U(d,leafD(into(l,{.095f,.687f,-.031f},{.83f,.41f,-.17f},{0,.5f,1}),
                {.239f,.077f,28,.39f,.02f,.38f,.49f},m.leaf,m.bud,m.edge));
    v3 seed=p-v3(0,.808f,0);
    seed.x*=1+1.83f*seed.y;
    seed.z*=1+1.83f*seed.y;
    return U(d,ellipsoid(seed,{.083f,.166f,.091f}),m.light);
}

float trainFold(float x,float t) {
    return .031f*std::cos(7*x+3*t)+.081f*x*x-.113f*std::sin(4*t)*t;
}

void carve(Asset& a,const M& m) {
    Body b;
    b.hip=1.031f; b.thigh=.46f; b.shin=.444f; b.hipX=.134f;
    b.clavX=.119f; b.shoulder=.185f; b.upper=.359f; b.fore=.331f;
    b.neck=.269f; b.head=.113f;
    humanoid(a,b);
    a.B("head").offset.z=.096f;
    a.part("face","head",{-.32f,-.309f,-.404f},{.32f,.448f,.262f},[=](v3 p){return king(p,m);}).voxel=.0036f;
    a.part("rack","head",{-1.221f,.097f,-.347f},{1.221f,.905f,.172f},[=](v3 p){return hart(p,m);},1);
    a.part("heart","chest",{-.411f,-.438f,-.278f},{.411f,.601f,.343f},[=](v3 p){return cuirass(p,m);});
    a.part("girdle","pelvis",{-.446f,-.408f,-.287f},{.446f,.231f,.296f},[=](v3 p){return waist(p,m);});
    canopy(a,m);
    legs(a,b,1.201f,{m.wood,m.ink,m.forest,m.shade,m.birch,m.bronze});
    for(int s:{-1,1}) {
        auto x=suffix(s);
        side(a,"arm",s,{-.151f,-.46f,-.18f},{.174f,.148f,.184f},[=](v3 p){
            float r=loft(p,{{-.421f,.081f,.074f},{-.32f,.085f,.08f},{-.19f,.115f,.114f,.014f},
                             {-.079f,.093f,.099f},{-.016f,.105f,.097f},{.06f,.072f,.078f}});
            float v=p.y+.42f*p.z-.31f*p.x;
            return D{r+.008f*std::sin(78*v),v<-.263f?m.wood:v<-.223f?m.bronze:v>-.15f?m.leaf:m.linen};
        });
        side(a,"fore",s,{-.171f,-.414f,-.158f},{.165f,.147f,.164f},[=](v3 p){
            D d=bracer(p,b.fore,.105f,m.wood,m.rind,m.shade,m.bronze);
            return U(d,leafD(into(p,{0,-.271f,.076f},{0,1,.108f},{0,0,1}),
                {.352f,.096f,8,.47f,.024f,.52f,.34f},m.birch,m.rind,m.bronze));
        });
        drape(a,"coat"+x,"pelvis",{s*.16f,-.027f,.16f},{-34,s*18.f,s*24.f},{0,-.724f,0},18);
        side(a,"coat",s,{-.238f,-.747f,-.22f},{.238f,.101f,.159f},[=](v3 p) {
            v3 q{p.x,-p.y+.026f,p.z};
            D d=blade(q,{.685f,.152f,-11,.42f,.027f,.61f,.72f},m.forest,m.leaf,m.bud);
            return U(d,blade(q-v3(0,.01f,.008f),{.446f,.148f,-1,.5f,.029f,.37f,.58f},m.leaf,m.bud,m.edge));
        });
    }
    drape(a,"tabard","pelvis",{0,.019f,.18f},{-19,0,0},{0,-.61f,0},16);
    a.part("front","tabard",{-.25f,-.72f,-.159f},{.25f,.126f,.153f},[=](v3 p){
        D d=pennant(p,.636f,.161f,m.linen,m.bronze,m.shade);
        return U(d,leafD(into(p,{0,-.487f,.024f},{0,1,-.046f},{0,0,1}),
                          {.301f,.073f,0,.27f,.016f,.5f,.13f},m.leaf,m.bronze,m.bud));
    });
    drape(a,"train","chest",{0,.212f,-.16f},{0,0,0},{0,-1.17f,0},17);
    a.part("train","train",{-.576f,-1.36f,-.327f},{.576f,.132f,.183f},[=](v3 p){
        float t=sat(-p.y/1.25f), w=.231f+.186f*t;
        float x=fabs(p.x)/w;
        float z=p.z-trainFold(x,t);
        float hem=-p.y-1.255f+.34f*x+.055f*std::cos(9*x+1.3f);
        return D{std::max({hem,p.y-.063f,fabs(p.x)-w,fabs(z)-.017f}),m.team};
    }).team=true;
    a.part("crest","train",{-.287f,-.736f,-.249f},{.287f,.031f,.167f},[=](v3 p){
        v3 q=mirrorX(p);
        float t=sat(-p.y/1.25f), u=q.x/(.231f+.186f*t);
        q.z=-p.z+trainFold(u,t)-.024f;
        D d=leafD(into(q,{.009f,-.25f,0},{.86f,-1,0},{0,0,1}),
                   {.265f,.071f,0,.22f,.019f,.58f,.32f},m.forest,m.edge,m.bud);
        return U(d,jewel(q-v3(0,-.375f,.004f),.063f,.188f,m.bronze,m.edge));
    });
    a.part("ribbons","chest",{-.606f,.102f,-.403f},{.635f,.517f,.268f},[=](v3 p) {
        v3 q=into(mirrorX(p),{.158f,.271f,-.069f},{.96f,.445f,-.38f},{.1f,1,.17f});
        return D{mkt::leaf(q,{.463f,.091f,-16,.46f,.021f,.45f,.39f}).d,m.team};
    }).team=true;
    a.part("hand_l","hand_l",{-.189f,-.371f,-.116f},{.187f,.132f,.217f},[=](v3 p){
        return openPalm(p,m.face.skin,.53f,1.05f,1.36f);
    }).voxel=.0035f;
    a.bone("staff","hand_r",{0,0,.069f},{90,0,0});
    a.part("hand_r","hand_r",{-.15f,-.164f,-.091f},{.15f,.164f,.207f},[=](v3 p){
        return grip(p-v3(0,0,.069f),.039f,m.face.skin,m.face.skin,m.face.skin);
    });
    a.part("staff","staff",{-.421f,-1.097f,-.251f},{.421f,1.088f,.244f},[=](v3 p){return staff(p,m);});
}

void animate(Asset& a) {
    // The hand is the staff socket. Keep the seed and the fingers together
    // through the whole stroke, including when the haft is horizontal.
    ground(a,[&a](Pose& p){
        int h=a.boneIndex("hand_r");
        v3 wrist=p.pos[h], angle=p.rot[h];
        p.pos[h]={};
        ik(a,p,"arm_r","fore_r","hand_r",wrist,-1,{1,.58f,.24f});
        orient(a,p,"hand_r",euler(angle));
        p.rot[a.boneIndex("staff")]={-90,0,0};
    });
    auto hold=[&](Pose& p,v3 wrist,v3 angles) {
        int h=a.boneIndex("hand_r");
        p.pos[h]=wrist; p.rot[h]=angles;
    };
    auto pose=[&](float phase,bool run) {
        float u=std::sin(phase*PI*2), v=std::cos(phase*PI*2);
        Pose p=a.pose(); Sym k{a,p};
        if(run) {
            k.t("root",.041f*v,-.13f+.033f*std::cos(4*PI*phase)).r("pelvis",1,-9*v,2*u)
             .r("chest",18,19*v).r("head",-17,-6*v)
             .r("arm_l",-18+36*v,0,-21).r("fore_l",-59-14*u)
             .r("train",41+4*u).r("tabard",-34);
            step(a,p,phase,.158f,.367f,.095f);
            hold(p,{.658f,1.19f+.069f*u,.37f+.21f*v},{-31+8*v,7,-26});
        } else {
            k.t("root",-.023f,-.069f+.013f*v).r("pelvis",1,-22,3).r("chest",3+u,6,-6)
             .r("head",-9+u,21+4*v,3).r("arm_l",-8+3*u,-18,-28).r("fore_l",-68+4*v,-9)
             .r("hand_l",-18,-21,24).r("train",28+3*u,0,5*v);
            foot(a,p,-1,{-.226f,.094f,-.158f},-33,0,7);
            foot(a,p,1,{.264f,.094f,.216f},9,0,8);
            hold(p,{.749f,1.054f+.003f*v,.468f},{4,13,-8+u});
        }
        return p;
    };
    loops(a,12,8,15,pose);
    Pose rest=pose(0,false),wind=rest,hit=rest,recover=rest;
    Sym{a,wind}.r("chest",-9,58,-9).r("head",5,-33,6).r("arm_l",-52,-23,-23);
    hold(wind,{.739f,1.39f,-.26f},{-45,21,-34});
    Sym{a,hit}.r("spine",13).r("chest",11,-33,5).r("head",-22,54,-7)
        .r("arm_l",31,-6,-37).r("fore_l",-19);
    hold(hit,{.167f,1.366f,1.082f},{74,-21,4});
    hold(recover,{.444f,1.19f,.771f},{41,-6,-8});
    a.clip("attack",14,18,false,7).keys={{0,rest},{.34f,wind,.85f},{.413f,wind},{7.f/13,hit,.26f},{.654f,hit},{.84f,recover,.65f},{1,rest,.98f}};
    Pose rise=rest,plant=rest;
    Sym{a,rise}.r("chest",-14,15,-7).r("head",-8,6).r("arm_l",-125,4,-44).r("fore_l",-26);
    hold(rise,{.716f,1.975f,.213f},{-7,10,-26});
    Sym{a,plant}.r("spine",16).r("chest",25,10,-4).r("head",-30,8,5)
        .r("arm_l",-81,0,-43).r("fore_l",-13).r("hand_l",45);
    hold(plant,{.522f,1.076f,.821f},{1,3,-1});
    a.clip("cast",16,16,false,9).keys={{0,rest},{.32f,rise,.83f},{.45f,rise},{.60f,plant,.4f,1.7f},{.73f,plant},{1,rest,1}};
    Pose recoil=rest,knee=rest,down=rest;
    Sym{a,recoil}.r("chest",-28,-8,9).r("head",-13,8);
    Sym{a,knee}.r("chest",22,15).both("thigh",-51,21,9).both("shin",134)
        .r("arm_l",-38,0,-35).r("fore_l",-14).r("train",38);
    hold(knee,{.69f,1.285f,.42f},{41,4,-73});
    Sym{a,down}.r("pelvis",16).r("chest",63,4).r("spine",25).r("head",9,-7)
        .both("thigh",-88,13,8).both("shin",156).both("foot",37)
        .r("arm_l",-32,0,-47).r("fore_l",-53).r("train",-21);
    hold(down,{.677f,.796f,.694f},{0,12,-84});
    a.clip("death",14,13,false).keys={{0,rest},{.16f,recoil,.51f},{.54f,knee,.8f,1.39f},{.84f,down,.91f},{1,down}};
}

void build(Asset& a) {
    settings(a,2.3f,33,.0048f);
    a.worldHeight=82; a.triBudget=13600; a.meshErr=.073f; a.aoRadius=.083f;
    Material tan=skin(rgb(0xe8a263)); tan.emit=rgb(0xffb478); tan.emitPower=.32f;
    int walnut=fabric(a,0x502931,0x381e29,0xaa5626);
    int sun=a.mat(glow(rgb(0xbaff43),1.08f));
    M m{{a.mat(tan),a.mat(skin(rgb(0xaa5344))),walnut,walnut,a.mat(flat(rgb(0xfff2be))),sun},
        fabric(a,0x854426,0x512532,0xbe6b32),fabric(a,0xac6840,0x674535,0xda9746),
        fabric(a,0xfff0c2,0xdbc18a,0xfffbd9),fabric(a,0xd1a364,0xa67048,0xfde3a0),walnut,
        alloy(a,0xd5892a,0xffce69),alloy(a,0xffc445,0xfff6b1),fabric(a,0xffdda0,0xcd975f,0xfffade),
        fabric(a,0x166449,0x25453c,0x3db23b),fabric(a,0x44b435,0x187438,0xaff346),
        fabric(a,0x96dc25,0x61a334,0xe0ff67),sun,banner(a)};
    carve(a,m);
    animate(a);
}
}
FORGE_ASSET("hero6",build);
