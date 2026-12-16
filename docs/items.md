# Eclipse items

Every item, recipe and shop in the game is original. The data lives in one table,
`ITEMS` in `src/items.rs`; the sim's rules for buying, selling, the stash, the
courier and what items do are in `src/economy.rs`, and the bots' shopping is in
`src/bot_items.rs`. The tables below are generated from `ITEMS`.

There are 50 items:

- **16 basic components.** All sixteen are sold at the base shops, eight of
  those at the side shops too. The three rare parts (Penumbra Silk, Sunforged
  Core and Eventide Heartstone) no longer require a hidden shop.
- **29 completed items.** Each is made from two or three parts plus a
  recipe. Seven are **upgrades** that build on into something more; the other
  22 are **finals**. Nine finals are built from an upgrade: the three boots
  finals (Rushgale Striders from Hasteweave Boots, Wellspring Sabatons from
  Sunstride Sabatons, Rampart Greaves from Galeborne Greaves), Bloodmoon Fang
  and Ravenous Sickle from Gloamfang Saber, Starwell Orb and Arcflare Wand from
  Duskglass Diadem, Skyrift Shard from Wayglass Shard and Wyrdwood Staff from
  Hushfall Scepter.
- **5 consumables.** They stack in one slot. One is the **Watchlight**, a
  ward from the team's limited stock: its slot key starts an aim and a click
  plants it. Another is the **Lodestar Scroll**, a teleport (see below): **T**
  or its slot key aims it.

Twenty-five items have an active you use with keys 1 to 6. Four have a unique
passive: critical strike, bash, cleave and true strike; the Highcrest Banner
has an aura. If you hold more than one copy, only the strongest counts.
Lifesteal adds up across items. Evasion from several items stacks
multiplicatively: a Wraithsilk Cloak and a Penumbra Silk together dodge 36% of
attacks.

## The shop: shelves and the upgrade tree

The Godot client's shop has a tab per shelf: **Boots, Attack, Defence, Magic,
Support and Consumables** (`SHELVES` in `src/items.rs`; every item sits on one).
A shelf lays its items out in rows by tier, **Basic** on top, then
**Upgrade**, then **Final**, and faint lines run from each part to what it
builds into. Every item icon has a thin border in its tier's colour: grey for
basic parts, green for upgrades, gold for finals, orchid for consumables.

Click an item to pick it. The details pane then shows:

- its tier, its active (blue tag) or passive (grey tag), its shelf and price,
  and what it does;
- **Built from**: its recipe, with the parts you own in green and the ones you
  are missing in red, then the recipe's gold;
- **Builds into**: a card for each item it is a part of, with that item's
  icon, name, active, a one-line effect, what it costs you now (the parts you
  own count) and the gold you still need. Small icons on the right of a card
  show what that item builds into in turn.

Clicking a card or one of its small icons picks that item, so clicking down
the cards walks up the tree: Swift Boots shows its three boots upgrades
(Hasteweave, Sunstride, Galeborne), and each of those shows its final boots.
A click only picks; a right-click or a double-click buys. In the grid, the
picked item's tree is drawn in gold and the items outside it dim.

## Shops

| Shop | Where | Sells | Who |
| --- | --- | --- | --- |
| Base shop | each team's fountain, within 700 | every item | its own team, alive or dead |
| Side shops | two barges moored on the river line just past the top and bottom lanes' bridges, toward the map corner: (360, 360) and (4440, 4440) | no exclusive stock; selling only | both teams |
| Hidden shops | a mirrored pair deep in each team's top jungle, between the hard and large camps: (1275, 2350) on Dawn's side, (2350, 1275) on Dusk's | no exclusive stock; selling only | both teams |

No item requires a side or hidden shop. Their stalls remain as places to sell
while standing within 360; the old exclusive-stock rules remain behind
`EXCLUSIVE_SHOP_STOCK` in `src/items.rs`, disabled by default. The side shops
sit on the river line, so both teams walk the same distance to them, and each
one covers its lane's bend. They stay clear of the bridge decks and of the
river boss's pit in the bottom river. The hidden shops are over 800 from every
lane, on flat ground at the lanes' height. They avoid the jungle plateaus and
their cliffs, the river's low ground, the Gloamwell's pool and its banks, and
the camp clearings and footpaths. They stand about 300 from the centres of the
hard and large camps, so a shop's reach touches their clearings; the
creatures only fight back when struck, so shopping never wakes them. (The
first spot, (1500, 1880), lies on the bank of the Gloamwell's pool that the
height tiers added, so the stall moved.) Trees, rocks and shrubs keep a
clearing round every stall (`SHOP_CLEARING`). `shop_sites_are_open_and_clear`
checks all of this.

- **Buying.** You can buy every item from the base shop, even while dead.
  - At a shop that sells the item, it goes into your inventory (into the stash
    if the inventory is full).
  - Away from such a shop, it waits in the stash. The courier brings it out,
    or it moves into your inventory the next time you are home.
- **Selling.** You can sell any held item at any shop in reach for half its
  full price. For a completed item, that is half of everything that went into
  it. Items in the stash can be sold at the base shop. A recipe you paid for
  can be taken back for half its gold.
- **Limits.** You have six inventory slots and six stash slots. You can own
  only one of each item with an active; consumables stack.

## Recipes and quick-buy

A completed item's price is its parts plus its recipe gold. Parts you already
own in the inventory or the stash count toward it, so buying the item pays
only for what is missing, two levels deep. A paid recipe combines with its
parts where they meet: in the inventory, in the stash, or across both at the
base shop.

Pick a completed item as your **quick-buy goal**. **N**, a left click or a
right click on the quick-buy slot buys its next missing part in recipe order.
**Auto-buy is ON by default**: it buys every next component as soon as you can
afford it and shows a toast for each purchase. Click **AUTO** on the slot to
toggle it. **Shift + right-click** clears the goal. When the last part is
bought, the recipe is paid and the item completes, in the inventory or in the
stash. The goal then clears.

## The courier

Every hero has a courier of its own, bots included: ten in all. Each moves at
380, has 300 health, and waits at its own spot in a row beside its fountain
(`courier_home`), and only ever carries its hero's stash.

- **C** sends yours out with your stash. It loads at its spot, carries up to
  six slots, hands over what fits in your inventory, then walks home.
- **Shift+C** calls yours home. Whatever it still carries goes back into your
  stash.
- **If it is killed**, its load goes back to its hero's stash, and the enemy
  hero who killed it (or whose summon did) earns 100 gold. It comes back after
  90 s. An order made while it is dead waits until it returns.

Couriers walk round towers and other buildings rather than through them. The
minimap shows only your own team's couriers: yours always (in gold), an
ally's once it leaves its spot.

Bots work through their hero's suggested build (the table at the end) one
quick-buy goal at a time. They buy every part from the base shop wherever they
are and send their own courier for whatever waits in their stash.

## The Lodestar Scroll

A teleport. Every hero starts with one and is given one more each time it
dies; more cost 100 at the base and side shops. Bought anywhere else, a scroll
waits in the stash like any item until the courier brings it or you are home.
They stack in one slot of their own, outside the inventory, and can't be sold
(the free ones would mint gold).

- **T** (or the scroll's slot key) aims it; a **left click** in the world or on
  the minimap picks the allied tower nearest the click, or the fountain area if
  that is nearer. A right click or Esc cancels.
- The hero stands channelling for **3 s**, then appears beside that tower,
  toward the click and never inside it (within 350 of it), or near the
  fountain. A landing under 700 away is refused.
- A stun, a silence or any order (a move, a stop, a cast) breaks the channel,
  as does the tower falling. A broken channel keeps the scroll and starts no
  cooldown; only a finished teleport uses a scroll and starts the **70 s**
  cooldown. A silenced hero can't start one.
- A marker shows at the landing for the whole channel: always to the hero's own
  team, and to enemies who have vision there.
- Bots read one only to save a long walk (the spot 2800 or more away, at least
  1500 of it saved) and never in the first minute: from the fountain back to
  their lane, push or farm spot, healthy and with no enemy hero seen near the
  landing; or to an allied tower they were sent to defend when two enemy heroes
  press it (or one while it is hurt). They never teleport to the fountain, and
  when they have none left they buy one at the base once their first completed
  item is in.

## Actives and passives

- Items go off at once, with no cast point.
- A stun or a hex stops items; a silence does not. A root stops the dashes of
  the Wayglass Shard and the Skyrift Shard.
- Cooldown reduction does not shorten item cooldowns.
- A consumable uses up one charge per use.

The twelve actives of the boots branches and the new finals:

- **Quickstep** (Hasteweave Boots): +22% move speed for 2.5 s.
- **Welltap** (Sunstride Sabatons): you and allied heroes within 600 regain 90
  mana, plus 3 per level.
- **Steadfast** (Galeborne Greaves): ends your slows and shields 100 damage,
  plus 8 per level, for 3 s.
- **Sprint** (Rushgale Striders): +35% move speed and +20% attack speed for 3 s.
- **Replenish** (Wellspring Sabatons): you and allied heroes within 750 regain
  150 mana, plus 5 per level.
- **Brace** (Rampart Greaves): ends your slows and shields 180 damage, plus 14
  per level, for 4 s.
- **Rift Dash** (Skyrift Shard): dash up to 800 toward the cursor, then slow
  enemies within 260 of the landing by 35% for 2 s.
- **Rally** (Highcrest Banner): allied heroes within 900 get +20% move speed
  and +25% attack speed for 5 s. The banner's aura gives allied heroes within
  900 +3 armour and 2.5 health a second; it doesn't stack.
- **Hex** (Wyrdwood Staff): the visible enemy hero nearest the cursor within
  700 can't attack, cast or use items and is slowed 60% for 2.5 s.
- **Frenzy** (Ravenous Sickle): for 5 s, +60% attack speed and +25%
  lifesteal, but you take 15% more damage.
- **Arc Burst** (Arcflare Wand): the enemy nearest the cursor within 800 takes
  140 magic damage, plus 8 per level and half your ability power; enemies
  within 260 of it take half that.
- **Briar Ward** (Briarhide Cuirass): for 5 s, attackers take 60% of the
  attack damage they deal you.

Bots use all twelve: a hurt or slowed bot steadies itself or braces, a fleeing
one quicksteps, sprints or dashes home, a bot in a fight hexes, rallies,
frenzies, bursts or wards, and a support refills its allies' mana. A Blink
Dagger carries a bot onto a kill just beyond its reach, or away toward home
when it is low and no damage from an enemy hero or summon has locked the
dagger. The support builds put Highcrest Banner on Rylith and Sylvarch and
Emberveil Cloak on Dazelle; the offlane builds put Sovereign Cuirass on Svardan
and Tor and Oathblood Offering on Bramgar.

The passives:

- **Critical strike** (Dawnsplitter): 20% of attacks deal double damage.
- **Bash** (Stonefall Maul): 20% of melee attacks, or 10% of ranged ones,
  stun for 0.9 s and deal 50 more. There are 2 s between bashes, and it never
  works on buildings.
- **Cleave** (Brightiron Cleaver, melee only): 40% of each attack also hits
  the other enemies within 200 of the target.
- **True strike** (Horizon Glaive): your attacks can't miss.
- **Evasion** (Penumbra Silk 15%, Wraithsilk Cloak 25%): that share of basic
  attacks against you miss.

Sounds are looked up by name. Clips that the audio work adds later are picked
up automatically. Until then a missing clip falls back to an older one or
stays silent:

| Sound | When | Fallback |
| --- | --- | --- |
| `ui_shop_open` | the shop opens | `ui_click` |
| `charm`, `wayglass`, `lantern` | Clearwater Charm, Wayglass Shard, Hearthward Lantern | `heal`, `blink`, `shield` |
| `crit` | a critical strike | silent |
| `stun_bash` | a bash | `boulder` |
| `miss` | an attack misses | silent |
| `bounty` | a bounty of 100 gold or more | `coins` |

The other actives use existing clips (see the table below). The Lodestar
Scroll does too: `magic_cast` when the channel starts, `blink` when the hero
lands.

## Controls

| Input | 3D client (Godot) | 2D client |
| --- | --- | --- |
| B | open or close the shop (tabs: Boots, Attack, Defence, Magic, Support, Consumables; rows Basic, Upgrade, Final) | open or close the shop list (by shelf, in three columns) |
| Left click an item | pick it: the details pane shows what it is built from (parts you own and parts you're missing) and a card for each item it builds into; clicking a card picks that item | buy it |
| Right click or double click an item | buy it (a recipe item buys its missing parts) | right click a completed item: make it the quick-buy goal |
| Goal button in the details pane | make the picked item the quick-buy goal | |
| N, or left/right click the quick-buy slot | buy the goal's next part; Shift + right-click clears it; AUTO toggles automatic purchases (default on) | buy the goal's next part; auto-buy is on |
| Tab + left click an item (shop open) | make it the quick-buy goal, as the Goal button does; no scoreboard while the shop is open, and a click with Tab down never buys | make a completed item the quick-buy goal; a click with Tab down never buys or sells |
| T | aim a Lodestar Scroll; left click a friendly tower (or the fountain) in the world or on the minimap to teleport there; right click cancels | the same |
| 1 to 6 | use the item in that slot, aimed at the cursor (a Watchlight's key aims it, a click plants it; a Lodestar Scroll's aims a teleport, like T) | the same |
| Right click an inventory item at a shop | sell it (click twice to confirm) | sell it |
| Right click a stash slot | sell it (at the base shop) | |
| C / Shift+C, or the satchel's buttons | send the courier with your stash / call it home | the same |

## Balance

`balance_roster` in `src/sim.rs` plays 400 seeded bot matches. Each match deals
ten of the fourteen heroes. The test fails if any of these happens:

- a hero's win rate leaves 35–65%, or a side's leaves 43–57%;
- the average match leaves 25–45 minutes;
- the cores' (Windra, Svardan, Mortessa, Mogrul, Kardun, Tresdar) median first
  completed item falls outside 7.5–12 minutes;
- one completed item makes up more than 22% of all completed items held at
  the end (the second-active-item pass makes the Clearwater Charm more common).

`balance_both_teams_can_win` plays 12 matches with looser item-pace limits.

The current build (fourteen heroes, the 2015 bots, and the nine finals and
three boots branches of the item-variety pass): 400 matches, all decided,
Dawn 196 / Dusk 204, 33:24 on average. Heroes hold 4.3 completed items each
at the end; the most common is the Clearwater Charm at 16.9%, then Sunstride
Sabatons 9.3% and Hasteweave Boots 7.9%. Of the new items, Rushgale Striders
make up 4.0% of the completed items held at the end, Wellspring Sabatons
3.3%, Rampart Greaves 2.5%, Arcflare Wand 2.2% and Ravenous Sickle 1.5%; the
Highcrest Banner, Briarhide Cuirass, Wyrdwood Staff and Skyrift Shard stay
under 1%. Uses per match of the nine new actives, all ten heroes together:
Sprint 23.4, Arc Burst 17.5, Brace 9.6, Replenish 7.4, Frenzy 6.2, Rally 2.7,
Hex 1.9, Rift Dash 0.9 and Briar Ward 0.6.

| Hero | Win % | First completed item (median) | Most often held at the end |
| --- | ---: | ---: | --- |
| Windra | 53.4 | 7.9 min | Hasteweave Boots 100%, Gloamfang Saber 99%, Rushgale Striders 99%, Dawnsplitter 87% |
| Svardan | 53.2 | 10.0 min | Galeborne Greaves 99%, Cairnstone Mantle 85%, Clearwater Charm 82%, Rampart Greaves 73% |
| Rylith | 51.9 | 10.5 min | Sunstride Sabatons 90%, Clearwater Charm 67%, Duskglass Diadem 66%, Hearthward Lantern 48% |
| Tor | 48.0 | 11.7 min | Galeborne Greaves 97%, Clearwater Charm 81%, Wayglass Shard 59%, Cairnstone Mantle 40% |
| Mortessa | 48.2 | 8.9 min | Hasteweave Boots 97%, Gloamfang Saber 88%, Wayglass Shard 83%, Clearwater Charm 81% |
| Embra | 46.1 | 7.6 min | Sunstride Sabatons 100%, Duskglass Diadem 99%, Wayglass Shard 95%, Arcflare Wand 91% |
| Sylvarch | 47.1 | 11.8 min | Sunstride Sabatons 85%, Clearwater Charm 62%, Hearthward Lantern 54%, Highcrest Banner 25% |
| Mogrul | 52.6 | 7.0 min | Hasteweave Boots 99%, Gloamfang Saber 99%, Brightiron Cleaver 95%, Ravenous Sickle 89% |
| Malvessa | 44.0 | 9.4 min | Sunstride Sabatons 95%, Hushfall Scepter 65%, Clearwater Charm 57%, Twinlight Mirror 39% |
| Kardun | 43.8 | 7.5 min | Galeborne Greaves 100%, Clearwater Charm 100%, Hushfall Scepter 93%, Horizon Glaive 60% |
| Shendra | 51.4 | 12.2 min | Hasteweave Boots 86%, Duskglass Diadem 81%, Cairnstone Mantle 71%, Wayglass Shard 58% |
| Tresdar | 59.9 | 7.6 min | Hasteweave Boots 98%, Gloamfang Saber 91%, Clearwater Charm 79%, Horizon Glaive 74% |
| Vitrael | 55.0 | 9.1 min | Sunstride Sabatons 95%, Wayglass Shard 75%, Duskglass Diadem 56%, Clearwater Charm 45% |
| Dazelle | 46.0 | 9.8 min | Sunstride Sabatons 95%, Clearwater Charm 84%, Dawnchime Censer 44%, Hearthward Lantern 32% |

Before these items, the integrated build (round i1 in docs/balance.md) played
Dawn 183 / Dusk 217, 31:37 on average, with 4.0 completed items per hero and
win rates from 45.3% to 55.8%.

The item branch's own run, on the original ten before the pacing pass and the
height tiers merged: 400 matches, all decided, Dawn 210 / Dusk 190, 931 s on
average.

| Hero | Win % | First completed item (median) | Most often held at the end |
| --- | ---: | ---: | --- |
| Windra | 51.0 | 7.8 min | Hasteweave Boots 99%, Gloamfang Saber 80%, Clearwater Charm 62% |
| Svardan | 63.5 | 8.5 min | Galeborne Greaves 98%, Cairnstone Mantle 82%, Brightiron Cleaver 42% |
| Rylith | 42.2 | 7.8 min | Sunstride Sabatons 98%, Duskglass Diadem 75%, Hearthward Lantern 45% |
| Tor | 51.2 | 10.0 min | Galeborne Greaves 91%, Wayglass Shard 60%, Cairnstone Mantle 36% |
| Mortessa | 58.8 | 7.5 min | Hasteweave Boots 99%, Gloamfang Saber 94%, Wayglass Shard 87% |
| Embra | 40.0 | 7.5 min | Sunstride Sabatons 99%, Duskglass Diadem 70%, Clearwater Charm 69% |
| Sylvarch | 47.8 | 8.2 min | Sunstride Sabatons 98%, Hearthward Lantern 72%, Frostveil Halo 44% |
| Mogrul | 57.8 | 8.2 min | Hasteweave Boots 99%, Gloamfang Saber 84%, Wayglass Shard 66% |
| Malvessa | 45.5 | 7.7 min | Sunstride Sabatons 99%, Hushfall Scepter 62%, Clearwater Charm 40% |
| Kardun | 42.2 | 9.0 min | Galeborne Greaves 96%, Clearwater Charm 88%, Hushfall Scepter 52% |

- **Item mix.** Heroes hold 2.8 completed items each at the end. The most common
  is Sunstride Sabatons, at 13.9% of all of them. The late hidden-shop items are
  rare in a 15-minute bot match: Horizon Glaive 0.4%, Starwell Orb 0.2%,
  Wraithsilk Cloak 0.0%.
- **Uses per match.** Dawnmilk Flask 18.8, Wayglass Shard 14.4, Clearwater
  Charm 10.2, Hushfall Scepter 9.0, Hearthward Lantern 8.7, Bloodmoon Fang 8.2
  (toggles), Cairnstone Mantle 5.7 and Frostveil Halo 2.6. Bots never run short
  of mana and buy no tea, and they don't buy Sunflare Powder.
- **Compared with no items.** Before the item economy the spread was 45–56%.
  Melee heroes gain the most from lifesteal and health: Svardan went from 55%
  to 63.5%. Casters lose a little: Embra went from 46% to 40%.

## The items

The tables in this section are generated from `ITEMS` and `BUILDS`: the test
`docs_tables_are_the_sim` fails when they drift, and `ECLIPSE_WRITE_DOCS=1`
rewrites them. **Shelf** is the shop tab an item is listed on; **tier** is its
place in the tree (an **upgrade** builds into something bigger, a **final**
does not).

### Basic components

<!-- item-basics: generated by cargo test docs_tables_are_the_sim, do not edit -->
| Item | Shelf | Cost | Gives | Builds into |
| --- | --- | ---: | --- | --- |
| Ember Blade | Attack | 450 | +16 attack damage | Brightiron Cleaver, Gloamfang Saber, Dawnsplitter, Stonefall Maul |
| Bastion Plate | Defence | 500 | +220 max health | Cairnstone Mantle, Galeborne Greaves, Hearthward Lantern, Stonefall Maul, Highcrest Banner, Sovereign Cuirass, Emberveil Cloak |
| Focus Prism | Magic | 450 | +120 mana, -10% ability cooldowns | Duskglass Diadem, Wayglass Shard, Twinlight Mirror, Wellspring Sabatons, Wyrdwood Staff |
| Swift Boots | Boots | 400 | +40 move speed | Galeborne Greaves, Hasteweave Boots, Sunstride Sabatons |
| Thirst Fang | Attack | 550 | +12% lifesteal on attacks | Gloamfang Saber, Oathblood Offering |
| Astral Orb | Magic | 500 | +35 ability power | Duskglass Diadem, Hushfall Scepter |
| Cairn Belt | Defence | 300 | +8 strength | Brightiron Cleaver, Cairnstone Mantle, Clearwater Charm, Bloodmoon Fang, Stonefall Maul, Briarhide Cuirass |
| Galefeather Sash | Attack | 300 | +8 agility | Wayglass Shard, Dawnsplitter, Wraithsilk Cloak, Rushgale Striders, Skyrift Shard |
| Starlit Torc | Magic | 300 | +8 intelligence | Hearthward Lantern, Sunstride Sabatons, Hushfall Scepter, Frostveil Halo, Twinlight Mirror, Arcflare Wand |
| Duskhide Vest | Defence | 400 | +4 armour | Cairnstone Mantle, Dawnchime Censer, Frostveil Halo, Twinlight Mirror, Rampart Greaves, Highcrest Banner, Briarhide Cuirass, Oathblood Offering, Sovereign Cuirass |
| Dewleaf Sprig | Support | 250 | +3 health regen | Clearwater Charm, Dawnchime Censer, Frostveil Halo, Highcrest Banner, Emberveil Cloak |
| Moondew Bead | Support | 200 | +2 mana regen | Sunstride Sabatons, Dawnchime Censer, Hushfall Scepter, Oathblood Offering, Emberveil Cloak |
| Quickthorn Gloves | Attack | 450 | +20% attack speed | Brightiron Cleaver, Hasteweave Boots, Horizon Glaive, Ravenous Sickle, Briarhide Cuirass, Sovereign Cuirass |
| Penumbra Silk | Defence | 900 | +15% evasion | Wraithsilk Cloak |
| Sunforged Core | Attack | 1300 | +40 attack damage | Dawnsplitter, Horizon Glaive |
| Eventide Heartstone | Magic | 1400 | +10 to every attribute | Starwell Orb |
| Blink Dagger | Attack | 2250 | Use, Blink Dagger: step up to 1200 toward the point and disjoint incoming projectiles; disabled for 3 s after taking damage from an enemy hero or summon (15 s cooldown) |  |
<!-- /item-basics -->

### Completed items

<!-- item-completed: generated by cargo test docs_tables_are_the_sim, do not edit -->
| Item | Shelf | Tier | Total | Recipe | Parts | Gives |
| --- | --- | --- | ---: | ---: | --- | --- |
| Clearwater Charm | Defence | final | 900 | 350 | Dewleaf Sprig + Cairn Belt | +10 strength, +4 health regen. Use: wash off roots, silences, slows and poisons (32 s cooldown) |
| Wayglass Shard | Magic | upgrade | 1200 | 450 | Galefeather Sash + Focus Prism | +10 agility, +150 mana, +20 move speed. Use: step up to 550 toward the point; roots block it (18 s cooldown) |
| Hearthward Lantern | Support | final | 1200 | 400 | Bastion Plate + Starlit Torc | +250 max health, +10 intelligence. Use: you and allied heroes within 700 gain a 120 + 12 per level shield for 5 s (45 s cooldown) |
| Sunstride Sabatons | Boots | upgrade | 1300 | 400 | Swift Boots + Starlit Torc + Moondew Bead | +60 move speed, +12 intelligence, +2.5 mana regen. Use, Welltap: you and allied heroes within 600 regain 90 + 3 per level mana (48 s cooldown) |
| Dawnchime Censer | Support | final | 1300 | 450 | Dewleaf Sprig + Duskhide Vest + Moondew Bead | +4 health regen, +5 armour, +2.5 mana regen. Use: allied heroes within 650 heal 150 + 10 per level (45 s cooldown) |
| Galeborne Greaves | Boots | upgrade | 1450 | 550 | Swift Boots + Bastion Plate | +70 move speed, +250 max health. Use, Steadfast: shed slows and gain a 100 + 8 per level shield for 3 s (34 s cooldown) |
| Hasteweave Boots | Boots | upgrade | 1450 | 600 | Swift Boots + Quickthorn Gloves | +60 move speed, +30% attack speed. Use, Quickstep: +22% move speed for 2.5 s (24 s cooldown) |
| Gloamfang Saber | Attack | upgrade | 1500 | 500 | Thirst Fang + Ember Blade | +30 attack damage, +15% lifesteal |
| Duskglass Diadem | Magic | upgrade | 1550 | 600 | Focus Prism + Astral Orb | +250 mana, -20% ability cooldowns, +95 ability power |
| Frostveil Halo | Support | final | 1550 | 600 | Duskhide Vest + Starlit Torc + Dewleaf Sprig | +5 armour, +10 intelligence, +4 health regen. Use: a frost ring hits enemies within 600 for 120 + 5 per level and slows them 40% for 3 s (26 s cooldown) |
| Highcrest Banner | Support | final | 1600 | 450 | Duskhide Vest + Dewleaf Sprig + Bastion Plate | +6 armour, +5 health regen, +250 max health. Aura: allied heroes within 900 get +3 armour and +2.5 health regen. Use, Rally: you and allied heroes within 900 gain 20% move speed and 25% attack speed for 5 s (45 s cooldown) |
| Oathblood Offering | Attack | final | 1600 | 450 | Thirst Fang + Duskhide Vest + Moondew Bead | +2 to every attribute. Aura: allies within 900 gain 15% lifesteal, 18% attack damage, +3 armour and +2 mana regen |
| Hushfall Scepter | Magic | upgrade | 1650 | 650 | Starlit Torc + Astral Orb + Moondew Bead | +12 intelligence, +65 ability power, +2.5 mana regen. Use: silence the enemy hero nearest the point, within 700, for 3 s (24 s cooldown) |
| Briarhide Cuirass | Defence | final | 1700 | 550 | Duskhide Vest + Cairn Belt + Quickthorn Gloves | +7 armour, +12 strength, +20% attack speed. Use, Briar Ward: for 5 s every basic attack that hits you returns 60% of its damage to the attacker (30 s cooldown) |
| Cairnstone Mantle | Defence | final | 1750 | 550 | Bastion Plate + Duskhide Vest + Cairn Belt | +300 max health, +4 armour, +10 strength. Use, Stoneshell: for 6 s every hit you take is 40 lower (30 s cooldown) |
| Wraithsilk Cloak | Defence | final | 1800 | 600 | Penumbra Silk + Galefeather Sash | +25% evasion, +12 agility |
| Emberveil Cloak | Defence | final | 1800 | 850 | Dewleaf Sprig + Bastion Plate + Moondew Bead | +8 health regen, +250 max health, +5 armour. Aura: allies within 900 gain +4 health regen and 15% spell resistance. Use, Barrier: allied heroes and creeps within 900 gain a 260 + 12 per level shield for 8 s (50 mana, 50 s cooldown) |
| Twinlight Mirror | Defence | final | 1900 | 750 | Focus Prism + Duskhide Vest + Starlit Torc | +150 mana, -10% ability cooldowns, +5 armour, +12 intelligence. Use: for 4 s enemy spells hurt you 25% less and half their damage rebounds on the caster (35 s cooldown) |
| Stonefall Maul | Attack | final | 1950 | 700 | Cairn Belt + Ember Blade + Bastion Plate | +25 attack damage, +12 strength, +250 max health. Bash: 20% of melee attacks (10% ranged) stun for 0.9 s and deal 50 more; 2 s between bashes |
| Brightiron Cleaver | Attack | final | 2000 | 800 | Ember Blade + Cairn Belt + Quickthorn Gloves | +30 attack damage, +10 strength, +25% attack speed. Cleave: melee attacks hit enemies within 200 of the target for 40% |
| Skyrift Shard | Magic | final | 2000 | 500 | Wayglass Shard + Galefeather Sash | +18 agility, +200 mana, +25 move speed, -10% ability cooldowns. Use, Rift Dash: step up to 800 toward the point; enemies within 260 of where you land are slowed 35% for 2 s; roots block it (16 s cooldown) |
| Wellspring Sabatons | Boots | final | 2150 | 400 | Sunstride Sabatons + Focus Prism | +65 move speed, +14 intelligence, +3 mana regen, +150 mana, -10% ability cooldowns. Use, Replenish: you and allied heroes within 750 regain 150 + 5 per level mana (45 s cooldown) |
| Rushgale Striders | Boots | final | 2200 | 450 | Hasteweave Boots + Galefeather Sash | +70 move speed, +35% attack speed, +12 agility. Use, Sprint: +35% move speed and +20% attack speed for 3 s (20 s cooldown) |
| Rampart Greaves | Boots | final | 2300 | 450 | Galeborne Greaves + Duskhide Vest | +75 move speed, +300 max health, +5 armour. Use, Brace: shed slows and gain a 180 + 14 per level shield for 4 s (30 s cooldown) |
| Bloodmoon Fang | Attack | final | 2350 | 550 | Gloamfang Saber + Cairn Belt | +40 attack damage, +20% lifesteal, +12 strength. Use (toggle), Blood Moon: +25 attack damage and +15% lifesteal, but lose 20 health a second (never below 1) |
| Horizon Glaive | Attack | final | 2400 | 650 | Quickthorn Gloves + Sunforged Core | +45 attack damage, +35% attack speed. True strike: your attacks can't miss |
| Arcflare Wand | Magic | final | 2450 | 600 | Duskglass Diadem + Starlit Torc | +300 mana, -20% ability cooldowns, +105 ability power, +10 intelligence. Use, Arc Burst: the enemy nearest the point, within 800, takes 140 + 8 per level + half your ability power as magic damage, and enemies within 260 of it take half that (22 s cooldown) |
| Ravenous Sickle | Attack | final | 2500 | 550 | Gloamfang Saber + Quickthorn Gloves | +35 attack damage, +18% lifesteal, +30% attack speed. Use, Frenzy: +60% attack speed and +25% lifesteal for 5 s, but you take 15% more damage (25 s cooldown) |
| Sovereign Cuirass | Defence | final | 2700 | 1350 | Duskhide Vest + Quickthorn Gloves + Bastion Plate | +10 armour, +35% attack speed. Aura: allies and allied structures within 900 gain +5 armour and 25% attack speed; enemies and enemy structures within 900 lose 5 armour |
| Dawnsplitter | Attack | final | 2750 | 700 | Sunforged Core + Ember Blade + Galefeather Sash | +60 attack damage, +10 agility. Critical strike: 20% of attacks deal double damage |
| Wyrdwood Staff | Magic | final | 2800 | 700 | Hushfall Scepter + Focus Prism | +16 intelligence, +80 ability power, +3 mana regen, +200 mana, -10% ability cooldowns. Use, Hex: the enemy hero nearest the point, within 700, can't attack or cast and is slowed 60% for 2.5 s (28 s cooldown) |
| Starwell Orb | Magic | final | 3750 | 800 | Duskglass Diadem + Eventide Heartstone | +350 mana, -25% ability cooldowns, +110 ability power, +14 to every attribute |
<!-- /item-completed -->

### Consumables

<!-- item-consumables: generated by cargo test docs_tables_are_the_sim, do not edit -->
| Item | Cost | Does |
| --- | ---: | --- |
| Dawnmilk Flask | 90 | Use: restore 250 health over 8 s; enemy hero or tower damage ends it. Stacks in one slot |
| Duskberry Tea | 60 | Use: restore 120 mana over 20 s; enemy hero or tower damage ends it. Stacks in one slot |
| Sunflare Powder | 80 | Use: invisible enemies within 1000 are revealed and slowed 20% for 12 s. Stacks in one slot |
| Watchlight | 75 | Plant within 500 (its slot key, then click): a hidden eye that sees 1600 around, high ground included, for 6 min. Stacks in one slot, two at most; limited team stock |
| Lodestar Scroll | 100 | Use (T or its slot key, then click): channel 3 s, then appear beside the allied tower nearest the click, or at the fountain. Stun, silence or any order breaks it; only a finished teleport uses the scroll. You start with one and get one each death. Stacks in one slot; can't be sold |
<!-- /item-consumables -->

### Recipe trees

<!-- item-recipes: generated by cargo test docs_tables_are_the_sim, do not edit -->
- **Clearwater Charm** (900 g in all)
  - Dewleaf Sprig (250 g)
  - Cairn Belt (300 g)
  - recipe 350 g
- **Wayglass Shard** (1200 g in all)
  - Galefeather Sash (300 g)
  - Focus Prism (450 g)
  - recipe 450 g
- **Hearthward Lantern** (1200 g in all)
  - Bastion Plate (500 g)
  - Starlit Torc (300 g)
  - recipe 400 g
- **Sunstride Sabatons** (1300 g in all)
  - Swift Boots (400 g)
  - Starlit Torc (300 g)
  - Moondew Bead (200 g)
  - recipe 400 g
- **Dawnchime Censer** (1300 g in all)
  - Dewleaf Sprig (250 g)
  - Duskhide Vest (400 g)
  - Moondew Bead (200 g)
  - recipe 450 g
- **Galeborne Greaves** (1450 g in all)
  - Swift Boots (400 g)
  - Bastion Plate (500 g)
  - recipe 550 g
- **Hasteweave Boots** (1450 g in all)
  - Swift Boots (400 g)
  - Quickthorn Gloves (450 g)
  - recipe 600 g
- **Gloamfang Saber** (1500 g in all)
  - Thirst Fang (550 g)
  - Ember Blade (450 g)
  - recipe 500 g
- **Duskglass Diadem** (1550 g in all)
  - Focus Prism (450 g)
  - Astral Orb (500 g)
  - recipe 600 g
- **Frostveil Halo** (1550 g in all)
  - Duskhide Vest (400 g)
  - Starlit Torc (300 g)
  - Dewleaf Sprig (250 g)
  - recipe 600 g
- **Highcrest Banner** (1600 g in all)
  - Duskhide Vest (400 g)
  - Dewleaf Sprig (250 g)
  - Bastion Plate (500 g)
  - recipe 450 g
- **Oathblood Offering** (1600 g in all)
  - Thirst Fang (550 g)
  - Duskhide Vest (400 g)
  - Moondew Bead (200 g)
  - recipe 450 g
- **Hushfall Scepter** (1650 g in all)
  - Starlit Torc (300 g)
  - Astral Orb (500 g)
  - Moondew Bead (200 g)
  - recipe 650 g
- **Briarhide Cuirass** (1700 g in all)
  - Duskhide Vest (400 g)
  - Cairn Belt (300 g)
  - Quickthorn Gloves (450 g)
  - recipe 550 g
- **Cairnstone Mantle** (1750 g in all)
  - Bastion Plate (500 g)
  - Duskhide Vest (400 g)
  - Cairn Belt (300 g)
  - recipe 550 g
- **Wraithsilk Cloak** (1800 g in all)
  - Penumbra Silk (900 g)
  - Galefeather Sash (300 g)
  - recipe 600 g
- **Emberveil Cloak** (1800 g in all)
  - Dewleaf Sprig (250 g)
  - Bastion Plate (500 g)
  - Moondew Bead (200 g)
  - recipe 850 g
- **Twinlight Mirror** (1900 g in all)
  - Focus Prism (450 g)
  - Duskhide Vest (400 g)
  - Starlit Torc (300 g)
  - recipe 750 g
- **Stonefall Maul** (1950 g in all)
  - Cairn Belt (300 g)
  - Ember Blade (450 g)
  - Bastion Plate (500 g)
  - recipe 700 g
- **Brightiron Cleaver** (2000 g in all)
  - Ember Blade (450 g)
  - Cairn Belt (300 g)
  - Quickthorn Gloves (450 g)
  - recipe 800 g
- **Skyrift Shard** (2000 g in all)
  - **Wayglass Shard** (1200 g in all)
    - Galefeather Sash (300 g)
    - Focus Prism (450 g)
    - recipe 450 g
  - Galefeather Sash (300 g)
  - recipe 500 g
- **Wellspring Sabatons** (2150 g in all)
  - **Sunstride Sabatons** (1300 g in all)
    - Swift Boots (400 g)
    - Starlit Torc (300 g)
    - Moondew Bead (200 g)
    - recipe 400 g
  - Focus Prism (450 g)
  - recipe 400 g
- **Rushgale Striders** (2200 g in all)
  - **Hasteweave Boots** (1450 g in all)
    - Swift Boots (400 g)
    - Quickthorn Gloves (450 g)
    - recipe 600 g
  - Galefeather Sash (300 g)
  - recipe 450 g
- **Rampart Greaves** (2300 g in all)
  - **Galeborne Greaves** (1450 g in all)
    - Swift Boots (400 g)
    - Bastion Plate (500 g)
    - recipe 550 g
  - Duskhide Vest (400 g)
  - recipe 450 g
- **Bloodmoon Fang** (2350 g in all)
  - **Gloamfang Saber** (1500 g in all)
    - Thirst Fang (550 g)
    - Ember Blade (450 g)
    - recipe 500 g
  - Cairn Belt (300 g)
  - recipe 550 g
- **Horizon Glaive** (2400 g in all)
  - Quickthorn Gloves (450 g)
  - Sunforged Core (1300 g)
  - recipe 650 g
- **Arcflare Wand** (2450 g in all)
  - **Duskglass Diadem** (1550 g in all)
    - Focus Prism (450 g)
    - Astral Orb (500 g)
    - recipe 600 g
  - Starlit Torc (300 g)
  - recipe 600 g
- **Ravenous Sickle** (2500 g in all)
  - **Gloamfang Saber** (1500 g in all)
    - Thirst Fang (550 g)
    - Ember Blade (450 g)
    - recipe 500 g
  - Quickthorn Gloves (450 g)
  - recipe 550 g
- **Sovereign Cuirass** (2700 g in all)
  - Duskhide Vest (400 g)
  - Quickthorn Gloves (450 g)
  - Bastion Plate (500 g)
  - recipe 1350 g
- **Dawnsplitter** (2750 g in all)
  - Sunforged Core (1300 g)
  - Ember Blade (450 g)
  - Galefeather Sash (300 g)
  - recipe 700 g
- **Wyrdwood Staff** (2800 g in all)
  - **Hushfall Scepter** (1650 g in all)
    - Starlit Torc (300 g)
    - Astral Orb (500 g)
    - Moondew Bead (200 g)
    - recipe 650 g
  - Focus Prism (450 g)
  - recipe 700 g
- **Starwell Orb** (3750 g in all)
  - **Duskglass Diadem** (1550 g in all)
    - Focus Prism (450 g)
    - Astral Orb (500 g)
    - recipe 600 g
  - Eventide Heartstone (1400 g)
  - recipe 800 g
<!-- /item-recipes -->

### Actives and cooldowns

<!-- item-actives: generated by cargo test docs_tables_are_the_sim, do not edit -->
| Item | Active | Cooldown | Sound |
| --- | --- | ---: | --- |
| Clearwater Charm | Cleanse | 32 s | `charm` |
| Wayglass Shard | Blink | 18 s | `wayglass` |
| Hearthward Lantern | Team Shield | 45 s | `lantern` |
| Cairnstone Mantle | Stoneshell | 30 s | `shield` |
| Galeborne Greaves | Steadfast | 34 s | `shield` |
| Hasteweave Boots | Quickstep | 24 s | `dash` |
| Sunstride Sabatons | Welltap | 48 s | `pearl` |
| Dawnchime Censer | Healing Chime | 45 s | `heal` |
| Hushfall Scepter | Silence | 24 s | `hex` |
| Frostveil Halo | Frost Ring | 26 s | `frost` |
| Twinlight Mirror | Rebound | 35 s | `magic_cast` |
| Bloodmoon Fang | Blood Moon | 1 s | `roar` |
| Dawnmilk Flask | Drink | 1 s | `heal` |
| Duskberry Tea | Sip | 1 s | `heal` |
| Sunflare Powder | Reveal | 1 s | `magic_hit` |
| Lodestar Scroll | Teleport | 70 s | `magic_cast` |
| Rushgale Striders | Sprint | 20 s | `dash` |
| Wellspring Sabatons | Replenish | 45 s | `pearl` |
| Rampart Greaves | Brace | 30 s | `shield` |
| Skyrift Shard | Rift Dash | 16 s | `blink` |
| Highcrest Banner | Rally | 45 s | `horn` |
| Wyrdwood Staff | Hex | 28 s | `hex` |
| Ravenous Sickle | Frenzy | 25 s | `roar` |
| Arcflare Wand | Arc Burst | 22 s | `magic_hit` |
| Briarhide Cuirass | Briar Ward | 30 s | `roots` |
| Emberveil Cloak | Barrier | 50 s | `lantern` |
| Blink Dagger | Blink Dagger | 15 s | `blink` |
<!-- /item-actives -->

### Suggested builds

<!-- item-builds: generated by cargo test docs_tables_are_the_sim, do not edit -->
| Hero | Start | Early parts | Boots | Then |
| --- | --- | --- | --- | --- |
| Windra | Dawnmilk Flask | Thirst Fang, Galefeather Sash | Hasteweave Boots | Gloamfang Saber, Rushgale Striders, Dawnsplitter, Horizon Glaive |
| Svardan | Dawnmilk Flask | Quickthorn Gloves, Duskhide Vest | Galeborne Greaves | Cairnstone Mantle, Rampart Greaves, Brightiron Cleaver, Sovereign Cuirass |
| Rylith | Dawnmilk Flask | Astral Orb, Moondew Bead | Sunstride Sabatons | Duskglass Diadem, Highcrest Banner, Wellspring Sabatons, Dawnchime Censer |
| Tor | Dawnmilk Flask | Cairn Belt, Duskhide Vest | Galeborne Greaves | Cairnstone Mantle, Blink Dagger, Rampart Greaves, Sovereign Cuirass |
| Mortessa | Dawnmilk Flask | Ember Blade, Galefeather Sash | Hasteweave Boots | Gloamfang Saber, Wayglass Shard, Rushgale Striders, Bloodmoon Fang |
| Embra | Dawnmilk Flask | Astral Orb, Moondew Bead | Sunstride Sabatons | Duskglass Diadem, Wayglass Shard, Arcflare Wand, Wellspring Sabatons |
| Sylvarch | Dawnmilk Flask | Dewleaf Sprig, Duskhide Vest | Sunstride Sabatons | Hearthward Lantern, Highcrest Banner, Wellspring Sabatons, Frostveil Halo |
| Mogrul | Dawnmilk Flask | Thirst Fang, Duskhide Vest | Hasteweave Boots | Gloamfang Saber, Brightiron Cleaver, Oathblood Offering, Stonefall Maul |
| Malvessa | Dawnmilk Flask | Astral Orb, Moondew Bead | Sunstride Sabatons | Hushfall Scepter, Twinlight Mirror, Wyrdwood Staff, Wellspring Sabatons |
| Kardun | Dawnmilk Flask | Dewleaf Sprig, Cairn Belt | Galeborne Greaves | Clearwater Charm, Hushfall Scepter, Horizon Glaive, Rampart Greaves |
| Shendra | Dawnmilk Flask | Focus Prism, Astral Orb | Hasteweave Boots | Duskglass Diadem, Wayglass Shard, Cairnstone Mantle, Arcflare Wand |
| Tresdar | Dawnmilk Flask | Thirst Fang, Quickthorn Gloves | Hasteweave Boots | Gloamfang Saber, Horizon Glaive, Rushgale Striders, Dawnsplitter |
| Vitrael | Dawnmilk Flask | Focus Prism, Starlit Torc | Sunstride Sabatons | Wayglass Shard, Duskglass Diadem, Frostveil Halo, Wellspring Sabatons |
| Dazelle | Dawnmilk Flask | Dewleaf Sprig, Bastion Plate | Sunstride Sabatons | Clearwater Charm, Dawnchime Censer, Emberveil Cloak, Wellspring Sabatons |
| Bramgar | Dawnmilk Flask | Thirst Fang, Quickthorn Gloves | Hasteweave Boots | Gloamfang Saber, Stonefall Maul, Oathblood Offering, Brightiron Cleaver |
| Vespera | Dawnmilk Flask | Astral Orb, Moondew Bead | Sunstride Sabatons | Duskglass Diadem, Twinlight Mirror, Arcflare Wand, Wellspring Sabatons |
<!-- /item-builds -->

Whoever carries a team's wards (its last hero by farm priority) also keeps a
Watchlight or two once its first part is in, leaving the stock's last ones to
the rest of the team. Every bot also rebuys a Lodestar Scroll at the base when
it has none, once its first completed item is in.
