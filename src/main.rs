use eclipse_lanes::{contract, sim, vision};
use eclipse_lanes::{
    contract::*,
    sim::{SHOP, SPELLS},
};
use macroquad::prelude::*;
mod terrain;
mod art;
mod fx;
mod hud;
mod sound;
mod sprites;
mod ui;
use ui::{GOLD, *};
const MAP: Rect = Rect::new(16., 675., 209., 209.);
const STORE: Rect = Rect::new(986., 115., 438., 616.);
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
    zoom_goal: f32,
    previous: Option<Vec2>,
    edge_time: f32,
    warning: bool,
    shop: bool,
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
}
impl Match {
    fn new(hero: usize, practice: bool) -> Self {
        let mut g = Game::with_seed(hero, (get_time() * 1_000_000.) as u64);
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
        // Resolve clicks in the view the player actually saw before moving it.
        let target = if on_map {
            map_point
        } else {
            self.cam + (m - vec2(720., 450.)) * self.zoom
        };
        let recenter = left && Rect::new(607., 73., 226., 42.).contains(m) && !self.follow;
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
        if on_map && is_mouse_button_down(MouseButton::Left) {
            self.cam = map_point;
            self.follow = false;
        } else if is_mouse_button_down(MouseButton::Middle)
            || is_key_down(KeyCode::LeftShift) && is_mouse_button_down(MouseButton::Left)
        {
            self.cam -= delta * self.zoom;
            self.follow = false;
        } else if pan != Vec2::ZERO {
            self.cam += pan.normalize() * dt * 1080. * self.zoom;
            self.follow = false;
        }
        if is_key_down(KeyCode::Space) || recenter {
            self.follow = true;
            self.edge_time = 0.;
        }
        let wheel = mouse_wheel().1;
        self.zoom_goal = (self.zoom_goal - wheel.clamp(-1., 1.) * 0.05).clamp(0.82, 1.60);
        let old_zoom = self.zoom;
        self.zoom += (self.zoom_goal - self.zoom) * (1. - (-15. * dt).exp());
        if !self.follow && !on_map {
            self.cam += (m - vec2(720., 450.)) * (old_zoom - self.zoom);
        }
        let margin = vec2(570., 280.) * self.zoom;
        let max = Vec2::splat(SIZE) - margin + vec2(0., 48.) * self.zoom;
        if self.follow {
            let desired = (self.g.units[0].pos + vec2(0., 48.) * self.zoom).clamp(margin, max);
            if is_key_pressed(KeyCode::Space) || recenter || desired.distance(self.cam) > 1350. {
                self.cam = desired;
            } else {
                self.cam = self.cam.lerp(desired, 1. - (-9. * dt).exp());
            }
        }
        self.cam = self.cam.clamp(margin, max);
        let over = (self.shop && STORE.contains(m))
            || PAUSE.contains(m)
            || recenter
            || BAG.contains(m)
            || (!on_map && m.y > 774.);
        if self.shop {
            let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            let keys = [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
                KeyCode::Key6,
            ];
            for i in 0..SHOP.len() {
                let key = keys[i % sim::BASE_ITEMS];
                // number keys buy base items and (with Shift) upgrades; actives are clicked
                let pressed = sim::active_slot(i).is_none()
                    && is_key_pressed(key)
                    && shift == (i >= sim::BASE_ITEMS);
                if right && hud::row(i).contains(m) {
                    // right-click sells one for half its price
                    if self.g.sell(i) {
                        a.ui("buy");
                        self.toast(&format!("Sold {} for {} gold", SHOP[i].0, Game::sell_value(i)));
                    } else {
                        self.toast(if !self.g.can_shop(0) {
                            "Return to base to sell"
                        } else {
                            "Nothing to sell"
                        });
                    }
                } else if (left && hud::row(i).contains(m)) || pressed {
                    if self.g.buy(i) {
                        a.ui("buy");
                        self.toast(SHOP[i].0)
                    } else {
                        let need = self.g.price(0, i).0;
                        self.toast(&if !self.g.can_shop(0) {
                            "Return to base to shop    •    Press H to walk home".to_string()
                        } else if self.g.units[0].gold >= need {
                            "All six slots are full    •    Right-click an item to sell".to_string()
                        } else {
                            format!("Not enough gold    •    {need} needed")
                        });
                    }
                }
            }
        }
        if is_key_pressed(KeyCode::Y) && self.g.units[0].hp <= 0. {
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
            let click = left && hud::learn_badge(i).contains(m) && self.g.can_learn(0, i);
            if (ctrl && is_key_pressed(*key)) || click {
                let rank = self.g.rank(0, i);
                if self.g.learn(i) {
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
        // Z X C: active items (the Wayglass Shard steps toward the cursor)
        for (slot, key) in [KeyCode::Z, KeyCode::X, KeyCode::C].into_iter().enumerate() {
            if is_key_pressed(key) && !self.g.use_item(slot, target) {
                a.ui("error");
                let k = sim::ACTIVE_ITEMS[slot];
                self.toast(&if self.g.units[0].items[k] == 0 {
                    format!("No {}    •    Buy it at the shop", SHOP[k].0)
                } else if self.g.item_cooldown(0, slot) > 0. {
                    format!("{} is recharging", SHOP[k].0)
                } else {
                    format!("{} can't be used now", SHOP[k].0)
                });
            }
        }
        if !over {
            let attack = is_key_pressed(KeyCode::A);
            if right || (left && !on_map && !is_key_down(KeyCode::LeftShift)) || attack {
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
            if is_key_pressed(KeyCode::D) {
                self.g.hold();
            }
            for (i, key) in KEYS.iter().enumerate() {
                if is_key_pressed(*key) && !ctrl {
                    if !self.g.cast(i, target) {
                        a.ui("error");
                        let u = &self.g.units[0];
                        self.toast(if u.hp <= 0. {
                            "Respawning"
                        } else if i == 3 && u.level < 6 {
                            "Ultimate unlocks at level 6"
                        } else if self.g.rank(0, i) == 0 {
                            "Not learned yet    •    Ctrl + key to learn"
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
        a.react(&self.g, self.cam, 0);
        let near = |p: Vec2| (p.x - self.cam.x).abs() < 1300. && (p.y - self.cam.y).abs() < 950.;
        let mut news = None;
        for c in self.g.cues_since(self.cast_seen) {
            // fog of war: nothing Dawn didn't see happen
            if c.heard_by(0) != sim::Heard::Seen {
                continue;
            }
            match c.cue {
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
        self.ping -= dt;
        self.hit -= dt;
    }
    /// Darken the ground Dawn can't see (the sim's sight grid); enemies there aren't drawn.
    fn fog(&self) {
        let sight = &self.g.inner.sight;
        let c = vision::CELL;
        let half = vec2(1440., 900.) * self.zoom * 0.5 + Vec2::splat(c);
        let lo = ((self.cam - half) / c).floor().max(Vec2::ZERO);
        let hi = ((self.cam + half) / c).ceil().min(Vec2::splat(vision::N as f32));
        let (x0, x1) = (lo.x as usize, hi.x as usize);
        let shade = Color::new(0.02, 0.03, 0.07, 0.45);
        for j in lo.y as usize..hi.y as usize {
            // one rectangle per run of fogged cells
            let mut i = x0;
            while i < x1 {
                if sight.cell(0, i, j) {
                    i += 1;
                    continue;
                }
                let run = i;
                while i < x1 && !sight.cell(0, i, j) {
                    i += 1;
                }
                draw_rectangle(run as f32 * c, j as f32 * c, (i - run) as f32 * c, c, shade);
            }
        }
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
        let mut units: Vec<_> = g
            .units
            .iter()
            .enumerate()
            .filter(|&(i, u)| {
                // Dead units stay in the list while their sprite plays a death/rubble anim.
                (u.hp > 0. || sprites::has(&sprites::atlas_name(u)))
                    && (u.pos.x - self.cam.x).abs() < 1260.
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
                terrain::draw_prop(&props[next_prop], g.time);
                next_prop += 1;
            }
            let ex = &g.inner.ex[i];
            if v.hp <= 0. {
                sprites::unit(v, g.time, -1., 0.4, -1.);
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
            if v.team == 1 && v.pos.distance(mouse) < 44. {
                draw_circle_lines(v.pos.x, v.pos.y, 34., 3., TEAM[1]);
            }
            let cast = self.cast_at.get(i).map_or(-1., |&t| (g.time - t) / 0.55);
            let cast = if (0. ..1.).contains(&cast) { cast } else { -1. };
            if v.id == u.id && v.hp > 0. {
                draw_ellipse_lines(
                    v.pos.x,
                    v.pos.y + 1.,
                    46.,
                    19.,
                    0.,
                    2.,
                    GOLD.with_alpha(0.9),
                );
            }
            if g.summon_owner(i).is_some() {
                self.draw_summon(i);
            } else if !sprites::unit(v, g.time, g.attack_phase(i), g.attack_release(i), cast) {
                art::unit(v, g.time, v.id == u.id, g.attack_phase(i));
            }
            self.status_over(i);
        }
        for p in &props[next_prop..] {
            terrain::draw_prop(p, g.time);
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
                hud::spell_fx(e, g.time);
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
        for (idx, v) in units {
            if v.hp <= 0. {
                continue;
            }
            let (w, h, y) = match v.kind {
                Kind::Hero(_) => (76., 7., 138.),
                Kind::Tower => (88., 8., 143.),
                Kind::Core => (110., 9., 130.),
                _ => (40., 5., 66.),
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
                let name = if let Some(word) = self.status_word(idx) {
                    word.into()
                } else if idx == 0 {
                    format!("YOU  {}", v.level)
                } else {
                    format!("{}  {}", HEROES[i], v.level)
                };
                ui.mid(&name, v.pos.x + 1., p.y - 4., 16., BLACK);
                ui.mid(&name, v.pos.x, p.y - 5., 16., LIGHT);
            }
        }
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
    }
}
#[macroquad::main(config)]
async fn main() {
    let mut ui = Ui::new();
    // One presented frame with a loading card, then decode every unit atlas so no texture
    // is created mid-match.
    clear_background(Color::from_hex(0x0a1720));
    set_camera(&view_camera(Rect::new(0., 0., 1440., 900.)));
    ui.mid("Entering the Vale…", 720., 450., 34., LIGHT);
    next_frame().await;
    sprites::preload();
    let a = sound::Audio::new().await;
    a.set_scene(sound::Scene::Menu);
    let mut hero = 0usize;
    let mut practice = true;
    let mut game: Option<Match> = None;
    let screen = view_camera(Rect::new(0., 0., 1440., 900.));
    let smoke = std::env::var_os("ECLIPSE_SMOKE").is_some();
    if smoke {
        // ECLIPSE_SMOKE_HERO picks the player's hero for the smoke screenshots.
        if let Some(h) = std::env::var("ECLIPSE_SMOKE_HERO").ok().and_then(|v| v.parse().ok()) {
            hero = h;
        }
    }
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
            a.toggle_mute();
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
                    2 => {
                        game = Some(Match::new(hero, practice));
                        a.match_start();
                    }
                    3 => {
                        game = None;
                        a.set_scene(sound::Scene::Menu);
                    }
                    _ => {}
                }
            } else if is_key_down(KeyCode::Tab) {
                s.scores(&ui);
            }
        } else {
            if is_key_pressed(KeyCode::Escape) {
                break;
            }
            if ui.menu(&mut hero, get_time() as f32, &mut practice) || (smoke && frame == 4) {
                game = Some(Match::new(hero, practice));
                a.match_start();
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
                // ECLIPSE_SMOKE_STEPS picks the moment of the lane screenshot (30 steps = 1 s).
                let steps = std::env::var("ECLIPSE_SMOKE_STEPS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1200);
                for _ in 0..steps {
                    s.g.step(1. / 30.);
                }
                s.cam = s.g.units[0].pos;
            }
            if frame == 14 {
                let s = game.as_mut().unwrap();
                s.g = Game::new(0);
                s.g.inner.practice = true;
                let tower = sim::tower_pos(1, 1, 0);
                s.g.units[0].pos = tower + vec2(-320., 320.);
                s.cam = s.g.units[0].pos;
                s.g.step(0.1);
            }
            if frame == 20 {
                let s = game.as_mut().unwrap();
                assert!(s.g.structure_lock().is_some());
                for _ in 0..400 {
                    s.g.step(1. / 30.);
                    if s.g.units[0].hp <= 0. {
                        break;
                    }
                }
                assert!(!s.g.inner.hits.is_empty());
                assert!(s.g.units[0].hp <= 0.);
                s.paused = false;
            }
            if frame == 26 {
                let s = game.as_mut().unwrap();
                s.g.inner.autopilot = true;
                s.g.inner.practice = false;
                // matches run 12 to 25 minutes; allow up to 30
                for _ in 0..54000 {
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
