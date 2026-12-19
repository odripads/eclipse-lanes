// Shared modelling kit: material presets, a humanoid skeleton, pose helpers.
#pragma once
#include "model.h"

namespace kit {

// ------------------------------------------------------------------ materials
inline Material metal(v3 c, float gloss = 40, float spec = 0.8f, float edge = 0.55f) {
    Material m;
    m.albedo = c;
    m.metal = 1;
    m.gloss = gloss;
    m.spec = spec;
    m.edge = edge;
    m.vary = 0.18f;
    m.varyScale = 7;
    m.grain = 0.03f;
    m.wrap = 0.1f;
    return m;
}
inline Material cloth(v3 c, v3 c2 = v3(-1.f)) {
    Material m;
    m.albedo = c;
    m.albedo2 = c2;
    m.wrap = 0.45f;
    m.spec = 0.04f;
    m.gloss = 6;
    m.vary = 0.4f;
    m.varyScale = 6;
    m.grain = 0.05f;
    m.grainScale = 90;
    return m;
}
inline Material leather(v3 c) {
    Material m;
    m.albedo = c;
    m.wrap = 0.3f;
    m.spec = 0.18f;
    m.gloss = 14;
    m.vary = 0.35f;
    m.grain = 0.06f;
    m.edge = 0.25f;
    return m;
}
inline Material skin(v3 c, v3 c2 = v3(-1.f)) {
    Material m;
    m.albedo = c;
    m.albedo2 = c2;
    m.wrap = 0.5f;
    m.spec = 0.12f;
    m.gloss = 12;
    m.vary = 0.35f;
    m.varyScale = 5;
    m.grain = 0.03f;
    return m;
}
inline Material stone(v3 c, v3 c2 = v3(-1.f)) {
    Material m;
    m.albedo = c;
    m.albedo2 = c2;
    m.wrap = 0.15f;
    m.spec = 0.06f;
    m.gloss = 10;
    m.vary = 0.5f;
    m.varyScale = 3.5f;
    m.grain = 0.09f;
    m.grainScale = 45;
    m.edge = 0.45f;
    return m;
}
inline Material glow(v3 c, float power = 1.5f, float halo = 0.8f, bool pulse = true) {
    Material m;
    m.albedo = c;
    m.emit = c;
    m.emitPower = power;
    m.glow = halo;
    m.pulse = pulse;
    m.spec = 0.5f;
    m.gloss = 60;
    m.vary = 0.15f;
    m.grain = 0;
    return m;
}
inline Material flat(v3 c) {  // near-black slits, eye holes
    Material m;
    m.albedo = c;
    m.spec = 0;
    m.vary = 0;
    m.grain = 0;
    m.wrap = 0;
    return m;
}

// ------------------------------------------------------------------ humanoid skeleton
// Bones: root, pelvis, spine, chest, neck, head, clav_[lr], arm_[lr], fore_[lr], hand_[lr],
//        thigh_[lr], shin_[lr], foot_[lr]. Limbs hang along -Y; joints sit at bone origins.
struct Body {
    float hip = 0.96f;        // pelvis height
    float spine = 0.13f;      // pelvis -> spine
    float chest = 0.20f;      // spine -> chest
    float neck = 0.25f;       // chest -> neck
    float head = 0.09f;       // neck -> head
    float clavX = 0.08f, clavY = 0.19f;  // chest -> clavicle
    float shoulder = 0.15f;   // clavicle -> shoulder joint (outward)
    float upper = 0.29f, fore = 0.27f, hand = 0.0f;  // arm segment lengths (hand bone at wrist)
    float hipX = 0.11f, hipY = -0.05f;
    float thigh = 0.42f, shin = 0.42f;
    float armOut = 8.f;       // rest A-pose angle of the arms (degrees)
};

inline void humanoid(Asset& a, const Body& b) {
    a.bone("root", "", {0, 0, 0});
    a.bone("pelvis", "root", {0, b.hip, 0});
    a.bone("spine", "pelvis", {0, b.spine, 0});
    a.bone("chest", "spine", {0, b.chest, 0});
    a.bone("neck", "chest", {0, b.neck, 0});
    a.bone("head", "neck", {0, b.head, 0});
    for (int s = -1; s <= 1; s += 2) {
        std::string x = s > 0 ? "_r" : "_l";
        a.bone("clav" + x, "chest", {s * b.clavX, b.clavY, 0});
        a.bone("arm" + x, "clav" + x, {s * b.shoulder, 0, 0}, {0, 0, s * b.armOut});
        a.bone("fore" + x, "arm" + x, {0, -b.upper, 0});
        a.bone("hand" + x, "fore" + x, {0, -b.fore, 0});
        a.bone("thigh" + x, "pelvis", {s * b.hipX, b.hipY, 0});
        a.bone("shin" + x, "thigh" + x, {0, -b.thigh, 0});
        a.bone("foot" + x, "shin" + x, {0, -b.shin, 0});
    }
}

// Symmetric pose editing: side +1 = right, -1 = left. Mirrors the yaw and roll channels.
struct Sym {
    const Asset& a;
    Pose& p;
    Sym& r(const std::string& b, float x, float y = 0, float z = 0) {
        p.rot[a.boneIndex(b)] = {x, y, z};
        return *this;
    }
    Sym& t(const std::string& b, float x, float y = 0, float z = 0) {
        p.pos[a.boneIndex(b)] = {x, y, z};
        return *this;
    }
    // side-mirrored rotation: give values for the RIGHT side
    Sym& rs(const std::string& base, int side, float x, float y = 0, float z = 0) {
        std::string n = base + (side > 0 ? "_r" : "_l");
        p.rot[a.boneIndex(n)] = {x, y * side, z * side};
        return *this;
    }
    Sym& both(const std::string& base, float x, float y = 0, float z = 0) {
        rs(base, 1, x, y, z);
        rs(base, -1, x, y, z);
        return *this;
    }
};

// Mirror a pose left <-> right (swap _l/_r bones, negate yaw/roll and x offsets).
inline Pose mirror(const Asset& a, const Pose& p) {
    Pose o = p;
    for (size_t i = 0; i < a.bones.size(); i++) {
        const std::string& n = a.bones[i].name;
        size_t j = i;
        if (n.size() > 2 && (n.compare(n.size() - 2, 2, "_l") == 0 || n.compare(n.size() - 2, 2, "_r") == 0)) {
            std::string m = n.substr(0, n.size() - 2) + (n[n.size() - 1] == 'l' ? "_r" : "_l");
            for (size_t k = 0; k < a.bones.size(); k++)
                if (a.bones[k].name == m) j = k;
        }
        o.rot[i] = {p.rot[j].x, -p.rot[j].y, -p.rot[j].z};
        o.pos[i] = {-p.pos[j].x, p.pos[j].y, p.pos[j].z};
    }
    return o;
}
inline Pose lerp(const Pose& a, const Pose& b, float t) {
    Pose o = a;
    for (size_t i = 0; i < a.rot.size(); i++) {
        o.rot[i] = mix(a.rot[i], b.rot[i], t);
        o.pos[i] = mix(a.pos[i], b.pos[i], t);
    }
    o.glow = mixf(a.glow, b.glow, t);
    return o;
}

// Euler angles (degrees) of a rotation matrix, matching euler() = rotY * rotX * rotZ.
inline v3 toEuler(const m3& M) {
    float x = std::asin(clampf(-M.c2.y, -1.f, 1.f));
    float z = std::atan2(M.c0.y, M.c1.y);
    float y = std::atan2(M.c2.x, M.c2.z);
    return v3(x, y, z) / DEG;
}
// Model-space transform of a bone in a pose (no secondary motion).
inline Xf fk(const Asset& a, const Pose& p, int b) {
    const Bone& B = a.bones[b];
    Xf local{euler(B.rest + p.rot[b]), B.offset + p.pos[b]};
    return B.parent >= 0 ? fk(a, p, B.parent) * local : local;
}
inline v3 jointPos(const Asset& a, const Pose& p, const std::string& b) { return fk(a, p, a.boneIndex(b)).t; }
// Two-bone IK: rotate `upper` and `lower` so the joint of `end` lands on `target` (model space).
// bend = +1 bends forward at the middle joint like a knee, -1 backward like an elbow.
// `hint` (model space) is the hinge axis to aim for (default: the character's right).
inline void ik(const Asset& a, Pose& p, const std::string& upper, const std::string& lower, const std::string& end,
               v3 target, int bend, v3 hint = {1, 0, 0}) {
    int iu = a.boneIndex(upper), il = a.boneIndex(lower), ie = a.boneIndex(end);
    const Bone& U = a.bones[iu];
    Xf parentW = U.parent >= 0 ? fk(a, p, U.parent) : Xf{};
    v3 t = parentW.inverse()(target) - (U.offset + p.pos[iu]);
    v3 h = transpose(parentW.r) * hint;
    float L1 = length(a.bones[il].offset), L2 = length(a.bones[ie].offset);
    float d = clampf(length(t), std::fabs(L1 - L2) + 1e-3f, L1 + L2 - 1e-4f);
    v3 th = normalize(t);
    v3 n = normalize(h - th * dot(h, th));
    v3 fwd = cross(th, n);
    float alpha = std::acos(clampf((L1 * L1 + d * d - L2 * L2) / (2 * L1 * d), -1.f, 1.f));
    v3 u = th * std::cos(alpha) + fwd * (std::sin(alpha) * bend);
    m3 R{n, -u, cross(n, -u)};
    p.rot[iu] = toEuler(R) - U.rest;
    float inner = std::acos(clampf((L1 * L1 + L2 * L2 - d * d) / (2 * L1 * L2), -1.f, 1.f));
    p.rot[il] = v3(bend * (180.f - inner / DEG), 0, 0) - a.bones[il].rest;
}
// Give a bone a model-space orientation.
inline void orient(const Asset& a, Pose& p, const std::string& bone, const m3& worldR) {
    int ib = a.boneIndex(bone);
    const Bone& B = a.bones[ib];
    m3 parentR = B.parent >= 0 ? fk(a, p, B.parent).r : m3{};
    p.rot[ib] = toEuler(transpose(parentR) * worldR) - B.rest;
}
// Plant a humanoid foot: ankle at `ankle` (model space), foot yaw / pitch in degrees (pitch>0 = toe down).
inline void foot(const Asset& a, Pose& p, int side, v3 ankle, float yaw = 0, float pitch = 0, float kneeOut = 0) {
    std::string s = side > 0 ? "_r" : "_l";
    ik(a, p, "thigh" + s, "shin" + s, "foot" + s, ankle, +1, rotY(yaw + side * kneeOut) * v3(1, 0, 0));
    orient(a, p, "foot" + s, rotY(yaw) * rotX(pitch));
}

// Distance to a rounded 2D outline extruded and bent around Y (shields, plates).
inline float shell(float d2, float pz, float th) { return extrude(d2, pz, th); }

}  // namespace kit
