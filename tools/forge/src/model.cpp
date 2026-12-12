#include "model.h"

#include <atomic>
#include <cstdio>
#include <cstdlib>
#include <thread>

#include "parallel.h"

std::vector<AssetReg>& registry() {
    static std::vector<AssetReg> r;
    return r;
}

// ---------------------------------------------------------------- authoring API
int Asset::bone(const std::string& name, const std::string& parent, v3 offset, v3 rest) {
    Bone b;
    b.name = name;
    b.parent = parent.empty() ? -1 : boneIndex(parent);
    b.offset = offset;
    b.rest = rest;
    bones.push_back(b);
    return (int)bones.size() - 1;
}

int Asset::boneIndex(const std::string& name) const {
    for (size_t i = 0; i < bones.size(); i++)
        if (bones[i].name == name) return (int)i;
    fprintf(stderr, "forge: %s: unknown bone '%s'\n", this->name.c_str(), name.c_str());
    exit(1);
}

Part& Asset::part(const std::string& name, const std::string& bone, v3 lo, v3 hi, ShapeFn fn, int group, float k) {
    Part p;
    p.name = name;
    p.bone = boneIndex(bone);
    p.lo = lo;
    p.hi = hi;
    p.fn = std::move(fn);
    p.group = group;
    p.k = k;
    parts.push_back(std::move(p));
    return parts.back();
}

Pose Asset::pose() const {
    Pose p;
    p.rot.assign(bones.size(), v3(0.f));
    p.pos.assign(bones.size(), v3(0.f));
    return p;
}

Clip& Asset::clip(const std::string& name, int frames, float fps, bool loop, int release) {
    Clip c;
    c.name = name;
    c.frames = frames;
    c.fps = fps;
    c.loop = loop;
    c.release = release;
    clips.push_back(c);
    return clips.back();
}

// ---------------------------------------------------------------- pose interpolation
namespace {
inline float hermite(float p0, float p1, float p2, float p3, float t0, float t1, float t2, float t3, float e1, float e2,
                     float u) {
    float seg = t2 - t1;
    float m1 = (t2 - t0) > 1e-6f ? (p2 - p0) / (t2 - t0) * seg * (1 - e1) : 0;
    float m2 = (t3 - t1) > 1e-6f ? (p3 - p1) / (t3 - t1) * seg * (1 - e2) : 0;
    float u2 = u * u, u3 = u2 * u;
    return (2 * u3 - 3 * u2 + 1) * p1 + (u3 - 2 * u2 + u) * m1 + (-2 * u3 + 3 * u2) * p2 + (u3 - u2) * m2;
}
}  // namespace

Pose samplePose(const Asset& a, const Clip& c, float t) {
    Pose out = a.pose();
    const auto& K = c.keys;
    int n = (int)K.size();
    if (n == 0) {
    } else if (n == 1) {
        out = K[0].pose;
    } else {
        int i1, i2, i0, i3;
        float t0, t1, t2, t3;
        if (c.loop) {
            t = t - std::floor(t);
            // find last key with K.t <= t (keys sorted)
            int i = n - 1;
            for (int j = 0; j < n; j++)
                if (K[j].t <= t) i = j;
            if (t < K[0].t) i = n - 1;
            i1 = i;
            i2 = (i + 1) % n;
            i0 = (i - 1 + n) % n;
            i3 = (i + 2) % n;
            t1 = K[i1].t;
            if (t < t1) t1 -= 1.f;  // wrapped segment
            t2 = K[i2].t;
            if (t2 <= t1) t2 += 1.f;
            while (t2 <= t1) t2 += 1.f;
            t0 = K[i0].t;
            while (t0 >= t1) t0 -= 1.f;
            t3 = K[i3].t;
            while (t3 <= t2) t3 += 1.f;
            if (t < t1) t += 1.f;
        } else {
            t = clampf(t, K[0].t, K[n - 1].t);
            int i = 0;
            for (int j = 0; j < n - 1; j++)
                if (K[j].t <= t) i = j;
            i1 = i;
            i2 = std::min(i + 1, n - 1);
            i0 = std::max(i - 1, 0);
            i3 = std::min(i + 2, n - 1);
            t1 = K[i1].t;
            t2 = K[i2].t;
            t0 = (i0 == i1) ? t1 - (t2 - t1) : K[i0].t;
            t3 = (i3 == i2) ? t2 + (t2 - t1) : K[i3].t;
        }
        float u = (t2 - t1) > 1e-6f ? sat((t - t1) / (t2 - t1)) : 0.f;
        if (K[i1].accel != 1.f) u = std::pow(u, K[i1].accel);
        float e1 = K[i1].ease, e2 = K[i2].ease;
        const Pose &P0 = K[i0].pose, &P1 = K[i1].pose, &P2 = K[i2].pose, &P3 = K[i3].pose;
        for (size_t b = 0; b < a.bones.size(); b++)
            for (int ch = 0; ch < 3; ch++) {
                out.rot[b][ch] = hermite(P0.rot[b][ch], P1.rot[b][ch], P2.rot[b][ch], P3.rot[b][ch], t0, t1, t2, t3, e1,
                                         e2, u);
                out.pos[b][ch] = hermite(P0.pos[b][ch], P1.pos[b][ch], P2.pos[b][ch], P3.pos[b][ch], t0, t1, t2, t3, e1,
                                         e2, u);
            }
        out.glow = mixf(P1.glow, P2.glow, u);
    }
    if (c.fx) c.fx(t - std::floor(t) + (t >= 1.f && !c.loop ? 1.f : 0.f), out);
    if (a.rig) a.rig(out);
    return out;
}

// ---------------------------------------------------------------- forward kinematics + secondary motion
namespace {
struct DynState {
    v3 x, v;
    bool init = false;
};

void solve(const Asset& a, const Pose& P, std::vector<Xf>& W, std::vector<DynState>* dyn, float dt, v3 travel) {
    size_t nb = a.bones.size();
    W.resize(nb);
    for (size_t i = 0; i < nb; i++) {
        const Bone& b = a.bones[i];
        Xf local{euler(b.rest + P.rot[i]), b.offset + P.pos[i]};
        Xf w = b.parent >= 0 ? W[b.parent] * local : local;
        if (b.dyn && dyn) {
            DynState& s = (*dyn)[i];
            v3 target = w(b.tip);
            v3 origin = w.t;
            float len = length(b.tip);
            if (!s.init) {
                s.x = target;
                s.v = v3(0.f);
                s.init = true;
            }
            v3 xp = s.x;
            if (dt > 0) {
                v3 acc = (target - s.x) * b.stiff - s.v * b.damp + v3(0, -b.grav, 0) + (-travel - s.v) * b.drag;
                s.v += acc * dt;
                xp = s.x + s.v * dt;
            }
            // keep the bone length and clamp the deviation from the animated direction
            v3 dir = normalize(xp - origin);
            v3 tdir = normalize(target - origin);
            float ang = std::acos(clampf(dot(dir, tdir), -1.f, 1.f));
            float maxA = b.maxAngle * DEG;
            if (ang > maxA) {
                v3 ax = cross(tdir, dir);
                if (length(ax) > 1e-6f) dir = axisAngle(normalize(ax), maxA) * tdir;
            }
            v3 nx = origin + dir * len;
            // cloth and plumes rest on the ground instead of passing through it (a body lying down)
            const float floorY = 0.03f;
            if (nx.y < floorY && origin.y > floorY) {
                float h = origin.y - floorY;
                v3 flat = v3(nx.x - origin.x, 0.f, nx.z - origin.z);
                float fl = length(flat);
                float run = std::sqrt(std::max(0.f, len * len - h * h));
                nx = fl > 1e-5f ? origin + flat * (run / fl) + v3(0, -h, 0) : origin + v3(0, -h, 0);
                dir = normalize(nx - origin);
            }
            if (dt > 0) s.v = (nx - s.x) / dt;
            s.x = nx;
            w = Xf{arc(tdir, dir) * w.r, w.t};
        }
        W[i] = w;
    }
}
}  // namespace

std::vector<FramePose> evalClipN(const Asset& a, const Clip& c, int n) {
    // secondary motion integrates at >= 8 substeps per sprite frame regardless of the sample rate
    float dur = clipDuration(c);
    int samples = c.loop ? n + 1 : n;
    std::vector<FramePose> out(samples);
    std::vector<DynState> dyn(a.bones.size());
    int intervals = c.loop ? n : std::max(1, n - 1);
    int S = std::max(2, (int)std::ceil(8.f * c.fps * dur / intervals));
    float dt = dur / (intervals * S);
    std::vector<Xf> W;
    auto timeOf = [&](int i) -> float { return c.loop ? (float)i / n : (n > 1 ? (float)i / (n - 1) : 0.f); };
    if (c.loop) {
        for (int cycle = 0; cycle < 3; cycle++)
            for (int i = 0; i < n; i++)
                for (int s = 0; s < S; s++) {
                    float t = (i + (float)s / S) / n;
                    Pose P = samplePose(a, c, t);
                    solve(a, P, W, &dyn, dt, c.travel);
                    if (cycle == 2 && s == 0) out[i] = {W, P.glow};
                }
        out[n] = out[0];
    } else {
        Pose P0 = samplePose(a, c, 0.f);
        int pre = (int)(c.preroll / dt);
        for (int s = 0; s < pre; s++) solve(a, P0, W, &dyn, dt, v3(0.f));
        for (int i = 0; i < n; i++) {
            float tPrev = i > 0 ? timeOf(i - 1) : 0.f, tCur = timeOf(i);
            for (int s = 1; s <= S; s++) {
                float t = (i == 0) ? 0.f : mixf(tPrev, tCur, (float)s / S);
                Pose P = samplePose(a, c, t);
                solve(a, P, W, &dyn, dt, c.travel);
                if (s == S) out[i] = {W, P.glow};
            }
        }
    }
    return out;
}

std::vector<FramePose> evalClip(const Asset& a, const Clip& c) {
    auto v = evalClipN(a, c, c.loop ? c.frames : c.frames);
    v.resize(c.frames);
    return v;
}

// ---------------------------------------------------------------- grids
float Grid::sample(v3 p, bool exact) const {
    v3 q = (p - lo) / h;
    const int nx = bx * B, ny = by * B, nz = bz * B;
    if (q.x < 0 || q.y < 0 || q.z < 0 || q.x >= nx || q.y >= ny || q.z >= nz) {
        v3 c = vmin(vmax(p, innerLo), innerHi);
        float d = length(p - c);
        return std::max(d, h);
    }
    int ix = (int)q.x, iy = (int)q.y, iz = (int)q.z;
    int cx = ix / B, cy = iy / B, cz = iz / B;
    int bi = brick[(cz * by + cy) * bx + cx];
    if (bi >= 0) {
        const float* f = &fine[(size_t)bi * 729];
        float fx = q.x - cx * B, fy = q.y - cy * B, fz = q.z - cz * B;
        int x0 = std::min((int)fx, B - 1), y0 = std::min((int)fy, B - 1), z0 = std::min((int)fz, B - 1);
        float tx = fx - x0, ty = fy - y0, tz = fz - z0;
        const float* c = f + (z0 * 9 + y0) * 9 + x0;
        float c00 = mixf(c[0], c[1], tx), c10 = mixf(c[9], c[10], tx);
        float c01 = mixf(c[81], c[82], tx), c11 = mixf(c[90], c[91], tx);
        return mixf(mixf(c00, c10, ty), mixf(c01, c11, ty), tz);
    }
    float gx = q.x / B, gy = q.y / B, gz = q.z / B;
    int x0 = std::min((int)gx, bx - 1), y0 = std::min((int)gy, by - 1), z0 = std::min((int)gz, bz - 1);
    float tx = gx - x0, ty = gy - y0, tz = gz - z0;
    int sx = 1, sy = bx + 1, sz = (bx + 1) * (by + 1);
    const float* c = &coarse[(size_t)z0 * sz + y0 * sy + x0];
    float c00 = mixf(c[0], c[sx], tx), c10 = mixf(c[sy], c[sy + sx], tx);
    float c01 = mixf(c[sz], c[sz + sx], tx), c11 = mixf(c[sz + sy], c[sz + sy + sx], tx);
    float v = mixf(mixf(c00, c10, ty), mixf(c01, c11, ty), tz);
    if (exact) return v;
    float diag = B * h * 1.7320508f;
    return v > 0 ? std::max(v - diag, h) : v + diag;
}

void bakeGrids(Asset& a, int threads) {
    float baseVoxel = a.voxel > 0 ? a.voxel : 0.75f / (a.ppm * a.ss);
    for (Part& p : a.parts) {
        Grid& g = p.grid;
        g.h = p.voxel > 0 ? p.voxel : baseVoxel;
        float pad = 3 * g.h;
        g.innerLo = p.lo;
        g.innerHi = p.hi;
        g.lo = p.lo - v3(pad);
        v3 ext = (p.hi + v3(pad)) - g.lo;
        float bs = Grid::B * g.h;
        g.bx = std::max(1, (int)std::ceil(ext.x / bs));
        g.by = std::max(1, (int)std::ceil(ext.y / bs));
        g.bz = std::max(1, (int)std::ceil(ext.z / bs));
        g.hi = g.lo + v3(g.bx * bs, g.by * bs, g.bz * bs);
        int cx = g.bx + 1, cy = g.by + 1, cz = g.bz + 1;
        g.coarse.assign((size_t)cx * cy * cz, 0.f);
        const ShapeFn& fn = p.fn;
        parallelFor(cz, threads, [&](int k) {
            for (int j = 0; j < cy; j++)
                for (int i = 0; i < cx; i++)
                    g.coarse[((size_t)k * cy + j) * cx + i] = fn(g.lo + v3(i * bs, j * bs, k * bs)).d;
        });
        // allocate bricks near the surface
        g.brick.assign((size_t)g.bx * g.by * g.bz, -1);
        float diag = bs * 1.7320508f;
        float band = 3 * g.h;
        int count = 0;
        std::vector<int> todo;
        for (int k = 0; k < g.bz; k++)
            for (int j = 0; j < g.by; j++)
                for (int i = 0; i < g.bx; i++) {
                    // a brick crossed by the surface has every corner within one diagonal of it
                    float m = 0;
                    for (int c = 0; c < 8; c++) {
                        int ii = i + (c & 1), jj = j + ((c >> 1) & 1), kk = k + ((c >> 2) & 1);
                        m = std::max(m, std::fabs(g.coarse[((size_t)kk * cy + jj) * cx + ii]));
                    }
                    if (m <= diag * 1.1f + band) {
                        int idx = (k * g.by + j) * g.bx + i;
                        g.brick[idx] = count++;
                        todo.push_back(idx);
                    }
                }
        g.fine.assign((size_t)count * 729, 0.f);
        parallelFor((int)todo.size(), threads, [&](int n) {
            int idx = todo[n];
            int i = idx % g.bx, j = (idx / g.bx) % g.by, k = idx / (g.bx * g.by);
            float* f = &g.fine[(size_t)g.brick[idx] * 729];
            v3 o = g.lo + v3(i * bs, j * bs, k * bs);
            for (int z = 0; z < 9; z++)
                for (int y = 0; y < 9; y++)
                    for (int x = 0; x < 9; x++) f[(z * 9 + y) * 9 + x] = fn(o + v3(x * g.h, y * g.h, z * g.h)).d;
        });
        g.baked = true;
        // bounds check: the shape must stay inside the declared bounds or it gets clipped
        float minFace = 1e9f;
        v3 bl = p.lo, bh = p.hi, e = bh - bl;
        float step = 3 * g.h;
        for (int axis = 0; axis < 3; axis++) {
            int u = (axis + 1) % 3, w = (axis + 2) % 3;
            int nu = std::max(2, (int)(e[u] / step) + 1), nw = std::max(2, (int)(e[w] / step) + 1);
            for (int side = 0; side < 2; side++)
                for (int iu = 0; iu < nu; iu++)
                    for (int iw = 0; iw < nw; iw++) {
                        v3 q = bl;
                        q[axis] = side ? bh[axis] : bl[axis];
                        q[u] = bl[u] + e[u] * iu / (nu - 1);
                        q[w] = bl[w] + e[w] * iw / (nw - 1);
                        minFace = std::min(minFace, fn(q).d);
                    }
        }
        if (minFace < -g.h)
            fprintf(stderr, "forge: %s: part '%s' pokes %.3f m outside its bounds\n", a.name.c_str(), p.name.c_str(),
                    -minFace);
    }
}
