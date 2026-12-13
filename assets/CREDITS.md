# Asset credits

Everything in `assets/` was made for Eclipse or is released under an open licence. No asset
comes from, or imitates, any commercial game. The Godot client copies these files into
`godot/assets/game/` (`godot/build.sh`); its own models, textures and procedural assets are
credited in [`godot/assets/CREDITS.md`](../godot/assets/CREDITS.md).

## Sound effects, voices and announcer (`sfx/`)

Generated for Eclipse with ElevenLabs on the project owner's plan: text-to-sound
(`eleven_text_to_sound_v3`) for effects and ambience loops, speech (`eleven_v4`) with ElevenLabs
library voices for the announcer ("Atlas – The Epic Voice") and the ten heroes' voice lines
(`sfx/voice/<hero>/`). No voice imitates a real person. Clip list, processing and format:
[`sfx/README.md`](sfx/README.md).

## Music (`music/`)

Instrumental tracks generated for Eclipse with ElevenLabs Music (`eleven_music_v2_5`) on the
project owner's plan: `menu_theme`, `hero_select`, `loading`, `laning`, `laning_2`, `jungle`,
`battle_mid`, `battle_late`, `siege`, `boss` (loops) and the `victory` / `defeat` stingers.

## Key art (`art/`)

`menu.jpg` (title screen), `loading.jpg` (match loading screen) and the ten hero splashes
(`veyra.jpg` ... `brannoc.jpg`, hero select): painted key art generated for Eclipse with
ElevenLabs image generation (the gpt-image-2.6-sunburst model) on the project owner's plan.
Delivered as 1280x720 PNGs and encoded here as progressive 4:4:4 JPEG (libjpeg-turbo,
quality 86-92, each under 300 KB). Both clients use them: Godot copies them in through `godot/build.sh`,
and the 2D client embeds them (`src/keyart.rs`).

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
