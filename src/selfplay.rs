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
        pub final_tick: u64,
        pub winner: Option<usize>,
        pub score: [usize; 2],
        pub hero_kills: [usize; 10],
        pub gold: [usize; 10],
        pub xp: [f32; 10],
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
        /// Allied creeps within 150 of their own outer towers at 3:00 and 6:00,
        /// and live lane creeps then.
        pub stuck: [usize; 2],
        pub creeps: [usize; 2],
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
        let mut five = None;
        let mut checks = [180f32, 360.].into_iter().enumerate().peekable();
        while g.winner.is_none() && g.time < 3600. {
            if five.is_none() && g.time >= 300. {
                five = Some(g.score[0] + g.score[1]);
            }
            if let Some(&(k, at)) = checks.peek() {
                if g.time >= at {
                    checks.next();
                    m.stuck[k] = (0..2)
                        .flat_map(|t| (0..3).map(move |l| (t, l)))
                        .map(|(t, l)| super::tests::creeps_at_outer_tower(&g, t, l))
                        .sum();
                    m.creeps[k] = (FIRST_MINION..g.units.len())
                        .filter(|&c| g.alive(c) && g.inner.ex[c].owner.is_none())
                        .count();
                }
            }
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
                // tick) ended on a cast of the hero's own in the same
                // tick (a stun, silence, knockback or death landing then is the
                // enemy's doing, not a self-cancel)
                let live = channel_before[src] > dt + 1e-3 || channelled.contains(&src);
                let e = &g.inner.ex[src];
                let interrupted = e.stun > 0. || e.silence > 0. || e.knock_t > 0. || g.units[src].hp <= 0.;
                if live && e.channel <= 0. && !interrupted {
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
        m.final_tick = (g.time * 30.).round() as u64;
        m.winner = g.winner;
        m.score = g.score;
        for i in 0..10 {
            m.hero_kills[i] = g.units[i].kills;
            m.gold[i] = g.units[i].gold;
            m.xp[i] = g.xp(i);
        }
        m.early_kills = five.unwrap_or(g.score[0] + g.score[1]);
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
    /// `ECLIPSE_REPORT_N` sets how many matches (default 10, hero = k % HEROES.len()).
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
                                let hero = k % HEROES.len();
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
                "{:<8} seed={:<6} t={:>6.1} winner={:?} score={:?} fb={:>6.1} kills<5m={:>2} casts={:>4} multi={} chan={} selfcancel={} full={} gold_full={} upg={} sold={} bb={} worth mean={} max={} stuck@3m={}/{} stuck@6m={}/{}",
                HEROES[m.hero], m.seed, m.time, m.winner, m.score, m.first_blood, m.early_kills,
                m.casts, m.multi_cast_ticks, m.channel_casts, m.self_cancels, m.full_end,
                m.gold_on_full, m.upgrades_end, m.sold, m.buybacks, m.worth_mean, m.worth_max,
                m.stuck[0], m.creeps[0], m.stuck[1], m.creeps[1]
            );
        }
        let fb: Vec<f32> = all.iter().map(|m| m.first_blood).collect();
        let mut sorted = fb.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        println!(
            "FIRST BLOOD {:?}",
            sorted.iter().map(|t| format!("{}:{:02}", (*t / 60.) as i32, (*t % 60.) as i32)).collect::<Vec<_>>()
        );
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
        println!(
            "STUCK at 3:00 max {} mean {:.1} of {:.0} live creeps | at 6:00 max {} mean {:.1} of {:.0}",
            all.iter().map(|m| m.stuck[0]).max().unwrap_or(0),
            all.iter().map(|m| m.stuck[0]).sum::<usize>() as f32 / all.len().max(1) as f32,
            all.iter().map(|m| m.creeps[0]).sum::<usize>() as f32 / all.len().max(1) as f32,
            all.iter().map(|m| m.stuck[1]).max().unwrap_or(0),
            all.iter().map(|m| m.stuck[1]).sum::<usize>() as f32 / all.len().max(1) as f32,
            all.iter().map(|m| m.creeps[1]).sum::<usize>() as f32 / all.len().max(1) as f32,
        );
    }
}

#[cfg(test)]
mod trace {
    use super::*;

    /// ECLIPSE_TRACE_HERO=h: print the opening of `Game::new(h)` second by second
    /// until first blood (debugging aid).
    #[test]
    #[ignore]
    fn trace_first_blood() {
        let h: usize = std::env::var("ECLIPSE_TRACE_HERO").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let mut g = match std::env::var("ECLIPSE_TRACE_SEED").ok().and_then(|v| v.parse().ok()) {
            Some(seed) => Game::with_seed(h, seed),
            None => Game::new(h),
        };
        g.inner.autopilot = true;
        let mut seen = 0;
        let mut next = 0.;
        let until: Option<f32> = std::env::var("ECLIPSE_TRACE_UNTIL").ok().and_then(|v| v.parse().ok());
        while match until {
            Some(u) => g.time < u && g.winner.is_none(),
            None => g.time < 400. && !g.inner.first_blood,
        } {
            g.step(std::env::var("ECLIPSE_TRACE_DT").ok().and_then(|v| v.parse().ok()).unwrap_or(1. / 30.));
            for c in g.cues_since(seen) {
                if let (None, Cue::Cast { src, slot }) = (until, c.cue) {
                    println!("{:6.2} cast {} {} slot {}", c.time, src, HEROES[g.hero_of(src).unwrap()], slot);
                }
            }
            seen = g.inner.cue_seq;
            let close = std::env::var("ECLIPSE_TRACE_FROM").ok().and_then(|v| v.parse::<f32>().ok());
            if let Some(from) = close {
                let every: i32 = std::env::var("ECLIPSE_TRACE_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
                if g.time >= from && ((g.time * 30.).round() as i32) % every == 0 {
                    let line: Vec<String> = (0..10)
                        .filter(|&i| g.units[i].hp > 0.)
                        .map(|i| format!("{}{}:{:.0}hp c{:.0} {:?} {:?}{}", i, &HEROES[g.hero_of(i).unwrap()][..3], g.units[i].hp, g.units[i].pos.distance(g.units[core_index(g.units[i].team)].pos), g.inner.ex[i].task, g.inner.ex[i].order, if g.inner.ex[i].retreat { "R" } else { "" }))
                        .collect();
                    println!("{:6.2} {}", g.time, line.join(" | "));
                }
            }
            if g.time >= next && until.is_none() {
                next += 5.;
                let line: Vec<String> = (0..10)
                    .map(|i| format!("{}{}:{:.0}%{}", i, &HEROES[g.hero_of(i).unwrap()][..3], 100. * g.units[i].hp / g.units[i].max_hp, if g.inner.ex[i].retreat { "R" } else { "" }))
                    .collect();
                println!("{:6.1} {}", g.time, line.join(" "));
            }
        }
        for (t, e) in &g.inner.events {
            println!("{t:.1} {e}");
        }
        let structs: Vec<String> = (STRUCT0..FIRST_MINION)
            .map(|s| format!("{}:{:.0}", s, g.units[s].hp))
            .collect();
        println!("END t={:.0} score={:?} structs {}", g.time, g.score, structs.join(" "));
        println!(
            "levels {:?} worth {:?}",
            (0..10).map(|i| g.units[i].level).collect::<Vec<_>>(),
            (0..10).map(|i| g.units[i].items.iter().zip(SHOP.iter()).map(|(n, s)| n * s.2).sum::<usize>()).collect::<Vec<_>>()
        );
    }
}

/// Balance batch: seeded bot-vs-bot matches with shuffled lineups, each lineup
/// played once from each side, summed into per-hero and per-match tables
/// (docs/balance.md). Deterministic per seed whatever the thread count.
///
/// `cargo test --release --lib balance_batch -- --ignored --nocapture`, with
/// `ECLIPSE_BALANCE_N` matches (default 400, rounded up to whole pairs),
/// `ECLIPSE_BALANCE_SEED` (default 1), `ECLIPSE_BALANCE_THREADS` (default all
/// cores but two), `ECLIPSE_BALANCE_CAP` sim seconds before a match counts as
/// undecided (default 5400) and `ECLIPSE_BALANCE_OUT`, a file the markdown
/// report is also written to.
#[cfg(test)]
pub(crate) mod balance {
    use super::*;
    use std::fmt::Write as _;

    /// One hero's match.
    #[derive(Clone, Debug, Default)]
    pub struct Line {
        pub hero: usize,
        /// Lineup slot on its team: 0 plays mid alone, 1-2 and 3-4 share a lane.
        pub slot: usize,
        pub won: bool,
        pub kills: usize,
        pub deaths: usize,
        pub assists: usize,
        pub cs: usize,
        /// Gold earned (every gain, passive income included; spending and death
        /// losses not taken off) and experience earned.
        pub gold: f32,
        pub xp: f32,
        /// Damage dealt to enemies of every kind, and to enemy heroes only.
        pub dealt: f32,
        pub hero_dealt: f32,
        pub level: usize,
        pub lvl6: Option<f32>,
        pub lvl11: Option<f32>,
        /// Net worth (gold held plus item prices) at the end.
        pub worth: usize,
    }

    /// One match.
    #[derive(Clone, Debug, Default)]
    pub struct Played {
        pub seed: u64,
        pub picks: [usize; 10],
        pub time: f32,
        pub winner: Option<usize>,
        pub score: [usize; 2],
        pub first_blood: Option<f32>,
        pub first_tower: Option<f32>,
        /// First inner tower down: a core can be hit from then on.
        pub core_open: Option<f32>,
        /// Team net worth at 15:00 (None if the match ended sooner).
        pub worth15: Option<[usize; 2]>,
        pub kills10: Option<usize>,
        pub towers_left: [usize; 2],
        pub lines: Vec<Line>,
    }

    fn splitmix(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Ten of the heroes in a seeded order (the whole roster shuffled, the
    /// first ten kept, as a real match deals them): `[0..5]` Dawn, `[5..10]` Dusk.
    pub fn lineup(seed: u64) -> [usize; 10] {
        let mut s = seed ^ 0xBA1A_4CE5_EED5_0000;
        let mut all: Vec<usize> = (0..HEROES.len()).collect();
        for k in (1..all.len()).rev() {
            let j = (splitmix(&mut s) % (k as u64 + 1)) as usize;
            all.swap(k, j);
        }
        std::array::from_fn(|i| all[i])
    }

    /// The same lineup from the other side.
    pub fn mirrored(p: [usize; 10]) -> [usize; 10] {
        std::array::from_fn(|i| p[(i + 5) % 10])
    }

    fn total_xp(g: &Game, i: usize) -> f32 {
        (1..g.units[i].level).map(Game::xp_needed).sum::<f32>() + g.inner.ex[i].xp
    }

    fn worth(g: &Game, i: usize) -> usize {
        let u = &g.units[i];
        u.gold + u.items.iter().zip(SHOP.iter()).map(|(n, s)| n * s.2).sum::<usize>()
    }

    /// Play one autopilot match to its end (or `cap` sim seconds).
    pub fn play(picks: [usize; 10], seed: u64, cap: f32) -> Played {
        let mut g = Game::with_lineup(picks, seed);
        g.inner.autopilot = true;
        let dt = 0.1;
        let mut seen = g.inner.cue_seq;
        let mut gold_prev: [usize; 10] = std::array::from_fn(|i| g.units[i].gold);
        let mut gold = [0f32; 10];
        let mut hero_dealt = [0f32; 10];
        let mut lvl6 = [None; 10];
        let mut lvl11 = [None; 10];
        let mut m = Played {
            seed,
            picks,
            ..Default::default()
        };
        while g.winner.is_none() && g.time < cap {
            let t0 = g.time;
            let hp0: [f32; 10] = std::array::from_fn(|i| g.units[i].hp);
            let by0: [[f32; 10]; 10] = std::array::from_fn(|i| g.inner.ex[i].dmg_by);
            g.step(dt);
            let mut killer = [None; 10];
            for c in g.cues_since(seen) {
                match c.cue {
                    Cue::Death { unit, killer: k } if unit < 10 => killer[unit] = Some(k),
                    Cue::FirstBlood { .. } => m.first_blood = Some(c.time),
                    Cue::TowerFall { .. } if m.first_tower.is_none() => m.first_tower = Some(c.time),
                    _ => {}
                }
            }
            seen = g.inner.cue_seq;
            for i in 0..10 {
                let now = g.units[i].gold;
                if now > gold_prev[i] {
                    gold[i] += (now - gold_prev[i]) as f32;
                }
                gold_prev[i] = now;
                let lvl = g.units[i].level;
                if lvl >= 6 && lvl6[i].is_none() {
                    lvl6[i] = Some(g.time);
                }
                if lvl >= 11 && lvl11[i].is_none() {
                    lvl11[i] = Some(g.time);
                }
                // health an enemy hero lost this step, shared by the heroes who hurt
                // it in the step (a death clears that record: the killer, or failing a
                // hero killer whoever hurt it last, takes the blow)
                let lost = hp0[i] - g.units[i].hp.max(0.);
                if lost <= 0. {
                    continue;
                }
                let team = g.units[i].team;
                let mut by: Vec<usize> = (0..10)
                    .filter(|&h| g.units[h].team != team && g.inner.ex[i].dmg_by[h] > t0)
                    .collect();
                if by.is_empty() {
                    if let Some(k) = killer[i] {
                        let k = if k < 10 { Some(k) } else { g.summon_owner(k) };
                        if let Some(k) = k.filter(|&k| g.units[k].team != team) {
                            by.push(k);
                        } else if let Some(h) = (0..10)
                            .filter(|&h| g.units[h].team != team && by0[i][h] > 0. && t0 - by0[i][h] < 10.)
                            .max_by(|&a, &b| by0[i][a].total_cmp(&by0[i][b]))
                        {
                            by.push(h);
                        }
                    }
                }
                for &h in &by {
                    hero_dealt[h] += lost / by.len() as f32;
                }
            }
            if m.core_open.is_none()
                && (0..2).any(|t| (0..3).any(|l| g.units[tower_index(t, l, 1)].hp <= 0.))
            {
                m.core_open = Some(g.time);
            }
            if m.worth15.is_none() && g.time >= 900. {
                let mut w = [0; 2];
                for i in 0..10 {
                    w[g.units[i].team] += worth(&g, i);
                }
                m.worth15 = Some(w);
            }
            if m.kills10.is_none() && g.time >= 600. {
                m.kills10 = Some(g.score[0] + g.score[1]);
            }
        }
        m.time = g.time;
        m.winner = g.winner;
        m.score = g.score;
        for t in 0..2 {
            m.towers_left[t] = (0..6).filter(|&k| g.units[STRUCT0 + t * 7 + k].hp > 0.).count();
        }
        m.lines = (0..10)
            .map(|i| {
                let u = &g.units[i];
                Line {
                    hero: g.hero_of(i).unwrap(),
                    slot: i % 5,
                    won: g.winner == Some(u.team),
                    kills: u.kills,
                    deaths: u.deaths,
                    assists: g.inner.ex[i].assists,
                    cs: u.cs,
                    gold: gold[i],
                    xp: total_xp(&g, i),
                    dealt: g.inner.dealt[i],
                    hero_dealt: hero_dealt[i],
                    level: u.level,
                    lvl6: lvl6[i],
                    lvl11: lvl11[i],
                    worth: worth(&g, i),
                }
            })
            .collect();
        m
    }

    fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
        std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
    }

    /// Play `n` matches (rounded up to whole pairs) from `seed` on `threads`
    /// threads: pair k plays `lineup(seed + k)` from both sides, both with
    /// match seed `seed + k`.
    pub fn batch(n: usize, seed: u64, threads: usize, cap: f32) -> Vec<Played> {
        let pairs = n.div_ceil(2);
        let threads = threads.max(1);
        let mut all: Vec<Played> = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..threads)
                .map(|t| {
                    s.spawn(move || {
                        let mut out = vec![];
                        for k in (t..pairs).step_by(threads) {
                            let sd = seed + k as u64;
                            let p = lineup(sd);
                            out.push(play(p, sd, cap));
                            out.push(play(mirrored(p), sd, cap));
                        }
                        out
                    })
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
        });
        all.sort_by_key(|m| (m.seed, m.picks[0] != lineup(m.seed)[0]));
        all
    }

    fn quantile(v: &[f32], q: f32) -> f32 {
        if v.is_empty() {
            return f32::NAN;
        }
        let mut s = v.to_vec();
        s.sort_by(|a, b| a.total_cmp(b));
        let x = (s.len() - 1) as f32 * q;
        let (lo, hi) = (x.floor() as usize, x.ceil() as usize);
        s[lo] + (s[hi] - s[lo]) * (x - lo as f32)
    }

    fn clock(t: f32) -> String {
        if t.is_nan() {
            return "—".into();
        }
        format!("{}:{:02}", (t / 60.) as i32, (t % 60.) as i32)
    }

    /// The markdown report: per-hero table, then match pacing.
    pub fn report(all: &[Played]) -> String {
        let mut o = String::new();
        let n = all.len();
        let decided: Vec<&Played> = all.iter().filter(|m| m.winner.is_some()).collect();
        let nd = decided.len().max(1) as f32;
        let _ = writeln!(
            o,
            "| Hero | Picks | Win % (±95%) | Mid win % | K / D / A | GPM | XPM | Dmg / min | Hero dmg / min | CS | Lvl 6 | Lvl 11 (reached) | End lvl | End worth |"
        );
        let _ = writeln!(o, "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
        for h in 0..HEROES.len() {
            let lines: Vec<(&Played, &Line)> = decided
                .iter()
                .flat_map(|m| m.lines.iter().filter(move |l| l.hero == h).map(move |l| (*m, l)))
                .collect();
            let k = lines.len().max(1) as f32;
            let wins = lines.iter().filter(|(_, l)| l.won).count() as f32;
            let p = wins / k;
            let ci = 1.96 * (p * (1. - p) / k).sqrt();
            let mid: Vec<_> = lines.iter().filter(|(_, l)| l.slot == 0).collect();
            let mid_p = mid.iter().filter(|(_, l)| l.won).count() as f32 / mid.len().max(1) as f32;
            let sum = |f: &dyn Fn(&Line) -> f32| lines.iter().map(|(_, l)| f(l)).sum::<f32>();
            let mins: f32 = lines.iter().map(|(m, _)| m.time / 60.).sum::<f32>().max(1e-3);
            let l6: Vec<f32> = lines.iter().filter_map(|(_, l)| l.lvl6).collect();
            let l11: Vec<f32> = lines.iter().filter_map(|(_, l)| l.lvl11).collect();
            let _ = writeln!(
                o,
                "| {} | {} | {:.1} (±{:.1}) | {:.1} | {:.1} / {:.1} / {:.1} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {} | {} ({:.0}%) | {:.1} | {:.0} |",
                HEROES[h],
                lines.len(),
                100. * p,
                100. * ci,
                100. * mid_p,
                sum(&|l| l.kills as f32) / k,
                sum(&|l| l.deaths as f32) / k,
                sum(&|l| l.assists as f32) / k,
                sum(&|l| l.gold) / mins,
                sum(&|l| l.xp) / mins,
                sum(&|l| l.dealt) / mins,
                sum(&|l| l.hero_dealt) / mins,
                sum(&|l| l.cs as f32) / k,
                clock(quantile(&l6, 0.5)),
                clock(quantile(&l11, 0.5)),
                100. * l11.len() as f32 / k,
                sum(&|l| l.level as f32) / k,
                sum(&|l| l.worth as f32) / k,
            );
        }
        let len: Vec<f32> = decided.iter().map(|m| m.time).collect();
        let dawn = decided.iter().filter(|m| m.winner == Some(0)).count();
        let _ = writeln!(o);
        let _ = writeln!(
            o,
            "{n} matches, {} decided ({} undecided at the cap); Dawn wins {:.1}%.",
            decided.len(),
            n - decided.len(),
            100. * dawn as f32 / nd
        );
        let _ = writeln!(o);
        let _ = writeln!(o, "| Match length | min | p10 | p25 | median | mean | p75 | p90 | max |");
        let _ = writeln!(o, "| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
        let _ = writeln!(
            o,
            "| sim time | {} | {} | {} | {} | {} | {} | {} | {} |",
            clock(quantile(&len, 0.)),
            clock(quantile(&len, 0.1)),
            clock(quantile(&len, 0.25)),
            clock(quantile(&len, 0.5)),
            clock(len.iter().sum::<f32>() / nd),
            clock(quantile(&len, 0.75)),
            clock(quantile(&len, 0.9)),
            clock(quantile(&len, 1.)),
        );
        let _ = writeln!(o);
        let buckets = ["< 20", "20–25", "25–30", "30–35", "35–40", "40–45", "45–50", "≥ 50"];
        let mut hist = [0usize; 8];
        for &t in &len {
            let k = if t < 1200. { 0 } else { (((t - 1200.) / 300.) as usize + 1).min(7) };
            hist[k] += 1;
        }
        let _ = writeln!(o, "| Minutes | {} |", buckets.join(" | "));
        let _ = writeln!(o, "| --- |{}", " --- |".repeat(8));
        let _ = writeln!(
            o,
            "| matches | {} |",
            hist.iter().map(|c| format!("{c} ({:.0}%)", 100. * *c as f32 / nd)).collect::<Vec<_>>().join(" | ")
        );
        let _ = writeln!(o);
        let kills: Vec<f32> = decided.iter().map(|m| (m.score[0] + m.score[1]) as f32).collect();
        let kpm: Vec<f32> = decided.iter().map(|m| (m.score[0] + m.score[1]) as f32 / (m.time / 60.)).collect();
        let k10: Vec<f32> = decided.iter().filter_map(|m| m.kills10.map(|k| k as f32)).collect();
        let fb: Vec<f32> = decided.iter().filter_map(|m| m.first_blood).collect();
        let ft: Vec<f32> = decided.iter().filter_map(|m| m.first_tower).collect();
        let co: Vec<f32> = decided.iter().filter_map(|m| m.core_open).collect();
        // comebacks: the side behind on net worth at 15:00 wins
        let at15: Vec<(&Played, usize, usize)> = decided
            .iter()
            .filter_map(|m| m.worth15.map(|w| (*m, w[0].abs_diff(w[1]), if w[0] < w[1] { 0 } else { 1 })))
            .filter(|(_, d, _)| *d > 0)
            .collect();
        let comeback = |min: usize| {
            let v: Vec<_> = at15.iter().filter(|(_, d, _)| *d >= min).collect();
            let c = v.iter().filter(|(m, _, behind)| m.winner == Some(*behind)).count();
            (c, v.len())
        };
        let (c0, n0) = comeback(1);
        let (c1, n1) = comeback(2000);
        let (c2, n2) = comeback(5000);
        let lead: Vec<f32> = at15.iter().map(|(_, d, _)| *d as f32).collect();
        let _ = writeln!(o, "| Per match | median | mean | p10 | p90 |");
        let _ = writeln!(o, "| --- | --- | --- | --- | --- |");
        let row = |o: &mut String, name: &str, v: &[f32], time: bool| {
            let f = |x: f32| if time { clock(x) } else { format!("{x:.1}") };
            let mean = v.iter().sum::<f32>() / v.len().max(1) as f32;
            let _ = writeln!(
                o,
                "| {name} | {} | {} | {} | {} |",
                f(quantile(v, 0.5)),
                f(mean),
                f(quantile(v, 0.1)),
                f(quantile(v, 0.9))
            );
        };
        row(&mut o, "Hero kills", &kills, false);
        row(&mut o, "Kills per minute", &kpm, false);
        row(&mut o, "Kills by 10:00", &k10, false);
        row(&mut o, "First blood", &fb, true);
        row(&mut o, "First tower", &ft, true);
        row(&mut o, "First inner tower (a core opens)", &co, true);
        row(&mut o, "Net worth gap at 15:00", &lead, false);
        let _ = writeln!(o);
        let pct = |c: usize, n: usize| 100. * c as f32 / n.max(1) as f32;
        let _ = writeln!(
            o,
            "Comebacks (the side behind on net worth at 15:00 wins): {:.1}% of {n0} ({c0}); behind by 2000+: {:.1}% of {n1}; by 5000+: {:.1}% of {n2}.",
            pct(c0, n0),
            pct(c1, n1),
            pct(c2, n2)
        );
        o
    }

    #[test]
    #[ignore]
    fn balance_batch() {
        let n: usize = env("ECLIPSE_BALANCE_N", 400);
        let seed: u64 = env("ECLIPSE_BALANCE_SEED", 1);
        let cores = std::thread::available_parallelism().map_or(4, |c| c.get());
        let threads: usize = env("ECLIPSE_BALANCE_THREADS", cores.saturating_sub(2).max(1));
        let cap: f32 = env("ECLIPSE_BALANCE_CAP", 5400.);
        let t = std::time::Instant::now();
        let all = batch(n, seed, threads, cap);
        let mut o = report(&all);
        let _ = writeln!(
            o,
            "\n_{} matches from seed {seed}, cap {cap:.0} s, {threads} threads, {:.0} s wall._",
            all.len(),
            t.elapsed().as_secs_f32()
        );
        println!("{o}");
        if let Ok(path) = std::env::var("ECLIPSE_BALANCE_OUT") {
            std::fs::write(&path, &o).unwrap();
        }
        // determinism: a pair replays identically
        if let Some(m) = all.first() {
            let again = play(m.picks, m.seed, cap);
            assert_eq!((again.time, again.winner, again.score), (m.time, m.winner, m.score));
        }
    }

    #[test]
    fn lineups_deal_ten_distinct_heroes_and_mirror() {
        let mut seen = [0usize; HEROES.len()];
        for s in 0..50 {
            let p = lineup(s);
            let mut q = p;
            q.sort();
            assert!(q.windows(2).all(|w| w[0] < w[1]), "a hero twice: {p:?}");
            assert!(q[9] < HEROES.len());
            for h in p {
                seen[h] += 1;
            }
            assert_eq!(mirrored(mirrored(p)), p);
        }
        assert!(seen.iter().all(|&c| c > 0), "a hero never dealt: {seen:?}");
        assert_ne!(lineup(1), lineup(2));
    }
}
