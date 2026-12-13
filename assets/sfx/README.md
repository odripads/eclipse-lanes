# Sound effects and announcer

Generated for Eclipse with ElevenLabs (text-to-sound v3 for effects, eleven_v4 speech with the
library voice "Atlas – The Epic Voice" for the announcer), on the project owner's ElevenLabs plan.
Each clip was trimmed of leading/trailing silence, peak-normalised to -1 dBFS and stored as
16-bit mono 32 kHz WAV.

- Combat: `sword_hit_a/b`, `claw_hit_a/b`, `bow_shot`, `arrow_hit`, `magic_cast`, `magic_hit`,
  `cannon_shot`, `fire_mote`, `tower_shot`, `hero_death`, `creep_death_a/b`, `tower_fall`.
- Spells: `dash`, `blink`, `heal`, `shield`, `quake`, `fire_explode`, `frost`, `meteor`,
  `arrow_rain`, `roots`, `hex`, `wraiths`, `whirlwind`, `roar`, `grenade`, `shadow_strike`,
  `boulder`, `inferno`, `artillery`, `poison`.
- Economy/UI: `coins`, `deny`, `level_up`, `buy`, `ui_click`, `error`, `alarm`, `horn`.
- Ambience: `forest_ambience` (20 s loop).
- Announcer (`vo_*`): first blood, multi-kills (double, triple, massacre, annihilation),
  streaks (bloodlust → total eclipse), streak broken, towers, victory/defeat, welcome, battle start,
  "You have fallen", "Enemy slain".

## Music

`assets/music/menu.ogg` (champion select theme) and `assets/music/battle.ogg` (quiet in-match
loop) are 90 s instrumental tracks from ElevenLabs Music, faded at the ends, peak-normalised and
stored as 44.1 kHz stereo OGG Vorbis.

`src/sound.rs` maps simulation cues to these clips and switches the looped layers per scene.

### Counterplay cues and ducking

Both clients (`src/sound.rs`, `godot/scripts/sfx.gd`) recombine existing clips for three cues:

- Stoneweight pin build-up: a stone grind as a hero's pin count passes each third (Godot
  `boulder` at rate 0.55 then 0.7; 2D a growing `quake` rumble), and a crack when it pins
  (`quake` at rate 1.35; 2D `boulder` over `quake`).
- Nightbound bind breaking early: `blink` (rate 0.6) under a bright `hex` (rate 1.55).
- Gloamwell claimed: ours `level_up` (0.8) over `shield` (0.7), theirs `hex` (0.6) over
  `quake` (1.5). The 2D client has no playback rate, so it layers the clips unshifted.

They follow `Game::counterplay`, so a hero your side can't see makes no sound. Incidental sounds
(attacks, tower shots, creep deaths) duck to 45% for 0.7 s after a big event (a hero or structure
falling, an ultimate, a pin, a broken bind, a claim), easing back over the last half.

New clips that would serve these better than recombinations: a rising stone-grind (pin
build-up, about 1.5 s), a chain snap (bind breaking) and a shrine chime with a low swell (claim).
