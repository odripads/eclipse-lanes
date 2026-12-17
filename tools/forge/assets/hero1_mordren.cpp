// Svardan. The winged bolt on his kite shield repeats on the sword and half-cape.
#include "kit_strike.h"

namespace {
using namespace strike;
struct M {
    int steel, silver, blueSteel, mail, gold, brass, blue, fold, sky, hide, black, flash, team;
};

D helm(v3 p,const M& m) {
    v3 q=mirrorX(p);
    float x=q.x, y=p.y, z=p.z;
    float brow=y-.067f-.28f*x+.06f*z;
    float r=length(v2(x,(z-.014f)*.91f));
    float top=ellipsoid(p-v3(0,.085f,0),{.162f,.176f,.188f});
    float visor=std::max({r-.153f, z-.212f+.50f*x-.21f*y, -.126f-y+.33f*x,y-.114f});
    float peak=std::max({r-.17f,z-.218f+.42f*x,brow-.044f,-brow});
    D d{std::min(visor,top),y<-.087f+.36f*x ? m.gold : m.steel};
    d=U(d,peak-.005f,brow<.015f ? m.gold : m.silver);
    float slot=std::max({std::fabs(brow+.02f)-.024f,.071f-z,.126f-r});
    d=Carve(d,slot,m.black);
    d=Paint(d,std::max({std::fabs(brow+.023f)-.007f,.097f-z,x-.089f,.028f-x}),m.flash);
    float bar=std::max({x-.018f,z-.21f+.20f*std::fabs(y-.043f),.105f-z,-y-.121f,y-.19f});
    d=U(d,bar-.005f,m.gold);
    float vent=std::max({std::fabs(repeatRange(x,.037f,1,3))-.009f,
                         std::fabs(y+.051f-.22f*x)-.04f,.085f-z,.14f-r});
    d=Carve(d,vent,m.mail);
    float comb=std::max({x-.025f,top-.038f,.112f-y-.24f*z});
    d=U(d,comb-.005f,m.gold);
    d=U(d,jewel({z-.007f,y-.058f,x-.156f},.063f,.09f,m.gold,m.blue));
    return U(d,ccone(p-v3(0,.273f,-.04f),.055f,.077f,.053f),m.brass);
}

// Royal horsehair: a fan of heavy locks rises from the socket and streams behind the helm. The tail
// is a second spring so that the ends lag the root.
D crest(v3 p,const M& m,bool tail) {
    struct Lock { v3 a,b,c,d; float r; };
    static const Lock fan[]={
        {{0,-.1f,0},{0,.21f,.1f},{.01f,.33f,-.23f},{.02f,.15f,-.56f},.098f},
        {{.03f,-.09f,0},{.15f,.18f,.08f},{.2f,.23f,-.21f},{.16f,.03f,-.5f},.076f},
        {{-.03f,-.09f,0},{-.15f,.18f,.08f},{-.2f,.23f,-.21f},{-.13f,.05f,-.53f},.076f},
        {{.03f,-.08f,-.02f},{.17f,.06f,-.03f},{.19f,.02f,-.22f},{.1f,-.15f,-.38f},.056f},
        {{-.03f,-.08f,-.02f},{-.17f,.06f,-.03f},{-.19f,.02f,-.22f},{-.12f,-.13f,-.4f},.056f},
        {{0,-.06f,.02f},{.01f,.15f,.15f},{-.03f,.26f,.1f},{-.04f,.31f,-.06f},.062f}};
    static const Lock ends[]={
        {{0,.03f,.14f},{.01f,.03f,-.08f},{.06f,-.16f,-.22f},{.1f,-.08f,-.47f},.072f},
        {{.1f,0,.12f},{.14f,-.04f,-.1f},{.13f,-.24f,-.2f},{.22f,-.2f,-.39f},.051f},
        {{-.09f,0,.12f},{-.11f,-.03f,-.1f},{-.05f,-.25f,-.17f},{-.05f,-.23f,-.4f},.051f}};
    D r=NONE;
    const Lock* k=tail?ends:fan;
    for(int i=0;i<(tail?3:6);++i) {
        Tress t=tress(p,k[i].a,k[i].b,k[i].c,k[i].d,k[i].r);
        float strand=std::cos(6*std::atan2(t.off.x,t.off.y+.35f*t.off.z)+5*t.t+i*2.f);
        int mat=strand<-.55f ? m.fold : strand>.5f || t.t>.86f ? m.sky : m.blue;
        r=SU(r,t.d-.006f*strand*(1-t.t),mat,.012f);
    }
    return r;
}

// Three lames stepping outward under a keeled cap, an upright guard at the neck, and an enamelled
// lozenge on top where the match camera looks.
D plate(v3 p,const M& m) {
    float z=std::fabs(p.z);
    float y=p.y+.34f*p.x+1.2f*z*z;
    D d=NONE;
    for(int j=2;j>=0;--j) {
        float h=y+.074f*j-.052f;
        float dome=ellipsoid({p.x-.025f-j*.021f,h,p.z},{.2f+j*.031f,.172f-j*.014f,.212f+j*.017f});
        float edge=h+.03f-.022f*std::cos(11*p.z)*smoothstep(.05f,.2f,p.x);
        float rim=.011f*smoothstep(.034f,.026f,edge);
        d=U(d,std::max(dome-rim,-edge)-.005f,edge<.03f ? (j==1 ? m.silver : m.gold) :
              edge<.041f ? m.mail : j==1 ? m.blueSteel : m.steel);
    }
    // lozenge inlay, pressed into the cap
    float inlay=kite({p.z,p.x-.052f},.1f,.14f);
    if(p.y>.06f && d.m==m.steel) {
        if(inlay<.022f) d.d-=.008f*smoothstep(.022f,.014f,inlay);
        if(inlay<.018f) d.m=inlay<0 ? (inlay<-.034f ? m.gold : m.blue) : m.gold;
    }
    float rail=ellipsoid({p.x+.098f+.2f*(y-.1f),y-.1f,p.z},{.036f,.222f,.212f});
    d=U(d,std::max(rail,.045f-y)-.004f,y>.272f || z>.158f ? m.gold : m.blueSteel);
    for(float a:{-.12f,.12f}) d=U(d,sphere(p-v3(.168f,.034f+.1f*std::fabs(a),a),.017f),m.gold);
    return d;
}

D cuirass(v3 p,const M& m) {
    float x=std::fabs(p.x);
    float rib=ellipsoid(p-v3(0,.073f,0),{.312f,.236f,.204f});
    float breast=ellipsoid(mirrorX(p)-v3(.117f,.112f,.078f),{.182f,.156f,.157f});
    float d=smin(rib,breast,.043f);
    float line=p.y-.45f*x;
    float seam=std::fabs(line+.069f);
    float apron=x-.104f-.28f*p.y+.013f*std::cos(15*p.y);
    bool sash=apron<0 && p.z>0;
    d-=std::max(.013f-seam,0.f)+(sash ? .01f+.006f*std::cos(47*p.x) : 0);
    int mat=sash ? (apron>-.023f ? m.gold : m.blue) :
            seam<.012f ? m.silver : line<-.047f ? m.blueSteel : m.steel;
    D r{d,mat};
    return U(r,jewel(p-v3(0,.126f,.243f),.048f,.082f,m.gold,m.sky));
}

// Two staggered rows of faulds sweep over the outer thighs.
D cuisse(v3 p,const M& m) {
    D d{rcone(p,{0,0,0},{0,-.417f,0},.14f,.093f),m.mail};
    for(int i=0;i<2;++i) {
        float h=p.y+.132f-.36f*p.x+.098f*i;
        float shell=ellipsoid({p.x-.04f,h-.058f,p.z},{.166f,.161f,.164f-i*.012f});
        d=U(d,std::max(shell,-h)-.004f,h<.019f ? (i ? m.silver : m.gold) : i ? m.blueSteel : m.steel);
    }
    return d;
}
// Sabaton: broad lames running into a blunt pointed toe, over a flat sole.
D boot(v3 p,const M& m) {
    float x=std::fabs(p.x);
    float heel=ellipsoid(p-v3(0,-.006f,-.022f),{.104f,.124f,.112f});
    float toe=rcone(p*v3(.84f,1.06f,1),{0,-.046f,.03f},{0,-.073f,.222f},.096f,.043f);
    float d=smin(heel,toe,.05f);
    float v=p.z+.5f*x-.045f;
    float lame=v/.083f-std::floor(v/.083f);
    bool on=v>0 && v<.249f;
    if(on) d-=.012f*lame;
    float base=-.096f-p.y;
    d=std::max(base,d);
    int mat=base>-.02f ? m.hide : on ? (lame<.13f ? m.mail : lame>.8f ? m.steel : m.blueSteel) : p.y>.05f ? m.gold : m.blueSteel;
    return {d,mat};
}

D blade(v3 p,const M& m) {
    float x=std::fabs(p.x),z=std::fabs(p.z),y=p.y;
    D d{cyl(p+v3(0,.038f,0),.034f,.204f),m.hide};
    d=U(d,grip(p,.037f,m.mail,m.steel,m.silver));
    d=U(d,crystal(p+v3(0,.249f,0),.063f,.045f,.052f,.074f),m.gold);
    float wing=hook(mirrorX(p),{.023f,.156f,0},{.2f,.19f,0},{.287f,.275f,0},.062f,.043f,.008f);
    d=U(d,wing,z<.021f ? m.gold : m.brass);
    float w=std::min(.152f-.028f*y,(1.316f-y)*.4f);
    float edge=x-w;
    float f=std::max({edge,z-.036f+.16f*x,z+.45f*edge-.008f,.177f-y});
    d=U(d,f,edge>-.039f ? m.silver : x<.019f && y<1.03f ? m.blue : m.steel);
    return U(d,jewel({p.x,y-.18f,z-.048f},.083f,.148f,m.gold,m.flash));
}

D shield(v3 p,const M& m) {
    float x=std::fabs(p.x),y=p.y;
    static const v2 outline[]={{-.33f,.292f},{0,.42f},{.33f,.292f},{.296f,-.079f},
                                {.17f,-.337f},{0,-.557f},{-.17f,-.337f},{-.296f,-.079f}};
    float k=poly2({p.x,y},outline,8);
    float z=p.z+.28f*x+.14f*y*y;
    float bolt=kite({p.x,y-.021f},.085f,.345f);
    float wing=std::max({x-.244f,.053f-x,std::fabs(y-.55f*x-.06f)-.037f});
    wing=std::min(wing,std::max({x-.186f,.056f-x,std::fabs(y-.52f*x+.048f)-.022f}));
    float mark=std::min(wing,bolt);
    float h=k>-.041f ? .047f : .029f;
    D d{extrude(k,z,h)-.006f,z<0 ? (k>-.041f ? m.gold : std::min(std::fabs(p.x-.35f*y),std::fabs(p.x+.35f*y))<.03f ? m.hide : m.blueSteel) : k>-.041f ? m.gold : k>-.072f ? m.steel : m.blue};
    d=U(d,extrude(mark,z-.036f,.019f),m.gold);
    d=U(d,jewel({p.x,y-.058f,z-.063f},.083f,.127f,m.brass,m.blue));
    d=U(d,octa({p.x,(y-.058f)*.64f,z-.089f},.057f),p.x>0 ? m.flash : m.sky);
    d=U(d,sphere({x-.276f,y-.26f,z-.041f},.027f),m.silver);
    return U(d,rbox(p-v3(0,0,-.11f),{.092f,.092f,.128f},.033f),m.hide);
}

// Three heavy falls under a rolled collar. The long one hangs from the shield shoulder; the middle
// one carries the team colour between gold braids.
D cape(v3 p,int i,float len,const M& m) {
    float t=sat(-p.y/len);
    float w=(i==0 ? .155f : .165f)+(i==0 ? .075f : .105f)*t;
    float bow=(i==1 ? -.12f : i==2 ? .1f : 0)*t*t;
    float x=p.x-bow;
    float u=x/w;
    float wave=std::sin(5.4f*u+1.4f*t+i*1.9f);
    float z=p.z+(.012f+.034f*t)*wave+.05f*std::sin(4.2f*t+i*.6f)-.5f*x*x;
    float rag=.05f*std::fabs(std::sin(6.1f*u+i))+.022f*std::sin(15*u+2*i);
    float hem=-len*(.9f-.1f*(i==1 ? -u : i==2 ? u : std::fabs(u)-.5f))+rag;
    float edge=std::max(std::fabs(x)-w,(hem-p.y)*.7f);
    return {extrude(std::max(edge,p.y-.05f),z,.019f)*.8f,
        edge>-.03f ? m.gold : wave<-.5f ? m.fold : wave>.62f ? m.sky : m.blue};
}
D standard(v3 p,const M& m,float len,bool braid) {
    float t=sat(-p.y/len);
    float w=.155f+.075f*t;
    float u=p.x/w;
    float wave=std::sin(5.4f*u+1.4f*t);
    float z=p.z+(.012f+.034f*t)*wave+.05f*std::sin(4.2f*t)-.5f*p.x*p.x;
    if(!braid) {
        float edge=std::max(std::fabs(p.x)-w*.74f,-len*.84f+.25f*std::fabs(p.x)-p.y);
        return {extrude(std::max(edge,p.y-.02f),z+.014f,.02f)*.8f,m.team};
    }
    float x=std::fabs(p.x),y=p.y+.42f;
    float border=std::fabs(kite({x,y},.098f,.25f))-.012f;
    float wings=std::max({std::fabs(y-.74f*x+.021f)-.02f,x-.145f,.05f-x});
    float mark=std::min({border,wings,kite({x,y+.015f},.034f,.096f)});
    return {extrude(mark,z+.042f,.014f)*.8f,x<.02f ? m.silver : m.gold};
}

void sculpt(Asset& a,const M& m) {
    Body b;
    b.armOut=0; b.hip=.975f; b.shoulder=.216f; b.clavY=.185f;
    b.upper=.33f; b.fore=.304f; b.hipX=.14f;
    humanoid(a,b);
    a.part("salet","head",{-.25f,-.19f,-.26f},{.25f,.43f,.32f},[=](v3 p){return helm((p-v3(0,.012f,.033f))/1.108f,m);});
    drape(a,"plume","head",{0,.36f,-.005f},{0,0,0},{0,.12f,-.5f},14);
    a.part("horsehair","plume",{-.3f,-.24f,-.63f},{.3f,.42f,.25f},[=](v3 p){return crest(p,m,false);});
    drape(a,"streamer","plume",{0,.18f,-.42f},{0,0,0},{0,-.12f,-.42f},30);
    a.part("ends","streamer",{-.2f,-.32f,-.52f},{.3f,.14f,.24f},[=](v3 p){return crest(p,m,true);});
    a.part("gorget","neck",v3(-.235f),v3(.235f),[=](v3 p){
        p.y-=.4f*std::fabs(p.x);
        return D{ccone(p,.087f,.207f,.164f)-.008f,p.y<-.056f ? m.gold : m.blueSteel};
    });
    a.part("coat","chest",{-.35f,-.2f,-.24f},{.35f,.34f,.32f},[=](v3 p){return cuirass(p,m);});
    a.part("stays","spine",{-.24f,-.17f,-.21f},{.24f,.36f,.21f},[=](v3 p){
        float line=std::cos(76*(p.y-.35f*std::fabs(p.x)));
        return D{ellipsoid(p-v3(0,.096f,0),{.213f,.235f,.175f})-.008f*line,line>.58f ? m.steel : m.mail};
    });
    a.part("belt","pelvis",v3(-.28f),v3(.28f),[=](v3 p){
        float h=std::fabs(p.y-.038f-.21f*p.x);
        D d{ellipsoid(p,{.236f,.167f,.167f}),m.mail};
        d=U(d,std::max(h-.049f,length(v2(p.x,1.27f*p.z))-.243f)-.005f,h>.035f ? m.brass : m.hide);
        return U(d,jewel(p-v3(0,.03f,.21f),.096f,.082f,m.gold,m.blueSteel));
    });
    a.part("collar","chest",{-.4f,.06f,-.36f},{.4f,.38f,.1f},[=](v3 p){
        // a twisted roll of cloth from shoulder to shoulder, low across the back
        float turn=std::atan2(p.x,-p.z-.02f);
        float ring=length(v2(p.x*.72f,p.z+.02f))-.206f;
        float roll=length(v2(ring,p.y-.232f-.1f*std::fabs(p.x)))-.056f;
        float twist=std::sin(9*turn+20*p.y);
        return D{std::max(roll-.007f*twist,p.z-.05f),twist<-.5f ? m.fold : twist>.6f ? m.sky : m.blue};
    });
    const float fall[]={1.04f,1.16f,.92f};
    const v3 pin[]={{0,.19f,-.215f},{-.2f,.19f,-.185f},{.19f,.19f,-.185f}};
    const v3 lean[]={{12,0,0},{13,-12,-12},{12,12,11}};
    for(int i=0;i<3;++i) {
        std::string n="cape"+std::to_string(i);
        float len=fall[i];
        drape(a,n,"chest",pin[i],lean[i],{0,-len,0},19+i);
        a.part(n,n,{-.52f,-1.28f,-.2f},{.52f,.08f,.32f},[=](v3 p){return cape(p,i,len,m);});
    }
    float len=fall[0];
    a.part("standard","cape0",{-.23f,-.95f,-.16f},{.23f,.07f,.16f},[=](v3 p){return standard(p,m,len,false);}).team=true;
    a.part("charge","cape0",{-.2f,-.74f,-.18f},{.2f,-.1f,.14f},[=](v3 p){return standard(p,m,len,true);});
    drape(a,"tabard","pelvis",{0,.007f,.17f},{-18,0,-9},{0,-.56f,0},16);
    a.part("tabard","tabard",{-.2f,-.65f,-.1f},{.2f,.08f,.1f},[=](v3 p){
        float x=std::fabs(p.x);
        float k=std::max({x-.117f+.08f*p.y,-.59f-p.y+.59f*x,p.y-.048f});
        float wave=std::cos(47*p.x+5*p.y);
        return D{extrude(k,p.z+.023f*wave,.022f),k>-.021f ? m.gold : wave>.3f ? m.fold : m.blue};
    });
    for(int s:{-1,1}) {
        std::string x=suffix(s);
        a.bone("pad"+x,"clav"+x,{s*b.shoulder,0,0});
        side(a,"pad",s,{-.28f,-.29f,-.3f},{.4f,.38f,.3f},[=](v3 p){return plate(p,m);});
        side(a,"arm",s,{-.15f,-.45f,-.15f},v3(.15f),[=](v3 p){
            float h=p.y+.24f;
            D d{rcone(p,{0,0,0},{0,-.33f,0},.126f,.085f),m.mail};
            return U(d,ccone(p+v3(0,.187f,0),.089f,.115f,.123f),h<-.01f ? m.brass : m.blueSteel);
        });
        side(a,"fore",s,{-.17f,-.39f,-.18f},{.19f,.17f,.17f},[=](v3 p){
            D d{rcone(p,{0,0,0},{0,-.304f,0},.094f,.076f),m.mail};
            float h=p.y-.35f*p.x;
            float cuff=ccone({p.x,h+.161f,p.z},.117f,.083f,.135f);
            d=U(d,cuff-.006f,h>-.069f || h<-.255f ? m.gold : m.steel);
            return U(d,jewel({p.z,p.y,p.x-.094f},.114f,.146f,m.silver,m.blueSteel));
        });
        side(a,"hand",s,{-.12f,-.22f,-.12f},v3(.12f),[=](v3 p){
            return D{rcone(p,{0,0,0},{0,-.106f,0},.074f,.073f),p.y>-.042f ? m.steel : m.mail};
        });
        side(a,"thigh",s,{-.21f,-.54f,-.2f},{.24f,.19f,.2f},[=](v3 p){return cuisse(p,m);});
        side(a,"shin",s,{-.16f,-.52f,-.16f},{.16f,.2f,.19f},[=](v3 p){
            float line=std::fabs(p.y+.318f-.45f*std::fabs(p.x));
            float calf=rcone(p,{0,-.089f,-.014f},{0,-.42f,0},.111f,.073f);
            D d{calf-std::max(.019f-line,0.f),line<.016f ? m.brass : p.z>.036f ? m.steel : m.blueSteel};
            return U(d,jewel({p.x,p.y,p.z+.47f*std::fabs(p.x)-.102f},.134f,.172f,m.gold,m.steel));
        });
        side(a,"foot",s,{-.15f,-.14f,-.16f},{.15f,.15f,.31f},[=](v3 p){return boot(p,m);});
    }
    a.bone("sword","hand_r",{0,-.107f,0},{89,0,0});
    a.part("edge","sword",{-.33f,-.35f,-.14f},{.33f,1.35f,.14f},[=](v3 p){return blade(p,m);});
    a.bone("shield","hand_l",{0,-.107f,0});
    a.part("kite","shield",{-.44f,-.68f,-.12f},{.44f,.52f,.4f},[=](v3 p){
        D d=shield((p-v3(0,0,.204f))/1.14f,m);
        return D{d.d*1.14f,d.m};
    });
}

void animate(Asset& a) {
    std::vector<Footing> land;
    footing(a,land,{"foot_l","foot_r"},.012f);
    footing(a,land,{"shin_l","shin_r","belt","coat","salet","kite","pad_l","pad_r","edge"},.028f);
    a.rig=[&a,land](Pose& p) {
        for(auto n:{"sword","shield"}) orient(a,p,n,euler(p.rot[a.boneIndex(n)]));
        for(int s:{-1,1}) {
            v3 r=p.rot[a.boneIndex("arm"+suffix(s))];
            p.rot[a.boneIndex("pad"+suffix(s))]={r.x*.25f,0,r.z*.42f};
        }
        settle(a,p,land);
    };
    auto pose=[&](float t,bool run) {
        float u=std::sin(t*2*PI),v=std::cos(t*2*PI);
        Pose p=a.pose();
        Sym s{a,p};
        if(run) {
            s.t("root",.027f*v,-.099f+.034f*std::cos(t*4*PI),0).r("pelvis",0,-11*v,3*u)
             .r("spine",11,0,0).r("chest",12,18*v,3*u).r("head",-19,-6*v,0)
             .r("arm_r",24+30*v,5,27).r("fore_r",-48+17*v).r("sword",96+9*v,54,21)
             .r("arm_l",-40-12*v,0,-19).r("fore_l",-69,0,8).r("shield",12,-23+8*v,-6)
             .r("tabard",-17+8*u);
            step(a,p,t,.169f,.337f,.096f);
        } else {
            s.t("root",.011f*u,-.079f+.014f*v,0).r("pelvis",0,17,0)
             .r("spine",6,4,-3).r("chest",2-2*u,7,4).r("head",-9,-25+4*u,-2)
             .r("arm_r",5-3*u,-12,27).r("fore_r",-49-4*v,-6,1).r("sword",117-3*u,38,6)
             .r("arm_l",-32,-26,-29).r("fore_l",-65-3*u,5,0).r("shield",6,-30+3*v,-7);
            foot(a,p,-1,{-.246f,.096f,.233f},-13,0,6);
            foot(a,p,1,{.232f,.096f,-.224f},43,0,6);
        }
        return p;
    };
    for(bool run:{false,true}) {
        auto& c=a.clip(run?"run":"idle",run?12:16,run?16:9,true);
        if(run) c.travel={0,0,4.5f};
        for(int i=0;i<12;++i) c.keys.push_back({i/12.f,pose(i/12.f,run)});
    }
    Pose rest=pose(0,false);
    {
        auto& c=a.clip("attack",12,18,false,6);
        Pose wind=rest,hit=rest;
        Sym{a,wind}.t("root",.04f,-.146f,-.064f).r("chest",-9,30,-9).r("head",3,-48,8)
            .r("arm_r",-89,6,53).r("fore_r",-86).r("sword",-25,29,-22)
            .r("arm_l",-38,0,-45).r("shield",8,19,-18);
        Sym{a,hit}.t("root",-.061f,-.16f,.115f).r("pelvis",0,-8,0).r("chest",22,-24,7)
            .r("head",-21,23,-6).r("arm_r",-99,2,9).r("fore_r",-19).r("sword",101,-7,-7)
            .r("arm_l",24,0,-51).r("fore_l",-49).r("shield",12,-77,6);
        foot(a,hit,-1,{-.26f,.096f,.335f},-4,0,9);
        foot(a,hit,1,{.219f,.096f,-.21f},34,0,9);
        hit.glow=2;
        Pose follow=hit;
        Sym{a,follow}.r("chest",21,-39,11).r("arm_r",-70,-14,4).r("sword",116,-48,17);
        c.keys={{0,rest},{.31f,wind,.75f,1.7f},{6.f/11,hit},{.69f,follow,.8f},{1,rest,1}};
    }
    {
        auto& c=a.clip("cast",10,16,false,5);
        Pose coil=rest,bash=rest;
        Sym{a,coil}.t("root",0,-.19f,-.12f).r("chest",18,-22,6).r("arm_l",6,0,-28)
            .r("fore_l",-98).r("shield",-24,-37,-9).r("arm_r",-14,0,46).r("sword",41,19,-30);
        Sym{a,bash}.t("root",-.035f,-.15f,.218f).r("chest",17,18,0).r("head",-18,-27)
            .r("arm_l",-106,0,-6).r("fore_l",-8).r("shield",-3,1,4).r("arm_r",33,0,43)
            .r("fore_r",-23).r("sword",66,126,-14);
        foot(a,bash,-1,{-.231f,.096f,.385f},0,0,13);
        foot(a,bash,1,{.246f,.142f,-.128f},34,15,8);
        bash.glow=3;
        c.keys={{0,rest},{.32f,coil,.8f,1.7f},{5.f/9,bash,.5f},{.69f,bash},{1,rest,1}};
    }
    {
        auto& c=a.clip("death",14,14,false);
        Pose hurt=rest,drop=rest,down=a.pose();
        Sym{a,hurt}.r("chest",-26,13,-12).r("head",-18,-12).r("sword",65,24,-18);
        Sym{a,drop}.r("spine",21).r("chest",21,6,3).both("thigh",-48,12,8).both("shin",119)
            .both("foot",19).r("arm_r",-25,0,32).r("sword",97,55).r("shield",63,-57)
            .r("tabard",-44);
        Sym{a,down}.t("root",0,-.71f,-.32f).r("spine",69).r("chest",33,3,4).r("head",-5,42)
            .both("thigh",-94,21,2).both("shin",170).both("foot",-17).both("arm",0,0,74)
            .both("fore",-12).r("sword",90,49).r("shield",88,-28).r("tabard",-65).r("plume",62,0,14).r("streamer",24).r("cape0",-40).r("cape1",-34,0,9).r("cape2",-38,0,-9);
        down.glow=.03f;
        c.keys={{0,rest},{.16f,hurt,.6f},{.49f,drop,.48f,1.5f},{.78f,down,.9f},{1,down}};
    }
}
} // namespace
static void build(Asset& a) {
    using namespace strike;
    settings(a,2.13f,39);
    M m{alloy(a,0x8fa6c8,0xc9dcf3),alloy(a,0xc2dbf3,0xffffff),alloy(a,0x5c78a6,0x9cb6da),
        alloy(a,0x44547a,0x66789c),alloy(a,0xf2ae3b,0xffe692),alloy(a,0x9e5825,0xe29535),
        a.mat(cloth(rgb(0x244eb0))),a.mat(cloth(rgb(0x182d73))),a.mat(cloth(rgb(0x417ce3))),
        a.mat(leather(rgb(0x633b30))),a.mat(flat(rgb(0x0d1529))),a.mat(glow(rgb(0x41caff),1.39f)),banner(a)};
    sculpt(a,m);
    animate(a);
}
FORGE_ASSET("hero1",build);
