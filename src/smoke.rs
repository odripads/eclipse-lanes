//! `ECLIPSE_SMOKE=1`: a scripted pass through the client's screens that saves one
//! capture per scene to `$TMPDIR/vale-NN-<scene>.png`, then quits. On macOS run it
//! through `scripts/smoke-2d-mac.sh`, whose build never shows or activates a window.
//!
//! `ECLIPSE_SMOKE_HERO` (0-9) picks the player's hero; `ECLIPSE_SMOKE_STEPS` the sim
//! steps (30 a second) before the lane capture.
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
}

/// Scenes in order; each one sets up the match and names its capture.
const SCENES: &[&str] = &[
    "menu", "base", "shop", "lane", "lineup", "tower", "recap", "teamfight", "scores",
    "core-falls", "victory",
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
        (near.len() >= 5 && dusk >= 2 && near.len() - dusk >= 2).then(|| {
            near.iter().map(|&j| g.units[j].pos).sum::<Vec2>() / near.len() as f32
        })
    })
}

impl Smoke {
    pub fn from_env() -> Option<Self> {
        std::env::var_os("ECLIPSE_SMOKE")?;
        Some(Self {
            frame: 0,
            hero: env("ECLIPSE_SMOKE_HERO").filter(|&h: &usize| h < 10),
            mouse: None,
            scene: 0,
            capture_at: 3,
        })
    }

    /// Called after the frame is drawn: save the capture if one is due, then set up
    /// the next scene. Returns true when the run is over.
    pub fn after_frame(&mut self, game: &mut Option<Match>, ui: &Ui, hero: usize) -> bool {
        let frame = self.frame;
        self.frame += 1;
        if frame != self.capture_at {
            return false;
        }
        let name = SCENES[self.scene];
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
        self.capture_at = self.frame + SETTLE;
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
                s.g.units[0].items[0] = 1;
                s.g.units[0].items[3] = 1;
                s.g.units[0].items[5] = 1;
                s.shop = true;
                self.mouse = Some(hud::row(8).center());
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
            "lineup" => *game = Some(self.lineup(fresh(5))),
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
                run(&mut s.g, 30 * 60 * 14, |g| g.time > 300. && fight(g).is_some());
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

    /// Every hero, both teams' creeps, Thorne's treant and the towers' scale, on
    /// the middle lane with the trees around them.
    fn lineup(&mut self, mut s: Match) -> Match {
        let g = &mut s.g;
        // first waves out on every lane
        run(g, 30 * 12, |g| g.units.len() > 40);
        let c = LANES[1][1].lerp(LANES[1][2], 0.5);
        let along = (LANES[1][2] - LANES[1][1]).normalize();
        let side = along.perp();
        // Thorne summons the treant beside the line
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
            g.units[i].pos = c + along * (h as f32 - 4.5) * 112. - side * if h % 2 == 0 { 20. } else { 95. };
            g.units[i].facing = vec2(0.25, 1.).normalize();
        }
        // Dawn creeps, the treant, then Dusk creeps, in one row beside the heroes
        let slot = |row: usize| c + along * (row as f32 - 5.) * 92. + side * 120.;
        let mut row = 0;
        for team in 0..2 {
            if team == 1 {
                if let Some(t) = (24..g.units.len()).find(|&i| g.summon_owner(i).is_some() && g.units[i].hp > 0.) {
                    g.units[t].pos = slot(row);
                    g.units[t].facing = vec2(0., 1.);
                }
                row += 1;
            }
            for kind in [Kind::Melee, Kind::Ranged] {
                let picks: Vec<usize> = (24..g.units.len())
                    .filter(|&i| {
                        let u = &g.units[i];
                        u.team == team && u.kind == kind && u.hp > 0. && g.inner.ex[i].owner.is_none()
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
        s.cam = c + vec2(0., 40.);
        s.follow = false;
        s.frozen = true;
        // hover an enemy hero, select an enemy creep
        let enemy = (0..10).find(|&i| s.g.units[i].team == 1).unwrap();
        let foot = vec2(720., 450.) + (s.g.units[enemy].pos - s.cam) / s.zoom;
        self.mouse = Some(foot - vec2(0., 40.));
        s.selected = (24..s.g.units.len())
            .find(|&i| s.g.units[i].team == 1 && s.g.units[i].hp > 0. && s.g.units[i].pos.distance(c) < 700.)
            .map(|i| s.g.units[i].id);
        s
    }
}
