// Shared motifs of the Binder and her carved servants.
#pragma once
#include "kit.h"

namespace grave {
inline float sq(float v) { return v * v; }
inline float kite(v2 q, float w, float h) {
    return (std::fabs(q.x) / w + std::fabs(q.y) / h - 1) * w * h / std::sqrt(w*w + h*h);
}
inline std::string suffix(int s) { return s > 0 ? "_r" : "_l"; }

// Author both sides in positive X, with asymmetric poses and independent joints.
inline Part& side(Asset& a, const std::string& bone, int s, v3 lo, v3 hi, ShapeFn shape) {
    if (s < 0) {
        float x = hi.x;
        hi.x = -lo.x;
        lo.x = -x;
    }
    return a.part(bone + suffix(s), bone + suffix(s), lo, hi, [=](v3 p) {
        p.x *= s;
        return shape(p);
    });
}

inline int banner(Asset& a) {
    Material m = kit::cloth(rgb(0xefefef), rgb(0xbcbcbc));
    m.team = true;
    m.edge = .15f;
    return a.mat(m);
}

// Sculpt a hooked horn or talon through the knuckle.
inline float hook(v3 p, v3 root, v3 knuckle, v3 tip, float r, float mid, float end = .004f) {
    return std::min(rcone(p, root, knuckle, r, mid), rcone(p, knuckle, tip, mid, end));
}
} // namespace grave
