use super::{selfplay, *};

const DT: f32 = 1. / 30.;
const MATCH_TICK_LIMIT: u64 = 54_000;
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
        assert_eq!(first.winner, second.winner, "winner differs for seed {seed}");
        assert_eq!(first.final_tick, second.final_tick, "final tick differs for seed {seed}");
        assert_eq!(first.hero_kills, second.hero_kills, "kills differ for seed {seed}");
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
