# Godot GPU and frame-pacing pass

## Evidence and limits

The paired captures use the M2's Metal renderer at 1920x1080, balanced quality, seed 7. Each
feature is measured A/B/A/B/A/B/A in the same frozen scene; every delta pairs B with the mean of
its adjacent A samples. The table reports the median of three deltas, with all three in brackets.
Positive `A - B` means the ablated B state is cheaper; negative means the shipped A state is
cheaper. Deltas are individual alternatives, not additive gains.

| Log | Scene | Load average at start (1/5/15 min) | At end |
| --- | --- | --- | --- |
| `ablate_midlane.log` | Midlane | 35.84 / 135.05 / 169.91 | 66.21 / 91.14 / 140.18 |
| `ablate_midlane2.log` | Midlane | 25.30 / 73.28 / 129.04 | 10.57 / 59.55 / 119.77 |
| `ablate_teamfight.log` | Teamfight | 5.33 / 43.62 / 106.87 | 1.35 / 17.64 / 76.55 |

The machine was shared and busy. Small or sign-changing deltas below are not claimed as shipped
wins. `ablate_midlane2.log` has freed-node harness errors at lines 30-71; its FX rows are invalid
and excluded from the evidence. The later harness checks instance validity before restoring nodes.

Selected paired results from the quieter teamfight capture:

| Feature A -> ablation B | GPU A -> B (ms) | A - B, three pairs (ms) | Decision |
| --- | --- | --- | --- |
| Soft-low shadow filter -> hard | 13.12 -> 12.52 | +0.45 [+0.42, +0.45, +0.94] | Keep soft shadows; hard saves 0.45 ms |
| All glow -> no glow | 14.01 -> 12.44 | +2.02 [+0.58, +2.02, +2.10] | Keep glow and its art direction |
| SSAO off -> on | 13.15 -> 14.12 | -1.11 [-1.16, -1.11, -0.66] | Balanced stays off, avoiding 1.11 ms |
| 0.75 3D scale -> native | 13.11 -> 16.37 | -3.32 [-3.56, -3.32, -2.88] | Balanced saves 3.32 ms |
| Clear water -> refraction | 21.59 -> 21.95 | -0.56 [-0.58, -0.56, +0.06] | Balanced stays clear, avoiding 0.56 ms |
| Props visible -> hidden | 12.73 -> 12.25 | +0.48 [+0.45, +0.48, +0.51] | Keep props; balanced disables only their shadow casting |
| Grass/flowers visible -> hidden | 12.77 -> 12.16 | +0.62 [+0.58, +0.62, +0.62] | Keep ground cover |
| Structures visible -> hidden | 18.58 -> 16.65 | +1.66 [+1.20, +1.66, +2.92] | Keep structures |
| Active omni lights -> all off | 24.10 -> 23.23 | +1.28 [-0.00, +1.28, +1.34] | Cap local lights; this is remaining-light cost, not the cap's measured saving |
| Full-rate live HUD portrait -> disabled | 21.68 -> 21.20 | +0.29 [-0.03, +0.29, +1.17] | Throttle balanced to 20 Hz rather than removing it |

The 3.32 ms scale, 1.11 ms SSAO and 0.56 ms refraction figures are measured benefits of balanced
settings relative to those specific alternatives. They are not a summed or final before/after
measurement of this merged revision.

## Shipped work

- Terrain uses stitched adaptive chunk density, mipmapped compressed textures and steep-only
  terrain shadows; the river water mesh covers the river corridor instead of the whole map.
- Scenery uses lower polygon budgets, one-tap baked rock grain and cheaper fog updates. Balanced
  uses one 52 m sun-shadow region without split blending, no prop shadows and high-only decor lights.
- Hero outline meshes retain imported LODs and shadow meshes. Quality changes now propagate to
  units, local lights, fog and the 192 px HUD portrait (20 Hz on balanced, full rate on high).
- Sim snapshots and fountain constants are cached; canopy/unit removals, status updates, HUD hex
  buffers and panel cache keys allocate less. Pool refill thresholds are cached instead of splitting
  every pool key every frame.
- Repeated FX share meshes/materials, local-light counts and ranges are capped, and streak scaling
  uses local axes. Existing loading warm-up still stages models, effects, text and pipelines.

## Integration into the playable build

Merged into `t3/integrate-playable-build`, which adds high-ground tiers, the 14 heroes,
the round-5 fixes, the shop, stash and couriers. Where the pass met those features:

- Terrain: the adaptive chunks stay. A chunk with a cliff or a ramp is never flat enough to
  go half-resolution, so every tier edge keeps full density, and steep chunks keep their
  shadows. Full-resolution chunks of one size share one index buffer.
- Fog: the cheaper updates stay (textures upload only when the grid changed, and only the
  fresh grid is read once a fade is done). The Low preset's single bilinear tap is dropped.
  The tier-aware fog reads four taps per grid to keep its edge on the cliff line and to show
  high ground only to high eyes. One tap would put the edge back on 64-unit cells, so
  `Fog.apply_quality` does nothing.
- Status looks: the flag gate also covers frail and cleave (the newer heroes' looks).
- Sim snapshots: re-read after a step, a change of sim clock, or a player action that
  changes state (`_sim_dirty`: orders, casts, skill points, items, Pearl, wards, buying,
  selling, stash sales, shop goals, courier orders, buyback, the finale).
- Harness: both sides' ablation rows stay, and the shader cuts match the merged terrain and
  fog shaders.

## Frame-time evidence

`before/hitch30.txt` is the latest preserved capture before the in-flight CPU/quality work:

| Window | Load avg start -> end (1 min) | p50 | p99 | max | Frames >=33 ms | >20 ms | GPU avg |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 30 s match | 7.22 -> 4.77 | 16.7 | 17.1 | 18.7 | 0 | 0 | 13.6 ms |
| 15 s teamfight | same run | 16.7 | 17.1 | 18.9 | 0 | 0 | 13.5 ms |

That teamfight recorded one `zone23` pipeline compile, so the capture does not prove zero mid-match
compiles for every effect. The older `../premerge/hitch.txt` did record zero frames over 33 ms in
its 180 s match and 30 s teamfight (max 26.9 ms and 17.3 ms), under a different revision and heavy
background load (18 -> 6 one-minute load average).

No new long GPU ablation or final 180 s windowed run was made for the final cook merge: the machine
was shared and the final verification was explicitly headless-only. Therefore a final shipped GPU
delta, zero-hitches claim for the exact final revision, and after screenshots remain unmeasured.
The six paired `before/{base,lane,midfight}_{asis,asis2}.png` screenshots are retained unchanged.

### Integrated build, one windowed run (a8b0151)

The merged playable build ran once in an off-screen, unfocused 1600x900 window
(`--hitch FILE --seconds 45 --teamfight 15`). It rendered 1920x1080 on balanced, with
vsync off as the recorder now sets it, so these frame times are not capped at 60 fps.
The machine was busy: the 1-minute load average was 6.96 at the start and 5.33 at the end,
and the 5-minute one 21 and 18.

| Window | Frame time avg | p50 | p99 | max | Frames >=33 ms | >20 ms | GPU avg | Compiles |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 45 s match | 10.4 ms (96.5 fps) | 10.3 | 11.1 | 69.3 | 2 | 2 | 10.0 ms | 0 |
| 15 s teamfight (2:03) | 10.5 ms (95.0 fps) | 10.5 | 11.1 | 12.0 | 0 | 0 | 10.1 ms | 0 |

The two frames over 33 ms (69.3 and 34.0 ms) are the recording's 19th and 21st frames, at
0:00. The main thread was on its CPU for only 13-15% of each, and they did no compile,
model, view, sim or heavy script work, so the recorder leaves them unclassified. After them
the match had no frame over 20 ms.

## Final headless verification

- `cargo test --release`: 106 passed, 4 ignored; 6 client tests passed.
- `sh godot/build.sh`: release bridge built successfully.
- Headless probe: `PROBE done: 0 failed`.
- Headless smoke: `SMOKE ending OK`; `SMOKE OK winner=1 time=42:31`, with zero views built outside
  the jungle pools.
