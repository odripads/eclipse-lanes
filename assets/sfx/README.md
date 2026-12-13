# Sound effects, voices and announcer

All generated for Eclipse with ElevenLabs on the project owner's ElevenLabs plan:
`eleven_text_to_sound_v3` (and the earlier text-to-sound v3 batch) for effects and ambience,
`eleven_v4` speech with ElevenLabs library voices for the announcer and the heroes, and
`eleven_music_v2_5` for the music in `../music/`.

## First batch (WAV)

Trimmed of leading/trailing silence, peak-normalised to -1 dBFS, 16-bit mono 32 kHz WAV.

- Combat: `sword_hit_a/b`, `claw_hit_a/b`, `bow_shot`, `arrow_hit`, `magic_cast`, `magic_hit`,
  `cannon_shot`, `fire_mote`, `tower_shot`, `hero_death`, `creep_death_a/b`, `tower_fall`.
- Spells: `dash`, `blink`, `heal`, `shield`, `quake`, `fire_explode`, `frost`, `meteor`,
  `arrow_rain`, `roots`, `hex`, `wraiths`, `whirlwind`, `roar`, `grenade`, `shadow_strike`,
  `boulder`, `inferno`, `artillery`, `poison`.
- Economy/UI: `coins`, `deny`, `level_up`, `buy`, `ui_click`, `error`, `alarm`, `horn`.
- Ambience: `forest_ambience` (20 s loop).
- Announcer (`vo_*`, voice "Atlas – The Epic Voice"): first blood, multi-kills (double, triple,
  massacre, annihilation), streaks (bloodlust → total eclipse), streak broken, towers,
  victory/defeat, welcome, battle start, "You have fallen", "Enemy slain", core exposed.

## Second batch (OGG Vorbis, 32 kHz mono)

Effects are trimmed, faded and peak-normalised to -1.5 dBFS. Sounds that repeat keep their
best 2-3 takes as `<name>_1..3.ogg` (a random take plays each time, never the same one twice
in a row); one-off sounds and loops keep one take as `<name>.ogg`.

- River boss Tharvok: `tharvok_roar`, `tharvok_slam_1-3`, `tharvok_shockwave_1-2`,
  `tharvok_bite_1-3`, `tharvok_death_1-3`, `tharvok_pit_amb` (loop).
- Tide Ember and Deep Pearl: `ember_pickup_1-2`, `ember_revive_1-2`, `ember_fade_1-2`, `pearl_1-2`.
- Gloamwell: `gloamwell_rise_1-2`, `gloamwell_claim_1-2`, `favor_1-2`.
- Active items: `charm_1-2`, `wayglass_1-2`, `lantern_1-2`. Watchlight wards: `ward_plant_1-2`,
  `ward_destroy_1-2`.
- Ultimates: `stoneweight_build_1-2`, `stoneweight_crack_1-2` (Grothak), `nightbound_bind_1-2`,
  `nightbound_break_1-2` (Sable).
- Jungle creatures: `imp_`, `lynx_`, `warden_`, `sprite_`, `drake_attack_1-3` and `_death_1-3`,
  `shaman_cast_1-3`, `shaman_death_1-3`; `camp_respawn_1-2`.
- Combat and match: `crit_1-3`, `stun_bash_1-3`, `miss_1-3` (uphill miss), `tower_hit_1-3`,
  `bounty_1-3` (hero-kill gold), `respawn_1-2`, `match_countdown`, `ping_1-2`,
  `ui_shop_open_1-2`, `ui_hover_1-2`.
- Ambience loops (the last 2 s blended into the first for a seamless seam, level-matched to
  `forest_ambience`): `river_amb`, `highground_amb`, `tharvok_pit_amb`.
- Announcer lines (Atlas): `vo_boss_slain_dawn`, `vo_boss_slain_dusk`, `vo_ember_claimed`,
  `vo_ember_revive`, `vo_ember_fades`, `vo_boss_respawn`, `vo_gloamwell_rises`,
  `vo_gloamwell_dawn`, `vo_gloamwell_dusk`, `vo_wilds_awaken`, `vo_highground_siege`,
  `vo_ally_fallen`, `vo_denied`, `vo_comeback`, `vo_thirty_seconds`, `vo_choose_hero`.
- Hero voices, `voice/<hero>/<line>.ogg` for veyra, mordren, aethra, grothak, sable, pyra,
  thorne, grimjaw, morwen, brannoc, kessa, haldor, yselle and wenna (one library voice each),
  24 lines: `spawn1-2`, `move1-2`, `attack`, `kill1-2`, `ult1-2`, `death`, `respawn`, `level`,
  `notready`, `nomana`, `buy`, `lowhp`, `deny`, `laugh`, `thanks`, `boss`, `ember`, `taunt`,
  `firstblood`, `win`. Loudness-normalised to -16 LUFS, peaks at -1 dBFS or below. The four
  newest heroes (recorded separately, see `../CREDITS.md`) also have `cast_q`, `cast_w`,
  `cast_e` and `cast_r` (a copy of `ult1`); the Godot client says the first three when that
  hero casts the spell.

## Music

`assets/music/*.ogg`: 44.1 kHz stereo OGG Vorbis at about 85-105 kbps, leading and trailing
silence trimmed, loudness-matched (median level about -19 dBFS), peaks at -1 dBFS.

`src/sound.rs` (2D client) and `godot/scripts/sfx.gd` (3D client) map simulation cues to these
clips, pick the music for the game phase and speak the player's hero lines.
The 3D client plays every take and track. The 2D client decodes each clip to raw samples at
start-up, so it bundles a lean set: the first two takes of each effect, no area ambience, the
`hero_select`, `laning` and `battle_mid` tracks plus both stingers, and only the player's hero
voice (decoded when the match starts).

### Counterplay cues and ducking

Both clients play three counterplay cues:

- Stoneweight pin build-up: a stone grind as a hero's pin count passes each third (Godot
  `boulder` at rate 0.55 then 0.7; 2D a growing `quake` rumble). When it pins, the pin's own
  cue plays `stoneweight_crack` over a low `quake` (rate 1.35 in Godot).
- Nightbound bind breaking early (the bound hero got away, or Sable fell): `nightbound_break`.
- Gloamwell claimed: ours `gloamwell_claim` with the `favor` swell, theirs a dark `hex` (0.6)
  over `quake` (1.5). The 2D client has no playback rate, so it layers those clips unshifted.

The pin build-up and the bind break follow `Game::counterplay`, so a hero your side can't see
makes no sound. Incidental sounds (attacks, tower shots, creep deaths, creature attacks) duck
to 45% for 0.7 s after a big event (a hero or structure falling, Tharvok slain, a Tide Ember
burning to save its holder, an ultimate, a pin, a broken bind, a claim), easing back over the
last half.

### The jungle: Tharvok, the Tide Ember, the Deep Pearl and the camps

Both clients play the sim's jungle cues through one set of hooks (`on_boss_event`,
`on_neutral_event`, `on_ember_event`, `on_pearl_event`, `on_camp_spawn`); there are no
stand-in clips. The names the jungle branch asked for map onto the generated clips:

| Event (cue) | Clips | Announcer |
| --- | --- | --- |
| Tharvok's bite (`ATTACK_HIT` from him) | `tharvok_bite`; `tharvok_roar` when he starts fighting near the camera after 20 s quiet | |
| His bash, `boss_bash` (`NEUTRAL_SKILL` 3) | `tharvok_slam` + `stun_bash` | |
| His shockwave, `boss_shockwave` (`NEUTRAL_SKILL` 2) | `tharvok_shockwave` | |
| His fall, `boss_death` (`BOSS_SLAIN`, public news) | `tharvok_death` (his `DEATH` cue stays silent) | `vo_boss_slain_dawn` / `_dusk` (for `vo_tharvok_slain`); the slayers' hero says its `boss` line |
| Seen back in his pit (our team's knowledge flips to up) | | `vo_boss_respawn` |
| Ember taken, `ember_pickup` (`PICKUP` 0) | `ember_pickup` | `vo_ember_claimed` (for `vo_ember_taken`); the player's hero says `ember` |
| Ember burns to save its holder, `ember_burn` (`EMBER_SAVE`) | `ember_revive` | `vo_ember_revive` (for `vo_ember_burns`) |
| The holder rises, `ember_revive` (`EMBER_REVIVE`) | `respawn` (the player's hero says `respawn`) | |
| A held Ember runs out (`EMBER_FADE`) | `ember_fade` | `vo_ember_fades` |
| Pearl taken (`PICKUP` 1) | `pearl` (Godot at rate 1.25, softer) | |
| Pearl drunk, `pearl_drink` (`PEARL_USE`) | `pearl` | |
| Pearl broken by a blow, `pearl_break` (`PEARL_BREAK`) | Godot `pearl` at 0.65 under `ward_destroy` at 1.3; 2D `ward_destroy` | |
| Creature attacks | melee (imp, lynx, warden): `<creature>_attack` on the hit; ranged (shaman, sprite, drake): the cry on the shot (the shaman's is `shaman_cast`, lighter), a soft `magic_hit` on the hit | |
| Stone Warden slam, Hollow Shaman mend (`NEUTRAL_SKILL` 0, 1) | `warden_attack` (rate 0.8) + `stun_bash`; `shaman_cast` | |
| Creature deaths | `<creature>_death` | |
| The camps' first fill | | `vo_wilds_awaken` |
| A camp near the camera fills with creatures in sight | `camp_respawn` | |

In Godot the boss music plays while Tharvok fights within 1700 of the camera (struck,
biting, bashing, sending a shockwave) and stops when he falls; `tharvok_pit_amb` fades in
near his pit (to about a third while our team knows the pit is empty). The 2D client has no
boss track or pit ambience: there he drives the fight music.

A rising stone grind for the pin build-up (about 1.5 s) would still serve better than the
pitched `boulder` and `quake`.
