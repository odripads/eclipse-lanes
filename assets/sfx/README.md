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
