# Item icon prompts

The painted item icons in `assets/icons/items/<slug>.png` (128 px, one per item,
named as `Icons.slug` and `paint::slug` name them: lower case, spaces as
underscores) were generated with the ElevenLabs creative connector
(`creative_generate_image`, model `gpt-image-2.5-sunburst`, flow "Eclipse item
icons") as 3 × 3 sheets with black gutters, then sliced headless by
`godot/tools/slice_items.gd`:

```
godot --headless --path godot -s tools/slice_items.gd -- <sheet.png> <name1,name2,...,name9>
```

Each item's look follows two rules, so icons read at a glance:

- **Silhouette by kind.** Boots are boots, blades are blades, armour is armour,
  orbs, staves, wands, charms, banners, potions and scrolls each keep their own
  shape.
- **Colour by role.** Attack items are red and orange, defence items steel blue,
  slate and earth, magic items violet, indigo and cyan, support items gold and
  green, and each consumable has a colour of its own. An upgrade keeps its
  lineage's colour: Hasteweave → Rushgale burn orange-red, Sunstride →
  Wellspring gold and teal, Galeborne → Rampart steel blue.

## Shared style

Every sheet starts with the same brief:

> A 3x3 sheet of nine separate square icons for a fantasy battle-arena game's
> item shop, in one consistent hand-painted digital painting style: rich
> painterly brushwork, strong silhouettes, dramatic rim light, each object
> large and centred so it fills most of its own square cell, on a dark vignette
> background tinted with that item's colour. The nine cells are separated by
> thick, perfectly straight pure-black gutters, forming an even 3x3 grid. Every
> icon must read clearly at small size and look clearly different from the
> others. No text, no letters, no numbers, no frames, no borders, no UI.
> Original designs. Left to right, top to bottom:

followed by the nine cells below.

## Sheet 1: boots, and two attack parts

1. **Swift Boots**: a pair of plain tan leather travelling boots with a single
   small grey feather tucked at the ankle, simple and modest; neutral brown
   backdrop.
2. **Hasteweave Boots**: light red running shoes woven from crimson thread,
   laced tight, with orange speed streaks behind them; red backdrop.
3. **Sunstride Sabatons**: golden armoured sabatons (plate boots) with a
   radiant sun disc on each ankle; warm gold backdrop.
4. **Galeborne Greaves**: steel-blue plated greaves (armoured shin boots) with a
   swirling gust of white wind round them; steel-blue backdrop.
5. **Rushgale Striders**: sleek blazing orange-and-crimson boots with wing-like
   fins at the heels, trailing ribbons of fiery wind, mid-stride, the
   fastest-looking boots; fiery orange backdrop.
6. **Wellspring Sabatons**: gold-and-teal sabatons with a glowing aquamarine
   water crystal on each ankle from which bright water spills in ribbons; teal
   backdrop.
7. **Rampart Greaves**: massive heavy steel greaves with a small tower-shield
   plate on each shin and rivets, sturdy as a castle wall; cold steel-blue
   backdrop.
8. **Thirst Fang**: a curved fang-shaped dagger of bone dripping crimson; dark
   red backdrop.
9. **Ember Blade**: a short straight sword whose edge glows like a hot ember,
   sparks rising; orange backdrop.

## Sheet 2: attack

1. **Quickthorn Gloves**: a pair of amber leather gloves with sharp thorn studs
   along the knuckles; amber backdrop.
2. **Galefeather Sash**: a fluttering sash of pale green feathers knotted
   together, lifting in the wind; pale green backdrop.
3. **Sunforged Core**: a molten sphere of orange-gold metal held in a black iron
   forge cradle, glowing hot; deep orange backdrop.
4. **Gloamfang Saber**: a dark curved saber with a blood-red glow along its
   edge; dusky crimson backdrop.
5. **Bloodmoon Fang**: a jagged serrated blade raised before a huge blood-red
   full moon; blood-red backdrop.
6. **Ravenous Sickle**: a black harvesting sickle whose inner curve is lined
   with crimson teeth, red mist curling off it; black and red backdrop.
7. **Brightiron Cleaver**: a broad bright-steel cleaver axe with a white-hot
   gleaming edge; pale silver backdrop with orange sparks.
8. **Stonefall Maul**: a huge two-handed war hammer with a cracked granite head,
   orange light glowing in the cracks; dark stone-brown backdrop.
9. **Horizon Glaive**: a long polearm glaive whose curved blade shows a sunset
   gradient from gold to violet; dusk-orange backdrop.

## Sheet 3: defence

1. **Dawnsplitter**: a broad greatsword thrust point-up through a blazing
   sunrise, golden light splitting round the blade; bright gold backdrop.
2. **Bastion Plate**: a heavy polished steel breastplate with a raised central
   ridge; steel-grey backdrop.
3. **Duskhide Vest**: a sleeveless vest of dark brown hide with iron rivets and
   a high collar; dusk-brown backdrop.
4. **Cairn Belt**: a thick leather belt whose buckle is a small stack of
   balanced cairn stones; earthy brown backdrop.
5. **Penumbra Silk**: a translucent length of shadowy violet-grey silk folding
   over itself, half vanishing into shadow; smoky grey backdrop.
6. **Cairnstone Mantle**: a shoulder mantle built of stacked slate stones with
   faintly glowing blue runes; slate-blue backdrop.
7. **Briarhide Cuirass**: a steel breastplate tightly wrapped in thorny
   dark-green briar vines with sharp thorns; dark green backdrop.
8. **Clearwater Charm**: a teardrop amulet of crystal-clear blue water on a
   silver chain, a bubble rising inside; clear blue backdrop.
9. **Twinlight Mirror**: a round silver hand mirror reflecting two crescent
   moons, one gold and one violet; silver-violet backdrop.

## Sheet 4: magic

1. **Wraithsilk Cloak**: a ghostly pale hooded cloak with no wearer, its hem
   dissolving into wisps of mist; pale grey-blue backdrop.
2. **Focus Prism**: a clear triangular crystal prism splitting a white beam into
   a violet ray; deep violet backdrop.
3. **Astral Orb**: a glowing purple glass orb with tiny stars and a nebula
   swirling inside; purple backdrop.
4. **Starlit Torc**: a silver neck torc (an open rigid neck ring) set with small
   twinkling star gems; midnight-blue backdrop.
5. **Eventide Heartstone**: a heart-shaped gemstone glowing with sunset colours
   of rose, gold and violet; rose-violet backdrop.
6. **Wayglass Shard**: a single long shard of cyan glass with a bright crack of
   light running through it; cyan backdrop.
7. **Duskglass Diadem**: a delicate circlet of dark smoked glass with a glowing
   violet gem at the brow; dark violet backdrop.
8. **Hushfall Scepter**: an indigo royal sceptre topped with a closed stone eye,
   faint silent ripples round it; indigo backdrop.
9. **Skyrift Shard**: a large jagged cyan crystal tearing open a glowing rift in
   a stormy sky, small lightning at its edges; bright cyan and white backdrop.

## Sheet 5: magic finals and support

1. **Starwell Orb**: a deep blue orb holding a swirling galaxy like a well of
   stars, set in an ornate silver cradle; deep blue backdrop.
2. **Arcflare Wand**: a slender silver wand crackling with violet-white arcane
   lightning that forks from its tip; electric violet backdrop.
3. **Wyrdwood Staff**: a gnarled, twisted wooden staff whose knotted head glows
   with a sickly green-and-violet hex sigil; murky green backdrop.
4. **Dewleaf Sprig**: a small sprig of bright green leaves with glistening
   dewdrops; fresh green backdrop.
5. **Moondew Bead**: a single pale blue pearl bead glowing softly like the moon,
   a drop of dew on it; pale moonlit-blue backdrop.
6. **Hearthward Lantern**: a warm brass lantern with a glowing hearth flame
   inside and a soft protective halo of light round it; warm amber backdrop.
7. **Dawnchime Censer**: a golden hanging censer on a chain, giving off rays of
   soft healing golden-green light; golden-green backdrop.
8. **Frostveil Halo**: a floating halo ring of ice with frost crystals and
   drifting snow; icy pale-blue backdrop.
9. **Highcrest Banner**: a tall war banner on a pole, a golden crest on rich
   royal-blue cloth flowing in the wind; royal blue and gold backdrop.

## Sheet 6: consumables, and four second takes

The last four cells redrew icons that read too close to a neighbour on the
first sheets: Penumbra Silk (abstract wisps), Galefeather Sash (a loose fan of
feathers), Starlit Torc (a gem band like the Duskglass Diadem) and Gloamfang
Saber (the same red as the Ravenous Sickle). All four second takes replaced the
first ones.

1. **Dawnmilk Flask**: a round glass flask of milky rose-pink healing potion
   with a cork stopper; soft pink backdrop.
2. **Duskberry Tea**: a steaming clay cup of deep blue-purple berry tea with a
   few berries beside it; plum backdrop.
3. **Sunflare Powder**: a small leather pouch spilling bright yellow glittering
   powder in a burst; bright yellow backdrop.
4. **Watchlight**: a small lantern on a wooden stake with a single glowing green
   eye inside it; dark green backdrop.
5. **Lodestar Scroll**: a rolled parchment scroll tied with cord, a glowing blue
   star rune shining from it; parchment and blue backdrop.
6. **Penumbra Silk**: a neatly folded bolt of shadowy violet silk cloth tied
   with a thin silver cord, one corner fading into shadow; smoky violet backdrop.
7. **Galefeather Sash**: a belt sash made of long pale green feathers fastened
   with a small silver buckle, the feathers lifting in a gust; pale green
   backdrop.
8. **Starlit Torc**: a rigid open silver neck ring seen from the front, both
   open ends capped with glowing white star gems; midnight-blue backdrop.
9. **Gloamfang Saber**: a curved black-steel saber with a dusky violet-red glow
   along its edge and smoke curling off it; dusky violet backdrop.

## How the set was made

Each sheet was generated once with the connector's default four variations
(24 images in all, 190 credits each). Every variation was sliced, the
variations of a sheet were laid side by side with `--contact` (4 columns, one
item a row), and the clearest variation of each item was kept: the one whose
object fills its cell, reads at 48 px and differs most from its neighbours.
`--contact assets/icons/items <out.png>` shows the whole set on one sheet.
