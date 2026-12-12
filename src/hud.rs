use super::*;
pub fn row(i: usize) -> Rect {
    Rect::new(1000., 195. + i as f32 * 76., 410., 69.)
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
        for u in self.g.units.iter().rev().filter(|u| u.hp > 0.) {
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
        art::portrait(self.hero, vec2(296., 832.), 0.88);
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
                    "Click or press 1 – 6 to buy   •   Six slots"
                } else {
                    "Near base only    /    H to walk home"
                },
                1205.,
                184.,
                16.,
                SOFT,
            );
            for (i, (name, desc, cost)) in SHOP.iter().enumerate() {
                let r = row(i);
                let col = if u.gold >= *cost { GOLD } else { SOFT };
                panel(
                    r,
                    if r.contains(m) {
                        Color::from_hex(0x253a48)
                    } else {
                        INK
                    },
                    col.with_alpha(0.6),
                );
                ui.text(
                    &format!("{}    {}   ×{}", i + 1, name, u.items[i]),
                    1014.,
                    r.y + 26.,
                    20.,
                    LIGHT,
                );
                ui.mid(&format!("{cost} g"), 1362., r.y + 26., 19., col);
                ui.fit(desc, 1205., r.y + 54., 17., SOFT, 389.);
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
                    "Tower" | "Core" => "Let minions draw fire before you move in.",
                    "Fountain" => "Stay outside the red circle at the enemy base.",
                    "Melee minions" | "Ranged minions" => {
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
        for (j, s) in ["Champion", "Level", "Kills", "Deaths", "CS", "Gold"]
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
            art::portrait(self.hero, vec2(720., 388.), 1.45);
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
                ("A   /   S", "Attack-move to cursor   /   Stop"),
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
        if ui.button(Rect::new(725., 660., 265., 58.), "Choose champion", false) {
            return 3;
        }
        0
    }
}
