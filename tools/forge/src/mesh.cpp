#include "mesh.h"

#include <cstdlib>
#include <map>
#include <set>

#include <algorithm>
#include <array>
#include <cstdio>
#include <queue>
#include <atomic>
#include <memory>
#include <unordered_map>

#include "parallel.h"

std::vector<Xf> restPose(const Asset& a) {
    std::vector<Xf> W(a.bones.size());
    for (size_t i = 0; i < a.bones.size(); i++) {
        const Bone& b = a.bones[i];
        Xf local{euler(b.rest), b.offset};
        W[i] = b.parent >= 0 ? W[b.parent] * local : local;
    }
    return W;
}

namespace {
struct Tri {
    int v[3];
};
struct Raw {
    std::vector<v3> v;
    std::vector<Tri> f;
};

// Remove connected components smaller than minFaces (noise specks floating off thin edges).
int dropSpecks(Raw& r, int minFaces) {
    std::vector<int> par(r.v.size());
    for (size_t i = 0; i < par.size(); i++) par[i] = (int)i;
    auto find = [&](int x) {
        while (par[x] != x) x = par[x] = par[par[x]];
        return x;
    };
    for (const Tri& t : r.f)
        for (int k = 1; k < 3; k++) {
            int a = find(t.v[0]), b = find(t.v[k]);
            if (a != b) par[a] = b;
        }
    std::vector<int> count(r.v.size(), 0);
    for (const Tri& t : r.f) count[find(t.v[0])]++;
    std::vector<Tri> keep;
    keep.reserve(r.f.size());
    int dropped = 0;
    for (const Tri& t : r.f) {
        if (count[find(t.v[0])] >= minFaces) keep.push_back(t);
        else dropped++;
    }
    r.f.swap(keep);
    return dropped;
}

// Combined field of a chunk's parts (all on one bone), using the same group fold as the renderer.
float chunkField(const Asset& a, const Chunk& c, v3 p) {
    float dg[8];
    for (float& g : dg) g = 1e9f;
    for (int pi : c.parts) {
        const Part& P = a.parts[pi];
        float d = P.grid.sampleK(p, true, P.k);
        float& g = dg[P.group & 7];
        g = g >= 1e8f ? d : smin(g, d, P.k);
    }
    float m = 1e9f;
    for (float g : dg) m = std::min(m, g);
    return m;
}
v3 chunkGrad(const Asset& a, const Chunk& c, v3 p, float e) {
    return v3(chunkField(a, c, p + v3(e, 0, 0)) - chunkField(a, c, p - v3(e, 0, 0)),
              chunkField(a, c, p + v3(0, e, 0)) - chunkField(a, c, p - v3(0, e, 0)),
              chunkField(a, c, p + v3(0, 0, e)) - chunkField(a, c, p - v3(0, 0, e))) /
           (2 * e);
}

// ---------------------------------------------------------------- surface nets
Raw surfaceNets(const Asset& a, const Chunk& c, v3 lo, v3 hi, float h, int threads) {
    int nx = std::max(2, (int)std::ceil((hi.x - lo.x) / h));
    int ny = std::max(2, (int)std::ceil((hi.y - lo.y) / h));
    int nz = std::max(2, (int)std::ceil((hi.z - lo.z) / h));
    auto nid = [&](int i, int j, int k) { return ((size_t)k * (ny + 1) + j) * (nx + 1) + i; };
    auto cid = [&](int i, int j, int k) { return ((size_t)k * ny + j) * nx + i; };
    std::vector<float> val((size_t)(nx + 1) * (ny + 1) * (nz + 1));
    parallelFor(nz + 1, threads, [&](int k) {
        for (int j = 0; j <= ny; j++)
            for (int i = 0; i <= nx; i++) val[nid(i, j, k)] = chunkField(a, c, lo + v3(i * h, j * h, k * h));
    });
    static const int E[12][2] = {{0, 1}, {2, 3}, {4, 5}, {6, 7}, {0, 2}, {1, 3},
                                 {4, 6}, {5, 7}, {0, 4}, {1, 5}, {2, 6}, {3, 7}};
    std::vector<int> cv((size_t)nx * ny * nz, -1);
    Raw r;
    for (int k = 0; k < nz; k++)
        for (int j = 0; j < ny; j++)
            for (int i = 0; i < nx; i++) {
                float cc[8];
                int in = 0;
                for (int q = 0; q < 8; q++) {
                    cc[q] = val[nid(i + (q & 1), j + ((q >> 1) & 1), k + ((q >> 2) & 1))];
                    in += cc[q] < 0;
                }
                if (in == 0 || in == 8) continue;
                v3 sum(0.f);
                int cnt = 0;
                for (auto& e : E) {
                    float fa = cc[e[0]], fb = cc[e[1]];
                    if ((fa < 0) == (fb < 0)) continue;
                    float t = fa / (fa - fb);
                    v3 pa((float)(e[0] & 1), (float)((e[0] >> 1) & 1), (float)((e[0] >> 2) & 1));
                    v3 pb((float)(e[1] & 1), (float)((e[1] >> 1) & 1), (float)((e[1] >> 2) & 1));
                    sum += pa + (pb - pa) * t;
                    cnt++;
                }
                cv[cid(i, j, k)] = (int)r.v.size();
                r.v.push_back(lo + (v3((float)i, (float)j, (float)k) + sum / (float)cnt) * h);
            }
    auto quad = [&](int a0, int a1, int a2, int a3, bool flip) {
        if (a0 < 0 || a1 < 0 || a2 < 0 || a3 < 0) return;
        if (flip) std::swap(a1, a3);
        if (length2(r.v[a0] - r.v[a2]) <= length2(r.v[a1] - r.v[a3])) {
            r.f.push_back({{a0, a1, a2}});
            r.f.push_back({{a0, a2, a3}});
        } else {
            r.f.push_back({{a0, a1, a3}});
            r.f.push_back({{a1, a2, a3}});
        }
    };
    for (int k = 0; k <= nz; k++)
        for (int j = 0; j <= ny; j++)
            for (int i = 0; i <= nx; i++) {
                float v0 = val[nid(i, j, k)];
                // x edge: cells around in (y, z)
                if (i < nx && j >= 1 && k >= 1 && j < ny && k < nz) {
                    float v1 = val[nid(i + 1, j, k)];
                    if ((v0 < 0) != (v1 < 0))
                        quad(cv[cid(i, j - 1, k - 1)], cv[cid(i, j, k - 1)], cv[cid(i, j, k)], cv[cid(i, j - 1, k)], !(v0 < 0));
                }
                // y edge: cells around in (z, x)
                if (j < ny && i >= 1 && k >= 1 && i < nx && k < nz) {
                    float v1 = val[nid(i, j + 1, k)];
                    if ((v0 < 0) != (v1 < 0))
                        quad(cv[cid(i - 1, j, k - 1)], cv[cid(i - 1, j, k)], cv[cid(i, j, k)], cv[cid(i, j, k - 1)], !(v0 < 0));
                }
                // z edge: cells around in (x, y)
                if (k < nz && i >= 1 && j >= 1 && i < nx && j < ny) {
                    float v1 = val[nid(i, j, k + 1)];
                    if ((v0 < 0) != (v1 < 0))
                        quad(cv[cid(i - 1, j - 1, k)], cv[cid(i, j - 1, k)], cv[cid(i, j, k)], cv[cid(i - 1, j, k)], !(v0 < 0));
                }
            }
    // pull vertices onto the true surface
    parallelFor((int)r.v.size(), threads, [&](int vi) {
        v3 p = r.v[vi], p0 = p;
        for (int it = 0; it < 3; it++) {
            float d = chunkField(a, c, p);
            v3 g = chunkGrad(a, c, p, h * 0.3f);
            float g2 = length2(g);
            if (g2 < 1e-8f) break;
            p -= g * (d / g2);
        }
        if (length(p - p0) < h * 1.2f) r.v[vi] = p;
    });
    return r;
}

// ---------------------------------------------------------------- quadric edge collapse
struct Qd {
    double m[10] = {0};
    void addPlane(v3 n, double d, double w) {
        double a = n.x, b = n.y, c = n.z;
        double v[10] = {a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d};
        for (int i = 0; i < 10; i++) m[i] += v[i] * w;
    }
    void add(const Qd& o) {
        for (int i = 0; i < 10; i++) m[i] += o.m[i];
    }
    double eval(v3 p) const {
        double x = p.x, y = p.y, z = p.z;
        return m[0] * x * x + 2 * m[1] * x * y + 2 * m[2] * x * z + 2 * m[3] * x + m[4] * y * y + 2 * m[5] * y * z +
               2 * m[6] * y + m[7] * z * z + 2 * m[8] * z + m[9];
    }
    bool optimal(v3& out) const {
        double A[3][3] = {{m[0], m[1], m[2]}, {m[1], m[4], m[5]}, {m[2], m[5], m[7]}};
        double b[3] = {-m[3], -m[6], -m[8]};
        double det = A[0][0] * (A[1][1] * A[2][2] - A[1][2] * A[2][1]) - A[0][1] * (A[1][0] * A[2][2] - A[1][2] * A[2][0]) +
                     A[0][2] * (A[1][0] * A[2][1] - A[1][1] * A[2][0]);
        if (std::fabs(det) < 1e-14) return false;
        double inv = 1.0 / det;
        double x = (b[0] * (A[1][1] * A[2][2] - A[1][2] * A[2][1]) - A[0][1] * (b[1] * A[2][2] - A[1][2] * b[2]) +
                    A[0][2] * (b[1] * A[2][1] - A[1][1] * b[2])) * inv;
        double y = (A[0][0] * (b[1] * A[2][2] - A[1][2] * b[2]) - b[0] * (A[1][0] * A[2][2] - A[1][2] * A[2][0]) +
                    A[0][2] * (A[1][0] * b[2] - b[1] * A[2][0])) * inv;
        double z = (A[0][0] * (A[1][1] * b[2] - b[1] * A[2][1]) - A[0][1] * (A[1][0] * b[2] - b[1] * A[2][0]) +
                    b[0] * (A[1][0] * A[2][1] - A[1][1] * A[2][0])) * inv;
        out = v3((float)x, (float)y, (float)z);
        return true;
    }
};

struct Decimator {
    std::vector<v3> P;
    std::vector<Tri> F;
    std::vector<char> deadF, deadV;
    std::vector<std::vector<int>> VF;
    std::vector<Qd> Q;
    std::vector<int> stamp;
    int faces = 0;
    struct Edge {
        double cost;
        int a, b, sa, sb;
        v3 p;
        bool operator<(const Edge& o) const {
            if (cost != o.cost) return cost > o.cost;
            if (a != o.a) return a > o.a;
            return b > o.b;
        }
    };
    std::priority_queue<Edge> heap;
    float foldMin = 0.25f, sliverMin = 0.04f;  // collapse guards (relaxed when a chunk stalls)
    long nLink = 0, nFold = 0, nSliver = 0;

    // Re-queue every live edge (rejected collapses are dropped from the heap; after relaxing the
    // guards they deserve another try).
    void rebuild() {
        heap = std::priority_queue<Edge>();
        for (size_t f = 0; f < F.size(); f++) {
            if (deadF[f]) continue;
            for (int k = 0; k < 3; k++) {
                int u = F[f].v[k], v = F[f].v[(k + 1) % 3];
                if (u < v) push(u, v);
            }
        }
    }

    explicit Decimator(const Raw& r) {
        P = r.v;
        F = r.f;
        faces = (int)F.size();
        deadF.assign(F.size(), 0);
        deadV.assign(P.size(), 0);
        VF.assign(P.size(), {});
        Q.assign(P.size(), {});
        stamp.assign(P.size(), 0);
        for (int f = 0; f < (int)F.size(); f++) {
            const Tri& t = F[f];
            v3 n = cross(P[t.v[1]] - P[t.v[0]], P[t.v[2]] - P[t.v[0]]);
            float area = length(n);
            if (area > 1e-12f) n = n / area;
            double d = -dot(n, P[t.v[0]]);
            for (int k = 0; k < 3; k++) {
                VF[t.v[k]].push_back(f);
                Q[t.v[k]].addPlane(n, d, std::max(area, 1e-10f));
            }
        }
        for (int f = 0; f < (int)F.size(); f++)
            for (int k = 0; k < 3; k++) {
                int x = F[f].v[k], y = F[f].v[(k + 1) % 3];
                if (x < y) push(x, y);
            }
    }
    void push(int a, int b) {
        Qd q = Q[a];
        q.add(Q[b]);
        v3 mid = (P[a] + P[b]) * 0.5f;
        v3 best = mid;
        double bc = q.eval(mid);
        v3 o;
        if (q.optimal(o) && length(o - mid) < length(P[a] - P[b]) * 1.5f) {
            double c = q.eval(o);
            if (c < bc) {
                bc = c;
                best = o;
            }
        }
        for (v3 c : {P[a], P[b]}) {
            double e = q.eval(c);
            if (e < bc) {
                bc = e;
                best = c;
            }
        }
        heap.push({std::max(0.0, bc), a, b, stamp[a], stamp[b], best});
    }
    void neighbors(int v, std::vector<int>& out) {
        out.clear();
        for (int f : VF[v]) {
            if (deadF[f]) continue;
            for (int k = 0; k < 3; k++) {
                int u = F[f].v[k];
                if (u != v && std::find(out.begin(), out.end(), u) == out.end()) out.push_back(u);
            }
        }
    }
    bool collapse(const Edge& e) {
        int a = e.a, b = e.b;
        static thread_local std::vector<int> na, nb;
        neighbors(a, na);
        neighbors(b, nb);
        int common = 0, shared = 0;
        for (int x : na)
            if (std::find(nb.begin(), nb.end(), x) != nb.end()) common++;
        for (int f : VF[a])
            if (!deadF[f] && (F[f].v[0] == b || F[f].v[1] == b || F[f].v[2] == b)) shared++;
        if (shared != 2 || common != 2) {
            nLink++;
            return false;
        }
        // reject folds and slivers
        for (int v : {a, b})
            for (int f : VF[v]) {
                if (deadF[f]) continue;
                const Tri& t = F[f];
                bool hasA = t.v[0] == a || t.v[1] == a || t.v[2] == a;
                bool hasB = t.v[0] == b || t.v[1] == b || t.v[2] == b;
                if (hasA && hasB) continue;
                v3 p[3];
                for (int k = 0; k < 3; k++) p[k] = (t.v[k] == v) ? e.p : P[t.v[k]];
                v3 no = cross(P[t.v[1]] - P[t.v[0]], P[t.v[2]] - P[t.v[0]]);
                v3 nn = cross(p[1] - p[0], p[2] - p[0]);
                float ln = length(nn);
                if (ln < 1e-12f || dot(normalize(no), nn / ln) < foldMin) {
                    nFold++;
                    return false;
                }
                // sliver guard: smallest altitude vs longest edge
                float l0 = length(p[1] - p[0]), l1 = length(p[2] - p[1]), l2 = length(p[0] - p[2]);
                float lmax = std::max(l0, std::max(l1, l2));
                if (ln / lmax < lmax * sliverMin) {
                    nSliver++;
                    return false;
                }
            }
        P[a] = e.p;
        Q[a].add(Q[b]);
        for (int f : VF[b]) {
            if (deadF[f]) continue;
            Tri& t = F[f];
            bool hasA = t.v[0] == a || t.v[1] == a || t.v[2] == a;
            if (hasA) {
                deadF[f] = 1;
                faces--;
            } else {
                for (int k = 0; k < 3; k++)
                    if (t.v[k] == b) t.v[k] = a;
                VF[a].push_back(f);
            }
        }
        VF[a].erase(std::remove_if(VF[a].begin(), VF[a].end(), [&](int f) { return deadF[f] != 0; }), VF[a].end());
        VF[b].clear();
        deadV[b] = 1;
        stamp[a]++;
        stamp[b]++;
        neighbors(a, na);
        for (int n : na) push(std::min(a, n), std::max(a, n));
        return true;
    }
    void run(int target, double maxCost) {
        while (faces > target && !heap.empty()) {
            Edge e = heap.top();
            if (deadV[e.a] || deadV[e.b] || stamp[e.a] != e.sa || stamp[e.b] != e.sb) {
                heap.pop();
                continue;
            }
            if (e.cost > maxCost) break;
            heap.pop();
            collapse(e);
        }
    }
    Raw result() const {
        Raw r;
        std::vector<int> map(P.size(), -1);
        for (size_t f = 0; f < F.size(); f++) {
            if (deadF[f]) continue;
            Tri t = F[f];
            for (int k = 0; k < 3; k++) {
                int& m = map[t.v[k]];
                if (m < 0) {
                    m = (int)r.v.size();
                    r.v.push_back(P[t.v[k]]);
                }
                t.v[k] = m;
            }
            r.f.push_back(t);
        }
        return r;
    }
};

// ---------------------------------------------------------------- UV charts
struct Chart {
    int chunk;
    int axis;  // 0..5: +x -x +y -y +z -z
    std::vector<int> faces;
    v2 lo, hi;  // projected bounds (metres)
    v2 at;      // placement in texels
};
const v3 AXES[6] = {{1, 0, 0}, {-1, 0, 0}, {0, 1, 0}, {0, -1, 0}, {0, 0, 1}, {0, 0, -1}};
inline v2 project(v3 p, int axis) {
    switch (axis >> 1) {
        case 0: return {p.z * (axis & 1 ? 1.f : -1.f), p.y};
        case 1: return {p.x, p.z * (axis & 1 ? 1.f : -1.f)};
        default: return {p.x * (axis & 1 ? -1.f : 1.f), p.y};
    }
}

bool packCharts(std::vector<Chart>& charts, const std::vector<int>& order, float scale, int size, int pad) {
    int x = pad, y = pad, shelf = 0;
    for (int ci : order) {
        Chart& c = charts[ci];
        int w = (int)std::ceil((c.hi.x - c.lo.x) * scale) + 1, h = (int)std::ceil((c.hi.y - c.lo.y) * scale) + 1;
        if (w + 2 * pad > size) return false;
        if (x + w + pad > size) {
            x = pad;
            y += shelf + pad;
            shelf = 0;
        }
        if (y + h + pad > size) return false;
        c.at = v2((float)x, (float)y);
        x += w + pad;
        shelf = std::max(shelf, h);
    }
    return true;
}

// ---------------------------------------------------------------- shading helpers (bake)
struct RestInst {
    const Part* part;
    Xf toLocal;
    v3 c;
    float r;
};
float restField(const std::vector<RestInst>& R, v3 p) {
    float best = 1e9f;
    for (const RestInst& q : R) {
        float lb = length(p - q.c) - q.r;
        if (lb > best) continue;
        best = std::min(best, q.part->grid.sample(q.toLocal(p), true));
    }
    return best;
}
inline uint8_t u8(float v) { return (uint8_t)std::lround(sat(v) * 255.f); }
}  // namespace

ModelMesh buildMesh(const Asset& a, int threads) {
    ModelMesh mm;
    mm.rest = restPose(a);
    const float h = a.meshVoxel;
    // ---- chunks: one per bone (plus a separate team chunk when the bone has team parts)
    for (size_t b = 0; b < a.bones.size(); b++)
        for (int team = 0; team < 2; team++) {
            Chunk c;
            c.bone = (int)b;
            c.team = team != 0;
            for (size_t pi = 0; pi < a.parts.size(); pi++)
                if (a.parts[pi].bone == (int)b && a.parts[pi].team == c.team) c.parts.push_back((int)pi);
            if (!c.parts.empty()) mm.chunks.push_back(c);
        }
    const int NC = (int)mm.chunks.size();
    std::vector<Raw> raws(NC);
    std::vector<std::unique_ptr<Decimator>> dec(NC);
    // extraction + first simplification to a small geometric error (decides each chunk's share)
    const double e0 = (double)(h * a.meshErr) * (h * a.meshErr);
    parallelFor(NC, threads, [&](int i) {
        Chunk& c = mm.chunks[i];
        v3 lo(1e9f), hi(-1e9f);
        for (int pi : c.parts) {
            lo = vmin(lo, a.parts[pi].lo);
            hi = vmax(hi, a.parts[pi].hi);
        }
        lo -= v3(2 * h);
        hi += v3(2 * h);
        Raw r = surfaceNets(a, c, lo, hi, h, 1);
        size_t raw = r.f.size();
        int specks = dropSpecks(r, 24);
        if (getenv("FORGE_DEBUG")) {
            std::map<std::pair<int, int>, int> edges;
            std::set<int> verts;
            for (const Tri& t : r.f)
                for (int k = 0; k < 3; k++) {
                    int u = t.v[k], v = t.v[(k + 1) % 3];
                    edges[{std::min(u, v), std::max(u, v)}]++;
                    verts.insert(u);
                }
            int open = 0, nonman = 0;
            for (auto& e : edges) {
                open += e.second == 1, nonman += e.second > 2;
                if (e.second > 2 && nonman <= 12) {
                    v3 q = r.v[e.first.first];
                    float fd = chunkField(a, c, q);
                    fprintf(stderr, "        nm edge at (%.3f %.3f %.3f) rad %.3f  x%d  field %.4f\n", q.x, q.y, q.z,
                            length(v2(q.x, q.z)), e.second, fd);
                }
            }
            fprintf(stderr, "      raw: V %zu E %zu F %zu  chi %ld  open %d  non-manifold %d\n", verts.size(), edges.size(),
                    r.f.size(), (long)verts.size() - (long)edges.size() + (long)r.f.size(), open, nonman);
        }
        dec[i] = std::make_unique<Decimator>(r);
        dec[i]->run(0, e0);
        if (getenv("FORGE_DEBUG"))
            fprintf(stderr, "    chunk %d (bone %s%s): %zu raw faces, %d specks dropped, %d after e0\n", i,
                    a.bones[c.bone].name.c_str(), c.team ? ", team" : "", raw, specks, dec[i]->faces);
    });
    long total = 0;
    for (auto& d : dec) total += d->faces;
    std::vector<int> budget(NC);
    for (int i = 0; i < NC; i++)
        budget[i] = total <= a.triBudget ? dec[i]->faces
                                         : std::max(40, (int)((double)a.triBudget * dec[i]->faces / total));
    parallelFor(NC, threads, [&](int i) {
        Decimator& D = *dec[i];
        D.run(budget[i], 1e30);
        // stalled (noisy or non-manifold surfaces): relax the guards step by step and retry
        const float relax[][2] = {{0.1f, 0.025f}, {0.0f, 0.012f}, {-0.2f, 0.006f}};
        for (auto& r : relax) {
            if (D.faces <= budget[i] * 1.05) break;
            D.foldMin = r[0];
            D.sliverMin = r[1];
            D.rebuild();
            D.run(budget[i], 1e30);
        }
        if (getenv("FORGE_DEBUG")) {
            fprintf(stderr, "    chunk %d: budget %d -> %d faces (rejected: link %ld, fold %ld, sliver %ld)\n", i, budget[i],
                    D.faces, D.nLink, D.nFold, D.nSliver);
            std::map<std::pair<int, int>, int> edges;
            std::set<int> verts;
            for (size_t f = 0; f < D.F.size(); f++) {
                if (D.deadF[f]) continue;
                for (int k = 0; k < 3; k++) {
                    int u = D.F[f].v[k], v = D.F[f].v[(k + 1) % 3];
                    edges[{std::min(u, v), std::max(u, v)}]++;
                    verts.insert(u);
                }
            }
            int open = 0, nonman = 0;
            for (auto& e : edges) open += e.second == 1, nonman += e.second > 2;
            long chi = (long)verts.size() - (long)edges.size() + D.faces;
            fprintf(stderr, "      V %zu E %zu F %d  chi %ld  open edges %d  non-manifold edges %d\n", verts.size(), edges.size(),
                    D.faces, chi, open, nonman);
        }
        raws[i] = D.result();
        dec[i].reset();
    });

    // ---- normals and UV charts
    std::vector<Chart> charts;
    std::vector<std::vector<int>> faceChart(NC);
    for (int ci = 0; ci < NC; ci++) {
        Raw& r = raws[ci];
        int nf = (int)r.f.size();
        std::vector<v3> fn(nf);
        std::vector<int> cls(nf);
        for (int f = 0; f < nf; f++) {
            const Tri& t = r.f[f];
            fn[f] = normalize(cross(r.v[t.v[1]] - r.v[t.v[0]], r.v[t.v[2]] - r.v[t.v[0]]));
            int best = 0;
            for (int k = 1; k < 6; k++)
                if (dot(fn[f], AXES[k]) > dot(fn[f], AXES[best])) best = k;
            cls[f] = best;
        }
        // face adjacency
        std::unordered_map<uint64_t, std::array<int, 2>> edges;
        for (int f = 0; f < nf; f++)
            for (int k = 0; k < 3; k++) {
                uint32_t x = r.f[f].v[k], y = r.f[f].v[(k + 1) % 3];
                uint64_t key = ((uint64_t)std::min(x, y) << 32) | std::max(x, y);
                auto it = edges.find(key);
                if (it == edges.end()) edges[key] = {f, -1};
                else it->second[1] = f;
            }
        std::vector<std::vector<int>> adj(nf);
        for (auto& [k, e] : edges)
            if (e[1] >= 0) {
                adj[e[0]].push_back(e[1]);
                adj[e[1]].push_back(e[0]);
            }
        for (auto& v : adj) std::sort(v.begin(), v.end());
        auto label = [&](std::vector<int>& comp) {
            comp.assign(nf, -1);
            int n = 0;
            for (int f = 0; f < nf; f++) {
                if (comp[f] >= 0) continue;
                std::vector<int> st{f};
                comp[f] = n;
                while (!st.empty()) {
                    int g = st.back();
                    st.pop_back();
                    for (int h2 : adj[g])
                        if (comp[h2] < 0 && cls[h2] == cls[g]) {
                            comp[h2] = n;
                            st.push_back(h2);
                        }
                }
                n++;
            }
            return n;
        };
        std::vector<int> comp;
        int n = label(comp);
        // fold tiny charts into a neighbouring chart when the projection stays front-facing
        for (int pass = 0; pass < 2; pass++) {
            std::vector<int> size(n, 0);
            for (int f = 0; f < nf; f++) size[comp[f]]++;
            for (int f = 0; f < nf; f++) {
                if (size[comp[f]] >= 6) continue;
                int bestCls = -1;
                float bd = 0.25f;
                for (int g : adj[f])
                    if (size[comp[g]] >= 6 && dot(fn[f], AXES[cls[g]]) > bd) {
                        bd = dot(fn[f], AXES[cls[g]]);
                        bestCls = cls[g];
                    }
                if (bestCls >= 0) cls[f] = bestCls;
            }
            n = label(comp);
        }
        int base = (int)charts.size();
        charts.resize(base + n);
        for (int k = 0; k < n; k++) {
            charts[base + k].chunk = ci;
            charts[base + k].lo = v2(1e9f, 1e9f);
            charts[base + k].hi = v2(-1e9f, -1e9f);
        }
        faceChart[ci].resize(nf);
        for (int f = 0; f < nf; f++) {
            Chart& ch = charts[base + comp[f]];
            ch.axis = cls[f];
            ch.faces.push_back(f);
            faceChart[ci][f] = base + comp[f];
        }
        for (int k = 0; k < n; k++) {
            Chart& ch = charts[base + k];
            for (int f : ch.faces)
                for (int q = 0; q < 3; q++) {
                    v2 uv = project(r.v[r.f[f].v[q]], ch.axis);
                    ch.lo = v2(std::min(ch.lo.x, uv.x), std::min(ch.lo.y, uv.y));
                    ch.hi = v2(std::max(ch.hi.x, uv.x), std::max(ch.hi.y, uv.y));
                }
        }
    }
    // pack: largest texel density that fits
    const int S = a.texSize, pad = 4;
    std::vector<int> order(charts.size());
    for (size_t i = 0; i < order.size(); i++) order[i] = (int)i;
    std::stable_sort(order.begin(), order.end(), [&](int x, int y) {
        return (charts[x].hi.y - charts[x].lo.y) > (charts[y].hi.y - charts[y].lo.y);
    });
    float lo = 1, hi = 20000;
    for (int it = 0; it < 32; it++) {
        float mid = 0.5f * (lo + hi);
        if (packCharts(charts, order, mid, S, pad)) lo = mid;
        else hi = mid;
    }
    const float scale = lo;
    packCharts(charts, order, scale, S, pad);

    // ---- final chunk meshes with per-chart vertices
    for (int ci = 0; ci < NC; ci++) {
        Chunk& c = mm.chunks[ci];
        Raw& r = raws[ci];
        std::unordered_map<uint64_t, uint32_t> vmap;
        for (size_t f = 0; f < r.f.size(); f++) {
            int ch = faceChart[ci][f];
            const Chart& C = charts[ch];
            for (int q = 0; q < 3; q++) {
                int v = r.f[f].v[q];
                uint64_t key = ((uint64_t)ch << 32) | (uint32_t)v;
                auto it = vmap.find(key);
                if (it == vmap.end()) {
                    uint32_t id = (uint32_t)c.pos.size();
                    c.pos.push_back(r.v[v]);
                    v3 g = chunkGrad(a, c, r.v[v], h * 0.5f);
                    c.nrm.push_back(normalize(g));
                    v2 p = project(r.v[v], C.axis);
                    c.uv.push_back(v2((C.at.x + (p.x - C.lo.x) * scale + 0.5f) / S, (C.at.y + (p.y - C.lo.y) * scale + 0.5f) / S));
                    vmap[key] = id;
                    c.tri.push_back(id);
                } else {
                    c.tri.push_back(it->second);
                }
            }
        }
    }

    // ---- texture bake
    BakedTex& T = mm.tex;
    T.size = S;
    const size_t NT = (size_t)S * S;
    std::vector<float> owner(NT, -1e9f);
    std::vector<int> tchunk(NT, -1);
    std::vector<v3> tpos(NT), tnrm(NT);
    for (int ci = 0; ci < NC; ci++) {
        const Chunk& c = mm.chunks[ci];
        for (size_t t = 0; t < c.tri.size(); t += 3) {
            uint32_t i0 = c.tri[t], i1 = c.tri[t + 1], i2 = c.tri[t + 2];
            v2 q0 = c.uv[i0] * (float)S, q1 = c.uv[i1] * (float)S, q2 = c.uv[i2] * (float)S;
            float area = (q1.x - q0.x) * (q2.y - q0.y) - (q2.x - q0.x) * (q1.y - q0.y);
            if (std::fabs(area) < 1e-9f) continue;
            int x0 = std::max(0, (int)std::floor(std::min(q0.x, std::min(q1.x, q2.x)) - 2));
            int x1 = std::min(S - 1, (int)std::ceil(std::max(q0.x, std::max(q1.x, q2.x)) + 2));
            int y0 = std::max(0, (int)std::floor(std::min(q0.y, std::min(q1.y, q2.y)) - 2));
            int y1 = std::min(S - 1, (int)std::ceil(std::max(q0.y, std::max(q1.y, q2.y)) + 2));
            v2 Q[3] = {q0, q1, q2};
            for (int y = y0; y <= y1; y++)
                for (int x = x0; x <= x1; x++) {
                    v2 p(x + 0.5f, y + 0.5f);
                    float l[3];
                    float inside = 1e9f;
                    for (int k = 0; k < 3; k++) {
                        v2 A = Q[(k + 1) % 3], B = Q[(k + 2) % 3];
                        float e = ((B.x - A.x) * (p.y - A.y) - (B.y - A.y) * (p.x - A.x)) / (area > 0 ? 1.f : -1.f);
                        l[k] = e / std::fabs(area);
                        inside = std::min(inside, e / std::max(1e-6f, length(B - A)));
                    }
                    if (inside < -1.5f) continue;
                    size_t ti = (size_t)y * S + x;
                    if (inside <= owner[ti]) continue;
                    owner[ti] = inside;
                    // clamp barycentrics onto the triangle
                    float s = 0;
                    for (float& w : l) s += (w = std::max(w, 0.f));
                    for (float& w : l) w /= s;
                    tpos[ti] = c.pos[i0] * l[0] + c.pos[i1] * l[1] + c.pos[i2] * l[2];
                    tnrm[ti] = c.nrm[i0] * l[0] + c.nrm[i1] * l[1] + c.nrm[i2] * l[2];
                    tchunk[ti] = ci;
                }
        }
    }
    // rest-pose instances for global occlusion
    std::vector<RestInst> R;
    for (const Part& p : a.parts) {
        if (p.tag == "loose") continue;  // pieces stored inside others (debris) occlude nothing
        Xf toModel = mm.rest[p.bone];
        RestInst q{&p, toModel.inverse(), toModel((p.lo + p.hi) * 0.5f), length(p.hi - p.lo) * 0.5f};
        R.push_back(q);
    }
    float modelH = 0;
    for (auto& q : R) modelH = std::max(modelH, q.c.y + q.r * 0.6f);
    T.albedo.assign(NT * 4, 0);
    T.mr.assign(NT * 4, 0);
    T.emissive.assign(NT * 4, 0);
    std::vector<uint8_t> filled(NT, 0);
    std::atomic<int> anyEmit{0};
    parallelFor(S, threads, [&](int y) {
        for (int x = 0; x < S; x++) {
            size_t ti = (size_t)y * S + x;
            int ci = tchunk[ti];
            if (ci < 0) continue;
            const Chunk& c = mm.chunks[ci];
            v3 p = tpos[ti];
            for (int it = 0; it < 2; it++) {
                float d = chunkField(a, c, p);
                v3 g = chunkGrad(a, c, p, h * 0.3f);
                float g2 = length2(g);
                if (g2 < 1e-8f || std::fabs(d) > h * 2) break;
                p -= g * (d / g2);
            }
            v3 N = normalize(chunkGrad(a, c, p, h * 0.4f));
            if (dot(N, tnrm[ti]) < 0) N = normalize(tnrm[ti]);
            // nearest part -> material
            int bp = c.parts[0];
            float bd = 1e9f;
            for (int pi : c.parts) {
                float d = a.parts[pi].grid.sample(p, true);
                if (d < bd) {
                    bd = d;
                    bp = pi;
                }
            }
            D dm = a.parts[bp].fn(p);
            int mi = std::max(0, std::min((int)a.mats.size() - 1, dm.m));
            const Material& M = a.mats[mi];
            v3 alb = M.albedo;
            v3 alb2 = M.albedo2.x < 0 ? M.albedo * 0.72f : M.albedo2;
            alb = mix(alb, alb2, M.vary * smoothstep(-0.35f, 0.45f, fbm(p * M.varyScale, 3, 7u + mi)));
            if (M.grain > 0) alb = alb * (1.f + M.grain * 0.6f * gnoise(p * std::min(M.grainScale, 120.f), 99u + mi));
            const Xf& W = mm.rest[c.bone];
            v3 Nm = W.r * N, pm = W(p);
            if (M.topAmt > 0) {
                float tm = smoothstep(0.25f, 0.65f, Nm.y + 0.45f * fbm(p * M.topNoise, 3, 31u + mi));  // up in the rest pose
                alb = mix(alb, M.top, M.topAmt * tm);
            }
            // occlusion: the chunk itself, then the whole rest-pose model (weaker: limbs move).
            // "loose" chunks (debris hidden inside other parts until they fly out) skip the latter.
            const bool loose = a.parts[c.parts[0]].tag == "loose";
            float occS = 0, occF = 0, wsum = 0, wt = 1;
            for (int i = 1; i <= 5; i++) {
                float hh = a.aoRadius * (0.08f + 0.92f * (i / 5.f) * (i / 5.f));
                occS += (hh - std::min(hh, chunkField(a, c, p + N * hh))) * wt;
                if (!loose) occF += (hh - std::min(hh, restField(R, pm + Nm * hh))) * wt;
                wsum += hh * wt;
                wt *= 0.75f;
            }
            float ao = sat(1.f - 1.3f * occS / wsum) * mixf(1.f, sat(1.f - 1.3f * occF / wsum), 0.55f);
            ao = 0.3f + 0.7f * ao;
            // curvature (edges catch light, creases darken)
            const v3 k0(1, -1, -1), k1(-1, -1, 1), k2(-1, 1, -1), k3(1, 1, 1);
            float E = std::max(h * 2.f, 0.01f);
            float fc = chunkField(a, c, p);
            float lap = (chunkField(a, c, p + k0 * E) + chunkField(a, c, p + k1 * E) + chunkField(a, c, p + k2 * E) +
                         chunkField(a, c, p + k3 * E) - 4 * fc) /
                        (2 * E * E);
            float curv = clampf(lap * E * 2.2f, -1.f, 1.f);
            // painted light: warm top, cool underside, a touch of height gradient
            float up = Nm.y;
            v3 light = mix(v3(0.58f, 0.60f, 0.72f), v3(1.10f, 1.06f, 0.98f), smoothstep(-0.7f, 0.85f, up));
            light = light * (0.9f + 0.14f * sat(pm.y / std::max(modelH, 0.5f)));
            v3 col = alb * light;
            if (M.metal > 0) {
                // stylised chrome: dark lower half, bright band facing the sky
                float sheen = smoothstep(-0.35f, 0.7f, up) + 0.5f * std::exp(-std::pow((up - 0.55f) / 0.18f, 2.f));
                col = mix(col, alb * (0.4f + 0.6f * sheen), M.metal * 0.8f);
            }
            if (curv > 0) col = col * (1.f + (M.edge * 1.3f + 0.12f) * curv);
            else col = col * (1.f + 0.45f * curv);
            col = col * ao;
            if (M.emitPower > 0) {
                v3 e = M.emit * std::min(1.f, M.emitPower * 0.75f);
                col = mix(col, M.emit, sat(M.emitPower * 0.6f));
                uint8_t* em = &T.emissive[ti * 4];
                em[0] = u8(e.x);
                em[1] = u8(e.y);
                em[2] = u8(e.z);
                em[3] = 255;
                anyEmit = 1;
            }
            uint8_t* o = &T.albedo[ti * 4];
            o[0] = u8(col.x);
            o[1] = u8(col.y);
            o[2] = u8(col.z);
            o[3] = 255;
            float rough = clampf(1.f - std::log2(std::max(M.gloss, 1.f)) / 7.f, 0.18f, 0.95f);
            uint8_t* mr = &T.mr[ti * 4];
            mr[0] = 0;
            mr[1] = u8(rough);
            mr[2] = u8(M.metal * 0.45f);
            mr[3] = 255;
            filled[ti] = 1;
        }
    });
    T.hasEmissive = anyEmit != 0;
    // gutters: grow chart colours outward so filtering and mip-maps never pick up the background
    for (int pass = 0; pass < 12; pass++) {
        std::vector<uint8_t> nf = filled;
        for (int y = 0; y < S; y++)
            for (int x = 0; x < S; x++) {
                size_t ti = (size_t)y * S + x;
                if (filled[ti]) continue;
                int acc[3][4] = {{0}}, n = 0;
                for (int oy = -1; oy <= 1; oy++)
                    for (int ox = -1; ox <= 1; ox++) {
                        int xx = x + ox, yy = y + oy;
                        if (xx < 0 || yy < 0 || xx >= S || yy >= S) continue;
                        size_t tj = (size_t)yy * S + xx;
                        if (!filled[tj]) continue;
                        for (int k = 0; k < 4; k++) {
                            acc[0][k] += T.albedo[tj * 4 + k];
                            acc[1][k] += T.mr[tj * 4 + k];
                            acc[2][k] += T.emissive[tj * 4 + k];
                        }
                        n++;
                    }
                if (!n) continue;
                for (int k = 0; k < 4; k++) {
                    T.albedo[ti * 4 + k] = (uint8_t)(acc[0][k] / n);
                    T.mr[ti * 4 + k] = (uint8_t)(acc[1][k] / n);
                    T.emissive[ti * 4 + k] = (uint8_t)(acc[2][k] / n);
                }
                nf[ti] = 1;
            }
        filled.swap(nf);
    }
    for (size_t i = 0; i < NT; i++) {
        if (!filled[i]) {
            T.albedo[i * 4 + 0] = T.albedo[i * 4 + 1] = T.albedo[i * 4 + 2] = 128;
            T.mr[i * 4 + 1] = 200;
        }
        T.albedo[i * 4 + 3] = 255;
        T.mr[i * 4 + 3] = 255;
        T.emissive[i * 4 + 3] = 255;
    }
    printf("  mesh: %d chunks, %d triangles (budget %d), %zu charts at %.0f texels/m\n", NC, mm.triangles(),
           a.triBudget, charts.size(), scale);
    return mm;
}
