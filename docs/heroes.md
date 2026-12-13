# Eclipse hero roster

Fourteen heroes, all original. A match fields ten of them: the player picks one and nine of the
other thirteen are dealt to the bots (four allies, five enemies), so no hero ever appears twice.
The deal is a splitmix64 shuffle of the match seed, so the same seed always gives the same lineup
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
| 1 | Mordren | Vanguard | 660 (+92) | 50 (+3.4) | 160 | 320 | 260 (+25) | 0.90 s | 0.35 / 0.35 | melee | 96% |
| 2 | Aethra | Arcanist | 470 (+76) | 40 (+3) | 500 | 325 | 420 (+45) | 0.90 s | 0.45 / 0.35 | 900 | 100% |
| 3 | Grothak | Initiator | 700 (+96) | 58 (+3.8) | 150 | 310 | 280 (+28) | 1.05 s | 0.50 / 0.45 | melee | 97% |
| 4 | Sable | Assassin | 660 (+104) | 64 (+6.5) | 150 | 350 | 260 (+26) | 0.68 s | 0.25 / 0.30 | melee | 94% |
| 5 | Pyra | Nuker | 540 (+86) | 43 (+3.2) | 575 | 320 | 440 (+48) | 0.95 s | 0.40 / 0.45 | 1000 | 100% |
| 6 | Thorne | Warden | 600 (+94) | 50 (+3.6) | 550 | 320 | 400 (+42) | 0.95 s | 0.40 / 0.40 | 950 | 94% |
| 7 | Grimjaw | Berserker | 800 (+125) | 75 (+7) | 155 | 340 | 230 (+22) | 0.80 s | 0.35 / 0.35 | melee | 85% |
| 8 | Morwen | Hexer | 545 (+85) | 44 (+3.3) | 550 | 315 | 420 (+45) | 0.95 s | 0.45 / 0.40 | 900 | 94% |
| 9 | Brannoc | Artillery | 620 (+97) | 52 (+4.2) | 575 | 300 | 300 (+32) | 1.00 s | 0.45 / 0.45 | 850 | 100% |
| 10 | Kessa | Hunter | 580 (+90) | 53 (+5) | 150 | 340 | 280 (+28) | 0.72 s | 0.30 / 0.30 | melee | 94% |
| 11 | Haldor | Duelist | 760 (+115) | 66 (+6.2) | 175 | 330 | 260 (+26) | 0.72 s | 0.35 / 0.35 | melee | 86% |
| 12 | Yselle | Controller | 600 (+92) | 46 (+3.2) | 525 | 315 | 430 (+46) | 0.95 s | 0.45 / 0.40 | 950 | 92% |
| 13 | Wenna | Protector | 670 (+100) | 52 (+3.8) | 575 | 320 | 420 (+44) | 0.90 s | 0.40 / 0.45 | 900 | 90% |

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
| Aloft (Skyfall) | `aloft`, `aloft_to`, `aloft_dmg`, `aloft_stun` | Gliding to `aloft_to`: cannot act, and attacks, spells and statuses cannot touch it. When the flight runs out it lands there and strikes the ground. |
| Frailty (Refraction) | `frail`, `frail_amp` | Takes `frail_amp` more damage from everything. |
| Cleave (Unbound Edge) | `cleave`, `cleave_pct` | Each basic attack also hits the other enemies (not structures) within 225 of its target for `cleave_pct` of its damage. |
| Whetted Edge | `edge` | Notches on Haldor's glaive (passive): + notches × the rank's value to his attack damage. |
| Glass wall | zone `wall` | Enemies of the caster cannot walk, be shoved or be pushed through it; blinks and leaps still cross. One that ends up inside steps out to the nearer side. |

Lasting areas are `inner.zones` (glass walls too: capsules with `wall` set), travelling spells
`inner.missiles`, delayed strikes and lifts `inner.pending`. Their `kind` is the `Fx` kind that
draws them (see `contract::Fx`).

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

## 10 · Kessa, the Sky Talon — melee, agility ganker
- **Look:** lean raptor huntress. A pair of great storm-grey wings folded high behind her
  shoulders, their tips rising well above her head (the silhouette: two swept wing points), a
  bone-white beaked half-mask, a short crest of saffron feathers, copper talon gauntlets with three
  hooked claws on each hand, wrapped leggings and soft boots. Crouched, forward-leaning stance.
  Palette: storm grey, saffron gold, bone white, copper.
- **Attack:** talon rake. Range 150. Fast (0.72 s, 0.3 s attack point).
- **Q Razor Feathers** (60 / 8 s) – feathers fly down a line 800 long: every enemy on it takes
  80/125/170/215 + 0.7 AP and is slowed 25% for 2 s.
- **W Talon Dive** (70 / 12 s) – leap up to 450/500/550/600 toward the cursor; enemies within 175
  of the landing take 70/110/150/190 + 0.5 AP + 0.5 ATK.
- **E Shrike Cry** (80 / 16 s) – enemies within 325 are silenced for 1/1.25/1.5/1.75 s.
- **R Skyfall** (130 / 65 s) – she takes wing for 1 s, out of reach of attacks, spells and
  statuses, and glides to a point up to 1600 away; landing, she crashes down on everything within
  260: 180/270/360 + AP and a 1/1.25/1.5 s stun. A shadow marks the landing for the whole flight.
  Roots stop the cast.
- **Identity:** the ganker who arrives from the sky. Skyfall crosses a lane in a second and opens
  with a stun; the dive and the cry keep the prey from leaving or answering.
- **Counterplay:** the landing is shown a full second ahead, so step out of the shadow; she has no
  escape once her dive and Skyfall are spent; the cry only reaches 325, so keep your distance.

## 11 · Haldor, the Tempered Glaive — melee, agility carry
- **Look:** tall, rangy duellist in a long ash-grey coat over a dark leather jerkin, one shoulder
  in a steel pauldron, the other under a tattered half-cape, close-cropped greying hair and
  beard. He carries a long glaive (a curved single-edged blade on a haft longer than he is)
  slanted across his back and swings it two-handed (the silhouette: the long pole and its blade),
  with a whetstone on a chain at his belt. Palette: ash grey, umber leather, steel, ember-amber glow
  along the edge.
- **Attack:** glaive sweep. Range 175, the roster's longest melee reach (0.72 s, 0.35 s attack
  point).
- **Q Reaping Arc** (45 / 7 s) – a sweeping cut in a 60° arc 325 long: 60/95/130/165 + 0.4 AP
  + 0.7 ATK to every enemy in it.
- **W Sidestep** (50 / 13 s) – dash 300/350/400/450 toward the cursor, shedding slows.
- **E Whetted Edge** (passive) – every enemy creep he kills whets the glaive one notch, every enemy
  hero he kills or helps kill five, up to 150. Each notch adds 0.7/0.95/1.2/1.4 attack damage.
  Dying dulls a quarter of the notches. Notches only count once the passive is learned (bots take
  it first). Bots end matches with 25–150 notches; the cap stops a farming player's glaive at
  +105/143/180/210.
- **R Unbound Edge** (100 / 50 s) – for 8 s: +40% attack speed, and his attacks cleave: 50/65/80%
  of their damage to the other enemies within 225 of the target.
- **Identity:** the hard carry. Weak early (low base damage, no disable), he grows with every last
  hit and kill, and late in a match the cleave turns a teamfight.
- **Counterplay:** pressure him early and kill him to dull the edge; kite him (his only gap closer
  is Sidestep); spread out against Unbound Edge.

## 12 · Yselle, the Glasswright — ranged, intelligence controller
- **Look:** slender sorceress in a long ivory gown banded with leaded panes. A great round disc of
  stained glass stands upright behind her shoulders like a halo (the silhouette), and a thin staff
  ends in a prism. Shards drift around her hands as she casts. Palette: ivory, rose glass, pale
  gold leading, lead grey, rose-white glow.
- **Attack:** glass shard (projectile 950). Range 525.
- **Q Shardburst** (85 / 10 s) – glass erupts at a point up to 800 away after 0.5 s: enemies within
  175 take 90/140/190/240 + 0.8 AP and are rooted 1/1.2/1.4/1.6 s.
- **W Glass Wall** (90 / 16 s) – a wall of glass 600 long rises across a point up to 800 away,
  square to her aim, for 3/3.5/4/4.5 s. Her enemies cannot walk or be shoved through it; blinks and
  leaps still cross. An enemy standing where it rises steps out to the nearer side. Allies pass
  freely.
- **E Refraction** (80 / 12 s) – a prism field of radius 275 up to 750 away, for 4 s: enemies inside
  are slowed 25% and take 10/14/18/22% more damage from everything.
- **R Glass Cage** (150 / 80 s) – a ring of glass of radius 330 rises around a point up to 800 away
  for 2.5/3/3.5 s. Her enemies cannot cross it either way, and those inside when it rises take
  150/250/350 + AP.
- **Identity:** she shapes the ground. Walls cut escape routes and wall off divers, the cage holds
  a clump in place for her team, and the field makes everyone inside it easier to kill.
- **Counterplay:** blinks and leaps cross her glass; the Shardburst shows half a second ahead; she
  has no escape of her own, so dive her before she walls you off.

## 13 · Wenna, the Bellkeeper — ranged, intelligence support
- **Look:** sturdy temple keeper in layered cream robes and a sky-blue mantle, with braided hair
  under a plain coif and a ring of small brass chimes at her belt. She leans on a tall shepherd's
  crook, and a big bronze bell hangs from its hook above her head (the silhouette). Palette: cream,
  sky blue, bronze, warm gold light.
- **Attack:** chime note (projectile 900). Range 575.
- **Q Peal** (70 / 9 s) – a ringing wave along a line 700 long: every enemy on it takes
  80/125/170/215 + 0.8 AP, is shoved 140 along the line, away from her, and is dazed (stunned)
  for 0.5/0.6/0.7/0.8 s.
- **W Ward Chime** (75 / 10 s) – shield an allied hero within 750 (or herself) for
  130/200/270/340 + AP, lasting 4 s.
- **E Beckon** (90 / 18 s) – after 0.5 s, an allied hero within 1100 is lifted to her side, and its
  slows are washed off.
- **R Choir of Bells** (150 / 60 s) – she and every allied hero within 700 gain a 220/340/460 +
  1.5 AP shield for 5 s, and their slows, roots and silences are washed off.
- **Identity:** the save support. She shields one ally, pulls a caught one out of a gank, and
  shields the whole team out of a lost fight.
- **Counterplay:** Beckon takes half a second, so burst or stun the ally before it lands, or follow
  it to her side. Silence or stun her before Choir of Bells, and break the shields with burst.

## Bots

Each hero has a usage table in `src/laning.rs` (`BOT_USE`): stuns and roots go on fleeing or
diving heroes, area spells on clumps of two or more, heals on allies under 55%, channels and
ultimates in fights (two heroes clustered, or a target under 55%), escapes when chased while low,
Smoke Veil to close a gap, Grove Sentinel when sieging, Big Bertha across the map. Skill builds
(`BUILD`) and item plans (`PLAN`) are per hero.

The four newest heroes (`Hush`, `Skyfall`, `Wall`, `Ward`, `Beckon`, `Choir` and `Passive` in
`Ai`): Kessa throws Razor Feathers at a hero in reach, Talon Dives onto one 220–550 away (or home
when chased), and cries when an enemy hero is within 275. She Skyfalls from 300–1600 away onto a
hero under 40% (under 60%, or a clump, when two allies are near it), or across the map onto a
hero under 35% that an ally is already on; below 35% health she glides home with it. Haldor takes
Whetted Edge at level 1 and raises it first, cuts with Reaping Arc at a hero within 290, Sidesteps
to finish a fleeing hero or to get away, and unbinds the edge in fights. Yselle drops Shardburst
and Refraction on the hero she fights, raises Glass Wall behind a fleeing hero under half health
(or between herself and a chaser), and cages a clump, a hero under 55% or a fight she is losing.
Wenna rings Peal at a hero within 630 (or her chaser), shields the lowest ally under 60% with an
enemy hero on it, Beckons a caught ally (under 40%, an enemy within 500, more than 450 from her)
while no enemy is near her, and rings Choir of Bells when an ally drops under 30% in a fight or
two allies stand with her in a hard one. Kessa and Haldor build like agility carries, Yselle like
a nuker and Wenna like a support (`PLAN`, `WANT`).

## Balance

Seeded bot-vs-bot matches (`cargo test --release balance_roster -- --nocapture`; set
`ECLIPSE_ROSTER=800` for more). With fourteen heroes each one plays in about ten matches of
fourteen. 800 matches: all decided, Dawn 388 / Dusk 412, length 637–1594 s (average 993 s, about
17 minutes; p10 804 s, p90 1206 s). Towers have 3600 / 4600 HP (outer / inner) and cores 8000.
The Gloamwell rises 7.8 times a match; Dawn claims it 3.76 times and Dusk 3.81, 2.9 claims a
match are fought over, and both sides claim it in 95% of matches. Bots use the Charm 19.5, the
Shard 6.3 and the Lantern 3.8 times a match.

| Hero | Matches | Win % | Damage / match | Kills / match | Deaths / match | Casts / match | Charm / Shard / Lantern held % |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Veyra | 576 | 48.1 | 85094 | 5.0 | 4.2 | 84 | 72 / 0 / 9 |
| Mordren | 555 | 57.7 | 50507 | 5.6 | 4.2 | 74 | 53 / 0 / 12 |
| Aethra | 569 | 48.7 | 72362 | 4.2 | 5.1 | 107 | 69 / 0 / 14 |
| Grothak | 550 | 52.5 | 35493 | 3.2 | 5.2 | 68 | 44 / 24 / 0 |
| Sable | 586 | 54.1 | 42247 | 9.0 | 3.1 | 52 | 77 / 20 / 0 |
| Pyra | 582 | 47.3 | 92602 | 4.2 | 5.2 | 100 | 70 / 0 / 8 |
| Thorne | 570 | 45.8 | 27021 | 3.2 | 4.8 | 62 | 44 / 0 / 18 |
| Grimjaw | 560 | 50.9 | 58985 | 5.6 | 3.2 | 56 | 68 / 22 / 0 |
| Morwen | 572 | 48.1 | 49169 | 3.6 | 5.4 | 86 | 50 / 1 / 12 |
| Brannoc | 582 | 44.5 | 59048 | 3.4 | 4.6 | 73 | 48 / 1 / 8 |
| Kessa | 575 | 53.2 | 56714 | 5.1 | 4.1 | 87 | 48 / 34 / 0 |
| Haldor | 538 | 48.1 | 64774 | 5.5 | 3.8 | 52 | 69 / 0 / 11 |
| Yselle | 580 | 49.1 | 51069 | 2.6 | 5.6 | 82 | 47 / 1 / 9 |
| Wenna | 605 | 52.1 | 42485 | 2.2 | 3.9 | 76 | 38 / 0 / 22 |

Over 800 matches the spread is 44.5 (Brannoc) to 57.7% (Mordren); the default 400-match run has
Kessa 52.1, Haldor 50.2, Yselle 47.3 and Wenna 53.7, every hero within 45.2–60.1% and Dawn at 47%.
The last ten-hero table (800 matches) ran from 44.8 (Aethra) to 56.5% (Sable).

The four newest heroes took seven tuning passes of 400–560 matches. Bots last-hit little (8–50
creeps a match), so Haldor's notches had to be worth far more than drafted, and a death costs a
quarter of them rather than a third. Yselle and Wenna came in too fragile and gained health
(Wenna also Peal's daze and bigger shields), Haldor gained health and damage, and Kessa lost a
little of both. A win-rate table by ally and enemy then showed Kessa crushing the ranged casters
(Pyra, Morwen and Brannoc won 38–40% against her) and lifting Sable to 68% when the two shared a
team, which put Sable at 62.9–64.5% overall; a shorter Shrike Cry silence and a softer Skyfall
brought Kessa to 53% and Sable back to 54%. Last, the glaive stopped at 150 notches, the top of
what bots reach, so the cap moved every win rate by under half a point.

Damage counts everything (creeps and structures too), so casters with area farming spells lead
it. At 400 matches one hero's win rate carries about ±3% noise (each plays about 285 of them);
the test fails if any hero leaves 35–65% or a side leaves 43–57%.

## Voice lines and splash art (placeholders)

Nothing is recorded or painted yet; the hooks are in place, so files dropped into these folders
are picked up by the Godot client after the next `sh godot/build.sh` (it copies them into the
git-ignored `godot/assets/game/`). A missing file is skipped without a sound or an error. The
macroquad fallback uses neither.

- **Voice lines** – `assets/vo/<hero>_<line>.ogg`, `<hero>` the name in lower case. Lines:
  `spawn1` / `spawn2` (one of the two as the match starts), `respawn`, `cast_q`, `cast_w`,
  `cast_e`, `cast_r`, `kill1` / `kill2` (alternating, on a hero kill), `death` and `win`. Only
  the player's hero speaks; its lines that exist are loaded with the match (`Sfx.preload_all`),
  never mid-match, and each waits until the announcer is quiet. For the four new heroes that is
  44 files, `kessa_spawn1.ogg` … `kessa_win.ogg`, `haldor_…`, `yselle_…`, `wenna_…`; the older
  heroes take the same names (`veyra_cast_q.ogg`, …).
- **Splash art** – `assets/splash/<hero>.png` (`kessa.png`, `haldor.png`, `yselle.png`,
  `wenna.png`, and the same for the others), portrait about 3:4. The hero select draws it behind
  the selected hero's 3D portrait, cropped to cover the panel; it is loaded once when the menu is
  built.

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
