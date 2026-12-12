// Low leafy shrub with a gentle crown sway.
#include "kit_nature.h"
using namespace kit;

namespace {
void build(Asset& a) {
    a.cell = 128;
    a.ppm = 70;
    a.anchor = {64, 99};
    a.dirs = 1;
    a.worldHeight = 44;
    a.lineDepth = 0.05f;
    a.modelHeight = 1.05f;
    a.triBudget = 3000;
    a.meshVoxel = 0.0055f;
    a.texSize = 1024;
    a.aoRadius = 0.1f;
    int bark = a.mat(nature::bark(rgb(0x55432e), rgb(0x2e281e)));
    int leaf = a.mat(nature::foliage(rgb(0x4e743d), rgb(0x2c4b2e), rgb(0x8da357)));
    int light = a.mat(nature::foliage(rgb(0x76934c), rgb(0x496335), rgb(0xb2ba6e)));
    a.bone("root", "", {0, 0, 0});
    a.bone("trunk", "root", {0, 0, 0});
    a.bone("crown", "trunk", {0, 0, 0});
    a.part("bush", "crown", {-0.95f, -0.05f, -0.85f}, {0.95f, 1.15f, 0.85f}, [=](v3 p) {
        D r = NONE;
        const v3 centres[] = {{-0.38f, 0.35f, 0}, {0.35f, 0.38f, 0.08f}, {0, 0.58f, -0.15f}, {-0.1f, 0.3f, 0.32f}, {0.15f, 0.75f, 0.05f}};
        for (int i = 0; i < 5; i++) {
            v3 c = centres[i];
            r = SU(r, rcone(p, {0, 0, 0}, c, 0.04f, 0.014f), bark, 0.025f);
            v3 rad{0.36f, 0.29f, 0.33f};
            r = SU(r, ellipsoid(p - c, rad), i % 2 ? light : leaf, 0.06f);
            for (int j = 0; j < 7; j++) {
                float ang = j * 2.39996f + i;
                float yy = -0.25f + j * 0.08f;
                v3 dir{std::cos(ang), yy, std::sin(ang)};
                v3 at = c + v3(dir.x * rad.x, dir.y * rad.y, dir.z * rad.z) * 0.9f;
                r = U(r, nature::veinedLeaf(p, at, {35.f + yy * 50, -ang / DEG, 0}, 0.2f, 0.06f, j % 3 ? leaf : light, light, 0.012f));
            }
        }
        r.d = std::max(r.d, -p.y);
        return r;
    }, 0);
    nature::wind(a, 0.25f, 1.2f);
}
}  // namespace
FORGE_ASSET("bush", build);
