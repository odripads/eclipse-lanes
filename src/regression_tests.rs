use super::{selfplay, *};

const DT: f32 = 1. / 30.;
const MATCH_TICK_LIMIT: u64 = 108_000;
const SEEDED_MATCHES: [(usize, u64); 5] = [
    (1, 7_717),
    (2, 15_434),
    (3, 23_151),
    (4, 30_868),
    (5, 38_585),
];

fn play_match(hero: usize, seed: u64) -> selfplay::Match {
    selfplay::play(Game::with_seed(hero, seed), hero, seed)
}

#[test]
fn seeded_bot_matches_are_deterministic() {
    for &(hero, seed) in &SEEDED_MATCHES[..3] {
        let first = play_match(hero, seed);
        let second = play_match(hero, seed);
        assert!(first.winner.is_some(), "seed {seed} did not finish");
        assert_eq!(
            first.winner, second.winner,
            "winner differs for seed {seed}"
        );
        assert_eq!(
            first.final_tick, second.final_tick,
            "final tick differs for seed {seed}"
        );
        assert_eq!(
            first.hero_kills, second.hero_kills,
            "kills differ for seed {seed}"
        );
        assert_eq!(first.gold, second.gold, "gold differs for seed {seed}");
        assert_eq!(first.xp, second.xp, "experience differs for seed {seed}");
    }
}

#[test]
fn five_seeded_bot_matches_terminate_within_the_cap() {
    for &(hero, seed) in &SEEDED_MATCHES {
        let result = play_match(hero, seed);
        assert!(result.winner.is_some(), "seed {seed} reached the match cap");
        assert!(
            result.final_tick <= MATCH_TICK_LIMIT,
            "seed {seed} ended at tick {}, past {MATCH_TICK_LIMIT}",
            result.final_tick
        );
    }
}

#[test]
fn full_match_preserves_per_tick_invariants() {
    let (hero, seed) = SEEDED_MATCHES[4];
    let mut g = Game::with_seed(hero, seed);
    g.inner.autopilot = true;
    let mut countdown_ticks = 0;
    let mut fountain_respawns = 0;

    while g.winner.is_none() && (g.time * 30.).round() as u64 <= MATCH_TICK_LIMIT {
        let tick = (g.time * 30.).round() as u64 + 1;
        let dead_before: Vec<bool> = g.units.iter().map(|u| u.hp <= 0.).collect();
        let ids_before: Vec<usize> = g.units.iter().map(|u| u.id).collect();
        let respawn_before: [f32; 10] = std::array::from_fn(|i| g.units[i].respawn);
        let ember_before: [Option<Vec2>; 10] = std::array::from_fn(|i| g.inner.ex[i].ember_spot);
        let seen = g.inner.cue_seq;
        g.step(DT);
        let fresh: Vec<CueAt> = g.cues_since(seen).copied().collect();
        let mut revived = [false; 10];

        for c in &fresh {
            match c.cue {
                Cue::AttackStart { src }
                | Cue::AttackRelease { src, .. }
                | Cue::CastStart { src, .. }
                | Cue::Cast { src, .. } => {
                    let returned = fresh.iter().any(|c| {
                        matches!(c.cue, Cue::Respawn { unit } | Cue::EmberRevive { unit } if unit == src)
                    });
                    let newly_spawned = src >= dead_before.len();
                    assert!(
                        newly_spawned
                            || !dead_before[src]
                            || g.units[src].id != ids_before[src]
                            || returned,
                        "dead unit {src} acted on tick {tick}: {:?}",
                        c.cue
                    );
                }
                Cue::Respawn { unit } => {
                    revived[unit] = true;
                    fountain_respawns += 1;
                    assert!(dead_before[unit], "living hero {unit} emitted a respawn");
                    assert!(
                        c.pos.distance(fountain(g.units[unit].team)) < 1e-3,
                        "hero {unit} respawned at {:?}, not its fountain",
                        c.pos
                    );
                }
                Cue::EmberRevive { unit } => {
                    revived[unit] = true;
                    let spot = ember_before[unit].expect("Ember revive without a death spot");
                    assert!(
                        c.pos.distance(spot) < 1e-3,
                        "Ember revive moved hero {unit}"
                    );
                }
                // A projectile released while alive may land after its owner dies.
                _ => {}
            }
        }

        for (i, u) in g.units.iter().enumerate() {
            assert!(
                u.hp.is_finite() && u.max_hp.is_finite(),
                "unit {i} has invalid HP on tick {tick}"
            );
            assert!(
                u.hp >= 0.,
                "unit {i} has negative HP {} on tick {tick}",
                u.hp
            );
            if u.hp > 0. {
                assert!(
                    u.hp <= u.max_hp,
                    "unit {i} has HP {}/{} on tick {tick}",
                    u.hp,
                    u.max_hp
                );
            }
            assert!(
                u.mana.is_finite()
                    && u.max_mana.is_finite()
                    && (0. ..=u.max_mana).contains(&u.mana),
                "unit {i} has mana {}/{} on tick {tick}",
                u.mana,
                u.max_mana
            );
            assert!(
                u.pos.x.is_finite() && u.pos.y.is_finite(),
                "unit {i} has a non-finite position on tick {tick}"
            );
            assert!(
                (0. ..=SIZE).contains(&u.pos.x) && (0. ..=SIZE).contains(&u.pos.y),
                "unit {i} left the map at {:?} on tick {tick}",
                u.pos
            );
            assert!(
                i128::try_from(u.gold).is_ok_and(|gold| gold >= 0),
                "unit {i} has negative gold on tick {tick}"
            );
            for (slot, &cd) in u.cd.iter().enumerate() {
                assert!(
                    cd.is_finite() && cd >= 0.,
                    "hero {i} spell {slot} cooldown is {cd}"
                );
            }
            let e = &g.inner.ex[i];
            for (slot, &cd) in e.item_cd.iter().enumerate() {
                assert!(
                    cd.is_finite() && cd >= 0.,
                    "unit {i} item {slot} cooldown is {cd}"
                );
            }
            assert!(
                e.skill_cd.is_finite() && e.skill_cd >= 0.,
                "unit {i} skill cooldown is negative"
            );
            if u.hp <= 0. {
                assert!(e.swing.is_none(), "dead unit {i} has an attack in progress");
                assert!(e.casting.is_none(), "dead unit {i} has a cast in progress");
            }
        }

        for i in 0..10 {
            if dead_before[i] && g.units[i].hp <= 0. && !revived[i] {
                let before = respawn_before[i];
                let after = g.units[i].respawn;
                assert!(
                    before > 0. && after >= 0.,
                    "hero {i} has invalid respawn timers"
                );
                assert!(
                    (before - after - DT).abs() < 1e-3,
                    "hero {i} respawn timer went {before} -> {after} on tick {tick}"
                );
                countdown_ticks += 1;
            }
        }
    }

    assert!(g.winner.is_some(), "invariant match reached the tick cap");
    assert!(fountain_respawns > 0, "match exercised no normal respawn");
    assert!(countdown_ticks > 0, "match exercised no respawn countdown");
}

fn hero_gold(g: &Game) -> [usize; 10] {
    std::array::from_fn(|i| g.units[i].gold)
}

fn lane_creep(g: &mut Game, team: usize, kind: Kind) -> usize {
    let i = g.push(team, kind, vec2(1000., 490.));
    let (hp, damage, range) = match kind {
        Kind::Melee => (420., 17., 70.),
        Kind::Ranged => (290., 25., 420.),
        _ => unreachable!(),
    };
    g.units[i].max_hp = hp;
    g.units[i].hp = hp;
    g.units[i].damage = damage;
    g.units[i].range = range;
    i
}

#[test]
fn last_hit_pays_gold_to_the_killer_only() {
    let mut g = Game::with_seed(0, 5);
    let victim = lane_creep(&mut g, 1, Kind::Melee);
    let before = hero_gold(&g);
    g.damage(0, victim, 1e7, false);

    assert_eq!(g.units[victim].hp, 0.);
    assert_eq!(g.units[0].gold, before[0] + 22);
    assert_eq!(g.units[0].cs, 1);
    for i in 1..10 {
        assert_eq!(
            g.units[i].gold, before[i],
            "hero {i} shared the last-hit gold"
        );
    }
}

#[test]
fn deny_pays_the_enemy_no_gold() {
    let mut g = Game::with_seed(0, 5);
    let ally = lane_creep(&mut g, 0, Kind::Ranged);
    g.units[ally].hp = 0.4 * g.units[ally].max_hp;
    let before = hero_gold(&g);
    g.damage(0, ally, 1e7, false);

    assert_eq!(g.units[ally].hp, 0.);
    assert_eq!(g.inner.ex[0].denies, 1);
    assert_eq!(g.units[0].cs, 0);
    for i in 0..10 {
        assert_eq!(g.units[i].gold, before[i], "deny changed hero {i}'s gold");
    }
    assert!(g.cues_since(0).any(|c| c.cue
        == Cue::Deny {
            src: 0,
            victim: ally
        }));
    assert!(!g.cues_since(0).any(|c| matches!(c.cue, Cue::Bounty { .. })));
}

#[test]
fn neutral_camp_kill_pays_its_listed_bounty() {
    let mut g = Game::with_seed(0, 5);
    g.time = CAMP_FIRST;
    g.tick_camps();
    let victim = g.camp_members(0).next().expect("camp did not spawn");
    let Kind::Neutral(kind) = g.units[victim].kind else {
        panic!("camp member was not neutral");
    };
    let before = hero_gold(&g);
    g.damage(0, victim, 1e7, false);

    assert_eq!(g.units[0].gold, before[0] + NEUTRALS[kind].gold);
    assert_eq!(g.units[0].cs, 1);
    assert_eq!(g.inner.jungle_cs[0], 1);
    assert_eq!(g.inner.camps[0].farmed, [1, 0]);
    for i in 1..10 {
        assert_eq!(
            g.units[i].gold, before[i],
            "hero {i} shared the camp bounty"
        );
    }
}

#[test]
fn tharvok_drops_the_tide_ember_when_killed() {
    let mut g = Game::with_seed(0, 5);
    let boss = g.boss_unit().expect("Tharvok did not spawn");
    g.units[0].pos = BOSS_PIT;
    g.damage(0, boss, 1e7, false);

    assert!(g.boss_unit().is_none());
    assert_eq!(g.inner.boss.slain, vec![(g.time, 0)]);
    assert_eq!(g.inner.drops.len(), 1);
    assert_eq!(g.inner.drops[0].item, TIDE_EMBER);
    assert!(g.inner.drops[0].pos.x.is_finite() && g.inner.drops[0].pos.y.is_finite());
    assert!(g
        .cues_since(0)
        .any(|c| c.cue == Cue::BossSlain { team: 0, killer: 0 }));
}

#[test]
fn buying_each_item_deducts_exactly_its_current_price() {
    fn supply_hidden_parts(g: &mut Game, item: usize, expected: &mut usize) {
        for &part in ITEMS[item].parts {
            if ITEMS[part].category == Category::Basic && ITEMS[part].sold == AT_HIDDEN {
                if g.units[0].items[part] == 0 {
                    g.units[0].items[part] = 1;
                    *expected -= SHOP[part].2;
                }
            } else {
                supply_hidden_parts(g, part, expected);
            }
        }
    }
    for item in 0..SHOP.len() {
        let mut g = Game::with_seed(0, 5);
        g.units[0].gold = 10_000;
        let mut expected = SHOP[item].2;
        supply_hidden_parts(&mut g, item, &mut expected);
        g.recompute(0);
        if ITEMS[item].sold == AT_HIDDEN {
            g.units[0].pos = SHOP_SITES
                .iter()
                .find(|(site, _)| *site == Site::Hidden)
                .unwrap()
                .1;
        }
        let cost = g.price(0, item);
        assert_eq!(cost, expected, "unexpected current price for item {item}");
        // (every hero starts with a Lodestar Scroll)
        let before = g.units[0].items[item];
        let scrolls = g.purse(0).tp_scrolls;
        assert!(g.buy(item), "could not buy item {item}");
        assert_eq!(
            g.units[0].gold,
            10_000 - cost,
            "wrong price for item {item}"
        );
        if item == LODESTAR {
            assert_eq!(g.purse(0).tp_scrolls, scrolls + 1);
        } else {
            assert_eq!(g.units[0].items[item], before + 1, "item {item} was not added");
        }
    }

    let mut g = Game::with_seed(0, 5);
    g.units[0].items[0] = 1;
    g.recompute(0);
    g.units[0].gold = 10_000;
    let cost = g.price(0, 6);
    assert_eq!(cost, SHOP[6].2 - SHOP[0].2);
    assert!(g.buy(6));
    assert_eq!(g.units[0].gold, 10_000 - cost);
    assert_eq!((g.units[0].items[0], g.units[0].items[6]), (0, 1));
}

#[test]
fn dead_slots_are_reused_only_by_the_same_unit_kind() {
    let mut g = Game::with_seed(0, 5);
    let boss = g.boss_unit().unwrap();
    let courier = g.inner.couriers[0].unit;
    // Tharvok takes damage only from an attacker that can reach him
    g.units[0].pos = BOSS_PIT;
    g.damage(0, boss, 1e7, false);
    g.damage(5, courier, 1e7, false);

    let neutral = g.push(NEUTRAL, Kind::Neutral(IMP), CAMPS[0].0);
    assert_ne!(neutral, boss);
    assert_ne!(neutral, courier);
    assert_eq!(g.push(NEUTRAL, Kind::Boss, BOSS_PIT), boss);
    assert_eq!(g.push(0, Kind::Courier, courier_home(0)), courier);
}

#[test]
fn dust_reveals_invisibility_to_neutrals_without_leaking_fog() {
    let mut g = Game::with_seed(0, 5);
    g.inner.ex[0].invis = 10.;
    assert!(g.hidden(0, NEUTRAL));
    g.inner.ex[0].dusted = 10.;
    assert!(!g.hidden(0, NEUTRAL));

    g.inner.ex[5].invis = 10.;
    g.inner.ex[5].dusted = 10.;
    for s in STRUCT0..FIRST_MINION {
        g.units[s].hp = 0.;
    }
    g.units[5].pos = BOSS_PIT;
    g.update_sight();
    assert!(g.hidden(5, 0));
    g.units[5].pos = g.units[0].pos;
    g.update_sight();
    assert!(!g.hidden(5, 0));
}
