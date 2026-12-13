// neutral_sprite - Shard Sprite. A floating amber crystal spirit with a three-piece
// core, a small crown, six orbiting splinters and a narrow old metal rune band.
#include "kit_fighters.h"
using namespace kitf;

namespace {
struct Mats {
    int amber, light, dark, glow, team;
};

void placeBone(const Asset& a, Pose& p, const std::string& bone, const Xf& target) {
    int ib = a.boneIndex(bone);
    const Bone& B = a.bones[ib];
    Xf pw = B.parent >= 0 ? fk(a, p, B.parent) : Xf{};
    p.rot[ib] = toEuler(transpose(pw.r) * target.r) - B.rest;
    p.pos[ib] = transpose(pw.r) * (target.t - pw.t) - B.offset;
}

float coreShape(v3 p) { return crystal(p + v3(0, 0.22f, 0), 0.135f, 0.12f, 0.26f, 0.30f); }
D core(v3 p, const Mats& m, int seg) {
    float d = coreShape(p);
    float split = p.x + p.y * 0.18f;
    if (seg == 0) d = std::max(d, fabs(split) - 0.065f);
    if (seg == 1) d = std::max(d, split + 0.055f);
    if (seg == 2) d = std::max(d, -split + 0.055f);
    D r{d, m.amber};
    if (p.x + p.y * 0.35f > 0.035f) r.m = m.light;
    if (p.z < -0.025f) r.m = m.dark;
    if (seg == 0) {
        v3 q = mirrorX(p);
        r = Carve(r, ellipsoid(q - v3(0.041f, -0.055f, 0.137f), {0.019f, 0.026f, 0.025f}), m.dark);
        r = U(r, ellipsoid(q - v3(0.041f, -0.055f, 0.143f), {0.009f, 0.014f, 0.009f}), m.glow);
        float crack = capsule(p, {-0.028f, -0.24f, 0.13f}, {0.025f, -0.12f, 0.145f}, 0.005f);
        crack = std::min(crack, capsule(p, {0.025f, -0.12f, 0.145f}, {-0.01f, 0.02f, 0.14f}, 0.004f));
        r = Carve(r, crack, m.glow);
    }
    return r;
}
D crown(v3 p, const Mats& m) {
    float d = crystal(p + v3(0, 0.03f, 0), 0.055f, 0.07f, 0.13f, 0.04f);
    d = std::min(d, crystal(rot(p - v3(0.09f, 0.005f, 0), v3(0, 0, -32)) + v3(0, 0.04f, 0), 0.032f, 0.045f, 0.075f));
    d = std::min(d, crystal(rot(p - v3(-0.09f, 0.005f, 0), v3(0, 0, 32)) + v3(0, 0.04f, 0), 0.032f, 0.045f, 0.075f));
    D r{d, m.light};
    if (p.z < 0) r.m = m.amber;
    return r;
}
D shard(v3 p, const Mats& m, int i) {
    v3 q = rot(p + v3(0, 0.075f, 0), v3(12.f * (i % 3), i * 31.f, 18.f * ((i & 1) ? 1 : -1)));
    float d = crystal(q, 0.036f, 0.05f, 0.085f, 0.075f);
    D r{d, i == 0 ? m.glow : ((i & 1) ? m.light : m.amber)};
    if (q.z < 0 && i != 0) r.m = m.dark;
    return r;
}
D band(v3 p, const Mats& m) {
    float d = torus(p - v3(0, -0.13f, 0), 0.163f, 0.009f);
    float marks = 1e9f;
    for (int i = 0; i < 6; i++) {
        float ang = i * PI / 3.f;
        v3 at{0.164f * cos(ang), -0.13f, 0.164f * sin(ang)};
        marks = std::min(marks, sphere(p - at, 0.014f));
    }
    return {std::min(d, marks), m.team};
}
}

static void build(Asset& a) {
    a.cell = 192;
    a.ppm = 64;
    a.anchor = {96, 128};
    a.worldHeight = 52;
    a.lineDepth = 0.035f;
    a.modelHeight = 1.2f;
    a.triBudget = 3400;
    a.texSize = 1024;
    a.meshVoxel = 0.002f;
    a.meshErr = 0.005f;
    a.aoRadius = 0.07f;
    a.teamColor = rgb(0xa99064);

    Mats m;
    Material am = stone(rgb(0x8b572c), rgb(0x543722));
    am.vary = 0.24f;
    am.grain = 0.025f;
    am.edge = 0.45f;
    am.spec = 0.22f;
    am.gloss = 35;
    m.amber = a.mat(am);
    Material li = stone(rgb(0xbd8b47), rgb(0x7d552e));
    li.vary = 0.18f;
    li.edge = 0.55f;
    li.spec = 0.26f;
    li.gloss = 40;
    m.light = a.mat(li);
    Material dk = stone(rgb(0x60402b), rgb(0x382c23));
    dk.vary = 0.2f;
    dk.edge = 0.3f;
    m.dark = a.mat(dk);
    m.glow = a.mat(glow(rgb(0xffc65a), 2.1f, 0.7f, true));
    Material tm = metal(rgb(0xd3d3d3), 24, 0.55f, 0.25f);
    tm.team = true;
    m.team = a.mat(tm);

    a.bone("root", "", {0, 0, 0});
    a.bone("body", "root", {0, 0.67f, 0});
    for (int i = 0; i < 3; i++) a.bone("core" + std::to_string(i), "body", {0, 0, 0});
    a.bone("crown", "body", {0, 0.235f, 0});
    for (int i = 0; i < 6; i++) a.bone("shard" + std::to_string(i), "root", {0, 0.65f, 0});

    for (int i = 0; i < 3; i++) {
        a.part("core" + std::to_string(i), "core" + std::to_string(i), {-0.20f, -0.53f, -0.20f}, {0.20f, 0.26f, 0.21f},
               [=](v3 p) { return core(p, m, i); }, 1).voxel = 0.0018f;
    }
    a.part("crown", "crown", {-0.16f, -0.09f, -0.11f}, {0.16f, 0.25f, 0.11f}, [=](v3 p) { return crown(p, m); }, 1).voxel = 0.0018f;
    a.part("band", "body", {-0.19f, -0.16f, -0.19f}, {0.19f, -0.09f, 0.19f}, [=](v3 p) { return band(p, m); }, 2).team = true;
    for (int i = 0; i < 6; i++) {
        std::string bn = "shard" + std::to_string(i);
        a.part(bn, bn, {-0.15f, -0.17f, -0.15f}, {0.15f, 0.18f, 0.15f}, [=](v3 p) { return shard(p, m, i); }, 1).voxel = 0.0018f;
    }

    auto hover = [&](float t, float energy, bool running) {
        Pose p = a.pose();
        Sym s{a, p};
        float ph = 2 * PI * t;
        s.t("body", 0, 0.035f * sin(ph) * (1 + energy * 0.3f), 0);
        s.r("body", running ? 14 : 3 * sin(ph), 8 * sin(ph * 0.5f), running ? -5 : 3 * cos(ph));
        s.r("crown", -4 * sin(ph), 18 * t, 3 * cos(ph));
        for (int i = 0; i < 6; i++) {
            std::string bn = "shard" + std::to_string(i);
            float ang = i * 2 * PI / 6.f + PI / 2 + ph * (running ? 2.f : 1.f);
            float R = 0.40f + 0.025f * sin(ph * 2 + i);
            v3 at{R * cos(ang), 0.65f + 0.11f * sin(ang * 2 + ph), R * sin(ang) - (running ? 0.18f : 0.f)};
            s.t(bn, at.x, at.y, at.z);
            s.r(bn, 20 * sin(ph + i), -ang / DEG + 90, 25 * cos(ph * 1.3f + i));
        }
        p.glow = 1.f + energy * 0.35f * sin(ph);
        return p;
    };
    {
        Clip& c = a.clip("idle", 16, 10, true);
        for (int i = 0; i < 10; i++) c.keys.push_back({i / 10.f, hover(i / 10.f, 1, false)});
    }
    {
        Clip& c = a.clip("run", 12, 15, true);
        c.travel = {0, 0, 2.6f};
        for (int i = 0; i < 8; i++) c.keys.push_back({i / 8.f, hover(i / 8.f, 1.5f, true)});
    }
    {
        Clip& c = a.clip("attack", 14, 18, false, 7);
        Pose p0 = hover(0, 0, false);
        Pose draw = hover(0, 1, false);
        {
            Sym s{a, draw};
            s.t("body", 0, -0.04f, -0.10f).r("body", -20, 0, -8).r("crown", -15, -20, 0);
            s.t("shard0", 0, 0.76f, -0.32f).r("shard0", -45, 0, 0);
            for (int i = 1; i < 6; i++) {
                float ang = i * 2 * PI / 6.f + PI / 2;
                s.t("shard" + std::to_string(i), 0.29f * cos(ang), 0.65f + 0.07f * sin(ang * 2), 0.29f * sin(ang));
            }
            draw.glow = 1.8f;
        }
        Pose flick = hover(0, 1, false);
        {
            Sym s{a, flick};
            s.t("body", 0, 0.03f, 0.08f).r("body", 20, 0, 6).r("crown", 12, 25, 0);
            s.t("shard0", 0, 0.73f, 0.92f).r("shard0", 80, 0, 0);
            flick.glow = 3.2f;
        }
        Pose follow = flick;
        Sym{a, follow}.t("shard0", 0, 0.70f, 1.15f).r("body", 12, 0, 3);
        follow.glow = 1.5f;
        Pose end = hover(0, 0, false);
        Sym{a, end}.t("shard0", 0, 0.70f, 1.15f);
        c.keys = {{0, p0}, {4.f / 13, draw, 0.5f}, {5.5f / 13, draw, 1, 2.7f}, {7.f / 13, flick, 0}, {9.f / 13, follow, 0.4f}, {1, end, 1}};
    }
    {
        Clip& c = a.clip("cast", 14, 14, false, 7);
        Pose p0 = hover(0, 0, false);
        Pose gather = hover(0, 1, false);
        {
            Sym s{a, gather};
            s.t("body", 0, -0.10f, 0).r("body", -10, 0, 0);
            for (int i = 0; i < 6; i++) {
                float ang = i * 2 * PI / 6.f + PI / 2;
                s.t("shard" + std::to_string(i), 0.24f * cos(ang), 0.64f, 0.24f * sin(ang));
            }
            gather.glow = 1.8f;
        }
        Pose bloom = hover(0, 1, false);
        {
            Sym s{a, bloom};
            s.t("body", 0, 0.13f, 0).r("body", 0, 45, 0).r("crown", 0, 80, 0);
            for (int i = 0; i < 6; i++) {
                float ang = i * 2 * PI / 6.f + PI / 2;
                s.t("shard" + std::to_string(i), 0.56f * cos(ang), 0.72f + 0.10f * sin(ang * 2), 0.56f * sin(ang));
            }
            bloom.glow = 3.3f;
        }
        c.keys = {{0, p0}, {4.f / 13, gather, 0.7f, 1.6f}, {7.f / 13, bloom, 0}, {10.f / 13, bloom, 0.5f}, {1, p0, 1}};
    }
    {
        Clip& c = a.clip("death", 20, 12, false);
        Pose p0 = hover(0, 0, false);
        Pose crack = hover(0, 1, false);
        {
            Sym s{a, crack};
            s.r("body", -8, 12, 9).t("body", 0, -0.05f, 0);
            s.t("core1", -0.025f, 0.01f, 0).t("core2", 0.025f, -0.01f, 0);
            crack.glow = 3.5f;
        }
        Pose burst = crack;
        {
            Sym s{a, burst};
            s.t("body", 0, -0.18f, 0).r("body", 35, 25, 15);
            s.t("core1", -0.20f, 0.12f, -0.05f).r("core1", -25, -30, -30);
            s.t("core2", 0.20f, 0.08f, 0.08f).r("core2", 30, 35, 28);
            for (int i = 0; i < 6; i++) {
                float ang = i * 2 * PI / 6.f + PI / 2;
                s.t("shard" + std::to_string(i), 0.72f * cos(ang), 0.75f + 0.15f * (i & 1), 0.72f * sin(ang));
            }
            burst.glow = 2.f;
        }
        Pose down = a.pose();
        {
            Sym s{a, down};
            s.t("body", 0, -0.34f, 0).r("body", 75, 0, 8);
            for (int i = 0; i < 3; i++) {
                Xf xf{rotY(i * 38.f) * rotX(82), v3((i - 1) * 0.24f, 0.26f, (i - 1) * 0.08f)};
                placeBone(a, down, "core" + std::to_string(i), xf);
            }
            placeBone(a, down, "crown", Xf{rotZ(105), v3(0.20f, 0.12f, -0.26f)});
            for (int i = 0; i < 6; i++) {
                float ang = i * 2 * PI / 6.f + PI / 2;
                placeBone(a, down, "shard" + std::to_string(i),
                          Xf{rotY(i * 43.f) * rotX(86), v3(0.67f * cos(ang), 0.075f, 0.67f * sin(ang))});
            }
            down.glow = 0.15f;
        }
        Pose impact = kit::lerp(burst, down, 0.58f);
        settle(a, impact, {{"core0", 0.24f}, {"core1", 0.24f}, {"core2", 0.24f}, {"crown", 0.10f}});
        c.keys = {{0, p0}, {3.f / 19, crack, 0.5f}, {5.f / 19, crack, 1, 1.8f}, {8.f / 19, burst, 0.2f, 1.5f},
                  {12.f / 19, impact, 0.1f, 1.6f}, {15.f / 19, down, 0, 1.3f}, {17.f / 19, down, 0.6f}, {1, down, 1}};
    }
}
FORGE_ASSET("neutral_sprite", build);
