# Art direction: heroes and spell effects

The owner's verdict on the last build: "hero models look like buns", the two newest most of all, and
"AoE spells all look the same". This page is the standard every model and effect is held to.
Feel: 2015-era hand-painted fantasy MOBA. All designs original: never copy another game's character.

## The three tests

1. **Silhouette.** Filled solid black at game distance, every hero is named correctly from shape alone.
2. **Squint.** At the match camera (52 degrees down, about 110 px tall) the hero reads as one clear
   value pattern: light top, mid body, dark legs, one saturated accent. No mud: nothing large darker
   than ~18% value, because the map is mid-green and swallows dark shapes.
3. **Close.** On the hero-select screen it looks sculpted: overlapping layers, clean edges, a real
   face or mask, hands that grip, no gaps, no floating parts, no tube limbs.

## Model rules

- Heroic proportions for a top-down camera: head +15-20%, hands, feet and weapons +25-35%, shoulders
  and headgear exaggerated, waist solid. Limbs taper (muscle, cloth folds, armour), never plain tubes.
- The body must be **continuous**: hips, waist, chest, neck and every joint overlap in every frame of
  every clip. A see-through waist is a build failure.
- Detail goes where the camera looks: head, shoulders, upper back, weapon. Little on shins and belly.
- Three material reads per hero (e.g. fur / bark / bronze), a value step between neighbours, painted
  edge highlights, a top-down gradient. One emissive accent, small.
- Team colour (`.team`) on one or two parts visible **from above and behind** (mantle, cape, sash),
  10-15% of the surface.
- Poses with weight and attitude: no symmetrical mannequin idle, no T-pose arms. Idle breathes, run has
  lean and follow-through, attack has wind-up / snap / recovery, cast is unlike attack.
- Budgets: heroes up to 14k triangles and a 1024 texture, summons up to 9k.

### Who is who

| id | Hero | Silhouette (must be unique) | Palette |
|---|---|---|---|
| 0 | Windra | lean archer, huge recurve longbow taller than she is, long split scarf-cape streaming sideways | leaf green, cream, copper hair |
| 1 | Svardan | broad plate knight, great crested helm, storm-blue half-cape, wide blade | bright steel, royal blue, gold |
| 2 | Rylith | tall crown of ice shards, wide bell robe, crescent staff | ice white, lavender, pale cyan |
| 3 | Tor | massive boulder gorilla, no neck, fists on the ground | warm granite, moss, amber core |
| 4 | Mortessa | low crouch, long tattered twin scarf tails, two oversized curved daggers | violet, plum, silver |
| 5 | Embra | flame hair sweeping up, off-shoulder flared skirt of embers, orb in hand | crimson, orange, charcoal |
| 6 | Sylvarch | wide branching antlers, leaf mantle like a tree crown, gnarled staff | spring green, birch bark |
| 7 | Mogrul | hulking wedge torso, one giant double axe, tusks, red mohawk | rust red, olive skin, iron |
| 8 | Malvessa | hunched crooked back, tall bent hood, floating skull lanterns | sickly teal, bone, moss black lifted to mid value |
| 9 | Kardun | short and very wide, a cannon bigger than he is, boiler backpack with stacks | brass, leather orange, soot |
| 10 | Shendra | bird of prey: big half-open wings, talon gauntlets, forward swept crest | storm grey-blue, saffron, white |
| 11 | Tresdar | gladiator commander: transverse crest, one huge round pauldron, broad glaive, war banner on the back | ivory, bronze, scarlet |
| 12 | Vitrael | floating stained-glass saint: big rose-window halo, glass-panel gown, no visible feet | rose, gold leading, pearl |
| 13 | Dazelle | bell priestess: wide bell-shaped robe and tall mitre veil, long crook hung with bells | midnight blue, candle gold, cream |
| 14 | Bramgar | old druid (key art `assets/art/bramgar.jpg`): silver mane and beard, antler-and-leaf pauldrons, hooked living staff, leaf cloak | moss, bark, silver, autumn orange |
| 14b | Bramgar, True Form | huge upright war-bear in his leaf mantle and antlers, staff gone, claws lit green | umber fur, moss, bronze |
| bear | Spirit Bear | a real bear **on four legs**, shoulder hump, bronze skull-plate and shoulder armour, glowing green claws | rich brown, bronze, green |
| 15 | Vespera | hovering hooded reaper (key art `assets/art/vespera.jpg`): void face with two cyan eyes, jagged pauldrons, tattered split robe, crystal-tipped sceptre and chain, feet off the ground | plum, teal steel, cyan-violet light |
| familiar | Familiar | winged gargoyle, wings at least twice body width, horned snarling head, claws, tail, violet runes | pale slate, violet, cyan eyes |

## Spell effects

### The rule

Any two area spells must be told apart **in a still, greyscale frame**: by shape and motion first,
colour second. The old file drew nearly all of them as the same soft ring + disc + round sparks.
Generic `_ring` / `_shockwave` / soft-dot bursts may support an effect; they may never *be* the effect.

Each area spell has its own:
1. **ground mark**: a purpose-drawn decal or shader, not a circle (its outer edge still shows the true
   radius honestly: players dodge by it);
2. **body**: 3D matter that rises, falls or spins (spikes, leaves, glass, bells, bones, stone), with
   its own particle shape: leaves look like leaves, feathers like feathers, shards like shards;
3. **motion**: how it arrives and leaves (erupts, slams, sweeps, drains inward, blooms, shatters).

Timing: anticipation, a hard 2-3 frame contact, a quick decay. The middle of an effect clears in about
0.4 s so units stay readable. Additive glow only at the hottest core.

### Each hero's language

| Hero | Matter | Motion and ground mark |
|---|---|---|
| Windra | feathered arrows, curling wind ribbons, leaves | directional streaks; spiral wind-swept grass; Focus Volley = real arrows sticking in the ground |
| Svardan | steel arcs, blue lightning | crescent slashes; forked lightning scorches; square-cut heraldic marks |
| Rylith | six-fold ice, snow | Nova = snowflake star of ice spikes bursting outward; Comet = jagged ice mountain crash and frost crater |
| Tor | rock slabs, dust, amber magma | slabs tilt up out of broken ground; Landslide = churning cracked plates |
| Mortessa | violet smoke, thin blade cuts | crossed cuts, implosion to a point; almost no ground mark |
| Embra | living flame tongues, ash | fire pillars, swirling fire vortex; Inferno = a rolling wall of flame; scorched black ground with ember veins |
| Sylvarch | vines, flowers, big leaves | growth: vines spiral out along the ground, flowers open; Overgrowth = thorn thicket |
| Mogrul | blood-red slashes, iron | spinning axe arcs; Call = jagged roar spikes pulled **inward**; Cull = one huge vertical axe |
| Malvessa | skulls, green-teal ghost fire, bone spikes | things rise from below; hex sigil with a crooked eye; wraiths with faces and tails |
| Kardun | brass shells, smoke, shrapnel, tracer fire | mechanical: crosshair target mark, mushroom of black smoke, bouncing casings |
| Shendra | feathers, talon cuts, sound | three talon gashes; cry = broken concentric sound waves in front-weighted arcs |
| Tresdar | banners, spears, gold dust | spear fan volley; Duel = ring of planted banners and standards, sand arena |
| Vitrael | stained-glass shards, prism light | panes rise, refract, shatter into triangles; leaded rose-window ground |
| Dazelle | bells, musical staves, candlelight | ghostly bronze bells swing and toll; ripples as engraved filigree bands |
| Bramgar | claw marks, paw prints, autumn leaves | Roar = bear-head shaped roar cone gusting leaves; True Form = ground heaves, roots and leaves whirl up |
| Vespera | gravestones, stone feathers, cyan-violet souls | Stone Form slam = gargoyle-shaped impact, stone debris and a cracked **slab**; souls spiral up |

Shared status looks (stun stars, silence, root) stay common to all heroes: players learn them once.

### Frame budget

75 fps on an M2 Air. No pipeline may compile mid-match: every new mesh, material, shader and particle
process is built in `Fx.warm_up` and shared or pooled. At most ~200 particles and 12 draw calls a cast.

## Looking at the work

```sh
sh godot/tools/offscreen.sh -s tools/lineup.gd -- OUT.png --view close   # beauty view, all heroes
sh godot/tools/offscreen.sh -s tools/lineup.gd -- OUT.png --view game    # the match camera
```
