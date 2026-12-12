use eclipse_lanes::{contract, sim};
use eclipse_lanes::{
    contract::*,
    sim::{SHOP, SPELLS},
};
use macroquad::prelude::*;
mod art;
mod hud;
mod sound;
mod ui;
use ui::{GOLD, *};
const MAP: Rect = Rect::new(16., 675., 209., 209.);
const STORE: Rect = Rect::new(986., 115., 438., 554.);
const BAG: Rect = Rect::new(1188., 796., 235., 80.);
const PAUSE: Rect = Rect::new(1300., 15., 123., 45.);
const KEYS: [KeyCode; 4] = [KeyCode::Q, KeyCode::W, KeyCode::E, KeyCode::R];
// Macroquad flips the Y scale internally for window cameras. Positive zoom
// keeps the origin at the top left, matching mouse and minimap coordinates.
fn view_camera(r: Rect) -> Camera2D {
    Camera2D {
        target: r.center(),
        zoom: vec2(2. / r.w, 2. / r.h),
        ..Default::default()
    }
}

#[test]
fn window_camera_matches_pointer_coordinates() {
    use macroquad::camera::Camera;
    for rect in [
        Rect::new(0., 0., 1440., 900.),
        Rect::new(480., 640., 1080., 675.),
    ] {
        let matrix = view_camera(rect).matrix();
        for (x, y) in [(0., 0.), (1., 1.), (0.2, 0.8)] {
            let world = rect.point() + rect.size() * vec2(x, y);
            let clip = matrix.transform_point3(world.extend(0.));
            assert!((clip.x - (2. * x - 1.)).abs() < 0.0001);
            assert!((clip.y - (1. - 2. * y)).abs() < 0.0001);
        }
    }
}

fn config() -> Conf {
    Conf {
        window_title: "Eclipse • The Sundered Vale".into(),
        window_width: 1220,
        window_height: 762,
        high_dpi: false,
        sample_count: 1,
        ..Default::default()
    }
}
struct Match {
    g: Game,
    hero: usize,
    cam: Vec2,
    follow: bool,
    zoom: f32,
    shop: bool,
    paused: bool,
    mark: Vec2,
    ping: f32,
    msg: String,
    until: f32,
    acc: f32,
    hit: f32,
}
impl Match {
    fn new(hero: usize) -> Self {
        Self {
            g: Game::with_seed(hero, (get_time() * 1_000_000.) as u64),
            hero,
            cam: BASES[0],
            follow: true,
            zoom: 1.,
            shop: false,
            paused: false,
            mark: Vec2::ZERO,
            ping: 0.,
            msg: String::new(),
            until: 0.,
            acc: 0.,
            hit: 0.,
        }
    }
    fn toast(&mut self, s: &str) {
        self.msg = s.to_string();
        self.until = self.g.time + 2.;
    }
    fn camera(&self) -> Camera2D {
        let dim = vec2(1440., 900.) * self.zoom;
        view_camera(Rect::new(
            self.cam.x - dim.x / 2.,
            self.cam.y - dim.y / 2.,
            dim.x,
            dim.y,
        ))
    }
    fn tick(&mut self, dt: f32, ui: &Ui, a: &sound::Audio) {
        let m = ui.mouse;
        let left = is_mouse_button_pressed(MouseButton::Left);
        let right = is_mouse_button_pressed(MouseButton::Right);
        if is_key_pressed(KeyCode::B) {
            self.shop = !self.shop;
        }
        if left && BAG.contains(m) {
            self.shop = !self.shop;
        }
        let on_map = MAP.contains(m);
        let map_point = (m - MAP.point()) * SIZE / MAP.w;
        if on_map && is_mouse_button_down(MouseButton::Left) {
            self.cam = map_point;
            self.follow = false;
        }
        let axis = |k| if is_key_down(k) { 1. } else { 0. };
        let pan = vec2(
            axis(KeyCode::Right) - axis(KeyCode::Left),
            axis(KeyCode::Down) - axis(KeyCode::Up),
        );
        if pan != Vec2::ZERO {
            self.cam += pan * dt * 850.;
            self.follow = false;
        }
        let recenter = left && Rect::new(607., 73., 226., 42.).contains(m) && !self.follow;
        if is_key_down(KeyCode::Space) || recenter {
            self.follow = true;
        }
        self.zoom = (self.zoom - mouse_wheel().1.clamp(-1., 1.) * 0.025).clamp(0.72, 1.18);
        if self.follow {
            self.cam = self.g.units[0].pos + vec2(0., 48.);
        }
        let margin = vec2(610., 300.) * self.zoom;
        self.cam = self.cam.clamp(
            margin,
            Vec2::splat(SIZE) - margin - vec2(0., -65.) * self.zoom,
        );
        let target = if on_map {
            map_point
        } else {
            self.cam + (m - vec2(720., 450.)) * self.zoom
        };
        let over = (self.shop && STORE.contains(m))
            || PAUSE.contains(m)
            || recenter
            || BAG.contains(m)
            || (!on_map && m.y > 774.);
        if self.shop {
            for i in 0..6 {
                if (left && hud::row(i).contains(m))
                    || is_key_pressed(
                        [
                            KeyCode::Key1,
                            KeyCode::Key2,
                            KeyCode::Key3,
                            KeyCode::Key4,
                            KeyCode::Key5,
                            KeyCode::Key6,
                        ][i],
                    )
                {
                    if self.g.buy(i) {
                        a.cue(3);
                        self.toast(SHOP[i].0)
                    } else {
                        self.toast(if !self.g.can_shop(0) {
                            "Return to base to shop    •    Press H to walk home"
                        } else if self.g.units[0].items.iter().sum::<usize>() >= sim::MAX_ITEMS {
                            "All six slots are full"
                        } else {
                            "Not enough gold"
                        });
                    }
                }
            }
        }
        if is_key_pressed(KeyCode::H) {
            self.g.order(sim::fountain(0), false);
            self.toast("Returning to base");
        }
        if !over {
            let attack = is_key_pressed(KeyCode::A);
            if right || (left && !on_map) || attack {
                let blocked = self.g.units.iter().enumerate().any(|(i, v)| {
                    v.team == 1
                        && v.hp > 0.
                        && self.g.invulnerable(i)
                        && v.pos.distance(target) < sim::radius(v.kind) + 35.
                });
                if blocked {
                    self.toast("Protected    •    Break the preceding tower first");
                } else {
                    self.g
                        .order(target.clamp(Vec2::ZERO, Vec2::splat(SIZE)), attack);
                }
                self.mark = target;
                self.ping = 0.46;
            }
            if is_key_pressed(KeyCode::S) {
                self.g.stop();
            }
            for (i, key) in KEYS.iter().enumerate() {
                if is_key_pressed(*key) {
                    if self.g.cast(i, target) {
                        a.cue(2);
                    } else {
                        let u = &self.g.units[0];
                        self.toast(if u.hp <= 0. {
                            "Respawning"
                        } else if i == 3 && u.level < 6 {
                            "Ultimate unlocks at level 6"
                        } else if u.cd[i] > 0. {
                            "On cooldown"
                        } else if u.mana < SPELLS[self.hero][i].2 {
                            "Need more mana"
                        } else {
                            "No valid target in reach"
                        });
                    }
                }
            }
        }
        self.acc += dt;
        while self.acc >= 1. / 30. && self.g.winner.is_none() {
            let old = &self.g.units[0];
            let alive = old.hp > 0.;
            let kills = old.kills;
            let level = old.level;
            self.g.step(1. / 30.);
            self.acc -= 1. / 30.;
            let u = &self.g.units[0];
            if self.g.winner.is_some() {
                a.cue(if self.g.winner == Some(0) { 5 } else { 4 });
            } else if alive && u.hp <= 0. {
                a.cue(4);
            } else if !alive && u.hp > 0. {
                self.follow = true;
                a.cue(3);
            } else if u.kills > kills {
                a.cue(5);
                self.toast("Enemy champion slain");
            } else if u.level > level {
                a.cue(3);
                self.toast(&format!("Level {} reached", u.level));
            } else if self.hit <= 0.
                && self.g.effects.iter().any(|e| {
                    e.kind == 0 && e.life >= e.duration - 0.04 && e.from.distance(u.pos) < 250.
                })
            {
                a.cue(1);
                self.hit = 0.18;
            }
        }
        self.ping -= dt;
        self.hit -= dt;
    }
    fn world(&self, ui: &Ui) {
        set_camera(&self.camera());
        let g = &self.g;
        art::terrain(g.time, self.cam);
        for team in 0..2 {
            let p = sim::fountain(team);
            draw_circle_lines(
                p.x,
                p.y,
                sim::FOUNTAIN_RADIUS,
                3.,
                TEAM[team].with_alpha(0.45),
            );
            draw_circle(p.x, p.y, sim::FOUNTAIN_RADIUS, TEAM[team].with_alpha(0.045));
        }
        let mouse = self.cam + (ui.mouse - vec2(720., 450.)) * self.zoom;
        let u = &g.units[0];
        if is_key_down(KeyCode::LeftAlt) && u.hp > 0. {
            draw_circle_lines(u.pos.x, u.pos.y, u.range, 2., LIGHT.with_alpha(0.55));
        }
        let mut units: Vec<_> = g
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| {
                u.hp > 0.
                    && (u.pos.x - self.cam.x).abs() < 950.
                    && (u.pos.y - self.cam.y).abs() < 650.
            })
            .collect();
        units.sort_unstable_by(|a, b| a.1.pos.y.total_cmp(&b.1.pos.y));
        for &(i, v) in &units {
            let ex = &g.inner.ex[i];
            if ex.shield > 0. || ex.haste > 0. || ex.slow > 0. {
                let c = if ex.shield > 0. {
                    SKYBLUE
                } else if ex.slow > 0. {
                    VIOLET
                } else {
                    GOLD
                };
                draw_circle_lines(v.pos.x, v.pos.y - 20., 39., 3., c);
            }
            if v.team == 1 && v.kind == Kind::Tower && v.pos.distance(u.pos) < v.range + 180. {
                draw_circle_lines(
                    v.pos.x,
                    v.pos.y,
                    v.range + sim::radius(v.kind) + 28.,
                    3.,
                    TEAM[1].with_alpha(0.55),
                );
            }
            if v.team == 1 && v.pos.distance(mouse) < 44. {
                draw_circle_lines(v.pos.x, v.pos.y, 34., 3., TEAM[1]);
            }
            art::unit(v, g.time, v.id == u.id);
        }
        for e in &g.effects {
            let t = (1. - e.life / e.duration).clamp(0., 1.);
            let p = e.from.lerp(e.to, t);
            let c = match e.kind {
                0 => TEAM[e.team],
                5 => LIME,
                6 => GOLD,
                _ => [GOLD, SKYBLUE, VIOLET, ORANGE][(e.kind - 1) % 4],
            };
            let col = c.with_alpha(1. - t);
            if e.kind <= 4 {
                let q = e.from.lerp(e.to, (t - 0.34).max(0.));
                draw_line(q.x, q.y, p.x, p.y, if e.kind == 0 { 3. } else { 8. }, col);
                draw_circle(p.x, p.y, 5., LIGHT);
            }
            if e.radius > 0. {
                let r = e.radius * (0.45 + t * 0.55);
                draw_circle(e.to.x, e.to.y, r, c.with_alpha(0.16 * (1. - t)));
                draw_circle_lines(e.to.x, e.to.y, r, 4., col);
                for j in 0..10 {
                    diamond(
                        e.to + Vec2::from_angle(j as f32 * 0.628 + t) * r,
                        5. * (1. - t),
                        col,
                    );
                }
            }
        }
        for (idx, v) in units {
            let (w, h, y) = match v.kind {
                Kind::Hero(_) => (76., 7., 86.),
                Kind::Tower => (88., 8., 143.),
                Kind::Core => (110., 9., 130.),
                _ => (35., 4., 50.),
            };
            let p = v.pos - vec2(w / 2., y);
            bar(
                Rect::new(p.x, p.y, w, h),
                v.hp / v.max_hp,
                if v.id == u.id { GOLD } else { TEAM[v.team] },
            );
            if g.invulnerable(idx) {
                diamond(p - vec2(10., -4.), 6., GOLD);
            }
            if let Kind::Hero(i) = v.kind {
                let name = if g.inner.ex[idx].stun > 0. {
                    "STUN".into()
                } else if idx == 0 {
                    format!("YOU  {}", v.level)
                } else {
                    format!("{}  {}", HEROES[i], v.level)
                };
                ui.mid(&name, v.pos.x + 1., p.y - 4., 16., BLACK);
                ui.mid(&name, v.pos.x, p.y - 5., 16., LIGHT);
            }
        }
        if self.ping > 0. {
            draw_circle_lines(self.mark.x, self.mark.y, 8. + self.ping * 50., 3., GOLD);
        }
    }
}
#[macroquad::main(config)]
async fn main() {
    let mut ui = Ui::new();
    let mut a = sound::Audio::new().await;
    let mut hero = 0usize;
    let mut game: Option<Match> = None;
    let screen = view_camera(Rect::new(0., 0., 1440., 900.));
    let smoke = std::env::var_os("ECLIPSE_SMOKE").is_some();
    let mut frame = 0;
    let mut fullscreen = false;
    loop {
        let dt = get_frame_time().min(0.15);
        ui.mouse = vec2(
            mouse_position().0 * 1440. / screen_width(),
            mouse_position().1 * 900. / screen_height(),
        );
        clear_background(Color::from_hex(0x0a1720));
        set_camera(&screen);
        if is_key_pressed(KeyCode::F) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::M) {
            a.muted = !a.muted;
        }
        if let Some(s) = game.as_mut() {
            if is_key_pressed(KeyCode::Escape)
                || (is_mouse_button_pressed(MouseButton::Left) && PAUSE.contains(ui.mouse))
            {
                if s.shop {
                    s.shop = false;
                } else {
                    s.paused = !s.paused;
                }
            }
            if !s.paused && s.g.winner.is_none() {
                s.tick(dt, &ui, &a);
            }
            s.world(&ui);
            set_camera(&screen);
            s.hud(&ui, &a);
            if s.paused || s.g.winner.is_some() {
                match s.overlay(&ui) {
                    1 => s.paused = false,
                    2 => game = Some(Match::new(hero)),
                    3 => game = None,
                    _ => {}
                }
            } else if is_key_down(KeyCode::Tab) {
                s.scores(&ui);
            }
        } else {
            if is_key_pressed(KeyCode::Escape) {
                break;
            }
            if ui.menu(&mut hero, get_time() as f32) || (smoke && frame == 4) {
                game = Some(Match::new(hero));
                a.cue(0);
            }
        }
        if smoke {
            if [3, 8, 14, 20, 26, 30].contains(&frame) {
                let path = std::env::temp_dir().join(format!("vale-{frame}.png"));
                get_screen_data().export_png(path.to_str().unwrap());
            }
            if frame == 8 {
                let s = game.as_mut().unwrap();
                s.g.inner.autopilot = true;
                for _ in 0..570 {
                    s.g.step(1. / 30.);
                }
            }
            if frame == 14 {
                game.as_mut().unwrap().shop = true;
            }
            if frame == 20 {
                let s = game.as_mut().unwrap();
                s.shop = false;
                s.paused = true;
            }
            if frame == 26 {
                let s = game.as_mut().unwrap();
                s.paused = false;
                for _ in 0..36000 {
                    if s.g.winner.is_some() {
                        break;
                    }
                    s.g.step(1. / 30.);
                }
                assert!(s.g.winner.is_some());
            }
            if frame == 30 {
                break;
            }
            frame += 1;
        }
        next_frame().await;
    }
}
