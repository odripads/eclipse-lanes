# Asset credits (3D client)

Everything here is either made for Eclipse or released under CC0 (public domain dedication).
No asset comes from, or imitates, any commercial game.

## 3D models: placeholders until the forge models land (`models/placeholder/`)

| Pack | Author | Licence | Used for |
|---|---|---|---|
| KayKit Adventurers Character Pack 1.0 | Kay Lousberg, [kaylousberg.com](https://kaylousberg.com) | CC0 1.0 | heroes, Dawn creeps (barbarian, knight, mage, rogue, rogue_hooded) |
| KayKit Character Pack: Skeletons 1.0 | Kay Lousberg | CC0 1.0 | Dusk creeps, one hero (skeleton_mage, skeleton_warrior) |
| KayKit Medieval Hexagon Pack 1.0 | Kay Lousberg | CC0 1.0 | towers, cores, rubble, base props (`hex/`) |

Each pack's `LICENSE.txt` states: "License: (Creative Commons Zero, CC0) ... free to use in
personal, educational and commercial projects." Sources: the KayKit GitHub releases
(`KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0`, `...-Skeletons-1.0`,
`KayKit-Medieval-Hexagon-Pack-1.0`). The character `.glb` files were slimmed with
`tools/strip_glb.py` to the 16 animation clips the client uses; nothing else was changed.

## Terrain textures (`textures/`)

From [Poly Haven](https://polyhaven.com), CC0 1.0 ([licence](https://polyhaven.com/license)),
1k albedo + normal maps, recoloured at runtime by `shaders/terrain.gdshader`:

| File | Poly Haven asset |
|---|---|
| `grass_*` | leafy_grass |
| `dirt_*` | dirt_floor |
| `cliff_*` | cliff_side |
| `plaza_*` | cobblestone_floor_01 |
| `pebbles_*` | dry_river_pebbles |

## Made for Eclipse

- Trees, boulders, grass and flowers: procedural meshes (`scripts/flora.gd`).
- Terrain, river, plateaus and scatter: generated in Rust (`rust/src/terrain.rs`).
- Water, foliage, terrain, rock and shield shaders (`shaders/`).
- Spell and combat effects, cursors, ability and item icons: procedural (`scripts/fx.gd`,
  `scripts/cursors.gd`, `scripts/ui.gd`).
- Bridges, lane shrines and fountain wards: procedural (`scripts/landmarks.gd`).
- Forge models (heroes, creeps, towers, the pine): built for Eclipse from code by the
  project's own `tools/forge` (`../assets/models/`, copied in by `build.sh`). Each one
  replaces the matching KayKit placeholder.

## Shared with the 2D client (copied in by `build.sh`, not committed here)

- Fonts: Cinzel and Manrope, SIL Open Font License 1.1 (`../assets/*-OFL.txt`).
- Sound effects, announcer and music: generated for Eclipse with ElevenLabs on the project
  owner's plan (see `../assets/sfx/README.md`).
- Champion card art: `../assets/heroes/`.
- The four newest heroes' voice lines: generated for Eclipse with ElevenLabs speech on the
  project owner's plan (see `../assets/CREDITS.md`), copied with the other voices to
  `assets/game/sfx/voice/`.
- Key art (title screen, loading screen, a splash per hero): generated for Eclipse with
  ElevenLabs image generation on the project owner's plan (see `../assets/CREDITS.md`),
  copied to `assets/game/art/` and imported lossless (no VRAM compression).
