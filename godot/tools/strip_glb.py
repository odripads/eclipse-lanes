#!/usr/bin/env python3
"""Copy a .glb keeping only the named animations (and the buffer data they need).

    python3 -I strip_glb.py in.glb out.glb Idle Running_A Death_A ...

Used to slim the CC0 placeholder characters (76-95 clips each) down to the clips the
Godot client plays. Meshes, skins, materials and images are kept untouched.
"""
import json
import struct
import sys


def read_glb(path):
    data = open(path, "rb").read()
    magic, _version, _length = struct.unpack("<4sII", data[:12])
    assert magic == b"glTF", "not a binary glTF"
    off = 12
    js, binc = None, b""
    while off < len(data):
        clen, ctype = struct.unpack("<I4s", data[off : off + 8])
        chunk = data[off + 8 : off + 8 + clen]
        if ctype == b"JSON":
            js = json.loads(chunk)
        elif ctype == b"BIN\x00":
            binc = chunk
        off += 8 + clen
    return js, binc


def write_glb(path, js, binc):
    j = json.dumps(js, separators=(",", ":")).encode()
    j += b" " * (-len(j) % 4)
    binc += b"\x00" * (-len(binc) % 4)
    total = 12 + 8 + len(j) + 8 + len(binc)
    with open(path, "wb") as f:
        f.write(struct.pack("<4sII", b"glTF", 2, total))
        f.write(struct.pack("<I4s", len(j), b"JSON") + j)
        f.write(struct.pack("<I4s", len(binc), b"BIN\x00") + binc)


def main():
    src, dst, keep = sys.argv[1], sys.argv[2], set(sys.argv[3:])
    js, binc = read_glb(src)
    js["animations"] = [a for a in js.get("animations", []) if a.get("name") in keep]

    used_acc = set()
    for m in js.get("meshes", []):
        for p in m["primitives"]:
            used_acc.update(p["attributes"].values())
            if "indices" in p:
                used_acc.add(p["indices"])
            for t in p.get("targets", []):
                used_acc.update(t.values())
    for s in js.get("skins", []):
        if "inverseBindMatrices" in s:
            used_acc.add(s["inverseBindMatrices"])
    for a in js["animations"]:
        for s in a["samplers"]:
            used_acc.update([s["input"], s["output"]])

    acc_map = {}
    new_acc = []
    for i, a in enumerate(js.get("accessors", [])):
        if i in used_acc:
            acc_map[i] = len(new_acc)
            new_acc.append(a)

    used_bv = set()
    for a in new_acc:
        if "bufferView" in a:
            used_bv.add(a["bufferView"])
        sp = a.get("sparse")
        if sp:
            used_bv.update([sp["indices"]["bufferView"], sp["values"]["bufferView"]])
    for im in js.get("images", []):
        if "bufferView" in im:
            used_bv.add(im["bufferView"])

    bv_map = {}
    new_bv = []
    out = bytearray()
    for i, bv in enumerate(js.get("bufferViews", [])):
        if i not in used_bv:
            continue
        start = bv.get("byteOffset", 0)
        chunk = binc[start : start + bv["byteLength"]]
        out += b"\x00" * (-len(out) % 4)
        nb = dict(bv)
        nb["byteOffset"] = len(out)
        nb["buffer"] = 0
        out += chunk
        bv_map[i] = len(new_bv)
        new_bv.append(nb)

    for a in new_acc:
        if "bufferView" in a:
            a["bufferView"] = bv_map[a["bufferView"]]
        sp = a.get("sparse")
        if sp:
            sp["indices"]["bufferView"] = bv_map[sp["indices"]["bufferView"]]
            sp["values"]["bufferView"] = bv_map[sp["values"]["bufferView"]]
    for im in js.get("images", []):
        if "bufferView" in im:
            im["bufferView"] = bv_map[im["bufferView"]]
    for m in js.get("meshes", []):
        for p in m["primitives"]:
            p["attributes"] = {k: acc_map[v] for k, v in p["attributes"].items()}
            if "indices" in p:
                p["indices"] = acc_map[p["indices"]]
            if "targets" in p:
                p["targets"] = [{k: acc_map[v] for k, v in t.items()} for t in p["targets"]]
    for s in js.get("skins", []):
        if "inverseBindMatrices" in s:
            s["inverseBindMatrices"] = acc_map[s["inverseBindMatrices"]]
    for a in js["animations"]:
        for s in a["samplers"]:
            s["input"] = acc_map[s["input"]]
            s["output"] = acc_map[s["output"]]

    js["accessors"] = new_acc
    js["bufferViews"] = new_bv
    js["buffers"] = [{"byteLength": len(out)}]
    write_glb(dst, js, bytes(out))
    print(f"{dst}: {len(js['animations'])} animations, {len(out)} bytes")


if __name__ == "__main__":
    main()
