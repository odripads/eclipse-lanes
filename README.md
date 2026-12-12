# Eclipse · The Sundered Vale

A small offline 5v5 MOBA built in Rust and Macroquad. Pick a champion, join four bots on Dawn, and push through Dusk's defenses. A match lasts roughly ten minutes in bot simulations.

![Veyra in the middle lane](docs/midlane.png)

## First match

**Practice** is selected by default. It runs at 82% speed and reduces incoming combat damage to your hero by 40%. Enemy fountain damage is halved. Select **Change mode** for Standard at full speed.

Choose **Veyra** and press **Enter**. Your base is in the southwest. Wait for the first wave at eight seconds, then follow it up the diagonal lane. Press **A** over the ground ahead to advance and attack nearby enemies. Aim **Q** through a line of minions, use **W** for speed, and save **E** to escape. **R** unlocks at level six.

Break both towers in one lane to expose the enemy core. Gold diamonds mark protected buildings. Stay behind your minions near towers and avoid the red fountain circle. Destroy the core to win. A red targeting line and alert sound warn you before a tower fires. Move out of range to break its lock. If you die, the recap lists the final hit and the largest sources of damage in the last eight seconds. Kill credit can go to a champion who helped the tower.

| Champion | Q | W | E | R |
| --- | --- | --- | --- | --- |
| Veyra · marksman | Piercing Arrow | Gale Step | Vault | Sky Barrage |
| Mordren · vanguard | Crescent Cleave | Bulwark | Charge | Earthsplitter |
| Aethra · arcanist | Frost Lance | Mending Light | Blink | Starfall |

Hover a spell to see its effect, mana cost and cooldown. Earn gold from last hits, kills, assists, towers and passive income. You share experience with nearby allies. Buy up to six upgrades at home or while waiting to respawn.

## Controls

| Input | Action |
| --- | --- |
| Left or right click on battlefield | Move or focus an enemy |
| A / S | Attack-move toward cursor / stop moving |
| Q W E R | Quick-cast at cursor or activate a self ability |
| H | Walk back to your fountain to heal |
| B then 1–6 | Open the shop and buy an upgrade |
| Minimap | Left click to look, right click to order |
| Screen edges or arrows | Pan freely |
| Shift + left drag or middle drag | Grab the map and move it |
| Space | Recenter and resume smooth follow |
| Scroll / hold left Option or Alt | Zoom / display attack range |
| Hold Tab | Scoreboard |
| M / F | Mute / fullscreen |
| Esc | Close shop, pause a match or quit from champion select |

## Build and play

Install [stable Rust](https://rustup.rs/). On macOS, install the Xcode Command Line Tools. On Debian or Ubuntu, install the native libraries with `sudo apt install build-essential libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev`. On Windows, use the MSVC Rust toolchain and Visual Studio C++ Build Tools.

```sh
git clone https://github.com/odripads/eclipse-lanes.git
cd eclipse-lanes
cargo run --release --locked
```

On macOS, `sh scripts/package-mac.sh` creates a locally signed app and ZIP under `dist/`. The bundle is ad hoc signed and has no Apple notarization. After building, the game runs offline with no account, asset downloads or model server.

## Scope

Version 0.1 has three lanes, three champion kits, six stackable items, full map visibility and rule-based bots. Both teams can field multiple copies of a champion. Scenery is decorative. Online play, fog of war, collision with scenery and jungle camps are future work.

The simulation runs at 30 ticks per second independently of the renderer. Units are pre-rendered 3D sprites. Sound effects, the announcer and the music were generated for the game with ElevenLabs (see [assets/sfx](assets/sfx/README.md)). See [Contributing](CONTRIBUTING.md) for the code guide and test commands.

## License

Code and original art are released under the [MIT license](LICENSE). The bundled [Cinzel](assets/cinzel-OFL.txt) and [Manrope](assets/manrope-OFL.txt) fonts are distributed under the SIL Open Font License 1.1. Manrope is a static instance at weight 600.
