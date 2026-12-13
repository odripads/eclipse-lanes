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
        while g.winner.is_none() && g.time < 1800. {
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

/// Bot quality report: how 2015-pub-like the bots play over seeded full matches.
#[cfg(test)]
pub(crate) mod bot_report {
    use super::*;

    /// What one all-bot match looked like (see `play`).
    #[derive(Default, Clone, Debug)]
    pub struct BotMatch {
        pub seed: u64,
        pub time: f32,
        pub winner: Option<usize>,
        pub score: [usize; 2],
        /// Role of each hero (`Role` as an index into `ROLE_NAMES`).
        pub role: [usize; 10],
        /// Last hits and denies at 10:00 (None when the match ended sooner) and at the end.
        pub at10: Option<([usize; 10], [usize; 10])>,
        pub lh: [usize; 10],
        pub dn: [usize; 10],
        /// Ticks alive, idle ticks (see `idle`) and the longest idle stretch (s).
        pub alive: [u32; 10],
        pub idle: [u32; 10],
        pub idle_run: [f32; 10],
        /// Towers each team lost.
        pub towers_lost: [usize; 2],
        /// Hero deaths, and the fights they fell in: a death within `FIGHT_GAP`
        /// of the last one joins its fight. Teamfights have three deaths or more.
        pub deaths: usize,
        pub fights: usize,
        pub teamfights: usize,
        /// CPU time of every tick (µs), of the bots' thinking in it (µs), and
        /// the most bot decisions in one tick.
        pub tick_us: Vec<f32>,
        pub think_us: Vec<f32>,
        pub calls_max: u32,
        /// Idle ticks by cause: the bot's task, its order and the match phase.
        pub idle_why: std::collections::BTreeMap<String, u32>,
        /// Tharvok's falls: (sim time, killing team).
        pub boss_kills: Vec<(f32, usize)>,
        /// Hero deaths within `PIT_FIGHT` of the pit while Tharvok stood.
        pub pit_deaths: usize,
        /// Pulls and stacks per team, Embers taken (all, by a core), Embers
        /// burned, Pearls drunk, and each hero's jungle last hits.
        pub pulls: [(usize, usize); 2],
        pub relics: [usize; 4],
        pub jungle: [usize; 10],
    }

    /// Why hero `i` stands idle, for the report: task, order and phase.
    fn idle_cause(g: &Game, i: usize) -> String {
        let e = &g.inner.ex[i];
        let task = match e.task {
            Some((t, _)) => format!("{t:?}").split('(').next().unwrap_or("").to_string(),
            None => "lane".into(),
        };
        let order = format!("{:?}", e.order);
        let order = order
            .split(['(', ' ', '{'])
            .next()
            .unwrap_or("")
            .to_string();
        let phase = if g.time < 300. {
            "laning"
        } else if g.time < GROUP_TIME {
            "mid"
        } else if g.time < 1200. {
            "grouped"
        } else {
            "late"
        };
        let home = g.units[i].pos.distance(fountain(g.units[i].team)) <= FOUNTAIN_RADIUS;
        format!(
            "{task}/{order}/{phase}{}{}",
            if home { "/fountain" } else { "" },
            if e.retreat { "/retreat" } else { "" }
        )
    }

    /// Hero deaths further apart than this are separate fights.
    pub const FIGHT_GAP: f32 = 15.;
    /// A hero death this close to Tharvok's pit while he stands is a fight over him.
    pub const PIT_FIGHT: f32 = 1500.;

    /// Hero `i` stands idle this tick: alive and still, with no attack, spell,
    /// disable, healing or Gloamwell to hold, and nothing to do nearby (no lane
    /// creep within 800, no enemy hero in sight within 1200). Waiting by the
    /// wave for a last hit or holding a post behind it counts as laning.
    pub fn idle(g: &Game, i: usize, before: Vec2) -> bool {
        let u = &g.units[i];
        let e = &g.inner.ex[i];
        if u.hp <= 0. || u.pos.distance(before) > 1. {
            return false;
        }
        if e.swing.is_some()
            || e.casting.is_some()
            || e.channel > 0.
            || e.stun > 0.
            || e.root > 0.
            || e.knock_t > 0.
        {
            return false;
        }
        if let Order::Attack(t, id) = e.order {
            if g.valid((t, id)) {
                return false;
            }
        }
        if e.target.is_some_and(|t| g.valid(t))
            && matches!(
                e.order,
                Order::AttackMove(_) | Order::Idle | Order::HoldPosition
            )
        {
            return false;
        }
        if u.pos.distance(fountain(u.team)) <= FOUNTAIN_RADIUS
            && (u.hp < 0.98 * u.max_hp || u.mana < 0.98 * u.max_mana)
        {
            return false;
        }
        let sh = &g.inner.shrine;
        if sh.active && u.pos.distance(sh.pos()) <= SHRINE_RADIUS + 60. {
            return false;
        }
        let creeps = (FIRST_MINION..g.units.len())
            .any(|c| g.alive(c) && g.units[c].pos.distance(u.pos) < 800.);
        let foes = (0..10).any(|j| {
            g.units[j].team != u.team
                && g.alive(j)
                && !g.hidden(j, u.team)
                && g.units[j].pos.distance(u.pos) < 1200.
        });
        !(creeps || foes)
    }

    /// Play one all-bot match at 30 Hz to the end (or 30 minutes).
    pub fn play(mut g: Game, seed: u64) -> BotMatch {
        g.inner.autopilot = true;
        let mut m = BotMatch {
            seed,
            ..Default::default()
        };
        for i in 0..10 {
            m.role[i] = g.dealt_role(i) as usize;
        }
        let dt = 1. / 30.;
        let mut seen = g.inner.cue_seq;
        let mut last_death = f32::NEG_INFINITY;
        let mut fight_deaths = 0;
        let mut idle_since = [f32::NAN; 10];
        let _ = think_clock::take();
        m.tick_us.reserve(54_000);
        m.think_us.reserve(54_000);
        while g.winner.is_none() && g.time < 1800. {
            if m.at10.is_none() && g.time >= 600. {
                let lh = std::array::from_fn(|i| g.units[i].cs);
                let dn = std::array::from_fn(|i| g.inner.ex[i].denies);
                m.at10 = Some((lh, dn));
            }
            let before: Vec<Vec2> = g.units[..10].iter().map(|u| u.pos).collect();
            let t0 = think_clock::now();
            g.step(dt);
            let tick = think_clock::now().saturating_sub(t0);
            let (ns, calls) = think_clock::take();
            // the first second builds lazy tables (the walk grid): not a match tick
            if g.time > 1. {
                m.tick_us.push(tick as f32 / 1000.);
                m.think_us.push(ns as f32 / 1000.);
                m.calls_max = m.calls_max.max(calls);
            }
            for c in g.cues_since(seen) {
                match c.cue {
                    Cue::Death { unit, .. } if unit < 10 => {
                        m.deaths += 1;
                        if g.boss_unit().is_some()
                            && g.units[unit].pos.distance(BOSS_PIT) < PIT_FIGHT
                        {
                            m.pit_deaths += 1;
                        }
                        if c.time - last_death > FIGHT_GAP {
                            m.fights += 1;
                            if fight_deaths >= 3 {
                                m.teamfights += 1;
                            }
                            fight_deaths = 0;
                        }
                        fight_deaths += 1;
                        last_death = c.time;
                    }
                    Cue::TowerFall { team } => m.towers_lost[team] += 1,
                    _ => {}
                }
            }
            seen = g.inner.cue_seq;
            for i in 0..10 {
                if g.units[i].hp <= 0. {
                    idle_since[i] = f32::NAN;
                    continue;
                }
                m.alive[i] += 1;
                if idle(&g, i, before[i]) {
                    m.idle[i] += 1;
                    *m.idle_why.entry(idle_cause(&g, i)).or_insert(0) += 1;
                    if idle_since[i].is_nan() {
                        idle_since[i] = g.time;
                    }
                    m.idle_run[i] = m.idle_run[i].max(g.time - idle_since[i]);
                } else {
                    idle_since[i] = f32::NAN;
                }
            }
        }
        if fight_deaths >= 3 {
            m.teamfights += 1;
        }
        m.time = g.time;
        m.winner = g.winner;
        m.score = g.score;
        for i in 0..10 {
            m.lh[i] = g.units[i].cs;
            m.dn[i] = g.inner.ex[i].denies;
        }
        m.boss_kills = g.inner.boss.slain.clone();
        m.pulls = g.inner.pulls;
        m.relics = g.inner.relics;
        m.jungle = g.inner.jungle_cs;
        m
    }

    /// `n` all-bot matches on `threads` threads: player hero `k % 10`, seed
    /// `base + k * 7919`, Dawn's and Dusk's bots at `levels`.
    pub fn play_many(
        n: usize,
        base: u64,
        threads: usize,
        levels: [Difficulty; 2],
    ) -> Vec<BotMatch> {
        let mut all: Vec<BotMatch> = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..threads)
                .map(|t| {
                    s.spawn(move || {
                        (t..n)
                            .step_by(threads)
                            .map(|k| {
                                let seed = base + k as u64 * 7919;
                                let mut g = Game::with_seed(k % 10, seed);
                                g.set_difficulty(0, levels[0]);
                                g.set_difficulty(1, levels[1]);
                                play(g, seed)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
        });
        all.sort_by_key(|m| m.seed);
        all
    }

    fn pct(v: &mut [f32], p: f32) -> f32 {
        if v.is_empty() {
            return 0.;
        }
        v.sort_by(|a, b| a.total_cmp(b));
        v[((v.len() - 1) as f32 * p).round() as usize]
    }

    /// Print the report (the numbers docs/heroes.md § Bots quotes).
    pub fn print(all: &[BotMatch]) {
        let n = all.len() as f32;
        println!("BOT REPORT over {} seeded all-bot matches", all.len());
        println!(
            "| Role | LH @10 | DN @10 | LH / 10 min | DN / 10 min | Idle % | Longest idle (s) |"
        );
        println!("| --- | --- | --- | --- | --- | --- | --- |");
        for r in 0..5 {
            let (mut lh10, mut dn10, mut k10) = (0., 0., 0.);
            let (mut lh, mut dn, mut mins) = (0., 0., 0.);
            let (mut idle, mut alive) = (0u64, 0u64);
            let mut run: f32 = 0.;
            for m in all {
                for i in (0..10).filter(|&i| m.role[i] == r) {
                    if let Some((l, d)) = &m.at10 {
                        lh10 += l[i] as f32;
                        dn10 += d[i] as f32;
                        k10 += 1.;
                    }
                    lh += m.lh[i] as f32;
                    dn += m.dn[i] as f32;
                    mins += m.time / 600.;
                    idle += m.idle[i] as u64;
                    alive += m.alive[i] as u64;
                    run = run.max(m.idle_run[i]);
                }
            }
            println!(
                "| {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.2} | {:.1} |",
                ROLE_NAMES[r],
                lh10 / f32::max(k10, 1.),
                dn10 / f32::max(k10, 1.),
                lh / mins.max(1e-3),
                dn / mins.max(1e-3),
                100. * idle as f32 / alive.max(1) as f32,
                run
            );
        }
        let idle: u64 = all
            .iter()
            .flat_map(|m| m.idle.iter())
            .map(|&x| x as u64)
            .sum();
        let alive: u64 = all
            .iter()
            .flat_map(|m| m.alive.iter())
            .map(|&x| x as u64)
            .sum();
        let mut lens: Vec<f32> = all.iter().map(|m| m.time).collect();
        let avg = lens.iter().sum::<f32>() / n;
        let (lo, mid, hi) = (pct(&mut lens, 0.), pct(&mut lens, 0.5), pct(&mut lens, 1.));
        let dawn = all.iter().filter(|m| m.winner == Some(0)).count();
        let dusk = all.iter().filter(|m| m.winner == Some(1)).count();
        let towers: usize = all
            .iter()
            .map(|m| m.towers_lost[0] + m.towers_lost[1])
            .sum();
        let loser_towers: usize = all
            .iter()
            .filter_map(|m| m.winner.map(|w| m.towers_lost[w]))
            .sum();
        let deaths: usize = all.iter().map(|m| m.deaths).sum();
        let fights: usize = all.iter().map(|m| m.fights).sum();
        let teamfights: usize = all.iter().map(|m| m.teamfights).sum();
        println!(
            "Idle {:.2}% of bot time alive; length median {mid:.0}s, avg {avg:.0}s ({lo:.0}-{hi:.0}); Dawn {dawn} / Dusk {dusk} / undecided {}",
            100. * idle as f32 / alive.max(1) as f32,
            all.len() - dawn - dusk
        );
        println!(
            "Towers taken {:.1} / match (the winner lost {:.1}); kills {:.1} / match in {:.1} fights: {:.2} kills / fight, {:.1} teamfights (3+ deaths) / match",
            towers as f32 / n,
            loser_towers as f32 / n,
            deaths as f32 / n,
            fights as f32 / n,
            deaths as f32 / fights.max(1) as f32,
            teamfights as f32 / n
        );
        // each side's cores (carry, mid, offlane): last hits at 10:00 per hero
        let side_lh = |team: usize| {
            let (mut lh, mut k) = (0., 0.);
            for m in all {
                if let Some((l, _)) = &m.at10 {
                    for i in (team * 5..team * 5 + 5).filter(|&i| m.role[i] < 3) {
                        lh += l[i] as f32;
                        k += 1.;
                    }
                }
            }
            lh / f32::max(k, 1.)
        };
        println!(
            "Core LH @10: Dawn {:.1}, Dusk {:.1}",
            side_lh(0),
            side_lh(1)
        );
        // the jungle and Tharvok
        let mm = |t: f32| format!("{}:{:02}", (t / 60.) as i32, (t % 60.) as i32);
        let mut firsts: Vec<f32> = all
            .iter()
            .filter_map(|m| m.boss_kills.first().map(|k| k.0))
            .collect();
        let kills: usize = all.iter().map(|m| m.boss_kills.len()).sum();
        let by_side = |t: usize| {
            all.iter()
                .flat_map(|m| m.boss_kills.iter())
                .filter(|k| k.1 == t)
                .count()
        };
        let slain = firsts.len();
        let first = |p: f32, v: &mut Vec<f32>| {
            if v.is_empty() {
                "-".to_string()
            } else {
                mm(pct(v, p))
            }
        };
        println!(
            "Tharvok: {:.2} kills / match (Dawn {} / Dusk {}), slain in {:.0}% of matches; first kill p10 {} p50 {} p90 {}; {:.2} hero deaths / match at the pit while he stands",
            kills as f32 / n,
            by_side(0),
            by_side(1),
            100. * slain as f32 / n,
            first(0.1, &mut firsts),
            first(0.5, &mut firsts),
            first(0.9, &mut firsts),
            all.iter().map(|m| m.pit_deaths).sum::<usize>() as f32 / n,
        );
        let relics = |k: usize| all.iter().map(|m| m.relics[k]).sum::<usize>();
        println!(
            "Embers taken {:.2} / match ({:.0}% by a core), burned {:.2}; Pearls drunk {:.2}",
            relics(0) as f32 / n,
            100. * relics(1) as f32 / relics(0).max(1) as f32,
            relics(2) as f32 / n,
            relics(3) as f32 / n,
        );
        let pulls = |t: usize| all.iter().map(|m| m.pulls[t].0).sum::<usize>() as f32 / n;
        let stacks = |t: usize| all.iter().map(|m| m.pulls[t].1).sum::<usize>() as f32 / n;
        let pulled = all
            .iter()
            .filter(|m| m.pulls[0].0 + m.pulls[1].0 > 0)
            .count();
        println!(
            "Support pulls / match: Dawn {:.2}, Dusk {:.2} (some pull in {:.0}% of matches); stacks / match: Dawn {:.2}, Dusk {:.2}",
            pulls(0),
            pulls(1),
            100. * pulled as f32 / n,
            stacks(0),
            stacks(1),
        );
        let jungle_role = |r: usize| {
            let (mut cs, mut k) = (0., 0.);
            for m in all {
                for i in (0..10).filter(|&i| m.role[i] == r) {
                    cs += m.jungle[i] as f32;
                    k += 1.;
                }
            }
            cs / f32::max(k, 1.)
        };
        println!(
            "Jungle last hits / hero / match: {}",
            (0..5)
                .map(|r| format!("{} {:.1}", ROLE_NAMES[r], jungle_role(r)))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let mut why: std::collections::BTreeMap<&str, u32> = Default::default();
        for m in all {
            for (k, v) in &m.idle_why {
                *why.entry(k.as_str()).or_insert(0) += v;
            }
        }
        let mut why: Vec<(&str, u32)> = why.into_iter().collect();
        why.sort_by(|a, b| b.1.cmp(&a.1));
        let total: u32 = why.iter().map(|w| w.1).sum();
        println!(
            "Idle causes (task/order/phase): {}",
            why.iter()
                .take(8)
                .map(|(k, v)| format!("{k} {:.0}%", 100. * *v as f32 / total.max(1) as f32))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let mut ticks: Vec<f32> = all.iter().flat_map(|m| m.tick_us.iter().cloned()).collect();
        let mut think: Vec<f32> = all
            .iter()
            .flat_map(|m| m.think_us.iter().cloned())
            .collect();
        let think_mean = think.iter().sum::<f32>() / think.len().max(1) as f32;
        println!(
            "Tick µs p50 {:.0} p99 {:.0} max {:.0} | bot think µs mean {:.1} p99 {:.0} p99.9 {:.0} max {:.0} | most bot decisions in one tick {}",
            pct(&mut ticks, 0.5),
            pct(&mut ticks, 0.99),
            pct(&mut ticks, 1.),
            think_mean,
            pct(&mut think, 0.99),
            pct(&mut think, 0.999),
            pct(&mut think, 1.),
            all.iter().map(|m| m.calls_max).max().unwrap_or(0)
        );
    }

    /// `ECLIPSE_BOTS_N` matches (default 40) from seed `ECLIPSE_BOTS_SEED`
    /// (default 2015) on `ECLIPSE_BOTS_THREADS` threads (default: all cores),
    /// Dawn and Dusk at `ECLIPSE_BOTS_LEVELS` (default `normal,normal`).
    #[test]
    #[ignore]
    fn bot_quality_report() {
        let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
        let n = env("ECLIPSE_BOTS_N").unwrap_or(40) as usize;
        let base = env("ECLIPSE_BOTS_SEED").unwrap_or(2015);
        let threads = env("ECLIPSE_BOTS_THREADS")
            .map(|t| t as usize)
            .unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |c| c.get()));
        let levels = std::env::var("ECLIPSE_BOTS_LEVELS").unwrap_or_default();
        let mut levels = levels.split(',').map(|l| {
            let k = DIFFICULTY_NAMES
                .iter()
                .position(|d| d.eq_ignore_ascii_case(l.trim()));
            Difficulty::from_index(k.unwrap_or(1))
        });
        let levels = [
            levels.next().unwrap_or_default(),
            levels.next().unwrap_or_default(),
        ];
        println!("Dawn bots {:?}, Dusk bots {:?}", levels[0], levels[1]);
        let all = play_many(n, base, threads.max(1), levels);
        print(&all);
    }
}
