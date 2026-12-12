#include "gltf.h"

#include <cstdio>
#include <cstring>
#include <sstream>

#include "image.h"

// The forge models in a space where +X is the character's right while facing +Z. glTF is
// right-handed (facing +Z puts the right hand at -X), so everything is mirrored across X on export.
namespace {
inline v3 mir(v3 v) { return {-v.x, v.y, v.z}; }
inline m3 mirR(const m3& r) {
    m3 o = r;
    o.c0 = {r.c0.x, -r.c0.y, -r.c0.z};
    o.c1 = {-r.c1.x, r.c1.y, r.c1.z};
    o.c2 = {-r.c2.x, r.c2.y, r.c2.z};
    return o;
}
struct Quat {
    float x, y, z, w;
};
Quat toQuat(const m3& m) {
    float m00 = m.c0.x, m11 = m.c1.y, m22 = m.c2.z;
    float tr = m00 + m11 + m22;
    Quat q;
    if (tr > 0) {
        float s = std::sqrt(tr + 1.f) * 2;
        q.w = 0.25f * s;
        q.x = (m.c1.z - m.c2.y) / s;
        q.y = (m.c2.x - m.c0.z) / s;
        q.z = (m.c0.y - m.c1.x) / s;
    } else if (m00 > m11 && m00 > m22) {
        float s = std::sqrt(1.f + m00 - m11 - m22) * 2;
        q.w = (m.c1.z - m.c2.y) / s;
        q.x = 0.25f * s;
        q.y = (m.c1.x + m.c0.y) / s;
        q.z = (m.c2.x + m.c0.z) / s;
    } else if (m11 > m22) {
        float s = std::sqrt(1.f + m11 - m00 - m22) * 2;
        q.w = (m.c2.x - m.c0.z) / s;
        q.x = (m.c1.x + m.c0.y) / s;
        q.y = 0.25f * s;
        q.z = (m.c2.y + m.c1.z) / s;
    } else {
        float s = std::sqrt(1.f + m22 - m00 - m11) * 2;
        q.w = (m.c0.y - m.c1.x) / s;
        q.x = (m.c2.x + m.c0.z) / s;
        q.y = (m.c2.y + m.c1.z) / s;
        q.z = 0.25f * s;
    }
    float l = std::sqrt(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    return {q.x / l, q.y / l, q.z / l, q.w / l};
}
std::string num(float v) {
    char b[32];
    if (std::fabs(v) < 1e-9f) v = 0;
    snprintf(b, sizeof b, "%.7g", v);
    return b;
}
std::string jstr(const std::string& s) {
    std::string o = "\"";
    for (char c : s) {
        if (c == '"' || c == '\\') o += '\\';
        o += c;
    }
    return o + "\"";
}

struct Builder {
    std::vector<uint8_t> bin;
    std::vector<std::string> views, accessors;
    int view(const void* data, size_t bytes, int target = 0) {
        while (bin.size() % 4) bin.push_back(0);
        size_t off = bin.size();
        bin.insert(bin.end(), (const uint8_t*)data, (const uint8_t*)data + bytes);
        std::string v = "{\"buffer\":0,\"byteOffset\":" + std::to_string(off) + ",\"byteLength\":" + std::to_string(bytes);
        if (target) v += ",\"target\":" + std::to_string(target);
        views.push_back(v + "}");
        return (int)views.size() - 1;
    }
    int accessor(int view, int compType, size_t count, const char* type, const std::string& extra = "") {
        std::string s = "{\"bufferView\":" + std::to_string(view) + ",\"componentType\":" + std::to_string(compType) +
                        ",\"count\":" + std::to_string(count) + ",\"type\":\"" + type + "\"" + extra + "}";
        accessors.push_back(s);
        return (int)accessors.size() - 1;
    }
    int floats(const std::vector<float>& v, int comps, const char* type, int target, bool minmax) {
        int bv = view(v.data(), v.size() * 4, target);
        std::string extra;
        if (minmax) {
            std::vector<float> mn(comps, 1e30f), mx(comps, -1e30f);
            for (size_t i = 0; i < v.size(); i++) {
                mn[i % comps] = std::min(mn[i % comps], v[i]);
                mx[i % comps] = std::max(mx[i % comps], v[i]);
            }
            extra = ",\"min\":[";
            for (int c = 0; c < comps; c++) extra += (c ? "," : "") + num(mn[c]);
            extra += "],\"max\":[";
            for (int c = 0; c < comps; c++) extra += (c ? "," : "") + num(mx[c]);
            extra += "]";
        }
        return accessor(bv, 5126, v.size() / comps, type, extra);
    }
};
}  // namespace

std::string writeGlb(const std::string& path, const Asset& a, const ModelMesh& mm) {
    Builder B;
    const int NB = (int)a.bones.size();
    v3 lo(1e9f), hi(-1e9f);
    for (const Chunk& c : mm.chunks)
        for (v3 p : c.pos) {
            v3 q = mm.rest[c.bone](p);
            lo = vmin(lo, q);
            hi = vmax(hi, q);
        }
    // uniform export scale (positions and translations only; rotations are unaffected)
    const float S = a.modelHeight > 0 && hi.y > 0 ? a.modelHeight / hi.y : 1.f;
    auto pos = [&](v3 v) { return mir(v) * S; };
    std::vector<Xf> restM(NB);  // mirrored, scaled model-space rest transforms
    for (int i = 0; i < NB; i++) restM[i] = {mirR(mm.rest[i].r), pos(mm.rest[i].t)};

    // ---------------- mesh primitives (body, team)
    std::string prims;
    int primCount = 0;
    for (int team = 0; team < 2; team++) {
        std::vector<float> P, N, T, W;
        std::vector<uint8_t> J;
        std::vector<uint32_t> I;
        for (const Chunk& c : mm.chunks) {
            if (c.team != (team != 0)) continue;
            uint32_t base = (uint32_t)(P.size() / 3);
            const Xf& R = mm.rest[c.bone];
            for (size_t v = 0; v < c.pos.size(); v++) {
                v3 p = pos(R(c.pos[v])), n = normalize(mir(R.dir(c.nrm[v])));
                P.insert(P.end(), {p.x, p.y, p.z});
                N.insert(N.end(), {n.x, n.y, n.z});
                T.insert(T.end(), {c.uv[v].x, c.uv[v].y});
                J.insert(J.end(), {(uint8_t)c.bone, 0, 0, 0});
                W.insert(W.end(), {1.f, 0.f, 0.f, 0.f});
            }
            for (size_t t = 0; t < c.tri.size(); t += 3) {  // mirrored: flip the winding
                I.push_back(base + c.tri[t]);
                I.push_back(base + c.tri[t + 2]);
                I.push_back(base + c.tri[t + 1]);
            }
        }
        if (I.empty()) continue;
        int aP = B.floats(P, 3, "VEC3", 34962, true);
        int aN = B.floats(N, 3, "VEC3", 34962, false);
        int aT = B.floats(T, 2, "VEC2", 34962, false);
        int aJ = B.accessor(B.view(J.data(), J.size(), 34962), 5121, J.size() / 4, "VEC4");
        int aW = B.floats(W, 4, "VEC4", 34962, false);
        int aI;
        if (P.size() / 3 < 65536) {
            std::vector<uint16_t> I16(I.begin(), I.end());
            aI = B.accessor(B.view(I16.data(), I16.size() * 2, 34963), 5123, I16.size(), "SCALAR");
        } else {
            aI = B.accessor(B.view(I.data(), I.size() * 4, 34963), 5125, I.size(), "SCALAR");
        }
        prims += std::string(primCount++ ? "," : "") + "{\"attributes\":{\"POSITION\":" + std::to_string(aP) +
                 ",\"NORMAL\":" + std::to_string(aN) + ",\"TEXCOORD_0\":" + std::to_string(aT) +
                 ",\"JOINTS_0\":" + std::to_string(aJ) + ",\"WEIGHTS_0\":" + std::to_string(aW) +
                 "},\"indices\":" + std::to_string(aI) + ",\"material\":" + std::to_string(team) + "}";
    }

    // ---------------- skin
    std::vector<float> ibm;
    for (int i = 0; i < NB; i++) {
        Xf inv = restM[i].inverse();
        const m3& r = inv.r;
        float m[16] = {r.c0.x, r.c0.y, r.c0.z, 0, r.c1.x, r.c1.y, r.c1.z, 0, r.c2.x, r.c2.y, r.c2.z, 0, inv.t.x, inv.t.y, inv.t.z, 1};
        ibm.insert(ibm.end(), m, m + 16);
    }
    int aIBM = B.floats(ibm, 16, "MAT4", 0, false);

    // ---------------- textures
    std::vector<std::string> images;
    auto addImage = [&](const std::vector<uint8_t>& rgba) {
        std::vector<uint8_t> png = pngBytes(rgba.data(), mm.tex.size, mm.tex.size);
        int bv = B.view(png.data(), png.size());
        images.push_back("{\"bufferView\":" + std::to_string(bv) + ",\"mimeType\":\"image/png\"}");
        return (int)images.size() - 1;
    };
    int imgAlb = addImage(mm.tex.albedo);
    int imgMR = addImage(mm.tex.mr);
    int imgEm = mm.tex.hasEmissive ? addImage(mm.tex.emissive) : -1;

    // ---------------- animations
    std::string anims;
    std::ostringstream side;
    side << "{\n  \"name\": " << jstr(a.name) << ",\n  \"clips\": [";
    // Sample every clip first: a bone that translates in any clip gets a translation track in all of
    // them, so switching clips in the engine never leaves a bone stranded where the last clip put it.
    std::vector<std::vector<FramePose>> sampled(a.clips.size());
    std::vector<char> movesAny(NB, 0);
    for (size_t ci = 0; ci < a.clips.size(); ci++) {
        const Clip& c = a.clips[ci];
        int N = std::max(2, (int)std::lround(clipDuration(c) * a.sampleRate));
        sampled[ci] = evalClipN(a, c, c.loop ? N : N + 1);
        for (const FramePose& f : sampled[ci])
            for (int b = 0; b < NB; b++) {
                int par = a.bones[b].parent;
                Xf local = par >= 0 ? f.bones[par].inverse() * f.bones[b] : f.bones[b];
                if (length(local.t - a.bones[b].offset) > 1e-5f) movesAny[b] = 1;
            }
    }
    for (size_t ci = 0; ci < a.clips.size(); ci++) {
        const Clip& c = a.clips[ci];
        float dur = clipDuration(c);
        int N = std::max(2, (int)std::lround(dur * a.sampleRate));
        const std::vector<FramePose>& fr = sampled[ci];
        int S = (int)fr.size();
        std::vector<float> times(S);
        for (int i = 0; i < S; i++) times[i] = dur * i / N;
        int aTime = B.floats(times, 1, "SCALAR", 0, true);
        std::string samplers, channels;
        int ns = 0;
        for (int b = 0; b < NB; b++) {
            std::vector<float> tr, rq;
            bool moves = movesAny[b];
            Quat prev{0, 0, 0, 1};
            for (int i = 0; i < S; i++) {
                const std::vector<Xf>& W = fr[i].bones;
                int par = a.bones[b].parent;
                Xf local = par >= 0 ? W[par].inverse() * W[b] : W[b];
                Xf lm{mirR(local.r), pos(local.t)};
                Quat q = toQuat(lm.r);
                if (i > 0 && q.x * prev.x + q.y * prev.y + q.z * prev.z + q.w * prev.w < 0) q = {-q.x, -q.y, -q.z, -q.w};
                prev = q;
                rq.insert(rq.end(), {q.x, q.y, q.z, q.w});
                tr.insert(tr.end(), {lm.t.x, lm.t.y, lm.t.z});
            }
            int aR = B.floats(rq, 4, "VEC4", 0, false);
            samplers += std::string(ns ? "," : "") + "{\"input\":" + std::to_string(aTime) + ",\"output\":" + std::to_string(aR) +
                        ",\"interpolation\":\"LINEAR\"}";
            channels += std::string(ns ? "," : "") + "{\"sampler\":" + std::to_string(ns) + ",\"target\":{\"node\":" +
                        std::to_string(b) + ",\"path\":\"rotation\"}}";
            ns++;
            if (moves) {
                int aTr = B.floats(tr, 3, "VEC3", 0, false);
                samplers += ",{\"input\":" + std::to_string(aTime) + ",\"output\":" + std::to_string(aTr) +
                            ",\"interpolation\":\"LINEAR\"}";
                channels += ",{\"sampler\":" + std::to_string(ns) + ",\"target\":{\"node\":" + std::to_string(b) +
                            ",\"path\":\"translation\"}}";
                ns++;
            }
        }
        std::string extras = "{\"loop\":" + std::string(c.loop ? "true" : "false");
        if (c.release >= 0) extras += ",\"release\":" + num(c.release / c.fps);
        extras += "}";
        anims += std::string(ci ? "," : "") + "{\"name\":" + jstr(c.name) + ",\"samplers\":[" + samplers + "],\"channels\":[" +
                 channels + "],\"extras\":" + extras + "}";
        side << (ci ? "," : "") << "\n    {\"name\": " << jstr(c.name) << ", \"duration\": " << num(dur)
             << ", \"loop\": " << (c.loop ? "true" : "false") << ", \"release\": "
             << (c.release >= 0 ? num(c.release / c.fps) : std::string("null")) << ", \"sprite_frames\": " << c.frames
             << ", \"sprite_fps\": " << num(c.fps) << "}";
    }

    // ---------------- nodes
    std::string nodes;
    for (int i = 0; i < NB; i++) {
        const Bone& b = a.bones[i];
        Xf local = b.parent >= 0 ? restM[b.parent].inverse() * restM[i] : restM[i];
        Quat q = toQuat(local.r);
        std::string kids;
        for (int j = 0; j < NB; j++)
            if (a.bones[j].parent == i) kids += (kids.empty() ? "" : ",") + std::to_string(j);
        nodes += std::string(i ? "," : "") + "{\"name\":" + jstr(b.name) + ",\"translation\":[" + num(local.t.x) + "," +
                 num(local.t.y) + "," + num(local.t.z) + "],\"rotation\":[" + num(q.x) + "," + num(q.y) + "," + num(q.z) +
                 "," + num(q.w) + "]" + (kids.empty() ? "" : ",\"children\":[" + kids + "]") + "}";
    }
    int meshNode = NB, rootNode = NB + 1;
    std::string rootKids;
    for (int j = 0; j < NB; j++)
        if (a.bones[j].parent < 0) rootKids += std::to_string(j) + ",";
    rootKids += std::to_string(meshNode);
    nodes += ",{\"name\":" + jstr(a.name + "_mesh") + ",\"mesh\":0,\"skin\":0}";
    nodes += ",{\"name\":" + jstr(a.name) + ",\"children\":[" + rootKids + "]}";
    std::string joints;
    for (int i = 0; i < NB; i++) joints += (i ? "," : "") + std::to_string(i);

    v3 tc = a.teamColor;
    auto lin = [](float c) { return std::pow(c, 2.2f); };
    auto material = [&](const char* name, bool team) {
        std::string m = "{\"name\":\"" + std::string(name) + "\",\"pbrMetallicRoughness\":{";
        if (team) m += "\"baseColorFactor\":[" + num(lin(tc.x)) + "," + num(lin(tc.y)) + "," + num(lin(tc.z)) + ",1],";
        m += "\"baseColorTexture\":{\"index\":0},\"metallicRoughnessTexture\":{\"index\":1},\"metallicFactor\":1,"
             "\"roughnessFactor\":1}";
        if (imgEm >= 0) m += ",\"emissiveTexture\":{\"index\":2},\"emissiveFactor\":[1,1,1]";
        return m + "}";
    };
    std::string textures = "{\"sampler\":0,\"source\":" + std::to_string(imgAlb) + "},{\"sampler\":0,\"source\":" +
                           std::to_string(imgMR) + "}";
    if (imgEm >= 0) textures += ",{\"sampler\":0,\"source\":" + std::to_string(imgEm) + "}";

    std::string json = "{\"asset\":{\"version\":\"2.0\",\"generator\":\"Eclipse forge\"},\"scene\":0,\"scenes\":[{\"nodes\":[" +
                       std::to_string(rootNode) + "]}],\"nodes\":[" + nodes + "],\"meshes\":[{\"name\":" +
                       jstr(a.name) + ",\"primitives\":[" + prims + "]}],\"skins\":[{\"inverseBindMatrices\":" +
                       std::to_string(aIBM) + ",\"skeleton\":0,\"joints\":[" + joints + "]}],\"materials\":[" +
                       material("body", false) + "," + material("team", true) + "],\"textures\":[" + textures +
                       "],\"samplers\":[{\"magFilter\":9729,\"minFilter\":9987,\"wrapS\":33071,\"wrapT\":33071}],\"images\":[";
    for (size_t i = 0; i < images.size(); i++) json += (i ? "," : "") + images[i];
    json += "],\"animations\":[" + anims + "],\"accessors\":[";
    for (size_t i = 0; i < B.accessors.size(); i++) json += (i ? "," : "") + B.accessors[i];
    json += "],\"bufferViews\":[";
    for (size_t i = 0; i < B.views.size(); i++) json += (i ? "," : "") + B.views[i];
    while (B.bin.size() % 4) B.bin.push_back(0);
    json += "],\"buffers\":[{\"byteLength\":" + std::to_string(B.bin.size()) + "}]}";
    while (json.size() % 4) json += ' ';

    FILE* f = fopen(path.c_str(), "wb");
    if (!f) {
        fprintf(stderr, "forge: cannot write %s\n", path.c_str());
        return "";
    }
    auto u32 = [&](uint32_t v) { fwrite(&v, 4, 1, f); };
    u32(0x46546C67);
    u32(2);
    u32((uint32_t)(12 + 8 + json.size() + 8 + B.bin.size()));
    u32((uint32_t)json.size());
    u32(0x4E4F534A);
    fwrite(json.data(), 1, json.size(), f);
    u32((uint32_t)B.bin.size());
    u32(0x004E4942);
    fwrite(B.bin.data(), 1, B.bin.size(), f);
    fclose(f);

    side << "\n  ],\n  \"height\": " << num(hi.y * S) << ",\n  \"scale\": " << num(S) << ",\n  \"triangles\": " << mm.triangles()
         << ",\n  \"bones\": " << NB << ",\n  \"materials\": [\"body\", \"team\"],\n  \"team_default\": [" << num(tc.x) << ", "
         << num(tc.y) << ", " << num(tc.z) << "]\n}\n";
    return side.str();
}
