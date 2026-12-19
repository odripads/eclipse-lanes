// Rylith, the Winter Star. A crown of ice splinters, a bell of layered frost-hemmed skirts and a crescent
// staff. The six-armed flake repeats on the mantle, the clasp and the staff.
#include "kit_casters.h"
#include "kit_strike.h"

namespace {
using namespace strike;
using casters::Flare;

struct M {
    int lilac, violet, deep, white, frost, silver, steel, hair, lock, shade, glow, dark, skin, team;
    int ice[3];
    Look look;
};

// ------------------------------------------------------------------ head
D shard(v3 p,float turn,float lean,v3 root,float r,float h,const M& m) {
    return splinter(transpose(rotY(turn)*rotX(lean))*(p-root),r,h,m.ice);
}

// Hair swept off a parting, two long locks before the ears, and the silver circlet.
D coif(v3 p,const M& m) {
    float cap=ellipsoid(p-v3(0,.128f,-.014f),{.117f,.122f,.123f});
    float brow=p.y-.15f-.5f*std::fabs(p.x-.015f)+.2f*(p.z-.08f);
    cap=std::max(cap,-std::max(.012f-p.z,brow));
    float comb=std::sin(22*std::atan2(p.x-.015f,p.y-.03f));
    D r{cap,comb<-.6f ? m.shade : comb>.5f ? m.lock : m.hair};
    struct Curl { v3 a,b,c,d; float r; };
    static const Curl curls[]={
        {{.01f,.232f,.05f},{.07f,.235f,.14f},{.135f,.17f,.11f},{.128f,.07f,.06f},.033f},
        {{.02f,.232f,.05f},{-.05f,.24f,.145f},{-.125f,.185f,.12f},{-.128f,.08f,.065f},.036f},
        {{.11f,.13f,.02f},{.15f,.05f,.06f},{.11f,-.05f,.09f},{.155f,-.17f,.1f},.033f},
        {{-.11f,.13f,.02f},{-.15f,.04f,.06f},{-.11f,-.07f,.09f},{-.165f,-.2f,.11f},.036f}};
    for(int i=0;i<4;++i) {
        Tress t=tress(p,curls[i].a,curls[i].b,curls[i].c,curls[i].d,curls[i].r,.6f,.005f);
        float strand=std::cos(2*std::atan2(t.off.x,t.off.y)+5*t.t+i);
        r=SU(r,t.d,strand<-.7f ? m.shade : strand>.4f ? m.lock : m.hair,.008f);
    }
    // silver circlet dipping to a drop on the forehead
    v3 c=p-v3(0,.178f,-.006f);
    c.y+=.16f*(c.z-.02f);
    float ring=length(v2(std::max(std::fabs(length(v2(c.x,c.z/1.06f))-.124f)-.007f,0.f),std::max(std::fabs(c.y)-.014f,0.f)))-.005f;
    r=U(r,ring,m.silver);
    return U(r,jewel(rot(p-v3(0,.162f,.135f),{-14,0,0}),.026f,.042f,m.silver,m.glow));
}

// Splinters rise out of the circlet, short at the temples and tall behind, like frost growing backward.
D crown(v3 p,const M& m) {
    static const float spike[][4]={{180,16,.5f,.044f},{150,20,.45f,.036f},{-152,19,.41f,.039f},{119,25,.385f,.037f},
        {-121,25,.35f,.034f},{86,30,.27f,.031f},{-88,30,.3f,.032f},{54,29,.18f,.026f},{-55,29,.165f,.025f},
        {168,42,.2f,.026f},{-165,44,.22f,.026f},{134,46,.18f,.024f},{-136,44,.17f,.024f}};
    D r=NONE;
    for(auto& k:spike) {
        float t=k[0]*DEG;
        v3 root{.112f*std::sin(t),.17f-.026f*std::cos(t),-.006f+.118f*std::cos(t)};
        r=U(r,shard(p,k[0],k[1],root,k[3],k[2],m));
    }
    return r;
}

// One heavy fall of hair down the back, combed into waves and flicked out at the ends.
D mane(v3 p,const M& m) {
    struct Curl { v3 a,b,c,d; float r; };
    static const Curl locks[]={
        {{0,.04f,.05f},{0,.03f,-.12f},{.02f,-.2f,-.02f},{-.02f,-.47f,-.12f},.105f},
        {{.07f,.04f,.04f},{.16f,0,-.07f},{.1f,-.2f,-.04f},{.13f,-.42f,-.1f},.082f},
        {{-.07f,.04f,.04f},{-.16f,0,-.07f},{-.12f,-.2f,-.03f},{-.15f,-.44f,-.1f},.082f},
        {{.09f,0,.05f},{.2f,-.06f,.02f},{.15f,-.2f,-.01f},{.23f,-.33f,-.03f},.056f},
        {{-.09f,0,.05f},{-.2f,-.06f,.02f},{-.16f,-.2f,.0f},{-.24f,-.32f,-.03f},.056f}};
    float comb=std::cos(44*p.x+3*std::sin(7*p.y));
    v3 c=p-v3(0,-.1f,-.035f);
    c.z+=.1f*sq(c.y);
    D r{ellipsoid(c,{.185f,.27f,.085f})-.004f*comb,comb<-.72f ? m.shade : comb>.45f ? m.lock : m.hair};
    for(int i=0;i<5;++i) {
        const Curl& k=locks[i];
        Tress t=tress(p,k.a,k.b,k.c,k.d,k.r,.7f,.006f);
        float strand=std::cos(4*std::atan2(t.off.x,t.off.z)+6*t.t+i*2);
        r=SU(r,t.d-.005f*strand,strand<-.72f ? m.shade : strand>.45f ? m.lock : m.hair,.03f);
    }
    return r;
}

// ------------------------------------------------------------------ trunk
D bodice(v3 p,const M& m) {
    v3 q=mirrorX(p);
    float rib=ellipsoid(p-v3(0,.06f,0),{.163f,.2f,.122f});
    float bust=ellipsoid(q-v3(.066f,.075f,.073f),{.078f,.076f,.07f});
    float d=smin(rib,bust,.035f);
    float v=p.y-.105f-.75f*q.x;
    float seam=std::fabs(q.x-.052f-.3f*p.y);
    int mat=v>0 && p.z>0 ? m.look.skin : std::fabs(v)<.02f && p.z>0 ? m.silver : seam<.009f ? m.silver : q.x<.05f+.3f*p.y ? m.white : m.violet;
    d-=mat==m.silver ? .006f : 0;
    return {d,mat};
}
D waist(v3 p,const M& m) {
    float u=sat((p.y+.1f)/.3f);
    float d=ellipsoid(p-v3(0,.07f,0),{.148f+.02f*u,.235f,.115f+.01f*u});
    float lace=std::fabs(std::fmod(p.y+.6f*std::fabs(p.x)+1,.052f)-.026f);
    return {d,p.z>0 && std::fabs(p.x)<.046f ? (lace<.007f ? m.silver : m.deep) : m.violet};
}
D sash(v3 p,const M& m) {
    float y=p.y-.035f-.3f*p.x*p.z*4;
    float hip=ellipsoid(p-v3(0,-.015f,0),{.188f,.13f,.158f});
    D r{hip,m.violet};
    float ring=std::max(length(v2(p.x,p.z*1.2f))-.186f,std::fabs(y)-.034f)-.006f;
    r=U(r,ring,std::fabs(y)>.024f ? m.silver : m.white);
    v3 c=p-v3(0,.03f,.176f);
    float plate=extrude(length(v2(c.x,c.y))-.062f,c.z,.012f)-.005f;
    r=U(r,plate,m.silver);
    r=U(r,extrude(flake2({c.x,c.y},.054f,.0075f),c.z-.015f,.01f),m.glow);
    return r;
}

// Two tiers over the shoulders: frosted points below, the team cloth above.
D mantle(v3 p,const M& m,bool team) {
    float a=std::atan2(p.x,p.z);
    float back=smoothstep(1.2f,2.9f,std::fabs(a));
    v3 c=p-v3(0,.1f,-.012f);
    v3 size=team ? v3(.345f,.228f,.252f) : v3(.325f,.19f,.234f);
    float point=std::fabs(std::sin((team ? 4.f : 5.f)*a+(team ? .3f : 0)));
    float hem=(team ? .05f : -.05f)+.075f*(1-point)*(team ? .7f : 1)-(team ? .1f : .1f)*back;
    float fold=.011f*std::cos((team ? 16 : 20)*a);
    // the back hangs as a point below the shoulder line
    c.y*=mixf(1,c.y<0 ? .56f : 1,back);
    float d=ellipsoid(c,size)-fold*smoothstep(.2f,-.1f,p.y);
    float edge=p.y-hem;
    d=std::max(d,-edge*.8f);
    float open=p.z>0 ? std::fabs(p.x)-.045f-.5f*(.3f-p.y) : 1;   // parted over the bodice
    d=std::max(d,-open*.8f);
    if(team) return {d,m.team};
    return {d,edge<.02f || open<.018f ? m.silver : edge<.075f+.025f*std::cos(40*a) ? m.frost : m.white};
}
D trim(v3 p,const M& m) {
    // raised flake on the back, silver piping on the team cloth's hem, and the collar
    float a=std::atan2(p.x,p.z);
    float back=smoothstep(1.2f,2.9f,std::fabs(a));
    v3 c=p-v3(0,.1f,-.012f);
    float hem=.05f+.0525f*(1-std::fabs(std::sin(4*a+.3f)))-.1f*back;
    c.y*=mixf(1,c.y<0 ? .56f : 1,back);
    float shell=ellipsoid(c,{.345f,.228f,.252f})-.011f*std::cos(16*a)*smoothstep(.2f,-.1f,p.y);
    float open=p.z>0 ? std::fabs(p.x)-.045f-.5f*(.3f-p.y) : 1;
    float edge=std::max(std::fabs(std::min(p.y-hem,open)-.006f)-.011f,std::fabs(shell)-.011f);
    D r{edge,m.silver};
    float ruff=std::max(std::fabs(length(v2(p.x,p.z*1.05f+.01f))-.098f-.22f*(p.y-.24f))-.014f,
                        std::max(.2f-p.y,p.y-.305f-.05f*sat(-p.z*9)+.022f*std::cos(12*a)));
    ruff=std::max(ruff,(.75f-std::fabs(a))*.1f);
    r=U(r,ruff,p.y>.28f ? m.silver : m.white);
    return U(r,jewel(p-v3(0,.155f,.155f),.045f,.07f,m.silver,m.glow));
}

// The winter cape: a broad team-coloured fall between two frosted wings. part 0 cloth wing, 1 team fall,
// 2 the fall's silver border and embroidered flake.
constexpr float FALL=.72f;
D cape(v3 p,int wing,int part,const M& m) {
    float len=wing ? FALL*.86f : FALL;
    float t=sat(-p.y/len);
    float w=(wing ? .1f : .135f)+(wing ? .1f : .085f)*t;
    float x=p.x-wing*.1f*t*t;
    float u=x/w;
    float wave=std::sin(5.6f*u+1.2f*t+wing*1.7f);
    float z=p.z+(.006f+.026f*t)*wave-.55f*x*x+.035f*std::sin(4*t);
    float hem=-len*(wing ? .93f-.07f*wing*u : .9f)-(wing ? 0 : .1f*(1-std::fabs(u)))+.018f*std::fabs(std::sin(6*u));
    float edge=std::max(std::fabs(x)-w,(hem-p.y)*.75f);
    edge=std::max(edge,p.y-.05f);
    if(part==1) return {extrude(edge+.016f,z,.012f)*.8f,m.team};
    if(part==2) {
        float rim=std::max(std::fabs(edge+.013f)-.013f,std::fabs(z)-.021f);
        float mark=std::max(flake2({p.x,p.y+.44f},.115f,.0135f),std::fabs(z+.012f)-.016f);
        return rim<mark ? D{rim*.8f,m.silver} : D{mark*.8f,m.white};
    }
    float frost=edge+.05f+.03f*std::sin(21*u+wing)*std::sin(9*p.y);
    return {extrude(edge,z,.014f)*.8f,edge>-.017f ? m.silver : p.y<hem+.1f+.04f*std::sin(13*u) ? m.white : frost>0 && p.y<hem+.16f ? m.frost : wave<-.5f ? m.deep : m.violet};
}

// ------------------------------------------------------------------ arms
D pocket(v3 p,const M& m) {
    // the hanging half of a bell sleeve: a soft folded tube, open below. Z runs toward the hand.
    float t=sat((.03f-p.y)/.42f);
    v2 c{p.x,p.z-.035f-.035f*t};
    v2 e{.052f+.034f*t,.1f+.062f*t};
    float ang=std::atan2(c.x/e.x,c.y/e.y);
    float fold=std::sin(7*ang+2.5f*t);
    float r=length(v2(c.x/e.x,c.y/e.y));
    float side=(r-1)*mixf(e.x,e.y,sq(std::cos(ang)))-.013f*t*fold;
    float hem=p.y+.37f-.05f*std::cos(ang+.7f)+.014f*fold;      // deepest at the back
    float d=std::max(side,-hem);
    d=smax(d,ellipsoid(p-v3(0,-.24f,.05f),{.19f,.33f,.27f}),.03f);
    float in=std::max(side+.02f,-.06f-hem-.02f+.02f);
    in=std::max(in,p.y+.14f);
    bool lining=side<-.013f;
    d=std::max(d,-in);
    return {d*.75f,lining ? m.deep : hem<.02f ? m.silver : hem<.085f+.015f*fold ? m.white : hem<.115f+.015f*fold ? m.frost : fold<-.55f ? m.deep : fold>.5f ? m.lilac : m.violet};
}

// ------------------------------------------------------------------ staff
constexpr float TAIL=1.18f;
D staff(v3 p,const M& m) {
    float y=p.y;
    D r{cyl(p-v3(0,-.2f,0),.024f,.89f),std::cos(62*y+std::atan2(p.x,p.z))>.72f ? m.silver : m.deep};
    for(float k:{-1.02f,-.4f,.3f,.62f}) r=U(r,ccone(p-v3(0,k,0),.024f,.036f,.044f)-.004f,m.silver);
    r=U(r,splinter(rot(p-v3(0,-TAIL+.13f,0),{180,0,0}),.034f,.13f,m.ice));
    // crescent moon, bevelled, standing on a socket
    v2 c{p.x,y-.975f};
    float moon=std::max(length(c)-.262f,.2f-length(c-v2(0,.102f)));
    float bevel=.038f+.35f*std::min(moon,0.f)*-.35f;
    float inner=std::max(length(c)-.24f,.224f-length(c-v2(0,.094f)));
    r=U(r,extrude(moon,p.z,std::min(bevel,.046f))*.9f-.003f,inner<0 && std::fabs(p.z)>.03f ? m.frost : m.white);
    r=U(r,hook(mirrorX(p),{.02f,.6f,0},{.085f,.66f,0},{.1f,.76f,0},.03f,.026f,.012f),m.silver);
    for(int s:{-1,1}) {
        r=U(r,splinter(rot(p-v3(s*.235f,.9f,0),{0,0,-s*112.f}),.028f,.15f,m.ice));
        r=U(r,splinter(rot(p-v3(s*.16f,.79f,0),{0,0,-s*140.f}),.024f,.115f,m.ice));
    }
    // the star it carries
    v3 g=p-v3(0,.915f,0);
    float a=std::atan2(g.z,g.x);
    r=U(r,crystal(g,.062f,.1f,.17f,.07f),std::cos(3*a)>0 ? m.glow : m.ice[1]);
    return U(r,grip(p,.028f,m.look.skin,m.look.skin,m.look.skin));
}

// ------------------------------------------------------------------ skirts
int frostwork(const M& m,float ang,float above,bool inner,bool under) {
    // ice creeping up from the hem in uneven teeth
    float teeth=.1f+.055f*std::sin(9*ang)+.035f*std::sin(23*ang+1)+.02f*std::sin(41*ang);
    if(inner) return m.deep;
    if(above<.022f) return m.silver;
    if(under) return above<teeth*.8f ? m.frost : m.white;
    if(above<teeth) return m.white;
    if(above<teeth+.045f) return m.frost;
    float fold=std::sin(15*ang);
    return above>.62f ? m.violet : fold<-.62f ? m.deep : fold>.35f ? m.lilac : m.violet;
}

struct Skirts { Flare over, under; std::vector<int> bones; };

Skirts sculpt(Asset& a,const M& m) {
    Body b;
    b.hip=.98f; b.spine=.12f; b.chest=.17f; b.neck=.222f; b.head=.105f; b.armOut=0;
    b.clavX=.07f; b.clavY=.19f; b.shoulder=.12f; b.upper=.27f; b.fore=.25f;
    b.thigh=.43f; b.shin=.42f;
    humanoid(a,b);
    constexpr float HS=1.26f;
    a.part("face","head",{-.17f,-.08f,-.18f},{.17f,.32f,.22f},[=](v3 p){D d=visage(p/HS,m.look,.09f,.9f); d.d*=HS; return d;}).voxel=.0027f;
    a.bone("tiara","head",{0,0,0});
    a.part("coif","tiara",{-.27f,-.3f,-.2f},{.27f,.35f,.26f},[=](v3 p){D d=coif(p/HS,m); d.d*=HS; return d;}).voxel=.0038f;
    a.part("crown","tiara",{-.5f,.1f,-.64f},{.5f,.92f,.24f},[=](v3 p){D d=crown(p/HS,m); d.d*=HS; return d;});
    drape(a,"mane","head",{0,.17f,-.09f},{9,0,0},{0,-.45f,-.08f},16);
    a.part("mane","mane",{-.34f,-.6f,-.24f},{.34f,.18f,.16f},[=](v3 p){return mane(p,m);});
    a.part("neck","neck",{-.1f,-.12f,-.1f},{.1f,.16f,.1f},[=](v3 p){return D{rcone(p,{0,-.05f,0},{0,.1f,.01f},.06f,.054f),m.look.skin};});
    a.part("bodice","chest",{-.21f,-.17f,-.16f},{.21f,.29f,.2f},[=](v3 p){return bodice(p,m);});
    a.part("frost","chest",{-.38f,-.36f,-.32f},{.38f,.34f,.28f},[=](v3 p){return mantle(p,m,false);});
    a.part("banner","chest",{-.36f,-.26f,-.3f},{.36f,.36f,.26f},[=](v3 p){return mantle(p,m,true);}).team=true;
    a.part("trim","chest",{-.36f,-.26f,-.3f},{.36f,.39f,.27f},[=](v3 p){return trim(p,m);});
    const v3 pin[]={{.15f,.07f,-.17f},{0,.08f,-.205f},{-.15f,.07f,-.17f}};
    for(int i=0;i<3;++i) {
        int w=1-i;
        std::string n="cape"+std::to_string(i);
        drape(a,n,"chest",pin[i],{12,w*-16.f,w*7.f},{0,-FALL,0},16);
        if(w) a.part(n,n,{-.36f,-.84f,-.14f},{.36f,.08f,.16f},[=](v3 p){return cape(p,w,0,m);});
    }
    a.part("fall","cape1",{-.26f,-.86f,-.12f},{.26f,.08f,.12f},[=](v3 p){return cape(p,0,1,m);}).team=true;
    a.part("braid","cape1",{-.26f,-.88f,-.13f},{.26f,.08f,.13f},[=](v3 p){return cape(p,0,2,m);});
    a.part("waist","spine",{-.2f,-.2f,-.16f},{.2f,.34f,.16f},[=](v3 p){return waist(p,m);});
    a.part("sash","pelvis",{-.24f,-.18f,-.2f},{.24f,.16f,.24f},[=](v3 p){return sash(p,m);});
    for(int s:{-1,1}) {
        std::string x=suffix(s);
        a.bone("reach"+x,"chest",{0,0,0});
        side(a,"arm",s,{-.13f,-.36f,-.13f},{.14f,.14f,.13f},[=](v3 p){
            float d=smin(rcone(p,{0,-.01f,0},{0,-.27f,0},.056f,.058f),ellipsoid(p-v3(0,-.085f,0),{.07f,.09f,.074f}),.03f);
            float band=std::fabs(p.y+.2f);
            return D{d-(band<.016f ? .008f : 0),band<.016f ? m.silver : std::cos(30*std::atan2(p.x,p.z))<-.6f ? m.deep : m.violet};
        });
        side(a,"fore",s,{-.17f,-.28f,-.17f},{.17f,.1f,.17f},[=](v3 p){
            float t=sat(-p.y/.23f);
            float r=length(v2(p.x,p.z));
            float ang=std::atan2(p.x,p.z);
            float bell=.066f+.078f*t*t+.006f*std::cos(9*ang)*t;
            float hem=p.y+.218f+.018f*std::cos(5*ang);
            float shell=std::max({r-bell,-hem,p.y-.05f});
            shell=std::max(shell,-std::max(r-bell+.024f,.03f-hem-.04f+0*r));
            D d{shell,hem<.02f ? m.silver : hem<.07f ? m.white : m.violet};
            if(r<bell-.016f) d.m=m.deep;
            d=U(d,rcone(p,{0,0,0},{0,-.25f,0},.05f,.034f),m.look.skin);
            return d;
        });
        drape(a,"cuff"+x,"fore"+x,{0,-.14f,0},{0,0,0},{0,-.42f,0},26);
        side(a,"cuff",s,{-.12f,-.56f,-.2f},{.13f,.1f,.23f},[=](v3 p){return pocket(p,m);});
        side(a,"thigh",s,{-.12f,-.54f,-.12f},v3(.12f),[=](v3 p){return D{rcone(p,{0,0,0},{0,-.43f,0},.07f,.045f),m.white};});
        side(a,"shin",s,{-.11f,-.5f,-.11f},v3(.11f),[=](v3 p){
            float d=rcone(p,{0,0,0},{0,-.41f,0},.045f,.05f);
            return D{d,std::fabs(p.y+.185f)<.016f ? m.silver : m.white};
        });
        side(a,"foot",s,{-.1f,-.1f,-.11f},{.1f,.1f,.25f},[=](v3 p){
            float heel=ellipsoid(p-v3(0,-.012f,-.012f),{.06f,.072f,.07f});
            float toe=rcone(p,{0,-.034f,.03f},{0,-.044f,.16f},.054f,.026f);
            float d=std::max(smin(heel,toe,.03f),-.07f-p.y);
            return D{d,p.y<-.054f ? m.deep : p.z>.1f ? m.silver : m.white};
        });
    }
    a.part("palm","hand_l",{-.15f,-.28f,-.07f},{.11f,.08f,.17f},[=](v3 p){p.x=-p.x; return openPalm(p,m.look.skin,.34f,1.2f,1.16f);});
    a.part("wrist","hand_r",v3(-.08f),v3(.08f),[=](v3 p){return D{rcone(p,{0,.01f,0},{0,-.04f,0},.036f,.038f),m.look.skin};});
    a.bone("staff","hand_r",{0,-.062f,0});
    a.part("staff","staff",{-.42f,-1.22f,-.12f},{.42f,1.28f,.12f},[=](v3 p){return staff(p,m);});

    Skirts S;
    Flare& u=S.under;
    u.name="slip"; u.c={0,-.01f,.0f}; u.len=.9f; u.r0=.135f; u.r1=.38f; u.depth=.92f; u.flare=1.15f; u.th=.009f;
    u.folds=18; u.foldAmp=.02f; u.at={0,90,180,270}; u.half=52;
    u.hemRise=[](float g){return .028f+.016f*std::cos(18*g);};
    u.paint=[=](float g,float above,float,bool in,int){return frostwork(m,g,above,in,true);};
    u.stiff=80; u.damp=9; u.maxAngle=26; u.grav=3;
    Flare& o=S.over;
    o.name="skirt"; o.c={0,.02f,0}; o.len=.94f; o.r0=.155f; o.r1=.54f; o.depth=.93f; o.flare=1.2f; o.th=.0105f;
    o.folds=15; o.foldAmp=.034f; o.at={52,104,156,208,260,308}; o.half=33; o.layer=.012f;
    // long behind and to her left, caught up at the front where the slip shows
    o.hemRise=[](float g){
        float f=.5f+.5f*std::cos(g-.35f);
        return .012f+.2f*std::pow(f,2.4f)+.036f*std::fabs(std::sin(3.5f*g))-.0f;
    };
    o.paint=[=](float g,float above,float,bool in,int) {
        float d=std::fabs(g);
        if(!in && d<.36f+.02f*std::sin(60*above)) return d<.335f+.0f ? m.silver : m.white;
        if(!in && d>1.2f) {
            // a flake worked into the middle of every rear gore
            float gg=g/DEG+(g<0 ? 360 : 0);
            float c=52*std::round(gg/52);
            float f=flake2({(gg-c)*DEG*.41f,above-.36f},.1f,.0105f);
            if(f<0) return m.white;
            if(f<.012f) return m.deep;
        }
        return frostwork(m,g,above,in,false);
    };
    o.stiff=70; o.damp=8; o.maxAngle=24; o.grav=3;
    casters::addFlare(a,u);
    S.bones=casters::addFlare(a,o);
    return S;
}

// ------------------------------------------------------------------ motion
void animate(Asset& a,const Skirts& S) {
    std::vector<Footing> land;
    footing(a,land,{"foot_l","foot_r"},.011f);
    footing(a,land,{"shin_l","shin_r","thigh_l","thigh_r","sash","bodice","face","frost","crown"},.027f);
    auto wide=std::make_shared<casters::SkirtCollide>();
    wide->F=S.over; wide->bones=S.bones; wide->parent=a.boneIndex("pelvis"); wide->legs(a);
    auto slip=std::make_shared<casters::SkirtCollide>();
    slip->F=S.under; slip->parent=a.boneIndex("pelvis"); slip->legs(a);
    for(int i=0;i<4;++i) slip->bones.push_back(a.boneIndex("slip"+std::to_string(i)));
    for(auto& k:{wide,slip}) for(int s:{-1,1}) {
        k->pts.push_back({a.boneIndex("thigh"+suffix(s)),{0,-.24f,0},.07f});
        k->pts.push_back({a.boneIndex("thigh"+suffix(s)),{0,-.41f,0},.088f});
        k->pts.push_back({a.boneIndex("shin"+suffix(s)),{0,-.08f,.01f},.06f});
        k->margin=k==slip ? .012f : .05f;
        k->share=.7f;
        k->maxPush=44;
    }
    a.rig=[&a,land,wide,slip](Pose& p) {
        settle(a,p,land);
        // the cape hangs clear of the skirt however far she leans back
        v3 up=fk(a,p,a.boneIndex("chest")).r.c1;
        float tip=std::asin(clampf(up.z,-1,1))/DEG;
        for(int i=0;i<3;++i) p.rot[a.boneIndex("cape"+std::to_string(i))].x-=tip<0 ? tip : .45f*std::min(tip,30.f);
        // Stand the staff on the ground where the key asks for it (reach_r's spare turn is the weight),
        // and never let it sink through.
        float& weight=p.rot[a.boneIndex("reach_r")].x;
        int hold=a.boneIndex("reach_r");
        for(int n=0;n<4;++n) {
            Pose q=p;
            reach(a,q,1);
            orient(a,q,"staff",euler(q.rot[a.boneIndex("staff")]));
            Xf w=fk(a,q,a.boneIndex("staff"));
            float low=w(v3(0,-TAIL,0)).y;
            for(v3 k:{v3(.2f,.8f,0),v3(-.2f,.8f,0),v3(.3f,1.05f,0),v3(-.3f,1.05f,0),v3(.16f,1.2f,0),v3(-.16f,1.2f,0)}) low=std::min(low,w(k).y-.04f);
            v3 shift=transpose(fk(a,p,a.boneIndex("chest")).r)*v3(0,low<0 ? -low+.004f : -low*weight/100,0);
            p.pos[hold]+=shift;
        }
        for(int s:{-1,1}) {
            std::string x=suffix(s);
            v3 turn=p.rot[a.boneIndex("reach"+x)];
            reach(a,p,s);
            if(s<0) orient(a,p,"hand"+x,euler(turn));
            m3 fore=fk(a,p,a.boneIndex("fore"+x)).r;
            v3 f=-fore.c1;
            v3 front=fk(a,p,a.boneIndex("chest")).r.c2;
            v3 z=normalize(v3(f.x,0,f.z)+v3(front.x,0,front.z)*.22f);
            v3 y=normalize(v3(0,1,0)-v3(f.x,0,f.z)*.18f);   // trails a little behind a raised arm
            v3 xx=normalize(cross(y,z));
            orient(a,p,"cuff"+x,m3{xx,y,cross(xx,y)});
        }
        orient(a,p,"staff",euler(p.rot[a.boneIndex("staff")]));
        wide->apply(p);
        slip->apply(p);
        // the side and rear of the slip never swing out past the gores that cover them
        static const int cover[][2]={{0,1},{2,3},{4,5}};
        for(int i=0;i<3;++i) {
            float l=p.rot[wide->bones[cover[i][0]]].x,r=p.rot[wide->bones[cover[i][1]]].x;
            float& x=p.rot[slip->bones[i+1]].x;
            x=std::max(x,std::max(l,r)+3);
        }
    };
    // open hand, palm up, fingers out to her left and forward
    auto hand=[&](Pose& p,v3 fingers,v3 palm) {
        v3 y=-normalize(fingers),z=normalize(palm-y*dot(palm,y));
        p.rot[a.boneIndex("reach_l")]=toEuler(m3{cross(y,z),y,z});
    };
    auto stand=[&](float u) {
        float s1=std::sin(2*PI*u),c1=std::cos(2*PI*u);
        Pose p=a.pose();
        Sym s{a,p};
        s.t("root",.012f*s1,-.03f+.008f*c1,0).r("pelvis",2,14,-4).r("spine",-3,-4,3).r("chest",-4-1.5f*s1,-14,5);
        s.r("head",2+1.5f*s1,-12,-6+s1).t("reach_r",.47f,-.1f,.27f).r("reach_r",100).r("staff",-11,8,-10);
        s.t("reach_l",-.44f,-.02f+.02f*s1,.2f);
        hand(p,{-.7f,.25f,.6f},{.12f,1,.1f});
        foot(a,p,1,{.15f,.07f,-.1f},24,0,4);
        foot(a,p,-1,{-.14f,.07f,.14f},-14,0,4);
        s.r("mane",2*c1,0,2*s1);
        p.glow=1+.25f*s1;
        return p;
    };
    {
        auto& c=a.clip("idle",16,8,true);
        for(int i=0;i<8;++i) c.keys.push_back({i/8.f,stand(i/8.f)});
    }
    {
        auto& c=a.clip("run",12,16,true);
        c.travel={0,0,3.6f};
        for(int i=0;i<12;++i) {
            float t=i/12.f,u=std::sin(2*PI*t),v=std::cos(2*PI*t);
            Pose p=a.pose();
            Sym s{a,p};
            s.t("root",.014f*u,-.045f+.02f*std::cos(4*PI*t),0).r("pelvis",12,-8*v,3*u).r("spine",8,0,0).r("chest",6,10*v-6,-2*u);
            s.r("head",-18,-2*v,0).t("reach_r",.36f,-.16f+.02f*u,.2f+.05f*v).r("staff",52+3*u,18,-24);
            s.t("reach_l",-.4f,-.14f-.03f*u,-.16f-.07f*v);
            hand(p,{-.6f,-.3f,-.7f},{0,-.2f,1});
            for(int i2=0;i2<7;++i2) if(i2<6) s.r("skirt"+std::to_string(i2),(i2==2 || i2==3 ? 5 : 2)*u,0,3*v);
            step(a,p,t,.1f,.2f,.07f,.13f);
            c.keys.push_back({t,p});
        }
    }
    Pose rest=stand(0);
    {
        // Crescent drawn back over the shoulder, then whipped down at the target.
        auto& c=a.clip("attack",17,20,false,9);
        Pose wind=rest,hit=rest;
        Sym{a,wind}.r("reach_r",0).t("root",-.03f,-.05f,-.07f).r("pelvis",-2,2,-3).r("chest",-10,-40,4).r("spine",-5,-8).r("head",4,34,-4)
            .t("reach_r",.28f,.27f,.02f).r("staff",-52,-30,-22).t("reach_l",-.34f,.06f,.36f);
        hand(wind,{-.2f,.5f,.9f},{.2f,.5f,-1});
        Sym{a,hit}.r("reach_r",0).t("root",0,-.09f,.12f).r("pelvis",8,12,2).r("spine",10,12).r("chest",12,34,-5).r("head",-20,-36,0)
            .t("reach_r",.2f,.02f,.47f).r("staff",78,-8,0).t("reach_l",-.44f,-.1f,-.14f);
        hand(hit,{-.8f,-.2f,-.5f},{.2f,-.3f,1});
        foot(a,hit,1,{.15f,.07f,-.2f},26,10,4);
        foot(a,hit,-1,{-.13f,.07f,.27f},-6,0,4);
        hit.glow=3;
        Pose past=hit;
        Sym{a,past}.r("staff",96,-22,0).r("chest",15,42,-6).t("reach_r",.14f,-.1f,.45f);
        c.keys={{0,rest},{.34f,wind,.8f,1.8f},{9.f/16,hit,0,1},{.7f,past,.7f},{1,rest,1}};
    }
    {
        // Both arms lift and the star flares; then the staff is driven into the ground.
        auto& c=a.clip("cast",21,20,false,11);
        Pose lift=rest,slam=rest;
        Sym{a,lift}.r("reach_r",0).t("root",0,.0f,-.04f).r("pelvis",-3,0,0).r("spine",-8).r("chest",-14,0,0).r("head",-14,0,0)
            .t("reach_r",.3f,.52f,.2f).r("staff",4,0,-12).t("reach_l",-.34f,.5f,.16f).r("mane",-10);
        hand(lift,{-.3f,1,.1f},{.5f,.2f,1});
        foot(a,lift,1,{.13f,.09f,-.06f},20,18,4);
        foot(a,lift,-1,{-.13f,.09f,.1f},-12,18,4);
        lift.glow=2.2f;
        Sym{a,slam}.t("root",.02f,-.17f,.08f).r("pelvis",8,10,0).r("spine",12).r("chest",16,-8,3).r("head",-16,0,0)
            .t("reach_r",.26f,-.02f,.38f).r("staff",2,8,-3).t("reach_l",-.47f,.2f,-.08f);
        hand(slam,{-1,.35f,-.2f},{.1f,-.6f,1});
        foot(a,slam,1,{.18f,.07f,-.22f},30,8,8);
        foot(a,slam,-1,{-.17f,.07f,.22f},-16,0,8);
        slam.glow=3.2f;
        Pose hold=slam;
        Sym{a,hold}.t("root",.02f,-.15f,.07f).r("chest",12,-8,3);
        c.keys={{0,rest},{.33f,lift,.6f},{.44f,lift,1,2.2f},{.55f,slam,.2f},{.74f,hold,.7f},{1,rest,1}};
        c.fx=[&a](float t,Pose& p) {
            // skirts balloon on the way up and burst outward from the strike
            float puff=8*smoothstep(.1f,.35f,t)*smoothstep(.5f,.42f,t)+9*smoothstep(.5f,.58f,t)*smoothstep(.95f,.62f,t);
            for(int i=0;i<6;++i) p.rot[a.boneIndex("skirt"+std::to_string(i))].x-=puff;
            for(int i=0;i<4;++i) p.rot[a.boneIndex("slip"+std::to_string(i))].x-=puff*.6f;
        };
    }
    {
        auto& c=a.clip("death",14,14,false);
        Pose hurt=rest,kneel=rest,down=a.pose();
        Sym{a,hurt}.r("reach_r",0).t("root",0,-.04f,-.06f).r("spine",-12).r("chest",-16,10,8).r("head",-18,10,12)
            .t("reach_r",.44f,.12f,.1f).r("staff",-6,20,-38).t("reach_l",-.4f,.2f,.14f);
        Sym{a,kneel}.r("reach_r",0).t("root",0,-.45f,.02f).r("pelvis",6,6,0).r("spine",18).r("chest",16,-6,6).r("head",16,-8,6)
            .both("thigh",-22,6,6).both("shin",98).both("foot",22).t("reach_r",.4f,-.06f,.26f).r("staff",24,16,-38)
            .t("reach_l",-.3f,-.22f,.24f);
        hand(kneel,{-.3f,-.8f,.5f},{0,-.6f,-.5f});
        Sym{a,down}.r("reach_r",100).t("root",0,-.74f,.0f).r("pelvis",4,8,-4).r("spine",58,0,-6).r("chest",28,-6,-4).r("head",10,44,0)
            .both("thigh",-72,20,4).both("shin",150).both("foot",30)
            .t("reach_r",.42f,.12f,.22f).r("staff",86,52,0).t("reach_l",-.36f,.16f,.3f).r("mane",-40,0,10).r("cape0",-34).r("cape1",-34).r("cape2",-34);
        hand(down,{-.5f,-.1f,.9f},{.1f,1,.1f});
        down.glow=.05f;
        c.keys={{0,rest},{.15f,hurt,.5f},{.45f,kneel,.5f,1.4f},{.78f,down,.9f},{1,down,1}};
    }
}
} // namespace

static void build(Asset& a) {
    using namespace strike;
    settings(a,2.36f,38);
    a.anchor={96,130};
    M m;
    auto dye=[&](int c,int shade,int top,float amt){Material k=cloth(rgb(c),rgb(shade)); k.top=rgb(top); k.topAmt=amt; k.edge=.22f; return a.mat(k);};
    auto glass=[&](int c,int top){Material k=metal(rgb(c),70,.9f,.7f); k.metal=0; k.edge=.45f; k.emit=rgb(c); k.emitPower=.3f; k.top=rgb(top); k.topAmt=.4f; k.vary=.12f; return a.mat(k);};
    m.lilac=dye(0xb6a0ea,0x9c84d8,0xd8ccfa,.4f);
    m.violet=dye(0x9a80d6,0x836ac4,0xc0aef0,.45f);
    m.deep=dye(0x6a55ac,0x574595,0x8d78cc,.3f);
    m.white=dye(0xe6eefb,0xc3cdf0,0xffffff,.5f);
    m.frost=dye(0xa9dcf4,0x8cc4ea,0xdff6ff,.5f);
    {auto k=metal(rgb(0xb6c8e8),34,.6f,.4f); k.metal=.24f; k.top=rgb(0xffffff); k.topAmt=.55f; m.silver=a.mat(k);}
    m.steel=alloy(a,0x7c90bb,0xc5d7f2);
    m.hair=dye(0xd6c9f4,0xb9a6e6,0xf3ecff,.4f);
    m.lock=dye(0xf0eaff,0xd8cdf7,0xffffff,.4f);
    m.shade=dye(0x9d88cf,0x8a75c0,0xb8a6e4,.3f);
    m.glow=a.mat(glow(rgb(0x6fe6ff),1.5f));
    m.dark=a.mat(flat(rgb(0x33275c)));
    // a little light of its own, so that the face carries under the crown at match distance
    {auto k=skin(rgb(0xffe6df),rgb(0xf6c9cb)); k.emit=rgb(0xf3cfd0); k.emitPower=.4f; m.skin=a.mat(k);}
    m.ice[0]=glass(0xf2fbff,0xffffff);
    m.ice[1]=glass(0x9fe0f8,0xd9f6ff);
    m.ice[2]=glass(0xc0b4f2,0xe4defc);
    m.look={m.skin,[&]{auto k=skin(rgb(0xd0648a)); k.emit=rgb(0xc85c84); k.emitPower=.4f; return a.mat(k);}(),m.dark,m.shade,a.mat(glow(rgb(0xd9f4ff),.5f,.1f,false)),a.mat(glow(rgb(0x2fb4f0),.9f,.3f))};
    m.team=banner(a);
    Skirts S=sculpt(a,m);
    animate(a,S);
}
FORGE_ASSET("hero2",build);
