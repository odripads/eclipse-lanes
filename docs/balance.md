# Eclipse balance: self-play measurements and tuning

Goal (owner's 2015-era brief): laning that matters, comebacks possible, every hero viable.
The first passes aimed at matches of roughly 30–45 minutes (a median of 30–40 sim minutes,
every hero's win rate within 45–55%, changing numbers only). After the second playtest the
target is a median of about 22–27 minutes, reached mainly through bots that turn won fights
into towers (round p2), with no per-hero changes and every hero inside `balance_roster`'s
35–65%. Everything here is bot-vs-bot self-play on the shared Rust sim.

## How it is measured

`src/selfplay.rs`, module `balance`:

```sh
# 1000 matches, seeds 1..500, each lineup from both sides; a markdown report on stdout
ECLIPSE_BALANCE_N=1000 ECLIPSE_BALANCE_OUT=/tmp/report.md \
  nice -n 15 cargo test --release --lib balance_batch -- --ignored --nocapture
```

Knobs: `ECLIPSE_BALANCE_N` (matches, rounded up to pairs; default 400), `ECLIPSE_BALANCE_SEED`
(first seed, default 1), `ECLIPSE_BALANCE_THREADS` (default all cores but two),
`ECLIPSE_BALANCE_CAP` (sim seconds before a match counts as undecided, default 5400),
`ECLIPSE_BALANCE_OUT` (also write the report to this file).

- Every match fields ten of the fourteen heroes, each exactly once. Pair *k* deals a seeded
  random lineup (`lineup(seed + k)`, which also fixes lanes: slot 0 of each side plays mid
  alone, slots 1–2 and 3–4 share the side lanes) and plays it twice, once from each side, with
  the same match seed. Side advantage cancels out of every hero's numbers; it shows up only in
  the Dawn win rate.
- All ten heroes are bots (`autopilot`), stepped at 0.1 s (three 1/30 s sim ticks). Results are
  deterministic per seed whatever the thread count; the test replays the first match and checks
  it.
- Per hero: picks, win rate with its 95% interval (±3.1 points at 1000 picks; with fourteen
  heroes each plays about five matches in seven), win rate when playing mid, kills / deaths /
  assists per match, gold per minute (every gain, passive income included), experience per
  minute, damage per minute to every enemy (creeps and structures too) and to enemy heroes
  only, last hits, median time to level 6 and level 11, end level and end net worth.
- Per match: length distribution, kills, kills by 10:00, first blood, first tower, first inner
  tower (from then on a core can be hit), structures down by 10:00, 15:00 and 20:00, the net
  worth gap at 15:00 and comebacks (the side behind on net worth at 15:00 wins). Since round p2
  also what follows a team wipe (all five of a side dead) or a two-hero edge (one side two
  heroes up on the other): how often a structure of the side behind falls within 60 s.
- "Hero damage" is read off health lost by enemy heroes each step, shared by the heroes the sim
  credits with hurting them in that step (`dmg_by`); the sim has no per-source damage counter,
  so it is a close estimate, not exact.
- Ten heroes play every match, so the win rates, weighted by picks, always average 50%: one
  hero's nerf lifts the others a little, so rounds move heroes that were not touched.

A 1000-match round takes 5–25 minutes on six threads of an M2 Air, depending on what else the
machine is running (the matches got twice as long during tuning). `balance_roster` in
`cargo test --release` still plays its own 400 matches as the regression guard.

## Result

### Sixteen heroes, level 30 and talents (round w2)

Bramgar and Vespera join the roster, heroes level to 30 with four talent tiers, and the bots pick
their talents. On `balance_roster`'s 400 matches (seed `0xB417`) every hero wins 42.6–56.6%
(Bramgar 42.6%, Vespera 45.7%), Dawn wins 200 of 400 and a match lasts 25:31 on average. Bramgar
first played at 33% (a ranged carry whose bear took his last hits for nobody): the Spirit Bear's
and the Familiars' kills now count as their master's, the bear hits for 55/70/85/100, and Bramgar
starts with 720 health, 60 damage and a 0.84 s attack; Vespera starts with 610 health and 50
damage. Every match fields ten of the sixteen heroes.

### Playtest 2: objective bots and shorter matches (round p2)

Bots now take a structure after a won fight from 4:00, group from 10:00, let towers go from
30:00 and take Tharvok from 10:00 when ahead, and the player can ping them (Alt + left click).
Towers have 4500 / 7500 health and cores 18000, and the creep siege bonus starts at 23:00. On
1000 matches (seeds 500001–500500, every lineup played from both sides) the median match lasts
26:03 (p10 19:34, p90 32:04), against 31:37 (p10 23:56, p90 40:49) on cook before the round; each
hero wins 41.8–55.7% and Dawn 48.2%. A two-hero edge ends in a structure within a minute half the
time (41% before). See "Round p2" and the "Playtest-2 report"; the rest of this section describes
the builds before it.

### Integrated build: fourteen heroes, items and the 2015 bots (round i1)

The playable build adds four heroes (Shendra, Tresdar, Vitrael, Dazelle), the high-ground tiers, the
item economy (stash, couriers, recipe shopper, hidden shops, Watchlight wards), the bots' roles,
difficulty levels and laning, and the round-5 fixes. On `balance_roster`'s 400 matches, with
every bot buying its item build, each hero wins 45.3–55.8%. On 1000 fresh matches with every
lineup played from both sides, each hero wins 44.4–57.1% and Dawn 47.6%; the median match lasts
31:05 (p10 24:16, p90 39:47) and has 48 hero kills (1.6 a minute). See "Round i1" for the
nudges and "Integration report" for the fresh-seed report. The rest of this section describes
the ten-hero build before these merges.

### Ten heroes, after the jungle merge (round m1)

With the jungle, Tharvok and cook's roster merged, every hero wins 48.0–51.8% on 2000
fresh-seed matches and 48.1–51.5% on the 2000 tuning matches. Dawn wins 51.5% fresh and 50.8%
on the tuning seeds. The fresh median match lasts 36:05 (p10 27:08, p90 44:05), against 16:28
before the pacing pass. Fresh seeds are 300001–301000; seeds 1–1000 were used for tuning.

| Hero | Original (1000) | Merged, m0 (1000) | m1, seeds 1–1000 (2000) | m1, fresh (2000) |
| --- | --- | --- | --- | --- |
| Windra | 48.9 | 49.9 | 48.1 | 48.1 |
| Svardan | 55.3 | 51.3 | 51.1 | 50.4 |
| Rylith | 46.1 | 49.7 | 49.8 | 50.6 |
| Tor | 51.5 | 50.5 | 51.2 | 49.8 |
| Mortessa | 57.5 | 55.7 | 51.5 | 51.8 |
| Embra | 48.3 | 45.5 | 49.1 | 48.0 |
| Sylvarch | 48.5 | 48.5 | 50.1 | 50.8 |
| Mogrul | 50.7 | 50.9 | 49.0 | 49.1 |
| Malvessa | 48.3 | 51.1 | 50.8 | 50.4 |
| Kardun | 44.9 | 46.9 | 49.5 | 51.1 |

Win % has a 95% interval of ±3.1 points at 1000 matches and ±2.2 at 2000 (these ten-hero runs
fielded every hero in every match).

| Match length | min | p10 | p25 | median | mean | p75 | p90 | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| original | 10:35 | 13:35 | 14:50 | 16:28 | 16:44 | 18:14 | 20:28 | 26:05 |
| merged, m0 | 20:46 | 27:22 | 31:30 | 36:07 | 35:54 | 40:38 | 43:53 | 50:37 |
| m1, seeds 1–1000 | 18:59 | 27:22 | 31:29 | 36:21 | 35:58 | 40:39 | 43:56 | 56:06 |
| m1, fresh | 19:57 | 27:08 | 31:08 | 36:05 | 35:55 | 40:57 | 44:05 | 54:06 |

| Minutes | < 20 | 20–25 | 25–30 | 30–35 | 35–40 | 40–45 | 45–50 | ≥ 50 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| original | 87% | 12% | 0% | 0% | 0% | 0% | 0% | 0% |
| merged, m0 | 0% | 4% | 14% | 26% | 27% | 22% | 6% | 0% |
| m1, seeds 1–1000 | 0% | 4% | 15% | 24% | 28% | 22% | 6% | 0% |
| m1, fresh | 0% | 4% | 15% | 26% | 25% | 23% | 7% | 0% |

| Per match (median) | Original | Merged, m0 | m1, fresh |
| --- | --- | --- | --- |
| Hero kills | 48.0 | 97.0 | 95.0 |
| Kills per minute | 3.0 | 2.6 | 2.6 |
| Kills by 10:00 | 22.0 | 10.0 | 10.0 |
| First blood | 2:02 | 2:03 | 2:03 |
| First tower | 5:02 | 9:01 | 9:13 |
| First inner tower (a core opens) | not measured | 21:31 | 21:50 |
| Net worth gap at 15:00 | 5573.0 | 3510.5 | 3359.5 |
| Level 6 (fastest–slowest hero) | 3:59–5:24 | 6:01–7:51 | 6:01–7:59 |
| Level 11 (fastest–slowest hero) | 10:11–11:13 | 12:34–15:48 | 12:42–15:58 |
| Comebacks: behind at 15:00 and won | 21.8% | 30.4% | 30.7% |
| … behind by 5000+ and won | 9.5% | 10.9% | 12.2% |
| Dawn wins | 53.7% | 51.3% | 51.5% |

Originally 27% of matches ended before 15:00, so its comeback rate counts only the 731 that
reached it. Longer matches and the jungle lowered the kill rate from 3.0 to 2.6 a minute; the
longer careful laning phase also halved kills by 10:00 (22 → 10).

## Starting point (before tuning)

| Hero | Picks | Win % (±95%) | Mid win % | K / D / A | GPM | XPM | Dmg / min | Hero dmg / min | CS | Lvl 6 | Lvl 11 (reached) | End lvl | End worth |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Windra | 1000 | 48.9 (±3.1) | 51.3 | 5.1 / 4.7 / 10.3 | 460 | 649 | 5224 | 1696 | 53 | 3:59 | 10:11 (99%) | 14.1 | 6017 |
| Svardan | 1000 | 55.3 (±3.1) | 48.0 | 5.6 / 4.8 / 8.5 | 433 | 638 | 2959 | 897 | 35 | 5:13 | 10:47 (99%) | 14.0 | 5751 |
| Rylith | 1000 | 46.1 (±3.1) | 44.6 | 4.4 / 5.6 / 10.5 | 408 | 625 | 4433 | 1608 | 36 | 4:32 | 10:49 (98%) | 13.8 | 5148 |
| Tor | 1000 | 51.5 (±3.1) | 46.7 | 3.5 / 5.7 / 10.9 | 370 | 618 | 2206 | 780 | 26 | 5:24 | 11:13 (96%) | 13.7 | 4601 |
| Mortessa | 1000 | 57.5 (±3.1) | 56.6 | 9.6 / 3.3 / 7.6 | 553 | 657 | 2580 | 1100 | 43 | 4:54 | 10:11 (99%) | 14.3 | 7929 |
| Embra | 1000 | 48.3 (±3.1) | 50.5 | 4.5 / 5.7 / 10.1 | 443 | 629 | 5652 | 2018 | 54 | 4:25 | 10:48 (98%) | 13.9 | 5684 |
| Sylvarch | 1000 | 48.5 (±3.1) | 55.6 | 3.3 / 5.3 / 9.7 | 354 | 631 | 1593 | 639 | 27 | 4:25 | 10:32 (98%) | 13.9 | 4199 |
| Mogrul | 1000 | 50.7 (±3.1) | 52.6 | 6.1 / 3.8 / 8.0 | 477 | 646 | 3565 | 1143 | 55 | 4:36 | 10:20 (100%) | 14.1 | 6587 |
| Malvessa | 1000 | 48.3 (±3.1) | 46.0 | 3.9 / 5.8 / 11.5 | 381 | 630 | 2990 | 1192 | 26 | 4:24 | 10:41 (98%) | 13.9 | 4610 |
| Kardun | 1000 | 44.9 (±3.1) | 48.4 | 3.6 / 4.9 / 10.6 | 395 | 627 | 3504 | 1275 | 38 | 4:30 | 11:00 (98%) | 13.8 | 5078 |

1000 matches, 1000 decided (0 undecided at the cap); Dawn wins 53.7%.

| Match length | min | p10 | p25 | median | mean | p75 | p90 | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sim time | 10:35 | 13:35 | 14:50 | 16:28 | 16:44 | 18:14 | 20:28 | 26:05 |

| Minutes | < 20 | 20–25 | 25–30 | 30–35 | 35–40 | 40–45 | 45–50 | ≥ 50 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| matches | 871 (87%) | 124 (12%) | 5 (0%) | 0 (0%) | 0 (0%) | 0 (0%) | 0 (0%) | 0 (0%) |

| Per match | median | mean | p10 | p90 |
| --- | --- | --- | --- | --- |
| Hero kills | 48.0 | 49.6 | 36.0 | 65.0 |
| Kills per minute | 3.0 | 2.9 | 2.5 | 3.4 |
| Kills by 10:00 | 22.0 | 21.6 | 17.0 | 26.0 |
| First blood | 2:02 | 2:10 | 0:37 | 3:59 |
| First tower | 5:02 | 5:29 | 3:36 | 8:10 |
| Net worth gap at 15:00 | 5573.0 | 6598.8 | 1016.0 | 13235.0 |

Comebacks (the side behind on net worth at 15:00 wins): 21.8% of 731 (159); behind by 2000+: 16.0% of 588; by 5000+: 9.5% of 411.

_1000 matches, seeds 1–500 from both sides, at commit 97a1f66._


### Read of the starting point

**Pacing was half the target.** The median match ran 16:28 and 87% ended inside 20 minutes;
heroes hit level 6 at 4:00–5:30 and level 11 at 10–11 minutes, the first tower fell at 5:02 and
there were 22 kills by 10:00 (3 a minute all game). The causes, all numbers:

- The experience curve (120 + 95 per level: 2025 to level 6, 6425 to 11) is about the classic
  2015 curve, but experience comes faster than it did there: 2 XP a second for free, 62 XP for
  every lane creep, melee or ranged, and a shared kill pays 25% more per extra hero in range.
- Only two towers per lane stand in front of a core, they had 3600 / 4600 health with no armour,
  and a core (8000) opens as soon as any one inner tower falls.
- The bots' schedule was set for 12–25 minute games: careful laning ends at 5:00 (`LANING_END`),
  they group up from 9:00 (`GROUP_TIME`) and stop defending towers at 20:00 (`LATE_DEFENCE`);
  creeps hit structures harder every minute from 14:00 (`STALL_TIME`, +100% a minute) and
  respawns climb steeply from 25:00 (`LATE_RESPAWN`).

**Heroes.** Two heroes sat outside 45–55% and one at its edge:

- **Mortessa 57.5%** has the kit that secures kills and snowballs on them: the fastest attack
  (0.68 s), the fastest legs (350), attack growth 6.2 a level (only Mogrul's matches it), Shadow
  Step 90–240 + 0.6 ATK every 9 s, and Deathmark's 150–300 + 0.6 ATK strike with a 4 s bind
  that adds 25–45% to her attacks and steps after a fleeing target for up to three more
  110–210 + 0.6 ATK strikes. 9.6 kills a match (next best 6.1), the top GPM (553) and net worth.
- **Svardan 55.3%**: Great Cleave is the cheapest sustained area damage in the roster
  (100–265 + 0.5 ATK in 270 for 40 mana, every 5 s), on a 640 + 86 health frame with two area
  stuns (Charge 0.6–1.2 s, Earthsplitter 1–1.5 s in 380).
- **Kardun 44.9%**: the slowest hero (300), the smallest caster mana pool (300 + 32) for 70 / 90
  / 150 mana spells, Scatter Shot's knockback pushes enemies out of his team's reach, and Big
  Bertha (250–500) lands 1.5 s after the call.
- Rylith (46.1%) is the frailest frame (470 + 76) and stands 500 from her target; she dies 5.6
  times a match.

Comebacks were rare once a side fell behind: the side behind on net worth at 15:00 won 21.8% of
the time, 9.5% when 5000 or more behind.


## Tuning rounds

Rounds 1–4 replay the same 1000 matches (seeds 1–500, both sides). From round 5 every change is
also checked on seeds it was not tuned on (100001–100500, then 200001–201000), so the result is
not fitted to one set of lineups. Between rounds on fixed
seeds an untouched hero still moves by up to 4–5 points: the ten rates share one average, and a
change anywhere reroutes every fight after it.

### Round 1: pacing (commit "Balance round 1")

Short pilot runs of 200 matches each picked the package; each lever's effect on the median:

| Step | Median | Note |
| --- | --- | --- |
| start | 16:28 | |
| experience ×1.5, towers 5000 / 7000, core 12000, tower shot 170, creep growth /800, stall from 30:00 at half the ramp, late respawns from 40:00 | 21:43 | first tower 8:01, level 6 at ~6:30 |
| + bots group from 15:00 and guard towers until 35:00 | 25:08 | |
| + inner towers 8500, core 16000 | 27:33 | |
| (+ 12% hero health, 15% health growth: tried, reverted) | 26:57 | kills 3.2 → 3.0 a minute only, and it lifted the melee frames (Mortessa 64%) over the casters (Embra 39%) |
| + kill gold 200 + 14 per level, assists 65 | 27:34 | comebacks 21.5 → 25.5% |
| + careful laning until 8:00 | 27:52 | kills by 10:00 19 → 11 |
| + outer / inner towers 6000 / 10000, core 22000, creep growth /1000 | 31:37 | first tower 8:36 |
| + stall from 35:00 | 30:57 | the 1000-match round |

Kept: experience 180 + 140 per level; tower health 6000 / 10000, core 22000, tower shot 170;
creep growth 1 + t/1000; creep siege bonus from 35:00 at +50% a minute; steep respawns from
40:00; hero kill gold 200 + 14 per victim level (was 240 + 20), assists 65 (80); bot laning
phase to 8:00, grouping from 15:00, towers guarded until 35:00.

Longer games then favoured the melee frames, which scale with levels and items, over the
casters, whose nukes are fixed numbers: Mortessa 64.2%, Svardan 60.2%, Tor 56.4% against Embra
42.2%, Kardun 44.4%, Sylvarch 44.6%, Rylith 45.0%, Malvessa 45.4%.

### Round 2: frames

- Mortessa: attack growth 6.2 → 5.2, attack period 0.68 → 0.72 s, health growth 100 → 94.
- Svardan: Great Cleave cooldown 5 → 6 s, health growth 86 → 80.
- Tor: health growth 96 → 91.
- Embra: health 555 → 575, growth 88 → 93. Rylith: 470 → 490, growth 76 → 80. Malvessa: growth
  87 → 91.
- Kardun: move speed 300 → 310, mana 300 → 330.
- Sylvarch: Sprout 30/42/54/66 → 36/50/64/78 a second.

Mortessa 64 → 58%, Svardan 60 → 57%, Embra 42 → 47%, Sylvarch 45 → 47%. Rylith, Malvessa and Kardun did
not move: health and legs were not what they were missing.

### Round 3: signature spells

- Mortessa: Deathmark strike 150/225/300 → 120/180/240, step strikes 110/160/210 → 90/130/170,
  attack 63 → 60. Her kills came from the bind: a fleeing target eats up to four strikes.
- Svardan: Earthsplitter 260/390/520 → 240/360/480, stun 1/1.25/1.5 → 0.85/1.05/1.25 s.
- Tor: health 700 → 680, growth 91 → 88.
- Kardun: Scatter Shot 70–205 → 80–230, Big Bertha 250/375/500 → 300/450/600 (a 1.5 s
  warning should pay off when it lands).
- Rylith: Crystal Nova 95–275 → 105–300, Arcane Mend 65–185 → 80–215.
- Malvessa: Wraith Swarm 50/70/90 → 55/80/105 a strike, Soul Drain cooldown 7 → 6 s.
- Sylvarch: Living Grove 20–56 → 24–66 a second.

Rylith 45 → 52%, Kardun 44 → 52%, Mortessa 58 → 55%, Svardan 57 → 54%. Malvessa fell to 41.6%: the
faster Soul Drain (75 mana) spent the pool her Hex (90) and Wraith Swarm (150) need. Embra,
untouched, fell to 41.6% and Mogrul, untouched, rose to 55.2% as the other frames weakened.

### Round 4: the last outliers

- Embra: health 575 → 600, growth 93 → 98; Ignite 30–75 → 35–86 a second.
- Malvessa: health 555 → 580, growth 91 → 96, mana growth 45 → 50; Soul Drain back to 7 s.
- Mogrul: health 780 → 760, attack growth 6.6 → 6.2.
- Mortessa: attack period 0.72 → 0.74 s. Windra: attack 50 → 52.

Eight of ten inside 45–55%; Mogrul stayed at 55.2% (his health and attack growth were not his
edge) and Malvessa reached only 43.0%.

### Round 5: Mogrul's sturdiness, Malvessa's damage (fresh seeds)

- Mogrul: damage taken 0.89 → 0.92, God's Strength bonus damage 50/75/100 → 40/60/80.
- Malvessa: Soul Drain 90–255 → 100–280, Grave Chill 60–165 → 75–195.

On fresh seeds every hero landed inside 46.5–53.3%: Malvessa 43.0 → 47.5%, Embra 46.4 → 50.7%,
Mogrul 55.2 → 46.5%. Replaying seeds 1–500 to check, Mogrul came out at 44.2%: the
sturdiness cut overshot. The match length did not move (median 31:25 fresh, 30:41 on seeds
1–500), and the side behind at 15:00 won 31–34% of the time.

### Round 6: Mogrul back to the middle (2000 matches)

- Mogrul: damage taken 0.92 → 0.90.

Seeds 1–1000, both sides: every hero 45.3–53.6%, Mogrul 49.6%. Windra (45.8%) and Kardun
(45.3%) sat close to the lower edge, Svardan (53.6%) close to the upper one.

### Round 7: centring (2000 fresh matches)

- Windra: health 540 → 555, growth 85 → 88.
- Kardun: health 620 → 635, growth 97 → 100.
- Svardan: health 640 → 630.

On fresh seeds (200001–201000, both sides) every hero landed inside 47.0–52.4%, and on seeds
1–1000 inside 47.9–54.9%. Svardan is the one hero still leaning (52.0% and 54.9%, 53.5% over
all 4000); if later rounds see him past 55%, Great Cleave's cooldown (6 s) is the next lever.

### Merge baseline: jungle, Tharvok and cook's roster (m0)

The merge kept the global pacing package above and started per-hero frames from cook's values.
On seeds 1–500 (1000 matches), the jungle did not shorten matches: the median was 36:07, p10
27:22 and p90 43:53. Camp bounties therefore stayed at cook's values (13/20/26/50/20/66 gold by
creature, plus 150 last-hit gold per camp). Mortessa (55.7%), Embra (45.5%) and Kardun (46.9%) were
the only heroes outside the 47–55% target; Dawn won 51.3%.

### Round m1: three base-stat corrections (4000 validation matches)

- Mortessa: attack growth 6.2 → 5.6, attack period 0.68 → 0.70 s.
- Embra: health 575 → 595, health growth 90 → 96.
- Kardun: mana 300 → 330.

Seeds 1–1000 put every hero at 48.1–51.5%, Dawn at 50.8% and the median at 36:21. The untouched
fresh seeds 300001–301000 confirmed it: every hero at 48.0–51.8%, Dawn at 51.5% and the median at
36:05. No further tweak or jungle-bounty scaling was needed. These per-hero numbers remain
provisional for later bot and map merges; the global pacing package is the stable result.

### Round i1: integration nudges (fourteen heroes, items, 2015 bots)

Merging the round-5 fixes on top of the shop and bot work left `balance_roster` (400 matches,
bots on their item builds) with Mogrul at 66.9%, outside the test's 35–65% band, and Sylvarch at
37.4%, outside the integration target of 42–58%. Dawn won 46.75%. Per-hero base stats moved,
with no change to the global pacing:

- Mogrul: attack period 0.80 → 0.84 s, damage taken 92 → 100%.
- Sylvarch: health 630 → 660, damage taken 90 → 84%.
- Tresdar: attack period 0.75 → 0.77 s, damage taken 95 → 99%.
- Shendra: damage taken 94 → 96%.
- Rylith: damage taken 95 → 97%.
- Windra: health 520 → 553, health growth 82 → 87.
- Embra: damage taken 100 → 94%.
- Kardun: damage taken 90 → 86%.

| Win % | `balance_roster`, merged, before | `balance_roster`, round i1 | Fresh seeds, both sides (1000) |
| --- | --- | --- | --- |
| Windra | 47.0 | 49.5 | 49.3 |
| Svardan | 54.3 | 47.1 | 53.1 |
| Rylith | 55.1 | 50.9 | 52.5 |
| Tor | 48.7 | 52.7 | 47.5 |
| Mortessa | 48.2 | 46.8 | 48.3 |
| Embra | 45.4 | 48.9 | 47.5 |
| Sylvarch | 37.4 | 45.3 | 44.4 |
| Mogrul | 66.9 | 51.2 | 57.1 |
| Malvessa | 49.5 | 52.4 | 45.8 |
| Kardun | 45.2 | 46.6 | 49.7 |
| Shendra | 53.8 | 52.4 | 51.6 |
| Tresdar | 55.4 | 55.8 | 56.9 |
| Vitrael | 48.3 | 53.7 | 48.9 |
| Dazelle | 45.7 | 47.3 | 47.9 |
| Dawn | 46.75 | 45.75 | 47.6 |
| Average length | 30:55 | 31:37 | 31:44 |

In `balance_roster` each hero plays about 280 of the 400 matches, so a win rate has a 95%
interval of about ±6 points, and a change anywhere moves the rest: the first round, which
touched only Mogrul and Sylvarch, took Windra from 47.0 to 41.3% and Tresdar from 55.4 to 63.2%. A
trial of Tresdar's attack period at 0.78 s put Mogrul back at 61.0%, so it stayed at 0.77 s.
Windra's buff first cut her damage taken to 94%; it moved into health (the same effective health)
because the kit's tooltip and Favor tests and the tower-shot test use her as their 100% damage
dummy. The fresh check then had Mogrul at 58.3%, so his damage taken went from 97 to 100%; the
last two columns are that final state. The fresh seeds are 400001–400500, played from both
sides and never used for tuning.

`balance_roster` plays each seeded lineup once, so its Dawn share carries the lineups' luck as
well as the side's: it was 44.25–48.25% across the rounds. With every lineup played from both
sides Dawn wins 47.6% (±3.1), inside the 46–54% target. The most common completed item at the
end is the Clearwater Charm, at 18.4% of all of them (the guard is 22%).

### Round p2: objective-minded bots and shorter matches (playtest 2)

The second playtest found the matches too long (cook's median was 31:37) and bots that went back
to farming after a won fight instead of taking a tower. The target became a median of about
22–27 minutes, reached mainly through objective play, with no per-hero changes. The bot changes
(`laning.rs`, `pings.rs`, described in docs/heroes.md under *Objectives* and *Pings*):

- `plan_push`: from 4:00 (`PUSH_FROM`) a won fight turns into a push of the enemy structure
  nearest the group (outer towers, then the high ground, then the core): at a two-hero edge, a
  one-hero edge once the enemy core is open, or any edge once the enemy is down to two. Enemies
  back within 10 s count as up, a living Tide Ember holder counts twice, a defence against creeps
  alone gives way, and a tower under 30% is finished at even numbers. While laning it takes a
  fight won outright (three enemies down and two more of ours up).
- Grouping from 10:00 (`GROUP_TIME`); the carry farms its own lane only until 25:00
  (`CARRY_GROUP`); towers are let go from 30:00 (`LATE_DEFENCE`).
- Tharvok from 10:00 when ahead (`BOT_BOSS_AHEAD`), but after a won fight a structure nearer
  than his pit comes first.
- Lodestar Scrolls to a push when healthy and calm, and to a defence or a ping's call.
- Pings: the player's Alt + left click calls the free bots; the bots ping the pushes they call.

Pilot runs of 200 matches each (seeds 500001–500100 from both sides) picked the package:

| Step | Median | p10 | p90 | Note |
| --- | --- | --- | --- | --- |
| start (commit 81ce99c, 1000 matches) | 32:08 | 24:28 | 41:31 | a structure fell within 60 s of 73% of team wipes and 41.5% of two-hero edges |
| objective bots and pings | 33:10 | 24:48 | 41:34 | the defenders answer pushes too, so the length held |
| + group from 12:00, the carry until 25:00, towers let go from 30:00, siege bonus from 30:00, steep respawns from 35:00, respawn clock 1 s per 60 s | 30:59 | 23:34 | 37:05 | wipes → a structure 88% |
| + towers 5000 / 8500, core 18000, siege bonus from 25:00 | 27:22 | 21:08 | 33:36 | |
| merge cook f80d55b (goal auto-buy, one shop) | 27:34 | 21:08 | 34:00 | |
| (core 16000: tried, reverted) | 27:28 | 21:02 | 33:34 | an open core falls quickly anyway |
| (respawn clock 1 s per 45 s: tried, reverted) | 27:29 | 19:52 | 33:39 | only more stomps: 10% under 20:00 |
| + group from 10:00 | 27:14 | 20:44 | 33:31 | |
| + siege bonus from 23:00 | 27:12 | 20:44 | 33:02 | |
| + towers 4500 / 7500 | 25:33 | 19:27 | 31:38 | |
| the 1000-match round (seeds 500001–500500) | 26:03 | 19:34 | 32:04 | cook on the same seeds: 31:37, 23:56, 40:49 |

Kept: towers 4500 / 7500 and core 18000; creep siege bonus from 23:00 (+50% a minute, as
before); steep respawns from 35:00; the respawn clock 1 s per 60 s played; grouping from 10:00,
the carry until 25:00, towers let go from 30:00, pushes from 4:00 and Tharvok from 10:00 when
ahead.

The objective bots alone did not shorten matches: both sides got them, and the defenders answer a
push as readily as the attackers make one. What they changed is what a match is made of: a won
fight now ends at a tower (see the "Playtest-2 report"), and with that the bots' schedule and the
structures' health could come down without the late game turning into a stall.
Shorter matches cost the late scalers most, as round 1 found the other way round: on the same
1000 matches Mortessa fell from 46.6% on cook to 41.8%, the low end of a 41.8–55.7% spread (cook:
45.1–55.7%), and Svardan and Rylith rose to 55.0 and 55.7%. Every hero stays well inside
`balance_roster`'s 35–65%, which passes; per-hero changes were out of scope for this round
(recommendation 9).

## Every number changed

All in `src/sim.rs` unless marked; the kit entries in `src/kit.rs` and the ability lines in
`docs/heroes.md` carry the same numbers.

**Pacing**

| What | Before | After | Playtest 2 (round p2) |
| --- | --- | --- | --- |
| Experience to the next level | 120 + 95 × level | 180 + 140 × level | |
| Tower health, outer / inner (`TOWER_HP`) | 3600 / 4600 | 6000 / 10000 | 4500 / 7500 |
| Tower shot | 150 | 170 | |
| Core health (`CORE_HP`) | 8000 | 22000 | 18000 |
| Lane creep growth | 1 + t / 540 s | 1 + t / 1000 s | |
| Creep siege bonus on structures (`STALL_TIME`) | from 14:00, +100% a minute | from 35:00, +50% a minute | from 23:00, +50% a minute |
| Steep respawn timers (`LATE_RESPAWN`) | from 25:00 | from 40:00 | from 35:00 |
| Respawn time's clock term | 1 s per 90 s played | 1 s per 90 s played | 1 s per 60 s played |
| Hero kill gold | 240 + 20 × victim level | 200 + 14 × victim level | |
| Assist gold | 80 | 65 | |
| Bots play the careful laning phase until (`LANING_END`, `laning.rs`) | 5:00 | 8:00 | |
| Bots group up from (`GROUP_TIME`) | 9:00 | 15:00 | 10:00 |
| The carry farms its own lane until (`CARRY_GROUP`, `laning.rs`) | — | 35:00 | 25:00 |
| Bots guard their towers until (`LATE_DEFENCE`, `laning.rs`) | 20:00 | 35:00 | 30:00 |
| A won fight turns into a push from (`PUSH_FROM`, `laning.rs`) | — | 15:00 | 4:00 |
| Bots take Tharvok when ahead from (`BOT_BOSS_AHEAD`, `laning.rs`) | — | 15:00 | 10:00 |

A blank Playtest 2 cell is unchanged; a dash is a rule that came later. Before round p2 the
carry farmed until `LATE_DEFENCE` and the push after a fight began at `GROUP_TIME` (both came
with the 2015 bots), and Tharvok, from the jungle merge, was taken from 15:00 ahead or not.

**Heroes (rounds 1–7, before the jungle merge; rounds m1 and i1 and docs/heroes.md have the current frames)**

| Hero | Before | After |
| --- | --- | --- |
| Windra | health 540 (+85), attack 50 | health 555 (+88), attack 52 |
| Svardan | health 640 (+86); Great Cleave every 5 s; Earthsplitter 260/390/520, stun 1/1.25/1.5 s | health 630 (+80); Cleave every 6 s; Earthsplitter 240/360/480, stun 0.85/1.05/1.25 s |
| Rylith | health 470 (+76); Crystal Nova 95–275; Arcane Mend 65–185 | health 490 (+80); Crystal Nova 105–300; Arcane Mend 80–215 |
| Tor | health 700 (+96) | health 680 (+88) |
| Mortessa | health growth 100, attack 63 (+6.2), attack period 0.68 s; Deathmark 150/225/300, steps 110/160/210 | health growth 94, attack 60 (+5.2), attack period 0.74 s; Deathmark 120/180/240, steps 90/130/170 |
| Embra | health 555 (+88); Ignite 30–75 | health 600 (+98); Ignite 35–86 |
| Sylvarch | Sprout 30–66 a second; Living Grove 20–56 a second | Sprout 36–78; Living Grove 24–66 |
| Mogrul | health 780, attack growth 6.6, damage taken 89%; God's Strength +50/75/100 | health 760, attack growth 6.2, damage taken 90%; God's Strength +40/60/80 |
| Malvessa | health 555 (+87), mana growth 45; Soul Drain 90–255; Grave Chill 60–165; Wraith Swarm 50/70/90 a strike | health 580 (+96), mana growth 50; Soul Drain 100–280; Grave Chill 75–195; Wraith Swarm 55/80/105 |
| Kardun | health 620 (+97), speed 300, mana 300; Scatter Shot 70–205; Big Bertha 250/375/500 | health 635 (+100), speed 310, mana 330; Scatter Shot 80–230; Big Bertha 300/450/600 |

Tests that encoded the old balance were updated to the new numbers: the kill bounty and tower
shot assertions in `sim.rs`, the match length windows (`matches_complete_in_target_window` 20–50
minutes, `balance_roster` and `balance_both_teams_can_win` 25–45 minutes on average) and the
test match limit (30 → 60 minutes). Round p2 moved the windows down: each of
`matches_complete_in_target_window`'s matches must pass 15 minutes and their mean must fall in
20–35 minutes, and `balance_roster` and `balance_both_teams_can_win` hold the average to 20–35
minutes.

## Pre-merge final report (round 7, fresh seeds)

| Hero | Picks | Win % (±95%) | Mid win % | K / D / A | GPM | XPM | Dmg / min | Hero dmg / min | CS | Lvl 6 | Lvl 11 (reached) | End lvl | End worth |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Windra | 2000 | 49.0 (±2.2) | 46.4 | 10.0 / 8.6 / 20.2 | 421 | 539 | 6021 | 2008 | 110 | 5:57 | 14:50 (100%) | 14.9 | 8544 |
| Svardan | 2000 | 52.0 (±2.2) | 49.3 | 9.7 / 9.4 / 16.9 | 373 | 531 | 3172 | 985 | 70 | 7:38 | 16:00 (100%) | 14.7 | 7581 |
| Rylith | 2000 | 52.0 (±2.2) | 42.7 | 8.9 / 10.3 / 20.9 | 380 | 534 | 5437 | 2006 | 78 | 6:35 | 15:44 (100%) | 14.8 | 7304 |
| Tor | 2000 | 52.4 (±2.2) | 56.2 | 6.3 / 11.4 / 20.7 | 324 | 523 | 2397 | 885 | 48 | 8:12 | 17:14 (100%) | 14.5 | 6029 |
| Mortessa | 2000 | 50.1 (±2.2) | 50.3 | 15.4 / 7.7 / 14.7 | 442 | 533 | 2498 | 1119 | 73 | 7:43 | 15:45 (100%) | 14.7 | 9891 |
| Embra | 2000 | 49.3 (±2.2) | 54.5 | 9.7 / 9.4 / 20.4 | 432 | 535 | 7049 | 2648 | 125 | 6:23 | 15:29 (100%) | 14.8 | 8549 |
| Sylvarch | 2000 | 48.1 (±2.2) | 42.7 | 6.0 / 10.5 / 18.1 | 312 | 532 | 1832 | 738 | 50 | 6:17 | 15:33 (100%) | 14.7 | 5422 |
| Mogrul | 2000 | 47.0 (±2.2) | 51.8 | 11.5 / 7.2 / 16.4 | 428 | 535 | 4120 | 1418 | 107 | 6:57 | 15:28 (100%) | 14.8 | 9547 |
| Malvessa | 2000 | 51.2 (±2.2) | 48.6 | 7.9 / 10.6 / 22.0 | 348 | 533 | 3911 | 1517 | 54 | 6:11 | 15:18 (100%) | 14.8 | 6167 |
| Kardun | 2000 | 49.0 (±2.2) | 56.9 | 8.0 / 8.5 / 21.6 | 380 | 534 | 4556 | 1705 | 85 | 6:32 | 16:05 (100%) | 14.8 | 7664 |

2000 matches, 2000 decided (0 undecided at the cap); Dawn wins 52.2%.

| Match length | min | p10 | p25 | median | mean | p75 | p90 | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sim time | 18:53 | 24:36 | 27:01 | 30:56 | 31:49 | 36:27 | 40:30 | 50:39 |

| Minutes | < 20 | 20–25 | 25–30 | 30–35 | 35–40 | 40–45 | 45–50 | ≥ 50 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| matches | 4 (0%) | 246 (12%) | 620 (31%) | 534 (27%) | 363 (18%) | 201 (10%) | 31 (2%) | 1 (0%) |

| Per match | median | mean | p10 | p90 |
| --- | --- | --- | --- | --- |
| Hero kills | 90.0 | 93.6 | 66.0 | 127.0 |
| Kills per minute | 2.9 | 2.9 | 2.6 | 3.2 |
| Kills by 10:00 | 11.0 | 10.7 | 8.0 | 14.0 |
| First blood | 2:04 | 2:21 | 0:37 | 4:10 |
| First tower | 8:46 | 9:14 | 5:58 | 13:10 |
| First inner tower (a core opens) | 19:31 | 19:47 | 15:44 | 24:15 |
| Net worth gap at 15:00 | 3458.0 | 4063.8 | 630.7 | 8296.1 |

Comebacks (the side behind on net worth at 15:00 wins): 32.0% of 2000 (640); behind by 2000+: 25.7% of 1399; by 5000+: 16.5% of 660.

_2000 matches, seeds 200001–201000 from both sides, after round 7._


## Final report (post-merge round m1, fresh seeds)

| Hero | Picks | Win % (±95%) | Mid win % | K / D / A | GPM | XPM | Dmg / min | Hero dmg / min | CS | Lvl 6 | Lvl 11 (reached) | End lvl | End worth |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Windra | 2000 | 48.1 (±2.2) | 45.2 | 9.9 / 7.4 / 20.1 | 499 | 481 | 7621 | 1779 | 244 | 6:01 | 12:42 (100%) | 15.0 | 11783 |
| Svardan | 2000 | 50.4 (±2.2) | 45.2 | 9.4 / 9.9 / 17.7 | 388 | 480 | 3868 | 974 | 115 | 7:42 | 14:56 (100%) | 14.9 | 8724 |
| Rylith | 2000 | 50.6 (±2.2) | 50.5 | 8.5 / 11.1 / 20.1 | 371 | 480 | 5465 | 1732 | 97 | 6:24 | 14:50 (100%) | 15.0 | 7616 |
| Tor | 2000 | 49.8 (±2.2) | 50.3 | 6.1 / 11.8 / 21.4 | 330 | 478 | 2813 | 861 | 76 | 7:59 | 15:58 (100%) | 14.9 | 6736 |
| Mortessa | 2000 | 51.8 (±2.2) | 51.1 | 17.5 / 6.9 / 15.4 | 533 | 481 | 4680 | 1269 | 194 | 7:39 | 13:32 (100%) | 15.0 | 14112 |
| Embra | 2000 | 48.0 (±2.2) | 50.8 | 9.7 / 10.4 / 18.7 | 440 | 480 | 7394 | 2255 | 171 | 6:23 | 14:33 (100%) | 15.0 | 9491 |
| Sylvarch | 2000 | 50.8 (±2.2) | 51.2 | 5.7 / 11.5 / 18.9 | 314 | 480 | 2185 | 725 | 68 | 6:12 | 14:52 (100%) | 15.0 | 5865 |
| Mogrul | 2000 | 49.1 (±2.2) | 50.0 | 12.5 / 6.0 / 16.9 | 514 | 481 | 6191 | 1464 | 232 | 6:55 | 13:09 (100%) | 15.0 | 13591 |
| Malvessa | 2000 | 50.4 (±2.2) | 46.4 | 7.2 / 11.9 / 21.3 | 336 | 480 | 3902 | 1380 | 70 | 6:02 | 14:38 (100%) | 15.0 | 6270 |
| Kardun | 2000 | 51.1 (±2.2) | 59.4 | 8.0 / 7.8 / 21.5 | 398 | 481 | 5297 | 1668 | 133 | 6:24 | 14:37 (100%) | 15.0 | 9334 |

2000 matches, 2000 decided (0 undecided at the cap); Dawn wins 51.5%.

| Match length | min | p10 | p25 | median | mean | p75 | p90 | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sim time | 19:57 | 27:08 | 31:08 | 36:05 | 35:55 | 40:57 | 44:05 | 54:06 |

| Minutes | < 20 | 20–25 | 25–30 | 30–35 | 35–40 | 40–45 | 45–50 | ≥ 50 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| matches | 1 (0%) | 72 (4%) | 300 (15%) | 518 (26%) | 509 (25%) | 458 (23%) | 133 (7%) | 9 (0%) |

| Per match | median | mean | p10 | p90 |
| --- | --- | --- | --- | --- |
| Hero kills | 95.0 | 94.7 | 68.0 | 122.0 |
| Kills per minute | 2.6 | 2.6 | 2.3 | 2.9 |
| Kills by 10:00 | 10.0 | 10.0 | 7.0 | 13.0 |
| First blood | 2:03 | 2:16 | 0:36 | 4:07 |
| First tower | 9:13 | 9:58 | 6:08 | 14:45 |
| First inner tower (a core opens) | 21:50 | 22:03 | 17:17 | 27:05 |
| Net worth gap at 15:00 | 3359.5 | 3877.7 | 527.4 | 8098.2 |

Comebacks (the side behind on net worth at 15:00 wins): 30.7% of 2000 (614); behind by 2000+: 23.2% of 1351; by 5000+: 12.2% of 632.

_2000 matches, seeds 300001–301000 from both sides, after round m1; 2157 seconds wall on six threads._

## Integration report (round i1, fresh seeds)

| Hero | Picks | Win % (±95%) | Mid win % | K / D / A | GPM | XPM | Dmg / min | Hero dmg / min | CS | Lvl 6 | Lvl 11 (reached) | End lvl | End worth |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Windra | 704 | 49.3 (±3.7) | 42.6 | 6.2 / 2.8 / 10.5 | 500 | 548 | 8256 | 1432 | 269 | 6:49 | 13:25 (100%) | 15.0 | 13037 |
| Svardan | 708 | 53.1 (±3.7) | 52.3 | 4.8 / 6.4 / 10.5 | 313 | 532 | 3016 | 636 | 78 | 8:57 | 17:24 (100%) | 14.7 | 7899 |
| Rylith | 680 | 52.5 (±3.8) | 52.3 | 4.2 / 6.2 / 12.1 | 315 | 537 | 4762 | 1300 | 84 | 6:37 | 15:39 (100%) | 14.8 | 6879 |
| Tor | 676 | 47.5 (±3.8) | 43.8 | 2.7 / 7.8 / 12.0 | 278 | 525 | 2218 | 601 | 55 | 8:45 | 17:35 (99%) | 14.6 | 6209 |
| Mortessa | 724 | 48.3 (±3.6) | 52.0 | 10.5 / 4.6 / 8.3 | 461 | 539 | 4212 | 906 | 174 | 6:30 | 13:42 (100%) | 14.9 | 11708 |
| Embra | 732 | 47.5 (±3.6) | 45.3 | 7.3 / 3.3 / 11.0 | 466 | 535 | 8519 | 1973 | 234 | 5:25 | 12:13 (100%) | 15.0 | 12560 |
| Sylvarch | 716 | 44.4 (±3.6) | 42.9 | 3.0 / 5.3 / 11.2 | 267 | 536 | 1706 | 492 | 46 | 6:53 | 15:45 (100%) | 14.8 | 5715 |
| Mogrul | 702 | 57.1 (±3.7) | 54.1 | 6.6 / 3.2 / 8.4 | 487 | 542 | 6380 | 883 | 250 | 6:30 | 13:53 (100%) | 15.0 | 13219 |
| Malvessa | 746 | 45.8 (±3.6) | 46.3 | 3.9 / 6.2 / 12.6 | 307 | 537 | 3579 | 1024 | 77 | 6:37 | 15:30 (100%) | 14.8 | 7014 |
| Kardun | 688 | 49.7 (±3.7) | 57.7 | 4.3 / 3.0 / 13.1 | 364 | 536 | 4745 | 1187 | 136 | 6:35 | 14:50 (100%) | 14.9 | 9761 |
| Shendra | 738 | 51.6 (±3.6) | 55.8 | 4.5 / 6.3 / 12.4 | 327 | 529 | 3805 | 893 | 91 | 8:38 | 17:02 (100%) | 14.7 | 8272 |
| Tresdar | 694 | 56.9 (±3.7) | 52.3 | 6.9 / 4.8 / 5.7 | 483 | 547 | 6465 | 688 | 233 | 7:20 | 15:05 (100%) | 14.9 | 11982 |
| Vitrael | 738 | 48.9 (±3.6) | 48.6 | 2.6 / 5.3 / 15.3 | 314 | 533 | 3682 | 916 | 100 | 7:20 | 16:03 (100%) | 14.8 | 7849 |
| Dazelle | 754 | 47.9 (±3.6) | 54.3 | 2.0 / 4.8 / 10.9 | 266 | 531 | 2333 | 500 | 55 | 6:57 | 16:07 (100%) | 14.8 | 6105 |

1000 matches, 1000 decided (0 undecided at the cap); Dawn wins 47.6%.

| Match length | min | p10 | p25 | median | mean | p75 | p90 | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sim time | 17:36 | 24:16 | 26:57 | 31:05 | 31:44 | 36:21 | 39:47 | 53:02 |

| Minutes | < 20 | 20–25 | 25–30 | 30–35 | 35–40 | 40–45 | 45–50 | ≥ 50 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| matches | 6 (1%) | 142 (14%) | 286 (29%) | 255 (26%) | 215 (22%) | 77 (8%) | 16 (2%) | 3 (0%) |

| Per match | median | mean | p10 | p90 |
| --- | --- | --- | --- | --- |
| Hero kills | 48.0 | 49.7 | 32.0 | 69.1 |
| Kills per minute | 1.6 | 1.6 | 1.2 | 1.9 |
| Kills by 10:00 | 5.0 | 5.4 | 3.0 | 8.0 |
| First blood | 4:04 | 4:37 | 1:37 | 8:20 |
| First tower | 12:07 | 11:39 | 6:38 | 16:06 |
| First inner tower (a core opens) | 21:45 | 22:20 | 17:47 | 27:35 |
| Net worth gap at 15:00 | 3295.5 | 3841.8 | 619.3 | 7705.7 |

Comebacks (the side behind on net worth at 15:00 wins): 32.1% of 1000 (321); behind by 2000+: 25.3% of 671; by 5000+: 18.3% of 306.

_1000 matches, seeds 400001–400500 from both sides, after round i1; 273 seconds wall on eight threads._

## Playtest-2 report (round p2)

Before is cook at f80d55b (the shop round: goal auto-buy, one shop), after is round p2; both are
1000 matches, seeds 500001–500500, every lineup played from both sides. A team wipe is all five
of a side dead at once, a two-hero edge a moment one side has two more heroes up than the other;
"a structure within 60 s" counts the ones where a structure of the side behind falls within the
next minute.

| Per match | Before (cook f80d55b) | After (round p2) |
| --- | --- | --- |
| Median length (p10–p90) | 31:37 (23:56–40:49) | 26:03 (19:34–32:04) |
| Mean, longest | 32:11, 54:58 | 25:53, 39:08 |
| Under 20 minutes, over 35 | 1%, 35% | 12%, 2% |
| First tower, first inner tower (medians) | 12:37, 22:03 | 10:40, 18:07 |
| Structures down by 15:00, by 20:00 (medians) | 1, 4 | 3, 6 |
| Team wipes: a structure within 60 s | 79.3% of 87 (0.09 a match) | 78.7% of 61 (0.06 a match) |
| Two-hero edges: a structure within 60 s | 41.0% of 14458 (14.5 a match) | 50.0% of 10065 (10.1 a match) |
| Hero kills (a minute) | 50 (1.6) | 35 (1.4) |
| Comebacks: behind at 15:00 and won | 34.9% | 25.2% |
| Hero win rates | 45.1 (Sylvarch) – 55.7% (Vitrael) | 41.8 (Mortessa) – 55.7% (Rylith) |
| Dawn wins | 44.1% | 48.2% |

Team wipes are rare in bot play (61 in 1000 matches), so their rate is good to about ±10 points;
the two-hero edges are the measure that moved. The scenario test
`after_a_wipe_the_bots_take_an_objective` (`pings.rs`) wipes Dusk at 11:00 in four seeded
matches: within 2 s three in four of Dawn's bots up must set out for a structure or Tharvok, and
in three of the four matches one of those must fall within the minute.

**Pings.** `ping_response_report` (`cargo test --release --lib ping_response_report -- --ignored
--nocapture`) pings 120 self-played matches at 5:00–18:00 three ways for Dawn and follows Dawn's
bots for 30 s:

| Ping | pings | read as | bots free to answer | took the call | got there in 30 s |
| --- | --- | --- | --- | --- | --- |
| on an enemy structure | 120 | Fight 2, Push 118 | 3.2 per ping | 100.0% | 63.5% |
| on an allied structure | 120 | Defend 120 | 3.2 per ping | 100.0% | 94.8% |
| on an enemy hero | 113 | Fight 113 | 3.2 per ping | 100.0% | 83.8% |

"Free to answer" leaves out the player and any bot under 45% health, channelling, casting or
running home (those take the call up once free while it lasts), and a carry still laning more
than 3000 away; "got there" is within 900 of the target, following a hero wherever it goes. An
enemy structure is often across the map, so a third of the bots on such a call are still on the
way at 30 s. `bots_take_up_pings_in_a_real_match_and_get_there` holds these rates in
`cargo test`, and the Godot probe checks the marker, the minimap rings and the bots on the call.

| Hero | Picks | Win % (±95%) | Mid win % | K / D / A | GPM | XPM | Dmg / min | Hero dmg / min | CS | Lvl 6 | Lvl 11 (reached) | End lvl | End worth |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Windra | 684 | 47.7 (±3.7) | 46.2 | 4.5 / 2.1 / 7.6 | 463 | 661 | 7003 | 1302 | 197 | 6:42 | 13:34 (99%) | 14.8 | 10267 |
| Svardan | 762 | 55.0 (±3.5) | 55.6 | 3.9 / 4.0 / 8.3 | 317 | 612 | 2672 | 599 | 64 | 8:58 | 16:29 (97%) | 14.1 | 7222 |
| Rylith | 720 | 55.7 (±3.6) | 57.2 | 3.6 / 4.4 / 9.4 | 317 | 623 | 4465 | 1278 | 69 | 6:35 | 15:21 (99%) | 14.3 | 6445 |
| Tor | 714 | 46.5 (±3.7) | 45.6 | 2.0 / 5.6 / 9.3 | 273 | 597 | 1909 | 542 | 41 | 8:50 | 16:58 (96%) | 13.8 | 5642 |
| Mortessa | 710 | 41.8 (±3.6) | 39.5 | 6.7 / 3.9 / 5.7 | 407 | 625 | 3166 | 707 | 121 | 6:33 | 14:30 (98%) | 14.3 | 8866 |
| Embra | 698 | 49.7 (±3.7) | 46.8 | 5.1 / 2.6 / 7.8 | 431 | 646 | 7145 | 1684 | 174 | 5:25 | 12:47 (100%) | 14.8 | 10029 |
| Sylvarch | 710 | 47.0 (±3.7) | 47.0 | 2.4 / 3.7 / 8.8 | 267 | 622 | 1521 | 465 | 36 | 6:58 | 15:21 (97%) | 14.2 | 5274 |
| Mogrul | 704 | 52.4 (±3.7) | 47.1 | 4.1 / 2.4 / 5.8 | 457 | 646 | 5163 | 707 | 186 | 6:25 | 14:11 (99%) | 14.6 | 10422 |
| Malvessa | 730 | 52.3 (±3.6) | 52.8 | 3.1 / 4.6 / 9.4 | 303 | 627 | 3163 | 961 | 58 | 6:37 | 14:59 (98%) | 14.3 | 6344 |
| Kardun | 720 | 49.9 (±3.7) | 52.7 | 3.3 / 2.0 / 9.4 | 360 | 638 | 4318 | 1127 | 111 | 6:31 | 14:19 (99%) | 14.6 | 8387 |
| Shendra | 674 | 48.2 (±3.8) | 43.6 | 3.3 / 5.0 / 9.2 | 319 | 601 | 3398 | 822 | 70 | 8:40 | 16:35 (97%) | 14.0 | 7033 |
| Tresdar | 706 | 52.8 (±3.7) | 58.5 | 4.6 / 3.4 / 4.1 | 451 | 640 | 5120 | 562 | 170 | 7:18 | 15:01 (98%) | 14.3 | 9668 |
| Vitrael | 740 | 50.8 (±3.6) | 56.0 | 2.1 / 3.7 / 11.6 | 312 | 628 | 3282 | 836 | 81 | 6:55 | 14:54 (98%) | 14.4 | 6994 |
| Dazelle | 728 | 49.5 (±3.6) | 53.0 | 1.7 / 3.1 / 8.7 | 270 | 621 | 2221 | 522 | 44 | 6:56 | 15:26 (98%) | 14.2 | 5693 |

1000 matches, 1000 decided (0 undecided at the cap); Dawn wins 48.2%.

| Match length | min | p10 | p25 | median | mean | p75 | p90 | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sim time | 13:51 | 19:34 | 22:26 | 26:03 | 25:53 | 29:05 | 32:04 | 39:08 |

| Minutes | < 20 | 20–25 | 25–30 | 30–35 | 35–40 | 40–45 | 45–50 | ≥ 50 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| matches | 115 (12%) | 305 (30%) | 374 (37%) | 183 (18%) | 23 (2%) | 0 (0%) | 0 (0%) | 0 (0%) |

| Per match | median | mean | p10 | p90 |
| --- | --- | --- | --- | --- |
| Hero kills | 35.0 | 35.9 | 23.0 | 49.0 |
| Kills per minute | 1.4 | 1.4 | 1.0 | 1.7 |
| Kills by 10:00 | 5.0 | 5.6 | 3.0 | 9.0 |
| First blood | 3:41 | 4:15 | 1:08 | 8:13 |
| First tower | 10:40 | 10:03 | 5:36 | 13:40 |
| First inner tower (a core opens) | 18:07 | 18:31 | 13:47 | 23:40 |
| Net worth gap at 15:00 | 3597.0 | 4203.2 | 693.6 | 8721.0 |
| Structures down by 10:00 | 0.0 | 0.5 | 0.0 | 1.0 |
| Structures down by 15:00 | 3.0 | 2.6 | 1.0 | 4.0 |
| Structures down by 20:00 | 6.0 | 5.6 | 3.0 | 8.0 |

Comebacks (the side behind on net worth at 15:00 wins): 25.2% of 997 (251); behind by 2000+: 20.2% of 698; by 5000+: 10.9% of 329.

_1000 matches, seeds 500001–500500 from both sides, after round p2; 1189 seconds wall on five threads._

## What numbers could not fix: recommendations

These need a mechanic or bot-logic change, so they are left for the owners of those areas.

1. **Kill rate is the bots' doing.** About 2.6 kills a minute (95 a match) against roughly
   1.5–2 in a 2015 public game. Hero health and nuke sizes are already close to that era's (a
   level-10 carry has ~1300 health, a rank-4 nuke ~300), and 12% more health across the board only
   took kills from 3.2 to 3.0 a minute while tilting the roster toward melee. Laning was the
   exception: the longer careful phase halved the kills by 10:00 (22 → 10). An aggression knob in
   `laning.rs` (the `kill_margin` threshold, how often idle bots look for a gank, how low a target
   must be before a chase) is the lever. The 2015 bots' laning and teamfight logic since brought
   it to 1.6 a minute (48 a match, 5 by 10:00) in the integration report.
2. **Bot damage estimates read the kit.** `spell_hit()` now reads `kit::ability` directly at
   the learned rank, with current ability power and attack damage, instead of keeping a second
   spell-damage table in `laning.rs`. Retunes therefore reach the bots' kill decisions at the
   same time as the spells themselves; rerun the batch because those decisions move win rates.
3. **A catch-up bounty for comebacks.** Round p3 adds the classic net-worth rule: once the
   victim's team leads by more than 1000, the excess pays the killer `excess / 15` (capped at
   400) and an assist pool of `excess / 30` (capped at 180), split among the qualifying
   assisters alongside the existing 65. Its measured comeback rates are in the p3 report below.
4. **The late game has no ceiling to grow into.** Heroes reach the level cap (15) around 25
   minutes and fill six item slots (≈10k net worth for the carries) around 30, so the last 10–15
   minutes of a 30–45 minute match are flat for hero power; the creep siege bonus from 35:00 is
   what closes long games. More levels or a late item tier would give that stretch a goal. Since
   round p2 the median match ends at 26:03, the heroes at level 13.8–14.8 on average, so the flat
   stretch is mostly gone; the siege bonus now starts at 23:00 and closes the longest.
5. **Structures are plain health.** Towers have no armour (only "spells deal half"), so their
   toughness had to come from health (6000 / 10000, core 22000; 4500 / 7500 and 18000 since
   round p2). Tower armour, or a protected tier between the inner towers and the core, would
   make sieges read as sieges rather than long health bars.
6. **Dawn retains a small edge.** It wins 50.8% on the m1 tuning seeds and 51.5% on fresh seeds
   with the same lineups played from both sides, so the remainder is the map or the sim, not the
   heroes. The sim already randomises which side acts first each tick; the lanes' lengths and the
   shrine spots are the next suspects if later merges widen it. After the integration Dusk has
   the edge instead: Dawn wins 47.6% of the mirrored fresh matches (±3.1), 44.1% on cook before
   round p2 and 48.2% after it (seeds 500001–500500).
7. **The smoke cap is 60:00** (`godot/scripts/harness.gd`, `3600.0`), raised from 45:00 because
   the longer tail can otherwise push its seeded match over the limit. After round p2 the longest
   of 1000 matches lasted 39:08, so it is generous now.
8. **Probes sample a seeded bot match.** Any balance or bot change moves those samples. This pass
   surfaced a gap in the aim probe (it aimed at creeps hidden in the fog, which no spell may
   target); it now skips them, see commit "Probe: skip fogged creeps".
9. **Shorter matches lean against the late scalers and the comebacks.** Round p2 changed no hero,
   yet on the same 1000 matches Mortessa went from 46.6 to 41.8% and the side behind at 15:00 won
   25.2% instead of 34.9%: a 15-minute lead has less time to be undone, and the melee frames that
   grow with levels and items get less of it. A per-hero pass for Mortessa and the catch-up bounty of
   recommendation 3 are the levers; making the bots more willing to defend would buy comebacks
   back only by lengthening matches again.


### Round p3: mid-tier boot actives, comeback bounty, and 14-hero retune

Hasteweave Boots gain **Quickstep** (+22% move speed for 2.5 s, 24 s cooldown), Sunstride
Sabatons gain **Welltap** (90 + 3 per level mana to allied heroes within 600, 48 s cooldown),
and Galeborne Greaves gain **Steadfast** (shed slows and shield 100 + 8 per level for 3 s,
34 s cooldown). Bots use all three and retain the upgrade boots. The shop now has 25 actives.

A hero kill now reads both teams' net worth before the death: gold plus inventory, stash,
courier cargo and paid recipes. When the victim's team leads by more than 1000, the excess
pays a killer bonus of `excess / 15` capped at 400 and an assist pool of `excess / 30` capped
at 180, split among qualifying assisters alongside the existing 65. Equal teams and leads of
exactly 1000 pay no comeback bonus.

The retune changes damage taken as follows: Rylith 97% → 102%, Mortessa 103% → 95%, Kardun
86% → 92%, Tresdar 99% → 102%, Vitrael 88% → 86% and Dazelle 85% → 82%. Tor's bots build
Cairnstone Mantle before Wayglass Shard. Windra stays at 100% damage taken; Svardan and Shendra
keep their p2 frames.

| Hero | Picks | Win % (±95%) | Mid win % | K / D / A | GPM | XPM | Dmg / min | Hero dmg / min | CS | Lvl 6 | Lvl 11 (reached) | End lvl | End worth |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Windra | 722 | 45.7 (±3.6) | 46.2 | 4.5 / 2.9 / 8.0 | 480 | 666 | 6901 | 1289 | 188 | 6:52 | 13:39 (99%) | 14.6 | 10418 |
| Svardan | 682 | 57.9 (±3.7) | 57.8 | 4.3 / 3.7 / 9.4 | 342 | 628 | 2770 | 644 | 63 | 8:55 | 16:09 (96%) | 14.0 | 7908 |
| Rylith | 740 | 55.5 (±3.6) | 60.1 | 3.3 / 5.0 / 10.0 | 325 | 628 | 4325 | 1259 | 62 | 6:42 | 15:12 (97%) | 14.0 | 6198 |
| Tor | 696 | 44.1 (±3.7) | 41.3 | 2.1 / 5.5 / 9.6 | 292 | 605 | 1929 | 542 | 41 | 8:49 | 16:43 (94%) | 13.7 | 6029 |
| Mortessa | 696 | 50.3 (±3.7) | 51.3 | 8.3 / 3.4 / 6.9 | 471 | 647 | 3536 | 873 | 128 | 6:29 | 14:08 (99%) | 14.5 | 10019 |
| Embra | 714 | 51.8 (±3.7) | 48.8 | 6.1 / 3.2 / 8.6 | 476 | 662 | 7309 | 1894 | 169 | 5:26 | 12:48 (100%) | 14.7 | 10426 |
| Sylvarch | 706 | 51.7 (±3.7) | 49.3 | 2.5 / 4.0 / 9.6 | 283 | 630 | 1524 | 489 | 34 | 6:57 | 15:13 (97%) | 14.1 | 5450 |
| Mogrul | 664 | 46.5 (±3.8) | 42.1 | 4.0 / 2.8 / 6.2 | 473 | 654 | 5137 | 687 | 181 | 6:29 | 14:07 (99%) | 14.4 | 10347 |
| Malvessa | 728 | 47.0 (±3.6) | 54.5 | 3.2 / 5.1 / 10.1 | 318 | 628 | 3141 | 979 | 55 | 6:36 | 15:09 (97%) | 14.1 | 6442 |
| Kardun | 694 | 50.9 (±3.7) | 50.8 | 3.3 / 2.3 / 10.2 | 373 | 647 | 4146 | 1085 | 104 | 6:39 | 14:16 (99%) | 14.5 | 8398 |
| Shendra | 728 | 49.6 (±3.6) | 50.8 | 3.9 / 4.7 / 10.0 | 344 | 612 | 3470 | 893 | 65 | 8:33 | 16:16 (96%) | 13.9 | 7518 |
| Tresdar | 718 | 51.4 (±3.7) | 47.2 | 4.8 / 3.9 / 4.3 | 470 | 641 | 5084 | 541 | 163 | 7:33 | 15:07 (97%) | 14.1 | 9938 |
| Vitrael | 760 | 51.4 (±3.6) | 46.5 | 2.1 / 3.8 / 12.8 | 333 | 642 | 3454 | 904 | 82 | 6:32 | 14:33 (98%) | 14.3 | 7196 |
| Dazelle | 752 | 46.1 (±3.6) | 48.7 | 1.6 / 3.5 / 8.9 | 277 | 630 | 2121 | 514 | 40 | 6:57 | 15:20 (96%) | 14.1 | 5568 |

1000 matches, 1000 decided (0 undecided at the cap); Dawn wins 50.8%.

| Match length | min | p10 | p25 | median | mean | p75 | p90 | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sim time | 13:16 | 18:30 | 21:20 | 25:07 | 25:10 | 28:35 | 31:37 | 39:07 |

| Per match | median | mean | p10 | p90 |
| --- | --- | --- | --- | --- |
| Hero kills | 38.0 | 38.3 | 23.0 | 55.0 |
| Kills per minute | 1.5 | 1.5 | 1.2 | 1.8 |
| Kills by 10:00 | 5.0 | 5.3 | 3.0 | 8.0 |
| First blood | 4:17 | 4:37 | 1:32 | 8:15 |
| First tower | 10:08 | 9:28 | 5:30 | 13:02 |
| First inner tower (a core opens) | 16:34 | 17:11 | 13:12 | 22:03 |
| Net worth gap at 15:00 | 3059.0 | 3901.7 | 530.3 | 8708.3 |
| Structures down by 10:00 | 0.0 | 0.6 | 0.0 | 2.0 |
| Structures down by 15:00 | 3.0 | 3.2 | 1.0 | 5.0 |
| Structures down by 20:00 | 6.0 | 6.4 | 4.0 | 8.0 |

| Comebacks from 15:00 | p2 (seeds 500001–500500) | p3 baseline (seed 1) | p3 retune (seed 1) |
| --- | ---: | ---: | ---: |
| Any deficit | 25.2% of 997 | 25.0% of 977 | 30.6% of 992 |
| 2000+ | 20.2% of 698 | 15.8% of 684 | 22.1% of 643 |
| 5000+ | 10.9% of 329 | 7.5% of 362 | 10.0% of 301 |

The 25:07 median is inside the 22–27 minute target. The overall and 2000+ comeback rates
improve, and the 5000+ rate rises from 7.5% on the same pre-retune seeds to 10.0%, but remains
below p2's 10.9% on its different seed set. The 46–54% hero target is also not fully met:
Windra (45.7%) and Tor (44.1%) are below it, while Svardan (57.9%) and Rylith (55.5%) are
above it. These are the measured p3 results, with those four heroes and deep-deficit comebacks
still needing a follow-up tune.

_1000 matches from seed 1, every lineup played from both sides, cap 5400 s, 6 threads, 392 s wall._

### Round h1: the 2015 homage roster (disables over mobility)

The roster now uses its homage names and kits (`docs/heroes.md`). Ground dashes and escapes are
gone, and only two engagers still move: Mortessa's Phantom Strike (enemy units only) and
Shendra's Nether Swap. In their place come chained disables: Shackleshot, Storm Hammer,
Frostbite, Light Strike Array, Berserker's Call (a taunt), Hex, Earth Spike, Magic Missile and
Duel, plus Culling Blade's execute and Hallowed Grave.

The first `balance_roster` run on the new kits failed the gate. Embra won 68.6%, because Light
Strike Array's 2 s area stun at 225 + 0.8 AP was the strongest disable in the game. Shendra
(39%), Tor (40%) and Svardan (42%) lost the most from the mobility cut. Two passes followed:

| Hero | Before | After |
| --- | --- | --- |
| Embra | Light Strike Array 90/135/180/225 + 0.8 AP, stun 1.4/1.6/1.8/2 s; damage taken 94% | 75/110/145/180 + 0.6 AP, stun 1/1.2/1.4/1.6 s; damage taken 104% |
| Windra | health 553 (+87) | health 530 (+83); damage taken stays 100% (the test dummy) |
| Svardan | damage taken 103% | 95% |
| Tor | damage taken 97% | 90% |
| Shendra | damage taken 96% | 88% |
| Sylvarch | damage taken 84% | 80% |
| Dazelle | damage taken 82% | 79% |

On the 400 matches of `balance_roster` after both passes, every hero wins 42.4–59.4% and Dawn
wins 48.8%. Matches average 23:09 (p10 17:24, p90 28:37). Windra (59.4%) and Embra (57.1%)
lead, and Shendra (42.4%), Tor (42.9%) and Dazelle (43.3%) trail. All five are inside the
35–65% gate but outside the 46–54% target. Confirm them on the mirrored 1000-match
`balance_batch` before the next nudge.

### Round h2: mirrored river banks, structure pacing and outlier nudges

After merging Track 4's free-movement fixes, we mirrored the six `RIVER_BANK_CLEARINGS`
cells across the `(x, y) <-> (y, x)` diagonal in `src/tiers.rs`, raised structures to
`5000 / 8200` (`TOWER_HP`), `20000` (`CORE_HP`) and `24:00` (`STALL_TIME`), and nudged
eight outlier frames in `HERO_BASE` (keeping Windra's damage taken at `1.00`):

- Windra `530 (+83) HP, 48 (+4.5) ATK -> 495 (+78) HP, 45 (+4.1) ATK`
- Svardan damage taken `95% -> 87%`, Tor `700 HP -> 740 HP` and damage taken `90% -> 80%`,
  Embra `104% -> 110%`, Sylvarch `80% -> 74%`, Malvessa `85% -> 94%`, Shendra `88% -> 81%`,
  Vitrael `86% -> 79%`.

On `balance_roster` (400 matches): `400` decided, Dawn `208` / Dusk `192` (`52.0%` Dawn),
length avg `24:22` (`1462s`, min `13:37`, p10 `18:30`, median `24:08` (`1448s`), p90 `30:03`,
max `39:02`), `302.4` hero disables per match (`90.1` roots and silences), and all 14 heroes
win `38.7%–55.2%` (Windra `41.7%`, Svardan `54.0%`, Rylith `52.7%`, Tor `53.1%`, Mortessa
`49.2%`, Embra `48.2%`, Sylvarch `52.2%`, Mogrul `48.4%`, Malvessa `50.9%`, Kardun `52.1%`,
Shendra `55.2%`, Tresdar `50.6%`, Vitrael `53.7%`, Dazelle `38.7%`).
