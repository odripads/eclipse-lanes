#include "render.h"

#include <cstdint>
#include <cstring>

// ============================================================================
// Lighting rig (camera space: x right, y up on screen, z into the screen).
// Key: warm, from the upper left (north-west in the world), slightly toward the viewer.
// Fill: cool, low from the front right. Rim: cool-white from behind / upper right.
// ============================================================================
namespace {
const v3 KEY_DIR = normalize(v3(-0.55f, 0.52f, -0.66f));
const v3 KEY_COL = v3(1.00f, 0.90f, 0.74f) * 2.35f;
const v3 FILL_DIR = normalize(v3(0.75f, -0.05f, -0.65f));
const v3 FILL_COL = v3(0.32f, 0.40f, 0.62f) * 0.55f;
const v3 RIM_DIR = normalize(v3(0.55f, 0.55f, 0.62f));
const v3 RIM_COL = v3(0.75f, 0.86f, 1.00f) * 0.9f;
const v3 SKY = v3(0.42f, 0.52f, 0.72f) * 0.62f;
const v3 GROUND = v3(0.30f, 0.30f, 0.20f) * 0.45f;
const v3 ENV_SKY = v3(0.85f, 0.92f, 1.05f) * 1.1f;
const v3 ENV_HORIZON = v3(1.25f, 1.15f, 0.95f) * 1.3f;
const v3 ENV_GROUND = v3(0.16f, 0.14f, 0.12f);

inline float toLin(float c) { return std::pow(std::max(c, 0.f), 2.2f); }
inline v3 toLin(v3 c) { return {toLin(c.x), toLin(c.y), toLin(c.z)}; }
inline float toSrgb(float c) { return std::pow(sat(c), 1.f / 2.2f); }
// Soft shoulder tone curve (keeps saturated midtones, rolls off highlights).
inline float tone(float x) {
    const float w = 2.2f;
    x = std::max(x, 0.f);
    return x * (1.f + x / (w * w)) / (1.f + x);
}

struct Inst {
    const Part* part;
    Xf toLocal;  // camera -> part local
    m3 toLocalR;
    v3 c;        // bounding sphere centre (camera space)
    float r;     // bounding sphere radius
    float R;     // r + blend radius
    int group;
    float k;
};

struct Ctx {
    std::vector<Inst> P;
    v3 up;            // world up in camera space
    bool groundClip;  // cut everything below the ground plane
};

// Scene distance over a candidate list. exact=false gives a safe lower bound for marching.
inline float scene(const Ctx& C, v3 p, const uint16_t* list, int n, bool exact) {
    float dg[8];
    for (int g = 0; g < 8; g++) dg[g] = 1e9f;
    float best = 1e9f;
    for (int i = 0; i < n; i++) {
        const Inst& q = C.P[list[i]];
        float lb = length(p - q.c) - q.r;
        float lim = std::min(dg[q.group], best) + q.k;
        if (lb > lim) continue;
        float d = (!exact && lb > 0.04f) ? lb : q.part->grid.sampleK(q.toLocal(p), exact, q.k);
        float& g = dg[q.group];
        g = (g >= 1e8f) ? d : smin(g, d, q.k);
        best = std::min(best, g);
    }
    if (C.groundClip) best = std::max(best, -dot(p, C.up));
    return best;
}

struct Tile {
    std::vector<uint16_t> nearL, shadowL;
};
}  // namespace

View::View(float el) : elevation(el) {
    float c = std::cos(el * DEG), s = std::sin(el * DEG);
    R = {1, 0, 0};
    U = {0, c, s};
    F = {0, -s, c};
}

float View::facing(int dir, int dirs) const {
    if (dirs == 1) return 180.f;  // props face the camera
    return dir * 360.f / 8.f;     // 0 = north (away from camera), clockwise
}

void renderCell(const Asset& a, const FramePose& fp, int dir, const Clip& clip, Rgba& out, float zoom,
                RenderStats* stats) {
    const int SS = a.ss;
    const int cell = (int)std::lround(a.cell * zoom);
    const int W = cell * SS;
    const float ppm = a.ppm * zoom;
    const float pps = ppm * SS;  // supersampled pixels per metre
    const float ax = a.anchor.x * zoom, ay = a.anchor.y * zoom;
    const float voxel = a.voxel > 0 ? a.voxel : 0.75f / (a.ppm * a.ss);

    View view(a.elevation);
    m3 camM = transpose(m3{view.R, view.U, view.F});  // world -> camera
    m3 world = rotY(view.facing(dir, a.dirs));
    Xf modelToCam{camM * world, v3(0.f)};
    const v3 upCam = camM * v3(0, 1, 0);

    // ---- instance parts
    Ctx C;
    C.up = upCam;
    C.groundClip = a.groundClip;
    for (const Part& p : a.parts) {
        bool hidden = false;
        for (auto& t : clip.hide)
            if (!p.tag.empty() && p.tag == t) hidden = true;
        if (hidden) continue;
        Xf toCam = modelToCam * fp.bones[p.bone];
        Inst q;
        q.part = &p;
        q.toLocal = toCam.inverse();
        q.toLocalR = q.toLocal.r;
        v3 lc = (p.lo + p.hi) * 0.5f;
        q.c = toCam(lc);
        q.r = length(p.hi - p.lo) * 0.5f + voxel;
        q.k = p.k;
        q.R = q.r + p.k;
        q.group = p.group & 7;
        C.P.push_back(q);
    }
    const int NP = (int)C.P.size();

    // ---- tiles
    const int T = 16;
    const int nt = (W + T - 1) / T;
    std::vector<Tile> tiles((size_t)nt * nt);
    auto toCamX = [&](float px) { return (px / SS - ax) / ppm; };
    auto toCamY = [&](float py) { return (ay - py / SS) / ppm; };
    const float aoR = a.aoRadius;
    // shadow rays travel along KEY_DIR; sweep tile rects that way
    float sweep = 0;
    for (auto& q : C.P) sweep = std::max(sweep, std::fabs(q.c.z) + q.r);
    sweep = sweep * 2 + 1.f;
    for (int ty = 0; ty < nt; ty++)
        for (int tx = 0; tx < nt; tx++) {
            Tile& tl = tiles[(size_t)ty * nt + tx];
            float x0 = toCamX(tx * T), x1 = toCamX(std::min(W, (tx + 1) * T));
            float y1 = toCamY(ty * T), y0 = toCamY(std::min(W, (ty + 1) * T));
            float sx0 = std::min(x0, x0 + KEY_DIR.x * sweep), sx1 = std::max(x1, x1 + KEY_DIR.x * sweep);
            float sy0 = std::min(y0, y0 + KEY_DIR.y * sweep), sy1 = std::max(y1, y1 + KEY_DIR.y * sweep);
            for (int i = 0; i < NP; i++) {
                const Inst& q = C.P[i];
                float m = q.R + aoR;
                if (q.c.x + m >= x0 && q.c.x - m <= x1 && q.c.y + m >= y0 && q.c.y - m <= y1)
                    tl.nearL.push_back((uint16_t)i);
                float ms = q.R;
                if (q.c.x + ms >= sx0 && q.c.x - ms <= sx1 && q.c.y + ms >= sy0 && q.c.y - ms <= sy1)
                    tl.shadowL.push_back((uint16_t)i);
            }
        }

    // ---- supersampled buffers
    const size_t NS = (size_t)W * W;
    std::vector<float> col(NS * 3, 0.f), emi(NS * 3, 0.f), depth(NS, 1e9f);
    std::vector<uint8_t> hit(NS, 0);

    const float eps = 0.35f / pps;
    const float lineThr = a.lineDepth;
    RenderStats st;

    std::vector<uint16_t> act;
    act.reserve(NP);
    for (int ty = 0; ty < nt; ty++)
        for (int tx = 0; tx < nt; tx++) {
            const Tile& tl = tiles[(size_t)ty * nt + tx];
            if (tl.nearL.empty()) continue;
            for (int py = ty * T; py < std::min(W, (ty + 1) * T); py++)
                for (int px = tx * T; px < std::min(W, (tx + 1) * T); px++) {
                    st.samples++;
                    float cx = toCamX(px + 0.5f), cy = toCamY(py + 0.5f);
                    act.clear();
                    float tmin = 1e9f, tmax = -1e9f;
                    for (uint16_t i : tl.nearL) {
                        const Inst& q = C.P[i];
                        float dx = cx - q.c.x, dy = cy - q.c.y;
                        float d2 = dx * dx + dy * dy;
                        if (d2 >= q.R * q.R) continue;
                        float hz = std::sqrt(q.R * q.R - d2);
                        tmin = std::min(tmin, q.c.z - hz);
                        tmax = std::max(tmax, q.c.z + hz);
                        act.push_back(i);
                    }
                    if (act.empty()) continue;
                    float t = tmin;
                    bool found = false;
                    for (int it = 0; it < 160; it++) {
                        st.steps++;
                        float d = scene(C, v3(cx, cy, t), act.data(), (int)act.size(), false);
                        if (d < eps) {
                            found = true;
                            break;
                        }
                        t += d;
                        if (t > tmax) break;
                    }
                    if (!found) continue;
                    // refine onto the surface
                    for (int it = 0; it < 3; it++) t += scene(C, v3(cx, cy, t), act.data(), (int)act.size(), true);
                    st.hits++;
                    v3 P(cx, cy, t);
                    const uint16_t* nl = tl.nearL.data();
                    int nn = (int)tl.nearL.size();

                    // normal (tetrahedral gradient) + curvature (Laplacian from a wider tetrahedron)
                    const v3 k0(1, -1, -1), k1(-1, -1, 1), k2(-1, 1, -1), k3(1, 1, 1);
                    float e = voxel * 1.4f;
                    float f0 = scene(C, P + k0 * e, nl, nn, true), f1 = scene(C, P + k1 * e, nl, nn, true);
                    float f2 = scene(C, P + k2 * e, nl, nn, true), f3 = scene(C, P + k3 * e, nl, nn, true);
                    v3 N = normalize(k0 * f0 + k1 * f1 + k2 * f2 + k3 * f3);
                    float E = std::max(voxel * 3.5f, 0.012f);
                    float g0 = scene(C, P + k0 * E, nl, nn, true), g1 = scene(C, P + k1 * E, nl, nn, true);
                    float g2 = scene(C, P + k2 * E, nl, nn, true), g3 = scene(C, P + k3 * E, nl, nn, true);
                    float fc = scene(C, P, nl, nn, true);
                    float lap = (g0 + g1 + g2 + g3 - 4 * fc) / (2 * E * E);  // ~ 2x mean curvature
                    float curv = clampf(lap * E * 2.2f, -1.f, 1.f);            // >0 convex edge, <0 crease

                    // material: nearest part (and blend partner in its smooth group)
                    int best = -1, second = -1;
                    float bd = 1e9f, sd = 1e9f;
                    for (uint16_t i : act) {
                        const Inst& q = C.P[i];
                        if (length(P - q.c) - q.r > bd + q.k) continue;
                        float d = q.part->grid.sample(q.toLocal(P), true);
                        if (d < bd) {
                            if (best >= 0 && C.P[best].group == q.group) {
                                second = best;
                                sd = bd;
                            }
                            bd = d;
                            best = i;
                        } else if (d < sd && best >= 0 && C.P[best].group == q.group) {
                            second = i;
                            sd = d;
                        }
                    }
                    if (best < 0) continue;

                    auto surface = [&](int idx, v3& alb, const Material*& M, v3& lp) {
                        const Inst& q = C.P[idx];
                        lp = q.toLocal(P);
                        D r = q.part->fn(lp);
                        int mi = std::max(0, std::min((int)a.mats.size() - 1, r.m));
                        M = &a.mats[mi];
                        v3 c = M->albedo;
                        v3 c2 = M->albedo2.x < 0 ? M->albedo * 0.72f : M->albedo2;
                        float n1 = fbm(lp * M->varyScale, 3, 7u + mi);
                        c = mix(c, c2, M->vary * smoothstep(-0.35f, 0.45f, n1));
                        if (M->grain > 0) c = c * (1.f + M->grain * gnoise(lp * M->grainScale, 99u + mi));
                        if (M->topAmt > 0) {
                            v3 ln = q.toLocalR * N;
                            float tm = smoothstep(0.25f, 0.65f,
                                                  ln.y + 0.45f * fbm(lp * M->topNoise, 3, 31u + mi));
                            c = mix(c, M->top, M->topAmt * tm);
                        }
                        if (M->team) c = c * a.teamColor * 1.15f;  // team parts are authored grey
                        alb = toLin(sat(c));
                    };
                    v3 alb, lp;
                    const Material* M;
                    surface(best, alb, M, lp);
                    float metal = M->metal, spec = M->spec, gloss = M->gloss, wrap = M->wrap, edge = M->edge;
                    v3 emit = toLin(M->emit) * (M->emitPower * (M->pulse ? fp.glow : 1.f));
                    float glowAmt = M->glow;
                    if (second >= 0 && C.P[best].k > 0) {
                        float k = std::max(C.P[best].k, C.P[second].k);
                        float w = 0.5f - 0.5f * sat((sd - bd) / k);
                        if (w > 0.001f) {
                            v3 alb2, lp2;
                            const Material* M2;
                            surface(second, alb2, M2, lp2);
                            alb = mix(alb, alb2, w);
                            metal = mixf(metal, M2->metal, w);
                            spec = mixf(spec, M2->spec, w);
                            wrap = mixf(wrap, M2->wrap, w);
                            edge = mixf(edge, M2->edge, w);
                            emit = mix(emit, toLin(M2->emit) * (M2->emitPower * (M2->pulse ? fp.glow : 1.f)), w);
                        }
                    }

                    // ambient occlusion
                    float occ = 0, wsum = 0, wt = 1;
                    for (int i = 1; i <= 5; i++) {
                        float hh = aoR * (0.08f + 0.92f * (i / 5.f) * (i / 5.f));
                        float d = scene(C, P + N * hh, nl, nn, true);
                        occ += (hh - std::min(d, hh)) * wt;
                        wsum += hh * wt;
                        wt *= 0.75f;
                    }
                    float ao = sat(1.f - 1.35f * occ / wsum);
                    ao = 0.25f + 0.75f * ao;

                    // soft shadow toward the key light
                    float sh = 1.f;
                    {
                        const uint16_t* sl = tiles[(size_t)ty * nt + tx].shadowL.data();
                        int sn = (int)tiles[(size_t)ty * nt + tx].shadowL.size();
                        v3 o = P + N * (voxel * 2.5f);
                        float tt = voxel * 3.f, ph = 1e9f;
                        for (int i = 0; i < 48 && tt < sweep; i++) {
                            float h = scene(C, o + KEY_DIR * tt, sl, sn, false);
                            if (h < voxel * 0.25f) {
                                sh = 0;
                                break;
                            }
                            float y = h * h / (2.f * ph);
                            float dd = std::sqrt(std::max(h * h - y * y, 0.f));
                            sh = std::min(sh, a.shadowSoft * dd / std::max(0.f, tt - y));
                            ph = h;
                            tt += clampf(h, voxel, 0.25f);
                        }
                        sh = smoothstep(0.f, 1.f, sat(sh));
                    }

                    // ---- shade (linear)
                    const v3 V(0, 0, -1);
                    float ndl = dot(N, KEY_DIR);
                    float dif = sat((ndl + wrap) / (1.f + wrap));
                    dif = mixf(dif, smoothstep(0.18f, 0.62f, dif), 0.4f);  // painterly banding
                    float lit = dif * sh;
                    v3 hemi = mix(GROUND, SKY, 0.5f + 0.5f * dot(N, upCam));
                    float fdl = sat((dot(N, FILL_DIR) + 0.4f) / 1.4f);
                    v3 diffuse = KEY_COL * lit + (hemi + FILL_COL * fdl) * ao;
                    // cool shadows, warm lights: tint the unlit side slightly toward violet
                    diffuse = diffuse * mix(v3(0.92f, 0.94f, 1.08f), v3(1.f), sat(lit * 1.5f));
                    v3 c = alb * diffuse * (1.f - 0.72f * metal);
                    v3 H = normalize(KEY_DIR + V);
                    float sp = std::pow(sat(dot(N, H)), gloss) * spec * (gloss + 2.f) / 8.f * sh;
                    c += KEY_COL * mix(v3(1.f), alb * 1.6f, metal) * sp;
                    if (metal > 0) {
                        v3 Rf = v3(0, 0, 1) - N * (2.f * N.z);
                        float up = dot(Rf, upCam);
                        v3 env = mix(ENV_GROUND, ENV_SKY, smoothstep(-0.25f, 0.3f, up));
                        env += ENV_HORIZON * std::exp(-std::pow((up - 0.05f) / 0.16f, 2.f)) * 0.6f;
                        c += alb * env * metal * (0.35f + 0.65f * ao) * 0.9f;
                    }
                    float fres = std::pow(1.f - sat(-N.z), 3.f);
                    // rim: dimmer on dark materials so silhouettes stay graphic
                    c += RIM_COL * (a.rimStrength * fres * sat(dot(N, RIM_DIR) * 0.6f + 0.4f) * ao * 0.55f *
                                    std::min(1.f, 0.5f + 2.5f * luma(alb)));
                    // painted edge wear and cavity darkening
                    if (curv > 0) c = c * (1.f + edge * curv * 1.6f);
                    else c = c * (1.f + 0.35f * curv);
                    c = c * a.exposure + emit;

                    size_t si = (size_t)py * W + px;
                    hit[si] = 1;
                    depth[si] = t;
                    col[si * 3 + 0] = tone(c.x);
                    col[si * 3 + 1] = tone(c.y);
                    col[si * 3 + 2] = tone(c.z);
                    if (glowAmt > 0) {
                        emi[si * 3 + 0] = emit.x * glowAmt;
                        emi[si * 3 + 1] = emit.y * glowAmt;
                        emi[si * 3 + 2] = emit.z * glowAmt;
                    }
                }
        }

    // ---- inner contour lines: darken samples just behind a nearer surface
    if (a.lineDark > 0) {
        std::vector<float> dark(NS, 0.f);
        int rad = std::max(1, (int)std::lround(SS * 0.55f));
        for (int y = 0; y < W; y++)
            for (int x = 0; x < W; x++) {
                size_t i = (size_t)y * W + x;
                if (!hit[i]) continue;
                float dmin = depth[i];
                for (int oy = -rad; oy <= rad; oy++)
                    for (int ox = -rad; ox <= rad; ox++) {
                        if (ox * ox + oy * oy > rad * rad) continue;
                        int xx = x + ox, yy = y + oy;
                        if (xx < 0 || yy < 0 || xx >= W || yy >= W) continue;
                        size_t j = (size_t)yy * W + xx;
                        if (hit[j]) dmin = std::min(dmin, depth[j]);
                    }
                if (depth[i] - dmin > lineThr) dark[i] = 1.f;
            }
        for (size_t i = 0; i < NS; i++)
            if (dark[i] > 0)
                for (int c = 0; c < 3; c++) col[i * 3 + c] *= (1.f - a.lineDark);
    }

    // ---- downsample (box filter, premultiplied)
    out.resize(cell, cell);
    std::vector<float> A(cell * cell), Cr(cell * cell * 3), Eg(cell * cell * 3);
    for (int y = 0; y < cell; y++)
        for (int x = 0; x < cell; x++) {
            float acc[3] = {0, 0, 0}, e3[3] = {0, 0, 0}, al = 0;
            for (int sy = 0; sy < SS; sy++)
                for (int sx = 0; sx < SS; sx++) {
                    size_t i = (size_t)(y * SS + sy) * W + (x * SS + sx);
                    if (hit[i]) {
                        al += 1;
                        for (int c = 0; c < 3; c++) acc[c] += toLin(col[i * 3 + c]);
                    }
                    for (int c = 0; c < 3; c++) e3[c] += emi[i * 3 + c];
                }
            float inv = 1.f / (SS * SS);
            size_t o = (size_t)y * cell + x;
            A[o] = al * inv;
            for (int c = 0; c < 3; c++) {
                Cr[o * 3 + c] = acc[c] * inv;  // premultiplied linear
                Eg[o * 3 + c] = e3[c] * inv;
            }
        }

    // ---- outline (dilated alpha, composited under the sprite)
    std::vector<float> A2 = A, C2 = Cr;
    if (a.outline > 0) {
        v3 oc = toLin(a.outlineCol);
        for (int y = 0; y < cell; y++)
            for (int x = 0; x < cell; x++) {
                size_t o = (size_t)y * cell + x;
                float dil = 0;
                v3 nc(0.f);
                float nw = 0;
                for (int oy = -1; oy <= 1; oy++)
                    for (int ox = -1; ox <= 1; ox++) {
                        int xx = x + ox, yy = y + oy;
                        if (xx < 0 || yy < 0 || xx >= cell || yy >= cell) continue;
                        size_t j = (size_t)yy * cell + xx;
                        float w = (ox && oy) ? 0.7f : 1.f;
                        dil = std::max(dil, A[j] * w);
                        nc += v3(Cr[j * 3], Cr[j * 3 + 1], Cr[j * 3 + 2]) * w;
                        nw += A[j] * w;
                    }
                float ao_ = dil * a.outline;
                if (ao_ <= 0) continue;
                // outline colour: dark, picking up a little of the neighbouring hue
                v3 avg = nw > 0 ? nc / nw : v3(0.f);
                v3 lc = mix(oc, avg * 0.35f, 0.35f);
                float as = A[o];
                for (int c = 0; c < 3; c++) C2[o * 3 + c] = Cr[o * 3 + c] + lc[c] * ao_ * (1 - as);
                A2[o] = as + ao_ * (1 - as);
            }
    }

    // ---- glow halo (gaussian blur of emission, added as light)
    bool anyGlow = false;
    for (float v : Eg)
        if (v > 0) {
            anyGlow = true;
            break;
        }
    if (anyGlow) {
        float sigma = a.glowRadius * zoom;
        int r = (int)std::ceil(sigma * 2.5f);
        std::vector<float> kern(2 * r + 1);
        float ks = 0;
        for (int i = -r; i <= r; i++) ks += (kern[i + r] = std::exp(-0.5f * i * i / (sigma * sigma)));
        for (float& k : kern) k /= ks;
        std::vector<float> tmp(Eg.size(), 0.f), G(Eg.size(), 0.f);
        for (int y = 0; y < cell; y++)
            for (int x = 0; x < cell; x++)
                for (int c = 0; c < 3; c++) {
                    float s = 0;
                    for (int i = -r; i <= r; i++) {
                        int xx = x + i;
                        if (xx < 0 || xx >= cell) continue;
                        s += Eg[((size_t)y * cell + xx) * 3 + c] * kern[i + r];
                    }
                    tmp[((size_t)y * cell + x) * 3 + c] = s;
                }
        for (int y = 0; y < cell; y++)
            for (int x = 0; x < cell; x++)
                for (int c = 0; c < 3; c++) {
                    float s = 0;
                    for (int i = -r; i <= r; i++) {
                        int yy = y + i;
                        if (yy < 0 || yy >= cell) continue;
                        s += tmp[((size_t)yy * cell + x) * 3 + c] * kern[i + r];
                    }
                    G[((size_t)y * cell + x) * 3 + c] = s;
                }
        for (size_t o = 0; o < (size_t)cell * cell; o++) {
            v3 g(G[o * 3], G[o * 3 + 1], G[o * 3 + 2]);
            float m = maxc(g);
            if (m <= 0) continue;
            float ga = sat(m * 1.2f);
            for (int c = 0; c < 3; c++) C2[o * 3 + c] += g[c];
            A2[o] = A2[o] + (1 - A2[o]) * ga;
        }
    }

    // ---- to straight-alpha sRGB; transparent pixels carry the outline colour (no dark fringes)
    v3 fill = a.outlineCol;
    for (int y = 0; y < cell; y++)
        for (int x = 0; x < cell; x++) {
            size_t o = (size_t)y * cell + x;
            float* d = out.at(x, y);
            float al = sat(A2[o]);
            if (al > 1.f / 512.f) {
                for (int c = 0; c < 3; c++) d[c] = toSrgb(C2[o * 3 + c] / al);
            } else {
                d[0] = fill.x;
                d[1] = fill.y;
                d[2] = fill.z;
                al = 0;
            }
            d[3] = al;
        }
    if (stats) {
        stats->samples += st.samples;
        stats->hits += st.hits;
        stats->steps += st.steps;
    }
}
