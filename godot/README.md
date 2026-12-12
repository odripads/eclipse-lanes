# Eclipse: Godot 3D client

A 3D front-end for Eclipse on Godot 4.8. The match runs in the same Rust simulation as the 2D
client (`src/`), driven through a godot-rust GDExtension (`rust/`, class `SimBridge`). The
2D (macroquad) client stays the fallback; both build the battlefield from one layout.

## Build and run

```sh
sh godot/build.sh                 # Rust bridge (release), copies shared assets, imports
godot --path godot                # play: champion select, then a match
godot --path godot -- --hero 3 --play         # skip the menu
```

`build.sh` copies the shared sfx, music, fonts, hero art and forge models from `../assets`
into `assets/game/` (git-ignored) and runs one headless import. Rebuild after a sim change,
or after new forge models land.

## Controls

| Input | Action |
| --- | --- |
| Right click | move / attack the unit under the cursor |
| A + left click | attack-move |
| S / H | stop / walk home |
| Q W E R | hold to aim, release to cast (quick cast); right click cancels |
| Ctrl + Q W E R | learn the ability |
| B, then 1-6 | shop, buy |
| Tab (hold) | scoreboard |
| Alt (hold) | attack range |
| Space | centre on the hero and follow |
| Arrows, screen edge, middle drag (or Shift + left drag) | pan |
| Wheel | zoom at the cursor |
| Minimap | left click jumps, right click orders |
| G | quality: balanced / high |
| M, F, Esc | mute, fullscreen, pause |

## How it fits together

- **Scale.** 1 sim unit = 0.02 m, so the 4800-unit map is 96 m across. World X = sim x, world
  Z = sim y, +Y up. Terrain height is the 2D client's elevation x 1.6.
- **Layout.** `rust/src/layout2d.rs` compiles the 2D client's `src/terrain.rs` unchanged
  (`include!`) and reads `layout()` and `elevation_at()`: river, trails, plateaus, base
  plazas, bridges, lane shrines and every tree, rock and shrub come from one source.
  `rust/src/terrain.rs` (`MapGen`) turns that into heights, splat maps and scatter lists.
- **Bridge.** `SimBridge` ticks the sim at 30 Hz and hands GDScript packed snapshots (units
  32 floats a row, missiles 10, zones 12, dots 4), the cue stream (hits, casts, deaths, spell
  impacts, announcer) and newly spawned effects. GDScript interpolates between the last two
  snapshots, so the 3D view is smooth at any frame rate.
- **Scripts.** `main` (app shell), `battle` (match loop, input), `world` (terrain, water,
  foliage MultiMeshes, landmarks), `units`/`unit_view` (pooled unit views, animation synced
  to the sim's attack release), `fx` (spells, missiles, zones, statuses), `hud`/`overlay`
  (HUD and health bars), `camera_rig`, `sfx` (audio), `harness` (shots, fps, hitches, smoke).

The one sim change is a read-only accessor, `Game::preview_target` in `src/sim.rs`, so
the aim indicator can highlight the unit a unit-target cast would hit.

## Quality presets

- **balanced** (default): 3D rendered at 0.8 scale and upscaled with MetalFX spatial on
  Metal (FSR elsewhere), FXAA, 2k soft-low sun shadows, no SSAO, no water refraction.
  Built for 60 fps at 1080p on an M2 Air.
- **high**: native resolution, 2x MSAA, SSAO, 4k soft-medium shadows, water refraction.
  For screenshots and stronger GPUs.

## Forge models

Any `assets/models/<name>.glb` (plus its `<name>.json` sidecar) replaces the placeholder
for `<name>`; nothing else needs to change. Missing names keep the KayKit placeholders.

- Names: `hero0` .. `hero9`, `creep_dawn_melee`, `creep_dawn_ranged`, `creep_dusk_melee`,
  `creep_dusk_ranged`, `tower_dawn`, `tower_dusk`, `core_dawn`, `core_dusk`; and
  `tree_pine` for the forest (the pines the 2D layout places).
- glTF binary in metres, +Y up, facing +Z, feet at the origin, one skinned mesh.
- Clips: `idle`, `run`, `attack`, `cast` (optional; `attack` stands in), `death`; towers
  and cores `idle`, `attack`, `destroyed`.
- Materials named `body` and `team`. The `team` material is authored grey; the client sets
  its colour to Dawn `(0.12, 0.72, 0.68)` or Dusk `(0.85, 0.16, 0.14)` at runtime.
- Sidecar `<name>.json`: `clips`, each with a `name` and a `release`: the seconds into the
  clip at which the hit or spell lands, so the swing meets the sim's damage tick. `height`
  and `scale` are read but not needed: the mesh is used as authored, in metres, and
  characters (not buildings) are drawn 1.25x for readability at RTS camera distance.
- Every model is loaded, instanced and drawn once during the loading phase, so a forge
  model never loads or compiles mid-match.

## Harness: screenshots, fps, hitches, smoke

```sh
bash godot/tools/shoot.sh                   # shots into shots/latest, then a headless smoke match
bash godot/tools/shoot.sh --quality high    # screenshot preset
bash godot/tools/shoot.sh --fps --no-shots  # fps in a midlane fight and a teamfight
bash godot/tools/shoot.sh OUT --no-shots --no-smoke --hitch 180   # frame-time recorder
```

Windowed runs stay out of the way. They launch in the background (`open -g`) into a small
window parked off-screen, the window can't take keyboard focus (a temporary `override.cfg`
sets `no_focus`), and a guard hands focus straight back if Godot activates itself. The game
still renders at 1920x1080 inside that window. The smoke match runs `--headless` under
`nice`, and a watchdog stops a hung run. `--foreground` gives a normal window. A run fails
on any script or engine error, or if the smoke match doesn't reach a winner.

`--hitch` plays an autopilot match in real time with the camera on the hero, then jumps to
the first big teamfight and records 30 s more. It writes p50/p90/p99/max, frames over 33 ms
and 20 ms, and, for every frame over 25 ms, what the client did in it (sim ticks, views
spawned, models instantiated, pipeline compiles, script time per section).

## Performance

PERF_PLACEHOLDER

Hitch fixes:

- **Creep views are pooled.** 30 melee and 20 ranged views per team are built before the
  match, parked on death and reused. The pool refills at most one view per frame.
- **Loading phase ("Preparing the Vale...").** Before the clock starts it stages every
  model for both teams, fires every spell, missile, zone and status effect once off
  screen, and draws the shop, scoreboard and banners. That compiles each pipeline and
  rasterises each glyph before play.
- **Banners are drawn at one glyph size and scaled with a transform.** Animating the font
  size used to rasterise new glyphs mid-match.
- **Sim catch-up is capped** at 10 ticks a frame with dt at most 0.1 s. Frames never ran
  more than 3 ticks.

## Credits

See `assets/CREDITS.md`. Placeholder characters and buildings: KayKit (CC0).
