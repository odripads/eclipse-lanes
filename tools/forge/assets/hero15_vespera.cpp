// Vespera, the Gargoyle Binder. The lancet-arch hood, chased steel and sceptre
// repeat the pointed shapes of the stone sentinels under her command.
#include "kit_grave.h"

namespace {
using namespace kit;
using namespace grave;

struct Paints {
    int plum, fold, silk, hem, night, mail, steel, bright, silver, strap, gem, eye, spirit, team;
};

int patina(Asset& a, int base, int top) {
    Material m = metal(rgb(base), 34, .62f, .32f);
    m.metal = .47f;
    m.top = rgb(top);
    m.topAmt = .55f;
    return a.mat(m);
}

D hood(v3 p, const Paints& m) {
    // Sloping roof, flared sides and a small peak overhanging the void.
    p.z -= .036f;
    v3 q = mirrorX(p);
    float u = sat((p.y + .08f) / .32f);
    float z = p.z + .042f * u;
    float radial = length(v2(q.x, z * .88f));
    float fold = .006f * std::sin(7 * std::atan2(q.x, z) + 4 * u);
    float dome = radial - .182f + .055f * u - fold;
    float roof = p.y - .236f + .58f * q.x + .29f * std::fabs(z);
    float bottom = -.11f - p.y + .28f * q.x;
    float outer = std::max(smax(dome, roof, .032f), bottom);
    float arch = std::max(.80f * (p.y - .156f) + .58f * q.x, q.x - .114f + .06f * p.y);
    arch = std::max(arch, -.096f - p.y + .43f * q.x);
    float lip = p.z - .144f + .27f * q.x - .12f * p.y;
    float opening = std::max(arch, .03f - p.z);
    float edge = std::max(arch - .027f, lip);
    float trim = std::max(edge, -arch);
    float d = std::min(std::max(outer, -opening), std::max({trim, .058f - p.z, outer-.018f}));
    D r{d, m.plum};
    if (p.z > .062f && arch < .028f) r.m = arch < .011f ? m.hem : m.fold;
    else if (fold < -.004f) r.m = m.fold;
    else if (fold > .005f || roof > -.023f) r.m = m.silk;
    float hollow = ellipsoid(p-v3(0,.028f,.015f), {.139f,.161f,.121f});
    r = U(r, hollow, m.night);
    v3 e = rot(q-v3(.049f,.055f,.125f), {-10,17,23});
    float eye = ellipsoid(e, {.035f,.011f,.014f});
    r = Paint(r, eye-.014f, m.gem);
    return U(r, eye, m.eye);
}

D clasp(v3 p, float w, float h, const Paints& m) {
    float k = kite({p.x,p.y}, w, h);
    float bevel = std::fabs(p.z) - .012f + k * .55f;
    D d{std::max(k, bevel)-.004f, k > -.011f ? m.silver : m.mail};
    float gem = octa(v3(p.x, p.y*w/h, p.z-.016f), w*.57f);
    return U(d, gem, p.x + .5f*p.y > 0 ? m.spirit : m.gem);
}

D cuirass(v3 p, const Paints& m) {
    v3 q = mirrorX(p);
    float x = q.x;
    float rib = ellipsoid(p-v3(0,.093f,0), {.211f,.218f,.14f});
    float breast = ellipsoid(rot(q-v3(.075f,.09f,.067f), {0,0,-18}), {.126f,.13f,.113f});
    float neck = rcone(p, {0,.146f,0},{0,.29f,.005f}, .118f,.092f);
    float d = smin(smin(rib, breast,.046f), neck,.027f);
    float y = p.y - .73f*x + 2.4f*sq(x);
    float v = p.y - .119f - .60f*x;
    // Scalloped overlapping lames descend in a chevron to the waist.
    float seam = std::min(std::fabs(y+.022f), std::fabs(y-.046f));
    float relief = std::max(.013f-seam, .015f-std::fabs(v));
    float trim = std::max(.0f, relief);
    d -= trim + .009f*smoothstep(.028f,0,x);
    int mat = y < -.024f ? m.mail : y < .04f ? m.steel : m.bright;
    if (v > 0) mat = m.fold;
    if (relief > .004f || (x < .009f && v < 0)) mat = m.silver;
    else if (seam < .022f || std::fabs(v)<.022f) mat = m.mail;
    D r{d,mat};
    return U(r,clasp(p-v3(0,.153f,.167f),.042f,.069f,m));
}

D pauldron(v3 p, const Paints& m) {
    float x = p.x, z = std::fabs(p.z);
    float y = p.y - .17f*x - 1.55f*x*x + 1.95f*z*z;
    float crown = ellipsoid({x-.026f, y-.018f, p.z}, {.164f,.099f,.16f});
    float lip = y+.022f-.032f*std::cos(26*x);
    D d{std::max(crown, -lip)-.006f, lip < .019f ? m.silver : m.bright};
    if (lip > .019f && lip < .033f) d.m = m.mail;
    // Two sweeping barbs grow from a notched fan of smaller lames.
    for (int i=0; i<2; ++i) {
        float h = y + .045f + i*.057f - .018f*std::cos(26*x);
        float cut = ellipsoid({x-.055f,h,p.z},{.196f-i*.009f,.048f,.157f-i*.013f});
        d = U(d, std::max(cut, -.019f-h), h < -.003f ? m.bright : i ? m.mail : m.steel);
    }
    float thorn = hook(p,{.104f,.069f,0},{.187f,.15f,-.013f},{.231f,.29f,-.028f},.072f,.055f,.008f);
    float inner = hook(p,{-.041f,.082f,-.023f},{-.049f,.16f,-.047f},{-.009f,.262f,-.069f},.055f,.036f,.008f);
    d = SU(d, std::min(thorn,inner), z < .017f ? m.silver : m.steel,.023f);
    float ridge = hook(p,{-.067f,.031f,.108f},{.063f,.054f,.125f},{.211f,.121f,.062f},.021f,.024f);
    d = U(d,ridge,m.silver);
    return U(d,clasp(rot(p-v3(.022f,.008f,.147f), {-21,0,-16}),.037f,.054f,m));
}

D belt(v3 p, const Paints& m) {
    v3 q = mirrorX(p);
    float x = q.x;
    float y = p.y-.45f*x;
    float hip = ellipsoid(p-v3(0,-.005f,0),{.199f,.171f,.142f});
    float wrap = std::max(length(v2(x,p.z*1.31f))-.19f,std::fabs(y-.015f)-.036f);
    D r{hip, m.fold};
    r = U(r,wrap-.006f, std::fabs(y-.015f)>.025f ? m.silver : m.strap);
    r = U(r,clasp(p-v3(0,.016f,.154f),.062f,.093f,m));
    float h = p.y + .083f - .35f*x;
    float plate = ellipsoid(rot(q-v3(.15f,-.061f,0),{0,0,26}),{.074f,.175f,.142f});
    float border = p.y+.21f - .91f*std::fabs(q.z) + .28f*(x-.2f);
    return U(r,std::max(plate,-border), border < .018f || std::fabs(h)<.01f ? m.silver : m.steel);
}

// A pleated silk panel torn on the bias. The transverse curvature and length
// differ between the inner fall, side streamers and the shorter front train.
D fall(v3 p, int i, float len, const Paints& m) {
    float t = sat(-p.y/len);
    float wave = .038f * std::sin(7*t+i*1.6f)*t;
    float w = i==0 ? .153f+.196f*t : i==3 ? .082f+.032f*t : .123f+.083f*t;
    float x = p.x - wave;
    float u = x/w;
    float pleat = std::sin(6.8f*u+2.4f*t+i);
    float z = p.z + .025f*pleat + .018f*std::sin(7*t-i) + .034f*sq(u);
    float f = .5f + .5f*u;
    float split = std::fabs(std::sin(3*PI*f+.53f*i));
    float hem = len * (.69f+.184f*sq(split)+.061f*std::sin(14*f+i)+.021f*u);
    if (i==3) hem = len * (.82f - .17f*std::fabs(u) + .12f*std::sin(6*u));
    float edge = std::max(std::fabs(x)-w, (-p.y-hem)*.175f);
    float d = extrude(std::max(edge,p.y-.062f),z,.017f);
    float hole = kite({x-.038f-w*.2f, p.y+.55f*len+.6f*x},.024f,.079f);
    if(i!=3) d = std::max(d,-hole);
    int mat = pleat < -.36f ? m.fold : pleat > .42f ? m.silk : m.plum;
    if (edge>-.011f || t>.79f) mat = m.hem;
    return {d*.61f,mat};
}

D mantle(v3 p, const Paints& m) {
    float t = sat(-p.y/.56f);
    float w = .229f+.076f*t;
    float z = p.z - .86f*sq(p.x) + .024f*std::cos(31*p.x + 2*t);
    float hem = -.51f + .66f*std::fabs(p.x) + .085f*std::cos(33*p.x);
    float edge = std::max(std::fabs(p.x)-w, hem-p.y);
    return {extrude(std::max(edge,p.y-.07f),z,.018f),m.team};
}

D vambrace(v3 p, const Paints& m) {
    float y = p.y + .125f;
    float shell = ccone(p+v3(0,.132f,0),.109f,.041f,.069f);
    float rib = .008f*std::cos(83*y + 5*p.z);
    D d{rcone(p,{0,0,0},{0,-.247f,0},.059f,.041f), m.strap};
    d = U(d, shell-.005f-rib, rib>.004f ? m.bright : m.steel);
    float barb = hook(p,{.031f,-.09f,-.002f},{.071f,-.021f,-.02f},{.104f,.099f,-.063f},.05f,.037f);
    d = U(d,barb, p.z>.0f ? m.silver : m.steel);
    return U(d,ccone(p+v3(0,.224f,0),.021f,.063f,.05f)-.004f,m.silver);
}

D claw(v3 p, const Paints& m) {
    D d{ellipsoid(p-v3(0,-.051f,0),{.059f,.087f,.046f}),m.mail};
    d = U(d,ellipsoid(p-v3(0,-.071f,-.024f),{.061f,.068f,.031f}),m.steel);
    for(int j=0; j<4; ++j) {
        float u = j-1.5f;
        v3 a{u*.026f,-.096f,.002f};
        v3 b{u*.046f,-.17f+.012f*std::fabs(u),.023f};
        v3 tip{u*.047f, b.y-.035f,.084f-.008f*u};
        d = U(d,rcone(p,a,b,.021f,.014f),m.bright);
        d = U(d,rcone(p,b,tip,.017f,.003f),m.silver);
    }
    d = U(d,hook(p,{-.036f,-.044f,.006f},{-.087f,-.09f,.052f},{-.067f,-.128f,.117f},.032f,.021f),m.bright);
    return d;
}

D sceptre(v3 p, const Paints& m) {
    float y = p.y;
    float radial = length(v2(p.x,p.z));
    float rod = cyl(p-v3(0,.146f,0),.025f,.324f);
    D d{rod, std::cos(119*y+2*std::atan2(p.x,p.z)) > .54f ? m.bright : m.strap};
    for (float k : {-.146f,-.091f,.096f,.309f,.363f}) {
        d = U(d,ccone(p-v3(0,k,0),.018f,.034f,.044f)-.003f,m.silver);
    }
    d = U(d,crystal(p+v3(0,.188f,0),.041f,.016f,.043f,.079f),m.bright);
    // Fluted iron cage with a suspended, two-colour cut soul.
    v3 q = mirrorX(p);
    float prong = hook(q,{.017f,.392f,0},{.117f,.543f,0},{.078f,.683f,0},.046f,.032f);
    float barb = rcone(q,{.087f,.489f,0},{.165f,.48f,0},.036f,.004f);
    d = U(d,std::min(prong,barb), std::fabs(p.z)<.016f ? m.silver : m.steel);
    d = U(d,crystal(p-v3(0,.479f,0),.067f,.087f,.18f,.079f), radial < .042f || y>.581f ? m.eye : m.spirit);
    // Curled fingers and crossing thumb, built in the shaft's local frame.
    d = U(d,ellipsoid(p-v3(0,0,-.034f),{.061f,.084f,.04f}),m.mail);
    for(int j=-1; j<3; ++j) {
        float k = (j-.5f)*.028f;
        d = U(d,hook(p,{.041f,k,-.038f},{.048f,k,.021f},{-.023f,k+.005f,.047f},.019f,.018f,.012f),m.bright);
    }
    return U(d,hook(p,{-.037f,-.024f,-.02f},{-.05f,.014f,.024f},{-.024f,.052f,.034f},.029f,.023f,.013f),m.silver);
}

D chain(v3 p, bool last, const Paints& m) {
    D d = NONE;
    for (int i=0; i<3; ++i) {
        v3 q = rot(p-v3(0,-.025f-i*.054f,0),{0,i%2 ? 64.f : -14.f,0});
        float link = length(v2(length(v2(q.x,q.y*.61f))-.019f,q.z))-.0088f;
        d = U(d,link,i%2 ? m.steel : m.silver);
    }
    if(last) d = U(d,clasp(p+v3(0,.199f,0),.035f,.069f,m));
    return d;
}

D greave(v3 p, const Paints& m) {
    float u = sat(-p.y/.34f);
    float d = rcone(p,{0,-.073f,-.009f},{0,-.338f,0},.082f,.046f);
    float line = std::fabs(p.x)*.75f - p.y*.28f;
    float ridge = .015f*smoothstep(.058f,0,std::fabs(p.x)) * smoothstep(0,.048f,p.z);
    float cuff = std::fabs(p.y+.26f-.53f*std::fabs(p.x));
    D r{d-ridge-std::max(.012f-cuff,0.f), cuff<.012f || line<.048f ? m.bright : u<.61f ? m.steel : m.mail};
    float k = kite({p.x,p.y},.084f,.126f);
    float knee = extrude(k,p.z+.61f*std::fabs(p.x)-.056f,.052f);
    return U(r,knee-.004f,k>-.018f || std::fabs(p.x)<.009f ? m.silver : m.steel);
}

D boot(v3 p, const Paints& m) {
    float heel = ellipsoid(p+v3(0,.026f,0),{.057f,.066f,.069f});
    float toe = hook(p,{0,-.046f,.012f},{0,-.052f,.109f},{0,-.054f,.206f},.055f,.046f);
    float lip = std::sin(79*p.z-26*std::fabs(p.x));
    return {std::min(heel,toe)-.002f*lip,lip>.47f ? m.bright : m.steel};
}

void sculpt(Asset& a, const Paints& m) {
    Body b;
    b.hip=1.135f; b.spine=.121f; b.chest=.174f; b.neck=.221f; b.head=.083f;
    b.clavY=.184f; b.shoulder=.14f; b.armOut=0; b.upper=.266f; b.fore=.247f;
    b.hipX=.09f; b.hipY=-.021f; b.thigh=b.shin=.34f;
    humanoid(a,b);
    a.part("cowl","head",{-.21f,-.16f,-.22f},{.21f,.26f,.25f},[=](v3 p){return hood(p,m);});
    a.part("gorget","neck",{-.18f,-.14f,-.18f},{.18f,.16f,.18f},[=](v3 p){
        p.y -= .52f*std::fabs(p.x);
        return D{ccone(p,.068f,.153f,.101f)-.009f,p.y<-.035f ? m.silk : m.fold};
    });
    a.part("cuirass","chest",{-.26f,-.15f,-.19f},{.26f,.42f,.23f},[=](v3 p){return cuirass(p,m);});
    a.part("stays","spine",{-.19f,-.2f,-.16f},{.19f,.31f,.16f},[=](v3 p){
        v3 q{p.x,p.y,p.z*1.2f};
        float v = std::cos(80*(p.y-.65f*std::fabs(p.x)));
        return D{rcone(q,{0,-.045f,0},{0,.135f,0},.133f,.15f)-v*.006f,v>.62f ? m.silk : m.strap};
    });
    a.part("girdle","pelvis",{-.33f,-.26f,-.2f},{.33f,.21f,.24f},[=](v3 p){return belt(p,m);});
    for(int s : {-1,1}) {
        std::string x = suffix(s);
        a.bone("pad"+x,"clav"+x,{.14f*s,0,0});
        side(a,"pad",s,{-.29f,-.23f,-.2f},{.29f,.326f,.22f},[=](v3 p){return pauldron(p,m);});
        side(a,"arm",s,{-.14f,-.42f,-.2f},{.14f,.11f,.13f},[=](v3 p){
            float y = -p.y;
            float fold = .009f*std::sin(8*std::atan2(p.x,p.z)+13*y);
            float d = rcone(p,{0,0,0},{0,-.266f,0},.091f,.058f);
            float cuff = ccone(p+v3(0,.175f,0),.106f,.105f,.072f)+fold;
            float hang = hook(p,{0,-.201f,-.044f},{.008f,-.283f,-.09f},{.055f,-.39f,-.17f},.058f,.043f);
            return D{std::min({d,cuff,hang}),y>.25f ? m.hem : fold>.001f ? m.fold : m.plum};
        });
        side(a,"fore",s,{-.11f,-.31f,-.13f},{.14f,.14f,.11f},[=](v3 p){return vambrace(p,m);});
        side(a,"thigh",s,{-.13f,-.43f,-.13f},{.13f,.13f,.13f},[=](v3 p){
            float d = rcone(p,{0,-.043f,0},{0,-.34f,0},.103f,.076f);
            float line = std::cos(45*(p.y+.72f*p.x));
            return D{d-line*.005f,line>.68f ? m.steel : m.strap};
        });
        side(a,"shin",s,{-.14f,-.43f,-.14f},{.14f,.15f,.15f},[=](v3 p){return greave(p,m);});
        side(a,"foot",s,{-.085f,-.14f,-.10f},{.085f,.08f,.24f},[=](v3 p){return boot(p,m);});
    }
    a.part("talons","hand_r",{-.13f,-.24f,-.09f},{.13f,.065f,.14f},[=](v3 p){return claw(p,m);});
    a.part("wrist","hand_l",v3(-.13f),v3(.08f),[=](v3 p){
        return D{rcone(p,{0,0,0},{0,-.072f,0},.045f,.052f),m.steel};
    });
    a.bone("sceptre","hand_l",{0,-.074f,0},{0,0,138});
    a.part("key","sceptre",{-.19f,-.3f,-.11f},{.19f,.78f,.11f},[=](v3 p){return sceptre(p,m);});
    for(int i=0; i<3; ++i) {
        std::string n = "chain"+std::to_string(i);
        a.bone(n,i==0 ? "sceptre" : "chain"+std::to_string(i-1),{0,i==0 ? -.195f : -.162f,0});
        Bone& bone = a.B(n);
        bone.dyn=true; bone.tip={0,i==2 ? -.266f : -.162f,0}; bone.stiff=118; bone.damp=14;
        bone.maxAngle=19; bone.grav=7;
        a.part(n,n,{-.07f,-.28f,-.07f},{.07f,.042f,.07f},[=](v3 p){return chain(p,i==2,m);}).voxel=.0038f;
    }
    for(int i=0; i<4; ++i) {
        std::string n = "train"+std::to_string(i);
        float len[] = {.89f,.96f,1.02f,.868f};
        v3 anchor[] = {{0,0,-.106f},{-.117f,-.005f,-.035f},{.117f,-.005f,-.035f},{0,-.045f,.156f}};
        v3 tilt[] = {{29,-11,5},{25,12,-12},{33,-14,25},{-42,-13,42}};
        a.bone(n,"pelvis",anchor[i],tilt[i]);
        Bone& bone = a.B(n);
        bone.dyn=true; bone.tip={0,-len[i],0}; bone.maxAngle=15; bone.damp=10; bone.stiff=75+i*6;
        a.part(n,n,{-.43f,-1.1f,-.19f},{.43f,.092f,.094f},[=](v3 p){return fall(p,i,len[i],m);});
    }
    a.bone("mantle","chest",{0,.19f,-.138f},{25,0,0});
    a.part("sigil","mantle",{-.15f,-.38f,-.12f},{.15f,.098f,.09f},[=](v3 p){
        float t = sat(-p.y/.56f);
        float z = p.z - .86f*sq(p.x) + .024f*std::cos(31*p.x + 2*t) + .014f;
        float mark = std::fabs(kite({p.x,p.y+.153f},.093f,.163f)) - .011f;
        mark = std::min(mark,kite({p.x,p.y+.138f},.035f,.076f));
        return D{extrude(mark,z,.011f),std::fabs(p.x) > .019f ? m.silver : m.bright};
    });
    a.part("standard","mantle",{-.33f,-.64f,-.07f},{.33f,.1f,.15f},[=](v3 p){return mantle(p,m);}).team=true;
}

void animate(Asset& a) {
    // Keep weapon direction in world space as the wrist follows the elbow.
    // Only the root link has a vertical target, the other links trail it.
    a.rig = [&a](Pose& p) {
        orient(a,p,"sceptre",euler(p.rot[a.boneIndex("sceptre")]));
        float floor = smoothstep(.82f,.29f,jointPos(a,p,"chain0").y);
        orient(a,p,"chain0",rotX(94*floor)*rotZ(-9));
    };
    auto glide = [&](float phase, bool rush) {
        Pose p = a.pose();
        Sym s{a,p};
        float u = 2*PI*phase;
        float f=std::sin(u), g=std::cos(u);
        s.t("root",.024f*f,(rush ? -.078f : .019f)+(rush ? .012f : .028f)*g,0);
        s.r("pelvis",rush ? 18+f : 2*g,-8+4*f,2*g);
        s.r("chest",rush ? 14 : -4+3*f,16+4*g,3*f);
        s.r("head",rush ? -38 : -7-3*f,-7+3*g,-4);
        s.r("thigh_r",rush ? -9-5*f : -30-4*f,-5,4);
        s.r("shin_r",rush ? 43 : 40+4*g,0,-4);
        s.r("thigh_l",rush ? 4+7*f : -2+3*g,9,-5);
        s.r("shin_l",rush ? 25 : 14+3*f,0,5);
        s.both("foot",48,8,0);
        s.r("arm_r",rush ? 10 : 7-4*g,27,53+4*g);
        s.r("fore_r",rush ? -48 : -106-6*f,35,-21);
        s.r("hand_r",-26,10,6);
        s.r("arm_l",rush ? 12 : -8,0,-27-4*f);
        s.r("fore_l",rush ? -18 : -29-6*g,-16,-5);
        s.r("sceptre",0,rush ? -38 : 25+5*f,rush ? 115 : 131+6*g);
        s.r("mantle",rush ? 6+6*g : 1+5*g,5*f,2*g);
        for(int i=0; i<4; ++i)
            s.r("train"+std::to_string(i), (rush ? (i==3 ? 33 : 14) : 0)+6*std::sin(u+i),3*g,5*std::cos(u+i));
        p.glow=1+.2f*g;
        return p;
    };
    for(int run : {0,1}) {
        Clip& c = a.clip(run ? "run" : "idle",run ? 12 : 18,run ? 14 : 9,true);
        if(run) c.travel={0,0,4.5f};
        for(int i=0; i<8; ++i) c.keys.push_back({i/8.f,glide(i/8.f,run)});
    }
    Pose rest=glide(0,false);
    {
        auto& c=a.clip("attack",15,18,false,7);
        Pose draw=rest, snap=rest;
        Sym{a,draw}.r("chest",-12,-32,4).r("head",0,34,-4).r("arm_l",14,0,-63)
            .r("fore_l",-75,0,-19).r("sceptre",0,-24,12).r("arm_r",-33,5,40).t("root",0,.056f,-.08f);
        Sym{a,snap}.r("chest",21,32,-5).r("head",-22,-22,1).r("arm_l",-92,-18,-4)
            .r("fore_l",-14,0,0).r("sceptre",0,91,86).r("arm_r",23,-7,49)
            .r("fore_r",-42,0,0).t("root",0,.01f,.164f);
        snap.glow=3;
        Pose follow=snap;
        Sym{a,follow}.r("sceptre",0,119,111).r("chest",24,40,-6);
        c.keys={{0,rest},{.29f,draw,.86f,1.5f},{.5f,snap},{.61f,follow,.8f},{1,rest,1}};
    }
    {
        auto& c=a.clip("cast",17,15,false,8);
        Pose bow=rest, lift=rest;
        Sym{a,bow}.r("chest",17,8,0).r("head",3,0,0).both("arm",-18,0,22)
            .both("fore",-44,-12,-13).r("sceptre",0,35,101).t("root",0,-.02f,0);
        Sym{a,lift}.r("chest",-15,5,0).r("head",-19,0,-3).both("arm",-35,2,103)
            .both("fore",-64,0,32).both("pad",0,0,21).r("sceptre",0,24,23)
            .r("hand_r",-17,0,0).t("root",0,.062f,0);
        lift.glow=3;
        Pose hold=lift;
        Sym{a,hold}.both("arm",-24,0,114).t("root",0,.056f,0);
        c.keys={{0,rest},{.24f,bow,.82f,1.6f},{.5f,lift,.4f},{.69f,hold,.6f},{1,rest,1}};
    }
    {
        auto& c=a.clip("death",17,13,false);
        Pose hit=rest, drop=rest, down=rest;
        Sym{a,hit}.r("chest",-27,-24,12).r("head",-18,12,8).both("arm",0,0,56)
            .r("sceptre",0,-12,78).t("root",0,.101f,-.043f);
        Sym{a,drop}.t("root",0,-.478f,0).both("thigh",-61,12,8).both("shin",115)
            .both("foot",31).r("chest",32,4,-8).r("head",7,0,0).r("sceptre",0,28,96)
            .both("arm",-33,0,38).both("fore",-31);
        Sym{a,down}.t("root",0,-.878f,0).r("pelvis",0,0,0).r("spine",74,0,0).r("chest",24,7,0)
            .r("head",0,35,0).both("thigh",-97,31,2).both("shin",178).both("foot",-16)
            .both("arm",-22,0,50).both("fore",-9).r("sceptre",0,2,90).r("mantle",-28,0,0);
        for(int i=0;i<4;++i) Sym{a,down}.r("train"+std::to_string(i),i==3 ? -63 : 53,0,0);
        down.glow=.03f;
        c.keys={{0,rest},{.17f,hit,.7f,1.6f},{.42f,drop},{.72f,down,.9f},{1,down,1}};
    }
}
} // namespace

static void build(Asset& a) {
    using namespace kit;
    a.cell=192; a.ppm=43; a.anchor={96,121}; a.worldHeight=85;
    a.texSize=1024; a.modelHeight=1.95f; a.triBudget=13550;
    a.meshErr=.099f; a.meshVoxel=.0041f; a.voxel=.0041f; a.aoRadius=.117f;
    Paints m{
        a.mat(cloth(rgb(0x67437e),rgb(0x4d365f))),a.mat(cloth(rgb(0x4b355f))),
        a.mat(cloth(rgb(0x83569a))),a.mat(cloth(rgb(0xa878a9))),a.mat(flat(rgb(0x050413))),
        patina(a,0x384860,0x57718a), patina(a,0x326077,0x67abb2),patina(a,0x437b88,0x73b4c6),
        patina(a,0x87afb9,0xbde2e6),a.mat(leather(rgb(0x493851))),patina(a,0x325c79,0x65b1d6),
        a.mat(glow(rgb(0x58ffff),1.95f)),a.mat(glow(rgb(0x298dff),1.24f)),grave::banner(a)
    };
    a.mats[m.night].gloss=1;
    sculpt(a,m);
    animate(a);
}
FORGE_ASSET("hero15",build);
