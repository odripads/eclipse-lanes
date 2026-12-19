// Engine smoke test: a capsule figure with a crystal. Not baked by default ('_' prefix).
#include "model.h"

static void build(Asset& a) {
    a.cell = 128;
    a.ppm = 56;
    a.anchor = {64, 104};
    a.worldHeight = 80;
    Material st;
    st.albedo = rgb(0x9aa3b0);
    st.metal = 1;
    st.spec = 0.6f;
    st.gloss = 60;
    int steel = a.mat(st);
    Material cl;
    cl.albedo = rgb(0x2a3f7a);
    cl.wrap = 0.4f;
    int cloth = a.mat(cl);
    Material cr;
    cr.name = "crystal";
    cr.albedo = rgb(0x6ff0e0);
    cr.emit = rgb(0x40ffe0);
    cr.emitPower = 1.2f;
    cr.glow = 1.f;
    cr.spec = 0.6f;
    cr.gloss = 80;
    int crys = a.mat(cr);
    a.bone("root", "", {0, 0, 0});
    a.bone("body", "root", {0, 0.9f, 0});
    a.bone("arm", "body", {0.3f, 0.45f, 0});
    a.part("torso", "body", {-0.3f, -0.92f, -0.25f}, {0.3f, 0.95f, 0.25f}, [=](v3 p) {
        D d{capsule(p, {0, -0.5f, 0}, {0, 0.4f, 0}, 0.22f), cloth};
        d = U(d, sphere(p - v3(0, 0.75f, 0), 0.17f), steel);
        d = SU(d, capsule(mirrorX(p), {0.12f, -0.5f, 0}, {0.12f, -0.88f, 0.f}, 0.07f), cloth, 0.05f);
        return d;
    });
    a.part("sword", "arm", {-0.06f, -0.75f, -0.08f}, {0.06f, 0.1f, 0.4f}, [=](v3 p) {
        D d{capsule(p, {0, 0, 0}, {0, -0.35f, 0}, 0.055f), steel};
        d = U(d, rbox(p - v3(0, -0.4f, 0.15f), {0.015f, 0.03f, 0.22f}, 0.01f), steel);
        return d;
    });
    a.part("crystal", "body", {-0.12f, 1.0f, -0.12f}, {0.12f, 1.5f, 0.12f}, [=](v3 p) {
        return D{crystal(p - v3(0, 1.08f, 0), 0.08f, 0.22f, 0.12f, 0.06f), crys};
    });
    auto& c = a.clip("idle", 8, 8, true);
    Pose p0 = a.pose(), p1 = a.pose();
    PoseEd{a, p1}.r("arm", -40, 0, 20).r("body", 5);
    p1.glow = 1.6f;
    c.keys = {{0, p0}, {0.5f, p1}};
}
FORGE_ASSET("_dummy", build);
