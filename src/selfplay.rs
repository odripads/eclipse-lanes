// Self-play report: the Rust twin of the Godot `critic-defaults.gd` probe.
// Included into sim.rs at module scope (tests only).

#[cfg(test)]
mod selfplay {
    use super::*;
    use std::collections::BTreeMap;

    /// What one autopilot match looked like (see `report`).
    #[derive(Default, Debug, Clone)]
    pub struct Match {
        pub hero: usize,
        pub seed: u64,
        pub time: f32,
        pub winner: Option<usize>,
        pub score: [usize; 2],
        pub first_blood: f32,
        pub early_kills: usize,
        pub casts: usize,
        pub multi_cast_ticks: usize,
        pub channel_casts: usize,
        pub self_cancels: usize,
        pub full_end: usize,
        pub gold_on_full: usize,
        pub upgrades_end: usize,
        pub sold: usize,
        pub buybacks: usize,
        pub worth_max: usize,
        pub worth_mean: usize,
    }

    /// Play one autopilot match tick by tick at the bridge's 30 Hz, counting what
    /// the critic's probe counts: same-tick multi-casts, channels a hero broke with
    /// its own next cast, first blood and unspent gold on full inventories.
    pub fn play(mut g: Game, hero: usize, seed: u64) -> Match {
        g.inner.autopilot = true;
        let mut m = Match {
            hero,
            seed,
            first_blood: -1.,
            ..Default::default()
        };
        let mut seen = g.inner.cue_seq;
        let dt = 1. / 30.;
        let mut buybacks = 0;
        while g.winner.is_none() && g.time < 1800. {
            let channel_before: Vec<f32> = (0..10).map(|i| g.inner.ex[i].channel).collect();
            let dead_before: Vec<bool> = (0..10).map(|i| g.units[i].hp <= 0.).collect();
            g.step(dt);
            let mut per: BTreeMap<usize, usize> = BTreeMap::new();
            let mut channelled: Vec<usize> = vec![];
            for c in g.cues_since(seen) {
                match c.cue {
                    Cue::Cast { src, slot } => {
                        *per.entry(src).or_insert(0) += 1;
                        m.casts += 1;
                        if g.hero_of(src) == Some(0) && slot == 3 {
                            channelled.push(src);
                            m.channel_casts += 1;
                        }
                    }
                    Cue::FirstBlood { .. } => m.first_blood = c.time,
                    _ => {}
                }
            }
            seen = g.inner.cue_seq;
            for (&src, &n) in &per {
                if n > 1 {
                    m.multi_cast_ticks += 1;
                }
                // a channel that had more than this tick left (or began this very
                // tick) ended on a cast of the hero's own
                let live = channel_before[src] > dt + 1e-3 || channelled.contains(&src);
                if live && g.inner.ex[src].channel <= 0. {
                    m.self_cancels += 1;
                }
            }
            for i in 0..10 {
                if dead_before[i] && g.units[i].hp > 0. && g.units[i].respawn > 0. {
                    buybacks += 1;
                }
            }
        }
        m.time = g.time;
        m.winner = g.winner;
        m.score = g.score;
        m.early_kills = g
            .inner
            .events
            .iter()
            .filter(|(t, s)| *t < 300. && s.contains("slew"))
            .count();
        let worth: Vec<usize> = (0..10)
            .map(|i| {
                let u = &g.units[i];
                u.gold + u.items.iter().zip(SHOP.iter()).map(|(n, s)| n * s.2).sum::<usize>()
            })
            .collect();
        m.worth_max = *worth.iter().max().unwrap();
        m.worth_mean = worth.iter().sum::<usize>() / 10;
        for i in 0..10 {
            let u = &g.units[i];
            let n: usize = u.items.iter().sum();
            if n >= MAX_ITEMS {
                m.full_end += 1;
                m.gold_on_full += u.gold;
            }
            m.upgrades_end += u.items[BASE_ITEMS..].iter().sum::<usize>();
            
        }
        
        m.sold = g.inner.sold.iter().sum();
        m.buybacks = g.inner.buybacks.iter().sum::<usize>();
        let _ = buybacks;
        m
    }

    fn stats(v: &[f32]) -> (f32, f32, f32) {
        let lo = v.iter().cloned().fold(f32::MAX, f32::min);
        let hi = v.iter().cloned().fold(f32::MIN, f32::max);
        (lo, hi, v.iter().sum::<f32>() / v.len().max(1) as f32)
    }

    /// `ECLIPSE_REPORT_SEED=n` plays `Game::with_seed(hero, n + hero * 7919)`;
    /// unset it plays `Game::new(hero)` (the client's old fixed default).
    /// `ECLIPSE_REPORT_N` sets how many matches (default 10, hero = k % 10).
    #[test]
    #[ignore]
    fn default_matches_report() {
        let base: Option<u64> = std::env::var("ECLIPSE_REPORT_SEED")
            .ok()
            .and_then(|v| v.parse().ok());
        let n: usize = std::env::var("ECLIPSE_REPORT_N")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(10);
        let threads = std::thread::available_parallelism().map_or(4, |c| c.get());
        let mut all: Vec<Match> = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..threads)
                .map(|t| {
                    s.spawn(move || {
                        (t..n)
                            .step_by(threads)
                            .map(|k| {
                                let hero = k % 10;
                                let (g, seed) = match base {
                                    Some(b) => {
                                        let seed = b + k as u64 * 7919;
                                        (Game::with_seed(hero, seed), seed)
                                    }
                                    None => (Game::new(hero), 0),
                                };
                                play(g, hero, seed)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
        });
        all.sort_by_key(|m| (m.hero, m.seed));
        for m in &all {
            println!(
                "{:<8} seed={:<6} t={:>6.1} winner={:?} score={:?} fb={:>6.1} kills<5m={:>2} casts={:>4} multi={} chan={} selfcancel={} full={} gold_full={} upg={} sold={} bb={} worth mean={} max={}",
                HEROES[m.hero], m.seed, m.time, m.winner, m.score, m.first_blood, m.early_kills,
                m.casts, m.multi_cast_ticks, m.channel_casts, m.self_cancels, m.full_end,
                m.gold_on_full, m.upgrades_end, m.sold, m.buybacks, m.worth_mean, m.worth_max
            );
        }
        let fb: Vec<f32> = all.iter().map(|m| m.first_blood).collect();
        let len: Vec<f32> = all.iter().map(|m| m.time).collect();
        let (fl, fh, fa) = stats(&fb);
        let (ll, lh, la) = stats(&len);
        let dawn = all.iter().filter(|m| m.winner == Some(0)).count();
        let dusk = all.iter().filter(|m| m.winner == Some(1)).count();
        println!(
            "SUMMARY n={} dawn={dawn} dusk={dusk} undecided={} len {ll:.0}-{lh:.0} mean {la:.0} | first blood {fl:.0}-{fh:.0} mean {fa:.0} | kills<5m {} | casts {} multi-cast ticks {} | channels {} self-cancels {} | full {}/{} gold on full {} | upgrades {} sold {} buybacks {}",
            all.len(),
            all.len() - dawn - dusk,
            all.iter().map(|m| m.early_kills).sum::<usize>(),
            all.iter().map(|m| m.casts).sum::<usize>(),
            all.iter().map(|m| m.multi_cast_ticks).sum::<usize>(),
            all.iter().map(|m| m.channel_casts).sum::<usize>(),
            all.iter().map(|m| m.self_cancels).sum::<usize>(),
            all.iter().map(|m| m.full_end).sum::<usize>(),
            all.len() * 10,
            all.iter().map(|m| m.gold_on_full).sum::<usize>(),
            all.iter().map(|m| m.upgrades_end).sum::<usize>(),
            all.iter().map(|m| m.sold).sum::<usize>(),
            all.iter().map(|m| m.buybacks).sum::<usize>(),
        );
    }
}
