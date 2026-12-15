use eclipse_lanes::{contract, sim, vision};
use eclipse_lanes::{
    contract::*,
    sim::{SHOP, SPELLS},
};
use macroquad::prelude::*;
mod art;
mod fx;
mod hud;
mod keyart;
mod smoke;
mod sound;
mod sprites;
mod terrain;
mod ui;
use hud::Layer;
use ui::{GOLD, *};
const MAP: Rect = Rect::new(16., 675., 209., 209.);
const FOLLOW: Rect = Rect::new(607., 73., 226., 42.);
const BAG: Rect = Rect::new(1180., 776., 236., 46.);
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
    zoom_goal: f32,
    previous: Option<Vec2>,
    edge_time: f32,
    warning: bool,
    shop: bool,
    selected: Option<usize>,
    paused: bool,
    mark: Vec2,
    ping: f32,
    msg: String,
    until: f32,
    acc: f32,
    hit: f32,
    /// Sim time of each unit's latest spell cast (for the cast animation).
    cast_at: Vec<f32>,
    cast_seen: u64,
    /// Recent basic-attack impacts: (time, where, direction of the blow, melee).
    sparks: Vec<(f32, Vec2, Vec2, bool)>,
    /// A Watchlight's slot key pressed: aiming it (a left click plants it).
    ward_aim: bool,
    /// T or a Lodestar Scroll's slot key pressed: aiming a teleport (a left click on
    /// the field or the minimap reads it toward the allied tower nearest the click).
    tp_aim: bool,
    /// Tab is down: the scores, or with the shop open the goal modifier (Tab + click on
    /// a completed item makes it the quick-buy goal; a click with Tab never trades).
    tab: bool,
    /// F1 is down: the camera stays on the hero (and the Follow button is hidden).
    hero_key: bool,
    /// Smoke captures: hold the sim still.
    frozen: bool,
    /// Seconds since a core fell (the closing shot plays before the report).
    ending: f32,
    /// Client-side presentation state: kill feed, popups, flashes (`hud::Juice`).
    juice: hud::Juice,
    /// The HUD buttons' flashes, presses and hover lifts (`hud::Feedback`).
    fx: hud::Feedback,
}
impl Match {
    fn new(hero: usize, practice: bool) -> Self {
        Self::with_seed(hero, practice, (get_time() * 1_000_000.) as u64)
    }
    fn with_seed(hero: usize, practice: bool, seed: u64) -> Self {
        let mut g = Game::with_seed(hero, seed);
        g.inner.practice = practice;
        Self {
            g,
            hero,
            cam: vec2(705., 2920.),
            follow: true,
            zoom: 1.12,
            zoom_goal: 1.12,
            previous: None,
            edge_time: 0.,
            warning: false,
            shop: false,
            selected: None,
            paused: false,
            mark: Vec2::ZERO,
            ping: 0.,
            msg: String::new(),
            until: 0.,
            acc: 0.,
            hit: 0.,
            cast_at: Vec::new(),
            cast_seen: 0,
            sparks: Vec::new(),
            ward_aim: false,
            tp_aim: false,
            tab: false,
            hero_key: false,
            frozen: false,
            ending: 0.,
            juice: hud::Juice::default(),
            fx: hud::Feedback::default(),
        }
    }
    /// T or a Lodestar Scroll's slot key: aim a teleport, or say why not.
    fn begin_tp(&mut self, sound: impl Fn(&'static str)) {
        if self.g.units[0].hp <= 0. {
            return;
        }
        let ex = &self.g.inner.ex[0];
        if ex.channel > 0. && ex.channel_slot == sim::TP_SLOT {
            self.toast("Teleporting    •    Any order breaks it");
            return;
        }
        if self.g.tp_ready(0) {
            self.ward_aim = false;
            self.tp_aim = true;
            return;
        }
        sound("error");
        let cd = sim::active_slot(sim::LODESTAR).map_or(0., |slot| self.g.item_cooldown(0, slot));
        self.toast(&if self.g.units[0].items[sim::LODESTAR] == 0 {
            "No Lodestar Scroll    •    Buy one at the shop".to_string()
        } else if cd > 0. {
            format!("Lodestar Scroll is recharging    •    {:.0} s", cd.ceil())
        } else {
            "Can't teleport now    •    Stunned or silenced".to_string()
        });
    }
    fn toast(&mut self, s: &str) {
        self.msg = s.to_string();
        self.until = self.g.time + 2.;
    }
    fn camera(&self) -> Camera2D {
        let dim = vec2(1440., 900.) * self.zoom;
        let cam = self.cam + self.juice.offset(self.clock());
        view_camera(Rect::new(
            cam.x - dim.x / 2.,
            cam.y - dim.y / 2.,
            dim.x,
            dim.y,
        ))
    }
    fn pointer_target(&self, layer: Layer, m: Vec2) -> Vec2 {
        if layer == Layer::Minimap {
            (m - MAP.point()) * SIZE / MAP.w
        } else {
            self.cam + (m - vec2(720., 450.)) * self.zoom
        }
    }
    fn tick(&mut self, dt: f32, ui: &Ui, a: &sound::Audio) {
        if self.g.winner.is_some() {
            self.closing(dt);
            return;
        }
        let m = ui.mouse;
        let left = is_mouse_button_pressed(MouseButton::Left);
        let right = is_mouse_button_pressed(MouseButton::Right);
        if is_key_pressed(KeyCode::B) {
            self.shop = !self.shop;
            if self.shop {
                a.ui("ui_shop_open");
            }
        }
        // Tab shows the scores, except in the shop, where Tab + click sets the goal
        self.tab = is_key_down(KeyCode::Tab);
        let scores = self.tab && !self.shop;
        let layer = self.pointer_layer(m, scores);
        let on_map = layer == Layer::Minimap;
        let target = self.pointer_target(layer, m);
        let recenter = layer == Layer::Hud && left && FOLLOW.contains(m) && !self.follow;
        let attack = is_key_pressed(KeyCode::A);
        let drag = is_key_down(KeyCode::LeftShift);
        // T: aim a Lodestar Scroll; a left click on the field or the minimap reads it
        // toward the allied tower (or fountain) nearest the click. A Watchlight is aimed
        // from its slot key (1 to 6) and planted with a left click on the field. A right
        // click or Esc cancels either.
        if is_key_pressed(KeyCode::T) && !scores {
            self.begin_tp(|name| a.ui(name));
        }
        let aiming = self.ward_aim || self.tp_aim;
        if self.tp_aim {
            if right || is_key_pressed(KeyCode::Escape) || self.g.units[0].hp <= 0. {
                self.tp_aim = false;
            } else if left && (layer == Layer::World || layer == Layer::Minimap) {
                self.tp_aim = false;
                if !self.g.teleport(target) {
                    a.ui("error");
                    self.toast("Can't teleport there    •    Pick a farther tower or the fountain");
                }
            }
        }
        if self.ward_aim {
            if right || is_key_pressed(KeyCode::Escape) || self.g.units[0].hp <= 0. {
                self.ward_aim = false;
            } else if left && layer == Layer::World {
                self.ward_aim = false;
                if !self.g.plant(target) {
                    a.ui("error");
                    self.toast("Can't plant there");
                }
            }
        }
        // Alt + left click on the field or the minimap: ping the spot for the team (its
        // bots answer the call); Alt alone shows the attack range
        let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
        let ping = alt && left && !aiming && (layer == Layer::World || on_map);
        if ping && self.g.ping(target).is_none() {
            a.ui("error");
            self.toast("Too many pings    •    Wait a moment");
        }
        if !aiming
            && (right
                || (left && !ping && !(drag && layer == Layer::World))
                || (attack && layer == Layer::World))
        {
            self.pointer_press(
                layer,
                m,
                right,
                |name| a.ui(name),
                |s, pick, point| {
                    let attack = attack && layer == Layer::World;
                    if s.issue_order(pick, point, attack) && s.g.units[0].hp > 0. {
                        let enemy = pick.is_some_and(|i| s.g.units[i].team != 0);
                        a.hero_order(attack || enemy);
                    }
                    s.ping = 0.46;
                },
            );
        }
        let delta = self.previous.replace(m).map_or(Vec2::ZERO, |prev| m - prev);
        let axis = |k| if is_key_down(k) { 1. } else { 0. };
        let mut pan = vec2(
            axis(KeyCode::Right) - axis(KeyCode::Left),
            axis(KeyCode::Down) - axis(KeyCode::Up),
        );
        let edge = |v: f32, max: f32| {
            if v < 14. {
                -1.
            } else if v > max - 14. {
                1.
            } else {
                0.
            }
        };
        let border = vec2(edge(m.x, 1440.), edge(m.y, 900.));
        if !self.shop
            && !on_map
            && border != Vec2::ZERO
            && m.x > 0.
            && m.x < 1440.
            && m.y > 0.
            && m.y < 900.
        {
            self.edge_time += dt;
            if self.edge_time > 0.12 {
                pan += border;
            }
        } else {
            self.edge_time = 0.;
        }
        // F1: a tap centres the camera on the hero, held it follows the hero (and the
        // camera can't be panned away) until let go
        self.hero_key = is_key_down(KeyCode::F1);
        let hero_key = self.hero_key;
        if hero_key {
            // F1 held: no minimap jump, drag or pan moves the camera off the hero
        } else if on_map && is_mouse_button_down(MouseButton::Left) && !aiming && !alt {
            self.cam = target;
            self.follow = false;
        } else if !scores
            && (is_mouse_button_down(MouseButton::Middle)
                || drag && layer == Layer::World && is_mouse_button_down(MouseButton::Left))
        {
            self.cam -= delta * self.zoom;
            self.follow = false;
        } else if pan != Vec2::ZERO {
            self.cam += pan.normalize() * dt * 1080. * self.zoom;
            self.follow = false;
        }
        if recenter {
            self.follow = true;
            self.edge_time = 0.;
        }
        let wheel = mouse_wheel().1;
        self.zoom_goal = (self.zoom_goal - wheel.clamp(-1., 1.) * 0.05).clamp(0.82, 1.60);
        let old_zoom = self.zoom;
        self.zoom += (self.zoom_goal - self.zoom) * (1. - (-15. * dt).exp());
        if !(self.follow || hero_key) && !on_map {
            self.cam += (m - vec2(720., 450.)) * (old_zoom - self.zoom);
        }
        let margin = vec2(570., 280.) * self.zoom;
        let max = Vec2::splat(SIZE) - margin + vec2(0., 48.) * self.zoom;
        if self.follow || hero_key {
            let desired = (self.g.units[0].pos + vec2(0., 48.) * self.zoom).clamp(margin, max);
            if is_key_pressed(KeyCode::F1) || recenter || desired.distance(self.cam) > 1350. {
                self.cam = desired;
            } else {
                self.cam = self.cam.lerp(desired, 1. - (-9. * dt).exp());
            }
        }
        self.cam = self.cam.clamp(margin, max);
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        // N: quick-buy the goal's next part (T is the Lodestar Scroll); C / Shift+C: the courier
        if is_key_pressed(KeyCode::N) && !scores {
            self.quick_buy(|name| a.ui(name));
        }
        if is_key_pressed(KeyCode::C) && !scores {
            self.courier(shift, |name| a.ui(name));
        }
        if is_key_pressed(KeyCode::Y) && self.g.units[0].hp <= 0. && !self.g.ember_reviving(0) {
            if self.g.buyback() {
                a.ui("buy");
                self.toast("Bought back");
            } else if self.g.buyback_cooldown(0) > 0. {
                self.toast("Buyback is cooling down");
            } else {
                self.toast(&format!("Buyback needs {} gold", self.g.buyback_cost(0)));
            }
        }
        // Ctrl + Q W E R (or a click on a "+" badge) spends a skill point.
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        for (i, key) in KEYS.iter().enumerate() {
            let click = layer == Layer::Hud
                && left
                && hud::learn_badge(i).contains(m)
                && self.g.can_learn(0, i);
            if (ctrl && is_key_pressed(*key)) || click {
                let rank = self.g.rank(0, i);
                if self.g.learn(i) {
                    self.fx.learned(i);
                    a.ui("ui_click");
                    self.toast(&format!(
                        "{}    •    Rank {}",
                        SPELLS[self.hero][i].0,
                        rank + 1
                    ));
                } else if self.g.skill_points(0) == 0 {
                    self.toast("No skill points    •    Level up to earn one");
                } else if rank >= sim::MAX_RANK[i] {
                    self.toast("Already at max rank");
                } else {
                    let need = Game::rank_level(i, rank);
                    self.toast(&format!("Rank {} needs level {need}", rank + 1));
                }
            }
        }
        if is_key_pressed(KeyCode::H) {
            self.g.walk_home();
            self.toast("Returning to base");
        }
        // L: the hero's taunt line (T is the Lodestar Scroll)
        if is_key_pressed(KeyCode::L) && self.g.units[0].hp > 0. {
            a.hero_taunt();
        }
        // V: drink a Deep Pearl (Tharvok's second drop): full health over five seconds
        if is_key_pressed(KeyCode::V) && self.g.inner.ex[0].pearls > 0 && self.g.units[0].hp > 0. {
            if self.g.use_pearl() {
                self.toast("Deep Pearl    •    A blow breaks the heal");
            } else {
                a.ui("error");
                self.toast("The Deep Pearl isn't ready");
            }
        }
        // 1 to 6: use the item in that inventory slot (the Wayglass Shard steps
        // toward the cursor, the Hushfall Scepter silences the hero nearest it)
        let slot_keys = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
        ];
        for (s, key) in slot_keys.into_iter().enumerate() {
            if !is_key_pressed(key) || ctrl {
                continue;
            }
            let item = self.g.item_slots(0)[s];
            // a Watchlight's slot key aims it (a left click plants it); a Lodestar
            // Scroll's aims a teleport, as T does
            if item == Some(sim::WATCHLIGHT) {
                if self.g.units[0].hp > 0. && !self.g.items_disabled(0) {
                    self.tp_aim = false;
                    self.ward_aim = true;
                } else if self.g.items_disabled(0) {
                    a.ui("error");
                    self.toast("Watchlight can't be planted now    •    Items are disabled");
                }
                continue;
            }
            if item == Some(sim::LODESTAR) {
                self.begin_tp(|name| a.ui(name));
                continue;
            }
            if self.g.use_slot(s, target) {
                if let Some(slot) = item.and_then(sim::active_slot) {
                    self.fx.press_item(slot);
                }
                continue;
            }
            if let Some(slot) = item.and_then(sim::active_slot) {
                self.fx.fail_item(slot);
            }
            a.ui("error");
            self.toast(&match item {
                None => format!("Slot {} is empty", s + 1),
                Some(k) => match sim::active_slot(k) {
                    None => format!("{} has no use", SHOP[k].0),
                    Some(slot) if self.g.item_cooldown(0, slot) > 0. => {
                        format!("{} is recharging", SHOP[k].0)
                    }
                    Some(_) => format!("{} can't be used now", SHOP[k].0),
                },
            });
        }
        if is_key_pressed(KeyCode::S) {
            self.g.stop();
        }
        if is_key_pressed(KeyCode::D) {
            self.g.hold();
        }
        if layer == Layer::World {
            for (i, key) in KEYS.iter().enumerate() {
                if is_key_pressed(*key) && !ctrl {
                    if self.g.cast(i, target) {
                        self.fx.press(i);
                    } else {
                        self.fx.fail(i);
                        a.ui("error");
                        let u = &self.g.units[0];
                        self.toast(if u.hp <= 0. {
                            "Respawning"
                        } else if i == 3 && u.level < 6 {
                            "Ultimate unlocks at level 6"
                        } else if self.g.rank(0, i) == 0 {
                            "Not learned yet    •    Ctrl + key to learn"
                        } else if u.cd[i] > 0. {
                            a.hero_refused(sound::Line::NotReady);
                            "On cooldown"
                        } else if u.mana < SPELLS[self.hero][i].2 {
                            a.hero_refused(sound::Line::NoMana);
                            "Need more mana"
                        } else {
                            "No valid target in reach"
                        });
                    }
                }
            }
        }
        let warning = self.g.structure_lock().is_some() && self.g.units[0].hp > 0.;
        if warning && !self.warning {
            a.ui("alarm");
        }
        self.warning = warning;
        self.acc += dt * if self.g.inner.practice { 0.82 } else { 1. };
        while self.acc >= 1. / 30. && self.g.winner.is_none() {
            let old = &self.g.units[0];
            let alive = old.hp > 0.;
            let kills = old.kills;
            let level = old.level;
            self.g.step(1. / 30.);
            self.acc -= 1. / 30.;
            let u = &self.g.units[0];
            if self.g.winner.is_some() {
            } else if !alive && u.hp > 0. {
                self.follow = true;
            } else if u.kills > kills {
                self.toast("Enemy hero slain");
            } else if u.level > level {
                self.toast(&format!("Level {} reached", u.level));
            }
        }
        let purchased = self.g.take_auto_purchases();
        if !purchased.is_empty() {
            a.ui("buy");
            let names = purchased
                .iter()
                .map(|&k| sim::SHOP[k].0)
                .collect::<Vec<_>>()
                .join(", ");
            self.toast(&format!("Auto-buy: {names}"));
        }
        a.react(&self.g, self.cam, 0);
        let near = |p: Vec2| (p.x - self.cam.x).abs() < 1300. && (p.y - self.cam.y).abs() < 950.;
        let mut news = None;
        for c in self.g.cues_since(self.cast_seen) {
            // fog of war: nothing Dawn didn't see happen
            if c.heard_by(0) != sim::Heard::Seen {
                continue;
            }
            match c.cue {
                sim::Cue::TargetLost { src: 0 } => {
                    news = Some("Target lost    •    Moving to the last visible destination")
                }
                sim::Cue::ShrineRise { spot } => {
                    news = Some(if spot == 0 {
                        "The Gloamwell rises in the north river"
                    } else {
                        "The Gloamwell rises in the south river"
                    })
                }
                sim::Cue::ShrineClaim { team } => {
                    news = Some(if team == 0 {
                        "Dawn claims the Gloamwell    •    Its Favor is yours"
                    } else {
                        "Dusk claims the Gloamwell"
                    })
                }
                sim::Cue::Cast { src, .. } => {
                    if self.cast_at.len() <= src {
                        self.cast_at.resize(src + 1, f32::MIN);
                    }
                    self.cast_at[src] = c.time;
                }
                sim::Cue::AttackHit { src, tgt } if near(c.pos) => {
                    let (a, b) = (self.g.units[src].pos, self.g.units[tgt].pos);
                    let melee = sim::attack_profile(self.g.units[src].kind).2 <= 0.;
                    self.sparks
                        .push((c.time, c.pos, (b - a).normalize_or(Vec2::X), melee));
                }
                _ => {}
            }
        }
        if let Some(n) = news {
            self.toast(n);
        }
        let now = self.g.time;
        self.sparks.retain(|s| now - s.0 < 0.3);
        self.cast_seen = self.g.inner.cue_seq;
        self.juice.update(&self.g, self.cam);
        self.fx.update(dt, &self.g, ui.mouse);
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
            // the inner ring burns enemy heroes
            let burn = sim::FOUNTAIN_BURN_RADIUS;
            draw_circle(p.x, p.y, burn, TEAM[team].with_alpha(0.06));
            draw_circle_lines(p.x, p.y, burn, 4., TEAM[team].with_alpha(0.7));
        }
        // the side and hidden shops: their reach, faintly, and a stall under its awning
        for (site, p) in sim::SHOP_SITES {
            let c = hud::shop_colour(site);
            draw_circle(p.x, p.y, sim::SITE_RADIUS, c.with_alpha(0.03));
            draw_circle_lines(p.x, p.y, sim::SITE_RADIUS, 2., c.with_alpha(0.3));
            draw_rectangle(
                p.x - 40.,
                p.y - 12.,
                80.,
                34.,
                Color::new(0.43, 0.31, 0.2, 1.),
            );
            draw_triangle(
                vec2(p.x - 52., p.y - 10.),
                vec2(p.x + 52., p.y - 10.),
                vec2(p.x, p.y - 48.),
                c,
            );
        }
        // the Gloamwell: its claim ring while it stands, faintly just before it rises
        let sh = &g.inner.shrine;
        if sh.active || sh.next - g.time < 12. {
            let p = g.shrine_target();
            let a = if sh.active { 0.85 } else { 0.35 };
            let (r, c) = (sim::SHRINE_RADIUS, hud::SHRINE_C);
            draw_circle(p.x, p.y, r, c.with_alpha(0.08 * a));
            draw_circle_lines(p.x, p.y, r, 5., c.with_alpha(a));
        }
        self.spell_ground();
        let mouse = self.cam + (ui.mouse - vec2(720., 450.)) * self.zoom;
        let u = &g.units[0];
        if is_key_down(KeyCode::LeftAlt) && u.hp > 0. {
            draw_circle_lines(u.pos.x, u.pos.y, u.range, 2., LIGHT.with_alpha(0.55));
        }
        // teleports under way that Dawn sees: a ring at each landing, tightening as the
        // channel runs out
        for (i, at, left) in g.teleports(0) {
            let c = if g.units[i].team == 0 {
                hud::WARD_C
            } else {
                Color::new(1., 0.45, 0.4, 1.)
            };
            let k = (left / sim::TP_CHANNEL).clamp(0., 1.);
            draw_circle_lines(at.x, at.y, 70. + 60. * k, 3., c.with_alpha(0.85));
            draw_circle(at.x, at.y, 8., c.with_alpha(0.6));
        }
        // Dawn's pings (Alt + click, or a bot calling its team): rings that widen and
        // fade over the ping's life, in the colour of its call
        for p in g.pings(0) {
            let k = ((g.time - p.time) / sim::PING_LIFE).clamp(0., 1.);
            let c = hud::ping_colour(p.kind);
            let wave = (k * 3.).fract();
            let (x, y) = (p.pos.x, p.pos.y);
            draw_circle_lines(
                x,
                y,
                36. + 120. * wave,
                4.,
                c.with_alpha((1. - wave) * (1. - 0.5 * k)),
            );
            draw_circle(x, y, 12., c.with_alpha(0.85 * (1. - k)));
        }
        if self.tp_aim {
            // where the hero would land: beside the allied tower nearest the cursor, or
            // at the fountain
            let (_, to) = g.tp_target(0, mouse);
            let near = to.distance(u.pos) < sim::TP_MIN;
            let c = if near {
                SOFT.with_alpha(0.6)
            } else {
                Color::new(0.61, 0.8, 1., 1.)
            };
            draw_circle(to.x, to.y, 90., c.with_alpha(0.12));
            draw_circle_lines(to.x, to.y, 90., 3., c);
            draw_line(mouse.x, mouse.y, to.x, to.y, 1.5, c.with_alpha(0.5));
        }
        if self.ward_aim {
            // the planting range, and where the Watchlight would stand (walks there if
            // the cursor is beyond it)
            let c = hud::WARD_C;
            draw_circle(u.pos.x, u.pos.y, sim::WARD_RANGE, c.with_alpha(0.05));
            draw_circle_lines(u.pos.x, u.pos.y, sim::WARD_RANGE, 3., c.with_alpha(0.75));
            let near = mouse.distance(u.pos) <= sim::WARD_RANGE;
            draw_circle_lines(
                mouse.x,
                mouse.y,
                30.,
                2.5,
                if near { c } else { SOFT.with_alpha(0.6) },
            );
            draw_circle(
                mouse.x,
                mouse.y,
                5.,
                if near { c } else { SOFT.with_alpha(0.6) },
            );
        }
        let plates = self.plates();
        let hover = self.pick(&plates, ui.mouse);
        let mut units: Vec<_> = g
            .units
            .iter()
            .enumerate()
            .filter(|&(i, u)| {
                // Dead units stay in the list while their sprite plays a death/rubble anim.
                (u.pos.x - self.cam.x).abs() < 1260.
                    && (u.pos.y - self.cam.y).abs() < 900.
                    // invisible enemies are not drawn at all
                    && !g.hidden(i, 0)
            })
            .collect();
        units.sort_unstable_by(|a, b| a.1.pos.y.total_cmp(&b.1.pos.y));
        // Scenery props share the painter's order with units so heroes pass behind trees.
        let dim = vec2(1440., 900.) * self.zoom;
        let props = terrain::props_in_view(Rect::new(
            self.cam.x - dim.x / 2.,
            self.cam.y - dim.y / 2.,
            dim.x,
            dim.y,
        ));
        let mut next_prop = 0;
        for &(i, v) in &units {
            while next_prop < props.len() && props[next_prop].y <= v.pos.y {
                sprites::scenery(&props[next_prop], g, &units);
                next_prop += 1;
            }
            let ex = &g.inner.ex[i];
            if v.hp <= 0. {
                sprites::unit(g, i, self.clock(), None, self.look(i, None));
                continue;
            }
            self.status_under(i);
            if v.team == 1 && matches!(v.kind, Kind::Tower | Kind::Core) {
                let range = v.range + sim::radius(v.kind) * 0.5 + sim::radius(u.kind);
                let lock = g.structure_lock() == Some(i);
                if v.pos.distance(u.pos) < range + 450. || v.pos.distance(mouse) < 100. {
                    draw_circle(
                        v.pos.x,
                        v.pos.y,
                        range,
                        TEAM[1].with_alpha(if lock { 0.105 } else { 0.035 }),
                    );
                    draw_circle_lines(
                        v.pos.x,
                        v.pos.y,
                        range,
                        4.,
                        TEAM[1].with_alpha(if lock { 1. } else { 0.6 }),
                    );
                }
                if lock && u.hp > 0. {
                    let from = v.pos - vec2(0., 90.);
                    let to = u.pos - vec2(0., 28.);
                    draw_line(from.x, from.y, to.x, to.y, 3., TEAM[1]);
                    let point = from.lerp(to, (1. - ex.atk_cd / 0.65).clamp(0., 1.));
                    draw_circle(point.x, point.y, 10., ORANGE);
                    draw_circle(point.x, point.y, 5., WHITE);
                }
            }
            if !sprites::unit(
                g,
                i,
                self.clock(),
                self.cast_at.get(i).copied(),
                self.look(i, hover),
            ) {
                art::unit(v, g.time, v.id == u.id, g.attack_phase(i));
            }
            self.status_over(i);
        }
        for p in &props[next_prop..] {
            sprites::scenery(p, g, &units);
        }
        for p in g
            .inner
            .projectiles
            .iter()
            .filter(|p| g.shows_projectile(0, p))
        {
            fx::projectile(p, g.time);
        }
        self.spell_missiles();
        for &(t0, at, dir, melee) in &self.sparks {
            fx::impact(at, dir, melee, (g.time - t0) / 0.3);
        }
        for e in &g.effects {
            // Basic attacks are drawn as projectiles and impact sparks; nothing
            // Dawn didn't see go off is drawn (fog of war).
            if (e.kind == 0 && e.radius <= 0.) || !e.seen[0] {
                continue;
            }
            if e.kind >= 7 {
                hud::spell_fx(e, g.time, 0);
                continue;
            }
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
        self.fog();
        self.ground_relics(ui, mouse);
        if u.hp > 0. {
            for hit in g
                .inner
                .hits
                .iter()
                .rev()
                .take_while(|h| g.time - h.time < 0.78)
                .take(5)
            {
                let age = g.time - hit.time;
                let normal = (hit.origin - u.pos).normalize_or_zero();
                let p = u.pos + normal * 65. - vec2(0., 55. + age * 100.);
                if hit.amount >= 12. {
                    let n = format!("-{:.0}", hit.amount);
                    ui.mid(&n, p.x + 1., p.y + 2., 25., BLACK);
                    ui.mid(&n, p.x, p.y, 25., Color::from_hex(0xff9986));
                }
            }
        }
        if self.ping > 0. {
            draw_circle_lines(self.mark.x, self.mark.y, 8. + self.ping * 50., 3., GOLD);
        }
        self.world_fx(ui);
        self.draw_plates(ui, &plates, hover);
    }
}
#[macroquad::main(config)]
async fn main() {
    let mut ui = Ui::new();
    // One presented frame with a loading card, then decode every unit atlas and the key
    // art so no texture is created mid-match.
    clear_background(Color::from_hex(0x0a1720));
    set_camera(&view_camera(Rect::new(0., 0., 1440., 900.)));
    if let Some(t) = keyart::loading() {
        let screen = Rect::new(0., 0., 1440., 900.);
        keyart::cover(&t, screen, vec2(0.5, 0.4), WHITE);
        keyart::shade(
            Rect::new(0., 610., 1440., 290.),
            Color::new(0.01, 0.015, 0.025, 1.),
            0.,
            0.9,
        );
        ui.mid("Entering the Vale…", 720., 846., 34., LIGHT);
    } else {
        ui.mid("Entering the Vale…", 720., 450., 34., LIGHT);
    }
    next_frame().await;
    sprites::preload();
    hud::preload();
    ui.art = keyart::KeyArt::load();
    let a = sound::Audio::new().await;
    a.enter_menu();
    let mut hero = 0usize;
    let mut practice = true;
    let mut game: Option<Match> = None;
    let screen = view_camera(Rect::new(0., 0., 1440., 900.));
    let mut smoke = smoke::Smoke::from_env();
    if let Some(h) = smoke.as_ref().and_then(|s| s.hero) {
        hero = h;
    }
    let mut fullscreen = false;
    loop {
        if let Some(sm) = smoke.as_mut() {
            sm.frame_start();
        }
        let dt = get_frame_time().min(0.15);
        ui.mouse = vec2(
            mouse_position().0 * 1440. / screen_width(),
            mouse_position().1 * 900. / screen_height(),
        );
        if let Some(m) = smoke.as_ref().and_then(|s| s.mouse) {
            ui.mouse = m;
        }
        clear_background(Color::from_hex(0x0a1720));
        set_camera(&screen);
        if is_key_pressed(KeyCode::F) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::M) {
            a.toggle_mute();
        }
        if let Some(s) = game.as_mut() {
            if is_key_pressed(KeyCode::Escape)
                || (!s.paused
                    && !s.finished()
                    && !is_key_down(KeyCode::Tab)
                    && is_mouse_button_pressed(MouseButton::Left)
                    && PAUSE.contains(ui.mouse))
            {
                if is_key_pressed(KeyCode::Escape) && (s.ward_aim || s.tp_aim) {
                    s.ward_aim = false;
                    s.tp_aim = false;
                } else if s.shop {
                    s.shop = false;
                } else {
                    s.paused = !s.paused;
                }
            }
            if !s.paused && !s.frozen && !s.finished() {
                s.tick(dt, &ui, &a);
            }
            s.world(&ui);
            set_camera(&screen);
            s.hud(&ui, &a);
            if s.paused || s.finished() {
                match s.overlay(&ui) {
                    1 => s.paused = false,
                    2 => {
                        game = Some(Match::new(hero, practice));
                        if a.voice_pending(hero) {
                            loading_card(&ui, &screen).await;
                        }
                        a.match_start(hero).await;
                    }
                    3 => {
                        game = None;
                        a.enter_menu();
                    }
                    _ => {}
                }
            } else if is_key_down(KeyCode::Tab) && !s.shop {
                s.scores(&ui);
            }
        } else {
            if is_key_pressed(KeyCode::Escape) {
                break;
            }
            if ui.menu(&mut hero, get_time() as f32, &mut practice) {
                game = Some(Match::new(hero, practice));
                if a.voice_pending(hero) {
                    loading_card(&ui, &screen).await;
                }
                a.match_start(hero).await;
            }
        }
        a.update();
        if let Some(sm) = smoke.as_mut() {
            if sm.after_frame(&mut game, &ui, hero) {
                break;
            }
        }
        next_frame().await;
    }
}

/// One frame of the loading card, shown while the player's hero voice decodes: the
/// menu's key art (already decoded), darkened, with the start-up card's caption.
async fn loading_card(ui: &Ui, screen: &Camera2D) {
    clear_background(Color::from_hex(0x0a1720));
    set_camera(screen);
    if let Some(t) = ui.art.menu.as_ref() {
        keyart::cover(
            t,
            Rect::new(0., 0., 1440., 900.),
            vec2(0.5, 0.4),
            Color::new(0.45, 0.45, 0.5, 1.),
        );
        ui.mid("Preparing the Vale…", 720., 846., 34., LIGHT);
    } else {
        ui.mid("Preparing the Vale…", 720., 450., 34., LIGHT);
    }
    next_frame().await;
}

#[test]
fn tab_in_the_shop_only_sets_goals_and_its_scoreboard_blocks_the_minimap() {
    let mut s = Match::with_seed(0, false, 7);
    // auto-buy would spend on the goal set below; this test is about what the clicks do
    s.g.set_auto_buy(false);
    s.shop = true; // B is open. Both buying and selling the boots must be possible.
    let boots = sim::SWIFT_BOOTS;
    let at = hud::row(boots).center();
    let price = SHOP[boots].2;
    s.g.units[0].gold = 2 * price;
    s.g.units[0].items[boots] = 1;
    let wallet = |s: &Match| (s.g.units[0].gold, s.g.units[0].items);
    let initial = wallet(&s);
    let mut orders = Vec::new();
    let mut press = |s: &mut Match, m, tab, right| {
        s.tab = tab;
        s.pointer_press(
            s.pointer_layer(m, tab),
            m,
            right,
            |_| {},
            |s, pick, point| {
                orders.push((pick, point));
                s.issue_order(pick, point, false);
            },
        );
    };
    // with the shop open Tab is the goal modifier: a click with it never buys or sells
    for right in [false, true] {
        press(&mut s, at, true, right);
        assert_eq!(wallet(&s), initial);
    }
    // Same row with Tab released is live in both directions.
    press(&mut s, at, false, false);
    assert_eq!((s.g.units[0].gold, s.g.units[0].items[boots]), (price, 2));
    press(&mut s, at, false, true);
    assert_eq!(s.g.units[0].items, initial.1);
    assert_eq!(s.g.units[0].gold, price + Game::sell_value(boots));
    // right-click, or Tab + left click, on a completed item toggles the quick-buy goal
    let greaves = sim::GALEBORNE_GREAVES;
    press(&mut s, hud::row(greaves).center(), false, true);
    assert_eq!(s.g.purse(0).goal, Some(greaves));
    press(&mut s, hud::row(greaves).center(), true, false);
    assert_eq!(s.g.purse(0).goal, None);
    press(&mut s, hud::row(greaves).center(), true, false);
    assert_eq!(s.g.purse(0).goal, Some(greaves));
    assert_eq!(s.g.units[0].gold, price + Game::sell_value(boots));

    // shop closed: Tab shows the scoreboard, which swallows a minimap click
    s.shop = false;
    let map = MAP.center();
    press(&mut s, map, true, true);
    press(&mut s, map, false, false);
    press(&mut s, map, false, true);
    assert_eq!(orders, [(None, Vec2::splat(SIZE * 0.5))]);
    assert!(matches!(s.g.inner.ex[0].order, sim::Order::Move(_)));
}

#[test]
fn active_item_feedback_covers_every_active_and_uses_inventory_keys() {
    let mut m = Match::with_seed(0, false, 11);
    assert_eq!(sim::active_slot(sim::LODESTAR), Some(15));
    for &k in &sim::ACTIVE_ITEMS {
        let slot = sim::active_slot(k).unwrap();
        m.fx.press_item(slot);
        m.fx.fail_item(slot);
        m.g.units[0].items[k] = 1;
        m.fx.update(0.1, &m.g, Vec2::ZERO);
    }
    for (slot, &k) in [
        sim::HASTEWEAVE_BOOTS,
        sim::SUNSTRIDE_SABATONS,
        sim::GALEBORNE_GREAVES,
    ]
    .iter()
    .enumerate()
    {
        assert!(sim::active_slot(k).is_some());
        assert_eq!(hud::item_key(k, slot), ["1", "2", "3"][slot]);
    }
    assert_eq!(hud::item_key(sim::LODESTAR, 5), "T");
    assert_eq!(hud::item_key(sim::WATCHLIGHT, 3), "4");
}

#[test]
fn ground_clicks_never_make_a_second_pick_at_the_destination() {
    let mut m = Match::with_seed(0, false, 13);
    let p = m.g.units[0].pos + vec2(200., 0.);
    m.g.units[5].pos = p;
    m.g.update_sight();
    assert!(m.issue_order(None, p, false));
    assert!(matches!(m.g.inner.ex[0].order, sim::Order::Move(at) if at == p));

    m.pointer_press(
        Layer::Minimap,
        MAP.center(),
        true,
        |_| {},
        |s, pick, point| {
            assert_eq!(pick, None);
            s.issue_order(pick, point, false);
        },
    );
    assert!(matches!(m.g.inner.ex[0].order, sim::Order::Move(_)));
}
