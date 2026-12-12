# forge

The forge turns code-authored models into game assets for Eclipse. Each model is a set of signed-distance-field (SDF) parts on a skeleton, written in C++. Every asset is original and built from code; nothing is downloaded or sculpted.

It is a standalone C++17 tool:
- It needs only `clang++` and the vendored `third_party/stb_image_write.h`.
- It runs on several threads and produces the same output on every run.

For each asset it writes:

| Output | Path | Notes |
|---|---|---|
| **Rigged model** (primary) | `assets/models/<name>.glb` | Binary glTF 2.0 with one skinned mesh, a baked texture and animation clips. |
| Model sidecar | `assets/models/<name>.json` | Clip list, `release` times, export `scale` and `height`. |
| Sprite atlas (secondary) | `assets/units/<name>.png` + `.txt` | 5 (or 1) directions, ray-marched from the same SDFs. |
| Model contact sheet | `assets/units/_sheets/<name>.png` | The exported mesh, rasterised exactly as the glTF holds it. |
| Sprite contact sheet | `assets/units/_sheets/<name>_sprites.png` | Every sprite clip and direction. |
| Engine contact sheet | `assets/units/_sheets/<name>_godot.png` | The .glb rendered by Godot 4.8, with Dawn and Dusk team tints (see below). |

## Build and bake

```sh
tools/forge/build.sh                         # incremental, parallel compile -> tools/forge/build/forge
tools/forge/build/forge                      # bake every registered asset (models + sprites)
tools/forge/build/forge hero1 tower_dawn     # bake only these
tools/forge/build/forge --no-sprites hero3   # model + model sheet only (a few seconds)
tools/forge/build/forge -j 8 ...             # threads (default 4, to leave a fanless laptop headroom)
tools/forge/build/forge --list               # registered assets
```

Run these from the repository root; the output paths are relative to it.

The forge compiles the assets into its binary, so **after editing an asset file, run `build.sh` again before baking**.

**Previews** render a single clip larger and do not touch the bake outputs. They are written to `tools/forge/build/preview/`, which git ignores:

```sh
tools/forge/build/forge --zoom 3 --only attack hero1          # ray-marched SDF, attack clip, 3x
tools/forge/build/forge --mesh --zoom 3 --only death:7 hero3  # exported mesh, death frame 7
```

**Debug output.** `FORGE_DEBUG=1` adds:
- per-chunk mesh topology: Euler characteristic, open and non-manifold edges, and why the decimator rejected collapses;
- the lowest skinned point of every frame, together with the bone it belongs to.

### Validate in Godot

```sh
# import every .glb with Godot's own glTF importer; prints bones, clips (length, loop, release), materials,
# triangle count and bind-pose size. Exit code 1 if a clip, the skin or a release is missing.
/opt/homebrew/bin/godot --headless --path tools/forge/godot --script check.gd -- $PWD/assets/models/*.glb

# render a contact sheet of every clip in the engine (needs a display: it renders through a SubViewport)
/opt/homebrew/bin/godot --path tools/forge/godot --script render.gd -- $PWD/assets/models/hero1.glb \
    $PWD/assets/units/_sheets/hero1_godot.png
```

`render.gd` overrides the `team` material on alternate rows:
- Dawn teal `(0.12, 0.72, 0.68)`;
- Dusk red `(0.85, 0.16, 0.14)`.

This is how the game is expected to tint it.

## Architecture

```
assets/<asset>.cpp ──build(Asset&)──▶ Asset: materials, bones, parts (SDF fn + bounds), clips (keys), rig hook
        │
        ├─ model.cpp   bakeGrids: every part's SDF sampled into a sparse brick grid (multithreaded)
        │              evalClip: key interpolation (ease/accel), fx layer, rig hook, spring bones
        │
        ├─ mesh.cpp    buildMesh ─▶ per (bone, team) chunk:
        │                 field = groups of parts: smooth min inside a group, hard min across groups
        │                 surface nets ─▶ drop specks ─▶ QEM decimation to the triangle budget
        │                 normals from the SDF gradient, UV charts, texture bake (albedo with
        │                 top-down gradient, cavity + ambient occlusion, edge wear, emissive, metal/rough)
        ├─ gltf.cpp    writeGlb: skin (one joint per bone, rigid chunks), materials body + team,
        │              clips sampled at 30 Hz, extras {loop, release}, export scale; sidecar JSON
        ├─ raster.cpp  software rasteriser of the exported mesh (model contact sheet)
        ├─ render.cpp  sphere-tracing renderer of the SDFs (sprite atlas): AO, soft shadow,
        │              outline, rim, glow halo, team tint
        └─ main.cpp    CLI, task scheduling, atlas packing, manifest, contact sheets, checks
```

**Key ideas**

- **Parts are rigid; the field is the model.**
  - A part is `D fn(v3 p)` evaluated in its bone's space, together with the bounding box it must fit in.
  - Parts in the same `group` on the same bone blend smoothly with radius `k`; groups union hard.
  - Each (bone, team) pair becomes one mesh chunk, skinned 100% to that bone. WarCraft III units are built the same way: rigid pieces, no stretching, no weight painting.
- **Sparse grids.**
  - Only bricks close to the surface store fine samples.
  - Outside its box a part reports `max(distance to the box, h)`.
  - `Grid::sampleK` also reports at least the blend radius `k`. Without that, two parts' outside values could smooth-blend into phantom sheets.
- **Mesh pipeline.**
  1. Surface nets at `meshVoxel`.
  2. Remove disconnected specks of fewer than 24 faces.
  3. QEM edge collapse:
     - phase 1 runs to a geometric error bound;
     - phase 2 brings the mesh down to the chunk's share of `triBudget`;
     - if the budget is still not met, phase 2 is retried with relaxed fold and sliver guards.

  The link condition is always kept, so the mesh stays manifold if the input was. Most "it won't decimate" problems come from input that is not manifold, usually a shell thinner than a voxel; `FORGE_DEBUG=1` shows it.
- **Texture.**
  - Each chunk is split into charts by normal direction and packed into one atlas.
  - The painted look is baked into the texture:
    - albedo variation;
    - a top-down light gradient;
    - an up-facing `top` colour such as moss or dust;
    - edge wear;
    - cavity darkening and rest-pose ambient occlusion from the whole model.
  - The engine only has to add a sun and ambient light.
- **glTF.**
  - X is mirrored: the forge models in a +X-left frame, glTF is right-handed with the model facing +Z.
  - Positions and translations are scaled by `modelHeight / restTop`, so the rest-pose top is exactly `modelHeight` metres.
  - Translation tracks are written only for bones that move.
  - Every clip carries `extras.loop` and, where set, `extras.release` (in seconds).

## Conventions every model follows

| | |
|---|---|
| Units | metres; hero ~1.8 m, big hero ~2.6 m, creep ~1.4 m, tower ~7 m. Set `a.modelHeight`. |
| Axes | +Y up, model faces +Z, feet on y = 0 at the origin. |
| Unit clips | `idle` (loop), `run` (loop), `attack`, `cast`, `death`. `attack`/`cast` need a release frame. |
| Structure clips | `idle`, `attack` (with release), `destroyed`. Cores: `idle`, `destroyed`. |
| Props | `tree_<species>`, `rock_<n>`: dirs 1, a single `idle` clip with 1+ frames. |
| Team colour | Mark whole parts `.team = true` and author their albedo **grey** (~`0xdedede`). They export as the glTF material `team`, which the engine multiplies by the team colour. Trim that must not tint (gold hems, studs) is a separate, slightly thicker part without `.team`. |
| Texel density | Aim for at least ~150 texels/m on heroes (the bake prints it). |

The idle sway of `tree_pine` is wind, not variants.

**Variants.** A prop may store variants as frames of its `idle` clip; the manifest gives the frame count. Say so in the asset's header comment, so the engine knows to pick a frame at random instead of playing the clip.

## Adding a model

1. **Create the file.** Copy the closest existing asset into `tools/forge/assets/<name>.cpp`:
   - a humanoid: `hero1_mordren.cpp`;
   - a monster: `creep_dusk_melee.cpp`;
   - a heavy or stylised body: `hero3_grothak.cpp`;
   - a building: `tower_dawn.cpp`;
   - a prop: `tree_pine.cpp`.

   End the file with `FORGE_ASSET("<name>", build);`. `build.sh` picks up every `.cpp` in `assets/`.

2. **Set up the asset.**
   - Camera and atlas: `cell`, `ppm`, `anchor`.
   - Export: `modelHeight`, `triBudget`, `texSize`, `meshVoxel`, `teamColor`.

3. **Build the skeleton.** Use `kit::humanoid(a, Body{...})` for bipeds, or `a.bone(name, parent, offset, restEuler)`.
   - Spring bones (cloth, plumes, banners): set `dyn = true` and a `tip`. Their tips rest on the ground instead of passing through it.

4. **Materials.** Use the `kit::metal / cloth / leather / skin / stone / glow / flat` presets and adjust from there.
   - The engine lights assets more brightly than the forge sheets do, so pick base colours a little darker and less saturated than looks right in the forge.

5. **Parts.** Call `a.part(name, bone, lo, hi, fn, group, k)`.
   - Keep each part inside its box. The bake warns `part 'x' pokes N m outside its bounds`, and the mesh is cut flat where it pokes out.
   - Keep shells at least ~2 voxels thick.
   - Tag rubble or anything that is hidden in the rest pose `"loose"`, so it is left out of the baked occlusion.
   - Helpers are in `src/sdf.h`: `rbox`, `rcone`, `capsule`, `ellipsoid`, `lathe`, `extrude`, `poly2`, `crystal`, `smin`/`SU`/`Carve`/`Paint`.

6. **Clips.** Call `a.clip(name, frames, fps, loop, release)` and fill `keys` with `{t, pose, ease, accel}`.
   - Use `kit::Sym` to set left and right together (`s.rs("arm", side, ...)`).
   - Use `kit::foot(a, pose, side, ankle, yaw, pitch, kneeOut)` to plant a foot by IK.
   - Euler order is `rotY * rotX * rotZ`, in degrees.
   - rotX(+) tips a hanging limb backward; rotZ(+) moves +Y toward -X.
   - A bone's rotY turns about its parent's axis, so put wrist twists on the hand bone, not the forearm.

7. **Bake and look.**
   ```sh
   tools/forge/build.sh && tools/forge/build/forge --no-sprites <name>
   ```
   Then open `assets/units/_sheets/<name>.png`.

8. **Read the checks the bake prints.**
   - `ground (lowest point per clip, cm)`: in `idle` and `run`, units should sit at about 0. Below about -4 cm is acceptable only for a weapon striking the ground or a body lying on it.
   - `touches the cell border`: the sprite or sheet cell clips. Move `anchor` or lower `ppm`.
   - `pokes outside its bounds`: grow the part's box.

9. **Validate.** Run `check.gd` and `render.gd` (see above), and look at the Godot sheet. That sheet is the closest thing to the game.

10. **Rebake** without sprites while iterating (2–6 s per asset); do a full bake before committing.

## Bake times

All five proof assets, full bake (models + sprites), `-j 4`, on an 8-core Apple Silicon laptop: 63 s in total.

| Asset | Full bake | `--no-sprites` |
|---|---|---|
| `hero1` (Mordren) | 14 s | 3 s |
| `hero3` (Grothak) | 25 s | 5 s |
| `creep_dusk_melee` | 6 s | 1 s |
| `tower_dawn` | 12 s | 5 s |
| `tree_pine` | 6 s | 5 s |

Most of the full-bake time is the ray-marched sprite atlas. Model export takes well under 3 s per asset.
