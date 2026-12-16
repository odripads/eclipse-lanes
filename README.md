# Eclipse · The Sundered Vale

A small offline 5v5 MOBA built in Rust and Macroquad. Pick one of sixteen heroes, join four bots on Dawn, and push through Dusk's defenses. Every match fields ten of the sixteen heroes, each exactly once. A match lasts about 26 minutes in bot simulations, four in five between 20 and 32 (see docs/balance.md).

![Windra in the middle lane](docs/midlane.png)

## First match

**Practice** is selected by default. It runs at 82% speed and reduces incoming combat damage to your hero by 40%. Enemy fountain damage is halved. Select **Change mode** for Standard at full speed.

Choose **Windra** (click a card or press 1–9, 0) and press **Enter**. Your base is in the southwest. Wait for the first wave at eight seconds, then follow it up the diagonal lane. Press **A** over the ground ahead to advance and attack nearby enemies. Aim **Q** through a line of creeps, use **W** for speed, and save **E** to shackle a hero who stands in front of a creep or another hero. **R** unlocks at level six.

Each base stands on a high-ground plateau with a ramp down to every lane, the river runs through low ground between gentle banks, and four jungle ledges rise above the lanes, each with three wide ramps. You see only your own height or lower: high ground stays dark until one of your team stands up there or a Watchlight looks over it, and an attack from below misses one time in four. Attacking or casting down from the high ground reveals you for about a second. Buy a **Watchlight** at the shop (75 gold, from a team stock that refills one every 90 seconds), press its slot key (1–6) and click the ground within 500 to plant it: for six minutes it sees 1600 around over cliffs and trees. Enemies see it only when one of their heroes comes close, and two hits break it.

Break both towers in one lane to expose the enemy core. Gold diamonds mark protected buildings. Stay behind your creeps near towers and out of the inner fountain ring at the enemy base, which burns heroes. Destroy the core to win. A red targeting line and alert sound warn you before a tower fires. Move out of range to break its lock. If you die, the recap lists the final hit and the largest sources of damage in the last eight seconds. Kill credit can go to a hero who helped the tower.

| Key | Hero | Q | W | E | R |
| --- | --- | --- | --- | --- | --- |
| 1 | Windra · marksman | Powershot | Windrun | Shackleshot (stun) | Focus Volley (channel) |
| 2 | Svardan · vanguard | Great Cleave | Warcry | Storm Hammer (stun) | God's Strength |
| 3 | Rylith · frostcaller | Crystal Nova | Arcane Mend | Frostbite (root) | Glacial Comet |
| 4 | Tor · initiator | Avalanche (stun) | Craggy Exterior | Aftershock | Landslide |
| 5 | Mortessa · assassin | Phantom Strike (onto an enemy) | Stifling Dagger | Venom Edge | Deathmark |
| 6 | Embra · nuker | Dragonfire | Ignite | Light Strike Array (stun) | Inferno |
| 7 | Sylvarch · warden | Sprout (root) | Living Grove | Nature's Call (summon) | Overgrowth |
| 8 | Mogrul · berserker | Counter Helix | Battle Fervor | Berserker's Call (taunt) | Culling Blade |
| 9 | Malvessa · hexer | Soul Drain | Hex | Earth Spike (stun) | Wraith Swarm |
| 0 | Kardun · sniper | Scatter Shot (knockback, silence) | Clockwork Grenade | Shrapnel | Big Bertha |
| ↑1 | Shendra · ganker | Magic Missile (stun) | Wave of Terror | Shrike Cry | Nether Swap |
| ↑2 | Tresdar · duelist | Overwhelming Odds | Press the Attack | Whetted Edge (passive) | Duel (taunt) |
| ↑3 | Vitrael · controller | Shardstrike | Glass Wall | Refraction | Kinetic Field |
| ↑4 | Dazelle · protector | Peal | Ward Chime | Hallowed Grave | Choir of Bells |

The kits use stuns, roots, silences, hexes, taunts, duels, slows, knockback, an execute, a summon, damage over time, lifesteal, channels, auras, delayed strikes and map-wide artillery. Your active effects show as icons above the console, each sweeping round as its time runs out, and rings and icons mark them on every unit. [docs/heroes.md](docs/heroes.md) lists every number. Hover a spell to see its effect, mana cost, cooldown and reach, and its numbers at this rank and the next. Earn gold from last hits (lane creeps and jungle creatures), kills, assists, towers and passive income. You share experience with nearby allies. Every item is stocked at your fountain's main shop. Basic parts combine into 29 completed items, 18 of them with an active, including three boots upgrades that each branch into final boots of their own. The shop's shelves (Boots, Attack, Defence, Magic, Support, Consumables) lay items out as a tree from Basic to Upgrade to Final: click an item to see what it builds from and what it builds into. Purchases made away from a shop wait in your stash until your own courier brings them out: every hero, bots included, has one, and **C** sends yours. Every hero also starts with a **Lodestar Scroll** and gets another each time it dies (more cost 100 gold): press **T** and click a friendly tower or your fountain, and after a three-second channel you appear beside it. A stun, a silence or any order breaks the channel and keeps the scroll, and enemies who can see the spot watch the marker. [docs/items.md](docs/items.md) lists every item, recipe and price.

## The jungle and the Undertide

Each side's jungle holds five neutral camps: a small pull camp of Mire Imps beside the bottom lane, two medium camps (Ridge Lynxes and a Hollow Shaman that mends them), a large camp (a Stone Warden that slams and stuns, with two Shard Sprites) and an elder camp of two Elder Drakes whose fire splashes and slows. Camps fill at 0:30, then on every minute mark when their spawn box is empty (a Watchlight standing in the box keeps it empty, so a ward can block a camp), so drawing a camp out just before the minute stacks a second set. Creatures fight back when struck, chase a little, then walk home and heal; lead them into your lane creeps to pull a wave. Towers ignore them unless they strike the tower's own heroes.

Tharvok, the Undertide, waits in a pit in the southeast river: a basin of low ground the river runs through, with a gentle bank down into it from each side's jungle. From the rim you see down into the pit, but not up out of it, and his blows up at heroes on the rim miss one time in four, as anyone's do uphill. He grows tougher every minute, bashes, sends out shockwaves and returns to his pit when drawn too far. His fall is announced to both teams. He drops the **Tide Ember** (its carrier rises where they fell five seconds after their next death; it fades unused after five minutes), and from his second fall a **Deep Pearl** too (V heals to full over five seconds; any blow breaks it). He returns 8 to 11 minutes later. The minimap marks his pit with his face and each camp with its creatures' face, greyed while your team believes the camp empty: you only learn whether he is up by looking. Bot supports pull and stack, cores farm the jungle once the laning stage is over, and three or more healthy bots take him from about 15 minutes (10 when their team is ahead) or move earlier to contest him, though after a won fight they take a tower nearer than his pit first.

## Controls

Controls below lead with the **Godot 3D client**, with **2D fallback** differences noted where they differ (see also [docs/items.md](docs/items.md#controls)).

| Input | Action (Godot 3D client; 2D fallback notes) |
| --- | --- |
| Right click on battlefield | Move, or attack an enemy / deniable ally under the cursor (2D fallback: left or right click moves/attacks) |
| Left click on battlefield | Select and inspect a unit, or confirm an aimed spell / ward / teleport / attack-move |
| A / S / D | `A` then left click to attack-move (2D fallback: `A` attack-moves toward cursor immediately) / stop / hold position |
| Q W E R | Hold to aim, release over the battlefield to cast (releasing over HUD/shop cancels; right click cancels); self abilities cast at once; out of range, walks into range first |
| Ctrl + Q W E R or click + | Learn a skill rank |
| H | Walk back to your fountain to heal |
| T | Aim a Lodestar Scroll: left click a friendly tower or your fountain (on the battlefield or the minimap) to teleport there after a 3 s channel; right click cancels. Stun, silence, S or any order breaks the channel |
| Right click on a Tide Ember or Deep Pearl | Walk over and pick it up |
| V | Drink a Deep Pearl |
| L | Taunt: your hero laughs or taunts (a short cooldown stops spam) |
| B (Shop tile) | Open or close the Armory: left-click a **shop tile** to inspect its recipe, **right-click or double-click** a shop tile to buy it, **Tab + left-click** (or the Goal button) to set a quick-buy goal — while **AUTO** is on (default), setting a goal auto-buys affordable parts immediately (2D fallback: left-click buys, right-click sets goal) |
| N / Quick-buy slot | Press `N`, or left/right click the **quick-buy slot** to buy the goal's next part; **Shift + right-click** clears the goal; click **AUTO** to toggle automatic purchases |
| 1–6 (Inventory slots) | Use the item in that slot (aimed at the cursor); a Watchlight's key aims it and a left click plants it; a Lodestar Scroll's key aims it like `T` |
| Right click an inventory or stash slot | Sell an **inventory slot** at any shop (click twice to confirm in Godot) or a **stash slot** at your fountain for half its price (Lodestar Scroll cannot be sold) |
| C / Shift + C | Send your own courier with your stash / call it home |
| Y | Buy back while dead |
| Minimap | Left click to look, right click to move (cancels an armed aim first); `T` + left click teleports |
| Screen edges or arrows | Pan freely (edge pan is on by default) |
| Shift + left drag or middle drag | Grab the map and move it |
| F1 | Tap to centre on your hero; hold to follow it until you let go |
| Scroll / hold left Option or Alt | Zoom / display attack range |
| Option or Alt + left click (field or minimap) | Ping for your team, at most three in five seconds: on an enemy hero or a fight your bots converge and fight, on an enemy structure they group and push it, on your own tower they defend it, elsewhere they gather. Bots ping when they call a push |
| Hold Tab | Scoreboard (hover item icons to read their names; with the shop open, no scoreboard: `Tab + left-click` sets the quick-buy goal) |
| M / F | Mute / fullscreen |
| 1–9, 0 / Shift + 1–4 | Pick one of the first ten / last four heroes on the select screen |
| B on the select screen (Godot client) | Cycle the enemy bots' level: easy, normal or hard (`-- --difficulty hard` from the command line) |
| Esc | Close shop, cancel aim, clear selection, pause a match or quit from hero select |

## Build and play

Install [stable Rust](https://rustup.rs/). On macOS, install the Xcode Command Line Tools. On Debian or Ubuntu, install the native libraries with `sudo apt install build-essential libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev`. On Windows, use the MSVC Rust toolchain and Visual Studio C++ Build Tools.

```sh
git clone https://github.com/odripads/eclipse-lanes.git
cd eclipse-lanes
cargo run --release --locked
```

On macOS, `sh scripts/package-mac.sh` creates a locally signed app and ZIP under `dist/`. The bundle is ad hoc signed and has no Apple notarization. After building, the game runs offline with no account, asset downloads or model server.

## Scope

Version 0.1 has three lanes, sixteen hero kits (two with controllable summons), levels to 30 with talent trees, 50 items (parts, recipes, actives and consumables, the Watchlight ward and the Lodestar teleport scroll among them) stocked at the base shop, a stash and a courier for every hero, three height tiers (river, lanes and jungle, base and ledge plateaus; cliffs block movement and sight, ramps cross them), fog of war (each team sees only what its heroes, creeps, couriers, buildings and wards see; groves and higher ground block sight) and rule-based bots that play every kit with only their own team's vision. Each match deals ten of the sixteen heroes, so no hero appears twice. Every hero has a forged sprite, portrait, and painted ability sheet. Groves, cliffs and deep water block movement: units path round them. It also has ten neutral camps and a river boss (see above). The Godot client plays online too: two players, Mac or Windows, host and join over Tailscale ([how to play online](docs/online.md)).

The simulation runs at 30 ticks per second independently of the renderer. Units are pre-rendered 3D sprites. Sound effects, the announcer and the music were generated for the game with ElevenLabs (see [assets/sfx](assets/sfx/README.md)). See [Contributing](CONTRIBUTING.md) for the code guide and test commands.

## License

Code and original art are released under the [MIT license](LICENSE). The bundled [Cinzel](assets/cinzel-OFL.txt) and [Manrope](assets/manrope-OFL.txt) fonts are distributed under the SIL Open Font License 1.1. Manrope is a static instance at weight 600.
