// Malvessa, keeper of the unquiet. Two votive skulls answer her hands.
// The weight of the reliquary on her back bows the whole spine.
#include "kit_quad.h"

namespace {
using namespace quad;
struct M {
    int ash, pitch, moss, deep, teal, sea, patina, bone, ochre, brass, cord, team, soul, fire;
};

// The lanterns are little furnaces. A trail of cold flame pours out of the
// open crown. The dark sockets and the front teeth have to read at a distance.
D lantern(v3 p,const M& m) {
    v3 q=mirrorX(p);
    float skull=loft(p,{{-.118f,.081f,.067f,.042f},{-.063f,.092f,.096f,.025f},
                        {-.019f,.151f,.119f,.01f},{.084f,.165f,.153f,-.009f},
                        {.138f,.131f,.124f,-.021f},{.16f,.086f,.089f,-.028f}});
    skull=smin(skull,ellipsoid(q-v3(.103f,-.033f,.083f),{.05f,.04f,.043f}),.014f);
    skull=smin(skull,rcone(q,{.015f,.071f,.125f},{.12f,.089f,.086f},.023f,.021f),.017f);
    D d{skull,m.bone};
    v3 eye=q-v3(.068f,.023f+.22f*q.x,.119f-.4f*(q.x-.068f));
    d=Carve(d,ellipsoid(eye,{.052f,.052f,.06f}),m.pitch);
    d=U(d,ellipsoid(eye+v3(0,0,.045f),{.021f,.027f,.029f}),m.soul);
    d=Carve(d,rcone(p,{0,-.018f,.138f},{0,-.067f,.119f},.009f,.028f),m.pitch);
    d=U(d,rbox(q-v3(.021f,-.116f,.086f),{.018f,.035f,.029f},.009f),m.bone);
    d=U(d,rbox(q-v3(.063f,-.104f,.071f),{.016f,.034f,.023f},.008f),m.bone);
    d=U(d,jewel(v3(p.x,p.y-.064f,-p.z-.159f),.043f,.082f,m.brass,m.fire));
    d=U(d,cyl(p-v3(0,.136f,-.019f),.139f,.026f,.009f),m.brass);
    d=U(d,cyl(p-v3(0,.164f,-.019f),.105f,.013f,.006f),m.fire);
    v3 f=p-v3(0,.158f,-.014f);
    float h=sat(f.y/.388f);
    f.z+=.055f*h+.247f*h*h;
    f.x-=.047f*std::sin(7*h);
    float plume=loft(f,{{-.032f,.062f,.064f},{.098f,.108f,.097f},{.229f,.058f,.064f},{.39f,.005f,.005f}});
    d=U(d,plume,fabs(f.x)+.24f*f.y<.076f?m.soul:m.fire);
    return U(d,hook(q,{.054f,.181f,-.041f},{.119f,.27f,-.127f},{.111f,.354f,-.261f},.046f,.031f),m.teal);
}

// A pinched, folded hood pulled over a funerary mask. The base is cut out
// with a pointed arch, with a second lip framing the face inside it.
D cowl(v3 p,const M& m) {
    p.y-=.136f*smoothstep(.27f,.756f,p.y);
    v3 q=mirrorX(p);
    float t=sat((p.y-.135f)/.431f);
    float crease=std::cos(26*p.x-11*p.y+12*p.z+2*std::sin(10*p.y));
    float cloth=loft(p,{{-.126f,.133f,.116f,-.024f},{-.052f,.212f,.201f},
        {.163f,.23f,.247f,.003f},{.305f,.191f,.218f,-.023f,.004f},
        {.432f,.154f,.178f,-.105f,.039f},{.517f,.119f,.127f,-.178f,.108f},
        {.566f,.082f,.09f,-.223f,.163f},{.596f,.05f,.051f,-.253f,.194f}});
    cloth+=.008f*(1-t)*crease;
    float bind=fabs(p.y+.31f*p.z+.146f*p.x-.378f);
    cloth-=.01f*smoothstep(.037f,.026f,bind);
    float arch=std::max(q.x-.149f+.28f*fabs(p.y-.082f),p.y-.286f+.65f*q.x);
    float cut=std::max({arch,.039f-p.z,-p.y-.086f+.36f*q.x});
    float hem=std::max(arch,-p.y-.086f+.36f*q.x);
    D d{std::max(cloth-.018f*smoothstep(.045f,.017f,hem)*smoothstep(.061f,.119f,p.z),-cut),
        p.z>.087f && hem<.018f?m.brass:p.z>.087f && hem<.047f?m.patina:crease>.83f && t<.75f?m.deep:m.teal};
    d=SU(d,hook(p,{.165f,.528f,-.214f},{.32f,.528f,-.321f},{.478f,.315f,-.427f},.12f,.077f,.012f),m.teal,.078f);
    if(bind<.027f && p.y>.246f) {
        d.m=bind<.017f?m.sea:m.brass;
        d.d-=.004f*smoothstep(.026f,.017f,bind);
    }
    d=U(d,ellipsoid(p-v3(.465f,.335f,-.422f),{.044f,.046f,.044f}),m.brass);
    d=U(d,crystal(p-v3(.483f,.272f,-.433f),.038f,.038f,.065f),m.bone);
    // Pale chin, black lips, slanting sockets, sickle nose and glowing eyes.
    d=U(d,ellipsoid(p-v3(0,.083f,.067f),{.18f,.19f,.114f}),m.pitch);
    float mask=loft(p,{{-.075f,.018f,.026f,.161f},{-.028f,.067f,.049f,.151f},
        {.046f,.1f,.057f,.144f},{.08f,.116f,.051f,.139f},{.164f,.121f,.039f,.126f}});
    d=U(d,mask,p.y>.073f?m.pitch:m.patina);
    float line=fabs(p.y-.006f-.33f*q.x);
    d=Paint(d,std::max({line-.007f,q.x-.072f,.18f-p.z}),m.pitch);
    d=U(d,hook(q,{.007f,.138f,.177f},{.071f,.164f,.179f},{.134f,.208f,.131f},.019f,.028f),m.ochre);
    v3 eye=q-v3(.063f,.089f+.422f*q.x,.183f-.18f*q.x);
    d=U(d,ellipsoid(eye,{.048f,.024f,.026f}),m.soul);
    d=U(d,hook(p,{0,.144f,.168f},{0,.064f,.218f},{0,.038f,.205f},.019f,.018f,.007f),m.bone);
    return U(d,jewel(p-v3(0,.3f,.201f),.058f,.083f,m.brass,m.soul));
}

// The finger bones fan out from individual metacarpals. Hooked tips turn
// back toward the palm, with a separate knuckle at each bend.
D claws(v3 p,const M& m) {
    float r=rcone(p,{0,.026f,0},{0,-.049f,0},.035f,.045f);
    r=smin(r,ellipsoid(p-v3(0,-.077f,0),{.069f,.053f,.024f}),.019f);
    D d{r,m.bone};
    for(int i=0;i<4;i++) {
        float x=i-1.5f, len=i==1?.107f:i==0?.079f:.098f;
        v3 a{x*.039f,-.118f+.009f*fabs(x),-.017f};
        v3 b=a+v3(.024f*x,-len,.026f+.017f*(i%2));
        v3 c=b+v3(.009f*x,-.039f,.074f);
        d=U(d,rcone(p,v3(.012f*x,-.01f,-.025f),a,.015f,.025f),m.bone);
        d=U(d,hook(p,a,b,c,.019f,.017f,.014f),m.bone);
        d=U(d,rcone(p,c,c+v3(-.008f*x,.023f,.055f),.014f,.003f),m.ochre);
    }
    return U(d,hook(p,{.039f,-.041f,0},{.122f,-.089f,.046f},{.134f,-.141f,.151f},.032f,.025f,.008f),m.bone);
}

float tear(float x) {
    return fabs(wave(x)-.5f)*2;
}

D vest(v3 p,const M& m) {
    float x=fabs(p.x);
    float body=loft(p,{{-.364f,.188f,.151f},{-.202f,.161f,.151f,-.014f},
        {.082f,.259f,.229f,-.028f},{.21f,.291f,.273f,-.078f},{.311f,.224f,.211f,-.087f},
        {.359f,.132f,.118f,-.089f}});
    body=smin(body,rcone(p,{0,.198f,-.057f},{0,.356f,.167f},.158f,.121f),.055f);
    float fall=p.y-.58f*x+.17f*p.z;
    float v=wave(fall*9);
    D d{body-.013f*std::sin(v*6.28f),fall<-.092f?m.deep:v<.27f?m.moss:m.teal};
    float strap=fabs(p.y-.53f*p.x+.084f);
    d=U(d,std::max(body-.021f,strap-.041f),strap>.031f?m.brass:m.cord);
    // Collar of paired, inward-curving ribs.
    v3 q=mirrorX(p);
    for(int i=0;i<2;i++) {
        float a=i*.089f;
        d=U(d,hook(q,{.142f+a,.283f,-.069f},{.213f+a,.259f,.169f-.11f*a},
                     {.191f+1.34f*a,.043f-.36f*a,.298f-.02f*a},.039f,.038f,.006f),m.bone);
    }
    return U(d,jewel(p-v3(0,.014f,.212f),.079f,.114f,m.brass,m.soul));
}

// Both the team fabric and the reliquary follow the same curved back.
float widthAt(float v) {
    return .367f+.178f*std::sin(v*2.54f);
}
float mantleDepth(v3 p,float v) {
    return p.z+.265f+.185f*std::sin(3.26f*v)-.153f*sq(p.x/widthAt(v))+.019f*std::cos(16*p.x+4*v);
}
D stole(v3 p,const M& m) {
    float v=sat((.31f-p.y)/.691f), x=fabs(p.x);
    float width=widthAt(v), h=mantleDepth(p,v);
    float fray=-p.y-.448f+.281f*x+.133f*tear(3.67f*p.x+.43f);
    return {std::max({x-width,p.y-.337f,fray,fabs(h)-.026f}),m.team};
}

D robe(v3 p,const M& m) {
    float u=sat(-p.y/.614f);
    float f=std::atan2(p.x,p.z);
    float pleat=std::cos(7*f+u*2.31f);
    float body=loft(p,{{-.727f,.39f,.346f,-.092f},{-.312f,.343f,.257f,-.056f},
        {-.171f,.297f,.206f,-.028f},{-.039f,.237f,.189f},{.188f,.161f,.152f}});
    body-=.019f*pleat*u;
    float radial=smoothstep(.064f,.229f,length(v2(p.x,p.z)));
    float hem=-p.y-.417f+radial*(.091f*tear(1.43f*f+.4f)+.042f*std::sin(3*f));
    D d{std::max(body,hem),hem>-.033f?m.moss:pleat<-.52f?m.ash:m.deep};
    float tier=hem+.166f+.065f*radial*std::cos(5*f);
    d=U(d,std::max(body-.045f,tier),tier>-.026f?m.patina:pleat<-.3f?m.moss:m.teal);
    float belt=fabs(p.y-.059f-.18f*p.x);
    d=U(d,std::max(body-.066f,belt-.064f),belt>.044f?m.brass:std::sin(84*p.y-18*p.x)>.35f?m.cord:m.ochre);
    return U(d,jewel(p-v3(-.072f,.042f,.251f),.071f,.084f,m.brass,m.bone));
}

D tatters(v3 p,const M& m) {
    float t=sat(-p.y/.911f), w=.146f+.088f*t;
    float x=(p.x-.053f*std::sin(5.31f*t))/w;
    float h=p.z+.064f*std::sin(5*t+1)+.034f*std::cos(4*x+3*t)+.034f*x*x;
    float hem=-p.y-.877f+.223f*tear(1.29f*x+.4f)+.058f*x;
    float side=fabs(x)*w-w+.009f*tear(5*t);
    return {std::max({hem,side,p.y-.036f,fabs(h)-.021f}),
            side>-.016f || hem>-.021f?m.teal:fabs(x-.21f)<.095f?m.moss:m.deep};
}

D sleeve(v3 p,const M& m) {
    float r=loft(p,{{-.419f,.137f,.145f},{-.244f,.112f,.122f},{-.106f,.141f,.135f},
        {.006f,.137f,.152f},{.11f,.095f,.084f}});
    float f=std::atan2(p.x,p.z), v=std::cos(5*f-6*p.y);
    float end=-p.y-.346f+.034f*std::sin(3*f)*smoothstep(.043f,.11f,length(v2(p.x,p.z)));
    D d{std::max(r-.012f*v,end),end>-.025f?m.brass:v<-.3f?m.ash:m.deep};
    float shawl=-p.y-.191f+.051f*tear(1.27f*f)*smoothstep(.043f,.1f,length(v2(p.x,p.z)))+.046f*p.z;
    return U(d,std::max(r-.029f,shawl),shawl>-.015f?m.patina:m.teal);
}

void sculpt(Asset& a,const M& m) {
    Body b;
    b.hip=.949f; b.thigh=.416f; b.shin=.409f;
    b.clavX=.102f; b.shoulder=.196f; b.clavY=.154f;
    b.upper=.327f; b.fore=.301f; b.neck=.205f; b.head=.092f;
    humanoid(a,b);
    a.B("head").offset.z=.198f;
    a.part("cowl","head",{-.314f,-.236f,-.548f},{.59f,.881f,.331f},[=](v3 p){return cowl(p,m);}).voxel=.0038f;
    a.part("ribs","chest",{-.47f,-.437f,-.45f},{.47f,.532f,.37f},[=](v3 p){return vest(p,m);});
    a.part("mantle","chest",{-.62f,-.532f,-.578f},{.62f,.429f,.19f},[=](v3 p){return stole(p,m);}).team=true;
    a.part("reliquary","chest",{-.52f,-.301f,-.616f},{.52f,.394f,-.08f},[=](v3 p){
        v3 q=mirrorX(p);
        float v=sat((.31f-p.y)/.691f);
        q.z=-mantleDepth(p,v)-.004f;
        D d{hook(q,{.031f,.15f,.037f},{.221f,.206f,.042f},{.434f,.101f,.035f},.034f,.028f),m.bone};
        d=U(d,hook(q,{.081f,.18f,.042f},{.197f,.101f,.048f},{.252f,-.058f,.041f},.034f,.027f),m.bone);
        return U(d,jewel(q-v3(0,.081f,.034f),.099f,.17f,m.brass,m.soul));
    },1);
    a.part("robe","pelvis",{-.51f,-.8f,-.562f},{.51f,.273f,.413f},[=](v3 p){return robe(p,m);});
    for(int s:{-1,1}) {
        auto x=suffix(s);
        side(a,"thigh",s,{-.151f,-.53f,-.154f},{.157f,.134f,.186f},[=](v3 p) {
            return D{rcone(p,{0,-.023f,0},{0,-.411f,0},.105f,.078f),m.deep};
        });
        side(a,"shin",s,{-.152f,-.493f,-.16f},{.151f,.149f,.161f},[=](v3 p) {
            float r=loft(p,{{-.435f,.054f,.052f},{-.334f,.061f,.069f},
                            {-.137f,.092f,.097f,-.021f},{.058f,.074f,.067f}});
            float cuff=fabs(p.y+.153f-.34f*p.z);
            return D{r-.012f*smoothstep(.042f,.022f,cuff),cuff<.021f?m.brass:p.y<-.162f?m.cord:m.deep};
        });
        side(a,"foot",s,{-.147f,-.131f,-.137f},{.148f,.123f,.315f},[=](v3 p) {
            return scaled(shoe(p/1.1f,m.cord,m.ash,m.moss,m.brass),1.1f);
        });
        drape(a,"rags"+x,"pelvis",{s*.162f,-.013f,-.116f},{24,s*16.f,s*17.f},{-.133f*s,-1.026f,.104f},21);
        side(a,"rags",s,{-.377f,-1.087f,-.282f},{.369f,.165f,.235f},[=](v3 p){return tatters(p,m);});
        drape(a,"shred"+x,"pelvis",{s*.151f,-.054f,.137f},{-33,s*26.f,s*18.f},{-.154f*s,-.928f,0},17);
        side(a,"shred",s,{-.318f,-.918f,-.26f},{.32f,.117f,.237f},[=](v3 p){
            p.z-=.067f;
            D d=scaled(tatters(p/.886f,m),.886f);
            if(d.m==m.deep) d.m=p.y<-.478f+.068f*tear(5*p.x)?m.deep:m.teal;
            else d.m=d.m==m.teal?m.patina:m.deep;
            return d;
        });
        side(a,"arm",s,{-.232f,-.51f,-.248f},{.24f,.204f,.24f},[=](v3 p){return sleeve(p,m);});
        side(a,"fore",s,{-.236f,-.464f,-.262f},{.238f,.146f,.229f},[=](v3 p) {
            float x=fabs(p.x), f=std::atan2(p.x,p.z);
            float h=p.y+.207f-.037f*tear(f*.955f+.12f)*smoothstep(.044f,.097f,length(v2(p.x,p.z)))-.33f*p.z;
            float rim=loft(p,{{-.37f,.183f,.205f},{-.144f,.147f,.15f},{-.02f,.111f,.106f},{.063f,.074f,.076f}});
            float outside=rim+.009f*std::cos(5*f-.09f*p.y);
            D d{std::max(outside,-h),h<.024f?m.ochre:h<.046f?m.brass:m.teal};
            float wrap=p.y+.35f*x+.14f*p.z;
            return U(d,rcone(p,{0,-.098f,0},{0,-.304f,0},.083f,.051f),wave(25*wrap)<.32f?m.cord:m.ochre);
        });
        side(a,"hand",s,{-.2f,-.405f,-.119f},{.206f,.116f,.239f},[=](v3 p){
            return scaled(claws(p/1.21f,m),1.21f);
        }).voxel=.0035f;
        a.bone("lantern"+x,"root",{s*.864f,1.31f,.25f});
        auto& l=a.part("lantern"+x,"lantern"+x,{-.245f,-.236f,-.423f},{.245f,.63f,.249f},
                       [=](v3 p){return lantern(p,m);});
        l.voxel=.0038f;
        l.tag="loose";
    }
    drape(a,"apron","pelvis",{.012f,.045f,.202f},{-27,-7,3},{0,-.904f,0},18);
    a.part("apron","apron",{-.306f,-.974f,-.259f},{.314f,.159f,.181f},[=](v3 p){
        return scaled(tatters(p/.876f,m),.876f);
    });
}

// Wrist targets and lantern paths live in world space. The two flames lag
// behind the reach on the cast, then drift to either side on the fall.
void animate(Asset& a) {
    ground(a,[&a](Pose& p) {
        for(int s:{-1,1}) {
            std::string x=suffix(s);
            int j=a.boneIndex("hand"+x);
            v3 at=p.pos[j], direction=p.rot[j];
            p.pos[j]={};
            ik(a,p,"arm"+x,"fore"+x,"hand"+x,at,-1,{1,.7f*s,.32f*s});
            handTo(a,p,"hand"+x,direction,{-.29f*s,1,.16f});
        }
    });
    auto conjure=[&](Pose& p,int s,v3 wrist,v3 reach,v3 skull,v3 tilt) {
        std::string x=suffix(s);
        int hand=a.boneIndex("hand"+x), l=a.boneIndex("lantern"+x);
        p.pos[hand]=wrist; p.rot[hand]=reach;
        p.pos[l]=skull-a.bones[l].offset;
        p.rot[l]=tilt;
    };
    auto pose=[&](float phase,bool run) {
        Pose p=a.pose(); Sym k{a,p};
        float u=std::sin(phase*2*PI),v=std::cos(phase*2*PI);
        if(run) {
            k.t("root",.029f*v,-.139f+.019f*std::cos(phase*4*PI),0).r("pelvis",2,-8*v,3*u)
             .r("spine",26,4*v).r("chest",31+3*u,13*v).r("head",-60+u,-4*v,-9)
             .r("apron",-17).both("rags",24,2,9);
            step(a,p,phase,.142f,.27f,.085f,.161f);
            for(int s:{-1,1})
                conjure(p,s,{s*.537f,1.009f+s*.064f*u,.547f-s*.227f*v},{.56f*s,-.37f,1},
                        {s*(.935f+.048f*v),1.433f+s*.112f*u,-.219f+s*.201f*v},{-47+5*u,s*17.f,8.f*s});
        } else {
            k.t("root",.035f,-.105f+.014f*u).r("pelvis",2,17,2).r("spine",21,3,-6)
             .r("chest",17+2*u,-31,9).r("head",-45-3*u,13+6*v,-11)
             .rs("rags",1,8+4*u,0,5).rs("rags",-1,-4+6*v,8,12);
            foot(a,p,-1,{-.218f,.086f,.155f},-18,0,6);
            foot(a,p,1,{.204f,.086f,-.18f},28,0,6);
            conjure(p,-1,{-.569f,1.17f+.035f*v,.541f},{-.701f,.088f,1},
                    {-.941f+.053f*u,1.773f+.083f*v,.572f+.062f*u},{-12+6*u,11+7*v,-7+6*u});
            conjure(p,1,{.599f,.908f+.048f*u,.424f},{.91f,-.42f,.72f},
                    {1.017f+.057f*v,1.436f+.089f*u,.412f-.074f*v},{-9+6*v,-11-6*u,8+5*v});
        }
        return p;
    };
    loops(a,10,8,16,pose);
    Pose rest=pose(0,false),draw=rest,lash=rest;
    Sym{a,draw}.r("chest",5,-53,5).r("head",-25,35,-19);
    conjure(draw,-1,{-.532f,1.517f,-.169f},{-.6f,.57f,.65f},{-1.017f,2.057f,.081f},{-19,-21,28});
    conjure(draw,1,{.463f,1.302f,.915f},{.42f,-.33f,1},{.907f,1.649f,.776f},{-12,-7,12});
    Sym{a,lash}.r("spine",32).r("chest",28,20,-8).r("head",-59,-37,-4);
    conjure(lash,-1,{-.226f,1.158f,1.087f},{.09f,.098f,1},{-.189f,1.586f,1.887f},{-42,3,6});
    conjure(lash,1,{.833f,.95f,-.166f},{.8f,-.73f,.26f},{1.173f,1.421f,-.399f},{-5,11,-24});
    a.clip("attack",17,20,false,9).keys={{0,rest},{.34f,draw,.87f},{.421f,draw},{.5625f,lash,.32f,1.28f},{.66f,lash},{1,rest,.94f}};
    Pose low=rest,open=rest,fall=rest;
    Sym{a,low}.r("spine",34).r("chest",35,-17,-5).r("head",-48,-2,9);
    Sym{a,open}.r("spine",8).r("chest",6,-18,-4).r("head",-37,6,8);
    Sym{a,fall}.r("spine",30).r("chest",24,-21,-5).r("head",-54,5,-18);
    for(int s:{-1,1}) {
        conjure(low,s,{s*.218f,.723f,.661f},{-.24f*s,-.34f,.92f},{s*.706f,.85f,1.119f},{-12,s*-32.f,22.f*s});
        conjure(open,s,{s*.72f,1.663f,.244f},{.8f*s,.46f,.44f},{s*1.119f,2.238f,.45f},{-21,s*22.f,-21.f*s});
        conjure(fall,s,{s*.737f,.852f,.47f},{.9f*s,-.6f,.45f},{s*1.039f,1.27f,.622f},{-13,s*9.f,-6.f*s});
    }
    a.clip("cast",21,20,false,11).keys={{0,rest},{.29f,low,.86f},{.385f,low},{.55f,open,.55f},{.659f,open},{.82f,fall,.68f},{1,rest,.86f}};
    Pose hit=rest,knee=rest,down=rest;
    Sym{a,hit}.r("chest",-7,-9,-14).r("head",-39,6,13);
    Sym{a,knee}.r("spine",31).r("chest",17,-11).r("head",-31,8).both("shred",-26,3,9)
        .both("thigh",-52,14,7).both("shin",138).both("rags",23,3,11);
    Sym{a,down}.r("pelvis",7).r("spine",43).r("chest",58,2).r("head",3,-31,6)
        .both("thigh",-89,12,11).both("shin",151).both("foot",23).both("rags",26,-6,18).both("shred",-24,1,12);
    for(int s:{-1,1}) {
        conjure(knee,s,{s*.459f,.911f,.669f},{.5f*s,-.76f,.86f},{s*1.065f,1.137f,.756f},{-23,s*12.f,-24.f*s});
        conjure(down,s,{s*.57f,.503f,.594f},{.35f*s,-.66f,1},{s*1.132f,.656f,.781f},{-29,s*9.f,-54.f*s});
    }
    a.clip("death",14,14,false).keys={{0,rest},{.217f,hit,.72f},{.53f,knee,.74f,1.24f},{.81f,down,1},{1,down}};
}

void build(Asset& a) {
    settings(a,2.05f,36,.0051f); a.worldHeight=82; a.triBudget=13800; a.meshErr=.063f; a.aoRadius=.08f;
    M m{fabric(a,0x425454,0x344247,0x617370),a.mat(flat(rgb(0x152329))),
        fabric(a,0x72834c,0x484c38,0xb3ac66),fabric(a,0x2a554a,0x2d3840,0x568562),
        fabric(a,0x21695a,0x193f43,0x4fa87b),fabric(a,0x2cbb9b,0x20717b,0x84efa5),
        fabric(a,0x86d19a,0x419586,0xc8f5bd),fabric(a,0xffeac0,0xd3b17a,0xfffedb),
        fabric(a,0xbb8755,0x895440,0xf5d591),alloy(a,0xca8535,0xffe68c),a.mat(leather(rgb(0x6c4134))),
        banner(a),a.mat(glow(rgb(0x97ffa2),1.18f)),a.mat(glow(rgb(0x29de87),.76f))};
    sculpt(a,m);
    animate(a);
}
}
FORGE_ASSET("hero8",build);
