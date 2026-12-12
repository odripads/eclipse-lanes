// forge: asset description — materials, bones, SDF parts, animation clips.
#pragma once
#include <functional>
#include <map>
#include <string>
#include <vector>

#include "sdf.h"

// ---------------------------------------------------------------- materials
struct Material {
    std::string name;
    v3 albedo{0.5f};         // base colour, sRGB 0..1 (use rgb(0xRRGGBB))
    v3 albedo2{-1.f};        // low-frequency variation colour (default: darker albedo)
    float varyScale = 5.f;   // variation frequency, cycles per metre (in the part's local space)
    float vary = 0.35f;      // how far toward albedo2 the variation goes
    float grain = 0.05f;     // high-frequency value grain
    float grainScale = 60.f;
    float metal = 0.f;       // 1 = metal: tinted specular + environment reflection
    float spec = 0.12f;      // specular strength
    float gloss = 24.f;      // Blinn-Phong exponent
    float wrap = 0.25f;      // diffuse wrap (soft materials: cloth, skin, foliage)
    v3 emit{0.f};            // emissive colour (sRGB); multiplied by `emitPower`
    float emitPower = 0.f;
    float glow = 0.f;        // how much of the emission bleeds into the soft halo
    bool pulse = false;      // emission follows the clip's glow curve
    float edge = 0.f;        // highlight on convex edges (painted edge wear)
    v3 top{-1.f};            // colour blended onto up-facing surfaces (moss, snow, dust)
    float topAmt = 0.f;
    float topNoise = 6.f;    // frequency of the top mask breakup
    bool team = false;       // team-tinted area (exported as the glTF material "team")
};

// ---------------------------------------------------------------- sparse SDF grid
// Narrow-band brick grid: 8^3-voxel bricks near the surface, coarse corner values elsewhere.
struct Grid {
    static constexpr int B = 8;
    v3 lo, hi;          // grid box (local space)
    v3 innerLo, innerHi;  // tight shape bounds (for outside-the-box distance)
    float h = 0.01f;    // voxel size
    int bx = 0, by = 0, bz = 0;
    std::vector<float> coarse;   // (bx+1)(by+1)(bz+1)
    std::vector<int> brick;      // bx*by*bz, -1 = no fine data
    std::vector<float> fine;     // 9^3 per allocated brick
    bool baked = false;
    // exact=false returns a lower bound far from the surface (safe for sphere tracing);
    // exact=true returns the interpolated distance (for AO and normals).
    float sample(v3 p, bool exact = false) const;
    // For smooth blends: outside the grid box only a lower bound is known, which can be far below the
    // true distance (e.g. just above a wide part's top face). Two such values smooth-blended with
    // radius k dip below zero and grow phantom sheets, so outside the box report at least k.
    float sampleK(v3 p, bool exact, float k) const {
        float d = sample(p, exact);
        if (k > 0) {
            v3 q = (p - lo) / h;
            if (q.x < 0 || q.y < 0 || q.z < 0 || q.x >= bx * B || q.y >= by * B || q.z >= bz * B) d = std::max(d, k);
        }
        return d;
    }
};

// ---------------------------------------------------------------- skeleton & parts
struct Bone {
    std::string name;
    int parent = -1;
    v3 offset;            // rest translation in the parent's frame
    v3 rest;              // rest rotation (euler degrees)
    // secondary motion (cloth, hair, tails): spring-driven tip
    bool dyn = false;
    v3 tip{0, -0.3f, 0};  // tip point in bone space for the spring
    float stiff = 90.f;   // spring stiffness (1/s^2)
    float damp = 9.f;     // damping (1/s)
    float grav = 3.f;     // gravity pull (m/s^2)
    float drag = 2.f;     // air drag against the clip's travel velocity
    float maxAngle = 70.f;  // clamp of the deviation from the animated pose (degrees)
};

using ShapeFn = std::function<D(v3)>;

struct Part {
    std::string name;
    int bone = 0;
    int group = 0;        // parts blend smoothly within a group; groups hard-union
    float k = 0.f;        // smooth blend radius with earlier parts of the same group
    ShapeFn fn;
    v3 lo, hi;            // local bounds (must contain the shape)
    std::string tag;      // optional; clips can hide tags
    float voxel = 0.f;    // optional voxel size override
    bool team = false;    // team-tinted chunk (whole part), exported with the glTF material "team"
    Grid grid;
};

// ---------------------------------------------------------------- animation
struct Pose {
    std::vector<v3> rot;  // euler degrees per bone, added to the rest rotation
    std::vector<v3> pos;  // translation offsets per bone (parent frame)
    float glow = 1.f;     // emissive multiplier (pulsing materials)
};

struct Key {
    float t;              // normalised time 0..1 (once clips: 1 = last frame)
    Pose pose;
    float ease = 0.f;     // 0 = smooth spline through the key, 1 = come to rest at the key
    float accel = 1.f;    // timing exponent into the NEXT key (>1 = accelerate, <1 = decelerate)
};

struct Asset;
struct Clip {
    std::string name;
    int frames = 8;
    float fps = 10;
    bool loop = true;
    int release = -1;     // frame index within the clip where the hit / projectile happens
    std::vector<Key> keys;
    std::function<void(float t, Pose&)> fx;  // procedural layer applied after interpolation
    std::vector<std::string> hide;           // part tags hidden in this clip
    v3 travel{0.f};       // model-space velocity for cloth drag (running forward = +Z)
    float preroll = 1.0f; // seconds of settling for once-clips' secondary motion
};

// One rendered frame's skeleton.
struct FramePose {
    std::vector<Xf> bones;  // model-space bone transforms
    float glow = 1.f;
};

struct Asset {
    std::string name;
    // atlas / camera
    int cell = 128;
    float ppm = 60.f;         // output pixels per metre
    v2 anchor{64, 100};       // ground point inside the cell
    int dirs = 5;
    int cols = 0;             // 0 = choose automatically
    float worldHeight = 80.f; // in-game height of the standing sprite (sets the manifest scale)
    float elevation = 50.f;   // camera elevation (degrees above the horizon)
    int ss = 3;               // supersampling factor
    // look
    float outline = 0.9f;     // outer outline opacity
    v3 outlineCol = rgb(0x0e0d14);
    float lineDepth = 0.08f;  // inner contour depth threshold (metres)
    float lineDark = 0.45f;   // inner contour darkening
    float aoRadius = 0.18f;   // metres
    float shadowSoft = 12.f;
    float glowRadius = 4.f;   // halo blur sigma in output pixels
    float voxel = 0.f;        // 0 = derived from ppm and ss
    float rimStrength = 1.f;
    float exposure = 1.f;
    bool groundClip = true;   // nothing renders below the ground plane (y < 0)
    v3 teamColor = rgb(0x2f55b8);  // default tint of team materials (sprites, glTF baseColorFactor)
    // 3D export
    int triBudget = 7000;     // total triangles for the glTF mesh
    int texSize = 1024;       // baked texture size
    float meshVoxel = 0.006f; // surface extraction resolution (metres)
    float meshErr = 0.12f;    // first simplification error bound, in voxels; lower keeps more detail for the budget
    float sampleRate = 30.f;  // glTF animation sampling (Hz)
    float modelHeight = 0.f;  // >0: the glTF is uniformly scaled so the rest-pose mesh top sits at this height (m)

    std::vector<Material> mats;
    std::vector<Bone> bones;
    std::vector<Part> parts;
    std::vector<Clip> clips;
    // Driven bones / constraints applied to every sampled pose (after the clip's fx).
    std::function<void(Pose&)> rig;

    // ---- authoring API
    int mat(const Material& m) {
        mats.push_back(m);
        return (int)mats.size() - 1;
    }
    int bone(const std::string& name, const std::string& parent, v3 offset, v3 rest = {});
    int boneIndex(const std::string& name) const;
    Bone& B(const std::string& name) { return bones[boneIndex(name)]; }
    Part& part(const std::string& name, const std::string& bone, v3 lo, v3 hi, ShapeFn fn, int group = 0, float k = 0);
    Pose pose() const;  // rest pose (all zero)
    Clip& clip(const std::string& name, int frames, float fps, bool loop, int release = -1);
};

// Pose helpers: set rotation / translation by bone name.
struct PoseEd {
    const Asset& a;
    Pose& p;
    PoseEd& r(const std::string& b, float x, float y = 0, float z = 0) {
        p.rot[a.boneIndex(b)] = {x, y, z};
        return *this;
    }
    PoseEd& radd(const std::string& b, float x, float y = 0, float z = 0) {
        p.rot[a.boneIndex(b)] += v3(x, y, z);
        return *this;
    }
    PoseEd& t(const std::string& b, float x, float y = 0, float z = 0) {
        p.pos[a.boneIndex(b)] = {x, y, z};
        return *this;
    }
};

// Evaluate (and simulate secondary motion for) every frame of a clip.
std::vector<FramePose> evalClip(const Asset& a, const Clip& c);
// Same, sampled `n` times over the clip (loop: t = i/n, n+1 samples ending on the first pose;
// once: t = i/(n-1)).
std::vector<FramePose> evalClipN(const Asset& a, const Clip& c, int n);
// Clip duration in seconds (loop: frames/fps, once: (frames-1)/fps).
inline float clipDuration(const Clip& c) { return (c.loop ? c.frames : std::max(1, c.frames - 1)) / c.fps; }
// Interpolated pose (no dynamics) at normalised time t.
Pose samplePose(const Asset& a, const Clip& c, float t);
// Bake all part grids (multithreaded).
void bakeGrids(Asset& a, int threads);

// ---------------------------------------------------------------- registry
using BuildFn = void (*)(Asset&);
struct AssetReg {
    const char* name;
    BuildFn fn;
};
std::vector<AssetReg>& registry();
struct Registrar {
    Registrar(const char* n, BuildFn f) { registry().push_back({n, f}); }
};
#define FORGE_ASSET(name, fn) static Registrar reg_##fn(name, fn)
