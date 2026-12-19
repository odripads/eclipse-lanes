# Eclipse: Godot 3D client

A 3D front-end for Eclipse on Godot 4.8. The match runs in the same Rust simulation as the 2D
client (`src/`), driven through a godot-rust GDExtension (`rust/`, class `SimBridge`). The
2D (macroquad) client stays the fallback; both build the battlefield from one layout.

## Build and run

```sh
sh godot/build.sh                 # Rust bridge (release), copies shared assets, imports
godot --path godot                # play: hero select, then a match
godot --path godot -- --hero 3 --play         # skip the menu
```

`build.sh` copies the shared sfx, music, fonts, hero art, painted key art and forge models
from `../assets` into `assets/game/` (git-ignored) and runs one headless import. Rebuild
after a sim change, or after new forge models land.

## Controls

| Input | Action |
| --- | --- |
| Left click | select a unit and inspect it (panel above the minimap); Esc clears |
| Right click | move / attack the unit under the cursor (an enemy wins over an ally drawn across it; a click on trees or a cliff walks to their near side, and the cursor greys over ground no one can stand on) |
| A + left click | attack-move |
| S / D / H | stop (then idle: attacks what comes near) / hold position (attacks only what is in range; for Vespera with Familiars alive, `D` drops them all into Stone Form) / walk home |
| Q W E R | hold to aim, release (or left click) to cast; right click cancels. Out of range, the hero walks into range first |
| Ctrl + Q W E R | learn the ability |
| B | shop: a tab per shelf (Boots, Attack, Defence, Magic, Support, Consumables), items in Basic, Upgrade and Final rows; left click picks an item and shows what it builds from and a card for each item it builds into (click a card to walk up the tree), right-click or double-click buys it |
| Goal button in the shop (or Tab + left click on an upgrade) | set a quick-buy goal; auto-buy is ON by default and buys each affordable component, with a toast per purchase |
| N, left/right click the quick-buy slot | buy the goal's next part; Shift + right-click clears the goal; AUTO on the slot toggles automatic purchases |
| 1-6 | use the item in that slot, aimed at the cursor (a Watchlight's key shows its planting range ring and a left click plants it; a Lodestar Scroll's aims a teleport, like T) |
| Right click an inventory item, twice, at a shop | sell (stash items: right-click them at the base) |
| C / Shift+C (or the satchel's buttons) | your own courier: bring your stash out / call it home |
| T | aim a Lodestar Scroll: left click a friendly tower or the fountain (world or minimap) to teleport there after a 3 s channel; right click cancels. Stun, silence or any order breaks it |
| Y (or click the banner) while dead | buy back |
| Tab (hold) | scoreboard; with the shop open, no scoreboard: Tab + left click an upgrade sets the quick-buy goal |
| Alt (hold) | attack range |
| Alt + left click (world or minimap) | ping for your team (at most three in five seconds): on an enemy hero or a fight your bots converge and fight, on an enemy structure they group and push it, on your own tower they come to defend it; anywhere else they gather there. A bot that is hurt, channelling or running home finishes that first. Bots ping too when they call a push |
| F1 | tap: centre on the hero; hold: follow it until released (the Follow button resumes smooth follow) |
| Arrows, screen edge, middle drag (or Shift + left drag) | pan |
| Wheel | zoom at the cursor |
| Minimap | left click jumps, right click orders |
| G | quality: balanced / high |
| M, F, Esc | mute, fullscreen, pause |

In the menus: Enter plays, Up/Down choose on the title, 1-0 or the arrows pick a hero (a
number on the title jumps straight to that hero), P toggles practice pace. Esc goes from
hero select back to the title, and quits from the title. Once a match has loaded, a key
or click ends the loading screen's short hold.

## How it fits together

- **Scale.** 1 sim unit = 0.02 m, so the 4800-unit map is 96 m across. World X = sim x, world
  Z = sim y, +Y up. Terrain height is the 2D client's elevation x 1.6.
- **Layout.** `rust/src/layout2d.rs` compiles the 2D client's `src/terrain.rs` unchanged
  (`include!`) and reads `layout()` and `elevation_at()`: river, trails, plateaus, base
  plazas, bridges, lane shrines and every tree, rock and shrub come from one source.
  `rust/src/terrain.rs` (`MapGen`) turns that into heights, splat maps and scatter lists.
- **Height tiers.** Ground heights come from the sim's tiers (`src/tiers.rs`): river bed
  -0.8 m, lanes and jungle 0, base and ledge plateaus 1.92 m, with their cliff faces and
  ramps, so feet stand on the same ground the sim walks. The grid is 640 cells a side,
  warped so the playable square gets 9.4 sim units a cell (the hill skirt is coarse), built
  on every core at load. A 1024² cliff map (face, foot shade, lip, high ground) drives the
  rock strata, shaded cliff foot, pale sunlit lip and warmer, brighter plateau in
  `terrain.gdshader`, so every tier edge reads as a bright line over a dark face and a
  ramp (no lip) as the plain way up; rocks tumble along each cliff's foot and a few
  bushes sit on each lip. The fog pass fogs each
  pixel by its own tier (`SimBridge.tier_map()`), with high ground counting as seen only
  where the team's eyes on high ground or its wards see (the fog grid's luminance), and
  darker (0.92) when unseen.
- **Bridge.** `SimBridge` ticks the sim at 30 Hz and hands GDScript packed snapshots (units
  32 floats a row, missiles 10, zones 12, dots 4), the cue stream (hits, casts, deaths, spell
  impacts, announcer) and newly spawned effects. GDScript interpolates between the last two
  snapshots, so the 3D view is smooth at any frame rate.
- **Scripts.** `main` (app shell), `menu` (title and hero select), `loading` (the match's
  loading screen), `art` (key art: threaded loads, cover-fit drift, scrims), `battle` (match
  loop, input), `world` (terrain, water, foliage MultiMeshes, landmarks), `forest` (bakes the
  forge's trees, bush, rocks and stump into light MultiMesh meshes at start-up),
  `units`/`unit_view` (pooled unit views, animation synced to the sim's attack release), `fx`
  (spells, missiles, zones, statuses), `hud`/`overlay` (HUD and health bars), `camera_rig`,
  `sfx` (audio), `harness` (shots, fps, hitches, smoke), `net`/`lobby`/`net_hud` (online
  play, below).
- **Spell effects** (the standard is `../docs/art.md`). `fx` hands each cast to its hero's file
  (`fx_heroes_a/b/c`, basic attacks in `fx_shots`), which plays ground marks and clusters of
  matter from `fx_kit`: pooled nodes, meshes built once in `fx_meshes`, moved on the GPU by
  `shaders/fx_*`. A new spell look also needs its row in `Fx.WARM`, so nothing is built or
  compiled mid-match. Look at them with `sh tools/offscreen.sh --fixed-fps 30 -s
  tools/fxsheet.gd -- OUT.png` (time strips; `--spell 2:0`, `--grey 1` all area spells in
  greyscale, `--shots 1` basic attacks, `--quality low`).
- **Key art.** The title, hero select, loading and results screens are drawn over the
  painted key art in `../assets/art` (1280x720 JPEGs, imported lossless). `Art` loads each
  one once on ResourceLoader's worker threads: the title and loading art when the app
  starts, the hero splashes when the menu opens. The splashes are freed when a match
  starts and requested again on the way back to hero select. While the menu covers the
  screen, the root viewport skips 3D rendering (`disable_3d`). Hero select crossfades the
  splashes (0.35 s); the hero cards keep the renders of each hero's 3D model. Gradient
  scrims keep the text legible.

The one sim change is a read-only accessor, `Game::preview_target` in `src/sim.rs`, so
the aim indicator can highlight the unit a unit-target cast would hit.

## Online play

Play Online (title screen) hosts or joins a match over ENet, UDP port 24680; players
get through home CGNAT with Tailscale. How to play: [docs/online.md](../docs/online.md).

- **Lockstep.** Every peer runs the whole sim. A player's order is a command
  (`SimBridge.command_bytes`, `src/lockstep.rs`) sent to the host, which closes one turn
  per tick: the orders that arrived, for tick `now + delay`. Every peer applies turn N
  just before stepping tick N and never steps past the last closed turn, so all peers
  apply the same orders at the same ticks. The input delay follows the links: half the
  round trip plus twice its jitter, 2 to 6 ticks, for the worst line (with four clients or
  more, the worst after the slowest quarter). Turns and orders also go out a second time,
  unreliably, so one lost packet costs nothing.
- **Ten players.** Nine clients at most (`MAX_PLAYERS`), with spare connection slots for a
  player who comes back before the old line has timed out. What a client says about a match
  carries its number (`match_id`). Change a message and bump `Net.PROTOCOL`.
- **One order path.** `Battle.issue()` carries every order the player gives. Offline it
  applies the order at once through `SimBridge.exec_command`; online it goes to the host,
  and the sim's answer reaches the same callback when the turn applies. A new kind of
  order needs a command (`Command`, `cmd::*` and `Game::apply_command` in
  `src/lockstep.rs`, plus a `SimBridge.CMD_*` constant). Calling a bridge order such as
  `move_item_slot` straight from a script changes only the local sim, and an online
  match then stops out of sync.
- **Checks.** Every 30 ticks each client sends the host its `state_hash()`; when one
  client differs and another agrees with the host, only the odd one is dropped and can
  rejoin (`NETEVICT` in the log); otherwise the match stops on every peer ("Out of Sync",
  `NETDESYNC`). The sim's
  transcendental maths goes through `libm` (`src/dmath.rs`), so a Mac and a Windows PC
  step bit-identically (`cross_platform_golden_hash` pins the hashes).
- **Drops.** A player who drops is handed to the bots by a Leave command. A peer that falls
  behind is waited for (a "Waiting for" banner) while its `patience` lasts (2.5 s, 5 s with one or
  two clients, won back at 1% of play time) and then fast-forwards. A
  dropped player rejoins with its seat token: the host sends the turn log (packed, in
  paced pieces), the client replays it and a Join command gives the seat back. When the host leaves, every guest
  sees "Host Left".
- **Scripts.** `net` (session, lockstep, transport, UPnP, link simulator), `lobby` (Play
  Online pages), `net_hud` (ping readout, banners, end of session), `net_test` (the
  online tests), `tools/netpeer` (a light player: session and sim, nothing drawn). The handshake compares `SimBridge.build_id()`, a fingerprint of the
  sim sources, which is the same for a macOS and a Windows build of one commit.

```sh
sh godot/tools/nettest.sh [SECONDS]        # two headless peers on localhost, 40±15 ms, 1% loss
sh godot/tools/nettest10.sh [SECONDS]      # ten players on ten different lines, with faults
sh godot/tools/package_friend_build.sh     # Eclipse-macOS.zip + Eclipse-Windows.zip of HEAD
```

`nettest.sh` plays SECONDS of sim time (default 180) with scripted orders on both sides,
then kills the client and checks that a bot takes its hero over: `NETTEST PASSED`.
`nettest10.sh` runs the host, one full client and eight light players in three processes:
they freeze, crash, load slowly, drop together, rejoin, quit and go out of step, then play
a rematch and all vanish at once: `NETTEST10 PASSED`. The package script cross-builds the Windows library (`x86_64-pc-windows-gnu`, mingw-w64)
and exports both platforms with the Godot 4.8 templates (`export_presets.cfg`).

## Quality presets

- **balanced** (default): 3D rendered at 0.75 scale and upscaled with MetalFX spatial on
  Metal (FSR elsewhere), FXAA, one 52 m 2k soft-low sun-shadow region, no prop shadows,
  no SSAO and no water refraction. Decorative lights are high-only, local effect lights are
  capped, and the 192 px live HUD portrait renders at 20 Hz. Built for 60 fps at 1080p on
  an M2 Air. G switches presets and applies the change to existing units and effects.
- **high**: native resolution, 2x MSAA, SSAO, 4k soft-medium shadows, water refraction.
  For screenshots and stronger GPUs.

## Forge models

Any `assets/models/<name>.glb` (plus its `<name>.json` sidecar) replaces the placeholder
for `<name>`; nothing else needs to change. Missing names keep the KayKit placeholders.

- Names: `hero0` .. `hero9`, `creep_dawn_melee`, `creep_dawn_ranged`, `creep_dusk_melee`,
  `creep_dusk_ranged`, `tower_dawn`, `tower_dusk`, `core_dawn`, `core_dusk`; and the
  scenery: `tree_oak`, `tree_birch`, `tree_autumn` (Dawn side), `tree_dusk`, `tree_pine`
  (Dusk side, blended across the river), `bush`, `rock_a`, `rock_b`, `stump`; the jungle:
  `neutral_imp`, `neutral_lynx`, `neutral_shaman`, `neutral_warden`, `neutral_sprite`,
  `neutral_drake` and the river boss `boss_tharvok`. A creature without its model wears a
  Dusk creep's body, reshaped and washed in its colours (`Models.WILD_LOOKS`).
- Sizes: heroes are drawn 1.85x up to 3.9 m, lane creeps 1.6x up to 2.3 m, jungle
  creatures 1.6x up to 2.85 m (so an Elder Drake outsizes the lane creeps), and the boss
  1.6x with no cap (Tharvok's 4.6 m model stands about 7.4 m). Creatures and the boss keep
  the `team_default` paint of their sidecar.
- Tharvok's clips: `idle` (also while he wades), `bite` (his attack), `shockwave` and
  `slam` (his shockwave and bash, on their NEUTRAL_SKILL cues), `roar` (rising, and giving
  up a chase), `death`. Creatures play `cast` on their skills (the Warden's slam, the
  Shaman's mend).
- Scenery models are static meshes drawn thousands of times, so `forest.gd` bakes each once
  at start-up (about 0.6 to 1 s for all nine): welded by position, coloured per corner from
  the baked texture, crown normals rounded, decimated to a budget (trees about 740
  triangles, with a 180-triangle shadow proxy). A missing one falls back to the procedural
  mesh it replaces.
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
bash godot/tools/shoot.sh OUT --select-all --no-smoke   # hero select with each hero's splash
bash godot/tools/shoot.sh --quality high    # screenshot preset
bash godot/tools/shoot.sh --fps --no-shots  # fps in a midlane fight and a teamfight
bash godot/tools/shoot.sh OUT --no-shots --no-smoke --hitch 180   # frame-time recorder
godot --headless --path godot -s tools/probe.gd                   # regression probe
```

`tools/probe.gd` is a headless regression probe for player-facing bugs a critic found:
player casts reach `take_spawned()` at once, only shop rows buy (right-click or
double-click), right-clicking quick-buy purchases (Shift + right-click clears), edge pan
defaults on, hidden enemies can't be picked or seen on the minimap, a unit-target aim
takes the unit under the cursor, and the default camera shows 650 units all round the
hero clear of the HUD at 16:9 and 16:10. Round 3 added: spell previews land where the
cast does (in range, out of range, cancelled; every point, dash and unit-target spell),
clicks on a creep's chest or bar pick that creep among real overlapping models, the
structure rules the inspect panel states are the sim's, every tooltip number and
cooldown equals the sim's, muted or stale announcer lines never play, and overlays take
clicks before the shop rows under them. The `art` section loads all sixteen key art
textures (directly and on worker threads) and checks they are 1280x720 and lossless,
that the menu frees the splashes when a match starts, that the loading screen holds and
skips as stated with 15+ one-line tips, and that every text drawn straight onto the art
(title, loading, hero select over each splash) clears WCAG contrast (4.5:1, or 3:1 from
24 px) against the painting and scrims under it, at 1920x1080 and at an M2 Air's
fullscreen 1920x1248. It prints one `PROBE` line per check and exits non-zero when one
fails.

The screenshot run starts with the front end: `00_title`, `00_menu` (hero select;
`--select-all` shoots `00_select_<hero>` for all ten instead) and `00_loading` (the
match's loading screen, held a moment for the shot). Those and the results screens
(`11_end`, `ending_results`) are also saved at 1280x720 (`<name>_720.png`), the scale a
720p window shows the same layout at, to judge small text.

The smoke match also watches the ending: once a core falls, orders stop, the camera eases
to the core while it collapses (`Battle.FINALE`, 2.2 s), and only then do the results show.
`--shoot DIR --ending` (passed to Godot directly, as in the windowed-run line above) skips
to a core's last seconds, watches them live, and shoots only the ending: `ending_0.4`,
`ending_1.2`, `ending_2.0` and `ending_results`.
The teamfight shot (`07_teamfight`) follows the player's own hero into a clash and waits
until at least four of the clash's visible heroes stand clear of the HUD; fogged enemies
don't count.

Windowed runs stay out of the way. They launch in the background (`open -g`) into a small
window parked off-screen, the window can't take keyboard focus (a temporary `override.cfg`
sets `no_focus`), and a guard hands focus straight back if Godot activates itself. The game
still renders at 1920x1080 inside that window. The smoke match runs `--headless` under
`nice`, and a watchdog stops a hung run. `--foreground` gives a normal window. A run fails
on any script or engine error, or if the smoke match doesn't reach a winner.

`--hitch` plays an autopilot match in real time with the camera on the hero, then jumps to
the first big teamfight and records 30 s more. It writes p50/p90/p99/max, hitches (frames of
33,000 µs or more, counted in whole microseconds) and frames over 20 ms, and, for every frame
over 25 ms, what the client did in it (sim ticks, views spawned, models instantiated,
pipeline compiles, script time per section, the process's context switches) with cause
tags. A hitch with nothing to blame (no compile, model, sim catch-up, script over 8 ms or GPU
over 25 ms) is tagged `unclassified`: the recorder can't tell a descheduled main thread from
a blocked one or from engine work it doesn't time, so it never claims OS preemption. The
summary counts unclassified hitches and how many of them the main thread spent mostly off
its CPU, as a hint. `LOAD` lines before and after the run record the wall-clock time, the
1/5/15-minute load averages and the busiest processes (a one-second `top` sample), so a
busy machine shows in the file itself.

Script sections are timed in wall time and in the main thread's own CPU time (the bridge's
`thread_cpu_usec`). On a busy machine the OS can park Godot's main thread mid-section, so
wall time blames whichever script was running: judge script cost by the CPU columns. `--fps --ablate` switches features off one at a time and prints the GPU time
each saves, including the framing from before round 1.

## Performance

Measured on the M2 Air at 1920x1080, balanced preset, with vsync off so frame times are
real. Every run happened while three forge model bakes were running on the same laptop
(about 6 of 8 cores busy). The raw files are in `perf/`.

Frame times over a 3-minute real-time autopilot match, then 30 s of the first teamfight:

| Run | Load avg | p50 | p99 | max | > 33 ms | > 20 ms | avg fps |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `perf/before`: no pooling, no warm-up | 7.4 to 2.3 | 15.6 | 17.0 | 307.8 | 4 | 27 | 63.5 |
| `perf/after`: pools + loading warm-up | 4.0 to 2.8 | 14.3 | 17.1 | 38.8 | 1 | 22 | 68.6 |
| `perf/premerge`: final code, 4 forge models | 18 to 6 | 13.5 | 15.2 | 26.9 | 0 | 5 | 73.4 |
| same run, teamfight (9:36) | | 14.5 | 16.4 | 17.3 | 0 | 0 | 68.7 |
| `perf/final`: 13 forge models, 0.75 scale | 8.4 to 9.0 | 14.7 | 17.5 | 65.4 | 8 | 64 | 68.2 |
| same run, teamfight (9:36) | | 14.9 | 17.3 | 28.5 | 0 | 3 | 66.6 |

In the "before" run, the long frames came from the client itself: a creep wave building
30 models in one frame (31 ms), and first-use pipeline compiles (35, 37 and 294 ms).
Its 308 ms maximum was an OS stall.
Since the fixes, no long frame coincides with client work: no views spawned, no model
built, no pipeline compiled, at most one sim tick, and about 4 ms of script. In the
`perf/final` run the long frames cluster in two windows (1:31-1:46 and 2:10-2:24). In
several of them the GPU time of an unchanged scene doubles (14 ms to 30 ms) while the
forge bakes render on the same GPU. Without those bakes (the `premerge` run had fewer
running) the same build has no frame over 33 ms.

Steady-state fps (`perf/final/fps.log`): midlane fight 92.4 fps (GPU 10.2 ms, 1% low
86.6); teamfight 70.6 fps (GPU 13.7 ms, 1% low 61.4). Script time per frame: battle
1.4 ms, health bars 0.3 ms, HUD 1.8 ms. The attack animation lands within 13 ms of the
sim's hit on average (36 ms at worst). The loading phase takes 0.3-0.9 s depending on
load.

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

### GPU and allocation pass

The follow-up pass adds stitched adaptive terrain density, river-only water geometry,
steep-only terrain shadows, mipmapped terrain textures, lower scenery polygon budgets,
one-tap baked rock grain and cheaper fog updates. Hero outlines preserve imported mesh
LODs. Repeated FX share resources; quality presets control local lights, unit shadows and
portrait rate. Sim/fountain reads, pool thresholds, status updates, dictionary iteration
and HUD drawing avoid their previous steady-state allocations.

`perf/gpu_pass/README.md` records the paired A/B/A/B methodology, load averages, valid
ablation deltas and excluded harness-error rows. In the quieter teamfight log, balanced's
0.75 scale saves a measured 3.32 ms over native, SSAO-off saves 1.11 ms over enabling it,
and clear water saves 0.56 ms over refraction; these are separate alternatives, not gains
to add together. Soft shadows (+0.45 ms to hard) and glow (+2.02 ms to disabled) stay for
art direction. The latest preserved 30 s match plus 15 s teamfight has zero frames >=33 ms
and 13.6/13.5 ms average GPU, but one teamfight pipeline compile. An older 180 s premerge
run also has zero >=33 ms frames. The exact final cook merge was verified headless only;
no new final 180 s GPU run or after screenshots are claimed.

## Credits

See [`assets/CREDITS.md`](assets/CREDITS.md) for this client's models, textures and
procedural assets, and [`../assets/CREDITS.md`](../assets/CREDITS.md) for the assets shared with
the 2D client (sound, announcer, music, fonts, key art, forge models). Placeholder characters and
buildings: KayKit (CC0).
