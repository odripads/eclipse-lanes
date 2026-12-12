# Contributing to Eclipse

Try one match, pick one change and open a focused pull request. Bug reports are welcome. Include your OS, champion, lane, approximate match time and the steps that led to the problem.

## Code guide

- `src/contract.rs` defines the map, units and shared state.
- `src/sim.rs` runs movement, combat, economy, waves and bot decisions. Use the seeded match RNG and simulation time for gameplay. Keep graphics and wall-clock time outside this module.
- `src/main.rs` handles input, the fixed timestep, camera, effects and scene transitions.
- `src/art.rs` draws terrain, units and portraits. `src/ui.rs` and `src/hud.rs` draw menus and overlays.
- `src/sound.rs` generates short PCM audio cues.

## Checks

```sh
cargo fmt --check
cargo test --locked -- --nocapture
cargo run --release --locked
```

The tests run without a window. For balance work, run the roster harness: `cargo test --release balance_roster -- --nocapture` plays 200 seeded bot matches across all cores and prints win rate, damage, kills, deaths and casts per hero (`ECLIPSE_ROSTER=400` plays more). It fails if a hero leaves 35–65% wins or a side leaves 43–57%. Include its table in the pull request. A single seed can be misleading. `Game::with_lineup` fixes a lineup when you need to compare two heroes directly.

On a Mac with a display, `ECLIPSE_SMOKE=1 cargo run --release --locked` opens a short automated match and writes six framebuffer captures to the system temporary directory as `vale-*.png`. Review the captures directly. The title must appear above the champion cards, and the minimap must sit at the bottom left. Test normal input separately, including trackpad clicks, minimap navigation, pause and rematch.

## Good starting points

- Improve colorblind readability with distinct team markers.
- Add a replay format for seed, tick and player commands.
- Test frame pacing on older integrated GPUs and document the machine and resolution.

Please use original or compatibly licensed content and include attribution for third-party assets.
