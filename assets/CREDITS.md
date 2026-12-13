# Asset credits

Everything in `assets/` was made for Eclipse or is released under an open licence. No asset
comes from, or imitates, any commercial game. The Godot client copies these files into
`godot/assets/game/` (`godot/build.sh`); its own models, textures and procedural assets are
credited in [`godot/assets/CREDITS.md`](../godot/assets/CREDITS.md).

## Sound effects and announcer (`sfx/`)

Generated for Eclipse with ElevenLabs on the project owner's plan: text-to-sound for effects,
speech with the library voice "Atlas – The Epic Voice" for the announcer. Clip list,
processing and format: [`sfx/README.md`](sfx/README.md).

## Music (`music/`)

`menu.ogg` (hero select theme) and `battle.ogg` (in-match loop): instrumental tracks generated
for Eclipse with ElevenLabs Music on the project owner's plan.

## Ability icons (`icons/spells/`)

Painted for Eclipse with ElevenLabs image generation (model gpt-image-2.6-sunburst) on the
project owner's plan: one 2 x 2 sheet per hero, sliced, trimmed and downscaled by
`godot/tools/slice_icons.gd`. The HUD chrome in `icons/ui/` (frames, cooldown mask, glows) is
drawn from code by `godot/tools/bake_ui.gd`.

## Fonts

| File | Font | Licence |
|---|---|---|
| `display.ttf` | Cinzel | SIL Open Font License 1.1 ([`cinzel-OFL.txt`](cinzel-OFL.txt)) |
| `body.ttf` | Manrope | SIL Open Font License 1.1 ([`manrope-OFL.txt`](manrope-OFL.txt)) |

## Models and sprites

- `models/` (heroes, creeps, towers, cores, trees, bushes and other scenery, as `.glb` with
  a `.json` clip sheet): built for Eclipse from code by the project's own `tools/forge`.
- `units/` (2D client sprite atlases with `.txt` sheets): baked from the forge models by
  `tools/forge`.
- `heroes/hero0-2.png` (the 2D client's original hero atlases): pre-rendered from CC0 KayKit
  character models (Kay Lousberg, [kaylousberg.com](https://kaylousberg.com), CC0 1.0).

## App icon

`Eclipse.icns`: the macOS app icon, from the 0.1.0 release.
