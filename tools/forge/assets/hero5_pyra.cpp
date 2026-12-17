// Embra, the Ember Witch. Her hair is a standing fire, her skirt burns upward from a flame-cut hem and
// a small sun rides in her left palm. One shoulder is bare; the other carries a half-cape in team cloth.
#include "kit_casters.h"
#include "kit_strike.h"

namespace {
using namespace strike;
using casters::Flare;

struct M {
    int wine, crimson, rose, coal, ash, gold, bronze, skin, mark, team;
    int fire[5];   // root red, ember, orange, amber, white-hot
    Look look;
};

// Heat 0..1 to a flame material. The steps are uneven so that the bands read as licks, not stripes.
int heat(const M& m,float t) {
    return m.fire[t<.27f ? 0 : t<.48f ? 1 : t<.7f ? 2 : t<.88f ? 3 : 4];
}
struct Lick { v3 a,b,c,d; float r; };
D licks(v3 p,const Lick* k,int n,const M& m,float blend,float cool=0,float root=.95f) {
    D r=NONE;
    for(int i=0;i<n;++i) {
        Tress t=tress(p,k[i].a,k[i].b,k[i].c,k[i].d,k[i].r,root,.005f,12);
        float ang=std::atan2(t.off.x,t.off.z);
        float strand=std::cos(3*ang+5*t.t+1.7f*i);
        r=SU(r,t.d-.005f*strand*(1-t.t),heat(m,t.t+.13f*strand-cool),blend);
    }
    return r;
}

// ------------------------------------------------------------------ head
D tabard(v3 p,const M& m);
D face(v3 p,const M& m) {
    D r=visage(p,m.look,.08f,1.f);
    v3 q=mirrorX(p);
    r=U(r,ellipsoid(q-v3(.1f,.085f,-.004f),{.016f,.032f,.022f}),m.skin);
    return U(r,ellipsoid(q-v3(.108f,.028f,.004f),{.014f,.032f,.014f}),m.gold);
}
D mop(v3 p,const M& m) {
    float cap=ellipsoid(p-v3(0,.13f,-.016f),{.118f,.124f,.124f});
    float brow=p.y-.172f-.2f*std::fabs(p.x-.02f)+.25f*(p.z-.08f);
    cap=std::max(cap,-std::max(.006f-p.z,brow));
    float comb=std::sin(20*std::atan2(p.x-.02f,p.y-.02f));
    D r{cap-.003f*comb,comb>.55f ? m.fire[1] : m.fire[0]};
    static const Lick k[]={
        // brushed up off the brow
        {{.015f,.19f,.1f},{.06f,.27f,.16f},{.12f,.29f,.05f},{.16f,.36f,-.08f},.042f},
        {{.03f,.19f,.1f},{-.04f,.29f,.17f},{-.12f,.28f,.07f},{-.18f,.35f,-.05f},.046f},
        // tongues curling out before the ears
        {{.105f,.15f,.03f},{.145f,.05f,.06f},{.12f,-.03f,.07f},{.2f,-.07f,.05f},.03f},
        {{-.105f,.15f,.03f},{-.15f,.04f,.06f},{-.12f,-.06f,.08f},{-.215f,-.12f,.06f},.034f}};
    r=SU(r,licks(p,k,4,m,.008f,.06f),.01f);
    // gold diadem, rising to an ember
    v3 c=p-v3(0,.165f,-.006f);
    c.y+=.1f*(c.z-.02f)-.22f*std::max(0.f,c.z-.085f);
    float ring=length(v2(std::max(std::fabs(length(v2(c.x,c.z/1.06f))-.122f)-.006f,0.f),std::max(std::fabs(c.y)-.011f,0.f)))-.005f;
    r=U(r,std::max(ring,.02f-p.z),m.gold);
    return U(r,jewel(rot(p-v3(0,.178f,.13f),{-12,0,0}),.026f,.048f,m.gold,m.fire[3]));
}
// The standing fire: a crest over the crown and a mane streaming behind.
D crest(v3 p,const M& m) {
    static const Lick k[]={
        {{0,-.06f,-.02f},{.04f,.14f,.07f},{.13f,.3f,-.17f},{-.03f,.6f,-.09f},.083f},
        {{.06f,-.07f,0},{.18f,.1f,.04f},{.05f,.25f,-.13f},{.21f,.43f,-.1f},.066f},
        {{-.06f,-.07f,0},{-.19f,.1f,.04f},{-.06f,.23f,-.13f},{-.24f,.38f,-.08f},.066f},
        {{.02f,-.07f,-.06f},{-.09f,.12f,-.12f},{.08f,.24f,-.29f},{.03f,.47f,-.3f},.075f},
        {{.03f,0,-.02f},{.11f,.2f,0},{-.01f,.31f,-.1f},{.1f,.52f,-.13f},.045f},
        {{-.03f,0,-.02f},{-.12f,.19f,0},{.02f,.3f,-.1f},{-.13f,.53f,-.16f},.045f}};
    return licks(p,k,6,m,.018f);
}
D mane(v3 p,const M& m) {
    static const Lick k[]={
        {{0,.04f,.04f},{.03f,.12f,-.13f},{.09f,.16f,-.25f},{-.04f,.44f,-.31f},.085f},
        {{.06f,.04f,.04f},{.2f,.04f,-.08f},{.13f,.16f,-.2f},{.32f,.31f,-.2f},.07f},
        {{-.06f,.04f,.04f},{-.2f,.04f,-.08f},{-.14f,.14f,-.2f},{-.33f,.25f,-.21f},.07f},
        {{.05f,-.03f,.03f},{.17f,-.1f,-.08f},{.14f,-.1f,-.2f},{.33f,.07f,-.21f},.066f},
        {{-.05f,-.03f,.03f},{-.16f,-.11f,-.08f},{-.14f,-.14f,-.19f},{-.33f,.0f,-.22f},.066f},
        {{.04f,-.02f,.02f},{.07f,-.14f,-.13f},{.1f,-.25f,-.07f},{.2f,-.28f,-.17f},.062f},
        {{-.04f,-.02f,.02f},{-.06f,-.16f,-.13f},{-.08f,-.28f,-.07f},{-.19f,-.33f,-.17f},.062f},
        {{0,.02f,0},{.0f,-.08f,-.17f},{.03f,-.24f,-.09f},{-.02f,-.36f,-.19f},.07f}};
    D scalp{ellipsoid(p-v3(0,-.04f,.03f),{.13f,.15f,.11f}),m.fire[0]};
    return SU(scalp,licks(p,k,8,m,.018f),.02f);
}

// ------------------------------------------------------------------ trunk
D bodice(v3 p,const M& m) {
    v3 q=mirrorX(p);
    float rib=ellipsoid(p-v3(0,.06f,0),{.16f,.2f,.12f});
    float bust=ellipsoid(q-v3(.064f,.07f,.07f),{.077f,.076f,.07f});
    float yoke=rcone(q,{0,.165f,-.01f},{.17f,.175f,-.01f},.066f,.052f);
    float d=smin(smin(rib,bust,.035f),yoke,.05f);
    float neckline=p.y-.115f-.28f*q.x*(p.z>0 ? 1 : .4f)+.05f*sat(1-q.x/.05f);
    if(neckline>0) {
        float collar=std::fabs(p.y-.175f-.5f*q.x);
        return {d,p.z>0 && q.x>.03f && collar<.007f ? m.mark : m.skin};
    }
    float seam=std::fabs(q.x-.045f-.3f*p.y);
    bool trim=neckline>-.024f;
    return {d-(trim ? .012f : 0),trim ? m.gold : seam<.01f ? m.gold : q.x<.045f+.3f*p.y ? m.rose : m.crimson};
}
D corset(v3 p,const M& m) {
    float u=sat((p.y+.1f)/.3f);
    float d=ellipsoid(p-v3(0,.07f,0),{.152f+.02f*u,.235f,.118f+.01f*u});
    float x=std::fabs(p.x);
    float band=std::fabs(std::fmod(p.y-.5f*x+1,.07f)-.035f);
    bool strap=band<.011f;
    return {d-.008f*smoothstep(.016f,.008f,band),strap ? m.bronze : m.coal};
}
D girdle(v3 p,const M& m) {
    float y=p.y-.03f-.16f*p.x;
    D r{ellipsoid(p-v3(0,-.015f,0),{.186f,.13f,.156f}),m.coal};
    float ring=std::max(length(v2(p.x,p.z*1.2f))-.188f,std::fabs(y)-.036f)-.006f;
    r=U(r,ring,std::fabs(y)>.025f ? m.gold : m.coal);
    // three hanging lozenges and the great ember buckle
    r=U(r,jewel(p-v3(0,.028f,.17f),.07f,.092f,m.gold,m.fire[2]));
    v3 q=mirrorX(p);
    return U(r,jewel(rot(q-v3(.1f,.0f,.14f),{0,34,0}),.034f,.062f,m.gold,m.fire[3]));
}
// Team cowl over her right shoulder, gathered at a brooch.
D cowl(v3 p,const M& m,bool team) {
    v3 c=p-v3(.135f,.115f,-.008f);
    c=rot(c,{0,0,16});
    float fold=std::cos(52*length(p-v3(0,.27f,.03f)));   // swags hanging from the neck
    float shell=ellipsoid(c,{.2f,.155f,.185f})-.007f*fold;
    float hem=p.y-.05f+.45f*(p.x-.2f)*(p.x>.2f);
    float inner=p.x+.015f-.55f*(p.y-.16f);                 // falls from the neck to the breastbone
    float edge=std::min(hem,inner);
    if(team) return {std::max(shell,-edge*.85f),m.team};
    D r{std::max({shell-.011f,-.022f-shell,std::fabs(edge-.002f)-.014f})*.85f,m.gold};
    return U(r,jewel(rot(p-v3(.06f,.12f,.178f),{-12,10,0}),.048f,.06f,m.gold,m.fire[2]));
}
constexpr float FALL=.8f;
D cape(v3 p,int part,const M& m) {
    float t=sat(-p.y/FALL);
    float w=.14f+.13f*t;
    float x=p.x-.07f*t*t;
    float u=x/w;
    float wave=std::sin(5.8f*u+1.5f*t);
    float z=p.z+(.008f+.03f*t)*wave-.5f*x*x+.045f*std::sin(4*t);
    // the hem is cut into tongues
    float hem=-FALL*(.92f+.06f*u)+.15f*std::pow(std::fabs(std::sin(4.2f*u+.5f)),.8f);
    float edge=std::max({std::fabs(x)-w,(hem-p.y)*.5f,p.y-.05f});
    if(part==0) return {extrude(edge,z,.013f)*.75f,m.team};
    float rim=std::max(std::fabs(edge+.011f)-.012f,std::fabs(z)-.021f);
    // a rising flame in gold
    v2 e{p.x-.03f,p.y+.4f};
    static const v2 blaze[]={{.01f,.2f},{.05f,.07f},{.095f,.11f},{.092f,-.05f},{.045f,-.115f},{-.04f,-.115f},{-.09f,-.04f},{-.062f,.05f},{-.03f,.02f}};
    static const v2 heart[]={{0,.06f},{.045f,-.04f},{.012f,-.085f},{-.02f,-.085f},{-.045f,-.04f}};
    float mark=std::max({poly2(e,blaze,9),-poly2(e,heart,5),std::fabs(z+.012f)-.017f});
    return rim<mark ? D{rim*.75f,m.gold} : D{mark*.75f,m.fire[3]};
}

// ------------------------------------------------------------------ the sun in her hand
D sun(v3 p,const M& m) {
    float n=fbm(p*13.f,3,5u);
    D r{length(p)-.112f-.008f*n,n>.12f ? m.fire[4] : n>-.12f ? m.fire[3] : m.fire[2]};
    // four licks wind round it and meet in one tongue above
    D f=NONE;
    for(int i=0;i<4;++i) {
        v3 q=rotY(i*90.f+20)*p;
        float h=.3f-.045f*i;
        Tress t=tress(q,{.075f,-.05f,.04f},{.17f,.06f,-.05f},{.02f,.17f,-.1f},{.02f,h,.01f},.046f,.6f,.004f,11);
        f=SU(f,t.d,heat(m,.95f-.75f*t.t),.02f);
    }
    return SU(r,f,.022f);
}

// ------------------------------------------------------------------ skirt
// Fire climbing the cloth: uneven tongues above the hem. 0 at the hem, 1 where the cloth takes over.
float burn(float g,float above) {
    float best=9;
    for(int i=0;i<2;++i) {
        float n=i ? 17.f : 11.f,s=g/(2*PI)*n+i*.37f,k=std::floor(s);
        float h=(i ? .15f : .27f)*(.65f+.7f*hashf(hash32((uint32_t)(int(k+64)%64)*97u+i*13u)));
        float lean=.35f*std::sin(above*16+k*2);
        float x=std::fabs(s-k-.5f-lean*above)*2;
        best=std::min(best,above/(h*std::max(.02f,1-x*x)));
    }
    return best;
}
Flare sculpt(Asset& a,const M& m,std::vector<int>& bones) {
    Body b;
    b.hip=.98f; b.spine=.12f; b.chest=.17f; b.neck=.222f; b.head=.1f; b.armOut=0;
    b.clavX=.07f; b.clavY=.18f; b.shoulder=.125f; b.upper=.27f; b.fore=.25f;
    b.thigh=.43f; b.shin=.42f;
    humanoid(a,b);
    constexpr float HS=1.25f;
    auto big=[=](D d){d.d*=HS; return d;};
    a.part("face","head",{-.19f,-.1f,-.18f},{.19f,.32f,.22f},[=](v3 p){return big(face(p/HS,m));}).voxel=.0027f;
    a.bone("tiara","head",{0,0,0});
    a.part("mop","tiara",{-.3f,-.2f,-.21f},{.28f,.5f,.28f},[=](v3 p){return big(mop(p/HS,m));}).voxel=.0038f;
    drape(a,"crest","head",{0,.24f,-.03f},{0,0,0},{0,.5f,-.15f},12);
    a.part("crest","crest",{-.36f,-.24f,-.52f},{.34f,.82f,.3f},[=](v3 p){return big(crest(p/HS,m));});
    drape(a,"mane","head",{0,.17f,-.08f},{0,0,0},{0,.1f,-.4f},12);
    a.part("mane","mane",{-.46f,-.5f,-.46f},{.46f,.6f,.22f},[=](v3 p){return big(mane(p/HS,m));});
    for(const char* n:{"crest","mane"}) a.bones[a.boneIndex(n)].grav=0;

    a.part("neck","neck",{-.1f,-.14f,-.1f},{.1f,.17f,.1f},[=](v3 p){
        float y=std::fabs(p.y-.005f);
        D d{rcone(p,{0,-.07f,0},{0,.1f,.01f},.061f,.053f),m.skin};
        return U(d,std::max(std::fabs(length(v2(p.x,p.z))-.06f)-.008f,y-.016f)-.004f,m.gold);
    });
    a.part("bodice","chest",{-.25f,-.18f,-.17f},{.25f,.28f,.2f},[=](v3 p){return bodice(p,m);});
    a.part("cowl","chest",{-.12f,-.1f,-.23f},{.38f,.34f,.23f},[=](v3 p){return cowl(p,m,true);}).team=true;
    a.part("brooch","chest",{-.13f,-.11f,-.24f},{.4f,.35f,.25f},[=](v3 p){return cowl(p,m,false);});
    drape(a,"cape","chest",{.1f,.1f,-.165f},{12,-6,4},{0,-FALL,0},18);
    a.part("cape","cape",{-.3f,-.88f,-.16f},{.42f,.08f,.16f},[=](v3 p){return cape(p,0,m);}).team=true;
    a.part("hem","cape",{-.32f,-.9f,-.17f},{.43f,.09f,.17f},[=](v3 p){return cape(p,1,m);});
    a.part("corset","spine",{-.2f,-.2f,-.16f},{.2f,.34f,.16f},[=](v3 p){return corset(p,m);});
    a.part("girdle","pelvis",{-.24f,-.18f,-.2f},{.24f,.16f,.24f},[=](v3 p){return girdle(p,m);});
    drape(a,"tabard","pelvis",{-.02f,-.01f,.168f},{-8,-4,0},{0,-.55f,0},20);
    a.part("tabard","tabard",{-.15f,-.62f,-.07f},{.15f,.06f,.09f},[=](v3 p){return tabard(p,m);});
    for(int s:{-1,1}) {
        std::string x=suffix(s);
        a.bone("reach"+x,"chest",{0,0,0});
        side(a,"arm",s,{-.17f,-.35f,-.17f},{.17f,.12f,.17f},[=](v3 p){
            float ang=std::atan2(p.x,p.z);
            float flesh=smin(rcone(p,{0,0,0},{0,-.27f,0},.06f,.046f),ellipsoid(p-v3(.004f,-.03f,0),{.066f,.08f,.066f}),.03f);
            D d{flesh,std::fabs(std::sin(2*ang+30*p.y))<.2f && p.y<-.05f ? m.mark : m.skin};
            if(s<0) {
                // the sleeve has slipped off the shoulder: a full ruffle round the arm
                float t=sat((-.07f-p.y)/.13f);
                float r=length(v2(p.x,p.z));
                float ruff=std::fabs(r-.07f-.05f*t-.011f*std::cos(8*ang)*t)-.011f;
                float hem=p.y+.195f-.03f*std::fabs(std::sin(4*ang));
                d=U(d,std::max({ruff,-hem,p.y+.07f})*.85f,hem<.018f ? m.gold : hem<.045f ? m.fire[2] : std::cos(8*ang)<-.4f ? m.wine : m.crimson);
            }
            return d;
        });
        side(a,"fore",s,v3(-.11f,-.31f,-.11f),v3(.11f,.1f,.11f),[=](v3 p){
            float ang=std::atan2(p.x,p.z);
            float arm=smin(rcone(p,{0,0,0},{0,-.25f,0},.047f,.034f),ellipsoid(p-v3(0,-.07f,0),{.052f,.08f,.052f}),.02f);
            D d{arm,std::fabs(std::sin(2*ang-26*p.y))<.22f ? m.mark : m.skin};
            for(int i=0;i<3;++i) d=U(d,torus(p-v3(.002f*i,-.165f-.031f*i,0),.047f-.002f*i,.0135f),i==1 ? m.bronze : m.gold);
            return d;
        });
        side(a,"hand",s,{-.12f,-.28f,-.08f},{.16f,.1f,.18f},[=](v3 p){return openPalm(p,m.skin,s<0 ? .42f : .26f,1.15f,1.12f);});
        side(a,"thigh",s,{-.13f,-.54f,-.13f},v3(.13f),[=](v3 p){
            float d=rcone(p,{0,0,0},{0,-.43f,0},.088f,.058f);
            float garter=std::fabs(p.y+.2f-.3f*p.x);
            return D{d-(garter<.016f ? .007f : 0),garter<.016f ? m.gold : m.coal};
        });
        side(a,"shin",s,{-.11f,-.5f,-.11f},v3(.12f),[=](v3 p){
            float d=smin(rcone(p,{0,0,0},{0,-.41f,0},.06f,.046f),ellipsoid(p-v3(0,-.13f,-.016f),{.062f,.12f,.064f}),.03f);
            float cuff=std::fabs(p.y+.02f-.4f*p.z);
            D r{d,m.ash};
            r=U(r,ccone(p-v3(0,-.015f+.4f*p.z,0),.03f,.066f,.078f)-.004f,cuff>.02f ? m.gold : m.wine);
            return U(r,jewel(p-v3(0,-.01f,.076f),.032f,.054f,m.gold,m.fire[2]));
        });
        side(a,"foot",s,{-.1f,-.1f,-.11f},{.1f,.1f,.25f},[=](v3 p){
            float heel=ellipsoid(p-v3(0,-.012f,-.012f),{.06f,.072f,.07f});
            float toe=rcone(p,{0,-.034f,.03f},{0,-.044f,.16f},.054f,.026f);
            float d=std::max(smin(heel,toe,.03f),-.07f-p.y);
            return D{d,p.y<-.052f || p.z>.11f ? m.gold : m.ash};
        });
    }
    a.bone("sun","hand_l",{0,-.085f,.135f});
    a.part("sun","sun",{-.21f,-.17f,-.21f},{.21f,.36f,.21f},[=](v3 p){return sun(p,m);});

    Flare o;
    o.name="skirt"; o.c={0,.02f,0}; o.len=.92f; o.r0=.158f; o.r1=.63f; o.depth=.94f; o.flare=1.5f; o.th=.0105f;
    o.folds=14; o.foldAmp=.036f; o.at={24,72,120,168,216,264,312}; o.half=31; o.layer=.013f;
    // flame-cut hem; slit over her left leg
    o.hemRise=[](float g){
        float f=std::pow(std::fabs(std::sin(5.5f*g)),.75f);
        return .015f+.17f*f*(.75f+.25f*std::sin(2*g+1))+.16f*std::pow(.5f+.5f*std::cos(g+.5f),3.f);
    };
    o.paint=[=](float g,float above,float,bool in,int) {
        float t=burn(g,above);
        if(in) return above<.07f ? m.fire[1] : t<.8f ? m.wine : m.coal;
        if(above<.03f) return m.fire[4];
        if(t<.3f) return m.fire[4];
        if(t<.55f) return m.fire[3];
        if(t<.8f) return m.fire[2];
        if(t<1) return m.fire[1];
        float fold=std::sin(14*g);
        if(above>.74f && std::fabs(std::sin(5.5f*g))<.1f) return m.gold;
        return fold<-.55f ? m.wine : fold>.5f ? m.rose : m.crimson;
    };
    o.stiff=68; o.damp=8; o.maxAngle=26; o.grav=2;
    bones=casters::addFlare(a,o);
    return o;
}

// A narrow fall down the front of the girdle.
D tabard(v3 p,const M& m) {
    float t=sat(-p.y/.56f);
    float w=.07f+.045f*t;
    float wave=std::sin(34*p.x+2*t);
    float hem=-.56f+.11f*std::pow(std::fabs(std::sin(20*p.x+.2f)),.8f)+.25f*std::fabs(p.x);
    float edge=std::max({std::fabs(p.x)-w,(hem-p.y)*.55f,p.y-.03f});
    float above=p.y-hem;
    float k=extrude(edge,p.z+.014f*wave*t-.03f*std::sin(3*t),.013f)*.75f;
    float mark=std::fabs(kite({p.x,p.y+.2f},.045f,.1f));
    return {k,above<.035f ? m.fire[4] : above<.075f ? m.fire[3] : above<.12f ? m.fire[2] : edge>-.016f || mark<.008f ? m.gold : wave<-.4f ? m.wine : m.crimson};
}

// ------------------------------------------------------------------ motion
void animate(Asset& a,const Flare& F,const std::vector<int>& bones) {
    std::vector<Footing> land;
    footing(a,land,{"foot_l","foot_r"},.011f);
    footing(a,land,{"shin_l","shin_r","thigh_l","thigh_r","girdle","bodice","face","mop"},.027f);
    auto wide=std::make_shared<casters::SkirtCollide>();
    wide->F=F; wide->bones=bones; wide->parent=a.boneIndex("pelvis"); wide->legs(a);
    for(int s:{-1,1}) {
        wide->pts.push_back({a.boneIndex("thigh"+suffix(s)),{0,-.24f,0},.09f});
        wide->pts.push_back({a.boneIndex("thigh"+suffix(s)),{0,-.41f,0},.075f});
        wide->pts.push_back({a.boneIndex("shin"+suffix(s)),{0,-.03f,.02f},.09f});
    }
    wide->margin=.016f; wide->share=.5f; wide->maxPush=44;
    a.rig=[&a,land,wide](Pose& p) {
        settle(a,p,land);
        v3 up=fk(a,p,a.boneIndex("chest")).r.c1;
        float tip=std::asin(clampf(up.z,-1,1))/DEG;
        p.rot[a.boneIndex("cape")].x-=tip<0 ? tip : .45f*std::min(tip,30.f);
        for(int s:{-1,1}) {
            std::string x=suffix(s);
            v3 turn=p.rot[a.boneIndex("reach"+x)];
            reach(a,p,s,s>0 ? .75f : .2f);
            orient(a,p,"hand"+x,euler(turn));
        }
        // flames always climb
        orient(a,p,"sun",euler(p.rot[a.boneIndex("sun")]));
        wide->apply(p);
        // the front fall rides on whichever knee is forward
        Xf hips=fk(a,p,a.boneIndex("pelvis")).inverse();
        float swing=0;
        for(int s:{-1,1}) for(float y:{-.2f,-.41f}) {
            v3 k=hips(fk(a,p,a.boneIndex("thigh"+suffix(s)))(v3(0,y,0)));
            swing=std::max(swing,std::atan2(k.z+.085f-.168f,std::max(.08f,-k.y))/DEG);
        }
        p.rot[a.boneIndex("tabard")].x-=std::min(swing,80.f);
    };
    auto hand=[&](Pose& p,int s,v3 fingers,v3 palm) {
        v3 y=-normalize(fingers),z=normalize(palm-y*dot(palm,y));
        p.rot[a.boneIndex("reach"+suffix(s))]=toEuler(m3{cross(y,z),y,z});
    };
    auto stand=[&](float u) {
        float s1=std::sin(2*PI*u),c1=std::cos(2*PI*u),s2=std::sin(4*PI*u);
        Pose p=a.pose();
        Sym s{a,p};
        // weight on the right hip, chin up, the sun offered to the left
        s.t("root",.03f+.01f*s1,-.02f+.008f*c1,0).r("pelvis",0,10,7).r("spine",-3,-4,-5).r("chest",-5-1.5f*s1,-8,-5);
        s.r("head",-2+1.5f*s1,8,6+s1);
        s.t("reach_r",.285f,-.24f,.03f).t("reach_l",-.49f,.1f+.025f*s1,.15f);
        hand(p,1,{-.35f,-.55f,.6f},{-1,0,-.25f});
        hand(p,-1,{-.8f,.12f,.5f},{.08f,1,0});
        s.r("sun",0,14*s1,5*c1);
        foot(a,p,1,{.13f,.07f,-.05f},16,0,4);
        foot(a,p,-1,{-.15f,.07f,.16f},-20,0,6);
        s.r("crest",3*s2,0,4*s1).r("mane",4*c1,3*s1,3*s2);
        p.glow=1+.25f*s2;
        return p;
    };
    {
        auto& c=a.clip("idle",16,8,true);
        for(int i=0;i<8;++i) c.keys.push_back({i/8.f,stand(i/8.f)});
    }
    {
        auto& c=a.clip("run",12,16,true);
        c.travel={0,0,4.3f};
        for(int i=0;i<12;++i) {
            float t=i/12.f,u=std::sin(2*PI*t),v=std::cos(2*PI*t);
            Pose p=a.pose();
            Sym s{a,p};
            s.t("root",.014f*u,-.05f+.025f*std::cos(4*PI*t),0).r("pelvis",10,-9*v,3*u).r("spine",8,0,0).r("chest",8,12*v-4,-2*u);
            s.r("head",-20,-3*v,0).t("reach_r",.27f,-.2f-.03f*u,.13f-.17f*v).t("reach_l",-.47f,.02f+.03f*u,-.02f+.06f*v);
            hand(p,1,{.1f,-.8f,.5f-.4f*v},{-1,0,.1f});
            hand(p,-1,{-.9f,.1f,.1f},{.1f,1,.1f});
            s.r("sun",-34,0,8*u).r("crest",-30+4*u,0,5*v).r("mane",-8+5*v,0,5*u);
            step(a,p,t,.095f,.24f,.07f,.2f);
            c.keys.push_back({t,p});
        }
    }
    Pose rest=stand(0);
    {
        // Winds up like a thrower and hurls fire off the open palm.
        auto& c=a.clip("attack",17,20,false,8);
        Pose wind=rest,hit=rest;
        Sym{a,wind}.t("root",.02f,-.06f,-.08f).r("pelvis",-3,24,4).r("spine",-5,14).r("chest",-10,30,-8).r("head",4,-44,4)
            .t("reach_l",-.38f,.27f,-.1f).t("reach_r",.24f,.08f,.36f).r("sun",30,0,0).r("crest",14).r("mane",10);
        hand(wind,-1,{-.4f,.3f,-.85f},{.1f,1,.25f});
        hand(wind,1,{-.1f,.45f,.9f},{-.6f,-.6f,.4f});
        foot(a,wind,-1,{-.14f,.1f,.14f},-14,16,6);
        Sym{a,hit}.t("root",0,-.1f,.12f).r("pelvis",8,-14,-2).r("spine",9,-12).r("chest",10,-30,4).r("head",-14,42,0)
            .t("reach_l",-.16f,.13f,.5f).t("reach_r",.33f,-.2f,-.12f).r("sun",-58,0,0).r("crest",-22).r("mane",-12);
        hand(hit,-1,{.05f,.75f,.7f},{.05f,-.35f,1});
        hand(hit,1,{.3f,-.7f,-.6f},{-.4f,.2f,-1});
        foot(a,hit,1,{.15f,.07f,-.2f},26,12,4);
        foot(a,hit,-1,{-.13f,.07f,.28f},-6,0,4);
        hit.glow=3;
        Pose past=hit;
        Sym{a,past}.r("chest",15,-40,5).t("reach_l",-.06f,-.02f,.5f).r("sun",-40,0,0);
        hand(past,-1,{.25f,.3f,1},{.1f,-.8f,.6f});
        c.keys={{0,rest},{.3f,wind,.8f,1.8f},{.5f,hit,0,1},{.66f,past,.7f},{1,rest,1}};
    }
    {
        // Gathers the fire overhead between both hands, then throws her arms wide and the skirt erupts.
        auto& c=a.clip("cast",20,20,false,9);
        Pose lift=rest,burst=rest;
        Sym{a,lift}.t("root",0,.02f,-.02f).r("pelvis",-2,4,0).r("spine",-6).r("chest",-12,0,0).r("head",-16,0,0)
            .t("reach_l",-.15f,.6f,.12f).t("reach_r",.17f,.62f,.1f).r("crest",8).r("mane",16);
        hand(lift,-1,{-.1f,1,.2f},{1,.35f,.1f});
        hand(lift,1,{.1f,1,.2f},{-1,.2f,.1f});
        foot(a,lift,1,{.1f,.1f,-.05f},14,20,4);
        foot(a,lift,-1,{-.1f,.1f,.07f},-12,20,4);
        lift.glow=2.3f;
        Sym{a,burst}.t("root",0,-.15f,.07f).r("pelvis",8,-6,0).r("spine",8).r("chest",10,6,0).r("head",-14,-4,0)
            .t("reach_l",-.48f,.2f,.2f).t("reach_r",.48f,.16f,.2f).r("sun",0,40,0).r("crest",-6,0,6).r("mane",22);
        hand(burst,-1,{-1,.25f,.35f},{.15f,1,.35f});
        hand(burst,1,{1,.25f,.35f},{-.15f,-.4f,1});
        foot(a,burst,1,{.2f,.07f,-.18f},32,6,8);
        foot(a,burst,-1,{-.2f,.07f,.2f},-24,0,8);
        burst.glow=3.2f;
        Pose hold=burst;
        Sym{a,hold}.t("root",0,-.13f,.06f).r("chest",6,6,0);
        c.keys={{0,rest},{.28f,lift,.6f},{.38f,lift,1,2.4f},{9.f/19,burst,.15f},{.7f,hold,.7f},{1,rest,1}};
        c.fx=[&a](float t,Pose& p) {
            float puff=7*smoothstep(.08f,.3f,t)*smoothstep(.42f,.36f,t)+14*smoothstep(.43f,.52f,t)*smoothstep(.95f,.6f,t);
            for(int i=0;i<7;++i) p.rot[a.boneIndex("skirt"+std::to_string(i))].x-=puff;
        };
    }
    {
        // Reels, drops to her knees and folds over; the fire gutters.
        auto& c=a.clip("death",14,14,false);
        Pose hurt=rest,kneel=rest,down=a.pose();
        Sym{a,hurt}.t("root",0,-.04f,-.06f).r("spine",-12).r("chest",-16,-12,-8).r("head",-18,-10,-12)
            .t("reach_r",.4f,.16f,.16f).t("reach_l",-.46f,.2f,.04f).r("crest",16).r("mane",-12);
        hand(hurt,1,{.6f,.7f,.4f},{-.4f,.2f,1});
        Sym{a,kneel}.t("root",0,-.45f,.02f).r("pelvis",6,-10,0).r("spine",16).r("chest",14,6,-6).r("head",16,8,-8)
            .both("thigh",-22,6,6).both("shin",98).both("foot",22).t("reach_r",.24f,-.14f,.3f).t("reach_l",-.42f,-.1f,.24f)
            .r("crest",22).r("mane",-18);
        hand(kneel,1,{-.5f,-.4f,.5f},{-.5f,0,-1});
        Sym{a,down}.t("root",0,-.74f,0).r("pelvis",4,-24,5).r("spine",56,0,8).r("chest",28,8,5).r("head",10,-46,0)
            .both("thigh",-72,20,4).both("shin",150).both("foot",30)
            .t("reach_r",.34f,.18f,.26f).t("reach_l",-.4f,.26f,.2f).r("crest",-12).r("mane",-26).r("cape",-34);
        hand(down,1,{.4f,-.1f,.9f},{0,-1,.1f});
        hand(down,-1,{-.5f,-.1f,.9f},{0,1,.1f});
        down.glow=.05f;
        c.keys={{0,rest},{.15f,hurt,.5f},{.45f,kneel,.5f,1.4f},{.78f,down,.9f},{1,down,1}};
    }
}
} // namespace

static void build(Asset& a) {
    using namespace strike;
    settings(a,2.44f,38);
    a.anchor={96,130};
    M m;
    auto dye=[&](int c,int shade,int top,float amt){Material k=cloth(rgb(c),rgb(shade)); k.top=rgb(top); k.topAmt=amt; k.edge=.22f; return a.mat(k);};
    auto flame=[&](int c,float power){Material k=cloth(rgb(c),rgb(c)); k.vary=0; k.edge=.2f; k.emit=rgb(c); k.emitPower=power; k.glow=.15f; k.pulse=true; return a.mat(k);};
    auto warm=[&](int c,int shade,int own,float power){Material k=skin(rgb(c),rgb(shade)); k.emit=rgb(own); k.emitPower=power; return a.mat(k);};
    auto gilt=[&](int c,int top){Material k=metal(rgb(c),34,.6f,.4f); k.metal=.3f; k.top=rgb(top); k.topAmt=.55f; return a.mat(k);};
    m.wine=dye(0x6d1226,0x560d20,0x8f2232,.3f);
    m.crimson=dye(0xa51c2c,0x8a1527,0xc93336,.45f);
    m.rose=dye(0xc22f33,0xa92330,0xe04a3c,.4f);
    m.coal=dye(0x4a3a44,0x3c2e39,0x6a5560,.4f);
    m.ash=dye(0x5c4852,0x4b3a45,0x7d6670,.4f);
    m.gold=gilt(0xe9a63a,0xffe7a0);
    m.bronze=gilt(0xb06a32,0xe8a95c);
    m.fire[0]=flame(0xb3241b,.22f);
    m.fire[1]=flame(0xdb3d17,.32f);
    m.fire[2]=flame(0xf47318,.45f);
    m.fire[3]=flame(0xffa928,.6f);
    m.fire[4]=flame(0xffe27c,.8f);
    m.skin=warm(0xf6bf99,0xe9a580,0xeaa67e,.5f);
    m.mark=a.mat(glow(rgb(0xff8a2a),.8f,.2f));
    m.look={m.skin,warm(0xb5283a,0xa02034,0xa8283a,.4f),a.mat(flat(rgb(0x3a1620))),m.fire[0],a.mat(glow(rgb(0xfff1d6),.5f,.1f,false)),a.mat(glow(rgb(0xff9a1e),.8f,.2f)),.016f};
    m.team=banner(a);
    std::vector<int> bones;
    Flare F=sculpt(a,m,bones);
    animate(a,F,bones);
}
FORGE_ASSET("hero5",build);
