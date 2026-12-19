// Weathered stump with flared roots, a broken branch and visible growth rings.
#include "kit_nature.h"
using namespace kit;

namespace {
void build(Asset& a) {
    a.cell = 128;
    a.ppm = 58;
    a.anchor = {64, 96};
    a.dirs = 1;
    a.worldHeight = 38;
    a.lineDepth = 0.06f;
    a.modelHeight = 0.85f;
    a.triBudget = 2200;
    a.meshVoxel = 0.0055f;
    a.texSize = 1024;
    a.aoRadius = 0.1f;
    int bark = a.mat(nature::bark(rgb(0x66503a), rgb(0x362b22)));
    int cut = a.mat(kit::stone(rgb(0xb08a56), rgb(0x80633f)));
    int dark = a.mat(nature::bark(rgb(0x3b3026), rgb(0x211d18)));
    int moss = a.mat(nature::foliage(rgb(0x617b42), rgb(0x384e30), rgb(0x94a45d)));
    a.bone("root", "", {0, 0, 0});
    a.part("stump", "root", {-1.02f, -0.06f, -1.0f}, {1.02f, 1.06f, 1.0f}, [=](v3 p) {
        float d = rcone(p, {0, 0, 0}, {0.025f, 0.68f, 0}, 0.46f, 0.34f);
        D r{d, bark};
        float angle = std::atan2(p.z, p.x);
        r = Paint(r, std::fabs(std::sin(angle * 8 + p.y * 2)) - 0.16f, dark);
        for (int i = 0; i < 7; i++) {
            float ang = i * 2 * PI / 7;
            v3 dir{std::cos(ang), 0, std::sin(ang)};
            r = SU(r, rcone(p, dir * 0.12f + v3(0, 0.26f, 0), dir * 0.66f + v3(0, 0.015f, 0), 0.13f, 0.025f), bark, 0.05f);
        }
        r = U(r, rcone(p, {-0.22f, 0.4f, 0}, {-0.58f, 0.78f, 0.05f}, 0.13f, 0.055f), bark);
        r = U(r, cyl(p - v3(0.025f, 0.67f, 0), 0.335f, 0.025f, 0.006f), cut);
        for (float rad : {0.075f, 0.14f, 0.215f, 0.285f}) r = U(r, torus(p - v3(0.025f, 0.694f, 0), rad, 0.006f), dark);
        r = Carve(r, cyl(p - v3(0.025f, 0.72f, 0), 0.045f, 0.08f), dark);
        for (int i = 0; i < 9; i++) {
            float ang = i * 2.4f;
            v3 at{0.31f * std::cos(ang), 0.66f, 0.31f * std::sin(ang)};
            r = U(r, nature::leafAt(p, at, {25, -ang / DEG, 0}, 0.16f, 0.05f, 0.014f), moss);
        }
        r.d = std::max(r.d, -p.y);
        return r;
    }, 0);
    Clip& c = a.clip("idle", 1, 1, true);
    c.keys = {{0, a.pose()}};
}
}  // namespace
FORGE_ASSET("stump", build);
