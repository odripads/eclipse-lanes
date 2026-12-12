// forge: bakes code-authored SDF models into rigged glTF models (primary) and sprite atlases for Eclipse.
//
//   forge [options] [asset ...]       (no asset names = every registered asset)
//     -j N              worker threads (default 4: leaves a fanless laptop some headroom)
//     --out DIR         atlas + manifest + contact sheet directory (default assets/units)
//     --models DIR      .glb + .json directory (default assets/models)
//     --no-sprites      skip the sprite atlas
//     --no-model        skip the glTF model
//     --list            list registered assets
//     --zoom Z          render a Z-times larger preview contact sheet instead of baking
//     --only A[:F]      preview only animation A (optionally only frame F)
//     --mesh            previews rasterise the exported mesh instead of ray marching the SDF
//     --preview-dir D   where previews go (default tools/forge/build/preview, git-ignored)
#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <mutex>
#include <string>
#include <sys/stat.h>
#include <vector>

#include "gltf.h"
#include "image.h"
#include "mesh.h"
#include "model.h"
#include "parallel.h"
#include "raster.h"
#include "render.h"

namespace {
double now() {
    using namespace std::chrono;
    return duration<double>(steady_clock::now().time_since_epoch()).count();
}
void mkdirs(const std::string& path) {
    std::string cur;
    for (size_t i = 0; i <= path.size(); i++) {
        if (i == path.size() || path[i] == '/') {
            if (!cur.empty()) mkdir(cur.c_str(), 0755);
        }
        if (i < path.size()) cur += path[i];
    }
}
std::string fmtNum(float v) {
    char b[32];
    if (std::fabs(v - std::round(v)) < 1e-4f) snprintf(b, sizeof b, "%d", (int)std::lround(v));
    else snprintf(b, sizeof b, "%.3g", v);
    return b;
}

// Frames shown on the contact sheet for one clip.
std::vector<int> sheetFrames(const Clip& c, int maxN = 6) {
    std::vector<int> f;
    int n = c.frames;
    if (n <= maxN) {
        for (int i = 0; i < n; i++) f.push_back(i);
        return f;
    }
    for (int i = 0; i < maxN; i++) f.push_back((int)std::lround((float)i * (n - 1) / (maxN - 1)));
    if (c.release >= 0) {
        bool has = false;
        for (int x : f) has |= x == c.release;
        if (!has) {
            int bi = 1;
            for (int i = 1; i < maxN - 1; i++)
                if (std::abs(f[i] - c.release) < std::abs(f[bi] - c.release)) bi = i;
            f[bi] = c.release;
        }
    }
    std::sort(f.begin(), f.end());
    f.erase(std::unique(f.begin(), f.end()), f.end());
    return f;
}

std::vector<int> sheetDirs(int dirs) {
    if (dirs >= 5) return {4, 2, 0};  // front, side, back
    return {0};
}
const char* dirName(int d, int dirs) {
    static const char* N[] = {"N", "NE", "E", "SE", "S"};
    if (dirs == 1) return "";
    return d < 5 ? N[d] : "?";
}

struct Opts {
    int threads = 4;
    std::string out = "assets/units";
    std::string models = "assets/models";
    bool sprites = true, model = true, meshPreview = false;
    float sheetZoom = 1.5f;
    std::string previewDir = "tools/forge/build/preview";
    float zoom = 1.f;
    std::string only;
    int onlyFrame = -1;
};

struct Task {
    int clip, frame, dir;
};

// Contact sheet: rows = (clip, dir), columns = the cells rendered for that clip and dir.
void writeSheet(const Asset& a, const std::vector<Task>& tasks, const std::vector<Rgba>& cells, float Z,
                const std::string& title, const std::string& path) {
    std::vector<int> sdirs = sheetDirs(a.dirs);
    const int cellZ = (int)std::lround(a.cell * Z);
    int label = 70, maxCols = 0, rows = 0;
    for (size_t ci = 0; ci < a.clips.size(); ci++) {
        int n = 0;
        for (auto& t : tasks)
            if (t.clip == (int)ci && t.dir == sdirs[0]) n++;
        if (n == 0) continue;
        maxCols = std::max(maxCols, n);
        rows += (int)sdirs.size();
    }
    int pad = 4;
    Image8 sheet;
    int SW = label + maxCols * (cellZ + pad) + pad, SH = 18 + rows * (cellZ + pad) + pad;
    sheet.resize(SW, SH);
    grass(sheet);
    fillRect(sheet, 0, 0, SW, 16, rgb(0x15161c), 0.85f);
    drawText(sheet, 5, 5, title, rgb(0xf0e6c8));
    int row = 0;
    for (size_t ci = 0; ci < a.clips.size(); ci++) {
        const Clip& c = a.clips[ci];
        std::vector<size_t> mine;
        for (size_t i = 0; i < tasks.size(); i++)
            if (tasks[i].clip == (int)ci) mine.push_back(i);
        if (mine.empty()) continue;
        for (int d : sdirs) {
            int y0 = 18 + row * (cellZ + pad);
            drawText(sheet, 4, y0 + 4, c.name, rgb(0xfff4d6));
            drawText(sheet, 4, y0 + 14, dirName(d, a.dirs), rgb(0xd8e8b0));
            int col = 0;
            for (size_t i : mine) {
                if (tasks[i].dir != d) continue;
                int x0 = label + col * (cellZ + pad);
                float ax = x0 + a.anchor.x * Z, ay = y0 + a.anchor.y * Z;
                float rx = a.cell * 0.17f * Z;
                fillEllipse(sheet, ax + 2 * Z, ay + 1 * Z, rx, rx * 0.42f, rgb(0x0b1210), 0.45f);
                blendOver(sheet, x0, y0, cells[i].px.data(), cells[i].w, cells[i].h);
                char fn[16];
                snprintf(fn, sizeof fn, "%d", tasks[i].frame);
                drawText(sheet, x0 + 2, y0 + cellZ - 9, fn, tasks[i].frame == c.release ? rgb(0xffc040) : rgb(0xe8f0d8));
                col++;
            }
            row++;
        }
    }
    size_t sl = path.rfind('/');
    if (sl != std::string::npos) mkdirs(path.substr(0, sl));
    writePng(path, sheet);
    printf("  sheet: %s\n", path.c_str());
}

bool touchesBorder(const Rgba& im) {
    for (int y = 0; y < im.h; y++)
        for (int x = 0; x < im.w; x++)
            if ((x == 0 || y == 0 || x == im.w - 1 || y == im.h - 1) && im.at(x, y)[3] > 0.04f) return true;
    return false;
}

long fileSize(const std::string& p) {
    struct stat st;
    return stat(p.c_str(), &st) == 0 ? (long)st.st_size : 0;
}

void bake(const AssetReg& reg, const Opts& o) {
    double t0 = now();
    Asset a;
    a.name = reg.name;
    reg.fn(a);
    bakeGrids(a, o.threads);
    size_t mem = 0;
    for (auto& p : a.parts) mem += (p.grid.fine.size() + p.grid.coarse.size()) * 4;
    double tGrid = now() - t0;

    // evaluate every clip at sprite frame rate
    std::vector<std::vector<FramePose>> poses;
    std::vector<int> first;
    int total = 0;
    for (auto& c : a.clips) {
        poses.push_back(evalClip(a, c));
        first.push_back(total);
        total += c.frames;
    }
    const bool preview = o.zoom != 1.f || !o.only.empty();
    std::vector<int> sdirs = sheetDirs(a.dirs);
    std::vector<Task> sheetTasks;
    for (size_t ci = 0; ci < a.clips.size(); ci++) {
        const Clip& c = a.clips[ci];
        if (!o.only.empty() && c.name != o.only) continue;
        std::vector<int> fr = sheetFrames(c);
        if (o.onlyFrame >= 0) fr = {std::min(o.onlyFrame, c.frames - 1)};
        for (int f : fr)
            for (int d : sdirs) sheetTasks.push_back({(int)ci, f, d});
    }
    auto clipWarn = [&](const std::vector<Task>& tasks, const std::vector<Rgba>& cells, const char* what) {
        std::vector<int> clipped(a.clips.size(), 0);
        for (size_t i = 0; i < tasks.size(); i++)
            if (touchesBorder(cells[i])) clipped[tasks[i].clip]++;
        std::string w;
        for (size_t ci = 0; ci < a.clips.size(); ci++)
            if (clipped[ci]) w += " " + a.clips[ci].name + "(" + std::to_string(clipped[ci]) + ")";
        if (!w.empty()) printf("  WARNING: %s touches the cell border in:%s\n", what, w.c_str());
    };

    // ---------------- 3D model (primary)
    ModelMesh mm;
    bool haveMesh = false;
    if ((o.model && !preview) || (preview && o.meshPreview)) {
        double tm = now();
        mm = buildMesh(a, o.threads);
        haveMesh = true;
        double tMesh = now() - tm;
        if (!preview) {
            mkdirs(o.models);
            std::string glb = o.models + "/" + a.name + ".glb";
            double tg = now();
            std::string side = writeGlb(glb, a, mm);
            FILE* f = fopen((o.models + "/" + a.name + ".json").c_str(), "w");
            if (f) {
                fputs(side.c_str(), f);
                fclose(f);
            }
            printf("  model: %s  %d tris, tex %d, %.0f KB  (mesh %.2fs, glb %.2fs)\n", glb.c_str(), mm.triangles(),
                   mm.tex.size, fileSize(glb) / 1024.0, tMesh, now() - tg);
            // ground contact: the lowest skinned vertex of every clip, in exported metres. A unit standing in
            // its idle should touch y = 0; anything well below sinks into the floor in the game (no ground clip there).
            float restTop = 0.f;
            for (const Chunk& c : mm.chunks)
                for (const v3& p : c.pos) restTop = std::max(restTop, mm.rest[c.bone](p).y);
            const float S = a.modelHeight > 0 && restTop > 0 ? a.modelHeight / restTop : 1.f;
            std::string g;
            bool sinks = false;
            // only units are expected to stand on y = 0: structures and props bury their foundations and roots
            bool unit = false;
            for (const Clip& c : a.clips) unit |= c.name == "run";
            for (size_t ci = 0; ci < a.clips.size(); ci++) {
                float lo = 1e9f;
                for (size_t fi = 0; fi < poses[ci].size(); fi++) {
                    float flo = 1e9f;
                    int fb = -1;
                    for (const Chunk& c : mm.chunks)
                        for (const v3& p : c.pos) {
                            float y = poses[ci][fi].bones[c.bone](p).y * S;
                            if (y < flo) flo = y, fb = c.bone;
                        }
                    lo = std::min(lo, flo);
                    if (getenv("FORGE_DEBUG") && fb >= 0)
                        printf("    ground %s f%zu: %+.1f cm (%s)\n", a.clips[ci].name.c_str(), fi, flo * 100.f,
                               a.bones[fb].name.c_str());
                }
                char b[64];
                snprintf(b, sizeof b, " %s %+.0f", a.clips[ci].name.c_str(), lo * 100.f);
                g += b;
                if (unit && lo < -0.04f) sinks = true;
            }
            printf("  ground (lowest point per clip, cm):%s%s\n", g.c_str(),
                   sinks ? "   (below -4 cm: check it is a weapon or a body on the ground, not a foot)" : "");
        }
        float Z = preview ? o.zoom : o.sheetZoom;
        std::vector<Rgba> cells(sheetTasks.size());
        parallelFor((int)sheetTasks.size(), o.threads, [&](int i) {
            const Task& t = sheetTasks[i];
            rasterCell(a, mm, poses[t.clip][t.frame], t.dir, cells[i], Z);
        });
        clipWarn(sheetTasks, cells, "model");
        char title[256];
        snprintf(title, sizeof title, "%s  3D model  %d tris  tex %d  (glb as exported)", a.name.c_str(), mm.triangles(),
                 mm.tex.size);
        std::string path = preview ? o.previewDir + "/" + a.name + "_mesh_z" + fmtNum(Z) +
                                         (o.only.empty() ? "" : "_" + o.only) + ".png"
                                   : o.out + "/_sheets/" + a.name + ".png";
        writeSheet(a, sheetTasks, cells, Z, title, path);
    }
    (void)haveMesh;

    // ---------------- sprite atlas (secondary) / ray-marched preview
    if (preview && o.meshPreview) {
        printf("  %s: total %.2fs\n", a.name.c_str(), now() - t0);
        return;
    }
    if (!preview && !o.sprites) {
        printf("  %s: %zu parts, grids %.1f MB in %.2fs, total %.2fs\n", a.name.c_str(), a.parts.size(), mem / 1048576.0,
               tGrid, now() - t0);
        return;
    }
    const float Z = preview ? o.zoom : 1.f;
    int cols = a.cols;
    if (cols <= 0) {
        int best = 0;
        long bestScore = -1;
        for (int c = 1; c * a.cell <= 4096 && c <= total; c++) {
            int groups = (total + c - 1) / c;
            long w = (long)c * a.cell, h = (long)groups * a.dirs * a.cell;
            if (h > 4096) continue;
            long area = w * h;
            long score = area + std::labs(w - h) * a.cell / 4;
            if (bestScore < 0 || score < bestScore) {
                bestScore = score;
                best = c;
            }
        }
        if (best == 0) {
            fprintf(stderr, "forge: %s: %d frames x %d dirs of %d px cells do not fit a 4096x4096 atlas - shrink the cell\n",
                    a.name.c_str(), total, a.dirs, a.cell);
            best = std::max(1, 4096 / a.cell);
        }
        cols = best;
    }
    int groups = (total + cols - 1) / cols;
    int AW = cols * a.cell, AH = groups * a.dirs * a.cell;
    std::vector<Task> tasks;
    if (preview) tasks = sheetTasks;
    else
        for (size_t ci = 0; ci < a.clips.size(); ci++)
            for (int f = 0; f < a.clips[ci].frames; f++)
                for (int d = 0; d < a.dirs; d++) tasks.push_back({(int)ci, f, d});
    int refDir = a.dirs >= 5 ? 4 : 0;
    double ts = now();
    std::vector<Rgba> cells(tasks.size());
    std::mutex mu;
    RenderStats stats;
    parallelFor((int)tasks.size(), o.threads, [&](int i) {
        const Task& t = tasks[i];
        RenderStats st;
        renderCell(a, poses[t.clip][t.frame], t.dir, a.clips[t.clip], cells[i], Z, &st);
        std::lock_guard<std::mutex> lk(mu);
        stats.samples += st.samples;
        stats.hits += st.hits;
        stats.steps += st.steps;
    });
    double tSprites = now() - ts;
    clipWarn(tasks, cells, "sprite");

    // manifest scale from the reference frame (first clip, frame 0, facing the camera)
    float scale = 1.f;
    {
        Rgba ref;
        int idx = -1;
        for (size_t i = 0; i < tasks.size(); i++)
            if (tasks[i].clip == 0 && tasks[i].frame == 0 && tasks[i].dir == refDir) idx = (int)i;
        if (idx < 0) renderCell(a, poses[0][0], refDir, a.clips[0], ref, Z);
        const Rgba& r = idx >= 0 ? cells[idx] : ref;
        int top = r.h, bot = -1;
        for (int y = 0; y < r.h; y++)
            for (int x = 0; x < r.w; x++)
                if (r.at(x, y)[3] > 0.5f) {
                    top = std::min(top, y);
                    bot = std::max(bot, y);
                }
        float hpx = (bot - top + 1) / Z;
        if (bot >= top) scale = a.worldHeight / hpx;
    }

    if (!preview) {
        Image8 atlas;
        atlas.resize(AW, AH);
        for (size_t i = 0; i < tasks.size(); i++) {
            const Task& t = tasks[i];
            int f = first[t.clip] + t.frame;
            int cx = (f % cols) * a.cell, cy = ((f / cols) * a.dirs + t.dir) * a.cell;
            const Rgba& im = cells[i];
            for (int y = 0; y < a.cell; y++)
                for (int x = 0; x < a.cell; x++) {
                    const float* s = im.at(x, y);
                    uint8_t* d = atlas.at(cx + x, cy + y);
                    for (int c = 0; c < 4; c++) d[c] = (uint8_t)std::lround(sat(s[c]) * 255.f);
                }
        }
        mkdirs(o.out);
        std::string png = o.out + "/" + a.name + ".png";
        writePng(png, atlas);
        FILE* m = fopen((o.out + "/" + a.name + ".txt").c_str(), "w");
        fprintf(m, "# %s - generated by tools/forge, do not edit\n", a.name.c_str());
        fprintf(m, "cell %d\n", a.cell);
        fprintf(m, "anchor %s %s\n", fmtNum(a.anchor.x).c_str(), fmtNum(a.anchor.y).c_str());
        fprintf(m, "scale %.3f\n", scale);
        fprintf(m, "dirs %d\n", a.dirs);
        fprintf(m, "cols %d\n", cols);
        for (size_t ci = 0; ci < a.clips.size(); ci++) {
            const Clip& c = a.clips[ci];
            std::string rel = c.release >= 0 ? std::to_string(c.release) : "-";
            fprintf(m, "anim %s %d %d %s %s %s\n", c.name.c_str(), first[ci], c.frames, fmtNum(c.fps).c_str(),
                    c.loop ? "loop" : "once", rel.c_str());
        }
        fclose(m);
        printf("  atlas: %s  %dx%d, %.0f KB, %zu cells in %.2fs (%.1f steps/hit), scale %.3f\n", png.c_str(), AW, AH,
               fileSize(png) / 1024.0, tasks.size(), tSprites, stats.hits ? (double)stats.steps / stats.hits : 0.0, scale);
    }

    // sprite contact sheet: the sheet frames out of the rendered cells
    std::vector<Task> st;
    std::vector<Rgba> sc;
    for (const Task& t : sheetTasks)
        for (size_t i = 0; i < tasks.size(); i++)
            if (tasks[i].clip == t.clip && tasks[i].frame == t.frame && tasks[i].dir == t.dir) {
                st.push_back(t);
                sc.push_back(cells[i]);
                break;
            }
    char title[256];
    snprintf(title, sizeof title, "%s  sprites  cell %d  scale %.2f  %s", a.name.c_str(), a.cell, scale,
             preview ? "(preview)" : "");
    std::string path = preview ? o.previewDir + "/" + a.name + "_z" + fmtNum(Z) + (o.only.empty() ? "" : "_" + o.only) + ".png"
                               : o.out + "/_sheets/" + a.name + "_sprites.png";
    writeSheet(a, st, sc, Z, title, path);
    printf("  %s: %zu parts, grids %.1f MB in %.2fs, total %.2fs\n", a.name.c_str(), a.parts.size(), mem / 1048576.0, tGrid,
           now() - t0);
}
}  // namespace

int main(int argc, char** argv) {
    Opts o;
    std::vector<std::string> names;
    for (int i = 1; i < argc; i++) {
        std::string s = argv[i];
        auto next = [&]() -> std::string {
            if (i + 1 >= argc) {
                fprintf(stderr, "missing value for %s\n", s.c_str());
                exit(2);
            }
            return argv[++i];
        };
        if (s == "-j") o.threads = std::max(1, atoi(next().c_str()));
        else if (s == "--out") o.out = next();
        else if (s == "--models") o.models = next();
        else if (s == "--no-sprites") o.sprites = false;
        else if (s == "--no-model") o.model = false;
        else if (s == "--mesh") o.meshPreview = true;
        else if (s == "--zoom") o.zoom = (float)atof(next().c_str());
        else if (s == "--preview-dir") o.previewDir = next();
        else if (s == "--only") {
            std::string v = next();
            size_t c = v.find(':');
            o.only = v.substr(0, c);
            if (c != std::string::npos) o.onlyFrame = atoi(v.c_str() + c + 1);
        } else if (s == "--list") {
            for (auto& r : registry()) printf("%s\n", r.name);
            return 0;
        } else if (s == "-h" || s == "--help") {
            printf("usage: forge [-j N] [--out DIR] [--models DIR] [--no-sprites] [--no-model] [--zoom Z] [--only ANIM[:FRAME]]\n"
                   "             [--mesh] [--preview-dir DIR] [asset...]\n");
            return 0;
        } else names.push_back(s);
    }
    double t0 = now();
    int n = 0;
    for (auto& r : registry()) {
        bool want = names.empty() && r.name[0] != '_';  // '_name' = test assets, never baked by default
        for (auto& nm : names) want |= nm == r.name;
        if (!want) continue;
        printf("forge: %s\n", r.name);
        bake(r, o);
        n++;
    }
    for (auto& nm : names) {
        bool found = false;
        for (auto& r : registry()) found |= nm == r.name;
        if (!found) fprintf(stderr, "forge: no asset named '%s' (try --list)\n", nm.c_str());
    }
    printf("forge: %d asset(s) in %.1fs\n", n, now() - t0);
    return 0;
}
