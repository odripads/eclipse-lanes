//! `ECLIPSE_SMOKE=1`: a scripted pass through the client's screens that saves one
//! capture per scene to `$TMPDIR/vale-NN-<scene>.png`, then quits. On macOS run it
//! through `scripts/smoke-2d-mac.sh`, whose build never shows or activates a window.
//!
//! `ECLIPSE_SMOKE_HERO` (0-13) picks the player's hero; `ECLIPSE_SMOKE_STEPS` the sim
//! steps (30 a second) before the lane capture. The last scene, `soak`, plays ten
//! seconds of live autopilot and prints frame-time percentiles to stderr.
use super::*;

/// A scene starts on its frame and is captured `SETTLE` frames later, so sprite
/// tracks, fades and fog have drawn at least once in the new state.
const SETTLE: usize = 2;

pub struct Smoke {
    frame: usize,
    pub hero: Option<usize>,
    /// Pointer position to draw with (hover rings, tooltips), in 1440x900 space.
    pub mouse: Option<Vec2>,
    scene: usize,
    capture_at: usize,
    /// Frame intervals and CPU work per frame (ms) recorded during the soak.
    soak: Vec<f32>,
    work: Vec<f32>,
    started: Option<std::time::Instant>,
}

/// Frames of live play the soak scene records.
const SOAK_FRAMES: usize = 600;

/// Scenes in order; each one sets up the match and names its capture.
const SCENES: &[&str] = &[
    "menu",
    "base",
    "shop",
    "lane",
    "hud",
    "shrine",
    "lineup",
    "tower",
    "recap",
    "teamfight",
    "scores",
    "core-falls",
    "victory",
    "tiers",
    "soak",
];

fn env<T: std::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

/// Index of the unit playing hero `h`.
fn hero_unit(g: &Game, h: usize) -> usize {
    (0..10).find(|&i| g.hero_of(i) == Some(h)).unwrap_or(0)
}

/// Step `g` until `done`, at most `limit` ticks. Returns whether `done` held.
fn run(g: &mut Game, limit: usize, mut done: impl FnMut(&Game) -> bool) -> bool {
    for k in 0..limit {
        if g.winner.is_some() {
            return done(g);
        }
        if k % 10 == 0 && done(g) {
            return true;
        }
        g.step(1. / 30.);
    }
    done(g)
}

/// A moment where at least six heroes, both teams among them, stand within 700
/// units of one hero Dawn can see. Returns the fight's centre.
fn fight(g: &Game) -> Option<Vec2> {
    let seen = |i: usize| g.units[i].hp > 0. && !g.hidden(i, 0);
    (0..10).filter(|&i| seen(i)).find_map(|i| {
        let near: Vec<usize> = (0..10)
            .filter(|&j| seen(j) && g.units[j].pos.distance(g.units[i].pos) < 700.)
            .collect();
        let dusk = near.iter().filter(|&&j| g.units[j].team == 1).count();
        (near.len() >= 5 && dusk >= 2 && near.len() - dusk >= 2)
            .then(|| near.iter().map(|&j| g.units[j].pos).sum::<Vec2>() / near.len() as f32)
    })
}

impl Smoke {
    pub fn from_env() -> Option<Self> {
        std::env::var_os("ECLIPSE_SMOKE")?;
        Some(Self {
            frame: 0,
            hero: env("ECLIPSE_SMOKE_HERO").filter(|&h: &usize| h < HEROES.len()),
            mouse: None,
            scene: 0,
            capture_at: 3,
            soak: Vec::new(),
            work: Vec::new(),
            started: None,
        })
    }

    /// Called at the top of each frame, before any update or drawing.
    pub fn frame_start(&mut self) {
        self.started = Some(std::time::Instant::now());
    }

    /// Called after the frame is drawn: save the capture if one is due, then set up
    /// the next scene. Returns true when the run is over.
    pub fn after_frame(&mut self, game: &mut Option<Match>, ui: &Ui, hero: usize) -> bool {
        let frame = self.frame;
        self.frame += 1;
        let name = SCENES[self.scene];
        if name == "soak" && frame + SOAK_FRAMES <= self.capture_at + 1 {
            // skip the frame that ran the setup; it stepped minutes of sim
        } else if name == "soak" {
            self.soak.push(get_frame_time() * 1000.);
            if let Some(t) = self.started {
                self.work.push(t.elapsed().as_secs_f32() * 1000.);
            }
        }
        if frame != self.capture_at {
            return false;
        }
        if name == "soak" {
            self.report_soak();
        }
        if name == "scores" {
            if let Some(s) = game.as_ref() {
                set_camera(&view_camera(Rect::new(0., 0., 1440., 900.)));
                s.scores(ui);
            }
        }
        let path = std::env::temp_dir().join(format!("vale-{:02}-{name}.png", self.scene));
        get_screen_data().export_png(path.to_str().unwrap());
        self.scene += 1;
        let Some(&next) = SCENES.get(self.scene) else {
            return true;
        };
        // the recap waits a moment longer, so the kill-feed row has slid in
        self.capture_at = self.frame
            + SETTLE
            + match next {
                "recap" => 14,
                "soak" => SOAK_FRAMES,
                _ => 0,
            };
        self.mouse = None;
        self.setup(next, game, hero);
        false
    }

    fn setup(&mut self, scene: &str, game: &mut Option<Match>, hero: usize) {
        let fresh = |seed: u64| {
            let mut m = Match::new(hero, true);
            m.g = Game::with_seed(hero, seed);
            m.g.inner.practice = true;
            m
        };
        match scene {
            "base" => *game = Some(fresh(7)),
            "shop" => {
                let s = game.as_mut().unwrap();
                s.g.units[0].gold = 2650;
                s.g.units[0].items[sim::EMBER_BLADE] = 1;
                s.g.units[0].items[sim::SWIFT_BOOTS] = 1;
                s.g.units[0].items[sim::ASTRAL_ORB] = 1;
                s.g.units[0].items[sim::DAWNMILK_FLASK] = 3;
                // actives: the Charm ready, the Shard recharging; the Gloamwell's Favor
                s.g.units[0].items[sim::CLEARWATER] = 1;
                s.g.units[0].items[sim::WAYGLASS] = 1;
                s.g.inner.ex[0].item_cd[1] = 9.4;
                s.g.inner.shrine.favor[0] = 42.;
                // a quick-buy goal with one part held, and something in the stash
                s.g.set_auto_buy(false);
                s.g.set_goal(Some(sim::GLOAMFANG_SABER));
                s.g.inner.purse[0].stash[sim::CAIRN_BELT] = 1;
                s.shop = true;
                self.mouse = Some(hud::row(sim::HEARTHWARD).center());
            }
            "lane" => {
                let mut s = fresh(11);
                s.g.inner.autopilot = true;
                let steps = env("ECLIPSE_SMOKE_STEPS").unwrap_or(2250);
                for _ in 0..steps {
                    s.g.step(1. / 30.);
                }
                s.cam = s.g.units[0].pos;
                *game = Some(s);
            }
            "hud" => {
                // the console in every state at once, held still: ranks with a point to
                // spend, a cooldown, mana short of the dearest ability, effects, items
                // with an active recharging and a refused cast, both of Tharvok's relics;
                // Q hovered (its tooltip)
                let s = game.as_mut().unwrap();
                let g = &mut s.g;
                g.inner.autopilot = false;
                let u = &mut g.units[0];
                u.hp = u.hp.max(u.max_hp * 0.8);
                u.level = u.level.max(9);
                u.cd = [0., 6.4, 0., 0.];
                let costs = SPELLS[hero].map(|sp| sp.2);
                let dearest = costs.iter().cloned().fold(0., f32::max);
                u.max_mana = u.max_mana.max(dearest + 40.);
                u.mana = dearest - 1.;
                u.items = [0; ITEM_KINDS];
                for k in [0, 7, 11, 3, sim::CLEARWATER, sim::WAYGLASS] {
                    u.items[k] = 1;
                }
                let now = g.time;
                let e = &mut g.inner.ex[0];
                e.ranks = [3, 2, 2, 1];
                e.points = 1;
                e.haste = 2.6;
                e.shield = 140.;
                e.slow = 1.7;
                e.slow_pct = 0.3;
                e.item_cd = [0.; sim::ACTIVES];
                e.item_cd[1] = 9.9;
                // a Tide Ember with 3:56 left and two Deep Pearls
                e.ember = now + 236.;
                e.pearls = 2;
                s.frozen = true;
                let q = hud::ability(0).center();
                s.fx.settle(&s.g, q);
                s.fx.fail(2);
                self.mouse = Some(q);
                eprintln!("SMOKE painted icons for {:?}", hud::painted_heroes());
            }
            "lineup" => *game = Some(self.lineup(fresh(5))),
            "tiers" => {
                // a jungle ledge (its cliff, ramp and pale lip) over the river's low ground,
                // a Watchlight planted below it, and the player aiming another
                let mut s = fresh(7);
                let r = eclipse_lanes::layout::tiers::ramps()[6];
                let foot = r.c + r.dir * (r.half_len + 110.);
                let top = r.c - r.dir * (r.half_len + 90.);
                s.g.units[0].pos = foot;
                s.g.units[0].items[sim::WATCHLIGHT] = 2;
                s.g.plant(foot + vec2(-40., 120.));
                for _ in 0..4 {
                    s.g.step(1. / 30.);
                }
                s.g.update_sight();
                s.ward_aim = true;
                s.cam = r.c + vec2(-60., 60.);
                s.follow = false;
                self.mouse = Some((top - s.cam) / s.zoom + vec2(720., 450.));
                *game = Some(s);
            }
            "shrine" => {
                // the Gloamwell's first rising, with Dawn halfway through claiming it
                let mut s = fresh(13);
                s.g.inner.autopilot = true;
                s.g.inner.practice = false;
                run(&mut s.g, 30 * 200, |g| g.inner.shrine.active);
                assert!(s.g.inner.shrine.active, "the Gloamwell never rose");
                let at = s.g.shrine_target();
                let spot = at + vec2(-150., 80.);
                s.g.inner.autopilot = false;
                for _ in 0..45 {
                    // Dawn holds the ring alone (Dusk's heroes are sent home), so the
                    // claim builds; the player stands clear of the gem
                    s.g.units[0].pos = spot;
                    for i in 0..10 {
                        if s.g.units[i].team == 1 && s.g.units[i].pos.distance(at) < 1100. {
                            s.g.units[i].pos = sim::fountain(1);
                        }
                    }
                    s.g.step(1. / 30.);
                }
                s.g.update_sight();
                s.cam = at + vec2(0., 60.);
                s.follow = false;
                *game = Some(s);
            }
            "soak" => {
                // live autopilot play around the first lane fights
                let mut s = fresh(17);
                s.g.inner.autopilot = true;
                s.g.inner.practice = false;
                run(&mut s.g, 30 * 200, |_| false);
                s.cam = s.g.units[0].pos;
                *game = Some(s);
            }
            "tower" => {
                let mut s = fresh(3);
                let tower = sim::tower_pos(1, 1, 0);
                s.g.units[0].pos = tower + vec2(-320., 320.);
                s.cam = s.g.units[0].pos;
                s.g.step(0.1);
                assert!(s.g.structure_lock().is_some());
                *game = Some(s);
            }
            "recap" => {
                let s = game.as_mut().unwrap();
                run(&mut s.g, 400, |g| g.units[0].hp <= 0.);
                assert!(!s.g.inner.hits.is_empty());
                assert!(s.g.units[0].hp <= 0.);
            }
            "teamfight" => {
                let mut s = fresh(23);
                s.g.inner.autopilot = true;
                s.g.inner.practice = false;
                run(&mut s.g, 30 * 60 * 14, |g| {
                    g.time > 300. && fight(g).is_some()
                });
                if let Some(c) = fight(&s.g) {
                    for _ in 0..12 {
                        s.g.step(1. / 30.);
                    }
                    s.follow = false;
                    s.cam = c;
                }
                *game = Some(s);
            }
            "scores" => {}
            "core-falls" => {
                let s = game.as_mut().unwrap();
                // matches run 12 to 25 minutes; allow up to 30
                run(&mut s.g, 54000, |g| g.winner.is_some());
                assert!(s.g.winner.is_some());
                s.follow = false;
                s.ending_at(1.1);
            }
            "victory" => {
                let s = game.as_mut().unwrap();
                s.ending_at(9.);
            }
            _ => {}
        }
    }

    /// Every hero, both teams' creeps, Sylvarch's treant and the towers' scale, on
    /// the middle lane with the trees around them.
    fn report_soak(&self) {
        for (what, v) in [("frame interval", &self.soak), ("CPU work", &self.work)] {
            let mut t = v.clone();
            if t.is_empty() {
                continue;
            }
            t.sort_by(f32::total_cmp);
            let at = |q: f32| t[((t.len() - 1) as f32 * q) as usize];
            let over = |ms: f32| t.iter().filter(|&&x| x > ms).count();
            eprintln!(
                "Soak {what}: {} frames, p50 {:.1} ms, p95 {:.1}, p99 {:.1}, max {:.1}; over 17 ms: {}, over 33 ms: {}",
                t.len(),
                at(0.5),
                at(0.95),
                at(0.99),
                t[t.len() - 1],
                over(17.),
                over(33.),
            );
        }
    }

    fn lineup(&mut self, mut s: Match) -> Match {
        let g = &mut s.g;
        // first waves out on every lane
        // (past the opening hint toast, which would cover the line)
        run(g, 30 * 20, |g| g.units.len() > 40 && g.time > 12.5);
        let c = LANES[1][1].lerp(LANES[1][2], 0.5);
        let along = (LANES[1][2] - LANES[1][1]).normalize();
        let side = along.perp();
        // Sylvarch summons the treant beside the line
        let thorne = hero_unit(g, 6);
        g.units[thorne].pos = c;
        g.units[thorne].mana = g.units[thorne].max_mana;
        g.inner.ex[thorne].ranks[2] = 1;
        g.cast_by(thorne, 2, c + side * 120.);
        for _ in 0..20 {
            g.step(1. / 30.);
        }
        for h in 0..10 {
            let i = hero_unit(g, h);
            // staggered so neighbours don't overlap on the diagonal
            g.units[i].pos =
                c + along * (h as f32 - 4.5) * 108. - side * if h % 2 == 0 { 20. } else { 95. };
            g.units[i].facing = vec2(0.25, 1.).normalize();
        }
        // Dawn creeps, the treant, then Dusk creeps, in one row beside the heroes
        let slot = |row: usize| c + along * (row as f32 - 5.) * 92. + side * 120.;
        let mut row = 0;
        for team in 0..2 {
            if team == 1 {
                if let Some(t) =
                    (24..g.units.len()).find(|&i| g.summon_owner(i).is_some() && g.units[i].hp > 0.)
                {
                    g.units[t].pos = slot(row);
                    g.units[t].facing = vec2(0., 1.);
                }
                row += 1;
            }
            for kind in [Kind::Melee, Kind::Ranged] {
                let picks: Vec<usize> = (24..g.units.len())
                    .filter(|&i| {
                        let u = &g.units[i];
                        u.team == team
                            && u.kind == kind
                            && u.hp > 0.
                            && g.inner.ex[i].owner.is_none()
                    })
                    .take(if kind == Kind::Melee { 3 } else { 2 })
                    .collect();
                for i in picks {
                    g.units[i].pos = slot(row);
                    g.units[i].facing = vec2(-0.25, 1.).normalize();
                    row += 1;
                }
            }
        }
        for e in g.inner.ex.iter_mut() {
            e.swing = None;
            e.casting = None;
        }
        g.update_sight();
        // pulled back a little so the whole line fits between the bars
        s.zoom = 1.36;
        s.zoom_goal = 1.36;
        s.cam = c + vec2(0., 30.);
        s.follow = false;
        s.frozen = true;
        // hover an enemy hero, select an enemy creep
        let enemy = (0..10).find(|&i| s.g.units[i].team == 1).unwrap();
        let foot = vec2(720., 450.) + (s.g.units[enemy].pos - s.cam) / s.zoom;
        self.mouse = Some(foot - vec2(0., 40.));
        s.selected = (24..s.g.units.len())
            .find(|&i| {
                s.g.units[i].team == 1
                    && s.g.units[i].hp > 0.
                    && s.g.units[i].pos.distance(c) < 700.
            })
            .map(|i| s.g.units[i].id);
        s
    }
}
