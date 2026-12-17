// Vitrael, the Rose Window. A nimbus of eight lancets and an unbroken
// train of stained glass. Her footless rig drifts on a slow rising arc.
#include "kit_roster.h"
using namespace kitr;

namespace {
struct Mats {
    int pearl, silk, honey, gold, lead, plum, ruby, rose, pink, lilac, light, hair, curl, team;
    Face face;
};

// Repeat a petal of the window. Two intersecting circles form the arch.
// Raised gold cames trace both borders and the secondary leaves between
// them. Colour in the glass changes across the bevels.
D window(v3 p,const Mats& m) {
    float r=length(v2(p.x,p.y));
    float a=std::atan2(p.x,p.y);
    float sector=PI/4;
    float v=a-sector*std::round(a/sector);
    float x=std::fabs(std::sin(v))*r,y=std::cos(v)*r;
    float arch=length(v2(x+.108f,y-.314f))-.24f;
    float inner=length(v2(x+.085f,y-.349f))-.141f;
    float branch=length(v2(x-.324f,y-.171f))-.261f;
    float line=std::min(std::fabs(arch),std::fabs(inner));
    line=std::min(line,std::max(.201f-r,std::fabs(branch)));
    line=std::min(line,std::fabs(r-.514f));
    line=std::min(line,std::fabs(r-.174f));
    float ray=std::max(x-.008f,.49f-r);
    line=std::min(line,std::max(0.f,ray));
    int color=arch<0 ? (inner<0?m.pink:v>0?m.ruby:m.rose) : (branch<0?m.lilac:m.rose);
    if(r>.514f) color=std::cos(8*a)>.02f?m.pink:m.plum;
    if(r<.174f) color=m.honey;
    float relief=.025f+.006f*smoothstep(.017f,.001f,line);
    float pane=extrude(r-.559f,p.z,relief);
    D out{pane,line<.011f?m.gold:line<.018f?m.lead:color};
    out=U(out,length(v2(r-.562f,p.z))-.021f,m.gold);
    // Small cusps break up the outer circle.
    float point=std::max(x+.443f*(y-.671f),.541f-y);
    out=U(out,extrude(point,p.z,.028f)-.005f,m.honey);
    return U(out,octa(v3(x,y-.56f,p.z)*v3(1,1,1.22f),.043f),m.light);
}

D gown(v3 p,const Mats& m) {
    float u=sat((.091f-p.y)/1.036f);
    v2 q{p.x,(p.z+.282f*u*u)*1.15f};
    float r=length(q);
    float a=std::atan2(q.x,q.y)+u*.235f;
    float f=std::cos(10*a),rad=.168f+.131f*u+.197f*u*u;
    float rim=smoothstep(.085f,.362f,r);
    float pleat=std::fabs(std::sin(5*a));
    float hem=p.y+.951f-(.112f*pleat+.061f*std::cos(a))*rim;
    float seam=rad*std::fabs(std::cos(5*a));
    float stem=rad*pleat;
    float diamond=stem+.346f*std::fabs(p.y+.507f);
    float lead=std::min(seam,std::min(std::fabs(diamond-.096f),std::fabs(hem-.113f)));
    float edge=std::min(lead,std::fabs(hem-.031f));
    float raised=.006f*smoothstep(.021f,.007f,edge)*rim;
    float shell=r-rad-.022f*f*u-raised;
    float d=std::max(shell,std::max(-hem,p.y-.124f));
    int color=std::cos(5*a)>0 ? m.rose : m.pearl;
    if(diamond<.096f) color=std::cos(5*a)>0?m.pink:m.ruby;
    else if(p.y<-.431f && color==m.rose) color=m.plum;
    if(hem<.113f) color=m.lilac;
    if(edge<.015f || hem<.025f) color=m.gold;
    if(edge>.015f && edge<.024f) color=m.lead;
    D out{d*.66f,r<rad-.064f ? m.plum : color};
    // A second layer of overlapping pearl petals falling from the hip.
    float petal=p.y+.078f+.14f*(1-pleat)*smoothstep(.034f,.26f,r);
    float yoke=std::max(r-rad-.021f-.117f*u,std::max(-petal,p.y-.117f));
    out=U(out,.77f*yoke,petal<.035f?m.gold:seam<.024f?m.plum:m.silk);
    out=U(out,cyl({p.x,p.y-.071f,p.z*1.16f},.222f,.052f,.014f),p.y<.047f?m.honey:m.gold);
    return U(out,octa((p-v3(0,.056f,.193f))*v3(1,.73f,1.66f),.063f),m.ruby);
}

D bodice(v3 p,const Mats& m) {
    v3 q=mirrorX(p);
    float d=ellipsoid(p-v3(0,.041f,0),{.209f,.218f,.144f});
    d=smin(d,ellipsoid(p-v3(0,.155f,0),{.286f,.102f, .123f}),.036f);
    d=smin(d,ellipsoid(q-v3(.072f,.097f,.091f),{.113f,.112f,.105f}),.027f);
    float v=p.y-.69f*q.x;
    float seam=std::min(std::fabs(v+.069f),std::fabs(v-.086f));
    D out{d-.008f*smoothstep(.021f,.007f,seam),seam<.015f?m.gold:v<-.069f?m.rose:v<.086f?m.pearl:m.silk};
    if(p.z>.11f && q.x<.014f && v>-.054f) out.m=m.gold;
    out=U(out,ccone(p-v3(0,.197f,0),.062f,.178f,.111f)-.007f,p.y>.232f?m.gold:m.plum);
    out=U(out,rcone(p,{0,.161f,-.096f},{0,.214f,-.277f},.094f,.076f),m.gold);
    out=U(out,octa((p-v3(0,.12f,.178f))*v3(1.2f,.7f,1.46f),.073f),m.gold);
    return U(out,octa((p-v3(0,.12f,.199f))*v3(1.2f,.7f,1.46f),.045f),m.ruby);
}

D head(v3 p,const Mats& m) {
    v3 q=mirrorX(p);
    D r=portrait(p,m.face,.111f);
    // Centre parting, large swept locks and pearl drops.
    float cap=ellipsoid(p-v3(0,.103f,-.053f),{.156f,.155f,.148f});
    cap=smin(cap,ellipsoid(q-v3(.091f,.047f,-.097f),{.098f,.119f,.095f}),.04f);
    r=U(r,cap,m.hair);
    r=U(r,rcone(q,{.074f,.171f,-.023f},{.158f,-.131f,-.082f},.07f,.026f),m.curl);
    float wave=rcone(q,{.029f,.208f,.07f},{.118f,.131f,.075f},.056f,.049f);
    wave=smin(wave,rcone(q,{.118f,.131f,.075f},{.183f,.036f,.009f},.049f,.026f),.024f);
    wave=smin(wave,rcone(q,{.183f,.036f,.009f},{.156f,-.056f,.034f},.026f,.011f),.024f);
    r=U(r,wave,m.hair);
    r=U(r,rcone(q,{.092f,.14f,-.06f},{.176f,.103f,-.03f},.059f,.04f),m.hair);
    r=U(r,rcone(q,{.116f,.059f,.024f},{.135f,-.054f,.037f},.02f,.011f),m.gold);
    r=U(r,octa((q-v3(.139f,-.057f,.043f))*v3(1,.57f,1),.033f),m.rose);
    v3 crown{q.x,q.y,p.z+2.3f*q.x*q.x};
    r=U(r,rcone(crown,{0,.138f,.127f},{.127f,.204f,.127f},.018f,.02f),m.gold);
    r=U(r,octa((p-v3(0,.171f,.134f))*v3(1.17f,.72f,1.61f),.052f),m.gold);
    return U(r,octa((p-v3(0,.171f,.156f))*v3(1.17f,.72f,1.61f),.035f),m.ruby);
}

// Split stole sweeping behind the shoulders, at the sides of the nimbus.
D stole(v3 p,const Mats& m) {
    float t=sat((.2f-p.y)/1.126f);
    float x=std::fabs(p.x)-.221f-.469f*t-.073f*std::sin(t*4);
    float z=p.z+.076f+.464f*t*t+.034f*std::cos(21*x+6*t);
    float w=.109f+.084f*t;
    float tip=p.y+.894f-1.468f*std::fabs(x);
    return {extrude(std::max(std::fabs(x)-w,std::max(-tip,p.y-.208f)),z,.028f)-.006f,m.team};
}

D sleeve(v3 p,const Mats& m) {
    float t=sat(-p.y/.247f);
    p.z+=.038f*t;
    float r=length(v2(p.x,p.z));
    float a=std::atan2(p.x,p.z);
    float edge=p.y+.225f+.037f*std::cos(5*a)*smoothstep(.025f,.15f,r);
    float d=std::max(r-.094f-.084f*t*t,std::max(-edge,p.y-.026f));
    D out{d,edge<.031f?m.gold:edge<.081f?m.rose:m.pearl};
    return U(out,rcone(p,{0,0,0},{0,-.271f,0},.068f,.055f),m.face.flesh);
}

D rod(v3 p,const Mats& m) {
    D out{cyl(p,.031f,.803f),std::fabs(p.y)<.141f?m.plum:m.gold};
    out=U(out,crystal(rot(p-v3(0,-.78f,0),{180,0,0}),.047f,.039f,.087f),m.honey);
    out=U(out,ccone(p-v3(0,.728f,0),.082f,.034f,.099f),m.honey);
    out=U(out,crystal(p-v3(0,.866f,0),.102f,.042f,.217f,.126f),p.x>.032f?m.light:p.z>0?m.rose:m.lilac);
    v3 q=mirrorX(p);
    return U(out,rcone(q,{.055f,.781f,0},{.152f,.989f,0},.044f,.007f),m.gold);
}

void build(Asset& a) {
    setup(a,2.38f,45,126,80);
    Mats m;
    m.pearl=enamel(a,0xfff2e1,0xffffff,.16f);
    m.silk=a.mat(cloth(rgb(0xffdae0),rgb(0xcf9db5)));
    m.honey=enamel(a,0xffce64,0xffedb2,.49f);
    m.gold=enamel(a,0xce812e,0xffcb6c,.36f);
    m.lead=a.mat(leather(rgb(0x73395b)));
    m.plum=enamel(a,0x943567,0xcd4a77);
    m.ruby=enamel(a,0xc81c5c,0xfb6488);
    m.rose=enamel(a,0xe03774,0xff91b8,.23f);
    m.pink=enamel(a,0xffa3ae,0xffede4,.24f);
    m.lilac=enamel(a,0xba8ccf,0xffbfe8,.32f);
    m.light=a.mat(glow(rgb(0xff9095),1.39f,.39f));
    m.hair=enamel(a,0xffe1b1,0xffffef,.14f);
    m.curl=a.mat(cloth(rgb(0xeec386),rgb(0x84465c)));
    m.team=dye(a);
    m.face={a.mat(skin(rgb(0xffccab),rgb(0xe68a82))),a.mat(flat(rgb(0x572540))),a.mat(flat(rgb(0x9c3055))),m.light};
    Body b;
    b.hip=1.054f; b.spine=.116f; b.chest=.16f; b.neck=.218f; b.head=.104f;
    b.clavX=.081f; b.clavY=.158f; b.shoulder=.171f; b.upper=.283f; b.fore=.272f;
    humanoid(a,b);
    a.bone("halo","chest",{0,.396f,-.339f},{-25,0,0});
    a.bone("staff","hand_l",{0,0,.055f},{90,0,0});
    trunk(a,b,m.ruby,m.gold,m.face.flesh);
    a.part("train","pelvis",{-.61f,-1.092f,-.791f},{.61f,.19f,.482f},[=](v3 p){return gown(p,m);}).voxel=.0056f;
    a.part("bodice","chest",{-.327f,-.22f,-.384f},{.327f,.33f,.258f},[=](v3 p){return bodice(p,m);});
    a.part("stole","chest",{-.88f,-1.04f,-.702f},{.88f,.27f,.13f},[=](v3 p){return stole(p,m);}).team=true;
    a.part("head","head",{-.24f,-.178f,-.253f},{.24f,.325f,.212f},[=](v3 p){return head(p,m);}).voxel=.0034f;
    a.part("rose window","halo",{-.691f,-.691f,-.091f},{.691f,.691f,.091f},[=](v3 p){return window(p,m);}).voxel=.0041f;
    a.part("staff","staff",{-.21f,-.975f,-.155f},{.21f,1.177f,.155f},[=](v3 p){return rod(p,m);});
    for(int s:{-1,1}) {
        pairPart(a,s,"arm",{-.192f,-.379f,-.197f},{.284f,.246f,.216f},[=](v3 p){
            float v=p.y-.14f*p.x;
            float muscle=rcone(p,{0,0,0},{0,-b.upper,0},.099f,.065f);
            muscle=smin(muscle,ellipsoid(p-v3(0,-.161f,.013f),{.089f,.132f,.087f}),.021f);
            D r{muscle,v<-.182f?m.pearl:v<-.149f?m.gold:m.face.flesh};
            r=U(r,ellipsoid(p-v3(.008f,.014f,0),{.146f,.12f,.139f}),p.y<-.043f?m.gold:m.pearl);
            for(int i=-1;i<=1;++i){
                v3 q=p-v3(0,.035f,i*.083f);
                q.y*=1.45f;
                float leaf=rcone(q,{0,0,0},{.19f-.045f*std::abs(i),.14f-i*i*.073f,i*.046f},.087f,.008f);
                r=U(r,leaf*.7f,q.y-.83f*p.x<-.01f?m.gold:i?m.pink:m.ruby);
            }
            return r;
        });
        pairPart(a,s,"fore",{-.234f,-.38f,-.27f},{.232f,.1f,.232f},[=](v3 p){return sleeve(p,m);});
        pairPart(a,s,"hand",{-.15f,-.263f,-.12f},{.144f,.14f,.173f},[=](v3 p){
            return s>0?bless(p,m.face.flesh,m.gold):grasp(p,m.face.flesh,m.gold);
        });
    }

    auto hover=[&](float breath) {
        Pose p=a.pose();
        Sym s{a,p};
        s.t("root",0,.055f*breath,0).r("pelvis",1,-6+breath*3,2).r("spine",0,4,-3).r("chest",-3+breath,13);
        s.r("head",-7+breath,1,-3).r("halo",-1+breath*3,-4,3*breath);
        s.rs("arm",1,1+breath*4,5,49).rs("fore",1,-49-8*breath,32,19).rs("hand",1,-41,21,6);
        s.rs("arm",-1,-12,14,24).rs("fore",-1,-59-breath*5);
        p.glow=1+.24f*breath;
        return p;
    };
    Pose rest=hover(0);
    a.clip("idle",12,8,true).keys={{0,rest},{.5f,hover(1)}};
    Clip& glide=a.clip("run",12,15,true);
    for(int i=0;i<6;++i) {
        float t=i/6.f,sw=std::cos(2*PI*t),lag=std::sin(2*PI*t);
        Pose p=hover(.45f+.5f*sw);
        Sym{a,p}.r("pelvis",14+2*sw,-6,lag*3).r("spine",3,4).r("chest",-4,3*sw)
            .r("head",-18,-6).r("halo",2+lag*4,0,6*sw).rs("arm",1,19+7*lag,6,29).rs("fore",1,-29+sw*8)
            .rs("arm",-1,-24+sw*7,5,16).rs("fore",-1,-69);
        glide.keys.push_back({t,p});
    }
    Pose draw=hover(-.34f),flick=hover(.95f),follow=hover(.57f);
    Sym{a,draw}.r("chest",-3,33).r("head",-7,-21).rs("arm",1,-19,-12,24).rs("fore",1,-105).rs("hand",1,-33);
    Sym{a,flick}.r("spine",7,-5).r("chest",6,-23).r("head",-12,22).rs("arm",1,-94,20,3).rs("fore",1,-13)
        .rs("hand",1,9).r("halo",1,0,15);
    Sym{a,follow}.r("chest",5,-14).rs("arm",1,-64,0,19).rs("fore",1,-28);
    a.clip("attack",12,16,false,6).keys={{0,rest},{3.f/11,draw,.37f,1.28f},{6.f/11,flick,0,.65f},{8.5f/11,follow,.47f},{1,rest,1}};
    Pose gather=hover(-.73f),rise=hover(2.61f),hold;
    Sym{a,gather}.r("chest",9).r("head",14).rs("arm",1,-34,-18,7).rs("fore",1,-99).r("halo",2,0,-13);
    Sym{a,rise}.r("chest",-12).r("head",-21).rs("arm",1,-105,12,51).rs("fore",1,-48)
        .rs("arm",-1,-93,1,29).rs("fore",-1,-55).r("halo",5,0,26);
    hold=rise;
    Sym{a,hold}.t("root",0,.105f,0).r("halo",3,0,37).rs("arm",1,-91,17,58);
    a.clip("cast",16,16,false,8).keys={{0,rest},{5.f/15,gather,.45f,1.5f},{8.f/15,rise,0,.72f},{11.f/15,hold,.6f},{1,rest,1}};
    Pose hit=hover(1.35f),fold=hover(-1),down=a.pose();
    Sym{a,hit}.r("spine",-14).r("head",-27).rs("arm",1,-45,6,44);
    Sym{a,fold}.r("chest",24).r("head",14).r("halo",1);
    Sym{a,down}.r("pelvis",-91).r("spine",13).r("chest",14).r("head",7,31).r("halo",4,0,10)
        .both("arm",14,0,36).both("fore",-16);
    auto& death=a.clip("death",14,13,false);
    death.keys={{0,rest},{2.f/13,hit,.5f},{5.f/13,fold,.5f},{10.f/13,down,.8f},{1,down,1}};
    land(a,death,.29f);
    // Roll the wrist with the crystal staff. Keep the grip in contact as
    // the floating torso pitches independently of the gown.
    auto wrist=[&a](Pose& p) {
        float k=smoothstep(8,82,-p.rot[a.boneIndex("pelvis")].x);
        float run=sat(p.rot[a.boneIndex("pelvis")].x/14);
        float cast=smoothstep(.066f,.132f,p.pos[a.boneIndex("root")].y)*(1-k);
        aimY(a,p,"hand_l",{-.145f-.27f*cast,1-k,-.04f-.43f*run-k+.48f*cast},{1,0,0});
        Sym{a,p}.r("staff",-90);
    };
    a.rig=wrist;
    auto floor=death.fx;
    death.fx=[=](float t,Pose& p) {wrist(p); floor(t,p);};
}
} // namespace
FORGE_ASSET("hero12",build);
