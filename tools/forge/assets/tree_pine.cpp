// tree_pine - five layered conical foliage tiers on a flared trunk. Each tier is a separate closed
// mesh chunk, avoiding the non-manifold rim intersections of the old blended crown. The idle clip is wind.
#include "kit.h"
using namespace kit;

namespace {
struct Mats {
    int needles, bark;
};

void build(Asset& a) {
    a.cell = 192;
    a.ppm = 27;
    a.anchor = {96, 160};
    a.dirs = 1;
    a.worldHeight = 230;
    a.lineDepth = 0.3f;
    a.modelHeight = 5.6f;
    a.triBudget = 2600;
    a.meshVoxel = 0.016f;
    a.texSize = 2048;
    a.aoRadius = 0.45f;

    Mats m;
    Material nd = cloth(rgb(0x3d6a35), rgb(0x24462b));
    nd.top = rgb(0x7fa24c);
    nd.topAmt = 0.55f;
    nd.topNoise = 2.5f;
    nd.vary = 0.5f;
    nd.varyScale = 2.f;
    nd.grain = 0.12f;
    nd.grainScale = 40;
    nd.wrap = 0.5f;
    m.needles = a.mat(nd);
    Material bk = leather(rgb(0x5b3d27));
    bk.grain = 0.15f;
    bk.grainScale = 30;
    bk.edge = 0.3f;
    m.bark = a.mat(bk);

    a.bone("root", "", {0, 0, 0});
    a.bone("trunk", "root", {0, 0, 0});
    a.bone("crown", "trunk", {0, 2.4f, 0});
    a.part("trunk", "trunk", {-0.38f, -0.03f, -0.38f}, {0.38f, 5.0f, 0.38f}, [=](v3 p) {
        return D{rcone(p, {0, 0.32f, 0}, {0, 4.9f, 0}, 0.32f, 0.04f), m.bark};
    }, 1);

    const float R[] = {1.62f, 1.38f, 1.12f, 0.85f, 0.56f};
    const float H[] = {1.18f, 1.1f, 1.02f, 0.95f, 0.9f};
    const float Y[] = {2.0f, 2.85f, 3.65f, 4.4f, 5.15f};
    for (int i = 0; i < 5; i++) {
        std::string bone = "tier" + std::to_string(i);
        a.bone(bone, "crown", {0, Y[i] - 2.4f, 0});
        a.part(bone, bone, {-R[i] - 0.05f, -H[i] - 0.04f, -R[i] - 0.05f}, {R[i] + 0.05f, 0.04f, R[i] + 0.05f},
               [=](v3 p) { return D{ccone(p + v3(0, H[i] * 0.5f, 0), H[i] * 0.5f, R[i], 0.025f), m.needles}; }, 1);
        std::string fringe = "fringe" + std::to_string(i);
        a.bone(fringe, bone, {0, 0, 0});
        a.part(fringe, fringe, {-R[i] * 1.15f, -H[i] - 0.2f, -R[i] * 1.15f}, {R[i] * 1.15f, -H[i] + 0.1f, R[i] * 1.15f},
               [=](v3 p) { return D{ccone(p + v3(0, H[i] + 0.05f, 0), 0.1f, R[i] * 1.06f, R[i] * 0.85f), m.needles}; }, 1);
    }

    Clip& c = a.clip("idle", 16, 8, true);
    for (int i = 0; i < 8; i++) {
        float t = i / 8.f;
        Pose p = a.pose();
        Sym s{a, p};
        float w = std::sin(2 * PI * t), w2 = std::sin(2 * PI * t - 0.9f);
        s.r("trunk", 0.6f * std::cos(2 * PI * t), 0, 1.1f * w);
        s.r("crown", 0.8f * std::cos(2 * PI * t - 0.9f), 0, 1.6f * w2);
        c.keys.push_back({t, p});
    }
}
}  // namespace
FORGE_ASSET("tree_pine", build);
