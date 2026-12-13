# Icons

- `spells/<hero>.png`: painted ability icons, one 256 x 256 sheet per hero (the hero's name
  in lower case): four 128 px cells, Q top-left, W top-right, E bottom-left, R bottom-right.
  `godot/tools/slice_icons.gd` makes them from the 2 x 2 source paintings and writes
  `fingerprints.json`, which the probe checks every cell against. A hero without a sheet keeps
  its procedural glyphs, so new heroes need no code change: add `<name>.png` here.
- `items/<item>.png` (optional): a painted icon for one item, square, named after the item in
  lower case with spaces as underscores and other punctuation dropped (`ember_blade.png`). It
  replaces that item's procedural illustration in both clients.
- `ui/`: HUD chrome baked from code by `godot/tools/bake_ui.gd`: the ability and ultimate
  frames, a neutral frame tinted per item tier, the cooldown sweep mask, a glow, a ring, a
  sheen and the empty slot.

Both clients read this folder: the 2D client embeds it (`build.rs`), and `godot/build.sh`
copies it into the Godot project.
