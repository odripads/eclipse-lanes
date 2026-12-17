// Embra, the Ember Witch. Her hair is a standing fire, her skirt burns upward from a flame-cut hem and
// a small sun rides in her left palm. One shoulder is bare; the other carries a half-cape in team cloth.
#include "kit_casters.h"
#include "kit_strike.h"

namespace {
using namespace strike;
using casters::Flare;

struct M {
    int wine, crimson, rose, coal, ash, gold, bronze, skin, lip, mark, team;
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
D tabard(v3 p,const M& m,bool team);
D face(v3 p,const M& m) {
    D r=visage(p,m.look,.08f,1.f);
    {
        // full lips, proud of the skin so that the paint keeps a clean edge
        float x=std::fabs(p.x),y=p.y-.021f-1.6f*x*x;
        r=U(r,ellipsoid({p.x,y-.001f+.1f*std::max(0.f,.01f-x)*(y>0),p.z-.107f},{.0235f,.0135f,.0155f})+.0035f*smoothstep(.004f,0,std::fabs(y)),m.lip);
    }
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
        {{0,-.06f,-.02f},{.0f,.16f,.1f},{.19f,.33f,-.2f},{-.07f,.62f,-.11f},.083f},
        {{.06f,-.07f,0},{.18f,.1f,.04f},{.06f,.27f,-.13f},{.25f,.42f,-.14f},.066f},
        {{-.06f,-.07f,0},{-.19f,.1f,.04f},{-.06f,.23f,-.13f},{-.24f,.38f,-.08f},.066f},
        {{.02f,-.07f,-.06f},{-.09f,.12f,-.12f},{.08f,.24f,-.29f},{.03f,.47f,-.3f},.075f},
        {{.03f,0,-.02f},{.11f,.2f,0},{-.01f,.31f,-.1f},{.1f,.52f,-.13f},.045f},
        {{-.03f,0,-.02f},{-.12f,.19f,0},{.02f,.3f,-.1f},{-.13f,.53f,-.16f},.045f}};
    return licks(p,k,6,m,.018f);
}
D mane(v3 p,const M& m) {
    static const Lick k[]={
        {{0,.04f,.04f},{.04f,.12f,-.15f},{.1f,.2f,-.27f},{-.05f,.5f,-.3f},.085f},
        {{.06f,.04f,.04f},{.2f,.03f,-.08f},{.15f,.19f,-.2f},{.27f,.42f,-.19f},.07f},
        {{-.06f,.04f,.04f},{-.21f,.03f,-.08f},{-.14f,.17f,-.2f},{-.28f,.36f,-.2f},.07f},
        {{.05f,-.03f,.03f},{.18f,-.13f,-.08f},{.19f,.0f,-.2f},{.31f,.2f,-.22f},.064f},
        {{-.05f,-.03f,.03f},{-.17f,-.14f,-.08f},{-.2f,-.03f,-.19f},{-.32f,.13f,-.23f},.064f},
        {{.04f,-.02f,.02f},{.07f,-.19f,-.12f},{.13f,-.17f,-.2f},{.2f,.0f,-.33f},.06f},
        {{-.04f,-.02f,.02f},{-.06f,-.2f,-.12f},{-.12f,-.2f,-.19f},{-.2f,-.06f,-.34f},.06f},
        {{0,.02f,0},{.0f,-.14f,-.16f},{.03f,-.14f,-.3f},{-.02f,.1f,-.4f},.07f}};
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
    return {d-(trim ? .012f : 0),trim ? m.gold : seam<.01f ? m.gold : q.x<.045f+.3f*p.y ? m.crimson : m.ash};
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
// Team mantle: wraps her right shoulder and the whole upper back, gathered at a brooch; the left
// shoulder stays bare.
float mantle(v3 p) {
    // a dome over the shoulder that falls on as a flaring skirt of cloth
    auto dome=[](v3 q,v3 r){float w=std::max(0.f,-q.y); q.x/=1+1.1f*w; q.z/=1+1.1f*w; q.y=std::max(q.y,0.f); return ellipsoid(q,r);};
    float shell=smin(dome(rot(p-v3(.14f,.125f,-.012f),{0,0,12}),{.18f,.133f,.157f}),dome(p-v3(.0f,.09f,-.058f),{.2f,.155f,.15f}),.06f);
    shell=smin(shell,dome(p-v3(.065f,.1f,.01f),{.15f,.14f,.15f}),.05f);
    v3 k=p-v3(.06f,.26f,-.01f);
    return shell-.026f*sat(-k.y/.36f)*(.6f+std::cos(12*std::atan2(k.x,k.z)));   // folds fall from the neck
}
D cowl(v3 p,const M& m,bool team) {
    float shell=mantle(p);
    float ang=std::atan2(p.x-.06f,p.z+.01f);
    float out=sat((p.x-.12f)/.14f);
    float hem=p.y-mixf(p.z<0 ? mixf(.03f,-.075f,sat(-p.z/.1f)) : .02f,-.055f,out)-.06f*(1-std::pow(std::fabs(std::sin(6*ang)),.7f))+.03f;
    float inner=p.x-.02f-.42f*std::max(0.f,.19f-p.y);        // in front: swept aside from the clasp
    float bare=p.x+.165f-.3f*(p.y-.1f);                      // behind: stops short of the bare shoulder
    float edge=std::min(hem,mixf(bare,inner,smoothstep(-.05f,.03f,p.z)));
    edge=std::min(edge,length(v2(p.x,p.z*1.1f))-.068f);      // open round the neck
    if(team) return {std::max({shell,-.04f-shell,-edge*.8f})*.85f,m.team};
    static const float front=[]{float z=.3f; while(z>.05f && mantle({.055f,.155f,z})>0) z-=.002f; return z;}();
    D r{std::max({shell-.01f,-.046f-shell,std::fabs(edge-.002f)-.012f})*.8f,m.gold};
    return U(r,jewel(rot(p-v3(.055f,.155f,front+.02f),{-24,16,0}),.05f,.062f,m.gold,m.fire[2]));
}
constexpr float FALL=.92f;
D cape(v3 p,int part,const M& m) {
    float t=sat(-p.y/FALL);
    float w=.185f+.15f*t;
    float x=p.x-.02f*t*t;
    float u=x/w;
    float wave=std::sin(5.8f*u+1.5f*t);
    float z=p.z+(.008f+.03f*t)*wave-.8f*x*x+.045f*std::sin(4*t);
    // the hem is cut into tongues
    float hem=-FALL*(.92f+.06f*u)+.15f*std::pow(std::fabs(std::sin(5.6f*u+.5f)),.8f);
    float edge=std::max({std::fabs(x)-w,(hem-p.y)*.5f,p.y-.05f});
    if(part==0) return {extrude(edge,z,.013f)*.75f,m.team};
    float rim=std::max({std::fabs(edge+.011f)-.012f,std::fabs(z)-.021f,p.y+.02f});
    // a rising flame in gold
    v2 e{p.x-.03f,p.y+.4f};
    static const v2 blaze[]={{.01f,.2f},{.05f,.07f},{.095f,.11f},{.092f,-.05f},{.045f,-.115f},{-.04f,-.115f},{-.09f,-.04f},{-.062f,.05f},{-.03f,.02f}};
    static const v2 heart[]={{0,.06f},{.045f,-.04f},{.012f,-.085f},{-.02f,-.085f},{-.045f,-.04f}};
    float mark=std::max({poly2(e,blaze,9),-poly2(e,heart,5),std::fabs(z+.012f)-.017f});
    return rim<mark ? D{rim*.75f,m.gold} : D{mark*.75f,m.fire[3]};
}

// ------------------------------------------------------------------ the sun in her hand
D sun(v3 p,const M& m) {
    float lon=std::atan2(p.x,p.z);
    // a molten ball, cracked with white heat, and the flame standing on it
    float swirl=std::sin(3*lon+20*p.y+1.4f*std::sin(2*lon+9*p.y));
    float ball=length(p)-.128f-.005f*swirl;
    D r{ball,swirl>.45f ? m.fire[4] : swirl>-.55f ? m.fire[3] : m.fire[2]};
    static const Lick k[]={
        {{.0f,.06f,.01f},{.04f,.2f,.05f},{-.09f,.26f,-.03f},{.06f,.45f,-.03f},.07f},
        {{.07f,.04f,.04f},{.17f,.1f,.08f},{.07f,.2f,.04f},{.15f,.31f,.01f},.042f},
        {{-.07f,.04f,.03f},{-.17f,.1f,.06f},{-.08f,.2f,.02f},{-.16f,.34f,-.02f},.042f},
        {{.0f,.04f,-.07f},{.04f,.12f,-.18f},{-.03f,.19f,-.09f},{.02f,.33f,-.15f},.042f}};
    for(const Lick& l:k) {
        Tress t=tress(p,l.a,l.b,l.c,l.d,l.r,.9f,.004f,12);
        r=SU(r,t.d,heat(m,.86f-.66f*t.t+.08f*std::sin(4*std::atan2(t.off.x,t.off.z)+9*t.t)),.008f);
    }
    return r;
}

// ------------------------------------------------------------------ skirt
// Fire climbing the cloth: uneven tongues above the hem. 0 at the hem, 1 where the cloth takes over.
float burn(float g,float above) {
    float best=9;
    for(int i=0;i<2;++i) {
        float n=i ? 17.f : 11.f,s=g/(2*PI)*n+i*.37f,k=std::floor(s);
        float h=(i ? .22f : .42f)*(.65f+.7f*hashf(hash32((uint32_t)(int(k+64)%64)*97u+i*13u)));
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
    a.part("mane","mane",{-.46f,-.42f,-.56f},{.46f,.7f,.22f},[=](v3 p){return big(mane(p/HS,m));});
    for(const char* n:{"crest","mane"}) a.bones[a.boneIndex(n)].grav=0;

    a.part("neck","neck",{-.1f,-.14f,-.1f},{.1f,.17f,.1f},[=](v3 p){
        float y=std::fabs(p.y-.005f);
        D d{rcone(p,{0,-.07f,0},{0,.1f,.01f},.061f,.053f),m.skin};
        return U(d,std::max(std::fabs(length(v2(p.x,p.z))-.06f)-.008f,y-.016f)-.004f,m.gold);
    });
    a.part("bodice","chest",{-.25f,-.18f,-.17f},{.25f,.28f,.2f},[=](v3 p){return bodice(p,m);});
    a.part("cowl","chest",{-.29f,-.2f,-.3f},{.44f,.34f,.27f},[=](v3 p){return cowl(p,m,true);}).team=true;
    a.part("brooch","chest",{-.32f,-.23f,-.33f},{.47f,.36f,.32f},[=](v3 p){return cowl(p,m,false);});
    drape(a,"cape","chest",{.015f,.05f,-.146f},{13.5f,-2,1},{0,-FALL,0},18);
    a.part("cape","cape",{-.4f,-1.0f,-.18f},{.42f,.08f,.2f},[=](v3 p){return cape(p,0,m);}).team=true;
    a.part("hem","cape",{-.41f,-1.02f,-.19f},{.44f,.09f,.21f},[=](v3 p){return cape(p,1,m);});
    a.part("corset","spine",{-.2f,-.2f,-.16f},{.2f,.34f,.16f},[=](v3 p){return corset(p,m);});
    a.part("girdle","pelvis",{-.24f,-.18f,-.2f},{.24f,.16f,.24f},[=](v3 p){return girdle(p,m);});
    drape(a,"tabard","pelvis",{-.02f,-.01f,.168f},{-8,-4,0},{0,-.55f,0},20);
    a.part("tabard","tabard",{-.17f,-.63f,-.07f},{.17f,.06f,.09f},[=](v3 p){return tabard(p,m,true);}).team=true;
    a.part("tabtrim","tabard",{-.18f,-.64f,-.08f},{.18f,.07f,.1f},[=](v3 p){return tabard(p,m,false);});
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
                d=U(d,std::max({ruff,-hem,p.y+.07f})*.85f,hem<.018f ? m.gold : hem<.045f ? m.fire[2] : std::cos(8*ang)<-.4f ? m.fire[1] : m.crimson);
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
    a.part("sun","sun",{-.24f,-.17f,-.24f},{.24f,.49f,.22f},[=](v3 p){return sun(p,m);});

    Flare o;
    o.name="skirt"; o.c={0,.02f,0}; o.len=.92f; o.r0=.158f; o.r1=.63f; o.depth=.94f; o.flare=1.5f; o.th=.0105f;
    o.folds=14; o.foldAmp=.036f; o.at={24,72,120,168,216,264,312}; o.half=34; o.layer=.013f;
    // flame-cut hem; slit over her left leg
    o.hemRise=[](float g){
        float f=std::pow(std::fabs(std::sin(5.5f*g)),.75f);
        return .015f+.17f*f*(.75f+.25f*std::sin(2*g+1))+.16f*std::pow(.5f+.5f*std::cos(g+.5f),3.f);
    };
    o.paint=[=](float g,float above,float,bool in,int) {
        float t=burn(g,above);
        if(in) return above<.07f ? m.fire[1] : t<.8f ? m.crimson : m.wine;
        if(above<.03f) return m.fire[4];
        if(t<.3f) return m.fire[4];
        if(t<.55f) return m.fire[3];
        if(t<.8f) return m.fire[2];
        if(t<1) return m.fire[1];
        float fold=std::sin(14*g);
        if(t<1.3f+.3f*fold) return m.crimson;
        return fold<-.5f ? m.wine : fold>.45f ? m.rose : m.coal;
    };
    o.stiff=68; o.damp=8; o.maxAngle=26; o.grav=2;
    bones=casters::addFlare(a,o);
    return o;
}

// A narrow fall down the front of the girdle.
D tabard(v3 p,const M& m,bool team) {
    float t=sat(-p.y/.56f);
    float w=.085f+.06f*t;
    float wave=std::sin(30*p.x+2*t);
    float hem=-.56f+.11f*std::pow(std::fabs(std::sin(17*p.x+.2f)),.8f)+.22f*std::fabs(p.x);
    float edge=std::max({std::fabs(p.x)-w,(hem-p.y)*.55f,p.y-.03f});
    float z=p.z+.014f*wave*t-.03f*std::sin(3*t);
    if(team) return {extrude(edge,z,.013f)*.75f,m.team};
    float rim=std::max(std::fabs(edge+.01f)-.011f,std::fabs(z)-.02f);
    float mark=std::max(kite({p.x,p.y+.22f},.05f,.1f),std::fabs(z-.01f)-.016f);
    return {std::min(rim,mark)*.75f,m.gold};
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
    wide->margin=.016f; wide->share=.62f; wide->maxPush=34;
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
            step(a,p,t,.095f,.23f,.07f,.13f);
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
            .t("reach_r",.34f,.18f,.26f).t("reach_l",-.4f,.26f,.2f).r("crest",-12).r("mane",-26).r("cape",-27);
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
    m.wine=dye(0x4c302c,0x3e2624,0x6b443c,.35f);      // char in the folds
    m.crimson=dye(0xc4451a,0xa83614,0xe8662a,.45f);   // burnt ember cloth
    m.rose=dye(0x83503c,0x6b4034,0xa86c4c,.45f);      // ridge of the charcoal cloth
    m.coal=dye(0x5c4340,0x4c3636,0x806058,.45f);
    m.ash=dye(0x5c4852,0x4b3a45,0x7d6670,.4f);
    m.gold=gilt(0xe9a63a,0xffe7a0);
    m.bronze=gilt(0xb06a32,0xe8a95c);
    m.fire[0]=flame(0xc2341a,.24f);
    m.fire[1]=flame(0xe04d16,.34f);
    m.fire[2]=flame(0xf47318,.45f);
    m.fire[3]=flame(0xffa928,.6f);
    m.fire[4]=flame(0xffe27c,.8f);
    m.skin=warm(0xf6bf99,0xe9a580,0xeaa67e,.5f);
    m.mark=a.mat(glow(rgb(0xff8a2a),.8f,.2f));
    m.lip=warm(0xc23a35,0xa82c2e,0xb83430,.4f);
    m.look={m.skin,m.skin,a.mat(flat(rgb(0x3a1620))),m.fire[0],a.mat(glow(rgb(0xfff1d6),.5f,.1f,false)),a.mat(glow(rgb(0xff9a1e),.8f,.2f)),.016f};
    m.team=banner(a);
    std::vector<int> bones;
    Flare F=sculpt(a,m,bones);
    animate(a,F,bones);
}
FORGE_ASSET("hero5",build);
