# Eclipse hero roster

Ten heroes, all original. Every match fields all ten: the player picks one and the other nine are
dealt to the bots (four allies, five enemies), so no hero ever appears twice. The deal is a
splitmix64 shuffle of the match seed, so the same seed always gives the same lineup
(`Game::with_seed`); `Game::with_lineup` fixes one by hand. Index order below is the hero id used
in code (`Kind::Hero(id)`).

Numbers are what the sim runs. Values are listed rank 1 → 4 (rank 1 → 3 for R, learned at levels
6/11/15). "AP" is ability power: 35 per Astral Orb. "ATK" is the hero's current attack
damage. Ranges are world units (the map is 4800 across, a hero is ~60 units wide, melee range is
150–160). Mana / cooldown follow each spell name.

Visual notes are the brief for the C++ asset forge (`tools/forge`). Every hero needs a silhouette
you can recognise from a 70-pixel-tall sprite at a glance: one big shape idea per hero (hat, horns,
hood, shield, giant weapon, size). Palettes avoid pure team colours (teal `#21CDBE` for Dawn,
red `#EE4D56` for Dusk), because the team ring under the feet carries team identity. Until the
forge delivers heroes 3–9, the macroquad client draws them on the closest legacy body (archer,
warrior or mage) in their own tint and size, with an emblem portrait.

Animations every hero needs: `idle` (loop), `run` (loop), `attack` (one swing or shot, with the
release frame marked), `cast` (spell gesture, release frame marked), `death` (falls and stays down).

## Base stats

| # | Hero | Role | HP (+/lvl) | Attack (+/lvl) | Range | Speed | Mana (+/lvl) | Attack period | Attack point / backswing | Projectile | Damage taken |
| - | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | Veyra | Marksman | 540 (+85) | 50 (+4.5) | 550 | 330 | 300 (+35) | 0.80 s | 0.30 / 0.40 | 1200 | 100% |
| 1 | Mordren | Vanguard | 640 (+86) | 49 (+3.3) | 160 | 320 | 260 (+25) | 0.90 s | 0.35 / 0.35 | melee | 103% |
| 2 | Aethra | Arcanist | 470 (+76) | 40 (+3) | 500 | 325 | 420 (+45) | 0.90 s | 0.45 / 0.35 | 900 | 95% |
| 3 | Grothak | Initiator | 700 (+96) | 58 (+3.8) | 150 | 310 | 280 (+28) | 1.05 s | 0.50 / 0.45 | melee | 97% |
| 4 | Sable | Assassin | 640 (+100) | 63 (+6.2) | 150 | 350 | 260 (+26) | 0.68 s | 0.25 / 0.30 | melee | 100% |
| 5 | Pyra | Nuker | 555 (+88) | 43 (+3.2) | 575 | 320 | 440 (+48) | 0.95 s | 0.40 / 0.45 | 1000 | 98% |
| 6 | Thorne | Warden | 630 (+98) | 52 (+3.8) | 550 | 320 | 400 (+42) | 0.95 s | 0.40 / 0.40 | 950 | 92% |
| 7 | Grimjaw | Berserker | 780 (+120) | 72 (+6.6) | 155 | 340 | 230 (+22) | 0.80 s | 0.35 / 0.35 | melee | 92% |
| 8 | Morwen | Hexer | 555 (+87) | 44 (+3.3) | 550 | 315 | 420 (+45) | 0.95 s | 0.45 / 0.40 | 900 | 91% |
| 9 | Brannoc | Artillery | 620 (+97) | 52 (+4.2) | 575 | 300 | 300 (+32) | 1.00 s | 0.45 / 0.45 | 850 | 92% |

"Damage taken" is a hidden sturdiness multiplier for the melee frames. Attack point and backswing
scale with attack speed; damage lands (melee) or the projectile leaves (ranged) at the attack point.

## Status effects

All of them live in `Game.inner.ex[unit]` as countdown timers (seconds) and are drawn by the
client from there.

| Status | Field | Rule |
| --- | --- | --- |
| Stun | `stun` | No moving, attacking or casting; cancels an attack windup and breaks a channel. |
| Root | `root` | No moving and no mobility spells (dashes, blinks, leaps); attacks and other spells work. |
| Silence | `silence` | No casting; attacks still work. Breaks a channel. |
| Slow | `slow`, `slow_pct` | Move speed × (1 − pct). The strongest active slow wins. |
| Knockback | `knock`, `knock_t` | Shoved along a vector over 0.25 s, stunned meanwhile. |
| Haste | `haste`, `haste_ms`, `haste_as` | Bonus move speed and attack speed fractions. |
| Shield | `shield`, `shield_t` | Absorbs damage first. |
| Armour | `armor`, `armor_t`, `thorns` | Basic attacks only: damage × (1 − 0.06a / (1 + 0.06a)); melee attackers take `thorns`. |
| Invisibility | `invis`, `ambush` | Cannot be auto-acquired, clicked, attack-ordered, spell-targeted or chosen by bots, creeps or towers; an attack windup on it is cancelled. Area spells still hit. Casting or attacking reveals; the first attack adds `ambush` damage. |
| Venom | `venom`, `venom_dps` | While active, each attack poisons (3 s DoT) and slows 15%. |
| Frenzy | `frenzy`, `lifesteal` | Attacks heal for that fraction of damage. |
| Rage | `rage`, `rage_dmg` | Bonus attack damage, +15% move speed, 20% less damage taken, immune to slows and roots. |
| Whirlwind | `spin` | Cannot attack; moves toward its order target. |
| Channel | `channel`, `channel_slot` | Holds the hero still; ends early on any order, stun or silence (and its zone ends with it). |
| Bound (Nightbound) | `mark`, `mark_src`, `mark_base`, `mark_amp`, `mark_steps`, `mark_cd` | The binder's basic attacks on this hero deal `mark_amp` more. When it gets more than 300 from her and she can move, she steps behind it and strikes for `mark_base` (`mark_steps` times, 0.5 s apart). Snaps when she dies, loses sight of it or it gets 1000 away. |
| Weight (Stoneweight) | `weight`, `weight_t` | Seconds spent in heavy ground so far; a pulse missed while outside starts it over. |
| Damage over time | `dot` (+ `inner.dots`) | Ticks every 0.5 s; the same kind from the same source refreshes instead of stacking. |
| Summon | `owner`, `expire` | Fights for its owner (follows, takes its attack target, leashes at 1100), vanishes at `expire` without a bounty; a kill of it pays 25 gold / 40 xp. |

Lasting areas are `inner.zones`, travelling spells `inner.missiles`, delayed strikes
`inner.pending`. Their `kind` is the `Fx` kind that draws them (see `contract::Fx`).

---

## 0 · Veyra, the Gale Marksman — ranged, agility carry
- **Look:** lean hooded ranger. Forest-green hooded cloak falling to the knees, leather bracers,
  quiver on the back, a long recurve bow (taller than her torso). Hood is the silhouette.
  Palette: moss green, tan leather, brass, pale skin.
- **Attack:** arrow (projectile 1200). Range 550.
- **Q Piercing Arrow** (50 / 6 s) – line 900 long, hits every enemy on it: 110/170/230/290
  + 0.9 AP + 0.5 ATK.
- **W Gale Step** (60 / 14 s) – +40% move and attack speed for 3/3.5/4/4.5 s.
- **E Vault** (40 / 11 s) – dash 300/350/400/450 toward the cursor.
- **R Sky Barrage** (120 / 60 s) – **channel** up to 3 s: arrows rain on a 300 radius up to 1000
  away, 75/110/145 + 0.25 AP every 0.5 s and a 30% slow. Moving, a stun or a silence ends it.
- *Changed from the draft:* R is a channel (counterplay: stun her); Q line is 900 and scales with
  her attack; E grows with rank.

## 1 · Mordren, the Iron Vanguard — melee, strength tank
- **Look:** armoured knight. Full-face great helm with a crest, broad pauldrons, kite shield on the
  left arm, longsword. Palette: steel grey, dark blue tabard, gold trim.
- **Attack:** sword slash. Range 160.
- **Q Crescent Cleave** (40 / 5 s) – every enemy within 270 takes 100/155/210/265 + 0.8 AP
  + 0.5 ATK; heals 10% of the damage dealt.
- **W Bulwark** (50 / 14 s) – absorb 120/190/260/330 + 1.2 AP damage for 4 s.
- **E Charge** (50 / 12 s) – leap up to 450, then 80/130/180/230 + 0.6 AP and a 0.8/1/1.2/1.4 s stun
  within 170 of the landing.
- **R Earthsplitter** (120 / 70 s) – quake within 380: 300/450/600 + 1.4 AP and a 1.25/1.5/1.75 s
  stun.
- *Changed from the draft:* Q is a full circle (simpler to aim for bots and players) and heals 10%,
  not 30%; E range 450 and radius 170; R numbers raised, stun shortened.

## 2 · Aethra, the Star Arcanist — ranged, intelligence caster/support
- **Look:** small mage with an enormous wide-brimmed pointed hat (the silhouette), long robe,
  glowing staff topped with a crystal. Palette: deep violet, midnight blue, gold buckles,
  white-cyan glow.
- **Attack:** magic bolt (projectile 900). Range 500.
- **Q Frost Lance** (60 / 5 s) – blast 150 radius up to 800 away: 95/155/215/275 + 1.1 AP and
  25% slow for 1.5 s.
- **W Mending Light** (70 / 15 s) – heals herself and allied heroes within 500 for
  65/105/145/185 + AP.
- **E Blink** (60 / 13 s) – teleport 400/450/500/550 toward the cursor.
- **R Starfall** (150 / 75 s) – after 0.8 s a meteor hits a 320 radius up to 900 away:
  420/630/840 + 2 AP.
- *Changed from the draft:* Q radius 150 (was 220), R 320 radius after 0.8 s, mana costs raised.

## 3 · Grothak, the Living Mountain — melee, strength initiator
- **Look:** hulking stone golem, twice as wide as a human, hunched, huge fists, moss and small
  crystals on the shoulders, glowing amber cracks in the chest. Slow, heavy movement.
  Palette: granite grey-brown, moss green, amber glow.
- **Attack:** two-fisted slam. Range 150. Slow, heavy (1.05 s, 0.5 s attack point).
- **Q Boulder Toss** (90 / 13 s) – hurls a boulder (missile, 900/s) at an enemy within 700:
  80/140/200/260 + 0.8 AP and a 1/1.2/1.4/1.6 s stun when it lands.
- **W Granite Skin** (60 / 16 s) – +8/12/16/20 armour for 5 s; melee attackers take 20/30/40/50
  per hit.
- **E Tremor** (70 / 9 s) – enemies within 300 take 60/100/140/180 + 0.6 AP and are slowed 40% for
  2 s.
- **R Stoneweight** (150 / 80 s) – the ground in a 400 radius up to 800 away turns heavy for 3 s.
  Enemies in it are slowed 20%, rising to 50% the longer they stay; one that stays 1.5 s in a row
  is pinned: a 1.5/1.75/2 s stun and 260/370/480 + 1.2 AP, once. Stepping out starts its count
  over, so heroes at the edge walk free while those caught deep or held in place do not.
- *Changed from the draft:* thorns scale with rank (20 → 50). R was a delayed rockfall that stunned
  everyone under it; it is now a zone you must escape, which rewards follow-up control and gives
  the other side a way out.

## 4 · Sable, the Veiled Blade — melee, agility assassin
- **Look:** slender assassin, dark purple wrapped leathers, long trailing scarf, half mask,
  a curved dagger in each hand, crouched stance. Palette: plum, charcoal, silver blades,
  violet glow on the blades.
- **Attack:** quick double slash. Range 150. Fast (0.68 s, 0.25 s attack point).
- **Q Shadow Step** (70 / 9 s) – blink behind an enemy within 700 and strike it for
  90/140/190/240 + 0.8 AP + 0.6 ATK, then keep attacking it.
- **W Smoke Veil** (60 / 15 s) – shed slows and turn **invisible** for 3/3.5/4/4.5 s with +25% move
  speed; the first attack out of it ambushes for +60/100/140/180 + 0.5 AP.
- **E Venom Edge** (40 / 12 s) – for 6 s her attacks poison (30/42/54/66 + 0.1 AP per second for
  3 s) and slow 15%.
- **R Nightbound** (120 / 70 s) – step behind an enemy hero within 600 and strike it for
  150/225/300 + 0.6 AP + 0.6 ATK, then bind it for 4 s: her attacks on it deal 25/35/45% more, and
  whenever it gets more than 300 away she steps behind it again and strikes for 110/160/210 +
  0.4 AP + 0.6 ATK (up to 3 times, 0.5 s apart). Stuns, roots, knockbacks and casting hold her
  in place; the bind snaps if she dies, loses sight of the hero or it gets 1000 away. Roots stop
  the cast.
- *Changed from the draft:* W is invisibility with an ambush instead of evasion (the sim has no
  evasion, and stealth gives her a unique play pattern and a counter in area damage); venom hits
  harder so a melee assassin keeps up in bot hands. R was a delayed detonation; it is now a chase
  tool that punishes running and rewards disabling her.

## 5 · Pyra, the Ember Witch — ranged, intelligence nuker
- **Look:** witch in layered red-orange robes, wild hair rendered as flame (the silhouette), a
  burning orb floating above her open hand, bare arms with ember tattoos.
  Palette: crimson, burnt orange, charcoal, yellow-white flame core.
- **Attack:** fire mote (projectile 1000). Range 575.
- **Q Fireball** (80 / 7 s) – fireball (missile, 1100/s) to a point up to 900 away, explodes in 220:
  95/155/215/275 + AP.
- **W Ignite** (90 / 12 s) – sets a 250 radius up to 700 away on fire for 4 s: 30/45/60/75 + 0.2 AP
  per second.
- **E Flame Dash** (60 / 14 s) – dash 400 leaving a burning trail (90 wide) for 3 s:
  20/30/40/50 + 0.15 AP per second.
- **R Inferno** (160 / 70 s) – ring of fire within 450: 280/420/560 + 1.5 AP and 30% slow for 2.5 s.
- *Changed from the draft:* small number tuning only.

## 6 · Thorne, the Grove Warden — ranged, intelligence support
- **Look:** druid with tall antlers (the silhouette), bark-plated shoulders, cloak of leaves and
  moss, gnarled wooden staff sprouting leaves, a fox tail of foliage. Palette: bark brown, leaf
  green, autumn gold, soft green glow.
- **Attack:** seed thorn (projectile 950). Range 550.
- **Q Entangle** (80 / 11 s) – root an enemy within 650 for 1.2/1.6/2/2.4 s; it takes
  20/30/40/50 + 0.2 AP per second while rooted.
- **W Wild Growth** (90 / 16 s) – a grove follows her for 5 s: allied heroes (and her sentinel)
  within 450 regenerate 20/32/44/56 + 0.2 AP per second.
- **E Grove Sentinel** (100 / 30 s) – summon a treant up to 400 away for 25 s:
  380/520/660/800 + 2 AP health, 22/32/42/52 + 0.3 AP per hit. Recasting replaces it.
- **R Wrath of the Grove** (150 / 75 s) – every enemy within 600 takes 200/300/400 + 1.2 AP and is
  rooted 1.5/2/2.5 s.
- *Changed from the draft:* E is a summon instead of a bramble field (Pyra and Morwen already own
  lasting damage areas; a guardian that tanks towers makes Thorne a distinct pusher).

## 7 · Grimjaw, the Red Berserker — melee, strength carry
- **Look:** broad-shouldered tusked brute, grey-green skin, red war paint, mohawk, fur mantle,
  a single-bladed axe in each hand, bare chest with scars. Palette: grey-green skin, rust red,
  dark fur brown, iron.
- **Attack:** axe chop. Range 155.
- **Q Whirlwind** (90 / 12 s) – spins for 2 s: 18/28/38/48 + 0.1 AP every 0.25 s to enemies within
  250. He cannot attack while spinning but keeps full speed.
- **W Battle Fervor** (50 / 14 s) – +50/65/80/95% attack speed and 30/35/40/45% lifesteal for 5 s.
- **E Leap** (60 / 12 s) – jump up to 550; enemies within 200 of the landing take 100/150/200/250
  + 0.5 AP.
- **R Red Tempest** (100 / 60 s) – for 8 s: +50/75/100 attack damage, +15% move speed, 20% less damage
  taken, immune to slows and roots.
- *Changed from the draft:* no self-slow on Whirlwind; Battle Fervor and Red Tempest much stronger
  and Red Tempest adds speed, root immunity and damage reduction (without them a melee carry lost too many
  bot teamfights); the size growth is left to the renderer.

## 8 · Morwen, the Grave Hexer — ranged, intelligence disabler
- **Look:** tall gaunt necromancer in tattered black-green robes with a deep cowl (no face, two
  green eyes), bone collar, a staff topped with a horned skull, three small skulls orbiting her.
  Palette: black, bone, sickly green glow.
- **Attack:** soul bolt (projectile 900). Range 550.
- **Q Soul Drain** (75 / 7 s) – soul bolt (missile, 1000/s) at an enemy within 700:
  90/145/200/255 + 0.9 AP, heals her for half the damage dealt.
- **W Hex** (90 / 14 s) – an enemy within 600 is silenced and slowed 50% for 1.5/2/2.5/3 s.
- **E Grave Chill** (80 / 10 s) – frost a 300 radius up to 750 away: 60/95/130/165 + 0.8 AP, then a
  chill field lingers 3 s and slows 40%.
- **R Wraith Swarm** (150 / 70 s) – for 6 s wraiths around her (500) strike the nearest visible
  enemy hero (else any enemy) every 0.5 s for 50/70/90 + 0.3 AP.
- *Changed from the draft:* E leaves a lingering chill field; R strikes slightly harder.

## 9 · Brannoc, the Thunder Engineer — ranged, agility/strength artillery
- **Look:** stout dwarf, very short and wide, huge braided ginger beard, brass goggles on a leather
  cap, mechanical brass arm, an oversized blunderbuss/hand-cannon (the silhouette), backpack with
  a pipe. Palette: brass, copper, ginger, leather brown, soot black.
- **Attack:** cannon shot (projectile 850). Range 575. Slower attack.
- **Q Scatter Shot** (70 / 8 s) – cone 500 long, 60° wide: 70/115/160/205 + 0.8 AP and a 160
  **knockback**.
- **W Clockwork Grenade** (90 / 13 s) – lob (missile) to a point up to 750 away, lands after 0.5 s:
  220 radius, 60/100/140/180 + 0.7 AP and a 0.7/0.8/0.9/1 s stun.
- **E Rocket Boots** (60 / 13 s) – dash 500 toward the cursor.
- **R Big Bertha** (150 / 70 s) – shell a point up to 2500 away: after 1.5 s, 300 radius,
  250/375/500 + 1.5 AP. Bots fire it at clumps of two or more heroes, or at a hero below 40%.
- *Changed from the draft:* Q knocks back (his signature, and the roster's only displacement);
  Q damage lowered; grenade stun scales.

## Bots

Each hero has a usage table in `src/laning.rs` (`BOT_USE`): stuns and roots go on fleeing or
diving heroes, area spells on clumps of two or more, heals on allies under 55%, channels and
ultimates in fights (two heroes clustered, or a target under 55%), escapes when chased while low,
Smoke Veil to close a gap, Grove Sentinel when sieging, Big Bertha across the map. Skill builds
(`BUILD`) and item plans (`PLAN`) are per hero.

## Balance

Seeded bot-vs-bot matches (`cargo test --release balance_roster -- --nocapture`; set
`ECLIPSE_ROSTER=800` for more). 800 matches with the jungle and Tharvok: all decided, Dawn 386 /
Dusk 414, length 664–1659 s (average 1068 s, about 18 minutes; p10 871 s, p90 1268 s). Towers have
3600 / 4600 HP (outer / inner) and cores 8000. The Gloamwell rises 8.4 times a match; each side
claims it about 4.1 times, 3.3 claims a match are fought over, and both sides claim it in 96% of
matches. Bots use the Charm 14.4, the Shard 9.5 and the Lantern 6.6 times a match.

The jungle: heroes last-hit 253 creatures a match (lane creeps and towers kill 25 more, mostly
pulled camps); bots pull 2.8 times and stack 0.25 times a match (1.0 stacks counting every
source). Tharvok falls 0.63 times a match, in 63% of matches; the first kill comes at 16:03
(p10 15:26, p90 17:45). An Ember is taken 0.60 times a match, 88% by a core, and burns (raises
its holder) 0.30 times. Few matches last long enough for his second fall, so Deep Pearls are rare.

Every team fields two cores (its first two by farm priority: the carries Veyra, Sable and Grimjaw,
then the nukers and fighters, then the supports), an offlaner and two supports, whatever it drew.
Cores farm the jungle once the laning stage is over and take the Ember; supports pull and stack.

| Hero | Win % | Damage / match | Kills / match | Deaths / match | Casts / match | Charm / Shard / Lantern held % | Jungle last hits / match |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Veyra | 53.2 | 118594 | 5.1 | 3.5 | 103 | 58 / 0 / 16 | 60.8 |
| Mordren | 54.8 | 63116 | 5.5 | 4.9 | 78 | 26 / 0 / 17 | 17.7 |
| Aethra | 45.4 | 78976 | 4.0 | 6.0 | 113 | 54 / 0 / 25 | 6.9 |
| Grothak | 48.9 | 44329 | 3.2 | 5.9 | 74 | 21 / 32 / 0 | 11.8 |
| Sable | 56.1 | 75067 | 9.3 | 3.0 | 54 | 59 / 31 / 0 | 52.0 |
| Pyra | 48.0 | 107266 | 4.2 | 5.5 | 116 | 64 / 0 / 14 | 22.8 |
| Thorne | 49.8 | 34340 | 3.3 | 5.6 | 67 | 18 / 0 / 20 | 5.3 |
| Grimjaw | 52.5 | 92857 | 6.2 | 3.0 | 65 | 58 / 32 / 0 | 54.0 |
| Morwen | 45.8 | 54422 | 3.5 | 6.1 | 93 | 33 / 1 / 17 | 4.8 |
| Brannoc | 45.6 | 72637 | 3.4 | 4.4 | 84 | 28 / 0 / 18 | 16.5 |

Over 800 matches the spread is 45.4 (Aethra) to 56.1% (Sable). The jungle first pushed the
farming carries up (Sable 62%) and the supports down; the fixed two-core split per team and small
sturdiness changes (Sable, Mordren and Grimjaw take more damage; Aethra, Pyra, Morwen and Brannoc
less) brought them back. The table before the jungle (800 matches) ran from 44.8 (Aethra) to
56.5% (Sable).
Damage counts everything (creeps and structures too), so casters with area farming spells lead
it. At 400 matches one hero's win rate carries about ±2.5% noise; the test fails if any hero
leaves 35–65% or a side leaves 43–57%.

---

## Creeps, structures, scenery (forge targets)

- **Dawn creeps** (team 0): sun-bright soldiers. Melee: shield and spear footman in white-teal
  tabards and brass helmets. Ranged: robed acolyte throwing light orbs. Bright, clean, heroic.
- **Dusk creeps** (team 1): twilight horde. Melee: hunched ghoul brute with a cleaver.
  Ranged: bone archer/caster with a lantern. Dark, ragged, red-violet accents.
- **Towers:** Dawn – white stone spire with a teal crystal, gold trim. Dusk – black basalt spire,
  thorny, red crystal. Each needs an idle (crystal pulse) and a destroyed rubble state.
- **Cores:** Dawn – large white-gold sanctuary with a floating sun crystal. Dusk – jagged obsidian
  altar with a floating red crystal.
- **Scenery:** 5–6 tree species (pine, broad oak, birch, twisted dark tree for the Dusk side,
  autumn tree), boulders, stumps, bushes. Static, lit from the upper left.
