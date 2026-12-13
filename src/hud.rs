use super::*;
/// Shop row `i` (`sim::SHOP` order: six base items, then six upgrades).
/// The Gloamwell's colour (river shrine, its Favor).
pub const SHRINE_C: Color = Color::new(0.59, 0.93, 0.84, 1.);
pub fn row(i: usize) -> Rect {
    Rect::new(1000., 195. + i as f32 * 32., 410., 30.)
}
/// Ability box for slot `i` (Q W E R).
pub fn ability(i: usize) -> Rect {
    Rect::new(596. + 141. * i as f32, 789., 132., 86.)
}
/// "+" learn badge on the top right of ability box `i`; clicking it spends a point.
pub fn learn_badge(i: usize) -> Rect {
    let r = ability(i);
    Rect::new(r.right() - 30., r.y - 14., 26., 26.)
}
fn clock(t: f32) -> String {
    format!("{:02}:{:02}", t as i32 / 60, t as i32 % 60)
}
fn rune(p: Vec2, i: usize, c: Color) {
    let at = |j: f32, r: f32| p + Vec2::from_angle(j) * r;
    for j in 0..(i + 3) {
        let a = j as f32 * std::f32::consts::TAU / (i + 3) as f32 - 1.571;
        let v = at(a, 18.);
        draw_triangle(at(a - 0.8, 6.), v, at(a + 0.8, 6.), c);
        diamond(v, 2.5, c);
    }
    diamond(p, 5., INK);
    diamond(p, 2., LIGHT);
}
impl Match {
    fn minimap(&self) {
        panel(MAP, Color::from_hex(0x132d30), GOLD);
        let map = |p: Vec2| MAP.point() + p * MAP.w / SIZE;
        draw_line(
            MAP.x,
            MAP.y,
            MAP.right(),
            MAP.bottom(),
            9.,
            Color::from_hex(0x235368),
        );
        for l in LANES {
            for pair in l.windows(2) {
                let (a, b) = (map(pair[0]), map(pair[1]));
                draw_line(a.x, a.y, b.x, b.y, 5., Color::from_hex(0x58605a));
            }
        }
        for (_, u) in self
            .g
            .units
            .iter()
            .enumerate()
            .rev()
            .filter(|(i, u)| u.hp > 0. && !self.g.hidden(*i, 0))
        {
            let p = map(u.pos);
            let c = TEAM[u.team];
            match u.kind {
                Kind::Hero(_) => {
                    draw_circle(p.x, p.y, 5., INK);
                    draw_circle(p.x, p.y, 4., c);
                }
                Kind::Core => diamond(p, 8., c),
                Kind::Tower => draw_rectangle(p.x - 3., p.y - 3., 6., 6., c),
                _ => draw_circle(p.x, p.y, 1.6, c),
            }
        }
        // the Gloamwell: a gem while it stands, a ring in the seconds before it rises
        let sh = &self.g.inner.shrine;
        if sh.active || sh.next - self.g.time < 12. {
            let p = map(self.g.shrine_target());
            if sh.active {
                diamond(p, 7., INK);
                diamond(p, 5.5, SHRINE_C);
            } else {
                draw_circle_lines(p.x, p.y, 6., 1.5, SHRINE_C.with_alpha(0.6));
            }
        }
        let me = &self.g.units[0];
        if me.hp > 0. {
            diamond(map(me.pos), 6., GOLD);
        }
        let d = vec2(1440., 900.) * self.zoom / 2.;
        let p = map(self.cam - d).max(MAP.point());
        let end = map(self.cam + d).min(MAP.point() + MAP.size());
        draw_rectangle_lines(
            p.x,
            p.y,
            end.x - p.x,
            end.y - p.y,
            2.,
            LIGHT.with_alpha(0.8),
        );
    }
    pub fn hud(&self, ui: &Ui, a: &sound::Audio) {
        let g = &self.g;
        let u = &g.units[0];
        let m = ui.mouse;
        self.minimap();
        if !self.shop {
            for (i, (_, message)) in g
                .inner
                .events
                .iter()
                .rev()
                .take_while(|(t, _)| g.time - t < 6.)
                .take(3)
                .enumerate()
            {
                let y = 78. + i as f32 * 34.;
                panel(Rect::new(1040., y, 382., 31.), INK, SOFT.with_alpha(0.3));
                ui.fit(message, 1231., y + 22., 17., LIGHT, 370.);
            }
        }
        panel(Rect::new(562., 0., 316., 62.), INK, GOLD);
        ui.mid(&g.score[0].to_string(), 610., 41., 30., TEAM[0]);
        ui.mid(&clock(g.time), 720., 40., 24., LIGHT);
        ui.mid(&g.score[1].to_string(), 830., 41., 30., TEAM[1]);
        ui.button(PAUSE, "Esc   II", false);
        panel(Rect::new(15., 15., 275., 45.), INK, SOFT.with_alpha(0.4));
        ui.mid(
            &format!(
                "{} / {}    •    {} / {} CS    •    Tab",
                u.kills, u.deaths, u.cs, g.inner.ex[0].denies
            ),
            152.,
            45.,
            19.,
            LIGHT,
        );
        if g.inner.practice {
            ui.text("Practice", 307., 44., 19., GOLD);
        }
        if a.muted() {
            ui.text("Muted   [M]", 25., 86., 19., LIGHT);
        }
        if !self.follow {
            ui.button(
                Rect::new(607., 73., 226., 42.),
                "Space   Follow hero",
                false,
            );
        }
        panel(Rect::new(242., 779., 926., 106.), INK, GOLD);
        bar(
            Rect::new(350., 877., 223., 4.),
            g.xp(0) / Game::xp_needed(u.level),
            GOLD,
        );
        portrait(self.hero, vec2(296., 832.), 0.88);
        self.status_chips(ui);
        ui.text(
            &format!("{}   •   Lv {}", HEROES[self.hero], u.level),
            349.,
            809.,
            21.,
            LIGHT,
        );
        for (i, (v, max, c)) in [
            (u.hp, u.max_hp, Color::from_hex(0x278f74)),
            (u.mana, u.max_mana, Color::from_hex(0x3769af)),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 818. + i as f32 * 28.;
            bar(Rect::new(350., y, 223., 23.), v / max.max(1.), c);
            ui.mid(
                &format!("{:.0} / {:.0}", v.max(0.), max),
                461.,
                y + 18.,
                17.,
                WHITE,
            );
        }
        let points = g.skill_points(0);
        if points > 0 {
            panel(Rect::new(690., 742., 370., 29.), INK, GOLD.with_alpha(0.5));
            ui.mid(
                &format!(
                    "{points} skill point{}    •    Ctrl + Q W E R or click +",
                    if points > 1 { "s" } else { "" }
                ),
                875.,
                763.,
                17.,
                GOLD,
            );
        }
        for (i, (name, desc, cost, cd)) in SPELLS[self.hero].iter().enumerate() {
            let r = ability(i);
            let rank = g.rank(0, i);
            let learnable = g.can_learn(0, i);
            let ready = u.cd[i] <= 0. && rank > 0 && u.mana >= *cost;
            let c = if ready { ACC[self.hero] } else { SOFT };
            panel(r, Color::from_hex(0x182838), c.with_alpha(0.6));
            ui.text(["Q", "W", "E", "R"][i], r.x + 9., 813., 18., c);
            ui.text(&format!("{cost:.0}"), r.x + 94., 813., 15., SKYBLUE);
            let x = r.center().x;
            if rank == 0 {
                let need = Game::rank_level(i, 0);
                let label = if learnable {
                    "Learn".to_string()
                } else if u.level < need {
                    format!("Lv {need}")
                } else {
                    "Not learned".to_string()
                };
                ui.mid(&label, x, 836., 18., if learnable { GOLD } else { SOFT });
            } else if u.cd[i] > 0. {
                ui.mid(&format!("{:.1}", u.cd[i]), x, 833., 23., LIGHT);
            } else {
                rune(vec2(x, 819.), i, c);
            }
            ui.fit(name, x, 863., 18., c, 120.);
            // rank pips under the box
            let max = sim::MAX_RANK[i];
            for k in 0..max {
                let px = x + (k as f32 - (max as f32 - 1.) / 2.) * 19.;
                let pip = Rect::new(px - 7., 877., 14., 5.);
                if k < rank {
                    draw_rectangle(pip.x, pip.y, pip.w, pip.h, ACC[self.hero]);
                } else {
                    draw_rectangle(pip.x, pip.y, pip.w, pip.h, INK);
                    draw_rectangle_lines(pip.x, pip.y, pip.w, pip.h, 1., SOFT.with_alpha(0.7));
                }
            }
            if learnable {
                let b = learn_badge(i);
                let pulse = 0.75 + 0.25 * (g.time * 5.).sin();
                panel(b, GOLD.with_alpha(pulse), LIGHT);
                ui.mid("+", b.center().x, b.y + 21., 26., INK);
            }
            if r.contains(m) {
                panel(Rect::new(403., 671., 745., 94.), INK, GOLD);
                ui.mid(
                    &format!(
                        "{name}    /    Rank {rank} of {max}    /    {cost:.0} mana    /    {cd:.1}s cooldown"
                    ),
                    775.,
                    705.,
                    21.,
                    GOLD,
                );
                ui.fit(desc, 775., 742., 20., LIGHT, 720.);
            }
        }
        panel(BAG, INK, GOLD);
        ui.mid(&format!("{} gold", u.gold), 1305., 828., 24., GOLD);
        // active items (Z X C) and the Gloamwell's Favor, just above the bag
        let actives: Vec<String> = (0..3)
            .map(|s| {
                let key = ["Z", "X", "C"][s];
                if u.items[sim::ACTIVE_ITEMS[s]] == 0 {
                    format!("{key} –")
                } else if g.item_cooldown(0, s) > 0. {
                    format!("{key} {:.0}s", g.item_cooldown(0, s).ceil())
                } else {
                    format!("{key} ready")
                }
            })
            .collect();
        let favor = g.inner.shrine.favor[u.team];
        let line = if favor > 0. {
            format!("{}    Favor {:.0}s", actives.join("   "), favor.ceil())
        } else {
            actives.join("   ")
        };
        let col = if favor > 0. { SHRINE_C } else { SOFT };
        ui.mid(&line, 1305., 786., 15., col);
        ui.mid(
            if self.shop {
                "Close   [B]"
            } else {
                "Shop   [B]"
            },
            1305.,
            859.,
            19.,
            LIGHT,
        );
        if self.shop {
            panel(STORE, INK, GOLD);
            ui.title("Armory", 1205., 161., 31., GOLD);
            ui.mid(
                if g.can_shop(0) {
                    "1 – 6 buy  •  Shift: upgrades  •  Z X C use actives"
                } else {
                    "Near base only    /    H to walk home"
                },
                1205.,
                184.,
                16.,
                SOFT,
            );
            for (i, (name, desc, _)) in SHOP.iter().enumerate() {
                let r = row(i);
                let cost = g.price(0, i).0;
                let col = if u.gold >= cost { GOLD } else { SOFT };
                let hot = r.contains(m);
                panel(
                    r,
                    if hot { Color::from_hex(0x253a48) } else { INK },
                    col.with_alpha(0.6),
                );
                let key = if let Some(slot) = sim::active_slot(i) {
                    ["Z", "X", "C"][slot].to_string()
                } else if i < sim::BASE_ITEMS {
                    format!("{}", i + 1)
                } else {
                    format!("Shift {}", i + 1 - sim::BASE_ITEMS)
                };
                let held = if u.items[i] > 0 {
                    format!("   ×{}", u.items[i])
                } else {
                    String::new()
                };
                ui.text(&format!("{key}   {name}{held}"), 1012., r.y + 21., 17., LIGHT);
                ui.mid(&format!("{cost} g"), 1372., r.y + 21., 16., col);
                if hot {
                    // full description (an upgrade's names its recipe) under the rows
                    panel(Rect::new(1000., 684., 410., 40.), INK, GOLD);
                    ui.fit(desc, 1205., 710., 15., LIGHT, 396.);
                }
            }
        }
        let fountain = u.pos.distance(sim::fountain(1)) <= sim::FOUNTAIN_BURN_RADIUS;
        let lock = g.structure_lock();
        if u.hp <= 0. {
            let hits = &g.inner.hits;
            let mut sources: Vec<(&str, f32)> = vec![];
            for hit in hits {
                if let Some(entry) = sources.iter_mut().find(|e| e.0 == hit.source) {
                    entry.1 += hit.amount;
                } else {
                    sources.push((hit.source, hit.amount));
                }
            }
            sources.sort_by(|a, b| b.1.total_cmp(&a.1));
            let last = hits.last().map_or("Unknown", |h| h.source);
            let h = 153. + sources.len().min(4) as f32 * 29.;
            panel(Rect::new(464., 220., 512., h), INK, GOLD);
            // buyback offer under the recap
            let cost = g.buyback_cost(0);
            let wait = g.buyback_cooldown(0);
            let ready = g.can_buyback(0);
            panel(
                Rect::new(544., 232. + h, 352., 36.),
                INK,
                if ready { GOLD } else { SOFT },
            );
            ui.mid(
                &if wait > 0. {
                    format!("Buyback ready in {:.0}s", wait.ceil())
                } else if ready {
                    format!("Buy back now   [Y]   {cost} gold")
                } else {
                    format!("Buyback costs {cost} gold")
                },
                720.,
                256. + h,
                17.,
                if ready { GOLD } else { SOFT },
            );
            ui.mid(
                &format!("Respawning in {:.0}s", u.respawn.ceil()),
                720.,
                260.,
                29.,
                GOLD,
            );
            ui.mid(
                &format!("Final hit: {last}    •    Last 8 seconds"),
                720.,
                293.,
                18.,
                LIGHT,
            );
            for (i, (name, dmg)) in sources.iter().take(4).enumerate() {
                let y = 329. + i as f32 * 29.;
                ui.text(name, 490., y, 18., LIGHT);
                bar(
                    Rect::new(654., y - 12., 208., 9.),
                    dmg / sources[0].1,
                    TEAM[1],
                );
                ui.mid(&format!("{dmg:.0}"), 918., y, 18., LIGHT);
            }
            ui.fit(
                match last {
                    "Tower" | "Core" => "Let creeps draw fire before you move in.",
                    "Fountain" => "Stay out of the inner ring at the enemy fountain.",
                    "Melee creeps" | "Ranged creeps" => {
                        "Wait for your wave before crossing the river."
                    }
                    _ => "Use E to escape, then H to walk home and heal.",
                },
                720.,
                220. + h - 21.,
                18.,
                SOFT,
                483.,
            );
        } else if fountain || lock.is_some() || u.hp / u.max_hp < 0.3 {
            let warning = if fountain {
                "Enemy fountain    •    Leave the red zone"
            } else if let Some(i) = lock {
                if g.units[i].kind == Kind::Tower {
                    "Tower targeting you    •    Retreat"
                } else {
                    "Core targeting you    •    Retreat"
                }
            } else {
                "Low health    •    H to walk home"
            };
            panel(Rect::new(495., 670., 450., 48.), INK, TEAM[1]);
            ui.mid(warning, 720., 701., 21., LIGHT);
            draw_rectangle_lines(
                0.,
                0.,
                1440.,
                900.,
                15.,
                TEAM[1].with_alpha(0.42 + 0.18 * (g.time * 6.).sin()),
            );
        } else if self.until > g.time || g.time < 12. {
            panel(Rect::new(334., 126., 640., 46.), INK, SOFT);
            ui.fit(
                if self.until > g.time {
                    &self.msg
                } else {
                    "Wait for your wave    •    Stay behind it    •    H to walk home"
                },
                654.,
                156.,
                20.,
                LIGHT,
                622.,
            );
        }
    }
    pub fn scores(&self, ui: &Ui) {
        panel(Rect::new(353., 123., 734., 627.), INK, GOLD);
        ui.title("Battle report", 720., 179., 35., GOLD);
        for (j, s) in ["Hero", "Level", "Kills", "Deaths", "CS", "Gold"]
            .iter()
            .enumerate()
        {
            ui.mid(s, [491., 636., 729., 812., 917., 1006.][j], 222., 18., SOFT);
        }
        for (i, u) in self.g.units.iter().take(10).enumerate() {
            let y = 271. + i as f32 * 47. + if i >= 5 { 16. } else { 0. };
            if let Kind::Hero(h) = u.kind {
                ui.text(
                    &format!("{}{}", HEROES[h], if i == 0 { "   (you)" } else { "" }),
                    389.,
                    y,
                    21.,
                    TEAM[u.team],
                );
                for (j, v) in [u.level, u.kills, u.deaths, u.cs, u.gold]
                    .iter()
                    .enumerate()
                {
                    ui.mid(
                        &v.to_string(),
                        [636., 729., 812., 917., 1006.][j],
                        y,
                        20.,
                        LIGHT,
                    );
                }
            }
        }
    }
    pub fn overlay(&self, ui: &Ui) -> usize {
        draw_rectangle(0., 0., 1440., 900., BLACK.with_alpha(0.58));
        panel(Rect::new(354., 112., 732., 665.), INK, GOLD);
        let done = self.g.winner.is_some();
        ui.title(
            match self.g.winner {
                Some(0) => "Victory",
                Some(_) => "Defeat",
                None => "Paused",
            },
            720.,
            206.,
            55.,
            GOLD,
        );
        if done {
            let u = &self.g.units[0];
            ui.mid(
                &format!(
                    "{}   •   {} to {}",
                    clock(self.g.time),
                    self.g.score[0],
                    self.g.score[1]
                ),
                720.,
                281.,
                28.,
                LIGHT,
            );
            portrait(self.hero, vec2(720., 388.), 1.45);
            ui.mid(
                &format!(
                    "{}   /   Level {}   /   {} kills   /   {} deaths   /   {} CS",
                    HEROES[self.hero], u.level, u.kills, u.deaths, u.cs
                ),
                720.,
                517.,
                23.,
                LIGHT,
            );
        } else {
            for (j, (k, v)) in [
                ("Click or right-click", "Move or focus an enemy"),
                ("A   /   S   /   D", "Attack-move to cursor   /   Stop   /   Hold"),
                ("Q W E R", "Cast toward cursor   •   Ctrl + key to learn"),
                ("B  /  H  /  Tab", "Shop  /  Walk home  /  Hold for scores"),
                ("Arrows   /   Space", "Pan camera   /   Follow hero"),
                ("Shift + drag", "Move the camera freely"),
                ("Minimap", "Click to look, right-click to move"),
                ("Scroll   /   Option", "Zoom   /   Show attack range"),
                ("M  /  F  /  Esc", "Audio  /  Fullscreen  /  Resume"),
            ]
            .iter()
            .enumerate()
            {
                let y = 250. + 35. * j as f32;
                ui.text(k, 415., y, 20., GOLD);
                ui.text(v, 632., y, 20., LIGHT);
            }
            if ui.button(Rect::new(450., 573., 540., 62.), "Resume", true) {
                return 1;
            }
        }
        if ui.button(Rect::new(450., 660., 256., 58.), "Rematch", done) {
            return 2;
        }
        if ui.button(Rect::new(725., 660., 265., 58.), "Choose hero", false) {
            return 3;
        }
        0
    }
}

// ---------------------------------------------------------------- spell visuals

const STUN_C: Color = color_u8!(255, 222, 96, 255);
const ROOT_C: Color = color_u8!(122, 204, 92, 255);
const SILENCE_C: Color = color_u8!(194, 126, 255, 255);
const SLOW_C: Color = color_u8!(150, 186, 255, 255);
const POISON_C: Color = color_u8!(150, 232, 96, 255);
const FIRE_C: Color = color_u8!(255, 132, 48, 255);
const EMBER_C: Color = color_u8!(255, 214, 120, 255);
const BLOOD_C: Color = color_u8!(236, 58, 58, 255);
const STONE_C: Color = color_u8!(178, 142, 104, 255);
const FROST_C: Color = color_u8!(176, 228, 255, 255);
const SOUL_C: Color = color_u8!(112, 236, 204, 255);
const SMOKE_C: Color = color_u8!(96, 84, 120, 255);

/// Stable pseudo-random number in 0..1 for decoration `k`.
fn noise(k: usize) -> f32 {
    ((k as f32 * 12.9898 + 4.1).sin() * 43_758.547)
        .fract()
        .abs()
}

fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
}

/// Arc of a circle around `p` from angle `from`, sweeping `sweep` radians.
fn arc(p: Vec2, r: f32, from: f32, sweep: f32, w: f32, c: Color) {
    let n = ((sweep.abs() * r / 12.).ceil() as usize).clamp(3, 64);
    for k in 0..n {
        let a = from + sweep * k as f32 / n as f32;
        let b = from + sweep * (k + 1) as f32 / n as f32;
        line(
            p + Vec2::from_angle(a) * r,
            p + Vec2::from_angle(b) * r,
            w,
            c,
        );
    }
}

fn flame(p: Vec2, h: f32, t: f32, alpha: f32) {
    let flick = 0.8 + 0.2 * (t * 13.).sin();
    let h = h * flick;
    for (c, k) in [(FIRE_C, 1.), (EMBER_C, 0.6), (WHITE, 0.25)] {
        let w = h * 0.36 * k;
        draw_triangle(
            p + vec2(-w, 0.),
            p + vec2(w, 0.),
            p + vec2((t * 7.).sin() * 3., -h * k),
            c.with_alpha(alpha * 0.85),
        );
        draw_circle(p.x, p.y, w, c.with_alpha(alpha * 0.85));
    }
}

fn star(p: Vec2, r: f32, c: Color) {
    for k in 0..4 {
        let a = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4 * 2.);
        draw_triangle(p + a * r, p + a.perp() * r * 0.3, p - a.perp() * r * 0.3, c);
    }
}

/// Quick visual for a spell `Fx` of kind 7 or above (see `contract::Fx`).
pub fn spell_fx(e: &Fx, time: f32) {
    let t = (1. - e.life / e.duration).clamp(0., 1.);
    let fade = 1. - t;
    let (to, r) = (e.to, e.radius);
    match e.kind {
        7 => {
            for k in 0..5 {
                let a = time * 5. + k as f32 * 1.257;
                star(
                    to - vec2(0., 60.) + Vec2::from_angle(a) * vec2(30., 10.),
                    7.,
                    STUN_C.with_alpha(fade),
                );
            }
        }
        8 => {
            for k in 0..9 {
                let a = k as f32 * 0.698;
                let base = to + Vec2::from_angle(a) * r * 0.8;
                let tip = base + vec2(0., -28. * (0.4 + t)) + Vec2::from_angle(a) * 6.;
                line(base, tip, 4., ROOT_C.with_alpha(fade));
                draw_circle(tip.x, tip.y, 3., ROOT_C.with_alpha(fade));
            }
        }
        9 => {
            let p = to - vec2(0., 80.);
            draw_circle_lines(p.x, p.y, 16. + 10. * t, 3., SILENCE_C.with_alpha(fade));
            line(
                p + vec2(-11., -11.),
                p + vec2(11., 11.),
                3.,
                SILENCE_C.with_alpha(fade),
            );
            arc(
                to,
                42. + 20. * t,
                time * 3.,
                4.5,
                3.,
                SILENCE_C.with_alpha(fade * 0.7),
            );
        }
        10 => {
            let rr = r * (0.35 + 0.65 * t.sqrt());
            draw_circle(to.x, to.y, rr, FIRE_C.with_alpha(0.32 * fade));
            draw_circle(to.x, to.y, rr * 0.6, EMBER_C.with_alpha(0.35 * fade));
            draw_circle_lines(to.x, to.y, rr, 5., FIRE_C.with_alpha(fade));
            for k in 0..12 {
                let a = k as f32 * 0.5236 + noise(k);
                let p = to + Vec2::from_angle(a) * rr * (0.5 + 0.5 * noise(k + 9));
                draw_circle(p.x, p.y - 30. * t, 6. * fade, EMBER_C.with_alpha(fade));
            }
        }
        11 => {
            draw_circle(
                to.x,
                to.y,
                r * (0.5 + 0.5 * t),
                ROOT_C.with_alpha(0.12 * fade),
            );
            draw_circle_lines(to.x, to.y, r * (0.5 + 0.5 * t), 3., ROOT_C.with_alpha(fade));
            for k in 0..14 {
                let a = k as f32 * 0.449 + t;
                let p = to + Vec2::from_angle(a) * r * (0.2 + 0.75 * noise(k)) - vec2(0., 50. * t);
                draw_ellipse(p.x, p.y, 7., 3.5, a, ROOT_C.with_alpha(fade));
            }
        }
        12 => {
            draw_rectangle(
                to.x - 22.,
                to.y - 160. * fade,
                44.,
                160. * fade,
                ROOT_C.with_alpha(0.22 * fade),
            );
            draw_circle_lines(to.x, to.y, 30. + 40. * t, 4., ROOT_C.with_alpha(fade));
            for k in 0..8 {
                let a = k as f32 * 0.785;
                let p = to + Vec2::from_angle(a) * (20. + 50. * t);
                draw_ellipse(p.x, p.y, 8., 4., a, ROOT_C.with_alpha(fade));
            }
        }
        13 => {
            let dir = (to - e.from).normalize_or(Vec2::X);
            let reach = r * (0.3 + 0.7 * t);
            for k in 0..10 {
                let a0 = -0.5236 + 1.0472 * k as f32 / 10.;
                let a1 = -0.5236 + 1.0472 * (k + 1) as f32 / 10.;
                draw_triangle(
                    e.from,
                    e.from + dir.rotate(Vec2::from_angle(a0)) * reach,
                    e.from + dir.rotate(Vec2::from_angle(a1)) * reach,
                    EMBER_C.with_alpha(0.22 * fade),
                );
            }
            for k in 0..9 {
                let a = -0.5 + noise(k);
                let p =
                    e.from + dir.rotate(Vec2::from_angle(a)) * reach * (0.6 + 0.4 * noise(k + 3));
                draw_circle(p.x, p.y, 5., LIGHT.with_alpha(fade));
            }
        }
        14 => {
            for k in 0..9 {
                let a = k as f32 * 0.698 + noise(k);
                let p = to + Vec2::from_angle(a) * (r * 0.4 + 40. * t) - vec2(0., 30. + 30. * t);
                draw_circle(p.x, p.y, 16. + 14. * t, SMOKE_C.with_alpha(0.45 * fade));
            }
        }
        15 => {
            if r <= 0. {
                let p = to - vec2(0., 95.);
                draw_circle_lines(p.x, p.y, 26. - 10. * t, 3., BLOOD_C.with_alpha(fade));
            } else {
                let rr = r * (0.3 + 0.7 * t);
                draw_circle(to.x, to.y, rr, BLOOD_C.with_alpha(0.25 * fade));
                draw_circle_lines(to.x, to.y, rr, 6., BLOOD_C.with_alpha(fade));
                for k in 0..8 {
                    let a = Vec2::from_angle(k as f32 * 0.785);
                    line(
                        to + a * rr * 0.4,
                        to + a * rr * 1.1,
                        4.,
                        BLOOD_C.with_alpha(fade),
                    );
                }
            }
        }
        16 => {
            // a delayed strike: the inner disc fills until it lands
            draw_circle(to.x, to.y, r * t, FIRE_C.with_alpha(0.16));
            arc(
                to,
                r,
                time * 1.5,
                std::f32::consts::TAU,
                3.,
                FIRE_C.with_alpha(0.85),
            );
            for k in 0..4 {
                let a = time * 1.5 + k as f32 * 1.5708;
                line(
                    to + Vec2::from_angle(a) * r * 0.82,
                    to + Vec2::from_angle(a) * r * 1.08,
                    4.,
                    FIRE_C,
                );
            }
        }
        17 => {
            for k in 0..8 {
                let a = k as f32 * 0.785 + noise(k);
                let p = to + Vec2::from_angle(a) * 28. * t - vec2(0., 40. - 30. * t);
                draw_circle(p.x, p.y, 5. * fade + 1., POISON_C.with_alpha(fade));
            }
        }
        18 => {
            let rr = r * (0.3 + 0.7 * t);
            draw_circle_lines(to.x, to.y, rr, 7. * fade + 1., STONE_C.with_alpha(fade));
            draw_circle(to.x, to.y, rr, STONE_C.with_alpha(0.1 * fade));
            for k in 0..10 {
                let a = k as f32 * 0.628 + noise(k);
                let p = to + Vec2::from_angle(a) * rr * (0.7 + 0.3 * noise(k + 5));
                draw_poly(
                    p.x,
                    p.y - 16. * (t * (1. - t)) * 4.,
                    5,
                    6. + 4. * noise(k),
                    a * 57.,
                    STONE_C.with_alpha(fade),
                );
            }
        }
        19 => {
            let n = 10;
            for k in 0..n {
                let f = k as f32 / n as f32;
                let p = e.from.lerp(to, f) + vec2(0., (f * 12. + time * 9.).sin() * 10. - 40.);
                draw_circle(
                    p.x,
                    p.y,
                    7. * fade,
                    SOUL_C.with_alpha(fade * (0.3 + 0.7 * f)),
                );
            }
        }
        20 => {
            let rr = r * (0.4 + 0.6 * t);
            draw_circle(to.x, to.y, rr, FROST_C.with_alpha(0.18 * fade));
            draw_circle_lines(to.x, to.y, rr, 4., FROST_C.with_alpha(fade));
            for k in 0..8 {
                let p = to + Vec2::from_angle(k as f32 * 0.785) * rr * 0.7;
                for j in 0..3 {
                    let d = Vec2::from_angle(j as f32 * 1.047) * 9.;
                    line(p - d, p + d, 2., FROST_C.with_alpha(fade));
                }
            }
        }
        21 => {
            for k in 0..6 {
                let f = k as f32 / 6.;
                let p = e.from.lerp(to, f) - vec2(0., 40.);
                draw_circle(
                    p.x,
                    p.y,
                    16. * fade * (0.4 + 0.6 * f),
                    LIGHT.with_alpha(0.25 * fade),
                );
            }
            line(
                e.from - vec2(0., 40.),
                to - vec2(0., 40.),
                4. * fade,
                LIGHT.with_alpha(0.5 * fade),
            );
        }
        _ => {
            draw_circle_lines(
                to.x,
                to.y,
                r.max(20.) * (0.5 + 0.5 * t),
                3.,
                LIGHT.with_alpha(fade),
            );
        }
    }
}

impl Match {
    /// Lasting spell areas, drawn on the ground under the units.
    pub fn spell_ground(&self) {
        let g = &self.g;
        let time = g.time;
        for (zi, z) in g.inner.zones.iter().enumerate() {
            if !g.shows_zone(0, z) {
                continue;
            }
            let fade = (z.left / 0.4).min(1.);
            let p = z.pos;
            let seed = zi * 31;
            match z.kind {
                10 if z.to.distance(z.pos) > 1. => {
                    let n = (z.to.distance(z.pos) / 45.).ceil().max(1.) as usize;
                    for k in 0..=n {
                        let q = z.pos.lerp(z.to, k as f32 / n as f32);
                        flame(q, 34., time + k as f32 * 0.7, fade);
                    }
                }
                10 => {
                    draw_circle(p.x, p.y, z.r, FIRE_C.with_alpha(0.13 * fade));
                    draw_circle_lines(p.x, p.y, z.r, 3., FIRE_C.with_alpha(0.55 * fade));
                    for k in 0..12 {
                        let a = noise(seed + k) * std::f32::consts::TAU;
                        let q = p + Vec2::from_angle(a) * z.r * noise(seed + k + 50).sqrt() * 0.9;
                        flame(q, 30., time + k as f32, fade);
                    }
                }
                11 => {
                    draw_circle(p.x, p.y, z.r, ROOT_C.with_alpha(0.06 * fade));
                    arc(
                        p,
                        z.r,
                        time * 0.4,
                        std::f32::consts::TAU,
                        3.,
                        ROOT_C.with_alpha(0.5 * fade),
                    );
                    for k in 0..10 {
                        let a = time * 0.6 + k as f32 * 0.628;
                        let q = p + Vec2::from_angle(a) * z.r * (0.55 + 0.4 * noise(k));
                        draw_ellipse(q.x, q.y - 20., 9., 4., a, ROOT_C.with_alpha(0.8 * fade));
                    }
                }
                19 => {
                    draw_circle(p.x, p.y, z.r, SOUL_C.with_alpha(0.05 * fade));
                    draw_circle_lines(p.x, p.y, z.r, 2., SOUL_C.with_alpha(0.4 * fade));
                    for k in 0..7 {
                        let a = time * (1. + 0.3 * noise(k)) + k as f32 * 0.898;
                        let q = p + Vec2::from_angle(a) * z.r * (0.35 + 0.55 * noise(k + 7))
                            - vec2(0., 45.);
                        for j in 0..5 {
                            let tail = q - Vec2::from_angle(a).perp() * j as f32 * 7.;
                            draw_circle(
                                tail.x,
                                tail.y,
                                8. - j as f32 * 1.4,
                                SOUL_C.with_alpha(fade * (0.8 - j as f32 * 0.15)),
                            );
                        }
                    }
                }
                20 => {
                    draw_circle(p.x, p.y, z.r, FROST_C.with_alpha(0.13 * fade));
                    draw_circle_lines(p.x, p.y, z.r, 3., FROST_C.with_alpha(0.6 * fade));
                    for k in 0..10 {
                        let a = noise(seed + k) * std::f32::consts::TAU;
                        let q = p + Vec2::from_angle(a) * z.r * noise(seed + k + 20).sqrt() * 0.85;
                        for j in 0..3 {
                            let d = Vec2::from_angle(j as f32 * 1.047 + time * 0.5) * 8.;
                            line(q - d, q + d, 2., FROST_C.with_alpha(0.8 * fade));
                        }
                    }
                }
                22 => {
                    arc(
                        p,
                        z.r,
                        time * 9.,
                        std::f32::consts::TAU,
                        2.,
                        BLOOD_C.with_alpha(0.35 * fade),
                    );
                    for k in 0..3 {
                        let a = time * 14. + k as f32 * 2.094;
                        let d = Vec2::from_angle(a);
                        line(
                            p + d * 40. - vec2(0., 30.),
                            p + d * z.r * 0.9 - vec2(0., 30.),
                            6.,
                            LIGHT.with_alpha(0.75 * fade),
                        );
                        arc(
                            p - vec2(0., 30.),
                            z.r * 0.8,
                            a - 0.6,
                            0.6,
                            5.,
                            BLOOD_C.with_alpha(0.6 * fade),
                        );
                    }
                }
                23 => {
                    let c = ACC[0];
                    draw_circle(p.x, p.y, z.r, c.with_alpha(0.06 * fade));
                    arc(
                        p,
                        z.r,
                        -time,
                        std::f32::consts::TAU,
                        3.,
                        c.with_alpha(0.6 * fade),
                    );
                    for k in 0..16 {
                        let a = noise(seed + k) * std::f32::consts::TAU;
                        let q = p + Vec2::from_angle(a) * z.r * noise(seed + k + 40).sqrt() * 0.9;
                        let f = (time * 2.4 + noise(k + 3)).fract();
                        let top = q - vec2(-20. * (1. - f), 130. * (1. - f));
                        line(top, top + vec2(-5., 24.), 3., LIGHT.with_alpha(fade * 0.9));
                        if f > 0.85 {
                            draw_circle_lines(
                                q.x,
                                q.y,
                                6. + 30. * (f - 0.85),
                                2.,
                                c.with_alpha(fade),
                            );
                        }
                    }
                }
                _ => {
                    draw_circle_lines(p.x, p.y, z.r, 2., LIGHT.with_alpha(0.4 * fade));
                }
            }
        }
    }

    /// Ability missiles in flight.
    pub fn spell_missiles(&self) {
        let g = &self.g;
        for m in g.inner.missiles.iter().filter(|m| g.shows_missile(0, m)) {
            let goal = m
                .tgt
                .and_then(|(j, id)| g.units.get(j).filter(|u| u.id == id).map(|u| u.pos))
                .unwrap_or(m.to);
            let dir = (goal - m.pos).normalize_or(Vec2::X);
            let p = m.pos - vec2(0., 42.);
            match m.kind {
                18 => {
                    for k in 1..5 {
                        let q = p - dir * k as f32 * 14.;
                        draw_circle(q.x, q.y + 4., 12. - k as f32 * 2., STONE_C.with_alpha(0.25));
                    }
                    draw_poly(
                        p.x,
                        p.y,
                        7,
                        19.,
                        g.time * 400.,
                        Color::from_rgba(98, 78, 60, 255),
                    );
                    draw_poly(p.x - 3., p.y - 3., 6, 14., g.time * 400., STONE_C);
                }
                19 => {
                    for k in 0..8 {
                        let q = p - dir * k as f32 * 11.
                            + dir.perp() * (g.time * 20. + k as f32).sin() * 5.;
                        draw_circle(
                            q.x,
                            q.y,
                            10. - k as f32,
                            SOUL_C.with_alpha(0.8 - k as f32 * 0.09),
                        );
                    }
                    draw_circle(p.x, p.y, 5., WHITE);
                }
                _ => {
                    for k in 0..7 {
                        let q = p - dir * k as f32 * 12.;
                        draw_circle(
                            q.x,
                            q.y,
                            15. - k as f32 * 1.8,
                            FIRE_C.with_alpha(0.75 - k as f32 * 0.1),
                        );
                    }
                    draw_circle(p.x, p.y, 10., EMBER_C);
                    draw_circle(p.x, p.y, 5., WHITE);
                }
            }
        }
    }

    /// Summoned guardian (a walking treant), in place of a creep body.
    pub fn draw_summon(&self, i: usize) {
        let g = &self.g;
        let v = &g.units[i];
        let life = (g.inner.ex[i].expire - g.time).max(0.);
        let a = (life / 1.5).min(1.);
        let sway = (g.time * 3. + i as f32).sin() * 3.;
        let p = v.pos;
        draw_ellipse(
            p.x + 6.,
            p.y + 4.,
            36.,
            13.,
            0.,
            Color::from_rgba(8, 14, 18, 110),
        );
        draw_ellipse_lines(
            p.x,
            p.y + 1.,
            34.,
            13.,
            0.,
            2.5,
            TEAM[v.team].with_alpha(0.8 * a),
        );
        let bark = Color::from_rgba(104, 74, 46, 255).with_alpha(a);
        draw_rectangle(p.x - 9., p.y - 58., 18., 58., bark);
        line(p + vec2(-8., -40.), p + vec2(-30. + sway, -62.), 7., bark);
        line(p + vec2(8., -44.), p + vec2(28. + sway, -70.), 7., bark);
        line(p + vec2(-5., 0.), p + vec2(-16., 6.), 6., bark);
        line(p + vec2(5., 0.), p + vec2(16., 6.), 6., bark);
        for (k, (x, y, r)) in [
            (0., -82., 30.),
            (-26., -66., 20.),
            (26., -72., 22.),
            (4., -104., 18.),
        ]
        .into_iter()
        .enumerate()
        {
            let c = if k % 2 == 0 {
                ROOT_C
            } else {
                Color::from_rgba(78, 160, 70, 255)
            };
            draw_circle(p.x + x + sway, p.y + y, r, c.with_alpha(a));
        }
        draw_circle(p.x - 4., p.y - 44., 2.5, EMBER_C.with_alpha(a));
        draw_circle(p.x + 4., p.y - 44., 2.5, EMBER_C.with_alpha(a));
    }

    /// Status rings at a unit's feet (drawn before its body).
    pub fn status_under(&self, i: usize) {
        let g = &self.g;
        let (v, ex) = (&g.units[i], &g.inner.ex[i]);
        let p = v.pos;
        let ring =
            |c: Color, r: f32, w: f32| draw_ellipse_lines(p.x, p.y + 1., r, r * 0.42, 0., w, c);
        if ex.shield > 0. {
            ring(SKYBLUE, 44., 3.);
        }
        if ex.haste > 0. {
            ring(GOLD, 40., 2.);
        }
        if ex.slow > 0. && ex.rage <= 0. {
            ring(SLOW_C, 37., 2.);
        }
        if ex.armor_t > 0. {
            ring(STONE_C, 48., 5.);
        }
        if ex.root > 0. {
            for k in 0..8 {
                let a = k as f32 * 0.785 + 0.2;
                let base = p + Vec2::from_angle(a) * vec2(30., 13.);
                line(base, base + vec2(a.cos() * 4., -22.), 4., ROOT_C);
            }
            ring(ROOT_C, 32., 3.);
        }
        if ex.rage > 0. {
            let pulse = 0.5 + 0.3 * (g.time * 8.).sin();
            draw_ellipse(
                p.x,
                p.y + 1.,
                52.,
                22.,
                0.,
                BLOOD_C.with_alpha(0.18 * pulse),
            );
            ring(BLOOD_C, 52., 4.);
        } else if ex.frenzy > 0. {
            ring(
                BLOOD_C.with_alpha(0.6 + 0.3 * (g.time * 10.).sin()),
                42.,
                3.,
            );
        }
    }

    /// Status marks above a unit (drawn after its body).
    pub fn status_over(&self, i: usize) {
        let g = &self.g;
        let (v, ex) = (&g.units[i], &g.inner.ex[i]);
        let head = v.pos
            - vec2(
                0.,
                if matches!(v.kind, Kind::Hero(_)) {
                    118.
                } else {
                    60.
                },
            );
        if ex.stun > 0. && ex.stun < 1e5 {
            for k in 0..4 {
                let a = g.time * 5. + k as f32 * 1.571;
                star(head + Vec2::from_angle(a) * vec2(26., 8.), 6., STUN_C);
            }
        }
        if ex.silence > 0. {
            let q = head - vec2(0., 16.);
            draw_circle_lines(q.x, q.y, 11., 3., SILENCE_C);
            line(q + vec2(-8., -8.), q + vec2(8., 8.), 3., SILENCE_C);
        }
        if ex.mark > 0. {
            let q = head - vec2(0., 30.);
            let spin = g.time * 2.;
            draw_circle_lines(q.x, q.y, 15., 3., BLOOD_C);
            for k in 0..4 {
                let d = Vec2::from_angle(spin + k as f32 * 1.571);
                line(q + d * 8., q + d * 21., 3., BLOOD_C);
            }
            arc(
                q,
                24.,
                -1.571,
                std::f32::consts::TAU * (ex.mark / 3.).min(1.),
                3.,
                BLOOD_C.with_alpha(0.7),
            );
        }
        if ex.venom > 0. {
            let f = (g.time * 2.).fract();
            let q = v.pos + vec2(18., -40. + 30. * f);
            draw_circle(q.x, q.y, 4. * (1. - f) + 1., POISON_C);
        }
        if ex.dot > 0. {
            for k in 0..3 {
                let f = (g.time * 1.5 + k as f32 * 0.33).fract();
                let q = v.pos + vec2(-16. + 16. * k as f32, -30. - 50. * f);
                draw_circle(q.x, q.y, 4. * (1. - f) + 1., POISON_C.with_alpha(1. - f));
            }
        }
        if ex.invis > 0. {
            // only allies ever see this: a smoky veil around the body
            for k in 0..6 {
                let a = g.time * 1.4 + k as f32 * 1.047;
                let q = v.pos - vec2(0., 50.) + Vec2::from_angle(a) * vec2(30., 40.);
                draw_circle(q.x, q.y, 16., SMOKE_C.with_alpha(0.35));
            }
        }
        if ex.channel > 0. {
            let q = head - vec2(0., 22.);
            draw_circle_lines(q.x, q.y, 18., 2., LIGHT.with_alpha(0.4));
            arc(
                q,
                18.,
                -1.571,
                std::f32::consts::TAU * (ex.channel / 3.05).min(1.),
                4.,
                ACC[0],
            );
        }
    }

    /// Short status word shown in place of a hero's name tag.
    pub fn status_word(&self, i: usize) -> Option<&'static str> {
        let ex = &self.g.inner.ex[i];
        if ex.stun > 0. && ex.knock_t <= 0. {
            Some("STUNNED")
        } else if ex.silence > 0. {
            Some("SILENCED")
        } else if ex.root > 0. {
            Some("ROOTED")
        } else if ex.channel > 0. {
            Some("CHANNELLING")
        } else {
            None
        }
    }

    /// The player's active effects as chips above the hero panel, and the
    /// channel bar.
    fn status_chips(&self, ui: &Ui) {
        let g = &self.g;
        let ex = &g.inner.ex[0];
        if g.units[0].hp <= 0. {
            return;
        }
        let mut chips: Vec<(String, Color)> = vec![];
        let mut add = |on: bool, s: String, c: Color| {
            if on {
                chips.push((s, c));
            }
        };
        add(ex.stun > 0., format!("Stunned {:.1}", ex.stun), STUN_C);
        add(
            ex.silence > 0.,
            format!("Silenced {:.1}", ex.silence),
            SILENCE_C,
        );
        add(ex.root > 0., format!("Rooted {:.1}", ex.root), ROOT_C);
        add(
            ex.slow > 0. && ex.rage <= 0.,
            format!("Slowed {:.0}%", ex.slow_pct * 100.),
            SLOW_C,
        );
        add(ex.dot > 0., format!("Poisoned {:.1}", ex.dot), POISON_C);
        add(ex.mark > 0., format!("Marked {:.1}", ex.mark), BLOOD_C);
        add(ex.shield > 0., format!("Shield {:.0}", ex.shield), SKYBLUE);
        add(ex.haste > 0., format!("Haste {:.1}", ex.haste), GOLD);
        add(ex.armor_t > 0., format!("Armour +{:.0}", ex.armor), STONE_C);
        add(ex.invis > 0., format!("Hidden {:.1}", ex.invis), SILENCE_C);
        add(ex.venom > 0., format!("Venom {:.1}", ex.venom), POISON_C);
        add(ex.frenzy > 0., format!("Frenzy {:.1}", ex.frenzy), BLOOD_C);
        add(ex.rage > 0., format!("Red Tempest {:.1}", ex.rage), BLOOD_C);
        add(ex.spin > 0., format!("Whirlwind {:.1}", ex.spin), LIGHT);
        for (k, (s, c)) in chips.iter().take(8).enumerate() {
            let r = Rect::new(
                246. + (k % 4) as f32 * 109.,
                744. - (k / 4) as f32 * 32.,
                104.,
                27.,
            );
            panel(r, INK, c.with_alpha(0.8));
            ui.fit(s, r.center().x, r.y + 19., 15., *c, 98.);
        }
        if ex.channel > 0. {
            let name = SPELLS[self.hero][ex.channel_slot.min(3)].0;
            panel(Rect::new(580., 622., 280., 40.), INK, ACC[self.hero]);
            ui.mid(&format!("Channelling {name}"), 720., 640., 16., LIGHT);
            bar(
                Rect::new(596., 648., 248., 6.),
                ex.channel / 3.05,
                ACC[self.hero],
            );
        }
    }
}
