# Eclipse hero roster

Ten heroes, all original. A match uses all ten: the player picks one, and the nine others are dealt
to the bots, so no hero ever appears twice in a match. Index order below is the hero id used in code
(`Kind::Hero(id)`). Heroes 0–2 already exist in the sim; 3–9 are new.

Numbers are starting points for the sim. Damage values are at rank 1 → rank 4 (rank 3 max for R).
"AP" means ability power from items. Ranges are world units (the map is 4800 across, a hero is
~60 units wide, melee range is 150–170).

Visual notes are the brief for the C++ asset forge (`tools/forge`). Every hero needs a silhouette
you can recognise from a 70-pixel-tall sprite at a glance: one big shape idea per hero (hat, horns,
hood, shield, giant weapon, size). Palettes avoid pure team colours (teal `#21CDBE` for Dawn,
red `#EE4D56` for Dusk), because the team ring under the feet carries team identity.

Animations every hero needs: `idle` (loop), `run` (loop), `attack` (one swing or shot, with the
release frame marked), `cast` (spell gesture, release frame marked), `death` (falls and stays down).

---

## 0 · Veyra, the Gale Marksman — ranged, agility carry
- **Look:** lean hooded ranger. Forest-green hooded cloak falling to the knees, leather bracers,
  quiver on the back, a long recurve bow (taller than her torso). Hood is the silhouette.
  Palette: moss green, tan leather, brass, pale skin.
- **Attack:** fires an arrow (projectile, fast). Range 550.
- **Q Piercing Arrow** – line skillshot 1100 long, pierces, 90/150/210/270 + 0.9 AP.
- **W Gale Step** – +40% move and attack speed for 3/3.5/4/4.5 s.
- **E Vault** – short dash 350 toward the cursor.
- **R Sky Barrage** – rain arrows on a 300-radius area for 3 s, slows 30%, 60/90/120 per second.

## 1 · Mordren, the Iron Vanguard — melee, strength tank
- **Look:** armoured knight. Full-face great helm with a crest, broad pauldrons, kite shield on the
  left arm, longsword. Palette: steel grey, dark blue tabard, gold trim.
- **Attack:** sword slash. Range 160.
- **Q Crescent Cleave** – hits all enemies in a 260 arc in front, heals 30% of damage dealt.
- **W Bulwark** – absorb 120/180/240/300 damage for 4 s.
- **E Charge** – dash to a point (up to 600), stun 1 s on landing in a 200 radius.
- **R Earthsplitter** – quake around him, 350 radius, stun 1.5/2/2.5 s and 150/250/350 damage.

## 2 · Aethra, the Star Arcanist — ranged, intelligence caster/support
- **Look:** small mage with an enormous wide-brimmed pointed hat (the silhouette), long robe,
  glowing staff topped with a crystal. Palette: deep violet, midnight blue, gold buckles,
  white-cyan glow.
- **Attack:** magic bolt (projectile, medium speed). Range 525.
- **Q Frost Lance** – 220-radius blast at a point, slows 35% for 2 s.
- **W Mending Light** – heals self and allies within 500.
- **E Blink** – teleport up to 600.
- **R Starfall** – after 1 s, meteor hits a 380 radius for big damage.

## 3 · Grothak, the Living Mountain — melee, strength initiator
- **Look:** hulking stone golem, twice as wide as a human, hunched, huge fists, moss and small
  crystals on the shoulders, glowing amber cracks in the chest. Slow, heavy movement.
  Palette: granite grey-brown, moss green, amber glow.
- **Attack:** two-fisted overhead slam. Range 150. Slow attack, high damage.
- **Q Boulder Toss** – hurls a rock at a target unit (range 700): 80/140/200/260 damage,
  stun 1.0/1.2/1.4/1.6 s.
- **W Granite Skin** – +8/12/16/20 armour for 5 s, and attackers in melee take 20 damage per hit.
- **E Tremor** – stomps: enemies within 300 take 60/100/140/180 and are slowed 40% for 2 s.
- **R Avalanche** – after 0.6 s, rocks crash on a 400 radius at a point (range 800):
  200/300/400 damage and stun 1.5 s.

## 4 · Sable, the Veiled Blade — melee, agility assassin
- **Look:** slender assassin, dark purple wrapped leathers, long trailing scarf, half mask,
  a curved dagger in each hand, crouched stance. Palette: plum, charcoal, silver blades,
  violet glow on the blades.
- **Attack:** quick double dagger slash. Range 150. Fast attacks.
- **Q Shadow Step** – blink behind a target enemy within 700, deal 70/110/150/190.
- **W Smoke Veil** – 50% evasion and +20% move speed for 3/3.5/4/4.5 s.
- **E Venom Edge** – passive-like toggle: for 6 s, attacks poison for 12/18/24/30 per second (3 s).
- **R Death Mark** – mark an enemy hero (range 600): after 3 s it takes 250/375/500 + 40% of the
  damage it took during the mark.

## 5 · Pyra, the Ember Witch — ranged, intelligence nuker
- **Look:** witch in layered red-orange robes, wild hair rendered as flame (the silhouette), a
  burning orb floating above her open hand, bare arms with ember tattoos.
  Palette: crimson, burnt orange, charcoal, yellow-white flame core.
- **Attack:** flicks a fire mote (projectile). Range 575.
- **Q Fireball** – projectile to a point (range 900), explodes 220 radius: 90/150/210/270.
- **W Ignite** – sets a 250-radius area on fire for 4 s: 25/40/55/70 per second.
- **E Flame Dash** – dash 400 leaving a burning trail (20/30/40/50 per second, 3 s).
- **R Inferno** – a ring of fire erupts around her, radius 450: 250/375/500 and slows 30%.

## 6 · Thorne, the Grove Warden — ranged, intelligence support
- **Look:** druid with tall antlers (the silhouette), bark-plated shoulders, cloak of leaves and
  moss, gnarled wooden staff sprouting leaves, a fox tail of foliage. Palette: bark brown, leaf
  green, autumn gold, soft green glow.
- **Attack:** hurls a seed thorn (projectile). Range 550.
- **Q Entangle** – roots a target enemy (range 650) for 1.2/1.6/2/2.4 s, 20 damage per second.
- **W Wild Growth** – allies within 450 regenerate 15/25/35/45 HP per second for 5 s.
- **E Thornfield** – brambles on a 280-radius area for 5 s: slows 35%, 20/30/40/50 per second.
- **R Wrath of the Grove** – roots every enemy within 600 for 1.5/2/2.5 s and deals 150/225/300.

## 7 · Grimjaw, the Red Berserker — melee, strength carry
- **Look:** broad-shouldered tusked brute, grey-green skin, red war paint, mohawk, fur mantle,
  a single-bladed axe in each hand, bare chest with scars. Palette: grey-green skin, rust red,
  dark fur brown, iron.
- **Attack:** axe chop (alternating hands). Range 155.
- **Q Whirlwind** – spins for 2 s, 20/35/50/65 per 0.25 s to enemies within 250, moves at 70% speed.
- **W Blood Rage** – +30/45/60/75% attack speed and 15% lifesteal for 5 s.
- **E Leap** – jumps to a point (range 550), 80/120/160/200 to enemies within 200 of the landing.
- **R Rampage** – for 8 s: +30/45/60 attack damage, immune to slows, size grows 15%.

## 8 · Morwen, the Grave Hexer — ranged, intelligence disabler
- **Look:** tall gaunt necromancer in tattered black-green robes with a deep cowl (no face, two
  green eyes), bone collar, a staff topped with a horned skull, three small skulls orbiting her.
  Palette: black, bone, sickly green glow.
- **Attack:** soul bolt (projectile, green). Range 550.
- **Q Soul Drain** – bolt at a target (range 700): 80/130/180/230, heals her for half.
- **W Hex** – target enemy (range 600) is slowed 50% and silenced for 1.5/2/2.5/3 s.
- **E Grave Chill** – 300-radius area at a point: slows 40% for 3 s, 50/80/110/140 damage.
- **R Wraith Swarm** – for 6 s, spirits strike the nearest enemy within 500 every 0.5 s for
  40/60/80.

## 9 · Brannoc, the Thunder Engineer — ranged, agility/strength artillery
- **Look:** stout dwarf, very short and wide, huge braided ginger beard, brass goggles on a leather
  cap, mechanical brass arm, an oversized blunderbuss/hand-cannon (the silhouette), backpack with
  a pipe. Palette: brass, copper, ginger, leather brown, soot black.
- **Attack:** cannon shot (projectile, heavy). Range 600. Slower attack.
- **Q Scatter Shot** – cone 500 long, 60° wide: 80/130/180/230.
- **W Clockwork Grenade** – lob to a point (range 750), after 0.5 s: 220 radius,
  60/100/140/180 and stun 0.8 s.
- **E Rocket Boots** – dash 500 in the cursor direction.
- **R Big Bertha** – long-range shell (range 2500) to a point: lands after 1.5 s,
  300 radius, 250/375/500.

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
